use super::voucher_generate::{self, GenerateCommands};
use super::voucher_write::{self, VoucherInput};
use crate::commands::StatusFilter;
use crate::error::{CliError, CliResult};
use crate::output;
use crate::output_dto::{VoucherList, VoucherResponse};
use crate::parse::{parse_date, parse_voucher_id};
use crate::render::{emit_stdout, OutputFormat, Rendered};
use crate::resolve::resolve_year_spec;
use accounting_api::{DraftVoucherDto, PostedVoucherDto};
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{AccountNumber, SeriesCode, VoucherId};
use accounting_service::{AccountingContext, AccountingOperations, AnyVoucher, PostedFilter};
use chrono::NaiveDate;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum VoucherCommands {
    /// List drafts and/or posted vouchers
    List(ListArgs),
    /// Show a draft or a posted voucher
    Show {
        #[arg(value_parser = parse_voucher_id)]
        id: VoucherId,
    },
    /// Post a stored draft (allocates the next number in its series)
    Post {
        #[arg(value_parser = parse_voucher_id)]
        id: VoucherId,
    },
    /// Create a voucher and post it, or keep it as a draft with --draft
    Create {
        #[command(flatten)]
        input: VoucherInput,
        /// Save as draft only, do not post
        #[arg(long)]
        draft: bool,
    },
    /// Post the reversing voucher (storno) of a posted voucher
    Storno {
        #[arg(value_parser = parse_voucher_id)]
        id: VoucherId,
        #[arg(long, value_parser = parse_date)]
        date: NaiveDate,
    },
    /// Edit or delete stored drafts
    Draft {
        #[command(subcommand)]
        cmd: DraftCommands,
    },
    /// Generate accrual reversal pairs and depreciation schedules as drafts
    Generate {
        #[command(subcommand)]
        cmd: GenerateCommands,
    },
}

#[derive(Subcommand, Debug)]
pub enum DraftCommands {
    /// Replace a draft's date, description, series, lines and underlag
    Update {
        #[arg(value_parser = parse_voucher_id)]
        id: VoucherId,
        #[command(flatten)]
        input: VoucherInput,
    },
    /// Delete a draft
    Delete {
        #[arg(value_parser = parse_voucher_id)]
        id: VoucherId,
    },
}

#[derive(clap::Args, Debug)]
pub struct ListArgs {
    #[arg(long, value_enum, default_value_t = StatusFilter::All)]
    pub status: StatusFilter,
    /// YYYY (fiscal year ending in YYYY) or YYYY-MM-DD (year containing the date); default: all years
    #[arg(long)]
    pub year: Option<String>,
    #[arg(long)]
    pub series: Option<String>,
    #[arg(long)]
    pub account: Option<AccountNumber>,
    #[arg(long, value_parser = parse_date)]
    pub from: Option<NaiveDate>,
    #[arg(long, value_parser = parse_date)]
    pub to: Option<NaiveDate>,
}

impl ListArgs {
    async fn query(&self, ctx: &AccountingContext) -> CliResult<PostedFilter> {
        let year = match &self.year {
            Some(spec) => Some(resolve_year_spec(ctx, ctx.today(), Some(spec)).await?.id()),
            None => None,
        };
        Ok(PostedFilter {
            year,
            series: self
                .series
                .as_deref()
                .map(SeriesCode::new)
                .transpose()
                .map_err(|e| CliError::invalid_input(format!("Invalid --series: {e}")))?,
            from: self.from,
            to: self.to,
            account: self.account,
        })
    }
}

pub async fn handle(
    cmd: VoucherCommands,
    ctx: &AccountingContext,
    fmt: OutputFormat,
) -> CliResult<()> {
    match cmd {
        VoucherCommands::List(args) => list(ctx, args, fmt).await,
        VoucherCommands::Show { id } => show(ctx, id, fmt).await,
        VoucherCommands::Post { id } => post(ctx, id, fmt).await,
        VoucherCommands::Create { input, draft } => {
            voucher_write::create_and_maybe_post(ctx, input, draft, fmt).await
        }
        VoucherCommands::Storno { id, date } => storno(ctx, id, date, fmt).await,
        VoucherCommands::Draft {
            cmd: DraftCommands::Update { id, input },
        } => voucher_write::draft_update(ctx, id, input, fmt).await,
        VoucherCommands::Draft {
            cmd: DraftCommands::Delete { id },
        } => voucher_write::draft_delete(ctx, id, fmt).await,
        VoucherCommands::Generate { cmd } => voucher_generate::handle(cmd, ctx, fmt).await,
    }
}

async fn show(ctx: &AccountingContext, id: VoucherId, fmt: OutputFormat) -> CliResult<()> {
    let voucher = ctx.find_voucher(id).await?;
    let dto = match &voucher {
        AnyVoucher::Draft(d) => VoucherResponse::Draft(DraftVoucherDto::from(d)),
        AnyVoucher::Posted(v) => VoucherResponse::Posted(PostedVoucherDto::from(v)),
    };
    let out = Rendered::new(voucher, dto, |out, v| output::print_voucher(out, v));
    emit_stdout(fmt, &out)
}

async fn list(ctx: &AccountingContext, args: ListArgs, fmt: OutputFormat) -> CliResult<()> {
    let drafts = match args.status {
        StatusFilter::Draft | StatusFilter::All => ctx.list_drafts().await?,
        StatusFilter::Posted | StatusFilter::Stornoed => Vec::new(),
    };
    let posted = match args.status {
        StatusFilter::Draft => Vec::new(),
        StatusFilter::Posted | StatusFilter::All => ctx.list_posted(args.query(ctx).await?).await?,
        StatusFilter::Stornoed => stornoed_only(ctx.list_posted(args.query(ctx).await?).await?),
    };
    let dto = VoucherList {
        drafts: drafts.iter().map(DraftVoucherDto::from).collect(),
        posted: posted.iter().map(PostedVoucherDto::from).collect(),
    };
    let out = Rendered::new((drafts, posted), dto, |out, (drafts, posted)| {
        output::print_voucher_list(out, drafts, posted)
    });
    emit_stdout(fmt, &out)
}

fn stornoed_only(posted: Vec<PostedVoucher>) -> Vec<PostedVoucher> {
    posted
        .into_iter()
        .filter(|v| v.stornoed_by().is_some() || v.storno_of().is_some())
        .collect()
}

async fn post(ctx: &AccountingContext, id: VoucherId, fmt: OutputFormat) -> CliResult<()> {
    let (posted, _) = ctx.post_draft(id).await?;
    let text = format!("Posted: {} ({})", posted.number(), posted.id());
    emit_stdout(fmt, &Rendered::line(PostedVoucherDto::from(&posted), text))
}

async fn storno(
    ctx: &AccountingContext,
    id: VoucherId,
    date: NaiveDate,
    fmt: OutputFormat,
) -> CliResult<()> {
    let (posted, _) = ctx.storno(id, date).await?;
    let text = format!(
        "Posted: {} ({}) storno of {id}",
        posted.number(),
        posted.id()
    );
    emit_stdout(fmt, &Rendered::line(PostedVoucherDto::from(&posted), text))
}
