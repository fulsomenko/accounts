use crate::commands::VatPeriodArg;
use crate::error::CliResult;
use crate::output_admin::print_settings;
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_api::SettingsDto;
use accounting_domain::{OrgNumber, SeriesCode};
use accounting_service::{AccountingContext, AccountingOperations, SettingsUpdate};
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum SettingsCommands {
    /// Show the company settings including the period lock
    Show,
    /// Change one or more settings (the period lock moves only with `fiscal-year lock`)
    #[command(group = clap::ArgGroup::new("change").required(true).multiple(true)
        .args(["name", "org_number", "vat_period", "default_series"]))]
    Set {
        #[arg(long)]
        name: Option<String>,
        #[arg(long, value_parser = parse_org_number)]
        org_number: Option<OrgNumber>,
        /// monthly | quarterly | yearly | none (momsbefriad)
        #[arg(long, value_enum)]
        vat_period: Option<VatPeriodArg>,
        #[arg(long, value_parser = parse_series)]
        default_series: Option<SeriesCode>,
    },
}

fn parse_org_number(s: &str) -> Result<OrgNumber, String> {
    OrgNumber::parse(s).map_err(|e| format!("Invalid organisationsnummer '{s}': {e}"))
}

fn parse_series(s: &str) -> Result<SeriesCode, String> {
    SeriesCode::new(&s.to_uppercase()).map_err(|e| format!("Invalid series '{s}': {e}"))
}

pub async fn handle(
    cmd: SettingsCommands,
    ctx: &AccountingContext,
    fmt: OutputFormat,
) -> CliResult<()> {
    let settings = match cmd {
        SettingsCommands::Show => ctx.get_settings().await?,
        SettingsCommands::Set {
            name,
            org_number,
            vat_period,
            default_series,
        } => {
            let update = SettingsUpdate {
                name,
                org_number,
                vat_period: vat_period.map(VatPeriodArg::to_setting),
                default_series,
            };
            ctx.update_settings(update).await?.0
        }
    };
    let dto = SettingsDto::from(&settings);
    emit_stdout(
        fmt,
        &Rendered::new(settings, dto, |out, s| print_settings(out, s)),
    )
}
