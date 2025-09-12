// Double-entry bookkeeping journal entry system
export interface JournalEntry {
  journal_id: string;
  voucher_number: string;          // Unique voucher reference
  entry_date: Date;                // Transaction date
  description: string;             // Transaction description
  reference?: string;              // External reference (invoice, receipt, etc.)
  created_by: string;              // User who created the entry
  created_at: Date;
  modified_by?: string;            // User who last modified
  modified_at?: Date;
  is_reversed?: boolean;           // If this entry was reversed
  reversed_by?: string;            // Reference to reversing entry
  status: JournalEntryStatus;
  lines: JournalEntryLine[];       // Individual debit/credit lines
  total_amount: number;            // Control total (sum of all debits or credits)
}

export interface JournalEntryLine {
  line_id: string;
  journal_id: string;              // Reference to parent journal entry
  account_number: number;          // BAS account number
  account_name: string;            // Account name for reference
  debit_amount: number;            // Debit amount (0 if credit)
  credit_amount: number;           // Credit amount (0 if debit)
  description: string;             // Line-specific description
  cost_center?: string;            // Cost center allocation
  project_code?: string;           // Project tracking
  vat_code?: string;               // VAT treatment code
  vat_amount?: number;             // VAT portion of amount
  currency: string;                // Currency code
  exchange_rate?: number;          // Exchange rate if not SEK
  line_order: number;              // Display order
}

export enum JournalEntryStatus {
  DRAFT = 'draft',                 // Being prepared
  PENDING = 'pending',             // Awaiting approval
  POSTED = 'posted',               // Posted to ledger
  REVERSED = 'reversed'            // Reversed/cancelled
}

export interface JournalEntryCreateInput {
  entry_date: Date;
  description: string;
  reference?: string;
  lines: JournalEntryLineInput[];
  created_by: string;
}

export interface JournalEntryLineInput {
  account_number: number;
  debit_amount?: number;           // Must provide either debit OR credit
  credit_amount?: number;          // Must provide either debit OR credit
  description: string;
  cost_center?: string;
  project_code?: string;
  vat_code?: string;
  vat_amount?: number;
  currency?: string;
  exchange_rate?: number;
}

export interface JournalEntryUpdateInput {
  journal_id: string;
  description?: string;
  reference?: string;
  lines?: JournalEntryLineInput[];
  modified_by: string;
}

// Validation result for journal entries
export interface JournalEntryValidationResult {
  is_valid: boolean;
  errors: JournalEntryValidationError[];
  warnings: JournalEntryValidationWarning[];
  total_debits: number;
  total_credits: number;
  balance_difference: number;      // Should be 0 for valid entries
}

export interface JournalEntryValidationError {
  type: 'UNBALANCED' | 'INVALID_ACCOUNT' | 'MISSING_AMOUNT' | 'INVALID_DATE' | 'DUPLICATE_VOUCHER';
  message: string;
  line_id?: string;                // If error relates to specific line
  account_number?: number;
}

export interface JournalEntryValidationWarning {
  type: 'UNUSUAL_AMOUNT' | 'FUTURE_DATE' | 'WEEKEND_DATE' | 'MISSING_REFERENCE';
  message: string;
  line_id?: string;
}