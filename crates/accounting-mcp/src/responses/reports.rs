use accounting_domain::moms::Momsdeklaration;
use serde::Serialize;
use std::collections::BTreeMap;

/// VAT declaration boxes for a period.
#[derive(Debug, Serialize)]
pub struct MomsResponse {
    pub period_start: String,
    pub period_end: String,
    pub boxes: BTreeMap<String, String>,
    pub box_49: String,
}

impl From<&Momsdeklaration> for MomsResponse {
    fn from(m: &Momsdeklaration) -> Self {
        Self {
            period_start: m.period.start.to_string(),
            period_end: m.period.end.to_string(),
            boxes: m
                .boxes
                .iter()
                .filter(|(_, v)| !v.is_zero())
                .map(|(r, v)| (r.to_string(), v.to_string()))
                .collect(),
            box_49: m.box_49.to_string(),
        }
    }
}
