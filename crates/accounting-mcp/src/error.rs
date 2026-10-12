use accounting_core::AccountingError;
use rmcp::model::ErrorData as McpError;

/// Everything a tool body can fail with, before it becomes a protocol error.
#[derive(Debug, thiserror::Error)]
pub enum McpToolError {
    #[error(transparent)]
    Accounting(#[from] AccountingError),
    #[error("{field}: {message}")]
    InvalidArgument {
        field: &'static str,
        message: String,
    },
    #[error("cannot write {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

impl From<McpToolError> for McpError {
    fn from(e: McpToolError) -> Self {
        match e {
            McpToolError::Accounting(inner) => to_mcp_error(inner),
            McpToolError::InvalidArgument { .. } => McpError::invalid_params(e.to_string(), None),
            McpToolError::Io { .. } => McpError::internal_error(e.to_string(), None),
        }
    }
}

/// Client-correctable errors become INVALID_PARAMS; server faults INTERNAL_ERROR.
pub fn to_mcp_error(e: AccountingError) -> McpError {
    if is_server_fault(&e) {
        McpError::internal_error(e.to_string(), None)
    } else {
        McpError::invalid_params(e.to_string(), None)
    }
}

fn is_server_fault(e: &AccountingError) -> bool {
    match e {
        AccountingError::PersistenceError(_)
        | AccountingError::SerializationError(_)
        | AccountingError::StorageUnavailable { .. }
        | AccountingError::StorageCorrupt(_)
        | AccountingError::StorageUnsupported { .. }
        | AccountingError::Internal { .. }
        | AccountingError::Remote { .. } => true,
        AccountingError::AccountNotFound { .. }
        | AccountingError::JournalEntryNotFound { .. }
        | AccountingError::LedgerTransactionNotFound { .. }
        | AccountingError::FiscalYearNotFound { .. }
        | AccountingError::PeriodLocked { .. }
        | AccountingError::ImbalancedJournalEntry { .. }
        | AccountingError::InvalidStatusTransition { .. }
        | AccountingError::InvalidAccountNumber { .. }
        | AccountingError::DuplicateVoucherNumber { .. }
        | AccountingError::AccountAlreadyExists { .. }
        | AccountingError::InvalidVatRate { .. }
        | AccountingError::InvalidAmount { .. }
        | AccountingError::SieFormatError { .. }
        | AccountingError::SieValidationError { .. }
        | AccountingError::FiscalYearAlreadyClosed { .. }
        | AccountingError::NotFound { .. }
        | AccountingError::StorageConflict { .. }
        | AccountingError::InvalidInput { .. } => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::ErrorCode;

    #[test]
    fn test_remote_error_maps_to_internal_error() {
        let e = to_mcp_error(AccountingError::Remote {
            code: "INTERNAL_ERROR".into(),
            message: "internal server error".into(),
        });
        assert_eq!(e.code, ErrorCode::INTERNAL_ERROR);
    }

    #[test]
    fn test_storage_unavailable_maps_to_internal_error() {
        let e = to_mcp_error(AccountingError::StorageUnavailable {
            reason: "disk".into(),
        });
        assert_eq!(e.code, ErrorCode::INTERNAL_ERROR);
    }

    #[test]
    fn test_not_found_and_storage_conflict_map_to_invalid_params() {
        let nf = to_mcp_error(AccountingError::NotFound {
            entity: "voucher".into(),
            id: "x".into(),
        });
        let sc = to_mcp_error(AccountingError::StorageConflict {
            message: "dup".into(),
        });
        assert_eq!(nf.code, ErrorCode::INVALID_PARAMS);
        assert_eq!(sc.code, ErrorCode::INVALID_PARAMS);
    }

    #[test]
    fn test_account_not_found_maps_to_invalid_params() {
        let e = to_mcp_error(AccountingError::AccountNotFound {
            account_number: 1930,
        });
        assert_eq!(e.code, ErrorCode::INVALID_PARAMS);
    }

    #[test]
    fn test_invalid_input_maps_to_invalid_params() {
        let e = to_mcp_error(AccountingError::InvalidInput {
            message: "bad".into(),
        });
        assert_eq!(e.code, ErrorCode::INVALID_PARAMS);
    }

    #[test]
    fn test_internal_maps_to_internal_error() {
        let e = to_mcp_error(AccountingError::Internal {
            message: "boom".into(),
        });
        assert_eq!(e.code, ErrorCode::INTERNAL_ERROR);
    }

    #[test]
    fn test_storage_error_maps_to_internal_error() {
        use accounting_backend::StorageError;
        let tool = McpToolError::from(AccountingError::from(StorageError::Unavailable(
            "db".into(),
        )));
        assert_eq!(McpError::from(tool).code, ErrorCode::INTERNAL_ERROR);
    }

    #[test]
    fn test_io_error_maps_to_internal_error() {
        let tool = McpToolError::Io {
            path: "/x".into(),
            source: std::io::Error::other("denied"),
        };
        assert_eq!(McpError::from(tool).code, ErrorCode::INTERNAL_ERROR);
    }

    #[test]
    fn test_invalid_argument_maps_to_invalid_params() {
        let tool = McpToolError::InvalidArgument {
            field: "date",
            message: "bad".into(),
        };
        let e = McpError::from(tool);
        assert_eq!(e.code, ErrorCode::INVALID_PARAMS);
        assert!(e.message.contains("date"));
    }
}
