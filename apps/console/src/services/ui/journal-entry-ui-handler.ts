import * as readline from 'readline';
import * as fs from 'fs';
import * as path from 'path';
import * as os from 'os';
import { spawn, execSync } from 'child_process';
import { 
  JournalEntryService, 
  LedgerService, 
  JournalEntryStatus, 
  JournalEntryCreateInput, 
  JournalEntryLineInput, 
  JournalEntryUpdateInput,
  getAccountByNumber
} from '@accounting/model';

export interface JsonParser {
  parse(content: string): JournalEntryCreateInput | null;
}

export class NativeJsonParser implements JsonParser {
  parse(content: string): JournalEntryCreateInput | null {
    try {
      // Remove JavaScript-style comments from JSON
      const cleanContent = content
        .split('\n')
        .filter(line => !line.trim().startsWith('//'))
        .join('\n');
      
      const data = JSON.parse(cleanContent);
      
      // Validate required fields
      if (!data.description || !data.lines || !Array.isArray(data.lines)) {
        console.log('❌ JSON missing required fields: description, lines');
        return null;
      }
      
      // Validate lines
      const journalLines: JournalEntryLineInput[] = [];
      for (const line of data.lines) {
        if (!line.account || !line.description) {
          console.log('❌ Each line needs: account, description');
          return null;
        }
        
        if (!line.debit && !line.credit) {
          console.log('❌ Each line needs either debit OR credit amount');
          return null;
        }
        
        if (line.debit && line.credit) {
          console.log('❌ Line cannot have both debit AND credit');
          return null;
        }
        
        const journalLine: JournalEntryLineInput = {
          account_number: line.account,
          description: line.description
        };
        
        if (line.debit) journalLine.debit_amount = line.debit;
        if (line.credit) journalLine.credit_amount = line.credit;
        if (line.cost_center) journalLine.cost_center = line.cost_center;
        if (line.project_code) journalLine.project_code = line.project_code;
        
        journalLines.push(journalLine);
      }
      
      const result: JournalEntryCreateInput = {
        entry_date: data.date ? new Date(data.date + 'T00:00:00') : new Date(),
        description: data.description,
        lines: journalLines,
        created_by: 'console-user'
      };
      
      if (data.reference) result.reference = data.reference;
      
      return result;
    } catch (error) {
      console.log(`❌ Invalid JSON format: ${error}`);
      console.log('Check for syntax errors (commas, quotes, brackets)');
      return null;
    }
  }
}

