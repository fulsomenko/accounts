use super::table::{fmt_amount, ReportRow, ReportTable};
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::{ResultatRakning, RrBlock, RrSection};
use accounting_domain::Amount;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ResultatRakningViewModel {
    pub table: ReportTable,
}

impl ResultatRakningViewModel {
    pub fn from_report(report: &ResultatRakning, year: &FiscalYear) -> Self {
        let mut rows: Vec<ReportRow> = report.blocks.iter().flat_map(block_rows).collect();
        rows.push(total("Rörelseresultat", report.rorelseresultat));
        rows.push(total(
            "Resultat efter finansiella poster",
            report.resultat_efter_finansiella_poster,
        ));
        rows.push(total("Resultat före skatt", report.resultat_fore_skatt));
        rows.push(total("Årets resultat", report.arets_resultat));
        let table = ReportTable {
            title: format!("Resultaträkning {}..{}", year.start(), year.end()),
            headers: vec!["Konto", "Belopp"],
            rows,
            footer: None,
        };
        Self { table }
    }
}

fn total(label: &str, amount: Amount) -> ReportRow {
    ReportRow::total(label, vec![fmt_amount(amount)])
}

fn block_rows(block: &RrBlock) -> Vec<ReportRow> {
    let name = section_name(block.section);
    let mut rows = vec![ReportRow::header(name)];
    rows.extend(
        block.lines.iter().map(|line| {
            ReportRow::account(line.account, &line.name, vec![fmt_amount(line.amount)])
        }),
    );
    rows.push(ReportRow::subtotal(
        &format!("Summa {}", name.to_lowercase()),
        vec![fmt_amount(block.total)],
    ));
    rows
}

fn section_name(section: RrSection) -> &'static str {
    match section {
        RrSection::OperatingIncome => "Rörelsens intäkter",
        RrSection::OperatingExpenses => "Rörelsens kostnader",
        RrSection::FinancialItems => "Finansiella poster",
        RrSection::Appropriations => "Bokslutsdispositioner",
        RrSection::Tax => "Skatt",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::test_fixtures::{acc, ledger, year_2026};

    fn model() -> ResultatRakningViewModel {
        let ledger = ledger();
        let year = year_2026();
        ResultatRakningViewModel::from_report(&ledger.view().resultatrakning(&year), &year)
    }

    #[test]
    fn test_resultatrakning_shows_costs_and_result_minus_900() {
        let model = model();
        let rows = &model.table.rows;
        assert!(rows.iter().any(|r| r.account == Some(acc(6540))));
        assert!(rows.iter().any(|r| r.account == Some(acc(6570))));
        let result = rows.iter().find(|r| r.label == "Årets resultat").unwrap();
        assert_eq!(result.columns, vec!["-900,00".to_string()]);
    }

    #[test]
    fn test_resultatrakning_excludes_balance_accounts() {
        let model = model();
        let balance_rows = model
            .table
            .rows
            .iter()
            .filter_map(|r| r.account)
            .filter(|a| a.get() < 3000)
            .count();
        assert_eq!(balance_rows, 0);
    }
}
