use crate::account_number::AccountNumber;

/// Inclusive BAS account range.
pub type LineRange = (u16, u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RrLine {
    Nettoomsattning,
    ForandringLagerProdukter,
    AktiveratArbete,
    OvrigaRorelseintakter,
    RavarorFornodenheter,
    Handelsvaror,
    OvrigaExternaKostnader,
    Personalkostnader,
    AvNedskrivningar,
    NedskrivningOmsattningstillgangar,
    OvrigaRorelsekostnader,
    ResultatKoncern,
    ResultatIntressefortag,
    ResultatOvrigaAgarintressen,
    ResultatOvrigaFinansiella,
    OvrigaRanteintakter,
    NedskrivningFinansiella,
    Rantekostnader,
    ErhallnaKoncernbidrag,
    LamnadeKoncernbidrag,
    ForandringPeriodiseringsfond,
    ForandringOveravskrivningar,
    OvrigaBokslutsdispositioner,
    SkattAretsResultat,
    OvrigaSkatter,
}

use RrLine::*;

/// Resultaträkning posts with their BAS ranges (BFNAR 2016:10 punkt 4.4, BAS 2026 groups).
#[rustfmt::skip]
pub const RR_MAP: &[(RrLine, &str, &[LineRange])] = &[
    (Nettoomsattning, "Nettoomsättning", &[(3000, 3799)]),
    (ForandringLagerProdukter, "Förändring av lager av produkter i arbete, färdiga varor och pågående arbete för annans räkning", &[(4940, 4959), (4970, 4979)]),
    (AktiveratArbete, "Aktiverat arbete för egen räkning", &[(3800, 3899)]),
    (OvrigaRorelseintakter, "Övriga rörelseintäkter", &[(3900, 3999)]),
    (RavarorFornodenheter, "Råvaror och förnödenheter", &[(4300, 4899), (4900, 4939), (4990, 4999)]),
    (Handelsvaror, "Handelsvaror", &[(4000, 4299), (4960, 4969), (4980, 4989)]),
    (OvrigaExternaKostnader, "Övriga externa kostnader", &[(5000, 6999)]),
    (Personalkostnader, "Personalkostnader", &[(7000, 7699)]),
    (AvNedskrivningar, "Av- och nedskrivningar av materiella och immateriella anläggningstillgångar", &[(7700, 7739), (7760, 7789), (7800, 7899)]),
    (NedskrivningOmsattningstillgangar, "Nedskrivningar av omsättningstillgångar utöver normala nedskrivningar", &[(7740, 7759), (7790, 7799)]),
    (OvrigaRorelsekostnader, "Övriga rörelsekostnader", &[(7900, 7999)]),
    (ResultatKoncern, "Resultat från andelar i koncernföretag", &[(8000, 8069), (8090, 8099)]),
    (ResultatIntressefortag, "Resultat från andelar i intresseföretag och gemensamt styrda företag", &[(8100, 8112), (8114, 8117), (8119, 8122), (8124, 8132), (8134, 8169), (8190, 8199)]),
    (ResultatOvrigaAgarintressen, "Resultat från övriga företag som det finns ett ägarintresse i", &[(8113, 8113), (8118, 8118), (8123, 8123), (8133, 8133)]),
    (ResultatOvrigaFinansiella, "Resultat från övriga finansiella anläggningstillgångar", &[(8200, 8269), (8290, 8299)]),
    (OvrigaRanteintakter, "Övriga ränteintäkter och liknande resultatposter", &[(8300, 8369), (8390, 8399), (8500, 8799)]),
    (NedskrivningFinansiella, "Nedskrivningar av finansiella anläggningstillgångar och kortfristiga placeringar", &[(8070, 8089), (8170, 8189), (8270, 8289), (8370, 8389)]),
    (Rantekostnader, "Räntekostnader och liknande resultatposter", &[(8400, 8499)]),
    (ErhallnaKoncernbidrag, "Erhållna koncernbidrag", &[(8820, 8829)]),
    (LamnadeKoncernbidrag, "Lämnade koncernbidrag", &[(8830, 8839)]),
    (ForandringPeriodiseringsfond, "Förändring av periodiseringsfonder", &[(8810, 8819)]),
    (ForandringOveravskrivningar, "Förändring av överavskrivningar", &[(8850, 8859)]),
    (OvrigaBokslutsdispositioner, "Övriga bokslutsdispositioner", &[(8800, 8809), (8840, 8849), (8860, 8899)]),
    (SkattAretsResultat, "Skatt på årets resultat", &[(8900, 8979)]),
    (OvrigaSkatter, "Övriga skatter", &[(8980, 8989)]),
];

/// The year booking accounts, skipped because årets resultat is computed from the other result accounts.
pub const CLOSING_RANGE: LineRange = (8990, 8999);

pub fn in_ranges(account: AccountNumber, ranges: &[LineRange]) -> bool {
    let n = account.get();
    ranges.iter().any(|&(from, to)| from <= n && n <= to)
}

pub fn is_closing_account(account: AccountNumber) -> bool {
    in_ranges(account, &[CLOSING_RANGE])
}

pub fn rr_line_for(account: AccountNumber) -> Option<RrLine> {
    RR_MAP
        .iter()
        .find(|(_, _, ranges)| in_ranges(account, ranges))
        .map(|(line, _, _)| *line)
}

impl RrLine {
    pub fn label(self) -> &'static str {
        RR_MAP
            .iter()
            .find(|(line, _, _)| *line == self)
            .map_or("", |(_, label, _)| label)
    }
}
