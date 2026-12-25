---
id: T0561
title: "Indicator -2 for ANSI descriptor REF INDICATOR and Method 4 SQLDA indicators"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 34
commits: 03dcbead1
progress: 100
state: merged
worktree: ../koopa-rs-t0575-procobol-ansi14
branch: t0575-procobol-ansi14
depends: T0541
claims: description sql descriptor/SQLDA indicators, Java CobolSql equivalents
---

## Brief

T0544 gives indicator -2 (Pro*COBOL 10.2 4-19, 5-3) when a cut length is over 32767 for plain host variables. ANSI descriptors (REF INDICATOR, GET DESCRIPTOR INDICATOR) and Method 4 SQLDA indicators do not get it yet: a program reading them sees a wrong value. Find what the manuals say for descriptors and SQLDA (ANSI dynamic chapter, Method 4 chapter), implement it in run and Java, or refuse where not settled.

Done: tests naming the page at the place, run and Java equal or Java refuses before running, docs en/zh/ja, compatibility table if support changes, 0 warnings, committed (git show --stat checked), never red.

## Time

- 2026-12-26 03:36 → 03:44 (8 min) procobol-engineer
- 2026-12-26 03:44 → 03:49 reviewer (3 min, 5 min for T0575 and T0561 together)
- 2026-12-26 03:49 → 03:52 (3 min) procobol-engineer, the four MUST-FIX
- 2026-12-26 03:52 → 03:54 (2 min) reviewer, second review
- 2026-12-26 03:54 → 04:01 (7 min) procobol-engineer, the four points of the second review
- 2026-12-26 04:19 → 04:40 (11 min of 21 for T0575 and T0561 together) procobol-engineer, EC2 round

## Log

- 2026-12-25 pm: created from the T0541/T0544 report (tasks/T0544-indicator-minus-2.md, Open).
- 2026-12-26 03:44 procobol-engineer: manuals read (10.2, 19, 26); ANSI descriptors written in run and Java with tests and docs; Method 4 not changed, see Result. NOTHING compiled or run. Uncommitted, on top of T0575 in the same worktree; both together (with the new files): C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0575-t0561.patch. Progress 50: ANSI part written but untested, Method 4 part open.
- 2026-12-26 03:52 procobol-engineer: the four MUST-FIX written, NOT compiled or run. (1) items of NATIONAL_CHARACTER 2 without DATA count and are cut in UTF-16 characters, a text of the description and the bytes of a database alike. (2) RAW types take the text as it is. (3) new test `ansi_items_count_in_characters_or_bytes_10_12_4_20_4_7` (cases.rs, so Java too): national, character and RAW items with JA16SJIS, a surrogate pair, RETURNED_LENGTH, the refusal without NLS_LANG at its FETCH, RAW without NLS_LANG. (4) docs en/zh/ja. Added because of (1): RETURNED_OCTET_LENGTH of such a national item gave the same number as RETURNED_LENGTH; now USQ038, as 10-12 does not tell the character set of its bytes.
- 2026-12-26 03:52 procobol-engineer: patches redone: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0575.patch (T0575 alone, against 6a8986354), t0561.patch (on top of it), t0575-t0561.patch (both). Checked with git only: the first two in turn give the tree of the worktree, new files included.
- 2026-12-26 04:01 procobol-engineer: the four points of the second review written, NOT compiled or run. (1) LENGTH = :L3 in the raw case. (2) new point USQ093 `unspecified.sql.ansi-returned-octet-length-national` (class unknown, scope SQL, no values) with its own message, refused in `ansi_get` / `ansiGet` before anything is got; toml, Unspecified.java (3 rows by script), counts 63 / SQL 30 / last USQ093, inventory, unspecified-behaviour, sql.md and evidence in en, zh, ja. USQ038 is as it was. Search: local guides 8.1.5 to 26; Pro*C 18, 19, 26 on docs.oracle.com; Yahoo! JAPAN six queries; Google and DuckDuckGo refused, Bing useless (docs/evidence/sql.md). (3) default, unguaranteed and measured in cases.rs, so Java too; a character item gives its bytes. (4) new program tests/oracle/ansinchar.{cbl,args,database,toml,out}: NVARCHAR2 and VARCHAR2 with NATIONAL_CHARACTER = 2 SET, four characters in AL32UTF8, cut and whole; DESCRIBE left out as Java refuses it for NVARCHAR2.
- 2026-12-26 04:01 procobol-engineer: found on the way: T0575 added an inventory row without the total in unspecified-behaviour.md (574). Now 575 in t0575.patch, 576 with T0561; three languages. All three patches redone and checked with git as before.
- 2026-12-26 04:36 procobol-engineer: committed on top of T0575. Both together: cargo check --workspace --tests and cobaltite-cli --features oracle, 0 warnings. rules, description --lib, interp (all), java sql + unspecified: 1789 passed, 4 failed (the two new T0561 tests, in run and in Java: they declared the indicator COMP-5); after the fix the filters indicator_minus_2 and ansi_ pass (run 12, Java 12). tools/oracle-test.sh slot merge (AL32UTF8): description 80 + 13, oracle 39, 0 failed; oracle_sjis skipped its database tests (COBALTITE_ORACLE_JA16SJIS not set, file claimed by T0623). Target removed, slot merge given back. No .out changed: Oracle gave what the guide says. JA16SJIS (port 1532, NLS_LANG JAPANESE_JAPAN.JA16SJIS), by hand, run and Java: ansinchar (bytes changed to Shift-JIS) and indminus2-ansi equal their .out.
- 2026-12-26 04:40 procobol-engineer: the first java run of T0575 alone was cut by my own cleanup (target deleted while it ran, 2 false failures). Run again from the commits: f469e2109 java sql 260 + unspecified 2, 0 failed; 03dcbead1 check --workspace --tests 0 warnings, interp sql 233, java sql 262 + unspecified 2, 0 failed. Folders w/t0575-* removed from the box.

