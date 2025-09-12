# SIE Format Module Requirements
## Complete Swedish Standard Import Export Implementation

### 📋 EXECUTIVE SUMMARY

This document specifies requirements for a comprehensive SIE (Standard Import Export) module supporting all format versions (1-5) for Swedish accounting data exchange. The implementation must follow SOLID principles, provide strong typing, and support both import and export operations.

---

## 🎯 FUNCTIONAL REQUIREMENTS

### SIE Format Versions Support

**SIE Type 1: Annual Report Data**
- Chart of accounts with balances
- Opening and closing balances
- Basic company information
- **Use Case**: Tax submissions, simplified exports

**SIE Type 2: Periodic Data**  
- All Type 1 features
- Individual transactions/journal entries
- Period-specific data
- **Use Case**: Detailed transaction exports, audit trails

**SIE Type 3: Object Data**
- All Type 2 features  
- Cost centers and projects (dimensions)
- Detailed object/dimension tracking
- **Use Case**: Advanced cost accounting, project tracking

**SIE Type 4: Transaction Data**
- All Type 3 features
- Complete transaction details
- Voucher information and references
- **Use Case**: Complete accounting system data exchange

**SIE Type 5: XML Format**
- XML-based format (vs text for types 1-4)
- Enhanced metadata and validation
- Digital signatures support
- **Use Case**: Modern system integration, advanced validation

---

## 🏗️ TECHNICAL REQUIREMENTS

### Core Interfaces (SOLID Design)

```typescript
// Repository Pattern - Data Access Abstraction
interface SIEDataRepository {
  getCompanyInfo(): Promise<CompanyInfo>;
  getAccounts(): Promise<Account[]>;
  getJournalEntries(period: DateRange): Promise<JournalEntry[]>;
  getBalances(date: Date): Promise<AccountBalance[]>;
  getDimensions(): Promise<Dimension[]>;
}

// Strategy Pattern - Format Version Handling  
interface SIEFormatter {
  format(data: SIEData): string;
  validate(data: SIEData): ValidationResult;
  getVersion(): SIEVersion;
}

// Factory Pattern - Formatter Creation
interface SIEFormatterFactory {
  createFormatter(version: SIEVersion): SIEFormatter;
}

// Observer Pattern - Export Progress
interface SIEExportObserver {
  onProgress(stage: string, percentage: number): void;
  onComplete(result: SIEExportResult): void;
  onError(error: SIEError): void;
}

// Main Service Interface
interface SIEService {
  export(options: SIEExportOptions): Promise<SIEExportResult>;
  import(file: SIEFile): Promise<SIEImportResult>;
  validate(file: SIEFile): Promise<ValidationResult>;
}
```

### Type Definitions

```typescript
// Enums for Type Safety
enum SIEVersion {
  TYPE_1 = 1,
  TYPE_2 = 2, 
  TYPE_3 = 3,
  TYPE_4 = 4,
  TYPE_5 = 5
}

enum SIEEncoding {
  PC8 = 'PC8',        // IBM Code Page 437
  ANSI = 'ANSI',      // Windows-1252
  UTF8 = 'UTF8',      // UTF-8
  MAC = 'MAC'         // Mac Roman
}

enum AccountType {
  ASSET = 'T',       // Tillgång
  LIABILITY = 'S',   // Skuld  
  EQUITY = 'K',      // Kapital
  REVENUE = 'I',     // Intäkt
  EXPENSE = 'U'      // Utgift
}

// Core Data Types
interface CompanyInfo {
  organizationNumber: string;
  name: string;
  fiscalYearStart: Date;
  fiscalYearEnd: Date;
  currency: string;
  address?: Address;
  taxYear?: number;
}

interface SIEAccount {
  number: number;
  name: string;
  type: AccountType;
  unit?: string;
  sru?: number;          // SRU code for tax reporting
  openingBalance?: number;
  closingBalance?: number;
}

interface SIETransaction {
  account: number;
  amount: number;
  dimensions?: Record<number, string>;  // Cost centers, projects
  quantity?: number;
  objectId?: string;
}

interface SIEVoucher {
  series: string;
  number: number;
  date: Date;
  description: string;
  transactions: SIETransaction[];
  registrationDate?: Date;
  signature?: string;
}

interface SIEDimension {
  number: number;
  name: string;
  objects: SIEDimensionObject[];
}

interface SIEDimensionObject {
  number: string;
  name: string;
}
```

### Export Options & Results

