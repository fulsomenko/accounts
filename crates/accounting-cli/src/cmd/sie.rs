use crate::commands::SieCommands;
use crate::resolve::resolve_fiscal_year;
use accounting_service::{AccountingContext, AccountingOperations, ImportSummary};
use anyhow::{Context, Result};
use std::path::Path;

pub async fn handle(cmd: SieCommands, ctx: &AccountingContext) -> Result<()> {
    match cmd {
        SieCommands::Export { year, output } => {
            let fy = resolve_fiscal_year(ctx, year).await?;
            let bytes = ctx.export_sie4(fy.id()).await?;
            std::fs::write(&output, &bytes)
                .with_context(|| format!("writing {}", output.display()))?;
            println!(
                "Exported SIE 4E for {}..{} to {} ({} bytes)",
                fy.start(),
                fy.end(),
                output.display(),
                bytes.len()
            );
            Ok(())
        }
        SieCommands::Import { file } => import(&file, ctx).await,
    }
}

async fn import(file: &Path, ctx: &AccountingContext) -> Result<()> {
    let bytes = std::fs::read(file).with_context(|| format!("reading {}", file.display()))?;
    let (summary, _) = ctx.import_sie4(&bytes).await?;
    println!("{}", describe(&summary));
    for warning in &summary.warnings {
        eprintln!("warning: {warning}");
    }
    Ok(())
}

fn describe(summary: &ImportSummary) -> String {
    let range = match (
        summary.posted_imported.first(),
        summary.posted_imported.last(),
    ) {
        (Some(first), Some(last)) => format!(" ({first}-{last})"),
        _ => String::new(),
    };
    format!(
        "Imported {} posted vouchers{range}, {} drafts, {} new accounts",
        summary.posted_imported.len(),
        summary.drafts_created,
        summary.accounts_created.len()
    )
}
