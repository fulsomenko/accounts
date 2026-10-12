use super::tests::{cr, dr};
use crate::test_fixtures::*;
use crate::voucher::*;

fn a3() -> (Poster, PostedVoucher) {
    let (poster, vouchers) = worked_example();
    let a3 = vouchers[2].clone();
    (poster, a3)
}

#[test]
fn test_storno_mirrors_every_line_and_sets_storno_of() {
    let (p, a3) = a3();
    let draft = a3
        .storno(
            p.draft(d(2025, 5, 1), "x", vec![]).id,
            d(2025, 5, 1),
            &p.clock,
        )
        .unwrap();
    assert_eq!(draft.storno_of(), Some(a3.id()));
    assert_eq!(draft.series, a3.number().series);
    assert!(draft.description.starts_with("Storno av A3: Konsultarvode"));
    let mirrored: Vec<_> = a3.lines().iter().map(VoucherLine::mirrored).collect();
    assert_eq!(draft.lines, mirrored);
}

#[test]
fn test_storno_dated_before_original_returns_storno_before_original() {
    let (p, a3) = a3();
    let id = p.draft(d(2025, 5, 1), "x", vec![]).id;
    let e = a3.storno(id, d(2025, 3, 14), &p.clock).unwrap_err();
    assert_eq!(
        e,
        VoucherError::StornoBeforeOriginal {
            date: d(2025, 3, 14),
            original_date: d(2025, 3, 15)
        }
    );
}

#[test]
fn test_post_storno_then_storno_of_storno_rejected_and_original_marked() {
    let (mut p, a3) = a3();
    let id = p.draft(d(2025, 5, 1), "x", vec![]).id;
    let draft = a3.storno(id, d(2025, 5, 1), &p.clock).unwrap();
    let storno = p.post(draft).unwrap();

    let mirrored: Vec<_> = a3.lines().iter().map(VoucherLine::mirrored).collect();
    assert_eq!(storno.lines(), mirrored.as_slice());
    let original = p.get(a3.id()).unwrap().clone();
    assert_eq!(original.stornoed_by(), Some(storno.id()));

    let next_id = p.draft(d(2025, 6, 1), "x", vec![]).id;
    assert_eq!(
        storno.storno(next_id, d(2025, 6, 1), &p.clock).unwrap_err(),
        VoucherError::StornoOfStorno {
            original: storno.id()
        }
    );
    assert_eq!(
        original
            .storno(next_id, d(2025, 6, 1), &p.clock)
            .unwrap_err(),
        VoucherError::AlreadyStornoed {
            original: a3.id(),
            by: storno.id()
        }
    );
}

fn storno_draft(p: &Poster, a3: &PostedVoucher) -> DraftVoucher {
    let id = p.draft(d(2025, 5, 1), "x", vec![]).id;
    a3.storno(id, d(2025, 5, 1), &p.clock).unwrap()
}

fn post_with_original(
    p: &Poster,
    draft: DraftVoucher,
    original: Option<&PostedVoucher>,
) -> Result<PostedVoucher, VoucherError> {
    let check = PostingCheck {
        accounts: &p.accounts,
        years: &p.years,
        settings: &p.settings,
        storno_original: original,
    };
    let year = draft.validate(&check)?;
    let number = VoucherNumber {
        series: draft.series.clone(),
        year,
        seq: 9,
    };
    draft.post(number, &check, &p.clock, "max")
}

#[test]
fn test_post_storno_without_original_in_check_returns_storno_original_mismatch() {
    let (p, a3) = a3();
    let e = post_with_original(&p, storno_draft(&p, &a3), None).unwrap_err();
    assert_eq!(
        e,
        VoucherError::StornoOriginalMismatch {
            expected: Some(a3.id()),
            got: None
        }
    );
}

#[test]
fn test_post_storno_with_edited_lines_returns_storno_lines_not_mirrored() {
    let (p, a3) = a3();
    let mut draft = storno_draft(&p, &a3);
    draft.lines[0] = cr(1510, "12400");
    draft.lines[1] = dr(3001, "9900");
    let e = post_with_original(&p, draft, Some(&a3)).unwrap_err();
    assert_eq!(e, VoucherError::StornoLinesNotMirrored);
}

#[test]
fn test_post_storno_of_already_stornoed_original_returns_already_stornoed() {
    let (mut p, a3) = a3();
    let first = p.post(storno_draft(&p, &a3)).unwrap();
    let marked = a3.clone().with_stornoed_by(&first).unwrap();
    let e = post_with_original(&p, storno_draft(&p, &a3), Some(&marked)).unwrap_err();
    assert_eq!(
        e,
        VoucherError::AlreadyStornoed {
            original: a3.id(),
            by: first.id()
        }
    );
}

#[test]
fn test_with_stornoed_by_unrelated_voucher_returns_back_pointer_mismatch() {
    let (_, vouchers) = worked_example();
    let e = vouchers[0]
        .clone()
        .with_stornoed_by(&vouchers[1])
        .unwrap_err();
    assert_eq!(
        e,
        VoucherError::StornoBackPointerMismatch {
            original: vouchers[0].id(),
            storno: vouchers[1].id()
        }
    );
}

#[test]
fn test_storno_original_in_closed_year_can_be_stornoed_in_open_year() {
    let (mut p, a3) = a3();
    p.years = vec![closed(&fy2025()), fy2026()];
    let id = p.draft(d(2026, 1, 15), "x", vec![]).id;
    let draft = a3.storno(id, d(2026, 1, 15), &p.clock).unwrap();
    let storno = p.post(draft).unwrap();
    assert_eq!(storno.number().year, fy2026().id());
    assert_eq!(storno.number().seq, 1);
}
