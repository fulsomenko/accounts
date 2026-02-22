/**
 * CLI Command Registry
 * Central registry for all CLI commands with help generation
 */

import { CLICommand, CLICommandRegistry, CLI_CATEGORIES } from '../types/cli-command.js';
import { CLIParser } from '../utils/cli-parser.js';
import { TransactionCommands } from '../commands/transaction-commands.js';
import { ReportCommands } from '../commands/report-commands.js';
import { BrowseCommands } from '../commands/browse-commands.js';
import { UtilityCommands } from '../commands/utility-commands.js';

// Services
import { ExpenseService } from './expense-service.js';
import { IncomeService } from './income-service.js';
import { VatReportingService } from './vat-reporting.js';
import { ReportingService } from './reporting-service.js';
import { LedgerService, JournalEntryService } from '@accounting/model';

export class CommandRegistry {
  private registry: CLICommandRegistry;

  constructor(
    expenseService: ExpenseService,
    incomeService: IncomeService,
    vatReportingService: VatReportingService,
    reportingService: ReportingService,
    ledgerService: LedgerService,
    journalService: JournalEntryService
  ) {
    this.registry = {
      commands: new Map(),
      categories: new Map(),
      aliases: new Map()
    };

    // Initialize command handlers
    const transactionCommands = new TransactionCommands(expenseService, incomeService);
    const reportCommands = new ReportCommands(ledgerService, vatReportingService, reportingService, expenseService, incomeService);
    const browseCommands = new BrowseCommands(ledgerService, journalService, expenseService, incomeService, reportingService);
    const utilityCommands = new UtilityCommands(journalService, ledgerService, expenseService, incomeService);

    // Register all commands
    this.registerCommands([
      ...transactionCommands.getAllCommands(),
      ...reportCommands.getAllCommands(),
      ...browseCommands.getAllCommands(),
      ...utilityCommands.getAllCommands()
    ]);

    // Set up aliases for common commands
    this.setupAliases();
  }

  /**
   * Register an array of commands
   */
  private registerCommands(commands: CLICommand[]): void {
    for (const command of commands) {
      this.registry.commands.set(command.name, command);
      
      // Group by category
      if (!this.registry.categories.has(command.category)) {
        this.registry.categories.set(command.category, []);
      }
      this.registry.categories.get(command.category)!.push(command);
    }
  }

  /**
   * Set up command aliases
   */
  private setupAliases(): void {
    const aliases: Array<[string, string]> = [
      // Transaction aliases
      ['sale', 'record-sale'],
      ['expense', 'record-expense'],
      ['bill', 'pay-bill'],
      ['vat', 'calculate-vat'],
      
      // Report aliases
      ['trial', 'trial-balance'],
      ['balance', 'balance-sheet'],
      ['income', 'income-statement'],
      ['summary', 'monthly-summary'],
      
      // Browse aliases  
      ['list', 'list-expenses'],
      ['income-list', 'list-income'],
      ['journals', 'list-journals'],
      ['search', 'search-journals'],
      ['accounts', 'account-balances'],
      ['chart', 'chart-of-accounts'],
      
      // Utility aliases
      ['sie', 'sie-export'],
      ['status', 'system-status'],
      ['activity', 'account-activity'],
      ['help', 'help']
    ];

    for (const [alias, commandName] of aliases) {
      this.registry.aliases.set(alias, commandName);
    }
  }

  /**
   * Get command by name or alias
   */
  getCommand(name: string): CLICommand | undefined {
    // Check if it's an alias first
    const actualName = this.registry.aliases.get(name) || name;
    return this.registry.commands.get(actualName);
  }

  /**
   * Get all commands
   */
  getAllCommands(): CLICommand[] {
    return Array.from(this.registry.commands.values());
  }

  /**
   * Get commands by category
   */
  getCommandsByCategory(category: string): CLICommand[] {
    return this.registry.categories.get(category) || [];
  }

  /**
   * Generate help text
   */
  generateHelp(commandName?: string): string {
    if (commandName) {
      return this.generateCommandHelp(commandName);
    }
    return this.generateGeneralHelp();
  }

