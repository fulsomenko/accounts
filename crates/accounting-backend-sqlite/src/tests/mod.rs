use crate::convert::{classify_code, map_sqlx};
use crate::{SqliteBackend, SqliteBackendFactory};
use accounting_backend::{
    AccountStore, BackendFactory, FiscalYearStore, SettingsStore, StorageError, VoucherStore,
};
use accounting_backend_memory::contract::fixture as fx;
use accounting_core::AccountingError;
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{AuditKind, CompanySettings, IdGen, MomsRuta, OrgNumber, SequentialIdGen};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{Row, SqlitePool};
use std::path::PathBuf;
use std::sync::Arc;

pub(super) fn tmp_path() -> PathBuf {
    tempfile::tempdir().unwrap().keep().join("t.sqlite")
}

pub(super) async fn raw(path: &PathBuf) -> SqlitePool {
    SqlitePool::connect_with(SqliteConnectOptions::new().filename(path))
        .await
        .unwrap()
}

pub(super) async fn seeded() -> (SqliteBackend, PathBuf, Arc<SequentialIdGen>) {
    let path = tmp_path();
    let backend = SqliteBackend::open(&path).await.unwrap();
    let ids = fx::ids();
    fx::seed(&backend, &*ids).await;
    (backend, path, ids)
}

pub(super) async fn post_one(b: &SqliteBackend, ids: &dyn IdGen, ore: i64) -> PostedVoucher {
    let draft = fx::draft(ids, "A", fx::d(2026, 3, 1), 6110, 1930, ore);
    fx::post(b, ids, draft).await.unwrap()
}

pub(super) async fn conflict_of(b: &SqliteBackend, sql: &str) -> StorageError {
    map_sqlx(sqlx::query(sql).execute(&b.pool).await.unwrap_err())
}

pub(super) async fn count(b: &SqliteBackend, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(&b.pool).await.unwrap()
}

mod constraints;
mod mapping;
mod schema;
