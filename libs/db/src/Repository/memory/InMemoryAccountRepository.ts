/**
 * In-Memory Account Repository
 * Implements AccountRepository interface with Map-based storage
 * Used for testing and development without database
 */

import { AccountType } from '@accounting/types';
import type {
  AccountRepository,
  AccountEntity,
  AccountBalanceEntity,
  AccountBalanceUpdate,
  AccountCreateInput,
} from '../interfaces/AccountRepository.js';

/** Standard BAS chart of accounts for initialization */
const DEFAULT_CHART_OF_ACCOUNTS: AccountCreateInput[] = [
  // ASSETS (1000-1999)
  { account_number: 1010, account_name: 'Development Costs', account_type: AccountType.ASSETS },
  { account_number: 1020, account_name: 'Patents and Licenses', account_type: AccountType.ASSETS },
  { account_number: 1220, account_name: 'Equipment and Tools', account_type: AccountType.ASSETS },
  { account_number: 1510, account_name: 'Accounts Receivable', account_type: AccountType.ASSETS },
  { account_number: 1630, account_name: 'Tax Account', account_type: AccountType.ASSETS },
  { account_number: 1650, account_name: 'VAT Receivable', account_type: AccountType.ASSETS, vat_code: 'INPUT_VAT' },
  { account_number: 1910, account_name: 'Cash', account_type: AccountType.ASSETS },
  { account_number: 1930, account_name: 'Bank Account', account_type: AccountType.ASSETS },

  // EQUITY (2000-2099)
  { account_number: 2010, account_name: 'Share Capital', account_type: AccountType.EQUITY },
  { account_number: 2091, account_name: 'Retained Earnings', account_type: AccountType.EQUITY },
  { account_number: 2099, account_name: 'Current Year Result', account_type: AccountType.EQUITY },

  // LIABILITIES (2100-2999)
  { account_number: 2440, account_name: 'Accounts Payable', account_type: AccountType.LIABILITIES },
  { account_number: 2510, account_name: 'Short-term Bank Debt', account_type: AccountType.LIABILITIES },
  { account_number: 2610, account_name: 'Tax Liabilities', account_type: AccountType.LIABILITIES },
  { account_number: 2620, account_name: 'Payroll Tax', account_type: AccountType.LIABILITIES },
  { account_number: 2630, account_name: 'VAT Payable', account_type: AccountType.LIABILITIES, vat_code: 'OUTPUT_VAT' },

  // REVENUE (3000-3999)
  { account_number: 3001, account_name: 'Sales of Goods - Sweden', account_type: AccountType.REVENUE, vat_code: 'SE_25' },
  { account_number: 3002, account_name: 'Sales of Goods - EU', account_type: AccountType.REVENUE, vat_code: 'EU_VARIABLE' },
  { account_number: 3003, account_name: 'Sales of Goods - Export', account_type: AccountType.REVENUE, vat_code: 'EXPORT_0' },
  { account_number: 3051, account_name: 'Sales of Services - Sweden', account_type: AccountType.REVENUE, vat_code: 'SE_25' },
  { account_number: 3052, account_name: 'Sales of Services - EU', account_type: AccountType.REVENUE, vat_code: 'EU_VARIABLE' },

  // EXPENSES (4000-8999)
  { account_number: 4000, account_name: 'Purchase of Goods', account_type: AccountType.EXPENSES, vat_code: 'SE_25' },
  { account_number: 5410, account_name: 'Consumable Supplies', account_type: AccountType.EXPENSES, vat_code: 'SE_25' },
  { account_number: 6110, account_name: 'Office Supplies', account_type: AccountType.EXPENSES, vat_code: 'SE_25' },
  { account_number: 6212, account_name: 'Telephone', account_type: AccountType.EXPENSES, vat_code: 'SE_25' },
  { account_number: 6250, account_name: 'Travel Expenses', account_type: AccountType.EXPENSES, vat_code: 'SE_25' },
  { account_number: 6300, account_name: 'Equipment Purchases', account_type: AccountType.EXPENSES, vat_code: 'SE_25' },
  { account_number: 6330, account_name: 'Consulting Services', account_type: AccountType.EXPENSES, vat_code: 'SE_25' },
  { account_number: 6570, account_name: 'Bank Charges', account_type: AccountType.EXPENSES },
  { account_number: 6911, account_name: 'Rent', account_type: AccountType.EXPENSES, vat_code: 'SE_25' },
  { account_number: 7010, account_name: 'Employee Salaries', account_type: AccountType.EXPENSES },
  { account_number: 7510, account_name: 'Employer Contributions', account_type: AccountType.EXPENSES },
  { account_number: 8410, account_name: 'Interest Expenses', account_type: AccountType.EXPENSES },
  { account_number: 8910, account_name: 'Income Tax', account_type: AccountType.EXPENSES },
];

