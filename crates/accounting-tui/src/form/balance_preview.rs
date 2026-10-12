use accounting_domain::{AccountClass, AccountNumber, Amount};

use super::Side;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NormalSide {
    Debit,
    Credit,
    Either,
}

pub(crate) fn normal_side(class: AccountClass) -> NormalSide {
    match class {
        AccountClass::Equity | AccountClass::Liability | AccountClass::Revenue => {
            NormalSide::Credit
        }
        AccountClass::FinancialItem | AccountClass::Appropriation => NormalSide::Either,
        AccountClass::Asset
        | AccountClass::Expense
        | AccountClass::FinancialExpense
        | AccountClass::Tax
        | AccountClass::Result => NormalSide::Debit,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BalancePreview {
    pub current: Amount,
    pub projected: Amount,
    pub against_normal: bool,
}

/// `current_dc` is debit minus credit.
pub(crate) fn balance_preview(
    account: AccountNumber,
    current_dc: Amount,
    side: Side,
    amount: Amount,
) -> BalancePreview {
    let projected_dc = match side {
        Side::Debit => current_dc + amount,
        Side::Credit => current_dc - amount,
    };
    let normal = normal_side(AccountClass::of(account));
    let shown = |dc: Amount| match normal {
        NormalSide::Credit => -dc,
        NormalSide::Debit | NormalSide::Either => dc,
    };
    let projected = shown(projected_dc);
    BalancePreview {
        current: shown(current_dc),
        projected,
        against_normal: normal != NormalSide::Either && projected.is_negative(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(n: u16) -> AccountNumber {
        AccountNumber::new(n).unwrap()
    }

    fn amount(s: &str) -> Amount {
        s.parse().unwrap()
    }

    #[test]
    fn test_credit_to_liability_previews_growing_positive_balance() {
        let p = balance_preview(
            number(2440),
            amount("-1000.00"),
            Side::Credit,
            amount("500.00"),
        );
        assert_eq!(p.current, amount("1000.00"));
        assert_eq!(p.projected, amount("1500.00"));
        assert!(!p.against_normal);
    }

    #[test]
    fn test_debit_to_asset_previews_growing_positive_balance() {
        let p = balance_preview(
            number(1930),
            amount("2000.00"),
            Side::Debit,
            amount("500.00"),
        );
        assert_eq!(p.current, amount("2000.00"));
        assert_eq!(p.projected, amount("2500.00"));
        assert!(!p.against_normal);
    }

    #[test]
    fn test_debit_exceeding_liability_flags_against_normal() {
        let p = balance_preview(
            number(2440),
            amount("-300.00"),
            Side::Debit,
            amount("500.00"),
        );
        assert_eq!(p.projected, amount("-200.00"));
        assert!(p.against_normal);
    }

    #[test]
    fn test_financial_item_is_never_against_normal() {
        for side in [Side::Debit, Side::Credit] {
            for current in ["-900.00", "0.00", "900.00"] {
                let p = balance_preview(
                    number(8310),
                    amount(current),
                    side.clone(),
                    amount("5000.00"),
                );
                assert!(!p.against_normal, "{side:?} from {current}");
            }
        }
    }

    #[test]
    fn test_revenue_credit_increases_displayed_revenue() {
        let p = balance_preview(
            number(3001),
            amount("-10000.00"),
            Side::Credit,
            amount("2500.00"),
        );
        assert_eq!(p.projected, amount("12500.00"));
        assert!(!p.against_normal);
    }

    #[test]
    fn test_expense_debit_previews_growing_positive_and_not_against_normal() {
        let p = balance_preview(number(6071), amount("100.00"), Side::Debit, amount("50.00"));
        assert_eq!(p.current, amount("100.00"));
        assert_eq!(p.projected, amount("150.00"));
        assert!(!p.against_normal);
    }

    #[test]
    fn test_normal_side_covers_every_class() {
        assert_eq!(normal_side(AccountClass::Equity), NormalSide::Credit);
        assert_eq!(normal_side(AccountClass::Tax), NormalSide::Debit);
        assert_eq!(normal_side(AccountClass::Result), NormalSide::Debit);
        assert_eq!(normal_side(AccountClass::Appropriation), NormalSide::Either);
        assert_eq!(
            normal_side(AccountClass::FinancialExpense),
            NormalSide::Debit
        );
    }
}
