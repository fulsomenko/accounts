use crate::commands::K2Commands;
use accounting_domain::k2::{nettoomsattning_varierar, render_markdown, K2Document, K2Input};
use accounting_service::{AccountingContext, AccountingOperations};
use anyhow::{Context, Result};
use std::path::Path;

pub async fn handle(cmd: K2Commands, ctx: &AccountingContext) -> Result<()> {
    let K2Commands::Render {
        year,
        output,
        verksamhet,
        handelser,
        anstallda,
        anstallda_foregaende,
        utdelning,
        styrelse,
    } = cmd;
    let input = K2Input {
        allmant_om_verksamheten: read_text(&verksamhet)?,
        vasentliga_handelser: read_text(&handelser)?,
        medelantal_anstallda: anstallda,
        medelantal_anstallda_foregaende: anstallda_foregaende,
        utdelning,
        styrelse,
    };
    let fy = year.resolve(ctx).await?;
    let doc = ctx.k2_document(fy.id(), input).await?;
    std::fs::write(&output, render_markdown(&doc))
        .with_context(|| format!("writing {}", output.display()))?;
    println!("Wrote årsredovisning to {}", output.display());
    warn_variance(&doc);
    Ok(())
}

fn warn_variance(doc: &K2Document) {
    for (newer, older) in nettoomsattning_varierar(&doc.flerarsoversikt) {
        eprintln!(
            "Warning: nettoomsättning varies more than 30 % between {older} and {newer}; comment on it in --handelser (BFNAR 2016:10, 5.5)"
        );
    }
}

fn read_text(path: &Path) -> Result<String> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(text.trim_end().to_string())
}
