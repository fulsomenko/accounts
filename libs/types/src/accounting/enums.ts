/**
 * Accounting Enums
 * Core enums for the accounting domain
 */

/**
 * Account Type - Categories for chart of accounts
 * Based on Swedish BAS (Business Accounting Standard)
 */
export enum AccountType {
  ASSETS = 'assets',
  LIABILITIES = 'liabilities',
  EQUITY = 'equity',
  REVENUE = 'revenue',
  EXPENSES = 'expenses',
}

/**
 * Journal Entry Status - Lifecycle states for journal entries
 */
export enum JournalEntryStatus {
  DRAFT = 'draft',
  PENDING = 'pending',
  POSTED = 'posted',
  REVERSED = 'reversed',
}
