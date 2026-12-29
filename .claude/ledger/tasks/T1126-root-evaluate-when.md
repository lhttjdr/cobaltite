---
id: T1126
title: Root 4: subscripts and senders are found when the page says: each operation says once or late (held.rs of T1046)
short: 根源：下标求值时机不统一
state: running
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t1126-evaluate-when
branch: t1126-evaluate-when
depends: [T1122, T1046]
claims: []
progress: 20
batch: 297
commits: [420d9d549]
started: 2026-12-29
updated: 2026-12-29
actual_min: 25
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 4.

## Log

- 2026-12-29 22:18 pm: step 1: design and case table, reviewed before the code.
- 2026-12-29 22:40 runtime-engineer: step 1 written, 420d9d549: design/evaluate-when.md, design/cases/evaluate-when.tsv (WHN-, 69 rows: 26 defect, 43 no-test). Tried with cobaltite.296 `run` in MF, IBM, GC, the main defects in ISO:1985 and RM too, Java for most, cobc 3.2 for GC. Compiled programs only read: here each ends with "the program cannot be started", or does not link (`cbl_move_to_ibm`), as the runtime library beside cobaltite.296 does not match it.

## Time
- 2026-12-29 22:15 → 2026-12-29 22:40 runtime-engineer, 25 min (step 1)

## Result

Step 1 (commit 420d9d549). The cause: one statement becomes several operations, and each finds the operand again.

Wrong now:
- All dialects: MOVE of an item with a subscript to receivers of several kinds (WHN-001 to 006); refused though valid: sender and subscript in one record (WHN-010).
- MF: TRUNC"ACU" stores COMP-5 receivers last (WHN-007, 008).
- MF, IBM, ISO 1985, RM: SET TO, UP BY, DOWN BY with several receivers (WHN-050 to 053); ADD and SUBTRACT CORRESPONDING (WHN-023 to 025); SEARCH VARYING (WHN-073); INITIALIZE ... BY item (WHN-060).
- GC: ADD, SUBTRACT, MULTIPLY, DIVIDE with one item sent (WHN-030 to 036); INITIALIZE ... BY literal (WHN-061).

Slices, each under 2 h (rough: about 1 h each, most of it pool tests):
1. `when.rs` with both matches; MOVE; TRUNC"ACU" and RETURN-CODE in the order of the statement.
2. SET TO, UP BY, DOWN BY, objects; rule `run.sender-subscripts` with the value of GC.
3. ADD and SUBTRACT CORRESPONDING, SEARCH VARYING, INITIALIZE.
4. GC: arithmetic with one item sent.
5. STRING, UNSTRING, INSPECT, RETURNING asked at the same place, results as now; screens, XML, JSON, DL/I, ALLOCATE looked at; one generated program for each statement in `three_ways/generated.rs`.
Slices 1 to 4 change results: guide (en, zh, ja), compatibility tables, evidence and `Changed-results:` lines go with each.

For the reviewer, as no page says it outright:
- INITIALIZE: identifier-1 once at its turn, the item after BY for each implicit MOVE.
- ADD and SUBTRACT CORRESPONDING and SEARCH VARYING for MF: once by the general rule of ANSI IV-18, as for RETURNING.

## Notes for others

- GC: `MOVE FUNCTION LENGTH(S(1:I)) TO I J`, I = 2: cobc gives 55, `run` 22. GC: `SET IA IB TO IA + 1` runs, cobc refuses it. Neither is in the table.

## Review 1 (PASS)

T1126 design, 420d9d549: **GO WITH CHANGES** (points 1-5 before the code, the rest with it). I tried `run` (296) and cobc 3.2. I did not try Java, compiled programs, or WHN-006, 009, 017, 024, 025.

**Defect rows.** WHN-001, 003, 004, 005, 010 are confirmed: the pages say it (HRLHLHPDFA02, IBM p. 401, VI-103) and today's output is wrong or refused in MF, IBM and GC (001-005 in ISO 1985 too). 007 and 008 are confirmed for MF. 023, 050-052 and 073 are wrong today in MF, IBM and ISO 1985. 030-036 are confirmed with cobc `default`, `ibm` and `mf`. 031 also holds for COMP, COMP-5, COMP-3, ROUNDED and SIZE ERROR; add those as rows. 005 is 3333 in cobc too: add GC.

