use crate::MemoryBackend;
use accounting_backend::{AccountStore, StorageError};
use accounting_core::AccountingResult;
use accounting_domain::chart::Account;
use accounting_domain::{AccountNumber, AuditEvent};
use async_trait::async_trait;
use std::collections::BTreeSet;

#[async_trait]
impl AccountStore for MemoryBackend {
    async fn list_accounts(&self) -> AccountingResult<Vec<Account>> {
        Ok(self.read()?.accounts.values().cloned().collect())
    }

    async fn get_account(&self, number: AccountNumber) -> AccountingResult<Option<Account>> {
        Ok(self.read()?.accounts.get(&number).cloned())
    }

    async fn create_account(&self, account: Account, event: AuditEvent) -> AccountingResult<()> {
        let mut state = self.write()?;
        state.check_event(&event)?;
        if state.accounts.contains_key(&account.number) {
            return Err(StorageError::Conflict(format!(
                "account {} already exists",
                account.number
            ))
            .into());
        }
        state.accounts.insert(account.number, account);
        state.audit.push(event);
        Ok(())
    }

    async fn set_account_active(
        &self,
        number: AccountNumber,
        active: bool,
        event: AuditEvent,
    ) -> AccountingResult<()> {
        let mut state = self.write()?;
        state.check_event(&event)?;
        let account = state
            .accounts
            .get_mut(&number)
            .ok_or_else(|| StorageError::NotFound {
                entity: "account",
                id: number.to_string(),
            })?;
        account.active = active;
        state.audit.push(event);
        Ok(())
    }

    async fn seed_chart(
        &self,
        accounts: Vec<Account>,
        event: AuditEvent,
    ) -> AccountingResult<usize> {
        let mut state = self.write()?;
        state.check_event(&event)?;
        if !state.accounts.is_empty() {
            return Err(StorageError::Conflict("chart of accounts is not empty".into()).into());
        }
        let distinct: BTreeSet<_> = accounts.iter().map(|a| a.number).collect();
        if distinct.len() != accounts.len() {
            return Err(StorageError::Conflict("duplicate account numbers in seed".into()).into());
        }
        let count = accounts.len();
        state
            .accounts
            .extend(accounts.into_iter().map(|a| (a.number, a)));
        state.audit.push(event);
        Ok(count)
    }
}
