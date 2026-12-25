---
id: T0499
title: "MF file-name mapping fixes from T0495 (path lists, COBCONFIG_, COBDATA, $x), Rust and Java"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 43
progress: 100
state: merged
worktree: ../koopa-rs-t0499-mf-file-mapping-23
branch: t0499-mf-file-mapping-23
depends: T0243
claims: crates/cobaltite-runtime files.rs + configuration.rs mapping, cobaltite-java runtime CobolFile.java/Cobol.java mapping, tests, docs/execution.md (en/zh/ja), compatibility README
---

## Brief

Implement changes A-G of tasks/T0495-mf23-file-mapping-check.md (Result), with tests 1-9 listed there (page IDs given). Rust and Java together, kept equal by cross-check tests. Priority high: valid MF code refused (path lists) and wrong file found (COBCONFIG_/COBDATA at 2.1-5.0 on Windows).
PM decision on F: follow BKFHFHNAMEU002 / HHFLCHNAME06: keep an unmapped last `$x` element instead of refusing it, at all levels from 13.
Start after T0243 merges (same files.rs code). Standard checklist: refusals tested at their place; nothing runs before a refusal; docs en/zh/ja; compile before committing.

## Time

- 2026-12-25 12:57 → 13:29 runtime-engineer (32 min)
- 2026-12-25 13:39 → 13:50 runtime-engineer (11 min, review fixes)

## Log

- 2026-12-25 pm: created from T0495 Result.
- 2026-12-25 13:00 runtime-engineer: A path lists in runtime files.rs (Search/Mapped, listed_values, listed_path), SEARCHONCREATE in handler.rs (HRFLRHEXFH29); creating flag passed by interp files.rs/sorting.rs and native lib.rs (callers of assigned_os_path).
- 2026-12-25 13:08 runtime-engineer: D COBDATA reserved (MappingVersion::ReservedCobdata, levels 16-18, 2.1-2.2U2); E Edition::Underscored COBCONFIG_ at 16-20 on Windows; F last unmapped $ kept; C doc comments. Java CobolFile mirrors (Java refuses OUTPUT where SEARCHONCREATE in an extfh file could change the path).
- 2026-12-25 13:20 runtime-engineer: EC2 runtime lib files::/handler::/configuration:: 38 passed; interp micro_focus_2_3_files 6 (+1 ignored runner), micro_focus_3_2_files 3, run_time_names_in_source_encoding 12 (one test rewritten: `$` refusal replaced by list refusal), micro_focus 182, micro_focus_probes 2.
- 2026-12-25 13:28 runtime-engineer: docs en/zh/ja execution.md + compatibility README rows 2.1-5.0. cargo check --workspace --tests clean; manual_pages 3/3; java micro_focus 72/72; native builds (no own tests). Commit 7af2d9938.
- 2026-12-25 13:50 runtime-engineer: review (ac30b631447c97ffc) fixes. 1: OPEN OUTPUT of lists searched for NE3.0-4.0/SX1.0-2.2/level 11 (fhname 3.3.1 notes), first path for 4.0 SP2+, refused at level 12 and SX4.0SP1 where they differ (output_searched in files.rs, outputSearched in CobolFile.java); docs sources corrected en/zh/ja. 2: Java refuses OUTPUT with a handler file also where the unlisted refusal would apply. 3: Java tests at place for unlisted (SX2.2 OUTPUT), ACU+COBDATA, reservedCobdata platform unknown, level 12. EC2: check workspace clean; runtime files:: 27; interp micro_focus_2_3_files 7 (+1 ignored); java micro_focus 72/72; manual_pages 3/3. Commit 67c896be3.
- 2026-12-25 15:08 merge agent: merged in batch 261 (merge-20261225j with T0509 1fc08a9c4 and T0499 67c896be3); full-merge4 green first run (260 binaries 3529/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 107, mq 21, 0 warnings); main e293fbb5e pushed.

## Result

commits: 7af2d9938 67c896be3 (branch t0499-mf-file-mapping-23)
- Review fixes in 67c896be3: OPEN OUTPUT of a path list by version (searched before SE 4.0 SP2/NE 5.0, per 3.3.1 of fhname; first path after; refused at level 12 and SX4.0SP1 where they differ). Note: reference/ has a Japanese fhname of SE 4.0 SP1 (same bytes as SE 2.2); the code keeps treating SX4.0SP1 as unknown (as T0243 did), since an identical copy may be stale.
- For T0504 to register (manual-silent refusals): list in two elements; empty middle entry; deciding trailing empty entry; lists with COBDATA without separator / with DIALECT"ACU"; OUTPUT on a list at level 12 / SX4.0SP1 where the rules differ; COBCONFIG set alone on Windows at levels 16-20 and with COBCONFIG_; COBDATA on Windows at 2.1-2.2U2 and levels 16-18 (page only says 予約).
- Doubts not fixed: Windows separator `\` vs `/` differs between listed_path (COBDATA check) and with_cobdata; HODD00COMP is weak support for refusing COBCONFIG; mfextmap.dat entries with `;` become lists, which no page covers.

- A-G done in Rust and Java; tests 1-9 of T0495 as tests in cobaltite-runtime (mapping_of_2_x_bkfhfhnameu002_bkfhfhnames009, where_the_file_of_2_1_to_5_0_is_hrrtrhrtcf01, handler lines), cobaltite-interp micro_focus_2_3_files (6 tests), cobaltite-java micro_focus (path_lists_bkfhfhnames009 cross-check, path_lists_refused_bkfhfhnames009).
- Java has no extfh.cfg reader: OUTPUT on a list where a handler file exists is refused in Java (message names HRFLRHEXFH29) instead of applying SEARCHONCREATE.
- Outside claims, needed as callers of the changed assigned_os_path / Handler: runtime handler.rs, interp files.rs + sorting.rs, native lib.rs.
- Not run: cobaltite-cli NIST/compiled tests for native (LLVM); native crate only built.
- Manual-silent refusals added (list in two elements, empty middle entry, deciding trailing empty entry, lists with COBDATA without separator/ACU, COBCONFIG with COBCONFIG_ at 16-20) are for T0504 to register.

## Notes for others
- 2026-12-25 12:56 pm: dispatched (deps merged in batch 257, main d2e1916dd).
- 2026-12-25 12:56 pm: T0502/T0503 now depend on T0499 (same files: Java CobolFile, configuration.rs).
- 2026-12-25 13:30 pm: 7af2d9938 verified; review dispatched.
- 2026-12-25 13:30 pm: reviewer ac30b631447c97ffc; author afd16d6d632b8699d.
- 2026-12-25 13:39 pm: review returned (ac30b631447c97ffc): (1) OPEN OUTPUT on older versions must search paths first (fhname 3.3.1 NE3-4/SE1-2.2); refuse where no page (SX4.0SP1, L11); (2) Java OUTPUT+handler misses unlisted refusal; (3) 3 Java refusals untested; (4) T0504 list + COBCONFIG alone Win L16-20, COBDATA Win 2.1-2.2U2/L16-18. Sent back to afd16d6d632b8699d.
- 2026-12-25 13:51 pm: 67c896be3 fixes; re-review sent to ac30b631447c97ffc.
- 2026-12-25 13:52 pm: re-review PASS (ac30b631447c97ffc) on 67c896be3; nothing to run before the batch. Optional doc line: SE 4.0 SP1 ja fhname identical to SE 2.2 (-> T0504). ready-to-merge (batch 261).
- 2026-12-25 14:52 pm: batch 261 merge started (af68002ad98665759).
- 2026-12-25 15:09 pm: merged in batch 261 (main e293fbb5e), closed.
