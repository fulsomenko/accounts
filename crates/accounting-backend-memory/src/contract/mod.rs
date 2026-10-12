//! Backend-agnostic contract cases. Each `pub async fn contract_*` takes an async factory
//! returning a fresh, empty backend and uses only port methods.

pub mod audit;
pub mod close_year;
pub mod drafts;
pub mod fixture;
pub mod import;
pub mod macros;
pub mod master_data;
pub mod numbering;
pub mod period;
pub mod queries;
pub mod storno;
