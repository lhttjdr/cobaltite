# When EXHIBIT is refused or stops a program (Micro Focus)

What to change or set when `EXHIBIT NAMED` or `EXHIBIT CHANGED` of Micro Focus is refused, or ends the run.

Related: [behaviour no manual settles](../unspecified-behaviour.md) · [support by version](../dialects/compatibility/README.md) · [all docs](../README.md)

## EXHIBIT NAMED of an item in a group

**The program is refused before it runs, unless the statement qualifies the item.** The page has the name shown "including any qualifiers" (HRLHLHPDF906), and does not tell whether that holds for qualifiers which the statement does not write.

This program is refused:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-REC.
          05 PRICE PIC 9(3) VALUE 12.
       PROCEDURE DIVISION.
           EXHIBIT NAMED PRICE
           GOBACK.
```

The message begins with:

```text
not supported: EXHIBIT NAMED PRICE, which is in a group and is not qualified: whether PRICE OF ORDER-REC is shown is not known (URR065
```

**What to write:** the name with one of its groups. All its groups are shown then, also those which are not written.

```cobol
           EXHIBIT NAMED PRICE OF ORDER-REC
```

It shows:

```text
PRICE OF ORDER-REC = 012
```

**What to set** if the program cannot be changed. The same line is then shown, with a warning that no manual guarantees it:

```
cobaltite run --dialect MF --unspecified URR065=unguaranteed PRICES.cbl
```

For a whole project, in `cobaltite.toml`:

```toml
[unspecified]
rules = { URR065 = "unguaranteed" }
```

- An item which is in no group needs neither.
- An item with subscripts, or a part of an item, is refused with `URR066` for `NAMED`, and no setting accepts it. Move it to an item of its own, or use `EXHIBIT` without `NAMED`.

## EXHIBIT CHANGED after a CANCEL

**The run ends at the statement; what was shown and written before stays.** `EXHIBIT CHANGED` shows what has changed "since the last execution" (HRLHLHPDF906). No page tells whether a `CANCEL` of its program, or a new call of its `INITIAL` program, forgets that execution.

This program shows `N = 1` and stops in the second call:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALLER.
       PROCEDURE DIVISION.
           CALL "COUNTS"
           CANCEL "COUNTS"
           CALL "COUNTS"
           DISPLAY "end"
           GOBACK.
       END PROGRAM CALLER.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1.
       PROCEDURE DIVISION.
           EXHIBIT CHANGED NAMED N
           GOBACK.
       END PROGRAM COUNTS.
```

The message begins with:

```text
not supported: EXHIBIT CHANGED which was executed before its program was canceled, or the INITIAL program called again: whether it compares with the values of before is not known (URR067
```

**What to write:** leave out the `CANCEL`, or use `EXHIBIT NAMED`, which shows the item each time.

**What to set** if the program cannot be changed. The values shown last are then kept over the `CANCEL`, with a warning:

```
cobaltite run --dialect MF --unspecified URR067=unguaranteed CALLER.cbl
```

For a whole project, in `cobaltite.toml`:

```toml
[unspecified]
rules = { URR067 = "unguaranteed" }
```

It shows:

```text
N = 1
end
```

## Where it runs

- `run` and compiled programs execute all forms above. In Java `EXHIBIT CHANGED` is refused, as it is not there yet.
- With the directive `OUTDD` the line goes to its file, as that of `DISPLAY` ([directives by effect](../dialects/compatibility/option-effects.md)).
