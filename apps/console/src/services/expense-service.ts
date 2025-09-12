import { 
  BusinessExpense, 
  ExpenseCategory, 
  Currency,
  JournalEntryService,
  journalEntryService,
  JournalEntry,
  JournalEntryCreateInput,
  JournalEntryStatus,
  LedgerService,
  ledgerService
} from '@accounting/model';
import { calculateVat } from '../utils/vat-calculator.js';

export interface CreateExpenseOptions {
  amount: number;
  category: ExpenseCategory;
  description: string;
  currency?: Currency;
  vendor_name?: string;
  business_percentage?: number;
  vat_included?: boolean;
  country?: string;
  reference?: string;
}

export class ExpenseService {
  private expenses: Map<string, BusinessExpense> = new Map();
  private journalService: JournalEntryService;
  private ledgerService: LedgerService;

  constructor(journalService?: JournalEntryService, ledgerService?: LedgerService) {
    this.journalService = journalService || journalEntryService;
    this.ledgerService = ledgerService!; // Must be provided
  }

  async createExpense(options: CreateExpenseOptions, userId: string = 'console-user'): Promise<{
    expense: BusinessExpense;
    journalEntry: JournalEntry;
  }> {
    const {
      amount,
      category,
      description,
      currency = Currency.SEK,
      vendor_name,
      business_percentage = 100,
      vat_included = true,
      country = 'SE',
      reference
    } = options;

    // Calculate VAT
    let vat_amount = 0;
    let vat_rate = 0;
    let net_amount = amount;

    if (vat_included && country === 'SE') {
      const vatCalc = calculateVat(amount, country);
      vat_amount = vatCalc.vat_amount;
      vat_rate = vatCalc.vat_rate;
      net_amount = vatCalc.net_amount;
    }

    const expense_id = `exp_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`;
    const account_number = this.getAccountNumber(category);

    // Create the business expense record
    const expense: BusinessExpense = {
      expense_id,
      category,
      description,
      amount: net_amount,
      currency,
      sek_amount: currency === Currency.SEK ? net_amount : net_amount, // TODO: Add currency conversion
      expense_date: new Date(),
      payment_method: 'company_card',
      business_percentage,
      vat_amount,
      vat_rate,
      is_recurring: false,
      account_number,
      notes: 'Added via console application',
      ...(vendor_name && { vendor_name })
    };

    // Create double-entry journal entry
    const journalInput: JournalEntryCreateInput = {
      entry_date: expense.expense_date,
      description: `Expense: ${description}`,
      reference: reference || expense_id,
      created_by: userId,
      lines: []
    };

    // Expense account (debit)
    const expenseLine: any = {
      account_number: account_number,
      debit_amount: net_amount,
      description: description
    };
    if (country === 'SE') expenseLine.vat_code = 'SE_25';
    journalInput.lines.push(expenseLine);

    // VAT receivable (debit) - if VAT applies
    if (vat_amount > 0) {
      journalInput.lines.push({
        account_number: 1650, // Momsfordran (VAT receivable)
        debit_amount: vat_amount,
        description: `Input VAT on ${description}`,
        vat_code: 'INPUT_VAT',
        vat_amount: vat_amount
      });
    }

    // Accounts payable or bank account (credit)
    const creditAccount = vendor_name ? 2440 : 1930; // Leverantörsskulder or Checkräkningskonto
    const creditAccountName = vendor_name ? 'Accounts Payable' : 'Bank Account';
    journalInput.lines.push({
      account_number: creditAccount,
      credit_amount: amount, // Full amount including VAT
      description: `Payment for ${description}${vendor_name ? ` to ${vendor_name}` : ''}`
    });

    // Create and post the journal entry
    const journalEntry = await this.journalService.createJournalEntry(journalInput);
    const postedEntry = await this.journalService.postJournalEntry(journalEntry.journal_id, userId);

    // Post to ledger
    await this.ledgerService.postJournalEntry(postedEntry, userId);

    // Store the expense
    this.expenses.set(expense_id, expense);

    return {
      expense,
      journalEntry: postedEntry
    };
  }

  getExpenses(): BusinessExpense[] {
    return Array.from(this.expenses.values());
  }

  getExpense(expenseId: string): BusinessExpense | undefined {
    return this.expenses.get(expenseId);
  }

  getExpensesByCategory(category: ExpenseCategory): BusinessExpense[] {
    return this.getExpenses().filter(expense => expense.category === category);
  }

  getExpensesByDateRange(startDate: Date, endDate: Date): BusinessExpense[] {
    return this.getExpenses().filter(expense => 
      expense.expense_date >= startDate && expense.expense_date <= endDate
    );
  }

