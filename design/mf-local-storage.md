# LOCAL-STORAGE without a value

## Purpose and limits

What a program of Micro Focus is told when it uses bytes of its LOCAL-STORAGE SECTION which nothing has given a value in this activation. `run` and compiled programs. The bytes, the output and the exit status are those which they were.

- Cases: [cases/mf-local-storage.tsv](cases/mf-local-storage.tsv).
- Users read [the guide](../docs/using/other-results.md), "LOCAL-STORAGE without a value".
- The marks and what takes them away: [unknown-contents.md](unknown-contents.md) and [checks-of-operations.md](checks-of-operations.md).
- Not here: the index of a table of the section and what statements keep for a call ([control-flow.md](control-flow.md)); functions of the user ([mf-user-functions.md](mf-user-functions.md)); LINKAGE without an argument; other dialects with the section, whose pages were not looked up for this.

## What the pages say

| Question | Answer | Page |
| --- | --- | --- |
| When | "A separate copy of the Local-Storage Section is created each time the run-time system element is activated" | HRLHLHPDF306 (7.0), oph1742953037165 (12.0) |
| Without VALUE | Items of the Local-Storage Section "that are not subject to VALUE clauses [...] are undefined" | HRLHLHCPRO01U052 (2.1, 7.0), hii1742953030835 (12.0) |
| DEFAULTBYTE | "does not apply to items declared within the Local-Storage Section" | HRLHLHPDF306, oph1742953037165 |
| Object references | "initialized to null" | HRLHLHPDF40R |
| Whether a use is an error | On no page | |

## Decisions

- **A use goes on, and is told.** The page calls the bytes undefined and does not forbid the use. Many programs show a print line with an unnamed FILLER, or a buffer behind a STRING. The warning is that of what INITIALIZE passes over, `run.data.undefined-bytes`. A number of digits which is no number stops the run with the error 163 as before; both are told then.
- **The bytes stay as they are**, the byte of DEFAULTBYTE. Any byte agrees with "undefined"; another one would change results without a gain. The guide says that no program can count on it.
- **It is told once in an activation for the same bytes.** After it was told they count as given. So a loop does not tell the same thing at each turn, and pays nothing for it. The number behind the warning is that of the activations and of the parts of the item, not of the uses.
- **CALL and INVOKE BY REFERENCE are no use**: examples of the vendor pass such an item to get a value (nyj1742953333578, kpn1742952481535 of 12.0). After the CALL the bytes count as given, also where the program called did not store all of them or was not there, as with other marks: what it stores is not followed. A program which reads its parameter tells nothing. BY CONTENT and BY VALUE are uses. A routine of the library tells for the bytes which it reads.
- **A MOVE is a use**, also of a group; the mark does not go with the bytes. So the warning names the item without a value, and not the copy. `take` tells for the sender and takes its `unset` out before it hands the other marks on; a receiver is given by the store. What is only restored to its bytes or moves with them (`KeptMarks` of a section with parameters, SORT of a table by `reorder`) keeps the `unset` marks of those bytes.
- **STRING INTO is no use of its item**: it stores some of the characters and leaves the others, which keep their marks.
- **Records which others can reach are left out**: GLOBAL, and those whose address the program takes. A store through a pointer or by a contained program would not be seen, and the warning would be false.

## Parts

