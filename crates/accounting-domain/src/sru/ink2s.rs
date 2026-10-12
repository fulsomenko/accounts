use super::table::{FieldRule, FieldSign, FieldSpec, FieldTable, SruDatatype};
use super::values::{amount_value, date_rule, FieldValue, FieldValues};
use super::SruError;
use crate::period::FiscalYear;
use std::collections::BTreeMap;

const UNSUPPORTED_INPUTS: [u16; 1] = [7672];
const INK2R_VINST: u16 = 7450;
const INK2R_FORLUST: u16 = 7550;
const INK2R_SKATT: u16 = 7528;
const INK2_OVERSKOTT: u16 = 7104;
const INK2_UNDERSKOTT: u16 = 7114;
const INK2S_OVERSKOTT: u16 = 7670;
const INK2S_UNDERSKOTT: u16 = 7770;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ink2sAnswers {
    pub uppdragstagare_bitratt: bool,
    pub reviderad: bool,
}

/// Whole-kronor values for INK2S input fields, keyed by field code.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ink2sAdjustments(pub BTreeMap<u16, i64>);

/// 7650/7750 copy 7450/7550, 7651 copies 7528, 7670/7770 =
/// sum(+ fields of 4.1..4.14) - sum(- fields of 4.1..4.14), flags from answers.
pub fn ink2s_values(
    table: &FieldTable,
    ink2r: &FieldValues,
    answers: Ink2sAnswers,
    adjustments: &Ink2sAdjustments,
    year: &FiscalYear,
) -> Result<FieldValues, SruError> {
    validate_adjustments(table, adjustments)?;
    let base = |spec: &FieldSpec| base_amount(spec, ink2r, adjustments);
    let total: i64 = table.fields.iter().map(|f| contribution(f, base(f))).sum();
    let mut out = Vec::new();
    for spec in &table.fields {
        let value = match &spec.rule {
            FieldRule::Rule(name) => rule_value(spec, name, total, base(spec), year)?,
            FieldRule::Flag(name) => flag_value(name, answers),
            _ => amount_value(spec, base(spec))?,
        };
        out.extend(value.map(|v| (spec.code, v)));
    }
    Ok(FieldValues(out))
}

/// INK2 page 1 draft: 7011, 7012, and 7104 (= 7670) or 7114 (= 7770).
pub fn ink2_values(ink2s: &FieldValues, year: &FiscalYear) -> FieldValues {
    let mut out = vec![
        (7011, FieldValue::Date(year.start())),
        (7012, FieldValue::Date(year.end())),
    ];
    for (from, to) in [
        (INK2S_OVERSKOTT, INK2_OVERSKOTT),
        (INK2S_UNDERSKOTT, INK2_UNDERSKOTT),
    ] {
        if let Some(value) = ink2s.get(from) {
            out.push((to, value.clone()));
        }
    }
    FieldValues(out)
}

fn validate_adjustments(
    table: &FieldTable,
    adjustments: &Ink2sAdjustments,
) -> Result<(), SruError> {
    for &code in adjustments.0.keys() {
        if UNSUPPORTED_INPUTS.contains(&code) {
            return Err(SruError::UnsupportedInput { code });
        }
        let is_input = table.get(code).is_some_and(|f| f.rule == FieldRule::Input);
        if !is_input {
            return Err(SruError::NotAnInputField { code });
        }
    }
    Ok(())
}

fn base_amount(spec: &FieldSpec, ink2r: &FieldValues, adjustments: &Ink2sAdjustments) -> i64 {
    match &spec.rule {
        FieldRule::Input => adjustments.0.get(&spec.code).copied().unwrap_or(0),
        FieldRule::Rule(name) => match name.as_str() {
            "arets_resultat_vinst" => ink2r.amount(INK2R_VINST),
            "arets_resultat_forlust" => ink2r.amount(INK2R_FORLUST),
            "bokford_skatt" => ink2r.amount(INK2R_SKATT),
            _ => 0,
        },
        _ => 0,
    }
}

/// The signed share of a field in the overskott/underskott total.
fn contribution(spec: &FieldSpec, amount: i64) -> i64 {
    let numeric = matches!(
        spec.datatype,
        SruDatatype::NumeriskA | SruDatatype::NumeriskB
    );
    match spec.sign {
        FieldSign::Plus if numeric => amount,
        FieldSign::Minus if numeric => -amount,
        _ => 0,
    }
}

fn rule_value(
    spec: &FieldSpec,
    name: &str,
    total: i64,
    base: i64,
    year: &FiscalYear,
) -> Result<Option<FieldValue>, SruError> {
    match name {
        "overskott" => amount_value(spec, total.max(0)),
        "underskott" => amount_value(spec, (-total).max(0)),
        "year_start" | "year_end" => Ok(date_rule(name, year)),
        _ => amount_value(spec, base),
    }
}

fn flag_value(name: &str, answers: Ink2sAnswers) -> Option<FieldValue> {
    let set = match name {
        "uppdragstagare_ja" => answers.uppdragstagare_bitratt,
        "uppdragstagare_nej" => !answers.uppdragstagare_bitratt,
        "revision_ja" => answers.reviderad,
        "revision_nej" => !answers.reviderad,
        _ => false,
    };
    set.then_some(FieldValue::Flag)
}
