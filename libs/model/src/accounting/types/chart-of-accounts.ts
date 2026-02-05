/**
 * Chart of Accounts Types
 * Re-exports from @accounting/types for backwards compatibility
 */

// Re-export everything from @accounting/types accounting module
export {
  AccountType,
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
} from '@accounting/types';
