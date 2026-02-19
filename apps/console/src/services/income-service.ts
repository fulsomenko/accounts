import {
  IncomeEntry,
  IncomeCreateInput,
  IncomeUpdateInput,
  IncomeSummary,
  IncomeCategory,
  getAccountForIncomeCategory,
  getVatRateForIncomeCategory,
  JournalEntryService,
  journalEntryService,
  JournalEntry,
  JournalEntryCreateInput,
  JournalEntryStatus,
  LedgerService,
  ledgerService,
  ImmutabilityViolationError,
  RetentionPolicyService,
  retentionPolicyService
} from '@accounting/model';
import { v4 as uuidv4 } from 'uuid';

export class IncomeService {
  private incomes: Map<string, IncomeEntry> = new Map();
  private journalService: JournalEntryService;
  private ledgerService: LedgerService;

  constructor(journalService?: JournalEntryService, ledgerService?: LedgerService) {
    this.journalService = journalService || journalEntryService;
    this.ledgerService = ledgerService!; // Must be provided
  }

  async createIncome(input: IncomeCreateInput, userId: string = 'console-user'): Promise<{
    income: IncomeEntry;
    journalEntry: JournalEntry;
  }> {
    const now = new Date();
    const account_number = getAccountForIncomeCategory(input.category);
    const vat_rate = getVatRateForIncomeCategory(input.category);
    
    // Calculate VAT and gross amounts
    const vat_amount = input.amount * vat_rate;
    const sek_amount = input.amount + vat_amount;
    const income_id = uuidv4();

    const income: IncomeEntry = {
      income_id,
      amount: input.amount,
      sek_amount,
      vat_amount,
      vat_rate,
      category: input.category,
      description: input.description,
      account_number,
      income_date: now,
      currency: input.currency || 'SEK',
      ...(input.exchange_rate !== undefined && { exchange_rate: input.exchange_rate }),
      ...(input.customer_id !== undefined && { customer_id: input.customer_id }),
      ...(input.invoice_number !== undefined && { invoice_number: input.invoice_number }),
      ...(input.payment_date !== undefined && { payment_date: input.payment_date }),
      ...(input.payment_method !== undefined && { payment_method: input.payment_method }),
      ...(input.notes !== undefined && { notes: input.notes }),
      created_at: now,
      updated_at: now
    };

    // Create double-entry journal entry
    const journalInput: JournalEntryCreateInput = {
      entry_date: income.income_date,
      description: `Income: ${input.description}`,
      reference: input.invoice_number || income_id,
      created_by: userId,
      lines: []
    };

    // Bank account or accounts receivable (debit)
    const debitAccount = input.customer_id ? 1510 : 1930; // Kundfordringar or Checkräkningskonto
    journalInput.lines.push({
      account_number: debitAccount,
      debit_amount: sek_amount, // Full amount including VAT
      description: `Receipt for ${input.description}${input.customer_id ? ` from customer ${input.customer_id}` : ''}`
    });

    // Revenue account (credit)
    const revenueLine: any = {
      account_number: account_number,
      credit_amount: input.amount,
      description: input.description
    };
    const vatCode = this.getVatCode(input.category);
    if (vatCode) revenueLine.vat_code = vatCode;
    journalInput.lines.push(revenueLine);

    // VAT payable (credit) - if VAT applies
    if (vat_amount > 0) {
      journalInput.lines.push({
        account_number: 2630, // Mervärdesskatt (VAT payable)
        credit_amount: vat_amount,
        description: `Output VAT on ${input.description}`,
        vat_code: 'OUTPUT_VAT',
        vat_amount: vat_amount
      });
    }

    // Create and post the journal entry
    const journalEntry = await this.journalService.createJournalEntry(journalInput);
    const postedEntry = await this.journalService.postJournalEntry(journalEntry.journal_id, userId);

    // Post to ledger
    await this.ledgerService.postJournalEntry(postedEntry, userId);

    // Store the journal entry ID for immutability tracking
    income.journal_entry_id = postedEntry.journal_id;

    // Store the income
    this.incomes.set(income_id, income);

    return {
      income,
      journalEntry: postedEntry
    };
  }

