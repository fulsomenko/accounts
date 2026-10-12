# Systemdokumentation

Beskrivning av bokföringssystemets organisation och uppbyggnad enligt bokföringslagen (1999:1078) 5 kap 11 § och Bokföringsnämndens allmänna råd BFNAR 2013:2 kapitel 9.

| Uppgift | Värde |
|---|---|
| Företag | Företagsnamnet i bokföringens inställningar (`accounting settings show`) |
| Organisationsnummer | Organisationsnumret i bokföringens inställningar (`accounting settings show`) |
| Dokumentets version | 1.0 |
| Gäller från | 2026-10-12 |
| Ansvarig | Max Blomstervall, ansvarig och enda användare |
| Beskrivet system | Detta repository, git rev `8d7cb6d` (workspace-version 0.1.0) |

Systemet har automatkonteringar (momsredovisning, bokslutsverifikationer, storno, periodiserings- och avskrivningsgeneratorer). Det är därför inte ett enkelt bokföringssystem enligt punkt 9.5, och hela systemdokumentationen enligt punkt 9.2 gäller. Varje avsnitt anger vilken punkt det uppfyller.

## 1. Översikt

*Grund: BFL 5 kap 11 §, punkt 9.1.*

Bokföringssystemet är programmet i detta repository: ett dubbelt bokföringssystem för ett svenskt aktiebolag, skrivet i Rust. Det består av fyra program som alla arbetar mot samma lagringslager:

- `accounting` (kommandorad), `accounting-tui` (terminalgränssnitt), `accounting-mcp` (MCP-server för AI-assistent) och `accounting-server` (HTTP-server).

Systemgräns. Alla bokföringsposter skapas inuti systemet, och endast genom en väg: `post_voucher` (se avsnitt 9). Utanför systemet ligger banken, kvitton och andra underlag (verifikationerna refererar till dem, de lagras inte här), Skatteverkets e-tjänster (momsdeklaration och inkomstdeklaration lämnas manuellt med filer eller utskrifter från systemet) och Bolagsverkets e-tjänst (årsredovisningen lämnas manuellt).

Systemet används av en person. Data ligger i en SQLite-fil per företag (se avsnitt 5). Programmen binder som standard bara till `127.0.0.1`.

## 2. Kontoplan

*Grund: punkt 9.2 a, punkt 9.3.*

Kontoplanen är BAS 2026. Källfilen är `crates/accounting-domain/data/bas2026.csv` (kolumnerna `number;name;sru`). Filens ursprung är dokumenterat i `crates/accounting-domain/data/bas2026.source.txt`: nedladdnings-URL, sha256, hämtdatum, vilken källa SRU-koderna hämtats från och hur dubbletter i källan lösts. Kontoplanen läggs in i databasen av `accounting init` (händelsen `chart_seeded`). Därefter är tabellen `accounts` kontoplanen: konton som företaget lägger till (`accounting account create`) och konton som avaktiveras (`accounting account deactivate`) syns bara där, och varje sådan ändring är en händelse i behandlingshistoriken.

Den fullständiga aktuella kontoplanen skrivs ut med:

```
accounting account list --all
accounting account list --all --json
```

Den utskrivna kontoplanen arkiveras vid varje bokslut (avsnitt 5).

## 3. Kontoanvändning och sammanställning

*Grund: punkt 9.2 b.*

Kontoklassen härleds alltid ur kontonumret och lagras aldrig (`AccountClass::of`, `crates/accounting-domain/src/account_number.rs`). Konton är giltiga i intervallet 1000 till 8999. Balanskonton är klass 1 och 2, resultatkonton klass 3 till 8. Balanskonton ackumuleras över alla räkenskapsår, resultatkonton räknas per räkenskapsår. Årets resultat flyttas till eget kapital av bokslutsverifikationen (avsnitt 8).

Teckenregel. Internt är varje saldo debet minus kredit. I alla rapporter och användargränssnitt visas varje konto utom tillgångskonton (klass 1) med omvänt tecken, så att kreditsaldo visas positivt och ett kostnadskonto med debetsaldo visas negativt (`reports::presented`, `crates/accounting-domain/src/reports/`). Saldobalansen visar saldon med internt tecken.

