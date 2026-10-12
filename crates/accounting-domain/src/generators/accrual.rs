use super::{invalid, DraftMeta};
use crate::voucher::{DraftVoucher, VoucherLine};
use crate::{AccountClass, AccountNumber, Amount, VoucherId};
use accounting_core::AccountingResult;
use chrono::NaiveDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccrualSpec {
    pub date: NaiveDate,
    pub amount: Amount,
    pub result_account: AccountNumber,
    pub accrual_account: AccountNumber,
    pub reversal_date: NaiveDate,
    pub description: String,
}

/// Periodisering and its reversal. The direction follows the accrual account's class:
/// an asset account is debited and the result account credited, a liability account the opposite.
/// The reversal swaps both lines and is dated `reversal_date`.
pub fn accrual_pair(
    spec: &AccrualSpec,
    meta: DraftMeta<'_>,
) -> AccountingResult<[DraftVoucher; 2]> {
    validate(spec)?;
    let (debit, credit) = match spec.accrual_account.class() {
        AccountClass::Asset => (spec.accrual_account, spec.result_account),
        _ => (spec.result_account, spec.accrual_account),
    };
    let original = vec![
        VoucherLine::debit(debit, spec.amount),
        VoucherLine::credit(credit, spec.amount),
    ];
    let reversal = vec![
        VoucherLine::debit(credit, spec.amount),
        VoucherLine::credit(debit, spec.amount),
    ];
    let first = draft(meta, spec.date, &spec.description, original);
    let description = format!("{} (återföring)", spec.description);
    let second = draft(meta, spec.reversal_date, &description, reversal);
    Ok([first, second])
}

fn draft(
    meta: DraftMeta<'_>,
    date: NaiveDate,
    description: &str,
    lines: Vec<VoucherLine>,
) -> DraftVoucher {
    let id = VoucherId::generate(meta.ids);
    let mut draft = DraftVoucher::new(id, meta.series.clone(), date, description, meta.clock);
    draft.lines = lines;
    draft
}

fn validate(spec: &AccrualSpec) -> AccountingResult<()> {
    if !spec.amount.is_positive() {
        return Err(invalid("amount must be positive".to_string()));
    }
    if spec.reversal_date <= spec.date {
        return Err(invalid("reversal_date must be after date".to_string()));
    }
    if !matches!(
        spec.accrual_account.class(),
        AccountClass::Asset | AccountClass::Liability
    ) {
        return Err(invalid(
            "accrual_account must be an asset or liability account".to_string(),
        ));
    }
    if !(3000..=8989).contains(&spec.result_account.get()) {
        return Err(invalid("result_account must be in 3000..=8989".to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::test_support::*;
    use super::*;
    use crate::voucher::VoucherLine;

    fn spec(result: u16, accrual: u16) -> AccrualSpec {
        AccrualSpec {
            date: date(2025, 12, 31),
            amount: kr(300_000),
            result_account: acct(result),
            accrual_account: acct(accrual),
            reversal_date: date(2026, 1, 1),
            description: "Hyra".to_string(),
        }
    }

    fn run(s: &AccrualSpec) -> AccountingResult<[DraftVoucher; 2]> {
        with_meta(|m| accrual_pair(s, m))
    }

    fn lines(d: &DraftVoucher) -> Vec<(u16, bool)> {
        d.lines
            .iter()
            .map(|l| (l.account.get(), l.debit.is_positive()))
            .collect()
    }

    #[test]
    fn test_accrual_pair_prepaid_cost_debits_asset_then_reverses() {
        let [first, second] = run(&spec(5010, 1710)).unwrap();

        assert_eq!(first.date, date(2025, 12, 31));
        assert_eq!(first.lines[0], VoucherLine::debit(acct(1710), kr(300_000)));
        assert_eq!(first.lines[1], VoucherLine::credit(acct(5010), kr(300_000)));
        assert_eq!(second.date, date(2026, 1, 1));
        assert_eq!(second.lines[0], VoucherLine::debit(acct(5010), kr(300_000)));
        assert_eq!(
            second.lines[1],
            VoucherLine::credit(acct(1710), kr(300_000))
        );
        assert_eq!(first.description, "Hyra");
        assert_eq!(second.description, "Hyra (återföring)");
    }

    #[test]
    fn test_accrual_pair_accrued_cost_credits_liability() {
        let [first, second] = run(&spec(6570, 2990)).unwrap();

        assert_eq!(lines(&first), vec![(6570, true), (2990, false)]);
        assert_eq!(lines(&second), vec![(2990, true), (6570, false)]);
    }

    #[test]
    fn test_accrual_pair_prepaid_revenue_debits_revenue() {
        let [first, _] = run(&spec(3001, 2970)).unwrap();

        assert_eq!(lines(&first), vec![(3001, true), (2970, false)]);
    }

    #[test]
    fn test_accrual_pair_reversal_before_date_rejected() {
        let mut s = spec(5010, 1710);
        s.reversal_date = s.date;

        assert!(run(&s).is_err());
    }

    #[test]
    fn test_accrual_pair_zero_amount_rejected() {
        let mut s = spec(5010, 1710);
        s.amount = Amount::ZERO;

        assert!(run(&s).is_err());
    }

    #[test]
    fn test_accrual_pair_result_account_on_balance_sheet_rejected() {
        assert!(run(&spec(1930, 1710)).is_err());
    }
}
