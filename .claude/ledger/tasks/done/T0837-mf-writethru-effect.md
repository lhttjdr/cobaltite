---
id: T0837
title: Micro Focus - WRITETHRU=ON (file handler) and the directive WRITETHROUGH are accepted without effect
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 56
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0834]
claims: []
commits: [684034918]
---

## Brief

With them a WRITE goes to the disk at once, so a full disk is told by the WRITE and not by CLOSE (HRFLRHEXFH26). Find the pages (extfh.cfg, directive, versions), carry it out in run, compile and Java, or refuse/warn where it cannot be done; tests with /dev/full.

## Time

- 2026-12-27 14:20 → 14:52 runtime-engineer (together with T0836, half counted here)
- 2026-12-27 15:11 → 15:17 runtime-engineer (corrections after the review, T0836, T0837 and T0674 together; counted in T0837)
- 2026-12-27 15:18 → 15:34 runtime-engineer (second review: COBDIR with several paths)
- 2026-12-27 15:37 → 15:39 runtime-engineer (two small corrections after the third look)
- 2026-12-27 15:39 → 15:40 runtime-engineer (one quoted path)
- 2026-12-27 16:11 → 17:04 runtime-engineer (build, tests, commits of T0835, T0834, T0836, T0837, T0843, T0674 together; 10 min counted here)

## Log

- 2026-12-27 14:01 pm: created from the report of T0834.
- 2026-12-27 14:20 runtime-engineer: started, on top of T0834 and T0836. Plan: a flag per file (directive, by the $SET in force at its SELECT) and one per run (extfh.cfg); sequential files flush and sync after each statement, relative and indexed files are saved whole; a change which cannot be written is taken back; SORT/MERGE GIVING stays at CLOSE. Java reads only WRITETHRU of extfh.cfg.
- 2026-12-27 14:27 runtime-engineer: written in the three ways, with docs and guide in three languages; cargo check --workspace --tests without warnings; two_runs and the options dump running.
- 2026-12-27 15:07: written. needs EC2: on tree 7faa4be7 (all of T0834 to T0837) the rest of the runs, `cargo test --locked -p cobaltite-java` from `mf_record_locks` on, `-p cobaltite-llvm`, `-p cobaltite-native`. Green on it: check of the workspace, cobaltite-runtime, -rules, -semantics, -ir, -interp, cobaltite-cli two_runs 38, unit_test 12, compile 29, json 24, manual_pages 3, cobaltite-java before `mf_record_locks`. The box is stopped since about 15:01. Nothing committed. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0834-T0837.patch.
- 2026-12-27 15:17: corrected after the review, not compiled, needs EC2. Runs for 1 and 2 (the earlier green runs were on tree 7faa4be7, before these corrections): `check --locked --workspace --tests`; cobaltite-runtime; -rules manual_pages; -java; -llvm; -native; cobaltite-interp; cobaltite-cli two_runs, unit_test, compile, json.
- Java reads WRITETHRU when the main starts (Cobol.handlerConfiguration, also in the driver of unit tests) and refuses with the words of run: another value, another spelling of the name, a line before the first tag. Before, it was read at the first write.
- Tests: `another_value_of_writethru_is_refused_…` (two_runs, three ways, with and without files), `a_suite_with_another_value_of_writethru_is_refused_…` (unit_test). Guide and table (en/zh/ja) say it, with the message, which the test of the guide checks.
- Doubt 1 corrected: after a WRITE which was taken back the printer is where it was (LINAGE-COUNTER, page, line to end at CLOSE), Rust and Java; tests in files.rs and two_runs.
- Doubt 2: a sequential REWRITE is not taken back; execution.md now says that it is not known then whether the old or the new record is there.
- Series of patches: log of T0835.
- 2026-12-27 15:34: second review corrected, not compiled, needs EC2. Runs: `check --locked --workspace --tests`; cobaltite-runtime; -rules manual_pages; -java; -llvm; -native; -interp; cobaltite-cli two_runs, unit_test, compile, json.
- Manuals and web are silent on extfh.cfg with a list in COBDIR (record: docs/evidence/README.md). So a list in which no folder has the file runs in the three ways; one which has it is refused with the same words; EXTFH comes first.
- Java looks in the order of `file` by the platform of the rules (before: that of the machine), and refuses, as run, where the platform is not known and both files are there.
- The same for the run-time configuration file (`cobconfig`, `cobopt.cfg`), which stopped run and compile before the handler was read (Windows), or was ignored in silence (UNIX).
- Tests: `a_cobdir_with_several_paths_bkfhfhcnfgu002`, `cobconfig_with_several_paths_in_cobdir_hrrtrhrtcf01` (two_runs), `where_the_handler_file_is_bkfhfhcnfgu002` (java), `where_the_file_is_bkfhfhcnfgu002`, `a_cobdir_with_several_paths_bb243390046_15153_19` (runtime). Guide and tables in en/zh/ja.
- 2026-12-27 15:39: evidence record: fhexfh names COBDIR only for other files; HRENRHENVV01 and FAQ NX03001 added (en/zh/ja). A path in quotes in a list (not UNIX) is looked at without them, and one which can be no file name has no file: tests in the three ways and in the runtime. Not compiled; same runs as above. Series: log of T0835.
- 2026-12-27 15:40: one path alone in quotes in COBDIR runs too, by the same function as a list (extfh.cfg and the run-time configuration file; its file is read if it is there). Not compiled. two_runs also on Windows with win.sh (agreed).
- 2026-12-27 17:04: committed in 684034918; tests in the log of T0835. Corrected in the run: a drive letter after a quote in a list in COBDIR is no separator either.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

