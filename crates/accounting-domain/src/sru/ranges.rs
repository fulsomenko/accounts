use super::table::table_err;
use super::SruError;
use crate::account_number::AccountNumber;
use crate::codes::SruCode;
use std::sync::OnceLock;

const HEADER: &str = "sru;first;last;excluded";

/// What an account range does in the INK2 räkenskapsschema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeKind {
    Field(SruCode),
    /// The year booking (8990-8999); skipped, årets resultat is computed instead.
    Closing,
    /// Accounts an aktiebolag does not use; refused when they carry a balance.
    NotAb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Row {
    first: u16,
    last: u16,
    kind: RangeKind,
}

/// BAS account ranges mapped to INK2R field codes, non-overlapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RangeTable {
    rows: Vec<Row>,
}

impl RangeTable {
    pub fn parse(csv: &str) -> Result<Self, SruError> {
        let mut rows: Vec<Row> = Vec::new();
        let mut header_seen = false;
        for (index, raw) in csv.lines().enumerate() {
            let line = index + 1;
            if raw.starts_with('#') || raw.trim().is_empty() {
                continue;
            }
            if !header_seen {
                if raw != HEADER {
                    return Err(table_err(line, format!("expected header '{HEADER}'")));
                }
                header_seen = true;
                continue;
            }
            let row = parse_row(raw, line)?;
            if let Some(clash) = rows
                .iter()
                .find(|r| r.first <= row.last && row.first <= r.last)
            {
                let message = format!(
                    "range {}-{} overlaps {}-{}",
                    row.first, row.last, clash.first, clash.last
                );
                return Err(table_err(line, message));
            }
            rows.push(row);
        }
        Ok(RangeTable { rows })
    }

    /// The bundled BAS 2026 to INK2 mapping.
    pub fn ink2() -> Result<Self, SruError> {
        Self::parse(include_str!("../../data/bas2026_ink2.csv"))
    }

    /// `None` when no range covers `account`.
    pub fn kind_of(&self, account: AccountNumber) -> Option<RangeKind> {
        let n = account.get();
        self.rows
            .iter()
            .find(|r| r.first <= n && n <= r.last)
            .map(|r| r.kind)
    }

    pub fn field_of(&self, account: AccountNumber) -> Option<SruCode> {
        match self.kind_of(account) {
            Some(RangeKind::Field(code)) => Some(code),
            _ => None,
        }
    }
}

/// The INK2R field code of `account` in the bundled mapping.
pub fn account_to_sru(account: AccountNumber) -> Option<SruCode> {
    static TABLE: OnceLock<Option<RangeTable>> = OnceLock::new();
    TABLE
        .get_or_init(|| RangeTable::ink2().ok())
        .as_ref()
        .and_then(|t| t.field_of(account))
}

fn parse_row(raw: &str, line: usize) -> Result<Row, SruError> {
    let cols: Vec<&str> = raw.split(';').collect();
    let [sru, first, last, excluded] = cols[..] else {
        return Err(table_err(
            line,
            format!("expected 4 columns, got {}", cols.len()),
        ));
    };
    let first = parse_number(first, line)?;
    let last = parse_number(last, line)?;
    if first > last {
        return Err(table_err(line, format!("range {first}-{last} is reversed")));
    }
    Ok(Row {
        first,
        last,
        kind: parse_kind(sru, excluded, line)?,
    })
}

fn parse_number(raw: &str, line: usize) -> Result<u16, SruError> {
    raw.parse::<u16>()
        .ok()
        .filter(|n| (AccountNumber::MIN..=AccountNumber::MAX).contains(n))
        .ok_or_else(|| table_err(line, format!("invalid account number '{raw}'")))
}

fn parse_kind(sru: &str, excluded: &str, line: usize) -> Result<RangeKind, SruError> {
    match (sru, excluded) {
        ("", "closing") => Ok(RangeKind::Closing),
        ("", "not_ab") => Ok(RangeKind::NotAb),
        (code, "") => code
            .parse::<u16>()
            .ok()
            .and_then(|c| SruCode::new(c).ok())
            .map(RangeKind::Field)
            .ok_or_else(|| table_err(line, format!("invalid SRU code '{code}'"))),
        _ => Err(table_err(
            line,
            "a row has either an sru code or an excluded marker".into(),
        )),
    }
}
