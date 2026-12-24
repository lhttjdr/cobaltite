---
id: T0419
title: "MF copybook search: COBCPY / COPYPATH as explicit settings, full search order (HHBUCHCOMP0D)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 46
progress: 100
updated: 2026-12-25 03:34
state: review
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0419-mf-cobcpy
branch: t0419-mf-cobcpy
depends: T0417 (same util::find / copybook search; start from its tip once reviewed)
claims: copybook search (crates/cobaltite-cobol/src/util.rs and resolver), CLI/project settings for copybook paths (coordinate: T0415 edits cli main/run and project config on another branch), tests, docs en/zh/ja
commits: [1255289ef, 8edfc5dd8]
---

## Brief

From T0417 (tasks/T0417-mf-copybook-relative.md Result): MF looks for a copybook in this order (VC 11.0/10.0 ja HHBUCHCOMP0D "Copybook search order"; ED 2.3 URL 404 — search the 2.3 ja editions in reference/ and record): the library-name folder, the folder of the main source program, the project's copybook paths, then the COBCPY folders in order. Cobaltite does not read COBCPY (the process environment is not read by design), and has no COPYPATH directive (HRCDRHCDIRCQ, `COPYPATH($COBCPY)`). Goal: a user can give the COBCPY value explicitly (CLI option and cobaltite.toml / input description, not the process environment), COPYPATH is executed per its page, and the MF search follows HHBUCHCOMP0D's order, with tests for each place and the order between them; GC: measure cobc 3.2 for COBCPY/-I order and follow it as the GC rule. Docs (sources.md, configuration) en/zh/ja; compatibility rows with sources.

## Time
- 2026-12-25 02:48 → 03:34 runtime-engineer (46 min)

## Log

- 2026-12-25 pm: created from T0417 Needs.
- 2026-12-25 02:55 runtime-engineer: evidence: HHBUCHCOMP0D in all ja editions 2.1-11.0 (28 fetched, 200): 4.0+ = library, main source, project paths, COBCPY; 2.1-3.0 = project paths FIRST, then library, main source, COBCPY (order changed at 4.0). ED 2.3 "404" was the path: ED23/html/ has it, ED23/Eclipse/ 404. SE 4.0 SP2 cycomp 6.6.1/6.6.2: library-or-source, COBCPY; table 6-1: library not under COBCPY; cyaenv: empty COBCPY entry = cwd. COPYPATH (HRCDRHCDIRCQ): 2.1-2.3U1 .NET-only, "無効" for native; 2.3U2+: replaces COBCPY, ";" list, "$SET: なし", no env var param; NOCOPYPATH meaning not given. COPYSEARCH RM: cwd only; RM-EXPANDED: + COBCPY (GUID-FBE3DF53).
- 2026-12-25 03:00 runtime-engineer: GC measured cobc 3.2.0 Windows (and 03:35 Linux on EC2): cwd, -I in order, COBCPY in order (";" Win, ":" Linux), library offset under COBCPY too.
- 2026-12-25 03:05 runtime-engineer: design: cobaltite-cobol Later{folders,order(AfterFirst|BeforeFirst|NotKnown),under_library,or_none} + readings that must agree (refuse otherwise); Dialect::copy_later/sql_include_later; COPYPATH in WordDirectives; options.rs COPYPATH no longer "without effect" (refuses $ and empty folder; OnlyOutside); --cobcpy (CLI, READING), [copybooks] cobcpy, ParserSettings.cobcpy. T0415 overlap: main.rs only USAGE line, READING list, one match arm; config.rs one field; project lib.rs one field.
- 2026-12-25 03:30 runtime-engineer: EC2: check --workspace --tests 0 warnings; cobaltite-cobol, cobaltite-project, rules mf_directives+manual_pages ok; cli copybooks 7/7 (new cobcpy_copypath_and_the_order_hhbuchcomp0d). progress 70 (code+tests+docs drafted; full related tests + golden left).

- 2026-12-25 03:20 runtime-engineer: commit 1255289ef (33 files). EC2: cargo check --locked --workspace --tests 0 warnings; -p cobaltite-cobol/grammars/project/backend/api/rules 43 binaries 320 passed 0 failed (manual_pages, mf_directives incl.); parser issues 151/151, dialects 69/69, bad_bytes 6/6; cli copybooks 7/7, rules 43 passed (2 ignored), input 47/47, graph 4/4; COBALTITE_GOLDEN=full release golden 3/3, no Skipped/crash.
- 2026-12-25 03:33 runtime-engineer: commit 8edfc5dd8: docs/unspecified-inventory.tsv UCB006-UCB010 (pre-2.1 order, RM-EXPANDED order, NOCOPYPATH, COPYPATH $, COPYPATH empty folder), counts 525/475 in unspecified-behaviour.md en/zh/ja. Not registered in the unspecified registry (UCB area has only inventory proposals, like UCB001-005).

## Result
- COBCPY given explicitly: `--cobcpy <folders>` (OS path list), `[copybooks] cobcpy = [...]` in cobaltite.toml (relative to the project, "" = working folder), `ParserSettings.cobcpy` (API/input description). The process environment is still not read.
- MF order per HHBUCHCOMP0D by version: 4.0+ library, source, paths, COBCPY; 2.1-3.0 paths first; before 2.1 (SE 4.0 SP2) refused where readings differ; library not under COBCPY. COPYPATH from 2.3U2 replaces COBCPY (2.1-2.3U1: no effect for native); `$`, empty folder and $SET refused; NOCOPYPATH refused where it matters. COPYSEARCH RM ignores COBCPY; RM-EXPANDED order refused where it matters. OpenESQL INCLUDE follows it.
- GC per cobc 3.2.0 measurement (Windows + Linux): cwd, -I, COBCPY; library also under COBCPY. Other dialects ignore COBCPY.
- read-inputs records "." and COBCPY folders looked in (misc.rs folders_looked_in_are_recorded).
- Reference: 28 HHBUCHCOMP0D editions (README row + SHA256SUMS; files in the main checkout reference/micro-focus/<edition>-ja/). ED 2.3 "404" was ED23/Eclipse/ vs ED23/html/, recorded in docs/evidence/micro-focus.md.
- Docs: compatibility/sources.md "COBCPY and COPYPATH", compatibility README row, evidence/micro-focus.md (en/zh/ja); options.rs COPYPATH row in mf_directives Partly.
- Open: base folder of a library name and whether MF still looks in the main-source folder after a library folder are taken from HHBUCHCOMP0D as written; -I position for pre-2.1 MF unchanged.

## Notes for others
- 2026-12-25 02:48 pm: dispatched from t0417 tip c338459bb. Also from T0417 review: save HHBUCHCOMP0D (VC110/VC100 ja) into reference/ (README row + SHA256SUMS), record the ED 2.3 404 in docs/evidence/README.md, pin the recorded folder "." in read-inputs JSON.
- 2026-12-25 03:34 runtime-engineer → T0415 (merge overlap): apps/cobaltite-cli/src/main.rs: one USAGE line `--cobcpy <folders>`, "--cobcpy" in READING, one match arm; crates/cobaltite-project/src/config.rs: `Copybooks.cobcpy` field; crates/cobaltite-project/src/lib.rs: cobcpy resolved in configured(). run.rs not touched.
