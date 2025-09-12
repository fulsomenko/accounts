// General Ledger and Account Balance tracking
export interface LedgerAccount {
  account_number: number;
  account_name: string;
  account_type: AccountType;
  parent_account?: number;
  is_active: boolean;
  requires_cost_center?: boolean;
  requires_project?: boolean;
  normal_balance: 'debit' | 'credit';     // Which side increases the account
  current_balance: number;                // Running balance
  ytd_debit_total: number;               // Year-to-date debit total
  ytd_credit_total: number;              // Year-to-date credit total
  opening_balance?: number;               // Beginning of year balance
  last_transaction_date?: Date;
  created_at: Date;
  updated_at: Date;
}

export interface LedgerTransaction {
  transaction_id: string;
  journal_id: string;                    // Reference to journal entry
  voucher_number: string;
  account_number: number;
  transaction_date: Date;
  description: string;
  reference?: string;
  debit_amount: number;
  credit_amount: number;
  running_balance: number;               // Balance after this transaction
  cost_center?: string;
  project_code?: string;
  vat_code?: string;
  vat_amount?: number;
  currency: string;
  exchange_rate?: number;
  created_by: string;
  created_at: Date;
  is_reversed?: boolean;
  reversed_by_transaction?: string;
}

// Import AccountType from existing file
import { AccountType } from './chart-of-accounts.js';

export interface TrialBalance {
  as_of_date: Date;
  accounts: TrialBalanceAccount[];
  total_debits: number;
  total_credits: number;
  is_balanced: boolean;                  // Must be true for valid books
  balance_difference: number;            // Must be 0 for valid books
  generated_at: Date;
  generated_by: string;
}

export interface TrialBalanceAccount {
  account_number: number;
  account_name: string;
  account_type: AccountType;
  debit_balance: number;
  credit_balance: number;
  net_balance: number;                   // Positive for normal balance, negative for opposite
  normal_balance: 'debit' | 'credit';
}

export interface BalanceSheet {
  as_of_date: Date;
  assets: BalanceSheetSection;
  liabilities: BalanceSheetSection;
  equity: BalanceSheetSection;
  total_assets: number;
  total_liabilities: number;
  total_equity: number;
  total_liabilities_equity: number;      // Must equal total_assets
  is_balanced: boolean;                  // Assets = Liabilities + Equity
  balance_difference: number;            // Must be 0
  generated_at: Date;
  generated_by: string;
}

export interface BalanceSheetSection {
  section_name: string;
  accounts: BalanceSheetAccount[];
  section_total: number;
}

export interface BalanceSheetAccount {
  account_number: number;
  account_name: string;
  balance: number;
  is_total_line?: boolean;               // For subtotal/total rows
  indent_level?: number;                 // For hierarchical display
}

export interface IncomeStatement {
  period_start: Date;
  period_end: Date;
  revenue: IncomeStatementSection;
  expenses: IncomeStatementSection;
  total_revenue: number;
  total_expenses: number;
  net_income: number;                    // Revenue - Expenses
  generated_at: Date;
  generated_by: string;
}

export interface IncomeStatementSection {
  section_name: string;
  accounts: IncomeStatementAccount[];
  section_total: number;
}

export interface IncomeStatementAccount {
  account_number: number;
  account_name: string;
  amount: number;
  is_total_line?: boolean;
  indent_level?: number;
}

// Account Balance inquiry
export interface AccountBalance {
  account_number: number;
  account_name: string;
  current_balance: number;
  normal_balance: 'debit' | 'credit';
  ytd_debit_total: number;
  ytd_credit_total: number;
  last_transaction_date?: Date;
  as_of_date: Date;
}

// Detailed account activity
export interface AccountActivity {
  account_number: number;
  account_name: string;
  period_start: Date;
  period_end: Date;
  opening_balance: number;
  transactions: LedgerTransaction[];
  closing_balance: number;
  period_debits: number;
  period_credits: number;
  generated_at: Date;
}