# DISPLAY to the file of OUTDD (Micro Focus)

Cases: [cases/mf-outdd.tsv](cases/mf-outdd.tsv). For users: [DISPLAY to the file of OUTDD](../docs/dialects/compatibility/option-effects.md#display-to-the-file-of-outdd) and [the guide](../docs/using/directives.md#dialects-of-the-mainframe).

## Purpose and limits

`OUTDD` makes each `DISPLAY` of format 1 without `UPON`, or upon `SYSOUT` or its mnemonic-name, a `WRITE` to "the file with the specified external name" (HRCDRHCDIR4Z). Only Micro Focus has it; the dialects of the mainframe set it ([mf-mainframe-dialects.md](mf-mainframe-dialects.md)). `EXHIBIT`, which the page names too, writes its line in the same way ([mf-statements.md](mf-statements.md)). The output of `TRACE` is not executed with or without it.

## Parts

| Part | What it does | Used by |
| --- | --- | --- |
| `StatementFile` in `options/mf.rs` of cobaltite-rules | the parts of the directive, as for `INDD` | IR |
| `output_file` and `file_of_directive` in cobaltite-ir | the file as one more file of the program, and how many characters of the text a record gets: `Operation::Display { file }` | run, compiled programs, Java |
| `Displayed` in `statements.rs` of cobaltite-runtime, in each `Connection` | the text of `WITH NO ADVANCING` which is not written yet; cuts the text into records | run and compiled programs |
| `display_in_file` in cobaltite-interp, `cbl_display_file` in cobaltite-native | opens the file and writes the records through the file layer | run; compiled programs |
| `end_displayed` in both | the text which is left at the end of the run | run; compiled programs |
| `CobolFile.display` and `endDisplayed` | the same in Java | Java |

## Data and states

- The file is `EXTERNAL` under a key with a space (`OUTDD SYSOUT`), which no name in a program can be. It is optional, so the first `DISPLAY` makes it.
- It is closed until the first `DISPLAY` of the run unit, then open for `EXTEND` to the end of the run. `CANCEL` leaves it open.
- The text which waits belongs to the file and not to the program, so that a called program goes on in the same line.

## Steps

1. If the file is not open: `OPEN EXTEND`, with the mapping of external names and the sharing of the other files of the program. A status other than 0x ends the run.
2. The text of the operands comes behind what waits. With `NO ADVANCING` nothing more is done.
3. The text is cut into records, at least one, each filled with spaces, and each is a `WRITE`. In `L` the file layer drops the spaces at the end and converts EBCDIC to ASCII.
4. At the end of the run, before the files are closed: if text still waits, the point `UDI079`, by the policy of the program which displayed it last. After an error of the run the text is treated alike: what is not written is told on a line before that error (`tell_lost_text`, `close_after_failure`, `closeAllAfterError`).

## Decisions

- Long text goes on in the next record: "continued in the following lines" (HRLHLHPDF80D), and articles 11694 and 20479 of community.rocketsoftware.com, which are on Server Express 4.0 SP1. In Object COBOL 4.1 it is cut: the default settings of `OUTDD` are those of `SYSIN`, for whose files "Larger records are truncated to these maximums" (cyadir). The pages of Net Express 3.0 and Server Express 2.0 and later have neither `SYSIN` nor the sentence. The rule is `run.files.longer-in-indd-outdd` (`File::cuts_longer`). With `NO ADVANCING` the text of the whole line is cut. COBOL 3.2 has neither directive, only `SYSIN` (system-reference-2-30 and 2-44 of COBOL for UNIX, MPE/iX 5.0), so before Object COBOL 4.1 `OUTDD` is refused as no directive (`directives/MF.toml`).
- `SHARE-OUTDD` lets several threads write to the file, which without it have an error of a lock (HRCDRHCDIR82). A program has one thread here, so it has no effect. Another run is no thread: it gets the status 9/065 with it too.
- `EXIT PROGRAM` with `RM` is refused as with `INDD` ([mf-indd.md](mf-indd.md#decisions)).
- The file is extended and not made anew: articles 10431 and 20953 tell that it grows from run to run.
- The defaults are `SYSOUT`, 132 and `L` (HRCDRHCDIR4Z). The page has 121 for `R`, which cannot be given without a length.
- `R` is a point: 120 characters of the text in a record of 121 are told (article 11694), but not what the other byte is and where. Refused at the `DISPLAY` before anything runs, so that a program does not write a file which another one reads wrongly.
- A line which is not ended is a point of the end of the run and not of the statement: most programs end the line later. The message has the text, as it is nowhere else.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| records of `R` | `output_file` of cobaltite-ir | `UDI030` |
| a line which no `DISPLAY` ended at the end of the run | `Displayed::at_end` in cobaltite-runtime, `CobolFile.endDisplayed` | `UDI079` |
| `R` in ASCII and `L` in EBCDIC with `CHARSET"EBCDIC"` up to level 12 | `file_of_directive` of cobaltite-ir | none |
| `EXIT PROGRAM` with `RM` | the end of `program` in `lower.rs` of cobaltite-ir | none |
| lines (`L`) where the rules do not tell the platform | the file layer, as for `WRITE`, at the first `DISPLAY` which is executed | none |
| another description in a called program | `externals.rs` of cobaltite-ir | none |

## Known limits

- `READY TRACE` with `TRACE`: not yet, as without `OUTDD`.
- A character of more than one byte can be cut at the end of a record, as records are told in bytes.
