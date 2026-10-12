use crate::error::{not_found, AppError};
use crate::extract::{AppJson, AppPath};
use crate::state::AppState;
use accounting_api::{
    DeleteDraftRequest, DraftVoucherDto, PostDraftRequest, PostedVoucherDto, SaveDraftRequest,
};
use accounting_core::AccountingError;
use accounting_domain::voucher::DraftVoucher;
use accounting_domain::{AuditEvent, VoucherId};
use accounting_service::AccountingOperations;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use uuid::Uuid;

async fn list_drafts(
    State(state): State<AppState>,
) -> Result<Json<Vec<DraftVoucherDto>>, AppError> {
    let drafts = state.backend().list_drafts().await?;
    Ok(Json(drafts.iter().map(DraftVoucherDto::from).collect()))
}

async fn get_draft(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
) -> Result<Json<DraftVoucherDto>, AppError> {
    let draft = state.backend().get_draft(VoucherId::from(id)).await?;
    draft
        .map(|d| Json(DraftVoucherDto::from(&d)))
        .ok_or_else(|| not_found("draft", id))
}

async fn save_draft(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
    AppJson(req): AppJson<SaveDraftRequest>,
) -> Result<Json<DraftVoucherDto>, AppError> {
    if req.draft.id != id {
        return Err(AccountingError::InvalidInput {
            message: format!("path id {id} does not match draft id {}", req.draft.id),
        }
        .into());
    }
    let draft = DraftVoucher::try_from(req.draft)?;
    let dto = DraftVoucherDto::from(&draft);
    let event = AuditEvent::try_from(req.audit)?;
    state.backend().save_draft(draft, event).await?;
    Ok(Json(dto))
}

async fn delete_draft(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
    AppJson(req): AppJson<DeleteDraftRequest>,
) -> Result<StatusCode, AppError> {
    let event = AuditEvent::try_from(req.audit)?;
    state
        .backend()
        .delete_draft(VoucherId::from(id), event)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn post_stored_draft(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
    AppJson(req): AppJson<PostDraftRequest>,
) -> Result<(StatusCode, Json<PostedVoucherDto>), AppError> {
    let (posted, _) = state
        .ops_as(&req.posted_by)
        .post_draft(VoucherId::from(id))
        .await?;
    Ok((StatusCode::CREATED, Json(PostedVoucherDto::from(&posted))))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/drafts", get(list_drafts))
        .route("/v1/drafts/{id}", get(get_draft).put(save_draft))
        .route("/v1/drafts/{id}/delete", post(delete_draft))
        .route("/v1/drafts/{id}/post", post(post_stored_draft))
}
