/**
 * Ledger Repository Interface
 * Abstracts ledger transaction data access for pluggable storage
 */

/** Ledger transaction entity as stored */
export interface LedgerTransactionEntity {
  transaction_id: string;
  journal_id: string;
  voucher_number: string;
  account_number: number;
  transaction_date: Date;
  description: string;
  reference?: string;
  debit_amount: number;
  credit_amount: number;
  running_balance: number;
  cost_center?: string;
  project_code?: string;
  vat_code?: string;
  vat_amount?: number;
  currency: string;
  exchange_rate?: number;
  created_by: string;
  created_at: Date;
  is_reversed?: boolean;
  reversed_by_transaction?: string;
}

/** Ledger transaction creation input */
export interface LedgerTransactionCreateInput {
  journal_id: string;
  voucher_number: string;
  account_number: number;
  transaction_date: Date;
  description: string;
  reference?: string;
  debit_amount: number;
  credit_amount: number;
  running_balance: number;
  cost_center?: string;
  project_code?: string;
  vat_code?: string;
  vat_amount?: number;
  currency: string;
  exchange_rate?: number;
  created_by: string;
}

/** Date range for filtering */
export interface DateRange {
  startDate?: Date;
  endDate?: Date;
}

/**
 * Ledger Repository Interface
 * Focused interface for ledger transaction operations only (Interface Segregation)
 */
export interface LedgerRepository {
  /** Create a new ledger transaction */
  create(input: LedgerTransactionCreateInput): Promise<LedgerTransactionEntity>;

  /** Create multiple ledger transactions (batch) */
  createBatch(inputs: LedgerTransactionCreateInput[]): Promise<LedgerTransactionEntity[]>;

  /** Find transaction by ID */
  findById(transactionId: string): Promise<LedgerTransactionEntity | null>;

  /** Get all transactions for an account */
  findByAccount(accountNumber: number, dateRange?: DateRange): Promise<LedgerTransactionEntity[]>;

  /** Get all transactions for a journal entry */
  findByJournalId(journalId: string): Promise<LedgerTransactionEntity[]>;

  /** Get all transactions within a date range */
  findByDateRange(dateRange: DateRange): Promise<LedgerTransactionEntity[]>;

  /** Get the current running balance for an account */
  getCurrentBalance(accountNumber: number): Promise<number>;

  /** Get transactions by voucher number */
  findByVoucherNumber(voucherNumber: string): Promise<LedgerTransactionEntity[]>;

  /** Mark transactions as reversed */
  markAsReversed(journalId: string, reversedByTransactionIds: string[]): Promise<void>;

  /** Get account activity summary for period */
  getAccountActivity(
    accountNumber: number,
    startDate: Date,
    endDate: Date
  ): Promise<{
    opening_balance: number;
    period_debits: number;
    period_credits: number;
    closing_balance: number;
    transaction_count: number;
  }>;
}
