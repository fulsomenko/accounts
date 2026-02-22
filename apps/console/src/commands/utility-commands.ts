/**
 * Utility Commands
 * Commands for system utilities, exports, and advanced operations
 */

import { CLICommand, CLI_CATEGORIES, COMMON_PARAMETERS, ParsedCLIArgs } from '../types/cli-command.js';
import { JournalEntryService, LedgerService, SIEServiceFactory, SIEVersion, SIEEncoding } from '@accounting/model';
import { ExpenseService } from '../services/expense-service.js';
import { IncomeService } from '../services/income-service.js';
import * as fs from 'fs';
import * as path from 'path';

export class UtilityCommands {
  constructor(
    private journalService: JournalEntryService,
    private ledgerService: LedgerService,
    private expenseService: ExpenseService,
    private incomeService: IncomeService
  ) {}

  /**
   * SIE Export Command
   */
  sieExport(): CLICommand {
    return {
      name: 'sie-export',
      description: 'Export accounting data in SIE format for Swedish Tax Authority',
      category: CLI_CATEGORIES.UTILITIES,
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
          default: () => new Date(new Date().getFullYear(), 11, 31).toISOString().split('T')[0]
        },
        {
          name: 'version',
          description: 'SIE format version',
          required: false,
          type: 'number',
          choices: ['1', '2', '3', '4', '5'],
          default: 4
        },
        {
          name: 'output',
          description: 'Output directory (default: ./exports)',
          required: false,
          type: 'string',
          default: './exports'
        },
        {
          name: 'encoding',
          description: 'File encoding',
          required: false,
          type: 'string',
          choices: ['UTF8', 'PC8', 'ANSI', 'MAC'],
          default: 'UTF8'
        }
      ],
      examples: [
        'npm run dev sie-export',
        'npm run dev sie-export --start-date 2025-01-01 --end-date 2025-12-31',
        'npm run dev sie-export --version 4 --output ./tax-exports'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          const startDate = new Date(args['start-date'] + 'T00:00:00');
          const endDate = new Date(args['end-date'] + 'T23:59:59');
          const version = args.version as SIEVersion;
          const encoding = args.encoding as keyof typeof SIEEncoding;

          // Validate dates
          if (isNaN(startDate.getTime()) || isNaN(endDate.getTime())) {
            console.error('❌ Invalid date format. Use YYYY-MM-DD format.');
            return;
          }

          if (startDate >= endDate) {
            console.error('❌ Start date must be before end date.');
            return;
          }

          console.log('🏛️ SIE EXPORT - Swedish Tax Authority Format');
          console.log('='.repeat(60));
          console.log(`📅 Period: ${startDate.toLocaleDateString()} - ${endDate.toLocaleDateString()}`);
          console.log(`📄 Version: SIE Type ${version}`);
          console.log(`🔤 Encoding: ${encoding}`);
          console.log('');

          // Create SIE service
          const sieService = SIEServiceFactory.createExportService(
            this.ledgerService,
            this.journalService
          );

          console.log('⏳ Starting SIE export...');

          // Export with progress
          const result = await sieService.exportWithProgress({
            version: version,
            encoding: SIEEncoding[encoding],
            dateRange: { startDate, endDate },
            includeBalances: true,
            includeTransactions: true,
            includeDimensions: false
          }, (stage: string, percentage: number, message?: string) => {
            const progress = '█'.repeat(Math.floor(percentage / 5));
            const empty = '░'.repeat(20 - Math.floor(percentage / 5));
            process.stdout.write(`\r🔄 ${stage.padEnd(25)} [${progress}${empty}] ${percentage.toFixed(0)}%`);
            if (message) {
              console.log(`\n   ${message}`);
            }
          });

          console.log('\n'); // New line after progress

          if (result.success) {
            // Create output directory if it doesn't exist
            const outputDir = path.resolve(args.output);
            if (!fs.existsSync(outputDir)) {
              fs.mkdirSync(outputDir, { recursive: true });
            }

            // Write file
            const filePath = path.join(outputDir, result.fileName);
            fs.writeFileSync(filePath, result.content, 'utf-8');

            console.log('✅ SIE export completed successfully!');
            console.log('');
            console.log('📁 File Details:');
            console.log(`   📄 File: ${filePath}`);
            console.log(`   📏 Size: ${(result.size / 1024).toFixed(1)} KB`);
            console.log(`   🏢 Company: ${result.metadata.generatedBy}`);
            console.log(`   📊 Accounts: ${result.metadata.accountCount}`);
            console.log(`   📋 Vouchers: ${result.metadata.voucherCount}`);
            console.log(`   💱 Transactions: ${result.metadata.transactionCount}`);
            console.log(`   🔢 Checksum: ${result.checksum}`);

            if (result.warnings.length > 0) {
              console.log('');
              console.log('⚠️  Warnings:');
              result.warnings.forEach(warning => {
                console.log(`   • ${warning}`);
              });
            }

            console.log('');
            console.log('💡 This file is ready for:');
            console.log('   • Import into Fortnox, Visma, or other accounting software');
            console.log('   • Submission to Skatteverket (Swedish Tax Authority)');
            console.log('   • Backup and archival purposes');

          } else {
            console.error('❌ SIE export failed');
          }

        } catch (error) {
          console.error('❌ SIE export error:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * System Status Command
   */
  systemStatus(): CLICommand {
    return {
      name: 'system-status',
      description: 'Check accounting system health and statistics',
      category: CLI_CATEGORIES.UTILITIES,
      parameters: [],
      examples: [
        'npm run dev system-status'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          // Get validation statistics
          const incomeStats = await this.incomeService.getValidationStatistics();
          const expenseStats = await this.expenseService.getValidationStatistics();
          
          // Get general statistics
          const allJournalEntries = await this.journalService.getJournalEntries({});
          const allAccounts = this.ledgerService.getAllAccounts();
          const trialBalance = this.ledgerService.generateTrialBalance(new Date());
          
          console.log('🔍 SYSTEM STATUS & HEALTH CHECK');
          console.log('='.repeat(50));
          console.log('');
          
          // System Overview
          console.log('📊 SYSTEM OVERVIEW:');
          console.log(`Total Accounts: ${allAccounts.length}`);
          console.log(`Total Journal Entries: ${allJournalEntries.length}`);
          console.log(`Posted Entries: ${allJournalEntries.filter(e => e.status === 'posted').length}`);
          console.log(`Draft Entries: ${allJournalEntries.filter(e => e.status === 'draft').length}`);
          console.log('');
          
          // Transaction Statistics
          console.log('💰 TRANSACTION STATISTICS:');
          console.log(`Income Transactions: ${incomeStats.totalEntries}`);
          console.log(`Expense Transactions: ${expenseStats.totalEntries}`);
          console.log(`Total Revenue: ${this.incomeService.getTotalRevenue().toFixed(2)} SEK`);
          console.log(`Total Expenses: ${this.expenseService.getTotalExpenses().toFixed(2)} SEK`);
          console.log('');
          
          // Data Integrity
          console.log('🔒 DATA INTEGRITY:');
          const totalValid = incomeStats.validEntries + expenseStats.validEntries;
          const totalInvalid = incomeStats.invalidEntries + expenseStats.invalidEntries;
          const totalEntries = incomeStats.totalEntries + expenseStats.totalEntries;
          const totalBalanceDiff = incomeStats.balanceDifference + expenseStats.balanceDifference;
          
          console.log(`Valid Entries: ${totalValid}/${totalEntries} (${((totalValid / totalEntries) * 100).toFixed(1)}%)`);
          console.log(`Invalid Entries: ${totalInvalid}`);
          console.log(`Trial Balance: ${trialBalance.is_balanced ? '✅ BALANCED' : '❌ UNBALANCED'}`);
          console.log(`Balance Difference: ${totalBalanceDiff.toFixed(2)} SEK`);
          console.log('');
          
          // Overall Health Score
          const healthScore = trialBalance.is_balanced && totalInvalid === 0 ? 100 : 
                             trialBalance.is_balanced ? 90 : 
                             totalInvalid === 0 ? 80 : 60;
          
          console.log('🏥 SYSTEM HEALTH:');
          console.log(`Health Score: ${healthScore}% ${healthScore === 100 ? '✅' : healthScore >= 90 ? '⚠️' : '❌'}`);
          
          if (healthScore < 100) {
            console.log('');
            console.log('🔧 RECOMMENDATIONS:');
            if (!trialBalance.is_balanced) {
              console.log('   • Fix trial balance - debits must equal credits');
            }
            if (totalInvalid > 0) {
              console.log('   • Review and fix invalid journal entries');
            }
          }
          
        } catch (error) {
          console.error('❌ Error checking system status:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Account Activity Command
   */
  accountActivity(): CLICommand {
    return {
      name: 'account-activity',
      description: 'Show detailed activity for a specific account',
      category: CLI_CATEGORIES.UTILITIES,
      parameters: [
        COMMON_PARAMETERS.ACCOUNT_NUMBER,
        COMMON_PARAMETERS.YEAR,
        COMMON_PARAMETERS.MONTH,
        {
          name: 'details',
          description: 'Show detailed transaction list',
          required: false,
          type: 'boolean',
          default: true
        }
      ],
      examples: [
        'npm run dev account-activity --account 1930',
        'npm run dev account-activity --account 1930 --year 2025 --month 1',
        'npm run dev account-activity --account 1930 --details false'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          const accountNumber = args.account;
          const year = args.year || new Date().getFullYear();
          const month = args.month || new Date().getMonth() + 1;

          if (month < 1 || month > 12) {
            console.error('❌ Month must be between 1 and 12');
            return;
          }

          const startDate = new Date(year, month - 1, 1);
          const endDate = new Date(year, month, 0, 23, 59, 59, 999);
          const activity = this.ledgerService.getAccountActivity(accountNumber, startDate, endDate);

          if (!activity) {
            console.error(`❌ Account ${accountNumber} not found.`);
            return;
          }

          console.log(`🏦 ACCOUNT ACTIVITY: ${activity.account_number} - ${activity.account_name}`);
          console.log(`Period: ${startDate.toLocaleDateString()} to ${endDate.toLocaleDateString()}`);
          console.log('='.repeat(80));
          console.log(`Opening Balance: ${activity.opening_balance.toFixed(2)} SEK`);
          console.log(`Period Debits: ${activity.period_debits.toFixed(2)} SEK`);
          console.log(`Period Credits: ${activity.period_credits.toFixed(2)} SEK`);
          console.log(`Closing Balance: ${activity.closing_balance.toFixed(2)} SEK`);
          console.log(`Transaction Count: ${activity.transactions.length}`);

          if (args.details && activity.transactions.length > 0) {
            console.log('');
            console.log('📝 TRANSACTION DETAILS:');
            console.log('Date'.padEnd(12) + 'Description'.padEnd(35) + 'Debit'.padStart(12) + 'Credit'.padStart(12) + 'Balance'.padStart(12));
            console.log('-'.repeat(85));

            activity.transactions.forEach(transaction => {
              const debit = transaction.debit_amount > 0 ? transaction.debit_amount.toFixed(2) : '';
              const credit = transaction.credit_amount > 0 ? transaction.credit_amount.toFixed(2) : '';

              console.log(
                transaction.transaction_date.toLocaleDateString().padEnd(12) +
                transaction.description.substring(0, 33).padEnd(35) +
                debit.padStart(12) +
                credit.padStart(12) +
                transaction.running_balance.toFixed(2).padStart(12)
              );
            });
          }

        } catch (error) {
          console.error('❌ Error retrieving account activity:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Interactive Mode Command
   */
  interactive(): CLICommand {
    return {
      name: 'interactive',
      description: 'Launch interactive menu mode',
      category: CLI_CATEGORIES.UTILITIES,
      parameters: [],
      examples: [
        'npm run dev interactive',
        'npm run dev'  // Default behavior
      ],
      execute: async (args: ParsedCLIArgs) => {
        console.log('🚀 Launching interactive mode...');
        console.log('Use Ctrl+C or "q" to exit interactive mode');
        console.log('');
        // This would be handled by the main entry point
        // Just provide guidance here
        console.log('💡 To use interactive mode, run: npm run dev');
      }
    };
  }

  /**
   * Get all utility commands
   */
  getAllCommands(): CLICommand[] {
    return [
      this.sieExport(),
      this.systemStatus(),
      this.accountActivity(),
      this.interactive()
    ];
  }
}