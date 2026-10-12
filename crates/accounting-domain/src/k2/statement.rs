use super::builder::{column, Builder, Posts};
use super::mapping::RrLine::{self, *};
use super::model::{Column, Statement};
use super::sums::rr_sums;
use super::AmountMap;
use crate::money::Amount;
use accounting_core::AccountingResult;

pub use super::balans::balansrakning_k2;

const NOTE_MEDELANTAL_ANSTALLDA: u8 = 2;

const INTAKTER: [RrLine; 4] = [
    Nettoomsattning,
    ForandringLagerProdukter,
    AktiveratArbete,
    OvrigaRorelseintakter,
];
const KOSTNADER: [RrLine; 7] = [
    RavarorFornodenheter,
    Handelsvaror,
    OvrigaExternaKostnader,
    Personalkostnader,
    AvNedskrivningar,
    NedskrivningOmsattningstillgangar,
    OvrigaRorelsekostnader,
];
const FINANSIELLA: [RrLine; 7] = [
    ResultatKoncern,
    ResultatIntressefortag,
    ResultatOvrigaAgarintressen,
    ResultatOvrigaFinansiella,
    OvrigaRanteintakter,
    NedskrivningFinansiella,
    Rantekostnader,
];
const DISPOSITIONER: [RrLine; 5] = [
    ErhallnaKoncernbidrag,
    LamnadeKoncernbidrag,
    ForandringPeriodiseringsfond,
    ForandringOveravskrivningar,
    OvrigaBokslutsdispositioner,
];
const SKATTER: [RrLine; 2] = [SkattAretsResultat, OvrigaSkatter];

fn rr_posts(lines: &[RrLine], col: &impl Fn(RrLine) -> Column) -> Posts {
    lines
        .iter()
        .map(|&line| {
            let note = (line == Personalkostnader).then_some(NOTE_MEDELANTAL_ANSTALLDA);
            (line.label(), note, col(line))
        })
        .collect()
}

fn section(
    b: &mut Builder,
    heading: &'static str,
    sum: Option<&'static str>,
    lines: &[RrLine],
    col: &impl Fn(RrLine) -> Column,
) -> Column {
    b.group(heading, sum, |b| b.posts(rr_posts(lines, col)))
}

/// The resultaträkning (punkt 4.4) and its current-year Årets resultat.
pub fn resultatrakning_k2(
    movement: &AmountMap,
    previous: Option<&AmountMap>,
) -> AccountingResult<(Statement, Amount)> {
    let cur = rr_sums(movement)?;
    let prev = previous.map(rr_sums).transpose()?;
    let col = |line: RrLine| column(&cur, prev.as_ref(), &line);
    let mut b = Builder::new(prev.is_some());
    let head = "Rörelseintäkter, lagerförändringar m.m.";
    let sum = Some("Summa rörelseintäkter, lagerförändringar m.m.");
    let intakter = section(&mut b, head, sum, &INTAKTER, &col);
    let sum = Some("Summa rörelsekostnader");
    let kostnader = section(&mut b, "Rörelsekostnader", sum, &KOSTNADER, &col);
    let rorelse = b.sum("Rörelseresultat", intakter + kostnader);
    let sum = Some("Summa finansiella poster");
    let fin = section(&mut b, "Finansiella poster", sum, &FINANSIELLA, &col);
    let efter = b.sum("Resultat efter finansiella poster", rorelse + fin);
    let sum = Some("Summa bokslutsdispositioner");
    let disp = section(&mut b, "Bokslutsdispositioner", sum, &DISPOSITIONER, &col);
    let fore_skatt = b.sum("Resultat före skatt", efter + disp);
    let skatter = section(&mut b, "Skatter", None, &SKATTER, &col);
    let arets = b.sum("Årets resultat", fore_skatt + skatter);
    Ok((b.finish(), arets.current))
}
