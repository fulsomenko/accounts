use super::*;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn settings() -> CompanySettings {
    CompanySettings::new(
        "Acme AB",
        OrgNumber::parse("556036-0793").unwrap(),
        Some(VatPeriod::Quarterly),
        SeriesCode::default(),
    )
    .unwrap()
}

#[test]
fn test_settings_new_trims_name_and_starts_unlocked() {
    let s = CompanySettings::new(
        "  Acme AB  ",
        OrgNumber::parse("556036-0793").unwrap(),
        None,
        SeriesCode::default(),
    )
    .unwrap();
    assert_eq!(s.name, "Acme AB");
    assert_eq!(s.locked_through(), None);
}

#[test]
fn test_settings_new_rejects_blank_name() {
    let r = CompanySettings::new(
        "   ",
        OrgNumber::parse("556036-0793").unwrap(),
        None,
        SeriesCode::default(),
    );
    assert_eq!(r, Err(SettingsError::BlankName));
}

#[test]
fn test_lock_through_moves_forward_and_same_date_is_ok() {
    let mut s = settings();
    assert_eq!(s.lock_through(d(2026, 3, 31)), Ok(()));
    assert_eq!(s.lock_through(d(2026, 3, 31)), Ok(()));
    assert_eq!(s.lock_through(d(2026, 6, 30)), Ok(()));
    assert_eq!(s.locked_through(), Some(d(2026, 6, 30)));
}

#[test]
fn test_lock_through_rejects_backwards() {
    let mut s = settings();
    s.lock_through(d(2026, 3, 31)).unwrap();
    assert_eq!(
        s.lock_through(d(2026, 2, 28)),
        Err(SettingsError::LockMovesBackward {
            current: d(2026, 3, 31),
            requested: d(2026, 2, 28)
        })
    );
    assert_eq!(s.locked_through(), Some(d(2026, 3, 31)));
}

#[test]
fn test_is_locked_inclusive_of_lock_date() {
    let mut s = settings();
    assert!(!s.is_locked(d(2026, 1, 1)));
    s.lock_through(d(2026, 3, 31)).unwrap();
    assert!(s.is_locked(d(2026, 3, 31)));
    assert!(s.is_locked(d(2026, 1, 1)));
    assert!(!s.is_locked(d(2026, 4, 1)));
}

#[test]
fn test_settings_serde_roundtrip_keeps_locked_through() {
    let mut s = settings();
    s.lock_through(d(2026, 3, 31)).unwrap();
    let json = serde_json::to_string(&s).unwrap();
    let back: CompanySettings = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    assert_eq!(back.locked_through(), Some(d(2026, 3, 31)));
}

#[test]
fn test_settings_error_maps_to_invalid_input() {
    assert!(matches!(
        AccountingError::from(SettingsError::BlankName),
        AccountingError::InvalidInput { .. }
    ));
}
