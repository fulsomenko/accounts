use super::fixture;
use accounting_backend::{AccountingBackend, CloseYearRequest, ImportItem, PostingMeta};
use accounting_core::{AccountingError, AccountingResult};
use accounting_domain::audit::AuditKind;
use accounting_domain::period::NotPostable;
use accounting_domain::voucher::{PostedVoucher, VoucherError, VoucherNumber};
use accounting_domain::IdGen;
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use std::future::Future;
use std::sync::Arc;

fn registered(seq: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, seq, 0, 0, 0).unwrap()
}

fn item_on(ids: &dyn IdGen, date: NaiveDate, seq: u32) -> ImportItem {
    let year = if date.format("%Y").to_string() == "2025" {
        fixture::year_2025()
    } else {
        fixture::year_2026()
    };
    ImportItem {
        draft: fixture::draft(ids, "A", date, 6110, 1930, 100),
        number: VoucherNumber {
            series: fixture::series("A"),
            year: year.id(),
            seq,
        },
        registered_at: registered(seq),
        posted_by: format!("sign{seq}"),
    }
}

fn items(ids: &dyn IdGen, seqs: &[u32]) -> Vec<ImportItem> {
    seqs.iter()
        .map(|s| item_on(ids, fixture::d(2026, 1, 10 + s), *s))
        .collect()
}

async fn import(
    backend: &dyn AccountingBackend,
    ids: &dyn IdGen,
    items: Vec<ImportItem>,
) -> AccountingResult<Vec<PostedVoucher>> {
    let clock = fixture::clock();
    let meta = PostingMeta {
        posted_by: fixture::ACTOR,
        clock: &clock,
        ids,
    };
    backend.import_posted(items, meta).await
}

fn assert_conflict(err: &AccountingError) {
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err}"
    );
}

async fn assert_nothing_written(backend: &dyn AccountingBackend, audit_before: usize) {
    let listed = backend.list_posted(&Default::default()).await.unwrap();
    assert!(listed.is_empty(), "no posted voucher may remain");
    assert_eq!(fixture::audit_len(backend).await, audit_before);
}

pub async fn contract_import_posted_preserves_number_and_registered_at<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let stored = import(&*backend, &*ids, items(&*ids, &[1, 2, 3]))
        .await
        .expect("import");
    assert_eq!(stored.len(), 3);
    for (v, seq) in stored.iter().zip(1u32..) {
        let got = backend.get_posted(v.id()).await.unwrap().expect("stored");
        assert_eq!(got.number().seq, seq);
        assert_eq!(got.number().series, fixture::series("A"));
        assert_eq!(got.registered_at(), registered(seq));
        assert_eq!(got.posted_by(), format!("sign{seq}"));
    }
}

pub async fn contract_import_posted_rejects_duplicate_number<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    import(&*backend, &*ids, items(&*ids, &[1, 2, 3]))
        .await
        .expect("import");
    let err = import(&*backend, &*ids, items(&*ids, &[3]))
        .await
        .expect_err("duplicate number");
    assert_conflict(&err);
    assert_eq!(
        backend
            .list_posted(&Default::default())
            .await
            .unwrap()
            .len(),
        3
    );
}

pub async fn contract_import_posted_rejects_gap<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    import(&*backend, &*ids, items(&*ids, &[1, 2, 3]))
        .await
        .expect("import");
    let err = import(&*backend, &*ids, items(&*ids, &[5]))
        .await
        .expect_err("gap");
    assert_conflict(&err);
    import(&*backend, &*ids, items(&*ids, &[4]))
        .await
        .expect("A4 continues the series");
}

pub async fn contract_import_posted_batch_is_atomic<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let audit_before = fixture::audit_len(&*backend).await;
    let err = import(&*backend, &*ids, items(&*ids, &[1, 2, 4]))
        .await
        .expect_err("gap inside the batch");
    assert_conflict(&err);
    assert_nothing_written(&*backend, audit_before).await;
}

