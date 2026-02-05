/**
 * PersistentAccountingService - Adapter Pattern Implementation
 *
 * This adapter combines the business logic from @accounting/model services
 * with the persistence capabilities of @accounting/db repositories.
 *
 * Architecture principle: libs/model has NO dependency on libs/db.
 * Only this application layer wires them together.
 */

import {
  JournalEntryService,
  LedgerService,
  AccountType,
  JournalEntryStatus,
  type JournalEntry,
  type JournalEntryCreateInput,
  type JournalEntryUpdateInput,
  type JournalEntryLine,
  type LedgerTransaction,
  type LedgerAccount,
  type AccountBalance,
  type AccountActivity,
  type TrialBalance,
  type BalanceSheet,
  type IncomeStatement,
} from '@accounting/model';
import type {
  StorageProvider,
  JournalEntryEntity,
  JournalEntryLineEntity,
  LedgerTransactionEntity,
  LedgerTransactionCreateInput,
  JournalEntryFilters,
  JournalEntryLineCreateInput,
  JournalEntryCreateInput as DbJournalEntryCreateInput,
} from '@accounting/db';

/**
 * Helper to build line create input without undefined optional properties
 */
function buildLineCreateInput(line: JournalEntryLine): JournalEntryLineCreateInput {
  const input: JournalEntryLineCreateInput = {
    account_number: line.account_number,
    account_name: line.account_name,
    debit_amount: line.debit_amount,
    credit_amount: line.credit_amount,
    description: line.description,
  };

  if (line.cost_center) input.cost_center = line.cost_center;
  if (line.project_code) input.project_code = line.project_code;
  if (line.vat_code) input.vat_code = line.vat_code;
  if (line.vat_amount !== undefined) input.vat_amount = line.vat_amount;
  if (line.currency) input.currency = line.currency;
  if (line.exchange_rate !== undefined) input.exchange_rate = line.exchange_rate;

  return input;
}

/**
 * Helper to build ledger transaction create input
 */
function buildLedgerTransactionInput(
  entry: JournalEntry,
  line: JournalEntryLine,
  runningBalance: number,
  userId: string
): LedgerTransactionCreateInput {
  const input: LedgerTransactionCreateInput = {
    journal_id: entry.journal_id,
    voucher_number: entry.voucher_number,
    account_number: line.account_number,
    transaction_date: entry.entry_date,
    description: line.description,
    debit_amount: line.debit_amount,
    credit_amount: line.credit_amount,
    running_balance: runningBalance,
    currency: line.currency,
    created_by: userId,
  };

  if (entry.reference) input.reference = entry.reference;
  if (line.cost_center) input.cost_center = line.cost_center;
  if (line.project_code) input.project_code = line.project_code;
  if (line.vat_code) input.vat_code = line.vat_code;
  if (line.vat_amount !== undefined) input.vat_amount = line.vat_amount;
  if (line.exchange_rate !== undefined) input.exchange_rate = line.exchange_rate;

  return input;
}

/**
 * Converts repository entity to model JournalEntry format
 */
function toJournalEntry(entity: JournalEntryEntity): JournalEntry {
  const entry: JournalEntry = {
    journal_id: entity.journal_id,
    voucher_number: entity.voucher_number,
    entry_date: entity.entry_date,
    description: entity.description,
    created_by: entity.created_by,
    created_at: entity.created_at,
    status: entity.status,
    lines: entity.lines.map(toJournalEntryLine),
    total_amount: entity.total_amount,
  };

  if (entity.reference) entry.reference = entity.reference;
  if (entity.modified_by) entry.modified_by = entity.modified_by;
  if (entity.modified_at) entry.modified_at = entity.modified_at;
  if (entity.is_reversed) entry.is_reversed = entity.is_reversed;
  if (entity.reversed_by) entry.reversed_by = entity.reversed_by;

  return entry;
}

/**
 * Converts repository line entity to model JournalEntryLine format
 */
