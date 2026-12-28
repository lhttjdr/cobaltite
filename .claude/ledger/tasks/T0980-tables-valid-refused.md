---
id: T0980
title: Tables and SORT: valid forms refused or stopped
short: 表和排序：正确写法被拒绝
state: review
priority: high
size: S
estimate_h: 8
owner: runtime-engineer
worktree: ../koopa-rs-t0980-tables-valid-refused
branch: t0980-tables-valid-refused
depends: [T0979]
claims: [crates/cobaltite-semantics (layouts, subscripts), crates/cobaltite-interp (SORT)]
progress: 70
started: 2026-12-29 07:11
updated: 2026-12-29
actual_min: 55
batch: 294
---

## Brief

The other defect rows of design/cases/tables-sort.tsv: first TABLE-047 (item behind a variable-length table under NOODOSLIDE), 013 and 014 (subscript e(i * j)), 146, 148, 179, 194 (SD with RECORD VARYING DEPENDING ON), 125 (missing USING file: USE procedure). Then check, which does not report 18 programs the others refuse, and the forms Java says it does not support yet.

## Cases

Rows of design/cases/tables-sort.tsv; each is run, compiled and in Java by `table_cases`.

Step 1, subscripts and NOODOSLIDE:
- 013, 014, 186: a subscript which is an expression; steps keep their decimals, the result is cut.
- 047, 339, 261: NOODOSLIDE, an item behind the table: the group has all occurrences.
- 260: OCCURS DEPENDING ON in another one without ODOSLIDE: refused (GUID-C0AA0079-7BA3-4751-8DDB-5B2578DA5EB6).
- new: subscript expression with a floating item, with `**`, and [GC] with decimals: each refused at its place.

Step 2, SORT:
- 146, 148, 179, 194: SD with RECORD VARYING DEPENDING ON: RELEASE takes the length from the item, RETURN sets it; also a qualified item.
- new: RELEASE with a length out of the range of the SD stops; GIVING to a file with a fixed length pads; [GC] stays refused.
- 125, 235, 236, 237: a file of USING or GIVING which cannot be opened performs its USE procedure (by file and by mode).
- 240: 16 in SORT-RETURN in that procedure ends the SORT.
- new: the procedure comes to its end without 16: stops, with what is not known; no USE procedure: stops as before.
- 241, 242, 243, 233: file SORT/MERGE in the declaratives, in an INPUT or OUTPUT PROCEDURE, a file twice in MERGE: refused by check and run. New: the same by PERFORM is not told by check, and stops when it runs.

Step 3, check: the table asks `check --json --for run` (docs/using/json.md); plain `check` does not tell what `run` refuses, by design. Not told: 136, 232, 234 (stops that depend on the data or on an open file).

Not taken up, still `defect`: 009, 055, 229 (NOBOUND, BOUNDOPT); 104 (SEQUENCE EBCDIC); 190, 191 (OCCURS UNBOUNDED); 196, 197 (SD LABEL/DATA RECORD with a qualified name: refused with a poor message); 215 (BS2000 SORT ... USING: a parse error instead of the refusal of the directive); 263 to 265 (INITIALIZE TO VALUE, TO DEFAULT, WITH FILLER); 199 is settled by T0984.

## Log

- 2026-12-29 08:42 Written, steps 1 to 3 as above. Nothing compiled or tested (no machine). Checked without cargo: rustfmt reads all changed Rust files, javac the Java runtime (without CobolSql, CobolDatabase), precheck commit and text ok. Progress 70: compile, tests and review are left.

## Time

- 2026-12-29 07:11 → 07:35 runtime-engineer (reading and measuring, no machine; end approximate, then T1014)
- 2026-12-29 08:11 → 08:42 runtime-engineer (no machine; written, with the review of T1014 and the rebase of T0984 in between)

## Result

- Snapshot, not tested: d7a5fd05d, detached, on 3cafe4cd1 (a632f396f + T0979/T0893 + T1014). Patches in ~/.cobaltite/patches/batch294/: `t0980-2-on-3cafe4cd1.patch` (this task), `all-with-t0980-on-a632f396f.patch` (with the tasks below it).
- Guide: docs/using/sort-files.md (en, zh, ja), test `sort_in_a_procedure_of_sort_as_the_guide_tells_hrlhlhpdfc04`. Rows TABLE-363 to 392 are new.
- Ran before and stops now: a file SORT or MERGE in the declaratives or in a procedure of SORT or MERGE, and a file twice in MERGE (MF, IBM, RM, ISO).
- First on a machine: compile (ir/sorting.rs, native lib.rs, semantics/sort_places.rs); options dump and unspecified lists; table_cases (336 and 337 in Java, 363 to 392), file_cases; golden full, semantics, interp and parser diagrams, as Cobol.kg changed; precheck.

## Notes for others

- Merge conflict to expect with T0989: `place_by_items` in ir/lower.rs and markup.rs.
- Open: a SORT in a program CALLed from a procedure of SORT is not looked at; a subscript with a negative intermediate result is computed, though the page calls it unpredictable; GIVING after a record outside the limits of the file ends the run, where the page goes on with the next file. Java does not support yet: SORT of a table, SORT-RETURN, places after ODOSLIDE, some rows of the count.
