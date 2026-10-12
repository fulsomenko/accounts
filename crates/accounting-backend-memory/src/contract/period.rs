use super::fixture;
use accounting_backend::{AccountingBackend, CloseYearRequest, PostingMeta};
use accounting_core::AccountingError;
use accounting_domain::audit::AuditKind;
use accounting_domain::period::NotPostable;
use accounting_domain::voucher::VoucherError;
use std::future::Future;
use std::sync::Arc;

pub async fn contract_post_into_closed_year_is_rejected<Fut>(make: impl Fn() -> Fut)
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
    let year = fixture::year_2025();
    let request = CloseYearRequest {
        year: year.id(),
        closing: Vec::new(),
        expected_posted_count: 0,
    };
    backend.close_year(request, meta).await.expect("close");
    let date = fixture::d(2025, 6, 1);
    let draft = fixture::draft(&*ids, "A", date, 6110, 1930, 100);
    let err = fixture::post(&*backend, &*ids, draft)
        .await
        .expect_err("closed year must reject");
    let expected = AccountingError::from(VoucherError::from(NotPostable::YearClosed {
        date,
        start: year.start(),
        end: year.end(),
    }));
    assert_eq!(err.to_string(), expected.to_string());
    assert!(backend
        .list_posted(&Default::default())
        .await
        .expect("list")
        .is_empty());
    let next = fixture::draft(&*ids, "A", fixture::d(2026, 1, 5), 6110, 1930, 100);
    let posted = fixture::post(&*backend, &*ids, next).await.expect("post");
    assert_eq!(posted.number().seq, 1);
}

pub async fn contract_post_on_or_before_locked_through_is_rejected<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let mut settings = fixture::settings();
    settings
        .lock_through(fixture::d(2026, 3, 31))
        .expect("lock_through");
    let event = fixture::event(
        &*ids,
        AuditKind::PeriodLocked {
            through: fixture::d(2026, 3, 31),
        },
    );
    backend
        .put_settings(settings, event)
        .await
        .expect("put_settings");
    for date in [fixture::d(2026, 3, 31), fixture::d(2026, 3, 1)] {
        let draft = fixture::draft(&*ids, "A", date, 6110, 1930, 100);
        let result = fixture::post(&*backend, &*ids, draft).await;
        assert!(result.is_err(), "{date} is locked");
    }
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 4, 1), 6110, 1930, 100);
    let posted = fixture::post(&*backend, &*ids, draft).await.expect("post");
    assert_eq!(posted.number().seq, 1);
}

pub async fn contract_post_date_outside_any_fiscal_year_is_rejected<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let date = fixture::d(2027, 1, 1);
    let draft = fixture::draft(&*ids, "A", date, 6110, 1930, 100);
    let err = fixture::post(&*backend, &*ids, draft)
        .await
        .expect_err("no fiscal year");
    let expected = AccountingError::from(VoucherError::from(NotPostable::NoFiscalYear { date }));
    assert!(matches!(err, AccountingError::InvalidInput { .. }), "{err}");
    assert_eq!(err.to_string(), expected.to_string());
}

pub async fn contract_post_on_inactive_account_is_rejected<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let number = fixture::acct(6110);
    let event = fixture::event(&*ids, AuditKind::AccountDeactivated { number });
    backend
        .set_account_active(number, false, event)
        .await
        .expect("deactivate");
    let draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 100);
    let err = fixture::post(&*backend, &*ids, draft)
        .await
        .expect_err("inactive account");
    assert!(matches!(err, AccountingError::InvalidInput { .. }), "{err}");
}
