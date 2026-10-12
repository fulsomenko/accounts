use accounting_api::{error_code, ApiError, ErrorCode};
use accounting_core::AccountingError;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

pub struct AppError(pub ApiError);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.0.code.http_status())
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (status, Json(self.0)).into_response()
    }
}

impl From<ApiError> for AppError {
    fn from(e: ApiError) -> Self {
        AppError(e)
    }
}

impl From<AccountingError> for AppError {
    fn from(e: AccountingError) -> Self {
        log_if_server_fault(&e);
        AppError(ApiError::from(&e))
    }
}

fn log_if_server_fault(e: &AccountingError) {
    if !error_code(e).is_client_error() {
        tracing::error!(error = %e, "request failed with a server fault");
    }
}

pub fn not_found(entity: &str, id: impl std::fmt::Display) -> AppError {
    AppError(ApiError::new(
        ErrorCode::NotFound,
        format!("{entity} {id} not found"),
    ))
}
