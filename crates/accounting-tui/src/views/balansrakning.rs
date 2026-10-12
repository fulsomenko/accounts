use super::table::{fmt_amount, ReportRow, ReportTable};
use accounting_domain::reports::{BalansRakning, StatementLine};
use accounting_domain::Amount;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BalansRakningViewModel {
    pub table: ReportTable,
    pub balances: bool,
}

impl BalansRakningViewModel {
    pub fn from_report(report: &BalansRakning) -> Self {
        let mut rows = section(
            "Tillgångar",
            &report.assets,
            "Summa tillgångar",
            report.total_assets,
        );
        rows.extend(equity_and_liabilities(report));
        let balances = report.is_balanced();
        let table = ReportTable {
            title: format!("Balansräkning per {}", report.as_of),
            headers: vec!["Konto", "Belopp"],
            rows,
            footer: Some(footer(report)),
        };
        Self { table, balances }
    }
}

fn footer(report: &BalansRakning) -> String {
    if report.is_balanced() {
        "Tillgångar = eget kapital + skulder".to_string()
    } else {
        format!("OBALANS: differens {}", fmt_amount(report.difference()))
    }
}

fn equity_and_liabilities(report: &BalansRakning) -> Vec<ReportRow> {
    let mut rows = vec![ReportRow::header("Eget kapital och skulder")];
    rows.extend(lines(&report.equity));
    rows.push(single("Årets resultat", report.arets_resultat));
    if !report.prior_years_unbooked_result.is_zero() {
        rows.push(single(
            "Ej bokfört resultat tidigare år",
            report.prior_years_unbooked_result,
        ));
    }
    let equity = fmt_amount(report.total_equity);
    rows.push(ReportRow::subtotal("Summa eget kapital", vec![equity]));
    rows.extend(lines(&report.liabilities));
    let liabilities = fmt_amount(report.total_liabilities);
    rows.push(ReportRow::subtotal("Summa skulder", vec![liabilities]));
    rows
}

fn single(label: &str, amount: Amount) -> ReportRow {
    ReportRow::subtotal(label, vec![fmt_amount(amount)])
}

fn section(title: &str, items: &[StatementLine], sum: &str, total: Amount) -> Vec<ReportRow> {
    let mut rows = vec![ReportRow::header(title)];
    rows.extend(lines(items));
    rows.push(ReportRow::total(sum, vec![fmt_amount(total)]));
    rows
}

fn lines(items: &[StatementLine]) -> impl Iterator<Item = ReportRow> + '_ {
    items
        .iter()
        .filter(|l| !l.amount.is_zero())
        .map(|l| ReportRow::account(l.account, &l.name, vec![fmt_amount(l.amount)]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::test_fixtures::{d, ledger};

    fn model() -> BalansRakningViewModel {
        let ledger = ledger();
        let report = ledger.view().balansrakning(d(2026, 12, 31)).unwrap();
        BalansRakningViewModel::from_report(&report)
    }

    #[test]
    fn test_balansrakning_assets_equal_equity_plus_liabilities() {
        let model = model();
        assert!(model.balances);
        let result = model
            .table
            .rows
            .iter()
            .find(|r| r.label == "Årets resultat")
            .unwrap();
        assert_eq!(result.columns, vec!["-900,00".to_string()]);
    }

    #[test]
    fn test_balansrakning_title_shows_as_of_date() {
        assert!(model().table.title.contains("2026-12-31"));
    }
}
