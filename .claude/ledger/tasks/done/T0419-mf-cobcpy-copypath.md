---
id: T0419
title: "MF copybook search: COBCPY / COPYPATH as explicit settings, full search order (HHBUCHCOMP0D)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 64
progress: 100
updated: 2026-12-25 03:52
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0419-mf-cobcpy
branch: t0419-mf-cobcpy
depends: T0417 (same util::find / copybook search; start from its tip once reviewed)
claims: copybook search (crates/cobaltite-cobol/src/util.rs and resolver), CLI/project settings for copybook paths (coordinate: T0415 edits cli main/run and project config on another branch), tests, docs en/zh/ja
commits: [1255289ef, 8edfc5dd8, 2769d2297, e62329db4]
---

## Brief

From T0417 (tasks/T0417-mf-copybook-relative.md Result): MF looks for a copybook in this order (VC 11.0/10.0 ja HHBUCHCOMP0D "Copybook search order"; ED 2.3 URL 404 — search the 2.3 ja editions in reference/ and record): the library-name folder, the folder of the main source program, the project's copybook paths, then the COBCPY folders in order. Cobaltite does not read COBCPY (the process environment is not read by design), and has no COPYPATH directive (HRCDRHCDIRCQ, `COPYPATH($COBCPY)`). Goal: a user can give the COBCPY value explicitly (CLI option and cobaltite.toml / input description, not the process environment), COPYPATH is executed per its page, and the MF search follows HHBUCHCOMP0D's order, with tests for each place and the order between them; GC: measure cobc 3.2 for COBCPY/-I order and follow it as the GC rule. Docs (sources.md, configuration) en/zh/ja; compatibility rows with sources.

## Time
- 2026-12-25 02:48 → 03:34 runtime-engineer (46 min)
- 2026-12-25 03:34 → 03:38 runtime-engineer (4 min)
- 2026-12-25 03:38 → 03:43 reviewer (5 min)
- 2026-12-25 03:43 → 03:52 runtime-engineer (9 min)

## Log

- 2026-12-25 pm: created from T0417 Needs.
- 2026-12-25 02:55 runtime-engineer: evidence: HHBUCHCOMP0D in all ja editions 2.1-11.0 (28 fetched, 200): 4.0+ = library, main source, project paths, COBCPY; 2.1-3.0 = project paths FIRST, then library, main source, COBCPY (order changed at 4.0). ED 2.3 "404" was the path: ED23/html/ has it, ED23/Eclipse/ 404. SE 4.0 SP2 cycomp 6.6.1/6.6.2: library-or-source, COBCPY; table 6-1: library not under COBCPY; cyaenv: empty COBCPY entry = cwd. COPYPATH (HRCDRHCDIRCQ): 2.1-2.3U1 .NET-only, "無効" for native; 2.3U2+: replaces COBCPY, ";" list, "$SET: なし", no env var param; NOCOPYPATH meaning not given. COPYSEARCH RM: cwd only; RM-EXPANDED: + COBCPY (GUID-FBE3DF53).
- 2026-12-25 03:00 runtime-engineer: GC measured cobc 3.2.0 Windows (and 03:35 Linux on EC2): cwd, -I in order, COBCPY in order (";" Win, ":" Linux), library offset under COBCPY too.
- 2026-12-25 03:05 runtime-engineer: design: cobaltite-cobol Later{folders,order(AfterFirst|BeforeFirst|NotKnown),under_library,or_none} + readings that must agree (refuse otherwise); Dialect::copy_later/sql_include_later; COPYPATH in WordDirectives; options.rs COPYPATH no longer "without effect" (refuses $ and empty folder; OnlyOutside); --cobcpy (CLI, READING), [copybooks] cobcpy, ParserSettings.cobcpy. T0415 overlap: main.rs only USAGE line, READING list, one match arm; config.rs one field; project lib.rs one field.
- 2026-12-25 03:30 runtime-engineer: EC2: check --workspace --tests 0 warnings; cobaltite-cobol, cobaltite-project, rules mf_directives+manual_pages ok; cli copybooks 7/7 (new cobcpy_copypath_and_the_order_hhbuchcomp0d). progress 70 (code+tests+docs drafted; full related tests + golden left).

- 2026-12-25 03:20 runtime-engineer: commit 1255289ef (33 files). EC2: cargo check --locked --workspace --tests 0 warnings; -p cobaltite-cobol/grammars/project/backend/api/rules 43 binaries 320 passed 0 failed (manual_pages, mf_directives incl.); parser issues 151/151, dialects 69/69, bad_bytes 6/6; cli copybooks 7/7, rules 43 passed (2 ignored), input 47/47, graph 4/4; COBALTITE_GOLDEN=full release golden 3/3, no Skipped/crash.
- 2026-12-25 03:33 runtime-engineer: commit 8edfc5dd8: docs/unspecified-inventory.tsv UCB006-UCB010 (pre-2.1 order, RM-EXPANDED order, NOCOPYPATH, COPYPATH $, COPYPATH empty folder), counts 525/475 in unspecified-behaviour.md en/zh/ja. Not registered in the unspecified registry (UCB area has only inventory proposals, like UCB001-005).