## Result

Done: committed 03dcbead1; ANSI descriptors only (Method 4 is T0632). Changed since the second review: only the two tests in cases.rs (indicators PIC S9(4) COMP; values 9999, 10000, 32767, 32768 and more; 4000 instead of 12000 characters); no code or docs.

Open: (1) the JA16SJIS runs were by hand; a permanent test needs apps/cobaltite-cli/tests/oracle-sjis and oracle_sjis.rs (PROGRAM_COUNT), claimed by T0623. The compiled program was not run there. (2) crates/cobaltite-ir/src/sql.rs `ansi_number_host` refuses an INDICATOR host variable of PIC S9(4) COMP-5 (10-3, 10-4 name only COMP). Whether COMP-5 is valid, as with COMP-5=yes or by hand in Micro Focus programs, was not researched; the file is claimed by T0622.

Earlier state, before the EC2 round:

Blocked: needs EC2 for the ANSI part, a PM decision for Method 4. Uncommitted, never compiled.

ANSI descriptors (written):
- Pages: the indicator of an item is an indicator variable (10-12, 10-13), its host variable PIC S9(4) COMP (10-4, 10-5), so 4-19 and 5-3 apply: -2 above 32767. Same in 19 and 26.
- REF INDICATOR (with REF DATA and for a kept value) and GET DESCRIPTOR INDICATOR give -2; a REF INDICATOR whose PICTURE does not hold the length is refused before the host variable gets anything.
- Two defects found by reading, changed too: REF DATA + REF INDICATOR was refused for a cut value with MODE=ORACLE ("no indicator"); a non-ASCII text of a description file was counted and cut in UTF-8 instead of the character set of NLS_LANG. Such a text without NLS_LANG in the description is now refused for a non-national item, as for a PIC X host variable.

Functions touched, for the merge with T0623/T0571:
- Since the review also, sql.rs: `AnsiEntry::is_in_characters`, `national_fitting`, `ansi_get_item` (RETURNED_OCTET_LENGTH); CobolSql.java: `AnsiEntry.isInCharacters`, `nationalFitting`, `ansiGetItem`.
- CobolSql.java, T0561: `cutIndicated`, new `putCutLength`, new static `indicatedLength`, `ansiPutRows` (only its branch for a value). T0575's are in its own task file.
- sql.rs, T0561: `cut_indicated`, new `put_cut_length`, new `indicated_length`, `ansi_put_rows`, comment of `Fetched`.
- Not touched: `ansiKinds`, `oracleKinds`, `sentKind`, the building of binds, CALL ... INTO, `Bind`, schema.rs, CobolDatabase.java, to_database.rs.

