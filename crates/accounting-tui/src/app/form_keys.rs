use crate::voucher_form::{FormFocus, FormMode, LineField, VoucherForm};
use accounting_domain::chart::Account;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// What the app must do after a key was applied to the form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FormOutcome {
    Stay,
    SaveDraft,
    StashAsWip,
}

pub(super) fn handle_form_key(
    form: &mut VoucherForm,
    key: KeyEvent,
    accounts: &[Account],
) -> FormOutcome {
    match (key.code, key.modifiers) {
        (KeyCode::Char('s'), KeyModifiers::CONTROL) => FormOutcome::SaveDraft,
        (KeyCode::Esc, _) => on_escape(form),
        _ if form.mode == FormMode::Insert => {
            insert_key(form, key.code, accounts);
            FormOutcome::Stay
        }
        _ => {
            normal_key(form, key.code, accounts);
            FormOutcome::Stay
        }
    }
}

fn on_escape(form: &mut VoucherForm) -> FormOutcome {
    if form.mode == FormMode::Insert {
        form.mode = FormMode::Normal;
    } else if form.has_suggestions() {
        form.clear_suggestions();
    } else {
        return FormOutcome::StashAsWip;
    }
    FormOutcome::Stay
}

fn accept_suggestion(form: &mut VoucherForm, accounts: &[Account]) {
    form.select_suggestion();
    form.resolve_names(accounts);
    form.focus_next();
}

fn move_focus(form: &mut VoucherForm, forward: bool) {
    form.clear_suggestions();
    if forward {
        form.focus_next();
    } else {
        form.focus_prev();
    }
}

fn normal_key(form: &mut VoucherForm, code: KeyCode, accounts: &[Account]) {
    let suggesting = form.has_suggestions();
    match code {
        KeyCode::Char('+') => form.add_line(),
        KeyCode::Char('-') => form.remove_last_line(),
        KeyCode::Char('j') | KeyCode::Down if suggesting => {
            if form.suggestion_cursor + 1 < form.suggestions.len() {
                form.suggestion_cursor += 1;
            }
        }
        KeyCode::Char('k') | KeyCode::Up if suggesting => {
            form.suggestion_cursor = form.suggestion_cursor.saturating_sub(1);
        }
        KeyCode::Enter | KeyCode::Char('l') if suggesting => accept_suggestion(form, accounts),
        KeyCode::Char('j') | KeyCode::Down | KeyCode::Tab | KeyCode::Char('l') => {
            move_focus(form, true)
        }
        KeyCode::Char('k') | KeyCode::Up | KeyCode::BackTab | KeyCode::Char('h') => {
            move_focus(form, false)
        }
        KeyCode::Char('i') | KeyCode::Enter | KeyCode::Char(' ') => enter_insert(form),
        _ => {}
    }
}

fn enter_insert(form: &mut VoucherForm) {
    if matches!(form.focused, FormFocus::Line(_, LineField::Side)) {
        form.type_char(' ');
    } else {
        form.mode = FormMode::Insert;
    }
}

fn insert_key(form: &mut VoucherForm, code: KeyCode, accounts: &[Account]) {
    match code {
        KeyCode::Char('+') => {
            form.add_line();
            form.mode = FormMode::Normal;
        }
        KeyCode::Char('-') => {
            form.remove_last_line();
            form.mode = FormMode::Normal;
        }
        KeyCode::Enter | KeyCode::Tab if form.has_suggestions() => {
            accept_suggestion(form, accounts)
        }
        KeyCode::Enter => {
            form.mode = FormMode::Normal;
            move_focus(form, true);
        }
        KeyCode::Tab => move_focus(form, true),
        KeyCode::Backspace => {
            form.backspace();
            form.update_suggestions(accounts);
        }
        KeyCode::Char(c) => {
            form.type_char(c);
            form.update_suggestions(accounts);
            form.resolve_names(accounts);
        }
        _ => {}
    }
}
