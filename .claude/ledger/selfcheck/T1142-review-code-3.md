# T1142 code, review 3: PASS for the run
Read: the change since review 2 (tree 532c96ded to 0da110398): `others_given`, `index_at`, `is_reached`, MUF-369, design and guide. Read, not run.
- The point of review 2 is answered. An index is known by program and number, also one of a unit around this one (`Area::Outer`), and only the one which is given away counts, not another one of the same table. What has no item and is no index goes by its name.
- CALL, RETURNING and INVOKE give it away, BY CONTENT and BY VALUE do not: MUF-369 and `what_a_family_gives_away`. An index of an EXTERNAL table with EXTINDEX is still refused by rule 1.
- Design, comment and the guide in three languages say the same. given.rs and reach.rs are the same in both worktrees.
No finding. The gate is recorded after the run.
