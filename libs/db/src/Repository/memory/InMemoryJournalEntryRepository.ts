/**
 * In-Memory Journal Entry Repository
 * Implements JournalEntryRepository interface with Map-based storage
 * Used for testing and development without database
 */

import { JournalEntryStatus } from '@accounting/types';
import type {
  JournalEntryRepository,
  JournalEntryEntity,
  JournalEntryLineEntity,
  JournalEntryCreateInput,
  JournalEntryUpdateInput,
  JournalEntryFilters,
} from '../interfaces/JournalEntryRepository.js';

// Generate UUID without crypto dependency
function randomUUID(): string {
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function (c) {
    const r = (Math.random() * 16) | 0;
    const v = c == 'x' ? r : (r & 0x3) | 0x8;
    return v.toString(16);
  });
}

export class InMemoryJournalEntryRepository implements JournalEntryRepository {
  private entries: Map<string, JournalEntryEntity> = new Map();
  private voucherCounter: number = 1;

  async create(input: JournalEntryCreateInput): Promise<JournalEntryEntity> {
    const journalId = randomUUID();
    const voucherNumber = await this.generateVoucherNumber();

    const lines: JournalEntryLineEntity[] = input.lines.map((line, index) => ({
      line_id: randomUUID(),
      journal_id: journalId,
      account_number: line.account_number,
      account_name: line.account_name,
      debit_amount: line.debit_amount ?? 0,
      credit_amount: line.credit_amount ?? 0,
      description: line.description,
      cost_center: line.cost_center,
      project_code: line.project_code,
      vat_code: line.vat_code,
      vat_amount: line.vat_amount,
      currency: line.currency ?? 'SEK',
      exchange_rate: line.exchange_rate,
      line_order: index + 1,
    }));

    const totalAmount = lines.reduce((sum, line) => sum + line.debit_amount, 0);

    const entity: JournalEntryEntity = {
      journal_id: journalId,
      voucher_number: voucherNumber,
      entry_date: input.entry_date,
      description: input.description,
      reference: input.reference,
      created_by: input.created_by,
      created_at: new Date(),
      status: JournalEntryStatus.DRAFT,
      lines,
      total_amount: totalAmount,
    };

    this.entries.set(journalId, entity);
    return entity;
  }

  async findById(journalId: string): Promise<JournalEntryEntity | null> {
    return this.entries.get(journalId) ?? null;
  }

  async findByVoucherNumber(voucherNumber: string): Promise<JournalEntryEntity | null> {
    for (const entry of this.entries.values()) {
      if (entry.voucher_number === voucherNumber) {
        return entry;
      }
    }
    return null;
  }

  async findAll(filters?: JournalEntryFilters): Promise<JournalEntryEntity[]> {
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
      if (filters.accountNumber) {
        entries = entries.filter(e =>
          e.lines.some(l => l.account_number === filters.accountNumber)
        );
      }
    }

    return entries.sort(
      (a, b) => new Date(b.created_at).getTime() - new Date(a.created_at).getTime()
    );
  }

  async update(journalId: string, input: JournalEntryUpdateInput): Promise<JournalEntryEntity> {
    const existing = this.entries.get(journalId);
    if (!existing) {
      throw new Error(`Journal entry not found: ${journalId}`);
    }

    if (existing.status !== JournalEntryStatus.DRAFT) {
      throw new Error(`Cannot update journal entry in ${existing.status} status`);
    }

    const updated: JournalEntryEntity = {
      ...existing,
      description: input.description ?? existing.description,
      reference: input.reference !== undefined ? input.reference : existing.reference,
      modified_by: input.modified_by,
      modified_at: new Date(),
    };

    if (input.lines) {
      updated.lines = input.lines.map((line, index) => ({
        line_id: randomUUID(),
        journal_id: journalId,
        account_number: line.account_number,
        account_name: line.account_name,
        debit_amount: line.debit_amount ?? 0,
        credit_amount: line.credit_amount ?? 0,
        description: line.description,
        cost_center: line.cost_center,
        project_code: line.project_code,
        vat_code: line.vat_code,
        vat_amount: line.vat_amount,
        currency: line.currency ?? 'SEK',
        exchange_rate: line.exchange_rate,
        line_order: index + 1,
      }));
      updated.total_amount = updated.lines.reduce((sum, line) => sum + line.debit_amount, 0);
    }

    this.entries.set(journalId, updated);
    return updated;
  }

  async updateStatus(journalId: string, status: JournalEntryStatus, userId: string): Promise<void> {
    const existing = this.entries.get(journalId);
    if (!existing) {
      throw new Error(`Journal entry not found: ${journalId}`);
    }

    existing.status = status;
    existing.modified_by = userId;
    existing.modified_at = new Date();
  }

  async markAsReversed(
    journalId: string,
    reversedByJournalId: string,
    userId: string
  ): Promise<void> {
    const existing = this.entries.get(journalId);
    if (!existing) {
      throw new Error(`Journal entry not found: ${journalId}`);
    }

    existing.status = JournalEntryStatus.REVERSED;
    existing.is_reversed = true;
    existing.reversed_by = reversedByJournalId;
    existing.modified_by = userId;
    existing.modified_at = new Date();
  }

  async generateVoucherNumber(): Promise<string> {
    const year = new Date().getFullYear();
    const voucherNum = this.voucherCounter++;
    return `${year}-${voucherNum.toString().padStart(6, '0')}`;
  }

  async countByStatus(status: JournalEntryStatus): Promise<number> {
    let count = 0;
    for (const entry of this.entries.values()) {
      if (entry.status === status) {
        count++;
      }
    }
    return count;
  }

  async getTotalPostedAmount(): Promise<number> {
    let total = 0;
    for (const entry of this.entries.values()) {
      if (entry.status === JournalEntryStatus.POSTED) {
        total += entry.total_amount;
      }
    }
    return total;
  }
}
