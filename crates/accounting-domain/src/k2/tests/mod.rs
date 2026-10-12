mod mapping;
mod render;
mod worked;
mod years;

use super::model::{K2Document, K2Input};
use super::{build_k2, Statement, StatementRow};
use crate::chart::bas2026;
use crate::money::Amount;
use crate::period::{FiscalYear, FiscalYearStatus};
use crate::test_fixtures::{acc, d, kr, Poster};
use crate::voucher::{PostedVoucher, VoucherLine};
use crate::{FiscalYearId, OrgNumber};
use uuid::Uuid;

pub(super) fn dr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::debit(acc(n), kr(amount))
}

pub(super) fn cr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::credit(acc(n), kr(amount))
}

pub(super) fn year(start_year: i32) -> FiscalYear {
    FiscalYear::restore(
        FiscalYearId::from(Uuid::from_u128(start_year as u128)),
        d(start_year, 1, 1),
        d(start_year, 12, 31),
        FiscalYearStatus::Open,
    )
}

pub(super) fn closed_year(start_year: i32) -> FiscalYear {
    let y = year(start_year);
    FiscalYear::restore(y.id(), y.start(), y.end(), FiscalYearStatus::Closed)
}

pub(super) fn poster(first_year: i32, last_year: i32) -> Poster {
    let mut p = Poster::new();
    p.accounts = bas2026().expect("bas2026");
    p.years = (first_year..=last_year).map(year).collect();
    p
}

pub(super) fn post(p: &mut Poster, y: i32, month: u32, lines: Vec<VoucherLine>) {
    p.post_lines(d(y, month, 15), "Test", lines).expect("post");
}

pub(super) fn post_worked_2025(p: &mut Poster) {
    post(p, 2025, 1, vec![dr(1930, "25000"), cr(2081, "25000")]);
    post(
        p,
        2025,
        3,
        vec![dr(1930, "12500"), cr(3001, "10000"), cr(2611, "2500")],
    );
    post(p, 2025, 4, vec![dr(6570, "1200"), cr(1930, "1200")]);
    post(p, 2025, 12, vec![dr(8910, "1813"), cr(2510, "1813")]);
    post(p, 2025, 12, vec![dr(8999, "6987"), cr(2099, "6987")]);
}

pub(super) fn input() -> K2Input {
    K2Input {
        allmant_om_verksamheten: "Bolaget bedriver konsultverksamhet.".into(),
        vasentliga_handelser: "Inga väsentliga händelser.".into(),
        medelantal_anstallda: 2,
        medelantal_anstallda_foregaende: None,
        utdelning: Amount::ZERO,
        styrelse: vec!["Anna Andersson".into(), "Bo Berg".into()],
    }
}

pub(super) fn build(
    vouchers: &[PostedVoucher],
    years: &[FiscalYear],
    target: &FiscalYear,
) -> accounting_core::AccountingResult<K2Document> {
    let org = OrgNumber::parse("556000-0100").expect("org");
    build_k2("Exempel AB", &org, years, target.id(), vouchers, input())
}

pub(super) fn worked_doc() -> K2Document {
    let mut p = poster(2025, 2025);
    post_worked_2025(&mut p);
    build(p.posted(), &[closed_year(2025)], &closed_year(2025)).expect("worked example")
}

/// Post and Sum rows as (label, current value).
pub(super) fn rows(statement: &Statement) -> Vec<(&'static str, Amount)> {
    statement
        .rows
        .iter()
        .filter_map(|row| match row {
            StatementRow::Heading(_) => None,
            StatementRow::Post { label, value, .. } | StatementRow::Sum { label, value } => {
                Some((*label, value.current))
            }
        })
        .collect()
}
