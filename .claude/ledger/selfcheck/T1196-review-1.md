# T1196 (c89387a6b), unit review: RETURN
U1 The semantics and lint crates whole (tests-for.py asks for it): flow, uses, calls, dataflow, model, data, cics are in no log.
U2 TLK-043 to 047, MDR-584 are `read` for compiled and Java: one three_ways run with the selection of tests-for.py.
U3 Users are not told: FIL001 now reports for `FILE STATUS G::ST` too (a lint that passed can fail); programs refused before now run; the graph loses a false read. `Affected` in the Result, guide en, zh, ja with a tested example.
U4 FLW001 leaves out EXEC CICS RETURN, XCTL, ABEND only without RESP and NOHANDLE: a test with them.
U5 Nine FML rows under "look at again" of the precheck: answer.
