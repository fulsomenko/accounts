use super::*;
use crate::account_number::AccountClass;
use crate::chart::CHART_CSV_HEADER;

fn chart() -> Vec<Account> {
    bas2026().unwrap()
}

fn find(chart: &[Account], number: u16) -> &Account {
    chart
        .iter()
        .find(|a| a.number.get() == number)
        .unwrap_or_else(|| panic!("account {number} missing"))
}

#[test]
fn test_bas2026_loads() {
    assert!(bas2026().is_ok());
}

#[test]
fn test_bas2026_account_count_matches_source() {
    assert_eq!(chart().len(), 1282);
}

#[test]
fn test_bas2026_numbers_unique_ascending_in_range() {
    let chart = chart();
    assert!(chart.windows(2).all(|w| w[0].number < w[1].number));
    assert_eq!(chart.first().map(|a| a.number.get()), Some(1010));
    assert_eq!(chart.last().map(|a| a.number.get()), Some(8999));
}

#[test]
fn test_bas2026_spot_accounts_match_official_names_and_classes() {
    use AccountClass::*;
    let spots: [(u16, &str, AccountClass); 15] = [
        (1510, "Kundfordringar", Asset),
        (1930, "Företagskonto", Asset),
        (2081, "Aktiekapital", Equity),
        (2099, "Årets resultat", Equity),
        (2440, "Leverantörsskulder", Liability),
        (2610, "Utgående moms, 25 %", Liability),
        (2640, "Ingående moms", Liability),
        (2650, "Redovisningskonto för moms", Liability),
        (3001, "Försäljning inom Sverige, 25 % moms", Revenue),
        (4010, "Inköp av handelsvaror i Sverige", Expense),
        (5010, "Lokalhyra", Expense),
        (6570, "Bankkostnader", Expense),
        (7010, "Löner till kollektivanställda", Expense),
        (8910, "Skatt som belastar årets resultat", Tax),
        (8999, "Årets resultat", Result),
    ];
    let chart = chart();
    for (number, name, class) in spots {
        let account = find(&chart, number);
        assert_eq!(account.name, name, "name of {number}");
        assert_eq!(account.class(), class, "class of {number}");
    }
}

#[test]
fn test_bas2026_sru_column_is_empty_until_sourced() {
    assert!(chart().iter().all(|a| a.sru_code.is_none()));
}

#[test]
fn test_bas2026_vat_boxes_only_on_26xx() {
    for a in chart().iter().filter(|a| a.vat_box.is_some()) {
        assert!((2610..=2649).contains(&a.number.get()), "{}", a.number);
    }
}

#[test]
fn test_bas2026_names_are_trimmed_single_spaced() {
    for a in chart() {
        assert_eq!(a.name, a.name.trim(), "{}", a.number);
        assert!(
            !a.name.contains("  ") && !a.name.contains('\n'),
            "{}",
            a.number
        );
    }
}

#[test]
fn test_bas2026_contains_accumulated_depreciation_accounts() {
    let chart = chart();
    for number in [1219, 1229] {
        assert!(find(&chart, number).active);
    }
}

#[test]
fn test_bas2026_csv_first_line_is_header() {
    assert_eq!(BAS2026_CSV.lines().next(), Some(CHART_CSV_HEADER));
}
