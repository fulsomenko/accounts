use super::draft::DraftVoucher;
use super::error::VoucherError;
use super::line::VoucherLine;
use super::posted::PostedVoucher;
use crate::chart::Account;
use crate::money::Amount;
use crate::period::FiscalYear;
use crate::settings::CompanySettings;

/// The ledger state posting validates against, loaded by the adapter inside the
/// transaction that allocates the number.
#[derive(Debug, Clone, Copy)]
pub struct PostingCheck<'a> {
    pub accounts: &'a [Account],
    pub years: &'a [FiscalYear],
    pub settings: &'a CompanySettings,
    /// Required iff the draft is a storno (`draft.storno_of().is_some()`).
    pub storno_original: Option<&'a PostedVoucher>,
}

pub(crate) fn check_structure(
    description: &str,
    lines: &[VoucherLine],
) -> Result<(), VoucherError> {
    if lines.len() < 2 {
        return Err(VoucherError::TooFewLines { count: lines.len() });
    }
    for (line, l) in lines.iter().enumerate() {
        check_line(line, l)?;
    }
    let debit: Amount = lines.iter().map(|l| l.debit).sum();
    let credit: Amount = lines.iter().map(|l| l.credit).sum();
    if debit != credit {
        return Err(VoucherError::Unbalanced { debit, credit });
    }
    if description.trim().is_empty() {
        return Err(VoucherError::EmptyDescription);
    }
    Ok(())
}

fn check_line(line: usize, l: &VoucherLine) -> Result<(), VoucherError> {
    if !l.debit.is_zero() && !l.credit.is_zero() {
        return Err(VoucherError::BothSides { line });
    }
    if l.debit.is_negative() || l.credit.is_negative() {
        return Err(VoucherError::NegativeAmount { line });
    }
    if l.debit.is_zero() && l.credit.is_zero() {
        return Err(VoucherError::ZeroLine { line });
    }
    Ok(())
}

pub(crate) fn check_accounts(
    lines: &[VoucherLine],
    accounts: &[Account],
) -> Result<(), VoucherError> {
    for (line, l) in lines.iter().enumerate() {
        let account = l.account;
        match accounts.iter().find(|a| a.number == account) {
            None => return Err(VoucherError::UnknownAccount { line, account }),
            Some(a) if !a.active => return Err(VoucherError::InactiveAccount { line, account }),
            Some(_) => {}
        }
    }
    Ok(())
}

pub(crate) fn check_storno(
    draft: &DraftVoucher,
    original: Option<&PostedVoucher>,
) -> Result<(), VoucherError> {
    let Some(expected) = draft.storno_of else {
        return Ok(());
    };
    match original {
        Some(o) if o.id() == expected => check_original_open(draft, o),
        other => Err(VoucherError::StornoOriginalMismatch {
            expected: Some(expected),
            got: other.map(PostedVoucher::id),
        }),
    }
}

fn check_original_open(draft: &DraftVoucher, original: &PostedVoucher) -> Result<(), VoucherError> {
    if original.storno_of().is_some() {
        return Err(VoucherError::StornoOfStorno {
            original: original.id(),
        });
    }
    if let Some(by) = original.stornoed_by() {
        return Err(VoucherError::AlreadyStornoed {
            original: original.id(),
            by,
        });
    }
    if draft.date < original.date() {
        return Err(VoucherError::StornoBeforeOriginal {
            date: draft.date,
            original_date: original.date(),
        });
    }
    check_mirrored(&draft.lines, original.lines())
}

fn check_mirrored(lines: &[VoucherLine], original: &[VoucherLine]) -> Result<(), VoucherError> {
    let mirrored = lines.len() == original.len()
        && lines.iter().zip(original).all(|(s, o)| {
            s.account == o.account
                && s.debit == o.credit
                && s.credit == o.debit
                && s.vat_code == o.vat_code
        });
    if mirrored {
        Ok(())
    } else {
        Err(VoucherError::StornoLinesNotMirrored)
    }
}
