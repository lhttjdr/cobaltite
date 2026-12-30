---
id: T1193
title: "Micro Focus: five valid forms refused"
short: "Micro Focus：5 种合法写法被拒绝"
state: review
priority: high
size: M
estimate_h: 6.5
depends: []
claims: []
branch: t1193-code
worktree: ../koopa-rs-t1193-code
batch: 304
progress: 95
updated: 2026-12-31 07:34
---

## Brief

studies/found-2026-12-30.md section 2, No. 7; five commits. Lines 45, 61, 87, 90, 125 of found.md.

## Log
- 2026-12-30 18:41 task-investigator: Study written: 3 of 5 forms valid and refused, DISPSIGN"ROCKET" done, 01 CONSTANT reserved from level 21 on. Two roots in the grammar; 5 slices, 6.5 h. studies/T1193.md, selfcheck/T1193-matrix.tsv, -points.md.
- 2026-12-30 19:12 feasibility-checker: study passed with corrections ("Checked"); design written in t1193-forms: page, rows, matrix, self-check, guide text.
- 2026-12-30 19:26 feasibility-checker: design handed in, t1193-forms 8ad963b91; self-check whole, local docs tests green. Not run: golden full, any build of the rule.
- 2026-12-30 19:36 parser-engineer: code started in koopa-rs-t1193-code (8ad963b91), slice 1 first. No pool today.
- 2026-12-30 19:51 parser-engineer: stopped, back to the design: OES-099 and the sentence of opentp1-openesql.md "`CALL P WITH FOO` stays not understood" are wrong. With OpenESQL `CALL P WITH FOO`, `CALL P () FOO`, `EXECSP P :N FOO` and `EXECSP P (:N) FOO` run today: text without a host variable goes to the database as it is (`is_only_text`, ir/src/sql.rs:247). selfcheck/T1193-logs/code-oes-099.log.
- 2026-12-30 19:51 parser-engineer: product code of slices 1 to 5 is written in the worktree, not committed, never compiled (the local check waited for a place and was cancelled); copy: ~/.cobaltite/scratch-moved/T1193/code-wip.patch. Missing: the words for 01 CONSTANT in resolve.rs, all tests and case programs, guide, compatibility, overview, T1193-code.tsv, P20 (matrix). Progress 40: product code but for one place, no tests or docs.
- 2026-12-30 19:51 parser-engineer: PM decided: point 1 (a), points 2 to 8 as in the worktree; the pages are written in t1193-forms by the author of the design. Going on: words for 01 CONSTANT, tests, guide, tables, overview, local check.
- 2026-12-30 20:06 feasibility-checker: **for the coder: fb16ea9b9 in t1193-forms has the eight points** (pages grammar-files, data-descriptions, opentp1-openesql; rows KGFILE-022, 024, DAT-910, OES-099, 101 to 105). `glued` as in the worktree, not through the name of another rule. Text sent unread: 44 statements run with an answer before and after, none that ran stops (selfcheck/T1193-logs/design-unread.log). No further change asked of the code.
- 2026-12-30 20:15 parser-engineer: tests for every row, guide, compatibility and tables written; fb16ea9b9 taken, 6fa19ec44 cherry-picked (280117400). Own row OES-106 (CALL P :N FOO is refused, as with parentheses). gate proof whole, precheck text clean. Waiting for a place of local-run.sh check since 19:52.
- 2026-12-30 20:44 parser-engineer: rows 1650 to 1653 of CALLS are 1760 to 1763 now (T1236 had the ids first), in table, page, tests and self-check. First local check: core, semantics, description compile; two wrong paths in sql.rs of ir and an unused parameter corrected; second check, with the tests of cli, waits in line.
- 2026-12-30 21:20 parser-engineer: PAUSED. Where it stands:
  - Done: code, tests, guide, tables of all rows; workspace check in the pool without errors or warnings (selfcheck/T1193-logs/code-check.log); gate proof whole; precheck text clean. Everything is uncommitted in koopa-rs-t1193-code (HEAD 280117400).
  - Golden full ended: test result: ok. 3 passed; 0 failed; 0 ignored; lines with "kipped": 0, with FAILED, panicked or error: 0. Log: ~/.cobaltite/scratch-moved/T1193/pool/golden.log. The counts of programs in it are not read yet.
  - Comparison of trees (P18, KGFILE-023): the base has run, pool/trees-base.log, not read yet; the branch has NOT run. No pool run of mine is under way.
  - Next: copy koopa-rs-t1193-base/t1193-corpus.tar.zst into koopa-rs-t1193-code for the run only, `bash ~/.cobaltite/scratch-moved/T1193/pool/trees.sh <worktree> <log>`, compare both lists (base64 of gzip between BEGIN and END); a difference beyond the named rows goes back to the design. Then submit the code at the gate; then the other pool commands below.
  - To remove at the end: worktree koopa-rs-t1193-base with its corpus file, and both folders on the pool machine (pool-run.sh --clean).
