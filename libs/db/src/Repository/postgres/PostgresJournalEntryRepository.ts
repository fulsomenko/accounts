/**
 * PostgreSQL Journal Entry Repository
 * Implements JournalEntryRepository interface with PostgreSQL storage
 */

import type { PoolClient } from 'pg';
import { JournalEntryStatus } from '@accounting/types';
import type { Database } from '../../Database/Database.js';
import type {
  JournalEntryRepository,
  JournalEntryEntity,
  JournalEntryLineEntity,
  JournalEntryCreateInput,
  JournalEntryUpdateInput,
  JournalEntryFilters,
} from '../interfaces/JournalEntryRepository.js';

// Generate UUID without crypto dependency
function randomUUID(): string {
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function (c) {
    const r = (Math.random() * 16) | 0;
    const v = c == 'x' ? r : (r & 0x3) | 0x8;
    return v.toString(16);
  });
}

/** Database row for transactions table */
interface TransactionRow {
  transaction_id: number;
  transaction_date: Date;
  description: string;
  voucher_number: string;
  reference: string | null;
  status: string;
  created_by: string;
  created_at: Date;
  modified_by: string | null;
  modified_at: Date | null;
  is_reversed: boolean;
  reversed_by_transaction_id: number | null;
}

/** Database row for transaction_lines table */
interface TransactionLineRow {
  line_id: number;
  transaction_id: number;
  account_number: number;
  description: string | null;
  debit_amount: string;
  credit_amount: string;
  vat_amount: string;
  cost_center: string | null;
  project_code: string | null;
  currency: string;
  exchange_rate: string;
  line_order: number;
}

export class PostgresJournalEntryRepository implements JournalEntryRepository {
  constructor(
    private db: Database,
    private client?: PoolClient
  ) {}

  /**
   * Create a copy of this repository using a specific client (for transactions)
   */
  withClient(client: PoolClient): PostgresJournalEntryRepository {
    return new PostgresJournalEntryRepository(this.db, client);
  }

  private async query<T>(sql: string, params?: any[]): Promise<T[]> {
    if (this.client) {
      const result = await this.client.query(sql, params);
      return result.rows;
    }
    return this.db.query<T>(sql, params);
  }

  async create(input: JournalEntryCreateInput): Promise<JournalEntryEntity> {
    const journalId = randomUUID();
    const voucherNumber = await this.generateVoucherNumber();

    // Insert main transaction record
    const txRows = await this.query<TransactionRow>(
      `INSERT INTO transactions (transaction_date, description, voucher_number, reference, status, created_by)
       VALUES ($1, $2, $3, $4, $5, $6)
       RETURNING *`,
      [
        input.entry_date,
        input.description,
        voucherNumber,
        input.reference ?? null,
        JournalEntryStatus.DRAFT,
        input.created_by,
      ]
    );

    const transactionId = txRows[0].transaction_id;

    // Insert lines
    const lines: JournalEntryLineEntity[] = [];
    for (let i = 0; i < input.lines.length; i++) {
      const line = input.lines[i];
      const lineId = randomUUID();

      await this.query(
        `INSERT INTO transaction_lines
         (transaction_id, account_number, description, debit_amount, credit_amount,
          vat_amount, cost_center, project_code, currency, exchange_rate, line_order)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)`,
        [
          transactionId,
          line.account_number,
          line.description,
          line.debit_amount ?? 0,
          line.credit_amount ?? 0,
          line.vat_amount ?? 0,
          line.cost_center ?? null,
          line.project_code ?? null,
          line.currency ?? 'SEK',
          line.exchange_rate ?? 1.0,
          i + 1,
        ]
      );

      lines.push({
        line_id: lineId,
        journal_id: journalId,
        account_number: line.account_number,
        account_name: line.account_name,
        debit_amount: line.debit_amount ?? 0,
        credit_amount: line.credit_amount ?? 0,
        description: line.description,
        cost_center: line.cost_center,
        project_code: line.project_code,
        vat_code: line.vat_code,
        vat_amount: line.vat_amount,
        currency: line.currency ?? 'SEK',
        exchange_rate: line.exchange_rate,
        line_order: i + 1,
      });
    }

    const totalAmount = lines.reduce((sum, l) => sum + l.debit_amount, 0);

    return {
      journal_id: journalId,
      voucher_number: voucherNumber,
      entry_date: input.entry_date,
      description: input.description,
      reference: input.reference,
      created_by: input.created_by,
      created_at: txRows[0].created_at,
      status: JournalEntryStatus.DRAFT,
      lines,
      total_amount: totalAmount,
    };
  }

