---
id: T0506
title: "plsql=database: text bind over 8191 chars silently cut when NLS_LANG differs from the database set"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 67
progress: 100
state: merged
worktree: ../koopa-rs-t0506-text-bind-cut
branch: t0506-text-bind-cut
depends: T0455
claims: crates/cobaltite-description sql/to_database.rs text binds, Java JDBC equivalent, tests, docs
commits: 2cb238a96 12c837864
---

## Brief

Wrong data, found by the T0455 re-review (tasks/T0455-plsql-char-bytes-charsets.md, Log): with plsql = "database", a text bind whose value exceeds the client bind (8191 characters of the client set; measured table in T0455 Options.text_bind) comes back cut without an error when NLS_LANG differs from the database set. Only CHARF binds get USQ051 (to_database.rs:1315). Apply the same registered point T0455 uses for the interpreter (USQ051 extended or USQ056), refused BEFORE the block on the database path (the cut leaves no trace there); measured = Oracle's cut with a warning. Java (JDBC) the same, or refused before running. Tests at the default and measured level against Oracle Free (oracle-test.sh, task slot, JA16SJIS container); docs en/zh/ja.

## Time
- 2026-12-25 16:28 → 16:33 (5 min) reviewer
- 2026-12-25 16:54 → 16:55 (5 min) reviewer
- 2026-12-25 16:32 → 16:52 (20 min) procobol-engineer

## Log

- 2026-12-25 pm: created from T0455 re-review.

- 2026-12-25 16:20 procobol-engineer: code + tests + docs written (oracle.rs Oracle::cut_given + Database::text_maybe_cut, to_database usq056_after, interpreted client_bind; Java Jdbc.textType/refuseCutGiven, clientBind/textBind/mayBeCut; tests a_text_bind_cut_usq056_with_the_database_t0506 (cli oracle), a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd (java sql), soundness check in the_size_of_a_text_bind_in_each_character_set_t0455; docs unspecified-behaviour, compatibility, evidence/sql en/zh/ja). EC2: check -p description,cli --features oracle --tests 0 warnings; check --workspace --tests 0 warnings; java --test sql 211/211; description --lib 54/54. oracle-test.sh (JA16SJIS) running. progress 70.
- 2026-12-25 16:24 procobol-engineer: oracle-test.sh (JA16SJIS, task slot): description-oracle 67/67 (incl. the_size_of_a_text_bind_in_each_character_set_t0455 with the new soundness check), mq 13/13, oracle_sjis 8/8, cli oracle 20/21: new test failed because TXT PIC X(9000) with PICX=VARCHAR2 sends 9000 bytes IN, which ODPI refuses (DPI-1019, exit 3) before the block. Test changed to a VARCHAR (49 levels, VARCHAR=YES) of length 1; rerun of cli oracle a_text_bind_cut*: 2/2. rules manual_pages 3/3, interp --test sql 182/182. Committed 2cb238a96. State review.
- 2026-12-25 16:31 reviewer: review of 2cb238a96: CHANGES. Rust path correct (cut_given window n+widest>bind catches every OCI cut; reset per execute; usq056_after before host variables at all 3 call sites; default+measured tested, row rollback checked). Refusal after the block accepted: length unknowable before, same as the interpreter's USQ056, documented en/zh/ja. Exact-window values refused: inherent, documented. Must-fix: (1) Java refuses USQ056=measured after running the block while run accepts; Java has the whole JDBC value and can do exactly what run/OCI does (cut to whole chars within clientBind of NLS_LANG, notice via Unspecified.decide), or else say "not supported in Java yet" + follow-up, docs as not yet; (2) detection paths untested: Rust Oracle::execute_block cut_given (block with a host table plus a scalar text) and Java CALL refuseCutGiven (CobolDatabase.java:1374, CALL of a procedure with OUT VARCHAR2); add both to a_text_bind_cut_usq056_with_the_database_t0506. Doubts: Java mayBeCut counts an unmappable char as widest while OCI returns a 1-byte replacement (Java may refuse where run runs); docs "commits nothing" does not hold for a block that COMMITs itself (pre-existing wording); clientBind default 0 would give VARCHAR2(0 BYTE) in textType if NLS_LANG were an unmeasured set.

