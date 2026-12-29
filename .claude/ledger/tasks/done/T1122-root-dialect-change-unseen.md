---
id: T1122
title: Root 3: a change for one dialect or way changes others unseen; three_ways records a hash of each run result, precheck names every program that changed
short: 根源：改一个方言影响了别的却没发现
state: merged
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1122-run-hashes
branch: t1122-run-hashes
depends: [T1115]
claims: []
progress: 100
batch: 295
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 3. A baseline file of hashes per program and dialect; precheck lists the changed programs; each is told in the guide or explained. Test of its own.

## Log

- A test of its own, results_of_run, runs all programs only with `run` (cheap: no clang, no Java), so precheck compares all of them, not a selection. A changed result must be told by a commit line `Changed-results:`.
- 13:50 runtime-engineer: second commit 2c0303c23: one program (pipe `lp`) is not the same each time, marked `varies` in results.tsv. The step `results` ran end to end with T0993: failed with 27 changes not told, ok when told.
- 2026-12-29 14:05 review 1 answered, ef52c13c6 on 2c0303c23: points 1 to 7, notes a, b, c, d. 1: `list_checks` (text and results); a batch marks its commit `Results-of-batch: <n>`. 2: listed programs left out are changes; counts by reason and dialect. 3: whole names; commit shown, programs below a dialect and below names of earlier commits. 4: only `varies - - - <why>` by hand; late or endless programs run once more. 5: reason asked of base..HEAD only. 6: design/three-ways.md section 5, "The batch". 7: tests in results.rs, ways.rs, precheck_test.py (32), rows TWC-033 to 040. Checked on a machine: 34,620 programs, 0 changed, new list equal to the old; with T0993 on top 26 told, a list of its own refused.
- 2026-12-29 14:10 review 2 answered, 730d26db3 on 0f878ccb8 (branch of T0993): points 1 to 5. `varies` by hand: told by `Changed-results: <key>: <why>` or fails, always shown. A batch: `precheck.py text|results <base> --batch`, `precheck.sh --batch`. Old branches: `precheck.py results <base> --old-branches`. precheck_test.py 36 passed here; design_cases not run (needs cargo).
- For the PM, pool-lane.sh, after `wait` in lane_debug: `cp $HOME/t/tmp/run-results.tsv $D/ 2>/dev/null`. pool-merge.sh, after the NIST checks: `cat "$L"/m*/raw/three_ways-*.log 2>/dev/null | (cd "$W" && python3 tools/dev/precheck.py results "${POOL_BASE:-main}") > "$L/results.told" || no "results of run not told (see results.told)"`. The worktree has to be committed, as the messages are read from HEAD.

## Time
- 2026-12-29 14:05 → 2026-12-29 14:10 runtime-engineer (review 2)
- 2026-12-29 13:52 → 2026-12-29 14:05 runtime-engineer (review 1)

- 2026-12-29 12:35 → 13:25 runtime-engineer (T0993 beside it while the pool was full)

## Result

Commit 12d8435fb in t1122-run-hashes, on 42d812b12 (T1115, on main).

- Test `results_of_run` (apps/cobaltite-cli/tests/three_ways.rs): all programs of the tests, case tables and generated ones only with `run`, 34,620 in about 95 s. Compared with three_ways/results.tsv (855 KB); each changed one is printed with what changed.
- So precheck compares all programs, not a selection, where code changed (step `results`). It fails unless a commit since the last change of the list has `Changed-results: <dialect, file or file::test>, ...: <why, or the page of the guide>`.
- The clock stands at 2024-12-25 and folders are taken out of the messages. Three machines (two kinds of processor): the first list had 367 refusals with a folder in the message; the corrected list gave 0 changes on another machine.
- After each full test of a batch: copy `~/t/tmp/run-results.tsv` from the machine over three_ways/results.tsv and commit it. pool-lane.sh has to copy it to ~/pm (not done: outside the repository).

## Notes for others

## Review 1 (RETURN)

