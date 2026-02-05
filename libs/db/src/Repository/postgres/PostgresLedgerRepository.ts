/**
 * PostgreSQL Ledger Repository
 * Implements LedgerRepository interface with PostgreSQL storage
 */

import type { PoolClient } from 'pg';
import type { Database } from '../../Database/Database.js';
import type {
  LedgerRepository,
  LedgerTransactionEntity,
  LedgerTransactionCreateInput,
  DateRange,
} from '../interfaces/LedgerRepository.js';

// Generate UUID without crypto dependency
function randomUUID(): string {
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function (c) {
    const r = (Math.random() * 16) | 0;
    const v = c == 'x' ? r : (r & 0x3) | 0x8;
    return v.toString(16);
  });
}

/** We'll store ledger transactions in a separate table for efficient queries */
const LEDGER_TABLE = 'ledger_transactions';

export class PostgresLedgerRepository implements LedgerRepository {
  constructor(
    private db: Database,
    private client?: PoolClient
  ) {}

  /**
   * Create a copy of this repository using a specific client (for transactions)
   */
  withClient(client: PoolClient): PostgresLedgerRepository {
    return new PostgresLedgerRepository(this.db, client);
  }

  private async query<T>(sql: string, params?: any[]): Promise<T[]> {
    if (this.client) {
      const result = await this.client.query(sql, params);
      return result.rows;
    }
    return this.db.query<T>(sql, params);
  }

  /**
   * Ensure the ledger_transactions table exists
   */
  async ensureTable(): Promise<void> {
    await this.query(`
      CREATE TABLE IF NOT EXISTS ${LEDGER_TABLE} (
        transaction_id VARCHAR(50) PRIMARY KEY,
        journal_id VARCHAR(50) NOT NULL,
        voucher_number VARCHAR(20) NOT NULL,
        account_number INTEGER NOT NULL REFERENCES accounts(account_number),
        transaction_date DATE NOT NULL,
        description VARCHAR(200),
        reference VARCHAR(100),
        debit_amount DECIMAL(12,2) DEFAULT 0,
        credit_amount DECIMAL(12,2) DEFAULT 0,
        running_balance DECIMAL(12,2) DEFAULT 0,
        cost_center VARCHAR(50),
        project_code VARCHAR(50),
        vat_code VARCHAR(10),
        vat_amount DECIMAL(12,2),
        currency VARCHAR(3) DEFAULT 'SEK',
        exchange_rate DECIMAL(12,6),
        created_by VARCHAR(50),
        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
        is_reversed BOOLEAN DEFAULT false,
        reversed_by_transaction VARCHAR(50)
      )
    `);

    // Create indexes if they don't exist
    await this.query(
      `CREATE INDEX IF NOT EXISTS idx_ledger_account ON ${LEDGER_TABLE}(account_number)`
    );
    await this.query(
      `CREATE INDEX IF NOT EXISTS idx_ledger_journal ON ${LEDGER_TABLE}(journal_id)`
    );
    await this.query(`CREATE INDEX IF NOT EXISTS idx_ledger_date ON ${LEDGER_TABLE}(transaction_date)`);
    await this.query(
      `CREATE INDEX IF NOT EXISTS idx_ledger_voucher ON ${LEDGER_TABLE}(voucher_number)`
    );
  }

  async create(input: LedgerTransactionCreateInput): Promise<LedgerTransactionEntity> {
    const transactionId = randomUUID();

    await this.query(
      `INSERT INTO ${LEDGER_TABLE}
       (transaction_id, journal_id, voucher_number, account_number, transaction_date,
        description, reference, debit_amount, credit_amount, running_balance,
        cost_center, project_code, vat_code, vat_amount, currency, exchange_rate, created_by)
       VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)`,
      [
        transactionId,
        input.journal_id,
        input.voucher_number,
        input.account_number,
        input.transaction_date,
        input.description,
        input.reference ?? null,
        input.debit_amount,
        input.credit_amount,
        input.running_balance,
        input.cost_center ?? null,
        input.project_code ?? null,
        input.vat_code ?? null,
        input.vat_amount ?? null,
        input.currency,
        input.exchange_rate ?? null,
        input.created_by,
      ]
    );

    return {
      transaction_id: transactionId,
      ...input,
      created_at: new Date(),
    };
  }

  async createBatch(inputs: LedgerTransactionCreateInput[]): Promise<LedgerTransactionEntity[]> {
    const entities: LedgerTransactionEntity[] = [];
    for (const input of inputs) {
      const entity = await this.create(input);
      entities.push(entity);
    }
    return entities;
  }

  async findById(transactionId: string): Promise<LedgerTransactionEntity | null> {
    const rows = await this.query<any>(
      `SELECT * FROM ${LEDGER_TABLE} WHERE transaction_id = $1`,
      [transactionId]
    );

    if (rows.length === 0) {
      return null;
    }

    return this.mapRowToEntity(rows[0]);
  }

  async findByAccount(
    accountNumber: number,
    dateRange?: DateRange
  ): Promise<LedgerTransactionEntity[]> {
    let sql = `SELECT * FROM ${LEDGER_TABLE} WHERE account_number = $1`;
    const params: any[] = [accountNumber];
    let paramIndex = 2;

    if (dateRange?.startDate) {
      sql += ` AND transaction_date >= $${paramIndex++}`;
      params.push(dateRange.startDate);
    }
    if (dateRange?.endDate) {
      sql += ` AND transaction_date <= $${paramIndex++}`;
      params.push(dateRange.endDate);
    }

    sql += ` ORDER BY transaction_date, created_at`;

    const rows = await this.query<any>(sql, params);
    return rows.map(row => this.mapRowToEntity(row));
  }

