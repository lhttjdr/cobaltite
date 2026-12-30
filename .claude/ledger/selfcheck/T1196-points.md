# T1196, points of the review (PM, from the brief)
P1 Each form of qualification (OF, IN, two levels, file name, a name used twice, from a copybook) in each reader: check, lint, graph, uses.
P2 No true finding is lost: for each rule changed, a program that is wrong and is still told.
P3 Subscript and reference modification beside the qualifier.
P4 Dialects.
P5 Rule text and guide en, zh, ja.

Added by the review of 2026-12-30 (each could have been named before):
P6 `is_part` in address_size.rs `moved()`: `MOVE RETURN-CODE TO H OF G(FUNCTION NUMVAL(P(1:1)))`: the modifier is of the subscript, H is a group and must be refused.
P7 DAT008 by `indicating`, `converting`, `ignoring`: is every identifier in the phrase meant in all its occurrences? `INDICATING C IS JSON NULL USING 'Y' AND 'N' IN K` with K in a table and C in none (LR 6.4 p. 387, "the same dimension").
P8 The guide's list of what FLW001 leaves out against `only_ends`: `STOP "WAIT"` behind GOBACK.
P9 Each program which was refused and now runs: a test with run, compiled and Java; the row says what Java refuses.
P10 `or_insert` for the rounds (uses.rs, return_code.rs): the program which turns red without it.

Round 2 (6372ff2ce):
P11 registers.rs, `ancestor("varying").is_none()`: the section in FROM instead of UNTIL, `PERFORM VARYING X FROM S1(3) BY 1 UNTIL X > 6 DISPLAY X`, where S1 sets X: X gets its value after S1, so the DISPLAY has X from the PERFORM (as main has it).
