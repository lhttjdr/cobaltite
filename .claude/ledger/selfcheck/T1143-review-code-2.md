# T1143 code, review 2: RETURN (one sentence of the guide holds; no fault found in the code)
Read: the change since review 1 (index and working tree of t1143-forms against T1142). "main" = target/debug/cobaltite of 12-30 12:41 and cobc 3.2, tried; the new code is read, not run. Programs: `~/.cobaltite/scratch-moved/T1142-review/r2/`.

## Holds the run
1. **numbers.md (en, zh, ja), GnuCOBOL: "Describe the items as `PIC 9(n) COMP-5`" is wrong with the same n and moves the record.** Measured with cobc 3.2 and main alike (gcs.cbl): X(2) has 2 bytes and 9(2) has 1; X(4) 4 and 9(4) 2; X(8) 8 and 9(8) 4. The items behind it move, and the greatest value is another.
   - Right are the digits of docs/dialects/gnucobol-layout.md: X(1) to X(8) as 9(2), 9(4), 9(7), 9(9), 9(12), 9(14), 9(16), 9(18). Example: `PIC X(2) COMP-5` as `PIC 9(4) COMP-5`.
   - The remedy has no test: add the pair 9(4) to the guide test or to a row beside NUM-725. Cause: `refusal`, a remedy which was not tried.

It is words and one test only: when they are in both worktrees and I or the PM have read them, nothing of T1143 holds the run.

## Review 1
- Point 1, GC PIC X(n) COMP-5: answered. `Program::is_number` asks `run.comp-5` = "wraps", which only Micro Focus has, and the lowering asks the same function. For GC the pair stays left out as on main: NUM-725 `defect`, T1253.
- Point 2, overflow: answered (NUM-726, 727; guide and other-results; both ways out in the guide test).
- Point 3, groups: answered; the list has all six kinds in the three languages.
- Point 4, INITIALIZE: answered (MUF-401, uses, graph and run).

## Binding for the commit, does not hold the run
- `initialize.rs`: INITIALIZE without REPLACING now surely sets BINARY-LONG and the like, in every dialect (`Maybe` before). It is right, but `uses`, the graph and lint can change for programs without functions. Name it under `Affected` and in the commit message; MUF-401 has only REPLACING: one line for the plain form.
- Fujitsu, Hitachi, ISO: the line in the design on `uses` and graph (table of review 1), if it is not there yet.
