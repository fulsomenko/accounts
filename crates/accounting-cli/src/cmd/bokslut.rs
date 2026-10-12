use crate::error::{CliError, CliResult};
use crate::output_dto::YearCloseResponse;
use crate::render::{emit_stdout, OutputFormat, Rendered};
use crate::year_arg::YearArg;
use accounting_api::{FiscalYearDto, PostedVoucherDto};
use accounting_core::AccountingError;
use accounting_domain::Amount;
use accounting_service::{AccountingContext, AccountingOperations, YearClose};
use clap::Subcommand;
use std::io::{self, Write};

#[derive(Subcommand, Debug)]
pub enum BokslutCommands {
    /// Post closing vouchers and mark the year Closed
    Close {
        /// Calendar year of the fiscal year's end date, e.g. 2025
        #[arg(long)]
        year: YearArg,
        /// Income tax to book on 8910/2510 (kronor, e.g. 1813.00)
        #[arg(long)]
        tax: Option<Amount>,
    },
}

pub async fn handle(
    cmd: BokslutCommands,
    ctx: &AccountingContext,
    fmt: OutputFormat,
) -> CliResult<()> {
    let BokslutCommands::Close { year, tax } = cmd;
    let fiscal_year = year.resolve(ctx).await?;
    let (close, _) = ctx
        .close_year(fiscal_year.id(), tax)
        .await
        .map_err(with_lock_hint)?;
    let response = close_response(&close);
    emit_stdout(fmt, &Rendered::new(close, response, print_close))
}

fn with_lock_hint(err: AccountingError) -> CliError {
    match &err {
        AccountingError::InvalidInput { message } if message.contains("not postable") => {
            CliError::invalid_input(format!(
                "{message} (run `bokslut close` before `fiscal-year lock`)"
            ))
        }
        _ => err.into(),
    }
}

fn close_response(close: &YearClose) -> YearCloseResponse {
    YearCloseResponse {
        fiscal_year: FiscalYearDto::from(&close.year),
        vouchers: close.vouchers.iter().map(PostedVoucherDto::from).collect(),
        result_before_tax: close.result_before_tax.to_string(),
        tax: close.tax.to_string(),
        net_result: close.net_result.to_string(),
    }
}

fn print_close(out: &mut dyn Write, close: &YearClose) -> io::Result<()> {
    writeln!(
        out,
        "Closed fiscal year {}..{}",
        close.year.start(),
        close.year.end()
    )?;
    for voucher in &close.vouchers {
        writeln!(
            out,
            "  {:<4} {}  {:<30} {:>10}",
            voucher.number().to_string(),
            voucher.date(),
            voucher.description(),
            voucher.total()
        )?;
    }
    writeln!(
        out,
        "Result before tax {}, tax {}, net result {}",
        close.result_before_tax, close.tax, close.net_result
    )
}
