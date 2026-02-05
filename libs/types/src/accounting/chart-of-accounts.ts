/**
 * Chart of Accounts Types and Constants
 * Swedish BAS (Business Accounting Standard)
 */

import { AccountType } from './enums.js';

/**
 * Chart of Account Entry
 * Represents a single account in the chart of accounts
 */
export interface ChartOfAccount {
  account_number: number;
  account_name: string;
  account_type: AccountType;
  parent_account?: number;
  description: string;
  is_active: boolean;
  vat_code?: string;
}

/**
 * Swedish BAS Chart of Accounts
 * Standard accounts for Swedish limited companies (Aktiebolag)
 */
export const CHART_OF_ACCOUNTS: ChartOfAccount[] = [
  // ASSETS (1000-1999)
  {
    account_number: 1010,
    account_name: 'Development Costs',
    account_type: AccountType.ASSETS,
    description: 'Development costs',
    is_active: true,
  },
  {
    account_number: 1020,
    account_name: 'Patents and Licenses',
    account_type: AccountType.ASSETS,
    description: 'Patents, licenses, trademarks',
    is_active: true,
  },
  {
    account_number: 1030,
    account_name: 'Leasehold Rights',
    account_type: AccountType.ASSETS,
    description: 'Leasehold rights',
    is_active: true,
  },
  {
    account_number: 1040,
    account_name: 'Trademarks',
    account_type: AccountType.ASSETS,
    description: 'Trademarks',
    is_active: true,
  },
  {
    account_number: 1050,
    account_name: 'Goodwill',
    account_type: AccountType.ASSETS,
    description: 'Goodwill',
    is_active: true,
  },
  {
    account_number: 1220,
    account_name: 'Equipment and Tools',
    account_type: AccountType.ASSETS,
    description: 'Equipment, tools and installations',
    is_active: true,
  },
  {
    account_number: 1510,
    account_name: 'Accounts Receivable',
    account_type: AccountType.ASSETS,
    description: 'Accounts receivable',
    is_active: true,
  },
  {
    account_number: 1630,
    account_name: 'Tax Account',
    account_type: AccountType.ASSETS,
    description: 'Tax account',
    is_active: true,
  },
  {
    account_number: 1650,
    account_name: 'VAT Receivable',
    account_type: AccountType.ASSETS,
    description: 'VAT receivable',
    is_active: true,
    vat_code: 'INPUT_VAT',
  },
  {
    account_number: 1910,
    account_name: 'Cash',
    account_type: AccountType.ASSETS,
    description: 'Cash',
    is_active: true,
  },
  {
    account_number: 1930,
    account_name: 'Bank Account',
    account_type: AccountType.ASSETS,
    description: 'Bank account',
    is_active: true,
  },

  // EQUITY (2000-2099)
  {
    account_number: 2010,
    account_name: 'Share Capital',
    account_type: AccountType.EQUITY,
    description: 'Share capital',
    is_active: true,
  },
  {
    account_number: 2018,
    account_name: 'Reserve Fund',
    account_type: AccountType.EQUITY,
    description: 'Reserve fund',
    is_active: true,
  },
  {
    account_number: 2091,
    account_name: 'Retained Earnings',
    account_type: AccountType.EQUITY,
    description: 'Retained earnings',
    is_active: true,
  },
  {
    account_number: 2099,
    account_name: 'Current Year Result',
    account_type: AccountType.EQUITY,
    description: 'Current year result',
    is_active: true,
  },

  // LIABILITIES (2100-2999)
  {
    account_number: 2440,
    account_name: 'Accounts Payable',
    account_type: AccountType.LIABILITIES,
    description: 'Accounts payable',
    is_active: true,
  },
  {
    account_number: 2510,
    account_name: 'Short-term Bank Debt',
    account_type: AccountType.LIABILITIES,
    description: 'Short-term bank debt',
    is_active: true,
  },
  {
    account_number: 2610,
    account_name: 'Tax Liabilities',
    account_type: AccountType.LIABILITIES,
    description: 'Tax and fee liabilities',
    is_active: true,
  },
  {
    account_number: 2620,
    account_name: 'Payroll Tax',
    account_type: AccountType.LIABILITIES,
    description: 'Payroll tax',
    is_active: true,
  },
  {
    account_number: 2630,
    account_name: 'VAT Payable',
    account_type: AccountType.LIABILITIES,
    description: 'VAT payable',
    is_active: true,
    vat_code: 'OUTPUT_VAT',
  },

  // REVENUE (3000-3999)
  {
    account_number: 3001,
    account_name: 'Sales of Goods - Sweden',
    account_type: AccountType.REVENUE,
    description: 'Sales of goods, Sweden',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 3002,
    account_name: 'Sales of Goods - EU',
    account_type: AccountType.REVENUE,
    description: 'Sales of goods, EU',
    is_active: true,
    vat_code: 'EU_VARIABLE',
  },
  {
    account_number: 3003,
    account_name: 'Sales of Goods - Export',
    account_type: AccountType.REVENUE,
    description: 'Export sales',
    is_active: true,
    vat_code: 'EXPORT_0',
  },
  {
    account_number: 3051,
    account_name: 'Sales of Services - Sweden',
    account_type: AccountType.REVENUE,
    description: 'Sales of services, Sweden',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 3052,
    account_name: 'Sales of Services - EU',
    account_type: AccountType.REVENUE,
    description: 'Sales of services, EU',
    is_active: true,
    vat_code: 'EU_VARIABLE',
  },

  // EXPENSES (4000-8999)
  {
    account_number: 4000,
    account_name: 'Purchase of Goods',
    account_type: AccountType.EXPENSES,
    description: 'Purchase of goods',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 5410,
    account_name: 'Consumable Supplies',
    account_type: AccountType.EXPENSES,
    description: 'Consumable supplies',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6110,
    account_name: 'Office Supplies',
    account_type: AccountType.EXPENSES,
    description: 'Office supplies',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6212,
    account_name: 'Telephone',
    account_type: AccountType.EXPENSES,
    description: 'Telephone',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6250,
    account_name: 'Travel Expenses',
    account_type: AccountType.EXPENSES,
    description: 'Travel expenses',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6300,
    account_name: 'Equipment Purchases',
    account_type: AccountType.EXPENSES,
    description: 'Equipment purchases',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6330,
    account_name: 'Consulting Services',
    account_type: AccountType.EXPENSES,
    description: 'Consulting services',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6340,
    account_name: 'Legal Services',
    account_type: AccountType.EXPENSES,
    description: 'Legal services',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6350,
    account_name: 'Accounting Services',
    account_type: AccountType.EXPENSES,
    description: 'Accounting services',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6420,
    account_name: 'Business Entertainment',
    account_type: AccountType.EXPENSES,
    description: 'Business entertainment',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6570,
    account_name: 'Bank Charges',
    account_type: AccountType.EXPENSES,
    description: 'Bank charges',
    is_active: true,
  },
  {
    account_number: 6590,
    account_name: 'Other External Costs',
    account_type: AccountType.EXPENSES,
    description: 'Other external costs',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6911,
    account_name: 'Rent',
    account_type: AccountType.EXPENSES,
    description: 'Rent',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 6970,
    account_name: 'Other Facility Costs',
    account_type: AccountType.EXPENSES,
    description: 'Other facility costs',
    is_active: true,
    vat_code: 'SE_25',
  },
  {
    account_number: 7010,
    account_name: 'Employee Salaries',
    account_type: AccountType.EXPENSES,
    description: 'Salaries to employees',
    is_active: true,
  },
  {
    account_number: 7510,
    account_name: 'Employer Contributions',
    account_type: AccountType.EXPENSES,
    description: 'Employer contributions',
    is_active: true,
  },
  {
    account_number: 8310,
    account_name: 'Loss on Asset Disposal',
    account_type: AccountType.EXPENSES,
    description: 'Loss on disposal of fixed assets',
    is_active: true,
  },
  {
    account_number: 8410,
    account_name: 'Interest Expenses',
    account_type: AccountType.EXPENSES,
    description: 'Interest expenses',
    is_active: true,
  },
  {
    account_number: 8910,
    account_name: 'Income Tax',
    account_type: AccountType.EXPENSES,
    description: 'Tax on current year result',
    is_active: true,
  },
];

