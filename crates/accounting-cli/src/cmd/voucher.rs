use super::voucher_write::{self, VoucherInput};
use crate::commands::StatusFilter;
use crate::output;
use crate::parse::{parse_date, parse_voucher_id};
use crate::resolve::resolve_year_spec;
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{AccountNumber, SeriesCode};
use accounting_service::{AccountingContext, AccountingOperations, PostedFilter};
use anyhow::{Context, Result};
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum VoucherCommands {
    /// List drafts and/or posted vouchers
    List(ListArgs),
    /// Show a draft or a posted voucher
    Show { id: String },
    /// Post a stored draft (allocates the next number in its series)
    Post { id: String },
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
        id: String,
        #[arg(long)]
        date: String,
    },
    /// Edit or delete stored drafts
    Draft {
        #[command(subcommand)]
        cmd: DraftCommands,
    },
}

#[derive(Subcommand, Debug)]
pub enum DraftCommands {
    /// Replace a draft's date, description, series, lines and underlag
    Update {
        id: String,
        #[command(flatten)]
        input: VoucherInput,
    },
    /// Delete a draft
    Delete { id: String },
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
    #[arg(long)]
    pub from: Option<String>,
    #[arg(long)]
    pub to: Option<String>,
}

impl ListArgs {
    async fn query(&self, ctx: &AccountingContext) -> Result<PostedFilter> {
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
                .context("Invalid --series")?,
            from: self.from.as_deref().map(parse_date).transpose()?,
            to: self.to.as_deref().map(parse_date).transpose()?,
            account: self.account,
        })
    }
}

pub async fn handle(cmd: VoucherCommands, ctx: &AccountingContext) -> Result<()> {
    match cmd {
        VoucherCommands::List(args) => list(ctx, args).await,
        VoucherCommands::Show { id } => {
            let voucher = ctx.find_voucher(parse_voucher_id(&id)?).await?;
            output::print_voucher(&voucher);
            Ok(())
        }
        VoucherCommands::Post { id } => post(ctx, &id).await,
        VoucherCommands::Create { input, draft } => {
            voucher_write::create_and_maybe_post(ctx, input, draft).await
        }
        VoucherCommands::Storno { id, date } => storno(ctx, &id, &date).await,
        VoucherCommands::Draft {
            cmd: DraftCommands::Update { id, input },
        } => voucher_write::draft_update(ctx, &id, input).await,
        VoucherCommands::Draft {
            cmd: DraftCommands::Delete { id },
        } => voucher_write::draft_delete(ctx, &id).await,
    }
}

async fn list(ctx: &AccountingContext, args: ListArgs) -> Result<()> {
    let drafts = match args.status {
        StatusFilter::Draft | StatusFilter::All => ctx.list_drafts().await?,
        StatusFilter::Posted | StatusFilter::Stornoed => Vec::new(),
    };
    let posted = match args.status {
        StatusFilter::Draft => Vec::new(),
        StatusFilter::Posted | StatusFilter::All => ctx.list_posted(args.query(ctx).await?).await?,
        StatusFilter::Stornoed => stornoed_only(ctx.list_posted(args.query(ctx).await?).await?),
    };
    output::print_voucher_list(&drafts, &posted);
    Ok(())
}

fn stornoed_only(posted: Vec<PostedVoucher>) -> Vec<PostedVoucher> {
    posted
        .into_iter()
        .filter(|v| v.stornoed_by().is_some() || v.storno_of().is_some())
        .collect()
}

async fn post(ctx: &AccountingContext, id: &str) -> Result<()> {
    let (posted, _) = ctx.post_draft(parse_voucher_id(id)?).await?;
    println!("Posted: {} ({})", posted.number(), posted.id());
    Ok(())
}

async fn storno(ctx: &AccountingContext, id: &str, date: &str) -> Result<()> {
    let (posted, _) = ctx.storno(parse_voucher_id(id)?, parse_date(date)?).await?;
    println!(
        "Posted: {} ({}) storno of {id}",
        posted.number(),
        posted.id()
    );
    Ok(())
}
