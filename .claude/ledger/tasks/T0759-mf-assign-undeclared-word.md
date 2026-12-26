---
id: T0759
title: Micro Focus - ASSIGN TO an undeclared word without ASSIGN"EXTERNAL" is a data item that the program sets, but run opens a file of the name of the word
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
actual_min: 5
progress: 70
depends: [T0754]
updated: 2026-12-26
claims:
  - crates/cobaltite-semantics/src/{assigned,build}.rs
  - crates/cobaltite-ir/src/files.rs
  - crates/cobaltite-rules/rules/MF-run.toml
  - crates/cobaltite-interp/tests/mf_assign_printer.rs
  - crates/cobaltite-java/tests/micro_focus.rs
  - apps/cobaltite-cli/tests/compile/assign-undeclared-mf.*
  - docs/{,zh/,ja/}dialects/compatibility/{execution,option-effects}.md
---

## Brief

Found by the reviewer of T0754, by reading: `crates/cobaltite-ir/src/files.rs` 626-628 opens the word itself. HRLHLHPDF209: an undeclared data-name-1 is declared implicitly as alphanumeric; BKFHFHNAMES005: PIC X(255), set before OPEN; `MF-run.toml` 284 says the same. First settle by the manuals, per version: the default of ASSIGN, what happens when the item was never set, which versions declare it implicitly, a PRINTER word. Then run, compiled and Java alike, with tests. T0755 changes ASSIGN too (worktree koopa-rs-t0721-printer-unix).

## Time

- 2026-12-26 20:24 → 2026-12-26 20:33 runtime-engineer (5 min; one session with T0754, split in half)

## Log

- 2026-12-26 20:24 pm: created from the report of T0754.
- 2026-12-26 20:33 runtime-engineer: settled by the manuals, no contradiction; code, tests and docs written, not compiled. Progress 70%: first compile and run are left.

## Result

Patch C:/Users/lhttjdr/.cobaltite/patches/T0759.patch, after T0754.patch, on 190f81ac9 (checked: both apply in that order).

The manuals agree in all versions with a page:
- Default ASSIGN"DYNAMIC": cyadir of Object COBOL 4.1, Server Express 1.0 and 2.0; HRCDRHCDIR1D (read for 11.0).
- An undeclared data-name-1 is declared implicitly: lrpdf2 of Object COBOL 4.1, Net Express 3.0 and 4.0, Server Express 1.0 and 2.2; lhpdf209 of Server Express 4.0 SP2 and Mainframe Express 3.0; HRLHLHPDF209 of 2.1 and 11.0.
- Size: PIC X(255) in fhname of Net Express 3.0 to 5.1, Server Express 1.0 to 5.1, BKFHFHNAMES005; PIC X(65) in 2.2.2 of fhname of Object COBOL 4.1.
- "Before the OPEN statement ... the program must give a value to the data item". What an unset item does is on none of these pages: run ends at OPEN (UFI010, as before for DYNAMIC).
- PRINTER before a name is ignored (HRLHLHPDF209), so the word after it is the same item.

Change: the semantics makes the item, as it did for DYNAMIC; run, compiled and Java take it from there. The name of another file is refused before anything runs. ASSIGN"EXTERNAL" and IBM are as before.

**Stops programs which run on main today**: a program with `ASSIGN TO WORD`, WORD neither declared nor set, and no ASSIGN"EXTERNAL" ends at its first OPEN. The mainframe dialects of Micro Focus (OSVS to OS390, BS2000) set ASSIGN"EXTERNAL" and are not touched, nor is `SELECT F ASSIGN TO F`.

To run on EC2, in the worktree with both patches (T0754 first alone if it is committed by itself: 1, 2, and `-p cobaltite-interp --test mf_assign_printer`):
1. `cargo check --locked --workspace --tests` (0 warnings)
2. `cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test settings --test compile --test unspecified --test two_runs`
3. `cargo test --locked --no-fail-fast -p cobaltite-interp`
4. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test files_and_calls --test keyed_and_sorted`
5. `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-lint -p cobaltite-graph -p cobaltite-rules`

New tests, to be seen by name: interp `an_undeclared_word_is_an_item_which_the_program_sets_…`, `an_undeclared_word_which_is_not_set_names_no_file_…`, `words_which_are_no_item_…`; java `an_undeclared_word_of_assign_is_an_item_…`; compile case assign-undeclared-mf.

## Notes for others

- T0755: two of its test rows expect a file LISTING for an undeclared word (`"LISTING W"` and `"PRINTER LISTING N OF G"`), and so does `"PRINTER LISTING SPOOLED W"` of 3a48bace3: with this task they have to set LISTING first (`sets_listing`).
- Open: no local page of COBOL 3.2 and before tells the size of the item; PIC X(255) is taken, as before for DYNAMIC. No web search was done for it.
- `run.files.assigned-name` of MF is still "assumed" in MF-run.toml (URR036), though the pages settle it.
- 2026-12-26 20:33 pm: patch in review; tests in the next round.
- 2026-12-26 20:42 pm: RETURN. HRCDRHCDIR1D differs by version. Decision: a word used elsewhere is an item; a word only in ASSIGN is the file name in 2.3 U1, 2.3 U2 and 6.0 (their page, with a warning), a registered point UFI027 elsewhere.
