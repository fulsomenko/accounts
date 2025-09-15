// Chart of Accounts Tests
import { describe, it, expect } from 'vitest';
import {
  CHART_OF_ACCOUNTS,
  AccountType,
  getAccountByNumber,
  getAccountsByType,
  getAssetAccounts,
  getLiabilityAccounts,
  getEquityAccounts,
  getRevenueAccounts,
  getExpenseAccounts,
  getBankAccount,
  getCashAccount,
  getVATReceivableAccount,
  getVATPayableAccount,
  getAccountsPayableAccount,
  getAccountsReceivableAccount,
  type ChartOfAccount
} from './chart-of-accounts.js';

describe('Chart of Accounts', () => {
  describe('BAS Account Structure', () => {
    it('should have accounts in correct BAS ranges', () => {
      const assets = CHART_OF_ACCOUNTS.filter(acc => acc.account_type === AccountType.ASSETS);
      const liabilities = CHART_OF_ACCOUNTS.filter(acc => acc.account_type === AccountType.LIABILITIES);
      const equity = CHART_OF_ACCOUNTS.filter(acc => acc.account_type === AccountType.EQUITY);
      const revenue = CHART_OF_ACCOUNTS.filter(acc => acc.account_type === AccountType.REVENUE);
      const expenses = CHART_OF_ACCOUNTS.filter(acc => acc.account_type === AccountType.EXPENSES);

      // Assets should be in 1000-1999 range
      assets.forEach(account => {
        expect(account.account_number).toBeGreaterThanOrEqual(1000);
        expect(account.account_number).toBeLessThan(2000);
      });

      // Liabilities and Equity should be in 2000-2999 range
      [...liabilities, ...equity].forEach(account => {
        expect(account.account_number).toBeGreaterThanOrEqual(2000);
        expect(account.account_number).toBeLessThan(3000);
      });

      // Revenue should be in 3000-3999 range
      revenue.forEach(account => {
        expect(account.account_number).toBeGreaterThanOrEqual(3000);
        expect(account.account_number).toBeLessThan(4000);
      });

      // Expenses should be in 4000-8999 range
      expenses.forEach(account => {
        expect(account.account_number).toBeGreaterThanOrEqual(4000);
        expect(account.account_number).toBeLessThan(9000);
      });
    });

    it('should have all accounts marked as active by default', () => {
      CHART_OF_ACCOUNTS.forEach(account => {
        expect(account.is_active).toBe(true);
      });
    });

    it('should have unique account numbers', () => {
      const accountNumbers = CHART_OF_ACCOUNTS.map(acc => acc.account_number);
      const uniqueNumbers = new Set(accountNumbers);
      expect(uniqueNumbers.size).toBe(accountNumbers.length);
    });

    it('should have non-empty account names', () => {
      CHART_OF_ACCOUNTS.forEach(account => {
        expect(account.account_name).toBeTruthy();
        expect(account.account_name.length).toBeGreaterThan(0);
      });
    });

    it('should have proper descriptions', () => {
      CHART_OF_ACCOUNTS.forEach(account => {
        expect(account.description).toBeTruthy();
        expect(account.description.length).toBeGreaterThan(0);
      });
    });
  });

  describe('Account Type Classification', () => {
    it('should correctly classify asset accounts', () => {
      const expectedAssets = [1010, 1020, 1030, 1040, 1050, 1220, 1510, 1630, 1650, 1910, 1930];
      
      expectedAssets.forEach(accountNumber => {
        const account = getAccountByNumber(accountNumber);
        expect(account).toBeDefined();
        expect(account!.account_type).toBe(AccountType.ASSETS);
      });
    });

    it('should correctly classify liability accounts', () => {
      const expectedLiabilities = [2440, 2510, 2610, 2620, 2630];
      
      expectedLiabilities.forEach(accountNumber => {
        const account = getAccountByNumber(accountNumber);
        expect(account).toBeDefined();
        expect(account!.account_type).toBe(AccountType.LIABILITIES);
      });
    });

    it('should correctly classify equity accounts', () => {
      const expectedEquity = [2010, 2018, 2091, 2099];
      
      expectedEquity.forEach(accountNumber => {
        const account = getAccountByNumber(accountNumber);
        expect(account).toBeDefined();
        expect(account!.account_type).toBe(AccountType.EQUITY);
      });
    });

    it('should correctly classify revenue accounts', () => {
      const expectedRevenue = [3001, 3002, 3003, 3051, 3052];
      
      expectedRevenue.forEach(accountNumber => {
        const account = getAccountByNumber(accountNumber);
        expect(account).toBeDefined();
        expect(account!.account_type).toBe(AccountType.REVENUE);
      });
    });

    it('should correctly classify expense accounts', () => {
      const expectedExpenses = [4000, 5410, 6110, 6212, 6250, 6300, 6330, 6340, 6350, 6420, 6570, 6590, 6911, 6970, 7010, 7510, 8310, 8410, 8910];
      
      expectedExpenses.forEach(accountNumber => {
        const account = getAccountByNumber(accountNumber);
        expect(account).toBeDefined();
        expect(account!.account_type).toBe(AccountType.EXPENSES);
      });
    });
  });

  describe('VAT Code Assignments', () => {
    it('should have VAT codes assigned to relevant accounts', () => {
      // Check VAT receivable account
      const vatReceivable = getAccountByNumber(1650);
      expect(vatReceivable).toBeDefined();
      expect(vatReceivable!.vat_code).toBe('INPUT_VAT');

      // Check VAT payable account
      const vatPayable = getAccountByNumber(2630);
      expect(vatPayable).toBeDefined();
      expect(vatPayable!.vat_code).toBe('OUTPUT_VAT');

      // Check revenue accounts with VAT
      const domesticSales = getAccountByNumber(3001);
      expect(domesticSales!.vat_code).toBe('SE_25');

      const euSales = getAccountByNumber(3002);
      expect(euSales!.vat_code).toBe('EU_VARIABLE');

      const exportSales = getAccountByNumber(3003);
      expect(exportSales!.vat_code).toBe('EXPORT_0');
    });

    it('should have consistent VAT codes for similar account types', () => {
      // Most expense accounts should have SE_25 VAT code
      const expenseAccountsWithVat = [4000, 5410, 6110, 6212, 6250, 6300, 6330, 6340, 6350, 6420, 6590, 6911, 6970];
      
      expenseAccountsWithVat.forEach(accountNumber => {
        const account = getAccountByNumber(accountNumber);
        expect(account!.vat_code).toBe('SE_25');
      });

      // Some accounts should not have VAT (like payroll and bank charges)
      const bankCharges = getAccountByNumber(6570);
      expect(bankCharges!.vat_code).toBeUndefined();

      const salaries = getAccountByNumber(7010);
      expect(salaries!.vat_code).toBeUndefined();
    });
  });

  describe('Account Lookup Functions', () => {
    it('should find account by number', () => {
      const bankAccount = getAccountByNumber(1930);
      expect(bankAccount).toBeDefined();
      expect(bankAccount!.account_number).toBe(1930);
      expect(bankAccount!.account_name).toBe('Bank Account');
      expect(bankAccount!.account_type).toBe(AccountType.ASSETS);
    });

    it('should return undefined for non-existent account', () => {
      const nonExistent = getAccountByNumber(9999);
      expect(nonExistent).toBeUndefined();
    });

    it('should filter accounts by type', () => {
      const assets = getAccountsByType(AccountType.ASSETS);
      const liabilities = getAccountsByType(AccountType.LIABILITIES);
      const equity = getAccountsByType(AccountType.EQUITY);
      const revenue = getAccountsByType(AccountType.REVENUE);
      const expenses = getAccountsByType(AccountType.EXPENSES);

      // Check that all returned accounts have correct type
      assets.forEach(account => {
        expect(account.account_type).toBe(AccountType.ASSETS);
      });
      liabilities.forEach(account => {
        expect(account.account_type).toBe(AccountType.LIABILITIES);
      });
      equity.forEach(account => {
        expect(account.account_type).toBe(AccountType.EQUITY);
      });
      revenue.forEach(account => {
        expect(account.account_type).toBe(AccountType.REVENUE);
      });
      expenses.forEach(account => {
        expect(account.account_type).toBe(AccountType.EXPENSES);
      });

      // Check that we have accounts in each category
      expect(assets.length).toBeGreaterThan(0);
      expect(liabilities.length).toBeGreaterThan(0);
      expect(equity.length).toBeGreaterThan(0);
      expect(revenue.length).toBeGreaterThan(0);
      expect(expenses.length).toBeGreaterThan(0);
    });

    it('should provide type-specific helper functions', () => {
      const assets = getAssetAccounts();
      const liabilities = getLiabilityAccounts();
      const equity = getEquityAccounts();
      const revenue = getRevenueAccounts();
      const expenses = getExpenseAccounts();

      expect(assets.length).toBe(getAccountsByType(AccountType.ASSETS).length);
      expect(liabilities.length).toBe(getAccountsByType(AccountType.LIABILITIES).length);
      expect(equity.length).toBe(getAccountsByType(AccountType.EQUITY).length);
      expect(revenue.length).toBe(getAccountsByType(AccountType.REVENUE).length);
      expect(expenses.length).toBe(getAccountsByType(AccountType.EXPENSES).length);
    });
  });

  describe('Common Account Shortcuts', () => {
    it('should provide correct bank account shortcut', () => {
      const bankAccount = getBankAccount();
      expect(bankAccount).toBeDefined();
      expect(bankAccount!.account_number).toBe(1930);
      expect(bankAccount!.account_type).toBe(AccountType.ASSETS);
    });

    it('should provide correct cash account shortcut', () => {
      const cashAccount = getCashAccount();
      expect(cashAccount).toBeDefined();
      expect(cashAccount!.account_number).toBe(1910);
      expect(cashAccount!.account_type).toBe(AccountType.ASSETS);
    });

    it('should provide correct VAT accounts shortcuts', () => {
      const vatReceivable = getVATReceivableAccount();
      expect(vatReceivable).toBeDefined();
      expect(vatReceivable!.account_number).toBe(1650);
      expect(vatReceivable!.account_type).toBe(AccountType.ASSETS);

      const vatPayable = getVATPayableAccount();
      expect(vatPayable).toBeDefined();
      expect(vatPayable!.account_number).toBe(2630);
      expect(vatPayable!.account_type).toBe(AccountType.LIABILITIES);
    });

    it('should provide correct receivables and payables shortcuts', () => {
      const receivables = getAccountsReceivableAccount();
      expect(receivables).toBeDefined();
      expect(receivables!.account_number).toBe(1510);
      expect(receivables!.account_type).toBe(AccountType.ASSETS);

      const payables = getAccountsPayableAccount();
      expect(payables).toBeDefined();
      expect(payables!.account_number).toBe(2440);
      expect(payables!.account_type).toBe(AccountType.LIABILITIES);
    });
  });

  describe('Game Studio Specific Accounts', () => {
    it('should have game-specific revenue accounts', () => {
      const domesticGameSales = getAccountByNumber(3001);
      expect(domesticGameSales).toBeDefined();
      expect(domesticGameSales!.account_name).toBe('Sales of Goods - Sweden');
      expect(domesticGameSales!.vat_code).toBe('SE_25');

      const euGameSales = getAccountByNumber(3002);
      expect(euGameSales).toBeDefined();
      expect(euGameSales!.account_name).toBe('Sales of Goods - EU');
      expect(euGameSales!.vat_code).toBe('EU_VARIABLE');

      const exportGameSales = getAccountByNumber(3003);
      expect(exportGameSales).toBeDefined();
      expect(exportGameSales!.account_name).toBe('Sales of Goods - Export');
      expect(exportGameSales!.vat_code).toBe('EXPORT_0');

      const serviceSales = getAccountByNumber(3051);
      expect(serviceSales).toBeDefined();
      expect(serviceSales!.account_name).toBe('Sales of Services - Sweden');
    });

    it('should have business-relevant expense accounts', () => {
      // Development and office expenses
      const equipment = getAccountByNumber(6300);
      expect(equipment).toBeDefined();
      expect(equipment!.account_name).toBe('Equipment Purchases');

      const consulting = getAccountByNumber(6330);
      expect(consulting).toBeDefined();
      expect(consulting!.account_name).toBe('Consulting Services');

      const legal = getAccountByNumber(6340);
      expect(legal).toBeDefined();
      expect(legal!.account_name).toBe('Legal Services');

      const accounting = getAccountByNumber(6350);
      expect(accounting).toBeDefined();
      expect(accounting!.account_name).toBe('Accounting Services');

      const travel = getAccountByNumber(6250);
      expect(travel).toBeDefined();
      expect(travel!.account_name).toBe('Travel Expenses');
    });

    it('should have appropriate asset accounts for game studio', () => {
      const equipment = getAccountByNumber(1220);
      expect(equipment).toBeDefined();
      expect(equipment!.account_name).toBe('Equipment and Tools');
      expect(equipment!.account_type).toBe(AccountType.ASSETS);

      const patents = getAccountByNumber(1020);
      expect(patents).toBeDefined();
      expect(patents!.account_name).toBe('Patents and Licenses');
      expect(patents!.account_type).toBe(AccountType.ASSETS);

      const trademarks = getAccountByNumber(1040);
      expect(trademarks).toBeDefined();
      expect(trademarks!.account_name).toBe('Trademarks');
      expect(trademarks!.account_type).toBe(AccountType.ASSETS);
    });
  });

  describe('Swedish Compliance', () => {
    it('should have required equity structure for AB (limited company)', () => {
      const shareCapital = getAccountByNumber(2010);
      expect(shareCapital).toBeDefined();
      expect(shareCapital!.account_name).toBe('Share Capital');
      expect(shareCapital!.account_type).toBe(AccountType.EQUITY);

      const reserveFund = getAccountByNumber(2018);
      expect(reserveFund).toBeDefined();
      expect(reserveFund!.account_name).toBe('Reserve Fund');
      expect(reserveFund!.account_type).toBe(AccountType.EQUITY);

      const retainedEarnings = getAccountByNumber(2091);
      expect(retainedEarnings).toBeDefined();
      expect(retainedEarnings!.account_name).toBe('Retained Earnings');
      expect(retainedEarnings!.account_type).toBe(AccountType.EQUITY);

      const currentYearResult = getAccountByNumber(2099);
      expect(currentYearResult).toBeDefined();
      expect(currentYearResult!.account_name).toBe('Current Year Result');
      expect(currentYearResult!.account_type).toBe(AccountType.EQUITY);
    });

    it('should have Swedish tax and employment accounts', () => {
      const taxLiabilities = getAccountByNumber(2610);
      expect(taxLiabilities).toBeDefined();
      expect(taxLiabilities!.account_name).toBe('Tax Liabilities');
      expect(taxLiabilities!.account_type).toBe(AccountType.LIABILITIES);

      const payrollTax = getAccountByNumber(2620);
      expect(payrollTax).toBeDefined();
      expect(payrollTax!.account_name).toBe('Payroll Tax');
      expect(payrollTax!.account_type).toBe(AccountType.LIABILITIES);

      const employeeSalaries = getAccountByNumber(7010);
      expect(employeeSalaries).toBeDefined();
      expect(employeeSalaries!.account_name).toBe('Employee Salaries');
      expect(employeeSalaries!.account_type).toBe(AccountType.EXPENSES);

      const employerContributions = getAccountByNumber(7510);
      expect(employerContributions).toBeDefined();
      expect(employerContributions!.account_name).toBe('Employer Contributions');
      expect(employerContributions!.account_type).toBe(AccountType.EXPENSES);
    });

    it('should support Swedish VAT reporting requirements', () => {
      // Input VAT (deductible)
      const inputVat = getVATReceivableAccount();
      expect(inputVat!.vat_code).toBe('INPUT_VAT');

      // Output VAT (payable)
      const outputVat = getVATPayableAccount();
      expect(outputVat!.vat_code).toBe('OUTPUT_VAT');

      // Tax account for general tax liabilities
      const taxAccount = getAccountByNumber(1630);
      expect(taxAccount).toBeDefined();
      expect(taxAccount!.account_name).toBe('Tax Account');
    });
  });

  describe('Data Integrity', () => {
    it('should have consistent account structure', () => {
      CHART_OF_ACCOUNTS.forEach(account => {
        // All accounts should have required fields
        expect(account.account_number).toBeTypeOf('number');
        expect(account.account_name).toBeTypeOf('string');
        expect(account.account_type).toBeTypeOf('string');
        expect(account.description).toBeTypeOf('string');
        expect(account.is_active).toBeTypeOf('boolean');

        // Account number should be positive
        expect(account.account_number).toBeGreaterThan(0);

        // Account type should be valid
        expect(Object.values(AccountType)).toContain(account.account_type);

        // VAT code should be string if present
        if (account.vat_code) {
          expect(account.vat_code).toBeTypeOf('string');
          expect(account.vat_code.length).toBeGreaterThan(0);
        }

        // Parent account should be valid if present
        if (account.parent_account) {
          expect(account.parent_account).toBeTypeOf('number');
          expect(account.parent_account).toBeGreaterThan(0);
        }
      });
    });

    it('should have no duplicate account names', () => {
      const accountNames = CHART_OF_ACCOUNTS.map(acc => acc.account_name);
      const uniqueNames = new Set(accountNames);
      expect(uniqueNames.size).toBe(accountNames.length);
    });

    it('should have logical account number assignments', () => {
      // Assets should be sorted numerically
      const assets = getAssetAccounts();
      for (let i = 1; i < assets.length; i++) {
        const currentAccount = assets[i];
        const previousAccount = assets[i-1];
        expect(currentAccount).toBeDefined();
        expect(previousAccount).toBeDefined();
        expect(currentAccount?.account_number).toBeGreaterThan(previousAccount?.account_number ?? 0);
      }

      // Same for other account types
      const liabilities = getLiabilityAccounts();
      for (let i = 1; i < liabilities.length; i++) {
        const currentAccount = liabilities[i];
        const previousAccount = liabilities[i-1];
        expect(currentAccount).toBeDefined();
        expect(previousAccount).toBeDefined();
        expect(currentAccount?.account_number).toBeGreaterThan(previousAccount?.account_number ?? 0);
      }

      const revenue = getRevenueAccounts();
      for (let i = 1; i < revenue.length; i++) {
        const currentAccount = revenue[i];
        const previousAccount = revenue[i-1];
        expect(currentAccount).toBeDefined();
        expect(previousAccount).toBeDefined();
        expect(currentAccount?.account_number).toBeGreaterThan(previousAccount?.account_number ?? 0);
      }

      const expenses = getExpenseAccounts();
      for (let i = 1; i < expenses.length; i++) {
        const currentAccount = expenses[i];
        const previousAccount = expenses[i-1];
        expect(currentAccount).toBeDefined();
        expect(previousAccount).toBeDefined();
        expect(currentAccount?.account_number).toBeGreaterThan(previousAccount?.account_number ?? 0);
      }
    });
  });
});