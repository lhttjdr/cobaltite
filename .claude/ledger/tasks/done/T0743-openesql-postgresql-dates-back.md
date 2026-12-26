---
id: T0743
title: OpenESQL - DATE, TIME and TIMESTAMP that come back from a PostgreSQL routine are refused as a defect of Cobaltite
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.4
actual_min: 33
progress: 100
depends: [T0685]
---

## Brief

Defect found by T0685, on main too: `given_back` in `to_odbc.rs` refuses such a value with an internal error. Also from T0685: a number inside an expression gives 42883; S9(4) with P(INTEGER) beside P(BIGINT); `UseServerSidePrepare=0` untested. Settle each with the psqlODBC and PostgreSQL manuals.

## Time
- 2026-12-26 19:19 → 2026-12-26 19:26 7 min procobol-engineer
- 2026-12-26 19:27 → 2026-12-26 19:53 26 min procobol-engineer

## Log

- 2026-12-26 19:10 pm: created from the report of T0685; written together with T0722.

- 2026-12-26 19:26 procobol-engineer: code, tests and docs (en, zh, ja) written; nothing compiled, no test run. Uncommitted in koopa-rs-t0722-openesql-options on 43611bec6 (batch 282 with 4a49ea722, merged without conflict). Patch C:/Users/lhttjdr/.cobaltite/patches/T0743.patch. progress 75: compile, ODBC tests and fixes are left.
- 2026-12-26 19:26 evidence: DETECTDATE xcz1742952523748 (Visual COBOL 12.0) settles SERVER: SQLDescribeParam, columns of dates as CLIENT, "Character columns are not translated".

- 2026-12-26 19:53 review points 1 and 2 fixed: with PAD a date already in ISO form goes with all its characters, and a translated one is padded to the size of the item (no page says otherwise; ski1742952487030 "Always preserves trailing spaces"). openesql.md says so in en, zh and ja. Tested with a column of VARCHAR(30), CLIENT and SERVER, both forms.
- 2026-12-26 19:53 review point 3, hashes.tsv: 207 rows of SQL options change. COBALTITE_OPTIONS_DUMP text of all options with SQL in their name, before (options.rs of 43611bec6) and after, with ", detect_by_server: false" removed: only SQL(DETECTDATE=SERVER) differs (486 lines before, 864 after). Compared before the merge of d8876ecd1; written anew after it, 207 rows again.
- 2026-12-26 19:53 commit e4592bf00, on batch282 at d8876ecd1, merged in for its fixes of dialect_questions and Unspecified.java, which failed on the older base. One expectation of directions_of_parameters_... was mine and wrong: a number for a PIC X is refused, so B gives NULL there as before.
- 2026-12-26 19:53 tests, all on the committed tree (checksums compared with the box): see Result. progress 95: re-review.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Review, commit e4592bf00. Tests on EC2: workspace check without warnings; rules all passed; description --lib 82/82; interp --test sql 296/296; java sql 330/330, unspecified 2/2; odbc-test.sh 31/31 and 66/66, the new tests by name.

Open: a number which a PostgreSQL routine gives for a PIC X host variable is refused with "in the description of the input, :Q needs a text, not a number", though there is no description. Not changed here.

Before EC2 (history of the code part):

Done in code:
- given_back: a date, a time or a timestamp which comes back is put as that of a column (datetime_for, taken out of put_row). A host variable which is not PIC X, or a shorter one, is refused with the messages of a column.
- DETECTDATE=SERVER and SET OPTION DETECTDATE SERVER through ODBC, asked only where the translation makes a difference. A driver which does not tell the type: refused. With the answers of a description: SET OPTION is refused as before (new text); the directive was refused at compile time and is now refused at the statement which sends such a value, in Java too.
- Found on the way, wrong value on main: DETECTDATE=CLIENT with PICXBINDING=PAD sent the date untranslated. Fixed.
- Settled, no code: a number inside an expression (42883) and S9(4) with INTEGER beside BIGINT (PostgreSQL finds neither) are in openesql.md. UseServerSidePrepare=0: a level-49 text with a backslash in a static statement goes as VARCHAR where the type is not known, as openesql.md says; the tests of overloads now run with this setting too.

