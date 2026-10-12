use crate::MemoryBackend;
use accounting_backend::SettingsStore;
use accounting_core::AccountingResult;
use accounting_domain::{AuditEvent, CompanySettings};
use async_trait::async_trait;

#[async_trait]
impl SettingsStore for MemoryBackend {
    async fn get_settings(&self) -> AccountingResult<Option<CompanySettings>> {
        Ok(self.read()?.settings.clone())
    }

    async fn put_settings(
        &self,
        settings: CompanySettings,
        event: AuditEvent,
    ) -> AccountingResult<()> {
        let mut state = self.write()?;
        state.check_event(&event)?;
        state.settings = Some(settings);
        state.audit.push(event);
        Ok(())
    }
}
