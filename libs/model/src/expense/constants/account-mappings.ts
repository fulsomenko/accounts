import type { ExpenseCategory } from '../types/category.js';

// Map expense categories to Swedish BAS account numbers
export const EXPENSE_ACCOUNT_MAPPINGS: Record<ExpenseCategory, number> = {
  office_supplies: 6110,      // Kontorsmaterial
  travel: 6250,              // Resor
  meals: 6420,               // Representation
  marketing: 6110,           // Marknadsföring
  software: 6212,            // Programvara
  equipment: 6300,           // Inventarier
  rent: 6911,                // Lokalhyra
  utilities: 6970,           // Övriga lokalkostnader
  phone: 6212,               // Telekommunikation
  internet: 6212,            // Internet
  insurance: 6910,           // Försäkringar
  consulting: 6330,          // Konsulttjänster
  legal: 6340,               // Juridiska tjänster
  accounting: 6350,          // Redovisningstjänster
  bank_fees: 6570,           // Bankavgifter
  other: 6590                // Övriga rörelsekostnader
};