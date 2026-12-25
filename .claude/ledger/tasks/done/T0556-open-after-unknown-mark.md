---
id: T0556
title: "Pro*COBOL: a file OPEN ends with 'storage not known' after a USQ035/USQ076 mark the program never reads"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 33
progress: 100
started: 2026-12-25 19:43
finished: 2026-12-25 20:22
state: merged
worktree: ../koopa-rs-t0556-open-after-unknown
branch: t0556-open-after-unknown
depends: T0532
claims: crates/cobaltite-interp unknown::places (OPEN and other file statements), Java equivalent
commits: [dfe96b37b, 6744f349f]
updated: 2026-12-25 20:22
---

## Brief

From the T0532 re-review (Log of tasks/T0532-sqlerrd5-parse-offset.md). This refuses valid code, so it is high.

- unknown::places gives None for OPEN, so any not-known mark (USQ035 ORACA text, USQ076 SQLERRD(5)) ends the program at a file OPEN.
- Example: CONNECT, then OPEN of a file, then a SELECT, and only then a read of SQLERRD(5). The program never reads the unknown value before the OPEN, yet it ends there.
- This is older than T0532 (USQ035 has it).

Fix: a file statement must not end the program unless it actually reads or writes the unknown storage. Give OPEN, CLOSE, READ, WRITE and the other file statements their places, at the source.

Done means:
- Tests: the example runs; a program that does read the unknown value still ends where it reads it.
- Run and Java behave the same, or Java refuses before running.
- Remove the doc line T0532 adds about this, in en/zh/ja.
- 0 warnings; commit only green.

## Time
- 2026-12-25 19:43 → 20:01 runtime-engineer (18 min)
- 2026-12-25 20:02 → 20:07 reviewer (5 min, read-only review)
- 2026-12-25 20:22 → 20:31 reviewer (9 min, re-review)
- 2026-12-25 20:07 → 20:22 runtime-engineer (15 min, review fix)

## Log
- 2026-12-25 19:43 runtime-engineer: started; read unknown::places (cobaltite-ir/src/unknown.rs), check_known_in (interp), Java unknown_before, interp files.rs/sorting.rs to see what each file statement reads.
- 2026-12-25 19:50 runtime-engineer: places(operation, file lookup) now gives file statements what the interpreter reads: ASSIGN item, LINAGE values, record area (READ: key and short-record rest; WRITE/REWRITE/DELETE/START: area), RELATIVE KEY (READ by key/previous, START; WRITE/REWRITE/DELETE when not sequential), DEPENDING ON item, ADVANCING lines, report text; SORT USING/GIVING the ASSIGN of the other file. Writes (status, LINAGE-COUNTER, record of READ) forget marks via `defines`; RETURN did not, now does. Lowering callers (statements.rs accept_from_outside, undefined.rs forgetting_uses) pass no files: behaviour unchanged there. Compiled programs do not use places (they stop at the SQL statement, AreasUse::offset).
- 2026-12-25 19:51 runtime-engineer: test file_statements_after_sqlerrd5_not_known_8_3_3_4_usq076 (cases.rs, so Java too); docs en/zh/ja: limit line replaced, USQ076 added to the summary of points with values (line 622).
- 2026-12-25 19:55 runtime-engineer: EC2: check ir/interp/java --tests 0 warnings; interp --test sql 202/202, --test described 10/10, ir --lib 1/1.
- 2026-12-25 19:58 runtime-engineer: EC2: check --workspace --tests 0 warnings; java --test sql 231/231 (new test compared byte for byte), messages_in_source_encoding 10/10, descriptions 3/3; rules manual_pages 3/3.
- 2026-12-25 20:00 runtime-engineer: commit dfe96b37b; git show --stat: 10 files (ir unknown/statements/undefined, interp unknown/sorting/tests sql cases, java unknown, docs x3). progress 100 (all Done-means items).