1. **A held sender loses URR061.** `add()` runs `check_shared` on the operation it gets, and a hidden item shares nothing. `MOVE C(I) TO I G D(I)`, D redefining C, C(2) = 2, must still stop at D(I) (docs/using/overlapping-operands.md). Step 5 covers only held subscripts. Keep the original place for `Shares`; add rows for MF and IBM.
2. **"Does not compile without an answer" holds for a new `Operation` only.** `Lowerer::add(operation, node)` takes no `Statement`, and there are about 130 `self.add(` calls, so a new or forgotten statement compiles. Make `add` require the statement and role, or check the finished list: no later `Once` operand depends on an earlier change. Also, as I know the clippy lint (not run), it does not look at a match on a tuple `(statement, role)`: nest the matches.
3. **INITIALIZE, WHN-060 and 064, is `unsettled`, not `defect` / a fixed result.** HRLHLHPDF90B, IBM p. 352 and VI-93 say only "as though a series of implicit MOVE". Read as for MOVE CORRESPONDING, GE(I) is found for each item (223256); by IV-18 it is once (223456). The design takes "once" for identifier-1 and "each" for BY from the same sentence. No page, older manual or example I found decides it. Register a point, only where the subscript really is in what is changed. 062 and 065 rest on the same reading. WHN-063 (each identifier-1 at its turn) is sound: the order rule, and ISO CD 2009 / FCD 2010, 14.9.19 rule 3, "as if a separate INITIALIZE" (support only).
4. **ADD/SUBTRACT CORRESPONDING and SEARCH VARYING once: sound, no point needed.** IBM p. 67 and IV-18 have the general rule, and pp. 295 and 437, VI-124/125, HRLHLHPDF802, FC08 and FC01 make no exception. For MF it is ANSI only, as decided for RETURNING. Record that search in docs/evidence/README.md; it is there only for RETURNING.
5. **How a value is held is not said.** `item_held` makes a binary number, which loses invalid digits, signs and half bytes that a group receiver must get. Hold the bytes with kind, size and ODO length. Rows: sender signed DISPLAY, COMP-3, edited, non-numeric contents, large group, undefined item.
6. **`Write`, `Rewrite`, `Release` are not `Single`.** FROM is a MOVE, then the statement (HRLHLHPDFC0E, ANSI WRITE rule 3). `WRITE R FROM W AFTER ADVANCING N LINES`, N in R: `run` gives the 3 lines of the new N, which is right. A general "once" would break it. Row needed.
7. **Other missing rows:**
   - READ INTO T(K), K the RELATIVE KEY or the DEPENDING item of the record
   - CALL BY CONTENT / BY VALUE T(I); INVOKE arguments and RETURNING (in the design, no row)
   - MOVE, ADD and SET with a LINKAGE or based sender or receiver
   - "does not apply" with a reason: SORT/MERGE, START, READ KEY, GENERATE (SOURCE, SUM), EVALUATE
   - EXEC SQL: "no case can arise" is shown for Pro*COBOL only (7.3.1.1); Db2 and OpenESQL need a page or "not looked at"
8. **WHN-010:** when the refusal goes, a sender which overlaps a receiver must still meet URR061 for MF and IBM. For ISO 1985, VI-69 calls it undefined, and `MOVE X TO I G C(I)` with X on C(1) runs there today. Row for each.
9. **Changed programs:** no valid program should stop, except by point 3. Results change silently for SET, ADD/SUBTRACT CORRESPONDING, SEARCH VARYING, MOVE (all) and GC arithmetic. The design names no guide page: add old and new with a tested example (en, zh, ja) and `Changed-results` lines.
10. **One place for the three ways:** true for what the lowerer holds. Until section 7 is done, Java `sent.rs` (`is_taken`) and RETURNING in all three still decide. `done()` only claims what the executors do: each arm with several places needs a three-ways test; many rows are only `read`.
11. **Speed:** a MOVE with one receiver and one operation gets nothing added, only a check when lowered. Cost comes with several receivers: step 4 splits grouped ones, and `can_share` holds for every LINKAGE item. Split and hold only on a dependency.
