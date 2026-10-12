use crate::error::{CliError, CliResult};
use accounting_api::ApiError;
use serde::{Serialize, Serializer};
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Table,
    Json,
}

impl OutputFormat {
    pub fn from_flag(json: bool) -> Self {
        if json {
            OutputFormat::Json
        } else {
            OutputFormat::Table
        }
    }
}

/// A command result that can print itself as a table. JSON comes from Serialize.
pub trait Render: Serialize {
    fn render_table(&self, out: &mut dyn Write) -> io::Result<()>;
}

#[derive(Serialize)]
pub struct CliResponse<'a, T: Serialize> {
    pub success: bool,
    pub api_version: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<&'a T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ApiError>,
}

type TableFn<S> = fn(&mut dyn Write, &S) -> io::Result<()>;

/// A domain value printed as a table and serialised as its wire DTO.
pub struct Rendered<S, D> {
    source: S,
    dto: D,
    table: TableFn<S>,
}

impl<S, D> Rendered<S, D> {
    pub fn new(source: S, dto: D, table: TableFn<S>) -> Self {
        Rendered { source, dto, table }
    }
}

impl<D> Rendered<String, D> {
    pub fn line(dto: D, text: String) -> Self {
        Rendered::new(text, dto, |out, text| writeln!(out, "{text}"))
    }
}

impl<S, D: Serialize> Serialize for Rendered<S, D> {
    fn serialize<Ser: Serializer>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error> {
        self.dto.serialize(serializer)
    }
}

impl<S, D: Serialize> Render for Rendered<S, D> {
    fn render_table(&self, out: &mut dyn Write) -> io::Result<()> {
        (self.table)(out, &self.source)
    }
}

fn stdout_error(source: io::Error) -> CliError {
    CliError::WriteFile {
        path: "<stdout>".into(),
        source,
    }
}

pub fn emit<T: Render>(format: OutputFormat, value: &T, out: &mut dyn Write) -> CliResult<()> {
    match format {
        OutputFormat::Table => value.render_table(out).map_err(stdout_error),
        OutputFormat::Json => {
            let response = CliResponse {
                success: true,
                api_version: "v1",
                data: Some(value),
                error: None,
            };
            serde_json::to_writer(&mut *out, &response)?;
            writeln!(out).map_err(stdout_error)
        }
    }
}

pub fn emit_stdout<T: Render>(format: OutputFormat, value: &T) -> CliResult<()> {
    emit(format, value, &mut io::stdout().lock())
}

pub fn emit_error(format: OutputFormat, err: &CliError, err_out: &mut dyn Write) {
    let _ = match format {
        OutputFormat::Table => writeln!(err_out, "Error: {err}"),
        OutputFormat::Json => write_error_envelope(err, err_out),
    };
}

fn write_error_envelope(err: &CliError, err_out: &mut dyn Write) -> io::Result<()> {
    let response: CliResponse<'_, ()> = CliResponse {
        success: false,
        api_version: "v1",
        data: None,
        error: Some(err.to_api_error()),
    };
    serde_json::to_writer(&mut *err_out, &response)?;
    writeln!(err_out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize)]
    struct Sample {
        amount: String,
    }

    impl Render for Sample {
        fn render_table(&self, out: &mut dyn Write) -> io::Result<()> {
            writeln!(out, "amount {}", self.amount)
        }
    }

    #[test]
    fn test_emit_json_is_one_line() {
        let mut buf = Vec::new();
        let value = Sample {
            amount: "1.00".into(),
        };
        emit(OutputFormat::Json, &value, &mut buf).unwrap();
        let text = String::from_utf8(buf).unwrap();
        assert_eq!(text.lines().count(), 1);
        assert!(text.contains(r#""data":{"amount":"1.00"}"#));
        assert!(text.contains(r#""api_version":"v1""#));
    }

    #[test]
    fn test_emit_table_uses_render_table() {
        let mut buf = Vec::new();
        let value = Sample {
            amount: "1.00".into(),
        };
        emit(OutputFormat::Table, &value, &mut buf).unwrap();
        assert_eq!(String::from_utf8(buf).unwrap(), "amount 1.00\n");
    }

    #[test]
    fn test_emit_error_json_has_code_and_success_false() {
        let mut buf = Vec::new();
        let err = CliError::NoFiscalYear {
            calendar_year: 2030,
        };
        emit_error(OutputFormat::Json, &err, &mut buf);
        let value: serde_json::Value = serde_json::from_slice(&buf).unwrap();
        assert_eq!(value["success"], false);
        assert_eq!(value["error"]["code"], "NOT_FOUND");
    }
}
