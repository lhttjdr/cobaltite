# T1125, change of the passed design: where marks are forgotten (uncommitted, on 55d83e377)
Read: section 5 (the five places), section 9, CHK-138 to 143, and the code of these places. Tried with the binary of main of 12-30 12:41 (the state before the change); nothing of the new code was run. Programs: ~/.cobaltite/scratch-moved/T1125-review/ (SP2, CR1, AE).

**Verdict: the rule is right and better than the one before; the text is NOT complete. Correct 1 and 2 before it counts as passed.**

Right: a place which is not there gets nothing, so no mark goes for it. Where the statement puts something elsewhere in the end, the bytes are defined there: `put_address_at` of run and `Ctx::put` of compiled programs for each pointer, `point_to` of Java for those behind the first, compiled RETURNING at emit.rs:4700. A mark which stays without need only stops the run later, never in silence.

1. **`claim`: still silent where the place IS there before the statement, and nothing says so.** Its marks are forgotten in advance although the statement fills another place, or nothing. Both were silent before the change too, and stay so by reading (`forget_places` takes each place it finds):
   - SP2 (IBM): `SET Q1 TP(N + 1) TO NULL`, N redefines Q1 and is 1. TP(1) gets the address, the mark of TP(2) is gone: the later `IF TP(2) = NULL` shows NOT NULL, run and compiled. It is CHK-143 with N = 1 for 3.
   - CR1 (IBM): `CALL "NOSUCH" RETURNING E(K) ON EXCEPTION`, K = 1: nothing is stored, the mark of E(1) is gone, `IF E(1) = 1` goes on, run and compiled. It is CHK-142 with K = 1 for 0.
   Needed: a `defect` row for each and a line in section 9, or the cure. For SET the cure looks smaller than the special case: each pointer is defined where it is stored, so `forgotten` can give nothing for `Point`. Then nothing is forgotten in advance, `used_at` needs no exception, and CHK-140 (the SET sentence, the line in section 9) goes too. Java then defines the first pointer as well (`n > 0` goes). For RETURNING the same is possible if all three define at the return; I saw it only for compiled programs.
2. **`when`: the bold line of "Old and new" and the guide say "IBM, behind a shorter record" / "after a shorter record". Micro Focus is reached too**, by ACCEPT ... FROM ENVIRONMENT without the variable. AE: `ACCEPT GX FROM ENVIRONMENT VN`, `CALL "NOSUCH" RETURNING EX(K) ON EXCEPTION`, K = 0, `DISPLAY GX` goes on today; without the CALL it stops (AF). By the new rule it stops. Name it in the line, in other-results.md (en, zh, ja; also in its list of such bytes), and give it a row.
3. Small: the SET sentence and section 9 say "READ left"; the same holds for the marks of ACCEPT. `forgotten` in "leaves all other marks" is right in Compiled no. 4 and Java no. 4; the comment of `forget_changed` ("or all if that is not known") is right too, as that is `forget_own`.

CHK-138 to 143 say what the rule gives; 140 and 141 are rightly `defect`.
