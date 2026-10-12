use crate::error::{CliError, CliResult};
use crate::output::{self, balance_of};
use crate::output_dto::AccountRow;
use crate::render::{emit_stdout, OutputFormat, Rendered};
use accounting_api::AccountDto;
use accounting_domain::chart::Account;
use accounting_domain::reports::Balances;
use accounting_domain::{AccountNumber, MomsRuta, SruCode};
use accounting_service::{AccountFilter, AccountingContext, AccountingOperations, NewAccount};
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum AccountCommands {
    /// List accounts with balances
    List {
        /// Include inactive accounts
        #[arg(long)]
        all: bool,
    },
    /// Show one account and its balance
    Show { number: AccountNumber },
    /// Create an account (the class is derived from the number)
    Create {
        number: AccountNumber,
        name: String,
        /// SRU code
        #[arg(long)]
        sru: Option<SruCode>,
        /// Momsdeklaration box, two digits (e.g. 48); default: the BAS default for the number
        #[arg(long)]
        vat_box: Option<u8>,
        /// Ignored (the class is derived from the number); kept for legacy scripts
        #[arg(short = 't', long = "account-type", hide = true)]
        account_type: Option<String>,
    },
    /// Deactivate an account (hidden from `list`, rejected when posting)
    Deactivate { number: AccountNumber },
}

async fn balances_now(ctx: &AccountingContext) -> CliResult<Option<Balances>> {
    match ctx.balance_date().await? {
        Some(date) => Ok(Some(ctx.account_balances(date).await?)),
        None => Ok(None),
    }
}

fn row(account: &Account, balances: Option<&Balances>) -> AccountRow {
    AccountRow {
        account: AccountDto::from(account),
        balance: balance_of(account, balances).to_string(),
    }
}

pub async fn handle(
    cmd: AccountCommands,
    ctx: &AccountingContext,
    fmt: OutputFormat,
) -> CliResult<()> {
    match cmd {
        AccountCommands::List { all } => list(ctx, all, fmt).await,
        AccountCommands::Show { number } => show(ctx, number, fmt).await,
        AccountCommands::Create {
            number,
            name,
            sru,
            vat_box,
            account_type,
        } => {
            let input = NewAccount {
                number,
                name,
                sru_code: sru,
                vat_box: None,
            };
            create(ctx, input, vat_box, account_type, fmt).await
        }
        AccountCommands::Deactivate { number } => deactivate(ctx, number, fmt).await,
    }
}

async fn list(ctx: &AccountingContext, all: bool, fmt: OutputFormat) -> CliResult<()> {
    let filter = if all {
        AccountFilter::All
    } else {
        AccountFilter::Active
    };
    let accounts = ctx.list_accounts(filter).await?;
    let balances = balances_now(ctx).await?;
    let rows: Vec<AccountRow> = accounts.iter().map(|a| row(a, balances.as_ref())).collect();
    let out = Rendered::new((accounts, balances), rows, |out, (accounts, balances)| {
        output::print_accounts(out, accounts, balances.as_ref())
    });
    emit_stdout(fmt, &out)
}

async fn show(ctx: &AccountingContext, number: AccountNumber, fmt: OutputFormat) -> CliResult<()> {
    let account = ctx.get_account(number).await?;
    let balances = balances_now(ctx).await?;
    let dto = row(&account, balances.as_ref());
    let out = Rendered::new((account, balances), dto, |out, (account, balances)| {
        output::print_account(out, account, balances.as_ref())
    });
    emit_stdout(fmt, &out)
}

async fn deactivate(
    ctx: &AccountingContext,
    number: AccountNumber,
    fmt: OutputFormat,
) -> CliResult<()> {
    let (account, _) = ctx.deactivate_account(number).await?;
    let text = format!("Deactivated: {} - {}", account.number, account.name);
    emit_stdout(fmt, &Rendered::line(AccountDto::from(&account), text))
}

async fn create(
    ctx: &AccountingContext,
    mut input: NewAccount,
    vat_box: Option<u8>,
    account_type: Option<String>,
    fmt: OutputFormat,
) -> CliResult<()> {
    if account_type.is_some() {
        eprintln!(
            "warning: --account-type is ignored; the class is derived from the account number"
        );
    }
    if let Some(code) = vat_box {
        input.vat_box = Some(
            MomsRuta::try_from(code)
                .map_err(|e| CliError::invalid_input(format!("Invalid --vat-box: {e}")))?,
        );
    }
    let (account, _) = ctx.create_account(input).await?;
    let text = format!("Created: {} - {}", account.number, account.name);
    emit_stdout(fmt, &Rendered::line(AccountDto::from(&account), text))
}
