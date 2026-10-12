use accounting_domain::period::FiscalYear;
use accounting_service::AccountingOperations;
use chrono::{Datelike, NaiveDate};

use crate::error::{CliError, CliResult};
use crate::parse::parse_date;

/// The fiscal year whose end date falls in `calendar_year`.
pub async fn resolve_fiscal_year(
    ops: &impl AccountingOperations,
    calendar_year: i32,
) -> CliResult<FiscalYear> {
    ops.list_fiscal_years()
        .await?
        .into_iter()
        .find(|y| y.end().year() == calendar_year)
        .ok_or(CliError::NoFiscalYear { calendar_year })
}

/// `None`: the year containing `today`. `YYYY`: the year ending in it.
/// `YYYY-MM-DD`: the year containing that date.
pub async fn resolve_year_spec(
    ops: &impl AccountingOperations,
    today: NaiveDate,
    spec: Option<&str>,
) -> CliResult<FiscalYear> {
    match spec {
        None => Ok(ops.fiscal_year_containing(today).await?),
        Some(s) if s.contains('-') => {
            let date = parse_date(s).map_err(CliError::invalid_input)?;
            Ok(ops.fiscal_year_containing(date).await?)
        }
        Some(s) => {
            let year: i32 = s.parse().map_err(|_| {
                CliError::invalid_input(format!(
                    "Invalid --year '{s}': expected YYYY or YYYY-MM-DD"
                ))
            })?;
            resolve_fiscal_year(ops, year).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accounting_domain::settings::VatPeriod;
    use accounting_domain::{OrgNumber, SeriesCode};
    use accounting_service::{default_registry, open_context, InitCompany};

    async fn ctx() -> accounting_service::AccountingContext {
        let ctx = open_context("memory:", &default_registry()).await.unwrap();
        ctx.initialize(InitCompany {
            name: "Test AB".into(),
            org_number: OrgNumber::parse("556677-8899").unwrap(),
            vat_period: Some(VatPeriod::Quarterly),
            default_series: SeriesCode::new("A").unwrap(),
            first_year_start: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            first_year_end: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        })
        .await
        .unwrap();
        ctx
    }

    #[tokio::test]
    async fn test_resolve_fiscal_year_by_end_calendar_year() {
        let ctx = ctx().await;
        assert_eq!(
            resolve_fiscal_year(&ctx, 2026).await.unwrap().end().year(),
            2026
        );
        let err = resolve_fiscal_year(&ctx, 2030).await.unwrap_err();
        assert!(err.to_string().contains("no fiscal year ends in 2030"));
    }

    #[tokio::test]
    async fn test_resolve_year_spec_date_picks_containing_year() {
        let ctx = ctx().await;
        let today = NaiveDate::from_ymd_opt(2026, 5, 5).unwrap();
        let year = resolve_year_spec(&ctx, today, Some("2026-07-01"))
            .await
            .unwrap();
        assert!(year.contains(NaiveDate::from_ymd_opt(2026, 7, 1).unwrap()));
    }

    #[tokio::test]
    async fn test_resolve_year_spec_none_uses_today() {
        let ctx = ctx().await;
        let today = NaiveDate::from_ymd_opt(2026, 5, 5).unwrap();
        let year = resolve_year_spec(&ctx, today, None).await.unwrap();
        assert!(year.contains(today));
        assert!(resolve_year_spec(&ctx, today, Some("abc")).await.is_err());
    }
}
