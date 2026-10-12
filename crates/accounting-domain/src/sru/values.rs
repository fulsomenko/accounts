use super::table::{FieldSpec, SruDatatype};
use super::SruError;
use crate::money::Amount;
use crate::period::FiscalYear;
use chrono::NaiveDate;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::RoundingStrategy;

/// A value of one `#UPPGIFT` record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    Amount(i64),
    Date(NaiveDate),
    Flag,
}

/// Field values in table order, zero amounts omitted.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FieldValues(pub Vec<(u16, FieldValue)>);

impl FieldValues {
    pub fn get(&self, code: u16) -> Option<&FieldValue> {
        self.0.iter().find(|(c, _)| *c == code).map(|(_, v)| v)
    }

    /// The amount of `code`, zero when the field is absent.
    pub fn amount(&self, code: u16) -> i64 {
        match self.get(code) {
            Some(FieldValue::Amount(v)) => *v,
            _ => 0,
        }
    }
}

pub(super) fn date_rule(name: &str, year: &FiscalYear) -> Option<FieldValue> {
    match name {
        "year_start" => Some(FieldValue::Date(year.start())),
        "year_end" => Some(FieldValue::Date(year.end())),
        _ => None,
    }
}

/// Rounds half away from zero to whole kronor.
pub(super) fn round_kronor(code: u16, amount: Amount) -> Result<i64, SruError> {
    amount
        .as_decimal()
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_i64()
        .ok_or(SruError::AmountOutOfRange { code })
}

/// Zero is omitted; a negative value in a `Numeriskt_B` field is an error.
pub(super) fn amount_value(spec: &FieldSpec, value: i64) -> Result<Option<FieldValue>, SruError> {
    if value == 0 {
        return Ok(None);
    }
    if value < 0 && spec.datatype == SruDatatype::NumeriskB {
        return Err(SruError::NegativeNotAllowed {
            code: spec.code,
            value,
        });
    }
    Ok(Some(FieldValue::Amount(value)))
}
