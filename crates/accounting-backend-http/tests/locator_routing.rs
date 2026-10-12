use accounting_backend::BackendRegistry;
use accounting_backend_http::HttpBackendFactory;
use accounting_backend_memory::MemoryBackendFactory;

fn registry() -> BackendRegistry {
    let mut registry = BackendRegistry::new();
    registry.register(Box::new(MemoryBackendFactory));
    registry.register(Box::new(HttpBackendFactory));
    registry
}

fn name_for(registry: &BackendRegistry, locator: &str) -> Option<String> {
    registry.for_locator(locator).map(|f| f.name().to_string())
}

#[test]
fn test_registry_selects_http_for_http_and_https_urls() {
    let r = registry();
    assert_eq!(
        name_for(&r, "http://127.0.0.1:5178").as_deref(),
        Some("http")
    );
    assert_eq!(name_for(&r, "HTTPS://example.com").as_deref(), Some("http"));
}

#[test]
fn test_registry_does_not_select_http_for_memory_or_a_path() {
    let r = registry();
    assert_eq!(name_for(&r, "memory:").as_deref(), Some("memory"));
    assert_eq!(name_for(&r, "ledger.sqlite"), None);
}

#[test]
fn test_url_ending_in_sqlite_is_claimed_by_http() {
    let mut r = BackendRegistry::new();
    r.register(Box::new(accounting_backend_sqlite::SqliteBackendFactory));
    r.register(Box::new(MemoryBackendFactory));
    r.register(Box::new(HttpBackendFactory));
    assert_eq!(
        name_for(&r, "http://host/ledger.sqlite").as_deref(),
        Some("http")
    );
}
