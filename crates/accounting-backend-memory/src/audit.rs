use crate::MemoryBackend;
use accounting_backend::{AuditFilter, AuditLog};
use accounting_core::AccountingResult;
use accounting_domain::AuditEvent;
use async_trait::async_trait;

#[async_trait]
impl AuditLog for MemoryBackend {
    async fn list_audit(&self, filter: &AuditFilter) -> AccountingResult<Vec<AuditEvent>> {
        let state = self.read()?;
        let mut events: Vec<_> = state
            .audit
            .iter()
            .filter(|e| filter.matches(e))
            .cloned()
            .collect();
        if let Some(limit) = filter.limit {
            let skip = events.len().saturating_sub(limit);
            events.drain(..skip);
        }
        Ok(events)
    }
}
