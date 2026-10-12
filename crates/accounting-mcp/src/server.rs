use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{
        CallToolResult, Content, ErrorData as McpError, Implementation, ProtocolVersion,
        ServerCapabilities, ServerInfo,
    },
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
    ServerHandler, ServiceExt,
};
use serde::Deserialize;
use tokio::sync::Mutex;

use accounting_core::AccountingError;
use accounting_domain::{CreateJournalEntryInput, CreateJournalEntryLineInput};
use accounting_persistence::snapshot::SnapshotStorageProviderInner;
use accounting_service::{open_store, AccountingService};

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

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateAccountRequest {
    #[schemars(description = "BAS account number (1000–9999)")]
    pub account_number: u32,
    #[schemars(description = "Account name")]
    pub name: String,
    #[schemars(description = "Account type: assets, liabilities, equity, revenue, or expenses")]
    pub account_type: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct JournalLineRequest {
    #[schemars(description = "BAS account number")]
    pub account_number: u32,
    #[schemars(description = "Debit amount as string (omit or null for credit lines)")]
    pub debit_amount: Option<String>,
    #[schemars(description = "Credit amount as string (omit or null for debit lines)")]
    pub credit_amount: Option<String>,
    #[schemars(description = "Line description")]
    pub description: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateJournalEntryRequest {
    #[schemars(description = "Entry date (YYYY-MM-DD)")]
    pub date: String,
    #[schemars(description = "Narration / description of the transaction")]
    pub description: String,
    #[schemars(description = "Who is creating this entry")]
    pub created_by: String,
    #[schemars(description = "Optional reference (invoice number, etc.)")]
    pub reference: Option<String>,
    #[schemars(description = "Journal entry lines (must balance: total debits = total credits)")]
    pub lines: Vec<JournalLineRequest>,
    #[schemars(description = "Post immediately after creating (default: true)")]
    pub post: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct AccountTransactionsRequest {
    #[schemars(description = "BAS account number")]
    pub account_number: u32,
    #[schemars(description = "Filter start date (YYYY-MM-DD), optional")]
    pub start: Option<String>,
    #[schemars(description = "Filter end date (YYYY-MM-DD), optional")]
    pub end: Option<String>,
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
        let balance = svc
            .get_account_balance(req.account_number)
            .await
            .map_err(err)?;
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

    #[tool(description = "Create a new account in the chart of accounts")]
    async fn create_account(
        &self,
        Parameters(req): Parameters<CreateAccountRequest>,
    ) -> Result<CallToolResult, McpError> {
        use accounting_domain::AccountType;
        let account_type = match req.account_type.to_lowercase().as_str() {
            "assets" | "asset" => AccountType::Assets,
            "liabilities" | "liability" => AccountType::Liabilities,
            "equity" => AccountType::Equity,
            "revenue" | "income" => AccountType::Revenue,
            "expenses" | "expense" => AccountType::Expenses,
            other => return Err(McpError::invalid_params(
                format!("Unknown account type '{}'. Use: assets, liabilities, equity, revenue, expenses", other),
                None,
            )),
        };
        let svc = self.svc.lock().await;
        let account = svc
            .create_account(req.account_number, req.name, account_type)
            .await
            .map_err(err)?;
        ok_json(&serde_json::json!({
            "account_number": account.account_number,
            "account_name": account.account_name,
            "account_type": account.account_type.to_string(),
        }))
    }

    #[tool(description = "List all journal entries (vouchers)")]
    async fn list_journal_entries(&self) -> Result<CallToolResult, McpError> {
        let svc = self.svc.lock().await;
        let entries = svc.list_journal_entries().await.map_err(err)?;
        let data: Vec<serde_json::Value> = entries
            .iter()
            .map(|e| {
                serde_json::json!({
                    "journal_id": e.journal_id.to_string(),
                    "voucher_number": e.voucher_number,
                    "entry_date": e.entry_date.to_string(),
                    "description": e.description,
                    "status": e.status.to_string(),
                    "total_amount": e.total_amount.to_string(),
                })
            })
            .collect();
        ok_json(&data)
    }

    #[tool(description = "Get a specific journal entry with all its lines")]
    async fn get_journal_entry(
        &self,
        Parameters(req): Parameters<GetJournalEntryRequest>,
    ) -> Result<CallToolResult, McpError> {
        let id = req.journal_id.parse().map_err(|_| {
            McpError::invalid_params(format!("Invalid UUID: {}", req.journal_id), None)
        })?;
        let svc = self.svc.lock().await;
        let entry = svc.get_journal_entry(id).await.map_err(err)?;
        ok_json(&serde_json::json!({
            "journal_id": entry.journal_id.to_string(),
            "voucher_number": entry.voucher_number,
            "entry_date": entry.entry_date.to_string(),
            "description": entry.description,
            "reference": entry.reference,
            "status": entry.status.to_string(),
            "total_amount": entry.total_amount.to_string(),
            "lines": entry.lines.iter().map(|l| serde_json::json!({
                "account_number": l.account_number,
                "account_name": l.account_name,
                "debit_amount": l.debit_amount.to_string(),
                "credit_amount": l.credit_amount.to_string(),
                "description": l.description,
                "vat_code": l.vat_code,
                "vat_amount": l.vat_amount.map(|v| v.to_string()),
            })).collect::<Vec<_>>(),
        }))
    }

    #[tool(
        description = "Create a new journal entry. Lines must balance (total debits = total credits). Entry is posted immediately unless post=false."
    )]
    async fn create_journal_entry(
        &self,
        Parameters(req): Parameters<CreateJournalEntryRequest>,
    ) -> Result<CallToolResult, McpError> {
        let entry_date = parse_date(&req.date)?;
        let svc = self.svc.lock().await;

        let mut lines = Vec::new();
        for l in &req.lines {
            let debit = l
                .debit_amount
                .as_deref()
                .map(|s| {
                    s.parse::<accounting_core::Decimal>().map_err(|_| {
                        McpError::invalid_params(format!("Invalid debit amount: {}", s), None)
                    })
                })
                .transpose()?;
            let credit = l
                .credit_amount
                .as_deref()
                .map(|s| {
                    s.parse::<accounting_core::Decimal>().map_err(|_| {
                        McpError::invalid_params(format!("Invalid credit amount: {}", s), None)
                    })
                })
                .transpose()?;
            let account = svc.get_account(l.account_number).await.map_err(|_| {
                McpError::invalid_params(format!("Account {} not found", l.account_number), None)
            })?;
            lines.push(CreateJournalEntryLineInput {
                account_number: l.account_number,
                account_name: account.account_name,
                debit_amount: debit,
                credit_amount: credit,
                description: l.description.clone(),
                cost_center: None,
                project_code: None,
                vat_code: None,
                vat_amount: None,
                currency: Some("SEK".into()),
                exchange_rate: None,
            });
        }

        let input = CreateJournalEntryInput {
            entry_date,
            description: req.description.clone(),
            reference: req.reference.clone(),
            created_by: req.created_by.clone(),
            lines,
        };

        let entry = svc.create_journal_entry(input).await.map_err(err)?;
        let should_post = req.post.unwrap_or(true);
        let (journal_id, voucher, status) = if should_post {
            let posted = svc
                .post_journal_entry(entry.journal_id, &req.created_by)
                .await
                .map_err(err)?;
            (
                posted.journal_id,
                posted.voucher_number,
                posted.status.to_string(),
            )
        } else {
            (
                entry.journal_id,
                entry.voucher_number,
                entry.status.to_string(),
            )
        };

        ok_json(&serde_json::json!({
            "journal_id": journal_id.to_string(),
            "voucher_number": voucher,
            "status": status,
        }))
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

    #[tool(description = "Get ledger transactions for an account with optional date filter")]
    async fn get_account_transactions(
        &self,
        Parameters(req): Parameters<AccountTransactionsRequest>,
    ) -> Result<CallToolResult, McpError> {
        let start = req.start.as_deref().map(parse_date).transpose()?;
        let end = req.end.as_deref().map(parse_date).transpose()?;
        let svc = self.svc.lock().await;
        let txs = svc
            .get_account_transactions(req.account_number, start, end)
            .await
            .map_err(err)?;
        let data: Vec<serde_json::Value> = txs
            .iter()
            .map(|t| {
                serde_json::json!({
                    "transaction_date": t.transaction_date.to_string(),
                    "voucher_number": t.voucher_number,
                    "description": t.description,
                    "debit_amount": t.debit_amount.to_string(),
                    "credit_amount": t.credit_amount.to_string(),
                    "running_balance": t.running_balance.to_string(),
                    "is_reversed": t.is_reversed,
                })
            })
            .collect();
        ok_json(&data)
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
        let report = reporting
            .generate_trial_balance(start, end)
            .await
            .map_err(err)?;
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

    #[tool(description = "Generate a balance sheet as of a given date")]
    async fn balance_sheet(
        &self,
        Parameters(req): Parameters<BalanceSheetRequest>,
    ) -> Result<CallToolResult, McpError> {
        use accounting_service::ReportingService;
        let date = parse_date(&req.date)?;
        let svc = self.svc.lock().await;
        let reporting = ReportingService::new(svc.storage());
        let report = reporting.generate_balance_sheet(date).await.map_err(err)?;
        let line = |l: &accounting_domain::TrialBalanceLine| {
            serde_json::json!({
                "account_number": l.account_number,
                "account_name": l.account_name,
                "closing_balance": l.closing_balance.to_string(),
            })
        };
        ok_json(&serde_json::json!({
            "as_of": report.as_of_date.to_string(),
            "total_assets": report.total_assets.to_string(),
            "total_liabilities": report.total_liabilities.to_string(),
            "total_equity": report.total_equity.to_string(),
            "assets": report.assets.iter().map(line).collect::<Vec<_>>(),
            "liabilities": report.liabilities.iter().map(line).collect::<Vec<_>>(),
            "equity": report.equity.iter().map(line).collect::<Vec<_>>(),
        }))
    }

    #[tool(description = "Generate an income statement for a date range")]
    async fn income_statement(
        &self,
        Parameters(req): Parameters<DateRangeRequest>,
    ) -> Result<CallToolResult, McpError> {
        use accounting_service::ReportingService;
        let start = parse_date(&req.start)?;
        let end = parse_date(&req.end)?;
        let svc = self.svc.lock().await;
        let reporting = ReportingService::new(svc.storage());
        let report = reporting
            .generate_income_statement(start, end)
            .await
            .map_err(err)?;
        ok_json(&serde_json::json!({
            "period_start": report.period_start.to_string(),
            "period_end": report.period_end.to_string(),
            "total_revenue": report.total_revenue.to_string(),
            "total_expenses": report.total_expenses.to_string(),
            "net_income": report.net_income.to_string(),
            "revenue": report.revenue_lines.iter().map(|l| serde_json::json!({
                "account_number": l.account_number,
                "account_name": l.account_name,
                "amount": l.closing_balance.to_string(),
            })).collect::<Vec<_>>(),
            "expenses": report.expense_lines.iter().map(|l| serde_json::json!({
                "account_number": l.account_number,
                "account_name": l.account_name,
                "amount": l.closing_balance.to_string(),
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
        let report = vat_svc
            .generate_period_report(start, end)
            .await
            .map_err(err)?;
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
        Self {
            data_file: data_file.into(),
        }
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
