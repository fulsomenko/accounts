use crate::audit;
use crate::convert::{f_date, f_status, map_sqlx};
use crate::posting::post_in_tx;
use crate::rows::{year_from_row, YearRow};
use crate::SqliteBackend;
use accounting_backend::{
    check_close, year_closed_event, CloseYearRequest, FiscalYearStore, PostingMeta, StorageError,
    StorageResult,
};
use accounting_core::AccountingResult;
use accounting_domain::period::{FiscalYear, FiscalYearStatus};
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{AuditEvent, FiscalYearId};
use async_trait::async_trait;
use sqlx::SqliteConnection;

const SELECT: &str = "SELECT id, start_date, end_date, status FROM fiscal_years";

pub(crate) async fn load_all(conn: &mut SqliteConnection) -> StorageResult<Vec<FiscalYear>> {
    let rows: Vec<YearRow> = sqlx::query_as(&format!("{SELECT} ORDER BY start_date"))
        .fetch_all(&mut *conn)
        .await
        .map_err(map_sqlx)?;
    rows.into_iter().map(year_from_row).collect()
}

async fn count(conn: &mut SqliteConnection, sql: &str, binds: &[String]) -> StorageResult<usize> {
    let mut query = sqlx::query_scalar::<_, i64>(sql);
    for bind in binds {
        query = query.bind(bind);
    }
    let n = query.fetch_one(&mut *conn).await.map_err(map_sqlx)?;
    usize::try_from(n).map_err(|e| StorageError::Corrupt(format!("count: {e}")))
}

async fn close_counts(
    conn: &mut SqliteConnection,
    years: &[FiscalYear],
    id: FiscalYearId,
) -> StorageResult<(usize, usize)> {
    let drafts = match years.iter().find(|y| y.id() == id) {
        Some(y) => {
            let range = [f_date(y.start()), f_date(y.end())];
            count(
                conn,
                "SELECT COUNT(*) FROM drafts WHERE date BETWEEN ? AND ?",
                &range,
            )
            .await?
        }
        None => 0,
    };
    let posted = count(
        conn,
        "SELECT COUNT(*) FROM vouchers WHERE fiscal_year_id = ?",
        &[id.as_uuid().to_string()],
    )
    .await?;
    Ok((drafts, posted))
}

async fn overlaps_existing(conn: &mut SqliteConnection, year: &FiscalYear) -> StorageResult<bool> {
    let binds = [
        year.id().as_uuid().to_string(),
        f_date(year.start()),
        f_date(year.end()),
    ];
    let clashes = count(
        conn,
        "SELECT COUNT(*) FROM fiscal_years WHERE id = ?1 OR (start_date <= ?3 AND ?2 <= end_date)",
        &binds,
    )
    .await?;
    Ok(clashes > 0)
}

async fn insert_year(conn: &mut SqliteConnection, year: &FiscalYear) -> StorageResult<()> {
    sqlx::query("INSERT INTO fiscal_years (id, start_date, end_date, status) VALUES (?, ?, ?, ?)")
        .bind(year.id().as_uuid().to_string())
        .bind(f_date(year.start()))
        .bind(f_date(year.end()))
        .bind(f_status(year.status()))
        .execute(&mut *conn)
        .await
        .map_err(map_sqlx)?;
    Ok(())
}

impl SqliteBackend {
    async fn close(
        &self,
        request: &CloseYearRequest,
        meta: &PostingMeta<'_>,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        let mut tx = self.begin_write().await?;
        let years = load_all(&mut tx).await?;
        let (drafts, posted) = close_counts(&mut tx, &years, request.year).await?;
        check_close(request, &years, drafts, posted)?;
        let mut closed = Vec::with_capacity(request.closing.len());
        for draft in request.closing.iter().cloned() {
            closed.push(post_in_tx(&mut tx, draft, meta, Some(request)).await?);
        }
        sqlx::query("UPDATE fiscal_years SET status = ? WHERE id = ?")
            .bind(f_status(FiscalYearStatus::Closed))
            .bind(request.year.as_uuid().to_string())
            .execute(&mut *tx)
            .await
            .map_err(map_sqlx)?;
        audit::append(&mut tx, &year_closed_event(request.year, meta)).await?;
        tx.commit().await.map_err(map_sqlx)?;
        Ok(closed)
    }
}

#[async_trait]
impl FiscalYearStore for SqliteBackend {
    async fn list_fiscal_years(&self) -> AccountingResult<Vec<FiscalYear>> {
        let mut conn = self.pool.acquire().await.map_err(map_sqlx)?;
        Ok(load_all(&mut conn).await?)
    }

    async fn get_fiscal_year(&self, id: FiscalYearId) -> AccountingResult<Option<FiscalYear>> {
        let row: Option<YearRow> = sqlx::query_as(&format!("{SELECT} WHERE id = ?"))
            .bind(id.as_uuid().to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx)?;
        Ok(row.map(year_from_row).transpose()?)
    }

    async fn create_fiscal_year(
        &self,
        year: FiscalYear,
        event: AuditEvent,
    ) -> AccountingResult<()> {
        let mut tx = self.begin_write().await?;
        if overlaps_existing(&mut tx, &year).await? {
            return Err(StorageError::Conflict(format!(
                "fiscal year {} overlaps an existing year",
                year.id()
            ))
            .into());
        }
        insert_year(&mut tx, &year).await?;
        audit::append(&mut tx, &event).await?;
        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }

    async fn close_year(
        &self,
        request: CloseYearRequest,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        self.close(&request, &meta).await
    }
}
