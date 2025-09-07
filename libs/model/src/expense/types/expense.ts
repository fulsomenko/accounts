import type { ExpenseCategory } from './category.js';
import type { Currency } from '../../payment/types/currency.js';

export interface BusinessExpense {
  expense_id: string;
  category: ExpenseCategory;
  description: string;
  amount: number;
  currency: Currency;
  sek_amount: number; // Converted amount
  exchange_rate?: number;
  expense_date: Date;
  payment_method: string;
  vendor_name?: string;
  receipt_reference?: string;
  home_office_percentage?: number; // For home office expenses
  business_percentage: number; // Percentage used for business (default 100)
  vat_amount?: number;
  vat_rate?: number;
  is_recurring: boolean;
  recurring_frequency?: 'monthly' | 'quarterly' | 'yearly';
  account_number?: number; // Link to chart of accounts
  notes?: string;
  metadata?: Record<string, string>;
}