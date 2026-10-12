use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct HealthResponse {
    pub status: String,
    pub instance_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl HealthResponse {
    pub fn ok(instance_id: Uuid, version: &str) -> Self {
        Self {
            status: "ok".to_string(),
            instance_id,
            version: Some(version.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_response_without_version_decodes_as_none() {
        let id = Uuid::from_u128(1);
        let json = format!(r#"{{"status":"ok","instance_id":"{id}"}}"#);
        let health: HealthResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(health.version, None);
    }

    #[test]
    fn test_health_response_ok_serializes_status_instance_id_and_version() {
        let id = Uuid::from_u128(1);
        let value = serde_json::to_value(HealthResponse::ok(id, "0.1.0")).unwrap();
        assert_eq!(value["status"], "ok");
        assert_eq!(value["instance_id"], id.to_string());
        assert_eq!(value["version"], "0.1.0");
    }
}