- 2026-12-25 16:52 procobol-engineer: review fixes: (1) Java measured parity: Jdbc.cutGiven cuts a window value to whole chars within clientBind (missing char = 1 byte replacement), Database.textMaybeCut, CobolSql Executing.usq056After decides USQ056 (refuse default, measured notice) after the 5 PL/SQL execute sites; (2) test now covers a block with a host table (Oracle::execute_block cut_given) and a CALL with IN OUT VARCHAR2 (Java CALL path), both ways, both levels; CALL beyond the PL/SQL bind (30000): run refuses (ODPI DPI-1037 / ORA-01406, measured, not ORA-06502), Java refuses. Extras: mayBeCut counts a missing char as 1 byte; textBind null when clientBind 0; docs "rolled back unless the block committed itself" en/zh/ja. EC2: check --workspace --tests and cli --features oracle 0 warnings; java --test sql 211/211; oracle-test.sh a_text_bind_cut: 2/2. Full cli oracle suite not rerun after this commit (last full run green except the then-new test, on 2cb238a96). Committed 12c837864.
- 2026-12-25 16:55 reviewer: re-review of 12c837864: PASS. (1) Java cutGiven cuts window values with cutTo like OCI, usq056After at all 5 PL/SQL execute sites in CobolSql (7302, 7328, 7362, 7385, 7391; 7262/7131 are non-PL/SQL), refuse default / measured notice; test run+Java at both levels. (2) block with host table (:NUMS(1), Rust execute_block) and CALL IN OUT VARCHAR2 (Java CALL path) covered at both levels. DPI-1037/ORA-01406 CALL 30000: run exit 3 + Java refusal tested, documented en/zh/ja. Nits: Logged.textMaybeCut lacks @Override and has a whitespace-only line before it (CobolDatabase.java ~4758); with clientBind 0 (unreachable set) Java measured would cut to "" where run keeps the value; run DPI-1037 message is opaque like DPI-1019 (add to T0533).

## Result

- PM ruling: refusing after the block, before any host variable gets a value, is accepted as a change from the brief ("refused BEFORE the block"): the length cannot be known before, and the interpreter USQ056 does the same.
- Java (12c837864): cuts as OCI and decides USQ056 as run does (measured accepted with notice); a CALL beyond the PL/SQL bind is refused by both.
- Point: USQ056 reused (no new code; USQ066 offered by the PM is not used).
- Rust database path: `Oracle::cut_given` (oracle.rs) after each block/CALL with NLS_LANG in another set marks the first text bind the block may give a value (given_values) whose returned bytes exceed the client bind (client_bind: 8191 chars of NLS_LANG) less one widest character; `Database::text_maybe_cut` carries it to `to_database::usq056_after`: refuse by default after the block, before host variables; measured = Oracle value + notice. A cut always lands in that window, so none is missed; values of exactly the window that were not cut are refused too (cannot be told apart).
- Java: in mixed sets the wrapped text locals are `VARCHAR2(S BYTE)` with S the PL/SQL size OCI gives (text_bind table), so longer values end with ORA-06502 as through OCI; after the block `refuseCutGiven` refuses at every level a value in the window (or longer than S, for CALL).
- Tests: cli oracle `a_text_bind_cut_usq056_with_the_database_t0506` (8192 and 8191: default refused, no row kept; measured value + row kept; Java refused at default and measured; 8190 runs in run and Java), java sql `a_text_bind_where_nls_lang_is_another_set_guid_2a4c92cd`, soundness assertion in `the_size_of_a_text_bind_in_each_character_set_t0455`.
- Docs: unspecified-behaviour, dialects/compatibility, evidence/sql (en/zh/ja).

## Notes for others
- 2026-12-25 16:26 procobol-engineer: follow-ups found (not done here): (1) database path: an IN text longer than 8191 chars of NLS_LANG (e.g. PIC X(9000) with PICX=VARCHAR2 into a block) ends with "the Oracle client failed: DPI-1019: buffer size of 8191 is too small" (exit 3, before the block: a refusal, but an opaque message); (2) Java same-set text locals stay VARCHAR2(8191 CHAR) while OCI gives PL/SQL 32764 bytes in AL32UTF8 (ASCII 8192..32764 differs); (3) mixed sets: host-table VARCHAR2 elements (bound with 8000 chars) and national binds are not checked for a silent cut (not measured).
- 2026-12-25 15:48 pm: dispatched (user asked to speed up high tasks).
- 2026-12-25 16:27 pm: 2cb238a96 verified; review dispatched. Follow-ups -> T0533 (DPI-1019 message), T0534 (Java same-set size), T0535 (host tables/national in mixed sets).
- 2026-12-25 16:31 pm: review returned 2 must-fix (Java measured parity; two untested detection places). PM accepts refusal after the block (before host variables get values), as the interpreter USQ056 does. Sent back.
- 2026-12-25 16:54 pm: 12c837864; re-review sent.
- 2026-12-25 16:55 pm: re-review PASS (12c837864); ready-to-merge (batch 266). Nits (@Override, blank line) left for the next touch.
- 2026-12-25 17:16 pm: merged in batch 266 (main e14d504f4).
