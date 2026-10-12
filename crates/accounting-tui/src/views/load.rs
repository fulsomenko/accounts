use super::{
    BalansRakningViewModel, FiscalYearsViewModel, HuvudbokViewModel, LoadRequest, LoadedView,
    MomsViewModel, ResultatRakningViewModel, SaldobalansViewModel,
};
use accounting_core::{AccountingError, AccountingResult};
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::DateRange;
use accounting_domain::{AccountNumber, FiscalYearId};
use accounting_service::{AccountingContext, AccountingOperations};
use chrono::NaiveDate;

/// Runs one request against the context and builds the view model for it.
pub(crate) async fn execute_load(
    ctx: &AccountingContext,
    request: LoadRequest,
) -> AccountingResult<LoadedView> {
    match request {
        LoadRequest::Saldobalans(id) => saldobalans(ctx, id).await,
        LoadRequest::ResultatRakning(id) => resultatrakning(ctx, id).await,
        LoadRequest::BalansRakning(date) => balansrakning(ctx, date).await,
        LoadRequest::Moms(period) => moms(ctx, period).await,
        LoadRequest::Huvudbok { account, from, to } => huvudbok(ctx, account, from, to).await,
        LoadRequest::FiscalYears => fiscal_years(ctx).await,
    }
}

async fn year_of(ctx: &AccountingContext, id: FiscalYearId) -> AccountingResult<FiscalYear> {
    let years = ctx.list_fiscal_years().await?;
    years
        .into_iter()
        .find(|y| y.id() == id)
        .ok_or_else(|| AccountingError::NotFound {
            entity: "fiscal year".to_string(),
            id: id.to_string(),
        })
}

async fn saldobalans(ctx: &AccountingContext, id: FiscalYearId) -> AccountingResult<LoadedView> {
    let year = year_of(ctx, id).await?;
    let report = ctx.saldobalans(id).await?;
    Ok(LoadedView::Saldobalans(SaldobalansViewModel::from_report(
        &report, &year,
    )))
}

async fn resultatrakning(
    ctx: &AccountingContext,
    id: FiscalYearId,
) -> AccountingResult<LoadedView> {
    let year = year_of(ctx, id).await?;
    let report = ctx.resultatrakning(id).await?;
    Ok(LoadedView::ResultatRakning(
        ResultatRakningViewModel::from_report(&report, &year),
    ))
}

async fn balansrakning(ctx: &AccountingContext, date: NaiveDate) -> AccountingResult<LoadedView> {
    let report = ctx.balansrakning(date).await?;
    Ok(LoadedView::BalansRakning(
        BalansRakningViewModel::from_report(&report),
    ))
}

async fn moms(ctx: &AccountingContext, period: DateRange) -> AccountingResult<LoadedView> {
    let report = ctx.momsdeklaration(period).await?;
    Ok(LoadedView::Moms(MomsViewModel::from_report(&report)))
}

async fn huvudbok(
    ctx: &AccountingContext,
    number: AccountNumber,
    from: NaiveDate,
    to: NaiveDate,
) -> AccountingResult<LoadedView> {
    let range = DateRange::new(from, to).map_err(AccountingError::from)?;
    let report = ctx.huvudbok(number, range).await?;
    let account = ctx.get_account(number).await?;
    Ok(LoadedView::Huvudbok(HuvudbokViewModel::from_report(
        &report, &account,
    )))
}

async fn fiscal_years(ctx: &AccountingContext) -> AccountingResult<LoadedView> {
    let years = ctx.list_fiscal_years().await?;
    let settings = ctx.get_settings().await?;
    Ok(LoadedView::FiscalYears(FiscalYearsViewModel::from_years(
        &years, &settings,
    )))
}
