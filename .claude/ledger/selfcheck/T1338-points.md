# T1338 review points (P1-P12), from studies/T1338.md (Checked, round 2) and the trials in ~/.cobaltite/scratch-moved/t1338-feas

P1 `kept_links` (reach.rs) asks all units of the source: are `two/zkeep_linkage`, `zkeep_external`, `zkeep_global` refused with K named, run and compiled?
P2 The way through another function: `four/through.cbl` (`KEEP (X K)`, then `K + WRAP (X)`, WRAP has `KEEP (W)`) is refused; also through two functions, and where WRAP only computes and KEEP only reads.
P3 The look-alikes run: another EXTERNAL name, an own item of the other unit, all arguments given, no STICKY-LINKAGE"2". `two/zkeep_outer`: `OTHER1 + KEEP (X)` runs, `K + KEEP (X)` is refused.
P4 LINKAGE reaches every operand: also RETURN-CODE and an index, which have no item (`can_share`, held.rs)? Program: MAIN has CALL "SUB" USING RETURN-CODE, SUB has `RETURN-CODE + CHANGE (LA)`.
P5 `whole_item` asks the owner of an item for layout and record, never `self` with the number of another unit.
P6 Each place of A as argument, changed by the function and seen by the caller, run and compiled: LINKAGE, FILE, EXTERNAL, GLOBAL here and around, LOCAL-STORAGE; two records of one FD; SAME RECORD AREA.
P7 LOCAL-STORAGE of a unit entered again while the function runs: tried with a function, not only with CALL (A7).
P8 `check` and `lint` on an argument from LINKAGE, FILE and EXTERNAL: no false remark (A6).
P9 Groups: one comparison of lengths for functions and `argument_as` (called_as.rs), S002 cited where one of the two is a group; a numeric item for a group, and a group for a number, refused.
P10 DEPENDING ON: argument with the greatest length equal, longer, shorter; count inside, outside; ODOSLIDE with the least length enough and not; parameter with it refused. The guide says that no Micro Focus page tells the comparison.
P11 CALL ... AS changes: the test VSHORT and its guide page say old and new; CALL with a call prototype is unchanged and has a test for it.
P12 The refusals which stay ("other": report, screen, CD) are told by the name of the place, with a remedy which was tried.
P13 (design review) SAME AREA (without RECORD) of Micro Focus is one record area in the run (MF-run.toml `same-area = "storage"`, HRLHLHPDF20A), but `first_there` joins only SAME RECORD AREA, so `is_kept` misses it: FR given away, FX of the other file as operand. Tried on main with a function which calls (rule 3 of slice 1b): FX + CHC (X) is 13, by the operand first 12, without a word; with SAME RECORD AREA it is refused. With an argument in LINKAGE rule 3 of slice 3a has the same gap. Rows for a record area which is given away: two records of one FD, SAME RECORD AREA, SAME AREA?
P14 (design review) `can_share` for an EXTERNAL record which a contained unit describes again: the callers in held.rs are wrong today: INITIALIZE F1 T (E1) REPLACING NUMERIC DATA BY 4, F1 and E1 the same 4 bytes: T (4) gets it, with T (F1) T (1). MOVE, ADD, SUBTRACT, MULTIPLY, DIVIDE, COMPUTE, UNSTRING and reference modification gave the same with both names. Is the answer corrected in one place for all callers, with a row?
