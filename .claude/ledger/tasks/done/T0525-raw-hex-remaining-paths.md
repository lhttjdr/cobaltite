---
id: T0525
title: "RAW still arrives as hex: GET DESCRIPTOR without DATA, Java DBMS_SQL route, SQLDA SELDVTYP 23"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 58
progress: 100
started: 2026-12-25 16:02
updated: 2026-12-25 17:00
finished: 2026-12-25 17:00
commits: [54dbee2d1]
state: merged
worktree: ../koopa-rs-t0525-raw-hex-paths
branch: t0525-raw-hex-paths
depends: T0519
claims: description sql (descriptor GET, method 4 SQLDA), Java CobolDatabase DBMS_SQL route
---

## Brief

Wrong data left after T0519: (1) ANSI descriptor items without DATA, read later by GET DESCRIPTOR, still hold hex, so GET into a VAR RAW host variable gets the hex characters as bytes; (2) Java's DBMS_SQL route (normal cursor with a LONG column at a JA16SJIS database) does not apply the hex-to-bytes conversion; (3) Oracle Method 4 SQLDA with SELDVTYP 23 not looked into: confirm on Oracle Free, fix if hex. Same basis as T0501/T0519.

Source: tasks/T0519-ansi-descriptor-raw-fetch.md and T0516-returning-raw-varraw.md (Result, Open). Done: code checklist of the ledger README (refusals at their place, Java same or refused before running, docs en/zh/ja, compatibility table, Oracle Free on the task slot).

## Time
- 2026-12-25 16:02 → 17:00 procobol-engineer (58 min)

## Log

- 2026-12-25 pm: created from the T0516/T0517/T0519 report.

