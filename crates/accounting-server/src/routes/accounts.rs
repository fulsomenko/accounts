use crate::error::{not_found, AppError};
use crate::extract::{AppJson, AppPath};
use crate::state::AppState;
use accounting_api::{
    AccountDto, CreateAccountRequest, SeedChartRequest, SeedChartResponse, SetAccountActiveRequest,
};
use accounting_domain::chart::Account;
use accounting_domain::{AccountNumber, AuditEvent};
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};

async fn list_accounts(State(state): State<AppState>) -> Result<Json<Vec<AccountDto>>, AppError> {
    let accounts = state.backend().list_accounts().await?;
    Ok(Json(accounts.iter().map(AccountDto::from).collect()))
}

async fn get_account(
    State(state): State<AppState>,
    AppPath(number): AppPath<u16>,
) -> Result<Json<AccountDto>, AppError> {
    let account = state
        .backend()
        .get_account(AccountNumber::new(number)?)
        .await?;
    account
        .map(|a| Json(AccountDto::from(&a)))
        .ok_or_else(|| not_found("account", number))
}

async fn create_account(
    State(state): State<AppState>,
    AppJson(req): AppJson<CreateAccountRequest>,
) -> Result<(StatusCode, Json<AccountDto>), AppError> {
    let account = Account::try_from(req.account)?;
    let dto = AccountDto::from(&account);
    state
        .backend()
        .create_account(account, AuditEvent::try_from(req.audit)?)
        .await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

async fn seed_chart(
    State(state): State<AppState>,
    AppJson(req): AppJson<SeedChartRequest>,
) -> Result<(StatusCode, Json<SeedChartResponse>), AppError> {
    let accounts = req
        .accounts
        .into_iter()
        .map(Account::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    let event = AuditEvent::try_from(req.audit)?;
    let written = state.backend().seed_chart(accounts, event).await?;
    Ok((StatusCode::CREATED, Json(SeedChartResponse { written })))
}

async fn set_account_active(
    State(state): State<AppState>,
    AppPath(number): AppPath<u16>,
    AppJson(req): AppJson<SetAccountActiveRequest>,
) -> Result<StatusCode, AppError> {
    let event = AuditEvent::try_from(req.audit)?;
    let number = AccountNumber::new(number)?;
    state
        .backend()
        .set_account_active(number, req.active, event)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/accounts", get(list_accounts).post(create_account))
        .route("/v1/accounts/{number}", get(get_account))
        .route("/v1/accounts/seed", post(seed_chart))
        .route("/v1/accounts/{number}/active", put(set_account_active))
}
