import type { PaymentProcessor } from './processor.js';
import type { Currency } from './currency.js';

export interface PaymentProcessorFee {
  processor: PaymentProcessor;
  percentage: number; // e.g., 2.9 for 2.9%
  fixed_fee?: number; // Fixed fee in currency units
  currency: Currency;
}