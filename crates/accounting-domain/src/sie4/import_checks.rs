use super::model::Sie4Document;
use super::to_domain::ImportedVoucher;
use crate::chart::Account;
use crate::codes::{SeriesCode, SruCode};
use crate::ids::FiscalYearId;
use crate::period::FiscalYear;
use crate::settings::CompanySettings;
use crate::voucher::PostedVoucher;
use crate::AccountNumber;
use accounting_core::{AccountingError, AccountingResult};
use chrono::Datelike;
use std::collections::BTreeMap;

pub(super) fn invalid(message: String) -> AccountingError {
    AccountingError::InvalidInput { message }
}

pub(super) fn account_number(n: u32) -> AccountingResult<AccountNumber> {
    u16::try_from(n)
        .ok()
        .and_then(|n| AccountNumber::new(n).ok())
        .ok_or_else(|| invalid(format!("account {n} is outside 1000..=8999")))
}

pub(super) fn check_company(
    doc: &Sie4Document,
    settings: &CompanySettings,
    warnings: &mut Vec<String>,
) -> AccountingResult<()> {
    let Some(org) = &doc.org_number else {
        warnings.push("the file has no #ORGNR; the company was not verified".to_string());
        return Ok(());
    };
    let digits: String = org.chars().filter(char::is_ascii_digit).collect();
    if digits != settings.org_number.digits() {
        return Err(invalid(format!(
            "the file is for organisation number {org}, which is not this company"
        )));
    }
    Ok(())
}

pub(super) fn check_rar(doc: &Sie4Document, years: &[FiscalYear]) -> AccountingResult<()> {
    let Some(rar) = doc.years.iter().find(|y| y.index == 0) else {
        return Ok(());
    };
    let exists = years
        .iter()
        .any(|y| y.start() == rar.start && y.end() == rar.end);
    if exists {
        return Ok(());
    }
    Err(invalid(format!(
        "no fiscal year {}..={} exists; run fiscal-year create first",
        rar.start, rar.end
    )))
}

pub(super) fn plan_accounts(
    doc: &Sie4Document,
    chart: &[Account],
    warnings: &mut Vec<String>,
) -> AccountingResult<Vec<Account>> {
    let mut planned = Vec::new();
    for file in &doc.accounts {
        let number = account_number(file.number)?;
        match chart.iter().find(|a| a.number == number) {
            Some(known) if !file.name.is_empty() && known.name != file.name => {
                warnings.push(format!(
                    "account {number} is named {:?} in the file but {:?} in the chart; keeping the chart name",
                    file.name, known.name
                ));
            }
            Some(_) => {}
            None => planned.push(new_account(number, &file.name, &file.sru_codes, warnings)?),
        }
    }
    Ok(planned)
}

fn new_account(
    number: AccountNumber,
    name: &str,
    sru_codes: &[String],
    warnings: &mut Vec<String>,
) -> AccountingResult<Account> {
    let name = if name.is_empty() {
        warnings.push(format!("account {number} has no name in the file"));
        format!("Konto {number}")
    } else {
        name.to_string()
    };
    let sru = sru_codes
        .iter()
        .find_map(|s| s.parse::<u16>().ok().and_then(|n| SruCode::new(n).ok()));
    Ok(Account::new(number, &name)?.with_sru_code(sru))
}

pub(super) fn check_sequences(
    posted: &[ImportedVoucher],
    existing: &[PostedVoucher],
    years: &[FiscalYear],
) -> AccountingResult<()> {
    let mut groups: BTreeMap<(&SeriesCode, FiscalYearId), Vec<u32>> = BTreeMap::new();
    for v in posted {
        let key = (&v.number.series, v.number.year);
        groups.entry(key).or_default().push(v.number.seq);
    }
    for ((series, year), mut seqs) in groups {
        seqs.sort_unstable();
        let highest = existing
            .iter()
            .filter(|e| e.number().series == *series && e.number().year == year)
            .map(|e| e.number().seq)
            .max()
            .unwrap_or(0);
        let label = format!("series {series} in {}", year_label(years, year));
        check_group(series, &label, &seqs, highest)?;
    }
    Ok(())
}

fn year_label(years: &[FiscalYear], id: FiscalYearId) -> String {
    years
        .iter()
        .find(|y| y.id() == id)
        .map_or_else(|| id.to_string(), |y| y.start().year().to_string())
}

fn check_group(
    series: &SeriesCode,
    label: &str,
    seqs: &[u32],
    highest: u32,
) -> AccountingResult<()> {
    if let Some(pair) = seqs.windows(2).find(|p| p[0] == p[1]) {
        return Err(invalid(format!(
            "duplicate voucher number {series}{} in the file",
            pair[0]
        )));
    }
    for (offset, seq) in (highest + 1..).zip(seqs) {
        if *seq == offset {
            continue;
        }
        let message = if offset == highest + 1 {
            format!("{label} continues at {offset} but the file starts at {seq}")
        } else {
            format!(
                "{label} has a gap in the file: {series}{offset} is missing before {series}{seq}"
            )
        };
        return Err(invalid(message));
    }
    Ok(())
}