- 2026-12-25 16:18 procobol-engineer: code written (Rust+Java): no-DATA ANSI items of TYPE 15/23/24/95 (neg. with TYPE_CODE=ANSI) get RAW bytes (ansi_raws, cut by LENGTH with INDICATOR/SQLWARN1); SQLDA SELDVTYP 15/23/24/95 told as raws (oracle_raws); GET DATA RAW-type item vs non-RAW host (and reverse) = USQ071 refused at every level (registry, Unspecified.java, inventory, counts). DBMS_SQL route: unreachable for RAW (withLong takes only CHAR/VARCHAR2/LONG/NUMBER/FLOAT); pinned by oracle-sjis/raw-descriptor-long. Tests: cases.rs ansi_raw_items_without_data_10_12_4_31, oracle/ansiraw-get, oracle/sqldaraw. progress 50 (code+tests written; compile, test runs, docs left).
- 2026-12-25 16:27 procobol-engineer: EC2 check --workspace --tests 0 warnings; rules unspecified_sql+manual_pages 3+9 ok; interp/java sql ansi: new test failed only on expected host name (':XC'), fixed. Docs en/zh/ja written (sql.md, java.md, compatibility, unspecified-behaviour, evidence/sql.md, inventory). Running unit reruns + oracle-test.sh (task slot, with JA16SJIS). progress 75.
- 2026-12-25 16:49 procobol-engineer: Oracle run 1 (task slot): description 67/67 + 13/13, cli oracle 21/21 (ansiraw-get, sqldaraw: run, compiled, answers, Java all match), oracle_sjis 7/8: raw-descriptor-long gave SQLCODE -1405 in run/compiled/Java alike (my program: NULL LONG item without indicator; fixed with REF INDICATOR). cases test: second refusal case has SQLWARN1 blank, and TYPE_CODE=ANSI shows TYPE -23; fixed. Added oracle/ansiraw-get-ansi (TYPE_CODE=ANSI, negative codes) for the database path. Rerunning: interp/java ansi, oracle with_the_database_and_with_the_answers, in_java_with_the_database, two_codes (sjis). progress 85.
- 2026-12-25 17:00 procobol-engineer: reruns green: interp sql ansi 10/10, java sql ansi 10/10; oracle-test.sh two_codes (oracle_sjis, 71 programs) 1/1, with_the_database 4/4 (incl. ansiraw-get-ansi, answers, Java). Committed 54dbee2d1. EC2 tmp cleaned, ec2.md line removed. progress 100 (all three paths of the brief done, tests green, docs en/zh/ja).
- 2026-12-25 17:20 reviewer: PASS for 54dbee2d1 (read-only, nothing built). Checked: the pages (10-12 Usage Notes, Table 4-9, 11-7, Table 11-2, Table 10-1) support each path; USQ071 is checked in sql.rs ansi_get and CobolSql ansiGet before any item is set, and cases.rs ansi_raw_items_without_data_10_12_4_31 reaches it in both directions under TYPE_CODE ORACLE and ANSI, at the default and at unguaranteed (interp + Java); Rust and Java are equal (is_raw_type/isRawType, oracle_raws/oracleRaws with the 0x7FFF mask, the byte cut in ansi_put_rows/ansiPutRows); DBMS_SQL route: DBMS_TYPES has no RAW, pinned by raw-descriptor-long (only new sjis files, PROGRAM_COUNT 71; the REF INDICATOR fixes the program's own NULL LONG, and ORA-01405 is correct without it). Not blocking: (a) a RAW longer than SELDVLN of an SQLDA RAW buffer is still refused with 'too long' by set_external_host, not cut (same open item as T0501/T0517); (b) the docs line 'Before T0525 those buffers got the hexadecimal characters' was inferred from the code path, not measured; (c) the USQ071 search record lists the guides only (10.2/12.2/19/26), no web search as evidence.md step 2 asks; worth adding when the next USQ point is recorded.
## Result
Commit 54dbee2d1 on t0525-raw-hex-paths.
- (1) ANSI items without DATA of TYPE 15/23/24/95 (negatives with TYPE_CODE=ANSI) now get RAW columns as bytes (to_database.rs ansi_raws + sql.rs is_raw_type; CobolSql ansiRaws/isRawType); LENGTH counts bytes, a longer RAW is cut with INDICATOR = length and SQLWARN1 (sql.rs ansi_put_rows; CobolSql ansiPutRows). Basis: 10.2, 10-12 Usage Notes ("external type of your host variable"), Table 4-9 on 4-31, Table 10-1 on 10-3.
- (3) Method 4 SQLDA buffers with SELDVTYP 15/23/24/95 now get bytes (oracle_raws / oracleRaws feed the same Database::nationals refresh as T0519). Basis: 10.2, 11-7 ("These codes determine how Oracle data is converted"), Table 11-2 on 11-12. Not measured before the fix: the code path defined the column as text, as in T0519's measured ANSI case.
- (2) Java DBMS_SQL route: no change needed; withLong takes only CHAR/VARCHAR2/LONG/NUMBER/FLOAT, so no RAW column goes there (comment in CobolDatabase.nationals). Pinned by oracle-sjis/raw-descriptor-long (RAW beside NULL LONG at JA16SJIS, run/compiled/Java/without orai18n).
- Refusal added: USQ071 unspecified.sql.ansi-get-raw-type-differs (scope SQL, refused at every level): GET DESCRIPTOR DATA from a no-DATA item of a RAW type into a non-RAW host variable, or from another TYPE into a RAW host variable; checked before any item of the GET is set (sql.rs ansi_get, CobolSql ansiGet). Registry, Unspecified.java (3 rows, regeneration test green), inventory row, counts (307 points, USQ 38, inventory 549, unknown 499, USQ row 61/57).
- Tests: cases.rs ansi_raw_items_without_data_10_12_4_31 (interp + Java: bytes, cut, INDICATOR, SQLWARN1; USQ071 both directions, TYPE_CODE ORACLE and ANSI, default + unguaranteed, nothing displayed after FETCH line); oracle/ansiraw-get, ansiraw-get-ansi, sqldaraw (run, compiled, answers, Java); oracle-sjis/raw-descriptor-long. Runs: check --workspace --tests 0 warnings; rules unspecified_sql 3/3, manual_pages 9/9; java unspecified 2/2; interp sql ansi 10/10; java sql ansi 10/10; Oracle full run: description 67/67 + 13/13, cli oracle 21/21; after fixes: oracle with_the_database 4/4, oracle_sjis two_codes 1/1 (71 programs).
- Docs en/zh/ja: using/input/sql.md, translation/java.md, dialects/compatibility/README.md, unspecified-behaviour.md (row + USQ071 paragraph + counts), evidence/sql.md (search record), unspecified-inventory.tsv.
- Not run: full interp/java sql suites (only the ansi filter), full Oracle suite after the last test-only fixes (filtered reruns covered all changed programs).

## Notes for others
- 2026-12-25 16:02 pm: dispatched after batch 263 (RAW branch merged, main 7810f2180).
- 2026-12-25 17:01 pm: 54dbee2d1 verified; review dispatched.
- 2026-12-25 17:04 pm: review PASS (54dbee2d1); ready-to-merge. USQ071 web search -> T0547.
- 2026-12-25 17:17 pm: in batch 267.
- 2026-12-25 17:18 pm: batch 267 stopped before the test (registry conflicts with e14d504f4, about 45 min needed, box stops 17:47). Next box round, first thing.
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
