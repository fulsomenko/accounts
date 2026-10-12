mod accounts;
mod company;
mod exports;
mod fiscal_years;
mod moms;
mod queries;
mod reports;
mod sie;
mod vouchers;

use crate::inputs::{
    AccountFilter, AnyVoucher, AuditFilter, InitCompany, NewAccount, NewDraft, PostedFilter,
    SettingsUpdate,
};
use crate::invalidation::Invalidation;
use crate::operations::AccountingOperations;
use accounting_backend::{AccountingBackend, PostingMeta};
use accounting_core::{AccountingError, AccountingResult};
use accounting_domain::audit::{AuditEvent, AuditKind};
use accounting_domain::chart::Account;
use accounting_domain::moms::Momsdeklaration;
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::{
    Balances, BalansRakning, DateRange, Huvudbok, ResultatRakning, Saldobalans,
};
use accounting_domain::settings::CompanySettings;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::{AccountNumber, Amount, Clock, FiscalYearId, IdGen, SeriesCode, VoucherId};
use async_trait::async_trait;
use chrono::NaiveDate;
pub use exports::{Ink2Request, SruFiles};
pub use fiscal_years::YearClose;
pub use sie::ImportSummary;
use std::sync::Arc;

/// Operations over an `AccountingBackend` with an injected clock and id generator.
#[derive(Clone)]
pub struct AccountingContext {
    pub(crate) backend: Arc<dyn AccountingBackend>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) ids: Arc<dyn IdGen>,
    pub(crate) actor: String,
}

impl AccountingContext {
    /// A context whose actor is "system".
    pub fn new(
        backend: Arc<dyn AccountingBackend>,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGen>,
    ) -> Self {
        Self {
            backend,
            clock,
            ids,
            actor: "system".to_string(),
        }
    }

    /// The name written to posted_by and AuditEvent.actor. A blank name keeps
    /// the previous actor.
    pub fn with_actor(mut self, actor: impl Into<String>) -> Self {
        let actor = actor.into();
        if !actor.trim().is_empty() {
            self.actor = actor;
        }
        self
    }

    /// The current actor name.
    pub fn actor(&self) -> &str {
        &self.actor
    }

    /// The port, for transports that forward port calls.
    pub fn backend(&self) -> &dyn AccountingBackend {
        self.backend.as_ref()
    }

    /// The injected clock.
    pub fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }

    /// The injected id generator.
    pub fn ids(&self) -> &dyn IdGen {
        self.ids.as_ref()
    }

    /// Local calendar date of the injected clock.
    pub fn today(&self) -> NaiveDate {
        self.clock.now().with_timezone(&chrono::Local).date_naive()
    }

    /// The date "current balances" are shown for: `today()` when a fiscal year
    /// contains it, else the latest fiscal-year end before today, else `None`
    /// when no fiscal year has started yet.
    pub async fn balance_date(&self) -> AccountingResult<Option<NaiveDate>> {
        let today = self.today();
        let years = self.backend.list_fiscal_years().await?;
        if years.iter().any(|y| y.contains(today)) {
            return Ok(Some(today));
        }
        Ok(years
            .iter()
            .map(|y| y.end())
            .filter(|end| *end < today)
            .max())
    }

    pub(crate) fn audit(&self, kind: AuditKind) -> AuditEvent {
        AuditEvent::new(self.ids.as_ref(), self.clock.as_ref(), &self.actor, kind)
    }

    pub(crate) fn meta(&self) -> PostingMeta<'_> {
        PostingMeta {
            posted_by: &self.actor,
            clock: self.clock.as_ref(),
            ids: self.ids.as_ref(),
        }
    }

    pub(crate) async fn load_settings(&self) -> AccountingResult<CompanySettings> {
        let settings = self.backend.get_settings().await?;
        settings.ok_or_else(|| not_found("settings", "company"))
    }

    pub(crate) async fn year_by_id(&self, id: FiscalYearId) -> AccountingResult<FiscalYear> {
        let years = self.backend.list_fiscal_years().await?;
        years
            .into_iter()
            .find(|y| y.id() == id)
            .ok_or_else(|| not_found("fiscal year", id))
    }
}

pub(crate) fn not_found(entity: &str, id: impl std::fmt::Display) -> AccountingError {
    AccountingError::NotFound {
        entity: entity.to_owned(),
        id: id.to_string(),
    }
}

