use chrono::{Datelike, NaiveDate};
use std::fmt;

/// The `ÅÅÅÅPn` suffix of a blankett identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlankettPeriod {
    pub year: i32,
    pub period: u8,
}

impl BlankettPeriod {
    /// P1 = end in Jan-Apr, P2 = May-Jun, P3 = Jul-Aug, P4 = Sep-Dec (INK2 table, field 7012).
    pub fn from_year_end(end: NaiveDate) -> Self {
        let period = match end.month() {
            1..=4 => 1,
            5..=6 => 2,
            7..=8 => 3,
            _ => 4,
        };
        BlankettPeriod {
            year: end.year(),
            period,
        }
    }
}

impl fmt::Display for BlankettPeriod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}P{}", self.year, self.period)
    }
}
