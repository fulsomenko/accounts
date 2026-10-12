mod cross_year;
mod generate;
mod preconditions;

use crate::reports::{Balances, LedgerView};
use crate::test_fixtures::{acc, kr, worked_example, Poster};
use crate::voucher::VoucherLine;

pub(super) fn dr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::debit(acc(n), kr(amount))
}

pub(super) fn cr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::credit(acc(n), kr(amount))
}

pub(super) fn worked() -> Poster {
    worked_example().0
}

pub(super) fn view(poster: &Poster) -> LedgerView<'_> {
    LedgerView::new(poster.posted(), &poster.accounts, &poster.years)
}

pub(super) fn year_end_balances(poster: &Poster) -> Balances {
    let end = poster.years[0].end();
    view(poster).account_balances(end).unwrap()
}
