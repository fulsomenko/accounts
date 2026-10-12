use super::MomsRuta;
use crate::money::Amount;
use crate::voucher::VoucherLine;
use std::ops::RangeInclusive;

/// Which side of an account a positive box figure comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxSide {
    Credit,
    Debit,
}

pub const MOMSREDOVISNING: u16 = 2650;
pub const MOMSFORDRAN: u16 = 1650;
pub const ORESUTJAMNING: u16 = 3740;
pub const VAT_ACCOUNT_RANGE: RangeInclusive<u16> = 2600..=2649;

/// VAT-amount boxes: 48 is debit-normal, the other amount boxes credit-normal; non-amount boxes have none.
pub fn vat_amount_side(ruta: MomsRuta) -> Option<BoxSide> {
    match ruta {
        MomsRuta::R48 => Some(BoxSide::Debit),
        r if r.is_vat_amount_box() => Some(BoxSide::Credit),
        _ => None,
    }
}

/// Base boxes: 05, 35, 36, 39, 40, 41, 42 credit-normal; 20, 21, 22, 24, 50 debit-normal.
pub fn base_side(ruta: MomsRuta) -> Option<BoxSide> {
    match ruta {
        MomsRuta::R05
        | MomsRuta::R35
        | MomsRuta::R36
        | MomsRuta::R39
        | MomsRuta::R40
        | MomsRuta::R41
        | MomsRuta::R42 => Some(BoxSide::Credit),
        MomsRuta::R20 | MomsRuta::R21 | MomsRuta::R22 | MomsRuta::R24 | MomsRuta::R50 => {
            Some(BoxSide::Debit)
        }
        _ => None,
    }
}

/// Signed contribution of a line: credit - debit for Credit, debit - credit for Debit.
pub fn signed(line: &VoucherLine, side: BoxSide) -> Amount {
    match side {
        BoxSide::Credit => line.credit - line.debit,
        BoxSide::Debit => line.debit - line.credit,
    }
}

/// Whole kronor, truncated toward zero.
pub fn kronor(amount: Amount) -> Amount {
    Amount::new(amount.as_decimal().trunc())
}
