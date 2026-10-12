use super::AccountingContext;
use crate::invalidation::Invalidation;
use accounting_backend::{ImportItem, PostedFilter};
use accounting_core::{AccountingError, AccountingResult};
use accounting_domain::audit::AuditKind;
use accounting_domain::sie4::{
    build_sie4, parse_sie4, plan_import, write_sie4, GenInfo, ImportContext, ImportPlan,
    ImportedVoucher,
};
use accounting_domain::FiscalYearId;
use chrono::{NaiveTime, TimeZone, Utc};

/// What an import wrote.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ImportSummary {
    pub accounts_created: Vec<u16>,
    pub posted_imported: Vec<String>,
    pub drafts_created: usize,
    pub warnings: Vec<String>,
}

impl AccountingContext {
    pub(crate) async fn import_sie4_impl(
        &self,
        bytes: &[u8],
    ) -> AccountingResult<(ImportSummary, Invalidation)> {
        let doc = parse_sie4(bytes)?;
        let settings = self.load_settings().await?;
        let chart = self.backend.list_accounts().await?;
        let years = self.backend.list_fiscal_years().await?;
        let posted = self.backend.list_posted(&PostedFilter::default()).await?;
        let ctx = ImportContext {
            settings: &settings,
            chart: &chart,
            years: &years,
            posted: &posted,
        };
        let plan = plan_import(&doc, &ctx, self.ids(), self.clock())?;
        let created = plan.new_accounts.len();
        self.apply_plan(plan)
            .await
            .map_err(|e| partial_write_error(e, created))
    }

    async fn apply_plan(
        &self,
        plan: ImportPlan,
    ) -> AccountingResult<(ImportSummary, Invalidation)> {
        for account in &plan.new_accounts {
            let kind = AuditKind::AccountCreated {
                number: account.number,
            };
            let event = self.audit(kind);
            self.backend.create_account(account.clone(), event).await?;
        }
        let items: Vec<ImportItem> = plan
            .posted
            .into_iter()
            .map(|v| self.import_item(v))
            .collect();
        let stored = self.backend.import_posted(items, self.meta()).await?;
        let drafts_created = plan.drafts.len();
        for draft in plan.drafts {
            self.save_new_draft(draft).await?;
        }
        let summary = ImportSummary {
            accounts_created: plan.new_accounts.iter().map(|a| a.number.get()).collect(),
            posted_imported: stored.iter().map(|v| v.number().to_string()).collect(),
            drafts_created,
            warnings: plan.warnings,
        };
        let invalidation = summary.invalidation();
        Ok((summary, invalidation))
    }

    fn import_item(&self, voucher: ImportedVoucher) -> ImportItem {
        let registered_at = match voucher.registered_on {
            Some(day) => Utc.from_utc_datetime(&day.and_time(NaiveTime::MIN)),
            None => self.clock.now(),
        };
        ImportItem {
            draft: voucher.draft,
            number: voucher.number,
            registered_at,
            posted_by: voucher.sign.unwrap_or_else(|| self.actor.clone()),
        }
    }

    pub(crate) async fn export_sie4_impl(&self, year: FiscalYearId) -> AccountingResult<Vec<u8>> {
        let fy = self.year_by_id(year).await?;
        let settings = self.load_settings().await?;
        let chart = self.backend.list_accounts().await?;
        let years = self.backend.list_fiscal_years().await?;
        let posted = self.posted_through(fy.end()).await?;
        let doc = build_sie4(&settings, &chart, &years, &posted, year, &self.gen_info())?;
        Ok(write_sie4(&doc))
    }

    fn gen_info(&self) -> GenInfo {
        GenInfo {
            program_name: "accounting".into(),
            program_version: env!("CARGO_PKG_VERSION").into(),
            generated_on: self.today(),
            generated_by: None,
        }
    }
}

impl ImportSummary {
    fn invalidation(&self) -> Invalidation {
        Invalidation {
            accounts: !self.accounts_created.is_empty(),
            drafts: self.drafts_created > 0,
            posted: !self.posted_imported.is_empty(),
            audit: true,
            ..Invalidation::NONE
        }
    }
}

fn partial_write_error(error: AccountingError, accounts_created: usize) -> AccountingError {
    if accounts_created == 0 {
        return error;
    }
    AccountingError::PersistenceError(format!(
        "{error}; {accounts_created} new accounts were already created and remain in the chart"
    ))
}
