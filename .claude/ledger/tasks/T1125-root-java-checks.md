---
id: T1125
title: Root 1: one list of checks for each operation in ir, matched without _ by run, compiled and Java
short: 根源：Java 的检查靠手写重复
state: running
priority: high
size: L
estimate_h: 12
owner: runtime-engineer
worktree: ../koopa-rs-t1125-checks
branch: t1125-checks
depends: [T1122, T0941, T0942]
claims: []
progress: 15
batch: 297
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 1. Joins T1116, T0995 and the rest of T1117.

- Holds T0995 (its file has rows and pages).

- Holds T1117 (its file has rows and pages).

## Slices

Design: `design/checks-of-operations.md` and `design/cases/checks-of-operations.tsv`. Hours are of an agent with its pool runs, from the 10 to 14 h of roots.md and the factor 0.5 of the last rounds. Each slice is merged alone.

| No. | Slice | Closes | h |
| --- | --- | --- | --- |
| 1 | Numbers: `Number` for all operations, ends and conditions; Java settles each (`assigned.rs`: held, never) or refuses; the probe of T1117 in `three_ways/generated.rs`; llvm notes and run's record compared for `Number` | the rest of T1117 | 3 |
| 2 | Undefined and unknown: `checks.rs`; `uses`, `condition_uses`, `end_uses`, `places`, `end_places` are filters; the lines missing in all three (LINAGE, ADVANCING, JSON GENERATE, pointers in conditions); run's record compared with the list (`flow/unlisted.tsv`) | CHK-002 to 005, 011 to 019 | 2.5 |
| 3 | Java takes `before` from the list at the operations of a statement, so also INTO and FROM of file statements | T0995, T0563 (WRITE FROM, the name in the message), CHK-001 | 2 |
| 4 | Passed, address and reach (end of the storage) where the bytes are read, conditions one by one; the 12 statements of `missing.rs` go; notes and record compared for them | T1118 u1, u2, u3, u5, u5b, u6, u9; T0778; CHK-006 to 009 | 3 |
| 5 | Subscript with its `Within` (T1116), count, part in the list; Java settles them; notes and record compared | what is left of T0563; CHK-010 | 2 |

No slice for the proof at the end: each proves its own check. Before 1, 4 and 5 refuse programs in Java: count over three_ways, tell in docs/using. Order: 2, 1, 3, 4, 5. T0943 is not closed (missing features).

## Cases

`design/cases/checks-of-operations.tsv`: CHK-002 to 005 and 011 to 017 three ways in `apps/cobaltite-cli/tests/checks_cases.txt` (run by `file_cases`), CHK-018 and 019 in `cobaltite-java/tests/sql.rs`. From the review of T0928: DAT-429, MDR-566. docs/using/other-results.md, program SHORTREC: `the_guide_on_other_results`.

## Log

- 2026-12-29 pm: takes over T0563 (brief: tasks/done/T0563-java-unknown-places-other-statements.md); its points are part of this task.

- 2026-12-29: design corrected after review 1. Slice 2 written, nothing compiled or run. Found: Java went on without a word after GO TO ... DEPENDING ON with a COMP-5 number which is not known, and named private-use characters for a CALL by a name which is not known; both corrected.

## Time

- 2026-12-29 14:22 → (open) runtime-engineer (slice 2: compile, test)

- 2026-12-29 14:03 → 2026-12-29 14:20 runtime-engineer (slice 2, then 1)
- 2026-12-29 13:13 → 2026-12-29 13:46 runtime-engineer (design only; most of it went into the correction of T0928)

## Result

