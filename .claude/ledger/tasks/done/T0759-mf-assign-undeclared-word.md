---
id: T0759
title: Micro Focus - ASSIGN TO an undeclared word without ASSIGN"EXTERNAL" is a data item that the program sets, but run opens a file of the name of the word
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
actual_min: 70
progress: 100
depends: [T0754]
commits: [354560858]
updated: 2026-12-27
claims:
  - crates/cobaltite-semantics/src/{assigned,build}.rs
  - crates/cobaltite-ir/src/files.rs
  - crates/cobaltite-rules/rules/MF-run.toml
  - crates/cobaltite-interp/tests/mf_assign_printer.rs
  - crates/cobaltite-java/tests/micro_focus.rs
  - apps/cobaltite-cli/tests/compile/assign-undeclared-mf.*
  - crates/cobaltite-semantics/{src/lib.rs,tests/options.rs}
  - crates/cobaltite-rules/{src/lib.rs,unspecified/files.toml,tests/unspecified_files.rs}
  - crates/cobaltite-java/src/Unspecified.java
  - crates/cobaltite-lint/src/lib.rs
  - apps/cobaltite-cli/tests/{graph,unspecified}.rs
  - docs/{,zh/,ja/}dialects/compatibility/{README,execution,option-effects}.md
  - docs/{,zh/,ja/}{unspecified-behaviour,evidence/README,using/lint,ai/graph-export/README}.md
  - docs/{,zh/,ja/}using/input/README.md
  - docs/unspecified-inventory.tsv
---

## Brief

Found by the reviewer of T0754, by reading: `crates/cobaltite-ir/src/files.rs` 626-628 opens the word itself. HRLHLHPDF209: an undeclared data-name-1 is declared implicitly as alphanumeric; BKFHFHNAMES005: PIC X(255), set before OPEN; `MF-run.toml` 284 says the same. First settle by the manuals, per version: the default of ASSIGN, what happens when the item was never set, which versions declare it implicitly, a PRINTER word. Then run, compiled and Java alike, with tests. T0755 changes ASSIGN too (worktree koopa-rs-t0721-printer-unix).

## Time

- 2026-12-26 20:24 → 2026-12-26 20:33 runtime-engineer (5 min; one session with T0754, split in half)
- 2026-12-26 20:42 → 2026-12-26 21:02 runtime-engineer (17 min; one session with T0754)
- 2026-12-26 21:06 → 2026-12-26 21:19 runtime-engineer (14 min)
- 2026-12-27 00:31 → 2026-12-27 00:35 runtime-engineer (6 min with the start on 2026-12-26 21:21, which was stopped)
- 2026-12-27 00:45 → 2026-12-27 01:19 runtime-engineer (28 min; one session with T0754)

## Log

- 2026-12-26 20:24 pm: created from the report of T0754.
- 2026-12-26 20:33 runtime-engineer: settled by the manuals, no contradiction; code, tests and docs written, not compiled. Progress 70%: first compile and run are left.
- 2026-12-26 21:02 runtime-engineer: rework after RETURN written (UFI027, PRT004), not compiled. The pages of HRCDRHCDIR1D disagree by version; the first Result said otherwise and is replaced. Blocked: needs EC2.
- 2026-12-26 21:19 runtime-engineer: the four points of the second RETURN written (advice, user guide, UFI032, order), not compiled. Blocked: needs EC2.
- 2026-12-27 00:35 runtime-engineer: last fixes written, not compiled: the message keeps PRINTER (the literal in place of the word), EXTERNAL by version in the guide and execution.md, and a test which runs the guide. Writing it showed that three examples could not have worked: cobaltite.toml needs `--project .`, and MF:9 and 6.0 need `--rules MF` for run; the guide has both now. Blocked: needs EC2.
- 2026-12-27 01:19 runtime-engineer: tested on EC2, committed 354560858; box folder deleted.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Commit 354560858 on t0730-combined-settings, with the rework of T0754; the patches are older than it. Tests on EC2 before the commit: cargo check --locked --workspace --tests without warnings. Related tests (java, interp, compile, graph, settings, unspecified, two_runs, project, lint, rules, semantics, ir): 2343 passed, 2 failed. One was a graph row, fixed after that run in `is_item` (assigned.rs); then cli graph/unspecified/project/settings, semantics, graph, lint and interp mf_assign_printer: 440 passed, 0 failed, and the guide test ok. The other is dialect_questions, only for cobaltite-semantics/src/lib.rs lines of the base commit, which main no longer has. After that last fix java, compile and the rest of interp did not run again. Not run: golden, NIST, Oracle, whole workspace.

