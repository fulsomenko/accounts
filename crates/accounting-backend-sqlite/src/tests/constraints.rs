use super::*;

#[tokio::test]
async fn test_update_and_delete_of_posted_voucher_are_rejected_by_trigger() {
    let (b, _, ids) = seeded().await;
    post_one(&b, &*ids, 100).await;
    let update = conflict_of(&b, "UPDATE vouchers SET description = 'x'").await;
    assert!(matches!(update, StorageError::Conflict(_)), "{update:?}");
    let delete = conflict_of(&b, "DELETE FROM vouchers").await;
    assert!(matches!(delete, StorageError::Conflict(_)), "{delete:?}");
}

#[tokio::test]
async fn test_second_stornoed_by_update_is_rejected_by_trigger() {
    let (b, _, ids) = seeded().await;
    let original = post_one(&b, &*ids, 100).await;
    let storno = fx::storno(&*ids, &original, fx::d(2026, 3, 2));
    fx::post(&b, &*ids, storno).await.unwrap();
    let err = conflict_of(
        &b,
        "UPDATE vouchers SET stornoed_by = id WHERE stornoed_by IS NOT NULL",
    )
    .await;
    assert!(matches!(err, StorageError::Conflict(_)), "{err:?}");
}

#[tokio::test]
async fn test_voucher_lines_and_audit_events_are_immutable() {
    let (b, _, ids) = seeded().await;
    post_one(&b, &*ids, 100).await;
    for sql in [
        "UPDATE voucher_lines SET description = 'x'",
        "DELETE FROM voucher_lines",
        "UPDATE audit_events SET actor = 'x'",
        "DELETE FROM audit_events",
    ] {
        let err = conflict_of(&b, sql).await;
        assert!(matches!(err, StorageError::Conflict(_)), "{sql}: {err:?}");
    }
}

#[tokio::test]
async fn test_duplicate_year_series_seq_insert_is_rejected_by_unique() {
    let (b, _, ids) = seeded().await;
    post_one(&b, &*ids, 100).await;
    let sql = "INSERT INTO vouchers (id, fiscal_year_id, series, seq, date, registered_at, description, posted_by) \
               SELECT 'dup', fiscal_year_id, series, seq, date, registered_at, description, posted_by FROM vouchers";
    let err = conflict_of(&b, sql).await;
    assert!(matches!(err, StorageError::Conflict(_)), "{err:?}");
}

#[tokio::test]
async fn test_two_sided_negative_and_zero_lines_are_rejected_by_check() {
    let (b, _, ids) = seeded().await;
    let v = post_one(&b, &*ids, 100).await;
    let id = v.id();
    for (debit, credit) in [(5, 5), (-5, 0), (0, 0)] {
        let sql = format!(
            "INSERT INTO voucher_lines (voucher_id, position, account, debit_ore, credit_ore) \
             VALUES ('{id}', 9, 1930, {debit}, {credit})"
        );
        let err = conflict_of(&b, &sql).await;
        assert!(
            matches!(err, StorageError::Conflict(_)),
            "{debit}/{credit}: {err:?}"
        );
    }
}

#[tokio::test]
async fn test_deleting_a_draft_cascades_to_its_lines() {
    let (b, _, ids) = seeded().await;
    let draft = fx::draft(&*ids, "A", fx::d(2026, 3, 1), 6110, 1930, 100);
    let id = draft.id;
    b.save_draft(draft, fx::event(&*ids, AuditKind::DraftCreated { id }))
        .await
        .unwrap();
    assert_eq!(count(&b, "SELECT COUNT(*) FROM draft_lines").await, 2);
    b.delete_draft(id, fx::event(&*ids, AuditKind::DraftDeleted { id }))
        .await
        .unwrap();
    assert_eq!(count(&b, "SELECT COUNT(*) FROM draft_lines").await, 0);
}
