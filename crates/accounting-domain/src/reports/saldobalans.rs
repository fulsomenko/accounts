use super::{DateRange, LedgerView};
use crate::account_number::AccountNumber;
use crate::ids::FiscalYearId;
use crate::money::Amount;
use crate::period::FiscalYear;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaldobalansRow {
    pub account: AccountNumber,
    pub name: String,
    pub opening: Amount,
    pub debit: Amount,
    pub credit: Amount,
    pub closing: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saldobalans {
    pub year: FiscalYearId,
    pub range: DateRange,
    pub rows: Vec<SaldobalansRow>,
    pub total_debit: Amount,
    pub total_credit: Amount,
}

impl<'a> LedgerView<'a> {
    /// Rows for every account with an opening balance or any movement in the year, sorted by number.
    pub fn saldobalans(&self, year: &FiscalYear) -> Saldobalans {
        let range = DateRange::of_year(year);
        let opening = self.opening_balances(year);
        let movements = self.movements(range);
        let accounts: BTreeSet<AccountNumber> = opening
            .iter()
            .map(|(n, _)| n)
            .chain(movements.keys().copied())
            .collect();
        let rows: Vec<SaldobalansRow> = accounts
            .into_iter()
            .map(|account| {
                let (debit, credit) = movements.get(&account).copied().unwrap_or_default();
                let open = opening.get(account);
                SaldobalansRow {
                    account,
                    name: self.account_name(account),
                    opening: open,
                    debit,
                    credit,
                    closing: open + debit - credit,
                }
            })
            .collect();
        Saldobalans {
            year: year.id(),
            range,
            total_debit: rows.iter().map(|r| r.debit).sum(),
            total_credit: rows.iter().map(|r| r.credit).sum(),
            rows,
        }
    }
}
