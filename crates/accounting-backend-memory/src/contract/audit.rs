use super::fixture;
use accounting_backend::{AccountingBackend, AuditFilter};
use accounting_core::AccountingError;
use accounting_domain::audit::AuditKind;
use accounting_domain::{AuditEvent, AuditEventId, FixedClock};
use chrono::{DateTime, TimeZone, Utc};
use std::future::Future;
use std::sync::Arc;

pub async fn contract_post_writes_voucher_posted_event_with_number<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let before = fixture::audit_len(&*backend).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let v = fixture::post(&*backend, &*ids, draft).await.expect("post");
    let new: Vec<_> = fixture::audit_all(&*backend).await.split_off(before);
    assert_eq!(new.len(), 1);
    let kind = AuditKind::VoucherPosted {
        id: v.id(),
        number: v.number().clone(),
    };
    assert_eq!(new[0].kind, kind);
    assert_eq!(new[0].actor, fixture::ACTOR);
}

pub async fn contract_storno_writes_posted_and_stornoed_events_in_order<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let v = fixture::post(&*backend, &*ids, draft).await.expect("post");
    let before = fixture::audit_len(&*backend).await;
    let storno = fixture::storno(&*ids, &v, fixture::d(2026, 3, 2));
    let s = fixture::post(&*backend, &*ids, storno)
        .await
        .expect("storno");
    let new: Vec<_> = fixture::audit_all(&*backend).await.split_off(before);
    let kinds: Vec<_> = new.into_iter().map(|e| e.kind).collect();
    let posted = AuditKind::VoucherPosted {
        id: s.id(),
        number: s.number().clone(),
    };
    let stornoed = AuditKind::VoucherStornoed {
        original: v.id(),
        storno: s.id(),
    };
    assert_eq!(kinds, vec![posted, stornoed]);
}

pub async fn contract_rejected_post_writes_no_audit_event<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let before = fixture::audit_len(&*backend).await;
    let mut bad = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    bad.lines.pop();
    fixture::post(&*backend, &*ids, bad)
        .await
        .expect_err("one-line voucher must be rejected");
    assert_eq!(fixture::audit_len(&*backend).await, before);
}

async fn assert_appended(backend: &dyn AccountingBackend, before: usize, expected: &AuditEvent) {
    let all = fixture::audit_all(backend).await;
    assert_eq!(all.len(), before + 1, "exactly one event appended");
    assert_eq!(all.last(), Some(expected));
}

pub async fn contract_every_mutation_appends_exactly_its_event<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let number = fixture::acct(4010);
    let mut before = fixture::audit_len(&*backend).await;
    let ev = fixture::event(&*ids, AuditKind::AccountCreated { number });
    let account = fixture::account(4010, "Extra");
    backend
        .create_account(account, ev.clone())
        .await
        .expect("create_account");
    assert_appended(&*backend, before, &ev).await;
    before += 1;
    let ev = fixture::event(&*ids, AuditKind::AccountDeactivated { number });
    backend
        .set_account_active(number, false, ev.clone())
        .await
        .expect("set_active");
    assert_appended(&*backend, before, &ev).await;
    before += 1;
    let ev = fixture::event(&*ids, AuditKind::SettingsChanged);
    backend
        .put_settings(fixture::settings(), ev.clone())
        .await
        .expect("put_settings");
    assert_appended(&*backend, before, &ev).await;
    before += 1;
    let year = fixture::year_of(2027);
    let ev = fixture::event(&*ids, AuditKind::FiscalYearCreated { id: year.id() });
    backend
        .create_fiscal_year(year, ev.clone())
        .await
        .expect("create_fiscal_year");
    assert_appended(&*backend, before, &ev).await;
    before += 1;
    draft_events(&*backend, &*ids, before).await;
}

