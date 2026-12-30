---
id: T0614
title: "HITACHI execution rules (cobaltite run refuses HITACHI programs as a whole, HITACHI-run.toml)"
short: 日立执行规则
owner: runtime-engineer
priority: high
size: M
estimate_h: 7.5
actual_min: 283
progress: 95
batch: 302
state: review
worktree: /home/demo/Workspaces/koopa-rs-t0614-hitachi-run
branch: t0614-hitachi-run
depends: T0589 T0607 T0608 T0609 T0610 T0611
claims: OpenTP1 runtime (HITACHI-run.toml, interp dialect rules)
---

## Brief

Piece of the OpenTP1 split: tasks/T0589-opentp1-impl.md (Notes for others, sizes and pages) and tasks/done/T0066-*.md (Result). Builds on T0589 piece 1. Tests name the PCBL pages; docs en/zh/ja (docs/using/input/README.md#opentp1, compatibility row "Hitachi OpenTP1").

## Time

- 2026-12-30 21:44 → 23:26 runtime-engineer (102 min; reds of the full test of batch 302: the two of the Hitachi rules)
- 2026-12-30 17:38 → 17:43 runtime-engineer (corrections of code review 3, 5 min)
- 2026-12-30 17:11 → 17:36 runtime-engineer (corrections of code review 2, 25 min)
- 2026-12-30 16:36 → 17:09 runtime-engineer (corrections of code review 1, 33 min)
- 2026-12-30 16:01 → 16:30 runtime-engineer (commits 1 to 6 on main of batch 301, 29 min)
- 2026-12-30 15:59 → 16:00 runtime-engineer (1 min)
- 2026-12-30 14:21 → 15:28 runtime-engineer (code, commits 1 to 6, 67 min; then the usage limit)
- 2026-12-30 14:07 → 14:15 internal-designer (design after return 1)
- 2026-12-30 13:32 → 13:59 internal-designer (design and case table)
- 2026-12-30 13:11 → 13:26 task-investigator (study corrected, 15 min)
- 2026-12-30 13:02 → 13:10 evidence search (sign byte, DISPLAY, variable records)
- 2026-12-30 12:48 → 13:01 task-investigator (study of T0614 and T1141 together, 13 min)

- 2026-12-29 11:58 → 12:04 procobol-engineer (reading the manuals only)

## Log

- 2026-12-30 16:46 runtime-engineer: the eleven points of selfcheck/T0614-review-code-1.md corrected in code, rows, design and guide (en, zh, ja): `Kind::zero_sign` is the one function for each kind of receiver; items whose form no page tells are USAGE INDEX and BINARY-LONG and the like, for Hitachi alone; `NOT <>` has words of its own; each row runs all its programs the same ways (rows 172 to 194), a defect is marked `wrong`. Matrix 288 cells, controls 1 to 15, tomorrow.sh renewed. Remark on point 6: 3021-3-605-60, p. 455, has no `<>` in its list of the operators whose NOT can be read in two ways, so by both books that NOT is a logical one; it could run by that later, as PM decides.
- 2026-12-30 16:30 runtime-engineer: on this machine green on the merged branch: all of cobaltite-rules, cargo check --tests of seven crates without a warning, docs (selfcheck/T0614-logs/code-local-*.log). Design committed. Waits for the pool: tomorrow.sh.
- 2026-12-30 16:15 runtime-engineer: main with batch 301 merged, commits 3 to 6 on the branch: bbc573d5a, c24ee6342, 4cd2dd571, 9ccf618a7, proved line by line the same as the tested ones; the only conflict was a table row of other-results.md, both kept. Worktree koopa-rs-t0614-snap removed. Design says what is built (lines 1 to 6), line 8 before 7, the reason for probe.rs, GC `open`. Matrix (206 cells) and self-check are whole. The matrix showed that nobody tested check and lint of HIT-042; the controls showed three conditions without a program at their edge: a test and three programs are written, UNCOMMITTED in the worktree until they ran.
- 2026-12-30 16:00 runtime-engineer: stopped at line 7 as ordered, it cannot be built as written (question of 14:23 below). Commits 1 and 2 are on the branch (7ee360899, 0f930104f). Commits 3 to 6 are written with docs in en, zh, ja and each passed its rows and the registry tests alone in the pool (selfcheck/T0614-logs/code-each-commit-3-to-6.log); they stand as 6e68f5c7f, 545fce8ec, b3320af84, 9112c67d9 at the detached head of the worktree koopa-rs-t0614-snap, which must not be removed, and not on the branch, as the pages of batch 301 are not on main. The task worktree has the same files uncommitted. Progress: 6 of 13 lines.
- 2026-12-30 14:22 runtime-engineer: code begun from e641b9a5d; main merged first, commits 1 and 2, then the rest when batch 301 is on main.
- 2026-12-30 14:21 internal-designer: design corrected after return 2, e641b9a5d: the four points and the words at CLOSE; 164 rows; references checked by script (selfcheck/T0614-logs/design-row-references.log).
- 2026-12-30 14:15 internal-designer: design corrected after review 1, 955a908f0: all eight points and P20 to P24, 160 rows; also found: CLOSE without room is 90 (H 1085, item 5), not 34; -MinusZero is run.sign-of-zero = "dropped". The search for URR071 is taken in.
- 2026-12-30 13:59 internal-designer: design handed over, 5f460529e in t0614-hitachi-run: design/hitachi-execution.md, design/cases/hitachi.tsv (144 rows), selfcheck/T0614-design.tsv, logs design-*.log. Found beyond the study: relative and indexed files would run by the statuses of IBM (refused in 2b), SD with a device word has to run, numeric functions wait for the arithmetic (P2, NUMVAL), a contained program for CALL, GC keeps the sign of a zoned zero by zoned-moves. New: evidence kind `standard`, NOT_YET in run.rs, URR070, URR071. Branch hitachi-pages has to be merged first.
- 2026-12-30 13:32 feasibility-checker: study PASSED for slices 1, 2a, 2b; points P1 to P19.

- 2026-12-30 13:31 feasibility-checker: second check: study RETURNED for one new point (sign of a zero, H 837, 838); the eight old ones hold: studies/T0614.md.

- 2026-12-30 13:26 task-investigator: study corrected, second version (the first: ~/.cobaltite/scratch-moved/T0614/study-before-r2.md, with the section Feasibility). The 8 points answered; the other values tried, programs in scratch-moved/T0614/r2. Newly found wrong: string-operands, sort.missing-files with FILE STATUS, 90 for a folder, READ at the end without a phrase, `DD_` for a literal. Slices 1, 2a, 2b: 7.5 h left, not 4; arithmetic, lines and standard files to T1181.
- 2026-12-30 13:10 evidence search: negative USAGE DISPLAY is X'70' to X'79' (SORT manual NTSO0086, NTSO0442; EY430072); variable files have a header of 128 bytes and 4 bytes of length per record (H 204, NTSO0133); DISPLAY of signed numbers: nothing found. studies/T0614.md section 2; branch hitachi-pages.
- 2026-12-30 13:07 feasibility-checker: study RETURNED, 6 refuted, 2 open (one needs a decision): studies/T0614.md, Feasibility.

- 2026-12-30 13:01 task-investigator: study written: studies/T0614.md, selfcheck/T0614-points.md. 85 of 86 run rules without a value, 40 stop every program; 46 values proved enough with a rule file. 12 slices, about 21 h. Five decisions for the PM.

- 2026-12-29 12:04 procobol-engineer: stopped, by order: no new task before the written work is on main. No table and no file changed. What was read, with pages, is in /home/demo/.cobaltite/scratch-moved/t0614/notes.txt.
- 2026-12-26 pm: created from T0589's split.

## Result

- Commit df449f273 on t0614-hitachi-run: the corrections of code reviews 1 to 3 (HIT-172 to 199, guide in en, zh, ja, design, self-check), and the two reds of the full test of batch 302 fixed:
  - `every_rule_of_micro_focus_is_tested`: the three keys which MF-run.toml gained are in OTHERS (run.binary-byte-order: micro_focus.rs `binary_with_bytes`; run.sign-of-zero and run.stop-with-text: hitachi_cases, HIT-035a, 185a, 185d and HIT-068).
  - HIT-196b: `Run::for_programs` refuses with the rules of step 3 of design/rules-as-data.md alone (neither a point for the scope nor in `SELDOM_NEEDED`); a rule of `SELDOM_NEEDED` is refused only where a program depends on it. So sign-of-zero is named alone; Fujitsu's message names 37 of 85 rules, GC+COBOL85 4 of 9, GC+GCOS 1 of 4. Tests in crates/cobaltite-rules/tests/files.rs updated; design/rules-as-data.md says so.
- Pool: precheck green on df449f273 against c7a885a17 (380 s): check, clippy, rules 45 tests, results 49807 programs (641 told: HITACHI, HITACHI64, FUJITSU, FUJITSU64, RM), tests (hitachi_cases 8, micro_focus_probes/micro_focus_prototypes/interp lib 48, rules 211, runtime 287, semantics 44, ir 23, java 10, llvm 2). Logs: selfcheck/T0614-logs/precheck.log and tests.log.
- Docs: design/rules-as-data.md; the rest of the docs of the commit are the review corrections already in the design.
- Open: the 9 lines of the design (values for files, line sequential, SORT) are task T1251; the defects of main found on the way (HIT-176, 177, 199) are in found.md.

## Affected

- A run in which a program of another dialect calls one of Micro Focus: the called one keeps the minus sign of a zero by its own rule, shows `-0` in an edited item, and stops at UAR022 at a MOVE of such a zero to one. Page: docs/using/other-results.md, "The minus sign of a zero in a run of two dialects": `ADD 0 TO A`, or `UAR022=unguaranteed`.
- A rule file of a user which extends no dialect, or `common` or FUJITSU, which have none of the three new keys, and lacks them: nothing changes (HIT-018, 039, 185 to 187). With `syntax = "HITACHI"` it is refused with the name of the key.
- A rule file which extends a dialect and gives another `environment` (IBM with `micro-focus`, MF with `none`): the sign of a zero goes by the dialect now, before by the environment. Page: docs/using/other-results.md, the table, with the line `sign-of-zero`; HIT-197. The old results were run with the build of main.
- A rule file which extends HITACHI and gave every other rule: refused as a whole without `run.sign-of-zero`; docs/using/rule-files.md.
- The whole-program refusal of a program whose rules miss a rule which every program needs says fewer names: HITACHI, HITACHI64, FUJITSU, FUJITSU64 name the rules of step 3 of design/rules-as-data.md; GC+COBOL85 and GC+GCOS likewise; the refusal of DIVIDE with REMAINDER says that it divides. No program which ran before stops or gives another result; docs/using/hitachi.md and the guide quote only `it is not known how HITACHI executes programs`, which is unchanged.

## Notes for others
- 2026-12-26 pm: blocked: needs the user to decide whether HITACHI execution rules are high now (OpenTP1 is only usable for real with them). Split before dispatch.
- 2026-12-26 01:29 pm: user: "OpenTP1优先一些" — the OpenTP1 pieces T0607-T0611 go first; HITACHI execution rules after them (stays high, unblocked from the user question).
- 2026-12-30 04:24 pm: takes over T0459 (tasks/done/T0459-hitachi-by-value-receiving.md): Cannot be reached before the rules of T0614.

## Cut and decisions (PM, 2026-12-30)

This task: slices 1 and 2 of studies/T0614.md; the rest is T1181. Section 8: 1 (a), 2 (a), 4 (a), 5 (a) of the study. 3: a registered point, refused by default as `design.md` says; `unguaranteed` takes `7n`. The refusal comes only where the sign byte is seen (record of a file, redefinition, group move), not for each signed item.
- 2026-12-30 13:15 pm: study returned (section Feasibility of the study, 8 points). DISPLAY of numbers: a registered point, refused by default, `unguaranteed` prints the digits only, unless the search for pages (running) settles it. Waits for that search.
- 2026-12-30 13:25 pm: decision 3 closed by pages (NTSO0086, NTSO0442, EY430072): zone 7, no warning. DISPLAY of numbers: registered point, refused by default (`unguaranteed`: unsigned digits only; signed as LEADING SEPARATE, X 541). Variable records: refused, with p. 204 and NTSO0133.
- 2026-12-30 13:30 pm: decisions: division is the first slice of T1181 (until then refused by name); NOT before >= and <= refused for want of a rule. This task: slices 1, 2a, 2b.
- 2026-12-30 13:42 pm: P19 (sign of a zero) is part of slice 1: MOVE keeps the sign as H 837, 838; COMPUTE: a registered point, refused by default. A rule of its own for Hitachi, not the flag of Micro Focus.
- 2026-12-30 14:23 runtime-engineer: QUESTION for line 7 (design section 8), asked early, commits 1 to 6 do not need it: "the values of section 3 but those for files" leaves HITACHI refused as a whole, because four file keys are in neither `SELDOM_NEEDED` nor `POINTS`: `files.missing-for-update`, `files.too-large-length`, `files.external-after-cancel` (have their final value, can go into line 7) and `files.variable-contents`, whose value `not-used` is only built in line 8. Proposals: (a) build line 8 before line 7; (b) `variable-contents` enters `SELDOM_NEEDED` and is asked with `FILE_RULES`. I would take (a) with the three others in line 7: no new rule, only the order of two commits.
- 2026-12-30 16:15 runtime-engineer: ONE COMMAND FOR TOMORROW: `~/.cobaltite/scratch-moved/T0614/tomorrow.sh tests` (workspace check, all tests of rules, runtime, ir, semantics, interp, java, llvm, the tables call, file, control, arithmetic and strings, compile, java_names, three_ways, then ten controls, each of which has to be red; logs go to selfcheck/T0614-logs/tests.log and code-controls.log). It sends the uncommitted rows with it. When it is green: commit them, then `tomorrow.sh precheck`, then `gate.py submit T0614 code`.
- 2026-12-30 16:00 runtime-engineer: found on the way, for the PM: (1) GnuCOBOL: cobc 3.2 keeps the minus sign of a zero whenever digits in front are cut (MOVE from COMP-3, BINARY and literals, COMPUTE, SUBTRACT); ours drops it but in a MOVE from DISPLAY to DISPLAY, and Java drops it there too (HIT-035d). So `run.sign-of-zero` of GC has the evidence `open`, not `measured` as the design has it. (2) A rule file with `binary-byte-order = "big-endian"` for HITACHI runs BINARY-LONG and the like with the lowest byte first without a word; H 824 names only BINARY, COMP and COMP-4: a gap of the design, 4.2. (3) A program of Micro Focus cannot call one of another dialect (calls.rs, system_area), and compile refuses the two together: HIT-036 has the direction IBM calls Micro Focus and comes back, compiled `no`. (4) Java refuses DISPLAY of an item with a sign where URR070 is accepted: HIT-049 and 057 have java `no`. (5) The new keys are not in RUN_RULES of src/probe.rs, which section 3 names: that list is of rules which a program of the probe finds.
- 2026-12-30 17:09 runtime-engineer: the 11 points of code review 1 are written (code, rows HIT-172 to 194, design, guide in 3 languages, self-check with P25 to P27, matrix, 15 controls), all UNCOMMITTED in the worktree (30 files) until the pool has run them. Local: rules 27 test binaries ok, docs ok, check of ir and cli without a warning, `gate.py proof` whole. Not run: every new Hitachi program and test. Tomorrow: `tomorrow.sh tests`, commit, `tomorrow.sh precheck`, `gate.py submit T0614 code`.
- 2026-12-30 17:36 runtime-engineer: the 6 points of code review 2 are written, all still UNCOMMITTED (32 files; the whole diff: `~/.cobaltite/scratch-moved/T0614/code-2.patch`). (b) also for the two other keys: `Rules::without_words`; `depends_on_sign_of_zero`, `gets_bytes`, `filled` are out. Local: rules 27 test binaries ok, docs ok, check of ir and cli without a warning, controls 12 to 15 red (selfcheck/T0614-logs/rules-controls.log), proof whole. New rows HIT-195 to 199. HIT-199: a defect of Java which main has too (found.md). Next, after the review: `tomorrow.sh tests`, commit, `tomorrow.sh precheck`, `gate.py submit T0614 code`.
- 2026-12-30 17:43 runtime-engineer: code review 3 done: `are_of_users` is out, `common` and FUJITSU are in the test, the guide and semantic-rules.md. Local: rules and docs ok, controls 12 to 14 red, proof whole. `code-2.patch`, `controls.patch` and `tomorrow.sh` are renewed. READY for `tomorrow.sh tests`; uncommitted until it is green.
- 2026-12-30 22:57 runtime-engineer: took over after the pause; the full test of batch 302 had two reds of this task: (1) `every_rule_of_micro_focus_is_tested` had no test for the three keys added to MF-run.toml (binary-byte-order, sign-of-zero, stop-with-text) — OTHERS entries added (micro_focus.rs `binary_with_bytes`, hitachi_cases HIT-035a, 185a, 185d and HIT-068); (2) HIT-196b: `Run::for_programs` returned every key without a value in its error, so in Hitachi the fatal `sign-of-zero` was buried among rules of SELDOM_NEEDED and POINTS and the message named run.arithmetic, run.comp-5 and 41 others — the error now names the rules of step 3 of design/rules-as-data.md alone (neither a point nor SELDOM_NEEDED), which also shortens the whole-program message of Fujitsu (37 of 85), GC+COBOL85 and GC+GCOS; design/rules-as-data.md, tests in files.rs updated. Local: cobaltite-rules tests green, docs tests green, check of rules and interp without warning, guard simulated (89 keys). Next: commit, precheck on the pool.
- 2026-12-30 23:26 runtime-engineer: df449f273 on t0614-hitachi-run (corrections of code reviews 1 to 3 and both reds; Changed-results lines for HITACHI, HITACHI64, FUJITSU, FUJITSU64 and RM). Precheck on the pool against c7a885a17: ok 380 s — check, clippy, rules 45, results 49807 programs (641 told), tests (hitachi_cases 8 passed, micro_focus_probes and micro_focus_prototypes and interp lib 48 passed, rules 211, runtime 287, semantics 44, ir 23, java 10, llvm 2). Logs copied to selfcheck/T0614-logs/precheck.log and tests.log. State review; progress 95 (all rows of the task pass, design lines 7 to 13 are T1251).
