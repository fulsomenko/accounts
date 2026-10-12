use accounting_backend::locator::{file_extension, is_memory_locator, scheme_of};
use accounting_backend::{AccountingBackend, BackendFactory, BackendRegistry};
use accounting_core::{AccountingError, AccountingResult};
use async_trait::async_trait;
use std::sync::Arc;

struct StubFactory {
    name: &'static str,
    prefix: &'static str,
}

#[async_trait]
impl BackendFactory for StubFactory {
    fn name(&self) -> &str {
        self.name
    }

    fn matches_locator(&self, locator: &str) -> bool {
        locator.starts_with(self.prefix)
    }

    async fn create(&self, locator: &str) -> AccountingResult<Arc<dyn AccountingBackend>> {
        Err(AccountingError::InvalidInput {
            message: format!("{} factory reached with {locator}", self.name),
        })
    }
}

fn stub(name: &'static str, prefix: &'static str) -> Box<dyn BackendFactory> {
    Box::new(StubFactory { name, prefix })
}

#[test]
fn test_registry_is_empty_when_no_factories_registered() {
    let registry = BackendRegistry::new();
    assert!(registry.is_empty());
    assert!(registry.names().is_empty());
}

#[test]
fn test_registry_for_name_first_registration_wins() {
    let mut registry = BackendRegistry::new();
    registry.register(stub("memory", "a:"));
    registry.register(stub("memory", "b:"));
    let found = registry.for_name("memory").expect("registered");
    assert!(found.matches_locator("a:x"));
    assert!(!found.matches_locator("b:x"));
    assert!(registry.for_name("sqlite").is_none());
}

#[test]
fn test_registry_for_locator_first_match_wins() {
    let mut registry = BackendRegistry::new();
    registry.register(stub("first", "x:"));
    registry.register(stub("second", "x:"));
    assert_eq!(registry.for_locator("x:1").expect("match").name(), "first");
    assert!(registry.for_locator("y:1").is_none());
}

#[tokio::test]
async fn test_registry_open_unknown_locator_returns_invalid_input_listing_names() {
    let mut registry = BackendRegistry::new();
    registry.register(stub("memory", "memory:"));
    registry.register(stub("sqlite", "sqlite:"));
    let err = registry.open("books.json").await.err().expect("no match");
    assert!(matches!(err, AccountingError::InvalidInput { .. }));
    let msg = err.to_string();
    assert!(msg.contains("books.json"), "{msg}");
    assert!(msg.contains("memory") && msg.contains("sqlite"), "{msg}");
}

#[test]
fn test_scheme_of_matches_kanban_rules() {
    assert_eq!(scheme_of("http://x"), Some("http"));
    assert_eq!(scheme_of("C:\\x"), None);
    assert_eq!(scheme_of("./a://b"), None);
    assert_eq!(scheme_of("memory:"), None);
}

#[test]
fn test_is_memory_locator_requires_prefix() {
    assert!(is_memory_locator("memory:"));
    assert!(is_memory_locator("memory:books"));
    assert!(!is_memory_locator("memory.db"));
}

#[test]
fn test_file_extension_is_lowercased_and_none_for_remote() {
    assert_eq!(file_extension("Books.SQLITE"), Some("sqlite".to_string()));
    assert_eq!(file_extension("https://h/x.db"), None);
    assert_eq!(file_extension("memory:x.db"), None);
}
