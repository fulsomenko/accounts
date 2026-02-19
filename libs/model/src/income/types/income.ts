import { IncomeCategory } from './category.js';

export interface IncomeEntry {
  income_id: string;
  amount: number;           // Net amount (excluding VAT)
  sek_amount: number;       // Gross amount (including VAT)
  vat_amount?: number;      // VAT amount
  vat_rate?: number;        // VAT rate as decimal (0.25 for 25%)
  category: IncomeCategory;
  description: string;
  account_number: number;   // BAS account number
  income_date: Date;
  currency: string;         // ISO currency code
  exchange_rate?: number;   // If not SEK
  customer_id?: string;     // Reference to customer
  invoice_number?: string;  // Invoice reference
  payment_date?: Date;      // When payment was received
  payment_method?: string;  // Cash, bank transfer, card, etc.
  notes?: string;
  created_at: Date;
  updated_at: Date;
  /** Whether the income is archived (soft delete) */
  archived?: boolean;
  /** When the income was archived */
  archived_at?: Date;
  /** Who archived the income */
  archived_by?: string;
  /** Related journal entry ID (for immutability checking) */
  journal_entry_id?: string;
}

export interface IncomeCreateInput {
  amount: number;
  category: IncomeCategory;
  description: string;
  currency?: string;
  exchange_rate?: number;
  customer_id?: string;
  invoice_number?: string;
  payment_date?: Date;
  payment_method?: string;
  notes?: string;
}

export interface IncomeUpdateInput extends Partial<IncomeCreateInput> {
  income_id: string;
}

export interface IncomeSummary {
  total_revenue: number;
  total_vat: number;
  total_gross: number;
  income_count: number;
  by_category: Record<string, number>;
  by_month?: Record<string, number>;
  period?: string;
}