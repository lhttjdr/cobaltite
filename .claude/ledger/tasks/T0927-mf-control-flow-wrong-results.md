---
id: T0927
title: Micro Focus - recursive PERFORM, NOT in abbreviated conditions, SET TO TRUE with JUSTIFIED, class of a zero-length group, OLDNEXTSENTENCE in Java
short: MF 控制流错误结果
state: review
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0927-control-flow
branch: t0927-control-flow
depends: [T0899]
claims: []
size: M
estimate_h: 5
progress: 100
commits: [249525689, 623ff6eb7, 1a8f6cb8c, 8856ff4d4]
actual_min: 158
---

## Brief
Defects of the audit T0899, by number in its task file ("## Defects", with pages and programs); rows in design/cases/control-flow.tsv. Defects 1, 2 (also in EVALUATE WHEN), 3, 5 and 11. Not 4: two pages contradict each other ("Review 1" of T0899, point 1): rows unsettled, a registered point.
Every corrected row changes from `defect` to `ok` in run, compiled programs and Java, with neighbour rows. Micro Focus only, unless another dialect's manual says the same.

## Cases
design/cases/control-flow.tsv in the worktree, 179 rows: 147 to 179 are new. Expected results come from the pages; the old binary (before the change) gives another result in 026, 027, 038, 039, 056, 057, 059, 125, 126, 147, 148, 151 to 154, 157 to 164, 166 and 171.

## Time
- 2026-12-29 03:34 → 2026-12-29 06:11 runtime-engineer (158 min)
- 2026-12-29 02:36 → 03:04 runtime-engineer: 28 min (code, rows, tests and docs written; nothing built)

## Log
Uncommitted in the worktree, not built, not tested; copy in ~/.cobaltite/patches/batch292/t0927.
- 2 decided: `A NOT >= B OR C` is logical too (60Q has the rule for the whole condition; 60A speaks of one relation, same truth). New rule `run.abbreviated-not`: MF and IBM before-simple-operators, RM and GC (measured, PROBE64) before-any-operator.
- 1: new rule `run.performs-left`; MF a pure stack (HRLHLHPDFB01, HRLHLHDRMF01U919, error 154). Behaviour change: a PERFORM left by GO TO stays active also when it is executed again (rows 147, 148). TIMES within itself has its own count. Limit 10,000,000 with the text of error 154.
- 3: new rule `run.set-condition`: MF, IBM, RM as-value, GC as-move (measured, PROBE65).
- 4: UDT060, refused at run time where the group has the length 0. UDT061 for SET with the literal 0 and BLANK WHEN ZERO.
- 5: OLDNEXTSENTENCE by statement (`Program::old_next_sentences`), so `$SET` between statements works, which was refused; in run, compiled, Java and the flow analysis; also SEARCH WHEN.
- 11: Java, subscripted items of VARYING.
- Also: check took PIC 9(3) BLANK WHEN ZERO for numeric (HRLHLHPDF404), row 039.
- Review points 7 to 9 and 11 to 14 of T0899 are in the table and in control_cases.rs. 13 lacks a row for a binary value beyond its PICTURE, 14 is in the known limits.
To do on a machine: check, write hashes.tsv and Unspecified.java (env variables of their tests), control_cases, the new tests, then the marks of rows 039, 164, 176 and 177, which are assumed. Split into two commits.
- 2026-12-29 03:48 builds without warnings (merge of 247fa695b and the work, not committed on the branch). First tests: rules, semantics, ir and runtime pass but for 3 tests, corrected (scope from the registry in place of a question for the dialect; a line of PROBE64; an expectation of mine in flow.rs). Generated files written. User guide docs/using/control-flow.md in three languages with a test. Now on i-0df59ad9d056aa3b5.
- 2026-12-29 04:43 performs_left_w... ran 24 min: not endless but quadratic. The interpreter searched the whole stack at each PERFORM although it stays (`position(.. && !again)`, interp lib.rs); compiled programs did not. No longer searched: 1.95 s for 10,000,000. Rows CTL-178 (without end) and CTL-179 (left 299,999 times, valid) added. My output was not seen because `cut` buffered; logs are whole now.
- 2026-12-29 04:43 control_cases: 179 of 179 in run, compiled and Java. Found by it and corrected in Java: the subscript of VARYING T(I) was taken for a variable of the loop (CTL-111, did not compile); PERFORMs within themselves overflowed the stack of the main thread (CTL-149 at 4,999, 178, 179): such programs run in a thread with 512 MB (`Cobol.nesting`), a full one gives the text of error 154. UDT061 named the condition, not the item: corrected.
- 2026-12-29 04:43 Java micro_focus of 04:26: 135 passed, 2 failed (external_files_shared_in_two_ways, close_puts_changes_beside): the cause of T0875, whose fix is not in this base.
- 2026-12-29 05:22 Return, all 9 points. OLDNEXTSENTENCE in WHEN of SEARCH (CTL-169): the old `run` honoured it (the grammar gives WHEN … NEXT SENTENCE a nestedStatements, run of the old binary: `bc`); only Java ignored it, so the guide names Java only.
- 2026-12-29 05:22 Memory of `run`, 10,000,000 left PERFORMs (i-0cd464944c086fd77, merge of f98b97b22 with the KeptFrames form): 413 MB, with TIMES 640 MB; 6 and 9 s.
- 2026-12-29 05:22 Same tree: runtime, ir, rules, semantics, interp passed but for 2 (guide test: `$SET` in column 8, corrected; files.tsv of batch 292, corrected there); cli compile 36, unspecified 20, nist 5 passed (9 programs each for IBM, GC, ISO; no failure); control_cases: rows 013 and 177 now right in all three ways through batch 292, set to ok. Then merged batch 292 at 93385836b.

