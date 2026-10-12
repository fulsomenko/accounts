use crate::commands::{Ink2Commands, JaNej};
use crate::error::{CliError, CliResult};
use crate::output_dto::{WrittenFile, WrittenFiles};
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_domain::sru::{BlankettPeriod, Ink2sAdjustments, Ink2sAnswers};
use accounting_service::{AccountingContext, AccountingOperations, Ink2Request, SruFiles};
use std::path::Path;

pub async fn handle(
    cmd: Ink2Commands,
    ctx: &AccountingContext,
    fmt: OutputFormat,
) -> CliResult<()> {
    let req = build_request(&cmd);
    let Ink2Commands::Export { year, output, .. } = cmd;
    let fy = year.resolve(ctx).await?;
    let files = ctx.export_ink2(fy.id(), req).await?;
    let written = write_outputs(&output, &files)?;
    let text = format!(
        "Wrote INFO.SRU and BLANKETTER.SRU for {}..{} (blankett period {}) to {}",
        fy.start(),
        fy.end(),
        BlankettPeriod::from_year_end(fy.end()),
        output.display()
    );
    emit_stdout(fmt, &Rendered::line(written, text))
}

fn build_request(cmd: &Ink2Commands) -> Ink2Request {
    let Ink2Commands::Export {
        postnr,
        postort,
        adress,
        uppdragstagare,
        revision,
        adjust,
        ..
    } = cmd;
    Ink2Request {
        sender_postnr: postnr.clone(),
        sender_postort: postort.clone(),
        sender_adress: adress.clone(),
        answers: Ink2sAnswers {
            uppdragstagare_bitratt: *uppdragstagare == JaNej::Ja,
            reviderad: *revision == JaNej::Ja,
        },
        adjustments: Ink2sAdjustments(adjust.iter().copied().collect()),
    }
}

fn write_outputs(output: &Path, files: &SruFiles) -> CliResult<WrittenFiles> {
    std::fs::create_dir_all(output).map_err(|source| CliError::WriteFile {
        path: output.to_path_buf(),
        source,
    })?;
    Ok(WrittenFiles {
        files: vec![
            write_file(&output.join("INFO.SRU"), &files.info)?,
            write_file(&output.join("BLANKETTER.SRU"), &files.blanketter)?,
        ],
    })
}

fn write_file(path: &Path, bytes: &[u8]) -> CliResult<WrittenFile> {
    std::fs::write(path, bytes).map_err(|source| CliError::WriteFile {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(WrittenFile {
        path: path.display().to_string(),
        bytes: bytes.len() as u64,
    })
}
