use super::state::ViewMode;
use super::App;
use crate::form::{handle_form_key, FormMode, FormOutcome, VoucherForm};
use crossterm::event::{KeyCode, KeyEvent};
use kanban_tui::events::should_quit;
use kanban_view::ListComponent;

pub(super) fn navigate(list: &mut ListComponent, down: bool, viewport: usize) {
    if down {
        list.navigate_down();
    } else {
        list.navigate_up();
    }
    list.ensure_selected_visible(list.get_adjusted_viewport_height(viewport));
}

fn nav_direction(code: KeyCode) -> Option<bool> {
    match code {
        KeyCode::Char('j') | KeyCode::Down => Some(true),
        KeyCode::Char('k') | KeyCode::Up => Some(false),
        _ => None,
    }
}

impl App {
    fn toggles_help(&self, key: &KeyEvent) -> bool {
        let typing_in_form =
            matches!(&self.mode, ViewMode::VoucherEdit(f) if f.mode == FormMode::Insert);
        key.code == KeyCode::Char('?') && !typing_in_form && !self.captures_input()
    }

    fn handle_help_key(&mut self, key: &KeyEvent) -> bool {
        if self.help_open {
            if matches!(key.code, KeyCode::Esc | KeyCode::Char('?')) {
                self.help_open = false;
            }
            return true;
        }
        if self.toggles_help(key) {
            self.help_open = true;
            return true;
        }
        false
    }

    pub(super) async fn dispatch_key(&mut self, key: KeyEvent) {
        if self.handle_help_key(&key) {
            return;
        }
        if self.is_editing() {
            self.on_form(key).await;
            return;
        }
        if self.captures_input() {
            self.on_view_key(key).await;
            return;
        }
        if should_quit(&key) {
            self.should_quit = true;
            return;
        }
        if self.on_tab_switch(key.code).await {
            return;
        }
        match &self.mode {
            ViewMode::ChartOfAccounts => self.on_accounts(key.code).await,
            ViewMode::Vouchers { .. } => self.on_vouchers(key.code).await,
            ViewMode::Huvudbok { .. } | ViewMode::Reports { .. } | ViewMode::FiscalYears { .. } => {
                self.on_view_key(key).await
            }
            ViewMode::VoucherEdit(_) => {}
        }
    }

    async fn on_tab_switch(&mut self, code: KeyCode) -> bool {
        match code {
            KeyCode::Char('1') => self.mode = ViewMode::ChartOfAccounts,
            KeyCode::Char('2') => self.open_vouchers(),
            KeyCode::Char('3') => self.open_reports().await,
            KeyCode::Char('4') => self.open_fiscal_years().await,
            _ => return false,
        }
        true
    }

    fn open_vouchers(&mut self) {
        if matches!(self.mode, ViewMode::Vouchers { .. }) {
            return;
        }
        self.mode = ViewMode::Vouchers { wip: None };
        self.lists.vouchers = ListComponent::new(false);
        self.sync_counts();
    }

    async fn on_accounts(&mut self, code: KeyCode) {
        let viewport = self.viewport_height;
        if let Some(down) = nav_direction(code) {
            navigate(&mut self.lists.accounts, down, viewport);
            return;
        }
        match code {
            KeyCode::Enter => self.open_huvudbok().await,
            KeyCode::Esc => self.should_quit = true,
            _ => {}
        }
    }

    async fn on_vouchers(&mut self, code: KeyCode) {
        let viewport = self.viewport_height;
        if let Some(down) = nav_direction(code) {
            navigate(&mut self.lists.vouchers, down, viewport);
            return;
        }
        match code {
            KeyCode::Char('n') => self.new_or_resume_form(),
            KeyCode::Enter | KeyCode::Char('e') => self.open_selected_voucher(),
            KeyCode::Char('P') => self.post_selected().await,
            KeyCode::Char('D') => self.delete_selected().await,
            KeyCode::Char('S') => self.storno_selected().await,
            KeyCode::Esc => self.mode = ViewMode::ChartOfAccounts,
            _ => {}
        }
    }

    pub(super) fn new_or_resume_form(&mut self) {
        let today = self.ctx.today();
        let wip = match &mut self.mode {
            ViewMode::Vouchers { wip } => wip.take(),
            _ => None,
        };
        self.mode = ViewMode::VoucherEdit(wip.unwrap_or_else(|| VoucherForm::new(today)));
    }

    async fn on_form(&mut self, key: KeyEvent) {
        let ViewMode::VoucherEdit(form) = &mut self.mode else {
            return;
        };
        match handle_form_key(form, key, &self.data.accounts) {
            FormOutcome::Stay => {}
            FormOutcome::SaveDraft => {
                let form = form.clone();
                self.save_draft(form).await;
            }
            FormOutcome::StashAsWip => {
                let form = form.clone();
                self.mode = ViewMode::Vouchers { wip: Some(form) };
                self.lists.vouchers = ListComponent::new(false);
                self.sync_counts();
            }
        }
    }
}
