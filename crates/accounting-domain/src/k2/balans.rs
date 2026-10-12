use super::br_line::{BrGroup, BrGroup::*, BrLine};
use super::br_map::BR_MAP;
use super::builder::{column, Builder};
use super::equity::br_equity_sums;
use super::model::{Column, Statement};
use super::sums::{BrInput, BrSums};
use accounting_core::{AccountingError, AccountingResult};

/// Rubrik and Summa labels of every group that has its own heading.
const GROUP_LABELS: [(BrGroup, &str, &str); 13] = [
    (
        Immateriella,
        "Immateriella anläggningstillgångar",
        "Summa immateriella anläggningstillgångar",
    ),
    (
        Materiella,
        "Materiella anläggningstillgångar",
        "Summa materiella anläggningstillgångar",
    ),
    (
        FinansiellaAnlaggning,
        "Finansiella anläggningstillgångar",
        "Summa finansiella anläggningstillgångar",
    ),
    (Varulager, "Varulager m.m.", "Summa varulager m.m."),
    (
        KortfristigaFordringar,
        "Kortfristiga fordringar",
        "Summa kortfristiga fordringar",
    ),
    (
        KortfristigaPlaceringar,
        "Kortfristiga placeringar",
        "Summa kortfristiga placeringar",
    ),
    (KassaOchBank, "Kassa och bank", "Summa kassa och bank"),
    (
        BundetEgetKapital,
        "Bundet eget kapital",
        "Summa bundet eget kapital",
    ),
    (
        FrittEgetKapital,
        "Fritt eget kapital",
        "Summa fritt eget kapital",
    ),
    (
        ObeskattadeReserver,
        "Obeskattade reserver",
        "Summa obeskattade reserver",
    ),
    (Avsattningar, "Avsättningar", "Summa avsättningar"),
    (
        LangfristigaSkulder,
        "Långfristiga skulder",
        "Summa långfristiga skulder",
    ),
    (
        KortfristigaSkulder,
        "Kortfristiga skulder",
        "Summa kortfristiga skulder",
    ),
];

type Col<'a> = &'a dyn Fn(BrLine) -> Column;

fn posts_of(group: BrGroup, col: Col<'_>) -> Vec<(&'static str, Option<u8>, Column)> {
    BR_MAP
        .iter()
        .filter(|(_, _, g, _)| *g == group)
        .map(|(line, label, _, _)| (*label, None, col(*line)))
        .collect()
}

fn br_group(b: &mut Builder, group: BrGroup, col: Col<'_>) -> Column {
    let body = |b: &mut Builder| b.posts(posts_of(group, col));
    match GROUP_LABELS.iter().find(|(g, _, _)| *g == group) {
        Some((_, heading, sum)) => b.group(heading, Some(sum), body),
        None => body(b),
    }
}

fn br_groups(b: &mut Builder, groups: &[BrGroup], col: Col<'_>) -> Column {
    let mut total = b.zero;
    for &group in groups {
        total = total + br_group(b, group, col);
    }
    total
}

fn tillgangar(b: &mut Builder, col: Col<'_>) -> Column {
    b.heading("TILLGÅNGAR");
    let tecknat = br_group(b, TecknatEjInbetalt, col);
    let anl = [Immateriella, Materiella, FinansiellaAnlaggning];
    let anlaggning = b.group(
        "Anläggningstillgångar",
        Some("Summa anläggningstillgångar"),
        |b| br_groups(b, &anl, col),
    );
    let oms = [
        Varulager,
        KortfristigaFordringar,
        KortfristigaPlaceringar,
        KassaOchBank,
    ];
    let omsattning = b.group(
        "Omsättningstillgångar",
        Some("Summa omsättningstillgångar"),
        |b| br_groups(b, &oms, col),
    );
    b.sum("SUMMA TILLGÅNGAR", tecknat + anlaggning + omsattning)
}

fn eget_kapital_och_skulder(b: &mut Builder, col: Col<'_>) -> Column {
    b.heading("EGET KAPITAL OCH SKULDER");
    let ek = [BundetEgetKapital, FrittEgetKapital];
    let eget = b.group("Eget kapital", Some("Summa eget kapital"), |b| {
        br_groups(b, &ek, col)
    });
    let rest = [
        ObeskattadeReserver,
        Avsattningar,
        LangfristigaSkulder,
        KortfristigaSkulder,
    ];
    let rest = br_groups(b, &rest, col);
    b.sum("SUMMA EGET KAPITAL OCH SKULDER", eget + rest)
}

/// The balansräkning (punkt 4.7, 4.10-4.12); errors when the two totals differ in any column.
pub fn balansrakning_k2(
    current: BrInput<'_>,
    previous: Option<BrInput<'_>>,
) -> AccountingResult<Statement> {
    let cur = br_equity_sums(&current)?;
    let prev: Option<BrSums> = previous.as_ref().map(br_equity_sums).transpose()?;
    let col = |line: BrLine| column(&cur, prev.as_ref(), &line);
    let mut b = Builder::new(prev.is_some());
    let assets = tillgangar(&mut b, &col);
    let funding = eget_kapital_och_skulder(&mut b, &col);
    if assets != funding {
        return Err(AccountingError::InvalidInput {
            message: format!(
                "balansräkningen balanserar inte: tillgångar {} mot eget kapital och skulder {}",
                assets.current, funding.current
            ),
        });
    }
    Ok(b.finish())
}
