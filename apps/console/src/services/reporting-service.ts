import { ExpenseService } from './expense-service.js';
import { IncomeService } from './income-service.js';
import { 
  AccountType, 
  getAccountsByType, 
  getAccountByNumber,
  ChartOfAccount 
} from '@accounting/model';

export interface IncomeStatementData {
  period: string;
  revenue: AccountSummary[];
  expenses: AccountSummary[];
  total_revenue: number;
  total_expenses: number;
  net_income: number;
}

export interface BalanceSheetData {
  date: string;
  assets: AccountSummary[];
  liabilities: AccountSummary[];
  equity: AccountSummary[];
  total_assets: number;
  total_liabilities: number;
  total_equity: number;
}

export interface AccountSummary {
  account_number: number;
  account_name: string;
  balance: number;
}

export interface TrialBalanceData {
  date: string;
  accounts: TrialBalanceAccount[];
  total_debits: number;
  total_credits: number;
}

export interface TrialBalanceAccount {
  account_number: number;
  account_name: string;
  debit_balance: number;
  credit_balance: number;
}

export class ReportingService {
  constructor(
    private expenseService: ExpenseService,
    private incomeService?: IncomeService
  ) {}

  generateIncomeStatement(year: number, month?: number): IncomeStatementData {
    let startDate: Date;
    let endDate: Date;
    let period: string;

    if (month) {
      startDate = new Date(year, month - 1, 1);
      endDate = new Date(year, month, 0, 23, 59, 59, 999);
      period = `${year}-${month.toString().padStart(2, '0')}`;
    } else {
      startDate = new Date(year, 0, 1);
      endDate = new Date(year, 11, 31, 23, 59, 59, 999);
      period = year.toString();
    }

    const expenses = this.expenseService.getExpensesByDateRange(startDate, endDate);
    
    // Group expenses by account number
    const expensesByAccount = new Map<number, number>();
    for (const expense of expenses) {
      // Use Other External Costs as fallback if no account number provided
      const fallbackAccount = getAccountByNumber(6590); // Other External Costs
      const accountNumber = expense.account_number || (fallbackAccount?.account_number ?? 6590);
      const currentAmount = expensesByAccount.get(accountNumber) || 0;
      expensesByAccount.set(accountNumber, currentAmount + expense.sek_amount);
    }

    // Create expense summaries
    const expenseSummaries: AccountSummary[] = [];
    for (const [accountNumber, amount] of expensesByAccount) {
      const account = getAccountByNumber(accountNumber);
      if (account) {
        expenseSummaries.push({
          account_number: accountNumber,
          account_name: account.account_name,
          balance: amount
        });
      }
    }

    // Sort by account number
    expenseSummaries.sort((a, b) => a.account_number - b.account_number);

    const total_expenses = Array.from(expensesByAccount.values()).reduce((sum, amount) => sum + amount, 0);

    // Process revenue if income service is available
    let revenueSummaries: AccountSummary[] = [];
    let total_revenue = 0;

    if (this.incomeService) {
      const incomes = this.incomeService.getIncomesByDateRange(startDate, endDate);
      
      // Group income by account number
      const revenueByAccount = new Map<number, number>();
      for (const income of incomes) {
        // Use Sales of Goods - Sweden as fallback if no account number provided
        const fallbackAccount = getAccountByNumber(3001); // Sales of Goods - Sweden
        const accountNumber = income.account_number || (fallbackAccount?.account_number ?? 3001);
        const currentAmount = revenueByAccount.get(accountNumber) || 0;
        revenueByAccount.set(accountNumber, currentAmount + income.sek_amount);
      }

      // Create revenue summaries
      for (const [accountNumber, amount] of revenueByAccount) {
        const account = getAccountByNumber(accountNumber);
        if (account) {
          revenueSummaries.push({
            account_number: accountNumber,
            account_name: account.account_name,
            balance: amount
          });
        }
      }

      // Sort by account number
      revenueSummaries.sort((a, b) => a.account_number - b.account_number);
      total_revenue = Array.from(revenueByAccount.values()).reduce((sum, amount) => sum + amount, 0);
    }

    return {
      period,
      revenue: revenueSummaries,
      expenses: expenseSummaries,
      total_revenue,
      total_expenses,
      net_income: total_revenue - total_expenses
    };
  }

