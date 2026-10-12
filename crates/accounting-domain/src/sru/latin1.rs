use super::SruError;

/// Encodes one record as ISO-8859-1; every char must be <= U+00FF.
pub fn encode_line(line: &str) -> Result<Vec<u8>, SruError> {
    line.chars()
        .map(|c| u8::try_from(u32::from(c)).map_err(|_| SruError::Unencodable(c)))
        .collect()
}

/// Rejects `#` inside a string value.
pub fn check_string_value(s: &str) -> Result<&str, SruError> {
    if s.contains('#') {
        return Err(SruError::HashInString(s.to_string()));
    }
    Ok(s)
}