T1122 (12d8435fb, 2c0303c23): **RETURN**. By reading, plus `precheck.py`'s functions and a merge order tried in a scratch repository. The idea and the hash are sound: status, output, messages, warnings and files are in it; folders, clock and thread are out. 1 to 4 let a change pass unseen.
1. **A branch that commits a new `results.tsv` silences itself.** `tools/dev/precheck.py:657` takes the last commit of the list in HEAD, so its own changes are "in the list" and nobody has to tell them. "A branch does not touch it" is only a sentence in the design. `precheck.py text` must fail when the diff has that file, except for the batch.
2. **A program that no longer runs is not told.** `three_ways.rs:620` drops `left_out`, and `ways.rs` (`settings`, `with_rules(..).ok()?`) leaves out a whole dialect when its rules fail to load. `results.rs:36` never looks at listed keys that did not run. Tell their number by dialect, and fail for a listed program that is still in the corpus and was left out.
3. **A told name covers later, unknown changes.** All messages since the list count (`:658`), so one merged `Changed-results: GC: …` lets every later GC change pass. `is_named` (`:592`) also takes any beginning: `c` fits all of `crates/`, `a.rs::one` fits `one_more`. Match whole parts; for a bare dialect, print the commit that told it and the programs it covers, not only a count (`:601` ff.).
4. **`varies` can arise by itself and stays for ever.** The full test writes it (`results.rs:47`), also when only the second run passes the 20 s wall limit on a loaded machine, or when a defect made the program unsteady. After that nothing of it is compared, status and files included. Keep the old line and tell it; let only a hand-made line stay; show how many vary. Today it is one (c3f305d8).
5. **One bad line blocks everybody.** "The reason is missing" (`:600`) is asked of all commits since the list, merged ones too, which cannot be corrected. Ask it only of base..HEAD.
6. **The batch itself is not judged.** The full test always passes and writes the new list, so a change that only the join of two branches causes goes into it unseen. `~/.cobaltite/ec2/pool-lane.sh` and `pool-merge.sh` do not have the step or the copy. Section 5 of `design/three-ways.md` must say that `precheck.py results` runs on the merged tree before the list is replaced.
7. **Tests:** none for `main`'s choice of commits (merge, old list) or for 1 to 5. The case table has no row for removed programs or for a list that varies.
**Answers:** a merge loses no message; a branch older than the list still counts after its merge (tried). Conflicts arise only if two sides commit the list: take either and make it anew.
**Notes (C/M/R/G/U, my estimate):** (a) 3/5/5/3/3: `is_code` (`:577`) runs the 95 s also for changes only in java, llvm, native, lint, graph, gui, lsp or vscode, which `run` does not use. (b) 3/2/3/2/2: an exported `COBALTITE_THREE_WAYS` makes the step compare a part and say ok; unset it at `precheck.sh:104`. (c) 2/2/2/2/2: the file hash has the length before the folder is taken out; a program that writes its folder becomes `varies`. (d) 5/4/6/3/8: no EXEC SQL, CICS or DL/I, so Pro*COBOL has no such guard; AGENTS.md says so, precheck's text does not.

## Review 2 (RETURN)

T1122 second look (ef52c13c6): **RETURN**, small: points 1-3 below. By reading, plus its `precheck.py` tried in a scratch git repository; nothing built.
Answered: my points 2, 3, 5, 6, notes a-d, and 4 as far as the test writing `varies` itself. A plain new list from a branch now fails. Point 7 is answered but for the cases below.
1. **A hand-made `varies` line still silences (confirmed).** `replaces_list` (tools/dev/precheck.py) lets `01<TAB>varies - - - x` pass. The program is then not compared, and precheck prints neither a failure nor a line; only the count "N vary by the list" rises. Fix: each `varies` line added since the base fails unless a commit of the branch tells it (key and reason shown). TWC-039 and `test_the_commits_and_the_list_in_a_repository` pin today's behaviour, so they change too.
2. **`Results-of-batch:` in a branch's own commit silences (confirmed).** `list_checks` looks for the text anywhere in the message, so even "no Results-of-batch: here" passed, with no output. Fix: accept it only as a whole line, in a commit that changes nothing but the list, and only when the batch's caller asks (an option); always print that commit.
3. **The advice "take it back: git checkout <base> -- results.tsv" breaks the check (confirmed).** The take-back commit then counts as the one that made the list, so `Changed-results:` lines of the branch before it are ignored and told changes fail as untold. Fix: skip list commits of the branch whose end state equals the base, or advise removing the commit. Needs a test.
4. **Batch 295: the commands choose the right commits, but section 5 of design/three-ways.md is wrong for it.** The list counts from 2c0303c23, `main` works as base, and crates/ and apps/ on main are unchanged since 42d812b12. But branches from before the check have no `Changed-results:` lines (of the unmerged local branches only t0993-294 has any), so their intended changes come out as untold. "A defect of the merge, or told in a further commit" does not cover that. Say: read `results.told` by program, assign each change to its task, tell it by file or test in one commit (not by a bare `MF`), then replace the list.
5. ~/.cobaltite/ec2/pool-merge.sh:171-175 has the step and pool-lane.sh the copy. `POOL_RESULTS=tell` (for old branches) also forgives "did not come to its end" and a list made by a branch; it should forgive only untold changes. If code is corrected after the full test, `results_of_run` must run again before the copy; section 5 does not say so.
For cases.md: "a check that a commit can switch off: try each exemption (marker, hand-written line, the tool's own advice) as a branch would use it."
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
