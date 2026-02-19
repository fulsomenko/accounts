/**
 * Fiscal Year Service
 * Handles fiscal year management and year-end closing workflow
 * Implements Swedish accounting requirements for annual closing
 */

import {
  FiscalYear,
  FiscalYearCreateInput,
  FiscalYearCloseResult,
  ClosingEntryInfo,
  ClosingSummary,
  AccountClosingBalance,
  CLOSING_ACCOUNTS,
  REVENUE_ACCOUNT_RANGE,
  EXPENSE_ACCOUNT_RANGES
} from '../types/fiscal-year.js';
import { JournalEntryService, journalEntryService } from './journal-entry-service.js';
import { LedgerService, ledgerService as singletonLedgerService } from './ledger-service.js';
import { JournalEntry, JournalEntryCreateInput } from '../types/journal-entry.js';
import { FiscalYearError } from '../../compliance/errors/ComplianceErrors.js';

// Generate UUID without crypto dependency
function randomUUID(): string {
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function(c) {
    const r = Math.random() * 16 | 0;
    const v = c == 'x' ? r : (r & 0x3 | 0x8);
    return v.toString(16);
  });
}

export class FiscalYearService {
  private fiscalYears: Map<string, FiscalYear> = new Map();
  private journalService: JournalEntryService;
  private ledgerService: LedgerService;

  constructor(journalSvc?: JournalEntryService, ledgerSvc?: LedgerService) {
    this.journalService = journalSvc ?? journalEntryService;
    this.ledgerService = ledgerSvc ?? singletonLedgerService;
  }

  /**
   * Create a new fiscal year
   */
  async createFiscalYear(input: FiscalYearCreateInput): Promise<FiscalYear> {
    // Validate dates
    if (input.endDate <= input.startDate) {
      throw new FiscalYearError(
        'new',
        'create',
        'End date must be after start date'
      );
    }

    // Check for overlapping fiscal years
    for (const existing of this.fiscalYears.values()) {
      if (this.dateRangesOverlap(
        input.startDate,
        input.endDate,
        existing.startDate,
        existing.endDate
      )) {
        throw new FiscalYearError(
          existing.id,
          'create',
          `Overlaps with existing fiscal year ${existing.yearDesignation}`
        );
      }
    }

    const id = randomUUID();
    const yearDesignation = input.yearDesignation || this.generateYearDesignation(input.startDate, input.endDate);

    const fiscalYear: FiscalYear = {
      id,
      startDate: input.startDate,
      endDate: input.endDate,
      status: 'open',
      yearDesignation,
      createdAt: new Date()
    };

    // Only set companyId if provided
    if (input.companyId) {
      fiscalYear.companyId = input.companyId;
    }

    this.fiscalYears.set(id, fiscalYear);
    return fiscalYear;
  }

  /**
   * Get a fiscal year by ID
   */
  async getFiscalYear(id: string): Promise<FiscalYear | null> {
    return this.fiscalYears.get(id) || null;
  }

  /**
   * Get all fiscal years
   */
  async getAllFiscalYears(): Promise<FiscalYear[]> {
    return Array.from(this.fiscalYears.values())
      .sort((a, b) => b.startDate.getTime() - a.startDate.getTime());
  }

  /**
   * Get the fiscal year containing a specific date
   */
  async getFiscalYearForDate(date: Date): Promise<FiscalYear | null> {
    for (const fy of this.fiscalYears.values()) {
      if (date >= fy.startDate && date <= fy.endDate) {
        return fy;
      }
    }
    return null;
  }

  /**
   * Get open fiscal years
   */
  async getOpenFiscalYears(): Promise<FiscalYear[]> {
    return Array.from(this.fiscalYears.values())
      .filter(fy => fy.status === 'open')
      .sort((a, b) => a.startDate.getTime() - b.startDate.getTime());
  }

