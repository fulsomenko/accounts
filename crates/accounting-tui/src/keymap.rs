use crate::app::state::ViewMode;
use crate::views::ReportKind;
use crossterm::event::KeyCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KeyHint {
    pub code: KeyCode,
    pub label: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ViewId {
    Accounts,
    Huvudbok,
    Vouchers,
    VoucherForm,
    FiscalYears,
}

const fn hint(code: KeyCode, label: &'static str, description: &'static str) -> KeyHint {
    KeyHint {
        code,
        label,
        description,
    }
}

const DOWN: KeyHint = hint(KeyCode::Char('j'), "j", "scroll");
const UP: KeyHint = hint(KeyCode::Char('k'), "k", "scroll");
const BACK: KeyHint = hint(KeyCode::Esc, "Esc", "back");

pub(crate) const HELP_HINT: KeyHint = hint(KeyCode::Char('?'), "?", "hjälp");

/// Keys handled by the tab switcher and quit in every view outside the voucher form.
pub(crate) const GLOBAL_HINTS: &[KeyHint] = &[
    hint(KeyCode::Char('1'), "1", "accounts"),
    hint(KeyCode::Char('2'), "2", "vouchers"),
    hint(KeyCode::Char('3'), "3", "reports"),
    hint(KeyCode::Char('4'), "4", "fiscal years"),
    HELP_HINT,
    hint(KeyCode::Char('q'), "q", "quit"),
];

const ACCOUNTS: &[KeyHint] = &[DOWN, UP, hint(KeyCode::Enter, "Enter", "huvudbok")];

const VOUCHERS: &[KeyHint] = &[
    DOWN,
    UP,
    hint(KeyCode::Char('n'), "n", "new"),
    hint(KeyCode::Enter, "Enter", "edit draft"),
    hint(KeyCode::Char('P'), "P", "post draft"),
    hint(KeyCode::Char('D'), "D", "delete draft"),
    hint(KeyCode::Char('S'), "S", "storno posted"),
    BACK,
];

const VOUCHER_FORM: &[KeyHint] = &[
    DOWN,
    UP,
    hint(KeyCode::Char('i'), "i/Enter", "edit field"),
    hint(KeyCode::Char(' '), "Space", "toggle D/C or next VAT code"),
    hint(KeyCode::Char('+'), "+", "add line"),
    hint(KeyCode::Char('-'), "-", "remove last line"),
    hint(KeyCode::Char('s'), "Ctrl-S", "save draft"),
    hint(KeyCode::Esc, "Esc", "normal mode, then back"),
    HELP_HINT,
];

const HUVUDBOK: &[KeyHint] = &[
    DOWN,
    UP,
    hint(KeyCode::Char('['), "[", "previous year"),
    hint(KeyCode::Char(']'), "]", "next year"),
    hint(KeyCode::Char('d'), "d", "date range"),
    BACK,
];

const REPORTS: &[KeyHint] = &[
    DOWN,
    UP,
    hint(KeyCode::Tab, "Tab", "next report"),
    hint(KeyCode::BackTab, "BackTab", "previous report"),
    hint(KeyCode::Char('['), "[", "previous period"),
    hint(KeyCode::Char(']'), "]", "next period"),
    BACK,
];

const BALANSRAKNING: &[KeyHint] = &[
    DOWN,
    UP,
    hint(KeyCode::Tab, "Tab", "next report"),
    hint(KeyCode::BackTab, "BackTab", "previous report"),
    hint(KeyCode::Char('['), "[", "previous period"),
    hint(KeyCode::Char(']'), "]", "next period"),
    hint(KeyCode::Char('d'), "d", "as-of date"),
    BACK,
];

const FISCAL_YEARS: &[KeyHint] = &[DOWN, UP, BACK];

/// View-local keys only (no global keys).
pub(crate) fn hints(view: ViewId) -> &'static [KeyHint] {
    match view {
        ViewId::Accounts => ACCOUNTS,
        ViewId::Huvudbok => HUVUDBOK,
        ViewId::Vouchers => VOUCHERS,
        ViewId::VoucherForm => VOUCHER_FORM,
        ViewId::FiscalYears => FISCAL_YEARS,
    }
}

/// Keys of one report; `d` exists only where the report is keyed by a date.
pub(crate) fn report_hints(kind: ReportKind) -> &'static [KeyHint] {
    match kind {
        ReportKind::BalansRakning => BALANSRAKNING,
        ReportKind::Saldobalans | ReportKind::ResultatRakning | ReportKind::Moms => REPORTS,
    }
}

/// Every key of the active view, including the global keys where they apply.
pub(crate) fn mode_hints(mode: &ViewMode) -> Vec<KeyHint> {
    let (local, global) = match mode {
        ViewMode::ChartOfAccounts => (hints(ViewId::Accounts), true),
        ViewMode::Huvudbok { .. } => (hints(ViewId::Huvudbok), true),
        ViewMode::Vouchers { .. } => (hints(ViewId::Vouchers), true),
        ViewMode::VoucherEdit(_) => (hints(ViewId::VoucherForm), false),
        ViewMode::Reports { state } => (report_hints(state.kind), true),
        ViewMode::FiscalYears { .. } => (hints(ViewId::FiscalYears), true),
    };
    let mut all = local.to_vec();
    if global {
        all.extend_from_slice(GLOBAL_HINTS);
    }
    all
}

fn join(hints: &[KeyHint]) -> String {
    let mut parts: Vec<(String, &str)> = Vec::new();
    for hint in hints {
        match parts.last_mut() {
            Some((labels, description)) if *description == hint.description => {
                labels.push('/');
                labels.push_str(hint.label);
            }
            _ => parts.push((hint.label.to_string(), hint.description)),
        }
    }
    let parts: Vec<String> = parts.iter().map(|(k, d)| format!("{k}: {d}")).collect();
    parts.join("  ")
}

fn footer(local: &[KeyHint]) -> String {
    let local = join(local);
    let global = join(GLOBAL_HINTS);
    if local.is_empty() {
        global
    } else {
        format!("{local}  {global}")
    }
}

pub(crate) fn footer_text(view: ViewId) -> String {
    footer(hints(view))
}

pub(crate) fn report_footer_text(kind: ReportKind) -> String {
    footer(report_hints(kind))
}

pub(crate) fn form_footer(mode: &crate::form::FormMode) -> &'static str {
    use crate::form::FormMode;
    match mode {
        FormMode::Normal => "hjkl/arrows: navigate  i/Enter/Space: insert  +/-: lines  Ctrl-S: save draft  ?: help  Esc: back",
        FormMode::Insert => "Esc: normal mode  Enter: confirm field  Ctrl-S: save draft  (type to edit)",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_footer_merges_keys_with_the_same_description() {
        let text = footer_text(ViewId::Accounts);
        assert!(text.starts_with("j/k: scroll  Enter: huvudbok"), "{text}");
        assert!(text.ends_with("q: quit"), "{text}");
    }

    #[test]
    fn test_footer_lists_the_help_key_before_quit() {
        let text = footer_text(ViewId::Accounts);
        assert!(text.ends_with("?: hjälp  q: quit"), "{text}");
    }

    #[test]
    fn test_only_balansrakning_has_the_date_key() {
        let has_d = |kind| {
            report_hints(kind)
                .iter()
                .any(|h| h.code == KeyCode::Char('d'))
        };
        assert!(has_d(ReportKind::BalansRakning));
        assert!(!has_d(ReportKind::Saldobalans));
        assert!(!has_d(ReportKind::ResultatRakning));
        assert!(!has_d(ReportKind::Moms));
    }
}
