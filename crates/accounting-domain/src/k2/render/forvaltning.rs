use super::format::{kr, table_header};
use crate::k2::model::{EgetKapitalRorelse, FlerarsRad, K2Document};
use rust_decimal::Decimal;

const COLUMN_NAMES: [&str; 8] = [
    "Aktiekapital",
    "Ej registrerat aktiekapital",
    "Bunden överkursfond",
    "Uppskrivningsfond",
    "Reservfond",
    "Fri överkursfond",
    "Balanserat resultat",
    "Årets resultat",
];

pub(super) fn forvaltningsberattelse(doc: &K2Document) -> String {
    let input = &doc.input;
    [
        "## Förvaltningsberättelse".to_string(),
        "### Verksamheten".to_string(),
        "#### Allmänt om verksamheten".to_string(),
        input.allmant_om_verksamheten.clone(),
        "#### Väsentliga händelser under räkenskapsåret".to_string(),
        input.vasentliga_handelser.clone(),
        "### Flerårsöversikt".to_string(),
        flerarsoversikt(&doc.flerarsoversikt),
        "### Förändringar i eget kapital".to_string(),
        eget_kapital(&doc.eget_kapital),
        "### Resultatdisposition".to_string(),
        resultatdisposition(doc),
    ]
    .join("\n\n")
}

fn percent(value: Option<Decimal>) -> String {
    value.map_or_else(|| "-".to_string(), |v| v.to_string().replace('.', ","))
}

fn flerarsoversikt(rows: &[FlerarsRad]) -> String {
    let heads: Vec<String> = rows.iter().map(|r| r.year_end.to_string()).collect();
    let row = |label: &str, cell: &dyn Fn(&FlerarsRad) -> String| {
        let cells: Vec<String> = rows.iter().map(cell).collect();
        format!("| {label} | {} |", cells.join(" | "))
    };
    [
        table_header("Belopp i kr", &heads),
        row("Nettoomsättning", &|r| kr(r.nettoomsattning)),
        row("Resultat efter finansiella poster", &|r| {
            kr(r.resultat_efter_finansiella_poster)
        }),
        row("Soliditet (%)", &|r| percent(r.soliditet_procent)),
    ]
    .join("\n")
}

fn eget_kapital(rows: &[EgetKapitalRorelse]) -> String {
    let shown: Vec<usize> = (0..COLUMN_NAMES.len())
        .filter(|&i| rows.iter().any(|r| !r.columns()[i].is_zero()))
        .collect();
    let heads: Vec<String> = shown.iter().map(|&i| COLUMN_NAMES[i].to_string()).collect();
    let mut lines = vec![table_header("", &heads)];
    for row in rows {
        let cells: Vec<String> = shown.iter().map(|&i| kr(row.columns()[i])).collect();
        lines.push(format!("| {} | {} |", row.label, cells.join(" | ")));
    }
    lines.join("\n")
}

fn resultatdisposition(doc: &K2Document) -> String {
    let rd = &doc.resultatdisposition;
    let mut lines = vec![
        "Till årsstämmans förfogande står följande belopp (kr):".to_string(),
        String::new(),
        format!("- Balanserat resultat: {}", kr(rd.balanserat)),
    ];
    if !rd.fri_overkursfond.is_zero() {
        lines.push(format!("- Fri överkursfond: {}", kr(rd.fri_overkursfond)));
    }
    let summa = rd.balanserat + rd.fri_overkursfond + rd.arets_resultat;
    lines.push(format!("- Årets resultat: {}", kr(rd.arets_resultat)));
    lines.push(format!("- Summa: {}", kr(summa)));
    lines.push(String::new());
    lines.push(format!(
        "Styrelsen föreslår att utdelning lämnas med {} kr och att {} kr balanseras i ny räkning.",
        kr(rd.utdelning),
        kr(rd.i_ny_rakning)
    ));
    lines.join("\n")
}
