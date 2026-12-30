# T1143 code (slices 1c and 1d, worktree t1143-forms on T1142), review 1: RETURN
Read against design/mf-user-functions.md (slices 1c, 1d), rows MUF-068, 134, 139, 237, 238, 370 to 400, NUM-720 to 724 and points P1 to P18. The new code is read, not run (no point here). "main" = target/debug/cobaltite of 12-30 12:41. Programs: `~/.cobaltite/scratch-moved/T1142-review/`.

## A valid program stops
1. **GnuCOBOL, CORRESPONDING with `PIC X(n) COMP-5`: runs today, stops now.** `DataItem::is_number` (semantics/src/lib.rs) says yes in every dialect, but the lowering makes such an item text for GC: `ADD CODE-OF OF G1 TO CODE-OF OF G2` gives "CODE-OF OF G1 is not a number" on main (gc1.cbl). `each_corresponding` (ir/src/statements.rs) now gets the pair and `as_number` refuses it, with the name of the GROUP, as `computed_of` gets `&group`: "G2 is not a number".
   - gc.cbl: main shows 0006 and ends with 0. cobc 3.2, `-std=default` and `mf`, measured: the pair takes part, `PIC X(2) COMP-X` too (z1, z2, gc2.cbl).
   - Right is the number, as cobc has it. If that is another task: a refusal which names the item, told in the guide as a stop, with a row.
   - `PIC X(n) COMP-X` is refused for GC at its description, before and after.
   - The guide says the opposite, "All dialects ... or PIC X(n) with COMP-X or COMP-5 ... They are added and subtracted as the others" (numbers.md, other-results.md, en, zh, ja). NUM-721 is Micro Focus only; NUM-722 leaves the two out, though the design says "measured ... also NUM-721".
   - Matrix: CORRESPONDING is crossed with the dialects for BINARY-LONG only. Add the dimension for `PIC X(n)` with COMP-5 and COMP-X. IBM and RM refuse both at the description. Cause: `reader` (semantics and lowering answer differently) and `valid`.

## Changed and not told
2. **Micro Focus: a pair which takes part now can end the run.** BINARY-CHAR 100 and 100: main shows 0006 (ov.cbl); the single ADD stops with "a size error without ON SIZE ERROR, where the result does not fit the bytes of the target" (ov1.cbl), so CORRESPONDING will too, and ON SIZE ERROR is executed where it was not. GC and IBM do not stop at the single ADD. The guide tells only of another sum. One sentence with the way out in numbers.md and other-results.md (en, zh, ja), and a row. Cause: `told`.
3. **functions.md, "A group as result": "The returning item can be a group, whatever is in it"** (en, zh, ja) is not so: a level 88, BIT, OCCURS UNBOUNDED and GROUP-USAGE NATIONAL are refused, and a pointer in it and a record which redefines it too (MUF-393). The list at the end names the first four only. Correct the sentence and name all six.

## Self-check and design
4. "One answer to is this item a number ... answers for all" and the `reader` line are not true. The search has more hits than the line names (initialize.rs:97, build.rs:2280, number_clauses.rs), and it left out the lowering, where point 1 is.
   - initialize.rs `is_of`: `PIC X(2) COMP-X` is "ALPHANUMERIC" there, while `INITIALIZE G REPLACING NUMERIC DATA BY 7` sets it to 7 in run (ini.cbl). BINARY-LONG is `Maybe`. So the analysis does not have a write which happens. It is so on main: correct it with this task, or give it to the PM as a finding; the design has to name it.

## CORRESPONDING by dialect, asked for above all
| Dialect | BINARY-CHAR to -DOUBLE and the like | PIC X(n) COMP-X, COMP-5 |
| --- | --- | --- |
| Micro Focus | right: "elementary numeric data items", HRLHLHPDF60U, HRLHLHPDF40Q | right, the same pages |
| GnuCOBOL | right, measured (NUM-722) | **wrong: point 1** |
| IBM, RM/COBOL | no page has the usage; taken as a number everywhere else, so the pair is consistent; the rows say so | refused at the description |
| Fujitsu, Hitachi, ISO | not executed (no rules); `uses` and graph now have the pairs. No row: one line in the design saying which page or that none was looked up | the same |
Run, compiled and Java take the pairs from one function, `correspond`, and so do `uses` and graph.

## Looked at, no finding
- `class_of` gives the same as before for every usage; `is_same` takes BINARY-LONG SIGNED as BINARY-LONG only.
- `Operation::Fill` compiled does now what run does. `result_is_group` is asked at each caller of `is_plain_group`; the table of the design is complete.
- COMP-5 and COMP-X forms as parameter and result, the remedies `(X + 0)` and MOVE, UCA081 at the default and at `unguaranteed`: each has its program.
- Each row is named in the test its row gives. No `#[test]` taken. No comparison with vendor compilers. zh and ja say the same as en, with the same gaps.
