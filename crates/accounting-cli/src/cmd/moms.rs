use crate::commands::MomsCommands;
use crate::output_moms::{render_moms_report, render_settlement_draft};
use accounting_service::{
    moms_report, resolve_moms_period, AccountingContext, AccountingOperations,
};
use anyhow::Result;

pub async fn handle(cmd: MomsCommands, ctx: &AccountingContext) -> Result<()> {
    match cmd {
        MomsCommands::Report { period, json } => report(&period, json, ctx).await,
        MomsCommands::Settle { period } => settle(&period, ctx).await,
    }
}

async fn report(period: &str, json: bool, ctx: &AccountingContext) -> Result<()> {
    let report = moms_report(ctx, period).await?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{}", render_moms_report(&report));
    }
    Ok(())
}

async fn settle(period: &str, ctx: &AccountingContext) -> Result<()> {
    let resolved = resolve_moms_period(ctx, period).await?;
    let (draft, _) = ctx.settle_moms(resolved.range).await?;
    println!("{}", render_settlement_draft(&draft));
    Ok(())
}