```typescript
interface SIEExportOptions {
  version: SIEVersion;
  encoding: SIEEncoding;
  dateRange: DateRange;
  includeBalances: boolean;
  includeTransactions: boolean;
  includeDimensions: boolean;
  compressOutput: boolean;
  observer?: SIEExportObserver;
}

interface SIEExportResult {
  success: boolean;
  content: string | Buffer;
  fileName: string;
  size: number;
  checksum: string;
  metadata: SIEMetadata;
  warnings: string[];
}

interface SIEImportResult {
  success: boolean;
  version: SIEVersion;
  encoding: SIEEncoding;
  data: SIEData;
  errors: ValidationError[];
  warnings: string[];
}
```

---

## 🧱 SOLID ARCHITECTURE DESIGN

### Single Responsibility Principle (SRP)

**SIEParser** - Only parses SIE text format
```typescript
class SIE4Parser implements SIEParser {
  parse(content: string): SIEData;
  private parseHeader(lines: string[]): SIEHeader;
  private parseAccounts(lines: string[]): SIEAccount[];
  private parseVouchers(lines: string[]): SIEVoucher[];
}
```

**SIEValidator** - Only validates SIE data integrity
```typescript
class SIEValidator {
  validate(data: SIEData): ValidationResult;
  private validateHeader(header: SIEHeader): ValidationError[];
  private validateAccounts(accounts: SIEAccount[]): ValidationError[];
  private validateBalances(data: SIEData): ValidationError[];
}
```

**SIEFormatter** - Only formats data to SIE text
```typescript
class SIE4Formatter implements SIEFormatter {
  format(data: SIEData): string;
  private formatHeader(data: SIEData): string;
  private formatAccounts(accounts: SIEAccount[]): string;
  private formatVouchers(vouchers: SIEVoucher[]): string;
}
```

### Open/Closed Principle (OCP)

**Extensible for new SIE versions without modifying existing code:**
```typescript
abstract class BaseSIEFormatter implements SIEFormatter {
  format(data: SIEData): string {
    return this.formatHeader(data) + 
           this.formatAccounts(data.accounts) + 
           this.formatVouchers(data.vouchers);
  }
  
  protected abstract formatHeader(data: SIEData): string;
  protected abstract formatAccounts(accounts: SIEAccount[]): string;
  protected abstract formatVouchers(vouchers: SIEVoucher[]): string;
}

class SIE4Formatter extends BaseSIEFormatter { /* ... */ }
class SIE5XMLFormatter extends BaseSIEFormatter { /* ... */ }
```

### Liskov Substitution Principle (LSP)

**All formatters are substitutable:**
```typescript
function exportSIE(formatter: SIEFormatter, data: SIEData): string {
  // Works with any SIE formatter implementation
  return formatter.format(data);
}
```

### Interface Segregation Principle (ISP)

**Separate interfaces for different capabilities:**
```typescript
interface SIEReader {
  read(file: string): Promise<SIEData>;
}

interface SIEWriter {
  write(data: SIEData, file: string): Promise<void>;
}

interface SIEValidator {
  validate(data: SIEData): ValidationResult;
}

// Clients only depend on interfaces they need
class SIEExportService implements SIEWriter, SIEValidator { }
class SIEImportService implements SIEReader, SIEValidator { }
```

### Dependency Inversion Principle (DIP)

**High-level modules depend on abstractions:**
```typescript
class SIEService {
  constructor(
    private dataRepository: SIEDataRepository,    // Abstraction
    private formatterFactory: SIEFormatterFactory, // Abstraction
    private validator: SIEValidator               // Abstraction
  ) {}
  
  async export(options: SIEExportOptions): Promise<SIEExportResult> {
    const data = await this.dataRepository.getData(options.dateRange);
    const formatter = this.formatterFactory.createFormatter(options.version);
    const validation = this.validator.validate(data);
    
    if (!validation.isValid) {
      throw new SIEValidationError(validation.errors);
    }
    
    return {
      content: formatter.format(data),
      // ... other result properties
    };
  }
}
```

---

## 🔧 IMPLEMENTATION STRUCTURE

