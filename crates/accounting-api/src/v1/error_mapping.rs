use super::error::{ApiError, ErrorCode};
use accounting_core::AccountingError;

/// Exhaustive over AccountingError, no `_`.
pub fn error_code(err: &AccountingError) -> ErrorCode {
    use AccountingError as E;
    match err {
        E::AccountNotFound { .. }
        | E::JournalEntryNotFound { .. }
        | E::LedgerTransactionNotFound { .. }
        | E::FiscalYearNotFound { .. }
        | E::NotFound { .. } => ErrorCode::NotFound,
        E::PeriodLocked { .. } => ErrorCode::PeriodLocked,
        E::FiscalYearAlreadyClosed { .. } => ErrorCode::FiscalYearClosed,
        E::AccountAlreadyExists { .. } => ErrorCode::AlreadyExists,
        E::DuplicateVoucherNumber { .. } | E::StorageConflict { .. } => ErrorCode::Conflict,
        E::ImbalancedJournalEntry { .. }
        | E::InvalidStatusTransition { .. }
        | E::InvalidAccountNumber { .. }
        | E::InvalidVatRate { .. }
        | E::InvalidAmount { .. }
        | E::SieFormatError { .. }
        | E::SieValidationError { .. }
        | E::InvalidInput { .. } => ErrorCode::ValidationFailed,
        E::StorageUnavailable { .. } => ErrorCode::StorageUnavailable,
        E::StorageCorrupt(_) => ErrorCode::CorruptData,
        E::StorageUnsupported { .. } => ErrorCode::Unsupported,
        E::PersistenceError(_)
        | E::SerializationError(_)
        | E::Internal { .. }
        | E::Remote { .. } => ErrorCode::InternalError,
    }
}

fn public_server_message(code: ErrorCode) -> &'static str {
    match code {
        ErrorCode::StorageUnavailable => "storage unavailable",
        ErrorCode::Unsupported => "operation not supported by this server",
        ErrorCode::UpstreamUnavailable => "upstream unavailable",
        ErrorCode::CorruptData => "stored data is corrupt",
        ErrorCode::InternalError => "internal server error",
        ErrorCode::NotFound
        | ErrorCode::AlreadyExists
        | ErrorCode::Conflict
        | ErrorCode::ValidationFailed
        | ErrorCode::PeriodLocked
        | ErrorCode::FiscalYearClosed => "request rejected",
    }
}

impl From<&AccountingError> for ApiError {
    fn from(err: &AccountingError) -> Self {
        let code = error_code(err);
        if code.is_client_error() {
            ApiError {
                code,
                message: err.to_string(),
                detail: serde_json::to_value(err).ok(),
            }
        } else {
            ApiError::new(code, public_server_message(code))
        }
    }
}

