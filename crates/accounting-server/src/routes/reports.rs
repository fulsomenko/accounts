use super::convert::date_range;
use crate::error::AppError;
use crate::extract::AppQuery;
use crate::state::AppState;
use accounting_api::{
    AsOfQuery, BalancesDto, BalansrakningDto, GrundbokDto, HuvudbokDto, HuvudbokQuery,
    MomsdeklarationDto, PostedVoucherDto, RangeQuery, ResultatrakningDto, SaldobalansDto,
    VerifikationslistaQuery, YearQuery,
};
use accounting_domain::{AccountNumber, FiscalYearId, SeriesCode};
use accounting_service::AccountingOperations;
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

type Reply<T> = Result<Json<T>, AppError>;

async fn balances(
    State(s): State<AppState>,
    AppQuery(q): AppQuery<AsOfQuery>,
) -> Reply<BalancesDto> {
    let balances = s.ctx.account_balances(q.as_of).await?;
    Ok(Json(BalancesDto::from(&balances)))
}

async fn saldobalans(
    State(s): State<AppState>,
    AppQuery(q): AppQuery<YearQuery>,
) -> Reply<SaldobalansDto> {
    let saldo = s
        .ctx
        .saldobalans(FiscalYearId::from(q.fiscal_year_id))
        .await?;
    Ok(Json(SaldobalansDto::from(&saldo)))
}

async fn huvudbok(
    State(s): State<AppState>,
    AppQuery(q): AppQuery<HuvudbokQuery>,
) -> Reply<HuvudbokDto> {
    let range = date_range(q.from, q.to)?;
    let book = s
        .ctx
        .huvudbok(AccountNumber::new(q.account)?, range)
        .await?;
    Ok(Json(HuvudbokDto::from(&book)))
}

async fn grundbok(
    State(s): State<AppState>,
    AppQuery(q): AppQuery<RangeQuery>,
) -> Reply<GrundbokDto> {
    let range = date_range(q.from, q.to)?;
    let vouchers = s.ctx.grundbok(range).await?;
    let refs: Vec<_> = vouchers.iter().collect();
    Ok(Json(GrundbokDto::new(&range, &refs)))
}

async fn verifikationslista(
    State(s): State<AppState>,
    AppQuery(q): AppQuery<VerifikationslistaQuery>,
) -> Reply<Vec<PostedVoucherDto>> {
    let series = q.series.as_deref().map(SeriesCode::new).transpose()?;
    let year = FiscalYearId::from(q.fiscal_year_id);
    let vouchers = s.ctx.verifikationslista(year, series).await?;
    Ok(Json(vouchers.iter().map(PostedVoucherDto::from).collect()))
}

async fn resultatrakning(
    State(s): State<AppState>,
    AppQuery(q): AppQuery<YearQuery>,
) -> Reply<ResultatrakningDto> {
    let rr = s
        .ctx
        .resultatrakning(FiscalYearId::from(q.fiscal_year_id))
        .await?;
    Ok(Json(ResultatrakningDto::from(&rr)))
}

async fn balansrakning(
    State(s): State<AppState>,
    AppQuery(q): AppQuery<AsOfQuery>,
) -> Reply<BalansrakningDto> {
    let br = s.ctx.balansrakning(q.as_of).await?;
    Ok(Json(BalansrakningDto::from(&br)))
}

async fn momsdeklaration(
    State(s): State<AppState>,
    AppQuery(q): AppQuery<RangeQuery>,
) -> Reply<MomsdeklarationDto> {
    let moms = s.ctx.momsdeklaration(date_range(q.from, q.to)?).await?;
    Ok(Json(MomsdeklarationDto::from(&moms)))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/reports/balances", get(balances))
        .route("/v1/reports/saldobalans", get(saldobalans))
        .route("/v1/reports/huvudbok", get(huvudbok))
        .route("/v1/reports/grundbok", get(grundbok))
        .route("/v1/reports/verifikationslista", get(verifikationslista))
        .route("/v1/reports/resultatrakning", get(resultatrakning))
        .route("/v1/reports/balansrakning", get(balansrakning))
        .route("/v1/reports/momsdeklaration", get(momsdeklaration))
}
