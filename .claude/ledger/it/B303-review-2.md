# B303 itdesign, second review (2026-12-30): RETURN, one correction in run.py

Read: the reply, cases 143, 160, 165, 175 to 178 with their programs and case.json, the reasons, run.py whole. Tried with main (12:41): 143, 149, 154, 164, 175 to 178 by run.py in r c J C G X; 140, 141, 145 in K by wrap.sh. Not run: the tree.

1. **J does not judge the message of Java** (cause: way; missed before, the first run.py had it too). `try.sh` runs `run` and then Java, and run.py looks for `told` in the stderr of both, so the words of `run` count for Java.
   - Shown: 157 with J added gives "0 differ", though Java says `Index -1 out of bounds for length 3` and not `a subscript of E is 0` (`~/.cobaltite/scratch-moved/B303-review/judge`).
   - Meant: every case with J and `told`: 144, 145, 149 (b), 150 (a), 153, 156, 158, 162. The `no` of case.json is mixed in the same way.
   - Correction: only the stderr of Java, or the words twice where `run` has them too. Control: 157 with J has to be red.

Settled: points 1 to 5 and 7 of the first review, and 6 for K and G and the lines of Java.
- 143 (b) to (e) have the bytes named with main in each way named; (a) follows from `status.md` and `files.md`. No stop is the decision of the PM; what is silent is T1273.
- 175: the silent run is T1251, which has it in its brief. 177: T1274.
- 176: (a) to (c) are red with main in the comments of the class, (c) in `ir` too, so X finds what it looks for. (b) has to be corrected by T1192 before the full run.
- 178 (a) and (b) are right with main.
Next round: run.py, J, only.
