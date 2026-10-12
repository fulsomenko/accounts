use super::fixture;
use accounting_backend::AccountingBackend;
use accounting_core::AccountingError;
use accounting_domain::audit::AuditKind;
use accounting_domain::FiscalYearId;
use std::future::Future;
use std::sync::Arc;
use uuid::Uuid;

async fn create(backend: &dyn AccountingBackend, ids: &dyn accounting_domain::IdGen, n: u16) {
    let kind = AuditKind::AccountCreated {
        number: fixture::acct(n),
    };
    let event = fixture::event(ids, kind);
    backend
        .create_account(fixture::account(n, "Extra"), event)
        .await
        .expect("create_account");
}

pub async fn contract_create_duplicate_account_returns_conflict<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let kind = AuditKind::AccountCreated {
        number: fixture::acct(1930),
    };
    let err = backend
        .create_account(fixture::account(1930, "Dup"), fixture::event(&*ids, kind))
        .await
        .expect_err("duplicate");
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err}"
    );
}

pub async fn contract_set_account_active_roundtrips<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let number = fixture::acct(6110);
    for active in [false, true] {
        let event = fixture::event(&*ids, AuditKind::AccountDeactivated { number });
        backend
            .set_account_active(number, active, event)
            .await
            .expect("set_active");
        let account = backend
            .get_account(number)
            .await
            .expect("get")
            .expect("some");
        assert_eq!(account.active, active);
    }
    let kind = AuditKind::AccountDeactivated {
        number: fixture::acct(4999),
    };
    let err = backend
        .set_account_active(fixture::acct(4999), false, fixture::event(&*ids, kind))
        .await
        .expect_err("unknown account");
    assert!(matches!(err, AccountingError::NotFound { .. }), "{err}");
}

pub async fn contract_get_account_and_get_fiscal_year_return_none_for_unknown<Fut>(
    make: impl Fn() -> Fut,
) where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let known = backend.get_account(fixture::acct(1930)).await.expect("get");
    assert_eq!(known, Some(fixture::account(1930, "Seed")));
    assert!(backend
        .get_account(fixture::acct(4999))
        .await
        .expect("get")
        .is_none());
    let year = backend
        .get_fiscal_year(fixture::year_2025().id())
        .await
        .expect("get");
    assert_eq!(year, Some(fixture::year_2025()));
    let unknown = FiscalYearId::from(Uuid::from_u128(1));
    assert!(backend
        .get_fiscal_year(unknown)
        .await
        .expect("get")
        .is_none());
}

pub async fn contract_seed_chart_on_non_empty_store_returns_conflict<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let event = fixture::event(&*ids, AuditKind::ChartSeeded { count: 1 });
    let err = backend
        .seed_chart(vec![fixture::account(4010, "Extra")], event)
        .await
        .expect_err("non-empty");
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err}"
    );
    assert!(backend
        .get_account(fixture::acct(4010))
        .await
        .expect("get")
        .is_none());
}

pub async fn contract_list_accounts_is_ordered_by_number<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    create(&*backend, &*ids, 1510).await;
    create(&*backend, &*ids, 7010).await;
    let numbers: Vec<_> = backend
        .list_accounts()
        .await
        .expect("list")
        .into_iter()
        .map(|a| a.number)
        .collect();
    assert_eq!(numbers.len(), 11);
    assert!(numbers.windows(2).all(|w| w[0] < w[1]), "{numbers:?}");
}

pub async fn contract_settings_roundtrip_and_none_before_first_put<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    assert!(backend.get_settings().await.expect("get").is_none());
    let event = fixture::event(&*ids, AuditKind::SettingsChanged);
    backend
        .put_settings(fixture::settings(), event)
        .await
        .expect("put");
    assert_eq!(
        backend.get_settings().await.expect("get"),
        Some(fixture::settings())
    );
}

pub async fn contract_create_overlapping_fiscal_year_returns_conflict<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let id = FiscalYearId::from(Uuid::from_u128(9));
    let overlap = accounting_domain::period::FiscalYear::restore(
        id,
        fixture::d(2026, 7, 1),
        fixture::d(2027, 6, 30),
        accounting_domain::period::FiscalYearStatus::Open,
    );
    let event = fixture::event(&*ids, AuditKind::FiscalYearCreated { id });
    let err = backend
        .create_fiscal_year(overlap, event)
        .await
        .expect_err("overlap");
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err}"
    );
    assert_eq!(backend.list_fiscal_years().await.expect("list").len(), 2);
}

pub async fn contract_list_fiscal_years_is_ordered_by_start<Fut>(make: impl Fn() -> Fut)
where
    Fut: Future<Output = Arc<dyn AccountingBackend>>,
{
    let backend = make().await;
    let ids = fixture::ids();
    fixture::seed(&*backend, &*ids).await;
    let year = fixture::year_of(2024);
    let event = fixture::event(&*ids, AuditKind::FiscalYearCreated { id: year.id() });
    backend
        .create_fiscal_year(year, event)
        .await
        .expect("create");
    let listed: Vec<_> = backend
        .list_fiscal_years()
        .await
        .expect("list")
        .into_iter()
        .map(|y| y.id())
        .collect();
    let expected = [2024, 2025, 2026].map(|n| fixture::year_of(n).id());
    assert_eq!(listed, expected.to_vec());
}
