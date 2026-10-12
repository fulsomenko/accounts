use super::AccountingContext;
use accounting_backend::PostedFilter;
use accounting_core::{AccountingError, AccountingResult};
use accounting_domain::k2::{build_k2, K2Document, K2Input};
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::LedgerView;
use accounting_domain::settings::CompanySettings;
use accounting_domain::sru::{
    ink2_values, ink2r_values, ink2s_values, write_blanketter, write_info, Blankett, BlankettKind,
    BlankettPeriod, FieldTable, FieldValues, InfoSru, Ink2sAdjustments, Ink2sAnswers, RangeTable,
    SruSender,
};
use accounting_domain::{AccountNumber, Amount, FiscalYearId};
use chrono::NaiveDateTime;
use std::collections::BTreeMap;

type AmountMap = BTreeMap<AccountNumber, Amount>;

/// Inputs for an INK2 export that the books do not hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ink2Request {
    pub sender_postnr: String,
    pub sender_postort: String,
    pub sender_adress: Option<String>,
    pub answers: Ink2sAnswers,
    pub adjustments: Ink2sAdjustments,
}

/// The two Skatteverket filöverföring files, ISO-8859-1 with CRLF records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SruFiles {
    pub info: Vec<u8>,
    pub blanketter: Vec<u8>,
}

impl AccountingContext {
    pub(crate) async fn export_ink2_impl(
        &self,
        year: FiscalYearId,
        req: Ink2Request,
    ) -> AccountingResult<SruFiles> {
        let fy = self.year_by_id(year).await?;
        if fy.is_open() {
            return Err(AccountingError::InvalidInput {
                message: "INK2 requires a closed fiscal year; run `bokslut close` first".into(),
            });
        }
        let settings = self.load_settings().await?;
        let (balances, movement) = self.ink2_balances(&fy).await?;
        let values = ink2_field_values(&balances, &movement, &fy, &req)?;
        let created = self.clock.now().with_timezone(&chrono::Local).naive_local();
        let blocks = blocks(&settings, &fy, created, values);
        let info = InfoSru {
            created,
            program: format!("accounting {}", env!("CARGO_PKG_VERSION")),
            sender: sender(&settings, &req),
        };
        Ok(SruFiles {
            info: write_info(&info)?,
            blanketter: write_blanketter(&blocks)?,
        })
    }

    pub(crate) async fn k2_document_impl(
        &self,
        year: FiscalYearId,
        input: K2Input,
    ) -> AccountingResult<K2Document> {
        let settings = self.load_settings().await?;
        let years = self.backend.list_fiscal_years().await?;
        let vouchers = self.backend.list_posted(&PostedFilter::default()).await?;
        build_k2(
            &settings.name,
            &settings.org_number,
            &years,
            year,
            &vouchers,
            input,
        )
    }

    async fn ink2_balances(&self, fy: &FiscalYear) -> AccountingResult<(AmountMap, AmountMap)> {
        let vouchers = self.posted_through(fy.end()).await?;
        let chart = self.backend.list_accounts().await?;
        let years = self.backend.list_fiscal_years().await?;
        let view = LedgerView::new(&vouchers, &chart, &years);
        let all = view.account_balances(fy.end())?;
        Ok(all
            .iter()
            .partition(|(number, _)| number.class().is_balance_account()))
    }
}

struct Ink2Values {
    ink2: FieldValues,
    ink2r: FieldValues,
    ink2s: FieldValues,
}

fn ink2_field_values(
    balances: &AmountMap,
    movement: &AmountMap,
    fy: &FiscalYear,
    req: &Ink2Request,
) -> AccountingResult<Ink2Values> {
    let ranges = RangeTable::ink2()?;
    let ink2r = ink2r_values(&FieldTable::ink2r()?, &ranges, balances, movement, fy)?;
    let ink2s = ink2s_values(
        &FieldTable::ink2s()?,
        &ink2r,
        req.answers,
        &req.adjustments,
        fy,
    )?;
    Ok(Ink2Values {
        ink2: ink2_values(&ink2s, fy),
        ink2r,
        ink2s,
    })
}

fn blocks(
    settings: &CompanySettings,
    fy: &FiscalYear,
    created: NaiveDateTime,
    values: Ink2Values,
) -> Vec<Blankett> {
    let block = |kind, values| Blankett {
        kind,
        period: BlankettPeriod::from_year_end(fy.end()),
        org_number: settings.org_number.clone(),
        name: settings.name.clone(),
        created,
        values,
    };
    vec![
        block(BlankettKind::Ink2, values.ink2),
        block(BlankettKind::Ink2R, values.ink2r),
        block(BlankettKind::Ink2S, values.ink2s),
    ]
}

fn sender(settings: &CompanySettings, req: &Ink2Request) -> SruSender {
    SruSender {
        org_number: settings.org_number.clone(),
        name: settings.name.clone(),
        postnr: req.sender_postnr.clone(),
        postort: req.sender_postort.clone(),
        adress: req.sender_adress.clone(),
        kontakt: None,
        email: None,
        telefon: None,
    }
}
