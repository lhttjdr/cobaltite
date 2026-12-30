# T1196 (c89387a6b), unit review: RETURN
U1 The semantics and lint crates whole (tests-for.py asks for it): flow, uses, calls, dataflow, model, data, cics are in no log.
U2 TLK-043 to 047, MDR-584 are `read` for compiled and Java: one three_ways run with the selection of tests-for.py.
U3 Users are not told: FIL001 now reports for `FILE STATUS G::ST` too (a lint that passed can fail); programs refused before now run; the graph loses a false read. `Affected` in the Result, guide en, zh, ja with a tested example.
U4 FLW001 leaves out EXEC CICS RETURN, XCTL, ABEND only without RESP and NOHANDLE: a test with them.
U5 Nine FML rows under "look at again" of the precheck: answer.

# Study, design and code review (a1d5df455deb60caa): study passed, design and code RETURN
C1 A true finding is lost (new): DAT008, `OF_MARKUP` in types.rs exempts every identifier inside `indicating` and `converting`: `… INDICATING C IS JSON NULL USING 'Y' AND 'N' IN K` with K in a table and C in none (d2.cbl), CONVERTING … USING K of another table (c1.cbl): main's check tells it, the branch does not, run refuses. Exempt only the item of the group, the indicator only where the dimensions are equal (LR 6.4 p. 387); a reason for CONVERTING and IGNORING.
C2 address_size.rs `moved()`: `is_part = first_below(to, "referenceModifier")` finds a modifier inside a subscript (d1.cbl).
C3 Programs refused before that now run (TLK-043 to 045, MDR-584): run, compiled and Java. MDR-584: `no` for Java for the digits of N (split the row). ODOSLIDE: a row with an item behind the table.
C4 The guide's list for FLW001: `STOP "WAIT FOR TAPE"` behind GOBACK is not told though it does something: **report it**; `without RESP and NOHANDLE` needs its test; the self-check line on only_ends.
C5 `or_insert` in uses.rs, return_code.rs: a graph case (PERFORM VARYING X … UNTIL PLUS1(3) = 4, the section sets X, the body shows it) or out.
C6 format-lint.tsv: FML-036 (old words of the guide), FML-049 (MAX-VALUE is on p. 19: 14-21 was right), the nine "look at again" lines answered.
Points P6 to P10 are in T1196-points.md. (U3: docs/using needs no page about programs that run now; what lint tells anew does.)
Programs: ~/.cobaltite/scratch-moved/T1196-review.
