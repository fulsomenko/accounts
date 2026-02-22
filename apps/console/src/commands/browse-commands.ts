/**
 * Browse Commands
 * Commands for browsing and searching accounting data
 */

import { CLICommand, CLI_CATEGORIES, COMMON_PARAMETERS, ParsedCLIArgs } from '../types/cli-command.js';
import { LedgerService, JournalEntryService, JournalEntryStatus } from '@accounting/model';
import { ExpenseService } from '../services/expense-service.js';
import { IncomeService } from '../services/income-service.js';
import { ReportingService } from '../services/reporting-service.js';

export class BrowseCommands {
  constructor(
    private ledgerService: LedgerService,
    private journalService: JournalEntryService,
    private expenseService: ExpenseService,
    private incomeService: IncomeService,
    private reportingService: ReportingService
  ) {}

  /**
   * List Expenses
   */
  listExpenses(): CLICommand {
    return {
      name: 'list-expenses',
      description: 'List all recorded business expenses',
      category: CLI_CATEGORIES.BROWSE,
      parameters: [
        {
          name: 'category',
          description: 'Filter by expense category',
          required: false,
          type: 'string',
          choices: ['office_supplies', 'travel', 'meals', 'marketing', 'software', 'equipment', 'rent', 'utilities', 'consulting', 'legal', 'accounting']
        },
        {
          name: 'limit',
          description: 'Limit number of results',
          required: false,
          type: 'number',
          default: 50
        }
      ],
      examples: [
        'npm run dev list-expenses',
        'npm run dev list-expenses --category software',
        'npm run dev list-expenses --limit 10'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          let expenses = this.expenseService.getExpenses();
          
          // Filter by category if specified
          if (args.category) {
            expenses = expenses.filter(expense => expense.category === args.category);
          }
          
          // Apply limit
          if (args.limit && expenses.length > args.limit) {
            expenses = expenses.slice(0, args.limit);
            console.log(`📋 EXPENSES (showing first ${args.limit} of ${this.expenseService.getExpenses().length})`);
          } else {
            console.log(`📋 EXPENSES (${expenses.length} total)`);
          }
          
          if (expenses.length === 0) {
            console.log('No expenses found.');
            return;
          }
          
          console.log('='.repeat(70));
          
          let totalAmount = 0;
          let totalVat = 0;
          
          expenses.forEach((expense, index) => {
            console.log(`\n${index + 1}. ${expense.description}`);
            console.log(`   Amount: ${expense.sek_amount} SEK (Net: ${expense.amount} SEK)`);
            console.log(`   Category: ${expense.category} | Account: ${expense.account_number}`);
            console.log(`   VAT: ${expense.vat_amount?.toFixed(2) || 0} SEK`);
            console.log(`   Date: ${expense.expense_date.toLocaleDateString()}`);
            console.log(`   ID: ${expense.expense_id}`);
            
            totalAmount += expense.amount;
            totalVat += expense.vat_amount || 0;
          });

          console.log('\n' + '='.repeat(70));
          console.log(`📊 SUMMARY:`);
          console.log(`Total Net Amount: ${totalAmount.toFixed(2)} SEK`);
          console.log(`Total VAT: ${totalVat.toFixed(2)} SEK`);
          console.log(`Total Gross: ${(totalAmount + totalVat).toFixed(2)} SEK`);
          
        } catch (error) {
          console.error('❌ Error listing expenses:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * List Income/Sales
   */
  listIncome(): CLICommand {
    return {
      name: 'list-income',
      description: 'List all recorded income/sales',
      category: CLI_CATEGORIES.BROWSE,
      parameters: [
        {
          name: 'category',
          description: 'Filter by income category',
          required: false,
          type: 'string',
          choices: ['goods_sweden', 'goods_eu', 'goods_export', 'services_sweden', 'services_eu', 'consulting', 'software_license', 'subscription', 'other_revenue']
        },
        {
          name: 'limit',
          description: 'Limit number of results',
          required: false,
          type: 'number',
          default: 50
        }
      ],
      examples: [
        'npm run dev list-income',
        'npm run dev list-income --category consulting',
        'npm run dev list-income --limit 10'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          let incomes = this.incomeService.getIncomes();
          
          // Filter by category if specified
          if (args.category) {
            incomes = incomes.filter(income => income.category === args.category);
          }
          
          // Apply limit
          if (args.limit && incomes.length > args.limit) {
            incomes = incomes.slice(0, args.limit);
            console.log(`💰 INCOME (showing first ${args.limit} of ${this.incomeService.getIncomes().length})`);
          } else {
            console.log(`💰 INCOME (${incomes.length} total)`);
          }
          
          if (incomes.length === 0) {
            console.log('No income found.');
            return;
          }
          
          console.log('='.repeat(70));
          
          let totalRevenue = 0;
          let totalVat = 0;
          
          incomes.forEach((income, index) => {
            console.log(`\n${index + 1}. ${income.description}`);
            console.log(`   Amount: ${income.sek_amount} SEK (Net: ${income.amount} SEK)`);
            console.log(`   Category: ${income.category} | Account: ${income.account_number}`);
            console.log(`   VAT: ${income.vat_amount?.toFixed(2) || 0} SEK`);
            console.log(`   Date: ${income.income_date.toLocaleDateString()}`);
            if (income.invoice_number) {
              console.log(`   Invoice: ${income.invoice_number}`);
            }
            if (income.customer_id) {
              console.log(`   Customer: ${income.customer_id}`);
            }
            console.log(`   ID: ${income.income_id}`);
            
            totalRevenue += income.amount;
            totalVat += income.vat_amount || 0;
          });

          console.log('\n' + '='.repeat(70));
          console.log(`📊 SUMMARY:`);
          console.log(`Total Revenue: ${totalRevenue.toFixed(2)} SEK`);
          console.log(`Total VAT: ${totalVat.toFixed(2)} SEK`);
          console.log(`Total Gross: ${(totalRevenue + totalVat).toFixed(2)} SEK`);
          
        } catch (error) {
          console.error('❌ Error listing income:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * List Journal Entries
   */
  listJournalEntries(): CLICommand {
    return {
      name: 'list-journals',
      description: 'List journal entries',
      category: CLI_CATEGORIES.BROWSE,
      parameters: [
        {
          name: 'status',
          description: 'Filter by entry status',
          required: false,
          type: 'string',
          choices: ['draft', 'posted', 'all'],
          default: 'all'
        },
        {
          name: 'limit',
          description: 'Limit number of results',
          required: false,
          type: 'number',
          default: 25
        }
      ],
      examples: [
        'npm run dev list-journals',
        'npm run dev list-journals --status draft',
        'npm run dev list-journals --status posted --limit 10'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          let entries;
          
          if (args.status === 'draft') {
            entries = await this.journalService.getJournalEntries({ status: JournalEntryStatus.DRAFT });
          } else if (args.status === 'posted') {
            entries = await this.journalService.getJournalEntries({ status: JournalEntryStatus.POSTED });
          } else {
            entries = await this.journalService.getJournalEntries({});
          }

          // Apply limit
          if (args.limit && entries.length > args.limit) {
            const totalCount = entries.length;
            entries = entries.slice(0, args.limit);
            console.log(`📋 JOURNAL ENTRIES (showing first ${args.limit} of ${totalCount})`);
          } else {
            console.log(`📋 JOURNAL ENTRIES (${entries.length} total)`);
          }

          if (entries.length === 0) {
            console.log(`No ${args.status === 'all' ? '' : args.status + ' '}journal entries found.`);
            return;
          }
          
          console.log('='.repeat(80));
          
          entries.forEach(entry => {
            console.log(`\n${entry.voucher_number} - ${entry.description}`);
            console.log(`Date: ${entry.entry_date.toLocaleDateString()}, Status: ${entry.status.toUpperCase()}`);
            console.log(`Amount: ${entry.total_amount.toFixed(2)} SEK, Lines: ${entry.lines.length}`);
            if (entry.reference) {
              console.log(`Reference: ${entry.reference}`);
            }
            if (entry.is_reversed) {
              console.log('⚠️  REVERSED');
            }
          });
          
        } catch (error) {
          console.error('❌ Error listing journal entries:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Search Journal Entries
   */
  searchJournals(): CLICommand {
    return {
      name: 'search-journals',
      description: 'Search journal entries by description or reference',
      category: CLI_CATEGORIES.BROWSE,
      parameters: [
        {
          name: 'term',
          description: 'Search term',
          required: true,
          type: 'string'
        },
        {
          name: 'limit',
          description: 'Limit number of results',
          required: false,
          type: 'number',
          default: 25
        }
      ],
      examples: [
        'npm run dev search-journals --term "consulting"',
        'npm run dev search-journals --term "INV-2025" --limit 10'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          const entries = await this.journalService.getJournalEntries({});
          const searchTerm = args.term.toLowerCase();
          
          const matches = entries.filter(entry => 
            entry.description.toLowerCase().includes(searchTerm) ||
            (entry.reference && entry.reference.toLowerCase().includes(searchTerm)) ||
            entry.voucher_number.toLowerCase().includes(searchTerm)
          );

          // Apply limit
          if (args.limit && matches.length > args.limit) {
            const totalCount = matches.length;
            matches.slice(0, args.limit);
            console.log(`🔍 SEARCH RESULTS (showing first ${args.limit} of ${totalCount} matches)`);
          } else {
            console.log(`🔍 SEARCH RESULTS (${matches.length} matches)`);
          }

          if (matches.length === 0) {
            console.log(`No journal entries found matching: "${args.term}"`);
            return;
          }
          
          console.log(`Search term: "${args.term}"`);
          console.log('='.repeat(80));
          
          matches.forEach(entry => {
            console.log(`\n${entry.voucher_number} - ${entry.description}`);
            console.log(`Date: ${entry.entry_date.toLocaleDateString()}, Status: ${entry.status.toUpperCase()}`);
            console.log(`Amount: ${entry.total_amount.toFixed(2)} SEK`);
            if (entry.reference) {
              console.log(`Reference: ${entry.reference}`);
            }
          });
          
        } catch (error) {
          console.error('❌ Error searching journal entries:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Show Account Balances
   */
  accountBalances(): CLICommand {
    return {
      name: 'account-balances',
      description: 'Show account balances',
      category: CLI_CATEGORIES.BROWSE,
      parameters: [
        {
          name: 'type',
          description: 'Filter by account type',
          required: false,
          type: 'string',
          choices: ['ASSETS', 'LIABILITIES', 'EQUITY', 'REVENUE', 'EXPENSES']
        },
        {
          name: 'active-only',
          description: 'Show only accounts with activity',
          required: false,
          type: 'boolean',
          default: true
        }
      ],
      examples: [
        'npm run dev account-balances',
        'npm run dev account-balances --type ASSETS',
        'npm run dev account-balances --active-only false'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          let accounts;
          
          if (args.type) {
            accounts = this.ledgerService.getAccountsByType(args.type as any);
          } else {
            accounts = this.ledgerService.getAllAccounts();
          }
          
          // Filter active accounts if requested
          if (args['active-only']) {
            accounts = accounts.filter((acc: any) => 
              acc.current_balance !== 0 || acc.ytd_debit_total !== 0 || acc.ytd_credit_total !== 0
            );
          }

          console.log(`🏦 ACCOUNT BALANCES${args.type ? ` - ${args.type}` : ''} (${accounts.length} accounts)`);
          console.log('='.repeat(85));
          console.log('Account'.padEnd(45) + 'Balance'.padStart(12) + 'YTD Debits'.padStart(14) + 'YTD Credits'.padStart(14));
          console.log('-'.repeat(85));
          
          accounts.forEach(account => {
            console.log(
              `${account.account_number} ${account.account_name}`.padEnd(45) +
              account.current_balance.toFixed(2).padStart(12) +
              account.ytd_debit_total.toFixed(2).padStart(14) +
              account.ytd_credit_total.toFixed(2).padStart(14)
            );
          });
          
          if (accounts.length === 0) {
            console.log(`No ${args['active-only'] ? 'active ' : ''}accounts found${args.type ? ` of type ${args.type}` : ''}.`);
          }
          
        } catch (error) {
          console.error('❌ Error retrieving account balances:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Show Chart of Accounts
   */
  chartOfAccounts(): CLICommand {
    return {
      name: 'chart-of-accounts',
      description: 'Display complete chart of accounts',
      category: CLI_CATEGORIES.BROWSE,
      parameters: [],
      examples: [
        'npm run dev chart-of-accounts'
      ],
      execute: async (args: ParsedCLIArgs) => {
        const accountList = this.reportingService.generateAccountList();
        console.log('📊 CHART OF ACCOUNTS');
        console.log('='.repeat(60));
        console.log(accountList);
      }
    };
  }

  /**
   * Get all browse commands
   */
  getAllCommands(): CLICommand[] {
    return [
      this.listExpenses(),
      this.listIncome(),
      this.listJournalEntries(),
      this.searchJournals(),
      this.accountBalances(),
      this.chartOfAccounts()
    ];
  }
}