export class JqJsonParser implements JsonParser {
  parse(content: string): JournalEntryCreateInput | null {
    try {
      // Clean up JavaScript-style comments
      const cleanContent = content
        .split('\n')
        .filter(line => !line.trim().startsWith('//'))
        .join('\n');
      
      // Use jq to extract and validate the fields we need
      const tempFile = `${os.tmpdir()}/journal-${Date.now()}.json`;
      fs.writeFileSync(tempFile, cleanContent, 'utf8');
      
      try {
        // Extract main fields using jq
        const descriptionResult = execSync(`jq -r '.description // empty' "${tempFile}"`, { encoding: 'utf8' }).trim();
        const dateResult = execSync(`jq -r '.date // empty' "${tempFile}"`, { encoding: 'utf8' }).trim();
        const referenceResult = execSync(`jq -r '.reference // empty' "${tempFile}"`, { encoding: 'utf8' }).trim();
        
        // Extract lines array
        const linesResult = execSync(`jq -c '.lines[]? // empty' "${tempFile}"`, { encoding: 'utf8' }).trim();
        
        if (!descriptionResult || descriptionResult === 'null') {
          console.log('❌ JSON missing required field: description');
          return null;
        }
        
        if (!linesResult) {
          console.log('❌ JSON missing required field: lines (must be array)');
          return null;
        }
        
        // Parse each line
        const journalLines: JournalEntryLineInput[] = [];
        const lineStrings = linesResult.split('\n').filter(line => line.trim());
        
        for (const lineJson of lineStrings) {
          if (!lineJson.trim()) continue;
          
          // Use jq to extract line fields
          const tempLineFile = `${os.tmpdir()}/line-${Date.now()}.json`;
          fs.writeFileSync(tempLineFile, lineJson, 'utf8');
          
          try {
            const account = execSync(`jq -r '.account // empty' "${tempLineFile}"`, { encoding: 'utf8' }).trim();
            const description = execSync(`jq -r '.description // empty' "${tempLineFile}"`, { encoding: 'utf8' }).trim();
            const debit = execSync(`jq -r '.debit // empty' "${tempLineFile}"`, { encoding: 'utf8' }).trim();
            const credit = execSync(`jq -r '.credit // empty' "${tempLineFile}"`, { encoding: 'utf8' }).trim();
            const costCenter = execSync(`jq -r '.cost_center // empty' "${tempLineFile}"`, { encoding: 'utf8' }).trim();
            const projectCode = execSync(`jq -r '.project_code // empty' "${tempLineFile}"`, { encoding: 'utf8' }).trim();
            
            if (!account || account === 'null' || !description || description === 'null') {
              console.log('❌ Each line needs: account, description');
              fs.unlinkSync(tempLineFile);
              return null;
            }
            
            if ((!debit || debit === 'null' || debit === 'empty') && 
                (!credit || credit === 'null' || credit === 'empty')) {
              console.log('❌ Each line needs either debit OR credit amount');
              fs.unlinkSync(tempLineFile);
              return null;
            }
            
            if (debit && debit !== 'null' && debit !== 'empty' &&
                credit && credit !== 'null' && credit !== 'empty') {
              console.log('❌ Line cannot have both debit AND credit');
              fs.unlinkSync(tempLineFile);
              return null;
            }
            
            const journalLine: JournalEntryLineInput = {
              account_number: parseInt(account),
              description: description
            };
            
            if (debit && debit !== 'null' && debit !== 'empty') {
              journalLine.debit_amount = parseFloat(debit);
            }
            if (credit && credit !== 'null' && credit !== 'empty') {
              journalLine.credit_amount = parseFloat(credit);
            }
            if (costCenter && costCenter !== 'null' && costCenter !== 'empty') {
              journalLine.cost_center = costCenter;
            }
            if (projectCode && projectCode !== 'null' && projectCode !== 'empty') {
              journalLine.project_code = projectCode;
            }
            
            journalLines.push(journalLine);
            fs.unlinkSync(tempLineFile);
            
          } catch (error) {
            fs.unlinkSync(tempLineFile);
            throw error;
          }
        }
        
        const result: JournalEntryCreateInput = {
          entry_date: dateResult && dateResult !== 'null' && dateResult !== 'empty' 
            ? new Date(dateResult + 'T00:00:00') 
            : new Date(),
          description: descriptionResult,
          lines: journalLines,
          created_by: 'console-user'
        };
        
        if (referenceResult && referenceResult !== 'null' && referenceResult !== 'empty') {
          result.reference = referenceResult;
        }
        
        fs.unlinkSync(tempFile);
        return result;
        
      } catch (error) {
        fs.unlinkSync(tempFile);
        throw error;
      }
      
    } catch (error) {
      console.log(`❌ Error parsing JSON with jq: ${error}`);
      console.log('Make sure jq is installed and JSON syntax is correct');
      return null;
    }
  }
}

export type TemplateFile = { content: string; extension: string };

export class JournalEntryUIHandler {
  private rl: readline.Interface;
  private jsonParser: JsonParser;

  constructor(
    private journalService: JournalEntryService,
    private ledgerService: LedgerService,
    rl: readline.Interface,
    jsonParser?: JsonParser
  ) {
    this.rl = rl;
    this.jsonParser = jsonParser || new NativeJsonParser();
  }

