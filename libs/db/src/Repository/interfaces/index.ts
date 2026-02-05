// Repository Interfaces - Depend on these abstractions
export * from './AccountRepository.js';
export * from './JournalEntryRepository.js';
export * from './LedgerRepository.js';
export * from './TransactionScope.js';
export * from './StorageProvider.js';

// Re-export shared types from @accounting/types for convenience
export { AccountType, JournalEntryStatus } from '@accounting/types';