Sammanställningar. Källan för varje tabell anges här i stället för att kopieras, så att dokumentet inte kan avvika från koden:

| Sammanställning | Var den finns | Ägs av |
|---|---|---|
| Resultaträkning och balansräkning (rapportprojektioner) | `crates/accounting-domain/src/reports/` | rapportkort D6 |
| K2 uppställningsform (poster och kontointervall) | `crates/accounting-domain/src/k2/mapping.rs` (resultaträkning) och `k2/br_map.rs` (balansräkning) | kort X6 |
| SRU-koder per konto och INK2R/INK2S | `Account.sru_code`, intervalltabellen `crates/accounting-domain/data/bas2026_ink2.csv` och fälttabellerna `ink2r_fields.csv` och `ink2s_fields.csv`; fälttabellernas utgåva (`2026P4`) står på första raden i filerna | kort X5 |
| Momsrutor | `Account.vat_box` för momskonton, radens `vat_code` för beskattningsunderlag (`crates/accounting-domain/src/moms/`) | kort D7 |

## 4. Samlingsplan

*Grund: punkt 9.2 c, punkt 9.4.*

Samlingsplanen visar bokföringssystemets delar och sambanden mellan dem. Varje lager beror bara på lager under sig:

```
accounting-core            felvärden och typalias
accounting-domain          ren logik: belopp, konton, verifikationer, rapporter, moms, bokslut, SIE, SRU, K2
accounting-api             DTO:er och felkoder för HTTP
accounting-backend         lagringsporten (AccountingBackend) och registret över adaptrar
accounting-backend-memory  adapter i minnet och den delade kontraktstestsviten
accounting-backend-sqlite  adapter mot SQLite
accounting-backend-http    adapter som talar med accounting-server
accounting-service         AccountingContext och AccountingOperations
accounting-server          HTTP-server
accounting-cli / accounting-tui / accounting-mcp
```

Vad varje del gör med bokföringsposter:

- Domän: validerar verifikationer vid bokföring, räknar fram alla saldon och rapporter ur bokförda verifikationer och genererar verifikationsutkast (storno, momsredovisning, bokslut, periodisering, avskrivning). Ingen I/O.
- Lagringsport och SQLite-adapter: lagrar verifikationer, tilldelar verifikationsnummer, sätter storno-pekare och skriver behandlingshistorik, allt i en transaktion.
- Service: operationerna som alla program anropar. Tid och id kommer från en injicerad klocka och id-generator.
- Program (kommandorad, terminalgränssnitt, MCP): tar emot inmatning och visar resultat. De skapar inga bokföringsposter på egen hand.
- Server och HTTP-adapter: fjärråtkomst. Servern tilldelar verifikationsnummer.

SQLite-schemat (`crates/accounting-backend-sqlite/src/schema.sql`) har tabellerna `settings`, `accounts`, `fiscal_years`, `drafts`, `draft_lines`, `vouchers`, `voucher_lines` och `audit_events`, samt `schema_migrations` som skapas av migreringsstegen (`migrate.rs`). Relationerna:

- `vouchers.fiscal_year_id` pekar på `fiscal_years.id`.
- `voucher_lines.voucher_id` pekar på `vouchers.id`, `voucher_lines.account` på `accounts.number`.
- `vouchers.storno_of` och `vouchers.stornoed_by` pekar på `vouchers.id`.
- `draft_lines.draft_id` pekar på `drafts.id` (raderas med utkastet).
- `audit_events` har inga främmande nycklar. Det är en separat, bara tillägg, logg.

Databastriggers avvisar ändring och radering av bokförda verifikationer och verifikationsrader. Det enda tillåtna undantaget är att `stornoed_by` sätts en gång.

## 5. Arkivplan

*Grund: punkt 9.2 d, punkt 8.3, punkt 8.2, BFL 7 kap 2 §.*

Vad som arkiveras och var det förvaras:

