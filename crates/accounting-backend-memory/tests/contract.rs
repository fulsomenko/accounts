#![cfg(feature = "test-helpers")]
use accounting_backend::AccountingBackend;
use accounting_backend_memory::MemoryBackend;
use std::sync::Arc;

async fn memory_backend() -> Arc<dyn AccountingBackend> {
    Arc::new(MemoryBackend::new())
}

accounting_backend_memory::backend_contract_tests!(memory_backend);
accounting_backend_memory::backend_import_contract_tests!(memory_backend);

#[test]
fn test_every_contract_fn_is_listed_in_the_macro() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/contract");
    let macros = std::fs::read_to_string(format!("{dir}/macros.rs")).expect("read macros.rs");
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(dir).expect("read contract dir") {
        let path = entry.expect("dir entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !name.ends_with(".rs") || name == "macros.rs" || name == "mod.rs" {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("read contract file");
        for fn_name in contract_fn_names(&source) {
            if !macros.contains(&fn_name) {
                missing.push(fn_name);
            }
        }
    }
    assert!(missing.is_empty(), "not listed in macros.rs: {missing:?}");
}

fn contract_fn_names(source: &str) -> Vec<String> {
    const MARKER: &str = "pub async fn contract_";
    source
        .match_indices(MARKER)
        .map(|(at, _)| {
            let rest = &source[at + MARKER.len() - "contract_".len()..];
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            rest[..end].to_string()
        })
        .collect()
}
