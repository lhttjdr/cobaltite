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
- `Program::assigned`: the settings at the `SELECT` clauses and the names in `ASSIGN`, where they differ from those of the program (`ASSIGN`, `ASSIGN-PRINTER`, `PRINT-EXT`, `WRITETHROUGH`, `FDCLEAR`, `FILETYPE`, `IDXFORMAT`, `KEYCHECK`).
- `Program::turned`, read by `settings_at`: the settings at the statements, data descriptions, `FD` entries, names of paragraphs and sections, and `PROCEDURE DIVISION` headers after the first directive in the program which changes a setting. The directives which count so are `COUNTS_BY_PLACE` in `options/mf.rs`; every other one with `any` that changes something is refused within a program. `SWITCH-TYPE` and `REMAINDER` are one for the program: before its first statement they are taken for all of it. `SPZERO`, `DBSPACE`, `BINLIT` and `LEVEL78-PREC` have sets of their own. `IGNOREEXEC` is done by the parser.
- `Subscript::within` of the IR ([tables-sort.md](tables-sort.md)) starts 4 bytes earlier with `RDW`, for a table at the start of the record of a file which has a length before it (`Lowerer::record_word`).
- `File::record_word`: the 4 bytes before the record area with `RDW`, which `READ` fills.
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
- `COMP-6"1"` keeps its usage and has bytes of its own (`size_of`, `null_byte_before` in `storage.rs`): up to 10 digits the number fills the bytes of RM/COBOL, from 11 digits on a null byte is before it, which is no part of the item (compatibility-guide-32, HP MPE/iX 5.0). The lowering sets that byte at the start, also in the records of files, where a record over it has it too, as they are implicit redefinitions (HRLHLHPDF40K, FILES-871), and in `EXTERNAL` records (CALLS-649). A redefinition of the item alone starts where the item does and has no byte of its own; one of its group has it as the group has.
- `BINLIT"NUMERIC"`: a `b""` literal is lowered as the number it is, wherever a numeric literal is taken (`number_value`), so no back end knows the form. With `BINLIT"BOOLEAN"` it is a text of `0` and `1`.
- `ACUSYNC` is a setting too. The boundary of a binary item is 2, 4 or 8 by its bytes (BKRFRFDATAS046), that of a group the largest in it, and its length a multiple of that (`boundary_by_acusync` in `layout.rs`). `NOIBMCOMP` does not switch it off, as the directive `ACU` sets `ACUSYNC` and leaves `NOIBMCOMP` (GUID-338E190E).
- `CURRENT-DATE` is taken at each `MOVE` by the last directive before it. The register is lowered as a function without arguments (`DateRegister`), so `run`, compiled code and Java read the clock when the `MOVE` is executed.
- `MFSYNC` is a setting and not a rule of the storage, so that `IBMCOMP` and `NOIBMCOMP` before or after it do not take it back.

## Refusals