  /**
   * Generate closing entries for a fiscal year
   * This zeros out revenue and expense accounts
   */
  async generateClosingEntries(fiscalYearId: string): Promise<JournalEntry[]> {
    const fiscalYear = await this.getFiscalYear(fiscalYearId);
    if (!fiscalYear) {
      throw new FiscalYearError(fiscalYearId, 'generateClosingEntries', 'Fiscal year not found');
    }

    if (fiscalYear.status !== 'open') {
      throw new FiscalYearError(
        fiscalYearId,
        'generateClosingEntries',
        `Cannot generate closing entries for fiscal year with status: ${fiscalYear.status}`
      );
    }

    const closingEntries: JournalEntry[] = [];
    const closingBalances = await this.getAccountClosingBalances(fiscalYear);

    // Create closing entry for revenue accounts (debit revenue, credit current year result)
    const revenueBalances = closingBalances.filter(b => b.accountType === 'revenue' && b.balance !== 0);
    if (revenueBalances.length > 0) {
      const revenueClosingEntry = await this.createRevenueClosingEntry(
        revenueBalances,
        fiscalYear.endDate,
        fiscalYear.yearDesignation
      );
      closingEntries.push(revenueClosingEntry);
    }

    // Create closing entry for expense accounts (credit expenses, debit current year result)
    const expenseBalances = closingBalances.filter(b => b.accountType === 'expense' && b.balance !== 0);
    if (expenseBalances.length > 0) {
      const expenseClosingEntry = await this.createExpenseClosingEntry(
        expenseBalances,
        fiscalYear.endDate,
        fiscalYear.yearDesignation
      );
      closingEntries.push(expenseClosingEntry);
    }

    return closingEntries;
  }

  /**
   * Transfer result to retained earnings (account 2091)
   * This moves the balance from Current Year Result (2099) to Retained Earnings (2091)
   */
  async transferResultToRetainedEarnings(
    fiscalYearId: string,
    userId: string
  ): Promise<JournalEntry> {
    const fiscalYear = await this.getFiscalYear(fiscalYearId);
    if (!fiscalYear) {
      throw new FiscalYearError(fiscalYearId, 'transferResult', 'Fiscal year not found');
    }

    // Get the current year result balance
    const currentYearResultBalance = this.ledgerService.getAccountBalance(
      CLOSING_ACCOUNTS.CURRENT_YEAR_RESULT,
      fiscalYear.endDate
    );

    if (!currentYearResultBalance || currentYearResultBalance.current_balance === 0) {
      throw new FiscalYearError(
        fiscalYearId,
        'transferResult',
        'No balance in Current Year Result account to transfer'
      );
    }

    const resultAmount = currentYearResultBalance.current_balance;
    const isProfit = resultAmount > 0;

    // Create the result transfer entry
    const transferInput: JournalEntryCreateInput = {
      entry_date: fiscalYear.endDate,
      description: `Result transfer for fiscal year ${fiscalYear.yearDesignation}`,
      reference: `RESULT-${fiscalYear.yearDesignation}`,
      created_by: userId,
      lines: []
    };

    if (isProfit) {
      // Profit: Debit 2099 (Current Year Result), Credit 2091 (Retained Earnings)
      transferInput.lines.push({
        account_number: CLOSING_ACCOUNTS.CURRENT_YEAR_RESULT,
        debit_amount: resultAmount,
        description: `Close profit for ${fiscalYear.yearDesignation}`
      });
      transferInput.lines.push({
        account_number: CLOSING_ACCOUNTS.RETAINED_EARNINGS,
        credit_amount: resultAmount,
        description: `Transfer profit to retained earnings for ${fiscalYear.yearDesignation}`
      });
    } else {
      // Loss: Credit 2099 (Current Year Result), Debit 2091 (Retained Earnings)
      const lossAmount = Math.abs(resultAmount);
      transferInput.lines.push({
        account_number: CLOSING_ACCOUNTS.RETAINED_EARNINGS,
        debit_amount: lossAmount,
        description: `Transfer loss from ${fiscalYear.yearDesignation}`
      });
      transferInput.lines.push({
        account_number: CLOSING_ACCOUNTS.CURRENT_YEAR_RESULT,
        credit_amount: lossAmount,
        description: `Close loss for ${fiscalYear.yearDesignation}`
      });
    }

    const journalEntry = await this.journalService.createJournalEntry(transferInput);
    const postedEntry = await this.journalService.postJournalEntry(journalEntry.journal_id, userId);
    await this.ledgerService.postJournalEntry(postedEntry, userId);

    return postedEntry;
  }

