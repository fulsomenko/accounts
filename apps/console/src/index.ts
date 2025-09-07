#!/usr/bin/env node

import { calculateVat, formatVatSummary } from './utils/vat-calculator.js';
import { ExpenseCategory, IncomeCategory } from '@accounting/model';
import { ExpenseService } from './services/expense-service.js';
import { IncomeService } from './services/income-service.js';
import { VatReportingService } from './services/vat-reporting.js';
import { ReportingService } from './services/reporting-service.js';
import { InteractiveService } from './services/interactive-service.js';

class AccountingConsole {
  private expenseService: ExpenseService;
  private incomeService: IncomeService;
  private vatReportingService: VatReportingService;
  private reportingService: ReportingService;

  constructor() {
    this.expenseService = new ExpenseService();
    this.incomeService = new IncomeService();
    this.vatReportingService = new VatReportingService(this.expenseService);
    this.reportingService = new ReportingService(this.expenseService, this.incomeService);
  }

  async run(): Promise<void> {
    const command = process.argv[2];
    
    // If no command provided, start interactive mode
    if (!command) {
      const interactiveService = new InteractiveService(
        this.expenseService,
        this.incomeService,
        this.vatReportingService,
        this.reportingService
      );
      await interactiveService.start();
      return;
    }

    // Command-line mode
    console.log('🏢 Swedish Aktiebolag Accounting Console');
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
        await this.listExpensesCommand();
        break;
      case 'list-income':
        await this.listIncomesCommand();
        break;
      case 'report':
        await this.generateReportCommand();
        break;
      case 'vat-report':
        await this.vatReportCommand();
        break;
      case 'accounts':
        await this.showAccountsCommand();
        break;
      case 'summary':
        await this.monthlySummaryCommand();
        break;
      case 'interactive':
        const interactiveService = new InteractiveService(
          this.expenseService,
          this.incomeService,
          this.vatReportingService,
          this.reportingService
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
      const expense = this.expenseService.createExpense({
        amount,
        category,
        description
      });
      
      console.log('✅ Expense added successfully:');
      console.log(`   Amount: ${expense.sek_amount} SEK (Net: ${expense.amount} SEK)`);
      console.log(`   Category: ${expense.category}`);
      console.log(`   Description: ${expense.description}`);
      console.log(`   Account: ${expense.account_number}`);
      console.log(`   VAT: ${expense.vat_amount?.toFixed(2) || 0} SEK`);
      console.log(`   ID: ${expense.expense_id}`);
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
      const income = this.incomeService.createIncome({
        amount,
        category,
        description
      });
      
      console.log('✅ Income added successfully:');
      console.log(`   Amount: ${income.sek_amount} SEK (Net: ${income.amount} SEK)`);
      console.log(`   Category: ${income.category}`);
      console.log(`   Description: ${income.description}`);
      console.log(`   Account: ${income.account_number}`);
      console.log(`   VAT: ${income.vat_amount?.toFixed(2) || 0} SEK`);
      console.log(`   ID: ${income.income_id}`);
    } catch (error) {
      console.error('Error adding income:', error);
    }
  }

  private async listExpensesCommand(): Promise<void> {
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

  private async listIncomesCommand(): Promise<void> {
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

  private async generateReportCommand(): Promise<void> {
    const reportType = process.argv[3];
    const year = parseInt(process.argv[4] || '0') || new Date().getFullYear();
    const month = process.argv[5] ? parseInt(process.argv[5]) : undefined;

    switch (reportType) {
      case 'income':
        const incomeStatement = await this.reportingService.generateIncomeStatement(year, month);
        console.log(this.reportingService.formatIncomeStatement(incomeStatement));
        break;
      case 'trial':
        const trialBalance = await this.reportingService.generateTrialBalance();
        console.log(this.reportingService.formatTrialBalance(trialBalance));
        break;
      default:
        console.log('Available reports: income, trial');
        console.log('Usage: npm run dev report <type> [year] [month]');
        break;
    }
  }

  private async vatReportCommand(): Promise<void> {
    const year = parseInt(process.argv[3] || '0') || new Date().getFullYear();
    const month = parseInt(process.argv[4] || '0') || new Date().getMonth() + 1;

    try {
      const vatReport = await this.vatReportingService.generateMonthlyVatReport(year, month);
      console.log(this.vatReportingService.formatVatReport(vatReport));
    } catch (error) {
      console.error('Error generating VAT report:', error);
    }
  }

  private async showAccountsCommand(): Promise<void> {
    const accountList = await this.reportingService.generateAccountList();
    console.log(accountList);
  }

  private async monthlySummaryCommand(): Promise<void> {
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

  private showHelp(): void {
    console.log('Swedish Aktiebolag Accounting Console');
    console.log('=====================================\n');
    console.log('INTERACTIVE MODE:');
    console.log('  npm run dev                         - Start interactive menu mode');
    console.log('  npm run dev interactive             - Start interactive menu mode');
    console.log('');
    console.log('COMMAND-LINE MODE:');
    console.log('  vat <amount> [country]        - Calculate VAT for amount');
    console.log('  expense <amount> <category> <description> - Add business expense');
    console.log('  income <amount> <category> <description>  - Add income/revenue');
    console.log('  list                          - List all recorded expenses');
    console.log('  list-income                   - List all recorded income');
    console.log('  report <type> [year] [month]  - Generate accounting reports');
    console.log('  vat-report [year] [month]     - Generate VAT report');
    console.log('  accounts                      - Show chart of accounts');
    console.log('  summary [year] [month]        - Monthly expense summary');
    console.log('  help                          - Show this help message');
    console.log('');
    console.log('Examples:');
    console.log('  npm run dev                                 # Interactive mode');
    console.log('  npm run dev vat 1000 SE                    # Calculate Swedish VAT');
    console.log('  npm run dev expense 250 office_supplies "Paper and pens"');
    console.log('  npm run dev income 5000 services_sweden "Consulting project"');
    console.log('  npm run dev list-income                     # List all income');
    console.log('  npm run dev report income 2024 12          # December income statement');
    console.log('  npm run dev vat-report 2024 12             # December VAT report');
    console.log('  npm run dev summary 2024 12                # December summary');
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
  console_app.run().catch((error) => {
    console.error('Error:', error);
    process.exit(1);
  });
}