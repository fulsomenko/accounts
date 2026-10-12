# Behandlingshistorik

Beskrivning av genomförda bearbetningar i bokföringssystemet enligt bokföringslagen (1999:1078) 5 kap 11 § och BFNAR 2013:2 punkt 9.16. Dokumentet hör till `docs/systemdokumentation.md`, avsnitt 11.

## Bokföringsposter och registreringsdatum

*Grund: punkt 9.16 första stycket.*

Varje bokförd verifikation ger en händelse (`AuditEvent`) av typen `voucher_posted` med verifikationens id och nummer. Händelsens `at` är registreringsdatumet från systemets klocka. Verifikationen lagrar dessutom samma tidpunkt som `registered_at`. Händelsen skrivs i samma databastransaktion som verifikationen. En händelse har fälten `id`, `at`, `actor` (vem som utförde ändringen) och `kind`.

Alla övriga ändringar loggas på samma sätt. Det finns 13 händelsetyper (`AuditKind`, `crates/accounting-domain/src/audit.rs`):

| Typ (`kind.type`) | Betydelse |
|---|---|
| `voucher_posted` | en verifikation bokfördes |
| `voucher_stornoed` | en rättelseverifikation (storno) bokfördes mot en original |
| `voucher_imported` | en verifikation lästes in från SIE med originalets serie och nummer |
| `draft_created` | ett utkast skapades |
| `draft_updated` | ett utkast ändrades |
| `draft_deleted` | ett utkast raderades |
| `period_locked` | böckerna låstes till och med ett datum |
| `fiscal_year_created` | ett räkenskapsår skapades |
| `year_closed` | ett räkenskapsår stängdes vid bokslut |
| `account_created` | ett konto lades till i kontoplanen |
| `account_deactivated` | ett konto avaktiverades |
| `chart_seeded` | BAS-kontoplanen lades in av `accounting init` |
| `settings_changed` | företagets inställningar ändrades |

Historiken för en period tas fram med:

```
accounting audit list --from ÅÅÅÅ-MM-DD --to ÅÅÅÅ-MM-DD --json
```

Den arkiveras per räkenskapsår tillsammans med arkivplanens övriga handlingar (systemdokumentationen, avsnitt 5).

## Förändringar i bokföringssystemet

*Grund: punkt 9.16 andra stycket.*

Tabellen är bara tillägg, nyast sist. En rad läggs till när en ändring av en behandlingsregel (systemdokumentationen, avsnitt 8) eller av kontoplansmappningen (avsnitt 3) införs.

| Datum (införd) | Version | Git rev | Förändring | Påverkan på behandlingen |
|---|---|---|---|---|
| 2026-10-12 | 0.1.0 | `8d7cb6d` | Ny bokföringsmodell: verifikationer i serier per räkenskapsår, storno, behandlingshistorik | Bokföringen sker i relationell SQLite med numrering utan luckor per räkenskapsår och serie, rättelse enbart genom storno, saldon och rapporter framräknade ur bokförda verifikationer, behandlingshistorik i `audit_events` |

