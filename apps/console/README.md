# Console Accounting Application

A command-line accounting system with full double-entry bookkeeping support, Swedish BAS chart of accounts, and VAT compliance.

## Features

- 🏢 **Double-Entry Bookkeeping**: All transactions create balanced journal entries
- 📝 **Manual Journal Entries**: Create custom entries using your preferred editor ($EDITOR)
- ✏️ **Draft Workflow**: Create, edit, and post journal entries with validation
- 🔄 **Reversing Entries**: Void transactions with full audit trail
- 📊 **Swedish Compliance**: Uses Swedish BAS chart of accounts and VAT rules (25% standard rate)
- 💰 **VAT Calculator**: Support for Swedish, EU, and export VAT treatments
- 📈 **Financial Reports**: Trial Balance, Balance Sheet, Income Statement
- 🔍 **Interactive Menu**: User-friendly console interface
- ⚡ **Command-Line Mode**: Quick operations via CLI arguments

## Installation

From the project root:

```bash
# Install dependencies
pnpm install

# Navigate to console package
cd apps/console

# Run in development mode
pnpm dev
```

## Usage

### Interactive Mode (Recommended)

Start the interactive menu system:

```bash
pnpm dev
```

The menu provides access to all features:

- **Manual Journal Entries**: Create, edit, post, and reverse custom journal entries
- **Automated Transactions**: Add expenses and income with automatic journal entries
- **Reports**: Generate trial balance, balance sheet, income statement
- **Analysis**: VAT reports, monthly summaries, account activity
- **Browse**: View expenses, income, journal entries, account balances

### Command-Line Mode

For quick operations, use command-line arguments:

### Transactions
```bash
# Calculate VAT
pnpm dev vat 1000 SE

# Add business expense  
pnpm dev expense 250 office_supplies "Paper and pens"

# Add income/revenue
pnpm dev income 5000 services_sweden "Consulting project"
```

### Journal Entry Management
```bash
# Guide to create manual entries (directs to interactive mode)
pnpm dev create-journal

# List journal entries
pnpm dev list-journals           # All entries
pnpm dev list-journals draft     # Draft entries only
pnpm dev list-journals posted    # Posted entries only

# Post a draft entry
pnpm dev post-journal 2025-000001

# Reverse a posted entry  
pnpm dev reverse-journal 2025-000001 "Correction required"

# Search entries
pnpm dev search-journals "INV-2025"

# System health check
pnpm dev journal-stats
```

### Reports
```bash
# Financial statements
pnpm dev trial-balance           # Current trial balance
pnpm dev balance-sheet           # Current balance sheet  
pnpm dev income-statement        # Income statement

# VAT and summaries
pnpm dev vat-report 2024 12      # December VAT report
pnpm dev summary 2024 12         # December expense summary
```

### Account Analysis
```bash
# Chart of accounts
pnpm dev accounts

# Specific account information
pnpm dev account-balance 1930                    # Current balance
pnpm dev account-activity 1930 2025 1           # January activity

# Accounts by type
pnpm dev accounts-by-type ASSETS     # Asset accounts
pnpm dev accounts-by-type REVENUE    # Revenue accounts
pnpm dev accounts-by-type EXPENSES   # Expense accounts
```

### Lists
```bash
# Transaction lists
pnpm dev list              # List expenses
pnpm dev list-income       # List income
```

## Expense Categories

- `office_supplies` - Office supplies and materials
- `travel` - Business travel expenses
- `meals` - Business meals and entertainment
- `marketing` - Marketing and advertising
- `software` - Software licenses and subscriptions
- `equipment` - Equipment and hardware
- `rent` - Office rent and facilities
- `utilities` - Utilities and services
- `consulting` - External consulting services
- `legal` - Legal and professional services
- `accounting` - Accounting and bookkeeping services

## Income Categories

- `goods_sweden` - Sale of goods in Sweden (25% VAT)
- `goods_eu` - Sale of goods to EU (0% VAT, reverse charge)
- `goods_export` - Export of goods outside EU (0% VAT)
- `services_sweden` - Services in Sweden (25% VAT)
- `services_eu` - Services to EU (0% VAT, reverse charge)
- `services_export` - Export of services (0% VAT)
- `consulting` - Consulting services
- `software_license` - Software licensing revenue
- `subscription` - Subscription revenue
- `other_revenue` - Other miscellaneous revenue

## Manual Journal Entries

Create professional journal entries using your preferred text editor:

### Template Format

When you select "Create Manual Journal Entry", the system opens your `$EDITOR` with a clear, labeled template:

```yaml
# Journal Entry Template
Date: 2025-01-15
Description: Enter your transaction description
Reference: # Reference: (optional - invoice, receipt number, etc.)

# Example: Selling consulting services for 1000 SEK + 250 SEK VAT

Line 1:
  Account: 1930 - Bank Account
  Debit: 1250
  Description: Payment received from client
  # Cost Center: (optional)
  # Project: (optional)

Line 2:
  Account: 3011 - Sales Revenue
  Credit: 1000
  Description: Consulting services revenue

Line 3:
  Account: 2611 - Output VAT
  Credit: 250
  Description: VAT on consulting services
```