  /**
   * Close a fiscal year
   * This orchestrates the complete year-end closing workflow
   */
  async closeFiscalYear(id: string, closedBy: string): Promise<FiscalYearCloseResult> {
    const fiscalYear = await this.getFiscalYear(id);
    if (!fiscalYear) {
      throw new FiscalYearError(id, 'close', 'Fiscal year not found');
    }

    if (fiscalYear.status !== 'open') {
      throw new FiscalYearError(
        id,
        'close',
        `Cannot close fiscal year with status: ${fiscalYear.status}`
      );
    }

    const warnings: string[] = [];

    // 1. Validate trial balance
    const trialBalance = this.ledgerService.generateTrialBalance(fiscalYear.endDate, closedBy);
    if (!trialBalance.is_balanced) {
      throw new FiscalYearError(
        id,
        'close',
        `Trial balance is not balanced. Difference: ${trialBalance.balance_difference.toFixed(2)} SEK`
      );
    }

    // 2. Update status to 'closing'
    fiscalYear.status = 'closing';
    fiscalYear.modifiedAt = new Date();
    this.fiscalYears.set(id, fiscalYear);

    // 3. Generate and post closing entries
    const closingEntries: ClosingEntryInfo[] = [];
    const generatedClosingEntries = await this.generateClosingEntries(id);

    for (const entry of generatedClosingEntries) {
      // Post each closing entry
      const postedEntry = await this.journalService.postJournalEntry(entry.journal_id, closedBy);
      await this.ledgerService.postJournalEntry(postedEntry, closedBy);

      closingEntries.push({
        journalId: postedEntry.journal_id,
        voucherNumber: postedEntry.voucher_number,
        description: postedEntry.description,
        amount: postedEntry.total_amount
      });
    }

    // 4. Transfer result to retained earnings
    let resultTransferEntry: ClosingEntryInfo | undefined;
    try {
      const transferEntry = await this.transferResultToRetainedEarnings(id, closedBy);
      resultTransferEntry = {
        journalId: transferEntry.journal_id,
        voucherNumber: transferEntry.voucher_number,
        description: transferEntry.description,
        amount: transferEntry.total_amount
      };
    } catch (error) {
      // If no result to transfer (zero balance), add a warning
      if (error instanceof FiscalYearError && error.message.includes('No balance')) {
        warnings.push('No result to transfer to retained earnings (zero balance)');
      } else {
        throw error;
      }
    }

    // 5. Calculate closing summary
    const incomeStatement = this.ledgerService.generateIncomeStatement(
      fiscalYear.startDate,
      fiscalYear.endDate,
      closedBy
    );

    const summary: ClosingSummary = {
      totalRevenue: incomeStatement.total_revenue,
      totalExpenses: incomeStatement.total_expenses,
      netResult: incomeStatement.net_income,
      closingEntriesCount: closingEntries.length + (resultTransferEntry ? 1 : 0),
      closedAt: new Date(),
      closedBy
    };

    // 6. Update fiscal year status to 'closed'
    fiscalYear.status = 'closed';
    fiscalYear.closedAt = new Date();
    fiscalYear.closedBy = closedBy;
    fiscalYear.modifiedAt = new Date();
    this.fiscalYears.set(id, fiscalYear);

    const result: FiscalYearCloseResult = {
      fiscalYear,
      closingEntries,
      summary,
      warnings
    };

    if (resultTransferEntry) {
      result.resultTransferEntry = resultTransferEntry;
    }

    return result;
  }

