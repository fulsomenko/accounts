use super::AccountingContext;
use accounting_backend::PostedFilter;
use accounting_core::AccountingResult;
use accounting_domain::chart::Account;
use accounting_domain::moms::Momsdeklaration;
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::{
    Balances, BalansRakning, DateRange, Huvudbok, LedgerView, ResultatRakning, Saldobalans,
};
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{AccountNumber, FiscalYearId, SeriesCode};
use chrono::NaiveDate;

struct LedgerData {
    vouchers: Vec<PostedVoucher>,
    accounts: Vec<Account>,
    years: Vec<FiscalYear>,
}

impl LedgerData {
    fn view(&self) -> LedgerView<'_> {
        LedgerView::new(&self.vouchers, &self.accounts, &self.years)
    }
}

fn owned(vouchers: Vec<&PostedVoucher>) -> Vec<PostedVoucher> {
    vouchers.into_iter().cloned().collect()
}

impl AccountingContext {
    /// Every posted voucher dated on or before `end`: balance-sheet accounts accumulate across years.
    pub(crate) async fn posted_through(
        &self,
        end: NaiveDate,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        let filter = PostedFilter {
            to: Some(end),
            ..PostedFilter::default()
        };
        self.backend.list_posted(&filter).await
    }

    async fn ledger_data(&self, end: NaiveDate) -> AccountingResult<LedgerData> {
        Ok(LedgerData {
            vouchers: self.posted_through(end).await?,
            accounts: self.backend.list_accounts().await?,
            years: self.backend.list_fiscal_years().await?,
        })
    }

    pub(crate) async fn account_balances_impl(
        &self,
        as_of: NaiveDate,
    ) -> AccountingResult<Balances> {
        let data = self.ledger_data(as_of).await?;
        Ok(data.view().account_balances(as_of)?)
    }

    pub(crate) async fn saldobalans_impl(
        &self,
        year: FiscalYearId,
    ) -> AccountingResult<Saldobalans> {
        let year = self.year_by_id(year).await?;
        let data = self.ledger_data(year.end()).await?;
        Ok(data.view().saldobalans(&year))
    }

    pub(crate) async fn huvudbok_impl(
        &self,
        account: AccountNumber,
        range: DateRange,
    ) -> AccountingResult<Huvudbok> {
        let data = self.ledger_data(range.end).await?;
        Ok(data.view().huvudbok(account, range)?)
    }

    pub(crate) async fn grundbok_impl(
        &self,
        range: DateRange,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        let data = self.ledger_data(range.end).await?;
        Ok(owned(data.view().grundbok(range)))
    }

    pub(crate) async fn verifikationslista_impl(
        &self,
        year: FiscalYearId,
        series: Option<SeriesCode>,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        let year = self.year_by_id(year).await?;
        let data = self.ledger_data(year.end()).await?;
        Ok(owned(
            data.view().verifikationslista(year.id(), series.as_ref()),
        ))
    }

    pub(crate) async fn resultatrakning_impl(
        &self,
        year: FiscalYearId,
    ) -> AccountingResult<ResultatRakning> {
        let year = self.year_by_id(year).await?;
        let data = self.ledger_data(year.end()).await?;
        Ok(data.view().resultatrakning(&year))
    }

    pub(crate) async fn balansrakning_impl(
        &self,
        as_of: NaiveDate,
    ) -> AccountingResult<BalansRakning> {
        let data = self.ledger_data(as_of).await?;
        Ok(data.view().balansrakning(as_of)?)
    }

    pub(crate) async fn momsdeklaration_impl(
        &self,
        period: DateRange,
    ) -> AccountingResult<Momsdeklaration> {
        let data = self.ledger_data(period.end).await?;
        Ok(data.view().momsdeklaration(period)?)
    }
}
