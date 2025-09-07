import { Pool, PoolClient, PoolConfig } from 'pg';
import { readFileSync } from 'fs';
import { fileURLToPath } from 'url';
import { dirname, join } from 'path';

/** Path to current file */
const path = fileURLToPath(import.meta.url);
/** Path to directory containing this file */
const cwd = dirname(path);
const schema = readFileSync(join(cwd, '../../sql/schema.sql'), 'utf8');

export interface DatabaseConfig extends PoolConfig {
  host?: string;
  port?: number;
  database?: string;
  user?: string;
  password?: string;
}

export class Database {
  private pool: Pool;

  constructor({ host, port, database, user, password }: DatabaseConfig) {
    this.pool = new Pool({
      host: host || 'localhost',
      port: port || 5432,
      database: database || 'trade_show_dev',
      user: user || 'trade_show',
      password: password || 'a_password',
    });
  }

  async getClient(): Promise<PoolClient> {
    return this.pool.connect();
  }

  async query<T = any>(text: string, params?: any[]): Promise<T[]> {
    const client = await this.getClient();
    try {
      const result = await client.query(text, params);
      return result.rows;
    } finally {
      client.release();
    }
  }

  async init(): Promise<void> {
    try {
      await this.query(schema);
      console.log('Created schema');
    } catch (error) {
      console.error('Failed to create schema:', error);
      throw error;
    }
  }

  async close(): Promise<void> {
    await this.pool.end();
  }
}

