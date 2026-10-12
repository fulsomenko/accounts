use crate::audit;
use crate::convert::{f_date, f_ts, map_sqlx};
use crate::drafts::is_posted;
use crate::lines::{insert_lines, LineTable};
use crate::vouchers::load_posted;
use crate::{accounts, fiscal_years, settings};
use accounting_backend::{
    ensure_closing_year, prepare_import, prepare_post, resolve_year, CloseYearRequest, ImportItem,
    PostingInputs, PostingMeta, PreparedPost, StorageError, StorageResult,
};
use accounting_core::AccountingResult;
use accounting_domain::chart::Account;
use accounting_domain::period::FiscalYear;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::{CompanySettings, FiscalYearId, SeriesCode};
use sqlx::SqliteConnection;

struct Loaded {
    years: Vec<FiscalYear>,
    settings: CompanySettings,
    accounts: Vec<Account>,
    original: Option<PostedVoucher>,
}

async fn load(conn: &mut SqliteConnection, draft: &DraftVoucher) -> StorageResult<Loaded> {
    let years = fiscal_years::load_all(&mut *conn).await?;
    let settings = settings::load(&mut *conn)
        .await?
        .ok_or_else(|| StorageError::NotFound {
            entity: "settings",
            id: "singleton".into(),
        })?;
    let accounts = accounts::load_for(&mut *conn, draft).await?;
    let original = match draft.storno_of() {
        Some(id) => load_posted(&mut *conn, id).await?,
        None => None,
    };
    Ok(Loaded {
        years,
        settings,
        accounts,
        original,
    })
}

async fn last_seq(
    conn: &mut SqliteConnection,
    year: FiscalYearId,
    series: &SeriesCode,
) -> StorageResult<u32> {
    let max: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq), 0) FROM vouchers WHERE fiscal_year_id = ? AND series = ?",
    )
    .bind(year.as_uuid().to_string())
    .bind(series.as_str())
    .fetch_one(&mut *conn)
    .await
    .map_err(map_sqlx)?;
    u32::try_from(max).map_err(|e| StorageError::Corrupt(format!("seq: {e}")))
}

/// Validates, numbers and persists one draft inside the caller's write transaction.
/// `closing` additionally requires the resolved year to be the one being closed.
pub(crate) async fn post_in_tx(
    conn: &mut SqliteConnection,
    draft: DraftVoucher,
    meta: &PostingMeta<'_>,
    closing: Option<&CloseYearRequest>,
) -> AccountingResult<PostedVoucher> {
    if is_posted(conn, &draft.id.as_uuid().to_string()).await? {
        return Err(
            StorageError::Conflict(format!("voucher {} is already posted", draft.id)).into(),
        );
    }
    let loaded = load(conn, &draft).await?;
    let inputs = PostingInputs {
        accounts: &loaded.accounts,
        years: &loaded.years,
        settings: &loaded.settings,
        storno_original: loaded.original.as_ref(),
    };
    let year = resolve_year(&draft, &inputs)?;
    if let Some(request) = closing {
        ensure_closing_year(year, request)?;
    }
    let last = last_seq(conn, year, &draft.series).await?;
    let prepared = prepare_post(draft, year, last, &inputs, meta)?;
    persist_prepared(conn, &prepared).await?;
    Ok(prepared.posted)
}

/// Validates and persists one already-numbered voucher inside the caller's write transaction.
pub(crate) async fn import_in_tx(
    conn: &mut SqliteConnection,
    item: ImportItem,
    meta: &PostingMeta<'_>,
) -> AccountingResult<PostedVoucher> {
    if is_posted(conn, &item.draft.id.as_uuid().to_string()).await? {
        return Err(
            StorageError::Conflict(format!("voucher {} is already posted", item.draft.id)).into(),
        );
    }
    let loaded = load(conn, &item.draft).await?;
    let inputs = PostingInputs {
        accounts: &loaded.accounts,
        years: &loaded.years,
        settings: &loaded.settings,
        storno_original: None,
    };
    let last = last_seq(conn, item.number.year, &item.number.series).await?;
    let prepared = prepare_import(item, last, &inputs, meta)?;
    persist_prepared(conn, &prepared).await?;
    Ok(prepared.posted)
}

async fn insert_voucher(conn: &mut SqliteConnection, v: &PostedVoucher) -> StorageResult<()> {
    let underlag = serde_json::to_string(v.underlag())
        .map_err(|e| StorageError::Corrupt(format!("underlag: {e}")))?;
    sqlx::query(
        "INSERT INTO vouchers (id, fiscal_year_id, series, seq, date, registered_at, description, \
         underlag_json, storno_of, stornoed_by, posted_by) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(v.id().as_uuid().to_string())
    .bind(v.number().year.as_uuid().to_string())
    .bind(v.number().series.as_str())
    .bind(i64::from(v.number().seq))
    .bind(f_date(v.date()))
    .bind(f_ts(v.registered_at()))
    .bind(v.description())
    .bind(underlag)
    .bind(v.storno_of().map(|s| s.as_uuid().to_string()))
    .bind(v.stornoed_by().map(|s| s.as_uuid().to_string()))
    .bind(v.posted_by())
    .execute(&mut *conn)
    .await
    .map_err(map_sqlx)?;
    Ok(())
}

async fn persist_prepared(conn: &mut SqliteConnection, p: &PreparedPost) -> StorageResult<()> {
    let id = p.posted.id().as_uuid().to_string();
    insert_voucher(conn, &p.posted).await?;
    insert_lines(conn, LineTable::Voucher, &id, p.posted.lines()).await?;
    mark_stornoed(conn, p).await?;
    sqlx::query("DELETE FROM drafts WHERE id = ?")
        .bind(&id)
        .execute(&mut *conn)
        .await
        .map_err(map_sqlx)?;
    audit::append_all(conn, &p.events).await
}

async fn mark_stornoed(conn: &mut SqliteConnection, p: &PreparedPost) -> StorageResult<()> {
    let Some(original) = &p.updated_original else {
        return Ok(());
    };
    let result =
        sqlx::query("UPDATE vouchers SET stornoed_by = ? WHERE id = ? AND stornoed_by IS NULL")
            .bind(p.posted.id().as_uuid().to_string())
            .bind(original.id().as_uuid().to_string())
            .execute(&mut *conn)
            .await
            .map_err(map_sqlx)?;
    if result.rows_affected() == 1 {
        return Ok(());
    }
    Err(StorageError::Conflict("voucher already stornoed".into()))
}
