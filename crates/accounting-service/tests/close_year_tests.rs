mod common;

use common::close_year::{cr, dr, post, post_worked_2025, two_years};

use accounting_domain::audit::AuditKind;
use accounting_domain::reports::StatementLine;
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{AccountNumber, Amount};
use accounting_service::{AccountingOperations, AuditFilter, Invalidation};
use common::*;

fn amount_of(lines: &[StatementLine], n: u16) -> Amount {
    lines
        .iter()
        .find(|l| l.account == acct(n))
        .map(|l| l.amount)
        .unwrap_or(kr(0))
}

fn lines_of(v: &PostedVoucher) -> Vec<(AccountNumber, Amount, Amount)> {
    v.lines()
        .iter()
        .map(|l| (l.account, l.debit, l.credit))
        .collect()
}

#[tokio::test]
async fn test_close_year_moves_result_to_2099_and_opening_balances_carry() {
    let (ctx, y25, _) = two_years().await;
    post_worked_2025(&ctx).await;
    ctx.close_year(y25.id(), Some(kr(181_300))).await.unwrap();

    let balances = ctx.account_balances(d(2026, 1, 1)).await.unwrap();
    assert_eq!(-balances.get(acct(2099)), kr(698_700));

    let br = ctx.balansrakning(d(2026, 1, 1)).await.unwrap();
    assert_eq!(amount_of(&br.assets, 1930), kr(3_630_000));
    assert_eq!(amount_of(&br.equity, 2081), kr(2_500_000));
    assert_eq!(amount_of(&br.equity, 2099), kr(698_700));
    assert_eq!(amount_of(&br.liabilities, 2510), kr(181_300));
    assert_eq!(amount_of(&br.liabilities, 2611), kr(250_000));
    assert_eq!(br.arets_resultat, kr(0));
    assert!(br.is_balanced());

    let end = ctx.account_balances(d(2026, 12, 31)).await.unwrap();
    let moved = end
        .iter()
        .filter(|(n, a)| n.get() >= 3000 && !a.is_zero())
        .count();
    assert_eq!(moved, 0);
}

#[tokio::test]
async fn test_close_year_with_tax_posts_8910_and_2510() {
    let (ctx, y25, _) = two_years().await;
    post_worked_2025(&ctx).await;
    let (close, _) = ctx.close_year(y25.id(), Some(kr(181_300))).await.unwrap();

    assert_eq!(close.vouchers.len(), 2);
    assert_eq!(
        lines_of(&close.vouchers[0]),
        vec![
            (acct(8910), kr(181_300), kr(0)),
            (acct(2510), kr(0), kr(181_300))
        ]
    );
    assert_eq!(close.result_before_tax, kr(880_000));
    assert_eq!(close.tax, kr(181_300));
    assert_eq!(close.net_result, kr(698_700));
}

#[tokio::test]
async fn test_close_year_without_tax_posts_only_result_voucher() {
    for tax in [None, Some(kr(0))] {
        let (ctx, y25, _) = two_years().await;
        post_worked_2025(&ctx).await;
        let (close, _) = ctx.close_year(y25.id(), tax).await.unwrap();
        assert_eq!(close.vouchers.len(), 1);
        assert_eq!(
            lines_of(&close.vouchers[0]),
            vec![
                (acct(8999), kr(880_000), kr(0)),
                (acct(2099), kr(0), kr(880_000))
            ]
        );
    }
}

#[tokio::test]
async fn test_close_year_with_loss_reverses_result_voucher() {
    let (ctx, y25, _) = two_years().await;
    post(
        &ctx,
        "A",
        d(2025, 4, 1),
        vec![dr(6570, 50_000), cr(1930, 50_000)],
    )
    .await;
    let (close, _) = ctx.close_year(y25.id(), None).await.unwrap();
    assert_eq!(
        lines_of(&close.vouchers[0]),
        vec![
            (acct(2099), kr(50_000), kr(0)),
            (acct(8999), kr(0), kr(50_000))
        ]
    );
}

#[tokio::test]
async fn test_close_year_marks_year_closed_and_rejects_later_posting() {
    let (ctx, y25, _) = two_years().await;
    post_worked_2025(&ctx).await;
    ctx.close_year(y25.id(), None).await.unwrap();

    let years = ctx.list_fiscal_years().await.unwrap();
    assert!(!years[0].is_open());
    let input = new_draft(d(2025, 6, 1), 1930, 2081, 100);
    let (draft, _) = ctx.create_draft(input).await.unwrap();
    let err = ctx.post_draft(draft.id).await.unwrap_err();
    assert!(matches!(
        err,
        accounting_core::AccountingError::InvalidInput { .. }
    ));
    assert!(err.to_string().contains("closed fiscal year"), "{err}");
}