async fn draft_events(
    backend: &dyn AccountingBackend,
    ids: &dyn accounting_domain::IdGen,
    before: usize,
) {
    let draft = fixture::draft(ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let id = draft.id;
    let ev = fixture::event(ids, AuditKind::DraftCreated { id });
    backend
        .save_draft(draft, ev.clone())
        .await
        .expect("save_draft");
    assert_appended(backend, before, &ev).await;
    let ev = fixture::event(ids, AuditKind::DraftDeleted { id });
    backend
        .delete_draft(id, ev.clone())
        .await
        .expect("delete_draft");
    assert_appended(backend, before + 1, &ev).await;
}

pub async fn contract_failed_mutation_appends_no_event<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let before = fixture::audit_len(&*backend).await;
    let number = fixture::acct(6110);
    let ev = fixture::event(&*ids, AuditKind::AccountCreated { number });
    let err = backend
        .create_account(fixture::account(6110, "Dup"), ev)
        .await
        .expect_err("duplicate account");
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err}"
    );
    assert_eq!(fixture::audit_len(&*backend).await, before);
}

pub async fn contract_list_audit_limit_returns_most_recent_in_ascending_order<Fut>(
    make: impl Fn() -> Fut,
) where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let all = fixture::audit_all(&*backend).await;
    let filter = AuditFilter {
        limit: Some(2),
        ..Default::default()
    };
    let limited = backend.list_audit(&filter).await.expect("list_audit");
    assert_eq!(limited, all[all.len() - 2..].to_vec());
}

fn at(hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 7, 1, hour, 0, 0).unwrap()
}

async fn create_account_at(
    backend: &dyn AccountingBackend,
    ids: &dyn accounting_domain::IdGen,
    number: u16,
    hour: u32,
) -> AuditEventId {
    let kind = AuditKind::AccountCreated {
        number: fixture::acct(number),
    };
    let event = AuditEvent::new(ids, &FixedClock::new(at(hour)), fixture::ACTOR, kind);
    let id = event.id;
    let account = fixture::account(number, "Timed");
    backend
        .create_account(account, event)
        .await
        .expect("create_account");
    id
}

async fn audit_ids(
    backend: &dyn AccountingBackend,
    from: Option<u32>,
    to: Option<u32>,
) -> Vec<AuditEventId> {
    let filter = AuditFilter {
        from: from.map(at),
        to: to.map(at),
        limit: None,
    };
    let events = backend.list_audit(&filter).await.expect("list_audit");
    events.into_iter().map(|e| e.id).collect()
}

pub async fn contract_list_audit_filters_by_from_and_to<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let seed: Vec<_> = fixture::audit_all(&*backend)
        .await
        .into_iter()
        .map(|e| e.id)
        .collect();
    let e10 = create_account_at(&*backend, &*ids, 4010, 10).await;
    let e11 = create_account_at(&*backend, &*ids, 4020, 11).await;
    let e12 = create_account_at(&*backend, &*ids, 4030, 12).await;
    assert_eq!(audit_ids(&*backend, Some(11), None).await, vec![e11, e12]);
    assert_eq!(
        audit_ids(&*backend, Some(10), Some(11)).await,
        vec![e10, e11]
    );
    let mut up_to_ten = seed;
    up_to_ten.push(e10);
    assert_eq!(audit_ids(&*backend, None, Some(10)).await, up_to_ten);
}

pub async fn contract_reused_event_id_returns_conflict_and_changes_nothing<Fut>(
    make: impl Fn() -> Fut,
) where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let first = fixture::event(
        &*ids,
        AuditKind::AccountCreated {
            number: fixture::acct(4010),
        },
    );
    backend
        .create_account(fixture::account(4010, "First"), first.clone())
        .await
        .expect("create_account");
    let before = fixture::audit_len(&*backend).await;
    let reused = AuditEvent {
        kind: AuditKind::AccountCreated {
            number: fixture::acct(4020),
        },
        ..first
    };
    let err = backend
        .create_account(fixture::account(4020, "Second"), reused)
        .await
        .expect_err("reused event id");
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err}"
    );
    assert!(backend
        .get_account(fixture::acct(4020))
        .await
        .expect("get")
        .is_none());
    assert_eq!(fixture::audit_len(&*backend).await, before);
}
