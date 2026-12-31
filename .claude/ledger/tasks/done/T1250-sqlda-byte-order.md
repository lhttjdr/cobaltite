---
id: T1250
title: "OpenESQL SQLDA: an entry of SQLTYPE 500 (496, 492 by reading) is read and written big-endian"
short: "OpenESQL：SQLDA 整数项字节序错误"
state: merged
priority: high
size: S
estimate_h: 5
actual_min: 482
depends: [T1212]
claims: []
branch: t1250-sqlda
commits: [c2dba2c58, e0ad02798, 976a77943, de5f6ecc6, 49fdfefd3]
batch: 305
progress: 100
updated: 2026-12-31 13:05
---

## Brief

A COMP-5 item described by an SQLDA got 256 for 1 through ODBC, though the guide says COMP-5 (native byte order). Found by T0739/T1212, 2026-12-30. All types and lengths of the SQLDA, both directions, run, compiled, Java; also Db2 and HiRDB descriptors (their page decides). See also: with answers, a static CALL reads an OUT parameter and its indicator before the call, through ODBC it does not.

## Time

- 2026-12-30 18:12 → 18:31 task-investigator (study; both T1194 and T1250 in this time, 19 min)
- 2026-12-30 18:32 → 2026-12-30 18:50 feasibility-checker (check and design; T1260, T1194 and T1250 in this time)
- 2026-12-30 18:56 → 2026-12-30 19:08 feasibility-checker (designs after the return; all three in this time)
- 2026-12-30 19:12 → 2026-12-30 19:14 feasibility-checker (second return; T1260 and T1250 in this time)
- 2026-12-30 19:16 → 2026-12-30 20:07 procobol engineer (51 min, code)
- 2026-12-30 20:17 → 2026-12-30 20:53 procobol engineer (36 min, code, return 1; about 25 of them in the queue of local-run)
- 2026-12-30 20:54 → 2026-12-30 21:01 procobol engineer (words on HiRDB)
- 2026-12-30 21:03 → 2026-12-30 21:22 procobol engineer (code, return 2, paused by the user; mostly waiting for the design)
- 2026-12-30 23:44 → 2026-12-30 23:55 feasibility-checker (design after the code return, P31 and P32; PM decision for 3.0 and later; 11 min)
- 2026-12-31 01:30 → 2026-12-31 01:43 feasibility-checker (design return 3, 6 findings; 13 min)
- 2026-12-31 01:50 → 2026-12-31 01:54 feasibility-checker (design return 4, 6 findings; 4 min)
- 2026-12-31 02:00 → 03:01 procobol engineer (P31 code, tests, docs; 61 min)
- 2026-12-31 03:10 → 05:31 procobol engineer (continued after session restart; 141 min)
- 2026-12-31 05:45 → 05:54 procobol engineer (code return 3: P27 and self-check; 9 min)
- 2026-12-31 05:56 → 06:40 procobol engineer (unit loop on de5f6ecc6; 44 min)
- 2026-12-31 06:47 → 07:08 procobol engineer (unit return to code: P14 ODBC test and OSD-058; 21 min)

## Log

