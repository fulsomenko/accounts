mod common;

use accounting_domain::voucher::VoucherLine;
use accounting_service::{
    AccountFilter, AccountingOperations, AnyVoucher, Invalidation, PostedFilter,
};
use common::*;

#[tokio::test]
async fn test_create_draft_uses_default_series_and_returns_drafts_invalidation() {
    let ctx = fixture().await;
    let (draft, inv) = ctx
        .create_draft(new_draft(d(2026, 3, 10), 1930, 3001, 100_000))
        .await
        .unwrap();

    assert_eq!(draft.series, series("A"));
    assert_eq!(inv, Invalidation::drafts());
    assert_eq!(ctx.list_drafts().await.unwrap().len(), 1);
}

#[tokio::test]
async fn test_draft_does_not_move_balance_until_posted() {
    let ctx = fixture().await;
    let today = d(2026, 3, 15);
    let (draft, _) = ctx
        .create_draft(new_draft(d(2026, 3, 10), 1930, 2081, 100_000))
        .await
        .unwrap();

    let before = ctx.account_balances(today).await.unwrap();
    assert_eq!(before.get(acct(1930)), kr(0));

    ctx.post_draft(draft.id).await.unwrap();
    let after = ctx.account_balances(today).await.unwrap();
    assert_eq!(after.get(acct(1930)), kr(100_000));
    assert_eq!(after.get(acct(2081)), kr(-100_000));
}

#[tokio::test]
async fn test_post_draft_assigns_seq_1_in_default_series_and_removes_draft() {
    let ctx = fixture().await;
    let (draft, _) = ctx
        .create_draft(new_draft(d(2026, 3, 10), 1930, 3001, 100_000))
        .await
        .unwrap();
    let (posted, inv) = ctx.post_draft(draft.id).await.unwrap();

    assert_eq!(posted.number().seq, 1);
    assert_eq!(posted.number().series, series("A"));
    assert!(ctx.list_drafts().await.unwrap().is_empty());
    assert_eq!(inv, Invalidation::draft_posted());
    assert_eq!(posted.posted_by(), "test");
}

#[tokio::test]
async fn test_post_unbalanced_draft_fails_and_next_post_still_gets_seq_1() {
    let ctx = fixture().await;
    let mut bad = new_draft(d(2026, 3, 10), 1930, 3001, 100_000);
    bad.lines[1] = VoucherLine::credit(acct(3001), kr(90_000));
    let (bad, _) = ctx.create_draft(bad).await.unwrap();
    assert!(ctx.post_draft(bad.id).await.is_err());

    let (good, _) = ctx
        .create_draft(new_draft(d(2026, 3, 10), 1930, 3001, 100_000))
        .await
        .unwrap();
    let (posted, _) = ctx.post_draft(good.id).await.unwrap();
    assert_eq!(posted.number().seq, 1);
}

#[tokio::test]
async fn test_post_draft_dated_on_locked_date_fails() {
    let ctx = fixture().await;
    ctx.lock_through(d(2026, 2, 28)).await.unwrap();
    let (draft, _) = ctx
        .create_draft(new_draft(d(2026, 2, 28), 1930, 3001, 100_000))
        .await
        .unwrap();

    assert!(ctx.post_draft(draft.id).await.is_err());
}

#[tokio::test]
async fn test_storno_posts_reversal_and_sets_back_pointer() {
    let ctx = fixture().await;
    let (draft, _) = ctx
        .create_draft(new_draft(d(2026, 3, 10), 1930, 3001, 100_000))
        .await
        .unwrap();
    let (original, _) = ctx.post_draft(draft.id).await.unwrap();
    let (storno, inv) = ctx.storno(original.id(), d(2026, 3, 11)).await.unwrap();

    assert_eq!(storno.number().seq, 2);
    let mirrored: Vec<_> = original.lines().iter().map(VoucherLine::mirrored).collect();
    assert_eq!(storno.lines(), mirrored.as_slice());
    assert_eq!(storno.storno_of(), Some(original.id()));
    let reloaded = ctx.get_posted(original.id()).await.unwrap();
    assert_eq!(reloaded.stornoed_by(), Some(storno.id()));
    let balances = ctx.account_balances(d(2026, 3, 15)).await.unwrap();
    assert_eq!(balances.get(acct(1930)), kr(0));
    assert_eq!(inv, Invalidation::posted());
}

#[tokio::test]
async fn test_storno_twice_returns_error() {
    let ctx = fixture().await;
    let (draft, _) = ctx
        .create_draft(new_draft(d(2026, 3, 10), 1930, 3001, 100_000))
        .await
        .unwrap();
    let (original, _) = ctx.post_draft(draft.id).await.unwrap();
    ctx.storno(original.id(), d(2026, 3, 11)).await.unwrap();

    assert!(ctx.storno(original.id(), d(2026, 3, 12)).await.is_err());
}

#[tokio::test]
async fn test_deactivated_account_rejects_posting() {
    let ctx = fixture().await;
    let (_, inv) = ctx.deactivate_account(acct(6110)).await.unwrap();
    assert_eq!(inv, Invalidation::accounts());
    let (draft, _) = ctx
        .create_draft(new_draft(d(2026, 3, 10), 6110, 1930, 50_000))
        .await
        .unwrap();

    assert!(ctx.post_draft(draft.id).await.is_err());
    let active = ctx.list_accounts(AccountFilter::Active).await.unwrap();
    assert!(active.iter().all(|a| a.number != acct(6110)));
}

#[tokio::test]
async fn test_update_and_delete_draft_return_drafts_invalidation() {
    let ctx = fixture().await;
    let (draft, _) = ctx
        .create_draft(new_draft(d(2026, 3, 10), 1930, 3001, 100_000))
        .await
        .unwrap();
    let (updated, inv) = ctx
        .update_draft(draft.id, new_draft(d(2026, 3, 12), 1930, 3001, 200_000))
        .await
        .unwrap();

    assert_eq!(inv, Invalidation::drafts());
    assert_eq!(updated.id, draft.id);
    assert_eq!(updated.created_at, draft.created_at);
    assert_eq!(updated.date, d(2026, 3, 12));
    assert_eq!(
        ctx.delete_draft(draft.id).await.unwrap(),
        Invalidation::drafts()
    );
    assert!(ctx.get_draft(draft.id).await.is_err());
}

#[tokio::test]
async fn test_find_voucher_returns_draft_then_posted() {
    let ctx = fixture().await;
    let (draft, _) = ctx
        .create_draft(new_draft(d(2026, 3, 10), 1930, 3001, 100_000))
        .await
        .unwrap();
    assert!(matches!(
        ctx.find_voucher(draft.id).await.unwrap(),
        AnyVoucher::Draft(_)
    ));

    let (posted, _) = ctx.post_draft(draft.id).await.unwrap();
    assert!(matches!(
        ctx.find_voucher(posted.id()).await.unwrap(),
        AnyVoucher::Posted(_)
    ));
}

#[tokio::test]
async fn test_list_posted_filters_by_account() {
    let ctx = fixture().await;
    for (debit, credit) in [(6110, 1930), (1930, 3001)] {
        let (draft, _) = ctx
            .create_draft(new_draft(d(2026, 3, 10), debit, credit, 10_000))
            .await
            .unwrap();
        ctx.post_draft(draft.id).await.unwrap();
    }
    let filter = PostedFilter {
        account: Some(acct(6110)),
        ..PostedFilter::default()
    };
    let found = ctx.list_posted(filter).await.unwrap();

    assert_eq!(found.len(), 1);
    assert!(found[0].lines().iter().any(|l| l.account == acct(6110)));
}
