use super::import_checks::account_number;
use super::model::{BalanceKind, Sie4Document};
use super::to_domain::ImportContext;
use crate::clock::Clock;
use crate::codes::SeriesCode;
use crate::id_gen::IdGen;
use crate::ids::VoucherId;
use crate::money::Amount;
use crate::period::FiscalYear;
use crate::reports::LedgerView;
use crate::voucher::{DraftVoucher, VoucherLine};
use crate::AccountNumber;
use accounting_core::AccountingResult;
use chrono::NaiveDate;
use std::collections::BTreeMap;

type Rows = Vec<(AccountNumber, Amount)>;

/// Plans the opening-balance draft for the file's current year, or compares the file's
/// opening balances with the ledger when earlier vouchers already exist.
pub(crate) fn plan_opening_balance(
    doc: &Sie4Document,
    ctx: &ImportContext<'_>,
    ids: &dyn IdGen,
    clock: &dyn Clock,
    warnings: &mut Vec<String>,
) -> AccountingResult<Option<DraftVoucher>> {
    let Some(rar) = doc.years.iter().find(|y| y.index == 0) else {
        return Ok(None);
    };
    let year = ctx
        .years
        .iter()
        .find(|y| y.start() == rar.start && y.end() == rar.end);
    let rows = opening_rows(doc)?;
    let (Some(year), false) = (year, rows.is_empty()) else {
        return Ok(None);
    };
    if ctx.posted.iter().any(|v| v.date() < year.start()) {
        warn_on_mismatch(&rows, ctx, year, warnings);
        return Ok(None);
    }
    Ok(Some(opening_draft(
        &rows,
        year.start(),
        ids,
        clock,
        warnings,
    )))
}

fn opening_rows(doc: &Sie4Document) -> AccountingResult<Rows> {
    doc.balances
        .iter()
        .filter(|b| b.kind == BalanceKind::Ib && b.year_index == 0 && !b.amount.is_zero())
        .map(|b| Ok((account_number(b.account)?, b.amount)))
        .collect()
}

fn warn_on_mismatch(
    rows: &Rows,
    ctx: &ImportContext<'_>,
    year: &FiscalYear,
    warnings: &mut Vec<String>,
) {
    let ledger = LedgerView::new(ctx.posted, ctx.chart, ctx.years).opening_balances(year);
    let mut pairs: BTreeMap<AccountNumber, (Amount, Amount)> = BTreeMap::new();
    for (account, amount) in ledger.iter() {
        pairs.entry(account).or_default().1 = amount;
    }
    for (account, amount) in rows {
        pairs.entry(*account).or_default().0 = *amount;
    }
    for (account, (file, held)) in pairs.into_iter().filter(|(_, (f, l))| f != l) {
        warnings.push(format!(
            "opening balance of account {account} differs: file {file}, ledger {held}"
        ));
    }
}

fn opening_draft(
    rows: &Rows,
    start: NaiveDate,
    ids: &dyn IdGen,
    clock: &dyn Clock,
    warnings: &mut Vec<String>,
) -> DraftVoucher {
    let series = SeriesCode::opening_balances();
    let mut draft = DraftVoucher::new(
        VoucherId::generate(ids),
        series,
        start,
        "Ingående balanser (SIE-import)",
        clock,
    );
    for (account, amount) in rows {
        draft.lines.push(if amount.is_positive() {
            VoucherLine::debit(*account, *amount)
        } else {
            VoucherLine::credit(*account, amount.abs())
        });
    }
    let difference: Amount = rows.iter().map(|(_, a)| *a).sum();
    if !difference.is_zero() {
        warnings.push(format!(
            "opening balance rows do not sum to zero: difference {difference}"
        ));
    }
    draft
}
