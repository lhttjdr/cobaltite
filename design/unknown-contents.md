# Bytes whose content is not known or not there

## Purpose and limits

A program can use bytes of which no page, no description and no measurement tells the value. Such a program is stopped where it uses them, and not where they come to be: most programs never look at them. There are four kinds.

| Kind | Where it comes from | Dialects | Kept in |
| --- | --- | --- | --- |
| Undefined by a page | READ of a record shorter than the record area ("READ statement notes", Language Reference 6.4); ACCEPT ... FROM ENVIRONMENT without the variable (HRLHLHPDF801) | IBM; Micro Focus | `Marks` |
| Not filled since OPEN | HOSTFD: the record area is there only while the file is open (HRCDRHCDIR8S), UFI040 | Micro Focus | `Marks` |
| One of two numbers | The `RELATIVE KEY` after READ NEXT or PREVIOUS came to a locked record with another number, 9/068 (HRLHLHPDFB03 of Visual COBOL 2.3 Update 2 ja), UFI037 | Micro Focus | `Marks` |
| After a shorter record | HOSTFD: READ calls the rest of the record area undefined (HRLHLHPDFB02 of Enterprise Developer 2.1), UFI041 | Micro Focus | `Marks` |
| Not known to us | A parameter the description of the input does not have, or `rest = "unknown"`; fields of the SQLCA and ORACA no page settles; the rest of a VARRAW | all | `Unknown` |

A fifth question is not one of bytes but of time: with HOSTFD, whether the file is open at all when its record area is used (UFI039).

