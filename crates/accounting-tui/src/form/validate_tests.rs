use super::validate::{parse_underlag, FormError};
use super::*;
use accounting_domain::chart::Account;
use accounting_domain::voucher::DraftVoucher;
use accounting_domain::voucher::VoucherLine;
use accounting_domain::{AccountNumber, Amount, VatCode};
use chrono::NaiveDate;
use std::str::FromStr;

fn number(n: u16) -> AccountNumber {
    AccountNumber::new(n).unwrap()
}

fn chart() -> Vec<Account> {
    [
        (1930, "Företagskonto"),
        (2081, "Aktiekapital"),
        (6071, "Representation"),
    ]
    .iter()
    .map(|(n, name)| Account::new(number(*n), name).unwrap())
    .collect()
}

fn form_with(lines: &[(&str, Side, &str)]) -> VoucherForm {
    let mut form = VoucherForm::new(NaiveDate::from_ymd_opt(2026, 3, 1).unwrap());
    form.description = "Lunch".into();
    form.lines = lines
        .iter()
        .map(|(account, side, amount)| FormLine {
            account: (*account).into(),
            side: side.clone(),
            amount: (*amount).into(),
            ..FormLine::new()
        })
        .collect();
    form
}

#[test]
fn test_to_new_draft_parses_lines_and_sides() {
    let form = form_with(&[
        ("1930", Side::Debit, "1000"),
        ("2081", Side::Credit, "1000"),
    ]);
    let draft = form.to_new_draft(&chart()).unwrap();
    assert_eq!(draft.lines.len(), 2);
    assert_eq!(draft.lines[0].debit, Amount::from_ore(100_000));
    assert_eq!(draft.lines[0].credit, Amount::ZERO);
    assert_eq!(draft.lines[1].credit, Amount::from_ore(100_000));
    assert_eq!(draft.lines[1].debit, Amount::ZERO);
    assert_eq!(draft.series, None);
    assert!(draft.underlag.is_empty());
}

#[test]
fn test_to_new_draft_skips_fully_empty_lines() {
    let form = form_with(&[
        ("1930", Side::Debit, "10"),
        ("", Side::Debit, ""),
        ("2081", Side::Credit, "10"),
    ]);
    assert_eq!(form.to_new_draft(&chart()).unwrap().lines.len(), 2);
}

#[test]
fn test_to_new_draft_invalid_account_names_line_number() {
    let form = form_with(&[("1930", Side::Debit, "10"), ("abc", Side::Credit, "10")]);
    let err = form.to_new_draft(&chart()).unwrap_err();
    assert_eq!(
        err,
        FormError::InvalidAccount {
            line: 2,
            input: "abc".into()
        }
    );
    assert_eq!(err.to_string(), "Rad 2: ogiltigt kontonummer 'abc'");
}

#[test]
fn test_to_new_draft_invalid_amount_names_line_number() {
    let form = form_with(&[("1930", Side::Debit, "1.2.3")]);
    let err = form.to_new_draft(&chart()).unwrap_err();
    assert_eq!(err.to_string(), "Rad 1: ogiltigt belopp '1.2.3'");
}

#[test]
fn test_to_new_draft_invalid_date_returns_error() {
    let mut form = form_with(&[("1930", Side::Debit, "10")]);
    form.date = "2026-13-45".into();
    let err = form.to_new_draft(&chart()).unwrap_err();
    assert_eq!(
        err.to_string(),
        "Ogiltigt datum '2026-13-45', använd ÅÅÅÅ-MM-DD"
    );
}

#[test]
fn test_to_new_draft_rejects_unknown_account_with_line_number() {
    let form = form_with(&[("1930", Side::Debit, "10"), ("1999", Side::Credit, "10")]);
    let err = form.to_new_draft(&chart()).unwrap_err();
    assert_eq!(
        err,
        FormError::UnknownAccount {
            line: 2,
            number: number(1999)
        }
    );
}

#[test]
fn test_to_new_draft_rejects_inactive_account_as_unknown() {
    let mut chart = chart();
    let mut inactive = Account::new(number(1999), "Gammalt konto").unwrap();
    inactive.active = false;
    chart.push(inactive);
    let form = form_with(&[("1999", Side::Debit, "10")]);
    let err = form.to_new_draft(&chart).unwrap_err();
    assert_eq!(
        err,
        FormError::UnknownAccount {
            line: 1,
            number: number(1999)
        }
    );
}

