// Ledger Service Tests
import { describe, it, expect, beforeEach } from 'vitest';
import { LedgerService } from './ledger-service.js';
import { JournalEntryService } from './journal-entry-service.js';
import { AccountType } from '../types/chart-of-accounts.js';
import { JournalEntryStatus, JournalEntryCreateInput } from '../types/journal-entry.js';

describe('LedgerService', () => {
  let ledgerService: LedgerService;
  let journalEntryService: JournalEntryService;

  beforeEach(() => {
    ledgerService = new LedgerService();
    journalEntryService = new JournalEntryService();
  });

  describe('Account Management', () => {
    it('should initialize all BAS accounts with zero balances', () => {
      const allAccounts = ledgerService.getAllAccounts();
      expect(allAccounts.length).toBeGreaterThan(0);
      
      // Check that all accounts start with zero balance
      allAccounts.forEach(account => {
        expect(account.current_balance).toBe(0);
        expect(account.ytd_debit_total).toBe(0);
        expect(account.ytd_credit_total).toBe(0);
        expect(account.is_active).toBe(true);
      });
    });

    it('should correctly determine normal balance for different account types', () => {
      const assetAccounts = ledgerService.getAccountsByType(AccountType.ASSETS);
      const liabilityAccounts = ledgerService.getAccountsByType(AccountType.LIABILITIES);
      const equityAccounts = ledgerService.getAccountsByType(AccountType.EQUITY);
      const revenueAccounts = ledgerService.getAccountsByType(AccountType.REVENUE);
      const expenseAccounts = ledgerService.getAccountsByType(AccountType.EXPENSES);

      // Assets and expenses have debit normal balance
      assetAccounts.forEach(account => {
        expect(account.normal_balance).toBe('debit');
      });
      expenseAccounts.forEach(account => {
        expect(account.normal_balance).toBe('debit');
      });

      // Liabilities, equity, and revenue have credit normal balance
      liabilityAccounts.forEach(account => {
        expect(account.normal_balance).toBe('credit');
      });
      equityAccounts.forEach(account => {
        expect(account.normal_balance).toBe('credit');
      });
      revenueAccounts.forEach(account => {
        expect(account.normal_balance).toBe('credit');
      });
    });

    it('should return account balance for specific account', () => {
      const balance = ledgerService.getAccountBalance(1930); // Bank Account
      expect(balance).not.toBeNull();
      expect(balance!.account_number).toBe(1930);
      expect(balance!.account_name).toBe('Bank Account');
      expect(balance!.current_balance).toBe(0);
      expect(balance!.normal_balance).toBe('debit');
    });

    it('should return null for non-existent account', () => {
      const balance = ledgerService.getAccountBalance(9999);
      expect(balance).toBeNull();
    });
  });

  describe('Journal Entry Posting', () => {
    it('should post a balanced journal entry to ledger accounts', async () => {
      // Create a journal entry
      const input: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-15'),
        description: 'Test sale transaction',
        created_by: 'test-user',
        lines: [
          {
            account_number: 1930, // Bank Account (Asset)
            debit_amount: 1250,
            description: 'Cash received from customer'
          },
          {
            account_number: 3001, // Sales Revenue
            credit_amount: 1000,
            description: 'Sales revenue'
          },
          {
            account_number: 2630, // VAT Payable
            credit_amount: 250,
            description: 'Output VAT 25%'
          }
        ]
      };

      const journalEntry = await journalEntryService.createJournalEntry(input);
      const postedEntry = await journalEntryService.postJournalEntry(journalEntry.journal_id, 'test-user');

      // Post to ledger
      await ledgerService.postJournalEntry(postedEntry, 'test-user');

      // Check account balances
      const bankBalance = ledgerService.getAccountBalance(1930);
      expect(bankBalance!.current_balance).toBe(1250);
      expect(bankBalance!.ytd_debit_total).toBe(1250);
      expect(bankBalance!.ytd_credit_total).toBe(0);

      const salesBalance = ledgerService.getAccountBalance(3001);
      expect(salesBalance!.current_balance).toBe(1000);
      expect(salesBalance!.ytd_debit_total).toBe(0);
      expect(salesBalance!.ytd_credit_total).toBe(1000);

      const vatBalance = ledgerService.getAccountBalance(2630);
      expect(vatBalance!.current_balance).toBe(250);
      expect(vatBalance!.ytd_debit_total).toBe(0);
      expect(vatBalance!.ytd_credit_total).toBe(250);
    });

    it('should reject posting non-posted journal entries', async () => {
      const input: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-15'),
        description: 'Draft entry',
        created_by: 'test-user',
        lines: [
          { account_number: 1930, debit_amount: 1000, description: 'Test' },
          { account_number: 3001, credit_amount: 1000, description: 'Test' }
        ]
      };

      const draftEntry = await journalEntryService.createJournalEntry(input);
      expect(draftEntry.status).toBe(JournalEntryStatus.DRAFT);

      await expect(ledgerService.postJournalEntry(draftEntry, 'test-user'))
        .rejects
        .toThrow('Cannot post journal entry with status: draft');
    });

    it('should track account transactions correctly', async () => {
      // Post multiple transactions to same account
      const input1: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-15'),
        description: 'First transaction',
        created_by: 'test-user',
        lines: [
          { account_number: 1930, debit_amount: 1000, description: 'Debit 1' },
          { account_number: 3001, credit_amount: 1000, description: 'Credit 1' }
        ]
      };

      const input2: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-16'),
        description: 'Second transaction',
        created_by: 'test-user',
        lines: [
          { account_number: 1930, debit_amount: 500, description: 'Debit 2' },
          { account_number: 3001, credit_amount: 500, description: 'Credit 2' }
        ]
      };

      const entry1 = await journalEntryService.createJournalEntry(input1);
      const posted1 = await journalEntryService.postJournalEntry(entry1.journal_id, 'test-user');
      await ledgerService.postJournalEntry(posted1, 'test-user');

      const entry2 = await journalEntryService.createJournalEntry(input2);
      const posted2 = await journalEntryService.postJournalEntry(entry2.journal_id, 'test-user');
      await ledgerService.postJournalEntry(posted2, 'test-user');

      // Check transaction history
      const bankTransactions = ledgerService.getAccountTransactions(1930);
      expect(bankTransactions).toHaveLength(2);
      
      const [firstTransaction, secondTransaction] = bankTransactions;
      expect(firstTransaction).toBeDefined();
      expect(secondTransaction).toBeDefined();
      expect(firstTransaction?.debit_amount).toBe(1000);
      expect(secondTransaction?.debit_amount).toBe(500);

      // Check final balance
      const bankBalance = ledgerService.getAccountBalance(1930);
      expect(bankBalance!.current_balance).toBe(1500);
      expect(bankBalance!.ytd_debit_total).toBe(1500);
    });
  });

  describe('Trial Balance Generation', () => {
    it('should generate trial balance with balanced accounts', async () => {
      // Create balanced transactions
      const saleInput: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-15'),
        description: 'Game sale',
        created_by: 'test-user',
        lines: [
          { account_number: 1930, debit_amount: 1250, description: 'Cash received' },
          { account_number: 3001, credit_amount: 1000, description: 'Sales revenue' },
          { account_number: 2630, credit_amount: 250, description: 'VAT payable' }
        ]
      };

      const expenseInput: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-16'),
        description: 'Office supplies',
        created_by: 'test-user',
        lines: [
          { account_number: 6110, debit_amount: 500, description: 'Office supplies' },
          { account_number: 1930, credit_amount: 500, description: 'Cash payment' }
        ]
      };

      const saleEntry = await journalEntryService.createJournalEntry(saleInput);
      const postedSale = await journalEntryService.postJournalEntry(saleEntry.journal_id, 'test-user');
      await ledgerService.postJournalEntry(postedSale, 'test-user');

      const expenseEntry = await journalEntryService.createJournalEntry(expenseInput);
      const postedExpense = await journalEntryService.postJournalEntry(expenseEntry.journal_id, 'test-user');
      await ledgerService.postJournalEntry(postedExpense, 'test-user');

      const trialBalance = ledgerService.generateTrialBalance();

      expect(trialBalance.is_balanced).toBe(true);
      expect(trialBalance.balance_difference).toBeLessThan(0.01);
      expect(trialBalance.total_debits).toBe(trialBalance.total_credits);
      expect(trialBalance.accounts.length).toBeGreaterThan(0);

      // Check specific account balances in trial balance
      const bankAccount = trialBalance.accounts.find(a => a.account_number === 1930);
      expect(bankAccount).toBeDefined();
      expect(bankAccount!.debit_balance).toBe(750); // 1250 - 500
      expect(bankAccount!.credit_balance).toBe(0);

      const salesAccount = trialBalance.accounts.find(a => a.account_number === 3001);
      expect(salesAccount).toBeDefined();
      expect(salesAccount!.credit_balance).toBe(1000);
      expect(salesAccount!.debit_balance).toBe(0);
    });
  });

  describe('Balance Sheet Generation', () => {
    it('should generate balanced balance sheet', async () => {
      // Create transactions that affect balance sheet accounts
      const capitalInput: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-01'),
        description: 'Initial capital investment',
        created_by: 'test-user',
        lines: [
          { account_number: 1930, debit_amount: 50000, description: 'Cash deposit' },
          { account_number: 2010, credit_amount: 50000, description: 'Share capital' }
        ]
      };

      const equipmentInput: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-02'),
        description: 'Computer purchase',
        created_by: 'test-user',
        lines: [
          { account_number: 1220, debit_amount: 15000, description: 'Computer equipment' },
          { account_number: 1930, credit_amount: 15000, description: 'Cash payment' }
        ]
      };

      const capitalEntry = await journalEntryService.createJournalEntry(capitalInput);
      const postedCapital = await journalEntryService.postJournalEntry(capitalEntry.journal_id, 'test-user');
      await ledgerService.postJournalEntry(postedCapital, 'test-user');

      const equipmentEntry = await journalEntryService.createJournalEntry(equipmentInput);
      const postedEquipment = await journalEntryService.postJournalEntry(equipmentEntry.journal_id, 'test-user');
      await ledgerService.postJournalEntry(postedEquipment, 'test-user');

      const balanceSheet = ledgerService.generateBalanceSheet();

      expect(balanceSheet.is_balanced).toBe(true);
      expect(balanceSheet.balance_difference).toBeLessThan(0.01);
      expect(balanceSheet.total_assets).toBe(balanceSheet.total_liabilities_equity);

      // Check asset accounts
      const bankAsset = balanceSheet.assets.accounts.find(a => a.account_number === 1930);
      expect(bankAsset).toBeDefined();
      expect(bankAsset!.balance).toBe(35000); // 50000 - 15000

      const equipmentAsset = balanceSheet.assets.accounts.find(a => a.account_number === 1220);
      expect(equipmentAsset).toBeDefined();
      expect(equipmentAsset!.balance).toBe(15000);

      // Check equity accounts
      const shareCapital = balanceSheet.equity.accounts.find(a => a.account_number === 2010);
      expect(shareCapital).toBeDefined();
      expect(shareCapital!.balance).toBe(50000);
    });
  });

  describe('Income Statement Generation', () => {
    it('should generate income statement with revenue and expenses', async () => {
      const periodStart = new Date('2024-01-01');
      const periodEnd = new Date('2024-01-31');

      // Create revenue transaction
      const revenueInput: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-15'),
        description: 'Game sales January',
        created_by: 'test-user',
        lines: [
          { account_number: 1930, debit_amount: 5000, description: 'Sales proceeds' },
          { account_number: 3001, credit_amount: 5000, description: 'Game sales revenue' }
        ]
      };

      // Create expense transaction
      const expenseInput: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-20'),
        description: 'Monthly hosting fees',
        created_by: 'test-user',
        lines: [
          { account_number: 6110, debit_amount: 800, description: 'Office supplies expense' },
          { account_number: 1930, credit_amount: 800, description: 'Cash payment' }
        ]
      };

      const revenueEntry = await journalEntryService.createJournalEntry(revenueInput);
      const postedRevenue = await journalEntryService.postJournalEntry(revenueEntry.journal_id, 'test-user');
      await ledgerService.postJournalEntry(postedRevenue, 'test-user');

      const expenseEntry = await journalEntryService.createJournalEntry(expenseInput);
      const postedExpense = await journalEntryService.postJournalEntry(expenseEntry.journal_id, 'test-user');
      await ledgerService.postJournalEntry(postedExpense, 'test-user');

      const incomeStatement = ledgerService.generateIncomeStatement(periodStart, periodEnd);

      expect(incomeStatement.total_revenue).toBe(5000);
      expect(incomeStatement.total_expenses).toBe(800);
      expect(incomeStatement.net_income).toBe(4200); // 5000 - 800

      // Check revenue accounts
      const gameRevenue = incomeStatement.revenue.accounts.find(a => a.account_number === 3001);
      expect(gameRevenue).toBeDefined();
      expect(gameRevenue!.amount).toBe(5000);

      // Check expense accounts
      const officeExpense = incomeStatement.expenses.accounts.find(a => a.account_number === 6110);
      expect(officeExpense).toBeDefined();
      expect(officeExpense!.amount).toBe(800);
    });

    it('should handle empty period correctly', async () => {
      const periodStart = new Date('2024-12-01');
      const periodEnd = new Date('2024-12-31');

      const incomeStatement = ledgerService.generateIncomeStatement(periodStart, periodEnd);

      expect(incomeStatement.total_revenue).toBe(0);
      expect(incomeStatement.total_expenses).toBe(0);
      expect(incomeStatement.net_income).toBe(0);
      expect(incomeStatement.revenue.accounts).toHaveLength(0);
      expect(incomeStatement.expenses.accounts).toHaveLength(0);
    });
  });

  describe('Account Activity Reports', () => {
    it('should generate account activity report for specific period', async () => {
      const periodStart = new Date('2024-01-01');
      const periodEnd = new Date('2024-01-31');

      // Create transactions in the period
      const input1: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-10'),
        description: 'First transaction',
        created_by: 'test-user',
        lines: [
          { account_number: 1930, debit_amount: 1000, description: 'Deposit' },
          { account_number: 2010, credit_amount: 1000, description: 'Capital' }
        ]
      };

      const input2: JournalEntryCreateInput = {
        entry_date: new Date('2024-01-20'),
        description: 'Second transaction',
        created_by: 'test-user',
        lines: [
          { account_number: 1930, credit_amount: 300, description: 'Payment' },
          { account_number: 6110, debit_amount: 300, description: 'Office supplies' }
        ]
      };

      const entry1 = await journalEntryService.createJournalEntry(input1);
      const posted1 = await journalEntryService.postJournalEntry(entry1.journal_id, 'test-user');
      await ledgerService.postJournalEntry(posted1, 'test-user');

      const entry2 = await journalEntryService.createJournalEntry(input2);
      const posted2 = await journalEntryService.postJournalEntry(entry2.journal_id, 'test-user');
      await ledgerService.postJournalEntry(posted2, 'test-user');

      const activity = ledgerService.getAccountActivity(1930, periodStart, periodEnd);

      expect(activity).not.toBeNull();
      expect(activity!.account_number).toBe(1930);
      expect(activity!.transactions).toHaveLength(2);
      expect(activity!.period_debits).toBe(1000);
      expect(activity!.period_credits).toBe(300);
      expect(activity!.closing_balance).toBe(700); // 1000 - 300
    });

    it('should return null for non-existent account activity', () => {
      const periodStart = new Date('2024-01-01');
      const periodEnd = new Date('2024-01-31');

      const activity = ledgerService.getAccountActivity(9999, periodStart, periodEnd);
      expect(activity).toBeNull();
    });
  });
});