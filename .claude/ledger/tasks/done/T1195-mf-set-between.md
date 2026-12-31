---
id: T1195
title: "Micro Focus: $SET between statements, first SWITCH-TYPE, REMAINDER, RETRYLOCK"
short: "Micro Focus：语句之间的 $SET 被拒绝"
batch: 307
state: merged
priority: high
size: M
estimate_h: 5
sprint: 306
from_sprint: 304
depends: [T1149, T1150]
claims: []
branch: t1195-set-2
worktree: ../koopa-rs-t1195-set-2
progress: 100
updated: 2026-12-31 21:00
kind: code
phases: [study, design, code, unit]
---

## Brief

studies/found-2026-12-30.md section 2, No. 9.

## Log

- 2026-12-31 21:00 pushed with delivery 307 (main 29a360b0dc).
- 2026-12-30 18:41 task-investigator: Study written: 52 directives with any, 9 not by place. REMAINDER and RETRYLOCK by the page, SWITCH-TYPE with a decision; 4 slices, 5 h. studies/T1195.md, selfcheck/T1195-matrix.tsv, -points.md.
- 2026-12-30 19:12 feasibility-checker: study passed with corrections ("Checked"); design written in t1193-forms: page, rows, matrix, self-check, guide text.
- 2026-12-30 19:26 feasibility-checker: design handed in, t1193-forms 8ad963b91; self-check whole, local docs tests green. Not run: golden full, any build of the rule.
- 2026-12-30 20:06 feasibility-checker: review 1 answered, eb93c35d9: REMAINDER"1" stays for Server Express, every late form named in the guide, SYNC from 12.0 and seven others from 11.0 on.
- 2026-12-30 20:12 engineer: code started in t1195-set c917c3a22; no pool today, code checked by reading and local-run.sh.
- 2026-12-30 20:26 engineer: STOPPED at the RETRYLOCK rule of the design (back to loop 1). `RecordLocks` is compared as a whole between the programs which have one EXTERNAL file (`OnePath::also` one_path.rs 971, `is_shared_as` connection.rs 627, `locksRecords.contains` CobolFile.java 843; more than one kind is refused). `lets_retry` set for every file is another value where one program has FILE STATUS (up to 2.3, SX) or FILE STATUS, USE and RM (from 2.3 U1) and the other has not, also without any RETRYLOCK. Those programs run today and would stop. Proof: selfcheck/T1195-logs/code-external-locks.log (v23 and rm run; v23r and rmr, which differ in just this value, are refused).
- 2026-12-30 20:26 engineer: two gaps of the guide text, selfcheck/T1195-logs/code-late-more.log: METHODDEFAULT"REFERENCE" (P18) is not in the three lists; a late REMAINDER"1" also stops at MF:LEVEL-11, which stands for SX-2.2.
- 2026-12-30 20:26 engineer: written in t1195-set, NOT committed, NOT compiled, no test yet (copy: ~/.cobaltite/scratch-moved/T1195/code/partial.patch): REMAINDER by statement in ir, interp, llvm, native, java; SWITCH-TYPE by its uses; the 68 entries and REMAINDER of SX in MF.toml; `never` in general. RUNTIME-ENCODING has the plain entry (P21). RETRYLOCK is untouched and refuses as on main. local-run.sh check was queued from 20:21 to 20:26 and never began. Progress 45: 3 of 4 rules written, no rows, no docs.
- 2026-12-30 20:27 engineer: PM: RETRYLOCK is cut out as T1282 (way A); the other three rules go on.
- 2026-12-30 20:44 engineer: rows, tests and docs of the three rules written; 42 programs for 25 rows. ILCLR, JVMCLASSPATH (first line) and ILINCREMENTALBUILD (never) added to the table: their pages say so and the 68 of the design do not have them. In the local queue: check of 9 crates, rules, docs. Progress 75: written and proof whole, not compiled yet.
- 2026-12-30 21:13 engineer: code handed in, uncommitted in t1195-set (patch: selfcheck/T1195-logs/code.patch). Pool: cargo check of the workspace with tests green, 0 warnings. precheck text clean. Of the docs tests design_cases (5) and docs_contents (3) green; manual_pages 2 of 3, an exemption (GUID-1A961A27) was no longer needed and is taken out, not run again. No other test has run.
- 2026-12-30 23:41 feasibility-checker: design corrected for P23/P24, 5ed77a945: JVMCLASSPATH never at 2.3 to 2.3 U2 (GUID-1DEEB8CC), treated never for 2.1 to 2.2 and 5.0 to 10.0, first-line from 11.0; DOTNET, ILGEN, JVMGEN never (HRCDRHCDIRCR, HRCDRHCDIRBL, GUID-A042F670); LIST/PRINT by form (plain any, destination or () never by form, PRT003 warning), 74 entries, rows MDR-615 to 618, MDR-625; docs corrections in design. Dimension added to matrix: release of page, form of directive. docs tests green (design_cases 5, docs_contents 3, manual_pages 3). No product code.
- 2026-12-31 00:08 feasibility-checker: design review round 3 RETURN R1-R9 addressed, 040e0d0fd: NLS-CURRENCY-LENGTH added (75 entries: 35 first-line, 17 initial, 23 never; exception list for SOURCE-ENCODING/CICSECM/COBOLDIR/COPYPATH/REWRITELS and six unknown pages); JVMCLASSPATH and JVMGEN 12.0 marked ours; exact PRT003 payload and WB2/WB3; MDR-487/612/613 defect with page result and columns fixed; rows MDR-615 to 619, MDR-620/624/625 counts; matrix release/form cells, NOILCLR, NLS, between-program and 2.2 cells, summary counts; guide rewritten en/zh/ja (52/23, no RETRYLOCK promise, NOJVMCLASSPATH both places, NLS, corrected releases, quoted message/example); design.tsv rewritten and cause line; R9 binding appended to T1195-code.tsv. docs tests green (design_cases 5, docs_contents 3, manual_pages 3), log design-round3-docs.log. No product code.
- 2026-12-31 01:33 feasibility-checker: design review round 4 RETURN R10-R12 addressed, b7ef26d10: default MF labelled VC-12.0 (27 initial at VC-11.0; design line 74, design.tsv lines 7/32); NLS-CURRENCY-LENGTH entry since.VC-2.3 initial (before 2.3 as today, taken silently), 2.1/2.2 cells added to matrix and MDR-619, MDR-620 release scope (JVMCLASSPATH 11.0, NLS 2.3); matrix VC-12.0 rows for NOJVMCLASSPATH and NOJVMGEN say ours (rows 1732/1733/1766/1767/1797). docs tests green 11/11, log design-round4-docs.log. Two cause lines in design.tsv. No product code.
- 2026-12-31 01:59 engineer: design b7ef26d10 passed round 5; code and docs brought in line: 75 entries (35 first-line, 17 initial, 23 never), JVMCLASSPATH/DOTNET/ILGEN/JVMGEN/NLS-CURRENCY-LENGTH, LIST/PRINT forms with empty-parens and form-level set, Setting::parenthesized and Directives::place_of, exact PRT003 payload, tests for MDR-615/616/618/619 and MDR-625, set-words.py (case/comment/form lines, 3,108 lines) and tsv regenerated, docs en/zh/ja, design rows. docs tests green 11/11. Pool run next.
- 2026-12-31 02:26 engineer: pool: cobaltite-rules all green (186 lib + integration); options_dump hashes regenerated (191 options changed/new, LIST()/PRINT() rows); selected directive_cases 66 of 989 green (MDR-487..628 incl. 615/616/618/619); guide_directives 31 green incl. TIME example. Fixed switch_kind errors swallowed in is_value (MDR-613a: is_switch_condition, conditions.rs) and parallel test folder collision (command_at unique folder). Rerun of the two check/lint tests queued behind other runs.