- 2026-12-30 18:31 task-investigator: Study done: studies/T1250.md, 3.5 h in 2 slices. OpenESQL settled by cck1742952470485: COMP-5 plain, 8192 for a COMP item, 4096 for a COMP indicator. COMP items with a plain SQLTYPE run right today and change. Open: web search for Db2 LUW and level 49, ODBC not run, decisions 1 to 4.
- 2026-12-30 18:50 feasibility-checker: Study passed, design handed over: OSD-001 to 028 in design/openesql-sqlda.md, USQ142, USQ143, warning for COMP items. HiRDB and no --sql fall under USQ142. Est. 4 h for the code (warning included). Open: web search, ODBC run.
- 2026-12-30 19:08 feasibility-checker: Design again (d8a1c1d5a), P18 to P21. Db2 by Table 33 of its guide, kept in reference/ibm; USQ142 is only for HiRDB and no precompiler. Est. 5 h: the list of items by address in three ways is new.
- 2026-12-30 19:14 feasibility-checker: Design after the second return, 24a158179: the sign of an indicator which is sent: OSD-039 to 046; a length never goes into one (USQ081).
- 2026-12-30 19:20 review, binding for the code: the row "without a warning" of "Who is affected" (address taken by a program without an SQLDA) speaks only of the number; add the indicator (OSD-046 sends NULL there), en, zh, ja.
- 2026-12-30 19:54 procobol engineer: code, tests, docs and design written, not run (no pool). The Java runtime compiles with javac; for the crates see the next line. 70 % by: code, rows and docs done, unit run open.
- 2026-12-30 20:07 procobol engineer: all crates and tests compile without a warning (selfcheck/T1250-logs/check.txt); docs 11 of 11, unspecified and unspecified_sql 73 of 73 (docs.txt, rules.txt); precheck.py text finds nothing. No program was run with the new code.
- 2026-12-30 20:53 procobol engineer: return 1 done, P22 to P30; base is ec4e3d472 (24a158179 with the pick of 6fa19ec44). 267 programs, rows OSD-047 to 051 new. All crates compile without a warning, the Java runtime too; docs 11 of 11. unspecified tests not run again (registry unchanged). No program run with the new code.
- 2026-12-30 20:53 procobol engineer: DESIGN QUESTION, not settled by the code. P30 found the HiRDB 10 UAP guide on the web: it tells the order of the bytes (8.2.11, little-endian without -Xb, big-endian with it) and has data codes of its own (one byte, 240 INTEGER, 244 SMALLINT, 192 VARCHAR; Appendix B.1). So "no manual of HiRDB is at hand", in USQ142, its messages, the guide and the design, is false, and 500, 496, 492, 448 and 456 are no codes of HiRDB at all. The code still refuses HiRDB by USQ142, as designed. Record: docs/evidence/sql.md#sqlda-order-of-bytes; pages: ~/.cobaltite/scratch-moved/T1250/hirdb.
- 2026-12-30 21:01 procobol engineer: the question on HiRDB is decided by the PM: nothing changes in what is executed; its codes are T1284. Words corrected in USQ142 (sql.toml, Unspecified.java), the messages of Rust and Java with their 21 cases, guide and point in en, zh, ja, design page and table, evidence. The entry on the web search of USQ142 and USQ143 has Japanese and Chinese too.
- 2026-12-30 21:04 procobol engineer, for the author of the design (P31): the sentence "the length field must be defined as COMP-5" is in reference/ also in dbdtyp.htm of server-express-2.0.11-sp1, server-express-2.2-sp1 and net-express-5.0-ws3; by a search it is not in net-express-3.0, 3.1, 5.1-wp1, 6.0 and server-express-5.1-wp2. A value by release can come from the rule files (`since."NE-4.0".run` in MF-run.toml). HiRDB (P32): its message now says "name the host variables in USING or INTO instead of the SQLDA", tried with --sql hirdb on main; OSD-038 and the page (Points, Words, Who is affected) still have 484 and MOVE 0 for it. My edits of design/ (rows OSD-047 to 051, HiRDB) are uncommitted in the worktree: keep them. I touch design/ no more until your commit is named here.
- 2026-12-30 21:22 procobol engineer: PAUSED by the user's wish. Where it stands:
  - Done: P22 to P30, and the words of P32 in code, sql.toml, Unspecified.java, guide and points (en, zh, ja), evidence. 268 programs in openesql_sqlda_cases.txt, written by cases.py in ~/.cobaltite/scratch-moved/T1250/code.
  - Uncommitted: everything, design/ too, in koopa-rs-t1250-sqlda on ec4e3d472; copy: t1250.patch in that folder.
  - Checks: docs 11 of 11 before the last words on HiRDB (guide, points, evidence). The check of cobaltite-java and cobaltite-description was under way on this machine: check2.log in that folder. No pool run of this task is under way; no program has run with the new code.
  - Next: 1. P31 waits for the commit of the design author (length of 448 and 456 by release), none yet; 2. code it, Rust and Java, cases, guide in three languages, evidence; OSD-038 and the page still have the old remedies for HiRDB; 3. docs, rules and check by local-run; 4. submit at the gate; 5. "Pool" below after the review.

- 2026-12-31 01:43 feasibility-checker: design return 3 corrected in 1540e0cab (t1250-sqlda, only design/openesql-sqlda.md and design/cases/openesql-sqlda.tsv). 1: SX 2.2 SP1 dbdata.htm and classic/dbdata.htm of SX 4.0 SP2 give 454/455 for fixed-length character, no 452, no 492 (bigint 484); the remedy of USQ143 is by release group: 454 in SX 2.2 and in NE 4.0/5.0, SX 4.0 SP1/SP2, SX 5.0 (table of SX 4.0 SP2); 452 in the other settled releases and (ours, Table 33 of Db2 guide) before SX 2.0; new row OSD-059 and rows OSD-055/056; matrix has a cell for every release of releases/MF.toml (53) and GC. 2: design.tsv line 22 corrected. 3: edges run on main built binary for all 53 releases and MF alone: 768 for 3 in each, log ~/.cobaltite/scratch-moved/T1250/design2/edges.log. 4: OC 4.1 fhsqld.htm (no table), NE 3.0/3.1 dbdtyp.htm. 5: Who is affected rows split HiRDB/no precompiler; Words: HiRDB replaces the whole tail (no 484, 452, MOVE 0); OSD-038/042. 6: COBOL-3.2 (level 10) in the releases before SX 2.0. docs 11/11 (design2/docs-r3c.log). Not compiled or run with the new code.

