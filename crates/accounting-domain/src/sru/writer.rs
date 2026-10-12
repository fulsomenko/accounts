use super::latin1::{check_string_value, encode_line};
use super::period::BlankettPeriod;
use super::values::{FieldValue, FieldValues};
use super::SruError;
use crate::org_number::OrgNumber;
use chrono::NaiveDateTime;
use std::fmt;

const EOL: &[u8] = b"\r\n";
const STAMP: &str = "%Y%m%d %H%M%S";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SruSender {
    pub org_number: OrgNumber,
    pub name: String,
    pub postnr: String,
    pub postort: String,
    pub adress: Option<String>,
    pub kontakt: Option<String>,
    pub email: Option<String>,
    pub telefon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoSru {
    pub created: NaiveDateTime,
    pub program: String,
    pub sender: SruSender,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlankettKind {
    Ink2,
    Ink2R,
    Ink2S,
}

impl fmt::Display for BlankettKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BlankettKind::Ink2 => "INK2",
            BlankettKind::Ink2R => "INK2R",
            BlankettKind::Ink2S => "INK2S",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blankett {
    pub kind: BlankettKind,
    pub period: BlankettPeriod,
    pub org_number: OrgNumber,
    pub name: String,
    pub created: NaiveDateTime,
    pub values: FieldValues,
}

/// INFO.SRU bytes, ISO-8859-1 with CRLF records.
pub fn write_info(info: &InfoSru) -> Result<Vec<u8>, SruError> {
    let mut lines = vec![
        "#DATABESKRIVNING_START".to_string(),
        "#PRODUKT SRU".to_string(),
        format!("#SKAPAD {}", info.created.format(STAMP)),
        format!("#PROGRAM {}", check_string_value(&info.program)?),
        "#FILNAMN BLANKETTER.SRU".to_string(),
        "#DATABESKRIVNING_SLUT".to_string(),
        "#MEDIELEV_START".to_string(),
    ];
    sender_lines(&info.sender, &mut lines)?;
    lines.push("#MEDIELEV_SLUT".to_string());
    encode_lines(&lines)
}

fn sender_lines(sender: &SruSender, lines: &mut Vec<String>) -> Result<(), SruError> {
    lines.push(format!("#ORGNR {}", sru_orgnr(&sender.org_number)));
    lines.push(format!("#NAMN {}", check_string_value(&sender.name)?));
    if let Some(adress) = &sender.adress {
        lines.push(format!("#ADRESS {}", check_string_value(adress)?));
    }
    lines.push(format!("#POSTNR {}", check_postnr(&sender.postnr)?));
    lines.push(format!("#POSTORT {}", check_string_value(&sender.postort)?));
    let optional = [
        ("KONTAKT", &sender.kontakt),
        ("EMAIL", &sender.email),
        ("TELEFON", &sender.telefon),
    ];
    for (record, value) in optional {
        if let Some(value) = value {
            lines.push(format!("#{record} {}", check_string_value(value)?));
        }
    }
    Ok(())
}

/// BLANKETTER.SRU bytes: the blocks in the given order, then `#FIL_SLUT`.
pub fn write_blanketter(blocks: &[Blankett]) -> Result<Vec<u8>, SruError> {
    let mut lines = Vec::new();
    for block in blocks {
        block_lines(block, &mut lines)?;
    }
    lines.push("#FIL_SLUT".to_string());
    encode_lines(&lines)
}

fn block_lines(block: &Blankett, lines: &mut Vec<String>) -> Result<(), SruError> {
    lines.push(format!("#BLANKETT {}-{}", block.kind, block.period));
    lines.push(format!(
        "#IDENTITET {} {}",
        sru_orgnr(&block.org_number),
        block.created.format(STAMP)
    ));
    if block.kind != BlankettKind::Ink2 {
        lines.push(format!("#NAMN {}", check_string_value(&block.name)?));
    }
    for (code, value) in &block.values.0 {
        lines.push(format!("#UPPGIFT {code} {}", render(value)));
    }
    lines.push("#BLANKETTSLUT".to_string());
    Ok(())
}

fn render(value: &FieldValue) -> String {
    match value {
        FieldValue::Amount(v) => v.to_string(),
        FieldValue::Date(d) => d.format("%Y%m%d").to_string(),
        FieldValue::Flag => "X".to_string(),
    }
}

fn encode_lines(lines: &[String]) -> Result<Vec<u8>, SruError> {
    let mut out = Vec::new();
    for line in lines {
        out.extend(encode_line(line)?);
        out.extend_from_slice(EOL);
    }
    Ok(out)
}

fn check_postnr(postnr: &str) -> Result<&str, SruError> {
    let valid = postnr.len() == 5 && postnr.bytes().all(|b| b.is_ascii_digit());
    if valid {
        return Ok(postnr);
    }
    Err(SruError::InvalidPostnummer(postnr.to_string()))
}

fn sru_orgnr(org: &OrgNumber) -> String {
    format!("16{}", org.digits())
}
