---
id: T0623
title: "Java, JA16SJIS client and database: INSERT INTO t VALUES (:1 || n) into a CLOB gives ORA-01489, run stores the row"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 37
progress: 100
state: merged
worktree: ../koopa-rs-t0623-java-clob-1489
branch: t0623-java-clob-1489
depends: T0605
claims: crates/cobaltite-java/src/CobolDatabase.java (binds), apps/cobaltite-cli/tests/oracle_sjis.rs
---

## Brief

Seen once in a probe of T0605 (tasks/T0605-oracle-shared-cursor-binds.md), not pinned by a test, cause unknown: 3998 bytes of double-byte text, :1 || n into a CLOB column, JA16SJIS client and database (the downstream set-up): ORA-01489 in Java, a row in run. Reproduce with a test, find the cause (bind type or length counted in the driver, VARCHAR2 4000-byte limit against a LONG bind), fix it so Java equals run, or refuse before sending as "not yet". Look at the neighbouring lengths and at AL32UTF8. Docs en/zh/ja if a claim changes.

## Time
- 2026-12-26 02:56 → 2026-12-26 03:27 procobol-engineer (31 min)
- 2026-12-26 03:32 → 2026-12-26 03:38 procobol-engineer (6 min)

## Log

- 2026-12-26 02:54 pm: created from the T0605 report.
- 2026-12-26 02:59 procobol-engineer: reproduced (probe, both databases, run and Java): ORA-01489 for :1 || literal and :1 || :2 wherever the JDBC driver sizes the bind to at most 4000 bytes and run to more; also a silent difference: REPLACE(:1, ...) gives 3999 bytes in Java, 5994 in run. So the declared size of the bind decides, not the value. Looking for a way to size it in the driver.
- 2026-12-26 03:27 procobol-engineer: cause: Oracle (MAX_STRING_SIZE=STANDARD) types an expression by the declared size of the bind. Fix in Java: defineParameterTypeBytes (Jdbc.sizeBinds), raw route `(UTL_RAW.CAST_TO_VARCHAR2(:n) || :En)`; run's host table binds a CHARF as CHAR(n), not po2 (oracle.rs execute_many).
- 2026-12-26 03:27 procobol-engineer: also found and fixed: Java's DBMS_SQL route (LONG column) gave ORA-06502 for a column name over 32 bytes; now DESCRIBE_COLUMNS2.
- 2026-12-26 03:27 procobol-engineer: tests run on EC2, both databases, nothing skipped: `the_declared_size_of_a_text_bind_t0623` ok (with the two pinned gaps); `a_text_in_the_set_of_the_database_t0605` ok (now with 16383/16384 for ORA-17056, and the grown text in a host table and with RETURNING, default and unguaranteed).
- 2026-12-26 03:27 procobol-engineer: the box was stopped (user decision, cost) while `cargo test -p cobaltite-java` ran: no result. Docs en/zh/ja were written after that. Everything is uncommitted in the worktree. Progress 85%: code, tests and docs written, final checks not run.
- 2026-12-26 03:42 procobol-engineer: review items fixed, not compiled and not run (box stopped). 1: the length of TYPE 96 / BNDDVLN goes into Bind.size (SentAs in CobolSql); ANSI and SQLDA cases with NULL, 500 and 2500 bytes. 2: one source and one own text for each option and each of run and Java. 3: PIC X(2001) VALUE ALL X"FF", refused at the default level and with unguaranteed, no row kept.
- 2026-12-26 03:42 procobol-engineer: doubts: SELECT RPAD(:1, 9000) at JA16SJIS now takes 33 DUMP pieces where a long bind stands before the last FROM (raw, bindBeforeFrom), case COL added; a bind inside an inline view is not widened, a longer value there is refused at the FETCH (dumpedBytes). narrowChars leaves rows of different lengths alone. DESCRIBE_COLUMNS2 cited as GUID-D78D23FA. RAW into LONG: watch long-8790.
- 2026-12-26 03:42 procobol-engineer: finished T0623 state alone: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/T0623-finished.patch (applies on e6e325617; checked). T0571 lies on top in the worktree; both together: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/T0623-and-T0571.patch.
- 2026-12-26 04:45 procobol-engineer: for the pm: cargo check 0 warnings, description/java/interp/manual_pages green. Left: the Oracle run (task slot, both tasks) is still going; failing so far a_text_bind_of_a_block_has_the_declared_length_t0571 (run right at the default level, so Java or measured) and the_declared_size_of_a_text_bind_t0623. If T0571 needs more than 15 min, T0623 is committed alone.
- 2026-12-26 04:42 procobol-engineer: the first full Oracle run found a regression of this task: at JA16SJIS `raw || :En` drops a first byte at the end, so X'4182' was stored as X'41' (oracle_sjis returning-4182, Java). Fixed: `NVL(UTL_RAW.CAST_TO_VARCHAR2(:n), :En)`, which keeps it and gives the same 32767 bytes (measured with DUMP and LENGTH). The review saw `||`: this one line and its expected texts are new. Also the SQLDA test had an indicator of 2 bytes where the runtime needs 4 (test only; width itself is T0632).
- 2026-12-26 04:57 procobol-engineer: committed as 8abb6a23a, one commit for both tasks, as T0623 alone was never tested. Progress 95%: review of what changed and the batch are left.

## Result

