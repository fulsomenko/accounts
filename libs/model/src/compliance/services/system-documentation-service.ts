/**
 * System Documentation Service
 * Generates BFL-required system documentation per Bokföringslagen 5 kap. 11 §
 */

import {
  SystemDocumentation,
  AccountPlanDocumentation,
  AccountPlanEntry,
  VoucherSeriesInfo,
  AccountingPrinciples,
  SystemInfo,
  DocumentationGenerationOptions,
  DEFAULT_DOCUMENTATION_OPTIONS
} from '../types/system-documentation.js';
import {
  CHART_OF_ACCOUNTS,
  ChartOfAccount,
  AccountType
} from '../../accounting/types/chart-of-accounts.js';

export class SystemDocumentationService {
  private systemName: string;
  private systemVersion: string;
  private companyName: string;
  private organizationNumber: string;

  constructor(
    systemName: string = 'Swedish Accounting System',
    systemVersion: string = '1.0.0',
    companyName: string = '',
    organizationNumber: string = ''
  ) {
    this.systemName = systemName;
    this.systemVersion = systemVersion;
    this.companyName = companyName;
    this.organizationNumber = organizationNumber;
  }

  /**
   * Generate complete system description per BFL requirements
   */
  async generateSystemDescription(): Promise<SystemDocumentation> {
    const accountPlan = await this.generateAccountPlan();

    const documentation: SystemDocumentation = {
      metadata: {
        version: '1.0',
        generatedAt: new Date(),
        generatedBy: 'SystemDocumentationService'
      },
      company: {
        name: this.companyName,
        organizationNumber: this.organizationNumber
      },
      system: this.getSystemInfo(),
      accountPlan: {
        standard: 'BAS',
        version: '2023',
        accounts: accountPlan.accounts,
        customizations: []
      },
      voucherSeries: this.getVoucherSeries(),
      accountingPrinciples: this.getAccountingPrinciples(),
      operators: [
        {
          role: 'Administrator',
          responsibilities: [
            'System configuration',
            'User management',
            'Backup verification'
          ],
          accessLevel: 'admin'
        },
        {
          role: 'Accountant',
          responsibilities: [
            'Journal entry creation',
            'Financial reporting',
            'VAT reconciliation'
          ],
          accessLevel: 'write'
        },
        {
          role: 'Auditor',
          responsibilities: [
            'Financial review',
            'Compliance verification'
          ],
          accessLevel: 'read'
        }
      ],
      backupProcedures: {
        frequency: 'daily',
        retentionPeriod: 7,
        storageLocation: 'Encrypted cloud storage',
        encryptionUsed: true,
        verificationProcedure: 'Weekly backup restoration test'
      },
      controlProcedures: [
        {
          name: 'Double-entry validation',
          description: 'All journal entries must balance (debits = credits)',
          frequency: 'Every transaction',
          responsible: 'System (automatic)'
        },
        {
          name: 'Period closing',
          description: 'Monthly period closing with trial balance verification',
          frequency: 'Monthly',
          responsible: 'Accountant'
        },
        {
          name: 'VAT reconciliation',
          description: 'VAT account reconciliation against declarations',
          frequency: 'Monthly/Quarterly',
          responsible: 'Accountant'
        },
        {
          name: 'Backup verification',
          description: 'Verify backup integrity and restoration capability',
          frequency: 'Weekly',
          responsible: 'Administrator'
        }
      ]
    };

    return documentation;
  }

  /**
   * Generate account plan documentation
   */
  async generateAccountPlan(
    options: Partial<DocumentationGenerationOptions> = {}
  ): Promise<AccountPlanDocumentation> {
    const opts = { ...DEFAULT_DOCUMENTATION_OPTIONS, ...options };

    let accounts = CHART_OF_ACCOUNTS;
    if (!opts.includeInactiveAccounts) {
      accounts = accounts.filter(a => a.is_active);
    }

    const accountEntries: AccountPlanEntry[] = accounts.map(account =>
      this.mapChartAccountToEntry(account)
    );

    const accountsByClass = this.groupAccountsByClass(accountEntries);

    return {
      standard: 'BAS',
      version: '2023',
      generatedAt: new Date(),
      accounts: accountEntries,
      summary: {
        totalAccounts: accountEntries.length,
        activeAccounts: accountEntries.filter(a => a.isActive).length,
        accountsByClass
      }
    };
  }

