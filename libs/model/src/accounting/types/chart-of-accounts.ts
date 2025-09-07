// Swedish BAS (Baskontoplan) Chart of Accounts for Aktiebolag
export interface ChartOfAccount {
  account_number: number;
  account_name: string;
  account_type: AccountType;
  parent_account?: number;
  description: string;
  is_active: boolean;
  vat_code?: string;
}

export enum AccountType {
  ASSETS = 'assets',
  LIABILITIES = 'liabilities', 
  EQUITY = 'equity',
  REVENUE = 'revenue',
  EXPENSES = 'expenses'
}

// Swedish BAS Chart of Accounts (Baskontoplan)
export const SWEDISH_CHART_OF_ACCOUNTS: ChartOfAccount[] = [
  // ASSETS (1000-1999)
  {
    account_number: 1010,
    account_name: 'Utvecklingsutgifter',
    account_type: AccountType.ASSETS,
    description: 'Development costs',
    is_active: true
  },
  {
    account_number: 1020,
    account_name: 'Koncessioner, patent, licenser m m',
    account_type: AccountType.ASSETS,
    description: 'Patents, licenses, trademarks',
    is_active: true
  },
  {
    account_number: 1030,
    account_name: 'Hyresrätter och liknande rättigheter',
    account_type: AccountType.ASSETS,
    description: 'Leasehold rights',
    is_active: true
  },
  {
    account_number: 1040,
    account_name: 'Varumärken',
    account_type: AccountType.ASSETS,
    description: 'Trademarks',
    is_active: true
  },
  {
    account_number: 1050,
    account_name: 'Goodwill',
    account_type: AccountType.ASSETS,
    description: 'Goodwill',
    is_active: true
  },
  {
    account_number: 1220,
    account_name: 'Inventarier, verktyg och installationer',
    account_type: AccountType.ASSETS,
    description: 'Equipment, tools and installations',
    is_active: true
  },
  {
    account_number: 1510,
    account_name: 'Kundfordringar',
    account_type: AccountType.ASSETS,
    description: 'Accounts receivable',
    is_active: true
  },
  {
    account_number: 1630,
    account_name: 'Skattekonto',
    account_type: AccountType.ASSETS,
    description: 'Tax account',
    is_active: true
  },
  {
    account_number: 1650,
    account_name: 'Momsfordran',
    account_type: AccountType.ASSETS,
    description: 'VAT receivable',
    is_active: true,
    vat_code: 'INPUT_VAT'
  },
  {
    account_number: 1910,
    account_name: 'Kassa',
    account_type: AccountType.ASSETS,
    description: 'Cash',
    is_active: true
  },
  {
    account_number: 1930,
    account_name: 'Checkräkningskonto',
    account_type: AccountType.ASSETS,
    description: 'Bank account',
    is_active: true
  },

  // LIABILITIES (2000-2999)
  {
    account_number: 2010,
    account_name: 'Aktiekapital',
    account_type: AccountType.EQUITY,
    description: 'Share capital',
    is_active: true
  },
  {
    account_number: 2018,
    account_name: 'Reservfond',
    account_type: AccountType.EQUITY,
    description: 'Reserve fund',
    is_active: true
  },
  {
    account_number: 2091,
    account_name: 'Balanserat resultat',
    account_type: AccountType.EQUITY,
    description: 'Retained earnings',
    is_active: true
  },
  {
    account_number: 2099,
    account_name: 'Årets resultat',
    account_type: AccountType.EQUITY,
    description: 'Current year result',
    is_active: true
  },
  {
    account_number: 2440,
    account_name: 'Leverantörsskulder',
    account_type: AccountType.LIABILITIES,
    description: 'Accounts payable',
    is_active: true
  },
  {
    account_number: 2510,
    account_name: 'Kortfristiga skulder till kreditinstitut',
    account_type: AccountType.LIABILITIES,
    description: 'Short-term bank debt',
    is_active: true
  },
  {
    account_number: 2610,
    account_name: 'Skulder avseende skatter och avgifter',
    account_type: AccountType.LIABILITIES,
    description: 'Tax and fee liabilities',
    is_active: true
  },
  {
    account_number: 2620,
    account_name: 'Personalskatt',
    account_type: AccountType.LIABILITIES,
    description: 'Payroll tax',
    is_active: true
  },
  {
    account_number: 2630,
    account_name: 'Mervärdesskatt',
    account_type: AccountType.LIABILITIES,
    description: 'VAT payable',
    is_active: true,
    vat_code: 'OUTPUT_VAT'
  },

  // REVENUE (3000-3999)
  {
    account_number: 3001,
    account_name: 'Försäljning varor, Sverige',
    account_type: AccountType.REVENUE,
    description: 'Sales of goods, Sweden',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 3002,
    account_name: 'Försäljning varor, EU',
    account_type: AccountType.REVENUE,
    description: 'Sales of goods, EU',
    is_active: true,
    vat_code: 'EU_VARIABLE'
  },
  {
    account_number: 3003,
    account_name: 'Försäljning varor, export',
    account_type: AccountType.REVENUE,
    description: 'Export sales',
    is_active: true,
    vat_code: 'EXPORT_0'
  },
  {
    account_number: 3051,
    account_name: 'Försäljning tjänster, Sverige',
    account_type: AccountType.REVENUE,
    description: 'Sales of services, Sweden',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 3052,
    account_name: 'Försäljning tjänster, EU',
    account_type: AccountType.REVENUE,
    description: 'Sales of services, EU',
    is_active: true,
    vat_code: 'EU_VARIABLE'
  },

  // EXPENSES (4000-8999)
  {
    account_number: 4000,
    account_name: 'Inköp av varor',
    account_type: AccountType.EXPENSES,
    description: 'Purchase of goods',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 5410,
    account_name: 'Förbrukningsinventarier',
    account_type: AccountType.EXPENSES,
    description: 'Consumable supplies',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6110,
    account_name: 'Kontorsmaterial',
    account_type: AccountType.EXPENSES,
    description: 'Office supplies',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6212,
    account_name: 'Telefon',
    account_type: AccountType.EXPENSES,
    description: 'Telephone',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6250,
    account_name: 'Resor',
    account_type: AccountType.EXPENSES,
    description: 'Travel expenses',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6300,
    account_name: 'Inventarier',
    account_type: AccountType.EXPENSES,
    description: 'Equipment purchases',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6330,
    account_name: 'Konsulttjänster',
    account_type: AccountType.EXPENSES,
    description: 'Consulting services',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6340,
    account_name: 'Juridiska tjänster',
    account_type: AccountType.EXPENSES,
    description: 'Legal services',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6350,
    account_name: 'Redovisningstjänster',
    account_type: AccountType.EXPENSES,
    description: 'Accounting services',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6420,
    account_name: 'Representation',
    account_type: AccountType.EXPENSES,
    description: 'Business entertainment',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6570,
    account_name: 'Bankavgifter',
    account_type: AccountType.EXPENSES,
    description: 'Bank charges',
    is_active: true
  },
  {
    account_number: 6590,
    account_name: 'Övriga externa kostnader',
    account_type: AccountType.EXPENSES,
    description: 'Other external costs',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6911,
    account_name: 'Lokalhyra',
    account_type: AccountType.EXPENSES,
    description: 'Rent',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 6970,
    account_name: 'Övriga lokalkostnader',
    account_type: AccountType.EXPENSES,
    description: 'Other facility costs',
    is_active: true,
    vat_code: 'SE_25'
  },
  {
    account_number: 7010,
    account_name: 'Löner till tjänstemän',
    account_type: AccountType.EXPENSES,
    description: 'Salaries to employees',
    is_active: true
  },
  {
    account_number: 7510,
    account_name: 'Arbetsgivaravgifter',
    account_type: AccountType.EXPENSES,
    description: 'Employer contributions',
    is_active: true
  },
  {
    account_number: 8310,
    account_name: 'Förlust vid avyttring av anläggningstillgångar',
    account_type: AccountType.EXPENSES,
    description: 'Loss on disposal of fixed assets',
    is_active: true
  },
  {
    account_number: 8410,
    account_name: 'Räntekostnader',
    account_type: AccountType.EXPENSES,
    description: 'Interest expenses',
    is_active: true
  },
  {
    account_number: 8910,
    account_name: 'Skatt på årets resultat',
    account_type: AccountType.EXPENSES,
    description: 'Tax on current year result',
    is_active: true
  }
];

// Helper functions
export function getAccountByNumber(accountNumber: number): ChartOfAccount | undefined {
  return SWEDISH_CHART_OF_ACCOUNTS.find(account => account.account_number === accountNumber);
}

export function getAccountsByType(accountType: AccountType): ChartOfAccount[] {
  return SWEDISH_CHART_OF_ACCOUNTS.filter(account => account.account_type === accountType);
}

export function getAssetAccounts(): ChartOfAccount[] {
  return getAccountsByType(AccountType.ASSETS);
}

export function getLiabilityAccounts(): ChartOfAccount[] {
  return getAccountsByType(AccountType.LIABILITIES);
}

export function getEquityAccounts(): ChartOfAccount[] {
  return getAccountsByType(AccountType.EQUITY);
}

export function getRevenueAccounts(): ChartOfAccount[] {
  return getAccountsByType(AccountType.REVENUE);
}

export function getExpenseAccounts(): ChartOfAccount[] {
  return getAccountsByType(AccountType.EXPENSES);
}