  /**
   * Get account closing balances for revenue and expense accounts
   */
  private async getAccountClosingBalances(fiscalYear: FiscalYear): Promise<AccountClosingBalance[]> {
    const balances: AccountClosingBalance[] = [];

    // Get all ledger accounts
    const allAccounts = this.ledgerService.getAllAccounts();

    for (const account of allAccounts) {
      const accountNumber = account.account_number;

      // Check if it's a revenue account (3xxx)
      if (accountNumber >= REVENUE_ACCOUNT_RANGE.START && accountNumber <= REVENUE_ACCOUNT_RANGE.END) {
        const balance = this.ledgerService.getAccountBalance(accountNumber, fiscalYear.endDate);
        if (balance && balance.current_balance !== 0) {
          balances.push({
            accountNumber,
            accountName: account.account_name,
            accountType: 'revenue',
            balance: balance.current_balance
          });
        }
      }

      // Check if it's an expense account (4xxx-8xxx)
      for (const range of EXPENSE_ACCOUNT_RANGES) {
        if (accountNumber >= range.START && accountNumber <= range.END) {
          const balance = this.ledgerService.getAccountBalance(accountNumber, fiscalYear.endDate);
          if (balance && balance.current_balance !== 0) {
            balances.push({
              accountNumber,
              accountName: account.account_name,
              accountType: 'expense',
              balance: balance.current_balance
            });
          }
          break;
        }
      }
    }

    return balances;
  }

  /**
   * Create closing entry for revenue accounts
   */
  private async createRevenueClosingEntry(
    revenueBalances: AccountClosingBalance[],
    closingDate: Date,
    yearDesignation: string
  ): Promise<JournalEntry> {
    const lines: JournalEntryCreateInput['lines'] = [];
    let totalRevenue = 0;

    // Debit each revenue account to zero it out
    for (const balance of revenueBalances) {
      lines.push({
        account_number: balance.accountNumber,
        debit_amount: balance.balance,
        description: `Close ${balance.accountName} for ${yearDesignation}`
      });
      totalRevenue += balance.balance;
    }

    // Credit Current Year Result
    lines.push({
      account_number: CLOSING_ACCOUNTS.CURRENT_YEAR_RESULT,
      credit_amount: totalRevenue,
      description: `Revenue closing for ${yearDesignation}`
    });

    const input: JournalEntryCreateInput = {
      entry_date: closingDate,
      description: `Revenue closing entries for fiscal year ${yearDesignation}`,
      reference: `CLOSE-REV-${yearDesignation}`,
      created_by: 'fiscal-year-service',
      lines
    };

    return this.journalService.createJournalEntry(input);
  }

  /**
   * Create closing entry for expense accounts
   */
  private async createExpenseClosingEntry(
    expenseBalances: AccountClosingBalance[],
    closingDate: Date,
    yearDesignation: string
  ): Promise<JournalEntry> {
    const lines: JournalEntryCreateInput['lines'] = [];
    let totalExpenses = 0;

    // Credit each expense account to zero it out
    for (const balance of expenseBalances) {
      lines.push({
        account_number: balance.accountNumber,
        credit_amount: balance.balance,
        description: `Close ${balance.accountName} for ${yearDesignation}`
      });
      totalExpenses += balance.balance;
    }

    // Debit Current Year Result
    lines.push({
      account_number: CLOSING_ACCOUNTS.CURRENT_YEAR_RESULT,
      debit_amount: totalExpenses,
      description: `Expense closing for ${yearDesignation}`
    });

    const input: JournalEntryCreateInput = {
      entry_date: closingDate,
      description: `Expense closing entries for fiscal year ${yearDesignation}`,
      reference: `CLOSE-EXP-${yearDesignation}`,
      created_by: 'fiscal-year-service',
      lines
    };

    return this.journalService.createJournalEntry(input);
  }

  /**
   * Generate year designation from dates
   */
  private generateYearDesignation(startDate: Date, endDate: Date): string {
    const startYear = startDate.getFullYear();
    const endYear = endDate.getFullYear();

    if (startYear === endYear) {
      return startYear.toString();
    }

    // Split fiscal year (e.g., "2024/2025")
    return `${startYear}/${endYear}`;
  }

  /**
   * Check if two date ranges overlap
   */
  private dateRangesOverlap(
    start1: Date,
    end1: Date,
    start2: Date,
    end2: Date
  ): boolean {
    return start1 <= end2 && start2 <= end1;
  }
}

// Export singleton instance
export const fiscalYearService = new FiscalYearService();