  /**
   * Export documentation to Markdown format
   */
  async exportToMarkdown(): Promise<string> {
    const docs = await this.generateSystemDescription();
    const accountPlan = await this.generateAccountPlan();

    const lines: string[] = [];

    // Header
    lines.push('# Systemdokumentation / System Documentation');
    lines.push('');
    lines.push(`*Genererad: ${docs.metadata.generatedAt.toISOString().split('T')[0]}*`);
    lines.push('');

    // Company info
    lines.push('## Företagsinformation / Company Information');
    lines.push('');
    lines.push(`- **Företagsnamn / Company name:** ${docs.company.name || 'Not specified'}`);
    lines.push(`- **Organisationsnummer / Organization number:** ${docs.company.organizationNumber || 'Not specified'}`);
    lines.push('');

    // System info
    lines.push('## Systemet / The System');
    lines.push('');
    lines.push(`- **Systemnamn / System name:** ${docs.system.name}`);
    lines.push(`- **Version:** ${docs.system.version}`);
    lines.push('');
    lines.push('### Moduler / Modules');
    lines.push('');
    for (const module of docs.system.modules) {
      const status = module.isActive ? 'Active' : 'Inactive';
      lines.push(`- **${module.name}** (${module.version}) - ${module.description} [${status}]`);
    }
    lines.push('');

    // Account plan summary
    lines.push('## Kontoplan / Chart of Accounts');
    lines.push('');
    lines.push(`- **Standard:** ${docs.accountPlan.standard}`);
    lines.push(`- **Version:** ${docs.accountPlan.version}`);
    lines.push(`- **Antal konton / Number of accounts:** ${accountPlan.summary.totalAccounts}`);
    lines.push(`- **Aktiva konton / Active accounts:** ${accountPlan.summary.activeAccounts}`);
    lines.push('');

    lines.push('### Konton per klass / Accounts by Class');
    lines.push('');
    lines.push('| Klass / Class | Antal / Count |');
    lines.push('|--------------|---------------|');
    for (const [className, count] of Object.entries(accountPlan.summary.accountsByClass)) {
      lines.push(`| ${className} | ${count} |`);
    }
    lines.push('');

    // Voucher series
    lines.push('## Verifikationsserier / Voucher Series');
    lines.push('');
    lines.push('| Serie / Series | Beskrivning / Description | Användning / Usage |');
    lines.push('|---------------|---------------------------|-------------------|');
    for (const series of docs.voucherSeries) {
      lines.push(`| ${series.seriesCode} | ${series.description} | ${series.usedFor.join(', ')} |`);
    }
    lines.push('');

    // Accounting principles
    lines.push('## Redovisningsprinciper / Accounting Principles');
    lines.push('');
    lines.push(`- **Regelverk / Framework:** ${docs.accountingPrinciples.framework}`);
    lines.push(`- **Räkenskapsår / Fiscal year:** ${docs.accountingPrinciples.fiscalYearStart} - ${docs.accountingPrinciples.fiscalYearEnd}`);
    lines.push(`- **Momsregistrerad / VAT registered:** ${docs.accountingPrinciples.vatRegistered ? 'Ja / Yes' : 'Nej / No'}`);
    lines.push(`- **Momsperiod / VAT period:** ${docs.accountingPrinciples.vatPeriod}`);
    lines.push('');

    // Operators
    lines.push('## Behörigheter / Access Control');
    lines.push('');
    lines.push('| Roll / Role | Behörighetsnivå / Access Level | Ansvar / Responsibilities |');
    lines.push('|------------|-------------------------------|--------------------------|');
    for (const op of docs.operators) {
      lines.push(`| ${op.role} | ${op.accessLevel} | ${op.responsibilities.join(', ')} |`);
    }
    lines.push('');

    // Backup procedures
    lines.push('## Säkerhetskopiering / Backup Procedures');
    lines.push('');
    lines.push(`- **Frekvens / Frequency:** ${docs.backupProcedures.frequency}`);
    lines.push(`- **Bevarandetid / Retention period:** ${docs.backupProcedures.retentionPeriod} years`);
    lines.push(`- **Lagringsplats / Storage location:** ${docs.backupProcedures.storageLocation}`);
    lines.push(`- **Kryptering / Encryption:** ${docs.backupProcedures.encryptionUsed ? 'Ja / Yes' : 'Nej / No'}`);
    lines.push('');

    // Control procedures
    lines.push('## Kontrollrutiner / Control Procedures');
    lines.push('');
    lines.push('| Kontroll / Control | Beskrivning / Description | Frekvens / Frequency | Ansvarig / Responsible |');
    lines.push('|-------------------|--------------------------|---------------------|----------------------|');
    for (const ctrl of docs.controlProcedures) {
      lines.push(`| ${ctrl.name} | ${ctrl.description} | ${ctrl.frequency} | ${ctrl.responsible} |`);
    }
    lines.push('');

    // Compliance statement
    lines.push('## Regelefterlevnad / Compliance');
    lines.push('');
    lines.push('Denna dokumentation uppfyller kraven i:');
    lines.push('This documentation complies with:');
    lines.push('');
    lines.push('- **Bokföringslagen (SFS 1999:1078)** 5 kap. 11 §');
    lines.push('- **BAS-kontoplanen** (Swedish Standard Chart of Accounts)');
    lines.push('');

    return lines.join('\n');
  }