  /**
   * Generate help for specific command
   */
  private generateCommandHelp(commandName: string): string {
    const command = this.getCommand(commandName);
    if (!command) {
      return `❌ Command not found: ${commandName}\n\nUse 'npm run dev help' to see all available commands.`;
    }

    let help = `📖 COMMAND HELP: ${command.name}\n`;
    help += '='.repeat(50) + '\n\n';
    help += `Description: ${command.description}\n`;
    help += `Category: ${command.category}\n\n`;
    
    // Usage
    help += 'Usage:\n';
    help += `  ${CLIParser.generateUsage(command.name, command.parameters)}\n`;
    
    // Parameters
    if (command.parameters.length > 0) {
      help += CLIParser.generateParameterHelp(command.parameters);
    }
    
    // Examples
    if (command.examples.length > 0) {
      help += '\nExamples:\n';
      command.examples.forEach(example => {
        help += `  ${example}\n`;
      });
    }

    // Aliases
    const aliases = Array.from(this.registry.aliases.entries())
      .filter(([alias, name]) => name === command.name)
      .map(([alias]) => alias);
    
    if (aliases.length > 0) {
      help += `\nAliases: ${aliases.join(', ')}\n`;
    }

    return help;
  }

  /**
   * Generate general help text
   */
  private generateGeneralHelp(): string {
    let help = '📚 ACCOUNTING SYSTEM - COMMAND LINE INTERFACE\n';
    help += '='.repeat(60) + '\n\n';
    
    help += 'Usage: npm run dev <command> [options]\n';
    help += '       npm run dev help <command>\n';
    help += '       npm run dev  (interactive mode)\n\n';

    // Commands by category
    for (const category of Object.values(CLI_CATEGORIES)) {
      const commands = this.getCommandsByCategory(category);
      if (commands.length === 0) continue;

      help += `📋 ${category.toUpperCase()}:\n`;
      for (const command of commands) {
        const aliases = Array.from(this.registry.aliases.entries())
          .filter(([alias, name]) => name === command.name)
          .map(([alias]) => alias);
        
        const aliasText = aliases.length > 0 ? ` (${aliases.join(', ')})` : '';
        help += `  ${command.name.padEnd(20)} - ${command.description}${aliasText}\n`;
      }
      help += '\n';
    }

    help += '💡 QUICK EXAMPLES:\n';
    help += '  npm run dev record-sale --amount 5000 --description "Consulting"\n';
    help += '  npm run dev record-expense --amount 500 --category software --description "License"\n';
    help += '  npm run dev trial-balance\n';
    help += '  npm run dev sie-export\n';
    help += '  npm run dev help record-sale\n\n';

    help += '🚀 For detailed help on any command:\n';
    help += '  npm run dev help <command-name>\n\n';

    help += '🔄 Interactive Mode:\n';
    help += '  npm run dev  (no arguments - launches menu interface)\n';

    return help;
  }

  /**
   * Execute a command
   */
  async executeCommand(commandName: string, args: string[]): Promise<boolean> {
    const command = this.getCommand(commandName);
    if (!command) {
      console.error(`❌ Unknown command: ${commandName}`);
      console.log('\nUse "npm run dev help" to see all available commands.');
      return false;
    }

    try {
      // Parse command line arguments
      const parsedArgs = CLIParser.parseArgs(args);
      
      // Apply defaults
      const argsWithDefaults = CLIParser.applyDefaults(parsedArgs, command.parameters);
      
      // Validate arguments
      const validation = CLIParser.validateArgs(argsWithDefaults, command.parameters);
      
      if (!validation.valid) {
        console.error('❌ Invalid arguments:');
        validation.errors.forEach(error => console.error(`   ${error}`));
        console.log(`\nUsage: ${CLIParser.generateUsage(command.name, command.parameters)}`);
        console.log(`\nFor detailed help: npm run dev help ${command.name}`);
        return false;
      }

      // Show warnings if any
      if (validation.warnings.length > 0) {
        validation.warnings.forEach(warning => console.warn(`⚠️  ${warning}`));
        console.log('');
      }

      // Execute the command
      await command.execute(argsWithDefaults);
      return true;

    } catch (error) {
      console.error(`❌ Error executing command ${commandName}:`, error instanceof Error ? error.message : error);
      return false;
    }
  }

  /**
   * Check if command exists
   */
  hasCommand(name: string): boolean {
    const actualName = this.registry.aliases.get(name) || name;
    return this.registry.commands.has(actualName);
  }

  /**
   * Get command suggestions for typos
   */
  getSuggestions(input: string): string[] {
    const allNames = [
      ...Array.from(this.registry.commands.keys()),
      ...Array.from(this.registry.aliases.keys())
    ];
    
    // Simple substring matching for suggestions
    return allNames
      .filter(name => name.includes(input) || input.includes(name))
      .slice(0, 5);
  }
}