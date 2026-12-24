---
id: T0400
title: "MF 2.3: directive values by version (refuse values the 2.3 pages lack)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0400-mf-23-refuse-values
branch: t0400-mf-23-refuse-values
depends: T0399 (same file)
claims: crates/cobaltite-rules/src/options.rs and its tests
---

## Brief

Area C: refuse at 2.3 the values the 2.3 pages do not have: NO-SOURCETABSTOP (U1), new SIGN values/modes (U1), COMP"opt" (U2), RECMODE"RMCOBOL" (U1), CHECKDIV ACOS/ISO2002 (4.0), DIALECT"ACU" (U1), NOPRINT-EXT (U1); each refusal tested at its place.
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time
- 2026-12-25 01:59 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0395's proposed areas.
- 2026-12-25 01:59 runtime-engineer: started; value_missing_at_level in options.rs (7 values/forms by product), unit test + interp micro_focus_values.rs written.

## Result

## Notes for others
- 2026-12-25 01:53 pm: dispatched; branch starts from t0399 tip c21f16f83 (T0399 ready-to-merge, batch 242).
