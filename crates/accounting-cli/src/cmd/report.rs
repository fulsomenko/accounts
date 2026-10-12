use crate::error::{CliError, CliResult};
use crate::output_ledgers::{print_huvudbok, print_voucher_blocks};
use crate::output_reports::{print_balansrakning, print_resultatrakning, print_saldobalans};
use crate::parse::parse_date;
use crate::render::{emit_stdout, OutputFormat, Rendered};
use crate::resolve::resolve_year_spec;
use accounting_api::{
    BalansrakningDto, GrundbokDto, HuvudbokDto, PostedVoucherDto, ResultatrakningDto,
    SaldobalansDto,
};
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::DateRange;
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{AccountNumber, SeriesCode};
use accounting_service::{AccountingContext, AccountingOperations};
use chrono::NaiveDate;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum ReportCommands {
    /// Saldobalans for one fiscal year
    #[command(name = "saldobalans", alias = "trial-balance")]
    Saldobalans(YearArgs),
    /// Balansräkning as of a date
    #[command(name = "balansrakning", alias = "balance-sheet")]
    Balansrakning {
        #[arg(long, value_parser = parse_date)]
        date: NaiveDate,
    },
    /// Resultaträkning for one fiscal year
    #[command(name = "resultatrakning", alias = "income-statement")]
    Resultatrakning(YearArgs),
    /// Huvudbok for one account; the range must lie inside one fiscal year
    Huvudbok {
        #[arg(long)]
        account: AccountNumber,
        #[arg(long, value_parser = parse_date)]
        from: NaiveDate,
        #[arg(long, value_parser = parse_date)]
        to: NaiveDate,
    },
    /// Grundbok (registreringsordning) over a date range
    Grundbok {
        #[arg(long, value_parser = parse_date)]
        from: NaiveDate,
        #[arg(long, value_parser = parse_date)]
        to: NaiveDate,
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
    #[arg(long, hide = true, value_parser = parse_date)]
    pub start: Option<NaiveDate>,
    /// Legacy: must lie in the same fiscal year as --start
    #[arg(long, hide = true, requires = "start", value_parser = parse_date)]
    pub end: Option<NaiveDate>,
}

impl YearArgs {
    async fn resolve(&self, ctx: &AccountingContext) -> CliResult<FiscalYear> {
        let Some(start) = self.start else {
            return resolve_year_spec(ctx, ctx.today(), self.year.as_deref()).await;
        };
        let year = ctx.fiscal_year_containing(start).await?;
        match self.end {
            Some(end) if !year.contains(end) => Err(CliError::invalid_input(format!(
                "--end {end} lies outside the fiscal year {} - {} containing --start",
                year.start(),
                year.end()
            ))),
            _ => Ok(year),
        }
    }
}

pub async fn handle(
    cmd: ReportCommands,
    ctx: &AccountingContext,
    fmt: OutputFormat,
) -> CliResult<()> {
    match cmd {
        ReportCommands::Saldobalans(args) => saldobalans(ctx, &args, fmt).await,
        ReportCommands::Balansrakning { date } => balansrakning(ctx, date, fmt).await,
        ReportCommands::Resultatrakning(args) => resultatrakning(ctx, &args, fmt).await,
        ReportCommands::Huvudbok { account, from, to } => {
            huvudbok(ctx, account, from, to, fmt).await
        }
        ReportCommands::Grundbok { from, to } => grundbok(ctx, from, to, fmt).await,
        ReportCommands::Verifikationslista { year, series } => {
            verifikationslista(ctx, &year, series.as_deref(), fmt).await
        }
    }
}

async fn saldobalans(ctx: &AccountingContext, args: &YearArgs, fmt: OutputFormat) -> CliResult<()> {
    let year = args.resolve(ctx).await?;
    let report = ctx.saldobalans(year.id()).await?;
    let dto = SaldobalansDto::from(&report);
    emit_stdout(
        fmt,
        &Rendered::new(report, dto, |out, r| print_saldobalans(out, r)),
    )
}

async fn balansrakning(
    ctx: &AccountingContext,
    date: NaiveDate,
    fmt: OutputFormat,
) -> CliResult<()> {
    let report = ctx.balansrakning(date).await?;
    let dto = BalansrakningDto::from(&report);
    emit_stdout(
        fmt,
        &Rendered::new(report, dto, |out, r| print_balansrakning(out, r)),
    )
}

async fn resultatrakning(
    ctx: &AccountingContext,
    args: &YearArgs,
    fmt: OutputFormat,
) -> CliResult<()> {
    let year = args.resolve(ctx).await?;
    let report = ctx.resultatrakning(year.id()).await?;
    let dto = ResultatrakningDto::from(&report);
    emit_stdout(
        fmt,
        &Rendered::new(report, dto, |out, r| print_resultatrakning(out, r)),
    )
}

async fn huvudbok(
    ctx: &AccountingContext,
    account: AccountNumber,
    from: NaiveDate,
    to: NaiveDate,
    fmt: OutputFormat,
) -> CliResult<()> {
    let book = ctx.huvudbok(account, DateRange::new(from, to)?).await?;
    let dto = HuvudbokDto::from(&book);
    emit_stdout(
        fmt,
        &Rendered::new(book, dto, |out, b| print_huvudbok(out, b)),
    )
}

async fn grundbok(
    ctx: &AccountingContext,
    from: NaiveDate,
    to: NaiveDate,
    fmt: OutputFormat,
) -> CliResult<()> {
    let range = DateRange::new(from, to)?;
    let vouchers = ctx.grundbok(range).await?;
    let refs: Vec<&PostedVoucher> = vouchers.iter().collect();
    let dto = GrundbokDto::new(&range, &refs);
    let source = (format!("GRUNDBOK  {from}  -  {to}"), vouchers);
    let out = Rendered::new(source, dto, |out, (title, vouchers)| {
        print_voucher_blocks(out, title, vouchers)
    });
    emit_stdout(fmt, &out)
}

async fn verifikationslista(
    ctx: &AccountingContext,
    year: &YearArgs,
    series: Option<&str>,
    fmt: OutputFormat,
) -> CliResult<()> {
    let year = year.resolve(ctx).await?;
    let series = series
        .map(SeriesCode::new)
        .transpose()
        .map_err(|e| CliError::invalid_input(format!("Invalid --series: {e}")))?;
    let vouchers = ctx.verifikationslista(year.id(), series).await?;
    let title = format!("VERIFIKATIONSLISTA  {}  -  {}", year.start(), year.end());
    let dto: Vec<PostedVoucherDto> = vouchers.iter().map(PostedVoucherDto::from).collect();
    let out = Rendered::new((title, vouchers), dto, |out, (title, vouchers)| {
        print_voucher_blocks(out, title, vouchers)
    });
    emit_stdout(fmt, &out)
}
