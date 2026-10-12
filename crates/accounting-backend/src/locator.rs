pub const MEMORY_PREFIX: &str = "memory:";

/// The URL scheme of `locator`, when it has one. `None` for every filesystem
/// path, including a Windows drive letter and a relative path whose first
/// component happens to contain `://`.
pub fn scheme_of(locator: &str) -> Option<&str> {
    let (scheme, _) = locator.split_once("://")?;
    if scheme.len() < 2 {
        return None;
    }
    let mut chars = scheme.chars();
    if !chars.next()?.is_ascii_alphabetic() {
        return None;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.') {
        return None;
    }
    Some(scheme)
}

/// True when the locator carries a URL scheme and must never be treated as a path.
pub fn is_remote_locator(locator: &str) -> bool {
    scheme_of(locator).is_some()
}

pub fn is_memory_locator(locator: &str) -> bool {
    locator.starts_with(MEMORY_PREFIX)
}

/// Lowercased extension of a non-remote, non-memory locator ("sqlite", "db", ...).
pub fn file_extension(locator: &str) -> Option<String> {
    if is_remote_locator(locator) || is_memory_locator(locator) {
        return None;
    }
    std::path::Path::new(locator)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
}