function toJournalEntryLine(entity: JournalEntryLineEntity): JournalEntryLine {
  const line: JournalEntryLine = {
    line_id: entity.line_id,
    journal_id: entity.journal_id,
    account_number: entity.account_number,
    account_name: entity.account_name,
    debit_amount: entity.debit_amount,
    credit_amount: entity.credit_amount,
    description: entity.description,
    currency: entity.currency,
    line_order: entity.line_order,
  };

  if (entity.cost_center) line.cost_center = entity.cost_center;
  if (entity.project_code) line.project_code = entity.project_code;
  if (entity.vat_code) line.vat_code = entity.vat_code;
  if (entity.vat_amount !== undefined) line.vat_amount = entity.vat_amount;
  if (entity.exchange_rate !== undefined) line.exchange_rate = entity.exchange_rate;

  return line;
}

/**
 * PersistentAccountingService
 *
 * Adapter that combines:
 * - JournalEntryService (business logic/validation)
 * - LedgerService (financial calculations)
 * - StorageProvider repositories (persistence)
 *
 * This service ensures data is both validated by the model layer
 * AND persisted to the database.
 */
export class PersistentAccountingService {
  private journalService: JournalEntryService;
  private ledgerService: LedgerService;
  private initialized = false;

  constructor(private storage: StorageProvider) {
    this.journalService = new JournalEntryService();
    this.ledgerService = new LedgerService();
  }

  /**
   * Initialize the service by loading existing data from database
   * This hydrates the in-memory model services with persisted data
   */
  async initialize(): Promise<void> {
    if (this.initialized) return;

    // Load existing journal entries and replay posted ones to ledger
    const entries = await this.storage.journalEntryRepository.findAll();

    for (const entity of entries) {
      if (entity.status === JournalEntryStatus.POSTED) {
        // Replay posted entries to ledger service to rebuild balances
        const entry = toJournalEntry(entity);
        try {
          await this.ledgerService.postJournalEntry(entry, entity.created_by);
        } catch {
          // Entry may already be posted or invalid - log and continue
          console.warn(`Warning: Could not replay entry ${entity.voucher_number} to ledger`);
        }
      }
    }

    this.initialized = true;
  }

  // ============================================================
  // Journal Entry Operations
  // ============================================================

  /**
   * Creates a new journal entry with validation and persistence
   */
  async createJournalEntry(input: JournalEntryCreateInput): Promise<JournalEntry> {
    // 1. Use model service for validation and business logic
    const entry = await this.journalService.createJournalEntry(input);

    // 2. Persist to database within a transaction
    await this.storage.withTransaction(async (scope) => {
      const createInput: DbJournalEntryCreateInput = {
        entry_date: entry.entry_date,
        description: entry.description,
        created_by: entry.created_by,
        lines: entry.lines.map(buildLineCreateInput),
      };

      if (entry.reference) createInput.reference = entry.reference;

      await scope.journalEntryRepository.create(createInput);
    });

    return entry;
  }

  /**
   * Updates an existing journal entry (only if in DRAFT status)
   */
  async updateJournalEntry(input: JournalEntryUpdateInput): Promise<JournalEntry> {
    // 1. Use model service for validation and update
    const entry = await this.journalService.updateJournalEntry(input);

    // 2. Persist update to database
    const updateInput: {
      description?: string;
      reference?: string;
      modified_by: string;
      lines?: JournalEntryLineCreateInput[];
    } = {
      modified_by: input.modified_by,
    };

    if (input.description) updateInput.description = input.description;
    if (input.reference) updateInput.reference = input.reference;
    if (input.lines) {
      updateInput.lines = input.lines.map((line) => {
        const lineInput: JournalEntryLineCreateInput = {
          account_number: line.account_number,
          account_name: '', // Will be filled by repository
          description: line.description,
        };

        if (line.debit_amount !== undefined) lineInput.debit_amount = line.debit_amount;
        if (line.credit_amount !== undefined) lineInput.credit_amount = line.credit_amount;
        if (line.cost_center) lineInput.cost_center = line.cost_center;
        if (line.project_code) lineInput.project_code = line.project_code;
        if (line.vat_code) lineInput.vat_code = line.vat_code;
        if (line.vat_amount !== undefined) lineInput.vat_amount = line.vat_amount;
        if (line.currency) lineInput.currency = line.currency;
        if (line.exchange_rate !== undefined) lineInput.exchange_rate = line.exchange_rate;

        return lineInput;
      });
    }

    await this.storage.journalEntryRepository.update(input.journal_id, updateInput);

    return entry;
  }

