use crate::error::to_mcp_error;
use crate::helpers::{
    ok_json, parse_account, parse_date, parse_fiscal_year_id, parse_series, parse_voucher_id,
};
use crate::requests::{GetVoucherRequest, ListVouchersRequest, StornoVoucherRequest};
use crate::AccountingMcpServer;
use accounting_api::PostedVoucherDto;
use accounting_service::{AccountingOperations, PostedFilter};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    tool, tool_router,
};

fn posted_filter(req: &ListVouchersRequest) -> Result<PostedFilter, McpError> {
    Ok(PostedFilter {
        year: req
            .fiscal_year_id
            .as_deref()
            .map(|s| parse_fiscal_year_id("fiscal_year_id", s))
            .transpose()?,
        series: req
            .series
            .as_deref()
            .map(|s| parse_series("series", s))
            .transpose()?,
        from: req
            .from
            .as_deref()
            .map(|s| parse_date("from", s))
            .transpose()?,
        to: req.to.as_deref().map(|s| parse_date("to", s)).transpose()?,
        account: req
            .account
            .map(|n| parse_account("account", u32::from(n)))
            .transpose()?,
    })
}

#[tool_router(router = voucher_router, vis = "pub(crate)")]
impl AccountingMcpServer {
    #[tool(
        description = "Storno (reverse) a posted voucher. Creates and posts a new voucher dated `date` with every line's debit and credit swapped, linked to the original. This is the only way to correct a posted voucher."
    )]
    pub async fn storno_voucher(
        &self,
        Parameters(req): Parameters<StornoVoucherRequest>,
    ) -> Result<CallToolResult, McpError> {
        let date = parse_date("date", &req.date)?;
        let id = parse_voucher_id("voucher_id", &req.voucher_id)?;
        let ctx = self.acting_as(req.posted_by.as_deref());
        let (posted, _) = ctx.storno(id, date).await.map_err(to_mcp_error)?;
        ok_json(&PostedVoucherDto::from(&posted))
    }

    #[tool(
        description = "List posted vouchers, optionally filtered by fiscal year, series, date range or account"
    )]
    pub async fn list_vouchers(
        &self,
        Parameters(req): Parameters<ListVouchersRequest>,
    ) -> Result<CallToolResult, McpError> {
        let filter = posted_filter(&req)?;
        let posted = self.ctx.list_posted(filter).await.map_err(to_mcp_error)?;
        let dtos: Vec<PostedVoucherDto> = posted.iter().map(PostedVoucherDto::from).collect();
        ok_json(&dtos)
    }

    #[tool(description = "Get one posted voucher with its lines and storno links")]
    pub async fn get_voucher(
        &self,
        Parameters(req): Parameters<GetVoucherRequest>,
    ) -> Result<CallToolResult, McpError> {
        let id = parse_voucher_id("voucher_id", &req.voucher_id)?;
        let posted = self.ctx.get_posted(id).await.map_err(to_mcp_error)?;
        ok_json(&PostedVoucherDto::from(&posted))
    }
}
