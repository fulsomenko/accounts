use super::encoding::from_cp437;
use super::lexer::{lex_line, Line, Token};
use super::model::{BalanceKind, Sie4Account, Sie4Document, Sie4Voucher, Sie4Year};
use super::records::{
    field, parse_balance, parse_date, parse_number, parse_trans, parse_ver, required,
};
use chrono::NaiveDate;
use std::collections::BTreeMap;

/// A malformed or unsupported SIE file, with the 1-based line it was found on.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("SIE line {line}: {message}")]
pub struct Sie4ParseError {
    pub line: usize,
    pub message: String,
}

impl Sie4ParseError {
    pub(crate) fn at(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

impl From<Sie4ParseError> for accounting_core::AccountingError {
    fn from(e: Sie4ParseError) -> Self {
        accounting_core::AccountingError::SieFormatError {
            message: e.to_string(),
        }
    }
}

/// Parses a SIE 4 file (CP437 bytes) into a document, ignoring unknown records.
pub fn parse_sie4(bytes: &[u8]) -> Result<Sie4Document, Sie4ParseError> {
    let text = from_cp437(bytes);
    let mut builder = DocBuilder::default();
    for (i, raw) in text.split('\n').enumerate() {
        let line = i + 1;
        builder.last_line = line;
        match lex_line(raw, line)? {
            Line::Blank => {}
            Line::Open => builder.open_block(line)?,
            Line::Close => builder.close_block(line)?,
            Line::Record { label, fields } => builder.apply(&label, &fields, line)?,
        }
    }
    builder.finish()
}

#[derive(Default)]
struct DocBuilder {
    program: (String, String),
    generated: Option<(NaiveDate, Option<String>)>,
    sietyp_seen: bool,
    company: Option<String>,
    org_number: Option<String>,
    chart_type: Option<String>,
    years: Vec<Sie4Year>,
    accounts: Vec<Sie4Account>,
    sru: BTreeMap<u32, Vec<String>>,
    balances: Vec<super::model::Sie4Balance>,
    vouchers: Vec<Sie4Voucher>,
    open_voucher: Option<Sie4Voucher>,
    in_block: bool,
    ksumma_open: bool,
    ksumma_closed: bool,
    last_line: usize,
}

impl DocBuilder {
    fn apply(&mut self, label: &str, f: &[Token], line: usize) -> Result<(), Sie4ParseError> {
        if self.open_voucher.is_some() {
            return self.apply_in_voucher(label, f, line);
        }
        match label {
            "#PROGRAM" => self.program = text_pair(f),
            "#FORMAT" => check_format(f, line)?,
            "#GEN" => self.generated = Some(parse_gen(f, line)?),
            "#SIETYP" => self.set_sietyp(f, line)?,
            "#FNAMN" => self.company = Some(required(f, 0, "company name", line)?.to_string()),
            "#ORGNR" => self.org_number = field(f, 0).map(str::to_string),
            "#KPTYP" => self.chart_type = field(f, 0).map(str::to_string),
            "#VALUTA" => check_currency(f, line)?,
            "#RAR" => self.years.push(parse_year(f, line)?),
            "#KONTO" => self.add_account(f, line)?,
            "#SRU" => self.add_sru(f, line)?,
            "#IB" => self.balances.push(parse_balance(BalanceKind::Ib, f, line)?),
            "#UB" => self.balances.push(parse_balance(BalanceKind::Ub, f, line)?),
            "#RES" => self
                .balances
                .push(parse_balance(BalanceKind::Res, f, line)?),
            "#VER" => self.open_voucher = Some(parse_ver(f, line)?),
            "#TRANS" => return Err(Sie4ParseError::at(line, "#TRANS outside a #VER block")),
            "#KSUMMA" => self.note_ksumma(f),
            _ => {}
        }
        Ok(())
    }

    fn apply_in_voucher(
        &mut self,
        label: &str,
        f: &[Token],
        line: usize,
    ) -> Result<(), Sie4ParseError> {
        if !self.in_block {
            return Err(Sie4ParseError::at(
                line,
                "#VER is not followed by a { block",
            ));
        }
        match label {
            "#TRANS" => {
                let trans = parse_trans(f, line)?;
                if let Some(v) = self.open_voucher.as_mut() {
                    v.transactions.push(trans);
                }
                Ok(())
            }
            "#VER" => Err(Sie4ParseError::at(line, "#VER inside an unclosed block")),
            _ => Ok(()),
        }
    }

    fn open_block(&mut self, line: usize) -> Result<(), Sie4ParseError> {
        if self.open_voucher.is_none() || self.in_block {
            return Err(Sie4ParseError::at(line, "{ without a preceding #VER"));
        }
        self.in_block = true;
        Ok(())
    }

    fn close_block(&mut self, line: usize) -> Result<(), Sie4ParseError> {
        match self.open_voucher.take() {
            Some(v) if self.in_block => {
                self.vouchers.push(v);
                self.in_block = false;
                Ok(())
            }
            _ => Err(Sie4ParseError::at(line, "} without an open block")),
        }
    }

    fn set_sietyp(&mut self, f: &[Token], line: usize) -> Result<(), Sie4ParseError> {
        if field(f, 0) != Some("4") {
            let message = "#SIETYP must be 4: only SIE type 4 can be imported";
            return Err(Sie4ParseError::at(line, message));
        }
        self.sietyp_seen = true;
        Ok(())
    }

    fn add_account(&mut self, f: &[Token], line: usize) -> Result<(), Sie4ParseError> {
        let number = parse_number(required(f, 0, "account", line)?, "account", line)?;
        if self.accounts.iter().any(|a| a.number == number) {
            return Ok(());
        }
        let name = field(f, 1).unwrap_or_default().to_string();
        self.accounts.push(Sie4Account {
            number,
            name,
            sru_codes: Vec::new(),
        });
        Ok(())
    }

    fn add_sru(&mut self, f: &[Token], line: usize) -> Result<(), Sie4ParseError> {
        let number = parse_number(required(f, 0, "account", line)?, "account", line)?;
        let code = required(f, 1, "SRU code", line)?.to_string();
        self.sru.entry(number).or_default().push(code);
        Ok(())
    }

    fn note_ksumma(&mut self, f: &[Token]) {
        if field(f, 0).is_some() {
            self.ksumma_closed = true;
        } else {
            self.ksumma_open = true;
        }
    }

    fn check_complete(&self) -> Result<(), Sie4ParseError> {
        let end = self.last_line;
        if self.open_voucher.is_some() {
            return Err(Sie4ParseError::at(
                end,
                "unclosed #VER block at end of file",
            ));
        }
        if self.ksumma_open && !self.ksumma_closed {
            return Err(Sie4ParseError::at(end, "file truncated (#KSUMMA)"));
        }
        if !self.sietyp_seen {
            let message = "missing #SIETYP: only SIE type 4 can be imported";
            return Err(Sie4ParseError::at(end, message));
        }
        Ok(())
    }

    fn finish(mut self) -> Result<Sie4Document, Sie4ParseError> {
        self.check_complete()?;
        let end = self.last_line;
        let (generated_on, generated_by) = self
            .generated
            .take()
            .ok_or_else(|| Sie4ParseError::at(end, "missing #GEN"))?;
        let company_name = self
            .company
            .take()
            .ok_or_else(|| Sie4ParseError::at(end, "missing #FNAMN"))?;
        let accounts = attach_sru(std::mem::take(&mut self.accounts), self.sru);
        Ok(Sie4Document {
            program_name: self.program.0,
            program_version: self.program.1,
            generated_on,
            generated_by,
            company_name,
            org_number: self.org_number,
            chart_type: self.chart_type,
            years: self.years,
            accounts,
            balances: self.balances,
            vouchers: self.vouchers,
        })
    }
}

fn attach_sru(
    mut accounts: Vec<Sie4Account>,
    mut sru: BTreeMap<u32, Vec<String>>,
) -> Vec<Sie4Account> {
    for account in &mut accounts {
        account.sru_codes = sru.remove(&account.number).unwrap_or_default();
    }
    accounts.extend(sru.into_iter().map(|(number, sru_codes)| Sie4Account {
        number,
        name: String::new(),
        sru_codes,
    }));
    accounts
}

fn text_pair(f: &[Token]) -> (String, String) {
    let text = |i| field(f, i).unwrap_or_default().to_string();
    (text(0), text(1))
}

fn check_format(f: &[Token], line: usize) -> Result<(), Sie4ParseError> {
    match field(f, 0) {
        Some(other) if other != "PC8" => {
            let message = format!("unsupported #FORMAT {other}; SIE 4 allows only PC8");
            Err(Sie4ParseError::at(line, message))
        }
        _ => Ok(()),
    }
}

fn check_currency(f: &[Token], line: usize) -> Result<(), Sie4ParseError> {
    match field(f, 0) {
        Some(other) if other != "SEK" => {
            let message = format!("unsupported #VALUTA {other}; only SEK can be imported");
            Err(Sie4ParseError::at(line, message))
        }
        _ => Ok(()),
    }
}

fn parse_gen(f: &[Token], line: usize) -> Result<(NaiveDate, Option<String>), Sie4ParseError> {
    let date = parse_date(required(f, 0, "generation date", line)?, line)?;
    Ok((date, field(f, 1).map(str::to_string)))
}

fn parse_year(f: &[Token], line: usize) -> Result<Sie4Year, Sie4ParseError> {
    let index = parse_number(required(f, 0, "year index", line)?, "year index", line)?;
    let start = parse_date(required(f, 1, "year start", line)?, line)?;
    let end = parse_date(required(f, 2, "year end", line)?, line)?;
    Ok(Sie4Year { index, start, end })
}
