use super::Account;
use crate::account_number::AccountNumber;
use crate::codes::SruCode;
use accounting_core::AccountingError;
use std::str::FromStr;

/// Exact first line of a chart CSV.
pub const CHART_CSV_HEADER: &str = "number;name;sru";

/// Why a chart CSV was rejected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ChartParseError {
    #[error("chart csv: first line must be `number;name;sru`")]
    BadHeader,
    #[error("chart csv line {line}: expected 3 `;`-separated fields, found {found}")]
    FieldCount { line: usize, found: usize },
    #[error("chart csv line {line}: invalid account number `{value}`")]
    BadNumber { line: usize, value: String },
    #[error("chart csv line {line}: blank or untrimmed account name")]
    BadName { line: usize },
    #[error("chart csv line {line}: invalid SRU code `{value}`")]
    BadSru { line: usize, value: String },
    #[error(
        "chart csv line {line}: account {number} does not follow {previous} in ascending order"
    )]
    NotAscending {
        line: usize,
        number: u16,
        previous: u16,
    },
}

impl From<ChartParseError> for AccountingError {
    fn from(e: ChartParseError) -> Self {
        AccountingError::InvalidInput {
            message: e.to_string(),
        }
    }
}

/// Parses the chart CSV. Lines are numbered from 1 (the header).
pub fn parse_chart_csv(text: &str) -> Result<Vec<Account>, ChartParseError> {
    let mut lines = text.split('\n');
    if lines.next() != Some(CHART_CSV_HEADER) {
        return Err(ChartParseError::BadHeader);
    }
    let mut rows: Vec<&str> = lines.collect();
    if rows.last() == Some(&"") {
        rows.pop();
    }
    let mut accounts: Vec<Account> = Vec::with_capacity(rows.len());
    for (index, row) in rows.into_iter().enumerate() {
        let line = index + 2;
        let account = parse_row(line, row)?;
        if let Some(previous) = accounts.last() {
            if account.number <= previous.number {
                return Err(ChartParseError::NotAscending {
                    line,
                    number: account.number.get(),
                    previous: previous.number.get(),
                });
            }
        }
        accounts.push(account);
    }
    Ok(accounts)
}

fn parse_row(line: usize, row: &str) -> Result<Account, ChartParseError> {
    let fields: Vec<&str> = row.split(';').collect();
    let [number, name, sru] = fields[..] else {
        return Err(ChartParseError::FieldCount {
            line,
            found: fields.len(),
        });
    };
    let number = AccountNumber::from_str(number).map_err(|_| ChartParseError::BadNumber {
        line,
        value: number.to_string(),
    })?;
    if name.is_empty() || name != name.trim() {
        return Err(ChartParseError::BadName { line });
    }
    let sru = match sru {
        "" => None,
        value => Some(
            SruCode::from_str(value).map_err(|_| ChartParseError::BadSru {
                line,
                value: value.to_string(),
            })?,
        ),
    };
    let account = Account::new(number, name).map_err(|_| ChartParseError::BadName { line })?;
    Ok(account.with_sru_code(sru))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "number;name;sru\n";

    fn csv(rows: &str) -> String {
        format!("{HEAD}{rows}")
    }

    #[test]
    fn test_parse_chart_csv_reads_rows_and_empty_sru() {
        let accounts = parse_chart_csv(&csv(
            "1930;Företagskonto;7281\n1940;Bank;\n1950;Annat;7282\n",
        ))
        .unwrap();
        assert_eq!(accounts.len(), 3);
        assert_eq!(accounts[0].sru_code.map(|s| s.get()), Some(7281));
        assert_eq!(accounts[1].sru_code, None);
        assert_eq!(accounts[1].name, "Bank");
    }

    #[test]
    fn test_parse_chart_csv_rejects_bad_header() {
        assert_eq!(
            parse_chart_csv("nr;namn;sru\n1930;A;\n"),
            Err(ChartParseError::BadHeader)
        );
    }

    #[test]
    fn test_parse_chart_csv_rejects_wrong_field_count_with_line() {
        assert_eq!(
            parse_chart_csv(&csv("1930;A;\n1940;A;B;7281\n")),
            Err(ChartParseError::FieldCount { line: 3, found: 4 })
        );
    }

    #[test]
    fn test_parse_chart_csv_rejects_bad_number() {
        for bad in ["999;X;\n", "19x0;X;\n"] {
            assert!(matches!(
                parse_chart_csv(&csv(bad)),
                Err(ChartParseError::BadNumber { line: 2, .. })
            ));
        }
    }

    #[test]
    fn test_parse_chart_csv_rejects_untrimmed_name() {
        assert_eq!(
            parse_chart_csv(&csv("1930; Företagskonto;\n")),
            Err(ChartParseError::BadName { line: 2 })
        );
    }

    #[test]
    fn test_parse_chart_csv_rejects_bad_sru() {
        assert!(matches!(
            parse_chart_csv(&csv("1930;X;72\n")),
            Err(ChartParseError::BadSru { line: 2, .. })
        ));
    }

    #[test]
    fn test_parse_chart_csv_rejects_duplicate_and_descending() {
        for rows in ["1930;A;\n1930;B;\n", "1940;A;\n1930;B;\n"] {
            assert!(matches!(
                parse_chart_csv(&csv(rows)),
                Err(ChartParseError::NotAscending { line: 3, .. })
            ));
        }
    }

    #[test]
    fn test_parse_chart_csv_allows_single_trailing_newline_only() {
        assert!(parse_chart_csv(&csv("1930;A;\n")).is_ok());
        assert!(parse_chart_csv(&csv("1930;A;")).is_ok());
        assert_eq!(
            parse_chart_csv(&csv("1930;A;\n\n")),
            Err(ChartParseError::FieldCount { line: 3, found: 1 })
        );
    }

    #[test]
    fn test_chart_parse_error_maps_to_invalid_input() {
        let e: AccountingError = ChartParseError::BadHeader.into();
        assert!(matches!(e, AccountingError::InvalidInput { .. }));
    }
}
