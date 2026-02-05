#!/usr/bin/env node

import { fileURLToPath } from 'url';
import { dirname, join } from 'path';
import { calculateVat, formatVatSummary } from './utils/vat-calculator.js';
import { ExpenseCategory, IncomeCategory } from '@accounting/model';
import { ExpenseService } from './services/expense-service.js';
import { IncomeService } from './services/income-service.js';
import { VatReportingService } from './services/vat-reporting.js';
import { ReportingService } from './services/reporting-service.js';
import { InteractiveService } from './services/interactive-service.js';
import { PersistentAccountingService } from './services/PersistentAccountingService.js';
import { LedgerService, JournalEntryService, SIEServiceFactory, SIEVersion, SIEEncoding, AccountingServiceFactory } from '@accounting/model';
import { Database, MigrationRunner, StorageProviderFactory, type StorageProvider } from '@accounting/db';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

/** Storage mode for the application */
type StorageMode = 'memory' | 'postgres';

class AccountingConsole {
  private expenseService!: ExpenseService;
  private incomeService!: IncomeService;
  private vatReportingService!: VatReportingService;
  private reportingService!: ReportingService;
  private ledgerService!: LedgerService;
  private journalService!: JournalEntryService;
  private storageProvider?: StorageProvider;
  private storageMode: StorageMode = 'memory';
  private persistentService?: PersistentAccountingService;

  /**
   * Initialize the accounting console with appropriate storage
   */
  async initialize(): Promise<void> {
    // Check for database configuration
    const hasDbConfig = process.env.DB_URL || process.env.PGHOST || process.env.DATABASE_URL;

    if (hasDbConfig) {
      try {
        await this.initializeWithPostgres();
        this.storageMode = 'postgres';
        console.log('📦 Using PostgreSQL storage');
      } catch (error) {
        console.warn('⚠️  Failed to connect to PostgreSQL, falling back to in-memory storage');
        console.warn(`   Error: ${error instanceof Error ? error.message : error}`);
        this.initializeInMemory();
        this.storageMode = 'memory';
      }
    } else {
      this.initializeInMemory();
      this.storageMode = 'memory';
      console.log('📦 Using in-memory storage (data will not persist)');
    }
  }

  /**
   * Initialize with PostgreSQL storage
   */
  private async initializeWithPostgres(): Promise<void> {
    // Create database configuration from environment
    const config = this.getDatabaseConfig();
    const db = new Database(config);

    // Run migrations
    const migrationsPath = join(__dirname, '../../../libs/db/migrations');
    const runner = new MigrationRunner(db, { migrationsPath });

    console.log('🔄 Running database migrations...');
    const result = await runner.runMigrations();

    if (!result.success) {
      throw new Error(`Migration failed: ${result.errors.map(e => e.message).join(', ')}`);
    }

    if (result.applied.length > 0) {
      console.log(`✅ Applied ${result.applied.length} migration(s):`);
      result.applied.forEach(m => console.log(`   - ${m.filename}`));
    } else {
      console.log('✅ Database schema up to date');
    }

    // Create storage provider
    this.storageProvider = await StorageProviderFactory.createPostgres(config);

    // Create PersistentAccountingService adapter that combines model + repositories
    this.persistentService = new PersistentAccountingService(this.storageProvider);
    await this.persistentService.initialize();

    // Get underlying services for backward compatibility with existing code
    this.ledgerService = this.persistentService.getLedgerService();
    this.journalService = this.persistentService.getJournalService();

    // Create dependent services
    this.expenseService = new ExpenseService(this.journalService, this.ledgerService);
    this.incomeService = new IncomeService(this.journalService, this.ledgerService);
    this.vatReportingService = new VatReportingService(this.expenseService, this.incomeService);
    this.reportingService = new ReportingService(this.expenseService, this.incomeService);
  }

  /**
   * Initialize with in-memory storage
   */
  private initializeInMemory(): void {
    const services = AccountingServiceFactory.createInMemory();
    this.ledgerService = services.ledgerService;
    this.journalService = services.journalService;
    this.expenseService = new ExpenseService(this.journalService, this.ledgerService);
    this.incomeService = new IncomeService(this.journalService, this.ledgerService);
    this.vatReportingService = new VatReportingService(this.expenseService, this.incomeService);
    this.reportingService = new ReportingService(this.expenseService, this.incomeService);
  }

  /**
   * Get database configuration from environment
   */
  private getDatabaseConfig() {
    if (process.env.DATABASE_URL) {
      const url = new URL(process.env.DATABASE_URL);
      return {
        host: url.hostname,
        port: parseInt(url.port, 10) || 5432,
        database: url.pathname.slice(1),
        user: url.username,
        password: url.password,
      };
    }

    return {
      host: process.env.PGHOST || 'localhost',
      port: parseInt(process.env.PGPORT || '5432', 10),
      database: process.env.PGDATABASE || 'accounting_dev',
      user: process.env.PGUSER || 'accounting',
      password: process.env.PGPASSWORD || 'a_password',
    };
  }

  /**
   * Shutdown and cleanup
   */
  async shutdown(): Promise<void> {
    if (this.storageProvider) {
      await this.storageProvider.close();
    }
  }

  /**
   * Get current storage mode
   */
  getStorageMode(): StorageMode {
    return this.storageMode;
  }

