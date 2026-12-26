---
id: T0759
title: Micro Focus - ASSIGN TO an undeclared word without ASSIGN"EXTERNAL" is a data item that the program sets, but run opens a file of the name of the word
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
actual_min: 22
progress: 75
depends: [T0754]
updated: 2026-12-26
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
  - docs/unspecified-inventory.tsv
---

## Brief

Found by the reviewer of T0754, by reading: `crates/cobaltite-ir/src/files.rs` 626-628 opens the word itself. HRLHLHPDF209: an undeclared data-name-1 is declared implicitly as alphanumeric; BKFHFHNAMES005: PIC X(255), set before OPEN; `MF-run.toml` 284 says the same. First settle by the manuals, per version: the default of ASSIGN, what happens when the item was never set, which versions declare it implicitly, a PRINTER word. Then run, compiled and Java alike, with tests. T0755 changes ASSIGN too (worktree koopa-rs-t0721-printer-unix).

## Time

- 2026-12-26 20:24 → 2026-12-26 20:33 runtime-engineer (5 min; one session with T0754, split in half)
- 2026-12-26 20:42 → 2026-12-26 21:02 runtime-engineer (17 min; one session with T0754)

## Log

- 2026-12-26 20:24 pm: created from the report of T0754.
- 2026-12-26 20:33 runtime-engineer: settled by the manuals, no contradiction; code, tests and docs written, not compiled. Progress 70%: first compile and run are left.
- 2026-12-26 21:02 runtime-engineer: rework after RETURN written (UFI027, PRT004), not compiled. The pages of HRCDRHCDIR1D disagree by version; the first Result said otherwise and is replaced. Blocked: needs EC2.

## Result

Patch C:/Users/lhttjdr/.cobaltite/patches/T0759.patch, after T0754.patch, on 190f81ac9 (checked: both apply in that order and give the worktree). Not compiled, not run, not committed.

What holds:
- The word is anywhere else in the program (statement, SOURCE of a report, DYNAMIC in another SELECT): an implicit item, every version. Not set before OPEN: UFI010, as before for DYNAMIC.
- The word is only in ASSIGN: 2.3U1, 2.3U2 (also level 18) and 6.0 open the file of the word, with the remark PRT004 (lint.portability.assigned-word). All other versions: UFI027, refused before anything runs; `unguaranteed` opens the file of the word with the warning of the point.
- `MF:21` stands for 7.0 in releases/MF.toml, so it is UFI027, not 6.0.
- SD of SORT: never refused, the word opens nothing.
- Graph: the file of the word in 2.3U1/2.3U2/6.0 and where [unspecified] accepts UFI027 (the policy reaches the graph with the rules, and is in the key of a unit); else unknown.
- Size: PIC X(65) at level 10 (COBOL 3.2, Object COBOL 4.1), also with DYNAMIC. Levels 1 to 9: no page; X(65) taken as the oldest page has it, marked assumed in MF-run.toml.

PRT004 is shown by `check` and `lint`, not by `run`: `run` prints no remark, as for PRT002 and PRT003.

**Stops programs which run on main today**: ASSIGN TO WORD, WORD nowhere else, no ASSIGN"EXTERNAL", in a version other than 2.3U1, 2.3U2 and 6.0 (UFI027). The mainframe dialects of Micro Focus set ASSIGN"EXTERNAL" and are not touched.

Evidence: docs/evidence/README.md#mf-assign-undeclared-word (table by version, web search in en, ja, zh). DuckDuckGo showed an image challenge.

To run on EC2, in the worktree with both patches:
1. `cargo check --locked --workspace --tests` (0 warnings)
2. `cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test settings --test compile --test unspecified --test two_runs --test project --test lint --test rules`
3. `cargo test --locked --no-fail-fast -p cobaltite-interp`
4. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test unspecified --test files_and_calls --test keyed_and_sorted`
5. `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-lint -p cobaltite-graph -p cobaltite-rules` (with manual_pages and the registry tests)

Unspecified.java has the three rows of UFI027 by hand; if its test differs, COBALTITE_WRITE_UNSPECIFIED=1 writes them.

New tests, to be seen by name:
- interp mf_assign_printer: `an_undeclared_word_is_an_item_which_the_program_sets_…`, `the_size_of_the_item_by_version_…`, `a_word_which_only_assign_has_is_ufi027_…`, `a_word_which_only_assign_has_is_the_file_in_2_3_u1_2_3_u2_and_6_0_…`, `what_makes_an_undeclared_word_an_item_…` (REPORT, nested, GLOBAL), `the_word_of_a_sort_file_is_not_refused_…`, `an_undeclared_word_which_is_not_set_names_no_file_…`, `words_which_are_no_item_…`
- semantics options: `a_word_which_only_assign_has_is_prt004_…`; rules unspecified_files: `assigned_word_point_…`
- java micro_focus: `an_undeclared_word_of_assign_is_an_item_…`, `a_word_which_only_assign_has_ufi027_…`
- cli unspecified: `a_word_which_only_assign_has_ufi027_with_copy_…`; graph: 11 new rows; compile case assign-undeclared-mf

Merge notes:
- UFI025 (T0667) and UFI026 (T0755): union in `POINTS`, files.toml, Unspecified.java, the table and list of unspecified-behaviour.md, the inventory; the totals there (410 points, UFI 11, 656 rows) count UFI027 only.
- T0762 and T0755 change `assigned`/`assigned_name` in cobaltite-ir/src/files.rs: see the merge note of T0754. The block of `only_assigned` stays before the lookup of the item.

## Notes for others

- T0755: two of its test rows expect a file LISTING for an undeclared word (`"LISTING W"` and `"PRINTER LISTING N OF G"`), and so does `"PRINTER LISTING SPOOLED W"` of 3a48bace3: with this task they have to set LISTING first (`sets_listing`).
- Open: no local page of COBOL 3.2 and before tells the size of the item; PIC X(255) is taken, as before for DYNAMIC. No web search was done for it.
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
