use crate::operations::AccountingOperations;
use accounting_core::AccountingResult;
use accounting_domain::moms::{
    moms_ruta_label, parse_moms_period, MomsPeriod, MomsRuta, Momsdeklaration,
};
use accounting_domain::settings::CompanySettings;
use accounting_domain::Amount;
use chrono::NaiveDate;
use serde::Serialize;

/// One momsdeklaration addressed by period label, shared by CLI, MCP and TUI.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MomsReport {
    pub period: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub company_name: String,
    pub org_number: String,
    pub boxes: Vec<MomsBoxLine>,
    pub reconciliation: MomsReconciliationView,
}

/// One box of the form with its exact amount and the whole-kronor figure.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MomsBoxLine {
    #[serde(rename = "box")]
    pub code: String,
    pub label: String,
    pub amount: Amount,
    pub kronor: Amount,
}

/// Box 49 checked against the net movement on the 26xx accounts.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MomsReconciliationView {
    pub vat_range_net: Amount,
    pub box_49: Amount,
    pub difference: Amount,
    pub unmapped_vat_accounts: Vec<u16>,
    pub reconciled: bool,
}

/// Pure assembly: all 29 boxes in `MomsRuta::ALL` order, zero boxes included.
pub fn moms_report_from(
    decl: &Momsdeklaration,
    period: &MomsPeriod,
    settings: &CompanySettings,
) -> MomsReport {
    let rec = decl.reconciliation();
    MomsReport {
        period: period.label.clone(),
        start: period.range.start,
        end: period.range.end,
        company_name: settings.name.clone(),
        org_number: settings.org_number.to_string(),
        boxes: MomsRuta::ALL.iter().map(|r| box_line(decl, *r)).collect(),
        reconciliation: MomsReconciliationView {
            vat_range_net: rec.vat_range_net,
            box_49: rec.box_49,
            difference: rec.difference,
            unmapped_vat_accounts: rec.unmapped_vat_accounts.iter().map(|a| a.get()).collect(),
            reconciled: rec.is_reconciled(),
        },
    }
}

fn box_line(decl: &Momsdeklaration, ruta: MomsRuta) -> MomsBoxLine {
    let (amount, kronor) = match ruta {
        MomsRuta::R49 => (decl.box_49, decl.box_49_kronor()),
        r => (decl.get(r), decl.kronor(r)),
    };
    MomsBoxLine {
        code: ruta.to_string(),
        label: moms_ruta_label(ruta).to_string(),
        amount,
        kronor,
    }
}

/// Loads settings and fiscal years through the trait and parses the label.
pub async fn resolve_moms_period<O: AccountingOperations + ?Sized>(
    ops: &O,
    label: &str,
) -> AccountingResult<MomsPeriod> {
    let settings = ops.get_settings().await?;
    let years = ops.list_fiscal_years().await?;
    parse_moms_period(label, settings.vat_period, &years)
}

/// `resolve_moms_period`, then `momsdeklaration` over its range, then `moms_report_from`.
pub async fn moms_report<O: AccountingOperations + ?Sized>(
    ops: &O,
    label: &str,
) -> AccountingResult<MomsReport> {
    let period = resolve_moms_period(ops, label).await?;
    let decl = ops.momsdeklaration(period.range).await?;
    let settings = ops.get_settings().await?;
    Ok(moms_report_from(&decl, &period, &settings))
}
