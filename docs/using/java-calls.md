# What a CALL brings back in translated Java

Which programs give another result after they are translated to Java again, and what to change when `cobaltite java` refuses a `CALL`, `INVOKE` or `GOBACK` that it took before.

Related: [programs and calls in Java](../translation/java.md#programs-and-calls) · [when a CALL is refused because of a prototype](calls.md) · [all docs](../README.md)

**Translate again if a program in the table below is among yours. The Java which an earlier version of Cobaltite made keeps the wrong value, without a message.** The right value is that of `cobaltite run`. Replace the classes of the runtime (`Cobol.java` and the others) together with those of the programs.

```sh
cobaltite java --dialect MF MAIN.cbl -o generated
```

| The program has | Java from an earlier version | Java now, as `cobaltite run` |
| --- | --- | --- |
| an index of a table in `LOCAL-STORAGE` or `LINKAGE` kept from one `CALL` to the next, in Micro Focus with a `LOCAL-STORAGE SECTION`, IBM with `RECURSIVE`, or a method, or used before the `CALL` that gives it a value by `SET … TO`, `PERFORM VARYING` FROM or `SEARCH ALL` | the index was one field for all calls: it kept the value of the last call, and a recursive call used the index of the inner one | each call has its own, and an index which the call has not SET is told or stops the run, as [the index of a table in LOCAL-STORAGE or LINKAGE](calls.md) tells |
| Micro Focus: a recursive program or a method with `ALTER`, or a program with an independent segment | `ALTER` was one for all calls | each call begins with the `GO TO`s as written, and the call around it keeps its own, as [the control flow](control-flow.md) tells |
| an `EXTERNAL` file which a called program reads without naming its record | the caller has the record from before the `CALL` | the record which was read |
| an `EXTERNAL` item as an argument, which a called program changes by its name, or the other way round | one of the two changes is lost | both are one storage |
| an item as an argument, which a `GLOBAL` declarative of the program around the called one changes, or a program which that calls | one of the two changes is lost | both are one storage |
| a `GLOBAL` declarative, a method or an entryCallback which calls or cancels a program that is still running | the program is started again, and data are lost | the run ends with the message of `cobaltite run`; a `RECURSIVE` program can be called, and each call has its own parameters |
| `CANCEL` of a program which was never called and whose address a pointer has, in Micro Focus | a `CALL` of the pointer calls the program | the `CALL` ends the run: the address is gone with the `CANCEL` (HRLHLHPDF804) |
| a `CALL` of a pointer in a program that contains a program with the same name as the one the pointer has, in Micro Focus and GnuCOBOL | the `CALL` ends the run: `P is not among the programs`, or `ON EXCEPTION` is executed | the program of the pointer is called |
| `active` or `finalize` of an entryCallback with the name of the first program of the run, in Micro Focus | `active` gives 0, and `finalize` destroys the object | `active` gives 1 (clentr01), and `finalize` ends the run, as the program is executing (clentr05) |
| an item as an argument, which the called program also reaches by a pointer (`SET ADDRESS OF`) | one of the two changes is lost | both are one storage |
| an argument with a subscript, `USING I T(I)`, where the called program changes `I` | the value goes to another element | the element of the time of the `CALL` |
| an argument whose subscript or reference modification is out of range, where the called program does not read it, or `BY CONTENT` for a program which is not there | the called program or `ON EXCEPTION` is executed | the run ends at the `CALL`; put a value within the range into the subscript, the start or the length before the `CALL` |
| a group with `OCCURS DEPENDING ON` as an argument, where the item after `DEPENDING ON` is above the maximum of the table | the called program is executed | the run ends at the `CALL`; put a number up to the maximum into the item before the `CALL`, or make the maximum larger |
| an item, or its group, after `USING` and after `GIVING` | what the parameter has | what the program gives back |
| `RETURN-CODE` as an argument | what the parameter has | the `RETURN-CODE` with which the program ends |
| a parameter which only `EXEC SQL` sets, as by `SELECT INTO` or `FETCH` | the value from before the `CALL` | what the statement gave |
| `MOVE` of an item to several, `STRING`, or `INSPECT` with `TALLYING`, where a pointer (`SET ADDRESS OF`) puts the target into what the statement uses | what an earlier step of the statement left there, or characters which were there before a `MOVE SPACES` | the result of `cobaltite run` |
| for Micro Focus, `MOVE` to an item which a pointer puts within the sender, after its start ([example](#move-within-the-sender)) | all characters as they were | with `BYTE-MODE-MOVE` one character after the other; without it the run ends with the message of `cobaltite run` |
| an `EXTERNAL` item which is `GLOBAL`, used by a contained program with items of its own | an item of the contained program is taken for it: a wrong value, an end with `(1:3) is not within 1 characters`, or classes which `javac` refuses | each item has its own storage |
| an `EXTERNAL` item of a class, used by a method (Micro Focus) | another item is taken for it, or `cobaltite java` ends with an internal error | the item of the class |
| a number of `USAGE DISPLAY` which gets other characters through its address | a number made of them | the characters |
| `STOP RUN` in a called program, or `GIVING` of `GOBACK` or `EXIT PROGRAM` | the exit status can be 0 or that of the caller | the exit status of `cobaltite run` |

The last row matters to scripts which look at the exit status: a run which ended with 0 can end with another number now.

## Example

`NEXTLINE` reads the file and does not name its record:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT NEWS ASSIGN TO "NEWS.DAT"
               ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD NEWS EXTERNAL.
       01 LINE-OF-NEWS PIC X(6).
       PROCEDURE DIVISION.
           OPEN OUTPUT NEWS
           MOVE "line 1" TO LINE-OF-NEWS WRITE LINE-OF-NEWS
           MOVE "line 2" TO LINE-OF-NEWS WRITE LINE-OF-NEWS
           CLOSE NEWS
           OPEN INPUT NEWS
           READ NEWS
           DISPLAY LINE-OF-NEWS
           CALL "NEXTLINE"
           DISPLAY LINE-OF-NEWS
           CLOSE NEWS
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. NEXTLINE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT NEWS ASSIGN TO "NEWS.DAT"
               ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD NEWS EXTERNAL.
       01 LINE-OF-NEWS PIC X(6).
       PROCEDURE DIVISION.
           READ NEWS
           GOBACK.
       END PROGRAM NEXTLINE.
```

Both programs have the same record, so this is shown. Java from an earlier version shows `line 1` twice:

```
line 1
line 2
```

## Refused now

These programs were translated before. Most could show a wrong value; [some were right](#right-before). The remedy is in the source.

Where the `CALL` has the name of the program in an item, the translation goes on and a note tells of it. The run ends with the message only when that program is really called.

| The message | What to do |
| --- | --- |
| `not supported in Java: CALL: … gets …, an object reference which something else there is too, and Java copies it` | Pass the object reference once. If the program needs two, `SET` a second item to the first one and pass that |
| `not supported in Java: INVOKE: … gets …, an object reference which something else there is too, and Java copies it`, when the `INVOKE` is made | The same |
| `not supported in Java: CALL: … gets … BY REFERENCE, which is used or set there other than by the parameter, and Java copies it` | [Pass a copy](#return-code-for-a-contained-program) |
| `not supported in Java: CALL: … gets … BY REFERENCE twice, and Java copies it` | Pass a copy of it, as below, for one of the two |
| `not supported in Java: CALL: … gets LINAGE-COUNTER BY REFERENCE and changes it, and Java cannot set it` | [Pass a copy](#return-code-for-a-contained-program) |
| `not supported in Java: the address of …, a record of the LINKAGE SECTION of a program around this one` | Take the address, or make the `CALL`, in the program which describes the `GLOBAL` record, and pass the pointer |
| `not supported in Java: passing … to a parameter whose address is used, as it is a record of the LINKAGE SECTION of a program around this one` | The same |
| `not supported in Java: SET of ADDRESS OF …` | Put the `SET ADDRESS OF` into the program which describes the `GLOBAL` record |
| `not supported in Java: GIVING of …, an object reference, which has no bytes in Java` | Give the object back with `RETURNING` in the header of a method, or in a parameter |

<a id="return-code-for-a-contained-program"></a>
### An index-name or a register for a contained program

A contained program can use a `GLOBAL` index-name and some registers of the program around it by their names, and here gets one of them as an argument too. The `CALL` is refused where one of the two is changed and the other used. What is done during the `CALL` counts, with every program which the contained one calls.

Some statements set them without their names:

| Argument | What sets it there without its name |
| --- | --- |
| a `GLOBAL` index-name | nothing |
| `JSON-CODE`, `JSON-STATUS`, `XML-CODE` | `JSON GENERATE`, `JSON PARSE`, `XML GENERATE` |
| `LINAGE-COUNTER` | `OPEN` and `WRITE` of its file |

`LINAGE-COUNTER` is refused too if the called program changes its parameter.

<a id="right-before"></a>
**Some of the programs refused had the right result before.** Cobaltite does not look at the order of the statements: a contained program which only displays its parameter, and sets the index-name after that, is refused as well. Pass a copy there too.

For Micro Focus `RETURN-CODE` is not among them: each contained program has [its own](directive-results.md#return-code-of-a-contained-program), and the `CALL` with it as an argument is translated, unless it is there twice or a `GLOBAL` declarative of the program around uses it. For IBM and GnuCOBOL it is shared; a `CALL` without `RETURNING` or `GIVING` sets it, and `STOP RUN` and the end of a further contained program read it.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PLACE-NOW PIC S9(9) COMP-5.
       01 LETTERS GLOBAL.
          05 LETTER PIC X OCCURS 4 INDEXED BY PLACE.
       PROCEDURE DIVISION.
           SET PLACE TO 2
           CALL "ADDONE" USING PLACE
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADDONE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING N.
           SET PLACE TO 3
           DISPLAY N
           GOBACK.
       END PROGRAM ADDONE.
       END PROGRAM MAIN.
```

Write this in place of the `CALL`, if the program needs only the value:

```
           SET PLACE-NOW TO PLACE
           CALL "ADDONE" USING PLACE-NOW
```

The copy of a register is made with `MOVE`.

<a id="move-within-the-sender"></a>
## A MOVE to an item within the sender

For Micro Focus the result of a `MOVE` to an item which starts within the sender, after its start, depends on the directive `BYTE-MODE-MOVE` (HRCDRHCDIR8G). Java from an earlier version did not see this where a pointer puts the item there. Now it does as `cobaltite run`. Here `B` is at the third character of `LINE-1`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHIFT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LINE-1.
          05 HEAD PIC X(2) VALUE "ab".
          05 TAIL PIC X(6) VALUE "cdefgh".
       01 COPY-1 PIC X(8).
       LINKAGE SECTION.
       01 B PIC X(6).
       PROCEDURE DIVISION.
           SET ADDRESS OF B TO ADDRESS OF TAIL
           MOVE LINE-1 TO B
           DISPLAY LINE-1
           STOP RUN.
```

Without the directive the run ends at the `MOVE`:

`not supported: a MOVE from LINE-1 to an item which starts within it, without BYTE-MODE-MOVE, with which several bytes are moved at once, how many depends on the system`

Decide what the program shall do:

| Write | `LINE-1` is then |
| --- | --- |
| `$SET BYTE-MODE-MOVE` before the program | `abababab`: the characters are moved one after the other |
| the `MOVE` through another item, as below | `ababcdef`: all characters as they were |

```
           MOVE LINE-1 TO COPY-1
           MOVE COPY-1 TO B
```
