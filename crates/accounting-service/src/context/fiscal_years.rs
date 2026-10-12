use super::{not_found, AccountingContext};
use crate::invalidation::Invalidation;
use accounting_backend::CloseYearRequest;
use accounting_core::AccountingResult;
use accounting_domain::audit::AuditKind;
use accounting_domain::chart::Account;
use accounting_domain::closing::{closing_vouchers, year_close_preconditions};
use accounting_domain::period::{year_containing, FiscalYear};
use accounting_domain::reports::{presented, Balances, LedgerView};
use accounting_domain::settings::CompanySettings;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::{Amount, FiscalYearId};
use chrono::NaiveDate;

/// What closing a fiscal year posted and the figures behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct YearClose {
    pub year: FiscalYear,
    pub vouchers: Vec<PostedVoucher>,
    pub result_before_tax: Amount,
    pub tax: Amount,
    pub net_result: Amount,
}

struct CloseInputs {
    year: FiscalYear,
    vouchers: Vec<PostedVoucher>,
    years: Vec<FiscalYear>,
    drafts: Vec<DraftVoucher>,
    settings: CompanySettings,
    accounts: Vec<Account>,
}

fn year_closed_invalidation() -> Invalidation {
    Invalidation {
        fiscal_years: true,
        posted: true,
        audit: true,
        ..Invalidation::NONE
    }
}

impl AccountingContext {
    pub(crate) async fn close_year_impl(
        &self,
        id: FiscalYearId,
        tax: Option<Amount>,
    ) -> AccountingResult<(YearClose, Invalidation)> {
        let inputs = self.close_inputs(id).await?;
        let view = LedgerView::new(&inputs.vouchers, &inputs.accounts, &inputs.years);
        year_close_preconditions(&view, &inputs.year, &inputs.drafts, &inputs.settings)?;
        let balances = view.account_balances(inputs.year.end())?;
        let closing = closing_vouchers(
            &inputs.year,
            &balances,
            tax,
            &inputs.settings.default_series,
            self.ids.as_ref(),
            self.clock.as_ref(),
        )?;
        let expected_posted_count = inputs
            .vouchers
            .iter()
            .filter(|v| v.number().year == id)
            .count();
        let request = CloseYearRequest {
            year: id,
            closing,
            expected_posted_count,
        };
        let posted = self.backend.close_year(request, self.meta()).await?;
        let summary = self.year_close_summary(id, posted, &balances, tax).await?;
        Ok((summary, year_closed_invalidation()))
    }

    async fn close_inputs(&self, id: FiscalYearId) -> AccountingResult<CloseInputs> {
        let year = self.year_by_id(id).await?;
        Ok(CloseInputs {
            vouchers: self.posted_through(year.end()).await?,
            years: self.backend.list_fiscal_years().await?,
            drafts: self.backend.list_drafts().await?,
            settings: self.load_settings().await?,
            accounts: self.backend.list_accounts().await?,
            year,
        })
    }

    async fn year_close_summary(
        &self,
        id: FiscalYearId,
        vouchers: Vec<PostedVoucher>,
        balances: &Balances,
        tax: Option<Amount>,
    ) -> AccountingResult<YearClose> {
        let result_before_tax: Amount = balances
            .iter()
            .filter(|(n, _)| n.class().is_result_account())
            .map(|(n, a)| presented(n, a))
            .sum();
        let tax = tax.unwrap_or(Amount::ZERO);
        Ok(YearClose {
            year: self.year_by_id(id).await?,
            vouchers,
            result_before_tax,
            tax,
            net_result: result_before_tax - tax,
        })
    }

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

impl AccountingContext {
    pub(crate) async fn year_by_id(&self, id: FiscalYearId) -> AccountingResult<FiscalYear> {
        let years = self.backend.list_fiscal_years().await?;
        years
            .into_iter()
            .find(|y| y.id() == id)
            .ok_or_else(|| not_found("fiscal year", id))
    }
}
