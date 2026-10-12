use super::fixture;
use accounting_backend::AccountingBackend;
use accounting_core::AccountingError;
use accounting_domain::audit::AuditKind;
use accounting_domain::voucher::DraftVoucher;
use std::future::Future;
use std::sync::Arc;

async fn save(
    backend: &dyn AccountingBackend,
    ids: &dyn accounting_domain::IdGen,
    draft: &DraftVoucher,
) {
    let event = fixture::event(ids, AuditKind::DraftCreated { id: draft.id });
    backend
        .save_draft(draft.clone(), event)
        .await
        .expect("save_draft");
}

pub async fn contract_drafts_are_invisible_to_posted_queries<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    save(&*backend, &*ids, &draft).await;
    assert!(backend
        .list_posted(&Default::default())
        .await
        .expect("list")
        .is_empty());
    assert!(backend.get_posted(draft.id).await.expect("get").is_none());
}

pub async fn contract_post_removes_the_stored_draft<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    save(&*backend, &*ids, &draft).await;
    fixture::post(&*backend, &*ids, draft.clone())
        .await
        .expect("post");
    assert!(backend.get_draft(draft.id).await.expect("get").is_none());
    assert!(backend.list_drafts().await.expect("list").is_empty());
}

pub async fn contract_save_draft_replaces_by_id<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let mut draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    save(&*backend, &*ids, &draft).await;
    draft.description = "Edited".to_string();
    let event = fixture::event(&*ids, AuditKind::DraftUpdated { id: draft.id });
    backend
        .save_draft(draft.clone(), event)
        .await
        .expect("save_draft");
    let listed = backend.list_drafts().await.expect("list");
    assert_eq!(listed, vec![draft]);
}

pub async fn contract_save_draft_with_posted_id_returns_conflict<Fut>(make: impl Fn() -> Fut)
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
    let event = fixture::event(&*ids, AuditKind::DraftCreated { id: draft.id });
    let err = backend
        .save_draft(draft, event)
        .await
        .expect_err("posted id");
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err}"
    );
    assert!(backend.list_drafts().await.expect("list").is_empty());
}

pub async fn contract_delete_unknown_draft_returns_not_found<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let event = fixture::event(&*ids, AuditKind::DraftDeleted { id: draft.id });
    let err = backend
        .delete_draft(draft.id, event)
        .await
        .expect_err("unknown");
    assert!(matches!(err, AccountingError::NotFound { .. }), "{err}");
}
