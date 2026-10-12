pub mod error;

pub use chrono::{DateTime, NaiveDate, Utc};
pub use error::{AccountingError, AccountingResult};
pub use rust_decimal::Decimal;
pub use uuid::Uuid;

/// The workspace version every binary reports on `/health` and compares on probe.
pub const ACCOUNTING_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod version_tests {
    #[test]
    fn test_accounting_version_is_a_semver_string() {
        let parts: Vec<&str> = super::ACCOUNTING_VERSION.split('.').collect();
        assert_eq!(parts.len(), 3);
        assert!(parts.iter().all(|p| p.parse::<u32>().is_ok()));
    }
}
