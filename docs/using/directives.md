# When a directive is refused (Micro Focus)

What to change or set when Cobaltite refuses a program because of a directive, or because of a value which the directive does not have in the version which is set.

Related: [effects of the directives](../dialects/compatibility/option-effects.md) · [differences between the versions](../dialects/dialect-versions.md) · [directives of Micro Focus](input/README.md#directives-of-micro-focus) · [all docs](../README.md)

**The program is refused before it runs, and nothing of it is executed.** A message with a code, `UDI073` or `UDI074`, can be [accepted](#values-which-came-with-a-later-version), and the program then runs with a warning. No level of `--unspecified` accepts the others: the manuals settle them.

## From the message to the remedy

| The message has | Why | What to do |
| --- | --- | --- |
| `…, a boolean data item after the variable-length table … in the same record, which ODOSLIDE does not allow` | With `ODOSLIDE` the items after the table move, and a boolean data item cannot | [Give the boolean data item a record of its own](#odoslide-with-boolean-data-items) |
| `…, which is after the variable-length table … in the same record, as that holds the boolean data item …, which ODOSLIDE does not allow` | The table itself holds boolean data items | [Give what comes after the table a record of its own](#odoslide-with-boolean-data-items) |
| `…, a variable-length table after the boolean data item … in the same record, which ODOSLIDE does not allow` | From 5.0 on the table cannot come after a boolean data item either | [Give the boolean data item a record of its own](#odoslide-with-boolean-data-items) |
| `not supported: the option SSRANGE"3", which came with Visual COBOL and Enterprise Developer 3.0 …` | The version which is set is before 3.0 | [Set the version, or leave out the value](#values-which-came-with-a-later-version) |
| `not supported: the option SSRANGE"2", as the list of values of SSRANGE up to 2.3 Update 2 has only 1 … (UDI073 …` | No page tells whether the version which is set has the value | [Set the version, leave out the value, or accept `UDI073`](#values-which-came-with-a-later-version) |
| `not supported: the option COMP-6"3", as the page of COMP-6 up to 4.0 has only 1 and 2 … (UDI074 …` | No page tells whether the version which is set has the value | [Set the version, take the directive away, or accept `UDI074`](#values-which-came-with-a-later-version) |

## ODOSLIDE with boolean data items

**A program is affected if it has `ODOSLIDE` and a record with both a variable-length table (`OCCURS … DEPENDING ON`) and a boolean data item (`PIC 1`).** Without `ODOSLIDE`, the default, such a record is taken. This program is refused:

```cobol
      $SET ODOSLIDE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 2.
       01 ORDER-REC.
          05 ITEM-CODE OCCURS 1 TO 3 DEPENDING ON N PIC X.
          05 IS-PAID PIC 1.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite run --dialect MF FLAGS.cbl
```

```
not supported: IS-PAID, a boolean data item after the variable-length table ITEM-CODE in the same record, which ODOSLIDE does not allow (GUID-653C3E8B; HRCDRHCDIR4N from 5.0 on)
```

- **Remedy at every version:** take the boolean data item out of the record and give it one of its own:

```cobol
       01 PAID-REC.
          05 IS-PAID PIC 1.
```

- **Up to 4.0** the boolean data item can also stand before the table in the same record. From 5.0 on, and with `MF` without a version, that is refused too.
- **Without `ODOSLIDE`:** if the program does not need the items after the table to move, take the directive away or write

```
      $SET NOODOSLIDE
```

  Each item then stays where it is with the greatest number of elements. That changes the layout of the record: do not do it if the record is written to a file or passed to a program which expects the shorter one.

## Values which came with a later version

**A program is affected if a version is set which is older than the value.** `dialect = "mf"` or `--dialect MF`, without a version, takes all of these values.

| Value | Taken from | In an earlier version |
| --- | --- | --- |
| `SSRANGE"3"` | 3.0 (level 19), which brought it | refused |
| `SSRANGE"2"` | 3.0 (level 19) | refused, or accepted as `UDI073` |
| `COMP-6"3"` | 2.2 Update 2, and level 18 | refused, or accepted as `UDI074` |

This program is refused, as `SSRANGE"3"` came after 2.3 Update 2:

```cobol
      $SET SSRANGE"3"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(5) VALUE "abcde".
       01 L PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           DISPLAY X(1:L)
           STOP RUN.
```

```
cobaltite run --dialect MF:2.3U2 PART.cbl
```

- **If your compiler takes the value,** the version is set too low. Set the one which you use, in `cobaltite.toml` or on the command line:

```toml
[project]
sources = ["."]

[source]
dialect = "MF:3.0"
rules = ["MF"]
```

```
cobaltite run --project . PART.cbl
cobaltite run --dialect MF:3.0 --rules MF PART.cbl
```

  `rules = ["MF"]` and `--rules MF` name the storage rules, for which `run` asks at every version whose storage pages were not read, such as 3.0, 4.0 and 5.0. They are those of the dialect.

- **If the version is right, and the value is `"3"`,** your compiler does not have it. Leave the value out:

```
      $SET SSRANGE
```

  Cobaltite checks the parts of items at every value. Only `SSRANGE"3"` lets a part have the length 0 when the program runs; with the others the program stops there.
- **For `SSRANGE"2"` and `COMP-6"3"` in an earlier version** no page tells whether the compiler has the value. Cobaltite does the same with `SSRANGE"2"` as with `SSRANGE`, and nothing with `COMP-6"3"`. So leave the value or the directive out, or accept the point for one command or for the project:

```
cobaltite run --dialect MF:2.3U2 --unspecified UDI073=unguaranteed PART.cbl
```

```toml
[unspecified]
rules = { UDI073 = "unguaranteed", UDI074 = "unguaranteed" }
```

  If the point is accepted, nothing promises that a Micro Focus compiler of that version takes the value.
