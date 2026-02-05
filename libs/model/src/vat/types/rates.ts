/**
 * VAT Rate Types
 * Re-exports from @accounting/types for backwards compatibility
 */

import { VatStatus as VatStatusEnum } from '@accounting/types';

// For backwards compatibility, export as type definitions matching original
export type VatRate = 0 | 6 | 12 | 25;
export type VatStatus = 'standard' | 'reduced' | 'exempt' | 'reverse_charge';

// Also export the enum for new code
export { VatStatusEnum };
