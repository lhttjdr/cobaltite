# ACCEPT from the file of INDD (Micro Focus)

Cases: [cases/mf-indd.tsv](cases/mf-indd.tsv). For users: [ACCEPT from the file of INDD](../docs/dialects/compatibility/option-effects.md#accept-from-the-file-of-indd) and [the guide](../docs/using/directives.md#dialects-of-the-mainframe).

## Purpose and limits

`INDD` makes each `ACCEPT` of format 1 without `FROM`, or from `SYSIN` or its mnemonic-name, a `READ` "from a file with the specified external filename" (HRCDRHCDIR3O). Only Micro Focus has it; the dialects of the mainframe set it ([mf-mainframe-dialects.md](mf-mainframe-dialects.md)). Other devices, dates and the screen are not touched.

## Parts

| Part | What it does | Used by |
| --- | --- | --- |
| `StatementFile` in `options/mf.rs` of cobaltite-rules | the parts of the directive: name, length, `L` or `R`, `A` or `E` | IR |
| `Input::File`, `File::by_directive` and `file_of_directive` in cobaltite-ir | the file as one more file of the program, after those which have a `SELECT` and those of the programs around it | run, compiled programs, Java |
| `accept_from_file`, `accept_at_end` in `statements.rs` of cobaltite-runtime | fills the item from records; the end of the file | run and compiled programs |
| `accept_from_file` in cobaltite-interp, `cbl_accept_file` in cobaltite-native | opens the file and reads its records through the file layer | run; compiled programs |
| `CobolFile.accept` | the same in Java | Java |

## Data and states

- The file is `EXTERNAL` under a key with a space (`INDD SYSIN`), which no name in a program can be, so an `EXTERNAL` file `SYSIN` of the program is another one.
- Its record is a temporary area of the program. Nothing but `ACCEPT` sees it.
- It is closed until the first `ACCEPT` of the run unit, then open for `INPUT` to the end of the run. `CANCEL` leaves it open, as other `EXTERNAL` files.

## Steps

1. If the file is not open: `OPEN INPUT`, with the mapping of external names and the sharing of the other files of the program. A status other than 0x ends the run, as the file has no `FILE STATUS` and no declarative.
2. Read records until the item is full. Each fills as many characters as the record has; what is left of the last one is dropped.
3. At the end of the file (status 1x, or 46 after it): the point `UDI078`. A part record at the end (9/018) is a status other than 0x and ends the run.
4. Only then the item changes in the interpreter; in compiled programs each record is put in as it comes, which nobody can see, as the run ends or goes on with the same bytes.

## Decisions

- It is a file of the file layer, not a reader of its own: "transformed into READ statements" (HRCDRHCDIR3O). Short and long lines, the last record, conversion of `L` with `CHARSET"EBCDIC"`, mapping and locks are then those of `READ`.
- A longer item asks for more data and a shorter one ignores the rest: format 1 of `ACCEPT` (HRLHLHPDF801).
- The defaults are `SYSIN`, 80 and `L` (HRCDRHCDIR3O).
- A line longer than the record is by release, the rule `run.files.longer-in-indd-outdd` (`File::cuts_longer`). In Object COBOL 4.1 the rest is dropped: the default settings of `INDD` are those of `SYSIN`, for whose files "Larger records are truncated to these maximums" (cyadir). The pages of Net Express 3.0 and Server Express 2.0 and later have neither `SYSIN` nor the sentence, so there it is what `READ` makes of such a line, a refusal. COBOL 3.2 has neither directive, only `SYSIN` (system-reference-2-30 and 2-44 of COBOL for UNIX, MPE/iX 5.0), so before Object COBOL 4.1 `INDD` is refused as no directive (`directives/MF.toml`).
- A pointer, a reference to an object and a bit item get no characters: they would become an address, the number of an object or bits. They are refused as in each statement which cannot have them, before `ACCEPT` looks at the kind of the item.
- `EXIT PROGRAM` with `RM` closes the files of the program. No page tells whether external ones are among them, so a program which has both is refused, as one with an `EXTERNAL` file which has a `SELECT`. It is looked at when the whole program is lowered, as the `ACCEPT` can come after the `EXIT PROGRAM`.
- Programs which give the same name another length or kind are refused at the `CALL`, as `EXTERNAL` files whose descriptions differ (HRLHLHPDF409).
- The end of the file is a point and not an ordinary end: no page tells it, and the value of the item would be a guess.
- Ruled out: `FD` and `SELECT` made in the source tree. Every analysis would show a file which the program does not have.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| the end of the file | `accept_at_end` in cobaltite-runtime, `CobolFile.accept` | `UDI078` |
| `R` in ASCII and `L` in EBCDIC with `CHARSET"EBCDIC"` up to level 12 | `file_of_directive` of cobaltite-ir | none |
| `COMP`, floating-point, DBCS and national items | `accept` of cobaltite-ir, as without `INDD` | none |
| pointers, references to objects, bit items | where the item is looked up in cobaltite-ir (`place` in `operands.rs`), as in other statements | none |
| `EXIT PROGRAM` with `RM` | the end of `program` in `lower.rs` of cobaltite-ir | none |
| lines (`L`) where the rules do not tell the platform | the file layer, as for `READ`, at the first `ACCEPT` which is executed | none |
| a line longer than its record, from Net Express 3.0 and Server Express 2.0 on | the file layer, as for `READ` | none |
| another description in a called program | `externals.rs` of cobaltite-ir | none |

## Known limits

- An `ACCEPT` at the end of the file which the program could handle: not yet, as no page tells how.
