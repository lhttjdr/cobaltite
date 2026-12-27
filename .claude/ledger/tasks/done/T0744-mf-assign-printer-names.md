---
id: T0744
title: Micro Focus - ASSIGN-PRINTER"filename" and several names after ASSIGN TO PRINTER
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 47
progress: 100
started: 2026-12-26 19:14
updated: 2026-12-26 20:03
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0721-printer-unix
branch: t0721-printer-unix
commits: [3a48bace3]
depends: []
---

## Brief

Both are refused; named as leftover by T0604, confirmed by reading on 2026-12-26 19:13. Execute what the pages settle, in run, compiled and Java.

## Time

- 2026-12-26 19:31 → 2026-12-26 20:03 runtime-engineer (32 min, both tasks)

- 2026-12-26 19:14 → 2026-12-26 19:29 runtime-engineer (15 min, T0744 and T0668 together)

## Log

- 2026-12-26 19:13 pm: created from the report of T0721.

- 2026-12-26 19:29 runtime-engineer: both were still refused in ad5b73d12 (options.rs, `ASSIGNPRINTER` with a value; ir files.rs, `assigned_to_printer`). Written, nothing compiled or run. blocked: needs EC2. progress 75: code, tests and docs of 4 steps, tests not run.

- 2026-12-26 20:03 runtime-engineer: findings of the review done and committed with the rest, 3a48bace3, on the tip of batch282 (d8876ecd1). Green on EC2: check without warnings; rules 226 and 1 failed in a new test (golden full), its lib then 88 of 88 after a correction of that test only; semantics and lint 271; interp 308 (8 files); java 124 (3 files); cli 52 (compile, unspecified, lint). New tests seen by name as passed. progress 90: tests done, re-review open.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

One patch for T0744 and T0668: `C:/Users/lhttjdr/.cobaltite/patches/T0744.patch`, on ad5b73d12, uncommitted in the worktree. Nothing compiled or run.

- `ASSIGN-PRINTER"filename"` (HRCDRHCDIR1E, sej1742953123279, cyadir): the file of ASSIGN TO PRINTER without a name, as a literal in the clause would be; every version and platform. PRINT-EXT is not for it (HRCDRHCDIR58).
- Several names after PRINTER or PRINTER-1: the first counts, the others are documentary (General Rules of HRLHLHPDF209; lrpdf2, lhpdf209). A first name with OF or IN stays refused, as before.
- PRINTER-1 with `ASSIGN-PRINTER"filename"`: point UFI023, its text widened (files.toml, Unspecified.java by hand).
- Resolved in the lowering, so run, Java and compiled programs share it. No change in the opening or locking of files (T0667): only `assigned_to_printer` in crates/cobaltite-ir/src/files.rs, about line 686.

EC2, each by `ec2.sh t0721-printer-unix '<cmd>'`, F = `2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal|Skipped"`:
1. `cargo check --locked --workspace --tests`
2. `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump`, then copy crates/cobaltite-rules/tests/options_dump/hashes.tsv back. Expected in its diff: 4 new rows `(none) printer_file`; ASSIGN-PRINTER"LPT1" and (LPT1); ARITHMETIC lines in $SET up to 2.2 Update 1. Any other row is a defect.
3. `COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast -p cobaltite-rules F` (options after others, unspecified_files, mf_directives, manual_pages)
4. `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-lint F`
5. `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_assign_printer --test micro_focus_defaults --test micro_focus --test micro_focus_values --test micro_focus_dialects --test options --test mf_one_path F`
6. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test unspecified --test filled_binaries F`. If Unspecified.java differs: `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified` and copy it back.
7. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test unspecified --test lint F` (needs clang; new program assign-printer-file-mf)

## Notes for others
- `ASSIGN TO 'a' 'b'` without PRINTER is refused too (`only` in `assigned`, by reading), though the same rule of HRLHLHPDF209 settles it: a task if wanted. So is ASSIGN TO PRINTER with a qualified name ("All data-names can be qualified").
- options.rs, options.md and hashes.tsv: conflicts with T0689 are possible at the merge; write hashes.tsv anew after it.

## Review

2026-12-26 19:35 reviewer: RETURN, one small defect. By reading only; nothing compiled or run. Lines are those of the worktree.

1. Confirmed by reading: `ASSIGN-PRINTER("")` gives a file with an empty name (crates/cobaltite-rules/src/options.rs, the arm `("ASSIGNPRINTER", Some(_))` near 5147, with `written_parameter` near 2370). `Setting::whole` keeps the quotes within parentheses, so the value is `""` with its quotes, not the empty one: it passes the arm of the empty value and `value_missing_at_level`, and `written_parameter` takes both off, which leaves `PrinterFile("")`. Main refuses it. Refuse an empty result, or take it as the empty value with the version check of `""`; test it.
2. Minor, docs: evidence/micro-focus.md, "the System Reference of 1994 and 2.3 add a device": HRCDRHCDIR1E has 装置 in 2.1, 2.2, 2.2 Update 1, 2.2 Update 2 and 2.3, and no longer from 2.3 Update 1. Three languages.
3. Minor, docs: the list of tests in option-effects.md (en 796, zh 251, ja 262) lacks assign-printer-file-mf.cbl.

Settled by the pages, checked in reference/:
- First of several names: "The first assignment takes effect. Subsequent assignments within any one ASSIGN clause are documentary only", General Rules for All Formats: HRLHLHPDF209 (2.1 en, 10.0 and 11.0 ja), Net Express 3.0 to 5.1, Server Express 1.0 to 5.1, Object COBOL 4.1, and language-reference-29 of MPE/iX 5.0, which is the Language Reference of 3.2. So every version is right.
- ASSIGN-PRINTER"filename": only for ASSIGN TO PRINTER without a name, `$SET` Any; the same in every page read. Device names (LPT1 on Windows) are still refused at OPEN by `micro_focus_device`.
- UFI023: reached by a program at the default, `measured` and `unguaranteed` in run, and at the default and `unguaranteed` in Java. The texts of files.toml and Unspecified.java agree.
- hashes.tsv is not written anew yet (step 2 of the EC2 list).

After the review (3a48bace3): `ASSIGN-PRINTER("")` is refused, with a test; the two doc points are corrected. Rows changed in hashes.tsv: 14 of ARITHMETIC (2 of them combinations with other directives, 1 of `mf process`), 5 of ASSIGN-PRINTER, 4 new `(none) printer_file`. Unspecified.java was generated on the box: only the 3 rows of UFI023 differ. The commit supersedes the patch and the EC2 list above.

- `PRINT-EXT("")` gives an empty extension by reading (`written_parameter`), as before; not changed.
- `ASSIGN-PRINTER" "` is taken as the empty value, as before: the reader trims it; not changed.

2026-12-26 20:04 reviewer, re-review of 3a48bace3 (findings and their fixes only, by reading): PASS. `ASSIGN-PRINTER("")` is refused in options.rs 5156, with a test at 7721; the two doc points are right in three languages. The options in the changed rows of hashes.tsv are only those expected: ARITHMETIC, ASSIGN-PRINTER and `(none) printer_file`.