  async run(): Promise<void> {
    const command = process.argv[2];
    
    // If no command provided, start interactive mode
    if (!command) {
      // To switch to jq parser: import { JqJsonParser } from './services/interactive-service.js';
      // Then pass: new JqJsonParser() as the last parameter
      const interactiveService = new InteractiveService(
        this.expenseService,
        this.incomeService,
        this.vatReportingService,
        this.reportingService,
        this.journalService,
        this.ledgerService
        // Optional: new JqJsonParser() // Uses jq for JSON parsing instead of native JSON.parse()
      );
      await interactiveService.start();
      return;
    }

    // Command-line mode
    console.log('==========================================\n');
    
    switch (command) {
      case 'vat':
        await this.calculateVatCommand();
        break;
      case 'expense':
        await this.addExpenseCommand();
        break;
      case 'income':
        await this.addIncomeCommand();
        break;
      case 'list':
        this.listExpensesCommand();
        break;
      case 'list-income':
        this.listIncomesCommand();
        break;
      case 'report':
        this.generateReportCommand();
        break;
      case 'vat-report':
        this.vatReportCommand();
        break;
      case 'accounts':
        this.showAccountsCommand();
        break;
      case 'summary':
        this.monthlySummaryCommand();
        break;
      case 'trial-balance':
        await this.trialBalanceCommand();
        break;
      case 'balance-sheet':
        await this.balanceSheetCommand();
        break;
      case 'income-statement':
        await this.incomeStatementCommand();
        break;
      case 'account-balance':
        await this.accountBalanceCommand();
        break;
      case 'create-journal':
        await this.createJournalCommand();
        break;
      case 'edit-journal':
        await this.editJournalCommand();
        break;
      case 'post-journal':
        await this.postJournalCommand();
        break;
      case 'reverse-journal':
        await this.reverseJournalCommand();
        break;
      case 'list-journals':
        await this.listJournalsCommand();
        break;
      case 'search-journals':
        await this.searchJournalsCommand();
        break;
      case 'journal-stats':
        await this.journalStatsCommand();
        break;
      case 'account-activity':
        await this.accountActivityCommand();
        break;
      case 'accounts-by-type':
        await this.accountsByTypeCommand();
        break;
      case 'sie-export':
        await this.sieExportCommand();
        break;
      case 'interactive':
        const interactiveService = new InteractiveService(
          this.expenseService,
          this.incomeService,
          this.vatReportingService,
          this.reportingService,
          this.journalService,
          this.ledgerService
          // Optional: new JqJsonParser() // Uses jq for JSON parsing instead of native JSON.parse()
        );
        await interactiveService.start();
        break;
      case 'help':
      default:
        this.showHelp();
        break;
    }
  }

  private async calculateVatCommand(): Promise<void> {
    const amount = parseFloat(process.argv[3] || '0');
    const country = process.argv[4] || 'SE';

    if (!amount || isNaN(amount)) {
      console.error('Error: Please provide a valid amount');
      console.log('Usage: npm run dev vat <amount> [country_code]');
      return;
    }

    const calculation = calculateVat(amount, country);
    console.log('VAT Calculation Result:');
    console.log('======================');
    console.log(formatVatSummary(calculation));
  }

  private async addExpenseCommand(): Promise<void> {
    const amount = parseFloat(process.argv[3] || '0');
    const category = process.argv[4] as ExpenseCategory;
    const description = process.argv.slice(5).join(' ');

    if (!amount || !category || !description) {
      console.error('Error: Missing required parameters');
      console.log('Usage: npm run dev expense <amount> <category> <description>');
      console.log('Categories: office_supplies, travel, meals, marketing, software, equipment, rent, utilities');
      return;
    }

    try {
      const result = await this.expenseService.createExpense({
        amount,
        category,
        description
      });
      
      console.log('✅ Expense added successfully with double-entry journal entry:');
      console.log(`   💰 Amount: ${result.expense.sek_amount} SEK (Net: ${result.expense.amount} SEK)`);
      console.log(`   📁 Category: ${result.expense.category}`);
      console.log(`   📝 Description: ${result.expense.description}`);
      console.log(`   🏦 Account: ${result.expense.account_number}`);
      console.log(`   💵 VAT: ${result.expense.vat_amount?.toFixed(2) || 0} SEK`);
      console.log(`   🆔 Expense ID: ${result.expense.expense_id}`);
      console.log(`   📋 Journal Entry: ${result.journalEntry.voucher_number} (${result.journalEntry.lines.length} lines)`);
      
      // Show the double-entry breakdown
      console.log('\n📊 Double-Entry Journal Lines:');
      result.journalEntry.lines.forEach((line: any) => {
        if (line.debit_amount > 0) {
          console.log(`   DR ${line.account_number} - ${line.account_name}: ${line.debit_amount} SEK`);
        } else {
          console.log(`   CR ${line.account_number} - ${line.account_name}: ${line.credit_amount} SEK`);
        }
      });
      console.log(`   ✅ Balanced: Debits = Credits = ${result.journalEntry.total_amount} SEK`);
    } catch (error) {
      console.error('Error adding expense:', error);
    }
  }

  private async addIncomeCommand(): Promise<void> {
    const amount = parseFloat(process.argv[3] || '0');
    const category = process.argv[4] as IncomeCategory;
    const description = process.argv.slice(5).join(' ');

    if (!amount || !category || !description) {
      console.error('Error: Missing required parameters');
      console.log('Usage: npm run dev income <amount> <category> <description>');
      console.log('Categories: goods_sweden, goods_eu, goods_export, services_sweden, services_eu, consulting, software_license, subscription, other_revenue');
      return;
    }

    try {
      const result = await this.incomeService.createIncome({
        amount,
        category,
        description
      });
      
      console.log('✅ Income added successfully with double-entry journal entry:');
      console.log(`   💰 Amount: ${result.income.sek_amount} SEK (Net: ${result.income.amount} SEK)`);
      console.log(`   📁 Category: ${result.income.category}`);
      console.log(`   📝 Description: ${result.income.description}`);
      console.log(`   🏦 Account: ${result.income.account_number}`);
      console.log(`   💵 VAT: ${result.income.vat_amount?.toFixed(2) || 0} SEK`);
      console.log(`   🆔 Income ID: ${result.income.income_id}`);
      console.log(`   📋 Journal Entry: ${result.journalEntry.voucher_number} (${result.journalEntry.lines.length} lines)`);
      
      // Show the double-entry breakdown
      console.log('\n📊 Double-Entry Journal Lines:');
      result.journalEntry.lines.forEach((line: any) => {
        if (line.debit_amount > 0) {
          console.log(`   DR ${line.account_number} - ${line.account_name}: ${line.debit_amount} SEK`);
        } else {
          console.log(`   CR ${line.account_number} - ${line.account_name}: ${line.credit_amount} SEK`);
        }
      });
      console.log(`   ✅ Balanced: Debits = Credits = ${result.journalEntry.total_amount} SEK`);
    } catch (error) {
      console.error('Error adding income:', error);
    }
  }

