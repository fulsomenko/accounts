mod accounts_view;
mod app;
mod draft_convert;
mod draw;
mod keymap;
mod list_panel;
mod status_line;
mod views;
mod voucher_form;
mod voucher_form_view;
mod voucher_view;

pub use app::App;

use accounting_service::{default_registry, open_context, AccountingContext};
use std::sync::Arc;

/// Opens `locator` through the default registry and runs the TUI as `actor`.
pub async fn run(locator: &str, actor: &str) -> anyhow::Result<()> {
    let context = open_context(locator, &default_registry()).await?;
    run_with_context(Arc::new(context.with_actor(actor))).await
}

/// Runs the TUI over an already-open context.
pub async fn run_with_context(ctx: Arc<AccountingContext>) -> anyhow::Result<()> {
    let mut app = App::new(ctx).await;
    app::terminal::run_loop(&mut app).await
}

/// Legacy entry kept until the CLI switches to `run_with_context`.
pub async fn run_with_service<S: accounting_persistence::StorageProvider>(
    _svc: accounting_service::AccountingService<S>,
) -> anyhow::Result<()> {
    anyhow::bail!(
        "the legacy JSON store is no longer supported by the TUI; open a .sqlite file with accounting-tui --data <file>.sqlite"
    )
}
