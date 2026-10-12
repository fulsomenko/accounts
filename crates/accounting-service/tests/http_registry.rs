#![cfg(feature = "http")]
use accounting_service::default_registry;

#[test]
fn test_default_registry_claims_http_urls_last() {
    let registry = default_registry();
    assert_eq!(registry.names().last().copied(), Some("http"));
    let factory = registry
        .for_locator("http://127.0.0.1:5178")
        .expect("http factory");
    assert_eq!(factory.name(), "http");
}
