use super::super::testing::{day, ledger};
use super::*;

#[test]
fn test_resultatrakning_dto_keeps_block_order() {
    let l = ledger();
    let domain = l.view().resultatrakning(&l.years[0]);
    let dto = ResultatrakningDto::from(&domain);
    assert_eq!(dto.blocks.len(), 1);
    assert_eq!(dto.blocks[0].section, RrSectionDto::OperatingIncome);
    assert_eq!(dto.blocks[0].lines[0].account, 3010);
    assert_eq!(dto.arets_resultat, Amount::from_ore(100_000));
    assert_eq!(dto.rorelseresultat, domain.rorelseresultat);
}

#[test]
fn test_balansrakning_dto_keeps_totals() {
    let l = ledger();
    let domain = l.view().balansrakning(day(12, 31)).unwrap();
    let dto = BalansrakningDto::from(&domain);
    assert_eq!(dto.total_assets, Amount::from_ore(225_000));
    assert_eq!(dto.total_equity, Amount::from_ore(200_000));
    assert_eq!(dto.total_liabilities, Amount::from_ore(25_000));
    assert_eq!(dto.assets.len(), 1);
    let value = serde_json::to_value(&dto).unwrap();
    assert_eq!(value["total_assets"], "2250.00");
}
