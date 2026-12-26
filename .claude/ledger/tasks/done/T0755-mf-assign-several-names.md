---
id: T0755
title: Micro Focus - ASSIGN TO 'a' 'b' without PRINTER, a qualified name after PRINTER, PRINT-EXT("")
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 34
progress: 100
depends: [T0744]
updated: 2026-12-27 01:16
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0721-printer-unix
branch: t0755-assign-names
commits: [a312588a9, cbabbc7de]
---

## Brief

Left by T0744: the first two are refused though HRLHLHPDF209 settles them; PRINT-EXT("") seems to give an empty extension and ASSIGN-PRINTER" " counts as the empty value (by reading): settle both by their pages. Run, compiled, Java, and the graph (T0754 changes `assign_of`).

## Time

- 2026-12-26 20:04 → 2026-12-26 20:23 runtime-engineer (T0755 and T0639 together)
- 2026-12-27 00:45 → 2026-12-27 01:16 runtime-engineer (EC2, T0755 and T0762 together, half each)

## Log

- 2026-12-26 20:03 pm: created from the report of T0744.
- 2026-12-26 20:23 runtime-engineer: code, tests and docs written, patch made; blocked: needs EC2.

- 2026-12-26 21:09 runtime-engineer: user guide: section "ASSIGN" of docs/using/input/README.md (en, zh, ja), several names and UFI026; T0755.patch refreshed, only these three files changed (36 files).

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Uncommitted on 3a48bace3; patch C:/Users/lhttjdr/.cobaltite/patches/T0755.patch (T0755 and T0639 together, 21 files). Nothing compiled or tested; only the syntax was read by rustfmt.

- Several names without PRINTER, also after EXTERNAL and DYNAMIC: the first counts, the later ones are not resolved (HRLHLHPDF209).
- A qualified item after PRINTER runs. With ASSIGN"EXTERNAL" it is refused, as no page tells what the qualifier does.
- `PRINT-EXT("")`, `PRINT-EXT" "` and `ASSIGN-PRINTER" "` are refused.
- compatibility/README.md (version tables): no change needed, its rows do not speak of these forms.

New tests, to be seen by name as passed:
- interp mf_assign_printer: a_qualified_name_after_printer_is_an_item_hrlhlhpdf209, the_first_of_several_names_counts_without_printer_hrlhlhpdf209
- java micro_focus: the_first_name_of_assign_counts_hrlhlhpdf209
- cli compile: case assign-several-mf (new files .cbl .args .bytes)
- rules lib: micro_focus_dialects_for_the_grammars_hrcdrhcdir2p, and extended micro_focus_flags_as_errors
- grammars lib: other_dialects_set_their_whole_lists_hrcdrhcdirb1_to_bc, dialect_sets_the_format_by_its_version_hrcdrhcdir2p

EC2, each as `ec2.sh t0721-printer-unix '<command>'`:
1. `cargo check --locked --workspace --tests` (0 warnings)
2. `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump`, copy crates/cobaltite-rules/tests/options_dump/hashes.tsv back. Expected changes only: the 3 new lines of mf.txt, empty values of PRINT-EXT and ASSIGN-PRINTER, FLAG with FLAGSTD and FLAGAS (also after DIALECT"ANS85").
3. `COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast -p cobaltite-rules` (with manual_pages)
4. `cargo test --locked --no-fail-fast -p cobaltite-grammars -p cobaltite-semantics -p cobaltite-lint`
5. `cargo test --locked --no-fail-fast -p cobaltite-parser --test dialects --test issues --test basis`
6. `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_assign_printer --test cics_options` and its micro_focus* files
7. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test unspecified`
8. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test lint --test graph`
No .kg file changed. Golden full of the grammars runs with the batch.

## Notes for others

- T0754 (in review), not edited here: `assign_of` in crates/cobaltite-graph/src/data.rs takes any literal of the clause. For Micro Focus the first name counts, and an item after PRINTER can be qualified (HRLHLHPDF209). The graph part of this task is therefore open.
- Not done: DISK, KEYBOARD or DISPLAY followed by a name is refused, though HRLHLHPDF209 says the keyword is then ignored.
- 15 pages of the DIALECT settings of 12.0 were fetched into reference/micro-focus/visual-cobol-12.0-en/ of the main checkout, with rows in its sources.tsv. reference/SHA256SUMS is not updated, and the S3 copy lacks them.
- 2026-12-26 20:24 pm: written, not compiled; review of the patch started; tests in the next round (batch 283).