  async updateIncome(input: IncomeUpdateInput, userId: string = 'console-user'): Promise<IncomeEntry | null> {
    const existing = this.incomes.get(input.income_id);
    
    if (!existing) {
      return null;
    }

    // Create properly typed updated income
    const updated: IncomeEntry = {
      ...existing,
      ...input,
      updated_at: new Date(),
      // Ensure required fields are present
      amount: input.amount !== undefined ? input.amount : existing.amount,
      category: input.category || existing.category,
      description: input.description || existing.description
    };

    // Recalculate amounts if category or amount changed
    if (input.category || input.amount !== undefined) {
      const account_number = getAccountForIncomeCategory(updated.category);
      const vat_rate = getVatRateForIncomeCategory(updated.category);
      const vat_amount = updated.amount * vat_rate;
      const sek_amount = updated.amount + vat_amount;
      
      updated.account_number = account_number;
      updated.vat_rate = vat_rate;
      updated.vat_amount = vat_amount;
      updated.sek_amount = sek_amount;
    }

    this.incomes.set(input.income_id, updated);
    return updated;
  }

  /**
   * @deprecated Use archiveIncome() instead. Hard deletion violates Swedish accounting
   * immutability requirements (Bokföringslagen 7 kap. 7 §).
   *
   * This method will throw ImmutabilityViolationError for posted incomes.
   * Unposted incomes (without journal entries) can still be deleted.
   */
  async deleteIncome(incomeId: string): Promise<boolean> {
    const income = this.incomes.get(incomeId);
    if (!income) {
      return false;
    }

    // Check if income has a posted journal entry - immutable record
    if (income.journal_entry_id) {
      throw new ImmutabilityViolationError(
        'income',
        incomeId,
        'Income has posted journal entry and cannot be deleted. Use archiveIncome() or reverseIncome() instead.',
        { journalEntryId: income.journal_entry_id }
      );
    }

    // Allow deletion of unposted incomes
    this.incomes.delete(incomeId);
    return true;
  }

  /**
   * Archive an income entry (soft delete)
   * This is the compliant way to "remove" income records while maintaining
   * the audit trail per Swedish accounting requirements.
   */
  async archiveIncome(incomeId: string, userId: string = 'console-user'): Promise<IncomeEntry | null> {
    const income = this.incomes.get(incomeId);
    if (!income) {
      return null;
    }

    // Update the income with archive status
    const archivedIncome: IncomeEntry = {
      ...income,
      archived: true,
      archived_at: new Date(),
      archived_by: userId,
      updated_at: new Date()
    };

    this.incomes.set(incomeId, archivedIncome);
    return archivedIncome;
  }

  /**
   * Restore an archived income entry
   */
  async restoreIncome(incomeId: string, userId: string = 'console-user'): Promise<IncomeEntry | null> {
    const income = this.incomes.get(incomeId);
    if (!income || !income.archived) {
      return null;
    }

    // Create a new object without the archived fields
    const restoredIncome: IncomeEntry = {
      income_id: income.income_id,
      amount: income.amount,
      sek_amount: income.sek_amount,
      category: income.category,
      description: income.description,
      account_number: income.account_number,
      income_date: income.income_date,
      currency: income.currency,
      created_at: income.created_at,
      updated_at: new Date()
    };

    // Copy optional properties if they exist
    if (income.vat_amount !== undefined) restoredIncome.vat_amount = income.vat_amount;
    if (income.vat_rate !== undefined) restoredIncome.vat_rate = income.vat_rate;
    if (income.exchange_rate !== undefined) restoredIncome.exchange_rate = income.exchange_rate;
    if (income.customer_id) restoredIncome.customer_id = income.customer_id;
    if (income.invoice_number) restoredIncome.invoice_number = income.invoice_number;
    if (income.payment_date) restoredIncome.payment_date = income.payment_date;
    if (income.payment_method) restoredIncome.payment_method = income.payment_method;
    if (income.notes) restoredIncome.notes = income.notes;
    if (income.journal_entry_id) restoredIncome.journal_entry_id = income.journal_entry_id;

    this.incomes.set(incomeId, restoredIncome);
    return restoredIncome;
  }

  getIncome(incomeId: string): IncomeEntry | null {
    const income = this.incomes.get(incomeId);
    return income || null;
  }

  /**
   * Get all income entries
   * @param includeArchived - If true, includes archived entries (default: false)
   */
  getIncomes(includeArchived: boolean = false): IncomeEntry[] {
    const allIncomes = Array.from(this.incomes.values());
    if (includeArchived) {
      return allIncomes;
    }
    return allIncomes.filter(income => !income.archived);
  }

  /**
   * Get only archived income entries
   */
  getArchivedIncomes(): IncomeEntry[] {
    return Array.from(this.incomes.values()).filter(income => income.archived === true);
  }

  getIncomesByCategory(category: IncomeCategory): IncomeEntry[] {
    return this.getIncomes().filter(income => income.category === category);
  }