  async createManualJournalEntryMenu(): Promise<void> {
    console.log('\n--- Create Manual Journal Entry ---');
    console.log('Choose template format:');
    console.log('1. User-friendly format (recommended)');
    console.log('2. JSON format');
    
    const formatChoice = await this.prompt('Select format (1 or 2): ');
    
    const template: TemplateFile = { content: '', extension: '' };
    if (formatChoice.trim() === '2') {
      template.content = this.generateJsonTemplate();
      template.extension = "json";
      console.log('Opening editor with JSON template...');
    } else {
      template.content = this.generateJournalTemplate();
      template.extension = "txt";
      console.log('Opening editor with user-friendly template...');
    }
    
    const editedContent = await this.openEditor(template);
    
    if (!editedContent) {
      console.log('❌ Journal entry creation cancelled');
      return;
    }

    // Determine format and parse accordingly
    let journalInput: JournalEntryCreateInput | null;
    if (formatChoice.trim() === '2') {
      journalInput = this.parseJsonTemplate(editedContent);
    } else {
      journalInput = this.parseJournalTemplate(editedContent);
    }
    
    if (!journalInput) {
      return;
    }

    try {
      // Create the journal entry (service will handle validation)
      const journalEntry = await this.journalService.createJournalEntry(journalInput);
      
      console.log('\n✅ Journal entry created successfully!');
      console.log(`   Voucher: ${journalEntry.voucher_number}`);
      console.log(`   Description: ${journalEntry.description}`);
      console.log(`   Status: ${journalEntry.status}`);
      console.log(`   Total Amount: ${journalEntry.total_amount.toFixed(2)} SEK`);
      console.log(`   Lines: ${journalEntry.lines.length}`);
      
      // Show the lines
      console.log('\n📊 Journal Entry Lines:');
      journalEntry.lines.forEach(line => {
        if (line.debit_amount > 0) {
          console.log(`   DR ${line.account_number} - ${line.account_name}: ${line.debit_amount.toFixed(2)} SEK`);
        } else {
          console.log(`   CR ${line.account_number} - ${line.account_name}: ${line.credit_amount.toFixed(2)} SEK`);
        }
        if (line.description !== journalEntry.description) {
          console.log(`      ${line.description}`);
        }
      });
      
      // Ask if they want to post it immediately
      const postNow = await this.prompt('\nWould you like to post this entry now? (y/n): ');
      if (postNow.toLowerCase() === 'y') {
        try {
          const postedEntry = await this.journalService.postJournalEntry(journalEntry.journal_id, 'console-user');
          await this.ledgerService.postJournalEntry(postedEntry, 'console-user');
          console.log('✅ Journal entry posted to ledger successfully!');
        } catch (error) {
          console.log(`❌ Error posting journal entry: ${error}`);
        }
      } else {
        console.log('📝 Journal entry saved as draft. Use "Post Journal Entry" menu to post later.');
      }

    } catch (error) {
      console.log(`❌ Error creating journal entry: ${error}`);
    }
  }

