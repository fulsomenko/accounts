use crate::commands::MomsCommands;
use crate::error::CliResult;
use crate::output_moms::render_settlement_draft;
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_api::DraftVoucherDto;
use accounting_service::{
    moms_report, resolve_moms_period, AccountingContext, AccountingOperations,
};

pub async fn handle(
    cmd: MomsCommands,
    ctx: &AccountingContext,
    fmt: OutputFormat,
) -> CliResult<()> {
    match cmd {
        MomsCommands::Report { period } => report(&period, ctx, fmt).await,
        MomsCommands::Settle { period } => settle(&period, ctx, fmt).await,
    }
}

async fn report(period: &str, ctx: &AccountingContext, fmt: OutputFormat) -> CliResult<()> {
    emit_stdout(fmt, &moms_report(ctx, period).await?)
}

async fn settle(period: &str, ctx: &AccountingContext, fmt: OutputFormat) -> CliResult<()> {
    let resolved = resolve_moms_period(ctx, period).await?;
    let (draft, _) = ctx.settle_moms(resolved.range).await?;
    let text = render_settlement_draft(&draft);
    emit_stdout(fmt, &Rendered::line(DraftVoucherDto::from(&draft), text))
}
