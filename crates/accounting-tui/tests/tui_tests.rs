use accounting_domain::settings::VatPeriod;
use accounting_domain::voucher::VoucherLine;
use accounting_domain::{AccountNumber, Amount, OrgNumber, SeriesCode};
use accounting_service::{
    default_registry, open_context, AccountFilter, AccountingContext, AccountingOperations,
    InitCompany, NewDraft,
};
use accounting_tui::App;
use chrono::{Datelike, NaiveDate};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{backend::TestBackend, Terminal};
use std::str::FromStr;
use std::sync::Arc;

async fn open() -> AccountingContext {
    open_context("memory:", &default_registry())
        .await
        .unwrap()
        .with_actor("test")
}

async fn init_with_first_year(ctx: &AccountingContext, year: i32) {
    let input = InitCompany {
        name: "Test AB".into(),
        org_number: OrgNumber::from_str("556016-0680").unwrap(),
        vat_period: Some(VatPeriod::Quarterly),
        default_series: SeriesCode::new("A").unwrap(),
        first_year_start: NaiveDate::from_ymd_opt(year, 1, 1).unwrap(),
        first_year_end: NaiveDate::from_ymd_opt(year, 12, 31).unwrap(),
    };
    ctx.initialize(input).await.unwrap();
}

async fn app() -> App {
    let ctx = open().await;
    init_with_first_year(&ctx, ctx.today().year()).await;
    App::new(Arc::new(ctx)).await
}

async fn press(app: &mut App, code: KeyCode) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
        .await;
}

async fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        press(app, KeyCode::Char(c)).await;
    }
}

async fn ctrl_s(app: &mut App) {
    app.handle_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))
        .await;
}

async fn fill_line(app: &mut App, account: &str, credit: bool, amount: &str) {
    press(app, KeyCode::Char('i')).await;
    type_text(app, account).await;
    press(app, KeyCode::Enter).await;
    if credit {
        type_text(app, " ").await;
    }
    press(app, KeyCode::Tab).await;
    type_text(app, amount).await;
    press(app, KeyCode::Enter).await;
}

async fn key_draft(app: &mut App, description: &str, credit_amount: &str) {
    press(app, KeyCode::Char('2')).await;
    press(app, KeyCode::Char('n')).await;
    press(app, KeyCode::Char('j')).await;
    press(app, KeyCode::Char('i')).await;
    type_text(app, description).await;
    press(app, KeyCode::Enter).await;
    press(app, KeyCode::Char('j')).await;
    fill_line(app, "1930", false, "1000").await;
    press(app, KeyCode::Char('j')).await;
    fill_line(app, "2081", true, credit_amount).await;
    ctrl_s(app).await;
}

fn account(n: u16) -> AccountNumber {
    AccountNumber::new(n).unwrap()
}

#[tokio::test]
async fn test_new_app_on_uninitialized_store_shows_init_hint() {
    let ctx = open().await;
    let app = App::new(Arc::new(ctx)).await;
    assert!(app.accounts().is_empty());
    assert!(app.status_message().unwrap().contains("accounting init"));
}

#[tokio::test]
async fn test_accounts_tab_lists_seeded_chart() {
    let ctx = open().await;
    init_with_first_year(&ctx, ctx.today().year()).await;
    let expected = ctx
        .list_accounts(AccountFilter::Active)
        .await
        .unwrap()
        .len();
    let app = App::new(Arc::new(ctx)).await;
    assert!(expected > 0);
    assert_eq!(app.accounts().len(), expected);
}

#[tokio::test]
async fn test_ctrl_s_saves_draft_without_posting() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    assert_eq!(app.drafts().len(), 1);
    assert!(app.posted().is_empty());
    assert!(!app.is_editing());
    assert_eq!(app.status_message(), Some("Draft saved"));
}

#[tokio::test]
async fn test_ctrl_s_saves_unbalanced_draft() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "900").await;
    assert_eq!(app.drafts().len(), 1);
}

#[tokio::test]
async fn test_shift_p_posts_selected_draft_and_refreshes_balances() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    assert_eq!(app.balance_of(account(1930)), Amount::ZERO);
    press(&mut app, KeyCode::Char('P')).await;
    assert_eq!(app.posted().len(), 1);
    assert!(app.drafts().is_empty());
    assert_eq!(app.balance_of(account(1930)), Amount::from_ore(100_000));
}