  async editDraftJournalEntryMenu(): Promise<void> {
    console.log('\n--- Edit Draft Journal Entry ---');
    
    // Get all draft entries
    const draftEntries = await this.journalService.getJournalEntries({ status: JournalEntryStatus.DRAFT });
    
    if (draftEntries.length === 0) {
      console.log('No draft journal entries found.');
      return;
    }

    console.log('Available draft entries:');
    draftEntries.forEach((entry, index) => {
      console.log(`${index + 1}. ${entry.voucher_number} - ${entry.description} (${entry.total_amount.toFixed(2)} SEK)`);
    });

    const choiceStr = await this.prompt('Select entry to edit (number): ');
    const choice = parseInt(choiceStr) - 1;

    if (choice < 0 || choice >= draftEntries.length) {
      console.log('Invalid selection.');
      return;
    }

    const entryToEdit = draftEntries[choice]!;
    
    console.log(`Editing: ${entryToEdit.voucher_number}`);
    console.log('Choose template format:');
    console.log('1. User-friendly format');
    console.log('2. JSON format');
    
    const formatChoice = await this.prompt('Select format (1 or 2): ');
    
    const template: TemplateFile = { content: '', extension: '' };
    if (formatChoice.trim() === '2') {
      template.content = this.generateJsonTemplate(entryToEdit);
      template.extension = "json";
      console.log('Opening editor with JSON template...');
    } else {
      template.content = this.generateJournalTemplate(entryToEdit);
      template.extension = "txt";
      console.log('Opening editor with user-friendly template...');
    }

    const editedContent = await this.openEditor(template);

    if (!editedContent) {
      console.log('❌ Journal entry editing cancelled');
      return;
    }

    // Parse according to selected format
    let journalInput: JournalEntryCreateInput | null;
    if (formatChoice.trim() === '2') {
      journalInput = this.parseJsonTemplate(editedContent);
    } else {
      journalInput = this.parseJournalTemplate(editedContent);
    }
    
    if (!journalInput) {
      return;
    }

    try {
      // Update the entry
      const updateInput: JournalEntryUpdateInput = {
        journal_id: entryToEdit.journal_id,
        modified_by: 'console-user'
      };
      
      if (journalInput.description !== entryToEdit.description) {
        updateInput.description = journalInput.description;
      }
      if (journalInput.reference) {
        updateInput.reference = journalInput.reference;
      }
      if (journalInput.lines) {
        updateInput.lines = journalInput.lines;
      }

      const updatedEntry = await this.journalService.updateJournalEntry(updateInput);
      
      console.log('\n✅ Journal entry updated successfully!');
      console.log(`   Voucher: ${updatedEntry.voucher_number}`);
      console.log(`   Description: ${updatedEntry.description}`);
      console.log(`   Total Amount: ${updatedEntry.total_amount.toFixed(2)} SEK`);

    } catch (error) {
      console.log(`❌ Error updating journal entry: ${error}`);
    }
  }

  async postJournalEntryMenu(): Promise<void> {
    console.log('\n--- Post Journal Entry ---');
    
    // Get all draft entries
    const draftEntries = await this.journalService.getJournalEntries({ status: JournalEntryStatus.DRAFT });
    
    if (draftEntries.length === 0) {
      console.log('No draft journal entries found to post.');
      return;
    }

    console.log('Available draft entries:');
    draftEntries.forEach((entry, index) => {
      console.log(`${index + 1}. ${entry.voucher_number} - ${entry.description} (${entry.total_amount.toFixed(2)} SEK)`);
    });

    const choiceStr = await this.prompt('Select entry to post (number): ');
    const choice = parseInt(choiceStr) - 1;

    if (choice < 0 || choice >= draftEntries.length) {
      console.log('Invalid selection.');
      return;
    }

    const entryToPost = draftEntries[choice]!;
    
    console.log(`\nPosting: ${entryToPost.voucher_number} - ${entryToPost.description}`);
    console.log(`Amount: ${entryToPost.total_amount.toFixed(2)} SEK`);
    
    const confirm = await this.prompt('Are you sure you want to post this entry? (y/n): ');
    if (confirm.toLowerCase() !== 'y') {
      console.log('Posting cancelled.');
      return;
    }

    try {
      const postedEntry = await this.journalService.postJournalEntry(entryToPost.journal_id, 'console-user');
      await this.ledgerService.postJournalEntry(postedEntry, 'console-user');
      
      console.log('\n✅ Journal entry posted successfully!');
      console.log(`   Status: ${postedEntry.status}`);
      console.log(`   Posted to ledger and updated account balances`);

    } catch (error) {
      console.log(`❌ Error posting journal entry: ${error}`);
    }
  }

