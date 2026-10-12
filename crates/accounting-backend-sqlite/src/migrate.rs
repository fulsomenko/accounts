use crate::convert::{f_ts, map_sqlx};
use crate::schema::{Migration, MIGRATIONS, SUPPORTED_SCHEMA_VERSION};
use accounting_backend::{StorageError, StorageResult};
use chrono::Utc;
use sqlx::{SqliteConnection, SqlitePool};

const BOOTSTRAP: &str = "CREATE TABLE IF NOT EXISTS schema_migrations (
    version    INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
)";

/// Creates schema_migrations, refuses a newer file, then applies each pending
/// migration in its own BEGIN IMMEDIATE transaction, re-reading the version
/// inside the transaction so two processes opening a fresh file apply it once.
pub(crate) async fn migrate(pool: &SqlitePool) -> StorageResult<u32> {
    let mut conn = pool.acquire().await.map_err(map_sqlx)?;
    sqlx::query(BOOTSTRAP)
        .execute(&mut *conn)
        .await
        .map_err(map_sqlx)?;
    let current = current_version(&mut conn).await?;
    drop(conn);
    if current > SUPPORTED_SCHEMA_VERSION {
        return Err(StorageError::Unavailable(format!(
            "database schema version {current} is newer than this binary supports ({SUPPORTED_SCHEMA_VERSION})"
        )));
    }
    for m in MIGRATIONS.iter().filter(|m| m.version > current) {
        apply(pool, m).await?;
    }
    Ok(SUPPORTED_SCHEMA_VERSION)
}

async fn current_version(conn: &mut SqliteConnection) -> StorageResult<u32> {
    let (max,): (i64,) = sqlx::query_as("SELECT COALESCE(MAX(version), 0) FROM schema_migrations")
        .fetch_one(&mut *conn)
        .await
        .map_err(map_sqlx)?;
    u32::try_from(max).map_err(|e| StorageError::Corrupt(format!("schema version: {e}")))
}

async fn apply(pool: &SqlitePool, m: &Migration) -> StorageResult<()> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await.map_err(map_sqlx)?;
    if current_version(&mut tx).await? < m.version {
        sqlx::query(m.sql)
            .execute(&mut *tx)
            .await
            .map_err(map_sqlx)?;
        sqlx::query("INSERT INTO schema_migrations (version, applied_at) VALUES (?, ?)")
            .bind(i64::from(m.version))
            .bind(f_ts(Utc::now()))
            .execute(&mut *tx)
            .await
            .map_err(map_sqlx)?;
    }
    tx.commit().await.map_err(map_sqlx)
}
