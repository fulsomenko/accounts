use crate::voucher_form::{FormLine, Side, VoucherForm};
use accounting_domain::voucher::{DraftVoucher, VoucherLine};
use accounting_domain::{AccountNumber, Amount};
use accounting_service::NewDraft;
use chrono::NaiveDate;
use std::str::FromStr;

/// Lines with both account and amount empty are skipped. Balance is NOT
/// checked: a draft may be unbalanced; post_draft validates.
pub(crate) fn to_new_draft(form: &VoucherForm) -> Result<NewDraft, String> {
    let date = NaiveDate::parse_from_str(&form.date, "%Y-%m-%d")
        .map_err(|_| format!("Invalid date: {}", form.date))?;
    let mut lines = Vec::new();
    for (i, line) in form.lines.iter().enumerate() {
        if line.account.trim().is_empty() && line.amount.trim().is_empty() {
            continue;
        }
        lines.push(to_voucher_line(i + 1, line)?);
    }
    Ok(NewDraft {
        series: None,
        date,
        description: form.description.clone(),
        lines,
        underlag: form.underlag.clone(),
    })
}

fn to_voucher_line(position: usize, line: &FormLine) -> Result<VoucherLine, String> {
    let account = AccountNumber::from_str(line.account.trim())
        .map_err(|_| format!("Line {position}: invalid account number"))?;
    let amount =
        Amount::from_str(&line.amount).map_err(|_| format!("Line {position}: invalid amount"))?;
    let mut out = match line.side {
        Side::Debit => VoucherLine::debit(account, amount),
        Side::Credit => VoucherLine::credit(account, amount),
    };
    out.description = line.description.clone();
    out.vat_code = line.vat_code;
    Ok(out)
}

/// A form holding the content of a stored draft, ready to edit.
pub(crate) fn from_draft(draft: &DraftVoucher) -> VoucherForm {
    let mut form = VoucherForm::new(draft.date);
    form.draft_id = Some(draft.id);
    form.description = draft.description.clone();
    form.underlag = draft.underlag.clone();
    form.lines = draft.lines.iter().map(to_form_line).collect();
    form
}

fn to_form_line(line: &VoucherLine) -> FormLine {
    let (side, amount) = if line.debit.is_zero() && !line.credit.is_zero() {
        (Side::Credit, line.credit)
    } else {
        (Side::Debit, line.debit)
    };
    FormLine {
        account: line.account.to_string(),
        side,
        amount: amount.to_string(),
        description: line.description.clone(),
        vat_code: line.vat_code,
        ..FormLine::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accounting_domain::Amount;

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
        let draft = to_new_draft(&form).unwrap();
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
        assert_eq!(to_new_draft(&form).unwrap().lines.len(), 2);
    }

    #[test]
    fn test_to_new_draft_invalid_account_names_line_number() {
        let form = form_with(&[("1930", Side::Debit, "10"), ("abc", Side::Credit, "10")]);
        assert_eq!(
            to_new_draft(&form).unwrap_err(),
            "Line 2: invalid account number"
        );
    }

    #[test]
    fn test_to_new_draft_invalid_amount_names_line_number() {
        let form = form_with(&[("1930", Side::Debit, "1.2.3")]);
        assert_eq!(to_new_draft(&form).unwrap_err(), "Line 1: invalid amount");
    }

    #[test]
    fn test_to_new_draft_invalid_date_returns_error() {
        let mut form = form_with(&[("1930", Side::Debit, "10")]);
        form.date = "2026-13-45".into();
        assert!(to_new_draft(&form).unwrap_err().contains("Invalid date"));
    }

    #[test]
    fn test_from_draft_roundtrips_through_to_new_draft() {
        let form = form_with(&[
            ("1930", Side::Debit, "12.50"),
            ("2081", Side::Credit, "12.50"),
        ]);
        let new = to_new_draft(&form).unwrap();
        let mut draft = DraftVoucher::new(
            accounting_domain::VoucherId::generate(&accounting_domain::SequentialIdGen::new()),
            accounting_domain::SeriesCode::new("A").unwrap(),
            new.date,
            &new.description,
            &accounting_domain::FixedClock::new(chrono::DateTime::UNIX_EPOCH),
        );
        draft.lines = new.lines.clone();
        let back = to_new_draft(&from_draft(&draft)).unwrap();
        assert_eq!(back.lines, new.lines);
        assert_eq!(back.date, new.date);
        assert_eq!(back.description, new.description);
    }

    #[test]
    fn test_from_draft_roundtrip_preserves_underlag_line_description_and_vat_code() {
        let ids = accounting_domain::SequentialIdGen::new();
        let mut draft = DraftVoucher::new(
            accounting_domain::VoucherId::generate(&ids),
            accounting_domain::SeriesCode::new("A").unwrap(),
            NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            "Lunch",
            &accounting_domain::FixedClock::new(chrono::DateTime::UNIX_EPOCH),
        );
        draft.underlag = vec!["receipt-1.pdf".into(), "receipt-2.pdf".into()];
        let mut debit = VoucherLine::debit(
            AccountNumber::from_str("6071").unwrap(),
            Amount::from_ore(1000),
        );
        debit.description = Some("Client lunch".into());
        debit.vat_code = Some(accounting_domain::VatCode::In);
        let credit = VoucherLine::credit(
            AccountNumber::from_str("1930").unwrap(),
            Amount::from_ore(1000),
        );
        draft.lines = vec![debit, credit];

        let back = to_new_draft(&from_draft(&draft)).unwrap();

        assert_eq!(back.underlag, draft.underlag);
        assert_eq!(back.lines[0].description.as_deref(), Some("Client lunch"));
        assert_eq!(back.lines[0].vat_code, Some(accounting_domain::VatCode::In));
    }
}
