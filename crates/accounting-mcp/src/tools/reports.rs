use crate::error::to_mcp_error;
use crate::helpers::{ok_json, parse_date};
use crate::requests::{BalanceSheetRequest, DateRangeRequest, MomsReportRequest};
use crate::responses::{
    BalansrakningResponse, MomsResponse, ResultatrakningResponse, SaldobalansResponse,
};
use crate::AccountingMcpServer;
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::DateRange;
use accounting_service::{moms_report, AccountingOperations};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    tool, tool_router,
};

impl AccountingMcpServer {
    /// The räkenskapsår starting the request, rejecting an end in another year.
    async fn single_year(&self, req: &DateRangeRequest) -> Result<FiscalYear, McpError> {
        let (start, end) = (parse_date(&req.start)?, parse_date(&req.end)?);
        let year = self
            .ctx
            .fiscal_year_containing(start)
            .await
            .map_err(to_mcp_error)?;
        if !year.contains(end) {
            return Err(McpError::invalid_params(
                "report covers one räkenskapsår: end must fall in the same fiscal year as start"
                    .to_string(),
                None,
            ));
        }
        Ok(year)
    }
}

#[tool_router(router = report_router, vis = "pub(crate)")]
impl AccountingMcpServer {
    #[tool(description = "Generate a trial balance for a date range")]
    pub async fn trial_balance(
        &self,
        Parameters(req): Parameters<DateRangeRequest>,
    ) -> Result<CallToolResult, McpError> {
        let year = self.single_year(&req).await?;
        let report = self.ctx.saldobalans(year.id()).await;
        ok_json(&SaldobalansResponse::from(&report.map_err(to_mcp_error)?))
    }

    #[tool(description = "Generate a balance sheet as of a given date")]
    pub async fn balance_sheet(
        &self,
        Parameters(req): Parameters<BalanceSheetRequest>,
    ) -> Result<CallToolResult, McpError> {
        let date = parse_date(&req.date)?;
        let report = self.ctx.balansrakning(date).await.map_err(to_mcp_error)?;
        ok_json(&BalansrakningResponse::from(&report))
    }

    #[tool(description = "Generate an income statement for a date range")]
    pub async fn income_statement(
        &self,
        Parameters(req): Parameters<DateRangeRequest>,
    ) -> Result<CallToolResult, McpError> {
        let year = self.single_year(&req).await?;
        let report = self.ctx.resultatrakning(year.id()).await;
        ok_json(&ResultatrakningResponse::new(
            &report.map_err(to_mcp_error)?,
            &year,
        ))
    }

    #[tool(description = "Generate a VAT period report")]
    pub async fn vat_report(
        &self,
        Parameters(req): Parameters<DateRangeRequest>,
    ) -> Result<CallToolResult, McpError> {
        let (start, end) = (parse_date(&req.start)?, parse_date(&req.end)?);
        let period = DateRange::new(start, end).map_err(|e| to_mcp_error(e.into()))?;
        let report = self.ctx.momsdeklaration(period).await;
        ok_json(&MomsResponse::from(&report.map_err(to_mcp_error)?))
    }

    #[tool(
        description = "Momsdeklaration for one VAT period: every box (ruta) with exact amount and whole kronor, plus the 26xx reconciliation against box 49"
    )]
    pub async fn moms_report(
        &self,
        Parameters(req): Parameters<MomsReportRequest>,
    ) -> Result<CallToolResult, McpError> {
        let report = moms_report(self.ctx.as_ref(), &req.period).await;
        ok_json(&report.map_err(to_mcp_error)?)
    }
}