  async reverseJournalEntryMenu(): Promise<void> {
    console.log('\n--- Reverse Journal Entry ---');
    
    // Get all posted entries
    const postedEntries = await this.journalService.getJournalEntries({ status: JournalEntryStatus.POSTED });
    const reversibleEntries = postedEntries.filter(entry => !entry.is_reversed);
    
    if (reversibleEntries.length === 0) {
      console.log('No posted journal entries available for reversal.');
      return;
    }

    console.log('Available entries for reversal:');
    reversibleEntries.forEach((entry, index) => {
      console.log(`${index + 1}. ${entry.voucher_number} - ${entry.description} (${entry.total_amount.toFixed(2)} SEK)`);
      console.log(`   Date: ${entry.entry_date.toLocaleDateString()}`);
    });

    const choiceStr = await this.prompt('Select entry to reverse (number): ');
    const choice = parseInt(choiceStr) - 1;

    if (choice < 0 || choice >= reversibleEntries.length) {
      console.log('Invalid selection.');
      return;
    }

    const entryToReverse = reversibleEntries[choice]!;
    
    console.log(`\n⚠️ REVERSING: ${entryToReverse.voucher_number} - ${entryToReverse.description}`);
    console.log(`Amount: ${entryToReverse.total_amount.toFixed(2)} SEK`);
    console.log(`Original Date: ${entryToReverse.entry_date.toLocaleDateString()}`);
    
    const reason = await this.prompt('Enter reason for reversal: ');
    if (!reason.trim()) {
      console.log('Reversal reason is required.');
      return;
    }
    
    const confirm = await this.prompt('Are you sure you want to reverse this entry? This cannot be undone. (y/n): ');
    if (confirm.toLowerCase() !== 'y') {
      console.log('Reversal cancelled.');
      return;
    }

    try {
      const reversalEntry = await this.journalService.reverseJournalEntry(
        entryToReverse.journal_id, 
        'console-user',
        reason.trim()
      );
      
      await this.ledgerService.postJournalEntry(reversalEntry, 'console-user');
      
      console.log('\n✅ Journal entry reversed successfully!');
      console.log(`   Original Entry: ${entryToReverse.voucher_number} (marked as reversed)`);
      console.log(`   Reversal Entry: ${reversalEntry.voucher_number}`);
      console.log(`   Reason: ${reason.trim()}`);

    } catch (error) {
      console.log(`❌ Error reversing journal entry: ${error}`);
    }
  }

  private generateJournalTemplate(existingEntry?: any): string {
    const date = new Date().toISOString().split('T')[0];
    
    // Get common accounts from chart of accounts
    const bankAccount = getAccountByNumber(1930); // Bank Account
    const vatPayableAccount = getAccountByNumber(2630); // VAT Payable
    const salesServiceAccount = getAccountByNumber(3051); // Sales of Services - Sweden
    
    let lines = '';
    if (existingEntry?.lines) {
      existingEntry.lines.forEach((line: any, index: number) => {
        const account = getAccountByNumber(line.account_number);
        const accountName = account ? account.account_name : 'Unknown Account';
        lines += `
Line ${index + 1}:
  Account: ${line.account_number} - ${accountName}
  ${line.debit_amount > 0 ? `Debit: ${line.debit_amount}` : `Credit: ${line.credit_amount}`}
  Description: ${line.description}
  ${line.cost_center ? `Cost Center: ${line.cost_center}` : '# Cost Center: (optional)'}
  ${line.project_code ? `Project: ${line.project_code}` : '# Project: (optional)'}
`;
      });
    } else {
      lines = `
# Example: Selling consulting services for 1000 SEK + 250 SEK VAT

Line 1:
  Account: ${bankAccount?.account_number} - ${bankAccount?.account_name}
  Debit: 1250
  Description: Payment received from client
  # Cost Center: (optional)
  # Project: (optional)

Line 2:
  Account: ${salesServiceAccount?.account_number} - ${salesServiceAccount?.account_name}
  Credit: 1000
  Description: Consulting services revenue
  # Cost Center: (optional)
  # Project: (optional)

Line 3:
  Account: ${vatPayableAccount?.account_number} - ${vatPayableAccount?.account_name}
  Credit: 250
  Description: VAT on consulting services
  # Cost Center: (optional)
  # Project: (optional)

# Add more lines as needed...
# Remember: Total Debits must equal Total Credits
`;
    }

    // Generate common accounts list from chart of accounts
    const commonAccounts = [
      getAccountByNumber(1930), // Bank Account
      getAccountByNumber(1510), // Accounts Receivable
      getAccountByNumber(2440), // Accounts Payable
      getAccountByNumber(2630), // VAT Payable
      getAccountByNumber(1650), // VAT Receivable
      getAccountByNumber(3051), // Sales of Services - Sweden
      getAccountByNumber(6110), // Office Supplies
      getAccountByNumber(6212)  // Telephone
    ].filter(Boolean); // Remove any undefined accounts

    const accountsHelp = commonAccounts
      .map(account => `#   ${account?.account_number} - ${account?.account_name}`)
      .join('\n');

    const template = `# Journal Entry Template
# Lines starting with # are comments and will be ignored
# 
# BASIC INFO:
Date: ${existingEntry?.entry_date?.toISOString().split('T')[0] || date}
Description: ${existingEntry?.description || 'Enter your transaction description'}
Reference: ${existingEntry?.reference || '# Reference: (optional - invoice, receipt number, etc.)'}

# JOURNAL LINES:
# Each line is either a Debit OR Credit (never both)
# Common accounts from chart of accounts:
${accountsHelp}
${lines}
`;
    return template;
  }

