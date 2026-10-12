use crate::error::to_mcp_error;
use crate::helpers::{invalid, ok_json, parse_date, parse_series};
use crate::requests::{LockPeriodRequest, UpdateSettingsRequest};
use crate::AccountingMcpServer;
use accounting_api::SettingsDto;
use accounting_domain::{OrgNumber, VatPeriod};
use accounting_service::{AccountingOperations, SettingsUpdate};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    tool, tool_router,
};

fn parse_vat_period(s: &str) -> Result<Option<VatPeriod>, McpError> {
    match s.to_lowercase().as_str() {
        "monthly" => Ok(Some(VatPeriod::Monthly)),
        "quarterly" => Ok(Some(VatPeriod::Quarterly)),
        "yearly" => Ok(Some(VatPeriod::Yearly)),
        "none" => Ok(None),
        other => Err(invalid(
            "vat_period",
            format!("'{other}' is not one of monthly, quarterly, yearly, none"),
        )),
    }
}

fn settings_update(req: UpdateSettingsRequest) -> Result<SettingsUpdate, McpError> {
    let org_number = match req.org_number.as_deref() {
        Some(s) => Some(OrgNumber::parse(s).map_err(|e| {
            invalid(
                "org_number",
                format!("invalid organisationsnummer '{s}': {e}"),
            )
        })?),
        None => None,
    };
    Ok(SettingsUpdate {
        name: req.name,
        org_number,
        vat_period: req
            .vat_period
            .as_deref()
            .map(parse_vat_period)
            .transpose()?,
        default_series: req
            .default_series
            .as_deref()
            .map(|s| parse_series("default_series", s))
            .transpose()?,
    })
}

#[tool_router(router = settings_router, vis = "pub(crate)")]
impl AccountingMcpServer {
    #[tool(description = "Show the company settings, including the period lock")]
    pub async fn get_settings(&self) -> Result<CallToolResult, McpError> {
        let settings = self.ctx.get_settings().await.map_err(to_mcp_error)?;
        ok_json(&SettingsDto::from(&settings))
    }

    #[tool(
        description = "Change company name, organisationsnummer, VAT period or default series; the period lock moves only with lock_period"
    )]
    pub async fn update_settings(
        &self,
        Parameters(req): Parameters<UpdateSettingsRequest>,
    ) -> Result<CallToolResult, McpError> {
        let update = settings_update(req)?;
        let result = self
            .ctx
            .update_settings(update)
            .await
            .map_err(to_mcp_error)?;
        ok_json(&SettingsDto::from(&result.0))
    }

    #[tool(
        description = "Lock the books through a date: no voucher dated on or before it can be posted. Only moves forward"
    )]
    pub async fn lock_period(
        &self,
        Parameters(req): Parameters<LockPeriodRequest>,
    ) -> Result<CallToolResult, McpError> {
        let date = parse_date("through", &req.through)?;
        let result = self.ctx.lock_through(date).await.map_err(to_mcp_error)?;
        ok_json(&SettingsDto::from(&result.0))
    }
}
