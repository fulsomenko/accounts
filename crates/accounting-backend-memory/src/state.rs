use accounting_backend::{
    prepare_import, prepare_post, resolve_year, ImportItem, PostingInputs, PostingMeta,
    PreparedPost, StorageError, StorageResult,
};
use accounting_core::AccountingResult;
use accounting_domain::chart::Account;
use accounting_domain::period::FiscalYear;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::{
    AccountNumber, AuditEvent, CompanySettings, FiscalYearId, SeriesCode, VoucherId,
};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Default)]
pub(crate) struct State {
    pub(crate) settings: Option<CompanySettings>,
    pub(crate) accounts: BTreeMap<AccountNumber, Account>,
    /// Sorted by start ascending; insertion keeps the order.
    pub(crate) years: Vec<FiscalYear>,
    pub(crate) drafts: HashMap<VoucherId, DraftVoucher>,
    /// Append order. Never removed from; only `stornoed_by` is ever replaced, via
    /// `PreparedPost::updated_original`.
    pub(crate) posted: Vec<PostedVoucher>,
    pub(crate) audit: Vec<AuditEvent>,
}

impl State {
    pub(crate) fn check_event(&self, event: &AuditEvent) -> StorageResult<()> {
        if self.audit.iter().any(|e| e.id == event.id) {
            return Err(StorageError::Conflict(format!(
                "audit event {} already exists",
                event.id
            )));
        }
        Ok(())
    }

    pub(crate) fn last_seq(&self, year: FiscalYearId, series: &SeriesCode) -> u32 {
        self.posted
            .iter()
            .filter(|v| v.number().year == year && v.number().series == *series)
            .map(|v| v.number().seq)
            .max()
            .unwrap_or(0)
    }

    pub(crate) fn find_posted(&self, id: VoucherId) -> Option<&PostedVoucher> {
        self.posted.iter().find(|v| v.id() == id)
    }

    pub(crate) fn accounts_for(&self, draft: &DraftVoucher) -> Vec<Account> {
        draft
            .lines
            .iter()
            .filter_map(|l| self.accounts.get(&l.account).cloned())
            .collect()
    }

    pub(crate) fn drafts_in(&self, year: &FiscalYear) -> usize {
        self.drafts
            .values()
            .filter(|d| year.contains(d.date))
            .count()
    }

    pub(crate) fn posted_in(&self, year: FiscalYearId) -> usize {
        self.posted
            .iter()
            .filter(|v| v.number().year == year)
            .count()
    }

    pub(crate) fn prepare(
        &self,
        draft: DraftVoucher,
        meta: &PostingMeta<'_>,
    ) -> AccountingResult<PreparedPost> {
        if self.find_posted(draft.id).is_some() {
            return Err(
                StorageError::Conflict(format!("voucher {} is already posted", draft.id)).into(),
            );
        }
        let settings = self
            .settings
            .as_ref()
            .ok_or_else(|| StorageError::NotFound {
                entity: "settings",
                id: "singleton".into(),
            })?;
        let accounts = self.accounts_for(&draft);
        let original = draft.storno_of().and_then(|id| self.find_posted(id));
        let inputs = PostingInputs {
            accounts: &accounts,
            years: &self.years,
            settings,
            storno_original: original,
        };
        let year = resolve_year(&draft, &inputs)?;
        let last_seq = self.last_seq(year, &draft.series);
        let prepared = prepare_post(draft, year, last_seq, &inputs, meta)?;
        for event in &prepared.events {
            self.check_event(event)?;
        }
        Ok(prepared)
    }

    pub(crate) fn prepare_imported(
        &self,
        item: ImportItem,
        meta: &PostingMeta<'_>,
    ) -> AccountingResult<PreparedPost> {
        if self.find_posted(item.draft.id).is_some() {
            return Err(StorageError::Conflict(format!(
                "voucher {} is already posted",
                item.draft.id
            ))
            .into());
        }
        let settings = self
            .settings
            .as_ref()
            .ok_or_else(|| StorageError::NotFound {
                entity: "settings",
                id: "singleton".into(),
            })?;
        let accounts = self.accounts_for(&item.draft);
        let inputs = PostingInputs {
            accounts: &accounts,
            years: &self.years,
            settings,
            storno_original: None,
        };
        let last_seq = self.last_seq(item.number.year, &item.number.series);
        let prepared = prepare_import(item, last_seq, &inputs, meta)?;
        for event in &prepared.events {
            self.check_event(event)?;
        }
        Ok(prepared)
    }

    pub(crate) fn apply_post(&mut self, prepared: PreparedPost) -> PostedVoucher {
        let PreparedPost {
            posted,
            updated_original,
            events,
        } = prepared;
        if let Some(original) = updated_original {
            if let Some(slot) = self.posted.iter_mut().find(|v| v.id() == original.id()) {
                *slot = original;
            }
        }
        self.drafts.remove(&posted.id());
        self.posted.push(posted.clone());
        self.audit.extend(events);
        posted
    }
}
