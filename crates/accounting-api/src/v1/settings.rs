use super::audit::AuditEventDto;
use super::enums::VatPeriodDto;
use accounting_core::AccountingError;
use accounting_domain::{CompanySettings, OrgNumber, SeriesCode};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SettingsDto {
    pub name: String,
    pub org_number: String,
    /// None means momsbefriad.
    #[serde(default)]
    pub vat_period: Option<VatPeriodDto>,
    #[serde(default)]
    pub locked_through: Option<NaiveDate>,
    pub default_series: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct UpdateSettingsRequest {
    pub settings: SettingsDto,
    pub audit: AuditEventDto,
}

impl From<&CompanySettings> for SettingsDto {
    fn from(s: &CompanySettings) -> Self {
        SettingsDto {
            name: s.name.clone(),
            org_number: s.org_number.digits().to_string(),
            vat_period: s.vat_period.map(Into::into),
            locked_through: s.locked_through(),
            default_series: s.default_series.to_string(),
        }
    }
}

impl TryFrom<SettingsDto> for CompanySettings {
    type Error = AccountingError;

    fn try_from(dto: SettingsDto) -> Result<Self, Self::Error> {
        let name = dto.name.trim();
        if name.is_empty() {
            return Err(AccountingError::InvalidInput {
                message: "company name must not be blank".to_string(),
            });
        }
        Ok(CompanySettings::restore(
            name.to_string(),
            OrgNumber::parse(&dto.org_number)?,
            dto.vat_period.map(Into::into),
            SeriesCode::new(&dto.default_series)?,
            dto.locked_through,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dto() -> SettingsDto {
        SettingsDto {
            name: "Exempel AB".into(),
            org_number: "556016-0680".into(),
            vat_period: Some(VatPeriodDto::Quarterly),
            locked_through: NaiveDate::from_ymd_opt(2024, 3, 31),
            default_series: "A".into(),
        }
    }

    #[test]
    fn test_settings_dto_round_trips_through_domain() {
        let settings = CompanySettings::try_from(dto()).unwrap();
        assert_eq!(
            settings.locked_through(),
            NaiveDate::from_ymd_opt(2024, 3, 31)
        );
        let back = SettingsDto::from(&settings);
        assert_eq!(back.org_number, "5560160680");
        assert_eq!(CompanySettings::try_from(back).unwrap(), settings);
    }

    #[test]
    fn test_settings_dto_without_vat_period_round_trips_as_none() {
        let json = r#"{"name":"X AB","org_number":"5560160680","default_series":"A"}"#;
        let absent: SettingsDto = serde_json::from_str(json).unwrap();
        assert_eq!(absent.vat_period, None);
        let null = json.replace(
            "\"default_series\"",
            "\"vat_period\":null,\"default_series\"",
        );
        let explicit: SettingsDto = serde_json::from_str(&null).unwrap();
        assert_eq!(explicit.vat_period, None);
        let settings = CompanySettings::try_from(absent).unwrap();
        assert_eq!(settings.vat_period, None);
    }

    #[test]
    fn test_settings_dto_with_invalid_org_number_is_rejected() {
        let mut bad = dto();
        bad.org_number = "556016-0681".into();
        assert!(matches!(
            CompanySettings::try_from(bad),
            Err(AccountingError::InvalidInput { .. })
        ));
    }

    #[test]
    fn test_settings_dto_with_blank_name_or_bad_series_is_rejected() {
        let mut blank = dto();
        blank.name = " ".into();
        assert!(CompanySettings::try_from(blank).is_err());
        let mut series = dto();
        series.default_series = "a".into();
        assert!(CompanySettings::try_from(series).is_err());
    }
}