Slice 2: uncommitted in the worktree, never compiled. Next on a machine, in this order: cargo check --tests of ir, interp, llvm, native, java, cli; cobaltite-ir lib; rules design_cases, docs_contents, manual_pages; cli file_cases (all of checks_cases first), data_cases DAT-355, DAT-429, directive_cases MDR-450, MDR-566, arithmetic_cases the_guide_on_other_results, flow_trace (gives unlisted.tsv its lines, each with a reason); java sql, files_and_calls, markup, messages_in_source_encoding, mf_hostfd, mf_record_locks; interp markup, cics, dli, sql, mf_hostfd, mf_record_locks, recording; then three_ways once to count which programs stop now.

Design in branch t1125-design (567e48f39, on t0928-on-java with batch295): `design/checks-of-operations.md`, ten cases. No code. design_cases, docs_contents, manual_pages pass.

## Notes for others

## Review 1 (RETURN)

By reading, plus trials with the old `target/debug` binary (Dec 29 00:53). I compiled and ran nothing of 61de52956 itself. No line holds up part 1.

**1. 6be3fab3b and 61de52956: PASS.**
- **calls-080, 178 to 181: they really stop, not only the row.** `java/src/calls.rs:1308` writes a `throw` with the words of `cobaltite_ir::passed` (47fb7e196, already in the base). The `yes` way compares status not 0, output and `--- told` (`call_cases.rs`, `fits`). The old binary still refused them as "not supported in Java", so the former `no` was stale.
- **MDR-217, MDR-465: true reason.** A literal subscript outside its table gets there only as 0 with RDW (`types.rs:1280`, `check_record_word`).
- **DAT-355: refused, and the crash is reproduced on the old binary** (DISPLAY, MOVE, INSPECT, STRING, ACCEPT, CALL, ADD). All reach the new refusal in `places.rs:76`.
- Note, one word false, `places.rs:77`: `01 A PIC X(2). 66 R RENAMES A.` crashed at the same place and is now told "an item of level 77". HRLHLHPDF40L allows level 01 too. Write "level 01 or 77" and add a case. C2 M1 R1 G0 U1. Next commit is enough.
- Note, no case: `T(Z)` with Z = 0 and RDW. `mf-directives.md:75` says Java stops; mdr-450 stops earlier, at `C(1, I)` with I = 3. Its words "has to be from 1 to 2" are not true with RDW (HRCDRHCDIR95). C3 M2 R1 G1 U2.

**2. T1125, 567e48f39: RETURN, small.** One list is the right cure for a forgotten check, but these are missing:
- `checks-of-operations.md:41-51`: no `Check` for the end of the storage (`beyond_parameter`, `beyond_address`; calls-061), nor for the composite subscript (`Within`: BOUND, NOBOUND, RDW). `Subscript(place, n)` "is in its table" is wrong for Micro Focus there (HRCDRHCDIR1H), and T1116 is to join. C6 M6 R5 G5 U5.
- Section 5 step 1 against CHK-007 to 009: `before` checks `Defined` for all places, so an undefined subscript of an UNSTRING target which is not reached stops the run, while a missing argument there does not. Say which is meant, with the page, and add a row. C4 M3 R2 G3 U4.
- `?` cells: section 9 does not name them and no CHK row has them. Unknown for `READ INTO`, `Switch`, `Call`/`Invoke`, `Leave`/`Stop` decides whether Java gives a wrong result without a word. Look at these before slice 2. `Allocate` and `Markup` can wait. C6 M4 R4 G3 U5.
- Section 4 has no line for CICS, DL/I, `XmlEvent`, SORT USING/GIVING, `Perform`, `Close`, though the match without `_` needs them all. C3 M4 R3 G4 U4.
- **Slices** (only in the task file): 1 to 4 are useful alone, 5 closes little. 6, the proof, comes last, so 1 to 5 rest on an unproved list: compare run's recorder and llvm's notes with the list in each slice, for its check. C3 M6 R3 G5 U5.
- Section 6: a program whose list does not match, or with a check left over in Java, is refused. Count over three_ways which programs run today and would stop, and name them in docs/using. For compiled programs a mismatch is our defect: say "internal error", not "not supported". C5 M3 R4 G3 U4.