Method 4 (NOT changed, a wrong value is still there):
- 11-8: SELDI's buffer gets -1, 0 or a positive integer; -2 is not mentioned. We write 4 bytes, so a length above 32767 is held.
- The width is the real question. Figure 11-1 (11-4) and Sample Programs 9/10 (reference/oracle/procobol-samples/sample10.cbl lines 42, 73, 358) declare SEL-DI/BND-DI PIC S9(4) COMP, and 5-3 says an indicator is a 2-byte integer; only the example of 11-18 has S9(9) COMP. We read and write 4 bytes (`oracle_put_row`, `oracle_values`; since 05ef82135).
- Derived from the code, not run: with S9(4) tables, big-endian, a cut length lands in the next element and SEL-DI(j) shows 0; the last element is written 2 bytes past its end; a NULL bind (-1) followed by 0 is read as -65536 and sent as not NULL.
- Design: 2 bytes in the byte order of the machine, stride 2 with FOR :n, -2 above 32767. Programs with S9(9) as on 11-18 then see the value in the high half (COMP): decide between refusing them, where CALL "SQLADR" can tell the item, and a registered point. SQLADR sees only an address at run time; `sqladr_buffer` (cobaltite-ir/src/sql.rs, file claimed by T0622) looks at the item statically. Affected: cases.rs Method 4 tests, tests/oracle/{method4,method4for,method4mf,samecharset-bnddv,samecharset-paths,sqldaraw}.cbl, sql-oracle-ibm.cbl, docs/using/input/sql.md:601-604. More than this S task.

