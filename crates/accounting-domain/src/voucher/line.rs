use crate::account_number::AccountNumber;
use crate::moms::VatCode;
use crate::money::Amount;
use serde::{Deserialize, Serialize};

/// One debit or credit posting on a voucher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoucherLine {
    pub account: AccountNumber,
    pub debit: Amount,
    pub credit: Amount,
    pub description: Option<String>,
    pub vat_code: Option<VatCode>,
}

impl VoucherLine {
    pub fn debit(account: AccountNumber, amount: Amount) -> Self {
        Self {
            account,
            debit: amount,
            credit: Amount::ZERO,
            description: None,
            vat_code: None,
        }
    }

    pub fn credit(account: AccountNumber, amount: Amount) -> Self {
        Self {
            account,
            debit: Amount::ZERO,
            credit: amount,
            description: None,
            vat_code: None,
        }
    }

    pub fn with_vat_code(self, code: VatCode) -> Self {
        Self {
            vat_code: Some(code),
            ..self
        }
    }

    pub fn with_description(self, text: &str) -> Self {
        Self {
            description: Some(text.to_string()),
            ..self
        }
    }

    /// debit - credit, the internal sign used by every projection.
    pub fn net(&self) -> Amount {
        self.debit - self.credit
    }

    /// The same line with debit and credit swapped (storno).
    pub fn mirrored(&self) -> Self {
        Self {
            debit: self.credit,
            credit: self.debit,
            ..self.clone()
        }
    }
}
