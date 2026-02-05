/**
 * PostgreSQL Account Repository
 * Implements AccountRepository interface with PostgreSQL storage
 */

import type { PoolClient } from 'pg';
import { AccountType } from '@accounting/types';
import type { Database } from '../../Database/Database.js';
import type {
  AccountRepository,
  AccountEntity,
  AccountBalanceEntity,
  AccountBalanceUpdate,
  AccountCreateInput,
} from '../interfaces/AccountRepository.js';

export class PostgresAccountRepository implements AccountRepository {
  constructor(
    private db: Database,
    private client?: PoolClient
  ) {}

  /**
   * Create a copy of this repository using a specific client (for transactions)
   */
  withClient(client: PoolClient): PostgresAccountRepository {
    return new PostgresAccountRepository(this.db, client);
  }

  private async query<T>(sql: string, params?: any[]): Promise<T[]> {
    if (this.client) {
      const result = await this.client.query(sql, params);
      return result.rows;
    }
    return this.db.query<T>(sql, params);
  }

  async findByNumber(accountNumber: number): Promise<AccountEntity | null> {
    const rows = await this.query<AccountEntity>(
      `SELECT account_number, account_name, account_type, account_group, vat_code, is_active, created_at
       FROM accounts
       WHERE account_number = $1`,
      [accountNumber]
    );
    return rows[0] ?? null;
  }

  async findAll(): Promise<AccountEntity[]> {
    return this.query<AccountEntity>(
      `SELECT account_number, account_name, account_type, account_group, vat_code, is_active, created_at
       FROM accounts
       ORDER BY account_number`
    );
  }

  async findByType(accountType: AccountType): Promise<AccountEntity[]> {
    return this.query<AccountEntity>(
      `SELECT account_number, account_name, account_type, account_group, vat_code, is_active, created_at
       FROM accounts
       WHERE account_type = $1
       ORDER BY account_number`,
      [accountType]
    );
  }

  async findActive(): Promise<AccountEntity[]> {
    return this.query<AccountEntity>(
      `SELECT account_number, account_name, account_type, account_group, vat_code, is_active, created_at
       FROM accounts
       WHERE is_active = true
       ORDER BY account_number`
    );
  }

  async create(input: AccountCreateInput): Promise<AccountEntity> {
    const rows = await this.query<AccountEntity>(
      `INSERT INTO accounts (account_number, account_name, account_type, account_group, vat_code, is_active)
       VALUES ($1, $2, $3, $4, $5, $6)
       RETURNING account_number, account_name, account_type, account_group, vat_code, is_active, created_at`,
      [
        input.account_number,
        input.account_name,
        input.account_type,
        input.account_group,
        input.vat_code,
        input.is_active ?? true,
      ]
    );

    // Initialize balance for new account
    await this.initializeBalance(input.account_number);

    return rows[0];
  }

  async updateStatus(accountNumber: number, isActive: boolean): Promise<void> {
    await this.query(
      `UPDATE accounts SET is_active = $1 WHERE account_number = $2`,
      [isActive, accountNumber]
    );
  }

  async getBalance(accountNumber: number): Promise<AccountBalanceEntity | null> {
    const rows = await this.query<AccountBalanceEntity>(
      `SELECT account_number, current_balance, ytd_debit_total, ytd_credit_total,
              opening_balance, last_transaction_date, updated_at
       FROM account_balances
       WHERE account_number = $1`,
      [accountNumber]
    );
    return rows[0] ?? null;
  }

  async getAllBalances(): Promise<AccountBalanceEntity[]> {
    return this.query<AccountBalanceEntity>(
      `SELECT account_number, current_balance, ytd_debit_total, ytd_credit_total,
              opening_balance, last_transaction_date, updated_at
       FROM account_balances
       ORDER BY account_number`
    );
  }

  async updateBalance(accountNumber: number, update: AccountBalanceUpdate): Promise<void> {
    // Get account type to determine normal balance
    const account = await this.findByNumber(accountNumber);
    if (!account) {
      throw new Error(`Account ${accountNumber} not found`);
    }

    const debit = update.debit_amount ?? 0;
    const credit = update.credit_amount ?? 0;

    // Determine balance change based on account type
    const normalBalance = this.getNormalBalance(account.account_type);
    const balanceChange = normalBalance === 'debit' ? debit - credit : credit - debit;

    await this.query(
      `UPDATE account_balances
       SET current_balance = current_balance + $1,
           ytd_debit_total = ytd_debit_total + $2,
           ytd_credit_total = ytd_credit_total + $3,
           last_transaction_date = $4,
           updated_at = CURRENT_TIMESTAMP
       WHERE account_number = $5`,
      [balanceChange, debit, credit, update.transaction_date, accountNumber]
    );
  }

  async initializeBalance(accountNumber: number, openingBalance: number = 0): Promise<void> {
    await this.query(
      `INSERT INTO account_balances (account_number, current_balance, ytd_debit_total, ytd_credit_total, opening_balance, updated_at)
       VALUES ($1, $2, 0, 0, $2, CURRENT_TIMESTAMP)
       ON CONFLICT (account_number) DO NOTHING`,
      [accountNumber, openingBalance]
    );
  }

  async resetYtdTotals(accountNumber: number): Promise<void> {
    await this.query(
      `UPDATE account_balances
       SET opening_balance = current_balance,
           ytd_debit_total = 0,
           ytd_credit_total = 0,
           updated_at = CURRENT_TIMESTAMP
       WHERE account_number = $1`,
      [accountNumber]
    );
  }

  /**
   * Determine normal balance side for account type
   */
  private getNormalBalance(accountType: AccountType): 'debit' | 'credit' {
    switch (accountType) {
      case AccountType.ASSETS:
      case AccountType.EXPENSES:
        return 'debit';
      case AccountType.LIABILITIES:
      case AccountType.EQUITY:
      case AccountType.REVENUE:
        return 'credit';
      default:
        return 'debit';
    }
  }
}