- 2026-12-29 06:11 8856ff4d4 (merge of batch 292 at bbe682b59): precheck ok; interp, ir, runtime, semantics and cli compile whole: 84 binaries, 2255 passed, 0 failed. Java whole suite not run again since the merge (before it 938 passed).

## Result
Defects 1, 2, 3, 5 and 11 are corrected in run, compiled programs and Java; 179 rows in design/cases/control-flow.tsv. All 9 points of review 1 are done in 8856ff4d4 (merge commit; compare with bbe682b59).
- Point 3: `run` and compiled programs honoured OLDNEXTSENTENCE in WHEN of SEARCH; only Java did not (Log 05:22).
- Point 4: `ways_are_followed_once` counts the work with 3,000 procedures.
- Point 8: 413 MB, with TIMES 640 MB, at 10,000,000 left PERFORMs.
Precheck of 8856ff4d4 against bbe682b59: ok (commit, text, check, clippy, rules, tests); control_cases 2, interp 301, rules 40 + 165, runtime 214, semantics 66, ir 5, java lib 6 passed, 0 failed.
Open: `performs-left` of GnuCOBOL is not what cobc 3.2 does (URR058); row 176 is a defect for T0928.

## Review 1 (RETURN)

T0927 review of 1a8f6cb8c against batch292: **RETURN**. The rules follow the pages; the guide leaves out changed results, and there is one compile-time cost to fix. By reading only, nothing was run. The task file has no Result and no precheck block, and its counts (control_cases 179/179, Java micro_focus 135 passed and 2 failed) name no commit.

**Confirmed (by reading)**
1. docs/using/control-flow.md:20-31 (+ zh, ja): no row for the opposite effect of `performs-left`, CTL-148. `O. PERFORM P … P. IF I = 1 GO TO O` (a retry): earlier, the second PERFORM P dropped the first and the end of O came back. Now control falls out of O into the next paragraph (`ppeox`). Row 2 tells only "goes on → goes back". Needs a row, old/new, remedy, tested example.
2. Same table: a program that leaves a PERFORM by GO TO 10,000,000 times (a long-running loop) ran before and now stops with the text of error 154. Only the message table (:39) has it, not as a program that used to run.
3. Same table, OLDNEXTSENTENCE row (:31): only "refused" for `$SET` between statements. Two silent changes are missing for the directive before the program: Java ignored it (CTL-076: `c`, now `bc`), and `WHEN … NEXT SENTENCE` of SEARCH ignored it in all three ways (CTL-169; batch292 searching.rs `found`).
4. crates/cobaltite-ir/src/sections.rs:115 `can_come_to`: each GO TO met scans all procedures again for every procedure from its target to the end, before `seen` is asked. That is GO TOs × procedures² for each `PERFORM … TIMES` in a procedure. My estimate, not measured: 2,000 paragraphs and 1,000 GO TOs give about 2·10⁹ steps per TIMES statement. Ask `seen` first and index paragraphs by section; add a test with a large program.
5. rules/GC-run.toml:51-53: the comment says `performs-left` is "Not what cobc 3.2 does", but GC.toml:148 `run = "measured"` gives it the evidence `measured`. It needs its own evidence entry. The wrong GC result itself predates this patch and needs a task.
6. IBM-run.toml:159 and RM-run.toml:209 add two rules executed with evidence `open`. docs/unspecified-inventory.tsv has no row for them, and docs/unspecified-behaviour.md (+ zh, ja) still says 14 accepted rules (:1352 and the Inventory section). Expected: 2 rows, 16, and a new total.
7. docs/zh and docs/ja/unspecified-behaviour.md, UDT060 and UDT061: the links `evidence/micro-focus.md#mf-class-of-empty-group` and `#mf-set-zero-with-blanks` are dead, as the zh/ja evidence copies lack these anchors. Use `../evidence/…`, as 13 other links there do.

**Doubts**
8. MOST_PERFORMS = 10,000,000 (runtime performs.rs:29): I estimate 0.5 to 1 GB in `run`, more with TIMES, whose saved counts stay too. In a small container memory may end before the message. Measure the peak.
9. The guide names only `>=`, `<=`, `<>`; `NOT EXCEEDS`, `EQUALS` and `UNEQUAL` changed too (CTL-162), as did `A NOT >= 5 OR 3` with its subject written (CTL-161), now always true. Add that form as an example.

**Checked, no finding**: NOT rule against HRLHLHPDF60Q and IBM 6.4 pp. 287-288; SET against HRLHLHPDF40R, IBM and RM 12; error 154 (emrunt) and 4.2.6 (prlimi) of Server Express 2.0. The interpreter keeps recursion and the limit without the stack search, and native has the same limit; TIMES counts are saved by depth. SORT keeps `again: false`, but a SORT left by GO TO is refused when executed again. UDT060 is tested at all three levels in `run`, UDT061 too; compiled and Java only at the default.
**Read**: all product code of the diff, rules, registry, new tests in interp and semantics, control_cases.rs, all table rows, design page, guide (en; zh and ja in part), evidence.
**Not read**: most programs of rows 001-146 and 172-177, hashes.tsv line by line, HRLHLHPDFB01, HRLHLHDRMF01U919 and HRLHLHPDFC03 themselves (I relied on the quotes), generated Java. Golden and NIST: no run is logged; `conditions.rs` changes for IBM too, so NIST belongs in the batch test.
**Proposed for cases.md**: "A changed rule that makes one program come back can make another stop coming back: list both directions in the guide."
