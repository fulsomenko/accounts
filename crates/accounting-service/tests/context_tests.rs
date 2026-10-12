mod common;

use accounting_backend_memory::MemoryBackend;
use accounting_domain::audit::AuditKind;
use accounting_domain::chart::{bas2026, default_vat_box};
use accounting_domain::{MomsRuta, VoucherId};
use accounting_service::{
    AccountFilter, AccountingOperations, AuditFilter, Invalidation, NewAccount,
};
use chrono::{TimeZone, Utc};
use common::*;
use std::sync::Arc;

#[tokio::test]
async fn test_initialize_seeds_bas2026_chart_settings_and_first_year() {
    let ctx = bare_context();
    let inv = ctx.initialize(init_input(d(2026, 12, 31))).await.unwrap();
    let chart_len = bas2026().unwrap().len();

    assert_eq!(inv, Invalidation::ALL);
    assert_eq!(
        ctx.list_accounts(AccountFilter::All).await.unwrap().len(),
        chart_len
    );
    assert_eq!(ctx.get_settings().await.unwrap().name, "Test AB");
    let years = ctx.list_fiscal_years().await.unwrap();
    assert_eq!(years.len(), 1);
    assert_eq!(
        (years[0].start(), years[0].end()),
        (d(2026, 1, 1), d(2026, 12, 31))
    );
    let events = ctx.list_audit_events(AuditFilter::default()).await.unwrap();
    let seeded: Vec<_> = events
        .iter()
        .filter_map(|e| match e.kind {
            AuditKind::ChartSeeded { count } => Some(count),
            _ => None,
        })
        .collect();
    assert_eq!(seeded, vec![chart_len]);
}

#[tokio::test]
async fn test_context_accessors_expose_injected_parts() {
    let ctx = bare_context();
    let at = Utc.with_ymd_and_hms(2026, 3, 15, 10, 0, 0).unwrap();

    assert_eq!(ctx.backend().backend_name(), "memory");
    assert_eq!(ctx.clock().now(), at);
    assert_eq!(
        VoucherId::generate(ctx.ids()).as_uuid(),
        uuid::Uuid::from_u128(1)
    );
    assert_eq!(ctx.ids().next_id(), uuid::Uuid::from_u128(2));
}

#[tokio::test]
async fn test_initialize_twice_returns_error() {
    let ctx = fixture().await;
    let before = ctx.list_accounts(AccountFilter::All).await.unwrap().len();

    assert!(ctx.initialize(init_input(d(2026, 12, 31))).await.is_err());
    assert_eq!(
        ctx.list_accounts(AccountFilter::All).await.unwrap().len(),
        before
    );
}

#[tokio::test]
async fn test_initialize_with_invalid_year_end_writes_nothing() {
    let ctx = bare_context();

    assert!(ctx.initialize(init_input(d(2026, 12, 30))).await.is_err());
    assert!(matches!(
        ctx.get_settings().await,
        Err(accounting_core::AccountingError::NotFound { .. })
    ));
    assert!(ctx
        .list_accounts(AccountFilter::All)
        .await
        .unwrap()
        .is_empty());
    assert!(ctx
        .list_audit_events(AuditFilter::default())
        .await
        .unwrap()
        .is_empty());
    ctx.initialize(init_input(d(2026, 12, 31))).await.unwrap();
}

#[tokio::test]
async fn test_create_account_without_vat_box_keeps_default_vat_box() {
    let ctx = bare_context();
    let input = NewAccount {
        number: acct(2640),
        name: "Ingående moms".into(),
        sru_code: None,
        vat_box: None,
    };
    let (_, inv) = ctx.create_account(input).await.unwrap();

    assert_eq!(inv, Invalidation::accounts());
    assert_eq!(
        ctx.get_account(acct(2640)).await.unwrap().vat_box,
        default_vat_box(acct(2640))
    );
    assert_eq!(default_vat_box(acct(2640)), Some(MomsRuta::R48));
}

#[tokio::test]
async fn test_balance_date_is_today_inside_a_fiscal_year() {
    let ctx = fixture().await;
    assert_eq!(ctx.balance_date().await.unwrap(), Some(d(2026, 3, 15)));
}

#[tokio::test]
async fn test_balance_date_after_last_year_end_is_that_year_end() {
    let backend = Arc::new(MemoryBackend::new());
    context_at(backend.clone(), 2026, 3, 15)
        .initialize(init_input(d(2026, 12, 31)))
        .await
        .unwrap();
    let later = context_at(backend, 2027, 2, 1);

    assert_eq!(later.balance_date().await.unwrap(), Some(d(2026, 12, 31)));
}

#[tokio::test]
async fn test_balance_date_before_first_year_is_none() {
    let backend = Arc::new(MemoryBackend::new());
    context_at(backend.clone(), 2026, 3, 15)
        .initialize(init_input(d(2026, 12, 31)))
        .await
        .unwrap();
    let earlier = context_at(backend, 2025, 6, 1);

    assert_eq!(earlier.balance_date().await.unwrap(), None);
}

#[tokio::test]
async fn test_lock_through_cannot_move_backwards() {
    let ctx = fixture().await;
    ctx.lock_through(d(2026, 3, 31)).await.unwrap();

    assert!(ctx.lock_through(d(2026, 1, 31)).await.is_err());
    assert_eq!(
        ctx.get_settings().await.unwrap().locked_through(),
        Some(d(2026, 3, 31))
    );
}

#[tokio::test]
async fn test_update_settings_changes_name_keeps_lock_and_returns_settings_invalidation() {
    let ctx = fixture().await;
    ctx.lock_through(d(2026, 3, 31)).await.unwrap();
    let (settings, inv) = ctx.update_settings(rename("Nytt AB")).await.unwrap();

    assert_eq!(settings.name, "Nytt AB");
    assert_eq!(settings.locked_through(), Some(d(2026, 3, 31)));
    assert_eq!(inv, Invalidation::settings());
    assert_eq!(ctx.get_settings().await.unwrap().name, "Nytt AB");
}

#[tokio::test]
async fn test_create_account_duplicate_number_returns_error() {
    let ctx = fixture().await;
    let input = NewAccount {
        number: acct(1930),
        name: "Dubblett".into(),
        sru_code: None,
        vat_box: None,
    };
    assert!(ctx.create_account(input).await.is_err());
}

#[tokio::test]
async fn test_fiscal_year_containing_date_outside_any_year_returns_error() {
    let ctx = fixture().await;
    assert!(ctx.fiscal_year_containing(d(2030, 1, 1)).await.is_err());
    assert!(ctx.fiscal_year_containing(d(2026, 6, 1)).await.is_ok());
}

#[tokio::test]
async fn test_create_fiscal_year_returns_fiscal_years_invalidation() {
    let ctx = fixture().await;
    let (year, inv) = ctx
        .create_fiscal_year(d(2027, 1, 1), d(2027, 12, 31))
        .await
        .unwrap();

    assert_eq!(inv, Invalidation::fiscal_years());
    assert_eq!(year.start(), d(2027, 1, 1));
    assert_eq!(ctx.list_fiscal_years().await.unwrap().len(), 2);
}

#[tokio::test]
async fn test_with_actor_blank_keeps_previous_actor() {
    let ctx = bare_context().with_actor("  ");
    assert_eq!(ctx.actor(), "test");
}
