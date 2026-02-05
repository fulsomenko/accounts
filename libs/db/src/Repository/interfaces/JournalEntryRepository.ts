/**
 * Journal Entry Repository Interface
 * Abstracts journal entry data access for pluggable storage
 */

import { JournalEntryStatus } from '@accounting/types';

/** Journal entry line entity as stored */
export interface JournalEntryLineEntity {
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

/** Journal entry entity as stored */
export interface JournalEntryEntity {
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
  status: JournalEntryStatus;
  lines: JournalEntryLineEntity[];
  total_amount: number;
}

/** Journal entry creation input */
export interface JournalEntryCreateInput {
  entry_date: Date;
  description: string;
  reference?: string;
  created_by: string;
  lines: JournalEntryLineCreateInput[];
}

/** Journal entry line creation input */
export interface JournalEntryLineCreateInput {
  account_number: number;
  account_name: string;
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

/** Journal entry update input */
export interface JournalEntryUpdateInput {
  description?: string;
  reference?: string;
  modified_by: string;
  lines?: JournalEntryLineCreateInput[];
}

/** Journal entry filters */
export interface JournalEntryFilters {
  status?: JournalEntryStatus;
  dateFrom?: Date;
  dateTo?: Date;
  createdBy?: string;
  accountNumber?: number;
}

/**
 * Journal Entry Repository Interface
 * Focused interface for journal entry operations only (Interface Segregation)
 */
export interface JournalEntryRepository {
  /** Create a new journal entry with lines */
  create(input: JournalEntryCreateInput): Promise<JournalEntryEntity>;

  /** Find journal entry by ID */
  findById(journalId: string): Promise<JournalEntryEntity | null>;

  /** Find journal entry by voucher number */
  findByVoucherNumber(voucherNumber: string): Promise<JournalEntryEntity | null>;

  /** Find all journal entries with optional filters */
  findAll(filters?: JournalEntryFilters): Promise<JournalEntryEntity[]>;

  /** Update journal entry (only if DRAFT status) */
  update(journalId: string, input: JournalEntryUpdateInput): Promise<JournalEntryEntity>;

  /** Update journal entry status */
  updateStatus(journalId: string, status: JournalEntryStatus, userId: string): Promise<void>;

  /** Mark journal entry as reversed */
  markAsReversed(journalId: string, reversedByJournalId: string, userId: string): Promise<void>;

  /** Generate next voucher number */
  generateVoucherNumber(): Promise<string>;

  /** Get journal entry count by status */
  countByStatus(status: JournalEntryStatus): Promise<number>;

  /** Get total amount of posted entries */
  getTotalPostedAmount(): Promise<number>;
}
