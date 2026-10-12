use super::{
    closing_account, ClosingError, ARETS_RESULTAT_BR, ARETS_RESULTAT_RR, RESULT_BOOKING_RANGE,
    SKATTESKULD, SKATT_PA_ARETS_RESULTAT,
};
use crate::clock::Clock;
use crate::codes::SeriesCode;
use crate::id_gen::IdGen;
use crate::ids::VoucherId;
use crate::money::Amount;
use crate::period::FiscalYear;
use crate::reports::{presented, Balances};
use crate::voucher::{DraftVoucher, VoucherLine};

/// Pure generator. `balances` must be the account balances at the year end of `year`.
/// Returns 0, 1 or 2 drafts dated the year end, in `series`: first the tax voucher
/// (only when tax > 0), then the result voucher (only when the result after tax is non-zero).
pub fn closing_vouchers(
    year: &FiscalYear,
    balances: &Balances,
    tax: Option<Amount>,
    series: &SeriesCode,
    ids: &dyn IdGen,
    clock: &dyn Clock,
) -> Result<Vec<DraftVoucher>, ClosingError> {
    check_balances_at_year_end(year, balances)?;
    check_no_booked_result(balances)?;
    let tax = tax.unwrap_or(Amount::ZERO);
    if tax.is_negative() {
        return Err(ClosingError::NegativeTax { tax });
    }
    let profit_before_tax: Amount = balances
        .iter()
        .filter(|(n, _)| n.class().is_result_account())
        .map(|(n, a)| presented(n, a))
        .sum();
    let result = profit_before_tax - tax;
    let mut drafts = Vec::new();
    if !tax.is_zero() {
        drafts.push(tax_draft(year, tax, series, ids, clock)?);
    }
    if !result.is_zero() {
        drafts.push(result_draft(year, result, series, ids, clock)?);
    }
    Ok(drafts)
}

fn check_balances_at_year_end(year: &FiscalYear, balances: &Balances) -> Result<(), ClosingError> {
    if balances.as_of() == year.end() && balances.year() == year.id() {
        return Ok(());
    }
    Err(ClosingError::BalancesNotAtYearEnd {
        as_of: balances.as_of(),
        year: year.id(),
        year_end: year.end(),
    })
}

fn check_no_booked_result(balances: &Balances) -> Result<(), ClosingError> {
    match balances
        .iter()
        .find(|(n, _)| RESULT_BOOKING_RANGE.contains(&n.get()))
    {
        Some((account, _)) => Err(ClosingError::ResultAlreadyBooked { account }),
        None => Ok(()),
    }
}

fn new_draft(
    year: &FiscalYear,
    text: &str,
    series: &SeriesCode,
    ids: &dyn IdGen,
    clock: &dyn Clock,
) -> DraftVoucher {
    let id = VoucherId::generate(ids);
    DraftVoucher::new(id, series.clone(), year.end(), text, clock)
}

fn tax_draft(
    year: &FiscalYear,
    tax: Amount,
    series: &SeriesCode,
    ids: &dyn IdGen,
    clock: &dyn Clock,
) -> Result<DraftVoucher, ClosingError> {
    let mut draft = new_draft(year, "Årets skatt", series, ids, clock);
    draft.lines = vec![
        VoucherLine::debit(closing_account(SKATT_PA_ARETS_RESULTAT)?, tax),
        VoucherLine::credit(closing_account(SKATTESKULD)?, tax),
    ];
    Ok(draft)
}

fn result_draft(
    year: &FiscalYear,
    result: Amount,
    series: &SeriesCode,
    ids: &dyn IdGen,
    clock: &dyn Clock,
) -> Result<DraftVoucher, ClosingError> {
    let rr = closing_account(ARETS_RESULTAT_RR)?;
    let br = closing_account(ARETS_RESULTAT_BR)?;
    let mut draft = new_draft(year, "Årets resultat", series, ids, clock);
    draft.lines = if result.is_positive() {
        vec![
            VoucherLine::debit(rr, result),
            VoucherLine::credit(br, result),
        ]
    } else {
        vec![
            VoucherLine::debit(br, -result),
            VoucherLine::credit(rr, -result),
        ]
    };
    Ok(draft)
}
