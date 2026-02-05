/**
 * In-Memory Ledger Repository
 * Implements LedgerRepository interface with Map-based storage
 * Used for testing and development without database
 */

import type {
  LedgerRepository,
  LedgerTransactionEntity,
  LedgerTransactionCreateInput,
  DateRange,
} from '../interfaces/LedgerRepository.js';

// Generate UUID without crypto dependency
function randomUUID(): string {
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function (c) {
    const r = (Math.random() * 16) | 0;
    const v = c == 'x' ? r : (r & 0x3) | 0x8;
    return v.toString(16);
  });
}

export class InMemoryLedgerRepository implements LedgerRepository {
  private transactions: Map<string, LedgerTransactionEntity> = new Map();

  async create(input: LedgerTransactionCreateInput): Promise<LedgerTransactionEntity> {
    const transactionId = randomUUID();

    const entity: LedgerTransactionEntity = {
      transaction_id: transactionId,
      journal_id: input.journal_id,
      voucher_number: input.voucher_number,
      account_number: input.account_number,
      transaction_date: input.transaction_date,
      description: input.description,
      reference: input.reference,
      debit_amount: input.debit_amount,
      credit_amount: input.credit_amount,
      running_balance: input.running_balance,
      cost_center: input.cost_center,
      project_code: input.project_code,
      vat_code: input.vat_code,
      vat_amount: input.vat_amount,
      currency: input.currency,
      exchange_rate: input.exchange_rate,
      created_by: input.created_by,
      created_at: new Date(),
    };

    this.transactions.set(transactionId, entity);
    return entity;
  }

  async createBatch(inputs: LedgerTransactionCreateInput[]): Promise<LedgerTransactionEntity[]> {
    const entities: LedgerTransactionEntity[] = [];
    for (const input of inputs) {
      const entity = await this.create(input);
      entities.push(entity);
    }
    return entities;
  }

  async findById(transactionId: string): Promise<LedgerTransactionEntity | null> {
    return this.transactions.get(transactionId) ?? null;
  }

  async findByAccount(
    accountNumber: number,
    dateRange?: DateRange
  ): Promise<LedgerTransactionEntity[]> {
    let transactions = Array.from(this.transactions.values()).filter(
      t => t.account_number === accountNumber
    );

    if (dateRange) {
      if (dateRange.startDate) {
        transactions = transactions.filter(
          t => new Date(t.transaction_date) >= dateRange.startDate!
        );
      }
      if (dateRange.endDate) {
        transactions = transactions.filter(
          t => new Date(t.transaction_date) <= dateRange.endDate!
        );
      }
    }

    return transactions.sort(
      (a, b) => new Date(a.transaction_date).getTime() - new Date(b.transaction_date).getTime()
    );
  }

  async findByJournalId(journalId: string): Promise<LedgerTransactionEntity[]> {
    return Array.from(this.transactions.values())
      .filter(t => t.journal_id === journalId)
      .sort(
        (a, b) => new Date(a.transaction_date).getTime() - new Date(b.transaction_date).getTime()
      );
  }

  async findByDateRange(dateRange: DateRange): Promise<LedgerTransactionEntity[]> {
    let transactions = Array.from(this.transactions.values());

    if (dateRange.startDate) {
      transactions = transactions.filter(
        t => new Date(t.transaction_date) >= dateRange.startDate!
      );
    }
    if (dateRange.endDate) {
      transactions = transactions.filter(t => new Date(t.transaction_date) <= dateRange.endDate!);
    }

    return transactions.sort(
      (a, b) => new Date(a.transaction_date).getTime() - new Date(b.transaction_date).getTime()
    );
  }

  async getCurrentBalance(accountNumber: number): Promise<number> {
    const transactions = await this.findByAccount(accountNumber);
    if (transactions.length === 0) {
      return 0;
    }
    // Return the running balance of the most recent transaction
    return transactions[transactions.length - 1].running_balance;
  }

  async findByVoucherNumber(voucherNumber: string): Promise<LedgerTransactionEntity[]> {
    return Array.from(this.transactions.values())
      .filter(t => t.voucher_number === voucherNumber)
      .sort(
        (a, b) => new Date(a.transaction_date).getTime() - new Date(b.transaction_date).getTime()
      );
  }

  async markAsReversed(journalId: string, reversedByTransactionIds: string[]): Promise<void> {
    for (const transaction of this.transactions.values()) {
      if (transaction.journal_id === journalId) {
        transaction.is_reversed = true;
        // Find corresponding reversal transaction
        const reversalId = reversedByTransactionIds.find(id => {
          const reversal = this.transactions.get(id);
          return reversal && reversal.account_number === transaction.account_number;
        });
        if (reversalId) {
          transaction.reversed_by_transaction = reversalId;
        }
      }
    }
  }

  async getAccountActivity(
    accountNumber: number,
    startDate: Date,
    endDate: Date
  ): Promise<{
    opening_balance: number;
    period_debits: number;
    period_credits: number;
    closing_balance: number;
    transaction_count: number;
  }> {
    // Get all transactions up to start date for opening balance
    const preTransactions = await this.findByAccount(accountNumber, {
      endDate: new Date(startDate.getTime() - 1),
    });

    const openingBalance =
      preTransactions.length > 0
        ? preTransactions[preTransactions.length - 1].running_balance
        : 0;

    // Get transactions in the period
    const periodTransactions = await this.findByAccount(accountNumber, { startDate, endDate });

    const periodDebits = periodTransactions.reduce((sum, t) => sum + t.debit_amount, 0);
    const periodCredits = periodTransactions.reduce((sum, t) => sum + t.credit_amount, 0);

    const closingBalance =
      periodTransactions.length > 0
        ? periodTransactions[periodTransactions.length - 1].running_balance
        : openingBalance;

    return {
      opening_balance: openingBalance,
      period_debits: periodDebits,
      period_credits: periodCredits,
      closing_balance: closingBalance,
      transaction_count: periodTransactions.length,
    };
  }
}
