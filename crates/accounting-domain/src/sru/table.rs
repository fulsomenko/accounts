use super::SruError;

const HEADER: &str = "field_code;label;sign;datatype;sru_codes_or_rule";
const EDITION_PREFIX: &str = "# edition;";
const KNOWN_RULES: [&str; 7] = [
    "year_start",
    "year_end",
    "arets_resultat_vinst",
    "arets_resultat_forlust",
    "bokford_skatt",
    "overskott",
    "underskott",
];
const KNOWN_FLAGS: [&str; 4] = [
    "uppdragstagare_ja",
    "uppdragstagare_nej",
    "revision_ja",
    "revision_nej",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldSign {
    None,
    Star,
    Plus,
    Minus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SruDatatype {
    NumeriskA,
    NumeriskB,
    DatumD,
    StrX,
}

/// How a field's value is produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldRule {
    Sru,
    Net { plus: u16, minus: u16 },
    Rule(String),
    Input,
    Flag(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpec {
    pub code: u16,
    pub label: String,
    pub sign: FieldSign,
    pub datatype: SruDatatype,
    pub rule: FieldRule,
}

/// One blankett's field table in SKV order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldTable {
    pub edition: String,
    pub fields: Vec<FieldSpec>,
}

impl FieldTable {
    pub fn parse(csv: &str) -> Result<Self, SruError> {
        let mut edition = None;
        let mut fields: Vec<FieldSpec> = Vec::new();
        let mut header_seen = false;
        for (index, raw) in csv.lines().enumerate() {
            let line = index + 1;
            if let Some(rest) = raw.strip_prefix(EDITION_PREFIX) {
                edition.get_or_insert_with(|| rest.to_string());
            } else if raw.starts_with('#') || raw.trim().is_empty() {
                continue;
            } else if !header_seen {
                expect_header(raw, line)?;
                header_seen = true;
            } else {
                let spec = parse_row(raw, line)?;
                if fields.iter().any(|f| f.code == spec.code) {
                    return Err(table_err(line, format!("duplicate field {}", spec.code)));
                }
                fields.push(spec);
            }
        }
        let edition = edition.ok_or_else(|| table_err(1, "missing '# edition;' line".into()))?;
        Ok(FieldTable { edition, fields })
    }

    pub fn ink2r() -> Result<Self, SruError> {
        Self::parse(include_str!("../../data/ink2r_fields.csv"))
    }

    pub fn ink2s() -> Result<Self, SruError> {
        Self::parse(include_str!("../../data/ink2s_fields.csv"))
    }

    pub fn get(&self, code: u16) -> Option<&FieldSpec> {
        self.fields.iter().find(|f| f.code == code)
    }
}

pub(super) fn table_err(line: usize, message: String) -> SruError {
    SruError::Table { line, message }
}

fn expect_header(raw: &str, line: usize) -> Result<(), SruError> {
    if raw == HEADER {
        return Ok(());
    }
    Err(table_err(line, format!("expected header '{HEADER}'")))
}

fn parse_row(raw: &str, line: usize) -> Result<FieldSpec, SruError> {
    let cols: Vec<&str> = raw.split(';').collect();
    let [code, label, sign, datatype, rule] = cols[..] else {
        return Err(table_err(
            line,
            format!("expected 5 columns, got {}", cols.len()),
        ));
    };
    let code = code
        .parse::<u16>()
        .map_err(|_| table_err(line, format!("invalid field code '{code}'")))?;
    Ok(FieldSpec {
        code,
        label: label.to_string(),
        sign: parse_sign(sign, line)?,
        datatype: parse_datatype(datatype, line)?,
        rule: parse_rule(rule, line)?,
    })
}

fn parse_sign(raw: &str, line: usize) -> Result<FieldSign, SruError> {
    match raw {
        "" => Ok(FieldSign::None),
        "*" => Ok(FieldSign::Star),
        "+" => Ok(FieldSign::Plus),
        "-" => Ok(FieldSign::Minus),
        other => Err(table_err(line, format!("unknown sign '{other}'"))),
    }
}

fn parse_datatype(raw: &str, line: usize) -> Result<SruDatatype, SruError> {
    match raw {
        "Numeriskt_A" => Ok(SruDatatype::NumeriskA),
        "Numeriskt_B" => Ok(SruDatatype::NumeriskB),
        "Datum_D" => Ok(SruDatatype::DatumD),
        "Str_X" => Ok(SruDatatype::StrX),
        other => Err(table_err(line, format!("unknown datatype '{other}'"))),
    }
}

fn parse_rule(raw: &str, line: usize) -> Result<FieldRule, SruError> {
    if raw == "sru" {
        return Ok(FieldRule::Sru);
    }
    if raw == "input" {
        return Ok(FieldRule::Input);
    }
    if let Some(flag) = raw.strip_prefix("flag:") {
        if KNOWN_FLAGS.contains(&flag) {
            return Ok(FieldRule::Flag(flag.to_string()));
        }
        return Err(table_err(line, format!("unknown flag '{flag}'")));
    }
    if let Some(name) = raw.strip_prefix("rule:") {
        if KNOWN_RULES.contains(&name) {
            return Ok(FieldRule::Rule(name.to_string()));
        }
        return Err(table_err(line, format!("unknown rule '{name}'")));
    }
    if let Some(pair) = raw.strip_prefix("net:") {
        return parse_net(pair, line);
    }
    Err(table_err(line, format!("unknown rule '{raw}'")))
}

fn parse_net(pair: &str, line: usize) -> Result<FieldRule, SruError> {
    let parsed = pair
        .split_once('+')
        .and_then(|(p, m)| Some((p.parse::<u16>().ok()?, m.parse::<u16>().ok()?)));
    match parsed {
        Some((plus, minus)) => Ok(FieldRule::Net { plus, minus }),
        None => Err(table_err(line, format!("invalid net rule '{pair}'"))),
    }
}
