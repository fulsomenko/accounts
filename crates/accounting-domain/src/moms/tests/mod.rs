mod boxes;
mod period;
mod settlement;

use crate::reports::{DateRange, LedgerView};
use crate::test_fixtures::{acc, d, kr, worked_example, Poster};
use crate::voucher::VoucherLine;
use crate::VatCode;

pub(super) fn dr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::debit(acc(n), kr(amount))
}

pub(super) fn cr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::credit(acc(n), kr(amount))
}

pub(super) fn q1() -> DateRange {
    DateRange::new(d(2025, 1, 1), d(2025, 3, 31)).unwrap()
}

pub(super) fn q2() -> DateRange {
    DateRange::new(d(2025, 4, 1), d(2025, 6, 30)).unwrap()
}

pub(super) fn view(poster: &Poster) -> LedgerView<'_> {
    LedgerView::new(poster.posted(), &poster.accounts, &poster.years)
}

pub(super) fn worked() -> Poster {
    worked_example().0
}

pub(super) fn purchase_sweden(poster: &mut Poster, date: chrono::NaiveDate) {
    poster
        .post_lines(
            date,
            "IT-tjänst Sverige",
            vec![
                dr(6540, "800").with_vat_code(VatCode::In),
                dr(2640, "200"),
                cr(1930, "1000"),
            ],
        )
        .unwrap();
}

pub(super) fn moms_example() -> Poster {
    let mut poster = worked();
    purchase_sweden(&mut poster, d(2025, 2, 10));
    poster
        .post_lines(
            d(2025, 3, 20),
            "IT-tjänst EU",
            vec![
                dr(6540, "1000").with_vat_code(VatCode::RcEuServices),
                dr(2645, "250"),
                cr(2614, "250"),
                cr(1930, "1000"),
            ],
        )
        .unwrap();
    poster
}
