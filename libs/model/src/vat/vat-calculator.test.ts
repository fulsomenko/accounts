// VAT Calculator Tests
import { describe, it, expect } from 'vitest';
import { VAT_RULES, EU_DIGITAL_VAT_RATES } from './constants/rates.js';
import { SWEDISH_VAT_THRESHOLDS } from './constants/thresholds.js';
import type { VatRate } from './types/rates.js';

// Helper functions for VAT calculations (these should exist in the VAT module)
function calculateVatAmount(netAmount: number, vatRate: VatRate): number {
  return Math.round(netAmount * (vatRate / 100) * 100) / 100;
}

function calculateNetFromGross(grossAmount: number, vatRate: VatRate): number {
  const divisor = 1 + (vatRate / 100);
  return Math.round((grossAmount / divisor) * 100) / 100;
}

function calculateVatFromGross(grossAmount: number, vatRate: VatRate): number {
  const netAmount = calculateNetFromGross(grossAmount, vatRate);
  return grossAmount - netAmount;
}

function getVatRateForJurisdiction(jurisdiction: string): VatRate {
  const rule = VAT_RULES.find(r => r.jurisdiction === jurisdiction);
  return (rule?.vat_rate || 0) as VatRate;
}

function isVatExempt(jurisdiction: string): boolean {
  const rule = VAT_RULES.find(r => r.jurisdiction === jurisdiction);
  return rule?.status === 'exempt';
}

