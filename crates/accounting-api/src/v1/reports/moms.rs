use super::super::amount_wire;
use super::super::enums::MomsRutaDto;
use super::ledgers::DateRangeDto;
use accounting_domain::moms::{MomsRuta, Momsdeklaration};
use accounting_domain::AccountNumber;
use accounting_domain::Amount;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct MomsBoxDto {
    pub ruta: MomsRutaDto,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub amount: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VatAccountMovementDto {
    pub account: u16,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub amount: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct MomsdeklarationDto {
    pub period: DateRangeDto,
    /// Ascending box code.
    pub boxes: Vec<MomsBoxDto>,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub box_49: Amount,
    /// Ascending account.
    pub vat_account_movements: Vec<VatAccountMovementDto>,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub vat_range_net: Amount,
    pub unmapped_vat_accounts: Vec<u16>,
    /// Output convenience; ignored on input.
    pub reconciled: bool,
}

fn box_dtos(boxes: &BTreeMap<MomsRuta, Amount>) -> Vec<MomsBoxDto> {
    boxes
        .iter()
        .map(|(ruta, amount)| MomsBoxDto {
            ruta: (*ruta).into(),
            amount: *amount,
        })
        .collect()
}

fn movement_dtos(movements: &BTreeMap<AccountNumber, Amount>) -> Vec<VatAccountMovementDto> {
    movements
        .iter()
        .map(|(account, amount)| VatAccountMovementDto {
            account: account.get(),
            amount: *amount,
        })
        .collect()
}

impl From<&Momsdeklaration> for MomsdeklarationDto {
    fn from(m: &Momsdeklaration) -> Self {
        let Momsdeklaration {
            period,
            boxes,
            box_49,
            vat_account_movements,
            vat_range_net,
            unmapped_vat_accounts,
        } = m;
        MomsdeklarationDto {
            period: (*period).into(),
            boxes: box_dtos(boxes),
            box_49: *box_49,
            vat_account_movements: movement_dtos(vat_account_movements),
            vat_range_net: *vat_range_net,
            unmapped_vat_accounts: unmapped_vat_accounts.iter().map(|a| a.get()).collect(),
            reconciled: m.reconciliation().is_reconciled(),
        }
    }
}

#[cfg(test)]
#[path = "moms_tests.rs"]
mod tests;
