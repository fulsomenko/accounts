use super::VoucherForm;

#[derive(Debug, Clone, PartialEq)]
pub enum LineField {
    Account,
    Side,
    Amount,
    VatCode,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FormFocus {
    Date,
    Description,
    Underlag,
    Line(usize, LineField),
}

impl VoucherForm {
    pub fn focus_next(&mut self) {
        self.focused = match &self.focused.clone() {
            FormFocus::Date => FormFocus::Description,
            FormFocus::Description => FormFocus::Underlag,
            FormFocus::Underlag => FormFocus::Line(0, LineField::Account),
            FormFocus::Line(i, LineField::Account) => FormFocus::Line(*i, LineField::Side),
            FormFocus::Line(i, LineField::Side) => FormFocus::Line(*i, LineField::Amount),
            FormFocus::Line(i, LineField::Amount) => FormFocus::Line(*i, LineField::VatCode),
            FormFocus::Line(i, LineField::VatCode) => {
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
                FormFocus::Line(self.lines.len().saturating_sub(1), LineField::VatCode)
            }
            FormFocus::Description => FormFocus::Date,
            FormFocus::Underlag => FormFocus::Description,
            FormFocus::Line(0, LineField::Account) => FormFocus::Underlag,
            FormFocus::Line(i, LineField::Account) => FormFocus::Line(*i - 1, LineField::VatCode),
            FormFocus::Line(i, LineField::Side) => FormFocus::Line(*i, LineField::Account),
            FormFocus::Line(i, LineField::Amount) => FormFocus::Line(*i, LineField::Side),
            FormFocus::Line(i, LineField::VatCode) => FormFocus::Line(*i, LineField::Amount),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn form() -> VoucherForm {
        VoucherForm::new(NaiveDate::from_ymd_opt(2026, 3, 1).unwrap())
    }

    #[test]
    fn test_focus_order_date_description_underlag_then_lines() {
        let mut form = form();
        let mut seen = vec![form.focused.clone()];
        for _ in 0..3 {
            form.focus_next();
            seen.push(form.focused.clone());
        }
        assert_eq!(
            seen,
            vec![
                FormFocus::Date,
                FormFocus::Description,
                FormFocus::Underlag,
                FormFocus::Line(0, LineField::Account),
            ]
        );
    }

    #[test]
    fn test_focus_line_order_includes_vat_code_before_next_line() {
        let mut form = form();
        form.focused = FormFocus::Line(0, LineField::Account);
        let mut seen = Vec::new();
        for _ in 0..4 {
            form.focus_next();
            seen.push(form.focused.clone());
        }
        assert_eq!(
            seen,
            vec![
                FormFocus::Line(0, LineField::Side),
                FormFocus::Line(0, LineField::Amount),
                FormFocus::Line(0, LineField::VatCode),
                FormFocus::Line(1, LineField::Account),
            ]
        );
    }

    #[test]
    fn test_focus_prev_walks_the_order_backwards_and_wraps() {
        let mut form = form();
        form.focus_prev();
        assert_eq!(form.focused, FormFocus::Line(1, LineField::VatCode));
        form.focused = FormFocus::Line(0, LineField::Account);
        form.focus_prev();
        assert_eq!(form.focused, FormFocus::Underlag);
    }
}
