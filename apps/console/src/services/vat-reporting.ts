import { BusinessExpense, VatTransaction, VatJurisdiction } from '@accounting/model';
import { ExpenseService } from './expense-service.js';

export interface VatReport {
  period: string;
  total_sales: number;
  total_purchases: number;
  vat_on_sales: number;
  vat_on_purchases: number;
  net_vat_liability: number;
  transactions: VatReportTransaction[];
}

export interface VatReportTransaction {
  date: Date;
  description: string;
  net_amount: number;
  vat_amount: number;
  vat_rate: number;
  type: 'sale' | 'purchase';
  jurisdiction: VatJurisdiction;
}

export interface QuarterlyVatSummary {
  quarter: number;
  year: number;
  period_start: Date;
  period_end: Date;
  total_vat_liability: number;
  domestic_sales_vat: number;
  eu_sales_vat: number;
  purchase_vat_deductible: number;
  net_vat_to_pay: number;
}

export class VatReportingService {
  constructor(private expenseService: ExpenseService, private incomeService?: any) {}

  generateMonthlyVatReport(year: number, month: number): VatReport {
    const startDate = new Date(year, month - 1, 1);
    const endDate = new Date(year, month, 0, 23, 59, 59, 999);
    
    const expenses = this.expenseService.getExpensesByDateRange(startDate, endDate);
    
    const transactions: VatReportTransaction[] = [];

    // Process purchase transactions (expenses)
    expenses
      .filter(expense => expense.vat_amount && expense.vat_amount > 0)
      .forEach(expense => {
        transactions.push({
          date: expense.expense_date,
          description: expense.description,
          net_amount: expense.sek_amount - (expense.vat_amount || 0), // Net amount excluding VAT
          vat_amount: expense.vat_amount || 0,
          vat_rate: expense.vat_rate || 0,
          type: 'purchase' as const,
          jurisdiction: 'SE' as VatJurisdiction
        });
      });

    // Process sales transactions (income) if income service is available
    let sales_transactions: VatReportTransaction[] = [];
    if (this.incomeService) {
      const incomes = this.incomeService.getIncomesByDateRange(startDate, endDate);
      
      sales_transactions = incomes
        .filter((income: any) => income.vat_amount && income.vat_amount > 0)
        .map((income: any) => ({
          date: income.income_date,
          description: income.description,
          net_amount: income.amount, // Net amount excluding VAT
          vat_amount: income.vat_amount || 0,
          vat_rate: income.vat_rate || 0,
          type: 'sale' as const,
          jurisdiction: 'SE' as VatJurisdiction
        }));
        
      transactions.push(...sales_transactions);
    }

    const purchase_transactions = transactions.filter(t => t.type === 'purchase');
    const sale_transactions = transactions.filter(t => t.type === 'sale');

    const vat_on_purchases = purchase_transactions.reduce((sum, t) => sum + t.vat_amount, 0);
    const total_purchases = purchase_transactions.reduce((sum, t) => sum + t.net_amount, 0);
    const vat_on_sales = sale_transactions.reduce((sum, t) => sum + t.vat_amount, 0);
    const total_sales = sale_transactions.reduce((sum, t) => sum + t.net_amount, 0);

    return {
      period: `${year}-${month.toString().padStart(2, '0')}`,
      total_sales,
      total_purchases,
      vat_on_sales,
      vat_on_purchases,
      net_vat_liability: vat_on_sales - vat_on_purchases, // VAT owed to tax authority
      transactions
    };
  }

