---
id: T0504
title: "MF file-name mapping: manual-silent refusals as registered points (policy plumbing in files.rs)"
short: 文件名映射
owner: runtime-engineer
priority: high
size: M
estimate_h: 7
actual_min: 14
progress: 10
state: review
worktree: /home/demo/Workspaces/koopa-rs-t0504
branch: t0504 (from pushed main d1f24ca23)
depends: T0243, T0499
claims: crates/cobaltite-runtime files.rs mapping refusals, crates/cobaltite-rules/unspecified (new file or files.toml), inventory, docs unspecified-behaviour en/zh/ja, Java runtime equivalents
updated: 2026-12-31 08:30
---

## Brief

The T0243 review (tasks/T0243-mf-3-2-file-name-mapping.md, Log 12:30) lists the mapping refusals that rest on manual silence and are plain Unlocated::Refused today: dd_ and DD_ both set differently; `$file1`/`file1` set when `$file1` opened; `$` with a path list, `$` before "" or a name with "/"; EXTERNAL whose `$name` is set; hyphenated EXTERNAL nothing maps; empty list entry for a one-element name; path list while COBDATA set; dd_-mapped name found only in a later COBDATA directory; COBDATA without leading ':'; setenv value differing from the environment. Add Policy plumbing to files.rs and register each as a point with a literal decide code, tested at its place at the default and at a non-default level (Rust and Java). Cobaltite limits (%NLS%, '&', pipes, DOS/Windows/OS2 mapping, unknown platform, level 10 differences) stay not-yet refusals. Also cover the mapping refusals of other MF levels found manual-silent (T0499 Result).

## Time

- 2026-12-29 12:06 - start, runtime-engineer
- 2026-12-31 08:07 → 2026-12-31 08:17 task-investigator (10 min; first scratch file 08:07)
- 2026-12-31 08:21 → 2026-12-31 08:26 feasibility-checker (5 min; loop 0, study returned)
- 2026-12-31 08:26 → 2026-12-31 08:31 feasibility-checker (5 min; revised study passed)
- 2026-12-31 08:26 → 2026-12-31 08:30 task-investigator (4 min; feasibility return fixes)

