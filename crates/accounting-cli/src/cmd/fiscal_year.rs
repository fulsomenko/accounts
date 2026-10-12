use crate::parse::parse_date;
use accounting_domain::period::{FiscalYear, FiscalYearStatus};
use accounting_service::{AccountingContext, AccountingOperations};
use anyhow::Result;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum FiscalYearCommands {
    /// Create the next fiscal year
    Create {
        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        start: String,
        /// End date (YYYY-MM-DD, a month end)
        #[arg(long)]
        end: String,
    },
    /// List fiscal years with status
    List,
    /// Lock every date up to and including this one
    Lock {
        /// Last locked date (YYYY-MM-DD)
        #[arg(long)]
        through: String,
    },
}

fn status_label(year: &FiscalYear) -> &'static str {
    match year.status() {
        FiscalYearStatus::Open => "Open",
        FiscalYearStatus::Closed => "Closed",
    }
}

pub async fn handle(cmd: FiscalYearCommands, ctx: &AccountingContext) -> Result<()> {
    match cmd {
        FiscalYearCommands::Create { start, end } => {
            let (year, _) = ctx
                .create_fiscal_year(parse_date(&start)?, parse_date(&end)?)
                .await?;
            println!("Created fiscal year {}..{}", year.start(), year.end());
        }
        FiscalYearCommands::List => {
            for year in ctx.list_fiscal_years().await? {
                println!("{}..{}  {}", year.start(), year.end(), status_label(&year));
            }
        }
        FiscalYearCommands::Lock { through } => {
            let (settings, _) = ctx.lock_through(parse_date(&through)?).await?;
            if let Some(date) = settings.locked_through() {
                println!("Locked through {date}");
            }
        }
    }
    Ok(())
}
