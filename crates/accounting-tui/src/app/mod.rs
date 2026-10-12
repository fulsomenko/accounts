mod actions;
mod handlers;
mod load;
mod refresh;
pub(crate) mod state;
pub(crate) mod terminal;
mod view_keys;

use crate::status_line::StatusLine;
use accounting_domain::chart::Account;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::{AccountNumber, Amount};
use accounting_service::AccountingContext;
use crossterm::event::KeyEvent;
use ratatui::Frame;
use state::{AppData, Lists, ViewMode};
use std::sync::Arc;

/// The terminal UI state machine over an `AccountingContext`.
pub struct App {
    ctx: Arc<AccountingContext>,
    pub(crate) data: AppData,
    pub(crate) mode: ViewMode,
    pub(crate) lists: Lists,
    pub(crate) status: StatusLine,
    viewport_height: usize,
    pub(crate) help_open: bool,
    should_quit: bool,
}

impl App {
    /// Loads accounts, balances, drafts and posted vouchers. A failed load
    /// becomes a status-line error; it never aborts and never yields silent empties.
    pub async fn new(ctx: Arc<AccountingContext>) -> Self {
        let mut app = Self {
            ctx,
            data: AppData::default(),
            mode: ViewMode::ChartOfAccounts,
            lists: Lists::default(),
            status: StatusLine::default(),
            viewport_height: 20,
            help_open: false,
            should_quit: false,
        };
        app.load_everything().await;
        app
    }

    /// Handles one key press: clears a shown error, then dispatches by view.
    pub async fn handle_key(&mut self, key: KeyEvent) {
        self.status.on_key();
        self.dispatch_key(key).await;
    }

    /// Expires a success message; returns true when a redraw is needed.
    pub fn tick(&mut self) -> bool {
        self.status.tick()
    }

    pub fn render(&self, f: &mut Frame) {
        crate::draw::draw_ui(f, self);
    }

    pub fn set_viewport_height(&mut self, rows: u16) {
        self.viewport_height = rows.saturating_sub(5) as usize;
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    pub fn status_message(&self) -> Option<&str> {
        self.status.message()
    }

    pub fn accounts(&self) -> &[Account] {
        &self.data.accounts
    }

    pub fn drafts(&self) -> &[DraftVoucher] {
        &self.data.drafts
    }

    pub fn posted(&self) -> &[PostedVoucher] {
        &self.data.posted
    }

    /// Balance shown in the accounts view; `Amount::ZERO` when balances are not loaded.
    pub fn balance_of(&self, account: AccountNumber) -> Amount {
        self.data
            .balances
            .as_ref()
            .map_or(Amount::ZERO, |b| b.get(account))
    }

    pub fn is_editing(&self) -> bool {
        matches!(self.mode, ViewMode::VoucherEdit(_))
    }
}
