use crate::output;
use accounting_domain::reports::Balances;
use accounting_domain::{AccountNumber, MomsRuta, SruCode};
use accounting_service::{AccountFilter, AccountingContext, AccountingOperations, NewAccount};
use anyhow::{Context, Result};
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

async fn balances_now(ctx: &AccountingContext) -> Result<Option<Balances>> {
    match ctx.balance_date().await? {
        Some(date) => Ok(Some(ctx.account_balances(date).await?)),
        None => Ok(None),
    }
}

pub async fn handle(cmd: AccountCommands, ctx: &AccountingContext) -> Result<()> {
    match cmd {
        AccountCommands::List { all } => list(ctx, all).await,
        AccountCommands::Show { number } => show(ctx, number).await,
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
            create(ctx, input, vat_box, account_type).await
        }
        AccountCommands::Deactivate { number } => deactivate(ctx, number).await,
    }
}

async fn list(ctx: &AccountingContext, all: bool) -> Result<()> {
    let filter = if all {
        AccountFilter::All
    } else {
        AccountFilter::Active
    };
    let accounts = ctx.list_accounts(filter).await?;
    output::print_accounts(&accounts, balances_now(ctx).await?.as_ref());
    Ok(())
}

async fn show(ctx: &AccountingContext, number: AccountNumber) -> Result<()> {
    let account = ctx.get_account(number).await?;
    output::print_account(&account, balances_now(ctx).await?.as_ref());
    Ok(())
}

async fn deactivate(ctx: &AccountingContext, number: AccountNumber) -> Result<()> {
    let (account, _) = ctx.deactivate_account(number).await?;
    println!("Deactivated: {} - {}", account.number, account.name);
    Ok(())
}

async fn create(
    ctx: &AccountingContext,
    mut input: NewAccount,
    vat_box: Option<u8>,
    account_type: Option<String>,
) -> Result<()> {
    if account_type.is_some() {
        eprintln!(
            "warning: --account-type is ignored; the class is derived from the account number"
        );
    }
    if let Some(code) = vat_box {
        input.vat_box = Some(MomsRuta::try_from(code).context("Invalid --vat-box")?);
    }
    let (account, _) = ctx.create_account(input).await?;
    println!("Created: {} - {}", account.number, account.name);
    Ok(())
}
