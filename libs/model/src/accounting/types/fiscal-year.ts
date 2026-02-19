/**
 * Fiscal Year Types
 * Types for Swedish fiscal year management and year-end closing
 */

/**
 * Fiscal year status
 */
export type FiscalYearStatus = 'open' | 'closing' | 'closed';

/**
 * Fiscal year entity
 */
export interface FiscalYear {
  /** Unique identifier */
  id: string;
  /** Start date of fiscal year */
  startDate: Date;
  /** End date of fiscal year */
  endDate: Date;
  /** Current status */
  status: FiscalYearStatus;
  /** Company/organization identifier */
  companyId?: string;
  /** Year designation (e.g., "2024" or "2024/2025" for split years) */
  yearDesignation: string;
  /** When the fiscal year was closed */
  closedAt?: Date;
  /** Who closed the fiscal year */
  closedBy?: string;
  /** Closing notes/comments */
  closingNotes?: string;
  /** Created timestamp */
  createdAt: Date;
  /** Last modified timestamp */
  modifiedAt?: Date;
}

/**
 * Input for creating a new fiscal year
 */
export interface FiscalYearCreateInput {
  /** Start date of fiscal year */
  startDate: Date;
  /** End date of fiscal year */
  endDate: Date;
  /** Company/organization identifier */
  companyId?: string;
  /** Year designation (optional, will be derived from dates if not provided) */
  yearDesignation?: string;
}

/**
 * Result of fiscal year closing
 */
export interface FiscalYearCloseResult {
  /** The closed fiscal year */
  fiscalYear: FiscalYear;
  /** Closing journal entries generated */
  closingEntries: ClosingEntryInfo[];
  /** Result transfer entry */
  resultTransferEntry?: ClosingEntryInfo;
  /** Summary of the closing */
  summary: ClosingSummary;
  /** Any warnings during closing */
  warnings: string[];
}

/**
 * Information about a closing entry
 */
export interface ClosingEntryInfo {
  /** Journal entry ID */
  journalId: string;
  /** Voucher number */
  voucherNumber: string;
  /** Description */
  description: string;
  /** Total amount */
  amount: number;
}

/**
 * Summary of fiscal year closing
 */
export interface ClosingSummary {
  /** Total revenue for the year */
  totalRevenue: number;
  /** Total expenses for the year */
  totalExpenses: number;
  /** Net result (profit/loss) */
  netResult: number;
  /** Number of closing entries created */
  closingEntriesCount: number;
  /** Date/time of closing */
  closedAt: Date;
  /** Who performed the closing */
  closedBy: string;
}

/**
 * Account balance for closing calculations
 */
export interface AccountClosingBalance {
  accountNumber: number;
  accountName: string;
  accountType: 'revenue' | 'expense';
  balance: number;
}

/**
 * BAS account number constants for year-end closing
 */
export const CLOSING_ACCOUNTS = {
  /** Årets resultat / Current Year Result */
  CURRENT_YEAR_RESULT: 2099,
  /** Balanserad vinst/förlust / Retained Earnings */
  RETAINED_EARNINGS: 2091,
  /** Aktiekapital / Share Capital */
  SHARE_CAPITAL: 2081
} as const;

/**
 * Revenue account range (3xxx)
 */
export const REVENUE_ACCOUNT_RANGE = {
  START: 3000,
  END: 3999
} as const;

/**
 * Expense account ranges (4xxx-8xxx)
 */
export const EXPENSE_ACCOUNT_RANGES = [
  { START: 4000, END: 4999 },
  { START: 5000, END: 5999 },
  { START: 6000, END: 6999 },
  { START: 7000, END: 7999 },
  { START: 8000, END: 8999 }
] as const;
