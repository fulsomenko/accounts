use super::import_checks::{
    account_number, check_company, check_rar, check_sequences, invalid, plan_accounts,
};
use super::model::{Sie4Document, Sie4Voucher};
use super::opening_balance::plan_opening_balance;
use crate::chart::Account;
use crate::clock::Clock;
use crate::codes::SeriesCode;
use crate::id_gen::IdGen;
use crate::ids::VoucherId;
use crate::period::FiscalYear;
use crate::settings::CompanySettings;
use crate::voucher::{DraftVoucher, PostedVoucher, PostingCheck, VoucherLine, VoucherNumber};
use crate::AccountNumber;
use accounting_core::{AccountingError, AccountingResult};
use chrono::NaiveDate;
use std::collections::HashSet;

/// The ledger state a SIE file is planned against.
pub struct ImportContext<'a> {
    pub settings: &'a CompanySettings,
    pub chart: &'a [Account],
    pub years: &'a [FiscalYear],
    pub posted: &'a [PostedVoucher],
}

/// A numbered file voucher that keeps its original series and number.
#[derive(Debug, Clone)]
pub struct ImportedVoucher {
    pub number: VoucherNumber,
    pub draft: DraftVoucher,
    pub registered_on: Option<NaiveDate>,
    pub sign: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ImportPlan {
    pub new_accounts: Vec<Account>,
    /// Sorted per (year, series) by seq ascending: the order to hand to the port.
    pub posted: Vec<ImportedVoucher>,
    pub drafts: Vec<DraftVoucher>,
    pub warnings: Vec<String>,
}

/// Validates the whole file against the ledger and returns what an import would write.
pub fn plan_import(
    doc: &Sie4Document,
    ctx: &ImportContext<'_>,
    ids: &dyn IdGen,
    clock: &dyn Clock,
) -> AccountingResult<ImportPlan> {
    let mut warnings = Vec::new();
    check_company(doc, ctx.settings, &mut warnings)?;
    check_rar(doc, ctx.years)?;
    let new_accounts = plan_accounts(doc, ctx.chart, &mut warnings)?;
    let accounts: Vec<Account> = ctx.chart.iter().chain(&new_accounts).cloned().collect();
    let mut plan = ImportPlan {
        new_accounts,
        warnings,
        ..ImportPlan::default()
    };
    plan_vouchers(doc, ctx, &accounts, ids, clock, &mut plan)?;
    check_sequences(&plan.posted, ctx.posted, ctx.years)?;
    plan.posted.sort_by(|a, b| a.number.cmp(&b.number));
    warn_missing_vat_codes(&mut plan, &accounts);
    warn_ignored_dimensions(doc, &mut plan.warnings);
    let opening = plan_opening_balance(doc, ctx, ids, clock, &mut plan.warnings)?;
    plan.drafts.extend(opening);
    Ok(plan)
}

fn plan_vouchers(
    doc: &Sie4Document,
    ctx: &ImportContext<'_>,
    accounts: &[Account],
    ids: &dyn IdGen,
    clock: &dyn Clock,
    plan: &mut ImportPlan,
) -> AccountingResult<()> {
    let check = PostingCheck {
        accounts,
        years: ctx.years,
        settings: ctx.settings,
        storno_original: None,
    };
    for voucher in &doc.vouchers {
        plan_voucher(voucher, ctx, &check, ids, clock, plan)?;
    }
    Ok(())
}

fn voucher_label(v: &Sie4Voucher) -> String {
    match v.number {
        Some(n) => format!("{}{n}", v.series),
        None => format!("voucher dated {}", v.date),
    }
}

fn prefixed(label: &str, error: AccountingError) -> AccountingError {
    let message = match error {
        AccountingError::InvalidInput { message } => message,
        other => other.to_string(),
    };
    invalid(format!("{label}: {message}"))
}

fn resolve_series(v: &Sie4Voucher, default: &SeriesCode) -> AccountingResult<SeriesCode> {
    match v.number {
        Some(_) => SeriesCode::new(&v.series),
        None => Ok(SeriesCode::new(&v.series).unwrap_or_else(|_| default.clone())),
    }
}

fn plan_voucher(
    v: &Sie4Voucher,
    ctx: &ImportContext<'_>,
    check: &PostingCheck<'_>,
    ids: &dyn IdGen,
    clock: &dyn Clock,
    plan: &mut ImportPlan,
) -> AccountingResult<()> {
    let label = voucher_label(v);
    let series =
        resolve_series(v, &ctx.settings.default_series).map_err(|e| prefixed(&label, e))?;
    let draft = to_draft(v, &label, series.clone(), ids, clock, &mut plan.warnings)
        .map_err(|e| prefixed(&label, e))?;
    let year = draft
        .validate(check)
        .map_err(|e| prefixed(&label, e.into()))?;
    match v.number {
        Some(seq) => plan.posted.push(ImportedVoucher {
            number: VoucherNumber { series, year, seq },
            draft,
            registered_on: v.registered_on,
            sign: v.sign.clone(),
        }),
        None => plan.drafts.push(draft),
    }
    Ok(())
}

fn to_draft(
    v: &Sie4Voucher,
    label: &str,
    series: SeriesCode,
    ids: &dyn IdGen,
    clock: &dyn Clock,
    warnings: &mut Vec<String>,
) -> AccountingResult<DraftVoucher> {
    let mut draft = DraftVoucher::new(VoucherId::generate(ids), series, v.date, &v.text, clock);
    for (i, t) in v.transactions.iter().enumerate() {
        let position = i + 1;
        if let Some(date) = t.date.filter(|d| *d != v.date) {
            return Err(invalid(format!(
                "line {position} has transaction date {date} different from the voucher date {}",
                v.date
            )));
        }
        let account = account_number(t.account)?;
        if t.amount.is_zero() {
            warnings.push(format!(
                "{label}: line {position} on account {account} has a zero amount and was dropped"
            ));
            continue;
        }
        draft
            .lines
            .push(line_for(account, t.amount, t.text.as_deref()));
    }
    Ok(draft)
}

fn line_for(account: AccountNumber, amount: crate::Amount, text: Option<&str>) -> VoucherLine {
    let line = if amount.is_positive() {
        VoucherLine::debit(account, amount)
    } else {
        VoucherLine::credit(account, amount.abs())
    };
    match text {
        Some(t) => line.with_description(t),
        None => line,
    }
}

fn warn_missing_vat_codes(plan: &mut ImportPlan, accounts: &[Account]) {
    let vat_accounts: HashSet<AccountNumber> = accounts
        .iter()
        .filter(|a| a.vat_box.is_some())
        .map(|a| a.number)
        .collect();
    let drafts = plan.posted.iter().map(|v| &v.draft).chain(&plan.drafts);
    let hit = drafts
        .flat_map(|d| &d.lines)
        .any(|l| vat_accounts.contains(&l.account));
    if hit {
        plan.warnings.push(
            "imported lines carry no VAT code; momsdeklaration base boxes will not include them"
                .to_string(),
        );
    }
}

fn warn_ignored_dimensions(doc: &Sie4Document, warnings: &mut Vec<String>) {
    let any = doc
        .vouchers
        .iter()
        .flat_map(|v| &v.transactions)
        .any(|t| t.has_objects);
    if any {
        warnings
            .push("dimensions/objects ignored: #TRANS object lists are not imported".to_string());
    }
}