  private generateJsonTemplate(existingEntry?: any): string {
    const date = new Date().toISOString().split('T')[0];
    
    if (existingEntry?.lines) {
      // Edit existing entry
      const jsonData = {
        description: existingEntry.description,
        date: existingEntry.entry_date.toISOString().split('T')[0],
        reference: existingEntry.reference || "",
        lines: existingEntry.lines.map((line: any) => ({
          account: line.account_number,
          ...(line.debit_amount > 0 ? { debit: line.debit_amount } : { credit: line.credit_amount }),
          description: line.description,
          ...(line.cost_center && { cost_center: line.cost_center }),
          ...(line.project_code && { project_code: line.project_code })
        }))
      };
      
      return JSON.stringify(jsonData, null, 2);
    }
    
    // Get accounts for template
    const bankAccount = getAccountByNumber(1930); // Bank Account
    const salesServiceAccount = getAccountByNumber(3051); // Sales of Services - Sweden
    const vatPayableAccount = getAccountByNumber(2630); // VAT Payable

    // New entry template
    const template = {
      description: "Enter your transaction description",
      date: date,
      reference: "", // Optional
      lines: [
        {
          account: bankAccount?.account_number || 1930,
          debit: 1250,
          description: "Bank deposit"
        },
        {
          account: salesServiceAccount?.account_number || 3051, 
          credit: 1000,
          description: "Sales revenue"
        },
        {
          account: vatPayableAccount?.account_number || 2630,
          credit: 250,
          description: "Output VAT"
        }
      ]
    };
    
    const jsonString = JSON.stringify(template, null, 2);
    
    // Generate comments with real account data
    const bankAccountComment = bankAccount ? `//   ${bankAccount.account_number} - ${bankAccount.account_name}` : '//   1930 - Bank Account';
    const accountsReceivableComment = getAccountByNumber(1510) ? `//   ${getAccountByNumber(1510)?.account_number} - ${getAccountByNumber(1510)?.account_name}` : '//   1510 - Accounts Receivable';
    const accountsPayableComment = getAccountByNumber(2440) ? `//   ${getAccountByNumber(2440)?.account_number} - ${getAccountByNumber(2440)?.account_name}` : '//   2440 - Accounts Payable';
    const vatPayableComment = vatPayableAccount ? `//   ${vatPayableAccount.account_number} - ${vatPayableAccount.account_name}` : '//   2630 - VAT Payable';
    const vatReceivableComment = getAccountByNumber(1650) ? `//   ${getAccountByNumber(1650)?.account_number} - ${getAccountByNumber(1650)?.account_name}` : '//   1650 - VAT Receivable';
    const salesServiceComment = salesServiceAccount ? `//   ${salesServiceAccount.account_number} - ${salesServiceAccount.account_name}` : '//   3051 - Sales of Services';
    const officeSuppliesComment = getAccountByNumber(6110) ? `//   ${getAccountByNumber(6110)?.account_number} - ${getAccountByNumber(6110)?.account_name}` : '//   6110 - Office Supplies';

    return `// Journal Entry JSON Template
// Edit the values below and save the file
// Rules: 
// - Each line must have either "debit" OR "credit" (not both)
// - Total debits must equal total credits
// - All amounts in SEK
//
// Common accounts from chart of accounts:
${bankAccountComment}
${accountsReceivableComment}
${accountsPayableComment}
${vatPayableComment}
${vatReceivableComment}
${salesServiceComment}
${officeSuppliesComment}

${jsonString}`;
  }

