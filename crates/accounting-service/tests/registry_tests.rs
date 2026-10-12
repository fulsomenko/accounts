use accounting_service::{default_registry, open_context, AccountFilter, AccountingOperations};

#[tokio::test]
async fn test_open_context_unknown_locator_lists_registered_backends() {
    let err = open_context("data.txt", &default_registry())
        .await
        .err()
        .expect("unknown locator");
    let msg = err.to_string();

    assert!(msg.contains("no backend for locator"), "{msg}");
    assert!(msg.contains("memory"), "{msg}");
}

#[tokio::test]
async fn test_open_context_memory_locator_opens_empty_store() {
    let ctx = open_context("memory:", &default_registry()).await.unwrap();
    assert!(ctx
        .list_accounts(AccountFilter::All)
        .await
        .unwrap()
        .is_empty());
}

#[cfg(feature = "sqlite")]
#[tokio::test]
async fn test_open_context_sqlite_tempfile_persists_across_reopen() {
    use accounting_service::PostedFilter;
    let dir = tempfile::tempdir().unwrap();
    let locator = dir
        .path()
        .join("books.sqlite")
        .to_string_lossy()
        .into_owned();
    {
        let ctx = open_context(&locator, &default_registry()).await.unwrap();
        ctx.initialize(registry_init()).await.unwrap();
        let (draft, _) = ctx.create_draft(registry_draft()).await.unwrap();
        ctx.post_draft(draft.id).await.unwrap();
    }
    let ctx = open_context(&locator, &default_registry()).await.unwrap();

    let posted = ctx.list_posted(PostedFilter::default()).await.unwrap();
    assert_eq!(posted.len(), 1);
}

#[test]
fn test_default_registry_names_start_with_sqlite_then_memory() {
    let registry = default_registry();
    assert_eq!(registry.names()[..2], ["sqlite", "memory"]);
}

#[cfg(feature = "sqlite")]
fn registry_init() -> accounting_service::InitCompany {
    use accounting_domain::{OrgNumber, SeriesCode, VatPeriod};
    use chrono::NaiveDate;
    accounting_service::InitCompany {
        name: "Test AB".into(),
        org_number: OrgNumber::parse("556677-8899").unwrap(),
        vat_period: Some(VatPeriod::Quarterly),
        default_series: SeriesCode::new("A").unwrap(),
        first_year_start: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        first_year_end: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
    }
}

#[cfg(feature = "sqlite")]
fn registry_draft() -> accounting_service::NewDraft {
    use accounting_domain::voucher::VoucherLine;
    use accounting_domain::{AccountNumber, Amount};
    use chrono::NaiveDate;
    let a = |n| AccountNumber::new(n).unwrap();
    accounting_service::NewDraft {
        series: None,
        date: NaiveDate::from_ymd_opt(2026, 3, 10).unwrap(),
        description: "Test".into(),
        lines: vec![
            VoucherLine::debit(a(1930), Amount::from_ore(100)),
            VoucherLine::credit(a(3001), Amount::from_ore(100)),
        ],
        underlag: Vec::new(),
    }
}
