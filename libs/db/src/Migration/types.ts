/**
 * Migration Types
 * Types for the migration system
 */

/** Migration file metadata */
export interface Migration {
  version: string;
  filename: string;
  checksum: string;
  sql: string;
}

/** Applied migration record from database */
export interface AppliedMigration {
  version: string;
  filename: string;
  checksum: string;
  applied_at: Date;
  execution_time_ms: number;
}

/** Migration runner configuration */
export interface MigrationRunnerConfig {
  migrationsPath: string;
  tableName?: string;
  advisoryLockId?: number;
}

/** Result of running migrations */
export interface MigrationResult {
  applied: AppliedMigration[];
  skipped: string[];
  errors: MigrationError[];
  success: boolean;
}

/** Migration error */
export interface MigrationError {
  version: string;
  filename: string;
  message: string;
  originalError?: Error;
}

/** Migration status */
export interface MigrationStatus {
  version: string;
  filename: string;
  applied: boolean;
  appliedAt?: Date;
  checksumMatch?: boolean;
}
