use accounting_api::{ApiError, ErrorCode};
use accounting_core::AccountingError;
use std::path::PathBuf;

pub const EXIT_OK: u8 = 0;
pub const EXIT_DOMAIN: u8 = 1;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_STORAGE: u8 = 3;

#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error(transparent)]
    Accounting(#[from] AccountingError),
    #[error("cannot read {path}: {source}")]
    ReadFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot write {path}: {source}")]
    WriteFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot serialize output: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("{0}")]
    Unavailable(&'static str),
    #[error("{0}")]
    Tui(String),
    #[error("no fiscal year ends in {calendar_year}")]
    NoFiscalYear { calendar_year: i32 },
}

impl From<accounting_domain::reports::ReportError> for CliError {
    fn from(err: accounting_domain::reports::ReportError) -> Self {
        CliError::Accounting(err.into())
    }
}

pub type CliResult<T> = Result<T, CliError>;

impl CliError {
    pub fn invalid_input(message: impl Into<String>) -> Self {
        CliError::Accounting(AccountingError::InvalidInput {
            message: message.into(),
        })
    }

    pub fn to_api_error(&self) -> ApiError {
        match self {
            CliError::Accounting(err) => {
                let mut api = ApiError::from(err);
                if !api.code.is_client_error() {
                    api.message = self.to_string();
                }
                api
            }
            CliError::ReadFile { .. } | CliError::WriteFile { .. } => {
                ApiError::new(ErrorCode::StorageUnavailable, self.to_string())
            }
            CliError::Serialize(_) | CliError::Tui(_) => {
                ApiError::new(ErrorCode::InternalError, self.to_string())
            }
            CliError::Unavailable(_) => ApiError::new(ErrorCode::Unsupported, self.to_string()),
            CliError::NoFiscalYear { .. } => ApiError::new(ErrorCode::NotFound, self.to_string()),
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            CliError::Unavailable(_) | CliError::Tui(_) => EXIT_DOMAIN,
            _ => Self::code_for(self.to_api_error().code),
        }
    }

    fn code_for(code: ErrorCode) -> u8 {
        if code.is_client_error() {
            EXIT_DOMAIN
        } else {
            EXIT_STORAGE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn io_error() -> std::io::Error {
        std::io::Error::other("denied")
    }

    #[test]
    fn test_exit_code_maps_4xx_to_1_and_5xx_to_3() {
        let domain = CliError::Accounting(AccountingError::InvalidInput {
            message: "x".into(),
        });
        let storage = CliError::Accounting(AccountingError::StorageUnavailable {
            reason: "disk".into(),
        });
        assert_eq!(domain.exit_code(), EXIT_DOMAIN);
        assert_eq!(storage.exit_code(), EXIT_STORAGE);
        assert_eq!(CliError::Unavailable("no tui").exit_code(), EXIT_DOMAIN);
    }

    #[test]
    fn test_write_file_error_maps_to_storage_unavailable() {
        let err = CliError::WriteFile {
            path: "/x".into(),
            source: io_error(),
        };
        assert_eq!(err.to_api_error().code, ErrorCode::StorageUnavailable);
        assert_eq!(err.exit_code(), EXIT_STORAGE);
    }

    #[test]
    fn test_server_fault_json_keeps_local_message() {
        let err = CliError::Accounting(AccountingError::StorageUnavailable {
            reason: "disk".into(),
        });
        assert!(err.to_api_error().message.contains("disk"));
    }

    #[test]
    fn test_no_fiscal_year_displays_s2a_text_and_maps_to_not_found() {
        let err = CliError::NoFiscalYear {
            calendar_year: 2030,
        };
        assert_eq!(err.to_string(), "no fiscal year ends in 2030");
        assert_eq!(err.to_api_error().code, ErrorCode::NotFound);
        assert_eq!(err.exit_code(), EXIT_DOMAIN);
    }

    #[test]
    fn test_tui_error_exits_1_with_internal_error_code() {
        let err = CliError::Tui("terminal gone".into());
        assert_eq!(err.to_api_error().code, ErrorCode::InternalError);
        assert_eq!(err.exit_code(), EXIT_DOMAIN);
    }
}
