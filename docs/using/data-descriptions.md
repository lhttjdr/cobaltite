# When CONSTANT, REDEFINES, VALUE, EXTERNAL or a level 78 is refused

What to change or set when a program of Micro Focus is refused because of `CONSTANT`, `REDEFINES`, `VALUE`, `EXTERNAL` or a constant of level 78, and ran with an older build of Cobaltite.

Related: [the rules, with their pages](../dialects/compatibility/README.md#perform-abbreviated-conditions-and-set-to-true-of-micro-focus) · [points no manual settles](../unspecified-behaviour.md#registered-points) · [VALUE with two numbers](value.md) · [all docs](../README.md)

**These forms are forbidden by the manuals of Micro Focus, in every version.** `run`, `compile` and `java` refuse the program, and nothing runs; `check` and `lint` tell the same. Other dialects are as before.

If a copybook of the program is missing, the messages are only warnings of `check`: the copybook can have what is asked for. `run` stops at the missing copybook.

## Who is affected

| The program has | Older builds | Now it is refused with | What to do |
| --- | --- | --- | --- |
| A statement which changes an item with `CONSTANT`. Also: `CALL … RETURNING` it, `FILE STATUS`, `CRT STATUS`, `USING` or `TO` in a screen, and `PROCEDURE DIVISION USING` or `ENTRY … USING` one of the `WORKING-STORAGE SECTION` or the `FILE SECTION` | The item was changed | `K cannot be given a value, as it is described with CONSTANT` | Leave `CONSTANT` out, or [change a copy](#a-constant-which-is-changed). Describe a parameter in the `LINKAGE SECTION` |
| A change of an item whose elementary `TYPEDEF` has `CONSTANT`, of a group with it (but not by `INITIALIZE` where no other item shares the constant's storage), or of a redefinition of it | The item was changed | `U cannot be given a value, as its type T is described with CONSTANT` | Leave `CONSTANT` out of the type, or change the other items of the group one by one |
| `INITIALIZE` of a group with an item of an elementary type with `CONSTANT` and another item which shares its storage, as `V0 PIC X`, `V1 REDEFINES V0 USAGE T`, `V2 PIC X` | The bytes of the constant changed through the other item | `V0 cannot be given a value, as V1, which shares its storage and whose type T is described with CONSTANT, would change` | Leave `CONSTANT` out of the type, or initialize the items beside `V1` one by one (`V2`) |
| `SET ADDRESS OF L TO ADDRESS OF K`, with `CONSTANT` at `K` | `L` had the storage of the constant | `the address of K cannot be given to L, as K is described with CONSTANT` | Move `K` to another item, and take the address of that |
| `CONSTANT` below level 01 with a name (`05 CONSTANT` at level 21 on has no name and is no constant, see below), in another section, without `VALUE`, or with `COMP-1`, `COMP-2`, `PIC 1`, a pointer, `REDEFINES`, `EXTERNAL-FORM`, an index-name, `THREAD-LOCAL` or a table in a table | An item as without the word | `K cannot have CONSTANT, as it has no VALUE`, or another reason | What the message says: mostly, leave `CONSTANT` out or give `VALUE` |
| `REDEFINES` of an item with `CONSTANT` | It lay on the constant | `B cannot redefine K, which is described with CONSTANT` | Leave out one of the two clauses: the word `CONSTANT`, or `REDEFINES`, and move the constant to the other item |
| `REDEFINES` with an item between it and its object | It lay on its object | `C cannot redefine A, as B, which is between the two, has storage of its own` | [Put it right behind the object](#redefines-behind-another-item) |
| `VALUE` at an item with `REDEFINES`, or at one in it. Not the `VALUE` of a condition-name (level 88) | It was written over the first value of the redefined item. In the `LINKAGE SECTION` only `INITIALIZE … TO VALUE` of the item used it | `C cannot have VALUE, as B, which it is in, redefines A` | [What the message says](#value-in-a-redefinition): `MOVE`, or `VALUE` at the item with the same bytes |
| `VALUE` at a group, and at an item in it. Not the `VALUE` of a condition-name (level 88) | The storage had the value of the group, and over it that of the item | `A cannot have VALUE, as G, which it is in, has one` | [Keep one of the two](#value-of-a-group-and-of-an-item-in-it) |
| `VALUE` in an `EXTERNAL` record, or in a record of an `EXTERNAL` file. Not the `VALUE` of a condition-name (level 88) | The item started with spaces, without the value. Only `INITIALIZE … TO VALUE` used it | `A cannot have VALUE, as E, which it is in, is EXTERNAL` | [Give the value with `MOVE`](#value-in-an-external-record) |
| `EXTERNAL` at level 77 or below level 01, in the `LINKAGE SECTION`, at a record of a file, at an item without a name, or beside `REDEFINES` or `THREAD-LOCAL` | Below level 01, in the `LINKAGE SECTION` and beside `REDEFINES` it was dropped: other programs did not see the item. At level 77 and beside `THREAD-LOCAL` it worked. The others were refused with `EXTERNAL here` | `E cannot be EXTERNAL, as it is of level 77 and not 01`, or another reason | [Describe it at level 01](#external-below-level-01), or what the message says |
| `78 L VALUE LENGTH OF G`, with no item behind the group `G` yet | The length of the whole group, also of items behind the constant | `L has LENGTH OF G, a group which is not complete there` | [Put the level 78 behind the next item](#the-length-of-a-group) |
| `LENGTH OF`, `SIZE OF` or `START OF` an item which comes later | The value of that item | `L has LENGTH OF G, which is described only after it` | Put the level 78 behind the item |
| A level 78 which is used before its entry, in `VALUE`, a condition-name, a file description, `SELECT`, a screen or another level 78 | Its value | `K is used before it has been described` | Put its entry before, or write the value. For a file description, a `WORKING-STORAGE SECTION` before the `FILE SECTION` can have it; in the `ENVIRONMENT DIVISION` only the value can stand |
| `ACCEPT A FROM B`, B with `CONSTANT` | B was refused, as it was written | nothing: B is only read | — |
| `ENTER "f" OF B USING A`, B with `CONSTANT` | B was refused | nothing: B is a file mnemonic, not used | — |
| `JSON PARSE D INTO G SUPPRESS X OF G`, X of a type with `CONSTANT` | X and G were refused | nothing: X is left out of the assignment, and the write of G does not count X | — |
| `START` of a thread ... `ON EXCEPTION N`, or `INVOKE ... ON EXCEPTION N`, with N `CONSTANT`, after `RETURNING` or `GIVING` (`INVOKE`), or `RETURNING`, `IDENTIFIED` or `STATUS` (`START`) | N was refused, as it was written | nothing: N is open (`any`) | — |

With an item whose elementary type has `CONSTANT` these run (a group type with `CONSTANT` is the point `UDT075` in the table below):

- `READ` of a file whose record has such an item, and a `MOVE` to another record of that file. The item can change then;
- `INITIALIZE` of a group, with every phrase: the constant keeps its value, and the other items are initialized, as what cannot be the receiving item of a `MOVE` is left out (HRLHLHPDF90B). It is refused only where another item of the group shares its storage, with the message in the table above; a group type with `CONSTANT` is refused as `UDT075`;
- a part of the group, `MOVE … TO V(1:3)`, and a change through a pointer. The item changes;
- an entry `05 CONSTANT PIC X VALUE "Q"` at level 21 on, which has no name: the rules of `CONSTANT` treat the word behind the level-number as the name, so no rule for `CONSTANT` applies, and `INITIALIZE G WITH FILLER` initializes it as the FILLER it is.

## An item with the name CONSTANT

**From level 21 of Micro Focus on, `01 CONSTANT` is an item without a name**: `CONSTANT` is a reserved word (the tables of Visual COBOL 10.0 to 12.0, fac1742952204520), so the word is the clause. A statement which names the item is refused:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CONSTANT PIC X(4) VALUE "OPEN".
       PROCEDURE DIVISION.
           DISPLAY CONSTANT
           STOP RUN.
```

`CONSTANT is not defined: the word is reserved from level 21 on (fac1742952204520), so 01 CONSTANT is an item without a name: give the item another name, or write $SET REMOVE"CONSTANT" before the program`

- Give the item another name.
- Or write `$SET REMOVE"CONSTANT"` before the program: then the word is a name again.
- Below level 21, as with `--dialect MF:VC-2.3`, the program runs as it is.
- With `--dialect MF` and `--rules` of an older release (a rule file with `syntax = "MF:VC-2.3"`), the source is still Micro Focus at the latest level: the word is reserved and the message is told. For the older words write `--dialect MF:VC-2.3`: the program runs as it is.

## What no manual settles

Four forms are refused by default, and can be accepted with a warning:

| The program has | Point | What to do |
| --- | --- | --- |
| `SET ADDRESS OF L`, `CALL "CBL_ALLOC_MEM" USING ADDRESS OF L …`, or `EXEC CICS` with `SET(ADDRESS OF L)` or `ADDRESS CWA(ADDRESS OF L)`, with `CONSTANT` at `L` | `UDT073` | Leave `CONSTANT` out of `L`, or set the point |
| `REDEFINES` at level 01 or 77 of the `LINKAGE SECTION`, with another record between | `UDT074` | Put it right behind its object, or set the point |
| A change of an item whose `TYPEDEF` is a group with `CONSTANT` | `UDT075` | Leave `CONSTANT` out of the type, or set the point |
| A level 78 used before its entry, in a contained program, where the program around has a `GLOBAL` one of the same name | `UDT077` | Put the entry before, or give one of the two another name. The point takes the outer one; older builds took the outer one in `PICTURE` and `OCCURS`, and the later one in `VALUE` |

To keep the results of older builds, give `--unspecified UDT074=unguaranteed`. In a project, `cobaltite.toml` has it, and `cobaltite run --project . NAME.cbl` reads it:

```toml
[unspecified]
rules = { UDT074 = "unguaranteed" }
```

## A constant which is changed

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONST1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE CONSTANT PIC 9(3) VALUE 19.
       01 NEW-RATE PIC 9(3).
       PROCEDURE DIVISION.
           ADD 1 TO RATE
           DISPLAY RATE
           STOP RUN.
```

The message is `RATE cannot be given a value, as it is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move RATE to another item and change that`.

- If `RATE` is to change, leave the word `CONSTANT` out: the program shows 020.
- If it is to stay, change a copy: `MOVE RATE TO NEW-RATE` and `ADD 1 TO NEW-RATE`.

## The length of a group

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONST2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER.
           05 CUST-NO PIC 9(6).
           05 CUST-NAME PIC X(20).
       78 CUST-LEN VALUE LENGTH OF CUSTOMER.
       01 TOTALS PIC 9(4).
       PROCEDURE DIVISION.
           DISPLAY CUST-LEN
           STOP RUN.
```

The message is `CUST-LEN has LENGTH OF CUSTOMER, a group which is not complete there (HRLHLHPDF40R): put the level 78 behind the next item of the same or a lower level number, or describe such an item between the two`.

- Put the line with the level 78 behind `TOTALS`: the program shows 26.
- If no item follows, describe one behind the group, such as `01 FILLER PIC X.`

## REDEFINES behind another item

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONST3.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC X(4) VALUE "0042".
       01 COUNTER PIC 9(4).
       01 AMOUNT-N REDEFINES AMOUNT PIC 9(4).
       PROCEDURE DIVISION.
           DISPLAY AMOUNT-N
           STOP RUN.
```

The message is `AMOUNT-N cannot redefine AMOUNT, as COUNTER, which is between the two, has storage of its own (HRLHLHPDF40K): put AMOUNT-N right behind AMOUNT`.

- Put the line of `AMOUNT-N` right behind that of `AMOUNT`: the program shows 0042.

## VALUE in a redefinition

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUE1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-DATE PIC X(8).
       01 ORDER-PARTS REDEFINES ORDER-DATE.
           05 ORDER-YEAR PIC 9(4) VALUE 2026.
           05 ORDER-MONTH PIC 99 VALUE 12.
           05 ORDER-DAY PIC 99 VALUE 31.
       PROCEDURE DIVISION.
           DISPLAY ORDER-DATE
           STOP RUN.
```

The message is `ORDER-YEAR cannot have VALUE, as ORDER-PARTS, which it is in, redefines ORDER-DATE (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out, and give the value with a statement, such as MOVE`, and one like it for each of the other two.

- Leave the three `VALUE` clauses out, and write `MOVE 2026 TO ORDER-YEAR` and so on where the program starts. The program shows 20261231.
- In a program which is called several times the `VALUE` counted once. Do the `MOVE` once too: with `01 STARTED PIC X VALUE "N".`, write `IF STARTED = "N"` around it, and `MOVE "Y" TO STARTED` behind it.
- Where all items are `DISPLAY` without a sign, as here, one `VALUE` at the redefined item does the same: `01 ORDER-DATE PIC X(8) VALUE "20261231".` The program shows 20261231.
- If both have the same value, leave out that of the redefinition: nothing changes.
- If the redefined item has another `VALUE` already, older builds started with that of the redefinition. Leave that out where the program was meant to start with the first one; else give its value with `MOVE`.
- If the items are of different kinds, as `PIC 9(8) COMP` over `PIC X(4)`, do not move the `VALUE` to the other item: it would be other bytes. For a pointer, write `SET … TO NULL`.
- `INITIALIZE` of such an item `ALL TO VALUE` leaves it as it is once the `VALUE` is gone: write the `MOVE` in its place.

## VALUE of a group and of an item in it

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUE2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTALS VALUE SPACES.
           05 TITLE-LINE PIC X(5).
           05 AMOUNT PIC 9(3) VALUE ZERO.
       PROCEDURE DIVISION.
           DISPLAY TOTALS
           STOP RUN.
```

The message is `AMOUNT cannot have VALUE, as TOTALS, which it is in, has one (HRLHLHPDF40R): leave VALUE out, or leave it out of TOTALS and give the other items in TOTALS a VALUE of their own`.

- To keep the result of older builds, leave the `VALUE` of the group out, and give each item its own: `05 TITLE-LINE PIC X(5) VALUE SPACES.` The program shows five spaces and 000. Look at every item of the group: one without a `VALUE` had the bytes of the group.
- If the value of the group is the right one, leave the `VALUE` of the item out.

## VALUE in an EXTERNAL record

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUE3.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 COUNTERS EXTERNAL.
           05 RUN-NO PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           DISPLAY RUN-NO
           STOP RUN.
```

The message is `RUN-NO cannot have VALUE, as COUNTERS, which it is in, is EXTERNAL (HRLHLHPDF409): leave VALUE out, and give the value with a statement, such as MOVE`.

- Leave the `VALUE` out, and write `MOVE 1 TO RUN-NO` where the program which runs first starts. The program shows 0001; older builds showed four spaces.
- `INITIALIZE COUNTERS ALL TO VALUE` did give the item its `VALUE`. Without the `VALUE` it leaves the item as it is: write `MOVE 1 TO RUN-NO` in its place.
- Do not write it in the other programs with the record, as they would set the item back.

## EXTERNAL below level 01

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTERN1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHARED-ITEMS.
           05 STATE-CODE EXTERNAL PIC X(4).
       PROCEDURE DIVISION.
           MOVE "OPEN" TO STATE-CODE
           DISPLAY STATE-CODE
           STOP RUN.
```

The message is `STATE-CODE cannot be EXTERNAL, as it is of level 05 and not 01 (HRLHLHPDF402): describe it at level 01, or leave EXTERNAL out`.

- If other programs are to see the item, describe it as `01 STATE-CODE EXTERNAL PIC X(4).`, outside of the group. It is no part of the group then. Older builds gave each program its own item, so the programs see each other's values for the first time.
- If the program ran right with older builds, it did so with an item of its own: leave `EXTERNAL` out.
- An item of level 77 gets level 01, and stays the same item.
