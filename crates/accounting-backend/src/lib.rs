pub mod compatibility;
pub mod error;
pub mod factory;
pub mod filters;
pub mod locator;
pub mod posting;
pub mod stores;

pub use compatibility::CompatibilityNotice;
pub use error::{StorageError, StorageResult};
pub use factory::{BackendFactory, BackendRegistry};
pub use filters::{AuditFilter, PostedFilter};
pub use posting::{
    check_close, ensure_closing_year, prepare_import, prepare_post, resolve_year,
    year_closed_event, CloseYearRequest, ImportItem, PostingInputs, PostingMeta, PreparedPost,
};
pub use stores::{
    AccountStore, AccountingBackend, AuditLog, FiscalYearStore, SettingsStore, VoucherStore,
};

#[cfg(test)]
mod tests {
    use super::*;
    use accounting_core::AccountingResult;
    use accounting_domain::chart::Account;
    use accounting_domain::period::FiscalYear;
    use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
    use accounting_domain::{AccountNumber, AuditEvent, CompanySettings, FiscalYearId, VoucherId};
    use async_trait::async_trait;
    use std::sync::Arc;
    use uuid::Uuid;

    struct StubBackend {
        probe_fails: bool,
    }

    #[async_trait]
    impl AccountStore for StubBackend {
        async fn list_accounts(&self) -> AccountingResult<Vec<Account>> {
            unimplemented!()
        }
        async fn get_account(&self, _number: AccountNumber) -> AccountingResult<Option<Account>> {
            unimplemented!()
        }
        async fn create_account(
            &self,
            _account: Account,
            _event: AuditEvent,
        ) -> AccountingResult<()> {
            unimplemented!()
        }
        async fn set_account_active(
            &self,
            _number: AccountNumber,
            _active: bool,
            _event: AuditEvent,
        ) -> AccountingResult<()> {
            unimplemented!()
        }
        async fn seed_chart(
            &self,
            _accounts: Vec<Account>,
            _event: AuditEvent,
        ) -> AccountingResult<usize> {
            unimplemented!()
        }
    }

    #[async_trait]
    impl SettingsStore for StubBackend {
        async fn get_settings(&self) -> AccountingResult<Option<CompanySettings>> {
            unimplemented!()
        }
        async fn put_settings(
            &self,
            _settings: CompanySettings,
            _event: AuditEvent,
        ) -> AccountingResult<()> {
            unimplemented!()
        }
    }

    #[async_trait]
    impl FiscalYearStore for StubBackend {
        async fn list_fiscal_years(&self) -> AccountingResult<Vec<FiscalYear>> {
            unimplemented!()
        }
        async fn get_fiscal_year(&self, _id: FiscalYearId) -> AccountingResult<Option<FiscalYear>> {
            unimplemented!()
        }
        async fn create_fiscal_year(
            &self,
            _year: FiscalYear,
            _event: AuditEvent,
        ) -> AccountingResult<()> {
            unimplemented!()
        }
        async fn close_year(
            &self,
            _request: CloseYearRequest,
            _meta: PostingMeta<'_>,
        ) -> AccountingResult<Vec<PostedVoucher>> {
            unimplemented!()
        }
    }

    #[async_trait]
    impl VoucherStore for StubBackend {
        async fn save_draft(
            &self,
            _draft: DraftVoucher,
            _event: AuditEvent,
        ) -> AccountingResult<()> {
            unimplemented!()
        }
        async fn get_draft(&self, _id: VoucherId) -> AccountingResult<Option<DraftVoucher>> {
            unimplemented!()
        }
        async fn list_drafts(&self) -> AccountingResult<Vec<DraftVoucher>> {
            unimplemented!()
        }
        async fn delete_draft(&self, _id: VoucherId, _event: AuditEvent) -> AccountingResult<()> {
            unimplemented!()
        }
        async fn post_voucher(
            &self,
            _draft: DraftVoucher,
            _meta: PostingMeta<'_>,
        ) -> AccountingResult<PostedVoucher> {
            unimplemented!()
        }
        async fn import_posted(
            &self,
            _items: Vec<ImportItem>,
            _meta: PostingMeta<'_>,
        ) -> AccountingResult<Vec<PostedVoucher>> {
            unimplemented!()
        }
        async fn get_posted(&self, _id: VoucherId) -> AccountingResult<Option<PostedVoucher>> {
            unimplemented!()
        }
        async fn list_posted(
            &self,
            _filter: &PostedFilter,
        ) -> AccountingResult<Vec<PostedVoucher>> {
            unimplemented!()
        }
    }

    #[async_trait]
    impl AuditLog for StubBackend {
        async fn list_audit(&self, _filter: &AuditFilter) -> AccountingResult<Vec<AuditEvent>> {
            unimplemented!()
        }
    }

    #[async_trait]
    impl AccountingBackend for StubBackend {
        async fn probe(&self) -> AccountingResult<()> {
            if self.probe_fails {
                return Err(StorageError::Unavailable("probe".into()).into());
            }
            Ok(())
        }
        fn instance_id(&self) -> Uuid {
            Uuid::nil()
        }
        fn backend_name(&self) -> &'static str {
            "stub"
        }
    }

    struct StubFactory;

    #[async_trait]
    impl BackendFactory for StubFactory {
        fn name(&self) -> &str {
            "stub"
        }
        fn matches_locator(&self, locator: &str) -> bool {
            locator.starts_with("stub:")
        }
        async fn create(&self, _locator: &str) -> AccountingResult<Arc<dyn AccountingBackend>> {
            Ok(Arc::new(StubBackend { probe_fails: true }))
        }
    }

    fn _object_safe(_: &dyn AccountingBackend) {}

    #[test]
    fn test_stub_backend_implements_every_port_trait() {
        let _b: Arc<dyn AccountingBackend> = Arc::new(StubBackend { probe_fails: false });
    }

    #[tokio::test]
    async fn test_registry_open_probes_the_created_backend() {
        let mut registry = BackendRegistry::new();
        registry.register(Box::new(StubFactory));
        let err = registry
            .open("stub:x")
            .await
            .err()
            .expect("probe must fail");
        assert_eq!(err.to_string(), "Storage unavailable: probe".to_string());
    }
}
