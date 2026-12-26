---
id: T0754
title: Graph - the file name of ASSIGN TO EXTERNAL word is not known, so programs that share a file are not joined
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 39
progress: 100
depends: [T0730]
commits: [354560858]
updated: 2026-12-27
claims:
  - crates/cobaltite-semantics/src/assigned.rs
  - crates/cobaltite-graph/src
  - crates/cobaltite-ir/src/{files,syntax}.rs
  - crates/cobaltite-rules/src/lib.rs
  - crates/cobaltite-runtime/src/files.rs
  - apps/cobaltite-cli/{src/main.rs,tests}
  - docs/{,zh/,ja/}ai/graph-export
---

## Brief

Defect found by T0730: ASSIGN TO EXTERNAL DATAF, or ASSIGN TO DATAF with ASSIGN"EXTERNAL", gives `"unknown":["assign"]` and no ASSIGNED_TO edge; by HRCDRHCDIR1D and HRLHLHPDF209 the word is the external name, and run, compile and Java use it. Cause: `assign_of` in `crates/cobaltite-graph/src/data.rs` 221. Use the rule of the lowering, not a second one, and check the other forms of ASSIGN against it (DYNAMIC, PRINTER, a literal, several names, the other dialects). Add the assertion of T0730's Notes for others. The indexer reads this graph: say in the docs of the export what changes.

## Time

- 2026-12-26 19:55 → 2026-12-26 20:21 runtime-engineer (26 min)
- 2026-12-26 20:24 → 2026-12-26 20:33 runtime-engineer (4 min; one session with T0759, split in half)
- 2026-12-26 20:42 → 2026-12-26 21:02 runtime-engineer (3 min; one session with T0759)
- 2026-12-27 00:45 → 2026-12-27 01:19 runtime-engineer (6 min; one session with T0759)

## Log

