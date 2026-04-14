use accounting_core::Decimal;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FiscalYearStatus {
    Open,
    Closing,
    Closed,
}

/// A fiscal year (räkenskapsår)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiscalYear {
    pub id: Uuid,
    pub year: i32,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub status: FiscalYearStatus,
    pub created_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    pub closed_by: Option<String>,
}

impl FiscalYear {
    pub fn new(year: i32) -> Self {
        use chrono::NaiveDate;
        Self {
            id: Uuid::new_v4(),
            year,
            start_date: NaiveDate::from_ymd_opt(year, 1, 1).unwrap(),
            end_date: NaiveDate::from_ymd_opt(year, 12, 31).unwrap(),
            status: FiscalYearStatus::Open,
            created_at: Utc::now(),
            closed_at: None,
            closed_by: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.status == FiscalYearStatus::Open
    }

    pub fn contains_date(&self, date: NaiveDate) -> bool {
        date >= self.start_date && date <= self.end_date
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_fiscal_year_new_creates_open_year() {
        let fy = FiscalYear::new(2024);
        assert_eq!(fy.year, 2024);
        assert_eq!(fy.status, FiscalYearStatus::Open);
        assert!(fy.is_open());
        assert!(fy.closed_at.is_none());
    }

    #[test]
    fn test_fiscal_year_contains_date_within_year() {
        let fy = FiscalYear::new(2024);
        let mid_year = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        assert!(fy.contains_date(mid_year));
    }

    #[test]
    fn test_fiscal_year_does_not_contain_date_outside_year() {
        let fy = FiscalYear::new(2024);
        let next_year = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
        let prev_year = NaiveDate::from_ymd_opt(2023, 12, 31).unwrap();
        assert!(!fy.contains_date(next_year));
        assert!(!fy.contains_date(prev_year));
    }
}

/// Summary produced when closing a fiscal year
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiscalYearCloseResult {
    pub fiscal_year: FiscalYear,
    pub total_revenue: Decimal,
    pub total_expenses: Decimal,
    pub net_income: Decimal,
    pub closing_entries_count: u32,
    pub closed_at: DateTime<Utc>,
}
