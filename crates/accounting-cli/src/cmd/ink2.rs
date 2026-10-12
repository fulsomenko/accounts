use crate::commands::{Ink2Commands, JaNej};
use accounting_domain::sru::{BlankettPeriod, Ink2sAdjustments, Ink2sAnswers};
use accounting_service::{AccountingContext, AccountingOperations, Ink2Request, SruFiles};
use anyhow::{anyhow, Context, Result};
use std::path::Path;

pub async fn handle(cmd: Ink2Commands, ctx: &AccountingContext) -> Result<()> {
    let req = build_request(&cmd)?;
    let Ink2Commands::Export { year, output, .. } = cmd;
    let fy = year.resolve(ctx).await?;
    let files = ctx.export_ink2(fy.id(), req).await?;
    write_outputs(&output, &files)?;
    println!(
        "Wrote INFO.SRU and BLANKETTER.SRU for {}..{} (blankett period {}) to {}",
        fy.start(),
        fy.end(),
        BlankettPeriod::from_year_end(fy.end()),
        output.display()
    );
    Ok(())
}

fn build_request(cmd: &Ink2Commands) -> Result<Ink2Request> {
    let Ink2Commands::Export {
        postnr,
        postort,
        adress,
        uppdragstagare,
        revision,
        adjust,
        ..
    } = cmd;
    Ok(Ink2Request {
        sender_postnr: postnr.clone(),
        sender_postort: postort.clone(),
        sender_adress: adress.clone(),
        answers: Ink2sAnswers {
            uppdragstagare_bitratt: *uppdragstagare == JaNej::Ja,
            reviderad: *revision == JaNej::Ja,
        },
        adjustments: parse_adjustments(adjust)?,
    })
}

fn write_outputs(output: &Path, files: &SruFiles) -> Result<()> {
    std::fs::create_dir_all(output).with_context(|| format!("creating {}", output.display()))?;
    write_file(&output.join("INFO.SRU"), &files.info)?;
    write_file(&output.join("BLANKETTER.SRU"), &files.blanketter)
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    std::fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))
}

fn parse_adjustments(raw: &[String]) -> Result<Ink2sAdjustments> {
    let mut map = std::collections::BTreeMap::new();
    for item in raw {
        let (field, amount) = item.split_once('=').ok_or_else(|| invalid_adjust(item))?;
        let code = field
            .trim()
            .parse::<u16>()
            .map_err(|_| invalid_adjust(item))?;
        let value = amount
            .trim()
            .parse::<i64>()
            .map_err(|_| invalid_adjust(item))?;
        map.insert(code, value);
    }
    Ok(Ink2sAdjustments(map))
}

fn invalid_adjust(raw: &str) -> anyhow::Error {
    anyhow!("invalid --adjust {raw:?}: expected FIELD=AMOUNT")
}