  private listExpensesCommand(): void {
    const expenses = this.expenseService.getExpenses();
    
    if (expenses.length === 0) {
      console.log('No expenses recorded yet.');
      return;
    }

    console.log('Recorded Expenses:');
    console.log('==================');
    
    const total = this.expenseService.getTotalExpenses();
    const totalVat = this.expenseService.getTotalVat();
    
    expenses.forEach((expense, index) => {
      console.log(`${index + 1}. ${expense.description}`);
      console.log(`   Amount: ${expense.sek_amount} SEK (Net: ${expense.amount} SEK)`);
      console.log(`   Category: ${expense.category} | Account: ${expense.account_number}`);
      console.log(`   VAT: ${expense.vat_amount?.toFixed(2) || 0} SEK`);
      console.log(`   Date: ${expense.expense_date.toLocaleDateString()}`);
      console.log('');
    });

    console.log(`Total Net Expenses: ${total.toFixed(2)} SEK`);
    console.log(`Total VAT: ${totalVat.toFixed(2)} SEK`);
  }

  private listIncomesCommand(): void {
    const incomes = this.incomeService.getIncomes();
    
    if (incomes.length === 0) {
      console.log('No income recorded yet.');
      return;
    }

    console.log('Recorded Income:');
    console.log('================');
    
    const totalRevenue = this.incomeService.getTotalRevenue();
    const totalVat = this.incomeService.getTotalVat();
    
    incomes.forEach((income, index) => {
      console.log(`${index + 1}. ${income.description}`);
      console.log(`   Amount: ${income.sek_amount} SEK (Net: ${income.amount} SEK)`);
      console.log(`   Category: ${income.category} | Account: ${income.account_number}`);
      console.log(`   VAT: ${income.vat_amount?.toFixed(2) || 0} SEK`);
      console.log(`   Date: ${income.income_date.toLocaleDateString()}`);
      if (income.invoice_number) {
        console.log(`   Invoice: ${income.invoice_number}`);
      }
      console.log('');
    });

    console.log(`Total Revenue: ${totalRevenue.toFixed(2)} SEK`);
    console.log(`Total VAT: ${totalVat.toFixed(2)} SEK`);
  }

  private generateReportCommand(): void {
    const reportType = process.argv[3];
    const year = parseInt(process.argv[4] || '0') || new Date().getFullYear();
    const month = process.argv[5] ? parseInt(process.argv[5]) : undefined;

    switch (reportType) {
      case 'income':
        const incomeStatement = this.reportingService.generateIncomeStatement(year, month);
        console.log(this.reportingService.formatIncomeStatement(incomeStatement));
        break;
      case 'trial':
        const trialBalance = this.reportingService.generateTrialBalance();
        console.log(this.reportingService.formatTrialBalance(trialBalance));
        break;
      default:
        console.log('Available reports: income, trial');
        console.log('Usage: npm run dev report <type> [year] [month]');
        break;
    }
  }

  private vatReportCommand(): void {
    const year = parseInt(process.argv[3] || '0') || new Date().getFullYear();
    const month = parseInt(process.argv[4] || '0') || new Date().getMonth() + 1;

    try {
      const vatReport = this.vatReportingService.generateMonthlyVatReport(year, month);
      console.log(this.vatReportingService.formatVatReport(vatReport));
    } catch (error) {
      console.error('Error generating VAT report:', error);
    }
  }

  private showAccountsCommand(): void {
    const accountList = this.reportingService.generateAccountList();
    console.log(accountList);
  }

  private monthlySummaryCommand(): void {
    const year = parseInt(process.argv[3] || '0') || new Date().getFullYear();
    const month = parseInt(process.argv[4] || '0') || new Date().getMonth() + 1;

    try {
      const summary = this.expenseService.generateMonthlySummary(year, month);
      
      console.log(`Monthly Summary for ${year}-${month.toString().padStart(2, '0')}`);
      console.log('='.repeat(40));
      console.log(`Total Expenses: ${summary.total_expenses.toFixed(2)} SEK`);
      console.log(`Total VAT: ${summary.total_vat.toFixed(2)} SEK`);
      console.log(`Number of Expenses: ${summary.expense_count}`);
      console.log('');
      console.log('By Category:');
      console.log('-'.repeat(20));
      
      for (const [category, amount] of Object.entries(summary.by_category)) {
        console.log(`  ${category.padEnd(20)}: ${amount.toFixed(2)} SEK`);
      }
    } catch (error) {
      console.error('Error generating monthly summary:', error);
    }
  }

  private async trialBalanceCommand(): Promise<void> {
    try {
      const asOfDate = process.argv[3] ? new Date(process.argv[3]) : new Date();
      const trialBalance = this.ledgerService.generateTrialBalance(asOfDate);

      console.log('📊 TRIAL BALANCE');
      console.log('='.repeat(60));
      console.log(`As of: ${asOfDate.toLocaleDateString()}`);
      console.log('');

      console.log('Account                                          Debit      Credit');
      console.log('-'.repeat(60));

      trialBalance.accounts.forEach(account => {
        const debitStr = account.debit_balance > 0 ? account.debit_balance.toFixed(2).padStart(10) : ''.padStart(10);
        const creditStr = account.credit_balance > 0 ? account.credit_balance.toFixed(2).padStart(10) : ''.padStart(10);
        const accountName = `${account.account_number} - ${account.account_name}`.padEnd(40);
        console.log(`${accountName} ${debitStr} ${creditStr}`);
      });

      console.log('-'.repeat(60));
      console.log(`TOTALS${' '.repeat(34)} ${trialBalance.total_debits.toFixed(2).padStart(10)} ${trialBalance.total_credits.toFixed(2).padStart(10)}`);
      console.log('');
      console.log(`✅ ${trialBalance.is_balanced ? 'BALANCED' : '❌ UNBALANCED'}`);
      if (!trialBalance.is_balanced) {
        console.log(`⚠️ Difference: ${trialBalance.balance_difference.toFixed(2)} SEK`);
      }
    } catch (error) {
      console.error('Error generating trial balance:', error);
    }
  }

