use crate::error::to_mcp_error;
use crate::helpers::ok_json;
use crate::requests::MomsReportRequest;
use crate::AccountingMcpServer;
use accounting_api::DraftVoucherDto;
use accounting_service::{moms_report, resolve_moms_period, AccountingOperations};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    tool, tool_router,
};

#[tool_router(router = moms_router, vis = "pub(crate)")]
impl AccountingMcpServer {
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

    #[tool(
        description = "Create the momsredovisning draft voucher that settles the 26xx accounts for a VAT period. The draft is never posted"
    )]
    pub async fn create_moms_settlement_draft(
        &self,
        Parameters(req): Parameters<MomsReportRequest>,
    ) -> Result<CallToolResult, McpError> {
        let period = resolve_moms_period(self.ctx.as_ref(), &req.period).await;
        let range = period.map_err(to_mcp_error)?.range;
        let (draft, _) = self.ctx.settle_moms(range).await.map_err(to_mcp_error)?;
        ok_json(&DraftVoucherDto::from(&draft))
    }
}
