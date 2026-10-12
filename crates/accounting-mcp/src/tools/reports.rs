use crate::error::to_mcp_error;
use crate::helpers::{
    ok_json, parse_account, parse_date, parse_fiscal_year_id, parse_series, parse_utc_day_range,
};
use crate::requests::{
    BalansrakningRequest, DateRangeRequest, FiscalYearRequest, GrundbokRequest, HuvudbokRequest,
    ListAuditEventsRequest, VerifikationslistaRequest,
};
use crate::responses::MomsResponse;
use crate::AccountingMcpServer;
use accounting_api::{
    AuditEventDto, BalansrakningDto, DateRangeDto, GrundbokDto, HuvudbokDto, PostedVoucherDto,
    ResultatrakningDto, SaldobalansDto,
};
use accounting_domain::reports::DateRange;
use accounting_service::{AccountingOperations, AuditFilter};
use chrono::NaiveDate;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    tool, tool_router,
};

fn date_range(from: &str, to: &str) -> Result<DateRange, McpError> {
    let (start, end): (NaiveDate, NaiveDate) = (parse_date("from", from)?, parse_date("to", to)?);
    DateRange::new(start, end).map_err(|e| to_mcp_error(e.into()))
}

#[tool_router(router = report_router, vis = "pub(crate)")]
impl AccountingMcpServer {
    #[tool(
        description = "Saldobalans (trial balance) for a fiscal year: opening, period debit and credit, and closing per account"
    )]
    pub async fn saldobalans(
        &self,
        Parameters(req): Parameters<FiscalYearRequest>,
    ) -> Result<CallToolResult, McpError> {
        let year = parse_fiscal_year_id("fiscal_year_id", &req.fiscal_year_id)?;
        let report = self.ctx.saldobalans(year).await.map_err(to_mcp_error)?;
        ok_json(&SaldobalansDto::from(&report))
    }

    #[tool(description = "Resultaträkning (income statement) for a fiscal year")]
    pub async fn resultatrakning(
        &self,
        Parameters(req): Parameters<FiscalYearRequest>,
    ) -> Result<CallToolResult, McpError> {
        let year = parse_fiscal_year_id("fiscal_year_id", &req.fiscal_year_id)?;
        let report = self.ctx.resultatrakning(year).await.map_err(to_mcp_error)?;
        ok_json(&ResultatrakningDto::from(&report))
    }

    #[tool(description = "Balansräkning (balance sheet) as of a date")]
    pub async fn balansrakning(
        &self,
        Parameters(req): Parameters<BalansrakningRequest>,
    ) -> Result<CallToolResult, McpError> {
        let date = parse_date("as_of", &req.as_of)?;
        let report = self.ctx.balansrakning(date).await.map_err(to_mcp_error)?;
        ok_json(&BalansrakningDto::from(&report))
    }

    #[tool(
        description = "Huvudbok (general ledger) for one account over a date range, with running balance"
    )]
    pub async fn huvudbok(
        &self,
        Parameters(req): Parameters<HuvudbokRequest>,
    ) -> Result<CallToolResult, McpError> {
        let account = parse_account("account", u32::from(req.account))?;
        let range = date_range(&req.from, &req.to)?;
        let book = self
            .ctx
            .huvudbok(account, range)
            .await
            .map_err(to_mcp_error)?;
        ok_json(&HuvudbokDto::from(&book))
    }

    #[tool(
        description = "Grundbok (journal): every posted voucher in a date range, in voucher order"
    )]
    pub async fn grundbok(
        &self,
        Parameters(req): Parameters<GrundbokRequest>,
    ) -> Result<CallToolResult, McpError> {
        let range = date_range(&req.from, &req.to)?;
        let vouchers = self.ctx.grundbok(range).await.map_err(to_mcp_error)?;
        ok_json(&GrundbokDto {
            range: DateRangeDto::from(range),
            vouchers: vouchers.iter().map(PostedVoucherDto::from).collect(),
        })
    }

    #[tool(
        description = "Verifikationslista: the posted vouchers of a fiscal year in number order, optionally for one series"
    )]
    pub async fn verifikationslista(
        &self,
        Parameters(req): Parameters<VerifikationslistaRequest>,
    ) -> Result<CallToolResult, McpError> {
        let year = parse_fiscal_year_id("fiscal_year_id", &req.fiscal_year_id)?;
        let series = req
            .series
            .as_deref()
            .map(|s| parse_series("series", s))
            .transpose()?;
        let list = self.ctx.verifikationslista(year, series).await;
        let dtos: Vec<PostedVoucherDto> = list
            .map_err(to_mcp_error)?
            .iter()
            .map(PostedVoucherDto::from)
            .collect();
        ok_json(&dtos)
    }

    #[tool(
        description = "List audit events in append order, optionally between two days or limited to the most recent N"
    )]
    pub async fn list_audit_events(
        &self,
        Parameters(req): Parameters<ListAuditEventsRequest>,
    ) -> Result<CallToolResult, McpError> {
        let (from, to) = parse_utc_day_range(req.from.as_deref(), req.to.as_deref())?;
        let filter = AuditFilter {
            from,
            to,
            limit: req.limit,
        };
        let events = self
            .ctx
            .list_audit_events(filter)
            .await
            .map_err(to_mcp_error)?;
        let dtos: Vec<AuditEventDto> = events.iter().map(AuditEventDto::from).collect();
        ok_json(&dtos)
    }

    #[tool(description = "Generate a VAT period report")]
    pub async fn vat_report(
        &self,
        Parameters(req): Parameters<DateRangeRequest>,
    ) -> Result<CallToolResult, McpError> {
        let range = date_range(&req.start, &req.end)?;
        let report = self
            .ctx
            .momsdeklaration(range)
            .await
            .map_err(to_mcp_error)?;
        ok_json(&MomsResponse::from(&report))
    }
}
