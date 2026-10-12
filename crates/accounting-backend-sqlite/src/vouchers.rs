use crate::convert::{f_date, map_sqlx};
use crate::lines::{load_lines, LineTable};
use crate::posting;
use crate::rows::{posted_from_rows, VoucherRow};
use crate::SqliteBackend;
use accounting_backend::{ImportItem, PostedFilter, PostingMeta, StorageResult, VoucherStore};
use accounting_core::AccountingResult;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::{AuditEvent, VoucherId};
use async_trait::async_trait;
use sqlx::{QueryBuilder, Sqlite, SqliteConnection};

pub(crate) const SELECT: &str = "SELECT id, fiscal_year_id, series, seq, date, registered_at, \
     description, underlag_json, storno_of, stornoed_by, posted_by FROM vouchers";

async fn assemble(conn: &mut SqliteConnection, head: VoucherRow) -> StorageResult<PostedVoucher> {
    let lines = load_lines(&mut *conn, LineTable::Voucher, &head.0).await?;
    posted_from_rows(head, lines)
}

pub(crate) async fn load_posted(
    conn: &mut SqliteConnection,
    id: VoucherId,
) -> StorageResult<Option<PostedVoucher>> {
    let head: Option<VoucherRow> = sqlx::query_as(&format!("{SELECT} WHERE id = ?"))
        .bind(id.as_uuid().to_string())
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_sqlx)?;
    match head {
        Some(head) => Ok(Some(assemble(conn, head).await?)),
        None => Ok(None),
    }
}

fn push_filter<'a>(qb: &mut QueryBuilder<'a, Sqlite>, filter: &'a PostedFilter) {
    if let Some(year) = filter.year {
        qb.push(" AND fiscal_year_id = ")
            .push_bind(year.as_uuid().to_string());
    }
    if let Some(series) = &filter.series {
        qb.push(" AND series = ").push_bind(series.as_str());
    }
    if let Some(from) = filter.from {
        qb.push(" AND date >= ").push_bind(f_date(from));
    }
    if let Some(to) = filter.to {
        qb.push(" AND date <= ").push_bind(f_date(to));
    }
    if let Some(account) = filter.account {
        qb.push(
            " AND EXISTS (SELECT 1 FROM voucher_lines l \
             WHERE l.voucher_id = vouchers.id AND l.account = ",
        )
        .push_bind(i64::from(account.get()))
        .push(")");
    }
}

#[async_trait]
impl VoucherStore for SqliteBackend {
    async fn save_draft(&self, draft: DraftVoucher, event: AuditEvent) -> AccountingResult<()> {
        self.save(draft, event).await
    }

    async fn get_draft(&self, id: VoucherId) -> AccountingResult<Option<DraftVoucher>> {
        self.get(id).await
    }

    async fn list_drafts(&self) -> AccountingResult<Vec<DraftVoucher>> {
        self.list().await
    }

    async fn delete_draft(&self, id: VoucherId, event: AuditEvent) -> AccountingResult<()> {
        self.delete(id, event).await
    }

    async fn post_voucher(
        &self,
        draft: DraftVoucher,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<PostedVoucher> {
        let mut tx = self.begin_write().await?;
        let posted = posting::post_in_tx(&mut tx, draft, &meta, None).await?;
        tx.commit().await.map_err(map_sqlx)?;
        Ok(posted)
    }

    async fn import_posted(
        &self,
        items: Vec<ImportItem>,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        let mut tx = self.begin_write().await?;
        let mut stored = Vec::with_capacity(items.len());
        for item in items {
            stored.push(posting::import_in_tx(&mut tx, item, &meta).await?);
        }
        tx.commit().await.map_err(map_sqlx)?;
        Ok(stored)
    }

    async fn get_posted(&self, id: VoucherId) -> AccountingResult<Option<PostedVoucher>> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        Ok(load_posted(&mut tx, id).await?)
    }

    async fn list_posted(&self, filter: &PostedFilter) -> AccountingResult<Vec<PostedVoucher>> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        let mut qb = QueryBuilder::<Sqlite>::new(format!("{SELECT} WHERE 1 = 1"));
        push_filter(&mut qb, filter);
        qb.push(" ORDER BY date, series, seq");
        let heads: Vec<VoucherRow> = qb
            .build_query_as()
            .fetch_all(&mut *tx)
            .await
            .map_err(map_sqlx)?;
        let mut found = Vec::with_capacity(heads.len());
        for head in heads {
            found.push(assemble(&mut tx, head).await?);
        }
        Ok(found)
    }
}
