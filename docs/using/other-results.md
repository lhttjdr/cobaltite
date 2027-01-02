# Results which differ from those of an earlier Cobaltite

Which programs compute, write or show something else than with an earlier Cobaltite, and what to do.

Related: [semantic rules](../execution/semantic-rules.md) · [Java translation](../translation/java.md) · [all docs](../README.md)

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Micro Focus: a program with a `LOCAL-STORAGE SECTION` which calls itself, and changes a GO TO by ALTER | The change of one call was seen by the others | Each call begins with the GO TO as written, and has its own change behind the inner call. [Details](control-flow.md#results-of-earlier-builds-and-now) | nothing |
| Micro Focus: the same in an independent segment (50 and above) | The change was lost behind the inner call | It is there | nothing |
| Micro Focus: a method with ALTER, in `run` and compiled programs | The change stayed for the next INVOKE | Each INVOKE begins with the GO TO as written | Keep the state in an item of the object |
| IBM: ALTER in a program with `RECURSIVE`, or in a method | It ran | Refused before the run. [Details](control-flow.md#an-alter-which-ibm-refuses) | `GO TO … DEPENDING ON` with an item of `LOCAL-STORAGE`, or an `IF` |
| Micro Focus with a `LOCAL-STORAGE SECTION`, IBM with `RECURSIVE`: the index of a table in `LOCAL-STORAGE` or `LINKAGE` is SET in one CALL and used in the next one (run, compiled programs, Java, with the same status) | It kept its value | The run stops at `SEARCH` (status 3) and at a subscript outside of the table (a run-time error: 255 Micro Focus, 32 on Windows, 3 the others; 3 with `NOBOUND`); every other use is told by a warning, and has another number than before. [Details](calls.md#the-index-of-a-table-in-local-storage-or-linkage) | `SET` it at the start of each CALL, or keep the number in `WORKING-STORAGE` |
| The same programs, which use such an index before the first `SET` of the first CALL (run, compiled programs, Java) | `SEARCH` executed `AT END` (Micro Focus) or stopped at `WHEN` (IBM); others went on without a word | `SEARCH` stops with the message (status 3); the others are told; with `OLDINDEX` a subscript inside the table is told and goes on. [Details](calls.md#the-index-of-a-table-in-local-storage-or-linkage) | the same |
| GnuCOBOL and ISO 1985: an index of a table in `LOCAL-STORAGE` which is SET in one CALL and used in the next one | It kept its value | 1 at the start of each CALL, as with cobc 3.2; nothing is told. [Details](calls.md#the-index-of-a-table-in-local-storage-or-linkage) | `SET` it at the start of each CALL, or keep the number in `WORKING-STORAGE` |
| RM/COBOL, Hitachi, Fujitsu, ACUCOBOL-GT, NonStop and ISO 2002 and later: an index of a table in `LOCAL-STORAGE` SET in one CALL and used in the next one | It kept its value | Not run with a CALL by their built-in rules: RM/COBOL refuses CALL, Hitachi and Fujitsu lack run rules, and the others need `--rules`; the rules given decide the value and whether anything is told. [Details](calls.md#the-index-of-a-table-in-local-storage-or-linkage) | With `--rules`, `SET` it at the start of each CALL, or do not rely on the bytes |
| Micro Focus and IBM: a program or method which calls itself, and uses the index of such a table behind the CALL | It had the index of the inner CALL | It has its own | Nothing |
| The same with `PERFORM … TIMES` around the CALL, in `run` and compiled programs | It ended after the round of the inner CALL | All its rounds are executed | Nothing |
| Micro Focus: the same with two sections used as functions in one expression, or with a section which performs itself, in `run` and compiled programs | The result or the parameter of the inner CALL | Its own | Nothing |
| GnuCOBOL: an item of `PIC X(n) COMP-5` without a level 88 | `MOVE 65` stored the characters `65` and `DISPLAY` showed them; `CORRESPONDING` left the pair out; a group moved to it moved the characters | A number, as with cobc 3.2: `MOVE 65` stores X"4100" and `DISPLAY` shows 00065; `CORRESPONDING` adds the pair; a group moved to it moves its bytes. [Details](#gnucobol-pic-xn-comp-5-is-a-number) | Convert a file which an earlier Cobaltite wrote: describe the old record `PIC X(n)` and move it to the new item, then write its records again |
| GnuCOBOL: an unsigned counter counted below zero: `COMP-5`, `BINARY-SHORT UNSIGNED` and the like, `COMP` with `GC,GC+MF`, `GC,GC+IBM` or `GC,GC+MVS`, and `COMP` in `PERFORM VARYING` with any set | It held 1, and a loop which waited for a number above its start never ended | 65535, as with cobc 3.2; the loop ends. [Details](#a-single-integer-added-to-a-binary-item-of-gnucobol) | `COMPUTE N = N - 1` keeps the old result; or describe the item with `S` |
| GnuCOBOL: `PERFORM VARYING N` which counts upward to the largest number of its picture: `UNTIL N > 99`, `N PIC 99 COMP`; the same for `COMP-4` and `BINARY` with `GC`, `GC,GC+ACU` or `GC,GC+RM` | 0 came after 99 and the loop never ended | N is 100 and the loop ends, as with cobc 3.2; `DISPLAY` shows 00 with `GC`, 00100 with `GC,GC+RM` and `GC,GC+BS2000`, and a `MOVE` to a larger item gives 100 | Nothing |
| `-std=bs2000`, for which `GC,GC+MVS` was the advice | `COMP` past its picture kept its bytes, and `PERFORM` ended as on the mainframe | Use `GC,GC+BS2000`: it cuts `COMP` and has the `PERFORM` of `-std=default`, as cobc. With `GC,GC+MVS` a `COMP` item counted below zero holds 65535 now | Write `GC,GC+BS2000` |
| GnuCOBOL with `GC` or `GC,GC+ACU`: [`DISPLAY` of a `COMP`, `COMP-4` or `BINARY` item whose bytes hold more than its picture](#a-single-integer-added-to-a-binary-item-of-gnucobol) | All digits of its bytes, not only those of its picture | The last digits of its picture, as with cobc 3.2: 65535 shows `5535` for `PIC 9(4) COMP` | Use a larger picture, or `MOVE` it to `9(6)` where all digits are wanted |
| GnuCOBOL, IBM and ISO 1985: [`JSON GENERATE` and `XML GENERATE` of a `COMP-5` item whose bytes hold more than its picture](#a-single-integer-added-to-a-binary-item-of-gnucobol) | All digits of its bytes: 65535 | The digits of its picture, as with cobc 3.2: 5535; Java does too | Write a larger picture if all digits are wanted |
| GnuCOBOL and ISO 1985: `DISPLAY` of a `COMP-1` or `COMP-2` with an exponent below 10 | `1.2345679E+08`, `9.9999997E-06` | `1.2345679E+8`, `9.9999997E-6`, as cobc 3.2 (measured) | Nothing, or change a record or comparison which expects the zero-padded exponent |
| GnuCOBOL: an operand of four bytes without a sign above 2147483647, in `ADD` or `SUBTRACT` | The number itself | The number less 4294967296, as with cobc 3.2 | `COMPUTE`, or an operand of `PIC 9(10)` |
| Dialects of the IBM mainframe: [a result on the way with more than 30 digits](#more-than-30-digits-on-the-way), or 31 with `ARITH(EXTEND)` | `ON SIZE ERROR`, or the run stopped; Java computed with all digits | Its first digits are lost, with a warning, and the run goes on | Change the order of the operations |
| Java with a dialect of the IBM mainframe: [`DIVIDE … REMAINDER` whose quotient has more than 30 digits](#more-than-30-digits-on-the-way) | `ON SIZE ERROR`; without the phrase no warning, and in some cases another remainder | The first digits of the quotient are lost, with a warning, as with `run` | Ask before whether the quotient fits, and translate again |
| GnuCOBOL: [`WRITE` or `REWRITE` of a record which is too short, or `REWRITE` of one which is too long](#a-record-which-is-too-short-or-too-long), while the file is not open for it | Status 44 | 48 for `WRITE`, 49 for `REWRITE`, 43 for a `REWRITE` without a `READ` | Test these statuses too |
| GnuCOBOL: [a tab in a literal](#a-tab-in-a-literal-of-gnucobol) | The literal had the tab, X"09" | It has spaces up to the next stop, as with cobc 3.2: other characters, and often another length | Write `X"09"` where a tab is meant; compile and translate again |
| All other dialects: the same, and `WRITE` of a record which is too long | Status 44 | The run stops there with `UFI056` | Open the file first, or accept the statuses of GnuCOBOL with `--unspecified UFI056=unguaranteed` |
| IBM, ISO 1985 and Micro Focus: [`STRING`, `UNSTRING` or `INSPECT TALLYING` which changes a subscript of its own operands](string-subscripts.md) | Some operands had the changed subscript | All have the one of before the statement | Use two statements where the changed one is wanted |
| All dialects: [`MOVE` to several items](move-subscripts.md) which changes the subscript of what it sends, or the sender itself | A receiver of another kind behind it, such as a group, got the element of the changed subscript | All get what the sender was before the statement. With GnuCOBOL a sender without a subscript and without reference modification is read again for each receiver | Use two statements where the changed one is wanted |
| IBM, ISO 1985, Micro Focus and RM/COBOL: [`MOVE`, `ADD` or `SUBTRACT` with `CORRESPONDING`](move-subscripts.md#corresponding) whose pair changes the subscript of a group | The next pair used another element | All pairs use the element of before | Use one statement for each pair |
| IBM, ISO 1985, RM/COBOL and Micro Focus: [`INITIALIZE`](move-subscripts.md#initialize) which changes a subscript of its own operands | Later items had the changed subscript | All have the one of before the statement; the run stops if that is used and not valid | Write one `INITIALIZE` for each item where the changed one is wanted |
| IBM (Enterprise COBOL 6.4, PDF p. 470), ISO 1985 (ANSI X3.23-1985, VI-128), Micro Focus (HRLHLHPDFC03), RM/COBOL (RM/COBOL 12, PDF pp. 195 and 423) and Hitachi (ISO/IEC FCD 1989:2001, PDF p. 549): [`SET` of several index-names or index data items](move-subscripts.md#set), or `UP BY` or `DOWN BY`, where an earlier receiver changes the sender or its subscript, as `SET JX IX TO TI(JX)` | The later ones got what the changed subscript gave | All get the value of before the statement | One `SET` for each, where the changed one is wanted |
| IBM: [`SET` of several pointers](move-subscripts.md#set); IBM and Micro Focus: of several object references, where an earlier one is in the storage of a subscript of a later one | The later one was found with the changed subscript | With the subscript of before the statement | The same |
| IBM and Micro Focus: [`SET` between two items which share storage](overlapping-operands.md#when-set-shares-storage), as a pointer to one which redefines it | It ran | The run stops with `URR061` | Give one of them storage of its own, or accept the point |
| IBM, Micro Focus and ISO 1985: a contained program which [describes an `EXTERNAL` record or file of the program around it again](#two-names-of-one-storage), and `INITIALIZE … REPLACING` or `UNSTRING` whose first receiver is the subscript of the next one by the other name | The element of the new subscript was set, `T (4)` | The element of the subscript before the statement, `T (1)`, as with one name | Nothing. If the other element is wanted, write two statements |
| The same programs, IBM and Micro Focus: a statement which [reads the item by one name and changes it by the other](#two-names-of-one-storage), as `MOVE K TO N` | It ran | The run stops with `URR061` | An item of its own between the two, or accept the point |
| IBM, Micro Focus and ISO 1985: a contained program which [describes an `EXTERNAL` record or file of the program around it again](#two-names-of-one-storage), and `MOVE T (K) TO N G1` whose first receiver changes the subscript `K` of the sender and whose second receiver is a group | The sender was found again for the group: `33` and then `35`, or a subscript of 0 | The sender is found once, before the first receiver: `33` twice | Nothing |
| Micro Focus with `TRUNC"ACU"` (`DIALECT"ACU"`): a contained program which [describes an `EXTERNAL` record or file of the program around it again](#two-names-of-one-storage), and a `MOVE` to a `COMP-5` item of the record and to another item of the same record, as `MOVE 1234 TO K N` | It ran: the two descriptions were two records | Refused before the run: `not supported: moving to K and to what is in the same record, as with TRUNC"ACU" it gets its number after them`; the same program with one description was refused before too | Two statements, the `COMP-5` item in a `MOVE` of its own |
| RM/COBOL: a contained program which [describes an `EXTERNAL` record or file of the program around it again](#two-names-of-one-storage) | An `EXTERNAL` record was refused, as RM/COBOL fills it with its fill character (User's Guide, second edition, pp. 205, 367); an `EXTERNAL` file needs rules for files which RM/COBOL has not | Refused before the run, as before; on an `EXTERNAL` file, in `UNSTRING` whose receiver is also the subscript of the next, the run also names the rule `run.string-subscripts`, which RM/COBOL has not | Nothing; RM/COBOL has no rules for files and for `run.string-subscripts` yet |
| Micro Focus: a file with [`SAME AREA`](#two-names-of-one-storage) whose record was given to a `CALL`, and the record of another file of the clause beside a function which calls a program | It ran, with a value which the order decides | Refused before the run | `MOVE` the result of the function first |
| Micro Focus with `SAME AREA`, IBM with `SAME AREA` for indexed or relative files: `check` and `lint` of [a statement which reads the record of one file and changes that of another](#two-names-of-one-storage) | Told nothing, though the run stopped there | The warning `check.storage.shared`; the exit status stays 0 | An item of its own between the two |
| Micro Focus and RM/COBOL with `SAME AREA`, IBM with `SAME AREA` for indexed or relative files: `lint` of an item which no statement names, over the bytes of a used item [in the record of another file](#two-names-of-one-storage) | `DAT010`, never referenced | Not told, as with `SAME RECORD AREA` | Nothing |
| GnuCOBOL: `MOVE P(I) TO N G`, a number of `USAGE DISPLAY` with a subscript and a sign which is not valid, such as `12A`, to several items | The sign was made valid in `P(I)` too | `P(I)` stays as it is, as with cobc 3.2; `G` gets the valid number as before | `MOVE P(I) TO N`, then `MOVE P(I) TO G`, where `P(I)` is to be corrected |
| IBM with `URR061=unguaranteed`: [`MOVE` to several items](overlapping-operands.md#go-on-with-the-steps-in-order), where one has changed the sender and a later one starts within it | The later one got what the statement had put there | It gets what the sender was before the statement | None, or move the sender to an item of its own |
| GnuCOBOL: [a position such as `A(W + W:1)` which is computed from numbers with decimals, or with a division](strings-functions.md) | The sum was cut | Each operand and each quotient is cut, as cobc 3.2 does | Compute the position into an integer item first |
| GnuCOBOL: a `REWRITE` of an indexed file whose record would double a key, in a program which looks at the `FILE STATUS`: with `ACCESS SEQUENTIAL` the prime key was changed after the `READ`, and another record has it or an alternate key without `DUPLICATES`; in Java also with `ACCESS RANDOM` or `DYNAMIC`, where no record has the prime key and another one has the alternate key | 21 | 22, as with cobc 3.2. `INVALID KEY` is executed and no record is changed, as before. In one case cobc does otherwise: where another record has the changed prime key and the file has no alternate key, or only ones with `DUPLICATES`, it gives 22 and loses the record which was read; here that record stays | Ask for 22 where the program asks for 21, or write `INVALID KEY` |
| Java, GnuCOBOL and ISO 1985: `READ` of [a sequential file with records of one length whose last record is cut off](../translation/java.md) | The run ended with `reading a whole record of F (…) failed with the status 04` (GnuCOBOL: `00`) | The run goes on, as with `run`: status 04, GnuCOBOL 00; the next `READ` is at the end. Behind what was read the record has what was there before | Translate the program again. Look at the `FILE STATUS` for 04 (ISO 1985), and do not use the rest of the record: the standard calls it undefined |
| Java: `WRITE` or `REWRITE` in an open file with records of several lengths, where `OCCURS DEPENDING ON` makes the record shorter than the shortest one | The record was written, status 00 | Not written, status 44, as with `run`; [Micro Focus and IBM stop the run](occurs-count.md) | Translate again, and write the files again |
| Java with Micro Focus, IBM or ISO 1985: [`WRITE` or `REWRITE` of a record which `OCCURS DEPENDING ON` makes shorter](#the-end-of-a-short-record-in-java), in a file whose records all have one length and which is not a printer file (`LINAGE`, `REPORT` or `WRITE … ADVANCING`; but see [Micro Focus files with both kinds of `WRITE`](files.md#a-report-which-has-write-with-and-without-advancing)) | Spaces behind the short record | What the record area has there, often the end of an earlier record, as with `run` | Translate again; where you want spaces, move them to the record before each one is filled |
| Java: [`ON EXCEPTION` and `NOT ON EXCEPTION`](#exceptions-of-environment-value) of `DISPLAY … UPON ENVIRONMENT-VALUE` or `ENVIRONMENT-NAME` | Micro Focus: neither was executed; GnuCOBOL: refused | Executed, as with `run` | Translate again |
| Java: [`PIC N` items](#national-characters-in-java) compared with `ZERO` or `SPACE`, in class conditions, reference modification, `STRING`, `UNSTRING` and `INSPECT` | Bytes were taken for characters | Each national character is one position, as with `run` | Translate again |
| Java: [`PERFORM … VARYING … AFTER`](#after-with-an-expression-in-from-in-java) whose `AFTER` has an expression with an operator in `FROM`, as `AFTER J FROM M + 1` | `J` got the wrong step: the loop never ended, or had wrong rounds | `J` takes the step of its `BY`, as with `run` | Translate again |
| Java with IBM, ISO 1985, Micro Focus and GnuCOBOL: [`STRING` or `UNSTRING` which does not come to an operand that is not there](string-subscripts.md#an-operand-which-is-not-there), as `E(K)` with 0 in `K` behind an overflow | The run stopped: `a subscript of E is 0, and has to be from 1 to 3` | Goes on, as with `run` | Translate again |
| Java: [`DIVIDE … REMAINDER` with `P` in the `PICTURE` of the quotient](#a-remainder-after-a-quotient-with-p) | Another remainder | That of what the quotient has | Translate again |
| Java: a group used as a whole, in which [a number is redefined by another item](#the-first-value-of-a-group-in-java) and the program names neither of the two | The group had zeros in their place | It has the characters of its `VALUE`, or without one the bytes of data without a `VALUE`, as with `run` | Translate again |
| Java: [an item which redefines a shorter one](#the-first-value-of-a-group-in-java), where the program names both or the group, and the record area of a file whose first record is shorter than another one | What the longer one has behind the end of the first had spaces at the start | It has the end of the `VALUE` of the group, or without one the byte of `run.data-without-value` (spaces or the byte of `DEFAULTBYTE`; X"00" for IBM), and X"00" for GnuCOBOL | Translate again |
| Micro Focus and RM/COBOL, in Java only where the program does not name the shorter record or has `NOBOUND` and `NOBOUNDOPT`: [a record of level 01 or 77 which a longer one redefines](#behind-a-record-of-data), where the program reads what is behind the end of the first one before it sets it | It had X"00" there | It has the byte of `run.data-without-value`: spaces, or the byte of `DEFAULTBYTE` | Compile and translate again. Where you want X"00", move `LOW-VALUES` to that part first |
| Java with GnuCOBOL and the rules `GC+MF`, `GC+ACU` or `GC+RM`: [the same](#behind-a-record-of-data), where the program names both records | It had spaces there | It has X"00", as with `run` and with cobc 3.2 | Translate again. Where you want spaces, move them to that part first |
| Java, where the rules keep the sign of zero (Micro Focus by default; `run.sign-of-zero`): [a zero with a minus sign which a number has from the `VALUE` of its group](#the-first-value-of-a-group-in-java), such as `VALUE "000p"` with a `PIC S9(4)` in it | The sign was lost, without a message | A `MOVE` to another number takes it along, and one to an edited item which shows signs stops the run (`UAR022`), as with `run` | Translate again. To have no sign, `ADD 0` to the item first |
| Java, Micro Focus: `DISPLAY` of a number with `SIGN … SEPARATE` whose sign is neither `+` nor `-`, as a space which came through a `REDEFINES` or a group | It was shown with a `+`: `+012` | The run ends with error 163, as with `run`. With spaces in the digits too, as where nothing was set, the spaces are shown and the run goes on, in all three ways | Put a sign there, or ask `IF … NUMERIC` before the `DISPLAY` |
| `run`, compiled programs and Java, with IBM mainframe dialects, and with Micro Focus and `ARITHMETIC"OSVS"`, `"VSC2"`, `"ENTCOBOL"` or `"OS390"`: [the same statement](#a-remainder-after-a-quotient-with-p) | The remainder of the whole quotient | That of what the quotient has | Compile and translate again. For the whole quotient, divide into an item without `P` |
| IBM mainframe dialects: [the same statement](#a-remainder-after-a-quotient-with-p) with `ROUNDED`, or with a numeric-edited quotient | Ran | Refused before the run (`UAR026`) | Divide into an item without `P`, or accept the remainder of what the quotient has |
| Micro Focus with `REMAINDER"2"`: [the same statement](#a-remainder-after-a-quotient-with-p) | Ran | Refused before the run (`UAR025`) | Divide into an item without `P`, or accept the remainder of what the quotient has |
| Micro Focus without the options of a precompiler: `EXEC SQL` with [a binary host variable of more than 8 bytes](input/sql.md#binary-host-variables-of-more-than-8-bytes-without-procobol), such as `PIC S9(19) COMP-5` | Ran | Refused before the run | Give the options of the precompiler, or take a `COMP-3` item and move it |
| Pro\*COBOL: [a block of `EXEC SQL` or `EXEC ORACLE` of which a word is in `REPLACING`, or in which a `COPY` stands](input/procobol-options.md#procobol-exec-sql-in-replacing); also one which `REPLACE` makes over a copybook, or which a `REPLACE` statement of a copybook changes, with `USR013=unguaranteed` | Ran | Refused before the run | Write the whole block in the program or in a member of `EXEC SQL INCLUDE`; against a `REPLACE` of a copybook write `REPLACE OFF` before it |
| OpenESQL or Db2 with little-endian rules: [a COMP item or a COMP indicator behind an SQLDA](input/openesql.md#sqlda-order-of-bytes) | The number, or the value for an indicator such as 200 | The bytes swapped, or NULL, mostly with a warning; a COMP-5 one is right now. SQLTYPE 448 and 456 of OpenESQL before Server Express 2.0, and with 8192, and all of these types with HiRDB or without a precompiler, are refused | Add 8192 or 4096 to SQLTYPE with OpenESQL, or declare the item COMP-5 |
| `EXEC SQL` with Db2: [a `COPY` statement in the block](input/procobol-options.md#procobol-exec-sql-in-replacing) | Ran with the text of the copybook | Refused before the run | Write the text of the copybook in the block |
| `EXEC SQL` of any precompiler: a `COPY` statement [in the block](input/procobol-options.md#procobol-exec-sql-in-replacing) whose copybook is missing, or without `--preprocess`; with Pro\*COBOL also `-INC` and `++INCLUDE` there | Ran, and the database got `COPY NOPE.` as text | Refused before the run | OpenESQL: give `--preprocess` and the folder of the copybook with `-I`; Pro\*COBOL and Db2: write the text in the block |
| Pro\*COBOL: [a host variable whose entry or group `REPLACE` changes](replace.md#replace-in-exec-sql), with COMP5=YES also another binary item; and `EXEC ORACLE` which `REPLACE` changes | Ran | Refused before the run (`USR013`) | Write the text as it is to be; `--unspecified USR013=unguaranteed` keeps the result |
| Micro Focus, IBM, ISO 1985, Fujitsu, RM/COBOL, ACUCOBOL-GT and NonStop: [a `REPLACE` with `END PROGRAM` on its line](replace.md#end-of-replace), and a second program behind it; but for Micro Focus also with `END PROGRAM` on a line of its own | The second program was replaced too | `REPLACE` ends with its program. A name which it made there is not defined now | Write the `REPLACE` again in front of the second program |
| IBM, ILE COBOL, GnuCOBOL, Fujitsu, RM/COBOL, NonStop and ISO 1985, and without `--dialect`: [a `COPY` in a comment-entry](copybooks.md#a-copy-in-a-comment-entry), as `AUTHOR. COPY WHO.` | Its copybook was copied, or told as missing | The word is a part of the comment | Write the `COPY` behind the comment-entry, on a line which begins in area A |
| Micro Focus with `DOSVS`: [a `COPY` in a comment-entry](copybooks.md#a-copy-in-a-comment-entry), as `AUTHOR. COPY WHO.` | The word was a part of the comment: no copybook was looked for | It is a `COPY` statement, as with `OSVS`: the copybook is copied, or told as missing | Write the comment-entry without a `COPY` and a name |
| Every dialect: [a `REPLACE` in a comment-entry](replace.md#end-of-replace), as `AUTHOR. SMITH. REPLACE …`; with Micro Focus only where another `REPLACE` stands in front of `AUTHOR.` on its line, or behind another word on the line before | It was done | A part of the comment | Write the `REPLACE` in front of the comment-entry |
| `EXEC SQL INCLUDE` behind one on its line which is not done, as its member is missing | Its member was lost too, and `check` told its items as not defined | Its member is read; the program is still refused, for the first one | Correct the first one |
| Pro\*COBOL: [a host variable whose entry is partly in a copybook of `COPY`](input/procobol-options.md#procobol-host-partly-in-copy), such as `01 P COPY M.`, or in its `REPLACING` | Ran | Refused before the run | Write the whole entry in the program or in a member of `EXEC SQL INCLUDE`; where the copybook has only `VALUE`, the period or a comment, `--unspecified USQ140=unguaranteed` keeps the result |
| Pro\*COBOL: [a host variable described by an entry of a copybook](input/procobol-options.md#procobol-host-partly-in-copy): a level 78 in its `PICTURE` or `OCCURS`, `SAME AS`, a type, a level 66, or `REPLACE` over the whole entry | Ran | Refused before the run | Write what describes it in the program or in a member of `EXEC SQL INCLUDE` |
| Pro\*COBOL with COMP5=YES: [a binary item whose `USAGE COMP` is written in the `REPLACING` of a `COPY`](input/procobol-options.md#procobol-comp5) | `COMP-5` | `COMP`, as in a copybook | Declare it `COMP-5` where that is wanted |
| Pro\*COBOL with COMP5=YES: [`WHENEVER ... DO CALL "SUB" USING SQLCA`](input/procobol-options.md#procobol-comp5-sqlca), or another area which Oracle writes | Ran | Refused before the run (`UDT053`), as `CALL "SUB" USING SQLCA` | Include `SQLCA5`, or accept COMP-5 with `--unspecified UDT053=unguaranteed` |
| Pro\*COBOL: [`WHENEVER ... DO CALL "SUB" USING P`](input/procobol-options.md#procobol-host-partly-in-copy) with a second item P in a copybook of `COPY` | The one in the program was passed | Refused before the run, as P is ambiguous for COBOL | Give the item a name of its own, or `MOVE` it to such an item and name that one |
| Pro\*COBOL with COMP5=YES: [a `COMP`, `COMP-4`, `BINARY` or `VARYING` item whose entry has a `COPY` in it, or whose `PICTURE` needs a level 78 of a copybook](input/procobol-options.md#procobol-comp5), such as `01 N COMP COPY P9.` | `COMP-5` | Refused before the run (`USQ141`) | Write the whole entry, or declare it `COMP-5`; `--unspecified USQ141=unguaranteed` keeps `COMP-5` |
| Pro\*COBOL 8.0.5 to 11.2 (`--sql oracle:8.0.5` to `oracle:11.2`): [a host variable with `JUSTIFIED`](input/sqlca.md#justified-host-variables) | Ran, with the text at the left | Refused before the run (PCB-00214) | Use an item without the clause in the SQL and move the text, or give the version of the precompiler, 12.1 or later |
| An exit status, a RETURN-CODE or a number of the screen from an item [which got a NULL without an indicator](input/openesql.md#null-without-an-indicator): a `FETCH` of OpenESQL, or Pro\*COBOL [with UNSAFE_NULL=YES](input/sqlca.md#programs-whose-numbers-and-texts-change) | With `run`: the old value, without a word, for the status of the first program from `GOBACK RETURNING` or `GIVING` of the item or from RETURN-CODE, and for the RETURN-CODE of a called program with a system area (Micro Focus); `STOP RUN GIVING` or `RETURNING`, a called program's RETURNING item and a called program without a system area already ended with the message. Compiled: with `UNSAFE_NULL=YES`, the old value, without a word, for the RETURN-CODE of a called program and for the screen numbers, while the status of the first program already ended with the message; a `FETCH` of OpenESQL ended at the `FETCH`: "not supported in a compiled program" | The run ends there with a message and the status 3 | Give the item a value where the NULL came, or use an indicator |
| Java, Micro Focus: [`CALL` or `INVOKE` with `RETURNING` or `GIVING` an item without an address](returning.md#the-item-has-no-address-in-java) | The called program ran first, and then the run ended, or went on if nothing was stored | The run ends at the statement, as with `run` | Give the record an address before the `CALL`, and translate again |
| Java, Micro Focus: a `CALL` with a part which starts in an item, such as `L(I:2)`, or `USING` a group with `OCCURS UNBOUNDED`, of a program which never uses that parameter; not yet where the parameter itself has `OCCURS UNBOUNDED` | `javac` refused the class | As with `run` | Translate again |
| Java: [an index-name with `INIT-BY-TYPE`](#the-first-value-of-an-index-name) of Micro Focus | Another value | 1 | Translate again |
| Java: [the bytes which `SYNCHRONIZED` leaves free](#bytes-which-synchronized-leaves-free) | A space for X'00' | As with `run` | Translate again |
| Java: [characters which are no digits](#characters-which-are-no-digits) in the numbers of a group, by a `MOVE` to the group or from a program called | Digits were made of them | They stay, as with `run` | Translate again |
| Java: a dialect of the IBM mainframe, [a `MOVE` to a part of a record area](#the-rest-of-a-record-area) after a shorter record was read | The rest was taken as defined | The run stops where the rest is used, as with `run` | Read only what the record has, or fill all of it |
| Dialects of the IBM mainframe: [an item which a shorter record left undefined](#items-which-a-shorter-record-leaves-undefined) in a comparison of pointers, `ADVANCING`, `LINAGE`, `JSON GENERATE`, `XML GENERATE`, as `RELATIVE KEY` or as the program name of `LINK` or `XCTL` | The run went on with what was in the bytes | The run stops there | Test the length of the record first |
| Dialects of the IBM mainframe: [`CALL` with a part of a shorter record](#a-call-with-a-part-of-a-shorter-record) `BY REFERENCE` | The run stopped at each such `CALL`, as `F is used` | It goes on, and stops only if the parameter is longer than the argument and reaches undefined bytes | Nothing, or give the parameter the length of the argument |
| Java with a dialect of the IBM mainframe: [`CALL` with a part of a record whose length is in an item](#a-call-with-a-part-of-a-shorter-record), as `R(1:L)`, for a longer parameter | Spaces behind the `L` characters | The bytes which the record has there, as with `run`; the run stops if a shorter record left them undefined | Translate again; where you want spaces, move the part to an item first and pass that |
| Java with a dialect of the IBM mainframe: a recursive program reads a shorter record while a program which it called still has a part of it, and [passes that on to a longer parameter](#a-call-with-a-part-of-a-shorter-record) | The run went on | The run stops at that `CALL`, as with `run` | Give the parameter the length of the argument |
| Dialects of the IBM mainframe: an item after `RETURNING` which a shorter record left undefined, [used in `ON EXCEPTION`](#a-call-with-a-part-of-a-shorter-record) or `ON OVERFLOW` | The run went on with what was in the bytes | The run stops where the item is used | Put a value into the item in that phrase first |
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
| GnuCOBOL: [Ctrl+Home, Ctrl+End and Ctrl+T at a terminal](screens.md#examples) in an `ACCEPT` on the screen | Ctrl+Home and Ctrl+End were Home and End, Ctrl+T did nothing | They ring the bell and start the time of `TIMEOUT` again, as with cobc 3.2 | Press Home and End without Ctrl |
| Micro Focus: [Tab, Backtab, the arrows, Home, End and Undo in an `ACCEPT` on the screen](screens.md#where-the-keys-go), Clear to end, Clear field, and Enter with `FULL`, at a terminal or in `keys` of a description of the input; `CURSOR` on a decimal point; Insert at a terminal of UNIX | Some went to another place: Backtab from the middle of a field to the field before, Down to the start of the next field, Home to the start of the field. Clear to end and Clear field cleared all lines of a field, and Clear to end nothing after the last place was typed. Enter refused by `FULL` put the cursor at the start. With `CURSOR` on the decimal point of a number, what was typed came before it | As the key functions of Adis: what is typed after them comes into another place. The clears take the line of the cursor, with the last character. After a refused Enter a text goes on where it was, and an edited number at its decimal point. With a digit before the decimal point, `CURSOR` on the point is the digit behind it. On UNIX Ctrl+T is the key of insert mode, and Insert does nothing. The run can warn where End, Left, Right, Tab, Up or Down stop behind a text with `PROMPT` (`USC053`), and after Undo (`USC054`) | Change the `keys` with these keys where the old result is wanted |
| Micro Focus: [a clause at a group of the Screen Section](#clauses-of-a-group-on-the-screen), such as `01 S BLANK SCREEN JUSTIFIED` | Some counted only for the group itself, `JUSTIFIED` not at all | They count for the items in the group, as at each item; `BELL`, `ERASE`, `BLANK LINE` and `SIGN` are refused there (`USC051`, `USC052`) | Write the clause at the items which are to have it |
| Micro Focus: [`EXTERNAL AS "rec"` in one program and `AS "REC"` in another](calls.md#capital-and-small-letters-in-external-as), or `01 REC EXTERNAL.` and `AS "rec"` | One record | Two records, each with its own content; nothing tells it | Write the literal with the same letters in all programs |
| `EXEC CICS`: [browses, `READ` of entry-sequenced and relative files, `EIBRCODE`, and `EIBRSRCE` of `START`](../execution/cics.md#browses-which-changed) | A generic browse left out records or gave them again; an address or number without a record gave the next one; the run went on after `NOTFND` in a browse | As the pages of CICS have it; the run stops where they leave the record open (`UCI053`, `UCI054`, `UCI056`) | See the table there, with an example for each stop |
| DL/I: [`REPL` and `DLET` after other calls, the place of a new segment, and parentage](../execution/dli.md#calls-which-changed) | `DJ` for a second `REPL`; the command codes of `ISRT` were not used; `GNP` went on after an `ISRT` elsewhere | As the pages of IMS have it; `F` and `L` together stop where no page decides (`UDL005`) | See the table there, with examples |
| GnuCOBOL, IBM and ISO 1985: [two runs at once with one relative or indexed file](#a-relative-or-indexed-file-which-another-run-has-open), of which one writes it | Status 00 for both, and a change could be lost without a word | The second `OPEN` has the status 61 (GnuCOBOL) or 93 (IBM); with ISO 1985 the second run stops | Run them one after the other, or ask for the status and come again later |
| Micro Focus: [`OPEN` of a relative or indexed file](#a-file-of-a-calling-program-of-another-dialect) which a calling program of GnuCOBOL, IBM or ISO 1985 has open, with `run` and compiled | Status 00 | 9/065, unless both are open `INPUT`, as in Java before | `CLOSE` the file before the `CALL` |
| Micro Focus: a second [`CBL_OPEN_FILE`](library-routines.md) of one run, to write a file which the run reads with deny-mode 3, while another run reads it too | `run` and compiled programs: the run stopped in each case. Java: 14657 in each case | 14657 where the other run denies writing. Where both could have the file the run stops, in Java too, as that is not done here | Close the file in the other run first, or ask for `RETURN-CODE` 14657 and try again later |
| Micro Focus: `CBL_OPEN_FILE` to read a file which another run reads, after a handle of that run to write it could not be opened or was closed | Denied, or the run stopped | The file is opened | Nothing |
| IBM and ISO 1985: [two `SELECT`s of one run on one indexed file](#two-selects-on-one-indexed-file) which are open together, one of them to write | The change of the one closed first was lost without a word, and the other one read old records | Both changes are kept, and each reads what the other one wrote. 39 for the second where the two have other keys or another record length | The same keys and record length in both |
| GnuCOBOL, IBM and ISO 1985: [two `SELECT`s of one run on one relative or indexed file, with other record lengths](#two-selects-with-other-record-lengths) | 00 for both where both only read, or 00 and a spoiled file, or 39, by the size of the file | 39 for the second; with GnuCOBOL the run stops, also where both only read | The record with which the file was made in both |
| IBM and Micro Focus: [a statement between an own item and the parameter or address by which the program gets it back](overlapping-operands.md#an-own-item-which-comes-back-as-a-parameter), as `MOVE GIVEN(3:6) TO KEPT(1:6)` after `CALL "AGAIN" USING KEPT` | It ran without a message, and `KEPT` had `CDEFGHGH` | The run stops there (`URR061`) | Move the parameter to an item of its own first; `--unspecified URR061=unguaranteed` keeps the result, with a warning |
| IBM and Micro Focus: [an operand without an address, or with a subscript out of range, to which the statement does not come](overlapping-operands.md#an-operand-which-is-not-there), as the `REMAINDER` of a `DIVIDE` by zero | The run stopped before the statement if another operand could share storage with it | It goes on, and if the statement has another error, the one it comes to first is told | Nothing |
| Micro Focus, IBM and GnuCOBOL: [a statement with an element whose subscript has a reference modification](#a-reference-modification-within-a-subscript), such as `T(FUNCTION NUMVAL(P(1:1)))` | Arithmetic and other statements with a number were refused; a few which do not take such an item ran | As with `T(2)`: the first run, the others are refused before the run | Nothing for the first; for the others describe the item with `PIC X`, or move it over one |
| Micro Focus: [a record sequential file on disk which has `WRITE` with and without `ADVANCING`](files.md#a-report-which-has-write-with-and-without-advancing), as a report with a heading `AFTER ADVANCING PAGE` | A record without the phrase was on a new line | It follows what is there, as long as the record area | Write `AFTER ADVANCING 1 LINE` in every `WRITE`, or assign the file to `LINE ADVANCING FILE`. `check` and `lint` name each place (`FIL003`) |
| Micro Focus: a script which compares the error output of `run` or `compile`, or the info `run.rules.assumed` of `--json` | Each run had "What the program does may depend on rules which are only assumed" with the same seven rules | Only [the rules which the program uses](../execution/semantic-rules.md#assumed-rules-of-micro-focus) where no page tells, and no message where there is none | Compare without this line |
| Micro Focus 3.0 (`MF:VC-3.0`) with a `DIALECT` of the IBM mainframe: [`DISPLAY` of a number of `USAGE DISPLAY` with `S`](numbers.md#release-30-with-a-dialect-of-the-mainframe) without `SEPARATE` | `012-` for -12 | `01K`, the characters which are stored; `01r` with `CHARSET"ASCII"` | Write `SIGN TRAILING SEPARATE`, or show an edited item |
| `java`, with the dialects of IBM and Micro Focus: a program which depends on [a rule which is only assumed](rule-files.md#rules-which-are-only-assumed) | No message | A line on the error output when it is translated; the Java code and the exit status are the same | Look at the exit status, not at the error output |
| Micro Focus with `TRUNC"ACU"`, also by `DIALECT"ACU"`: `MOVE` to a `COMP-5` item whose bytes are given, as `PIC 9(4) COMP-5 (4)`, or through a level 66 of a `COMP-5` item | The number was not cut to the picture: of 123456789 the 4 bytes of `COMP-5 (4)` kept all, and the 2 bytes of `PIC 9(4) COMP-5` through the level 66 kept 52501 | Cut to the digits of the picture, 6789, as for `COMP-5` | Describe the item with as many digits as the number has |
| Micro Focus with `TRUNC"ACU"`, in Java: any `MOVE` or `INTO` to a `COMP-5` item | Refused before the run | Runs, as with `run` | Nothing |
| Micro Focus with `TRUNC"ACU"`: `MOVE`, also with `CORRESPONDING`, or `INTO` of a group to a `COMP-5` item | The run stopped with error 163 | The bytes of the group, as without the directive | Nothing |
| Micro Focus with `TRUNC"ACU"`: `MOVE` or `INTO` of an item which shares storage with the `COMP-5` item, as one which `REDEFINES` it | Ran | Refused by default, the point [`URR061`](overlapping-operands.md), as without the directive | Move it to an item of its own first |
| Micro Focus: `$IF OSVS SET` after `$SET DOSVS` (HRCDRHCDIR4Y) | Not true | True, as `DOSVS` sets `OSVS` | Ask `$IF DOSVS SET` first, where the two are to be told apart |
| Micro Focus from 9.0 on, or without a release, without a platform: [`>>IF`, `>>EVALUATE` or `>>DEFINE` with `__unix` or `__windows`](directives.md#conditions-of-if-and-if) | Ran the statements of both branches, without a message | The branch which counts on both platforms runs; if they differ, the program is refused before the run | Give `platform` in a rule file, or `--define __unix` or `--define __windows` |
| A run with programs of Micro Focus and of another dialect: [a number below zero whose digits are cut to zero](#the-minus-sign-of-a-zero-in-a-run-of-two-dialects), such as `MOVE` of -10000 to `PIC S9(3) COMP-3` | Whether the zero keeps its minus sign went by the first program of the run | By the program with the statement: one of Micro Focus keeps it, one of another dialect does not. So a program of Micro Focus which another one calls can show `-0`, and stops with `UAR022` at a `MOVE` of such a zero to an edited item which shows signs | Write `ADD 0 TO` the item before that `MOVE`, or accept it with `--unspecified UAR022=unguaranteed`; look at groups and files which both dialects use |
| [A rule file of your own](rule-files.md#which-value-counts) which extends a dialect and gives another `environment`: a number below zero whose digits are cut to zero | The zero kept its minus sign if the `environment` was `"micro-focus"` | It goes by the dialect: with `extends = ["IBM"]` zero has no minus sign, with `extends = ["MF"]` it has it | Add `sign-of-zero = "kept"` or `"dropped"` under `[run]` for the result of before |
| IBM, ISO 1985 and Micro Focus: `READ ... INTO` and `RETURN ... INTO` [an item with `JUSTIFIED`](read-into.md#an-item-or-a-record-with-justified) of a file with `RECORD VARYING`; Micro Focus with `NOIOCONV`: `READ ... INTO` one, and `WRITE ... FROM` to a record with `JUSTIFIED` | Filled from the left: `1234    ` | Filled from the right, as by `MOVE`: `    1234` | An item or a record without `JUSTIFIED` for the left side |
| IBM, ISO 1985, Micro Focus and GnuCOBOL: [`READ ... INTO` and `RETURN ... INTO`](read-into.md#one-record-description-without-record-varying) of a file with one record description which is a number or a group, or shorter than `RECORD CONTAINS` tells | The characters of the record were moved: 12.3 became 123.00, or the run stopped | The record is moved as `MOVE` does; what `MOVE` cannot do is refused before the run, and a record which is too short for a number stops the run | Nothing where the number is wanted; for its characters make the record a group |
| Micro Focus: [`CHAIN ... USING`](calls.md#programs-whose-chain-using-stops-or-gives-another-value) of a group, to a group, or of an item which `MOVE` cannot move to the parameter; to a parameter which a longer record redefines; with `RM`, `TRUNC"ACU"`, `HOST-NUMMOVE`, `DE-EDIT"1"` or `SIGNDISCARD` | The value was converted without these rules | As `MOVE`: the bytes of a group, cut to the picture, or stopped at the `CHAIN`; a use of the longer record beyond what was passed stops the run | [What the page says for each](calls.md#programs-whose-chain-using-stops-or-gives-another-value) |
| All dialects but GnuCOBOL: [`MOVE` of a level 66 which renames several items or a group](move.md#a-level-66-of-several-items-or-of-a-group) to a number or an edited item, or of a number to it, also by `INTO` of `READ` and `RETURN` and by `FROM` of `WRITE`, `REWRITE` and `RELEASE` | The characters were a number, or the run stopped with error 163; a number gave its digits | Its bytes, as of a group | Move an item `PIC X` which redefines the same storage |
| IBM and Micro Focus: [a level 66 which renames one group](move.md#where-else-a-level-66-of-a-group-counts-as-the-group), compared with a national item, moved to or from a bit data item, or after `GIVING` of `STOP RUN`, `EXIT PROGRAM` and `GOBACK` | Taken for an elementary item | As the group: its bytes are compared and moved; one of fewer than 4 bytes after `GIVING` in a called program is refused | Use an item `PIC X` which redefines the group; after `GIVING` a `COMP-5` item |
| IBM, ISO 1985, Micro Focus and GnuCOBOL: [`WRITE ... FROM`, `REWRITE ... FROM` and `RELEASE ... FROM`](write-from.md) where a `MOVE` to the record is refused or a directive counts for it: letters and numbers, an index, an object reference, `HOST-NUMMOVE`, `TRUNC"ACU"` | Written without these rules | As `MOVE`: refused before the run, stopped before anything is written, or cut to the picture | [What the page says for each](write-from.md#who-is-affected) |
| Micro Focus with `STICKY-LINKAGE"2"`: a statement with [a function of the user which leaves an argument out, or which calls a program](#a-function-which-leaves-an-argument-out), and with another function or an item beside it, as `K + NEXT-ONE (X)` or `IF PUREF (X) = 1 OR PUREF (Y)` | Ran, and took the function and what stands beside it in an order which no page tells | Refused before the run; where a `WHEN` matches before one with such a function the run can stop | Give all arguments, or `MOVE` the result to an item in a statement before |
| Micro Focus, compiled programs: [`CALL … GIVING RETURN-CODE`](library-routines.md) of a program whose `RETURN-CODE` has the status of a routine for byte-stream files which failed, as `CBL_CLOSE_FILE` | Went on with a number which no page tells | The run stops there with `UCA053`, as `run` and Java do | `CALL` it without `GIVING` and compare with 0, or give the called program `MOVE` of a number of its own to `RETURN-CODE` |
| All dialects: [`ADD` or `SUBTRACT` with `CORRESPONDING`](numbers.md#corresponding-with-binary-long-and-pic-xn-comp-x) whose groups have `BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG` or `BINARY-DOUBLE` items of one name, or, with Micro Focus, `PIC X(n)` with `COMP-X` or `COMP-5` | These pairs were left out, without a word | They are added and subtracted as the others. With Micro Focus a result which does not fit ends the run, or `ON SIZE ERROR` is executed | For the older result, give one of the two items another name; else write `ON SIZE ERROR`, or take a larger item |
| Micro Focus: [a comparison of the `PIC X` result of a function of the user](functions.md#a-group-as-result) with an item of class DBCS, or of class NCHAR with `NCHAR"2"` | Ran, as with a group | Refused before the run, as with a `PIC X` item | `MOVE` the result to a group, and compare that |
| RM/COBOL, IBM, GnuCOBOL, Fujitsu, Hitachi, the standard of 1985, and ISO:2002, ISO:2014 and ISO:2023 with the rules of IBM: a program whose header has `GIVING Q` alone, in `check`, `lint` and the graph | `check` compared Q with the argument, as `SUB uses 4 bytes of Q, but A has only 1 byte`, or told `SUB uses its parameter Q, which is not given` for `CALL "SUB" GIVING R` or `CALL "SUB"`, and ended with status 1 | Q is what the program gives back, so it has no parameters: `CALL "SUB" USING A` gives `SUB has only 0 parameters, but gets 1 argument [CAL002]`, a remark; `check` and `lint` say nothing for a CALL without an argument, status 0 (RM/COBOL Language Reference 12, pp. 189, 190); in the graph the PASSES follow the dialect, and `CALL "SUB" GIVING R` gives `parameter` for GnuCOBOL and the standard of 1985 while `CALL "SUB"` tells nothing | Leave the argument out of the `CALL`, or name its parameter in the header: `USING P GIVING Q`. GnuCOBOL has no GIVING in a header: cobc 3.2 says `syntax error, unexpected GIVING` |
| `run`: [IBM and GnuCOBOL or ISO 1985 in one run](calls.md#return-code-of-a-program-of-another-dialect), whichever calls, or GnuCOBOL or ISO 1985 which calls RM/COBOL | A crash when the called program came back, also if no program names `RETURN-CODE` | The run goes on, and `RETURN-CODE` has the number | Nothing |
| Compiled programs: [the same programs in one run](calls.md#return-code-of-a-program-of-another-dialect) | `RETURN-CODE` was 1792 for 7, and two bytes of the `WORKING-STORAGE` of a caller of IBM were overwritten | The number, and nothing is overwritten | Compile all programs of the run again, and check the data which such a run wrote |
| `run` and compiled programs: [two programs with another `byte-order` by a rule file](calls.md#return-code-of-a-program-of-another-dialect) | `RETURN-CODE` was 117440512 for 7 | 7 | Compile again |
| Java: [a program of IBM calls one which gives a `RETURN-CODE` of more than four digits](calls.md#return-code-of-a-program-of-another-dialect) | 70007 | 7: the first digits are lost, as with `run` | Translate again, and give numbers of up to four digits |
| Java: [a program of Micro Focus calls one of GnuCOBOL, ISO 1985 or IBM](calls.md#return-code-of-a-program-of-another-dialect) | The `CALL` was made; for IBM the run stopped with `RTNCODE-SIZE` | The run stops at the `CALL`, as with `run`: `the size of the system area of … is not known` | Give both programs one dialect, as no way executes these two together |
| `run`: [GnuCOBOL or ISO 1985 calls, without `RETURNING`, a program of another dialect whose header has it](calls.md#return-code-of-a-program-of-another-dialect), with an item which has not 4 bytes | A crash when the called program came back | The run stops there: `… has RETURNING in its header, and is called without it` | Give the `CALL` the phrase `RETURNING` with a number |
| RM/COBOL: [an item with a `USAGE` and no number of bytes in a group with a number](#the-number-of-bytes-of-a-group-with-rmcobol), as `05 B PIC 9(2) BINARY` in `01 G BINARY (4)` | `B` had the 4 bytes of the group | `B` has 2, those of its picture. `LENGTH OF G`, a `MOVE` of `G` and what redefines it change | Nothing where only the program uses the group; `BINARY (4)` at the item keeps the bytes |
| RM/COBOL: the same where the bytes of the group are too few for the item, as `05 N PIC 9(4) BINARY` in `01 G BINARY (1)`, or `05 N PIC 9(9) BINARY` in a group with `COMP-1` | Refused (`UDT046`) | Runs: `N` has the bytes of its picture | Nothing |
| [A rule file of your own](rule-files.md) which extends `RM` and has rules for files: records with such an item | They had the longer item | They are shorter. An old file read with the same description gives other numbers | [Convert the file](#the-number-of-bytes-of-a-group-with-rmcobol), or write the number at the item |
| [A rule file of your own](rule-files.md) with `given-bytes` which extends neither `MF` nor `RM`, or with `group-bytes = "unknown"`: a program with such an item | The item had the bytes of the group | The program is refused before the run where it needs the length of the item | [Add the rule `group-bytes`](#the-number-of-bytes-of-a-group-with-rmcobol) |
| Micro Focus with `DIALECT"RM"`: `layout`, `check` and the graph of a program with such an item | The item had the bytes of the group | It has those of its picture | Nothing. Programs with this dialect do not run yet |
| `PREPROCESS(cobsql)`: the bytes of a SQLCA, SQLERRM or ORACA whose own description has `COMP (n)`, `COMP-4 (n)` or `BINARY (n)` | The bytes were in the other order | Refused, as with `COMP`; its fields are read as before | Read the fields, or describe them with `COMP-5 (n)` |
| `PREPROCESS(cobsql)`: items of `COMP (n)`, `COMP-4 (n)`, `BINARY (n)` | The program ran, with a digit less in `DISPLAY` and the bytes in the other order | Refused before the run ([`USQ144`](../unspecified-behaviour.md#registered-points)) | `COMP-5 (n)`; or `USQ144=unguaranteed`, which goes on as before with a warning |
| Pro\*COBOL: `CALL "SQLADR"` with a buffer which begins with such an item | SQLLIB got a wrong length | Refused before the run ([`USQ145`](../unspecified-behaviour.md#registered-points)) | `COMP-5 (n)` for the length; or `USQ145=unguaranteed` |
| `COMP (n)` with `COMP"DISPLAY"`, `COMP"PACKED"`, `COMP"UNPACKED"` or `MS` | A binary item of n bytes | Refused before the run (`COBCH1804`) | `BINARY (n)`, which has the same bytes; or `COMP"BINARY"` |
| `check` and `lint` of programs with a number of bytes | Findings were left out | They are told, and `check` can end with 1 | Correct what is told |
| The graph | `usage` was `other`; ids of methods had the USAGE as written | `binary`, `native-binary`; `BINARY(4)` | Write the base layer again |
| GnuCOBOL: an item of `COMP-X` whose use is refused, as `01 A PIC 9(4) COMP-X` | The message named the usage `CompX` | It names `COMP-X`, as the program writes it | Nothing |
| Micro Focus from level 23: [`SET … AS` with the name of a `TYPEDEF`](#as-with-a-typedef-in-set-and-move) | Refused with `the types must match`, unless the name began with a word such as `TYPE` | It runs | None |
| All dialects: [a contained program whose header has an item of the program around it](#a-parameter-which-is-an-item-of-the-program-around-it) after `USING`, `RETURNING` or `GIVING` | Cobaltite ended with an internal error, or compared the argument with another item | `run`, `compile` and `java` refuse it; `check`, `lint` and the graph tell that it is not known what is done with the argument | Describe the item in the `LINKAGE SECTION` of the contained program |
| Micro Focus: [`RETURNING` in the header of a contained program](#a-parameter-which-is-an-item-of-the-program-around-it) | Refused before the run | Runs, as in a separate program (HRLHLHDPF602) | Nothing |
| All dialects but Hitachi: `check`, lint, the editor and `analyze` of [a program `WITH DEBUGGING MODE` which has debugging lines](#debugging-lines) | These lines were comments: `X is not defined` and `P1 is never executed` for what stands on them, and their statements were missing in the graph | They are program text, as for `run`. What is wrong on them is told, so the exit status can change either way; the statements behind them in a paragraph have higher numbers in the graph | Nothing. Take suppressions of the false findings out |
| Micro Focus, IBM and ISO 1985: [a program after, beside or around one `WITH DEBUGGING MODE`](#debugging-lines), itself without the clause, with debugging lines | The file was refused | These lines are comments, and it runs | Write the clause in each program whose debugging lines are to be executed |
| `COPY` or `REPLACE` in column 8 of [a debugging line](#debugging-lines), with the clause, not with RM/COBOL; GnuCOBOL: debugging lines before the clause, or with a clause which `REPLACE` makes | Refused | `COPY` and `REPLACE` are done; those lines are comments, as with cobc 3.2 | Nothing |
| Micro Focus, IBM and ISO 1985: [`WITH DEBUGGING MODE` which `REPLACE` or `COPY REPLACING` makes](#debugging-lines), in a program without `END PROGRAM` whose only debugging lines are behind its last statement | It ran without these lines, and nothing told it | Refused before the run | Write the clause itself in the source or the copybook |
| Micro Focus, IBM and ISO 1985: [a `WITH DEBUGGING MODE` which `REPLACE` or `COPY REPLACING` takes away](#debugging-lines), where the only debugging lines are `COPY`, `REPLACE` or `EXEC SQL INCLUDE` | These were carried out, and nothing told it | Refused before the run | Take the clause itself out of the source or the copybook |
| GnuCOBOL: [`WITH DEBUGGING MODE` in a comment-entry](#debugging-lines-without-effect), as in area B behind `AUTHOR` or `REMARKS`, with debugging lines | The lines were executed | They are comments, as with cobc 3.2 | Begin `ENVIRONMENT DIVISION` in area A |
| GnuCOBOL: [`WITH DEBUGGING MODE` only in the pseudo-text of a `REPLACE`](#debugging-lines-without-effect) behind `SOURCE-COMPUTER`, with debugging lines | The lines were executed | They are comments | Write the clause in `SOURCE-COMPUTER` |
| Micro Focus, compiled programs: [a file described in the `OBJECT` or `CLASS-OBJECT` paragraph](#files-of-objects) which two objects use | All objects shared one open file: the second `OPEN` got 41 and its records went into the file of the first | Each object has its own file, as the manual says. A program which opens it in one object and uses it in another gets 48, 47 or 42 | Describe the file as `EXTERNAL`, or in `CLASS-OBJECT` and use it with class methods |
| Micro Focus: `"finalize"` of an object with an open file, compiled and in Java | It stayed open to the end of the run | It is closed; a file with `EXTERNAL` stays open | Close it later through another object only if it is `EXTERNAL` |
| Micro Focus: `"copy"`, `"basicCopy"` or `"deepCopy"` of an object with an open file, compiled and in Java | The copy used the open file (compiled) or had it closed (Java) | The run stops: `not supported: a copy of an object whose file G is open…` | Close the file before; or `--unspecified UOO134=unguaranteed`, with which the copy has it closed |
| Micro Focus: `WITH DATA` where the class which inherits, or the one it inherits from, describes a file in the same paragraph | Wrong values in the inherited items, or the run stopped; right where one of the two classes alone used its data, and where both have a file and the record areas have one length | `run` and `compile` refuse it | Describe the file as `EXTERNAL`, or in the body of the class which has it |
| Micro Focus: a file in a paragraph of a class extension, in Java | It ran | Refused, as such a class has no `FILE SECTION` | Describe the file in the class which it extends |
| IBM: a `FILE SECTION` in the `FACTORY` or `OBJECT` paragraph | It ran in `FACTORY`, or where nothing used it | Refused: only a program and a method have one | Describe the file in the method |
| Micro Focus: [`MOVE` of a pointer](#as-with-a-typedef-in-set-and-move), of `ADDRESS OF` an item or of `NULL` to a pointer or `ADDRESS OF` | Refused: `a pointer cannot be in a MOVE, only in SET` | It runs, as `SET` | None. With an older version than Visual COBOL 2.1 write `SET`. `AS` in a `MOVE` needs 10.0 (level 23) |
| Micro Focus from level 23: [`SET P AS NAME TO Q`](#as-with-a-typedef-in-set-and-move) where `NAME` is no `TYPEDEF`, or not the type of `Q`; also where a receiver before `P` in the same `SET` has another type | It ran without a word | Refused: `there is no TYPEDEF NAME in this program for AS`, or `the types must match` | Describe the `TYPEDEF`, correct the name, or leave out `AS`; for another type write `AS` with that of `Q` behind each receiver. With a version before 10.0, IBM and GnuCOBOL nothing changes |
| Micro Focus: `check` of a `MOVE` between pointers to two types, or of a pointer to another kind of item | The remark `PRT001`, or nothing | A problem, with the reason | Write `AS` with the type of the receiver; move an address only to a pointer |
| `run` and compiled programs while [some bytes are not known](#receivers-and-subscripts-while-bytes-are-not-known): a subscript which is not valid, or an item without a value, to which the statement does not come, or which an earlier receiver replaces | The run stopped | It goes on, as in Java; not for the subscripts of pointers in a `SET` of IBM, which are those of before the statement | Nothing |
| The same: [a binary receiver behind the item in its subscript](#receivers-and-subscripts-while-bytes-are-not-known), as `ADD 1 TO K TN(K)`; Micro Focus also `SET ADDRESS OF NM E(TN(1)) TO PT`, there in Java too | The run went on with what was in the bytes | It stops: `TN is used, but what is in it is not known`, or `READ left it undefined` | Give the item a value before the statement; for `SET ADDRESS OF` write three statements |
| Dialects of the IBM mainframe after a shorter record, and Micro Focus with `HOSTFD` after one or after `ACCEPT ... FROM ENVIRONMENT` without the variable: [`SET` of pointers one of which moves another, or a `CALL` or `INVOKE` whose item of `RETURNING` gets nothing](#receivers-and-subscripts-while-bytes-are-not-known), and later a use of such bytes | In some of these cases went on with what was in the bytes | It stops at the later use; with IBM a `SET` of pointers stops at that statement, if the element of the subscript of before is not there, or that subscript has no value | Give the bytes a value before they are used |
| Micro Focus: [a program with `SET` of a pointer `UP BY` or `DOWN BY`](#receivers-and-subscripts-while-bytes-are-not-known) | After `ACCEPT ... FROM ENVIRONMENT` without the variable, a use behind the `SET` went on. With `HOSTFD`, a `MOVE` of bytes which a shorter record left undefined stopped | The use stops. The `MOVE` goes on in most programs, and the run stops where what it filled is used | See the two examples of the section |
| Micro Focus: [a contained program with `RETRYLOCK` before it](directives.md#directives-in-the-middle-of-a-program), and not before the outer one, which reads a `GLOBAL` file whose record is locked | The `READ` had 9/068 | It waits; the run stops if a file of the same run has the lock | `$SET NORETRYLOCK` before the contained program |
| Micro Focus: the reverse, `RETRYLOCK` before the outer program and [`NORETRYLOCK` before the contained one](directives.md#directives-in-the-middle-of-a-program) | The `READ` waited, or the run stopped | 9/068 | `$SET RETRYLOCK` before the contained program |
| Java, in other dialects than Hitachi: [spaces or `X"00"` at the end of a literal in `ASSIGN`](#spaces-at-the-end-of-a-file-name-in-java) | A part of the file name, or status 30 | Not counted, as with `run` | Translate again, and rename the files |
| Java: [a file with a statement which `EXEC SQL INCLUDE` copies in twice](#a-file-which-exec-sql-include-copies-in), or `COPY` and then `EXEC SQL INCLUDE` | Refused: `two statements at the same place of the source` | Translated, as `run` does it | Nothing |
| Java: [the same with a `WHEN`, in two `EVALUATE`](#a-file-which-exec-sql-include-copies-in) | The second `EVALUATE` asked for the subject of the first and took the wrong branch, without a message | The branch of `run` | Translate again |
| `run --json`, `run --coverage` and the graph: [text of `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE`](#a-file-which-exec-sql-include-copies-in) | `copy` was empty, or named an earlier `COPY` of the same file | `copy` has the statement, with those around it | Start a new file of coverage, and compile again what is compiled with `--coverage`. For the graph nothing, but for [`kept` programs](#a-file-which-exec-sql-include-copies-in) |
| Dialects of the IBM mainframe after a shorter record, and Micro Focus with `HOSTFD` after one or after `ACCEPT ... FROM ENVIRONMENT` without the variable: [`SORT`, `CANCEL`, `FREE`, `XML PARSE`, a report or a statement for the screen](#undefined-bytes-after-sort-cancel-initialize-and-other-statements), and later a use of the undefined bytes. In Java also a NULL with `UNSAFE_NULL=YES` before `CANCEL`, `SORT`, `FREE` or `INITIALIZE ... REPLACING` | The run went on with what was in the bytes | The run stops where the bytes are used. After an `INITIALIZE` which leaves them as they were it goes on, and tells it | Use only what the record has, or give the rest a value after the `READ` |
| `[mq]` in the description: [a call of the MQI with bytes which have no value](../execution/communication.md#the-bytes-which-a-call-uses), such as a buffer which is filled in part, or an MQMD for MQGET with only the fields which select | The run stopped at the `CALL` | The call is made if it does not use these bytes | Nothing |
| `[mq]` in the description: [Hconn after a failed MQCONN or MQCONNX](../execution/communication.md#the-bytes-which-a-call-uses); DataLength after a failed MQGET and Hobj after a failed MQOPEN | The handle which the client left, and 0 | A use of Hconn stops the run; DataLength and Hobj keep what they had | Look at CompCode before you use them |
| Micro Focus: `lint` of a program which uses the buffer of `CALL "CBL_READ_FILE"` with flags `X"80"` without having given it a value ([byte-stream files](library-routines.md)) | Exit status 0, no remark | Warning `DAT003`, exit status 1 (`check`: info, status 0) | Give the buffer a value, as `VALUE SPACES` |
| Micro Focus, IBM, ISO 1985 and GnuCOBOL: [a constant after `RECORD CONTAINS` or `RECORD VARYING`](#a-constant-in-the-record-clause), such as `78 KK VALUE 4` | Ignored: headers in the file for records of several lengths | Its value counts, and the records have one length; what is no integer is refused | Write old files anew with the program there |
| GnuCOBOL with `--debugging`: `DEBUG-CONTENTS` at `READ` of a file with a `RECORD` clause longer than its records | X"00" behind the record which was read | Spaces, as with cobc 3.2 | Nothing |
| IBM: a method which uses [`ADDRESS OF` one of its parameters](calls.md#address-of-a-parameter-of-an-ibm-method) | The argument was written over the first item of the storage of the method, without a message; or the run stopped with `A is used, but it has no address` | That item keeps its value, and the parameter has its argument | Nothing; check the data which such a run wrote |
| IBM: [`IF ADDRESS OF A = NULL SET ADDRESS OF A TO …`](calls.md#address-of-a-parameter-of-an-ibm-method) in a method, where A is a parameter | The `SET` was done | It is not done: the address of a parameter is not NULL. An item which the parameter redefines, used behind such a test, is refused before the run | Write the `SET` without the `IF`; for the refused item what the message says |
| Micro Focus: a program with a `LOCAL-STORAGE SECTION` which [uses an item before it has a value](#local-storage-without-a-value) | The program went on without a word | The same result, and a warning | Give the item a `VALUE`, or store into it before it is used |
| Compiled programs built by an earlier Cobaltite | Ran | Refused before anything runs, with exit status 3: `the program was compiled for version 60 of the runtime, which is 61` | Compile the program again |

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

## The end of a short record in Java

**In a file whose records all have one length, and which is not a printer file (`LINAGE`, `REPORT` or `WRITE … ADVANCING`; for Micro Focus see below), `WRITE` and `REWRITE` in Java give the whole record area to the file, as `run` and compiled programs do.** "When the file contains fixed-length records, the entire record area is written to the file" (HRLHLHPDFC0E). Java wrote the short record and spaces.

Your file is affected if all of this is so:

- The program was translated to Java with Micro Focus, IBM or ISO 1985.
- A record of the file ends with a table with `OCCURS DEPENDING ON`, and is written with fewer occurrences than the most.
- All records have one length: by `RECORD CONTAINS n`, by `RECORDING MODE F`, or with Micro Focus without any clause on the length or with a range `RECORD CONTAINS n TO m`, such as `1 TO 8`. With IBM and ISO 1985 a range makes records of several lengths, so such a file is not affected.

Not affected are files of variable format, `LINE SEQUENTIAL` files, printer files (`LINAGE`, `REPORT` or `WRITE … ADVANCING`), and GnuCOBOL. One case of `WRITE … ADVANCING` is affected: in a Micro Focus record sequential file on disk of fixed format, a `WRITE` without the phrase [writes the record area](files.md#a-report-which-has-write-with-and-without-advancing), in Java too. A record which is shorter than the shortest one of a file with records of several lengths is another case: it is not written, with status 44.

**Behind a short record is often the end of an earlier one.** After `SECRET12` the record `AA` is `AACRET12` in the file. Who gives such a file to others gives them that too. Where you want spaces, move them to the record before each record is filled, not only once, and with the largest number of occurrences:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SPACED.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "list.dat" ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD CONTAINS 8 CHARACTERS.
       01 R.
          05 LETTER PIC X OCCURS 1 TO 8 DEPENDING ON N.
       WORKING-STORAGE SECTION.
       01 N PIC 9.
       01 I PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
              MOVE 8 TO N
              MOVE SPACES TO R
              IF I = 1
                 MOVE "SECRET12" TO R
              ELSE
                 MOVE 2 TO N
                 MOVE "AA" TO R
              END-IF
              WRITE R
           END-PERFORM
           CLOSE F
           GOBACK.
```

The file has this:

```text
SECRET12AA      AA      
```

Before a `REWRITE` the spaces also take away what was read. Move what you need of it to another item first:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHORTEN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "list.dat" ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD CONTAINS 8 CHARACTERS.
       01 R.
          05 LETTER PIC X OCCURS 1 TO 8 DEPENDING ON N.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 8.
       01 KEPT PIC X(8).
       PROCEDURE DIVISION.
           OPEN I-O F
           READ F
           MOVE R TO KEPT
           MOVE SPACES TO R
           MOVE 2 TO N
           MOVE KEPT TO R
           REWRITE R
           CLOSE F
           GOBACK.
```

`12345678` in the file becomes this; without `MOVE SPACES TO R` it stays `12345678`:

```text
12      
```

- Files which are there keep their spaces. One which is extended or rewritten has both kinds of records, and a comparison with an old file shows differences. It matters only to a program which reads the bytes behind the number of occurrences; for others nobody has to write the files again.
- A number of occurrences which the table cannot have [ends the run](occurs-count.md) before anything is written, as before.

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

## The first value of a group in Java

**In Java a group begins with the bytes which it has with `run`, whatever its items are.** A `VALUE` of a group fills it "without consideration for the individual elementary or group items" (HRLHLHPDF40R; Language Reference of Enterprise COBOL 6.4, p. 246). But for [what is behind a record of data](#behind-a-record-of-data), only translated programs had other bytes: translate them again. Your program is affected if:

- it uses a group as a whole in which a number is redefined by another item, and names neither of the two (the first example below);
- it uses an item which redefines a shorter one, or the group around it, or the record area of a file whose first record is shorter than another one (the second example);
- where the rules keep the sign of zero (Micro Focus by default; `run.sign-of-zero`), a number gets a zero with a minus sign from the `VALUE` of its group (the third example).

A number which another item redefines had zeros where the program names neither of the two:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT VALUE 'AB12'.
          05 PRODUCT-NUMBER PIC S9(4).
          05 PRODUCT-CODE REDEFINES PRODUCT-NUMBER PIC X(4).
       01 SHOWN PIC X(4).
       PROCEDURE DIVISION.
           MOVE PRODUCT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

With `--dialect MF`, `IBM` and `GC` it shows this; Java showed `0000`:

```text
AB12
```

An item which redefines a shorter one had spaces behind the end of that one:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LONGER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT VALUE 'AB12XY99'.
          05 SHORT-CODE PIC X(4).
          05 LONG-CODE REDEFINES SHORT-CODE PIC X(6).
          05 STORE PIC X(2).
       PROCEDURE DIVISION.
           DISPLAY SHORT-CODE
           DISPLAY LONG-CODE
           DISPLAY PRODUCT
           GOBACK.
```

With `--dialect MF` and `IBM` it shows this; Java showed `AB12` in the second line and `AB12  99` in the third:

```text
AB12
AB12XY
AB12XY99
```

- Without a `VALUE` these bytes are those of data without one, such as X"00" for IBM. A file can get them: with a first record of 4 bytes and a second one of 8, of which the program sets only the first 4, a `WRITE` of the second one wrote spaces behind them and writes X"00" now, as with `run`. Move spaces to the longer record first where you want them.
- Behind a record of data without a `VALUE`, apart from the bytes of an item with one, there is the byte of `run.data-without-value`: spaces for Micro Focus and RM/COBOL, the byte of `DEFAULTBYTE` where it is given (HRCDRHCDIR2L; `DEFAULTBYTE"64"` gives X"4040"), and X"00" for IBM. GnuCOBOL has X"00" there with each of its rules, also where data without a `VALUE` is spaces (cobc 3.2, `-std=mf`, `acu` and `rm`). `run`, compiled programs and Java have the same. It is not so where the start is not known (a parameter of the first program or a record at an address): there Java has spaces.
- Where the program uses the group as a whole and does not name the longer item, Java refuses it, not yet done: `a part of it only by the item which REDEFINES it, or not at all`.

Where the rules keep the sign of zero (Micro Focus by default; `run.sign-of-zero`), a zero with a minus sign keeps it ([numbers](numbers.md#zero-with-a-minus-sign)). `000p` is such a zero in a `PIC S9(4)`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MINUSES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNTS VALUE '000p0012'.
          05 AMOUNT PIC S9(4) OCCURS 2.
       01 TOTAL PIC S9(6).
       01 SHOWN PIC ---9.
       PROCEDURE DIVISION.
           MOVE AMOUNT(1) TO TOTAL
           DISPLAY TOTAL
           ADD 0 TO AMOUNT(1)
           MOVE AMOUNT(1) TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

With `--dialect MF` it shows this; Java showed `000000+` in the first line:

```text
000000-
   0
```

Without the `ADD 0` the `MOVE` to `SHOWN` stops the run at `UAR022`.

<a id="behind-a-record-of-data"></a>

A level 01 record whose top-level `REDEFINES` is longer than its first description has the byte of `run.data-without-value` behind it, but for GnuCOBOL:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BEHIND.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT PIC X(4) VALUE 'AB12'.
       01 LONGER REDEFINES PRODUCT PIC X(6).
       PROCEDURE DIVISION.
           IF LONGER(5:2) = SPACES DISPLAY 'SPACES'
           ELSE IF LONGER(5:2) = LOW-VALUES DISPLAY 'LOW-VALUES'
           ELSE DISPLAY 'OTHER' END-IF END-IF
           GOBACK.
```

With `--dialect MF` it shows this with `run`, compiled and in Java; each of them showed `LOW-VALUES`:

```text
SPACES
```

- With `--dialect IBM` and `GC` it shows `LOW-VALUES`, and with Micro Focus and `DEFAULTBYTE"0"` too.
- A program is affected only if it reads these bytes before it sets them: compares them, moves or writes the longer record, or computes with a number there. Such a number stops the run with `error 163` as any number without a `VALUE`.
- With `NOBOUND` and `NOBOUNDOPT` it is the same, also where a subscript leads behind its table into these bytes.
- With `COMP-6"1"` the null byte before an item of 11 digits and more is X"00" there too. In a redefinition inside a group, in an `EXTERNAL` record and in the record area of a file, also after `FDCLEAR`, it had the byte of `DEFAULTBYTE`. The page tells of the null byte (compatibility-guide-32 of HP MPE/iX 5.0), but not of one in a redefinition: that is our reading. Nothing is to be done.
- An object reference in a record which redefines an `EXTERNAL` one, and which nothing has set, is null (HRLHLHPDF40R), so `IF O = NULL` is true. Before, the run stopped there with `O does not refer to an object`. Nothing is to be done.
- For an `EXTERNAL` record both hold only if the first program of the run which has the record describes it so. If only a later program has the redefinition with the object reference or the `COMP-6` item, it is not yet so: `run` and compiled programs still stop at the reference, in Java `IF O = NULL` is false there, and the null byte has the byte of `DEFAULTBYTE`. Describe the record alike in each program.
- Where you want X"00", write `MOVE LOW-VALUES TO LONGER(5:2)` before the bytes are used.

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

## A CALL with a part of a shorter record

**With a dialect of the IBM mainframe a `CALL` can pass a part of a record which was read, also if the record was shorter than the others.** The argument itself has to be read. What is after it in the record counts only if the parameter of the program called is longer: both "must describe the same number of character positions" (Language Reference of Enterprise COBOL 6.4, p. 320).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PASSPART.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R.
          05 K PIC X(3).
          05 N PIC X(3).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC123' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SHOWKEY' USING K
           CALL 'NOTTHERE' RETURNING N
              ON EXCEPTION DISPLAY 'NOT THERE'
           END-CALL
           CALL 'SHOWALL' USING K
           GOBACK.
       END PROGRAM PASSPART.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWKEY.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION USING A.
           DISPLAY 'KEY ' A
           GOBACK.
       END PROGRAM SHOWKEY.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWALL.
       DATA DIVISION.
       LINKAGE SECTION.
       01 B PIC X(6).
       PROCEDURE DIVISION USING B.
           DISPLAY 'ALL ' B '|'
           GOBACK.
       END PROGRAM SHOWALL.
```

With `--dialect IBM` the first two `CALL`s show this, and the last one stops the run:

```text
KEY ABC
NOT THERE
```

The message:

```text
what is after K in its record is used by SHOWALL, whose parameter B is longer, but READ left it undefined
```

- **The parameter is longer:** describe it with the length of the argument, or fill the rest after the `READ`. With `MOVE SPACES TO N` before the last `CALL` the program shows `ALL ABC   |`. What the program called does with the parameter does not count, only its length.
- **`OCCURS DEPENDING ON` in the parameter** counts with its most occurrences. A record which has such a table itself is passed with its maximum length (p. 206), so its `CALL` stops after each shorter record. Pass it `BY CONTENT`.
- **`RETURNING` with a program which is not there:** the item "is not changed" (p. 323), so `N` is still undefined in `ON EXCEPTION`, and `DISPLAY N` stops the run there. Put a value into it first, as `MOVE SPACES TO N` in that phrase.
- **`[[calls]]` of a description of the input** in the place of the program: the run stops if anything after the argument is undefined, with `which is no program of the run` in the message. Fill the rest after the `READ`.
- **DL/I** (`CALL 'CBLTDLI'` or `CALL 'AIBTDLI'` with `ims` in the description) and **MQ** (`mq` in the description) ask only for the bytes their pages tell the program to fill: [an I/O area which is filled in part](input/README.md#an-io-area-which-is-filled-in-part), [the bytes which a call of the MQI uses](../execution/communication.md#the-bytes-which-a-call-uses).
- **In Java** the same holds, with these limits:
  - A parameter which the program called uses must not be longer than the item, or than the length written in its reference modification. By a literal the program is refused when it is translated, as `CALL with K, which is shorter than B`. By a name in an item or a pointer the run stops at the `CALL`, as `cannot be called here`, also when the rest is filled. Describe the parameter with the length of the argument.
  - `R(1:L)` with `L` less than the parameter: the program called gets the bytes of the record behind the `L` characters, as with `run`. Java passes spaces there for an item which is not in such a record, as one of `WORKING-STORAGE`; for a part of an item of a parameter which goes beyond that item; and behind the end of the record, where `run` stops. If the program gets the record itself too, as `USING R(1:L) R`, and changes it, the run stops where more than `L` characters of the part are used. Pass the part with the length of the parameter, as `R(1:3)`.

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

**In a table of Micro Focus from 3.0 on, `FASTINIT` copies the `FILLER` items of the first element to the other elements, with what is in them (HRLHLHPDF90B).** With `NOFASTINIT`, the default up to 2.3 Update 2, each element keeps its own.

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

**A program can stop now where it went on.** If the item of `SUM` has characters which are no number, such as `ab12` in `PIC 9(4)`, an earlier Java program with the `RD` or `GENERATE` in a copybook did not add it, printed 0 and went on. Now it stops at this `GENERATE` with the status 3, for Micro Focus [255](status.md#a-run-time-error-ends-with-255), as `run` and compiled programs do. With Micro Focus it writes this, without the place in the source, which `run` names:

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

## A relative or indexed file which another run has open

**A relative or indexed file which one run writes is opened by no other run, and one which a run reads is opened by others for `INPUT` only.** An earlier Cobaltite opened it for both with status 00, and the run which closed it last undid what the other one had written. This holds for GnuCOBOL, the dialects of the IBM mainframe and ISO 1985, for `run`, compiled programs and Java, also beside each other. Their sequential files are opened as before. Micro Focus has [rules of its own](input/README.md#files-which-another-run-has-open-micro-focus).

| Dialect | The `OPEN` which fails | Why |
| --- | --- | --- |
| GnuCOBOL | 61 | cobc 3.2 gives it for relative files. An indexed file with Berkeley DB is opened by both there, and one change is lost; here it has 61 too |
| IBM | 93 | "Resource unavailable" for all files but QSAM (Enterprise COBOL 6.5 Language Reference, p. 312). One run writes, or several read, as with `SHAREOPTIONS(1)` (SC23-6855-02, p. 199) |
| ISO 1985 | None: the run stops with exit code 3 | The standard leaves the number to the implementor (VIII-5, IX-6), and there is none here |

The `OPEN` which fails changes nothing, `OPEN OUTPUT` does not empty the file. A program can ask for the status:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUSY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK ASSIGN TO "stock.dat"
               ORGANIZATION IS RELATIVE
               ACCESS MODE IS DYNAMIC
               RELATIVE KEY IS STOCK-NUMBER
               FILE STATUS IS FILE-STATE.
       DATA DIVISION.
       FILE SECTION.
       FD STOCK.
       01 STOCK-RECORD PIC X(6).
       WORKING-STORAGE SECTION.
       01 FILE-STATE PIC XX.
       01 STOCK-NUMBER PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           OPEN I-O STOCK.
           IF FILE-STATE = "61" OR "93"
               DISPLAY "STOCK is in use, start this program again later"
               STOP RUN
           END-IF.
           READ STOCK.
           DISPLAY FILE-STATE " " STOCK-RECORD.
           CLOSE STOCK.
           STOP RUN.
```

With `--dialect GC` or `IBM` it shows this while another run has the file open, and the record otherwise:

```text
STOCK is in use, start this program again later
```

With `--dialect ISO:1985` the run stops with this message, whatever `FILE STATUS` or `USE` procedure the program has:

`not supported: OPEN I-O of the file STOCK (stock.dat), which another run has open: X3.23-1985 leaves the status for that to the implementor (9x, VIII-5, IX-6), and there is none here; the file was not opened. Start this run again when the other one has closed it`

- **Without `FILE STATUS` and `USE` procedure** the run stops with exit code 3 and `opening STOCK (stock.dat) failed with the status 61`, or `93`. Add a `FILE STATUS`, or start the runs one after the other.
- **A program which only reads**, such as a list or a report, is kept out too while another run writes the file. Start it when the other run has closed the file, or give it a copy.
- **`SORT` with `USING` or `GIVING`** of such a file: with GnuCOBOL `SORT-RETURN` is 16 and nothing is sorted; with ISO 1985 the run stops. With IBM it stops too, with `opening STOCK (stock.dat) failed with the status 93`; a `USE` procedure for the file is performed first, and the program goes on after it if that puts 16 into `SORT-RETURN`.
- **A run which reads and writes the file** by two `SELECT`s keeps the others out until the one which writes is closed. While only the other one is open, other runs can read too.
- **Clauses for sharing change nothing** in GnuCOBOL, as with cobc 3.2: `LOCK MODE`, `SHARING` and `WITH LOCK`. `SHAREOPTIONS` 2 to 4 and `DISP` of IBM are not in the program, and cannot be told.
- **A folder in which the run can make no file**: the run goes on as before, and one which writes gives the warning `other runs are not kept from the file`. Give the run the right to make files in the folder: the lock is an empty file beside the data, `stock.dat.cobaltite-lock`.
- **A run which was killed** keeps nobody out: the system frees its lock.
- **On Windows this has not been tried.** The system can keep the lock of a run which has just ended for a moment; an `OPEN` which writes is tried again for 0.2 seconds before it fails.

## A file of a calling program of another dialect

**A program of Micro Focus gets 9/065 for a relative or indexed file which another program of its run has open, whatever dialect that one has, unless both are open `INPUT`.** The table of `OPEN` is for every file connector (HRLHLHPDFA07). With `run` and compiled programs the `OPEN` had 00 before, and one of the two changes to an indexed file was lost. `CLOSE` the file before the `CALL`.

- `CBL_COPY_FILE`, `CBL_OPEN_FILE` and `DELETE FILE` of the Micro Focus program stop the run for such a file (`UCA060`, `UCA056`, `UFI069`), as for a file of Micro Focus. `CLOSE` it first.
- COBOL 3.2, Object COBOL 4.1 and the levels up to 10 do not look at the files of their run unit. A program of these versions stops at the `OPEN` with `UFI024`, unless both are open `INPUT`; before, it had 00. `CLOSE` the file before the `CALL`, or accept that both have it open with `--unspecified UFI024=unguaranteed`: then the `CLOSE` which comes last decides what is in an indexed file.
- The other way round, a program of GnuCOBOL, IBM or ISO 1985 which opens a file that a Micro Focus program left open in the run has 00, as before. If that program shares the file, with `LOCK MODE IS AUTOMATIC` for example, and has changed a record, the `OPEN` is refused with `has changes of Micro Focus programs which are not in the data file yet`, also as before: `CLOSE` the file in the Micro Focus program first.

## Two SELECTs on one indexed file

**With IBM and ISO 1985 two files of one run which are open on one indexed file have its records together.** Each finds at once what the other one wrote, and no change is lost, in whatever order they are closed. It does not matter whether the two are in one program or in programs which call each other. Relative files were so before.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWICE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "twice.dat" ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC RECORD KEY IS F-KEY
               FILE STATUS IS S.
           SELECT G ASSIGN TO "twice.dat" ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC RECORD KEY IS G-KEY
               FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 F-RECORD.
          02 F-KEY PIC X.
          02 F-TEXT PIC X(4).
       FD G.
       01 G-RECORD.
          02 G-KEY PIC X.
          02 G-TEXT PIC X(4).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "1 old" TO F-RECORD. WRITE F-RECORD.
           MOVE "2 old" TO F-RECORD. WRITE F-RECORD.
           CLOSE F.
           OPEN I-O F.
           OPEN I-O G.
           MOVE "1 new" TO F-RECORD. REWRITE F-RECORD.
           MOVE "2 new" TO G-RECORD. REWRITE G-RECORD.
           CLOSE F.
           CLOSE G.
           OPEN INPUT F.
           READ F NEXT RECORD. DISPLAY F-RECORD.
           READ F NEXT RECORD. DISPLAY F-RECORD.
           CLOSE F.
           STOP RUN.
```

With `--dialect IBM` or `ISO:1985` it shows both changes. An earlier Cobaltite showed `1 old`:

```text
1 new
2 new
```

One control block structure for one data set is the default of VSAM (SC23-6855-02, p. 194), and `REWRITE` replaces the record in the file (X3.23-1985, IX-33).

| In the program | An earlier Cobaltite | Now |
| --- | --- | --- |
| Both write a record with one key | 00 for both | 22 for the second |
| The two describe the file with other alternate keys, and one of them can write | 00 for both | 39 for the `OPEN` of the second (Enterprise COBOL 6.5 Programming Guide, p. 207; X3.23-1985, IX-11, XVII-76) |
| The same, while both are open `INPUT`, or one is closed | 00 | 00: each reads the records by its own keys |
| The two describe the file with other record lengths, whatever they are opened for | 00 for both, or 39, by the size of the file | 39 for the `OPEN` of the second, see [below](#two-selects-with-other-record-lengths) |
| The same, or with another record length, one is open `INPUT` and the other one `OPEN OUTPUT`: a program which converts the file | 00 | 00: the reader keeps the records which it had |
| `OPEN OUTPUT` of one while the other one is open `I-O`, `OUTPUT` or `EXTEND` | The `CLOSE` of the other one put its old records back | The file is emptied for both |
| `OPEN OUTPUT` of one while the other one is open `INPUT` | The reader keeps the records which it had | The same: a program can read the file by one `SELECT` and write it anew by the other |
| `REWRITE` or `DELETE` with sequential access of a record which the other one deleted after the `READ` | 00, and the change was lost | The run stops ([`UFI028`](input/README.md#a-record-which-another-file-of-the-run-deleted)) |

- **The order of the alternate keys and `WITH DUPLICATES` may differ**: that is no other description. Each `WRITE` goes by the `SELECT` which it names.
- **Two names of one file count as one**, a symbolic link and a hard link. Some drives of a network do not tell which file a name leads to: there two hard links have their records each for itself, and the `CLOSE` which comes last wins. So it is on Windows after the `CLOSE` of a changed file, which gives the name a new file: the other hard link keeps the old records. Use the same name in both.
- **39 is for the second `OPEN`, also where the first one is wrong.** The data file does not tell its keys. A `SELECT` with other keys which is open alone gets 00, as before, and the right one has 39 then. Write the same keys and the same record length in both.
- **GnuCOBOL stays as it is**, as cobc 3.2 with Berkeley DB does it: each of the two has the file as it was at its `OPEN`, and the `CLOSE` which comes last wins. `CLOSE` the first one before the second one writes. With other record lengths the run stops, see [below](#two-selects-with-other-record-lengths).

## Two SELECTs with other record lengths

**A relative or indexed file which the run has open is not opened a second time by a `SELECT` whose record has another length.** With IBM and ISO 1985 the second `OPEN` has 39 (Enterprise COBOL 6.5 Programming Guide, p. 207; X3.23-1985, XVII-75). With GnuCOBOL the run stops with exit code 3. The file stays as it is.

```text
not supported: OPEN I-O of the file G (stock.dat) with a longest record of 12 characters, while the run has it open by the file F with a longest record of 8 characters: cobc 3.2 opens it too, and each of the two then reads and writes parts of the records of the other one. The file was not opened. Give both files the longest record with which the data file was made. To use another one, copy the records into a new file first
```

| Programs of one run | An earlier Cobaltite | Now |
| --- | --- | --- |
| Relative file, both only read, or only the one writes whose record fits the file | They ran right (IBM: `READ` of the shorter records by the longer description has 04) | 39 for the second; GnuCOBOL: the run stops. Give both the record of the file |
| Relative file, the other one writes, or both | 00, and after the `CLOSE` one of the two, or neither, could open the file again | The same |
| Indexed file with records of one length, IBM and ISO 1985 | 39 or 00 for the second, by the size of the file; with 00 it read parts of two records | Always 39 |
| Indexed file with records of several lengths (`RECORD VARYING`, or record descriptions of several lengths) in both, with another longest record, IBM and ISO 1985 | 00 for the second; where both only read, each read whole records (say up to 8 and up to 12 characters) | 39 for the second. Write in both `SELECT`s the longest record with which the data file was made |
| Indexed file, GnuCOBOL | The same | The run stops, also where the program asked for 39 in its `FILE STATUS` |

- **Give both files the record with which the data file was made**, not only the same one: with the wrong length in both, an indexed file can open with 00 and lose records. The program which makes the file with `OPEN OUTPUT` has the right one. A record which is shorter than that of the data file gets, for example, `02 FILLER PIC X(4)` at its end; one which is longer is cut to it.
- **To make the records of a file longer, copy them into a new file**, as the program below does. Do not write a relative file anew while you read it: `OPEN OUTPUT` empties it for the reader too.
- **`made anew by the file G` in the message**: this run opened the file `OUTPUT` by `G` while another file was reading it. The file has the records of `G` from then on, so open it by a description like that of `G`.
- **Records of one length and records of several lengths** (`RECORD VARYING`, or record descriptions of several lengths) are two kinds for an indexed file, also with the same longest record. Two descriptions with several lengths open together in GnuCOBOL, as with cobc 3.2.
- **`OPEN OUTPUT` beside a file which is only read is allowed**: it makes the file anew. The reader of an indexed file keeps the records which it had.
- **It does not matter** whether the two name the file by two hard links, or are in two programs of the run.
- **A `SELECT` which is open alone is not checked in this way.** A longer or a shorter record can get 00, and a `REWRITE` then spoils the file.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LENGTHEN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT SHORT-FILE ASSIGN TO "stock.dat"
               ORGANIZATION IS RELATIVE ACCESS MODE IS SEQUENTIAL
               RELATIVE KEY IS RECORD-NUMBER FILE STATUS IS OLD-STATE.
           SELECT LONG-FILE ASSIGN TO "stock.new"
               ORGANIZATION IS RELATIVE ACCESS MODE IS RANDOM
               RELATIVE KEY IS RECORD-NUMBER FILE STATUS IS NEW-STATE.
       DATA DIVISION.
       FILE SECTION.
       FD SHORT-FILE.
       01 OLD-RECORD.
          02 OLD-KEY PIC 9(4).
          02 OLD-TEXT PIC X(4).
       FD LONG-FILE.
       01 NEW-RECORD.
          02 NEW-KEY PIC 9(4).
          02 NEW-TEXT PIC X(8).
       WORKING-STORAGE SECTION.
       01 RECORD-NUMBER PIC 9(4).
       01 OLD-STATE PIC XX.
       01 NEW-STATE PIC XX.
       PROCEDURE DIVISION.
           OPEN INPUT SHORT-FILE.
           OPEN OUTPUT LONG-FILE.
           IF OLD-STATE NOT = "00" OR NEW-STATE NOT = "00"
               DISPLAY "NOT OPENED " OLD-STATE " " NEW-STATE
               STOP RUN.
           READ SHORT-FILE NEXT RECORD.
           PERFORM UNTIL OLD-STATE NOT = "00"
               MOVE OLD-KEY TO NEW-KEY
               MOVE OLD-TEXT TO NEW-TEXT
               WRITE NEW-RECORD
               IF NEW-STATE NOT = "00"
                   DISPLAY "NOT WRITTEN " NEW-KEY " " NEW-STATE
               END-IF
               READ SHORT-FILE NEXT RECORD
           END-PERFORM.
           DISPLAY "END " OLD-STATE.
           CLOSE SHORT-FILE.
           CLOSE LONG-FILE.
           STOP RUN.
```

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

## The minus sign of a zero in a run of two dialects

**Whether a number below zero keeps its minus sign when its digits are cut to zero goes by the program with the statement.** Micro Focus keeps it (HRLHLHDPF60RS005), the dialects of the IBM mainframe do not. As a number the item is zero in both. Its bytes differ, an edited item shows the sign, and a `MOVE` of such a zero to an edited item which shows signs stops the program of Micro Focus, as it does when that program runs alone.

```toml
[source]
format = "fixed"
dialect = "ibm"

[[override]]
files = "*MF.cbl"
dialect = "mf"
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUTIBM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(5) COMP-3 VALUE -10000.
       01 G.
          05 A PIC S9(3) COMP-3.
       PROCEDURE DIVISION.
           MOVE B TO A
           IF G = X'000D' DISPLAY 'CUTIBM: MINUS'
           ELSE DISPLAY 'CUTIBM: PLUS' END-IF
           CALL 'CUTMF'
           GOBACK.
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUTMF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(5) COMP-3 VALUE -10000.
       01 G.
          05 A PIC S9(3) COMP-3.
       PROCEDURE DIVISION.
           MOVE B TO A
           IF G = X'000D' DISPLAY 'CUTMF: MINUS'
           ELSE DISPLAY 'CUTMF: PLUS' END-IF
           GOBACK.
```

`cobaltite run --project . CUTIBM.cbl CUTMF.cbl` shows this, and so do the programs translated to Java. An earlier `run` showed `CUTMF: PLUS`, as it starts with a program of IBM. `compile` refuses the two together, with `not supported when compiling: programs which are compiled with different rules for CALL`.

```text
CUTIBM: PLUS
CUTMF: MINUS
```

A program of Micro Focus which is called by one of IBM and edits such a number:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWIBM.
       PROCEDURE DIVISION.
           CALL 'SHOWMF'
           GOBACK.
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWMF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(5) COMP-3 VALUE -10000.
       01 A PIC S9(3) COMP-3.
       01 E PIC -(4)9.
       PROCEDURE DIVISION.
           MOVE B TO E
           DISPLAY '[' E ']'
           MOVE B TO A
           MOVE A TO E
           DISPLAY '[' E ']'
           GOBACK.
```

An earlier `run` showed `[    0]` twice. Now `cobaltite run --project . SHOWIBM.cbl SHOWMF.cbl`, and the programs translated to Java, show this:

```text
[   -0]
```

and stop at the second `MOVE` to `E`, as no page tells whether that zero counts as negative there ([UAR022](../unspecified-behaviour.md#registered-points)):

```text
not supported: moving zero with the sign of a negative number to or from a numeric-edited item (HRLHLHPDF40G, HRLHLHDPF60RS005)
```

What to do: write `ADD 0 TO A` before that `MOVE`, as its result is zero, which is not negative, or accept it with `--unspecified UAR022=unguaranteed`. Both show `[    0]` then ([zero with a minus sign](numbers.md#zero-with-a-minus-sign)).

## Debugging lines

A line with `D` in column 7 is program text if its program, or one around it, has `WITH DEBUGGING MODE`, and else a comment. The clause ends with the program which has it (HRLHLHPDF203); with GnuCOBOL it holds to the end of the file. For Hitachi the clause is only a note, and these lines are comments here (3021-3-602-50). `run`, compiled programs, Java, `check`, lint, the editor and `analyze` read such a line alike. `parse`, `query`, `batch` and `format` show it as it is written. RM/COBOL is not done yet: the clause holds to the end of the file too, lines before it are refused, and those between it and the `OBJECT-COMPUTER` paragraph are program text, though by its manual they are comments (RM/COBOL 12 Language Reference, pp. 31, 32, 61). For IBM and ISO 1985 a `COPY` or `REPLACE` on such a line is not done without the clause; by their manuals it is (not yet).

In this file only the first program has the clause:

```cobol
       PROGRAM-ID. MAINPROG.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.
       PROCEDURE DIVISION.
      D    DISPLAY "debug 1"
           CALL "SUBPROG"
           STOP RUN.
       END PROGRAM MAINPROG.
       PROGRAM-ID. SUBPROG.
       PROCEDURE DIVISION.
      D    DISPLAY "debug 2"
           DISPLAY "sub"
           GOBACK.
       END PROGRAM SUBPROG.
```

It shows:

```text
debug 1
sub
```

With `--dialect GC` it shows `debug 2` too. With Micro Focus, IBM and ISO 1985 write `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.` in `SUBPROG` as well if its lines are to be executed.

`COPY`, `REPLACE` and `EXEC SQL INCLUDE` can begin in column 8 of such a line, but not with RM/COBOL.

Not with GnuCOBOL, Hitachi and RM/COBOL: these are refused before the run, and `check` tells them too.

| Message | What to do |
| --- | --- |
| `the debugging line in line 12 stands before WITH DEBUGGING MODE of its program, and is read as a comment` | Put the line behind the clause |
| `the debugging line in line 12 is read as a comment, though REPLACE or COPY REPLACING makes WITH DEBUGGING MODE in its program` | Write the clause itself in the source or the copybook |
| `the debugging line in line 12 is read as program text, though REPLACE or COPY REPLACING takes WITH DEBUGGING MODE out of its program` | Take the clause itself out of the source or the copybook, or do not replace it |
| `the debugging line in line 12 is read as program text, though its program is not WITH DEBUGGING MODE: either the end of a unit before it which has the clause was not found, or REPLACE or COPY REPLACING takes the clause out of this one` | Write the name and the end marker of each program with the clause, such as `END PROGRAM MAINPROG.`, and the clause where it is to count, in the source or a copybook, and not by `REPLACE` |

Only told, by `check`, lint, the editor and `analyze`:

| Message | What to do |
| --- | --- |
| `the debugging lines from line 12 on are read as comments: WITH DEBUGGING MODE can be in what was not read before them` | Give `--preprocess`, or in a project remove `expand = false`; else find the missing copybook |
| `the debugging lines from line 12 on are read as comments: whether they are program text depends on the source which copies this file` | Nothing: this is a copybook which is checked alone |
| `the debugging lines from line 12 on are read as comments: Hitachi takes them for program text by the option -DebugLine and not by WITH DEBUGGING MODE (3021-3-602-50), and that option is not known here` | Nothing: that option is not read (3021-3-602-50) |

### Debugging lines without effect

With GnuCOBOL these programs run without their debugging lines, and nothing tells it. The words `WITH DEBUGGING MODE` are there, but not as the clause.

In a comment-entry: what stands in area B behind `AUTHOR` is still its text, so this program has no ENVIRONMENT DIVISION.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINPROG.
       AUTHOR. J. SMITH.
           ENVIRONMENT DIVISION.
           CONFIGURATION SECTION.
           SOURCE-COMPUTER. PC WITH DEBUGGING MODE.
       PROCEDURE DIVISION.
      D    DISPLAY "debug"
           DISPLAY "end"
           STOP RUN.
```

It shows only `end`. Begin `ENVIRONMENT DIVISION`, `CONFIGURATION SECTION` and `SOURCE-COMPUTER` in column 8, and it shows `debug` and `end`.

In the pseudo-text of a `REPLACE`: that is text for another place.

```cobol
       PROGRAM-ID. MAINPROG.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. PC.
       REPLACE ==OLD-MODE== BY ==WITH DEBUGGING MODE==.
       PROCEDURE DIVISION.
      D    DISPLAY "debug"
           DISPLAY "end"
           STOP RUN.
```

Run it with `--preprocess`, as its `REPLACE` needs it: it shows only `end` too. Write `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.`, and it shows `debug` and `end`.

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

## A reference modification within a subscript

**An element such as `T(FUNCTION NUMVAL(P(1:1)))` is the whole element of T, with its class and length: the reference modification is one of P (HRLHLHCLANU045F005).** Each statement does with it what it does with `T(2)`. The same holds for `T(LENGTH OF P(1:2))` and for every other subscript with a part in it, if the dialect takes the subscript: with IBM an expression with a function, such as `T(J + FUNCTION NUMVAL(Q))`, stays refused.

**These run, which an earlier Cobaltite refused:** arithmetic, `PERFORM … TIMES` and `VARYING`, `GO TO … DEPENDING ON`, `SET … UP BY`, `POINTER` and `COUNT IN` of `STRING` and `UNSTRING`, `INSPECT` and `SET` of pointers. With Micro Focus also:

- a `CALL` with a call prototype or by the header of the program, whose argument has a function or a length in its subscript, or a function as the start of its own reference modification, such as `W(FUNCTION NUMVAL(Q):3)`. As the length of that part it stays refused: `W(1:FUNCTION NUMVAL(Q))`, whose length is not known before the run, and `W(1:LENGTH OF P)`, whose length Cobaltite does not work out yet: write a number, `W(1:3)`. Only a call prototype whose parameter has one byte takes it;
- `UPPER-CASE`, `LOWER-CASE`, `REVERSE` and `TRIM` of characters written `G::Y(…)` or `G(…)::Y` with a function in the subscript.

**These are refused before the run, which ran by accident:**

| Dialects | Statement | An earlier Cobaltite | What to do |
| --- | --- | --- | --- |
| Micro Focus, IBM, GnuCOBOL | `MOVE` of such a number or edited item to an item `PIC A`, and back | Moved the characters | Describe the item with `PIC X`, or move over an item `PIC X` |
| Micro Focus, IBM, GnuCOBOL | `MOVE` of a number, `ZERO` or an edited item to such an element `PIC A`, and of that to a number | Moved the characters, or stopped at the `MOVE` | Describe the element with `PIC X`; `FUNCTION NUMVAL(…)` of it for the number |
| IBM; GnuCOBOL to and from `PIC A` only | `MOVE` with such an element of `USAGE INDEX` | Ran | `SET` to an index-name, and from that to the number |
| Micro Focus, IBM | `UPPER-CASE`, `REVERSE` and `TRIM` of such a number of `USAGE DISPLAY` | Gave its digits | Move the number to an item `PIC X`, and take the function of that |
| Micro Focus | `STRING … INTO` such a group | Ran | Name an item of the group, or a part, `GR(…)(1:4)` |

With `--dialect MF` this program stops with these messages, and nothing is executed:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 N PIC 9(3) VALUE 7.
01 AA PIC A(3).
01 G1.
   05 T PIC 9(3) OCCURS 3 VALUE 1.
01 G2.
   05 AL PIC A(3) OCCURS 3.
01 G3.
   05 GR OCCURS 3.
      10 NAME PIC X(4).
      10 CODE-1 PIC 9(2).
PROCEDURE DIVISION.
    MOVE T(FUNCTION NUMVAL(P(1:1))) TO AA
    MOVE N TO AL(FUNCTION NUMVAL(P(1:1)))
    DISPLAY FUNCTION REVERSE(T(FUNCTION NUMVAL(P(1:1))))
    STRING "ab" DELIMITED BY SIZE INTO GR(FUNCTION NUMVAL(P(1:1)))
    STOP RUN.
END PROGRAM SHOW.
```

```text
SHOW.cbl:17:40: T(FUNCTION NUMVAL(P(1:1))) is numeric, so it cannot be moved to AA, which is alphabetic
SHOW.cbl:18:15: N is numeric, so it cannot be moved to AL(FUNCTION NUMVAL(P(1:1))), which is alphabetic
SHOW.cbl:19:30: T(FUNCTION NUMVAL(P(1:1))) is a number, but the argument of REVERSE has to be of letters or other characters (HRLHLHPDF71A)
SHOW.cbl:20:40: GR(FUNCTION NUMVAL(P(1:1))) is a group, but the target of STRING has to be an elementary alphanumeric item (HRLHLHPDFC07)
```

This one runs, also with IBM and GnuCOBOL, and shows what is below it:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 N PIC 9(3) VALUE 7.
01 AA PIC X(3).
01 TX PIC X(3).
01 G1.
   05 T PIC 9(3) OCCURS 3 VALUE 1.
01 G2.
   05 AL PIC X(3) OCCURS 3.
01 G3.
   05 GR OCCURS 3.
      10 NAME PIC X(4) VALUE SPACES.
      10 CODE-1 PIC 9(2) VALUE 0.
PROCEDURE DIVISION.
    MOVE T(FUNCTION NUMVAL(P(1:1))) TO AA
    DISPLAY AA
    MOVE N TO AL(FUNCTION NUMVAL(P(1:1)))
    DISPLAY AL(2)
    MOVE FUNCTION NUMVAL(AL(FUNCTION NUMVAL(P(1:1)))) TO N
    DISPLAY N
    MOVE T(FUNCTION NUMVAL(P(1:1))) TO TX
    DISPLAY FUNCTION REVERSE(TX)
    STRING "ab" DELIMITED BY SIZE INTO NAME(FUNCTION NUMVAL(P(1:1)))
    STRING "cd" DELIMITED BY SIZE INTO GR(FUNCTION NUMVAL(P(3:1)))(1:4)
    DISPLAY NAME(2) NAME(1) "|"
    STOP RUN.
END PROGRAM SHOW.
```

```text
001
007
007
100
ab  cd  |
```

With `--dialect IBM` this one stops with the message below it:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 N PIC 9(3).
01 G1.
   05 T PIC X OCCURS 3 INDEXED BY J.
01 G2.
   05 IDX INDEX OCCURS 3.
PROCEDURE DIVISION.
    SET J TO 3
    SET IDX(2) TO J
    MOVE IDX(FUNCTION NUMVAL(P(1:1))) TO N
    DISPLAY N
    STOP RUN.
END PROGRAM SHOW.
```

```text
SHOW.cbl:14:42: IDX(FUNCTION NUMVAL(P(1:1))) is an index, so it cannot be moved to N, which is numeric
```

In place of the `MOVE`:

```cobol
    SET J TO IDX(FUNCTION NUMVAL(P(1:1)))
    SET N TO J
```

What `check` tells of such elements is in [the linter](lint.md#a-reference-modification-within-a-subscript).

## The number of bytes of a group with RM/COBOL

**The number in the `USAGE` of a group is for the items in it which have no `USAGE` clause of their own** (RM/COBOL Language Reference 12, p. 141; for `DIALECT"RM"` of Micro Focus HRLHLHDRMF01U909). In this group `A` has 4 bytes, `B` 2 and `C` 3, so `LENGTH OF G` is 9; it was 11.

```cobol
01 G BINARY (4).
   05 A PIC 9(2).
   05 B PIC 9(2) BINARY.
   05 C PIC 9(2) BINARY (3).
```

- A group in it with a `USAGE` and no number ends the number for its own items; a group without a `USAGE` passes it on.
- `COMP-1` of a group is the same here: its 2 bytes are for the items without a `USAGE` clause. The page has the rule for `BINARY`, `COMP-4` and `COMP-5` only, so this is a choice of Cobaltite.
- Micro Focus without `DIALECT"RM"` gives the number to `B` too (HRLHLHPDF40Q): `LENGTH OF G` is 11, as before.
- With `05 B PIC 9(2) BINARY (4).` the group has the 11 bytes of before.

**Files:** with `--dialect RM` alone no file is read or written, as its rules for files are not known, so there is no old file. With a rule file which extends `RM` and has rules for files, as this one, there can be one:

```toml
format = 1
name = "rm-files"
extends = ["MF-run", "RM"]
```

Read with the unchanged description, `A`, `B` and `C` with 1, 2 and 3 become 1, 0 and 512, and at the end a record more can come, without an error. A file which RM/COBOL itself wrote has the new bytes.

To convert an old file:

1. Copy the record description and give it other names. In the copy, write the number of the group at the binary items (and groups) which have a `USAGE` and no number: `05 OLD-B PIC 9(2) BINARY (4)`. This is the old record.
2. Run a program which reads the old file with this record and writes the new file with the unchanged description. It moves item by item, not the group.
3. Put the new file in the place of the old one.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT OLD-FILE ASSIGN TO "old.dat" ORGANIZATION SEQUENTIAL.
    SELECT NEW-FILE ASSIGN TO "new.dat" ORGANIZATION SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD OLD-FILE.
01 OLD-G BINARY (4).
   05 OLD-A PIC 9(2).
   05 OLD-B PIC 9(2) BINARY (4).
   05 OLD-C PIC 9(2) BINARY (3).
FD NEW-FILE.
01 G BINARY (4).
   05 A PIC 9(2).
   05 B PIC 9(2) BINARY.
   05 C PIC 9(2) BINARY (3).
WORKING-STORAGE SECTION.
01 AT-END PIC X VALUE "N".
PROCEDURE DIVISION.
MAIN-1.
    OPEN INPUT OLD-FILE OUTPUT NEW-FILE
    PERFORM UNTIL AT-END = "Y"
        READ OLD-FILE
            AT END MOVE "Y" TO AT-END
            NOT AT END
                MOVE OLD-A TO A
                MOVE OLD-B TO B
                MOVE OLD-C TO C
                WRITE G
        END-READ
    END-PERFORM
    CLOSE OLD-FILE NEW-FILE
    STOP RUN.
```

Where the record has to stay as it was, change only the description: write the number at the items in it, as in step 1.

**A rule file of your own needs the rule** if it has `given-bytes` and extends neither `MF` nor `RM`. Without it, or with `"unknown"`, the length of `B` is not known, and the message is `the length of B is not known: the rules of own do not tell whether the number of bytes of its group is for an item with a USAGE clause too (storage.binary.group-bytes)`. The same holds for an item without a `USAGE` clause below such an item, as `10 B PIC 9(2)` below `05 H BINARY` in `01 G BINARY (4)`. An item with its own number keeps its length, and so does an item in no such group or below no such item. These lines give the bytes of before; `"items-without-usage"` those of RM/COBOL:

```toml
[storage.binary]
group-bytes = "binary-items"
```

## USAGE with a number of bytes

**`BINARY (4)`, `COMP (4)`, `COMP-4 (4)` and `COMP-5 (4)` of Micro Focus give the bytes and nothing else** (HRLHLHPDF40Q): a text in a group with a number is `DISPLAY`, `X(4) COMP (4)` is a problem in `check`, and the number of a group is for the binary items in it without one.

**`COMP (n)` is refused before the run where `COMP` is not binary.** With `COMP"DISPLAY"`, `COMP"PACKED"`, `COMP"UNPACKED"` (also from `DIALECT"RM"`) or `MS` such an entry is an error of the program (COBCH1804, afs1742953264826):

```cobol
      $SET COMP"DISPLAY"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(4) COMP (2).
       PROCEDURE DIVISION.
           MOVE 7 TO N.
           DISPLAY N.
           STOP RUN.
       END PROGRAM M.
```

`cobaltite run M.cbl` refuses it with `USAGE COMP (2) with COMP"DISPLAY": only a binary item can have a number of bytes, and COMP is none then (COBCH1804, afs1742953264826); remove the number, or give COMP"BINARY"; BINARY (2) is binary with every directive`. In its place `01 N PIC S9(4) BINARY (2).` or `$SET COMP"BINARY"` with `COMP (2)` runs, and shows `+0007`.

**`PREPROCESS(cobsql)`: an item of `COMP (n)`, `COMP-4 (n)` or `BINARY (n)` is the point `USQ144`, refused before the run.** No page tells whether COBSQL converts such an item to `COMP-5` as it does `COMP`; left as it is, `DISPLAY` shows a digit less and the bytes are in the other order. With `cobaltite run M.cbl` it is refused with `not supported with PREPROCESS(cobsql): N, an item of USAGE COMP (4), as no page tells whether COBSQL converts an item with a number of bytes to COMP-5 (fcx1742952535182, wsr1742952511382); write COMP-5 (4)`:

```cobol
      $SET PREPROCESS(cobsql) ENDP
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 N PIC S9(9) COMP (4).
           EXEC SQL END DECLARE SECTION END-EXEC.
       PROCEDURE DIVISION.
           MOVE 7 TO N.
           DISPLAY N.
           STOP RUN.
       END PROGRAM M.
```

In its place `01 N PIC S9(9) COMP-5 (4).` runs and shows `+0000000007`. With `--unspecified USQ144=unguaranteed` the warning `USQ144` is given and the program runs, showing `+000000007`, with the highest byte first.

**`CALL "SQLADR"` with a length which has a number of bytes is the point `USQ145`, refused before the run.** SQLLIB reads the length in the order of the machine (Pro\*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C), and no page tells whether the precompiler makes the item COMP-5. With `cobaltite run --sql oracle M.cbl` it is refused with `not supported: the buffer BF of CALL "SQLADR" begins with VL, which is COMP (2) (big-endian) here, and no page tells whether the precompiler makes it COMP-5, the order in which SQLLIB reads a length (19c, F.1.2, GUID-5EBBE48C); write COMP-5 (2)`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BF.
          05 VL PIC S9(4) COMP (2).
          05 VT PIC X(10).
       01 AD PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           CALL "SQLADR" USING BF AD
           DISPLAY "RAN"
           STOP RUN.
       END PROGRAM M.
```

In its place `05 VL PIC S9(4) COMP-5 (2).` runs and shows `RAN`. With `--unspecified USQ145=unguaranteed` the warning `USQ145` is given and the program runs: SQLLIB gets the bytes as they are, and a length of 1 is 256 for it. An item without a number is `USQ053`.

## AS with a TYPEDEF in SET and MOVE

**`AS` behind a pointer or `ADDRESS OF` gives it the type of the other pointer, whatever the name of the `TYPEDEF`** (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0). It can be behind a qualified pointer, one with a subscript and the receiver too:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COERCED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KIND1 TYPEDEF.
          03 C-1 PIC X(10).
       01 KIND2 TYPEDEF.
          03 C-1 PIC X(10).
       01 P1 POINTER KIND1.
       01 P2 POINTER TO KIND2.
       01 PG.
          03 PQ POINTER KIND1 OCCURS 3.
       01 G KIND1.
       PROCEDURE DIVISION.
           MOVE "0123456789" TO C-1 OF G
           SET P1 TO ADDRESS OF G
           SET P2 TO P1 AS KIND2
           DISPLAY C-1 AT P2
           SET P2 TO ADDRESS OF G AS KIND2
           DISPLAY C-1 AT P2
           SET PQ(2) TO P1
           SET P2 TO PQ OF PG(2) AS KIND2
           DISPLAY C-1 AT P2
           MOVE NULL TO P2
           MOVE P1 AS KIND2 TO P2
           DISPLAY C-1 AT P2
           STOP RUN.
       END PROGRAM COERCED.
```

It shows:

```text
0123456789
0123456789
0123456789
0123456789
```

Without `AS` the program is refused, as `P2` points to `KIND2` and `P1` to `KIND1`. A name which is no `TYPEDEF` is refused with `there is no TYPEDEF KIND3 in this program for AS`.

**`MOVE` of a pointer, of `ADDRESS OF` an item or of `NULL` does what `SET` does** (HRLHLHPDFA02 of Enterprise Developer 2.1), to pointers and to `ADDRESS OF` a record: `MOVE P1 TO ADDRESS OF L` is `SET ADDRESS OF L TO P1`.

- It came with Visual COBOL and Enterprise Developer 2.1 (level 16). With an older version it is refused: `a pointer in a MOVE at level 12 of Micro Focus`. Write `SET`.
- `AS` in a `MOVE` needs 10.0 (level 23), as typed pointers do.
- A program-pointer goes only to another one: `both need the same type in a MOVE`.
- A pointer to an item which is no pointer, or the other way round, stays refused.

## A parameter which is an item of the program around it

**A parameter has to be described in the program whose header names it.** For Micro Focus it can be a level 01 or 77 of its `LINKAGE SECTION`, or a level 01 or 77 of its `WORKING-STORAGE` or `FILE SECTION`, which gets a copy (HRLHLHDPF602). A name which finds a `GLOBAL` item of a program around it is refused before the run. IBM wants the item in the `LINKAGE SECTION` (Enterprise COBOL 6.4 Language Reference, PDF p. 288), and the pages of Micro Focus do not tell what such a parameter is. GnuCOBOL takes one of the `LINKAGE SECTION` of the container, which Cobaltite does not execute yet.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC 9(3) VALUE 1.
LINKAGE SECTION.
01 R PIC 9(3) GLOBAL.
PROCEDURE DIVISION.
    CALL "INNER" USING A
    DISPLAY A
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
PROCEDURE DIVISION USING R.
    MOVE 42 TO R
    GOBACK.
END PROGRAM INNER.
END PROGRAM SHOW.
```

`run` ends with this message, and nothing is executed:

```text
SHOW.cbl:14:26: not supported: R, which belongs to another program: describe R in the LINKAGE SECTION of INNER
```

`check` ends with status 0 and tells

```text
SHOW.cbl:14:26: uncertain: R after USING is an item of SHOW, a program around INNER: what INNER does with its argument is not known
```

With the item in INNER the program runs in Micro Focus, IBM, GnuCOBOL and ISO 1985, and shows `042`. These lines go before the `PROCEDURE DIVISION` of INNER; the item of the container can stay:

```cobol
DATA DIVISION.
LINKAGE SECTION.
01 R PIC 9(3).
```

**With Micro Focus a contained program can have `RETURNING` in its header**, as a separate one (HRLHLHDPF602, HRLHLHPDF403). IBM forbids it there (Enterprise COBOL 6.4 Language Reference, p. 264), and the message says what to do: give the item back as a parameter after `USING`.

## A single integer added to a binary item of GnuCOBOL

**With `--dialect GC` an arithmetic statement which adds or subtracts one integer keeps the bits of a binary receiver, and an operand of four bytes without a sign counts as a signed number of 32 bits**, as cobc 3.2 does (measured). `ADD`, `SUBTRACT` (also with `CORRESPONDING`), `SET … UP BY`, `SET … DOWN BY` and the step of `PERFORM VARYING` are in it. `COMPUTE`, `GIVING`, `MULTIPLY`, `DIVIDE`, `MOVE`, a sum of two operands, `ROUNDED` and `ON SIZE ERROR` stay as before.

This program shows it:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. BELOWZERO.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(4) COMP-5.
01 C PIC 99 VALUE 1.
01 D PIC 9(9) COMP-5.
01 DR REDEFINES D PIC X(4).
01 Z PIC 9(9).
PROCEDURE DIVISION.
    MOVE 0 TO N
    SUBTRACT 1 FROM N
    DISPLAY N
    MOVE 1 TO N
    ADD -3 TO N
    DISPLAY N
    PERFORM VARYING N FROM 1 BY 1 UNTIL N > 5
        ADD 1 TO C
    END-PERFORM
    DISPLAY C " " N
    MOVE X"00286BEE" TO DR
    MOVE 5 TO Z
    SUBTRACT D FROM Z
    DISPLAY Z
    GOBACK.
```

It shows

```text
65535
65534
06 00006
294967301
```

- `N` is without a sign: `SUBTRACT 1` gives 65535, `ADD -3` gives 65534. With a sign it gives -1 and -2 as before.
- `PERFORM VARYING N FROM 1 BY 1 UNTIL N > 5` ends with 6, and `DISPLAY` shows `00006`. The same loop `UNTIL N > 99` with `PIC 99 COMP` ends with 100, which `DISPLAY` shows as `00` with `GC`, as `00100` with `GC,GC+RM` and `GC,GC+BS2000`.
- `D` is 4000000000 in four bytes without a sign; it counts as -294967296, so `5 - D` gives 294967301.
- With `--rules GC,GC+ACU` and `--rules GC,GC+RM` the result is the same, as with cobc 3.2 `-std=acu` and `-std=rm`. With `-std=bs2000` write `GC,GC+BS2000`: `COMP` is cut to its picture there and a `PERFORM` stays active with one count, as with `-std=default`.
- Micro Focus does not change; its own rule for an item without a sign, which holds what its bytes hold (HRLHLHCLANU943), is for `COMP-5` and `COMP-X`; `COMP` is cut to its picture. IBM and ISO 1985 keep their arithmetic results; `JSON GENERATE` and `XML GENERATE` of both, and `DISPLAY` of `COMP-1` and `COMP-2` of ISO 1985, change as the table at the top of this page says.
- `DISPLAY` of a `COMP`, `COMP-4` or `BINARY` item whose bytes hold more than its picture shows only the digits of its picture with `GC`, `GC,GC+ACU` and `GC,GC+MF`: `PIC 9(4) COMP` with 65535 shows `5535`. With `GC,GC+IBM`, `GC,GC+MVS`, `GC,GC+BS2000` and `GC,GC+RM` it shows `65535`, and a `COMP-5` item shows all its digits with each of them. `JSON GENERATE` and `XML GENERATE` write a `COMP-5` item with the digits of its picture, `5535`, in Java too.
- Not yet: `NOT ON SIZE ERROR` alone with `COMP-5` and the like; such a statement stays as before, and gives 1 for 0 before `SUBTRACT 1`. `COMP-X` of GnuCOBOL is refused.

## GnuCOBOL: PIC X(n) COMP-5 is a number

**In GnuCOBOL an item of `PIC X(n) COMP-5` without a level 88 is a number of 2, 4, 7, 9, 12, 14, 16 or 18 digits for n = 1 to 8, as with cobc 3.2.** `MOVE 65` stores X"4100" and `DISPLAY` shows `00065`; a level 88 directly under it leaves it characters. An earlier Cobaltite stored the characters `65` and cut numbers on the right.

A file written by an earlier Cobaltite must be converted. Describe the old record with the item as `PIC X(n)` without `COMP-5` and other names; move it to the item of the new record, `PIC X(n) COMP-5`, and the other items one by one; write the new records again, so that a key is made again. A number with more than n digits was cut when it was stored and cannot be had back.

This program writes two old records, converts them and reads the new file:

```cobol
identification division.
program-id. CONVERT.
environment division.
input-output section.
file-control.
    select old-file assign to "old.dat" organization sequential.
    select new-file assign to "new.dat" organization sequential.
data division.
file section.
fd old-file.
01 old-rec.
   05 old-a pic x(2).
   05 old-b pic x.
fd new-file.
01 new-rec.
   05 new-a pic x(2) comp-5.
   05 new-b pic x.
working-storage section.
01 eof pic x value "n".
procedure division.
    open output old-file
    move "65a" to old-rec
    write old-rec
    move "7 b" to old-rec
    write old-rec
    close old-file
    open input old-file
    open output new-file
    perform until eof = "y"
        read old-file at end move "y" to eof
        end-read
        if eof = "n"
            move old-a to new-a
            move old-b to new-b
            write new-rec
            display function hex-of (new-rec)
        end-if
    end-perform
    close old-file new-file
    open input new-file
    perform 2 times
        read new-file
        display new-a new-b
    end-perform
    close new-file
    display "done"
    goback.
```

It shows

```text
410061
070062
00065a
00007b
done
```

Where cobc 3.2 refuses a COMP-5 number where characters are asked for, Cobaltite refuses it before anything runs. It runs where it takes the bytes or digits: `INSPECT N`, `STRING ... INTO N`, `UNSTRING N`, a part, comparisons and `EVALUATE`, `ORD`, `NUMVAL`, `HEX-OF`, `CONCATENATE` and `CALL N`. Redefine it as `PIC X(n)` or move it to a `PIC X` item; a `FILE STATUS` uses an item of USAGE DISPLAY.

- `STRING N DELIMITED BY SIZE INTO X`, `UNSTRING X DELIMITED BY N INTO X`, `INSPECT X TALLYING C FOR ALL N` and `DISPLAY FUNCTION HEX-TO-CHAR (N)`: `N has to be an integer with USAGE DISPLAY here`. For a part `STRING N (1:1) DELIMITED BY SIZE INTO X`: `N (1:1) has to be of USAGE DISPLAY here: use an item PIC X(n) which redefines N (cobc 3.2, measured)`.
- `MOVE SPACES TO N`: `N is a number, which cannot receive this constant`; `VALUE SPACES` at N: `a number needs a numeric VALUE`; `FILE STATUS IS N`: `FILE STATUS N must be USAGE DISPLAY (cobc 3.2, measured)`.
- `DISPLAY FUNCTION TRIM (N)`: `not supported: DISPLAY of TRIM of N, a binary number, as the digits which it shows depend on the bytes which are left; MOVE it to an item first`.
- Not yet: `MAX`, `MIN`, `ORD-MAX` and `ORD-MIN` with characters compare by the m digits of the number, but where the number wins the result is read as its digits (DISPLAY width and LENGTH differ from the item); `FUNCTION LENGTH (N (1:1))` is 1 and `FUNCTION MEAN (N)` has 9 digits.

An item with a level 88 directly under it stays characters, and none of these refusals applies to it.

<a id="files-of-objects"></a>

## Files of objects

**Each object has its own file for a `SELECT` of the `OBJECT` paragraph, and each class object for one of `CLASS-OBJECT`** (Micro Focus, "Files in OO Programs", `opclap` of Server Express 4.0 SP2). So two objects can have two files open at once:

```cobol
PROGRAM-ID. Twofiles.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Writer IS CLASS "writer".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A OBJECT REFERENCE.
01 B OBJECT REFERENCE.
PROCEDURE DIVISION.
    INVOKE Writer "new" RETURNING A
    INVOKE Writer "new" RETURNING B
    INVOKE A "named" USING BY CONTENT "one.dat"
    INVOKE B "named" USING BY CONTENT "two.dat"
    INVOKE A "openfile"
    INVOKE B "openfile"
    INVOKE A "put" USING BY CONTENT "first "
    INVOKE B "put" USING BY CONTENT "second"
    INVOKE A "closefile"
    INVOKE B "closefile"
    STOP RUN.
END PROGRAM Twofiles.

CLASS-ID. Writer INHERITS FROM Base.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Base IS CLASS "base"
    Writer IS CLASS "writer".
OBJECT.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT G ASSIGN TO G-NAME
        ORGANIZATION LINE SEQUENTIAL FILE STATUS G-STATUS.
DATA DIVISION.
FILE SECTION.
FD G.
01 G-RECORD PIC X(6).
OBJECT-STORAGE SECTION.
01 G-NAME PIC X(7).
01 G-STATUS PIC XX.

METHOD-ID. "named".
DATA DIVISION.
LINKAGE SECTION.
01 N PIC X(7).
PROCEDURE DIVISION USING N.
    MOVE N TO G-NAME
    EXIT METHOD.
END METHOD "named".

METHOD-ID. "openfile".
PROCEDURE DIVISION.
    OPEN OUTPUT G
    DISPLAY "OPEN " G-NAME " " G-STATUS
    EXIT METHOD.
END METHOD "openfile".

METHOD-ID. "put".
DATA DIVISION.
LINKAGE SECTION.
01 R PIC X(6).
PROCEDURE DIVISION USING R.
    WRITE G-RECORD FROM R
    DISPLAY "WRITE " G-NAME " " G-STATUS
    EXIT METHOD.
END METHOD "put".

METHOD-ID. "closefile".
PROCEDURE DIVISION.
    CLOSE G
    DISPLAY "CLOSE " G-NAME " " G-STATUS
    EXIT METHOD.
END METHOD "closefile".
END OBJECT.
END CLASS Writer.
```

The ends of the lines depend on the platform, so a rule file has to name it, `unix` or `windows`. This is `unix.toml`:

```toml
format = 1
name = 'unix-mf'
extends = ['MF']
platform = 'unix'
```

Run it with:

```sh
cobaltite run --dialect MF --format FREE --rules unix.toml twofiles.cbl
```

It shows this, and `first` is in `one.dat` and `second` in `two.dat`:

```text
OPEN one.dat 00
OPEN two.dat 00
WRITE one.dat 00
WRITE two.dat 00
CLOSE one.dat 00
CLOSE two.dat 00
```

**One file for all objects** needs `EXTERNAL`. With this entry and `ASSIGN TO "one.dat"` one object can open the file and another one use it; the second `OPEN` gets 41 then, and the second `CLOSE` 42:

```cobol
FD G EXTERNAL.
```

- A file of the body of the class, before `CLASS-OBJECT` and `OBJECT`, is one for all objects too.
- `"finalize"` closes the open files of the object. A `CLOSE` after it gets 42.
- `"copy"`, `"basicCopy"` and `"deepCopy"` of an object with an open file stop the run: `not supported: a copy of an object whose file G is open, as no page tells whether the copy has it open too: close G before the object is copied`. Close the file first. `--unspecified UOO134=unguaranteed` goes on, and the copy has the file closed.

## Receivers and subscripts while bytes are not known

**A statement does what it does without such bytes, until it uses one of them.** Some bytes of the storage can be without a known value:

- new memory of `CBL_ALLOC_MEM` (Micro Focus), until all of it has a value or is given back;
- the rest of a record area after a shorter record (dialects of the IBM mainframe, and Micro Focus with `HOSTFD`);
- the item of `ACCEPT ... FROM ENVIRONMENT` where the variable is not there (Micro Focus);
- a parameter with `rest = "unknown"` in the [description of the input](input/README.md);
- a copy of the SQLCA, the targets of a block of PL/SQL which ended with an exception, a NULL with `UNSAFE_NULL=YES`, and one without an indicator in a `FETCH` of OpenESQL.

In such a run `run` and compiled programs looked at each item of a statement before it began, with the subscripts of before. Now a receiver whose place an earlier one changes is looked at when its turn comes, but for the subscripts of pointers in a `SET` of IBM, which are those of before the statement ([more](move-subscripts.md#set)), and an item which cannot be found is told only where the statement comes to it. Java did so already, but for `SET ADDRESS OF`. Where an item cannot be found, only these stopped before: any item with new memory, a description of the input or the SQL sources; after a shorter record and after `ACCEPT`, only an item which is itself in that storage (the record area, or the item of `ACCEPT` and what redefines it).

`K` is 0 where nothing else is said, `E` is a table with values, and `TN` a table in such bytes:

| Statement | An earlier Cobaltite | Now |
| --- | --- | --- |
| `ADD 1 TO K E(K)`, also `SUBTRACT`, `MULTIPLY` and `DIVIDE ... INTO` | `a subscript of E is 0, and has to be from 1 to 3` | Goes on with `E(1)` |
| `COMPUTE C = 1 / K + E(K) ON SIZE ERROR ...` | `a subscript of E is 0, and has to be from 1 to 3` | The statements of `ON SIZE ERROR` |
| The same without `ON SIZE ERROR` | `a subscript of E is 0, and has to be from 1 to 3` | `division by zero` |
| `CALL "NOSUCH" USING E(K) ON EXCEPTION ...` | `a subscript of E is 0, and has to be from 1 to 3` | The statements of `ON EXCEPTION` |
| `STRING "abcdef" E(K) DELIMITED BY SIZE INTO A`, `A` has 3 characters; not GnuCOBOL | `a subscript of E is 0, and has to be from 1 to 3` | Overflow, goes on |
| `SUBTRACT 1 FROM K TN(K)`, `K` is 2, only `TN(1)` has a value | `TN is used, but what is in it is not known` | Goes on with `TN(1)` |
| `MOVE 2 TO TN(1) E(TN(1))` | `TN is used, but what is in it is not known` | Goes on: `TN(1)` is 2 when `E` is found |
| **`ADD 1 TO K TN(K)`, `K` is 1, `TN(2)` has no value, binary** | Went on with what was in the bytes | `TN is used, but what is in it is not known` |
| **`SET` of pointers one of which moves another, as `SET Q1 TP(N + 1) TO NULL` with `N` in the storage of `Q1`, or `CALL` or `INVOKE ... RETURNING ... ON EXCEPTION` which gives its item nothing, and later a use of bytes without a value** | In some of these cases went on with what was in the bytes | `... is used, but READ left it undefined`, or `but ACCEPT ... FROM ENVIRONMENT left it undefined`, at the later use. `Q1` is changed first and `TP` is found with the new `N`; with IBM with the `N` of before ([more](move-subscripts.md#set)), and the run stops at the `SET` if that `TP` is not there or its subscript has no value |
| **Micro Focus: `SET ADDRESS OF NM E(TN(1) + 1) TO PT`, `TN` is in `NM`, `PT` is at new memory** | Went on, if `NM` had an address before | `TN is used, but what is in it is not known` |
| **Micro Focus: in a program with `SET` of a pointer `UP BY` or `DOWN BY`, a use behind that `SET` of bytes which `ACCEPT ... FROM ENVIRONMENT` left without a value** | Went on with what was in the bytes | `... is used, but ACCEPT ... FROM ENVIRONMENT left it undefined` |
| Micro Focus with `HOSTFD`: the same program does a `MOVE` of bytes which a shorter record left undefined, from an item of characters or a group to items of characters or groups of its own storage | Stopped at the `MOVE` | Goes on and takes their state along: the run stops where what the `MOVE` filled from them is used. With `CALL`, `INSPECT`, `STRING`, `UNSTRING`, `ACCEPT ... FROM ENVIRONMENT`, `JSON GENERATE` or `XML GENERATE` in the program it stops at the `MOVE` as before |

After a shorter record the message is `TN is used, but READ left it undefined`, after `ACCEPT` without the variable `TN is used, but ACCEPT ... FROM ENVIRONMENT left it undefined`.

**Only the statements in bold stop programs which went on.** `ADD` and `SET ADDRESS OF` give the message at that statement, `CALL`, `SET Q1` and `SET ... UP BY` where the bytes are used later; with IBM `SET Q1` can stop at that statement too. This program, with `cobaltite run --dialect MF --format FREE TURN.cbl`, showed `2 00001` and now stops at the `ADD`:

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

**Two programs of Micro Focus with `SET ... UP BY`**, run with `cobaltite run --dialect MF --format FREE`. This one went on and showed the 4 bytes of `g`; now it stops at the `DISPLAY` with `G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined`. **What to do:** give the item a value first, with `move spaces to g` in front of the `display`.

```cobol
identification division.
program-id. KEPT.
data division.
working-storage section.
01 vn pic x(8) value "NOPE_X".
01 g pic x(4).
01 w pic x(8) value "abcd".
01 pt pointer.
procedure division.
accept g from environment vn
set pt to address of w
set pt up by 1
display g
goback.
```

The next one stopped at the `MOVE` with `UR is used, but READ left it undefined`; now it shows `AB` and stops at `display h(3:2)` with `H is used, but READ left it undefined`. **What to do:** use only what was read, or move only that: with `move ur(1:ul) to h` it shows `AB` and two spaces.

```cobol
$set hostfd
identification division.
program-id. CARRIED.
environment division.
input-output section.
file-control.
select uf assign to "kept.dat".
data division.
file section.
fd uf record varying from 2 to 8 depending on ul.
01 us pic x(2).
01 ur pic x(8).
working-storage section.
01 ul pic 9(4) comp value 2.
01 h pic x(8).
01 w pic x(8).
01 pt pointer.
procedure division.
open output uf
move "AB" to us
write us
close uf
open input uf
read uf
set pt to address of w
set pt up by 1
move ur to h
display h(1:2)
display h(3:2)
goback.
```

**Not yet so:** with `GC`, `run` and compiled programs still stop for an operand of `STRING` or `UNSTRING` with a subscript which is not valid, also if the statement does not come to it. Test the subscript with `IF` before the statement.


## A function which leaves an argument out

**Who is affected:** a program of Micro Focus with a function of the user with `STICKY-LINKAGE"2"` in which a reference leaves an argument out, itself or inside another function, or refers to a function which calls a program. What can stand beside such a reference is in [functions of the user](functions.md#sticky-linkage2-and-an-argument-which-is-left-out); each statement which does not fit there is refused before the run, reached or not; only where a `WHEN` can leave such a function out, as in the last line below, the run stops there. For example, after `PUREF (X K)` and `BUMP (X K)`, where `PUREF` adds its two parameters, `BUMP` adds 1 to its second one, `VIAB` refers to `BUMP` with one argument, `CALLER` calls a program and `CHANGE` changes its parameter:

| Statement | An earlier Cobaltite | Now | Write |
| --- | --- | --- | --- |
| `COMPUTE Z = K + VIAB (X)` | 106, where the other order gives 105 | Refused | `MOVE VIAB (X) TO J`, then `K + J` |
| `COMPUTE Z = Y + BUMP (X)` | Ran | Refused | `Y + BUMP (X K)` |
| `COMPUTE Z = Y + CALLER (X)`, `ADD CALLER (X) TO Y`, `MOVE CALLER (X) TO T (J)`, `IF CALLER (X) = Y` | Ran | Refused | `MOVE CALLER (X)` to an item, and use the item |
| `IF PUREF (X) = 1 OR PUREF (Y)`, `= 1 OR PUREF (Y K2)`, `= 1 OR CHANGE (Y)` | Ran | Refused | `PUREF (X K)` and `PUREF (Y K)`, or the `MOVE` |
| `IF ONE (X) = 1 OR CALLER (Y)`, where `ONE` only computes | Ran | Refused | `MOVE CALLER (Y) TO J`, then `= 1 OR J` |
| `EVALUATE PUREF (X) WHEN CHANGE (Y)` | Ran | Refused | `EVALUATE PUREF (X K)`, or the `MOVE` |
| `IF PUREF (X K) = 1 OR PUREF (Y K2)`, with `PUREF (X)` elsewhere in the source | Ran; the later `PUREF (X)` had `K2` | Refused | `MOVE PUREF (X K) TO J`, then `J = 1 OR PUREF (Y K2)` |
| `EVALUATE 16 WHEN 16 ... WHEN PUREF (Y K2)`, with `PUREF (X)` elsewhere in the source | The first `WHEN` | The run stops at the first `WHEN` | `MOVE PUREF (Y K2) TO J` before, then `WHEN J` |

**What to do:** change the statement as the message says. A program without `STICKY-LINKAGE"2"` is not affected.

## Two names of one storage

**An `EXTERNAL` record which a contained program describes again is the same storage by both names (HRLHLHPDF409), and so are the records of files with `SAME AREA` for Micro Focus (HRLHLHPDF20A).** An earlier Cobaltite took the two names for two storages in some statements, in `run`, compiled programs and Java.

`K` and `N` are one digit here:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9.
PROCEDURE DIVISION.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 N PIC 9.
01 TBL VALUE "0000".
   05 T PIC 9 OCCURS 4.
01 S PIC X(3) VALUE "3,4".
PROCEDURE DIVISION.
    UNSTRING S DELIMITED BY "," INTO N T (K).
    DISPLAY TBL.
    MOVE "0000" TO TBL.
    MOVE 1 TO N.
    INITIALIZE N T (K) REPLACING NUMERIC DATA BY 4.
    DISPLAY TBL.
    MOVE K TO N.
    DISPLAY "END".
    GOBACK.
END PROGRAM INNER.
END PROGRAM MAIN.
```

- With Micro Focus, IBM and ISO 1985 it shows `4000` twice, as with one name for both: the subscript is that of before the statement. An earlier Cobaltite showed `0040` and `0004`. GnuCOBOL keeps `0040` and `0004`.
- Then Micro Focus and IBM stop at the `MOVE`, with the point `URR061`. ISO 1985 and GnuCOBOL go on and show `END`, as an earlier Cobaltite did for all:

```text
MOVE with K and N, which share storage
```

With `01 W PIC 9.` in `INNER`, write this instead of the `MOVE`, and it shows `END`:

```cobol
    MOVE K TO W.
    MOVE W TO N.
```

A `MOVE` finds its sender once, before its first receiver, also where a receiver is a group which changes the subscript of the sender (HRLHLHPDFA02). `K` and `N` are one byte here, and `G1` is a group:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9.
PROCEDURE DIVISION.
P1.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 N PIC 9.
01 TBL VALUE "3456".
   05 T PIC 9 OCCURS 4.
01 X1 PIC 9.
01 G1.
   05 G2 PIC X.
PROCEDURE DIVISION.
P1.
    MOVE T (K) TO N X1.
    DISPLAY N X1.
    MOVE 1 TO N.
    MOVE T (K) TO N G1.
    DISPLAY N G1.
    EXIT PROGRAM.
END PROGRAM INNER.
END PROGRAM MAIN.
```

- With Micro Focus, IBM and ISO 1985 it shows `33` twice, as with one name for both. An earlier Cobaltite showed `33` and then `35`.
- GnuCOBOL showed and shows `33` twice.

`SAME AREA` is one storage with Micro Focus and RM/COBOL for all files, with IBM for files with `ORGANIZATION INDEXED` or `RELATIVE`. For the other dialects, GnuCOBOL and ISO 1985, it changes nothing. In this program of Micro Focus, `TARIFF` can change `BILL-FEE` through `ORDER-FEE`, whose address it got:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 AMOUNT PIC 9(4).
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    CALL "TARIFF" USING AMOUNT.
    COMPUTE R = QTY * AMOUNT.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT ORDERS ASSIGN TO "orders.dat".
    SELECT BILLS ASSIGN TO "bills.dat".
I-O-CONTROL.
    SAME AREA FOR ORDERS BILLS.
DATA DIVISION.
FILE SECTION.
FD ORDERS.
01 ORDER-FEE PIC 9(4).
FD BILLS.
01 BILL-FEE PIC 9(4).
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 Z PIC 9(6).
PROCEDURE DIVISION.
    CALL "TARIFF" USING ORDER-FEE.
    COMPUTE Z = BILL-FEE + PRICE (QTY).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING AMOUNT.
    MOVE 100 TO AMOUNT.
    GOBACK.
END PROGRAM TARIFF.
```

It is refused now, where an earlier Cobaltite showed `000400`:

```text
not supported yet: the function PRICE can change the operand BILL-FEE beside it; MOVE its result to an item in a statement before, and use the item
```

With these two statements for the `COMPUTE` it shows `000400`:

```cobol
    MOVE PRICE (QTY) TO Z.
    COMPUTE Z = BILL-FEE + Z.
```

With Micro Focus and `TRUNC"ACU"` (set by `DIALECT"ACU"` too), a `MOVE` to a `COMP-5` item of an `EXTERNAL` record and to another item of the same record is refused before the run, also where the two names describe the record again in a contained program. The same program with one description was refused before too:

```cobol
$SET TRUNC"ACU"
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 PAD PIC X.
01 COUNTS EXTERNAL GLOBAL.
   05 K PIC 9(4) COMP-5.
   05 FILLER PIC X(2).
PROCEDURE DIVISION.
    MOVE 1 TO K.
    CALL "INNER".
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 COUNTS EXTERNAL.
   05 FILLER PIC X(2).
   05 N PIC 9(2).
PROCEDURE DIVISION.
    MOVE 1234 TO K N.
    DISPLAY N K.
    GOBACK.
END PROGRAM INNER.
END PROGRAM MAIN.
```

```text
not supported: moving to K and to what is in the same record, as with TRUNC"ACU" it gets its number after them
```

Write two statements, the `COMP-5` item in a `MOVE` of its own, and it shows `0501234`:

```cobol
    MOVE 1234 TO K.
    MOVE 5 TO N.
```

## AFTER with an expression in FROM in Java

**In Java the item of `AFTER` takes the step of its own `BY`, also where its `FROM` is an expression with an operator.** An earlier Cobaltite set the item to a value of `FROM` again instead, so the loop never ended, unless its statements left it or changed the items of `FROM`.

- Affected: Java with every dialect, `WITH TEST BEFORE` and `AFTER`, whatever the `BY`.
- Not affected: a literal, an item, an element of a table or a function alone in `FROM`; the item of `VARYING` itself; `run` and compiled programs.

With 1 in `M` and `O`, and a paragraph `P` which shows `I`, `J` and `K`:

```cobol
PERFORM P VARYING I FROM M + 1 BY O + 1 UNTIL I > 4
AFTER J FROM M + O BY O + 1 UNTIL J > 3
AFTER K FROM J + 1 BY O + 2 UNTIL K > 6
```

```text
223 226 423 426
```

Java showed `223` again and again. By the page, the item of `AFTER` gets the value of `FROM` and is then augmented by `BY` until its condition is true (HRLHLHPDFB01).

## Spaces at the end of a file name in Java

**`ASSIGN TO "o.dat "` opens `o.dat` in Java, as with `run` and compiled programs: spaces and `X"00"` at the end of the name do not count.** An earlier Java translation took them as a part of the name, but for Hitachi.

Affected are translated programs of every dialect but `HITACHI` and `HITACHI64` with such a literal in `ASSIGN` or `VALUE OF FILE-ID`. For Hitachi nothing changes: the name ends [at the first space or `X'00'`](hitachi.md), in Java too, and a name of only spaces stops with `its name is empty`. A name in a data item had no such difference.

| Literal | An earlier Cobaltite | Now |
| --- | --- | --- |
| `"o.dat "` | The file `o.dat ` with a space | `o.dat` |
| `"o.dat" & X"00"`; Micro Focus: `Z"o.dat"` | Status 30 at `OPEN` | `o.dat` |
| Micro Focus: `"stdout "` | A file of that name | The standard output |
| `"myf "` with the variable `DD_myf` | The file `myf ` | The file which the variable names |
| Only spaces | A file whose name is spaces; status 35 at `OPEN INPUT` if there was none | Micro Focus, IBM and ISO 1985: the run stops with `its name is only spaces`; GnuCOBOL: status 31 |

The files which the older translation wrote still have the space in their names. After you translate again, `OPEN INPUT` gives status 35, or opens another file `o.dat` which is there. Rename them once:

```sh
mv -n 'o.dat ' o.dat
```

`-n` keeps an `o.dat` which is there. If `o.dat ` is still in the folder afterwards, there are two files: look which one has the data your programs need, and move the other one away first.

Two programs with one EXTERNAL file have to write its name alike: `"o.dat"` in one and `"o.dat "` in the other are refused.

## A file which EXEC SQL INCLUDE copies in

**The text of a file which `EXEC SQL INCLUDE`, `-INC` or `++INCLUDE` copies in has the place of its own statement, also when the same file is copied in twice** ("Each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement", Pro\*COBOL Programmer's Guide 26, p. 54). This program takes in two files twice:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHOICES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X VALUE "A".
       01 V PIC X VALUE "B".
       PROCEDURE DIVISION.
           EXEC SQL INCLUDE LINE1 END-EXEC.
           EXEC SQL INCLUDE LINE1 END-EXEC.
           EVALUATE W
           EXEC SQL INCLUDE ISA END-EXEC
               DISPLAY "W IS A"
           END-EVALUATE
           EVALUATE V
           EXEC SQL INCLUDE ISA END-EXEC
               DISPLAY "V IS A"
           END-EVALUATE
           EXEC SQL INCLUDE LAST1 END-EXEC.
           STOP RUN.
```

`LINE1.cpy`:

```cobol
           DISPLAY "-----".
```

`ISA.cpy`:

```cobol
               WHEN "A"
```

`LAST1.cpy`:

```cobol
           CALL "NOWHERE".
```

`cobaltite.toml`:

```toml
[project]
name = "twice"
sources = ["."]
[source]
format = "fixed"
dialect = "mf"
sql = "oracle"
[copybooks]
paths = ["."]
```

Translate it to Java and start it:

```sh
cobaltite java --project . --classes -o out CHOICES.cbl
java -cp out Choices
```

It shows this, as with `run`, and stops at the `CALL`, as there is no program `NOWHERE`:

```text
-----
-----
W IS A
```

- An earlier Java translation of `LINE1` was refused with `two statements at the same place of the source`. Without `LINE1` the program was translated and showed `V IS A` too, as the second `WHEN` asked for `W`. Translate such programs again.
- `cobaltite run --json --project . CHOICES.cbl` tells of the `CALL` with this `copy`, which was empty before:

```json
[{"file": "CHOICES.cbl", "line": 18, "column": 12}]
```

- `run --coverage` has the same `copy`. A file which an earlier version wrote for such a program keeps its counts, and the new ones stand beside them ([the file of coverage](../execution/coverage.md#the-file)).
- The graph: run `analyze` as before. An upper layer (`--base`) has every unit again after a change of version, so the new `copy` is in it. Only a program listed in `kept`, whose source cannot be read now, still has the `copy` of the base layer: correct its source and run `analyze` again ([units](../ai/graph-export/units.md#units-keys-and-the-manifest)).
- A statement which `REPLACE` writes as a whole, and which stands twice in one text, is still refused in Java. Write the statement itself there, or `COPY` it.
- **A `WHEN` which `REPLACE` writes as a whole in two `EVALUATE` still takes the wrong branch in Java**, without a message. Write the `WHEN` itself there.

## Undefined bytes after SORT, CANCEL, INITIALIZE and other statements

**A statement makes only those bytes defined which it stores.** Bytes which a shorter record or an `ACCEPT` left undefined stay so until something is put there, and their use stops the run. An earlier Cobaltite took all bytes of the program as given after some statements, and went on with what was in them.

Who is affected:

- dialects of the IBM mainframe: a program which reads a record shorter than others of its file (Language Reference of Enterprise COBOL 6.4, p. 429);
- Micro Focus: `ACCEPT ... FROM ENVIRONMENT` where the variable is not there (HRLHLHPDF801), and shorter records with `HOSTFD` (HRLHLHPDFB02);
- in Java also Pro\*COBOL with `UNSAFE_NULL=YES` and `HOSTFD`, after a NULL.

| Statement between the `READ` or `ACCEPT` and the use | An earlier Cobaltite | Now |
| --- | --- | --- |
| **`SORT`, `MERGE`, `RETURN AT END`, `SORT` of a table, `ALLOCATE` and `FREE`, `CANCEL`, `XML PARSE`, `INITIATE` to `TERMINATE` of a report, `PERFORM` of a section with parameters** | Went on with what was in the bytes | Stops at the use |
| `INITIALIZE` of a group with `FILLER`, an index data item or a pointer, or with `REPLACING`; then a use of what it left as it was, or of the whole group, also `WRITE` of it | Went on without a word | Goes on, with a warning: `INITIALIZE` leaves these items, and with `REPLACING` those of the other categories, as they were (p. 351; HRLHLHPDF90B). In Micro Focus from 3.0 on (`FASTINIT` is the default), a table gets the `FILLER` items of its first element in the other elements: when the first `FILLER` is undefined all are, and the use of the group is told once as above (with `HOSTFD`, it stops at that use with UFI040 or UFI041, as when a record of a file left them); when the first has a value the other elements get it and nothing is told (HRLHLHPDF90B); with `NOFASTINIT` each element keeps its own. An `INITIALIZE` which fills nothing, as `REPLACING NUMERIC` for a group without a number, does nothing: the use stops the run, as before. With `HOSTFD`, a record which nothing has filled since the `OPEN` or `READ` stops the run, as before |
| **`DISPLAY` of such bytes on the screen, as `DISPLAY G AT 0101`; `DISPLAY`, `ACCEPT` or `CALL` for the screen with such an item as subscript, position or length, as `DISPLAY E(GN) AT 0101`** | Showed them, or took the element which the bytes happened to give | Stops at the statement |
| New memory of `CBL_ALLOC_MEM` as such a subscript | Stopped with `a subscript of E is 0, and has to be from 1 to 3` | Stops with `K is used, but what is in it is not known` |
| **Micro Focus from Net Express 4.0 and Server Express 4.0 SP1 to 6.0, as `MF:VC-2.3-U2`: `INITIALIZE` of a group with `OCCURS DEPENDING ON`, and then a use of an occurrence behind the count of that moment** | Went on | Stops at the use: with these versions `INITIALIZE` [sets the occurrences up to the count](initialize-depending.md) and no others (HRLHLHPDF40F). Set the count to its maximum before the `INITIALIZE`, and back after it; a `MOVE` to the group does not help, as it ends at the count too. `MF` without a version, and from 7.0 on, sets all |
| **`ACCEPT` of such bytes at a position, as `ACCEPT G AT 0101`, where nothing is typed** | Took them as given | Stops at the next use: the `ACCEPT` stored nothing |
| **Java: a NULL with `UNSAFE_NULL=YES`, then `CANCEL`, `SORT`, `FREE`, or `INITIALIZE ... REPLACING` of its record** | Showed what was in the host variable | Stops at the use, as `run` |
| **Java, Micro Focus with `HOSTFD`: the rest of a shorter record as an argument of a `PERFORM` of a section** | The section showed the bytes | Stops at the `PERFORM`, as `run` |
| `MOVE` of such bytes in a program with `CANCEL`, `SORT`, `FREE` or `DISPLAY` on the screen, without `CALL` | Stopped at the `MOVE` | Goes on, and stops where the copy is used. With `STRING`, `UNSTRING`, `INSPECT`, `XML` or `JSON` statements, a report, `ACCEPT` on the screen or a section with parameters it stops at the `MOVE` as before |
| Micro Focus: `LOCAL-STORAGE` which `ACCEPT` left undefined, in the next `CALL`; memory which was freed and is allocated again with `INITIALIZED` | Stopped | Goes on: it has its `VALUE`, or spaces |

This program, with `cobaltite run --dialect IBM AFTERWD.cbl`, showed `READ AB|` and then `ALL  AB          |`. Now it shows the first line and stops at the last `DISPLAY` with `R is used, but READ left it undefined`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AFTERWD.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 2 TO 12 DEPENDING ON LEN.
       01 R.
          05 A PIC X(4).
          05 FILLER PIC X(4).
          05 B PIC X(4).
       WORKING-STORAGE SECTION.
       01 LEN PIC 99.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'AB' TO R
           MOVE 2 TO LEN
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           CANCEL 'OTHER'
           DISPLAY 'READ ' R(1:LEN) '|'
           DISPLAY 'ALL  ' R '|'
           GOBACK.
```

**What to do**, any of these:

- Use only what the record has, as the first `DISPLAY` does with `R(1:LEN)`.
- Give the rest a value **after** the `READ`; before it that does not help, as the `READ` makes the rest undefined again:

```cobol
           IF LEN < 12 MOVE SPACES TO R(LEN + 1:) END-IF
```

With `INITIALIZE R` before the last `DISPLAY` the program goes on and shows `ALL              |`. `INITIALIZE` puts nothing into the `FILLER`, so the use of `R` is told:

```text
warning: R is used, with bytes which INITIALIZE of R left as they were, without a value, as those of FILLER, of an index data item or a pointer, or of an item which REPLACING does not name: READ of a shorter record or ACCEPT ... FROM ENVIRONMENT without the variable left these bytes undefined (docs/using/other-results.md)
```

The line has how often such bytes were used, until a statement stores something there. The warning of an accepted `UFI041` counts the same way. With `MOVE SPACES TO R` before the `INITIALIZE` nothing is told.

This program of Micro Focus, with `cobaltite run --dialect MF --format FREE NOVAR.cbl`, showed the 4 bytes of `g`. Now it stops at the `DISPLAY` with `G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined`:

```cobol
identification division.
program-id. NOVAR.
data division.
working-storage section.
01 vn pic x(8) value "NOPE_X".
01 g pic x(4).
procedure division.
accept g from environment vn
cancel "OTHER"
display g
goback.
```

**What to do:** give `g` a value where the variable is not there. With this `ACCEPT` it shows `none`:

```cobol
accept g from environment vn
  on exception move "none" to g
end-accept
```

**Not yet so:** `ACCEPT G AT 0101` shows the undefined bytes in its field before something is typed. A `CALL` in a program with a `GLOBAL` file, or with a record which has `OCCURS DEPENDING ON`, asks for the whole record.
## A constant in the RECORD clause

**`RECORD CONTAINS KK` with `78 KK VALUE 4` means `RECORD CONTAINS 4`: "Its effect is as if the literal in the VALUE clause of its data description had been written instead" (HRLHLHCLANU014F005).** An earlier Cobaltite ignored the constant, without a message. The file then had records of several lengths, with a header for the file and one for each record.

Affected are programs with a constant (level 78, `CONSTANT`, or the directive `CONSTANT`) behind `RECORD CONTAINS` or `RECORD VARYING`, with `run`, compiled and in Java:

| In the program | An earlier Cobaltite | Now |
| --- | --- | --- |
| Micro Focus, IBM, ISO 1985: `RECORD CONTAINS KK` | Headers in the file | The records alone, one after the other |
| GnuCOBOL: `RECORD CONTAINS KK`, more than the longest record; `RECORD VARYING TO 10`, also with a number | The records alone | Each record with its length before it, as with cobc 3.2 |
| `RECORD VARYING FROM 2 TO KK DEPENDING ON N`, one record of 4 characters, 3 in `N` | Status 44, not written | Status 00, written |
| All but GnuCOBOL: `KK` is less than the longest record, also in `RECORD VARYING TO KK` | Ran | Refused: `the records of F have from 4 to 4 bytes` |
| GnuCOBOL: `RECORD CONTAINS KK TO KK`, or a range whose first number is not the smaller one | Ran | Refused with the same words; cobc 3.2 refuses it too. Write `RECORD CONTAINS KK` |
| Indexed: `RECORD VARYING FROM K2`, and the key is not within the first `K2` characters; with GnuCOBOL also `RECORD CONTAINS K2 TO 4` | Ran | Refused: `RK is not in all records of F`. Give the length up to the end of the key |
| Micro Focus with `HOSTCONTZERO`: `KK` is 0 | Ran | Refused, as `RECORD CONTAINS 0`. Give the length |
| `SD` with `RECORD CONTAINS KK`, more than the record of the file after `GIVING` | Ran | Refused, as with a number: `the records of SF are longer than those of G`. Leave the clause out, or give the length of the record |
| IBM: `78 KK VALUE 2 * 2`; IBM and ISO 1985: `78 KK VALUE H"04"` | Ran, with headers | Refused: write the number |

**A file which the product of the vendor wrote, or another program, or Cobaltite with a number in the clause, is right as it is: do not convert it.** The new version reads such a file rightly, where an earlier one did not. To be converted are only files which an earlier Cobaltite wrote with a program that has a constant after `RECORD CONTAINS` or `RECORD VARYING`; with GnuCOBOL also those of `RECORD VARYING TO` a number.

The first bytes tell which it is, `od -A d -t x1 -N 8 data.dat`. For records of 4 characters:

| Dialect | Written by an earlier Cobaltite | Right for `RECORD CONTAINS KK` |
| --- | --- | --- |
| Micro Focus | Begins with `30 7e 00 00`, a header of 128 bytes | Begins with the first record; the size is a multiple of the length |
| IBM | `00 08 00 00` before the first record: its length and 4 more | The same |
| ISO 1985 | `00 04 00 00` before the first record: its length | The same |
| GnuCOBOL, `KK` more than the record | Begins with the first record | `00 04 00 00` before the first record |

**Convert these files before the first run of the new version.** A program which opens one without it can spoil it, and mostly no status tells it:

| Old file | What happens without converting |
| --- | --- |
| Micro Focus, IBM and ISO 1985: sequential, `RECORD CONTAINS KK` | `INPUT` and `SORT` read the headers as data. `REWRITE` writes over them. **`OPEN EXTEND` gives status 00 and adds records without headers: after that no program reads the file rightly** |
| The same, indexed | Micro Focus: status 39. IBM and ISO 1985: wrong records with status 00, and `WRITE` spoils the file |
| GnuCOBOL: `RECORD CONTAINS KK` or `RECORD VARYING TO KK`, more than the records have, and all records have one length | Status 39, the file stays as it is |
| Micro Focus: `RECORD VARYING FROM 2 TO KK` or `TO KK`, with `KK` more than the longest record | `INPUT` and `I-O` go on. `OPEN EXTEND` gives status 39; an indexed file stops the run at each `OPEN`, `INPUT` too |

Nothing is to be done for relative files, for files with `RECORD VARYING` of IBM and ISO 1985, and for GnuCOBOL files with records of several lengths.

1. Compile and translate all programs which use the file with the new version. An old and a new one cannot share it.
2. Move the old file away and keep it: `mv -n data.dat old.dat`. If `data.dat` is still there afterwards, there was an `old.dat` already.
3. Set in this program your dialect in `DIALECT`, the length of your longest record in `LONGEST`, and the number of your clause in `REC-LEN`. Compile it with the options of your programs, and run it once. It reads `old.dat` to its end before it writes anything, and makes `new.dat`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RENEW.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RAW-FILE ASSIGN TO "old.dat" FILE STATUS RAW-STATUS.
           SELECT OLD-FILE ASSIGN TO "old.dat" FILE STATUS OLD-STATUS.
           SELECT NEW-FILE ASSIGN TO "new.dat" FILE STATUS NEW-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD RAW-FILE RECORD CONTAINS 1.
       01 RAW-BYTE PIC X.
      * The length of your longest record, and that of the clause.
       78 LONGEST VALUE 4.
       78 REC-LEN VALUE 4.
       FD OLD-FILE RECORD VARYING DEPENDING ON OLD-LENGTH.
       01 OLD-RECORD PIC X(LONGEST).
       FD NEW-FILE RECORD CONTAINS REC-LEN.
       01 NEW-RECORD PIC X(LONGEST).
       WORKING-STORAGE SECTION.
      * The dialect: MF, IBM, ISO or GC. Without it nothing is done.
       01 DIALECT PIC X(3) VALUE SPACES.
       01 RAW-STATUS PIC XX VALUE SPACES.
       01 OLD-STATUS PIC XX VALUE SPACES.
       01 NEW-STATUS PIC XX VALUE SPACES.
       01 OLD-LENGTH PIC 9(5) VALUE 0.
       01 IS-SUCH-A-FILE PIC X VALUE "Y".
       01 HAS-LENGTHS PIC X VALUE "Y".
       01 IS-INDEXED PIC X VALUE "N".
       01 FILE-SIZE PIC 9(15) VALUE 0.
       01 BYTES-READ PIC 9(15) VALUE 0.
       01 RECORDS-READ PIC 9(8) VALUE 0.
       01 RECORDS-MADE PIC 9(8) VALUE 0.
       01 RECORDS-THERE PIC 9(8) VALUE 0.
       01 WHOLE-PARTS PIC 9(15) VALUE 0.
       01 ODD-BYTES PIC 9(5) VALUE 0.
       01 BLOCK-SIZE PIC 9(8) VALUE 0.
       01 DATA-LEFT PIC 9(8) VALUE 0.
       01 PLACE PIC 9 VALUE 0.
       01 PREFIX PIC X(4) VALUE SPACES.
       01 FIRST-BYTES PIC X(4) VALUE SPACES.
       01 NUMBER-BYTES PIC X(4).
       01 PREFIX-NUMBER REDEFINES NUMBER-BYTES PIC 9(8) COMP.
       PROCEDURE DIVISION.
       MAIN-PART.
           IF DIALECT NOT = "MF" AND DIALECT NOT = "IBM"
                 AND DIALECT NOT = "ISO" AND DIALECT NOT = "GC"
              DISPLAY "set DIALECT to MF, IBM, ISO or GC, "
                 "nothing is done"
              PERFORM GIVE-UP
           END-IF
           OPEN INPUT NEW-FILE
           IF NEW-STATUS NOT = "35"
              DISPLAY "new.dat is there already, nothing is done"
              PERFORM GIVE-UP
           END-IF
           PERFORM LOOK-AT-BYTES
           PERFORM LOOK-AT-RECORDS
           PERFORM MAKE-NEW-FILE
           DISPLAY "new.dat is complete, records: " RECORDS-MADE
           STOP RUN.
      * Each byte: how many there are, and the lengths before records.
       LOOK-AT-BYTES.
           OPEN INPUT RAW-FILE
           PERFORM UNTIL RAW-STATUS (1:1) NOT = "0"
              READ RAW-FILE
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-BYTE
              END-READ
           END-PERFORM
           IF DIALECT = "MF" AND RAW-STATUS = "39"
      * An indexed file: it is looked at in LOOK-AT-RECORDS.
              MOVE "Y" TO IS-INDEXED
           ELSE
              IF RAW-STATUS NOT = "10"
                 DISPLAY "old.dat: status " RAW-STATUS
                    ", nothing is done"
                 PERFORM GIVE-UP
              END-IF
              CLOSE RAW-FILE
           END-IF
           IF DATA-LEFT > 0 OR PLACE > 0 OR FILE-SIZE = 0
              MOVE "N" TO HAS-LENGTHS
           END-IF
           DIVIDE FILE-SIZE BY LONGEST GIVING WHOLE-PARTS
              REMAINDER ODD-BYTES
           EVALUATE DIALECT
              WHEN "MF"
                 IF FIRST-BYTES NOT = X"307E0000"
                       AND FIRST-BYTES NOT = X"3000007C"
                       AND IS-INDEXED = "N"
                    MOVE "N" TO IS-SUCH-A-FILE
                 END-IF
              WHEN "GC"
                 IF HAS-LENGTHS = "Y" OR ODD-BYTES > 0
                       OR FIRST-BYTES = X"307E0000"
                       OR FIRST-BYTES = X"3000007C"
                    MOVE "N" TO IS-SUCH-A-FILE
                 END-IF
              WHEN OTHER
                 MOVE HAS-LENGTHS TO IS-SUCH-A-FILE
           END-EVALUATE
           PERFORM REFUSE-OTHER-FILES.
       LOOK-AT-BYTE.
           ADD 1 TO FILE-SIZE
           IF FILE-SIZE < 5
              MOVE RAW-BYTE TO FIRST-BYTES (FILE-SIZE:1)
           END-IF
           IF HAS-LENGTHS = "Y" AND DIALECT NOT = "MF"
              IF DATA-LEFT > 0
                 SUBTRACT 1 FROM DATA-LEFT
              ELSE
                 ADD 1 TO PLACE
                 MOVE RAW-BYTE TO PREFIX (PLACE:1)
                 IF PLACE = 4
                    PERFORM LOOK-AT-PREFIX
                 END-IF
              END-IF
           END-IF.
       LOOK-AT-PREFIX.
           MOVE 0 TO PLACE
           MOVE LOW-VALUES TO NUMBER-BYTES
           MOVE PREFIX (1:2) TO NUMBER-BYTES (3:2)
           MOVE PREFIX-NUMBER TO DATA-LEFT
           IF DIALECT = "IBM" AND DATA-LEFT > 3
              SUBTRACT 4 FROM DATA-LEFT
           END-IF
           IF PREFIX (3:2) NOT = LOW-VALUES OR DATA-LEFT = 0
                 OR DATA-LEFT > LONGEST
              MOVE "N" TO HAS-LENGTHS
           END-IF.
      * Each record, to the end, before anything is written.
       LOOK-AT-RECORDS.
           IF DIALECT = "MF"
              MOVE 128 TO BYTES-READ
           END-IF
           OPEN INPUT OLD-FILE
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-RECORD
              END-READ
           END-PERFORM
           IF OLD-STATUS NOT = "10"
              DISPLAY "old.dat: status " OLD-STATUS
                 " behind record " RECORDS-READ ", nothing is done"
              PERFORM GIVE-UP
           END-IF
           CLOSE OLD-FILE
           IF BYTES-READ NOT = FILE-SIZE AND IS-INDEXED = "N"
              MOVE "N" TO IS-SUCH-A-FILE
           END-IF
           PERFORM REFUSE-OTHER-FILES
           IF RECORDS-READ = 0
              DISPLAY "old.dat has no record, nothing is done"
              PERFORM GIVE-UP
           END-IF.
       LOOK-AT-RECORD.
           ADD 1 TO RECORDS-READ
           IF OLD-LENGTH = 0 OR OLD-LENGTH > LONGEST
              MOVE "N" TO IS-SUCH-A-FILE
           END-IF
           EVALUATE DIALECT
              WHEN "MF"
                 ADD 2 OLD-LENGTH GIVING BLOCK-SIZE
                 IF LONGEST > 4094
                    ADD 2 TO BLOCK-SIZE
                 END-IF
                 DIVIDE BLOCK-SIZE BY 4 GIVING WHOLE-PARTS
                    REMAINDER ODD-BYTES
                 IF ODD-BYTES > 0
                    COMPUTE BLOCK-SIZE = BLOCK-SIZE + 4 - ODD-BYTES
                 END-IF
                 IF BLOCK-SIZE < 8
                    MOVE 8 TO BLOCK-SIZE
                 END-IF
              WHEN "GC"
                 MOVE OLD-LENGTH TO BLOCK-SIZE
              WHEN OTHER
                 ADD 4 OLD-LENGTH GIVING BLOCK-SIZE
           END-EVALUATE
           ADD BLOCK-SIZE TO BYTES-READ.
       REFUSE-OTHER-FILES.
           IF IS-SUCH-A-FILE = "N"
              DISPLAY "old.dat is not such a file, "
                 "nothing is done"
              PERFORM GIVE-UP
           END-IF.
       MAKE-NEW-FILE.
           OPEN INPUT OLD-FILE
           OPEN OUTPUT NEW-FILE
           PERFORM CHECK-NEW-STATUS
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END
                    MOVE OLD-RECORD (1:OLD-LENGTH) TO NEW-RECORD
                    WRITE NEW-RECORD
                    PERFORM CHECK-NEW-STATUS
                    ADD 1 TO RECORDS-MADE
              END-READ
           END-PERFORM
           CLOSE OLD-FILE
           CLOSE NEW-FILE
           PERFORM CHECK-NEW-STATUS
      * What is there now is read and counted.
           OPEN INPUT NEW-FILE
           PERFORM UNTIL NEW-STATUS (1:1) NOT = "0"
              READ NEW-FILE NEXT
                 AT END CONTINUE
                 NOT AT END ADD 1 TO RECORDS-THERE
              END-READ
           END-PERFORM
           IF NEW-STATUS NOT = "10" OR RECORDS-MADE NOT = RECORDS-READ
                 OR RECORDS-THERE NOT = RECORDS-READ
              PERFORM NOT-COMPLETE
           END-IF
           CLOSE NEW-FILE.
       CHECK-NEW-STATUS.
           IF NEW-STATUS (1:1) NOT = "0"
              PERFORM NOT-COMPLETE
           END-IF.
       NOT-COMPLETE.
           DISPLAY "new.dat: status " NEW-STATUS
              ", not complete, delete it"
           PERFORM GIVE-UP.
       GIVE-UP.
           MOVE 1 TO RETURN-CODE
           STOP RUN.
```

4. Only when it shows `new.dat is complete, records: ` and the right number, give the new file its name: `mv -n new.dat data.dat`. In every other case it ends with the exit status 1 and says what it met; `old.dat` is never changed. Keep `old.dat` until your programs have used the new file.

| It shows | What to do |
| --- | --- |
| `set DIALECT to MF, IBM, ISO or GC, nothing is done` | Set it. It has to be the dialect with which the program is compiled |
| `new.dat is there already, nothing is done` | Look at `new.dat` of an earlier run, and delete it if it is not needed |
| `old.dat: status 35, nothing is done`, or `37` | The file is not there, or may not be read |
| `old.dat is not such a file, nothing is done` | The file is right already, is of another dialect, is empty, has a longer record than `LONGEST`, or is damaged. Compare its first bytes with the table |
| `old.dat: status 30 behind record 00000003, nothing is done`, or another status | It cannot be read to its end: it was cut off, or a program of the new version added records with `OPEN EXTEND`. Take a copy from before that. With `39 behind record 00000000` it is as in the line above, or it is an indexed file and the `SELECT` entries do not say so. `9)` is 9/041: the indexed file is damaged |
| `old.dat has no record, nothing is done` | Delete it, and let your programs make a new one |
| `new.dat: status 34, not complete, delete it`, or another status | It could not be written, as the disk is full or the folder may not be written (`37`), or a record is shorter than all which are described (`44`). Delete `new.dat`, correct the cause and run it again |

- Two records `ABCD` and `EFGH` with headers become the 8 bytes `ABCDEFGH`. A short record gets spaces up to the length of `NEW-RECORD`.
- It cannot tell who wrote a file: one which a program with `RECORD VARYING` wrote rightly has the same headers. And a GnuCOBOL file of the old kind has nothing which tells its length: with half of it in `LONGEST` each record becomes two. Compare the number of the records.
- For an indexed file, write `ORGANIZATION INDEXED ACCESS DYNAMIC` and all keys of your programs in the `SELECT` entries of `OLD-FILE` and `NEW-FILE`.
- If your programs have `RECORD VARYING FROM 2 TO KK` or `TO KK`, write that clause for `NEW-FILE`, with `DEPENDING ON OLD-LENGTH` behind it. The records keep their lengths then. With `TO KK` describe your shortest record for `NEW-FILE` too, as `01 NEW-SHORT PIC X(2).` behind `NEW-RECORD`: the clause has no least length, so a shorter record is not written.

**What is no integer is refused before the run.** It was ignored too:

| Behind `RECORD CONTAINS` | What to write |
| --- | --- |
| `LENGTH OF W` | The number, or with Micro Focus a constant behind `W` and before the `FD`: `78 W-LENGTH VALUE LENGTH OF W.`, then `RECORD CONTAINS W-LENGTH` |
| A data item | The number or a constant |
| A constant with the value `"4"`, `4.0`, `X"04"` or `-4`, or `$SET CONSTANT KK"4"` | `VALUE 4`, or `$SET CONSTANT KK(4)` |
| `-4` | The number of characters |

Micro Focus shows this for the first one; the other dialects say `needs an integer` and `write the number`:

```text
the RECORD clause of F needs an integer or a constant-name with an integer for its value (HRLHLHNOTN, HRLHLHCLANU014F005), and LENGTH OF W is neither: write the number, or the name of a constant of level 78 with this for its VALUE, described behind the item and before this entry
```

**`RECORD VARYING TO 4` runs with a number too.** It was refused where the shortest record is shorter than 4. A report whose file has `RECORD VARYING FROM 2` is no longer refused as having too short records.

<a id="local-storage-without-a-value"></a>
## LOCAL-STORAGE without a value

**An item of the `LOCAL-STORAGE SECTION` without a `VALUE` is undefined each time the program is called, until a statement stores something there (HRLHLHCPRO01U052, HRLHLHPDF306).** A program of Micro Focus which uses such bytes goes on, with the output and the exit status it had, and `run` and a compiled program tell it at the end of the messages.

Who is affected: each program of Micro Focus with this section, compiled or with `run`, which uses an item, or a group with one byte, which has no value yet. For example a counter which is only added to, a switch which is tested before it is set, or a print line with a `FILLER`. Java does not tell it yet. Functions of the user and methods are not looked at.

This program shows `[     TOTAL]` and `+08225`, with `cobaltite run --dialect MF TOTALS.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 LINE-OUT.
          05 FILLER PIC X(5).
          05 TEXT-OUT PIC X(5).
       01 COUNTER PIC S9(4) COMP-5.
       PROCEDURE DIVISION.
           MOVE "TOTAL" TO TEXT-OUT
           DISPLAY "[" LINE-OUT "]"
           ADD 1 TO COUNTER
           DISPLAY COUNTER
           GOBACK.
```

It tells this for `LINE-OUT`, whose `FILLER` nothing sets, and for `COUNTER`:

`warning: COUNTER is used, with bytes of the LOCAL-STORAGE SECTION which have no value: no VALUE clause gives them one, and no statement has stored one since the program was called, so they are undefined (HRLHLHCPRO01U052, HRLHLHPDF306; docs/using/other-results.md) (reached 1 times)`

What to do, any of these:

- Give the item a `VALUE`: `05 FILLER PIC X(5) VALUE SPACES.` and `01 COUNTER PIC S9(4) COMP-5 VALUE 0.` The program then shows `+00001` and tells nothing.
- Store into it first. `INITIALIZE LINE-OUT` leaves the `FILLER` as it was, so the group is still told; `INITIALIZE LINE-OUT WITH FILLER` and `MOVE SPACES TO LINE-OUT` fill it. `INITIALIZE COUNTER` or `MOVE 0 TO COUNTER` gives the counter a value.

What else to know:

- The directive `DEFAULTBYTE` does not apply to the section by its page. The bytes which Cobaltite has there are still those it fills: spaces (X"20") in Micro Focus with its ASCII encoding, null for object references, the byte of `DEFAULTBYTE` with the directive; no program can count on them.
- The warning is told once for the same bytes in each call of the program, and `(reached N times)` at its end says how often. A part of an item and the whole are told separately.
- `STRING ... INTO` an item without a value tells nothing at the statement: it defines the characters it writes, and the rest of the item is told when it is used. `UNSTRING` into it fills it wholly and tells nothing.
- Passing the item `BY REFERENCE` is no use, and after that nothing is told of it. A program which reads its parameter is not told either. `BY CONTENT` and `BY VALUE` are uses.
- Not looked at: a `GLOBAL` record, and one whose address the program takes. An `EXTERNAL` item cannot be in the section (HRLHLHPDF402).
- A zoned (`DISPLAY`) or packed (`COMP-3`) number in a calculation stops the run with error 163, as before.
- Compiled programs with the section take up to 4 % more instructions, more where a short program is called very often. Items which the first statements of the program set cost nothing.
