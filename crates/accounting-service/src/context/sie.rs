use super::AccountingContext;
use accounting_core::AccountingResult;
use accounting_domain::sie4::{build_sie4, write_sie4, GenInfo};
use accounting_domain::FiscalYearId;

impl AccountingContext {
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
