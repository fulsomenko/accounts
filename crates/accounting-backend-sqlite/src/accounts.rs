use crate::audit;
use crate::convert::{f_vat_box, map_sqlx};
use crate::rows::{account_from_row, AccountRow};
use crate::SqliteBackend;
use accounting_backend::{AccountStore, StorageError, StorageResult};
use accounting_core::AccountingResult;
use accounting_domain::chart::Account;
use accounting_domain::voucher::DraftVoucher;
use accounting_domain::{AccountNumber, AuditEvent};
use async_trait::async_trait;
use sqlx::SqliteConnection;
use std::collections::BTreeSet;

const SELECT: &str = "SELECT number, name, sru_code, vat_box, active FROM accounts";

async fn fetch_one(
    conn: &mut SqliteConnection,
    number: AccountNumber,
) -> StorageResult<Option<Account>> {
    let row: Option<AccountRow> = sqlx::query_as(&format!("{SELECT} WHERE number = ?"))
        .bind(i64::from(number.get()))
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_sqlx)?;
    row.map(account_from_row).transpose()
}

/// The stored accounts referenced by the draft's lines, one lookup per distinct number.
pub(crate) async fn load_for(
    conn: &mut SqliteConnection,
    draft: &DraftVoucher,
) -> StorageResult<Vec<Account>> {
    let numbers: BTreeSet<_> = draft.lines.iter().map(|l| l.account).collect();
    let mut accounts = Vec::new();
    for number in numbers {
        accounts.extend(fetch_one(&mut *conn, number).await?);
    }
    Ok(accounts)
}

async fn insert(conn: &mut SqliteConnection, a: &Account) -> StorageResult<()> {
    sqlx::query(
        "INSERT INTO accounts (number, name, sru_code, vat_box, active) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(i64::from(a.number.get()))
    .bind(&a.name)
    .bind(a.sru_code.map(|s| i64::from(s.get())))
    .bind(f_vat_box(a.vat_box))
    .bind(a.active)
    .execute(&mut *conn)
    .await
    .map_err(map_sqlx)?;
    Ok(())
}

#[async_trait]
impl AccountStore for SqliteBackend {
    async fn list_accounts(&self) -> AccountingResult<Vec<Account>> {
        let rows: Vec<AccountRow> = sqlx::query_as(&format!("{SELECT} ORDER BY number"))
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?;
        Ok(rows
            .into_iter()
            .map(account_from_row)
            .collect::<StorageResult<_>>()?)
    }

    async fn get_account(&self, number: AccountNumber) -> AccountingResult<Option<Account>> {
        let mut conn = self.pool.acquire().await.map_err(map_sqlx)?;
        Ok(fetch_one(&mut conn, number).await?)
    }

    async fn create_account(&self, account: Account, event: AuditEvent) -> AccountingResult<()> {
        let mut tx = self.begin_write().await?;
        insert(&mut tx, &account).await?;
        audit::append(&mut tx, &event).await?;
        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }

    async fn set_account_active(
        &self,
        number: AccountNumber,
        active: bool,
        event: AuditEvent,
    ) -> AccountingResult<()> {
        let mut tx = self.begin_write().await?;
        let result = sqlx::query("UPDATE accounts SET active = ? WHERE number = ?")
            .bind(active)
            .bind(i64::from(number.get()))
            .execute(&mut *tx)
            .await
            .map_err(map_sqlx)?;
        if result.rows_affected() == 0 {
            return Err(StorageError::NotFound {
                entity: "account",
                id: number.to_string(),
            }
            .into());
        }
        audit::append(&mut tx, &event).await?;
        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }

    async fn seed_chart(
        &self,
        accounts: Vec<Account>,
        event: AuditEvent,
    ) -> AccountingResult<usize> {
        let mut tx = self.begin_write().await?;
        let existing: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM accounts")
            .fetch_one(&mut *tx)
            .await
            .map_err(map_sqlx)?;
        if existing > 0 {
            return Err(StorageError::Conflict("chart of accounts is not empty".into()).into());
        }
        for account in &accounts {
            insert(&mut tx, account).await?;
        }
        audit::append(&mut tx, &event).await?;
        tx.commit().await.map_err(map_sqlx)?;
        Ok(accounts.len())
    }
}
