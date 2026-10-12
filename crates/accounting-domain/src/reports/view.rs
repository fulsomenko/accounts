use super::ReportError;
use crate::account_number::AccountNumber;
use crate::chart::Account;
use crate::period::{year_containing, FiscalYear};
use crate::voucher::{PostedVoucher, VoucherLine};
use chrono::NaiveDate;

/// Read-only inputs every projection needs.
#[derive(Debug, Clone, Copy)]
pub struct LedgerView<'a> {
    pub vouchers: &'a [PostedVoucher],
    pub accounts: &'a [Account],
    pub years: &'a [FiscalYear],
}

impl<'a> LedgerView<'a> {
    pub fn new(
        vouchers: &'a [PostedVoucher],
        accounts: &'a [Account],
        years: &'a [FiscalYear],
    ) -> Self {
        Self {
            vouchers,
            accounts,
            years,
        }
    }

    pub(crate) fn year_containing(&self, date: NaiveDate) -> Result<&'a FiscalYear, ReportError> {
        year_containing(date, self.years).ok_or(ReportError::NoFiscalYear { date })
    }

    /// Empty when the account is absent from the chart.
    pub(crate) fn account_name(&self, account: AccountNumber) -> String {
        self.accounts
            .iter()
            .find(|a| a.number == account)
            .map(|a| a.name.clone())
            .unwrap_or_default()
    }

    pub(crate) fn lines(
        &self,
        keep: impl Fn(NaiveDate) -> bool + 'a,
    ) -> impl Iterator<Item = (&'a PostedVoucher, &'a VoucherLine)> + 'a {
        let vouchers = self.vouchers;
        vouchers
            .iter()
            .filter(move |v| keep(v.date()))
            .flat_map(|v| v.lines().iter().map(move |l| (v, l)))
    }
}
