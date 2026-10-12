use crate::error::{CliError, CliResult};
use crate::output;
use crate::output_dto::DeletedResponse;
use crate::parse::{parse_date, parse_line};
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_api::{DraftVoucherDto, PostedVoucherDto};
use accounting_domain::voucher::VoucherLine;
use accounting_domain::{SeriesCode, VoucherId};
use accounting_service::{AccountingOperations, NewDraft};
use chrono::NaiveDate;

#[derive(clap::Args, Debug)]
pub struct VoucherInput {
    #[arg(long, value_parser = parse_date)]
    pub date: NaiveDate,
    #[arg(long)]
    pub description: String,
    /// ACCOUNT:SIDE:AMOUNT[:VATCODE], e.g. 1930:d:1000 or 3001:c:10000:out25
    #[arg(long = "line", required = true, value_parser = parse_line)]
    pub lines: Vec<VoucherLine>,
    /// Series; default: the company's default series
    #[arg(long)]
    pub series: Option<String>,
    /// Reference to a source document (underlag); repeatable. `--reference` is the hidden legacy name
    #[arg(long = "underlag", alias = "reference")]
    pub underlag: Vec<String>,
}

impl VoucherInput {
    pub fn to_new_draft(&self) -> CliResult<NewDraft> {
        let series = match &self.series {
            Some(s) => Some(
                SeriesCode::new(s)
                    .map_err(|e| CliError::invalid_input(format!("Invalid --series: {e}")))?,
            ),
            None => None,
        };
        Ok(NewDraft {
            series,
            date: self.date,
            description: self.description.clone(),
            lines: self.lines.clone(),
            underlag: self.underlag.clone(),
        })
    }
}

pub async fn create_and_maybe_post(
    ops: &impl AccountingOperations,
    input: VoucherInput,
    draft_only: bool,
    fmt: OutputFormat,
) -> CliResult<()> {
    let (draft, _) = ops.create_draft(input.to_new_draft()?).await?;
    if draft_only {
        return emit_draft(fmt, draft);
    }
    match ops.post_draft(draft.id).await {
        Ok((posted, _)) => {
            let dto = PostedVoucherDto::from(&posted);
            emit_stdout(
                fmt,
                &Rendered::new(posted, dto, |out, v| output::print_posted_summary(out, v)),
            )
        }
        Err(post_error) => {
            ops.delete_draft(draft.id).await?;
            Err(post_error.into())
        }
    }
}

pub fn emit_draft(
    fmt: OutputFormat,
    draft: accounting_domain::voucher::DraftVoucher,
) -> CliResult<()> {
    let dto = DraftVoucherDto::from(&draft);
    let out = Rendered::new(draft, dto, |out, d| output::print_draft_summary(out, d));
    emit_stdout(fmt, &out)
}

pub async fn draft_update(
    ops: &impl AccountingOperations,
    id: VoucherId,
    input: VoucherInput,
    fmt: OutputFormat,
) -> CliResult<()> {
    let (draft, _) = ops.update_draft(id, input.to_new_draft()?).await?;
    emit_draft(fmt, draft)
}

pub async fn draft_delete(
    ops: &impl AccountingOperations,
    id: VoucherId,
    fmt: OutputFormat,
) -> CliResult<()> {
    ops.delete_draft(id).await?;
    let text = format!("Deleted draft {id}");
    let response = DeletedResponse {
        deleted: id.to_string(),
    };
    emit_stdout(fmt, &Rendered::line(response, text))
}
