use crate::account_number::AccountNumber;
use crate::money::Amount;
use serde::{Deserialize, Serialize};

/// Box 49 checked against the net movement on the 26xx VAT accounts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MomsReconciliation {
    pub box_49: Amount,
    pub vat_range_net: Amount,
    pub difference: Amount,
    pub unmapped_vat_accounts: Vec<AccountNumber>,
}

impl MomsReconciliation {
    pub fn is_reconciled(&self) -> bool {
        self.difference.is_zero() && self.unmapped_vat_accounts.is_empty()
    }
}
