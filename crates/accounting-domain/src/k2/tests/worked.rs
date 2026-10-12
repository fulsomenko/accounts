use super::*;
use crate::k2::{Column, RrLine};
use rust_decimal::Decimal;

#[test]
fn test_k2_worked_example_resultatrakning_rows() {
    let doc = worked_doc();
    assert_eq!(
        rows(&doc.resultatrakning),
        vec![
            ("Nettoomsättning", kr("10000")),
            ("Summa rörelseintäkter, lagerförändringar m.m.", kr("10000")),
            ("Övriga externa kostnader", kr("-1200")),
            ("Summa rörelsekostnader", kr("-1200")),
            ("Rörelseresultat", kr("8800")),
            ("Resultat efter finansiella poster", kr("8800")),
            ("Resultat före skatt", kr("8800")),
            ("Skatt på årets resultat", kr("-1813")),
            ("Årets resultat", kr("6987")),
        ]
    );
    assert_eq!(RrLine::Nettoomsattning.label(), "Nettoomsättning");
}

#[test]
fn test_k2_worked_example_balansrakning_balances_and_matches_rows() {
    let doc = worked_doc();
    assert_eq!(
        rows(&doc.balansrakning),
        vec![
            ("Kassa och bank", kr("36300")),
            ("Summa kassa och bank", kr("36300")),
            ("Summa omsättningstillgångar", kr("36300")),
            ("SUMMA TILLGÅNGAR", kr("36300")),
            ("Aktiekapital", kr("25000")),
            ("Summa bundet eget kapital", kr("25000")),
            ("Årets resultat", kr("6987")),
            ("Summa fritt eget kapital", kr("6987")),
            ("Summa eget kapital", kr("31987")),
            ("Skatteskulder", kr("1813")),
            ("Övriga skulder", kr("2500")),
            ("Summa kortfristiga skulder", kr("4313")),
            ("SUMMA EGET KAPITAL OCH SKULDER", kr("36300")),
        ]
    );
    let bs = &doc.balansrakning;
    assert_eq!(
        bs.value_of("SUMMA TILLGÅNGAR"),
        bs.value_of("SUMMA EGET KAPITAL OCH SKULDER")
    );
}

#[test]
fn test_k2_zero_rows_omitted() {
    let doc = worked_doc();
    let labels: Vec<&str> = rows(&doc.balansrakning).iter().map(|r| r.0).collect();
    assert!(!labels.contains(&"Balanserat resultat"));
    assert!(!labels
        .iter()
        .any(|l| l.contains("varor") || l.contains("Varulager")));
    assert_eq!(
        doc.balansrakning
            .value_of("Kassa och bank")
            .map(|c| c.previous),
        Some(None)
    );
}

#[test]
fn test_k2_worked_example_flerarsoversikt_and_disposition() {
    let doc = worked_doc();
    assert_eq!(doc.flerarsoversikt.len(), 1);
    let row = &doc.flerarsoversikt[0];
    assert_eq!(row.year_end, d(2025, 12, 31));
    assert_eq!(row.nettoomsattning, kr("10000"));
    assert_eq!(row.resultat_efter_finansiella_poster, kr("8800"));
    assert_eq!("88.1".parse::<Decimal>().ok(), row.soliditet_procent);
    let rd = &doc.resultatdisposition;
    assert_eq!(
        (
            rd.balanserat,
            rd.arets_resultat,
            rd.utdelning,
            rd.i_ny_rakning
        ),
        (Amount::ZERO, kr("6987"), Amount::ZERO, kr("6987"))
    );
}

#[test]
fn test_k2_worked_example_eget_kapital_table() {
    let doc = worked_doc();
    let labels: Vec<&str> = doc.eget_kapital.iter().map(|r| r.label).collect();
    assert_eq!(
        labels,
        vec![
            "Årets resultat",
            "Övriga förändringar",
            "Belopp vid årets utgång"
        ]
    );
    let utgang = doc.eget_kapital.last().expect("utgång");
    assert_eq!(
        (utgang.aktiekapital, utgang.arets_resultat),
        (kr("25000"), kr("6987"))
    );
}

#[test]
fn test_k2_open_year_rejected() {
    let mut p = poster(2025, 2025);
    post_worked_2025(&mut p);
    let err = build(p.posted(), &[year(2025)], &year(2025)).unwrap_err();
    assert!(matches!(
        err,
        accounting_core::AccountingError::InvalidInput { .. }
    ));
}

fn unmapped_error(account: u16) -> String {
    let mut p = poster(2025, 2025);
    post(&mut p, 2025, 2, vec![dr(1930, "100"), cr(account, "100")]);
    post(&mut p, 2025, 3, vec![dr(1930, "50"), cr(3001, "50")]);
    post(&mut p, 2025, 12, vec![dr(8999, "50"), cr(2099, "50")]);
    build(p.posted(), &[closed_year(2025)], &closed_year(2025))
        .unwrap_err()
        .to_string()
}

#[test]
fn test_k2_unmapped_account_with_balance_errors() {
    assert!(unmapped_error(2010).contains("2010"));
}

#[test]
fn test_k2_2089_balance_errors() {
    assert!(unmapped_error(2089).contains("2089"));
}

#[test]
fn test_k2_pre_2026_year_with_bunden_overkursfond_rejected() {
    let msg = unmapped_error(2087);
    assert!(msg.contains("Bunden överkursfond"), "{msg}");
}

#[test]
fn test_k2_column_arithmetic_keeps_missing_previous() {
    let a = Column {
        current: kr("1"),
        previous: None,
    };
    let b = Column {
        current: kr("2"),
        previous: Some(kr("3")),
    };
    assert_eq!((a + b).previous, Some(kr("3")));
    assert!(Column::ZERO.is_zero());
}
