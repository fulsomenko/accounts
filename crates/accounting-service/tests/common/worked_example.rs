use super::{acct, d, kr, series};
use accounting_backend::AccountingBackend;
use accounting_domain::audit::{AuditEvent, AuditKind};
use accounting_domain::chart::Account;
use accounting_domain::period::FiscalYear;
use accounting_domain::settings::CompanySettings;
use accounting_domain::voucher::VoucherLine;
use accounting_domain::{
    FiscalYearId, FixedClock, OrgNumber, SequentialIdGen, SruCode, VatCode, VatPeriod,
};
use accounting_service::{AccountingContext, AccountingOperations, NewAccount, NewDraft};
use chrono::{DateTime, Utc};
use std::sync::Arc;

pub fn context(backend: Arc<dyn AccountingBackend>, at: DateTime<Utc>) -> AccountingContext {
    AccountingContext::new(
        backend,
        Arc::new(FixedClock::new(at)),
        Arc::new(SequentialIdGen::new()),
    )
    .with_actor("max")
}

fn event(ctx: &AccountingContext, kind: AuditKind) -> AuditEvent {
    AuditEvent::new(ctx.ids(), ctx.clock(), ctx.actor(), kind)
}

/// Settings Exempel AB / 5566778899 / Quarterly / series A, fiscal year 2026, and exactly the six
/// worked-example accounts with SRU codes, written through the backend port. Deliberately NOT
/// `initialize`, which seeds the full BAS 2026 chart and would put ~1 300 #KONTO records in the
/// export. Never build a second IdGen in a test that shares a backend: two `SequentialIdGen`s both
/// start at 1 and the second event id is a `StorageConflict` (reused event id).
pub async fn seed_six_account_company(ctx: &AccountingContext) {
    let backend = ctx.backend();
    let org = "5566778899".parse::<OrgNumber>().expect("org");
    let settings = CompanySettings::new("Exempel AB", org, Some(VatPeriod::Quarterly), series("A"))
        .expect("settings");
    let put = event(ctx, AuditKind::SettingsChanged);
    backend.put_settings(settings, put).await.expect("settings");
    let id = FiscalYearId::generate(ctx.ids());
    let year = FiscalYear::create(id, d(2026, 1, 1), d(2026, 12, 31), &[]).expect("year");
    let created = event(ctx, AuditKind::FiscalYearCreated { id });
    backend
        .create_fiscal_year(year, created)
        .await
        .expect("year");
    for (number, name, sru) in SIX_ACCOUNTS {
        let account = Account::new(acct(number), name)
            .expect("account")
            .with_sru_code(Some(SruCode::new(sru).expect("sru")));
        let created = event(
            ctx,
            AuditKind::AccountCreated {
                number: acct(number),
            },
        );
        backend
            .create_account(account, created)
            .await
            .expect("account");
    }
}

const SIX_ACCOUNTS: [(u16, &str, u16); 6] = [
    (1510, "Kundfordringar", 7251),
    (1930, "Företagskonto", 7281),
    (2081, "Aktiekapital", 7301),
    (2610, "Utgående moms 25 %", 7369),
    (3001, "Försäljning inom Sverige 25 % moms", 7410),
    (6570, "Bankkostnader", 7513),
];

fn draft(date: (u32, u32), description: &str, lines: Vec<VoucherLine>) -> NewDraft {
    NewDraft {
        series: None,
        date: d(2026, date.0, date.1),
        description: description.into(),
        lines,
        underlag: Vec::new(),
    }
}

/// Posts A1..A4 through `AccountingOperations`; the context must be built with
/// `.with_actor("max")` and a `FixedClock`.
pub async fn post_worked_example(ctx: &AccountingContext) {
    let sale = VoucherLine::credit(acct(3001), kr(1_000_000))
        .with_description("Konsulttjänst mars")
        .with_vat_code(VatCode::Out25);
    let drafts = [
        draft(
            (1, 10),
            "Aktiekapital inbetalt",
            vec![
                VoucherLine::debit(acct(1930), kr(2_500_000)),
                VoucherLine::credit(acct(2081), kr(2_500_000)),
            ],
        ),
        draft(
            (2, 1),
            "Bankavgift",
            vec![
                VoucherLine::debit(acct(6570), kr(10_000)),
                VoucherLine::credit(acct(1930), kr(10_000)),
            ],
        ),
        draft(
            (3, 15),
            "Konsultarvode \"Faktura 1\"",
            vec![
                VoucherLine::debit(acct(1510), kr(1_250_000)),
                sale,
                VoucherLine::credit(acct(2610), kr(250_000)),
            ],
        ),
        draft(
            (4, 15),
            "Inbetalning kund",
            vec![
                VoucherLine::debit(acct(1930), kr(1_250_000)),
                VoucherLine::credit(acct(1510), kr(1_250_000)),
            ],
        ),
    ];
    for input in drafts {
        let (created, _) = ctx.create_draft(input).await.expect("draft");
        ctx.post_draft(created.id).await.expect("post");
    }
}

/// Adds 2640, 6540 and 2650 with the chart defaults for vat_box, then posts A5 on 2026-02-10:
/// 6540 D 800.00 (VatCode::In), 2640 D 200.00, 1930 C 1000.00.
pub async fn seed_moms_purchase(ctx: &AccountingContext) {
    for (number, name) in [
        (2640, "Ingående moms"),
        (2650, "Redovisningskonto för moms"),
        (6540, "IT-tjänster"),
    ] {
        let input = NewAccount {
            number: acct(number),
            name: name.into(),
            sru_code: None,
            vat_box: None,
        };
        ctx.create_account(input).await.expect("account");
    }
    let lines = vec![
        VoucherLine::debit(acct(6540), kr(80_000)).with_vat_code(VatCode::In),
        VoucherLine::debit(acct(2640), kr(20_000)),
        VoucherLine::credit(acct(1930), kr(100_000)),
    ];
    let (created, _) = ctx
        .create_draft(draft((2, 10), "IT-tjänst Sverige", lines))
        .await
        .expect("draft");
    ctx.post_draft(created.id).await.expect("post");
}
