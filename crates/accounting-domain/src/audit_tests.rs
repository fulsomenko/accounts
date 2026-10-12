use super::*;
use crate::clock::FixedClock;
use crate::codes::SeriesCode;
use crate::id_gen::SequentialIdGen;
use serde_json::json;
use std::collections::HashSet;
use uuid::Uuid;

fn instant() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-10-12T09:30:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

fn vid(n: u128) -> VoucherId {
    VoucherId::from(Uuid::from_u128(n))
}

fn fid(n: u128) -> FiscalYearId {
    FiscalYearId::from(Uuid::from_u128(n))
}

fn number() -> VoucherNumber {
    VoucherNumber {
        series: SeriesCode::new("A").unwrap(),
        year: fid(9),
        seq: 1,
    }
}

fn acct(n: u16) -> AccountNumber {
    AccountNumber::new(n).unwrap()
}

fn all_kinds() -> Vec<AuditKind> {
    vec![
        AuditKind::VoucherPosted {
            id: vid(1),
            number: number(),
        },
        AuditKind::VoucherStornoed {
            original: vid(1),
            storno: vid(2),
        },
        AuditKind::VoucherImported {
            id: vid(1),
            number: number(),
        },
        AuditKind::DraftCreated { id: vid(1) },
        AuditKind::DraftUpdated { id: vid(1) },
        AuditKind::DraftDeleted { id: vid(1) },
        AuditKind::PeriodLocked {
            through: NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
        },
        AuditKind::FiscalYearCreated { id: fid(5) },
        AuditKind::YearClosed { id: fid(5) },
        AuditKind::AccountCreated { number: acct(1930) },
        AuditKind::AccountDeactivated { number: acct(1930) },
        AuditKind::ChartSeeded { count: 35 },
        AuditKind::SettingsChanged,
    ]
}

fn event(kind: AuditKind) -> AuditEvent {
    AuditEvent::new(
        &SequentialIdGen::new(),
        &FixedClock::new(instant()),
        "max",
        kind,
    )
}

#[test]
fn test_audit_kind_serde_tag_equals_name_for_every_variant() {
    let kinds = all_kinds();
    assert_eq!(kinds.len(), 13);
    let mut names = HashSet::new();
    for kind in &kinds {
        let value = serde_json::to_value(kind).unwrap();
        assert_eq!(value["type"], kind.name());
        names.insert(kind.name());
    }
    assert_eq!(names.len(), 13);
}

#[test]
fn test_audit_event_new_uses_injected_clock_and_id_gen() {
    let ids = SequentialIdGen::new();
    let clock = FixedClock::new(instant());
    let first = AuditEvent::new(&ids, &clock, "max", AuditKind::SettingsChanged);
    let second = AuditEvent::new(&ids, &clock, "max", AuditKind::SettingsChanged);
    assert_eq!(first.at, instant());
    assert_eq!(first.id.as_uuid(), Uuid::from_u128(1));
    assert_eq!(first.actor, "max");
    assert_eq!(second.id.as_uuid(), Uuid::from_u128(2));
}

#[test]
fn test_audit_event_json_roundtrip_every_variant() {
    for kind in all_kinds() {
        let original = event(kind);
        let json = serde_json::to_string(&original).unwrap();
        let parsed: AuditEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, original);
    }
}

#[test]
fn test_audit_event_json_shape_is_nested_and_tagged() {
    let kind = AuditKind::PeriodLocked {
        through: NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
    };
    let value = serde_json::to_value(event(kind)).unwrap();
    assert_eq!(value["kind"]["type"], "period_locked");
    assert_eq!(value["kind"]["through"], "2026-03-31");
    let mut keys: Vec<_> = value.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(keys, ["actor", "at", "id", "kind"]);
}

#[test]
fn test_settings_changed_serializes_as_tag_only() {
    let value = serde_json::to_value(AuditKind::SettingsChanged).unwrap();
    assert_eq!(value, json!({"type": "settings_changed"}));
}

#[test]
fn test_audit_kind_display_matches_table() {
    let u1 = "00000000-0000-0000-0000-000000000001";
    let u2 = "00000000-0000-0000-0000-000000000002";
    let u5 = "00000000-0000-0000-0000-000000000005";
    let expected = [
        format!("voucher A1 posted ({u1})"),
        format!("voucher {u1} reversed by storno {u2}"),
        format!("voucher A1 imported ({u1})"),
        format!("draft {u1} created"),
        format!("draft {u1} updated"),
        format!("draft {u1} deleted"),
        "period locked through 2026-03-31".to_string(),
        format!("fiscal year {u5} created"),
        format!("fiscal year {u5} closed"),
        "account 1930 created".to_string(),
        "account 1930 deactivated".to_string(),
        "chart seeded with 35 accounts".to_string(),
        "company settings changed".to_string(),
    ];
    for (kind, want) in all_kinds().iter().zip(expected) {
        assert_eq!(kind.to_string(), want);
    }
}

#[test]
fn test_audit_event_display_prefixes_utc_time_and_actor() {
    assert_eq!(
        event(AuditKind::SettingsChanged).to_string(),
        "2026-10-12T09:30:00Z max: company settings changed"
    );
}

#[test]
fn test_unknown_kind_tag_fails_to_deserialize() {
    let raw = json!({"type": "voucher_deleted", "id": "00000000-0000-0000-0000-000000000001"});
    assert!(serde_json::from_value::<AuditKind>(raw).is_err());
}
