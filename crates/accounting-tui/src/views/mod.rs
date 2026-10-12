mod balansrakning;
mod fiscal_years;
mod huvudbok;
mod load;
mod moms;
mod period;
#[cfg(test)]
mod period_tests;
mod reduce;
#[cfg(test)]
mod reduce_tests;
mod render;
mod resultatrakning;
mod saldobalans;
mod state;
mod table;
#[cfg(test)]
mod test_fixtures;

pub(crate) use balansrakning::BalansRakningViewModel;
pub(crate) use fiscal_years::FiscalYearsViewModel;
pub(crate) use huvudbok::HuvudbokViewModel;
pub(crate) use load::execute_load;
pub(crate) use moms::MomsViewModel;
pub(crate) use period::{Period, PeriodSelector};
pub(crate) use reduce::{reduce_fiscal_years, reduce_huvudbok, reduce_reports};
pub(crate) use render::{render_fiscal_years, render_huvudbok, render_reports};
pub(crate) use resultatrakning::ResultatRakningViewModel;
pub(crate) use saldobalans::SaldobalansViewModel;
pub(crate) use state::{FiscalYearsState, HuvudbokState, ReportKind, ReportsState};
pub(crate) use table::ReportTable;

use crate::keymap::ViewId;
use accounting_domain::reports::DateRange;
use accounting_domain::{AccountNumber, FiscalYearId};
use chrono::NaiveDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ViewAction {
    None,
    Unhandled,
    Load(LoadRequest),
    OpenPeriodInput,
    SwitchView(ViewId),
    Scroll { down: bool },
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LoadRequest {
    Saldobalans(FiscalYearId),
    ResultatRakning(FiscalYearId),
    BalansRakning(NaiveDate),
    Moms(DateRange),
    Huvudbok {
        account: AccountNumber,
        from: NaiveDate,
        to: NaiveDate,
    },
    FiscalYears,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LoadedView {
    Saldobalans(SaldobalansViewModel),
    ResultatRakning(ResultatRakningViewModel),
    BalansRakning(BalansRakningViewModel),
    Moms(MomsViewModel),
    Huvudbok(HuvudbokViewModel),
    FiscalYears(FiscalYearsViewModel),
}

impl LoadedView {
    pub fn table(&self) -> &ReportTable {
        match self {
            Self::Saldobalans(m) => &m.table,
            Self::ResultatRakning(m) => &m.table,
            Self::BalansRakning(m) => &m.table,
            Self::Moms(m) => &m.table,
            Self::Huvudbok(m) => &m.table,
            Self::FiscalYears(m) => &m.table,
        }
    }
}