  private async balanceSheetCommand(): Promise<void> {
    try {
      const asOfDate = process.argv[3] ? new Date(process.argv[3]) : new Date();
      const balanceSheet = this.ledgerService.generateBalanceSheet(asOfDate);

      console.log('💰 BALANCE SHEET');
      console.log('='.repeat(50));
      console.log(`As of: ${asOfDate.toLocaleDateString()}`);
      console.log('');

      // Assets
      console.log('ASSETS');
      console.log('-'.repeat(30));
      balanceSheet.assets.accounts.forEach(account => {
        console.log(`${account.account_number} - ${account.account_name}`.padEnd(35) + account.balance.toFixed(2).padStart(12));
      });
      console.log('-'.repeat(47));
      console.log(`Total Assets`.padEnd(35) + balanceSheet.total_assets.toFixed(2).padStart(12));
      console.log('');

      // Liabilities
      console.log('LIABILITIES');
      console.log('-'.repeat(30));
      balanceSheet.liabilities.accounts.forEach(account => {
        console.log(`${account.account_number} - ${account.account_name}`.padEnd(35) + account.balance.toFixed(2).padStart(12));
      });
      console.log('-'.repeat(47));
      console.log(`Total Liabilities`.padEnd(35) + balanceSheet.total_liabilities.toFixed(2).padStart(12));
      console.log('');

      // Equity
      console.log('EQUITY');
      console.log('-'.repeat(30));
      balanceSheet.equity.accounts.forEach(account => {
        console.log(`${account.account_number} - ${account.account_name}`.padEnd(35) + account.balance.toFixed(2).padStart(12));
      });
      console.log('-'.repeat(47));
      console.log(`Total Equity`.padEnd(35) + balanceSheet.total_equity.toFixed(2).padStart(12));
      console.log('='.repeat(47));
      console.log(`Total Liabilities & Equity`.padEnd(35) + balanceSheet.total_liabilities_equity.toFixed(2).padStart(12));
      console.log('');
      console.log(`✅ ${balanceSheet.is_balanced ? 'BALANCED' : '❌ UNBALANCED'}`);
      if (!balanceSheet.is_balanced) {
        console.log(`⚠️ Difference: ${balanceSheet.balance_difference.toFixed(2)} SEK`);
      }
    } catch (error) {
      console.error('Error generating balance sheet:', error);
    }
  }

  private async incomeStatementCommand(): Promise<void> {
    try {
      const startDate = process.argv[3] ? new Date(process.argv[3]) : new Date(new Date().getFullYear(), 0, 1);
      const endDate = process.argv[4] ? new Date(process.argv[4]) : new Date();
      const incomeStatement = this.ledgerService.generateIncomeStatement(startDate, endDate);

      console.log('📈 INCOME STATEMENT');
      console.log('='.repeat(50));
      console.log(`Period: ${startDate.toLocaleDateString()} - ${endDate.toLocaleDateString()}`);
      console.log('');

      // Revenue
      console.log('REVENUE');
      console.log('-'.repeat(30));
      incomeStatement.revenue.accounts.forEach(account => {
        console.log(`${account.account_number} - ${account.account_name}`.padEnd(35) + account.amount.toFixed(2).padStart(12));
      });
      console.log('-'.repeat(47));
      console.log(`Total Revenue`.padEnd(35) + incomeStatement.total_revenue.toFixed(2).padStart(12));
      console.log('');

      // Expenses
      console.log('EXPENSES');
      console.log('-'.repeat(30));
      incomeStatement.expenses.accounts.forEach(account => {
        console.log(`${account.account_number} - ${account.account_name}`.padEnd(35) + account.amount.toFixed(2).padStart(12));
      });
      console.log('-'.repeat(47));
      console.log(`Total Expenses`.padEnd(35) + incomeStatement.total_expenses.toFixed(2).padStart(12));
      console.log('='.repeat(47));
      console.log(`NET INCOME`.padEnd(35) + incomeStatement.net_income.toFixed(2).padStart(12));
    } catch (error) {
      console.error('Error generating income statement:', error);
    }
  }

  private async accountBalanceCommand(): Promise<void> {
    const accountNumber = parseInt(process.argv[3] || '0');
    if (!accountNumber) {
      console.error('Error: Please provide account number');
      console.log('Usage: npm run dev account-balance <account_number> [date]');
      return;
    }

    try {
      const asOfDate = process.argv[4] ? new Date(process.argv[4]) : new Date();
      const balance = this.ledgerService.getAccountBalance(accountNumber, asOfDate);

      if (!balance) {
        console.error(`Account ${accountNumber} not found`);
        return;
      }

      console.log('🏦 ACCOUNT BALANCE');
      console.log('='.repeat(40));
      console.log(`Account: ${balance.account_number} - ${balance.account_name}`);
      console.log(`As of: ${asOfDate.toLocaleDateString()}`);
      console.log('');
      console.log(`Current Balance: ${balance.current_balance.toFixed(2)} SEK`);
      console.log(`Normal Balance: ${balance.normal_balance.toUpperCase()}`);
      console.log(`YTD Debits: ${balance.ytd_debit_total.toFixed(2)} SEK`);
      console.log(`YTD Credits: ${balance.ytd_credit_total.toFixed(2)} SEK`);
      if (balance.last_transaction_date) {
        console.log(`Last Transaction: ${balance.last_transaction_date.toLocaleDateString()}`);
      }
    } catch (error) {
      console.error('Error getting account balance:', error);
    }
  }

