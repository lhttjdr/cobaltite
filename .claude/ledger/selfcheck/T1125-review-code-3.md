# T1125, the join in the trial tree of batch 303 (224c98337, e9565d3eb): PASS for the run of tomorrow
Read: both parents of the merge in checks.rs, interp lib.rs and files.rs, emit.rs, emit/undefined.rs; the rows and the table. By me: `check cobaltite-llvm` (with ir and native) and the docs tests on the tree with a537692be: green. No program was run on this tree.

Nothing holds the run.
- **checks.rs:** `List` has the moments of T1125 and the uses of the other side. Each arm that filled both still does; what is only `Known`, or taken by a CALL, stays out of `uses`, as before. `uses_of_operation` walks with `usize::MAX` and takes all moments, so a receiver with a turn is not lost for graph and lint. `Behind` comes only from ends, so `used_at` cannot meet it.
- **next, before_end:** both ask `end_uses_before_call` and pass over by `end_passes_over`. An argument which is not there is found again by the program called (`check_behind`) or by what answers (`check_behind_answered`), and stops there. With no such program nobody finds it: CHK-098 is right.
- **RETURNING:** `call_forgotten_before` leaves the item out, and `leave` defines it where it is then, so CHK-146 and 147 follow for run. For compiled programs I rest on the table of unknown-contents.md, "After the CALL". Java is marked `wrong` in all three rows, and the guide says so.
- **fills:** the pieces of the first parent, at the place found once of T1125; the same as run. The pieces of a table with fewer occurrences would reach behind it, but IBM refuses such an INITIALIZE (tried on main, f1.cbl).

Binding for the commit, not for the run:
1. Guide, "Not yet so" (en, zh, ja): INITIALIZE of a group takes the marks of READ and ACCEPT in its FILLER too, which stays as it was. The design says "not yet", the guide nothing.
2. Table, INITIALIZE: "FILLER keeps the marks ... of the returning item of a function" is run and compiled only. `fills` of Java takes the whole item without HOSTFD. Say so, or say that Java has no such function.
3. The rest of review 2 which the run has to give: mq.sh (CHK-149), the controls, the self-check.