  async generateQuarterlyVatSummary(year: number, quarter: number): Promise<QuarterlyVatSummary> {
    const quarterMonths = {
      1: [1, 2, 3],
      2: [4, 5, 6], 
      3: [7, 8, 9],
      4: [10, 11, 12]
    };

    const months = quarterMonths[quarter as keyof typeof quarterMonths];
    if (!months) {
      throw new Error('Invalid quarter. Must be 1, 2, 3, or 4');
    }

    const period_start = new Date(year, (months[0] ?? 1) - 1, 1);
    const period_end = new Date(year, (months[2] ?? 1), 0, 23, 59, 59, 999);

    let total_vat_liability = 0;
    let purchase_vat_deductible = 0;

    for (const month of months) {
      const monthlyReport = this.generateMonthlyVatReport(year, month);
      total_vat_liability += monthlyReport.vat_on_sales;
      purchase_vat_deductible += monthlyReport.vat_on_purchases;
    }

    const net_vat_to_pay = total_vat_liability - purchase_vat_deductible;

    return {
      quarter,
      year,
      period_start,
      period_end,
      total_vat_liability,
      domestic_sales_vat: total_vat_liability, // Assuming all sales are domestic for now
      eu_sales_vat: 0, // TODO: Add EU sales tracking
      purchase_vat_deductible,
      net_vat_to_pay
    };
  }

  async generateAnnualVatSummary(year: number): Promise<{
    year: number;
    quarterly_summaries: QuarterlyVatSummary[];
    annual_total_vat: number;
    annual_purchase_vat: number;
    annual_net_vat: number;
  }> {
    const quarterly_summaries: QuarterlyVatSummary[] = [];
    let annual_total_vat = 0;
    let annual_purchase_vat = 0;

    for (let quarter = 1; quarter <= 4; quarter++) {
      const quarterlySummary = await this.generateQuarterlyVatSummary(year, quarter);
      quarterly_summaries.push(quarterlySummary);
      annual_total_vat += quarterlySummary.total_vat_liability;
      annual_purchase_vat += quarterlySummary.purchase_vat_deductible;
    }

    return {
      year,
      quarterly_summaries,
      annual_total_vat,
      annual_purchase_vat,
      annual_net_vat: annual_total_vat - annual_purchase_vat
    };
  }

  formatVatReport(report: VatReport): string {
    const lines = [
      `VAT Report for ${report.period}`,
      '='.repeat(30),
      '',
      `Total Sales:      ${report.total_sales.toFixed(2)} SEK`,
      `VAT on Sales:     ${report.vat_on_sales.toFixed(2)} SEK`,
      '',
      `Total Purchases:  ${report.total_purchases.toFixed(2)} SEK`, 
      `VAT on Purchases: ${report.vat_on_purchases.toFixed(2)} SEK`,
      '',
      `Net VAT Liability: ${report.net_vat_liability.toFixed(2)} SEK`,
      ''
    ];

    if (report.transactions.length > 0) {
      lines.push('Transactions:');
      lines.push('-'.repeat(20));
      
      report.transactions.forEach(tx => {
        lines.push(`${tx.date.toLocaleDateString()} | ${tx.description}`);
        lines.push(`  Net: ${tx.net_amount.toFixed(2)} SEK, VAT: ${tx.vat_amount.toFixed(2)} SEK (${tx.vat_rate}%)`);
        lines.push('');
      });
    }

    return lines.join('\n');
  }

  formatQuarterlySummary(summary: QuarterlyVatSummary): string {
    return [
      `Quarterly VAT Summary - Q${summary.quarter} ${summary.year}`,
      '='.repeat(40),
      `Period: ${summary.period_start.toLocaleDateString()} - ${summary.period_end.toLocaleDateString()}`,
      '',
      `Total VAT Liability:     ${summary.total_vat_liability.toFixed(2)} SEK`,
      `Purchase VAT Deductible: ${summary.purchase_vat_deductible.toFixed(2)} SEK`,
      `Net VAT to Pay:         ${summary.net_vat_to_pay.toFixed(2)} SEK`,
      '',
      `Domestic Sales VAT:     ${summary.domestic_sales_vat.toFixed(2)} SEK`,
      `EU Sales VAT:           ${summary.eu_sales_vat.toFixed(2)} SEK`
    ].join('\n');
  }
}