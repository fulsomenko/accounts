use crate::codes::SeriesCode;
use crate::ids::FiscalYearId;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Verifikationsnummer: gap-free sequence per fiscal year and series.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct VoucherNumber {
    pub series: SeriesCode,
    pub year: FiscalYearId,
    pub seq: u32,
}

impl fmt::Display for VoucherNumber {
    // The year is left out because SIE #VER writes series and number separately.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.series, self.seq)
    }
}
