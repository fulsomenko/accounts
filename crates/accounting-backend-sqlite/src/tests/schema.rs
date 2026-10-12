use super::*;

#[tokio::test]
async fn test_open_fresh_file_applies_migration_one_and_records_it() {
    let b = SqliteBackend::open(tmp_path()).await.unwrap();
    let versions: Vec<i64> = sqlx::query_scalar("SELECT version FROM schema_migrations")
        .fetch_all(&b.pool)
        .await
        .unwrap();
    assert_eq!(versions, vec![1]);
    for table in [
        "settings",
        "accounts",
        "fiscal_years",
        "vouchers",
        "voucher_lines",
        "drafts",
        "draft_lines",
        "audit_events",
    ] {
        let sql =
            format!("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='{table}'");
        assert_eq!(count(&b, &sql).await, 1, "{table}");
    }
}

#[tokio::test]
async fn test_open_twice_does_not_reapply_migrations() {
    let path = tmp_path();
    drop(SqliteBackend::open(&path).await.unwrap());
    let b = SqliteBackend::open(&path).await.unwrap();
    assert_eq!(count(&b, "SELECT COUNT(*) FROM schema_migrations").await, 1);
}

#[tokio::test]
async fn test_open_future_schema_version_is_refused_and_file_untouched() {
    let path = tmp_path();
    let b = SqliteBackend::open(&path).await.unwrap();
    sqlx::query("INSERT INTO schema_migrations (version, applied_at) VALUES (99, 'x')")
        .execute(&b.pool)
        .await
        .unwrap();
    sqlx::query("DROP TABLE draft_lines")
        .execute(&b.pool)
        .await
        .unwrap();
    drop(b);
    let err = SqliteBackend::open(&path).await.err().unwrap();
    assert!(
        matches!(&err, AccountingError::StorageUnavailable { reason } if reason.contains("newer")),
        "{err}"
    );
    let pool = raw(&path).await;
    let max: i64 = sqlx::query_scalar("SELECT MAX(version) FROM schema_migrations")
        .fetch_one(&pool)
        .await
        .unwrap();
    let recreated: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM sqlite_master WHERE name='draft_lines'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((max, recreated), (99, 0));
}

#[tokio::test]
async fn test_connection_pragmas_are_set() {
    let b = SqliteBackend::open(tmp_path()).await.unwrap();
    let mut conn = b.pool.acquire().await.unwrap();
    let fk: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    let mode: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    let sync: i64 = sqlx::query_scalar("PRAGMA synchronous")
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    assert_eq!((fk, mode.as_str(), sync), (1, "wal", 2));
}

#[tokio::test]
async fn test_reopen_preserves_vouchers_and_numbering() {
    let (b, path, ids) = seeded().await;
    let first = post_one(&b, &*ids, 100).await;
    post_one(&b, &*ids, 200).await;
    drop(b);
    let b = SqliteBackend::open(&path).await.unwrap();
    assert_eq!(post_one(&b, &*ids, 300).await.number().seq, 3);
    assert_eq!(b.get_posted(first.id()).await.unwrap(), Some(first));
}

#[tokio::test]
async fn test_amount_is_stored_as_integer_ore() {
    let (b, _, ids) = seeded().await;
    post_one(&b, &*ids, 123_456).await;
    let row = sqlx::query(
        "SELECT debit_ore, typeof(debit_ore) AS t FROM voucher_lines WHERE debit_ore > 0",
    )
    .fetch_one(&b.pool)
    .await
    .unwrap();
    assert_eq!(
        (row.get::<i64, _>("debit_ore"), row.get::<String, _>("t")),
        (123_456, "integer".to_string())
    );
}

#[tokio::test]
async fn test_dates_are_stored_as_iso_text() {
    let (b, _, ids) = seeded().await;
    post_one(&b, &*ids, 100).await;
    let date: String = sqlx::query_scalar("SELECT date FROM vouchers")
        .fetch_one(&b.pool)
        .await
        .unwrap();
    assert_eq!(date, "2026-03-01");
}

#[tokio::test]
async fn test_closed_fiscal_year_cannot_be_reopened() {
    let (b, _, _) = seeded().await;
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE start_date = '2025-01-01'")
        .execute(&b.pool)
        .await
        .unwrap();
    let err = conflict_of(
        &b,
        "UPDATE fiscal_years SET status = 'Open' WHERE status = 'Closed'",
    )
    .await;
    assert!(matches!(err, StorageError::Conflict(_)), "{err:?}");
}

#[tokio::test]
async fn test_account_vat_box_is_stored_as_box_code_integer() {
    let b = SqliteBackend::open(tmp_path()).await.unwrap();
    let ids = fx::ids();
    let account = fx::account(2610, "Utgaende moms").with_vat_box(Some(MomsRuta::R10));
    let kind = AuditKind::AccountCreated {
        number: account.number,
    };
    b.create_account(account, fx::event(&*ids, kind))
        .await
        .unwrap();
    let row = sqlx::query("SELECT vat_box, typeof(vat_box) AS t FROM accounts")
        .fetch_one(&b.pool)
        .await
        .unwrap();
    assert_eq!(
        (row.get::<i64, _>("vat_box"), row.get::<String, _>("t")),
        (10, "integer".to_string())
    );
    assert_eq!(
        b.get_account(fx::acct(2610))
            .await
            .unwrap()
            .unwrap()
            .vat_box,
        Some(MomsRuta::R10)
    );
    let err = conflict_of(&b, "UPDATE accounts SET vat_box = 99").await;
    assert!(matches!(err, StorageError::Conflict(_)), "{err:?}");
}

#[test]
fn test_factory_matches_sqlite_extensions_case_insensitively() {
    let f = SqliteBackendFactory;
    for yes in ["a.sqlite", "a.SQLITE", "a.sqlite3", "a.db"] {
        assert!(f.matches_locator(yes), "{yes}");
    }
    for no in ["a.json", "https://h/a.db", "memory:a.db"] {
        assert!(!f.matches_locator(no), "{no}");
    }
}

#[tokio::test]
async fn test_factory_create_opens_and_migrates_the_file() {
    let path = tmp_path();
    let backend = SqliteBackendFactory
        .create(path.to_str().unwrap())
        .await
        .unwrap();
    assert_eq!(backend.backend_name(), "sqlite");
    let pool = raw(&path).await;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM schema_migrations")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}
