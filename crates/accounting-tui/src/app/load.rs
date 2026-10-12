use super::state::{voucher_rows, ViewMode};
use super::App;
use accounting_core::AccountingResult;
use accounting_service::AccountingOperations;
use accounting_service::{AccountFilter, PostedFilter};

impl App {
    pub(super) fn ok_or_status<T>(&mut self, result: AccountingResult<T>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(e) => {
                self.status.error(e.to_string());
                None
            }
        }
    }

    pub(super) async fn load_everything(&mut self) {
        let settings = self.ctx.get_settings().await;
        match settings {
            Ok(settings) => self.data.settings = Some(settings),
            Err(e) => {
                let hint = format!("{e}; run `accounting init` to create the company");
                self.status.error(hint);
                return;
            }
        }
        self.load_accounts().await;
        self.load_balances().await;
        self.load_drafts().await;
        self.load_posted().await;
        self.sync_counts();
    }

    pub(super) async fn load_settings(&mut self) {
        let result = self.ctx.get_settings().await;
        self.data.settings = self.ok_or_status(result);
    }

    pub(super) async fn load_accounts(&mut self) {
        let result = self.ctx.list_accounts(AccountFilter::Active).await;
        if let Some(loaded) = self.ok_or_status(result) {
            self.data.accounts = loaded;
        }
    }

    pub(super) async fn load_balances(&mut self) {
        let date = self.ctx.balance_date().await;
        let Some(Some(as_of)) = self.ok_or_status(date) else {
            self.data.balances = None;
            return;
        };
        let result = self.ctx.account_balances(as_of).await;
        self.data.balances = self.ok_or_status(result);
    }

    pub(super) async fn load_drafts(&mut self) {
        let result = self.ctx.list_drafts().await;
        if let Some(loaded) = self.ok_or_status(result) {
            self.data.drafts = loaded;
        }
    }

    pub(super) async fn load_posted(&mut self) {
        let result = self.ctx.list_posted(PostedFilter::default()).await;
        if let Some(loaded) = self.ok_or_status(result) {
            self.data.posted = loaded;
        }
    }

    pub(super) fn sync_counts(&mut self) {
        self.lists
            .accounts
            .update_item_count(self.data.accounts.len());
        let has_wip = matches!(&self.mode, ViewMode::Vouchers { wip: Some(_) });
        let rows = voucher_rows(&self.data, has_wip).len();
        self.lists.vouchers.update_item_count(rows);
        let (report, ledger) = self.view_row_counts();
        self.lists.huvudbok.update_item_count(ledger);
        self.lists.report.update_item_count(report);
    }

    fn view_row_counts(&self) -> (usize, usize) {
        match &self.mode {
            ViewMode::Reports { state } => {
                let rows = state.loaded.as_ref().map_or(0, |v| v.table().rows.len());
                (rows, 0)
            }
            ViewMode::FiscalYears { state } => {
                let rows = state.loaded.as_ref().map_or(0, |m| m.table.rows.len());
                (rows, 0)
            }
            ViewMode::Huvudbok { state } => {
                (0, state.loaded.as_ref().map_or(0, |m| m.table.rows.len()))
            }
            _ => (0, 0),
        }
    }
}
