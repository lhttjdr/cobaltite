# Results which differ from those of an earlier Cobaltite

Which programs compute, write or show something else than with an earlier Cobaltite, and what to do.

Related: [semantic rules](../execution/semantic-rules.md) · [Java translation](../translation/java.md) · [all docs](../README.md)

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Dialects of the IBM mainframe: [a result on the way with more than 30 digits](#more-than-30-digits-on-the-way), or 31 with `ARITH(EXTEND)` | `ON SIZE ERROR`, or the run stopped; Java computed with all digits | Its first digits are lost, with a warning, and the run goes on | Change the order of the operations |
| Java with a dialect of the IBM mainframe: [`DIVIDE … REMAINDER` whose quotient has more than 30 digits](#more-than-30-digits-on-the-way) | `ON SIZE ERROR`; without the phrase no warning, and in some cases another remainder | The first digits of the quotient are lost, with a warning, as with `run` | Ask before whether the quotient fits, and translate again |
| GnuCOBOL: [`WRITE` or `REWRITE` of a record which is too short, or `REWRITE` of one which is too long](#a-record-which-is-too-short-or-too-long), while the file is not open for it | Status 44 | 48 for `WRITE`, 49 for `REWRITE`, 43 for a `REWRITE` without a `READ` | Test these statuses too |
| GnuCOBOL: [a tab in a literal](#a-tab-in-a-literal-of-gnucobol) | The literal had the tab, X"09" | It has spaces up to the next stop, as with cobc 3.2: other characters, and often another length | Write `X"09"` where a tab is meant; compile and translate again |
| All other dialects: the same, and `WRITE` of a record which is too long | Status 44 | The run stops there with `UFI056` | Open the file first, or accept the statuses of GnuCOBOL with `--unspecified UFI056=unguaranteed` |
| IBM, ISO 1985 and Micro Focus: [`STRING`, `UNSTRING` or `INSPECT TALLYING` which changes a subscript of its own operands](string-subscripts.md) | Some operands had the changed subscript | All have the one of before the statement | Use two statements where the changed one is wanted |
| All dialects: [`MOVE` to several items](move-subscripts.md) which changes the subscript of what it sends, or the sender itself | A receiver of another kind behind it, such as a group, got the element of the changed subscript | All get what the sender was before the statement. With GnuCOBOL a sender without a subscript and without reference modification is read again for each receiver | Use two statements where the changed one is wanted |
| IBM, ISO 1985, Micro Focus and RM/COBOL: [`MOVE`, `ADD` or `SUBTRACT` with `CORRESPONDING`](move-subscripts.md#corresponding) whose pair changes the subscript of a group | The next pair used another element | All pairs use the element of before | Use one statement for each pair |
| IBM, ISO 1985, RM/COBOL and Micro Focus: [`INITIALIZE`](move-subscripts.md#initialize) which changes a subscript of its own operands | Later items had the changed subscript | All have the one of before the statement; the run stops if that is used and not valid | Write one `INITIALIZE` for each item where the changed one is wanted |
| GnuCOBOL: `MOVE P(I) TO N G`, a number of `USAGE DISPLAY` with a subscript and a sign which is not valid, such as `12A`, to several items | The sign was made valid in `P(I)` too | `P(I)` stays as it is, as with cobc 3.2; `G` gets the valid number as before | `MOVE P(I) TO N`, then `MOVE P(I) TO G`, where `P(I)` is to be corrected |
| IBM with `URR061=unguaranteed`: [`MOVE` to several items](overlapping-operands.md#go-on-with-the-steps-in-order), where one has changed the sender and a later one starts within it | The later one got what the statement had put there | It gets what the sender was before the statement | None, or move the sender to an item of its own |
| GnuCOBOL: [a position such as `A(W + W:1)` which is computed from numbers with decimals, or with a division](strings-functions.md) | The sum was cut | Each operand and each quotient is cut, as cobc 3.2 does | Compute the position into an integer item first |
| Java: `WRITE` or `REWRITE` in an open file, where `OCCURS DEPENDING ON` makes the record too short | The record was written, status 00 | Not written, status 44, as with `run`; [Micro Focus and IBM stop the run](occurs-count.md) | Translate again, and write the files again |
| Java: [`ON EXCEPTION` and `NOT ON EXCEPTION`](#exceptions-of-environment-value) of `DISPLAY … UPON ENVIRONMENT-VALUE` or `ENVIRONMENT-NAME` | Micro Focus: neither was executed; GnuCOBOL: refused | Executed, as with `run` | Translate again |
| Java: [`PIC N` items](#national-characters-in-java) compared with `ZERO` or `SPACE`, in class conditions, reference modification, `STRING`, `UNSTRING` and `INSPECT` | Bytes were taken for characters | Each national character is one position, as with `run` | Translate again |
| Java: [`DIVIDE … REMAINDER` with `P` in the `PICTURE` of the quotient](#a-remainder-after-a-quotient-with-p) | Another remainder | That of what the quotient has | Translate again |
| `run`, compiled programs and Java, with IBM mainframe dialects, and with Micro Focus and `ARITHMETIC"OSVS"`, `"VSC2"`, `"ENTCOBOL"` or `"OS390"`: [the same statement](#a-remainder-after-a-quotient-with-p) | The remainder of the whole quotient | That of what the quotient has | Compile and translate again. For the whole quotient, divide into an item without `P` |
| IBM mainframe dialects: [the same statement](#a-remainder-after-a-quotient-with-p) with `ROUNDED`, or with a numeric-edited quotient | Ran | Refused before the run (`UAR026`) | Divide into an item without `P`, or accept the remainder of what the quotient has |
| Micro Focus with `REMAINDER"2"`: [the same statement](#a-remainder-after-a-quotient-with-p) | Ran | Refused before the run (`UAR025`) | Divide into an item without `P`, or accept the remainder of what the quotient has |
| Micro Focus without the options of a precompiler: `EXEC SQL` with [a binary host variable of more than 8 bytes](input/sql.md#binary-host-variables-of-more-than-8-bytes-without-procobol), such as `PIC S9(19) COMP-5` | Ran | Refused before the run | Give the options of the precompiler, or take a `COMP-3` item and move it |
| Pro\*COBOL: [a block of `EXEC SQL` or `EXEC ORACLE` of which a word is in `REPLACING`, or in which a `COPY` stands](input/procobol-options.md#procobol-exec-sql-in-replacing); also one which `REPLACE` makes over a copybook, or which a `REPLACE` statement of a copybook changes, with `USR013=unguaranteed` | Ran | Refused before the run | Write the whole block in the program or in a member of `EXEC SQL INCLUDE`; against a `REPLACE` of a copybook write `REPLACE OFF` before it |
| `EXEC SQL` with Db2: [a `COPY` statement in the block](input/procobol-options.md#procobol-exec-sql-in-replacing) | Ran with the text of the copybook | Refused before the run | Write the text of the copybook in the block |
| `EXEC SQL` of any precompiler: a `COPY` statement [in the block](input/procobol-options.md#procobol-exec-sql-in-replacing) whose copybook is missing, or without `--preprocess`; with Pro\*COBOL also `-INC` and `++INCLUDE` there | Ran, and the database got `COPY NOPE.` as text | Refused before the run | OpenESQL: give `--preprocess` and the folder of the copybook with `-I`; Pro\*COBOL and Db2: write the text in the block |
| Pro\*COBOL: [a host variable whose entry or group `REPLACE` changes](replace.md#replace-in-exec-sql), with COMP5=YES also another binary item; and `EXEC ORACLE` which `REPLACE` changes | Ran | Refused before the run (`USR013`) | Write the text as it is to be; `--unspecified USR013=unguaranteed` keeps the result |
| Pro\*COBOL: [a host variable whose entry is partly in a copybook of `COPY`](input/procobol-options.md#procobol-host-partly-in-copy), such as `01 P COPY M.`, or in its `REPLACING` | Ran | Refused before the run | Write the whole entry in the program or in a member of `EXEC SQL INCLUDE`; where the copybook has only `VALUE`, the period or a comment, `--unspecified USQ140=unguaranteed` keeps the result |
| Pro\*COBOL: [a host variable described by an entry of a copybook](input/procobol-options.md#procobol-host-partly-in-copy): a level 78 in its `PICTURE` or `OCCURS`, `SAME AS`, a type, a level 66, or `REPLACE` over the whole entry | Ran | Refused before the run | Write what describes it in the program or in a member of `EXEC SQL INCLUDE` |
| Pro\*COBOL with COMP5=YES: [a binary item whose `USAGE COMP` is written in the `REPLACING` of a `COPY`](input/procobol-options.md#procobol-comp5) | `COMP-5` | `COMP`, as in a copybook | Declare it `COMP-5` where that is wanted |
| Pro\*COBOL with COMP5=YES: [`WHENEVER ... DO CALL "SUB" USING SQLCA`](input/procobol-options.md#procobol-comp5-sqlca), or another area which Oracle writes | Ran | Refused before the run (`UDT053`), as `CALL "SUB" USING SQLCA` | Include `SQLCA5`, or accept COMP-5 with `--unspecified UDT053=unguaranteed` |
| Pro\*COBOL: [`WHENEVER ... DO CALL "SUB" USING P`](input/procobol-options.md#procobol-host-partly-in-copy) with a second item P in a copybook of `COPY` | The one in the program was passed | Refused before the run, as P is ambiguous for COBOL | Give the item a name of its own, or `MOVE` it to such an item and name that one |
| Pro\*COBOL with COMP5=YES: [a `COMP`, `COMP-4`, `BINARY` or `VARYING` item whose entry has a `COPY` in it, or whose `PICTURE` needs a level 78 of a copybook](input/procobol-options.md#procobol-comp5), such as `01 N COMP COPY P9.` | `COMP-5` | Refused before the run (`USQ141`) | Write the whole entry, or declare it `COMP-5`; `--unspecified USQ141=unguaranteed` keeps `COMP-5` |
| Java: [an index-name with `INIT-BY-TYPE`](#the-first-value-of-an-index-name) of Micro Focus | Another value | 1 | Translate again |
| Java: [the bytes which `SYNCHRONIZED` leaves free](#bytes-which-synchronized-leaves-free) | A space for X'00' | As with `run` | Translate again |
| Java: [characters which are no digits](#characters-which-are-no-digits) in the numbers of a group, by a `MOVE` to the group or from a program called | Digits were made of them | They stay, as with `run` | Translate again |
| Java: a dialect of the IBM mainframe, [a `MOVE` to a part of a record area](#the-rest-of-a-record-area) after a shorter record was read | The rest was taken as defined | The run stops where the rest is used, as with `run` | Read only what the record has, or fill all of it |
| Dialects of the IBM mainframe: [an item which a shorter record left undefined](#items-which-a-shorter-record-leaves-undefined) in a comparison of pointers, `ADVANCING`, `LINAGE`, `JSON GENERATE`, `XML GENERATE`, as `RELATIVE KEY` or as the program name of `LINK` or `XCTL` | The run went on with what was in the bytes | The run stops there | Test the length of the record first |
| Java with a [description of the input](input/README.md) which does not tell all of a parameter: [`GO TO … DEPENDING ON` a number, or `CALL` of a name](#numbers-and-names-which-the-description-does-not-tell) in that part | `GO TO` went on with the next statement; `CALL` stopped with a message without a readable name | The run stops there, as with `run` | Give the item a value in the description, and translate again |
| `run` with a [description of the input](input/README.md) which does not tell all of a parameter: [`INITIALIZE` of a group with `FILLER`](#filler-which-initialize-leaves) in that part, and then a use of the whole group | The run went on with bytes which nobody gave | The run stops there, as in Java | Move something to the group before the `INITIALIZE`, or give the rest in the description |
| `run` with such a description: `SET` of a pointer in that part, or `ACCEPT` of an item in it, and then its use | The run stopped, as the item is not known | The run goes on, as the item has a value | Nothing |
| Java: [a program whose class would have the name of one of Java](#names-of-classes-of-java) which the translation uses, such as `SHORT`, `INTEGER` or `LOCAL-DATE` | javac refused the classes | The class has a number, `Short2` or `LocalDate2` | Start the class with the number |
| Java: [a file statement which fails](files.md) without `FILE STATUS` and `USE` procedure, where the file name is in an item (`ASSIGN TO DYNAMIC`) and the file was never opened, or the item has changed since | The message had no name, `reading F () failed with the status 47`, or that of the last `OPEN` | It has the name which is in the item, `reading F (f.dat) failed with the status 47`, as with `run` | Nothing. The message changes when you translate again |
| Java: [`INITIALIZE` of a part of an item](#initialize-of-a-part), such as `INITIALIZE A(3:2)` | The translation was refused | The part gets spaces, as with `run`; not yet for a part of a numeric item | Translate again |
| Java: `INITIALIZE` with `REPLACING` by a literal, or of an edited item, for an item in a table | `javac` refused the class, or the translation was refused | As with `run` | Translate again |
| Java with a dialect other than `GC`: `INITIALIZE G(I)` with `REPLACING` by a literal, where `I` is in the storage of `G(I)` and an item which is not set stands between two which are | The later ones were those of another occurrence, without a message | All are of one occurrence, as with `run` | Translate again |
| All dialects: [a comma and a space behind a PICTURE](#a-comma-behind-a-picture), as in `PIC 99, VALUE 5` | The comma was a part of the picture: the item was edited and one byte longer, or the program was refused | The comma is a separator | Compile and translate again; write files again whose records have such an item |
| Java: [a report with `SUM`](#reports-in-copybooks-in-java) whose `RD`, or whose `GENERATE`, is in a copybook | The totals were 0. A statement in front of `GENERATE` in a copybook could be executed twice | As with `run` | Translate again, and make the reports again |
| Micro Focus: [a clause at a group of the Screen Section](#clauses-of-a-group-on-the-screen), such as `01 S BLANK SCREEN JUSTIFIED` | Some counted only for the group itself, `JUSTIFIED` not at all | They count for the items in the group, as at each item; `BELL`, `ERASE`, `BLANK LINE` and `SIGN` are refused there (`USC051`, `USC052`) | Write the clause at the items which are to have it |
| Micro Focus: [`EXTERNAL AS "rec"` in one program and `AS "REC"` in another](calls.md#capital-and-small-letters-in-external-as), or `01 REC EXTERNAL.` and `AS "rec"` | One record | Two records, each with its own content; nothing tells it | Write the literal with the same letters in all programs |
| IBM and Micro Focus: [a statement between an own item and the parameter or address by which the program gets it back](overlapping-operands.md#an-own-item-which-comes-back-as-a-parameter), as `MOVE GIVEN(3:6) TO KEPT(1:6)` after `CALL "AGAIN" USING KEPT` | It ran without a message, and `KEPT` had `CDEFGHGH` | The run stops there (`URR061`) | Move the parameter to an item of its own first; `--unspecified URR061=unguaranteed` keeps the result, with a warning |
| IBM and Micro Focus: [an operand without an address, or with a subscript out of range, to which the statement does not come](overlapping-operands.md#an-operand-which-is-not-there), as the `REMAINDER` of a `DIVIDE` by zero | The run stopped before the statement if another operand could share storage with it | It goes on, and if the statement has another error, the one it comes to first is told | Nothing |
| `run` and compiled programs while [some bytes are not known](#receivers-and-subscripts-while-bytes-are-not-known): a subscript which is not valid, or an item without a value, to which the statement does not come, or which an earlier receiver replaces | The run stopped | It goes on, as in Java | Nothing |
| The same: [a binary receiver behind the item in its subscript](#receivers-and-subscripts-while-bytes-are-not-known), as `ADD 1 TO K TN(K)`; Micro Focus also `SET ADDRESS OF NM E(TN(1)) TO PT`, there in Java too | The run went on with what was in the bytes | It stops: `TN is used, but what is in it is not known`, or `READ left it undefined` | Give the item a value before the statement; for `SET ADDRESS OF` write three statements |
| Dialects of the IBM mainframe after a shorter record, and Micro Focus after `ACCEPT ... FROM ENVIRONMENT` without the variable: [`SET` of pointers one of which moves another, or a `CALL` whose item of `RETURNING` is not there](#receivers-and-subscripts-while-bytes-are-not-known), and later a use of such bytes | The run went on with what was in the bytes | It stops at the later use | Give the bytes a value before they are used |

## More than 30 digits on the way

**With `ARITH(COMPAT)` a result on the way to that of a statement has 30 digits at most. One with more loses its first digits, and that is no size error.** The Programming Guide of Enterprise COBOL 6.5 tells how many digits each step carries, and that "the program continues running" (Appendix A, pp. 837-840). `ON SIZE ERROR` "applies only to final results, not to any intermediate results" (Language Reference 6.4, p. 297).

The product in the first statement has 31 digits, so its first digit is lost. The second statement divides first:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 100000000000000000.
       01 B PIC 9(18) VALUE 20000000000005.
       01 R PIC 9(18).
       PROCEDURE DIVISION.
           COMPUTE R = A * B / A
           DISPLAY R
           COMPUTE R = A / A * B
           DISPLAY R
           GOBACK.
```

With `--dialect IBM` it shows

```text
000000000000000005
000020000000000005
```

and this warning, once in a run:

```text
warning: an intermediate result has more than 30 digits: its first digits are cut off
```

Divide before you multiply. `CBL ARITH(EXTEND)` in the first line gives 31 digits, and the first statement is right with it too; `cobaltite java` refuses that option.

**The quotient of `DIVIDE` with `REMAINDER` is such a result too.** "The quotient used to calculate the remainder is in an intermediate field" (Language Reference 6.5, p. 347). Here it has 35 digits, and the last 30 are zeros, so nothing tells that it does not fit. `IF` asks before whether it does:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. QUOT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 100000000000000000.
       01 B PIC V9(17) VALUE .00000000000000001.
       01 Q PIC 9(18).
       01 R PIC 9(18).
       PROCEDURE DIVISION.
           DIVIDE A BY B GIVING Q REMAINDER R
               ON SIZE ERROR DISPLAY "TOO LARGE"
               NOT ON SIZE ERROR DISPLAY Q
           END-DIVIDE
           IF A / 999999999999999999 > B
               DISPLAY "TOO LARGE"
           END-IF
           GOBACK.
```

With `--dialect IBM` it shows the following, and the same warning:

```text
000000000000000000
TOO LARGE
```

`cobaltite java` executed `ON SIZE ERROR` for this statement. Translate such programs again.

**Without `ON SIZE ERROR` Java now gives the warning, and where the quotient and the divisor together have more than 30 decimals the remainder can be another one.** The product of the two is cut to 30 decimals there. Here they have 36:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TINY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 999999999999999998.
       01 B PIC V9(18) VALUE .000000000000000007.
       01 Q PIC V9(18).
       01 R PIC V9(18).
       PROCEDURE DIVISION.
           DIVIDE A BY B GIVING Q REMAINDER R
           DISPLAY R
           GOBACK.
```

It shows the following in each way, where Java showed zeros:

```text
999994000000000000
```

By the table on p. 837 of the Programming Guide the product has 18 decimals here, and the last digit is 1: not yet so in any way. Divide by an item with fewer decimals, or give the quotient fewer.

A power (`**`) with more than 30 digits is not yet done so: it is still a size error, since the page does not tell how many digits its internal results have.

## A record which is too short or too long

**In GnuCOBOL the state of the file comes before the length of the record.** `WRITE` to a file which is not open for output gives 48, whatever the length is. Only where the record could be written or replaced, one with too few characters gives 44. This is measured with cobc 3.2.

ISO leaves the choice to the implementor, and the manuals of IBM and Micro Focus do not tell it. So in all other dialects the run stops where both hold, with [`UFI056`](../unspecified-behaviour.md).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOSHORT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD 3 TO 5.
       01 R.
          02 C PIC 9.
          02 T PIC X OCCURS 2 TO 4 DEPENDING ON C.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           MOVE 1 TO C
           WRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

With `--dialect GC`, or with `--dialect IBM --unspecified URR060=unguaranteed --unspecified UFI056=unguaranteed`, this shows the lines below. An earlier Cobaltite had 44 in the first one, and Java had 00 in the second one. With `--dialect MF --unspecified URR060=unguaranteed` it shows 48 and 00: there only the number of `RECORD VARYING … DEPENDING ON` can give a length which is not valid.

Without `URR060=unguaranteed` the run stops at the first `WRITE` with `--dialect MF` or `IBM`: the number of occurrences is [below the first number of `OCCURS`](occurs-count.md).

```text
48
44
```

**A record which is too long is affected too.** Here `N` gives 9 characters where the file has 5 at most:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOLONG.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'long.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 5 DEPENDING ON N.
       01 R PIC X(5).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 N PIC 9 VALUE 9.
       PROCEDURE DIVISION.
           WRITE R
           DISPLAY S
           REWRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

With `--dialect MF` or `IBM` the run stops at the first `WRITE` with `UFI056`, where an earlier Cobaltite had 44 three times. With `--unspecified UFI056=unguaranteed` it shows this:

```text
48
49
44
```

## Exceptions of ENVIRONMENT-VALUE

**In Java the phrases of a `DISPLAY` for the environment are executed.** A value for which no name was chosen is the exception (HRLHLHPDF80D).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETTING.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC X(5) VALUE 'on'.
       01 W PIC X(7).
       PROCEDURE DIVISION.
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           DISPLAY 'MODE' UPON ENVIRONMENT-NAME
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           GOBACK.
```

With `--dialect GC` or `MF` it shows this; Java showed two empty lines for Micro Focus:

```text
no name
set    
```

## National characters in Java

**In Java each character of a `PIC N` item is one position.** `ZERO` and `SPACE` are as long as the item (Language Reference of Enterprise COBOL 6.4, pp. 75, 277 and 358).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WIDE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC N(4).
       01 K PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           MOVE ZERO TO N
           IF N = ZERO DISPLAY 'zero' ELSE DISPLAY 'not zero' END-IF
           MOVE N'abcd' TO N
           IF N(2:2) = N'bc' DISPLAY 'bc' ELSE DISPLAY 'not bc' END-IF
           INSPECT N TALLYING K FOR CHARACTERS
           DISPLAY K
           GOBACK.
```

With `--dialect IBM` it shows this; Java showed `not zero`, `not bc` and `8`:

```text
zero
bc
4
```

## A remainder after a quotient with P

**The remainder is that of the quotient which the item has.** The quotient 176 is 100 in `PIC 9(3)PP`, and 1234 - 7 * 100 is 534. So it is for the IBM mainframe too: "identifier-3, the quotient" (Language Reference of Enterprise COBOL 6.4, p. 338). With `--dialect IBM` the program shows `001 534`, where it showed `001 002`.

**For IBM the same statement with `ROUNDED`, or into a numeric-edited item, is refused before the run.** There the quotient is in an intermediate field, and the page does not tell whether that has the digits which the item has not. This is the point [UAR026](../unspecified-behaviour.md#registered-points); such programs ran and gave 002. Divide into an item without `P`, or accept 534 with a warning: `cobaltite run --dialect IBM --unspecified UAR026=unguaranteed PROG.cbl`, or `rules = { UAR026 = "unguaranteed" }` below `[unspecified]` in `cobaltite.toml`.

**For Micro Focus `ARITHMETIC` does not change the remainder, and `REMAINDER"2"` is refused here.**

- With `$SET ARITHMETIC"VSC2"` the program shows `001 534`, where it showed `001 002`. The quotient for the remainder is that of the item (HRLHLHPDF80E); `ARITHMETIC` is about the results on the way in expressions.
- With `$SET REMAINDER"2"` the program is refused before it runs, as the page of the directive does not tell the last digit of its quotient (HRCDRHCDIR96). This is the point [UAR025](../unspecified-behaviour.md#registered-points). Divide into an item without `P`, or accept 534 with a warning: `cobaltite run --dialect MF --unspecified UAR025=unguaranteed PROG.cbl`, or `rules = { UAR025 = "unguaranteed" }` below `[unspecified]` in `cobaltite.toml`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HUNDREDS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC 9(3)PP.
       01 R PIC 9(3).
       PROCEDURE DIVISION.
           DIVIDE 1234 BY 7 GIVING T REMAINDER R
           DISPLAY T ' ' R
           GOBACK.
```

With `--dialect GC` it shows this; Java showed `00100 002`. With `--dialect MF` it shows `001 534`:

```text
00100 534
```

## The first value of an index-name

**In Java an index-name in the `WORKING-STORAGE SECTION` starts with 1 if `INIT-BY-TYPE` is on** (GUID-FC6FFD2F).

```cobol
      $SET INIT-BY-TYPE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRSTONE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          02 C PIC X OCCURS 3 INDEXED BY K.
       01 I PIC 9(9).
       PROCEDURE DIVISION.
           SET I TO K
           DISPLAY I
           GOBACK.
```

With `--dialect MF` it shows this; Java showed `538976288`:

```text
000000001
```

## Bytes which SYNCHRONIZED leaves free

**In Java the free bytes are those of `run`.** This program shows them as periods where they are X'00':

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SLACK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 M.
          02 N PIC X VALUE 'N'.
          02 O PIC S9(4) COMP-5 SYNC.
       PROCEDURE DIVISION.
           INSPECT M REPLACING ALL LOW-VALUE BY '.'
           DISPLAY M
           GOBACK.
```

With `--dialect GC` or `IBM` it shows this; Java showed `N ..`:

```text
N...
```

## Characters which are no digits

**In Java a group keeps the characters which a `MOVE` puts into it, also where its items are numbers.** The same holds for characters which a program called puts into its parameter. Such a number compared with characters, or moved to them, gives its own characters, where Java stopped if its sign is leading or separate.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LETTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          02 N PIC 9(4) VALUE 0.
       PROCEDURE DIVISION.
           MOVE ALL '1A' TO G
           DISPLAY G
           GOBACK.
```

With `--dialect GC`, `IBM` or `MF` it shows this; Java showed `1111`:

```text
1A1A
```

## The rest of a record area

**In Java a `MOVE` to a part of a record area does not make the rest of it defined.** After a shorter record it "is undefined" (Language Reference of Enterprise COBOL 6.4, p. 429), and the run stops where it is used.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REST.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'rest.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           MOVE 'XY' TO R(4:2)
           DISPLAY R(1:5)
           DISPLAY R
           CLOSE F
           GOBACK.
```

With `--dialect IBM` the first `DISPLAY` shows this, and the second one stops the run; Java showed the rest as spaces:

```text
ABCXY
```

The message:

```text
R is used, but READ left it undefined
```

## Items which a shorter record leaves undefined

**With a dialect of the IBM mainframe the run stops at a statement which uses bytes behind the end of the record which was read.** Their content "is undefined" (Language Reference of Enterprise COBOL 6.4, p. 429). Two uses are not found yet, and the run goes on with what is in the bytes: the count of a table before a `FILE STATUS` or `RELATIVE KEY`, and the subscripts and lengths of the item after `GIVING` or `RETURNING`. These uses count too:

- a pointer in a condition, as in `IF P = NULL`;
- the number of lines of `WRITE … ADVANCING`;
- the items of `LINAGE`, where a page begins: at `OPEN OUTPUT` and `OPEN EXTEND`, and at a `WRITE` with `ADVANCING PAGE` or one which does not fit on its page (p. 190). A `WRITE` which stays on its page does not use them;
- what `JSON GENERATE` and `XML GENERATE` write, and an item with `SUPPRESS … WHEN`, as the condition uses it. An item which `SUPPRESS` leaves out without `WHEN` is not used: so you can leave out one which a short record does not have;
- the `RELATIVE KEY`, where the statement needs it;
- an item which is used after a `JSON GENERATE`, `JSON PARSE` or `XML GENERATE` that put nothing into it.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHORTREC.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R.
          05 K PIC X(3).
          05 N PIC 9(3).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       01 J PIC X(40).
       01 C PIC 99.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC123' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           IF L < 6
              JSON GENERATE J FROM K COUNT C
              DISPLAY J(1:C)
           END-IF
           JSON GENERATE J FROM R COUNT C
           DISPLAY J(1:C)
           CLOSE F
           GOBACK.
```

With `--dialect IBM` the first `JSON GENERATE` shows this, and the second one stops the run:

```text
{"K":"ABC"}
```

The message:

```text
N is used, but READ left it undefined
```

Test the length of the record before you use such an item, as the program does with `L`, or put something into the item after the `READ`.

## A comma behind a PICTURE

**A comma with a space or the end of the line behind it ends the picture and is no part of it.** So `PIC 99, VALUE 5` is a number of two digits. An earlier Cobaltite took the comma into the picture, so the item was edited and one byte longer, and so were its group and its record. The rule is that of every dialect (Micro Focus: HRLHLHCLANU904; Enterprise COBOL 6.4 Language Reference, p. 50).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PART.
          05 PART-COUNT PIC 99, VALUE 5.
          05 PART-PRICE PIC 9,999, VALUE "1,234".
          05 PART-SHELF PIC 99,.
       PROCEDURE DIVISION.
           MOVE 7 TO PART-SHELF.
           DISPLAY PART "/".
           GOBACK.
```

It shows this, where an earlier Cobaltite had `05,1,234 07,/` with Micro Focus and refused the program with the other dialects:

```text
051,23407,/
```

- **Files:** a record with such an item is shorter now. Write the file again, or describe the old one with the comma in the picture.
- **To keep the comma in the item,** put the clause at the end of the entry with the period right behind the comma, as `PART-SHELF` has it.
- **Refused now:**
  - `PIC 99, VALUE "05,"`, as `a number needs a numeric VALUE`. Write `VALUE 5`.
  - `PIC 9,999, VALUE "1,234,"`, as `the VALUE is longer than the item`. Write `VALUE "1,234"`.
- **A space between the comma and the period of the entry,** as in `PIC 99, .`: the comma is a separator. With IBM it belongs to the picture, and so does the first period of `PIC 99. .` (Language Reference, p. 794), if the picture is valid with it. So with IBM an item with `PIC 99. .` and its record are one byte longer now: write the file again, or take out one period. With ISO from 2002 on and Hitachi the program is refused (`UDT076`): write `PIC 99,.` or `PIC 99.`
- **Without a space,** as in `PIC 99,VALUE 5`, the comma is a part of the picture, and the program is refused.
- **GnuCOBOL** takes off up to two commas (`PIC 99,, VALUE 5`), as cobc 3.2 does, and refuses `PIC 99., VALUE "12."` and a double-byte space right behind a picture.

## Numbers and names which the description does not tell

**In Java `GO TO … DEPENDING ON` and `CALL` stop the run when the number or the name is in a part of a parameter which the description of the input leaves unknown.** Java took the bytes as a number, so `GO TO` went on with the next statement, and `CALL` stopped with a message about a program whose name could not be read.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHOICE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P.
          05 K PIC X.
          05 N PIC S9(9) COMP-5.
          05 P-NAME PIC X(8).
       PROCEDURE DIVISION USING P.
           DISPLAY K
           GO TO FIRST-WAY OTHER-WAY DEPENDING ON N.
           DISPLAY 'NONE'
           GOBACK.
       FIRST-WAY.
           DISPLAY 'FIRST'
           GOBACK.
       OTHER-WAY.
           DISPLAY 'OTHER'
           GOBACK.
```

With this description, whose file `COBALTITE_INPUT` names:

```toml
format = 1

[[parameters]]
name = "P"
rest = "unknown"
[parameters.values]
K = "A"
```

the program shows this and stops:

```text
A
```

The message:

```text
N is used, but what is in it is not known, as it comes from the parameter P, of which the description of the input does not tell all
```

Give such items a value under `[parameters.values]`:

```toml
N = 2
P-NAME = "SUBPROG"
```

## INITIALIZE of a part

**Java translates `INITIALIZE` of an item with reference modification, which `run` and compiled programs have too: the part gets spaces.** The translation was refused with `not supported in Java: INITIALIZE CODE-1(3:2)`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLEARS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-1 PIC X(6) VALUE "ABCDEF".
       PROCEDURE DIVISION.
           INITIALIZE CODE-1(3:2)
           DISPLAY CODE-1
           STOP RUN.
```

It shows:

```text
AB  EF
```

Not yet in Java: a part of a numeric item, such as `PIC 9(6)`; the translation is refused with `not supported in Java: setting some of the digits of CODE-1`.

## FILLER which INITIALIZE leaves

**`INITIALIZE` puts nothing into `FILLER`, so what the description of the input does not tell of it stays not known.** A use of the whole group then stops the run (HRLHLHPDF90B). Its named items can be used.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EMPTIED.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P.
          05 K PIC X.
          05 FILLER PIC XX.
          05 N PIC 9.
       PROCEDURE DIVISION USING P.
           INITIALIZE P
           DISPLAY N
           IF P = SPACES DISPLAY 'EMPTY' END-IF
           GOBACK.
```

With the description of the program `CHOICE` above, without the value of `K`, the program shows this and stops:

```text
0
```

The message:

```text
P is used, but what is in it is not known, as it comes from the parameter P, of which the description of the input does not tell all
```

Write `MOVE SPACES TO P` before the `INITIALIZE`, or give `rest = "spaces"` in the description.

## Reports in copybooks in Java

**A Java program adds to the totals of a report wherever the `RD` and `GENERATE` are, as `run` and compiled programs do** (HRLHLHRWRI10). An earlier Cobaltite had 0 in each item with `SUM` when the entry was in another file than `GENERATE`: the `RD` in a copybook, `GENERATE` in one, or both in two. Nothing was told. For example, the program has `copy "list.cpy".` in its Report Section, and this is `list.cpy`:

```cobol
rd r1 control is c.
01 d1 type detail line plus 1.
 02 column 1 pic x value "D".
 02 column 2 pic 9(6) source a.
01 type control footing c line plus 1.
 02 column 1 pic x value "T".
 02 column 2 pic 9(6) sum a.
```

`GENERATE D1` with 1 and then with 20 in `A` prints this, where the last line was `T000000`:

```text
D000001
D000020
T000021
```

A second result was wrong. With `ADD 1 TO A` and `GENERATE D1` in `ag.cpy`, and the two copies one behind the other, the `ADD` of the second copy was executed twice:

```cobol
    copy "ag.cpy".
    copy "ag.cpy".
```

**A program can stop now where it went on.** If the item of `SUM` has characters which are no number, such as `ab12` in `PIC 9(4)`, an earlier Java program with the `RD` or `GENERATE` in a copybook did not add it, printed 0 and went on. Now it stops at this `GENERATE` with the status 3, as `run` and compiled programs do. With Micro Focus it writes this, without the place in the source, which `run` names:

```text
'ab12' is not a number (error 163, COBRT163: the characters of a numeric item do not agree with its picture)
```

Give the item a number before `GENERATE`, or test it with `IF A NUMERIC`.

- **Who is affected:** programs translated to Java with a Report Section and `COPY`. `run` and compiled programs were right.
- **What to do:** translate the program again, and make its reports again. Items which such a program changed, as `A` here, can be wrong in files too.

## Clauses of a group on the screen

**A clause at a group of the Screen Section of Micro Focus counts for every item in the group which can have it**, also when `DISPLAY` or `ACCEPT` names only one of the items. Of the same clause at several levels the innermost counts (HRLHLHPDF501). `run` and compiled programs do so; Java refuses every screen.

| At a group | An earlier Cobaltite | Now |
| --- | --- | --- |
| `JUSTIFIED` | Left out | Counts for alphanumeric and alphabetic items, not for numbers and edited items (HRLHLHPDF50G, HRLHLHPDF40B) |
| `BLANK WHEN ZERO`, with a number in the group | Left out, later refused | Counts for numbers without `S` and numeric-edited items (HRLHLHPDF506); with `NOBWZSTAR` not for a picture with `*` |
| `BLANK SCREEN`, and `DISPLAY` of one item in the group | The rest of the screen stayed | The screen is cleared first, as with `DISPLAY` of the group (HRLHLHPDF505). After the window syntax (`DISPLAY WINDOW`) the run stops there with `USC038`, as with `BLANK SCREEN` at the item |
| `CONTROL` with `NO BLANK SCREEN` at an item or a group, and `BLANK SCREEN` at a group around it | `DISPLAY` of the group cleared the screen | The words count for this item. The screen is cleared if another item shown still has `BLANK SCREEN` (HRLHLHPDF509) |
| `BLANK SCREEN` at a group or an item which is not the first | What the entries before it show was cleared | The screen is cleared once, before anything is shown, wherever the clause is (HRLHLHPDF505) |
| `CONTROL` with `NO` and the other form of a clause in its item, at an item or a group: `NO BLANK LINE` with `BLANK SCREEN`, `NO LOWLIGHT` with `HIGHLIGHT`, `NO LOWER` with `UPPER`, `NO ERASE EOL` with `ERASE EOS`, and each the other way round | The clause was taken away | It stays: `NO` takes away only the form which it names (HRLHLHPDF509) |
| `CONTROL` with `BLANK SCREEN` in its item | Each item of the group cleared the screen, so that only the last one stayed | The screen is cleared once, before all of them |
| `PROMPT CHARACTER '*'`, and `PROMPT` without a character at an item | `*` | The default prompt character, here a space |
| `BELL`, `ERASE`, `BLANK LINE` | Carried out once, for the group | Refused before the run (`USC051`) |
| `SIGN … SEPARATE` | Left out | Refused before the run (`USC052`) |

At an item or a group, `BLANK WHEN ZERO` does nothing while the cursor is in the field: `ACCEPT` shows its zero then (HRLHLHPDF506). An earlier Cobaltite showed spaces.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GROUPED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 STOCK PIC 99 VALUE 0.
       01 KIND-OF PIC XX VALUE "kg".
       SCREEN SECTION.
       01 STOCK-FORM BLANK SCREEN JUSTIFIED BLANK WHEN ZERO.
          05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF.
          05 F-STOCK LINE 2 COLUMN 1 PIC 99 FROM STOCK.
          05 LINE 3 COLUMN 1 VALUE "end".
       PROCEDURE DIVISION.
           DISPLAY STOCK-FORM
           MOVE 7 TO STOCK
           DISPLAY F-STOCK
           STOP RUN.
```

The first `DISPLAY` shows `   kg` and `end`, and nothing for the stock. The second one clears the screen, so this is left at the end (with `keys = []` in a [description of the input](input/README.md#keys)):

```text
--- screen at the end, cursor at 2,3 ---

07
---
```

To clear the screen only with the whole form, give `BLANK SCREEN` to an entry of its own, as the examples of Micro Focus have it:

```cobol
       01 STOCK-FORM.
          05 BLANK SCREEN.
          05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF.
```

**`BELL`, `ERASE`, `BLANK LINE` and `SIGN` at a group are refused by default.** Their pages allow them only for elementary items, and the page of the entries hands every clause of a group down ([evidence](../evidence/micro-focus.md#mf-screen-group-clauses)). With `01 STOCK-FORM ERASE EOS.` the message begins:

```text
not supported: ERASE EOS at the screen group STOCK-FORM, as it is allowed only with elementary items (HRLHLHPDF50A): write it at the first elementary item in the group, with its LINE and COLUMN (USC051
```

- Write `BELL`, `ERASE` or `BLANK LINE` at the first elementary item, and not at a group in the group: `05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF ERASE EOS.` `ERASE` and `BLANK LINE` then begin at the place of this item. If the group had another `LINE` or `COLUMN`, or none, more or less of the screen was cleared before.
- Write `SIGN LEADING SEPARATE` or `SIGN TRAILING SEPARATE` at each elementary item with `S`. `SIGN` without `SEPARATE` is not supported there either.
- `--unspecified USC051=unguaranteed` carries the clause out once, when the group itself is displayed, with a warning. `--unspecified USC052=unguaranteed` leaves `SIGN` out.
- With the rules of Micro Focus for a source of another dialect, as with `--dialect ACU --rules MF`, only the line on `NO` in `CONTROL` holds. For the rest such a program shows what it showed before.

## A tab in a literal of GnuCOBOL

**With `--dialect GC` a tab in the source is spaces up to the next stop, in a literal too.** The stops are every 8 columns of the line, counted in bytes, as cobc 3.2 has them (measured), in copybooks, `REPLACE`, continued literals and free format too. So the literal can have other characters and another length, and the comparison with a file which has real tabs fails.

The first literal of this program has a tab between `A` and `B`, in column 31:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TABBED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(12) VALUE "A	B".
       01 T PIC X VALUE X"09".
       PROCEDURE DIVISION.
           DISPLAY A "|"
           MOVE "A" & X"09" & "B" TO A
           DISPLAY A "|"
           IF A(2:1) = T
               DISPLAY "tab"
           END-IF
           GOBACK.
```

It shows

```text
A  B        |
A	B         |
tab
```

- For a real tab write `X"09"`, as the second literal does.
- `--tab-length n`, or `tab-length` of the project, gives other stops, as `-ftab-width=n` of cobc. With `--tab-stops` a tab goes to those stops; cobc has no such option.
- The other dialects but Micro Focus, which has [`SOURCETABSTOP`](../dialects/compatibility/options.md), keep the tab as `X"09"`. For NetCOBOL that is the rule (J2UL-2305-03Z0, p. 583), and the manuals of IBM and the standard of 1985 do not tell of a tab. RM/COBOL (User's Guide 12, p. 150), ACUCOBOL-GT (Reference Manual 8.1.3, p. 2-10) and Hitachi (3021-3-602-50, p. 741) have spaces there too, which is not yet done here: write the spaces, or `X"09"`.
- In a literal of `EXEC SQL` of Pro\*COBOL [a tab is still refused](input/procobol-options.md#procobol-tab) (`USQ052`).

## Names of classes of Java

**A program whose class would hide one of Java which the translation uses gets a class with a number after the name.** The COBOL name stays: `CALL` and the messages have it.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LOCAL-DATE.
       PROCEDURE DIVISION.
           DISPLAY 'today'
           GOBACK.
```

Translate it and start the class with the number:

```sh
cobaltite java --dialect GC --classes -o out LOCAL-DATE.cbl
java -cp out LocalDate2
```

It shows:

```text
today
```

## Receivers and subscripts while bytes are not known

**A statement does what it does without such bytes, until it uses one of them.** Some bytes of the storage can be without a known value:

- new memory of `CBL_ALLOC_MEM` (Micro Focus), until all of it has a value or is given back;
- the rest of a record area after a shorter record (dialects of the IBM mainframe, and Micro Focus with `HOSTFD`);
- the item of `ACCEPT ... FROM ENVIRONMENT` where the variable is not there (Micro Focus);
- a parameter with `rest = "unknown"` in the [description of the input](input/README.md);
- a copy of the SQLCA, the targets of a block of PL/SQL which ended with an exception, and a NULL with `UNSAFE_NULL=YES`.

In such a run `run` and compiled programs looked for each item of a statement before it began, with the subscripts of before. Now an item which cannot be found is told only where the statement comes to it, and a receiver whose place an earlier one changes is looked at when its turn comes. Java did so already, but for `SET ADDRESS OF`.

`K` is 0 where nothing else is said, `E` is a table with values, and `TN` a table in such bytes:

| Statement | An earlier Cobaltite | Now |
| --- | --- | --- |
| `ADD 1 TO K E(K)`, also `SUBTRACT`, `MULTIPLY` and `DIVIDE ... INTO` | `a subscript of E is 0, and has to be from 1 to 3` | Goes on with `E(1)` |
| `COMPUTE C = 1 / K + E(K) ON SIZE ERROR ...` | `a subscript of E is 0, and has to be from 1 to 3` | The statements of `ON SIZE ERROR` |
| The same without `ON SIZE ERROR` | `a subscript of E is 0, and has to be from 1 to 3` | `division by zero` |
| `CALL "NOSUCH" USING E(K) ON EXCEPTION ...` | `a subscript of E is 0, and has to be from 1 to 3` | The statements of `ON EXCEPTION` |
| `STRING "abcdef" E(K) DELIMITED BY SIZE INTO A`, `A` has 3 characters; not GnuCOBOL | `a subscript of E is 0, and has to be from 1 to 3` | Overflow, goes on; Java still stops |
| `SUBTRACT 1 FROM K TN(K)`, `K` is 2, only `TN(1)` has a value | `TN is used, but what is in it is not known` | Goes on with `TN(1)` |
| `MOVE 2 TO TN(1) E(TN(1))` | `TN is used, but what is in it is not known` | Goes on: `TN(1)` is 2 when `E` is found |
| **`ADD 1 TO K TN(K)`, `K` is 1, `TN(2)` has no value, binary** | Went on with what was in the bytes | `TN is used, but what is in it is not known` |
| **After a shorter record, or after `ACCEPT ... FROM ENVIRONMENT` without the variable: `CALL "NOSUCH" RETURNING E(K) ON EXCEPTION ...`, or `SET Q1 TP(N + 1) TO NULL` with `N` in the storage of `Q1`, and later a use of other bytes without a value** | Went on with what was in the bytes | `... is used, but READ left it undefined`, or `but ACCEPT ... FROM ENVIRONMENT left it undefined`, at the later use |
| **Micro Focus: `SET ADDRESS OF NM E(TN(1) + 1) TO PT`, `TN` is in `NM`, `PT` is at new memory** | Went on, if `NM` had an address before | `TN is used, but what is in it is not known` |

After a shorter record the message is `TN is used, but READ left it undefined`.

**Only the statements in bold stop programs which went on.** `ADD` and `SET ADDRESS OF` give the message at that statement, `CALL` and `SET Q1` where the bytes are used later. This program, with `cobaltite run --dialect MF --format FREE TURN.cbl`, showed `2 00001` and now stops at the `ADD`:

```cobol
identification division.
program-id. TURN.
data division.
working-storage section.
01 p pointer.
01 rc pic 9(9) comp-5.
01 k pic 9 value 1.
linkage section.
01 t.
   02 tn pic 9(4) comp-5 occurs 3.
procedure division.
call "CBL_ALLOC_MEM" using p by value 6 0 returning rc
set address of t to p
move 5 to tn(1)
add 1 to k tn(k)
display k " " tn(2)
goback.
```

- **What to do:** give the item a value before the statement: with `move 0 to tn(2)` in front of the `add` it shows `2 00001`.
- **For `SET ADDRESS OF NM E(TN(1) + 1) TO PT` a value before the statement does not help**: it goes to the storage where `NM` was. This program stops at its last `SET`:

```cobol
identification division.
program-id. MOVED.
data division.
working-storage section.
01 pt pointer.
01 rc pic 9(9) comp-5.
01 old.
   02 ot pic 9(4) comp-5 occurs 3 value 0.
01 pg.
   02 e pointer occurs 3.
linkage section.
01 nm.
   02 tn pic 9(4) comp-5 occurs 3.
procedure division.
call "CBL_ALLOC_MEM" using pt by value 6 0 returning rc
set address of nm to address of old
set address of nm e(tn(1) + 1) to pt
display "after"
goback.
```

  Write three statements in its place:

```cobol
set address of nm to pt
move 0 to tn(1)
set e(tn(1) + 1) to pt
```
- For memory of `CBL_ALLOC_MEM`, `--unspecified UCA072=unguaranteed` takes the bytes as x"00", with a warning.

**This program goes on now**, with `cobaltite run --dialect MF --format FREE --input input.toml LOOKS.cbl`. It shows `size error` and `after`, as its translation does:

```cobol
identification division.
program-id. LOOKS.
data division.
working-storage section.
01 k pic 9 value 0.
01 c pic 9(3) value 0.
01 e-table value "123".
   02 e pic 9 occurs 3.
linkage section.
01 t.
   02 tn pic 9 occurs 3.
procedure division using t.
compute c = 1 / k + e(k)
  on size error display "size error"
end-compute
display "after"
goback.
```

```toml
format = 1
[[parameters]]
name = "T"
rest = "unknown"
[parameters.values]
"TN(1)" = 1
```

**Not yet so:** Java still stops for an operand of `STRING` or `UNSTRING` with a subscript which is not valid, also if the statement does not come to it. Test the subscript with `IF` before the statement. And two kinds still go on with undefined bytes, without a message: `CALL ... RETURNING E(1)` takes `E(1)` as given, also if no program gives it a value; and after `SORT`, `MERGE`, `RETURN`, `XML PARSE`, `CANCEL`, `FREE`, a report, a statement for messages or the screen, or `PERFORM` of a section with parameters, all bytes of the program are taken as given. Do not use the rest of a shorter record after these, or give it a value first.
