use super::{DateRange, LedgerView, ReportError};
use crate::account_number::AccountNumber;
use crate::ids::FiscalYearId;
use crate::money::Amount;
use crate::period::FiscalYear;
use chrono::NaiveDate;
use std::collections::BTreeMap;

/// Account balances in the internal sign (debit minus credit), zero entries removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Balances {
    as_of: NaiveDate,
    year: FiscalYearId,
    by_account: BTreeMap<AccountNumber, Amount>,
}

impl Balances {
    pub fn as_of(&self) -> NaiveDate {
        self.as_of
    }

    pub fn year(&self) -> FiscalYearId {
        self.year
    }

    pub fn get(&self, account: AccountNumber) -> Amount {
        self.by_account
            .get(&account)
            .copied()
            .unwrap_or(Amount::ZERO)
    }

    pub fn iter(&self) -> impl Iterator<Item = (AccountNumber, Amount)> + '_ {
        self.by_account.iter().map(|(n, v)| (*n, *v))
    }

    pub fn total(&self) -> Amount {
        self.by_account.values().copied().sum()
    }
}

impl<'a> LedgerView<'a> {
    /// Balance-sheet accounts cumulate over every year; result accounts only over the year containing `as_of`.
    pub fn account_balances(&self, as_of: NaiveDate) -> Result<Balances, ReportError> {
        let year = self.year_containing(as_of)?;
        let year_start = year.start();
        let mut by_account: BTreeMap<AccountNumber, Amount> = BTreeMap::new();
        for (voucher, line) in self.lines(move |date| date <= as_of) {
            let class = line.account.class();
            if class.is_balance_account() || voucher.date() >= year_start {
                *by_account.entry(line.account).or_default() += line.net();
            }
        }
        by_account.retain(|_, v| !v.is_zero());
        Ok(Balances {
            as_of,
            year: year.id(),
            by_account,
        })
    }

    /// Balance-sheet accounts over vouchers dated before `year.start()`; no result accounts.
    pub fn opening_balances(&self, year: &FiscalYear) -> Balances {
        let start = year.start();
        let mut by_account: BTreeMap<AccountNumber, Amount> = BTreeMap::new();
        for (_, line) in self.lines(move |date| date < start) {
            if line.account.class().is_balance_account() {
                *by_account.entry(line.account).or_default() += line.net();
            }
        }
        by_account.retain(|_, v| !v.is_zero());
        Balances {
            as_of: start.pred_opt().unwrap_or(start),
            year: year.id(),
            by_account,
        }
    }

    pub(crate) fn movements(&self, range: DateRange) -> BTreeMap<AccountNumber, (Amount, Amount)> {
        let mut out: BTreeMap<AccountNumber, (Amount, Amount)> = BTreeMap::new();
        for (_, line) in self.lines(move |date| range.contains(date)) {
            let entry = out.entry(line.account).or_default();
            entry.0 += line.debit;
            entry.1 += line.credit;
        }
        out
    }
}
