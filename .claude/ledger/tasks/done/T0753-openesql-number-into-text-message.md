---
id: T0753
title: OpenESQL - a number that a PostgreSQL routine returns into a PIC X host variable is refused with a message about a description that is not in use
state: merged
priority: high
owner: procobol-engineer
size: XS
estimate_h: 0.2
actual_min: 3
progress: 100
depends: [T0743]
commits: [eaa0dcc42]
---

## Brief

Found by T0743: "in the description of the input, :Q needs a text, not a number". Look whether a SELECT column does the same; convert as the driver and the page on conversions say, or refuse with a true message.

## Time
- 2026-12-26 19:54 → 2026-12-26 20:08 3 min procobol-engineer (T0746 and T0753 in one session, split by estimate)

## Log

- 2026-12-26 19:54 pm: created from the report of T0743; written together with T0746.

- 2026-12-26 20:08 procobol-engineer: code, tests and docs written; nothing compiled, no test run. Uncommitted in koopa-rs-t0722-openesql-options, branch t0746-procobol-config on e4592bf00. Patch C:/Users/lhttjdr/.cobaltite/patches/T0746.patch (T0746 and T0753 together, with the new files).
- 2026-12-26 20:25 procobol-engineer: search record completed: Net Express 3.0, 5.0, 6.0, Server Express 4.0 SP2, and the web (Bing, Yahoo! JAPAN; Google and DuckDuckGo asked for a human check). No page converts a number to characters. Time is in T0746.
- 2026-12-27 01:44 procobol-engineer: tested with T0746 (time there), committed eaa0dcc42; ODBC green.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Blocked: needs EC2, with T0746 (commands there; step 7 is the one for this task). Nothing compiled or run yet.

- By reading the code, a SELECT column gives the same misleading message, so both are fixed in one place (cells in to_odbc.rs).
- Refused, not converted: no page of OpenESQL tells how a number is written as characters (searched: evidence/sql.md). The message names the number and the host variable, and that CAST in the SQL gives characters.
- Tests extended: not_done_through_odbc_yet_hrdbrhsqlo0b (column), dates_from_routines_through_odbc_guid_e8bbd698_iaq1742951816041 (routine). They need ODBC, so they skip without it.

- 2026-12-26 20:09 pm: written, not compiled; review started, tests in the next EC2 round (batch 283).

### Review

2026-12-26 20:16 reviewer: PASS (working tree on e4592bf00; read only, nothing compiled or run; no compile error seen).

- Refusing is right by the pages: uie1742952528511 has only numeric host variables for numbers, ahi1742952516498 wants compatible types, and no page read says which C type OpenESQL binds a PIC X as, so the conversion rules of ODBC do not settle it. I also searched the OpenESQL pages of Net Express 3.0 to 6.0, Server Express, Mainframe Express and Visual COBOL 2.0 and 9.0 by pattern for a conversion of numbers to characters: nothing.
- No program that ran is stopped: such a number was refused before, with the misleading text.
- Tested at its place for a SELECT column and for a parameter of a routine; both only run with ODBC, so tools/odbc-test.sh must show them.
- Doubt: docs/evidence/sql.md names only Visual COBOL 12.0 and Enterprise Developer 10.0. Add the older versions, and the web search which the rules want before "no page tells".
- 2026-12-26 20:17 pm: review PASS; still to be compiled and tested (ODBC) in the next round, search record to be completed.

2026-12-26 20:31: PASS stays. The search record in docs/evidence (Net Express 3.0, 5.0, 6.0, Server Express 4.0 SP2, web) is complete.
- 2026-12-27 01:45 pm: committed, ODBC and Oracle green; short review of session.rs.
- 2026-12-27 01:45 pm: PASS.
