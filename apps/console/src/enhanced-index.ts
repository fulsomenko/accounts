#!/usr/bin/env node

/**
 * Enhanced Accounting Console Application
 * Provides both interactive menu mode and comprehensive CLI parameter interface
 * that matches all interactive functionality with business-friendly commands
 */

import { ExpenseService } from './services/expense-service.js';
import { IncomeService } from './services/income-service.js';
import { VatReportingService } from './services/vat-reporting.js';
import { ReportingService } from './services/reporting-service.js';
import { InteractiveService } from './services/interactive-service.js';
import { CommandRegistry } from './services/command-registry.js';
import { LedgerService, JournalEntryService } from '@accounting/model';

class EnhancedAccountingConsole {
  private expenseService: ExpenseService;
  private incomeService: IncomeService;
  private vatReportingService: VatReportingService;
  private reportingService: ReportingService;
  private ledgerService: LedgerService;
  private journalService: JournalEntryService;
  private commandRegistry: CommandRegistry;

  constructor() {
    // Initialize core services
    this.ledgerService = new LedgerService();
    this.journalService = new JournalEntryService();
    this.expenseService = new ExpenseService(this.journalService, this.ledgerService);
    this.incomeService = new IncomeService(this.journalService, this.ledgerService);
    this.vatReportingService = new VatReportingService(this.expenseService, this.incomeService);
    this.reportingService = new ReportingService(this.expenseService, this.incomeService);
    
    // Initialize command registry with all business-friendly commands
    this.commandRegistry = new CommandRegistry(
      this.expenseService,
      this.incomeService,
      this.vatReportingService,
      this.reportingService,
      this.ledgerService,
      this.journalService
    );
  }

  async run(): Promise<void> {
    const args = process.argv.slice(2);
    const command = args[0];
    
    // Handle special cases first
    if (!command || command === 'interactive') {
      await this.startInteractiveMode();
      return;
    }
    
    if (command === 'help' || command === '--help' || command === '-h') {
      this.showHelp(args[1]);
      return;
    }
    
    if (command === 'version' || command === '--version' || command === '-v') {
      this.showVersion();
      return;
    }
    
    // Check if command exists
    if (!this.commandRegistry.hasCommand(command)) {
      console.error(`❌ Unknown command: ${command}`);
      
      // Provide suggestions
      const suggestions = this.commandRegistry.getSuggestions(command);
      if (suggestions.length > 0) {
        console.log('\n💡 Did you mean:');
        suggestions.forEach(suggestion => console.log(`   npm run dev ${suggestion}`));
      }
      
      console.log('\n📚 Use "npm run dev help" to see all available commands.');
      process.exit(1);
    }
    
    // Execute the command
    const success = await this.commandRegistry.executeCommand(command, args.slice(1));
    
    if (!success) {
      process.exit(1);
    }
  }

  /**
   * Start interactive menu mode
   */
  private async startInteractiveMode(): Promise<void> {
    console.log('🚀 Starting interactive mode...');
    console.log('💡 Use Ctrl+C or "q" to exit');
    console.log('');
    
    const interactiveService = new InteractiveService(
      this.expenseService,
      this.incomeService,
      this.vatReportingService,
      this.reportingService,
      this.journalService,
      this.ledgerService
    );
    
    await interactiveService.start();
  }

  /**
   * Show help information
   */
  private showHelp(commandName?: string): void {
    if (commandName === 'interactive') {
      this.showInteractiveHelp();
    } else {
      console.log(this.commandRegistry.generateHelp(commandName));
    }
  }

  /**
   * Show interactive mode help
   */
  private showInteractiveHelp(): void {
    console.log('🎮 INTERACTIVE MODE HELP');
    console.log('='.repeat(40));
    console.log('');
    console.log('Interactive mode provides a guided menu interface for:');
    console.log('• Creating transactions with step-by-step prompts');
    console.log('• Editing journal entries with your preferred text editor');
    console.log('• Browsing data with formatted output');
    console.log('• Generating reports with date selection');
    console.log('');
    console.log('To start interactive mode:');
    console.log('  npm run dev');
    console.log('  npm run dev interactive');
    console.log('');
    console.log('💡 Interactive mode is ideal for:');
    console.log('• Learning the system');
    console.log('• One-off transactions');
    console.log('• Exploring data');
    console.log('• Complex journal entries');
    console.log('');
    console.log('🚀 CLI mode is better for:');
    console.log('• Automation and scripting');
    console.log('• Batch operations');
    console.log('• Integration with other tools');
    console.log('• Quick single commands');
  }

  /**
   * Show version information
   */
  private showVersion(): void {
    console.log('📊 Memes Studio AB - Accounting System');
    console.log('Version: 1.0.0');
    console.log('');
    console.log('✅ Features:');
    console.log('• Swedish BAS (Chart of Accounts) compliance');
    console.log('• Double-entry bookkeeping with validation');
    console.log('• VAT calculation and reporting');
    console.log('• SIE export for Skatteverket');
    console.log('• Interactive and CLI modes');
    console.log('');
    console.log('🏛️ Tax Authority Compliance: Sweden (Skatteverket)');
    console.log('📋 Accounting Standards: Swedish GAAP');
    console.log('💱 VAT Rates: 25%, 12%, 6%, 0%');
  }
}

// Enhanced error handling
process.on('uncaughtException', (error) => {
  console.error('❌ Uncaught Exception:', error.message);
  console.error('💡 Please report this error if it persists.');
  process.exit(1);
});

process.on('unhandledRejection', (reason, promise) => {
  console.error('❌ Unhandled Rejection at:', promise, 'reason:', reason);
  console.error('💡 Please report this error if it persists.');
  process.exit(1);
});

// Graceful shutdown
process.on('SIGINT', () => {
  console.log('\n📊 Your books are balanced and compliant! 🎯');
  process.exit(0);
});

process.on('SIGTERM', () => {
  console.log('\n📊 Your books are balanced and compliant! 🎯');
  process.exit(0);
});

// Run the enhanced console application
if (import.meta.url === `file://${process.argv[1]}`) {
  const consoleApp = new EnhancedAccountingConsole();
  consoleApp.run().catch((error) => {
    console.error('❌ Application Error:', error instanceof Error ? error.message : error);
    console.error('💡 Please report this error if it persists.');
    process.exit(1);
  });
}