#[tokio::test]
async fn test_failed_post_shows_error_in_status_line_and_keeps_draft() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "900").await;
    press(&mut app, KeyCode::Char('P')).await;
    let message = app.status_message().expect("a status message");
    assert!(message.contains("does not balance"), "got {message}");
    assert_eq!(app.drafts().len(), 1);
    assert!(app.posted().is_empty());
}

#[tokio::test]
async fn test_lowercase_p_does_not_post() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    press(&mut app, KeyCode::Char('p')).await;
    assert!(app.posted().is_empty());
    assert_eq!(app.drafts().len(), 1);
}

#[tokio::test]
async fn test_p_on_posted_row_reports_only_drafts_can_be_posted() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    press(&mut app, KeyCode::Char('P')).await;
    press(&mut app, KeyCode::Char('P')).await;
    assert_eq!(app.status_message(), Some("only drafts can be posted"));
}

#[tokio::test]
async fn test_enter_on_draft_resumes_form_and_ctrl_s_updates_it() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    press(&mut app, KeyCode::Enter).await;
    assert!(app.is_editing());
    press(&mut app, KeyCode::Char('j')).await;
    press(&mut app, KeyCode::Char('i')).await;
    type_text(&mut app, "X").await;
    ctrl_s(&mut app).await;
    assert_eq!(app.drafts().len(), 1);
    assert_eq!(app.drafts()[0].description, "TestX");
    assert_eq!(app.drafts()[0].lines.len(), 2);
}

fn screen(app: &App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    terminal.draw(|f| app.render(f)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..40)
        .flat_map(|y| (0..120).map(move |x| (x, y)))
        .map(|(x, y)| buffer[(x, y)].symbol().to_string())
        .collect()
}

fn line(n: u16, credit: bool, amount: &str) -> VoucherLine {
    let amount: Amount = amount.parse().unwrap();
    if credit {
        VoucherLine::credit(account(n), amount)
    } else {
        VoucherLine::debit(account(n), amount)
    }
}

async fn post_fixture(ctx: &AccountingContext) {
    let vouchers = [
        (
            "Aktiekapital",
            vec![line(1930, false, "25000"), line(2081, true, "25000")],
        ),
        (
            "Bankavgift",
            vec![line(6570, false, "100"), line(1930, true, "100")],
        ),
        (
            "Inkop",
            vec![
                line(6540, false, "800"),
                line(2640, false, "200"),
                line(1930, true, "1000"),
            ],
        ),
    ];
    for (description, lines) in vouchers {
        let input = NewDraft {
            series: None,
            date: ctx.today(),
            description: description.to_string(),
            lines,
            underlag: Vec::new(),
        };
        let (draft, _) = ctx.create_draft(input).await.unwrap();
        ctx.post_draft(draft.id).await.unwrap();
    }
}

#[tokio::test]
async fn test_views_load_against_memory_backend() {
    let ctx = open().await;
    init_with_first_year(&ctx, ctx.today().year()).await;
    post_fixture(&ctx).await;
    let mut app = App::new(Arc::new(ctx)).await;
    let steps = [
        (KeyCode::Char('3'), "Saldobalans"),
        (KeyCode::Tab, "Resultaträkning"),
        (KeyCode::Tab, "Balansräkning"),
        (KeyCode::Tab, "Moms"),
        (KeyCode::Char('4'), "Räkenskapsår"),
    ];
    for (code, title) in steps {
        press(&mut app, code).await;
        assert_eq!(app.status_message(), None, "after {code:?}");
        let screen = screen(&app);
        assert!(screen.contains(title), "after {code:?} expected {title}");
    }
    press(&mut app, KeyCode::Char('1')).await;
    let index = app
        .accounts()
        .iter()
        .position(|a| a.number == account(1930))
        .unwrap();
    for _ in 0..index {
        press(&mut app, KeyCode::Char('j')).await;
    }
    press(&mut app, KeyCode::Enter).await;
    assert_eq!(app.status_message(), None);
    assert!(screen(&app).contains("Huvudbok 1930"));
}

#[tokio::test]
async fn test_key_4_opens_fiscal_years_view() {
    let mut app = app().await;
    press(&mut app, KeyCode::Char('4')).await;
    let screen = screen(&app);
    assert!(screen.contains("Räkenskapsår"));
    assert!(screen.contains("Öppet"));
    assert!(screen.contains("[4] Räkenskapsår"));
}

#[tokio::test]
async fn test_reports_tab_outside_any_fiscal_year_opens_latest_year() {
    let ctx = open().await;
    init_with_first_year(&ctx, 2020).await;
    let mut app = App::new(Arc::new(ctx)).await;
    press(&mut app, KeyCode::Char('3')).await;
    assert_eq!(app.status_message(), None);
    assert!(screen(&app).contains("2020-01-01..2020-12-31"));
}