  private async createJournalCommand(): Promise<void> {
    const jsonData = process.argv[3];
    
    // If JSON data provided, create directly from CLI
    if (jsonData) {
      try {
        const data = JSON.parse(jsonData);
        
        // Validate required fields
        if (!data.description || !data.lines || !Array.isArray(data.lines)) {
          console.log('❌ Invalid JSON format. Required: description, lines[]');
          console.log('Example:');
          console.log(`npm run dev create-journal '{"description":"Cash sale","date":"2025-01-15","lines":[{"account":1930,"debit":1250,"description":"Bank deposit"},{"account":3011,"credit":1000,"description":"Sales revenue"},{"account":2611,"credit":250,"description":"Output VAT"}]}'`);
          return;
        }

        // Convert JSON to our format  
        const journalInput = {
          entry_date: data.date ? new Date(data.date) : new Date(),
          description: data.description,
          reference: data.reference,
          lines: data.lines.map((line: any) => ({
            account_number: line.account,
            debit_amount: line.debit,
            credit_amount: line.credit,
            description: line.description,
            cost_center: line.cost_center,
            project_code: line.project_code
          })),
          created_by: 'console-user'
        };

        let journalEntry;
        if (this.persistentService) {
          // Use persistent service for database storage
          journalEntry = await this.persistentService.createJournalEntry(journalInput);
        } else {
          // Fallback to in-memory only
          journalEntry = await this.journalService.createJournalEntry(journalInput);
        }

        console.log('✅ Journal entry created from JSON!');
        console.log(`   Voucher: ${journalEntry.voucher_number}`);
        console.log(`   Description: ${journalEntry.description}`);
        console.log(`   Total: ${journalEntry.total_amount.toFixed(2)} SEK`);
        console.log(`   Status: ${journalEntry.status}`);
        
        return;
      } catch (error) {
        console.log(`❌ Invalid JSON: ${error}`);
        console.log('Use proper JSON format or run without parameters for interactive mode.');
        return;
      }
    }
    
    // No JSON provided - show help
    console.log('📝 CREATE JOURNAL ENTRY');
    console.log('='.repeat(50));
    console.log('');
    console.log('Option 1: JSON Parameter (Quick)');
    console.log(`npm run dev create-journal '{"description":"Cash sale","lines":[{"account":1930,"debit":1250,"description":"Bank deposit"},{"account":3011,"credit":1000,"description":"Revenue"}]}'`);
    console.log('');
    console.log('Option 2: Interactive Editor Mode');
    console.log('   npm run dev');
    console.log('   Then select option 3: Create Manual Journal Entry');
    console.log('   (Choose between user-friendly or JSON template)');
    console.log('');
    console.log('💡 Editor mode opens your $EDITOR with template format.');
    console.log(`   Current editor: ${process.env.EDITOR || 'nano'}`);
  }

  private async editJournalCommand(): Promise<void> {
    try {
      const entries = await this.journalService.getJournalEntries({ status: 'draft' as any });
      
      if (entries.length === 0) {
        console.log('No draft journal entries found to edit.');
        console.log('Create entries first with: npm run dev create-journal');
        return;
      }

      console.log('📝 DRAFT JOURNAL ENTRIES:');
      console.log('='.repeat(50));
      entries.forEach((entry, index) => {
        console.log(`${index + 1}. ${entry.voucher_number} - ${entry.description} (${entry.total_amount.toFixed(2)} SEK)`);
        console.log(`   Date: ${entry.entry_date.toLocaleDateString()}`);
      });
      console.log('');
      console.log('💡 To edit a specific entry, use interactive mode:');
      console.log('   npm run dev -> option 4: Edit Draft Journal Entry');
    } catch (error) {
      console.error('Error listing draft entries:', error);
    }
  }

  private async postJournalCommand(): Promise<void> {
    const entryId = process.argv[3];
    if (!entryId) {
      try {
        const entries = await this.journalService.getJournalEntries({ status: 'draft' as any });
        
        if (entries.length === 0) {
          console.log('No draft journal entries found to post.');
          return;
        }

        console.log('📝 DRAFT JOURNAL ENTRIES READY FOR POSTING:');
        console.log('='.repeat(50));
        entries.forEach((entry, index) => {
          console.log(`${index + 1}. ${entry.voucher_number} - ${entry.description} (${entry.total_amount.toFixed(2)} SEK)`);
        });
        console.log('');
        console.log('Usage: npm run dev post-journal <voucher_number>');
        return;
      } catch (error) {
        console.error('Error listing entries:', error);
        return;
      }
    }

    try {
      const entries = await this.journalService.getJournalEntries({});
      const entry = entries.find(e => e.voucher_number === entryId || e.journal_id === entryId);

      if (!entry) {
        console.log(`Journal entry not found: ${entryId}`);
        return;
      }

      if (entry.status === 'posted') {
        console.log(`Entry ${entry.voucher_number} is already posted.`);
        return;
      }

      let postedEntry;
      if (this.persistentService) {
        // Use persistent service for database storage
        postedEntry = await this.persistentService.postJournalEntry(entry.journal_id, 'console-user');
      } else {
        // Fallback to in-memory only
        postedEntry = await this.journalService.postJournalEntry(entry.journal_id, 'console-user');
        await this.ledgerService.postJournalEntry(postedEntry, 'console-user');
      }

      console.log('✅ Journal entry posted successfully!');
      console.log(`   ${postedEntry.voucher_number} - ${postedEntry.description}`);
      console.log(`   Amount: ${postedEntry.total_amount.toFixed(2)} SEK`);
    } catch (error) {
      console.error('Error posting journal entry:', error);
    }
  }

