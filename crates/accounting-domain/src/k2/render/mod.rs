pub mod format;
mod forvaltning;
mod noter;
mod statements;

use super::model::K2Document;

pub use format::kr;

/// The årsredovisning as Markdown, ready to transcribe into Bolagsverket's e-tjänst.
pub fn render_markdown(doc: &K2Document) -> String {
    let blocks = [
        header(doc),
        forvaltning::forvaltningsberattelse(doc),
        statements::resultatrakning(doc),
        statements::balansrakning(doc),
        noter::noter_och_underskrifter(doc),
    ];
    format!("{}\n", blocks.join("\n\n"))
}

fn header(doc: &K2Document) -> String {
    format!(
        "# Årsredovisning för {}\n\nOrganisationsnummer: {}\n\nRäkenskapsåret {} - {}",
        doc.company_name,
        doc.org_number,
        doc.year.start(),
        doc.year.end()
    )
}

/// Column headings: the year end and the previous year end, or "-".
pub(super) fn year_labels(doc: &K2Document) -> (String, String) {
    let previous = doc
        .previous_year
        .as_ref()
        .map_or_else(|| "-".to_string(), |y| y.end().to_string());
    (doc.year.end().to_string(), previous)
}