- 2026-12-31 01:54 feasibility-checker: design return 4 corrected in b999eb63a (t1250-sqlda, only design/openesql-sqlda.md and design/cases/openesql-sqlda.tsv). 1: 454/455 taken as fixed-length character in in_sqlda/inSqlda as 452/453 and in is_string/CobolDescription.isString; Descriptor fixed_length_code; new row OSD-060 runs the 454/455 remedy in SX 2.2, SX 4.0 SP2 and 12.0 (fnw ESQL-CHAR-FIXED). 2: messages select even/odd by fixed_length_code and the parity of the refused SQLTYPE (453/455 for 449/457); row OSD-061. 3: USQ142 length message and the no-precompiler row follow the release group when the rules are Micro Focus (452/453 for Db2 and GC); row OSD-062. 4: SQL Option Help rhsqda04.htm of SX 4.0 SP2 and 5.0 is SQL Option/XDB, not OpenESQL (dbintr.htm names the three preprocessors separately); not in the OpenESQL table (408 for LONG VARCHAR, 454/455 at SX 2.2/4.0 SP2). 5: COBOL-3.2 and levels before OC 4.1 have no page; nearest fhsqld.htm of OC 4.1, ours. 6: design.tsv line 27 attribution fixed (own tables, 454 group ours by SX 4.0 SP2, before SX 2.0 Table 33); MF:NE-5.1 token named in page, OSD-055/059, matrix. docs 11/11 (design2/docs-r4.log); matrix has rows for 454 acceptance (tried on main: not supported: SQLTYPE 454) and the USQ142 length message. Not compiled or run with the new code.

- 2026-12-31 02:38 procobol engineer: P31 coded from b999eb63a: Descriptor.settled_length/fixed_length_code from IR (is_micro_focus and versions() after meant), 454/455 fixed-length character in in_sqlda/inSqlda and is_string/CobolDescription.isString, USQ142/143 length messages and remedies by release group and parity, warning for a COMP length and 8192, docs en/zh/ja, cases 052-062 and rows updated (400 programs). Check workspace clean; Java runtime compiles; docs 11/11; rules tests 79 passed; runtime pointer 6. Base red: javac -Werror Cobol.java:307 (trial merge of T1221); Java sql suite fails before running (as T1188 log). Testing in pool.

- 2026-12-31 03:41 procobol engineer: Rules::sqlda_length_of_release in cobaltite-rules (IR asks it; dialect_questions green, rules all green locally). Precheck red at dialect_questions of the first commit fixed by the amend c2dba2c58; precheck rerun.
- 2026-12-31 03:38 procobol engineer: committed c2dba2c58 on t1250-sqlda (amended from c9cbe493f to move the release question into Rules::sqlda_length_of_release, as dialect_questions requires) (58 files; tests and docs with the code). Tests: openesql_sqlda 400 programs three ways and 8 tests green (full2-p31.log); runtime pointer 6, rules 79, semantics ids 1, docs 11; interp sql 37; java unspecified 2; java sql 539/544 with T1221 lock fix applied temporarily and reverted (5 red are base T1192/trial: GI/R ambiguous, password masking; java-full-p31.log), without it red at Cobol.java:307 javac -Werror (base T1221, as T1188 log; java-base-red.log). Precheck ec4e3d472 started. Test fixes to previous coder's cases: described() answer rows=[]; check/lint/graph analyze via project; osd-004-double 1.50; osd-033 missing rules text; USQ142 length text; 034-comp COMP value 512 and warning reached 2 times.

- 2026-12-31 05:48 procobol engineer: return 3 fixed in de5f6ecc6: guide row USQ142 length remedy in en/zh/ja now names db2 and the release-dependent OpenESQL (USQ143 before SX-2.0 and with 8192); T1250-code.tsv lines 10, 12, 21, 27, 28, 30 corrected (length message names both, 400 programs run three ways evidence tests.log, Options maker in interp cases.rs:81, P27, needs is new here, HiRDB words decided) and third cause line added. docs 11/11; precheck 976a77943 base started.

