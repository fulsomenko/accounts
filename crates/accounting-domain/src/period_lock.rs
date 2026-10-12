use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PeriodLockStatus {
    Active,
    Released,
}

/// A period lock preventing modifications to accounting entries in a date range
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeriodLock {
    pub id: Uuid,
    pub lock_date: NaiveDate,
    pub description: String,
    pub locked_by: String,
    pub locked_at: DateTime<Utc>,
    pub status: PeriodLockStatus,
    pub released_at: Option<DateTime<Utc>>,
    pub released_by: Option<String>,
}

impl PeriodLock {
    pub fn new(
        lock_date: NaiveDate,
        description: impl Into<String>,
        locked_by: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            lock_date,
            description: description.into(),
            locked_by: locked_by.into(),
            locked_at: Utc::now(),
            status: PeriodLockStatus::Active,
            released_at: None,
            released_by: None,
        }
    }

    pub fn is_active(&self) -> bool {
        self.status == PeriodLockStatus::Active
    }

    /// Returns true if a given transaction date falls on or before this lock
    pub fn blocks_date(&self, date: NaiveDate) -> bool {
        self.is_active() && date <= self.lock_date
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_period_lock_is_active_when_created() {
        let lock_date = NaiveDate::from_ymd_opt(2024, 3, 31).unwrap();
        let lock = PeriodLock::new(lock_date, "Q1 lock", "admin");
        assert!(lock.is_active());
        assert_eq!(lock.status, PeriodLockStatus::Active);
    }

    #[test]
    fn test_period_lock_blocks_date_on_or_before_lock_date() {
        let lock_date = NaiveDate::from_ymd_opt(2024, 3, 31).unwrap();
        let lock = PeriodLock::new(lock_date, "Q1 lock", "admin");
        let on_date = NaiveDate::from_ymd_opt(2024, 3, 31).unwrap();
        let before_date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
        assert!(lock.blocks_date(on_date));
        assert!(lock.blocks_date(before_date));
    }

    #[test]
    fn test_period_lock_does_not_block_date_after_lock_date() {
        let lock_date = NaiveDate::from_ymd_opt(2024, 3, 31).unwrap();
        let lock = PeriodLock::new(lock_date, "Q1 lock", "admin");
        let after_date = NaiveDate::from_ymd_opt(2024, 4, 1).unwrap();
        assert!(!lock.blocks_date(after_date));
    }
}