  /**
   * Posts a journal entry to the ledger
   * This is the critical operation that records transactions
   */
  async postJournalEntry(journalId: string, userId: string): Promise<JournalEntry> {
    // 1. Post in model service (validates, updates status)
    const entry = await this.journalService.postJournalEntry(journalId, userId);

    // 2. Use transaction to ensure atomicity
    await this.storage.withTransaction(async (scope) => {
      // Update status in database
      await scope.journalEntryRepository.updateStatus(
        journalId,
        JournalEntryStatus.POSTED,
        userId
      );

      // Post each line to the ledger
      for (const line of entry.lines) {
        // Get current balance to calculate running balance
        const currentBalance = await scope.ledgerRepository.getCurrentBalance(
          line.account_number
        );

        // Get account info to determine normal balance
        const account = await scope.accountRepository.findByNumber(line.account_number);
        const normalBalance = this.determineNormalBalance(account?.account_type);

        // Calculate running balance
        let balanceChange: number;
        if (normalBalance === 'debit') {
          balanceChange = line.debit_amount - line.credit_amount;
        } else {
          balanceChange = line.credit_amount - line.debit_amount;
        }
        const runningBalance = currentBalance + balanceChange;

        // Create ledger transaction
        await scope.ledgerRepository.create(
          buildLedgerTransactionInput(entry, line, runningBalance, userId)
        );

        // Update account balance
        await scope.accountRepository.updateBalance(line.account_number, {
          debit_amount: line.debit_amount,
          credit_amount: line.credit_amount,
          transaction_date: entry.entry_date,
        });
      }
    });

    // 3. Post to model ledger service (keeps in-memory state in sync)
    await this.ledgerService.postJournalEntry(entry, userId);

    return entry;
  }

  /**
   * Reverses a posted journal entry
   */
  async reverseJournalEntry(
    journalId: string,
    reversedBy: string,
    reverseReason: string
  ): Promise<JournalEntry> {
    // 1. Create reversal in model service
    const reversalEntry = await this.journalService.reverseJournalEntry(
      journalId,
      reversedBy,
      reverseReason
    );

    // 2. Persist to database within a transaction
    await this.storage.withTransaction(async (scope) => {
      // Mark original as reversed
      await scope.journalEntryRepository.markAsReversed(
        journalId,
        reversalEntry.journal_id,
        reversedBy
      );

      // Create the reversal entry
      const createInput: DbJournalEntryCreateInput = {
        entry_date: reversalEntry.entry_date,
        description: reversalEntry.description,
        created_by: reversalEntry.created_by,
        lines: reversalEntry.lines.map(buildLineCreateInput),
      };

      if (reversalEntry.reference) createInput.reference = reversalEntry.reference;

      await scope.journalEntryRepository.create(createInput);

      // Post reversal transactions to ledger
      const reversalTransactionIds: string[] = [];
      for (const line of reversalEntry.lines) {
        const currentBalance = await scope.ledgerRepository.getCurrentBalance(
          line.account_number
        );

        const account = await scope.accountRepository.findByNumber(line.account_number);
        const normalBalance = this.determineNormalBalance(account?.account_type);

        let balanceChange: number;
        if (normalBalance === 'debit') {
          balanceChange = line.debit_amount - line.credit_amount;
        } else {
          balanceChange = line.credit_amount - line.debit_amount;
        }
        const runningBalance = currentBalance + balanceChange;

        const transaction = await scope.ledgerRepository.create(
          buildLedgerTransactionInput(reversalEntry, line, runningBalance, reversedBy)
        );

        reversalTransactionIds.push(transaction.transaction_id);

        await scope.accountRepository.updateBalance(line.account_number, {
          debit_amount: line.debit_amount,
          credit_amount: line.credit_amount,
          transaction_date: reversalEntry.entry_date,
        });
      }

      // Mark original ledger transactions as reversed
      await scope.ledgerRepository.markAsReversed(journalId, reversalTransactionIds);
    });

    // 3. Post reversal to model ledger service
    await this.ledgerService.postJournalEntry(reversalEntry, reversedBy);

    return reversalEntry;
  }

