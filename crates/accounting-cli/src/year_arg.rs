use crate::error::CliResult;
use crate::resolve::resolve_fiscal_year;
use accounting_domain::period::FiscalYear;
use accounting_service::AccountingOperations;

/// A calendar year naming the fiscal year whose end date falls in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearArg(pub i32);

impl std::str::FromStr for YearArg {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match s.parse::<i32>() {
            Ok(y) if s.len() == 4 && (1900..=2999).contains(&y) => Ok(YearArg(y)),
            _ => Err(format!("expected a four-digit year 1900..=2999, got {s:?}")),
        }
    }
}

impl YearArg {
    /// The fiscal year whose end date falls in `self.0`.
    pub async fn resolve(self, ops: &impl AccountingOperations) -> CliResult<FiscalYear> {
        resolve_fiscal_year(ops, self.0).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_year_arg_rejects_non_numeric() {
        assert!("20x5".parse::<YearArg>().is_err());
    }

    #[test]
    fn test_year_arg_accepts_four_digit_year() {
        assert_eq!("2025".parse::<YearArg>(), Ok(YearArg(2025)));
    }

    #[test]
    fn test_year_arg_rejects_out_of_range_and_short() {
        assert!("1899".parse::<YearArg>().is_err());
        assert!("25".parse::<YearArg>().is_err());
        assert!("+202".parse::<YearArg>().is_err());
    }
}