### File Organization
```
libs/model/src/sie/
├── interfaces/
│   ├── SIEService.ts           # Main service interface
│   ├── SIEFormatter.ts         # Formatter interfaces
│   ├── SIEDataRepository.ts    # Data access interface
│   └── SIEValidator.ts         # Validation interface
├── types/
│   ├── SIETypes.ts             # Core data types
│   ├── SIEEnums.ts             # Enums and constants
│   └── SIEOptions.ts           # Options and results
├── formatters/
│   ├── BaseSIEFormatter.ts     # Abstract base formatter
│   ├── SIE1Formatter.ts        # Type 1 implementation
│   ├── SIE2Formatter.ts        # Type 2 implementation
│   ├── SIE3Formatter.ts        # Type 3 implementation
│   ├── SIE4Formatter.ts        # Type 4 implementation
│   └── SIE5XMLFormatter.ts     # Type 5 XML implementation
├── parsers/
│   ├── SIEParser.ts            # Parser interface
│   ├── SIE4Parser.ts           # Text format parser
│   └── SIE5XMLParser.ts        # XML format parser
├── validation/
│   ├── SIEValidator.ts         # Main validator
│   ├── SchemaValidator.ts      # Schema validation
│   └── BusinessRuleValidator.ts # Business logic validation
├── services/
│   ├── SIEService.ts           # Main service implementation
│   ├── SIEExportService.ts     # Export-specific service
│   └── SIEImportService.ts     # Import-specific service
├── factories/
│   └── SIEFormatterFactory.ts  # Formatter factory
├── repositories/
│   └── AccountingSIERepository.ts # Data repository implementation
└── index.ts                    # Public API exports
```

---

## ✅ QUALITY REQUIREMENTS

### Type Safety
- **100% TypeScript coverage** with strict mode
- **No `any` types** - use proper generics and union types
- **Exhaustive enum checks** for all SIE versions and options
- **Branded types** for account numbers, amounts, dates

### Error Handling
- **Custom error types** for each failure mode
- **Error recovery strategies** for malformed data
- **Detailed error messages** with context and suggestions
- **Validation errors with line numbers** for debugging

### Performance
- **Streaming support** for large files (>100MB)
- **Memory-efficient parsing** - don't load entire file to memory
- **Lazy loading** of optional sections
- **Progress reporting** for long operations

### Testing Requirements
- **Unit tests** for each class and method (95%+ coverage)
- **Integration tests** with real SIE files from sample-files/
- **Property-based testing** for parsers and formatters
- **Performance benchmarks** for large file handling
- **Cross-format compatibility tests** (export Type 4, import as Type 2)

---

## 🔌 INTEGRATION REQUIREMENTS

### Existing System Integration
```typescript
// Must integrate with existing accounting model
interface AccountingSIERepository extends SIEDataRepository {
  constructor(
    private ledgerService: LedgerService,
    private journalService: JournalEntryService
  ) {}
  
  async getAccounts(): Promise<SIEAccount[]> {
    const accounts = this.ledgerService.getAllAccounts();
    return accounts.map(this.mapToSIEAccount);
  }
}
```

### Console Application Integration
- **New menu option**: "Export SIE File"
- **Command line**: `npm run dev sie-export --type 4 --period 2025-01`
- **File output**: Save to `/exports/` directory with timestamp
- **Progress display**: Show export progress for large datasets

---

## 🎯 SUCCESS CRITERIA

### Functional Success
- [x] **Export Type 1-5 files** that open in Fortnox/Visma
- [x] **Import Type 1-5 files** and recreate journal entries
- [x] **Pass Skatteverket validation** for tax submissions
- [x] **Handle all BAS account types** correctly
- [x] **Support Swedish characters** (åäö) in all encodings

### Technical Success  
- [x] **Zero runtime type errors** with strict TypeScript
- [x] **SOLID principles compliance** verified by code review
- [x] **95%+ test coverage** with unit and integration tests
- [x] **Handle 1GB+ SIE files** without memory issues
- [x] **Sub-second export** for typical small business data

### Business Success
- [x] **Tax compliance** - files accepted by Skatteverket
- [x] **Interoperability** - round-trip with commercial software
- [x] **Usability** - one-click export from console app
- [x] **Reliability** - zero data loss during import/export
- [x] **Maintainability** - easy to add new SIE versions

---

## 📈 IMPLEMENTATION PHASES

### Phase 1: Foundation (Week 1)
- Core interfaces and types
- SIE4 formatter (most common)
- Basic validation
- Unit test framework

### Phase 2: Core Features (Week 2)  
- SIE4 parser
- Data repository implementation
- Console integration
- Integration tests with real files

### Phase 3: Complete Support (Week 3)
- SIE 1, 2, 3 formatters
- SIE5 XML support
- Advanced validation
- Performance optimization

### Phase 4: Production Ready (Week 4)
- Error handling and recovery
- Documentation
- Performance benchmarks
- Production testing

This requirements document ensures a professional, maintainable, and extensible SIE module that will serve the accounting system for years to come.