- 2026-12-31 13:43 engineer: merged origin/main 118f80ca7 (includes next d1f24ca23, batch 305 pushed) into t1195-set a13179475: the old design branch sat on a trial tree with other tasks' uncommitted work; tree is origin/main plus the T1195 design; stash of the code loop re-applied, 6 conflicts resolved against main (turns/checks-of-operations are not in main: dropped; of_stored kept; keeps_numbers_of_based kept). cargo check --workspace --tests green 0 warnings in pool; docs tests 11/11 local.

- 2026-12-31 14:05 engineer: commit a7c335878 (code, tests, docs on origin/main 118f80ca7 + design a13179475); cobaltite-rules all green local incl. regenerated options_dump hashes (380 lines, only the directives/forms/PRINT()/LIST() and never-warning hashes); docs tests 11/11. Pool queue full (8 slots held by other tasks' prechecks): waiting to run the rows, guide, results and precheck.

- 2026-12-31 14:18 engineer: pool i-0093: rows 45 of 989 cases green (1/1), 4 specific functions green, guide_directives 31/31, results_of_run ok (only existing programs mdr-487 and mdr-502 change; Changed-results lines in e92f280e1). precheck on i-0b8 failed when that machine shut down; rerun on i-001216566d0cecb48 (c6a.4xlarge) now.

- 2026-12-31 14:49 engineer: precheck e92f280e1 against 118f80ca7 OK in 1299 s on i-001216566d0cecb48 (c6a.4xlarge, no seed): commit ok, text ok, check ok, clippy ok, rules ok, results ok (mdr-487, mdr-502 told by e92f280e1), tests ok (directive_cases+guide_directives 39/39, interp 2, ir 24, java 10, lint 0, llvm 2, native 0, rules 213, semantics 46). Related interp/java/lint/cli tests running next; log selfcheck/T1195-logs/precheck.log.

- 2026-12-31 14:58 engineer: resumed after the session ended 14:51; e92f280e1 clean, precheck green; running the rest of the tests-for list in the pool (others3.log in ~/.cobaltite/scratch-moved/T1195/code2) before the code hand-over.

- 2026-12-31 15:28 engineer: rest of the tests-for list green in the pool on e92f280e1 (semantics, interp, java, lint, cli, guide_shells, unit_test every_jvm, diagrams overview): 74 result lines, 2256 passed, 0 failed, 5 ignored, no "skipped:" line; selfcheck/T1195-logs/suites.log. Code submitted at the gate.

- 2026-12-31 15:35 engineer: code returned (P25-P28). New branch t1195-set-2, worktree koopa-rs-t1195-set-2: one commit on main (old t1195-set kept, not to be merged); Decisions of the design page restored; `set` on a form in a user rule file takes effect; design page, MDR-617 (new case), README sentence and guide words corrected; merge-tree with t1182-cics-dli and t0702-locks clean. precheck running.

- 2026-12-31 15:59 engineer: resumed after the session restart; precheck of fe2e259d4 had stopped after rules (user_rule_files 18/18 before it); running it again (precheck4.log in ~/.cobaltite/scratch-moved/T1195/code2).

- 2026-12-31 16:13 engineer: precheck of fe2e259d4 ok (399 s); code submitted again.

- 2026-12-31 16:36 engineer: unit loop on fe2e259d4: what tests-for.py names beyond the precheck, green: 2273 passed, 0 failed, 6 ignored (selfcheck/T1195-logs/unit.log; rules, semantics, lint sections from a run whose machine was taken back after them, the rest from a second run); three_ways of the 6 named tests 122 programs, 0 differ. precheck.log of the same commit has directive_cases + guide_directives 39/39. Unit submitted.

## Result

- Branch t1195-set-2 (worktree koopa-rs-t1195-set-2): one commit, fe2e259d4, on main 368596541. t1195-set is kept and must not be merged.
- Done: REMAINDER and SWITCH-TYPE from their $SET on (run, compiled, Java); the place table of 75 directives in directives/MF.toml; `set` on a form in a user rule file takes effect; guide, compatibility, design in the same commit. RETRYLOCK is T1282.
- Tests: precheck of fe2e259d4 against 368596541 ok (precheck.log). unit.log: the rest of tests-for on fe2e259d4. Golden full, NIST and the whole three_ways are left to the batch.
- Changed-results: mdr-487 (another message), mdr-502 (runs now).
- merge-tree: clean with t1182-cics-dli and t0702-locks; 3 conflicts with next as of 15:30 (design/mf-directives.md, design/cases/mf-directives.tsv, docs/evidence/README.md).

## Affected

- A late directive which has to stand first and changes nothing ran without a word and stops now (list and message in `selfcheck/T1195-guide.md`): the 52 first-line/initial directives, including `NOILCLR` and `NLS-CURRENCY-LENGTH"…"`, `NOJVMCLASSPATH` from 11.0 and 12.0 behind the first line (a program which runs on main today stops), `NOCALLMCS` and `COMS85` up to 4.0, `COMP5-BYTE-ORDER"NATIVE"` up to 2.2 Update 2. What to do: move the line before IDENTIFICATION DIVISION, or take it out.
- One of 23 directives which cannot be in `$SET`, `NOJVMCLASSPATH` at 2.1 to 10.0, and the forms `LIST"filename"`, `LIST()`, `PRINT"filename"`, `PRINT()`: `check` has a remark, `lint` a warning, so its status is 1. This is new for `NODOTNET`, `NOILGEN`, `NOJVMGEN`, `NOILINCREMENTALBUILD`, `NOJVMCLASSPATH` at 2.1 to 10.0 (main was silent there) and the four forms. What to do: take it out, or `--directives`.
- `--dialect MF:SX-2.0` to `MF:SX-5.0` and `MF:LEVEL-11` (stands for SX-2.2): REMAINDER behind the first line stops there, also `REMAINDER"1"`, which changes nothing and ran. What to do: take it out or put it first. No result of a DIVIDE changes.
- REMAINDER and SWITCH-TYPE behind a statement, refused today, run. SWITCH-TYPE with statements using a switch before and behind a directive of another value is still refused (defect, not yet). RETRYLOCK stays as on main (T1282).

## Time
- 2026-12-30 18:13 → 2026-12-30 18:41 task-investigator (T1190, T1193 and T1195 together)
- 2026-12-30 18:44 → 2026-12-30 19:26 feasibility-checker (T1190, T1193 and T1195 together, study and design)
- 2026-12-30 19:33 → 2026-12-30 20:06 feasibility-checker (corrections of the designs, T1190, T1193 and T1195 together)
- 2026-12-30 20:12 → 2026-12-30 20:26 engineer (code) (14 min)
- 2026-12-30 20:27 → 2026-12-30 21:13 engineer (code) (46 min, waiting for the local queue and a usage limit among them)
- 2026-12-30 23:25 → 2026-12-30 23:41 feasibility-checker (design correction) (16 min)
- 2026-12-30 23:42 → 2026-12-31 00:08 feasibility-checker (design review round 3, R1-R9) (26 min)
- 2026-12-31 01:25 → 2026-12-31 01:33 feasibility-checker (design review round 4, R10-R12) (8 min)
- 2026-12-31 01:34 → 2026-12-31 02:26 engineer (code after design pass) (52 min)
- 2026-12-31 13:05 → 2026-12-31 14:51 engineer (code: merge main, pool tests, commit, precheck) (106 min)
- 2026-12-31 14:53 → 2026-12-31 15:28 engineer (code: rest of the tests, submit) (35 min)
- 2026-12-31 15:30 → 2026-12-31 16:13 engineer (code: corrections of P25-P28; two session restarts)
- 2026-12-31 16:15 → 2026-12-31 16:36 engineer (unit loop)

## Notes for others

- For the design, RETRYLOCK, two ways (neither chosen here): (A) the READ alone has the product, directive of its place and condition of its file, set in `assign_declaratives`, and `RecordLocks` loses the field; then RETRYLOCK no longer makes two programs differ, and v23r, refused today, runs. (B) `lets_retry` is only set where a READ of the file in that program has RETRYLOCK; then today's refusals stay. The dimension missing in the matrix: two programs with one EXTERNAL file, with and without RETRYLOCK, FILE STATUS and USE.
- Files which T1193 changes too: crates/cobaltite-ir/src/lower.rs now; docs/dialects/compatibility/README.md (en, zh, ja) when the docs of T1195 are written.
- 2026-12-30 20:27 PM: RETRYLOCK is T1282 now; T1195 goes on with REMAINDER, SWITCH-TYPE and the table. RETRYLOCK late is refused as on main; its rows leave the branch or are 'not yet'.

## Pool commands

For the run after midnight (UTC+9), after the code review. Base of the branch: c917c3a22. `W=/home/demo/Workspaces/koopa-rs-t1195-set; R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh`. Output of each into `~/.cobaltite/scratch-moved/T1195/code/`, the green logs then to `selfcheck/T1195-logs/unit.log` and `precheck.log`.

1. Rows and guide (three ways; grep `kipped`, 45 of n cases):
```
$R any $W 'COBALTITE_CASES=MDR-487,MDR-490,MDR-502,MDR-590,MDR-591,MDR-592,MDR-593,MDR-594,MDR-595,MDR-596,MDR-610,MDR-611,MDR-612,MDR-613,MDR-614,MDR-620,MDR-621,MDR-622,MDR-623,MDR-624,MDR-626,MDR-627,MDR-628 cargo test --locked --no-fail-fast -p cobaltite-cli --test directive_cases -- --nocapture --exact directive_cases'
$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test directive_cases -- --nocapture --exact the_text_of_the_ir_names_another_remainder_hrcdrhcdir96 check_tells_two_kinds_of_switches_hrcdrhcdir6v check_and_lint_tell_what_cannot_be_in_set_hrcdrhcdir3r; cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_directives'
```
2. What the change touches besides: DIVIDE, switches and options of the other tests:
```
$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-rules; cargo test --locked --no-fail-fast -p cobaltite-semantics --test options --test model; cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_run_time_directives --test micro_focus_defaults --test micro_focus --test mf_record_locks --test options; cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus; cargo test --locked --no-fail-fast -p cobaltite-lint; cargo test --locked --no-fail-fast -p cobaltite-cli --test arithmetic_cases --test lint'
```
3. All rows of directives, once: `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test directive_cases -- --nocapture --exact directive_cases'`
4. The table of options gets its hashes anew (before 2, or `options::dump` is red there): `$R any $W 'COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump 1>&2; tar -cf - crates/cobaltite-rules/tests/options_dump' | tar -xf - -C $W`, then read the diff of `hashes.tsv`: only the lines of the 71 directives, REMAINDER in SX and LEVEL-11, and NOLNKALIGN and the like may differ.
5. After these are green: commit with `Changed-results:` lines for the programs which `results_of_run` names, then `$R any $W 'tools/dev/precheck.sh c917c3a22'`.
- 2026-12-31 16:40 pm: unit PASSED (fe2e259d4 on t1195-set-2; never join t1195-set).
