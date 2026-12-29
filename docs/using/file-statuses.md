# File statuses of Micro Focus which changed

What to know when a program of Micro Focus gets another file status than with an older version of Cobaltite, or stops at an `OPEN` or a `REWRITE`.

Related: [points no manual settles](../unspecified-behaviour.md#registered-points) · [numbers](numbers.md) · [all docs](../README.md)

**A file which may only be read, a folder which is not there and a part record at the end of a file have the statuses of the manual.** This is so in `run`, compiled programs and Java, for the dialects `MF` and its versions. The other dialects are as before, but for a file system which is mounted read-only.

## Who is affected

| Situation | Older versions | Now |
| --- | --- | --- |
| `OPEN I-O` or `EXTEND` of an indexed or relative file which may only be read, or whose file system is mounted read-only | 00, and the changes were lost at `CLOSE` | 37 (HRLHLPDF613U907) |
| `OPEN OUTPUT` or an `OPEN` which makes the file on a file system which is mounted read-only, and `I-O` or `EXTEND` of a sequential file there | 30 | 37, in every dialect |
| `OPEN OUTPUT`, or `I-O` or `EXTEND` which makes the file, in a folder which is not there | 30 | 9/009 (HRERRHRERR0B) |
| `READ` of a last record which is shorter than the record of the file, all records having one length | 04, and the record was used | 9/018: the `READ` failed, `INTO` moves nothing, the record area is not to be used, as no page tells what it holds, and the next `READ` gives 46 (HRLHLPDF613U908) |
| `REWRITE` of a line of a line sequential file by a shorter one | the program stopped | the program stops with the point UFI009, or status 00 (HRLHLHPDFB05) |
| `OPEN` of a file which it does not make, such as `INPUT`, in a folder which is not there | 35 | the program stops with the point UFI055, or 35 |

- A program without `FILE STATUS` and without a `USE` procedure for the file stops at a status which is no success.
- A test such as `if st = "30"` or `if st = "04"` no longer finds these cases.
- `SORT USING` and `MERGE USING` read their files in the same way.
- `ACCEPT` from a file of `INDD` with `R` reads in the same way too: at a last record which is too short the run ends with `failed with the status 9/018`. Older versions filled the item with spaces.

## Statuses with 9

The first byte is the character `9`, the second one a binary number. `9/009` is `9` and a byte with the value 9, so `DISPLAY` of the status shows no digits. This program shows it:

```cobol
       identification division.
       program-id. opens.
       environment division.
       input-output section.
       file-control.
           select f assign to "reports/today.dat" file status is st.
       data division.
       file section.
       fd f.
       01 r             pic x(4).
       working-storage section.
       01 st.
          03 st-1       pic x.
          03 st-2       pic x.
          03 st-number redefines st-2 pic x comp-x.
       01 shown         pic 999.
       procedure division.
           open output f
           if st-1 = "9"
              move st-number to shown
              display "status 9/" shown
           else
              display "status " st
           end-if
           goback.
```

Without the folder `reports` it shows `status 9/009`.

What to do:

- **9/009**: make the folder before the run.
- **37**: make the file writable. A program which only reads it can open it `INPUT`.
- **9/018**: the length of the file is no multiple of the record length. Look first whether the `FD` describes the records as they are in the file. Text with line ends needs `ORGANIZATION LINE SEQUENTIAL`.

## Where no page tells the result

These two stop the program by default, with a message and before anything is changed. `--unspecified <code>=unguaranteed` accepts one, with a warning:

| Point | Not told | With `unguaranteed` | Without a change of the settings |
| --- | --- | --- | --- |
| UFI009 | what is left of the longer line after `REWRITE` | spaces up to its end | write the lines to a new file |
| UFI055 | whether the status is 35 or 9/009 | 35 | make the folder, or write `SELECT OPTIONAL`, which gives 05 |

An example for UFI009, with a file `list.txt` which has the line `open item`:

```cobol
       identification division.
       program-id. marks.
       environment division.
       input-output section.
       file-control.
           select f assign to "list.txt" organization line sequential.
       data division.
       file section.
       fd f.
       01 r             pic x(10).
       procedure division.
           open i-o f
           read f
           move "done" to r
           rewrite r
           close f
           display "changed"
           goback.
```

It stops with a message which starts so:

```text
not supported: REWRITE by a shorter one of the line of the file F which was read last (UFI009 
```

With the point accepted it shows `changed`, and the line is `done` with five spaces after it:

```sh
cobaltite run --dialect MF --unspecified UFI009=unguaranteed marks.cbl
```