  /**
   * Export account plan to Markdown
   */
  async exportAccountPlanToMarkdown(): Promise<string> {
    const accountPlan = await this.generateAccountPlan({ includeInactiveAccounts: false });
    const lines: string[] = [];

    lines.push('# Kontoplan / Chart of Accounts');
    lines.push('');
    lines.push(`*Standard: ${accountPlan.standard} ${accountPlan.version}*`);
    lines.push(`*Genererad: ${accountPlan.generatedAt.toISOString().split('T')[0]}*`);
    lines.push('');

    // Group accounts by type
    const accountsByType = this.groupAccountsByType(accountPlan.accounts);

    for (const [accountType, accounts] of Object.entries(accountsByType)) {
      lines.push(`## ${this.getAccountTypeName(accountType)}`);
      lines.push('');
      lines.push('| Konto / Account | Namn / Name | Normalt saldo / Normal Balance |');
      lines.push('|----------------|-------------|-------------------------------|');
      for (const account of accounts) {
        lines.push(`| ${account.accountNumber} | ${account.accountName} | ${account.normalBalance} |`);
      }
      lines.push('');
    }

    return lines.join('\n');
  }

  /**
   * Set company information
   */
  setCompanyInfo(name: string, organizationNumber: string): void {
    this.companyName = name;
    this.organizationNumber = organizationNumber;
  }

  private getSystemInfo(): SystemInfo {
    return {
      name: this.systemName,
      version: this.systemVersion,
      modules: [
        {
          name: 'Accounting Core',
          version: this.systemVersion,
          description: 'Journal entries, ledger, chart of accounts',
          isActive: true
        },
        {
          name: 'VAT Module',
          version: this.systemVersion,
          description: 'VAT calculations and reporting',
          isActive: true
        },
        {
          name: 'SIE Export/Import',
          version: this.systemVersion,
          description: 'SIE 4 file format support',
          isActive: true
        },
        {
          name: 'Income Management',
          version: this.systemVersion,
          description: 'Revenue tracking and categorization',
          isActive: true
        },
        {
          name: 'Expense Management',
          version: this.systemVersion,
          description: 'Expense tracking and categorization',
          isActive: true
        },
        {
          name: 'Compliance Module',
          version: this.systemVersion,
          description: 'Swedish accounting compliance enforcement',
          isActive: true
        }
      ]
    };
  }

  private getVoucherSeries(): VoucherSeriesInfo[] {
    return [
      {
        seriesCode: 'A',
        description: 'Inköpsverifikationer / Purchase vouchers',
        usedFor: ['Purchase invoices', 'Supplier payments'],
        numberingScheme: 'YYYY-NNNNNN'
      },
      {
        seriesCode: 'B',
        description: 'Försäljningsverifikationer / Sales vouchers',
        usedFor: ['Sales invoices', 'Customer receipts'],
        numberingScheme: 'YYYY-NNNNNN'
      },
      {
        seriesCode: 'C',
        description: 'Bankverifikationer / Bank vouchers',
        usedFor: ['Bank transactions', 'Cash transactions'],
        numberingScheme: 'YYYY-NNNNNN'
      },
      {
        seriesCode: 'D',
        description: 'Löne-/skattebetalningar / Payroll and tax payments',
        usedFor: ['Salary payments', 'Tax payments', 'Social contributions'],
        numberingScheme: 'YYYY-NNNNNN'
      },
      {
        seriesCode: 'E',
        description: 'Korrigeringsverifikationer / Correction vouchers',
        usedFor: ['Error corrections', 'Adjustments'],
        numberingScheme: 'YYYY-NNNNNN'
      },
      {
        seriesCode: 'M',
        description: 'Manuella verifikationer / Manual vouchers',
        usedFor: ['Manual journal entries', 'Period adjustments'],
        numberingScheme: 'YYYY-NNNNNN'
      }
    ];
  }

