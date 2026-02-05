/**
 * VAT Rates Constants
 * Re-exports from @accounting/types for backwards compatibility
 */

import type { VatRule } from '../types/jurisdiction.js';

// Re-export VAT rules and rates from @accounting/types
export { VAT_RULES, EU_DIGITAL_VAT_RATES } from '@accounting/types';

// Legacy export type for VatRule
export type { VatRule };
