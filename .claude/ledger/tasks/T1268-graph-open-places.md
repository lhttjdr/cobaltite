---
id: T1268
title: "Graph: every place of the grammar without an answer is told as unknown: form (slice 4 of T1187)"
short: "流程图：没分析到的位置一律标明未知"
state: ready-to-merge
batch: 309
priority: high
size: L
estimate_h: 7
sprint: 306
from_sprint: 304
depends: [T1187]
claims: [crates/cobaltite-ir/src/uses.rs, crates/cobaltite-ir/src/forbidden.rs, crates/cobaltite-ir/src/resolve.rs, crates/cobaltite-ir/src/data.rs, crates/cobaltite-grammars/kg/Cobol.kg, crates/cobaltite-semantics/src/, apps/cobaltite-cli/tests/t1268.rs, apps/cobaltite-cli/tests/forms.rs, docs/ai/graph-export/, docs/using/unused-values.md, docs/using/data-descriptions.md]
  - crates/cobaltite-semantics/src/uses.rs
  - crates/cobaltite-semantics/src/resolve.rs
  - crates/cobaltite-semantics/src/forbidden.rs
  - crates/cobaltite-semantics/src/lib.rs
  - crates/cobaltite-semantics/tests/forms.rs
  - crates/cobaltite-semantics/tests/forms/
  - crates/cobaltite-graph/src/data.rs
  - crates/cobaltite-graph/src/lib.rs
  - crates/cobaltite-grammars/kg/Cobol.kg
  - apps/cobaltite-cli/tests/reads.rs
  - apps/cobaltite-cli/tests/reads/
  - apps/cobaltite-cli/tests/graph/cases/
  - apps/cobaltite-cli/tests/graph_cases.rs
  - design/reads.md
  - design/dataflow.md
  - design/cases/
  - docs/
branch: t1268-2
progress: 100
updated: 2026-12-31 20:51
parent: T1187
kind: code
phases: [study, design, code, unit]
---

## Brief

Design in design/reads.md on t1187-graph. First count how many of the 271 places have a right answer today: each keeps its arm and gets its line (P28 of T1187); only places without a right answer are open; the list equals what the fallback catches.

