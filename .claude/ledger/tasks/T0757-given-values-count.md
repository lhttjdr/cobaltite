---
id: T0757
title: Pro*COBOL - valid PL/SQL blocks with ":LO..:HI" or ":A-:B" are refused with a misleading message (bound)
state: planned
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
depends: [T0752]
branch: t0752-java-block-tables
---

## Brief

Found by the author of T0752, by reading, in Rust and Java: `given_values` counts `:k.COUNT` as a bind variable of its own. The variables after it are then matched with the wrong host items in the checks USQ051 and USQ056: a refusal or a warning names the wrong item, or is missing. Fix in both, with tests where `:k.COUNT` (and the other collection methods of a host table, if the guide allows them) stands before a CHARF item and before a table given NULL. Same tests in run and Java. Worktree koopa-rs-t0686-given-tables, on top of the uncommitted T0752.

## Time

- 2026-12-26 20:18 → 20:20 procobol-engineer (paused)

## Log

- 2026-12-26 20:17 pm: created from the report of T0752.
- 2026-12-26 20:20 procobol-engineer: paused for the probe of T0752; no file changed. Found so far by reading: `:k.COUNT` never reaches `given_values`, as `bound` (database.rs, CobolDatabase.java) takes `:V.COUNT` for one name, which no host variable has, and the statement is refused; my report was wrong there. What a program can reach is in `bound`: `FOR I IN :LO..:HI` gives the name "LO.." and takes `:HI` for its indicator, and `:A-:B` the name "A-", so that a valid block is refused with a misleading message.
- 2026-12-26 20:19 pm: paused for the measurements of T0752.
- 2026-12-26 20:26 pm: corrected by the author: :k.COUNT never reaches given_values; the reachable defect is in `bound`. After the rework of T0752.
