// Ledger Service - Account Balance Management and Posting
import {
  LedgerAccount,
  LedgerTransaction,
  TrialBalance,
  TrialBalanceAccount,
  BalanceSheet,
  BalanceSheetAccount,
  IncomeStatement,
  IncomeStatementAccount,
  AccountBalance,
  AccountActivity
} from '../types/ledger.js';
import { 
  AccountType,
  CHART_OF_ACCOUNTS,
  ChartOfAccount
} from '../types/chart-of-accounts.js';
import {
  JournalEntry,
  JournalEntryLine,
  JournalEntryStatus
} from '../types/journal-entry.js';

// Generate UUID without crypto dependency
function randomUUID(): string {
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function(c) {
    const r = Math.random() * 16 | 0;
    const v = c == 'x' ? r : (r & 0x3 | 0x8);
    return v.toString(16);
  });
}

export class LedgerService {
  private accounts: Map<number, LedgerAccount> = new Map();
  private transactions: Map<string, LedgerTransaction> = new Map();

  constructor() {
    this.initializeAccounts();
  }

  /**
   * Initialize all BAS accounts with zero balances
   */
  private initializeAccounts(): void {
    const now = new Date();
    
    CHART_OF_ACCOUNTS.forEach((account: ChartOfAccount) => {
      const normalBalance = this.determineNormalBalance(account.account_type);
      
      const ledgerAccount: LedgerAccount = {
        account_number: account.account_number,
        account_name: account.account_name,
        account_type: account.account_type,
        is_active: account.is_active,
        normal_balance: normalBalance,
        current_balance: 0,
        ytd_debit_total: 0,
        ytd_credit_total: 0,
        created_at: now,
        updated_at: now
      };

      this.accounts.set(account.account_number, ledgerAccount);
    });
  }