| Vad som arkiveras | Var det förvaras |
|---|---|
| SQLite-databasen, hela bokföringen | `/home/max/notes/memes/bokforing.sqlite` (beslutad arbetsplats för databasen i drift) |
| En SIE 4-export per avslutat räkenskapsår (`accounting sie export --year ÅÅÅÅ`) | `/home/max/notes/memes/arkiv/ÅÅÅÅ/` |
| Utskriven kontoplan, saldobalans, huvudbok, grundbok och verifikationslista per år | samma katalog |
| Resultat- och balansräkning och K2-årsredovisningen per år (`accounting k2 render`) | samma katalog |
| SRU-filerna så som de lämnats (`accounting ink2 export`) | samma katalog |
| Momsdeklarationens rutor per period (`accounting moms report --period`) | samma katalog |
| Detta dokument och `behandlingshistorik.md` för varje version | git-historiken i detta repository |
| Underlagen som verifikationerna refererar till (`underlag`) | de platser referenserna pekar på |

Säkerhetskopiering enligt punkt 8.2: räkenskapsinformation som fortfarande används ska säkerhetskopieras, och en säkerhetskopia ska förvaras åtskild från den kopierade räkenskapsinformationen. Säkerhetskopian av databasen tas med SQLite (`sqlite3 bokforing.sqlite ".backup 'kopia.sqlite'"`) och läggs på en annan lagringsenhet än originalet.

Bevarandetid enligt BFL 7 kap 2 §: handlingarna ska bevaras fram till och med det sjunde året efter utgången av det kalenderår då räkenskapsåret avslutades. För räkenskapsåret 2026 betyder det till och med 2033-12-31.

## 6. Verifikationer och nummerserier

*Grund: punkt 9.6, punkt 2.3 a-e.*

Var varje uppgift enligt punkt 2.3 läses för en bokföringspost (en verifikationsrad):

| Uppgift | Var den finns |
|---|---|
| a) registreringsordning | `registered_at` på verifikationen och verifikationsnumret i ordning; presenteras av `accounting report grundbok` |
| b) redovisningsperiod | verifikationens `date`, som alltid ligger inom ett räkenskapsår; räkenskapsåret är `vouchers.fiscal_year_id` |
| c) verifikationsnummer | `PostedVoucher::number()` (serie och löpnummer) |
| d) kontering | `VoucherLine.account` |
| e) bokfört belopp | `VoucherLine.debit` och `VoucherLine.credit` |

`registered_at`, `posted_by`, `storno_of`, `stornoed_by` och `number` är metoder på `PostedVoucher` (`crates/accounting-domain/src/voucher/posted.rs`). `debit` och `credit` är fält på `VoucherLine`.

Nummerserier. Företagets standardserie är `CompanySettings.default_series` (satt vid `accounting init --series`, standard `A`). Serien `IB` används för ingående balanser och daterad första dagen i första räkenskapsåret. Fler serier kan användas med `--series`. Numreringen sker per räkenskapsår och serie, börjar på 1 och är utan luckor. Varje serie omfattar ett räkenskapsår, så tidsperioden för en serie är räkenskapsåret.

Ett verifikationsnummer skrivs som serie och löpnummer, till exempel `A12`. Räkenskapsåret ingår i verifikationens identitet men skrivs inte i numret, eftersom SIE skriver serie och nummer var för sig. Utkast har inget nummer. Numret tilldelas först när utkastet bokförs, i samma databastransaktion som verifikationen skrivs.

## 7. Verifieringskedjor

*Grund: punkt 9.7, punkt 9.8.*

Kedjan går från underlag via verifikation och grundbok till huvudbok, saldobalans och årsredovisning, och tillbaka:

1. Underlag: referensen i `underlag` på verifikationen (en fri sökväg eller URI), angiven med `--underlag` vid bokföring.
2. Verifikation: serie och löpnummer (`accounting voucher show <id>`).
3. Grundbok, registreringsordning: `accounting report grundbok --from ÅÅÅÅ-MM-DD --to ÅÅÅÅ-MM-DD`.
4. Huvudbok, systematisk ordning: `accounting report huvudbok --account KONTO --from ÅÅÅÅ-MM-DD --to ÅÅÅÅ-MM-DD`. Varje rad pekar tillbaka på verifikationsnumret.
5. Saldobalans: `accounting report saldobalans --year ÅÅÅÅ`.
6. Resultaträkning, balansräkning, K2-årsredovisning (`accounting k2 render`) och SRU-filer (`accounting ink2 export`), alla framräknade ur samma bokförda verifikationer.

