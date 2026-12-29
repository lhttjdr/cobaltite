---
id: T0980
title: Tables and SORT: valid forms refused or stopped
short: 表和排序：正确写法被拒绝
state: merged
priority: high
size: S
estimate_h: 8
owner: runtime-engineer
worktree: ../koopa-rs-t0980-tables-valid-refused
branch: t0980-tables-valid-refused
depends: [T0979]
claims: [crates/cobaltite-semantics (layouts, subscripts), crates/cobaltite-interp (SORT)]
progress: 100
started: 2026-12-29 07:11
updated: 2026-12-29 12:48
actual_min: 55
batch: 295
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
- 2026-12-29 12:48 PM: closed, in main with af483a839, e328ef310.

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

## Review 1 (RETURN)

T0980 (d7a5fd05d): RETURN, 3 must-fix. By reading: the new code was not compiled or run. "Ran" = small programs on the older main binary.
**Must-fix**
1. COMP-1/COMP-2 keys: crates/cobaltite-ir/src/sorting.rs `floating_key` refuses them by default as UAR001, but the page settles it. HRLHLHPDFC04 (rules for all formats, ED 2.1 en, 10.0 and 11.0 ja): "KEY data items can be floating-point items … If the KEY data item is internal floating-point, the records are sorted in numeric order of key values". HRLHLHPDFA01 says the same for MERGE; so do lrpdfc and lrpdfa of NX 3.1. So valid MF code stays refused, and TABLE-101 went from a defect expecting "-1.5 0.5 2.5." to an expected refusal. Accept it without UAR001 for file SORT, MERGE and table SORT; correct TABLE-101, 390 and the design. The `Floating` branch in runtime sorting.rs already orders by value; Java needs it or a "not yet".
2. A procedure left by GO TO: `return s1 at end go to m2`, with m2 outside the range and `sort s2 …` there. This ran to its end under MF and IBM (ran). Now `sort_begin` stops it with `nested_text`, as S1 was never ended. The pages support the stop (the range includes GO TO), but the idiom is likely in old code and nobody is told: sort-files.md (en, zh, ja) names only PERFORM, and no row has it. Add the guide line with old, new and remedy, plus a row in the three ways. Do the same for a procedure left by GOBACK, then a second CALL which sorts another file.
3. NOODOSLIDE, lower.rs `slides`: the early return through `is_at_end` still gives a group a varying length when the table is last in it but something follows the group. `01 r. 03 a. 05 t pic x occurs 1 to 5 depending on n. 03 b pic x.` with n = 2: DISPLAY a shows `[12]` (ran; that branch is unchanged). The sentence the patch quotes from HRLHLHPDF40F says "all group items containing the table" have the maximum, so 5 characters. Correct it, or show the page that limits the sentence; add a row either way.
**Minor**
4. The guide claims the stops for MF, IBM, RM and ISO:1985. MERGE with a file twice is tested only for MF and RM, the declaratives only for MF. Add IBM and ISO:1985 for both, and RM for the declaratives.
5. Subscripts: no row for an expression whose result is 0 or above the bound, none for an index-name in one (`E(IX * 2)`), and no accepted one for GC, though the design says cobc gives the same.
6. Java differs from run for MF: run puts the file's mode back after SORT (`with_mode_of_sort`), Java's `keepsModes` keeps INPUT or OUTPUT. A READ of that closed file afterwards performs `USE … ON INPUT` in Java, not in run. Neither has a page or a row.
**Right by reading**: IBM, RM and ISO<2002 subscripts; ODOSLIDE; RELEASE and RETURN lengths; choice of the USE procedure; the static search (a PERFORM after the SORT is not taken for its procedure). MF, IBM p. 396 and 453, RM p. 346 and 410 and the 2001 ISO draft support the refusals; I did not open X3.23-1985. Cobol.kg: only `DEPENDING ON x IN/OF y` parses differently. The three guides agree in the parts I compared (table and notes).
cases.md: "a procedure of SORT left by GO TO or GOBACK, then another SORT"; "a group which ends with the table, followed by an item outside it"; "before a point is called unsettled, read the syntax rules of that statement's own page".

### Answer to review 1 (in the joined tree, patch 04)

- 1: a key of COMP-1 or COMP-2 sorts and merges by its value for Micro Focus, no UAR001; TABLE-101, 390, 393. Java orders the keys of files too; SORT of a table stays "not yet" there.
- 2: the stop stays. sort-files.md (en, zh, ja) has a section with old, new and remedy, tested in the three ways for MF and IBM (`sort_after_a_procedure_left_by_go_to_as_the_guide_tells_hrlhlhpdfc04`); TABLE-394 to 397.
- 3: corrected: with NOODOSLIDE a group which has something behind it has its greatest length; TABLE-398 to 402; occurs-count.md has a section, tested (`groups_with_something_behind_as_the_guide_tells_hrlhlhpdf40f`). New refusal: an occurrence which itself holds an OCCURS DEPENDING, without ODOSLIDE (TABLE-403; ran before).
- 4: TABLE-404 to 408. 5: TABLE-409 to 412. 6: measured with cobc 3.2: after SORT a closed file has the mode of SORT; run and compiled do so for GC now, as Java did; TABLE-413.
- Snapshot, not tested: 1a5363d84f55fa1bd5fd4f5c77deddeab6272999~1 (this task), 1a5363d84f55fa1bd5fd4f5c77deddeab6272999 (the whole tree). Patches and list of tests: ~/.cobaltite/patches/batch294/join-tables/.
