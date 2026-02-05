/**
 * Storage Provider Interface
 * Aggregates all repositories and provides unified access
 * This is the main entry point for storage operations
 */

import type { AccountRepository } from './AccountRepository.js';
import type { JournalEntryRepository } from './JournalEntryRepository.js';
import type { LedgerRepository } from './LedgerRepository.js';
import type { TransactionScope } from './TransactionScope.js';

/**
 * Storage Provider
 * Single point of access to all repositories
 * Follows Dependency Inversion Principle - services depend on this abstraction
 */
export interface StorageProvider {
  /** Account repository for chart of accounts operations */
  readonly accountRepository: AccountRepository;

  /** Journal entry repository for voucher operations */
  readonly journalEntryRepository: JournalEntryRepository;

  /** Ledger repository for transaction operations */
  readonly ledgerRepository: LedgerRepository;

  /**
   * Execute operations within a database transaction
   * Provides ACID guarantees for complex multi-step operations
   *
   * @param fn Function to execute within transaction
   * @returns Result of the function
   * @throws Rolls back transaction and re-throws on error
   */
  withTransaction<T>(fn: (scope: TransactionScope) => Promise<T>): Promise<T>;

  /**
   * Close the storage provider and release resources
   */
  close(): Promise<void>;

  /**
   * Check if the storage provider is connected/ready
   */
  isReady(): Promise<boolean>;
}

/**
 * Storage Provider Type
 * Used for type discrimination
 */
export type StorageProviderType = 'memory' | 'postgres' | 'sqlite';

/**
 * Storage Provider Metadata
 * Information about the storage provider
 */
export interface StorageProviderMetadata {
  type: StorageProviderType;
  name: string;
  description: string;
  persistent: boolean;
}
