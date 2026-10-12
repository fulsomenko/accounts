//! K2 årsredovisning (BFNAR 2016:10): line mapping, statement builders and Markdown rendering.

mod balans;
mod br_line;
mod br_map;
mod build;
mod builder;
mod equity;
mod flerars;
mod mapping;
mod model;
pub mod render;
mod statement;
mod sums;

#[cfg(test)]
mod tests;

pub use br_line::{BrGroup, BrLine};
pub use br_map::{br_line_for, BR_MAP};
pub use build::build_k2;
pub use flerars::{flerarsoversikt, nettoomsattning_varierar, soliditet};
pub use mapping::{rr_line_for, LineRange, RrLine, RR_MAP};
pub use model::{
    Column, EgetKapitalRorelse, FlerarsRad, K2Document, K2Input, Resultatdisposition, Statement,
    StatementRow,
};
pub use render::render_markdown;
pub use statement::{balansrakning_k2, resultatrakning_k2};
pub use sums::BrInput;

use crate::account_number::AccountNumber;
use crate::money::Amount;
use std::collections::BTreeMap;

/// Account balances or movements in the internal sign (debit minus credit).
pub type AmountMap = BTreeMap<AccountNumber, Amount>;
