use std::fmt;

const CONSEQUENCES: &str = "Writes it has no route for fail with an upgrade message, and \
     rules added in newer releases may not be enforced. Upgrade the server to clear this warning.";

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompatibilityNotice {
    OlderServer {
        url: String,
        server_version: String,
        client_version: String,
    },
    /// `reported` is `None` when `/health` has no `version`, `Some` when it has one this
    /// client cannot parse.
    UnknownServerVersion {
        url: String,
        reported: Option<String>,
        client_version: String,
    },
}

impl fmt::Display for CompatibilityNotice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OlderServer {
                url,
                server_version,
                client_version,
            } => write!(
                f,
                "accounting server at {url} is v{server_version}, older than this client \
                 (v{client_version}). {CONSEQUENCES}"
            ),
            Self::UnknownServerVersion {
                url,
                reported: None,
                client_version,
            } => write!(
                f,
                "accounting server at {url} reports no version, so it predates this client \
                 (v{client_version}). {CONSEQUENCES}"
            ),
            Self::UnknownServerVersion {
                url,
                reported: Some(v),
                client_version,
            } => write!(
                f,
                "accounting server at {url} reports version '{v}', which this client \
                 (v{client_version}) cannot compare. {CONSEQUENCES}"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_names_url_and_both_versions_for_older_server() {
        let text = CompatibilityNotice::OlderServer {
            url: "http://h".into(),
            server_version: "0.1.0".into(),
            client_version: "0.2.0".into(),
        }
        .to_string();
        assert!(text.contains("http://h") && text.contains("v0.1.0") && text.contains("v0.2.0"));
    }

    #[test]
    fn test_display_distinguishes_missing_and_unparseable_versions() {
        let missing = CompatibilityNotice::UnknownServerVersion {
            url: "http://h".into(),
            reported: None,
            client_version: "0.2.0".into(),
        }
        .to_string();
        let junk = CompatibilityNotice::UnknownServerVersion {
            url: "http://h".into(),
            reported: Some("banana".into()),
            client_version: "0.2.0".into(),
        }
        .to_string();
        assert!(missing.contains("reports no version"));
        assert!(junk.contains("'banana'"));
    }
}