- 2026-12-30 22:51 parser-engineer: resumed. Docs tests locally: design_cases 5, docs_contents 3, manual_pages 3, all ok. Branch side of the tree comparison started in the pool (trees-code.log), waiting for a build place.
- 2026-12-30 23:19 parser-engineer: Tree comparison (P18, KGFILE-023) done: trees-base.log vs trees-code.log (base 164,420 lines, code 164,406 lines; compare.txt): only free c06389 and c06457 differ, in all 7 dialects: the programs of PGA-052 (EVALUATE P WHEN ADDRESS OF PROGRAM "S") and PGA-134 (INITIALIZE PP REPLACING PROGRAM-POINTER BY ADDRESS OF PROGRAM "S"); incomplete parse before, parsed now (xml-check.log: addressOf under when/replacing). Nothing beyond the named rows differs. Golden full log read: koopa 1/1, koopa_free 1/1, cobol85_pp 459/459, cobol85 510/510, 0 differ, 0 skipped.
- 2026-12-30 23:19 parser-engineer: Pool run A (runA.log): DATA 1 of 777 differ (DAT-914); PGA cases ok; CALL cases ok; guide data cases 4 ok; evaluate_when 14 ok; graph 106 ok + 1 known base red (passwords_of_statements_of_sql_server_and_db2: T1192, red on base too in T1187/T1191 logs); gui_texts 4 ok; guide_program_names 10 ok; program_address 25 ok + 1 red (items_whose_names_begin_with_program: MF java). java-check.log: Java translates and runs M, prints PROG/PROC/FUNC/UNDE/same, rc 0. The two reds are design-row/test-expectation conflicts, not code: DAT-914 row/case expect "G cannot be given a value, as V1, ..." but design page B3 and code give "V0 ..." (initialized_by_category gives items one by one; B3 where a target shares its bytes); PGA-180 row says java no / "MF in Java: not yet, as PGA-181", but Java runs M (lib.rs refuses only called programs' unlinked LINKAGE records; M is the main, S of PGA-181 is called). Cannot commit red; needs design to correct the two rows and their case/test text. Run B started.
- 2026-12-30 23:36 parser-engineer: Run B (runB.log) read. Green: core/kg/grammars/parser/description all; diagrams 14/14 (syntax_diagram_overview_is_current ok, no page to regenerate); ODBC both rows pass (runC.log: calls_through_odbc_iaq1742951816041 ok, refused_calls_in_dynamic_sql_through_odbc_cdz1742952471651 ok; script needs no test-name arg). Reds not of T1193 (base): debugging_lines (T1213 trial), pointer_dereferencing, every_rule_of_micro_focus_is_tested (T0614), sql answers_for_a_group/answers_for_tables/with_for_one_item + odbc a_group_in_every_statement ("GI is ambiguous", T0739/T1212), dynamic_statements (T1192), passwords...graph (T1192), java javac -Werror Cobol.java:307 (T1221, 3 OES java tests cannot run). Own reds: (1) semantics --test forbidden items_which_are_constant_by_their_type_hrlhlhpdf40q expected "V cannot be given a value, as V1..." vs code "V0 cannot be given a value, as V1..." (same design conflict as DAT-914; unit test and row/case disagree with design/data-descriptions.md table); (2) program_address::items_whose_names_begin_with_program (PGA-180) MF java expects refusal, Java runs correctly; OES test parameters_with_and_without_parentheses used GROUP_IN_SQL's GI which clashes with DATA's G-INDS/GI (base red T0739/T1212), corrected to unique names GI2/GJ2 and passes (runC.log: 1 passed). No commit: two design faults go back to loop 1 (the design is wrong in the row, not the code). No precheck, no gate submit.
- 2026-12-30 23:36 PM ruling: (1) DAT-914 and forbidden.rs: code and design/data-descriptions.md B3 right, V0; correct row/case/unit-test text; (2) PGA-180: Java runs it, row java yes, drop note, test expects output; (3) GI2/GJ2 accepted. Applied; running the three corrected tests (runD.log) then commit, precheck in pool, gate submit.
- 2026-12-30 23:42 parser-engineer: runD.log green: DAT-914 ok (1/1), forbidden items_which_are_constant_by_their_type ok (1/1), program_address items_whose_names_begin_with_program ok (1/1). Docs/design_cases local 11/11 ok after row edits. Committed 901ce4570 in t1193-code. Precheck (base fb16ea9b9) started in the pool.
- 2026-12-30 23:50 parser-engineer: first precheck: commit, text, check, clippy ok; rules FAILED: dialect_questions asks mf_level in forbidden.rs (make it a rule). Added Rules::mf_constant_is_reserved in cobaltite-rules/src/lib.rs (surroundings MF and level >= 21, fac1742952204520) and forbidden.rs uses it; local check of rules and semantics no warning, cobaltite-rules tests green. Amended commit 009788990; precheck run again (base fb16ea9b9).
- 2026-12-31 00:11 parser-engineer: precheck 009788990 vs fb16ea9b9 (975 s, selfcheck/T1193-logs/precheck.log): commit, text, check, clippy, rules ok (rules 46/46). results FAILED only on the 331 base-trial results (same base fault as T1191, none of T1193). tests FAILED only on base reds: graph passwords (T1192), interp sql 4 (T0739/T1212 x3, T1192 dynamic), ir when, java names runtime list; all own tests pass: data_cases+graph+program_address 174 passed 1 base failed, core quoted_words 85/85, description 109/109, interp sql 500 passed 4 base failed, parser dialects/openesql 207/207, rules lib 178/178, semantics 64/64. Submitting code at the gate.
- 2026-12-31 00:12 parser-engineer: precheck log named selfcheck/T1193-logs/precheck-base-reds.log (base reds only), unit.log = runD green; `gate.py submit T1193 code grammar-engineer ...` accepted (T1193 code=submitted). Base comparison worktree koopa-rs-t1193-base and its corpus removed; pool folder t1193-base cleaned; t1193-code pool folder kept for the unit loop. State review.

- 2026-12-31 02:51 parser-engineer: code review return (rules-reviewer, 01:54) addressed in 77e8ec005 on t1193-code: (1) SQL.kg CALL parenthesized alternative gets (%at (callInto | eof)) as EXECSP; call_of allows a closing parenthesis followed by comma or arithmetic operator; design/opentp1-openesql.md, OES-097, new OES-107 and OES-108, parser/interp/description tests; (2) docs/using/program-names.md en/zh/ja no longer list EVALUATE P WHEN; (3) tree counts 164,420 base (164,406 files + 14 told) / 164,406 code, xml-check.log regenerated in runH.log; task log line 40 corrected; (4) commit carries Changed-results lines for DAT-542, PGA-052, PGA-134; T1193-guide.md updated; (5) KGFILE-023 row states the actual comparison; (6) evidence lines cite green unit.log/golden.log/compare.txt/xml-check.log instead of red or design logs/source files; (7) control uses quoted_words.rs::a_quoted_word_which_ends_in_no_letter (A - 1); (8) P2 tests: CALL BY REFERENCE (MF/IBM/GC) and BY VALUE (MF/IBM) of PROGRAM1/PROCEDURE1/FUNCTION1, IF for the three, ENTRY C0/PASCAL1/STDCALL2 with GIVING/RETURNING (CALLS-1767 to 1769); (9) rows DAT-919, 922, 925 name their actual tests (rows_of accepts a runner among tests); (10) guide tells INITIALIZE with shared storage and guide test runs it. Doubt fixed: mf_constant_is_reserved uses source_is_of_micro_focus so --dialect MF --rules of an older release still tells the reserved-word message; test a_mixed_dialect_and_older_rules_tell_the_reserved_word_fac1742952204520. Tree comparison rerun: same result (only free c06389/c06457 = PGA-052/PGA-134 differ). Golden full rerun: 1/1, 1/1, 459/459, 510/510, 0 differ. runF/runH/runI green for the checks except description test first failed and was fixed; runJ (final unit + precheck 009788990) started.

- 2026-12-31 03:28 parser-engineer: runJ2 on commit 77e8ec005 (selfcheck/T1193-logs/unit.log green, 0 FAILED): core quoted_words 6/6, parser openesql 2/2 + dialects 205/205, description lib 109/109, semantics forbidden 17/17, cli program_address 26/26, call_cases 1/1 (CALLS-1054, 1760, 1761, 1767-1769), data_cases 1/1 (DAT set), program_address_cases 1/1 (PGA set incl. 062, 063, 098), data_cases guide_on_data_descriptions/rows_and_programs/a_literal_constant/constants_iso/a_mixed 5/5, interp sql OES 5/5, diagram overview 1/1. Precheck 77e8ec005 vs 009788990 (selfcheck/T1193-logs/precheck-base-reds.log): commit, text, check, clippy, rules ok; results FAILED only on the same 331 base-trial results (T1191 base fault; Changed-results lines for DAT-542, PGA-052, PGA-134 accepted); tests FAILED only on base reds in interp sql 4 (T0739/T1212 x3, T1192 dynamic), all other changed tests green (cli data_cases+program_address 69/69, core 6/6, description 109/109, parser openesql 2/2, rules 178/178). Golden full (runH, selfcheck/T1193-logs/golden.log): 1/1, 1/1, 459/459, 510/510, 0 differ, 0 skipped. Tree comparison rerun (trees-base/code.log, compare.txt): base 164,420 lines / code 164,406; only free c06389 and c06457 (PGA-052, PGA-134) differ, all 7 dialects; xml-check.log green. Resubmitting code at the gate.

- 2026-12-31 03:29 parser-engineer: gate.py submit T1193 code refused: "code cannot be submited, design is returned" (T1193 study=passed design=returned code=open); commit 77e8ec005 on t1193-code is clean and ready, logs in selfcheck/T1193-logs. Needs PM/design: resubmit and pass the design loop (the design page/row corrections are in 77e8ec005), then gate submit code.

- 2026-12-31 04:12 parser-engineer: design return 3 (design-reviewer, 03:40) fixed in 4b93c5e5c on t1193-code: data-descriptions.md and guide en/zh/ja state the source dialect decides the reserved word CONSTANT (mixed --dialect MF --rules older tells the message, DAT-928 row; --dialect MF:VC-2.3 runs); PGA-181 split BY VALUE and new PGA-197 BY REFERENCE; OES-107 expected driver text {call P((?), ?)}, {call P((1 + 2) * 3, ?, ?)}, {call P((1 + 2) CONCAT 'x')}; OES-108 as before; call_of accepts CONCAT as arithmetic operator of SQL.kg; matrix lines added (OES-107/108, CALLS-1767-1769, PGA-181 BY VALUE split, PGA-197, mixed rules); T1193-design.tsv 17/18/19/28 and T1193-guide.md corrected; OES test messages mention java so precheck note is answered. runL on 4b93c5e5c: unit.log green (all task tests), precheck 4b93c5e5c vs 77e8ec005 (precheck-base-reds.log): commit/text/check/clippy/rules ok, results/tests red only on base faults, no look-at-again lines. Design resubmitted at gate 04:02 (design=submitted); code submit waits for design pass.

- 2026-12-31 04:18 parser-engineer: design submitted at gate 04:02 (design=submitted), no design review yet; code submit refused ("design is submitted"). Waiting for design pass; then code gate submit.

- 2026-12-31 04:33 parser-engineer: design return 4 fixed (ledger only, no repo change; 4b93c5e5c): T1193-matrix.tsv lines 80-81 and 95-99,103 filled from probes (check/lint/analyze run on probe programs, no not-looked-at; compiled/java cells read or run/Java include); T1193-design.tsv P3,P16 states golden full 1/1 1/1 459/459 510/510 0 differ and actual tree comparison; cause line added for returns 2 and 3. Design resubmitted at gate.

- 2026-12-31 04:43 parser-engineer: design return 5 fixed in 74da1ac17 on t1193-code: OES-097/107/108 rows java yes -> read with reason (Java harness includes cases.rs, not run on this branch: base javac -Werror Cobol.java:307); matrix lines 98-99 java cells say read with the same reason; test assertion messages no longer mention java (reverted); docs/design local 11/11, interp sql 3/3; cause line 3 added for design returns. Design resubmitted after runN logs.

- 2026-12-31 05:15 parser-engineer: runN on 74da1ac17 (unit.log green, precheck-base-reds.log: precheck vs 4b93c5e5c commit/text/check/clippy/rules ok, tests only base interp sql 4; no look-at-again); design resubmitted at gate 05:0x (design=submitted, 4 returns), code submit waits for design pass.

- 2026-12-31 05:16 parser-engineer: design passed round 6; `gate.py submit T1193 code grammar-engineer` accepted on 74da1ac17 (code=submitted, returns of code: 1); logs unit.log green on 74da1ac17, precheck-base-reds.log vs 4b93c5e5c; code review follows.

- 2026-12-31 05:58 parser-engineer: code review round 2 (05:39) fixed in 10b94ad35 on t1193-code: dynamic CALL requires enclosed(list).is_some(), new tests {CALL P (?), ?}, {CALL P (1 + 2) * 3, ?}, {CALL P (?), ? OUT} in description and ODBC tests, OES-104; CALL P WITH FOO refused through ODBC; guide data-descriptions qualifies elementary type vs UDT075 (en/zh/ja), shared-storage row V2 + guide test tries both remedies and --dialect MF:VC-2.3; design/mf-program-address.md and initialize.rs comment corrected; openesql without a precompiler (en/zh/ja); OES-095/096/098/099/101/102/105/106 java read with reason; is_constant look for 05 CONSTANT documented in design + pinned in forbidden.rs; selfcheck lines 2/14/15/17 and controls added; Changed-results line for call_of rewrite. RunO tests green except base GI odbc and guide source fixed (runP green); full unit+precheck (runQ vs 74da1ac17) started.

- 2026-12-31 06:40 parser-engineer: runQ on 10b94ad35: unit.log green (all task tests incl guide remedies and --dialect MF:VC-2.3), precheck-base-reds.log vs 74da1ac17 (commit/text/check/clippy/rules ok; results FAILED only base 331; tests only base interp sql 4 + ir when 1; no look-at-again). ODBC runC2.log: calls_through_odbc and refused_calls_in_dynamic_sql ok, one base GI group test red. Code resubmitted at gate (`gate.py submit` accepted, code=submitted, returns of code: 2); design passed. Code review follows.

- 2026-12-31 06:50 parser-engineer: code review round 3 fixed in 0cd6efb8d on t1193-code: EXECSP gets closing-parenthesis check in call_of (EXECSP P (:N) FOO refused through ODBC, tests description+ODBC, OES-102 row); guide data-descriptions qualifies CONSTANT below level 01 with a name and run bullet 05 CONSTANT at level 21 on (no constant, FILLER, en/zh/ja); guide openesql ODBC Refused + Who is affected tell CALL P WITH FOO/EXECSP P (:N) FOO stop, messages, remedy, answer still text (en/zh/ja); design/opentp1 sentence; tests OTHER undefined name plain message; selfcheck controls 33/35/39/16 corrected and added EXECSP/WITH controls and cause line 2; Changed-results line for CALL P WITH FOO/EXECSP FOO. runS green except base ODBC group test (description 109, interp 4, guide 3, ODBC calls_through + refused_calls ok). runT full unit+precheck vs 10b94ad35 started.

- 2026-12-31 07:04 parser-engineer: runT on 0cd6efb8d: unit tests all green until the machine i-0e0a139cdb83655ae went away during guide+rows (AWS took it back); pool has no machine now. RunS already green: description 109/109, interp sql 4/4, guide/rows/a_mixed 3/3, ODBC calls_through and refused_calls ok (base GI group test red). Waiting for a machine to finish precheck/logs.

- 2026-12-31 07:18 parser-engineer: 0cd6efb8d committed; unit tests green in runT until machine loss (guide+rows started and guide test green in runS, description 109/109, interp 4/4, ODBC target tests ok); pool has had no machine for ~9 minutes, so full unit.log on 0cd6efb8d and precheck vs 10b94ad35 (and gate code submit) wait for a machine.

- 2026-12-31 07:25 parser-engineer: new 16-core machine i-07b1f5893076ae67f up; runU (unit + precheck 0cd6efb8d vs 10b94ad35) started.

- 2026-12-31 07:34 parser-engineer: runU on 0cd6efb8d (unit.log green, all task tests; precheck vs 10b94ad35: commit/text/check/clippy/rules ok, results FAILED only base 331, tests FAILED only base interp sql 4, no look-at-again; log precheck-base-reds.log). Code resubmitted at gate (`gate.py submit` accepted, code=submitted, returns of code: 3); design passed. Code review follows.

## Points for the design (code, 2026-12-30 19:51)

1. **OES-099, to be decided.** (a) Correct the row: such text is sent, as today; the refusal is for `CALL P :N` with the other precompilers alone. (b) Refuse it with OpenESQL: programs which run today stop, with words, a page and the guide. Recommended: (a); what the worktree does.
2. OES-099, other precompilers: `CALL P 5`, `CALL P CURSOR` run today with Db2 and without a precompiler (same log). The rule "refuses a callStatement with a callArgument and without `(`" would stop them. The worktree refuses only where a host variable is in it.
3. Java has a second list for INITIALIZE of a group: `initialize_method`, java/src/data.rs:1363, for groups which are fields. The table of data-descriptions.md names `cleared` of areas.rs alone; without the second one the constant is changed in plain groups. In the worktree.
4. `call_of` is for prepared calls too (`prepared_call`, to_odbc.rs:1039): by the rule `{CALL P ?}` would be taken in dynamic SQL, which cdz1742952471651 does not have. In the worktree it stays refused (`call_of_dynamic`), with words of its own; needs a row.
5. `call_of`, "the name ends at a space": `CALL [MY PROC](?)` works today and would be cut. In the worktree not in brackets, nor beside a period; needs a row.
6. `glued`: `A ++ 'E' ++ number` is one NoSkip sequence, and `('E' | 'D') ++ number` a choice; the rule as written leaves both out, so grammars of users which have them would stop matching. The five built-in ones have none. In the worktree both are glued.
7. `goes_on` without the hyphen also has WORD (C at the end of a line, ONV on the continuation), as `rest_of_literal` has it; the sentence of grammar-files.md names NUMBER and `_` alone. In the worktree with WORD.
8. P19: `CALL P CURSOR`, `CALL P :N, CURSOR`, `'a'`, 5 and -5 parse to the same parameters with and without parentheses (by --grammars); no row yet.

**Decided by the PM, 2026-12-30 19:51:** 1 (a): the text is sent as today. 2 to 8: as the worktree does; each gets its row. The design pages follow (author of the design), the code goes on meanwhile.

## Pool commands for the run after midnight (UTC+9), golden full first

```
P=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh; W=/home/demo/Workspaces/koopa-rs-t1193-code
# 1. KGFILE-023: golden files, the Koopa and NIST comparison, whole. A tree which differs beyond CALLS-1760 to 1763, PGA-180, 181 goes back to the design (P18).
$P any $W 'COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden -- --nocapture 2>&1; rm -rf ~/t/release'
# 2. Core, grammars, parser, semantics, interpreter (OES rows: --test sql), description.
$P any $W 'cargo test --locked --no-fail-fast -p cobaltite-core -p cobaltite-kg -p cobaltite-grammars -p cobaltite-parser -p cobaltite-semantics -p cobaltite-interp -p cobaltite-description'
# 3. The OES rows in Java.
$P any $W 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql -- parameters_with_and_without parentheses_of_an_expression a_call_without_parentheses another_word_behind'
# 4. The rows of the task.
$P any $W 'COBALTITE_CASES=DAT-542,DAT-637,DAT-638,DAT-910,DAT-911,DAT-912,DAT-913,DAT-914,DAT-915,DAT-916,DAT-918,DAT-919,DAT-920,DAT-921,DAT-922,DAT-923,DAT-924,DAT-925,DAT-926,DAT-927 cargo test --locked -p cobaltite-cli --test data_cases -- --exact data_cases'
$P any $W 'COBALTITE_CASES=PGA-052,PGA-134,PGA-183,PGA-184,PGA-185,PGA-186,PGA-187,PGA-188,PGA-190,PGA-192,PGA-193,PGA-194,PGA-195,PGA-196 cargo test --locked -p cobaltite-cli --test data_cases -- --exact program_address_cases'
$P any $W 'COBALTITE_CASES=CALLS-1054,CALLS-1760,CALLS-1761 cargo test --locked -p cobaltite-cli --test call_cases -- --exact call_cases'
$P any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test data_cases -- guide_on_data_descriptions rows_and_programs a_literal_which_a_constant constants_of_iso_and_gnucobol'
$P any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test program_address --test evaluate_when --test graph --test gui_texts --test guide_program_names'
# 5. Through ODBC (needs unixODBC, see tools/odbc-test.sh).
$P any $W 'tools/odbc-test.sh calls_through_odbc_iaq1742951816041; tools/odbc-test.sh refused_calls_in_dynamic_sql_through_odbc_cdz1742952471651'
# 6. The diagram overview; copy docs/{,zh/,ja/}dialects/syntax-diagrams{.md,/} back if it changed.
$P any $W 'COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams'
# 7. With everything committed.
$P any $W 'tools/dev/precheck.sh fb16ea9b9'
```

Golden does not cover all of KGFILE-023: the case tables (free format) in GC and IBM, and Hitachi, RM and ISO 85, are compared as XML of a build of fb16ea9b9 and of this tree with ~/.cobaltite/scratch-moved/T1193/core/all.py (corpus.py makes the files). KGFILE-023 stays `no-test` until this has run.

## Affected

None that runs today stops. Programs refused today run: names with a digit or `_` behind C, PASCAL, STDCALL of ENTRY and PROGRAM, PROCEDURE, FUNCTION after ADDRESS OF; ADDRESS OF PROGRAM in EVALUATE and INITIALIZE; INITIALIZE of a group with a constant by its type; `01 T CONSTANT TYPEDEF.`; parentheses of EXECSP. The data flow of such an INITIALIZE has no write to the constant. `01 CONSTANT` from level 21 on: other words, the same refusal. Guide: `selfcheck/T1193-guide.md`.

## Time
- 2026-12-30 18:13 → 2026-12-30 18:41 task-investigator (T1190, T1193 and T1195 together)
- 2026-12-30 18:44 → 2026-12-30 19:26 feasibility-checker (T1190, T1193 and T1195 together, study and design)
- 2026-12-30 19:36 → 2026-12-30 19:51 parser-engineer (15 min)
- 2026-12-30 19:51 → 2026-12-30 21:20 parser-engineer (89 min, waiting for the local line included)
- 2026-12-30 19:33 → 2026-12-30 20:06 feasibility-checker (corrections of the designs, T1190, T1193 and T1195 together)
- 2026-12-30 22:51 → 2026-12-30 23:36 parser-engineer (45 min; blocked on two design rows)
- 2026-12-30 23:36 → 2026-12-31 00:11 parser-engineer (35 min; PM ruling applied, commit 009788990, precheck, gate submit)
- 2026-12-31 02:20 → 2026-12-31 03:28 parser-engineer (68 min; code review return fixes, commit 77e8ec005, tests/precheck/golden/tree, resubmit)
