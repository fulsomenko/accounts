/**
 * @accounting/types
 * Shared type definitions for the accounting system
 *
 * This package provides a single source of truth for:
 * - Accounting enums (AccountType, JournalEntryStatus)
 * - Chart of accounts types and constants
 * - Payment enums (Currency, PaymentStatus, PaymentProcessor)
 * - Expense enums (ExpenseCategory, DeductibilityLevel)
 * - Income enums (IncomeCategory)
 * - VAT types and constants
 * - SIE format types (Swedish Standard Import Export)
 */

// Accounting
export {
  AccountType,
  JournalEntryStatus,
  ChartOfAccount,
  CHART_OF_ACCOUNTS,
  getAccountByNumber,
  getAccountsByType,
  getAssetAccounts,
  getLiabilityAccounts,
  getEquityAccounts,
  getRevenueAccounts,
  getExpenseAccounts,
  getBankAccount,
  getCashAccount,
  getVATReceivableAccount,
  getVATPayableAccount,
  getAccountsPayableAccount,
  getAccountsReceivableAccount,
} from './accounting/index.js';

// Payment
export { Currency, PaymentStatus, PaymentProcessor } from './payment/index.js';

// Expense
export { ExpenseCategory, DeductibilityLevel } from './expense/index.js';

// Income
export { IncomeCategory, INCOME_CATEGORY_LABELS } from './income/index.js';

// VAT
export {
  VatStatus,
  VatJurisdiction,
  SwedishVatCode,
  VAT_RULES,
  EU_DIGITAL_VAT_RATES,
  SWEDISH_VAT_THRESHOLDS,
  EU_COUNTRY_CODES,
} from './vat/index.js';

export type { VatRate, VatProductType, VatRule, EUCountryCode } from './vat/index.js';

// SIE
export {
  SIEVersion,
  SIEEncoding,
  SIEAccountType,
  SIEFlag,
  ChartType,
  VOUCHER_SERIES,
  SIE_FIELDS,
  SIE_DEFAULT_CURRENCY,
  createOrganizationNumber,
  createAccountNumber,
} from './sie/index.js';

export type {
  VoucherSeries,
  OrganizationNumber,
  AccountNumber,
  VoucherSeriesId,
  FiscalYearId,
} from './sie/index.js';
