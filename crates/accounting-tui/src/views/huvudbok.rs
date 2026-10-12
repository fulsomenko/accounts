use super::table::{fmt_amount, ReportRow, ReportTable};
use accounting_domain::chart::Account;
use accounting_domain::reports::{presented, Huvudbok, HuvudbokRow};
use accounting_domain::{AccountNumber, Amount};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HuvudbokViewModel {
    pub table: ReportTable,
}

impl HuvudbokViewModel {
    /// Balances are shown in the account's presented sign, as the accounts view does.
    pub fn from_report(report: &Huvudbok, account: &Account) -> Self {
        let rows = report
            .rows
            .iter()
            .map(|row| ledger_row(report.account, row))
            .collect();
        let footer = format!(
            "Ingående balans {}   Utgående balans {}",
            fmt_amount(presented(report.account, report.opening)),
            fmt_amount(presented(report.account, report.closing))
        );
        let table = ReportTable {
            title: format!(
                "Huvudbok {} {}  {}..{}",
                account.number, account.name, report.range.start, report.range.end
            ),
            headers: vec!["Datum  Ver  Text", "Debet", "Kredit", "Saldo"],
            rows,
            footer: Some(footer),
        };
        Self { table }
    }
}

fn blank_if_zero(amount: Amount) -> String {
    if amount.is_zero() {
        String::new()
    } else {
        fmt_amount(amount)
    }
}

fn ledger_row(account: AccountNumber, row: &HuvudbokRow) -> ReportRow {
    let label = format!("{}  {}  {}", row.date, row.number, row.text);
    ReportRow::subtotal(
        &label,
        vec![
            blank_if_zero(row.debit),
            blank_if_zero(row.credit),
            fmt_amount(presented(account, row.balance)),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::test_fixtures::{acc, chart, full_year, ledger};

    fn model() -> HuvudbokViewModel {
        let ledger = ledger();
        let report = ledger.view().huvudbok(acc(1930), full_year()).unwrap();
        let account = chart().into_iter().find(|a| a.number == acc(1930)).unwrap();
        HuvudbokViewModel::from_report(&report, &account)
    }

    #[test]
    fn test_huvudbok_running_balance_ends_at_ub() {
        let model = model();
        let last = model.table.rows.last().unwrap();
        assert_eq!(last.columns[2], "23 900,00");
    }

    #[test]
    fn test_huvudbok_rows_in_date_then_number_order() {
        let model = model();
        let labels: Vec<&str> = model.table.rows.iter().map(|r| r.label.as_str()).collect();
        let dates: Vec<&str> = labels.iter().map(|l| &l[..10]).collect();
        assert_eq!(dates, vec!["2026-01-10", "2026-02-01", "2026-02-15"]);
    }
}
