use crate::convert::{f_amount, f_enum, map_sqlx};
use crate::rows::{line_from_row, LineRow};
use accounting_backend::StorageResult;
use accounting_domain::voucher::VoucherLine;
use sqlx::SqliteConnection;

#[derive(Clone, Copy)]
pub(crate) enum LineTable {
    Voucher,
    Draft,
}

impl LineTable {
    fn name(self) -> &'static str {
        match self {
            Self::Voucher => "voucher_lines",
            Self::Draft => "draft_lines",
        }
    }

    fn owner_column(self) -> &'static str {
        match self {
            Self::Voucher => "voucher_id",
            Self::Draft => "draft_id",
        }
    }
}

pub(crate) async fn insert_lines(
    conn: &mut SqliteConnection,
    table: LineTable,
    owner: &str,
    lines: &[VoucherLine],
) -> StorageResult<()> {
    let sql = format!(
        "INSERT INTO {} ({}, position, account, debit_ore, credit_ore, description, vat_code) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
        table.name(),
        table.owner_column()
    );
    for (position, line) in lines.iter().enumerate() {
        let vat_code = line.vat_code.map(|c| f_enum(&c, "vat_code")).transpose()?;
        sqlx::query(&sql)
            .bind(owner)
            .bind(position as i64)
            .bind(i64::from(line.account.get()))
            .bind(f_amount(line.debit)?)
            .bind(f_amount(line.credit)?)
            .bind(&line.description)
            .bind(vat_code)
            .execute(&mut *conn)
            .await
            .map_err(map_sqlx)?;
    }
    Ok(())
}

pub(crate) async fn load_lines(
    conn: &mut SqliteConnection,
    table: LineTable,
    owner: &str,
) -> StorageResult<Vec<VoucherLine>> {
    let sql = format!(
        "SELECT account, debit_ore, credit_ore, description, vat_code FROM {} \
         WHERE {} = ? ORDER BY position",
        table.name(),
        table.owner_column()
    );
    let rows: Vec<LineRow> = sqlx::query_as(&sql)
        .bind(owner)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_sqlx)?;
    rows.into_iter().map(line_from_row).collect()
}
