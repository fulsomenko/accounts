//! SIE 4E export: a document model, a writer and the mapping from the ledger.

mod encoding;
mod from_domain;
#[cfg(test)]
mod golden_tests;
mod import_checks;
mod lexer;
#[cfg(test)]
mod mapping_tests;
pub mod model;
mod opening_balance;
#[cfg(test)]
mod opening_balance_tests;
mod parser;
#[cfg(test)]
mod parser_tests;
mod records;
#[cfg(test)]
mod roundtrip_tests;
#[cfg(test)]
mod test_docs;
mod to_domain;
#[cfg(test)]
mod to_domain_tests;
mod writer;

pub use encoding::{from_cp437, to_cp437};
pub use from_domain::{build_sie4, GenInfo};
pub use model::{
    BalanceKind, Sie4Account, Sie4Balance, Sie4Document, Sie4Transaction, Sie4Voucher, Sie4Year,
};
pub use parser::{parse_sie4, Sie4ParseError};
pub use to_domain::{plan_import, ImportContext, ImportPlan, ImportedVoucher};
pub use writer::write_sie4;
