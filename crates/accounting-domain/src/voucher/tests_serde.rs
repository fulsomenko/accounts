use super::tests::{cr, dr};
use crate::test_fixtures::*;
use crate::voucher::*;
use crate::VoucherId;
use uuid::Uuid;

#[test]
fn test_posted_voucher_serde_roundtrip_preserves_all_fields() {
    let (_, vouchers) = worked_example();
    for v in vouchers {
        let json = serde_json::to_string(&v).unwrap();
        let back: PostedVoucher = serde_json::from_str(&json).unwrap();
        assert_eq!(back, v);
    }
}

#[test]
fn test_posted_voucher_deserialize_unbalanced_record_fails() {
    let (_, vouchers) = worked_example();
    let mut record = PostedVoucherRecord::from(vouchers[0].clone());
    record.lines = vec![dr(1930, "100"), cr(2081, "90")];
    let json = serde_json::to_string(&record).unwrap();
    assert!(serde_json::from_str::<PostedVoucher>(&json).is_err());
}

#[test]
fn test_record_try_from_does_not_require_active_account() {
    let (_, vouchers) = worked_example();
    let mut record = PostedVoucherRecord::from(vouchers[0].clone());
    record.lines = vec![dr(1940, "100"), cr(2081, "100")];
    assert!(PostedVoucher::try_from(record).is_ok());
}

fn storno_draft() -> DraftVoucher {
    let (p, vouchers) = worked_example();
    let id = p.draft(d(2025, 5, 1), "x", vec![]).id;
    vouchers[2].storno(id, d(2025, 5, 1), &p.clock).unwrap()
}

#[test]
fn test_draft_serde_roundtrip_preserves_storno_of() {
    let draft = storno_draft();
    let json = serde_json::to_string(&draft).unwrap();
    let back: DraftVoucher = serde_json::from_str(&json).unwrap();
    assert_eq!(back, draft);
    assert!(back.storno_of().is_some());
}

#[test]
fn test_draft_record_roundtrip_preserves_storno_of_and_unbalanced_lines() {
    let draft = storno_draft();
    let back = DraftVoucher::try_from(DraftVoucherRecord::from(draft.clone())).unwrap();
    assert_eq!(back, draft);

    let mut record = DraftVoucherRecord::from(draft);
    record.lines = vec![dr(1930, "100"), cr(2081, "90")];
    assert!(DraftVoucher::try_from(record).is_ok());
}

#[test]
fn test_draft_record_storno_of_itself_is_rejected() {
    let mut record = DraftVoucherRecord::from(storno_draft());
    let id = VoucherId::from(Uuid::from_u128(77));
    record.id = id;
    record.storno_of = Some(id);
    assert_eq!(
        DraftVoucher::try_from(record).unwrap_err(),
        VoucherError::DraftStornoOfItself { id }
    );
}
