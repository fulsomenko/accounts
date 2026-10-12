use accounting_backend::{StorageError, StorageResult};
use accounting_domain::period::FiscalYearStatus;
use accounting_domain::{Amount, MomsRuta};
use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fmt::Display;
use uuid::Uuid;

const DATE_FORMAT: &str = "%Y-%m-%d";

pub(crate) fn map_sqlx(e: sqlx::Error) -> StorageError {
    match &e {
        sqlx::Error::Database(db) => {
            classify_code(db.code().and_then(|c| c.parse::<i32>().ok()), db.message())
        }
        sqlx::Error::Decode(_)
        | sqlx::Error::ColumnDecode { .. }
        | sqlx::Error::ColumnNotFound(_)
        | sqlx::Error::RowNotFound
        | sqlx::Error::TypeNotFound { .. } => StorageError::Corrupt(e.to_string()),
        _ => StorageError::Unavailable(e.to_string()),
    }
}

/// Classifies by the primary result code (low byte of the extended code), because
/// sqlx reports a trigger abort as `ErrorKind::Other`.
pub(crate) fn classify_code(code: Option<i32>, message: &str) -> StorageError {
    match code.map(|c| c & 0xFF) {
        Some(19) => StorageError::Conflict(message.to_owned()),
        Some(11) | Some(26) => StorageError::Corrupt(message.to_owned()),
        _ => StorageError::Unavailable(message.to_owned()),
    }
}

pub(crate) fn corrupt(label: &str, e: impl Display) -> StorageError {
    StorageError::Corrupt(format!("{label}: {e}"))
}

pub(crate) fn p_uuid(s: &str) -> StorageResult<Uuid> {
    Uuid::parse_str(s).map_err(|e| corrupt("uuid", e))
}

pub(crate) fn p_date(s: &str) -> StorageResult<NaiveDate> {
    NaiveDate::parse_from_str(s, DATE_FORMAT).map_err(|e| corrupt("date", e))
}

pub(crate) fn f_date(d: NaiveDate) -> String {
    d.format(DATE_FORMAT).to_string()
}

pub(crate) fn p_ts(s: &str) -> StorageResult<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|t| t.with_timezone(&Utc))
        .map_err(|e| corrupt("timestamp", e))
}

pub(crate) fn f_ts(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

pub(crate) fn p_enum<T: DeserializeOwned>(s: &str, label: &str) -> StorageResult<T> {
    serde_json::from_value(serde_json::Value::String(s.to_owned())).map_err(|e| corrupt(label, e))
}

pub(crate) fn f_enum<T: Serialize>(v: &T, label: &str) -> StorageResult<String> {
    match serde_json::to_value(v) {
        Ok(serde_json::Value::String(s)) => Ok(s),
        Ok(_) => Err(corrupt(label, "did not serialise to a JSON string")),
        Err(e) => Err(corrupt(label, e)),
    }
}

pub(crate) fn p_amount(ore: i64) -> Amount {
    Amount::from_ore(ore)
}

pub(crate) fn f_amount(a: Amount) -> StorageResult<i64> {
    a.to_ore()
        .ok_or_else(|| StorageError::Conflict("amount exceeds the storable range".into()))
}

pub(crate) fn f_vat_box(b: Option<MomsRuta>) -> Option<i64> {
    b.map(|r| i64::from(r.code()))
}

pub(crate) fn p_vat_box(code: Option<i64>) -> StorageResult<Option<MomsRuta>> {
    code.map(|c| {
        u8::try_from(c)
            .ok()
            .and_then(MomsRuta::from_code)
            .ok_or_else(|| corrupt("vat_box", c))
    })
    .transpose()
}

pub(crate) fn f_status(s: FiscalYearStatus) -> &'static str {
    match s {
        FiscalYearStatus::Open => "Open",
        FiscalYearStatus::Closed => "Closed",
    }
}

pub(crate) fn p_status(s: &str) -> StorageResult<FiscalYearStatus> {
    match s {
        "Open" => Ok(FiscalYearStatus::Open),
        "Closed" => Ok(FiscalYearStatus::Closed),
        other => Err(corrupt("fiscal year status", other)),
    }
}

pub(crate) fn p_seq(seq: i64) -> StorageResult<u32> {
    u32::try_from(seq).map_err(|e| corrupt("seq", e))
}
