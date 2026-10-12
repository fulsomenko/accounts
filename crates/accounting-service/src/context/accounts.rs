use super::{not_found, AccountingContext};
use crate::inputs::{AccountFilter, NewAccount};
use crate::invalidation::Invalidation;
use accounting_core::AccountingResult;
use accounting_domain::audit::AuditKind;
use accounting_domain::chart::Account;
use accounting_domain::AccountNumber;

impl AccountingContext {
    pub(crate) async fn list_accounts_impl(
        &self,
        filter: AccountFilter,
    ) -> AccountingResult<Vec<Account>> {
        let accounts = self.backend.list_accounts().await?;
        Ok(match filter {
            AccountFilter::All => accounts,
            AccountFilter::Active => accounts.into_iter().filter(|a| a.active).collect(),
        })
    }

    pub(crate) async fn get_account_impl(
        &self,
        number: AccountNumber,
    ) -> AccountingResult<Account> {
        let account = self.backend.get_account(number).await?;
        account.ok_or_else(|| not_found("account", number))
    }

    pub(crate) async fn create_account_impl(
        &self,
        input: NewAccount,
    ) -> AccountingResult<(Account, Invalidation)> {
        let mut account = Account::new(input.number, &input.name)?.with_sru_code(input.sru_code);
        if input.vat_box.is_some() {
            account = account.with_vat_box(input.vat_box);
        }
        let event = self.audit(AuditKind::AccountCreated {
            number: account.number,
        });
        self.backend.create_account(account.clone(), event).await?;
        Ok((account, Invalidation::accounts()))
    }

    pub(crate) async fn deactivate_account_impl(
        &self,
        number: AccountNumber,
    ) -> AccountingResult<(Account, Invalidation)> {
        let event = self.audit(AuditKind::AccountDeactivated { number });
        self.backend
            .set_account_active(number, false, event)
            .await?;
        Ok((
            self.get_account_impl(number).await?,
            Invalidation::accounts(),
        ))
    }
}
