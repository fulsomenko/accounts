use super::fixture;
use accounting_backend::{AccountingBackend, PostedFilter};
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{IdGen, VatCode, VoucherId};
use std::future::Future;
use std::sync::Arc;

async fn post_on(
    backend: &dyn AccountingBackend,
    ids: &dyn IdGen,
    plan: (&str, chrono::NaiveDate, u16, u16),
) -> PostedVoucher {
    let (series, date, debit, credit) = plan;
    let draft = fixture::draft(ids, series, date, debit, credit, 100);
    fixture::post(backend, ids, draft).await.expect("post")
}

async fn listed(backend: &dyn AccountingBackend, filter: PostedFilter) -> Vec<VoucherId> {
    let found = backend.list_posted(&filter).await.expect("list_posted");
    found.iter().map(PostedVoucher::id).collect()
}

pub async fn contract_list_posted_filters_by_year_series_range_and_account<Fut>(
    make: impl Fn() -> Fut,
) where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let b = &*backend;
    let v1 = post_on(b, &*ids, ("A", fixture::d(2026, 3, 1), 6110, 1930))
        .await
        .id();
    let v2 = post_on(b, &*ids, ("A", fixture::d(2026, 4, 1), 1930, 3001))
        .await
        .id();
    let v3 = post_on(b, &*ids, ("B", fixture::d(2026, 5, 1), 6110, 1930))
        .await
        .id();
    let v4 = post_on(b, &*ids, ("A", fixture::d(2025, 6, 1), 6110, 1930))
        .await
        .id();
    let year = Some(fixture::year_2026().id());
    let by_year = PostedFilter {
        year,
        ..Default::default()
    };
    assert_eq!(listed(b, by_year).await, vec![v1, v2, v3]);
    let by_series = PostedFilter {
        series: Some(fixture::series("B")),
        ..Default::default()
    };
    assert_eq!(listed(b, by_series).await, vec![v3]);
    let from = PostedFilter {
        from: Some(fixture::d(2026, 4, 1)),
        ..Default::default()
    };
    assert_eq!(listed(b, from).await, vec![v2, v3]);
    let to = PostedFilter {
        to: Some(fixture::d(2026, 3, 31)),
        ..Default::default()
    };
    assert_eq!(listed(b, to).await, vec![v4, v1]);
    let account = PostedFilter {
        account: Some(fixture::acct(3001)),
        ..Default::default()
    };
    assert_eq!(listed(b, account).await, vec![v2]);
    let combined = PostedFilter {
        year,
        series: Some(fixture::series("A")),
        from: Some(fixture::d(2026, 3, 15)),
        ..Default::default()
    };
    assert_eq!(listed(b, combined).await, vec![v2]);
}

pub async fn contract_list_posted_is_ordered_by_date_series_seq<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let b = &*backend;
    let late = post_on(b, &*ids, ("A", fixture::d(2026, 5, 1), 6110, 1930))
        .await
        .id();
    let early_a = post_on(b, &*ids, ("A", fixture::d(2026, 3, 1), 6110, 1930))
        .await
        .id();
    let early_b = post_on(b, &*ids, ("B", fixture::d(2026, 3, 1), 6110, 1930))
        .await
        .id();
    assert_eq!(
        listed(b, Default::default()).await,
        vec![early_a, early_b, late]
    );
}

pub async fn contract_posted_voucher_roundtrips_every_field<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let mut draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 12_345);
    draft.underlag = vec!["faktura-1.pdf".to_string(), "kvitto-2.pdf".to_string()];
    let line = draft.lines.remove(0);
    draft.lines.insert(
        0,
        line.with_description("Pennor").with_vat_code(VatCode::In),
    );
    let posted = fixture::post(&*backend, &*ids, draft).await.expect("post");
    let loaded = backend
        .get_posted(posted.id())
        .await
        .expect("get")
        .expect("some");
    assert_eq!(loaded, posted);
    assert_eq!(loaded.underlag().len(), 2);
    assert_eq!(loaded.lines()[0].description.as_deref(), Some("Pennor"));
    assert_eq!(loaded.lines()[0].vat_code, Some(VatCode::In));
    assert_eq!(
        loaded.registered_at(),
        accounting_domain::Clock::now(&fixture::clock())
    );
    assert_eq!(loaded.posted_by(), fixture::ACTOR);
}

pub async fn contract_probe_succeeds_on_fresh_backend<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    make().await.probe().await.expect("probe");
}

pub async fn contract_instance_id_is_stable_and_backend_name_is_set<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    assert_eq!(backend.instance_id(), backend.instance_id());
    assert!(["memory", "sqlite", "http"].contains(&backend.backend_name()));
}
