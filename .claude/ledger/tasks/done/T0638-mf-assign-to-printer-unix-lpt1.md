---
id: T0638
title: "Micro Focus on UNIX: ASSIGN TO PRINTER without a name is refused; the manual writes it to LPT1 (dd_LPT1)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 11
progress: 100
started: 2026-12-26 04:02
state: merged
worktree: ../koopa-rs-t0604-assign-printer
branch: t0604-assign-printer
depends: T0604
claims: as T0604, same agent (cobaltite-ir/src/files.rs, cobaltite-semantics, interp tests mf_assign_printer.rs, docs of the option)
---

## Brief

Valid, documented code still refused; downstream runs MF on Red Hat. BKCGCGRMCIS002F004: on UNIX the default of ASSIGN TO PRINTER is written to disk (LPT1, mapped by dd_LPT1); LST: is Windows only. Run it for a UNIX target in the versions whose pages say so, with dd_LPT1, the file name mapping and COBPRINTER (if a page names it) as the pages tell; Windows stays refused with its reason. Java equal; tests naming the pages; docs en/zh/ja, compatibility table.

## Time
- 2026-12-26 04:10 → 2026-12-26 04:13 runtime-engineer (3 min)
- 2026-12-26 04:16 → 2026-12-26 04:18 reviewer (2 min)

- 2026-12-26 04:20 → 2026-12-26 04:26 runtime-engineer (6 min)

## Log

- 2026-12-26 04:10 runtime-engineer: started, after the patch of T0604 alone; no box, nothing compiled.
- 2026-12-26 04:13 runtime-engineer: code, tests, docs en/zh/ja written, uncommitted; changed Rust files parse with rustfmt.
- 2026-12-26 04:13 runtime-engineer: progress 75 %: all is written; left is the EC2 round, shared with T0604, about 0.1 h of its own.

- 2026-12-26 04:26 runtime-engineer: the 3 MUST-FIX done: LPT1 said to be inferred for versions without a page, 12.0 included (docs en/zh/ja, test comment); tests advancing_and_page_have_the_bytes_of_sequential_advancing_hrcdrhcdir5x and two_files_without_a_name_are_the_same_lpt1_prdevc; docs for the second.
- 2026-12-26 04:26 runtime-engineer: EC2 round green, first run. cargo check --locked --workspace --tests: 0 warnings. Tests, all passed: cobaltite-rules and cobaltite-semantics (31 binaries), cobaltite-interp (7 test files, 355, 4 ignored; mf_assign_printer 20), cobaltite-java micro_focus 84 and unspecified 2, cobaltite-cli compile and unspecified 32 (none skipped). Not run: golden, NIST. Commit e98ea9031 on t0604-assign-printer holds T0604 and T0638 together: only the joint tree was tested, so they were not split. Target dir removed on the box.

## Result

State: review. Commit e98ea9031 (with T0604). cargo check --locked --workspace --tests: 0 warnings. Tests, all passed: cobaltite-rules and cobaltite-semantics (31 binaries), cobaltite-interp (7 test files, 355, 4 ignored; mf_assign_printer 20), cobaltite-java micro_focus 84 and unspecified 2, cobaltite-cli compile and unspecified 32 (none skipped). Not run: golden, NIST.

- UNIX (platform of the rules): ASSIGN TO PRINTER without a name at NOASSIGN-PRINTER is the printer sequential file LPT1 in the current directory, mapped by dd_LPT1 and the rest of the filename mapping. Resolved in the IR (`assigned_to_printer`), so interpreter, Java and native have it.
- Versions: all. Pages found: COBOL 3.2, Object COBOL 4.1, Server Express 2.0 and 4.0 SP2, Visual COBOL 8.0, Enterprise Developer 11.0. The versions between them and 12.0 have no such page here, none says otherwise: an inference, stated in docs/evidence/README.md.
- Windows: refused (device LST:, HRCDRHCDIR1E). Platform not told: refused, with how to tell it.
- COBPRINTER is only for DISPLAY UPON PRINTER (cyaenv, GUID-F0C24B4E), PRINT-EXT only for ASSIGN-PRINTER(): neither does anything here.
- dd_LPT1=">lp" (pipe to the spooler) stays refused at OPEN, as pipes are for every file (BKFHFHNAMES012).

Tests run, each by `ec2.sh t0604-assign-printer '<cmd>'`; they are among those of T0604:
1. `cargo check --locked --workspace --tests`
2. `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_assign_printer`
3. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus assign_printer`
4. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test unspecified` (compile needs clang; look for "Skipped"; new program assign-printer-lpt1-mf)
5. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages`

## Notes for others
- 2026-12-26 04:02 pm: created from the review of T0604; goes with batch 279 if ready.
- 2026-12-26 04:13 runtime-engineer: for tasks if wanted: ASSIGN TO PRINTER-1 without a name (file LPT2 on UNIX, same sentence of prdevc) is still unsupported; pipes in dd_ variables (`dd_LPT1=">lp"`), the documented way to a real printer on UNIX, are refused.
- 2026-12-26 04:14 pm: written; review dispatched.

## Review

2026-12-26 04:18 reviewer: **MUST-FIX**, three small ones, tests and docs only; the code is right by reading (nothing compiled or run).

1. docs/dialects/compatibility/option-effects.md:740-741 (and zh, ja): LPT1 "in every version", with no word that this is inferred for versions without a page. docs/evidence/README.md:1492 says only that the other sets have no such page; it neither says "inferred" nor names 12.0. Say in both that it is inferred there, 12.0 included. The comment of `on_unix_the_default_is_lpt1_...` in mf_assign_printer.rs should say the same.
2. crates/cobaltite-interp/tests/mf_assign_printer.rs: no test writes a printer file with `ADVANCING`. option-effects.md says the bytes are those of `SEQUENTIAL"ADVANCING"`; only a plain WRITE is tested. Add AFTER 2, BEFORE 1, AFTER PAGE and BEFORE PAGE, for ASSIGN TO PRINTER with a name and without, to the same bytes. By reading they are equal (one organization, `LineAdvancing`).
3. Two files without a name in one program: both are LPT1; neither docs nor tests say so. By reading: opened one after the other, the second OPEN OUTPUT replaces what the first wrote (OPEN EXTEND adds). Add a test and a line in option-effects.md, en/zh/ja.

Doubt, not of this task (for the PM, a task of its own): two files on one path open at the same time. `open` (cobaltite-runtime files.rs) checks nothing, so both write from offset 0 and overwrite each other silently, for any two SELECTs with the same name. COBOL 3.2 documents no check inside a run unit at `same_proc_excl_detection=FALSE`, the default (configuration.rs:296-300); HRLHLHPDF209 has OUTPUT always exclusive. Without names LPT1 makes this easy to reach. Not searched: what later versions do inside one run unit.

Checked and right: pages for UNIX (prdevc SE 2.0 15.2.3, cgrmci SE 4.0 SP2, BKCGCGRMCIS002F004); dd_LPT1 and COBDATA; refusal on Windows and without a platform, tested in the interpreter and Java; one lowering for run, Java and native, with a test in each; the pipe is refused at OPEN (T0640).
- 2026-12-26 04:19 pm: 3 small MUST-FIX sent back, with the EC2 round.
- 2026-12-26 04:27 pm: e98ea9031 verified (3 fixes of T0638 accepted without another review); batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
