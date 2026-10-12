use super::*;
use crate::k2::render::format::kr as kronor;
use crate::k2::render_markdown;

const GOLDEN: &[&str] = &[
        "# Årsredovisning för Exempel AB",
        "",
        "Organisationsnummer: 556000-0100",
        "",
        "Räkenskapsåret 2025-01-01 - 2025-12-31",
        "",
        "## Förvaltningsberättelse",
        "",
        "### Verksamheten",
        "",
        "#### Allmänt om verksamheten",
        "",
        "Bolaget bedriver konsultverksamhet.",
        "",
        "#### Väsentliga händelser under räkenskapsåret",
        "",
        "Inga väsentliga händelser.",
        "",
        "### Flerårsöversikt",
        "",
        "| Belopp i kr | 2025-12-31 |",
        "|---|---:|",
        "| Nettoomsättning | 10 000 |",
        "| Resultat efter finansiella poster | 8 800 |",
        "| Soliditet (%) | 88,1 |",
        "",
        "### Förändringar i eget kapital",
        "",
        "| | Aktiekapital | Årets resultat |",
        "|---|---:|---:|",
        "| Årets resultat | 0 | 6 987 |",
        "| Övriga förändringar | 25 000 | 0 |",
        "| Belopp vid årets utgång | 25 000 | 6 987 |",
        "",
        "### Resultatdisposition",
        "",
        "Till årsstämmans förfogande står följande belopp (kr):",
        "",
        "- Balanserat resultat: 0",
        "- Årets resultat: 6 987",
        "- Summa: 6 987",
        "",
        "Styrelsen föreslår att utdelning lämnas med 0 kr och att 6 987 kr balanseras i ny räkning.",
        "",
        "## Resultaträkning",
        "",
        "| Post | Not | 2025-12-31 | - |",
        "|---|---|---:|---:|",
        "| *Rörelseintäkter, lagerförändringar m.m.* |  |  |  |",
        "| Nettoomsättning |  | 10 000 | - |",
        "| **Summa rörelseintäkter, lagerförändringar m.m.** |  | **10 000** | **-** |",
        "| *Rörelsekostnader* |  |  |  |",
        "| Övriga externa kostnader |  | -1 200 | - |",
        "| **Summa rörelsekostnader** |  | **-1 200** | **-** |",
        "| **Rörelseresultat** |  | **8 800** | **-** |",
        "| **Resultat efter finansiella poster** |  | **8 800** | **-** |",
        "| **Resultat före skatt** |  | **8 800** | **-** |",
        "| *Skatter* |  |  |  |",
        "| Skatt på årets resultat |  | -1 813 | - |",
        "| **Årets resultat** |  | **6 987** | **-** |",
        "",
        "## Balansräkning",
        "",
        "| Post | Not | 2025-12-31 | - |",
        "|---|---|---:|---:|",
        "| *TILLGÅNGAR* |  |  |  |",
        "| *Omsättningstillgångar* |  |  |  |",
        "| *Kassa och bank* |  |  |  |",
        "| Kassa och bank |  | 36 300 | - |",
        "| **Summa kassa och bank** |  | **36 300** | **-** |",
        "| **Summa omsättningstillgångar** |  | **36 300** | **-** |",
        "| **SUMMA TILLGÅNGAR** |  | **36 300** | **-** |",
        "| *EGET KAPITAL OCH SKULDER* |  |  |  |",
        "| *Eget kapital* |  |  |  |",
        "| *Bundet eget kapital* |  |  |  |",
        "| Aktiekapital |  | 25 000 | - |",
        "| **Summa bundet eget kapital** |  | **25 000** | **-** |",
        "| *Fritt eget kapital* |  |  |  |",
        "| Årets resultat |  | 6 987 | - |",
        "| **Summa fritt eget kapital** |  | **6 987** | **-** |",
        "| **Summa eget kapital** |  | **31 987** | **-** |",
        "| *Kortfristiga skulder* |  |  |  |",
        "| Skatteskulder |  | 1 813 | - |",
        "| Övriga skulder |  | 2 500 | - |",
        "| **Summa kortfristiga skulder** |  | **4 313** | **-** |",
        "| **SUMMA EGET KAPITAL OCH SKULDER** |  | **36 300** | **-** |",
        "",
        "## Noter",
        "",
        "### Not 1 Redovisningsprinciper",
        "",
        "Årsredovisningen har upprättats enligt årsredovisningslagen och BFNAR 2016:10 Årsredovisning i mindre företag (K2).",
        "",
        "### Not 2 Medelantalet anställda",
        "",
        "| | 2025-12-31 | - |",
        "|---|---:|---:|",
        "| Medelantalet anställda | 2 | - |",
        "",
        "## Underskrifter",
        "",
        "Ort och datum: ____________________",
        "",
        "____________________",
        "Anna Andersson",
        "",
        "____________________",
        "Bo Berg",
        "",
];

#[test]
fn test_render_worked_example_markdown_golden() {
    let md = render_markdown(&worked_doc());
    assert_eq!(md, GOLDEN.join("\n"));
    assert!(md.contains("| Nettoomsättning |  | 10 000 | - |"));
    assert!(md.contains("| **SUMMA EGET KAPITAL OCH SKULDER** |  | **36 300** | **-** |"));
    assert!(md.contains("### Not 1 Redovisningsprinciper"));
    let order = [
        "### Verksamheten",
        "#### Allmänt om verksamheten",
        "#### Väsentliga händelser under räkenskapsåret",
        "### Flerårsöversikt",
        "### Förändringar i eget kapital",
        "### Resultatdisposition",
    ];
    let at: Vec<usize> = order.iter().map(|h| md.find(h).expect("heading")).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]));
    assert!(!md.contains("Egna aktier") && !md.contains("Hållbarhet"));
}

#[test]
fn test_render_kr_formats_thousands_and_sign() {
    let amount: Amount = "-1234567.50".parse().expect("amount");
    assert_eq!(kronor(amount), "-1 234 568");
    assert_eq!(kronor(Amount::ZERO), "0");
    assert_eq!(kronor("-0.40".parse().expect("amount")), "0");
}
