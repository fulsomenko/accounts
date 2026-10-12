use crate::error::to_mcp_error;
use crate::helpers::{ok_json, parse_account, parse_amount, parse_date, parse_voucher_id};
use crate::requests::{
    AccountTransactionsRequest, CreateJournalEntryRequest, GetJournalEntryRequest,
    JournalLineRequest, PostJournalEntryRequest,
};
use crate::responses::{CreateResult, HuvudbokRowResponse, VoucherDetail, VoucherSummary};
use crate::AccountingMcpServer;
use accounting_domain::reports::{presented, DateRange, Huvudbok};
use accounting_domain::voucher::VoucherLine;
use accounting_domain::Amount;
use accounting_service::{AccountingContext, AccountingOperations, NewDraft, PostedFilter};
use chrono::NaiveDate;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    tool, tool_router,
};

fn amount_or_zero(text: &Option<String>, field: &str) -> Result<Amount, McpError> {
    text.as_deref()
        .map_or(Ok(Amount::ZERO), |s| parse_amount(s, field))
}

fn to_voucher_line(l: &JournalLineRequest) -> Result<VoucherLine, McpError> {
    Ok(VoucherLine {
        account: parse_account(l.account_number)?,
        debit: amount_or_zero(&l.debit_amount, "debit")?,
        credit: amount_or_zero(&l.credit_amount, "credit")?,
        description: Some(l.description.clone()),
        vat_code: None,
    })
}

fn new_draft(req: &CreateJournalEntryRequest) -> Result<NewDraft, McpError> {
    Ok(NewDraft {
        series: None,
        date: parse_date(&req.date)?,
        description: req.description.clone(),
        lines: req
            .lines
            .iter()
            .map(to_voucher_line)
            .collect::<Result<_, _>>()?,
        underlag: req.reference.iter().cloned().collect(),
    })
}

fn huvudbok_rows(book: &Huvudbok) -> Vec<HuvudbokRowResponse> {
    book.rows
        .iter()
        .map(|r| HuvudbokRowResponse {
            transaction_date: r.date.to_string(),
            voucher_number: r.number.to_string(),
            description: r.text.clone(),
            debit_amount: r.debit.to_string(),
            credit_amount: r.credit.to_string(),
            running_balance: presented(book.account, r.balance).to_string(),
        })
        .collect()
}

async fn create_and_post(
    ctx: &AccountingContext,
    input: NewDraft,
    post: bool,
) -> Result<CreateResult, McpError> {
    let (draft, _) = ctx.create_draft(input).await.map_err(to_mcp_error)?;
    if !post {
        return Ok(CreateResult::from(&draft));
    }
    match ctx.post_draft(draft.id).await {
        Ok((posted, _)) => Ok(CreateResult::from(&posted)),
        Err(e) => {
            let _ = ctx.delete_draft(draft.id).await;
            Err(to_mcp_error(e))
        }
    }
}

impl AccountingMcpServer {
    async fn transactions_range(
        &self,
        req: &AccountTransactionsRequest,
    ) -> Result<DateRange, McpError> {
        let end = match req.end.as_deref() {
            Some(s) => parse_date(s)?,
            None => self.default_end().await?,
        };
        let start = match req.start.as_deref() {
            Some(s) => parse_date(s)?,
            None => self.year_start_of(end).await?,
        };
        DateRange::new(start, end).map_err(|e| to_mcp_error(e.into()))
    }

    async fn default_end(&self) -> Result<NaiveDate, McpError> {
        let date = self.ctx.balance_date().await.map_err(to_mcp_error)?;
        date.ok_or_else(|| McpError::invalid_params("no fiscal year has started".to_string(), None))
    }

    async fn year_start_of(&self, date: NaiveDate) -> Result<NaiveDate, McpError> {
        let year = self.ctx.fiscal_year_containing(date).await;
        Ok(year.map_err(to_mcp_error)?.start())
    }
}

#[tool_router(router = voucher_router, vis = "pub(crate)")]
impl AccountingMcpServer {
    #[tool(description = "List all journal entries (vouchers)")]
    pub async fn list_journal_entries(&self) -> Result<CallToolResult, McpError> {
        let drafts = self.ctx.list_drafts().await.map_err(to_mcp_error)?;
        let posted = self
            .ctx
            .list_posted(PostedFilter::default())
            .await
            .map_err(to_mcp_error)?;
        let data: Vec<VoucherSummary> = drafts
            .iter()
            .map(VoucherSummary::from)
            .chain(posted.iter().map(VoucherSummary::from))
            .collect();
        ok_json(&data)
    }

    #[tool(description = "Get a specific journal entry with all its lines")]
    pub async fn get_journal_entry(
        &self,
        Parameters(req): Parameters<GetJournalEntryRequest>,
    ) -> Result<CallToolResult, McpError> {
        let id = parse_voucher_id(&req.journal_id)?;
        let voucher = self.ctx.find_voucher(id).await.map_err(to_mcp_error)?;
        ok_json(&VoucherDetail::from(&voucher))
    }

    #[tool(
        description = "Create a new journal entry. Lines must balance (total debits = total credits). Entry is posted immediately unless post=false."
    )]
    pub async fn create_journal_entry(
        &self,
        Parameters(req): Parameters<CreateJournalEntryRequest>,
    ) -> Result<CallToolResult, McpError> {
        let input = new_draft(&req)?;
        let ctx = self.ctx.as_ref().clone().with_actor(&req.created_by);
        ok_json(&create_and_post(&ctx, input, req.post.unwrap_or(true)).await?)
    }

    #[tool(description = "Post a draft journal entry (moves it to posted status)")]
    pub async fn post_journal_entry(
        &self,
        Parameters(req): Parameters<PostJournalEntryRequest>,
    ) -> Result<CallToolResult, McpError> {
        let id = parse_voucher_id(&req.journal_id)?;
        let (posted, _) = self.ctx.post_draft(id).await.map_err(to_mcp_error)?;
        ok_json(&CreateResult::from(&posted))
    }

    #[tool(description = "Get ledger transactions for an account with optional date filter")]
    pub async fn get_account_transactions(
        &self,
        Parameters(req): Parameters<AccountTransactionsRequest>,
    ) -> Result<CallToolResult, McpError> {
        let account = parse_account(req.account_number)?;
        let range = self.transactions_range(&req).await?;
        let book = self.ctx.huvudbok(account, range).await;
        ok_json(&huvudbok_rows(&book.map_err(to_mcp_error)?))
    }
}
