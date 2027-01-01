# When a CALL is refused because of a prototype (Micro Focus)

What to change or set when Cobaltite refuses a `CALL`, a program or a directive because of a call prototype (`IS EXTERNAL`), a program prototype (`IS PROTOTYPE`), `CALL ... AS` or a `RETURNING` in the header of the first program. For IBM: [an edited item after `RETURNING`](#an-edited-item-after-returning-for-ibm), which in Java gives another result than the characters as they come back. For Java also: [programs which stop where `run` stops](#translated-programs-which-stop-where-run-stops). For programs of two dialects in one run: [`RETURN-CODE`](#return-code-of-a-program-of-another-dialect).

Related: [what is checked, with the evidence](../dialects/compatibility/execution.md#call-prototypes-of-micro-focus) · [behaviour no manual settles](../unspecified-behaviour.md) · [directives of Micro Focus](input/README.md#directives-of-micro-focus) · [all docs](../README.md)

**The best remedy is nearly always in the source: describe the item as the prototype has it.** Where a message has a code such as `UCA030`, you can also [accept the point](#accept-a-point), and the program runs with a warning. Messages without a code cannot be accepted.

## From the message to the remedy

| The message has | Why | What to do |
| --- | --- | --- |
| `the CALL of … does not fit its call prototype: …`, or `… its program prototype: …` (`UCA030`) | The `CALL` differs from the prototype | [Make them alike](#the-item-after-returning-is-of-another-class), or accept `UCA030`; [beside `IS PROTOTYPE`](#a-call-beside-a-program-prototype) |
| `… for the parameter … of its prototype`, or `… of its program prototype, which is neither numeric, alphanumeric, a pointer nor an index data item, and is described otherwise` (`UCA034`) | The rules do not name the class of the parameter, as alphabetic or national | Describe the argument as the parameter, or accept `UCA034` |
| `CALL of …, which takes … from its program prototype (IS PROTOTYPE)` (`UCA037`) | The prototype says something about the `CALL` which the `CALL` does not say | [Write it in the CALL, or write `IS EXTERNAL`](#a-call-beside-a-program-prototype) |
| `CALL of …, whose program prototype (IS PROTOTYPE) has DELIMITED`, `… has ANY` or `… has REPEATED` (`UCA037`) | Only a call prototype can have these words | [Take the word out](#a-call-beside-a-program-prototype), for `ANY` and `REPEATED` only if the `CALL` then fits; else write `IS EXTERNAL` |
| `CALL of …, which 2 call prototypes in this source describe, … not all of them in the same way`, or `… which 2 program prototypes …` (`UCA032`) | The source has several prototypes of the name, and they differ | [Keep one](#several-prototypes-which-differ), or accept `UCA032` |
| `… is a program of this source and has a program prototype in it, which describes it otherwise`, or `… has a call prototype in it, …` (`UCA031`) | The program itself differs from its prototype | [Correct the older of the two](#a-program-which-differs-from-its-prototype), or accept `UCA031` |
| `… after RETURNING in the PROCEDURE DIVISION header, which is not a number …` | The call convention is 1024, and the source has no prototype which says so | [Add the prototype](#returning-of-text-with-the-call-convention-1024) |
| `… cannot be passed for the parameter … in a CALL of … by its header` | `CALL ... AS` or `CALL ... AS NESTED` does not conform to the program | [Correct the CALL](#call-as-which-does-not-conform) |
| `CALL with AS or of a program prototype, which came with … (level 12)` | The version which is set does not have `CALL ... AS` | [Set the version](#the-version) |
| `the option PROTOTYPE"…", as REQUIRED, OPTIONAL and the severity came with … 6.0 (level 21)` | The version which is set has only the level of `PROTOTYPE` | [Set the version](#the-version), or take the word away |
| `…, which has no call prototype in this source, while PROTOTYPE"REQUIRED" asks for one` (`UCA030`) | The directive `PROTOTYPE` has `REQUIRED` | [Change the directive](#the-directive-prototype), or add the prototype |
| `… gives back … with RETURNING, so it has to be called by another program` | The program which was given first has `RETURNING` in its header | [Give the calling program first](#a-program-with-returning-which-was-given-first) |
| `… with PROTOTYPE"SEVERE" that is an error of severity S` | The directive `PROTOTYPE` has `SEVERE` | [Change the directive](#the-directive-prototype) if you want to accept `UCA030` |
| `… is more than once after USING of …, and the CALL gives them two storages` (`UCA066`), or `… and …, which have the same storage, are both after USING of …` (`UCA067`) | One parameter gets two arguments, by a `CALL` or a reference to a function | [Give each argument a name of its own](#a-parameter-with-two-arguments), or accept the point |
| `the address of …, as the parameters … and … have one storage by REDEFINES` (`UCA078`), or `… are parameters with one storage: …` | `SET` or `ADDRESS OF` beside two parameters with one storage | [Take one of them out of `USING`](#address-beside-redefined-parameters), or accept the point |
| `CALL PROGRAM: PROGRAM after CALL is syntax of Data General Interactive COBOL` | The word `PROGRAM` after `CALL` | [Take the word away](#the-word-program-after-call): `CALL "SUB"` |
| `the address of … cannot be set: it has to be a whole record, one of the LINKAGE SECTION` | `SET ADDRESS OF` an item with `REDEFINES` outside the LINKAGE SECTION, a subordinate item, or an item which is not level 01 or 77 | [Set the address of the whole record](#setting-the-address-of-a-redefining-item); for an item outside the LINKAGE SECTION, describe a level 01 item there first |
| `not supported yet: setting the address of …, as it redefines …, which is after RETURNING`, `…, which is a parameter of a method` (Micro Focus), or `…, and the parameter … of the method has the same storage` (Micro Focus) | `SET ADDRESS OF` an item whose storage is that of an item which has no address of its own | [Describe a level 01 item without `REDEFINES`](#setting-the-address-of-a-redefining-item) in the LINKAGE SECTION and set its address |
| `… names after USING, of which there can be at most 62` | More names than the Language Reference allows (HRLHLHDPF602) | Pass several items as one group |
| the index X is used, but was not SET since this call began: …; the index X is used for T, … (a warning `run.data.undefined-bytes` or a run-time error) | The index of a table in `LOCAL-STORAGE` or `LINKAGE` is of each call, and has no value until the CALL gives it one | [Give the index a value at the start of each CALL](#the-index-of-a-table-in-local-storage-or-linkage), or keep the number in `WORKING-STORAGE` |

## The item after RETURNING is of another class

**An object reference after `RETURNING` needs the same class as in the call prototype, also inside a group.** This does not hold for arguments after `USING`: there the class does not count. Here the prototype has `Animal` and the `CALL` has `Dog`:

```cobol
       PROGRAM-ID. GETPET IS EXTERNAL.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE Animal.
       PROCEDURE DIVISION RETURNING L.
       END PROGRAM GETPET.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Dog IS CLASS "dog".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE Dog.
       PROCEDURE DIVISION.
           CALL "GETPET" RETURNING D
           DISPLAY "done"
           STOP RUN.
       END PROGRAM MAIN.
```

```
the CALL of GETPET does not fit its call prototype: the item of RETURNING D is not described as L after RETURNING of its prototype (HRLHLHDPF602) (UCA030 …)
```

- **Remedy:** write `01 D OBJECT REFERENCE Animal.`, or `Dog` in the prototype if that is what the program gives.
- **With `UCA030` accepted:** the `CALL` is executed as it is written and takes nothing from the prototype, neither the phrases `BY VALUE` nor the call convention. The object which comes back is still checked: if `GETPET` gives an `Animal` for `D` and the classes are among the sources, the run ends there.

## Several prototypes which differ

**If a source has more than one call prototype of a name, all of them have to describe the same.** No page of the manuals tells which one counts otherwise. A second prototype of `GETPET` before `MAIN` with another class is enough:

```cobol
       PROGRAM-ID. GETPET IS EXTERNAL.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS "dog".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE Dog.
       PROCEDURE DIVISION RETURNING L.
       END PROGRAM GETPET.
```

```
CALL of GETPET, which 2 call prototypes in this source describe, by PROGRAM-ID or ENTRY, and not all of them in the same way (HRLHLHDPF602, HRLHLHPDF902) (UCA032 …)
```

- **Remedy:** keep the prototype which is right. Look also into the copybooks, as the second one often comes from there. The same copybook copied twice is no problem.
- **With `UCA032` accepted:** the first prototype in the source counts. A `CALL` which does not fit that one is still `UCA030`.

## A program which differs from its prototype

**A program in the same source as its prototype has to have the same header.** This holds for `IS PROTOTYPE` and `IS EXTERNAL`. Here the parameter is a number in one and text in the other:

```cobol
       PROGRAM-ID. SHOWNUM IS PROTOTYPE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9(4).
       PROCEDURE DIVISION USING N.
       END PROGRAM SHOWNUM.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       REPOSITORY.
           PROGRAM SHOWNUM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC 9(4) VALUE 7.
       PROCEDURE DIVISION.
           CALL SHOWNUM USING K
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWNUM.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC X(4).
       PROCEDURE DIVISION USING N.
           DISPLAY N
           GOBACK.
       END PROGRAM SHOWNUM.
```

```
SHOWNUM is a program of this source and has a program prototype in it, which describes it otherwise: its parameter N is not described as N of the prototype (HRLHLHDPF602) (UCA031 …)
```

- **Remedy:** give both the same description, here `01 N PIC 9(4).` in the program.
- **With `UCA031` accepted:** the program is not compared with the prototype, and each `CALL` follows the prototype. The example then shows `0007`.

## A CALL beside a program prototype

**`CALL "P1"` is checked against `PROGRAM-ID. P1 IS PROTOTYPE.` in the same source as it is against `P1 IS EXTERNAL`, but takes nothing from it.** The compiler of Visual COBOL checks it too (article 27962 of the Rocket community). Here the `CALL` has one argument too many:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P1 IS PROTOTYPE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 X PIC X(10).
       01 N BINARY-LONG.
       PROCEDURE DIVISION USING X RETURNING N.
       END PROGRAM P1.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X10 PIC X(10) VALUE "abcdefghij".
       01 RESULTS BINARY-LONG VALUE 0.
       PROCEDURE DIVISION.
           CALL "P1" USING X10 RESULTS RETURNING RESULTS
           DISPLAY RESULTS
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. P1.
       DATA DIVISION.
       LINKAGE SECTION.
       01 X PIC X(10).
       01 N BINARY-LONG.
       PROCEDURE DIVISION USING X RETURNING N.
           DISPLAY X
           MOVE 7 TO N
           GOBACK.
       END PROGRAM P1.
```

```
the CALL of P1 does not fit its program prototype: it has 2 arguments, but its prototype has 1 (COBCH1058, HRLHLHDPF602) (UCA030 …)
```

- **Remedy:** make the `CALL` fit, here `CALL "P1" USING X10 RETURNING RESULTS`. The example then shows `abcdefghij` and `+0000000007`.
- **With `UCA030` accepted** (`--unspecified UCA030=unguaranteed`): the `CALL` is executed as it is written, as without the check.

### Which programs stop, and which run

Affected is a source which has `IS PROTOTYPE` and a `CALL` with a literal of that name. A `CALL` which fits runs, also where the program is in another file.

**Whatever does not fit is refused before anything runs, whether the `CALL` is ever reached or not.** Before, such a program ran to its end if it did not come to the `CALL`, or if the difference did not matter there. The kinds in the table are examples. The exception is `PROTOTYPE"WARNING"` or `PROTOTYPE"INFO"`: with them a `CALL` which does not fit runs, and [`check` and `lint` tell it](#what-check-and-lint-tell-and-run-does-not). What the `CALL` would take from the prototype (`UCA037`) and `UCA034` are refused with them too.

| The CALL beside `IS PROTOTYPE` | Before | Now | What to do |
| --- | --- | --- | --- |
| It fits, and the program is in another file | refused, `UCA037` | runs | nothing |
| It does not fit, as with too many or too few arguments; `RETURNING` on one side only; another phrase, as `BY CONTENT` for a parameter `BY VALUE`; an item which is too short; a number or a pointer for text, text for a number, or a number with another picture | with the program in the same source it ran, or ended at the `CALL` if it was reached | `UCA030` | make the `CALL` fit, or accept `UCA030`: it then does what it did |
| An argument which is described otherwise than a parameter of another class, as `PIC X(4)` for `PIC A(4)` | the same | `UCA034` | describe both alike, or accept `UCA034`: it then does what it did |
| The prototype has a parameter `BY VALUE`, the call convention 1024 or a number of another size, and the `CALL` does not say so | refused; with the program in the same source it ran, or ended at the `CALL` if it was reached | `UCA037` | write it in the `CALL`: `BY VALUE NUM`, `SIZE 2`, the name of the call convention. A convention other than 0 and 1024 is not supported: take its name out of the header of the prototype. Describe an item as the prototype has it. Or write `IS EXTERNAL` |
| The header of the prototype has `DELIMITED` | with the program in the same source it ran, as without the word | `UCA037` | take the word out of the prototype, and the `CALL` does what it did. `IS EXTERNAL`, or `UCA037` accepted, puts x"00" behind the copy of the argument |
| It has `ANY` | the same | `UCA037` | name the parameter as the program describes it. For an argument of another class that is `UCA030`: write `IS EXTERNAL` |
| It has `REPEATED` | the same | `UCA037` | take the word out of the prototype. For a `CALL` with more or fewer arguments that is `UCA030`: write `IS EXTERNAL`, with which as many arguments fit as `REPEATED` allows |
| `P9 AS "P1" IS PROTOTYPE` and `CALL "P9"` | refused, `UCA037` | a `CALL` without a prototype, as the name is `P1` | nothing |

- `IS EXTERNAL` has no `AS`: a prototype `P9 AS "P1" IS PROTOTYPE` becomes `P1 IS EXTERNAL`.
- **Several program prototypes of one name** which differ are `UCA032` only if the `CALL` fits one and not another. [Keep one](#several-prototypes-which-differ).
- **`IS EXTERNAL` and `IS PROTOTYPE` of one name:** `IS EXTERNAL` decides (HRLHLHPDFX02).

### What check and lint tell and run does not

These run, as the `CALL` is the same with and without the prototype. `check` tells them as a remark and `lint` as a warning, `CAL002`:

- `… it is not known before the run whether it is at least as long as the parameter …`: a part such as `X10(1:NUM)`.
- `the numeric literal … is an argument of CALL of … for the numeric parameter …`: a number `BY REFERENCE`.
- `… as its program prototype has OPTIONAL …, which is not followed yet`.
- `… does not fit its program prototype: …` with `PROTOTYPE"WARNING"` or `PROTOTYPE"INFO"`.
- `the CALL of … fits its call prototype, which counts (HRLHLHPDFX02), but not its program prototype: …`.

## RETURNING of text with the call convention 1024

**With the call convention 1024 an item after `RETURNING` in a header may be text or a group only if the source has a prototype of the program with 1024.** Without it the message is:

```
L after RETURNING in the PROCEDURE DIVISION header, which is not a number: without DIALECT"RM" that is not permitted unless there is a prototype that specifies the call convention 1024 (sjz1742952238557), and this source has none of GETNAME
```

There is no code to accept. Put the prototype before the program, in the same source; it can also be a copybook:

```cobol
       PROGRAM-ID. GETNAME IS EXTERNAL.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION RMC RETURNING L.
       END PROGRAM GETNAME.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. GETNAME.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION RMC RETURNING L.
           MOVE "Hanna" TO L
           GOBACK.
       END PROGRAM GETNAME.
```

If the directive `DEFAULTCALLS"1024"` gives the convention, the prototype needs no `RMC` either.

<a id="call-as-which-does-not-conform"></a>
## CALL ... AS which does not conform

**`CALL ... AS X`, `CALL X` and `CALL "…" AS NESTED` have to conform to the header of the program. No level of `--unspecified` accepts one which does not, so the source has to change.** Here the argument has 3 characters and the parameter 5:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHORT-NAME PIC X(3) VALUE "abc".
       PROCEDURE DIVISION.
           CALL "SHOWNAME" AS NESTED USING SHORT-NAME
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWNAME.
       DATA DIVISION.
       LINKAGE SECTION.
       01 T PIC X(5).
       PROCEDURE DIVISION USING T.
           DISPLAY T "."
           GOBACK.
       END PROGRAM SHOWNAME.
       END PROGRAM MAIN.
```

```
SHORT-NAME cannot be passed for the parameter T in a CALL of SHOWNAME by its header: BY REFERENCE the two need the same PICTURE, USAGE, SIGN, JUSTIFIED and BLANK clauses, and object references the same class (HRLHLHPDF620S004)
```

- **If the program changes the parameter for the caller:** describe the argument as the parameter, `PIC X(5)`.
- **If the program only reads it:** write `USING BY CONTENT SHORT-NAME`. The value is converted as by `MOVE` or `COMPUTE`, and the example shows `abc  .`.
- Another number of arguments than parameters is allowed. The run ends where the program uses a parameter without an argument. The translation to Java does the same, except for some uses ([translation to Java](../translation/java.md#programs-and-calls)): there it refuses the `CALL`.

## A program with RETURNING which was given first

**A run starts with the first program which is given. If its header has `RETURNING` (HRLHLHPDF307), `cobaltite run`, `compile` and `java` refuse it, as nothing takes what it gives back.** `cobaltite check`, also with `--for`, does not refuse it, as it does not know which program starts the run.

- **Remedy:** give the calling program first, together with the other: `cobaltite java -o out MAIN.cbl S.cbl` instead of `cobaltite java -o out S.cbl`.
- **Who is affected**, all of them with `cobaltite java`, which made these classes before and now refuses them as `run` does:
  - Whoever translates called programs one by one. Translate them together with their caller, as the classes of all programs of a run are made together.
  - Whoever gives the called program before its caller, as in `cobaltite java --dialect MF -o out S.cbl MAIN.cbl`, or has it first in one source. That Java ran when it was started with the class of the caller. Put the caller first: `cobaltite java --dialect MF -o out MAIN.cbl S.cbl`, or move it to the start of the source.

## An edited item after RETURNING, for IBM

**Java gives what `run` and compiled programs give: the characters which come back are edited once more, "the rules for the MOVE statement" (Enterprise COBOL for z/OS 6.5 Language Reference, p. 332).**

- **Who is affected:** programs translated with `cobaltite java` for IBM which have an edited item after `RETURNING` of a `CALL`. With `PIC XXBX` on both sides and `MOVE 'abc'` in the called program, `ab c` comes back. `DISPLAY` in the calling program showed `ab c` in Java before; it now shows `ab` and two spaces.
- **A numeric-edited item**, `PIC ZZ9`, gets the number which the characters show. If they show none, as `abc` which came there through a `REDEFINES`, the program ends at the `GOBACK` with `L does not have a valid number in it, but X"616263"`; in Java it went on before.
- **A national-edited item**, `PIC NNBN USAGE NATIONAL`: `cobaltite java` refuses the `CALL` with `not supported in Java: MOVE to the national-edited item R`, where it gave back the characters as they are before. `run` and compiled programs take it.
- **Remedy:** describe both items without editing, `PIC X(4)`, `PIC 9(3)` or `PIC N(4) USAGE NATIONAL`, and edit in one of the two programs. Java does not edit national items there either, so run a program which does with `cobaltite run` or `compile`.
- Micro Focus is not affected: both items are the same storage (HRLHLHDPF602), so `ab c` stays.

## Translated programs which stop where run stops

**A program translated with `cobaltite java` stops at the same statement and for the same reason as with `cobaltite run`, but for a few kinds which are not yet right:**

- Micro Focus: in `COMPUTE C = E(K) + 1 / K ON SIZE ERROR ...` with 0 in `K`, `run` stops for the subscript, and Java does the statements of `ON SIZE ERROR`. For `CALL "SUB" USING E(K)` with 0 in `K` Java stops with `Index -1 out of bounds for length 3`. Test `K` with `IF` before the statement.
- Java goes on where `run` stops at `FUNCTION LENGTH` of a part which is not within its item, and at `DIVIDE ... BY 0 ... ON SIZE ERROR` with an item which is not there.
- Where a subscript divides by zero under `ON SIZE ERROR`, as `E(5 / J)` with 0 in `J`, `run` does the statements of `ON SIZE ERROR`, and Java and compiled programs end with `division by zero`.

**While some bytes are not known,** all ways go on or stop as [Receivers and subscripts while bytes are not known](other-results.md#receivers-and-subscripts-while-bytes-are-not-known) tells, but for these:

- A compiled program stops at `COMPUTE C = 1 / K + Q ON SIZE ERROR` with 0 in `K`, where `Q` is a record without an address.
- A compiled program does not take a description of the input with `rest = "unknown"`: it ends at its start with `not supported in compiled programs: ` and `rest = "unknown"` for the parameter.

**The words of the message:**

- If a statement has two errors, both name the one which comes first, as the subscript in `MOVE E(I) TO T`.
- For a subscript the words are otherwise the same, `a subscript of E is 0, and has to be from 1 to 3`. Where one line of the translation has the subscripts of two tables, Java can name both, as in `a subscript of TN or E is 0`.
- They can differ elsewhere: for `LINAGE` Java says that the characters are not a number, without the item or the place.

**Where `STRING` or `UNSTRING` does not come to an item which is not there, Java goes on as `run` does.** With 0 in `K` this is so for `E(K)` in `STRING 'abcdef' E(K) DELIMITED BY SIZE INTO A`, where `A` has 3 characters. A program translated earlier stopped there: translate it again ([which operands, with an example](string-subscripts.md#an-operand-which-is-not-there)).

**In `run` and compiled programs one message changes:** if the items of `LINAGE` and `FOOTING` both have no number, it names the item of `LINAGE`, where it named that of `FOOTING`. Give both a value before `OPEN`.

In Java these programs went on, or had another message, with an earlier build:

| The program has | Earlier in Java | Now, as `run` | What to do |
| --- | --- | --- | --- |
| a `CALL` of a program whose `LINKAGE` record gets an address, as by `SET ADDRESS OF`, without `STICKY-LINKAGE` (Micro Focus) | refused before the run: `records of the LINKAGE SECTION which are not parameters and get an address` | runs; a use of such a record without an address ends the run with `X is used, but it has no address` | nothing |
| `CALL ... RETURNING` or `GIVING ADDRESS OF` a record of `LINKAGE` | refused before the run: `not supported in Java: ADDRESS OF X` | the record is where the program which was called says | nothing |
| a use of a record of `LINKAGE`, or of a `BASED` one, while it has no address, in a program (Micro Focus) | ended with `a record is used, but it has no address` | `X is used, but it has no address`, with the name of the record | nothing |
| `USING` in the header of the program with which the run starts, and it uses such a parameter | went on with an empty item | `T is used, but the program was called without it` at that statement (HRLHLHPDF620S001) | Start a program which calls it, or give the parameters in the [description of the input](input/README.md), as `[[parameters]]` |
| the same, where the parameter is used in `STRING`, `UNSTRING`, a division, `READ ... INTO` or a contained program | went on with an empty item, or stopped before the first statement with `not supported in Java: T, which the program was called without, is used where …` | the same message where the statement gets to the parameter. It runs on where it does not, as at `T(K)` in `K > 0 AND T(K) = "x"` with 0 in `K`, at an item of `STRING` after an overflow, a receiver of `UNSTRING` without a piece, what comes after a division by zero with `ON SIZE ERROR`, or `INTO` at the end of the file | the same |
| the same, and it only takes the address of the parameter, as `SET P TO ADDRESS OF T` | ended with `a record is used, but it has no address` | the address is `NULL`, as with `cobaltite run` | nothing |
| the same, and the [description of the input](input/README.md) gives that parameter | ended before the first statement with `a record is used, but it has no address` | runs, as with `cobaltite run` | nothing |
| the same, and the description gives the parameter, with a subscript or a part which is not valid, or beyond the bytes given, in what the statement does not get to, as `T(K)` in `K > 0 AND T(K) = "x"` | ended with the message for that subscript, part or byte | runs on, as with `cobaltite run` | nothing |
| the same, and `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE` or `SET` changes an item which is a subscript of a later receiver, as `ADD 1 TO K SN(K)` with 0 in `K`, or `DIVIDE 7 BY 2 GIVING Q REMAINDER SN(Q)` | looked at the receiver with the old subscript: `a subscript of SN is 0, and has to be from 1 to 9`, or changed what is beyond the bytes given | the receiver of the new subscript, as with `cobaltite run`; the run ends if that is beyond the bytes given | Give enough bytes in the description |
| the same with `rest = "unknown"`, and `SET` changes such a subscript, as `SET K TN(K) UP BY 1` | asked whether the item of the old subscript is known, and not that of the new one | asks about the item of the new subscript, as `cobaltite run`: `TN is used, but what is in it is not known` | Give the bytes in the description |
| the same with `GC`, and `MOVE`, `ADD` or `SUBTRACT CORRESPONDING` changes a subscript of its own group | changed what is beyond the bytes given | `Y goes up to byte 6, but the program was called with something of 4 bytes` | Give enough bytes in the description |
| the same with `GC`, and `INITIALIZE` changes a subscript of a later item of its own, as `INITIALIZE I X OF HE(I) REPLACING NUMERIC DATA BY 1` | looked at the item with the old subscript: with 0 in `I` it ended with `a subscript of X is 0, and has to be from 1 to 4`, or it changed what is beyond the bytes given. With the other dialects [that message is right](move-subscripts.md#initialize), and `cobaltite run` gives it too | the item which `cobaltite run` sets; if that is beyond the bytes given, `X goes up to byte 9, but the program was called with something of 4 bytes` | Give enough bytes in the description |
| a statement which changes an item, uses it as a subscript after that, and then uses a parameter which the program was called without, as `MOVE 1 TO I E(I) T` with 0 in `I` before it | `a subscript of E is 0, and has to be from 1 to 3` | `T is used, but the program was called without it` | Give the parameter |
| `USING` in the first program, a [description of the input](input/README.md) with `rest = "unknown"`, and a comparison which uses bytes that are not known, while the next one uses a parameter which is not given, as `IF X = TN(2) AND U = 1` | `U is used, but the program was called without it` | `TN is used, but what is in it is not known`: what is in the operands is asked first | Give the bytes in the description |
| the same, and `PERFORM VARYING ... FROM` or `BY` has an item which is not known | `'' is not a number` or another message for its characters | `TN is used, but what is in it is not known` | Give the bytes in the description |
| the same, and `AND` or `OR` leaves out a comparison with a table whose number of occurrences is not valid, as `K = 1 AND V = "x"` with 0 in `K` | ended with `the number of occurrences in V is 9, and has to be from 0 to 3` | runs on, as with `cobaltite run` | nothing |
| `IF` with nothing to do, as `IF E(I) = 1 CONTINUE END-IF`, and the condition cannot be evaluated | the condition was left out | the message of the condition, as for a subscript which is 0 (HRLHLHPDF90A) | Correct the subscript or the item, or take the `IF` away |
| `BY VALUE` for an item which is not described as the parameter, or for a parameter `BY REFERENCE` | the `CALL` was executed, or `cobaltite java` refused the program | `B is passed BY VALUE, but is not described as the parameter X` at the `CALL` (HRLHLHPDF804) | Describe both alike |
| for IBM, `RETURNING L`, and the program does not set `L` on its way to `GOBACK` | 0 came back; if no statement sets it, `cobaltite java` refuses the program, now as before | `L does not have a valid number in it` at its `GOBACK` (Enterprise COBOL for z/OS 6.5 Language Reference, p. 332) | Set `L` before `GOBACK` |
| `LINAGE` with an item which has no number | the page was not valid | the item is not a number, at the `OPEN` or at a `WRITE` which goes to the next page (HRLHLHPDF40E) | Give the item a value before `OPEN` |
| `USE FOR DEBUGGING` which is wrong, as two for one procedure | left out without a word | `cobaltite java` refuses the program with the message of `run` | Correct the statement |

- **Three kinds of program do not do in Java what `run` does, not yet:**
  - A `CALL` whose `RETURNING` does not fit the program called: `cobaltite java` refuses the whole program with `CALL of S with BY VALUE or RETURNING where its header has something else`, also if the `CALL` is never executed. Describe both items alike.
  - The first program is called by a program which comes after it: `run` starts it without its parameters, but its class gets no `main`. Put the program which calls it first, or start it with `cobaltite run`.
  - The first program uses a parameter, and the class library can call programs, as with `entryCallback`: the class stops before the first statement with `not supported in Java: T, which the program was called without, is used, and the class library can call programs too`. Start a program which calls it.
- **Whoever translates called programs one by one** gets the same classes as before for them: only their `main` is without parameters. Java code or a translated program which calls the class gives them.

<a id="a-program-with-a-name-after-as"></a>
## A program with a name after AS

**`PROGRAM-ID. S AS "OTHER"` gives the program the name `OTHER` for the system (HRLHLHPDFX02): `CALL "OTHER"` and `CANCEL "OTHER"` find it, `CALL "S"` does not.** `run`, compiled programs, Java, `check`, `analyze`, `export` and `find` do the same. GnuCOBOL does so too.

- **Who is affected:** a source which calls such a program by the name before `AS`. That ran before, and now the program is not found: the run stops with `there is no program "S"`, or `ON EXCEPTION` is executed.
- **Also affected:** whoever uses the class which `cobaltite java` makes of such a program. It was `S` in `S.java`, and is now `Other` in `Other.java`. Start it with `java Other`, and write `Other` in Java code of your own; `S.java` of an earlier translation can be deleted.
- **Remedy:** call it by the literal after `AS`, or take `AS` away.
- `AS` with a name which the directive `MAPNAME` would change, as `AS "MY-PROG"`, is refused before the run: `PROGRAM-ID S AS "MY-PROG" with MAPNAME, which would make it MY0PROG`. Write a name of at most 8 letters and digits which starts with a letter.

This program shows `CALLED`, and its translation has the classes `Main` and `Other`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "OTHER"
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S AS "OTHER".
       PROCEDURE DIVISION.
           DISPLAY "CALLED"
           GOBACK.
       END PROGRAM S.
```

```
cobaltite java --dialect MF -o out MAIN.cbl
```

## Two EXTERNAL entries with one external name

**The external names of the `EXTERNAL` records and files of a program have to differ (HRLHLHPDF409).** The external name is the literal after `AS` or `BY`, as it is written, or else the name of the record or the file in capitals: [the letters of a literal count](#capital-and-small-letters-in-external-as).

- **Who is affected:** a Micro Focus program with `01 R1 PIC X EXTERNAL AS "SHARED".` and `01 R2 PIC X EXTERNAL AS "SHARED".`, or with the same `EXTERNAL` record twice, as from a copybook copied twice. That ran before, and both had one storage. Now it is refused before the run: `R2 has the external name SHARED, as R1 has`.
- **Remedy:** give one of them another name after `AS`, or take the second away. For two views of one storage write `01 R2 REDEFINES R1.`
- Programs of their own, also one contained in the other, can have the same external name: that is how they share the record.

## Capital and small letters in EXTERNAL AS

**For Micro Focus, `EXTERNAL AS "rec"` and `EXTERNAL AS "REC"` are two records.** The literal is the external name "in a case-sensitive manner"; without a literal the name is folded to capitals (HRLHLHCLANU005). So `01 rec EXTERNAL.`, `01 REC EXTERNAL.` and `AS "REC"` are one record, and `AS "rec"` is another one.

**Who is affected:** Micro Focus programs which share a record by names that differ only in their letters. Nothing tells it when they run: each program has a record of its own, which starts with spaces, or with the byte of `DEFAULTBYTE`.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 R PIC X EXTERNAL AS "rec".
PROCEDURE DIVISION.
MOVE "a" TO R
CALL "S"
DISPLAY "M[" R "]"
STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 Q PIC X EXTERNAL AS "REC".
PROCEDURE DIVISION.
DISPLAY "S[" Q "]"
MOVE "b" TO Q
GOBACK.
END PROGRAM S.
```

| The programs have | Earlier builds | Now |
| --- | --- | --- |
| `AS "rec"` and `AS "REC"`, as here | one record: `S[a]`, `M[b]` | two: `S[ ]`, `M[a]` |
| `01 REC EXTERNAL.` and `AS "rec"` | one record | two |
| `AS "rec"` and `AS "REC"` in one program | refused | two records |
| the same with two lengths | the `CALL` ended the run | two records |
| an `EXTERNAL` file whose `ASSIGN` or `RECORD KEY` item, or another item of its description, has two such names | one file | the `CALL` ends the run: `what it is assigned to is not the same for the EXTERNAL file F`; `java` refuses with `the EXTERNAL file F, as its description is not the same in all programs` |
| `AS X"41"` and the record `A`, in one program | one storage | refused before the run: `A has the external name A, as B has` |

- **What to do:** write the literal with the same letters in all programs, here `AS "rec"` in both. They share one record again.
- IBM and GnuCOBOL do not tell the letters apart, as before; cobc 3.2 does the same.
- **Before Net Express 3.0 and Server Express 1.0** no page tells whether the letters count. Cobaltite has the same rule there.
- **Programs of Micro Focus and of another dialect in one run** share a record if both rules say so, as with `AS "rec"` in both. `"REC"` in one and `"rec"` in the other is one record by one rule and two by the other: `run`, `compile` and `java` refuse it before anything runs, with `which are one by the rules of one of these programs and two by those of the other`. Earlier builds had one record there. Write the same letters in both.

### A rule file without external-record-names

**A rule file which extends no dialect needs `external-record-names` for an `EXTERNAL` record with a literal after `AS` or `BY`.** Such programs ran before; now they are refused before the run. `EXTERNAL` without a literal runs. The message has:

```
there is no rule for run.external-record-names
```

- **Remedy:** add the rule, or extend a dialect. `"same-case"` is for Micro Focus, `"any-case"` for all others:

```toml
[run]
external-record-names = "same-case"
```

## A program named by a literal with a prefix

**`PROGRAM-ID. z"SUB".`, `c"SUB"` and `x"535542"` name the program SUB, and `ENTRY z"E1"` the entry point E1, as in a `CALL` (HRLHLHPDFX02, HRLHLHPDF902).** For IBM and GnuCOBOL `PROGRAM-ID` is the same with `Z"SUB"` and `X"535542"`, which are the forms they have. Earlier builds took the prefix as part of the name of the program, and the null as part of the name of the entry point, so that no `CALL` found them.

| The source has | Earlier builds | Now | What to do |
| --- | --- | --- | --- |
| `PROGRAM-ID. z"SUB".` and a `CALL "SUB"` | no program was found: the run stopped or did `ON EXCEPTION` | SUB is called; in Java its class is `Sub` | start or name the Java class `Sub` |
| a call prototype of S and `CALL z"S" USING V` | `V` was passed as without the prototype | `V` is passed as the prototype has it, `BY VALUE` for a parameter `BY VALUE`; a `CALL` which does not fit is refused (`UCA030`) | make the `CALL` and the prototype alike |
| `PROGRAM-ID. c"SUB\n".`, `ENTRY c"E\n"` or a name without a character, `x"00"` | the program ran | refused before anything runs: `a name cannot have the character X"0A"`, `the literal has no character of a name` | take the character out of the name. For IBM and GnuCOBOL this is so for `X"5355420A"` and `X"00"` |
| `ENTRY "E1"` and `ENTRY z"E1"` in one program | two entry points | `ENTRY E1 twice in the program` | give one another name |

## The version

**`CALL ... AS` needs Net Express 4.0, Server Express 4.0 or later (level 12). `REQUIRED`, `OPTIONAL` and the severity of `PROTOTYPE` need Visual COBOL or Enterprise Developer 6.0 or later (level 21).** The messages are:

```
not supported: CALL with AS or of a program prototype, which came with Net Express 4.0 and Server Express 4.0 (level 12): the books before do not have this format of CALL (HRLHLHPDF804)
not supported: the option PROTOTYPE"REQUIRED", as REQUIRED, OPTIONAL and the severity came with Visual COBOL and Enterprise Developer 6.0 (level 21): the pages of 2.1 to 5.0 have the level alone (HRCDRHCDIR7K)
```

- They come only if a version is set. The first one comes with a level below 12, as in `dialect = "MF:LEVEL-10"` or `--dialect MF:LEVEL-10`, the second one with a version before 6.0, as in `dialect = "MF:VC-2.3-U2"` or `--dialect MF:VC-2.3-U2`. Set the version of the compiler which you use.
- `dialect = "mf"` or `--dialect MF`, without a version, takes all of them.
- If the version is right, your compiler does not have the word: take it away. `PROTOTYPE"STRICT"` alone is taken at every version which has the directive.

## The directive PROTOTYPE

| You want | Set |
| --- | --- |
| no message for a `CALL` without a prototype | `PROTOTYPE"OPTIONAL"`, the default, or `PROTOTYPE"REQUIRED WARNING"` |
| to be able to accept `UCA030` | any severity but `SEVERE`; `ERROR` is the default |
| the check for a missing prototype as an error | `PROTOTYPE"REQUIRED"` |

Give it in one of these places. For a whole project, in `cobaltite.toml`:

```toml
[source]
dialect = "mf"
directives = ['PROTOTYPE"REQUIRED WARNING"']
```

For one program, before its first line, with the `$` in column 7 (column 1 in free format):

```
      $SET PROTOTYPE"REQUIRED WARNING"
```

On the command line, in bash and in PowerShell 7.3 or later ([the form for `cmd.exe` and Windows PowerShell 5.1](input/README.md#quotation-marks-on-the-command-line)):

```
cobaltite check --dialect MF --directives 'PROTOTYPE"REQUIRED WARNING"' PROG.cbl
```

- Each `PROTOTYPE` sets all three parts. `PROTOTYPE"STRICT"` followed by `PROTOTYPE"REQUIRED"` is not `STRICT` any more: write `PROTOTYPE"STRICT REQUIRED"`.
- With `SEVERE` a `CALL` which does not fit is refused at every level of `--unspecified`.

## Accept a point

**A point is accepted with the level `unguaranteed`: the program runs with a warning, and nothing promises that a Micro Focus compiler does the same.** For one command:

```
cobaltite run --dialect MF --unspecified UCA030=unguaranteed PROG.cbl
```

For a whole project, in `cobaltite.toml`:

```toml
[unspecified]
rules = { UCA030 = "unguaranteed", UCA032 = "unguaranteed" }
```

For some files only:

```toml
[[override]]
files = "src/old/**"
unspecified = { rules = { UCA031 = "unguaranteed" } }
```

`measured` accepts none of these points, as there is no source for Micro Focus which may be measured. All of it: [Configuration](../unspecified-behaviour.md#configuration).

## A parameter with two arguments

**For Micro Focus a `CALL` or a reference to a function stops the program if it gives two different storages to one parameter.** That happens where the header has a name twice, or two items with the same storage: an item and one which redefines it, two records of one file, or records of files with `SAME RECORD AREA`. The Language Reference allows it (HRLHLHDPF602), and no page tells which argument then counts.

A reference to a function follows the same rule for two parameters with one storage, including an item which redefines another after `USING` (HRLHLHDPF602, rxe1765796229471), and for a parameter which redefines the returning item. `F (X Y)` for `USING A B` with `B REDEFINES A` is refused before the run with `not supported: A and B, which have the same storage, are both after USING of F, and the reference to F gives them two storages, X as argument 1 and Y as argument 2: no page tells which one counts (HRLHLHDPF602) (UCA067 …)`; `F (X X)` and `F (X)` run. For a parameter and the returning item: `the parameter P and the returning item R, which have the same storage, are after USING and RETURNING of F, and the reference to F gives them two storages, X as argument 1 and the result of F as the returning item`. The way out is the same: one argument, or a description of its own ([functions](functions.md#a-reference-with-two-storages)). A compiled program refuses `unguaranteed` here, as for a `CALL`, and Java refuses every source with a function.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIRST-NAME PIC X(5) VALUE "Anna".
       01 SECOND-NAME PIC X(5) VALUE "Berta".
       PROCEDURE DIVISION.
           CALL "GREET" USING FIRST-NAME SECOND-NAME
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. GREET.
       DATA DIVISION.
       LINKAGE SECTION.
       01 NAME-IN PIC X(5).
       PROCEDURE DIVISION USING NAME-IN NAME-IN.
           DISPLAY NAME-IN
           GOBACK.
       END PROGRAM GREET.
```

```
not supported: NAME-IN is more than once after USING of GREET, and the CALL gives them two storages, FIRST-NAME as argument 1 and SECOND-NAME as argument 2: no page tells which one counts (HRLHLHDPF602) (UCA066 …)
```

- **It is refused before anything runs, even if control never reaches the `CALL`,** where the source shows that the two storages differ: two items, a copy (`BY CONTENT`, `BY VALUE`, a literal) or `OMITTED`, in a `CALL` with a literal or in a reference to a function. Otherwise the run ends at the `CALL`: with subscripts, with the name of the program in an item, or with `OMITTED` beside a parameter of the caller, which may be omitted itself.
- **Remedy:** give each argument a name of its own: `USING NAME-IN NAME-2`, with a description of `NAME-2`. Where the redefinition is wanted, pass one argument, and only the item which is redefined after `USING`.
- An earlier Cobaltite ran these programs without a message, `run` with the first argument and Java with the last one. With two records of one file `run` showed the last argument in both.
- **One argument for an item and one which redefines it:** the program runs up to the first use of the second name, and stops there with `… is used, but the program was called without it`, as at any parameter without an argument. An earlier Cobaltite showed the argument there. Take the redefining item out of `USING`: it has the storage of the item which it redefines.
- Accepted with `unguaranteed`: for `UCA066` the last argument counts, as for IBM. For `UCA067` each name has its own argument; records of one record area stay one storage, which has the last argument. `run` does so with a warning. `java` refuses the level. `compile` refuses it where the source shows the two storages; otherwise the compiled program ends at the `CALL`.
- Not affected: the same item for both, as in `CALL "GREET" USING FIRST-NAME FIRST-NAME`, a `CALL` with one argument, a reference with one item for both or with fewer arguments, and a program or function with such a header which nothing calls.
- `java` refuses a header with two items of the same storage also where both get the same argument, and a `CALL` by the name in an item where a program has a name twice.

Other dialects:

| Dialect | A name twice | An item and one which redefines it |
| --- | --- | --- |
| IBM | the last argument counts (Enterprise COBOL 6.4 Language Reference, p. 261) | each name has its own argument |
| GnuCOBOL | refused, as by cobc 3.2 | `REDEFINES` of a parameter is refused, as by cobc 3.2 |
| others | refused | refused |

**The result for IBM is new.** An earlier Cobaltite took the first argument for a name which is there twice: the program above showed `Anna`, and shows `Berta` with `--dialect IBM` now. If the first argument is needed, give the names after `USING` in the header different names. The programs which are refused for GnuCOBOL and the others ran before: there too each parameter needs a name of its own, without `REDEFINES`.

**In a program for CICS `USING` with an item which redefines `DFHCOMMAREA`, without `DFHCOMMAREA` itself, is refused before the run,** for IBM and Micro Focus. The translator puts `DFHCOMMAREA` before the names of the header (CICS TS 5.3 Application Programming Guide, p. 89), so the two are parameters with one storage. An earlier Cobaltite ran such a program.

- Affected: `01 A REDEFINES DFHCOMMAREA` with `PROCEDURE DIVISION USING A`.
- Message: `not supported: a name more than once after USING, or beside the item which it redefines, in a program for CICS`.
- Remedy: write `PROCEDURE DIVISION USING DFHCOMMAREA`, or leave out `USING`. `A` then has the COMMAREA. The `CALL` gives `DFHEIBLK` and the COMMAREA, as before.

<a id="address-beside-redefined-parameters"></a>
## An address beside parameters with one storage

**For IBM and Micro Focus a program is refused before the run if two or more parameters have one storage by `REDEFINES`, the address of a record of that storage is set or read, and it matters where another of them is then.** One book of IBM has one register for all of them (Enterprise COBOL 3.2 Language Reference, p. 11), a later one an argument for each name (Enterprise COBOL 6.4 Language Reference, p. 261). For Micro Focus HRLHLHPDFC03 tells only the address of the item named. This is the point `UCA078`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIRST-NAME PIC X(5) VALUE "Anna".
       01 SECOND-NAME PIC X(5) VALUE "Berta".
       PROCEDURE DIVISION.
           CALL "SHOW" USING FIRST-NAME FIRST-NAME SECOND-NAME
           GOBACK.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 NAME-IN PIC X(5).
       01 NAME-R REDEFINES NAME-IN PIC X(5).
       01 NEXT-NAME PIC X(5).
       PROCEDURE DIVISION USING NAME-IN NAME-R NEXT-NAME.
           DISPLAY NAME-IN "," NAME-R
           SET ADDRESS OF NAME-IN TO ADDRESS OF NEXT-NAME
           DISPLAY NAME-IN "," NAME-R
           GOBACK.
       END PROGRAM SHOW.
```

```
not supported: the address of NAME-IN, as the parameters NAME-IN and NAME-R have one storage by REDEFINES: no page tells where each of them is then (UCA078 …)
```

**Remedy:** take one of the two out of `USING`. With `CALL "SHOW" USING FIRST-NAME SECOND-NAME` and `PROCEDURE DIVISION USING NAME-IN NEXT-NAME` the program runs in all three ways, as `NAME-R` has the storage of `NAME-IN` then:

```
Anna ,Anna 
Berta,Berta
```

Or accept the point with `--unspecified UCA078=unguaranteed`. Each parameter then has its own argument until a statement gives an address, which all records of the storage have from there on. The program above shows the same two lines, with a warning. `java` refuses a header with two items of one storage at every level.

Programs which ran with an earlier Cobaltite and are refused now:

| Program | What to do |
| --- | --- |
| `USING A B`, B redefines A, or `USING B C`, both redefine A; the address of A is set (`SET`, `ALLOCATE`, for Micro Focus `CALL` with `RETURNING` or `GIVING ADDRESS OF`) or read, and another of the parameters is used | Take one of them out of `USING`, or accept `UCA078`. If each `CALL` passes one argument for both, accepting gives the result of before |
| `USING B C`, both redefine A, which is not after `USING`; the address of A is only read | The same |
| The same headers with `BY REFERENCE ADDRESS OF A`, or an option of `EXEC CICS` which sets the address of A: `not supported yet: … are parameters with one storage: the called program sets one address, and each of them has its own` | Take one of them out of `USING`. Accepting `UCA078` does not help |
| `USING B`, B redefines A; the address of A is only read, and A is used as data in a statement which the run does not reach: `not supported: A …, as it does not have storage of its own, nor is it a parameter; the parameter B has its storage: …` | Use B, or write `SET ADDRESS OF A TO ADDRESS OF B` before it. To read an address gives A no storage (Enterprise COBOL 6.4 Language Reference, p. 264; HRLHLHPDF307) |

The whole program is looked at, not the order of its statements, nor what its callers pass. So these are refused too, though their result is certain; `UCA078` accepted gives it:

- `USING B C`, both redefine A, and the address of A is read only after a `SET` of it.
- Another parameter is used only before the `SET`.
- For Micro Focus, one parameter is in the header and the other in an `ENTRY`, and each is used only after its own `CALL`. To take one out of `USING` does not help here.
- Each `CALL` passes one argument for both, and the address is only read.

**With `STICKY-LINKAGE"1"` and `"2"` of Micro Focus one parameter can be enough for `UCA078`.** `USING B`, B redefines A, and the address of A is set or read. An item which is not after `USING` keeps its link from one `CALL` to the next (HRCDRHCDIR6S), and the parameter gets its argument again, though both are one storage (HRLHLHPDF40K).

| The program | Result |
| --- | --- |
| gives A an address (`SET`, `ALLOCATE`, `CALL` with `RETURNING` or `GIVING`, or `BY REFERENCE ADDRESS OF A`), and uses B, and A too: as data, or its address is read or passed `BY REFERENCE` | Refused now: `not supported: the address of A, as the parameter B has the same storage by REDEFINES and STICKY-LINKAGE keeps the link of A apart from that of B: no page tells where each of them is then`. It ran before. Use only one of the two names, or accept the point |
| only reads the address of A, and no statement gives it one | Refused now with the same message. Accept the point |
| gives A an address, and does not use B | A keeps its address, as before, also with the test `IF ADDRESS OF A = NULL` for the first `CALL` |
| gives A an address and uses B; A is named only where it is set (`SET`, `ALLOCATE`, `CALL` with `RETURNING` or `GIVING`) | After a second `CALL` B is at its argument, and with `"1"` the run ends with `B is used, but it has no address` if there is none. An earlier Cobaltite kept the address of the `SET`. Name A instead of B where it is to stay |

Where B is used too, a program with the test `IF ADDRESS OF A = NULL` for the first `CALL` is refused, as the test reads the address of A. With the point accepted, the test is false in the first `CALL` already if B got an argument, as both are one storage; the way out is to use only one of the two names.

With the point accepted both have the link of the parameter, so a second `CALL` moves A too. This gives the certain result for two kinds which are refused too: with `"2"`, where the later `CALL`s pass nothing, and where each `CALL` gives A an address before A and B are used.

Not affected:

- **One parameter:** `SET ADDRESS OF` an item which it redefines moves both (Enterprise COBOL 6.4 Language Reference, pp. 225 and 264; HRLHLHPDF40K, HRLHLHPDFC03). `ADDRESS OF` that item is the address of the argument.
- **The other parameter is only named after `USING`,** or only its length is used.
- **`FUNCTION LENGTH(ADDRESS OF A)`,** which uses no address.
- **An item which redefines a parameter:** `SET ADDRESS OF` it moves the parameter and every item which redefines it too (`SET ADDRESS OF B`, [below](#setting-the-address-of-a-redefining-item)).

<a id="setting-the-address-of-a-redefining-item"></a>
### Setting the address of an item which REDEFINES another

**`SET ADDRESS OF B` runs where B is a whole level-01 or level-77 item of the LINKAGE SECTION which has `REDEFINES`** (Enterprise COBOL 6.4 Language Reference, p. 443; HRLHLHPDFC03, ED 2.1 en).

**The address belongs to the storage, not to one item.** A and every item which redefines it have one address (Enterprise COBOL 6.4 Language Reference, p. 225; HRLHLHPDF40K). `SET ADDRESS OF B` moves them all, and `SET ADDRESS OF B` followed by `SET ADDRESS OF D` leaves both B and D at the address of the second one. The same holds for `ALLOCATE B`, `BY REFERENCE ADDRESS OF B`, `CALL ... RETURNING` or `GIVING ADDRESS OF B` (Micro Focus) and `EXEC CICS ... SET(ADDRESS OF B)`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4) VALUE "abcd".
       01 Y PIC X(4) VALUE "1234".
       PROCEDURE DIVISION.
           CALL "SHOW" USING X Y
           GOBACK.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(4).
       01 B REDEFINES A PIC X(4).
       01 C PIC X(4).
       PROCEDURE DIVISION USING A C.
           SET ADDRESS OF B TO ADDRESS OF C
           DISPLAY "A " A " B " B
           GOBACK.
       END PROGRAM SHOW.
```

`cobaltite run --dialect IBM P.cbl`, the compiled program and Java show:

```text
A 1234 B 1234
```

**For IBM and Micro Focus, not every item of the storage can be used as data** (Enterprise COBOL 6.4 Language Reference, p. 264; HRLHLHPDF307, ED 2.1 en). An item can be used if it is after `USING`, or a statement gives it an address (`SET ADDRESS OF`, `ALLOCATE`, `BY REFERENCE ADDRESS OF`, `EXEC CICS ... SET(ADDRESS OF ...)`, and for Micro Focus `CALL ... RETURNING` or `GIVING ADDRESS OF`), or it redefines such an item. With B and D redefining A, and only B set, A and D cannot be used: `not supported: A, as it does not have storage of its own, nor is it a parameter`. Set their address too, or use B; where a parameter has the storage, the message names it. Reading `ADDRESS OF D` is possible and gives the address of B.

**For GnuCOBOL every item of the storage can be used** (measured with cobc 3.2). A parameter cannot have `REDEFINES`: `B after USING has REDEFINES, which a parameter cannot have (measured with cobc 3.2)`. `ALLOCATE B` is refused with `B has to be BASED for ALLOCATE`; write `SET ADDRESS OF B` instead. A run-time message names the first item of the storage: where only `ADDRESS OF B` is asked for and B is then used, it says `A is used, but it has no address`.

**At the next CALL** a parameter is at its argument again. For an item which is no parameter:

- IBM keeps its address, in a program which is neither INITIAL nor RECURSIVE nor compiled with THREAD (Enterprise COBOL 6.4 Language Reference, p. 18). With INITIAL it has none, nor after CANCEL of a program which was called dynamically (`DYNAM`, or the name in an item). CANCEL does nothing to a program which was called statically (p. 327), so the address stays. With RECURSIVE, THREAD and in a method the Language Reference gives it none either, but Cobaltite still keeps it: do not rely on it.
- GnuCOBOL keeps its address; with INITIAL and after CANCEL Cobaltite has none, where cobc 3.2 keeps it.
- Micro Focus without STICKY-LINKAGE has none, and using it ends the run (HRCDRHCDIR6S).

**With several parameters on one storage** each has the address of its own argument. Where a statement sets an address and another of these parameters is used, the program is refused with the point `UCA078` ([above](#address-beside-redefined-parameters)).

**Refused where the storage has no address of its own which could be set:**

- after `RETURNING` of the header: `not supported yet: setting the address of B, as it redefines A, which is after RETURNING`;
- for Micro Focus, a parameter of a method: `not supported yet: setting the address of B, as it redefines A, which is a parameter of a method`. Write `SET ADDRESS OF A`, and B follows (for Java see below);
- for Micro Focus, an item whose storage is a parameter of a method which itself has `REDEFINES`: `not supported yet: setting the address of D, as it redefines A, and the parameter B of the method has the same storage`. Use a LINKAGE record without `REDEFINES` which is no parameter.

**In Java** the program above runs as with `run`. Java refuses these, which `run` and compiled programs carry out:

- `BY REFERENCE ADDRESS OF B` (`ADDRESS OF B`);
- `EXEC CICS ... SET(ADDRESS OF B)` (`EXEC CICS`);
- for Micro Focus, not yet: a method with a record of the `LINKAGE SECTION` which is no parameter and gets an address: `records of the LINKAGE SECTION which are not parameters and get an address, which each call of Micro Focus unlinks without STICKY-LINKAGE`.

Not yet in Java, and not told by the translation: a Micro Focus method which takes the address of an item of its own `LOCAL-STORAGE`, as `SET P TO ADDRESS OF W`. The Java class which is written does not compile (`cannot find symbol`, `forgetStorage()`). Use `run` or a compiled program.

**Changed message for an item outside the LINKAGE SECTION.** `SET ADDRESS OF B` where B has `REDEFINES` in WORKING-STORAGE or LOCAL-STORAGE is refused with `the address of B cannot be set: it has to be a whole record, one of the LINKAGE SECTION` (GnuCOBOL: `... a BASED one or one of the LINKAGE SECTION`); an earlier Cobaltite said `not supported: setting the address of B, as it has REDEFINES`. A subordinate item, and any item which is not a whole record of the LINKAGE SECTION, gets the same message. For a subordinate item, set the address of its whole record B; for an item outside the LINKAGE SECTION, describe it at level 01 of the LINKAGE SECTION; or write `ADDRESS OF B` as the sending operand.

<a id="address-of-a-parameter-of-an-ibm-method"></a>
### The address of a parameter of an IBM method

**In a method of an IBM class a parameter has the value of its argument from the start of each `INVOKE` on, in storage of its own, also if the method uses `ADDRESS OF` it** (Enterprise COBOL 6.4 Language Reference, pp. 262 and 364: "only a temporary copy"). `ADDRESS OF` it is not NULL. After `SET ADDRESS OF` it is at the new address until the method ends; the next `INVOKE` has its argument again (p. 18). This holds for `run`; compiled programs and Java do not do classes of IBM.

```cobol
       identification division.
       program-id. "M" recursive.
       environment division.
       configuration section.
       repository.
       class K is "K".
       data division.
       working-storage section.
       01 o usage object reference K.
       01 v pic s9(9) binary value 7.
       procedure division.
       invoke K new returning o
       invoke o "m1" using by value v
       goback.
       end program "M".
       identification division.
       class-id. K inherits Base.
       environment division.
       configuration section.
       repository.
       class Base is "java.lang.Object"
       class K is "K".
       identification division.
       object.
       procedure division.
       identification division.
       method-id. "m1".
       data division.
       local-storage section.
       01 z pic s9(9) binary value 55.
       01 w pic s9(9) binary value 42.
       linkage section.
       01 a pic s9(9) binary.
       procedure division using by value a.
       if address of a = null
           set address of a to address of w
       end-if
       display "A " a
       display "Z " z " W " w
       goback.
       end method "m1".
       end object.
       end class K.
```

`cobaltite run --dialect IBM` shows:

```text
A 000000007
Z 000000055 W 000000042
```

With `SET ADDRESS OF A TO ADDRESS OF W` in place of the whole `IF` it shows `A 000000042`.

| Who is affected (IBM, a method with `ADDRESS OF` a parameter, or of an item with its storage) | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Any use of `ADDRESS OF` it | The value of the argument was written over the first item of the storage of the method, without a message; or the run stopped with `A is used, but it has no address` | The item keeps its value, and A has the argument | Nothing; check the data which such a run wrote |
| `IF ADDRESS OF A = NULL SET ADDRESS OF A TO ADDRESS OF W` | True: A was W | Not true: A is the argument | If A is to be W, write the `SET` without the `IF` |
| The parameter B redefines A, and A, or D which redefines A too, is used as data behind `IF ADDRESS OF D = NULL … ELSE` | True, so the use was never reached; or the run stopped there | Refused before the run: `not supported: D, as it does not have storage of its own, nor is it a parameter; the parameter B has its storage: use B, or write SET ADDRESS OF D TO ADDRESS OF B before it` (p. 264) | What the message says |
| `SET ADDRESS OF` B which redefines the parameter A, or of an item beside the parameter which redefines it | Refused: `not supported yet: setting the address of B, …` | Runs | Nothing |

<a id="the-word-program-after-call"></a>
## The word PROGRAM after CALL

**`CALL PROGRAM "SUB"` is refused before the run in every dialect.** An earlier Cobaltite ran it like `CALL "SUB"` for Micro Focus, IBM and GnuCOBOL. Take the word away if the program should come back to its caller.

| Dialect | Why | Message |
| --- | --- | --- |
| Micro Focus | The form is of Data General Interactive COBOL and needs the directive `DG` (HRLHLHDDGI01U914, HRCDRHCDIR2O). With `DG` it is `CHAIN`, but `CALL PROGRAM` is refused there too: write [`CHAIN`](#chain), which `run` and compiled programs execute | `PROGRAM after CALL is syntax of Data General Interactive COBOL` |
| IBM | The format of `CALL` does not have the word (Enterprise COBOL 6.4 Language Reference, p. 318) | `the CALL statement does not have PROGRAM` |
| GnuCOBOL | cobc 3.2 refuses it | `cobc 3.2 does not take PROGRAM after CALL` |

Not affected: a mnemonic name of a call convention before the name of the program, as in `CALL C0 "SUB"`, and, with `REMOVE"PROGRAM"`, an item which is called `PROGRAM`.

<a id="return-code-of-a-program-of-another-dialect"></a>
## RETURN-CODE of a program of another dialect

**A program gets the `RETURN-CODE` of the program which it calls as a number, also where the two have different dialects.** It is "set to the value of the RETURN-CODE special register in the called program" (Enterprise COBOL 6.4 Language Reference, p. 24). For IBM and RM/COBOL it is `S9(4) BINARY`, for GnuCOBOL and ISO 1985 `S9(9) COMP-5`.

**Not yet in Java: the number which a program of Micro Focus gives with `GOBACK GIVING` or `EXIT PROGRAM GIVING`.** `RETURN-CODE` of a caller of another dialect stays as it was, and the item after `RETURNING` of its `CALL` gets the `RETURN-CODE` of the called program (0 where it sets none), without a message; `run` and compiled programs have the number. Write `MOVE 7 TO RETURN-CODE` and `GOBACK` in the called program instead of `GOBACK GIVING 7`, which all of them do right.

A program of GnuCOBOL calls one of IBM. `cobaltite.toml`:

```toml
[source]
format = "fixed"
dialect = "gc"

[[override]]
files = "ibm/*.cbl"
dialect = "ibm"
```

`ORDERS.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       PROCEDURE DIVISION.
           CALL 'STOCK'
           DISPLAY 'STOCK GAVE ' RETURN-CODE
           MOVE 0 TO RETURN-CODE
           GOBACK.
```

`ibm/STOCK.cbl`, with `DYNAM`, without which `compile` refuses the two together:

```cobol
       CBL DYNAM
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCK.
       PROCEDURE DIVISION.
           MOVE 7 TO RETURN-CODE
           GOBACK.
```

`cobaltite run --project . ORDERS.cbl ibm/STOCK.cbl`, the compiled program and the programs translated to Java show this:

```text
STOCK GAVE +000000007
```

| Programs | Earlier builds | Now | What to do |
| --- | --- | --- | --- |
| IBM with GnuCOBOL or ISO 1985, whichever calls, and GnuCOBOL or ISO 1985 which calls RM/COBOL, with `run` | a crash when the called program came back, also if no program names `RETURN-CODE` | the run goes on | nothing |
| the same, compiled | 1792 for 7; if the caller was the program of IBM, two bytes of its `WORKING-STORAGE` were overwritten too | 7, and nothing is overwritten | compile all programs of the run again, and check the data which such a run wrote |
| two programs of which a rule file gives one another `byte-order`, with `run` and compiled | 117440512 for 7 | 7 | compile again |
| IBM calls a program which gives a number of more than four digits, in Java | 70007 | 7: the first digits are lost, as by a `MOVE` and as with `run` | translate again, and give numbers of up to four digits |

### The called program has RETURNING in its header

**A `CALL` without `RETURNING` of a program of another dialect which has it in its header stops with `run` where the item has not the 4 bytes of `RETURN-CODE`.** This is for callers of GnuCOBOL and ISO 1985. With the same `cobaltite.toml`, `ASKS.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(4) COMP.
       PROCEDURE DIVISION.
           CALL 'PRICE'
           DISPLAY 'DONE'
           GOBACK.
```

`ibm/PRICE.cbl`:

```cobol
       CBL DYNAM
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 R PIC S9(4) COMP.
       PROCEDURE DIVISION RETURNING R.
           MOVE 7 TO R
           GOBACK.
```

`cobaltite run --project . ASKS.cbl ibm/PRICE.cbl` stops when `PRICE` comes back, where earlier builds crashed:

```text
not supported: PRICE has RETURNING in its header, and is called without it: R has 2 bytes, and RETURN-CODE has 4. Give the CALL the phrase RETURNING, with a numeric item described as R, or with PIC 9 of its length where R has digits as characters
```

**What to do:** give the `CALL` the phrase, with an item described as `R`. Then `run`, the compiled program and Java show `DONE`:

```cobol
           CALL 'PRICE' RETURNING N
```

- For an item of characters which are digits, as `PIC X(4)` with `0042`, write a number of its length, `PIC 9(4)`. `java` refuses this one, as it wants two items of one description.
- The phrase takes a number alone. For a group, or for characters which are no digits, only another header helps.
- An item of 4 bytes goes on, as before: `RETURN-CODE` gets its bytes. A group with `OCCURS DEPENDING ON` counts with the length which it has when the program comes back.
- A compiled program goes on without the phrase, and does not have the value of the item in `RETURN-CODE`: not yet as with `run`. `java` refuses such a `CALL`.

### A program of Micro Focus calls one of another dialect

**Such a run stops at the `CALL`, in `run`, compiled programs and Java.** Micro Focus takes what a program gives back from the system area (HRLHLHPDF804), which a program of another dialect does not have. With `dialect = "mf"` for `ORDERS.cbl` the message is:

```text
the size of the system area of STOCK is not known, as that of addresses is not
```

- Earlier builds made the `CALL` in Java for GnuCOBOL and ISO 1985, and stopped with `RTNCODE-SIZE` for IBM.
- **What to do:** no way executes these two together. Give both programs one dialect.
- The other way round, a program of another dialect which calls one of Micro Focus, runs, but for what it gets from `GIVING` in Java: `RETURN-CODE`, or the item after `RETURNING` ([above](#return-code-of-a-program-of-another-dialect)).

<a id="chain"></a>
## CHAIN

**Micro Focus executes `CHAIN` in `cobaltite run` and compiled programs.** It passes control to another program of the run as the main program of a new run unit, without return. Java refuses a program with `CHAIN` (`not supported in Java: CHAIN is not executed yet`); other dialects keep `not supported: chain …`. The statement is Micro Focus only.

- **The target** is a literal or an alphanumeric item with the name of a separate `PROGRAM-ID`. A chain to the chaining program itself, to a program inside another, or to the name of an `ENTRY` point is refused (`HRLHLHPDF806`). A name in an item is looked up when the statement runs, with the rules of `CASE`, `FOLD-CALL-NAME`, `MAPNAME` and `TRUNCCALLNAME` as for `CALL`.
- **`USING` moves the values.** `CHAIN "S" USING X` moves the value of each identifier to the corresponding parameter of the header of `S` with the rules of a COBOL `MOVE` of the chaining program: conversion by picture and usage, truncation and padding, and the bytes where one of the two is a group. [What `MOVE` cannot do stops the run](#programs-whose-chain-using-stops-or-gives-another-value). The pages disagree: `HRLHLHPDF806` says the operation moves the value, and `HRLHLHPDF804` shares storage `BY REFERENCE`; `HRLHLHPDF806`, the page of the statement, governs. The value goes into storage of the new run unit, not into that of the program which chained or of its caller, so a later call of that program does not change it.
- **All programs are cancelled.** The chaining program and every program it called are cancelled (`HRLHLHPDF805`, `HRLHLHPDF806`): files are closed, `CBL_ALLOC_MEM` storage is freed, and data is at its first values when a program runs again. Unlike `CANCEL`, an active program is cancelled too.
- **`EXIT PROGRAM` has no effect** in the new main program: it continues after it, and `GOBACK` or the end of the program ends the run with its `RETURN-CODE` or the item of `GOBACK GIVING`.
- **`ON EXCEPTION` and `ON OVERFLOW`** run their phrase when no program has the name, and execution continues after `END-CHAIN`; nothing is cancelled then. Without the phrase the run stops with `CHAIN: there is no program NAME`. A `CHAIN` by [the name of the file](program-names.md#a-program-called-by-the-name-of-its-file) of a program, which `HRLHLHPDF806` allows, is refused, not yet, also with the phrase: `CHAIN of FOO, the file name of the program BAR, is not yet executed`. Write the name of its `PROGRAM-ID`. Every other refusal ends the run even with the phrase written.
- **`PROCEDURE DIVISION CHAINING`** is equivalent to `USING` (`HRLHLHDPF602`) and is accepted only for Micro Focus (the rule [`types.chain`](../execution/semantic-rules.md)).

Not yet executed, refused before the run or at the statement, with `not supported: …`: `USING` forms other than identifiers `BY REFERENCE` (BY CONTENT, BY VALUE, literals, `OMITTED`, `ADDRESS OF`, pointer items), a name in an item together with `USING`, a number of operands different from the parameters of the header, `CHAIN` in a program for CICS, in a run with `EXTERNAL` records or files or `EXEC SQL`, in `cobaltite test`, and in a program inside another. A target whose header has `RETURNING` is refused as the page of the header forbids it, and not as a form not done yet.

The example displays `M ABC after` with `cobaltite run --dialect MF --format FREE chain.cbl`, and also as a compiled program:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(5) VALUE "ABCDE".
PROCEDURE DIVISION.
DISPLAY "M " NO ADVANCING
CHAIN "S" USING X
DISPLAY "not run"
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(3).
PROCEDURE DIVISION USING P.
DISPLAY P NO ADVANCING
EXIT PROGRAM.
DISPLAY " after"
GOBACK.
END PROGRAM S.
```

Refusals, with the words which the run prints:

- `CHAIN "M"` in program `M`: `CHAIN of M: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806)`.
- `CHAIN "S" USING BY CONTENT X`: `not supported: CHAIN USING BY CONTENT is not yet executed: CHAIN USING takes identifiers BY REFERENCE here`.
- `CHAIN N USING X`, where `N` is an item: `not supported: CHAIN of a name in an item with USING is not yet executed`.
- a run with an `EXTERNAL` record or file: `not supported: CHAIN in a run with EXTERNAL data or files is not yet executed: HRLHLHPDF805 and HRLHLHPDF806 do not tell whether EXTERNAL data is kept and EXTERNAL files stay open`.
- a run with `[opentp1]` in the description of the input ([OpenTP1](input/README.md#opentp1)): `not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process`.
- `CHAIN "S"` where the header of `S` has `RETURNING`: `S gives back R with RETURNING, so it has to be called by another program`.
- Java: `not supported in Java: CHAIN is not executed yet`.

### Programs whose CHAIN USING stops or gives another value

**`CHAIN USING` does what `MOVE` from the item to the parameter does.** What the page of `MOVE` (`HRLHLHPDFA02`) forbids stops the run at the `CHAIN`, with the message of `MOVE`, before a value is moved; what the program displayed before stays. A group on either side gives the bytes. The directives of the chaining program count, not those of the program chained to: `HOST-NUMMOVE`, `RM`, `TRUNC"ACU"`, `DE-EDIT"1"` and `SIGNDISCARD`. Micro Focus only, `run` and compiled programs. [`check --json --for run,compile`](json.md#what-run-compile-and-java-refuse) tells each `CHAIN` which is certain to stop, `check.calls.chain`; what depends on the value it does not tell.

**An item whose bytes have no value stops the run at the `CHAIN`.** After `ACCEPT G FROM ENVIRONMENT` of a variable which is not there, `CHAIN "S" USING G` stops with `G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined` (HRLHLHPDF801), and with `HOSTFD` bytes which the record area does not have stop it as `UFI040` or `UFI041`. Give the item a value before the `CHAIN`; an `INITIALIZE` which leaves such bytes as they were does not stop it, and the run goes on and tells their use ([undefined bytes](other-results.md#undefined-bytes-after-sort-cancel-initialize-and-other-statements)).

These stop:

| Operand and parameter | An earlier Cobaltite | Message | What to do |
| --- | --- | --- | --- |
| A number with decimals to `PIC X`, `JUSTIFIED` or an alphanumeric-edited item | Its digits without the point | `P cannot receive a number with decimals` | `MOVE` it to an item such as `-(4)9.99` and give that; or give a `PIC X` item which redefines it, for its digits |
| A number or a numeric-edited item to `PIC A` | Its characters | `A is numeric, so it cannot be moved to P, which is alphabetic` | `MOVE` it to an item `PIC X` and give that |
| `PIC A` or an alphanumeric-edited item to a number, a numeric-edited item, `COMP-1` or `COMP-2` | The number, if it had digits | `A is alphabetic, so it cannot be moved to P, which is numeric` | `MOVE` it to an item `PIC X` and give that |
| `BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG` or `BINARY-DOUBLE` to `PIC X`, an alphanumeric-edited item or a group | Its digits | `A cannot be moved to P: an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE can only be moved to a numeric or numeric-edited item (HRLHLHPDFA02)` | To characters: `MOVE` it to an item with all digits of the type (below). To a group: make the operand an item of a group |
| `PIC X(8) COMP-X` or `COMP-5` to characters, from Visual COBOL 4.0 on | 18 digits | `not supported: A, PIC X(8) COMP-X or COMP-5, moved to characters, …` with `UAR021` | `MOVE` it to `PIC 9(20)` and give that; `PIC 9(18)` shows 18 digits as before and loses the first two of a larger number. Or accept the point: `--unspecified UAR021=unguaranteed` |
| `COMP-1` or `COMP-2` to `PIC X` | An internal error | `not supported: this MOVE to P, as only numbers are moved to and from floating point` | `MOVE` it to a number or a numeric-edited item and give that |
| An object reference to `PIC X` | Ran | `A is an object reference, which is set with SET, not moved` | None: there is no value |
| A DBCS item to a longer `PIC X` | Ran | `not supported: moving A to P, which would be padded: …` | A parameter of the same length |
| A number to a DBCS item | Ran | `this cannot be moved to P, which is of class DBCS: …` | A parameter `PIC X` |
| `RM`: characters to `COMP`, `COMP-3` or `COMP-5` | The number | `not supported: moving characters to P with RM, as it is not of USAGE DISPLAY` | `MOVE FUNCTION NUMVAL(A)` to a number and give that |
| `DE-EDIT"1"`: a numeric-edited item with a space, a point or a sign to a number | The number | `not supported: moving A with DE-EDIT"1", …` with `UDI033` | `MOVE FUNCTION NUMVAL(A)` to a number and give that |
| `HOST-NUMMOVE`, also by `DIALECT"OS390"`: a number of `USAGE DISPLAY` with other characters in it | Its characters, or error 163 | `not supported: moving A with HOST-NUMMOVE, as its characters are not a valid number` | Ask `IF A IS NOT NUMERIC` first, or give the item a value |
| Any operand, where the program uses a longer record which redefines the parameter beyond what was passed | The value over the whole record, or blanks | `Q goes up to byte 10, but the program was called with something of 3 bytes` | [Move a number to a larger item, or name the longer record in the header](#a-longer-record-which-redefines-the-parameter) |

These go on with another value:

| Operand and parameter | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| A number to a group | Its digits, and the sign was lost | Its bytes | Give the item of the group as the parameter if the number is meant |
| A group, or a level 66 of several items or of a group, to a number or an edited item | The number, or error 163 | Its bytes | Give the item of the group |
| `COMP-1`, `COMP-2` or an external floating-point item to a group | An internal error, or refused | Its bytes | Nothing |
| A group with `OCCURS DEPENDING ON` to a `JUSTIFIED` or edited parameter | With spaces for all occurrences | The occurrences which there are | Nothing |
| `RM`: characters to `PIC 9` of `USAGE DISPLAY` | `0012` | `  12`, as `MOVE` | `FUNCTION NUMVAL` |
| `TRUNC"ACU"`: a number with too many digits to `COMP-5` | All digits | Cut to the picture | A parameter with more digits |
| A chained program which chains on with its parameters in another order, or whose called program chains back to it | One value twice | Each parameter its own | Nothing |
| A number, an edited or floating-point item or `JUSTIFIED` as the parameter, with [a longer record which redefines it](#a-longer-record-which-redefines-the-parameter) | A wrong value such as `000`, error 163 or an internal error | The value of the `MOVE` | Nothing |

For the binary types, the item which has all digits: `PIC S9(3)` for `BINARY-CHAR`, `S9(5)` for `BINARY-SHORT`, `S9(10)` for `BINARY-LONG`, `S9(19)` for `BINARY-DOUBLE`; with `UNSIGNED` `9(3)`, `9(5)`, `9(10)` and `9(20)`. The parameter has to be at least as long.

This stops with `A cannot be moved to P: an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE can only be moved to a numeric or numeric-edited item (HRLHLHPDFA02)`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A BINARY-LONG VALUE -12.
PROCEDURE DIVISION.
CHAIN "S" USING A.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(12).
PROCEDURE DIVISION USING P.
DISPLAY "[" P "]"
GOBACK.
END PROGRAM S.
```

With an item between it shows `[0000000012  ]`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A BINARY-LONG VALUE -12.
01 E PIC S9(10).
PROCEDURE DIVISION.
MOVE A TO E
CHAIN "S" USING E.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(12).
PROCEDURE DIVISION USING P.
DISPLAY "[" P "]"
GOBACK.
END PROGRAM S.
```

#### A longer record which redefines the parameter

**A chained program stops where it uses such a record beyond what was passed to it.** `01 Q REDEFINES P PIC X(10)` over `01 P PIC X(3)` is an example. The value goes to `P` alone, whatever kind of item it is, and behind it stands only what was passed:

- Where `MOVE` copies characters, as to `PIC X`, `PIC A` or a group, the record can be used as far as the operand is long. With an operand `PIC X(10)` all of `Q` is there.
- Where `MOVE` makes another value, as for a number, an edited item or `JUSTIFIED`, the record can be used as far as `P` is long, also with a longer operand.
- This holds for every use: a `DISPLAY`, a `MOVE` to the record, `INITIALIZE`, or passing it on. A program which does not come to such a use runs.

An older version wrote the value over the whole longer record. `P` could then be wrong, as `000` in `PIC 9(3)`, or the run ended with an internal error; `Q` showed the number with leading zeros, or blanks behind the characters.

This shows `[123]` and then stops with `Q goes up to byte 10, but the program was called with something of 3 bytes`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 B PIC 9(3) VALUE 123.
PROCEDURE DIVISION.
CHAIN "S" USING B.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(3).
01 Q REDEFINES P PIC 9(10).
PROCEDURE DIVISION USING P.
DISPLAY "[" P "]"
DISPLAY "[" Q "]"
GOBACK.
END PROGRAM S.
```

- **A number:** move the parameter to an item with more digits, also where the operand is longer than the parameter. This shows `[0000000123]`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 C PIC 9(3) VALUE 123.
PROCEDURE DIVISION.
CHAIN "S" USING C.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(10).
LINKAGE SECTION.
01 P PIC 9(3).
PROCEDURE DIVISION USING P.
MOVE P TO N
DISPLAY "[" N "]"
GOBACK.
END PROGRAM S.
```

- **Characters, also where the parameter was `JUSTIFIED`:** name the longer record in the header, and let the shorter one redefine it. This shows `[abc][abcde     ]`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 D PIC X(5) VALUE "abcde".
PROCEDURE DIVISION.
CHAIN "S" USING D.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
LINKAGE SECTION.
01 Q PIC X(10).
01 P REDEFINES Q PIC X(3).
PROCEDURE DIVISION USING Q.
DISPLAY "[" P "][" Q "]"
GOBACK.
END PROGRAM S.
```

## The index of a table in LOCAL-STORAGE or LINKAGE

**In a program which can call itself, each CALL has its own index for a table in the `LOCAL-STORAGE SECTION` or `LINKAGE SECTION`, and the index has no value until the CALL gives it one.** For Micro Focus such a program is one with a `LOCAL-STORAGE SECTION`, also if it never calls itself (HRLHLHPDF40F; without a value: HRLHLHCPRO01U052, and `DEFAULTBYTE` does not reach it: HRLHLHPDF306); for IBM one with `RECURSIVE`, and a method (Enterprise COBOL 6.4 Language Reference, pp. 74 and 203). A table in `LOCAL-STORAGE` counts in every program. `SET … TO`, `PERFORM VARYING` (its FROM) and `SEARCH ALL` give a value; `SET … UP BY` does not. Run, compiled programs and Java tell the same words and have the same status.

**What happens where the CALL has not given the index a value:**

| Use | What you see |
| --- | --- |
| a subscript outside of the table (alone, or with `+` or `-` a number), and `SEARCH` (format 1, serial) which begins at the index | the run stops with the message below: for a subscript a run-time error (status 255 for Micro Focus on UNIX, 32 on Windows, 3 for the other dialects), or with `NOBOUND` a limit of ours with status 3; for `SEARCH` a stop of ours with status 3. `SEARCH ALL` gives the index a value and is none of these |
| a subscript which lies inside the table, as 8224 (two spaces) with `OLDINDEX` in a table of 9000 | told with the words for T, and the element of that number is used, as today |
| any other use, as `SET N TO X`, `IF X > 5`, `PERFORM UNTIL X > 5`, `SET X UP BY 1`, `PERFORM VARYING N FROM X`, a subscript with more than that in it | a warning `run.data.undefined-bytes` with the index and the remedy, one line for the uses with the same words, with ` (reached N times)`; the run goes on with a number which no program can count on |

The words of the warning are `the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start`; where a table is used they are `the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start`. The line is `warning: <text> (reached N times)`, after what the program wrote: in `run`, in compiled programs and in Java at the end. `run --json` gives it with the position of the first use. A subscript (inside or outside) and `SEARCH` say `for T`; the other uses say `before it is used`. The one-line count is the sum of the uses with the same words.

Example 1, a program with an index of a table in `LINKAGE` which one CALL SETs and the next CALL uses:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE "12345".
       PROCEDURE DIVISION.
           CALL "S" USING A
           CALL "S" USING A
           CALL "S" USING A
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       LINKAGE SECTION.
       01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
       PROCEDURE DIVISION USING G.
           IF D = 0 SET X TO 1 ELSE SET X UP BY 1 END-IF
           MOVE 1 TO D
           DISPLAY T(X)
           GOBACK.
       END PROGRAM S.
```

It shows `1`, and the second CALL tells for `SET X UP BY 1`:

```
warning: the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start (reached 1 times)
```

and ends at `T(X)` with a run-time error (status 255 for Micro Focus):

```
the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start
```

The way out keeps the number in WORKING-STORAGE: `01 KEPT PIC 9(5) VALUE 1.`, `SET X TO KEPT` at the start and `SET KEPT TO X` before GOBACK. It runs with status 0, tells nothing and shows `1`, `2`, `3`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE "12345".
       PROCEDURE DIVISION.
           CALL "S" USING A
           CALL "S" USING A
           CALL "S" USING A
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       01 KEPT PIC 9(5) VALUE 1.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       LINKAGE SECTION.
       01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
       PROCEDURE DIVISION USING G.
           SET X TO KEPT
           IF D = 0 SET X TO 1 ELSE SET X UP BY 1 END-IF
           MOVE 1 TO D
           DISPLAY T(X)
           SET KEPT TO X
           GOBACK.
       END PROGRAM S.
```

`SET X TO 1` at the start of each CALL, as the messages say, runs with status 0, tells nothing and shows `1`, `2`, `2`: the index begins again at 1 in each CALL, so the `SET X UP BY 1` of the later CALLs gives 2:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE "12345".
       PROCEDURE DIVISION.
           CALL "S" USING A
           CALL "S" USING A
           CALL "S" USING A
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       LINKAGE SECTION.
       01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
       PROCEDURE DIVISION USING G.
           SET X TO 1
           IF D = 0 SET X TO 1 ELSE SET X UP BY 1 END-IF
           MOVE 1 TO D
           DISPLAY T(X)
           GOBACK.
       END PROGRAM S.
```

Example 2, `SEARCH` without a `SET` before it in the second CALL:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE "12345".
       PROCEDURE DIVISION.
           CALL "S" USING A
           DISPLAY "--"
           CALL "S" USING A
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       LINKAGE SECTION.
       01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
       PROCEDURE DIVISION USING G.
           ADD 1 TO D
           IF D = 1 SET X TO 2 END-IF
           SEARCH T AT END DISPLAY "END"
           WHEN T(X) = 3 DISPLAY "F" END-SEARCH
           GOBACK.
       END PROGRAM S.
```

The first CALL finds the element and shows `F`, and the caller shows `--`. The second CALL ends at `SEARCH` (a stop of ours, status 3) with

```
the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start
```

and shows neither `END` nor `F` in that CALL. With `SET X TO 1` before `SEARCH` in each CALL it runs with status 0, tells nothing and shows `F`, `--`, `F`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE "12345".
       PROCEDURE DIVISION.
           CALL "S" USING A
           DISPLAY "--"
           CALL "S" USING A
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       LINKAGE SECTION.
       01 G. 05 T PIC 9 OCCURS 5 INDEXED BY X.
       PROCEDURE DIVISION USING G.
           ADD 1 TO D
           IF D = 1 SET X TO 2 END-IF
           SET X TO 1
           SEARCH T AT END DISPLAY "END"
           WHEN T(X) = 3 DISPLAY "F" END-SEARCH
           GOBACK.
       END PROGRAM S.
```

**With `OLDINDEX`** a table of 9000 occurrences has at the start of a CALL 8224 (two spaces), which lies inside: a use as a subscript (`MOVE ... TO T(X)`) is told with the words for T and changes `T(8224)`, as today; `SEARCH` stops as in Example 2 (status 3). This is ours: no page tells what the index holds before SET.

**Rules without recursion** (`run.recursion` none or not-supported) have the same lifetime for the index of a table in `LOCAL-STORAGE`: it is new at each CALL. With the built-in rules that run a program with such a recursion, GnuCOBOL and ISO 1985, it begins as at the first CALL today: 1 (`initial_values()` with `FirstValue::Initialized` of rules/GC-run.toml, though data without a VALUE there is X"00"). The bytes are ours; no page of these dialects was read on an index before SET. Nothing is warned and nothing stops by this part; a subscript outside the table stops with the ordinary subscript message, and `SEARCH` runs as today. RM/COBOL, Hitachi, Fujitsu, ACUCOBOL-GT, NonStop and ISO 2002 and later do not run a program with a CALL under their built-in rules: RM/COBOL refuses CALL (its rules have no value for `run.program-names`, URR042), Hitachi and Fujitsu have no complete run rules, and ACUCOBOL-GT, NonStop and ISO 2002 and later need `--rules`; with `--rules` the rules given decide what is told and what the index holds, as for Micro Focus and IBM above.

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Micro Focus with a `LOCAL-STORAGE SECTION`, IBM with `RECURSIVE`: the index of a table in `LOCAL-STORAGE` or `LINKAGE` is SET in one CALL and used in the next one (run, compiled programs, Java, with the same status) | It kept its value | The run stops at `SEARCH` (status 3) and at a subscript outside of the table (a run-time error: 255 Micro Focus, 32 on Windows, 3 others; 3 with `NOBOUND`); every other use is told by a warning, and has another number than before | `SET` it at the start of each CALL, or keep the number in WORKING-STORAGE |
| The same programs, which use such an index before the first `SET` of the first CALL (run, compiled programs, Java) | `SEARCH` executed `AT END` (Micro Focus) or stopped at `WHEN` (IBM); others went on without a word | `SEARCH` stops with the message (status 3); the others are told; with `OLDINDEX` a subscript inside the table is told and goes on | the same |
| GnuCOBOL and ISO 1985: an index of a table in `LOCAL-STORAGE` which is SET in one CALL and used in the next one | It kept its value | 1 at the start of each CALL, as with cobc 3.2; nothing is told | the same |
| RM/COBOL, Hitachi, Fujitsu, ACUCOBOL-GT, NonStop and ISO 2002 and later: an index of a table in `LOCAL-STORAGE` SET in one CALL and used in the next one | It kept its value | Not run with a CALL by their built-in rules: RM/COBOL refuses CALL, Hitachi and Fujitsu lack run rules, and the others need `--rules`; the rules given decide the value and whether anything is told | With `--rules`, `SET` it at the start of each CALL, or do not rely on the bytes |
| Micro Focus and IBM: a program or method which calls itself, and uses the index of such a table behind the CALL | It had the index of the inner CALL | It has its own | nothing |
| The same with `PERFORM … TIMES` around the CALL, in `run` and compiled programs | It ended after the round of the inner CALL | All its rounds are executed | nothing |
| Micro Focus: the same with two sections used as functions in one expression, or with a section which performs itself, in `run` and compiled programs | The result or the parameter of the inner CALL | Its own | nothing |
