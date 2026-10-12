use crate::moms::moms_period_containing;
use crate::period::{year_containing, FiscalYear};
use crate::reports::DateRange;
use crate::settings::VatPeriod;
use accounting_core::{AccountingError, AccountingResult};
use chrono::{Datelike, NaiveDate};

/// A redovisningsperiod addressed by its label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MomsPeriod {
    /// Normalised input: "2026-Q1", "2026-02", "2026".
    pub label: String,
    pub range: DateRange,
}

fn invalid(message: String) -> AccountingError {
    AccountingError::InvalidInput { message }
}

fn expected_form(vp: VatPeriod) -> &'static str {
    match vp {
        VatPeriod::Monthly => "YYYY-MM (vat_period is monthly)",
        VatPeriod::Quarterly => "YYYY-Qn (vat_period is quarterly)",
        VatPeriod::Yearly => "YYYY (vat_period is yearly)",
    }
}

fn four_digit_year(s: &str) -> Option<i32> {
    if s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

fn parse_month(input: &str) -> Option<(String, NaiveDate)> {
    let (year, month) = input.split_once('-')?;
    let month_digits = month.len() == 2 && month.bytes().all(|b| b.is_ascii_digit());
    let anchor = NaiveDate::from_ymd_opt(four_digit_year(year)?, month.parse().ok()?, 1)?;
    month_digits.then(|| (input.to_string(), anchor))
}

fn parse_quarter(input: &str) -> Option<(String, NaiveDate)> {
    let (year, quarter) = input.split_once('-')?;
    let year = four_digit_year(year)?;
    let number = match quarter.as_bytes() {
        [b'Q' | b'q', n @ b'1'..=b'4'] => u32::from(n - b'0'),
        _ => return None,
    };
    let anchor = NaiveDate::from_ymd_opt(year, (number - 1) * 3 + 1, 1)?;
    Some((format!("{year}-Q{number}"), anchor))
}

fn resolve_calendar(
    label: String,
    anchor: NaiveDate,
    vp: VatPeriod,
    years: &[FiscalYear],
) -> AccountingResult<MomsPeriod> {
    if let Some(year) = year_containing(anchor, years) {
        let range = moms_period_containing(anchor, vp, year)?;
        return Ok(MomsPeriod { label, range });
    }
    let first = years.iter().min_by_key(|y| y.start());
    let clipped = first.and_then(|first| {
        let range = moms_period_containing(first.start(), vp, first).ok()?;
        (range.start == anchor).then(|| DateRange::new(first.start(), range.end).ok())?
    });
    match clipped {
        Some(range) => Ok(MomsPeriod { label, range }),
        None => Err(invalid(format!(
            "no fiscal year overlaps moms period '{label}'"
        ))),
    }
}

fn resolve_yearly(label: i32, years: &[FiscalYear]) -> AccountingResult<MomsPeriod> {
    let year = years
        .iter()
        .find(|y| y.end().year() == label)
        .ok_or_else(|| invalid(format!("no fiscal year ends in {label}")))?;
    let range = moms_period_containing(year.end(), VatPeriod::Yearly, year)?;
    Ok(MomsPeriod {
        label: label.to_string(),
        range,
    })
}

/// Parses a period label under the company's vat_period and resolves it through D7.
pub fn parse_moms_period(
    input: &str,
    vat_period: Option<VatPeriod>,
    years: &[FiscalYear],
) -> AccountingResult<MomsPeriod> {
    let vp = vat_period.ok_or_else(|| {
        invalid("the company is momsbefriad (no vat_period); there is no momsdeklaration".into())
    })?;
    let wrong_form = || {
        invalid(format!(
            "invalid moms period '{input}': expected {}",
            expected_form(vp)
        ))
    };
    match vp {
        VatPeriod::Yearly => resolve_yearly(four_digit_year(input).ok_or_else(wrong_form)?, years),
        VatPeriod::Monthly | VatPeriod::Quarterly => {
            let parsed = if vp == VatPeriod::Monthly {
                parse_month(input)
            } else {
                parse_quarter(input)
            };
            let (label, anchor) = parsed.ok_or_else(wrong_form)?;
            resolve_calendar(label, anchor, vp, years)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::FiscalYearId;
    use crate::period::FiscalYearStatus;
    use accounting_core::AccountingError;
    use chrono::NaiveDate;
    use uuid::Uuid;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn year(n: u128, from: NaiveDate, to: NaiveDate) -> FiscalYear {
        FiscalYear::restore(
            FiscalYearId::from(Uuid::from_u128(n)),
            from,
            to,
            FiscalYearStatus::Open,
        )
    }

    fn calendar(y: i32) -> FiscalYear {
        year(y as u128, d(y, 1, 1), d(y, 12, 31))
    }

    fn parse(input: &str, vp: Option<VatPeriod>, years: &[FiscalYear]) -> MomsPeriod {
        parse_moms_period(input, vp, years).unwrap()
    }

    fn message(input: &str, vp: Option<VatPeriod>, years: &[FiscalYear]) -> String {
        match parse_moms_period(input, vp, years) {
            Err(AccountingError::InvalidInput { message }) => message,
            other => panic!("expected InvalidInput, got {other:?}"),
        }
    }

    #[test]
    fn test_parse_moms_period_quarter() {
        let years = [calendar(2026)];
        let q1 = parse("2026-Q1", Some(VatPeriod::Quarterly), &years);
        assert_eq!(q1.label, "2026-Q1");
        assert_eq!(q1.range.start, d(2026, 1, 1));
        assert_eq!(q1.range.end, d(2026, 3, 31));
        let q4 = parse("2026-q4", Some(VatPeriod::Quarterly), &years);
        assert_eq!(q4.label, "2026-Q4");
        assert_eq!(q4.range.start, d(2026, 10, 1));
        assert_eq!(q4.range.end, d(2026, 12, 31));
    }

    #[test]
    fn test_parse_moms_period_month_end_of_february_leap_year() {
        let years = [calendar(2026), calendar(2028)];
        let leap = parse("2028-02", Some(VatPeriod::Monthly), &years);
        assert_eq!(leap.range.end, d(2028, 2, 29));
        let plain = parse("2026-02", Some(VatPeriod::Monthly), &years);
        assert_eq!(plain.range.end, d(2026, 2, 28));
    }

    #[test]
    fn test_parse_moms_period_yearly_uses_fiscal_year_ending_in() {
        let years = [year(1, d(2025, 7, 1), d(2026, 6, 30))];
        let got = parse("2026", Some(VatPeriod::Yearly), &years);
        assert_eq!(got.label, "2026");
        assert_eq!(got.range.start, d(2025, 7, 1));
        assert_eq!(got.range.end, d(2026, 6, 30));
    }

    #[test]
    fn test_parse_moms_period_wrong_form_for_setting_is_error() {
        let years = [calendar(2026)];
        assert!(message("2026-01", Some(VatPeriod::Quarterly), &years).contains("YYYY-Qn"));
        assert!(message("2026-Q1", Some(VatPeriod::Monthly), &years).contains("YYYY-MM"));
        let yearly = message("2027", Some(VatPeriod::Yearly), &years);
        assert!(yearly.contains("2027"), "{yearly}");
    }

    #[test]
    fn test_parse_moms_period_out_of_range_is_error() {
        let years = [calendar(2026)];
        for bad in ["2026-Q5", "2026-Q0", "2026-13", "26-Q1", "2030-Q1"] {
            let vp = if bad == "2026-13" {
                VatPeriod::Monthly
            } else {
                VatPeriod::Quarterly
            };
            message(bad, Some(vp), &years);
        }
    }

    #[test]
    fn test_parse_moms_period_momsbefriad_is_error() {
        let years = [calendar(2026)];
        assert!(message("2026-Q1", None, &years).contains("momsbefriad"));
    }

    #[test]
    fn test_parse_moms_period_before_first_year_is_clipped() {
        let years = [year(1, d(2026, 2, 15), d(2026, 12, 31))];
        let got = parse("2026-Q1", Some(VatPeriod::Quarterly), &years);
        assert_eq!(got.label, "2026-Q1");
        assert_eq!(got.range.start, d(2026, 2, 15));
        assert_eq!(got.range.end, d(2026, 3, 31));
        message("2025-Q4", Some(VatPeriod::Quarterly), &years);
    }
}
