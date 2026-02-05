/**
 * SIE Branded Types
 * Type-safe wrappers for SIE-specific identifiers
 */

/**
 * Swedish organization number (Organisationsnummer)
 * Format: XXXXXX-XXXX
 */
export type OrganizationNumber = string & { readonly __brand: 'OrganizationNumber' };

/**
 * BAS account number
 * Range: 1000-9999
 */
export type AccountNumber = number & { readonly __brand: 'AccountNumber' };

/**
 * Voucher series identifier
 */
export type VoucherSeriesId = string & { readonly __brand: 'VoucherSeriesId' };

/**
 * Fiscal year identifier
 * Format: 0 for current, -1 for previous, etc.
 */
export type FiscalYearId = number & { readonly __brand: 'FiscalYearId' };

/**
 * Validate and create an OrganizationNumber
 */
export function createOrganizationNumber(value: string): OrganizationNumber | null {
  const pattern = /^\d{6}-\d{4}$/;
  if (pattern.test(value)) {
    return value as OrganizationNumber;
  }
  return null;
}

/**
 * Validate and create an AccountNumber
 */
export function createAccountNumber(value: number): AccountNumber | null {
  if (value >= 1000 && value <= 9999 && Number.isInteger(value)) {
    return value as AccountNumber;
  }
  return null;
}