#[tokio::test]
async fn test_period_popup_captures_digits_and_q() {
    let mut app = app().await;
    press(&mut app, KeyCode::Char('3')).await;
    press(&mut app, KeyCode::Tab).await;
    press(&mut app, KeyCode::Tab).await;
    press(&mut app, KeyCode::Char('d')).await;
    type_text(&mut app, "3q").await;
    assert!(!app.should_quit());
    let screen = screen(&app);
    assert!(screen.contains("As-of date"));
    assert!(screen.contains("3q_"));
    press(&mut app, KeyCode::Esc).await;
    assert!(screen_contains(&app, "Balansräkning"));
}

fn screen_contains(app: &App, needle: &str) -> bool {
    screen(app).contains(needle)
}

#[tokio::test]
async fn test_render_shows_error_status_in_footer() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "900").await;
    press(&mut app, KeyCode::Char('P')).await;
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|f| app.render(f)).unwrap();
    let buffer = terminal.backend().buffer();
    let footer: String = (27..30)
        .flat_map(|y| (0..100).map(move |x| (x, y)))
        .map(|(x, y)| buffer[(x, y)].symbol().to_string())
        .collect();
    assert!(footer.contains("does not balance"), "footer was {footer}");
}

#[tokio::test]
async fn test_q_quits_outside_form_but_types_inside_form() {
    let mut app = app().await;
    press(&mut app, KeyCode::Char('2')).await;
    press(&mut app, KeyCode::Char('n')).await;
    press(&mut app, KeyCode::Char('j')).await;
    press(&mut app, KeyCode::Char('i')).await;
    type_text(&mut app, "q").await;
    assert!(!app.should_quit());
    ctrl_s(&mut app).await;
    assert_eq!(app.drafts()[0].description, "q");
    press(&mut app, KeyCode::Char('1')).await;
    press(&mut app, KeyCode::Char('q')).await;
    assert!(app.should_quit());
}

#[tokio::test]
async fn test_accounts_view_presents_liability_positive() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    press(&mut app, KeyCode::Char('P')).await;
    press(&mut app, KeyCode::Char('1')).await;
    let mut terminal = Terminal::new(TestBackend::new(100, 400)).unwrap();
    terminal.draw(|f| app.render(f)).unwrap();
    let buffer = terminal.backend().buffer();
    let line_of = |y: u16| -> String {
        (0..100)
            .map(|x| buffer[(x, y)].symbol().to_string())
            .collect()
    };
    let row = (0..400)
        .map(line_of)
        .find(|l| l.contains(" 2081 ") && l.contains("SEK"))
        .expect("2081 row rendered");
    assert!(row.contains("1000.00"), "row was {row}");
    assert!(!row.contains("-1000.00"), "row was {row}");
}

fn render_at(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|f| app.render(f)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| buffer[(x, y)].symbol().to_string())
        .collect()
}

async fn open_form_on_description(app: &mut App) {
    press(app, KeyCode::Char('2')).await;
    press(app, KeyCode::Char('n')).await;
    press(app, KeyCode::Char('j')).await;
    press(app, KeyCode::Char('i')).await;
}

#[tokio::test]
async fn test_ctrl_s_saves_vat_code_and_underlag() {
    let mut app = app().await;
    open_form_on_description(&mut app).await;
    type_text(&mut app, "Test").await;
    press(&mut app, KeyCode::Enter).await;
    press(&mut app, KeyCode::Char('i')).await;
    type_text(&mut app, "kvitto-1.pdf").await;
    press(&mut app, KeyCode::Enter).await;
    fill_line(&mut app, "1930", false, "1000").await;
    press(&mut app, KeyCode::Char('j')).await;
    fill_line(&mut app, "2081", true, "1000").await;
    press(&mut app, KeyCode::Char(' ')).await;
    ctrl_s(&mut app).await;
    let draft = &app.drafts()[0];
    assert_eq!(
        draft.lines[1].vat_code,
        Some(accounting_domain::VatCode::Out25)
    );
    assert_eq!(draft.underlag, ["kvitto-1.pdf"]);
}

