use crate::error::to_mcp_error;
use crate::helpers::{
    ok_json, parse_account, parse_amount, parse_date, parse_vat_code, parse_voucher_id,
};
use crate::requests::{
    CreateDraftRequest, DeleteDraftRequest, LineParam, PostDraftRequest, RecordVoucherRequest,
    UpdateDraftRequest,
};
use crate::responses::DeletedResponse;
use crate::AccountingMcpServer;
use accounting_api::{DraftVoucherDto, PostedVoucherDto};
use accounting_domain::voucher::VoucherLine;
use accounting_domain::Amount;
use accounting_service::{AccountingContext, AccountingOperations, NewDraft};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    tool, tool_router,
};

fn amount_or_zero(field: &'static str, text: Option<&str>) -> Result<Amount, McpError> {
    text.map_or(Ok(Amount::ZERO), |s| parse_amount(field, s))
}

fn to_voucher_line(l: &LineParam) -> Result<VoucherLine, McpError> {
    Ok(VoucherLine {
        account: parse_account("account", u32::from(l.account))?,
        debit: amount_or_zero("debit", l.debit.as_deref())?,
        credit: amount_or_zero("credit", l.credit.as_deref())?,
        description: l.description.clone(),
        vat_code: l
            .vat_code
            .as_deref()
            .map(|s| parse_vat_code("vat_code", s))
            .transpose()?,
    })
}

fn new_draft(
    date: &str,
    description: &str,
    lines: &[LineParam],
    underlag: &Option<Vec<String>>,
) -> Result<NewDraft, McpError> {
    Ok(NewDraft {
        series: None,
        date: parse_date("date", date)?,
        description: description.to_string(),
        lines: lines
            .iter()
            .map(to_voucher_line)
            .collect::<Result<_, _>>()?,
        underlag: underlag.clone().unwrap_or_default(),
    })
}

async fn create_and_post(
    ctx: &AccountingContext,
    input: NewDraft,
) -> Result<PostedVoucherDto, McpError> {
    let (draft, _) = ctx.create_draft(input).await.map_err(to_mcp_error)?;
    match ctx.post_draft(draft.id).await {
        Ok((posted, _)) => Ok(PostedVoucherDto::from(&posted)),
        Err(e) => {
            let _ = ctx.delete_draft(draft.id).await;
            Err(to_mcp_error(e))
        }
    }
}

#[tool_router(router = draft_router, vis = "pub(crate)")]
impl AccountingMcpServer {
    #[tool(
        description = "Create a draft voucher. Drafts are editable and unnumbered until post_draft. Lines must balance"
    )]
    pub async fn create_draft(
        &self,
        Parameters(req): Parameters<CreateDraftRequest>,
    ) -> Result<CallToolResult, McpError> {
        let input = new_draft(&req.date, &req.description, &req.lines, &req.underlag)?;
        let (draft, _) = self.ctx.create_draft(input).await.map_err(to_mcp_error)?;
        ok_json(&DraftVoucherDto::from(&draft))
    }

    #[tool(description = "Replace the date, text, lines and underlag of a draft voucher")]
    pub async fn update_draft(
        &self,
        Parameters(req): Parameters<UpdateDraftRequest>,
    ) -> Result<CallToolResult, McpError> {
        let id = parse_voucher_id("draft_id", &req.draft_id)?;
        let input = new_draft(&req.date, &req.description, &req.lines, &req.underlag)?;
        let (draft, _) = self
            .ctx
            .update_draft(id, input)
            .await
            .map_err(to_mcp_error)?;
        ok_json(&DraftVoucherDto::from(&draft))
    }

    #[tool(
        description = "Delete a draft voucher. Posted vouchers cannot be deleted, use storno_voucher"
    )]
    pub async fn delete_draft(
        &self,
        Parameters(req): Parameters<DeleteDraftRequest>,
    ) -> Result<CallToolResult, McpError> {
        let id = parse_voucher_id("draft_id", &req.draft_id)?;
        self.ctx.delete_draft(id).await.map_err(to_mcp_error)?;
        ok_json(&DeletedResponse {
            deleted: id.to_string(),
        })
    }

    #[tool(description = "List all draft vouchers")]
    pub async fn list_drafts(&self) -> Result<CallToolResult, McpError> {
        let drafts = self.ctx.list_drafts().await.map_err(to_mcp_error)?;
        let dtos: Vec<DraftVoucherDto> = drafts.iter().map(DraftVoucherDto::from).collect();
        ok_json(&dtos)
    }

    #[tool(
        description = "Post a draft voucher: validates it, assigns the voucher number and makes it immutable"
    )]
    pub async fn post_draft(
        &self,
        Parameters(req): Parameters<PostDraftRequest>,
    ) -> Result<CallToolResult, McpError> {
        let id = parse_voucher_id("draft_id", &req.draft_id)?;
        let ctx = self.acting_as(req.posted_by.as_deref());
        let (posted, _) = ctx.post_draft(id).await.map_err(to_mcp_error)?;
        ok_json(&PostedVoucherDto::from(&posted))
    }

    #[tool(
        description = "Create and post a voucher in one step, e.g. to book a receipt. If posting fails nothing is left behind"
    )]
    pub async fn record_voucher(
        &self,
        Parameters(req): Parameters<RecordVoucherRequest>,
    ) -> Result<CallToolResult, McpError> {
        let input = new_draft(&req.date, &req.description, &req.lines, &req.underlag)?;
        let ctx = self.acting_as(req.posted_by.as_deref());
        ok_json(&create_and_post(&ctx, input).await?)
    }
}
