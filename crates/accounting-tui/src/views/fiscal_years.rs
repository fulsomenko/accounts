use super::table::{ReportRow, ReportTable};
use accounting_domain::period::{FiscalYear, FiscalYearStatus};
use accounting_domain::settings::CompanySettings;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FiscalYearsViewModel {
    pub table: ReportTable,
}

impl FiscalYearsViewModel {
    pub fn from_years(years: &[FiscalYear], settings: &CompanySettings) -> Self {
        let mut sorted: Vec<&FiscalYear> = years.iter().collect();
        sorted.sort_by_key(|y| y.start());
        let rows = sorted
            .into_iter()
            .map(|y| {
                let label = format!("{}..{}", y.start(), y.end());
                let status = match y.status() {
                    FiscalYearStatus::Open => "Öppet",
                    FiscalYearStatus::Closed => "Stängt",
                };
                ReportRow::subtotal(&label, vec![status.to_string()])
            })
            .collect();
        let locked = settings
            .locked_through()
            .map_or_else(|| "ingen".to_string(), |d| d.to_string());
        let table = ReportTable {
            title: format!("Räkenskapsår  låst t.o.m. {locked}"),
            headers: vec!["Period", "Status"],
            rows,
            footer: None,
        };
        Self { table }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::test_fixtures::{settings, years};

    #[test]
    fn test_fiscal_years_list_marks_locked_through_and_closed() {
        let model = FiscalYearsViewModel::from_years(&years(), &settings());
        assert!(model.table.title.contains("2025-12-31"));
        let status = |prefix: &str| {
            let row = model
                .table
                .rows
                .iter()
                .find(|r| r.label.starts_with(prefix))
                .unwrap();
            row.columns[0].clone()
        };
        assert_eq!(status("2025-01-01"), "Stängt");
        assert_eq!(status("2026-01-01"), "Öppet");
    }
}
