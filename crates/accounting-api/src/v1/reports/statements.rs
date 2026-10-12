use super::super::amount_wire;
use super::super::enums::RrSectionDto;
use super::ledgers::DateRangeDto;
use accounting_domain::reports::{BalansRakning, ResultatRakning, RrBlock, StatementLine};
use accounting_domain::Amount;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct StatementLineDto {
    pub account: u16,
    pub name: String,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub amount: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct RrBlockDto {
    pub section: RrSectionDto,
    pub lines: Vec<StatementLineDto>,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub total: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ResultatrakningDto {
    pub year: Uuid,
    pub range: DateRangeDto,
    pub blocks: Vec<RrBlockDto>,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub rorelseresultat: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub resultat_efter_finansiella_poster: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub resultat_fore_skatt: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub arets_resultat: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct BalansrakningDto {
    pub as_of: NaiveDate,
    pub year: Uuid,
    pub assets: Vec<StatementLineDto>,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub total_assets: Amount,
    pub equity: Vec<StatementLineDto>,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub arets_resultat: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub prior_years_unbooked_result: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub total_equity: Amount,
    pub liabilities: Vec<StatementLineDto>,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub total_liabilities: Amount,
}

impl From<&StatementLine> for StatementLineDto {
    fn from(l: &StatementLine) -> Self {
        let StatementLine {
            account,
            name,
            amount,
        } = l;
        StatementLineDto {
            account: account.get(),
            name: name.clone(),
            amount: *amount,
        }
    }
}

fn lines(lines: &[StatementLine]) -> Vec<StatementLineDto> {
    lines.iter().map(StatementLineDto::from).collect()
}

impl From<&RrBlock> for RrBlockDto {
    fn from(b: &RrBlock) -> Self {
        let RrBlock {
            section,
            lines: block_lines,
            total,
        } = b;
        RrBlockDto {
            section: (*section).into(),
            lines: lines(block_lines),
            total: *total,
        }
    }
}

impl From<&ResultatRakning> for ResultatrakningDto {
    fn from(r: &ResultatRakning) -> Self {
        let ResultatRakning {
            year,
            range,
            blocks,
            rorelseresultat,
            resultat_efter_finansiella_poster,
            resultat_fore_skatt,
            arets_resultat,
        } = r;
        ResultatrakningDto {
            year: year.as_uuid(),
            range: (*range).into(),
            blocks: blocks.iter().map(RrBlockDto::from).collect(),
            rorelseresultat: *rorelseresultat,
            resultat_efter_finansiella_poster: *resultat_efter_finansiella_poster,
            resultat_fore_skatt: *resultat_fore_skatt,
            arets_resultat: *arets_resultat,
        }
    }
}

impl From<&BalansRakning> for BalansrakningDto {
    fn from(b: &BalansRakning) -> Self {
        let BalansRakning {
            as_of,
            year,
            assets,
            total_assets,
            equity,
            arets_resultat,
            prior_years_unbooked_result,
            total_equity,
            liabilities,
            total_liabilities,
        } = b;
        BalansrakningDto {
            as_of: *as_of,
            year: year.as_uuid(),
            assets: lines(assets),
            total_assets: *total_assets,
            equity: lines(equity),
            arets_resultat: *arets_resultat,
            prior_years_unbooked_result: *prior_years_unbooked_result,
            total_equity: *total_equity,
            liabilities: lines(liabilities),
            total_liabilities: *total_liabilities,
        }
    }
}

#[cfg(test)]
#[path = "statements_tests.rs"]
mod tests;
