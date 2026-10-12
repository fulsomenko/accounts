use crate::error::to_mcp_error;
use crate::helpers::{ok_json, parse_account};
use crate::requests::{CreateAccountRequest, GetAccountBalanceRequest};
use crate::responses::{AccountResponse, BalanceResponse};
use crate::AccountingMcpServer;
use accounting_domain::reports::{presented, Balances};
use accounting_domain::{AccountNumber, Amount};
use accounting_service::{AccountFilter, AccountingOperations, NewAccount};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    tool, tool_router,
};

impl AccountingMcpServer {
    /// Balances as of `balance_date()`; `None` when no fiscal year has started.
    async fn current_balances(&self) -> Result<Option<Balances>, McpError> {
        let Some(date) = self.ctx.balance_date().await.map_err(to_mcp_error)? else {
            return Ok(None);
        };
        let balances = self.ctx.account_balances(date).await;
        balances.map(Some).map_err(to_mcp_error)
    }
}

fn balance_of(balances: &Option<Balances>, number: AccountNumber) -> Amount {
    presented(
        number,
        balances.as_ref().map_or(Amount::ZERO, |b| b.get(number)),
    )
}

#[tool_router(router = account_router, vis = "pub(crate)")]
impl AccountingMcpServer {
    #[tool(description = "List all active accounts in the chart of accounts with balances")]
    pub async fn list_accounts(&self) -> Result<CallToolResult, McpError> {
        let accounts = self
            .ctx
            .list_accounts(AccountFilter::Active)
            .await
            .map_err(to_mcp_error)?;
        let balances = self.current_balances().await?;
        let data: Vec<AccountResponse> = accounts
            .iter()
            .map(|a| AccountResponse {
                account_number: a.number.get(),
                account_name: a.name.clone(),
                account_class: a.class(),
                balance_sek: balance_of(&balances, a.number).to_string(),
            })
            .collect();
        ok_json(&data)
    }

    #[tool(description = "Get the balance for a specific account number")]
    pub async fn get_account_balance(
        &self,
        Parameters(req): Parameters<GetAccountBalanceRequest>,
    ) -> Result<CallToolResult, McpError> {
        let number = parse_account(req.account_number)?;
        let account = self.ctx.get_account(number).await.map_err(to_mcp_error)?;
        let balances = self.current_balances().await?;
        ok_json(&BalanceResponse {
            account_number: account.number.get(),
            current_balance: balance_of(&balances, number).to_string(),
        })
    }

    #[tool(description = "Create a new account in the chart of accounts")]
    pub async fn create_account(
        &self,
        Parameters(req): Parameters<CreateAccountRequest>,
    ) -> Result<CallToolResult, McpError> {
        let input = NewAccount {
            number: parse_account(req.account_number)?,
            name: req.name,
            sru_code: None,
            vat_box: None,
        };
        let (account, _) = self.ctx.create_account(input).await.map_err(to_mcp_error)?;
        ok_json(&serde_json::json!({
            "account_number": account.number.get(),
            "account_name": account.name,
            "account_class": account.class(),
        }))
    }
}
