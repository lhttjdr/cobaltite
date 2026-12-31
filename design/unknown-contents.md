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

- Users read [the guide](../docs/using/input/README.md) ("Parameters", HOSTFD), and for IBM [what a shorter record leaves undefined](../docs/using/other-results.md#items-which-a-shorter-record-leaves-undefined): also that a CALL uses the bytes of its arguments and the rest of the record only for a longer parameter or for `[[calls]]` and MQ (DL/I asks only for the bytes it uses: [dli.md](dli.md#the-bytes-which-a-call-uses)), and that the item of RETURNING stays undefined when ON EXCEPTION is done; in Java not yet where a parameter which the program called uses is longer than its argument.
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

The rules are in `cobaltite-ir` and not in the three ways, so that all three stop at the same place with the same words. What an operation, an end and a condition look at is one list, `checks.rs`, which does not compile without a line for a new one ([checks-of-operations.md](checks-of-operations.md)); a new operation is also added to `is_followed` or to `stored_into`.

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
| A statement that leaves its item as it was: RETURNING of a program that is not found, UNSTRING without characters for the item | `Locked` stays; with RETURNING `Read` stays too | - |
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

A CALL uses the bytes of its arguments, and what is after an argument in its record only if what is called can reach it. All of this is for `Marks` of READ (`files.rest-of-area = undefined`, the dialects of the IBM mainframe). A program of Micro Focus has none of them, and nothing changes for it.

**Run, compiled programs and Java do what this section says.** Where Java differs, and what it cannot do yet, is in [In Java](#in-java).

**What the pages say** (Enterprise COBOL 6.4 Language Reference, SC27-8713-03):

- BY REFERENCE "the corresponding data item in the calling program occupies the same storage area as the data item in the called program" (p. 320).
- The items of both "must describe the same number of character positions" (p. 320), "must contain the same number of bytes" (p. 261). So a parameter as long as its argument reaches nothing after it, and a longer one is an error of the program, which is told only where it meets undefined bytes.
- A group with OCCURS DEPENDING ON is passed with its maximum length, also where the item with the number is in it (pp. 205, 206). So an argument `R` of this kind uses all of its bytes.
- "If an EXCEPTION or OVERFLOW occurs, identifier-5 is not changed" (RETURNING, p. 323), and the program which cannot be made available is such an exception.

**Two questions, at two moments:**

| Question | Asked | By |
| --- | --- | --- |
| Are the bytes of the arguments defined, and what finds them; with a GLOBAL file, its whole record | before the statement, when it is not known yet what is called | `call_uses`, as `Check::Given` |
| Are the bytes after an argument defined, as far as what is called reaches | when it is known what is called and where each argument is, and before it is entered | `reach_behind` |

`call_uses` tells the record of an argument BY REFERENCE of a CALL as a kind of its own, `Check::Behind`; for LINK, XCTL, INVOKE and a function of the user it stays `Check::Given`. Its other condition, the record of a GLOBAL file, is apart from that and stays `Given` for each CALL, as a contained program uses that record as its own. Who takes which:

| List | Has | Taken by |
| --- | --- | --- |
| `end_uses` | `Defined`, `Given` and `Behind` | Java (`looks.rs`, for the variables of loops), HOSTFD (`end_files`) |
| `end_uses_before_call` | the same without `Behind` | run (`next`, and there the list for `Memory::listed`), compiled (`before_end`), Java (`Translator::end_uses`) |
| `end_uses_of_routine` | neither `Given` nor `Behind`, as before | all three |
| `call_forgotten` | the arguments BY REFERENCE and the item of RETURNING | Java (`looks.rs`, for the variables of loops) |
| `call_forgotten_before` | the same without the item of RETURNING of a CALL or INVOKE, in a program which can have undefined bytes | run and compiled (`forget_called`), Java (`undefined_before`) |

**How far something reaches**, from the start of the argument, never past the end of its record:

| What is called | Reach |
| --- | --- |
| A program, parameter *n* | `Program::parameter_sizes[n]` |
| A program, an argument for which it has no parameter | nothing |
| Something else which answers the CALL (`answers`: `[[calls]]`, MQ) | the end of the record, as its parameters are not known |
| A routine which asks for the bytes it reads itself (`calls_routine`, as those of SQLLIB, and DL/I where it is executed: [dli.md](dli.md#which-call-it-holds-for)) | nothing here: `end_uses_of_routine` is asked, as before. DL/I asks for the bytes its page tells the program to fill ([dli.md](dli.md#the-bytes-which-a-call-uses)) |
| Nothing: no program has the name and nothing answers | nothing. ON EXCEPTION or ON OVERFLOW is done, or the run ends with "there is no program" |

**`parameter_sizes: Vec<Option<usize>>`** of `cobaltite_ir::Program`, one for each of `parameters`, filled in `lower.rs` when the records have their places: over all entries `(Area::Parameter(n), address)` of `Lowerer::records`, the greatest `address + layout.total()`. So these count without a rule of their own:

- an item of level 01 which redefines the parameter and is longer. One which is a parameter itself has another number, and its own argument (p. 261, "the last value passed");
- OCCURS DEPENDING ON with the most occurrences. The program called can raise the number, and a subscript up to the most is executed whatever the number is.

`None` is "no most": a record with OCCURS UNBOUNDED (`is_unbounded`) or without a layout. It reaches the end of the record.

`USING A A` is one parameter (`header` puts an item into `parameters` once), so there is one size, that of A, and both names take number 0 (`Takes::numbers`). `taken` gives it the last argument of the two. An argument which no name takes comes behind it, with number 1: there is no such parameter, and it reaches nothing. So `CALL 'SUB' USING S R3 R3` asks for the second argument by the size of A, and for the third not at all.

**`reach_behind(caller, argument, called, n) -> Option<Reach>`** in `cobaltite_ir::undefined`, with `Reach::Bytes(usize)` or `Reach::ToEnd`, is the one place that decides whether there is anything to ask. `None` (nothing to ask) if one of these holds:

1. The argument is not BY REFERENCE, or is a copy made for the CALL (`is_copy`), or is OMITTED.
2. Its area is neither `Area::Own`, in the record of a file which `tracks`, nor `Area::Parameter` or `Area::OuterParameter`. Marks of READ are only in the records of files: a MOVE carries them to other storage only in a program without a CALL (`carries_marks`, as the end of a CALL tells no `end_forgotten`). A program called sees them only through its parameters. An `Area::Based` needs no question: a parameter is one only where its address is taken or set, and such a run is refused before it starts (`refused_calls`).
3. The called program has no parameter *n*.
4. The size is told and is not more than `known_size()` of the argument. With a length which only the run tells (`R(1:N)`) it is asked.

`reach_of_answer(caller, argument)` is the same with 1 and 2 alone, and gives `ToEnd`. It is asked only where `answers` is true and `is_routine` is false, so not for DL/I where it is executed. `can_leave_short(programs)`, some file of the run `tracks`, guards both: without such a file no way has any code or check for this.

**The bytes asked for** begin at the start of the argument and not behind it: the argument itself was asked for before, and so one range is enough.

**A parameter which is passed on** is asked for at the CALL which passes it on, in the program which does so. The marks are kept by address, so it does not matter whose storage it is. SUB with 3 bytes which passes them to SUB2 with 6 stops at the CALL of SUB2, and only if it gets there. No chain of programs is followed in advance, so a program which calls itself with `A(2:)` needs no limit.

**In run and compiled programs:**

| Way | A program is called | Something else answers |
| --- | --- | --- |
| run | the end of `arguments_for` (`entries.rs`), for both of its results: with the arguments as `taken` and `without_eib` give them, and the ranges it found, which go to the end of the record. So a CALL by literal, item and pointer and a function of the user pass there | `call` (`lib.rs`), in `Callable::Described`, after `counts_prototype`: if `answers` and not `is_routine`, each argument by `argument_range` |
| compiled | `call_found_to` (`emit.rs`), after the loop over `taken.asks` and after `cbl_eib_arguments`, for `CallArguments::Arguments`, with the pointers and lengths of the loop over the arguments | the start of `described` (`emit.rs`), which literals, items and pointers use |

"Something else answers" is what `answers` says and `is_routine` does not: `[[calls]]` and MQ, and DL/I only where it is not executed; where it is executed, DL/I is a routine which asks for its bytes itself ([dli.md](dli.md#which-call-it-holds-for)).

- Compiled programs call three functions of the runtime, all behind `cbl_some_undefined`: `cbl_used_behind(ctx, ptr, len, reach, argument, called, parameter)`, with -1 for `ToEnd`; `cbl_answered(ctx, program, name, name_len)`, which asks `Ctx::answers` and that it is no routine (`cbl_calls_routine`); and, only if that is so, `cbl_used_by_answer(ctx, name, name_len, ptr, len, argument)` for each argument. `cbl_answered` comes before the arguments are found, as in run: where nothing answers, an argument which cannot be found, by a subscript which is not valid or as a parameter which is not there, must not end the CALL, whose ON EXCEPTION is done (UKC-132). A null pointer, for OMITTED, has the length 0.
- LINK and XCTL: `link` and `transfer` of run (`cics.rs`) and of the native runtime (`cics.rs`) check the bytes of the COMMAREA for marks of READ as soon as `commarea_in` has them, exactly as many as LENGTH tells, with the words of `sent`. LENGTH can be more than the parameter has, and the program started does not look for marks. Bytes which are not known (`Unknown`) go on with LINK as they did.

**Order.** All before is as it was: the name of the program, the arguments with their own undefined bytes, the marks which are forgotten, RETURNING and the number of parameters. The question about the rest comes last before the program is entered; nothing of the called program has run and none of its storage is made. What a program displayed before it passes its parameter on has been displayed.

**After the CALL** (`call_forgotten_before`): the marks of the arguments BY REFERENCE go before it, as the program called can change them. Those after an argument stay; if the program could reach them, there were none. The item of RETURNING loses its marks where it gets the value, as many bytes as it has then (a group with OCCURS DEPENDING ON not its maximum length, UKC-134), and keeps them when nothing is called. If it lost them before, the question about the rest would find none in `CALL 'SUB' USING R3 RETURNING R2`.

| Where the item gets the value | Its marks go |
| --- | --- |
| run, a program came back | `leave` (`self.defines`), there already |
| compiled, a program came back | `cbl_move_to`, there already |
| run and compiled, `returning` of `[[calls]]` | new: `defines` in `call_described` before `give_in_source`; `cbl_described_given` calls `defines` in place of `knows` |
| DL/I, MQ and routines of SQLLIB, which give none (`returning_from`) | they stay |

For LINK, XCTL, INVOKE and functions both lists are the same.

### In Java

Java asks the same two questions at the same two moments, with the same rules of `cobaltite_ir::undefined`. Only a run with such a file is translated differently.

**No parameter changes its storage for this.** A parameter stays a field with a copy, or the storage of its argument, as the rest of the translator decides. So nothing which Java translates today is refused. A check stops where the interpreter stops (a place with `slides` apart, below). That can be where Java runs today: a recursive program which has the file can read a shorter record while a program which it called still holds the record, and that one then passes its parameter on.

**The run.** `can_leave_short` guards all which follows: `reach_behind` is `Some` for a parameter also in a run without such a file. It takes `impl IntoIterator<Item = &'a Program>` instead of `&'a [Program]`, so that Java gives it `world.all.iter().map(|(_, l)| *l)`; `World` keeps the answer.

**The lists** (`cobaltite-java/src/undefined.rs`):

- `Translator::end_uses` takes `end_uses_before_call` where it took `end_uses`. LINK, XCTL, INVOKE, functions and GLOBAL files have `Given` and keep their check.
- `undefined_before` forgets `call_forgotten_before` where it forgot `call_forgotten`. So the item of RETURNING keeps its marks until a program which came back stores into it. Each store goes through `Area.put` or `Area.fill`, which take the marks off the bytes written; no line of its own is needed. An item of RETURNING which the program called never names is refused already (`CALL with RETURNING of SUB, which does not set what it returns`), and one which is never set is shared only for Micro Focus, which has no marks of READ.
- `read_by_looks` stays with `end_uses` and `call_forgotten`: it only decides which variables of loops are fields.

**Where an argument is.** The check needs the storage which has the marks, and where the argument starts in it, as two Java expressions:

| Argument of the program which calls | Storage | Start |
| --- | --- | --- |
| in a record of a file which `tracks` | the record area of the file, an `Area` | the address of the place less that of `File::record` |
| in a parameter `m`, of the program or of one around it | the field `behind` of `m` (below), which can be null | the address of the place, which counts from the start of the parameter |
| anything else | none | - |

To the address come each subscript (`index` times `stride`) and `(start - 1) * width` of a reference modification. A place with `slides` has the start 0 and reaches to the end: that asks more than the interpreter, and no more than the whole record. Only the address is used, never the area of the item: a level 66 item, a binary item and a part need nothing of their own.

**Which parameters have `behind`.** `World::carried`, one set of parameter numbers for each program, found once from the blocks of programs (not of methods and functions, whose parameters never have marks) which end in `End::Call`, until nothing is added. For a CALL in X which can be for Y (`programs_called`) and an argument number `n` in parameter `m` of X, or of a program around it, `m` of that program is in `carried`:

1. if `reach_behind(X, a, Y, n)` is `Some`, as X passes on what is after it;
2. or if the argument is BY REFERENCE, no copy, and `n` is in `carried` of Y.

The class of such a program has a field `Cobol.Area` for each of these parameters. Each CALL of the program sets each of them, whoever calls: for an argument BY REFERENCE, no copy and not omitted, which has a storage by the table, `Cobol.behindFrom(storage, start)` (`within(start, 0)`: no characters, only the place; null where the storage is null or ends before it); else null. All values are taken (`kept`) before one is set, as a recursive program can pass its own. Where the program can be running (`is_again`), the fields are saved before and restored after `run()`, as `arguments_given` is.

**The check** is emitted by `call_one` (`calls.rs`), the one place through which a literal, an item, a pointer and `WHENEVER ... DO CALL` enter a program. It stands after `check_returned_is_there` and before `keeps_given = false` and the lines of `later`: what can end the run for another reason comes first, as in the interpreter, and a recursive program still has its own parameters. Not for an INVOKE (`self.invoked`), nor for an entry point.

- For each `call.arguments[n]` for which `reach_behind(self.ir, argument, to.ir, n)` is `Some`: `Cobol.usedBehind(storage, start, reach, name, called, parameter);`, with -1 for `ToEnd`, `name` the place of the argument, `called` `to.ir.name`, `parameter` `to.ir.parameters[n]`, each with `encoded::quoted_text`. `repeated::arranged` has put the arguments of `USING A A` in the order of the parameters before.
- `usedBehind` (`Cobol.java`) does nothing for a null storage. Else it looks at the root of the storage, from where that starts plus `start`, for `reach` characters or to the end of the root, for a mark of READ (`point == null`), and throws the words of `text_behind`, with the file of the mark. The words which `usedPart` ends with and these are one method, as `left_undefined` of the runtime is.
- The root is the record (with SAME RECORD AREA that of all its files, as long as the longest, which is also where `Argument::end` is in the IR), so its end is the end which the interpreter has in `argument_range`.

Java has nothing which answers a CALL but routines which ask for their bytes themselves (no description of the input with `[[calls]]`, DL/I or MQ is translated), so there is no `reach_of_answer`.

**A part whose length only the run knows**, as `R(1:N)`. The program called has the storage behind the `N` characters, as far as its parameter goes; a copy of the part has spaces there. So for an argument for which `reach_behind` is `Some`, whose parameter is used and not unbounded:

1. The written start and length are checked first, at the place where the argument is given, by `measured_part` (`calls.rs`): `R(1:0) is not within its 6 characters`, `R(0:2)`, `R(1:9)`, as today. `measured_part` has the values of start and length in local variables; a part of a parameter which can be empty stays refused as now.
2. Then the parameter gets as many characters as it has (`size`), from the start of the argument, as far as they are there; spaces behind that. Never fewer than the length written, as a parameter shorter than the part takes its first characters only.

| Argument | The characters come from |
| --- | --- |
| in a record of a file which `tracks` | the record area, from the address of the argument, to the end of the record (also past the item: `R1(2:N)` goes on into `R2`) |
| in a parameter | the item itself, from the start of the part, to its end |

All of these bytes of a record are asked for by the check. Nothing is copied back: a part which the program called changes is refused by `take_back` when it is translated (`CALL with a part of R, which the program changes`), as before. A group with OCCURS DEPENDING ON needs nothing: Java passes what the interpreter passes, or stops as it does.

**What Java does not do yet:**

- A parameter which the program called uses, and which is longer than what Java knows of the argument: the item, or the length written in its reference modification. By a literal the program is refused when it is translated (`CALL with R1, which is shorter than A`), also when the rest is filled. By a name in an item or a pointer, `fits` (`calls.rs`) leaves the program out before `call_one` is reached, and the CALL ends the run: `SUB cannot be called here`. So `R1(1:N)` with `R1` of 3 bytes and `A` of 6 goes these two ways whatever `N` is.
- A part of an item of a parameter which goes beyond the item, as `A1(2:N)` with `A2` behind `A1`, has spaces there, where the interpreter has the bytes behind.
- A part which goes beyond the end of its record, as `R(5:N)` of 6 bytes for a parameter of 3, has spaces there, where the interpreter stops if the program called uses them.
- `R(1:N)` with `N` less than the parameter is a copy with spaces behind it where the item is neither in a record of a file which `tracks` nor in a parameter, as in WORKING-STORAGE, and in every run without such a file.

**What changes for programs which Java ran before**, all of them with such a file:

| Program | Before | Now |
| --- | --- | --- |
| A CALL with a part of a shorter record, nothing longer | stops at the CALL | runs |
| A longer parameter which is not used, passed directly or passed on; OCCURS UNBOUNDED; no program of the name without a phrase | stops at the CALL, `F is used` | stops with the words of `run` |
| A CALL by item or pointer with a longer parameter which is used | stops at the CALL, `F is used` | stops there, `cannot be called here` |
| ON EXCEPTION of a CALL with RETURNING, then a use of its item | shows what is in the bytes | stops at the use, as `run` |
| `R(1:N)` of a record or a parameter, `N` less than the parameter | spaces behind the `N` characters | the bytes of the record (of a parameter: of the item), as `run` |
| A recursive program reads a shorter record while a program called holds it, which then passes it on to a longer parameter | runs | stops at that CALL, as `run` |

The programs of the rows UKC-135 to UKC-156 and their expected results are in [the rows of Java](#the-rows-of-java).

### Programs that carry marks

A MOVE carries `Marks` only in a program in which every statement tells what it changes (`carries_marks`), and only into its own storage that no other program uses (`carries`). Otherwise the MOVE itself is the use. The reason: where all marks have to be forgotten, a carried one would be lost, and the bytes would be read in silence.

### The programs of the rows UKC-070 to UKC-134

Each row tells what differs from this pair. `S` is the FILE STATUS, `NM` an item with the name `SUB`. "Full" is the same program with `MOVE 'GHIJKL' TO R WRITE R`: it shows that a program is right apart from the shorter record.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'f.out' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 6.
       01 R.
          05 R1 PIC X(3).
          05 R2 PIC X(3).
       01 R3 PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 NM PIC X(8) VALUE 'SUB'.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'GHI' TO R3 WRITE R3 CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SUB' USING R3
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION USING A.
           DISPLAY 'SUB ' A
           GOBACK.
       END PROGRAM SUB.
```

## The rows of Java

The programs are the pair of UKC-070 to 134 above; `R` is `R1` and `R2`, 3 bytes each. These rows go into [cases/unknown-contents.tsv](cases/unknown-contents.tsv) with their tests.

| Id | Situation | Expected in all three ways | Page |
| --- | --- | --- | --- |
| UKC-135 | SUB (3) passes A to SUB2 (3), which passes it to SUB3 (6) which uses nothing of it; record of 3 | Stops at the CALL in SUB2: what is after A in its record is used by SUB3 | p. 320 |
| UKC-136 | SUB (3) passes A to SUB2 (6), which uses nothing of it; `MOVE SPACES TO R2` after the READ; record of 3 | Runs | pp. 320, 429 |
| UKC-137 | `CALL 'SUB' USING R(1:N)`, N = 2, A of 3, record of 6 `GHIJKL`; SUB displays A | `GHI` | p. 320, BY REFERENCE: the same storage |
| UKC-138 | The same, record of 3 `GHI` | `GHI`: the third byte is defined | p. 429 |
| UKC-139 | The same, record of 2 `GH` | Stops at the CALL: what is after R in its record is used by SUB | pp. 320, 429 |
| UKC-140 | SUB (3) calls `SUB2 USING A(1:N)`, N = 1, SUB2 describes 2 and displays it; record of 6 | `GH` | p. 320, BY REFERENCE |
| UKC-141 | SUB passes A (3) by a name in an item to SUB2 (6), which uses nothing of it; record of 3 | Stops at the CALL in SUB: what is after A in its record is used by SUB2 | p. 320 |
| UKC-142 | SUB has a group of X and 99 as A and passes it to SUB2 (6), which uses nothing of it; record of 6, and of 3 | Record of 6: runs. Of 3: stops at the CALL in SUB | pp. 320, 429 |
| UKC-143 | SAME RECORD AREA for F (3 to 6) and G (9); record of F of 3; `CALL 'SUB' USING R1`, A of 9 which SUB does not use | Stops at the CALL: what is after R1 in its record is used by SUB, with the name of F | p. 429 |
| UKC-144 | A run with such a file: `W(1:N)` of WORKING-STORAGE, N = 2, A of 3 | `run` and compiled: three bytes of W. Java: a space as the third, state `defect` | p. 320, BY REFERENCE |
| UKC-145 | A run without such a file: SUB calls `SUB2 USING A(1:N)`, N = 1, SUB2 describes 2 | `run` and compiled: two bytes. Java: translated as today, a space as the second, state `defect` | p. 320, BY REFERENCE |
| UKC-146 | A `PIC S9(4) COMP` parameter which SUB passes on to SUB2, in a run with such a file, the item in WORKING-STORAGE | Runs as today | p. 320 |
| UKC-147 | `CALL 'SUB' USING R(5:N)`, N = 2, record of 6, A of 3 of which SUB displays A(1:2) | `KL` | p. 320 |
| UKC-148 | A level 66 item of WORKING-STORAGE to a parameter which SUB passes on to a longer unused one | Runs | p. 320 |
| UKC-149 | UKC-137 where SUB does `MOVE 'XYZ' TO A`; DISPLAY R after the CALL | `run` and compiled: `XYZJKL`. Java refuses it when it is translated, `CALL with a part of R, which the program changes` | p. 320, BY REFERENCE |
| UKC-150 | `CALL 'SUB' USING R(1:N)`, N = 0, A of 3, record of 6 | Ends with `R(1:0) is not within its 6 characters`, as today | p. 75, Reference modification |
| UKC-151 | `R(N:J)`, N = 0, J = 2 | Ends with `R(0:2) is not within its 6 characters`, as today | p. 75, Reference modification |
| UKC-152 | OWNER RECURSIVE has the file; SUB holds A, calls OWNER, which reads a shorter record; SUB then passes A to SUB2 (6), which uses nothing of it | Stops at the CALL in SUB: what is after A in its record is used by SUB2. Java ran this before | p. 429 |
| UKC-153 | SUB (3) passes A to SUB2 (6) unused. CALL with R1 of a record of 6; a READ of 3; CALL with `W` of WORKING-STORAGE | Both CALLs run: the field of the second is null | p. 320 |
| UKC-154 | SUB RECURSIVE (3), called with R1 of a record of 3, calls itself with an item of WORKING-STORAGE, then passes its A to SUB2 (6) | The inner CALL runs; the outer one stops at the CALL of SUB2: the field is saved and restored | p. 429 |
| UKC-155 | `R1(2:N)`, N = 1, R2 behind R1, A of 3, record of 6 `GHIJKL` | `HIJ` | p. 320, BY REFERENCE |
| UKC-156 | SUB with a group of A1 X(3) and A2 X(3) calls `SUB2 USING A1(2:N)`, N = 1, A of 3 | `run` and compiled: `HIJ`. Java: `H` and spaces, state `defect` | p. 320, BY REFERENCE |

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
- The mark goes where something is put into the item, not before the statement: `store_result` with ON SIZE ERROR may put nothing there (`keeps_value`), RETURNING only after a program came back (`call_forgotten`), and UNSTRING only into the items it fills (`stored_into`, `uses`). STRING is a use, as it leaves the rest of its item.
- A program with a statement whose uses are told only while it runs (screen, XML, JSON, EXEC CICS, EXEC DLI, INVOKE, USE FOR DEBUGGING) is not followed, also if that statement does not name the item.
- Other refusals come first for a key in a table, which RELATIVE KEY cannot name without a subscript, for STOP with an item, and for the statements of the communication module, which Micro Focus does not have.
- Compiled programs with such a file have no operations inlined, as the checks are in the runtime. In Java the record of the item is an `Area`.

## Decisions

- **Stop at the use, not at the origin.** The first is an error of the program by the manual. The second would stop programs that never look at the bytes.
- **The rest of a record is asked for where the program called is known**, and not before the CALL. Asked there, each CALL with a part of a shorter record would stop, also where both programs describe the same bytes, as p. 320 has it.
- **What a parameter describes counts, not what the program does with it.** A longer parameter is against p. 320 already, and what a program does with the bytes of an item is not worked out before it runs.
- **A parameter passed on is asked for where it is passed on.** Ruled out: how far each parameter reaches through all programs, worked out in advance. For a name in an item it would take the longest parameter of every program of the run, and for a CALL behind an IF the program which is not called, and so stop programs which use no undefined byte.
- **ENTRY needs no question**: ENTRY with parameters is refused for IBM before the run.
- **It costs compiled programs nothing where lengths agree.** Code is made only in a run with such a file, and there only for an argument which is shorter than its parameter, or whose length only the run tells. Inlined arithmetic stays as it is: `has_tracked` does not change.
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
| CALL: a program called has a longer parameter, and the rest of the record is undefined | the CALL, before the program is entered: `what is after R3 in its record is used by SUB, whose parameter A is longer, but READ left it undefined, as the record of F was shorter (…)` | none, an error of the program |
| CALL: something else than a program answers | the CALL: `what is after R3 in its record can be used by SUB, which is no program of the run, but READ left it undefined, as the record of F was shorter (…)` | the same |
| CALL that passes a record that can be shorter BY REFERENCE, when a program of the run takes the address of a LINKAGE item | before the run | none (not yet) |

`(…)` is the source which the text of a use has too: `cobaltite_runtime::undefined` makes the two texts beside `text`, for run and compiled programs. `SUB` is `Program::name`, or for an answer the name as `no_program` shows it; `A` is `Program::parameters[n]`. DL/I where it is executed is no such answer: it is a routine which asks for the bytes it uses ([dli.md](dli.md#the-bytes-which-a-call-uses)), and ends with its own refusal when an argument is not what its page requires.

What helps, for the first two: describe the parameter with the length of the argument, or fill the rest after the READ (`MOVE SPACES TO R2`).

## Known limits

- A parameter with OCCURS DEPENDING ON or OCCURS UNBOUNDED counts with the most it can have, though the program called perhaps stays within the number of occurrences: where it raises the number is not looked for. A record with such a table can be passed BY CONTENT, which copies the occurrences there are.
- A CALL in a program with a GLOBAL file whose record has undefined bytes stops, whatever it calls: also a program which is not contained, and one which is not there.
- Java does not give a parameter more than its argument in all cases ([In Java](#in-java), "What Java does not do yet").
- LINK and XCTL with a part of such a record stop in the program which has the file, whatever the program started describes.
- A program called again before it came back can read a shorter record into storage which another program still has as its parameter; that program is not stopped where it uses those bytes.
- A MOVE of the number from a copy of the SQLCA, or of SQLERRD with a subscript which is no literal, is a look: only the field itself is told apart before the run.
- In Java STRING, UNSTRING, INSPECT and the functions read an area which EXEC SQL marked as a whole: the program ends at the statement, and not at the look at what it gives.
- After ON SIZE ERROR an item with `Marks` loses them, though nothing is stored into it.
- Compiled programs do not follow host variables that a statement other than a block leaves unknown: they stop at that statement. A byte that is not known in the text of a dynamic statement ends them there, where `run` keeps the part and goes on.
- Java does not translate screens, CICS, DL/I and the message control system, so the rules for these are only in `run`, and for CICS and `Marks` in compiled programs.
- A program with STRING, UNSTRING or INSPECT anywhere carries no marks, so a MOVE of marked bytes stops there though the target is perhaps never read.
- A MOVE of a group that has a `RELATIVE KEY` in doubt stops, though the copy of the key is perhaps never read.
- The CWA, and what LOAD with HOLD has loaded, must be known at the end of a task when a next task is pending, also if that task never reads them.