  async findById(journalId: string): Promise<JournalEntryEntity | null> {
    // For simplicity, we use voucher_number as the lookup since journal_id is our UUID
    // In a real system, we'd have a separate column for the UUID
    return this.findByVoucherNumber(journalId);
  }

  async findByVoucherNumber(voucherNumber: string): Promise<JournalEntryEntity | null> {
    const txRows = await this.query<TransactionRow>(
      `SELECT * FROM transactions WHERE voucher_number = $1`,
      [voucherNumber]
    );

    if (txRows.length === 0) {
      return null;
    }

    const tx = txRows[0];
    const lineRows = await this.query<TransactionLineRow>(
      `SELECT tl.*, a.account_name
       FROM transaction_lines tl
       JOIN accounts a ON tl.account_number = a.account_number
       WHERE tl.transaction_id = $1
       ORDER BY tl.line_order`,
      [tx.transaction_id]
    );

    const lines: JournalEntryLineEntity[] = lineRows.map((row: any) => ({
      line_id: String(row.line_id),
      journal_id: tx.voucher_number,
      account_number: row.account_number,
      account_name: row.account_name,
      debit_amount: parseFloat(row.debit_amount),
      credit_amount: parseFloat(row.credit_amount),
      description: row.description ?? '',
      cost_center: row.cost_center ?? undefined,
      project_code: row.project_code ?? undefined,
      vat_amount: row.vat_amount ? parseFloat(row.vat_amount) : undefined,
      currency: row.currency,
      exchange_rate: row.exchange_rate ? parseFloat(row.exchange_rate) : undefined,
      line_order: row.line_order,
    }));

    const totalAmount = lines.reduce((sum, l) => sum + l.debit_amount, 0);

    return {
      journal_id: tx.voucher_number,
      voucher_number: tx.voucher_number,
      entry_date: tx.transaction_date,
      description: tx.description,
      reference: tx.reference ?? undefined,
      created_by: tx.created_by,
      created_at: tx.created_at,
      modified_by: tx.modified_by ?? undefined,
      modified_at: tx.modified_at ?? undefined,
      is_reversed: tx.is_reversed,
      reversed_by: tx.reversed_by_transaction_id
        ? String(tx.reversed_by_transaction_id)
        : undefined,
      status: tx.status as JournalEntryStatus,
      lines,
      total_amount: totalAmount,
    };
  }

  async findAll(filters?: JournalEntryFilters): Promise<JournalEntryEntity[]> {
    let sql = `SELECT * FROM transactions WHERE 1=1`;
    const params: any[] = [];
    let paramIndex = 1;

    if (filters?.status) {
      sql += ` AND status = $${paramIndex++}`;
      params.push(filters.status);
    }
    if (filters?.dateFrom) {
      sql += ` AND transaction_date >= $${paramIndex++}`;
      params.push(filters.dateFrom);
    }
    if (filters?.dateTo) {
      sql += ` AND transaction_date <= $${paramIndex++}`;
      params.push(filters.dateTo);
    }
    if (filters?.createdBy) {
      sql += ` AND created_by = $${paramIndex++}`;
      params.push(filters.createdBy);
    }

    sql += ` ORDER BY created_at DESC`;

    const txRows = await this.query<TransactionRow>(sql, params);

    const entries: JournalEntryEntity[] = [];
    for (const tx of txRows) {
      const entry = await this.findByVoucherNumber(tx.voucher_number);
      if (entry) {
        entries.push(entry);
      }
    }

    return entries;
  }