| Where | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/lower.rs`: `unset`, `Program::unset` | The bytes, as ranges of the program's memory: the records of the section, less what a VALUE gives (`initial_values`), object references and handles of SQL, less `Program::global_storage`. Only for Micro Focus and `Unit::Program` | run, compiled |
| `crates/cobaltite-ir/src/undefined.rs`: `unset_which_is_read`, with `set_at_first` | Takes out what needs no mark, see "Which bytes get a mark" | run, compiled |
| the same: `is_watched`, `is_unset`, `without_filled` | A place is watched if it is in `watched` or in `unset`. The items INTO of STRING and UNSTRING are no use of `unset`, in a program with no other marks | run, compiled |
| the same: `unset_uses` (`UnsetUses`) | For `run`: where the places of each operation, and of the end of each block which does not call, with its condition, have bytes of `unset`; kept in `Program::unset_uses`, worked out at lowering | run |
| `crates/cobaltite-runtime/src/undefined.rs`: `Marks::unset` | Ranges of addresses in their order, beside `marks`, with no cause: `mark_unset`, `is_unset`, `passed_on`; `defines`, `check_as` and `take` ask them too. `take` tells and takes them out (a MOVE does not give its `unset` to the receiver); `kept`, `carry` and `reorder` keep them with bytes which are restored or sorted | run, compiled |
| `crates/cobaltite-interp/src/lib.rs`: `load_data`, `activation`; `is_quiet_for`, `Machine::is_quiet` | Mark an activation; before each operation and each block end tell whether the bytes of `unset` which it uses are still there (`Program::unset_uses`); if none is, it runs as if there were no marks and `look_before` is not called | run |
| `crates/cobaltite-native`: `ProgramMeta::unset`, `cbl_activation`, `cbl_memories`, `cbl_used_unset`, `cbl_sets`, `cbl_passed_on` | The same, for the code | compiled |
| `crates/cobaltite-llvm/src/emit/undefined.rs`: `if_flagged`, `flags_of` | A byte of the code for each storage which is looked at | compiled |
| `crates/cobaltite-java/src/lib.rs`: `translate_into` | Empties `Program::unset`: Java is as it was | Java |

`check`, `lint` and the graph do not read it. DAT002 and DAT003 tell of an item without a value from the text of the program, and stay as they are.

## Steps

1. **Lowering** sets `carries_undefined`, then `unset`. `carries_undefined` is true only where `has_tracked` is, so that a program with no other marks takes a MOVE for a use; `Marks::take` tells of `unset` too, for a program which carries other marks.
2. **An activation begins.** The marks are set where the bytes of `Program::local` get their first values, and nowhere else. `run`: in `load_data`, in both arms, and in `activation`; so the first program, a CALL, a link level of CICS and the program of a test suite have them. Compiled: at the end of `cbl_activation`, and in `cbl_memories` for the first program. `mark_unset` takes its bytes out before it puts them in, as a program can be loaded twice before it runs. The marks go when the program comes back, with the other marks of its storage (`forget`).
3. **Before an operation** the places it uses are looked at, as for the other marks. For a byte of `unset` the warning is told, the bytes of the place are taken out, and the run goes on.
4. **A CALL, INVOKE or LINK** first takes the bytes which it passes BY REFERENCE out of `unset` (`passed_on`), then looks at what it uses. Not for a routine which is executed: that asks for the bytes which it reads.
5. **A store** takes its bytes out, where the other marks are taken out (`Marks::defines`), and in the arithmetic which the code of a compiled program does itself, by `takes_unset` in `write_integer`.

The order in a statement is that of the other marks: a mark which stops the run comes before the warning.

## Which bytes get a mark

Two kinds of bytes would cost time and never be told. Both are found when the program is lowered.

- **What no statement reads.** The places of `uses`, `end_uses`, the conditions and `page_uses` are joined; bytes outside of them get no mark. A program with a statement which tells only while it runs what it reads keeps all: EXEC SQL, EXEC CICS, EXEC DLI, INVOKE, JSON, XML, screens, messages, ACCEPT and DISPLAY of the environment.
- **What the first statements store** before anything can use it (`set_at_first`). From the entry of the program along jumps and PERFORMs, up to the first end which decides or calls: a MOVE or INITIALIZE to a whole item, without subscript or part, whose bytes nothing on the way used before. Each activation comes this way, but one which begins at an ENTRY: a program with an ENTRY keeps all.

## Speed

Counted in instructions (callgrind, release build), against the same binary without the rule. The bound is 5 % for a program with the section.

| Program | `run` | Compiled |
| --- | --- | --- |
| No LOCAL-STORAGE | 0 | 0, the same code |
| A loop of arithmetic, IF and MOVE, all items set by the first statements | +0.3 % | +0.1 % |
| The same with 24 more items, which only branches not taken read | +1.7 % | +2.8 % |
| The same with 300 groups with FILLER, which only branches not taken read | +0.5 % | +1.7 % |
| A program of eight statements called 50,000 times, all items set first | 0 | 0 |
| The same, set behind an IF | +1.0 % | +3.8 % |
| A print line with FILLER, moved 50,000 times in one call | +0.7 % | +0.2 % |

What keeps it low, and is not to be left out:

- **`run` asks first whether the operation can meet a mark.** In the loop over the operations of a block, and once for the end of the block, the bytes of `unset` among what the operation or end uses (`Program::unset_uses`, worked out at lowering) are compared with `Marks::unset` (`is_quiet_for`): if none of them are still there, it is executed as if there were no marks, and `look_before` is not called at all. Without this 7 to 22 % (`noquiet`). It holds only while there are no other marks (`has_only_unset`); with them, the old way runs. An operation without marks gets nothing new but the second list in `Marks::is_empty`.
- **`Marks::unset` is in order** and is searched by halves. In one list with the other marks, looked through for each store, it was 11 to 62 %.
- **The code has a byte for each storage it looks at** (`@unset<id>`), for the extent of the place with all occurrences. It is 1 when an activation begins or comes back (`@again<id>`, behind `cbl_activation` and `cbl_came_back`) and after RestoreFrame and SORT of a table, which bring marks back or move them. The runtime says 0 once nothing is left there, so the next look is a load and a jump. 1 is always right, as the runtime looks again. Only in a program without other marks; one with others looks as before.
- **Arithmetic stays in the code**: `inlines` asks `has_tracked`, which does not count `unset`.
- **A MOVE to a shorter item looks at the first bytes of the sender by a place of that size**, not by a reference modification (`as_moved`), which the code would compute each time.

## Refusals

None. Nothing stops which went on.

## Known limits

- Java tells nothing yet: the items would have to be in areas (`Cobol.Area`), which changes the form of the classes.
- Functions of the user and methods have no marks: `unset` is empty for them.
- A program which reads a parameter without a value tells nothing; the CALL took the bytes as given.
- A GLOBAL record, and one whose address is taken, are not followed.
- A group which is used while one of its items has no value is told by the name of the group.
- `cobaltite test` calls an entry point without making LOCAL-STORAGE anew, so nothing is told there for what the program set before.
- A parameter of a section keeps its `unset` mark when the section gives its bytes back (`KeptMarks`), and a table which SORT reorders keeps its marks with the occurrences; a parameter of a section without a value is not tried by a case.
