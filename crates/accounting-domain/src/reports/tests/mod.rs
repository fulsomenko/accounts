mod balances;
mod ledgers;
mod statements;
mod two_years;

use crate::test_fixtures::{acc, d, kr, worked_example, Poster};
use crate::voucher::VoucherLine;
use crate::AccountNumber;

pub(super) fn dr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::debit(acc(n), kr(amount))
}

pub(super) fn cr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::credit(acc(n), kr(amount))
}

pub(super) fn a(n: u16) -> AccountNumber {
    acc(n)
}

pub(super) fn worked() -> Poster {
    worked_example().0
}

pub(super) fn two_years(close_2025: bool) -> Poster {
    let mut poster = worked();
    if close_2025 {
        poster
            .post_lines(
                d(2025, 12, 31),
                "Årets resultat",
                vec![dr(8999, "9900"), cr(2099, "9900")],
            )
            .expect("close voucher");
    }
    poster
        .post_lines(
            d(2026, 1, 20),
            "Bankavgift",
            vec![dr(6570, "50"), cr(1930, "50")],
        )
        .expect("2026 voucher");
    poster
}
