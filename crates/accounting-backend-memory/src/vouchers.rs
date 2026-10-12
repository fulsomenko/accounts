use crate::MemoryBackend;
use accounting_backend::{ImportItem, PostedFilter, PostingMeta, StorageError, VoucherStore};
use accounting_core::AccountingResult;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::{AuditEvent, VoucherId};
use async_trait::async_trait;

#[async_trait]
impl VoucherStore for MemoryBackend {
    async fn save_draft(&self, draft: DraftVoucher, event: AuditEvent) -> AccountingResult<()> {
        let mut state = self.write()?;
        state.check_event(&event)?;
        if state.find_posted(draft.id).is_some() {
            return Err(
                StorageError::Conflict(format!("voucher {} is already posted", draft.id)).into(),
            );
        }
        state.drafts.insert(draft.id, draft);
        state.audit.push(event);
        Ok(())
    }

    async fn get_draft(&self, id: VoucherId) -> AccountingResult<Option<DraftVoucher>> {
        Ok(self.read()?.drafts.get(&id).cloned())
    }

    async fn list_drafts(&self) -> AccountingResult<Vec<DraftVoucher>> {
        let mut drafts: Vec<_> = self.read()?.drafts.values().cloned().collect();
        drafts.sort_by_key(|d| (d.date, d.id));
        Ok(drafts)
    }

    async fn delete_draft(&self, id: VoucherId, event: AuditEvent) -> AccountingResult<()> {
        let mut state = self.write()?;
        state.check_event(&event)?;
        if state.drafts.remove(&id).is_none() {
            return Err(StorageError::NotFound {
                entity: "draft",
                id: id.to_string(),
            }
            .into());
        }
        state.audit.push(event);
        Ok(())
    }

    async fn post_voucher(
        &self,
        draft: DraftVoucher,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<PostedVoucher> {
        let mut state = self.write()?;
        let prepared = state.prepare(draft, &meta)?;
        Ok(state.apply_post(prepared))
    }

    async fn import_posted(
        &self,
        items: Vec<ImportItem>,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        let mut state = self.write()?;
        let mut scratch = state.clone();
        let mut stored = Vec::with_capacity(items.len());
        for item in items {
            let prepared = scratch.prepare_imported(item, &meta)?;
            stored.push(scratch.apply_post(prepared));
        }
        *state = scratch;
        Ok(stored)
    }

    async fn get_posted(&self, id: VoucherId) -> AccountingResult<Option<PostedVoucher>> {
        Ok(self.read()?.find_posted(id).cloned())
    }

    async fn list_posted(&self, filter: &PostedFilter) -> AccountingResult<Vec<PostedVoucher>> {
        let state = self.read()?;
        let mut found: Vec<_> = state
            .posted
            .iter()
            .filter(|v| filter.matches(v))
            .cloned()
            .collect();
        found.sort_by_key(|v| (v.date(), v.number().series.clone(), v.number().seq));
        Ok(found)
    }
}