- 2026-12-31 06:40 procobol engineer: unit loop on de5f6ecc6 in the pool, distinct logs in selfcheck/T1250-logs: tests.log (runtime pointer 6, rules dialect_questions 3/unspecified 26/unspecified_sql 47, semantics ids 1, openesql_sqlda 8 tests 400 programs three ways, interp sql targeted 37, java unspecified 2); docs.log (local-run docs 11/11); interp-base-red.log (interp lib+sql 498 passed 4 failed base T1192/trial); java-with-fix.log (java sql 539 passed 5 failed base T1192/trial, T1221 lock fix applied temporarily and reverted); odbc.log (description lib odbc 37, interp odbc 97 passed 2 failed base T1192/trial, T1250 OSD-006/014 passes); precheck-unit-de5f.log (de5f6ecc6 vs c2dba2c58: commit/text/check/clippy/rules ok, tests red only 4 base T1192; 46 rules tests ok); precheck-base-reds.log (c2dba2c58 vs ec4e3d472: results/tests red only base trial reds); precheck-return3.log (de5f6ecc6 vs 976a77943: all ok, 46 rules tests). Worktree clean after reverting the temporary T1221 lock fix.

- 2026-12-31 07:01 procobol engineer: unit return to code fixed in 49fdfefd3: existing ODBC test one_item_for_two_uses_in_every_statement_through_odbc uses MOVE 8693 (501 + 8192) for its COMP item N (guide Who is affected, P14); selfcheck valid line P14 updated. OSD-058 now has big_endian_rules_with_mf_vc_2_3_u2 (own rule file syntax MF:VC-2.3-U2, run.byte-order big-endian): 448 with COMP and COMP-5 length gives text, no warning/point, run/compiled/Java; row OSD-058 yes/yes/yes ok; selfcheck valid+cause lines added. Rerun: openesql 9 passed, interp sql 498/4 base T1192, ODBC 98 passed/1 base T1192 (one_item and our order test pass), docs 11/11; precheck 49fdfefd3 vs de5f6ecc6 commit/text/check/clippy/rules ok, tests red only 4 base T1192 (precheck-return4.log).

- 2026-12-31 07:08 procobol engineer: unit loop rerun on 49fdfefd3: tests.log (openesql_sqlda 9 tests/400 programs three ways including big_endian_rules_with_mf_vc_2_3_u2; rules 3+26+47, runtime 6, semantics 1; interp targeted 37 and java unspecified 2 on unchanged cases); docs 11/11; interp-base-red.log 498 passed/4 failed base T1192; odbc.log description 37 passed, interp 98 passed/1 failed base T1192 (one_item and OSD-006/014 pass); precheck-return4.log 49fdfefd3 vs de5f6ecc6 commit/text/check/clippy/rules ok, openesql 9 passed, interp 498/4 base. Java sql full unchanged since de5f6ecc6 (java-with-fix.log 539/544 base T1192; changed cases.rs test is through_odbc, skipped without COBALTITE_ODBC); pool machines later none running.

## Pool

After the code review, on one machine (after midnight, UTC+9). R = /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh, W = /home/demo/Workspaces/koopa-rs-t1250-sqlda. In this order; each output into a file.

1. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-runtime pointer && cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test unspecified_sql --test docs_contents --test manual_pages --test design_cases && cargo test --locked --no-fail-fast -p cobaltite-semantics ids'`
2. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test openesql_sqlda -- --nocapture'` (267 programs, three ways, and the project file, the rule file and the JSON; grep `kipped`; one: `COBALTITE_CASES=OSD-029`)
3. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql -- descri sqlda method_4'`
4. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-java --test unspecified --test sql'`
5. ODBC, once (OSD-006, OSD-014): `$R any $W 'bash tools/odbc-test.sh'`; grep `order_of_bytes_behind_an_sqlda_through_odbc` and `kipped`
6. Committed, once: `$R any $W 'tools/dev/precheck.sh ec4e3d472'`

If 4 says that Unspecified.java differs: its rows of USQ142 and USQ143 were made by a script from those of USQ128 and USQ135; `COBALTITE_WRITE_UNSPECIFIED=1` writes them.

## Result