#[tokio::test]
async fn test_close_year_numbers_closing_vouchers_in_default_series() {
    let (ctx, y25, _) = two_years().await;
    post_worked_2025(&ctx).await;
    let (close, _) = ctx.close_year(y25.id(), Some(kr(181_300))).await.unwrap();
    let numbers: Vec<_> = close
        .vouchers
        .iter()
        .map(|v| (v.number().series.clone(), v.number().seq))
        .collect();
    assert_eq!(numbers, vec![(series("A"), 3), (series("A"), 4)]);
    assert!(close.vouchers.iter().all(|v| v.date() == d(2025, 12, 31)));
}

#[tokio::test]
async fn test_close_year_writes_voucher_posted_and_year_closed_audit_events() {
    let (ctx, y25, _) = two_years().await;
    post_worked_2025(&ctx).await;
    let before = ctx.list_audit_events(AuditFilter::default()).await.unwrap();
    let (close, _) = ctx.close_year(y25.id(), Some(kr(181_300))).await.unwrap();
    let after = ctx.list_audit_events(AuditFilter::default()).await.unwrap();

    let added = &after[before.len()..];
    let posted = added
        .iter()
        .filter(|e| matches!(e.kind, AuditKind::VoucherPosted { .. }))
        .count();
    assert_eq!(posted, close.vouchers.len());
    let closed: Vec<_> = added
        .iter()
        .filter(|e| matches!(e.kind, AuditKind::YearClosed { .. }))
        .collect();
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].kind, AuditKind::YearClosed { id: y25.id() });
    assert!(added.iter().all(|e| e.actor == "tester"));
    assert_eq!(added.len(), close.vouchers.len() + 1);
}

#[tokio::test]
async fn test_close_year_with_draft_in_year_is_rejected_and_nothing_changes() {
    let (ctx, y25, _) = two_years().await;
    post_worked_2025(&ctx).await;
    ctx.create_draft(new_draft(d(2025, 5, 1), 1930, 2081, 100))
        .await
        .unwrap();
    let before = ctx.list_audit_events(AuditFilter::default()).await.unwrap();
    let posted_before = ctx.list_posted(Default::default()).await.unwrap().len();

    assert!(ctx.close_year(y25.id(), None).await.is_err());

    assert!(ctx.list_fiscal_years().await.unwrap()[0].is_open());
    assert_eq!(
        ctx.list_posted(Default::default()).await.unwrap().len(),
        posted_before
    );
    let after = ctx.list_audit_events(AuditFilter::default()).await.unwrap();
    assert_eq!(after.len(), before.len());
}

#[tokio::test]
async fn test_close_year_with_earlier_open_year_rejected() {
    let (ctx, _, y26) = two_years().await;
    let err = ctx.close_year(y26.id(), None).await.unwrap_err();
    assert!(err.to_string().contains("earlier fiscal year"), "{err}");
}

#[tokio::test]
async fn test_close_year_already_closed_rejected() {
    let (ctx, y25, _) = two_years().await;
    post_worked_2025(&ctx).await;
    ctx.close_year(y25.id(), None).await.unwrap();
    let count = ctx.list_posted(Default::default()).await.unwrap().len();
    assert!(ctx.close_year(y25.id(), None).await.is_err());
    assert_eq!(
        ctx.list_posted(Default::default()).await.unwrap().len(),
        count
    );
}

#[tokio::test]
async fn test_close_year_when_locked_through_year_end_rejected() {
    let (ctx, y25, _) = two_years().await;
    post_worked_2025(&ctx).await;
    ctx.lock_through(d(2025, 12, 31)).await.unwrap();
    let count = ctx.list_posted(Default::default()).await.unwrap().len();

    let err = ctx.close_year(y25.id(), None).await.unwrap_err();
    assert!(matches!(
        err,
        accounting_core::AccountingError::InvalidInput { .. }
    ));
    assert!(
        err.to_string().contains("year end is not postable"),
        "{err}"
    );
    assert_eq!(
        ctx.list_posted(Default::default()).await.unwrap().len(),
        count
    );
    assert!(ctx.list_fiscal_years().await.unwrap()[0].is_open());
}

#[tokio::test]
async fn test_close_year_returns_year_closed_invalidation() {
    let (ctx, y25, _) = two_years().await;
    post_worked_2025(&ctx).await;
    let (_, inv) = ctx.close_year(y25.id(), None).await.unwrap();
    assert_eq!(
        inv,
        Invalidation {
            fiscal_years: true,
            posted: true,
            audit: true,
            ..Invalidation::NONE
        }
    );
}