Omvänt går man från en post i årsredovisningen till kontot (avsnitt 3), till huvudbokens rader för kontot och därifrån till verifikationen och dess underlag. Rättelser länkas med `storno_of` på rättelseverifikationen och `stornoed_by` på originalet. SIE-exporten bär serie och verifikationsnummer oförändrade, så en post i ett annat program kan följas tillbaka hit.

Exempel. Ett kvitto på 1 250 kr:

```
accounting voucher create --date 2026-03-05 --description "Kontorsmaterial" \
  --line 6110:d:1000 --line 2640:d:250:in --line 1930:c:1250 \
  --underlag file:///home/max/underlag/2026/kvitto-0305.pdf
accounting voucher list --account 6110
accounting report huvudbok --account 6110 --from 2026-01-01 --to 2026-12-31
accounting report grundbok --from 2026-03-01 --to 2026-03-31
```

Första kommandot ger verifikationsnumret, andra hittar verifikationen utifrån kontot, tredje visar kontots rad med verifikationsnumret och fjärde visar verifikationen i registreringsordning.

## 8. Behandlingsregler

*Grund: punkt 9.9, punkt 9.10, punkt 2.17.*

Alla regler som räknar fram belopp eller skapar bokföringsposter. Varje genererad verifikation bokförs genom samma `post_voucher`-väg som en handskriven och loggas på samma sätt.

| Regel | När den körs | Läser | Skapar |
|---|---|---|---|
| Storno (enda rättelsevägen, punkt 2.17) | `accounting voucher storno <id> --date D` | den bokförda verifikationen | utkast med debet och kredit omkastade på varje rad och `storno_of`; vid bokföring sätts `stornoed_by` på originalet. Storno av storno och en andra storno nekas. Bokförda verifikationer kan aldrig ändras eller raderas |
| Momsredovisning (`crates/accounting-domain/src/moms/settlement.rs`) | `accounting moms settle --period P` | momskontona 2610 till 2649 under perioden | utkast daterat periodens sista dag som nollställer momskontonas rörelse, bokför ruta 49 på 2650 (att betala) eller 1650 (att få tillbaka) och öresdifferensen på 3740. Bokförs inte automatiskt |
| Bokslut (`crates/accounting-domain/src/closing/`) | `accounting bokslut close --year ÅÅÅÅ [--tax BELOPP]` | saldon vid räkenskapsårets slut | skatteverifikation 8910 mot 2510 om skatt över noll anges (beloppet anges av användaren, skatt beräknas inte), och årets resultat 8999 mot 2099. Räkenskapsåret sätts till stängt i samma transaktion |
| Periodisering | `accounting voucher generate accrual` | belopp, konton och datum från användaren | två utkast: periodiseringen och dess återföring |
| Avskrivning | `accounting voucher generate depreciation` | anskaffningsvärde, start, antal månader och konton | ett linjärt avskrivningsutkast per månad |
| Avrundning | vid varje belopp | | `Amount` har alltid två decimaler och avrundas halv bort från noll |
| Momsrutor | `accounting moms report --period P` | momskonton via `Account.vat_box`, rader via `vat_code` | rapport (ingen bokföringspost) med rutorna och en avstämning av nettot på 26xx mot ruta 49 |

Kontroller vid bokföring (`crates/accounting-domain/src/voucher/validate.rs`): minst två rader, summa debet lika med summa kredit, ingen rad med både debet och kredit, inga negativa belopp, ingen rad med bara nollor, beskrivning finns, alla konton finns och är aktiva, datumet ligger i ett öppet räkenskapsår och efter periodlåsets datum. Ett datum inom ett stängt räkenskapsår, eller på eller före `locked_through`, nekas. Låset flyttas bara framåt (`accounting fiscal-year lock`).

Enligt punkt 9.9 andra stycket, hur uppgifterna i en verifikation tas fram:

