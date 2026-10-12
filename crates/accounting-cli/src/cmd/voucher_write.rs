use crate::parse::{parse_date, parse_line, parse_voucher_id};
use accounting_domain::SeriesCode;
use accounting_service::{AccountingOperations, NewDraft};
use anyhow::{Context, Result};

use crate::output;

#[derive(clap::Args, Debug)]
pub struct VoucherInput {
    #[arg(long)]
    pub date: String,
    #[arg(long)]
    pub description: String,
    /// ACCOUNT:SIDE:AMOUNT[:VATCODE], e.g. 1930:d:1000 or 3001:c:10000:out25
    #[arg(long = "line", required = true)]
    pub lines: Vec<String>,
    /// Series; default: the company's default series
    #[arg(long)]
    pub series: Option<String>,
    /// Reference to a source document (underlag); repeatable. `--reference` is the hidden legacy name
    #[arg(long = "underlag", alias = "reference")]
    pub underlag: Vec<String>,
}

impl VoucherInput {
    pub fn to_new_draft(&self) -> Result<NewDraft> {
        let series = match &self.series {
            Some(s) => Some(SeriesCode::new(s).context("Invalid --series")?),
            None => None,
        };
        let lines = self
            .lines
            .iter()
            .map(|raw| parse_line(raw))
            .collect::<Result<Vec<_>>>()?;
        Ok(NewDraft {
            series,
            date: parse_date(&self.date)?,
            description: self.description.clone(),
            lines,
            underlag: self.underlag.clone(),
        })
    }
}

pub async fn create_and_maybe_post(
    ops: &impl AccountingOperations,
    input: VoucherInput,
    draft_only: bool,
) -> Result<()> {
    let (draft, _) = ops.create_draft(input.to_new_draft()?).await?;
    if draft_only {
        output::print_draft_summary(&draft);
        return Ok(());
    }
    match ops.post_draft(draft.id).await {
        Ok((posted, _)) => {
            output::print_posted_summary(&posted);
            Ok(())
        }
        Err(post_error) => {
            ops.delete_draft(draft.id).await?;
            Err(post_error.into())
        }
    }
}

pub async fn draft_update(
    ops: &impl AccountingOperations,
    id: &str,
    input: VoucherInput,
) -> Result<()> {
    let (draft, _) = ops
        .update_draft(parse_voucher_id(id)?, input.to_new_draft()?)
        .await?;
    output::print_draft_summary(&draft);
    Ok(())
}

pub async fn draft_delete(ops: &impl AccountingOperations, id: &str) -> Result<()> {
    ops.delete_draft(parse_voucher_id(id)?).await?;
    println!("Deleted draft {id}");
    Ok(())
}
