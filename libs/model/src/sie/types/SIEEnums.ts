/**
 * SIE Format Enums and Constants
 * Re-exports from @accounting/types for backwards compatibility
 */

// Re-export all SIE types from @accounting/types
export {
  SIEVersion,
  SIEEncoding,
  SIEAccountType,
  SIEFlag,
  ChartType,
  VOUCHER_SERIES,
} from '@accounting/types';

export type { VoucherSeries } from '@accounting/types';

// Legacy alias: AccountType -> SIEAccountType
// This maintains backwards compatibility for existing code that imports AccountType from this file
// New code should use SIEAccountType to avoid confusion with AccountType in accounting/enums.ts
export { SIEAccountType as AccountType } from '@accounting/types';

// SIECurrency is now part of Currency enum in @accounting/types
// Re-export Currency as SIECurrency for backwards compatibility
export { Currency as SIECurrency } from '@accounting/types';
