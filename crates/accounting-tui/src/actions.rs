use crate::journal_form::JournalCreateForm;
use crate::journal_view::Side;
use accounting_domain::{
    Account, CreateJournalEntryInput, CreateJournalEntryLineInput, JournalEntry,
};
use accounting_service::AccountingService;

pub(crate) async fn save_journal_entry<S: accounting_persistence::StorageProvider>(
    svc: &AccountingService<S>,
    form: &JournalCreateForm,
    accounts: &[Account],
) -> Result<Vec<JournalEntry>, String> {
    let entry_date = chrono::NaiveDate::parse_from_str(&form.date, "%Y-%m-%d")
        .map_err(|_| format!("Invalid date: {}", form.date))?;

    if form.description.trim().is_empty() {
        return Err("Description is required".into());
    }
    if form.created_by.trim().is_empty() {
        return Err("Created by is required".into());
    }
    if !form.is_balanced() {
        return Err(format!(
            "Entry is not balanced (debits {:.2} ≠ credits {:.2})",
            form.debit_total(),
            form.credit_total()
        ));
    }

    let mut lines = Vec::new();
    for (i, l) in form.lines.iter().enumerate() {
        let account_number: u32 = l
            .account
            .parse()
            .map_err(|_| format!("Line {}: invalid account number", i + 1))?;
        let amount: accounting_core::Decimal = l
            .amount
            .parse()
            .map_err(|_| format!("Line {}: invalid amount", i + 1))?;
        let account_name = accounts
            .iter()
            .find(|a| a.account_number == account_number)
            .map(|a| a.account_name.clone())
            .unwrap_or_else(|| format!("Account {}", account_number));
        let (debit, credit) = match l.side {
            Side::Debit => (Some(amount), None),
            Side::Credit => (None, Some(amount)),
        };
        lines.push(CreateJournalEntryLineInput {
            account_number,
            account_name,
            debit_amount: debit,
            credit_amount: credit,
            description: form.description.clone(),
            cost_center: None,
            project_code: None,
            vat_code: None,
            vat_amount: None,
            currency: Some("SEK".into()),
            exchange_rate: None,
        });
    }

    let input = CreateJournalEntryInput {
        entry_date,
        description: form.description.clone(),
        reference: None,
        created_by: form.created_by.clone(),
        lines,
    };
    let entry = svc
        .create_journal_entry(input)
        .await
        .map_err(|e| e.to_string())?;
    svc.post_journal_entry(entry.journal_id, &form.created_by)
        .await
        .map_err(|e| e.to_string())?;
    svc.list_journal_entries().await.map_err(|e| e.to_string())
}