#[test]
fn test_to_new_draft_accepts_unbalanced_lines() {
    let form = form_with(&[("1930", Side::Debit, "1000"), ("2081", Side::Credit, "900")]);
    assert_eq!(form.to_new_draft(&chart()).unwrap().lines.len(), 2);
}

#[test]
fn test_to_new_draft_maps_side_to_debit_or_credit_and_keeps_vat_code() {
    let mut form = form_with(&[("1930", Side::Debit, "125"), ("6071", Side::Credit, "100")]);
    form.lines[1].vat_code = Some(VatCode::Out25);
    let draft = form.to_new_draft(&chart()).unwrap();
    assert_eq!(draft.lines[1].debit, Amount::ZERO);
    assert_eq!(draft.lines[1].credit, Amount::from_ore(10_000));
    assert_eq!(draft.lines[1].vat_code, Some(VatCode::Out25));
    assert_eq!(draft.lines[0].vat_code, None);
}

#[test]
fn test_to_new_draft_rejects_missing_description() {
    let mut form = form_with(&[("1930", Side::Debit, "10")]);
    form.description = "  ".into();
    assert_eq!(
        form.to_new_draft(&chart()).unwrap_err(),
        FormError::MissingDescription
    );
}

#[test]
fn test_to_new_draft_carries_underlag() {
    let mut form = form_with(&[("1930", Side::Debit, "10")]);
    form.underlag = vec!["kvitto-1.pdf".into()];
    assert_eq!(
        form.to_new_draft(&chart()).unwrap().underlag,
        ["kvitto-1.pdf"]
    );
}

#[test]
fn test_parse_underlag_splits_trims_and_drops_empty() {
    assert_eq!(
        parse_underlag(" kvitto-1.pdf, ,faktura 22 "),
        ["kvitto-1.pdf", "faktura 22"]
    );
}

fn stored_draft() -> DraftVoucher {
    let ids = accounting_domain::SequentialIdGen::new();
    DraftVoucher::new(
        accounting_domain::VoucherId::generate(&ids),
        accounting_domain::SeriesCode::new("A").unwrap(),
        NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
        "Lunch",
        &accounting_domain::FixedClock::new(chrono::DateTime::UNIX_EPOCH),
    )
}

#[test]
fn test_from_draft_roundtrips_through_to_new_draft() {
    let form = form_with(&[
        ("1930", Side::Debit, "12.50"),
        ("2081", Side::Credit, "12.50"),
    ]);
    let new = form.to_new_draft(&chart()).unwrap();
    let mut draft = stored_draft();
    draft.lines = new.lines.clone();
    let back = VoucherForm::from_draft(&draft, &chart())
        .to_new_draft(&chart())
        .unwrap();
    assert_eq!(back.lines, new.lines);
    assert_eq!(back.date, new.date);
    assert_eq!(back.description, new.description);
}

#[test]
fn test_from_draft_roundtrip_preserves_underlag_line_description_and_vat_code() {
    let mut draft = stored_draft();
    draft.underlag = vec!["receipt-1.pdf".into(), "receipt-2.pdf".into()];
    let mut debit = VoucherLine::debit(
        AccountNumber::from_str("6071").unwrap(),
        Amount::from_ore(1000),
    );
    debit.description = Some("Client lunch".into());
    debit.vat_code = Some(VatCode::In);
    let credit = VoucherLine::credit(
        AccountNumber::from_str("1930").unwrap(),
        Amount::from_ore(1000),
    );
    draft.lines = vec![debit, credit];

    let form = VoucherForm::from_draft(&draft, &chart());
    let back = form.to_new_draft(&chart()).unwrap();

    assert_eq!(back.underlag, draft.underlag);
    assert_eq!(form.underlag_text, "receipt-1.pdf, receipt-2.pdf");
    assert_eq!(back.lines[0].description.as_deref(), Some("Client lunch"));
    assert_eq!(back.lines[0].vat_code, Some(VatCode::In));
    assert_eq!(
        form.lines[0].resolved_name.as_deref(),
        Some("Representation")
    );
}