  /**
   * Gets a journal entry by ID
   */
  async getJournalEntry(journalId: string): Promise<JournalEntry | null> {
    // For read operations, we can use either in-memory or database
    // Using database ensures we get the persisted state
    const entity = await this.storage.journalEntryRepository.findById(journalId);
    return entity ? toJournalEntry(entity) : null;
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
    const dbFilters: JournalEntryFilters = {};
    if (filters?.status) dbFilters.status = filters.status;
    if (filters?.dateFrom) dbFilters.dateFrom = filters.dateFrom;
    if (filters?.dateTo) dbFilters.dateTo = filters.dateTo;
    if (filters?.createdBy) dbFilters.createdBy = filters.createdBy;

    const entities = await this.storage.journalEntryRepository.findAll(dbFilters);
    return entities.map(toJournalEntry);
  }

  /**
   * Validates a journal entry without persisting
   */
  async validateJournalEntry(entry: JournalEntry) {
    return this.journalService.validateJournalEntry(entry);
  }

  /**
   * Gets journal entry statistics
   */
  async getStatistics() {
    return this.journalService.getStatistics();
  }

  // ============================================================
  // Ledger Operations (delegated to model service)
  // ============================================================

  /**
   * Get account balance
   */
  getAccountBalance(accountNumber: number, asOfDate?: Date): AccountBalance | null {
    return this.ledgerService.getAccountBalance(accountNumber, asOfDate);
  }

  /**
   * Get account transactions
   */
  getAccountTransactions(
    accountNumber: number,
    startDate?: Date,
    endDate?: Date
  ): LedgerTransaction[] {
    return this.ledgerService.getAccountTransactions(accountNumber, startDate, endDate);
  }

  /**
   * Get account activity for a period
   */
  getAccountActivity(
    accountNumber: number,
    periodStart: Date,
    periodEnd: Date
  ): AccountActivity | null {
    return this.ledgerService.getAccountActivity(accountNumber, periodStart, periodEnd);
  }

  /**
   * Generate trial balance
   */
  generateTrialBalance(asOfDate?: Date, userId?: string): TrialBalance {
    return this.ledgerService.generateTrialBalance(asOfDate, userId);
  }

  /**
   * Generate balance sheet
   */
  generateBalanceSheet(asOfDate?: Date, userId?: string): BalanceSheet {
    return this.ledgerService.generateBalanceSheet(asOfDate, userId);
  }

  /**
   * Generate income statement
   */
  generateIncomeStatement(
    periodStart: Date,
    periodEnd: Date,
    userId?: string
  ): IncomeStatement {
    return this.ledgerService.generateIncomeStatement(periodStart, periodEnd, userId);
  }

  /**
   * Get all ledger accounts
   */
  getAllAccounts(): LedgerAccount[] {
    return this.ledgerService.getAllAccounts();
  }

  /**
   * Get accounts by type
   */
  getAccountsByType(accountType: AccountType): LedgerAccount[] {
    return this.ledgerService.getAccountsByType(accountType);
  }

  /**
   * Get all ledger transactions
   */
  getAllTransactions(): LedgerTransaction[] {
    return this.ledgerService.getAllTransactions();
  }

  // ============================================================
  // Direct Service Access (for backward compatibility)
  // ============================================================

  /**
   * Get underlying journal service for operations that need direct access
   */
  getJournalService(): JournalEntryService {
    return this.journalService;
  }

  /**
   * Get underlying ledger service for operations that need direct access
   */
  getLedgerService(): LedgerService {
    return this.ledgerService;
  }

  // ============================================================
  // Private Helpers
  // ============================================================

  private determineNormalBalance(accountType?: AccountType): 'debit' | 'credit' {
    switch (accountType) {
      case AccountType.ASSETS:
      case AccountType.EXPENSES:
        return 'debit';
      case AccountType.LIABILITIES:
      case AccountType.EQUITY:
      case AccountType.REVENUE:
        return 'credit';
      default:
        return 'debit';
    }
  }
}
