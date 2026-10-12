use accounting_core::AccountingResult;
use accounting_domain::chart::Account;
use accounting_domain::period::FiscalYear;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::{AccountNumber, AuditEvent, CompanySettings, FiscalYearId, VoucherId};
use async_trait::async_trait;
use uuid::Uuid;

use crate::compatibility::CompatibilityNotice;
use crate::filters::{AuditFilter, PostedFilter};
use crate::posting::{CloseYearRequest, ImportItem, PostingMeta};

/// Chart of accounts. Every mutation carries the `AuditEvent` appended in the same atomic unit.
#[async_trait]
pub trait AccountStore: Send + Sync {
    /// Ordered by account number ascending.
    async fn list_accounts(&self) -> AccountingResult<Vec<Account>>;
    async fn get_account(&self, number: AccountNumber) -> AccountingResult<Option<Account>>;
    /// `Conflict` when the number exists.
    async fn create_account(&self, account: Account, event: AuditEvent) -> AccountingResult<()>;
    /// `NotFound` when the number does not exist.
    async fn set_account_active(
        &self,
        number: AccountNumber,
        active: bool,
        event: AuditEvent,
    ) -> AccountingResult<()>;
    /// Bulk insert of the seed chart. `Conflict` unless the account table is empty.
    /// Returns the number of accounts written.
    async fn seed_chart(
        &self,
        accounts: Vec<Account>,
        event: AuditEvent,
    ) -> AccountingResult<usize>;
}

/// The company settings singleton.
#[async_trait]
pub trait SettingsStore: Send + Sync {
    /// `None` until the first `put_settings`.
    async fn get_settings(&self) -> AccountingResult<Option<CompanySettings>>;
    /// Insert-or-replace of the singleton. Also the path for lock_through.
    async fn put_settings(
        &self,
        settings: CompanySettings,
        event: AuditEvent,
    ) -> AccountingResult<()>;
}

/// Räkenskapsår and year closing.
#[async_trait]
pub trait FiscalYearStore: Send + Sync {
    /// Ordered by start date ascending.
    async fn list_fiscal_years(&self) -> AccountingResult<Vec<FiscalYear>>;
    async fn get_fiscal_year(&self, id: FiscalYearId) -> AccountingResult<Option<FiscalYear>>;
    /// `Conflict` when the id exists or the range overlaps an existing year.
    /// Contiguity and length rules are domain rules checked by the service first.
    async fn create_fiscal_year(&self, year: FiscalYear, event: AuditEvent)
        -> AccountingResult<()>;
    /// Inside one write lock or transaction: `check_close`; for each closing draft in order,
    /// `resolve_year` + `ensure_closing_year` + `prepare_post` with the running MAX(seq) and
    /// persist exactly as `post_voucher` does; set the year's status to Closed; append
    /// `year_closed_event`. All or nothing. Reopen does not exist: a closed year is final.
    /// The service evaluates the year-close preconditions before the call; the adapter
    /// re-checks only what a concurrent writer can change.
    async fn close_year(
        &self,
        request: CloseYearRequest,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<Vec<PostedVoucher>>;
}

/// Drafts and posted verifikationer.
#[async_trait]
pub trait VoucherStore: Send + Sync {
    /// Insert or replace by `draft.id`. `Conflict` when a posted voucher has that id.
    async fn save_draft(&self, draft: DraftVoucher, event: AuditEvent) -> AccountingResult<()>;
    async fn get_draft(&self, id: VoucherId) -> AccountingResult<Option<DraftVoucher>>;
    /// Ordered by (date, id) ascending.
    async fn list_drafts(&self) -> AccountingResult<Vec<DraftVoucher>>;
    /// `NotFound` when no draft has that id.
    async fn delete_draft(&self, id: VoucherId, event: AuditEvent) -> AccountingResult<()>;
    /// Posts `draft` as one atomic unit. Inside a single write lock or storage transaction the
    /// adapter: loads the fiscal years, the settings, the accounts referenced by the draft and,
    /// for a storno, the original; calls `resolve_year` (full validation, returns the year);
    /// reads MAX(seq) for (year, draft.series); calls `prepare_post`, which allocates
    /// seq = MAX + 1 and then calls `DraftVoucher::post`, so validation runs inside the lock
    /// against the same state the number was allocated from; inserts the posted voucher and its
    /// lines; writes `stornoed_by` on the original when this is a storno; deletes the stored
    /// draft with the same id if one exists; appends the audit events. Either all of these are
    /// visible afterwards or none are. A draft whose id is already a posted voucher's id is a
    /// `Conflict` (re-posting the same draft twice) and consumes no number. A rejected draft
    /// (validation error, storno rule, closed year, locked period) consumes no number and
    /// writes no audit event. Numbers are gap-free and unique per (fiscal year, series) under
    /// concurrent callers. The returned `PostedVoucher` is what a subsequent `get_posted`
    /// returns. The HTTP adapter forwards `draft` and `posted_by` to the server and ignores
    /// `meta.clock`/`meta.ids` (the server builds its own `PostingMeta`).
    async fn post_voucher(
        &self,
        draft: DraftVoucher,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<PostedVoucher>;
    /// Stores already-numbered posted vouchers (SIE import) as ONE atomic unit: for each item in
    /// order, inside a single write lock or transaction, the adapter loads the posting inputs,
    /// reads MAX(seq) for (year, series), calls `prepare_import`, persists the voucher and its
    /// lines and appends the event. Any failure (duplicate number, gap, closed year, locked
    /// period, validation) leaves nothing written. Returns the stored vouchers in input order.
    /// `meta.posted_by` is the audit actor; each voucher keeps its own `posted_by`.
    async fn import_posted(
        &self,
        items: Vec<ImportItem>,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<Vec<PostedVoucher>>;
    async fn get_posted(&self, id: VoucherId) -> AccountingResult<Option<PostedVoucher>>;
    /// Ordered by (date, series, seq) ascending. Never returns drafts.
    async fn list_posted(&self, filter: &PostedFilter) -> AccountingResult<Vec<PostedVoucher>>;
}

/// Read side of the behandlingshistorik; events only enter storage together with their change.
#[async_trait]
pub trait AuditLog: Send + Sync {
    /// Ordered by insertion (append) order ascending.
    async fn list_audit(&self, filter: &AuditFilter) -> AccountingResult<Vec<AuditEvent>>;
}

/// The complete storage port consumed by the service layer.
///
/// Event ids are unique: a mutation whose `AuditEvent.id` is already in the log is a
/// `Conflict` and writes nothing.
#[async_trait]
pub trait AccountingBackend:
    AccountStore + SettingsStore + FiscalYearStore + VoucherStore + AuditLog + Send + Sync
{
    /// One cheap I/O so a broken backend fails at open instead of first use.
    async fn probe(&self) -> AccountingResult<()>;
    /// Stable for the lifetime of the value.
    fn instance_id(&self) -> Uuid;
    /// Same string as the factory's `name()`: "memory", "sqlite", "http".
    fn backend_name(&self) -> &'static str;
    /// Set by remote backends after `probe()` when the server is older than this client.
    fn compatibility_notice(&self) -> Option<CompatibilityNotice> {
        None
    }
}
