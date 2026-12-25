---
id: T0342
title: "Pro*COBOL host_text: strip trailing blanks before decoding (PICX=VARCHAR2, 14-25), so a character cut before padding (X'82A08220..') becomes exact"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 61
progress: 100
state: merged
commits: [5f81edd08, 8eb4d5bd4]
worktree: ../koopa-rs-t0342-only
branch: t0342-only
depends: [T0335, T0337]
claims: [crates/cobaltite-description/src/sql.rs (host_text), oracle tests]
evidence: T0335 Result (X'8220' in PIC X(2) stored as NULL; Pro*COBOL trims blanks first, Programmer's Guide 14-25); CHARSET EBCDIC blank is X'40'
updated: 2026-12-23
---

## Brief

Pro*COBOL removes trailing blanks of PIC X host variables before sending (PICX=VARCHAR2, 14-25); Cobaltite decodes first, so a lead byte left before blanks is refused where Oracle stores NULL or the shorter text. Trim by bytes first (mind EBCDIC X'40'), then decode; Rust and Java equal; tests on both containers; docs en/zh/ja.

## Time

- 2026-12-23 17:17 → 17:28 (11 min) procobol-engineer
- 2026-12-23 17:46 → 18:10 (24 min) procobol-engineer (EC2 runs; time shared with T0352 is booked there)
- 2026-12-23 19:06 → 19:32 (26 min) procobol-engineer (fix round)

## Log

- 2026-12-23 pm: created from T0335 Open.
- 2026-12-23 17:28 procobol-engineer: code, tests and docs written, uncommitted in the worktree (box down; untested, so not committed). progress 70 (basis: code, tests, docs done; EC2 run + commit left, est. 0.5 h incl. a possible Java fix).
  - Rust sql.rs: new `without_blanks` (X'20': all NLS_LANG sets taken are ASCII-based, EBCDIC sets are refused by `nls::Charset::of`, so no X'40' case); `sent_chars(trim)` and `host_text` Item trim the bytes before decoding. nls.rs: doc and last clause of the before-blanks message ("while here the blanks are read with the characters"); that refusal stays for CHARF/VARCHAR/dynamic text, where blanks are read with the text.
  - Java CobolSql.java: `keptTrim` replaced by static `withoutBlanks(byte[])` at the same call sites (VARCHAR2/VARCHAR/LONG VARCHAR, STRING, default external, cutsAtNull/DETECTDATE, hostText Item); same message change in sjisLeadWithoutTrail.
  - Tests: interp cases.rs (also run by java --test sql) `blanks_go_before_the_characters_are_read_14_25`: X'82A082' in PIC X(5) -> あ, X'4182' -> A, X'82' alone refused, VAR VARCHAR2 -> あ, VAR CHARF still refused before blanks. New tests/oracle/sjispad (PICX=VARCHAR2, .interpreter; static and block rows -> E38182, 41, E38182EFBFBD41). oracle_sjis `a_first_byte_at_the_end_with_the_interpreter_t0335` + invalid-8220 (now refused as alone); invalid-8220.java.out last line -> alone. Comments: oracle.rs REFUSED_IN_JAVA sjiscut, sjiscut.cbl.
  - Docs en/zh/ja: input.md (JA16SJIS first-byte bullets, tests), compatibility.md (NLS bullet).
  - Claims: also touched nls.rs, CobolSql.java, interp tests/sql/cases.rs, docs (the Brief asks for Java and docs).
- 2026-12-23 17:28 procobol-engineer: waiting for box. To run with `ec2.sh t0342-host-text-blanks '...'`: `cargo check --locked --workspace --tests`; `cargo check --locked -p cobaltite-cli --features oracle --tests`; `cargo test --locked --no-fail-fast -p cobaltite-description nls`; `cargo test --locked --no-fail-fast -p cobaltite-interp --test sql`; `cargo test --locked --no-fail-fast -p cobaltite-java --test sql`; `cargo test --locked -p cobaltite-rules --test manual_pages`; `COBALTITE_ORACLE=//localhost:1521/FREEPDB1 COBALTITE_ORACLE_JA16SJIS=//localhost:1522/FREEPDB1 flock /tmp/cobaltite-oracle.lock cargo test --locked --no-fail-fast -p cobaltite-cli --features oracle --test oracle --test oracle_sjis -- --include-ignored`. Then commit.

- 2026-12-23 18:45 oracle runs (LD_LIBRARY_PATH of the instant client needed): first sjispad row 3 (first byte before a blank inside the text) refused by the interpreter (T0335 rule), and invalid-8220 under the interpreter fails earlier at the row-1 fetch; removed sjispad row 3 and the invalid-8220 interpreter case (reverted oracle_sjis.rs). Rerun: oracle 10/10, oracle_sjis 6/6.
- 2026-12-23 18:52 committed 5f81edd08; state review.
- 2026-12-23 19:05 reviewer: reviewed 5f81edd08 (read-only, with T0352). No committed test was weakened (sjispad row 3 and the invalid-8220 interpreter run were never committed), but the interpreter refusal of X'822041' is now pinned nowhere (sjiscut has no .interpreter): add invalid-8220 to the loop of a_first_byte_at_the_end_with_the_interpreter_t0335 with its before-blanks message, and pin X'822041' under the interpreter as a refusal (tests/oracle-refused, like samecharset-table-interpreter) or make it exact (Oracle gives EFBFBD41, measured). without_blanks/withoutBlanks equal in Rust and Java; docs en/zh/ja ok. Findings in T0352's review line.

## Result

Fix round (8eb4d5bd4 on t0342-only, on top of 5f81edd08): invalid-8220 added to `a_first_byte_at_the_end_with_the_interpreter_t0335`; with the interpreter its row-1 fetch is refused (X'8220' arrives as one U+FFFD, bytes not known), not ORA-29275, so the loop takes a per-program expected end. X'822041' with the interpreter kept as a refusal (exact only at a DB of another set) and pinned by tests/oracle-refused sjiscut-fffd-interpreter and sjiscut-fffd-block-interpreter; docs input.md en/zh/ja. Tests: oracle 10/10, oracle_sjis 6/6, interp sql 149/149, manual_pages 3/3, check cli --features oracle --tests 0 warnings.

Committed 5f81edd08 on t0342-host-text-blanks: blanks stripped from the bytes before decoding for VARCHAR2 sends (PICX=VARCHAR2, VAR VARCHAR2/STRING), Rust and Java; tests blanks_go_before_the_characters_are_read_14_25, tests/oracle sjispad; docs input.md, compatibility.md en/zh/ja. Tests: check 0 warnings; description nls 15/15; interp sql 149/149; java sql 168/168; manual_pages 3/3; oracle 10/10, oracle_sjis 6/6 (real Oracle Free, AL32UTF8 + JA16SJIS).

## Notes for others
- 2026-12-23 17:17 pm: dispatched from main 46873e273; box down: code+tests now, test at next batched box.
- 2026-12-23 17:28 procobol-engineer: for the PM, follow-ups outside T0342 (each needs a decision or a task):
  1. A scalar `PIC X` bind is trimmed whatever PICX is (`host_value` -> `sent_chars(.., true)`), but the default PICX=CHARF keeps trailing blanks (Programmer's Guide 10.2, 4-23, 14-25). So under the default, Oracle would get X'8220' and store U+FFFD, while tests/oracle `sjiscut` (default PICX) expects NULL, and `AB   ` would keep its blanks in a VARCHAR2 column. The new `sjispad` sets PICX=VARCHAR2 so that it does not depend on this.
  2. The before-blanks refusal in nls.rs/CobolSql still covers CHARF and VARCHAR (blanks are sent; measured rule: first byte + X'20' -> U+FFFD) and dynamic statement text. It could become exact once every decode caller trims before decoding.
  3. Rust `sent_text` (exact) shows X'4182' as `A\uFFFD` (decode_shown), Java shows `A` (decode). This was already so before T0342 (sjisend passes in Java), and it only affects the shown text.
- 2026-12-23 17:29 pm: code uncommitted, waiting for box; follow-up 1 (scalar PIC X bind trimmed regardless of PICX) -> T0352 by the same author on the same worktree.
- 2026-12-23 17:45 pm: box i-061208c15a30941da ready; testing.
- 2026-12-23 19:00 pm: commits verified (trailer ok, tree clean); review dispatched (55dbd8478 on t0342-host-text-blanks).
- 2026-12-23 19:05 pm: review: no committed test lost, but X'822041' under the interpreter is pinned by nothing. Split T0342 onto its own branch t0342-only at 5f81edd08 (so it can merge before T0352) and fix: add invalid-8220 to the T0335 interpreter loop (oracle_sjis.rs ~575), pin X'822041' as refusal or make it exact.
- 2026-12-23 19:25 procobol-engineer: fix round in t0342-only. invalid-8220 added to the T0335 interpreter loop: measured (1522) the interpreter refuses already at the row-1 fetch (X'8220' from the DB arrives as one U+FFFD, "so that the bytes are not known"), not -29275 as for 4182/82; loop takes a per-program expected end. X'822041' with the interpreter: kept as a refusal (exactness depends on the DB set: AL32UTF8 stores EFBFBD41, a DB in the set of NLS_LANG keeps 822041; the interpreter refuses U+FFFD by T0249) and pinned: tests/oracle-refused sjiscut-fffd-interpreter (plain INSERT) and sjiscut-fffd-block-interpreter (block), why "it has bytes which are no character of it, in X'822041'" (measured at 1521). Docs input.md en/zh/ja sub-bullet; sjiscut.cbl comment fixed. progress 80 (final EC2 run + commit left).
- 2026-12-23 19:32 procobol-engineer: committed 8eb4d5bd4 on t0342-only. EC2 (1521 + 1522, flock): cli --features oracle --test oracle 10/10, --test oracle_sjis 6/6 (incl. invalid-8220 in the T0335 loop), interp --test sql 149/149, rules manual_pages 3/3, cargo check -p cobaltite-cli --features oracle --tests 0 warnings. target/tmp removed; EC2 line removed (T0350 still on the box, so not downed). progress 100.
- 2026-12-23 19:32 pm: 8eb4d5bd4 verified (trailer, clean); interpreter refusals pinned (sjiscut-fffd-*); ready-to-merge as t0342-only tip. (A log line above is stamped 19:40; it was written about 19:19.)
- 2026-12-24 04:32 pm: merged in batch 233 (main 87e647021, 3102/0, NIST 380/383/382 + 392/403/403, oracle 45+13+10+6, mq 13+8).
