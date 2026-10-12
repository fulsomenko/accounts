use super::fixture;
use accounting_backend::{AccountingBackend, CloseYearRequest, PostingMeta};
use accounting_core::AccountingError;
use accounting_domain::audit::AuditKind;
use accounting_domain::{FiscalYearId, IdGen};
use std::future::Future;
use std::sync::Arc;

async fn close(
    backend: &dyn AccountingBackend,
    ids: &dyn IdGen,
    request: CloseYearRequest,
) -> Result<Vec<accounting_domain::voucher::PostedVoucher>, AccountingError> {
    let clock = fixture::clock();
    let meta = PostingMeta {
        posted_by: fixture::ACTOR,
        clock: &clock,
        ids,
    };
    backend.close_year(request, meta).await
}

fn request(
    year: FiscalYearId,
    closing: Vec<accounting_domain::voucher::DraftVoucher>,
    count: usize,
) -> CloseYearRequest {
    CloseYearRequest {
        year,
        closing,
        expected_posted_count: count,
    }
}

async fn post_in_2025(backend: &dyn AccountingBackend, ids: &dyn IdGen) {
    let draft = fixture::draft(ids, "A", fixture::d(2025, 6, 1), 6110, 1930, 500);
    fixture::post(backend, ids, draft).await.expect("post");
}

async fn year_is_open(backend: &dyn AccountingBackend, id: FiscalYearId) -> bool {
    let year = backend
        .get_fiscal_year(id)
        .await
        .expect("get")
        .expect("some");
    year.is_open()
}

pub async fn contract_close_year_posts_closing_vouchers_and_marks_closed<Fut>(
    make: impl Fn() -> Fut,
) where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    post_in_2025(&*backend, &*ids).await;
    let closing = fixture::draft(&*ids, "A", fixture::d(2025, 12, 31), 8999, 2099, 500);
    let year = fixture::year_2025().id();
    let posted = close(&*backend, &*ids, request(year, vec![closing], 1))
        .await
        .expect("close_year");
    assert_eq!(posted.len(), 1);
    assert_eq!(posted[0].number().seq, 2);
    assert!(!year_is_open(&*backend, year).await);
    let kinds: Vec<_> = fixture::audit_all(&*backend)
        .await
        .into_iter()
        .map(|e| e.kind)
        .collect();
    let tail = &kinds[kinds.len() - 2..];
    let expected = [
        AuditKind::VoucherPosted {
            id: posted[0].id(),
            number: posted[0].number().clone(),
        },
        AuditKind::YearClosed { id: year },
    ];
    assert_eq!(tail, expected);
}

pub async fn contract_close_year_with_draft_in_year_returns_conflict<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2025, 12, 1), 6110, 1930, 100);
    let event = fixture::event(&*ids, AuditKind::DraftCreated { id: draft.id });
    backend.save_draft(draft, event).await.expect("save_draft");
    let year = fixture::year_2025().id();
    let err = close(&*backend, &*ids, request(year, Vec::new(), 0))
        .await
        .expect_err("draft in year");
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err}"
    );
    assert!(year_is_open(&*backend, year).await);
    assert!(backend
        .list_posted(&Default::default())
        .await
        .expect("list")
        .is_empty());
}

pub async fn contract_close_year_with_stale_count_returns_conflict<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    post_in_2025(&*backend, &*ids).await;
    let year = fixture::year_2025().id();
    let err = close(&*backend, &*ids, request(year, Vec::new(), 0))
        .await
        .expect_err("stale count");
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err}"
    );
    assert!(year_is_open(&*backend, year).await);
}

pub async fn contract_close_year_is_all_or_nothing<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let before = fixture::audit_len(&*backend).await;
    let valid = fixture::draft(&*ids, "A", fixture::d(2025, 12, 31), 8999, 2099, 500);
    let mut unbalanced = fixture::draft(&*ids, "A", fixture::d(2025, 12, 31), 8999, 2099, 500);
    unbalanced.lines[1].credit = accounting_domain::Amount::from_ore(900);
    let year = fixture::year_2025().id();
    close(&*backend, &*ids, request(year, vec![valid, unbalanced], 0))
        .await
        .expect_err("unbalanced closing draft");
    assert!(backend
        .list_posted(&Default::default())
        .await
        .expect("list")
        .is_empty());
    assert!(year_is_open(&*backend, year).await);
    assert_eq!(fixture::audit_len(&*backend).await, before);
}

pub async fn contract_close_year_with_closing_draft_outside_the_year_is_rejected<Fut>(
    make: impl Fn() -> Fut,
) where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let before = fixture::audit_len(&*backend).await;
    let stray = fixture::draft(&*ids, "A", fixture::d(2026, 1, 15), 8999, 2099, 500);
    let year = fixture::year_2025().id();
    let err = close(&*backend, &*ids, request(year, vec![stray], 0))
        .await
        .expect_err("closing draft outside the year");
    assert!(matches!(err, AccountingError::InvalidInput { .. }), "{err}");
    assert!(year_is_open(&*backend, year).await);
    assert!(backend
        .list_posted(&Default::default())
        .await
        .expect("list")
        .is_empty());
    assert_eq!(fixture::audit_len(&*backend).await, before);
}