- 2026-12-25 20:06 reviewer: verdict RETURNED (2 must-fix). (1) Java/run differ on WRITE/REWRITE/RELEASE FROM: java/src/unknown.rs:110 checks all places of the statement before it, so the record/area of Write/Rewrite/Release (ir/src/unknown.rs:162,167,193) is checked before the Move that record_of (ir/src/files.rs:1069-1070) puts first; after MOVE <unknown parameter text> TO OUTR, WRITE OUTR FROM KNOWN goes on in run (the Move clears OUTR) and ends in Java. Fix: in Java leave out places an earlier Move of the same statement wholly writes, or check per operation; add a test. (2) Untested new behaviour: only OPEN/WRITE/CLOSE and WRITE ADVANCING are driven; READ (also by RELATIVE KEY), REWRITE, DELETE, START, SORT USING/GIVING, RELEASE/RETURN (incl. the new defines, interp/src/sorting.rs:206) and report lines now go on, and a not-known ASSIGN data name / RELATIVE KEY / DEPENDING ON item now ends there: no test. Doubt (minor): ir/src/unknown.rs:185 says SORT-RETURN only gets a value, but interp/src/sorting.rs:45-53 reads it at SortBegin/SortEnd/SortGiving (not_stopped); no mark can reach SORT-RETURN today, so no wrong result, but comment and places are inexact. OK: other places match files.rs/sorting.rs reads (ASSIGN, LINAGE, area, RELATIVE KEY by access, DEPENDING ON, ADVANCING, report text); status/LINAGE-COUNTER/length/number writes go through defines; lowering callers with |_| None give None exactly as before; docs en/zh/ja equal, CJK spacing ok, USQ076 unguaranteed-only matches sql.toml; test covers default and measured with level texts.
- 2026-12-25 20:10 runtime-engineer: review fix: places(operation, Option<&Program>) (lowering passes None); SORT-RETURN added for SortBegin, SortEnd, SortGiving where !sorts_without_files (not_stopped). Java unknown_before: targets of earlier MOVEs of the statement (plain places) cover later places: skipped, or the moved-as-characters source checked under the place name; the file record area (no item) checked via area_text, skipped if no record of the file is named.
- 2026-12-25 20:15 runtime-engineer: tests file_statements_go_on_while_a_parameter_is_not_known (sequential, relative, indexed, variable, SORT USING/GIVING and procedures with RELEASE ... FROM, RETURN over an area with bytes of W, report line, WRITE/REWRITE ... FROM) and file_statements_reading_sqlerrd5_not_known_end_there_8_3_3_4_usq076 (RELATIVE KEY, DEPENDING ON, MF ASSIGN TO DYNAMIC; default and measured). First Java run: record areas refused (no item, fixed) and Java names SQLERRD where run names ERRD5 (same output and end): OTHER_WORDS entries.
- 2026-12-25 20:20 runtime-engineer: EC2: check --workspace --tests 0 warnings; java sql 233/233, messages 10/10, descriptions 3/3; interp sql 204/204, described 10/10; ir lib 1/1. Docs en/zh/ja line 768 extended. Commit 6744f349f (11 files, git show --stat checked).

- 2026-12-25 20:31 reviewer: re-review of 6744f349f: PASS. Both must-fix items are answered: Java leaves out places an earlier MOVE of the statement wholly filled, or checks its character source under the place name (java/src/unknown.rs covers/written), and checks record areas through area_text; the two new tests drive READ (also by RELATIVE KEY), REWRITE, DELETE, START, SORT USING/GIVING and procedures, RELEASE ... FROM, RETURN over a not-known area, a report line, and RELATIVE KEY / DEPENDING ON / ASSIGN DYNAMIC ending there at the default level and measured with level texts. SORT-RETURN is now in places exactly where interp/src/sorting.rs reads it (not_stopped, !sorts_without_files). places(op, None) while lowering still gives None for file statements, as before. Docs en/zh/ja equal. SQLERRD vs ERRD5 (java/tests/sql.rs OTHER_WORDS): I accept it as a message difference, not a T0556 defect. It is older than this task: Java checks SQL marks in Area.text() -> checkUnknown (Cobol.java:3361-3365, 3788), which names the place that was marked, not the item read. Stop point, output, USQ076 text and level text are the same. The mapping covers only this one test and gives its reason. Follow-up (medium, Java parity): Java should name the item read, then drop the two OTHER_WORDS entries. Minor doubt, not blocking: Java checks the whole character source of an earlier MOVE, so a FROM item longer than the record whose not-known bytes lie only in the cut-off tail ends in Java but goes on in run.

