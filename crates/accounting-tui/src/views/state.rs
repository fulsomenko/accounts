use super::period::{Period, PeriodSelector};
use super::{FiscalYearsViewModel, HuvudbokViewModel, LoadRequest, LoadedView};
use accounting_domain::reports::DateRange;
use accounting_domain::AccountNumber;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReportKind {
    Saldobalans,
    ResultatRakning,
    BalansRakning,
    Moms,
}

impl ReportKind {
    pub const ALL: [ReportKind; 4] = [
        ReportKind::Saldobalans,
        ReportKind::ResultatRakning,
        ReportKind::BalansRakning,
        ReportKind::Moms,
    ];

    pub fn title(self) -> &'static str {
        match self {
            ReportKind::Saldobalans => "Saldobalans",
            ReportKind::ResultatRakning => "Resultaträkning",
            ReportKind::BalansRakning => "Balansräkning",
            ReportKind::Moms => "Moms",
        }
    }

    pub fn step(self, forward: bool) -> ReportKind {
        let count = Self::ALL.len();
        let index = Self::ALL.iter().position(|k| *k == self).unwrap_or(0);
        let next = if forward {
            (index + 1) % count
        } else {
            (index + count - 1) % count
        };
        Self::ALL[next]
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ReportsState {
    pub kind: ReportKind,
    pub selector: PeriodSelector,
    pub last: Option<LoadRequest>,
    pub loaded: Option<LoadedView>,
    pub input: Option<String>,
}

impl ReportsState {
    pub fn new(selector: PeriodSelector) -> Self {
        Self {
            kind: ReportKind::Saldobalans,
            selector,
            last: None,
            loaded: None,
            input: None,
        }
    }

    /// Points the selector at the period type the current report is keyed by;
    /// false when that period does not exist (momsbefriad company on Moms).
    pub fn align_period(&mut self) -> bool {
        match self.kind {
            ReportKind::Saldobalans | ReportKind::ResultatRakning => {
                self.selector.use_fiscal_year();
                true
            }
            ReportKind::BalansRakning => {
                self.selector.use_as_of();
                true
            }
            ReportKind::Moms => self.selector.use_vat_period(),
        }
    }

    pub fn request(&self) -> Option<LoadRequest> {
        match (self.kind, self.selector.current()) {
            (ReportKind::Saldobalans, Period::FiscalYear(id)) => {
                Some(LoadRequest::Saldobalans(*id))
            }
            (ReportKind::ResultatRakning, Period::FiscalYear(id)) => {
                Some(LoadRequest::ResultatRakning(*id))
            }
            (ReportKind::BalansRakning, Period::AsOf(date)) => {
                Some(LoadRequest::BalansRakning(*date))
            }
            (ReportKind::Moms, Period::Moms { start, end }) => Some(LoadRequest::Moms(DateRange {
                start: *start,
                end: *end,
            })),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct HuvudbokState {
    pub account: AccountNumber,
    pub selector: PeriodSelector,
    pub last: Option<LoadRequest>,
    pub loaded: Option<HuvudbokViewModel>,
    pub input: Option<String>,
}

impl HuvudbokState {
    pub fn new(account: AccountNumber, selector: PeriodSelector) -> Self {
        Self {
            account,
            selector,
            last: None,
            loaded: None,
            input: None,
        }
    }

    pub fn request(&self) -> Option<LoadRequest> {
        let account = self.account;
        match self.selector.current() {
            Period::FiscalYear(id) => {
                let year = self.selector.year_by_id(*id)?;
                Some(LoadRequest::Huvudbok {
                    account,
                    from: year.start(),
                    to: year.end(),
                })
            }
            Period::Range { from, to } => Some(LoadRequest::Huvudbok {
                account,
                from: *from,
                to: *to,
            }),
            Period::AsOf(_) | Period::Moms { .. } => None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct FiscalYearsState {
    pub loaded: Option<FiscalYearsViewModel>,
}