async fn expected_post_error(
    backend: &dyn AccountingBackend,
    ids: &dyn IdGen,
    date: NaiveDate,
) -> String {
    let draft = fixture::draft(ids, "A", date, 6110, 1930, 100);
    fixture::post(backend, ids, draft)
        .await
        .expect_err("post_voucher must reject this date")
        .to_string()
}

pub async fn contract_import_posted_rejects_closed_year<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let clock = fixture::clock();
    let meta = PostingMeta {
        posted_by: fixture::ACTOR,
        clock: &clock,
        ids: &*ids,
    };
    let request = CloseYearRequest {
        year: fixture::year_2025().id(),
        closing: Vec::new(),
        expected_posted_count: 0,
    };
    backend.close_year(request, meta).await.expect("close");
    let date = fixture::d(2025, 6, 1);
    let year = fixture::year_2025();
    let expected = AccountingError::from(VoucherError::from(NotPostable::YearClosed {
        date,
        start: year.start(),
        end: year.end(),
    }))
    .to_string();
    assert_eq!(expected_post_error(&*backend, &*ids, date).await, expected);
    let audit_before = fixture::audit_len(&*backend).await;
    let err = import(&*backend, &*ids, vec![item_on(&*ids, date, 1)])
        .await
        .expect_err("closed year");
    assert_eq!(err.to_string(), expected);
    assert_nothing_written(&*backend, audit_before).await;
}

pub async fn contract_import_posted_rejects_locked_period<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let through = fixture::d(2026, 3, 31);
    let mut settings = fixture::settings();
    settings.lock_through(through).expect("lock_through");
    let event = fixture::event(&*ids, AuditKind::PeriodLocked { through });
    backend.put_settings(settings, event).await.expect("put");
    let date = fixture::d(2026, 3, 1);
    let expected = AccountingError::from(VoucherError::from(NotPostable::PeriodLocked {
        date,
        locked_through: through,
    }))
    .to_string();
    assert_eq!(expected_post_error(&*backend, &*ids, date).await, expected);
    let audit_before = fixture::audit_len(&*backend).await;
    let err = import(&*backend, &*ids, vec![item_on(&*ids, date, 1)])
        .await
        .expect_err("locked period");
    assert_eq!(err.to_string(), expected);
    assert_nothing_written(&*backend, audit_before).await;
}

pub async fn contract_import_posted_appends_audit_event_per_voucher<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let before = fixture::audit_len(&*backend).await;
    let stored = import(&*backend, &*ids, items(&*ids, &[1, 2, 3]))
        .await
        .expect("import");
    let events: Vec<_> = fixture::audit_all(&*backend)
        .await
        .into_iter()
        .skip(before)
        .collect();
    assert_eq!(events.len(), 3);
    for (event, voucher) in events.iter().zip(&stored) {
        assert_eq!(event.actor, fixture::ACTOR);
        assert_eq!(
            event.kind,
            AuditKind::VoucherImported {
                id: voucher.id(),
                number: voucher.number().clone()
            }
        );
    }
}

pub async fn contract_import_posted_rejects_already_posted_id<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    fixture::post(&*backend, &*ids, draft.clone())
        .await
        .expect("post");
    let audit_before = fixture::audit_len(&*backend).await;
    let mut again = item_on(&*ids, fixture::d(2026, 3, 1), 2);
    again.draft = draft;
    let err = import(&*backend, &*ids, vec![again])
        .await
        .expect_err("id already posted");
    assert_conflict(&err);
    assert_eq!(
        backend
            .list_posted(&Default::default())
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(fixture::audit_len(&*backend).await, audit_before);
}

pub async fn contract_post_after_import_continues_sequence<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    import(&*backend, &*ids, items(&*ids, &[1, 2, 3, 4]))
        .await
        .expect("import");
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 6, 1), 6110, 1930, 100);
    let posted = fixture::post(&*backend, &*ids, draft).await.expect("post");
    assert_eq!(posted.number().seq, 5);
}