Changed after the review:
- A word which is the name of a file (`SELECT F ASSIGN TO F`) is no item for the graph either; it names the file F, as the run does.
- Unspecified.java is generated; it also gains the rows UCA030 to UCA037, which the base commit lacked and main has.
- The version questions are methods of `Rules` (assigned_item_picture, knows_assigned_item_size, assigned_word_is_file); same behaviour.
- Two tests corrected: Java uses LENGTH OF in place of FUNCTION LENGTH (DISPLAY of a numeric function is refused); interp uses dd_LISTING in place of COBDATA.

Open, not changed: with COBDATA set, an item never set gives the folder of COBDATA with an empty name, so OPEN ends with status 37 and not with the refusal "its name is only spaces" (with_cobdata in crates/cobaltite-runtime/src/files.rs; Java not checked).

What holds:
- The word is anywhere else in the program (statement, SOURCE of a report, DYNAMIC in another SELECT): an implicit item, every version. Not set before OPEN: UFI010, as before for DYNAMIC.
- The word is only in ASSIGN: 2.3U1, 2.3U2 (also level 18) and 6.0 open the file of the word, with the remark PRT004 (lint.portability.assigned-word). All other versions: UFI027, refused before anything runs; `unguaranteed` opens the file of the word with the warning of the point.
- `MF:21` stands for 7.0 in releases/MF.toml, so it is UFI027, not 6.0.
- SD of SORT: never refused, the word opens nothing.
- Graph: the file of the word in 2.3U1/2.3U2/6.0 and where [unspecified] accepts UFI027 (the policy reaches the graph with the rules, and is in the key of a unit); else unknown.
- Size: PIC X(65) at level 10 (COBOL 3.2, Object COBOL 4.1), also with DYNAMIC. Levels 1 to 9: the point UFI032 (unspecified.files.assigned-item-size), refused before anything runs, asked only where the item is used; `unguaranteed` takes X(65). The manual of level 1 (LEVEL II COBOL, 09-01991-08, pp. 5-11, 7-13) defines the item implicitly, without a size.
- Advice (UFI027, PRT004, docs): the literal `ASSIGN TO "OUT-FILE"` (the same file), or declare and MOVE. EXTERNAL and ASSIGN"EXTERNAL" only in the docs, with their difference (after the last hyphen, upper case; declared items of other SELECTs).
- User guide: section ASSIGN of docs/using/input/README.md (en, zh, ja).

PRT004 is shown by `check` and `lint`, not by `run`: `run` prints no remark, as for PRT002 and PRT003.

**Stops programs which run on main today**: ASSIGN TO WORD, WORD nowhere else, no ASSIGN"EXTERNAL", in a version other than 2.3U1, 2.3U2 and 6.0 (UFI027); and an undeclared word, also after DYNAMIC, at levels 1 to 9 (UFI032). The mainframe dialects of Micro Focus set ASSIGN"EXTERNAL" and are not touched.

Evidence: docs/evidence/README.md#mf-assign-undeclared-word (table by version, web search in en, ja, zh). DuckDuckGo showed an image challenge.

