import type { PaymentProcessor } from './processor.js';
import type { PaymentStatus } from './status.js';
import type { Currency } from './currency.js';

export interface PaymentTransaction {
  payment_id: string;
  processor: PaymentProcessor;
  processor_transaction_id: string;
  gross_amount: number;
  net_amount: number; // After processor fees
  fee_amount: number;
  currency: Currency;
  exchange_rate?: number; // For non-SEK transactions
  sek_amount: number; // Converted to SEK
  customer_country: string;
  vat_applicable: boolean;
  vat_rate?: number;
  vat_amount?: number;
  status: PaymentStatus;
  transaction_date: Date;
  settlement_date?: Date;
  description: string;
  customer_email?: string;
  refund_reason?: string;
  metadata?: Record<string, string>;
}