#[tokio::test]
async fn test_minus_in_date_through_app_types_minus() {
    let mut app = app().await;
    press(&mut app, KeyCode::Char('2')).await;
    press(&mut app, KeyCode::Char('n')).await;
    press(&mut app, KeyCode::Char('i')).await;
    press(&mut app, KeyCode::Char('-')).await;
    ctrl_s(&mut app).await;
    let message = app.status_message().expect("a status message");
    assert!(
        message.starts_with("Ogiltigt datum '") && message.ends_with("-', använd ÅÅÅÅ-MM-DD"),
        "got {message}"
    );
    assert!(app.is_editing());
}

#[tokio::test]
async fn test_ctrl_s_rejects_unknown_account_with_line_message() {
    let mut app = app().await;
    open_form_on_description(&mut app).await;
    type_text(&mut app, "Test").await;
    press(&mut app, KeyCode::Enter).await;
    press(&mut app, KeyCode::Char('j')).await;
    fill_line(&mut app, "1999", false, "10").await;
    ctrl_s(&mut app).await;
    let message = app.status_message().expect("a status message");
    assert!(
        message.starts_with("Rad 1: konto 1999 finns inte"),
        "got {message}"
    );
    assert!(app.drafts().is_empty());
}

#[tokio::test]
async fn test_question_mark_toggles_rendered_help_popup() {
    let mut app = app().await;
    assert!(!render_at(&app, 120, 50).contains("Hjälp"));
    press(&mut app, KeyCode::Char('?')).await;
    assert!(render_at(&app, 120, 50).contains("Hjälp"));
    press(&mut app, KeyCode::Char('?')).await;
    assert!(!render_at(&app, 120, 50).contains("Hjälp"));
}

#[tokio::test]
async fn test_esc_closes_help_popup_and_other_keys_are_ignored_while_open() {
    let mut app = app().await;
    press(&mut app, KeyCode::Char('?')).await;
    press(&mut app, KeyCode::Char('q')).await;
    assert!(!app.should_quit());
    assert!(render_at(&app, 120, 50).contains("Hjälp"));
    press(&mut app, KeyCode::Esc).await;
    assert!(!render_at(&app, 120, 50).contains("Hjälp"));
    assert!(!app.should_quit());
}

#[tokio::test]
async fn test_question_mark_in_insert_mode_types_into_description() {
    let mut app = app().await;
    open_form_on_description(&mut app).await;
    type_text(&mut app, "Vad?").await;
    assert!(!render_at(&app, 120, 50).contains("Hjälp"));
    ctrl_s(&mut app).await;
    assert_eq!(app.drafts()[0].description, "Vad?");
}

#[tokio::test]
async fn test_question_mark_in_normal_form_mode_opens_help() {
    let mut app = app().await;
    press(&mut app, KeyCode::Char('2')).await;
    press(&mut app, KeyCode::Char('n')).await;
    press(&mut app, KeyCode::Char('?')).await;
    assert!(render_at(&app, 120, 50).contains("Hjälp"));
}

#[tokio::test]
async fn test_shift_d_deletes_selected_draft() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    assert_eq!(app.drafts().len(), 1);
    press(&mut app, KeyCode::Char('D')).await;
    assert!(app.drafts().is_empty());
    assert_eq!(app.status_message(), Some("Draft deleted"));
}

#[tokio::test]
async fn test_lowercase_d_does_not_delete_draft() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    press(&mut app, KeyCode::Char('d')).await;
    assert_eq!(app.drafts().len(), 1);
}

#[tokio::test]
async fn test_shift_d_on_posted_row_reports_only_drafts_can_be_deleted() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    press(&mut app, KeyCode::Char('P')).await;
    press(&mut app, KeyCode::Char('D')).await;
    assert_eq!(app.status_message(), Some("only drafts can be deleted"));
    assert_eq!(app.posted().len(), 1);
}

#[tokio::test]
async fn test_shift_s_stornoes_selected_posted_voucher() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    press(&mut app, KeyCode::Char('P')).await;
    assert_eq!(app.balance_of(account(1930)), Amount::from_ore(100_000));
    press(&mut app, KeyCode::Char('S')).await;
    assert_eq!(app.posted().len(), 2);
    let first = app.posted()[0].id();
    assert_eq!(app.posted()[1].storno_of(), Some(first));
    assert_eq!(app.balance_of(account(1930)), Amount::ZERO);
}

#[tokio::test]
async fn test_shift_s_on_draft_row_reports_only_posted_can_be_stornoed() {
    let mut app = app().await;
    key_draft(&mut app, "Test", "1000").await;
    press(&mut app, KeyCode::Char('S')).await;
    assert_eq!(
        app.status_message(),
        Some("only posted vouchers can be stornoed")
    );
    assert!(app.posted().is_empty());
}
