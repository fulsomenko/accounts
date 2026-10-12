use super::state::ViewMode;
use super::App;
use crate::keymap::ViewId;
use crate::views::{
    execute_load, reduce_fiscal_years, reduce_huvudbok, reduce_reports, LoadRequest, LoadedView,
    ViewAction,
};
use crossterm::event::KeyEvent;
use kanban_view::ListComponent;

impl App {
    /// True while a period popup owns the keyboard, so digits and `q` are typed instead of switching views.
    pub(super) fn captures_input(&self) -> bool {
        match &self.mode {
            ViewMode::Reports { state } => state.input.is_some(),
            ViewMode::Huvudbok { state } => state.input.is_some(),
            _ => false,
        }
    }

    pub(super) async fn on_view_key(&mut self, key: KeyEvent) {
        let action = match &mut self.mode {
            ViewMode::Reports { state } => reduce_reports(state, key),
            ViewMode::Huvudbok { state } => reduce_huvudbok(state, key),
            ViewMode::FiscalYears { state } => reduce_fiscal_years(state, key),
            _ => ViewAction::Unhandled,
        };
        self.run_action(action).await;
    }

    async fn run_action(&mut self, action: ViewAction) {
        match action {
            ViewAction::Load(request) => {
                self.lists.report = ListComponent::new(false);
                self.lists.huvudbok = ListComponent::new(false);
                self.load_request(Some(request)).await;
            }
            ViewAction::Scroll { down } => self.scroll_view(down),
            ViewAction::SwitchView(ViewId::Accounts) => self.mode = ViewMode::ChartOfAccounts,
            ViewAction::Error(message) => self.status.error(message),
            ViewAction::SwitchView(_)
            | ViewAction::None
            | ViewAction::Unhandled
            | ViewAction::OpenPeriodInput => {}
        }
    }

    fn scroll_view(&mut self, down: bool) {
        let viewport = self.viewport_height;
        let list = match self.mode {
            ViewMode::Huvudbok { .. } => &mut self.lists.huvudbok,
            _ => &mut self.lists.report,
        };
        super::handlers::navigate(list, down, viewport);
    }

    /// Executes `request` through the context and stores the result in the open view.
    pub(super) async fn load_request(&mut self, request: Option<LoadRequest>) {
        if let Some(request) = request {
            let result = execute_load(&self.ctx, request).await;
            let loaded = self.ok_or_status(result);
            self.store_loaded(loaded);
        }
        self.sync_counts();
    }

    fn store_loaded(&mut self, loaded: Option<LoadedView>) {
        match &mut self.mode {
            ViewMode::Reports { state } => state.loaded = loaded,
            ViewMode::Huvudbok { state } => {
                state.loaded = loaded.and_then(|view| match view {
                    LoadedView::Huvudbok(model) => Some(model),
                    _ => None,
                });
            }
            ViewMode::FiscalYears { state } => {
                state.loaded = loaded.and_then(|view| match view {
                    LoadedView::FiscalYears(model) => Some(model),
                    _ => None,
                });
            }
            _ => {}
        }
    }
}
