# When `READ INTO` gives another result

What to know when a program gives another result after `READ ... INTO` or `RETURN ... INTO` than with an older version of Cobaltite: files [with `RECORD VARYING`](#with-record-varying), files [with one record description and without it](#one-record-description-without-record-varying), [items with `JUSTIFIED`](#an-item-or-a-record-with-justified), [a short record after `SORT` or `MERGE`](#return-into-of-a-short-record-after-sort-or-merge), and [GnuCOBOL](#gnucobol).

Related: [the rule](../execution/semantic-rules.md) · [your own rule files](rule-files.md) · [all docs](../README.md)

## With `RECORD VARYING`

**If the `FD` or `SD` has `RECORD VARYING`, `INTO` moves the record as a group is moved: its characters, without conversion.** Older versions of Cobaltite converted it as `MOVE` does for the kind of the record.

### Who is affected

- Dialects: `IBM`, `ISO:1985` and `MF`. For GnuCOBOL see [below](#gnucobol).
- The file has `RECORD VARYING`. For line sequential files of Micro Focus the clause has no effect, so `INTO` converts there.
- The result can change in two cases:
  - The item after `INTO` is elementary and numeric or edited, whatever the record is: an elementary item, a group, or several descriptions.
  - The record is numeric or edited, and the item after `INTO` is not a group.
- An item with `JUSTIFIED` is filled from the other side: [below](#an-item-or-a-record-with-justified).
- With Micro Focus a program could also stop with the run-time error 163, if the clause allows longer records than the `FD` describes. Now it goes on.

The manuals ask for it: Enterprise COBOL 4.2 and 6.5 (READ and RETURN) and X3.23-1985 (VII-45). The page of Micro Focus on `RETURN` has it too (HRLHLHPDFB04); its page on `READ` is silent, and the standard counts there.

### Example

The program shows what is in `amount` after the `READ`:

```cobol
       identification division.
       program-id. shows.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f record varying from 2 to 4.
       01 r             pic 9(4).
       working-storage section.
       01 amount        pic 9(8).
       01 amount-x redefines amount pic x(8).
       procedure division.
       main-paragraph.
           open output f.
           move 1234 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display amount-x ".".
           close f.
           stop run.
```

| Result | shown |
| --- | --- |
| now, a group move | `1234    .` |
| with `into-with-varying = "move"`, as older versions | `00001234.` |

### What to do

- To convert the record, leave `INTO` out and write `MOVE` after the `READ`. This gives the same result with every compiler: `read f.` and `move r to amount.`
- To have the older result without a change of the programs, name a rule file with `--rules`, or with `rules` in `cobaltite.toml`. `extends` is your dialect: `IBM`, `ISO1985` or `MF`.

`into.toml`:

```toml
format = 1
name = "INTO as before"
extends = ["IBM"]

[run.files]
into-with-varying = "move"
```

On the command line:

```sh
cobaltite run --rules into.toml --dialect IBM shows.cbl
```

## One record description, without `RECORD VARYING`

**`READ ... INTO` and `RETURN ... INTO` give what the statement without `INTO` and a `MOVE` of the record give.** Older versions of Cobaltite moved the characters of the record in the cases below. The pages: Enterprise COBOL 6.5, READ and RETURN (pp. 438 and 444) and MOVE (pp. 417 and 418); HRLHLHPDFB02 and HRLHLHPDFA02 of Micro Focus; X3.23-1985, VII-45.

| Who is affected | Older versions | Now |
| --- | --- | --- |
| `IBM`, and `MF` with `HOSTFD`: a record which is one number with decimals, a sign or `COMP`, `COMP-3`, `COMP-1`, into a number or an edited item | 12.3 became 123.00, or the run stopped: no valid number | 12.30 |
| The same: a record which is one signed or `COMP` integer, into a `PIC X` item | The bytes of the record | Its digits, without the sign |
| The same: a record which is a group, into a number or an edited item | Converted to a number: `00012300` | A group move: `0123    ` |
| `ISO:1985`: a group with `OCCURS DEPENDING ON` in it, into a number | Converted | A group move |
| `IBM`, `MF` and `ISO:1985`: `RECORD CONTAINS` with more characters than the record has, and the record is one number or edited, into any item which `MOVE` allows | The run stopped, or what is behind the record was moved too: `0123456789` | Only the record: `0123      ` |
| `IBM`: the same, the record is `PIC X` or a group | What is behind the record was moved too | Only the record |
| `MF` and `ISO:1985`: the same, the record is a group, into a number | Converted to a number | A group move of the area |
| `IBM`: the record which was read is shorter than its one description, which is a number; into a number or an edited item, or of a signed, `COMP` or `COMP-3` number into `PIC X` | `run` made a number of the bytes which were read; Java stopped | The run stops |
| `MF` with `HOSTFD`: the same, and a DBCS record into another item than a group | The bytes which were read were moved | The run stops by the point `UFI041` |
| `IBM`, and `MF` with `HOSTFD`: a number with decimals or in floating point, into a `PIC X` item; `MF` and `ISO:1985` too, if `RECORD CONTAINS` has more characters than the record | Its bytes were moved | Refused before the run |
| `IBM`, and `MF` with `HOSTFD`: an alphanumeric-edited record, such as `PIC X0XX`, into a number | Its characters were taken as a number | Refused before the run |
| `MF` with `HOSTFD`: a `BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG` or `BINARY-DOUBLE` record into a `PIC X` item or a group | Its bytes were moved | Refused before the run, as without `HOSTFD` |
| `MF` with `HOSTFD` and `SIGNDISCARD`: a signed number into a group | With its sign: `001r` | Its digits: `0012` |
| `MF` with `HOST-NUMMOVE`: a record of `USAGE DISPLAY` whose characters are no number | Moved | The run stops |
| `IBM`: a `PIC X` record into a national item | Its bytes were moved | Each character becomes a national one |
| `IBM` and `MF`: a `PIC A` record into a number, a number or a numeric-edited record into a `PIC A` item, or a `USAGE INDEX` record into any item | Ran | Refused before the run |
| `GC`: a record which is a group, into a number | A group move | Its characters as a number, as cobc 3.2 |

The first program shows ` 12.30.`; with `IBM` older versions showed `123.00.`

```cobol
       identification division.
       program-id. amounts.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(3)v9.
       working-storage section.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output f.
           move 12.3 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display amount ".".
           close f.
           stop run.
```

The next program shows `0123      .`; older versions showed `0123456789.`

```cobol
       identification division.
       program-id. longer.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
           select g assign to "f.dat".
       data division.
       file section.
       fd f record contains 10.
       01 r             pic x(10).
       fd g record contains 10.
       01 q             pic 9(4).
       working-storage section.
       01 shown         pic x(10).
       procedure division.
       main-paragraph.
           open output f.
           move "0123456789" to r.
           write r.
           close f.
           open input g.
           read g into shown.
           display shown ".".
           close g.
           stop run.
```

### A record which is shorter than its description

The bytes behind such a record are undefined (Enterprise COBOL 6.5, pp. 439 and 442), and no page tells the number of a part of an item. With `IBM` the run stops at the `READ`, with `MF` and `HOSTFD` by the point `UFI041`. The message begins:

```text
Q is used, but READ left it undefined, as the record of G was shorter
```

Characters, and a record which goes into a group, are moved as far as they were read. To use the short records, describe them and ask for the length. The program shows ` 56.00.`:

```cobol
       identification division.
       program-id. lengths.
       environment division.
       input-output section.
       file-control.
           select g assign to "f.dat".
       data division.
       file section.
       fd g record varying from 2 to 4 depending on len.
       01 q             pic 9(3)v9.
       01 q-short       pic 99.
       working-storage section.
       01 len           pic 99.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output g.
           move 2 to len.
           move 56 to q-short.
           write q-short.
           close g.
           open input g.
           read g.
           if len = 4
             move q to amount
           else
             move q-short to amount
           end-if.
           display amount ".".
           close g.
           stop run.
```

### What is refused

`run`, `compile`, `java` and `check` tell it with the reason and with what to do:

```text
R is a number with decimals, so it cannot be moved to code-x, which is alphanumeric: READ INTO moves the record as MOVE does; a record which is a group is moved as its characters
```

```text
R is alphabetic, so it cannot be moved to amount, which is numeric-edited: READ INTO moves the record as MOVE does; a record with PICTURE X is moved as an integer
```

- To have the characters of a number, make the record a group: `01 r.` and `05 r-number pic 9(3)v9.` instead of `01 r pic 9(3)v9.`
- To have the number in a `PIC A` record, describe the record with `PIC X`.
- With `MF` and `ISO:1985` the message for decimals begins `T cannot receive a number with decimals`, where T is the item, and `check` does not count it as an error: with `MF` it is a remark (`which not all compilers can move`), with `ISO:1985` it is `uncertain`.

## An item or a record with `JUSTIFIED`

**Where `INTO` or `FROM` moves as a group is moved, a `JUSTIFIED` item is filled from the right, as by a `MOVE` of a group.** Older versions of Cobaltite filled it from the left. The characters of the record do not change, whatever its description is.

The pages: a group move is one of characters to characters (Enterprise COBOL 6.5, p. 418; HRLHLHPDFA02; X3.23-1985, VI-105), and that fills a `JUSTIFIED` item from the right (p. 203; X3.23-1985, IV-17).

| Who is affected | Older versions | Now |
| --- | --- | --- |
| `IBM`, `ISO:1985` and `MF`: `READ ... INTO` or `RETURN ... INTO` a `JUSTIFIED` item, and the file has `RECORD VARYING`; `1234` into `PIC X(8)` | `1234    ` | `    1234` |
| The same into `PIC X(2)`: the item is too short | `12` | `34` |
| The same with `READ`, and 2 of 4 characters were read | `12      ` | `      12` |
| `MF` with `NOIOCONV`: `READ ... INTO` a `JUSTIFIED` item, without `RECORD VARYING` too; `1234` into `PIC X(8)` | `1234    ` | `    1234` |
| The same without `RECORD VARYING`, and 2 of 4 characters were read: the area is moved, with the spaces behind the record | `12      ` | `    12  ` |
| `MF` with `NOIOCONV`: `WRITE ... FROM` to a `JUSTIFIED` record; `0123` to `PIC X(6)` | `0123  ` | `  0123` |

No program stops for it. Nothing changes with `GC`, which filled the item from the right before. To have the left side with `IBM`, `ISO:1985` and `MF`, use an item or a record without `JUSTIFIED`.

With `IBM`, `ISO:1985` and `MF` the first program shows `    1234.` and `      12.`; older versions showed `1234    .` and `12      .`

```cobol
       identification division.
       program-id. sides.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f record varying from 2 to 4 depending on len.
       01 r             pic x(4).
       working-storage section.
       01 len           pic 99.
       01 shown         pic x(8) justified right.
       procedure division.
       main-paragraph.
           open output f.
           move "1234" to r.
           move 4 to len.
           write r.
           move 2 to len.
           write r.
           close f.
           open input f.
           read f into shown.
           display shown ".".
           read f into shown.
           display shown ".".
           close f.
           stop run.
```

The next one, with `MF` and `--directives NOIOCONV`, shows `  0123.`; older versions showed `0123  .`

```cobol
       identification division.
       program-id. sent.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic x(6) justified right.
       working-storage section.
       01 code-x        pic x(4) value "0123".
       procedure division.
       main-paragraph.
           open output f.
           write r from code-x.
           close f.
           open input f.
           read f.
           display r ".".
           close f.
           stop run.
```

**Not yet**, with the same three: `RETURN ... INTO` of a record which is shorter than the longest of the `SD` moves the whole area, so what is behind the record stands at the right end: `    12  ` instead of `      12`. Older versions gave `12      `, which was not right either. Ask for the length, and move the short record from a description of its own, as [the second program below](#return-into-of-a-short-record-after-sort-or-merge) does.

## `RETURN INTO` of a short record after `SORT` or `MERGE`

**If the records of the `SD` have one length, `SORT` and `MERGE` fill a shorter record of a file after `USING` with spaces, and `RETURN ... INTO` moves the filled record.** The bytes of a number in it can then be spaces: a binary item has another number than the short record seems to have, and a packed item has no number at all.

- `MF`: the pages on `SORT` and `MERGE` tell it (HRLHLHPDFC04, HRLHLHPDFA01).
- `ISO:1985`: X3.23-1985, XI-17 and XI-9: the record "is space filled on the right".
- `IBM`: the same rule of X3.23-1985. The pages of Enterprise COBOL are silent on what fills the record; [what was searched](../evidence/README.md#ibm-sort-and-merge-of-a-file-whose-records-are-shorter-than-the-one-record-of-the-sd).
- `GC`: the record is filled too, but [`INTO` takes its characters](#gnucobol), so the program below shows `0000000056.00` (cobc 3.2).

The file has a record of the two characters `56`, the `SD` one of four bytes. The four bytes are `56` and two spaces, X"35362020", which is the binary number 892739616. With `IBM` and `MF` the program shows `089273961600`, the 12 digits of `amount`; `ISO:1985` shows the decimal point too, `0892739616.00`:

```cobol
       identification division.
       program-id. sorted.
       environment division.
       input-output section.
       file-control.
           select w assign to "f.dat".
           select g assign to "f.dat".
           select s assign to "s.wrk".
       data division.
       file section.
       fd w record varying from 2 to 4 depending on len.
       01 w-short       pic x(2).
       01 w-long        pic x(4).
       fd g record varying from 2 to 4.
       01 q             pic x(4).
       sd s.
       01 r             pic 9(9) comp.
       working-storage section.
       01 len           pic 99.
       01 amount        pic 9(10)v99.
       procedure division.
       main-paragraph.
           open output w.
           move 2 to len.
           move "56" to w-short.
           write w-short.
           close w.
           sort s on ascending key r using g
             output procedure is show-it.
           stop run.
       show-it.
           return s into amount at end continue end-return.
           display amount.
```

Spaces are no packed number, so with `IBM`, `MF` and `ISO:1985` the run stops for a packed item: at the `SORT` if the item is the key, `R does not have a valid number in it`, and else where the item is used, `N does not have a valid number in it`.

With `GC` there is nothing to do, as `INTO` gives 56 already. Leave the file as it is there: from a binary record `INTO` takes the characters, which are no number, and the first way below shows `0000000000.00`.

What to do with `IBM`, `MF` and `ISO:1985`, one of the two:

- Write the file with records of one length, that of the record of the `SD`. With `01 w-long pic 9(9) comp.`, `move 4 to len`, `move 56 to w-long` and `write w-long` the program shows `000000005600` with `IBM` and `MF`, and `0000000056.00` with `ISO:1985`.
- Describe the short records in the `SD` too, and ask for the length after a `RETURN` without `INTO`. `SORT` does not fill the records then. The key has to be in all of them, else the program is refused: `R is not in all records of S`. This program shows `000000005600` with `IBM` and `MF`, and `0000000056.00` with `ISO:1985`:

```cobol
       identification division.
       program-id. asked.
       environment division.
       input-output section.
       file-control.
           select w assign to "f.dat".
           select g assign to "f.dat".
           select s assign to "s.wrk".
       data division.
       file section.
       fd w record varying from 2 to 4 depending on len.
       01 w-short       pic x(2).
       01 w-long        pic x(4).
       fd g record varying from 2 to 4.
       01 q             pic x(4).
       sd s record varying from 2 to 4 depending on len.
       01 r             pic 9(9) comp.
       01 r-short       pic x(2).
       working-storage section.
       01 len           pic 99.
       01 amount        pic 9(10)v99.
       procedure division.
       main-paragraph.
           open output w.
           move 2 to len.
           move "56" to w-short.
           write w-short.
           close w.
           sort s on ascending key r-short using g
             output procedure is show-it.
           stop run.
       show-it.
           return s at end continue end-return.
           if len = 4
             move r to amount
           else
             move r-short to amount
           end-if.
           display amount.
```

**Not yet:** if the `SD` has records of several lengths, the bytes behind a shorter record are undefined with `IBM`, and with `MF` and `HOSTFD`. After `READ` the run stops when they are used; after `RETURN` it goes on with them, without a message. The last program without the `IF`, with `move r to amount` alone, shows `089273961600` with these. So ask for the length, as the program does.

## GnuCOBOL

**With the dialect `GC`, `INTO` of `READ` and `RETURN` moves the characters of the record, as cobc 3.2 does, for every file.** Older versions of Cobaltite moved the number, so the result changes for a record which is one numeric item with decimals, a sign or another usage than `DISPLAY`, and for a record which is a group, into a number or an edited item: a group with `0123` gives 123, and no group move.

```cobol
       identification division.
       program-id. price.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(3)v9.
       working-storage section.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output f.
           move 12.3 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display "into: " amount.
           move r to amount.
           display "move: " amount.
           close f.
           stop run.
```

It shows `into: 123.00` and `move:  12.30`; older versions showed 12.30 for both. A record with a sign or in `COMP-3` gives zero, or [stops the program](characters-to-numbers.md#when-the-program-stops) where the receiver is an integer of `USAGE DISPLAY`: cobc has no number there. To have the number, write `READ` without `INTO` and a `MOVE` after it.
