use super::super::amount_wire;
use super::super::vouchers::{PostedVoucherDto, VoucherNumberDto};
use accounting_domain::reports::{
    Balances, DateRange, Huvudbok, HuvudbokRow, Saldobalans, SaldobalansRow,
};
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::Amount;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DateRangeDto {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SaldobalansRowDto {
    pub account: u16,
    pub name: String,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub opening: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub debit: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub credit: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub closing: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SaldobalansDto {
    pub year: Uuid,
    pub range: DateRangeDto,
    pub rows: Vec<SaldobalansRowDto>,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub total_debit: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub total_credit: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct HuvudbokRowDto {
    pub date: NaiveDate,
    pub number: VoucherNumberDto,
    pub voucher: Uuid,
    pub text: String,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub debit: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub credit: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub balance: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct HuvudbokDto {
    pub account: u16,
    pub name: String,
    pub range: DateRangeDto,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub opening: Amount,
    pub rows: Vec<HuvudbokRowDto>,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub closing: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct GrundbokDto {
    pub range: DateRangeDto,
    pub vouchers: Vec<PostedVoucherDto>,
}

/// Internal sign (debit minus credit); zero balances are omitted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct BalanceRowDto {
    pub account: u16,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub balance: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct BalancesDto {
    pub as_of: NaiveDate,
    pub year: Uuid,
    pub rows: Vec<BalanceRowDto>,
}

impl From<DateRange> for DateRangeDto {
    fn from(r: DateRange) -> Self {
        DateRangeDto {
            start: r.start,
            end: r.end,
        }
    }
}

impl From<&SaldobalansRow> for SaldobalansRowDto {
    fn from(r: &SaldobalansRow) -> Self {
        let SaldobalansRow {
            account,
            name,
            opening,
            debit,
            credit,
            closing,
        } = r;
        SaldobalansRowDto {
            account: account.get(),
            name: name.clone(),
            opening: *opening,
            debit: *debit,
            credit: *credit,
            closing: *closing,
        }
    }
}

impl From<&Saldobalans> for SaldobalansDto {
    fn from(s: &Saldobalans) -> Self {
        let Saldobalans {
            year,
            range,
            rows,
            total_debit,
            total_credit,
        } = s;
        SaldobalansDto {
            year: year.as_uuid(),
            range: (*range).into(),
            rows: rows.iter().map(SaldobalansRowDto::from).collect(),
            total_debit: *total_debit,
            total_credit: *total_credit,
        }
    }
}

impl From<&HuvudbokRow> for HuvudbokRowDto {
    fn from(r: &HuvudbokRow) -> Self {
        let HuvudbokRow {
            date,
            number,
            voucher,
            text,
            debit,
            credit,
            balance,
        } = r;
        HuvudbokRowDto {
            date: *date,
            number: number.into(),
            voucher: voucher.as_uuid(),
            text: text.clone(),
            debit: *debit,
            credit: *credit,
            balance: *balance,
        }
    }
}

impl From<&Huvudbok> for HuvudbokDto {
    fn from(h: &Huvudbok) -> Self {
        let Huvudbok {
            account,
            name,
            range,
            opening,
            rows,
            closing,
        } = h;
        HuvudbokDto {
            account: account.get(),
            name: name.clone(),
            range: (*range).into(),
            opening: *opening,
            rows: rows.iter().map(HuvudbokRowDto::from).collect(),
            closing: *closing,
        }
    }
}

impl GrundbokDto {
    pub fn new(range: &DateRange, vouchers: &[&PostedVoucher]) -> Self {
        GrundbokDto {
            range: (*range).into(),
            vouchers: vouchers
                .iter()
                .map(|v| PostedVoucherDto::from(*v))
                .collect(),
        }
    }
}

impl From<&Balances> for BalancesDto {
    fn from(b: &Balances) -> Self {
        BalancesDto {
            as_of: b.as_of(),
            year: b.year().as_uuid(),
            rows: b
                .iter()
                .map(|(account, balance)| BalanceRowDto {
                    account: account.get(),
                    balance,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
#[path = "ledgers_tests.rs"]
mod tests;
