use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{
        CallToolResult, Content, ErrorData as McpError, Implementation, ProtocolVersion,
        ServerCapabilities, ServerInfo,
    },
    schemars, tool, tool_handler, tool_router, ServerHandler, ServiceExt,
    transport::stdio,
};
use serde::Deserialize;
use tokio::sync::Mutex;

use accounting_core::AccountingError;
use accounting_persistence::StorageProvider;
use accounting_service::{open_store, AccountingService};
use accounting_persistence::snapshot::SnapshotStorageProviderInner;

// ─── Request types ────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetAccountBalanceRequest {
    #[schemars(description = "BAS account number (e.g. 1930 for bank account)")]
    pub account_number: u32,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetJournalEntryRequest {
    #[schemars(description = "Journal entry UUID")]
    pub journal_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PostJournalEntryRequest {
    #[schemars(description = "Journal entry UUID to post")]
    pub journal_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DateRangeRequest {
    #[schemars(description = "Period start date (YYYY-MM-DD)")]
    pub start: String,
    #[schemars(description = "Period end date (YYYY-MM-DD)")]
    pub end: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct BalanceSheetRequest {
    #[schemars(description = "As-of date (YYYY-MM-DD)")]
    pub date: String,
}

// ─── Server ───────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct AccountingMcpServer {
    svc: Arc<Mutex<AccountingService<SnapshotStorageProviderInner>>>,
    tool_router: ToolRouter<Self>,
}

impl AccountingMcpServer {
    pub async fn new(data_file: &str) -> Result<Self> {
        let path = PathBuf::from(data_file);
        let storage = open_store(&path).await?;
        Ok(Self {
            svc: Arc::new(Mutex::new(AccountingService::new(storage))),
            tool_router: Self::tool_router(),
        })
    }
}

// ─── Tool implementations ─────────────────────────────────────────────────────

#[tool_router]
impl AccountingMcpServer {
    #[tool(description = "List all active accounts in the chart of accounts with balances")]
    async fn list_accounts(&self) -> Result<CallToolResult, McpError> {
        let svc = self.svc.lock().await;
        let accounts = svc.list_active_accounts().await.map_err(err)?;
        let balances = svc.list_account_balances().await.map_err(err)?;

        let data: Vec<serde_json::Value> = accounts
            .iter()
            .map(|a| {
                let balance = balances
                    .iter()
                    .find(|b| b.account_number == a.account_number)
                    .map(|b| b.current_balance.to_string())
                    .unwrap_or_else(|| "0".into());
                serde_json::json!({
                    "account_number": a.account_number,
                    "account_name": a.account_name,
                    "account_type": a.account_type.to_string(),
                    "balance_sek": balance,
                })
            })
            .collect();

        ok_json(&data)
    }

    #[tool(description = "Get the balance for a specific account number")]
    async fn get_account_balance(
        &self,
        Parameters(req): Parameters<GetAccountBalanceRequest>,
    ) -> Result<CallToolResult, McpError> {
        let svc = self.svc.lock().await;
        let balance = svc.get_account_balance(req.account_number).await.map_err(err)?;
        match balance {
            Some(b) => ok_json(&serde_json::json!({
                "account_number": b.account_number,
                "current_balance": b.current_balance.to_string(),
                "ytd_debit_total": b.ytd_debit_total.to_string(),
                "ytd_credit_total": b.ytd_credit_total.to_string(),
            })),
            None => Err(McpError::invalid_params(
                format!("Account {} not found", req.account_number),
                None,
            )),
        }
    }

    #[tool(description = "List all journal entries (vouchers)")]
    async fn list_journal_entries(&self) -> Result<CallToolResult, McpError> {
        let svc = self.svc.lock().await;
        let entries = svc.list_journal_entries().await.map_err(err)?;
        let data: Vec<serde_json::Value> = entries
            .iter()
            .map(|e| serde_json::json!({
                "journal_id": e.journal_id.to_string(),
                "voucher_number": e.voucher_number,
                "entry_date": e.entry_date.to_string(),
                "description": e.description,
                "status": e.status.to_string(),
                "total_amount": e.total_amount.to_string(),
            }))
            .collect();
        ok_json(&data)
    }

    #[tool(description = "Post a draft journal entry (moves it to posted status)")]
    async fn post_journal_entry(
        &self,
        Parameters(req): Parameters<PostJournalEntryRequest>,
    ) -> Result<CallToolResult, McpError> {
        let id = req.journal_id.parse().map_err(|_| {
            McpError::invalid_params(format!("Invalid UUID: {}", req.journal_id), None)
        })?;
        let svc = self.svc.lock().await;
        let entry = svc.post_journal_entry(id, "mcp").await.map_err(err)?;
        ok_json(&serde_json::json!({
            "journal_id": entry.journal_id.to_string(),
            "voucher_number": entry.voucher_number,
            "status": entry.status.to_string(),
        }))
    }

    #[tool(description = "Generate a trial balance for a date range")]
    async fn trial_balance(
        &self,
        Parameters(req): Parameters<DateRangeRequest>,
    ) -> Result<CallToolResult, McpError> {
        use accounting_service::ReportingService;
        let start = parse_date(&req.start)?;
        let end = parse_date(&req.end)?;
        let svc = self.svc.lock().await;
        let reporting = ReportingService::new(svc.storage());
        let report = reporting.generate_trial_balance(start, end).await.map_err(err)?;
        ok_json(&serde_json::json!({
            "period_start": report.period_start.to_string(),
            "period_end": report.period_end.to_string(),
            "total_debits": report.total_debits.to_string(),
            "total_credits": report.total_credits.to_string(),
            "lines": report.accounts.iter().filter(|l| {
                l.period_debits != rust_decimal::Decimal::ZERO
                    || l.period_credits != rust_decimal::Decimal::ZERO
            }).map(|l| serde_json::json!({
                "account_number": l.account_number,
                "account_name": l.account_name,
                "period_debits": l.period_debits.to_string(),
                "period_credits": l.period_credits.to_string(),
                "closing_balance": l.closing_balance.to_string(),
            })).collect::<Vec<_>>(),
        }))
    }

    #[tool(description = "Generate a VAT period report")]
    async fn vat_report(
        &self,
        Parameters(req): Parameters<DateRangeRequest>,
    ) -> Result<CallToolResult, McpError> {
        use accounting_service::VatReportingService;
        let start = parse_date(&req.start)?;
        let end = parse_date(&req.end)?;
        let svc = self.svc.lock().await;
        let vat_svc = VatReportingService::new(svc.storage());
        let report = vat_svc.generate_period_report(start, end).await.map_err(err)?;
        ok_json(&serde_json::json!({
            "period_start": report.period_start.to_string(),
            "period_end": report.period_end.to_string(),
            "output_vat_25": report.output_vat_25.to_string(),
            "output_vat_12": report.output_vat_12.to_string(),
            "output_vat_6": report.output_vat_6.to_string(),
            "input_vat": report.input_vat.to_string(),
            "net_vat_payable": report.net_vat_payable.to_string(),
            "eu_sales": report.eu_sales.to_string(),
            "export_sales": report.export_sales.to_string(),
        }))
    }
}

#[tool_handler]
impl ServerHandler for AccountingMcpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation::from_build_env(),
            instructions: Some(
                "Swedish double-entry accounting MCP server. \
                 Manage chart of accounts, journal entries, and generate financial reports."
                    .into(),
            ),
        }
    }
}

// ─── Server runner ────────────────────────────────────────────────────────────

pub struct McpServer {
    data_file: String,
}

impl McpServer {
    pub fn new(data_file: impl Into<String>) -> Self {
        Self { data_file: data_file.into() }
    }

    pub async fn run(self) -> Result<()> {
        let handler = AccountingMcpServer::new(&self.data_file).await?;
        let service = handler.serve(stdio()).await?;
        service.waiting().await?;
        Ok(())
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn err(e: AccountingError) -> McpError {
    McpError::internal_error(e.to_string(), None)
}

fn ok_json<T: serde::Serialize>(value: &T) -> Result<CallToolResult, McpError> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|e| McpError::internal_error(format!("Serialization error: {}", e), None))?;
    Ok(CallToolResult::success(vec![Content::text(json)]))
}

fn parse_date(s: &str) -> Result<chrono::NaiveDate, McpError> {
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|e| McpError::invalid_params(format!("Invalid date '{}': {}", s, e), None))
}
