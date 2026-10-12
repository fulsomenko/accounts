use super::format::statement_table;
use super::year_labels;
use crate::k2::model::K2Document;

pub(super) fn resultatrakning(doc: &K2Document) -> String {
    let (current, previous) = year_labels(doc);
    let table = statement_table(&doc.resultatrakning, &current, &previous);
    format!("## Resultaträkning\n\n{table}")
}

pub(super) fn balansrakning(doc: &K2Document) -> String {
    let (current, previous) = year_labels(doc);
    let table = statement_table(&doc.balansrakning, &current, &previous);
    format!("## Balansräkning\n\n{table}")
}
