use super::MomsError;
use crate::period::FiscalYear;
use crate::reports::DateRange;
use crate::settings::VatPeriod;
use chrono::{Datelike, Months, NaiveDate};

/// Monthly: calendar month. Quarterly: calendar quarter. Yearly: the fiscal year.
/// Errors with `DateOutsideYear` when `year` does not contain `date`.
pub fn moms_period_containing(
    date: NaiveDate,
    vat_period: VatPeriod,
    year: &FiscalYear,
) -> Result<DateRange, MomsError> {
    let outside = MomsError::DateOutsideYear {
        date,
        year: year.id(),
    };
    if !year.contains(date) {
        return Err(outside);
    }
    let months = match vat_period {
        VatPeriod::Yearly => return Ok(DateRange::of_year(year)),
        VatPeriod::Monthly => 1,
        VatPeriod::Quarterly => 3,
    };
    calendar_block(date, months).ok_or(outside)
}

fn calendar_block(date: NaiveDate, months: u32) -> Option<DateRange> {
    let first_month = (date.month0() / months) * months + 1;
    let start = NaiveDate::from_ymd_opt(date.year(), first_month, 1)?;
    let end = start.checked_add_months(Months::new(months))?.pred_opt()?;
    Some(DateRange { start, end })
}

/// Every period from the one containing `year.start()` to the one containing `year.end()`, in order.
pub fn moms_periods_in_year(year: &FiscalYear, vat_period: VatPeriod) -> Vec<DateRange> {
    let mut periods = Vec::new();
    let mut cursor = Some(year.start());
    while let Some(date) = cursor.filter(|d| *d <= year.end()) {
        let Ok(period) = moms_period_containing(date, vat_period, year) else {
            break;
        };
        cursor = period.end.succ_opt();
        periods.push(period);
    }
    periods
}
