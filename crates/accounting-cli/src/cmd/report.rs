use crate::output_ledgers::{print_huvudbok, print_voucher_blocks};
use crate::output_reports::{print_balansrakning, print_resultatrakning, print_saldobalans};
use crate::parse::parse_date;
use crate::resolve::resolve_year_spec;
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::DateRange;
use accounting_domain::{AccountNumber, SeriesCode};
use accounting_service::{AccountingContext, AccountingOperations};
use anyhow::{Context, Result};
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum ReportCommands {
    /// Saldobalans for one fiscal year
    #[command(name = "saldobalans", alias = "trial-balance")]
    Saldobalans(YearArgs),
    /// Balansräkning as of a date
    #[command(name = "balansrakning", alias = "balance-sheet")]
    Balansrakning {
        #[arg(long)]
        date: String,
    },
    /// Resultaträkning for one fiscal year
    #[command(name = "resultatrakning", alias = "income-statement")]
    Resultatrakning(YearArgs),
    /// Huvudbok for one account; the range must lie inside one fiscal year
    Huvudbok {
        #[arg(long)]
        account: AccountNumber,
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
    },
    /// Grundbok (registreringsordning) over a date range
    Grundbok {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
    },
    /// Verifikationslista for one fiscal year, optionally one series
    Verifikationslista {
        #[command(flatten)]
        year: YearArgs,
        #[arg(long)]
        series: Option<String>,
    },
}

#[derive(clap::Args, Debug)]
pub struct YearArgs {
    /// YYYY (fiscal year ending in YYYY) or YYYY-MM-DD (year containing the date); default: the year containing today
    #[arg(long, conflicts_with = "start")]
    pub year: Option<String>,
    /// Legacy: resolves the fiscal year containing this date
    #[arg(long, hide = true)]
    pub start: Option<String>,
    /// Legacy: must lie in the same fiscal year as --start
    #[arg(long, hide = true, requires = "start")]
    pub end: Option<String>,
}

impl YearArgs {
    async fn resolve(&self, ctx: &AccountingContext) -> Result<FiscalYear> {
        let Some(start) = &self.start else {
            return resolve_year_spec(ctx, ctx.today(), self.year.as_deref()).await;
        };
        let year = ctx.fiscal_year_containing(parse_date(start)?).await?;
        if let Some(end) = &self.end {
            let end = parse_date(end)?;
            anyhow::ensure!(
                year.contains(end),
                "--end {end} lies outside the fiscal year {} - {} containing --start",
                year.start(),
                year.end()
            );
        }
        Ok(year)
    }
}

fn range(from: &str, to: &str) -> Result<DateRange> {
    Ok(DateRange::new(parse_date(from)?, parse_date(to)?)?)
}

pub async fn handle(cmd: ReportCommands, ctx: &AccountingContext) -> Result<()> {
    match cmd {
        ReportCommands::Saldobalans(args) => {
            let year = args.resolve(ctx).await?;
            print_saldobalans(&ctx.saldobalans(year.id()).await?);
        }
        ReportCommands::Balansrakning { date } => {
            print_balansrakning(&ctx.balansrakning(parse_date(&date)?).await?);
        }
        ReportCommands::Resultatrakning(args) => {
            let year = args.resolve(ctx).await?;
            print_resultatrakning(&ctx.resultatrakning(year.id()).await?);
        }
        ReportCommands::Huvudbok { account, from, to } => {
            print_huvudbok(&ctx.huvudbok(account, range(&from, &to)?).await?);
        }
        ReportCommands::Grundbok { from, to } => {
            let vouchers = ctx.grundbok(range(&from, &to)?).await?;
            print_voucher_blocks(&format!("GRUNDBOK  {from}  -  {to}"), &vouchers);
        }
        ReportCommands::Verifikationslista { year, series } => {
            verifikationslista(ctx, &year, series.as_deref()).await?;
        }
    }
    Ok(())
}

async fn verifikationslista(
    ctx: &AccountingContext,
    year: &YearArgs,
    series: Option<&str>,
) -> Result<()> {
    let year = year.resolve(ctx).await?;
    let series = series
        .map(SeriesCode::new)
        .transpose()
        .context("Invalid --series")?;
    let vouchers = ctx.verifikationslista(year.id(), series).await?;
    let title = format!("VERIFIKATIONSLISTA  {}  -  {}", year.start(), year.end());
    print_voucher_blocks(&title, &vouchers);
    Ok(())
}
