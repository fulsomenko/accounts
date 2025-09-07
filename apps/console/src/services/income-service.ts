import { 
  IncomeEntry, 
  IncomeCreateInput, 
  IncomeUpdateInput, 
  IncomeSummary,
  IncomeCategory,
  getAccountForIncomeCategory,
  getVatRateForIncomeCategory
} from '@accounting/model';
import { v4 as uuidv4 } from 'uuid';

export class IncomeService {
  private incomes: IncomeEntry[] = [];

  createIncome(input: IncomeCreateInput): IncomeEntry {
    const now = new Date();
    const account_number = getAccountForIncomeCategory(input.category);
    const vat_rate = getVatRateForIncomeCategory(input.category);
    
    // Calculate VAT and gross amounts
    const vat_amount = input.amount * vat_rate;
    const sek_amount = input.amount + vat_amount;

    const income: IncomeEntry = {
      income_id: uuidv4(),
      amount: input.amount,
      sek_amount,
      vat_amount,
      vat_rate,
      category: input.category,
      description: input.description,
      account_number,
      income_date: now,
      currency: input.currency || 'SEK',
      ...(input.exchange_rate !== undefined && { exchange_rate: input.exchange_rate }),
      ...(input.customer_id !== undefined && { customer_id: input.customer_id }),
      ...(input.invoice_number !== undefined && { invoice_number: input.invoice_number }),
      ...(input.payment_date !== undefined && { payment_date: input.payment_date }),
      ...(input.payment_method !== undefined && { payment_method: input.payment_method }),
      ...(input.notes !== undefined && { notes: input.notes }),
      created_at: now,
      updated_at: now
    };

    this.incomes.push(income);
    return income;
  }

  updateIncome(input: IncomeUpdateInput): IncomeEntry | null {
    const index = this.incomes.findIndex(income => income.income_id === input.income_id);
    
    if (index === -1) {
      return null;
    }

    const existing = this.incomes[index]!;
    
    // Create properly typed updated income
    const updated: IncomeEntry = {
      ...existing,
      ...input,
      updated_at: new Date(),
      // Ensure required fields are present
      amount: input.amount !== undefined ? input.amount : existing.amount,
      category: input.category || existing.category,
      description: input.description || existing.description
    };

    // Recalculate amounts if category or amount changed
    if (input.category || input.amount !== undefined) {
      const account_number = getAccountForIncomeCategory(updated.category);
      const vat_rate = getVatRateForIncomeCategory(updated.category);
      const vat_amount = updated.amount * vat_rate;
      const sek_amount = updated.amount + vat_amount;
      
      updated.account_number = account_number;
      updated.vat_rate = vat_rate;
      updated.vat_amount = vat_amount;
      updated.sek_amount = sek_amount;
    }

    this.incomes[index] = updated;
    return updated;
  }

  deleteIncome(incomeId: string): boolean {
    const index = this.incomes.findIndex(income => income.income_id === incomeId);
    
    if (index === -1) {
      return false;
    }

    this.incomes.splice(index, 1);
    return true;
  }

  getIncome(incomeId: string): IncomeEntry | null {
    return this.incomes.find(income => income.income_id === incomeId) || null;
  }

  getIncomes(): IncomeEntry[] {
    return [...this.incomes].sort((a, b) => b.income_date.getTime() - a.income_date.getTime());
  }

  getIncomesByCategory(category: IncomeCategory): IncomeEntry[] {
    return this.incomes
      .filter(income => income.category === category)
      .sort((a, b) => b.income_date.getTime() - a.income_date.getTime());
  }

  getIncomesByDateRange(startDate: Date, endDate: Date): IncomeEntry[] {
    return this.incomes
      .filter(income => 
        income.income_date >= startDate && 
        income.income_date <= endDate
      )
      .sort((a, b) => b.income_date.getTime() - a.income_date.getTime());
  }

  getTotalRevenue(): number {
    return this.incomes.reduce((sum, income) => sum + income.amount, 0);
  }

  getTotalVat(): number {
    return this.incomes.reduce((sum, income) => sum + (income.vat_amount || 0), 0);
  }

  getTotalGross(): number {
    return this.incomes.reduce((sum, income) => sum + income.sek_amount, 0);
  }

  generateMonthlySummary(year: number, month: number): IncomeSummary {
    const startDate = new Date(year, month - 1, 1);
    const endDate = new Date(year, month, 0, 23, 59, 59, 999);
    
    const monthlyIncomes = this.getIncomesByDateRange(startDate, endDate);
    
    const by_category: Record<string, number> = {};
    let total_revenue = 0;
    let total_vat = 0;

    monthlyIncomes.forEach(income => {
      total_revenue += income.amount;
      total_vat += income.vat_amount || 0;
      
      by_category[income.category] = (by_category[income.category] || 0) + income.amount;
    });

    return {
      total_revenue,
      total_vat,
      income_count: monthlyIncomes.length,
      by_category
    };
  }

  generateAnnualSummary(year: number): IncomeSummary {
    const startDate = new Date(year, 0, 1);
    const endDate = new Date(year, 11, 31, 23, 59, 59, 999);
    
    const yearlyIncomes = this.getIncomesByDateRange(startDate, endDate);
    
    const by_category: Record<string, number> = {};
    const by_month: Record<string, number> = {};
    let total_revenue = 0;
    let total_vat = 0;

    yearlyIncomes.forEach(income => {
      total_revenue += income.amount;
      total_vat += income.vat_amount || 0;
      
      by_category[income.category] = (by_category[income.category] || 0) + income.amount;
      
      const monthKey = `${year}-${String(income.income_date.getMonth() + 1).padStart(2, '0')}`;
      by_month[monthKey] = (by_month[monthKey] || 0) + income.amount;
    });

    return {
      total_revenue,
      total_vat,
      income_count: yearlyIncomes.length,
      by_category,
      by_month
    };
  }

  // Clear all data (useful for testing)
  clear(): void {
    this.incomes = [];
  }

  // Get income statistics
  getIncomeStats(): {
    total_count: number;
    total_revenue: number;
    total_vat: number;
    total_gross: number;
    average_income: number;
    categories: Record<IncomeCategory, { count: number; total: number; average: number }>;
  } {
    const total_count = this.incomes.length;
    const total_revenue = this.getTotalRevenue();
    const total_vat = this.getTotalVat();
    const total_gross = this.getTotalGross();
    const average_income = total_count > 0 ? total_revenue / total_count : 0;

    const categories: Record<string, { count: number; total: number; average: number }> = {};
    
    this.incomes.forEach(income => {
      if (!categories[income.category]) {
        categories[income.category] = { count: 0, total: 0, average: 0 };
      }
      
      const categoryStats = categories[income.category];
      if (categoryStats) {
        categoryStats.count++;
        categoryStats.total += income.amount;
      }
    });

    // Calculate averages
    Object.keys(categories).forEach(category => {
      const categoryStats = categories[category];
      if (categoryStats) {
        categoryStats.average = categoryStats.total / categoryStats.count;
      }
    });

    return {
      total_count,
      total_revenue,
      total_vat,
      total_gross,
      average_income,
      categories: categories as Record<IncomeCategory, { count: number; total: number; average: number }>
    };
  }
}