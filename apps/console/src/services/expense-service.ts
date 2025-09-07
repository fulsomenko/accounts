import { BusinessExpense, ExpenseCategory, Currency } from '@accounting/model';
import { calculateVat } from '../utils/vat-calculator.js';
import fs from 'fs';
import path from 'path';

export interface CreateExpenseOptions {
  amount: number;
  category: ExpenseCategory;
  description: string;
  currency?: Currency;
  vendor_name?: string;
  business_percentage?: number;
  vat_included?: boolean;
  country?: string;
}

export class ExpenseService {
  private expenses: BusinessExpense[] = [];
  private dataFile: string;

  constructor() {
    this.dataFile = path.join(process.cwd(), 'expenses.json');
    this.loadExpenses();
  }

  createExpense(options: CreateExpenseOptions): BusinessExpense {
    const {
      amount,
      category,
      description,
      currency = Currency.SEK,
      vendor_name,
      business_percentage = 100,
      vat_included = true,
      country = 'SE'
    } = options;

    // Calculate VAT if needed
    let vat_amount = 0;
    let vat_rate = 0;
    let net_amount = amount;

    if (vat_included && country === 'SE') {
      const vatCalc = calculateVat(amount, country);
      vat_amount = vatCalc.vat_amount;
      vat_rate = vatCalc.vat_rate;
      net_amount = vatCalc.net_amount;
    }

    const expense: BusinessExpense = {
      expense_id: `exp_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`,
      category,
      description,
      amount: net_amount,
      currency,
      sek_amount: currency === Currency.SEK ? net_amount : net_amount, // TODO: Add currency conversion
      expense_date: new Date(),
      payment_method: 'company_card',
      business_percentage,
      vat_amount,
      vat_rate,
      is_recurring: false,
      account_number: this.getAccountNumber(category),
      notes: 'Added via console application',
      ...(vendor_name && { vendor_name })
    };

    this.expenses.push(expense);
    this.saveExpenses();

    return expense;
  }

  getExpenses(): BusinessExpense[] {
    return [...this.expenses];
  }

  getExpensesByCategory(category: ExpenseCategory): BusinessExpense[] {
    return this.expenses.filter(expense => expense.category === category);
  }

  getExpensesByDateRange(startDate: Date, endDate: Date): BusinessExpense[] {
    return this.expenses.filter(expense => 
      expense.expense_date >= startDate && expense.expense_date <= endDate
    );
  }

  getTotalExpenses(): number {
    return this.expenses.reduce((total, expense) => total + expense.sek_amount, 0);
  }

  getTotalVat(): number {
    return this.expenses.reduce((total, expense) => total + (expense.vat_amount || 0), 0);
  }

  generateMonthlySummary(year: number, month: number): {
    total_expenses: number;
    total_vat: number;
    by_category: Record<ExpenseCategory, number>;
    expense_count: number;
  } {
    const startDate = new Date(year, month - 1, 1);
    const endDate = new Date(year, month, 0, 23, 59, 59, 999);
    
    const monthlyExpenses = this.getExpensesByDateRange(startDate, endDate);
    
    const by_category = {} as Record<ExpenseCategory, number>;
    let total_expenses = 0;
    let total_vat = 0;

    for (const expense of monthlyExpenses) {
      total_expenses += expense.sek_amount;
      total_vat += expense.vat_amount || 0;
      
      if (!by_category[expense.category]) {
        by_category[expense.category] = 0;
      }
      by_category[expense.category] += expense.sek_amount;
    }

    return {
      total_expenses,
      total_vat,
      by_category,
      expense_count: monthlyExpenses.length
    };
  }

  private loadExpenses(): void {
    try {
      const data = fs.readFileSync(this.dataFile, 'utf-8');
      const parsed = JSON.parse(data);
      this.expenses = parsed.map((expense: any) => ({
        ...expense,
        expense_date: new Date(expense.expense_date)
      }));
    } catch (error) {
      // File doesn't exist or is invalid, start with empty array
      this.expenses = [];
    }
  }

  private saveExpenses(): void {
    try {
      fs.writeFileSync(this.dataFile, JSON.stringify(this.expenses, null, 2));
    } catch (error) {
      console.error('Error saving expenses:', error);
    }
  }

  private getAccountNumber(category: ExpenseCategory): number {
    // Swedish BAS (Baskontoplan) account numbers
    const accountMappings: Record<ExpenseCategory, number> = {
      office_supplies: 6110, // Kontorsmaterial
      travel: 6250,          // Resor
      meals: 6420,           // Representation
      marketing: 6110,       // Marknadsföring  
      software: 6212,        // Programvara
      equipment: 6300,       // Inventarier
      rent: 6911,            // Lokalhyra
      utilities: 6970,       // Övriga lokalkostnader
      phone: 6212,           // Telekommunikation
      internet: 6212,        // Internet
      insurance: 6910,       // Försäkringar
      consulting: 6330,      // Konsulttjänster
      legal: 6340,           // Juridiska tjänster
      accounting: 6350,      // Redovisningstjänster
      bank_fees: 6570,       // Bankavgifter
      other: 6590            // Övriga rörelsekostnader
    };

    return accountMappings[category] || 6590; // Default to "Övriga rörelsekostnader"
  }
}