- Users read [the guide](../docs/using/input/README.md) ("Parameters", HOSTFD).
- Cases: [cases/unknown-contents.tsv](cases/unknown-contents.tsv), and for the `RELATIVE KEY` [cases/relative-key-after-lock.tsv](cases/relative-key-after-lock.tsv).

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-runtime/src/undefined.rs` | `Marks`: ranges of addresses with their `Cause` (`Read`, `Accept`, `Opened`, `Rest`, `Locked`) | run, compiled |
| `crates/cobaltite-runtime/src/unknown.rs` | `Unknown`: ranges with a reason as text; `Symbol` for STRING, UNSTRING and INSPECT; `PART`, the unknown part of the text of a dynamic statement | run, compiled |
| `crates/cobaltite-ir/src/undefined.rs` | The rules: what is tracked, used, carried and forgotten | run, compiled, Java |
| `crates/cobaltite-ir/src/unknown.rs` | What each operation and end reads (`places`, `end_places`); `can_arise`, `checked` and `moved` for compiled programs | run, compiled, Java, and HOSTFD |
| `crates/cobaltite-ir/src/hostfd.rs` | Which files a statement or condition reaches; what is refused when the program is lowered | run, compiled, Java |
| `crates/cobaltite-interp/src/unknown.rs`, `files.rs`, `lib.rs` | The checks before each operation, end and condition | run |
| `crates/cobaltite-native/src/undefined.rs`, `crates/cobaltite-llvm/src/emit/undefined.rs` | The same for compiled programs | compiled |
| `crates/cobaltite-java/src/undefined.rs`, `unknown.rs`, `looks.rs`; `Cobol.java` | The same for translated programs. An unknown character is a character of its own (`Cobol.unknownChar`) and moves with the string | Java |

Compiled programs follow `Unknown` for the fields of the SQLCA and the ORACA (`area_not_known`), for the host variables a block of PL/SQL leaves undefined (`undefined_by_block`) or does not give after ORA-01405 (`USQ034`), and for those which get a NULL with UNSAFE_NULL=YES (`host_not_known`).

- `can_arise` tells from all programs of the run whether a statement can leave such bytes. Only then the checks are in the code (`follows_not_known` of `Gen` and `Meta`). Arithmetic in the code itself is checked before it as every operation is, and calls `knows` after each store.
- Each check first asks the flag `cbl_some_not_known`, so a run in which nothing is unknown only tests it.
- A MOVE of characters moves the marks on, and so does one of a number of the areas by its own name (`moves_number`); a CALL hands them to the called program with the storage. STRING, UNSTRING, INSPECT and TRIM, UPPER-CASE, LOWER-CASE and REVERSE move them too (`moved_on`, `moved_by_function`): the entries of the runtime get the name of the item they read, and end the program where a character that is not known has to be compared or converted. What a function gave carries its marks by its number in `Ctx::results` until the next operation (`forgets_results`).
- A field that the program names and the answer of the description lacks is still an error of the description at the statement, in each way. The rest of a VARRAW, which would not be known either, a compiled program refuses at the statement: `can_arise` does not tell it, as nearly every program with SQL would then have the checks.

The rules are in `cobaltite-ir` and not in the three ways, so that all three stop at the same place with the same words. What an operation, an end and a condition look at is one list, `checks.rs`, which does not compile without a line for a new one ([checks-of-operations.md](checks-of-operations.md)); a new operation is also added to `is_followed` or to `forgotten`.

## Data and states

A byte of storage has no mark, or one or more marks with a cause.

| Event | `Marks` | `Unknown` |
| --- | --- | --- |
| READ gives a shorter record | the bytes behind it, up to the end of the area, get `Read(file)` | - |
| READ gives a shorter record of a file with HOSTFD (`rest_in_doubt`) | the bytes behind it get `Rest(file)`; not for lines, which are followed by spaces | - |
| OPEN of a file with HOSTFD | the whole record area gets `Opened(file)` | - |
| READ NEXT or PREVIOUS has 9/068, and the `RELATIVE KEY` has another number than the locked record | the item gets `Locked(file)`; an equal number changes nothing | - |
| CLOSE, or CANCEL of its program | the marks of the area go | - |
| Something is put into the bytes | they go (`defines`) | they go (`knows`) |
| ON SIZE ERROR, and nothing is stored | they stay (`keeps_value`), as the item is as it was | they stay, as the item is as it was |
| MOVE of characters to characters | they go with the bytes, truncated and justified as these, if the program carries marks; `Locked` never goes with them, so the MOVE is its use | they go with the bytes, if the target is not JUSTIFIED |
| MOVE of a number of the SQLCA or ORACA of the program, as SQLERRD(3), SQLERRD(5) or SQLERRML, by its own name, to a number, a numeric-edited item or characters (`moves_number`) | - | all of the target gets them |
| A statement that leaves its item as it was: RETURNING of a program that is not found, UNSTRING without characters for the item | `Locked` stays | - |
| STRING, UNSTRING, INSPECT, TRIM | the marks of what they change go; what they read must have none | they go with the characters; comparing one ends the program |
| A statement that is not followed | the marks of what it can change go, `Opened`, `Rest` and `Locked` stay (`forget_reads`) | the marks of what it puts go |
| Any other use | the program ends | the program ends |

`Accept` marks are not carried by a MOVE: HRLHLHPDF801 tells only that the item is undefined, so the MOVE is already the use.

## Steps

### Before an operation

1. HOSTFD: `hostfd::operation_files` gives the files whose area the operation reaches. One that is not open is UFI039.
2. The places the operation reads must have no marks (`used`, `places`). For an `Opened` mark the point UFI040 is asked, for a `Rest` mark UFI041, for a `Locked` one UFI037.
3. The operation is done. The bytes it puts are defined.

At the end of a block (`end_files`, `end_uses`, `end_places`) and at each leaf of a condition (`condition_files`, `condition_uses`) it is the same. A leaf that AND or OR does not reach is not asked.

Nothing is changed or displayed by a statement that is stopped. Java works by statements and not by operations. It checks all places of a statement at its start, except those an earlier operation of the same statement fills.

### Statements that send or receive an area

EXEC CICS, EXEC DLI, EXEC SQL, screens, messages, JSON, XML and INVOKE check their names and numbers first. The area itself is checked where its bytes are taken, as only then the number of bytes is known: with LENGTH exactly that many count. What they receive is defined byte by byte, so what a shorter answer leaves keeps its marks.

### CALL

The arguments are checked first. After the CALL only the marks of what the called program can change go (`call_forgotten`): arguments BY REFERENCE and the item of RETURNING.

### Programs that carry marks

A MOVE carries `Marks` only in a program in which every statement tells what it changes (`carries_marks`), and only into its own storage that no other program uses (`carries`). Otherwise the MOVE itself is the use. The reason: where all marks have to be forgotten, a carried one would be lost, and the bytes would be read in silence.

## HOSTFD

`area_while_open` is true for a file of a program with HOSTFD, but not for EXTERNAL files, SORT files and files of SAME RECORD AREA (HRCDRHCDIR8S).

- READ, WRITE and the other statements for a closed file keep their status 47, 48 or 49; they are not UFI039. The implicit MOVE of WRITE ... FROM and the implicit fill of FDCLEAR stand at the position of the statement, and are left out by it (`operation_files`).
- A READ takes the marks off the whole area. After a shorter record the rest gets spaces and the mark `Rest`, as READ calls it undefined (HRLHLHPDFB02 of Enterprise Developer 2.1 en, HRLHLHPDFB03 of Visual COBOL 2.3 Update 2 ja, rule 3): UFI041. READ INTO of characters, of a group, or into a group moves only the record then (`length_read`); of a number it uses the whole item, so it asks UFI041 ([files](files.md#decisions)).
- Without HOSTFD nothing is marked and nothing refused: the rest is spaces without a message, though READ calls it undefined there too (`run.files.rest-of-area`, evidence `open`). The user documents say so.
- INITIALIZE does not fill FILLER, so FILLER stays marked.
- With `NOHOSTFD`, or the three points `unguaranteed`, the area is the storage of the program at all times.

Compiled programs keep the range of the open area by the index of the file, not by its name: two programs of a run can have files of one name.

## RELATIVE KEY after a locked record

The READ goes on with 9/068, and the item is marked; the next use of it is stopped, unless something was put into it before.

- `followed_numbers` names the files for which each use is checked, when the program is lowered. `follows_number` leaves out those whose item a CALL passes BY REFERENCE, if a program of the run can keep where it is (`keeps_addresses`: it takes the address of a LINKAGE item, or has STICKY-LINKAGE"2", HRCDRHCDIR6S) or if the program can be called again before it came back. Of all other files the READ itself is refused (`check_number_of_locked`).
- What a statement for a file uses of the item is in `number_uses`: READ by the key, START, and WRITE, REWRITE and DELETE unless the access is sequential; also where another file has the item for DEPENDING ON, ADVANCING, LINAGE or ASSIGN.
- The mark stays with the item. A statement that moves the item on, also in a group, is a use (`carries`), so no copy has to be followed into each kind of statement.
- The mark goes where something is put into the item, not before the statement: `store_result` with ON SIZE ERROR may put nothing there (`keeps_value`), RETURNING only after a program came back (`call_forgotten`), and UNSTRING only into the items it fills (`forgotten`, `uses`). STRING is a use, as it leaves the rest of its item.
- A program with a statement whose uses are told only while it runs (screen, XML, JSON, EXEC CICS, EXEC DLI, INVOKE, USE FOR DEBUGGING) is not followed, also if that statement does not name the item.
- Other refusals come first for a key in a table, which RELATIVE KEY cannot name without a subscript, for STOP with an item, and for the statements of the communication module, which Micro Focus does not have.
- Compiled programs with such a file have no operations inlined, as the checks are in the runtime. In Java the record of the item is an `Area`.

## Decisions

- **Stop at the use, not at the origin.** The first is an error of the program by the manual. The second would stop programs that never look at the bytes.
- **No value is guessed.** No IBM manual from 1983 to 6.4 tells what the rest of the area holds ([the search](../docs/evidence/README.md#ibm-rest-of-area)), and the vendors' compilers are not measured.
- **HOSTFD is a point for each question.** HRCDRHCDIR8S says that the area is allocated at OPEN. The errors COBRT203 and COBRT114 (HRERRHRERR4D, HRERRHRERR2B) name a missing record area only as a possible cause. So neither the error outside OPEN (UFI039) nor the content after OPEN (UFI040) is settled, nor what is after a shorter record (UFI041). Micro Focus may not be measured, so there is no level `measured`.
- **What HOSTFD cannot follow is refused before the program runs**, and only if one of the three points is not accepted. With all accepted there is nothing to follow.
- **`Opened` and `Rest` marks stay when a statement that is not followed runs**: they say what nothing has filled, and forgetting them would let the bytes be read in silence.
- **Unknown bytes in the text of a dynamic statement are kept as a part of the text** (`PART`): the tables in the known part can still be told.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| Use of the record area while the file is not open | the statement, end or condition | UFI039 |
| Use of bytes nothing has filled since OPEN | the same | UFI040 |
| Use of the `RELATIVE KEY` after a locked record; the READ itself where the uses are not followed | the statement, end or condition; the READ | UFI037 |
| HOSTFD: use of what is after a shorter record | the same | UFI041 |
| Use of the rest of a shorter record, or of the item of ACCEPT ... FROM ENVIRONMENT | the same | none, an error of the program |
| Use of bytes that are not known | the same | none; the point of the field, where it has one (USQ035, USQ076, USQ078, USQ118, USQ119) |
| HOSTFD: ADDRESS OF, UNSTRING into the area, CALL BY REFERENCE, screen, CICS, DLI, INVOKE, XML, JSON, a GLOBAL file used in an inner program, items of SELECT and FD, host variables of DECLARE CURSOR | when the program is lowered | none, unless UFI039, UFI040 and UFI041 are accepted |
| READ of a GLOBAL file of an outer program or of an EXTERNAL file gives a shorter record | the READ | none (not yet: only the program's own storage is followed) |
| CALL that passes a record that can be shorter BY REFERENCE, when a program of the run takes the address of a LINKAGE item | before the run | none (not yet) |

## Known limits

- A MOVE of the number from a copy of the SQLCA, or of SQLERRD with a subscript which is no literal, is a look: only the field itself is told apart before the run.
- In Java STRING, UNSTRING, INSPECT and the functions read an area which EXEC SQL marked as a whole: the program ends at the statement, and not at the look at what it gives.
- After ON SIZE ERROR an item with `Marks` loses them, though nothing is stored into it.
- Compiled programs do not follow host variables that a statement other than a block leaves unknown: they stop at that statement. A byte that is not known in the text of a dynamic statement ends them there, where `run` keeps the part and goes on.
- Java does not translate screens, CICS, DL/I and the message control system, so the rules for these are only in `run`, and for CICS and `Marks` in compiled programs.
- A program with STRING, UNSTRING or INSPECT anywhere carries no marks, so a MOVE of marked bytes stops there though the target is perhaps never read.
- A MOVE of a group that has a `RELATIVE KEY` in doubt stops, though the copy of the key is perhaps never read.
- The CWA, and what LOAD with HOLD has loaded, must be known at the end of a task when a next task is pending, also if that task never reads them.
