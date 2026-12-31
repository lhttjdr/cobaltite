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
3. Set in this program your dialect in `DIALECT`, and your length in the two records, in `LONGEST` and in `REC-LEN`. Compile it with the options of your programs, and run it once. It describes the old file with `RECORD VARYING`, which reads the headers, and the new one as your programs do:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RENEW.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RAW-FILE ASSIGN TO "old.dat" FILE STATUS RAW-STATUS.
           SELECT OLD-FILE ASSIGN TO "old.dat" FILE STATUS OLD-STATUS.
           SELECT NEW-FILE ASSIGN TO "data.dat" FILE STATUS NEW-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD RAW-FILE RECORD CONTAINS 1.
       01 RAW-BYTE PIC X.
       FD OLD-FILE RECORD VARYING DEPENDING ON OLD-LENGTH.
       01 OLD-RECORD PIC X(4).
       78 REC-LEN VALUE 4.
       FD NEW-FILE RECORD CONTAINS REC-LEN.
       01 NEW-RECORD PIC X(4).
       WORKING-STORAGE SECTION.
      * The dialect: MF, IBM, ISO or GC.
       01 DIALECT PIC X(3) VALUE "MF".
      * The length of OLD-RECORD.
       01 LONGEST PIC 9(5) VALUE 4.
       01 RAW-STATUS PIC XX.
       01 OLD-STATUS PIC XX.
       01 NEW-STATUS PIC XX.
       01 OLD-LENGTH PIC 9(5).
       01 HAS-LENGTHS PIC X VALUE "Y".
       01 FILE-SIZE PIC 9(15) VALUE 0.
       01 WHOLE-RECORDS PIC 9(15).
       01 ODD-BYTES PIC 9(5).
       01 DATA-LEFT PIC 9(8) VALUE 0.
       01 PLACE PIC 9 VALUE 0.
       01 PREFIX PIC X(4).
       01 NUMBER-BYTES PIC X(4).
       01 PREFIX-NUMBER REDEFINES NUMBER-BYTES PIC 9(8) COMP.
       PROCEDURE DIVISION.
       MAIN-PART.
           OPEN INPUT NEW-FILE
           IF NEW-STATUS NOT = "35"
              DISPLAY "data.dat is there already, nothing is done"
              STOP RUN
           END-IF
           IF DIALECT NOT = "MF"
              PERFORM LOOK-AT-FILE
           END-IF
           OPEN INPUT OLD-FILE
           IF OLD-STATUS NOT = "00"
              DISPLAY "old.dat: status " OLD-STATUS
                 ", nothing is done"
              STOP RUN
           END-IF
           OPEN OUTPUT NEW-FILE
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END
                    MOVE OLD-RECORD (1:OLD-LENGTH) TO NEW-RECORD
                    WRITE NEW-RECORD
              END-READ
           END-PERFORM
           CLOSE OLD-FILE NEW-FILE
           STOP RUN.
      * Are there lengths before all records? OPEN tells it for MF.
       LOOK-AT-FILE.
           OPEN INPUT RAW-FILE
           IF RAW-STATUS NOT = "00"
              DISPLAY "old.dat: status " RAW-STATUS
                 ", nothing is done"
              STOP RUN
           END-IF
           PERFORM UNTIL RAW-STATUS NOT = "00"
              READ RAW-FILE
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-BYTE
              END-READ
           END-PERFORM
           CLOSE RAW-FILE
           IF DATA-LEFT > 0 OR PLACE > 0 OR FILE-SIZE = 0
              MOVE "N" TO HAS-LENGTHS
           END-IF
           DIVIDE FILE-SIZE BY LONGEST GIVING WHOLE-RECORDS
              REMAINDER ODD-BYTES
           IF DIALECT = "GC" AND HAS-LENGTHS = "N"
                 AND ODD-BYTES = 0 AND FILE-SIZE > 0
              CONTINUE
           ELSE
              IF DIALECT = "GC" OR HAS-LENGTHS = "N"
                 DISPLAY "old.dat is not such a file, "
                    "nothing is done"
                 STOP RUN
              END-IF
           END-IF.
       LOOK-AT-BYTE.
           ADD 1 TO FILE-SIZE
           IF HAS-LENGTHS = "Y"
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
```

- Two records `ABCD` and `EFGH` with headers become the 8 bytes `ABCDEFGH`.
- It looks at the whole of `old.dat` before it writes. For a file which is not of the kind in the table it shows `old.dat is not such a file, nothing is done`, or `old.dat: status 39, nothing is done` with Micro Focus. It cannot tell who wrote a file: one which a program with `RECORD VARYING` wrote rightly has the same headers.
- It does nothing if `data.dat` is there: a new file must not be copied so again.
- A short record gets spaces up to the length of `NEW-RECORD`.
- For an indexed file, write `ORGANIZATION INDEXED ACCESS DYNAMIC` and all keys of your programs in both `SELECT` entries.
- If your programs have `RECORD VARYING FROM 2 TO KK` or `TO KK`, write that clause for `NEW-FILE`, with `DEPENDING ON OLD-LENGTH` behind it. The records keep their lengths then.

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
