/**
 * SIE Format Enums
 * Swedish Standard Import Export format definitions
 */

/**
 * SIE Format Versions
 * Type 1: Annual report data (balances only)
 * Type 2: Periodic data (transactions + balances)
 * Type 3: Object data (dimensions/cost centers)
 * Type 4: Transaction data (complete detail)
 * Type 5: XML format (modern structure)
 */
export enum SIEVersion {
  TYPE_1 = 1,
  TYPE_2 = 2,
  TYPE_3 = 3,
  TYPE_4 = 4,
  TYPE_5 = 5,
}

/**
 * SIE File Encoding Options
 * PC8: IBM Code Page 437 (most common)
 * ANSI: Windows-1252
 * UTF8: UTF-8 (recommended for modern systems)
 * MAC: Mac Roman (legacy)
 */
export enum SIEEncoding {
  PC8 = 'PC8',
  ANSI = 'ANSI',
  UTF8 = 'UTF8',
  MAC = 'MAC',
}

/**
 * Swedish Account Types for SIE format (BAS)
 * Uses Swedish abbreviations as per SIE specification
 * T: Tillgång (Asset)
 * S: Skuld (Liability)
 * K: Kapital (Equity)
 * I: Intäkt (Revenue)
 * U: Utgift (Expense)
 *
 * NOTE: This is DIFFERENT from AccountType in accounting/enums.ts
 * which uses English values ('assets', 'liabilities', etc.)
 */
export enum SIEAccountType {
  ASSET = 'T',
  LIABILITY = 'S',
  EQUITY = 'K',
  REVENUE = 'I',
  EXPENSE = 'U',
}

/**
 * SIE Format Flags
 * 0: No special handling
 * 1: Contains encrypted data
 */
export enum SIEFlag {
  NORMAL = 0,
  ENCRYPTED = 1,
}

/**
 * Chart of Accounts Type (Swedish BAS versions)
 */
export enum ChartType {
  BAS95 = 'BAS95',
  BAS96 = 'BAS96',
  BAS97 = 'BAS97',
  EUBAS97 = 'EUBAS97',
  BAS2007 = 'BAS2007',
}
