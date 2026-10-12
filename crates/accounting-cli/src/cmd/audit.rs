use crate::error::{CliError, CliResult};
use crate::output_admin::print_audit;
use crate::parse::parse_date;
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_api::AuditEventDto;
use accounting_core::AccountingError;
use accounting_service::{AccountingContext, AccountingOperations, AuditFilter};
use chrono::{DateTime, Days, NaiveDate, NaiveTime, TimeDelta, Utc};
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum AuditCommands {
    /// List audit events in append order
    List {
        /// Inclusive, YYYY-MM-DD (00:00 UTC)
        #[arg(long, value_parser = parse_date)]
        from: Option<NaiveDate>,
        /// Inclusive, YYYY-MM-DD (through 23:59:59.999999 UTC)
        #[arg(long, value_parser = parse_date)]
        to: Option<NaiveDate>,
        /// Most recent N, still printed oldest first
        #[arg(long)]
        limit: Option<usize>,
    },
}

fn start_of_day(date: NaiveDate) -> DateTime<Utc> {
    date.and_time(NaiveTime::MIN).and_utc()
}

fn end_of_day(date: NaiveDate) -> CliResult<DateTime<Utc>> {
    let next = date.checked_add_days(Days::new(1)).ok_or_else(|| {
        CliError::Accounting(AccountingError::InvalidInput {
            message: format!("--to {date} is out of range"),
        })
    })?;
    Ok(start_of_day(next) - TimeDelta::microseconds(1))
}

pub async fn handle(
    cmd: AuditCommands,
    ctx: &AccountingContext,
    fmt: OutputFormat,
) -> CliResult<()> {
    let AuditCommands::List { from, to, limit } = cmd;
    let filter = AuditFilter {
        from: from.map(start_of_day),
        to: to.map(end_of_day).transpose()?,
        limit,
    };
    let events = ctx.list_audit_events(filter).await?;
    let dtos: Vec<AuditEventDto> = events.iter().map(AuditEventDto::from).collect();
    emit_stdout(
        fmt,
        &Rendered::new(events, dtos, |out, events| print_audit(out, events)),
    )
}
