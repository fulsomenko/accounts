/**
 * Deduction Types
 * Re-exports from @accounting/types for backwards compatibility
 */

import { DeductibilityLevel as DeductibilityLevelEnum } from '@accounting/types';

// For backwards compatibility, export as a type union matching original definition
export type DeductibilityLevel = 'fully_deductible' | 'partially_deductible' | 'non_deductible';

// Also export the enum for new code
export { DeductibilityLevelEnum };

/**
 * Tax Deduction interface
 */
export interface TaxDeduction {
  category: string;
  deductible_percentage: number;
  level: DeductibilityLevel;
  max_annual_amount?: number;
  notes?: string;
}