- Verifikationsnumret är högsta löpnumret i serien och räkenskapsåret plus ett (`SELECT COALESCE(MAX(seq), 0) ... WHERE fiscal_year_id = ? AND series = ?` i `accounting-backend-sqlite/src/posting.rs`), beräknat inne i bokföringstransaktionen (`prepare_post` i `accounting-backend/src/posting.rs`).
- `registered_at` är tidpunkten från den injicerade klockan när verifikationen bokförs.
- `posted_by` är den som angivits som aktör (`--by`, `--actor` eller miljövariabeln `ACCOUNTING_ACTOR`).

## 9. Informationsflöden

*Grund: punkt 9.11.*

Alla vägar in i böckerna:

```
accounting (CLI) --\
accounting-tui ----+--> AccountingOperations --> AccountingBackend --> SQLite-fil
accounting-mcp ----/        (accounting-service)   (port)
accounting-server -/

Fjärranvändning:
accounting / accounting-tui --http://--> accounting-backend-http --> accounting-server --> SQLite-fil
```

Över HTTP tilldelar servern verifikationsnumret. HTTP-adaptern nekar `import_posted` (`StorageUnsupported`), så SIE-import fungerar bara mot en lokal `.sqlite`-fil eller `memory:`.

Typer av bokföringsposter och deras väg:

- Handskrivna verifikationer, storno, momsredovisning, bokslut, periodisering och avskrivning: skapas som utkast och bokförs med `post_voucher`. Det finns ingen andra skrivväg.
- Verifikationer från SIE-import (`accounting sie import`): lagras med `import_posted` med originalets serie och nummer, atomärt och utan luckor per serie och år. Importen ger en `voucher_imported`-händelse per verifikation. SIE kan inte bära storno-länkar, underlag eller momskod per rad, så importerade verifikationer saknar dem.
- Rapporter, SIE-export, SRU-filer och K2-dokument skapar inga bokföringsposter.

## 10. Läsbar form

*Grund: punkt 9.12.*

Räkenskapsinformationen kan omvandlas till läsbar form på fyra sätt:

- Kommandoradens rapporter som text, eller som JSON med `--json`.
- `accounting k2 render` skriver årsredovisningen som Markdown.
- SIE 4-export (`accounting sie export`) som kan läsas av andra bokföringsprogram.
- Direkt SQL mot databasen med `sqlite3`:

```
-- verifikationer för ett räkenskapsår i nummerordning
SELECT v.series || v.seq AS nummer, v.date, v.description
FROM vouchers v JOIN fiscal_years f ON f.id = v.fiscal_year_id
WHERE f.end_date = '2026-12-31' ORDER BY v.series, v.seq;

-- raderna i en verifikation (belopp i öre)
SELECT position, account, debit_ore, credit_ore, vat_code
FROM voucher_lines WHERE voucher_id = '<verifikationens id>' ORDER BY position;

-- behandlingshistorik för en period
SELECT at, actor, kind, payload_json FROM audit_events
WHERE at >= '2026-01-01' AND at < '2027-01-01' ORDER BY seq;
```

## 11. Behandlingshistorikens skapande

*Grund: punkt 9.15.*

Behandlingshistoriken skapas i tabellen `audit_events`. En händelse skrivs i samma transaktion som ändringen den beskriver, så ingen ändring kan ske utan en händelse. Tabellen är bara tillägg: triggers avvisar ändring och radering av händelser. Händelsetyperna (`AuditKind`, `crates/accounting-domain/src/audit.rs`) listas i `behandlingshistorik.md`.

Historiken listas med `accounting audit list --from ÅÅÅÅ-MM-DD --to ÅÅÅÅ-MM-DD --json`, eller med MCP-verktyget `list_audit_events`. Ändringar i själva bokföringssystemet loggas i `docs/behandlingshistorik.md`.

## 12. Ej tillämpligt

*Grund: punkt 9.13, punkt 9.14, punkt 9.17.*

Punkt 9.13 (kassaregister) gäller inte, eftersom företaget inte använder kassaregister. Punkt 9.14 och punkt 9.17 (gemensam bokföring för flera företag) gäller inte, eftersom en databas innehåller bokföringen för ett företag. De är genomgångna och bedömda som ej tillämpliga.
