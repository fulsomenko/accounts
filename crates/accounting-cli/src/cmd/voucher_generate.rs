use crate::error::CliResult;
use crate::output;
use crate::output_dto::VoucherList;
use crate::parse::parse_date;
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_api::DraftVoucherDto;
use accounting_domain::generators::{
    accrual_pair, depreciation_schedule, AccrualSpec, DepreciationSpec, DraftMeta,
};
use accounting_domain::voucher::DraftVoucher;
use accounting_domain::{AccountNumber, Amount};
use accounting_service::{AccountingContext, AccountingOperations, NewDraft};
use chrono::NaiveDate;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum GenerateCommands {
    /// Periodisering and its reversal, saved as two drafts
    Accrual(AccrualArgs),
    /// Straight-line depreciation schedule, saved as one draft per month
    Depreciation(DepreciationArgs),
}

#[derive(clap::Args, Debug)]
pub struct AccrualArgs {
    #[arg(long, value_parser = parse_date)]
    date: NaiveDate,
    #[arg(long)]
    amount: Amount,
    #[arg(long)]
    result_account: AccountNumber,
    #[arg(long)]
    accrual_account: AccountNumber,
    #[arg(long, value_parser = parse_date)]
    reversal_date: NaiveDate,
    #[arg(long)]
    description: String,
}

#[derive(clap::Args, Debug)]
pub struct DepreciationArgs {
    #[arg(long)]
    cost: Amount,
    #[arg(long, value_parser = parse_date)]
    start: NaiveDate,
    #[arg(long)]
    months: u32,
    #[arg(long)]
    asset_account: AccountNumber,
    #[arg(long)]
    accum_account: AccountNumber,
    #[arg(long)]
    expense_account: AccountNumber,
}

impl From<AccrualArgs> for AccrualSpec {
    fn from(a: AccrualArgs) -> Self {
        AccrualSpec {
            date: a.date,
            amount: a.amount,
            result_account: a.result_account,
            accrual_account: a.accrual_account,
            reversal_date: a.reversal_date,
            description: a.description,
        }
    }
}

impl From<DepreciationArgs> for DepreciationSpec {
    fn from(a: DepreciationArgs) -> Self {
        DepreciationSpec {
            asset_cost: a.cost,
            start: a.start,
            months: a.months,
            asset_account: a.asset_account,
            accum_account: a.accum_account,
            expense_account: a.expense_account,
        }
    }
}

pub async fn handle(
    cmd: GenerateCommands,
    ctx: &AccountingContext,
    fmt: OutputFormat,
) -> CliResult<()> {
    let series = ctx.get_settings().await?.default_series;
    let meta = DraftMeta {
        series: &series,
        ids: ctx.ids(),
        clock: ctx.clock(),
    };
    let generated = match cmd {
        GenerateCommands::Accrual(args) => accrual_pair(&args.into(), meta)?.to_vec(),
        GenerateCommands::Depreciation(args) => depreciation_schedule(&args.into(), meta)?,
    };
    store_and_emit(ctx, generated, fmt).await
}

async fn store_and_emit(
    ctx: &AccountingContext,
    generated: Vec<DraftVoucher>,
    fmt: OutputFormat,
) -> CliResult<()> {
    let mut stored = Vec::with_capacity(generated.len());
    for draft in generated {
        let input = NewDraft {
            series: Some(draft.series),
            date: draft.date,
            description: draft.description,
            lines: draft.lines,
            underlag: Vec::new(),
        };
        stored.push(ctx.create_draft(input).await?.0);
    }
    let dto = VoucherList {
        drafts: stored.iter().map(DraftVoucherDto::from).collect(),
        posted: Vec::new(),
    };
    let out = Rendered::new(stored, dto, |out, drafts| {
        output::print_voucher_list(out, drafts, &[])
    });
    emit_stdout(fmt, &out)
}