  private async reverseJournalCommand(): Promise<void> {
    const entryId = process.argv[3];
    const reason = process.argv.slice(4).join(' ');
    
    if (!entryId || !reason) {
      console.error('Usage: npm run dev reverse-journal <voucher_number> <reason>');
      console.log('Example: npm run dev reverse-journal 2025-000001 "Correction required"');
      return;
    }

    try {
      const entries = await this.journalService.getJournalEntries({});
      const entry = entries.find(e => e.voucher_number === entryId || e.journal_id === entryId);
      
      if (!entry) {
        console.log(`Journal entry not found: ${entryId}`);
        return;
      }

      if (entry.status !== 'posted') {
        console.log(`Entry ${entry.voucher_number} must be posted before it can be reversed.`);
        return;
      }

      if (entry.is_reversed) {
        console.log(`Entry ${entry.voucher_number} is already reversed.`);
        return;
      }

      let reversalEntry;
      if (this.persistentService) {
        // Use persistent service for database storage
        reversalEntry = await this.persistentService.reverseJournalEntry(entry.journal_id, 'console-user', reason);
      } else {
        // Fallback to in-memory only
        reversalEntry = await this.journalService.reverseJournalEntry(entry.journal_id, 'console-user', reason);
        await this.ledgerService.postJournalEntry(reversalEntry, 'console-user');
      }

      console.log('✅ Journal entry reversed successfully!');
      console.log(`   Original: ${entry.voucher_number} (marked as reversed)`);
      console.log(`   Reversal: ${reversalEntry.voucher_number}`);
      console.log(`   Reason: ${reason}`);
    } catch (error) {
      console.error('Error reversing journal entry:', error);
    }
  }

  private async listJournalsCommand(): Promise<void> {
    const filter = process.argv[3]; // 'draft', 'posted', 'all'
    
    try {
      let entries;
      if (filter === 'draft') {
        entries = await this.journalService.getJournalEntries({ status: 'draft' as any });
      } else if (filter === 'posted') {
        entries = await this.journalService.getJournalEntries({ status: 'posted' as any });
      } else {
        entries = await this.journalService.getJournalEntries({});
      }

      if (entries.length === 0) {
        console.log(`No ${filter || 'journal'} entries found.`);
        return;
      }

      console.log(`📋 ${filter?.toUpperCase() || 'ALL'} JOURNAL ENTRIES (${entries.length})`);
      console.log('='.repeat(70));
      
      entries.forEach(entry => {
        console.log(`\n${entry.voucher_number} - ${entry.description}`);
        console.log(`Date: ${entry.entry_date.toLocaleDateString()}, Status: ${entry.status}`);
        console.log(`Amount: ${entry.total_amount.toFixed(2)} SEK, Lines: ${entry.lines.length}`);
        if (entry.reference) console.log(`Reference: ${entry.reference}`);
        if (entry.is_reversed) console.log('⚠️  REVERSED');
      });
    } catch (error) {
      console.error('Error listing journal entries:', error);
    }
  }

  private async searchJournalsCommand(): Promise<void> {
    const searchTerm = process.argv[3];
    
    if (!searchTerm) {
      console.error('Usage: npm run dev search-journals <search_term>');
      console.log('Example: npm run dev search-journals "INV-2025"');
      return;
    }

    try {
      const entries = await this.journalService.getJournalEntries({});
      const matches = entries.filter(entry => 
        entry.description.toLowerCase().includes(searchTerm.toLowerCase()) ||
        (entry.reference && entry.reference.toLowerCase().includes(searchTerm.toLowerCase())) ||
        entry.voucher_number.toLowerCase().includes(searchTerm.toLowerCase())
      );

      if (matches.length === 0) {
        console.log(`No journal entries found matching: "${searchTerm}"`);
        return;
      }

      console.log(`🔍 JOURNAL ENTRIES MATCHING "${searchTerm}" (${matches.length})`);
      console.log('='.repeat(70));
      
      matches.forEach(entry => {
        console.log(`\n${entry.voucher_number} - ${entry.description}`);
        console.log(`Date: ${entry.entry_date.toLocaleDateString()}, Status: ${entry.status}`);
        console.log(`Amount: ${entry.total_amount.toFixed(2)} SEK`);
        if (entry.reference) console.log(`Reference: ${entry.reference}`);
      });
    } catch (error) {
      console.error('Error searching journal entries:', error);
    }
  }

  private async journalStatsCommand(): Promise<void> {
    try {
      const incomeStats = await this.incomeService.getValidationStatistics();
      const expenseStats = await this.expenseService.getValidationStatistics();
      
      console.log('📊 JOURNAL ENTRY VALIDATION STATISTICS');
      console.log('='.repeat(50));
      
      console.log('\n💰 INCOME JOURNAL ENTRIES:');
      console.log(`Total Entries: ${incomeStats.totalEntries}`);
      console.log(`Valid Entries: ${incomeStats.validEntries}`);
      console.log(`Invalid Entries: ${incomeStats.invalidEntries}`);
      console.log(`Total Debits: ${incomeStats.totalDebits.toFixed(2)} SEK`);
      console.log(`Total Credits: ${incomeStats.totalCredits.toFixed(2)} SEK`);
      console.log(`Balance Difference: ${incomeStats.balanceDifference.toFixed(2)} SEK`);
      
      console.log('\n💸 EXPENSE JOURNAL ENTRIES:');
      console.log(`Total Entries: ${expenseStats.totalEntries}`);
      console.log(`Valid Entries: ${expenseStats.validEntries}`);
      console.log(`Invalid Entries: ${expenseStats.invalidEntries}`);
      console.log(`Total Debits: ${expenseStats.totalDebits.toFixed(2)} SEK`);
      console.log(`Total Credits: ${expenseStats.totalCredits.toFixed(2)} SEK`);
      console.log(`Balance Difference: ${expenseStats.balanceDifference.toFixed(2)} SEK`);
      
      const totalEntries = incomeStats.totalEntries + expenseStats.totalEntries;
      const totalValid = incomeStats.validEntries + expenseStats.validEntries;
      const totalInvalid = incomeStats.invalidEntries + expenseStats.invalidEntries;
      const totalBalanceDiff = incomeStats.balanceDifference + expenseStats.balanceDifference;
      
      console.log('\n📈 OVERALL SUMMARY:');
      console.log(`Total Entries: ${totalEntries}`);
      console.log(`Valid Entries: ${totalValid} (${((totalValid / totalEntries) * 100).toFixed(1)}%)`);
      console.log(`Invalid Entries: ${totalInvalid}`);
      console.log(`Total Balance Difference: ${totalBalanceDiff.toFixed(2)} SEK`);
      console.log(`System Status: ${totalBalanceDiff === 0 ? '✅ BALANCED' : '❌ UNBALANCED'}`);
      
    } catch (error) {
      console.error('Error retrieving validation statistics:', error);
    }
  }

