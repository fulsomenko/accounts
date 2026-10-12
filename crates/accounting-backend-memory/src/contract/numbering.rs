use super::fixture;
use accounting_backend::{AccountingBackend, AuditFilter, PostedFilter, PostingMeta};
use accounting_core::AccountingError;
use accounting_domain::audit::AuditKind;
use std::future::Future;
use std::sync::Arc;

pub async fn contract_post_numbering_is_gap_free_under_concurrency<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let mut tasks = tokio::task::JoinSet::new();
    for i in 0..20u32 {
        let (backend, ids) = (Arc::clone(&backend), Arc::clone(&ids));
        tasks.spawn(async move {
            let clock = fixture::clock();
            let date = fixture::d(2026, 3, 1 + i % 28);
            let draft = fixture::draft(&*ids, "A", date, 6110, 1930, 100 + i64::from(i));
            let meta = PostingMeta {
                posted_by: fixture::ACTOR,
                clock: &clock,
                ids: &*ids,
            };
            backend.post_voucher(draft, meta).await
        });
    }
    let mut seqs = Vec::new();
    while let Some(joined) = tasks.join_next().await {
        seqs.push(
            joined
                .expect("task panicked")
                .expect("post failed")
                .number()
                .seq,
        );
    }
    seqs.sort_unstable();
    assert_eq!(
        seqs,
        (1..=20).collect::<Vec<u32>>(),
        "seq must be exactly 1..=20: no gap, no duplicate"
    );
    let filter = PostedFilter {
        series: Some(fixture::series("A")),
        ..Default::default()
    };
    let listed = backend.list_posted(&filter).await.expect("list_posted");
    assert_eq!(listed.len(), 20, "every post persisted");
    let posted_events = backend
        .list_audit(&AuditFilter::default())
        .await
        .expect("list_audit")
        .into_iter()
        .filter(|e| matches!(e.kind, AuditKind::VoucherPosted { .. }))
        .count();
    assert_eq!(posted_events, 20, "one VoucherPosted event per post");
}

pub async fn contract_post_first_voucher_in_series_gets_seq_one<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let posted = fixture::post(&*backend, &*ids, draft).await.expect("post");
    assert_eq!(posted.number().series, fixture::series("A"));
    assert_eq!(posted.number().year, fixture::year_2026().id());
    assert_eq!(posted.number().seq, 1);
}

pub async fn contract_post_numbering_is_independent_per_series_and_year<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let plan = [
        ("A", fixture::d(2026, 3, 1), 1),
        ("A", fixture::d(2026, 3, 2), 2),
        ("B", fixture::d(2026, 3, 3), 1),
        ("A", fixture::d(2025, 3, 1), 1),
    ];
    for (series, date, expected) in plan {
        let draft = fixture::draft(&*ids, series, date, 6110, 1930, 100);
        let posted = fixture::post(&*backend, &*ids, draft).await.expect("post");
        assert_eq!(posted.number().seq, expected, "{series} {date}");
    }
}

pub async fn contract_post_rejected_draft_does_not_consume_a_number<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let mut bad = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    bad.lines[1].credit = accounting_domain::Amount::from_ore(200);
    fixture::post(&*backend, &*ids, bad)
        .await
        .expect_err("unbalanced draft must be rejected");
    let good = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let posted = fixture::post(&*backend, &*ids, good).await.expect("post");
    assert_eq!(posted.number().seq, 1);
}

pub async fn contract_post_same_draft_twice_returns_conflict_without_consuming_a_number<Fut>(
    make: impl Fn() -> Fut,
) where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    fixture::post(&*backend, &*ids, draft.clone())
        .await
        .expect("first post");
    let err = fixture::post(&*backend, &*ids, draft)
        .await
        .expect_err("second post must fail");
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err}"
    );
    let listed = backend
        .list_posted(&Default::default())
        .await
        .expect("list");
    assert_eq!(listed.len(), 1);
    let posted_events = fixture::audit_all(&*backend)
        .await
        .into_iter()
        .filter(|e| matches!(e.kind, AuditKind::VoucherPosted { .. }))
        .count();
    assert_eq!(posted_events, 1);
    let next = fixture::draft(&*ids, "A", fixture::d(2026, 3, 2), 6110, 1930, 100);
    let posted = fixture::post(&*backend, &*ids, next).await.expect("post");
    assert_eq!(posted.number().seq, 2);
}
