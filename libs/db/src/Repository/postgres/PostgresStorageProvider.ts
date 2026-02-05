/**
 * PostgreSQL Storage Provider
 * Implements StorageProvider interface with PostgreSQL repositories
 * Provides ACID transaction support
 */

import type { PoolClient } from 'pg';
import type { Database } from '../../Database/Database.js';
import type {
  StorageProvider,
  StorageProviderMetadata,
} from '../interfaces/StorageProvider.js';
import type { TransactionScope } from '../interfaces/TransactionScope.js';
import type { AccountRepository } from '../interfaces/AccountRepository.js';
import type { JournalEntryRepository } from '../interfaces/JournalEntryRepository.js';
import type { LedgerRepository } from '../interfaces/LedgerRepository.js';

import { PostgresAccountRepository } from './PostgresAccountRepository.js';
import { PostgresJournalEntryRepository } from './PostgresJournalEntryRepository.js';
import { PostgresLedgerRepository } from './PostgresLedgerRepository.js';

/**
 * PostgreSQL Transaction Scope
 * Wraps a database client for transactional operations
 */
class PostgresTransactionScope implements TransactionScope {
  public readonly accountRepository: AccountRepository;
  public readonly journalEntryRepository: JournalEntryRepository;
  public readonly ledgerRepository: LedgerRepository;

  private committed: boolean = false;
  private rolledBack: boolean = false;

  constructor(
    private client: PoolClient,
    db: Database
  ) {
    // Create repositories that use this transaction's client
    this.accountRepository = new PostgresAccountRepository(db, client);
    this.journalEntryRepository = new PostgresJournalEntryRepository(db, client);
    this.ledgerRepository = new PostgresLedgerRepository(db, client);
  }

  async commit(): Promise<void> {
    if (this.committed || this.rolledBack) {
      throw new Error('Transaction already completed');
    }
    await this.client.query('COMMIT');
    this.committed = true;
    this.client.release();
  }

  async rollback(): Promise<void> {
    if (this.committed || this.rolledBack) {
      throw new Error('Transaction already completed');
    }
    await this.client.query('ROLLBACK');
    this.rolledBack = true;
    this.client.release();
  }
}

/**
 * PostgreSQL Storage Provider
 * Provides PostgreSQL implementations of all repositories with transaction support
 */
export class PostgresStorageProvider implements StorageProvider {
  public readonly accountRepository: AccountRepository;
  public readonly journalEntryRepository: JournalEntryRepository;
  public readonly ledgerRepository: LedgerRepository;

  private _isReady: boolean = false;

  constructor(private db: Database) {
    this.accountRepository = new PostgresAccountRepository(db);
    this.journalEntryRepository = new PostgresJournalEntryRepository(db);
    this.ledgerRepository = new PostgresLedgerRepository(db);
  }

  /**
   * Initialize the storage provider
   * Creates necessary tables if they don't exist
   */
  async initialize(): Promise<void> {
    // Ensure ledger_transactions table exists
    const ledgerRepo = this.ledgerRepository as PostgresLedgerRepository;
    await ledgerRepo.ensureTable();
    this._isReady = true;
  }

  async withTransaction<T>(fn: (scope: TransactionScope) => Promise<T>): Promise<T> {
    const client = await this.db.getClient();

    try {
      await client.query('BEGIN');
      const scope = new PostgresTransactionScope(client, this.db);

      try {
        const result = await fn(scope);
        await scope.commit();
        return result;
      } catch (error) {
        await scope.rollback();
        throw error;
      }
    } catch (error) {
      // If we fail to get a client or start a transaction, release the client
      try {
        client.release();
      } catch {
        // Ignore release errors
      }
      throw error;
    }
  }

  async close(): Promise<void> {
    this._isReady = false;
    await this.db.close();
  }

  async isReady(): Promise<boolean> {
    if (!this._isReady) {
      return false;
    }

    try {
      // Test the connection
      await this.db.query('SELECT 1');
      return true;
    } catch {
      return false;
    }
  }

  /**
   * Get the underlying database instance
   */
  getDatabase(): Database {
    return this.db;
  }

  /**
   * Get metadata about this storage provider
   */
  static getMetadata(): StorageProviderMetadata {
    return {
      type: 'postgres',
      name: 'PostgreSQL Storage',
      description: 'Persistent storage with full ACID transaction support',
      persistent: true,
    };
  }
}
