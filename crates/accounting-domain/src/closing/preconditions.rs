use super::{
    closing_account, ClosingError, ARETS_RESULTAT_BR, ARETS_RESULTAT_RR, RESULT_BOOKING_RANGE,
};
use crate::period::{postable_year, FiscalYear};
use crate::reports::LedgerView;
use crate::settings::CompanySettings;
use crate::voucher::DraftVoucher;

/// Checks in a fixed order: year open, no earlier open year, no drafts dated in the
/// year, no booked result, year end postable, closing accounts present and active.
pub fn year_close_preconditions(
    view: &LedgerView<'_>,
    year: &FiscalYear,
    drafts: &[DraftVoucher],
    settings: &CompanySettings,
) -> Result<(), ClosingError> {
    check_open(year)?;
    check_no_earlier_open(view, year)?;
    check_no_drafts(drafts, year)?;
    check_no_booked_result(view, year)?;
    check_year_end_postable(view, year, settings)?;
    check_closing_accounts(view)
}

fn check_open(year: &FiscalYear) -> Result<(), ClosingError> {
    if year.is_open() {
        return Ok(());
    }
    Err(ClosingError::YearNotOpen { year: year.id() })
}

fn check_no_earlier_open(view: &LedgerView<'_>, year: &FiscalYear) -> Result<(), ClosingError> {
    let earliest = view
        .years
        .iter()
        .filter(|other| other.is_open() && other.end() < year.start())
        .min_by_key(|other| other.end());
    match earliest {
        Some(other) => Err(ClosingError::EarlierYearOpen { year: other.id() }),
        None => Ok(()),
    }
}

fn check_no_drafts(drafts: &[DraftVoucher], year: &FiscalYear) -> Result<(), ClosingError> {
    let count = drafts.iter().filter(|d| year.contains(d.date)).count();
    if count == 0 {
        return Ok(());
    }
    Err(ClosingError::DraftsInYear { count })
}

fn check_no_booked_result(view: &LedgerView<'_>, year: &FiscalYear) -> Result<(), ClosingError> {
    let booked = view
        .vouchers
        .iter()
        .filter(|v| year.contains(v.date()))
        .flat_map(|v| v.lines())
        .find(|l| RESULT_BOOKING_RANGE.contains(&l.account.get()));
    match booked {
        Some(line) => Err(ClosingError::ResultAlreadyBooked {
            account: line.account,
        }),
        None => Ok(()),
    }
}

fn check_year_end_postable(
    view: &LedgerView<'_>,
    year: &FiscalYear,
    settings: &CompanySettings,
) -> Result<(), ClosingError> {
    postable_year(year.end(), view.years, settings)
        .map(|_| ())
        .map_err(|source| ClosingError::YearEndNotPostable { source })
}

fn check_closing_accounts(view: &LedgerView<'_>) -> Result<(), ClosingError> {
    for number in [ARETS_RESULTAT_BR, ARETS_RESULTAT_RR] {
        let account = closing_account(number)?;
        let active = view
            .accounts
            .iter()
            .any(|a| a.number == account && a.active);
        if !active {
            return Err(ClosingError::ClosingAccountMissing { number });
        }
    }
    Ok(())
}