  private async openEditor({ content, extension }: TemplateFile): Promise<string | null> {
    const editor = process.env.EDITOR || "nano";
    const tempDir = os.tmpdir();
    const tempFile = path.join(tempDir, `journal-entry-${Date.now()}.${extension}`);
  
    try {
      fs.writeFileSync(tempFile, content, "utf8");
      console.log(`Opening ${editor}... (save and exit when done)`);
      this.rl.close();
      
      process.stdin.pause();
      
      await new Promise<void>((resolve, reject) => {
        const child = spawn(editor, [tempFile], {
          stdio: "inherit", // Editor gets direct terminal access
          env: process.env
        });
  
        child.on("exit", (code) => {
          this.rl = readline.createInterface({
            input: process.stdin,
            output: process.stdout
          });
          
          process.stdin.resume();
          
          code === 0 ? resolve() : reject(new Error(`editor exited with ${code}`));
        });
        
        child.on("error", (error) => {
          this.rl = readline.createInterface({
            input: process.stdin,
            output: process.stdout
          });
          
          process.stdin.resume();
          reject(error);
        });
      });
  
      console.log("Processing journal entry...\n");
  
      const editedContent = fs.readFileSync(tempFile, "utf8");
      fs.unlinkSync(tempFile);
      return editedContent;
    } catch (err) {
      if (fs.existsSync(tempFile)) fs.unlinkSync(tempFile);
      console.error("Error opening editor:", err);
      return null;
    }
  }

