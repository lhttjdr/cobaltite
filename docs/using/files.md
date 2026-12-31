# Files of Micro Focus: folders, `WRITE ADVANCING` and `USE`

What to change when a program with a Micro Focus dialect gets another status from `OPEN OUTPUT` than with an older version of Cobaltite, or when its `WRITE ADVANCING` is refused; also for [a report which has `WRITE` with and without `ADVANCING`](#a-report-which-has-write-with-and-without-advancing), [the relative record 0](#write-of-the-relative-record-0-gives-9129), [`OPEN EXTEND` with `NOT OPTIONAL`](#open-extend-makes-a-file-with-not-optional) and [file statements which end the run](#file-statements-which-end-the-run).

Related: [a full disk](input/README.md#a-full-disk-micro-focus) · [compatibility](../dialects/compatibility/execution.md#open-output-and-folders) · [all docs](../README.md)

## `OPEN OUTPUT` gives 9/009 or 9/021

**A program which asks for `"30"` or `"37"` after `OPEN OUTPUT` has to ask for the new status.**

| The name in `OPEN OUTPUT` | older versions | now | bytes of the status |
| --- | --- | --- | --- |
| a file in a folder which is not there | 30 | 9/009 | `X"3909"` |
| a folder | 37 | 9/021 | `X"3915"` |

- Affected: programs with a dialect of Micro Focus and `OPEN OUTPUT`, for every organization.
- Affected too: `GIVING` of `SORT` and `MERGE`, which opens its file for output. Without a `USE` procedure the run ends as before, and its message has 9/009 or 9/021 instead of 30 or 37.
- `OPEN I-O` and `EXTEND` which would make the file in a folder which is not there have 9/009 too ([file statuses](file-statuses.md)).
- Not affected: `OPEN INPUT`, the other dialects, and a program which asks only whether the status is `"00"` or begins with `"0"`.
- Without `FILE STATUS` and without a `USE` procedure the run ends as before. The message now has `failed with the status 9/009` or `9/021`.

The second byte is a number, not a character. This program asks for both:

```cobol
       identification division.
       program-id. opens.
       environment division.
       input-output section.
       file-control.
           select f assign to "reports/list.txt"
               organization line sequential file status is file-state.
       data division.
       file section.
       fd f.
       01 r             pic x(20).
       working-storage section.
       01 file-state.
          03 state-1    pic x.
          03 state-2    pic x comp-x.
       procedure division.
       main-paragraph.
           open output f
           evaluate true
               when file-state = "00"
                   display "open"
                   close f
               when state-1 = "9" and state-2 = 9
                   display "the folder is not there"
               when state-1 = "9" and state-2 = 21
                   display "the name is that of a folder"
               when other
                   display "another error"
           end-evaluate
           stop run.
```

It shows `the folder is not there` if there is no folder `reports`.

## `WRITE ADVANCING` of a line sequential file is refused

The message begins so:

```text
not supported: WRITE AFTER ADVANCING for the file F, which is LINE SEQUENTIAL
```

No manual tells which control characters `AFTER ADVANCING`, `BEFORE ADVANCING PAGE` and `BEFORE ADVANCING 0 LINES` write to such a file. Older versions refused every `ADVANCING` of such a file, so only `BEFORE ADVANCING` has changed. With 1 line it is executed, and with the rules of UNIX also with more: it ends the line and leaves the empty lines after it. If the number is an item, the run ends at the `WRITE` when the item is 0.

- With the rules of UNIX, write `BEFORE ADVANCING`, with the empty lines after the line before. This works from Object COBOL 4.1 on:

```cobol
       identification division.
       program-id. lines2.
       environment division.
       input-output section.
       file-control.
           select f assign to "list.txt" organization line sequential.
       data division.
       file section.
       fd f.
       01 r             pic x(20).
       procedure division.
       main-paragraph.
           open output f
           move "Title" to r
           write r before advancing 2 lines
           move "first line" to r
           write r
           close f
           stop run.
```

- Or accept it: `--unspecified UFI042=unguaranteed`. Every record then has the end of its line, `AFTER` has x"0A" for each line before the record, and `PAGE` has x"0C". A program which reads the file finds an empty record for each x"0A" more, and is refused at x"0C", which is a control character.

With the rules of Windows (`platform = "windows"`), 2 or more lines of `BEFORE ADVANCING` are refused too, at the `WRITE` if the number is an item: no manual tells whether an empty line has x"0D0A" or only x"0A".

```text
not supported: WRITE BEFORE ADVANCING 2 LINES for the file F, which is LINE SEQUENTIAL
```

`UFI042=unguaranteed` writes x"0D0A" for each. Or write each empty line as a record of spaces, which is the same on both platforms:

```cobol
           move "Title" to r
           write r
           move spaces to r
           write r
```

With the dialects of COBOL 3.2 and earlier, as `MF:COBOL-3.2`, each `ADVANCING` of such a file is refused, as their manual forbids it. Write an empty line as a record of spaces, without `ADVANCING`. The message:

```text
WRITE with ADVANCING is not possible for F: in COBOL 3.2 and earlier a file which is LINE SEQUENTIAL must not have BEFORE or AFTER
```

## `USE` for `INPUT`, `OUTPUT`, `I-O` or `EXTEND`

These programs run without a setting. If `cobaltite.toml` or the command line still has `URR014` or `URR015`, the command stops:

```text
URR014 is no longer a point, so remove this setting
```

Remove the setting. The result is the same as with `unguaranteed`, except for [an `OPEN` of a file which is open](#open-of-a-file-which-is-open-with-a-use-for-each-mode). The long names of the two points, such as `unspecified.run.declaratives-after-close-mf`, are told in the same way.

## `USE` for the files of `SORT` and `MERGE`

**`SORT` and `MERGE` execute the `USE` procedure which a file of `USING` or `GIVING` needs, by its name or by its mode.** Older versions ended the run at the error and executed no procedure.

This program shows `in.txt: status 35` if there is no `in.txt`, and ends:

```cobol
       identification division.
       program-id. sorts.
       environment division.
       input-output section.
       file-control.
           select in-file assign to "in.txt"
               organization line sequential file status is file-state.
           select out-file assign to "out.txt"
               organization line sequential.
           select sort-file assign to "sort.tmp".
       data division.
       file section.
       fd in-file.
       01 in-rec        pic x(20).
       fd out-file.
       01 out-rec       pic x(20).
       sd sort-file.
       01 sort-rec      pic x(20).
       working-storage section.
       01 file-state    pic xx.
       procedure division.
       declaratives.
       in-errors section.
           use after error procedure on in-file.
       in-errors-1.
           display "in.txt: status " file-state
           stop run.
       end declaratives.
       main-section section.
       main-paragraph.
           sort sort-file on ascending key sort-rec
               using in-file giving out-file
           display "sorted"
           stop run.
```

When the procedure comes back, `SORT` goes on after an `OPEN` or `CLOSE` which failed, with the next file. The file with the error gives no records, or gets none, so **the output can lack records** although the run ends well: a procedure which only shows the status is not enough. `SORT-RETURN` does not tell it either: it is 0 after such a `SORT`. Set an item of your own in the procedure and look at it after the statement.

To end the `SORT`, `MOVE 16 TO SORT-RETURN` in the procedure. It ends at the next record, not at once, and the program goes on after the statement with 16 in `SORT-RETURN`:

| The procedure was for | What `SORT` still does |
| --- | --- |
| a file of `USING`, and another one follows | opens that and reads its first record; no file of `GIVING` is opened |
| the last file of `USING` | opens the first file of `GIVING`, which is empty then |
| a file of `GIVING`, and another one follows | opens that, which is empty then |
| the last file of `GIVING` | no manual tells it, and the run ends: `not supported: the end of SORT or MERGE with 16 in SORT-RETURN, which no RELEASE or RETURN is left for`. `--unspecified UFI060=unguaranteed` accepts it: the statement ends, and 16 stays |

- An `INPUT PROCEDURE` which sets 16 after its last `RELEASE` ends the `SORT` in the same way: the first file of `GIVING` is empty. After the last `RETURN` of an `OUTPUT PROCEDURE` it is as after the last file of `GIVING`.
- `MOVE 0 TO SORT-RETURN` before the next `SORT`: one which begins with 16 is refused.
- The translation to Java refuses `SORT-RETURN`.

After a `WRITE` beyond the boundaries of a file of `GIVING` (24, 34, 9/007) nothing more is written to it, it is closed, and the statement goes on. After every other `READ` or `WRITE` which failed, and after every other error of `MERGE`, no manual tells what follows, and the run ends when the procedure comes back:

```text
not supported: going on with SORT or MERGE after the USE procedure, as opening IN-FILE failed with the status 35
```

- End the run in the procedure, as above, or open the file before the `SORT` to see whether it is there.
- Or accept it: `--unspecified UFI043=unguaranteed`. The file with the error is left, and the statement goes on with the records it has. The output can then lack records.

## `OPEN` of a file which is open, with a `USE` for each mode

An `OPEN` in another mode than the one in which the file is open gives 41. If only one `USE` procedure is for the two modes, it is executed. If the program has one for each of them, no manual tells which one runs, and the run ends there. Older versions executed the one for the mode in which the file is open, and none for the new mode:

```text
not supported: OPEN OUTPUT of the file F, which is open INPUT, where there is a USE procedure for each of the two modes
```

- Close the file before it is opened again, or write one `USE` procedure for the file by its name.
- Or accept it: `--unspecified UFI044=unguaranteed`. The procedure for the mode in which the file is open is executed.

## `RELATIVE KEY` without a value in a compiled program

In sequential access only `READ` and `WRITE` set the `RELATIVE KEY` item, and its value before is not used. Compiled programs of older versions read it, and a `WRITE` ended the run with the error 163 if the item had no `VALUE`. Such a program now writes its records, as with `cobaltite run`. Nothing has to be changed.

## `WRITE` of the relative record 0 gives 9/129

**A program which asks for 24 or has `INVALID KEY` for this has to ask for the new status.** `WRITE` with the `RELATIVE KEY` 0 gives 9/129, record zero of a relative file (emrunt), whose bytes are `X"3981"`. Older versions gave 24, with `INVALID KEY`. It concerns the dialects of Micro Focus.

Without `FILE STATUS` and without a `USE` procedure the run ends at the `WRITE`. This program shows `there is no record 0`, and not `invalid key`:

```cobol
       identification division.
       program-id. record0.
       environment division.
       input-output section.
       file-control.
           select out-file assign to "out.dat" organization relative
               access random relative key record-number
               file status is file-state.
       data division.
       file section.
       fd  out-file.
       01  r pic x(4).
       working-storage section.
       01  record-number pic 9(4) value 0.
       01  file-state.
           03  state-1 pic x.
           03  state-2 pic x comp-x.
       procedure division.
           open output out-file
           write r from "aaaa"
               invalid key display "invalid key"
           end-write
           if state-1 = "9" and state-2 = 129
               display "there is no record 0"
           end-if
           close out-file
           stop run.
```

## `OPEN EXTEND` makes a file with `NOT OPTIONAL`

**A program which looks for 35 after `OPEN EXTEND` to find out that a file is not there has to look for 05.** `NOT OPTIONAL` has an effect for `OPEN I-O` only (HRLHLHPDF209), so `EXTEND` makes a file which is not there and gives 05. Older versions gave 35 and made no file. It concerns the dialects of Micro Focus. `OPEN I-O` gives 35 as before, and with `NOOPTIONAL-FILE` so does `EXTEND`.

To keep such a file from being made, use `OPEN INPUT` first, which gives 35. This program shows `the file was not there`:

```cobol
       identification division.
       program-id. extends.
       environment division.
       input-output section.
       file-control.
           select not optional log-file assign to "log.dat"
               file status is file-state.
       data division.
       file section.
       fd  log-file.
       01  r pic x(4).
       working-storage section.
       01  file-state pic xx.
       procedure division.
           open extend log-file
           if file-state = "05"
               display "the file was not there"
           end-if
           write r from "aaaa"
           close log-file
           stop run.
```

## File statements which end the run

These statements run with older versions of Cobaltite. The manuals give two results for them, or none, so the run now ends there by default:

| Message | what to write | or accept it |
| --- | --- | --- |
| `not supported: OPEN of the file G (f.dat), which another SELECT of the run unit closed WITH LOCK` | `CLOSE` without `WITH LOCK` | `UFI064=unguaranteed`: the file is opened, as before |
| `not supported: REWRITE of the file F, whose length is not that of the record which was read` | keep the length of the record | `UFI067=unguaranteed`: 44, as before |

The setting is `--unspecified <point>=unguaranteed`. In a project, `cobaltite.toml` has it, and `cobaltite run --project . program.cbl` reads it:

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { UFI067 = "unguaranteed" }
```

**`START WITH SIZE`, `OPEN INPUT REVERSED` and `DELETE FILE` run, but for three cases which no page tells.** The run ends there with `UFI065`, `UFI066` or `UFI069`, and no level of `--unspecified` accepts them. Older versions refused every program with these forms.

| Message | what to do |
| --- | --- |
| `not supported: START of the file F WITH SIZE 3, where the key has 2 bytes` | give a size from 1 to the length of the key |
| `not supported: READ of the file F, which was opened REVERSED and ends with a part of a record` | read the file without `REVERSED`, or correct it so that it ends with a whole record |
| `not supported: DELETE FILE of the file F (f.dat), which another SELECT or another run has open` | `CLOSE` the file in the other `SELECT` or run first |


## Names of files in Micro Focus

Micro Focus maps the name in `ASSIGN` before a file is opened. This section is about Object COBOL 4.1 (`MF:OC-4.1`) and, where it says so, COBOL 3.2 (`MF:COBOL-3.2`); the later versions have [rules of their own](../dialects/compatibility/execution.md#environment-variables-of-files-for-micro-focus), and there `"$file1"` is also looked up in `file1`. `$` at the start forces the mapping (2.3.5 of the fhname of Object COBOL 4.1, and p. 51 of the System Reference of COBOL 3.2): `"$file1"` is looked up in `dd_file1` or `DD_file1`, then in the variable `$file1`. When none of them is set, `OPEN` gives the status 35 and makes no file; `file1` is not looked for. Only a leading `$` is special: `x/$y` maps `x` alone.

A `dd_` variable whose value has `;` is a list of paths (2.3.1 of the fhname of Object COBOL 4.1): `OPEN INPUT` and `OPEN I-O` take the first path where the file is, and `OPEN I-O`, `OPEN OUTPUT` and `OPEN EXTEND` make a file which is in none of them in the first directory. COBDATA does not apply to a path which has a separator.

For `ASSIGN TO EXTERNAL UT-Z`, what follows the final hyphen names the variable: `dd_`, `DD_`, then the `$` variable, then the variable itself (2.3.2). A program which sets both `$Z` and `Z` to different files now reads the file of `$Z`, where it read the file of `Z` before; with only `Z` set it is unchanged.

Refused at the `OPEN`, before a file is made, with these messages; `$file1` with only `file1` set, `$` alone or `$dir/file1`, a `$` value with a pipe or `&`, or with `;` in Object COBOL 4.1, a bare path in a list while COBDATA is set, and a list ending with `;` where the file is only at the name without the element:

```text
not supported: the file $F, with $, as F is set: 2.3.5 of fhname (Object COBOL 4.1) searches for the environment variable dd_F then "$F" and does not search for F, while later pages look for F (HHFLCHNAME06, mgfile)
not supported: the file $, with $ before what is no one file name: 2.3.5 of fhname (Object COBOL 4.1) tells of $ before a file name, as "$file1", which 2.3 takes as one element, and no page tells what $ before a separator or alone does
not supported: the file $F, whose environment variable dd_F is a;b: forcing the mapping with $ "is supported only when mapping is to a file-name. It is not supported to a directory path list, pipes or to split index and data-names" (2.3.5 of fhname, Object COBOL 4.1)
not supported: the file F, whose environment variable has several paths, a;b, of which a has no separator, while COBDATA is set: the pages do not tell whether COBDATA applies to the paths of a list (2.3.1, 2.3.7 of fhname (Object COBOL 4.1); BKFHFHNAMES009, HRENRHENVV01)
not supported: the file DIR/f.txt, which is in none of the paths a/f.txt;b/f.txt, but is f.txt: the list ends with an empty entry, as "dd_dir=/a/b;/c/d;" does, and the page does not tell whether it stands for the current directory (2.3.1 of fhname, Object COBOL 4.1; BKFHFHNAMES009)
```

Java does not translate COBOL 3.2: a file of `MF:COBOL-3.2` is refused when the program is translated.

The rules file gives the platform of UNIX, which the separator of `DIR/f.txt` needs. The example has a `$` file, a list file in the second path, a list file made in the first, a `$` file without a variable, and an EXTERNAL `$Z`. It shows `dd: 00`, `ONE`, `list: 00`, `TWO`, `made`, `none: 35`, `ext: 00` and `DOL`, and makes `a/g.txt` with `NEW`:

```cobol
       identification division.
       program-id. mfnames.
       environment division.
       input-output section.
       file-control.
           select from-dd assign to "$FILE1"
               organization line sequential file status state.
           select from-list assign to "DIR/f.txt"
               organization line sequential file status state.
           select made-list assign to "DIR/g.txt"
               organization line sequential file status state.
           select missing assign to "$NONE"
               organization line sequential file status state.
           select from-external assign to external ut-Z
               organization line sequential file status state.
       data division.
       file section.
       fd  from-dd.
       01  rec-dd pic x(3).
       fd  from-list.
       01  rec-list pic x(3).
       fd  made-list.
       01  rec-made pic x(3).
       fd  missing.
       01  rec-missing pic x(3).
       fd  from-external.
       01  rec-external pic x(3).
       working-storage section.
       01  state pic xx.
       procedure division.
           open input from-dd
           display "dd: " state
           if state = "00"
               read from-dd
               display rec-dd
               close from-dd
           end-if
           open input from-list
           display "list: " state
           if state = "00"
               read from-list
               display rec-list
               close from-list
           end-if
           open output made-list
           display "made"
           if state = "00" or state = "05"
               move "NEW" to rec-made
               write rec-made
               close made-list
           end-if
           open input missing
           display "none: " state
           open input from-external
           display "ext: " state
           if state = "00"
               read from-external
               display rec-external
               close from-external
           end-if
           stop run.
```

```toml
format = 1
name = 'unix-mf'
extends = ['MF']
platform = 'unix'
```

```sh
mkdir -p a b
printf 'ONE\n' > f1.txt
printf 'TWO\n' > b/f.txt
printf 'DOL\n' > dol.txt
printf 'LIT\n' > lit.txt
env dd_FILE1=f1.txt dd_DIR='a;b;' Z=lit.txt '$Z=dol.txt' \
    cobaltite run --rules unix-mf.toml --dialect MF:OC-4.1 mfnames.cbl
```

## A report which has `WRITE` with and without `ADVANCING`

**In a record sequential file on disk, a `WRITE` without `ADVANCING` writes the record area and nothing else, also where other `WRITE`s of the file have the phrase.** Only for a printer is it as `AFTER ADVANCING 1 LINE` (HRLHLHPDFC0E); in another file there are no control characters but those of `ADVANCING` (system-reference-2-54 of COBOL for UNIX 5.0).

- Affected: programs with a Micro Focus dialect which write a file with both kinds of `WRITE`, such as a heading with `AFTER ADVANCING PAGE` and lines without the phrase. The file is on disk and has records of fixed format; it is not `LINE SEQUENTIAL`, has no `LINAGE`, and is not assigned to `PRINTER` or `LINE ADVANCING FILE`. `check` and `lint` name each such `WRITE` with [`FIL003`](#which-write-it-is).
- Affected too: a file whose `WRITE` with the phrase is never executed. It has only its records.
- Not affected: files in which every `WRITE` has the phrase, or none; files of variable format (`RECORDING MODE V`, `RECORD VARYING`, `RECMODE` other than `"F"`, `OCCURS DEPENDING ON` without `RECORDING MODE F`); EBCDIC data; devices, processes, `LPT1` and `LPT2`; the other dialects.

```cobol
       identification division.
       program-id. mixed.
       environment division.
       input-output section.
       file-control.
           select f assign to "report.txt".
       data division.
       file section.
       fd f.
       01 r             pic x(8).
       procedure division.
       main-paragraph.
           open output f
           move "Heading" to r
           write r after advancing page
           move "line 1" to r
           write r
           move "line 2" to r
           write r
           close f
           stop run.
```

| `report.txt` | bytes; `<FF>` is x"0C", `<LF>` x"0A", `<CR>` x"0D" |
| --- | --- |
| older versions | `<FF>Heading <LF>line 1  <LF>line 2  <LF>` |
| now | `<FF>Heading line 1  line 2  <LF>` |

- A record shorter than the longest one of the file is followed by the rest of the record area. Move spaces to the area first where that has something else in it. It is written also where no statement has given it a value; no message tells that: not yet.
- A program which reads such a file by its records gets them whole only up to the first `WRITE` with the phrase.
- No manual tells the bytes of the phrase one by one, nor the `<LF>` at `CLOSE` after a last `AFTER`. They are as in older versions.
- A record written with the phrase keeps its own length, as in older versions, although "the entire record area is written to the file" where records have fixed length (HRLHLHPDFC0E). This is our choice for now, not yet changed. Where such a record is shorter than the record area, the file has records of two lengths.

### Which WRITE it is

**`cobaltite check` names each `WRITE` without the phrase in such a file with a remark, and `cobaltite lint` with a warning, [`FIL003`](lint.md#rules).** `check` keeps its exit code; `lint` ends with 1. `check --dialect MF mixed.cbl` gives for the program above:

```text
mixed.cbl:17:12: remark: WRITE of r without ADVANCING, while other WRITEs of the file F have it: if the file is on disk, the record area is written alone, without a new line (HRLHLHPDFC0E, system-reference-2-54); to keep the lines apart, write the phrase in every WRITE of the file, all with AFTER or all with BEFORE, as AFTER ADVANCING 1 LINE; for a file which is printed, LINE ADVANCING FILE before the name in ASSIGN gives other bytes (docs/using/files.md) [FIL003]
mixed.cbl:19:12: remark: WRITE of r without ADVANCING, while other WRITEs of the file F have it: if the file is on disk, the record area is written alone, without a new line (HRLHLHPDFC0E, system-reference-2-54); to keep the lines apart, write the phrase in every WRITE of the file, all with AFTER or all with BEFORE, as AFTER ADVANCING 1 LINE; for a file which is printed, LINE ADVANCING FILE before the name in ASSIGN gives other bytes (docs/using/files.md) [FIL003]
```

- A name which is known only when the program runs, as one in an item or one which `dd_` maps, is taken as that of a file on disk. A name which the source shows to be a device, `LPT1`, `LPT2` or a process is not told.
- Not told: an `EXTERNAL` file whose `WRITE`s with and without the phrase are in different source files. `check` and `lint` look at one source at a time.
- For the same reason it is told, although nothing has changed, for an `EXTERNAL` file which a program in another source file describes with variable format, such as `RECORDING MODE V`: there each record without the phrase is still on a new line where the run writes it (`UFI052`).
- If the records are to follow one another, turn it off in `lint`: with the comment `*> cobaltite-lint: allow-next FIL003` before the `WRITE`, `allow-file FIL003`, or `--rule FIL003=off`.

**What to do**, if each record is to be on a line of its own:

- Write the phrase in every `WRITE`, in all of them `AFTER` or in all `BEFORE`: `AFTER ADVANCING 1 LINE` beside `BEFORE ADVANCING 1 LINE` puts two records on one line. The file is then as older versions wrote it, `<FF>Heading <LF>line 1  <LF>line 2  <LF>`:

```cobol
           write r after advancing 1 line
```

- Or, for a file which is printed, make it a printer file. `WRITE` without the phrase then begins a new line. The file is `<CR><FF>Heading<CR><LF>line 1<CR><LF>line 2<CR>`, without the spaces at the end of a record:

```cobol
           select f assign to line advancing file "report.txt".
```

For an `EXTERNAL` file of several programs see [compiled programs](compiled.md#an-external-file-with-and-without-advancing).
