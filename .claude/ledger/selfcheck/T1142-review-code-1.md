# T1142 code (staged on 049761606), review 1: RETURN
Read against design/mf-user-functions.md (slice 1b), rows MUF-078, 103, 104, 330 to 365 and points P1 to P19. The new code is read, not run (no point here). "main" = target/debug/cobaltite of 12-30 12:41, tried. Programs: `~/.cobaltite/scratch-moved/T1142-review/`.

## Wrong result without a word
1. **A register which is given away otherwise than by CALL is not known (rule 3, P4, P13).** `kept_in_family` (semantics/src/given.rs, the loop over `p.calls`) fills `words` from the arguments of CALL alone; `Program::gives_away` has items only. Two more statements pass a register by reference:
   - `PERFORM SEC (RETURN-CODE)` with `SEC SECTION (REFERENCE H AS BINARY-LONG)`, which has `CALL "T" USING H`. T keeps the address; a later `CALL "S2" GIVING N` changes the register. Tried on main, NOP64 (keep.cbl): RETURN-CODE +000000000 before, +117440512 after. So `COMPUTE Z = RETURN-CODE + F (X)`, F calling S2 with GIVING, is not refused: `words` has H, not RETURN-CODE. By reading for the new code.
   - `INVOKE K "take" USING RETURN-CODE`, also JSON-CODE: main takes both up to the search for the class (inv2.cbl; CALLS-447 has the form). By reading; not run to the end.
   Wanted: one answer for every statement which gives away, for items and registers; a row beside 361 for each (section, INVOKE). The design (line 84) and the guide ("A register ... which a CALL passes by reference counts too") say CALL only: correct both, en, zh, ja. Cause: `reader`.

## Changed and not told
2. **`CALL "S" GIVING RETURN-CODE` outside of functions changes in compiled programs.** The new `cbl_used` (llvm/src/emit.rs, arm `is_register_code`) stops where S left a status which is not told (failed CBL_CLOSE_FILE). `run` does that already, so the correction is right, but it reaches programs without any function. Its one row, MUF-365, needs a function; CALLS-098 has no such status. Add a row without a function (run, compiled), and name it under `Affected`; the design says "Affected: none". Cause: `told`.

## Self-check
3. Line 2 (`reader` P1 ...) is not true as written: "grep is_reached, can_share: reach.rs:86 is the only one". The search gives more than 20 places (held.rs, shared.rs, when.rs, java places.rs, emit.rs), and `is_reached` is at reach.rs:76. Say what was asked (who decides what a FUNCTION reaches: activations.rs:207 and 220) and with which search.
4. The line on STICKY and the families is right; the one on `Program::gives_away` hides point 1: the sentence "it has items only" was known, and only CALL was looked up for registers.

## Doubt, no reason for the return
- Open point of the author, `CALL "S" RETURNING RETURN-CODE` with RETURNING in S: main refuses it for Q `S9(4) COMP`, `S9(9) COMP` and `S9(9) COMP-5` ("S gives back Q, which is not described as RETURN-CODE", ret.cbl to ret3.cbl). If `check_return_codes` lets no description pass, say so in the page and close it; else it belongs to point 1.

## Looked at, no finding
- Order: two functions in one statement, conditions of several parts and EVALUATE stay refused, so a level 88 beside a function cannot be reached; arguments are checked against a nested reference.
- Recursion: second activation in run (`is_called_again`) and compiled (`cbl_activates`), same words; a contained RECURSIVE unit cannot be reached by a pointer (main refuses the address, ptr3.cbl), so the outermost unit is the right question for rule 4.
- STICKY-LINKAGE: EXTERNAL, GLOBAL and LINKAGE arguments are refused by the gate, so the family is enough.
- RETURN-CODE: every writer in interp and native sets the flag at the same place; the flag goes with the CICS levels; `pass` hands `Untold` on; order of `code_of_function` and `cbl_leave` equal.
- Each row 330 to 365 is named in the test its row gives; messages are asked in run, check and compiled. No `#[test]` taken. No comparison with vendor compilers. en, zh and ja say the same; spacing right.
