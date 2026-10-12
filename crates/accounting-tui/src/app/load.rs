use super::state::{voucher_rows, ViewMode};
use super::App;
use accounting_core::{AccountingError, AccountingResult};
use accounting_domain::reports::DateRange;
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
        self.load_current_year().await;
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

    pub(super) async fn load_current_year(&mut self) {
        let result = self.ctx.fiscal_year_containing(self.ctx.today()).await;
        self.data.current_year = result.ok();
    }

    pub(super) async fn load_saldobalans(&mut self) {
        let Some(year) = self.require_year() else {
            return;
        };
        let result = self.ctx.saldobalans(year.id()).await;
        self.data.saldobalans = self.ok_or_status(result);
    }

    pub(super) async fn load_moms(&mut self) {
        let Some(year) = self.require_year() else {
            return;
        };
        let today = self.ctx.today();
        let period = DateRange::new(year.start(), today.min(year.end()));
        let result = match period.map_err(AccountingError::from) {
            Ok(period) => self.ctx.momsdeklaration(period).await,
            Err(e) => Err(e),
        };
        self.data.moms = self.ok_or_status(result);
    }

    pub(super) async fn reload_huvudbok(&mut self) {
        let Some(year) = self.require_year() else {
            return;
        };
        let ViewMode::Huvudbok { account, .. } = &self.mode else {
            return;
        };
        let account = *account;
        let result = self.ctx.huvudbok(account, DateRange::of_year(&year)).await;
        if let Some(rows) = self.ok_or_status(result) {
            self.mode = ViewMode::Huvudbok { account, rows };
        }
    }

    pub(super) fn require_year(&mut self) -> Option<accounting_domain::period::FiscalYear> {
        let year = self.data.current_year.clone();
        if year.is_none() {
            let message = format!("no fiscal year contains {}", self.ctx.today());
            self.status.error(message);
        }
        year
    }

    pub(super) fn sync_counts(&mut self) {
        self.lists
            .accounts
            .update_item_count(self.data.accounts.len());
        let has_wip = matches!(&self.mode, ViewMode::Vouchers { wip: Some(_) });
        let rows = voucher_rows(&self.data, has_wip).len();
        self.lists.vouchers.update_item_count(rows);
        let ledger = match &self.mode {
            ViewMode::Huvudbok { rows, .. } => rows.rows.len(),
            _ => 0,
        };
        self.lists.huvudbok.update_item_count(ledger);
        let report = self.data.saldobalans.as_ref().map_or(0, |s| s.rows.len());
        self.lists.report.update_item_count(report);
    }
}
