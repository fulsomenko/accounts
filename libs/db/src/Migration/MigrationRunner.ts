/**
 * Migration Runner
 * Handles database schema migrations with checksum verification and advisory locks
 */

import { createHash } from 'crypto';
import { readdirSync, readFileSync } from 'fs';
import { join } from 'path';
import type { Database } from '../Database/Database.js';
import type {
  Migration,
  AppliedMigration,
  MigrationRunnerConfig,
  MigrationResult,
  MigrationStatus,
} from './types.js';

const DEFAULT_TABLE_NAME = 'schema_migrations';
const DEFAULT_ADVISORY_LOCK_ID = 12345;

export class MigrationRunner {
  private db: Database;
  private config: Required<MigrationRunnerConfig>;

  constructor(db: Database, config: MigrationRunnerConfig) {
    this.db = db;
    this.config = {
      migrationsPath: config.migrationsPath,
      tableName: config.tableName ?? DEFAULT_TABLE_NAME,
      advisoryLockId: config.advisoryLockId ?? DEFAULT_ADVISORY_LOCK_ID,
    };
  }

  /**
   * Run all pending migrations
   */
  async runMigrations(): Promise<MigrationResult> {
    const result: MigrationResult = {
      applied: [],
      skipped: [],
      errors: [],
      success: true,
    };

    const client = await this.db.getClient();

    try {
      // Acquire advisory lock to prevent concurrent migrations
      await client.query(`SELECT pg_advisory_lock($1)`, [this.config.advisoryLockId]);

      // Ensure migrations table exists
      await this.ensureMigrationsTable(client);

      // Get all migrations from filesystem
      const migrations = this.loadMigrations();

      // Get applied migrations from database
      const applied = await this.getAppliedMigrations(client);
      const appliedVersions = new Map(applied.map(m => [m.version, m]));

      // Process each migration
      for (const migration of migrations) {
        const existing = appliedVersions.get(migration.version);

        if (existing) {
          // Verify checksum matches
          if (existing.checksum !== migration.checksum) {
            result.errors.push({
              version: migration.version,
              filename: migration.filename,
              message: `Checksum mismatch: Migration ${migration.version} has been modified after being applied. Expected ${existing.checksum}, got ${migration.checksum}`,
            });
            result.success = false;
            break;
          }
          result.skipped.push(migration.version);
          continue;
        }

        // Apply migration
        try {
          const appliedMigration = await this.applyMigration(client, migration);
          result.applied.push(appliedMigration);
        } catch (error) {
          result.errors.push({
            version: migration.version,
            filename: migration.filename,
            message: error instanceof Error ? error.message : String(error),
            originalError: error instanceof Error ? error : undefined,
          });
          result.success = false;
          break;
        }
      }
    } finally {
      // Release advisory lock
      await client.query(`SELECT pg_advisory_unlock($1)`, [this.config.advisoryLockId]);
      client.release();
    }

    return result;
  }

  /**
   * Get current migration status
   */
  async getStatus(): Promise<MigrationStatus[]> {
    const client = await this.db.getClient();

    try {
      await this.ensureMigrationsTable(client);

      const migrations = this.loadMigrations();
      const applied = await this.getAppliedMigrations(client);
      const appliedMap = new Map(applied.map(m => [m.version, m]));

      return migrations.map(migration => {
        const existing = appliedMap.get(migration.version);
        return {
          version: migration.version,
          filename: migration.filename,
          applied: !!existing,
          appliedAt: existing?.applied_at,
          checksumMatch: existing ? existing.checksum === migration.checksum : undefined,
        };
      });
    } finally {
      client.release();
    }
  }

  /**
   * Mark a migration as applied without running it (for existing schemas)
   */
  async markAsApplied(version: string): Promise<void> {
    const migrations = this.loadMigrations();
    const migration = migrations.find(m => m.version === version);

    if (!migration) {
      throw new Error(`Migration ${version} not found`);
    }

    const client = await this.db.getClient();

    try {
      await client.query(`SELECT pg_advisory_lock($1)`, [this.config.advisoryLockId]);
      await this.ensureMigrationsTable(client);

      await client.query(
        `INSERT INTO ${this.config.tableName} (version, filename, checksum, execution_time_ms)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (version) DO NOTHING`,
        [migration.version, migration.filename, migration.checksum, 0]
      );
    } finally {
      await client.query(`SELECT pg_advisory_unlock($1)`, [this.config.advisoryLockId]);
      client.release();
    }
  }

  /**
   * Ensure the migrations tracking table exists
   */
  private async ensureMigrationsTable(client: any): Promise<void> {
    await client.query(`
      CREATE TABLE IF NOT EXISTS ${this.config.tableName} (
        version VARCHAR(50) PRIMARY KEY,
        filename VARCHAR(255) NOT NULL,
        checksum VARCHAR(64) NOT NULL,
        applied_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
        execution_time_ms INTEGER
      )
    `);
  }

  /**
   * Get all applied migrations from database
   */
  private async getAppliedMigrations(client: any): Promise<AppliedMigration[]> {
    const result = await client.query(
      `SELECT version, filename, checksum, applied_at, execution_time_ms
       FROM ${this.config.tableName}
       ORDER BY version`
    );
    return result.rows;
  }

  /**
   * Apply a single migration within a transaction
   */
  private async applyMigration(client: any, migration: Migration): Promise<AppliedMigration> {
    const startTime = Date.now();

    await client.query('BEGIN');

    try {
      // Execute the migration SQL
      await client.query(migration.sql);

      // Record the migration
      await client.query(
        `INSERT INTO ${this.config.tableName} (version, filename, checksum, execution_time_ms)
         VALUES ($1, $2, $3, $4)`,
        [migration.version, migration.filename, migration.checksum, Date.now() - startTime]
      );

      await client.query('COMMIT');

      return {
        version: migration.version,
        filename: migration.filename,
        checksum: migration.checksum,
        applied_at: new Date(),
        execution_time_ms: Date.now() - startTime,
      };
    } catch (error) {
      await client.query('ROLLBACK');
      throw error;
    }
  }

  /**
   * Load all migration files from the migrations directory
   */
  private loadMigrations(): Migration[] {
    const files = readdirSync(this.config.migrationsPath)
      .filter(f => f.endsWith('.sql'))
      .sort();

    return files.map(filename => {
      const filePath = join(this.config.migrationsPath, filename);
      const sql = readFileSync(filePath, 'utf8');
      const checksum = this.calculateChecksum(sql);

      // Extract version from filename (e.g., "001_initial_schema.sql" -> "001")
      const version = filename.split('_')[0];
      if (!version) {
        throw new Error(`Invalid migration filename: ${filename}. Expected format: XXX_description.sql`);
      }

      return {
        version,
        filename,
        checksum,
        sql,
      };
    });
  }

  /**
   * Calculate SHA-256 checksum of migration content
   */
  private calculateChecksum(content: string): string {
    return createHash('sha256').update(content).digest('hex');
  }
}
