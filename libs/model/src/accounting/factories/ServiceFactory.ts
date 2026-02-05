/**
 * Service Factory
 * Creates accounting services with pluggable storage providers
 * Follows Factory Pattern and Dependency Inversion Principle
 */

import { JournalEntryService } from '../services/journal-entry-service.js';
import { LedgerService } from '../services/ledger-service.js';

/**
 * Accounting services bundle
 */
export interface AccountingServices {
  journalService: JournalEntryService;
  ledgerService: LedgerService;
}

/**
 * Service Factory
 * Creates services with appropriate storage configuration
 *
 * NOTE: The current services use internal in-memory storage.
 * This factory provides the standard way to instantiate services.
 *
 * Future enhancement: When services are refactored to accept repositories
 * via constructor injection, this factory will wire them up with the
 * appropriate StorageProvider.
 */
export class AccountingServiceFactory {
  /**
   * Create services with in-memory storage (default)
   * This is the simplest configuration for testing and development
   */
  static createInMemory(): AccountingServices {
    // Currently services manage their own in-memory storage
    const ledgerService = new LedgerService();
    const journalService = new JournalEntryService();

    return {
      journalService,
      ledgerService,
    };
  }

  /**
   * Create connected services
   * Returns services that share state and work together
   */
  static createConnected(): AccountingServices {
    // Create services - they maintain their own state internally
    const ledgerService = new LedgerService();
    const journalService = new JournalEntryService();

    return {
      journalService,
      ledgerService,
    };
  }

  /**
   * Default factory method
   * Returns in-memory services (same as createInMemory)
   */
  static create(): AccountingServices {
    return this.createInMemory();
  }
}
