use super::{invalid, DraftMeta};
use crate::voucher::{DraftVoucher, VoucherLine};
use crate::{AccountNumber, Amount, VoucherId};
use accounting_core::{AccountingResult, Decimal};
use chrono::{Datelike, NaiveDate};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepreciationSpec {
    pub asset_cost: Amount,
    pub start: NaiveDate,
    pub months: u32,
    pub asset_account: AccountNumber,
    pub accum_account: AccountNumber,
    pub expense_account: AccountNumber,
}

/// One draft per month, dated the last day of each month from `start`'s month.
/// The monthly amount is rounded to öre and the last month absorbs the remainder.
pub fn depreciation_schedule(
    spec: &DepreciationSpec,
    meta: DraftMeta<'_>,
) -> AccountingResult<Vec<DraftVoucher>> {
    validate(spec)?;
    let monthly = Amount::new(spec.asset_cost.as_decimal() / Decimal::from(spec.months));
    let mut remaining = spec.asset_cost;
    let mut drafts = Vec::new();
    for n in 1..=spec.months {
        let amount = if n == spec.months { remaining } else { monthly };
        remaining -= amount;
        let date = month_end(spec.start, n - 1)?;
        let description = format!("Avskrivning {} {n}/{}", spec.asset_account, spec.months);
        let mut draft = DraftVoucher::new(
            VoucherId::generate(meta.ids),
            meta.series.clone(),
            date,
            &description,
            meta.clock,
        );
        draft.lines = vec![
            VoucherLine::debit(spec.expense_account, amount),
            VoucherLine::credit(spec.accum_account, amount),
        ];
        drafts.push(draft);
    }
    Ok(drafts)
}

fn month_end(start: NaiveDate, offset: u32) -> AccountingResult<NaiveDate> {
    let index = start.year() * 12 + start.month0() as i32 + offset as i32 + 1;
    NaiveDate::from_ymd_opt(index.div_euclid(12), index.rem_euclid(12) as u32 + 1, 1)
        .and_then(|first| first.pred_opt())
        .ok_or_else(|| invalid("depreciation date out of range".to_string()))
}

fn validate(spec: &DepreciationSpec) -> AccountingResult<()> {
    if !spec.asset_cost.is_positive() {
        return Err(invalid("asset_cost must be positive".to_string()));
    }
    if !(1..=600).contains(&spec.months) {
        return Err(invalid("months must be in 1..=600".to_string()));
    }
    if spec.asset_account.get() / 10 != spec.accum_account.get() / 10 {
        return Err(invalid(
            "accum_account must share its first three digits with asset_account".to_string(),
        ));
    }
    if !(7700..=7899).contains(&spec.expense_account.get()) {
        return Err(invalid(
            "expense_account must be in 7700..=7899".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::test_support::*;
    use super::*;

    fn spec(cost_ore: i64, start: NaiveDate, months: u32) -> DepreciationSpec {
        DepreciationSpec {
            asset_cost: kr(cost_ore),
            start,
            months,
            asset_account: acct(1220),
            accum_account: acct(1229),
            expense_account: acct(7832),
        }
    }

    fn run(s: &DepreciationSpec) -> AccountingResult<Vec<DraftVoucher>> {
        with_meta(|m| depreciation_schedule(s, m))
    }

    fn amount_of(d: &DraftVoucher) -> Amount {
        d.lines[0].debit
    }

    #[test]
    fn test_depreciation_schedule_sums_exactly_with_remainder_in_last_month() {
        let drafts = run(&spec(1_000_000, date(2026, 1, 15), 36)).unwrap();

        assert_eq!(drafts.len(), 36);
        assert_eq!(drafts[0].date, date(2026, 1, 31));
        assert_eq!(drafts[35].date, date(2028, 12, 31));
        assert!(drafts[..35].iter().all(|d| amount_of(d) == kr(27_778)));
        assert_eq!(amount_of(&drafts[35]), kr(27_770));
        let debit: Amount = drafts.iter().map(|d| d.lines[0].debit).sum();
        let credit: Amount = drafts.iter().map(|d| d.lines[1].credit).sum();
        assert_eq!(debit, kr(1_000_000));
        assert_eq!(credit, kr(1_000_000));
        assert_eq!(drafts[0].lines[0].account, acct(7832));
        assert_eq!(drafts[0].lines[1].account, acct(1229));
        assert_eq!(drafts[0].description, "Avskrivning 1220 1/36");
    }

    #[test]
    fn test_depreciation_schedule_even_division_has_equal_months() {
        let drafts = run(&spec(1_200_000, date(2026, 1, 1), 12)).unwrap();

        assert_eq!(drafts.len(), 12);
        assert!(drafts.iter().all(|d| amount_of(d) == kr(100_000)));
    }

    #[test]
    fn test_depreciation_schedule_month_end_handles_february_and_leap_year() {
        let drafts = run(&spec(100_000, date(2028, 1, 31), 2)).unwrap();

        assert_eq!(drafts[0].date, date(2028, 1, 31));
        assert_eq!(drafts[1].date, date(2028, 2, 29));
    }

    #[test]
    fn test_depreciation_schedule_mismatched_accum_group_rejected() {
        let mut s = spec(100_000, date(2026, 1, 1), 12);
        s.accum_account = acct(1219);

        assert!(run(&s).is_err());
    }

    #[test]
    fn test_depreciation_schedule_zero_months_rejected() {
        assert!(run(&spec(100_000, date(2026, 1, 1), 0)).is_err());
    }

    #[test]
    fn test_depreciation_schedule_every_draft_balances() {
        let drafts = run(&spec(1_000_000, date(2026, 1, 15), 7)).unwrap();

        for d in &drafts {
            let debit: Amount = d.lines.iter().map(|l| l.debit).sum();
            let credit: Amount = d.lines.iter().map(|l| l.credit).sum();
            assert_eq!(d.lines.len(), 2);
            assert_eq!(debit, credit);
        }
    }
}
