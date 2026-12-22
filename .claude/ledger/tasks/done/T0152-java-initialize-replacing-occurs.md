---
id: T0152
title: "Java: INITIALIZE REPLACING of an OCCURS item translates to code javac rejects (no index)"
owner: java-engineer
priority: 2
size: S
estimate_h: 0.4
actual_min: 30
progress: 100
state: merged
worktree: ../koopa-rs-t0152-java-init-occurs
branch: t0152-java-init-occurs
depends: [T0143]
claims: [crates/cobaltite-java INITIALIZE translation]
evidence: [T0143 Result (b): INITIALIZE TB REPLACING ALPHANUMERIC BY W produces tb.setTe(w()) with no index]
commits: [f88c7f43b, f226c8d85]
updated: 2026-12-22 19:35
---
## Brief

INITIALIZE REPLACING of an OCCURS item inside an area emits `tb.setTe(w())` without an index; javac rejects it, so Java gives no refusal message at all. Translate it per element (as run does), or refuse with a message; add the case to the Java cross-check. Branch from T0143's final tip.

## Time
- 2026-12-22 18:59 → 19:07 java-engineer (8 min)
- 2026-12-22 19:12 → 19:30 java-engineer (18 min)
- 2026-12-22 19:31 → 19:35 java-engineer (4 min)

