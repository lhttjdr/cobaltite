---
id: T0797
title: Micro Focus - ODOSLIDE with boolean items: the forbidden orders are not refused
state: merged
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 14
progress: 100
updated: 2026-12-27
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0798-joined
branch: t0798-joined
depends: [T0396]
claims: [layout checks of ODOSLIDE]
commits: [14aa09c47]
---

## Brief

GUID-653C3E8B (2.1 to 11.0) and HRCDRHCDIR4N (from 5.0): no boolean item after a variable-length table in the record; no item after such a table that holds boolean items; 4N also no such table after a boolean item. One refusal and test per rule. T0774.patch (USAGE BIT layout) is not in main yet: write against the types of main and say what joins.

## Time

- 2026-12-27 04:33 – 04:36 (3 min)
- 2026-12-27 08:04 – 08:06 (3 min, with the user guide)
- 2026-12-27 09:31 → 09:55, with T0796 and T0798 runtime-engineer (8 min)

## Log

- 2026-12-27 04:21 pm: created from the report of T0396.
- 2026-12-27 08:08: code, tests and docs written, needs EC2. The usage limit stopped the work from 04:41 to 08:00.
- Commands on EC2, after the three patches (T0796, T0797, T0798 in this order on main 138c32b26; also apply with --3way on b0bfca94a):
  - `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump`, copy `crates/cobaltite-rules/tests/options_dump/hashes.tsv` back and read its diff (T0798)
  - `cargo check --locked --workspace --tests`
  - `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-semantics` (has manual_pages, dialect_questions, mf_directives)
  - `cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus --test micro_focus_dialects --test mf_run_time_directives --test options --test micro_focus_defaults`
  - `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus perform_type_is_refused_hrcdrhcdir53`
  - `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test guide_directives`
  - `cargo test --locked --no-fail-fast -p cobaltite-lint --test lint`
- 2026-12-27 08:24: review point done, option-effects.md and boolean_tables.rs say that no page before 2.1 is named; patch refreshed (on the new T0796.patch).
- 2026-12-27 08:27: joined on dcab5fcc4 with T0798, see the Log of T0798.
- 2026-12-27 10:28 runtime-engineer: joined commit 14aa09c47 on 6f8f33bc9 (tip of batch283, so that the options dump has only our rows). The first run failed in 4 tests: MF:3.0, 4.0, 5.0 and SX2.0 need --rules MF for the storage rules; the guide (en, zh, ja), its test and the two compile cases now name them. Then rules, semantics, interp, java, lint, cli compile (373 programs) and guide_directives green, workspace check without warnings.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Patch `C:/Users/lhttjdr/.cobaltite/patches/T0797.patch` (on T0796.patch). Nothing compiled.

- Three refusals before the run, each with a test: `crates/cobaltite-semantics/src/boolean_tables.rs`, id `check.layout.boolean`.
- **Stops programs which run on main today:** ODOSLIDE and one of these orders in a record. User guide: new page `docs/using/directives.md` (en, zh, ja), its examples run by `apps/cobaltite-cli/tests/guide_directives.rs`.
- Written against main; needs nothing of the bit layout and applies on b0bfca94a.

## Notes for others

### Review

2026-12-27 08:15, reviewer, by reading only; nothing compiled or run. Verdict: **PASS**.

- GUID-653C3E8B (2.1, 2.3, 5.0) and the note of HRCDRHCDIR4N (5.0, 11.0; none in 2.1, 2.3 Update 2, 4.0) say what the three refusals say. All three only with ODOSLIDE and before the run; each is reached by programs, with the allowed orders, NOODOSLIDE and another record beside them. REDEFINES and tables in tables are handled.
- Small, does not block: the two rules of GUID-653C3E8B also hold for a version before 2.1, for which no page is named. Say so in the comment or in option-effects.md.

2026-12-27 10:30 reviewer, what differs from the passed patch in t0798-joined, by reading only; nothing compiled or run: **PASS**. `--rules MF` with MF:3.0, 4.0, 5.0 and SX2.0 is what a user needs too: `run` has storage rules only at the versions of STORAGE_CHECKED (cobaltite-rules lib.rs), and a project asks the same unless `rules` is given. The guide test gives it at every version.