  generateTrialBalance(date: Date = new Date()): TrialBalanceData {
    const startOfYear = new Date(date.getFullYear(), 0, 1);
    const expenses = this.expenseService.getExpensesByDateRange(startOfYear, date);

    const accountBalances = new Map<number, { debit: number; credit: number }>();

    // Process expenses (debits)
    for (const expense of expenses) {
      const fallbackAccount = getAccountByNumber(6590); // Other External Costs
      const accountNumber = expense.account_number || (fallbackAccount?.account_number ?? 6590);
      if (!accountBalances.has(accountNumber)) {
        accountBalances.set(accountNumber, { debit: 0, credit: 0 });
      }
      accountBalances.get(accountNumber)!.debit += expense.sek_amount;
    }

    // Process income (credits) if income service is available
    if (this.incomeService) {
      const incomes = this.incomeService.getIncomesByDateRange(startOfYear, date);
      
      for (const income of incomes) {
        const fallbackAccount = getAccountByNumber(3001); // Sales of Goods - Sweden
        const accountNumber = income.account_number || (fallbackAccount?.account_number ?? 3001);
        if (!accountBalances.has(accountNumber)) {
          accountBalances.set(accountNumber, { debit: 0, credit: 0 });
        }
        accountBalances.get(accountNumber)!.credit += income.sek_amount;
      }
    }

    // Create trial balance accounts
    const accounts: TrialBalanceAccount[] = [];
    for (const [accountNumber, balances] of accountBalances) {
      const account = getAccountByNumber(accountNumber);
      if (account) {
        accounts.push({
          account_number: accountNumber,
          account_name: account.account_name,
          debit_balance: balances.debit,
          credit_balance: balances.credit
        });
      }
    }

    // Sort by account number
    accounts.sort((a, b) => a.account_number - b.account_number);

    const total_debits = accounts.reduce((sum, acc) => sum + acc.debit_balance, 0);
    const total_credits = accounts.reduce((sum, acc) => sum + acc.credit_balance, 0);

    return {
      date: date.toISOString().split('T')[0] || '',
      accounts,
      total_debits,
      total_credits
    };
  }

  formatIncomeStatement(data: IncomeStatementData): string {
    const lines = [
      `Income Statement for ${data.period}`,
      '='.repeat(40),
      '',
      'REVENUE:',
      '-'.repeat(20)
    ];

    if (data.revenue.length === 0) {
      lines.push('  No revenue recorded');
    } else {
      for (const item of data.revenue) {
        lines.push(`  ${item.account_number} ${item.account_name.padEnd(30)} ${item.balance.toFixed(2).padStart(12)} SEK`);
      }
    }

    lines.push('');
    lines.push(`Total Revenue: ${data.total_revenue.toFixed(2).padStart(25)} SEK`);
    lines.push('');
    lines.push('EXPENSES:');
    lines.push('-'.repeat(20));

    for (const item of data.expenses) {
      lines.push(`  ${item.account_number} ${item.account_name.padEnd(30)} ${item.balance.toFixed(2).padStart(12)} SEK`);
    }

    lines.push('');
    lines.push(`Total Expenses: ${data.total_expenses.toFixed(2).padStart(24)} SEK`);
    lines.push('');
    lines.push(`NET INCOME: ${data.net_income.toFixed(2).padStart(28)} SEK`);
    lines.push('='.repeat(40));

    return lines.join('\n');
  }

  formatTrialBalance(data: TrialBalanceData): string {
    const lines = [
      `Trial Balance as of ${data.date}`,
      '='.repeat(60),
      '',
      'Account'.padEnd(35) + 'Debit'.padStart(12) + 'Credit'.padStart(12),
      '-'.repeat(59)
    ];

    for (const account of data.accounts) {
      const accountName = `${account.account_number} ${account.account_name}`;
      const debitStr = account.debit_balance > 0 ? account.debit_balance.toFixed(2) : '';
      const creditStr = account.credit_balance > 0 ? account.credit_balance.toFixed(2) : '';
      
      lines.push(
        accountName.padEnd(35) + 
        debitStr.padStart(12) + 
        creditStr.padStart(12)
      );
    }

    lines.push('-'.repeat(59));
    lines.push(
      'TOTALS:'.padEnd(35) + 
      data.total_debits.toFixed(2).padStart(12) + 
      data.total_credits.toFixed(2).padStart(12)
    );
    lines.push('='.repeat(60));

    return lines.join('\n');
  }

  generateAccountList(): string {
    const lines = [
      'Chart of Accounts (Swedish BAS)',
      '================================',
      '',
      'Account'.padEnd(8) + 'Name'.padEnd(35) + 'Type',
      '-'.repeat(60)
    ];

    const accountsByType = {
      [AccountType.ASSETS]: 'Assets',
      [AccountType.LIABILITIES]: 'Liabilities', 
      [AccountType.EQUITY]: 'Equity',
      [AccountType.REVENUE]: 'Revenue',
      [AccountType.EXPENSES]: 'Expenses'
    };

    for (const [accountType, typeName] of Object.entries(accountsByType)) {
      const accounts = getAccountsByType(accountType as AccountType);
      
      if (accounts.length > 0) {
        lines.push('');
        lines.push(`${typeName.toUpperCase()}:`);
        
        for (const account of accounts) {
          lines.push(
            account.account_number.toString().padEnd(8) + 
            account.account_name.padEnd(35) + 
            account.account_type
          );
        }
      }
    }

    return lines.join('\n');
  }
}