impl From<ApiError> for AccountingError {
    fn from(e: ApiError) -> Self {
        if e.code.is_client_error() {
            if let Some(Ok(err)) = e.detail.map(serde_json::from_value::<AccountingError>) {
                return err;
            }
        }
        AccountingError::Remote {
            code: e.code.to_string(),
            message: e.message,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ErrorCode as C;

    fn s(v: &str) -> String {
        v.to_string()
    }

    #[rustfmt::skip]
    fn lookup_and_conflict_cases() -> Vec<(AccountingError, ErrorCode)> {
        vec![
            (AccountingError::AccountNotFound { account_number: 1930 }, C::NotFound),
            (AccountingError::JournalEntryNotFound { journal_id: s("j") }, C::NotFound),
            (AccountingError::LedgerTransactionNotFound { transaction_id: s("t") }, C::NotFound),
            (AccountingError::FiscalYearNotFound { year: 2024 }, C::NotFound),
            (AccountingError::NotFound { entity: s("draft"), id: s("x") }, C::NotFound),
            (AccountingError::PeriodLocked { period: s("2024-01") }, C::PeriodLocked),
            (AccountingError::FiscalYearAlreadyClosed { year: 2023 }, C::FiscalYearClosed),
            (AccountingError::AccountAlreadyExists { account_number: 1930 }, C::AlreadyExists),
            (AccountingError::DuplicateVoucherNumber { voucher_number: s("A1") }, C::Conflict),
            (AccountingError::StorageConflict { message: s("overlap") }, C::Conflict),
        ]
    }

    #[rustfmt::skip]
    fn rejection_cases() -> Vec<(AccountingError, ErrorCode)> {
        let rejected = |e| (e, C::ValidationFailed);
        vec![
            rejected(AccountingError::ImbalancedJournalEntry { debits: s("1"), credits: s("2") }),
            rejected(AccountingError::InvalidStatusTransition { from: s("a"), to: s("b") }),
            rejected(AccountingError::InvalidAccountNumber { account_number: 5 }),
            rejected(AccountingError::InvalidVatRate { rate: s("7") }),
            rejected(AccountingError::InvalidAmount { amount: s("x") }),
            rejected(AccountingError::SieFormatError { message: s("m") }),
            rejected(AccountingError::SieValidationError { message: s("m") }),
            rejected(AccountingError::InvalidInput { message: s("voucher 1 was already stornoed by 2") }),
        ]
    }

    fn client_cases() -> Vec<(AccountingError, ErrorCode)> {
        let mut cases = lookup_and_conflict_cases();
        cases.extend(rejection_cases());
        cases
    }

    fn client_errors() -> Vec<AccountingError> {
        client_cases().into_iter().map(|(e, _)| e).collect()
    }

    #[rustfmt::skip]
    fn server_cases() -> Vec<(AccountingError, ErrorCode)> {
        vec![
            (AccountingError::PersistenceError(s("/var/secret/path")), C::InternalError),
            (AccountingError::SerializationError(s("bad json at 3")), C::InternalError),
            (AccountingError::StorageUnavailable { reason: s("disk /dev/sda") }, C::StorageUnavailable),
            (AccountingError::StorageCorrupt(s("row 7")), C::CorruptData),
            (AccountingError::StorageUnsupported { operation: s("import_posted") }, C::Unsupported),
            (AccountingError::Internal { message: s("stack") }, C::InternalError),
            (AccountingError::Remote { code: s("X"), message: s("m") }, C::InternalError),
        ]
    }

    fn server_faults() -> Vec<AccountingError> {
        server_cases().into_iter().map(|(e, _)| e).collect()
    }

    #[test]
    fn test_every_accounting_error_variant_maps_to_expected_code() {
        let cases = [client_cases(), server_cases()].concat();
        assert_eq!(cases.len(), 25);
        for (err, code) in cases {
            assert_eq!(error_code(&err), code, "{err}");
        }
    }

    #[test]
    fn test_every_client_error_round_trips_to_the_identical_variant() {
        for err in client_errors() {
            let json = serde_json::to_string(&ApiError::from(&err)).unwrap();
            let back = AccountingError::from(serde_json::from_str::<ApiError>(&json).unwrap());
            assert_eq!(back, err, "{json}");
        }
    }

    #[test]
    fn test_server_fault_never_carries_detail_or_inner_text() {
        for err in server_faults() {
            let api = ApiError::from(&err);
            assert_eq!(api.detail, None, "{err}");
            for secret in ["/var/secret/path", "row 7", "stack", "bad json", "/dev/sda"] {
                assert!(!api.message.contains(secret), "{}", api.message);
            }
        }
        let api = ApiError::from(&AccountingError::PersistenceError(s("x")));
        assert_eq!(api.message, "internal server error");
    }

    #[test]
    fn test_storage_unavailable_maps_to_503_without_reason_text() {
        let api = ApiError::from(&AccountingError::StorageUnavailable {
            reason: s("disk gone"),
        });
        assert_eq!(api.code.http_status(), 503);
        assert_eq!(api.message, "storage unavailable");
    }

    #[test]
    fn test_api_error_without_detail_becomes_remote_with_code_preserved() {
        let err = AccountingError::from(ApiError::new(C::NotFound, "gone"));
        assert_eq!(
            err,
            AccountingError::Remote {
                code: s("NOT_FOUND"),
                message: s("gone")
            }
        );
    }

    #[test]
    fn test_api_error_with_unknown_detail_variant_falls_back_to_remote() {
        let mut api = ApiError::new(C::NotFound, "gone");
        api.detail = Some(serde_json::json!({"NoSuchVariant": {}}));
        assert_eq!(
            AccountingError::from(api),
            AccountingError::Remote {
                code: s("NOT_FOUND"),
                message: s("gone")
            }
        );
    }

    #[test]
    fn test_server_fault_code_with_forged_detail_is_ignored() {
        let forged =
            serde_json::to_value(AccountingError::InvalidInput { message: s("x") }).unwrap();
        let mut api = ApiError::new(C::InternalError, "internal server error");
        api.detail = Some(forged);
        assert_eq!(
            AccountingError::from(api),
            AccountingError::Remote {
                code: s("INTERNAL_ERROR"),
                message: s("internal server error")
            }
        );
    }
}
