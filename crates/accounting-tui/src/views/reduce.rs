use super::{
    FiscalYearsState, HuvudbokState, Period, PeriodSelector, ReportKind, ReportsState, ViewAction,
};
use crate::keymap::ViewId;
use crossterm::event::{KeyCode, KeyEvent};

const MOMS_EXEMPT: &str = "momsbefriad: ingen momsdeklaration";

enum InputEvent {
    Editing,
    Cancelled,
    Submitted(String),
}

fn edit_input(input: &mut Option<String>, key: KeyEvent) -> InputEvent {
    let Some(text) = input else {
        return InputEvent::Cancelled;
    };
    match key.code {
        KeyCode::Esc => {
            *input = None;
            return InputEvent::Cancelled;
        }
        KeyCode::Enter => return InputEvent::Submitted(text.clone()),
        KeyCode::Backspace => {
            text.pop();
        }
        KeyCode::Char(c) => text.push(c),
        _ => {}
    }
    InputEvent::Editing
}

fn scroll(code: KeyCode) -> Option<ViewAction> {
    match code {
        KeyCode::Char('j') | KeyCode::Down => Some(ViewAction::Scroll { down: true }),
        KeyCode::Char('k') | KeyCode::Up => Some(ViewAction::Scroll { down: false }),
        _ => None,
    }
}

fn step_selector(selector: &mut PeriodSelector, code: KeyCode) -> Option<bool> {
    match code {
        KeyCode::Char('[') => Some(selector.previous()),
        KeyCode::Char(']') => Some(selector.next()),
        _ => None,
    }
}

fn load_report(state: &mut ReportsState) -> ViewAction {
    match state.request() {
        Some(request) => {
            state.last = Some(request.clone());
            ViewAction::Load(request)
        }
        None => {
            state.last = None;
            state.loaded = None;
            ViewAction::Error(MOMS_EXEMPT.to_string())
        }
    }
}

fn switch_kind(state: &mut ReportsState, forward: bool) -> ViewAction {
    state.kind = state.kind.step(forward);
    state.align_period();
    load_report(state)
}

pub(crate) fn reduce_reports(state: &mut ReportsState, key: KeyEvent) -> ViewAction {
    if state.input.is_some() {
        return report_input(state, key);
    }
    if let Some(action) = scroll(key.code) {
        return action;
    }
    if let Some(moved) = step_selector(&mut state.selector, key.code) {
        return if moved {
            load_report(state)
        } else {
            ViewAction::None
        };
    }
    match key.code {
        KeyCode::Tab => switch_kind(state, true),
        KeyCode::BackTab => switch_kind(state, false),
        KeyCode::Char('d') if state.kind == ReportKind::BalansRakning => {
            state.input = Some(String::new());
            ViewAction::OpenPeriodInput
        }
        KeyCode::Esc => ViewAction::SwitchView(ViewId::Accounts),
        _ => ViewAction::Unhandled,
    }
}

fn report_input(state: &mut ReportsState, key: KeyEvent) -> ViewAction {
    let InputEvent::Submitted(text) = edit_input(&mut state.input, key) else {
        return ViewAction::None;
    };
    match PeriodSelector::parse_input(&text) {
        Ok(Period::AsOf(date)) => {
            state.input = None;
            state.selector.set_as_of(date);
            load_report(state)
        }
        Ok(_) => ViewAction::Error("enter one date, YYYY-MM-DD".to_string()),
        Err(e) => ViewAction::Error(e.to_string()),
    }
}

fn load_huvudbok(state: &mut HuvudbokState) -> ViewAction {
    match state.request() {
        Some(request) => {
            state.last = Some(request.clone());
            ViewAction::Load(request)
        }
        None => ViewAction::None,
    }
}

pub(crate) fn reduce_huvudbok(state: &mut HuvudbokState, key: KeyEvent) -> ViewAction {
    if state.input.is_some() {
        return huvudbok_input(state, key);
    }
    if let Some(action) = scroll(key.code) {
        return action;
    }
    if let Some(moved) = step_selector(&mut state.selector, key.code) {
        return if moved {
            load_huvudbok(state)
        } else {
            ViewAction::None
        };
    }
    match key.code {
        KeyCode::Char('d') => {
            state.input = Some(String::new());
            ViewAction::OpenPeriodInput
        }
        KeyCode::Esc | KeyCode::Backspace => ViewAction::SwitchView(ViewId::Accounts),
        _ => ViewAction::Unhandled,
    }
}

fn huvudbok_input(state: &mut HuvudbokState, key: KeyEvent) -> ViewAction {
    let InputEvent::Submitted(text) = edit_input(&mut state.input, key) else {
        return ViewAction::None;
    };
    match PeriodSelector::parse_input(&text) {
        Ok(Period::Range { from, to }) => match state.selector.set_range(from, to) {
            Ok(()) => {
                state.input = None;
                load_huvudbok(state)
            }
            Err(e) => ViewAction::Error(e.to_string()),
        },
        Ok(_) => ViewAction::Error("enter a range, YYYY-MM-DD..YYYY-MM-DD".to_string()),
        Err(e) => ViewAction::Error(e.to_string()),
    }
}

pub(crate) fn reduce_fiscal_years(_state: &mut FiscalYearsState, key: KeyEvent) -> ViewAction {
    if let Some(action) = scroll(key.code) {
        return action;
    }
    match key.code {
        KeyCode::Esc => ViewAction::SwitchView(ViewId::Accounts),
        _ => ViewAction::Unhandled,
    }
}
