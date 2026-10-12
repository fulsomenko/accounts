mod boxes;
mod declaration;
mod labels;
mod period;
mod period_label;
mod reconcile;
mod ruta;
mod settlement;
mod vat_code;

#[cfg(test)]
mod tests;

use crate::account_number::AccountNumber;
use crate::ids::FiscalYearId;
use accounting_core::AccountingError;
use chrono::NaiveDate;

pub use boxes::{
    base_side, kronor, vat_amount_side, BoxSide, MOMSFORDRAN, MOMSREDOVISNING, ORESUTJAMNING,
    VAT_ACCOUNT_RANGE,
};
pub use declaration::Momsdeklaration;
pub use labels::moms_ruta_label;
pub use period::{moms_period_containing, moms_periods_in_year};
pub use period_label::{parse_moms_period, MomsPeriod};
pub use reconcile::MomsReconciliation;
pub use ruta::MomsRuta;
pub use vat_code::VatCode;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MomsError {
    #[error("{date} is outside fiscal year {year}")]
    DateOutsideYear { date: NaiveDate, year: FiscalYearId },
    #[error("account {account} is not in the chart")]
    UnknownAccount { account: AccountNumber },
    #[error("account {account} has vat_box {ruta:?}, which is not a VAT-amount box")]
    NonAmountVatBox {
        account: AccountNumber,
        ruta: MomsRuta,
    },
}

impl From<MomsError> for AccountingError {
    fn from(err: MomsError) -> Self {
        AccountingError::InvalidInput {
            message: err.to_string(),
        }
    }
}
