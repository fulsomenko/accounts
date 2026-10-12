use super::convert::audit_filter_from_query;
use crate::error::AppError;
use crate::extract::AppQuery;
use crate::state::AppState;
use accounting_api::{AuditEventDto, AuditQuery};
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

async fn list_audit(
    State(state): State<AppState>,
    AppQuery(query): AppQuery<AuditQuery>,
) -> Result<Json<Vec<AuditEventDto>>, AppError> {
    let filter = audit_filter_from_query(query);
    let events = state.backend().list_audit(&filter).await?;
    Ok(Json(events.iter().map(AuditEventDto::from).collect()))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/v1/audit-events", get(list_audit))
}