- WRITETHROUGH and WRITETHRU=ON put each change on disk before the statement ends, so a full disk is told at that statement (9/007), not at CLOSE. Same in run, compile and Java.
- WRITETHRU with a value other than ON or OFF is refused: this stops programs whose extfh.cfg has one.
- Keyed files with write-through write the whole file at each change: right, but slow for large files.
- Java reads only WRITETHRU of extfh.cfg, at the start of the run, and refuses a wrong value as run and compile do.

### Review

2026-12-27 cobol-reviewer, T0834-T0837.patch on 1f20366b7, by reading only: **RETURNED**.

1. Java does not refuse a wrong value of WRITETHRU (CobolFile.java, handlerWritesThrough). With WRITETHRU=on or =YES in extfh.cfg, run and compile stop at the start ("WRITETHRU is ON or OFF"), Java runs on as with OFF and tells nothing: the user believes that writes go through. Refuse it in Java with the same text, before the program does anything.
2. The refusal is tested only by a call of parse (handler.rs). A program has to reach it, in the three ways (extfh-option-mf drives SPACEFILL, not this).
3. The guide (using/input/README.md, zh, ja) does not say that another value, small letters too, stops the run.

The refusal: the page gives the syntax ON or OFF only (HRFLRHEXFH26, yza1742952086742, fhcnfg) and does not say what another value does. So refusing is our rule for what is unknown, as for SEARCHONCREATE, not a rule of the manual; the message says no more than the page.

Right: flag by the SELECT and by the run, EXTERNAL, GIVING at CLOSE, taking back in Rust and Java, relative and indexed files. The guide does say that each change writes the whole file, and to leave it out for large ones.

Doubts, not to be done now: after a WRITE that was taken back, the line position (ADVANCING, LINAGE) stays moved on, so CLOSE of a print file can write a line end without its record. A sequential REWRITE that fails is not taken back, though execution.md says "its change is not in the file".

### Second review

2026-12-27 15:18 cobol-reviewer, T0834-T0836-T0837.patch after T0835.patch, what changed, by reading only: **RETURNED**, one point, in Java only.

1. COBDIR with several paths (Cobol.java, handlerFile). It makes Path.of(cobdir, "etc", ...) first, whatever is found, and now at the start of every Micro Focus program.
   - Windows, COBDIR=C:\a;C:\b: Path.of throws InvalidPathException (a colon inside), so every program stops, also one without files, and also where EXTFH or extfh.cfg in the current folder is there, with which run works (`file` in handler.rs returns before it looks at COBDIR).
   - UNIX, COBDIR=/a:/b: the path is not found, so WRITETHRU=ON in it is lost without a word, where run refuses ("COBDIR has several paths").
   Look in the order of `file`, build the COBDIR path only when it is its turn, and refuse several paths with the words of run. A test for both: several paths alone (refused in the three ways), and with EXTFH set (runs, on Windows; on UNIX too).

The three points of the first review are done: same words in the three ways before anything runs, also without files and in unit tests; the guide has the message, and its test checks it.

Doubt 1 is right in Rust and Java: the printer is put back after the line was moved, and only if the record was taken back. Doubt 2: the docs say it in the three languages.
- COBDIR with several paths: refused only if one of its folders has extfh.cfg (or the run-time configuration file, run and compile) and it would count; name it in EXTFH (COBCONFIG).

### Third review

2026-12-27 15:37 cobol-reviewer, T0834-T0836-T0837.patch (tree dca3805f), only COBDIR, by reading only: **PASS** once it compiles and the tests pass, with one correction of the docs that needs no new look.

- Order: Java has that of `file` in handler.rs. EXTFH if it is there; Windows the current folder, then COBDIR; UNIX the other way round; platform not known: both there is refused. So it is in BKFHFHCNFGU002 (8.0). The COBDIR path is made only at its turn.
- Separators: by the platform of the rules in both, `;` or `:`; not known: both, but not the `:` after a drive letter. An empty path is the current folder.
- cobconfig / cobopt.cfg: the same, before anything runs, with the names of each version; COBCONFIG settles it. Java does not read it, and the guide says so.
- Stops programs which run on main: UNIX, COBDIR a list, one folder with etc/cobconfig, no COBCONFIG. Main looked for "<list>/etc/cobconfig", found none and ran on. The guide has it.

To correct, docs/evidence/README.md:825 (zh, ja): "fhexfh of Object COBOL 4.1 name no COBDIR" is not so. The page has COBDIR six times, for other files (cpylib, src/rts). Say "do not name COBDIR for this file". Worth adding: HRENRHENVV01 (2.1 to 11.0) has COBDIR as the place of the system folder, and only COBPATH with several places; FAQ NX03001 (reference/micro-focus/other-books/t0424/amc-faq) has a list in COBDIR. The conclusion stays: no page tells it.

Left, small: a path which the system does not take as a name, as one in quotes on Windows ("C:\Program Files\MF";D:\x), is not "not there". So run and compile tell "there is ...", Java "cannot be read": the run is refused although no file is known to be there, and the words differ. From the error kinds of Rust and Java, not run.

## Notes for others
- `cobol.dir` and `cobopt` are looked for in `etc` below the whole value of COBDIR, so with a list they are left out in silence (crates/cobaltite-rules/src/directives.rs, gather_with).
