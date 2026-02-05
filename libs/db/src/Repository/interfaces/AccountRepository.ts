/**
 * Account Repository Interface
 * Abstracts account data access for pluggable storage
 */

import { AccountType } from '@accounting/types';

/** Account entity as stored */
export interface AccountEntity {
  account_number: number;
  account_name: string;
  account_type: AccountType;
  account_group?: string;
  vat_code?: string;
  is_active: boolean;
  created_at: Date;
}

/** Account balance tracking */
export interface AccountBalanceEntity {
  account_number: number;
  current_balance: number;
  ytd_debit_total: number;
  ytd_credit_total: number;
  opening_balance: number;
  last_transaction_date?: Date;
  updated_at: Date;
}

/** Account balance update input */
export interface AccountBalanceUpdate {
  debit_amount?: number;
  credit_amount?: number;
  transaction_date: Date;
}

/** Account creation input */
export interface AccountCreateInput {
  account_number: number;
  account_name: string;
  account_type: AccountType;
  account_group?: string;
  vat_code?: string;
  is_active?: boolean;
}

/**
 * Account Repository Interface
 * Focused interface for account operations only (Interface Segregation)
 */
export interface AccountRepository {
  /** Get account by number */
  findByNumber(accountNumber: number): Promise<AccountEntity | null>;

  /** Get all accounts */
  findAll(): Promise<AccountEntity[]>;

  /** Get accounts by type */
  findByType(accountType: AccountType): Promise<AccountEntity[]>;

  /** Get active accounts only */
  findActive(): Promise<AccountEntity[]>;

  /** Create a new account */
  create(input: AccountCreateInput): Promise<AccountEntity>;

  /** Update account status */
  updateStatus(accountNumber: number, isActive: boolean): Promise<void>;

  /** Get account balance */
  getBalance(accountNumber: number): Promise<AccountBalanceEntity | null>;

  /** Get all account balances */
  getAllBalances(): Promise<AccountBalanceEntity[]>;

  /** Update account balance after transaction */
  updateBalance(accountNumber: number, update: AccountBalanceUpdate): Promise<void>;

  /** Initialize balance for new account */
  initializeBalance(accountNumber: number, openingBalance?: number): Promise<void>;

  /** Reset year-to-date totals (for year-end closing) */
  resetYtdTotals(accountNumber: number): Promise<void>;
}
