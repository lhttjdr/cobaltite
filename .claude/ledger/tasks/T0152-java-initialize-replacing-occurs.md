---
id: T0152
title: "Java: INITIALIZE REPLACING of an OCCURS item translates to code javac rejects (no index)"
owner: java-engineer
priority: 2
size: S
estimate_h: 0.4
actual_min: 8
progress: 80
state: review
worktree: ../koopa-rs-t0152-java-init-occurs
branch: t0152-java-init-occurs
depends: [T0143]
claims: [crates/cobaltite-java INITIALIZE translation]
evidence: [T0143 Result (b): INITIALIZE TB REPLACING ALPHANUMERIC BY W produces tb.setTe(w()) with no index]
commits: []
updated: 2026-12-22 19:07
---
## Brief

INITIALIZE REPLACING of an OCCURS item inside an area emits `tb.setTe(w())` without an index; javac rejects it, so Java gives no refusal message at all. Translate it per element (as run does), or refuse with a message; add the case to the Java cross-check. Branch from T0143's final tip.

## Time
- 2026-12-22 18:59 → 19:07 java-engineer (8 min)

## Log
- 2026-12-22 18:59 java-engineer: started; reading INITIALIZE translation in cobaltite-java
- 2026-12-22 19:02 java-engineer: cause: IR `initialize_by_moves` / `set_pointers_in` / `set_objects_in` (cobaltite-ir strings.rs) give each occurrence of an item in a table as a Place at its real address with only the target's subscripts; Java `path()` then writes no index (`tb.setTe(w())`). Literal REPLACING (Fill) of a non-area table already refuses with a message; area case writes bytes, fine.
- 2026-12-22 19:04 java-engineer: fix in statements.rs INITIALIZE: `element_of` rebuilds the missing subscripts as numeric literals from the address and the `Datum` (ir.data) tables, address reset to the first occurrence (Place invariant); refuses ("INITIALIZE with an item after BY of X, which is in a table, where the occurrence is not known") if no unique Datum or not at an occurrence start. Applied to MOVE, Point and SetObject of INITIALIZE. BYTE-MODE-MOVE check moved into `check_byte_move` (shared with the MOVE branch, unchanged logic).
- 2026-12-22 19:05 java-engineer: data.rs find_fields: record base now the lowest `address - offset` over places (those INITIALIZE places are after the start; previously last place won and could give base+n*stride, used by unset_numbers/FASTINIT lookup).
- 2026-12-22 19:06 java-engineer: tests added (not run, box down): programs.rs initialize_replacing_tables_by_item (4 programs, IBM+GC); files_and_calls.rs undefined_rest_of_area UINITT (the T0143 case, area with marks); pointers.rs initialize_tables_of_pointers (MF, DATA-POINTER BY in a table). cobc 3.2 -std=ibm on the first 3 programs of the new test: wxy42wxwxwxwxy42wxwxwx| / ***********wxy**wxwxwx| / -----------wxy42wxwxwx| + ---42------wxy42wxwxwx| (expected for the cross-check). Docs: java.md en/zh/ja. compatibility.md unchanged (defect fix inside the existing ◐ INITIALIZE row). progress 80% (code+tests+docs written; build/test pending).

## Result
Uncommitted in ../koopa-rs-t0152-java-init-occurs (box down; nothing built or run). Pre-review state.

- Changed: crates/cobaltite-java/src/statements.rs (INITIALIZE: `element_of`, `occurrences`, `check_byte_move`), crates/cobaltite-java/src/data.rs (record base = lowest), tests programs.rs / files_and_calls.rs / pointers.rs, docs/java.md + zh + ja.
- Not changed: compatibility.md (no support level change), cobaltite-ir (T0216 area).
- Test round (merge T0216's commit first; statements.rs may conflict in the Move branch of `operation` where `check_byte_move` was extracted):
  - `ec2.sh t0152-java-init-occurs 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
  - `ec2.sh t0152-java-init-occurs 'cargo test --locked --no-fail-fast -p cobaltite-java --test programs initialize_replacing 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'` (runs initialize_replacing and initialize_replacing_tables_by_item)
  - `ec2.sh t0152-java-init-occurs 'cargo test --locked --no-fail-fast -p cobaltite-java --test pointers 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  - `ec2.sh t0152-java-init-occurs 'cargo test --locked --no-fail-fast -p cobaltite-java --test files_and_calls undefined 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  - data.rs base change touches every program: also `cargo test --locked --no-fail-fast -p cobaltite-java --test programs --test starting_values --test micro_focus` (or leave to the batch's full run).
- Open: a refusal path (no unique Datum, e.g. a GLOBAL table used in a nested program) has no test yet.

## Notes for others

- 2026-12-22 18:59 pm: dispatched (user approved). Write with the box down, uncommitted; pre-review, then test in the next box round. Overlap: T0216 (uncommitted) edits cobaltite-java statements.rs and lowers INITIALIZE REPLACING under COMP as MOVEs in ir; merge its commit first in the test round.
- 2026-12-22 19:08 pm: written, uncommitted; pre-review dispatched.