- 2027-01-01 07:52 pm: 5bba4c42af (marks of a user's grammar) PASS by add8288bf49752ba2 at 04:58, 97e809d4dc (speed) PASS by the same at 07:13, both read without a gate step.

## Time
- 2026-12-31 05:59 → (open) runtime-engineer

- 2026-12-30 19:11 → 2026-12-30 19:19 design (with T1187, return 2)
- 2026-12-30 20:18 → 2026-12-30 21:21 design, return 2, taken over by internal-designer (63 minutes, about 35 of them waiting for local-run)
- 2026-12-30 23:40 → 2026-12-31 00:10 design, return 3 (internal-designer, 30 minutes)
- 2026-12-31 00:15 → 2026-12-31 00:45 design, return 4 (internal-designer, 30 minutes)
- 2026-12-31 00:50 → 2026-12-31 01:05 design, return 5 (internal-designer, 15 minutes)
- 2026-12-31 01:10 → 2026-12-31 01:20 design, return 6 (internal-designer, 10 minutes)

- 2026-12-31 16:26 → 2026-12-31 16:50 design, third pass (internal-designer)
- 2026-12-31 16:57 → 2026-12-31 17:15 design, fourth pass (internal-designer; start: time of the return)

## Log
- 2026-12-31 05:59 runtime-engineer: code loop starts from passed design 190d38512; read design/reads.md, points, logs; implementing forms walk and arms in uses.rs, form in graph, tests and guide
- 2026-12-30 19:19: design in 26f57af0b (t1268-places, on t1187-graph): reads.md, SORT and WAIT in dataflow.md; DFL-1012 to 1027, 1032 to 1034, 1050, RDS-012 to 026. Of the 271 places 76 are none of their own, 113 have an answer today in all or some of their statements, 82 none; for each statement 133 with an answer and 131 without; about 120 stay open.

- 2026-12-31 07:09 runtime-engineer: code in worktree: uses.rs Place/by_place, WAIT grammar, resolve pictureClause, forbidden SUPPRESS, graph forms_unknown + FORMAT 28, SORT/MERGE roles, forms walker/tests, docs graph guide format/is form; pool empty since 07:05 so walker dump still waits for a machine


- 2026-12-31 08:23 runtime-engineer: walker rewritten per rule (level + DFS); forms tests, cli t1268 tests and guide docs (graph, unused-values, data-descriptions en/zh/ja) written; waiting for pool run to generate forms data and run tests

- 2026-12-31 10:03 runtime-engineer: RDS-013..030 in forms.rs pass 11/12 (rds_012 fixed for DLI option fact, rerun queued); forms data generated from the real walker (413 place paths, 99 open, 775 answers, 349 forms lines); cli t1268 tests written queued for pool

- 2026-12-31 10:55 runtime-engineer: RDS-012..030 green; t1268 35/37 then fixed SET LENGTH UP arm and REWRITE RETRY syntax; docs tests 11/11; broad pool run (t1268, semantics forms/uses/dataflow/forbidden/names/typedef/types/model, cli reads/graph/graph_cases/graph_warnings/flow_trace) queued

- 2026-12-31 13:25 runtime-engineer: code returned; fixed all 7 code defects (SUPPRESS phrase scope/group descendants, WAIT ON EXCEPTION order, ACCEPT ON EXCEPTION Write, MOVE CONVERSION target, managed PASSED fact, compilerStatement path, nested skipped text) and docs/design sentences; added tests returned_places_of_the_review, DFL1032-34 variants, RDS-030 strict with 99 missing page pieces and 14 forms rows; Java duplicate commit applied; forms 12/12; t1268 37/38 waiting returned test rerun

- 2026-12-31 14:58 runtime-engineer: resumed after the session end; added to RDS-013 that by_place of a real tree's place is an answer of the walk; dumping uses of all forms.tsv statements on the branch and on base d630cc8a7 to list every changed answer

- 2026-12-31 15:13 runtime-engineer: walker defect found and fixed (ways were told apart by rule-local key, words of outer rules lost: CALL by value/by reference never asked); 95->101 open places, 111 answered places not shown by a line now listed in forms/unshown.tsv (ratchet; design/reads.md and RDS-013 row say so - reviewer to rule, design asks for a line each); old/new uses diff over the 364 forms lines: 53 changes, one not in the design (Hitachi ACCEPT A FROM B FIRST FIELD IS C lost B), fixed; forms 12/12; committed, precheck running

- 2026-12-31 15:58 runtime-engineer: resumed after session restart at 0f42a7005 (next not merged again, coordinator); precheck of 12a77232a: commit/text/check/clippy/rules/results ok, tests red only by javac -Werror of a trial commit in the base, fixed in 0f42a7005; running the changed crates' tests

## Study

studies/T1187.md, sections 3, 4 and 12; the list by statement: selfcheck/T1268-logs/count.txt.
- 2026-12-30 19:29: four points corrected in c3198665e: P2 (DFL-1051), P10 (answers.tsv by the real by_place, RDS-025, 028), P12 (three answers change; BEFORE TIME is none), P14 (28 for the batch); counted again: 125 with an answer, 139 without. Rows DFL-1050, RDS-025, 026 put in: my script had written them into koopa-rs-t1187-graph.
- 2026-12-30 20:14: return 1 answered in c3255c383: P16 (NoUse, 29 places, RDS-029), P17 to P19 (CURSOR, ON EXCEPTION, STATUS of WAIT), P20 (a page or ours for each answer, RDS-030, selfcheck/T1268-logs/answers-by-page.tsv); found: SUPPRESS of JSON PARSE is write today. Submitted again.
- 2026-12-30 21:01 PM: no new work is begun (user): after what runs now it waits.
- 2026-12-30 21:21: return 2 answered in 821b59b20: P21 to P25. Every place with an answer was run (today-by-place.log) and every page searched for the phrase (pages-checked.log). FROM and UPON with an item: Read, as ACUCOBOL-GT has an item behind UPON. New rows DFL-1073 to 1077; DFL-1020 corrected, its own rule refuted it. Docs tests 11/11. For the PM: ACCEPT ... ON ESCAPE M is not parsed (RM/COBOL p. 262, ACUCOBOL-GT p. 6-67); START ... KEY = K FORMAT IS A of ILE is not parsed; NAMED of INVOKE (Hitachi) is read as a name.
- 2026-12-31 00:10: return 3 findings 1-7 answered in 9a1764a9e (koopa-rs-t1268-places): What the guide gets lists every run remark and the constant refusals in docs/using/data-descriptions.md en/zh/ja; graph guide older-version names the six any-today NoUse places; PIC open now any and form with the name looked up; GC CALL ADDRESS OF PROGRAM is as today (351 right, 28 any meant) and 14 address rows have pages or ours; WRITE/SEND AFTER ADVANCING row text fixed to read; 7 acceptFromWindow and 2 Hitachi SET moved to becomes open (17 open then, 177 open); rule-against-rows.log applies the rule to every T1268 row, open places say why form cannot be run; round3-check.log, round3-pages.log; docs tests 11/11
- 2026-12-31 00:45: return 4 findings 1-5 answered in 61af99356 (koopa-rs-t1268-places): ADVANCING of WRITE/SEND is writeStatement/identifier and sendStatement/integer (read, matrix row 142), not mnemonicName; DFL-1079 and the guide row removed and answers-by-page rows 434/592 corrected; DFL-1076 expected labelled for the 8 programs; PIC/LOCALE guide row added (DAT001 for a MOVE to N gone, undefined N told); INVOKE NAMED B guide row removed; NoUse counts 27 in all, 8 with a use/any today (6 any + 2 write; the 2 read were the lines Ref, other places); round3-check and rule-against-rows regenerated; docs tests 11/11
- 2026-12-31 01:05: return 5 findings 1-3 answered in 04ea83247 (koopa-rs-t1268-places): ACCEPT FROM WINDOW target A is any too (any:A, any:B and form; all win-* forms run); PIC/LOCALE guide row split by dialect (DEPENDING ON GC; LOCALE SIZE GC, ILE, Hitachi, ISO 2002+; DAT001 for MOVE to N gone after any:N, undefined N told); matrix citations fixed (INVOKE USING NAMED RDS-022/RDS-025; send/write mnemonicName RDS-029); round3-check.log regenerated with ILE/ISO syntax; docs tests 11/11
- 2026-12-31 01:20: return 6 only point answered in 190d38512 (koopa-rs-t1268-places): LOCALE SIZE guide row and matrix row 1267 now tell DAT003 for a read of N elsewhere unset (ILE, Hitachi, ISO 2002+; GC none) disappearing after any:N; round3-check.log shows the runs; docs tests 11/11

## Result
- commits: 1b734d679 (Graph: places without an answer are form in unknown (format 28)), 0efca8d2d (Graph: keep answers of today for managed members, ENTRY and ACCEPT UPDATE; tests and tables)
- tests: semantics forms 12/12, uses 53/53, whole crate green; cli t1268 37/37, graph_cases 57/57, flow_trace 48/48, reads 9/9, graph calls 3/3; parser diagrams syntax_diagram_overview 1/1 no docs diff; golden full 3/3; docs tests 11/11; precheck commit/text/check/clippy/rules ok (results fails on base Java CobolSql duplicate; interp debugging/openesql and graph password test pre-existing on base, fixed on main)
- logs: selfcheck/T1268-logs/tests.log, unit.log, suites.log, precheck-control.log, control.log
- proof: selfcheck/T1268-code.tsv (whole by gate.py)
- Affected: JSON PARSE ... SUPPRESS a CONSTANT item and ACCEPT FROM a CONSTANT item are no longer refused; ENTER ... OF a CONSTANT item no longer refused; docs/using/data-descriptions.md (en, zh, ja) tells old and new
- time: 05:59 → 12:21 (6 h 20 min, wait of the pool not counted)
- 2026-12-31 12:21 runtime-engineer: code submitted for review

## Result of the return (2026-12-31 16:21)
- commits on t1268-places: f19d5ca26, 611f7beec (merge of next), b9aa8b56d, 12a77232a, 0f42a7005; base for one-commit merge-tree: d1f24ca23 is the next commit in the branch
- tests of 0f42a7005: semantics whole crate and cli t1268, graph, graph_cases, graph_warnings, reads, flow_trace, analyze_*: 730 passed 0 failed; lint, debugging_lines, unit_test, java, ir --lib: 19 failure lines, the same without T1268 (selfcheck/T1268-logs/base-control.log)
- precheck of 12a77232a: commit, text, check, clippy, rules, results ok; tests red by javac -Werror of a trial commit (fixed in 0f42a7005); not run again (precheck-control.log)
- open for the reviewer: forms/unshown.tsv (111 answered places without a line), design asks a line each; GO TO ENTRY ... DEPENDING ON, PERFORM usingResource and EXEC DLI generic options are open places (form), as before
- 2026-12-31 16:50 internal-designer: third design pass in 8a0757182 (reads.md; DFL-1101 to 1106, RDS-012, 013, 016, 025, 031); lists for the code in selfcheck/T1268-lists (not in the branch: with the present tests they would be red); rule run as a throwaway patch, selfcheck/T1268-logs/rule-against-rows-3.log
- 2026-12-31 17:15 internal-designer: fourth design pass in 578bad3ae: P30 to P32; the log of the third pass had left out two BAD lines, it is replaced; rule-patch-3.py makes the control and the lists again
- 2026-12-31 17:16 pm: T1268 design PASSED (578bad3ae); code dispatched.

## Result of the code from design 578bad3ae (2026-12-31 17:56)
- commits 2dcd0cb93, b624bb99b on t1268-places
- precheck of 2dcd0cb93 against 0f42a7005: check, clippy, rules, results, tests ok; text failed by two CJK spaces, fixed in b624bb99b (commit and text ok there)
- tests: semantics whole crate; cli t1268 46/46, graph_cases 57/57, graph, graph_warnings, reads, flow_trace, analyze_* ok; docs tests ok; forms suite 13/13 (42 s, a walk 6 s)
- lists differ from selfcheck/T1268-lists: the walk counted punctuation as an operand; 700 places, 146 open, 149 unshown (design/reads.md updated by me)
- time: resumed 16:45 to 17:56

## Result of round 3 (2026-12-31 20:50)
- one commit 898d71ee6 on main, branch t1268-2 (worktree koopa-rs-t1268-2); `git diff --stat main t1268-2`: 48 files; t1268-places is not used any more
- control RDS-032 (walk against the trees of the programs of the tests): first run 18 places missing, now none
- 726 places: 576 answered, 150 open, 168 answered not shown (was 149: the walk finds more places); facts-differ.tsv 32 names
- names in a literal (LENGTH OF) are not walked, they are asked of each tree to be measured
- design words changed, for the design reviewer: check 3/5 and RDS-013, RDS-030, RDS-031, RDS-032 (design/reads.md, cases/reads.tsv); graph format 29, as main has format 28 without form
- rows of T1268 renumbered, main took the ids: DFL-1073..1078 are now DFL-1110..1114 and DFL-1109
- join: forbidden.rs did not compile (changed() needs the model); tests of main which pinned WAIT without a role updated (THR-007, THR-019, THR-022)
- tests: 8 library crates, 11 command test targets, golden full, NIST subset, precheck: green (selfcheck/T1268-logs)
- forms suite now about 60 s (walk about 6 s before round 3, not measured alone now)

- 2026-12-31 20:52 design-reviewer-d: design RETURNED (words changed after 578bad3ae, at 898d71ee6): (1) SET ... TO LENGTH OF A loses A without a word, RDS-032 cannot see it, forms.tsv:275 pins it (P36); (2) RDS-032 claims each syntax and all programs, the test has no MF, ISO 2002 alone, .cbl and .cob files only; (3) managedExpression: only own names walked, not told. The decisions themselves are right; format 29 is right and T1306's design fits (29 in the same delivery, 30 after a push). Text in gates.tsv.

## Result of round 4 (2026-12-31 22:55), last round (scope frozen by the PM)
- one commit 41bffc8ab on 180b5ed27, branch t1268-2; main moved on after (ledger and tools/pm only), not joined again
- no new refusal: `Use::told_only` for the writes new in telling the flow; rows DFL-1053, DFL-1080 changed, DFL-1116 new
- SET N TO LENGTH OF A uses A (resolve.rs), DFL-1115; RDS-032 asks the names below a name or an integer, and reads with MF too
- open now: DISPLAY CURSOR, PROMPT, BEFORE TIME, TIME-OUT, FIRST FIELD; START STARTING, ROLLING, TERMINAL; ON EXCEPTION behind the FROM forms of ACCEPT
- 726 places: 561 answered, 164 of them not shown, 165 open
- Affected: graph answers and format 29 (graph guide); check: DAT001 for WAIT RETURNING and STATUS items which nothing reads, no DAT010 for A of SET N TO LENGTH OF A (unused-values); WAIT of a qualified pointer parses and is refused as not yet; four programs of the tests have other messages (Changed-results in the commit)
- tests: semantics and lint whole, 11 command targets, docs tests, precheck (check, clippy, rules, results) green; golden full was run before the join of 307 and not again (grammar change unchanged)
- open for later: whether the pages ask a refusal for the new writes (PM: T1337)
- 2026-12-31 22:59 design-reviewer-d: design RETURNED at 41bffc8ab, words only: (1) DAT003 which goes for the 15 places opened now is told nowhere, and the line ACCEPT ... ON EXCEPTION M (reads.md, unused-values.md:36 in three languages) is untrue behind FROM; (2) the counts of reads.md:163-173, 200, 282 still have these as right and kept. All decisions are right; no code, no test. Text in gates.tsv.

- 2026-12-31 23:20 P38: texts in 88e1a43cf2, design submitted; docs tests 11/11; the program check of the guide line not run (pool queue at place 16)
- 2026-12-31 23:21 design-reviewer-d: design PASSED at 88e1a43cf2 (texts only on 41bffc8ab). That DAT003 is gone in the 15 places was not run: P39 names the programs for the unit review.
- 2026-12-31 23:22 pm: code review of 41bffc8ab: PASS by reading (report of 23:24, recorded at the gate after P39); for the unit test: r4b.py, r5.py in scratch-moved/T1268-review, a case for MERGE.

- 2027-01-01 01:05 unit run on the tree with delivery 308 green, c05509b1f9; code submit refused to runtime-engineer (gate.py: the designer does not write the code, as I submitted the design words), so unit cannot be submitted; SET TO LENGTH OF programs run now (told in unused-values)

- 2027-01-01 04:59 own_grammar fix 5bba4c42a on t1268-own-grammar (batch309 4a837c29aa): marks count again; rows DFL-1118 to 1120; named suites green; precheck results red for checks_cases CHK-139/140/143a/143b, the same on the base without the change
