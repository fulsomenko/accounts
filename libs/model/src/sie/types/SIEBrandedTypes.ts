/**
 * Branded Types for SIE Format
 * Provides compile-time type safety to prevent mixing up different ID types
 */

/**
 * Swedish Organization Number (XXXXXX-XXXX format)
 */
export type OrganizationNumber = string & { readonly __brand: 'OrganizationNumber' };

/**
 * Swedish Account Number (4-digit BAS format)
 */
export type AccountNumber = number & { readonly __brand: 'AccountNumber' };

/**
 * Voucher Number within a series
 */
export type VoucherNumber = number & { readonly __brand: 'VoucherNumber' };

/**
 * SRU Code (Tax reporting code)
 */
export type SRUCode = number & { readonly __brand: 'SRUCode' };

/**
 * Dimension Number (Cost center, project, etc.)
 */
export type DimensionNumber = number & { readonly __brand: 'DimensionNumber' };

/**
 * Object ID within a dimension
 */
export type ObjectId = string & { readonly __brand: 'ObjectId' };

/**
 * Swedish Amount (always in öre precision)
 */
export type SIEAmount = number & { readonly __brand: 'SIEAmount' };

/**
 * Factory functions for creating branded types with validation
 */

/**
 * Create a validated Swedish organization number
 */
export const OrganizationNumber = (value: string): OrganizationNumber => {
  // Remove spaces and dashes for validation
  const cleaned = value.replace(/[\s-]/g, '');
  
  if (!/^\d{10}$/.test(cleaned)) {
    throw new Error(`Invalid organization number format: ${value}. Expected XXXXXX-XXXX`);
  }
  
  // Format with dash
  const formatted = `${cleaned.slice(0, 6)}-${cleaned.slice(6)}`;
  return formatted as OrganizationNumber;
};

/**
 * Create a validated Swedish account number (BAS format)
 */
export const AccountNumber = (value: number): AccountNumber => {
  if (!Number.isInteger(value) || value < 1000 || value > 9999) {
    throw new Error(`Invalid account number: ${value}. Must be 4-digit integer (1000-9999)`);
  }
  return value as AccountNumber;
};

/**
 * Create a validated voucher number
 */
export const VoucherNumber = (value: number): VoucherNumber => {
  if (!Number.isInteger(value) || value < 1) {
    throw new Error(`Invalid voucher number: ${value}. Must be positive integer`);
  }
  return value as VoucherNumber;
};

/**
 * Create a validated SRU code
 */
export const SRUCode = (value: number): SRUCode => {
  if (!Number.isInteger(value) || value < 1000 || value > 9999) {
    throw new Error(`Invalid SRU code: ${value}. Must be 4-digit integer`);
  }
  return value as SRUCode;
};

/**
 * Create a validated dimension number
 */
export const DimensionNumber = (value: number): DimensionNumber => {
  if (!Number.isInteger(value) || value < 1 || value > 99) {
    throw new Error(`Invalid dimension number: ${value}. Must be 1-99`);
  }
  return value as DimensionNumber;
};

/**
 * Create a validated object ID
 */
export const ObjectId = (value: string): ObjectId => {
  if (!value || value.length === 0 || value.length > 30) {
    throw new Error(`Invalid object ID: ${value}. Must be 1-30 characters`);
  }
  return value as ObjectId;
};

/**
 * Create a validated SIE amount (ensures proper precision)
 */
export const SIEAmount = (value: number): SIEAmount => {
  if (!Number.isFinite(value)) {
    throw new Error(`Invalid amount: ${value}. Must be finite number`);
  }
  
  // Round to 2 decimal places (öre precision)
  const rounded = Math.round(value * 100) / 100;
  return rounded as SIEAmount;
};

/**
 * Type guards for branded types
 */
export const isOrganizationNumber = (value: any): value is OrganizationNumber => {
  return typeof value === 'string' && /^\d{6}-\d{4}$/.test(value);
};

export const isAccountNumber = (value: any): value is AccountNumber => {
  return typeof value === 'number' && Number.isInteger(value) && value >= 1000 && value <= 9999;
};

export const isVoucherNumber = (value: any): value is VoucherNumber => {
  return typeof value === 'number' && Number.isInteger(value) && value > 0;
};

export const isSRUCode = (value: any): value is SRUCode => {
  return typeof value === 'number' && Number.isInteger(value) && value >= 1000 && value <= 9999;
};

export const isDimensionNumber = (value: any): value is DimensionNumber => {
  return typeof value === 'number' && Number.isInteger(value) && value >= 1 && value <= 99;
};

export const isObjectId = (value: any): value is ObjectId => {
  return typeof value === 'string' && value.length > 0 && value.length <= 30;
};

export const isSIEAmount = (value: any): value is SIEAmount => {
  return typeof value === 'number' && Number.isFinite(value);
};