use crate::error::to_mcp_error;
use crate::helpers::{invalid, ok_json, parse_amount, parse_date, parse_fiscal_year_id};
use crate::requests::{CloseFiscalYearRequest, CreateFiscalYearRequest};
use crate::responses::CloseYearResponse;
use crate::AccountingMcpServer;
use accounting_api::{FiscalYearDto, PostedVoucherDto};
use accounting_service::{AccountingOperations, YearClose};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    tool, tool_router,
};

fn close_response(close: &YearClose) -> CloseYearResponse {
    CloseYearResponse {
        fiscal_year: FiscalYearDto::from(&close.year),
        vouchers: close.vouchers.iter().map(PostedVoucherDto::from).collect(),
        result_before_tax: close.result_before_tax.to_string(),
        tax: close.tax.to_string(),
        net_result: close.net_result.to_string(),
    }
}

#[tool_router(router = fiscal_year_router, vis = "pub(crate)")]
impl AccountingMcpServer {
    #[tool(
        description = "List fiscal years (räkenskapsår) with their ids and open or closed status"
    )]
    pub async fn list_fiscal_years(&self) -> Result<CallToolResult, McpError> {
        let years = self.ctx.list_fiscal_years().await.map_err(to_mcp_error)?;
        let dtos: Vec<FiscalYearDto> = years.iter().map(FiscalYearDto::from).collect();
        ok_json(&dtos)
    }

    #[tool(description = "Create a fiscal year; it must not overlap an existing one")]
    pub async fn create_fiscal_year(
        &self,
        Parameters(req): Parameters<CreateFiscalYearRequest>,
    ) -> Result<CallToolResult, McpError> {
        let start = parse_date("start", &req.start)?;
        let end = parse_date("end", &req.end)?;
        let result = self.ctx.create_fiscal_year(start, end).await;
        ok_json(&FiscalYearDto::from(&result.map_err(to_mcp_error)?.0))
    }

    #[tool(
        description = "Close a fiscal year: posts the closing vouchers and marks the year Closed. Irreversible, so confirm_irreversible must be true"
    )]
    pub async fn close_fiscal_year(
        &self,
        Parameters(req): Parameters<CloseFiscalYearRequest>,
    ) -> Result<CallToolResult, McpError> {
        if !req.confirm_irreversible {
            return Err(invalid(
                "confirm_irreversible",
                "closing a fiscal year cannot be undone; pass true to confirm".to_string(),
            ));
        }
        let year = parse_fiscal_year_id("fiscal_year_id", &req.fiscal_year_id)?;
        let tax = req
            .tax_amount
            .as_deref()
            .map(|s| parse_amount("tax_amount", s))
            .transpose()?;
        let result = self.ctx.close_year(year, tax).await.map_err(to_mcp_error)?;
        ok_json(&close_response(&result.0))
    }
}
