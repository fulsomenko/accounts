use super::golden_tests::{worked_example_doc, FIXTURE};
use super::{parse_sie4, write_sie4};

#[test]
fn test_parse_golden_fixture_equals_built_document() {
    assert_eq!(parse_sie4(FIXTURE), Ok(worked_example_doc()));
}

#[test]
fn test_write_parse_write_is_byte_identical() {
    let parsed = parse_sie4(FIXTURE).expect("parses");
    assert_eq!(write_sie4(&parsed), FIXTURE);
}
