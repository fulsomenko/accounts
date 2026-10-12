use super::table::{fmt_amount, ReportRow, ReportTable};
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::{Saldobalans, SaldobalansRow};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SaldobalansViewModel {
    pub table: ReportTable,
    pub balanced: bool,
}

impl SaldobalansViewModel {
    /// Columns: IB, period debit, period credit, UB. Rows with neither IB nor movement are omitted.
    pub fn from_report(report: &Saldobalans, year: &FiscalYear) -> Self {
        let mut rows: Vec<ReportRow> = report
            .rows
            .iter()
            .filter(|r| !is_idle(r))
            .map(account_row)
            .collect();
        rows.push(ReportRow::total(
            "Summa",
            vec![
                String::new(),
                fmt_amount(report.total_debit),
                fmt_amount(report.total_credit),
                String::new(),
            ],
        ));
        let balanced = report.total_debit == report.total_credit;
        let table = ReportTable {
            title: format!("Saldobalans {}..{}", year.start(), year.end()),
            headers: vec!["Konto", "IB", "Debet", "Kredit", "UB"],
            rows,
            footer: Some(footer(report, balanced)),
        };
        Self { table, balanced }
    }
}

fn footer(report: &Saldobalans, balanced: bool) -> String {
    if balanced {
        return "Debet och kredit balanserar".to_string();
    }
    format!(
        "OBALANS: debet {} kredit {}",
        fmt_amount(report.total_debit),
        fmt_amount(report.total_credit)
    )
}

fn is_idle(row: &SaldobalansRow) -> bool {
    row.opening.is_zero() && row.debit.is_zero() && row.credit.is_zero()
}

fn account_row(row: &SaldobalansRow) -> ReportRow {
    ReportRow::account(
        row.account,
        &row.name,
        vec![
            fmt_amount(row.opening),
            fmt_amount(row.debit),
            fmt_amount(row.credit),
            fmt_amount(row.closing),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::table::RowKind;
    use crate::views::test_fixtures::{acc, ledger, year_2026};

    fn model() -> SaldobalansViewModel {
        let ledger = ledger();
        let year = year_2026();
        SaldobalansViewModel::from_report(&ledger.view().saldobalans(&year), &year)
    }

    fn row_of(model: &SaldobalansViewModel, n: u16) -> Option<&crate::views::table::ReportRow> {
        model.table.rows.iter().find(|r| r.account == Some(acc(n)))
    }

    #[test]
    fn test_saldobalans_rows_sum_debit_equals_credit() {
        let model = model();
        let total = model.table.rows.last().unwrap();
        assert_eq!(total.kind, RowKind::Total);
        assert_eq!(total.columns[1], total.columns[2]);
        assert!(model.balanced);
    }

    #[test]
    fn test_saldobalans_hides_accounts_without_ib_or_movement() {
        let model = model();
        assert!(row_of(&model, 1510).is_none());
        assert!(row_of(&model, 1930).is_some());
    }

    #[test]
    fn test_saldobalans_ub_for_1930_is_23900() {
        let model = model();
        let row = row_of(&model, 1930).unwrap();
        assert_eq!(row.columns[3], "23 900,00");
    }
}