### Workflow

1. **Create**: Opens editor with template
2. **Validate**: System checks debits = credits and account validity
3. **Save as Draft**: Entry saved for review
4. **Edit**: Modify draft entries before posting
5. **Post**: Commit to ledger (immutable after posting)
6. **Reverse**: Void posted entries with audit trail

### Editor Support

Set your preferred editor:
```bash
export EDITOR=nvim    # or vim, nano, emacs, code, etc.
```

## Double-Entry Bookkeeping

Every transaction automatically creates balanced journal entries:

### Expense Example
```
DR 6540 Office Supplies    250.00 SEK
DR 2640 Input VAT           62.50 SEK
  CR 1930 Bank Account               312.50 SEK
```

### Income Example
```
DR 1930 Bank Account      6250.00 SEK
  CR 3011 Sales Revenue              5000.00 SEK
  CR 2611 Output VAT                 1250.00 SEK
```

## Financial Reports

### Trial Balance
Shows all account balances to verify debits equal credits:
```bash
pnpm dev trial-balance [date]
```

### Balance Sheet
Shows financial position (Assets = Liabilities + Equity):
```bash
pnpm dev balance-sheet [date]
```

### Income Statement
Shows revenue and expenses for a period:
```bash
pnpm dev income-statement [start-date] [end-date]
```

### VAT Report
Monthly VAT reporting for tax authorities:
```bash
pnpm dev vat-report [year] [month]
```

## Swedish BAS Chart of Accounts

The application uses the Swedish BAS (Bokföring, Allmän Standard) chart of accounts:

- **1xxx**: Assets (Tillgångar)
- **2xxx**: Liabilities & VAT (Skulder & Moms)
- **3xxx**: Equity & Revenue (Eget kapital & Intäkter)
- **4xxx**: Revenue (Intäkter)
- **5xxx**: Cost of Goods Sold (Kostnad för sålda varor)
- **6xxx**: Operating Expenses (Rörelsekostnader)
- **7xxx**: Financial Items (Finansiella poster)
- **8xxx**: Extraordinary Items (Extraordinära poster)

## VAT Handling

### Swedish VAT (25% Standard Rate)
- Applied to domestic sales and most services
- Deductible input VAT on business expenses

### EU VAT (Reverse Charge)
- 0% VAT on sales to EU businesses
- Customer handles VAT in their country

### Export VAT
- 0% VAT on exports outside EU
- Proper documentation required

## Data Storage

- Expenses stored in `expenses.json`
- All data persists between sessions
- Journal entries maintain audit trail
- Automatic backup of transaction history

## Examples

### Adding Monthly Office Expenses
```bash
pnpm dev expense 500 rent "Office rent January"
pnpm dev expense 150 utilities "Electricity and internet"
pnpm dev expense 75 office_supplies "Printer paper and toner"
```

### Recording Consulting Income
```bash
pnpm dev income 10000 consulting "Website development project"
pnpm dev income 5000 services_sweden "Monthly retainer client ABC"
```

### Manual Journal Entry Examples

```bash
# Open nvim/vim to create a manual journal entry
# Menu option 3: Create Manual Journal Entry

# Example: Record a bank transfer
Date: 2025-01-15
Description: Transfer from savings to checking
Reference: TRF-001

Line 1:
  Account: 1930 - Checking Account
  Debit: 5000
  Description: Money transferred in

Line 2:
  Account: 1910 - Savings Account
  Credit: 5000
  Description: Money transferred out
```

### Journal Entry Management

```bash
# Menu option 4: Edit Draft Journal Entry
# - Lists all draft entries
# - Select entry to edit in your $EDITOR

# Menu option 5: Post Journal Entry  
# - Posts validated entries to ledger
# - Updates all account balances

# Menu option 6: Reverse Journal Entry
# - Creates automatic reversing entry
# - Maintains complete audit trail
```

### Monthly Reporting
```bash
# Generate all monthly reports
pnpm dev vat-report 2024 1
pnpm dev summary 2024 1
pnpm dev income-statement 2024-01-01 2024-01-31
```

## Troubleshooting

### Menu Selection Issues
If menu selections require double-clicking:
1. Use arrow keys to navigate instead of mouse
2. Ensure terminal supports readline properly
3. Try restarting the application

### VAT Calculation Issues
- Verify correct country code (SE for Sweden)
- Check expense category for proper VAT treatment
- EU sales require valid VAT registration

### Report Generation
- Ensure transactions exist for the selected period
- Verify date formats (YYYY-MM-DD)
- Check account balances are up to date

## Help

For additional help:
```bash
pnpm dev help
```

Or use option 14 in the interactive menu for detailed guidance.