  private getAccountingPrinciples(): AccountingPrinciples {
    return {
      framework: 'K2',
      fiscalYearStart: '01-01',
      fiscalYearEnd: '12-31',
      valuationPrinciples: [
        {
          assetType: 'Fixed assets',
          method: 'Acquisition cost less depreciation',
          description: 'Assets valued at acquisition cost minus accumulated depreciation'
        },
        {
          assetType: 'Inventory',
          method: 'Lower of cost or market',
          description: 'FIFO method for inventory valuation'
        },
        {
          assetType: 'Accounts receivable',
          method: 'Nominal value less provisions',
          description: 'Receivables at nominal value with provisions for doubtful accounts'
        }
      ],
      depreciationMethods: [
        {
          assetCategory: 'Machinery and equipment',
          method: 'straight-line',
          usefulLife: 5
        },
        {
          assetCategory: 'Office equipment',
          method: 'straight-line',
          usefulLife: 5
        },
        {
          assetCategory: 'Computer equipment',
          method: 'straight-line',
          usefulLife: 3
        },
        {
          assetCategory: 'Software',
          method: 'straight-line',
          usefulLife: 5
        }
      ],
      vatRegistered: true,
      vatPeriod: 'monthly'
    };
  }

  private mapChartAccountToEntry(account: ChartOfAccount): AccountPlanEntry {
    const entry: AccountPlanEntry = {
      accountNumber: account.account_number,
      accountName: account.account_name,
      accountClass: this.getAccountClass(account.account_number),
      description: account.description,
      isActive: account.is_active,
      normalBalance: this.getNormalBalance(account.account_type)
    };
    // SRU codes would be mapped from a separate source - omit if not available
    return entry;
  }

  private getAccountClass(accountNumber: number): string {
    const firstDigit = Math.floor(accountNumber / 1000);
    const classNames: Record<number, string> = {
      1: '1 - Tillgångar / Assets',
      2: '2 - Eget kapital och skulder / Equity and Liabilities',
      3: '3 - Intäkter / Revenue',
      4: '4 - Varuinköp / Cost of Goods Sold',
      5: '5 - Övriga externa kostnader / External Costs',
      6: '6 - Övriga externa kostnader / External Costs',
      7: '7 - Personal / Personnel',
      8: '8 - Finansiella poster / Financial Items'
    };
    return classNames[firstDigit] || `${firstDigit} - Okänd / Unknown`;
  }

  private getNormalBalance(accountType: AccountType): 'debit' | 'credit' {
    switch (accountType) {
      case AccountType.ASSETS:
      case AccountType.EXPENSES:
        return 'debit';
      case AccountType.LIABILITIES:
      case AccountType.EQUITY:
      case AccountType.REVENUE:
        return 'credit';
      default:
        return 'debit';
    }
  }

  private groupAccountsByClass(accounts: AccountPlanEntry[]): Record<string, number> {
    const result: Record<string, number> = {};
    for (const account of accounts) {
      const key = account.accountClass;
      const currentCount = result[key] ?? 0;
      result[key] = currentCount + 1;
    }
    return result;
  }

  private groupAccountsByType(accounts: AccountPlanEntry[]): Record<string, AccountPlanEntry[]> {
    const result: Record<string, AccountPlanEntry[]> = {};
    for (const account of accounts) {
      const typeKey = account.accountClass;
      const existing = result[typeKey];
      if (!existing) {
        result[typeKey] = [account];
      } else {
        existing.push(account);
      }
    }
    return result;
  }

  private getAccountTypeName(accountClass: string): string {
    return accountClass;
  }
}

// Export singleton instance
export const systemDocumentationService = new SystemDocumentationService();
