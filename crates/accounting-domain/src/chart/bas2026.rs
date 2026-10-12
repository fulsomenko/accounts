use super::{parse_chart_csv, Account, ChartParseError};

const BAS2026_CSV: &str = include_str!("../../data/bas2026.csv");

/// The BAS 2026 chart (see data/bas2026.source.txt), ascending by number, all active.
pub fn bas2026() -> Result<Vec<Account>, ChartParseError> {
    parse_chart_csv(BAS2026_CSV)
}

#[cfg(test)]
#[path = "bas2026_tests.rs"]
mod tests;
