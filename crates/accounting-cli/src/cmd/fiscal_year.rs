use crate::error::CliResult;
use crate::parse::parse_date;
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_api::{FiscalYearDto, SettingsDto};
use accounting_domain::period::{FiscalYear, FiscalYearStatus};
use accounting_service::{AccountingContext, AccountingOperations};
use chrono::NaiveDate;
use clap::Subcommand;
use std::io::Write;

#[derive(Subcommand, Debug)]
pub enum FiscalYearCommands {
    /// Create the next fiscal year
    Create {
        /// Start date (YYYY-MM-DD)
        #[arg(long, value_parser = parse_date)]
        start: NaiveDate,
        /// End date (YYYY-MM-DD, a month end)
        #[arg(long, value_parser = parse_date)]
        end: NaiveDate,
    },
    /// List fiscal years with status
    List,
    /// Lock every date up to and including this one
    Lock {
        /// Last locked date (YYYY-MM-DD)
        #[arg(long, value_parser = parse_date)]
        through: NaiveDate,
    },
}

fn status_label(year: &FiscalYear) -> &'static str {
    match year.status() {
        FiscalYearStatus::Open => "Open",
        FiscalYearStatus::Closed => "Closed",
    }
}

pub async fn handle(
    cmd: FiscalYearCommands,
    ctx: &AccountingContext,
    fmt: OutputFormat,
) -> CliResult<()> {
    match cmd {
        FiscalYearCommands::Create { start, end } => create(ctx, start, end, fmt).await,
        FiscalYearCommands::List => list(ctx, fmt).await,
        FiscalYearCommands::Lock { through } => lock(ctx, through, fmt).await,
    }
}

async fn create(
    ctx: &AccountingContext,
    start: NaiveDate,
    end: NaiveDate,
    fmt: OutputFormat,
) -> CliResult<()> {
    let (year, _) = ctx.create_fiscal_year(start, end).await?;
    let text = format!("Created fiscal year {}..{}", year.start(), year.end());
    emit_stdout(fmt, &Rendered::line(FiscalYearDto::from(&year), text))
}

async fn list(ctx: &AccountingContext, fmt: OutputFormat) -> CliResult<()> {
    let years = ctx.list_fiscal_years().await?;
    let dtos: Vec<FiscalYearDto> = years.iter().map(FiscalYearDto::from).collect();
    emit_stdout(
        fmt,
        &Rendered::new(years, dtos, |out, years| print_years(out, years)),
    )
}

async fn lock(ctx: &AccountingContext, through: NaiveDate, fmt: OutputFormat) -> CliResult<()> {
    let (settings, _) = ctx.lock_through(through).await?;
    let text = settings
        .locked_through()
        .map(|date| format!("Locked through {date}"));
    let dto = SettingsDto::from(&settings);
    emit_stdout(
        fmt,
        &Rendered::new(text, dto, |out, text| print_lock(out, text.as_deref())),
    )
}

fn print_years(out: &mut dyn Write, years: &[FiscalYear]) -> std::io::Result<()> {
    for year in years {
        writeln!(
            out,
            "{}..{}  {}",
            year.start(),
            year.end(),
            status_label(year)
        )?;
    }
    Ok(())
}

fn print_lock(out: &mut dyn Write, text: Option<&str>) -> std::io::Result<()> {
    match text {
        Some(text) => writeln!(out, "{text}"),
        None => Ok(()),
    }
}
