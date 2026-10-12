use accounting_core::AccountingResult;
use chrono::{NaiveDate, Utc};

use crate::account::{Account, AccountBalance, AccountType};
use crate::journal_entry::JournalEntry;
use crate::sie::{
    ChartType, SieAccount, SieAccountType, SieBalance, SieDocument, SieEncoding,
    SieTransactionLine, SieVersion, SieVoucher,
};

/// Pure service for generating SIE export documents
pub struct SieExportService;

impl SieExportService {
    /// Generate a SIE Type 4 export document
    #[allow(clippy::too_many_arguments)]
    pub fn generate_sie4(
        company_name: impl Into<String>,
        organization_number: Option<String>,
        fiscal_year_start: NaiveDate,
        fiscal_year_end: NaiveDate,
        accounts: &[Account],
        balances: &[AccountBalance],
        journal_entries: &[JournalEntry],
        program_version: impl Into<String>,
    ) -> AccountingResult<SieDocument> {
        let sie_accounts: Vec<SieAccount> = accounts
            .iter()
            .map(|a| SieAccount {
                account_number: a.account_number,
                account_name: a.account_name.clone(),
                account_type: Some(account_type_to_sie(a.account_type)),
                sru_code: None,
            })
            .collect();

        let opening_balances: Vec<SieBalance> = balances
            .iter()
            .map(|b| SieBalance {
                year_index: 0,
                account_number: b.account_number,
                amount: b.opening_balance,
                quantity: None,
            })
            .collect();

        let closing_balances: Vec<SieBalance> = balances
            .iter()
            .map(|b| SieBalance {
                year_index: 0,
                account_number: b.account_number,
                amount: b.current_balance,
                quantity: None,
            })
            .collect();

        let vouchers: Vec<SieVoucher> = journal_entries
            .iter()
            .map(|je| SieVoucher {
                series: "A".into(),
                voucher_number: None,
                entry_date: je.entry_date,
                description: je.description.clone(),
                registration_date: None,
                created_by: Some(je.created_by.clone()),
                transactions: je
                    .lines
                    .iter()
                    .map(|l| SieTransactionLine {
                        account_number: l.account_number,
                        dimensions: Vec::new(),
                        amount: l.debit_amount - l.credit_amount,
                        transaction_date: Some(je.entry_date),
                        description: Some(l.description.clone()),
                        quantity: None,
                        sign: None,
                    })
                    .collect(),
            })
            .collect();

        Ok(SieDocument {
            version: SieVersion::Type4,
            encoding: SieEncoding::Utf8,
            program_name: "accounting".into(),
            program_version: program_version.into(),
            generated_date: Utc::now().date_naive(),
            company_name: company_name.into(),
            organization_number,
            fiscal_year_start,
            fiscal_year_end,
            chart_type: Some(ChartType::Bas2007),
            accounts: sie_accounts,
            opening_balances,
            closing_balances,
            vouchers,
        })
    }

