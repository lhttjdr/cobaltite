# When a file with `VALUE OF FILE-ID` has another name

What to know when a program writes or reads another file than with an older version of Cobaltite, and its file description has `VALUE OF FILE-ID`.

Related: [status of files](status.md) · [written files](written-files.md) · [all docs](../README.md)

**For Micro Focus, `VALUE OF FILE-ID` in the `FD` names the file, also where `ASSIGN` has another name.** Older versions of Cobaltite ignored the clause and used the name in `ASSIGN`.

## Who is affected

- Dialect `MF`, with every version: programs with a name both in `ASSIGN` and in `VALUE OF FILE-ID` of the same file. They open the file of `VALUE OF FILE-ID` now. `check`, `run`, `compile` and `java` give a warning (`check.files.file-id`), for the example `the file REPORT-FILE has the name in its VALUE OF FILE-ID, "described.dat", and not the one in ASSIGN, "assigned.dat"`. The page on the clause says that it overrides `ASSIGN`, and that the compiler gives a message for it (HRLHLHPDF40S, COBCH1658). The same name in both gives none.
- Dialect `RM`, run with a rule file for what its rules do not tell of files (`run.files`): programs with a device alone in `ASSIGN`, as `ASSIGN TO DISC`. The file had the name in the `SELECT`, and has that of `VALUE OF FILE-ID` now. With a name in `ASSIGN` nothing changes: it takes precedence (RM/COBOL Language Reference, p. 107).
- GnuCOBOL and the other dialects do what they did: the name in `ASSIGN` counts.
- The work file of a `SORT` (`SD`) has no name which counts.

For Micro Focus these programs ran before and are refused now:

- `ASSIGN TO PRINTER` without a name, and `VALUE OF FILE-ID`: `PRINTER` stands for the printer, and the clause for a file.
- The item in `VALUE OF FILE-ID` is not declared (with `DIALECT"RM"` it is assumed as `PIC X(256)`, with the remark `NAM002`; programs with this directive are not run yet), is not alphanumeric, or is not in the `WORKING-STORAGE SECTION`; or the literal is a number.

`ASSIGN TO DISK` without a name was refused before, and runs now with the name in `VALUE OF FILE-ID` (HRLHLHPDF209).

## Example

```cobol
       identification division.
       program-id. writes.
       environment division.
       input-output section.
       file-control.
           select report-file assign to "assigned.dat".
       data division.
       file section.
       fd report-file value of file-id is "described.dat".
       01 report-line   pic x(4).
       procedure division.
           open output report-file.
           move "DONE" to report-line.
           write report-line.
           close report-file.
           goback.
```

| Dialect | file written |
| --- | --- |
| `MF` | `described.dat` |
| `GC`, and `MF` in older versions of Cobaltite | `assigned.dat` |

## What to do

- To keep the file in `ASSIGN`, take `VALUE OF FILE-ID` out of the `FD`.
- To have the file in `VALUE OF FILE-ID` everywhere, write its name in `ASSIGN` too.
- Files which older versions wrote under the name in `ASSIGN` stay there: rename them if the program is to read them.
- The name is mapped like one in `ASSIGN`: a variable `dd_described.dat` tells another file.