EC2, name t0722-openesql-options:
1. cargo check --locked --workspace --tests; then --tests -p cobaltite-description -p cobaltite-interp --features cobaltite-description/odbc,cobaltite-interp/odbc
2. COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump, copy crates/cobaltite-rules/tests/options_dump/hashes.tsv back. Expected: SQL(DETECTDATE=SERVER) and the rows of the OpenESQL options, as they have a new field; no other option.
3. cargo test --locked --no-fail-fast -p cobaltite-rules
4. cargo test --locked --no-fail-fast -p cobaltite-description --lib
5. cargo test --locked --no-fail-fast -p cobaltite-interp --test sql
6. cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified
7. bash tools/odbc-test.sh --no-fail-fast (new: detectdate_server_..., dates_from_routines_...; changed: directions_of_parameters_..., overloads_..., routines_not_known_...)

To watch in 7: the type psqlODBC gives for a TIME and a TIMESTAMP parameter; the fraction .125 of a timestamp which comes back.

commits: e4592bf00

## Review

2026-12-26 19:30 reviewer: RETURN (one wrong value; read only, nothing compiled or run).

Defect:
1. crates/cobaltite-description/src/sql/to_odbc.rs:1792-1799 (`date_sent`, CLIENT with PAD): there is no `date != v` filter, as SERVER has at :1801. With SQL(DETECTDATE PICXBINDING=PAD), '2026-12-07' in PIC X(30), already in the ISO form, needs no translation, but is now sent with 10 characters. Main sent all 30, and PAD "Always preserves trailing spaces" (ski1742952487030). A VARCHAR column gets another value than on main. Fix: only a date which differs from the text without the spaces is replaced. Test: LENGTH(V) = 30 for an ISO date in DT with PAD.

Doubt:
2. A date which is translated also loses its spaces with PAD (:1773-1775). DT is PIC X(30), so the PAD row of detectdate_server_through_odbc_xcz1742952523748 (cases.rs, `V || ' '`) pins that. The PAD page says "Always"; neither page read says what a translated date does. Pad it to the size of the item, or record why not. The comment and docs do not say it: openesql.md (en, zh, ja) has nothing on DETECTDATE with PICXBINDING.

hashes.tsv:
3. Not regenerated yet. "Only the rows of DETECTDATE" cannot hold as coded: options/dump.rs:13-16 writes the OpenESQL options as a whole (derived Debug), so the new field options.rs:2820 changes every row which sets them. To prove it harmless, compare the text of COBALTITE_OPTIONS_DUMP before and after with `, detect_by_server: false` removed: only SQL(DETECTDATE=SERVER) may differ.

Right, by reading:
- xcz1742952523748 settles SERVER as coded. A driver which does not tell (also a type which is none of ODBC, such as -154 and -155 of SQL Server) is refused while the parameters are built, before the statement is executed; SQLPrepare and SQLDescribeParam have gone out by then.
- Dates which come back use the path of a column (`datetime_for`); refusals after the call say so, tested for PIC S9 and a short item.
- The refusal at the statement is the same in Rust and Java; dates_and_times_of_open_esql and set_option_of_dates_... are not in NOT_YET, so Java runs them. The ODBC refusal is tested at its place (UseServerSidePrepare=0).

2026-12-26 19:54 reviewer: PASS on e4592bf00 (the three points and their fixes only; read by commit, no test run by me).
1. Fixed: to_odbc.rs `date_sent` replaces only a date which differs; an ISO date with PAD goes with all its characters. Tested for CLIENT and SERVER.
2. Fixed: a translated date is padded to the size of the item with PAD, not cut if it is longer; tested for CLIENT, in openesql.md in en, zh and ja.
3. hashes.tsv: 207 rows, all of SQL options of mf (checked in the diff). That only SQL(DETECTDATE=SERVER) differs besides the new field is the author's comparison in the Log; I did not repeat it.
