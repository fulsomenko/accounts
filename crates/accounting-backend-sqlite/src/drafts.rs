use crate::audit;
use crate::convert::{f_date, f_ts, map_sqlx};
use crate::lines::{insert_lines, load_lines, LineTable};
use crate::rows::{draft_from_rows, DraftRow};
use crate::SqliteBackend;
use accounting_backend::{StorageError, StorageResult};
use accounting_core::AccountingResult;
use accounting_domain::voucher::DraftVoucher;
use accounting_domain::{AuditEvent, VoucherId};
use sqlx::SqliteConnection;

const SELECT: &str =
    "SELECT id, series, date, description, underlag_json, created_at, storno_of FROM drafts";

async fn assemble(conn: &mut SqliteConnection, head: DraftRow) -> StorageResult<DraftVoucher> {
    let lines = load_lines(&mut *conn, LineTable::Draft, &head.0).await?;
    draft_from_rows(head, lines)
}

async fn insert_draft(
    conn: &mut SqliteConnection,
    draft: &DraftVoucher,
    id: &str,
) -> StorageResult<()> {
    let underlag = serde_json::to_string(&draft.underlag)
        .map_err(|e| StorageError::Corrupt(format!("underlag: {e}")))?;
    sqlx::query(
        "INSERT INTO drafts (id, series, date, description, underlag_json, created_at, storno_of) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(draft.series.as_str())
    .bind(f_date(draft.date))
    .bind(&draft.description)
    .bind(underlag)
    .bind(f_ts(draft.created_at))
    .bind(draft.storno_of().map(|s| s.as_uuid().to_string()))
    .execute(&mut *conn)
    .await
    .map_err(map_sqlx)?;
    Ok(())
}

impl SqliteBackend {
    pub(crate) async fn save(
        &self,
        draft: DraftVoucher,
        event: AuditEvent,
    ) -> AccountingResult<()> {
        let id = draft.id.as_uuid().to_string();
        let mut tx = self.begin_write().await?;
        if is_posted(&mut tx, &id).await? {
            return Err(StorageError::Conflict(format!("voucher {id} is already posted")).into());
        }
        sqlx::query("DELETE FROM drafts WHERE id = ?")
            .bind(&id)
            .execute(&mut *tx)
            .await
            .map_err(map_sqlx)?;
        insert_draft(&mut tx, &draft, &id).await?;
        insert_lines(&mut tx, LineTable::Draft, &id, &draft.lines).await?;
        audit::append(&mut tx, &event).await?;
        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }

    pub(crate) async fn get(&self, id: VoucherId) -> AccountingResult<Option<DraftVoucher>> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        let head: Option<DraftRow> = sqlx::query_as(&format!("{SELECT} WHERE id = ?"))
            .bind(id.as_uuid().to_string())
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_sqlx)?;
        match head {
            Some(head) => Ok(Some(assemble(&mut tx, head).await?)),
            None => Ok(None),
        }
    }

    pub(crate) async fn list(&self) -> AccountingResult<Vec<DraftVoucher>> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        let heads: Vec<DraftRow> = sqlx::query_as(&format!("{SELECT} ORDER BY date, id"))
            .fetch_all(&mut *tx)
            .await
            .map_err(map_sqlx)?;
        let mut drafts = Vec::with_capacity(heads.len());
        for head in heads {
            drafts.push(assemble(&mut tx, head).await?);
        }
        Ok(drafts)
    }

    pub(crate) async fn delete(&self, id: VoucherId, event: AuditEvent) -> AccountingResult<()> {
        let mut tx = self.begin_write().await?;
        let result = sqlx::query("DELETE FROM drafts WHERE id = ?")
            .bind(id.as_uuid().to_string())
            .execute(&mut *tx)
            .await
            .map_err(map_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(StorageError::NotFound {
                entity: "draft",
                id: id.to_string(),
            }
            .into());
        }
        audit::append(&mut tx, &event).await?;
        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }
}

pub(crate) async fn is_posted(conn: &mut SqliteConnection, id: &str) -> StorageResult<bool> {
    let found: Option<i64> = sqlx::query_scalar("SELECT 1 FROM vouchers WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_sqlx)?;
    Ok(found.is_some())
}