Tests left (with those of T0575; the same check and Oracle run serve both):
1. `cargo check --locked --workspace --tests`: 0 warnings
2. `cargo test --locked --no-fail-fast -p cobaltite-interp` with the filters `indicator_minus_2`, `ansi_` (has the new `ansi_items_count_in_characters_or_bytes_10_12_4_20_4_7`)
3. `cargo test --locked --no-fail-fast -p cobaltite-java --test sql`
4. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test unspecified --test unspecified_sql`, and `-p cobaltite-java --test unspecified` (Unspecified.java rows by script)
5. `cargo test --locked --no-fail-fast -p cobaltite-description --lib`
6. `COBALTITE_ORACLE_KEEP=1 tools/oracle-test.sh`, task slot (new programs indminus2-ansi and ansinchar, with their answers and the database, run and Java; their .out are what the guide implies, not yet seen from Oracle)

## Notes for others
- 2026-12-26 03:28 pm: dispatched (t0575-procobol-ansi14), code first without the box; estimate 0.7 h.
- 2026-12-26 03:44 procobol-engineer: proposed new task, high: width of the Method 4 indicators (SELDI/BNDDI), 2 bytes instead of 4; evidence and design in Result.
- 2026-12-26 03:44 pm: Method 4 part -> T0632. Review of T0575 + T0561 dispatched.

## Review

2026-12-26 03:49 reviewer: **MUST-FIX** (read only; nothing compiled or run). Lines are of the worktree.

1. National item kept in the descriptor (NATIONAL_CHARACTER 2, set or from DESCRIBE OUTPUT; no DATA): `sql.rs:7037-7042` and the national cut branch of the same function count UTF-8 bytes, and so does `CobolSql.java:11231-11238`. LENGTH is "In characters for NCHAR" (10-12, Table 10-4 and Usage Notes), and the indicator is in characters (4-20, 5-3).
   - New wrong result: 12000 characters U+3042 cut by LENGTH 5 are 36000 UTF-8 bytes, so the indicator is now -2 instead of 12000. Before, 36000 did not fit and was refused.
   - Older, same lines: 10 such characters with LENGTH 10 are cut to 3, indicator 30.
   - Fix: count and cut in characters, as `fitted` does for PIC N; RETURNED_LENGTH follows LENGTH (10-12). Correct the comment "LENGTH is in bytes, 10-12" and the first bullet in docs/using/input/sql.md (en, zh, ja). Test in run and Java.
2. RAW items (codes 15, 23, 24, 95) with a non-ASCII text of the description: the same count (`sql.rs:7042`, `CobolSql.java:11238`) calls `host_bytes` for them too. A static RAW host variable takes the text as it is (`fitted` as_it_is, `sql.rs:5193`; 4-7, 4-31).
   - Regression: REF DATA into a RAW host, and a kept RAW item, are now refused without NLS_LANG.
   - With JA16SJIS the count and cut are in SJIS while the bytes stored are UTF-8: 3 characters with LENGTH 4 are cut to 2, which are 6 bytes.
   - Fix: leave RAW codes out of the conversion, count and cut. Test.
3. The new refusal has no test at its place. Every non-ASCII case of `indicator_minus_2_in_ansi_descriptors_10_12_10_13_4_19_5_3` (`cases.rs:3894-3901`) gives NLS_LANG. Add a kept TYPE 1 item without NLS_LANG (run and Java); also a non-ASCII RETURNED_LENGTH, whose value changed.
4. That refusal is not in the docs (en, zh, ja): add it to the new list in docs/using/input/sql.md.

Confirmed right:
- -2 above 32767 for REF INDICATOR and GET INDICATOR follows from 10-4, 10-5, 10-12, 10-13 with 4-19, 5-3.
- A cut value with REF DATA and REF INDICATOR under MODE=ORACLE is no error: 4-20 is only of a host variable without an indicator.
- The refusal itself, for character items: needed, as LENGTH, the cut and the indicator are in bytes of an unknown set, and consistent with PIC X, which was refused already with REF DATA. What it newly refuses are kept items: those never got, got only for INDICATOR, or got into PIC N with NLS_NCHAR alone. Acceptable, but say so in the docs.
- No compile error found by reading, Rust or Java.
- 2026-12-26 03:49 pm: 4 MUST-FIX sent back.
- 2026-12-26 03:52 procobol-engineer: all four done, see Log; ready to be read again.
- 2026-12-26 03:52 pm: fixes reported; re-review dispatched. Scope is now the ANSI descriptors only (Method 4 is T0632), hence progress 85.

2026-12-26 03:54 reviewer, second review: **MUST-FIX** (read only; nothing compiled or run).

1. The new test fails as written: `cases.rs`, `ansi_items_count_in_characters_or_bytes_10_12_4_20_4_7`, the `raw` procedure. DESCRIBE OUTPUT gives VALUE 1 LENGTH 10; its SET DESCRIPTOR gives TYPE and REF DATA = :RR but no LENGTH. `ansi_external_var` (`sql.rs:6897-6899`; `CobolSql.java:11099`) then refuses the FETCH: "LENGTH is 10, but the host variable has 3 bytes". Add LENGTH = :L3.
2. RETURNED_OCTET_LENGTH of a national item: refusing is right, but it does not fit USQ038 as written.
   - Pages: 10-12 says only "in bytes". Developer's Guide 26, 4.10.7 has the character set depend on the host variable (PIC X or PIC N), CHARSET_PICX/PICN and NLS_NCHAR; an item without DATA has no host variable.
   - Registry: USQ038 is class undefined, "where the database gave no length", searched "10-12, 10-19 ... tell nothing of others". Here a length is known and the character set is not. The inventory row is the same.
   - The message is wrong for this case too ("undefined for fixed-length character types, and not told for others"): 10-12 does tell bytes (`sql.rs:6686`, `CobolSql.java:10858`).
   - Fix: a message of its own, and either widen USQ038 (what, searched with 26, 4.10.7) or register a new point; then Unspecified.java, inventory, docs/unspecified-behaviour.md and evidence in three languages.
3. That refusal is tested at the default level only (`cases.rs:3995`). Add a non-default level, such as `USQ038=unguaranteed`; cases.rs runs in Java too.
4. No test reaches a national item kept from a database. ansinat.cbl only describes. NVARCHAR2 comes as `Value::Text`; the byte branch of `national_fitting` / `nationalFitting` is met only when a program sets NATIONAL_CHARACTER = 2 for a CHAR column. Add an Oracle program with both, not ASCII, cut and whole.

Doubt, no fix asked: with NLS_LANG in UTF8 a supplementary character is two codes of three bytes, so the byte branch can cut between them; `nls::fitting` does the same.

Confirmed right:
- First review, 1: characters of UTF-16 in text and bytes, run and Java alike; Java's surrogate cut gives the same as Rust. 4-byte codes occur only in the UTF-8 sets there, so the count of 2 holds.
- First review, 2: RAW types 15, 23, 24, 95 do not touch NLS_LANG, by REF DATA or kept. The code is right; its test is point 1 above.
- First review, 3 and 4: the NLS_LANG refusal is tested at its FETCH, and sql.md agrees in en, zh, ja.
- PIC N as DATA is refused by `ansi_external` already, so leaving it out of `is_in_characters` loses nothing.
- No compile error found by reading: the closure in `national_fitting` ends before `end` is read, `national` is moved in one arm only, AnsiItem is Copy and PartialEq.
- 2026-12-26 03:54 pm: re-review: 4 points sent back (new point USQ100 reserved for RETURNED_OCTET_LENGTH of a national item).
- 2026-12-26 04:01 procobol-engineer: the four points of the second review done, see Log. Totals for the merge with T0624 (USQ091, USQ092): mine are 353 points, USQ 63, inventory 576 rows, USQ 75 rows; they need its two added, and the lists of unspecified_sql.rs both sides.
- 2026-12-26 04:01 pm: fixes seen in the tree; ready for the EC2 round of batch 279. In the round also run ansinchar against the JA16SJIS database (COBALTITE_ORACLE_JA16SJIS): the downstream system is Shift_JIS.
- 2026-12-26 04:40 pm: 03dcbead1 verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
