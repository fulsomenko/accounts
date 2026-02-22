/**
 * CLI Parameter Parser
 * Handles parsing and validation of command-line arguments
 */

import { CLIParameter, ParsedCLIArgs, ValidationResult } from '../types/cli-command.js';

export class CLIParser {
  
  /**
   * Parse command line arguments into structured format
   */
  static parseArgs(argv: string[]): ParsedCLIArgs {
    const args: ParsedCLIArgs = { _: [] };
    
    for (let i = 0; i < argv.length; i++) {
      const arg = argv[i];
      
      if (arg?.startsWith('--')) {
        // Long option: --name=value or --name value
        const [key, value] = arg.slice(2).split('=');
        if (value !== undefined) {
          args[key!] = this.parseValue(value);
        } else if (i + 1 < argv.length && !argv[i + 1]?.startsWith('-')) {
          args[key!] = this.parseValue(argv[i + 1]!);
          i++; // Skip the value
        } else {
          args[key!] = true; // Boolean flag
        }
      } else if (arg?.startsWith('-') && arg.length > 1) {
        // Short option: -n value or -n=value
        const key = arg.slice(1);
        if (key.includes('=')) {
          const [shortKey, value] = key.split('=');
          args[shortKey!] = this.parseValue(value!);
        } else if (i + 1 < argv.length && !argv[i + 1]?.startsWith('-')) {
          args[key] = this.parseValue(argv[i + 1]!);
          i++; // Skip the value
        } else {
          args[key] = true; // Boolean flag
        }
      } else {
        // Positional argument
        args._.push(arg!);
      }
    }
    
    return args;
  }
  
  /**
   * Parse string value to appropriate type
   */
  private static parseValue(value: string): any {
    // Try to parse as number
    if (/^-?\d+(\.\d+)?$/.test(value)) {
      return parseFloat(value);
    }
    
    // Try to parse as boolean
    if (value.toLowerCase() === 'true') return true;
    if (value.toLowerCase() === 'false') return false;
    
    // Return as string
    return value;
  }
  
  /**
   * Validate parsed arguments against command parameters
   */
  static validateArgs(args: ParsedCLIArgs, parameters: CLIParameter[]): ValidationResult {
    const result: ValidationResult = {
      valid: true,
      errors: [],
      warnings: []
    };
    
    for (const param of parameters) {
      const value = args[param.name] ?? args[param.alias || ''];
      
      // Check required parameters
      if (param.required && (value === undefined || value === null || value === '')) {
        result.errors.push(`Missing required parameter: --${param.name}`);
        result.valid = false;
        continue;
      }
      
      // Skip validation if parameter not provided and not required
      if (value === undefined || value === null) {
        continue;
      }
      
      // Type validation
      if (!this.validateType(value, param.type)) {
        result.errors.push(`Invalid type for --${param.name}: expected ${param.type}, got ${typeof value}`);
        result.valid = false;
        continue;
      }
      
      // Choice validation
      if (param.choices && !param.choices.includes(String(value))) {
        result.errors.push(`Invalid value for --${param.name}: must be one of [${param.choices.join(', ')}]`);
        result.valid = false;
        continue;
      }
      
      // Range validation for numbers
      if (param.type === 'number') {
        if (param.name === 'month' && (value < 1 || value > 12)) {
          result.errors.push(`Month must be between 1 and 12, got ${value}`);
          result.valid = false;
        }
        if (param.name === 'amount' && value <= 0) {
          result.errors.push(`Amount must be positive, got ${value}`);
          result.valid = false;
        }
      }
      
      // Date validation
      if (param.type === 'date') {
        const date = new Date(value);
        if (isNaN(date.getTime())) {
          result.errors.push(`Invalid date format for --${param.name}: use YYYY-MM-DD`);
          result.valid = false;
        }
      }
    }
    
    return result;
  }
  
  /**
   * Validate value type
   */
  private static validateType(value: any, expectedType: string): boolean {
    switch (expectedType) {
      case 'string':
        return typeof value === 'string';
      case 'number':
        return typeof value === 'number' && !isNaN(value);
      case 'boolean':
        return typeof value === 'boolean';
      case 'date':
        if (typeof value !== 'string') return false;
        return !isNaN(new Date(value).getTime());
      default:
        return true;
    }
  }
  
  /**
   * Apply default values to parsed arguments
   */
  static applyDefaults(args: ParsedCLIArgs, parameters: CLIParameter[]): ParsedCLIArgs {
    const result = { ...args };
    
    for (const param of parameters) {
      if (param.default !== undefined && (result[param.name] === undefined || result[param.name] === null)) {
        result[param.name] = typeof param.default === 'function' ? param.default() : param.default;
      }
    }
    
    return result;
  }
  
  /**
   * Generate usage string for a command
   */
  static generateUsage(commandName: string, parameters: CLIParameter[]): string {
    let usage = `npm run dev ${commandName}`;
    
    for (const param of parameters) {
      const flag = `--${param.name}`;
      const wrapper = param.required ? '<>' : '[]';
      
      if (param.type === 'boolean') {
        usage += ` ${wrapper[0]}${flag}${wrapper[1]}`;
      } else {
        usage += ` ${wrapper[0]}${flag} <${param.type}>${wrapper[1]}`;
      }
    }
    
    return usage;
  }
  
  /**
   * Generate help text for parameters
   */
  static generateParameterHelp(parameters: CLIParameter[]): string {
    if (parameters.length === 0) return '';
    
    let help = '\nParameters:\n';
    
    for (const param of parameters) {
      const required = param.required ? ' (required)' : '';
      const choices = param.choices ? ` [${param.choices.join('|')}]` : '';
      const defaultValue = param.default !== undefined ? ` (default: ${param.default})` : '';
      const alias = param.alias ? ` (-${param.alias})` : '';
      
      help += `  --${param.name}${alias}  ${param.description}${choices}${defaultValue}${required}\n`;
    }
    
    return help;
  }
}