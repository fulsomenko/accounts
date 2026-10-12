use super::parser::Sie4ParseError;
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Token {
    Bare(String),
    Quoted(String),
    Objects(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Line {
    Blank,
    Open,
    Close,
    Record { label: String, fields: Vec<Token> },
}

type Cursor<'a> = Peekable<Chars<'a>>;

pub(crate) fn lex_line(text: &str, line_no: usize) -> Result<Line, Sie4ParseError> {
    let trimmed = text.trim();
    match trimmed {
        "" => return Ok(Line::Blank),
        "{" => return Ok(Line::Open),
        "}" => return Ok(Line::Close),
        _ => {}
    }
    if !trimmed.starts_with('#') {
        return Err(Sie4ParseError::at(
            line_no,
            "expected a record starting with #",
        ));
    }
    let mut chars = trimmed.chars().peekable();
    let label = read_bare(&mut chars, false);
    let fields = read_fields(&mut chars, line_no)?;
    Ok(Line::Record { label, fields })
}

fn is_separator(c: char) -> bool {
    c == ' ' || c == '\t'
}

fn skip_separators(chars: &mut Cursor<'_>) {
    while chars.next_if(|c| is_separator(*c)).is_some() {}
}

fn read_fields(chars: &mut Cursor<'_>, line_no: usize) -> Result<Vec<Token>, Sie4ParseError> {
    let mut fields = Vec::new();
    loop {
        skip_separators(chars);
        let token = match chars.peek() {
            None => return Ok(fields),
            Some('"') => {
                chars.next();
                Token::Quoted(read_quoted(chars, line_no)?)
            }
            Some('{') => {
                chars.next();
                Token::Objects(read_objects(chars, line_no)?)
            }
            Some(_) => Token::Bare(read_bare(chars, false)),
        };
        fields.push(token);
    }
}

fn read_bare(chars: &mut Cursor<'_>, stop_at_brace: bool) -> String {
    let mut out = String::new();
    while let Some(c) = chars.next_if(|c| !(is_separator(*c) || stop_at_brace && *c == '}')) {
        out.push(c);
    }
    out
}

fn read_quoted(chars: &mut Cursor<'_>, line_no: usize) -> Result<String, Sie4ParseError> {
    let mut out = String::new();
    loop {
        match chars.next() {
            None => return Err(Sie4ParseError::at(line_no, "unterminated quoted field")),
            Some('"') => return Ok(out),
            Some('\\') => match chars.next_if(|c| *c == '"' || *c == '\\') {
                Some(escaped) => out.push(escaped),
                None => out.push('\\'),
            },
            Some(c) => out.push(c),
        }
    }
}

fn read_objects(chars: &mut Cursor<'_>, line_no: usize) -> Result<Vec<String>, Sie4ParseError> {
    let mut items = Vec::new();
    loop {
        skip_separators(chars);
        match chars.peek() {
            None => return Err(Sie4ParseError::at(line_no, "unterminated object list")),
            Some('}') => {
                chars.next();
                return Ok(items);
            }
            Some('"') => {
                chars.next();
                items.push(read_quoted(chars, line_no)?);
            }
            Some(_) => items.push(read_bare(chars, true)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(text: &str) -> (String, Vec<Token>) {
        match lex_line(text, 1).expect("lexes") {
            Line::Record { label, fields } => (label, fields),
            other => panic!("expected a record, got {other:?}"),
        }
    }

    fn bare(s: &str) -> Token {
        Token::Bare(s.to_string())
    }

    #[test]
    fn test_lex_line_splits_on_spaces_and_tabs() {
        let (label, fields) = record("#UB\t0  1930 10.00");
        assert_eq!(label, "#UB");
        assert_eq!(fields, vec![bare("0"), bare("1930"), bare("10.00")]);
    }

    #[test]
    fn test_lex_line_unescapes_quote_and_backslash() {
        let (_, fields) = record(r##"#KONTO 1 "a\"b\\c""##);
        assert_eq!(fields, vec![bare("1"), Token::Quoted("a\"b\\c".into())]);
    }

    #[test]
    fn test_lex_line_keeps_unknown_backslash_sequence() {
        let (_, fields) = record(r##"#X "C:\temp""##);
        assert_eq!(fields, vec![Token::Quoted("C:\\temp".into())]);
    }

    #[test]
    fn test_lex_line_parses_empty_and_spaced_object_lists() {
        let (_, fields) = record(r##"#TRANS {} { } {1 "456" 7 "47"}"##);
        let items = ["1", "456", "7", "47"].map(String::from).to_vec();
        assert_eq!(
            fields,
            vec![
                Token::Objects(vec![]),
                Token::Objects(vec![]),
                Token::Objects(items)
            ]
        );
    }

    #[test]
    fn test_lex_line_braces_alone_are_open_close() {
        assert_eq!(lex_line("{", 1), Ok(Line::Open));
        assert_eq!(lex_line("  }  ", 2), Ok(Line::Close));
        assert_eq!(lex_line(" \r", 3), Ok(Line::Blank));
    }

    #[test]
    fn test_lex_line_unterminated_quote_is_error_with_line_number() {
        let err = lex_line(r##"#FNAMN "abc"##, 7).unwrap_err();
        assert_eq!(err.line, 7);
        assert!(err.message.contains("unterminated"), "{}", err.message);
    }

    #[test]
    fn test_lex_line_unterminated_object_list_is_error() {
        let err = lex_line("#TRANS 1930 {1 2", 4).unwrap_err();
        assert_eq!(err.line, 4);
    }

    #[test]
    fn test_lex_line_text_without_hash_is_error() {
        assert_eq!(lex_line("garbage", 3).unwrap_err().line, 3);
    }
}
