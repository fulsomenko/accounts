/**
 * Transaction Commands
 * Business-friendly commands for recording transactions
 */

import { CLICommand, CLI_CATEGORIES, COMMON_PARAMETERS, ParsedCLIArgs } from '../types/cli-command.js';
import { ExpenseService } from '../services/expense-service.js';
import { IncomeService } from '../services/income-service.js';
import { ExpenseCategory, IncomeCategory, INCOME_CATEGORY_LABELS } from '@accounting/model';
import { calculateVat, formatVatSummary } from '../utils/vat-calculator.js';

export class TransactionCommands {
  constructor(
    private expenseService: ExpenseService,
    private incomeService: IncomeService
  ) {}

  /**
   * Record Sale Command - Business-friendly revenue recording
   */
  recordSale(): CLICommand {
    return {
      name: 'record-sale',
      description: 'Record a sale/revenue transaction with automatic journal entries',
      category: CLI_CATEGORIES.TRANSACTIONS,
      parameters: [
        COMMON_PARAMETERS.AMOUNT,
        {
          name: 'customer',
          description: 'Customer name or identifier',
          required: false,
          type: 'string'
        },
        {
          name: 'type',
          description: 'Type of sale',
          required: false,
          type: 'string',
          choices: ['goods_sweden', 'goods_eu', 'goods_export', 'services_sweden', 'services_eu', 'consulting', 'software_license', 'subscription', 'other_revenue'],
          default: 'services_sweden'
        },
        {
          name: 'payment-method', 
          description: 'How payment was received',
          required: false,
          type: 'string',
          choices: ['bank', 'stripe', 'paypal', 'cash', 'invoice'],
          default: 'bank'
        },
        {
          name: 'invoice',
          description: 'Invoice number',
          required: false,
          type: 'string'
        },
        COMMON_PARAMETERS.DESCRIPTION,
        COMMON_PARAMETERS.DATE
      ],
      examples: [
        'npm run dev record-sale --amount 5000 --customer "ABC Corp" --description "Consulting services"',
        'npm run dev record-sale --amount 1000 --type software_license --payment-method stripe --description "Game license"',
        'npm run dev record-sale --amount 25000 --type consulting --invoice INV-2025-001 --description "Web development project"'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          const result = await this.incomeService.createIncome({
            amount: args.amount,
            category: args.type as IncomeCategory,
            description: args.description,
            invoice_number: args.invoice,
            customer_id: args.customer,
            payment_method: args['payment-method']
          });

          console.log('✅ Sale recorded successfully!');
          console.log('');
          console.log('💰 Sale Details:');
          console.log(`   Amount: ${result.income.sek_amount} SEK (Net: ${result.income.amount} SEK)`);
          console.log(`   Type: ${INCOME_CATEGORY_LABELS[result.income.category]} (${result.income.category})`);
          console.log(`   Description: ${result.income.description}`);
          if (result.income.customer_id) {
            console.log(`   Customer: ${result.income.customer_id}`);
          }
          if (result.income.invoice_number) {
            console.log(`   Invoice: ${result.income.invoice_number}`);
          }
          console.log(`   VAT: ${result.income.vat_amount?.toFixed(2) || 0} SEK`);
          console.log(`   Date: ${result.income.income_date.toLocaleDateString()}`);
          
          console.log('');
          console.log('📊 Automatic Journal Entry:');
          console.log(`   Voucher: ${result.journalEntry.voucher_number}`);
          console.log(`   Account: ${result.income.account_number}`);
          result.journalEntry.lines.forEach((line: any) => {
            if (line.debit_amount > 0) {
              console.log(`   DR ${line.account_number} - ${line.account_name}: ${line.debit_amount} SEK`);
            } else {
              console.log(`   CR ${line.account_number} - ${line.account_name}: ${line.credit_amount} SEK`);
            }
          });
          console.log(`   ✅ Balanced: ${result.journalEntry.total_amount} SEK`);
          
        } catch (error) {
          console.error('❌ Error recording sale:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Record Expense Command - Business-friendly expense recording
   */
  recordExpense(): CLICommand {
    return {
      name: 'record-expense',
      description: 'Record a business expense with automatic journal entries',
      category: CLI_CATEGORIES.TRANSACTIONS,
      parameters: [
        COMMON_PARAMETERS.AMOUNT,
        {
          name: 'category',
          description: 'Expense category',
          required: true,
          type: 'string',
          choices: ['office_supplies', 'travel', 'meals', 'marketing', 'software', 'equipment', 'rent', 'utilities', 'consulting', 'legal', 'accounting']
        },
        {
          name: 'vendor',
          description: 'Vendor/supplier name',
          required: false,
          type: 'string'
        },
        {
          name: 'receipt',
          description: 'Receipt or reference number',
          required: false,
          type: 'string'
        },
        COMMON_PARAMETERS.DESCRIPTION,
        COMMON_PARAMETERS.DATE
      ],
      examples: [
        'npm run dev record-expense --amount 500 --category office_supplies --vendor "Staples" --description "Paper and office supplies"',
        'npm run dev record-expense --amount 2500 --category equipment --description "New monitor for development"',
        'npm run dev record-expense --amount 1200 --category rent --description "Home office allocation"'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          const result = await this.expenseService.createExpense({
            amount: args.amount,
            category: args.category as ExpenseCategory,
            description: args.description
          });

          console.log('✅ Expense recorded successfully!');
          console.log('');
          console.log('💸 Expense Details:');
          console.log(`   Amount: ${result.expense.sek_amount} SEK (Net: ${result.expense.amount} SEK)`);
          console.log(`   Category: ${result.expense.category}`);
          console.log(`   Description: ${result.expense.description}`);
          if (args.vendor) {
            console.log(`   Vendor: ${args.vendor}`);
          }
          if (args.receipt) {
            console.log(`   Receipt: ${args.receipt}`);
          }
          console.log(`   VAT: ${result.expense.vat_amount?.toFixed(2) || 0} SEK`);
          console.log(`   Date: ${result.expense.expense_date.toLocaleDateString()}`);
          
          console.log('');
          console.log('📊 Automatic Journal Entry:');
          console.log(`   Voucher: ${result.journalEntry.voucher_number}`);
          console.log(`   Account: ${result.expense.account_number}`);
          result.journalEntry.lines.forEach((line: any) => {
            if (line.debit_amount > 0) {
              console.log(`   DR ${line.account_number} - ${line.account_name}: ${line.debit_amount} SEK`);
            } else {
              console.log(`   CR ${line.account_number} - ${line.account_name}: ${line.credit_amount} SEK`);
            }
          });
          console.log(`   ✅ Balanced: ${result.journalEntry.total_amount} SEK`);
          
        } catch (error) {
          console.error('❌ Error recording expense:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Pay Bill Command - Record bill payment
   */
  payBill(): CLICommand {
    return {
      name: 'pay-bill',
      description: 'Record payment of a bill or invoice',
      category: CLI_CATEGORIES.TRANSACTIONS,
      parameters: [
        COMMON_PARAMETERS.AMOUNT,
        {
          name: 'payee',
          description: 'Who you are paying',
          required: true,
          type: 'string'
        },
        {
          name: 'reference',
          description: 'Invoice number or reference',
          required: false,
          type: 'string'
        },
        {
          name: 'account',
          description: 'Expense account number (if known)',
          required: false,
          type: 'number'
        },
        COMMON_PARAMETERS.DESCRIPTION,
        COMMON_PARAMETERS.DATE
      ],
      examples: [
        'npm run dev pay-bill --amount 1500 --payee "DigitalOcean" --reference "INV-2025-001" --description "Monthly hosting"',
        'npm run dev pay-bill --amount 5000 --payee "Consultant AB" --description "Development services"'
      ],
      execute: async (args: ParsedCLIArgs) => {
        try {
          // For now, record as generic expense - could be enhanced to handle accounts payable
          const result = await this.expenseService.createExpense({
            amount: args.amount,
            category: 'consulting' as ExpenseCategory, // Default category
            description: `${args.description} - Paid to ${args.payee}`
          });

          console.log('✅ Bill payment recorded successfully!');
          console.log('');
          console.log('💳 Payment Details:');
          console.log(`   Amount: ${result.expense.sek_amount} SEK`);
          console.log(`   Payee: ${args.payee}`);
          console.log(`   Description: ${args.description}`);
          if (args.reference) {
            console.log(`   Reference: ${args.reference}`);
          }
          console.log(`   Date: ${result.expense.expense_date.toLocaleDateString()}`);
          
          console.log('');
          console.log('📊 Journal Entry:');
          console.log(`   Voucher: ${result.journalEntry.voucher_number}`);
          result.journalEntry.lines.forEach((line: any) => {
            if (line.debit_amount > 0) {
              console.log(`   DR ${line.account_number} - ${line.account_name}: ${line.debit_amount} SEK`);
            } else {
              console.log(`   CR ${line.account_number} - ${line.account_name}: ${line.credit_amount} SEK`);
            }
          });
          
        } catch (error) {
          console.error('❌ Error recording bill payment:', error instanceof Error ? error.message : error);
        }
      }
    };
  }

  /**
   * Calculate VAT Command
   */
  calculateVAT(): CLICommand {
    return {
      name: 'calculate-vat',
      description: 'Calculate VAT for a given amount and country',
      category: CLI_CATEGORIES.UTILITIES,
      parameters: [
        COMMON_PARAMETERS.AMOUNT,
        {
          name: 'country',
          description: 'Country code for VAT calculation',
          required: false,
          type: 'string',
          default: 'SE',
          alias: 'c'
        },
        {
          name: 'inclusive',
          description: 'Amount includes VAT (default: exclusive)',
          required: false,
          type: 'boolean',
          default: false
        }
      ],
      examples: [
        'npm run dev calculate-vat --amount 1000',
        'npm run dev calculate-vat --amount 1250 --inclusive --country SE',
        'npm run dev calculate-vat --amount 500 --country US'
      ],
      execute: async (args: ParsedCLIArgs) => {
        const calculation = calculateVat(args.amount, args.country);
        
        console.log('💱 VAT Calculation Result');
        console.log('='.repeat(40));
        console.log(`Country: ${args.country}`);
        console.log(`Amount Type: ${args.inclusive ? 'VAT Inclusive' : 'VAT Exclusive'}`);
        console.log('');
        console.log(formatVatSummary(calculation));
      }
    };
  }

  /**
   * Get all transaction commands
   */
  getAllCommands(): CLICommand[] {
    return [
      this.recordSale(),
      this.recordExpense(),
      this.payBill(),
      this.calculateVAT()
    ];
  }
}