### Review

2026-12-26 reviewer: RETURN (small), patch T0755.patch on 3a48bace3, by reading only; nothing compiled.

1. crates/cobaltite-ir/src/files.rs, `assigned_to_printer`: `ASSIGN TO PRINTER N OF G` with ASSIGN"EXTERNAL" is refused "as no page tells what its qualifier does there", but as a plain error. Its siblings in the same function (UFI016, UFI017, UFI018, UFI023) are registered points. Register it (refused at every level, like UFI017), add its row to docs/unspecified-inventory.tsv, test it at the default and at a non-default level, and record the search in docs/evidence.

No other defect found. Read and in order: the first name counts in the IR lowering, which run, compiled and Java share, and each has a test; later names are not resolved; `assigned_item` in semantics build.rs still takes the last name, but only where assign-defines-items is true, which only GnuCOBOL sets; PRINT-EXT("") as the page. No compile error seen.
Existing gap, not of this patch: `assignToClause` in Cobol.kg takes no qualifier after a plain name, so `ASSIGN TO N OF G` without PRINTER is not parsed, though HRLHLHPDF209 says all data-names can be qualified.
- 2026-12-26 20:30 pm: review RETURN, small; fixes sent, no box.
- 2026-12-26 20:33 pm: for the merge: three test rows (two here, one in 3a48bace3) expect a file LISTING for an undeclared word; with T0759 they set the item first. Joined code: Result of T0754.

### After the review, 2026-12-26 20:43 runtime-engineer (time counted in T0762)

- `PRINTER N OF G` with ASSIGN"EXTERNAL" is the point UFI026 (unspecified.files.assign-qualified-external), refused at every level: files.toml, Unspecified.java (three rows written by script from those of UFI017), inventory, unspecified-behaviour.md and evidence README (#mf-assign-qualified-external, with the search) in three languages. Tests: rules unspecified_files qualified_external_name_point_hrcdrhcdir1d_bkfhfhnames006; interp a_qualified_name_after_printer_is_an_item_hrlhlhpdf209 at the default, measured and unguaranteed.
- New T0755.patch on 3a48bace3 (33 files), both tasks. mf.txt has now 2 new lines, not 3 (the FLAG pair is not refused there any more).
- EC2, besides the list above: `-p cobaltite-java --test unspecified` (if red: COBALTITE_WRITE_UNSPECIFIED=1), `-p cobaltite-rules --test unspecified_files --test unspecified_sql`, `-p cobaltite-semantics --test options`.
- Merge with T0667 (UFI025): the list POINTS of unspecified_files.rs, files.toml and the tables both get a line after UFI024.
- 2026-12-26 20:43 pm: patch in review; tests in the next EC2 round (golden full for T0762, hashes.tsv regenerated).

2026-12-26 reviewer, second pass of T0755.patch, by reading: PASS. UFI026 is registered, in the inventory and the evidence, and tested at its place at the default, measured and unguaranteed. "Refused at every level" is right where no reading is recorded, as for UFI017, and the message ends with "no level accepts it".
- 2026-12-26 20:50 pm: review PASS; waits for the EC2 round. Merge with T0762 together (SHA256SUMS).
- 2026-12-26 21:10 pm: user guide section ASSIGN written; join with T0759 at the merge; count the points in unspecified-behaviour.md once.
- 2026-12-27 00:38 runtime-engineer: guide, UFI026: flat list, whole examples, how to run (--rules MF only for a version without storage rules); new test apps/cobaltite-cli/tests/guide_assign.rs runs them in the three languages. T0755.patch refreshed (37 files). EC2 besides: `-p cobaltite-cli --test guide_assign`.
- 2026-12-27 00:38 pm: guide examples corrected, own test guide_assign.rs; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
- 2026-12-27 01:16 runtime-engineer: tested on EC2, commit a312588a9. This state alone: check 0 warnings, 925/0 in 48 binaries. Changed after the review: the second call of refuse_flags_by_both after a directive in a program is gone, as no program reached it (FLAG there is refused for its place, "which is not before a program"), and its test expects that; hashes.tsv 2 new lines; rules file with platform for the compile program; in cobaltite.toml the dialect is "mf", not "MF".
- 2026-12-27 01:16 pm: committed, tests green; short re-review of what changed.
- 2026-12-27 01:18 pm: re-review PASS.
