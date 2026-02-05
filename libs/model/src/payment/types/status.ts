/**
 * Payment Status Types
 * Re-exports from @accounting/types for backwards compatibility
 */

import { PaymentStatus as PaymentStatusEnum } from '@accounting/types';

// For backwards compatibility, export as a type union matching original definition
export type PaymentStatus = 'pending' | 'completed' | 'failed' | 'refunded' | 'disputed';

// Also export the enum for new code
export { PaymentStatusEnum };
