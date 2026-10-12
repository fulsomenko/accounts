use accounting_domain::chart::Account;
use accounting_domain::{AccountNumber, Amount, VatCode, VoucherId};
use chrono::NaiveDate;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq)]
pub enum Side {
    Debit,
    Credit,
}

impl Side {
    pub fn toggle(&self) -> Self {
        match self {
            Side::Debit => Side::Credit,
            Side::Credit => Side::Debit,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            Side::Debit => "D",
            Side::Credit => "C",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FormLine {
    pub account: String,
    pub side: Side,
    pub amount: String,
    pub resolved_name: Option<String>,
    pub description: Option<String>,
    pub vat_code: Option<VatCode>,
}

impl FormLine {
    pub fn new() -> Self {
        Self {
            account: String::new(),
            side: Side::Debit,
            amount: String::new(),
            resolved_name: None,
            description: None,
            vat_code: None,
        }
    }

    pub fn amount_valid(&self) -> bool {
        Amount::from_str(&self.amount).is_ok_and(|a| a > Amount::ZERO)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LineField {
    Account,
    Side,
    Amount,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FormFocus {
    Date,
    Description,
    Line(usize, LineField),
}

#[derive(Debug, Clone, PartialEq)]
pub enum FormMode {
    Normal,
    Insert,
}

#[derive(Clone)]
pub struct VoucherForm {
    pub draft_id: Option<VoucherId>,
    pub date: String,
    pub description: String,
    pub lines: Vec<FormLine>,
    pub focused: FormFocus,
    pub mode: FormMode,
    pub underlag: Vec<String>,
    pub suggestions: Vec<(AccountNumber, String)>,
    pub suggestion_cursor: usize,
}

impl VoucherForm {
    pub fn new(today: NaiveDate) -> Self {
        Self {
            draft_id: None,
            date: today.format("%Y-%m-%d").to_string(),
            description: String::new(),
            lines: vec![FormLine::new(), FormLine::new()],
            focused: FormFocus::Date,
            mode: FormMode::Normal,
            underlag: Vec::new(),
            suggestions: Vec::new(),
            suggestion_cursor: 0,
        }
    }

    pub fn debit_total(&self) -> Amount {
        self.total(&Side::Debit)
    }

    pub fn credit_total(&self) -> Amount {
        self.total(&Side::Credit)
    }

    fn total(&self, side: &Side) -> Amount {
        self.lines
            .iter()
            .filter(|l| &l.side == side)
            .filter_map(|l| Amount::from_str(&l.amount).ok())
            .sum()
    }

    pub fn is_balanced(&self) -> bool {
        let d = self.debit_total();
        let c = self.credit_total();
        d == c && d > Amount::ZERO
    }

    pub fn has_suggestions(&self) -> bool {
        !self.suggestions.is_empty()
    }

    pub fn update_suggestions(&mut self, accounts: &[Account]) {
        let query = match &self.focused {
            FormFocus::Line(i, LineField::Account) => self.lines[*i].account.clone(),
            _ => {
                self.suggestions.clear();
                return;
            }
        };
        if query.is_empty() {
            self.suggestions.clear();
            return;
        }
        let q = query.to_lowercase();
        self.suggestions = accounts
            .iter()
            .filter(|a| {
                a.number.to_string().starts_with(&query) || a.name.to_lowercase().contains(&q)
            })
            .take(8)
            .map(|a| (a.number, a.name.clone()))
            .collect();
        if self.suggestion_cursor >= self.suggestions.len() {
            self.suggestion_cursor = 0;
        }
    }

    pub fn select_suggestion(&mut self) {
        if let Some((num, name)) = self.suggestions.get(self.suggestion_cursor).cloned() {
            if let FormFocus::Line(i, LineField::Account) = self.focused.clone() {
                self.lines[i].account = num.to_string();
                self.lines[i].resolved_name = Some(name);
            }
        }
        self.suggestions.clear();
        self.suggestion_cursor = 0;
    }

    pub fn clear_suggestions(&mut self) {
        self.suggestions.clear();
        self.suggestion_cursor = 0;
    }

    pub fn resolve_names(&mut self, accounts: &[Account]) {
        for line in &mut self.lines {
            if let Ok(num) = AccountNumber::from_str(&line.account) {
                line.resolved_name = accounts
                    .iter()
                    .find(|a| a.number == num)
                    .map(|a| a.name.clone());
            } else {
                line.resolved_name = None;
            }
        }
    }

    pub fn type_char(&mut self, c: char) {
        match &self.focused.clone() {
            FormFocus::Date => {
                if c.is_ascii_digit() || c == '-' {
                    self.date.push(c);
                }
            }
            FormFocus::Description => self.description.push(c),
            FormFocus::Line(i, LineField::Account) => {
                if c.is_ascii_digit() {
                    self.lines[*i].account.push(c);
                }
            }
            FormFocus::Line(i, LineField::Amount) => {
                if c.is_ascii_digit() || c == '.' {
                    self.lines[*i].amount.push(c);
                }
            }
            FormFocus::Line(i, LineField::Side) => {
                self.lines[*i].side = self.lines[*i].side.toggle();
            }
        }
    }

    pub fn backspace(&mut self) {
        match &self.focused.clone() {
            FormFocus::Date => {
                self.date.pop();
            }
            FormFocus::Description => {
                self.description.pop();
            }
            FormFocus::Line(i, LineField::Account) => {
                self.lines[*i].account.pop();
            }
            FormFocus::Line(i, LineField::Amount) => {
                self.lines[*i].amount.pop();
            }
            _ => {}
        }
    }

    pub fn focus_next(&mut self) {
        self.focused = match &self.focused.clone() {
            FormFocus::Date => FormFocus::Description,
            FormFocus::Description => FormFocus::Line(0, LineField::Account),
            FormFocus::Line(i, LineField::Account) => FormFocus::Line(*i, LineField::Side),
            FormFocus::Line(i, LineField::Side) => FormFocus::Line(*i, LineField::Amount),
            FormFocus::Line(i, LineField::Amount) => {
                let next = i + 1;
                if next < self.lines.len() {
                    FormFocus::Line(next, LineField::Account)
                } else {
                    FormFocus::Date
                }
            }
        };
    }

    pub fn focus_prev(&mut self) {
        self.focused = match &self.focused.clone() {
            FormFocus::Date => {
                FormFocus::Line(self.lines.len().saturating_sub(1), LineField::Amount)
            }
            FormFocus::Description => FormFocus::Date,
            FormFocus::Line(0, LineField::Account) => FormFocus::Description,
            FormFocus::Line(i, LineField::Account) => FormFocus::Line(*i - 1, LineField::Amount),
            FormFocus::Line(i, LineField::Side) => FormFocus::Line(*i, LineField::Account),
            FormFocus::Line(i, LineField::Amount) => FormFocus::Line(*i, LineField::Side),
        };
    }

    pub fn add_line(&mut self) {
        self.lines.push(FormLine::new());
        let idx = self.lines.len() - 1;
        self.focused = FormFocus::Line(idx, LineField::Account);
    }

    pub fn remove_last_line(&mut self) {
        if self.lines.len() > 2 {
            self.lines.pop();
            let last = self.lines.len() - 1;
            self.focused = FormFocus::Line(last, LineField::Amount);
        }
    }
}
