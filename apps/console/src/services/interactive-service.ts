import * as readline from 'readline';
import { ExpenseCategory } from '@accounting/model';
import { ExpenseService } from './expense-service.js';
import { VatReportingService } from './vat-reporting.js';
import { ReportingService } from './reporting-service.js';
import { calculateVat, formatVatSummary } from '../utils/vat-calculator.js';

export class InteractiveService {
  private rl: readline.Interface;
  
  constructor(
    private expenseService: ExpenseService,
    private vatReportingService: VatReportingService,
    private reportingService: ReportingService
  ) {
    this.rl = readline.createInterface({
      input: process.stdin,
      output: process.stdout
    });
  }

  async start(): Promise<void> {
    console.log('🏢 Swedish Aktiebolag Accounting Console - Interactive Mode');
    console.log('============================================================\n');
    
    await this.showMainMenu();
  }

  private async showMainMenu(): Promise<void> {
    console.log('Main Menu:');
    console.log('1. Calculate VAT');
    console.log('2. Add Expense');
    console.log('3. List Expenses');
    console.log('4. Generate Reports');
    console.log('5. VAT Report');
    console.log('6. Monthly Summary');
    console.log('7. Show Chart of Accounts');
    console.log('8. Help');
    console.log('9. Exit');
    console.log('');

    const choice = await this.prompt('Select an option (1-9): ');
    
    switch (choice.trim()) {
      case '1':
        await this.vatCalculatorMenu();
        break;
      case '2':
        await this.addExpenseMenu();
        break;
      case '3':
        await this.listExpensesMenu();
        break;
      case '4':
        await this.reportsMenu();
        break;
      case '5':
        await this.vatReportMenu();
        break;
      case '6':
        await this.monthlySummaryMenu();
        break;
      case '7':
        await this.showAccountsMenu();
        break;
      case '8':
        await this.showHelpMenu();
        break;
      case '9':
        console.log('Goodbye! 👋');
        this.close();
        return;
      default:
        console.log('Invalid option. Please try again.\n');
        break;
    }
    
    // Return to main menu unless exiting
    if (choice.trim() !== '9') {
      await this.prompt('\nPress Enter to return to main menu...');
      console.clear();
      await this.showMainMenu();
    }
  }

  private async vatCalculatorMenu(): Promise<void> {
    console.log('\n--- VAT Calculator ---');
    
    const amountStr = await this.prompt('Enter gross amount (SEK): ');
    const amount = parseFloat(amountStr);
    
    if (isNaN(amount) || amount <= 0) {
      console.log('Invalid amount. Please enter a positive number.');
      return;
    }

    const country = await this.prompt('Enter country code (default: SE): ');
    const countryCode = country.trim() || 'SE';

    const calculation = calculateVat(amount, countryCode);
    console.log('\nVAT Calculation Result:');
    console.log('======================');
    console.log(formatVatSummary(calculation));
  }

  private async addExpenseMenu(): Promise<void> {
    console.log('\n--- Add Business Expense ---');
    
    const amountStr = await this.prompt('Enter expense amount (SEK): ');
    const amount = parseFloat(amountStr);
    
    if (isNaN(amount) || amount <= 0) {
      console.log('Invalid amount. Please enter a positive number.');
      return;
    }

    console.log('\nAvailable categories:');
    const categories: ExpenseCategory[] = [
      'office_supplies', 'travel', 'meals', 'marketing', 'software',
      'equipment', 'rent', 'utilities', 'consulting', 'legal', 'accounting'
    ];
    
    categories.forEach((cat, index) => {
      console.log(`${index + 1}. ${cat}`);
    });

    const categoryChoice = await this.prompt('\nSelect category (1-11): ');
    const categoryIndex = parseInt(categoryChoice) - 1;
    
    if (categoryIndex < 0 || categoryIndex >= categories.length) {
      console.log('Invalid category selection.');
      return;
    }

    const category = categories[categoryIndex];
    const description = await this.prompt('Enter description: ');

    if (!description.trim()) {
      console.log('Description cannot be empty.');
      return;
    }

    try {
      const expense = this.expenseService.createExpense({
        amount,
        category,
        description: description.trim()
      });
      
      console.log('\n✅ Expense added successfully!');
      console.log(`   Amount: ${expense.sek_amount} SEK (Net: ${expense.amount} SEK)`);
      console.log(`   Category: ${expense.category}`);
      console.log(`   Description: ${expense.description}`);
      console.log(`   Account: ${expense.account_number}`);
      console.log(`   VAT: ${expense.vat_amount?.toFixed(2) || 0} SEK`);
      console.log(`   ID: ${expense.expense_id}`);
    } catch (error) {
      console.log('Error adding expense:', error);
    }
  }

