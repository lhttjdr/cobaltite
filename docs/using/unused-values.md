# When `check` or `lint` says something else about unused values

What to know when `cobaltite check` or `cobaltite lint` has a new remark `DAT001`, `DAT002` or `DAT003` for a program that did not change, or has one less than an older version of Cobaltite.

Related: [lint](lint.md) · [the graph](../ai/graph-export/README.md#a-graph-written-by-an-older-version) · [all docs](../README.md)

**The remarks follow what the statement does with the item: a host variable which PL/SQL only reads needs a value, and an item which a called program or method gets is used.** Programs run as before; only the remarks differ.

## Who is affected

| Statement | Older versions | Now |
| --- | --- | --- |
| Pro\*COBOL: `EXEC SQL CALL` or a block of PL/SQL with a host variable that is only read, as in `:A + 1` | nothing | `DAT003` if the item never gets a value |
| Pro\*COBOL: a block of PL/SQL which only gives a host variable a value, as `:A := 1` | nothing | `DAT001` if the value is never used |
| Pro\*COBOL: a host variable of `EXECUTE ... USING`, if the prepared text can give it a value: a block of PL/SQL, `CALL`, `RETURNING`, or a text which is not a literal in the file | `DAT003` if nothing else gave it a value | nothing |
| Micro Focus: the item after `RETURNING` of `INVOKE` | `DAT001` if nothing else used it | nothing: the method gets the item, with its value |
| Micro Focus: an argument in the parentheses after a method, `OB::M(A)` | `DAT003` if A never got a value | nothing, as for `INVOKE OB "M" USING A`: the method can give it a value. With `BY VALUE`, `BY CONTENT` or in an expression as before |
| Micro Focus: the item of `INVOKE A AS C "m"` | `DAT003` if nothing else gave A a value; `CAL002` for a program which A named before | nothing: the method can read it and give it a value. `DAT002` if A is used before that, and `CAL001` for `CALL A` after it ([example](#other-remarks-the-item-of-invoke--as)) |
| Db2 and OpenESQL: an SQLDA without a colon, as in `DESCRIBE S1 INTO DA` | `DAT001` for `SQLN` and `DAT003` for `SQLD`, as if nothing named DA | nothing, as for `:DA`; `DA is not defined` if it is not described |
| Micro Focus: `T(1)::E(2)`, with subscripts | the table T was taken as used in the same way, and after `COMPUTE` nothing was said about E | as for `E(1 2)`: `DAT001` and `DAT003` for E and for the other items of T |
| Micro Focus: the statements after `GETTER` and `SETTER` of a property | nothing | `DAT001` and `DAT003`, as in a method |
| Micro Focus: `SELF::N` | `lint` said `DAT010` (never referenced) for N if nothing else named it | nothing: N is referenced |
| Micro Focus: `C::N` in the class C ([its STATIC item](methods.md#an-item-named-by-its-class)) | `lint` said `DAT010` for N if nothing else named it | nothing: N is referenced |
| Micro Focus: `WAIT T`, T a thread or event pointer which nothing else names | `lint` said `DAT010` (never referenced) for T | nothing: WAIT reads T |
| `SET N TO LENGTH OF A`, A named by nothing else | `lint` said `DAT010` (never referenced) for A | nothing: A is named; an A which is not described is told as `A is not defined` |
| `SET N TO LENGTH OF A` or `SET IX TO LENGTH OF A` | `run`, `compile` and `java` refused the program: `A is not defined` | it runs: N gets the length of A |
| Micro Focus: `WAIT FOR TH RETURNING A STATUS N`, A and N not read after it | nothing from `check`; `lint` said `DAT010` for TH if nothing else names it | `DAT001` for A and for N; no `DAT010` for TH |
| `SET LENGTH OF L TO N`; `ACCEPT ... CURSOR N` | `DAT003` for N if N gets no value | the same. What is newly told as written by these, by `WAIT`, `CREATE`, `CATCH` or by `SORT` and `MERGE` refuses no program, also for an item with `CONSTANT` |
| `INITIALIZE G REPLACING NUMERIC DATA BY 5` | all items in G were taken as given a value | only those of the category (HRLHLHPDF90B): `DAT003` for another one which never gets a value |
| `FUNCTION LENGTH(X)` | X was taken as used | only its length is (HRLHLHPDF70O), as for `LENGTH OF X`: `DAT001` if the value of X is not used elsewhere, and no `DAT003` for the function alone |
| Micro Focus: the item of `CURSOR IS` in `SPECIAL-NAMES`, if each `ACCEPT` of the program is without the screen, as `ACCEPT X` | nothing | `DAT001` if the item gets a value: only an `ACCEPT` from the screen uses it (HRLHLHPDF801) |
| Micro Focus: the item of an `ACCEPT` from the screen without `UPDATE`, `SECURE` and `NO-ECHO`, as `ACCEPT X AT 0101` | `DAT001` if nothing else used it | nothing: the statement shows what is in the item. `DAT002` for another statement before it which uses X without a value, as `ADD 1 TO X` ([example](#fewer-remarks-accept-from-the-screen)) |
| RM/COBOL: the item after `GIVING` of `CALL` | `DAT001` if nothing else used it | nothing: the program gets the item, with its value |
| Micro Focus: `CALL 'SUB' USING A RETURNING A`, if SUB has no `RETURNING` in its header and uses its parameter | nothing in some versions, `DAT002` in others | `DAT002` if A has no value before the `CALL` |
| `ACCEPT A FROM B`, B an item | `B is given a value, but it is never used` (`DAT001`), which is not true | nothing; `B is used, but never given a value` (`DAT003`) if nothing gives B one, but for GnuCOBOL, which has a first value |
| `DISPLAY A UPON B`, B an item, also a handle of ACUCOBOL-GT | nothing | `DAT003` as for `ACCEPT` |
| `ACCEPT ... ON EXCEPTION M` of an `ACCEPT` from the screen | `DAT003` for M if nothing gives it a value | nothing; `DAT001` if M is not used after |
| `JSON PARSE D INTO G SUPPRESS X OF G` | `DAT001` for X when the rest of G is used | nothing |
| `DISPLAY` or `ACCEPT` ... `PIC` ... `DEPENDING ON N` (GnuCOBOL) | the name is not looked up: no use of N, so `DAT001` for a `MOVE` to N; an undefined N is not told | N counts as used and given a value: no `DAT001`; `check` tells N is not defined if it is not described |
| `DISPLAY` or `ACCEPT` ... `PIC` ... `LOCALE SIZE IS N` (GnuCOBOL, ILE, Hitachi, ISO 2002 and later) | no use of N, so `DAT001` for a `MOVE` to N, and `DAT003` for a read of N elsewhere without a value (ILE, Hitachi, ISO 2002 and later; GnuCOBOL has none); an undefined N is not told | N counts as used and given a value: no `DAT001` and no `DAT003` at a read of N elsewhere; `check` tells N is not defined if it is not described |
| `ENTER "f" OF B USING A`, B an item | `DAT001` for B if nothing else uses it (the write gives B a value) | nothing when nothing else gives or reads B; `DAT003` if B is read and nothing gives it a value (not in GnuCOBOL). A `MOVE` before keeps its `DAT001` if nothing reads B |
| `EXHIBIT A UPON B`; `REPLY A UPON B` (Hitachi); `CALL "S" OF B` (Tandem); `GENERATE N`; `CALL N "S"` or `ENTRY N "E1"` (a convention, no `SPECIAL-NAMES` entry), the name one of an item | nothing: the graph has `any`, which counts as a use and a value | `DAT001` if the item is given a value and never read; `DAT003` if it is read and never given a value (not in GnuCOBOL) |
| `CALL ... BY VALUE LENGTH OF (A)` | `DAT003` for A if nothing gives it a value | nothing, as for `LENGTH OF A` |
| `PERFORM Q-S (A N + 1)`; `PERFORM Q-S (FUNCTION UPPER-CASE(N))` and `ENTER ... USING FUNCTION UPPER-CASE(N)`: N in an expression or a function, which is read | nothing: `any` counts as a use and a value | `DAT003` if N gets no value, as for any other read; A, an item alone, as before |
| `WAIT`, `RETRY`, `CATCH`, `CREATE`, `RESET`, `OPEN` of a synchronization item, `RECEIVE ... BEFORE TIME` and the other new accesses | nothing: `any` counts as a use and a value | `DAT001` for a new write which is not read; `DAT003` for a new read which gets no value |
| `WAIT FOR N` (N read as a thread or event pointer) | the name was not looked up: `check` said nothing of N | N is an item: `N is not defined` when it is not described |
| Micro Focus: `WAIT` of a qualified or subscripted thread or event pointer (`WAIT T OF G`, `WAIT TT(1)`) | the program was refused, as it did not parse | it parses, and `run`, `compile` and `java` refuse it as not yet (`not supported: WAIT T OF G`) |
| `DISPLAY` ... `CURSOR`, `PROMPT`, `BEFORE TIME`, `TIME-OUT` or `FIRST FIELD` M; `START` ... `STARTING`, `ROLLING` or `TERMINAL` M; `ON EXCEPTION M` behind a `FROM` form of `ACCEPT` (`ENVIRONMENT`, `ESCAPE KEY`, `STANDARD OBJECT`) | `DAT003` for M if M gets no value | nothing (`any`) |
| `START ... INDICATORS ARE B` (ILE) | `DAT003` for B if B gets no value | nothing (`any`) |
| `INVOKE ... ON EXCEPTION N` (Fujitsu, IBM) and `START` of a thread ... `ON EXCEPTION N` (Micro Focus) | without a phrase before it: `DAT003` for N if N gets no value; with `RETURNING` or `GIVING` (`INVOKE`), or `RETURNING`, `IDENTIFIED` or `STATUS` (`START`), before it: `DAT001` for N if N is not read after | nothing (`any`) |
| A table with `OCCURS DEPENDING ON` whose count changes between a write of one item and a read of another in the same record, as in [the example below](#remarks-which-are-gone-an-item-in-a-record-a-count-moves) | `DAT001` for the item written and `DAT003` for the item read, although a run shows the bytes of one in the other | nothing: a count which changes on a way between a write and a read can put the bytes of one where the other is (SC27-8713-03, p. 206; HRLHLHPDF40F) |

- Micro Focus: an item beside one which a program, a method, a section or a user function gets: the remark stays, with [words behind it](#words-in-a-remark-storage-which-is-passed-to-a-program).
- The value after `RETURNING` of such a `CALL` comes when the program is done, not before (HRLHLHPDF804).
- An argument of a stored procedure, as `:A` in `CALL P(:A)`, can be read and written: it has no remark.
- Which method an INVOKE names is not looked at, so A has no `DAT003` either if the method only reads it, as "size".
- The pages: Pro\*COBOL Programmer's Guide 10.2, 6-3 to 6-9, 6-16 and 9-22; HRLHLHDPF602; HRLHLHPDF801; HRLHLHEXAM04; HRLHLHCLANU045F001; GUID-DC9A6B61 and GUID-C5989ABA of Enterprise Developer 11.0; RM/COBOL Language Reference 12, p. 283; clintr0k of Server Express 4.0 SP2; Db2 12 for z/OS SQL Reference SC27-8859-02, p. 1985; ELF1742952514882 of Enterprise Developer 11.0.

## New remarks: a CALL with the same item twice

```cobol
       identification division.
       program-id. pays.
       data division.
       working-storage section.
       01 amount  pic s9(9) comp-5.
       procedure division.
       main-paragraph.
           call "sub" using amount returning amount
           display amount
           stop run.
       end program pays.
       identification division.
       program-id. sub.
       data division.
       linkage section.
       01 p  pic s9(9) comp-5.
       procedure division using p.
       main-paragraph.
           display p
           move 3 to return-code
           goback.
       end program sub.
```

| Item | `cobaltite check --dialect MF` | Older versions |
| --- | --- | --- |
| `amount` | `AMOUNT is used by SUB, but it is not given a value before that` | nothing in some versions, the same in others |

`sub` shows `amount` before it has a value: 3 comes only when `sub` is done. Give `amount` a value before the `CALL`.

## New remarks: Pro\*COBOL

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 amount  pic 9(4).
       01 result  pic 9(4).
       01 total   pic 9(4).
       procedure division.
       main-paragraph.
           exec sql call p1(:amount + 1) end-exec
           exec sql execute
               begin :result := 1; end;
           end-exec
           move 1 to total
           display total
           stop run.
```

| Item | `cobaltite check --dialect MF --sql oracle` | Older versions |
| --- | --- | --- |
| `amount` | `AMOUNT is used, but never given a value` | nothing |
| `result` | `RESULT is given a value, but it is never used` | nothing |

Give `amount` a value before the statement; use `result` after it, or take it out. If it is meant so, turn the rule off for the line ([lint](lint.md)).

## Remarks which are gone: Pro\*COBOL

```cobol
       identification division.
       program-id. prep.
       data division.
       working-storage section.
       01 result  pic 9(4).
       procedure division.
       main-paragraph.
           exec sql
               prepare s1 from 'begin :x := 5; end;'
           end-exec
           exec sql execute s1 using :result end-exec
           display result
           stop run.
```

Older versions: `RESULT is used, but never given a value`. `cobaltite check --dialect MF --sql oracle` has no remark for `result`: the block gives it a value.

## Remarks which are gone: Micro Focus

```cobol
       identification division.
       program-id. inv.
       environment division.
       object section.
       class-control.
           chararray is class "chararry".
       data division.
       working-storage section.
       01 obj    object reference.
       01 result pic 9(9) comp-5.
       procedure division.
           invoke chararray "new" returning obj
           move 1 to result
           invoke obj "size" returning result
           stop run.
```

Older versions: `RESULT is given a value, but it is never used`. `cobaltite check --dialect MF` has no remark for `result`.

## Remarks which are gone: RM/COBOL

```cobol
       identification division.
       program-id. giv.
       data division.
       working-storage section.
       01 result pic s9(4) binary.
       procedure division.
       main-paragraph.
           move 1 to result.
           call "sub" giving result.
           stop run.
```

Older versions: `RESULT is given a value, but it is never used`. `cobaltite check --dialect RM` has no remark for `result`.

## New remarks: Micro Focus

```cobol
       identification division.
       program-id. nat.
       data division.
       working-storage section.
       01 g.
          05 t occurs 3.
             10 e pic 9 occurs 2.
             10 f pic 9.
       procedure division.
           move 3 to t(1)::e(2)
           display f(1)
           stop run.
```

| Item | `cobaltite check --dialect MF` | Older versions |
| --- | --- | --- |
| `f` | `F is used, but never given a value` | nothing |
| `e` | `E is given a value, but it is never used` | the same |

```cobol
       class-id. acct.
       working-storage section.
       01 total  pic 9(4).
       method-id. add-one.
       procedure division.
           move 2 to self::total.
       end method.
       property-id. pr binary-long.
       local-storage section.
       01 rate   pic 9(4).
       01 seen   pic 9(4).
       getter.
           move 1 to seen
           display rate.
       end property.
       end class.
```

| Item | `cobaltite check --dialect MF` | Older versions |
| --- | --- | --- |
| `seen` | `SEEN is given a value, but it is never used` | nothing |
| `rate` | `RATE is used, but never given a value` | nothing |

`cobaltite lint --dialect MF` does not say `DAT010` for `total`, which `self::total` names; older versions said `data item TOTAL is never referenced`.

## New remarks: the item of CURSOR IS

```cobol
       identification division.
       program-id. asks.
       environment division.
       configuration section.
       special-names.
           cursor is cur.
       data division.
       working-storage section.
       01 cur     pic 9(4).
       01 answer  pic x(10).
       procedure division.
       main-paragraph.
           move 101 to cur
           accept answer
           display answer
           stop run.
```

| Item | `cobaltite check --dialect MF` | Older versions |
| --- | --- | --- |
| `cur` | `CUR is given a value, but it is never used` | nothing |

`accept answer` is not from the screen, so the cursor does not go to the place in `cur`. Write `accept answer at 0101` if the screen is meant, and the remark is gone; else take `cur` and its clause out. An `ACCEPT` is from the screen with a screen-name, with `AT`, `FROM CRT`, `WITH`, `MODE IS BLOCK` or an `EXCEPTION` phrase, or with `CONSOLE IS CRT` in the program.

## Fewer remarks: ACCEPT from the screen

```cobol
       identification division.
       program-id. enters.
       data division.
       working-storage section.
       01 city    pic x(10).
       01 street  pic x(10).
       procedure division.
       main-paragraph.
           move "Tokyo" to city
           accept city at 0101
           move "Ginza" to street
           call "form" using street
           stop run.
       end program enters.
       identification division.
       program-id. form.
       data division.
       linkage section.
       01 field   pic x(10).
       procedure division using field.
       main-paragraph.
           accept field at 0201
           goback.
       end program form.
```

| Item | `cobaltite check --dialect MF` | Older versions |
| --- | --- | --- |
| `city` | nothing | `CITY is given a value, but it is never used` |
| `street` | nothing | `STREET is given a value, but it is never used` |

- **The field shows "Tokyo" before anything is typed**, and `form` shows "Ginza": by default the fields are shown "before any data entry is allowed" (HRLHLHPDF801; uiadcf of Server Express 4.0 SP2). So a value which only an `ACCEPT` from the screen shows is used, and there is no remark for an item which is typed and used nowhere else.
- **An item without a value has no new remark at the `ACCEPT`.** With `UPDATE` it still has `DAT003`.
- **As before with `SECURE` or `NO-ECHO`** and without `UPDATE`: only spaces are shown (HRLHLHPDF50Q), so `accept city at 0101 with secure` leaves `DAT001` for `city`.
- **As before with the directive `MS`** and without `UPDATE`: the field starts as spaces (HRLHLHDMSO01U909). And for an `ACCEPT` which is [not from the screen](#new-remarks-the-item-of-cursor-is), as `accept city`.
- If your ADISCTRL turns the display before an `ACCEPT` off, the value is not shown, and there is no remark all the same: Cobaltite does not read that file.

## Other remarks: the item of INVOKE ... AS

```cobol
       identification division.
       program-id. sends.
       data division.
       working-storage section.
       01 c        object reference.
       01 new-text pic x(8) value "NEWP".
       01 shown    pic x(8).
       01 early    pic x(8).
       01 prog     pic x(8).
       procedure division.
           invoke shown as c "setValue" using new-text
           display shown
           display early
           invoke early as c "setValue" using new-text
           move "OLDP" to prog
           invoke prog as c "setValue" using new-text
           call prog using shown
           stop run.
       end program sends.
       identification division.
       program-id. oldp.
       procedure division.
           goback.
       end program oldp.
```

| Item | `cobaltite check --dialect MF` | Older versions |
| --- | --- | --- |
| `shown` | nothing | `SHOWN is used, but never given a value` |
| `early` | `EARLY is used before it is given a value` | `EARLY is used, but never given a value` |
| `prog` | `the programs which prog names are not all known: PROG is set by INVOKE; it can name OLDP` | `OLDP has only 0 parameters, but gets 1 argument` |

"setValue" gives the item a value. So `shown` has one, `early` is shown too soon, and `call prog` can call another program than `oldp`. Give `early` a value before the `display`; `prog` needs no change if each program which it can name takes the argument.

## Words in a remark: storage which is passed to a program

**For Micro Focus, `DAT001`, `DAT002` and `DAT003` can end with `, unless it is reached through A, which T gets`.** A program can use the bytes beside an item which it gets, as with `p(1:n)` (HRLHLHEXAM04). `check` does not follow which bytes, so it tells that the remark can be wrong.

```cobol
       identification division.
       program-id. gives.
       data division.
       working-storage section.
       01 rec.
          05 first-byte  pic x.
          05 rest        pic x(7).
       01 n  pic 9(4) comp-5 value 8.
       procedure division.
       main-paragraph.
           move "a" to first-byte
           move "bcdefgh" to rest
           call "shows" using first-byte n
           stop run.
       end program gives.
       identification division.
       program-id. shows.
       data division.
       linkage section.
       01 p  pic x.
       01 n  pic 9(4) comp-5.
       procedure division using p n.
       main-paragraph.
           display p(1:n)
           goback.
       end program shows.
```

| Item | `cobaltite check --dialect MF` | Older versions |
| --- | --- | --- |
| `rest` | `REST is given a value, but it is never used, unless it is reached through FIRST-BYTE, which SHOWS gets` | `REST is given a value, but it is never used` |

`shows` displays `rest` too, so the value is used, and the remark can be ignored. To have no remark, pass the whole record: `call "shows" using rec n`.

- **The words are there only if something in the files can leave an item:** a part as `p(1:n)` of an item of the LINKAGE SECTION, a `CALL` of a program which is not among the files, which is in another program where this `CALL` cannot name it, or whose name is not known, an `INVOKE`, or a user function. With `display p n` in `shows` the remark has no words. So give `check` all files of the application together.
- **What gets the item:** `T`, a program, section or function; `T or U`; `the called program`; `the method "go"`; `the invoked method`. For `ADDRESS OF A` the words are `, unless it is reached through the address of A`; an address which is only compared, as in `IF ADDRESS OF A = P`, brings none. With `INVOKE A AS C "go"` the method gets A.
- **More than two ways:** the first two, and `, or in another way`.
- **An argument by value or by content** is a copy, and brings no words.
- **`DAT010`,** an item which no statement names, has none either: it is right whatever the program reaches.
- Code, place and severity stay, so a suppression in the source still holds. A script which compares the whole text has to take the words into account.

## Remarks which are gone: an item in a record a count moves

**`check` and `lint` say nothing where a count which changes can show what is written to one item through another one of the record.**

```cobol
       identification division.
       program-id. moves.
       data division.
       working-storage section.
       01 n    pic 9 value 3.
       01 g.
          05 t    pic x occurs 2 to 5 depending on n.
          05 tail pic xx.
       procedure division.
       main-paragraph.
           move 4 to n
           move "3" to t(3)
           move 2 to n
           display tail
           stop run.
```

| Item | `cobaltite check --dialect IBM` | Older versions |
| --- | --- | --- |
| `t` | nothing | `T is given a value, but it is never used` |
| `tail` | nothing | `TAIL is used, but never given a value` |

With `n` 4, `move "3" to t(3)` writes byte 3 of `g`. After `move 2 to n` the table is shorter and `tail` begins there: it shows bytes 3 and 4. A count which changes on a way between a write and a read can put the bytes of one where the other is (SC27-8713-03, p. 206; HRLHLHPDF40F for ODOSLIDE).
