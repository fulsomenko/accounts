use crate::state::State;
use crate::MemoryBackend;
use accounting_backend::{
    check_close, ensure_closing_year, year_closed_event, CloseYearRequest, FiscalYearStore,
    PostingMeta, StorageError,
};
use accounting_core::AccountingResult;
use accounting_domain::period::FiscalYear;
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{AuditEvent, FiscalYearId};
use async_trait::async_trait;

impl State {
    fn close(
        &mut self,
        request: &CloseYearRequest,
        meta: &PostingMeta<'_>,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        let drafts = self
            .years
            .iter()
            .find(|y| y.id() == request.year)
            .map_or(0, |y| self.drafts_in(y));
        check_close(request, &self.years, drafts, self.posted_in(request.year))?;
        let mut closed = Vec::new();
        for draft in request.closing.iter().cloned() {
            let prepared = self.prepare(draft, meta)?;
            ensure_closing_year(prepared.posted.number().year, request)?;
            closed.push(self.apply_post(prepared));
        }
        if let Some(year) = self.years.iter_mut().find(|y| y.id() == request.year) {
            year.mark_closed()?;
        }
        let event = year_closed_event(request.year, meta);
        self.check_event(&event)?;
        self.audit.push(event);
        Ok(closed)
    }
}

#[async_trait]
impl FiscalYearStore for MemoryBackend {
    async fn list_fiscal_years(&self) -> AccountingResult<Vec<FiscalYear>> {
        Ok(self.read()?.years.clone())
    }

    async fn get_fiscal_year(&self, id: FiscalYearId) -> AccountingResult<Option<FiscalYear>> {
        Ok(self.read()?.years.iter().find(|y| y.id() == id).cloned())
    }

    async fn create_fiscal_year(
        &self,
        year: FiscalYear,
        event: AuditEvent,
    ) -> AccountingResult<()> {
        let mut state = self.write()?;
        state.check_event(&event)?;
        let clash = state
            .years
            .iter()
            .any(|y| y.id() == year.id() || (year.start() <= y.end() && y.start() <= year.end()));
        if clash {
            return Err(StorageError::Conflict(format!(
                "fiscal year {} overlaps an existing year",
                year.id()
            ))
            .into());
        }
        let at = state.years.partition_point(|y| y.start() < year.start());
        state.years.insert(at, year);
        state.audit.push(event);
        Ok(())
    }

    async fn close_year(
        &self,
        request: CloseYearRequest,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        let mut state = self.write()?;
        let mut scratch = state.clone();
        let closed = scratch.close(&request, &meta)?;
        *state = scratch;
        Ok(closed)
    }
}
