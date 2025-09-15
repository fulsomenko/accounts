// Journal Entry Service Tests
import { describe, it, expect } from 'vitest';
import { JournalEntryService } from './journal-entry-service.js';
import { JournalEntryCreateInput, JournalEntryStatus } from '../types/journal-entry.js';

describe('JournalEntryService', () => {
  const service = new JournalEntryService();

  it('should create a balanced journal entry', async () => {
    const input: JournalEntryCreateInput = {
      entry_date: new Date('2024-01-15'),
      description: 'Test journal entry',
      reference: 'TEST-001',
      created_by: 'test-user',
      lines: [
        {
          account_number: 1510, // Kundfordringar (receivables)
          debit_amount: 1250,
          description: 'Invoice to customer including VAT'
        },
        {
          account_number: 3001, // Försäljning varor, Sverige (sales)
          credit_amount: 1000,
          description: 'Sales revenue excluding VAT'
        },
        {
          account_number: 2630, // Mervärdesskatt (VAT payable)
          credit_amount: 250,
          description: 'Output VAT 25%'
        }
      ]
    };

    const entry = await service.createJournalEntry(input);

    expect(entry).toBeDefined();
    expect(entry.status).toBe(JournalEntryStatus.DRAFT);
    expect(entry.lines).toHaveLength(3);
    expect(entry.total_amount).toBe(1250);
    expect(entry.description).toBe('Test journal entry');
    expect(entry.reference).toBe('TEST-001');
  });

  it('should validate that debits equal credits', async () => {
    const unbalancedInput: JournalEntryCreateInput = {
      entry_date: new Date('2024-01-15'),
      description: 'Unbalanced entry',
      created_by: 'test-user',
      lines: [
        {
          account_number: 1510,
          debit_amount: 1000,
          description: 'Debit side'
        },
        {
          account_number: 3001,
          credit_amount: 500, // Should be 1000 to balance
          description: 'Credit side - unbalanced!'
        }
      ]
    };

    await expect(service.createJournalEntry(unbalancedInput))
      .rejects
      .toThrow(/not balanced/);
  });

  it('should reject entries with invalid account numbers', async () => {
    const invalidAccountInput: JournalEntryCreateInput = {
      entry_date: new Date('2024-01-15'),
      description: 'Invalid account test',
      created_by: 'test-user',
      lines: [
        {
          account_number: 9999, // Invalid account number
          debit_amount: 1000,
          description: 'Invalid account'
        },
        {
          account_number: 3001,
          credit_amount: 1000,
          description: 'Valid account'
        }
      ]
    };

    await expect(service.createJournalEntry(invalidAccountInput))
      .rejects
      .toThrow(/Invalid account number: 9999/);
  });

  it('should require at least 2 lines for journal entry', async () => {
    const singleLineInput: JournalEntryCreateInput = {
      entry_date: new Date('2024-01-15'),
      description: 'Single line test',
      created_by: 'test-user',
      lines: [
        {
          account_number: 1510,
          debit_amount: 1000,
          description: 'Only one line'
        }
      ]
    };

    await expect(service.createJournalEntry(singleLineInput))
      .rejects
      .toThrow(/at least 2 lines/);
  });

  it('should post a valid journal entry', async () => {
    const input: JournalEntryCreateInput = {
      entry_date: new Date('2024-01-15'),
      description: 'Entry to be posted',
      created_by: 'test-user',
      lines: [
        {
          account_number: 1510,
          debit_amount: 1000,
          description: 'Debit'
        },
        {
          account_number: 3001,
          credit_amount: 1000,
          description: 'Credit'
        }
      ]
    };

    const draftEntry = await service.createJournalEntry(input);
    expect(draftEntry.status).toBe(JournalEntryStatus.DRAFT);

    const postedEntry = await service.postJournalEntry(draftEntry.journal_id, 'test-user');
    expect(postedEntry.status).toBe(JournalEntryStatus.POSTED);
    expect(postedEntry.modified_by).toBe('test-user');
    expect(postedEntry.modified_at).toBeDefined();
  });

  it('should generate unique voucher numbers', async () => {
    const input1: JournalEntryCreateInput = {
      entry_date: new Date('2024-01-15'),
      description: 'First entry',
      created_by: 'test-user',
      lines: [
        { account_number: 1510, debit_amount: 100, description: 'Debit' },
        { account_number: 3001, credit_amount: 100, description: 'Credit' }
      ]
    };

    const input2: JournalEntryCreateInput = {
      entry_date: new Date('2024-01-15'),
      description: 'Second entry',
      created_by: 'test-user',
      lines: [
        { account_number: 1510, debit_amount: 200, description: 'Debit' },
        { account_number: 3001, credit_amount: 200, description: 'Credit' }
      ]
    };

    const entry1 = await service.createJournalEntry(input1);
    const entry2 = await service.createJournalEntry(input2);

    expect(entry1.voucher_number).not.toBe(entry2.voucher_number);
    expect(entry1.journal_id).not.toBe(entry2.journal_id);
  });

  it('should provide validation statistics', async () => {
    const entry = await service.createJournalEntry({
      entry_date: new Date('2024-01-15'),
      description: 'Stats test',
      created_by: 'test-user',
      lines: [
        { account_number: 1510, debit_amount: 500, description: 'Debit' },
        { account_number: 3001, credit_amount: 500, description: 'Credit' }
      ]
    });

    const validation = await service.validateJournalEntry(entry);

    expect(validation.is_valid).toBe(true);
    expect(validation.total_debits).toBe(500);
    expect(validation.total_credits).toBe(500);
    expect(validation.balance_difference).toBe(0);
    expect(validation.errors).toHaveLength(0);
  });

  it('should handle journal entry updates', async () => {
    const entry = await service.createJournalEntry({
      entry_date: new Date('2024-01-15'),
      description: 'Original',
      reference: 'REF-001',
      created_by: 'test-user',
      lines: [
        { account_number: 1510, debit_amount: 1000, description: 'Original debit' },
        { account_number: 3001, credit_amount: 1000, description: 'Original credit' }
      ]
    });

    const updated = await service.updateJournalEntry({
      journal_id: entry.journal_id,
      description: 'Updated',
      reference: 'REF-002',
      modified_by: 'modifier',
      lines: [
        { account_number: 1510, debit_amount: 1500, description: 'Updated debit' },
        { account_number: 3001, credit_amount: 1500, description: 'Updated credit' }
      ]
    });

    expect(updated.description).toBe('Updated');
    expect(updated.reference).toBe('REF-002');
    expect(updated.modified_by).toBe('modifier');
    expect(updated.total_amount).toBe(1500);
  });

  it('should reverse journal entries', async () => {
    const original = await service.createJournalEntry({
      entry_date: new Date('2024-01-15'),
      description: 'Original transaction',
      reference: 'INV-001',
      created_by: 'test-user',
      lines: [
        { account_number: 1510, debit_amount: 1000, description: 'Asset increase' },
        { account_number: 3001, credit_amount: 1000, description: 'Revenue' }
      ]
    });

    const posted = await service.postJournalEntry(original.journal_id, 'test-user');
    const reversal = await service.reverseJournalEntry(posted.journal_id, 'reverser', 'Refund');

    expect(reversal.description).toContain('REVERSAL:');
    expect(reversal.status).toBe(JournalEntryStatus.POSTED);
    expect(reversal.lines).toHaveLength(2);
    
    const [firstLine, secondLine] = reversal.lines;
    expect(firstLine).toBeDefined();
    expect(secondLine).toBeDefined();
    expect(firstLine?.credit_amount).toBe(1000);
    expect(secondLine?.debit_amount).toBe(1000);
  });

  it('should get statistics', async () => {
    const stats = await service.getStatistics();
    expect(stats.totalEntries).toBeGreaterThanOrEqual(0);
    expect(stats.totalAmount).toBeGreaterThanOrEqual(0);
  });

  it('should filter journal entries', async () => {
    const entry = await service.createJournalEntry({
      entry_date: new Date('2024-01-15'),
      description: 'Filter test',
      created_by: 'filter-user',
      lines: [
        { account_number: 1510, debit_amount: 500, description: 'Test' },
        { account_number: 3001, credit_amount: 500, description: 'Test' }
      ]
    });

    const filtered = await service.getJournalEntries({ createdBy: 'filter-user' });
    expect(filtered.length).toBeGreaterThan(0);
    expect(filtered.some(e => e.created_by === 'filter-user')).toBe(true);
  });
});