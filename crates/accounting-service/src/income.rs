use accounting_core::{AccountingError, AccountingResult, Decimal};
use accounting_domain::{IncomeCategory, IncomeEntry, VatStatus};
use accounting_persistence::StorageProvider;
use chrono::{NaiveDate, Utc};
use uuid::Uuid;

pub struct IncomeService<'a, S: StorageProvider> {
    _storage: &'a S,
}

impl<'a, S: StorageProvider> IncomeService<'a, S> {
    pub fn new(storage: &'a S) -> Self {
        Self { _storage: storage }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_income_entry(
        &self,
        description: impl Into<String>,
        category: IncomeCategory,
        gross_amount: Decimal,
        vat_rate_percent: Decimal,
        income_date: NaiveDate,
        customer: Option<String>,
        invoice_reference: Option<String>,
    ) -> AccountingResult<IncomeEntry> {
        if gross_amount <= Decimal::ZERO {
            return Err(AccountingError::InvalidAmount {
                amount: gross_amount.to_string(),
            });
        }

        let vat_rate = vat_rate_percent / Decimal::ONE_HUNDRED;
        let vat_amount = gross_amount * vat_rate / (Decimal::ONE + vat_rate);
        let net_amount = gross_amount - vat_amount;

        let vat_status = match (vat_rate_percent == Decimal::ZERO, category) {
            (true, _) => VatStatus::Exempt,
            (_, IncomeCategory::GoodsEu | IncomeCategory::ServicesEu) => VatStatus::Exempt,
            (_, IncomeCategory::GoodsExport | IncomeCategory::ServicesExport) => VatStatus::Exempt,
            _ => VatStatus::Standard,
        };

        Ok(IncomeEntry {
            income_id: Uuid::new_v4(),
            description: description.into(),
            category,
            amount: gross_amount,
            vat_amount,
            vat_rate: vat_rate_percent,
            vat_status,
            net_amount,
            customer,
            invoice_reference,
            income_date,
            payment_date: None,
            journal_entry_id: None,
            is_archived: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })
    }
}
