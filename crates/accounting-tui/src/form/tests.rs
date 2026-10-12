use super::keys::handle_form_key;
use super::*;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn form() -> VoucherForm {
    VoucherForm::new(NaiveDate::from_ymd_opt(2026, 3, 31).unwrap())
}

fn key(form: &mut VoucherForm, code: KeyCode) {
    handle_form_key(form, KeyEvent::new(code, KeyModifiers::NONE), &[]);
}

#[test]
fn test_new_uses_injected_date() {
    assert_eq!(form().date, "2026-03-31");
}

#[test]
fn test_comma_decimal_is_stored_as_dot() {
    let mut form = form();
    form.focused = FormFocus::Line(0, LineField::Amount);
    for c in "12,50".chars() {
        form.type_char(c);
    }
    assert_eq!(form.lines[0].amount, "12.50");
    assert_eq!(form.debit_total(), Amount::from_ore(1250));
}

#[test]
fn test_minus_in_insert_mode_types_into_date() {
    let mut form = form();
    form.mode = FormMode::Insert;
    key(&mut form, KeyCode::Char('-'));
    assert!(form.date.ends_with('-'), "{}", form.date);
    assert_eq!(form.lines.len(), 2);
    assert_eq!(form.mode, FormMode::Insert);
}

#[test]
fn test_plus_in_insert_mode_types_into_description() {
    let mut form = form();
    form.focused = FormFocus::Description;
    form.mode = FormMode::Insert;
    key(&mut form, KeyCode::Char('+'));
    assert_eq!(form.description, "+");
    assert_eq!(form.lines.len(), 2);
}

#[test]
fn test_minus_in_normal_mode_removes_line_above_two() {
    let mut form = form();
    key(&mut form, KeyCode::Char('+'));
    assert_eq!(form.lines.len(), 3);
    key(&mut form, KeyCode::Char('-'));
    assert_eq!(form.lines.len(), 2);
    key(&mut form, KeyCode::Char('-'));
    assert_eq!(form.lines.len(), 2);
}

#[test]
fn test_space_on_vat_field_cycles_code() {
    let mut form = form();
    form.focused = FormFocus::Line(0, LineField::VatCode);
    key(&mut form, KeyCode::Char(' '));
    assert_eq!(form.lines[0].vat_code, Some(VatCode::Out25));
    assert_eq!(form.mode, FormMode::Normal);
}

#[test]
fn test_typing_in_underlag_field_fills_underlag_list() {
    let mut form = form();
    form.focused = FormFocus::Underlag;
    for c in "kvitto-1.pdf, faktura 22".chars() {
        form.type_char(c);
    }
    assert_eq!(form.underlag, ["kvitto-1.pdf", "faktura 22"]);
    form.backspace();
    assert_eq!(form.underlag_text, "kvitto-1.pdf, faktura 2");
}
