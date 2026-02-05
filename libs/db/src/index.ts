import { Database } from './Database/index.js';
import { MigrationRunner } from './Migration/index.js';
import { StorageProviderFactory } from './Repository/StorageProviderFactory.js';

// Database
export * from './Database/index.js';

// Migrations
export * from './Migration/index.js';

// Repository system
export * from './Repository/index.js';

/** Function to test db connection. Uses `process.env` */
export async function testDb() {
  const host = process.env.PGHOST;
  const port = Number.parseInt(process.env.PGPORT!);
  const user = process.env.PGUSER;
  const password = process.env.PGPASSWORD;
  const database = process.env.PGDATABASE;

  const db = new Database({ host, port, database, user, password });

  await db.init();

  return db;
}

/**
 * Initialize database with migrations
 * This is the recommended way to set up the database
 */
export async function initializeDatabase(migrationsPath: string) {
  const host = process.env.PGHOST;
  const port = Number.parseInt(process.env.PGPORT || '5432');
  const user = process.env.PGUSER;
  const password = process.env.PGPASSWORD;
  const database = process.env.PGDATABASE;

  const db = new Database({ host, port, database, user, password });

  // Run migrations
  const runner = new MigrationRunner(db, { migrationsPath });
  const result = await runner.runMigrations();

  if (!result.success) {
    throw new Error(
      `Migration failed: ${result.errors.map(e => e.message).join(', ')}`
    );
  }

  return db;
}

/**
 * Create a storage provider from environment
 * Automatically selects PostgreSQL if available, otherwise falls back to in-memory
 */
export async function createStorageProvider() {
  return StorageProviderFactory.createFromEnvironment();
}

