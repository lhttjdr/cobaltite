---
id: T1123
title: Root 2: the graph has its own table of reads and writes (access in semantics uses.rs, _ => Any); compare it with ir unknown::places
short: 根源：流程图自带一份读写表
state: running
priority: high
size: M
estimate_h: 4.5
owner: runtime-engineer
worktree: ../koopa-rs-t1123-accept
branch: t1123-accept
depends: [T1132]
claims: [access in semantics uses.rs, cli flow_trace.rs, tests/flow, tests/reads]
progress: 50
batch: 300
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 2. Differences are lines of one list, not tasks. Joins T0925 and the reads of T0881 and T0924.

- Holds T0925 (its file has rows and pages).

## Log
- 2026-12-29 PM: cut by studies/T1132.md: this task is its slices after the first; it starts from that study.

- 2026-12-29 14:27 First slice written, never compiled (no machine today), not committed. On 11f3d870c; patch: ~/.cobaltite/patches/batch296/t1123-reads.patch. Waits for a machine.
- What it is: design/reads.md, design/cases/reads.tsv (RDS-001 to 006). `cobaltite run` with COBALTITE_READS=<file> lowers and writes what each statement uses, without running; tests/reads.rs compares that with the USES of the graph. Lists: tests/reads/any.tsv (parts without an answer in `access`), tests/reads/not-lowered.tsv, and flow/known.tsv, which has a ninth column `reads`.
- First run: `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast -p cobaltite-cli --test reads --test flow_trace --test graph_cases -- --nocapture`; `-p cobaltite-semantics`; `-p cobaltite-interp --test recording`; precheck. Expected red at first: not-lowered.tsv (taken from an older binary, without the refused programs of tests/compile) and any.tsv (7 lines by reading) need correction, and each difference found becomes a line of known.tsv with its cause.
- The reads of T0881 and T0924 are lines of flow/known.tsv already; a line with `reads` is added only where the first run finds more.
- 2026-12-29 16:02 Moved onto main with T0880 (71a5ff7b3 + t0880-t0987-on-main.patch); the patch t1123-reads.patch goes on top of that one. tests/reads.rs takes COBALTITE_CASES now. Still never compiled.
- 2026-12-29 16:10 t1123-reads.patch now goes on top of t0880-t0987-on-main.patch and t0924-t0881-on-t0880.patch, never compiled. EXEC DLI: what T0881 knows stays, the other options are undecided. T0924 took registers, communication, sql-context and section-parameters out of known.tsv, but flow_trace.rs made its graph without add_return_code, add_registers and add_areas: it calls them now, and the comparison finds a register by its name. any.tsv has 2 lines left; not-lowered.tsv has the 27 new graph cases which `run` refuses. Tests: ~/.cobaltite/patches/batch296/t0880-t0881-t1123-tests.txt. The state before is t1123-reads.before-t0881.patch.

- 2026-12-29 21:12 pm: first slice (comparison of the reads, tests/reads.rs) pushed with batch 296, 62060e865. Open: the lines left in its lists of known differences.

- 2026-12-30 10:17 task-investigator: studies/T1123.md and selfcheck/T1123-points.md. Wrong results are left (19 lines of known.tsv, and `T(ALL)` in no list): the task goes on. First slice: ACCEPT from the screen reads the old contents (Micro Focus).
- 2026-12-30 10:18 runtime-engineer: started slice 1 (ACCEPT from the screen reads the old contents) in koopa-rs-t1123-accept.

## Time

- 2026-12-29 13:36 → 2026-12-29 14:27 runtime-engineer, together with the return of T0987 (about half of it)
- 2026-12-30 10:09 → 2026-12-30 10:17 task-investigator (study)
- 2026-12-30 10:18 → (open) runtime-engineer

## Result

Not told by the comparison: EXEC SQL (its host variables are not in the lowered program; folders db2, oes, ora left out), the items of screens and of XML and JSON, and a wrong direction where the lowered program has only that an item is used (files, SORT of a table, areas of EXEC CICS and EXEC DLI, arguments).

## Notes for others

## Decisions of the PM, 2026-12-30 10:22
The task is slices 1 to 3 of studies/T1123.md, one commit each; then it ends. Slice 1: the read of ACCEPT is `implicit` beside the `write`. Slices 4 to 11 are one line in found.md until these are in.
