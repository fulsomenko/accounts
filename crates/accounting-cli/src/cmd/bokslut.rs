use crate::year_arg::YearArg;
use accounting_core::AccountingError;
use accounting_domain::Amount;
use accounting_service::{AccountingContext, AccountingOperations, YearClose};
use anyhow::Result;
use clap::Subcommand;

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

pub async fn handle(cmd: BokslutCommands, ctx: &AccountingContext) -> Result<()> {
    match cmd {
        BokslutCommands::Close { year, tax } => {
            let fiscal_year = year.resolve(ctx).await?;
            let (close, _) = ctx
                .close_year(fiscal_year.id(), tax)
                .await
                .map_err(with_lock_hint)?;
            print_close(&close);
        }
    }
    Ok(())
}

fn with_lock_hint(err: AccountingError) -> anyhow::Error {
    match &err {
        AccountingError::InvalidInput { message } if message.contains("not postable") => {
            anyhow::anyhow!("{err} (run `bokslut close` before `fiscal-year lock`)")
        }
        _ => err.into(),
    }
}

fn print_close(close: &YearClose) {
    println!(
        "Closed fiscal year {}..{}",
        close.year.start(),
        close.year.end()
    );
    for voucher in &close.vouchers {
        println!(
            "  {:<4} {}  {:<30} {:>10}",
            voucher.number().to_string(),
            voucher.date(),
            voucher.description(),
            voucher.total()
        );
    }
    println!(
        "Result before tax {}, tax {}, net result {}",
        close.result_before_tax, close.tax, close.net_result
    );
}