| What | Where |
| --- | --- |
| division by zero without `SIZE ERROR` with `CHECKDIV`, `"ANSI"`, `"ISO2002"` and `NO`: the program goes on with a result which HRCDRHCDIR1U (VC 11.0 ja) leaves open | when it is executed |
| `DISPLAY"CRT"` without a screen, `NOANS85`, letters in a number with `HOST-NUMMOVE`, a line longer than `REPORT-LINE`, and a second call of a program which is not `RECURSIVE` | cobaltite-ir, and when it is executed |
| a directive behind the place which its page has; `CASE`, `FLAG`, `FLAGAS`, `SAA`, `OOCTRL` and `P64` within a program | `options/settings.rs` of cobaltite-rules |
| `SWITCH-TYPE` and `REMAINDER` behind the first statement | `options.rs` of cobaltite-semantics |
| `READ` statements for one file with `RETRYLOCK` and with `NORETRYLOCK` | `declaratives.rs` of cobaltite-ir |
| `OPEN`, `SORT` and `MERGE` of an indexed file with another format, or `KEYCHECK` in place of `NOKEYCHECK`, than at its `SELECT`, and `FILE STATUS` with `FILETYPE"21"` after the `SELECT` | `files.rs` of cobaltite-ir |
| `COMP-6"1"` with more than 18 digits, or from 11 digits on with `OCCURS`, as the record of a file, or as a redefinition of another kind of item, and a group which starts with such an item and redefines one alone; `COMP-6"3"` with `S`; `MFSYNC` with an item not of 1, 2, 4 or 8 bytes, or `"2"` and `"4"` with `IBMCOMP`; with `ACUSYNC`, an item with `SYNC` of more than 8 bytes or above the value of `MFSYNC`, or beside `OCCURS DEPENDING ON`, or which redefines an item that is not on its boundary (`UDI081`) | `layout.rs` of cobaltite-semantics, `lower.rs` of cobaltite-ir |
| subscript 0 with `RDW` where no length is before the table, as the file has none or the table is not at the start of the record; pointers which go up or down with `RDW` | `lower.rs`, `pointers.rs` of cobaltite-ir |
| a value whose effect no page settles, with its point | `MF.toml`, `unsettled` |
| a `b""` literal which is a number where its digits count, or with more than 64 of them (`UDI083`) | `bits.rs` of cobaltite-ir |
| the register `CURRENT-DATE` elsewhere than as the sending area of a `MOVE`, and with years of four digits (`UDI082`) | `registers.rs` of cobaltite-ir |
| `READY TRACE` with `TRACE` | cobaltite-ir |

## Known limits

- What a page gives a result for and is refused here is a `defect` in the table: `NATIVE"EBCDIC"` alone, and `ODOOSVS`; and within a program `CASE`, `FLAG`, `FLAGAS`, `SAA`, `OOCTRL`, `SWITCH-TYPE` and `REMAINDER` behind the first statement, and a mixed `RETRYLOCK`.
- `RETURN-CODE` has 4 bytes without `RTNCODE-SIZE`, as with `NOP64`. With `platform = "unix"` `P64` is the default ([mf-p64.md](mf-p64.md)).
- The rows with the state `defect` are what differs from the page.
- The message of a division by zero does not have the error number 048 of `CHECKDIV`, and that of a record used before `OPEN` with `HOSTFD` names both numbers of its page, 203 and 114.
- Java stops with the words of run at a division by zero, at a subscript outside its table and at a reference modification outside its item: `Cobol.told` makes them of the exception of the Java library, with the name of the item from `COBOL_SUBSCRIPTS`. The place and the status are the same.
- Refused in Java, not yet, as its translation does not have them; the row names which:
  - data: `COMP` items which hold what their bytes do (`NOTRUNC`), `COMP"UNPACKED"`, EBCDIC, signs other than those of `SIGN"ASCII"`, DBCS characters, an item behind an `OCCURS DEPENDING ON` which is not at the end, a constant compared with a text of unknown length, `MOVE` between items which can overlap;
  - control: `PERFORM-TYPE` other than `"MF"` in a program with `DECLARATIVES`, `ENTRY` or parameterized sections, or where a `PERFORM` comes back after the one it was executed in, a program which can be called again before it came back, `LINKAGE SECTION` records which each call unlinks, `SWITCH-TYPE` in a run with several programs, the command line as the parameters of the first program (`COMMAND-LINE-LINKAGE`);
  - the rest: `DISPLAY` on the screen, `SPZERO`, `READY TRACE`, `DIALECT"ENTCOBOL"`.
- `MAPNAME` and `RTNCODE-TYPE"COMP5"` are for native code only, so Java refuses them.
- `SPZERO`, and `SWITCH-TYPE` in a run with several programs, are not yet in compiled programs either: only the interpreter has them.
- `RDW` in Java: not yet. Subscript 0 is not translated, and Java stops where an item leads there, with a message which names RDW.
- An unsigned `COMP` item with `COMP"PACKED"`: not yet, though its form is that of `COMP-6`.