  /**
   * Determine normal balance side for account type
   */
  private determineNormalBalance(accountType: AccountType): 'debit' | 'credit' {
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

  /**
   * Post a journal entry to the ledger
   */
  async postJournalEntry(journalEntry: JournalEntry, userId: string = 'ledger-service'): Promise<void> {
    if (journalEntry.status !== JournalEntryStatus.POSTED) {
      throw new Error(`Cannot post journal entry with status: ${journalEntry.status}`);
    }

    // Basic validation - journal entry should already be validated
    if (journalEntry.lines.length < 2) {
      throw new Error('Journal entry must have at least 2 lines');
    }

    // Post each line to the appropriate ledger account
    for (const line of journalEntry.lines) {
      await this.postTransactionLine(journalEntry, line, userId);
    }
  }

  /**
   * Post a single journal entry line to the ledger
   */
  private async postTransactionLine(
    journalEntry: JournalEntry, 
    line: JournalEntryLine, 
    userId: string
  ): Promise<void> {
    const account = this.accounts.get(line.account_number);
    if (!account) {
      throw new Error(`Account not found: ${line.account_number}`);
    }

    // Calculate new running balance
    const debitAmount = line.debit_amount || 0;
    const creditAmount = line.credit_amount || 0;
    
    let balanceChange = 0;
    if (account.normal_balance === 'debit') {
      balanceChange = debitAmount - creditAmount;
    } else {
      balanceChange = creditAmount - debitAmount;
    }

    const newBalance = account.current_balance + balanceChange;

    // Create ledger transaction
    const transaction: LedgerTransaction = {
      transaction_id: randomUUID(),
      journal_id: journalEntry.journal_id,
      voucher_number: journalEntry.voucher_number,
      account_number: line.account_number,
      transaction_date: journalEntry.entry_date,
      description: line.description,
      debit_amount: debitAmount,
      credit_amount: creditAmount,
      running_balance: newBalance,
      currency: line.currency,
      created_by: userId,
      created_at: new Date()
    };

    // Add optional properties only if they exist
    if (journalEntry.reference) transaction.reference = journalEntry.reference;
    if (line.cost_center) transaction.cost_center = line.cost_center;
    if (line.project_code) transaction.project_code = line.project_code;
    if (line.vat_code) transaction.vat_code = line.vat_code;
    if (line.vat_amount) transaction.vat_amount = line.vat_amount;
    if (line.exchange_rate) transaction.exchange_rate = line.exchange_rate;

    // Update account balances
    const updatedAccount: LedgerAccount = {
      ...account,
      current_balance: newBalance,
      ytd_debit_total: account.ytd_debit_total + debitAmount,
      ytd_credit_total: account.ytd_credit_total + creditAmount,
      last_transaction_date: journalEntry.entry_date,
      updated_at: new Date()
    };

    // Store transaction and update account
    this.transactions.set(transaction.transaction_id, transaction);
    this.accounts.set(line.account_number, updatedAccount);
  }

  /**
   * Get account balance for a specific account
   */
  getAccountBalance(accountNumber: number, asOfDate?: Date): AccountBalance | null {
    const account = this.accounts.get(accountNumber);
    if (!account) return null;

    // If no date specified, return current balance
    if (!asOfDate) {
      const balance: AccountBalance = {
        account_number: account.account_number,
        account_name: account.account_name,
        current_balance: account.current_balance,
        normal_balance: account.normal_balance,
        ytd_debit_total: account.ytd_debit_total,
        ytd_credit_total: account.ytd_credit_total,
        as_of_date: new Date()
      };
      
      if (account.last_transaction_date) {
        balance.last_transaction_date = account.last_transaction_date;
      }
      
      return balance;
    }

    // Calculate historical balance as of specific date
    const transactions = this.getAccountTransactions(accountNumber, undefined, asOfDate);
    let balance = account.opening_balance || 0;
    let debitTotal = 0;
    let creditTotal = 0;
    let lastTransactionDate: Date | undefined;

    for (const transaction of transactions) {
      debitTotal += transaction.debit_amount;
      creditTotal += transaction.credit_amount;
      
      if (account.normal_balance === 'debit') {
        balance += transaction.debit_amount - transaction.credit_amount;
      } else {
        balance += transaction.credit_amount - transaction.debit_amount;
      }
      
      if (!lastTransactionDate || transaction.transaction_date > lastTransactionDate) {
        lastTransactionDate = transaction.transaction_date;
      }
    }

    const accountBalance: AccountBalance = {
      account_number: account.account_number,
      account_name: account.account_name,
      current_balance: balance,
      normal_balance: account.normal_balance,
      ytd_debit_total: debitTotal,
      ytd_credit_total: creditTotal,
      as_of_date: asOfDate
    };
    
    if (lastTransactionDate) {
      accountBalance.last_transaction_date = lastTransactionDate;
    }
    
    return accountBalance;
  }

  /**
   * Get all transactions for a specific account
   */
  getAccountTransactions(
    accountNumber: number, 
    startDate?: Date, 
    endDate?: Date
  ): LedgerTransaction[] {
    const transactions = Array.from(this.transactions.values())
      .filter(t => t.account_number === accountNumber);

    if (startDate || endDate) {
      return transactions.filter(t => {
        const transactionDate = new Date(t.transaction_date);
        const afterStart = !startDate || transactionDate >= startDate;
        const beforeEnd = !endDate || transactionDate <= endDate;
        return afterStart && beforeEnd;
      }).sort((a, b) => new Date(a.transaction_date).getTime() - new Date(b.transaction_date).getTime());
    }

    return transactions.sort((a, b) => new Date(a.transaction_date).getTime() - new Date(b.transaction_date).getTime());
  }

  /**
   * Generate account activity report
   */
  getAccountActivity(
    accountNumber: number,
    periodStart: Date,
    periodEnd: Date
  ): AccountActivity | null {
    const account = this.accounts.get(accountNumber);
    if (!account) return null;

    const openingBalance = this.getAccountBalance(accountNumber, periodStart);
    const closingBalance = this.getAccountBalance(accountNumber, periodEnd);
    const transactions = this.getAccountTransactions(accountNumber, periodStart, periodEnd);

    const periodDebits = transactions.reduce((sum, t) => sum + t.debit_amount, 0);
    const periodCredits = transactions.reduce((sum, t) => sum + t.credit_amount, 0);

    return {
      account_number: account.account_number,
      account_name: account.account_name,
      period_start: periodStart,
      period_end: periodEnd,
      opening_balance: openingBalance?.current_balance || 0,
      transactions,
      closing_balance: closingBalance?.current_balance || 0,
      period_debits: periodDebits,
      period_credits: periodCredits,
      generated_at: new Date()
    };
  }

  /**
   * Generate trial balance
   */
  generateTrialBalance(asOfDate: Date = new Date(), userId: string = 'ledger-service'): TrialBalance {
    const trialBalanceAccounts: TrialBalanceAccount[] = [];
    let totalDebits = 0;
    let totalCredits = 0;

    // Get all accounts with balances
    for (const account of this.accounts.values()) {
      const balance = this.getAccountBalance(account.account_number, asOfDate);
      if (!balance || (balance.current_balance === 0 && balance.ytd_debit_total === 0 && balance.ytd_credit_total === 0)) {
        continue; // Skip accounts with no activity
      }

      const debitBalance = balance.normal_balance === 'debit' && balance.current_balance > 0 ? balance.current_balance : 0;
      const creditBalance = balance.normal_balance === 'credit' && balance.current_balance > 0 ? balance.current_balance : 0;

      trialBalanceAccounts.push({
        account_number: account.account_number,
        account_name: account.account_name,
        account_type: account.account_type,
        debit_balance: debitBalance,
        credit_balance: creditBalance,
        net_balance: balance.current_balance,
        normal_balance: account.normal_balance
      });

      totalDebits += debitBalance;
      totalCredits += creditBalance;
    }

    // Sort by account number
    trialBalanceAccounts.sort((a, b) => a.account_number - b.account_number);

    const balanceDifference = Math.abs(totalDebits - totalCredits);

    return {
      as_of_date: asOfDate,
      accounts: trialBalanceAccounts,
      total_debits: totalDebits,
      total_credits: totalCredits,
      is_balanced: balanceDifference < 0.01, // Allow for rounding
      balance_difference: balanceDifference,
      generated_at: new Date(),
      generated_by: userId
    };
  }

  /**
   * Generate balance sheet
   */
  generateBalanceSheet(asOfDate: Date = new Date(), userId: string = 'ledger-service'): BalanceSheet {
    const assetAccounts: BalanceSheetAccount[] = [];
    const liabilityAccounts: BalanceSheetAccount[] = [];
    const equityAccounts: BalanceSheetAccount[] = [];

    let totalAssets = 0;
    let totalLiabilities = 0;
    let totalEquity = 0;
    
    // Calculate net income from revenue and expense accounts for equity
    let totalRevenue = 0;
    let totalExpenses = 0;

    // Categorize accounts by type
    for (const account of this.accounts.values()) {
      const balance = this.getAccountBalance(account.account_number, asOfDate);
      if (!balance) continue;

      // Handle revenue and expense accounts for net income calculation
      if (account.account_type === AccountType.REVENUE) {
        // Revenue accounts have credit balances, so add to total revenue
        totalRevenue += Math.abs(balance.current_balance);
        continue; // Don't include revenue accounts directly in balance sheet
      }
      
      if (account.account_type === AccountType.EXPENSES) {
        // Expense accounts have debit balances, so add to total expenses  
        totalExpenses += Math.abs(balance.current_balance);
        continue; // Don't include expense accounts directly in balance sheet
      }

      // Skip zero balance accounts for assets, liabilities, and equity
      if (balance.current_balance === 0) continue;

      const balanceSheetAccount: BalanceSheetAccount = {
        account_number: account.account_number,
        account_name: account.account_name,
        balance: balance.current_balance
      };

      switch (account.account_type) {
        case AccountType.ASSETS:
          assetAccounts.push(balanceSheetAccount);
          totalAssets += balance.current_balance;
          break;
        case AccountType.LIABILITIES:
          liabilityAccounts.push(balanceSheetAccount);
          totalLiabilities += balance.current_balance;
          break;
        case AccountType.EQUITY:
          equityAccounts.push(balanceSheetAccount);
          totalEquity += balance.current_balance;
          break;
      }
    }

    // Calculate net income and add it as "Current Year Result" in equity
    const netIncome = totalRevenue - totalExpenses;
    if (netIncome !== 0) {
      equityAccounts.push({
        account_number: 2099,
        account_name: 'Current Year Result',
        balance: netIncome
      });
      totalEquity += netIncome;
    }

    // Sort by account number
    assetAccounts.sort((a, b) => a.account_number - b.account_number);
    liabilityAccounts.sort((a, b) => a.account_number - b.account_number);
    equityAccounts.sort((a, b) => a.account_number - b.account_number);

    const totalLiabilitiesEquity = totalLiabilities + totalEquity;
    const balanceDifference = Math.abs(totalAssets - totalLiabilitiesEquity);

    return {
      as_of_date: asOfDate,
      assets: {
        section_name: 'Assets',
        accounts: assetAccounts,
        section_total: totalAssets
      },
      liabilities: {
        section_name: 'Liabilities',
        accounts: liabilityAccounts,
        section_total: totalLiabilities
      },
      equity: {
        section_name: 'Equity',
        accounts: equityAccounts,
        section_total: totalEquity
      },
      total_assets: totalAssets,
      total_liabilities: totalLiabilities,
      total_equity: totalEquity,
      total_liabilities_equity: totalLiabilitiesEquity,
      is_balanced: balanceDifference < 0.01,
      balance_difference: balanceDifference,
      generated_at: new Date(),
      generated_by: userId
    };
  }

  /**
   * Generate income statement
   */
  generateIncomeStatement(
    periodStart: Date,
    periodEnd: Date,
    userId: string = 'ledger-service'
  ): IncomeStatement {
    const revenueAccounts: IncomeStatementAccount[] = [];
    const expenseAccounts: IncomeStatementAccount[] = [];

    let totalRevenue = 0;
    let totalExpenses = 0;

    // Get all revenue and expense accounts with activity in period
    for (const account of this.accounts.values()) {
      const activity = this.getAccountActivity(account.account_number, periodStart, periodEnd);
      if (!activity || (activity.period_debits === 0 && activity.period_credits === 0)) continue;

      // Calculate period activity
      let periodAmount = 0;
      if (account.account_type === AccountType.REVENUE) {
        periodAmount = activity.period_credits - activity.period_debits; // Revenue increases with credits
      } else if (account.account_type === AccountType.EXPENSES) {
        periodAmount = activity.period_debits - activity.period_credits; // Expenses increase with debits
      } else {
        continue; // Skip non-P&L accounts
      }

      if (periodAmount === 0) continue;

      const incomeStatementAccount: IncomeStatementAccount = {
        account_number: account.account_number,
        account_name: account.account_name,
        amount: periodAmount
      };

      if (account.account_type === AccountType.REVENUE) {
        revenueAccounts.push(incomeStatementAccount);
        totalRevenue += periodAmount;
      } else if (account.account_type === AccountType.EXPENSES) {
        expenseAccounts.push(incomeStatementAccount);
        totalExpenses += periodAmount;
      }
    }

    // Sort by account number
    revenueAccounts.sort((a, b) => a.account_number - b.account_number);
    expenseAccounts.sort((a, b) => a.account_number - b.account_number);

    const netIncome = totalRevenue - totalExpenses;

    return {
      period_start: periodStart,
      period_end: periodEnd,
      revenue: {
        section_name: 'Revenue',
        accounts: revenueAccounts,
        section_total: totalRevenue
      },
      expenses: {
        section_name: 'Expenses',
        accounts: expenseAccounts,
        section_total: totalExpenses
      },
      total_revenue: totalRevenue,
      total_expenses: totalExpenses,
      net_income: netIncome,
      generated_at: new Date(),
      generated_by: userId
    };
  }

  /**
   * Get all accounts
   */
  getAllAccounts(): LedgerAccount[] {
    return Array.from(this.accounts.values())
      .sort((a, b) => a.account_number - b.account_number);
  }

  /**
   * Get accounts by type
   */
  getAccountsByType(accountType: AccountType): LedgerAccount[] {
    return Array.from(this.accounts.values())
      .filter(account => account.account_type === accountType)
      .sort((a, b) => a.account_number - b.account_number);
  }

  /**
   * Get all ledger transactions
   */
  getAllTransactions(): LedgerTransaction[] {
    return Array.from(this.transactions.values())
      .sort((a, b) => new Date(a.transaction_date).getTime() - new Date(b.transaction_date).getTime());
  }

}

// Export singleton instance
export const ledgerService = new LedgerService();
