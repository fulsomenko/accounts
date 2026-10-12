mod accounts_view;
mod actions;
mod draw;
mod journal_form;
mod journal_view;
mod reports_view;

use std::io;
use std::path::Path;

use accounting_domain::{
    Account, AccountBalance, JournalEntry, LedgerTransaction, TrialBalance, VatPeriodReport,
};
use accounting_service::{open_store, AccountingService, ReportingService, VatReportingService};
use anyhow::Result;
use chrono::Datelike;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use journal_form::{FormFocus, FormMode, JournalCreateForm, LineField};
use kanban_tui::events::{should_quit, Event, EventHandler};
use kanban_view::ListComponent;
use ratatui::{backend::CrosstermBackend, Terminal};

// ─── State ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tab {
    Accounts,
    Journal,
    Reports,
}

pub(crate) enum ViewMode {
    ChartOfAccounts,
    LedgerDetail {
        account_number: u32,
        account_name: String,
        transactions: Vec<LedgerTransaction>,
    },
    JournalList {
        entries: Vec<JournalEntry>,
        wip: Option<JournalCreateForm>,
    },
    JournalCreate(JournalCreateForm),
    Reports {
        tab: ReportTab,
        trial_balance: Option<TrialBalance>,
        vat: Option<VatPeriodReport>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ReportTab {
    TrialBalance,
    Vat,
}

// ─── Entry points ─────────────────────────────────────────────────────────────

pub async fn run(data_path: &Path) -> Result<()> {
    let storage = open_store(data_path).await?;
    let svc = AccountingService::new(storage);
    run_with_service(svc).await
}

pub async fn run_with_service<S: accounting_persistence::StorageProvider>(
    svc: AccountingService<S>,
) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let accounts: Vec<Account> = svc.list_active_accounts().await?;
    let balances: Vec<AccountBalance> = svc.list_account_balances().await?;

    let mut accounts_list = ListComponent::new(false);
    accounts_list.update_item_count(accounts.len());
    let mut ledger_list = ListComponent::new(false);
    let mut journal_list = ListComponent::new(false);
    let mut report_list = ListComponent::new(false);

    let mut mode = ViewMode::ChartOfAccounts;
    let mut events = EventHandler::new();

    terminal.draw(|f| {
        draw::draw_ui(
            f,
            &mode,
            &accounts,
            &balances,
            &accounts_list,
            &ledger_list,
            &journal_list,
            &report_list,
        )
    })?;

    loop {
        let event = events.next().await;
        let Some(Event::Key(key)) = event else {
            if event.is_none() {
                break;
            }
            continue;
        };

        if should_quit(&key) && !matches!(mode, ViewMode::JournalCreate(_)) {
            events.stop();
            break;
        }

        if !matches!(mode, ViewMode::JournalCreate(_)) {
            match key.code {
                KeyCode::Char('1') => {
                    mode = ViewMode::ChartOfAccounts;
                }
                KeyCode::Char('2') => {
                    let entries = svc.list_journal_entries().await.unwrap_or_default();
                    journal_list = ListComponent::new(false);
                    journal_list.update_item_count(entries.len());
                    mode = ViewMode::JournalList { entries, wip: None };
                }
                KeyCode::Char('3') => {
                    let now = chrono::Local::now().date_naive();
                    let start = chrono::NaiveDate::from_ymd_opt(now.year(), 1, 1).unwrap();
                    let tb = ReportingService::new(svc.storage())
                        .generate_trial_balance(start, now)
                        .await
                        .ok();
                    let active_count = tb
                        .as_ref()
                        .map(|t| {
                            t.accounts
                                .iter()
                                .filter(|l| {
                                    l.period_debits != accounting_core::Decimal::ZERO
                                        || l.period_credits != accounting_core::Decimal::ZERO
                                })
                                .count()
                        })
                        .unwrap_or(0);
                    report_list = ListComponent::new(false);
                    report_list.update_item_count(active_count);
                    mode = ViewMode::Reports {
                        tab: ReportTab::TrialBalance,
                        trial_balance: tb,
                        vat: None,
                    };
                }
                _ => {}
            }
        }

        match &mut mode {
            ViewMode::ChartOfAccounts => match key.code {
                KeyCode::Char('j') | KeyCode::Down => nav_down(&mut accounts_list, &terminal),
                KeyCode::Char('k') | KeyCode::Up => nav_up(&mut accounts_list, &terminal),
                KeyCode::Enter => {
                    if let Some(idx) = accounts_list.get_selected_index() {
                        let account = &accounts[idx];
                        let txs = svc
                            .get_account_transactions(account.account_number, None, None)
                            .await
                            .unwrap_or_default();
                        ledger_list = ListComponent::new(false);
                        ledger_list.update_item_count(txs.len());
                        mode = ViewMode::LedgerDetail {
                            account_number: account.account_number,
                            account_name: account.account_name.clone(),
                            transactions: txs,
                        };
                    }
                }
                KeyCode::Esc => {
                    events.stop();
                    break;
                }
                _ => {}
            },

            ViewMode::LedgerDetail { .. } => match key.code {
                KeyCode::Char('j') | KeyCode::Down => nav_down(&mut ledger_list, &terminal),
                KeyCode::Char('k') | KeyCode::Up => nav_up(&mut ledger_list, &terminal),
                KeyCode::Esc | KeyCode::Backspace => {
                    mode = ViewMode::ChartOfAccounts;
                }
                _ => {}
            },

            ViewMode::JournalList { entries, wip } => match key.code {
                KeyCode::Char('j') | KeyCode::Down => nav_down(&mut journal_list, &terminal),
                KeyCode::Char('k') | KeyCode::Up => nav_up(&mut journal_list, &terminal),
                KeyCode::Char('n') => {
                    let form = wip.take().unwrap_or_else(JournalCreateForm::new);
                    mode = ViewMode::JournalCreate(form);
                }
                KeyCode::Char('p') => {
                    if let Some(idx) = journal_list.get_selected_index() {
                        let entry_idx = if wip.is_some() {
                            idx.wrapping_sub(1)
                        } else {
                            idx
                        };
                        if wip.is_none() || idx > 0 {
                            let entry = &entries[entry_idx];
                            if entry.status.to_string() == "draft" {
                                let _ = svc.post_journal_entry(entry.journal_id, "tui").await;
                                let refreshed =
                                    svc.list_journal_entries().await.unwrap_or_default();
                                journal_list.update_item_count(refreshed.len());
                                mode = ViewMode::JournalList {
                                    entries: refreshed,
                                    wip: None,
                                };
                            }
                        }
                    }
                }
                KeyCode::Esc => {
                    mode = ViewMode::ChartOfAccounts;
                }
                _ => {}
            },

            ViewMode::JournalCreate(form) => {
                let insert = form.mode == FormMode::Insert;
                let on_side = matches!(form.focused, FormFocus::Line(_, LineField::Side));
                match (key.code, key.modifiers) {
                    (KeyCode::Char('s'), KeyModifiers::CONTROL) => {
                        match actions::save_journal_entry(&svc, form, &accounts).await {
                            Ok(new_entries) => {
                                journal_list = ListComponent::new(false);
                                journal_list.update_item_count(new_entries.len());
                                mode = ViewMode::JournalList {
                                    entries: new_entries,
                                    wip: None,
                                };
                            }
                            Err(e) => {
                                form.error = Some(e);
                            }
                        }
                    }
                    (KeyCode::Esc, _) => {
                        if insert {
                            form.mode = FormMode::Normal;
                        } else if form.has_suggestions() {
                            form.clear_suggestions();
                        } else {
                            let saved_form = form.clone();
                            let entries = svc.list_journal_entries().await.unwrap_or_default();
                            journal_list.update_item_count(entries.len() + 1);
                            mode = ViewMode::JournalList {
                                entries,
                                wip: Some(saved_form),
                            };
                        }
                    }
                    // Suggestion navigation (normal mode)
                    (KeyCode::Char('j') | KeyCode::Down, _)
                        if !insert && form.has_suggestions() =>
                    {
                        if form.suggestion_cursor + 1 < form.suggestions.len() {
                            form.suggestion_cursor += 1;
                        }
                    }
                    (KeyCode::Char('k') | KeyCode::Up, _) if !insert && form.has_suggestions() => {
                        if form.suggestion_cursor > 0 {
                            form.suggestion_cursor -= 1;
                        }
                    }
                    (KeyCode::Enter | KeyCode::Char('l'), _)
                        if !insert && form.has_suggestions() =>
                    {
                        form.select_suggestion();
                        form.resolve_names(&accounts);
                        form.focus_next();
                    }
                    // Normal mode navigation
                    (KeyCode::Char('j') | KeyCode::Down | KeyCode::Tab, _) if !insert => {
                        form.clear_suggestions();
                        form.focus_next();
                    }
                    (KeyCode::Char('k') | KeyCode::Up | KeyCode::BackTab, _) if !insert => {
                        form.clear_suggestions();
                        form.focus_prev();
                    }
                    (KeyCode::Char('h'), _) if !insert => {
                        form.clear_suggestions();
                        form.focus_prev();
                    }
                    (KeyCode::Char('l'), _) if !insert => {
                        form.clear_suggestions();
                        form.focus_next();
                    }
                    // Enter insert mode (Space/Enter/i); Side field toggles directly
                    (KeyCode::Char('i') | KeyCode::Enter | KeyCode::Char(' '), _) if !insert => {
                        if on_side {
                            form.type_char(' ');
                        } else {
                            form.mode = FormMode::Insert;
                        }
                    }
                    // Add/remove lines (both modes)
                    (KeyCode::Char('+'), _) => {
                        form.add_line();
                        form.mode = FormMode::Normal;
                    }
                    (KeyCode::Char('-'), _) => {
                        form.remove_last_line();
                        form.mode = FormMode::Normal;
                    }
                    // Insert mode input
                    (KeyCode::Enter | KeyCode::Tab, _) if insert && form.has_suggestions() => {
                        form.select_suggestion();
                        form.resolve_names(&accounts);
                        form.focus_next();
                    }
                    (KeyCode::Enter, _) if insert => {
                        form.mode = FormMode::Normal;
                        form.clear_suggestions();
                        form.focus_next();
                    }
                    (KeyCode::Tab, _) if insert => {
                        form.clear_suggestions();
                        form.focus_next();
                    }
                    (KeyCode::Backspace, _) if insert => {
                        form.backspace();
                        form.update_suggestions(&accounts);
                    }
                    (KeyCode::Char(c), _) if insert => {
                        form.type_char(c);
                        form.update_suggestions(&accounts);
                        form.resolve_names(&accounts);
                    }
                    _ => {}
                }
            }

            ViewMode::Reports {
                tab,
                trial_balance,
                vat,
            } => match key.code {
                KeyCode::Char('j') | KeyCode::Down => nav_down(&mut report_list, &terminal),
                KeyCode::Char('k') | KeyCode::Up => nav_up(&mut report_list, &terminal),
                KeyCode::Char('v') => match tab {
                    ReportTab::TrialBalance => {
                        if vat.is_none() {
                            let now = chrono::Local::now().date_naive();
                            let start = chrono::NaiveDate::from_ymd_opt(now.year(), 1, 1).unwrap();
                            *vat = VatReportingService::new(svc.storage())
                                .generate_period_report(start, now)
                                .await
                                .ok();
                        }
                        *tab = ReportTab::Vat;
                    }
                    ReportTab::Vat => {
                        report_list.update_item_count(
                            trial_balance
                                .as_ref()
                                .map(|t| {
                                    t.accounts
                                        .iter()
                                        .filter(|l| {
                                            l.period_debits != accounting_core::Decimal::ZERO
                                                || l.period_credits
                                                    != accounting_core::Decimal::ZERO
                                        })
                                        .count()
                                })
                                .unwrap_or(0),
                        );
                        *tab = ReportTab::TrialBalance;
                    }
                },
                KeyCode::Esc => {
                    mode = ViewMode::ChartOfAccounts;
                }
                _ => {}
            },
        }

        terminal.draw(|f| {
            draw::draw_ui(
                f,
                &mode,
                &accounts,
                &balances,
                &accounts_list,
                &ledger_list,
                &journal_list,
                &report_list,
            )
        })?;
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}

fn nav_down<B: ratatui::backend::Backend>(list: &mut ListComponent, terminal: &Terminal<B>) {
    list.navigate_down();
    if let Ok(size) = terminal.size() {
        list.ensure_selected_visible(
            list.get_adjusted_viewport_height(size.height.saturating_sub(5) as usize),
        );
    }
}

fn nav_up<B: ratatui::backend::Backend>(list: &mut ListComponent, terminal: &Terminal<B>) {
    list.navigate_up();
    if let Ok(size) = terminal.size() {
        list.ensure_selected_visible(
            list.get_adjusted_viewport_height(size.height.saturating_sub(5) as usize),
        );
    }
}
