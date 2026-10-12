use crate::state::AppState;
use axum::Router;

pub mod accounts;
pub mod audit;
pub mod convert;
pub mod drafts;
pub mod fiscal_years;
pub mod reports;
pub mod settings;
pub mod vouchers;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(accounts::router())
        .merge(settings::router())
        .merge(fiscal_years::router())
        .merge(drafts::router())
        .merge(vouchers::router())
        .merge(reports::router())
        .merge(audit::router())
}
