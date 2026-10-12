use crate::commands::K2Commands;
use crate::error::{CliError, CliResult};
use crate::output_dto::{WrittenFile, WrittenFiles};
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_domain::k2::{nettoomsattning_varierar, render_markdown, K2Document, K2Input};
use accounting_service::{AccountingContext, AccountingOperations};
use std::path::Path;

pub async fn handle(cmd: K2Commands, ctx: &AccountingContext, fmt: OutputFormat) -> CliResult<()> {
    let input = build_input(&cmd)?;
    let K2Commands::Render { year, output, .. } = cmd;
    let fy = year.resolve(ctx).await?;
    let doc = ctx.k2_document(fy.id(), input).await?;
    let files = write_markdown(&output, &render_markdown(&doc))?;
    let text = format!("Wrote årsredovisning to {}", output.display());
    emit_stdout(fmt, &Rendered::line(files, text))?;
    warn_variance(&doc);
    Ok(())
}

fn build_input(cmd: &K2Commands) -> CliResult<K2Input> {
    let K2Commands::Render {
        verksamhet,
        handelser,
        anstallda,
        anstallda_foregaende,
        utdelning,
        styrelse,
        ..
    } = cmd;
    Ok(K2Input {
        allmant_om_verksamheten: read_text(verksamhet)?,
        vasentliga_handelser: read_text(handelser)?,
        medelantal_anstallda: *anstallda,
        medelantal_anstallda_foregaende: *anstallda_foregaende,
        utdelning: *utdelning,
        styrelse: styrelse.clone(),
    })
}

fn write_markdown(output: &Path, markdown: &str) -> CliResult<WrittenFiles> {
    std::fs::write(output, markdown).map_err(|source| CliError::WriteFile {
        path: output.to_path_buf(),
        source,
    })?;
    let file = WrittenFile {
        path: output.display().to_string(),
        bytes: markdown.len() as u64,
    };
    Ok(WrittenFiles { files: vec![file] })
}

fn warn_variance(doc: &K2Document) {
    for (newer, older) in nettoomsattning_varierar(&doc.flerarsoversikt) {
        eprintln!(
            "Warning: nettoomsättning varies more than 30 % between {older} and {newer}; comment on it in --handelser (BFNAR 2016:10, 5.5)"
        );
    }
}

fn read_text(path: &Path) -> CliResult<String> {
    let text = std::fs::read_to_string(path).map_err(|source| CliError::ReadFile {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(text.trim_end().to_string())
}
