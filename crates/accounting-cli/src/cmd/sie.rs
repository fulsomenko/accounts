use crate::commands::SieCommands;
use crate::error::{CliError, CliResult};
use crate::output_dto::{WrittenFile, WrittenFiles};
use crate::render::{emit_stdout, OutputFormat, Render, Rendered};
use crate::resolve::resolve_fiscal_year;
use accounting_service::{AccountingContext, AccountingOperations, ImportSummary};
use std::io::{self, Write};
use std::path::Path;

pub async fn handle(cmd: SieCommands, ctx: &AccountingContext, fmt: OutputFormat) -> CliResult<()> {
    match cmd {
        SieCommands::Export { year, output } => export(ctx, year, &output, fmt).await,
        SieCommands::Import { file } => import(&file, ctx, fmt).await,
    }
}

async fn export(
    ctx: &AccountingContext,
    year: i32,
    output: &Path,
    fmt: OutputFormat,
) -> CliResult<()> {
    let fy = resolve_fiscal_year(ctx, year).await?;
    let bytes = ctx.export_sie4(fy.id()).await?;
    std::fs::write(output, &bytes).map_err(|source| CliError::WriteFile {
        path: output.to_path_buf(),
        source,
    })?;
    let text = format!(
        "Exported SIE 4E for {}..{} to {} ({} bytes)",
        fy.start(),
        fy.end(),
        output.display(),
        bytes.len()
    );
    let files = WrittenFiles {
        files: vec![WrittenFile {
            path: output.display().to_string(),
            bytes: bytes.len() as u64,
        }],
    };
    emit_stdout(fmt, &Rendered::line(files, text))
}

async fn import(file: &Path, ctx: &AccountingContext, fmt: OutputFormat) -> CliResult<()> {
    let bytes = std::fs::read(file).map_err(|source| CliError::ReadFile {
        path: file.to_path_buf(),
        source,
    })?;
    let (summary, _) = ctx.import_sie4(&bytes).await?;
    emit_stdout(fmt, &summary)?;
    for warning in &summary.warnings {
        eprintln!("warning: {warning}");
    }
    Ok(())
}

impl Render for ImportSummary {
    fn render_table(&self, out: &mut dyn Write) -> io::Result<()> {
        writeln!(out, "{}", describe(self))
    }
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