Committed on t1250-sqlda: c2dba2c58 (code, tests, docs; amended from c9cbe493f to move the release question into `Rules::sqlda_length_of_release`, as dialect_questions requires), e0ad02798, 976a77943 (the ODBC type test through an overloaded call: 492 at COMP-5 sends BIGINT and 8684 at COMP sends numeric), de5f6ecc6 (P27 guide row en/zh/ja: USQ142 length remedy names Db2 and the release-dependent OpenESQL), 49fdfefd3 (P14 ODBC test uses 8693 for its COMP item N; OSD-058 big_endian_rules_with_mf_vc_2_3_u2 test and row). Design b999eb63a as passed.

What the code does (P31 code of the design):
- Descriptor.settled_length and fixed_length_code from Rules::sqlda_length_of_release (is_micro_focus, versions() after meant): length of 448/449/456/457 is COMP-5 for Db2 and for OpenESQL with Micro Focus rules from Server Express 2.0 on; USQ143 before SX-2.0, without a release of Micro Focus (GC) and with 8192 in every release; fixed_length_code 454 in SX-2.2, NE-4.0, SX-4.0-SP1/SP2, NE-5.0, SX-5.0 (LEVEL-11 via meant), 452 elsewhere.
- 454/455 accepted as fixed-length character in in_sqlda/inSqlda and included in is_string / CobolDescription.isString; warning for a COMP length (settled releases) and for COMP-5 with 8192, with the settled_length/8192 wording; USQ142/143 remedies by release group and parity (452/453 or 454/455; 449/457 odd); USQ142 length message follows the release group for MF rules; HiRDB words only USING/INTO; Java either.
- Docs en/zh/ja: guide (order of bytes, Who is affected), unspecified-behaviour.md, compatibility README and execution, other-results, evidence/sql.md, inventory; table rows OSD-017/018/034/038/047/048/050/052..062; 400 programs in openesql_sqlda_cases.txt.

Tests (logs in selfcheck/T1250-logs):
- openesql_sqlda: 400 programs run, compiled and Java, 8 tests green (tests.log); includes OSD-052..062, 454/455, release groups, parity, USQ142/143 messages and remedies; check/lint/graph green; the guide example runs.
- runtime pointer 6, rules 79 (incl. unspecified_sql 47, dialect_questions), semantics ids 1, docs 11; interp sql 37 targeted and 498/502 full (4 base T1192/trial reds: GI/R ambiguous, dynamic_statements); java unspecified 2 and java sql 539/544 with T1221 lock fix temporarily applied and reverted (5 base T1192/trial reds), without it base red Cobol.java:307 javac -Werror (T1221; T1188 log).
- ODBC (bash tools/odbc-test.sh): description lib 37 passed; interp sql 97 passed, 2 failed (base T1192/trial: a_group_in_every_statement..., one_item_for_two_uses...); order_of_bytes_behind_an_sqlda_through_odbc_cck1742952470485_ocn1742952539566 passes (OSD-006/014: values and types of 492/8684 through SQLDA) (odbc.log).
- Precheck de5f6ecc6 against 976a77943 (docs only): commit, text, check, clippy, rules, tests ok (46 passed; precheck-return3.log). Precheck 976a77943 against c2dba2c58 (test-only commits): commit, text, check, clippy, rules ok; tests FAILED only base T1192/trial (interp sql 498 passed, 4 failed: GI/R ambiguous, dynamic_statements password masking; precheck-tests-only.log). Precheck c2dba2c58 against ec4e3d472: commit, text, check, clippy, rules ok; results FAILED (331 programs, all base trial work T1125/T1192/T1143/T1213, none EXEC SQL), tests FAILED (base reds: T1192 4 interp + 1 ir T1125 + java base Cobol.java:307 and T1192 5); T1250 tests in precheck: openesql_sqlda 16 passed, description 109, runtime 302, rules 225, semantics 47, cli lib 0?; log precheck-base-reds.log.

Open: none. Base reds of the trial branch remain (T1125/T1192/T1143/T1213 and T1221 Cobol.java:307), none T1250.

## Notes for others

