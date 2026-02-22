/**
 * Report Commands
 * Business-friendly commands for generating financial reports
 */

import { CLICommand, CLI_CATEGORIES, COMMON_PARAMETERS, ParsedCLIArgs } from '../types/cli-command.js';
import { LedgerService } from '@accounting/model';
import { VatReportingService } from '../services/vat-reporting.js';
import { ReportingService } from '../services/reporting-service.js';
import { ExpenseService } from '../services/expense-service.js';
import { IncomeService } from '../services/income-service.js';

export class ReportCommands {
  constructor(
    private ledgerService: LedgerService,
    private vatReportingService: VatReportingService,
    private reportingService: ReportingService,
    private expenseService: ExpenseService,
    private incomeService: IncomeService
  ) {}

  /**
   * Generate Trial Balance
   */
  trialBalance(): CLICommand {
    return {
      name: 'trial-balance',
      description: 'Generate trial balance to verify accounting accuracy',
      category: CLI_CATEGORIES.REPORTS,
      parameters: [
        {
          ...COMMON_PARAMETERS.DATE,
          name: 'as-of-date',
          description: 'Date for trial balance (default: today)',
          default: new Date().toISOString().split('T')[0]
        }
      ],
      examples: [
        'npm run dev trial-balance',
        'npm run dev trial-balance --as-of-date 2025-01-31'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          const asOfDate = new Date(args['as-of-date'] + 'T00:00:00');
          const trialBalance = this.ledgerService.generateTrialBalance(asOfDate);

          console.log('📊 TRIAL BALANCE');
          console.log('='.repeat(70));
          console.log(`As of: ${asOfDate.toLocaleDateString()}`);
          console.log('');

          console.log('Account'.padEnd(45) + 'Debit'.padStart(12) + 'Credit'.padStart(12));
          console.log('-'.repeat(70));

          trialBalance.accounts.forEach(account => {
            const debitStr = account.debit_balance > 0 ? account.debit_balance.toFixed(2) : '';
            const creditStr = account.credit_balance > 0 ? account.credit_balance.toFixed(2) : '';
            const accountName = `${account.account_number} - ${account.account_name}`.padEnd(45);
            console.log(`${accountName} ${debitStr.padStart(12)} ${creditStr.padStart(12)}`);
          });

          console.log('-'.repeat(70));
          console.log(`TOTALS`.padEnd(45) + 
            trialBalance.total_debits.toFixed(2).padStart(12) +
            trialBalance.total_credits.toFixed(2).padStart(12));
          console.log('');
          console.log(`Status: ${trialBalance.is_balanced ? '✅ BALANCED' : '❌ UNBALANCED'}`);
          if (!trialBalance.is_balanced) {
            console.log(`⚠️ Difference: ${trialBalance.balance_difference.toFixed(2)} SEK`);
          }
          
        } catch (error) {
          console.error('❌ Error generating trial balance:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Generate Balance Sheet
   */
  balanceSheet(): CLICommand {
    return {
      name: 'balance-sheet',
      description: 'Generate balance sheet showing financial position',
      category: CLI_CATEGORIES.REPORTS,
      parameters: [
        {
          ...COMMON_PARAMETERS.DATE,
          name: 'as-of-date',
          description: 'Date for balance sheet (default: today)',
          default: new Date().toISOString().split('T')[0]
        }
      ],
      examples: [
        'npm run dev balance-sheet',
        'npm run dev balance-sheet --as-of-date 2025-12-31'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          const asOfDate = new Date(args['as-of-date'] + 'T00:00:00');
          const balanceSheet = this.ledgerService.generateBalanceSheet(asOfDate);

          console.log('💰 BALANCE SHEET');
          console.log('='.repeat(55));
          console.log(`As of: ${asOfDate.toLocaleDateString()}`);
          console.log('');

          // Assets
          console.log('ASSETS');
          console.log('-'.repeat(35));
          balanceSheet.assets.accounts.forEach(account => {
            console.log(`${account.account_number} - ${account.account_name}`.padEnd(40) + 
              account.balance.toFixed(2).padStart(12));
          });
          console.log('-'.repeat(52));
          console.log(`Total Assets`.padEnd(40) + balanceSheet.total_assets.toFixed(2).padStart(12));
          console.log('');

          // Liabilities
          console.log('LIABILITIES');
          console.log('-'.repeat(35));
          balanceSheet.liabilities.accounts.forEach(account => {
            console.log(`${account.account_number} - ${account.account_name}`.padEnd(40) + 
              account.balance.toFixed(2).padStart(12));
          });
          console.log('-'.repeat(52));
          console.log(`Total Liabilities`.padEnd(40) + balanceSheet.total_liabilities.toFixed(2).padStart(12));
          console.log('');

          // Equity
          console.log('EQUITY');
          console.log('-'.repeat(35));
          balanceSheet.equity.accounts.forEach(account => {
            console.log(`${account.account_number} - ${account.account_name}`.padEnd(40) + 
              account.balance.toFixed(2).padStart(12));
          });
          console.log('-'.repeat(52));
          console.log(`Total Equity`.padEnd(40) + balanceSheet.total_equity.toFixed(2).padStart(12));
          console.log('='.repeat(52));
          console.log(`Total Liabilities & Equity`.padEnd(40) + 
            balanceSheet.total_liabilities_equity.toFixed(2).padStart(12));
          console.log('');
          console.log(`Status: ${balanceSheet.is_balanced ? '✅ BALANCED' : '❌ UNBALANCED'}`);
          if (!balanceSheet.is_balanced) {
            console.log(`⚠️ Difference: ${balanceSheet.balance_difference.toFixed(2)} SEK`);
          }
          
        } catch (error) {
          console.error('❌ Error generating balance sheet:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Generate Income Statement
   */
  incomeStatement(): CLICommand {
    return {
      name: 'income-statement',
      description: 'Generate income statement for a period',
      category: CLI_CATEGORIES.REPORTS,
      parameters: [
        {
          name: 'start-date',
          description: 'Period start date (YYYY-MM-DD)',
          required: false,
          type: 'date',
          default: () => new Date(new Date().getFullYear(), 0, 1).toISOString().split('T')[0]
        },
        {
          name: 'end-date', 
          description: 'Period end date (YYYY-MM-DD)',
          required: false,
          type: 'date',
          default: () => new Date().toISOString().split('T')[0]
        },
        COMMON_PARAMETERS.YEAR,
        COMMON_PARAMETERS.MONTH
      ],
      examples: [
        'npm run dev income-statement',
        'npm run dev income-statement --year 2025 --month 1',
        'npm run dev income-statement --start-date 2025-01-01 --end-date 2025-03-31'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          let startDate: Date;
          let endDate: Date;

          // Use specific dates if provided, otherwise use year/month
          if (args['start-date'] && args['end-date']) {
            startDate = new Date(args['start-date'] + 'T00:00:00');
            endDate = new Date(args['end-date'] + 'T23:59:59');
          } else {
            const year = args.year || new Date().getFullYear();
            const month = args.month || new Date().getMonth() + 1;
            startDate = new Date(year, month - 1, 1);
            endDate = new Date(year, month, 0, 23, 59, 59, 999);
          }

          const incomeStatement = this.ledgerService.generateIncomeStatement(startDate, endDate);

          console.log('📈 INCOME STATEMENT');
          console.log('='.repeat(55));
          console.log(`Period: ${startDate.toLocaleDateString()} - ${endDate.toLocaleDateString()}`);
          console.log('');

          // Revenue
          console.log('REVENUE');
          console.log('-'.repeat(35));
          incomeStatement.revenue.accounts.forEach(account => {
            console.log(`${account.account_number} - ${account.account_name}`.padEnd(40) + 
              account.amount.toFixed(2).padStart(12));
          });
          console.log('-'.repeat(52));
          console.log(`Total Revenue`.padEnd(40) + incomeStatement.total_revenue.toFixed(2).padStart(12));
          console.log('');

          // Expenses
          console.log('EXPENSES');
          console.log('-'.repeat(35));
          incomeStatement.expenses.accounts.forEach(account => {
            console.log(`${account.account_number} - ${account.account_name}`.padEnd(40) + 
              account.amount.toFixed(2).padStart(12));
          });
          console.log('-'.repeat(52));
          console.log(`Total Expenses`.padEnd(40) + incomeStatement.total_expenses.toFixed(2).padStart(12));
          console.log('='.repeat(52));
          
          const netIncomeLabel = incomeStatement.net_income >= 0 ? 'NET INCOME' : 'NET LOSS';
          console.log(`${netIncomeLabel}`.padEnd(40) + incomeStatement.net_income.toFixed(2).padStart(12));
          
        } catch (error) {
          console.error('❌ Error generating income statement:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Generate VAT Report
   */
  vatReport(): CLICommand {
    return {
      name: 'vat-report',
      description: 'Generate VAT report for tax filing',
      category: CLI_CATEGORIES.REPORTS,
      parameters: [
        COMMON_PARAMETERS.YEAR,
        COMMON_PARAMETERS.MONTH
      ],
      examples: [
        'npm run dev vat-report',
        'npm run dev vat-report --year 2025 --month 1'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          const year = args.year || new Date().getFullYear();
          const month = args.month || new Date().getMonth() + 1;

          if (month < 1 || month > 12) {
            console.error('❌ Month must be between 1 and 12');
            return;
          }

          const vatReport = this.vatReportingService.generateMonthlyVatReport(year, month);
          console.log(this.vatReportingService.formatVatReport(vatReport));
          
        } catch (error) {
          console.error('❌ Error generating VAT report:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Generate Monthly Summary
   */
  monthlySummary(): CLICommand {
    return {
      name: 'monthly-summary',
      description: 'Generate monthly business summary',
      category: CLI_CATEGORIES.REPORTS,
      parameters: [
        COMMON_PARAMETERS.YEAR,
        COMMON_PARAMETERS.MONTH
      ],
      examples: [
        'npm run dev monthly-summary',
        'npm run dev monthly-summary --year 2025 --month 1'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          const year = args.year || new Date().getFullYear();
          const month = args.month || new Date().getMonth() + 1;

          if (month < 1 || month > 12) {
            console.error('❌ Month must be between 1 and 12');
            return;
          }

          // Get both expense and income summaries
          const expenseSummary = this.expenseService.generateMonthlySummary(year, month);
          
          console.log(`📋 MONTHLY BUSINESS SUMMARY`);
          console.log('='.repeat(50));
          console.log(`Period: ${year}-${month.toString().padStart(2, '0')}`);
          console.log('');
          
          console.log('💸 EXPENSES:');
          console.log(`Total Expenses: ${expenseSummary.total_expenses.toFixed(2)} SEK`);
          console.log(`Total VAT: ${expenseSummary.total_vat.toFixed(2)} SEK`);
          console.log(`Number of Transactions: ${expenseSummary.expense_count}`);
          console.log('');
          console.log('By Category:');
          console.log('-'.repeat(30));
          
          for (const [category, amount] of Object.entries(expenseSummary.by_category)) {
            console.log(`  ${category.padEnd(20)}: ${(amount as number).toFixed(2)} SEK`);
          }
          
        } catch (error) {
          console.error('❌ Error generating monthly summary:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Get all report commands
   */
  getAllCommands(): CLICommand[] {
    return [
      this.trialBalance(),
      this.balanceSheet(),
      this.incomeStatement(),
      this.vatReport(),
      this.monthlySummary()
    ];
  }
}