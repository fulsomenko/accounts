use crate::convert::{f_ts, map_sqlx};
use crate::rows::{audit_from_row, AuditRow};
use crate::SqliteBackend;
use accounting_backend::{AuditFilter, AuditLog, StorageError, StorageResult};
use accounting_core::AccountingResult;
use accounting_domain::AuditEvent;
use async_trait::async_trait;
use sqlx::SqliteConnection;

pub(crate) async fn append(conn: &mut SqliteConnection, event: &AuditEvent) -> StorageResult<()> {
    let payload = serde_json::to_string(&event.kind)
        .map_err(|e| StorageError::Corrupt(format!("audit payload: {e}")))?;
    sqlx::query(
        "INSERT INTO audit_events (id, at, actor, kind, payload_json) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(event.id.as_uuid().to_string())
    .bind(f_ts(event.at))
    .bind(&event.actor)
    .bind(event.kind.name())
    .bind(payload)
    .execute(&mut *conn)
    .await
    .map_err(map_sqlx)?;
    Ok(())
}

pub(crate) async fn append_all(
    conn: &mut SqliteConnection,
    events: &[AuditEvent],
) -> StorageResult<()> {
    for event in events {
        append(&mut *conn, event).await?;
    }
    Ok(())
}

#[async_trait]
impl AuditLog for SqliteBackend {
    async fn list_audit(&self, filter: &AuditFilter) -> AccountingResult<Vec<AuditEvent>> {
        let limit = filter
            .limit
            .map_or(Ok(-1), i64::try_from)
            .unwrap_or(i64::MAX);
        let rows: Vec<AuditRow> = sqlx::query_as(
            "SELECT id, at, actor, payload_json FROM audit_events \
             WHERE (?1 IS NULL OR at >= ?1) AND (?2 IS NULL OR at <= ?2) \
             ORDER BY seq DESC LIMIT ?3",
        )
        .bind(filter.from.map(f_ts))
        .bind(filter.to.map(f_ts))
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;
        let mut events = rows
            .into_iter()
            .map(audit_from_row)
            .collect::<StorageResult<Vec<_>>>()?;
        events.reverse();
        Ok(events)
    }
}
