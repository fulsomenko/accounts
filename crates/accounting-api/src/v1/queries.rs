use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VoucherQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fiscal_year_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<u16>,
}

/// `from` and `to` are both inclusive instants.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AuditQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct YearQuery {
    pub fiscal_year_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct RangeQuery {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AsOfQuery {
    pub as_of: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct HuvudbokQuery {
    pub account: u16,
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VerifikationslistaQuery {
    pub fiscal_year_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voucher_query_omits_none_fields() {
        assert_eq!(
            serde_json::to_string(&VoucherQuery::default()).unwrap(),
            "{}"
        );
        assert_eq!(serde_json::to_string(&AuditQuery::default()).unwrap(), "{}");
    }

    #[test]
    fn test_verifikationslista_query_series_is_optional() {
        let id = Uuid::from_u128(3);
        let json = format!(r#"{{"fiscal_year_id":"{id}"}}"#);
        let q: VerifikationslistaQuery = serde_json::from_str(&json).unwrap();
        assert_eq!(q.series, None);
        assert_eq!(q.fiscal_year_id, id);
    }

    #[test]
    fn test_audit_query_keeps_inclusive_bounds_unchanged() {
        let at = DateTime::from_timestamp(1_700_000_000, 0).unwrap();
        let q = AuditQuery {
            from: Some(at),
            to: Some(at),
            limit: Some(5),
        };
        let back: AuditQuery = serde_json::from_str(&serde_json::to_string(&q).unwrap()).unwrap();
        assert_eq!(back, q);
    }
}
