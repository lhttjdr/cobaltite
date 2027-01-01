---
id: T1317
title: Micro Focus: RECORD CONTAINS with a level 78 constant gives the file variable length
short: MF：RECORD CONTAINS 写常量名时文件格式错，数据多出头部
state: merge-queue
wait_reason: "等空出人手：单元评审（T1272、T1317）或补测试行（T1262）"
updated: 2027-01-01 13:46
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1317
branch: t1317
depends: []
claims: []
progress: 100
batch: -
sprint: 2027-01-01
---

## Brief

Found by FILES-1380 of T1298 (branch t1298). RECORD CONTAINS L with 78 L VALUE 4: record_lengths (crates/cobaltite-ir/src/files.rs:128) reads numbers only, so the file gets variable length with headers: 144 bytes in place of 8 (FILES-1090, HRLHLHPDFB02). Look at every clause which takes a number and may name a constant (BLOCK CONTAINS, RECORD VARYING, OCCURS, LINAGE, and constant-names of ISO 2002 and GnuCOBOL), in run, compiled, Java, lint FIL003 (KNOWN of mf_plain_write.rs).

## Log

- 2027-01-01 13:25 test-reviewer: unit PASS at f224d8cd44. Read the rows FILES-1400..1459, 1490, 1491, 1570, file_cases.rs and the 228 new cases, T1317-code.tsv, points, logs tests.log (file_cases 49/49, rules 5+3+3), unit.log (plain_write 1/1), precheck.log (results ok; rules 46, file_cases 49, java --lib 10, semantics --lib 48; plain_write not built, disk full, rerun green), first-precheck-red-rule.log (mf_plain_write 2/2, ir --lib 29), review.log (interp 10 suites 612 passed, 5 ignored pre-existing), guide en/zh/ja. 228 cases: 227 compare the bytes of the files or refuse at the place with the page message; 1403c displays OCCURS length 4; expected bytes from the format rules and pages/cobc measurements. RENEW: the guide program is run as 187 programs in three ways (run/compiled/Java), new.dat and old.dat bytes, exit 1 for every end but complete, DIALECT unset; rows 1440/1441/1570 tested; FILES-1090/1091 green without KNOWN. Guide tells the count check with the number of records (step 4 "the right number"; "Compare the number of the records"). No Skipped/error/overflow/signal. Conditions for the batch/delivery: golden full, NIST, whole three_ways; the tests-for.py suites not in the logs (cli two_runs/java_names/flow_trace/compile/arithmetic_cases/strings_cases/table_cases/rules/user_rules/semantics/check_for; java mf_record_locks/run_records/programs/micro_focus/gnucobol/filled_binaries/keyed_and_sorted; guide tests of other-results.md; three_ways tests) run in the delivery full test; Windows read after push.

- 2027-01-01 08:52 runtime-engineer: corrected after the return, f224d8cd44 on t1317. RENEW writes new.dat, reads old.dat to its end first, DIALECT starts unset; KeyedFile.asWritten taken along (FILES-1570). file_cases 49/49. Precheck against 7eec5e7bda: ok but for plain_write, not built (disk of the machine full), run again alone: ok.

- 2027-01-01 07:42 runtime-engineer: code handed over, 7eec5e7bda on t1317 (batch310 e438ac095a joined, 681e216f0a). precheck of c8ad3b6052 against batch310 ok but for one rule (two questions for the dialect), corrected in 7eec5e7bda, whose precheck is ok. The rows GRF-147 to 155 of T1318 slice 2 and their page are not taken along: they are in 98a56b9719.

- 2026-12-31 20:50 design, after return 2: 98a56b9719, submitted. RENEW looks at the whole old.dat before it writes and refuses a right, empty or broken file in each dialect; the guide says first which files are not converted. The open point (OPEN notices an old file), agent time without reviews: Micro Focus about 1.5 h (page search 0.5, design and rows 0.3, Rust and Java 0.3, pool 0.4); a warning for IBM and ISO 1985 about 1.5 h more, and it reads the whole file at OPEN.

- 2026-12-31 20:44 design, after return 1: 9e74028de7, submitted. Missing dimension: how the new program meets a file which is there. Now a table in design/files.md and rows FILES-1430, 1434, 1442, 1444 to 1458; RENEW of the guide does nothing where data.dat is there. Guide: selfcheck/T1317-logs/guide.patch (this task alone; it and that of T1318 both add at the end of other-results.md, the second one goes in by hand from en/zh/ja*.md). Open: OPEN does not notice an old file (cost in the design page). Seen besides, not of this task: READ of a cut last record gives 04 in run and compiled, and ends with an error in Java (ISO 1985, program met-c10-in-ISO; GnuCOBOL, ren2-*-GC).

