use super::encoding::to_cp437;

pub(super) fn doc_with(format: &str, sietyp: &str, records: &[&str]) -> Vec<u8> {
    let mut lines = vec![
        "#FLAGGA 0".to_string(),
        "#PROGRAM \"t\" \"1\"".to_string(),
        format!("#FORMAT {format}"),
        "#GEN 20260101".to_string(),
        format!("#SIETYP {sietyp}"),
        "#FNAMN \"T\"".to_string(),
        "#RAR 0 20260101 20261231".to_string(),
    ];
    lines.extend(records.iter().map(|r| (*r).to_string()));
    to_cp437(&(lines.join("\n") + "\n"))
}

pub(super) fn doc(records: &[&str]) -> Vec<u8> {
    doc_with("PC8", "4", records)
}