- 2026-12-26 19:55 pm: created from the report of T0730.
- 2026-12-26 20:21 runtime-engineer: written, run on EC2 and committed 190f81ac9; box left, its folder deleted. The first run found that GnuCOBOL makes a data item of an undeclared word, so the docs and the test say unknown there.
- 2026-12-26 21:02 runtime-engineer: option-effects.md corrected in three languages; a qualifier after a plain name is an item. Patch written again, not compiled. Blocked: needs EC2.
- 2026-12-27 01:19 runtime-engineer: tested and committed with T0759 in 354560858 (one commit: this part alone would need its own fixes and run). Changed after the review: for `SELECT F ASSIGN TO F` the graph names the file F, as the run opens it. Tests on EC2 before the commit: cargo check --locked --workspace --tests without warnings. Related tests (java, interp, compile, graph, settings, unspecified, two_runs, project, lint, rules, semantics, ir): 2343 passed, 2 failed. One was a graph row, fixed after that run in `is_item` (assigned.rs); then cli graph/unspecified/project/settings, semantics, graph, lint and interp mf_assign_printer: 440 passed, 0 failed, and the guide test ok. The other is dialect_questions, only for cobaltite-semantics/src/lib.rs lines of the base commit, which main no longer has. After that last fix java, compile and the rest of interp did not run again. Not run: golden, NIST, Oracle, whole workspace.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Branch t0730-combined-settings: 190f81ac9 (T0754), on d8d402812 (the two citations of T0730's review) and 7eb4b9942.

- One rule, `cobaltite_semantics::assigned` (`Program::assigned_to`, `Program::file_name`): the lowering and the graph both use it.
- The graph: a literal as written; the external name (after EXTERNAL, with ASSIGN"EXTERNAL", for IBM) is what follows the last hyphen, in upper case; a word which is no item as written (Micro Focus without ASSIGN"EXTERNAL"); PRINTER before a name ignored. `unknown` `assign`: an item, DYNAMIC, PRINTER alone, several names, an undeclared word of GnuCOBOL (it makes an item of it).
- The SD of a work file has neither ASSIGNED_TO nor `unknown`.
- Format 18. A base layer of format 17 is refused: the indexer has to build a new base.
- The `--project is only for` message names `test`.

Tests (EC2): cli graph 65/65 (2 ignored), with `files_assigned_to_words_hrlhlhpdf209_hrcdrhcdir1d`; project 6/6, with `project_option_names_its_commands`; settings 8/8, with the assertion of T0730; compile 24/24; graph lib 37/37; semantics lib 23/23 (all its suites passed on an earlier state); interp gnucobol 79, micro_focus 191 (4 ignored), dbcs 56, dialects 14, programs 86; java files_and_calls 23, keyed_and_sorted 16, micro_focus 101; manual_pages 3/3, docs_contents 3/3; check --workspace --tests 0 warnings. Interp, compile and java ran before the last edits, which were only to tests and docs. Not run: golden full, NIST, the Oracle test of the settings.
- 2026-12-26 20:21 pm: review started (190f81ac9). For the merge of batch 283: T0746 changes the same --project message in main.rs; T0755 touches ASSIGN too.
- 2026-12-26 20:24 pm: review RETURN: for Micro Focus without ASSIGN"EXTERNAL" an undeclared word (assigned.rs:107) is given as a certain file name; two programs are joined falsely. HRLHLHPDF209, BKFHFHNAMES005: a data item. It has to be unknown. Also: several names in one ASSIGN have no row in the test; the Status line of graph-export/README.md (three languages) gives history.
- 2026-12-26 20:24 pm: also here: several names in one ASSIGN, the first counts in the graph (from T0755; assign_of in cobaltite-graph/src/data.rs).
- 2026-12-26 20:33 runtime-engineer: fixed after the return, not compiled: patch C:/Users/lhttjdr/.cobaltite/patches/T0754.patch on 190f81ac9 (also uncommitted in the worktree, with T0759). Needs EC2.

### After the return (replaces the lines above on words and several names)

- Micro Focus: an undeclared word without ASSIGN"EXTERNAL" is `unknown`, also after PRINTER (HRLHLHPDF209, BKFHFHNAMES005). Only the file-name of the SELECT itself is a name (HRCDRHCDIR1E: `select filename-1 assign to printer filename-1`).
- Of several names of Micro Focus the first counts; a qualified name is an item. The rule is shared, so run in this branch takes the first name too; `several_names_after_printer_are_refused` became `the_first_of_several_names_after_printer_counts_hrlhlhpdf209`, the name it has in 3a48bace3.
- 15 new rows in the graph test; the Status line says only what holds.

Merge with 3a48bace3 (T0721) and T0755:
- `Lowerer::assigned` stays a match on `Program::assigned_to`; drop `self.printer`, `nodes(&to).first()` and `only(&to)` of T0755, whose first-name rule is in `assigned_to`.
- `assigned_to_printer` keeps only the case without a name; its arm for a qualifier moves into `AssignedTo::Qualified(name, qualifier)`, with `name_in_item`.
- `dynamic_items` of build.rs: take the version of T0759 (it takes the first name).
- mf_assign_printer.rs: take `the_first_of_several_names_after_printer_counts…` of T0755. option-effects.md: both sides say now that the first of several names counts; take one line.
- 2026-12-26 20:33 pm: patch in review; tests in the next round.
- 2026-12-26 20:42 pm: code PASS, one docs line to correct in three languages.

Merge note for T0762 (its grammar gives `ASSIGN TO N OF G` a `qualifier` node after the name):
- `assigned_to` in cobaltite-semantics/src/assigned.rs takes a name with a qualifier as `AssignedTo::Qualified`, plain, after DYNAMIC and after PRINTER; after EXTERNAL it is `Other`. The graph says unknown for both. It holds with and without that grammar.
- Without it the clause with a plain qualified name does not parse, so that row of the graph test comes with T0762: add `("mf", "", "N OF G", None)` and `("mf", "", "DYNAMIC N OF G", None)` to `files_assigned_to_words_…`.
- In cobaltite-ir/src/files.rs `AssignedTo::Qualified` is refused; T0762's `assigned_qualified` takes its place, and its error for EXTERNAL goes to the arm of `Other` or a variant of its own.
- T0762 ignores every device before a name (DISK, KEYBOARD, DISPLAY, also after EXTERNAL and DYNAMIC); `assigned_to` knows PRINTER only. Its `assigned_device` has to move into `assigned_to`, so that run and graph keep one rule.

### Review

- 2026-12-26 21:05 reviewer: **PASS** (T0754.patch, by reading; not compiled, not run). The three lines of option-effects.md (en, zh, ja) say that the first name counts. A name with a qualifier is `AssignedTo::Qualified`: plain, after DYNAMIC and after PRINTER; `Other` after EXTERNAL; refused by the lowering, unknown in the graph. Untested until T0762's grammar gives the node (the author's merge note has the rows): they must come with that merge.
- 2026-12-26 21:06 pm: second review PASS; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
- 2026-12-27 01:20 pm: committed; short look at what changed; merge started.
- 2026-12-27 01:21 pm: PASS; two graph rows (ASSIGN TO F in GnuCOBOL, name of another file) can follow with T0779.