- 2026-12-31 20:18 design: 6d2fa91f8e, submitted. design/files.md "The numbers of the RECORD clause", FILES-1400 to 1458, matrix of 222 programs run on the base and on a trial build (three ways, check). New against the study: a report with VARYING FROM K2 would have stopped as well (FROM taken as the longest record); GnuCOBOL VARYING TO 10 with a number has no lengths today and cobc has them; H"04" of a GnuCOBOL constant has to be known or a right program stops; an old indexed file gives 39 (Micro Focus) or wrong records with 00 (IBM, ISO); SD with a constant longer than the GIVING record stops, as with the number. HRLHLHNOTN is the page for "integer".
- Where it stands: committed in t1317: design only. Guide text ready, not applied: selfcheck/T1317-logs/guide.patch (it has the section and row of T1318 slice 1 too; the parts apart: en1, zh1, ja1.md for this task, en2, zh2, ja2.md of T1318-logs, guide-table-rows.txt), renew.cbl and renew-indexed.cbl are its programs. The coder also adds "a constant for the number too" to docs/dialects/compatibility/execution.md (RECORD CONTAINS) in three languages, and takes FILES-1090 out of KNOWN. The trial in ~/.cobaltite/scratch-moved/T1317/design/rows is not to be built from. Next: design-reviewer.

- 2026-12-31 19:25 pm: study passed. Yes: IBM and ISO 1985 change with T1317 (a constant which is taken must have its value everywhere). Three slices: (a) T1317 with VARYING TO n; (b) T1318 slice 1 with T1210; (c) T1318 slice 2, the graph. Branch t1317 is at the tip of t1298 (a42f9715c); it goes into the delivery after 308 or, when ready, with it.

- 2026-12-31 19:21 feasibility: PASS, section 9 of the study; points in selfcheck. Programs and trial: ~/.cobaltite/scratch-moved/T1317/feas.

- Decisions of the PM (2026-12-31 18:41): D1 yes: LENGTH OF, data items, negative and text constants are refused with the page; D2 yes: VARYING TO n in this slice, before the constant; D3 yes: T1320; D4 yes: GnuCOBOL too. One branch t1317 with T1318, two slices, a commit and a gate each, on a tree with T1217 and T1298. The guide says: files written before with headers have to be converted (with a tested example), and Java opens another file than before.

- 2026-12-31 18:40 study: studies/T1317.md. One root, `record_lengths`/`varying_bounds` in ir/src/files.rs; also lost records (status 44) and wrong GnuCOBOL bytes; `VARYING TO n` refused with a literal. LINAGE, reports, BY VALUE SIZE and section numbers refuse a constant: own places. Programs: ~/.cobaltite/scratch-moved/T1317.

## Time

- 2027-01-01 07:46 → 08:52 runtime-engineer (code, after return 1; with the fix for 310, and T1406 beside it while tests waited)
- 2027-01-01 06:31 → 07:42 runtime-engineer (code)
- 2026-12-31 18:21 → 2026-12-31 18:40 task-investigator, study of T1317 and T1318 together
- 2026-12-31 19:25 → 2026-12-31 20:18 internal-designer, design of T1317 and T1318 together
- 2026-12-31 20:22 → 2026-12-31 20:44 internal-designer, corrections after return 1 of both

## Result

After the return, f224d8cd44: RENEW of the guide ends with 0 only behind "new.dat is complete"; each thing it can meet has its message, exit 1, old.dat unchanged: 187 programs in the three ways, rows FILES-1451 to 1455, 1458, 1459, 1490, 1491. What it cannot tell (a right file of RECORD VARYING; half the length with GnuCOBOL) is said in the guide.

Code at 7eec5e7bda: record_numbers (ir/src/files.rs) is the one reader of the clause, integer_in_clause (operands.rs) and integer_value (semantics) serve T1320 without a change. FILES-1400 to 1459, 1490, 1491 have their tests: 228 cases, each with the bytes of its files worked out from the rules of the formats; RENEW of the guide with 59 programs in the three ways; check with 37; USE FOR DEBUGGING with 8. FILES-1090 is out of KNOWN.

Affected: docs/using/other-results.md (en, zh, ja), "A constant in the RECORD clause".

Changed against the design, for its reviewer: (1) RENEW tells a record which cannot be written and stops: with VARYING TO alone a record shorter than those described got 44 and was lost without a word; the text says to describe the shortest one. (2) DEBUG-CONTENTS of GnuCOBOL had x"00" behind the record, with a number too: spaces now, measured with cobc 3.2.

Found in batch310 and corrected here, as rows 1448 g to i need it: javac refused a program with an indexed file of GnuCOBOL or ISO 1985 with records of several lengths whose record it never names (KeyedFile had no keepsRecord of its own, T1336). It is in 310 as long as this branch is not.

## Notes for others
- T1298 joined: the commit of T1317 takes FILES-1090 out of KNOWN in mf_plain_write.rs, or that test is red.
- 2026-12-31 23:01 pm: blocked: design passed (98a56b9719); the code starts when delivery 308 is on main (same files).
- 2027-01-01 13:46 pm: unit passed (conditions for the delivery: golden full, NIST, whole three_ways, the suites tests-for names not in the logs go to the full test of 312). Ready for 312.