#[async_trait]
impl AccountingOperations for AccountingContext {
    async fn initialize(&self, input: InitCompany) -> AccountingResult<Invalidation> {
        self.initialize_impl(input).await
    }
    async fn get_settings(&self) -> AccountingResult<CompanySettings> {
        self.load_settings().await
    }
    async fn update_settings(
        &self,
        update: SettingsUpdate,
    ) -> AccountingResult<(CompanySettings, Invalidation)> {
        self.update_settings_impl(update).await
    }
    async fn lock_through(
        &self,
        date: NaiveDate,
    ) -> AccountingResult<(CompanySettings, Invalidation)> {
        self.lock_through_impl(date).await
    }
    async fn list_accounts(&self, filter: AccountFilter) -> AccountingResult<Vec<Account>> {
        self.list_accounts_impl(filter).await
    }
    async fn get_account(&self, number: AccountNumber) -> AccountingResult<Account> {
        self.get_account_impl(number).await
    }
    async fn create_account(&self, input: NewAccount) -> AccountingResult<(Account, Invalidation)> {
        self.create_account_impl(input).await
    }
    async fn deactivate_account(
        &self,
        number: AccountNumber,
    ) -> AccountingResult<(Account, Invalidation)> {
        self.deactivate_account_impl(number).await
    }
    async fn list_fiscal_years(&self) -> AccountingResult<Vec<FiscalYear>> {
        Ok(self.backend.list_fiscal_years().await?)
    }
    async fn create_fiscal_year(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<(FiscalYear, Invalidation)> {
        self.create_fiscal_year_impl(start, end).await
    }
    async fn fiscal_year_containing(&self, date: NaiveDate) -> AccountingResult<FiscalYear> {
        self.fiscal_year_containing_impl(date).await
    }
    async fn close_year(
        &self,
        year: FiscalYearId,
        tax: Option<Amount>,
    ) -> AccountingResult<(YearClose, Invalidation)> {
        self.close_year_impl(year, tax).await
    }
    async fn list_drafts(&self) -> AccountingResult<Vec<DraftVoucher>> {
        Ok(self.backend.list_drafts().await?)
    }
    async fn get_draft(&self, id: VoucherId) -> AccountingResult<DraftVoucher> {
        self.get_draft_impl(id).await
    }
    async fn create_draft(
        &self,
        input: NewDraft,
    ) -> AccountingResult<(DraftVoucher, Invalidation)> {
        self.create_draft_impl(input).await
    }
    async fn update_draft(
        &self,
        id: VoucherId,
        input: NewDraft,
    ) -> AccountingResult<(DraftVoucher, Invalidation)> {
        self.update_draft_impl(id, input).await
    }
    async fn delete_draft(&self, id: VoucherId) -> AccountingResult<Invalidation> {
        self.delete_draft_impl(id).await
    }
    async fn post_draft(&self, id: VoucherId) -> AccountingResult<(PostedVoucher, Invalidation)> {
        self.post_draft_impl(id).await
    }
    async fn storno(
        &self,
        id: VoucherId,
        date: NaiveDate,
    ) -> AccountingResult<(PostedVoucher, Invalidation)> {
        self.storno_impl(id, date).await
    }
    async fn list_posted(&self, filter: PostedFilter) -> AccountingResult<Vec<PostedVoucher>> {
        Ok(self.backend.list_posted(&filter).await?)
    }
    async fn get_posted(&self, id: VoucherId) -> AccountingResult<PostedVoucher> {
        self.get_posted_impl(id).await
    }
    async fn find_voucher(&self, id: VoucherId) -> AccountingResult<AnyVoucher> {
        self.find_voucher_impl(id).await
    }
    async fn list_audit_events(&self, filter: AuditFilter) -> AccountingResult<Vec<AuditEvent>> {
        Ok(self.backend.list_audit(&filter).await?)
    }
    async fn account_balances(&self, as_of: NaiveDate) -> AccountingResult<Balances> {
        self.account_balances_impl(as_of).await
    }
    async fn saldobalans(&self, year: FiscalYearId) -> AccountingResult<Saldobalans> {
        self.saldobalans_impl(year).await
    }
    async fn huvudbok(
        &self,
        account: AccountNumber,
        range: DateRange,
    ) -> AccountingResult<Huvudbok> {
        self.huvudbok_impl(account, range).await
    }
    async fn grundbok(&self, range: DateRange) -> AccountingResult<Vec<PostedVoucher>> {
        self.grundbok_impl(range).await
    }
    async fn verifikationslista(
        &self,
        year: FiscalYearId,
        series: Option<SeriesCode>,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        self.verifikationslista_impl(year, series).await
    }
    async fn resultatrakning(&self, year: FiscalYearId) -> AccountingResult<ResultatRakning> {
        self.resultatrakning_impl(year).await
    }
    async fn balansrakning(&self, as_of: NaiveDate) -> AccountingResult<BalansRakning> {
        self.balansrakning_impl(as_of).await
    }
    async fn momsdeklaration(&self, period: DateRange) -> AccountingResult<Momsdeklaration> {
        self.momsdeklaration_impl(period).await
    }
    async fn settle_moms(
        &self,
        period: DateRange,
    ) -> AccountingResult<(DraftVoucher, Invalidation)> {
        self.settle_moms_impl(period).await
    }
    async fn export_sie4(&self, year: FiscalYearId) -> AccountingResult<Vec<u8>> {
        self.export_sie4_impl(year).await
    }
    async fn import_sie4(&self, bytes: &[u8]) -> AccountingResult<(ImportSummary, Invalidation)> {
        self.import_sie4_impl(bytes).await
    }
    async fn export_ink2(
        &self,
        year: FiscalYearId,
        req: Ink2Request,
    ) -> AccountingResult<SruFiles> {
        self.export_ink2_impl(year, req).await
    }
}
