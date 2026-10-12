use super::state::{voucher_rows, ViewMode, VoucherRow};
use super::App;
use crate::draft_convert::{from_draft, to_new_draft};
use crate::views::{FiscalYearsState, HuvudbokState, LoadRequest, PeriodSelector, ReportsState};
use crate::voucher_form::VoucherForm;
use accounting_service::AccountingOperations;
use kanban_view::ListComponent;

impl App {
    pub(super) async fn save_draft(&mut self, form: VoucherForm) {
        let new = match to_new_draft(&form) {
            Ok(new) => new,
            Err(message) => {
                self.status.error(message);
                return;
            }
        };
        let result = match form.draft_id {
            Some(id) => self.ctx.update_draft(id, new).await,
            None => self.ctx.create_draft(new).await,
        };
        let Some((_, inv)) = self.ok_or_status(result) else {
            return;
        };
        self.mode = ViewMode::Vouchers { wip: None };
        self.lists.vouchers = ListComponent::new(false);
        self.apply(inv).await;
        self.status.success("Draft saved");
    }

    fn selected_voucher_row(&self) -> Option<VoucherRow> {
        let has_wip = matches!(&self.mode, ViewMode::Vouchers { wip: Some(_) });
        let rows = voucher_rows(&self.data, has_wip);
        let idx = self.lists.vouchers.get_selected_index()?;
        rows.get(idx).copied()
    }

    pub(super) async fn post_selected(&mut self) {
        let draft_id = match self.selected_voucher_row() {
            Some(VoucherRow::Draft(i)) => self.data.drafts.get(i).map(|d| d.id),
            Some(_) => {
                self.status.error("only drafts can be posted");
                return;
            }
            None => return,
        };
        let Some(id) = draft_id else {
            return;
        };
        let result = self.ctx.post_draft(id).await;
        if let Some((posted, inv)) = self.ok_or_status(result) {
            self.apply(inv).await;
            self.status.success(format!("Posted {}", posted.number()));
        }
    }

    pub(super) fn open_selected_voucher(&mut self) {
        match self.selected_voucher_row() {
            Some(VoucherRow::Wip) => self.new_or_resume_form(),
            Some(VoucherRow::Draft(i)) => self.open_draft(i),
            Some(VoucherRow::Posted(_)) | None => {}
        }
    }

    fn open_draft(&mut self, index: usize) {
        if matches!(&self.mode, ViewMode::Vouchers { wip: Some(_) }) {
            self.status
                .error("resume or save the work in progress first");
            return;
        }
        let Some(draft) = self.data.drafts.get(index) else {
            return;
        };
        let mut form = from_draft(draft);
        form.resolve_names(&self.data.accounts);
        self.mode = ViewMode::VoucherEdit(form);
    }

    pub(super) async fn open_huvudbok(&mut self) {
        let Some(account) = self
            .lists
            .accounts
            .get_selected_index()
            .and_then(|i| self.data.accounts.get(i))
            .map(|a| a.number)
        else {
            return;
        };
        let Some(selector) = self.period_selector().await else {
            return;
        };
        let mut state = HuvudbokState::new(account, selector);
        let request = state.request();
        state.last = request.clone();
        self.lists.huvudbok = ListComponent::new(false);
        self.mode = ViewMode::Huvudbok {
            state: Box::new(state),
        };
        self.load_request(request).await;
    }

    pub(super) async fn open_reports(&mut self) {
        let Some(selector) = self.period_selector().await else {
            return;
        };
        let mut state = ReportsState::new(selector);
        let request = state.request();
        state.last = request.clone();
        self.lists.report = ListComponent::new(false);
        self.mode = ViewMode::Reports {
            state: Box::new(state),
        };
        self.load_request(request).await;
    }

    pub(super) async fn open_fiscal_years(&mut self) {
        self.lists.report = ListComponent::new(false);
        self.mode = ViewMode::FiscalYears {
            state: FiscalYearsState::default(),
        };
        self.load_request(Some(LoadRequest::FiscalYears)).await;
    }

    async fn period_selector(&mut self) -> Option<PeriodSelector> {
        let result = self.ctx.list_fiscal_years().await;
        let years = self.ok_or_status(result)?;
        let vat_period = self.data.settings.as_ref().and_then(|s| s.vat_period);
        let selector = PeriodSelector::new(years, vat_period, self.ctx.today());
        if selector.is_none() {
            self.status
                .error("no fiscal year exists; run `accounting init`");
        }
        selector
    }
}
