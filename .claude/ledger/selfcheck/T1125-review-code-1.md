# T1125 code, review 1: RETURN
Uncommitted work on 55d83e377 (= work-now.patch), read against design/checks-of-operations.md section 5, rows CHK-029 to 098, 118 to 143, TWC-046 to 049, the matrix, P1 to P20. The new code is read, not run (no point here). "main" = target/debug/cobaltite of 12-30 12:41. Programs: `~/.cobaltite/scratch-moved/T1125/review-code-1/`.

## Goes on in silence
1. **A mark is still taken away at the OLD place of an item which gets nothing there.** `forgotten` and `call_forgotten` (ir/src/undefined.rs) list the item, and `forget_places` (interp), `forget` (llvm) and `definesIfFound` (Java) take its marks before the statement if it is found. Only the place which is NOT there was corrected. CHK-138, 142 and 143 all choose such a place (K = 0, N = 3). The places of this kind:
   - **`Operation::Point`: new in run and compiled.** a1.cbl = CHK-143 with N = 1: TP(2) is found and loses its mark, N becomes 0, the address goes to TP(1). Then `IF TP(2) = NULL` goes on with what READ left. Main: run stops (too early, at TP(1)), Java shows "2 set" and ends with 0. By reading, run and compiled now do as Java.
   - **RETURNING of a CALL which is not made.** c1.cbl: `CALL "NOSUCH" RETURNING E(1) ON EXCEPTION`, then `DISPLAY E(1)`: run and Java go on, on main and by reading here. With K = 0 the later use stops, with K = 1 it does not.
   - **RETURNING whose subscript the program called changes.** b2.cbl, IBM: K from 1 to 2, the value goes into E(2), E(1) has lost its mark (run and Java on main).
   - `Operation::Allocate` RETURNING, the same list, behind HOSTFD (by reading).
   - The cure is there: `put_address`, `cbl_put_address` and the way back of a CALL define where they store. So take nothing before the statement for these; `call_forgotten` does that already for the RELATIVE KEY of Micro Focus. For `Point` the exception in `used_at` then goes, and CHK-140 can become `ok`. See to it that Java defines the first receiver too (`n > 0` in `point_to`).
   - **Design, back to the designer:** section 5 says "bytes which are undefined still stop the run where they are used later". That holds only for a place which is not there. Rows with N = 1 and K = 1, and a changed K. New stops go into the guide. Cause: `reader`; the matrix has no dimension "old place found, nothing put there".

## Guide
2. **The way out is wrong for `SET ADDRESS OF NM E(TN(1) + 1) TO PT`** (other-results.md, en, zh, ja: table at the top, and "What to do"). "Give the item a value before the statement" fills TN of the OLD storage; the look is at PT. s1.cbl has the same steps as single statements and stops at main. Right: `SET ADDRESS OF NM TO PT`, `MOVE 0 TO TN(1)`, then SET E (s2.cbl goes on), or UCA072. Run it in a test. Cause: `refusal`, remedy tried only for TURN.
3. "Whoever has one of them gets the message at that statement" (three languages) contradicts the bold row on RETURNING and SET Q1, which stops at a LATER use. The table at the top does not name these two new stops. Cause: `told`.
4. **calls.md now says without exception that Java stops at the same statement for the same reason.** Not so: `COMPUTE C = E(K) + 1 / K ON SIZE ERROR`, K = 0, MF, no unknown byte: run stops, Java does ON SIZE ERROR and goes on (j1.cbl, CHK-059, `defect`). And CHK-073: Java tells "Index -1 out of bounds for length 3", where the page says "for a subscript the words are the same". Name both, with the way out. Cause: `told`.

## Tests which do not hold what they claim
5. **`look_for_arguments` (interp/src/mq.rs): half has no test.** CHK-136 and 137 drive only OpenTP1 with not known bytes. No test reaches the call in `call_mq`, nor the part `had_undefined && is_watched`: take either out and nothing turns red. mqNever and mqAlways in controls.sh run opentp1.rs only. Add a CALL of the MQI, and one behind a shorter record (IBM), each with and without such bytes. CHK-136 and 137 themselves are right, as controls of both sides, for OpenTP1. Cause: `control`.
6. `the_guide` (looks.rs) does not do what CALLS-1249 says ("the statements of the table do what it tells"). Missing: STRING, the bold row on RETURNING and SET Q1, and SET ADDRESS OF. `MOVE 2 TO TN(1) E(TN(1))` runs with FIRST, where TN(1) is known, so it never stopped. Cause: `claim`.
7. CHK-095 says `read`, no test, `defect`. The code corrects it, and `a_receiver_of_a_service_program_has_its_turn_pcbl0030` (opentp1.rs) tests it. Write the test and `ok`. CALLS-1236 still says "not looked at" for compiled programs, which now look at new memory. Cause: `told`.

## Small, same patch
8. Design, `run` point 5, "first_at_turn is computed once for each operation": not true. `checks::at` computes it again for each `used_at` and `checked`, so three times and twice more for each turn, while there are marks. Pass it on, or correct the sentence. Cause: `claim`.
9. interp/src/lib.rs, before `struct Turns`: the comment of `LateShares` was left there and now describes `Turns`.

## Looked at, no finding
- `receivers`, `passes_over`, `end_passes_over` name each operation and end, no `_`. The four with receivers in turn are the ones with a list of them.
- Order at a turn: undefined, not known, pair, place, in run and compiled, at MOVE, Compute, both divisions and Point. Java: the order of the design; two faults at one turn are told in section 5.
- `cbl_ask` and `cbl_asked`: one `if_there` for each place, random and zero_power put back, no fault pending at a turn.
- Without marks: run has two tests of emptiness more, no list. Compiled: only a Compute with a turn is no longer inline, in programs which can have unknown bytes.
- GnuCOBOL: STRING, UNSTRING and INSPECT keep their look. ADD and MOVE change only while bytes are not known, as told.
- Each row which names file_cases has its program, and each program its row. TWC-048 has 70 programs, as it asserts.
- zh and ja say the same as en, with the same gaps.

Proposed for cases.md: "A mark, lock or flag taken away before a statement: is it taken where the statement really stores, or where the item was before; and what if the statement stores nothing?"
Verdict: RETURN. Points 1 and 2 decide it; point 1 also goes to the design.
