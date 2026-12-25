---
id: T0528
title: "Register the manual-silent 11.0 cobconfig Default refusals (inventory UDI053-058) as points"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 12
progress: 100
state: review
updated: 2026-12-25 16:54
commits: [bf22bc4ce]
worktree: ../koopa-rs-t0527-mf32-key-check
branch: t0527-mf32-key-check
depends: T0503
claims: crates/cobaltite-runtime configuration.rs (11.0 parse_line refusals), crates/cobaltite-rules/unspecified/run.toml, docs/unspecified-behaviour.md
---

## Brief

T0503 made the unspecified policy reach configuration::parse_line. The 11.0 cobconfig "Default" refusals that rest on manual silence (inventory rows UDI053-058, docs/unspecified-inventory.tsv) are still plain refusals. Register each as a point with a literal decide at its place, tests at default and a non-default level, docs en/zh/ja. Source: tasks/T0503-mf32-cobconfig-tuners.md (Result, Open).

## Time
- 2026-12-25 16:42 → 16:54 (12 min) runtime-engineer

## Log

- 2026-12-25 pm: created from T0503 report.
- 2026-12-25 16:45 runtime-engineer: URR045-URR050 in run.toml (URR area; UDI053-058 rows point to them), literal decides in configuration.rs parse_line (Taken::Default branch by tuner name; NUL quote). Searched records from the 11.0 pages (HRRTRHRTCF05/1E/1F/1P/1T/0S/11/12, GUID-0DC41FD2) and cyconf of SE 4.0 SP2; evidence section mf-cobconfig-defaults.
- 2026-12-25 16:52 runtime-engineer: EC2 check --workspace --tests 0 warnings; runtime configuration:: 11/11 (new points_of_the_tuners_of_11_0_...); interp micro_focus run_time_configuration + tuners_no_manual_settles_when_run_... 2/2; rules unspecified 21/21 (points_without_values now scans configuration.rs), manual_pages 3/3, docs_contents 3/3; java unspecified 2/2 after COBALTITE_WRITE_UNSPECIFIED=1 (+18 lines). Commit bf22bc4ce.

## Result

Commit bf22bc4ce in t0527-mf32-key-check (after T0527 93e3329a7).

- Points URR045 command_line_linkage (non-default of the platform), URR046 entry_point_mapper=TRUE, URR047 error_on_duplicate_entry_point=TRUE, URR048 intra_process_record_locking=FALSE, URR049 strict_file_locking=FALSE, URR050 filename_quote_char NUL; no value recorded, refused at every level with the code; run refused at start before anything runs.
- Tests: runtime points_of_the_tuners_of_11_0_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11 (Later and Underscored, refuse/measured/unguaranteed); interp tuners_no_manual_settles_when_run_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11 (default and unguaranteed, nothing written); rules points_without_values_are_refused_at_every_level now includes configuration.rs.
- Inventory: URR043/URR044 rows added (553 rows, URR 44, 503 unknown); UDI053-058 marked registered as URR045-050. Registry count 317, URR 15 (en/zh/ja).
- Docs: unspecified-behaviour.md, dialects/compatibility/execution.md, evidence/README.md (en/zh/ja), unspecified-inventory.tsv; Unspecified.java regenerated.
- Java: JVM COBOL reads no cobconfig (unchanged). Native: same runtime code.
- Open: the other 11.0 Default-only tuners (acu_library, ansi_input_mode, arguments_are_initial, screen_cols, screen_lines) stay plain refusals; they were not in the inventory rows of this task.

## Notes for others
- 2026-12-25 16:21 pm: dispatched with T0527, same agent and branch, after it. Also add the missing URR043/URR044 rows to docs/unspecified-inventory.tsv and the URR count (batch 264 note).
- 2026-12-25 16:54 pm: 93e3329a7/bf22bc4ce verified; review dispatched. Five 11.0 tuners still plain refusals -> T0543.
