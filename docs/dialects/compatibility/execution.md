# Executing programs

English · [简体中文](../../zh/dialects/compatibility/execution.md) · [日本語](../../ja/dialects/compatibility/execution.md)

Part of [Versions and what is supported](README.md). Related: [all docs](../../README.md)

`cobaltite run` refuses a program with anything which is not supported. It follows the
rules of `--dialect IBM`, the default, `--dialect MF`, `--dialect GC` or `--dialect ISO:1985`, and refuses the
other dialects.

- Those of IBM and Micro Focus are from their manuals; those of GnuCOBOL are what cobc 3.2
  does with its default configuration. For the standard see ¹¹ [above](README.md#dialects-and-versions).
- `--dialect RM` has the rules for storage of RM/COBOL, and 36 of the 63 rules for executing
  programs, from its manuals ([RM-run.toml](../../../crates/cobaltite-rules/rules/RM-run.toml)); the others, such as how
  many digits intermediate results keep, are not told there, so its programs are still refused, with the names of
  these rules.
- `--dialect HITACHI` has its rules for executing programs from its manuals and the standard which they name
  ([HITACHI-run.toml](../../../crates/cobaltite-rules/rules/HITACHI-run.toml),
  [HITACHI.toml](../../../crates/cobaltite-rules/rules/HITACHI.toml)): programs execute for the rules which have
  values, files are not done yet and a program with a file is refused until its file rules have values, and what depends
  on a rule without a value is refused with its name and page. `run.communication` is `"none"`: Hitachi's `CD`, `SEND`
  and `RECEIVE` belong to OpenTP1, of which only the `CALL` interface is executed
  ([input.md](../../using/input/README.md#opentp1)), with the rules of another dialect such as `MF`, not these statements.
- `--dialect FUJITSU` has only `run.communication` from its manuals
  ([FUJITSU-run.toml](../../../crates/cobaltite-rules/rules/FUJITSU-run.toml)): it has no communication module of the
  standard. The other rules are not known yet, so its programs are still refused, with the names of these rules.

Where IBM and GnuCOBOL differ is listed in
[run.rs](../../../crates/cobaltite-rules/src/run.rs). Invalid numbers and subscripts out
of range end the program with an error for both, and so does a file of `USING` or
`GIVING` which cannot be read or written, unless a `USE` procedure for it is there
(not for GnuCOBOL, see [sort-files.md](../../using/sort-files.md)). Only if it cannot be opened, GnuCOBOL
leaves it out, and puts 16 in `SORT-RETURN`.

With `--input` the input comes from a file which describes it, see [input.md](../../using/input/README.md). What
that does not tell is an error. Without it, a `CALL` of a program which is not among
the given sources is one as well, unless there is `ON EXCEPTION`.

## BY VALUE and RETURNING

This is the rule `by-value`. Nothing is guessed where the manual of IBM or cobc leaves something undefined: the
program is refused, or ends with an error at the `CALL`.

| | IBM, from its Language Reference | GnuCOBOL, as cobc 3.2 does it |
| --- | --- | --- |
| `BY VALUE` | binary items, `COMP-1`, `COMP-2`, one character, also a national one, `LENGTH OF`, integers with up to 9 digits as 4 bytes, floating-point literals as `COMP-2` | any number, as an integer of 8 bytes without its decimal point: -1.25 is passed as -125. Of `COMP-3` and `DISPLAY` items only the last 4 bytes of that are used. `COMP-1` and `COMP-2` as they are. Any other item is passed `BY CONTENT` |
| The parameter | `BY VALUE` as well, with the same size and kind | `BY VALUE` as well, and `COMP-5`, which can be shorter, or the same `COMP-1` or `COMP-2` |
| Numeric literals `BY REFERENCE` or `BY CONTENT` | refused | `COMP-5` items of 4 bytes, or of 8 if they have decimals or are larger |
| `CALL ... RETURNING` | the item after `RETURNING` in the header of the other program, which needs the same description. It comes back by the rules of `MOVE` (Enterprise COBOL 6.5, p. 332), so an edited item is edited once more | the `RETURN-CODE` of the other program |
| The item, if the program changes a subscript of it | the one which it names when the program has come back: the value is moved by the rules of `MOVE`, by which subscripts and lengths are "evaluated immediately before the data is moved into that receiving field" (Enterprise COBOL 6.4 Language Reference, pp. 323 and 401) | the one which it names when the program has come back |
| `RETURNING` in the header | in programs which are called and not nested | refused: cobc gives the item no storage, and using it crashes |

For RM/COBOL (`by-value = "giving-by-reference"`, Language Reference Manual of RM/COBOL 12, pp. 189-191
and 283): there is no `BY VALUE`. `GIVING` or `RETURNING` of the `CALL` and of the header is one more argument
`BY REFERENCE`, after those of `USING`; in the header it can also be before `USING`, and its item has level 01 or 77
in the `LINKAGE SECTION`, without `REDEFINES`. If the `CALL` has fewer arguments of `USING`, the item still goes
to that of `GIVING`. If the header has no `GIVING`, the item of the `CALL` is not changed; if the `CALL` has none,
that of the header can only be the operand of `ADDRESS OF`, which is `NULL`. This is
not executed yet: `run` and compiled programs refuse every `CALL` for RM/COBOL, as no manual tells whether the case of
the letters of a program name counts (`URR042`), and `ADDRESS OF`, as there is no rule for `run.pointers`. Java refuses RM/COBOL.

For Micro Focus, from its Language Reference:

- The system area has the size of an address: 4 bytes, or 8 with rules which have addresses of 8 bytes. Both
  sizes are tested in the interpreter and in compiled programs (`giving-address-mf` and `giving-address-8-mf` in
  `apps/cobaltite-cli/tests/compile`, the latter with rules which have addresses of 8 bytes).
- `BY VALUE` passes numeric literals, `ZERO` and `LENGTH OF` as `COMP-5` with a sign, of the bytes of the
  system area, without the decimal point. The parameter is a binary item of that size, of any usage and picture.
  With `SIZE` after it a numeric literal has that many bytes, from 1 to the size of the area.
- A numeric literal `BY VALUE` can fill all bits of its bytes (HRLHLHPDF804): 1 byte takes -128 to 255. A parameter without a sign gets 255 as 255 and -1 as 255; one with a sign gets the highest bit as the sign. A literal which needs more bytes is refused before the run.
- It passes binary items as `COMP-5`. The parameter has the same description but for its usage, which can be
  `BINARY`, `COMP`, `COMP-4`, `COMP-5` or `COMP-X`, and the bytes are put in its order.
- Other items and literals of up to the size of the system area are passed as they are, to a parameter with the same description.
  Alphanumeric and national literals also need fewer than 8 characters.
- Items in floating point, larger ones and parts of items are refused.
- A numeric literal which is passed `BY REFERENCE` or `BY CONTENT` is an integer of 32 bits without its
  decimal point: in `COMP-X` if it is not negative, in `COMP` if it is. The parameter has to have the same
  description. So it is with addresses of 8 bytes as well: Visual COBOL and Enterprise Developer 4.0 to 11.0 have the sentence in HRLHLHPDF804 without a condition, while the one on `BY VALUE` beside it tells 32 and 64 bits apart. Visual COBOL and Enterprise Developer 3.0, Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1 have no numeric literals there at all.
- NetCOBOL has no numeric literal among the arguments of `CALL` (6.4.6 of its Language Reference, syntax
  rule 8, in V11.0 to V12.2; the same rule in the COBOL文法書 of V10.2, p. 262, and V10.5, p. 264), so it is refused there. COBOL2002 passes a numeric constant
  as 4 bytes in binary `BY VALUE` and `BY CONTENT` and takes none `BY REFERENCE` (25.4.5 of the 拡張仕様編, 17.1.3 of
  the 使用の手引 手引編); `BY CONTENT` it is compared with the parameter ([below](README.md#constants-as-arguments-of-call-in-cobol2002)).
- `GOBACK`, `EXIT PROGRAM` and `STOP RUN` can have `GIVING` or `RETURNING`, which are equivalent. The value goes to the system area, and the program's own `RETURN-CODE` stays as it was. Without the phrase the system area gets `RETURN-CODE`, as a `MOVE` to `COMP-5` of its size would put it there.
  - What can follow (HRLHLHPDF907, HRLHLHPDF908, HRLHLHPDFC06): an integer, `ZERO`, which stands for a numeric literal (HRLHLHCLANU014F004), a level 78, `LENGTH OF` an item, or an item, also qualified, subscripted or with reference modification. `GOBACK` and `EXIT PROGRAM` also take `ADDRESS OF` an item and an item of `USAGE POINTER`. Another literal or figurative constant is refused.
  - An item needs the size of the system area. After `GOBACK` and `EXIT PROGRAM` an alphanumeric item can be shorter, with as many character positions "as is required to hold the return value" (HRLHLHPDF907; the example HRLHLHEXAM03). A part of an item needs the size of the area; where its length is computed, as in `E(1:N)`, the program ends at the statement if it is another one.
  - `STOP RUN` ends the run with the value, also in a called program and in one with `RETURNING` in its header. `GOBACK` in the program which runs first does the same (HRLHLHPDF908). Both take the value before the files are closed, so with `HOSTFD` the item can be in the record area of an open file.
  - `EXIT PROGRAM` in the program which runs first goes on with the next statement and evaluates nothing of the operand (HRLHLHPDF907): no subscript is checked, and no parameter has to be there, unless `EXITPROGRAM"GOBACK"` makes it a `GOBACK`.
  - From Visual COBOL 3.0 on the status of the run has the size of `RETURN-CODE`, which `RTNCODE-SIZE` gives (HRLHLHPDFC06, HRCDRHCDIR5S). The books before, and those of Server Express and Net Express, do not name the directive: there the item is S9(9) `COMP-5`, or has the size of an address. `RETURN-CODE` itself is taken in each of its sizes, as without `GIVING`, by a `MOVE` to `COMP-5`, also in a program which another one called.
  - What a program gives back to another one has the size of an address (HRLHLHPDF804). An item or integer which fits only as the status ends the run at the statement in a called program; one which fits only for a caller is refused before a run which starts with its program.
  - The status needs a `COMP-5` item: HRLHLHPDFC06 wants the type and usage which the operating system expects, and does not tell what it gets of others. Another number, also a `COMP-5` item with decimals or `P` in its `PICTURE`, text, a group or a part of an item is [UCA041](../../unspecified-behaviour.md#registered-points): it is refused before anything runs, for `STOP RUN` in every program and for `GOBACK` in the program which runs first. A program which is only called is not touched. A pointer is refused at every level. What to write instead: [the user guide](../../using/status.md).
  - `SIZE` after the integer of `STOP RUN` is refused: only the picture has it (HRLHLHPDFC20IMG).
- `CALL ... GIVING` (or `RETURNING`, with or without `INTO`) needs an item with the size of the system area if the
  other program has no `RETURNING` in its header, and gets the bytes of the area. Without `GIVING`, `RETURN-CODE`
  gets it as a `MOVE` of what the program gave back, of whatever usage. When the program comes back, the item
  needs the type and usage of what it gave back: `COMP-5` for an integer or `RETURN-CODE`, `USAGE POINTER`
  for `ADDRESS OF`, else those of the item after `GIVING`. Of numbers only the usage counts. Otherwise the run
  stops with an error. `COMP-5` and `COMP-X` are told apart by the order of their bytes, so not on a machine with the highest byte first. With a program which has `RETURNING` both items need the same description, as for IBM.
  - Characters which come back to a `CALL` without `GIVING`, those of a part of an item, a pointer or an address too, have to be a number. If not, the run ends with error 163. Not yet: Java refuses a program which gives back an object reference, as that has no bytes there.
  - The item after `GIVING` is the one which its subscripts name before the `CALL`, whatever the program does to them: ANSI X3.23-1985, 4.3.8, page IV-18 ([evidence](../../evidence/README.md#subscript-of-returning)). `run`, compiled programs and Java do the same. If the program sets the address of an item of the `LINKAGE SECTION`, the value goes to where the item is after the `CALL`. If the program has `RETURNING` in its header, the item is the storage of the header's item from the `CALL` on (HRLHLHDPF602): the value goes to where it was at the `CALL`, and without an address the run ends there. Java refuses programs which pass `ADDRESS OF` such an item, not yet.
  - The item after `GIVING` or `RETURNING` can be a part of an item, as `T(2:4)`: reference modification is allowed wherever an alphanumeric item is (HRLHLHCLANU045F005). Only the part is set, and where it starts counts before the `CALL`. The part needs the size of what is given back. Where an item or an expression tells its length, that counts before the `CALL` too: with another size, or beyond the end of the item, the run ends there, before the program. After `RETURNING` of `INVOKE` a part is the same (HRLHLHPDF90D), also for the methods of the class library, which can give less than the part has. For `INVOKE` the item is found once, before a class is initialized and before the class library asks a method such as "hash". IBM allows a part neither for `CALL` nor for `INVOKE` (Enterprise COBOL 6.4 Language Reference, pp. 323 and 364), and cobc 3.2 does not for `CALL`.
  - An alphanumeric item after `GIVING` can be shorter than the area: it gets an alphanumeric item of its size, or the first bytes of an integer (HRLHLHPDF907, HRLHLHEXAM03). Another size ends the run when the program comes back. A `CALL` without `GIVING` of a program which gives back a shorter item ends the run at every level, as no page tells whether `RETURN-CODE` gets its number or its characters ([UCA050](../../unspecified-behaviour.md#registered-points)).
- The item of `RETURNING` in the header of a program or method is the storage of the item after `RETURNING` of the `CALL` or `INVOKE`: "the storage for the returning item is allocated in the activating source unit" (HRLHLHDPF602; HRLHLHPDF307 in older versions; [evidence](../../evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)). This is so for numbers and other items, in all versions:
  - The called program finds the value which the item had, also in a second call and in a recursive one. If it does not set the item, that stays as it is.
  - What it puts there is there at once, also under another name: the same item after `USING`, or data of the object which a method uses.
  - An occurrence of a table is found before the program runs, whatever that does to the subscript.
  - A method which the class library calls has storage of its own for the item, as no `CALL` or `INVOKE` gives one.
  - Compiled programs do the same. Java has one storage where the program can see the item by another name: the same item after `USING BY REFERENCE`, an `EXTERNAL` item, data of an object. Otherwise it copies the item before the call and after it, so what a program reaches through a pointer changes only after the call. Object references of an `INVOKE` are always copied: the same one after `USING` and `RETURNING` is refused, unless the method uses the parameter only before it sets what it returns.
- The item after `GIVING` or `RETURNING` of a `CALL` need not be a number:
  - It gets the bytes of what is given back, and `RETURN-CODE` stays as it was. With `RETURNING` in the header both items have the same description, or one is a group and the other alphanumeric characters of the same size (HRLHLHPDF620S007, HRLHLHPDF620S008). Otherwise the run ends at the `CALL`.
  - A longer item than the system area, 4 bytes, or 8 with addresses of 8 bytes, is refused before the run ([UCA022](../../unspecified-behaviour.md#registered-points)). An item with an `OCCURS DEPENDING ON` has its maximum length (HRLHLHPDF620S007); one in which the table moves what comes after it (`ODOSLIDE`) is refused, as its bytes then have no fixed places.
  - sjz1742952238557 (GUID-DE0AF376), on moving from RM/COBOL, wants a number there except with the convention 1024. It is not followed, as the Language Reference has no such rule ([evidence](../../evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)).
  - Compiled programs do the same. Items of class `NCHAR` are done, and those with `USAGE NATIONAL` refused, as everywhere. Java refuses items of DBCS characters and object references, and descriptions which differ, before the run.
- A `CALL` of a routine of the run-time system gives nothing for an item after `RETURNING` or `GIVING`, so it is refused before the routine does anything ([UCA040](../../unspecified-behaviour.md#registered-points)). "It is an error to specify the GIVING phrase for a called program that does not return a value" (HRLHLHPDF804). `RETURNING OMITTED` names no item and is taken.
  - The routines for unit tests: their pages have the `CALL` without it, and no output parameter (GUID-4F11D926, GUID-E42A30E9, GUID-7412461D, GUID-655B7E7E).
  - DL/I, `CBLTDLI` and `AIBTDLI`: the format for COBOL has none; the status is in the PCB or the AIB (IMS 10 Application Programming Guide, SC18-9698-01, pp. 45-48).
  - SQLLIB of Pro*COBOL: what a function leaves in `RETURN-CODE` is "unpredictable" (Programmer's Guide 10.2, A-2).
  - OpenTP1: the status code is in the first argument, and `RETURN-CODE` is not set (3000-3-D55-A0, p. 39).
  - The MQI: "No parameter is returned as the value of the function" (IBM MQ 9.4 Developing Applications Reference, p. 201).
  - `CALL X"AF"` has `USING` only (HRCLRHCALL6W).
  - With `UCA040=unguaranteed` the item stays as it is, with a warning when the run ends: in `run`, `cobaltite test`, compiled programs and Java. A `CALL` of DL/I, OpenTP1 or the MQI which `calls` of the description answers gives the item what that tells.
- <a id="objects-after-returning"></a>An object which comes back into an object reference of a class, after `RETURNING` of a `CALL` or `INVOKE` of Micro Focus, has to be of that class or of one which inherits from it, as with `SET` (HRLHLHPDF620S008). Else the run ends there. The object is checked where the `CALL` or `INVOKE` put it, also if the program or method changed a subscript of the item. With the call convention 1024 that is the first argument (HHMXCHMIXL19). A reference for a class which is not among the sources, as one of the class library, or with `FACTORY` or `ACTIVE-CLASS` is not checked.
- `CALL ... GIVING ADDRESS OF` sets the address of a record of the `LINKAGE SECTION` to what is in the
  system area, which has to be an address.
- The Java translation gives back and gets all of this through the system area, except an object reference, which it refuses before the run.

### The call convention 1024

With the call convention 1024 of Micro Focus the item of `RETURNING` or `GIVING` of the `CALL` is passed as the first parameter, `BY REFERENCE`, before those of `USING`: "The first parameter is always the RETURNING item for the CALL" (HHMXCHMIXL19 of Enterprise Developer 2.1 to 11.0, rmz1742952253454 of 12.0). `run` and compiled programs do so.

- Which convention counts:
  - the mnemonic name of `CALL-CONVENTION` in the `CALL` (HRLHLHPDF804) or in the `PROCEDURE DIVISION` header (HRLHLHDPF602); the names of a program count for those in it too (HRLHLHPDF205);
  - else that of `DEFAULTCALLS` (HRCDRHCDIR2M), 0 by default; without a value it is the one which the header names.
- What it changes:
  - the called program finds the value which the item had, and what it puts there is there at once;
  - the item of the `CALL` can be of any type (sjz1742952238557) and of any size;
  - `RETURN-CODE` of the caller stays as it is, as with every `GIVING` (HRLHLHPDF804);
  - without `RETURNING` on both sides nothing differs from the standard convention.
- With 1024 the item in the header has to be a number, a pointer or an object reference, unless the source has a prototype of the program, with `EXTERNAL` or with `PROTOTYPE`, whose convention is 1024: then it is of any type. Without one it is refused before the run: "Procedure Division headers that specify a nonnumeric returning or giving data item are not permitted unless there is a prototype that specifies the RM call-convention (1024)" (sjz1742952238557, on programs without `DIALECT"RM"`). A program with `DIALECT"RM"` is refused before it runs, as what else the dialect changes is not all done here. With the standard convention that page is not followed ([why](../../evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)), and the item can be of any class: the Language Reference limits only that of `BY VALUE` items (HRLHLHDPF602) and has rules for groups after `RETURNING` (HRLHLHPDF620S007).
- Of the 16 bits only 0 and 1024 are taken. The other bits, alone or with 1024, are refused where a `CALL`, a header or `DEFAULTCALLS` has them. 1024 is refused before Enterprise Developer and Visual COBOL 2.1.
- The versions:
  - the books of 2.1 to 2.3 tell of bit 10 "when RM(GIVING) is used" (in Japanese); from 2.3 Update 1 on there is no such condition. It is read without the condition for all of them, as nothing else is told of the bit;
  - Object COBOL 4.1 and Server Express 2.0 have bit 10 as reserved (`prenvi`). For Net Express 4.0 to 5.1 and Server Express 4.0 to 5.1 the page was not found: that it is reserved there too is inferred.
- What no page settles is refused: `RETURNING` on one side only (`UCA018`), another convention in the called program (`UCA019`), `RETURNING ADDRESS OF` (`UCA020`) and the run-time system (`UCA021`); see [Registered points](../../unspecified-behaviour.md#registered-points).
- The Java translation refuses 1024: Micro Focus has `DEFAULTCALLS` for native COBOL only (HRCDRHCDIR2M).

### Call prototypes of Micro Focus

A source with call prototypes (`PROGRAM-ID. X IS EXTERNAL.`, HRLHLHPDFX02) runs, is compiled and is translated to Java: the prototypes are not executed (HRLHLHPDF601), and the run starts with the first program which is none. A source with nothing but prototypes is refused by `run`.

A prototype describes the program of its `PROGRAM-ID` and that of each of its `ENTRY` statements (HRLHLHPDF902). It counts for a `CALL` with a literal of that name in the same source, not for a `CALL` of a name in an item or of a pointer (HRLHLHPDF804). With `CASE` the letters of the two names count ([small letters](../../using/program-names.md#small-letters-with-case)).

What the `CALL` takes from the prototype (HRLHLHDPF602):

| The `CALL` has | What is done |
| --- | --- |
| no call convention | that of the prototype |
| an argument without a phrase right before it | `BY REFERENCE` or `BY VALUE` as the parameter, also after an argument with another phrase |
| an integer, `ZERO` or `LENGTH OF` for a binary parameter `BY VALUE` | passed with the size of the parameter (HRLHLHEXAM02, example 4) |
| a binary item `BY VALUE` of another size or usage than the parameter | cut or extended to the parameter, as with `PROTOTYPE"RELAXED"`, the default (HRCDRHCDIR7K, HHCLCHCALL14) |
| a binary item after `RETURNING` of another size or usage than in the prototype | the program gets the value of the item, and what comes back is cut or extended to the item, before the statements of `NOT ON EXCEPTION` (HRCDRHCDIR7K). The item stays where it was at the `CALL`, also if the program changes its subscript (HRLHLHDPF602) |
| an argument for a `DELIMITED` parameter | a copy with x"00" after the last character which is not a space; with `BY SIZE` after the whole copy |

- Of example 9 of HRLHLHEXAM02, which puts x"00" at the end of the item for `DELIMITED` alone, the general rule of HRLHLHDPF602 is followed instead.
- A formal parameter which is omitted is passed on to a `DELIMITED` parameter as omitted (HRLHLHPDF60L, general rule 1c); no copy is made.
- The data flow and the checks of `CALL` use the phrases of the prototype too.

What is checked before anything runs, with a call prototype and with a program prototype: the convention, the phrase, the number of the arguments, their description, `DELIMITED`, and `RETURNING` on both sides or on neither.

- A `CALL` which does not fit is the point `UCA030`, refused by default, with the number of the message of the compiler where it has one (`COBCH1056` to `COBCH1061`, `COBCH1964`). The compiler gives an error of level E and makes code all the same (HHCLCHCALL12), which no page describes.
- `RETURNING` of a group fits a group with the same items in the same order, whatever their names.
- The class of an object reference after `RETURNING` counts, also inside a group, as the item needs the same data definition (HRLHLHDPF602): another class than in the prototype is `UCA030`. Several prototypes of a name which differ in it are `UCA032`, for which no page tells which prototype counts (HRLHLHPDF101 allows several). For arguments the class does not count.
- An alphanumeric argument whose length varies, by a computed reference modification or `OCCURS DEPENDING ON`, counts with the least length it can have: `MSG(1:LEN)` fits `PIC X DELIMITED`. If that is shorter than the parameter, the `CALL` is refused, unless the two are described alike.
- A start or length of a reference modification which is a constant of level 78 is known before the run. That of a DBCS item counts characters of 2 bytes.
- With `ANY` the description is not checked (HHCLCHCALL13); items described by a `TYPEDEF` of the prototype fit it (HHCLCHCALL15).
- `PIC N` is a DBCS item with `NSYMBOL"DBCS"`, the default (HRCDRHCDIR8A), and is compared as `PIC G`: of class alphanumeric, with 2 bytes for each character, as are the literals `N"..."` and `G"..."` (HRLHLHDBCS01S014). With `NSYMBOL"NATIONAL"` it is of class national, which fits only a parameter described in the same way: else it is `UCA034`, or `UCA030` for an alphanumeric parameter.
- What no page settles is `UCA031` to `UCA037`: see [Registered points](../../unspecified-behaviour.md#registered-points).

The directive `PROTOTYPE` (HRCDRHCDIR7K) sets how strict the check is:

| Value | What is done |
| --- | --- |
| `RELAXED`, the default | as above |
| `NORMAL` | a binary item `BY VALUE` or after `RETURNING` of another size or usage than in the prototype does not fit |
| `STRICT` | as `NORMAL`, and the `CALL` takes nothing from the prototype: the phrases and the size of a literal follow the rules without one, and a `CALL` which names no call convention does not fit a call prototype. An argument for a `DELIMITED` parameter is refused, as the page does not tell whether the copy is made |
| `REQUIRED` | a `CALL` with a literal without a call prototype or a program prototype in the source is an error too (COBCH1956), the point `UCA030`; with `INFO` or `WARNING` it is none. `OPTIONAL` is the default |
| `SEVERE` | what does not fit is refused at every level of `--unspecified`, as no program is made. With `INFO`, `WARNING` and `ERROR`, the default, it is `UCA030`; with `INFO` and `WARNING` what does not fit a program prototype runs, and `check` tells it (CAL002). `UCA034` and `UCA035` follow their level with every severity, as no page tells whether they are errors |

`REQUIRED`, `OPTIONAL` and the severity are taken from Visual COBOL and Enterprise Developer 6.0 (level 21) on, as the pages before have the level alone.

**A `CALL` with a literal is checked against the program prototype (`PROGRAM-ID. X IS PROTOTYPE.`, HRLHLHPDFX02) of that name too.** The compiler does so (article 27962 of the Rocket community, Visual COBOL, with its sources and messages). What to do about each message is in [the guide on calls](../../using/calls.md#a-call-beside-a-program-prototype).

- The name is the literal after `AS` in the `PROGRAM-ID`, else its own name (HRLHLHPDFX02). A `CALL` of an item is not checked (HRLHLHPDF804), nor one which reaches a contained program.
- A `CALL` which is never reached is checked too, before anything runs.
- What counts is the `LINKAGE SECTION` and the header, not an `ENTRY` (HRLHLHPDF101). Without a `PROCEDURE DIVISION` nothing is compared.
- A call prototype of the same name decides (HRLHLHPDFX02, format 3); what does not fit the program prototype is then told by `check` and `lint`.
- The `CALL` takes nothing from a program prototype: a page tells that only of a call prototype (HRLHLHDPF602). One which would be another `CALL` with it is `UCA037`, and so is a header with `DELIMITED`, `ANY` or `REPEATED`.
- What cannot be compared before the run, such as `X10(1:N)`, a numeric literal `BY REFERENCE` or `OPTIONAL` in the header, runs, and `check` and `lint` tell it (CAL002).
- At a level below 12, whose books do not have `IS PROTOTYPE`, it is read and checked in the same way; only `--strict` refuses it.

Program prototypes are also used by `CALL name AS X`, `CALL X` and, for a contained or common program, `CALL "name" AS NESTED` (HRLHLHPDF804), from level 12 on:

- `X` is in a program-specifier (`PROGRAM X`) of the `REPOSITORY` paragraph. It stands for the program itself or one around it, a program prototype of the source, or a program before this one in the source (HRLHLHPDF206). `CALL X` calls the program of the literal after `AS` in the `PROGRAM-ID` of the prototype, or else `X`.
- The call convention is that of the header.
- A phrase counts for all the arguments after it. An argument without one is `BY VALUE` as the parameter is, else `BY REFERENCE`, a literal `BY CONTENT`.
- The numbers of arguments and parameters can differ: more arguments are ignored, and a program which refers to a parameter without an argument ends there with a message (HRLHLHPDF620S001, HRLHLHPDF804).
- `BY REFERENCE` an argument needs the same description as the parameter; where one is a group, the other is a group or an alphanumeric item, and the argument is at least as long (HRLHLHPDF620S002, HRLHLHPDF620S004).
- `BY CONTENT` an argument of another description gets into what is described as the parameter, as by `COMPUTE` if that is numeric, else as by `MOVE` (HRLHLHPDF620S005; for `NESTED` lhpdf602 of Server Express 4.0 SP2). What a `MOVE` statement cannot move is refused before the run, as a number for `PIC A`.
- The item after `RETURNING` conforms to that of the header (HRLHLHPDF620S006 to HRLHLHPDF620S008). An object reference follows the rules of `SET` (HRLHLHPDFC03): it is universal, or of the class of the header or a superclass. If the source does not have the classes, the object is checked when it comes back, as after [every `RETURNING`](#objects-after-returning).
- What does not conform is an error at every level of `--unspecified`.

Not supported yet:

- of `CALL ... AS`: the external repository, a header with `OPTIONAL`, `REPEATED` or `DELIMITED`, parameters with `ANY LENGTH` or `OCCURS DEPENDING ON`, a pointer or an object reference `BY CONTENT` of another description, `BY VALUE` an item of another description or a literal for anything but a binary integer, national or DBCS characters which are not described alike, and an object reference after `RETURNING` with `ACTIVE-CLASS`, for an interface other than that of the header, or with `FACTORY` for a class whose superclasses the source does not tell: refused before the run;
- `RETURNING` of a binary item of another size or usage than that of the prototype with the call convention 1024, if one of the two is larger than an address, or if a pointer tells where the item is: refused before the run;
- an argument whose description is not known before the run or which may be shorter than the parameter, `OPTIONAL` and `CONSTANT` in a prototype, a binary item or parameter `BY VALUE` larger than an address, and a parameter which is both `BY VALUE` and `DELIMITED`: refused before the run;
- `DELIMITED` with `CHARSET"EBCDIC"`;
- in Java, the copies of `DELIMITED`, of binary items of another size, `BY VALUE` and after `RETURNING`, and of arguments `BY CONTENT` of `CALL ... AS` which are described otherwise than the parameter, and a `CALL` with fewer arguments whose program uses a parameter without an argument where the translation has no check ([translation to Java](../../translation/java.md#programs-and-calls)).

What to change or set when a `CALL` is refused: [the user guide](../../using/calls.md).

Tests: `crates/cobaltite-interp/tests/micro_focus_prototypes.rs`, `crates/cobaltite-semantics/tests/prototypes.rs`, `crates/cobaltite-interp/tests/micro_focus_conventions.rs` (1024), `crates/cobaltite-interp/tests/micro_focus_dbcs.rs` (`PIC N`), `call_prototypes_hrlhlhdpf602_hrlhlhpdf804_uca030` and `call_as_hrlhlhpdf804_hrlhlhpdfx02_hrlhlhpdf620s001_hrlhlhpdf620s005` (Java), `call-prototypes-mf.cbl`, `call-prototypes-as-mf.cbl`, `call-prototypes-missing-mf.cbl` and `call-prototypes-dbcs-mf.cbl` (compiled). The search is in [evidence](../../evidence/README.md#mf-prototypes).

### `RETURN-CODE` and omitted parameters

With `RETURNING`, `RETURN-CODE` is not changed by the `CALL`. For IBM what the other program returns is `LOW-VALUES` until
that sets it, as the manual leaves it undefined; for Micro Focus it is what the item of the `CALL` has ([above](#by-value-and-returning)). Using a parameter which is `OMITTED` is an error, and
`SIZE` and `UNSIGNED` in a `CALL` are not supported. The condition `IF X IS OMITTED` is refused by the rules of IBM
([below](#the-omitted-argument-condition)).

A run-time error ends a Micro Focus program with the status 255 on UNIX and 32 on Windows, whatever `RETURN-CODE` has (emrunt, 4.2.6 "Return-code Values", Server Express 2.0 and 4.0 SP2; old KB 14751 of the Rocket community names only 255). What Cobaltite does not do, and errors of the other dialects, of which no page gives a number, end with 3 ([what changed](../../using/status.md#a-run-time-error-ends-with-255)).

For Micro Focus each contained program has a `RETURN-CODE` of its own (HRLHLHCLANU020), for IBM and GnuCOBOL the program around it and those in it share one ([who is affected](../../using/directive-results.md#return-code-of-a-contained-program)).

A parameter with two arguments, by the headers of programs and functions ([what to do](../../using/calls.md#a-parameter-with-two-arguments)):

- Micro Focus: a name more than once after `USING`, or two items with the same storage (one redefines the other, or both are records of one record area), is allowed (HRLHLHDPF602). Where the `CALL` or the reference to a function gives both the same storage the program runs. Two storages are refused by [`UCA066` and `UCA067`](../../unspecified-behaviour.md#registered-points), as no page tells which one counts; for a function the reference is refused before the run, also between a parameter and the returning item.
- IBM: the last value passed counts, and each name has its own argument (Enterprise COBOL 6.4 Language Reference, p. 261).
- GnuCOBOL: both are refused, as by cobc 3.2. The other dialects: refused.
- Micro Focus: not more than 62 names after `USING` (HRLHLHDPF602, HRLHLHPDF902).
- IBM and Micro Focus: `SET ADDRESS OF` an item which the one parameter redefines moves both (Enterprise COBOL 6.4 Language Reference, pp. 225 and 264; HRLHLHPDF40K, HRLHLHPDFC03). So does `SET ADDRESS OF` an item which redefines the parameter ([guide](../../using/calls.md#setting-the-address-of-a-redefining-item)). An address beside several parameters with one storage, or beside one with `STICKY-LINKAGE`, is the point [`UCA078`](../../using/calls.md#address-beside-redefined-parameters).

`CALL PROGRAM` is refused in every dialect ([why](../../using/calls.md#the-word-program-after-call)).

Tests: `apps/cobaltite-cli/tests/call_cases.txt`, calls-900 to calls-954, calls-1020 to calls-1023 and calls-1040 to calls-1055, calls-1059 to calls-1061, calls-1114 to calls-1179 and calls-1250 to calls-1275, and `address_cases.txt` beside it.

### The omitted-argument condition

`data-name-1 IS [NOT] OMITTED` is executed by the rules of Micro Focus and GnuCOBOL, and refused by those of other dialects. It is true when the `CALL` gave `OMITTED`, left out the trailing argument, or passed on, whole, a parameter of its own for which it is true.

- Micro Focus: HRLHLHPDF60L, the same as ISO/IEC FCD 1989:2001 8.8.4.1.7. data-name-1 has to be a formal parameter of the program (syntax rule 1); any other item is refused before the program runs.
- Micro Focus, passing on: general rule 1c names no way of passing. So a whole parameter passed on `BY REFERENCE`, `BY CONTENT` or `BY VALUE` while it is omitted is omitted in the program that is called. The copy is not made then.
- Micro Focus, `SET ADDRESS`: no page tells what the program that is called gets when an omitted parameter, given an address by `SET ADDRESS`, is passed on; that `CALL` is refused.
- Micro Focus, versions: the condition came with Net Express 4.0 and Server Express 4.0 (level 12). Their Language Reference lists it among the simple conditions (lrpdf6); that of Net Express 3.0 and 3.1, Server Express 1.0 to 2.2 SP1 and Object COBOL 4.1 lists only the relation, class, condition-name, switch-status and sign conditions. Below level 12 it is refused before the program runs.
- GnuCOBOL: no manual of 3.2 has it. The OpenCOBOL 1.1 Programmers Guide (2009) has it as a class condition whose item "must be a LINKAGE SECTION item defined on the USING clause" (6.1.4.2.2, note 6, p. 6-6). cobc 3.2 also takes any other item, which is refused here, as the guide does not allow it.
- GnuCOBOL, what no document tells: two points of the [unspecified-behaviour policy](../../unspecified-behaviour.md#registered-points), refused by default, followed by `measured` as cobc 3.2 does (measured with `-std=default` and `mf`).
  - `UCA001`: a parameter passed on whole `BY REFERENCE` while it is omitted. Refused where the `CALL` passes it.
  - `UCA002`: a null address as the argument (`NULL`, or a `BASED` item without an address), and a parameter whose address `SET ADDRESS` changed. Refused where `IS OMITTED` is evaluated. With `measured` the condition follows the address the parameter has now, as in cobc 3.2: false once an omitted parameter was given an address, true once one was set to `NULL`. Passed on, the parameter goes with that address.
  - A copy `BY CONTENT` of an omitted parameter stops cobc 3.2 with a signal; here the `CALL` ends with an error, as the copy uses storage the parameter does not have.
- After a `CALL` of an `ENTRY` with `USING` it tells of the arguments of that `CALL` (HRLHLHPDF902). A parameter which the `ENTRY` does not name is omitted.
- Refused before the program runs: in a program for CICS, which CICS gives DFHEIBLK and DFHCOMMAREA.
- Refused where it is evaluated: in the main program, which no `CALL` activated; cobc 3.2 makes no executable program of one with `USING`.
- Other dialects: an omitted parameter is not passed on, also not as the record of `ADDRESS OF` it; the `CALL` ends with an error.
- Java and compiled programs refuse the condition, with its page.
- Passing on: compiled programs do what `run` does: with Micro Focus they pass the parameter on as omitted, and with GnuCOBOL they refuse `UCA001` where the `CALL` passes it; with `UCA001` accepted, compiling is refused for every `CALL` that passes a GnuCOBOL parameter on whole `BY REFERENCE`, also one that is never omitted, as compiled programs cannot give its warning. After `SET ADDRESS` they pass on the address the parameter has now, and with Micro Focus refuse an omitted parameter that was given an address, as `run` does. Java refuses, before anything runs, a `CALL` or `INVOKE` that passes on a parameter which can be omitted there: one of the first program, and one whose `ADDRESS OF` is used. Other parameters that a program or method uses are given by every `CALL` and `INVOKE` that Java translates.
- Tests of passing on: `omitted_parameter_passed_on_as_run_does_hrlhlhpdf60l_uca001` and `set_address_of_omitted_parameter_passed_on_as_run_does_hrlhlhpdf60l` (cobaltite-cli, `tests/compile.rs`); `omitted_parameter_and_set_address_hrlhlhpdf60l_uca002` (cobaltite-interp, `tests/programs.rs`); `omitted_parameter_passed_on_is_not_translated_hrlhlhpdf60l` (cobaltite-java, `tests/micro_focus.rs`).
- Tests: `omitted_argument_condition_hrlhlhpdf60l`, `omitted_argument_condition_of_gnucobol_uca001_uca002`, `omitted_parameter_is_not_passed_on_by_ibm_rules_hrlhlhpdf60l`, `omitted_argument_condition_refused_hrlhlhpdf60l` and `conditions_refused_where_read_appendix_b_p64_hrlhlhpdf60l` (cobaltite-interp, `tests/programs.rs`); `micro_focus_instance_of_hrlhlhpdf60m` (a method, `tests/objects.rs`); `omitted_argument_condition_is_not_translated_hrlhlhpdf60l` (cobaltite-java, `tests/micro_focus.rs`); `omitted_and_instance_of_are_not_supported_hrlhlhpdf60l_hrlhlhpdf60m` (cobaltite-cli, `tests/compile.rs`).

`SORT` always keeps the order of records and of occurrences which have the same
keys. cobc 3.2 does not do so for tables, even with `DUPLICATES`. If two `SORT`s of a program use
the same work file, and only the second one has a `COLLATING SEQUENCE`, cobc uses that for both.

A literal which goes on on the next line has all spaces up to column 72, also if the file does not
have them because an editor has removed them. In the format VARIABLE it is column 250, as with cobc 3.2; text after it is no program text, which GC ignores and the other dialects refuse ([input.md](../../using/input/README.md#the-encoding-of-the-source)).
`REPLACING` and `REPLACE` find the words of debugging lines as if the `D` were not there, by the manual of
IBM, and for all other dialects but GnuCOBOL: for cobc 3.2 these lines are comments. `run`, compiled programs
and Java execute them if the program, or one around it, is `WITH DEBUGGING MODE`, and `check`, lint, the editor and `analyze` read
them so too. The clause ends with the program which has it (HRLHLHPDF203); with cobc it is also for all
programs which come after it in the file (and with RM/COBOL, not yet by its manual), and for Hitachi it is only a note
([debugging lines](../../using/other-results.md#debugging-lines)).
In the text which `REPLACING` and `REPLACE` compare, a hyphen is no separator, by the standard (4.2.1, Separators) and the
Language Reference of Micro Focus: `==AB1234==` does not match in `AB1234-NAME`. Parentheses and colons are separators,
so pseudo-text such as `==(TAG)==` matches in `(TAG)-WEEK`, as in the example of Micro Focus for partial words.
IBM says the same: "parenthesis can also be used as delimiters, as in (TAG)" (Enterprise COBOL 6.4 Language Reference,
SC27-8713-03, pp. 693-694), so `(TAG)-ERR-NO` with `REPLACING ==(TAG)== BY ==X==` is `X-ERR-NO` under the IBM dialect
(test `ibm_replaces_parts_of_words_in_parentheses_lr_6_4_p_694`).
Library text can have a placeholder in colons, as `:TAG:` in `:TAG:-NAME`, for partial word replacement
(HRLHLHCOMP02 of Visual COBOL 11.0, "The COPY Statement"). REPLACING compares it as three text-words. Where nothing has
filled it in, the parser reads it and the rest of the name as one name, also that of a
paragraph (`:TAG:-SQL-ERROR-00.`), and where it stands alone (`:CLAUSES:`) it is taken as text which
REPLACING puts there (tests `placeholder_paragraph_names` and `issue_66_and_54_replacing` in
crates/cobaltite-parser/tests/issues.rs).

<a id="text-words-of-replacing-and-replace"></a>
In every dialect `_` is a letter of the text-word which it is in, and a colon is a text-word of its own.

| Text | Now | Another result until now | Source |
| --- | --- | --- | --- |
| `W_A` or `A_W` with `==W== BY ==V==` | Not replaced | `V_A`, `A_V` | GnuCOBOL: cobc 3.2, measured. IBM: a word can have `_`, but not first (Enterprise COBOL 6.5 Language Reference, chapter 3, p. 11). Micro Focus: HRLHLHCLANU005 |
| `W#A` with `==W== BY ==V==` | `V#A`; for Micro Focus not replaced, as `#` belongs to its names | `V#A` for all | cobc 3.2, measured; tzq1742952433174 |
| `:TAG:` with `==:TAG== BY ==X==` | `X:` | Not replaced | cobc 3.2, measured. IBM: "The colons serve as separators and make TAG a stand-alone operand" (6.5, p. 709). Micro Focus: HRLHLHCLANU904 |
| `:TAG:` with `==:== BY ==X==` | `XTAGX` | `:TAGX` | The same |
| `LEADING ==:TAG:==`, `TRAILING ==A B==`: more than one text-word as a part of a word | Refused for GnuCOBOL, IBM and Micro Focus; taken for the other dialects, as RM/COBOL | It was taken | cobc 3.2: a syntax error. IBM: "partial-word-1 consists of one text word" (6.5, pp. 707 and 717). Micro Focus: HRLHLHCOMP02, HRLHLHCOMP03 |

- **To get the old result** write the whole name, as `==W_A== BY ==V_A==`, or `LEADING ==W== BY ==V==`. For `:TAG:` write `==:TAG:==` without `LEADING`.
- **RM/COBOL:** its Language Reference has no `_` in words; here the words are the same as for the others.
- Tests: `text_words_of_gnucobol_and_ibm_measured` and `parts_of_words_with_colons_of_rm` in apps/cobaltite-cli/tests/conditions.rs, and the rows of [the table of cases](../../../design/cases/copy-replace.tsv).

A hyphen right before a parenthesis is the minus sign once `COPY REPLACING` and `REPLACE` are done: `X(A-(B + 1):1)`, `COMPUTE C = A-(B)-D`, `:A-(B)` and `:A-:B:C` in EXEC SQL, and `LENGTH(A-(B))` in EXEC CICS.
- A word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68); cobc 3.2 subtracts there too.
- The words which `REPLACING` and `REPLACE` compare keep the hyphen, as with cobc 3.2: `==WS-==` matches in `WS-(TAG)-X`, and `==A==` does not match in `A-(B)`.
- `A-(TAG)-D` is one word where the placeholder has still to be filled in: in a copybook which is read by itself, and in a program with the statement `REPLACE` which is read without `--preprocess`. Elsewhere it is an error, whose message names [the placeholder](../../using/input/README.md#placeholders).
- Tests of these two: `replacing_compares_words_with_their_last_hyphen_hrlhlhcomp02` (crates/cobaltite-parser) and `a_placeholder_which_nothing_filled_in_hrlhlhcomp02` (crates/cobaltite-interp).
- Tests: `a_hyphen_before_a_parenthesis_is_the_minus_sign_8_3_1_1` (run and Java), `a_placeholder_in_parentheses_or_a_difference_hrlhlhcomp02` in crates/cobaltite-parser/tests/issues.rs, `a_difference_with_a_parenthesis_8_3_1_1` and `a_difference_with_an_indicator_4_19` (SQL, run and Java), `a_difference_with_a_parenthesis_in_an_option_8_3_1_1` (CICS).

`REPLACING` and `REPLACE` match text character for character, and two codes of one character are two characters.
- Example: ≒ at X'8790' (NEC row 13) and at X'81E0' (JIS X 0208) of Shift_JIS, or 纊 at X'ED40' and X'FA5C'. Decoding gives one character of Unicode for each pair, so the reader keeps the code of each such character, and pseudo-text, words and literals with it in one code do not match library text with the other, also with `LEADING` and `TRAILING`.
- Micro Focus: COPY (HRLHLHCOMP02) and REPLACE (HRLHLHCOMP03) match "if, and only if, ... equal, character for character"; two representations of a character are not taken as equivalent (HRLHLHDBCS01S007). IBM Enterprise COBOL 6.4 Language Reference p.702 says the same. The search is in [evidence.md](../../evidence/micro-focus.md#two-code-characters).
- Text which is not read from a file (an editor) has only the character of Unicode, and files read in different encodings have codes which cannot be compared: there the text decides.
- Tests: crates/cobaltite-parser/tests/two_codes.rs.

User-defined names and comparisons of literals tell the two codes apart too.
- Names: data-names, condition-names, file names, paragraph and section names which differ only in the code of such a character are two names; a reference finds the definition written in its codes, and a qualifier (`OF`, `IN`) the group, file or section written in its codes. One whose codes no definition has is not defined, and the message says that a name of the same characters is, in other codes (HRLHLHDBCS01S007).
- Literals keep the code of the source, so relation conditions, `88 VALUE ... THRU`, and `EVALUATE` compare the bytes: DBCS literals `G"..."` by the binary value of their codes (HRLHLHDBCS0ZU902), alphanumeric ones by the native collating sequence (HRLHLHPDF60C). A DBCS literal with such a character is a DBCS literal in either code.
- National literals with such a character are refused: the table which converts them is not named (HRLHLHCLANU014F003; test `national_literals_with_two_code_characters_refused_hrlhlhclanu014f003`).
- Tests: crates/cobaltite-interp/tests/two_code_comparisons.rs.

Sections with `USE FOR DEBUGGING` are only performed with `--debugging`, as with `COB_SET_DEBUG=1` for
GnuCOBOL and the run-time option `DEBUG` for IBM. `cobaltite java` leaves them out, as there is no such switch for Java. What `DEBUG-ITEM` has is the rule `debug-item`. The
manual of IBM does not say how `DEBUG-LINE` has the line, nor how long `DEBUG-CONTENTS` is. We put the
line there with zeros in front, and 30 characters are in `DEBUG-CONTENTS`. In these cases we do not do what
cobc 3.2 does, as it must be a mistake:

- `LENGTH OF DEBUG-ITEM` is always 86 with cobc, also if `DEBUG-CONTENTS` is longer for an item.
- `DEBUG-SUB-1` to `DEBUG-SUB-3` and the qualifiers in `DEBUG-NAME` are there for the items in `PERFORM` as
  well. cobc leaves them out, or has subscripts of an earlier statement. Where there are none, they
  are spaces, which `DISPLAY` shows as such.
- If a section performs a paragraph outside of the sections for debugging, `DEBUG-LINE` is still the line
  of the statement itself the next time. With cobc it is one in that paragraph.
- `ON SIZE ERROR` and other phrases go by the statement itself. With cobc an error in the section for debugging
  counts for them.
- The statements in an `INVALID KEY` phrase of `WRITE` and `DELETE` count as everywhere else.

`DEBUG-SUB-1` and `DEBUG-CONTENTS` are taken after the statement. Those of `INITIALIZE` are of the occurrence which it has set, also where it changes the subscript: with 3 in `K`, `INITIALIZE K E(K) REPLACING NUMERIC BY 2` gives `+0003` and `2` for `E` (HRLHLHDEBU0A; X3.23-1985, XV-8, rule 14); with GnuCOBOL they are those of the new subscript, as with cobc 3.2. Not yet so for `ALL REFERENCES OF` an item of which the `INITIALIZE` sets nothing, as an alphanumeric `CX(K)` in `INITIALIZE K CX(K) REPLACING NUMERIC BY 2`: it gets those of the new subscript, as nothing else needs the one of before. If another statement changes its own subscript so that this is
not in the table any more, as `MOVE T (I) TO I` can, this ends the program with an error.

Characters are in ASCII, also for IBM. So the order without a `COLLATING SEQUENCE` is that of ASCII,
and numbers in an `ALPHABET` clause are those of ASCII characters.

National items (`USAGE NATIONAL`, `N"…"`, `NX"…"`, `GROUP-USAGE NATIONAL`) are executed only by the rules
of IBM, in UTF-16 with the first byte first, as its manuals say. Other characters are taken for UTF-8 when they are
converted to national ones, and become UTF-8 again: ASCII and literals of a source in UTF-8 are that already.
So one character can take several bytes of an alphanumeric item, where an EBCDIC code page has one.

- Text which is not valid UTF-8, and half of a surrogate pair, ends the program with an error, or is refused if it is
  a literal. On the mainframe there are substitution characters, which depend on the code page.
- `NATIONAL-OF` and `DISPLAY-OF` have as second argument only 1208, which is UTF-8.
- `DISPLAY` writes national characters as they are, in UTF-16. Only `UPON CONSOLE` converts them, as in the
  manuals. `ACCEPT` does so `FROM CONSOLE`, and is refused from other devices.
- Without `NSYMBOL` in the source, `PIC N` without a `USAGE` is national for IBM, which has `NSYMBOL(NATIONAL)` as
  its default. For Micro Focus it is DBCS, as `NSYMBOL"DBCS"` is the default there (Visual COBOL 8.0, HRCDRHCDIR8A),
  and so are `N"…"` literals.
- `HIGH-VALUE` is `NX"FFFF"`. It and `LOW-VALUE` are refused with national characters in a program with a
  `PROGRAM COLLATING SEQUENCE`. That has no effect on comparing national characters.

Refused are `ORD`, `SUBSTITUTE`, `CONCATENATE`, `STORED-CHAR-LENGTH`, `HEX-TO-CHAR` and `BIT-TO-CHAR` with national characters, national items in `LINE SEQUENTIAL` files and in reports,
and `STRING`, `UNSTRING` and `INSPECT` with national numbers which have a sign. Of items with
`USAGE DISPLAY-1` the code page is not known. So they can only be moved to others which are not longer, compared if
they have the same length, and used in groups, files and `CALL`; `VALUE`, `DISPLAY`, spaces and literals such as
`G"…"` are refused. Items with `PIC U` are refused too.

For GnuCOBOL all of these are refused: cobc 3.2 warns that its national items are not finished, and puts
characters of one byte into them in a `MOVE` from other items, but of two bytes from `N"…"`.

### National and DBCS items of other dialects

The manuals of NetCOBOL and COBOL2002 tell which encoding national items take: a compiler option chooses Shift_JIS or UTF-16 (UTF-32 for NetCOBOL), so a program does not tell it by itself. Cobaltite executes none of these national items: `cobaltite run` refuses the programs of NetCOBOL as a whole (`FUJITSU-run.toml`), COBOL2002 programs execute by its rules but their national items are still refused at the item (`-UniObjGen`), and ACUCOBOL-GT, RM/COBOL and the standard of 1985 have no national items. The search is in [evidence.md](../../evidence/README.md#national-items-of-other-dialects).

Where a program gets as far as its national or DBCS items — for COBOL2002 with its rules, and for the others where a rule file fills in the rules for executing programs — the refusal says which rule of the dialect is missing (`crates/cobaltite-ir/src/national.rs`, tests in `crates/cobaltite-interp/tests/national.rs`):

- NetCOBOL: the clause `ENCODING` or the option `ENCODE`, and the platform of its default; the rules of Cobaltite have neither.
- COBOL2002: the option `-UniObjGen` (and `-UniEndian`); without it only an example tells the national space.
- ILE COBOL (syntax `ILE`): the options `NTLCCSID`, `NATIONAL` and `NTLPADCHAR`; Cobaltite has no rules of ILE COBOL.
- ACUCOBOL-GT (syntax `ACU`), RM/COBOL 12 and the standard of 1985: they have no national or DBCS items, with the pages below. The standards of 2002 on leave the encoding to the implementor.

NetCOBOL (Fujitsu):

- `PIC N` is a national item of `USAGE DISPLAY` only; there is no `USAGE NATIONAL` (Language Reference 12.2, 5.4.9, p. 167). Literals are `N"…"`, `NC"…"` and `NX"…"` (1.2.3.4, pp. 13–14).
- The clause `ENCODING` gives an item SJIS (2 bytes a character), UTF16 (2) or UTF32 (4), little- or big-endian (5.4.4, pp. 159–160; ALPHABET, 4.2.3.4, p. 96).
- Without it the compiler option `ENCODE` decides. Its default is ENCODE(SJIS,SJIS) on Windows, so national items are Shift_JIS (User's Guide V13.0 Windows, 6.2.3, p. 67), and ENCODE(UTF8,UTF16,LE) on Linux(64), so they are UTF-16LE (User's Guide V12.2 Linux(64), 6.2.3, p. 60). The byte order follows the system unless the option names it (A.3.14, p. 690); before V11 the option RCS chose (A.3.42, p. 704).
- The national space is NX"8140" in Shift_JIS, NX"3000" or NX"00003000" in Unicode, NX"A1A1" in EUC and NX"4040" in EBCDIC-JEF (User's Guide V13.0, M.4.1, p. 958). With NSPCOMP(ASP) it compares equal to two single-byte spaces, four for UTF-32 (A.3.36, p. 701).
- Items of two encodings are neither compared nor moved; `MOVE CONV` converts (User's Guide V13.0, 6.3.1 and 6.3.2, pp. 71–72; Language Reference 12.2, 6.3.4, p. 259).

COBOL2002 (Hitachi):

- `PIC N` is a Japanese item (日本語項目) of implicit `USAGE NATIONAL`, 2 bytes a character (言語 拡張仕様編 04-70, 1.6.4 and 1.6.5, pp. 42–44).
- Shift_JIS by default. With the compiler option `-UniObjGen` it is UTF-16, big-endian on AIX and little-endian on Linux unless `-UniEndian` says otherwise (1.2, p. 30; 使用の手引 手引編 3021-3-602-50, 27.1.1 and table 27-2, pp. 621–627). Linux needs `-UniObjGen`; at run time `CBLLANG=UNICODE` and `CBLUNIENDIAN` must agree with it (table 27-3, p. 629).
- With `-UniObjGen` the national `SPACE` is U+3000 and `ZERO` U+FF10 (1.2.1 and table 1-1, pp. 30–33).
- ◐ Without it, only an example tells the space: in 24.3.5 (pp. 467–468) `PIC N(2) VALUE SPACE` holds four X'20', and moves and comparisons pad with X'20'; with `-JPN,V3JPNSpace` all three take X'8140'. No page gives the encoding of `PIC N` in the EUC environment of AIX (25.5.1 names only functions).

The others:

- ILE COBOL (IBM i 7.3), which has no rules of its own in Cobaltite: `USAGE NATIONAL` is UCS-2, CCSID 13488 unless `NTLCCSID` names another such as 1200 (Language Reference, pp. 7–8 and 10–11). `PIC N` is DBCS (`DISPLAY-1`) unless the PROCESS option `NATIONAL` is given, and `N"…"` is national only with `NATIONALPICNLIT` (pp. 11 and 34). `SPACE` is NX"0020", but comparisons pad with NX"3000" by default, which `NTLPADCHAR` changes (pp. 34 and 240).
- ACUCOBOL-GT 8.1.3: no national items. A PICTURE gives one of five categories, none national (Reference Manual, p. 5-52); `NATIONAL` and `NATIONAL-EDITED` are only reserved words (Appendices, pp. B-10–B-11). Double-byte characters are in alphanumeric items; CODE_SYSTEM tells `ACCEPT` and `DISPLAY` their code system (SJC, EUC, BIG5, KSC, GB, DBC; p. H-44), and `LC_ALL` the locale on Windows (p. H-107). extend 10.1 adds COBOL_CHARACTER_SET (OEM, ANSI, UTF-8 or a code page) for all data of a program (release notes, ECN-4363).
- RM/COBOL 12: no national items: five categories (Language Reference, p. 124) and no `USAGE NATIONAL` (p. 140). DBCS characters exist only on the terminal under UNIX, by `TERM-ATTR DBCS-CHARACTERS`, with no lead bytes by default (User's Guide, p. 374).
- ISO 2002 and 2014: the national coded character set and its encoding are the implementor's; every character has the same number of bytes, not fewer than an alphanumeric one (FCD 1989:2001 and CD 1.2 of 2009, 8.1.1). A program of the standard alone has no encoding for national items.

`PIC U` and the code page of DBCS items of IBM:

- `PIC U` is in Enterprise COBOL 6.4 and in Micro Focus from Visual COBOL and Enterprise Developer 6.0 on (see [Micro Focus](national-dbcs.md#utf-8-items-of-micro-focus)) among the manuals in `reference/`. For IBM it is always UTF-8, CCSID 1208, whatever CODEPAGE says (Language Reference 6.4, pp. 7–8; Programming Guide 6.4, p. 353). None of the dialects above has it.
- `PIC U` items and `U"…"` literals of IBM are refused with these pages: the runtime has none of the three forms, `PIC U(n)` with 4 bytes a character padded with UTF-8 blanks (p. 176), `BYTE-LENGTH` (p. 207) and `DYNAMIC LENGTH` (p. 195), nor their moves, comparisons and functions. Dialects other than IBM and Micro Focus refuse them as items which only those two have.
- DBCS items (`USAGE DISPLAY-1`) of IBM are in the DBCS part of the CODEPAGE CCSID, which has to be one of the mixed EBCDIC code pages of table 47: 930, 939, 1390, 1399, 5026, 5035, 933, 1364, 935, 1388 or 937. The default, 1140, has no DBCS part (Programming Guide 6.4, pp. 353–354). As Cobaltite runs IBM programs in ASCII, the refusals of DBCS items above stay.

- [National and DBCS items of Micro Focus](national-dbcs.md)

## Numbers whose characters are not digits

Where a numeric item of `USAGE DISPLAY` has characters which are not digits and a statement reads it as a number
(arithmetic, comparisons, a `MOVE` to a number of another usage, subscripts, keys of `SORT`), the rule
`run.invalid-zoned` decides what happens. It covers the digits, the character which has the sign in it, and a sign of
its own:

- GnuCOBOL, `"low-four-bits"`, measured with cobc 3.2 for all values of `-std` (`PROBE62`): each digit is the last four
  bits of its character, also 10 to 15, and there is no error. `'AB1'` is 121, `' 1 '` is 10, `'1:2'` is 202, and `'-12'`
  in `PIC 999` is 1312. The character with the sign in it is negative if its zone is that of the negative ones, X'7_':
  `'12}'` in `PIC S999` is -133. A sign of its own is negative only if it is `-`, so `'*012'` is 12.
- IBM and the COBOL 85 standard, `"error"`, with `open` as evidence: such data gives undefined results. See
  VI-70 and XVII-96 of the standard, and "Checking for incompatible data" in the Programming Guide of Enterprise
  COBOL 6.4, page 53, where with the default `NOINVDATA` the result even depends on `OPTIMIZE` (page 377). The program
  ends with an error which names the item and its bytes. A digit has to be `0` to `9`, the character with the sign
  one of those of the item, and a sign of its own `+` or `-`. `INVDATA` and `NUMCHECK` are not followed.
- Micro Focus, `"error-163"`, from its manuals: intermediate code ends with run-time error 163 by default, as the
  run-time switch `F`, which is on by default, checks it (HRRTRHRTSW0E of Visual COBOL 8.0 and 11.0; COBRT163, "Illegal
  character in numeric field"). Native code without `CHECKNUM`, the default, takes the data to be valid, and its
  results are undefined ("Incompatible Data", HRLHLHDPF60RU033; old knowledge-base articles 3791 and 2343), so
  `cobaltite run` does what intermediate code does. The same characters are wrong as for IBM, and the error names the
  item and its bytes, followed by `(error 163, COBRT163: the characters of a numeric item do not agree with its
  picture)`. Spaces are not zeros either, as `SPZERO` is not a default (HRCDRHCDIR64). `CHECKNUM` and the switch `-F`
  are not followed. `SPZERO` in the source is followed, see "SPZERO" below.

What is online leaves IBM open too, and for Micro Focus it gave the pages above (the pages are
in `reference/`, see its README):

- IBM: the page of `ZONEDATA` for Enterprise COBOL 6.4 on ibm.com/docs: with the default `PFD` all data is taken to
  be valid, and only `MIG` and `INVDATA(FORCENUMCMP)` leave out the zone, in comparisons. On IBM Support the technote
  531373 (results with invalid data are not guaranteed, also from one `OPT` level to another) and APAR PH37328
  (`NOINVDATA`: the program does not process invalid data). `PACK` in the z/Architecture Principles of Operation,
  SA22-7832-13, leaves out zones, but the compiler need not use it.
- Micro Focus: the run-time switch `F` (HRRTRHRTSW0E of Visual COBOL 8.0 and 11.0 on amc.rocketsoftware.co.jp)
  checks only intermediate code and code generated with `CHECKNUM`, and otherwise the results are not valid. The old
  knowledge-base articles 3791 and 2343, now on community.rocketsoftware.com: native code without `CHECKNUM` takes the
  data to be valid, and the results are undefined. Only intermediate code gives error 163 by default (COBRT163, in the
  help of Reuze Developer 6.0 on microfocus.com).
- Not found: the pages of Visual COBOL on microfocus.com/documentation answer 403 or 444; the Wayback Machine has no
  copy of HRRTRHRTSW0E or HHPFCHPERF0E, and HHPFCHPERF0E is not on amc.rocketsoftware.co.jp (404).
- The search terms used: search record in [evidence.md](../../evidence/README.md#invalid-zoned-search-terms).

The class condition `NUMERIC` does not depend on this rule. Java reads such numbers in the same way (`Cobol.fromZoned`),
also with error 163 for Micro Focus, and so do compiled programs, also where the code reads the number itself.
A `MOVE` from such an item to another numeric item of `USAGE DISPLAY` has a rule of its own, see the next section.

## MOVE of DISPLAY numbers which are not digits

For GnuCOBOL a `MOVE` from a numeric item of `USAGE DISPLAY` to another one moves the characters, aligned by the
point, also where they are not digits (`run.zoned-moves = "by-characters"`). Micro Focus, IBM and the standard have
`"by-value"`: the number is moved, so such characters end the program by `run.invalid-zoned`.

Measured with cobc 3.2, the same with every value of `-std` (`acu` and `acu-strict` with
`-fno-console-is-crt`):

| Source | Target | Result |
| --- | --- | --- |
| `'12A'` in `PIC 999` | `PIC 9999`, `PIC 99`, `PIC 99V99` | `012A`, `2A`, `2A00` |
| `' 1 '` in `PIC 999` | `PIC 9999`; `PIC 999` | `0010`; ` 1 `, the bytes as they are |
| `'-12'` in `PIC 999` | `PIC S9999 SIGN LEADING SEPARATE` | `+0-12` |
| `'12y'` in `PIC S999` (-129) | `PIC S9999`, with `SIGN LEADING`, with `TRAILING SEPARATE` | `012y`, `p129`, `0129-` |
| `'12:'` in `PIC S999` | `PIC 9999` | `0120`, and the source becomes `120` |
| `'-1A2'` in `PIC S999 SIGN LEADING SEPARATE` | `PIC S9999` | `01Ar` |
| `'-12A'`, `'-12 '`, `'-000'` in the same | `PIC S999` | `12A`, `12p`, `00p` |
| `'1?2'` in `PIC 999`; `'12:'` in `PIC S999` | `PIC 9(4) BINARY` | 252; 130 |
| `'12:'`, `'12 '`, `'1A2'`, `'12y'` in `PIC S999` | `PIC XBXXX` | `1 20 ` (the source becomes `120`), `1 2  `, `1 A2 `, `1 29 ` |
| `'12:'`, `'1A}'` in `PIC S999` | `PIC X(5)`; `X5(2:3)` | `120  `, `1A0  `, and the source changes the same; ` 120 ` |
| `'*1:'` in `PIC S999 SIGN LEADING SEPARATE` | `PIC XBXXX` | `1 :  `, and the source becomes `+1:` |
| `'12:'` in `PIC S999` | a group | `12:  `, the bytes, and the source stays |
| `'45:'` in `ZS(I)`, `PIC S999` | `PIC 9999` | `0450`, and `ZS(I)` becomes `450` |

The rules found from these:

- Of the same description (digits, decimals, sign and its place) the bytes are moved as they are.
- Otherwise each digit of the target gets the character of the source at the same place from the point, and `0`
  where the source has none. A space or X'00' becomes `0`.
- The character of the source with the sign in it is the digit, `p` to `y` the digit and negative, and any other
  `0`. A sign of its own is negative only if it is `-`.
- A sign of its own in the target is `+` or `-`. A negative sign in a digit sets the bit X'40' of its character,
  whatever that is (`A` stays `A`, `?` becomes X'7F'); a positive one leaves it as it is.
- A sign of the source which is not valid is made valid there: `0` in a digit, unless it is a space, and `+` for a
  sign of its own. The targets after it in the same `MOVE` get the changed source.
- Alphanumeric and alphanumeric edited targets get the digits as read above, with a space where the sign is kept, and
  the source is made valid as for a zoned target. A group target gets the bytes as they are.
- A source with a subscript goes to more than one item from a copy (`MOVE ZS(I) TO I A4`): the sign is made valid in the copy, for the
  items after that one, and not in the source; an item which shares bytes with the source gets what was sent.
- Binary and floating-point targets get the number which `run.invalid-zoned` reads.

Refused with the reason, as cobc 3.2 moves the characters by rules which are not followed yet:

- To numeric edited items: spaces stay, and a floating symbol goes after them (`' 1 '` to `$$$9` gives `  1$`).
- To packed items: the last digit depends on `-std` (`'12:'` gives 0120 with `default` and 012: with `ibm`).
- To national and DBCS items: cobc 3.2 says that its `USAGE NATIONAL` is unfinished and moves the characters of one
  byte.
- To an item which shares bytes with the source (by `REDEFINES`), except of the same description or from a copy as above: cobc gives zeros
  or bytes of the source, also with digits (`123` in `PIC S999` to a `PIC 9999` over it gives `0000`, `-123` to a
  `PIC 999` gives `00p`).
- From or to an item with `P` in its picture, which was not measured.

For GnuCOBOL a `MOVE` of characters to a number makes the number which cobc 3.2 makes: digits with one sign before them and one decimal point, and spaces, tabs, line ends and commas anywhere. What to do about other text is in [the guide](../../using/characters-to-numbers.md).

| Source, `PIC X(4)` | `COMP-3` and `COMP-5` | `PIC S9(4)V99` and `PIC --9.99` |
| --- | --- | --- |
| `"12  "`, `" 1 2"`, `"1,2 "` | 12 | 12 |
| `"-12 "`, `"- 12"` | -12 | -12 |
| `"-1.5"`, `".125"` | -1, 0 | -1.50, 0.12 |
| `"12-"`, `"12A"` | 0 | 0 |

- An integer of `USAGE DISPLAY` gets the same number. For text which is no number cobc leaves some digits or zero there, which is refused at the statement.
- A nonnumeric literal which is not all digits is refused before the run for an integer of `USAGE DISPLAY` and for `COMP-3`, where cobc puts its characters.
- With `DECIMAL-POINT IS COMMA` the comma is the point and the point counts for nothing. The program with the statement counts, not the one which the run starts with.
- To `COMP-1` and `COMP-2` each character counts as a digit, by its last four bits.
- `READ INTO` and `RETURN INTO` move the characters of the record in this way, whatever its description is, also where it is a group.

`cobaltite run` and compiled programs do this (tests `zoned_moves`, `zoned_moves_to_characters` and
`zoned_moves_refused` of cobaltite-interp, `tests/compile/zoned-moves-gc.cbl`). Java does less (`zoned_moves` of
cobaltite-java):

- It moves the number where the characters are digits, also to items of characters.
- It refuses with a text of its own characters which are not digits moved to a zoned item or an item of characters,
  which `run` moves as cobc does (`'1A2'` in `PIC S999` to `PIC XBXXX` gives `1 A2 `).
- It refuses with a text of its own a negative zero moved to a signed zoned item, which stays negative with cobc and
  `run` (`-000` gives `00p`).
- It refuses the moves above with the same text.

## The unused half byte of packed numbers

A `COMP-3` item with an even number of digits, and a `COMP-6` item with an odd one, has a half byte at the front which no digit uses. What happens where it is not zero:

| Compiler | Reading the number | `NUMERIC` |
| --- | --- | --- |
| Micro Focus | ◐ point [UAR020](../../unspecified-behaviour.md#registered-points): refused, or the half byte is left out | the same point |
| IBM, ISO 1985 | ◐ point [UAR027](../../unspecified-behaviour.md#registered-points): the same | the same point |
| RM/COBOL | ◐ point UAR027 | ✔ true (Language Reference 12, Class Condition) |
| GnuCOBOL | ✔ the half byte is left out (measured with cobc 3.2), but for some comparisons of two packed items and a key of `SORT` or `MERGE`, see below | ✔ true |

With `A` to `F` in it the item is not `NUMERIC`. Reading it ends the run, but for GnuCOBOL.

GnuCOBOL, measured with cobc 3.2:

- `ADD`, `SUBTRACT` and the step of `PERFORM VARYING` count with the half byte where the amount grows. This holds for `COMP-3` of up to 18 digits without decimals, one number which is an integer of up to 9 digits or 4 bytes, no `ROUNDED` and no phrase. Where the amount shrinks, the half byte becomes zero.
- With `ON SIZE ERROR` or `NOT ON SIZE ERROR` and a single number, a half byte which is not zero is a size error.
- Not yet: `ADD`, `SUBTRACT` or the step of `PERFORM VARYING` of a single number to an item with `P` at the end of its `PICTURE`, as `PIC 9(4)P`, whose half byte is not zero, or gets a digit of a sum past the picture with one of these phrases. cobc 3.2 counts the half byte for some amounts and not for others. The run stops at the statement.
- `MOVE` to a packed item with the same description copies the bytes; to one with more integer digits the half byte is moved as a digit.
- Other statements which store a number set the half byte to zero.
- In a key of `SORT` or `MERGE` the half byte counts as one more digit, 10 to 15 for `A` to `F`.
- A comparison leaves it out: with a zoned or binary item, a literal or an expression, and of two packed items without decimals and of up to 18 digits.
- Not yet: a comparison of two packed items of which one has a digit there, with decimals or `P` in one of them, more than 18 digits, or both `COMP-6` with the same odd number of digits; and of a packed item with `ABS`, `MAX`, `MIN`, `MEAN` or `MEDIAN` of one. `P * 1` and `P + 0` count as `P`. cobc 3.2 counts it for some of these. The run stops at the comparison; where such a function takes a table whose items have such a half byte with the subscript `ALL`, as `MAX(T(ALL))`, the program is refused before the run ([what to do](../../using/numbers.md#with-gnucobol)).

## Pointers

The rule `run.pointers` says whose pointers a program has: `ibm`, from the Language Reference of Enterprise COBOL 6.4,
`gnucobol`, as cobc 3.2 does it, or `micro-focus`, from the Language Reference of Visual COBOL 8.0. The order of
their bytes is that of `COMP-5` (see above).

| | IBM | GnuCOBOL | Micro Focus |
| --- | --- | --- | --- |
| `USAGE POINTER`, `POINTER-32` | 4 bytes | 8 bytes | 4 bytes |
| `PROCEDURE-POINTER`, `FUNCTION-POINTER`, `PROGRAM-POINTER` | 8, 4, ✘ | 8 each | 4, ✘ not in the manual, 4 |
| `ADDRESS OF` as a sender | items of `WORKING-STORAGE`, `LOCAL-STORAGE` and `LINKAGE` | also of `BASED` items | also of the `FILE SECTION` |
| `SET ADDRESS OF` | records of level 01 or 77 in `LINKAGE`, also [with `REDEFINES`](../../using/calls.md#setting-the-address-of-a-redefining-item) | and `BASED` items; not of an outer program's `GLOBAL` item, which cobc does not compile | as IBM |
| `SET ... UP BY`, `DOWN BY` | ✘ not in the manual | ✔ | ✔ within the record; outside it is an error |
| Comparisons | `=` and `NOT =`, not `NULL = NULL` | also `<`, `>` and so on | as IBM |
| `MOVE`, `MOVE CORRESPONDING`, `INITIALIZE` | not permitted; left out | moved; set to `NULL` | `MOVE` from level 16 on, [as `SET`](../../using/other-results.md#as-with-a-typedef-in-set-and-move), not permitted before; set to `NULL` without `REPLACING` |
| `DISPLAY` | 10 digits; not of procedure and function pointers | `0x` and 16 hexadecimal digits | not permitted |
| `BY REFERENCE`, `BY CONTENT`, `BY VALUE` | ✔ also `ADDRESS OF` | ✔ but not `BY VALUE ADDRESS OF`, which cobc 3.2 gets wrong | as IBM |
| `ALLOCATE`, `FREE` | ✔ `CHARACTERS` or a record of level 01 or 77 in `LINKAGE`, `INITIALIZED`, `LOC 24` and `31`, `RETURNING` | ✔ of `BASED` items, not a length with decimals | as IBM |
| `SET ... TO ENTRY`, `CALL` by a pointer | ✔ also an entry point of an `ENTRY` statement, not of a nested program; also `ADDRESS OF PROGRAM` for Micro Focus, `NULL` for an unknown name | ✔ an unknown name gives `NULL` | as IBM |
| Java | ◐ see [Translating to Java](README.md#translating-to-java) | ◐ the same | ◐ the same |

`USAGE EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER` and `SEMAPHORE-POINTER` of Micro Focus are refused;
`THREAD-POINTER` is as long as an address (note ⁶). No manual tells the size of the others: neither the `USAGE` clause of Visual COBOL and Enterprise
Developer 3.0 to 11.0, nor that of Net Express 3.1 and 4.0 or Server Express 2.0, nor the pages of the library routines
which take such handles ([evidence](../../evidence/README.md#mf-sync-pointer-size)).

Threads of Micro Focus are not executed:

- `OPEN`, `SET` and `WAIT` with an item of one of these four usages are refused before the run, as the item has no size.
- `START` of a thread and `WAIT` with a `THREAD-POINTER` are refused before the run. `START N` and `START PP`, with a
  program-name in an item or a procedure pointer, are valid (HRLHLHPDFC05), but are taken for the `START` of a file: the
  message is `N is not a file`.
- A `CALL` of a routine whose name begins with `CBL_EVENT_`, `CBL_MUTEX_`, `CBL_SEMAPHORE_`, `CBL_MONITOR_` or `CBL_THREAD_` is told by a
  warning before the first statement, and the run ends there ([library routines](../../using/library-routines.md)).
- The `THREAD-LOCAL-STORAGE SECTION` of a program is executed as `WORKING-STORAGE` (HRLHLHPDF304); that of a method is
  not yet, and is refused before the run.

Addresses are those of the interpreter, not of a computer: a number in the bytes of the item, so that it is kept by
`MOVE` of a group or a file.

- One of storage which is gone is given out again only when no unused one is left: with pointers of 4 bytes after 4 GiB in all,
  the one gone longest ago first, or by address once free parts side by side had to be put together; with 8 bytes never. So a pointer to storage which is gone, such as the
  `LOCAL-STORAGE` of a program which has ended, one which was cancelled, or what `FREE` gave back, is an error where it is
  used, as is an item of `LINKAGE` without an address, `CALL` of `NULL`, and `FREE` of an address which `ALLOCATE` did not
  give. The manual of IBM says that what happens then is not defined; cobc 3.2 reads other storage, crashes or does nothing.
  For GnuCOBOL that is the only difference we know of, except that the numbers of the addresses are others.
- `ALLOCATE` without `INITIALIZED` gives zeros.
- A parameter which the caller did not give has no address for IBM, as its
  manual says, and for GnuCOBOL its `ADDRESS OF` is `NULL`, as cobc 3.2 does it.

For Micro Focus, `INITIALIZE` with pointers:

- The level and the directives `INITPTR` and `NOINITPTR` tell whether it sets pointers and object references to `NULL`; otherwise it leaves them as they are:
  - from 2.1 on by default with `LANGLEVEL"15"` and above, not below it nor with `NOMF`, as in the mainframe dialects; `INITPTR` or `NOINITPTR` counts at every level (HRLHLHPDF90B, GUID-71314EC2);
  - with the products of level 12 always (lhpdf90b), with those up to level 11 never for pointers (lrpdf9);
  - with the products of the levels 13 and 14 it is refused, as the two books of level 14 do not agree ([UDI071](../../unspecified-behaviour.md#registered-points)); `unguaranteed` sets them;
  - an object reference with the products up to level 11 is refused, as lrpdf9 does not name it ([UDI072](../../unspecified-behaviour.md#registered-points)); `unguaranteed` leaves it as it is;
  - neither is refused with `REPLACING` of other categories, which does not come to them;
  - tests: `initialize_pointers_by_the_level_hrlhlhpdf90b_guid_71314ec2`, `initialize_pointers_at_level_14_udi071_lhpdf90b_hrlhlhpdf90b` and `micro_focus_initialize_objects_up_to_level_11_udi072_lrpdf9` (cobaltite-interp), `initialize_and_alphabetic_by_the_level_hrlhlhpdf90b_guid_71314ec2` and `initialize_pointers_at_level_14_udi071_lhpdf90b` (cobaltite-java), `langlevel-14-pointers-mf` (compiled).
- `INITIALIZE ... REPLACING DATA-POINTER BY` or `PROGRAM-POINTER BY` an item sets
  each pointer of that kind to it, as `SET` would.
- With the directive `FASTINIT`, which is on by default from 3.0 on (NOFASTINIT up to 2.3 Update 2; before level 16 as NOFASTINIT: no FASTINIT up to level 12, cyadir, and FILLER left alone by INITIALIZE, lrpdf9.htm of Object COBOL 4.1; levels 13 to 15 as 12 and 16; test `fastinit_default_from_3_0_guid_4addae29`), in each table
  of groups the first element gives its `FILLER` items and pointers to the other elements before the items are set;
  not after a table with `OCCURS DEPENDING ON`, nor in an item of variable length. `NOFASTINIT` leaves them.
- Of what `FASTINIT` does the manuals here have only that sentence of HRLHLHPDF90B: its own page (GUID-4ADDAE29 of Enterprise Developer 2.1 to 5.0 and 11.0) says only that it makes undefined what a normal `INITIALIZE` would not change, and gives the default, so the cases above stay refused.
- `REPLACING OBJECT-REFERENCE` is refused, as object references are only executed for IBM, and `REPLACING
  FUNCTION-POINTER` is refused for all, as are the categories of pointers for IBM and GnuCOBOL.

No page tells the size of `FUNCTION-POINTER`, so such items are refused:

- Visual COBOL and Enterprise Developer 3.0 to 11.0 have it only in the table of reserved words (MF12), in what `JSON GENERATE`, `JSON PARSE` and `XML GENERATE` leave out, and in an example of `JSON GENERATE` which redefines a `PIC S9(9) COMP-5` with one (GUID-7D25F3CC).
- Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1 only have function pointers of C.

With [CICS](../../execution/cics.md), `ADDRESS OF DFHCOMMAREA` is the address of the COMMAREA, and so is what `EXEC CICS ADDRESS COMMAREA`
gives. The storage of a program which `LINK`
executed is gone after it, but not what `GETMAIN` gave.

- [The screen of Micro Focus](screens.md#the-screen-of-micro-focus)
- [The screen of GnuCOBOL](screens.md#the-screen-of-gnucobol)

## XML and JSON

These statements are executed by the rules of IBM, from its Language Reference and
Programming Guide, and `GENERATE` also as cobc 3.2 does it. They are executed
for Micro Focus too, as below for [JSON](#json-of-micro-focus) and [XML](#xml-of-micro-focus). With other dialects they are
refused, as nothing was found out about them. All text is UTF-8, and for IBM UTF-16 if it is in a national
item or group. `XML PARSE` has `XML-NTEXT`, `XML-NNAMESPACE` and `XML-NNAMESPACE-PREFIX` then, and also with
`RETURNING NATIONAL`.

The two compilers differ, among others, in this:

| | IBM | cobc 3.2 |
| --- | --- | --- |
| What is after the text in the receiver | stays | becomes spaces |
| The receiver is too small | `COUNT` is the size of the receiver | `COUNT` is the size of the whole text, for XML with one more |
| An empty element | `<A></A>` | `<A/>` |
| `WITH ATTRIBUTES` | for all groups | only for items directly in the record |
| Characters which XML cannot have | refused | hexadecimal digits in an element `hex.NAME`, with `XML-CODE` 417, which is no exception |
| `XML-DECLARATION` | with the encoding | without, and with a new line |
| Tables | ✔ | refused: cobc only takes the first occurrence |

If the receiver is too small, `COUNT` is for IBM "the count of character positions that were
actually generated". This is taken to be the size of the receiver.

These are refused, as it is not known what the compiler does:

- For IBM:
  - Every `ENCODING` but 1208, and 1200 for national text.
  - Items with DBCS characters.
  - `NAMESPACE` with attributes of the first element.
  - Characters other than ASCII which `JSON PARSE` has for items which are not national.
  - `WITH DETAIL`.
  - `VALIDATING`, whose schema is an Optimized Schema Representation (OSR) of z/OS XML System Services (pp. 634-636 of SC27-8714-03), a format which is not published: SA38-0681-40 maps only the control area which holds its address (p. 210).
  - `XML PARSE` as with the compiler option `XMLPARSE(COMPAT)`.
- A document for `XML PARSE` which is not well formed ends the program with an error, as the manual has the
  codes of only a few exceptions: of an end tag which does not match, and of prefixes which are
  not declared. These are given to the processing procedure.
- Such a document is refused before the processing procedure runs for any event, for Micro Focus too
  (`UXJ005`, `UXJ023`, `UXJ028`, and what is not supported), although the parser tells the events before
  the place. `XML PARSE` reads the events up to the end of the segment first.
  - A program which would end the statement earlier (-1 in `XML-CODE`) is refused all the same.
  - What follows `END-OF-INPUT` depends on the processing procedure: the next segment is read when the
    procedure has given it, so the events of the earlier segments have run when it is refused.
- The XML syntax of Micro Focus: `ORGANIZATION IS XML`, `XD`, `IDENTIFIED BY`, `IS ATTRIBUTE`, `COUNT IN`,
  `NAMESPACE`, `PROCESSING-INSTRUCTION`, and `OPEN`, `READ`, `WRITE`, `REWRITE`, `DELETE`, `START` and `CLOSE`
  of such files. It is parsed, but its programs are refused.
  - Its pages (HRLHLHXMLS01 to HRLHLHXMLS17, the
    guide of the XML syntax extensions with BKDIDIXMLOS002 and BKDIDIXMLES002 to 009, in Visual COBOL and
    Enterprise Developer 3.0 to 11.0) give the syntax, the status codes and examples. Net Express, Server
    Express and Object COBOL 4.1 do not have the syntax.
  - It needs the preprocessor:
    `$SET PREPROCESS(PREXML) ENDP` (BKDIDIXMLOS002, BKDIDIXMLEIDBC, HRLHLHXMLS16), and an `XD` has no `TYPEDEF`,
    `EXTERNAL`, `THREAD-LOCAL`, `VALUE` or `ANY LENGTH` (BKDIDIXMLES004). Both are checked: strict mode reports the syntax without `PREPROCESS(PREXML)`,
    and such a clause in an `XD` is an error.
  - The other limits of HRLHLHXMLS16 ("XML Preprocessor Restrictions", Enterprise Developer 2.1 to 11.0, Visual
    COBOL 3.0 to 11.0) are checked too, for "applications using the XML Preprocessor": with `PREPROCESS(PREXML)`,
    or in a source with an `XD` or `ORGANIZATION IS XML`:
    - A level 78 used in an `XD` has to be described in that `XD`, and one of an `XD` is used only there and in
      the procedure division (`check.data.xd-constant`), in clauses and in the values of other level 78 items.
      The page does not forbid level 78 in an `XD`.
    - `AT END` and `INVALID KEY` of `READ` and `WRITE` for an XML file are errors (`check.files.xml-phrase`).
      `NOT AT END` and `NOT INVALID KEY`, which the page does not name, are refused. That files of other
      organizations in the same program keep these phrases is our reading of "Use the XML FILE status variable
      instead", not words of the page.
    - Names of the data division beginning `PREXML--` are errors (`check.names.prexml`).
    - Tests: `level_78_of_an_xd_stays_in_it`, `xml_files_have_no_at_end_or_invalid_key` and
      `prexml_names_are_kept_for_the_preprocessor` in `crates/cobaltite-interp/tests/micro_focus.rs`.
  - Why its programs are refused: the examples show
    `"Alpha value"` of a PIC X(80) item written without its trailing spaces, 1235 of PIC 9(18) without its leading
    zeros (BKDIDIXMLOS002) and `<my_tag>data<?somepi?>data</my_tag>` (BKDIDIXMLES006). They do not tell signs,
    decimal points, characters such as `<` and `&`, what `READ` leaves in items without an element, what is cut
    off, which declaration and new lines are written (`LINE ADVANCING`), or the encoding. The status of a `WRITE`
    is the size of what is written, so all of that would have to be exact.
  - `CHECK VALIDITY` needs schemas, and the streams can be URLs, pipes and CGI.
- XML Extensions (the book "XML Extensions" of Visual COBOL 11.0, GUID-94C902E2, the same as in RM/COBOL and
  ACUCOBOL-GT): a program with them stops at the copybook, which is not found.
  - `XML INITIALIZE`, `XML EXPORT FILE`, `XML IMPORT TEXT`, `XML TRANSFORM FILE` and the other
    statements are no syntax of the compiler. The copybook `lixmlall.cpy`, copied into the WORKING-STORAGE, turns
    them by `REPLACE` into calls of the library xmlif (GUID-A1EA9089, GUID-5C5BE432; "source text replacement" in
    the RM/COBOL XML Extensions User's Guide 12.20, `reference/rm-cobol/rm-cobol-12.20-xml-extensions.pdf`).
  - Neither book gives the text of `lixmlall.cpy` and `lixmlrpl.cpy`, of `lixmldef.cpy` more than its item
    `XML-data-group` (GUID-889B3758), or the entry points of xmlif,
    and the documents they read and write follow model files which the directive XMLGEN makes in a form which is
    not told (GUID-8813ACAB, GUID-F39B1215).
  - Only the two smaller copybooks are given in full, and they hold XML statements, not calls, so they do not
    help: `lixmltrm.cpy` displays `XML-Status`, performs `Display-Status`, runs `XML TERMINATE` and performs `Display-Status`
    again (GUID-4119B965); `lixmldsp.cpy` is the paragraph `Display-Status`, which repeats `XML GET STATUS-TEXT`
    and `Display XML-StatusText` until `XML-NoMore` when `XML-IsSuccess` is false (GUID-AAA1CAEE).
  - Search record: [evidence.md](../../evidence/micro-focus.md#mf-xml-extensions), and [the search for the copybooks](../../evidence/README.md#micro-focus-the-copybooks-of-the-xml-extensions-searched-again).
- For GnuCOBOL: items in `COMP` and `COMP-3` as attributes, of which cobc writes the bytes as they are,
  `COMP-1` and `COMP-2`, and numbers which are not valid. Also `SUPPRESS` with
  `WHEN` together with `TYPE` `ATTRIBUTE` or `CONTENT`: with that cobc 3.2 can go on
  writing until the disk is full.

Refusals that rest on pages which say nothing are points of the registry of behaviour no manual settles: `UXJ001` to `UXJ042` ([unspecified-behaviour.md](../../unspecified-behaviour.md#registered-points)).

- The message names the code, the point and what was searched, after what the program does there.
- No level of `[unspecified]` or `--unspecified` accepts them, as none has a value the statements could take; only `UXJ029`, `UXJ030`, `UXJ032` to `UXJ035` and `UXJ039` to `UXJ042` have one, at `unguaranteed`.
- Those met while the program runs are decided before it runs, so a compiled program refuses them with the same text.
- Tests: `markup_points_are_refused_at_every_level` in `crates/cobaltite-interp/tests/unspecified_markup.rs`, and `markup-unspecified-mf` in `apps/cobaltite-cli/tests/compile`.

### JSON of Micro Focus

The pages of Visual COBOL and Enterprise Developer on `JSON GENERATE` (GUID-EA039140, from 3.0 on) and
`JSON PARSE` (GUID-B0078DBA, from 5.0 on), with their appendices, the codes (GUID-199F7690, GUID-77942915)
and the special registers (HRLHLHCLANU020, `JSON-CODE` and `JSON-STATUS` are `S9(9) BINARY`), are those of
IBM, translated: how numbers and text are converted and trimmed, the names, the escapes, `NAME`, `SUPPRESS`,
`CONVERTING … BOOLEAN`, `OMITTED`, `COUNT` and `JSON-CODE` 1. So the implementation of IBM is used, with
these differences:

- The text is UTF-8, or UTF-16 for a national receiver; there is no `ENCODING`, which is an error. National items are [refused](national-dbcs.md#national-and-dbcs-items-of-micro-focus).
- `INDICATING`, `IGNORING`, `CONVERTING … NULL` and the subscript `ALL` of the group are those of Visual COBOL 11.0, level 24 (c5hUvFM3~REdTprn24lLIg, rO5PKRtYxXpyRfrc_2cbqw, ap9ZLBEBQgJvQ8RYDXbucA):
  - The phrases do what they do for IBM 6.4. `IGNORING` of an item with any `CONVERTING` is an error, for IBM only with that from `NULL`.
  - The indicator of `JSON PARSE` can be outside the group. It gets the value for "no null" also where the text has no name for its item.
  - What no page tells is refused: `JSON-STATUS` after an indicated null, an array shorter than its table, `NAME` or `SUPPRESS` of the indicator and its name in the text (`UXJ032` to `UXJ035` and `UXJ039` to `UXJ042`, with a value at `unguaranteed`), phrases against each other (`UXJ036`, `UXJ037`) and `ALL` for a table with a name (`UXJ038`). [What changes for programs](../../using/json-null.md).
- `JSON PARSE` gives `JSON-CODE` 105 for `true` or `false` without `CONVERTING` (IBM: 107), and `JSON-STATUS`
  2 for a name of an item which `SUPPRESS` leaves out (its Appendix E), as if there was no such item.
- `JSON-CODE` has neither 102, 103, 107 and 108 nor `JSON-STATUS` 4. So these are refused when the program
  runs: text after the JSON value, a name twice in one object, and JSON text which is an array. So is a
  JSON number for an item which is not numeric, which IBM moves as an integer, and a `SUPPRESS` of an item
  whose name is not in the text, as the only example has it.
- `JSON GENERATE` writes `[]` for a table without occurrences (general rule 8 of c5hUvFM3~REdTprn24lLIg, Visual COBOL 11.0; the output of the tutorial, cpb1742952288102 of Enterprise Developer 12.0). Appendix B of JSON GENERATE (GUID-6466D4E3) has `null` for a group with nothing but such tables; that does not decide, as the tutorial shows such a group as `"children":{"child":[]}`.
- Items after a table with `OCCURS DEPENDING ON`:
  - With `NOODOSLIDE`, the default, `JSON GENERATE`, `JSON PARSE` and `XML GENERATE` take a group with such items. The table has the occurrences which there are, and the items after it stay behind the room for all of them (HRLHLHPDF40F of Enterprise Developer 2.1). With `ODOSLIDE` they are directly behind the occurrences; Java does not have that yet.
  - The number of occurrences has to be from integer-1 to integer-2 of `OCCURS` (general rule 4b there), and can be 0 for `1 TO`, as in the tutorial (abk1742952287635). Any other number ends the run at the statement; a smaller one from 0 on can be accepted (`URR060`). [What changes for programs](../../using/json-tables.md).
  - A table with `DEPENDING ON` inside another table is refused without `ODOSLIDE` (GUID-C0AA0079).
  - In other statements, such as `MOVE`, a group with `NOODOSLIDE` and items after the table has all occurrences ([who is affected](../../using/occurs-count.md)).
  - A receiver, an item of `COUNT` or a text in the room for occurrences which the table does not have now ends the run where an item follows the table: with `NOODOSLIDE` the group has all occurrences, so they overlap.
- `JSON PARSE` refuses characters other than ASCII for an alphanumeric item when the program runs, as no page tells their code page there (`UXJ029`); `--unspecified UXJ029=unguaranteed` puts them in the encoding of the source.
- `JSON GENERATE` whose `SUPPRESS` leaves nothing of the outermost group writes an empty object for it, `{"G":{}}`, from 4.0 on (GUID-EA039140, bo4qNheOXKz7ZQdSPlaI1g of 12.0), and `{"G":null}` at 3.0 (GUID-EA039140 of 3.0). The rule is `run.json-all-suppressed`. A group below it of which nothing is left is left out in every version. [Example](../../using/json-null.md#a-group-of-which-suppress-leaves-nothing-micro-focus).
- `JSON GENERATE` refuses when the program runs: characters other than ASCII in alphanumeric items, as
  no page says from which code page they become UTF-8. Before the program runs it refuses `COMP-1` and `COMP-2`, as
  Appendix C gives `COMP-2` a picture which it calls invalid, and does not tell how `COMP-1` is rounded.
  Names other than ASCII in `NAME` are refused for the same reason as the
  characters.
- A `#` at the start of a data name is not part of the name in JSON (AseJ0ppO6JrB4gBS5rE5FA, c5hUvFM3~REdTprn24lLIg of Visual COBOL 11.0), one only, in `XML GENERATE` too (Su1UnFQnEH6nn8hS27gU_Q). A name from `NAME` keeps it. The older editions do not mention it, and have the same rule here. [What changes for programs](../../using/json-names.md).
- `JSON PARSE WITH DETAIL` runs as without the phrase when no message is due (ap9ZLBEBQgJvQ8RYDXbucA).
  - A reason of `JSON-CODE` or `JSON-STATUS` is a message, and no page tells where it goes, in which order, or how its offset counts (`UXJ030`): the run ends at the statement then.
  - `--unspecified UXJ030=unguaranteed` writes the sentences of the tables of codes (XFDxownIyb4srCaYz71Jpw, fuBtLnZ~pzGPW_x~V7aQ5g) to the error output, with a warning.

### XML of Micro Focus

The directive `XMLPARSE` (GUID-958A71F1) has the default `XMLSS` in Visual COBOL 3.0 to 11.0, which gives
"IBM Enterprise COBOL Version 4 information and events" (GUID-DC36414C); its table of events
(HRLHLHCLANU020) is that of IBM, `XML-CODE` is `S9(9) COMP` and `XML-INFORMATION` `S9(9) BINARY`. The
pages of `XML GENERATE` (HRLHLHPDFC0G) tell how numbers and text are converted and trimmed, and the
escapes, as IBM does; `PRESERVECASE`, the default (HRCDRHCDIRC9), keeps the case of the names. So the
implementation of IBM is used, with these differences; `XMLPARSE"COMPAT"` is refused, and `NOPRESERVECASE` makes the data names of `XML GENERATE` upper case (see "Undefined cases refused when they happen"):

- `XML PARSE` refuses when the program runs a document with `&`: for references the page of `XMLPARSE`
  tells only that `COMPAT` in native code gives them as events of their own and that `XMLSS` in the JVM
  joins them with the text, not what `XMLSS` in native code does. A prefix which is not declared is refused
  too: IBM gives a warning for it, but the codes of XMLSS (HRLHLHAXME01) have only the return codes 0, `C`,
  10 and 18. Ends which do not match give `000C3035`, as for IBM.
- `XML GENERATE` writes characters which XML cannot have as an element `hex.` followed by the name, with
  the bytes in hexadecimal, as IBM does, but `XML-CODE` stays 0, as 400 is its only code. Only bytes whose
  hexadecimal digits are 0 to 9 are written so, as the page does not tell whether the letters are upper or
  lower case, nor what is done for attributes and content; the others are refused when the program runs.
- `ENCODING` is only documentary, and the text is UTF-8. National items, `RETURNING NATIONAL` and
  `XML-NTEXT`, `XML-NNAMESPACE` and `XML-NNAMESPACE-PREFIX` are
  [refused](national-dbcs.md#national-and-dbcs-items-of-micro-focus).
- Refused, as the pages do not tell them: `WITH XML-DECLARATION`, of which only the encoding for a national
  receiver is told; an element with nothing in it (`XML GENERATE` refuses it when the program runs); names
  which start with `xml`, as only names which start with a digit are told to get a `_`; characters other
  than ASCII; `COMP-1` and `COMP-2`, as for JSON; and tables without occurrences (`UXJ002`).

The pages of Enterprise Developer and Visual COBOL 3.0 to 11.0 were read (`XML GENERATE`, HRLHLHPDFC0G; `XML PARSE`,
HRLHLHPDFC0F; `XMLPARSE`, GUID-958A71F1; the special registers, HRLHLHCLANU020), and agree on all this. The four
open points are in none:

1. References with `XMLSS` in native code.
2. The case of the letters of `hex.` elements.
3. An empty element.
4. The declaration for a receiver which is not national, and names which start with `xml`.

Enterprise Developer 3.0 and 4.0 do not have the sentence on references at all. The older products:

- Net Express 4.0 (`lrpdfc`) and 5.0 (`lhclan`) and
  Server Express 4.0 (`lrclan`) have `XML PARSE` with the events of IBM Enterprise COBOL 3, which is `COMPAT`.
- Net Express 3.0 and 3.1, Server Express 1.0 to 5.0 and Object COBOL 4.1 have no XML statements.
- Net Express 5.0 has `XML GENERATE` (`lhpdfc0g.htm`, fetched later) in the words of IBM Enterprise COBOL 3, without `WITH
  XML-DECLARATION`, and tells none of the four points: its only example of `hex.` is pairs of zero digits, which show no
  letters. Its conversion of floating-point items is that of the pages of Visual COBOL.
- The default `COMPAT` of Net Express (GUID-DC36414C) is not that of Visual COBOL.

The four points were searched for on the web too, and again in the pages of Enterprise Developer and
Visual COBOL 2.1 to 2.3 (which have the words of 3.0 to 11.0, with no page `GUID-958A71F1`), Net Express 5.1 WS1
and 6.0 and Server Express 5.1 and 6.0; nothing settles them. Among what was found, "XML considerations" of Visual
COBOL 4.0 (GUID-FC9A4AF5) is about the XML Extensions and not this syntax. Search record in
[evidence.md](../../evidence/micro-focus.md#mf-xml-four-points). So the refusals stay, each pinned by the test
`xml_of_micro_focus`.

## Object-oriented COBOL of IBM

For IBM, classes and methods written in COBOL are executed as the Language Reference and the
Programming Guide of Enterprise COBOL 6.4 describe them. On z/OS such classes are Java classes, and
`java.lang.Object` is the root of all of them. Here no Java is executed: the classes of a run are
those given with it, in any of its files, and `java.lang.Object` is only the root, with the method
`equals`, which the Programming Guide names, and `NEW`.

- `CLASS-ID` with `INHERITS` and one parent, the `REPOSITORY` paragraph with or without the external
  name (without it, it is derived as in the manual), `FACTORY` and `OBJECT` with their
  `WORKING-STORAGE`: one copy of the factory data for each class, one of the instance data for
  each object, also of what it inherits.
- `METHOD-ID` with `USING BY VALUE` and `RETURNING`, `LOCAL-STORAGE`, `EXIT METHOD` and `GOBACK`.
  Methods are recursive. Overloaded methods are told apart by their signature: the Java types of the
  parameters, by the table of the Programming Guide, and of literals by its rules, such as `int`
  for an integer of at most 9 digits and `double` for a floating-point literal.
- `INVOKE` of an object, a class, `SELF` and `SUPER`, with the name of the method as a literal or, for a
  universal object reference, in an item; `NEW` with `RETURNING`; `ON EXCEPTION` and
  `NOT ON EXCEPTION`. Without `ON EXCEPTION`, a method which is not there ends the program.
- `USAGE OBJECT REFERENCE`, universal or of a class, with `VALUE NULL`; `SET` of them, also to `NULL`
  and `SELF`, and comparisons of them, with `NULL` too. A typed one can only be set to an object
  of its class or one inheriting from it.
- `RECURSIVE` programs, which the client of a class has to be. Their `WORKING-STORAGE` is the same in
  all calls, and their `LOCAL-STORAGE`, their parameters and the copies `BY CONTENT` and `BY VALUE`
  for the programs which they call are their own in each, also in one which comes before the
  call before it came back.

These are refused:

- Classes of Java, such as `java.lang.String`: `INVOKE` of them, and classes which inherit from one,
  even when the program only names them. `jobjectArray` in the `REPOSITORY` paragraph, and
  `JNIENVPTR`, as the services of JNI are those of Java.
- `NEW` with `USING`, which is only for Java classes, and arguments `BY REFERENCE` or `BY CONTENT`.
- Object references in `MOVE`, `DISPLAY` and `INITIALIZE`, as the manual only has them in `SET`, `INVOKE`,
  `CALL` and conditions. `INITIALIZE` of a group leaves them as they are.
- A recursive call of a program or method which uses pointers.

Objects are never freed, which a program cannot tell.

GnuCOBOL has no object orientation, so these are refused for it. Micro Focus has its own, see
[below](oo-micro-focus.md#object-oriented-cobol-of-micro-focus).

- [Object-oriented COBOL of Micro Focus](oo-micro-focus.md)

## The command line and the environment

With `--dialect GC` and `MF` a program gets what comes after `--`, as in `cobaltite run PROG.cbl -- one "two 2"`, and the
environment variables of the computer. With `--input` both are [in the description](../../using/input/README.md).

| | GnuCOBOL | Micro Focus |
| --- | --- | --- |
| `ACCEPT ... FROM ARGUMENT-NUMBER`, `ARGUMENT-VALUE`, `COMMAND-LINE`, `ENVIRONMENT-VALUE` | ✔ | ✔ |
| `DISPLAY ... UPON ARGUMENT-NUMBER`, `COMMAND-LINE`, `ENVIRONMENT-NAME`, `ENVIRONMENT-VALUE` | ✔ | ✔ |
| `ACCEPT ... FROM ENVIRONMENT "X"` | ✔ | ✔ format 6 of `ACCEPT` (HRLHLHPDF801 of Enterprise Developer 4.0 to 11.0), with the name in an alphanumeric data item, not a literal, and an alphanumeric receiver; a value which `DISPLAY ... UPON ENVIRONMENT-NAME` and `ENVIRONMENT-VALUE` set comes first. For a variable which does not exist `ON EXCEPTION` runs, and the receiver is undefined (Visual COBOL and Enterprise Developer 4.0 to 11.0; 3.0, Net Express, Server Express and Object COBOL do not have the format): here it is not changed, statements of `ON EXCEPTION` which read it are refused, and a use of it later, until something is put there, ends the program, by the rules for the bytes which `READ` leaves undefined (in `cobaltite run` and compiled programs; Java does not run the statement) |
| `SET ENVIRONMENT` | ✔ | ✘ not in its manual |
| Spaces at the end of what a variable is set to | are cut off | are part of it |
| `DISPLAY` of a number `UPON ARGUMENT-NUMBER` for which there is no argument | an exception | undefined by the manual, so the program ends with an error |

For GnuCOBOL this is what cobc 3.2 does. For Micro Focus it is from its manual, which does not tell three things that
we do as GnuCOBOL: `COMMAND-LINE` has the arguments without the name of the program, with one space between them; if
there are no more arguments, the item stays as it is; and it gets spaces if there is no such variable. The name of the program, argument 0, is
not supported. What a program sets is only for itself, and for finding its files.

- [Options in the source](options.md)

## Options of cobc

Some options of cobc are rules, which `--rules` and the `rules` of a project give:

| cobc 3.2 | Rules |
| --- | --- |
| `-std=ibm`, `-std=mf` | `GC,GC+IBM`, `GC,GC+MF` |
| A `long` of C of 8 bytes, as on Linux, or of 4, as on Windows | `GC,GC-LP64`, `GC,GC-LLP64` |
| `-fintrinsics=PI,E`, `-fintrinsics=ALL` | `intrinsics = ["PI", "E"]` or `["ALL"]` under `[names]`, in a rule file |
| `-freserved=EXAMINE`, `-fnot-reserved=FILE`, `-freserved=FOO=DISPLAY` | `EXAMINE = "reserved"`, `FILE = "not-reserved"`, `FOO = { alias = "DISPLAY" }` under `[names.words]` |
| `-freserved-words=ibm`, and the other lists which cobc has | `reserved-words = "ibm"` under `[names]` |
| `-fregister=LIN,COL` | `"LIN"` and `"COL"` added to `registers` under `[names]`, after those of the dialect |
| `-fhp-octal-literals=ok` (or `warning`, `archaic`, `obsolete`) | `hp-octal-literals = true` under `[types]` |

With `hp-octal-literals` `%377` is the number 255, as cobc 3.2 takes it: also where characters are wanted, and
`DISPLAY %17` shows `15`. It has up to 22 octal digits. Without the rule such a literal is an error, as with cobc.
`-fhp-octal-literals=skip` and `ignore`, with which cobc takes it for 0, are not modelled.

An alias must stand for a word which the dialect reserves. A reserved word whose syntax the dialect does not have
can then not be a name, but is not understood either.

The reserved words of GnuCOBOL, and the lists of `-freserved-words` (`acu`, `bs2000`, `cobol85`, `cobol2002`,
`cobol2014`, `gcos`, `ibm`, `mf`, `mvs`, `realia`, `rm`, and `default`, which is as without it), are what
`cobc --list-reserved` of 3.2 gives with them, without those which it calls context sensitive. A list in a file of
one's own is not supported. `[names.words]` changes the words of the list. A word which GnuCOBOL reserves and these
do not is a name where the source declares it; used as a keyword, strict mode reports it, as cobc does not compile
anything then. What `$SET` with `OVERRIDE` frees is not looked at there. `names.reserved-words` is refused for
other dialects, and `[names.words]` for all but GnuCOBOL and Micro Focus, which changes its words with directives too
(see [Options in the source](options.md#options-in-the-source)).

With `intrinsics` the name of an intrinsic function is that function without `FUNCTION`, also where an item has
the name. `check` knows it; `run` and `java` refuse such a function, as they do with `FUNCTION ALL INTRINSIC` in
the `REPOSITORY`, which only `--dialect MF` executes.

Without an option, cobc 3.2 also does these, and so do we with `--dialect GC`:

- A copybook which is not in the library which `COPY ... IN` or `OF` names is taken from elsewhere, as if
  there were no library, with a warning.
- A name which is not defined only gets a warning after a condition on integers, literals of characters and
  constants which is never true, such as `IF K < 16` with `78 K VALUE 115`: in the statements after it up to the
  next condition or `ELSE`, also after the `END-IF`, until the end of the sentence. The model is in
  `crates/cobaltite-semantics/src/never.rs`, with `EVALUATE`, `WHEN` and `PERFORM ... UNTIL`; the rule is
  `names.warn-after-constant-conditions`. `check` has a remark for it, and `run` refuses it.

## LINE SEQUENTIAL files of Micro Focus

By its manual, with the default run-time switches N (on) and T (off): a NUL is written before each
character up to x"1F", and taken away again when read; a tab without one becomes spaces up to the next
column after a multiple of 8; spaces are not written as tabs. Lines end with x"0D0A" on Windows and
x"0A" on UNIX (BKFHFHORGSS005), by `platform` of the rules, not the machine that runs Cobaltite (see
[semantic-rules.md](../../execution/semantic-rules.md)); without it they are neither read nor written. Such files can be opened `I-O`, and `REWRITE` replaces the line which was read last
with one which is as long on disk, or gives 44 if it is longer. What the manual does not tell ends the program
as not supported: a line which is longer than the record,
whose rest the next `READ` gets, and a control character without a NUL before it. What `REWRITE` with a line which is shorter on disk
leaves of the old one is the point `UFI009`, refused by default ([file statuses](../../using/file-statuses.md)). Java does the same.

`WRITE` can have `ADVANCING` from Object COBOL 4.1 on, as format 1 is for these files too (HRLHLHPDFC0E):

- `BEFORE ADVANCING 1 LINE` ends the line, as `WRITE` without the phrase does. With `platform = "unix"`, `BEFORE ADVANCING n LINES` with 2 or more leaves n - 1 empty lines after it, each x"0A".
- With `platform = "windows"`, 2 or more lines are refused by default (`UFI042`): no page tells whether an empty line has x"0D0A" or x"0A". `--unspecified UFI042=unguaranteed` writes x"0D0A".
- `AFTER ADVANCING`, `BEFORE ADVANCING PAGE` and `BEFORE ADVANCING 0 LINES` are refused by default ([`UFI042`](../../unspecified-behaviour.md)): they write control characters in addition to the end of each line (system-reference-2-54 of COBOL for UNIX 5.0), and no page tells which. `--unspecified UFI042=unguaranteed` writes x"0A" for each line before the record or x"0C" for a page, and the end of the line after every record.
- In COBOL 3.2 and earlier each `ADVANCING` of such a file is refused, as it "must not use the BEFORE or AFTER clause" (file.1 of 3.2). The versions before 3.2, of which no such page is there, are taken as 3.2.

## Files which are not there, for Micro Focus

With the directive `OPTIONAL-FILE`, the default (HRCDRHCDIR4W), `OPEN I-O` and `OPEN EXTEND` take a file as `OPTIONAL`
(`OPEN` in HRLHLHPDFA07): one which is not there is made, and the status is 05, which is for
an `OPTIONAL` file that was not there. With `NOT OPTIONAL` `OPEN I-O` gives 35; for `EXTEND` the phrase has no effect (HRLHLHPDF209). This is so for sequential, line sequential, relative and indexed files. For IBM
and GnuCOBOL only a file with `OPTIONAL` is made, and the others give 35. With `NOOPTIONAL-FILE` both give
35, also where `RM` sets the directive (BKCGCGRMCIS002F015, Enterprise Developer 2.3 Update 1).

## A record of a wrong length for a file which is not open

A `WRITE` or `REWRITE` of a record whose length is not valid, while the file is not open for it or no record was read before the `REWRITE`, has two statuses to choose from. In GnuCOBOL it is that of the file, 48, 49 or 43, as `cobc` 3.2 has it. For every other dialect it is the point `UFI056`, refused by default at the statement; `unguaranteed` does as GnuCOBOL ([evidence](../../evidence/README.md#state-before-length)).

## Environment variables of files, for IBM

A file is where the environment variable `DD_` and its name says, or the one with the name alone, or else at the name
itself; for IBM the name is the external name of the assignment-name, after `label-` and `S-` or `AS-` (p. 142 of
SC27-8713-03). The interpreter, the native code and Java do the same.

For IBM the variable with the name alone holds the options of a dynamic allocation, not a path (the
rule `run.files.variable-contents = "allocation"`, "Assignment name for environment variable", pp. 143-145):

- `PATH(` and an absolute path for QSAM and line-sequential files, which is then the file.
- Or `DSN(` and a data set of z/OS, with the options which pp. 144 and 145 draw for QSAM and for VSAM files. A data
  set cannot be allocated here, so `OPEN` gives the status 98, as it does for options which are not valid (p. 143),
  also for `SORT ... USING` and `GIVING`; the options are checked as drawn, the values themselves are those of z/OS.

The other dialects take the value as a path:

- GnuCOBOL (cobc 3.2 with
  `-std=default` and `ibm`, measured by hand) take the value as a path, `"path"`, and so does RM/COBOL (User's Guide
  of RM/COBOL 12, pp. 24-25 and 68-70): `PATH(...)` is then a name in a folder `PATH(` which is not there.
- Micro Focus takes it as a path too, but finds it in its own way, below.

## Environment variables of files, for Micro Focus

Micro Focus maps the name of a file, a literal, the contents of a data item or the name of `ASSIGN TO EXTERNAL`,
element by element (the rule `run.files.variable-contents = "micro-focus"`; ファイル名マッピング, BKFHFHNAMEU002 of
Enterprise Developer 11.0, the same as Filename Mapping, xyn1742952235418 of Visual COBOL 11.0).

How an element is mapped:

- The elements are the parts between separators, `\` on Windows and `/` on UNIX.
- For each, a `$` before it is left out and the
  variable `dd_` and the element is looked for, then `DD_` and the element ("Filename Mapping" of mgfile, Server
  Express 4.0 SP2, Examples 1 and 2), and the element alone only with `ASSIGN TO EXTERNAL` or with the `$`.
- The value found takes the place of the element, which is otherwise kept, but for an element with `$` before a
  separator, which is left out with its separator. An unmapped last element with `$` stays as it is, as `$file1`
  alone does: only a name which starts with `$` and has a separator loses its first element (BKFHFHNAMEU002 of Visual
  COBOL 2.3 Update 2 and 11.0; HHFLCHNAME06). So `A/$X` with nothing set is `A/$X`.
- So `ASSIGN TO "$file1"` is at `dd_file1`, then `file1`, or else at
  `$file1` (HHFLCHNAME06), and a literal `"F"` is not at the variable `F`.
- Of `ASSIGN TO EXTERNAL UT-S-MASTER` the
  name is what is after the last hyphen, `MASTER` (HRLHLHPDF209, BKFHFHNAMES006); with nothing after it the program
  is not executed.
- The options `PATH(` and `DSN(` of IBM are not read.
- The separator is that of the platform, which
  the rules tell (`platform = "windows"` or `"unix"`), not the computer the program runs on; when it is not known, a
  name which the two would map apart is not opened and the program stops, saying why.

Not supported, and refused when they come:

- `$$` and a Fileshare server.
- A pipe on Windows, or where the platform is not known: see [Pipes of Micro Focus](#pipes-of-micro-focus).

A value with `;` gives several paths, on Windows and on UNIX alike (複数パス, BKFHFHNAMES009 of Visual COBOL 2.3
Update 2 and of 11.0; 3.3.1 of fhname of Server Express 1.0 to 2.2 and Net Express 3.0 to 4.0; fhname of Server Express
4.0 SP2 to 5.1 and Net Express 5.0, 5.1). The element is replaced by each path in turn, and the rest
of the name comes after it. Which path is taken depends on the OPEN:

- `INPUT`, `I-O` and `EXTEND` take the first path where the file is ("対象のファイルが検出された最初のパスに展開されます");
  only "file not found" moves on to the next path, any other error is that of the OPEN.
- A file which is in none is made in the first path by `I-O` and `EXTEND` where they make it; `INPUT` gives 35.
- `OUTPUT`, and `SORT ... GIVING`, from Server Express 4.0 SP2 and Net Express 5.0 on, take the first path
  ("定義されている最初のパス"; "expanded to the first path named", fhname of Server Express 4.0 SP2), unless the file handler
  configuration file has `SEARCHONCREATE=ON` under `[XFH-DEFAULT]` (HRFLRHEXFH29): then the first path where the file
  is, which is overwritten, else the first.
- Before them, in Server Express 1.0 to 2.2 and Net Express 3.0 to 4.0 and at level 11, `OUTPUT` looks for the file
  too: "For files opened I/O, OUTPUT or EXTEND, if the file is not found on any part of the path, it will be created
  in the first directory in the search sequence" (3.3.1 of fhname; the same in Japanese in Server Express 2.2).
- With `dd_dir=/a;/b;` and the file only in `/b`, `INPUT` and `EXTEND` of `dir/f` use `/b/f`, `OUTPUT` makes `/a/f`
  (`MF:SX-2.2` and `MF:NE-3.1`: `/b/f`).
- `:` is no separator of paths at levels 13 to 24: `dd_C=d:x` on UNIX is the path `d:x` (only COBOL 3.2 uses `:`).

Refused at the OPEN, before a file is made:

- `OUTPUT` of a file which is in another path than the first, at level 12 (Net Express 4.0, or 5.0 and Server
  Express 4.0 SP2) and for Server Express 4.0 SP1, whose English File Handling is on no mirror: the two rules above
  give different files.
- Lists in two elements of one name: the page tells of one.
- An empty entry before the last. An empty last entry, as in the page's own `dd_dir=/a/b;/c/d;`, is left out, but a
  file which is in no path and is at the name without the listed element is refused, as the empty entry may stand
  for the current directory, which the page does not tell.
- A library, an entry with `.lbr` (ライブラリ名, BKFHFHNAMES010), which is not done here.
- While COBDATA is set: a path of the list without a separator, or any list with `DIALECT"ACU"`, as no page tells
  whether COBDATA applies to the paths of a list.
- In Java, `OUTPUT` where `SEARCHONCREATE` would give another path than the first, or one of the refusals above, and
  there is a file handler configuration file, of which Java does not read `SEARCHONCREATE`.

Object COBOL 4.1 and COBOL 3.2 have their own rules for several paths (below). Tests:
`mapping_of_2_x_bkfhfhnameu002_bkfhfhnames009` of `cobaltite-runtime`, the programs of `micro_focus_2_3_files` of
`cobaltite-interp` (`path_lists_of_2_3_bkfhfhnames009`, `path_lists_refused_bkfhfhnames009`,
`search_on_create_hrflrhexfh29`, `output_of_lists_before_4_0_sp2_fhname`), and `path_lists_bkfhfhnames009` and `path_lists_refused_bkfhfhnames009` of
`cobaltite-java`.

Quotes and escapes, both set in the run-time configuration (see below):

- A name with spaces is in quotes,
  which are not part of it (Example 2 of ファイル名の動的割り当て, BKFHFHNAMES005), on every platform: the quote is
  the tuner `filename_quote_char`, `"` by default, and two of them stand for one (HRRTRHRTCF11, which names no
  platform).
- With the tuner `filename_escape_char` the character after it is part of the name as it is, and the
  escape is not (HRRTRHRTCF12); an escape before `$`, `\` or `/`, or at the end, is refused, as no page tells what
  the mapping does with it.

The procedure of the mapping is that of the version which the rules give (`syntax = "MF:<version>"`); without a
version it is that of the last one, as above. The pages of the versions differ in three ways, and each version
follows its own pages:

- Every element is mapped from Server Express 4.0 SP2 and Net Express 5.0 on (fhname of Server Express 4.0 SP2 and
  5.0 and of Net Express 5.0; fhname_7 of Net Express 5.1 WrapPack 1 and Server Express 5.1 WrapPack 2;
  BKFHFHNAMEU002 of Enterprise Developer 3.0 to 11.0). Enterprise Developer and Visual COBOL 2.1 to 2.3 Update 2
  (levels 16 to 18) do the same: ファイル名マッピング, BKFHFHNAMEU002 of Visual COBOL 2.3 Update 2, and `BKFHFHNAME`
  of Enterprise Developer 2.1 to 2.3 Update 1 for Windows; `DD_` is among the environment variables of Windows there
  (HRENRHENVV01 of 2.1 to 2.3 Update 2), after `dd_` as mgfile of Server Express 4.0 SP2 has it. Test
  `elements_of_2_3_bkfhfhnameu002` of `cobaltite-interp`.
- Only the first element is mapped in Server Express 1.0, 2.0 and 2.2 and Net Express 3.0, 3.1 and 4.0 (their
  fhname; for Server Express 2.2 its Japanese page, the only one found). The rest of the name is kept as written.
- `DD_` is looked for after `dd_` from Server Express 4.0 SP2 on (mgfile of 4.0 SP2, BKFHFHNAMEU002). Each earlier
  fhname names only `dd_`, without saying that `DD_` is not looked for (Object COBOL 4.1 looks for both), so there
  a name which only a `DD_` variable maps is refused.
- `.` in the element is written `_` in the name of the variable in Server Express 1.0 to 2.2 ("you must replace the
  "." with the underscore character", fhname); not in Net Express, nor from Server Express 4.0 SP2 on.

Object COBOL 4.1 (`MF:OC-4.1`) has a procedure of its own (2.3 of its fhname):

- only the first element, by `dd_` or `DD_` with `.` written `_`, and with `ASSIGN TO EXTERNAL` by the element
  alone;
- a name which starts with the separator, `-` or a digit is not mapped;
- `$` first forces the mapping (2.3.5): `"$file1"` is at `dd_file1` or `DD_file1`, then `$file1`; with none of
  them the OPEN gives 35 and no file is made. Only a leading `$` is special; `x/$y` maps `x` alone;
- a value of `dd_` with `;` is a list of paths (2.3.1): the first path which has the file, else the first, also for
  OPEN I-O, OUTPUT and EXTEND, which make a file in none in the first directory; COBDATA does not apply to a path
  with a separator;
- an EXTERNAL name is mapped by what follows its final hyphen ("only the last element of the filename following
  the final hyphen is significant", 2.3.2), by `dd_` or `DD_`, then its `$` variable, then the variable, so
  `UT-S-MASTER` is at `dd_MASTER`;
- refused: a value of `$` with a list (`;`), a pipe or `&`, with the sentence of 2.3.5; `$file1` with only
  `file1` set, as the page does not look for `file1` while later pages do; `$` alone or `$dir/file1`; a list with
  an empty entry before the last, or one which ends with `;` where the file is only at the name without the
  element; a bare path in a list while COBDATA is set; an EXTERNAL name with a hyphen which no variable maps; and
  `dd_` and `DD_` both set, to different paths.

COBOL 3.2 (`MF:COBOL-3.2`) has a procedure of its own too, on UNIX: "Operation" in chapter 11, External File-name Mapping,
p. 51 of the Micro Focus COBOL System Reference Volume 1 (HP B2433-90044, Issue 2 April 1994, the book which `main.1`
of COBOL 3.2.20 lists), with COBDATA also on p. 72 of Volume 2 (B2433-90046). It is that of Object COBOL 4.1 in
substance, with these differences:

- Several paths in a value are apart by `:`, looked for in turn, a leading `:` being the current directory; a file
  in none is opened, or made, in the first ("it will be created in the first directory in the search sequence";
  "If no file is found, the first directory is used if a file is to be created", p. 72). The search is the same for every open mode, EXTEND
  included: p. 72 gives it without a mode; p. 51 says multiple paths are "for files OPENed for INPUT or I/O", but its
  next sentence makes them for OUTPUT too.
- `ASSIGN TO EXTERNAL`: the variable is what follows the final hyphen (`a-b-c-defg` is at `dd_defg`, then `$defg`,
  then `defg`).
- `$` first forces the mapping: `"$file1"` is at `dd_file1` or `DD_file1`, then `$file1`, and without them the
  OPEN gives 35 ("file not found"), as the page says the unmapped name is not looked for. The value must be one
  file name: a `:` list, a pipe or `&` is refused with the sentence of p. 51.
- A variable which is empty maps nothing ("the contents of this are not set").
- COBDATA, `:directory:directory...`, is used only when no variable maps the name ("The full mapping order for
  files is: 1. Any dd_ or cobcap environment mappings 2. Any ASSIGN TO EXTERNAL mappings 3. Any COBDATA environment
  mappings", p. 72), for names with `/` as well; a name which begins with `/` or `-` is left as it is, also while
  COBDATA is set.
- A name which begins with a digit is not mapped by `dd_`, but COBDATA, whose page lists only `/` and `-`, maps it.
- The run-time configuration file is `$COBDIR/cobconfig` without COBCONFIG (see below).

Refused with `MF:COBOL-3.2`, at the OPEN, saying why:

- Another platform than UNIX, or one which is not known: the book is of UNIX.
- `dd_` and `DD_` both set, to different paths.
- `$` with a path list, a pipe or `&` in its value, or before a name with `/` ("supported only when mapping is to
  a file-name"); `file1` set while `dd_file1`, `DD_file1` and `$file1` are not, as the page does not look for
  `file1` while later pages do.
- An EXTERNAL name with a hyphen which no variable maps.
- An empty path in a list for a name of one element; a path list while COBDATA is set.
- A name which `dd_` maps to a relative path that is not in the current directory but in another directory of
  COBDATA, as p. 72 does not tell whether COBDATA also applies to it; COBDATA which does not begin with `:` ("the
  search will not work").
- `%NLS%`, `&` at the start of a value (index and data apart) and pipes (`<`, `>`, `|`), which are not done here.
- The external file mapper (`environment_mapper`, HRRTRHRTCF06), of which no page of 3.2 tells.
- A variable which `setenv` of the run-time configuration file gives another value than the environment had: those
  values "override values already set in the environment" (p. 19 of Volume 2), while the mapping looks at `dd_`
  environment variables before those of cobconfig.

Level 10 alone (`MF:LEVEL-10`) is COBOL 3.2 or Object COBOL 4.1: a name is opened only if both procedures give the same
file (or the same status 35 for `$` without a variable), and otherwise refused, asking for the product (`MF:COBOL-3.2` or
`MF:OC-4.1`).

Java does not have the procedure of 3.2 yet: a file of `MF:COBOL-3.2` or of level 10 alone is refused when the program is
translated.

Tests: `mapping_of_cobol_3_2_bb243390044_15145_51` and `mapping_by_version` of `cobaltite-runtime`, the programs of
`micro_focus_3_2_files` of `cobaltite-interp`, `filename_mapping_of_cobol_3_2_is_not_translated_bb243390044_15145_51`,
`path_lists_bkfhfhnames009` and `external_names_of_object_cobol_4_1` of `cobaltite-java`, and the programs of
`files_as_the_guide_tells` of `cobaltite-cli`.

Level 11 alone (`MF:LEVEL-11`) is Net Express 3.0 and 3.1 on Windows and Server Express 2.0 and 2.2 on UNIX: the platform
of the rules tells which.

Where the pages do not tell the version apart, a name is opened only if every procedure that the version can have
gives the same file; otherwise the program stops, saying which files the procedures give:

- level 12: Net Express 4.0 maps the first element, Server Express 4.0 SP2 every element.
- Server Express 4.0 SP1 (`MF:SX-4.0-SP1`): its English File Handling is on no mirror and in no capture of the
  Wayback Machine. Its Japanese fhname has the same bytes as that of 2.2, and the Japanese pages of Server Express
  5.0 and 5.1 still say the first element where the English ones say every element, so the Japanese pages after
  2.2 do not tell the procedure.
- levels 1 to 9: mapping by `dd_` is there (COBOL 4.0.5 for DG/UX), but no page of its procedure was found, so
  every procedure above counts.

`ASSIGN TO DYNAMIC data-item` takes the name of the file from the item when the file is opened (HRLHLHPDF209;
BKFHFHNAMES005 and its example HHFLCHNAME02), mapped as the contents of other items, so by `dd_` and `DD_` but
not by the name alone. A literal is not allowed with it (HRLHLHPDF209). Where the program does not declare the
item, the compiler of Micro Focus makes one, PIC X(255) (BKFHFHNAMES005), and so does Cobaltite: an item of level
77 in the working-storage section, without VALUE, which the program can move to. The same holds without `DYNAMIC`,
also after `PRINTER`, unless `ASSIGN"EXTERNAL"` is on (HRLHLHPDF209, HRCDRHCDIR1D):

- `SELECT F ASSIGN TO OUTNAME` opens the file which the program has put into `OUTNAME`, declared or not, not a file
  `OUTNAME`.
- The program has to give the item its value before `OPEN` (BKFHFHNAMES005). Without one the name is only spaces; no
  page tells what is done then, and the run ends at `OPEN` with that message, whether `COBDATA` is set or not.
- The size of the item, also with `DYNAMIC`:
  - PIC X(255) from Net Express 3.0 and Server Express 1.0 on (fhname of Net Express 3.0 to 5.1 and Server Express 1.0 to
    5.1, BKFHFHNAMES005);
  - PIC X(65) in COBOL 3.2 (Dynamic File Assignment, System Reference Vol 1, B2433-90044) and Object COBOL 4.1 (2.2.2 of
    fhname), which are level 10;
  - levels 1 to 9: no page tells it, the point `UFI032`, refused by default before anything runs. `unguaranteed` takes
    PIC X(65).
- The file-name of the `SELECT` itself, `SELECT F ASSIGN TO F`, is the name of the file, as
  `select filename-1 assign to printer filename-1` is (HRCDRHCDIR1E). The name of another file is refused.

A word which nothing but `ASSIGN` has can never be set, and the pages disagree on it: `SELECT F ASSIGN TO OUTNAME` in a
program which neither declares `OUTNAME` nor has it in a statement or a `SOURCE` of a report.

- 2.3 Update 1, 2.3 Update 2 and 6.0: the file has the name of the word as it is written. HRCDRHCDIR1D of these versions
  has an external file reference in the clause with `ASSIGN"DYNAMIC"`, the default. `check` and `lint` tell it with the
  warning `PRT004`, as other versions differ.
- All other versions: the point `UFI027`, refused by default before anything runs. HRCDRHCDIR1D has a data name there, and
  no page tells what `OPEN` does with an item which the program could never set. `unguaranteed` opens the file of the word.
- Micro Focus 9.0 only: the message says that the compiler makes an item of `PIC X(255)` for the word, which the program
  must set before `OPEN` (eci1743705375553, HRLHLHPDF209), and names the literal, the declared item and `EXTERNAL`; the
  other versions keep the message above.
- To open the file of the word in every version, write it as a literal, `ASSIGN TO "OUTNAME"`, or declare the item and move
  the name to it. See [ASSIGN](../../using/input/README.md#assign).
- `EXTERNAL` before the word and `ASSIGN"EXTERNAL"` can name another file: from Net Express 3.0 and Server Express
  1.0 on they take what follows the last hyphen, in upper case, so `EXTERNAL OUT-FILE` is `FILE` (HRLHLHPDF209,
  HRCDRHCDIR1D). At level 10 a word with a hyphen which no variable maps is refused at `OPEN` (p. 51 of B2433-90044, 2.3.2
  of fhname).
- With `DYNAMIC` before it, in this or another `SELECT`, the word is an item in every version.
- The work file of `SORT` is not opened by its name, so its word is never refused.
- The pages by version are in [evidence](../../evidence/README.md#mf-assign-undeclared-word).

The sentence of HRLHLHPDF209
(also lhpdf209 of Server Express 4.0 SP2 and lrpdf2 of Object COBOL 4.1) "If the DYNAMIC option is used, the word
specified for the external file-name is interpreted as external-file-reference" goes against the same page ("the
value of literal-1 or data-name-1 ... is the specified file's name") and BKFHFHNAMES005; the latter two are followed.

COBDATA gives locations, apart by `;` on Windows and by `:` on UNIX, in which a file whose name, after the
mapping above, has no `\` or `/` is looked for (環境変数, HRENRHENVV01 of Visual COBOL 11.0, the same from 4.0
on).

- What that page leaves open is from COBDATA of Server Express 4.0 SP2 (cyaenv, 付録 A): an empty location is
  the current directory, the first location in which the file can be read is taken, and a file which is in none is
  made in the first.
- A name which begins with `-` is refused while COBDATA is set, as that page says neither `dd_`
  nor COBDATA maps it and the pages of 11.0 do not tell; so is any name while the platform is not known, as the
  separator of the locations goes by it.
- On Windows, Enterprise Developer 2.1 to 2.2 Update 2 list COBDATA as "システムで使用するために予約されています"
  (HRENRHENVV01 of 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2), so a file is refused while COBDATA is set there, and at
  levels 16 to 18 without a product (18 is 2.2 Update 2 or 2.3). From 2.3 it locates data files (HRENRHENVV01 of 2.3
  to 2.3 Update 2), and on UNIX it does in all of them (BKCYCYAENV). Tests `cobdata_on_windows_hrenrhenvv01` of
  `cobaltite-interp` and `path_lists_refused_bkfhfhnames009` of `cobaltite-java`.

The tests `variables_hold_paths_for_micro_focus`, `assign_to_dynamic` and
`platform_constants_not_known` of `cobaltite-interp`, `filename_mapping_of_micro_focus` and `cobdata` of
`cobaltite-runtime` and `filename_mapping` and `assign_to_dynamic` of `cobaltite-java` pin it. The interpreter,
the native code and Java do the same.

With `DIALECT"ACU"`, a name with a sub-path is looked for in the locations of COBDATA as well, as a name without
one is: "Users modernizing RM/COBOL or ACUCOBOL-GT legacy code can use a sub-path in the file assignment, but only
by compiling with the relevant DIALECT or IDXFORMAT values" (HRENRHENVV01 of Enterprise Developer and Visual COBOL
3.0 to 11.0).

- So `d/in.txt` with `COBDATA=/a:/b` is `/a/d/in.txt` or `/b/d/in.txt`, the first that can be read.
- Only `DIALECT"ACU"` does it here: a program with `DIALECT"RM"` is refused before it runs, an `IDXFORMAT` other than
  `"0"`, `"8"` and `"21"` is refused where an indexed file is opened (see [the file handler
  configuration](#the-file-handler-configuration-of-micro-focus)), and the `ACU` directive alone is not DIALECT.
- Refused: a name from the root (`/` or `\` first, or a drive on Windows), as the page does not tell whether it
  is put after a location.
- Tests: `cobdata` of `cobaltite-runtime`, `cobdata_subpaths` of `cobaltite-java`, and `cobdata-acu-mf` of the
  compile tests of `cobaltite-cli` (the interpreter and native code).

The extended file mapper, Mfextmap (BKFHFHNAMEU003 and BKFHFHNAMES016 to BKFHFHNAMES019 of Enterprise Developer
11.0, with the example HHFLCHNAME04; Visual COBOL has no such pages), is read when the run-time configuration file
has `set environment_mapper=TRUE` (HRRTRHRTCF06; the default is FALSE; see the run-time configuration below).

- Where `mfextmap.dat` is looked for (BKFHFHNAMES017): in each folder of MFEXTMAP when it is set, and the first
  folder which has the file gives the entries; when none has it, the environment alone counts. Without MFEXTMAP:
  the current folder, then each folder of COBDIR.
- Several paths: MFEXTMAP and COBDIR can each have several ("Both MFEXTMAP and COBDIR can have multiple paths
  defined", BKFHFHNAMES017 and Mapper File Location of fhname, Net Express 5.1), apart by `;`, the form of COBDIR
  on Windows (`[;] path-name [; path-name ] ...`, 1.12 of prwrit, Object COBOL 4.1). An empty path is the current
  folder.
- Each of its lines is an assigned name and then the physical name, in quotes when it has spaces
  (BKFHFHNAMES016), and in the mapping above its names count as environment variables.
- The tuner is for native COBOL only (HRRTRHRTCF06), so the
  interpreter and the native code read the mapper and Java does not.

Refused, saying why:

- The mapper on UNIX, as
  MFEXTMAP is among the environment variables of Windows (HRENRHENVV01) and not of UNIX (BKCYCYAENV), and Object
  COBOL 4.1 says it is not there on UNIX, and on a platform which is not known.
- A name which `mfextmap.dat` and the
  environment give with other values, or which matches only in another case, as no page tells which wins.
- Options after the physical name, such as `(printer)`, which no page describes.

The test `external_file_mapper` of `cobaltite-runtime` pins it.

A literal name keeps its spaces, as the compiler puts it in quotes (BKFHFHNAMES004). The value of a data item
with spaces in it, not in quotes, is refused when the file is opened:

- BKFHFHNAMES005 says that on Windows such a
  name has to be in quotes, and no page of 11.0 or before tells what it is without them (read: BKFHFHNAMES002,
  BKFHFHNAMES005, HRRTRHRTCF11 `filename_quote_char`, cyaenv of Server Express 4.0 SP2, and HRCLRHCALL0A, where a
  name ends at its first space, but that is the name of a program).
- The value is in quotes on UNIX too: only the
  Windows example of BKFHFHNAMES005 has them, but HRRTRHRTCF11 names no platform, and they were refused before
  for that example alone.

The tests `filename_mapping_of_micro_focus` and `quotes_and_escapes_of_the_configuration`
of `cobaltite-runtime` pin it; the interpreter, the native code and Java do the same, Java with the default quote,
as it reads no configuration (below).

Checked and found silent: the fhname of Server Express 1.0 to 5.1, Net Express 3.0 to 5.1 WrapPack 1
and Server Express 5.1 WrapPack 2, Object COBOL 4.1 (fhname 2.3 and 2.3.5, pradva 2.4, prwrit 1.12), Enterprise
Developer 3.0 to 11.0 (BKFHFHNAMEU002, BKFHFHNAMES016 to BKFHFHNAMES019, HRLHLHPDF209, HRLHLHCLANU005, HRRTRHRTCF06),
the English File Handling pages of Enterprise Developer 11.0, Server Express 4.0 SP2 cyaenv and cyconf, and the
samples and `oocobol.err` of Personal COBOL 1.1 (1996):

- Case of the word of `ASSIGN TO EXTERNAL` for `dd_`: HRLHLHCLANU005 makes lower-case letters equal to upper-case
  ones in COBOL words and folds externalized names without a literal to upper case, but does not list
  external-file-reference; no page tells the case which `dd_` gets. Cobaltite takes the word in upper case.
- Mapper against the environment with other values, and a name which matches only in another case: Mapper File
  Location of fhname and BKFHFHNAMES017 say the environment alone counts when the file is not there, and
  BKFHFHNAMEU002 calls the mapper entries extended environment variables, but no page tells which wins when both
  have the name.
- Options after the physical name: BKFHFHNAMES016 and Mapper File Structure of fhname (Net Express 5.1) give
  `myfile "my file name(printer)"` as the place for a file handler option, but no page of those versions tells
  which options exist or what they do.

## Device names of Micro Focus

With `device_name_detection` TRUE, its default (HRRTRHRTCF1S), a file whose name, after the filename mapping, is
the name of a device is opened on the device; the name can come by the static, the dynamic or the external
assignment (BKFHFHNAMES011). Which names, on which platform:

| Name | UNIX | Windows | What it is |
| --- | --- | --- | --- |
| `:CI:`, `stdin` | ✔ | ✔ | the standard input, which `ACCEPT` reads |
| `:CI`, `RDR` | refused | ✔ | the same |
| `:CO:`, `stdout` | ✔ | ✔ | the standard output, which `DISPLAY` writes |
| `:CO` | refused | ✔ | the same |
| `:CE:`, `stderr` | ✔ | ✔ | the standard error, which `DISPLAY UPON SYSERR` writes |
| `ERR`, `ERR:` | refused | ✔ | the same |
| `CON`, `CON:` | refused | ✔ | the console: the standard input for `OPEN INPUT`, the standard output for `OUTPUT` and `EXTEND` |
| `NUL`, `:BB` | refused | ✔ | what is written is discarded |
| `LPT1`, `LPT2` | files | refused | printers |
| `PRN`, `LST`, `LPT`, `:LP`, `LPT3` and on | refused | refused | printers |
| `COM1`, `COM2` and on, `AUX` | refused | refused | communications ports |
| `PUN` | refused | refused | the standard auxiliary stream |

Where the names come from:

- On UNIX the devices are those of Server Express 4.0 SP2, in the case they are in (15.2.1 of prdevc); `LPT1` and
  `LPT2`, which `PRINTER` and `PRINTER-1` are assigned to, are files in the current directory (15.2.3 of prdevc;
  BKCGCGRMCIS002F004). The other names of HRRTRHRTCF1S, which names no platform, and of BKFHFHNAMES011, and the six
  names in another case, are refused there, as no page tells which counts on UNIX.
- On Windows the names are those of
  the 32-bit run-time system of Object COBOL 4.1 (Table 14-1 of prdevc) and of HRRTRHRTCF1S, in any case, as
  BKFHFHNAMES011 and HHFLCHNAME05 assign `con` and `lpt1:`; a colon may follow `CON`, `PRN`, `LPT1` to `LPT3`, `COM1`
  and `COM2` (BKFHFHNAMES011), and `ERR` (Table 14-1).
- Printers and ports are refused, as no page tells what is printed or sent.
- Where the platform is not known, a name is refused unless it is the same on both.

Only sequential and line sequential files can be on a device (16.2.2 of prdevc, Object COBOL 4.1):

- Relative and
  indexed files are refused, and so are sequential files with records of varying length, as no page tells whether
  their headers are read and written there.
- `OPEN I-O` of a device, reading the standard output, the standard error
  or `NUL`, and writing the standard input are refused, as no page tells what they do.
- A record is read from what
  `ACCEPT` reads, a line for a line sequential file and as many bytes as the longest record for others, so that
  `ACCEPT` gets what comes after it; what is written goes where `DISPLAY` writes, in order with it.
- `SORT` and `MERGE` read and write them the same way with `USING` and `GIVING`.
- With `device_name_detection` FALSE the names are names of files.
- JVM COBOL uses the file handler of Micro Focus by default (GUID-531C23B5), without the devices `LPT2` and on
  (BKDNDNMIGRS006), and `device_name_detection` is a tuner of native COBOL, so Java takes the names as devices, as the
  default does.

The tests `device_names_of_micro_focus` and `files_on_devices` of `cobaltite-runtime`,
`devices_of_micro_focus` and `device_name_detection` of `cobaltite-interp`, `devices` of `cobaltite-java` and
`devices-mf` of the compiled programs pin it.

## Pipes of Micro Focus

On UNIX a file whose name starts with `>`, `<` or `|` is not a file but the command after that character, which OPEN
starts (パイプの設定, BKFHFHNAMES012 of Visual COBOL 2.3 Update 2; "Setting Up Pipes" of fhname from Net Express 3.0 and
Server Express 1.0 on).

| Name | OPEN | What the program does |
| --- | --- | --- |
| `>command` | `OUTPUT`; `EXTEND` is the same (2.3.6.1 of fhname, Object COBOL 4.1) | `WRITE`: a record goes to the standard input of the command (BKFHFHNAMES013) |
| `<command` | `INPUT` | `READ`: a record comes from the standard output of the command, until its end (BKFHFHNAMES014) |
| `\|command` | `I-O` | both (BKFHFHNAMES015) |

Where the name comes from:

- A literal: the whole name is the command, and none of its elements is mapped.
- An item, in the same way; if the name has spaces it has to be in quotes in the item, `'">lp -d x"'`, as every name with spaces (HRRTRHRTCF11). Without them the `OPEN` is refused and nothing is started.
- The value of an environment variable of the filename mapping: `dd_fname="<cmd"` (HHFLCHNAME07), also for `ASSIGN TO EXTERNAL`
  (HHFLCHNAME08) and for the printer, `dd_LPT1=">lp"` (BKCGCGRMCIS002F004) and `dd_LPT2`.

What happens:

- The command is one of `/bin/sh -c`, as COBOL 3.2 says that a pipe is "set up using the UNIX popen() library routine" (p. 51
  of B2433-90044). It has the environment of the run with the variables which the program has set, and its other standard
  streams. What the program displayed before comes before what the command writes.
- `WRITE` gives each record to the command at once. `CLOSE` ends its input and waits for its end. The end of the run
  (`STOP RUN`, `GOBACK` of the first program) and `CANCEL` close a pipe left open in the same way, with an implicit `CLOSE`
  (HRLHLHPDFC06, HRLHLHPDF805), and execute no `USE` procedure.
- A `WRITE` to a command which has ended has the status 9/042 (HRERRHRERR18, "Attempt to write on broken pipe"): the second
  byte of the `FILE STATUS` is the number 42. `OPEN` then starts the command again, as the page advises, with or without a
  `CLOSE` before it.
- What the command writes to the standard output and the standard error goes to those of the run. `run --json` and `test --json`
  keep it and have it in the document, at the place of `CLOSE`.
- Also after an error, the end of the run closes the pipes and waits for the commands, so a command which does not end holds the run.
- An input pipe closed before the end of what the command writes is no failure of the command.
- `SORT` reads and writes pipes with `USING` and `GIVING`.

What no page tells is refused where it happens, each a point of the registry with the search in
[evidence](../../evidence/README.md#mf-pipes-t0640):

- `UFI019`: `OPEN` in another mode than that of the table. No level accepts it.
- `UFI020`: `CLOSE` of a command which ended with another exit code than 0. The command has already run and has all the records,
  so a job may be printed, and running the program again prints it again. `UFI020=unguaranteed` goes on with the status 00.
  A pipe left open is refused in the same way at the end of the run and at `CANCEL`, with exit code 3 instead of that of the
  program; after an error the run ends with the error, and the refusal is a line before it.
- `UFI021`: on a two-way pipe, a line of only `X"1A"`, which the page has after the last record for a command of Windows
  (BKFHFHNAMES015, HHFLCHNAME09). `unguaranteed` takes it as the end of the input, so that `| sort` gives its result.
- `UFI022`: `REWRITE` on a two-way pipe. No level accepts it.

Also refused:

- Relative and indexed files, and records of varying length: a pipe is LINE SEQUENTIAL or RECORD SEQUENTIAL (BKFHFHNAMES012).
- A variable which starts a process for a name of several elements or with `$` (2.3.6.1 of fhname, Object COBOL 4.1).
- Windows, whose commands are not run here, and rules without a platform.
- COBOL 3.2, Object COBOL 4.1 and level 10: their pages allow a pipe only by a variable and except files with several records
  or `RECORDING MODE`, which is not looked at here. Levels before 10, whose file handling is not here.

On a two-way pipe:

- A program can write any number of records before it reads: what the command writes meanwhile is kept.
- A `READ` waits until the command writes something or ends. A command which waits for the end of its input itself, as `sort`
  does, then never answers; a slow one looks the same.
- The pages end the input with a line of only `X"1A"` (BKFHFHNAMES015; `UFI021` on UNIX). The older example, `| sort` with a
  `WRITE` and a `READ` in fhname of Server Express 1.0 and 2.0, has no marker, and no page tells what ends the input there. That
  program waits here.
- After 30 seconds without output one warning on the standard error says so and names the marker.
- `COBALTITE_PIPE_WAIT=<seconds>`, for runs which nobody watches, ends such a `READ` with an error. Without it a `READ` has no
  longest time.
- `COBALTITE_PIPE_WARNING=<seconds>`, for tests, is the time before that warning; 30 if it is not set.
- An `OPEN` of a two-way pipe is refused if one of the two is no number of seconds from 1 on.

Java and compiled programs do the same. Tests: `crates/cobaltite-interp/tests/mf_pipes.rs`, `pipes_*` of
`crates/cobaltite-java/tests/micro_focus.rs`, `tests/compile/pipes-mf.cbl`, `run_keeps_the_order_of_a_pipe_*`,
`run_waits_for_a_two_way_pipe_*` and `run_keeps_what_a_command_writes_*` of `apps/cobaltite-cli`.

## Two files of Micro Focus open on one path

Two files of a run unit can have the same path open at once only if both are open `INPUT`. Any other `OPEN` of a path which another file has open has the status 9/065, and nothing happens to the file on the disk. This is so from Net Express 3.0 and Server Express 1.0 on, 2.3 Update 2 included, in `run`, in compiled programs and in Java.

| New OPEN \\ the other file is open | INPUT | OUTPUT | I-O | EXTEND |
| --- | --- | --- | --- | --- |
| INPUT | 00 | 9/065 | 9/065 | 9/065 |
| OUTPUT | 9/065 | 9/065 | 9/065 | 9/065 |
| I-O | 9/065 | 9/065 | 9/065 | 9/065 |
| EXTEND | 9/065 | 9/065 | 9/065 | 9/065 |

- The rule is that of the sharing modes (HRLHLHCPRO01U019, BKFHFHSHAFS002) with the table of `OPEN` (HRLHLHPDFA07): it counts for files of one program, of other programs of the run unit, and for `SORT` and `MERGE` with `USING` and `GIVING`.
- The rule is one between users of a file (BKFHFHSHAFS002), so it holds as well between the processes of a run with service programs of OpenTP1 ([input.md](../../using/input/README.md#opentp1)). With `AUTOLOCK`, `FILESHARE`, `MS`, `LOCK MODE` or `SHARING` two processes have the file together as two files of one run unit do, with [locks for each record](#locks-for-records-of-micro-focus).
- The second byte of the status is the number 65, X"41" (BKFHFHSHAFS012). Without `FILE STATUS` and a declarative the run ends with `failed with the status 9/065`.
- The same path is the same file on the disk: a symbolic link, a hard link, another way to write the path, and two printers without names on `LPT1` count too. A device such as `/dev/null` does not, as it holds no records.
- After `CLOSE` of the other file, or `CANCEL` of its program, the `OPEN` succeeds. An `EXTERNAL` file is one file for all programs, so a second `OPEN` of it has the status 41. An `OPTIONAL` file which is not there is open on no file with `INPUT`; `I-O` and `EXTEND` make it, and it is then open as any other.
- With `AUTOLOCK` or `FILESHARE` (HRCDRHCDIR1F, HRCDRHCDIR36) files open `INPUT`, `I-O` or `EXTEND` share the path, sequential ones too, see [Locks for records](#locks-for-records-of-micro-focus). `OUTPUT`, and `EXTEND` of a relative or indexed file, stay exclusive, with 9/065.
- With the directive `MS` a relative or indexed file has `LOCKING IS AUTOMATIC`, or `MANUAL`, with locks for its records too (HRLHLHDMSO01U913), and it is the same. For sequential files without the clause the table above holds.
- `LOCKING IS EXCLUSIVE` in the `SELECT` (HRLHLHDMSO01U913), or `LOCKING IS EXCLUSIVE` or `NO LOCKING` in the `OPEN` (HRLHLHDMSO01U914), written for one of the two files, lets nobody else have the path open: the second `OPEN` has 9/065, also for two files for `INPUT` (HRLHLHPDF61F). For line sequential files it changes nothing: they have no such lock for `INPUT` (HRLHLHPDF61FU904), and the table above holds. `LOCKING` in the `OPEN` counts before that in the `SELECT`. Who is affected: [the guide](../../using/directive-results.md#locking-is-exclusive-with-ms).
- `LOCK MODE`, `SHARING` and `WITH LOCK` of `OPEN` change the table, see [below](#lock-mode-and-sharing-of-micro-focus).
- The programs which have an `EXTERNAL` file can differ in `AUTOLOCK`, `FILESHARE`, `MS`, `LOCKING`, `LOCK MODE` or `SHARING`. Which of them counts no page tells (HRCDRHCDIR1F, HRLHLHDMSO01U913), so an `OPEN` is refused if another file has the path open and the result depends on it: 9/065 by one program which was called, both open by another. If only one of them has the file for itself, the `CALL` is refused, [see below](#lock-mode-and-sharing-of-micro-focus). Everywhere else the file is opened.
- The run-time tunables `intra_process_record_locking` (HRRTRHRTCF0S) and `strict_file_locking` (GUID-0DC41FD2) are TRUE by default, which is what is described here; FALSE is refused.
- Files which have one indexed file open together have its records in memory once, and each has its own position (HRLHLHCPRO01U019). Files for `INPUT` which describe it with other keys or another record length have them each on its own. If something else changed the file on the disk meanwhile, the next `OPEN` reads it anew if all are `INPUT`, and is refused otherwise.
- In COBOL 3.2, Object COBOL 4.1 and the levels up to 10 such an `OPEN` is not checked, and no page tells what happens to the records. It is the point `UFI024`, refused by default at the `OPEN`. `unguaranteed` opens both, each on its own. Two files for `INPUT` are allowed there too.
- Where two relative files are open `I-O` on one path, or two indexed ones of Micro Focus, IBM or ISO 1985, one can delete a record which the other one has read. No page tells the status of `REWRITE` or `DELETE` with sequential access then: it is the point `UFI028`, refused by default at the statement; `unguaranteed` gives 23 and changes nothing. It counts for every dialect but GnuCOBOL, where it is `UFI030`: refused by default, and `measured` gives 00 and changes nothing, as `cobc` 3.2 does ([evidence](../../evidence/README.md#change-of-a-deleted-record)).

The search is in [evidence](../../evidence/README.md#mf-one-path-t0641).

### LOCK MODE and SHARING of Micro Focus

`LOCK MODE`, `SHARING`, `WITH LOCK` of `OPEN`, the phrases for locks of `READ`, `COMMIT` and `ROLLBACK` are executed. For a file which is open once nothing has to be locked, as nobody else can have it open then. Where two files of one run unit are open together, their records are locked, see [below](#locks-for-records-of-micro-focus). For runs at the same time see [below](#two-runs-of-micro-focus-with-one-relative-or-indexed-file). Everywhere else a second `OPEN` which could have the file too, with a lock for each record, is refused where it happens.

What tells how a file is shared is the first of these which is there (HRLHLHCPRO01U019, BKFHFHSHAFS002):

| Clause or phrase | Who else can have the file open |
| --- | --- |
| `SHARING` of the `OPEN` (HRLHLHPDFA07), then `SHARING` of the `SELECT` | `NO OTHER`: nobody. `READ ONLY`: `INPUT`. `ALL OTHER`: all |
| `WITH LOCK` of the `OPEN` | nobody, as with `LOCK MODE IS EXCLUSIVE` |
| `LOCK MODE IS EXCLUSIVE` (HRLHLHPDF209) | nobody |
| `LOCK MODE IS MANUAL` or `AUTOMATIC` | all |
| `LOCKING IS EXCLUSIVE` or `NO LOCKING` with `MS`, but for line sequential files (HRLHLHPDF61F) | nobody |
| `LOCKING IS MANUAL` or `AUTOMATIC` with `MS`, `AUTOLOCK`, `FILESHARE` | as above |
| `RM` (HRCDRHCDIR5R), but for line sequential files | all, as with `LOCK MODE IS AUTOMATIC` |
| none | the table above |

- Both files must allow the other one. "Nobody" holds for two files for `INPUT` too: the second `OPEN` has the status 9/065. In COBOL 3.2, Object COBOL 4.1 and the levels up to 10, which do not look at the files of their own run unit, both are open.
- `OUTPUT`, and `EXTEND` of a relative or indexed file, are always exclusive (HRLHLHPDFA07). With `SHARING WITH ALL OTHER` or `READ ONLY` the table of the same page lets others have such a file. That is the point `UFI025`, refused by default; `unguaranteed` gives 9/065, also between two runs.
- For a line sequential file `LOCK MODE` is documentary (HRLHLHPDF209): the directives and the mode count. So `LOCK MODE IS AUTOMATIC` does not let another one have it, and `LOCK MODE IS EXCLUSIVE` with `AUTOLOCK` does.
- An `EXTERNAL` file is refused at the `CALL` if one program has it for itself (`LOCK MODE IS EXCLUSIVE`, `LOCKING IS EXCLUSIVE`, `SHARING WITH NO OTHER`) and another one does not, as no page tells which counts (HRLHLHPDF409).
- Refused before the run: `SHARING` in the `OPEN` of a line sequential file; `SHARING WITH ALL OTHER` without `INPUT` for a file without `LOCK MODE` (HRLHLHPDFA07); `RETRY`; `LOCKING` of `MS` together with `LOCK MODE`.

The phrases of `READ` (HRLHLHPDFB03 of Visual COBOL 2.3 Update 2); what is not in the table is refused before the run:

| Phrase | Files which can have it | Otherwise |
| --- | --- | --- |
| `WITH LOCK` | `LOCK MODE IS MANUAL`, also with `MULTIPLE` (HRLHLHPDF611) | `COBCH0351` for `EXCLUSIVE` (HRERRHSERR9W) |
| `WITH KEPT LOCK` | `MANUAL` with `LOCK ON MULTIPLE RECORDS` or `ROLLBACK` | `COBCH0352` for one lock (HRERRHSERR9X) |
| `WITH NO LOCK` | `MANUAL`, `AUTOMATIC`, and without the clause `AUTOLOCK` or `RM` | `COBCH0350` (HRERRHSERR9V) |
| `WITH IGNORE LOCK` | indexed files, and relative ones read in sequence | |
| `WITH WAIT` | all but line sequential files | |

- A line sequential file has none of these phrases.
- With `MS` and without `LOCK MODE`, `WAIT` is documentary (HRLHLHDMSO01U915), and `LOCK` is for the relative and indexed files which it shares.
- `COMMIT` and `ROLLBACK` free the locks on records, not those on files (HRLHLHPDF808, HRLHLHPDFB06), so they change nothing for a file which is open once. `ROLLBACK` does not take back what was written, also with `WITH ROLLBACK`, as there is no Fileshare server.

The search is in [evidence](../../evidence/README.md#mf-record-locks).

### Locks for records of Micro Focus

Two relative, indexed or record sequential files of one run unit which are open together on one path lock records against each other, in `run`, in Java and in compiled programs. A `READ`, `REWRITE` or `DELETE` of a record which the other one has locked has the status 9/068 (BKFHFHSHAFS010, BKFHFHSHAFS012). Between two runs record sequential, relative and indexed files have them ([Two runs](#two-runs-of-micro-focus-with-one-relative-or-indexed-file)). The processes of OpenTP1 in `run` have them too, from the same versions on. Each is a run unit of its own (PCBL0114, (9)): `COMMIT`, `ROLLBACK` and `UNLOCK` leave the locks of the others (HRLHLHPDF808, HRLHLHPDFB06, HRLHLHPDFC0A), so `UFI036` is asked only inside one process, and a `READ` which would wait for another process is refused. There are no locks for records for `SORT` or `MERGE` with `USING`: a second `OPEN` which needs them is refused.

Who locks a record, in a file which is open `I-O`; a file open `INPUT` or `EXTEND` locks none:

| Clause or directive | What locks |
| --- | --- |
| `LOCK MODE IS AUTOMATIC` (HRLHLHPDF209) | each `READ` but one `WITH NO LOCK` (HRLHLHPDFB03) |
| `AUTOLOCK`, `FILESHARE` or `RM`, for a file without the clause (HRCDRHCDIR1F, HRCDRHCDIR36, HRCDRHCDIR5R) | the same |
| `LOCK MODE IS MANUAL` | `READ WITH LOCK`, `WITH KEPT LOCK` or `WITH WAIT` |
| `LOCKING` of `MS` (HRLHLHDMSO01U913) | `AUTOMATIC`, the default: each `READ`. `MANUAL`: `READ LOCK`, several records |
| `WRITELOCK` or `FILESHARE` (HRCDRHCDIR7C, HRCDRHCDIR36) | `WRITE` and `REWRITE` too, in a file which locks several records |

What frees it (BKFHFHSHAFS008, BKFHFHSHAFS011, HRLHLHPDF611):

- In a file which locks one record: the next statement for the file but `START`.
- In one with `LOCK ON MULTIPLE RECORDS` or `ROLLBACK`, and with `LOCKING IS MANUAL` of `MS`: only what follows here.
- In both: `UNLOCK` (HRLHLHPDFC0A), `CLOSE`, `DELETE` of the record (HRLHLHPDF80B), and `COMMIT` and `ROLLBACK` for all files (HRLHLHPDF808, HRLHLHPDFB06).

What the other file gets for a locked record:

- `READ` has 9/068 whether it would lock the record or not. The record is in the record area all the same, and `READ NEXT` comes to the same record again. It is an error, neither `AT END` nor `INVALID KEY`; `INTO` moves nothing. No page tells whether the `RELATIVE KEY` gets its number: `UFI037`, below.
- `REWRITE` and `DELETE` have 9/068 and change nothing (HRLHLHPDFB07, HRLHLHPDF80B). `START` does not look at locks (HRLHLHPDFC05).
- `READ WITH IGNORE LOCK` reads the record. So does a `READ` which locks nothing in a program with `NODETECTLOCK` (HRCDRHCDIR2N).
- A `READ` which would wait is refused, as the file which has the lock is in the same run and could never free it: `WITH WAIT` (HRLHLHPDFB03), and with `RETRYLOCK`, which `RM` sets, each `READ` (HRCDRHCDIR5P). `RETRYLOCK` has no effect for these files, whose `READ` has 9/068 as without it; a `USE` for a mode, such as `ON INPUT`, does not name the file:
  - From 2.3 Update 1 on: a file with `FILE STATUS` and a `USE` which names it, in a program with `RM`. All three are needed. Up to level 18 `FILE STATUS` with `RM` is refused, so only programs from 3.0 (level 19) on can have them.
  - In Server Express and up to 2.3: a file without `FILE STATUS`, or with a `USE` which names it.
- Each `READ` goes by the last `RETRYLOCK` or `NORETRYLOCK` before it in the source (HRCDRHCDIR5P, HHBUCHCOMP08). Whose `FILE STATUS` and `USE` count where two programs have the file is ours, as no page tells it ([evidence](../../evidence/README.md)):
  - `GLOBAL`: a `USE` counts if it stands in the program which describes the file, with `GLOBAL` or without. One in a contained program does not count.
  - `EXTERNAL`: `FILE STATUS`, `USE` and the directive of the program with the `READ` count.
- With `MS`, `WAIT` is documentary (HRLHLHDMSO01U915).
- The second byte of the status is the number 68, X"44". Without `FILE STATUS` and a declarative the run ends with `failed with the status 9/068`.

Sequential files (HRLHLHPDF611, HRLHLHPDFB03, BKFHFHSHAFS003):

- A record sequential file open `I-O` locks as the table tells. After 9/068 the next `READ` comes to the same record.
- Two files can extend one file at the same time, and others read it meanwhile, without locks. Each record is written at once and whole, in the order of the `WRITE` statements. A reader which found the end has to close the file before it finds more: its next `READ` has 46.
- The records of a line sequential file are never locked: with `AUTOLOCK` two files can have it open `I-O` and each writes what it likes.
- A file for `INPUT` finds what the other one replaced or added.

Limits:

- **Versions.** The files of one run unit see the locks of each other by the default of `RUNITLOCKDETECT`, which is ON from Server Express 5.0 on, in every Visual COBOL and in the levels from 13 on (HRFLRHEXFH1W). Before that it is OFF, or no page tells it (Net Express 4.0 to 5.1): there the second `OPEN` is refused.
- **What no page tells** is refused by default, only when a statement depends on it. `unguaranteed` goes on with the record free, and for `UFI037` with the item as it was:
  - `UFI033`, at the second `OPEN`: what is locked in a file open `I-O` which only `SHARING` lets others have, without `LOCK MODE IS MANUAL` or `AUTOMATIC`.
  - `UFI034`: whether `READ WITH IGNORE LOCK` locks the record in a file with `LOCK MODE IS AUTOMATIC`.
  - `UFI035`: whether a file which locks one record still has it after another statement for it failed.
  - `UFI036`: whether `UNLOCK` frees the records which another `SELECT` of the run unit has locked on the same path.
  - `UFI037`: whether the `RELATIVE KEY` has the number of the locked record after `READ NEXT` or `PREVIOUS`. It is not asked if the item has that number already.
    - The program goes on after the `READ`, and is refused at the first statement which uses the item before something is put into it. A loop which only reads until the record is free is not refused. A statement which leaves the item as it was, as with `ON SIZE ERROR`, `ON EXCEPTION` of a `CALL` with `RETURNING`, or `UNSTRING` without characters for it, puts nothing there.
    - A use is also one of the group which has the item, such as a `MOVE` of it, `STRING` into the item, `READ` by the key, `START`, and `WRITE`, `REWRITE` and `DELETE` unless the access is sequential, and a `CALL` which passes the item or something before it in its record.
    - The `READ` itself is refused where the uses are not followed: the item is `GLOBAL`, `EXTERNAL`, in the `LOCAL-STORAGE` or `LINKAGE SECTION` or in the record of a file, or its address is taken; a `CALL` passes it `BY REFERENCE`, and a program of the run takes the address of a `LINKAGE` item or has `STICKY-LINKAGE"2"`, or the program can be called again before it came back; or the program has statements for the screen, `XML`, `JSON`, `EXEC CICS`, `EXEC DLI`, `INVOKE` or `USE FOR DEBUGGING`.
- **Records which are not together.** Two files see the locks and the changes of each other only if they have their records in memory together. Where they do not, the second `OPEN` is refused, unless both are `INPUT`:
  - by two hard links to one file. They are found by the device and the number of the file on UNIX, and by the serial number of the volume and the index of the file on Windows. Where Windows does not tell these, as for some network drives, the second `OPEN` is refused unless both only read or the two files were created at different times.
  - for an indexed file which something else changed on the disk after the first `OPEN`, such as a command which the program started.
  - for two of different organizations, such as a relative file beside an indexed or a sequential one.
  - for two sequential files which do not describe the records alike: one of them line sequential, only one with records of variable length, or another length of fixed records.
- **`EXTERNAL` files.** If the programs which have the file lock its records in different ways, no page tells which counts (HRLHLHPDF409, HRLHLHPDF209). While another file has the path open too, the `OPEN` or the `CALL` which brings the second program in is refused.
- **Record length.** A second `OPEN` of a relative or indexed file with another record length, or for an indexed file with other keys, has the status 39 if one of the two can write (HRLHLHPDFA07, HRLHLPDF613U907). This holds while the first is open; for a closed file with other keys see `KEYCHECK` in [options.md](options.md).

What to set in a program is in [the guide](../../using/input/README.md#a-file-which-one-run-opens-twice-micro-focus).

## READ PREVIOUS of Micro Focus

`READ ... PREVIOUS` is executed for relative and indexed files with `ACCESS SEQUENTIAL` or `DYNAMIC`, in every version (HRLHLHPDFB03). `run`, compiled programs and Java do the same. For a sequential file, and with `ACCESS RANDOM`, it is an error, as only format 3 of `READ` has it.

| Before it | What it reads |
| --- | --- |
| `OPEN` | nothing: the `AT END` condition, status 10 |
| `START` | the record which `START` found, or the one before if that record is gone |
| a successful `READ` | the record before that one, by the same key |
| a `READ` with 9/068, as the record is locked | the same record again |
| a `READ` or `START` which found nothing | nothing: status 46 |

- **At the start of the file** the status is 10. Then only `READ NEXT` may follow, and no page tells which record it reads. It is refused by default (`UFI038`); `unguaranteed` reads the first record by the same key. `START` and a `READ` by the key are free ([the guide](../../using/input/README.md#reading-a-file-backwards-micro-focus)). A second `READ PREVIOUS` has status 46, and so has every `READ` in sequence after it.
- **At the end of the file**, after `READ NEXT` had status 10, neither `READ PREVIOUS` nor `READ NEXT` may follow: status 46 (HRLHLPDF613U908). To read back from the last record, use `START` with `LESS THAN OR EQUAL` first, or a `READ` by the key.
- **Duplicates** of an alternate key come in the reverse of their order. Status 02 tells that the next record by that key has the same value (HRLHLPDF613U904). It is the next one for `READ PREVIOUS` too, so the first of the duplicates has 02, and the last one 00.
- **The `RELATIVE KEY`** gets the number of the record. **Locks** and their phrases are as for `READ NEXT` ([Locks for records](#locks-for-records-of-micro-focus)).

## Two runs of Micro Focus with one relative or indexed file

While a run has a file open, relative, indexed or sequential, another run cannot open it, unless both open it `INPUT`: its `OPEN` has the status 9/065, and nothing happens to the file. So no run undoes what another one wrote. Where no lock can be had, the run goes on, with a warning if it writes. `run`, compiled programs and Java do the same, also beside each other.

- Which `OPEN` fails is told by the table of [Two files of Micro Focus open on one path](#two-files-of-micro-focus-open-on-one-path): the rule is for all file connectors, wherever they are (HRLHLHCPRO01U019, BKFHFHSHAFS002, HRLHLHPDFA07, BKFHFHSHAFS012). `SORT` with `USING` fails in the same way.
- It holds for every version. COBOL 3.2, Object COBOL 4.1 and the levels up to 10 do not look at the files of their own run unit, but they do look at those of other run units ([evidence](../../evidence/README.md#mf-two-runs)).
- With `AUTOLOCK`, `FILESHARE`, `MS`, `RM`, `LOCK MODE` or `SHARING` both runs can have the file open, with a lock for each record (HRCDRHCDIR1F, HRCDRHCDIR36, HRLHLHDMSO01U913, HRCDRHCDIR5R, HRLHLHPDF209), for record sequential, relative and indexed files. If only one of the runs has them, the status is 9/065. So it is with `OUTPUT`, and with `EXTEND` of a relative or indexed file, unless these have `SHARING WITH ALL OTHER` or `READ ONLY`: that is `UFI025`.
- With `LOCK MODE IS EXCLUSIVE`, `LOCKING IS EXCLUSIVE` or `NO LOCKING` of `MS`, `SHARING WITH NO OTHER` or `OPEN ... WITH LOCK` a run has the file for itself, also for `INPUT`: the other `OPEN` has 9/065.
- `SHARING WITH READ ONLY` of an `I-O` or `EXTEND` file writes for readers only, and a reader which shares only with readers reads: these do not go together, and neither goes together with a writer shared with all. Each group makes a mark beside the data (`.cobaltite-writes`, `.cobaltite-reads`, `.cobaltite-for-readers`), and a second `OPEN` which finds the mark of a group it may not be beside has 9/065. A reader shared with all goes with any writer shared with all. Where the table allows both and the general rule does not (`OUTPUT`, or `EXTEND` of a relative or indexed file, with `SHARING`), that is `UFI025`. Beside a third run which reads and shares only with readers it is 9/065.
- Record sequential, relative and indexed files can have several runs open together: with `EXTEND` and with `I-O` for record sequential, and with `I-O`, and `INPUT` beside it, for relative and indexed. Both runs need `LOCK MODE IS MANUAL` or `AUTOMATIC`, `RM`, `AUTOLOCK` or `FILESHARE` for that; for a line sequential file only `AUTOLOCK` or `FILESHARE` counts (HRLHLHPDF209, HRLHLHPDF611, HRCDRHCDIR1F).
  - Runs which only read can have it open too, if they have one of these as well; a reader without one has 9/065.
  - For a record sequential file each record goes to the file at once and whole. Those of several runs are in no particular order (HRLHLHPDFB03). For a relative or indexed file each change goes to the entry list of `<name>.cobaltite-records`, and the last run which can write puts them into the data file at `CLOSE`.
  - Where one of them is open `I-O`, records are locked as inside a run, by the same rules ([Locks for records](#locks-for-records-of-micro-focus)): 9/068 for `READ`, `REWRITE` and `DELETE` of a record which the other run has locked (BKFHFHSHAFS010, BKFHFHSHAFS012, HRLHLHPDFB07, HRLHLHPDF80B), and the points `UFI033`, `UFI035`, `UFI036`, `UFI028` and `UFI037` are asked in the run which reaches them.
  - `READ WITH WAIT` (HRLHLHPDFB03), and each `READ` with `RETRYLOCK` (HRCDRHCDIR5P), waits until the other run has let the record go, without a limit ("until no lock is found", HRFLRHEXFH1T), and gives the record as it is then. Which of several runs that wait is next is not told by the pages and is left open. Two runs which wait for each other never end.
  - A run for `INPUT` finds what another one has replaced since, also in records which it had read ahead, and for relative and indexed files the changes in the entries. No run reads a part of a record which another one is writing.
  - So does a file which has its records together with another `SELECT` of the run, also one whose `INPUT` without a clause kept every writer out until its `CLOSE` (HRLHLHCPRO01U019, HRLHLHPDFA07).
  - The second `OPEN` is refused if the two do not describe the records in the same way (for relative and indexed: the keys, the record length, or relative against indexed), for `SORT` with `USING`, for a version without locks for records (`REWRITE` there needs the file alone), and if the programs which have an `EXTERNAL` file differ in what they lock. `SHARING` without `LOCK MODE` on a file open `I-O` beside another run is `UFI033`: refused by default, and `unguaranteed` locks nothing.
- A relative or indexed file of GnuCOBOL, IBM and ISO 1985 takes the same lock, without clauses: one run writes it, or several read it. The status of the `OPEN` which fails is 61 or 93, and with ISO 1985 the run stops: see [the guide](../../using/other-results.md#a-relative-or-indexed-file-which-another-run-has-open). So a run of Micro Focus and one of another dialect keep each other out, each with its own status. Sequential files of these dialects take no lock and look at none: not yet, cobc 3.2 has 61 for them too. Every `OPEN` of every dialect looks once at `<name>.cobaltite-records`: a program which cannot apply pending entries refuses with `has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them`.

How it is done:

- A relative or indexed file is in the memory of the run from `OPEN` to `CLOSE`, which writes it. The run keeps a lock of the operating system meanwhile, on an empty file beside the data, `<name>.cobaltite-lock`; where another run could have the file open too there is also `<name>.cobaltite-shared`. Sequential files can have `<name>.cobaltite-writes` (one writes which others can share), `<name>.cobaltite-reads` (one reads which shares only with readers), `<name>.cobaltite-for-readers` (one writes and shares only with readers), and `<name>.cobaltite-gate` for a moment at `OPEN`. Where another run could write it too, `<name>.cobaltite-records` has the locks for its records and tells how each run has it open; for a relative or indexed file it also has a header and an entry for each `WRITE`, `REWRITE` and `DELETE` (a header with `cobrec2` when it has entries): the changes are kept out of the data file while any run has it open, a killed run leaves them, a half entry at the end is cut off, and the last run puts them into the data file and removes the file, or leaves them to the next run which opens the file `I-O` if it only reads. A killed run also leaves its empty files: nobody has a lock on them, so they keep no run out, and the next run which shares the file in the same way removes them. An `OPEN` which fails keeps no other run out. The last run which has the file open removes them, but not `<name>.cobaltite-records` while it has entries.
- A symbolic link, or another way to write the path, leads to the same lock. `CLOSE` writes the file to which the link leads, and the link stays one, in every dialect.
- Hard links are one file here too, on UNIX (HRLHLHPDFA07):
  - A run which opens the file by another hard link has 9/065 where the table of `OPEN` does not let both have it. The runs find each other by empty files in `/var/tmp`, whose names begin with `cobaltite-` and the device and number of the file.
  - `CLOSE` of a changed relative or indexed file writes it where it is, in every dialect, so all names have the change. A copy made by a hard link changes with it: use a real copy as a backup.
  - Where both runs could have a relative or indexed file open, with `LOCK MODE` for example, the second `OPEN` is refused: use the same name in both programs. Runs which share a sequential file by different names do not see the locks of each other for its records.
  - Before `CLOSE` changes the file where it is, all of the new content is in a copy `<name>.<process>.whole` beside it. If the run is killed or the disk fails in that moment, the copy stays and every `OPEN` of the file is refused until it is used or deleted: [what to do](../../using/indexed-files.md#a-file-which-was-not-written-to-its-end). The same holds for a file in a folder where the run can make no file; the copy is in `/var/tmp` then.
  - Runs with another `/var/tmp` do not find each other by different names: in different containers, in services with `PrivateTmp`, and on different hosts with NFS. If a mark in `/var/tmp` cannot be made or opened, a warning tells it: `other runs are not kept from the file`.
  - A link which is made while a run has the file open counts from the next `OPEN` on. On Windows runs do not find hard links, and `CLOSE` gives the name a new file.
- The system frees the lock when a run ends, also when it is killed. The empty file may stay then, and also when two readers close at the same moment. It keeps nobody out, and the next run removes it.
- If `<name>.cobaltite-records` cannot be used, the lock on the file stays. `I-O` of records takes it alone and is refused beside another run; the others go on together. Each gives a warning.
- A `<name>.cobaltite-records` of a later version, which can have changes that are not in the data yet, is never removed or changed. Every `OPEN` of the file beside it is refused, in every dialect. A valid version 2 side file with pending entries is applied by a relative or indexed program of Micro Focus; a program which cannot apply it refuses, and a data file which fits neither its length and checksum before nor after the entries is refused in every dialect. `OPEN OUTPUT` of a relative or indexed file discards this version's side file, as it empties the data file.
- A run which has the file open by several hard links takes the locks of all these names in one order, so that two such runs do not wait for each other for ever. A run which the system stops in the middle of a `READ` or `REWRITE` keeps the others waiting until it goes on or ends.
- If no lock can be had, the program goes on. An `OPEN` other than `INPUT` gives one warning for each file, which names it and tells that other runs are not kept from it. This is so in a folder where the run cannot make files, on a file system without locks, if the name of the lock would be too long, and if something else has that name or the run cannot open it.
- `OPEN INPUT` without a lock gives no warning, as it loses nothing of what others write. It does not keep them away either, so the reader may see old records, or none, while another run writes.
- `OPEN OUTPUT` without a lock does not empty the file, which another run can have open: `CLOSE` replaces it.
- `CLOSE` writes a new file and puts it in the place of the old one. Where the run cannot make files in the folder but can write the file itself, `CLOSE` writes it in place, in every dialect. This way is not atomic: if it is broken off, the file can have parts of both contents. If the file cannot be written either, `CLOSE` has the status 30 and the file stays as it was.
- Windows does not let a file be replaced which something else has open, such as a virus scanner or, for a program in Java, another run which looks at the file at `OPEN`. `CLOSE` tries again for up to 5 seconds. If the file is still open then, `CLOSE` has the status 30 and the file stays as it was.
- <a id="the-status-of-a-full-disk"></a>The status of a full disk is 9/007 in Micro Focus, the character `9` and a byte with the number 7, for every organization and at each statement which writes (BKFHFHFSTAS008 of Visual COBOL 2.3 Update 2 to 11.0, hfq1742952287070 of 12.0; [the evidence](../../evidence/micro-focus.md#mf-full-disk)). The pages give `WRITE` as their example; that `REWRITE`, `DELETE`, `OPEN` and `CLOSE` have it too is our reading of their general rule. They say the same for the statuses of ANSI'74, but `NOANS85`, which asks for these, is refused here. `INVALID KEY` does not take it, a `USE` procedure does. Without `FILE STATUS` the run ends, and the message has `failed with the status 9/007` (error 007, HRERRHRERR09). In the other dialects it is 34.
- When `CLOSE` has the status 30, or that of a full disk, everything which the run wrote, changed or deleted in the file since `OPEN` is lost, although each `WRITE`, `REWRITE` and `DELETE` had the status 00. So a program has to check the `FILE STATUS` after `CLOSE` too, not only after `WRITE`. With a shared relative or indexed file the changes stay in the entries beside the data file and the next run writes them.
- A relative or indexed file which could not be saved is also told on standard error, once in the run for each file, in every dialect and also for a file which the program left open: `warning: the file F (data) could not be saved, so the changes made to it since OPEN are lost: ...`, with the reason of the system at the end. If another file of the run has the same records open and can write them, it says `lost unless another file of the run which has it open saves them at its CLOSE`. If the program closes the file, the status tells it too. If it left the file open, at the end of the run or at `CANCEL`, no status can tell it: the run ends with `F could not be written` and the exit code 3, for Micro Focus [255](../../using/status.md#a-run-time-error-ends-with-255) (32 on Windows). `run`, compiled programs and Java do the same.
- <a id="open-output-and-folders"></a>`OPEN OUTPUT` of Micro Focus has the status 9/021 if the name is that of a folder, and 9/009 if the folder of the file is not there: the character `9` and a byte with the number 21 or 9 (run-time errors 021 and 009, emrunt of Server Express 2.0). It is so for every organization and in every version. The books do not agree on 021: Server Express and the English contents of Enterprise Developer 7.0, 8.0 and 12.0 call it fatal, the Japanese contents of 6.0 to 11.0 recoverable. With a `FILE STATUS` an I/O error of either kind gives `9` and its number (4.2.2 of emrunt), and that is done. The other dialects give 37 and 30. `OPEN I-O` and `OPEN EXTEND` which would make a file in a folder which is not there have 9/009 too (HRERRHRERR0B; [file statuses](../../using/file-statuses.md)). What a program has to ask for is in [files of Micro Focus](../../using/files.md).
- <a id="writing-through"></a>In Micro Focus, the directive `WRITETHROUGH` (HRCDRHCDIR7D) and `WRITETHRU=ON` of the file handler configuration file (HRFLRHEXFH26) put each change on the disk before its `OPEN`, `WRITE`, `REWRITE` or `DELETE` has ended: "Ensure that all modifications are flushed to disk before the completion of each operation that updates the file" (fhcnfg of Server Express 2.0). On a full disk that statement has 9/007, not `CLOSE`, and its change is not in the file. A `WRITE` which failed so does not move `LINAGE-COUNTER` either. After a `REWRITE` of a sequential file which failed so, it is not known whether the old or the new record is there.
  - For a relative or indexed file each change writes the whole file, as `CLOSE` does; in a shared one the entry in the side file is on the disk before the statement ends, and `CLOSE` writes the data file.
  - `SORT` and `MERGE` are one operation: the files of `GIVING` are written to the disk at their `CLOSE`.
  - `WRITETHRU=ON` under any tag is for all files of the run, and `WRITETHROUGH` in one program is for an `EXTERNAL` file in all of them. Without it a change is written "at a later stage" (yza1742952086742), which at once is too.
- <a id="a-full-disk-and-sequential-files"></a>`WRITE` to a sequential file leaves the record in a buffer, which goes to the disk when it is full and at `CLOSE`, unless other runs can extend the file too. So on a full disk each `WRITE` can have the status 00, and `CLOSE` that of a full disk. Micro Focus describes such buffers too (`WRITETHRU`, HRFLRHEXFH26). Which records are in the file is not known then. In every dialect it is told on standard error, once in the run for each file: `warning: the end of the file F (data) could not be written, so records may be missing in it although their WRITE was successful: ...`. A file which the program left open ends the run as above.

Tests: `apps/cobaltite-cli/tests/two_runs.rs`, those of `run_lock.rs`, `run_records.rs` and `one_path.rs` in `crates/cobaltite-runtime`, and `crates/cobaltite-java/tests/run_records.rs`.

## The run-time configuration of Micro Focus

The run-time configuration file is read when the run starts, before the first statement, by the rule
`run.configuration = "micro-focus"` (HRRTRHRTCF01 of Enterprise Developer 11.0).

Where it is:

- COBCONFIG names it; without
  COBCONFIG it is `$COBDIR/etc/cobconfig` on UNIX (14.2 of cyconf, Server Express 4.0 SP2) and `$COBDIR\cobopt.cfg`
  on Windows (3.5.3 of fhname, Net Express 3.1).
- On Windows, Enterprise Developer and Visual COBOL 2.1 to 5.0 (levels 16 to 20) name it by COBCONFIG_ ("COBCONFIG_
  (Windows) または COBCONFIG (UNIX)", HRRTRHRTCF01 of Visual COBOL 2.3 Update 2 and Enterprise Developer 5.0;
  HRENRHENVV01 of 2.1 to 5.0); from 6.0 COBCONFIG again (HRRTRHRTCF01 of 6.0 to 10.0). COBCONFIG set there is
  refused when the run starts, also beside COBCONFIG_, as no page tells which wins and HODD00COMP says either can
  give a run-time error; where the platform is not known, either variable is refused at those levels. Tests
  `where_the_file_of_2_1_to_5_0_is_hrrtrhrtcf01` of `cobaltite-runtime` and `cobconfig_of_2_x_on_windows_hrrtrhrtcf01`
  of `cobaltite-interp`.
- COBOL 3.2 (`MF:COBOL-3.2`) reads `$COBDIR/cobconfig` instead ("called $COBDIR/cobconfig if COBCONFIG is undefined",
  p. 19 of its System Reference Volume 2, B2433-90046). Its book is of UNIX, so on Windows a file in either place
  is refused. Level 10 alone (`MF:LEVEL-10`) is refused when `$COBDIR/cobconfig` and `$COBDIR/etc/cobconfig` are not the
  same (test `where_the_file_of_cobol_3_2_is_bb243390046_15153_19` of `cobaltite-runtime`, and
  `cobconfig_of_cobol_3_2_bb243390046_15153_19` of `cobaltite-interp`).
- Where the platform is not known, the run is refused only if one of the two is there.
- A COBDIR with several paths is taken as in
  [the file handler configuration](#the-file-handler-configuration-of-micro-focus): the run is refused if one of them has
  the file, and COBCONFIG names it. Tests `a_cobdir_with_several_paths_bb243390046_15153_19` of `cobaltite-runtime` and
  `cobconfig_with_several_paths_in_cobdir_hrrtrhrtcf01` of `cobaltite-cli`.
- A file which is not there is no error (HRRTRHRTCF01).

What it holds:

- Its lines are as HRRTRHRTCF01S001 tells:
  `set tuner=value`, `setenv name value`, `#` comments and blank lines, at most 80 characters; a number with a
  leading 0 is octal and with `0x` hexadecimal (14.3 of cyconf).
- A line which is wrong, or a value out of the range
  of its tuner, stops the run, as COBRT079 does (HRERRHRERR1T), unless `cobconfig_error_report` was set to FALSE
  before it, when the line is left out (HRRTRHRTCF04).
- A name which is no tuner is not told of (14.4 of cyconf), but in COBOL 3.2 (below);
  a tuner written in other letters is refused, as no page tells whether the case counts.
- `setenv` sets the variable
  for the run, over the environment, on UNIX (HRRTRHRTCF01); on Windows, and where the platform is not known, it is
  refused.

Of the 53 tuners of HRRTRHRTCF02, these change what Cobaltite does, and are done by their pages:

| Tuner | Page | What it does |
| --- | --- | --- |
| `cobconfig_error_report` | HRRTRHRTCF04 | FALSE: wrong lines after it are left out |
| `command_line_accept` | HRRTRHRTCF0R | TRUE: the first ACCEPT behaves as ACCEPT FROM COMMAND-LINE, and the first READ of a line sequential file on the standard input gets the command line; those after it read the input (Passing the Command Line, Micro Focus COBOL for UNIX, MPE/iX 5.0). What the pages do not agree on is refused: an ACCEPT of another program, or a READ, after an ACCEPT took it; an ACCEPT, or a READ of another file or opening, after a READ took it; a first ACCEPT into an item which is not alphanumeric; a first READ of a file which is not line sequential |
| `current_year`, `current_month`, `current_day` | HRRTRHRTCF0V, HRRTRHRTCF0U, HRRTRHRTCF0T | the date which `ACCEPT` and the functions get; the others stay those of the computer |
| `current_hour`, `current_minute`, `current_second` | HRRTRHRTCF1A, HRRTRHRTCF1B, HRRTRHRTCF1C | the same for the time |
| `datewarp_dynamic`, `timewarp_dynamic` | HRRTRHRTCF1D, HRRTRHRTCF1N | TRUE: the date or the time goes on from what is set, as the clock does |
| `device_name_detection` | HRRTRHRTCF1S | TRUE, the default: names of devices are devices (device names, above); FALSE: they are names of files |
| `environment_mapper` | HRRTRHRTCF06 | the external file mapper, above; Windows only |
| `filename_quote_char`, `filename_escape_char` | HRRTRHRTCF11, HRRTRHRTCF12 | the quote and the escape of file names, above; NUL as the quote is the point `URR050` |

A date which is not one, such as `current_day=31` with a month of 30 days, or a date or time set in part
dynamically and in part not, is refused, as the pages do not tell what then.

`mainframe_floating_point` (HRRTRHRTCF1I, FALSE by default, native COBOL only) and the environment variable `MAINFRAME_FLOATING_POINT`, which wins over it ("環境変数の設定はチューナーの設定よりも優先されます"; HCOMCMFLTPRUNNING), choose the format of COMP-1 and COMP-2: `true` the hexadecimal format of IBM, any other value IEEE ("「true」以外に設定した場合は、「false」に設定した場合と同じ効果があります", HCOMCMFLTPS006, HCOMCMFLTPS007; cyaenv of Server Express 4.0 SP2).

- Taken: the tuner FALSE, and a variable other than `true`, as IEEE is what the rules of Micro Focus give (NONATIVE-FLOATING-POINT, the default, HRCDRHCDIRBD).
- A `setenv` in the configuration file wins over the environment.
- Not refused when every program of the run was compiled with `NATIVE-FLOATING-POINT`, which makes them IEEE whatever the variable and the tuner say (HRCDRHCDIRBD, HCOMCMFLTPS002, HCOMCMFLTPS007). If one program of the run lacks it, the run is refused as below.
- Refused when the run starts: the hexadecimal format, from the variable `true`, or from the tuner TRUE when the variable is not set. The pages give its range (HCOMCMFLTPS010) and say that the results are "IBMメインフレームと互換性のある" (cyaenv), but they do not tell how the run computes with it, nor what DISPLAY shows of such an item; here the format is fixed when the program is lowered.
- Refused: `TRUE`, `True` and other spellings of `true`, as the pages do not tell whether they count as `true`.
- In JVM COBOL the directive MAINFRAME-FLOATING-POINT chooses the format instead (GUID-1A961A27).

Checked: HRRTRHRTCF1I, HRCDRHCDIRBD, GUID-1A961A27, HRENRHENVV01, BKCYCYAENV, HCOMCMFLPT, HCOMCMFLTPUSING, HCOMCMFLTPS002, HCOMCMFLTPRUNNING, HCOMCMFLTPEVAR, HCOMCMFLTPS005 to HCOMCMFLTPS008, HCOMCMFLTPS010 (Enterprise Developer 11.0) and cyaenv of Server Express 4.0 SP2.

Each of the other 38 tuners was decided
by its page. Those which by their pages change only the speed, the memory, what is traced, logged or
dumped, a debugger, or what is outside the program take any value which their pages allow, and a value which their
syntax does not allow stops the run with COBRT079:

| Tuners | Pages | Why nothing that the run gives changes |
| --- | --- | --- |
| `default_cancel_mode`, `subsystem_cancel_mode` | HRRTRHRTCF0Y, GUID-F8CFC95F | "プログラムの動作については、論理キャンセルでも物理キャンセルでも変わりはありません" |
| `dynamic_dictionary_limit`, `memory_free_check_size`, `memory_strategy`, `shared_memory_segment_size` (from 8192) | HRRTRHRTCF10, HRRTRHRTCF0N, HRRTRHRTCF0O, HRRTRHRTCF18 | memory, and checks of memory which a program here cannot damage; `memory_strategy` takes only the combinations which its page allows |
| `core_filename`, `stackdump_on_error`, `stackdump_filename`, `debug_on_error`, `debugger_command`, `profile_behavior`, `mfpm_logging(option)`, `os_error_log` | HRRTRHRTCF1U, GUID-01F265AD, GUID-416FFB20, HRRTRHRTCF0W, HRRTRHRTCF0X, HRRTRHRTCF16, HRRTRHRTCF1L, HRRTRHRTCF1R | dumps, a debugger, the profiler, traces and the event log of Windows |
| `signal_regime(sig)`, `signal_regime=1`, `reduce_java_signals`, `putenv_interface`, `no_mfredir`, `remote_64bit_access` | HRRTRHRTCF0J, GUID-CB638058, GUID-9725BA66, HRRTRHRTCF1Q, GUID-ECF9AC56 | signals from outside, the options of the JVM, the function which sets the environment, the search for _MFREDIR, remote file systems |
| `lock_mode`, `printer_redirection` | HRRTRHRTCF0C, HRRTRHRTCF0E | how locks are put in the files for other processes, only with FILEMAXSIZE=4; whether printed lines go through the spooler of Windows |
| `keisen_white`, `dbcs_text_enable_clip` | GUID-16C13212, GUID-348A29A9 | colours and pixels in a GUI window of Windows |
| `mfpm_access_cancelled_data`, `mfpm_external_data31`, `entry_point_mapper_alias_exists_error`, `entry_point_mapper_search_order` | HRRTRHRTCF1J, HRRTRHRTCF1K, HRRTRHRTCF1P, HRRTRHRTCF1F | they count only for AMODE programs, which the directive AMODE makes and which are refused, or with the entry point mapper, which is refused below |

`core_on_error` takes 0 and 3, and 131 on Windows: at 1, 2, 129 and 130 the process ends after the core file
without the files being closed, which "データ ファイルが破損されることがあります" says can damage them, without
telling how; 129 to 131 are only for Windows (HRRTRHRTCF0M). These are taken only with their defaults:

| Tuner | Page | Why another value is refused |
| --- | --- | --- |
| `acu_library` | GUID-DD639017 | TRUE loads aculibs, the ACUCOBOL-GT compatible library routines, `C$RERR` and the external items F-ERRNO and the others with extended error information of file operations, which are not done here |
| `ansi_input_mode` | HRRTRHRTCF03 | TRUE reads keystrokes in the ANSI character set of Windows instead of the OEM one; reading keystrokes in either character set of Windows is not done here |
| `arguments_are_initial` | HRRTRHRTCF0P | TRUE gives the arguments which the operating system passes, with a trigger (`run`, `cobrun`) as argument 0 and the main program as argument 1; the page does not tell of a run which is by neither a trigger nor an executable, as a run here is (point `URR051`) |
| `command_line_linkage` | HRRTRHRTCF05 | it works only in a linked executable; the directive COMMAND-LINE-LINKAGE is done. Another value than the default of the platform, FALSE on Windows and TRUE on UNIX, is the point `URR045`. Where the platform is not known, every value is refused, as the default is not known |
| `entry_point_mapper` | HRRTRHRTCF1E | the page does not tell where the names which it maps come from (point `URR046`) |
| `error_on_duplicate_entry_point` | HRRTRHRTCF1T | RTS 119 comes when a program is loaded, and the page does not tell when that is (point `URR047`) |
| `intra_process_record_locking` | HRRTRHRTCF0S | FALSE leaves the sharing and locks of a file open twice in the process to the operating system, which the page does not tell of (point `URR048`) |
| `screen_cols`, `screen_lines` | HRRTRHRTCF0F, HRRTRHRTCF0G | the screen is the terminal's or that of the description of the input; the pages do not tell what 0 is or what happens when the console cannot have that size. Any value is refused, as the default is not one which can be written (points `URR052`, `URR053`) |
| `strict_file_locking` | GUID-0DC41FD2 | the earlier locking and sharing which FALSE gives back are not told of (point `URR049`) |

The configuration is for native COBOL; JVM COBOL reads COBCONFIGJVM, a Java properties
file whose keys no page lists (HRRTRHRTCF01), so Java refuses the run when COBCONFIGJVM is set. The tests
`tuners_of_the_configuration_file`, `where_the_file_is` and `date_and_time_of_the_configuration` of
`cobaltite-runtime` (with `points_of_the_tuners_of_11_0_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11` for the points), `run_time_configuration` and `tuners_no_manual_settles_when_run_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11` of `cobaltite-interp` and `configuration_of_jvm_cobol` of
`cobaltite-java` pin it; the native code does the same as
the interpreter.

<a id="tunables-of-cobol-3-2"></a>

### The tunables of COBOL 3.2

COBOL 3.2 (`MF:COBOL-3.2`) has its own 14 run-time tunables, not the 53 tuners above: "Run-time Tunables" in ch 26, p. 19 of its System Reference Vol 2 (B2433-90046). A name which is not among them, a tuner of later levels too, is refused when the run starts.

- Done as in later levels, whose pages tell the same: `cobconfig_error_report` (FALSE leaves wrong lines after it out) and `command_line_accept` (the first ACCEPT takes the command line).
- Any value which the page allows, as nothing that the run gives changes:

| Tunables | Why |
| --- | --- |
| `dynamic_dictionary_limit`, `dynamic_memory_limit`, `shared_memory_segment_size` (from 8192) | memory; "the behavior of logical and real CANCELs is identical" |
| `isam_block_size` (512, 1024, 2048, 4096) | the nodes of indexed files on the disk, where the indexed files here have a format of their own. p. 19 allows the four values; p. 54 of Vol 2 and the release notes name only 512, 1024 and 4096 |
| `lock_mode` (0 to 2) | how locks are put in the files for other processes |
| `program_search_order` (1 to 3) | each order looks first for a program linked with the run-time system, which the programs of a run here are; they differ only in the folders searched then, and the run here searches none |

- Taken only with their defaults; another value is refused as not done here: `noretry_on_decl` (retrying locked records with RETRYLOCK), `skip_on_lock` (READ NEXT after a locked record with NODETECTLOCK) and `same_proc_excl_detection` (TRUE gives OPENs of the same run unit the checks of other run units, "file locked" 9/065: release notes of 3.2, User Guide pp. 35 and 36, Vol 1 p. 30; these checks inside the run unit are not done here).
- `isam_open_key_check` takes both values, and decides whether OPEN of an indexed file by a program of 3.2 checks its keys.
  - TRUE checks the keys at OPEN, and a conflict gives 39 (rule 6 of OPEN, p. 58, status 39, p. 80, and Fixed File Attributes, p. 85, of the Language Reference; "ISAM Key Check" of the release notes).
  - FALSE, the default, does not verify them at OPEN (p. 19), and no page of 3.2 tells what OPEN and other I/O then do: an OPEN whose keys are not those of the file, or do not match the records, is refused: the point `URR054`, which no level accepts (NOKEYCHECK is `URR055`). Level 10 alone stays a plain refusal, which asks for the product. Where they match, it is as with TRUE.
  - Level 10 alone gives 39 with TRUE, as 3.2 and Object COBOL 4.1 both do; with FALSE such an OPEN is refused, asking for the product. Later levels check the keys whatever the file has (KEYCHECK, HRCDRHCDIR3Z).
  - An indexed file which a Micro Focus program makes records its keys, and a program with other keys gets 39 (HRLHLHPDF209, HRLHLPDF613U907), in `run`, compiled programs and Java. A file without that record gives 39 only where its records contradict the keys, else 00: [indexed files and their keys](../../using/indexed-files.md).
  - `SUPPRESS` of `ALTERNATE RECORD KEY` is executed in every version, in `run`, compiled programs and Java (fhmisc, HRLHLHPDF209), also for records of variable length, for which COBOL/2 1.2 brought it (changes.1 of COBOL 3.2): a record whose key has only the suppressed character is not in the index of the key, and `WRITE` of a second one gives 00. A value of different characters is refused (`UFI057`), and a key without `DUPLICATES` too (`UFI058`): [suppressed values of alternate keys](../../using/sparse-keys.md).
  - `OPEN INPUT REVERSED`, `DELETE FILE`, `START WITH SIZE`, split keys, `ASSIGN TO LINE ADVANCING FILE` and `ASSIGN TO DISK` are executed in `run`, compiled programs and Java (HRLHLHPDFA07, HRLHLHPDF80C, HRLHLHPDFC05, HRLHLHPDF209). `REVERSED` is for record sequential files with records of fixed length, `SIZE` for indexed files. `WRITE` of the relative record 0 gives 9/129. What the pages leave open is refused, by default or at every level (`UFI064` to `UFI067`, `UFI069`): [files](../../using/files.md#file-statements-which-end-the-run).
  - In a run whose first program is of a later level, the file is read by the rules of that level, which have no `isam_open_key_check`. A program of 3.2 there does not know what the file sets, so such an OPEN is refused, and the message says which level read the file.
  - Java refuses every file of 3.2 and of level 10 before running (file-name mapping, above), so it does not reach such an OPEN; compiled programs do what `run` does.
- Taken only with their defaults; another value is the point `URR044` (unspecified behaviour), as the pages do not tell what the run then gives: `command_line_linkage=FALSE` (p. 19; Passing the Command Line, User Guide p. 18) and `long_filenames=FALSE` (p. 19; Vol 1 p. 59 tells "a file status error" for a name too long, with no code).
- The point `URR043`, refused at every level: a name which is no tunable of 3.2, a line other than a comment of more than 80 characters (the page tells 80 only of comments), a comment of more than 80 characters with its line end ("The maximum number of characters permitted in a comment line is 80, including any new-line"), a number which begins with 0 (the page says "integer"; octal and hexadecimal are of 14.3 of cyconf, Server Express 4.0 SP2).
- A value which the syntax of a tunable does not allow ends the run with the line, but without the number COBRT079, as the page gives none ("Any errors detected will be reported and the RTS will terminate").
- On Windows, and where the platform is not known, every line of the file is refused, `set` as well as `setenv`: the book is of UNIX, and tells neither which file 3.2 reads there nor how.
- Level 10 alone (`MF:LEVEL-10`, 3.2 or Object COBOL 4.1) reads each line by both, and refuses one which they read otherwise, asking for the product. Where the platform is not known, the refusal names the platform instead, as 3.2 reads the file only on UNIX.
- Tests: `tunables_of_cobol_3_2_bb243390046_15153_19` and `unchecked_keys_of_cobol_3_2_bb243390046_15153_19` of `cobaltite-runtime`; `tunables_of_cobol_3_2_when_run_bb243390046_15153_19`, `isam_open_key_check_of_cobol_3_2_language_reference_58_80_85` and `cobconfig_of_level_10_without_platform_bb243390046_15153_19` of `cobaltite-interp`; `keycheck-mf32` and `keycheck-on-mf32` of the compile tests; `filename_mapping_of_cobol_3_2_is_not_translated_bb243390044_15145_51` of `cobaltite-java`. The search is in [evidence](../../evidence/README.md#mf-3-2-tunables).

## The file handler configuration of Micro Focus

The file handler configuration file is read when the run starts, after the run-time configuration file, by the same
rule `run.configuration = "micro-focus"`. Options which change what a program sees are taken only with their
defaults; a format of indexed files other than the default refuses, when the run starts, a run which opens an
indexed file.

Where it is (pages of Visual COBOL 2.3 Update 2 unless named):

- EXTFH names it, also when `setenv` of the run-time configuration file sets EXTFH; otherwise it is `extfh.cfg`
  (BKFHFHCNFGU002).
- The pages of 2.3 do not tell where `extfh.cfg` is. Those which do agree: on UNIX `$COBDIR/etc/extfh.cfg`, then the
  current folder (6.1 of fhcnfg, Server Express 4.0 SP2; BKFHFHCNFGU002 of Visual COBOL 8.0); on Windows the current
  folder, then `%COBDIR%\etc\extfh.cfg` (BKFHFHCNFGU002 of Visual COBOL 8.0).
- The first of these which is there counts; none is no error. Where the platform is not known, the run is refused
  only if both of the last two are there.
- A COBDIR with several paths (apart by `;` on Windows, by `:` on UNIX, and by both where the platform is not known): no
  page tells whether the file is looked for in each of them. The run is refused if one of them has `etc/extfh.cfg` and the
  file would count; if none has it, the run goes on as without a COBDIR. EXTFH comes first, so it settles which file
  counts. Quotes around a path of COBDIR, one or several, are not taken as part of its name, except on UNIX; no page tells
  of them. The interpreter, native code and Java agree. Tests `where_the_file_is_bkfhfhcnfgu002` of `cobaltite-runtime`,
  `a_cobdir_with_several_paths_bkfhfhcnfgu002` of `cobaltite-cli` and `where_the_handler_file_is_bkfhfhcnfgu002` of
  `cobaltite-java`.

What it holds:

- Tags in square brackets, which tell which files the options after them apply to (`[XFH-DEFAULT]`, a folder, an
  extension, a name; GUID-040699E3), and options as `NAME=value` (HRFLRHEXFH0P).
- Which files a tag applies to is not decided here: a value which is refused is refused under any tag.
- Refused when the run starts, before its first statement: a line which is neither a tag nor an option (no page tells
  of comments in this file), an option before the first tag (no page tells which files it applies to), and a name
  which is none of the 71 options of HRFLRHEXFH0P and the 6 of striping (BKFHFHCNFGS008), also one of the 71 written
  in other letters. The names and values of the options of striping are in any case ("大文字と小文字を区別しません",
  BKFHFHCNFGS008; `Striping=on` in BKFHFHCNFGS009); no page tells that of the others.

The 77 options, each decided by its page (HRFLRHEXFH0Q to HRFLRHEXFH32, the `GUID-` pages of the list, and
BKFHFHCNFGS008 for striping):

| Options | Taken |
| --- | --- |
| `COMMITFLUSH`, `FASTREAD`, `FILEPOINTERSIZE`, `FSIDXINTEGRITY`, `IDXDATBUF`, `INDEXCOUNT`, `LOADONTOHEAP`, `LOG`, `LOGFILENAME`, `NODESIZE`, `RELDATBUF`, `SEQDATBUF`, `TRACE`, `TRACEFILEEXTEND`, `TRACEFILENAME` (15) | any value: they change only the speed, the memory, traces, logs, Fileshare or how a file is kept on the disk |
| `WRITETHRU` | `OFF`, the default, and `ON` (HRFLRHEXFH26), under any tag for all files of the run: see [writing through](#writing-through). No page tells what another value does, `on` in small letters included, so it stops the run before it starts, in Java too |
| `IDXFORMAT` | `0`, the default, and `8`, which `0` is the same as ("8 と同等", HRFLRHEXFH15); `17` to `21` cannot be under `[XFH-DEFAULT]` (HRFLRHEXFH15) and are refused there; another format is taken, and a run with a statement which opens an indexed file, `OPEN` or `SORT` or `MERGE` with `USING` or `GIVING`, is refused when it starts, before its first statement, unless the program has the directive `IDXFORMAT` and that wins over the file, which [depends on the release](#directives-and-the-file-handler-configuration-file) |
| `IDXNAMETYPE`, `LSFILETERM`, `LSRECDELIM`, `RELRECDELIM` | only the default of the platform (`0`, `ON`, `0D0A`, `0D0A` on Windows; `1`, `OFF`, `0A`, `0A` on UNIX); refused where the platform is not known |
| `C$FORMAT`, `CONVERTSTATUS`, `DATAFILE`, `FILESUFFIX`, `INDEXFILE`, `STRIPE-x` | not at all: they have no default, and what they do is not done here |
| `INTEROP` | `RM`, for programs which open only record sequential files with records of one length; a run which opens another file is refused when it starts ([rm-files.md](../../using/rm-files.md)). `ACU` is refused, and any other value is ignored (GUID-D5474B13) |
| `MAXSTRIPEDIGITS`, `MAXSTRIPEFILES`, `MAXSTRIPESIZE`, `STRIPENAMETYPE`, `STRIPING` (striping, BKFHFHCNFGS008) | only with their defaults, `2`, `16`, `1073741824` (1 GB), `0` and `OFF` |
| `SEARCHONCREATE` | `OFF`, the default, and `ON` under `[XFH-DEFAULT]`, where OPEN OUTPUT looks for the file in the paths of a list (HRFLRHEXFH29, see [Micro Focus mapping](#environment-variables-of-files-for-micro-focus)); `ON` under another tag is refused: "[XFH-DEFAULT] タグの下でグローバルに設定することだけが可能です" |
| the other 43 | only with their defaults, such as `SPACEFILL=ON`, `KEYCHECK=ON`, `LOCKTYPE=0` and `FILEMAXSIZE=8`. What a written `KEYCHECK=ON` does to a program with `NOKEYCHECK` [depends on the release](#directives-and-the-file-handler-configuration-file) |

<a id="directives-and-the-file-handler-configuration-file"></a>
**Directives and the file handler configuration file.** Which one counts depends on the release:

| Releases | `IDXFORMAT` of the program and of the file | `NOKEYCHECK`, and `KEYCHECK=ON` written in the file |
| --- | --- | --- |
| COBOL 3.2 and earlier, levels 13 to 15 | not settled: refused, [UFI050](../../unspecified-behaviour.md#registered-points); with `unguaranteed` the directive | not settled: refused, [UFI051](../../unspecified-behaviour.md#registered-points); with `unguaranteed` the directive |
| Object COBOL 4.1 (level 10) | the directive, but the file if the directive is `"0"` (mgdirs of Server Express) | the same |
| Server Express, level 11 | the file (mgdirs) | the file: other keys give 39 at `OPEN`. Under another tag than `[XFH-DEFAULT]` the run is refused when it starts |
| Net Express, level 12 | the file. This is our choice: it is taken as Server Express of the same generation, as mgdirs of Net Express 5.1 names only Server Express | the same |
| Enterprise Developer, Visual COBOL, from level 16 on | the directive (HRCDRHCDIR3N, HRFLRHEXFH15) | not settled: refused, UFI051, as HRCDRHCDIR3Z and HRFLRHEXFH1C contradict each other |

- The file counts only against a run with a statement which opens an indexed file. With `0` or `8` in both, nothing depends on the order.
- A directive with a format which is not done is refused when the program is checked, also where the file would win.
- `run`, compiled programs and Java do the same. A translated program which Java code starts without its `main` reads the file before its first statement.
- Of the other options Java reads only `WRITETHRU` and `CONVERTSTATUS`.
- Tests: the rows IXF-109 to IXF-111 and from IXF-142 on in `file_cases` of `cobaltite-cli`, and `every_release_has_its_order_of_directive_and_handler_file` of `cobaltite-rules`.

The directive `IDXFORMAT` (HRCDRHCDIR3N) is taken with any integer from 0 to 255 but `"2"`, which cannot be with
`ANS85`. With `"0"` or `"8"` a program runs as without it; with `"21"`, from 2.2 Update 2 on, its
indexed files are kept in the same format as without it, not in that of RM/COBOL, and the error output says so once for
each file; a file with the mark of RM/COBOL is refused at `OPEN` and left as it is. With another format, a program which
opens an indexed file is refused at that statement when it is compiled, and one which opens none runs.

The directive `FILETYPE` (HRCDRHCDIR37 of Visual COBOL 11.0, nip1742952235334 of 12.0) is taken with `"0"`, the
default, and with `"21"`, the files of RM/COBOL, from Enterprise Developer and Visual COBOL 2.2 Update 2 on (the pages
of 2.1 to 2.2 Update 1 have 12 to 255 as reserved). Another value is refused. `FILETYPE"integer"` sets `IDXFORMAT"integer"`
at once: `"0"` sets `IDXFORMAT"0"` and so counts against a file handler configuration file as a given `IDXFORMAT"0"` does
(`filetype-0-extfh-mf`), and a later `IDXFORMAT` changes the format which `"21"` set. `$SET: 任意`: in a program `$SET FILETYPE"0"` changes
nothing, so that a program with it runs as without it, and `$SET FILETYPE"21"` there is refused as `IDXFORMAT"21"` is.

With `FILETYPE"21"` only indexed files have the format of RM/COBOL: "By default, the File Handler handles all sequential
and relative data files, but if you want to handle them through the RM/COBOL file handler, use the INTEROP=RM
configuration option" (GUID-8F9ACEE9, GUID-D5474B13; [what `INTEROP=RM` does](../../using/rm-files.md)). Sequential, line sequential and relative files are
therefore byte for byte those without the directive. Indexed files are kept as with `IDXFORMAT"21"`, with the warning. The page which asks for `FILETYPE"21"` for existing RM/COBOL
files (sjz1742952238557, GUID-DE0AF376) names no organization; the pages which name it are followed. With
`FILETYPE"21"` the statuses of all files are those of RM/COBOL, also where a later `IDXFORMAT` is given: "FILETYPE=21 コンパイラ指令が有効になっている場合は、常に、RM/COBOL ファイル状態コードが返されます" (BKCGCGRMSCS003 of 2.3 Update 1 to 11.0, uxs1742952241456 of 12.0), whatever the organization of the file: [the table](../../using/rm-files.md). In 2.2 Update 2, whose page does not name the directive, `FILE STATUS` with it is refused. `IDXFORMAT"21"` alone does not change the statuses.

An EXTERNAL indexed file whose programs differ in `IDXFORMAT` is refused, as no page tells which program's directive
it is opened with. The interpreter and native code agree:

- With a file handler configuration file whose `IDXFORMAT` is not done here, the run is refused when it starts if one
  program opens the file and one program which describes it has no `IDXFORMAT`, whichever program comes first
  (`extfh-idxformat-external-mf`, `extfh-idxformat-external-first-mf`). A `GLOBAL` file opened only in a program
  inside its own is refused in the same way (`extfh-idxformat-global-mf`).
- A program whose description has another format than the others is refused when it is called, as other differences
  in the descriptions of an EXTERNAL file are (`external-idxformat-differs-mf`). `"0"`, `"8"` and no directive count
  as the same format (`external-idxformat-same-mf`).
- Searched: the EXTERNAL clause (HRLHLHPDF409) refers to the manuals of file handling, and the File Control Entry
  (HRLHLHPDF209) lists only clauses which must be the same; see [the search record](../../evidence/README.md#micro-focus-idxformat-of-external-files).

The JVM translation reads only `WRITETHRU` and `CONVERTSTATUS` of the file handler configuration file yet. The tests `options_of_the_list_hrflrhexfh0p`,
`lines_of_the_file_guid_040699e3` and `where_the_file_is_bkfhfhcnfgu002` of `cobaltite-runtime`,
`index_format_hrcdrhcdir3n` of `cobaltite-interp`, and `extfh-idxformat-mf`, `extfh-idxformat-sort-mf`, `extfh-idxformat-none-mf`,
`extfh-idxformat-given-mf`, the five EXTERNAL and GLOBAL cases above and `extfh-option-mf` of the compile tests of `cobaltite-cli` (the interpreter and native
code) pin it.

## What can be executed

| | State |
| --- | --- |
| `MOVE`, `INITIALIZE`, `SET` | ✔ `INITIALIZE` of a group with `OCCURS DEPENDING ON`: Micro Focus from 7.0 on sets all occurrences there can be, and refuses it with `ODOSLIDE` (HRLHLHPDF90B); from Net Express 4.0 to 6.0 it sets those up to the count, and with `ODOSLIDE` it is `URR059`; before that, and for IBM and X3.23-1985, it is refused ([who is affected](../../using/initialize-depending.md)). `INITIALIZE REPLACING` with an item after `BY` for such a group is only for Micro Focus from 7.0 on. For Micro Focus also with `FILLER`, `VALUE` and `DEFAULT` (HRLHLHPDF90B), not yet for a group with pointers, object references or bit data items. Java refuses these three phrases, as its translation of `INITIALIZE` only sets zero and spaces yet. For the other dialects not yet. `INITIALIZE` finds the subscripts and the reference modification of all its operands once, before the first item is set, for Micro Focus, IBM, X3.23-1985 and RM/COBOL ([guide](../../using/move-subscripts.md#initialize)). GnuCOBOL finds them again for each item: with an item after `BY` as cobc 3.2, not yet so with a literal. `SET` takes what it sends once, before the first receiver, but for GnuCOBOL, and finds the receivers by the page of each form ([guide](../../using/move-subscripts.md#set)). For Micro Focus and IBM it stops where what is sent shares storage with a receiver ([`URR061`](../../using/overlapping-operands.md#when-set-shares-storage)). Not yet for IBM: the subscript of before the statement for a receiver behind `ADDRESS OF` the record which that subscript is in. |
| `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE` with `ROUNDED`, `ON SIZE ERROR` | ✔ for Micro Focus (and RM/COBOL), a size error without `ON SIZE ERROR` whose value the manual leaves undefined ends the program; `HOSTARITHMETIC`, `TRUNC` and items which hold their bytes are executed as their pages say ([semantic-rules.md](../../execution/semantic-rules.md#micro-focus)) |
| `IF`, `EVALUATE`, `PERFORM`, `GO TO`, `EXIT`, `CONTINUE`, `STOP RUN`, `STOP` with a literal, `GOBACK` | ✔ |
| `CORRESPONDING` for `MOVE`, `ADD` and `SUBTRACT` | ✔ not if one of the items has a name which is there more than once, nor if one of the moves is not permitted |
| `ALTER` | ✔ not of a `GO TO` with `DEPENDING ON`, which cobc 3.2 allows. For IBM and the standard, sections from 50 are as at first each time control comes from a section with another number, except when it comes back from a `PERFORM` in them. For GnuCOBOL they stay as they were. For IBM, ALTER in a program with `RECURSIVE` and in a method is refused before the run (Enterprise COBOL 6.4 Language Reference, p. 317) |
| `STRING`, `UNSTRING`, `INSPECT` | ✔ `STRING` and `UNSTRING` evaluate subscripts, reference modification, lengths and functions once at the beginning for IBM, ISO 1985 and Micro Focus, and as cobc 3.2 for GnuCOBOL; `INSPECT TALLYING` likewise, and for RM/COBOL as for IBM ([guide](../../using/string-subscripts.md)). The item of `INSPECT TALLYING` can be a function. `INSPECT` with `TRAILING`: Micro Focus from level 16 (HRLHLHPDF90C, format 5) and GnuCOBOL; not that of RM/COBOL 12, whose `BEFORE` and `AFTER` count from the end; for Micro Focus not `STRING` into a group, a `POINTER` too small for the text, nor `DELIMITER IN` and `COUNT IN` without `DELIMITED BY`, which its manual forbids; for IBM, ISO 1985 and RM/COBOL what their pages forbid, and for ISO 1985 and RM/COBOL no part of an item as the target of `STRING` or the sender of `UNSTRING` ([what to change](../../using/strings-functions.md)). `UNSTRING` of a function: Micro Focus, IBM, ISO 1985 and GnuCOBOL; into a number of any `USAGE`: Micro Focus and GnuCOBOL. Operands which share storage are refused by default for Micro Focus and IBM, as their manuals call the result undefined (`URR061`, HRLHLHDPF60RU031, also `MOVE`, arithmetic, `INITIALIZE`, `INTO` and `FROM`; on IBM only, also `INSPECT TALLYING` whose inspected item shares storage with a text after `BEFORE` or `AFTER` (identifier-4), though neither is changed, Enterprise COBOL 6.4 Language Reference, PDF p. 387; [which go on](../../using/overlapping-operands.md)) |
| `SEARCH`, `SEARCH ALL` | ✔ not with a `WHEN` without statements, nor `VARYING` the item with the number of occurrences |
| `DISPLAY` | ✔ for Micro Focus not of `COMP-X` with a sign, nor of `COMP-3` with a sign with [directives of the mainframe, or its dialects before 4.0](../../using/numbers.md#comp-3-with-directives-of-the-mainframe) (`UDT078`) |
| `CALL`, `CANCEL`, nested programs, `LOCAL-STORAGE` | ✔ between the given sources, others as described by `--input`; an item of the section without `VALUE` which is used is told ([LOCAL-STORAGE without a value](../../using/other-results.md#local-storage-without-a-value)) |
| Parameters of the first program | ✔ as described by `--input`, also as `PARM` |
| `ENTRY` of Micro Focus | ◐ in an outermost program, after the program itself was called, also with `USING`; not with another call convention than the header, nor when control comes to it from the statement before it, see [mfunit.md](../../execution/mfunit.md#entry) |
| `BY VALUE` and `RETURNING` in `CALL` and in the header of the `PROCEDURE DIVISION`, `OMITTED` | ◐ see [below](#by-value-and-returning) |
| The omitted-argument condition `IS OMITTED` | ◐ by the rules of Micro Focus and GnuCOBOL, see [above](#the-omitted-argument-condition) |
| The instance-of condition `IS INSTANCE OF` of Micro Focus | ◐ of classes written in COBOL and of the class library, see [oo-micro-focus.md](oo-micro-focus.md#the-instance-of-condition) |
| Sequential and `LINE SEQUENTIAL` files, records of different lengths, `FILE STATUS` | ✔ for Micro Focus with the headers which its manual describes, but without the time when the file was made. Short records take 8 bytes with their header, as we read it. On a full disk `CLOSE` can fail after each `WRITE` had 00: [how it is told](#a-full-disk-and-sequential-files) |
| Indexed files, with alternate keys | ✔ kept as sequential files; those of other products are not read |
| Relative files | ✔ kept as GnuCOBOL does it |
| `SORT` and `MERGE` for files, `RELEASE`, `RETURN` | ✔ `SD` with `RECORD VARYING DEPENDING ON` too (HRLHLHPDF40I), except for GnuCOBOL. Not in the declaratives nor in a procedure of `SORT` or `MERGE`, and no file twice in `MERGE`, except for GnuCOBOL ([who is affected](../../using/sort-files.md)) |
| `SORT` for tables | ✔ |
| `SORT-RETURN` | ✔ for IBM not with 16 in it where the manual does not tell what happens |
| `COLLATING SEQUENCE` of the program, `SORT` and `MERGE` | ✔ not `EBCDIC`, and not for indexed files |
| `LINAGE`, `LINAGE-COUNTER`, `WRITE` with `END-OF-PAGE` | ✔ not for `EXTERNAL` files, nor can such a file be read, or the program change `LINAGE-COUNTER` |
| `RECORD CONTAINS`, also with other lengths than the records have, and with a constant for the number | ✔ |
| `RECORD DELIMITER`, `PADDING CHARACTER`, `VALUE OF`, `LABEL RECORDS` | ✔ `RECORD DELIMITER` of Micro Focus from 4.0 on is refused where it names another kind of file: [`UFI053`](../../using/record-delimiter.md) |
| `VALUE OF FILE-ID` | ✔ [names the file](../../using/file-id.md) for Micro Focus, and for RM/COBOL beside a device alone; elsewhere the name in `ASSIGN` counts. Not with `ASSIGN TO PRINTER` alone |
| `CODE-SET` | ✔ only for an alphabet with the characters of ASCII |
| `SAME RECORD AREA` | ✔ |
| `CLOSE` with `LOCK`, `REEL`, `UNIT` and `NO REWIND`, `OPEN` with `NO REWIND` | ✔ there are no tapes, so `REEL` and `UNIT` leave the file open, and the `FILE STATUS` is 07 |
| `OPTIONAL` files | ✔ |
| Switches: `UPSI-0` to `UPSI-7`, for GnuCOBOL also `SWITCH-0` to `SWITCH-36` | ✔ at first off, or as told by `--switches` or `--input` |
| Names for devices in `SPECIAL-NAMES`, for `DISPLAY`, `ACCEPT` and `ADVANCING` | ✔ not `SYSPUNCH`. With `ADVANCING`, IBM has only `C01` for the next page and `CSP` for the same line here, as the others depend on the printer; for GnuCOBOL all of them go to the next page; for Micro Focus `C01` to `C12`, `S01` to `S05` and `CSP` act as `AFTER ADVANCING 1 LINE` |
| Concatenation expressions (`&`) | ◐ of literals and constants of level 78, for Micro Focus and GnuCOBOL: one literal with their values one after the other, with a figurative constant as one character of the class of the others; not of alphanumeric and national literals together, of numbers, or with a figurative constant with `ALL`, and for Micro Focus not with more than 160 characters (HRLHLHCLANU014F006; cobc 3.2 takes more, also with `-std=mf`). Those with other operands are of managed COBOL, and refused with the reason: it converts an operand which is no string by `ToString` or `toString` (GUID-CF8F85BD of Visual COBOL 8.0, the only version which says so), and what that gives for a `PIC X` item, with or without its trailing spaces, or for a number, no Language Reference of Visual COBOL or Enterprise Developer 3.0 to 11.0 tells; the older ones have only literals. These are parsed, and their names checked |
| `CLASS` in `SPECIAL-NAMES` | ✔ characters are those of ASCII, and so are their numbers |
| `NUMERIC SIGN` in `SPECIAL-NAMES` | ✔ for the items without a `SIGN` clause, of their own or of a group they are in. cobc 3.2 takes only `TRAILING SEPARATE`; the others are not refused for GnuCOBOL |
| `READ PREVIOUS` | ✔ for the relative and indexed files of [Micro Focus](#read-previous-of-micro-focus), and for the indexed files of GnuCOBOL, see above |
| `LOCK MODE`, `SHARING`, `UNLOCK` and the phrases for locks | ◐ for GnuCOBOL, where they do nothing, and for Micro Focus, for files which are open once ([LOCK MODE and SHARING](#lock-mode-and-sharing-of-micro-focus)) and between relative and indexed files of one run unit ([Locks for records](#locks-for-records-of-micro-focus)) |
| Debugging lines, `USE FOR DEBUGGING`, `DEBUG-ITEM` | ✔ for IBM only for procedures, as in its manual. For GnuCOBOL and the standard also for items and files, but not where cobc leaves out an item: what `STRING`, `UNSTRING`, `INSPECT`, `ACCEPT`, `CALL`, `INTO` and `ADD` or `SUBTRACT CORRESPONDING` change, unless it is `ALL REFERENCES`; and with that in `INTO`, `FROM`, `RELEASE`, the keys of `SORT`, and the phrases of `PERFORM` other than `UNTIL`. Nor for a part of an item, nor in other declaratives |
| Declaratives for errors of files: `USE AFTER ERROR` | ✔ also for the files of `USING` and `GIVING` of `SORT` and `MERGE` (HRLHLHPDFC04, HRLHLHPDFA01; Enterprise COBOL 6.4 Language Reference, p. 453; X3.23-1985, XI-11 and XI-19), except for GnuCOBOL. When the procedure comes back, for Micro Focus `SORT` goes on after an `OPEN` or `CLOSE` which failed, with 16 in `SORT-RETURN` up to the next record (16 with no record left is refused by default, `UFI060`), and both go on after a `WRITE` beyond the boundaries of the file; else it is refused by default (`UFI043`). For the others the run ends there, or for IBM the `SORT` with 16 in `SORT-RETURN` ([SORT](../../using/sort-files.md)). An `OPEN` of a file open in another mode with a `USE` for each of the two modes is refused by default too (`UFI044`). One for `INPUT`, `OUTPUT`, `I-O` or `EXTEND` is for the files which are open in the mode or being opened in it, but not for one which another `USE` names (X3.23-1985, VII-51); with GnuCOBOL also after `CLOSE`. The program with the statement comes first, then the `GLOBAL` ones of each program around it (X-34) |
| Reports: `REPORT SECTION`, `INITIATE`, `GENERATE`, `TERMINATE`, `SUPPRESS`, `USE BEFORE REPORTING` | ✔ those of COBOL 85, not `CODE`, `GLOBAL` and what later standards have, such as `PRESENT WHEN`, `OCCURS`, several columns and expressions for `SOURCE`. The program cannot change `LINE-COUNTER`. [`GENERATE` with the name of a report](../../using/report-totals.md) needs at most one DETAIL, except for IBM and GnuCOBOL. The [report-name qualifies](../../using/report-totals.md#two-reports-with-the-same-names) a group and an item with `SUM`, except for GnuCOBOL. For GnuCOBOL less, see above |
| Other declaratives, `GO TO` out of one | ✘ |
| `ACCEPT` from the standard input, the date and the time | ✔ also as described by `--input`. For IBM and the standard an item with more than 80 characters gets several lines, as records of 80 characters, except `FROM CONSOLE` |
| `ACCEPT` and `DISPLAY` for the screen, `SCREEN SECTION` | ◐ for Micro Focus, with the window syntax of ACUCOBOL-GT, and for GnuCOBOL, see [Micro Focus](screens.md#the-screen-of-micro-focus) and [GnuCOBOL](screens.md#the-screen-of-gnucobol) |
| `ACCEPT` and `DISPLAY` for the command line and the environment | ✔ for GnuCOBOL and Micro Focus, see [above](#the-command-line-and-the-environment) |
| The communication module: `CD`, `RECEIVE`, `SEND`, `ENABLE`, `DISABLE`, `PURGE`, `ACCEPT MESSAGE COUNT` | ✔ for the COBOL 85 standard, and in the same way for GnuCOBOL, as cobc 3.2 does nothing for them; ✔ for Micro Focus up to level 12, the parts of 1985 with `COMS85`; ✘ for IBM, which does not have it; ✘ for Hitachi (its `CD` is the data communication function of OpenTP1, 3021-3-605-60 ch. 8) and Fujitsu (B1WD-3304-05ENZ0 ch. 2), which do not have it either. See [communication.md](../../execution/communication.md) |
| All intrinsic functions of COBOL 85 | ✔ |
| `ABS`, `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `COMBINED-DATETIME`, `CONCATENATE`, `DATE-TO-YYYYMMDD`, `DAY-TO-YYYYDDD`, `DISPLAY-OF`, `E`, `EXP`, `EXP10`, `FORMATTED-CURRENT-DATE`, `FORMATTED-DATE`, `FORMATTED-DATETIME`, `FORMATTED-TIME`, `FRACTION-PART`, `HEX-OF`, `HEX-TO-CHAR`, `HIGHEST-ALGEBRAIC`, `INTEGER-OF-FORMATTED-DATE`, `LOWEST-ALGEBRAIC`, `NATIONAL-OF`, `NUMVAL-F`, `PI`, `SECONDS-FROM-FORMATTED-TIME`, `SECONDS-PAST-MIDNIGHT`, `SIGN`, `STORED-CHAR-LENGTH`, `SUBSTITUTE`, `SUBSTITUTE-CASE`, `TEST-DATE-YYYYMMDD`, `TEST-DAY-YYYYDDD`, `TEST-FORMATTED-DATETIME`, `TEST-NUMVAL`, `TEST-NUMVAL-C`, `TEST-NUMVAL-F`, `TRIM`, `YEAR-TO-YYYY` | ✔ for dates, times and digits which are not valid the program ends with an error, where GnuCOBOL gives spaces or 0 |
| The subscript `ALL` for functions with any number of arguments, such as `SUM(T(ALL))` | ✔ also with `--dialect GC`, though cobc 3.2 does not have it |
| `DISPLAY` of a function which gives a number | ✔ for GnuCOBOL; the manual of IBM does not have it |
| Other intrinsic functions | ✘ |
| `DISPLAY`, `COMP`, `COMP-3`, `COMP-5` and edited items | ✔ |
| `BINARY (n)`, `COMP-5 (n)` and the like of Micro Focus, with n bytes, or with `IBMCOMP` those of the next word (2, 4, 8 or 16) | ◐ where the bytes hold every value of the picture, as any other binary item; with fewer bytes no page tells what happens to a number which does not fit (HRLHLHPDF40Q); a text (alphabetic, alphanumeric or edited) in a group with a number is `DISPLAY` |
| Level 78 constants of Micro Focus with expressions | ◐ integers and constants described before, a `GLOBAL` one of a program around too ([UDT077](../../unspecified-behaviour.md#registered-points) where the program has one of the name behind it), from left to right, or with `LEVEL78-PREC` in the order of arithmetic expressions ([options.md](options.md#level78-prec)); from 11.0 on also `**`, `B-AND`, `B-OR` and `B-XOR`, but not `B-NOT`; `LENGTH OF` and `SIZE OF` an item without `OCCURS`, a group only when the next item has completed it ([guide](../../using/data-descriptions.md#the-length-of-a-group)), or a literal (worked out also where a `PICTURE` after the constant needs it, as `PIC X(L)`, if the item is complete there; test `length_of_an_item_in_a_picture_hrlhlhpdf40r`), and `NEXT` and `START OF` an item in the `LINKAGE SECTION` or in an `EXTERNAL` record, where they count from its level 01 item (HRLHLHPDF40R, HRLHLHEXAM0B). Elsewhere they count from the start of the `DATA DIVISION`, and where its records lie is not told, so only the difference of two such offsets in one record is worked out, as `NEXT - START OF R` (a record is laid out all the same; `widget.cbl` of Personal COBOL 1.1); nor is it told whether `LENGTH OF` an item with `OCCURS` is that of one occurrence. These are refused where the constant is used, also in a PICTURE, OCCURS or VALUE clause, as the points UDT047 and UDT048 of the registry (test `constants_with_offsets_outside_linkage_and_lengths_of_tables_are_points_udt047_udt048_hrlhlhpdf40r`). `DATE-COMPILED` is the date the compilation started, as YYYYMMDD (HRLHLHPDF40R of 5.0 to 11.0): here the date of the analysis, which `run`, `java` and the compiler do first, or that of the environment variable `SOURCE_DATE_EPOCH` (seconds since 1970, in UTC) when it is set; the index cache keys a unit that uses it by that date (test `date_compiled_in_a_constant_hrlhlhpdf40r`); strict mode reports it before 5.0, as the pages of 3.0, 4.0 and 2.3 Update 2 do not have it (test `micro_focus_date_compiled_in_a_constant_from_5_0_hrlhlhpdf40r`) |
| `B-AND`, `B-OR`, `B-XOR`, `B-EXOR` and `B-NOT` of Micro Focus in arithmetic expressions | ◐ with `COMP-5` and `COMP-X` items of up to 8 bytes without a sign and numeric literals; other operands are refused, as the page does not allow them or no page tells their bits ([guide](../../using/bitwise.md)); refused with `ARITHMETIC"OSVS"` |
| `COMP-1`, `COMP-2` | ✔, but not where a function needs an integer, nor with `REMAINDER`, nor with `ROUNDED` for GnuCOBOL |
| National items, `PIC N` | ◐ only for IBM, see [above](#executing-programs); for Micro Focus refused with the reason, see [there](national-dbcs.md#national-and-dbcs-items-of-micro-focus); other dialects refused with the option they need or because they have none, see [there](#national-and-dbcs-items-of-other-dialects) |
| DBCS items, `PIC G` | ◐ for IBM only what does not depend on their code page; for Micro Focus with the directive `DBCS`, in the code page of the source (Shift_JIS or EUC-JP), with the refusals listed [there](national-dbcs.md#national-and-dbcs-items-of-micro-focus) |
| `PIC U` | ✘ refused with the pages of its three forms (IBM: always UTF-8, see [there](#national-and-dbcs-items-of-other-dialects)); Micro Focus from 6.0 (level 21) with its pages, below that as not in the version, see [there](national-dbcs.md#utf-8-items-of-micro-focus) |
| `DYNAMIC LENGTH`, for `PIC X` and `PIC U` | ✘ refused in every dialect, with the page: the length of such an item varies at run time, from zero to its `LIMIT`, and so does that of a group which holds one (IBM: Enterprise COBOL 6.4 Language Reference, pp. 177, 195–196; Micro Focus: GUID-281996F7 of Visual COBOL 7.0 to 12.0; Hitachi: COBOL2002 言語 拡張仕様編 3021-3-605-60, 22.5.1, p. 435; others: ISO/IEC 1989:2014, 13.18.19). They have no layout, and `check` reports `check.layout.length`. cobc 3.2 has no such clause (a syntax error with every `-std`). Test: `crates/cobaltite-interp/tests/dynamic_length.rs` |
| `L(1:N)` beyond an item of the LINKAGE SECTION, for Micro Focus | ✔ to the end of the level 01 of the argument, or of the storage at the address; with `SSRANGE"2"` or `"3"` to the end of the item ([who is affected](../../using/directives.md#ssrange)); in Java only where the called program is translated with its callers |
| Pointers, `ADDRESS OF`, `ALLOCATE`, `FREE`, `BASED` | ◐ see [above](#pointers) |
| Subscripts of Micro Focus with `BOUND`, `NOBOUND` and `BOUNDOPT` | ✔ by the whole table, or as far as the record or parameter goes ([who is affected](../../using/table-bounds.md)); in Java with `BOUND` not yet where the table is a Java array, nor beside `ALL` in a function |
| `OCCURS DEPENDING ON` at the end of a group | ✔ with a value from the first number of `OCCURS` to the second; for Micro Focus also 0 for `1 TO`, for GnuCOBOL any from 0. Any other ends the run; a smaller one from 0 on can be accepted (`URR060`) ([who is affected](../../using/occurs-count.md)). A table outside of the `LINKAGE SECTION` whose number is a group which has that table is refused before the run, also if no statement uses it: `A is not an integer` (HRLHLHPDF40F) |
| `OCCURS DEPENDING ON` with something after it or within a table | ✔ for IBM: what is after it moves with the number of occurrences, and occurrences are as long as what is in them. With `-std=ibm` of GnuCOBOL only with something after it, and not with `REDEFINES` in the record, as cobc 3.2 does not find the items then. For Micro Focus with `NOODOSLIDE` each group with the table has all occurrences where something follows the table in the record (HRLHLHPDF40F, [who is affected](../../using/occurs-count.md)), and a table with `DEPENDING` in another one needs `ODOSLIDE`. Not for the others: cobc refuses it with `-std=default`, and is not consistent with `-std=mf`. Not where the record also has `SYNCHRONIZED` binary items, nor in `RENAMES`, as keys of a file, in reports, or with the subscript `ALL`. `INITIALIZE` of such items is an error for IBM. A table whose number is in the same element of the outer table is refused before the run where a statement uses it, for Micro Focus with `ODOSLIDE`: `N cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON` (Enterprise COBOL 6.4 Language Reference, PDF p. 233; HRLHLHPDF40F). For IBM and RM no element of any table can be the number, and for GnuCOBOL none with a subscript: `N(2) cannot have a number of occurrences, as it is an element of a table` (RM/COBOL 12 Language Reference, message 0438, PDF p. 527). cobc 3.2 with `-std=ibm`, `mf` and `rm` takes a number in the same element without a subscript; Cobaltite not yet |
| `OCCURS UNBOUNDED` | ◐ for Micro Focus from 3.0 on (HRLHLHPDF40F), IBM from 5.1 on (Enterprise COBOL 6.5 Language Reference, pp. 208–210) and GnuCOBOL (measured), with `run`, `compile` and `java` ([guide](../../using/occurs-unbounded.md)): in the `LINKAGE SECTION`, as a parameter or by `SET ADDRESS OF`. The storage is that of the argument or the address, and what goes beyond it ends the run. As the pages say, not `BY CONTENT`, after `RETURNING`, in `ALLOCATE` and `JSON PARSE`, nor as the argument of a function other than `LENGTH` (for IBM also `BYTE-LENGTH`). Refused as not yet: such a table in another one, `INITIALIZE` and `XML PARSE` of the group; in Java also two such tables in one record, `SORT` of the table, the subscript `ALL` in a function of characters, a part whose length can be 0 with `SSRANGE"3"`, methods and `INVOKE`. For Micro Focus something after the table needs `ODOSLIDE`, and a group which has the number of occurrences in it is a receiver only if the point `URR069` is accepted: it would have its maximum length, and has none ([`types.unbounded-receiver`](../../execution/semantic-rules.md)) |
| `GLOBAL` data, files and declaratives | ✔ |
| `EXTERNAL` data | ✔ for IBM and Micro Focus not with a `VALUE`; a longer record which `REDEFINES` it only for Micro Focus |
| `EXTERNAL` files | ✔ if all programs describe them in the same way (how they [share their path](#two-files-of-micro-focus-open-on-one-path) can differ), and the items with their names, keys and lengths are `EXTERNAL` as well |
| `EXEC SQL`, also `PREPARE`, `EXECUTE` and cursors | ◐ only with `--input`, which has [what it gives](../../using/input/sql.md#sql); also `SELECT` from `FINAL TABLE (INSERT ...)` of Db2, whose inner host variables are sent (SQL Reference SC27-8859-02, p. 1055) |
| `FETCH` of several rows or not of the next one, `INSERT`, `UPDATE`, `DELETE` of several rows, tables as host variables | ◐ [with `--input`](../../using/input/sql.md#several-rows-and-not-the-next-one) |
| `DESCRIBE`, `PREPARE ... INTO` | ◐ for the `SQLDA` of Db2, without `INPUT` and labels |
| `OPEN`, `FETCH`, `EXECUTE` with a descriptor | ◐ for the `SQLDA` of Db2 with pointers, with the `SQLTYPE` 448, 452, 454, 456, 480, 484, 492, 496, 500 and 504, with OpenESQL also + 8192 for a COMP item and + 4096 for a COMP indicator ([order of bytes](../../using/input/openesql.md#sqlda-order-of-bytes), points `USQ142` and `USQ143`), the length for 448 and 456 being COMP-5 from Server Express 2.0 on and the point `USQ143` before it and with 8192; host-variable arrays for a rowset of `FETCH` and for `EXECUTE` with `FOR n ROWS`. Compiled programs refuse 480 of IBM, which is hexadecimal |
| Result sets of procedures | ✘ |
| `EXEC CICS` | ◐ only with `--input`; the [common commands](../../execution/cics.md#commands). Tasks which `START` starts are executed one after the other, in an order which is Cobaltite's own, as the API reference leaves it to CICS. Commands for files and queues with `SYSID` of a remote system of the description are shipped to its files and queues; `START` there is only written; `LINK` and `CANCEL` there are refused ([function shipping](../../execution/cics.md#function-shipping)). Containers take code pages by IANA name or CCSID and `CONVERTST(NOCONVERT)`; data whose CCSID would change is refused, except between the UTF-16 CCSIDs 1200, 1201 and 1202 ([conversion of containers](../../execution/cics.md#conversion-of-containers)). With `CHARSET"EBCDIC"` only the commands whose characters are names and texts which CICS sets run, with the EIB in EBCDIC, and `LINK` and `XCTL` to programs which only the description tells of, whose values are put converted to EBCDIC; the rest is refused ([CHARSET"EBCDIC"](../../execution/cics.md#charsetebcdic)) |
| `EXEC DLI`, `CALL 'CBLTDLI'`, `CALL 'AIBTDLI'` | ◐ only with `--input`, which has the PCBs, the databases and the messages; the [common calls and commands](../../execution/dli.md#calls-and-commands) |
| `JSON GENERATE`, `XML GENERATE` | ◐ for IBM, Micro Focus and GnuCOBOL, see [XML and JSON](#xml-and-json) |
| `JSON PARSE`, `XML PARSE` | ◐ for IBM and Micro Focus; cobc 3.2 does not have them |
| Object-oriented COBOL: classes, methods, `INVOKE`, object references | ◐ for IBM, of classes written in COBOL, see [above](#object-oriented-cobol-of-ibm); for Micro Focus, of classes written in COBOL and their class extensions, with Base, Behavior and some of CharacterArray, ByteArray, Dictionary, IdentityDictionary, SystemDictionary, SymbolTable, CobolComp5Association, Bag, Array, OrderedCollection, SortedCollection, ValueSet, IdentitySet, COBOLComp5, SignedCobolComp5, cobolcompx, cobolpicx, CobolPicX32, PicXToObject, Callback, entryCallback, ExceptionManager, Filename and event of the class library, by Server Express 2.0, see [above](oo-micro-focus.md#object-oriented-cobol-of-micro-focus) |
| `RECURSIVE` | ✔ for IBM, but not with pointers. For Micro Focus a program with a `LOCAL-STORAGE SECTION` is recursive, and so are the programs in it; one with `RECURSIVE` and without that section is refused, as the manual tells both that it is recursive and that only a program with a `LOCAL-STORAGE SECTION` can be called again (HRLHLHPDFX02, HRLHLHPDF306) |
