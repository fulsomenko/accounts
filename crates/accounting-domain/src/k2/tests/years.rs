use super::*;
use crate::k2::{flerarsoversikt, nettoomsattning_varierar, soliditet, FlerarsRad};
use crate::voucher::PostedVoucher;
use rust_decimal::Decimal;

fn two_year_poster(disposition: bool) -> (Vec<PostedVoucher>, Vec<FiscalYear>) {
    let mut p = poster(2025, 2026);
    post_worked_2025(&mut p);
    if disposition {
        post(&mut p, 2026, 1, vec![dr(2099, "6987"), cr(2091, "6987")]);
    }
    post(&mut p, 2026, 2, vec![dr(1930, "1000"), cr(3001, "1000")]);
    post(&mut p, 2026, 12, vec![dr(8999, "1000"), cr(2099, "1000")]);
    (
        p.posted().to_vec(),
        vec![closed_year(2025), closed_year(2026)],
    )
}

fn second_year_doc(disposition: bool) -> K2Document {
    let (vouchers, years) = two_year_poster(disposition);
    build(&vouchers, &years, &years[1]).expect("second year")
}

#[test]
fn test_k2_balanserat_resultat_after_previous_disposition() {
    let doc = second_year_doc(true);
    let bs = &doc.balansrakning;
    assert_eq!(
        bs.value_of("Balanserat resultat").map(|c| c.current),
        Some(kr("6987"))
    );
    assert_eq!(
        bs.value_of("Årets resultat").map(|c| c.current),
        Some(kr("1000"))
    );
}

#[test]
fn test_k2_balanserat_resultat_without_disposition_voucher() {
    let doc = second_year_doc(false);
    let bs = &doc.balansrakning;
    assert_eq!(
        bs.value_of("Balanserat resultat").map(|c| c.current),
        Some(kr("6987"))
    );
    assert_eq!(
        bs.value_of("Årets resultat").map(|c| c.current),
        Some(kr("1000"))
    );
}

#[test]
fn test_k2_previous_column_filled_for_second_year() {
    let doc = second_year_doc(true);
    let rr = doc
        .resultatrakning
        .value_of("Nettoomsättning")
        .expect("row");
    assert_eq!((rr.current, rr.previous), (kr("1000"), Some(kr("10000"))));
    let br = doc.balansrakning.value_of("SUMMA TILLGÅNGAR").expect("row");
    assert_eq!(br.previous, Some(kr("36300")));
    assert_eq!(
        doc.previous_year.as_ref().map(FiscalYear::id),
        Some(year(2025).id())
    );
}

#[test]
fn test_k2_fri_overkursfond_is_year_movement_only() {
    let mut p = poster(2025, 2026);
    post(&mut p, 2025, 1, vec![dr(1930, "1000"), cr(2097, "1000")]);
    post(&mut p, 2026, 1, vec![dr(1930, "500"), cr(2097, "500")]);
    let years = [closed_year(2025), closed_year(2026)];
    let doc = build(p.posted(), &years, &years[1]).expect("doc");
    let bs = &doc.balansrakning;
    assert_eq!(
        bs.value_of("Fri överkursfond").map(|c| c.current),
        Some(kr("500"))
    );
    assert_eq!(
        bs.value_of("Balanserat resultat").map(|c| c.current),
        Some(kr("1000"))
    );
    assert_eq!(
        bs.value_of("Fri överkursfond").map(|c| c.previous),
        Some(Some(kr("1000")))
    );
}

#[test]
fn test_k2_flerarsoversikt_takes_at_most_three_previous_closed_years() {
    let mut p = poster(2021, 2025);
    for y in 2021..=2025 {
        post(&mut p, y, 5, vec![dr(1930, "100"), cr(3001, "100")]);
        post(&mut p, y, 12, vec![dr(8999, "100"), cr(2099, "100")]);
    }
    let years: Vec<FiscalYear> = (2021..=2025).map(closed_year).collect();
    let rows = flerarsoversikt(&years, years[4].id(), p.posted()).expect("rows");
    let ends: Vec<_> = rows.iter().map(|r| r.year_end).collect();
    assert_eq!(
        ends,
        vec![
            d(2025, 12, 31),
            d(2024, 12, 31),
            d(2023, 12, 31),
            d(2022, 12, 31)
        ]
    );
}

#[test]
fn test_k2_soliditet_includes_794_permille_of_untaxed_reserves() {
    let got = soliditet(kr("100"), kr("100"), kr("300"));
    assert_eq!(got, "59.8".parse::<Decimal>().ok());
}

#[test]
fn test_k2_soliditet_none_when_balansomslutning_zero() {
    assert_eq!(soliditet(kr("1"), kr("0"), Amount::ZERO), None);
}

fn row(year: i32, sales: &str) -> FlerarsRad {
    FlerarsRad {
        year_end: d(year, 12, 31),
        nettoomsattning: kr(sales),
        resultat_efter_finansiella_poster: Amount::ZERO,
        soliditet_procent: None,
    }
}

#[test]
fn test_k2_nettoomsattning_varierar_flags_changes_over_30_percent() {
    let rows = [row(2025, "131"), row(2024, "100"), row(2023, "100")];
    assert_eq!(
        nettoomsattning_varierar(&rows),
        vec![(d(2025, 12, 31), d(2024, 12, 31))]
    );
    assert!(nettoomsattning_varierar(&[row(2025, "130"), row(2024, "100")]).is_empty());
}
