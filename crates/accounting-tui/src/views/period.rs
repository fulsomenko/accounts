use accounting_domain::ids::FiscalYearId;
use accounting_domain::moms::{moms_period_containing, moms_periods_in_year};
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::DateRange;
use accounting_domain::settings::VatPeriod;
use chrono::NaiveDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Period {
    FiscalYear(FiscalYearId),
    Moms { start: NaiveDate, end: NaiveDate },
    AsOf(NaiveDate),
    Range { from: NaiveDate, to: NaiveDate },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum PeriodError {
    #[error("from {from} is after to {to}")]
    Inverted { from: NaiveDate, to: NaiveDate },
    #[error("invalid date '{0}', use YYYY-MM-DD")]
    Unparseable(String),
}

#[derive(Debug, Clone)]
pub(crate) struct PeriodSelector {
    years: Vec<FiscalYear>,
    vat_period: Option<VatPeriod>,
    today: NaiveDate,
    year: usize,
    current: Period,
}

pub(crate) fn anchor(year: &FiscalYear, today: NaiveDate) -> NaiveDate {
    if year.contains(today) {
        today
    } else {
        year.end()
    }
}

impl PeriodSelector {
    /// Starts on the fiscal year containing `today`, else the latest year; `None` without years.
    pub fn new(
        mut years: Vec<FiscalYear>,
        vat_period: Option<VatPeriod>,
        today: NaiveDate,
    ) -> Option<Self> {
        years.sort_by_key(|y| y.start());
        let year = years
            .iter()
            .position(|y| y.contains(today))
            .or_else(|| years.len().checked_sub(1))?;
        let current = Period::FiscalYear(years[year].id());
        Some(Self {
            years,
            vat_period,
            today,
            year,
            current,
        })
    }

    pub fn current(&self) -> &Period {
        &self.current
    }

    pub fn selected_year(&self) -> &FiscalYear {
        &self.years[self.year]
    }

    pub fn year_by_id(&self, id: FiscalYearId) -> Option<&FiscalYear> {
        self.years.iter().find(|y| y.id() == id)
    }

    pub fn use_fiscal_year(&mut self) {
        self.current = Period::FiscalYear(self.selected_year().id());
    }

    pub fn use_as_of(&mut self) {
        self.current = Period::AsOf(anchor(self.selected_year(), self.today));
    }

    /// False, leaving the selection unchanged, when the company is momsbefriad.
    pub fn use_vat_period(&mut self) -> bool {
        let Some(vat) = self.vat_period else {
            return false;
        };
        let date = anchor(self.selected_year(), self.today);
        match moms_period_containing(date, vat, self.selected_year()) {
            Ok(range) => {
                self.current = Period::Moms {
                    start: range.start,
                    end: range.end,
                };
                true
            }
            Err(_) => false,
        }
    }

    pub fn previous(&mut self) -> bool {
        self.step(false)
    }

    pub fn next(&mut self) -> bool {
        self.step(true)
    }

    pub fn set_as_of(&mut self, date: NaiveDate) {
        self.select_year_containing(date);
        self.current = Period::AsOf(date);
    }

    pub fn set_range(&mut self, from: NaiveDate, to: NaiveDate) -> Result<(), PeriodError> {
        if to < from {
            return Err(PeriodError::Inverted { from, to });
        }
        self.select_year_containing(from);
        self.current = Period::Range { from, to };
        Ok(())
    }

    /// `YYYY-MM-DD` is an as-of date, `YYYY-MM-DD..YYYY-MM-DD` a range.
    pub fn parse_input(text: &str) -> Result<Period, PeriodError> {
        let text = text.trim();
        match text.split_once("..") {
            Some((from, to)) => {
                let (from, to) = (parse_date(from)?, parse_date(to)?);
                if to < from {
                    return Err(PeriodError::Inverted { from, to });
                }
                Ok(Period::Range { from, to })
            }
            None => parse_date(text).map(Period::AsOf),
        }
    }

    fn select_year_containing(&mut self, date: NaiveDate) {
        if let Some(index) = self.years.iter().position(|y| y.contains(date)) {
            self.year = index;
        }
    }

    fn step(&mut self, forward: bool) -> bool {
        match self.current {
            Period::Moms { .. } => self.step_vat(forward),
            Period::AsOf(_) => self.step_year(forward, Self::use_as_of),
            Period::FiscalYear(_) | Period::Range { .. } => {
                self.step_year(forward, Self::use_fiscal_year)
            }
        }
    }

    fn step_year(&mut self, forward: bool, apply: fn(&mut Self)) -> bool {
        let target = if forward {
            self.year.checked_add(1).filter(|i| *i < self.years.len())
        } else {
            self.year.checked_sub(1)
        };
        let Some(index) = target else {
            return false;
        };
        self.year = index;
        apply(self);
        true
    }

    fn vat_periods(&self) -> Vec<DateRange> {
        let Some(vat) = self.vat_period else {
            return Vec::new();
        };
        let all: Vec<DateRange> = self
            .years
            .iter()
            .flat_map(|y| moms_periods_in_year(y, vat))
            .collect();
        let reached: Vec<DateRange> = all
            .iter()
            .copied()
            .filter(|p| p.start <= self.today)
            .collect();
        if reached.is_empty() {
            all
        } else {
            reached
        }
    }

    fn step_vat(&mut self, forward: bool) -> bool {
        let Period::Moms { start, .. } = self.current else {
            return false;
        };
        let periods = self.vat_periods();
        let Some(position) = periods.iter().position(|p| p.start == start) else {
            return false;
        };
        let target = if forward {
            position.checked_add(1)
        } else {
            position.checked_sub(1)
        };
        let Some(next) = target.and_then(|i| periods.get(i)) else {
            return false;
        };
        self.select_year_containing(next.start);
        self.current = Period::Moms {
            start: next.start,
            end: next.end,
        };
        true
    }
}

fn parse_date(text: &str) -> Result<NaiveDate, PeriodError> {
    let text = text.trim();
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map_err(|_| PeriodError::Unparseable(text.to_string()))
}
