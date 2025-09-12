// Journal Entry Service with Double-Entry Validation
// Generate UUID without crypto dependency for now
function randomUUID(): string {
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function(c) {
    const r = Math.random() * 16 | 0;
    const v = c == 'x' ? r : (r & 0x3 | 0x8);
    return v.toString(16);
  });
}
import {
  JournalEntry,
  JournalEntryLine,
  JournalEntryCreateInput,
  JournalEntryUpdateInput,
  JournalEntryStatus,
  JournalEntryValidationResult,
  JournalEntryValidationError,
  JournalEntryValidationWarning
} from '../types/journal-entry.js';
import { getAccountByNumber } from '../types/chart-of-accounts.js';

export class JournalEntryService {
  private entries: Map<string, JournalEntry> = new Map();
  private voucherCounter: number = 1;

  private createJournalEntryLine(
    lineInput: { account_number: number; debit_amount?: number; credit_amount?: number; description: string; cost_center?: string; project_code?: string; vat_code?: string; vat_amount?: number; currency?: string; exchange_rate?: number; },
    journalId: string,
    index: number
  ): JournalEntryLine {
    const account = getAccountByNumber(lineInput.account_number);
    if (!account) {
      throw new Error(`Invalid account number: ${lineInput.account_number}`);
    }

    const line: JournalEntryLine = {
      line_id: randomUUID(),
      journal_id: journalId,
      account_number: lineInput.account_number,
      account_name: account.account_name,
      debit_amount: lineInput.debit_amount ?? 0,
      credit_amount: lineInput.credit_amount ?? 0,
      description: lineInput.description,
      currency: lineInput.currency ?? 'SEK',
      line_order: index + 1
    };

    // Add optional properties only if they exist
    if (lineInput.cost_center) line.cost_center = lineInput.cost_center;
    if (lineInput.project_code) line.project_code = lineInput.project_code;
    if (lineInput.vat_code) line.vat_code = lineInput.vat_code;
    if (lineInput.vat_amount !== undefined) line.vat_amount = lineInput.vat_amount;
    if (lineInput.exchange_rate !== undefined) line.exchange_rate = lineInput.exchange_rate;

    return line;
  }

  /**
   * Creates a new journal entry with full validation
   * STRICT ENFORCEMENT: Will reject any unbalanced entries
   */
  async createJournalEntry(input: JournalEntryCreateInput): Promise<JournalEntry> {
    // First validate the input with STRICT double-entry enforcement
    const validation = await this.validateJournalEntryInput(input);
    if (!validation.is_valid) {
      throw new Error(`DOUBLE-ENTRY VALIDATION FAILED: ${validation.errors.map(e => e.message).join(', ')}`);
    }

    // Additional strict balance check (zero tolerance for rounding errors in new entries)
    if (validation.balance_difference > 0) {
      throw new Error(`UNBALANCED TRANSACTION REJECTED: Debits (${validation.total_debits}) must exactly equal Credits (${validation.total_credits}). Difference: ${validation.balance_difference}`);
    }

    // Generate voucher number
    const voucherNumber = this.generateVoucherNumber();
    
    // Create journal entry ID
    const journalId = randomUUID();

    // Process lines with proper amounts and validation
    const processedLines: JournalEntryLine[] = input.lines.map((line, index) => 
      this.createJournalEntryLine(line, journalId, index)
    );

    // Calculate total amount (sum of debits or credits - they should be equal)
    const totalAmount = processedLines.reduce((sum, line) => sum + line.debit_amount, 0);

    const entry: JournalEntry = {
      journal_id: journalId,
      voucher_number: voucherNumber,
      entry_date: input.entry_date,
      description: input.description,
      created_by: input.created_by,
      created_at: new Date(),
      status: JournalEntryStatus.DRAFT,
      lines: processedLines,
      total_amount: totalAmount
    };

    // Add optional properties only if they exist
    if (input.reference) entry.reference = input.reference;

    // Store the entry
    this.entries.set(journalId, entry);

    return entry;
  }

