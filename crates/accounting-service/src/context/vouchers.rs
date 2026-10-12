use super::{not_found, AccountingContext};
use crate::inputs::NewDraft;
use crate::invalidation::Invalidation;
use accounting_core::AccountingResult;
use accounting_domain::audit::AuditKind;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::VoucherId;
use chrono::NaiveDate;

impl AccountingContext {
    pub(crate) async fn get_draft_impl(&self, id: VoucherId) -> AccountingResult<DraftVoucher> {
        let draft = self.backend.get_draft(id).await?;
        draft.ok_or_else(|| not_found("draft", id))
    }

    pub(crate) async fn create_draft_impl(
        &self,
        input: NewDraft,
    ) -> AccountingResult<(DraftVoucher, Invalidation)> {
        let series = match input.series {
            Some(series) => series,
            None => self.load_settings().await?.default_series,
        };
        let id = VoucherId::generate(self.ids.as_ref());
        let mut draft = DraftVoucher::new(
            id,
            series,
            input.date,
            &input.description,
            self.clock.as_ref(),
        );
        draft.lines = input.lines;
        draft.underlag = input.underlag;
        self.save_new_draft(draft).await
    }

    pub(crate) async fn save_new_draft(
        &self,
        draft: DraftVoucher,
    ) -> AccountingResult<(DraftVoucher, Invalidation)> {
        let event = self.audit(AuditKind::DraftCreated { id: draft.id });
        self.backend.save_draft(draft.clone(), event).await?;
        Ok((draft, Invalidation::drafts()))
    }

    pub(crate) async fn update_draft_impl(
        &self,
        id: VoucherId,
        input: NewDraft,
    ) -> AccountingResult<(DraftVoucher, Invalidation)> {
        let mut draft = self.get_draft_impl(id).await?;
        if let Some(series) = input.series {
            draft.series = series;
        }
        draft.date = input.date;
        draft.description = input.description;
        draft.lines = input.lines;
        draft.underlag = input.underlag;
        let event = self.audit(AuditKind::DraftUpdated { id });
        self.backend.save_draft(draft.clone(), event).await?;
        Ok((draft, Invalidation::drafts()))
    }

    pub(crate) async fn delete_draft_impl(&self, id: VoucherId) -> AccountingResult<Invalidation> {
        let event = self.audit(AuditKind::DraftDeleted { id });
        self.backend.delete_draft(id, event).await?;
        Ok(Invalidation::drafts())
    }

    pub(crate) async fn post_draft_impl(
        &self,
        id: VoucherId,
    ) -> AccountingResult<(PostedVoucher, Invalidation)> {
        let draft = self.get_draft_impl(id).await?;
        let posted = self.backend.post_voucher(draft, self.meta()).await?;
        Ok((posted, Invalidation::draft_posted()))
    }

    pub(crate) async fn storno_impl(
        &self,
        id: VoucherId,
        date: NaiveDate,
    ) -> AccountingResult<(PostedVoucher, Invalidation)> {
        let original = self.get_posted_impl(id).await?;
        let storno_id = VoucherId::generate(self.ids.as_ref());
        let draft = original.storno(storno_id, date, self.clock.as_ref())?;
        let posted = self.backend.post_voucher(draft, self.meta()).await?;
        Ok((posted, Invalidation::posted()))
    }
}
