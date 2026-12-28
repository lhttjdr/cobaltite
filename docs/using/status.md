# When the status of a run is refused (Micro Focus)

What to change or set when Cobaltite refuses the item after `GIVING` or `RETURNING` of `STOP RUN` or `GOBACK`.

Related: [what can follow GIVING, with the evidence](../dialects/compatibility/execution.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

**The status of the run needs a `COMP-5` item with the size of `RETURN-CODE`, normally `PIC S9(9) COMP-5`.** The manual asks for "the type and usage that is expected by the operating system" (HRLHLHPDFC06) and does not tell what the system gets of any other item.

Who is affected:

- `STOP RUN GIVING` in every program. It is refused before the program runs.
- `GOBACK GIVING` in the program which runs first, and `EXIT PROGRAM GIVING` there with `EXITPROGRAM"GOBACK"`. The program runs, and ends with the message at the statement.
- Not affected: `GOBACK GIVING` and `EXIT PROGRAM GIVING` in a program which another one called, an integer, `RETURN-CODE`, and the statements without `GIVING`.

## From the message to the remedy

| The message has | Why | What to do |
| --- | --- | --- |
| `… after GIVING as the status of the run, as it is not COMP-5` (`UCA041`) | The item is `COMP`, `COMP-3`, `DISPLAY`, a group, text or a part of an item | [Use a COMP-5 item, or RETURN-CODE](#the-item-is-not-comp-5), or [accept `UCA041`](#accept-the-point) |
| `… as it is not an integer` (`UCA041`) | The `COMP-5` item has decimals or `P` in its `PICTURE` | Use a whole number, as for the first row |
| `… as it is not COMP-5 and cannot be moved to a number` | The item is a pointer or an address | Give a number |
| `… has to have the … bytes of the status of the run, which RTNCODE-SIZE gives` | The item is longer or shorter than `RETURN-CODE` | [Change the PICTURE or the directive](#the-item-has-another-size) |
| `… does not fit in the … bytes of the status of the run` | The integer is too large | Give a smaller one |

## The item is not COMP-5

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           GOBACK GIVING RC.
       END PROGRAM JOB.
```

```
not supported: RC after GIVING as the status of the run, as it is not COMP-5 (UCA041 …)
```

- **Remedy 1:** describe the item as `01 RC PIC S9(9) COMP-5 VALUE 4.`
- **Remedy 2:** leave the item as it is and put the number into `RETURN-CODE`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           MOVE RC TO RETURN-CODE
           GOBACK.
       END PROGRAM JOB.
```

## The item has another size

**The size is that of `RETURN-CODE`, which the directive `RTNCODE-SIZE` gives: 2, 4 (the default) or 8 bytes.** The dialects of IBM set 2, and `P64` sets 8.

```cobol
      $SET RTNCODE-SIZE"2"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP-5 VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           GOBACK GIVING RC.
       END PROGRAM JOB.
```

```
RC after GIVING has to have the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)
```

- **Remedy:** `PIC S9(4) COMP-5` for 2 bytes, `PIC S9(9) COMP-5` for 4 and `PIC S9(18) COMP-5` for 8, or another `RTNCODE-SIZE`.
- A program which another one called gives back an item with the size of an address, 4 or 8 bytes, whatever `RTNCODE-SIZE` is. If a program is used in both ways and the two sizes differ, use `RETURN-CODE`.

## Accept the point

**With the level `unguaranteed` the status is what a `MOVE` of the item to a `COMP-5` item gives, with a warning.** Nothing promises that a Micro Focus compiler does the same. For one command:

```
cobaltite run --dialect MF --unspecified UCA041=unguaranteed JOB.cbl
```

For a whole project, in `cobaltite.toml`:

```toml
[unspecified]
rules = { UCA041 = "unguaranteed" }
```

`measured` does not accept it, as there is no source for Micro Focus which may be measured. All of it: [Configuration](../unspecified-behaviour.md#configuration).
