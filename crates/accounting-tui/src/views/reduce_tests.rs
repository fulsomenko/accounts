use super::test_fixtures::{acc, d, year_2025, years};
use super::*;
use crate::keymap::{hints, report_hints, ViewId};
use accounting_domain::settings::VatPeriod;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn selector(vat: Option<VatPeriod>) -> PeriodSelector {
    PeriodSelector::new(years(), vat, d(2026, 5, 10)).unwrap()
}

fn reports(vat: Option<VatPeriod>) -> ReportsState {
    ReportsState::new(selector(vat))
}

fn huvudbok() -> HuvudbokState {
    HuvudbokState::new(acc(1930), selector(None))
}

const UNBOUND: [KeyCode; 4] = [
    KeyCode::Char('x'),
    KeyCode::Char('z'),
    KeyCode::F(5),
    KeyCode::Char('!'),
];

#[test]
fn test_every_hint_is_handled_by_its_reducer() {
    for kind in ReportKind::ALL {
        for hint in report_hints(kind) {
            let mut state = reports(Some(VatPeriod::Quarterly));
            state.kind = kind;
            let action = reduce_reports(&mut state, key(hint.code));
            assert_ne!(action, ViewAction::Unhandled, "{kind:?} {}", hint.label);
        }
    }
    for hint in hints(ViewId::Huvudbok) {
        let action = reduce_huvudbok(&mut huvudbok(), key(hint.code));
        assert_ne!(action, ViewAction::Unhandled, "huvudbok {}", hint.label);
    }
    for hint in hints(ViewId::FiscalYears) {
        let action = reduce_fiscal_years(&mut FiscalYearsState::default(), key(hint.code));
        assert_ne!(action, ViewAction::Unhandled, "years {}", hint.label);
    }
}

#[test]
fn test_unbound_keys_are_unhandled() {
    for code in UNBOUND {
        let action = reduce_reports(&mut reports(None), key(code));
        assert_eq!(action, ViewAction::Unhandled, "reports {code:?}");
        let action = reduce_huvudbok(&mut huvudbok(), key(code));
        assert_eq!(action, ViewAction::Unhandled, "huvudbok {code:?}");
        let action = reduce_fiscal_years(&mut FiscalYearsState::default(), key(code));
        assert_eq!(action, ViewAction::Unhandled, "years {code:?}");
    }
}

#[test]
fn test_d_is_unbound_in_year_based_reports() {
    for kind in [
        ReportKind::Saldobalans,
        ReportKind::ResultatRakning,
        ReportKind::Moms,
    ] {
        let mut state = reports(Some(VatPeriod::Quarterly));
        state.kind = kind;
        let action = reduce_reports(&mut state, key(KeyCode::Char('d')));
        assert_eq!(action, ViewAction::Unhandled, "{kind:?}");
    }
}

#[test]
fn test_bracket_in_reports_requests_previous_year_saldobalans() {
    let mut state = reports(None);
    let action = reduce_reports(&mut state, key(KeyCode::Char('[')));
    let expected = LoadRequest::Saldobalans(year_2025().id());
    assert_eq!(action, ViewAction::Load(expected.clone()));
    assert_eq!(state.last, Some(expected));
}

#[test]
fn test_tab_cycles_four_reports_and_wraps() {
    let mut state = reports(Some(VatPeriod::Quarterly));
    let mut seen = Vec::new();
    for _ in 0..4 {
        let action = reduce_reports(&mut state, key(KeyCode::Tab));
        assert!(matches!(action, ViewAction::Load(_)), "{action:?}");
        seen.push(state.kind);
    }
    assert_eq!(
        seen,
        vec![
            ReportKind::ResultatRakning,
            ReportKind::BalansRakning,
            ReportKind::Moms,
            ReportKind::Saldobalans
        ]
    );
    let back = reduce_reports(&mut state, key(KeyCode::BackTab));
    assert!(matches!(back, ViewAction::Load(LoadRequest::Moms(_))));
}

#[test]
fn test_tab_to_moms_without_vat_period_reports_exemption_and_loads_nothing() {
    let mut state = reports(None);
    state.kind = ReportKind::BalansRakning;
    let action = reduce_reports(&mut state, key(KeyCode::Tab));
    assert_eq!(
        action,
        ViewAction::Error("momsbefriad: ingen momsdeklaration".to_string())
    );
    assert_eq!(state.kind, ReportKind::Moms);
    assert_eq!(state.loaded, None);
}

#[test]
fn test_d_in_balansrakning_opens_period_input() {
    let mut state = reports(None);
    state.kind = ReportKind::BalansRakning;
    let action = reduce_reports(&mut state, key(KeyCode::Char('d')));
    assert_eq!(action, ViewAction::OpenPeriodInput);
    assert_eq!(state.input, Some(String::new()));
}

#[test]
fn test_typed_date_in_balansrakning_requests_that_as_of() {
    let mut state = reports(None);
    state.kind = ReportKind::BalansRakning;
    reduce_reports(&mut state, key(KeyCode::Char('d')));
    for c in "2025-06-30".chars() {
        assert_eq!(
            reduce_reports(&mut state, key(KeyCode::Char(c))),
            ViewAction::None
        );
    }
    let action = reduce_reports(&mut state, key(KeyCode::Enter));
    assert_eq!(
        action,
        ViewAction::Load(LoadRequest::BalansRakning(d(2025, 6, 30)))
    );
    assert_eq!(state.input, None);
}

#[test]
fn test_invalid_input_keeps_popup_open_and_reports_error() {
    let mut state = reports(None);
    state.kind = ReportKind::BalansRakning;
    reduce_reports(&mut state, key(KeyCode::Char('d')));
    reduce_reports(&mut state, key(KeyCode::Char('x')));
    let action = reduce_reports(&mut state, key(KeyCode::Enter));
    assert!(matches!(action, ViewAction::Error(_)), "{action:?}");
    assert_eq!(state.input, Some("x".to_string()));
    assert_eq!(
        reduce_reports(&mut state, key(KeyCode::Esc)),
        ViewAction::None
    );
    assert_eq!(state.input, None);
}

#[test]
fn test_huvudbok_d_range_requests_custom_range() {
    let mut state = huvudbok();
    reduce_huvudbok(&mut state, key(KeyCode::Char('d')));
    for c in "2026-02-01..2026-02-28".chars() {
        reduce_huvudbok(&mut state, key(KeyCode::Char(c)));
    }
    let action = reduce_huvudbok(&mut state, key(KeyCode::Enter));
    let expected = LoadRequest::Huvudbok {
        account: acc(1930),
        from: d(2026, 2, 1),
        to: d(2026, 2, 28),
    };
    assert_eq!(action, ViewAction::Load(expected));
}

#[test]
fn test_huvudbok_esc_switches_back_to_accounts() {
    let action = reduce_huvudbok(&mut huvudbok(), key(KeyCode::Esc));
    assert_eq!(action, ViewAction::SwitchView(ViewId::Accounts));
}

#[test]
fn test_jk_scroll_in_every_reducer() {
    let down = ViewAction::Scroll { down: true };
    let up = ViewAction::Scroll { down: false };
    assert_eq!(
        reduce_reports(&mut reports(None), key(KeyCode::Char('j'))),
        down
    );
    assert_eq!(
        reduce_huvudbok(&mut huvudbok(), key(KeyCode::Char('k'))),
        up
    );
    let years = &mut FiscalYearsState::default();
    assert_eq!(reduce_fiscal_years(years, key(KeyCode::Down)), down);
}
