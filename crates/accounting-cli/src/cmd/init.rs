use crate::commands::InitArgs;
use crate::parse::parse_date;
use accounting_domain::{OrgNumber, SeriesCode};
use accounting_service::{AccountingOperations, InitCompany};
use anyhow::{Context, Result};

pub async fn handle(args: InitArgs, ops: &impl AccountingOperations) -> Result<()> {
    let input = InitCompany {
        name: args.company.clone(),
        org_number: OrgNumber::parse(&args.org_number).context("Invalid --org-number")?,
        vat_period: args.vat_period.to_setting(),
        default_series: SeriesCode::new(&args.series).context("Invalid --series")?,
        first_year_start: parse_date(&args.year_start)?,
        first_year_end: parse_date(&args.year_end)?,
    };
    ops.initialize(input).await?;
    println!(
        "Initialized {} with fiscal year {} - {}",
        args.company, args.year_start, args.year_end
    );
    Ok(())
}
