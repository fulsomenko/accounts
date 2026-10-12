use crate::error::{to_mcp_error, McpToolError};
use crate::helpers::{invalid, ok_json, parse_account, parse_date};
use crate::requests::{
    CreateAccountRequest, DeactivateAccountRequest, GetAccountBalanceRequest, ListAccountsRequest,
};
use crate::responses::AccountBalanceResponse;
use crate::AccountingMcpServer;
use accounting_api::AccountDto;
use accounting_domain::chart::Account;
use accounting_domain::reports::{presented, Balances};
use accounting_domain::{Amount, MomsRuta, SruCode};
use accounting_service::{AccountFilter, AccountingOperations, NewAccount};
use chrono::NaiveDate;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    tool, tool_router,
};

impl AccountingMcpServer {
    /// Balances as of `as_of`, else `balance_date()`; `None` when no fiscal year has started.
    async fn balances_for(&self, as_of: Option<NaiveDate>) -> Result<Option<Balances>, McpError> {
        let date = match as_of {
            Some(date) => Some(date),
            None => self.ctx.balance_date().await.map_err(to_mcp_error)?,
        };
        let Some(date) = date else { return Ok(None) };
        let balances = self.ctx.account_balances(date).await;
        balances.map(Some).map_err(to_mcp_error)
    }
}

fn balance_response(account: &Account, balances: &Option<Balances>) -> AccountBalanceResponse {
    let raw = balances
        .as_ref()
        .map_or(Amount::ZERO, |b| b.get(account.number));
    AccountBalanceResponse {
        account: AccountDto::from(account),
        balance: presented(account.number, raw).to_string(),
    }
}

fn parse_new_account(req: CreateAccountRequest) -> Result<NewAccount, McpError> {
    let sru_code = match req.sru_code.as_deref() {
        Some(s) => Some(
            s.parse::<SruCode>()
                .map_err(|e| invalid("sru_code", format!("invalid SRU code '{s}': {e}")))?,
        ),
        None => None,
    };
    Ok(NewAccount {
        number: parse_account("number", u32::from(req.number))?,
        name: req.name,
        sru_code,
        vat_box: req.vat_box.as_deref().map(parse_vat_box).transpose()?,
    })
}

fn parse_vat_box(s: &str) -> Result<MomsRuta, McpError> {
    let code: u8 = s
        .parse()
        .map_err(|_| invalid("vat_box", format!("invalid box '{s}', use two digits")))?;
    MomsRuta::try_from(code).map_err(|e| McpToolError::from(e).into())
}

#[tool_router(router = account_router, vis = "pub(crate)")]
impl AccountingMcpServer {
    #[tool(description = "List accounts in the chart of accounts with their current balances")]
    pub async fn list_accounts(
        &self,
        Parameters(req): Parameters<ListAccountsRequest>,
    ) -> Result<CallToolResult, McpError> {
        let filter = if req.include_inactive.unwrap_or(false) {
            AccountFilter::All
        } else {
            AccountFilter::Active
        };
        let accounts = self.ctx.list_accounts(filter).await.map_err(to_mcp_error)?;
        let balances = self.balances_for(None).await?;
        let rows: Vec<AccountBalanceResponse> = accounts
            .iter()
            .map(|a| balance_response(a, &balances))
            .collect();
        ok_json(&rows)
    }

    #[tool(
        description = "Get one account with its balance, as of a date or the current fiscal year position"
    )]
    pub async fn get_account_balance(
        &self,
        Parameters(req): Parameters<GetAccountBalanceRequest>,
    ) -> Result<CallToolResult, McpError> {
        let number = parse_account("account", u32::from(req.account))?;
        let as_of = req
            .as_of
            .as_deref()
            .map(|s| parse_date("as_of", s))
            .transpose()?;
        let account = self.ctx.get_account(number).await.map_err(to_mcp_error)?;
        let balances = self.balances_for(as_of).await?;
        ok_json(&balance_response(&account, &balances))
    }

    #[tool(
        description = "Create an account in the chart of accounts; the class is derived from the number"
    )]
    pub async fn create_account(
        &self,
        Parameters(req): Parameters<CreateAccountRequest>,
    ) -> Result<CallToolResult, McpError> {
        let input = parse_new_account(req)?;
        let (account, _) = self.ctx.create_account(input).await.map_err(to_mcp_error)?;
        ok_json(&AccountDto::from(&account))
    }

    #[tool(
        description = "Deactivate an account: it disappears from listings and rejects new postings"
    )]
    pub async fn deactivate_account(
        &self,
        Parameters(req): Parameters<DeactivateAccountRequest>,
    ) -> Result<CallToolResult, McpError> {
        let number = parse_account("number", u32::from(req.number))?;
        let result = self.ctx.deactivate_account(number).await;
        ok_json(&AccountDto::from(&result.map_err(to_mcp_error)?.0))
    }
}
