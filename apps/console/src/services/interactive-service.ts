import * as readline from 'readline';
import * as fs from 'fs';
import * as path from 'path';
import * as os from 'os';
import { spawn } from 'child_process';
import { ExpenseCategory, IncomeCategory, INCOME_CATEGORY_LABELS, IncomeCreateInput, JournalEntryService, LedgerService, JournalEntryStatus, JournalEntryCreateInput, JournalEntryLineInput, JournalEntryUpdateInput, getAccountByNumber, SIEServiceFactory, SIEVersion, SIEEncoding } from '@accounting/model';
import { ExpenseService } from './expense-service.js';
import { IncomeService } from './income-service.js';
import { VatReportingService } from './vat-reporting.js';
import { ReportingService } from './reporting-service.js';
import { calculateVat, formatVatSummary } from '../utils/vat-calculator.js';
import { JournalEntryUIHandler, JsonParser, NativeJsonParser } from './ui/journal-entry-ui-handler.js';


export class InteractiveService {
  private rl: readline.Interface;
  private journalEntryUIHandler: JournalEntryUIHandler;
  private jsonParser: JsonParser;
  
  constructor(
    private expenseService: ExpenseService,
    private incomeService: IncomeService,
    private vatReportingService: VatReportingService,
    private reportingService: ReportingService,
    private journalService: JournalEntryService,
    private ledgerService: LedgerService,
    jsonParser?: JsonParser
  ) {
    // Default to native JSON parser, but allow jq parser to be injected
    this.jsonParser = jsonParser || new NativeJsonParser();
    this.rl = readline.createInterface({
      input: process.stdin,
      output: process.stdout
    });
    this.journalEntryUIHandler = new JournalEntryUIHandler(
      this.journalService,
      this.ledgerService,
      this.rl,
      this.jsonParser
    );
  }

  async start(): Promise<void> {
    await this.showMainMenu();
  }