/**
 * Get account by number
 */
export function getAccountByNumber(accountNumber: number): ChartOfAccount | undefined {
  return CHART_OF_ACCOUNTS.find(account => account.account_number === accountNumber);
}

/**
 * Get all accounts of a specific type
 */
export function getAccountsByType(accountType: AccountType): ChartOfAccount[] {
  return CHART_OF_ACCOUNTS.filter(account => account.account_type === accountType);
}

/**
 * Get all asset accounts
 */
export function getAssetAccounts(): ChartOfAccount[] {
  return getAccountsByType(AccountType.ASSETS);
}

/**
 * Get all liability accounts
 */
export function getLiabilityAccounts(): ChartOfAccount[] {
  return getAccountsByType(AccountType.LIABILITIES);
}

/**
 * Get all equity accounts
 */
export function getEquityAccounts(): ChartOfAccount[] {
  return getAccountsByType(AccountType.EQUITY);
}

/**
 * Get all revenue accounts
 */
export function getRevenueAccounts(): ChartOfAccount[] {
  return getAccountsByType(AccountType.REVENUE);
}

/**
 * Get all expense accounts
 */
export function getExpenseAccounts(): ChartOfAccount[] {
  return getAccountsByType(AccountType.EXPENSES);
}

/**
 * Get bank account (1930)
 */
export function getBankAccount(): ChartOfAccount | undefined {
  return getAccountByNumber(1930);
}

/**
 * Get cash account (1910)
 */
export function getCashAccount(): ChartOfAccount | undefined {
  return getAccountByNumber(1910);
}

/**
 * Get VAT receivable account (1650)
 */
export function getVATReceivableAccount(): ChartOfAccount | undefined {
  return getAccountByNumber(1650);
}

/**
 * Get VAT payable account (2630)
 */
export function getVATPayableAccount(): ChartOfAccount | undefined {
  return getAccountByNumber(2630);
}

/**
 * Get accounts payable account (2440)
 */
export function getAccountsPayableAccount(): ChartOfAccount | undefined {
  return getAccountByNumber(2440);
}

/**
 * Get accounts receivable account (1510)
 */
export function getAccountsReceivableAccount(): ChartOfAccount | undefined {
  return getAccountByNumber(1510);
}