  /**
   * Updates an existing journal entry (only if in DRAFT status)
   */
  async updateJournalEntry(input: JournalEntryUpdateInput): Promise<JournalEntry> {
    const existingEntry = this.entries.get(input.journal_id);
    if (!existingEntry) {
      throw new Error(`Journal entry not found: ${input.journal_id}`);
    }

    if (existingEntry.status !== JournalEntryStatus.DRAFT) {
      throw new Error(`Cannot update journal entry in ${existingEntry.status} status`);
    }

    // Create update input for validation if lines are provided
    if (input.lines) {
      const validationInput: JournalEntryCreateInput = {
        entry_date: existingEntry.entry_date,
        description: input.description ?? existingEntry.description,
        lines: input.lines,
        created_by: input.modified_by
      };
      
      // Add optional reference if it exists
      const ref = input.reference ?? existingEntry.reference;
      if (ref) {
        validationInput.reference = ref;
      }

      const validation = await this.validateJournalEntryInput(validationInput);
      if (!validation.is_valid) {
        throw new Error(`Journal entry validation failed: ${validation.errors.map(e => e.message).join(', ')}`);
      }
    }

    // Update the entry
    const updatedEntry: JournalEntry = {
      ...existingEntry,
      description: input.description ?? existingEntry.description,
      modified_by: input.modified_by,
      modified_at: new Date(),
      lines: input.lines ? input.lines.map((line, index) => 
        this.createJournalEntryLine(line, input.journal_id, index)
      ) : existingEntry.lines
    };

    // Update optional reference if provided
    if (input.reference !== undefined) {
      if (input.reference) {
        updatedEntry.reference = input.reference;
      } else {
        delete updatedEntry.reference;
      }
    }

    // Recalculate total amount if lines were updated
    if (input.lines) {
      updatedEntry.total_amount = updatedEntry.lines.reduce((sum, line) => sum + line.debit_amount, 0);
    }

    this.entries.set(input.journal_id, updatedEntry);
    return updatedEntry;
  }

  /**
   * Posts a journal entry to the ledger (changes status to POSTED)
   * CRITICAL: Final enforcement of double-entry rules before posting
   */
  async postJournalEntry(journalId: string, postedBy: string): Promise<JournalEntry> {
    const entry = this.entries.get(journalId);
    if (!entry) {
      throw new Error(`Journal entry not found: ${journalId}`);
    }

    if (entry.status !== JournalEntryStatus.DRAFT && entry.status !== JournalEntryStatus.PENDING) {
      throw new Error(`Cannot post journal entry in ${entry.status} status`);
    }

    // CRITICAL VALIDATION: Absolutely prevent posting unbalanced entries
    const validation = await this.validateJournalEntry(entry);
    if (!validation.is_valid) {
      throw new Error(`POSTING BLOCKED - DOUBLE-ENTRY VIOLATION: ${validation.errors.map(e => e.message).join(', ')}`);
    }

    // Zero tolerance for unbalanced entries during posting
    if (validation.balance_difference > 0.005) { // Allow only tiny rounding (0.5 cent)
      throw new Error(`POSTING BLOCKED - UNBALANCED ENTRY: Debits (${validation.total_debits.toFixed(2)}) ≠ Credits (${validation.total_credits.toFixed(2)}). Difference: ${validation.balance_difference.toFixed(2)} SEK`);
    }

    const postedEntry: JournalEntry = {
      ...entry,
      status: JournalEntryStatus.POSTED,
      modified_by: postedBy,
      modified_at: new Date()
    };

    this.entries.set(journalId, postedEntry);
    return postedEntry;
  }

