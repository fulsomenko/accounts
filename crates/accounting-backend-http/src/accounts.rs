use crate::conversions::{account_from_dto, account_input, NO_QUERY};
use crate::HttpBackend;
use accounting_api::{
    AccountDto, AuditEventDto, CreateAccountRequest, SeedChartRequest, SeedChartResponse,
    SetAccountActiveRequest,
};
use accounting_backend::AccountStore;
use accounting_core::AccountingResult;
use accounting_domain::chart::Account;
use accounting_domain::{AccountNumber, AuditEvent};
use async_trait::async_trait;
use reqwest::Method;

#[async_trait]
impl AccountStore for HttpBackend {
    async fn list_accounts(&self) -> AccountingResult<Vec<Account>> {
        let dtos: Vec<AccountDto> = self.get_list("/v1/accounts", &NO_QUERY).await?;
        dtos.into_iter().map(account_from_dto).collect()
    }

    async fn get_account(&self, number: AccountNumber) -> AccountingResult<Option<Account>> {
        let dto: Option<AccountDto> = self.get_opt(&format!("/v1/accounts/{number}")).await?;
        dto.map(account_from_dto).transpose()
    }

    async fn create_account(&self, account: Account, event: AuditEvent) -> AccountingResult<()> {
        let body = CreateAccountRequest {
            account: account_input(&account),
            audit: AuditEventDto::from(&event),
        };
        self.send_unit(Method::POST, "/v1/accounts", &body).await
    }

    async fn set_account_active(
        &self,
        number: AccountNumber,
        active: bool,
        event: AuditEvent,
    ) -> AccountingResult<()> {
        let body = SetAccountActiveRequest {
            active,
            audit: AuditEventDto::from(&event),
        };
        let path = format!("/v1/accounts/{number}/active");
        self.send_unit(Method::PUT, &path, &body).await
    }

    async fn seed_chart(
        &self,
        accounts: Vec<Account>,
        event: AuditEvent,
    ) -> AccountingResult<usize> {
        let body = SeedChartRequest {
            accounts: accounts.iter().map(account_input).collect(),
            audit: AuditEventDto::from(&event),
        };
        let resp: SeedChartResponse = self
            .send_json(Method::POST, "/v1/accounts/seed", &body)
            .await?;
        Ok(resp.written)
    }
}