  getIncomesByDateRange(startDate: Date, endDate: Date): IncomeEntry[] {
    return this.getIncomes().filter(income =>
      income.income_date >= startDate && income.income_date <= endDate
    );
  }

  getTotalRevenue(): number {
    return this.getIncomes().reduce((total, income) => total + income.amount, 0);
  }

  getTotalVat(): number {
    return this.getIncomes().reduce((total, income) => total + (income.vat_amount || 0), 0);
  }

  getTotalGross(): number {
    return this.getIncomes().reduce((total, income) => total + income.sek_amount, 0);
  }

  generateSummary(year?: number, month?: number): IncomeSummary {
    let filtered = this.getIncomes();
    
    if (year || month) {
      const startDate = new Date(year || new Date().getFullYear(), (month || 1) - 1, 1);
      const endDate = month 
        ? new Date(year || new Date().getFullYear(), month, 0, 23, 59, 59, 999)
        : new Date((year || new Date().getFullYear()) + 1, 0, 0, 23, 59, 59, 999);
      
      filtered = this.getIncomesByDateRange(startDate, endDate);
    }

    const by_category: Record<IncomeCategory, number> = {} as Record<IncomeCategory, number>;
    let total_revenue = 0;
    let total_vat = 0;
    let total_gross = 0;

    for (const income of filtered) {
      total_revenue += income.amount;
      total_vat += income.vat_amount || 0;
      total_gross += income.sek_amount;
      
      if (!by_category[income.category]) {
        by_category[income.category] = 0;
      }
      by_category[income.category] += income.amount;
    }

    return {
      total_revenue,
      total_vat,
      total_gross,
      by_category,
      income_count: filtered.length,
      period: month ? `${year || new Date().getFullYear()}-${month.toString().padStart(2, '0')}` : `${year || new Date().getFullYear()}`
    };
  }

  /**
   * Gets all journal entries related to income
   */
  async getIncomeJournalEntries(): Promise<JournalEntry[]> {
    const allEntries = await this.journalService.getJournalEntries({
      status: JournalEntryStatus.POSTED
    });

    // Filter for income-related entries
    return allEntries.filter((entry: any) => 
      entry.description.toLowerCase().includes('income') ||
      entry.lines.some((line: any) => line.account_number >= 3000 && line.account_number <= 3999)
    );
  }

  /**
   * Reverse an income entry by creating a reversing journal entry
   */
  async reverseIncome(incomeId: string, reason: string, userId: string = 'console-user'): Promise<JournalEntry> {
    const income = this.getIncome(incomeId);
    if (!income) {
      throw new Error(`Income not found: ${incomeId}`);
    }

    // Find the related journal entry
    const incomeEntries = await this.getIncomeJournalEntries();
    const relatedEntry = incomeEntries.find(entry => 
      entry.reference === incomeId || entry.reference === income.income_id
    );

    if (!relatedEntry) {
      throw new Error(`No journal entry found for income: ${incomeId}`);
    }

    // Create reversing entry
    const reversingEntry = await this.journalService.reverseJournalEntry(
      relatedEntry.journal_id,
      userId,
      `Income reversal: ${reason}`
    );

    // Remove income from our records
    this.incomes.delete(incomeId);

    return reversingEntry;
  }

  /**
   * Get validation statistics for all income journal entries
   */
  async getValidationStatistics(): Promise<{
    totalEntries: number;
    validEntries: number;
    invalidEntries: number;
    totalDebits: number;
    totalCredits: number;
    balanceDifference: number;
  }> {
    const incomeEntries = await this.getIncomeJournalEntries();
    let totalDebits = 0;
    let totalCredits = 0;
    let validEntries = 0;
    let invalidEntries = 0;

    for (const entry of incomeEntries) {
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
      totalEntries: incomeEntries.length,
      validEntries,
      invalidEntries,
      totalDebits,
      totalCredits,
      balanceDifference: Math.abs(totalDebits - totalCredits)
    };
  }

  private getVatCode(category: IncomeCategory): string | undefined {
    const vatCodes: Partial<Record<IncomeCategory, string>> = {
      goods_sweden: 'SE_25',
      goods_eu: 'EU_VARIABLE',
      goods_export: 'EXPORT_0',
      services_sweden: 'SE_25',
      services_eu: 'EU_VARIABLE',
      consulting: 'SE_25',
      software_license: 'SE_25',
      subscription: 'SE_25',
      other_revenue: 'SE_25'
    };

    return vatCodes[category];
  }
}