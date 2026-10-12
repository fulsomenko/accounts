use super::model::{
    BalanceKind, Sie4Account, Sie4Balance, Sie4Document, Sie4Transaction, Sie4Voucher, Sie4Year,
};
use crate::chart::Account;
use crate::period::FiscalYear;
use crate::reports::LedgerView;
use crate::settings::CompanySettings;
use crate::voucher::{PostedVoucher, VoucherLine};
use crate::AccountNumber;
use crate::FiscalYearId;
use accounting_core::{AccountingError, AccountingResult};
use chrono::NaiveDate;
use std::collections::BTreeSet;

/// Program identity and generation date, supplied by the caller so the domain reads no clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenInfo {
    pub program_name: String,
    pub program_version: String,
    pub generated_on: NaiveDate,
    pub generated_by: Option<String>,
}

/// Maps the ledger state through `year` into a SIE 4E document.
pub fn build_sie4(
    settings: &CompanySettings,
    chart: &[Account],
    years: &[FiscalYear],
    posted: &[PostedVoucher],
    year: FiscalYearId,
    gen: &GenInfo,
) -> AccountingResult<Sie4Document> {
    let current =
        years
            .iter()
            .find(|y| y.id() == year)
            .ok_or_else(|| AccountingError::NotFound {
                entity: "fiscal year".into(),
                id: year.to_string(),
            })?;
    check_accounts_in_chart(chart, posted)?;
    let previous = previous_year(years, current);
    let view = LedgerView::new(posted, chart, years);
    let mut balances = balance_records(&view, 0, current);
    if let Some(prev) = previous {
        balances.extend(balance_records(&view, -1, prev));
    }
    Ok(Sie4Document {
        program_name: gen.program_name.clone(),
        program_version: gen.program_version.clone(),
        generated_on: gen.generated_on,
        generated_by: gen.generated_by.clone(),
        company_name: settings.name.clone(),
        org_number: Some(settings.org_number.to_string()),
        chart_type: Some("EUBAS97".to_string()),
        years: sie_years(current, previous),
        accounts: sie_accounts(chart),
        balances,
        vouchers: sie_vouchers(posted, year),
    })
}

fn previous_year<'a>(years: &'a [FiscalYear], current: &FiscalYear) -> Option<&'a FiscalYear> {
    let day_before = current.start().pred_opt()?;
    years.iter().find(|y| y.end() == day_before)
}

fn sie_years(current: &FiscalYear, previous: Option<&FiscalYear>) -> Vec<Sie4Year> {
    let year = |index, y: &FiscalYear| Sie4Year {
        index,
        start: y.start(),
        end: y.end(),
    };
    let mut out = vec![year(0, current)];
    out.extend(previous.map(|p| year(-1, p)));
    out
}

fn sie_accounts(chart: &[Account]) -> Vec<Sie4Account> {
    let mut accounts: Vec<Sie4Account> = chart
        .iter()
        .map(|a| Sie4Account {
            number: u32::from(u16::from(a.number)),
            name: a.name.clone(),
            sru_codes: a.sru_code.iter().map(ToString::to_string).collect(),
        })
        .collect();
    accounts.sort_by_key(|a| a.number);
    accounts
}

fn balance_records(view: &LedgerView<'_>, index: i32, year: &FiscalYear) -> Vec<Sie4Balance> {
    let rows = view.saldobalans(year).rows;
    let pick = |kind: BalanceKind| {
        rows.iter().filter_map(move |r| {
            let balance = r.account.class().is_balance_account();
            let amount = match (kind, balance) {
                (BalanceKind::Ib, true) => r.opening,
                (BalanceKind::Ub, true) | (BalanceKind::Res, false) => r.closing,
                _ => return None,
            };
            (!amount.is_zero()).then(|| Sie4Balance {
                kind,
                year_index: index,
                account: u32::from(u16::from(r.account)),
                amount,
            })
        })
    };
    [BalanceKind::Ib, BalanceKind::Ub, BalanceKind::Res]
        .into_iter()
        .flat_map(pick)
        .collect()
}

fn sie_vouchers(posted: &[PostedVoucher], year: FiscalYearId) -> Vec<Sie4Voucher> {
    let mut in_year: Vec<&PostedVoucher> =
        posted.iter().filter(|v| v.number().year == year).collect();
    in_year.sort_by(|a, b| {
        let (a, b) = (a.number(), b.number());
        (a.series.as_str(), a.seq).cmp(&(b.series.as_str(), b.seq))
    });
    in_year.into_iter().map(sie_voucher).collect()
}

fn sie_voucher(v: &PostedVoucher) -> Sie4Voucher {
    Sie4Voucher {
        series: v.number().series.as_str().to_string(),
        number: Some(v.number().seq),
        date: v.date(),
        text: v.description().to_string(),
        registered_on: Some(v.registered_at().date_naive()),
        sign: Some(v.posted_by().to_string()),
        transactions: v.lines().iter().map(sie_transaction).collect(),
    }
}

fn sie_transaction(line: &VoucherLine) -> Sie4Transaction {
    Sie4Transaction {
        account: u32::from(u16::from(line.account)),
        amount: line.net(),
        date: None,
        text: line.description.clone().filter(|t| !t.is_empty()),
        has_objects: false,
    }
}

fn check_accounts_in_chart(chart: &[Account], posted: &[PostedVoucher]) -> AccountingResult<()> {
    let known: BTreeSet<AccountNumber> = chart.iter().map(|a| a.number).collect();
    let unknown = posted
        .iter()
        .flat_map(|v| v.lines())
        .map(|l| l.account)
        .find(|n| !known.contains(n));
    match unknown {
        Some(account) => Err(AccountingError::SieValidationError {
            message: format!("account {account} is used by a voucher but missing from the chart"),
        }),
        None => Ok(()),
    }
}
