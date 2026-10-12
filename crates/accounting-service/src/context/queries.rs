use super::{not_found, AccountingContext};
use crate::inputs::AnyVoucher;
use accounting_core::AccountingResult;
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::VoucherId;

impl AccountingContext {
    pub(crate) async fn get_posted_impl(&self, id: VoucherId) -> AccountingResult<PostedVoucher> {
        let posted = self.backend.get_posted(id).await?;
        posted.ok_or_else(|| not_found("posted voucher", id))
    }

    pub(crate) async fn find_voucher_impl(&self, id: VoucherId) -> AccountingResult<AnyVoucher> {
        if let Some(draft) = self.backend.get_draft(id).await? {
            return Ok(AnyVoucher::Draft(draft));
        }
        match self.backend.get_posted(id).await? {
            Some(posted) => Ok(AnyVoucher::Posted(posted)),
            None => Err(not_found("voucher", id)),
        }
    }
}
