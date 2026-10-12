use super::*;

#[test]
fn test_classify_code_maps_constraint_family_to_conflict() {
    for code in [19, 2067, 787, 275, 1811] {
        assert!(
            matches!(classify_code(Some(code), "m"), StorageError::Conflict(_)),
            "{code}"
        );
    }
}

#[test]
fn test_classify_code_maps_busy_and_io_to_unavailable() {
    for code in [5, 517, 6, 10] {
        assert!(
            matches!(classify_code(Some(code), "m"), StorageError::Unavailable(_)),
            "{code}"
        );
    }
}

#[test]
fn test_classify_code_maps_corrupt_and_notadb_to_corrupt() {
    for code in [11, 26] {
        assert!(
            matches!(classify_code(Some(code), "m"), StorageError::Corrupt(_)),
            "{code}"
        );
    }
}

#[tokio::test]
async fn test_audit_kind_tag_is_name_and_matches_payload_type() {
    let (b, _, ids) = seeded().await;
    post_one(&b, &*ids, 100).await;
    let rows =
        sqlx::query("SELECT kind, json_extract(payload_json, '$.type') AS t FROM audit_events")
            .fetch_all(&b.pool)
            .await
            .unwrap();
    assert!(rows
        .iter()
        .any(|r| r.get::<String, _>("kind") == "voucher_posted"));
    for r in rows {
        assert_eq!(r.get::<String, _>("kind"), r.get::<String, _>("t"));
    }
}

#[tokio::test]
async fn test_one_day_first_fiscal_year_is_accepted() {
    use accounting_domain::period::FiscalYear;
    let b = SqliteBackend::open(tmp_path()).await.unwrap();
    let ids = fx::ids();
    let day = fx::d(2025, 5, 31);
    let year = FiscalYear::create(
        accounting_domain::FiscalYearId::generate(&*ids),
        day,
        day,
        &[],
    )
    .unwrap();
    let kind = AuditKind::FiscalYearCreated { id: year.id() };
    b.create_fiscal_year(year.clone(), fx::event(&*ids, kind))
        .await
        .unwrap();
    assert_eq!(b.get_fiscal_year(year.id()).await.unwrap(), Some(year));
}

#[tokio::test]
async fn test_settings_without_vat_period_roundtrips_as_null() {
    let b = SqliteBackend::open(tmp_path()).await.unwrap();
    let ids = fx::ids();
    let settings = CompanySettings::new(
        "Exempt AB",
        OrgNumber::parse("559900-0006").unwrap(),
        None,
        fx::series("A"),
    )
    .unwrap();
    b.put_settings(settings, fx::event(&*ids, AuditKind::SettingsChanged))
        .await
        .unwrap();
    let raw: Option<String> = sqlx::query_scalar("SELECT vat_period FROM settings")
        .fetch_one(&b.pool)
        .await
        .unwrap();
    assert_eq!(raw, None);
    assert_eq!(b.get_settings().await.unwrap().unwrap().vat_period, None);
}
