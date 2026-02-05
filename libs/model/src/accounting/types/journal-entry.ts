/**
 * Journal Entry Types
 * Double-entry bookkeeping journal entry system
 */

// Re-export JournalEntryStatus from @accounting/types
export { JournalEntryStatus } from '@accounting/types';

/**
 * Journal Entry - Core double-entry bookkeeping record
 */
export interface JournalEntry {
  journal_id: string;
  voucher_number: string;
  entry_date: Date;
  description: string;
  reference?: string;
  created_by: string;
  created_at: Date;
  modified_by?: string;
  modified_at?: Date;
  is_reversed?: boolean;
  reversed_by?: string;
  status: import('@accounting/types').JournalEntryStatus;
  lines: JournalEntryLine[];
  total_amount: number;
}

/**
 * Journal Entry Line - Individual debit/credit line
 */
export interface JournalEntryLine {
  line_id: string;
  journal_id: string;
  account_number: number;
  account_name: string;
  debit_amount: number;
  credit_amount: number;
  description: string;
  cost_center?: string;
  project_code?: string;
  vat_code?: string;
  vat_amount?: number;
  currency: string;
  exchange_rate?: number;
  line_order: number;
}

/**
 * Journal Entry Create Input
 */
export interface JournalEntryCreateInput {
  entry_date: Date;
  description: string;
  reference?: string;
  lines: JournalEntryLineInput[];
  created_by: string;
}

/**
 * Journal Entry Line Input
 */
export interface JournalEntryLineInput {
  account_number: number;
  debit_amount?: number;
  credit_amount?: number;
  description: string;
  cost_center?: string;
  project_code?: string;
  vat_code?: string;
  vat_amount?: number;
  currency?: string;
  exchange_rate?: number;
}

/**
 * Journal Entry Update Input
 */
export interface JournalEntryUpdateInput {
  journal_id: string;
  description?: string;
  reference?: string;
  lines?: JournalEntryLineInput[];
  modified_by: string;
}

/**
 * Validation result for journal entries
 */
export interface JournalEntryValidationResult {
  is_valid: boolean;
  errors: JournalEntryValidationError[];
  warnings: JournalEntryValidationWarning[];
  total_debits: number;
  total_credits: number;
  balance_difference: number;
}

/**
 * Validation error types
 */
export interface JournalEntryValidationError {
  type: 'UNBALANCED' | 'INVALID_ACCOUNT' | 'MISSING_AMOUNT' | 'INVALID_DATE' | 'DUPLICATE_VOUCHER';
  message: string;
  line_id?: string;
  account_number?: number;
}

/**
 * Validation warning types
 */
export interface JournalEntryValidationWarning {
  type: 'UNUSUAL_AMOUNT' | 'FUTURE_DATE' | 'WEEKEND_DATE' | 'MISSING_REFERENCE';
  message: string;
  line_id?: string;
}
