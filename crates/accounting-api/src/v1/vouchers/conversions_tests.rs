use super::super::requests::PostVoucherRequest;
use super::*;
use crate::{error_code, ApiError, ErrorCode};
use accounting_domain::Amount;
use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

fn line(account: u16, debit: i64, credit: i64) -> VoucherLineDto {
    VoucherLineDto {
        account,
        debit: Amount::from_ore(debit),
        credit: Amount::from_ore(credit),
        description: None,
        vat_code: None,
    }
}

fn at() -> DateTime<Utc> {
    DateTime::from_timestamp(1_700_000_000, 0).unwrap()
}

fn number_dto(seq: u32) -> VoucherNumberDto {
    VoucherNumberDto {
        series: "A".into(),
        fiscal_year_id: Uuid::from_u128(9),
        seq,
        display: String::new(),
    }
}

fn posted_dto(seq: u32) -> PostedVoucherDto {
    PostedVoucherDto {
        id: Uuid::from_u128(1),
        number: number_dto(seq),
        date: NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(),
        registered_at: at(),
        description: "Hyra".into(),
        lines: vec![line(5010, 100_000, 0), line(1930, 0, 100_000)],
        underlag: vec!["kvitto.pdf".into()],
        storno_of: None,
        stornoed_by: Some(Uuid::from_u128(2)),
        posted_by: "max".into(),
    }
}

fn draft_dto(storno_of: Option<Uuid>) -> DraftVoucherDto {
    DraftVoucherDto {
        id: Uuid::from_u128(5),
        series: "A".into(),
        date: NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(),
        description: "Utkast".into(),
        lines: vec![line(1930, 100, 0)],
        underlag: vec![],
        created_at: at(),
        storno_of,
    }
}

#[test]
fn test_posted_voucher_round_trips_through_json() {
    let mut dto = posted_dto(1);
    dto.number.display = "A1".into();
    let voucher = PostedVoucher::try_from(dto.clone()).unwrap();
    let wire = serde_json::to_string(&PostedVoucherDto::from(&voucher)).unwrap();
    let back: PostedVoucherDto = serde_json::from_str(&wire).unwrap();
    assert_eq!(back, dto);
    assert_eq!(PostedVoucher::try_from(back).unwrap(), voucher);
}

#[test]
fn test_draft_voucher_with_storno_of_round_trips_through_json() {
    let dto = draft_dto(Some(Uuid::from_u128(77)));
    let draft = DraftVoucher::try_from(dto.clone()).unwrap();
    assert_eq!(
        draft.storno_of(),
        Some(VoucherId::from(Uuid::from_u128(77)))
    );
    let wire = serde_json::to_string(&DraftVoucherDto::from(&draft)).unwrap();
    let back: DraftVoucherDto = serde_json::from_str(&wire).unwrap();
    assert_eq!(back, dto);
    assert_eq!(DraftVoucher::try_from(back).unwrap(), draft);
}

#[test]
fn test_draft_voucher_stornoing_itself_is_rejected() {
    let dto = draft_dto(Some(Uuid::from_u128(5)));
    assert!(DraftVoucher::try_from(dto).is_err());
}

#[test]
fn test_voucher_number_display_is_series_then_seq() {
    let number = VoucherNumber::try_from(number_dto(1)).unwrap();
    assert_eq!(VoucherNumberDto::from(&number).display, "A1");
}

#[test]
fn test_voucher_number_display_is_ignored_on_input() {
    let mut dto = number_dto(1);
    dto.display = "Z9".into();
    let number = VoucherNumber::try_from(dto).unwrap();
    assert_eq!(number.to_string(), "A1");
}

#[test]
fn test_voucher_line_with_out_of_range_account_is_rejected() {
    let err = VoucherLine::try_from(line(999, 100, 0)).unwrap_err();
    assert_eq!(error_code(&err), ErrorCode::ValidationFailed);
    assert_eq!(ApiError::from(&err).code.http_status(), 422);
}

#[test]
fn test_posted_voucher_dto_with_zero_seq_is_rejected() {
    let err = PostedVoucher::try_from(posted_dto(0)).unwrap_err();
    assert_eq!(error_code(&err), ErrorCode::ValidationFailed);
    assert!(err.to_string().contains("start at 1"), "{err}");
}

#[test]
fn test_post_voucher_request_decodes_from_documented_json() {
    let json = r#"{
        "draft": {
            "id": "00000000-0000-0000-0000-000000000005",
            "series": "A",
            "date": "2024-02-01",
            "description": "Utkast",
            "lines": [
                {"account": 1930, "debit": "100.00", "credit": "0.00"},
                {"account": 3010, "debit": "0.00", "credit": "100.00", "vat_code": "out25"}
            ],
            "created_at": "2023-11-14T22:13:20Z"
        },
        "meta": {"posted_by": "max"}
    }"#;
    let request: PostVoucherRequest = serde_json::from_str(json).unwrap();
    assert_eq!(request.meta.posted_by, "max");
    assert_eq!(request.draft.lines[0].debit, Amount::from_ore(10_000));
    assert!(request.draft.underlag.is_empty());
    assert!(DraftVoucher::try_from(request.draft).is_ok());
}

#[test]
fn test_voucher_amounts_never_serialize_as_json_numbers() {
    let value = serde_json::to_value(posted_dto(1)).unwrap();
    assert_eq!(value["lines"][0]["debit"], "1000.00");
    assert_eq!(value["lines"][1]["credit"], "1000.00");
}
