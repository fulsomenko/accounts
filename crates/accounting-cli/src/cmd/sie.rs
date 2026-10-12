use crate::commands::SieCommands;
use crate::resolve::resolve_fiscal_year;
use accounting_service::{AccountingContext, AccountingOperations};
use anyhow::{Context, Result};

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
    }
}
