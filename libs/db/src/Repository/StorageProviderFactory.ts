/**
 * Storage Provider Factory
 * Creates storage providers for different backends
 * Follows Factory Pattern and Dependency Inversion Principle
 */

import type { StorageProvider, StorageProviderType } from './interfaces/StorageProvider.js';
import { InMemoryStorageProvider } from './memory/InMemoryStorageProvider.js';
import { PostgresStorageProvider } from './postgres/PostgresStorageProvider.js';
import { Database, type DatabaseConfig } from '../Database/Database.js';

/**
 * Storage provider configuration
 */
export interface StorageProviderConfig {
  type: StorageProviderType;
  postgres?: DatabaseConfig;
}

/**
 * Storage Provider Factory
 * Creates fully-wired storage providers for different backends
 */
export class StorageProviderFactory {
  /**
   * Create an in-memory storage provider
   * Best for: Testing, development, quick prototyping
   */
  static createInMemory(): StorageProvider {
    return new InMemoryStorageProvider();
  }

  /**
   * Create a PostgreSQL storage provider
   * Best for: Production, persistent storage, ACID transactions
   */
  static async createPostgres(config: DatabaseConfig): Promise<StorageProvider> {
    const db = new Database(config);
    const provider = new PostgresStorageProvider(db);
    await provider.initialize();
    return provider;
  }

  /**
   * Create a storage provider from environment variables
   * Automatically determines the best backend based on available config
   */
  static async createFromEnvironment(): Promise<StorageProvider> {
    // Check for PostgreSQL environment variables
    const hasPostgresConfig =
      process.env.DB_URL ||
      process.env.PGHOST ||
      process.env.DATABASE_URL;

    if (hasPostgresConfig) {
      // Parse DATABASE_URL if provided
      let config: DatabaseConfig;

      if (process.env.DATABASE_URL) {
        const url = new URL(process.env.DATABASE_URL);
        config = {
          host: url.hostname,
          port: parseInt(url.port, 10) || 5432,
          database: url.pathname.slice(1),
          user: url.username,
          password: url.password,
        };
      } else {
        config = {
          host: process.env.PGHOST || 'localhost',
          port: parseInt(process.env.PGPORT || '5432', 10),
          database: process.env.PGDATABASE || 'accounting_dev',
          user: process.env.PGUSER || 'accounting',
          password: process.env.PGPASSWORD || 'a_password',
        };
      }

      return this.createPostgres(config);
    }

    // Fall back to in-memory storage
    console.warn('No database configuration found, using in-memory storage');
    return this.createInMemory();
  }

  /**
   * Create a storage provider from explicit configuration
   */
  static async create(config: StorageProviderConfig): Promise<StorageProvider> {
    switch (config.type) {
      case 'memory':
        return this.createInMemory();

      case 'postgres':
        if (!config.postgres) {
          throw new Error('PostgreSQL configuration required for postgres storage type');
        }
        return this.createPostgres(config.postgres);

      default:
        throw new Error(`Unknown storage type: ${config.type}`);
    }
  }

  /**
   * Get available storage provider types
   */
  static getAvailableTypes(): StorageProviderType[] {
    return ['memory', 'postgres'];
  }
}
