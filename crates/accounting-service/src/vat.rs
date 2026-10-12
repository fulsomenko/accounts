use accounting_core::{AccountingResult, Decimal};
use accounting_domain::VatPeriodReport;
use accounting_persistence::StorageProvider;
use chrono::{NaiveDate, Utc};

pub struct VatReportingService<'a, S: StorageProvider> {
    storage: &'a S,
}

impl<'a, S: StorageProvider> VatReportingService<'a, S> {
    pub fn new(storage: &'a S) -> Self {
        Self { storage }
    }

    /// Build a VAT period report from ledger transactions.
    /// The report summarises output VAT by rate and input VAT for a period.
    pub async fn generate_period_report(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<VatPeriodReport> {
        // Swedish VAT account numbers
        const OUTPUT_VAT_25: u32 = 2610;
        const OUTPUT_VAT_12: u32 = 2620;
        const OUTPUT_VAT_6: u32 = 2630;
        const INPUT_VAT: u32 = 2640;
        const EU_SALES_BASE: u32 = 3002;
        const EXPORT_SALES_BASE: u32 = 3003;

        let txs_25 = self
            .storage
            .ledger()
            .find_by_account(OUTPUT_VAT_25, Some(start), Some(end))
            .await?;
        let txs_12 = self
            .storage
            .ledger()
            .find_by_account(OUTPUT_VAT_12, Some(start), Some(end))
            .await?;
        let txs_6 = self
            .storage
            .ledger()
            .find_by_account(OUTPUT_VAT_6, Some(start), Some(end))
            .await?;
        let txs_in = self
            .storage
            .ledger()
            .find_by_account(INPUT_VAT, Some(start), Some(end))
            .await?;
        let txs_eu = self
            .storage
            .ledger()
            .find_by_account(EU_SALES_BASE, Some(start), Some(end))
            .await?;
        let txs_export = self
            .storage
            .ledger()
            .find_by_account(EXPORT_SALES_BASE, Some(start), Some(end))
            .await?;

        let sum_credits = |txs: &[_]| -> Decimal {
            txs.iter()
                .map(|t: &accounting_domain::LedgerTransaction| t.credit_amount)
                .sum()
        };
        let sum_net = |txs: &[_]| -> Decimal {
            txs.iter()
                .map(|t: &accounting_domain::LedgerTransaction| t.debit_amount - t.credit_amount)
                .sum()
        };

        let output_vat_25 = sum_credits(&txs_25);
        let output_vat_12 = sum_credits(&txs_12);
        let output_vat_6 = sum_credits(&txs_6);
        let input_vat = sum_credits(&txs_in);
        let eu_sales = sum_net(&txs_eu).abs();
        let export_sales = sum_net(&txs_export).abs();

        let net_vat_payable = output_vat_25 + output_vat_12 + output_vat_6 - input_vat;

        Ok(VatPeriodReport {
            period_start: start,
            period_end: end,
            output_vat_25,
            output_vat_12,
            output_vat_6,
            input_vat,
            net_vat_payable,
            eu_sales,
            export_sales,
            generated_at: Utc::now(),
        })
    }
}
