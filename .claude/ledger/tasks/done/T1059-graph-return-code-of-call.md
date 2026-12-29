---
id: T1059
title: Data flow - a CALL sets RETURN-CODE
short: 数据流：CALL 设置 RETURN-CODE
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1059-t1031
branch: t1059-t1031
depends: [T1021]
claims: [crates/cobaltite-semantics (data flow), crates/cobaltite-graph]
progress: 100
batch: 296
---

## Brief

From T1021 (row MLT-067 in tasks/T1021-*.md): the data flow of a CALL does not say that RETURN-CODE is set, neither for library routines nor for programs. Rule per dialect with its page, unknown where the program is not known, graph and lint tests.

## Log

- 2026-12-29 11:47 pm: written, joined into the data flow tree of T0880 (agent aee1f359a2476d442).

- 2026-12-29 11:44 runtime-engineer: code, cases, tests, docs (3 languages) and design written in koopa-rs-t1059-t1031, uncommitted, one worktree with T1031; nothing compiled or tested; waits for a machine. On it: also regenerate the fixtures tests/graph/*/expected.jsonl

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:11 → 11:17 runtime-engineer: pages, measurements and design
- 2026-12-29 11:37 → 11:43 runtime-engineer

## Result

The graph has RETURN-CODE as a DataItem with `special_register`, where a program names it: a CALL without RETURNING writes it in every dialect (pages in the head of crates/cobaltite-semantics/src/return_code.rs), not the logic routines of Micro Focus and a call convention with bit 2; `return-code` in `unknown` for routines whose page is not executed, SQLLIB, OpenTP1, DL/I, MQ. `check`, `lint`, run and flow-trace are untouched. Open: the other special registers; PROGRAM-STATUS of NetCOBOL, the same register (Language Reference V11.1, 2.3.12), is no name which the model knows; LE services of IBM are taken as any CALL.

## Cases

DFL-585 to 601 of design/cases/dataflow.tsv, MLT-067, and the test return_code_of_a_call_3021_3_602_50 (Fujitsu, Hitachi).

## Notes for others

## Review 1 (RETURN)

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

## Review 2 (PASS)

dee7a0a71:
- **T0880, T1059, T1031, T1029: PASS.**
- **T0987: RETURN, docs only.** The guide leaves out programs with `platform = "unix"` which now silently get another result.

I read the code and tried a few programs with main's older binary. I did not compile or run the new commit. The task file says golden, three_ways, NIST and whole crates were not run.

**1. Points of the last return: all five answered**
- **DEPENDING ON (DFL-768, 769):** a write of the group ends earlier writes only up to the least number of occurrences. With the count item in the group it ends all. Both follow HRLHLHPDF40F.
- **MOVE nested in ON SIZE ERROR, AT END or WHEN (DFL-770, 771):** only the statement of the use itself is looked at. By reading, `ADD T(1) TO T(2)` keeps its read of T(1), but it has no row.
- **CEE… with OMITTED (DFL-772, 773):** the earlier value stays possible. The PDF of the 6.4 Programming Guide has the sentence ("not altered if the service is…").
- **EXEC SQL for IBM (DFL-774 to 776) and an unknown where the register is not named (DFL-775, 777):** both are in the code and in the English graph docs.
- **MDR-570 to 574:** the double ids are gone.

**2. Changed expectations: each rests on its page, not on our output**
- **DFL-082, 360, 361 and `literal_dynamic_sql`:** p. 509, "After execution of SQL statements, the content of the RETURN-CODE special register might not be valid". I found that sentence in the PDF.
- **DFL-637, 764 (`update`):** HRLHLHDPF602 (ED 2.1 en) says the storage of the returning item "is allocated in the activating source unit". DFL-076 has the same for INVOKE.
- **Tests in graph.rs:**
  - `mq_calls`: the code cites the MQ reference, p. 201. I did not open that page.
  - `json_after_a_variable_table`: "at the start of the operation", HRLHLHPDF40F.
  - `tables_and_columns_left_out` only filters `return-code` out; DFL-774 to 777 cover it.
- **The two REACHES:** both were false. In data.cbl elements 1 and 2 are different bytes. In kills.cbl `MOVE … TO BUF` writes all 8 bytes in between.

**3. T0987 and T1029: what the guide tells**

Without `platform`, docs/using/directives.md:733-736 tells who, the message and the remedy. T1029 is told too, and a guide test runs its remedies.

**Point 1 (holds up): `platform = "unix"` without `P64`.** Line 733 names only longer groups, 18 digits in `DISPLAY` and `LITVAL-SIZE`. Two silent changes are missing in en, zh and ja:
- **`CALL "S" USING RETURN-CODE` with a parameter `PIC S9(9) COMP`:** the called program now gets 0 for a small value. With 4 bytes it got the value. The author's own row MDR-531 says so ("the high 4 bytes, 0 for a small value").
  - The result is right by HRCDRHCDIR5S.
  - To do: describe the parameter as `PIC S9(18) COMP`, or set `NOP64` or `RTNCODE-SIZE"4"`.
- **`MOVE RETURN-CODE TO` a `PIC X(9)`:** gives `000000000` where it gave `000000012`. I tried value 12 on the older binary, with and without `$SET P64`. Line 735 tells this only for programs without `platform`, and there is no warning with one.
  - To do: move it to a numeric item first.
- **Correction:** add both to "Who gets another result" with old, new and remedy, each with a tested example.
- **Marks:** C 4 (the guide leaves out a silent change), M 0, R 6 (special MF form), G 0, U 6 = 30. The score is low, but the rule on `Affected` sends such a report back. It is a few lines.

**Point 2 (does not hold up): `cobaltite java` refuses every PERFORM VARYING RETURN-CODE without a platform** (java/src/statements.rs:2095).
- Yes, this is valid code refused. `PERFORM B VARYING RETURN-CODE FROM 1 BY 1 UNTIL RETURN-CODE > 3` was translated before to a plain, right loop. `run` still executes it and stops only beyond 4 bytes.
- It is refused at translation, with a clear message and a test, and the guide names it. It says "set the platform" only for the MOVE before it, so put the remedy behind this sentence too.
- **Better later:** compare in each round, as `run` does.
- **Marks:** C 6, M 0, R 6, G 0, U 6 = 36.

**Point 3 (note): MDR-570 claims too much.** It lists PERFORM VARYING with `yes` for Java, which refuses it. It also has `yes` for compiled, but the three compile programs named cover characters, a function and SET. Give PERFORM VARYING a row of its own.
- **Marks:** C 0, M 0, R 6, G 0, U 6 = 18.

**Point 4 (note): `LITVAL-SIZE` "is refused" has no remedy of its own in line 733.** Say: take it out, or `NOP64` for 32-bit programs.
- **Marks:** C 0, M 0, R 6, G 0, U 6 = 18.

**Proposed line for cases.md:** "A default that changes with the platform: list what changes silently for those who have set the platform (arguments by reference, moves to shorter items), not only what is refused for those who have not."

No older defects for found.md. I changed no project file.
