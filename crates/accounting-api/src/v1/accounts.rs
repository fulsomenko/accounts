use super::audit::AuditEventDto;
use super::enums::{AccountClassDto, MomsRutaDto};
use accounting_core::AccountingError;
use accounting_domain::chart::Account;
use accounting_domain::{AccountNumber, SruCode};
use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AccountDto {
    pub number: u16,
    pub name: String,
    pub class: AccountClassDto,
    pub sru_code: Option<u16>,
    pub vat_box: Option<MomsRutaDto>,
    pub active: bool,
}

/// Client-editable account fields (no derived `class`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AccountInputDto {
    pub number: u16,
    pub name: String,
    #[serde(default)]
    pub sru_code: Option<u16>,
    #[serde(default)]
    pub vat_box: Option<MomsRutaDto>,
    #[serde(default = "default_true")]
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct CreateAccountRequest {
    pub account: AccountInputDto,
    pub audit: AuditEventDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SeedChartRequest {
    pub accounts: Vec<AccountInputDto>,
    pub audit: AuditEventDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SeedChartResponse {
    pub written: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SetAccountActiveRequest {
    pub active: bool,
    pub audit: AuditEventDto,
}

impl From<&Account> for AccountDto {
    fn from(a: &Account) -> Self {
        AccountDto {
            number: a.number.get(),
            name: a.name.clone(),
            class: a.class().into(),
            sru_code: a.sru_code.map(SruCode::get),
            vat_box: a.vat_box.map(Into::into),
            active: a.active,
        }
    }
}

impl TryFrom<AccountInputDto> for Account {
    type Error = AccountingError;

    fn try_from(dto: AccountInputDto) -> Result<Self, Self::Error> {
        let sru_code = dto.sru_code.map(SruCode::new).transpose()?;
        let mut account = Account::new(AccountNumber::new(dto.number)?, &dto.name)?
            .with_sru_code(sru_code)
            .with_vat_box(dto.vat_box.map(Into::into));
        account.active = dto.active;
        Ok(account)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accounting_domain::moms::MomsRuta;

    fn input(number: u16) -> AccountInputDto {
        AccountInputDto {
            number,
            name: "Konto".into(),
            sru_code: None,
            vat_box: None,
            active: true,
        }
    }

    #[test]
    fn test_account_dto_class_is_derived_from_number() {
        let class = |n: u16| {
            let account = Account::try_from(input(n)).unwrap();
            AccountDto::from(&account).class
        };
        assert_eq!(class(2081), AccountClassDto::Equity);
        assert_eq!(class(2440), AccountClassDto::Liability);
    }

    #[test]
    fn test_account_input_keeps_explicit_fields() {
        let mut dto = input(2641);
        dto.sru_code = Some(7369);
        dto.vat_box = Some(MomsRutaDto::R48);
        dto.active = false;
        let account = Account::try_from(dto.clone()).unwrap();
        assert_eq!(account.vat_box, Some(MomsRuta::R48));
        assert!(!account.active);
        let out = AccountDto::from(&account);
        assert_eq!(
            (out.sru_code, out.vat_box, out.active),
            (Some(7369), dto.vat_box, false)
        );
    }

    #[test]
    fn test_account_input_without_vat_box_overrides_the_default() {
        let account = Account::try_from(input(2611)).unwrap();
        assert_eq!(account.vat_box, None);
    }

    #[test]
    fn test_account_input_defaults_active_when_absent() {
        let dto: AccountInputDto =
            serde_json::from_str(r#"{"number":1930,"name":"Bank"}"#).unwrap();
        assert!(dto.active);
        assert_eq!(dto.sru_code, None);
    }

    #[test]
    fn test_account_input_with_invalid_values_is_rejected() {
        assert!(Account::try_from(input(999)).is_err());
        let mut bad_sru = input(1930);
        bad_sru.sru_code = Some(5);
        assert!(Account::try_from(bad_sru).is_err());
        let mut blank = input(1930);
        blank.name = "  ".into();
        assert!(Account::try_from(blank).is_err());
    }
}