- Corrected by 6fa19ec44, picked here: 24a158179 does not compile in Java: `isAlphanumeric(int)` stands twice in CobolSql.java, from the join of T1192. Taken out here and in koopa-rs-t1194-sql, the same one of the two. At 19:50 it was still twice in the trees b302two, b303try, t1187, t1188, t1191, t1192, t1193 (two trees), t1226, t1236, t1254, t1256, t1257, t1261, t1268, t1269.
- Files which T1194 and T1260 change too: crates/cobaltite-description/src/sql.rs, crates/cobaltite-interp/tests/sql/cases.rs, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-java/tests/sql.rs, docs/dialects/compatibility/README.md and docs/using/input/sql.md, both in en, zh, ja. Other functions and paragraphs.
- each_lowered and java.rs name every field of cobaltite_semantics::Options now: a task which adds a field has to give it there.
- 2026-12-30 20:54 PM: HiRDB: T1250 keeps its refusal for little-endian (USQ142) and big-endian as today, with true words: HiRDB has codes of its own (UAP guide, App. B.1, 8.2.11), its SQLDA is not executed yet (T1284). No 'no manual at hand'.
- "HiRDB: its manual could not be read" stands in places of other tasks too, and the manual can be read now: crates/cobaltite-ir/src/sql.rs:1651 and 3425 with the test in cases.rs:20833, docs/using/input/sql.md:365 (zh, ja 333), docs/evidence/sql.md#hirdb-binary-host-variables, design/mf-long-binary-items.md:30, OES-075. itpfdoc.hitachi.co.jp leaves out its intermediate certificate: fetch the one which its certificate names (cacerts.digicert.com), add it to the system roots, and give both to curl with --cacert; it then verifies (~/.cobaltite/scratch-moved/T1250/hirdb/bundle.pem).
- 2026-12-30 21:21 feasibility-checker: PAUSED (the user's wish), design correction for P31 and P32. NOT committed, NOT submitted at the gate.
  - Found: the SQLDA's own table of SQLTYPE has a COMP-5 length for 448 in Server Express 2.0 to 2.2, 4.0 SP2 (ja), 5.1 and Enterprise Developer 2.1 to 2.3 (HRDBRHESQL18, rhesql18.htm, dbdata.htm). So 2.3 is settled too, against the decision of the PM. From 3.0 on the table has no items; 456 is in no OpenESQL list. 500, 496, 492, 452 are confirmed, indicators not named.
  - Written: releases SX-2.0 to VC-2.3-U2 take COMP-5 with a warning, all others and 8192 stay USQ143; HiRDB without 484. Page section "The length of 448 by release"; rows OSD-017, 018, 034, 038, 047, 048, 050 changed, 052 to 058 new, without tests; words for `searched` and evidence are in the page. Matrix and design.tsv done, proof "whole".
  - Uncommitted in koopa-rs-t1250-sqlda: design/openesql-sqlda.md and design/cases/openesql-sqlda.tsv, with the coder's own changes in them. Before my edit: ~/.cobaltite/scratch-moved/T1250/dtyp/w0.md, w0.tsv.
  - For the commit, my changes alone on HEAD: h1.md, h1.tsv there, or trial commit 40e1ddcf5 (worktree ~/.cobaltite/scratch-moved/T1250/koopa-rs-t1250-check, to be removed).
  - Tests: local-run docs of the trial commit 11/11 (docs1.log there); that of the worktree still waits in the queue (docs2.log). Left: read it; commit design/ only; gate.py submit T1250 design; then the coder.
  - For the PM: evidence.md lets older books count where the later are silent; by that COMP-5 could hold from 3.0 on too, and USQ143 be left for 8192 only.
- 2026-12-30 23:55 feasibility-checker: design resubmitted in 993a98dfc (t1250-sqlda, only design/openesql-sqlda.md and design/cases/openesql-sqlda.tsv, with the coder's edits of them kept). PM decision applied: from 3.0 on the length is COMP-5 too, with the warning for a COMP length, as the SQLDA pages from 3.0 on list only names and values and the older books count (evidence.md); USQ143 is left for 8192 (every release), for the releases before Server Express 2.0 (OC-4.1, NE-3.0, NE-3.1 and earlier levels) and for rules without a release of Micro Focus (GC). `settled_length` by `is_micro_focus` and the place of the release in the order of releases/MF.toml (`versions()`, after `meant`), because `release_of_micro_focus` gives `VC-12.0` for GC too. Rows OSD-017, 018, 034, 035, 047, 048, 050, 055, 056; words for the three USQ143 messages (865/8192), for the USQ142 length message and for the length warning without and with 8192 at `unguaranteed`; Who is affected; matrix and design.tsv. docs 11/11 with local-run (design2/docs.log). Not compiled or run with the new code; P31 is coded by the coder after the design review.
  - Slip: for some minutes I had put these two design files into koopa-rs-t1194-sql, and restored them to its HEAD; I had not looked first whether they were changed there. No script or patch of its coder names them.
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