  getTotalExpenses(): number {
    return this.getExpenses().reduce((total, expense) => total + expense.sek_amount, 0);
  }

  getTotalVat(): number {
    return this.getExpenses().reduce((total, expense) => total + (expense.vat_amount || 0), 0);
  }

  generateMonthlySummary(year: number, month: number): {
    total_expenses: number;
    total_vat: number;
    by_category: Record<ExpenseCategory, number>;
    expense_count: number;
  } {
    const startDate = new Date(year, month - 1, 1);
    const endDate = new Date(year, month, 0, 23, 59, 59, 999);
    
    const monthlyExpenses = this.getExpensesByDateRange(startDate, endDate);
    
    const by_category = {} as Record<ExpenseCategory, number>;
    let total_expenses = 0;
    let total_vat = 0;

    for (const expense of monthlyExpenses) {
      total_expenses += expense.sek_amount;
      total_vat += expense.vat_amount || 0;
      
      if (!by_category[expense.category]) {
        by_category[expense.category] = 0;
      }
      by_category[expense.category] += expense.sek_amount;
    }

    return {
      total_expenses,
      total_vat,
      by_category,
      expense_count: monthlyExpenses.length
    };
  }

  /**
   * Gets all journal entries related to expenses
   */
  async getExpenseJournalEntries(): Promise<JournalEntry[]> {
    const allEntries = await this.journalService.getJournalEntries({
      status: JournalEntryStatus.POSTED
    });

    // Filter for expense-related entries
    return allEntries.filter((entry: any) => 
      entry.description.toLowerCase().includes('expense') ||
      entry.lines.some((line: any) => line.account_number >= 6000 && line.account_number <= 8999)
    );
  }

  /**
   * Reverse an expense by creating a reversing journal entry
   */
  async reverseExpense(expenseId: string, reason: string, userId: string = 'console-user'): Promise<JournalEntry> {
    const expense = this.getExpense(expenseId);
    if (!expense) {
      throw new Error(`Expense not found: ${expenseId}`);
    }

    // Find the related journal entry
    const expenseEntries = await this.getExpenseJournalEntries();
    const relatedEntry = expenseEntries.find(entry => 
      entry.reference === expenseId || entry.reference === expense.expense_id
    );

    if (!relatedEntry) {
      throw new Error(`No journal entry found for expense: ${expenseId}`);
    }

    // Create reversing entry
    const reversingEntry = await this.journalService.reverseJournalEntry(
      relatedEntry.journal_id,
      userId,
      `Expense reversal: ${reason}`
    );

    // Remove expense from our records
    this.expenses.delete(expenseId);

    return reversingEntry;
  }

  private getAccountNumber(category: ExpenseCategory): number {
    // Swedish BAS (Baskontoplan) account numbers
    const accountMappings: Record<ExpenseCategory, number> = {
      office_supplies: 6110, // Kontorsmaterial
      travel: 6250,          // Resor
      meals: 6420,           // Representation
      marketing: 6110,       // Marknadsföring  
      software: 6212,        // Programvara
      equipment: 6300,       // Inventarier
      rent: 6911,            // Lokalhyra
      utilities: 6970,       // Övriga lokalkostnader
      phone: 6212,           // Telekommunikation
      internet: 6212,        // Internet
      insurance: 6910,       // Försäkringar
      consulting: 6330,      // Konsulttjänster
      legal: 6340,           // Juridiska tjänster
      accounting: 6350,      // Redovisningstjänster
      bank_fees: 6570,       // Bankavgifter
      other: 6590            // Övriga rörelsekostnader
    };

    return accountMappings[category] || 6590; // Default to "Övriga rörelsekostnader"
  }

  /**
   * Get validation statistics for all expense journal entries
   */
  async getValidationStatistics(): Promise<{
    totalEntries: number;
    validEntries: number;
    invalidEntries: number;
    totalDebits: number;
    totalCredits: number;
    balanceDifference: number;
  }> {
    const expenseEntries = await this.getExpenseJournalEntries();
    let totalDebits = 0;
    let totalCredits = 0;
    let validEntries = 0;
    let invalidEntries = 0;

    for (const entry of expenseEntries) {
      const validation = await this.journalService.validateJournalEntry(entry);
      
      if (validation.is_valid) {
        validEntries++;
      } else {
        invalidEntries++;
      }
      
      totalDebits += validation.total_debits;
      totalCredits += validation.total_credits;
    }

    return {
      totalEntries: expenseEntries.length,
      validEntries,
      invalidEntries,
      totalDebits,
      totalCredits,
      balanceDifference: Math.abs(totalDebits - totalCredits)
    };
  }
}