  async update(journalId: string, input: JournalEntryUpdateInput): Promise<JournalEntryEntity> {
    const existing = await this.findByVoucherNumber(journalId);
    if (!existing) {
      throw new Error(`Journal entry not found: ${journalId}`);
    }

    if (existing.status !== JournalEntryStatus.DRAFT) {
      throw new Error(`Cannot update journal entry in ${existing.status} status`);
    }

    // Get transaction_id from voucher_number
    const txRows = await this.query<{ transaction_id: number }>(
      `SELECT transaction_id FROM transactions WHERE voucher_number = $1`,
      [journalId]
    );
    const transactionId = txRows[0].transaction_id;

    // Update main transaction
    await this.query(
      `UPDATE transactions
       SET description = COALESCE($1, description),
           reference = $2,
           modified_by = $3,
           modified_at = CURRENT_TIMESTAMP
       WHERE transaction_id = $4`,
      [
        input.description,
        input.reference !== undefined ? input.reference : existing.reference,
        input.modified_by,
        transactionId,
      ]
    );

    // Update lines if provided
    if (input.lines) {
      // Delete existing lines
      await this.query(`DELETE FROM transaction_lines WHERE transaction_id = $1`, [transactionId]);

      // Insert new lines
      for (let i = 0; i < input.lines.length; i++) {
        const line = input.lines[i];
        await this.query(
          `INSERT INTO transaction_lines
           (transaction_id, account_number, description, debit_amount, credit_amount,
            vat_amount, cost_center, project_code, currency, exchange_rate, line_order)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)`,
          [
            transactionId,
            line.account_number,
            line.description,
            line.debit_amount ?? 0,
            line.credit_amount ?? 0,
            line.vat_amount ?? 0,
            line.cost_center ?? null,
            line.project_code ?? null,
            line.currency ?? 'SEK',
            line.exchange_rate ?? 1.0,
            i + 1,
          ]
        );
      }
    }

    return (await this.findByVoucherNumber(journalId))!;
  }

  async updateStatus(journalId: string, status: JournalEntryStatus, userId: string): Promise<void> {
    await this.query(
      `UPDATE transactions
       SET status = $1, modified_by = $2, modified_at = CURRENT_TIMESTAMP
       WHERE voucher_number = $3`,
      [status, userId, journalId]
    );
  }

  async markAsReversed(
    journalId: string,
    reversedByJournalId: string,
    userId: string
  ): Promise<void> {
    // Get the transaction_id of the reversing entry
    const reversalRows = await this.query<{ transaction_id: number }>(
      `SELECT transaction_id FROM transactions WHERE voucher_number = $1`,
      [reversedByJournalId]
    );
    const reversalId = reversalRows.length > 0 ? reversalRows[0].transaction_id : null;

    await this.query(
      `UPDATE transactions
       SET status = $1, is_reversed = true, reversed_by_transaction_id = $2,
           modified_by = $3, modified_at = CURRENT_TIMESTAMP
       WHERE voucher_number = $4`,
      [JournalEntryStatus.REVERSED, reversalId, userId, journalId]
    );
  }

  async generateVoucherNumber(): Promise<string> {
    const year = new Date().getFullYear();

    // Get the max voucher number for this year
    const rows = await this.query<{ max_num: string | null }>(
      `SELECT MAX(voucher_number) as max_num
       FROM transactions
       WHERE voucher_number LIKE $1`,
      [`${year}-%`]
    );

    let nextNum = 1;
    if (rows[0]?.max_num) {
      const parts = rows[0].max_num.split('-');
      if (parts.length === 2) {
        nextNum = parseInt(parts[1], 10) + 1;
      }
    }

    return `${year}-${nextNum.toString().padStart(6, '0')}`;
  }

  async countByStatus(status: JournalEntryStatus): Promise<number> {
    const rows = await this.query<{ count: string }>(
      `SELECT COUNT(*) as count FROM transactions WHERE status = $1`,
      [status]
    );
    return parseInt(rows[0].count, 10);
  }

  async getTotalPostedAmount(): Promise<number> {
    const rows = await this.query<{ total: string | null }>(
      `SELECT COALESCE(SUM(tl.debit_amount), 0) as total
       FROM transactions t
       JOIN transaction_lines tl ON t.transaction_id = tl.transaction_id
       WHERE t.status = $1`,
      [JournalEntryStatus.POSTED]
    );
    return parseFloat(rows[0].total ?? '0');
  }
}
