use chrono::{DateTime, Utc};

/// Port: provides the current UTC time for domain logic.
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}

/// Test double: always returns the instant it was built with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedClock(DateTime<Utc>);

impl FixedClock {
    /// Creates a clock that always returns the given instant.
    pub const fn new(at: DateTime<Utc>) -> FixedClock {
        FixedClock(at)
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_clock_returns_same_instant() {
        let instant = DateTime::parse_from_rfc3339("2026-10-12T10:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let clock = FixedClock::new(instant);

        assert_eq!(clock.now(), instant);
        assert_eq!(clock.now(), instant);
    }
}
