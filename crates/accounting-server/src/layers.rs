use std::time::Duration;

pub const DEFAULT_BODY_LIMIT_BYTES: usize = 2 * 1024 * 1024;
pub const DEFAULT_REQUEST_TIMEOUT_SECS: u64 = 30;

#[derive(Debug, Clone)]
pub struct LayerConfig {
    pub body_limit_bytes: usize,
    /// `None` applies no timeout layer at all.
    pub timeout: Option<Duration>,
}

impl Default for LayerConfig {
    fn default() -> Self {
        Self {
            body_limit_bytes: DEFAULT_BODY_LIMIT_BYTES,
            timeout: Some(Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS)),
        }
    }
}

/// Parses `ACCOUNTING_REQUEST_TIMEOUT_SECS`. `0` disables the timeout; an unset
/// or unparseable value falls back to the default.
pub fn parse_request_timeout(raw: Option<&str>) -> Option<Duration> {
    match raw.and_then(|v| v.parse::<u64>().ok()) {
        Some(0) => None,
        Some(secs) => Some(Duration::from_secs(secs)),
        None => Some(Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS)),
    }
}

impl LayerConfig {
    pub fn from_env() -> Self {
        Self {
            timeout: parse_request_timeout(
                std::env::var("ACCOUNTING_REQUEST_TIMEOUT_SECS")
                    .ok()
                    .as_deref(),
            ),
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_timeout_zero_disables_timeout() {
        assert_eq!(parse_request_timeout(Some("0")), None);
    }

    #[test]
    fn test_request_timeout_unset_uses_default() {
        assert_eq!(
            parse_request_timeout(None),
            Some(Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS))
        );
    }
}
