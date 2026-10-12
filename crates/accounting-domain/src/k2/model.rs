use super::AmountMap;
use crate::money::Amount;
use crate::org_number::OrgNumber;
use crate::period::FiscalYear;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::ops::Add;

/// Texts and figures the books do not hold.
#[derive(Debug, Clone, PartialEq)]
pub struct K2Input {
    pub allmant_om_verksamheten: String,
    pub vasentliga_handelser: String,
    pub medelantal_anstallda: u32,
    pub medelantal_anstallda_foregaende: Option<u32>,
    pub utdelning: Amount,
    pub styrelse: Vec<String>,
}

/// A statement value for the current year and, when the books have one, the previous year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Column {
    pub current: Amount,
    pub previous: Option<Amount>,
}

impl Column {
    pub const ZERO: Column = Column {
        current: Amount::ZERO,
        previous: None,
    };

    pub fn is_zero(&self) -> bool {
        self.current.is_zero() && self.previous.is_none_or(|p| p.is_zero())
    }
}

impl Add for Column {
    type Output = Column;

    fn add(self, rhs: Column) -> Column {
        Column {
            current: self.current + rhs.current,
            previous: match (self.previous, rhs.previous) {
                (Some(a), Some(b)) => Some(a + b),
                (a, b) => a.or(b),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum StatementRow {
    Heading(&'static str),
    Post {
        label: &'static str,
        note: Option<u8>,
        value: Column,
    },
    Sum {
        label: &'static str,
        value: Column,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub rows: Vec<StatementRow>,
}

impl Statement {
    /// The value of the first Post or Sum row with `label`.
    pub fn value_of(&self, label: &str) -> Option<Column> {
        self.rows.iter().find_map(|row| match row {
            StatementRow::Post {
                label: l, value, ..
            }
            | StatementRow::Sum { label: l, value }
                if *l == label =>
            {
                Some(*value)
            }
            _ => None,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FlerarsRad {
    pub year_end: NaiveDate,
    pub nettoomsattning: Amount,
    pub resultat_efter_finansiella_poster: Amount,
    pub soliditet_procent: Option<Decimal>,
}

/// One row of "Förändringar i eget kapital", one column per 4.12 equity post.
#[derive(Debug, Clone, PartialEq)]
pub struct EgetKapitalRorelse {
    pub label: &'static str,
    pub aktiekapital: Amount,
    pub ej_registrerat_aktiekapital: Amount,
    pub bunden_overkursfond: Amount,
    pub uppskrivningsfond: Amount,
    pub reservfond: Amount,
    pub fri_overkursfond: Amount,
    pub balanserat: Amount,
    pub arets_resultat: Amount,
}

impl EgetKapitalRorelse {
    pub fn columns(&self) -> [Amount; 8] {
        [
            self.aktiekapital,
            self.ej_registrerat_aktiekapital,
            self.bunden_overkursfond,
            self.uppskrivningsfond,
            self.reservfond,
            self.fri_overkursfond,
            self.balanserat,
            self.arets_resultat,
        ]
    }

    pub fn from_columns(label: &'static str, c: [Amount; 8]) -> Self {
        Self {
            label,
            aktiekapital: c[0],
            ej_registrerat_aktiekapital: c[1],
            bunden_overkursfond: c[2],
            uppskrivningsfond: c[3],
            reservfond: c[4],
            fri_overkursfond: c[5],
            balanserat: c[6],
            arets_resultat: c[7],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultatdisposition {
    pub balanserat: Amount,
    pub fri_overkursfond: Amount,
    pub arets_resultat: Amount,
    pub utdelning: Amount,
    pub i_ny_rakning: Amount,
}

#[derive(Debug, Clone, PartialEq)]
pub struct K2Document {
    pub company_name: String,
    pub org_number: OrgNumber,
    pub year: FiscalYear,
    pub previous_year: Option<FiscalYear>,
    pub input: K2Input,
    pub flerarsoversikt: Vec<FlerarsRad>,
    pub eget_kapital: Vec<EgetKapitalRorelse>,
    pub resultatdisposition: Resultatdisposition,
    pub resultatrakning: Statement,
    pub balansrakning: Statement,
}

/// Balances and movement of one fiscal year, with the 2097 balance at the preceding year end.
#[derive(Debug, Clone, PartialEq)]
pub struct YearData {
    pub year: FiscalYear,
    pub balances: AmountMap,
    pub movement: AmountMap,
    pub prior_2097: Amount,
}
