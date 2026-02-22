/**
 * CLI Command Framework Types
 * Defines interfaces for building a comprehensive command-line interface
 * that matches all interactive menu functionality
 */

export interface CLIParameter {
  name: string;
  description: string;
  required: boolean;
  type: 'string' | 'number' | 'boolean' | 'date';
  choices?: string[];
  default?: any;
  alias?: string;
}

export interface CLICommand {
  name: string;
  description: string;
  category: string;
  parameters: CLIParameter[];
  examples: string[];
  execute(args: ParsedCLIArgs): Promise<void>;
}

export interface ParsedCLIArgs {
  [key: string]: any;
  _: string[]; // Positional arguments
}

export interface CLICommandRegistry {
  commands: Map<string, CLICommand>;
  categories: Map<string, CLICommand[]>;
  aliases: Map<string, string>;
}

export interface ValidationResult {
  valid: boolean;
  errors: string[];
  warnings: string[];
}

/**
 * Command categories matching interactive menu structure
 */
export const CLI_CATEGORIES = {
  TRANSACTIONS: 'transactions',
  REPORTS: 'reports', 
  BROWSE: 'browse',
  UTILITIES: 'utilities'
} as const;

export type CLICategory = typeof CLI_CATEGORIES[keyof typeof CLI_CATEGORIES];

/**
 * Common parameter definitions for reuse across commands
 */
export const COMMON_PARAMETERS = {
  AMOUNT: {
    name: 'amount',
    description: 'Amount in SEK',
    required: true,
    type: 'number' as const
  },
  DESCRIPTION: {
    name: 'description', 
    description: 'Transaction description',
    required: true,
    type: 'string' as const
  },
  DATE: {
    name: 'date',
    description: 'Date (YYYY-MM-DD format)',
    required: false,
    type: 'date' as const,
    default: new Date().toISOString().split('T')[0]
  },
  YEAR: {
    name: 'year',
    description: 'Year for report',
    required: false,
    type: 'number' as const,
    default: new Date().getFullYear()
  },
  MONTH: {
    name: 'month',
    description: 'Month for report (1-12)',
    required: false,
    type: 'number' as const,
    default: new Date().getMonth() + 1
  },
  ACCOUNT_NUMBER: {
    name: 'account',
    description: 'Account number',
    required: true,
    type: 'number' as const
  }
} as const;