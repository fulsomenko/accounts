use super::{DateRange, LedgerView, ReportError};
use crate::account_number::AccountNumber;
use crate::ids::VoucherId;
use crate::money::Amount;
use crate::voucher::{PostedVoucher, VoucherNumber};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HuvudbokRow {
    pub date: NaiveDate,
    pub number: VoucherNumber,
    pub voucher: VoucherId,
    pub text: String,
    pub debit: Amount,
    pub credit: Amount,
    pub balance: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Huvudbok {
    pub account: AccountNumber,
    pub name: String,
    pub range: DateRange,
    pub opening: Amount,
    pub rows: Vec<HuvudbokRow>,
    pub closing: Amount,
}

impl<'a> LedgerView<'a> {
    pub fn huvudbok(
        &self,
        account: AccountNumber,
        range: DateRange,
    ) -> Result<Huvudbok, ReportError> {
        if !self.accounts.iter().any(|a| a.number == account) {
            return Err(ReportError::UnknownAccount { account });
        }
        let year = self.year_containing(range.start)?;
        if !year.contains(range.end) {
            return Err(ReportError::RangeSpansYears {
                start: range.start,
                end: range.end,
            });
        }
        let opening = self.opening_for(account, range.start, year.start());
        let rows = self.huvudbok_rows(account, range, opening);
        let closing = rows.last().map_or(opening, |r| r.balance);
        Ok(Huvudbok {
            account,
            name: self.account_name(account),
            range,
            opening,
            rows,
            closing,
        })
    }

    fn opening_for(
        &self,
        account: AccountNumber,
        start: NaiveDate,
        year_start: NaiveDate,
    ) -> Amount {
        let cumulative = account.class().is_balance_account();
        self.lines(move |date| date < start && (cumulative || date >= year_start))
            .filter(|(_, l)| l.account == account)
            .map(|(_, l)| l.net())
            .sum()
    }

    fn huvudbok_rows(
        &self,
        account: AccountNumber,
        range: DateRange,
        opening: Amount,
    ) -> Vec<HuvudbokRow> {
        let mut vouchers: Vec<&PostedVoucher> = self
            .vouchers
            .iter()
            .filter(|v| range.contains(v.date()))
            .collect();
        vouchers.sort_by(|a, b| (a.date(), a.number()).cmp(&(b.date(), b.number())));
        let mut balance = opening;
        let mut rows = Vec::new();
        for voucher in vouchers {
            for line in voucher.lines().iter().filter(|l| l.account == account) {
                balance += line.net();
                rows.push(HuvudbokRow {
                    date: voucher.date(),
                    number: voucher.number().clone(),
                    voucher: voucher.id(),
                    text: line
                        .description
                        .clone()
                        .unwrap_or_else(|| voucher.description().to_string()),
                    debit: line.debit,
                    credit: line.credit,
                    balance,
                });
            }
        }
        rows
    }
}
