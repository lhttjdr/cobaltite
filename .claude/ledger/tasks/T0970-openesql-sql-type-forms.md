---
id: T0970
title: OpenESQL - SQL TYPE IS CHAR, CHAR-VARYING, LONG-VARCHAR, DATE, TIME, TIMESTAMP and the -RECORD forms are refused
short: OpenESQL 的 SQL TYPE 各形式
state: blocked
priority: high
size: S
estimate_h: 4
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-t0970-openesql-forms
branch: t0970-openesql-forms
depends: []
claims: [sql_type in crates/cobaltite-sql or ir]
progress: 85
batch: 295
---

## Brief

NEW-SQLTYPE-OPENESQL: copybooks of MDCLGEN use these forms; we say "something is missing here". VC 12.0 gives each expansion (igx1742952527848: DATE is PIC X(10)). Since which release: research. One case for each type with its generated items, run, compiled, Java. Evidence and rows: /home/demo/.cobaltite/patches/examples/procobol.tsv (T0951), one test for each NEW- row, naming its page.

## Cases

Pages of Visual COBOL 12.0: szi1742952543271 CHAR, vae1742952543366 CHAR-VARYING, nlr1742952543465 LONG-VARCHAR, igx1742952527848 DATE, ick1742952543825 DATE-RECORD, wjt1742952527946 TIME, guj1742952543923 TIME-RECORD, ymh1742952528027 TIMESTAMP, rkz1742952528124 TIMESTAMP-RECORD, jvj1742952544020 TIMESTAMP-OFFSET, iht1742952544101 TIMESTAMP-OFFSET-RECORD. Before: dbdtyp of Server Express 2.2 SP1 to 5.1 WP2.

| # | Case | Result |
|---|---|---|
| 1 | Generated items of each type at level 01 | as "generates" of its page |
| 2 | The same under a level 03 or deeper | elementary types: the item itself; groups: parts at 49 |
| 3 | `SQL DATE`, `SQL TYPE DATE`, `SQL TYPE IS DATE` | the same (TYPE and IS optional, dbdtyp) |
| 4 | A typedef called SQL; the types with Pro*COBOL, `SQL TYPE IS DATE` with another precompiler | as before; a gap |
| 5 | CHAR-VARYING sent | trailing spaces off, one kept if all are spaces, whatever PICXBINDING |
| 6 | CHAR sent and received | as PIC X |
| 7 | LONG-VARCHAR sent, received | the text of its length; the length is set |
| 8 | DATE, TIME, TIMESTAMP sent in the format of DATE, TIME, TSTAMPSEP | as ISO, without DETECTDATE |
| 9 | DATE, TIME, TIMESTAMP received | as PIC X |
| 10 | -RECORD sent | text in ISO; the fraction left justified (678000000 is .678) |
| 11 | -RECORD sent with month 13 | stops, names the item |
| 12 | -RECORD received | its parts; a record in a group host variable is one host variable |
| 13 | A fraction which is not 0 received in a -RECORD | "right justified", of how many digits is not told: point USQ135 |
| 14 | TIMESTAMP-OFFSET sent, received | the text `yyyy-mm-dd hh:mm:ss[.f] +hh:mm` |
| 15 | TIMESTAMP-OFFSET-RECORD, the hour and minutes of different sign sent; a negative offset with minutes received | refused; the sign of -tz-min is not told |
| 16 | The same through ODBC | texts to the driver; -RECORD received by its parts |
| 17 | NULL received, indicator | the parts stay, the indicator is -1 |

## Log
- 2026-12-29 12:03 Code, tests, docs and design written together with T0972, staged in the worktree, not committed. Not compiled and no test run, as there is no machine. precheck text and javac printed nothing.

## Time
- 2026-12-29 11:36 → 12:03 docs-writer

## Result
Patch: /home/demo/.cobaltite/patches/batch295/t0970/t0970-t0972-on-569d9b11d.patch (T0972 included). Blocked: needs a machine.

- The types of OpenESQL of text, dates and times make their items and are host variables with OpenESQL (run, compiled, Java; through ODBC run and compiled). Design: design/openesql-sql-types.md, rows OST-001 to OST-032.
- New points USQ135 (fraction of a record; unguaranteed: digits-of-the-value) and USQ136 (minutes of an offset before UTC; no value).
- Affected: none, as these declarations were reported as not understood.

Tests, in this order (pool):

```
cargo check --locked --workspace --tests
cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified_sql --test design_cases --test manual_pages --test every_form
cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-parser -p cobaltite-semantics -p cobaltite-cobol -p cobaltite-copybooks -p cobaltite-description -p cobaltite-ir
cargo test --locked --no-fail-fast -p cobaltite-interp --test sql
cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified
cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test input --test compile
COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden --no-fail-fast
bash tools/odbc-test.sh --no-fail-fast
```

Without a test: a fraction or an offset for a record through ODBC (OST-025).

## Notes for others
