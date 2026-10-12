use crate::money::Amount;
use chrono::NaiveDate;

/// A SIE 4E document with primitive account numbers, independent of the ledger types.
#[derive(Debug, Clone, PartialEq)]
pub struct Sie4Document {
    pub program_name: String,
    pub program_version: String,
    pub generated_on: NaiveDate,
    pub generated_by: Option<String>,
    pub company_name: String,
    /// Already in SIE form `NNNNNN-NNNN`.
    pub org_number: Option<String>,
    pub chart_type: Option<String>,
    /// Index 0 first, then -1, -2 ... in that order.
    pub years: Vec<Sie4Year>,
    pub accounts: Vec<Sie4Account>,
    /// Written in vector order.
    pub balances: Vec<Sie4Balance>,
    pub vouchers: Vec<Sie4Voucher>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sie4Year {
    pub index: i32,
    pub start: NaiveDate,
    pub end: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sie4Account {
    pub number: u32,
    pub name: String,
    /// The spec allows several #SRU records per account.
    pub sru_codes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BalanceKind {
    Ib,
    Ub,
    Res,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sie4Balance {
    pub kind: BalanceKind,
    pub year_index: i32,
    pub account: u32,
    pub amount: Amount,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sie4Voucher {
    pub series: String,
    pub number: Option<u32>,
    pub date: NaiveDate,
    pub text: String,
    pub registered_on: Option<NaiveDate>,
    pub sign: Option<String>,
    pub transactions: Vec<Sie4Transaction>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sie4Transaction {
    pub account: u32,
    /// Debit positive, credit negative.
    pub amount: Amount,
    pub date: Option<NaiveDate>,
    pub text: Option<String>,
    /// True when the source record carried a non-empty object list, which is not imported.
    pub has_objects: bool,
}
