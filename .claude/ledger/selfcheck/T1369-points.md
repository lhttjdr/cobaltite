# T1369: points of the review (feasibility-checker, from studies/T1305.md, slice 1 and "Checked"; programs in ~/.cobaltite/scratch-moved/T1305-feas)

P1 Is there one free function for the group rule, RM and `check_move`, which `move_to` (`ir/statements.rs:1371`) itself calls, or a second copy beside it? Would a rule added to MOVE tomorrow reach CHAIN?
P2 How do `Machine::chain` (`interp/lib.rs:1304`) and `chain_to` (`llvm/emit.rs:4062`) know that a parameter is a group, when S is in another source file (`Kind::Text` is the same for PIC X)? A row with two files?
P3 The valid ones, in run and compiled, with the bytes of the MOVE: `S9(3)` -12 to a group (`neg2grp`: 012-), COMP-3 to a group and back (`pack2grp`, `grp2pack`), COMP-5 and COMP-2 to a group (`five2grp`, `comp2grp`), group `"7  "` to `9(3)` (`grp2num`), group to ZZ9.99 (`grp2edit`)?
P4 Is a group with reference modification `A(2:3)`, a group of level 66 (RENAMES), a table element which is a group, a group with OCCURS DEPENDING ON, each what the MOVE takes it for? `is_group` and `is_plain_group` differ on RENAMES.
P5 A parameter of `PROCEDURE DIVISION CHAINING` in WORKING-STORAGE which is a group: the same as one in LINKAGE?
P6 `CHAIN "T" USING Q P` from a program which was chained itself (`B-swap`): `def/abc` in run? And three operands, the same operand twice, a parameter larger than the sender's?
P7 COMP-1 and COMP-2 to PIC X, XBX, ZZ9: words and status 3 in run and compiled, no panic (compiled loses the output before it today)? Is `unreachable!` in `moves.rs:166` out of reach for every pair of kinds which CHAIN can give?
P8 Programs which run today and stop: 9V9 to X(3), X(3) "123" to COMP-2, BINARY-LONG to X(12), X(8) COMP-X to X(20) (UAR021): each a row and a line in `docs/using/calls.md` (en, zh, ja), with a remedy which was run?
P9 UAR021 at a CHAIN: do its levels count (default refused, accepted with a warning), and is it told once?
P10 `$SET RM` (X(2) "12" to `9(4)`: `  12`), SIGNDISCARD, DE-EDIT"1", JUSTIFIED: whose settings count, those of the chaining program (design/calls.md, step 7)?
P11 Are the new refusals at the statement, after count, RETURNING and BY VALUE, and before any value is written; do calls-1901 to 1903 keep their output `a` and their words, and does a CHAIN which is not reached still end with 0?
P12 With ON EXCEPTION: `CHAIN "NOPE" USING S ON EXCEPTION` takes the phrase, also when the MOVE of S would be refused or HOST-NUMMOVE would stop it?
P13 HOST-NUMMOVE and TRUNC"ACU" at a CHAIN: done here through the function of T1272, or named as not yet with the task? Does one of the two designs rely on the other?
P14 `comp_overflow_undefined` (calls-1858) and the names in the refusals of external floating point (`with_names`): as before, with the new kinds?
P15 (design-reviewer, missed before) Each stop: is it refused by the page (table of HRLHLHPDFA02), or only by a gap of our MOVE (X to COMP-1/2, object reference, RM to COMP)? A program that runs today and that no page refuses keeps running.
P16 (design-reviewer, missed before) Each remedy tried with a sign, with decimals and with a group which has the same usage: same value as before?
P17 (design-reviewer, missed before) Level 66 THRU as a group (HRLHLHPDF40L); a parameter whose OCCURS DEPENDING ON number is another parameter or in WORKING-STORAGE.
P18 (design-reviewer, round 2, for the coder) `NotInMove` has to be decided before step 1 (BINARY-LONG) and step 7 (UAR021) refuse, not only "before step 6"; is the order of the steps for all other pairs unchanged?
P19 (for the coder) Level 66: rows NUM-786, 787, 789 name MF and IBM only, the rule is for every dialect but GnuCOBOL. Pages: X3.23-1985 (FIPS 21-2, PDF p. 271), RM/COBOL 12 Language Reference PDF p. 151, Fujitsu b1wd-3304-05enz0 PDF p. 204; Hitachi 3021-3-605-60 PDF p. 90 points to the COBOL2002 standard (FCD 2001, PDF p. 367). A case each for ISO1985, RM, FUJITSU, HITACHI. Without THRU all attributes of the item count (a group stays one).
P20 (for the coder) Guide row BINARY-CHAR: "an edited item" means alphanumeric-edited; numeric-edited runs.
