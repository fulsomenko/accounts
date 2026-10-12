use super::{not_found, AccountingContext};
use crate::invalidation::Invalidation;
use accounting_core::AccountingResult;
use accounting_domain::audit::AuditKind;
use accounting_domain::period::{year_containing, FiscalYear};
use accounting_domain::FiscalYearId;
use chrono::NaiveDate;

impl AccountingContext {
    pub(crate) async fn create_fiscal_year_impl(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<(FiscalYear, Invalidation)> {
        let existing = self.backend.list_fiscal_years().await?;
        let id = FiscalYearId::generate(self.ids.as_ref());
        let year = FiscalYear::create(id, start, end, &existing)?;
        let event = self.audit(AuditKind::FiscalYearCreated { id });
        self.backend.create_fiscal_year(year.clone(), event).await?;
        Ok((year, Invalidation::fiscal_years()))
    }

    pub(crate) async fn fiscal_year_containing_impl(
        &self,
        date: NaiveDate,
    ) -> AccountingResult<FiscalYear> {
        let years = self.backend.list_fiscal_years().await?;
        year_containing(date, &years)
            .cloned()
            .ok_or_else(|| not_found("fiscal year", date))
    }
}
