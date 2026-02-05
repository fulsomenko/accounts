/**
 * Transaction Scope Interface
 * Provides ACID transaction support across repositories
 */

import type { AccountRepository } from './AccountRepository.js';
import type { JournalEntryRepository } from './JournalEntryRepository.js';
import type { LedgerRepository } from './LedgerRepository.js';

/**
 * Transaction Scope
 * Groups repositories within a database transaction for ACID guarantees
 */
export interface TransactionScope {
  /** Account repository within this transaction */
  readonly accountRepository: AccountRepository;

  /** Journal entry repository within this transaction */
  readonly journalEntryRepository: JournalEntryRepository;

  /** Ledger repository within this transaction */
  readonly ledgerRepository: LedgerRepository;

  /** Commit the transaction */
  commit(): Promise<void>;

  /** Rollback the transaction */
  rollback(): Promise<void>;
}

/**
 * Transaction Manager
 * Creates and manages transaction scopes
 */
export interface TransactionManager {
  /**
   * Execute a function within a transaction
   * Automatically commits on success, rolls back on error
   */
  withTransaction<T>(fn: (scope: TransactionScope) => Promise<T>): Promise<T>;
}