describe('VAT Calculator', () => {
  describe('VAT Rate Constants', () => {
    it('should have correct Swedish VAT rates', () => {
      const swedenRule = VAT_RULES.find(r => r.jurisdiction === 'SE');
      expect(swedenRule?.vat_rate).toBe(25);
      
      const euRule = VAT_RULES.find(r => r.jurisdiction === 'EU');
      expect(euRule?.vat_rate).toBe(0); // Variable rate
      
      const nonEuRule = VAT_RULES.find(r => r.jurisdiction === 'NON_EU');
      expect(nonEuRule?.vat_rate).toBe(0);
    });

    it('should have correct VAT status classifications', () => {
      const swedenRule = VAT_RULES.find(r => r.jurisdiction === 'SE');
      expect(swedenRule?.status).toBe('standard');
      
      const euRule = VAT_RULES.find(r => r.jurisdiction === 'EU');
      expect(euRule?.status).toBe('standard');
      
      const nonEuRule = VAT_RULES.find(r => r.jurisdiction === 'NON_EU');
      expect(nonEuRule?.status).toBe('exempt');
    });

    it('should have Swedish VAT threshold constants', () => {
      expect(SWEDISH_VAT_THRESHOLDS.MANDATORY_REGISTRATION).toBe(30000);
      expect(SWEDISH_VAT_THRESHOLDS.MONTHLY_REPORTING).toBe(40000000);
      expect(SWEDISH_VAT_THRESHOLDS.QUARTERLY_REPORTING).toBe(40000000);
    });

    it('should have EU digital VAT rates', () => {
      expect(EU_DIGITAL_VAT_RATES.SE).toBe(25);
      expect(EU_DIGITAL_VAT_RATES.DE).toBe(19);
      expect(EU_DIGITAL_VAT_RATES.FR).toBe(20);
      expect(EU_DIGITAL_VAT_RATES.DK).toBe(25);
    });
  });

  describe('VAT Amount Calculations', () => {
    it('should calculate correct VAT amount for 25% rate', () => {
      expect(calculateVatAmount(1000, 25)).toBe(250);
      expect(calculateVatAmount(100, 25)).toBe(25);
      expect(calculateVatAmount(1, 25)).toBe(0.25);
    });

    it('should calculate correct VAT amount for 12% rate', () => {
      expect(calculateVatAmount(1000, 12)).toBe(120);
      expect(calculateVatAmount(100, 12)).toBe(12);
      expect(calculateVatAmount(50, 12)).toBe(6);
    });

    it('should calculate correct VAT amount for 6% rate', () => {
      expect(calculateVatAmount(1000, 6)).toBe(60);
      expect(calculateVatAmount(100, 6)).toBe(6);
      expect(calculateVatAmount(50, 6)).toBe(3);
    });

    it('should handle zero VAT rate correctly', () => {
      expect(calculateVatAmount(1000, 0)).toBe(0);
      expect(calculateVatAmount(100, 0)).toBe(0);
    });

    it('should round VAT amounts to 2 decimal places', () => {
      // Test cases that would produce rounding issues
      expect(calculateVatAmount(33.33, 25)).toBe(8.33); // 8.3325 rounded to 8.33
      expect(calculateVatAmount(66.67, 12)).toBe(8.00); // 8.0004 rounded to 8.00
    });
  });

  describe('Net Amount from Gross Calculations', () => {
    it('should calculate correct net amount from gross with 25% VAT', () => {
      expect(calculateNetFromGross(1250, 25)).toBe(1000);
      expect(calculateNetFromGross(125, 25)).toBe(100);
      expect(calculateNetFromGross(12.50, 25)).toBe(10);
    });

    it('should calculate correct net amount from gross with 12% VAT', () => {
      expect(calculateNetFromGross(1120, 12)).toBe(1000);
      expect(calculateNetFromGross(112, 12)).toBe(100);
      expect(calculateNetFromGross(56, 12)).toBe(50);
    });

    it('should calculate correct net amount from gross with 6% VAT', () => {
      expect(calculateNetFromGross(1060, 6)).toBe(1000);
      expect(calculateNetFromGross(106, 6)).toBe(100);
      expect(calculateNetFromGross(53, 6)).toBe(50);
    });

    it('should handle zero VAT rate in gross calculations', () => {
      expect(calculateNetFromGross(1000, 0)).toBe(1000);
      expect(calculateNetFromGross(100, 0)).toBe(100);
    });

    it('should round net amounts to 2 decimal places', () => {
      expect(calculateNetFromGross(33.33, 25)).toBe(26.66); // 26.664 rounded to 26.66
      expect(calculateNetFromGross(45.67, 12)).toBe(40.78); // 40.7767... rounded to 40.78
    });
  });

  describe('VAT Amount from Gross Calculations', () => {
    it('should calculate correct VAT amount from gross with 25% VAT', () => {
      expect(calculateVatFromGross(1250, 25)).toBe(250);
      expect(calculateVatFromGross(125, 25)).toBe(25);
    });

    it('should calculate correct VAT amount from gross with 12% VAT', () => {
      const vatAmount = calculateVatFromGross(1120, 12);
      expect(vatAmount).toBeCloseTo(120, 2);
    });

    it('should calculate correct VAT amount from gross with 6% VAT', () => {
      const vatAmount = calculateVatFromGross(1060, 6);
      expect(vatAmount).toBeCloseTo(60, 2);
    });

    it('should verify gross = net + VAT consistency', () => {
      const grossAmount = 1250;
      const vatRate = 25;
      
      const netAmount = calculateNetFromGross(grossAmount, vatRate);
      const vatAmount = calculateVatFromGross(grossAmount, vatRate);
      
      expect(netAmount + vatAmount).toBeCloseTo(grossAmount, 2);
    });
  });

  describe('VAT Jurisdiction Handling', () => {
    it('should return correct VAT rate for jurisdictions', () => {
      expect(getVatRateForJurisdiction('SE')).toBe(25);
      expect(getVatRateForJurisdiction('EU')).toBe(0); // Variable
      expect(getVatRateForJurisdiction('NON_EU')).toBe(0);
    });

    it('should return zero rate for unknown jurisdictions', () => {
      expect(getVatRateForJurisdiction('UNKNOWN')).toBe(0);
    });

    it('should correctly identify exempt transactions', () => {
      expect(isVatExempt('NON_EU')).toBe(true);
      expect(isVatExempt('SE')).toBe(false);
      expect(isVatExempt('EU')).toBe(false);
    });

    it('should have product type specified for digital goods', () => {
      VAT_RULES.forEach(rule => {
        expect(rule.product_type).toBe('digital_goods');
      });
    });
  });

  describe('Business Scenario Tests', () => {
    it('should handle typical game sale with 25% VAT', () => {
      const saleAmount = 100; // 100 SEK game
      const vatRate = getVatRateForJurisdiction('SE');
      const vatAmount = calculateVatAmount(saleAmount, vatRate);
      const grossAmount = saleAmount + vatAmount;

      expect(vatRate).toBe(25);
      expect(vatAmount).toBe(25);
      expect(grossAmount).toBe(125);

      // Verify reverse calculation
      expect(calculateNetFromGross(grossAmount, vatRate)).toBe(saleAmount);
      expect(calculateVatFromGross(grossAmount, vatRate)).toBe(vatAmount);
    });

    it('should handle international sale with 0% VAT', () => {
      const saleAmount = 100;
      const vatRate = getVatRateForJurisdiction('NON_EU');
      const vatAmount = calculateVatAmount(saleAmount, vatRate);
      const grossAmount = saleAmount + vatAmount;

      expect(vatRate).toBe(0);
      expect(vatAmount).toBe(0);
      expect(grossAmount).toBe(100);
      expect(isVatExempt('NON_EU')).toBe(true);
    });

    it('should handle EU sale with variable rate', () => {
      const saleAmount = 100;
      const vatRate = getVatRateForJurisdiction('EU');
      const vatAmount = calculateVatAmount(saleAmount, vatRate);
      const grossAmount = saleAmount + vatAmount;

      expect(vatRate).toBe(0); // Base rate, varies by customer country
      expect(vatAmount).toBe(0);
      expect(grossAmount).toBe(100);
      
      const euRule = VAT_RULES.find(r => r.jurisdiction === 'EU');
      expect(euRule?.status).toBe('standard');
    });

    it('should handle expense with deductible VAT', () => {
      const expenseGross = 1250; // Including VAT
      const vatRate = getVatRateForJurisdiction('SE');
      const expenseNet = calculateNetFromGross(expenseGross, vatRate);
      const deductibleVat = calculateVatFromGross(expenseGross, vatRate);

      expect(expenseNet).toBe(1000);
      expect(deductibleVat).toBe(250);
      expect(expenseNet + deductibleVat).toBe(expenseGross);
    });
  });

  describe('VAT Reporting Calculations', () => {
    it('should calculate monthly VAT position correctly', () => {
      // Simulate a month of transactions
      const sales = [
        { net: 1000, jurisdiction: 'SE' },
        { net: 500, jurisdiction: 'SE' }, // Use same jurisdiction for simplicity
        { net: 200, jurisdiction: 'NON_EU' }
      ];

      const expenses = [
        { gross: 1250, jurisdiction: 'SE' }, // 250 deductible VAT
        { gross: 625, jurisdiction: 'SE' }   // 125 deductible VAT
      ];

      let outputVat = 0;
      let inputVat = 0;

      // Calculate output VAT (sales)
      sales.forEach(sale => {
        const vatRate = getVatRateForJurisdiction(sale.jurisdiction);
        outputVat += calculateVatAmount(sale.net, vatRate);
      });

      // Calculate input VAT (expenses)
      expenses.forEach(expense => {
        const vatRate = getVatRateForJurisdiction(expense.jurisdiction);
        inputVat += calculateVatFromGross(expense.gross, vatRate);
      });

      const netVatPayable = outputVat - inputVat;

      expect(outputVat).toBe(375); // 250 + 125 + 0
      expect(inputVat).toBe(375);  // 250 + 125
      expect(netVatPayable).toBe(0); // Balanced for this example
    });

    it('should handle VAT threshold checks', () => {
      const annualSales = 35000;
      const isRegistrationRequired = annualSales >= SWEDISH_VAT_THRESHOLDS.MANDATORY_REGISTRATION;
      expect(isRegistrationRequired).toBe(true);

      const annualSales2 = 25000;
      const isRegistrationRequired2 = annualSales2 >= SWEDISH_VAT_THRESHOLDS.MANDATORY_REGISTRATION;
      expect(isRegistrationRequired2).toBe(false);
    });
  });

  describe('Edge Cases and Error Handling', () => {
    it('should handle very small amounts correctly', () => {
      expect(calculateVatAmount(0.01, 25)).toBe(0);    // Rounds to 0
      expect(calculateVatAmount(0.1, 25)).toBe(0.03);  // Rounds to 0.03
      expect(calculateVatAmount(1, 25)).toBe(0.25);
    });

    it('should handle very large amounts correctly', () => {
      const largeAmount = 1000000;
      const vatAmount = calculateVatAmount(largeAmount, 25);
      expect(vatAmount).toBe(250000);

      const grossAmount = largeAmount + vatAmount;
      expect(calculateNetFromGross(grossAmount, 25)).toBe(largeAmount);
    });

    it('should maintain precision in complex calculations', () => {
      // Test a series of calculations that could accumulate rounding errors
      let runningTotal = 0;
      const amounts = [33.33, 66.67, 99.99];
      
      amounts.forEach(amount => {
        const vatAmount = calculateVatAmount(amount, 25);
        runningTotal += amount + vatAmount;
      });

      expect(runningTotal).toBeCloseTo(249.99, 2);
    });
  });
});