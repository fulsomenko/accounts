use crate::context::{ImportSummary, Ink2Request, SruFiles, YearClose};
use crate::inputs::{
    AccountFilter, AnyVoucher, AuditFilter, InitCompany, NewAccount, NewDraft, PostedFilter,
    SettingsUpdate,
};
use crate::invalidation::Invalidation;
use accounting_core::AccountingResult;
use accounting_domain::audit::AuditEvent;
use accounting_domain::chart::Account;
use accounting_domain::k2::{K2Document, K2Input};
use accounting_domain::moms::Momsdeklaration;
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::{
    Balances, BalansRakning, DateRange, Huvudbok, ResultatRakning, Saldobalans,
};
use accounting_domain::settings::CompanySettings;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::{AccountNumber, Amount, FiscalYearId, SeriesCode, VoucherId};
use async_trait::async_trait;
use chrono::NaiveDate;

/// The one operations surface. CLI, TUI, MCP and the HTTP server consume it;
/// adding a method here forces `AccountingContext` to implement it and every
/// surface that wraps the trait to decide how to expose it.
/// Mutations return the `Invalidation` of what they changed.
#[async_trait]
pub trait AccountingOperations: Send + Sync {
    /// Creates settings, the BAS chart and the first fiscal year.
    async fn initialize(&self, input: InitCompany) -> AccountingResult<Invalidation>;
    async fn get_settings(&self) -> AccountingResult<CompanySettings>;
    async fn update_settings(
        &self,
        update: SettingsUpdate,
    ) -> AccountingResult<(CompanySettings, Invalidation)>;
    /// Moves the period lock forward; never backwards.
    async fn lock_through(
        &self,
        date: NaiveDate,
    ) -> AccountingResult<(CompanySettings, Invalidation)>;

    async fn list_accounts(&self, filter: AccountFilter) -> AccountingResult<Vec<Account>>;
    async fn get_account(&self, number: AccountNumber) -> AccountingResult<Account>;
    async fn create_account(&self, input: NewAccount) -> AccountingResult<(Account, Invalidation)>;
    async fn deactivate_account(
        &self,
        number: AccountNumber,
    ) -> AccountingResult<(Account, Invalidation)>;

    async fn list_fiscal_years(&self) -> AccountingResult<Vec<FiscalYear>>;
    async fn create_fiscal_year(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<(FiscalYear, Invalidation)>;
    async fn fiscal_year_containing(&self, date: NaiveDate) -> AccountingResult<FiscalYear>;
    /// Posts the closing vouchers, marks the year Closed and audits it in one backend call.
    async fn close_year(
        &self,
        year: FiscalYearId,
        tax: Option<Amount>,
    ) -> AccountingResult<(YearClose, Invalidation)>;

    async fn list_drafts(&self) -> AccountingResult<Vec<DraftVoucher>>;
    async fn get_draft(&self, id: VoucherId) -> AccountingResult<DraftVoucher>;
    async fn create_draft(&self, input: NewDraft)
        -> AccountingResult<(DraftVoucher, Invalidation)>;
    async fn update_draft(
        &self,
        id: VoucherId,
        input: NewDraft,
    ) -> AccountingResult<(DraftVoucher, Invalidation)>;
    async fn delete_draft(&self, id: VoucherId) -> AccountingResult<Invalidation>;

    /// Validates, numbers and registers a stored draft atomically in the backend.
    async fn post_draft(&self, id: VoucherId) -> AccountingResult<(PostedVoucher, Invalidation)>;
    /// Posts the reversal of a posted voucher in the same call.
    async fn storno(
        &self,
        id: VoucherId,
        date: NaiveDate,
    ) -> AccountingResult<(PostedVoucher, Invalidation)>;

    async fn list_posted(&self, filter: PostedFilter) -> AccountingResult<Vec<PostedVoucher>>;
    async fn get_posted(&self, id: VoucherId) -> AccountingResult<PostedVoucher>;
    async fn find_voucher(&self, id: VoucherId) -> AccountingResult<AnyVoucher>;
    async fn list_audit_events(&self, filter: AuditFilter) -> AccountingResult<Vec<AuditEvent>>;

    async fn account_balances(&self, as_of: NaiveDate) -> AccountingResult<Balances>;
    async fn saldobalans(&self, year: FiscalYearId) -> AccountingResult<Saldobalans>;
    async fn huvudbok(
        &self,
        account: AccountNumber,
        range: DateRange,
    ) -> AccountingResult<Huvudbok>;
    async fn grundbok(&self, range: DateRange) -> AccountingResult<Vec<PostedVoucher>>;
    async fn verifikationslista(
        &self,
        year: FiscalYearId,
        series: Option<SeriesCode>,
    ) -> AccountingResult<Vec<PostedVoucher>>;
    async fn resultatrakning(&self, year: FiscalYearId) -> AccountingResult<ResultatRakning>;
    async fn balansrakning(&self, as_of: NaiveDate) -> AccountingResult<BalansRakning>;
    async fn momsdeklaration(&self, period: DateRange) -> AccountingResult<Momsdeklaration>;

    /// Creates the momsredovisning draft for the period; never posts it.
    async fn settle_moms(
        &self,
        period: DateRange,
    ) -> AccountingResult<(DraftVoucher, Invalidation)>;

    /// SIE 4E export of one fiscal year as CP437 bytes.
    async fn export_sie4(&self, year: FiscalYearId) -> AccountingResult<Vec<u8>>;

    /// Parses SIE 4 bytes and imports them. Numbered vouchers keep series and number;
    /// unnumbered ones (type 4I) become drafts.
    async fn import_sie4(&self, bytes: &[u8]) -> AccountingResult<(ImportSummary, Invalidation)>;

    /// INFO.SRU and BLANKETTER.SRU (INK2, INK2R, INK2S) for a closed fiscal year.
    async fn export_ink2(&self, year: FiscalYearId, req: Ink2Request)
        -> AccountingResult<SruFiles>;

    /// The K2 årsredovisning of a closed fiscal year, ready to render.
    async fn k2_document(&self, year: FiscalYearId, input: K2Input)
        -> AccountingResult<K2Document>;
}
