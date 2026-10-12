use crate::error::{not_found, AppError};
use crate::extract::AppJson;
use crate::state::AppState;
use accounting_api::{SettingsDto, UpdateSettingsRequest};
use accounting_domain::{AuditEvent, CompanySettings};
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

async fn get_settings(State(state): State<AppState>) -> Result<Json<SettingsDto>, AppError> {
    let settings = state.backend().get_settings().await?;
    settings
        .map(|s| Json(SettingsDto::from(&s)))
        .ok_or_else(|| not_found("settings", "company"))
}

async fn put_settings(
    State(state): State<AppState>,
    AppJson(req): AppJson<UpdateSettingsRequest>,
) -> Result<Json<SettingsDto>, AppError> {
    let settings = CompanySettings::try_from(req.settings)?;
    let dto = SettingsDto::from(&settings);
    let event = AuditEvent::try_from(req.audit)?;
    state.backend().put_settings(settings, event).await?;
    Ok(Json(dto))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/v1/settings", get(get_settings).put(put_settings))
}
