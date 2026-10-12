use crate::commands::InitArgs;
use crate::error::{CliError, CliResult};
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_api::SettingsDto;
use accounting_domain::{OrgNumber, SeriesCode};
use accounting_service::{AccountingOperations, InitCompany};

pub async fn handle(
    args: InitArgs,
    ops: &impl AccountingOperations,
    fmt: OutputFormat,
) -> CliResult<()> {
    let input = InitCompany {
        name: args.company.clone(),
        org_number: OrgNumber::parse(&args.org_number)
            .map_err(|e| CliError::invalid_input(format!("Invalid --org-number: {e}")))?,
        vat_period: args.vat_period.to_setting(),
        default_series: SeriesCode::new(&args.series)
            .map_err(|e| CliError::invalid_input(format!("Invalid --series: {e}")))?,
        first_year_start: args.year_start,
        first_year_end: args.year_end,
    };
    ops.initialize(input).await?;
    let settings = ops.get_settings().await?;
    let text = format!(
        "Initialized {} with fiscal year {} - {}",
        args.company, args.year_start, args.year_end
    );
    emit_stdout(fmt, &Rendered::line(SettingsDto::from(&settings), text))
}
