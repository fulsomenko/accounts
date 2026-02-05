/**
 * Payment Processor Types
 * Re-exports from @accounting/types for backwards compatibility
 */

import { PaymentProcessor as PaymentProcessorEnum } from '@accounting/types';

// For backwards compatibility, export as a type union matching original definition
export type PaymentProcessor = 'stripe' | 'paypal' | 'swish' | 'bank_transfer';

// Also export the enum for new code
export { PaymentProcessorEnum };
