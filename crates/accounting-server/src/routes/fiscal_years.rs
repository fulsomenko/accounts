use super::convert::close_request_from_dto;
use crate::error::{not_found, AppError};
use crate::extract::{AppJson, AppPath};
use crate::state::AppState;
use accounting_api::{CloseYearRequest, CreateFiscalYearRequest, FiscalYearDto, PostedVoucherDto};
use accounting_domain::period::FiscalYear;
use accounting_domain::{AuditEvent, FiscalYearId};
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use uuid::Uuid;

async fn list_fiscal_years(
    State(state): State<AppState>,
) -> Result<Json<Vec<FiscalYearDto>>, AppError> {
    let years = state.backend().list_fiscal_years().await?;
    Ok(Json(years.iter().map(FiscalYearDto::from).collect()))
}

async fn get_fiscal_year(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
) -> Result<Json<FiscalYearDto>, AppError> {
    let year = state
        .backend()
        .get_fiscal_year(FiscalYearId::from(id))
        .await?;
    year.map(|y| Json(FiscalYearDto::from(&y)))
        .ok_or_else(|| not_found("fiscal year", id))
}

async fn create_fiscal_year(
    State(state): State<AppState>,
    AppJson(req): AppJson<CreateFiscalYearRequest>,
) -> Result<(StatusCode, Json<FiscalYearDto>), AppError> {
    let dto = req.fiscal_year.clone();
    let event = AuditEvent::try_from(req.audit)?;
    let year = FiscalYear::from(req.fiscal_year);
    state.backend().create_fiscal_year(year, event).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

async fn close_year(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
    AppJson(req): AppJson<CloseYearRequest>,
) -> Result<Json<Vec<PostedVoucherDto>>, AppError> {
    let (request, posted_by) = close_request_from_dto(id, req)?;
    let posted = state
        .backend()
        .close_year(request, state.posting_meta(&posted_by))
        .await?;
    Ok(Json(posted.iter().map(PostedVoucherDto::from).collect()))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/fiscal-years",
            get(list_fiscal_years).post(create_fiscal_year),
        )
        .route("/v1/fiscal-years/{id}", get(get_fiscal_year))
        .route("/v1/fiscal-years/{id}/close", post(close_year))
}