  private async listExpensesMenu(): Promise<void> {
    console.log('\n--- Recorded Expenses ---');
    
    const expenses = this.expenseService.getExpenses();
    
    if (expenses.length === 0) {
      console.log('No expenses recorded yet.');
      return;
    }
    
    const total = this.expenseService.getTotalExpenses();
    const totalVat = this.expenseService.getTotalVat();
    
    expenses.forEach((expense, index) => {
      console.log(`\n${index + 1}. ${expense.description}`);
      console.log(`   Amount: ${expense.sek_amount} SEK (Net: ${expense.amount} SEK)`);
      console.log(`   Category: ${expense.category} | Account: ${expense.account_number}`);
      console.log(`   VAT: ${expense.vat_amount?.toFixed(2) || 0} SEK`);
      console.log(`   Date: ${expense.expense_date.toLocaleDateString()}`);
    });

    console.log(`\nTotal Net Expenses: ${total.toFixed(2)} SEK`);
    console.log(`Total VAT: ${totalVat.toFixed(2)} SEK`);
  }

  private async reportsMenu(): Promise<void> {
    console.log('\n--- Generate Reports ---');
    console.log('1. Income Statement');
    console.log('2. Trial Balance');
    console.log('3. Back to Main Menu');
    
    const choice = await this.prompt('Select report type (1-3): ');
    
    switch (choice.trim()) {
      case '1':
        await this.generateIncomeStatement();
        break;
      case '2':
        await this.generateTrialBalance();
        break;
      case '3':
        return;
      default:
        console.log('Invalid option.');
        break;
    }
  }

  private async generateIncomeStatement(): Promise<void> {
    const yearStr = await this.prompt(`Enter year (default: ${new Date().getFullYear()}): `);
    const year = parseInt(yearStr) || new Date().getFullYear();
    
    const monthStr = await this.prompt('Enter month (1-12, leave empty for full year): ');
    const month = monthStr.trim() ? parseInt(monthStr) : undefined;
    
    if (month && (month < 1 || month > 12)) {
      console.log('Invalid month. Please enter 1-12.');
      return;
    }

    const incomeStatement = this.reportingService.generateIncomeStatement(year, month);
    console.log('\n' + this.reportingService.formatIncomeStatement(incomeStatement));
  }

  private async generateTrialBalance(): Promise<void> {
    const trialBalance = this.reportingService.generateTrialBalance();
    console.log('\n' + this.reportingService.formatTrialBalance(trialBalance));
  }

  private async vatReportMenu(): Promise<void> {
    console.log('\n--- VAT Report ---');
    
    const yearStr = await this.prompt(`Enter year (default: ${new Date().getFullYear()}): `);
    const year = parseInt(yearStr) || new Date().getFullYear();
    
    const monthStr = await this.prompt(`Enter month (default: ${new Date().getMonth() + 1}): `);
    const month = parseInt(monthStr) || new Date().getMonth() + 1;
    
    if (month < 1 || month > 12) {
      console.log('Invalid month. Please enter 1-12.');
      return;
    }

    try {
      const vatReport = this.vatReportingService.generateMonthlyVatReport(year, month);
      console.log('\n' + this.vatReportingService.formatVatReport(vatReport));
    } catch (error) {
      console.log('Error generating VAT report:', error);
    }
  }

  private async monthlySummaryMenu(): Promise<void> {
    console.log('\n--- Monthly Summary ---');
    
    const yearStr = await this.prompt(`Enter year (default: ${new Date().getFullYear()}): `);
    const year = parseInt(yearStr) || new Date().getFullYear();
    
    const monthStr = await this.prompt(`Enter month (default: ${new Date().getMonth() + 1}): `);
    const month = parseInt(monthStr) || new Date().getMonth() + 1;
    
    if (month < 1 || month > 12) {
      console.log('Invalid month. Please enter 1-12.');
      return;
    }

    try {
      const summary = this.expenseService.generateMonthlySummary(year, month);
      
      console.log(`\nMonthly Summary for ${year}-${month.toString().padStart(2, '0')}`);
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
      console.log('Error generating monthly summary:', error);
    }
  }

  private async showAccountsMenu(): Promise<void> {
    console.log('\n--- Chart of Accounts ---');
    const accountList = this.reportingService.generateAccountList();
    console.log('\n' + accountList);
  }

  private async showHelpMenu(): Promise<void> {
    console.log('\n--- Help ---');
    console.log('This Swedish Aktiebolag Accounting Console helps you:');
    console.log('• Calculate VAT for different countries');
    console.log('• Record and track business expenses');
    console.log('• Generate income statements and trial balances');
    console.log('• Create VAT reports for tax filing');
    console.log('• View monthly expense summaries');
    console.log('• Access the Swedish BAS chart of accounts');
    console.log('');
    console.log('All expenses are automatically assigned Swedish BAS account numbers');
    console.log('and VAT is calculated according to Swedish tax rules (25% standard rate).');
    console.log('');
    console.log('You can also use command-line mode by providing arguments:');
    console.log('  npm run dev vat 1000 SE');
    console.log('  npm run dev expense 500 office_supplies "Description"');
    console.log('  npm run dev list');
    console.log('');
  }

  private prompt(question: string): Promise<string> {
    return new Promise((resolve) => {
      this.rl.question(question, resolve);
    });
  }

  private close(): void {
    this.rl.close();
  }
}