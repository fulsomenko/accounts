use super::table::{fmt_amount, ReportRow, ReportTable};
use accounting_domain::moms::{moms_ruta_label, MomsReconciliation, Momsdeklaration};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MomsViewModel {
    pub table: ReportTable,
    pub reconciliation: Option<String>,
}

impl MomsViewModel {
    pub fn from_report(report: &Momsdeklaration) -> Self {
        let mut rows: Vec<ReportRow> = report
            .boxes
            .iter()
            .map(|(ruta, amount)| {
                let label = format!("{} {}", ruta.code(), moms_ruta_label(*ruta));
                ReportRow::subtotal(&label, vec![fmt_amount(*amount)])
            })
            .collect();
        let label = format!("49 {}", moms_ruta_label(accounting_domain::MomsRuta::R49));
        rows.push(ReportRow::total(&label, vec![fmt_amount(report.box_49)]));
        let reconciliation = report.reconciliation();
        let reconciliation = (!reconciliation.is_reconciled()).then(|| describe(&reconciliation));
        let table = ReportTable {
            title: format!("Moms {}..{}", report.period.start, report.period.end),
            headers: vec!["Ruta", "Belopp"],
            rows,
            footer: reconciliation.clone(),
        };
        Self {
            table,
            reconciliation,
        }
    }
}

fn describe(r: &MomsReconciliation) -> String {
    let mut text = format!(
        "Avstämning 2600-2649: ruta 49 {}, nettorörelse {}, differens {}",
        fmt_amount(r.box_49),
        fmt_amount(r.vat_range_net),
        fmt_amount(r.difference)
    );
    if !r.unmapped_vat_accounts.is_empty() {
        let accounts: Vec<String> = r
            .unmapped_vat_accounts
            .iter()
            .map(|a| a.to_string())
            .collect();
        text.push_str(&format!("; konton utan ruta: {}", accounts.join(", ")));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::test_fixtures::{acc, full_year, ledger, unmapped_vat_ledger};

    fn model() -> MomsViewModel {
        let ledger = ledger();
        MomsViewModel::from_report(&ledger.view().momsdeklaration(full_year()).unwrap())
    }

    fn column_of(model: &MomsViewModel, prefix: &str) -> String {
        let row = model
            .table
            .rows
            .iter()
            .find(|r| r.label.starts_with(prefix))
            .unwrap();
        row.columns[0].clone()
    }

    #[test]
    fn test_moms_box_48_shows_input_vat_200() {
        assert_eq!(column_of(&model(), "48 "), "200,00");
    }

    #[test]
    fn test_moms_box_49_is_minus_200() {
        assert_eq!(column_of(&model(), "49 "), "-200,00");
    }

    #[test]
    fn test_moms_reconciliation_absent_when_balanced() {
        assert_eq!(model().reconciliation, None);
    }

    #[test]
    fn test_moms_reconciliation_line_present_when_26xx_differs() {
        let ledger = unmapped_vat_ledger();
        let report = ledger.view().momsdeklaration(full_year()).unwrap();
        let reconciliation = report.reconciliation();
        assert_eq!(reconciliation.difference, "25.00".parse().unwrap());
        assert_eq!(reconciliation.unmapped_vat_accounts, vec![acc(2611)]);
        let line = MomsViewModel::from_report(&report).reconciliation.unwrap();
        assert!(line.contains("25,00"), "line was {line}");
        assert!(line.contains("2611"), "line was {line}");
    }
}