  /**
   * Validates a complete journal entry
   */
  async validateJournalEntry(entry: JournalEntry): Promise<JournalEntryValidationResult> {
    const errors: JournalEntryValidationError[] = [];
    const warnings: JournalEntryValidationWarning[] = [];

    // Calculate totals
    const totalDebits = entry.lines.reduce((sum, line) => sum + line.debit_amount, 0);
    const totalCredits = entry.lines.reduce((sum, line) => sum + line.credit_amount, 0);
    const balanceDifference = Math.abs(totalDebits - totalCredits);

    // Rule 1: Debits must equal Credits (double-entry fundamental rule)
    if (balanceDifference > 0.01) { // Allow for small rounding differences
      errors.push({
        type: 'UNBALANCED',
        message: `Entry is not balanced: Debits (${totalDebits}) ≠ Credits (${totalCredits}). Difference: ${balanceDifference}`
      });
    }

    // Rule 2: Entry must have at least 2 lines
    if (entry.lines.length < 2) {
      errors.push({
        type: 'MISSING_AMOUNT',
        message: 'Journal entry must have at least 2 lines'
      });
    }

    // Rule 3: Each line must have either debit OR credit (not both, not neither)
    entry.lines.forEach(line => {
      const hasDebit = line.debit_amount > 0;
      const hasCredit = line.credit_amount > 0;

      if (hasDebit && hasCredit) {
        errors.push({
          type: 'INVALID_ACCOUNT',
          message: `Line cannot have both debit and credit amounts`,
          line_id: line.line_id,
          account_number: line.account_number
        });
      }

      if (!hasDebit && !hasCredit) {
        errors.push({
          type: 'MISSING_AMOUNT',
          message: `Line must have either debit or credit amount`,
          line_id: line.line_id,
          account_number: line.account_number
        });
      }
    });

    // Rule 4: Validate account numbers exist
    entry.lines.forEach(line => {
      const account = getAccountByNumber(line.account_number);
      if (!account) {
        errors.push({
          type: 'INVALID_ACCOUNT',
          message: `Account ${line.account_number} not found in chart of accounts`,
          line_id: line.line_id,
          account_number: line.account_number
        });
      } else if (!account.is_active) {
        errors.push({
          type: 'INVALID_ACCOUNT',
          message: `Account ${line.account_number} is not active`,
          line_id: line.line_id,
          account_number: line.account_number
        });
      }
    });

    // Rule 5: Entry date validation
    const entryDate = new Date(entry.entry_date);
    const now = new Date();
    
    if (entryDate > now) {
      warnings.push({
        type: 'FUTURE_DATE',
        message: `Entry date is in the future: ${entryDate.toDateString()}`
      });
    }

    // Rule 6: Weekend date warning
    const dayOfWeek = entryDate.getDay();
    if (dayOfWeek === 0 || dayOfWeek === 6) {
      warnings.push({
        type: 'WEEKEND_DATE',
        message: `Entry date falls on weekend: ${entryDate.toDateString()}`
      });
    }

    // Rule 7: Unusual amounts warning
    entry.lines.forEach(line => {
      const amount = Math.max(line.debit_amount, line.credit_amount);
      if (amount > 1000000) { // 1 million SEK
        warnings.push({
          type: 'UNUSUAL_AMOUNT',
          message: `Unusually large amount: ${amount} SEK`,
          line_id: line.line_id
        });
      }
    });

    // Rule 8: Missing reference warning for large amounts
    const totalAmount = Math.max(totalDebits, totalCredits);
    if (!entry.reference && totalAmount > 50000) {
      warnings.push({
        type: 'MISSING_REFERENCE',
        message: `Large transaction (${totalAmount} SEK) missing reference number`
      });
    }

    return {
      is_valid: errors.length === 0,
      errors,
      warnings,
      total_debits: totalDebits,
      total_credits: totalCredits,
      balance_difference: balanceDifference
    };
  }

  /**
   * Validates journal entry input before creating/updating
   */
  private async validateJournalEntryInput(input: JournalEntryCreateInput): Promise<JournalEntryValidationResult> {
    // Create a temporary journal entry for validation
    const tempEntry: JournalEntry = {
      journal_id: 'temp',
      voucher_number: 'temp',
      entry_date: input.entry_date,
      description: input.description,
      created_by: input.created_by,
      created_at: new Date(),
      status: JournalEntryStatus.DRAFT,
      lines: input.lines.map((line, index) => 
        this.createJournalEntryLine(line, 'temp', index)
      ),
      total_amount: 0
    };

    // Add optional reference if it exists
    if (input.reference) tempEntry.reference = input.reference;

    return this.validateJournalEntry(tempEntry);
  }

  /**
   * Gets a journal entry by ID
   */
  async getJournalEntry(journalId: string): Promise<JournalEntry | null> {
    return this.entries.get(journalId) || null;
  }