## Log
- 2026-12-31 08:30 task-investigator: feasibility return P1-P14 and PM second-round decisions applied to studies/T0504.md (144 lines incl. checker section 9): S1 = 3-3.5 h (M) with Java mapping-status flow (open/openedOnDevice/isOnDevice/deleteFile/placeOfRoutine/KeyedFile.load/placeOrName) and 3.2 side of MFN-010/011 (cobol32_path:4427,4453; level 10 $x -> 35); output_searched ObjectCobol Some(true)/TRUE; mapping_value split; MFN-026/027 stay refused with truthful words; rows MFN-006..013 ok, evidence at EOF with anchor, guide files.md + file_cases.rs; split-index & recorded open not guessed; COBDATA ';' UNIX separate task later. Study resubmitted.
- 2026-12-31 08:31 feasibility-checker: loop 0 PASS on revised study (D8-D10, 144 lines): P1-P14 answered; S1 3-3.5 h (M); Java status flow, 3.2 side MFN-010/011, output_searched ObjectCobol, mapping_value split, MFN-026/027 truthful refusals, rows/evidence/guide/Changed-results/three_ways; split-index & open (D9), COBDATA ; later (D10).
- 2026-12-31 08:26 feasibility-checker: loop 0 return. Assumptions 1,2 proved; 3 proved for run/compiled/Java route, refuted for Java status 35 (no mapping-status path: place() throws NotAllocated only, open gives 35 only when not isNew; needs new flow for MFN-007 I-O/OUTPUT); base 4dce5ca3d files apply clean, evidence section must be appended at EOF (main rewrote micro-focus.md). Missing in S1: 3.2 side of MFN-010/011 (cobol32_path, tests files.rs:3123/3126/3190 and micro_focus_3_2_files.rs:114/121/136), output_searched ObjectCobol true in Rust+Java for MFN-013, accurate refusals for MFN-026/027 in S1, mapping_value split, guide en/zh/ja + tested example in file_cases.rs. 2 h too low (~3-3.5 h). Checked in studies/T0504.md §9; selfcheck/T0504-points.md P1-P14.
- 2026-12-31 08:16 task-investigator: loop 0 study `studies/T0504.md` (114 lines): basis main d1f24ca23, worktree koopa-rs-t0504 (branch t0504), binary 12-30 12:41; 18 programs tried in run, 2 compiled (c1, c18), Java on c1/c3/c12/c18b/c18oc; 10 settled-but-wrongly-refused rules and 15 points; old branch 4dce5ca3d has design/mf-file-names.md + 49 MFN rows and WIP files.rs (UFI061-075 clashes with main's UFI061-069; next free UFI070); T0502/T0367 neighbours; 11 assumptions; slices S1 2 h, S2 2.5 h, S3 2 h, S4 1 h (7.5 h total); D1-D7.
- 2026-12-31 08:19 task-investigator: PM decisions D1-D7 applied to studies/T0504.md (117 lines): T0504 = S1 2 h (OC-4.1 `$` and lists, MFN-006..013), S2-S4 separate tasks later; base 4dce5ca3d design/MFN rows on pushed main, WIP dropped; row ids MFN 001-060, UFI 070-090; CLI LEVEL-12 cause found (releases/MF.toml:370 LEVEL-12 stands-for NE-5.1, CLI with_syntax resolves named release → EveryElement, while interp test sets rules.syntax directly → Level12; for found.md). Resubmitted study gate.
- 2026-12-30 13:14 manual-researcher: study of the points in studies/points-2026-12-30.md (results, pages, decisions D1 to D5). No code.
- 2026-12-29 paused by the coordinator (written work goes to main first). Uncommitted in the worktree and never compiled: the mapping in crates/cobaltite-runtime/src/files.rs (`Points`, codes UFI061 to 075, lists and `$` of 4.1, COBDATA). Still missing: unspecified/files.toml, `unnoted`, configuration.rs, the unit tests of files.rs, Java, case file, docs, design rows.

- 2026-12-25 pm: created from T0243 review item 3.

## Result

Loop 0 study: `studies/T0504.md` (144 lines including checker section 9), revised after the feasibility return (P1–P14) and PM D8–D10, resubmitted at the study gate. **T0504 = S1 only, 3–3.5 h (M)**: settled `$` and lists of Object COBOL 4.1 plus the 3.2 side of MFN-010/011 (MFN-006..013): Rust `object_cobol_mapped` → `Mapped`, `mapping_value` split, `cobol32_path`/level 10 `$x` → 35, `output_searched(ObjectCobol)=Some(true)`; Java `objectCobolMapped` → `Mapped`, `outputSearched`, mapping-status flow for 35 through open/openedOnDevice/isOnDevice/deleteFile/placeOfRoutine/KeyedFile.load/placeOrName; MFN-026/027 stay refused with truthful words; rows MFN-006..013, evidence at EOF with anchor, execution.md en/zh/ja, guide files.md + `file_cases.rs`. S2 (policy plumbing + points 2.5 h), S3 (remaining settled rules 2 h), S4 (Windows/config points + docs 1 h) are separate tasks later. Split-index `&` recorded open in evidence (not guessed); COBDATA `;` on UNIX separate task later. Base 4dce5ca3d design/MFN rows on pushed main; WIP dropped; row ids MFN 001–060, UFI 070–090. Basis main d1f24ca23, worktree `/home/demo/Workspaces/koopa-rs-t0504`, binary 2026-12-30 12:41; 18 cases run, c1/c18 compiled, Java 5 cases; CLI LEVEL-12 cause found (releases/MF.toml:370). No product code, no commit.

## Notes for others
- 2026-12-31 08:30 task-investigator: PM second round recorded in studies/T0504.md §7–§8: T0504 = S1 3–3.5 h (M); split-index `&` on OC 4.1 page open in evidence (2.3.4 gives `dd_dir=&\disk1\data.dat&\disk2\data.idx`, 2.3.5 says `$` not supported to split index/data; do not guess); COBDATA `;` on UNIX (2.3.7 `set COBDATA=; …` vs with_cobdata `:`) separate task later. Feasibility P1–P14 addressed in §2, §3, §5, §6, §7.
- 2026-12-31 08:17 task-investigator for PM: claims need `crates/cobaltite-runtime/src/configuration.rs`, `docs/dialects/compatibility/execution.md` (en, zh, ja), `docs/using` (en, zh, ja), `design/mf-file-names.md` and `design/cases/mf-file-names.tsv`; worktree/branch updated to `koopa-rs-t0504`/`t0504`. Research commit 4dce5ca3d (MFN-001..049, design/mf-file-names.md, docs/evidence/micro-focus.md#mf-file-name-points) is on branch t0504-file-names, not main; no MFN range in `row-ids.md`. Old WIP files.rs there uses UFI061–075, clashing with main's UFI061–069; next free UFI070. Open point: CLI `--dialect MF:LEVEL-12` with `--rules` behaved as EveryElement in c20 while the interp test drives Level12 directly.
- 2026-12-25 12:37 pm: from T0243 re-review: also the OC4.1 refusal of an unmapped hyphenated EXTERNAL name (Rust object_cobol_mapped / Java objectCobolMapped) is manual-silent; include it.
- 2026-12-25 pm note (T0499 re-review): execution.md en/zh/ja could add that the SE 4.0 SP1 Japanese fhname is byte-identical to SE 2.2 (likely stale), as part of the reason SX4.0SP1 is unknown.
- 2026-12-29 researcher: rows and pages are in commit 0ec32acad (branch t0997-mf-research, worktree koopa-rs-t0997-mf-research): design/mf-file-names.md, design/cases/mf-file-names.tsv (MFN-001 to 049), docs/evidence/micro-focus.md#mf-file-name-points. No code, no cargo run; `design_cases` of cobaltite-rules is to run in the pool.
  - Settled, but refused today as "tells nothing": `$` in names and lists of paths of Object COBOL 4.1 (2.3.5 and 2.3.1 of its fhname). In code: `object_cobol_mapped`, `mapping_value` (files.rs), `objectCobolMapped` (CobolFile.java).
  - Points left: 16 rows, 15 points (MFN-030 and 031 are one). `SystemNames` already carries the policy (UFI015).
  - Affected programs: `/dir/f` is no longer mapped by `dd_f` (MFN-018); a `dd_` name without a folder beside COBDATA is refused where the readings differ (MFN-031).
  - With the code: docs/dialects/compatibility/execution.md (en, zh, ja) says that the page of Object COBOL 4.1 tells nothing of `$`; that is wrong.
- 2026-12-30 pm: the uncommitted codes UFI061 to 075 clash with main: new codes first (studies/points-2026-12-30.md, 4).
