use super::format::table_header;
use super::year_labels;
use crate::k2::model::K2Document;

const PRINCIPER: &str = "Årsredovisningen har upprättats enligt årsredovisningslagen och BFNAR 2016:10 Årsredovisning i mindre företag (K2).";
const SIGNATURE_LINE: &str = "____________________";

pub(super) fn noter_och_underskrifter(doc: &K2Document) -> String {
    format!("{}\n\n{}", noter(doc), underskrifter(doc))
}

fn noter(doc: &K2Document) -> String {
    let (current, previous) = year_labels(doc);
    let header = table_header("", &[current, previous]);
    let input = &doc.input;
    let prev = input.medelantal_anstallda_foregaende;
    let row = format!(
        "| Medelantalet anställda | {} | {} |",
        input.medelantal_anstallda,
        prev.map_or_else(|| "-".to_string(), |n| n.to_string())
    );
    format!(
        "## Noter\n\n### Not 1 Redovisningsprinciper\n\n{PRINCIPER}\n\n### Not 2 Medelantalet anställda\n\n{header}\n{row}"
    )
}

fn underskrifter(doc: &K2Document) -> String {
    let mut parts = vec![
        "## Underskrifter".to_string(),
        format!("Ort och datum: {SIGNATURE_LINE}"),
    ];
    parts.extend(
        doc.input
            .styrelse
            .iter()
            .map(|name| format!("{SIGNATURE_LINE}\n{name}")),
    );
    parts.join("\n\n")
}
