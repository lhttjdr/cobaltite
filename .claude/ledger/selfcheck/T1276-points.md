# T1276 design points (P1-P12) — from studies/T1276.md, feasibility-check and cases.md

- P1 Root: `cleared()`/`initial_values()` fill `Area::Own` data records only to `layout.total()` (crates/cobaltite-ir/src/lower.rs:2154, 2162-2164), not to `extents` (1965-1969) which holds the longer top-level REDEFINES. Fix fills to the record extent with `run.data-without-value`'s byte (DEFAULTBYTE; default 32).
- P2 Order: `memory` is built at lower.rs:976 after blocks are lowered (909), so cleared()/initial_values() can move below statements.
- P3 Rule sets: all by `run.data-without-value` (MF/RM/GC+spaces; DEFAULTBYTE 0/64/65 checked).
- P4 D1: NOBOUND keeps X"00": the NOBOUND-reaching detector must mirror Java's `find_reaching` (sem `leaves_its_table` + `self.program.uses`, which includes nested uses; sem leaves_its_table is also true where IR is_checked is set: `slides` Some for an ODO table with bytes after it, or `is_bits`, and for subscript arithmetic folded to a literal — add slides/is_bits checks or scan blocks via unknown::places/end_places).
- P5 Level 01 and 77 groups and nested GLOBAL groups: all tails filled; inner groups unchanged.
- P6 Numeric items in the tail follow the new bytes like any MF record: needs a case (e.g. PIC 9 in a longer REDEFINES tail).
- P7 Java keeps its page-following behaviour (T1257); `ir.memory` readers (areas.rs 777/794/867, data.rs 1258, assigned.rs 118, pointers.rs 595) unchanged; starting_values behind tests stay green.
- P8 A7 `first_of_external` is MF-only (GC+MF/RM surroundings return 0 for Spaces): left out per D3 EXTERNAL out of scope.
- P9 Affected: MF/RM/GC+spaces records with a longer top-level REDEFINES change X"00" -> run.data-without-value byte (SHS-150; the 3 lines in three_ways/differences.tsv go; shs-150-mf wrong flags go); Changed-results line; guide docs/using/other-results.md en/zh/ja + compatibility README row updated.
- P10 Rows: SHS-150 updated + new SHS-171..190 (registered); every row with a test in the stated ways; matrix.
- P11 Docs/design: design/shared-storage.md:212-214, design/cases/shared-storage.tsv, design/mf-file-names.md unaffected; evidence page HRCDRHCDIR2L cited.
- P12 Size 2 h; precheck on the final commit vs main; no new warnings.
