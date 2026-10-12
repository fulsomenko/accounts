use super::{FormLine, Side, VoucherForm};
use accounting_domain::chart::Account;
use accounting_domain::voucher::{DraftVoucher, VoucherLine};
use accounting_domain::{AccountNumber, Amount};
use accounting_service::NewDraft;
use chrono::NaiveDate;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum FormError {
    #[error("Ogiltigt datum '{0}', använd ÅÅÅÅ-MM-DD")]
    InvalidDate(String),
    #[error("Beskrivning saknas")]
    MissingDescription,
    #[error("Rad {line}: ogiltigt kontonummer '{input}'")]
    InvalidAccount { line: usize, input: String },
    /// No active account with this number in the chart.
    #[error("Rad {line}: konto {number} finns inte bland kontoplanens aktiva konton")]
    UnknownAccount { line: usize, number: AccountNumber },
    #[error("Rad {line}: ogiltigt belopp '{input}'")]
    InvalidAmount { line: usize, input: String },
}

/// Splits on commas, trims, and drops empty entries.
pub(crate) fn parse_underlag(input: &str) -> Vec<String> {
    input
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

impl VoucherForm {
    /// Lines with both account and amount empty are skipped. Balance is NOT
    /// checked: a draft may be unbalanced; post_draft validates.
    pub(crate) fn to_new_draft(&self, chart: &[Account]) -> Result<NewDraft, FormError> {
        let date = NaiveDate::parse_from_str(&self.date, "%Y-%m-%d")
            .map_err(|_| FormError::InvalidDate(self.date.clone()))?;
        if self.description.trim().is_empty() {
            return Err(FormError::MissingDescription);
        }
        let mut lines = Vec::new();
        for (i, line) in self.lines.iter().enumerate() {
            if line.account.trim().is_empty() && line.amount.trim().is_empty() {
                continue;
            }
            lines.push(to_voucher_line(i + 1, line, chart)?);
        }
        Ok(NewDraft {
            series: None,
            date,
            description: self.description.clone(),
            lines,
            underlag: self.underlag.clone(),
        })
    }

    /// A form holding the content of a stored draft, ready to edit.
    pub(crate) fn from_draft(draft: &DraftVoucher, chart: &[Account]) -> VoucherForm {
        let mut form = VoucherForm::new(draft.date);
        form.draft_id = Some(draft.id);
        form.description = draft.description.clone();
        form.underlag = draft.underlag.clone();
        form.underlag_text = draft.underlag.join(", ");
        form.lines = draft.lines.iter().map(to_form_line).collect();
        form.resolve_names(chart);
        form
    }
}

fn to_voucher_line(
    position: usize,
    line: &FormLine,
    chart: &[Account],
) -> Result<VoucherLine, FormError> {
    let account =
        AccountNumber::from_str(line.account.trim()).map_err(|_| FormError::InvalidAccount {
            line: position,
            input: line.account.clone(),
        })?;
    if !chart.iter().any(|a| a.number == account && a.active) {
        return Err(FormError::UnknownAccount {
            line: position,
            number: account,
        });
    }
    let amount = Amount::from_str(&line.amount).map_err(|_| FormError::InvalidAmount {
        line: position,
        input: line.amount.clone(),
    })?;
    let mut out = match line.side {
        Side::Debit => VoucherLine::debit(account, amount),
        Side::Credit => VoucherLine::credit(account, amount),
    };
    out.description = line.description.clone();
    out.vat_code = line.vat_code;
    Ok(out)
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
