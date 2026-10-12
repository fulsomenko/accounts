use super::fixture;
use accounting_backend::AccountingBackend;
use accounting_core::AccountingError;
use accounting_domain::audit::AuditKind;
use accounting_domain::voucher::VoucherError;
use std::future::Future;
use std::sync::Arc;

pub async fn contract_post_storno_sets_back_pointer_on_original<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let v = fixture::post(&*backend, &*ids, draft).await.expect("post");
    let storno = fixture::storno(&*ids, &v, fixture::d(2026, 3, 2));
    let s = fixture::post(&*backend, &*ids, storno)
        .await
        .expect("storno");
    let original = backend
        .get_posted(v.id())
        .await
        .expect("get")
        .expect("some");
    assert_eq!(original.stornoed_by(), Some(s.id()));
    assert_eq!(s.storno_of(), Some(v.id()));
    assert_eq!(s.lines()[0].credit, v.lines()[0].debit);
    assert_eq!(s.lines()[1].debit, v.lines()[1].credit);
}

pub async fn contract_post_second_storno_of_same_voucher_is_rejected<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let v = fixture::post(&*backend, &*ids, draft).await.expect("post");
    let first = fixture::storno(&*ids, &v, fixture::d(2026, 3, 2));
    let second = fixture::storno(&*ids, &v, fixture::d(2026, 3, 3));
    let first = fixture::post(&*backend, &*ids, first).await.expect("first");
    let err = fixture::post(&*backend, &*ids, second)
        .await
        .expect_err("second storno must fail");
    let expected = AccountingError::from(VoucherError::AlreadyStornoed {
        original: v.id(),
        by: first.id(),
    });
    assert_eq!(err.to_string(), expected.to_string());
    let original = backend
        .get_posted(v.id())
        .await
        .expect("get")
        .expect("some");
    assert_eq!(original.stornoed_by(), Some(first.id()));
    let next = fixture::draft(&*ids, "A", fixture::d(2026, 3, 4), 6110, 1930, 100);
    let posted = fixture::post(&*backend, &*ids, next).await.expect("post");
    assert_eq!(posted.number().seq, 3);
}

pub async fn contract_post_storno_of_unknown_voucher_is_rejected<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let other = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    fixture::seed(&*other, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let v = fixture::post(&*other, &*ids, draft).await.expect("post");
    let storno = fixture::storno(&*ids, &v, fixture::d(2026, 3, 2));
    let err = fixture::post(&*backend, &*ids, storno)
        .await
        .expect_err("storno of unknown original must fail");
    let expected = AccountingError::from(VoucherError::StornoOriginalMismatch {
        expected: Some(v.id()),
        got: None,
    });
    assert_eq!(err.to_string(), expected.to_string());
    let listed = backend
        .list_posted(&Default::default())
        .await
        .expect("list");
    assert!(listed.is_empty());
}

pub async fn contract_saved_storno_draft_roundtrips_storno_of<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let v = fixture::post(&*backend, &*ids, draft).await.expect("post");
    let storno = fixture::storno(&*ids, &v, fixture::d(2026, 3, 2));
    let event = fixture::event(&*ids, AuditKind::DraftCreated { id: storno.id });
    backend
        .save_draft(storno.clone(), event)
        .await
        .expect("save_draft");
    let loaded = backend
        .get_draft(storno.id)
        .await
        .expect("get")
        .expect("some");
    assert_eq!(loaded.storno_of(), Some(v.id()));
    assert_eq!(loaded.lines, storno.lines);
    assert_eq!(loaded, storno);
}
