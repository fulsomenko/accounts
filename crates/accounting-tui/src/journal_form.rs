use accounting_core::Decimal;
use accounting_domain::Account;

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
}

impl FormLine {
    pub fn new() -> Self {
        Self {
            account: String::new(),
            side: Side::Debit,
            amount: String::new(),
            resolved_name: None,
        }
    }

    pub fn amount_valid(&self) -> bool {
        self.amount
            .parse::<Decimal>()
            .map(|d| d > Decimal::ZERO)
            .unwrap_or(false)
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
    CreatedBy,
    Line(usize, LineField),
}

#[derive(Debug, Clone, PartialEq)]
pub enum FormMode {
    Normal,
    Insert,
}

#[derive(Clone)]
pub struct JournalCreateForm {
    pub date: String,
    pub description: String,
    pub created_by: String,
    pub lines: Vec<FormLine>,
    pub focused: FormFocus,
    pub mode: FormMode,
    pub error: Option<String>,
    pub suggestions: Vec<(u32, String)>,
    pub suggestion_cursor: usize,
}

impl JournalCreateForm {
    pub fn new() -> Self {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        Self {
            date: today,
            description: String::new(),
            created_by: String::new(),
            lines: vec![FormLine::new(), FormLine::new()],
            focused: FormFocus::Date,
            mode: FormMode::Normal,
            error: None,
            suggestions: Vec::new(),
            suggestion_cursor: 0,
        }
    }

    pub fn debit_total(&self) -> Decimal {
        self.lines
            .iter()
            .filter(|l| l.side == Side::Debit)
            .filter_map(|l| l.amount.parse::<Decimal>().ok())
            .sum()
    }

    pub fn credit_total(&self) -> Decimal {
        self.lines
            .iter()
            .filter(|l| l.side == Side::Credit)
            .filter_map(|l| l.amount.parse::<Decimal>().ok())
            .sum()
    }

    pub fn is_balanced(&self) -> bool {
        let d = self.debit_total();
        let c = self.credit_total();
        d == c && d > Decimal::ZERO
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
                a.account_number.to_string().starts_with(&query)
                    || a.account_name.to_lowercase().contains(&q)
            })
            .take(8)
            .map(|a| (a.account_number, a.account_name.clone()))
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
            if let Ok(num) = line.account.parse::<u32>() {
                line.resolved_name = accounts
                    .iter()
                    .find(|a| a.account_number == num)
                    .map(|a| a.account_name.clone());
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
            FormFocus::CreatedBy => self.created_by.push(c),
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
        self.error = None;
    }

    pub fn backspace(&mut self) {
        match &self.focused.clone() {
            FormFocus::Date => {
                self.date.pop();
            }
            FormFocus::Description => {
                self.description.pop();
            }
            FormFocus::CreatedBy => {
                self.created_by.pop();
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
            FormFocus::Description => FormFocus::CreatedBy,
            FormFocus::CreatedBy => FormFocus::Line(0, LineField::Account),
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
            FormFocus::CreatedBy => FormFocus::Description,
            FormFocus::Line(0, LineField::Account) => FormFocus::CreatedBy,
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