    /// Serialize a SIE document to the SIE4 text format
    pub fn serialize_sie4(doc: &SieDocument) -> String {
        let mut lines = Vec::new();

        lines.push("#FLAGGA 0".to_string());
        lines.push(format!(
            "#PROGRAM \"{}\" \"{}\"",
            doc.program_name, doc.program_version
        ));
        lines.push("#FORMAT PC8".to_string());
        lines.push(format!("#GEN {}", doc.generated_date.format("%Y%m%d")));
        lines.push("#SIETYP 4".to_string());
        lines.push(format!("#FNAMN \"{}\"", doc.company_name));
        if let Some(ref org_num) = doc.organization_number {
            lines.push(format!("#ORGNR {}", org_num));
        }
        lines.push(format!(
            "#RAR 0 {} {}",
            doc.fiscal_year_start.format("%Y%m%d"),
            doc.fiscal_year_end.format("%Y%m%d")
        ));
        lines.push(String::new());

        for account in &doc.accounts {
            lines.push(format!(
                "#KONTO {} \"{}\"",
                account.account_number, account.account_name
            ));
            if let Some(ref at) = account.account_type {
                lines.push(format!("#KTYP {} {}", account.account_number, at.code()));
            }
        }
        lines.push(String::new());

        for ib in &doc.opening_balances {
            lines.push(format!(
                "#IB {} {} {}",
                ib.year_index, ib.account_number, ib.amount
            ));
        }
        for ub in &doc.closing_balances {
            lines.push(format!(
                "#UB {} {} {}",
                ub.year_index, ub.account_number, ub.amount
            ));
        }
        lines.push(String::new());

        for voucher in &doc.vouchers {
            lines.push(format!(
                "#VER \"{}\" {} {} \"{}\"",
                voucher.series,
                voucher
                    .voucher_number
                    .map_or(String::new(), |n| n.to_string()),
                voucher.entry_date.format("%Y%m%d"),
                voucher.description
            ));
            lines.push("{".into());
            for tx in &voucher.transactions {
                let desc = tx.description.as_deref().unwrap_or(&voucher.description);
                lines.push(format!(
                    "\t#TRANS {} {{}} {} {} \"{}\"",
                    tx.account_number,
                    tx.amount,
                    tx.transaction_date
                        .map_or(voucher.entry_date, |d| d)
                        .format("%Y%m%d"),
                    desc
                ));
            }
            lines.push("}".into());
        }

        lines.join("\n")
    }
}

fn account_type_to_sie(at: crate::account::AccountType) -> SieAccountType {
    match at {
        AccountType::Assets => SieAccountType::Asset,
        AccountType::Liabilities => SieAccountType::Liability,
        AccountType::Equity => SieAccountType::Equity,
        AccountType::Revenue => SieAccountType::Revenue,
        AccountType::Expenses => SieAccountType::Expense,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account::{Account, AccountBalance, AccountType};
    use accounting_core::Decimal;
    use chrono::NaiveDate;

    fn make_assets_account() -> Account {
        Account::new(1930, "Bankkonto", AccountType::Assets)
    }

    fn make_balance(account_number: u32) -> AccountBalance {
        AccountBalance::new(account_number, Decimal::ZERO)
    }

    #[test]
    fn test_generate_sie4_produces_document_with_accounts() {
        let accounts = vec![make_assets_account()];
        let balances = vec![make_balance(1930)];
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();

        let doc = SieExportService::generate_sie4(
            "Test AB",
            None,
            start,
            end,
            &accounts,
            &balances,
            &[],
            "1.0.0",
        )
        .unwrap();

        assert_eq!(doc.accounts.len(), 1);
        assert_eq!(doc.accounts[0].account_number, 1930);
    }

    #[test]
    fn test_serialize_sie4_contains_flagga_line() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
        let doc =
            SieExportService::generate_sie4("Test AB", None, start, end, &[], &[], &[], "1.0")
                .unwrap();
        let output = SieExportService::serialize_sie4(&doc);
        assert!(output.contains("#FLAGGA"), "output should contain #FLAGGA");
    }

    #[test]
    fn test_serialize_sie4_contains_company_name() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
        let doc =
            SieExportService::generate_sie4("Acme AB", None, start, end, &[], &[], &[], "1.0")
                .unwrap();
        let output = SieExportService::serialize_sie4(&doc);
        assert!(
            output.contains("Acme AB"),
            "output should contain company name"
        );
    }

    #[test]
    fn test_serialize_sie4_contains_konto_entries() {
        let accounts = vec![make_assets_account()];
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
        let doc = SieExportService::generate_sie4(
            "Test AB",
            None,
            start,
            end,
            &accounts,
            &[],
            &[],
            "1.0",
        )
        .unwrap();
        let output = SieExportService::serialize_sie4(&doc);
        assert!(
            output.contains("#KONTO"),
            "output should contain #KONTO entries"
        );
        assert!(
            output.contains("1930"),
            "output should contain account number"
        );
    }
}