## Log
- 2026-12-22 18:59 java-engineer: started; reading INITIALIZE translation in cobaltite-java
- 2026-12-22 19:02 java-engineer: cause: IR `initialize_by_moves` / `set_pointers_in` / `set_objects_in` (cobaltite-ir strings.rs) give each occurrence of an item in a table as a Place at its real address with only the target's subscripts; Java `path()` then writes no index (`tb.setTe(w())`). Literal REPLACING (Fill) of a non-area table already refuses with a message; area case writes bytes, fine.
- 2026-12-22 19:04 java-engineer: fix in statements.rs INITIALIZE: `element_of` rebuilds the missing subscripts as numeric literals from the address and the `Datum` (ir.data) tables, address reset to the first occurrence (Place invariant); refuses ("INITIALIZE with an item after BY of X, which is in a table, where the occurrence is not known") if no unique Datum or not at an occurrence start. Applied to MOVE, Point and SetObject of INITIALIZE. BYTE-MODE-MOVE check moved into `check_byte_move` (shared with the MOVE branch, unchanged logic).
- 2026-12-22 19:05 java-engineer: data.rs find_fields: record base now the lowest `address - offset` over places (those INITIALIZE places are after the start; previously last place won and could give base+n*stride, used by unset_numbers/FASTINIT lookup).
- 2026-12-22 19:06 java-engineer: tests added (not run, box down): programs.rs initialize_replacing_tables_by_item (4 programs, IBM+GC); files_and_calls.rs undefined_rest_of_area UINITT (the T0143 case, area with marks); pointers.rs initialize_tables_of_pointers (MF, DATA-POINTER BY in a table). cobc 3.2 -std=ibm on the first 3 programs of the new test: wxy42wxwxwxwxy42wxwxwx| / ***********wxy**wxwxwx| / -----------wxy42wxwxwx| + ---42------wxy42wxwxwx| (expected for the cross-check). Docs: java.md en/zh/ja. compatibility.md unchanged (defect fix inside the existing ◐ INITIALIZE row). progress 80% (code+tests+docs written; build/test pending).
- 2026-12-22 19:12 reviewer: pre-review: changes needed. (1) undefined.rs:221 `carry` (via undefined_after) still uses the IR place without the rebuilt subscripts: `watched_area`/`area_of` then give the first occurrence or no index, so UINITT marks TE(1) not TE(2), or javac rejects; apply `element_of` there too. (2) refusal path untested (GLOBAL table in a nested program: its ir.data has no Datum with area Outer). (3) cobc values only in the log, not pinned in an interp test. element_of exact for nested OCCURS and literal/variable subscripts; data.rs lowest base safe (other places sit at address - offset = base); check_byte_move a pure refactor; docs en/zh/ja fine.
- 2026-12-22 19:14 java-engineer: review fixes: (1) undefined.rs `carry` maps the target through `element_of` (marks land on the occurrence). (2) GLOBAL table in a nested program was refused (Datum only in the owner's IR) -> made exact: element_of looks in the owner program's ir.data for Area::Outer / OuterParameter. (4) ODO: item-BY INITIALIZE of a group with an ODO table is refused by the IR ("which is of variable length") in run and Java -> pinned; a table after an ODO table: MF NOODOSLIDE (default, MF.toml after-variable-table = stays) is exact, IBM/GC/ODOSLIDE refused by the IR before Java.
- 2026-12-22 19:22 java-engineer: probes on EC2: the refusal path of element_of is not reached by GLOBAL (now exact) nor by sliding tables (IR refuses first); kept as guard and pinned by a unit test of `occurrences` (offset not at an occurrence, beyond max, stride 0). Found a real MF case: FASTINIT (MF default) + table of groups with pointers + item after BY gave the generic "not supported in Java: <statement>"; now a clear refusal message, NOFASTINIT case cross-checked.
- 2026-12-22 19:28 java-engineer: T0216 not committed (branch tip = b508eb24b merge-base) -> tested without it. EC2: cargo check -p cobaltite-java --tests: 0 warnings; cargo check --workspace --tests: 0 warnings; cargo test -p cobaltite-java: all 19 binaries ok, 0 failed. Commit f88c7f43b. progress 100.
- 2026-12-22 19:33 reviewer: delta review f88c7f43b: PASS. 4 fixes real (undefined.rs:227 carry via element_of; occurrences unit test; cobc values pinned in programs.rs REPLACED_TABLES_SHOWN, re-measured RT3 `wxy|wxy|wx|wx|` and NIG `wwww|` with cobc 3.2 -std=ibm; ODO tests). GLOBAL lookup exact (items shared per source unit, owner IR Area::Own/Parameter, ambiguity refuses). Minor, non-blocking: statements.rs:393 FASTINIT message fires for any non-Fill op after copies, not only item after BY (e.g. INITIALIZE G X(1:2) with no pieces for G), still a refusal; after-variable-table refusal pinned for IBM only, not GC/ODOSLIDE; element_of's own refusal text untested end to end (as Result says).

- 2026-12-22 19:35 java-engineer: delta fix: FASTINIT message only for a MOVE with REPLACING (item after BY); others (e.g. INITIALIZE G X(1:2), MF) keep the generic refusal, test fastinit_without_a_group_to_copy_in. EC2 check -p cobaltite-java --tests 0 warnings; pointers 14/14, programs 29/29. Commit f226c8d85.

## Result
Commits f88c7f43b, f226c8d85 on t0152-java-init-occurs (tested without T0216, which was not committed yet).

- Code: crates/cobaltite-java/src/statements.rs (INITIALIZE: `element_of` incl. owner IR for GLOBAL, `occurrences` + unit test, `check_byte_move`, FASTINIT+item-BY refusal message), src/undefined.rs (`carry` uses `element_of`), src/data.rs (record base = lowest address - offset).
- Tests: programs.rs initialize_replacing_tables_by_item (cobc 3.2 values pinned + run==Java, IBM+GC), initialize_replacing_by_item_with_occurs_depending_on (IR refusal, run and Java), initialize_replacing_by_item_after_a_variable_table (MF exact, IBM refused); nested_and_shared.rs initialize_global_table_by_item (pinned wwww| + cross-check); files_and_calls.rs UINITT (marks into TE(2)); pointers.rs initialize_tables_of_pointers (FASTINIT refusal, NOFASTINIT cross-check); lib occurrences_from_offsets.
- EC2: `cargo check --locked --workspace --tests` 0 warnings; `cargo test --locked --no-fail-fast -p cobaltite-java` all binaries ok, 0 failed.
- Docs: docs/java.md + zh + ja. compatibility.md unchanged (defect fix in the existing ◐ INITIALIZE row; FASTINIT case was refused before too, only the message changed).
- Merge note: T0216 edits statements.rs; possible conflict in `operation()` MOVE branch (check_byte_move extracted) and INITIALIZE.
- Open: element_of refusal path has no end-to-end program reaching it (GLOBAL now exact, sliding tables refused by the IR); OuterBased areas would be refused. FASTINIT + item after BY with FILLER/pointers in a table is refused in Java (run executes it).

## Notes for others

- 2026-12-22 18:59 pm: dispatched (user approved). Write with the box down, uncommitted; pre-review, then test in the next box round. Overlap: T0216 (uncommitted) edits cobaltite-java statements.rs and lowers INITIALIZE REPLACING under COMP as MOVEs in ir; merge its commit first in the test round.
- 2026-12-22 19:08 pm: written, uncommitted; pre-review dispatched.
- 2026-12-22 19:31 pm: f88c7f43b verified (tested without T0216; conflict in statements.rs expected at the batch merge); delta review dispatched.
- 2026-12-22 19:35 pm: f226c8d85 verified; delta review PASS + message fix; ready-to-merge (statements.rs conflict with T0216 expected).
- 2026-12-22 20:33 pm: merged in batch 201, main ba4843f4d pushed.