  /**
   * Gets all journal entries with optional filtering
   */
  async getJournalEntries(filters?: {
    status?: JournalEntryStatus;
    dateFrom?: Date;
    dateTo?: Date;
    createdBy?: string;
  }): Promise<JournalEntry[]> {
    let entries = Array.from(this.entries.values());

    if (filters) {
      if (filters.status) {
        entries = entries.filter(e => e.status === filters.status);
      }
      if (filters.dateFrom) {
        entries = entries.filter(e => new Date(e.entry_date) >= filters.dateFrom!);
      }
      if (filters.dateTo) {
        entries = entries.filter(e => new Date(e.entry_date) <= filters.dateTo!);
      }
      if (filters.createdBy) {
        entries = entries.filter(e => e.created_by === filters.createdBy);
      }
    }

    return entries.sort((a, b) => new Date(b.created_at).getTime() - new Date(a.created_at).getTime());
  }

  /**
   * Reverses a posted journal entry
   */
  async reverseJournalEntry(journalId: string, reversedBy: string, reverseReason: string): Promise<JournalEntry> {
    const originalEntry = this.entries.get(journalId);
    if (!originalEntry) {
      throw new Error(`Journal entry not found: ${journalId}`);
    }

    if (originalEntry.status !== JournalEntryStatus.POSTED) {
      throw new Error(`Can only reverse posted journal entries`);
    }

    // Create reversing entry with opposite amounts
    const reversingLines: JournalEntryLine[] = originalEntry.lines.map(line => ({
      ...line,
      line_id: randomUUID(),
      journal_id: randomUUID(), // Will be updated below
      debit_amount: line.credit_amount, // Flip the amounts
      credit_amount: line.debit_amount,
      description: `REVERSAL: ${line.description}`
    }));

    const reversingEntryId = randomUUID();
    const reversingEntry: JournalEntry = {
      journal_id: reversingEntryId,
      voucher_number: this.generateVoucherNumber(),
      entry_date: new Date(),
      description: `REVERSAL: ${originalEntry.description} - ${reverseReason}`,
      created_by: reversedBy,
      created_at: new Date(),
      status: JournalEntryStatus.POSTED,
      lines: reversingLines.map(line => ({ ...line, journal_id: reversingEntryId })),
      total_amount: originalEntry.total_amount
    };

    // Add optional reference if it exists in original
    if (originalEntry.reference) reversingEntry.reference = originalEntry.reference;

    // Mark original as reversed
    const reversedOriginal: JournalEntry = {
      ...originalEntry,
      status: JournalEntryStatus.REVERSED,
      is_reversed: true,
      reversed_by: reversingEntryId,
      modified_by: reversedBy,
      modified_at: new Date()
    };

    // Store both entries
    this.entries.set(journalId, reversedOriginal);
    this.entries.set(reversingEntryId, reversingEntry);

    return reversingEntry;
  }

  /**
   * Generate unique voucher number
   */
  private generateVoucherNumber(): string {
    const year = new Date().getFullYear();
    const voucherNum = this.voucherCounter++;
    return `${year}-${voucherNum.toString().padStart(6, '0')}`;
  }

  /**
   * Get summary statistics
   */
  async getStatistics(): Promise<{
    totalEntries: number;
    draftEntries: number;
    pendingEntries: number;
    postedEntries: number;
    reversedEntries: number;
    totalAmount: number;
  }> {
    const entries = Array.from(this.entries.values());
    
    return {
      totalEntries: entries.length,
      draftEntries: entries.filter(e => e.status === JournalEntryStatus.DRAFT).length,
      pendingEntries: entries.filter(e => e.status === JournalEntryStatus.PENDING).length,
      postedEntries: entries.filter(e => e.status === JournalEntryStatus.POSTED).length,
      reversedEntries: entries.filter(e => e.status === JournalEntryStatus.REVERSED).length,
      totalAmount: entries
        .filter(e => e.status === JournalEntryStatus.POSTED)
        .reduce((sum, e) => sum + e.total_amount, 0)
    };
  }
}

// Export singleton instance
export const journalEntryService = new JournalEntryService();