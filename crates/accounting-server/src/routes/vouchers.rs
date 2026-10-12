use super::convert::posted_filter_from_query;
use crate::error::{not_found, AppError};
use crate::extract::{AppJson, AppPath, AppQuery};
use crate::state::AppState;
use accounting_api::{PostVoucherRequest, PostedVoucherDto, StornoRequest, VoucherQuery};
use accounting_domain::voucher::DraftVoucher;
use accounting_domain::VoucherId;
use accounting_service::AccountingOperations;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use uuid::Uuid;

async fn list_posted(
    State(state): State<AppState>,
    AppQuery(query): AppQuery<VoucherQuery>,
) -> Result<Json<Vec<PostedVoucherDto>>, AppError> {
    let filter = posted_filter_from_query(query)?;
    let posted = state.backend().list_posted(&filter).await?;
    Ok(Json(posted.iter().map(PostedVoucherDto::from).collect()))
}

async fn get_posted(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
) -> Result<Json<PostedVoucherDto>, AppError> {
    let posted = state.backend().get_posted(VoucherId::from(id)).await?;
    posted
        .map(|p| Json(PostedVoucherDto::from(&p)))
        .ok_or_else(|| not_found("voucher", id))
}

async fn post_voucher(
    State(state): State<AppState>,
    AppJson(req): AppJson<PostVoucherRequest>,
) -> Result<(StatusCode, Json<PostedVoucherDto>), AppError> {
    let PostVoucherRequest { draft, meta } = req;
    let draft = DraftVoucher::try_from(draft)?;
    let meta = state.posting_meta(&meta.posted_by);
    let posted = state.backend().post_voucher(draft, meta).await?;
    Ok((StatusCode::CREATED, Json(PostedVoucherDto::from(&posted))))
}

async fn storno(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
    AppJson(req): AppJson<StornoRequest>,
) -> Result<(StatusCode, Json<PostedVoucherDto>), AppError> {
    let (posted, _) = state
        .ops_as(&req.posted_by)
        .storno(VoucherId::from(id), req.date)
        .await?;
    Ok((StatusCode::CREATED, Json(PostedVoucherDto::from(&posted))))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/vouchers", get(list_posted).post(post_voucher))
        .route("/v1/vouchers/{id}", get(get_posted))
        .route("/v1/vouchers/{id}/storno", post(storno))
}
