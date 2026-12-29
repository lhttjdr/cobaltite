---
id: T1031
title: Graph: JSON and XML statements read the count item of a variable table
short: 图：JSON/XML 未记录计数项读取
state: review
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1059-t1031
branch: t1059-t1031
depends: [T0989]
claims: [crates/cobaltite-graph, crates/cobaltite-semantics]
progress: 75
batch: 295
---

## Brief

JOD-035: the graph does not show the item of DEPENDING ON as read by JSON GENERATE, JSON PARSE and XML GENERATE. Rows first; look at the other statements with a group that holds such a table (MOVE, DISPLAY, WRITE, CALL USING, SORT) in the same go.

## Log

- 2026-12-29 11:47 pm: written, joined into the data flow tree of T0880 (agent aee1f359a2476d442).

- 2026-12-29 11:44 runtime-engineer: code, cases and docs written in koopa-rs-t1059-t1031 beside T1059, uncommitted; nothing compiled or tested; waits for a machine

## Time

- 2026-12-29 11:43 → 11:44 runtime-engineer

## Result

In the graph every statement which uses a group with a table with OCCURS DEPENDING ON reads the item of DEPENDING ON, implicitly (HRLHLHPDF40F): MOVE, DISPLAY, WRITE, STRING, JSON, XML, CALL BY CONTENT, SEARCH and SORT of the table; not where the item is in a group that only receives, nor BY REFERENCE. `check` and `lint` are untouched. Open: an item behind such a table, whose place the count tells with ODOSLIDE.

## Cases

JOD-035, DFL-064 and 204 are ok now; new DFL-603 to 606.

## Notes for others

## Review 1 (PASS)

Data-flow tree (three patches of 12:09, base b810e5993), by reading. The new code was not compiled or run by me. Where I say "tried", it is main's older binary, on two small programs of mine.

**Verdicts: T0880 RETURN. T1059 RETURN. T1031 PASS, subject to its tests. T0987 and T1029: nothing new, their last reviews hold.**

**T0880: edges that disappear**
1. **An earlier element is lost after a MOVE to a group with DEPENDING ON.** This was already so before the tree. The new rule "a write ends the bytes to which it surely gives a value" makes the docs wrong here.
   - Program: `01 OG. 05 OE PIC X OCCURS 1 TO 3 DEPENDING ON OC.`, OC outside the group. `MOVE "C" TO OE(3). MOVE 1 TO OC. MOVE X TO OG. MOVE 3 TO OC. DISPLAY OE(3).`
   - Tried: MF, GC and IBM all show `C`, so the first MOVE must reach the DISPLAY. In main's graph only `MOVE X TO OG` does.
   - By reading, the tree keeps this: `whole` (`crates/cobaltite-graph/src/data.rs:577`) looks only at OCCURS on the item and around it, so all bytes up to the maximum count as sure.
   - `initialized_runs` in `pieces.rs` already handles this for INITIALIZE (`o.variable`). MOVE needs the same, except where the count item is in the receiving group (HRLHLHPDF40F: greatest length). DFL-204 does not cover it; add a row.
2. **New in this tree: a read is lost in a MOVE nested in an arithmetic statement.** `is_one_place` (`pieces.rs`) uses `ancestor`, which does not stop at the inner statement.
   - Program: `MOVE 7 TO T(1). ADD 5 TO N ON SIZE ERROR MOVE T(1) TO T(2) END-ADD. DISPLAY T(2).`
   - The MOVE is below `addStatement` (seen in the parse), so its read is narrowed to T(2) and the edge from `MOVE 7 TO T(1)` goes. Main's graph has that edge.
   - The same holds for SUBTRACT, MULTIPLY and DIVIDE, and for NOT ON SIZE ERROR.
   - Fix: look only at the statement the use belongs to, as `uses::path` does. DFL-610 has only the MOVE by itself; add this row.

**T1059: RETURN-CODE**
3. **A Language Environment service with OMITTED ends the earlier value.** `sets` in `return_code.rs` gives `Always` for every `CEE…` name except CEETDLI.
   - Enterprise COBOL 6.4 Programming Guide p. 789-790: with OMITTED for the feedback code RETURN-CODE "is not altered if the service is unsuccessful"; without OMITTED it is always set to 0.
   - So `MOVE 8 TO RETURN-CODE. CALL "CEEDAYS" USING … OMITTED. GOBACK.` loses the edge from the MOVE. It should be `Maybe`. The task lists these services as open; the docs do not.
4. **EXEC SQL in an IBM program is not told as unknown.** Same guide, p. 509: after SQL statements RETURN-CODE "might not be valid". p. 519 says the same for SQLIMS, and the ECI section says "unpredictable". The graph lets the earlier MOVE reach GOBACK with no `return-code` in `unknown`.
5. **The unknown is lost in a program that does not name the register.** `untold` is filled only where it is named, so `CALL "SQLADR" …  GOBACK.` has plain `sets_return_code: true` and `hands_on_return_code: true`. A reader that follows `CALLS`, as the docs advise, takes an unpredictable value as known. The docs state the limit, but the CALL should carry `return-code` in `unknown` there too.

MF contained programs: the register is taken as shared and told as `unknown: ["register"]`. DFL-634 covers it, and I found no gap.

**T1031:** the read of DEPENDING ON is right by HRLHLHPDF40F, including the count item inside a group that only receives (DFL-603 to 606, 618, 619, 625).

**FORMAT 24:** the constant and the format pages agree in en, zh and ja. The 23 to 24 table is there, and I compared it in en and zh: same rows. The new `unknown` values are named for readers of format 23. After the fixes, correct "A CALL writes it … and ends what was there" and the DEPENDING ON sentence in all three languages.

**Which programs stop now, and does a page call it an error?**

| Task | Stops | By the page |
| --- | --- | --- |
| T1029 | MF with ODOSLIDE or ODOOSVS, count item behind a variable table or behind its own | Yes: HRLHLHPDF40F, "must have a fixed location", general rule 3, data-name-1 |
| T1029 | Without ODOSLIDE | Nothing stops; `check` warns |
| T0987 | MF without `platform`, where the size of a pointer or RETURN-CODE shows; RETURN-CODE beyond 4 bytes stops at its statement | No error by a page. The default depends on the system (HRCDRHCDIR92), so it is refused as not known |
| T0987 | `platform = "unix"` with LITVAL-SIZE | No error by a page. Neither page tells which counts (HRCDRHCDIR47, HRLHLHPDF804) |

The guide says who, the message and the remedy for both tasks. The `NOP64` asked for in `java/tests/objects.rs` is there.

**Before the merge**
- MDR-556 to 560 are still double with T1006, by the task file.
- All `ok` rows are expected values, not seen ones. In the regenerated `expected.jsonl`, read every `REACHES` that goes away against a row.

**Proposed lines for cases.md**
- "A helper that asks for the statement around a name: try it with that statement nested in ON SIZE ERROR, AT END or WHEN of another one."
- "A write of a group ends earlier writes only for the occurrences that DEPENDING ON counts at that time."
