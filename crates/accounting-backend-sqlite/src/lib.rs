mod accounts;
mod audit;
mod convert;
mod drafts;
pub mod factory;
mod fiscal_years;
mod lines;
mod migrate;
mod posting;
mod rows;
mod schema;
mod settings;
mod vouchers;

#[cfg(test)]
mod tests;

pub use factory::SqliteBackendFactory;
pub use schema::SUPPORTED_SCHEMA_VERSION;

use accounting_backend::{AccountingBackend, StorageResult};
use accounting_core::AccountingResult;
use async_trait::async_trait;
use convert::map_sqlx;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::{Sqlite, SqlitePool, Transaction};
use std::path::Path;
use std::time::Duration;
use uuid::Uuid;

const BUSY_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_CONNECTIONS: u32 = 4;

/// Relational SQLite backend; every mutation and its audit events commit in one transaction.
pub struct SqliteBackend {
    pub(crate) pool: SqlitePool,
    instance_id: Uuid,
}

impl SqliteBackend {
    /// Creates the file if missing, migrates, probes.
    pub async fn open(path: impl AsRef<Path>) -> AccountingResult<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(MAX_CONNECTIONS)
            .connect_with(connect_options(path.as_ref()))
            .await
            .map_err(map_sqlx)?;
        migrate::migrate(&pool).await?;
        let backend = Self {
            pool,
            instance_id: Uuid::new_v4(),
        };
        backend.probe().await?;
        Ok(backend)
    }

    pub(crate) async fn begin_write(&self) -> StorageResult<Transaction<'static, Sqlite>> {
        self.pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(map_sqlx)
    }
}

fn connect_options(path: &Path) -> SqliteConnectOptions {
    SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .foreign_keys(true)
        .busy_timeout(BUSY_TIMEOUT)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Full)
}

#[async_trait]
impl AccountingBackend for SqliteBackend {
    async fn probe(&self) -> AccountingResult<()> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map_err(map_sqlx)?;
        Ok(())
    }

    fn instance_id(&self) -> Uuid {
        self.instance_id
    }

    fn backend_name(&self) -> &'static str {
        "sqlite"
    }
}
