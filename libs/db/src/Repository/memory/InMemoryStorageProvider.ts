/**
 * In-Memory Storage Provider
 * Implements StorageProvider interface with in-memory repositories
 * Used for testing and development without database
 */

import type {
  StorageProvider,
  StorageProviderMetadata,
} from '../interfaces/StorageProvider.js';
import type { TransactionScope } from '../interfaces/TransactionScope.js';
import type { AccountRepository } from '../interfaces/AccountRepository.js';
import type { JournalEntryRepository } from '../interfaces/JournalEntryRepository.js';
import type { LedgerRepository } from '../interfaces/LedgerRepository.js';

import { InMemoryAccountRepository } from './InMemoryAccountRepository.js';
import { InMemoryJournalEntryRepository } from './InMemoryJournalEntryRepository.js';
import { InMemoryLedgerRepository } from './InMemoryLedgerRepository.js';

/**
 * In-Memory Transaction Scope
 * For in-memory storage, transactions are essentially no-ops
 * since there's no persistent state to roll back
 */
class InMemoryTransactionScope implements TransactionScope {
  constructor(
    public readonly accountRepository: AccountRepository,
    public readonly journalEntryRepository: JournalEntryRepository,
    public readonly ledgerRepository: LedgerRepository
  ) {}

  async commit(): Promise<void> {
    // No-op for in-memory storage
  }

  async rollback(): Promise<void> {
    // Note: For true rollback support in memory, we'd need to clone state
    // For now, this is a no-op - tests should be aware of this limitation
    console.warn('InMemoryStorageProvider: rollback() called but in-memory storage cannot rollback');
  }
}

/**
 * In-Memory Storage Provider
 * Provides in-memory implementations of all repositories
 */
export class InMemoryStorageProvider implements StorageProvider {
  public readonly accountRepository: AccountRepository;
  public readonly journalEntryRepository: JournalEntryRepository;
  public readonly ledgerRepository: LedgerRepository;

  private _isReady: boolean = true;

  constructor(
    accountRepo?: AccountRepository,
    journalRepo?: JournalEntryRepository,
    ledgerRepo?: LedgerRepository
  ) {
    this.accountRepository = accountRepo ?? new InMemoryAccountRepository();
    this.journalEntryRepository = journalRepo ?? new InMemoryJournalEntryRepository();
    this.ledgerRepository = ledgerRepo ?? new InMemoryLedgerRepository();
  }

  async withTransaction<T>(fn: (scope: TransactionScope) => Promise<T>): Promise<T> {
    // Create a transaction scope with the same repositories
    // In-memory storage doesn't have true transactions
    const scope = new InMemoryTransactionScope(
      this.accountRepository,
      this.journalEntryRepository,
      this.ledgerRepository
    );

    try {
      const result = await fn(scope);
      await scope.commit();
      return result;
    } catch (error) {
      await scope.rollback();
      throw error;
    }
  }

  async close(): Promise<void> {
    this._isReady = false;
    // No resources to clean up for in-memory storage
  }

  async isReady(): Promise<boolean> {
    return this._isReady;
  }

  /**
   * Get metadata about this storage provider
   */
  static getMetadata(): StorageProviderMetadata {
    return {
      type: 'memory',
      name: 'In-Memory Storage',
      description: 'Non-persistent storage for testing and development',
      persistent: false,
    };
  }
}
