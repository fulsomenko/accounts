use accounting_core::{AccountingError, AccountingResult, Decimal};
use accounting_domain::{BusinessExpense, DeductibilityLevel, ExpenseCategory, VatStatus};
use accounting_persistence::StorageProvider;
use chrono::{NaiveDate, Utc};
use uuid::Uuid;

pub struct ExpenseService<'a, S: StorageProvider> {
    _storage: &'a S,
}

impl<'a, S: StorageProvider> ExpenseService<'a, S> {
    pub fn new(storage: &'a S) -> Self {
        Self { _storage: storage }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_expense(
        &self,
        description: impl Into<String>,
        category: ExpenseCategory,
        gross_amount: Decimal,
        vat_rate_percent: Decimal,
        expense_date: NaiveDate,
        supplier: Option<String>,
        receipt_reference: Option<String>,
    ) -> AccountingResult<BusinessExpense> {
        if gross_amount <= Decimal::ZERO {
            return Err(AccountingError::InvalidAmount {
                amount: gross_amount.to_string(),
            });
        }

        let vat_rate = vat_rate_percent / Decimal::ONE_HUNDRED;
        let vat_amount = gross_amount * vat_rate / (Decimal::ONE + vat_rate);
        let net_amount = gross_amount - vat_amount;
        let vat_status = if vat_rate_percent == Decimal::ZERO {
            VatStatus::Exempt
        } else {
            VatStatus::Standard
        };

        let deductibility = deductibility_for_category(category);

        Ok(BusinessExpense {
            expense_id: Uuid::new_v4(),
            description: description.into(),
            category,
            amount: gross_amount,
            vat_amount,
            vat_rate: vat_rate_percent,
            vat_status,
            net_amount,
            business_percentage: Decimal::ONE_HUNDRED,
            deductibility,
            supplier,
            receipt_reference,
            expense_date,
            journal_entry_id: None,
            is_archived: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })
    }
}

fn deductibility_for_category(category: ExpenseCategory) -> DeductibilityLevel {
    match category {
        ExpenseCategory::Meals => DeductibilityLevel::PartiallyDeductible,
        ExpenseCategory::Travel => DeductibilityLevel::FullyDeductible,
        ExpenseCategory::OfficeSupplies
        | ExpenseCategory::Software
        | ExpenseCategory::Equipment
        | ExpenseCategory::Rent
        | ExpenseCategory::Utilities
        | ExpenseCategory::Phone
        | ExpenseCategory::Internet
        | ExpenseCategory::Marketing
        | ExpenseCategory::Consulting
        | ExpenseCategory::Legal
        | ExpenseCategory::Accounting
        | ExpenseCategory::BankFees
        | ExpenseCategory::Insurance
        | ExpenseCategory::Other => DeductibilityLevel::FullyDeductible,
    }
}
