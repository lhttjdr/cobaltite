# T1215 (6de4000f6): RETURN; decisions of the PM in bold
**First the missing dimension in T1215-matrix.tsv: the called program stores into its RETURNING item / names it / never names it; and RENAMES as an item kind (group, one item). Fill all cells, then correct.**
1. RENAMES of a group with a valid address, item never named by the called program (renunused.cbl; reninvoke.cbl): runs on main, refused on the branch by area_of (areas.rs:907): it must go on running.
2. RENAMES of one number (numren.cbl): its length is not looked at: Java ends with 0, run stops.
3. RETURNING LG(I:2) with an item never named (partorder.cbl, unbpart.cbl, unbpart2.cbl): the generated Java does not compile, on main too: **correct it here if it is one place, else T1243.**
4. design/calls.md: "It comes after the arguments" is not true for a part that starts in an item: the sentence, a row.
5. T1215-code.tsv: "no other difference" (8 cells: `a record is used` against `LG is used`), "no new words" (an internal error no program reaches: a comment).
P6, P7 in the points. Afterwards only the new rows and a precheck against 6de4000f6.
