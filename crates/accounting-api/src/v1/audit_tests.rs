use super::*;
use accounting_domain::SeriesCode;

fn vid(n: u128) -> VoucherId {
    VoucherId::from(Uuid::from_u128(n))
}

fn number() -> VoucherNumber {
    VoucherNumber {
        series: SeriesCode::new("A").unwrap(),
        year: FiscalYearId::from(Uuid::from_u128(9)),
        seq: 3,
    }
}

fn every_kind() -> Vec<AuditKind> {
    let account = AccountNumber::new(1930).unwrap();
    let year = FiscalYearId::from(Uuid::from_u128(9));
    let through = NaiveDate::from_ymd_opt(2024, 3, 31).unwrap();
    let posted = |id| AuditKind::VoucherPosted {
        id,
        number: number(),
    };
    vec![
        posted(vid(1)),
        AuditKind::VoucherStornoed {
            original: vid(1),
            storno: vid(2),
        },
        AuditKind::VoucherImported {
            id: vid(3),
            number: number(),
        },
        AuditKind::DraftCreated { id: vid(4) },
        AuditKind::DraftUpdated { id: vid(4) },
        AuditKind::DraftDeleted { id: vid(4) },
        AuditKind::PeriodLocked { through },
        AuditKind::FiscalYearCreated { id: year },
        AuditKind::YearClosed { id: year },
        AuditKind::AccountCreated { number: account },
        AuditKind::AccountDeactivated { number: account },
        AuditKind::ChartSeeded { count: 120 },
        AuditKind::SettingsChanged,
    ]
}

#[test]
fn test_audit_kind_dto_is_internally_tagged() {
    let dto = AuditKindDto::from(&AuditKind::VoucherPosted {
        id: vid(1),
        number: number(),
    });
    let value = serde_json::to_value(dto).unwrap();
    assert_eq!(value["type"], "voucher_posted");
    assert_eq!(value["number"]["display"], "A3");
}

#[test]
fn test_every_audit_kind_matches_the_domain_tag_and_round_trips() {
    let kinds = every_kind();
    assert_eq!(kinds.len(), 13);
    for kind in kinds {
        let dto = AuditKindDto::from(&kind);
        let json = serde_json::to_value(&dto).unwrap();
        assert_eq!(json["type"], kind.name());
        let back: AuditKindDto = serde_json::from_value(json).unwrap();
        assert_eq!(AuditKind::try_from(back).unwrap(), kind);
    }
}

#[test]
fn test_audit_event_dto_round_trips_through_json() {
    let event = AuditEvent {
        id: AuditEventId::from(Uuid::from_u128(42)),
        at: DateTime::from_timestamp(1_700_000_000, 0).unwrap(),
        actor: "max".into(),
        kind: AuditKind::ChartSeeded { count: 5 },
    };
    let wire = serde_json::to_string(&AuditEventDto::from(&event)).unwrap();
    let back: AuditEventDto = serde_json::from_str(&wire).unwrap();
    assert_eq!(AuditEvent::try_from(back).unwrap(), event);
}

#[test]
fn test_audit_kind_dto_with_out_of_range_account_is_rejected() {
    let dto = AuditKindDto::AccountCreated { number: 12 };
    assert!(AuditKind::try_from(dto).is_err());
}
