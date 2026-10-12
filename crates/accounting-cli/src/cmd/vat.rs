use crate::commands::VatCommands;
use crate::error::CliResult;
use crate::output_reports::print_moms;
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_api::MomsdeklarationDto;
use accounting_domain::reports::DateRange;
use accounting_service::{AccountingContext, AccountingOperations};

pub async fn handle(cmd: VatCommands, ctx: &AccountingContext, fmt: OutputFormat) -> CliResult<()> {
    let VatCommands::Report { start, end } = cmd;
    let declaration = ctx.momsdeklaration(DateRange::new(start, end)?).await?;
    let dto = MomsdeklarationDto::from(&declaration);
    let out = Rendered::new(declaration, dto, |out, d| print_moms(out, d));
    emit_stdout(fmt, &out)
}
