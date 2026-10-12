use super::lexer::Token;
use super::model::{BalanceKind, Sie4Balance, Sie4Transaction, Sie4Voucher};
use super::parser::Sie4ParseError;
use crate::money::Amount;
use chrono::NaiveDate;

/// The text of field `i`; `None` when it is absent, empty or an object list.
pub(super) fn field(fields: &[Token], i: usize) -> Option<&str> {
    match fields.get(i)? {
        Token::Bare(s) | Token::Quoted(s) if !s.is_empty() => Some(s),
        _ => None,
    }
}

pub(super) fn required<'a>(
    fields: &'a [Token],
    i: usize,
    what: &str,
    line: usize,
) -> Result<&'a str, Sie4ParseError> {
    field(fields, i).ok_or_else(|| Sie4ParseError::at(line, format!("missing {what}")))
}

pub(super) fn parse_amount(s: &str, line: usize) -> Result<Amount, Sie4ParseError> {
    let body = s.strip_prefix('-').unwrap_or(s);
    let (int, frac) = body.split_once('.').unwrap_or((body, "0"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(int) || !digits(frac) || frac.len() > 2 {
        let message = format!("invalid amount {s:?}: digits with at most two decimals after '.'");
        return Err(Sie4ParseError::at(line, message));
    }
    s.parse::<Amount>()
        .map_err(|_| Sie4ParseError::at(line, format!("invalid amount {s:?}")))
}

pub(super) fn parse_date(s: &str, line: usize) -> Result<NaiveDate, Sie4ParseError> {
    let date = (s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| NaiveDate::parse_from_str(s, "%Y%m%d").ok())
        .flatten();
    date.ok_or_else(|| Sie4ParseError::at(line, format!("invalid date {s:?}, expected YYYYMMDD")))
}

pub(super) fn parse_number<T: std::str::FromStr>(
    s: &str,
    what: &str,
    line: usize,
) -> Result<T, Sie4ParseError> {
    s.parse()
        .map_err(|_| Sie4ParseError::at(line, format!("invalid {what} {s:?}")))
}

fn optional_date(
    fields: &[Token],
    i: usize,
    line: usize,
) -> Result<Option<NaiveDate>, Sie4ParseError> {
    field(fields, i).map(|s| parse_date(s, line)).transpose()
}

pub(super) fn parse_balance(
    kind: BalanceKind,
    fields: &[Token],
    line: usize,
) -> Result<Sie4Balance, Sie4ParseError> {
    Ok(Sie4Balance {
        kind,
        year_index: parse_number(required(fields, 0, "year index", line)?, "year index", line)?,
        account: parse_number(required(fields, 1, "account", line)?, "account", line)?,
        amount: parse_amount(required(fields, 2, "amount", line)?, line)?,
    })
}

pub(super) fn parse_ver(fields: &[Token], line: usize) -> Result<Sie4Voucher, Sie4ParseError> {
    if fields.len() < 3 {
        return Err(Sie4ParseError::at(
            line,
            "#VER needs series, number and date",
        ));
    }
    let number = field(fields, 1).map(|s| parse_number(s, "voucher number", line));
    Ok(Sie4Voucher {
        series: field(fields, 0).unwrap_or_default().to_string(),
        number: number.transpose()?,
        date: parse_date(required(fields, 2, "voucher date", line)?, line)?,
        text: field(fields, 3).unwrap_or_default().to_string(),
        registered_on: optional_date(fields, 4, line)?,
        sign: field(fields, 5).map(str::to_string),
        transactions: Vec::new(),
    })
}

pub(super) fn parse_trans(
    fields: &[Token],
    line: usize,
) -> Result<Sie4Transaction, Sie4ParseError> {
    let account = parse_number(required(fields, 0, "account", line)?, "account", line)?;
    let Some(Token::Objects(objects)) = fields.get(1) else {
        return Err(Sie4ParseError::at(
            line,
            "expected object list {} after account",
        ));
    };
    Ok(Sie4Transaction {
        account,
        amount: parse_amount(required(fields, 2, "amount", line)?, line)?,
        date: optional_date(fields, 3, line)?,
        text: field(fields, 4).map(str::to_string),
        has_objects: !objects.is_empty(),
    })
}
