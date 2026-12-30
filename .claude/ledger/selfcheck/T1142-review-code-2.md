# T1142 code, review 2: RETURN (one point holds the run)
Read: the change since review 1 (index of t1142-functions, tree 14a380911 to 532c96ded). "main" = target/debug/cobaltite of 12-30 12:41, tried; the new code is read, not run. Programs: `~/.cobaltite/scratch-moved/T1142-review/r2/`.

## Holds the run
1. **The index of a table, given by reference in a CALL, is no longer known: wrong order without a word.** New with this correction. `registers_given` (semantics/src/given.rs) takes only names without a target (`is_register`: not in `resolved(p)`). An index name resolves to `Definition::Index`, so it is left out, and `gives_away` has items only. The `words` of round 1 had it.
   - Tried on main, NOP64 (i1.cbl, i4.cbl): SET IX TO 2, `CALL "T" USING IX` keeps the address, a later CALL changes it: "ix 2", then "ix changed".
   - So with that CALL before it, `IF IX = F (1)`, F with a CALL, is not refused now. By reading: `is_reached` asks `registers` for a place without an item, and IX is not there.
   - The other ways need nothing: PERFORM of a section and ADDRESS OF refuse an index (i2, i3). INVOKE takes one up to the class (i5), so it belongs to the point too.
   - Wanted: every name whose place has no item, an index included; rows for CALL and INVOKE, and one BY CONTENT which runs; the word index in the page, the guide and the comment of `Kept`. Cause: `reader`; "a register is no item" was corrected, "an index is no item and no register" was not.

## Review 1
- Point 1, registers: answered. Each way has its row (366 to 368) and its pair in `what_a_family_gives_away`; COMMAREA added.
- Point 2, compiled GIVING RETURN-CODE: answered (MLB-080, other-results in three languages). The first remedy was tried on main: without GIVING, `IF RETURN-CODE = 0` runs and shows "failed" (m80.cbl).
- Point 3, self-check: answered. The doubt on RETURNING RETURN-CODE is settled by MUF-368.

## Binding for the commit, does not hold the run
- "Notes for others" of the task file still has RETURNING RETURN-CODE as open; MUF-368 closes it.
