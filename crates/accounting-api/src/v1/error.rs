use serde::{Deserialize, Serialize};
use std::fmt;

#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    NotFound,
    AlreadyExists,
    Conflict,
    ValidationFailed,
    PeriodLocked,
    FiscalYearClosed,
    Unsupported,
    StorageUnavailable,
    CorruptData,
    InternalError,
    UpstreamUnavailable,
}

impl ErrorCode {
    /// Exhaustive, no `_`: a new code must be mapped before it compiles.
    pub fn http_status(&self) -> u16 {
        match self {
            Self::NotFound => 404,
            Self::AlreadyExists | Self::Conflict | Self::PeriodLocked | Self::FiscalYearClosed => {
                409
            }
            Self::ValidationFailed => 422,
            Self::Unsupported => 501,
            Self::UpstreamUnavailable => 502,
            Self::StorageUnavailable => 503,
            Self::CorruptData | Self::InternalError => 500,
        }
    }

    pub fn is_client_error(&self) -> bool {
        (400..500).contains(&self.http_status())
    }

    fn as_str(&self) -> &'static str {
        match self {
            Self::NotFound => "NOT_FOUND",
            Self::AlreadyExists => "ALREADY_EXISTS",
            Self::Conflict => "CONFLICT",
            Self::ValidationFailed => "VALIDATION_FAILED",
            Self::PeriodLocked => "PERIOD_LOCKED",
            Self::FiscalYearClosed => "FISCAL_YEAR_CLOSED",
            Self::Unsupported => "UNSUPPORTED",
            Self::StorageUnavailable => "STORAGE_UNAVAILABLE",
            Self::CorruptData => "CORRUPT_DATA",
            Self::InternalError => "INTERNAL_ERROR",
            Self::UpstreamUnavailable => "UPSTREAM_UNAVAILABLE",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
    /// The serialised `AccountingError` for client-error codes, so a Rust client
    /// rebuilds the exact variant. Never set for server-fault codes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<serde_json::Value>,
}

impl ApiError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            detail: None,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [ErrorCode; 11] = [
        ErrorCode::NotFound,
        ErrorCode::AlreadyExists,
        ErrorCode::Conflict,
        ErrorCode::ValidationFailed,
        ErrorCode::PeriodLocked,
        ErrorCode::FiscalYearClosed,
        ErrorCode::Unsupported,
        ErrorCode::StorageUnavailable,
        ErrorCode::CorruptData,
        ErrorCode::InternalError,
        ErrorCode::UpstreamUnavailable,
    ];

    #[test]
    fn test_error_code_serializes_as_screaming_snake_case() {
        let json = |c: ErrorCode| serde_json::to_string(&c).unwrap();
        assert_eq!(json(ErrorCode::ValidationFailed), "\"VALIDATION_FAILED\"");
        assert_eq!(
            json(ErrorCode::StorageUnavailable),
            "\"STORAGE_UNAVAILABLE\""
        );
    }

    #[test]
    fn test_error_code_display_matches_serde_name_for_every_code() {
        for code in ALL {
            let json = serde_json::to_string(&code).unwrap();
            assert_eq!(json, format!("\"{code}\""));
        }
    }

    #[test]
    fn test_error_code_http_status_mapping() {
        let expected = [404, 409, 409, 422, 409, 409, 501, 503, 500, 500, 502];
        for (code, status) in ALL.iter().zip(expected) {
            assert_eq!(code.http_status(), status, "{code}");
        }
    }

    #[test]
    fn test_is_client_error_only_for_4xx_codes() {
        for code in ALL {
            assert_eq!(code.is_client_error(), code.http_status() < 500, "{code}");
        }
    }

    #[test]
    fn test_api_error_detail_is_omitted_when_none() {
        let value = serde_json::to_value(ApiError::new(ErrorCode::Conflict, "x")).unwrap();
        let mut keys: Vec<_> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(keys, ["code", "message"]);
    }

    #[test]
    fn test_api_error_implements_std_error() {
        fn takes(_: &dyn std::error::Error) {}
        takes(&ApiError::new(ErrorCode::NotFound, "gone"));
        assert_eq!(
            ApiError::new(ErrorCode::NotFound, "gone").to_string(),
            "NOT_FOUND: gone"
        );
    }
}
