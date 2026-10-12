use super::super::testing::ledger;
use super::*;
use crate::MomsRutaDto;

#[test]
fn test_momsdeklaration_dto_boxes_ascending_and_reconciled_flag() {
    let l = ledger();
    let domain = l.view().momsdeklaration(l.range()).unwrap();
    let dto = MomsdeklarationDto::from(&domain);
    let rutor: Vec<MomsRutaDto> = dto.boxes.iter().map(|b| b.ruta).collect();
    let mut sorted = rutor.clone();
    sorted.sort();
    assert_eq!(rutor, sorted);
    let box10 = dto
        .boxes
        .iter()
        .find(|b| b.ruta == MomsRutaDto::R10)
        .unwrap();
    assert_eq!(box10.amount, Amount::from_ore(25_000));
    assert_eq!(dto.box_49, domain.box_49);
    assert_eq!(dto.reconciled, domain.reconciliation().is_reconciled());
    assert!(dto.reconciled);
    assert_eq!(dto.vat_account_movements[0].account, 2611);
}
