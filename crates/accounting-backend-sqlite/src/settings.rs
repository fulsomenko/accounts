use crate::audit;
use crate::convert::{f_date, f_enum, map_sqlx};
use crate::rows::{settings_from_row, SettingsRow};
use crate::SqliteBackend;
use accounting_backend::{SettingsStore, StorageResult};
use accounting_core::AccountingResult;
use accounting_domain::{AuditEvent, CompanySettings};
use async_trait::async_trait;
use sqlx::SqliteConnection;

pub(crate) async fn load(conn: &mut SqliteConnection) -> StorageResult<Option<CompanySettings>> {
    let row: Option<SettingsRow> = sqlx::query_as(
        "SELECT name, org_number, vat_period, locked_through, default_series \
         FROM settings WHERE id = 1",
    )
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_sqlx)?;
    row.map(settings_from_row).transpose()
}

#[async_trait]
impl SettingsStore for SqliteBackend {
    async fn get_settings(&self) -> AccountingResult<Option<CompanySettings>> {
        let mut conn = self.pool.acquire().await.map_err(map_sqlx)?;
        Ok(load(&mut conn).await?)
    }

    async fn put_settings(
        &self,
        settings: CompanySettings,
        event: AuditEvent,
    ) -> AccountingResult<()> {
        let vat_period = settings
            .vat_period
            .map(|v| f_enum(&v, "vat_period"))
            .transpose()?;
        let mut tx = self.begin_write().await?;
        sqlx::query(
            "INSERT INTO settings (id, name, org_number, vat_period, locked_through, default_series) \
             VALUES (1, ?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT(id) DO UPDATE SET name = ?1, org_number = ?2, vat_period = ?3, \
             locked_through = ?4, default_series = ?5",
        )
        .bind(&settings.name)
        .bind(settings.org_number.digits())
        .bind(vat_period)
        .bind(settings.locked_through().map(f_date))
        .bind(settings.default_series.as_str())
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;
        audit::append(&mut tx, &event).await?;
        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }
}
