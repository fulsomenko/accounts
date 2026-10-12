use super::{cr, dr, moms_example, purchase_sweden, q1, q2, view, worked};
use crate::chart::{bas2026, Account};
use crate::moms::{base_side, kronor, vat_amount_side, BoxSide, MomsError, MomsRuta, MomsRuta::*};
use crate::reports::{DateRange, LedgerView};
use crate::test_fixtures::{acc, d, fy2025, kr};
use crate::voucher::{PostedVoucher, PostedVoucherRecord, VoucherNumber};
use crate::{FixedClock, SeriesCode, VatCode, VoucherId};
use std::collections::BTreeMap;

fn expect(rows: &[(MomsRuta, &str)]) -> BTreeMap<MomsRuta, crate::Amount> {
    rows.iter().map(|(r, v)| (*r, kr(v))).collect()
}

#[test]
fn test_base_side_defined_for_every_vat_code_base_box() {
    for code in VatCode::ALL {
        let Some(ruta) = code.base_box() else {
            continue;
        };
        let side = base_side(ruta).unwrap();
        let sale = matches!(
            code,
            VatCode::Out25
                | VatCode::Out12
                | VatCode::Out6
                | VatCode::SaleEuGoods
                | VatCode::SaleEuServices
                | VatCode::SaleExport
                | VatCode::SaleServicesOutsideEu
                | VatCode::SaleRcDomestic
                | VatCode::SaleExempt
        );
        assert_eq!(
            side,
            if sale {
                BoxSide::Credit
            } else {
                BoxSide::Debit
            }
        );
    }
}

#[test]
fn test_vat_amount_side_table() {
    for r in [R10, R11, R12, R30, R31, R32, R60, R61, R62] {
        assert_eq!(vat_amount_side(r), Some(BoxSide::Credit));
    }
    assert_eq!(vat_amount_side(R48), Some(BoxSide::Debit));
    assert_eq!(vat_amount_side(R05), None);
}

#[test]
fn test_kronor_truncates_toward_zero() {
    assert_eq!(kronor(kr("2500.75")), kr("2500"));
    assert_eq!(kronor(kr("-200.40")), kr("-200"));
}

#[test]
fn test_momsdeklaration_worked_example_q1() {
    let p = worked();
    let dec = view(&p).momsdeklaration(q1()).unwrap();
    assert_eq!(dec.boxes, expect(&[(R05, "10000"), (R10, "2500")]));
    assert_eq!(dec.box_49, kr("2500"));
}

#[test]
fn test_momsdeklaration_worked_example_q2_is_empty() {
    let p = worked();
    let dec = view(&p).momsdeklaration(q2()).unwrap();
    assert!(dec.boxes.is_empty());
    assert_eq!(dec.box_49, kr("0"));
}

#[test]
fn test_momsdeklaration_extended_q1_fills_every_box_exactly() {
    let p = moms_example();
    let dec = view(&p).momsdeklaration(q1()).unwrap();
    let rows = [
        (R05, "10000"),
        (R10, "2500"),
        (R21, "1000"),
        (R30, "250"),
        (R48, "450"),
    ];
    assert_eq!(dec.boxes, expect(&rows));
    assert_eq!(dec.box_49, kr("2300"));
    assert_eq!(dec.vat_range_net, kr("2300"));
    assert!(dec.reconciliation().is_reconciled());
}

#[test]
fn test_input_vat_is_read_from_debit_side() {
    let mut p = crate::test_fixtures::Poster::new();
    purchase_sweden(&mut p, d(2025, 2, 10));
    let feb = DateRange::new(d(2025, 2, 1), d(2025, 2, 28)).unwrap();
    let dec = view(&p).momsdeklaration(feb).unwrap();
    assert_eq!(dec.get(R48), kr("200"));
    assert_eq!(dec.box_49, kr("-200"));
}

#[test]
fn test_storno_of_sale_in_same_period_zeroes_boxes_05_and_10() {
    let mut p = worked();
    let a3 = p.posted()[2].clone();
    let id = VoucherId::generate(&p.ids);
    let clock = FixedClock::new(chrono::Utc::now());
    let storno = a3.storno(id, d(2025, 3, 31), &clock).unwrap();
    p.post(storno).unwrap();
    let dec = view(&p).momsdeklaration(q1()).unwrap();
    assert_eq!(dec.get(R05), kr("0"));
    assert_eq!(dec.get(R10), kr("0"));
}

#[test]
fn test_vat_code_on_vat_account_line_is_ignored() {
    let mut p = crate::test_fixtures::Poster::new();
    p.post_lines(
        d(2025, 3, 15),
        "Sale",
        vec![
            dr(1510, "125"),
            cr(3001, "100"),
            cr(2610, "25").with_vat_code(VatCode::Out25),
        ],
    )
    .unwrap();
    let dec = view(&p).momsdeklaration(q1()).unwrap();
    assert_eq!(dec.get(R05), kr("0"));
    assert_eq!(dec.get(R10), kr("25"));
}

#[test]
fn test_unknown_account_returns_unknown_account() {
    let p = worked();
    let record = PostedVoucherRecord {
        id: VoucherId::from(uuid::Uuid::from_u128(77)),
        number: VoucherNumber {
            series: SeriesCode::default(),
            year: fy2025().id(),
            seq: 99,
        },
        date: d(2025, 3, 1),
        registered_at: chrono::Utc::now(),
        description: "x".to_string(),
        lines: vec![dr(1999, "10"), cr(1930, "10")],
        underlag: vec![],
        storno_of: None,
        stornoed_by: None,
        posted_by: "max".to_string(),
    };
    let v = PostedVoucher::try_from(record).unwrap();
    let years = [fy2025()];
    let view = LedgerView::new(std::slice::from_ref(&v), &p.accounts, &years);
    assert_eq!(
        view.momsdeklaration(q1()),
        Err(MomsError::UnknownAccount { account: acc(1999) })
    );
}

#[test]
fn test_non_amount_vat_box_returns_error() {
    let mut p = worked();
    for a in p.accounts.iter_mut().filter(|a| a.number == acc(3001)) {
        *a = a.clone().with_vat_box(Some(R05));
    }
    assert_eq!(
        view(&p).momsdeklaration(q1()),
        Err(MomsError::NonAmountVatBox {
            account: acc(3001),
            ruta: R05
        })
    );
}

#[test]
fn test_seed_chart_vat_boxes_match_skv_table() {
    let chart: Vec<Account> = bas2026().unwrap();
    let table: [(&[u16], MomsRuta); 10] = [
        (&[2610, 2611], R10),
        (&[2620, 2621], R11),
        (&[2630, 2631], R12),
        (&[2614], R30),
        (&[2624], R31),
        (&[2634], R32),
        (&[2615], R60),
        (&[2625], R61),
        (&[2635], R62),
        (&[2640, 2641, 2645, 2647], R48),
    ];
    for (numbers, ruta) in table {
        for n in numbers {
            let a = chart.iter().find(|a| a.number == acc(*n)).unwrap();
            assert_eq!(a.vat_box, Some(ruta), "account {n}");
        }
    }
}
