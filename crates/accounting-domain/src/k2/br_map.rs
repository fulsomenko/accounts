use super::br_line::{BrGroup as G, BrLine, BrLine::*};
use super::mapping::{in_ranges, LineRange};
use crate::account_number::AccountNumber;

/// Balansräkning posts with their BAS ranges (BFNAR 2016:10 punkt 4.7 as amended by BFNAR 2025:2, 4.10-4.12).
#[rustfmt::skip]
pub const BR_MAP: &[(BrLine, &str, G, &[LineRange])] = &[
    (TecknatEjInbetalt, "Tecknat men ej inbetalt kapital", G::TecknatEjInbetalt, &[(1690, 1699)]),
    (ImmKoncessioner, "Koncessioner, patent, licenser, varumärken samt liknande rättigheter", G::Immateriella, &[(1000, 1059)]),
    (ImmHyresratter, "Hyresrätter och liknande rättigheter", G::Immateriella, &[(1060, 1069)]),
    (ImmGoodwill, "Goodwill", G::Immateriella, &[(1070, 1079)]),
    (ImmOvriga, "Övriga immateriella anläggningstillgångar", G::Immateriella, &[(1090, 1099)]),
    (ImmPagaende, "Pågående förbättringar och förskott avseende immateriella anläggningstillgångar", G::Immateriella, &[(1080, 1089)]),
    (MatByggnader, "Byggnader och mark", G::Materiella, &[(1100, 1119), (1130, 1179), (1190, 1199)]),
    (MatMaskiner, "Maskiner och andra tekniska anläggningar", G::Materiella, &[(1200, 1219), (1230, 1249)]),
    (MatInventarier, "Inventarier, verktyg och installationer", G::Materiella, &[(1220, 1229), (1250, 1279)]),
    (MatForbattring, "Förbättringsutgifter på annans fastighet", G::Materiella, &[(1120, 1129)]),
    (MatOvriga, "Övriga materiella anläggningstillgångar", G::Materiella, &[(1290, 1299)]),
    (MatPagaende, "Pågående nyanläggningar och förskott avseende materiella anläggningstillgångar", G::Materiella, &[(1180, 1189), (1280, 1289)]),
    (FinAndelarKoncern, "Andelar i koncernföretag", G::FinansiellaAnlaggning, &[(1310, 1319)]),
    (FinFordringarKoncern, "Fordringar hos koncernföretag", G::FinansiellaAnlaggning, &[(1320, 1329)]),
    (FinAndelarIntresse, "Andelar i intresseföretag och gemensamt styrda företag", G::FinansiellaAnlaggning, &[(1330, 1335), (1338, 1339)]),
    (FinFordringarIntresse, "Fordringar hos intresseföretag och gemensamt styrda företag", G::FinansiellaAnlaggning, &[(1340, 1345), (1348, 1349)]),
    (FinAgarintressen, "Ägarintressen i övriga företag", G::FinansiellaAnlaggning, &[(1336, 1337)]),
    (FinFordringarAgarintresse, "Fordringar hos övriga företag som det finns ett ägarintresse i", G::FinansiellaAnlaggning, &[(1346, 1347)]),
    (FinVardepapper, "Andra långfristiga värdepappersinnehav", G::FinansiellaAnlaggning, &[(1350, 1359)]),
    (FinLanDelagare, "Lån till delägare eller närstående", G::FinansiellaAnlaggning, &[(1360, 1369)]),
    (FinAndraFordringar, "Andra långfristiga fordringar", G::FinansiellaAnlaggning, &[(1370, 1399)]),
    (VarRavaror, "Råvaror och förnödenheter", G::Varulager, &[(1400, 1439)]),
    (VarUnderTillverkning, "Varor under tillverkning", G::Varulager, &[(1440, 1449)]),
    (VarFardiga, "Färdiga varor", G::Varulager, &[(1450, 1459)]),
    (VarHandelsvaror, "Handelsvaror", G::Varulager, &[(1460, 1469)]),
    (VarOvriga, "Övriga lagertillgångar", G::Varulager, &[(1490, 1499)]),
    (VarPagaendeArbete, "Pågående arbete för annans räkning", G::Varulager, &[(1470, 1479)]),
    (VarForskott, "Förskott till leverantörer", G::Varulager, &[(1480, 1489)]),
    (KfKundfordringar, "Kundfordringar", G::KortfristigaFordringar, &[(1500, 1559), (1580, 1599)]),
    (KfKoncern, "Fordringar hos koncernföretag", G::KortfristigaFordringar, &[(1560, 1569), (1660, 1669)]),
    (KfIntresse, "Fordringar hos intresseföretag och gemensamt styrda företag", G::KortfristigaFordringar, &[(1570, 1572), (1574, 1579), (1670, 1672), (1674, 1679)]),
    (KfAgarintresse, "Fordringar hos övriga företag som det finns ett ägarintresse i", G::KortfristigaFordringar, &[(1573, 1573), (1673, 1673)]),
    (KfOvriga, "Övriga fordringar", G::KortfristigaFordringar, &[(1600, 1619), (1630, 1659), (1680, 1689)]),
    (KfUpparbetad, "Upparbetad men ej fakturerad intäkt", G::KortfristigaFordringar, &[(1620, 1629)]),
    (KfForutbetalda, "Förutbetalda kostnader och upplupna intäkter", G::KortfristigaFordringar, &[(1700, 1799)]),
    (KpAndelarKoncern, "Andelar i koncernföretag", G::KortfristigaPlaceringar, &[(1860, 1869)]),
    (KpOvriga, "Övriga kortfristiga placeringar", G::KortfristigaPlaceringar, &[(1800, 1859), (1870, 1899)]),
    (KassaBank, "Kassa och bank", G::KassaOchBank, &[(1900, 1989)]),
    (Redovisningsmedel, "Redovisningsmedel", G::KassaOchBank, &[(1990, 1999)]),
    (Aktiekapital, "Aktiekapital", G::BundetEgetKapital, &[(2081, 2081)]),
    (EjRegistreratAktiekapital, "Ej registrerat aktiekapital", G::BundetEgetKapital, &[(2082, 2082)]),
    (BundenOverkursfond, "Bunden överkursfond", G::BundetEgetKapital, &[(2087, 2087)]),
    (Uppskrivningsfond, "Uppskrivningsfond", G::BundetEgetKapital, &[(2085, 2085)]),
    (Reservfond, "Reservfond", G::BundetEgetKapital, &[(2086, 2086)]),
    (FriOverkursfond, "Fri överkursfond", G::FrittEgetKapital, &[(2097, 2097)]),
    (BalanseratResultat, "Balanserat resultat", G::FrittEgetKapital, &[(2090, 2096), (2098, 2099)]),
    (AretsResultat, "Årets resultat", G::FrittEgetKapital, &[]),
    (Periodiseringsfonder, "Periodiseringsfonder", G::ObeskattadeReserver, &[(2110, 2149)]),
    (AckumuleradeOveravskrivningar, "Ackumulerade överavskrivningar", G::ObeskattadeReserver, &[(2150, 2159)]),
    (OvrigaObeskattade, "Övriga obeskattade reserver", G::ObeskattadeReserver, &[(2160, 2199)]),
    (AvsPensionerLag, "Avsättningar för pensioner och liknande förpliktelser enligt lagen (1967:531) om tryggande av pensionsutfästelse m.m.", G::Avsattningar, &[(2210, 2219)]),
    (AvsOvrigaPensioner, "Övriga avsättningar för pensioner och liknande förpliktelser", G::Avsattningar, &[(2230, 2239)]),
    (OvrigaAvsattningar, "Övriga avsättningar", G::Avsattningar, &[(2220, 2229), (2240, 2299)]),
    (LfObligationslan, "Obligationslån", G::LangfristigaSkulder, &[(2300, 2329)]),
    (LfKontokredit, "Kontokredit", G::LangfristigaSkulder, &[(2330, 2339)]),
    (LfKreditinstitut, "Övriga skulder till kreditinstitut", G::LangfristigaSkulder, &[(2340, 2359)]),
    (LfKoncern, "Skulder till koncernföretag", G::LangfristigaSkulder, &[(2360, 2369)]),
    (LfIntresse, "Skulder till intresseföretag och gemensamt styrda företag", G::LangfristigaSkulder, &[(2370, 2372), (2374, 2379)]),
    (LfAgarintresse, "Skulder till övriga företag som det finns ett ägarintresse i", G::LangfristigaSkulder, &[(2373, 2373)]),
    (LfOvriga, "Övriga skulder", G::LangfristigaSkulder, &[(2380, 2399)]),
    (KsKontokredit, "Kontokredit", G::KortfristigaSkulder, &[(2480, 2489)]),
    (KsKreditinstitut, "Övriga skulder till kreditinstitut", G::KortfristigaSkulder, &[(2400, 2419)]),
    (KsForskottKunder, "Förskott från kunder", G::KortfristigaSkulder, &[(2420, 2429)]),
    (KsPagaendeArbete, "Pågående arbete för annans räkning", G::KortfristigaSkulder, &[(2430, 2439)]),
    (KsFaktureradEjUpparbetad, "Fakturerad men ej upparbetad intäkt", G::KortfristigaSkulder, &[(2450, 2459)]),
    (KsLeverantorer, "Leverantörsskulder", G::KortfristigaSkulder, &[(2440, 2449)]),
    (KsVaxel, "Växelskulder", G::KortfristigaSkulder, &[(2492, 2492)]),
    (KsKoncern, "Skulder till koncernföretag", G::KortfristigaSkulder, &[(2460, 2469), (2860, 2869)]),
    (KsIntresse, "Skulder till intresseföretag och gemensamt styrda företag", G::KortfristigaSkulder, &[(2470, 2472), (2474, 2479), (2870, 2872), (2874, 2879)]),
    (KsAgarintresse, "Skulder till övriga företag som det finns ett ägarintresse i", G::KortfristigaSkulder, &[(2473, 2473), (2873, 2873)]),
    (KsSkatteskulder, "Skatteskulder", G::KortfristigaSkulder, &[(2500, 2599)]),
    (KsOvriga, "Övriga skulder", G::KortfristigaSkulder, &[(2490, 2491), (2493, 2499), (2600, 2859), (2880, 2899)]),
    (KsUpplupna, "Upplupna kostnader och förutbetalda intäkter", G::KortfristigaSkulder, &[(2900, 2999)]),
];

pub fn br_line_for(account: AccountNumber) -> Option<BrLine> {
    BR_MAP
        .iter()
        .find(|(_, _, _, ranges)| in_ranges(account, ranges))
        .map(|(line, _, _, _)| *line)
}

impl BrLine {
    pub fn label(self) -> &'static str {
        BR_MAP
            .iter()
            .find(|(line, _, _, _)| *line == self)
            .map_or("", |(_, label, _, _)| label)
    }

    pub fn group(self) -> G {
        BR_MAP
            .iter()
            .find(|(line, _, _, _)| *line == self)
            .map_or(G::KortfristigaSkulder, |(_, _, group, _)| *group)
    }
}