## Result
- Commits dfe96b37b, 6744f349f (review fix) on t0556-open-after-unknown.
- Review fix: Java leaves out what an earlier MOVE of the statement put into the record (WRITE/REWRITE/RELEASE ... FROM) and checks record areas via the area of the records; places takes the program and adds SORT-RETURN (SortBegin, SortEnd, SortGiving). Tests file_statements_go_on_while_a_parameter_is_not_known and file_statements_reading_sqlerrd5_not_known_end_there_8_3_3_4_usq076 (run and Java; Java names SQLERRD instead of ERRD5 via OTHER_WORDS). Tests after fix: java sql 233/233, interp sql 204/204, described 10/10, ir 1/1, java messages 10/10, descriptions 3/3, check --workspace 0 warnings.
- cobaltite_ir::unknown::places takes a file lookup and gives the file statements their places (see Log 19:50); interp passes the program's files, Java its IR files; RETURN forgets the marks of the record it puts into the area.
- Test file_statements_after_sqlerrd5_not_known_8_3_3_4_usq076 (Pro*COBOL Programmer's Guide 19, 8.3.3.4 p. 8-7; 10.2, 8-20; USQ035: 23, 7-6, 8-9): CONNECT, OPEN, WRITE, CLOSE, SELECT, DISPLAY SQLERRD(5) runs; DISPLAY SQLERRD(5) after the file statements and WRITE ... AFTER ADVANCING SQLERRD(5) LINES end there, default and `measured`; USQ035 the same. Run and Java equal (Java sql harness).
- Tests: interp sql 202/202, described 10/10; ir lib 1/1; java sql 231/231, messages_in_source_encoding 10/10, descriptions 3/3; rules manual_pages 3/3; check --workspace --tests 0 warnings.
- Docs: docs/{,zh/,ja/}unspecified-behaviour.md. Compatibility tables unchanged (a defect fix, no support row).
- Open: places are whole areas (record area, record written) rather than the bytes written, so a not-known byte past the written length still ends WRITE: conservative. Screen, message, command-line/environment, XML/JSON statements still give None (interp refuses while anything is not known; Java with parameters not known does not check them, the old gap in java/src/unknown.rs, unchanged).

## Notes for others
- 2026-12-25 18:51 pm: created from the T0532 re-review.
- 2026-12-25 19:42 pm: note: also add USQ076 to the summary paragraph of unspecified-behaviour.md listing USQ points with values, if it has one (missed by T0532; batch 269 merge note).
- 2026-12-25 19:43 pm: dispatched from main 88b4df16d (T0532 merged).
- 2026-12-25 20:01 pm: dfe96b37b verified; review dispatched. Java gap (screen/message/command-line/XML/JSON places unchecked) -> T0563.
- 2026-12-25 20:06 pm: review must-fix (WRITE FROM run/Java divergence; untested statements) sent to author.
- 2026-12-25 20:22 pm: dfe96b37b 6744f349f verified; re-review sent to a147b8e633fd6b25d.
- 2026-12-25 20:25 pm: re-review PASS (a147b8e633fd6b25d); ready-to-merge at 6744f349f. Follow-ups added to T0563.
- 2026-12-25 22:03 pm: merged in batch 271b (main 45294fdc8).
