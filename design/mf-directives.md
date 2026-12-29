# Directives of Micro Focus which change a run

Cases: [cases/mf-directives.tsv](cases/mf-directives.tsv). For users: [directives](../docs/using/directives.md) and [what is done with each directive](../docs/dialects/compatibility/option-effects.md).

## Purpose and limits

Each directive which changes what a program does, with each of its values: what it does, where it may stand, for which programs it holds, and what a later directive does to it. The directives only a dialect of the mainframe needs are in [their own area](mf-mainframe-dialects.md), record locks between two runs in [files between runs](files-between-runs.md), and what a `CALL` does in [calls](calls.md).

## Parts

| Part | What it does | Used by |
| --- | --- | --- |
| `crates/cobaltite-rules/directives/MF.toml` | each directive: its page, its forms, the place where its page lets `$SET` have it, the releases which have it, and its rules or setting | all commands |
| `crates/cobaltite-rules/directive-sets/MF.toml` | the lists of `DIALECT` | all commands |
| `crates/cobaltite-rules/rules/MF-run.toml` | what holds without a directive | all commands |
| `options/reading.rs`, `options/mf.rs`, `options/settings.rs` of cobaltite-rules | from the text to `Effect`, from `Effect` to `Settings` and rules | all commands |
| cobaltite-ir | the program with its settings, and the refusals | run, compiled programs, Java |

## Data and states

- `Settings`: what the directives before a program have set. Each program has its own copy, so the called program keeps its settings in the run of another one.
- The place of a directive in `$SET`: `first-line` and `initial` (before the first line of code of the source), `any`.
- A form of `MF.toml` has a rule, a setting, `nothing` (accepted, and changes nothing here), `refused`, or `unsettled` with the point of [unspecified behaviour](../docs/unspecified-behaviour.md).

## Steps

1. `cobol.dir`, then the options of the command, then `$SET` lines in their order. A later directive sets what an earlier one has set (HRCDRHCDIR0X, VC 11.0 ja).
2. A directive which sets others "at once" does so at its place, so that a later one can set them again: `RM`, `NORM`, `MS`, `XOPEN`, `P64`. One which sets them "at the end" cannot be overridden: `CHARSET"EBCDIC"` sets `SIGN"EBCDIC"` and `NATIVE"EBCDIC"` (HRCDRHCDIR1T), and `ODOOSVS` sets `ODOSLIDE`.
3. Where a program starts, the settings which hold then are those of the program. What follows in the source holds for the programs behind it.
4. Another source of the same run starts from the settings of the command.

## Decisions

- A directive whose page has it before the first line of code is refused behind it, also between two programs of a source (HRCDRHCDIR0X).
- `RECURSECHECK` and its `NO` are the same here: a program which is not recursive is not called again while it runs, as only a `LOCAL-STORAGE SECTION` allows it (HRLHLHPDF306). HRCDRHCDIR9I (VC 11.0 ja) has the error 166 only with `RECURSECHECK`, so without it this is a refusal of ours, not the error of the page. The message does not have the number 166.
- Subscripts with `BOUND`, `NOBOUND`, `BOUNDOPT` and `CHECK`: [tables-sort.md](tables-sort.md).
- `STICKY-LINKAGE"1"` unlinks the parameters of the entry point which is called: a call of an `ENTRY` without `USING` leaves those of the header (HRCDRHCDIR6S). A link to a copy, from `BY CONTENT`, is not kept: `run` refuses the call which would use it, compiled code and Java refuse a program which a copy can reach (`keep_links_to_copies`: through programs which pass it on, and by any `CALL` whose name is in an item).
- `BLANK WHEN ZERO` in a PICTURE with `*` is an error with `NOBWZSTAR`: the page of VC 11.0 says that the clause is not valid, and COBOL for UNIX 5.0 that it is rejected (system-reference-2-33).

## Refusals

| What | Where |
| --- | --- |
| a directive in the code whose page allows it anywhere, as `APOST`, `ASSIGN`, `FDCLEAR`, `FP-ROUNDING`, `IGNOREEXEC` and `ZEROLENGTHFALSE`: valid code, so a defect | `options/settings.rs` of cobaltite-rules |
| division by zero without `SIZE ERROR` with `CHECKDIV`, `"ANSI"`, `"ISO2002"` and `NO`: the program goes on with a result which HRCDRHCDIR1U (VC 11.0 ja) leaves open | when it is executed |
| `DISPLAY"CRT"` without a screen, `NOANS85`, letters in a number with `HOST-NUMMOVE`, a line longer than `REPORT-LINE`, and a second call of a program which is not `RECURSIVE` | cobaltite-ir, and when it is executed |
| a value whose effect no page settles, with its point | `MF.toml`, `unsettled` |
| `READY TRACE` with `TRACE` | cobaltite-ir |

## Known limits

- The settings of a program are those before it. A directive which counts for a part of a program is not yet carried out, except for the few whose clauses are read one by one (`ASSIGN-PRINTER`, `PRINT-EXT`, `WRITETHROUGH`).
- `COMP-6`, `MFSYNC` and `ACUSYNC`: not yet, as the layout of their items is not made.
- What a page gives a result for and is refused here is a `defect` in the table: `FP-ROUNDING` with a floating-point receiver or sender (HRCDRHCDIR8R), `DE-EDIT` (HRCDRHCDIR2K), `NATIVE"EBCDIC"` alone, `ODOOSVS`, `IDENTIFIERLEN"30"`, and `OPEN EXTEND` of a missing file with `NOOPTIONAL-FILE` (BKCGCGRMCIS002F015, ED 2.3 U1 ja).
- `RETURN-CODE` has 4 bytes without `RTNCODE-SIZE`, as with `NOP64`. `P64` is not the default here on any system.
- The rows with the state `defect` are what differs from the page. Those with `yes` for `run` are wrong only in Java: `OLDNEXTSENTENCE` has no effect there.
- `BINLIT"NUMERIC"`, the default (GUID-9B910ADC, VC 11.0 ja), `ACUSYNC` (GUID-363C40C7, VC 11.0 ja) and `CURRENT-DATE` as `DDMMYY` or, by default, `MMDDYY` (HRCDRHCDIR2C, VC 11.0 ja): the page gives the result, and it is refused here, so `defect`.
- The message of a division by zero does not have the error number 048 of `CHECKDIV`, and that of a record used before `OPEN` with `HOSTFD` names both numbers of its page, 203 and 114.
- Java stops with words of its own at a division by zero, at a subscript outside its table and at a reference modification outside its item (`told-java` in the cases); the place and the status are the same.
- Refused in Java, not yet, as its translation does not have them; the row names which:
  - data: `COMP` items which hold what their bytes do (`NOTRUNC`), `COMP"UNPACKED"`, EBCDIC, signs other than those of `SIGN"ASCII"`, DBCS characters, an item behind an `OCCURS DEPENDING ON` which is not at the end, a constant compared with a text of unknown length, `MOVE` between items which can overlap;
  - control: `PERFORM-TYPE` other than `"MF"`, a program which can be called again before it came back, `LINKAGE SECTION` records which each call unlinks, `SWITCH-TYPE` in a run with several programs, a program with parameters which starts the run;
  - the rest: `DISPLAY` on the screen, `SPZERO`, `READY TRACE`, an indexed file with `NOKEYCHECK`, `DIALECT"ENTCOBOL"`.
- `MAPNAME` and `RTNCODE-TYPE"COMP5"` are for native code only, so Java refuses them.
- `SPZERO`, and `SWITCH-TYPE` in a run with several programs, are not yet in compiled programs either: only the interpreter has them.