To run on EC2, in the worktree with both patches:
1. `cargo check --locked --workspace --tests` (0 warnings)
2. `cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test settings --test compile --test unspecified --test two_runs --test project --test lint --test rules`
3. `cargo test --locked --no-fail-fast -p cobaltite-interp`
4. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test unspecified --test files_and_calls --test keyed_and_sorted`
5. `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-lint -p cobaltite-graph -p cobaltite-rules` (with manual_pages and the registry tests)

Unspecified.java has the three rows each of UFI027 and UFI032 by hand; if its test differs, COBALTITE_WRITE_UNSPECIFIED=1 writes them.

New tests, to be seen by name:
- interp mf_assign_printer: `an_undeclared_word_is_an_item_which_the_program_sets_…`, `the_size_of_the_item_by_version_…`, `the_size_of_the_item_before_level_10_is_ufi032_…`, `what_to_write_for_a_word_with_a_hyphen_…`, `a_word_which_only_assign_has_is_ufi027_…`, `a_word_which_only_assign_has_is_the_file_in_2_3_u1_2_3_u2_and_6_0_…`, `what_makes_an_undeclared_word_an_item_…` (REPORT, nested, GLOBAL), `the_word_of_a_sort_file_is_not_refused_…`, `an_undeclared_word_which_is_not_set_names_no_file_…`, `words_which_are_no_item_…`
- semantics options: `a_word_which_only_assign_has_is_prt004_…`; rules unspecified_files: `assigned_word_point_…`, `assigned_item_size_point_…`
- java micro_focus: `an_undeclared_word_of_assign_is_an_item_…`, `a_word_which_only_assign_has_ufi027_…`, `the_size_of_the_item_of_assign_before_level_10_ufi032_…`
- cli unspecified: `a_word_which_only_assign_has_ufi027_with_copy_…`, `examples_of_the_guide_on_assign_…` (reads the guide in the three languages); graph: 11 new rows; compile case assign-undeclared-mf

Merge notes:
- UFI025 (T0667) and UFI026 (T0755): union in `POINTS`, files.toml, Unspecified.java, the table and list of unspecified-behaviour.md, the inventory; the totals there (411 points, UFI 12, 657 rows) count UFI027 and UFI032 only.
- docs/using/input/README.md (en, zh, ja): T0755 and T0762 insert the same section "## ASSIGN" at the same place with the same first sentence: keep one heading and sentence, and all the "###" parts.
- T0762 and T0755 change `assigned`/`assigned_name` in cobaltite-ir/src/files.rs: see the merge note of T0754. The block of `only_assigned` stays before the lookup of the item.

## Notes for others

- T0762: the guide command `cobaltite run --dialect MF:SX4.0SP2 --unspecified UFI029=unguaranteed PROG.cbl` is refused as it stands: the storage rules of that version are not known, so it needs `--rules MF` (rules = ["MF"] in cobaltite.toml), and the toml example needs `--project .`. By reading (STORAGE_CHECKED in cobaltite-rules/src/lib.rs, Reader::new in cobaltite-cli/src/run.rs).

- T0755: two of its test rows expect a file LISTING for an undeclared word (`"LISTING W"` and `"PRINTER LISTING N OF G"`), and so does `"PRINTER LISTING SPOOLED W"` of 3a48bace3: with this task they have to set LISTING first (`sets_listing`).
- `run.files.assigned-name` of MF is still "assumed" in MF-run.toml (URR036), though the pages settle it.
- 2026-12-26 20:33 pm: patch in review; tests in the next round.
- 2026-12-26 20:42 pm: RETURN. HRCDRHCDIR1D differs by version. Decision: a word used elsewhere is an item; a word only in ASSIGN is the file name in 2.3 U1, 2.3 U2 and 6.0 (their page, with a warning), a registered point UFI027 elsewhere.
- 2026-12-26 21:03 pm: second review started.

### Review

- 2026-12-26 21:05 reviewer: **RETURN** (T0759.patch, second round, by reading; not compiled, not run). The rule by version, UFI027 at its place (refuse, measured, unguaranteed; run, java, compile) and the evidence table are right.
  1. Wrong advice in UFI027 (cobaltite-ir/src/files.rs), PRT004 (semantics/src/assigned.rs), docs/using/lint.md and execution.md ("To name the file by the word in every version"), three languages. EXTERNAL and ASSIGN"EXTERNAL" take what follows the last hyphen, in upper case: `ASSIGN TO OUT-FILE` opens `OUT-FILE` on main and in 2.3 U2, but `EXTERNAL OUT-FILE` opens `FILE`; `dataf` becomes `DATAF`. ASSIGN"EXTERNAL" also turns declared items of other SELECTs into external names. Same file as today: a literal, `ASSIGN TO "OUT-FILE"`. Tell it first; EXTERNAL only with that difference. Test it with a hyphen.
  2. The user guide is missing: docs/using (en, zh, ja) has only the row of PRT004, nothing on UFI027. Needed: who is affected, the message, what to set (literal, EXTERNAL / ASSIGN"EXTERNAL", declare and MOVE, `UFI027 = "unguaranteed"`), with an example to copy. The message itself names neither the literal nor declaring the item.
  3. X(65) for levels 1 to 9 is not harmless: a name over 65 characters is cut without a word and another file is opened, and LENGTH OF differs; test row MF:9 pins it without a page. Pipes and one-path refuse or register at these levels. Refuse there, or register a point.
  4. Minor: in unspecified-behaviour.md (en, ja; check zh) UFI027 stands before the indented "Tests:" line of UFI016 to UFI018, which now reads as its own. Put it after that line. compatibility/README.md: PRT004 comes from `check` and `lint`, not from a run.
  - PRT004 not in `run`: enough. No remark is printed by `run` (PRT002, PRT003 the same), and the file is the one that main opens.
- 2026-12-26 21:06 pm: second review RETURN, four points sent; UFI032 reserved for the size at levels 1 to 9.
- 2026-12-26 21:19 pm: third review started; join the ASSIGN section with T0755/T0762 at the merge.
- 2026-12-26 21:20 reviewer: **RETURN, two texts only** (third round, by reading; not compiled, not run). The four points are done: literal first, user guide, UFI032 (refuse, measured, unguaranteed at its place; interp and Java), order of the "Tests" line. No new review needed once these are fixed:
  1. UFI027 after PRINTER: for `ASSIGN TO PRINTER LISTING` the message says "as in ASSIGN TO "LISTING"". Written so, PRINTER is lost and the file is no longer printer sequential: other bytes than today. Name the literal alone (write "LISTING" in place of LISTING) or keep PRINTER in the text; the test row PRINTER LISTING pins the wrong text. The guide should say that PRINTER stays.
  2. Guide, table and sentence on EXTERNAL (en, zh, ja): `EXTERNAL OUT-FILE` opens `FILE` not in COBOL 3.2, Object COBOL 4.1 and level 10: the lowering passes the whole word, and Object COBOL 4.1 refuses one with a hyphen which nothing maps (object_cobol_mapped). Say from which version the table holds.
  - Same file as today: yes for the literal without PRINTER (same operand, same mapping, case kept).
  - Guide examples without a test that runs them: the two `cobaltite.toml` blocks with `run` (UFI027 is tested in a project only for the graph, UFI032 not at all), `dialect = "MF:2.3U2"` in cobaltite.toml, the command line with `MF:9` and UFI032. The COBOL fragments and the table are repeated by hand in `what_to_write_for_a_word_with_a_hyphen_…`, not read from the guide.
- 2026-12-26 21:21 pm: two texts and guide tests to add; then waits for the EC2 round without a new review.
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: resumed.
- 2026-12-27 00:35 pm: complete; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
- 2026-12-27 01:20 pm: committed; short look at what changed; merge started.
- 2026-12-27 01:21 reviewer: 354560858 **PASS** (difference to T0754.patch + T0759.patch, by reading; not compiled, not run by me).
  - `is_item`: a word which resolves to a file is no item, as in the lowering (`assigned_item` looks at items only). `SELECT F ASSIGN TO F` gives F; the name of another file stays unknown for Micro Focus, which run refuses. Also for GnuCOBOL the graph now names the file there (it was unknown before), as run opens the word: no graph row for this, nor for the name of another file.
  - The methods of `Rules` (assigned_item_picture, knows_assigned_item_size, assigned_word_is_file) decide as the code before.
  - The two corrected tests keep their point: the empty name with dd_LISTING set makes no file; LENGTH OF in place of FUNCTION LENGTH.
  - Both texts are right (literal in place of the word, PRINTER stays; EXTERNAL by version, en, zh, ja). The guide test reads the examples, table and messages from the three pages and runs them.
  - Merge: the regenerated Unspecified.java also adds UCA030 to UCA037, which main has already: check that no row is there twice.
- 2026-12-27 01:21 pm: PASS; two graph rows (ASSIGN TO F in GnuCOBOL, name of another file) can follow with T0779.
