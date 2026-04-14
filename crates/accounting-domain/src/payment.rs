use accounting_core::Decimal;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Supported currencies
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Currency {
    SEK,
    USD,
    EUR,
    GBP,
    NOK,
    DKK,
}

impl Currency {
    pub fn code(&self) -> &'static str {
        match self {
            Currency::SEK => "SEK",
            Currency::USD => "USD",
            Currency::EUR => "EUR",
            Currency::GBP => "GBP",
            Currency::NOK => "NOK",
            Currency::DKK => "DKK",
        }
    }
}

impl std::fmt::Display for Currency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code())
    }
}

/// Payment lifecycle status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Pending,
    Completed,
    Failed,
    Refunded,
    Disputed,
}

/// Supported payment processors
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentProcessor {
    Stripe,
    Paypal,
    Swish,
    BankTransfer,
}

impl PaymentProcessor {
    pub fn label(&self) -> &'static str {
        match self {
            PaymentProcessor::Stripe => "Stripe",
            PaymentProcessor::Paypal => "PayPal",
            PaymentProcessor::Swish => "Swish",
            PaymentProcessor::BankTransfer => "Bank Transfer",
        }
    }

    /// Typical fee percentage for this processor
    pub fn fee_rate(&self) -> Decimal {
        match self {
            PaymentProcessor::Stripe => Decimal::new(14, 3),      // 1.4%
            PaymentProcessor::Paypal => Decimal::new(34, 3),      // 3.4%
            PaymentProcessor::Swish => Decimal::new(2, 3),        // 0.2%
            PaymentProcessor::BankTransfer => Decimal::ZERO,
        }
    }
}

/// A payment transaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentTransaction {
    pub transaction_id: Uuid,
    pub processor: PaymentProcessor,
    pub amount: Decimal,
    pub currency: Currency,
    pub fee_amount: Decimal,
    pub net_amount: Decimal,
    pub status: PaymentStatus,
    pub reference: Option<String>,
    pub description: String,
    pub transaction_date: NaiveDate,
    pub settled_at: Option<DateTime<Utc>>,
    pub journal_entry_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

impl PaymentTransaction {
    pub fn calculate_fee(amount: Decimal, processor: PaymentProcessor) -> Decimal {
        amount * processor.fee_rate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_currency_code_returns_iso_string() {
        assert_eq!(Currency::SEK.code(), "SEK");
        assert_eq!(Currency::EUR.code(), "EUR");
        assert_eq!(Currency::USD.code(), "USD");
    }

    #[test]
    fn test_payment_processor_fee_rate_stripe_is_1_4_percent() {
        let rate = PaymentProcessor::Stripe.fee_rate();
        assert_eq!(rate, Decimal::new(14, 3)); // 0.014 = 1.4%
    }

    #[test]
    fn test_payment_transaction_calculate_fee_stripe() {
        let amount = Decimal::new(1000, 0);
        let fee = PaymentTransaction::calculate_fee(amount, PaymentProcessor::Stripe);
        // 1000 * 0.014 = 14
        assert_eq!(fee, Decimal::new(14, 0));
    }
}

/// Fee breakdown for a payment processor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessorFee {
    pub processor: PaymentProcessor,
    pub gross_amount: Decimal,
    pub fee_amount: Decimal,
    pub net_amount: Decimal,
    pub fee_rate: Decimal,
}