  private parseJournalTemplate(content: string): JournalEntryCreateInput | null {
    try {
      const lines = content.split('\n');
      
      let entryDate = new Date();
      let description = 'Manual Journal Entry';
      let reference: string | undefined;
      const journalLines: JournalEntryLineInput[] = [];

      // Parse header fields
      let currentLine: Partial<JournalEntryLineInput> = {};
      
      for (const rawLine of lines) {
        const cleanLine = rawLine.trim();
        
        // Skip comments and empty lines
        if (!cleanLine || cleanLine.startsWith('#')) continue;
        
        // Parse header fields
        if (cleanLine.startsWith('Date:')) {
          const DATE_PREFIX = 'Date:';
          const dateValue = cleanLine.slice(DATE_PREFIX.length).trim();
          entryDate = new Date(dateValue + 'T00:00:00');
        } 
        else if (cleanLine.startsWith('Description:') && !currentLine.account_number) {
          // Only parse as main description if we're not inside a journal line
          const DESCRIPTION_PREFIX = 'Description:';
          const descriptionValue = cleanLine.slice(DESCRIPTION_PREFIX.length).trim();
          if (descriptionValue) {
            // Use the provided description, even if it's the placeholder
            description = descriptionValue;
          }
        } 
        else if (cleanLine.startsWith('Reference:')) {
          const REFERENCE_PREFIX = 'Reference:';
          let referenceValue = cleanLine.slice(REFERENCE_PREFIX.length).trim();
          // Handle comment-style references like "# Reference: ..."
          if (referenceValue.startsWith('#')) {
            referenceValue = referenceValue.slice(1).trim();
          }
          // Only set if not empty and not just a comment placeholder
          if (referenceValue && !referenceValue.startsWith('(optional') && referenceValue !== 'Reference:') {
            reference = referenceValue;
          }
        }
        // Parse journal entry lines in new format
        else if (cleanLine.startsWith('Line ') && cleanLine.includes(':')) {
          // Save previous line if complete
          if (currentLine.account_number && currentLine.description && 
              (currentLine.debit_amount || currentLine.credit_amount)) {
            journalLines.push(currentLine as JournalEntryLineInput);
          }
          // Start new line
          currentLine = {};
        }
        else if (cleanLine.startsWith('Account:')) {
          const ACCOUNT_PREFIX = 'Account:';
          const accountText = cleanLine.slice(ACCOUNT_PREFIX.length).trim();
          const accountNumberRegex = /^(\d+)/;
          const regexMatch = accountText.match(accountNumberRegex);
          
          if (regexMatch) {
            const [_fullMatch, accountNumberString] = regexMatch;  // Destructuring with clear names
            if (accountNumberString) {  // Make sure we actually captured the account number
              const accountNumber = parseInt(accountNumberString);
              if (!isNaN(accountNumber)) {
                currentLine.account_number = accountNumber;
              }
            }
          }
        }
        else if (cleanLine.startsWith('Debit:')) {
          const DEBIT_PREFIX = 'Debit:';
          const debitText = cleanLine.slice(DEBIT_PREFIX.length).trim();
          const debitAmount = parseFloat(debitText);
          if (!isNaN(debitAmount)) {
            currentLine.debit_amount = debitAmount;
          }
        }
        else if (cleanLine.startsWith('Credit:')) {
          const CREDIT_PREFIX = 'Credit:';
          const creditText = cleanLine.slice(CREDIT_PREFIX.length).trim();
          const creditAmount = parseFloat(creditText);
          if (!isNaN(creditAmount)) {
            currentLine.credit_amount = creditAmount;
          }
        }
        else if (cleanLine.startsWith('Description:') && currentLine.account_number) {
          // Only parse as line description if we're inside a journal line (have account_number)
          const DESCRIPTION_PREFIX = 'Description:';
          const descriptionText = cleanLine.slice(DESCRIPTION_PREFIX.length).trim();
          if (descriptionText) {
            currentLine.description = descriptionText;
          }
        }
        else if (cleanLine.startsWith('Cost Center:')) {
          const COST_CENTER_PREFIX = 'Cost Center:';
          const costCenterText = cleanLine.slice(COST_CENTER_PREFIX.length).trim();
          if (costCenterText) {
            currentLine.cost_center = costCenterText;
          }
        }
        else if (cleanLine.startsWith('Project:')) {
          const PROJECT_PREFIX = 'Project:';
          const projectText = cleanLine.slice(PROJECT_PREFIX.length).trim();
          if (projectText) {
            currentLine.project_code = projectText;
          }
        }
      }
      
      // Don't forget the last line
      if (currentLine.account_number && currentLine.description && 
          (currentLine.debit_amount || currentLine.credit_amount)) {
        journalLines.push(currentLine as JournalEntryLineInput);
      }

      if (journalLines.length === 0) {
        console.log('❌ No valid journal entry lines found in template');
        console.log('Make sure you have at least one complete line with Account, Debit/Credit, and Description');
        return null;
      }

      const result: JournalEntryCreateInput = {
        entry_date: entryDate,
        description,
        lines: journalLines,
        created_by: 'console-user'
      };
      
      if (reference) result.reference = reference;
      
      return result;
    } catch (error) {
      console.log(`❌ Error parsing journal template: ${error}`);
      return null;
    }
  }

  private parseJsonTemplate(content: string): JournalEntryCreateInput | null {
    return this.jsonParser.parse(content);
  }

  private prompt(question: string): Promise<string> {
    return new Promise((resolve) => {
      this.rl.question(question, resolve);
    });
  }
}