  async findByJournalId(journalId: string): Promise<LedgerTransactionEntity[]> {
    const rows = await this.query<any>(
      `SELECT * FROM ${LEDGER_TABLE}
       WHERE journal_id = $1
       ORDER BY transaction_date, created_at`,
      [journalId]
    );
    return rows.map(row => this.mapRowToEntity(row));
  }

  async findByDateRange(dateRange: DateRange): Promise<LedgerTransactionEntity[]> {
    let sql = `SELECT * FROM ${LEDGER_TABLE} WHERE 1=1`;
    const params: any[] = [];
    let paramIndex = 1;

    if (dateRange.startDate) {
      sql += ` AND transaction_date >= $${paramIndex++}`;
      params.push(dateRange.startDate);
    }
    if (dateRange.endDate) {
      sql += ` AND transaction_date <= $${paramIndex++}`;
      params.push(dateRange.endDate);
    }

    sql += ` ORDER BY transaction_date, created_at`;

    const rows = await this.query<any>(sql, params);
    return rows.map(row => this.mapRowToEntity(row));
  }

  async getCurrentBalance(accountNumber: number): Promise<number> {
    const rows = await this.query<{ running_balance: string }>(
      `SELECT running_balance FROM ${LEDGER_TABLE}
       WHERE account_number = $1
       ORDER BY transaction_date DESC, created_at DESC
       LIMIT 1`,
      [accountNumber]
    );

    if (rows.length === 0) {
      return 0;
    }

    return parseFloat(rows[0].running_balance);
  }

  async findByVoucherNumber(voucherNumber: string): Promise<LedgerTransactionEntity[]> {
    const rows = await this.query<any>(
      `SELECT * FROM ${LEDGER_TABLE}
       WHERE voucher_number = $1
       ORDER BY transaction_date, created_at`,
      [voucherNumber]
    );
    return rows.map(row => this.mapRowToEntity(row));
  }

  async markAsReversed(journalId: string, reversedByTransactionIds: string[]): Promise<void> {
    // Get transactions for this journal
    const transactions = await this.findByJournalId(journalId);

    for (const tx of transactions) {
      // Find corresponding reversal transaction (matching account number)
      const reversalId = reversedByTransactionIds.find(async id => {
        const reversal = await this.findById(id);
        return reversal && reversal.account_number === tx.account_number;
      });

      await this.query(
        `UPDATE ${LEDGER_TABLE}
         SET is_reversed = true, reversed_by_transaction = $1
         WHERE transaction_id = $2`,
        [reversalId ?? null, tx.transaction_id]
      );
    }
  }

  async getAccountActivity(
    accountNumber: number,
    startDate: Date,
    endDate: Date
  ): Promise<{
    opening_balance: number;
    period_debits: number;
    period_credits: number;
    closing_balance: number;
    transaction_count: number;
  }> {
    // Get opening balance (last balance before start date)
    const openingRows = await this.query<{ running_balance: string }>(
      `SELECT running_balance FROM ${LEDGER_TABLE}
       WHERE account_number = $1 AND transaction_date < $2
       ORDER BY transaction_date DESC, created_at DESC
       LIMIT 1`,
      [accountNumber, startDate]
    );
    const openingBalance = openingRows.length > 0 ? parseFloat(openingRows[0].running_balance) : 0;

    // Get period activity
    const activityRows = await this.query<{
      total_debits: string;
      total_credits: string;
      tx_count: string;
    }>(
      `SELECT
         COALESCE(SUM(debit_amount), 0) as total_debits,
         COALESCE(SUM(credit_amount), 0) as total_credits,
         COUNT(*) as tx_count
       FROM ${LEDGER_TABLE}
       WHERE account_number = $1
         AND transaction_date >= $2
         AND transaction_date <= $3`,
      [accountNumber, startDate, endDate]
    );

    const periodDebits = parseFloat(activityRows[0].total_debits);
    const periodCredits = parseFloat(activityRows[0].total_credits);
    const transactionCount = parseInt(activityRows[0].tx_count, 10);

    // Get closing balance
    const closingRows = await this.query<{ running_balance: string }>(
      `SELECT running_balance FROM ${LEDGER_TABLE}
       WHERE account_number = $1 AND transaction_date <= $2
       ORDER BY transaction_date DESC, created_at DESC
       LIMIT 1`,
      [accountNumber, endDate]
    );
    const closingBalance = closingRows.length > 0 ? parseFloat(closingRows[0].running_balance) : openingBalance;

    return {
      opening_balance: openingBalance,
      period_debits: periodDebits,
      period_credits: periodCredits,
      closing_balance: closingBalance,
      transaction_count: transactionCount,
    };
  }

  /**
   * Map database row to entity
   */
  private mapRowToEntity(row: any): LedgerTransactionEntity {
    return {
      transaction_id: row.transaction_id,
      journal_id: row.journal_id,
      voucher_number: row.voucher_number,
      account_number: row.account_number,
      transaction_date: row.transaction_date,
      description: row.description,
      reference: row.reference ?? undefined,
      debit_amount: parseFloat(row.debit_amount),
      credit_amount: parseFloat(row.credit_amount),
      running_balance: parseFloat(row.running_balance),
      cost_center: row.cost_center ?? undefined,
      project_code: row.project_code ?? undefined,
      vat_code: row.vat_code ?? undefined,
      vat_amount: row.vat_amount ? parseFloat(row.vat_amount) : undefined,
      currency: row.currency,
      exchange_rate: row.exchange_rate ? parseFloat(row.exchange_rate) : undefined,
      created_by: row.created_by,
      created_at: row.created_at,
      is_reversed: row.is_reversed,
      reversed_by_transaction: row.reversed_by_transaction ?? undefined,
    };
  }
}