Commit 8abb6a23a (T0623 and T0571) in t0623-java-clob-1489. cargo check 0 warnings; cobaltite-java --test sql 253, cobaltite-description 64, cobaltite-rules 80 + manual_pages 3; interp --test sql 224, cases.rs unchanged since; tools/oracle-test.sh, task slot, both databases: description 81 + 13, oracle 41/41, oracle_sjis 8/8, nothing skipped. New since the review: NVL instead of || for a text sent as a RAW (asBytes), see the Log. Probe tables, procedure and folders on the box are deleted. The two gaps are T0626.

## Notes for others
- 2026-12-26 03:27 procobol-engineer: two gaps stay, pinned by the T0623 test and in interpreters.md; Java does not refuse them. (a) SQL inside a PL/SQL block with a short VARCHAR2 bind: ORA-01489, or silently cut to 4000 bytes by RPAD, where run gives the longer text. (b) SQL with a CHARF of 1001 to 2000 bytes that are no valid UTF-8, AL32UTF8 client and database: ORA-01489. This misses the brief's "equal or refused"; a refusal would also hit common valid code such as WHERE X = UPPER(:1). PM: a follow-up task, or decide on refusing.
- 2026-12-26 02:55 pm: dispatched from e6e325617 (T0605) in t0623-java-clob-1489; estimate 0.7 h.
- 2026-12-26 02:55 pm: from the T0605 re-review: CobolSql.java:11407 still names the removed select_lobs (fix here); the grown-text refusal has no test in a host table (executeMany) or RETURNING; the 16383 limit of ORA-17056 is inferred from 16380 (passes) and 16386 (fails).
- 2026-12-26 03:27 pm: gaps (a) and (b) go to T0626; do not refuse (a), it would hit WHERE X = UPPER(:1). Next EC2 round: the tests left, commit, drop the CBL_P623* objects and probe folders, then review.
- 2026-12-26 03:29 pm: review of the uncommitted working tree dispatched, before the EC2 round.

## Review

- 2026-12-26 03:32 rules-reviewer: uncommitted work on e6e325617 MUST-FIX (3).
  1. NULL CHARF from a descriptor or SQLDA still bound too short: crates/cobaltite-java/src/CobolSql.java:7318 (kindsGiven: USING DESCRIPTOR, ANSI and Method 4) never sets Bind.size; charSize (CobolDatabase.java:1512) takes 1 byte for a NULL, run binds Char(length) from LENGTH/BNDDVLN (to_database.rs ansi_kinds/oracle_kinds -> sent_kind). Failing: AL32UTF8 both, TYPE 96, LENGTH 1500, INDICATOR -1: :1 || RPAD('b',4000) || 'c' ORA-01489 in Java, a row in run; RPAD(NVL(:1,'a'),9000) silently cut to 4000. Pass the length with the kind, add ANSI and SQLDA cases (or pin and document as a third gap).
  2. apps/cobaltite-cli/tests/oracle.rs, gaps part of the_declared_size_of_a_text_bind_t0623: own is made once per source, but the source runs under PICX=VARCHAR2 and CHARF in parallel with different expected results. One source and one own per option.
  3. CobolDatabase.java:4542 (CHARF over 2000 bytes, now only bytes not valid UTF-8 at AL32UTF8): no program reaches it. Add PIC X(2001) VALUE ALL X"FF": message, nothing stored.
  Doubts: JA16SJIS both, SELECT RPAD(:1,9000) itself: raw() sizes DUMP pieces from a describe without binds, add a case; RAW into LONG: watch long-8790 in oracle_sjis; narrowChars pads shorter rows of a host table if converted lengths differ (US7ASCII only); DESCRIBE_COLUMNS2 cited without a page ID.
- 2026-12-26 03:32 pm: sent back; then T0571 code first on top.
- 2026-12-26 03:43 pm: fixes reported; re-review with T0571 dispatched.
- 2026-12-26 03:46 rules-reviewer: re-review of T0623-finished.patch on e6e325617, by reading only: PASS. The 3 MUST-FIX are settled: 1 CobolSql.java SentAs/sentKind carries LENGTH or BNDDVLN into Bind.size, ANSI and SQLDA cases with NULL at 500 and 2500; 2 a source and an own text per option and per run/Java; 3 PIC X(2001) of X'FF' refused at the default level and with unguaranteed, rows kept counted. RPAD doubt settled: with a long bind before the last FROM raw() takes 33 DUMP pieces (case COL), and a longer value elsewhere is refused at the FETCH, never cut. narrowChars no longer pads. The expected values of NUL (descriptor), COL and OVER are not measured: the EC2 round decides.
- 2026-12-26 03:46 pm: review PASS; ready for the EC2 round of batch 279.
- 2026-12-26 04:58 pm: 8abb6a23a verified; joins batch 279, short review of the last changes beside the merge test.
- 2026-12-26 04:58 rules-reviewer: commit 8abb6a23a, what changed since the last PASS, by reading: PASS. NVL(UTL_RAW.CAST_TO_VARCHAR2(:n), :En): NULL stays NULL, order of the binds unchanged, built in one place (asBytes), so SQL and the DBMS_SQL block of a LONG column; ordinary blocks send no RAW. Pinned: X'4182' by oracle_sjis returning-4182 (failed with ||), the size by the X'8790' VARCHAR2 cases of the_declared_size_of_a_text_bind_t0623, the text by cobaltite-java sql.rs. The 2000 bytes of a RAW are unchanged.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