export class InMemoryAccountRepository implements AccountRepository {
  private accounts: Map<number, AccountEntity> = new Map();
  private balances: Map<number, AccountBalanceEntity> = new Map();

  constructor(initializeDefaults: boolean = true) {
    if (initializeDefaults) {
      this.initializeFromChartOfAccounts();
    }
  }

  /**
   * Initialize accounts from the standard chart of accounts
   */
  private initializeFromChartOfAccounts(): void {
    const now = new Date();

    for (const account of DEFAULT_CHART_OF_ACCOUNTS) {
      const entity: AccountEntity = {
        account_number: account.account_number,
        account_name: account.account_name,
        account_type: account.account_type,
        vat_code: account.vat_code,
        is_active: true,
        created_at: now,
      };
      this.accounts.set(account.account_number, entity);

      // Initialize balance
      const balance: AccountBalanceEntity = {
        account_number: account.account_number,
        current_balance: 0,
        ytd_debit_total: 0,
        ytd_credit_total: 0,
        opening_balance: 0,
        updated_at: now,
      };
      this.balances.set(account.account_number, balance);
    }
  }

  async findByNumber(accountNumber: number): Promise<AccountEntity | null> {
    return this.accounts.get(accountNumber) ?? null;
  }

  async findAll(): Promise<AccountEntity[]> {
    return Array.from(this.accounts.values())
      .sort((a, b) => a.account_number - b.account_number);
  }

  async findByType(accountType: AccountType): Promise<AccountEntity[]> {
    return Array.from(this.accounts.values())
      .filter(account => account.account_type === accountType)
      .sort((a, b) => a.account_number - b.account_number);
  }

  async findActive(): Promise<AccountEntity[]> {
    return Array.from(this.accounts.values())
      .filter(account => account.is_active)
      .sort((a, b) => a.account_number - b.account_number);
  }

  async create(input: AccountCreateInput): Promise<AccountEntity> {
    if (this.accounts.has(input.account_number)) {
      throw new Error(`Account ${input.account_number} already exists`);
    }

    const entity: AccountEntity = {
      account_number: input.account_number,
      account_name: input.account_name,
      account_type: input.account_type,
      account_group: input.account_group,
      vat_code: input.vat_code,
      is_active: input.is_active ?? true,
      created_at: new Date(),
    };

    this.accounts.set(input.account_number, entity);
    await this.initializeBalance(input.account_number);

    return entity;
  }

  async updateStatus(accountNumber: number, isActive: boolean): Promise<void> {
    const account = this.accounts.get(accountNumber);
    if (!account) {
      throw new Error(`Account ${accountNumber} not found`);
    }

    account.is_active = isActive;
  }

  async getBalance(accountNumber: number): Promise<AccountBalanceEntity | null> {
    return this.balances.get(accountNumber) ?? null;
  }

  async getAllBalances(): Promise<AccountBalanceEntity[]> {
    return Array.from(this.balances.values())
      .sort((a, b) => a.account_number - b.account_number);
  }

  async updateBalance(accountNumber: number, update: AccountBalanceUpdate): Promise<void> {
    const balance = this.balances.get(accountNumber);
    if (!balance) {
      throw new Error(`Account balance for ${accountNumber} not found`);
    }

    const account = this.accounts.get(accountNumber);
    if (!account) {
      throw new Error(`Account ${accountNumber} not found`);
    }

    const debit = update.debit_amount ?? 0;
    const credit = update.credit_amount ?? 0;

    // Determine normal balance side
    const normalBalance = this.getNormalBalance(account.account_type);

    // Update running balance based on normal balance
    let balanceChange: number;
    if (normalBalance === 'debit') {
      balanceChange = debit - credit;
    } else {
      balanceChange = credit - debit;
    }

    balance.current_balance += balanceChange;
    balance.ytd_debit_total += debit;
    balance.ytd_credit_total += credit;
    balance.last_transaction_date = update.transaction_date;
    balance.updated_at = new Date();
  }

  async initializeBalance(accountNumber: number, openingBalance: number = 0): Promise<void> {
    const balance: AccountBalanceEntity = {
      account_number: accountNumber,
      current_balance: openingBalance,
      ytd_debit_total: 0,
      ytd_credit_total: 0,
      opening_balance: openingBalance,
      updated_at: new Date(),
    };
    this.balances.set(accountNumber, balance);
  }

  async resetYtdTotals(accountNumber: number): Promise<void> {
    const balance = this.balances.get(accountNumber);
    if (!balance) {
      throw new Error(`Account balance for ${accountNumber} not found`);
    }

    balance.opening_balance = balance.current_balance;
    balance.ytd_debit_total = 0;
    balance.ytd_credit_total = 0;
    balance.updated_at = new Date();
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