  private async showMainMenu(): Promise<void> {
    console.log('🏢 MAIN MENU - Accounting');
    console.log('='.repeat(50));
    console.log('📝 TRANSACTIONS:');
    console.log('  1. Add Expense (with journal entry)');
    console.log('  2. Add Income (with journal entry)');
    console.log('  3. Create Manual Journal Entry');
    console.log('  4. Edit Draft Journal Entry');
    console.log('  5. Post Journal Entry');
    console.log('  6. Reverse Journal Entry');
    console.log('  7. Calculate VAT');
    console.log('');
    console.log('📊 REPORTS & ANALYSIS:');
    console.log('  8. Trial Balance');
    console.log('  9. Balance Sheet');
    console.log('  10. Income Statement');
    console.log('  11. VAT Report');
    console.log('  12. Monthly Summary');
    console.log('');
    console.log('🔍 BROWSE & SEARCH:');
    console.log('  13. List Expenses');
    console.log('  14. List Income');
    console.log('  15. Journal Entries');
    console.log('  16. Account Balances');
    console.log('  17. Chart of Accounts');
    console.log('');
    console.log('⚙️  UTILITIES:');
    console.log('  18. Help');
    console.log('  19. SIE Export (Swedish Tax Authority)');
    console.log('  20. Exit (or press "q")');
    console.log('');

    const choice = await this.promptWithQuitHandler('💡 Select an option (1-20 or "q" to quit): ');
    
    // Handle empty input (just Enter pressed) - return to main menu
    if (choice.trim() === '') {
      await this.showMainMenu();
      return;
    }
    
    // If we get here, user pressed Enter with some input (not 'q')
    switch (choice.trim()) {
      case '1':
        await this.addExpenseMenu();
        break;
      case '2':
        await this.addIncomeMenu();
        break;
      case '3':
        await this.createManualJournalEntryMenu();
        break;
      case '4':
        await this.editDraftJournalEntryMenu();
        break;
      case '5':
        await this.postJournalEntryMenu();
        break;
      case '6':
        await this.reverseJournalEntryMenu();
        break;
      case '7':
        await this.vatCalculatorMenu();
        break;
      case '8':
        await this.trialBalanceMenu();
        break;
      case '9':
        await this.balanceSheetMenu();
        break;
      case '10':
        await this.incomeStatementMenu();
        break;
      case '11':
        await this.vatReportMenu();
        break;
      case '12':
        await this.monthlySummaryMenu();
        break;
      case '13':
        this.listExpensesMenu();
        break;
      case '14':
        this.listIncomesMenu();
        break;
      case '15':
        await this.journalEntriesMenu();
        break;
      case '16':
        await this.accountBalancesMenu();
        break;
      case '17':
        this.showAccountsMenu();
        break;
      case '18':
        this.showHelpMenu();
        break;
      case '19':
        await this.sieExportMenu();
        break;
      case '20':
      case 'q':
      case 'Q':
      case 'quit':
      case 'exit':
        console.log('📊 Your books are balanced and compliant! 🎯');
        this.close();
        return;
      default:
        console.log('❌ Invalid option. Please select 1-20 or "q" to quit.\n');
        break;
    }
    
    // Return to main menu unless exiting
    const exitChoices = ['20', 'q', 'Q', 'quit', 'exit'];
    if (!exitChoices.includes(choice.trim())) {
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

    const category = categories[categoryIndex]!;
    const description = await this.prompt('Enter description: ');

    if (!description.trim()) {
      console.log('Description cannot be empty.');
      return;
    }

    try {
      const result = await this.expenseService.createExpense({
        amount,
        category,
        description: description.trim()
      });
      
      console.log('\n✅ Expense added successfully with journal entry!');
      console.log(`   Amount: ${result.expense.sek_amount} SEK (Net: ${result.expense.amount} SEK)`);
      console.log(`   Category: ${result.expense.category}`);
      console.log(`   Description: ${result.expense.description}`);
      console.log(`   Account: ${result.expense.account_number}`);
      console.log(`   VAT: ${result.expense.vat_amount?.toFixed(2) || 0} SEK`);
      console.log(`   ID: ${result.expense.expense_id}`);
      console.log(`   Journal: ${result.journalEntry.voucher_number}`);
    } catch (error) {
      console.log('Error adding expense:', error);
    }
  }

  private async addIncomeMenu(): Promise<void> {
    console.log('\n--- Add Income/Revenue ---');
    
    const amountStr = await this.prompt('Enter income amount (SEK): ');
    const amount = parseFloat(amountStr);
    
    if (isNaN(amount) || amount <= 0) {
      console.log('Invalid amount. Please enter a positive number.');
      return;
    }

    console.log('\nAvailable categories:');
    const categories: IncomeCategory[] = [
      'goods_sweden', 'goods_eu', 'goods_export', 
      'services_sweden', 'services_eu', 'services_export',
      'consulting', 'software_license', 'subscription', 'other_revenue'
    ];
    
    categories.forEach((cat, index) => {
      console.log(`${index + 1}. ${cat} - ${INCOME_CATEGORY_LABELS[cat]}`);
    });

    const categoryChoice = await this.prompt('\nSelect category (1-10): ');
    const categoryIndex = parseInt(categoryChoice) - 1;
    
    if (categoryIndex < 0 || categoryIndex >= categories.length) {
      console.log('Invalid category selection.');
      return;
    }

    const category = categories[categoryIndex]!;
    const description = await this.prompt('Enter description: ');

    if (!description.trim()) {
      console.log('Description cannot be empty.');
      return;
    }

    // Optional fields
    const invoiceNumber = await this.prompt('Invoice number (optional): ');
    const customerIdInput = await this.prompt('Customer ID (optional): ');
    const paymentMethodInput = await this.prompt('Payment method (optional): ');

    try {
      const incomeData: IncomeCreateInput = {
        amount,
        category,
        description: description.trim(),
        ...(invoiceNumber.trim() && { invoice_number: invoiceNumber.trim() }),
        ...(customerIdInput.trim() && { customer_id: customerIdInput.trim() }),
        ...(paymentMethodInput.trim() && { payment_method: paymentMethodInput.trim() })
      };

      const result = await this.incomeService.createIncome(incomeData);
      
      console.log('\n✅ Income added successfully with journal entry!');
      console.log(`   Amount: ${result.income.sek_amount} SEK (Net: ${result.income.amount} SEK)`);
      console.log(`   Category: ${result.income.category}`);
      console.log(`   Description: ${result.income.description}`);
      console.log(`   Account: ${result.income.account_number}`);
      console.log(`   VAT: ${result.income.vat_amount?.toFixed(2) || 0} SEK`);
      if (result.income.invoice_number) {
        console.log(`   Invoice: ${result.income.invoice_number}`);
      }
      console.log(`   ID: ${result.income.income_id}`);
      console.log(`   Journal: ${result.journalEntry.voucher_number}`);
    } catch (error) {
      console.log('Error adding income:', error);
    }
  }

  private listExpensesMenu(): void {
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

  private listIncomesMenu(): void {
    console.log('\n--- Recorded Income ---');
    
    const incomes = this.incomeService.getIncomes();
    
    if (incomes.length === 0) {
      console.log('No income recorded yet.');
      return;
    }
    
    const totalRevenue = this.incomeService.getTotalRevenue();
    const totalVat = this.incomeService.getTotalVat();
    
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
    });

    console.log(`\nTotal Revenue: ${totalRevenue.toFixed(2)} SEK`);
    console.log(`Total VAT: ${totalVat.toFixed(2)} SEK`);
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

  private showAccountsMenu(): void {
    console.log('\n--- Chart of Accounts ---');
    const accountList = this.reportingService.generateAccountList();
    console.log('\n' + accountList);
  }

  private showHelpMenu(): void {
    console.log('\n--- Help ---');
    console.log('🏢 DOUBLE-ENTRY BOOKKEEPING SYSTEM');
    console.log('='.repeat(50));
    console.log('');
    console.log('📝 MANUAL JOURNAL ENTRIES:');
    console.log('• Create custom journal entries using your $EDITOR (currently: ' + (process.env.EDITOR || 'nano') + ')');
    console.log('• Edit draft entries before posting');
    console.log('• Post entries to the ledger with balance validation');
    console.log('• Reverse posted entries with audit trail');
    console.log('• Full double-entry validation (debits must equal credits)');
    console.log('');
    console.log('💼 AUTOMATED TRANSACTIONS:');
    console.log('• Record business expenses and income with automatic journal entries');
    console.log('• Calculate VAT for different countries and jurisdictions');
    console.log('• Generate income statements, balance sheets, and trial balances');
    console.log('• Create VAT reports for tax filing');
    console.log('• View monthly summaries and account activity');
    console.log('');
    console.log('🇸🇪 SWEDISH COMPLIANCE:');
    console.log('• Uses Swedish BAS (Baskontoplan) chart of accounts');
    console.log('• VAT calculated according to Swedish tax rules (25% standard rate)');
    console.log('• SIE export format for tax authorities');
    console.log('• Compliant with Swedish Aktiebolag requirements');
    console.log('');
    console.log('💱 VAT TREATMENTS:');
    console.log('• Sweden sales: 25% VAT');
    console.log('• EU sales: 0% VAT (reverse charge)');
    console.log('• Export sales: 0% VAT');
    console.log('');
    // Get real account names for help text
    const bankAccount = getAccountByNumber(1930);
    const salesServiceAccount = getAccountByNumber(3051);
    const vatPayableAccount = getAccountByNumber(2630);
    
    console.log('📋 JOURNAL ENTRY TEMPLATE FORMAT:');
    console.log('When creating manual entries, use this clear format:');
    console.log('  Date: 2025-01-15');
    console.log('  Description: Your transaction description');
    console.log('  Reference: Invoice or receipt number (optional)');
    console.log('  ');
    console.log('  Line 1:');
    console.log(`    Account: ${bankAccount?.account_number} - ${bankAccount?.account_name}`);
    console.log('    Debit: 1250');
    console.log('    Description: Payment received');
    console.log('  ');
    console.log('  Line 2:');
    console.log(`    Account: ${salesServiceAccount?.account_number} - ${salesServiceAccount?.account_name}`);
    console.log('    Credit: 1000');
    console.log('    Description: Service revenue');
    console.log('  ');
    console.log('  Line 3:');
    console.log(`    Account: ${vatPayableAccount?.account_number} - ${vatPayableAccount?.account_name}`);
    console.log('    Credit: 250');
    console.log('    Description: VAT on sale');
    console.log('');
    console.log('⚡ COMMAND-LINE MODE:');
    console.log('You can also use command-line mode by providing arguments:');
    console.log('  npm run dev vat 1000 SE');
    console.log('  npm run dev expense 500 office_supplies "Description"');
    console.log('  npm run dev income 5000 services_sweden "Consulting"');
    console.log('  npm run dev trial-balance');
    console.log('  npm run dev balance-sheet');
    console.log('  npm run dev list');
    console.log('  npm run dev list-income');
    console.log('');
    console.log('🔧 EDITOR SETUP:');
    console.log('Set your preferred editor: export EDITOR=nvim');
    console.log('Supported: vim, nvim, nano, emacs, code, etc.');
    console.log('');
  }

  private prompt(question: string): Promise<string> {
    return new Promise((resolve) => {
      this.rl.question(question, resolve);
    });
  }

  private promptWithQuitHandler(question: string): Promise<string> {
    return new Promise((resolve) => {
      // Close readline interface to prevent double input
      this.rl.close();

      // Enable raw mode for immediate keypress detection
      if (process.stdin.setRawMode) {
        process.stdin.setRawMode(true);
      }
      process.stdin.resume();

      process.stdout.write(question);

      let inputBuffer = '';
      let isHandled = false; // Prevent double handling

      const cleanup = () => {
        if (isHandled) return;
        isHandled = true;
        
        process.stdin.removeListener('data', onKeypress);
        if (process.stdin.setRawMode) {
          process.stdin.setRawMode(false);
        }
        
        // Restore readline interface
        this.rl = readline.createInterface({
          input: process.stdin,
          output: process.stdout
        });
      };

      const onKeypress = (chunk: Buffer) => {
        if (isHandled) return; // Prevent double handling
        
        const key = chunk.toString();

        // Handle immediate quit on 'q' or 'Q'
        if (key === 'q' || key === 'Q') {
          cleanup();
          console.log('\n📊 Your books are balanced and compliant! 🎯');
          this.close();
          process.exit(0);
        }

        // Handle Enter key (newline)
        if (key === '\r' || key === '\n') {
          cleanup();
          console.log(); // Add newline
          resolve(inputBuffer);
          return;
        }

        // Handle backspace
        if (key === '\u0008' || key === '\u007f') {
          if (inputBuffer.length > 0) {
            inputBuffer = inputBuffer.slice(0, -1);
            process.stdout.write('\b \b'); // Erase character
          }
          return;
        }

        // Handle Ctrl+C
        if (key === '\u0003') {
          cleanup();
          console.log('\n📊 Your books are balanced and compliant! 🎯');
          this.close();
          process.exit(0);
        }

        // Handle printable characters
        if (key.charCodeAt(0) >= 32 && key.charCodeAt(0) <= 126) {
          inputBuffer += key;
          process.stdout.write(key); // Echo the character
        }
      };

      process.stdin.on('data', onKeypress);
    });
  }

  private async trialBalanceMenu(): Promise<void> {
    console.log('\n--- Trial Balance ---');

    let dateStr = await this.prompt('Enter date (YYYY-MM-DD) or press enter for today: ');
    if (!dateStr.trim()) {
      const isoString = new Date().toISOString();
      const parts = isoString.split('T');
      dateStr = parts[0] || isoString;
    }

    try {
      const date = new Date(dateStr + 'T00:00:00');
      const trialBalance = this.ledgerService.generateTrialBalance(date);
      
      console.log(`\nTrial Balance as of ${date.toLocaleDateString()}`);
      console.log('='.repeat(60));
      console.log('Account'.padEnd(40) + 'Debit'.padStart(10) + 'Credit'.padStart(10));
      console.log('-'.repeat(60));
      
      for (const account of trialBalance.accounts) {
        console.log(
          `${account.account_number} ${account.account_name}`.padEnd(40) +
          (account.debit_balance > 0 ? account.debit_balance.toFixed(2) : '').padStart(10) +
          (account.credit_balance > 0 ? account.credit_balance.toFixed(2) : '').padStart(10)
        );
      }
      
      console.log('-'.repeat(60));
      console.log('TOTALS'.padEnd(40) + 
        trialBalance.total_debits.toFixed(2).padStart(10) +
        trialBalance.total_credits.toFixed(2).padStart(10)
      );
      console.log(`\nBalanced: ${trialBalance.is_balanced ? 'YES' : 'NO'}`);
      if (!trialBalance.is_balanced) {
        console.log(`Difference: ${trialBalance.balance_difference.toFixed(2)} SEK`);
      }
    } catch (error) {
      console.log('Error generating trial balance:', error);
    }
  }

  private async balanceSheetMenu(): Promise<void> {
    console.log('\n--- Balance Sheet ---');
    
    let dateStr = await this.prompt('Enter date (YYYY-MM-DD) or press enter for today: ');
    if (!dateStr.trim()) {
      const isoString = new Date().toISOString();
      const parts = isoString.split('T');
      dateStr = parts[0] || isoString;
    }
    
    try {
      const date = new Date(dateStr + 'T00:00:00');
      const balanceSheet = this.ledgerService.generateBalanceSheet(date);
      
      console.log(`\nBalance Sheet as of ${date.toLocaleDateString()}`);
      console.log('='.repeat(50));
      
      console.log('\nASSETS');
      console.log('-'.repeat(30));
      for (const account of balanceSheet.assets.accounts) {
        console.log(`${account.account_number} ${account.account_name}`.padEnd(35) + 
          account.balance.toFixed(2).padStart(12));
      }
      console.log('Total Assets'.padEnd(35) + balanceSheet.total_assets.toFixed(2).padStart(12));
      
      console.log('\nLIABILITIES');
      console.log('-'.repeat(30));
      for (const account of balanceSheet.liabilities.accounts) {
        console.log(`${account.account_number} ${account.account_name}`.padEnd(35) + 
          account.balance.toFixed(2).padStart(12));
      }
      console.log('Total Liabilities'.padEnd(35) + balanceSheet.total_liabilities.toFixed(2).padStart(12));
      
      console.log('\nEQUITY');
      console.log('-'.repeat(30));
      for (const account of balanceSheet.equity.accounts) {
        console.log(`${account.account_number} ${account.account_name}`.padEnd(35) + 
          account.balance.toFixed(2).padStart(12));
      }
      console.log('Total Equity'.padEnd(35) + balanceSheet.total_equity.toFixed(2).padStart(12));
      
      console.log('='.repeat(50));
      console.log('Total Liab. + Equity'.padEnd(35) + 
        balanceSheet.total_liabilities_equity.toFixed(2).padStart(12));
      console.log(`\nBalanced: ${balanceSheet.is_balanced ? 'YES' : 'NO'}`);
      if (!balanceSheet.is_balanced) {
        console.log(`Difference: ${balanceSheet.balance_difference.toFixed(2)} SEK`);
      }
    } catch (error) {
      console.log('Error generating balance sheet:', error);
    }
  }

  private async incomeStatementMenu(): Promise<void> {
    console.log('\n--- Income Statement ---');
    
    const currentYear = new Date().getFullYear();
    const currentMonth = new Date().getMonth() + 1;
    
    const yearStr = await this.prompt(`Enter year (default ${currentYear}): `);
    const monthStr = await this.prompt(`Enter month (1-12, default ${currentMonth}): `);
    
    const year = parseInt(yearStr) || currentYear;
    const month = parseInt(monthStr) || currentMonth;
    
    if (month < 1 || month > 12) {
      console.log('Invalid month. Please enter 1-12.');
      return;
    }
    
    try {
      const startDate = new Date(year, month - 1, 1);
      const endDate = new Date(year, month, 0, 23, 59, 59, 999);
      const incomeStatement = this.ledgerService.generateIncomeStatement(startDate, endDate);
      
      console.log(`\nIncome Statement for ${year}-${month.toString().padStart(2, '0')}`);
      console.log('='.repeat(50));
      
      console.log('\nREVENUE');
      console.log('-'.repeat(30));
      for (const account of incomeStatement.revenue.accounts) {
        console.log(`${account.account_number} ${account.account_name}`.padEnd(35) + 
          account.amount.toFixed(2).padStart(12));
      }
      console.log('Total Revenue'.padEnd(35) + incomeStatement.total_revenue.toFixed(2).padStart(12));
      
      console.log('\nEXPENSES');
      console.log('-'.repeat(30));
      for (const account of incomeStatement.expenses.accounts) {
        console.log(`${account.account_number} ${account.account_name}`.padEnd(35) + 
          account.amount.toFixed(2).padStart(12));
      }
      console.log('Total Expenses'.padEnd(35) + incomeStatement.total_expenses.toFixed(2).padStart(12));
      
      console.log('='.repeat(50));
      console.log('Net Income'.padEnd(35) + incomeStatement.net_income.toFixed(2).padStart(12));
      
    } catch (error) {
      console.log('Error generating income statement:', error);
    }
  }

  private async journalEntriesMenu(): Promise<void> {
    console.log('\n--- Journal Entries ---');
    console.log('1. View all journal entries');
    console.log('2. View posted entries only');
    console.log('3. View draft entries only');
    console.log('4. Search by reference');
    console.log('5. Validation statistics');
    
    const choice = await this.prompt('Choose an option: ');
    
    switch (choice) {
      case '1':
        await this.showJournalEntries('all');
        break;
      case '2':
        await this.showJournalEntries('posted');
        break;
      case '3':
        await this.showJournalEntries('draft');
        break;
      case '4':
        await this.searchJournalEntries();
        break;
      case '5':
        await this.showJournalValidationStats();
        break;
      default:
        console.log('Invalid option.');
    }
  }

  private async showJournalEntries(filter: 'all' | 'posted' | 'draft'): Promise<void> {
    try {
      const entries = await this.journalService.getJournalEntries(
        filter === 'all' ? {} : { status: filter === 'posted' ? JournalEntryStatus.POSTED : JournalEntryStatus.DRAFT }
      );
      
      if (entries.length === 0) {
        console.log('No journal entries found.');
        return;
      }
      
      console.log(`\nFound ${entries.length} journal entries:`);
      console.log('='.repeat(80));
      
      for (const entry of entries) {
        console.log(`\nEntry ${entry.voucher_number} - ${entry.description}`);
        console.log(`Date: ${entry.entry_date.toLocaleDateString()}, Status: ${entry.status}`);
        console.log(`Reference: ${entry.reference || 'N/A'}`);
        console.log('Lines:');
        
        for (const line of entry.lines) {
          const debit = line.debit_amount ? `Dr ${line.debit_amount.toFixed(2)}` : '';
          const credit = line.credit_amount ? `Cr ${line.credit_amount.toFixed(2)}` : '';
          console.log(`  ${line.account_number}: ${line.description} ${debit}${credit}`.trim());
        }
        console.log('-'.repeat(60));
      }
    } catch (error) {
      console.log('Error retrieving journal entries:', error);
    }
  }

  private async searchJournalEntries(): Promise<void> {
    const reference = await this.prompt('Enter reference to search for: ');
    if (!reference.trim()) {
      console.log('Please enter a reference.');
      return;
    }
    
    try {
      const allEntries = await this.journalService.getJournalEntries({});
      const matchingEntries = allEntries.filter(entry => 
        entry.reference && entry.reference.toLowerCase().includes(reference.toLowerCase())
      );
      
      if (matchingEntries.length === 0) {
        console.log(`No journal entries found with reference containing: ${reference}`);
        return;
      }
      
      console.log(`\nFound ${matchingEntries.length} entries with reference containing "${reference}":`);
      console.log('='.repeat(80));
      
      for (const entry of matchingEntries) {
        console.log(`\nEntry ${entry.voucher_number} - ${entry.description}`);
        console.log(`Date: ${entry.entry_date.toLocaleDateString()}, Status: ${entry.status}`);
        console.log(`Reference: ${entry.reference || 'N/A'}`);
        console.log('Lines:');
        
        for (const line of entry.lines) {
          const debit = line.debit_amount ? `Dr ${line.debit_amount.toFixed(2)}` : '';
          const credit = line.credit_amount ? `Cr ${line.credit_amount.toFixed(2)}` : '';
          console.log(`  ${line.account_number}: ${line.description} ${debit}${credit}`.trim());
        }
        console.log('-'.repeat(60));
      }
    } catch (error) {
      console.log('Error searching journal entries:', error);
    }
  }

  private async showJournalValidationStats(): Promise<void> {
    try {
      const incomeStats = await this.incomeService.getValidationStatistics();
      const expenseStats = await this.expenseService.getValidationStatistics();
      
      console.log('\n--- Journal Entry Validation Statistics ---');
      console.log('='.repeat(50));
      
      console.log('\nIncome Journal Entries:');
      console.log(`Total Entries: ${incomeStats.totalEntries}`);
      console.log(`Valid Entries: ${incomeStats.validEntries}`);
      console.log(`Invalid Entries: ${incomeStats.invalidEntries}`);
      console.log(`Total Debits: ${incomeStats.totalDebits.toFixed(2)} SEK`);
      console.log(`Total Credits: ${incomeStats.totalCredits.toFixed(2)} SEK`);
      console.log(`Balance Difference: ${incomeStats.balanceDifference.toFixed(2)} SEK`);
      
      console.log('\nExpense Journal Entries:');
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
      
      console.log('\nOverall Summary:');
      console.log(`Total Entries: ${totalEntries}`);
      console.log(`Valid Entries: ${totalValid} (${((totalValid / totalEntries) * 100).toFixed(1)}%)`);
      console.log(`Invalid Entries: ${totalInvalid}`);
      console.log(`Total Balance Difference: ${totalBalanceDiff.toFixed(2)} SEK`);
      
    } catch (error) {
      console.log('Error retrieving validation statistics:', error);
    }
  }

  private async accountBalancesMenu(): Promise<void> {
    console.log('\n--- Account Balances ---');
    console.log('1. View all account balances');
    console.log('2. Search by account number');
    console.log('3. View accounts by type');
    console.log('4. Account activity report');
    
    const choice = await this.prompt('Choose an option: ');
    
    switch (choice) {
      case '1':
        this.showAllAccountBalances();
        break;
      case '2':
        await this.searchAccountBalance();
        break;
      case '3':
        await this.showAccountsByType();
        break;
      case '4':
        await this.showAccountActivity();
        break;
      default:
        console.log('Invalid option.');
    }
  }

  private showAllAccountBalances(): void {
    try {
      const accounts = this.ledgerService.getAllAccounts();
      const activeAccounts = accounts.filter((acc: any) => 
        acc.current_balance !== 0 || acc.ytd_debit_total !== 0 || acc.ytd_credit_total !== 0
      );
      
      if (activeAccounts.length === 0) {
        console.log('No active accounts found.');
        return;
      }
      
      console.log(`\nActive Account Balances (${activeAccounts.length} accounts):`);
      console.log('='.repeat(80));
      console.log('Account'.padEnd(40) + 'Balance'.padStart(15) + 'YTD Debits'.padStart(15) + 'YTD Credits'.padStart(15));
      console.log('-'.repeat(80));
      
      for (const account of activeAccounts) {
        console.log(
          `${account.account_number} ${account.account_name}`.padEnd(40) +
          account.current_balance.toFixed(2).padStart(15) +
          account.ytd_debit_total.toFixed(2).padStart(15) +
          account.ytd_credit_total.toFixed(2).padStart(15)
        );
      }
    } catch (error) {
      console.log('Error retrieving account balances:', error);
    }
  }

  private async searchAccountBalance(): Promise<void> {
    const accountStr = await this.prompt('Enter account number: ');
    const accountNumber = parseInt(accountStr);
    
    if (isNaN(accountNumber)) {
      console.log('Invalid account number.');
      return;
    }
    
    try {
      const balance = this.ledgerService.getAccountBalance(accountNumber);
      
      if (!balance) {
        console.log(`Account ${accountNumber} not found.`);
        return;
      }
      
      console.log(`\nAccount Balance for ${balance.account_number} - ${balance.account_name}`);
      console.log('='.repeat(60));
      console.log(`Current Balance: ${balance.current_balance.toFixed(2)} SEK`);
      console.log(`Normal Balance: ${balance.normal_balance}`);
      console.log(`YTD Debits: ${balance.ytd_debit_total.toFixed(2)} SEK`);
      console.log(`YTD Credits: ${balance.ytd_credit_total.toFixed(2)} SEK`);
      if (balance.last_transaction_date) {
        console.log(`Last Transaction: ${balance.last_transaction_date.toLocaleDateString()}`);
      }
      console.log(`As of: ${balance.as_of_date.toLocaleDateString()}`);
      
    } catch (error) {
      console.log('Error retrieving account balance:', error);
    }
  }

  private async showAccountsByType(): Promise<void> {
    console.log('\nSelect account type:');
    console.log('1. Assets');
    console.log('2. Liabilities');
    console.log('3. Equity');
    console.log('4. Revenue');
    console.log('5. Expenses');
    
    const choice = await this.prompt('Choose an option: ');
    
    const typeMap: Record<string, string> = {
      '1': 'ASSETS',
      '2': 'LIABILITIES', 
      '3': 'EQUITY',
      '4': 'REVENUE',
      '5': 'EXPENSES'
    };
    
    const accountType = typeMap[choice];
    if (!accountType) {
      console.log('Invalid option.');
      return;
    }
    
    try {
      const accounts = this.ledgerService.getAccountsByType(accountType as any);
      const activeAccounts = accounts.filter((acc: any) => 
        acc.current_balance !== 0 || acc.ytd_debit_total !== 0 || acc.ytd_credit_total !== 0
      );
      
      console.log(`\n${accountType} Accounts with Activity:`);
      console.log('='.repeat(80));
      console.log('Account'.padEnd(40) + 'Balance'.padStart(15) + 'YTD Debits'.padStart(15) + 'YTD Credits'.padStart(15));
      console.log('-'.repeat(80));
      
      for (const account of activeAccounts) {
        console.log(
          `${account.account_number} ${account.account_name}`.padEnd(40) +
          account.current_balance.toFixed(2).padStart(15) +
          account.ytd_debit_total.toFixed(2).padStart(15) +
          account.ytd_credit_total.toFixed(2).padStart(15)
        );
      }
      
      if (activeAccounts.length === 0) {
        console.log('No active accounts of this type found.');
      }
      
    } catch (error) {
      console.log('Error retrieving accounts by type:', error);
    }
  }

  private async showAccountActivity(): Promise<void> {
    const accountStr = await this.prompt('Enter account number: ');
    const accountNumber = parseInt(accountStr);
    
    if (isNaN(accountNumber)) {
      console.log('Invalid account number.');
      return;
    }
    
    const currentYear = new Date().getFullYear();
    const currentMonth = new Date().getMonth() + 1;
    
    const yearStr = await this.prompt(`Enter year (default ${currentYear}): `);
    const monthStr = await this.prompt(`Enter month (1-12, default ${currentMonth}): `);
    
    const year = parseInt(yearStr) || currentYear;
    const month = parseInt(monthStr) || currentMonth;
    
    if (month < 1 || month > 12) {
      console.log('Invalid month. Please enter 1-12.');
      return;
    }
    
    try {
      const startDate = new Date(year, month - 1, 1);
      const endDate = new Date(year, month, 0, 23, 59, 59, 999);
      const activity = this.ledgerService.getAccountActivity(accountNumber, startDate, endDate);
      
      if (!activity) {
        console.log(`Account ${accountNumber} not found.`);
        return;
      }
      
      console.log(`\nAccount Activity for ${activity.account_number} - ${activity.account_name}`);
      console.log(`Period: ${startDate.toLocaleDateString()} to ${endDate.toLocaleDateString()}`);
      console.log('='.repeat(80));
      console.log(`Opening Balance: ${activity.opening_balance.toFixed(2)} SEK`);
      console.log(`Period Debits: ${activity.period_debits.toFixed(2)} SEK`);
      console.log(`Period Credits: ${activity.period_credits.toFixed(2)} SEK`);
      console.log(`Closing Balance: ${activity.closing_balance.toFixed(2)} SEK`);
      console.log(`Transaction Count: ${activity.transactions.length}`);
      
      if (activity.transactions.length > 0) {
        console.log('\nTransactions:');
        console.log('-'.repeat(80));
        console.log('Date'.padEnd(12) + 'Description'.padEnd(30) + 'Debit'.padStart(12) + 'Credit'.padStart(12) + 'Balance'.padStart(12));
        console.log('-'.repeat(80));
        
        for (const transaction of activity.transactions) {
          const debit = transaction.debit_amount > 0 ? transaction.debit_amount.toFixed(2) : '';
          const credit = transaction.credit_amount > 0 ? transaction.credit_amount.toFixed(2) : '';
          
          console.log(
            transaction.transaction_date.toLocaleDateString().padEnd(12) +
            transaction.description.substring(0, 28).padEnd(30) +
            debit.padStart(12) +
            credit.padStart(12) +
            transaction.running_balance.toFixed(2).padStart(12)
          );
        }
      }
      
    } catch (error) {
      console.log('Error retrieving account activity:', error);
    }
  }

  // Journal Entry Editor Methods
  private generateJournalTemplate(existingEntry?: any): string {
    const date = new Date().toISOString().split('T')[0];
    
    // Get common accounts from chart of accounts
    const bankAccount = getAccountByNumber(1930); // Bank Account
    const vatPayableAccount = getAccountByNumber(2630); // VAT Payable
    const salesServiceAccount = getAccountByNumber(3051); // Sales of Services - Sweden
    
    let lines = '';
    if (existingEntry?.lines) {
      existingEntry.lines.forEach((line: any, index: number) => {
        const account = getAccountByNumber(line.account_number);
        const accountName = account ? account.account_name : 'Unknown Account';
        lines += `
Line ${index + 1}:
  Account: ${line.account_number} - ${accountName}
  ${line.debit_amount > 0 ? `Debit: ${line.debit_amount}` : `Credit: ${line.credit_amount}`}
  Description: ${line.description}
  ${line.cost_center ? `Cost Center: ${line.cost_center}` : '# Cost Center: (optional)'}
  ${line.project_code ? `Project: ${line.project_code}` : '# Project: (optional)'}
`;
      });
    } else {
      lines = `
# Example: Selling consulting services for 1000 SEK + 250 SEK VAT

Line 1:
  Account: ${bankAccount?.account_number} - ${bankAccount?.account_name}
  Debit: 1250
  Description: Payment received from client
  # Cost Center: (optional)
  # Project: (optional)

Line 2:
  Account: ${salesServiceAccount?.account_number} - ${salesServiceAccount?.account_name}
  Credit: 1000
  Description: Consulting services revenue
  # Cost Center: (optional)
  # Project: (optional)

Line 3:
  Account: ${vatPayableAccount?.account_number} - ${vatPayableAccount?.account_name}
  Credit: 250
  Description: VAT on consulting services
  # Cost Center: (optional)
  # Project: (optional)

# Add more lines as needed...
# Remember: Total Debits must equal Total Credits
`;
    }

    // Generate common accounts list from chart of accounts
    const commonAccounts = [
      getAccountByNumber(1930), // Bank Account
      getAccountByNumber(1510), // Accounts Receivable
      getAccountByNumber(2440), // Accounts Payable
      getAccountByNumber(2630), // VAT Payable
      getAccountByNumber(1650), // VAT Receivable
      getAccountByNumber(3051), // Sales of Services - Sweden
      getAccountByNumber(6110), // Office Supplies
      getAccountByNumber(6212)  // Telephone
    ].filter(Boolean); // Remove any undefined accounts

    const accountsHelp = commonAccounts
      .map(account => `#   ${account?.account_number} - ${account?.account_name}`)
      .join('\n');

    const template = `# Journal Entry Template
# Lines starting with # are comments and will be ignored
# 
# BASIC INFO:
Date: ${existingEntry?.entry_date?.toISOString().split('T')[0] || date}
Description: ${existingEntry?.description || 'Enter your transaction description'}
Reference: ${existingEntry?.reference || '# Reference: (optional - invoice, receipt number, etc.)'}

# JOURNAL LINES:
# Each line is either a Debit OR Credit (never both)
# Common accounts from chart of accounts:
${accountsHelp}
${lines}
`;
    return template;
  }

  private generateJsonTemplate(existingEntry?: any): string {
    const date = new Date().toISOString().split('T')[0];
    
    if (existingEntry?.lines) {
      // Edit existing entry
      const jsonData = {
        description: existingEntry.description,
        date: existingEntry.entry_date.toISOString().split('T')[0],
        reference: existingEntry.reference || "",
        lines: existingEntry.lines.map((line: any) => ({
          account: line.account_number,
          ...(line.debit_amount > 0 ? { debit: line.debit_amount } : { credit: line.credit_amount }),
          description: line.description,
          ...(line.cost_center && { cost_center: line.cost_center }),
          ...(line.project_code && { project_code: line.project_code })
        }))
      };
      
      return JSON.stringify(jsonData, null, 2);
    }
    
    // Get accounts for template
    const bankAccount = getAccountByNumber(1930); // Bank Account
    const salesServiceAccount = getAccountByNumber(3051); // Sales of Services - Sweden
    const vatPayableAccount = getAccountByNumber(2630); // VAT Payable

    // New entry template
    const template = {
      description: "Enter your transaction description",
      date: date,
      reference: "", // Optional
      lines: [
        {
          account: bankAccount?.account_number || 1930,
          debit: 1250,
          description: "Bank deposit"
        },
        {
          account: salesServiceAccount?.account_number || 3051, 
          credit: 1000,
          description: "Sales revenue"
        },
        {
          account: vatPayableAccount?.account_number || 2630,
          credit: 250,
          description: "Output VAT"
        }
      ]
    };
    
    const jsonString = JSON.stringify(template, null, 2);
    
    // Generate comments with real account data
    const bankAccountComment = bankAccount ? `//   ${bankAccount.account_number} - ${bankAccount.account_name}` : '//   1930 - Bank Account';
    const accountsReceivableComment = getAccountByNumber(1510) ? `//   ${getAccountByNumber(1510)?.account_number} - ${getAccountByNumber(1510)?.account_name}` : '//   1510 - Accounts Receivable';
    const accountsPayableComment = getAccountByNumber(2440) ? `//   ${getAccountByNumber(2440)?.account_number} - ${getAccountByNumber(2440)?.account_name}` : '//   2440 - Accounts Payable';
    const vatPayableComment = vatPayableAccount ? `//   ${vatPayableAccount.account_number} - ${vatPayableAccount.account_name}` : '//   2630 - VAT Payable';
    const vatReceivableComment = getAccountByNumber(1650) ? `//   ${getAccountByNumber(1650)?.account_number} - ${getAccountByNumber(1650)?.account_name}` : '//   1650 - VAT Receivable';
    const salesServiceComment = salesServiceAccount ? `//   ${salesServiceAccount.account_number} - ${salesServiceAccount.account_name}` : '//   3051 - Sales of Services';
    const officeSuppliesComment = getAccountByNumber(6110) ? `//   ${getAccountByNumber(6110)?.account_number} - ${getAccountByNumber(6110)?.account_name}` : '//   6110 - Office Supplies';

    return `// Journal Entry JSON Template
// Edit the values below and save the file
// Rules: 
// - Each line must have either "debit" OR "credit" (not both)
// - Total debits must equal total credits
// - All amounts in SEK
//
// Common accounts from chart of accounts:
${bankAccountComment}
${accountsReceivableComment}
${accountsPayableComment}
${vatPayableComment}
${vatReceivableComment}
${salesServiceComment}
${officeSuppliesComment}

${jsonString}`;
  }


  private async openEditor({ content, extension }: TemplateFile): Promise<string | null> {
    const editor = process.env.EDITOR || "nano";
    const tempDir = os.tmpdir();
    const tempFile = path.join(tempDir, `journal-entry-${Date.now()}.${extension}`);
  
    try {
      fs.writeFileSync(tempFile, content, "utf8");
      console.log(`Opening ${editor}... (save and exit when done)`);
      this.rl.close();
      
      process.stdin.pause();
      
      await new Promise<void>((resolve, reject) => {
        const child = spawn(editor, [tempFile], {
          stdio: "inherit", // Editor gets direct terminal access
          env: process.env
        });
  
        child.on("exit", (code) => {
          this.rl = readline.createInterface({
            input: process.stdin,
            output: process.stdout
          });
          
          process.stdin.resume();
          
          code === 0 ? resolve() : reject(new Error(`editor exited with ${code}`));
        });
        
        child.on("error", (error) => {
          this.rl = readline.createInterface({
            input: process.stdin,
            output: process.stdout
          });
          
          process.stdin.resume();
          reject(error);
        });
      });
  
      console.log("Processing journal entry...\n");
  
      const editedContent = fs.readFileSync(tempFile, "utf8");
      fs.unlinkSync(tempFile);
      return editedContent;
    } catch (err) {
      if (fs.existsSync(tempFile)) fs.unlinkSync(tempFile);
      console.error("Error opening editor:", err);
      return null;
    }
  }

  private parseJournalTemplate(content: string): JournalEntryCreateInput | null {
    try {
      const lines = content.split('\n');
      
      let entryDate = new Date();
      let description = 'Manual Journal Entry';
      let reference: string | undefined;
      const journalLines: JournalEntryLineInput[] = [];

      // Parse header fields
      let currentLine: Partial<JournalEntryLineInput> = {};
      
      for (const rawLine of lines) {
        const cleanLine = rawLine.trim();
        
        // Skip comments and empty lines
        if (!cleanLine || cleanLine.startsWith('#')) continue;
        
        // Parse header fields
        if (cleanLine.startsWith('Date:')) {
          const DATE_PREFIX = 'Date:';
          const dateValue = cleanLine.slice(DATE_PREFIX.length).trim();
          entryDate = new Date(dateValue + 'T00:00:00');
        } 
        else if (cleanLine.startsWith('Description:') && !currentLine.account_number) {
          // Only parse as main description if we're not inside a journal line
          const DESCRIPTION_PREFIX = 'Description:';
          const descriptionValue = cleanLine.slice(DESCRIPTION_PREFIX.length).trim();
          if (descriptionValue) {
            // Use the provided description, even if it's the placeholder
            description = descriptionValue;
          }
        } 
        else if (cleanLine.startsWith('Reference:')) {
          const REFERENCE_PREFIX = 'Reference:';
          let referenceValue = cleanLine.slice(REFERENCE_PREFIX.length).trim();
          // Handle comment-style references like "# Reference: ..."
          if (referenceValue.startsWith('#')) {
            referenceValue = referenceValue.slice(1).trim();
          }
          // Only set if not empty and not just a comment placeholder
          if (referenceValue && !referenceValue.startsWith('(optional') && referenceValue !== 'Reference:') {
            reference = referenceValue;
          }
        }
        // Parse journal entry lines in new format
        else if (cleanLine.startsWith('Line ') && cleanLine.includes(':')) {
          // Save previous line if complete
          if (currentLine.account_number && currentLine.description && 
              (currentLine.debit_amount || currentLine.credit_amount)) {
            journalLines.push(currentLine as JournalEntryLineInput);
          }
          // Start new line
          currentLine = {};
        }
        else if (cleanLine.startsWith('Account:')) {
          const ACCOUNT_PREFIX = 'Account:';
          const accountText = cleanLine.slice(ACCOUNT_PREFIX.length).trim();
          const accountNumberRegex = /^(\d+)/;
          const regexMatch = accountText.match(accountNumberRegex);
          
          if (regexMatch) {
            const [_fullMatch, accountNumberString] = regexMatch;  // Destructuring with clear names
            if (accountNumberString) {  // Make sure we actually captured the account number
              const accountNumber = parseInt(accountNumberString);
              if (!isNaN(accountNumber)) {
                currentLine.account_number = accountNumber;
              }
            }
          }
        }
        else if (cleanLine.startsWith('Debit:')) {
          const DEBIT_PREFIX = 'Debit:';
          const debitText = cleanLine.slice(DEBIT_PREFIX.length).trim();
          const debitAmount = parseFloat(debitText);
          if (!isNaN(debitAmount)) {
            currentLine.debit_amount = debitAmount;
          }
        }
        else if (cleanLine.startsWith('Credit:')) {
          const CREDIT_PREFIX = 'Credit:';
          const creditText = cleanLine.slice(CREDIT_PREFIX.length).trim();
          const creditAmount = parseFloat(creditText);
          if (!isNaN(creditAmount)) {
            currentLine.credit_amount = creditAmount;
          }
        }
        else if (cleanLine.startsWith('Description:') && currentLine.account_number) {
          // Only parse as line description if we're inside a journal line (have account_number)
          const DESCRIPTION_PREFIX = 'Description:';
          const descriptionText = cleanLine.slice(DESCRIPTION_PREFIX.length).trim();
          if (descriptionText) {
            currentLine.description = descriptionText;
          }
        }
        else if (cleanLine.startsWith('Cost Center:')) {
          const COST_CENTER_PREFIX = 'Cost Center:';
          const costCenterText = cleanLine.slice(COST_CENTER_PREFIX.length).trim();
          if (costCenterText) {
            currentLine.cost_center = costCenterText;
          }
        }
        else if (cleanLine.startsWith('Project:')) {
          const PROJECT_PREFIX = 'Project:';
          const projectText = cleanLine.slice(PROJECT_PREFIX.length).trim();
          if (projectText) {
            currentLine.project_code = projectText;
          }
        }
      }
      
      // Don't forget the last line
      if (currentLine.account_number && currentLine.description && 
          (currentLine.debit_amount || currentLine.credit_amount)) {
        journalLines.push(currentLine as JournalEntryLineInput);
      }

      if (journalLines.length === 0) {
        console.log('❌ No valid journal entry lines found in template');
        console.log('Make sure you have at least one complete line with Account, Debit/Credit, and Description');
        return null;
      }

      const result: JournalEntryCreateInput = {
        entry_date: entryDate,
        description,
        lines: journalLines,
        created_by: 'console-user'
      };
      
      if (reference) result.reference = reference;
      
      return result;
    } catch (error) {
      console.log(`❌ Error parsing journal template: ${error}`);
      return null;
    }
  }


  private parseJsonTemplate(content: string): JournalEntryCreateInput | null {
    return this.jsonParser.parse(content);
  }

  private async createManualJournalEntryMenu(): Promise<void> {
    console.log('\n--- Create Manual Journal Entry ---');
    console.log('Choose template format:');
    console.log('1. User-friendly format (recommended)');
    console.log('2. JSON format');
    
    const formatChoice = await this.prompt('Select format (1 or 2): ');
    
    const template: TemplateFile = { content: '', extension: '' };
    if (formatChoice.trim() === '2') {
      template.content = this.generateJsonTemplate();
      template.extension = "json";
      console.log('Opening editor with JSON template...');
    } else {
      template.content = this.generateJournalTemplate();
      template.extension = "txt";
      console.log('Opening editor with user-friendly template...');
    }
    
    const editedContent = await this.openEditor(template);
    
    if (!editedContent) {
      console.log('❌ Journal entry creation cancelled');
      return;
    }

    // Determine format and parse accordingly
    let journalInput: JournalEntryCreateInput | null;
    if (formatChoice.trim() === '2') {
      journalInput = this.parseJsonTemplate(editedContent);
    } else {
      journalInput = this.parseJournalTemplate(editedContent);
    }
    
    if (!journalInput) {
      return;
    }

    try {
      // Create the journal entry (service will handle validation)
      const journalEntry = await this.journalService.createJournalEntry(journalInput);
      
      console.log('\n✅ Journal entry created successfully!');
      console.log(`   Voucher: ${journalEntry.voucher_number}`);
      console.log(`   Description: ${journalEntry.description}`);
      console.log(`   Status: ${journalEntry.status}`);
      console.log(`   Total Amount: ${journalEntry.total_amount.toFixed(2)} SEK`);
      console.log(`   Lines: ${journalEntry.lines.length}`);
      
      // Show the lines
      console.log('\n📊 Journal Entry Lines:');
      journalEntry.lines.forEach(line => {
        if (line.debit_amount > 0) {
          console.log(`   DR ${line.account_number} - ${line.account_name}: ${line.debit_amount.toFixed(2)} SEK`);
        } else {
          console.log(`   CR ${line.account_number} - ${line.account_name}: ${line.credit_amount.toFixed(2)} SEK`);
        }
        if (line.description !== journalEntry.description) {
          console.log(`      ${line.description}`);
        }
      });
      
      // Ask if they want to post it immediately
      const postNow = await this.prompt('\nWould you like to post this entry now? (y/N): ');
      if (postNow.toLowerCase() === 'y') {
        try {
          const postedEntry = await this.journalService.postJournalEntry(journalEntry.journal_id, 'console-user');
          await this.ledgerService.postJournalEntry(postedEntry, 'console-user');
          console.log('✅ Journal entry posted to ledger successfully!');
        } catch (error) {
          console.log(`❌ Error posting journal entry: ${error}`);
        }
      } else {
        console.log('📝 Journal entry saved as draft. Use "Post Journal Entry" menu to post later.');
      }

    } catch (error) {
      console.log(`❌ Error creating journal entry: ${error}`);
    }
  }

  private async editDraftJournalEntryMenu(): Promise<void> {
    console.log('\n--- Edit Draft Journal Entry ---');
    
    // Get all draft entries
    const draftEntries = await this.journalService.getJournalEntries({ status: JournalEntryStatus.DRAFT });
    
    if (draftEntries.length === 0) {
      console.log('No draft journal entries found.');
      return;
    }

    console.log('Available draft entries:');
    const entryToEdit = await this.selectFromList(
      draftEntries,
      (entry) => `${entry.voucher_number} - ${entry.description} (${entry.total_amount.toFixed(2)} SEK)`,
      'Select entry to edit (number): '
    );

    if (!entryToEdit) {
      return; // User pressed Enter or invalid selection - return to main menu
    }
    
    console.log(`Editing: ${entryToEdit.voucher_number}`);
    console.log('Choose template format:');
    console.log('1. User-friendly format');
    console.log('2. JSON format');
    
    const formatChoice = await this.prompt('Select format (1 or 2): ');
    
    const template: TemplateFile = { content: '', extension: '' };
    if (formatChoice.trim() === '2') {
      template.content = this.generateJsonTemplate();
      template.extension = "json";
      console.log('Opening editor with JSON template...');
    } else {
      template.content = this.generateJournalTemplate();
      template.extension = "txt";
      console.log('Opening editor with user-friendly template...');
    }

    const editedContent = await this.openEditor(template);

    if (!editedContent) {
      console.log('❌ Journal entry editing cancelled');
      return;
    }

    // Parse according to selected format
    let journalInput: JournalEntryCreateInput | null;
    if (formatChoice.trim() === '2') {
      journalInput = this.parseJsonTemplate(editedContent);
    } else {
      journalInput = this.parseJournalTemplate(editedContent);
    }
    
    if (!journalInput) {
      return;
    }

    try {
      // Update the entry
      const updateInput: JournalEntryUpdateInput = {
        journal_id: entryToEdit.journal_id,
        modified_by: 'console-user'
      };
      
      if (journalInput.description !== entryToEdit.description) {
        updateInput.description = journalInput.description;
      }
      if (journalInput.reference) {
        updateInput.reference = journalInput.reference;
      }
      if (journalInput.lines) {
        updateInput.lines = journalInput.lines;
      }

      const updatedEntry = await this.journalService.updateJournalEntry(updateInput);
      
      console.log('\n✅ Journal entry updated successfully!');
      console.log(`   Voucher: ${updatedEntry.voucher_number}`);
      console.log(`   Description: ${updatedEntry.description}`);
      console.log(`   Total Amount: ${updatedEntry.total_amount.toFixed(2)} SEK`);

    } catch (error) {
      console.log(`❌ Error updating journal entry: ${error}`);
    }
  }

  private async postJournalEntryMenu(): Promise<void> {
    console.log('\n--- Post Journal Entry ---');
    
    // Get all draft entries
    const draftEntries = await this.journalService.getJournalEntries({ status: JournalEntryStatus.DRAFT });
    
    if (draftEntries.length === 0) {
      console.log('No draft journal entries found to post.');
      return;
    }

    console.log('Available draft entries:');
    const entryToPost = await this.selectFromList(
      draftEntries,
      (entry) => `${entry.voucher_number} - ${entry.description} (${entry.total_amount.toFixed(2)} SEK)`,
      'Select entry to post (number): '
    );

    if (!entryToPost) {
      return; // User pressed Enter or invalid selection - return to main menu
    }
    
    console.log(`\nPosting: ${entryToPost.voucher_number} - ${entryToPost.description}`);
    console.log(`Amount: ${entryToPost.total_amount.toFixed(2)} SEK`);
    
    const confirm = await this.prompt('Are you sure you want to post this entry? (y/n): ');
    if (confirm.toLowerCase() !== 'y') {
      console.log('Posting cancelled.');
      return;
    }

    try {
      const postedEntry = await this.journalService.postJournalEntry(entryToPost.journal_id, 'console-user');
      await this.ledgerService.postJournalEntry(postedEntry, 'console-user');
      
      console.log('\n✅ Journal entry posted successfully!');
      console.log(`   Status: ${postedEntry.status}`);
      console.log(`   Posted to ledger and updated account balances`);

    } catch (error) {
      console.log(`❌ Error posting journal entry: ${error}`);
    }
  }

  private async reverseJournalEntryMenu(): Promise<void> {
    console.log('\n--- Reverse Journal Entry ---');
    
    // Get all posted entries
    const postedEntries = await this.journalService.getJournalEntries({ status: JournalEntryStatus.POSTED });
    const reversibleEntries = postedEntries.filter(entry => !entry.is_reversed);
    
    if (reversibleEntries.length === 0) {
      console.log('No posted journal entries available for reversal.');
      return;
    }

    console.log('Available entries for reversal:');
    const entryToReverse = await this.selectFromList(
      reversibleEntries,
      (entry) => `${entry.voucher_number} - ${entry.description} (${entry.total_amount.toFixed(2)} SEK)\n   Date: ${entry.entry_date.toLocaleDateString()}`,
      'Select entry to reverse (number): '
    );

    if (!entryToReverse) {
      return; // User pressed Enter or invalid selection - return to main menu
    }
    
    console.log(`\n⚠️ REVERSING: ${entryToReverse.voucher_number} - ${entryToReverse.description}`);
    console.log(`Amount: ${entryToReverse.total_amount.toFixed(2)} SEK`);
    console.log(`Original Date: ${entryToReverse.entry_date.toLocaleDateString()}`);
    
    const reason = await this.prompt('Enter reason for reversal: ');
    if (!reason.trim()) {
      console.log('Reversal reason is required.');
      return;
    }
    
    const confirm = await this.prompt('Are you sure you want to reverse this entry? This cannot be undone. (y/n): ');
    if (confirm.toLowerCase() !== 'y') {
      console.log('Reversal cancelled.');
      return;
    }

    try {
      const reversalEntry = await this.journalService.reverseJournalEntry(
        entryToReverse.journal_id, 
        'console-user',
        reason.trim()
      );
      
      await this.ledgerService.postJournalEntry(reversalEntry, 'console-user');
      
      console.log('\n✅ Journal entry reversed successfully!');
      console.log(`   Original Entry: ${entryToReverse.voucher_number} (marked as reversed)`);
      console.log(`   Reversal Entry: ${reversalEntry.voucher_number}`);
      console.log(`   Reason: ${reason.trim()}`);

    } catch (error) {
      console.log(`❌ Error reversing journal entry: ${error}`);
    }
  }

  private async sieExportMenu(): Promise<void> {
    console.log('\n--- SIE Export (Swedish Tax Authority) ---');
    console.log('Export accounting data in SIE format for Skatteverket submission');
    console.log('or import into other Swedish accounting software.');
    console.log('');
    
    try {
      // Get export parameters
      const currentYear = new Date().getFullYear();
      
      const yearStr = await this.prompt(`Enter year (default ${currentYear}): `);
      const year = parseInt(yearStr) || currentYear;
      
      const versionStr = await this.prompt('Enter SIE version (1-5, default 4): ');
      const version = parseInt(versionStr) || 4;
      
      if (![1, 2, 3, 4, 5].includes(version)) {
        console.log('❌ Invalid SIE version. Must be 1, 2, 3, 4, or 5.');
        return;
      }
      
      // Set date range
      const startDate = new Date(year, 0, 1); // January 1
      const endDate = new Date(year, 11, 31); // December 31
      
      console.log('');
      console.log(`📅 Export Period: ${startDate.toLocaleDateString()} - ${endDate.toLocaleDateString()}`);
      console.log(`📄 SIE Version: Type ${version}`);
      
      if (version !== 4) {
        console.log('⚠️  Note: Only SIE Type 4 is currently implemented.');
        console.log('   Other versions will be available in future updates.');
        if (version !== 4) {
          const useType4 = await this.prompt('Use SIE Type 4 instead? (y/n): ');
          if (useType4.toLowerCase() !== 'y') {
            console.log('Export cancelled.');
            return;
          }
        }
      }
      
      console.log('');
      const confirm = await this.prompt('Proceed with SIE export? (y/n): ');
      if (confirm.toLowerCase() !== 'y') {
        console.log('Export cancelled.');
        return;
      }
      
      console.log('');
      console.log('⏳ Starting SIE export...');
      
      // Create SIE service
      const sieService = SIEServiceFactory.createExportService(
        this.ledgerService,
        this.journalService
      );
      
      // Export with progress
      const result = await sieService.exportWithProgress({
        version: SIEVersion.TYPE_4, // Force Type 4 for now
        encoding: SIEEncoding.UTF8,
        dateRange: { startDate, endDate },
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      }, (stage: string, percentage: number) => {
        const progress = '█'.repeat(Math.floor(percentage / 5));
        const empty = '░'.repeat(20 - Math.floor(percentage / 5));
        process.stdout.write(`\r🔄 ${stage.padEnd(25)} [${progress}${empty}] ${percentage.toFixed(0)}%`);
      });
      
      console.log('\n'); // New line after progress
      
      if (result.success) {
        // Create exports directory if it doesn't exist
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
        console.log(`   📊 Accounts: ${result.metadata.accountCount}`);
        console.log(`   📋 Vouchers: ${result.metadata.voucherCount}`);
        console.log(`   💱 Transactions: ${result.metadata.transactionCount}`);
        
        if (result.warnings.length > 0) {
          console.log('');
          console.log('⚠️  Warnings:');
          result.warnings.forEach(warning => {
            console.log(`   • ${warning}`);
          });
        }
        
        console.log('');
        console.log('💡 This SIE file is ready for:');
        console.log('   • Import into Fortnox, Visma, or other accounting software');
        console.log('   • Submission to Skatteverket (Swedish Tax Authority)');
        console.log('   • Backup and archival purposes');
        
      } else {
        console.log('❌ SIE export failed');
      }
      
    } catch (error) {
      console.log('❌ SIE export error:', error instanceof Error ? error.message : error);
      
      if (error instanceof Error && error.message.includes('not yet implemented')) {
        console.log('');
        console.log('📝 Note: Currently only SIE Type 4 exports are supported.');
        console.log('   Other SIE versions will be added in future updates.');
      }
    }
  }

  private async selectFromList<T>(
    items: T[], 
    displayFn: (item: T, index: number) => string,
    prompt: string
  ): Promise<T | undefined> {
    if (items.length === 0) {
      return undefined;
    }

    items.forEach((item, index) => {
      console.log(`${index + 1}. ${displayFn(item, index)}`);
    });

    const choiceStr = await this.prompt(prompt);
    
    // Handle empty input - return null to indicate return to menu
    if (choiceStr.trim() === '') {
      return undefined;
    }
    
    const choice = parseInt(choiceStr) - 1;

    if (isNaN(choice) || choice < 0 || choice >= items.length) {
      console.log('Invalid selection.');
      return undefined;
    }

    return items[choice];
  }

  private close(): void {
    this.rl.close();
  }
}

export type TemplateFile = { content: string; extension: string }

