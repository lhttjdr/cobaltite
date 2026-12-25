---
id: T0643
title: "Pro*COBOL ANSI descriptors: an INDICATOR host variable of PIC S9(4) COMP-5 is refused"
owner: manual-researcher, then procobol-engineer
priority: high
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0561
claims: crates/cobaltite-ir/src/sql.rs (ansi_number_host), CobolSql.java, interp/tests/sql/cases.rs, docs/using/input/sql.md
---

## Brief

Seen in T0561. The guide names only COMP (10.2, 10-3, 10-4), but on byte-swapped platforms (Red Hat x86_64, the downstream system) host variables are COMP-5, and the option COMP5 converts COMP. Check what the guides (all versions, platform guides, option COMP5) say for the other host variables of descriptors (VALUE, COUNT, LENGTH, RETURNED_LENGTH) too, then accept or refuse with the page.

## Time

## Notes for others
- 2026-12-26 04:40 pm: created from T0561.
