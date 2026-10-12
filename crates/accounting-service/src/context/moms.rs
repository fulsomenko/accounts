use super::AccountingContext;
use crate::invalidation::Invalidation;
use accounting_core::{AccountingError, AccountingResult};
use accounting_domain::reports::DateRange;
use accounting_domain::voucher::DraftVoucher;
use accounting_domain::VoucherId;

impl AccountingContext {
    pub(crate) async fn settle_moms_impl(
        &self,
        period: DateRange,
    ) -> AccountingResult<(DraftVoucher, Invalidation)> {
        let settings = self.load_settings().await?;
        let decl = self.momsdeklaration_impl(period).await?;
        let id = VoucherId::generate(self.ids.as_ref());
        let draft = decl
            .settlement_voucher(id, settings.default_series.clone(), self.clock.as_ref())
            .ok_or_else(|| AccountingError::InvalidInput {
                message: format!(
                    "nothing to settle for moms period {}..{}",
                    period.start, period.end
                ),
            })?;
        self.save_new_draft(draft).await
    }
}