  private async accountActivityCommand(): Promise<void> {
    const accountNumber = parseInt(process.argv[3] || '0');
    const year = parseInt(process.argv[4] || '0') || new Date().getFullYear();
    const month = parseInt(process.argv[5] || '0') || new Date().getMonth() + 1;
    
    if (!accountNumber) {
      console.error('Usage: npm run dev account-activity <account_number> [year] [month]');
      console.log('Example: npm run dev account-activity 1930 2025 1');
      return;
    }

    try {
      const startDate = new Date(year, month - 1, 1);
      const endDate = new Date(year, month, 0, 23, 59, 59, 999);
      const activity = this.ledgerService.getAccountActivity(accountNumber, startDate, endDate);
      
      if (!activity) {
        console.error(`Account ${accountNumber} not found.`);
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
      
      if (activity.transactions.length > 0) {
        console.log('\n📝 TRANSACTIONS:');
        console.log('Date'.padEnd(12) + 'Description'.padEnd(30) + 'Debit'.padStart(12) + 'Credit'.padStart(12) + 'Balance'.padStart(12));
        console.log('-'.repeat(80));
        
        activity.transactions.forEach(transaction => {
          const debit = transaction.debit_amount > 0 ? transaction.debit_amount.toFixed(2) : '';
          const credit = transaction.credit_amount > 0 ? transaction.credit_amount.toFixed(2) : '';
          
          console.log(
            transaction.transaction_date.toLocaleDateString().padEnd(12) +
            transaction.description.substring(0, 28).padEnd(30) +
            debit.padStart(12) +
            credit.padStart(12) +
            transaction.running_balance.toFixed(2).padStart(12)
          );
        });
      }
      
    } catch (error) {
      console.error('Error retrieving account activity:', error);
    }
  }

  private async accountsByTypeCommand(): Promise<void> {
    const accountType = process.argv[3]?.toUpperCase();
    
    if (!accountType || !['ASSETS', 'LIABILITIES', 'EQUITY', 'REVENUE', 'EXPENSES'].includes(accountType)) {
      console.error('Usage: npm run dev accounts-by-type <type>');
      console.log('Types: ASSETS, LIABILITIES, EQUITY, REVENUE, EXPENSES');
      console.log('Example: npm run dev accounts-by-type ASSETS');
      return;
    }

    try {
      const accounts = this.ledgerService.getAccountsByType(accountType as any);
      const activeAccounts = accounts.filter((acc: any) => 
        acc.current_balance !== 0 || acc.ytd_debit_total !== 0 || acc.ytd_credit_total !== 0
      );
      
      console.log(`🏦 ${accountType} ACCOUNTS WITH ACTIVITY (${activeAccounts.length})`);
      console.log('='.repeat(80));
      console.log('Account'.padEnd(40) + 'Balance'.padStart(15) + 'YTD Debits'.padStart(15) + 'YTD Credits'.padStart(15));
      console.log('-'.repeat(80));
      
      activeAccounts.forEach(account => {
        console.log(
          `${account.account_number} ${account.account_name}`.padEnd(40) +
          account.current_balance.toFixed(2).padStart(15) +
          account.ytd_debit_total.toFixed(2).padStart(15) +
          account.ytd_credit_total.toFixed(2).padStart(15)
        );
      });
      
      if (activeAccounts.length === 0) {
        console.log(`No active ${accountType.toLowerCase()} accounts found.`);
      }
      
    } catch (error) {
      console.error('Error retrieving accounts by type:', error);
    }
  }

  private async sieExportCommand(): Promise<void> {
    console.log('\n🏛️ SIE EXPORT - Swedish Tax Authority Format');
    console.log('='.repeat(60));
    
    try {
      // Parse command line arguments
      const startDateStr = process.argv[3];
      const endDateStr = process.argv[4];
      const versionStr = process.argv[5];
      
      // Set default date range (current year)
      const currentYear = new Date().getFullYear();
      const defaultStartDate = new Date(currentYear, 0, 1); // January 1
      const defaultEndDate = new Date(currentYear, 11, 31); // December 31
      
      const startDate = startDateStr ? new Date(startDateStr) : defaultStartDate;
      const endDate = endDateStr ? new Date(endDateStr) : defaultEndDate;
      const version = versionStr ? parseInt(versionStr) : SIEVersion.TYPE_4;
      
      // Validate dates
      if (isNaN(startDate.getTime()) || isNaN(endDate.getTime())) {
        console.error('❌ Invalid date format. Use YYYY-MM-DD format.');
        console.log('Usage: npm run dev sie-export [start-date] [end-date] [version]');
        console.log('Example: npm run dev sie-export 2025-01-01 2025-12-31 4');
        return;
      }
      
      if (startDate >= endDate) {
        console.error('❌ Start date must be before end date.');
        return;
      }
      
      // Validate version
      if (![1, 2, 3, 4, 5].includes(version)) {
        console.error('❌ Invalid SIE version. Supported versions: 1, 2, 3, 4, 5');
        return;
      }
      
      console.log(`📅 Export Period: ${startDate.toLocaleDateString()} - ${endDate.toLocaleDateString()}`);
      console.log(`📄 SIE Version: Type ${version}`);
      console.log('');
      
      // Create SIE service
      const sieService = SIEServiceFactory.createExportService(
        this.ledgerService,
        this.journalService
      );
      
      // Export with progress
      console.log('⏳ Starting SIE export...');
      
      const result = await sieService.exportWithProgress({
        version: version as SIEVersion,
        encoding: SIEEncoding.UTF8,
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
        // Create exports directory if it doesn't exist
        const fs = await import('fs');
        const path = await import('path');
        
        const exportsDir = path.join(process.cwd(), 'exports');
        if (!fs.existsSync(exportsDir)) {
          fs.mkdirSync(exportsDir, { recursive: true });
        }
        
        // Write file
        const filePath = path.join(exportsDir, result.fileName);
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
      
      if (error instanceof Error && error.message.includes('not yet implemented')) {
        console.log('');
        console.log('📝 Note: Currently only SIE Type 4 exports are supported.');
        console.log('   Try: npm run dev sie-export 2025-01-01 2025-12-31 4');
      }
    }
  }

  private showHelp(): void {
    console.log('=====================================\n');
    console.log('INTERACTIVE MODE:');
    console.log('  npm run dev                         - Start interactive menu mode');
    console.log('  npm run dev interactive             - Start interactive menu mode');
    console.log('');
    console.log('COMMAND-LINE MODE:');
    console.log('');
    console.log('💰 TRANSACTIONS:');
    console.log('  vat <amount> [country]        - Calculate VAT for amount');
    console.log('  expense <amount> <category> <description> - Add business expense');
    console.log('  income <amount> <category> <description>  - Add income/revenue');
    console.log('');
    console.log('📝 JOURNAL ENTRIES:');
    console.log('  create-journal                - Guide for creating manual journal entries');
    console.log('  edit-journal                  - List draft entries (use interactive for editing)');
    console.log('  post-journal <voucher>        - Post a draft journal entry to ledger');
    console.log('  reverse-journal <voucher> <reason> - Reverse a posted entry');
    console.log('  list-journals [draft|posted|all] - List journal entries');
    console.log('  search-journals <term>        - Search journal entries');
    console.log('  journal-stats                 - Journal entry validation statistics');
    console.log('');
    console.log('📊 REPORTS:');
    console.log('  trial-balance [date]          - Generate trial balance');
    console.log('  balance-sheet [date]          - Generate balance sheet');
    console.log('  income-statement <start> <end> - Generate income statement');
    console.log('  vat-report [year] [month]     - Generate VAT report');
    console.log('  summary [year] [month]        - Monthly expense summary');
    console.log('  report <type> [year] [month]  - Generate accounting reports');
    console.log('');
    console.log('🏦 ACCOUNTS:');
    console.log('  accounts                      - Show chart of accounts');
    console.log('  account-balance <account> [date] - Show account balance');
    console.log('  account-activity <account> [year] [month] - Account transaction history');
    console.log('  accounts-by-type <type>       - List accounts by type (ASSETS, etc.)');
    console.log('');
    console.log('📋 LISTS:');
    console.log('  list                          - List all recorded expenses');
    console.log('  list-income                   - List all recorded income');
    console.log('');
    console.log('🏛️ SIE EXPORT (Swedish Tax Authority):');
    console.log('  sie-export [start] [end] [version] - Export SIE format for Skatteverket');
    console.log('');
    console.log('ℹ️  HELP:');
    console.log('  help                          - Show this help message');
    console.log('');
    console.log('Examples:');
    console.log('  npm run dev                                 # Interactive mode');
    console.log('  npm run dev vat 1000 SE                    # Calculate Swedish VAT');
    console.log('  npm run dev expense 250 office_supplies "Paper and pens"');
    console.log('  npm run dev income 5000 services_sweden "Consulting project"');
    console.log('');
    console.log('  # Journal Entry Management:');
    console.log('  npm run dev create-journal                  # Guide to create entries');
    console.log('  npm run dev list-journals draft             # List draft entries');
    console.log('  npm run dev post-journal 2025-000001       # Post specific entry');
    console.log('  npm run dev reverse-journal 2025-000001 "Error correction"');
    console.log('  npm run dev search-journals "INV-2025"     # Search entries');
    console.log('');
    console.log('  # Reports and Analysis:');
    console.log('  npm run dev trial-balance                   # Current trial balance');
    console.log('  npm run dev account-activity 1930 2025 1   # Bank account January activity');
    console.log('  npm run dev accounts-by-type ASSETS        # List asset accounts');
    console.log('  npm run dev journal-stats                  # System health check');
    console.log('');
    console.log('  # SIE Export for Swedish Tax Authority:');
    console.log('  npm run dev sie-export                      # Export current year to SIE Type 4');
    console.log('  npm run dev sie-export 2025-01-01 2025-12-31 4  # Export specific period');
    console.log('');
    console.log('Expense categories:');
    console.log('  office_supplies, travel, meals, marketing, software,');
    console.log('  equipment, rent, utilities, consulting, legal, accounting');
    console.log('');
    console.log('Income categories:');
    console.log('  goods_sweden, goods_eu, goods_export, services_sweden,');
    console.log('  services_eu, consulting, software_license, subscription, other_revenue');
    console.log('');
    console.log('Report types:');
    console.log('  income - Income statement');
    console.log('  trial  - Trial balance');
  }
}

// Run the console application
if (import.meta.url === `file://${process.argv[1]}`) {
  const console_app = new AccountingConsole();

  // Initialize and run with proper cleanup
  (async () => {
    try {
      await console_app.initialize();
      await console_app.run();
    } catch (error) {
      console.error('Error:', error);
      process.exit(1);
    } finally {
      await console_app.shutdown();
    }
  })();
}

