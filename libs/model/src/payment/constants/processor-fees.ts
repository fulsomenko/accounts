import type { PaymentProcessorFee } from '../types/fee.js';
import { Currency } from '../types/currency.js';

// Standard processor fees for Swedish indie game developers
export const PROCESSOR_FEES: PaymentProcessorFee[] = [
  { processor: 'stripe', percentage: 2.9, fixed_fee: 1.80, currency: Currency.SEK },
  { processor: 'paypal', percentage: 3.49, fixed_fee: 2.60, currency: Currency.SEK },
  { processor: 'swish', percentage: 1.0, currency: Currency.SEK }, // Swish for consumers
  { processor: 'bank_transfer', percentage: 0, currency: Currency.SEK }
];