- 2026-12-25 03:38 runtime-engineer: merge of main (batch 244, T0415) 2769d2297: main.rs/config.rs/lib.rs merged automatically, both sides kept; conflicts only in evidence/micro-focus.md en/zh/ja, reference README and SHA256SUMS (both sides kept); inventory counts set to 526 rows / 476 unknown and USQ 51 because main had added USQ052 (T0408) without them. EC2: check --workspace --tests 0 warnings; -p cobaltite-project all ok (43+1+1+1); cli copybooks 7/7, input 48/48, rules 5/5.
- 2026-12-25 03:43 reviewer: review of main(cdd28d2a6)...2769d2297: verdict CHANGES REQUESTED (2 medium, 2 low). (1) crates/cobaltite-rules/src/options.rs:4261-4266 COPYPATH refusals ($, empty folder) ignore the version: in MF:2.1-2.3U1 (and pre-2.1) COPYPATH is "無効" for native and Dialect::copy_later ignores it, yet `--dialect MF:2.3U1 --rules MF --directives COPYPATH"$X"` or `"a;;b"` is refused; no test at those versions. (2) COPYPATH($COBCPY) is refused although every edition states its meaning (2.3U2+: "これは、COBCPY 環境変数を使用して…を意味します"; 2.3U1 likewise): the exact default form should equal no COPYPATH; UCB009 should cover only other $ forms. (3) apps/cobaltite-cli/src/index_cache.rs:188-191 keeps_programs adds --cobcpy folders but not COPYPATH folders: MF default extensions include cbl/cob, so an X.cbl added in a COPYPATH folder does not change listing() and the cached index stays stale. (4) docs/unspecified-inventory.tsv UCB006-010 line refs stale after the merge (dialects.rs 1572/1575/1578 -> 1586/1589/1592; options.rs 3954/3957 -> 4261/4264). Doubts: order refusals not driven through the project route (same code); refusals not in the unspecified registry, so no policy levels (as UCB001-005); COPYPATH at pre-2.1 versions accepted as a no-op without checking the directive exists there. Verified OK: HHBUCHCOMP0D readings ED21/ED23/VC23U2/ED30/VC30 (paths first) and ED40/VC110 (paths after the source folder); HRCDRHCDIRCQ ED23U1/ED23U2/ED110; 28 SHA256SUMS lines match the files in the main checkout, README row present, pages gitignored; copy_later version positions; CLI tests reach every refusal with its message, refusals print nothing; read-inputs records "." and COBCPY folders, key_of hashes settings incl. cobcpy; docs en/zh/ja + compat row x3, CJK spacing; inventory 526 rows / 476 unknown / UCB 10 / USQ 51; mf_directives 65/33/179; new tests at file ends with #[test].
- 2026-12-25 03:52 runtime-engineer: review fixes e62329db4: (1) COPYPATH with $ or an empty folder not refused before 2.3U2 (options.rs copy_path_without_effect: level < 18 or a product before 2.3U2), CLI test at MF:2.3U1 with COPYPATH"$X" and "c2;;c2"; (2) COPYPATH($COBCPY) = no COPYPATH (WordDirectives copy_path None; options accepts it), CLI test at MF and MF:2.3U2, mf_directives row moved to accepted, refusal text and UCB009 say "other than its default"; (3) index_cache keeps_programs also on COPYPATH directives, unit test programs_count_in_the_folders_of_copypath_hrcdrhcdircq (COBCPY too); (4) UCB006-010 sites now dialects.rs:1594/1591/1588, options.rs:4273/4276. T0424 note: AMC FAQ SX03005 agrees with the SE 4.0 SP2 reading (COBCPY after library/default, in order, "." = cwd, no effect on qualified names), cited in the test comment and evidence/micro-focus.md en/zh/ja; nothing new for an open version. Optional project-route refusal test not done. EC2: check --workspace --tests 0 warnings; rules mf_directives+manual_pages ok; -p cobaltite-grammars all ok; cli bin index_cache 2/2; cli copybooks 7/7, input 48/48, rules 5/5.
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
- 2026-12-25 03:34 pm: report received (1255289ef, 8edfc5dd8); asked to merge main 518d98092 (T0415 overlap) before review.
- 2026-12-25 03:38 pm: main merged (2769d2297); review dispatched.
- 2026-12-25 03:44 pm: review changes 1-4 sent back to the author.
- 2026-12-25 03:52 pm: e62329db4 fixes 1-4 with tests (checked by PM); ready-to-merge (batch 245).
- 2026-12-25 03:59 pm: merged in batch 245, main 2293a7260 (3279 passed, golden 3/3, NIST same, oracle 84, mq 21).
