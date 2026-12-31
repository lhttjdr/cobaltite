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
- `Program::turned`, read by `settings_at`: the settings at the statements, data descriptions, `FD` entries, names of paragraphs and sections, and `PROCEDURE DIVISION` headers after the first directive in the program which changes a setting. The directives which count so are `COUNTS_BY_PLACE` in `options/mf.rs`; every other one with `any` that changes something is refused within a program. [`REMAINDER`, `RETRYLOCK` and `SWITCH-TYPE`](#remainder-retrylock-and-switch-type-between-statements) are among them. `SPZERO`, `DBSPACE`, `BINLIT` and `LEVEL78-PREC` have sets of their own. `IGNOREEXEC` is done by the parser.
- `Subscript::within` of the IR ([tables-sort.md](tables-sort.md)) starts 4 bytes earlier with `RDW`, for a table at the start of the record of a file which has a length before it (`Lowerer::record_word`).
- `File::record_word`: the 4 bytes before the record area with `RDW`, which `READ` fills.
- A form of `MF.toml` has a rule, a setting, `nothing` (accepted, and changes nothing here), `refused`, or `unsettled` with the point of [unspecified behaviour](../docs/unspecified-behaviour.md).

## Steps

1. `cobol.dir`, then the options of the command, then `$SET` lines in their order. A later directive sets what an earlier one has set (HRCDRHCDIR0X, VC 11.0 ja).
2. A directive which sets others "at once" does so at its place, so that a later one can set them again: `RM`, `NORM`, `MS`, `XOPEN`, `P64`. One which sets them "at the end" cannot be overridden: `CHARSET"EBCDIC"` sets `SIGN"EBCDIC"` and `NATIVE"EBCDIC"` (HRCDRHCDIR1T), and `ODOOSVS` sets `ODOSLIDE`.
3. Where a program starts, the settings which hold then are those of the program. What follows in the source holds for the programs behind it.
4. Another source of the same run starts from the settings of the command.

## REMAINDER, RETRYLOCK and SWITCH-TYPE between statements

**Each statement goes by the last directive before it in the source** (HHBUCHCOMP08: a directive in a `$SET` behind the first ones holds for what is compiled after it; `$SET: Any` on the three pages). `of_unit` of `semantics/src/options.rs` has no rule for these three: `turned` gets the settings after each directive, and the lowering asks `settings_at` with the node of the statement. `before_statements` and the refusal behind the first statement go. A contained program and the next program of the source start with what holds there, as for each directive of `COUNTS_BY_PLACE`, which gets the two names.

### REMAINDER: the operation has the rule

- `Operation::Divide` gets `of_stored: bool`: the remainder is computed with the quotient as its item has it. `Lowerer::divide` sets it from the rules of `settings_at(s)`, and takes the two questions of `statements.rs` (a quotient which holds more than its picture; `P` in the quotient, `UAR025`) from there too. For every other dialect it is that of the program, as `turned` is empty.
- **No reader asks the rules of the program any more**, and `Rules::remainder_of_stored_quotient` is asked in `Lowerer::divide` alone:

| Reader | What it does |
| --- | --- |
| `interp/src/lib.rs`, the operation and `divide` | takes the field |
| `llvm/src/emit.rs` | gives it as a last argument `i1` to `cbl_limited_division` and `cbl_remainder` |
| `native/src/lib.rs`, these two | the argument `of_stored: bool` in place of `ctx.rules(program)`; `program` stays for the other rules |
| `java/src/statements.rs`, `divide_numbers`, `quotient_for_remainder`, and `divide_by_store` | the field as a parameter from each arm with `Operation::Divide`; `divide_of_acos` too |
| `ir/src/show.rs` | ` remainder of the stored quotient` or ` of the whole quotient` behind the operation only where it differs from the rule of the program, so that the text of other programs stays |
| every match on `Operation::Divide` in `ir` and `java` which lists the fields without `..` (`checks.rs`, `when.rs`) | names it, as `of_stored: _` |

### RETRYLOCK: the READ has it

- **Two parts, each where it is known.** The directive is of the `READ`: `Operation::Read` gets `retries: bool`, which is `retries_locks` of `settings_at` of the statement, also for a `READ` of a file of a program around it. The condition with `FILE STATUS`, `USE` and `RM` is of the file, as now: `RecordLocks::retries` becomes `lets_retry`, set in `assign_declaratives` by `Settings::lets_reads_repeat(file.status.is_some(), is_declared)`, which is `repeats_reads` without `retries_locks`. A `READ` repeats if both are true. The refusal of two kinds in one program goes.
- `with_phrase(lock, retries)` of `files.rs` and `keyed.rs` keeps the word of the `READ` beside its phrase for the time of the `READ`; `read_locking` and `cbl_read` (one more `i1`) get it. In Java `reading(ReadLock.X, true)`, written also where the phrase is `NONE` and `retries` is true. After the `READ` both are taken back, so `START`, `REWRITE`, `DELETE`, `SORT` and `RETURN` never wait by it.
- One function in each runtime answers `phrase == Wait || retries && lets_retry`: `files.rs` `after_reading`; `keyed.rs` `waiting_possible` and `give` (twice); `CobolFile.java` two places, `KeyedFile.java` three.

### SWITCH-TYPE: one kind for a program

- A program of a run has switches of its own or those of the run unit, not both. So the lowering takes the kind from the statements which use a switch: `switch_kind(node)` is called where `Operation::Switch` is made (`statements.rs`) and where `Condition::Switch` is made (`environment.rs`). It keeps the pair (`own_switches`, `iso_switches`) of `settings_at` for the first one, with its node, and gives an error for a later one with another pair. `Program::own_switches` and `iso_switches` are that pair, or that of the settings of the program where no statement uses a switch.
- **On one side of the directive all uses have one kind, so the program runs**, also with the directive behind them, before them, or without any use. That is what the page says for each of them.
- **On both sides it is refused, not yet**, before anything runs, in run, compiled programs and Java, and told by `check --for`: `not supported: ON1 with SWITCH-TYPE"2", as S1 in line 9 is used with SWITCH-TYPE"1": a program has one kind of switches here (HRCDRHCDIR6V, HHBUCHCOMP08); write the $SET before the first statement which uses a switch, or behind the last`. By the pages each statement would have the kind of its place, so it is no point of unspecified behaviour. `SWITCH-TYPE` without its value names the default, `"1"`.
- Each program asks for itself: a contained or called program can have the other kind (MDR-092, MDR-093).

## Where a directive can stand

**One table says it for every directive: `page` and `set` in `directives/MF.toml`.** Nothing in the code names one of them.

| `$SET` on the page | `set` | A directive behind the first line of code |
| --- | --- | --- |
| 最初の行, Initial | `first-line` | refused, also where it changes nothing: `late_initial`, with the page and its word |
| 初期, Initial | `initial` | the same |
| 不可, なし, No | `never` | anywhere in the source, also before the program: one which changes nothing is taken, and check (a remark) and lint (a warning, `PRT003`) tell it; one which changes something is refused |
| 任意, どこでも可, Any | `any` | taken from its place on, or refused as not yet |

- **The first line of code counts for "Initial"** (HRCDRHCDIR0X; HHBUCHCOMP08: before every line of the source file but other `$SET` lines), so between two programs it is late too.
- **`never` in general** (`apply_passing` of `settings.rs`): the test which ARITHMETIC has, `does_same`, is asked for each directive with `never` whose form is not refused by itself. `InSource::Never` gets an `Option` as the others have, and `place` of `directive_files.rs` asks for a `page` or a `set-why` with `never` too (until now a `set-why`; its message changes with it). Without `set-why` the text is `its page does not let it be in $SET (<page>)`, by `page_of`, as `late_initial` makes its own. ARITHMETIC and INTLEVEL keep their texts and conditions. The warning: `the directive INT"x" in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR3R): leave it out, or give it with --directives`.
- A form with `refused` in the table stays refused with its own words (`REWRITELS`, `COBOLDIR`, `CICSECM`, `COPYPATH`, `WB`, `LNKALIGN`).
- What another directive sets, as `DIALECT` does, does not count; nor does `cobol.dir` or `--directives`.
- **Entries to add**, by the pages of each edition from 2.1 to 12.0, which agree for each of them, and for those of Server Express and Object COBOL by cyadir:
  - `first-line`: ACU GUID-338E190E, ACUOPT GUID-3597A3CB, ACUSYNC GUID-363C40C7, ACUUNDERSCORE GUID-EBF6F038, CHECKREFMOD GUID-874F9C72, COMMAND-LINE-LINKAGE GUID-5C6BEF2F, COMP1 GUID-45C29E5B, COMP2 GUID-01D331BD, COPYSEARCH GUID-FBE3DF53, DISPLAYAT GUID-3EEF8A6D, DPC-IN-DATA GUID-CBAA6E54, HOSTRW GUID-AD0BD38F, ILCUTPREFIX GUID-C3288F92, ILOPTIMIZEDATA GUID-E7281B1E, ILSMARTLINKAGE GUID-220FB407, ILSMARTSERIAL GUID-6D647352, INIT-BY-TYPE GUID-FC6FFD2F, INITIAL GUID-757FB533, INITPTR GUID-71314EC2, JAVA-CALLABLE GUID-33E808B1, JAVAGENPROGS GUID-3AE8EA6C, JAVAGENSTRG GUID-5CF2C49C, JAVAOUTPUTPATH GUID-800119FA, JAVAPACKAGENAME GUID-9068EB4A, JVMTARGET GUID-8161C854, MAINFRAME-FLOATING-POINT GUID-1A961A27, MANAGED-FNC-PARAM-BY GUID-3D585817, METHODDEFAULT GUID-DEF6AB39, RMFILEERRORS GUID-E8684D0C, RUNTIME-ENCODING GUID-12D27CD2, SIGNDISCARD GUID-FC4EC52A, SORTTYPE GUID-F509BF2B, XMLPARSE GUID-958A71F1.
  - `initial`: CALLMCS HRCDRHCDIR1O, COLLECTION GUID-05F16B25, COMP5-BYTE-ORDER HRCDRHCDIRCD, COMS85 HRCDRHCDIR22, EBC-COL-SEQ GUID-AFB39961, FASTINIT GUID-4ADDAE29, GNTLITLINKSTD GUID-941DC9BB, HOSTSIGNS HRCDRHCDIR3K, ILSMARTRESTRICT GUID-29164C36, ILSTRINGLOAD GUID-9EC23537, JVMDECIMAL GUID-49876D96, NATIONAL GUID-485FD903, NUMPROC GUID-BF6AE898, RTNCODE-TYPE GUID-A34A0AD2, SYNC ucu1742953136427, TRUNCALLNAME HRCDRHCDIR99.
  - `never`: COBIDY HRCDRHCDIR1X, CONFIRM HRCDRHCDIR23, COPYLBR HRCDRHCDIR28, DATE HRCDRHCDIR2G, ECHOALL HRCDRHCDIR2V, ERRLIST HRCDRHCDIR2Y, FCD3 HRCDRHCDIR8P, FLAGSINEDIT HRCDRHCDIR3D, IDYSRCPATH HRCDRHCDIRCB, INT HRCDRHCDIR3R, LNKALIGN HRCDRHCDIR48, PREPLIST HRCDRHCDIR55, PROFILE HRCDRHCDIR59, REFNO HRCDRHCDIR5K, TIME HRCDRHCDIR70, VERBOSE HRCDRHCDIR75, WB HRCDRHCDIR78, WB2 HRCDRHCDIR79, WB3 HRCDRHCDIR7A.
- `SYNC` has a page in 12.0 alone; the entry holds for the releases which have the directive.
- **REMAINDER of Server Express**: `Initial`, and `"2"` by default, in cyadir of 1.0, 2.0, 2.0.11, 2.2, 4.0 SP2, 5.0 and 5.1; `Any` and `"1"` from REUZE Developer 6.0d and 2.1 on. `since."SX-2.0" = { set = "initial", set-why = "remainder-of-server-express", default = "REMAINDER\"2\"" }`, which holds for all releases of that line, as the later ones come from Net Express. `Settings::new` sets `run.remainder` by `default_form("REMAINDER", …)` where the rule is the built-in one (`is_built_in`). The books of Net Express 3.0 to 5.1 here have no page of the directive, so they keep `"1"` and `any`; Object COBOL 4.1 does not have it.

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
| statements which use a switch on both sides of a `SWITCH-TYPE` with another value: not yet | `switch_kind` of cobaltite-ir |
| `OPEN`, `SORT` and `MERGE` of an indexed file with another format, or `KEYCHECK` in place of `NOKEYCHECK`, than at its `SELECT`, and `FILE STATUS` with `FILETYPE"21"` after the `SELECT` | `files.rs` of cobaltite-ir |
| `COMP-6"1"` with more than 18 digits, or from 11 digits on with `OCCURS`, as the record of a file, or as a redefinition of another kind of item, and a group which starts with such an item and redefines one alone; `COMP-6"3"` with `S`; `MFSYNC` with an item not of 1, 2, 4 or 8 bytes, or `"2"` and `"4"` with `IBMCOMP`; with `ACUSYNC`, an item with `SYNC` of more than 8 bytes or above the value of `MFSYNC`, or beside `OCCURS DEPENDING ON`, or which redefines an item that is not on its boundary (`UDI081`) | `layout.rs` of cobaltite-semantics, `lower.rs` of cobaltite-ir |
| subscript 0 with `RDW` where no length is before the table, as the file has none or the table is not at the start of the record; pointers which go up or down with `RDW` | `lower.rs`, `pointers.rs` of cobaltite-ir |
| a value whose effect no page settles, with its point | `MF.toml`, `unsettled` |
| a `b""` literal which is a number where its digits count, or with more than 64 of them (`UDI083`) | `bits.rs` of cobaltite-ir |
| the register `CURRENT-DATE` elsewhere than as the sending area of a `MOVE`, and with years of four digits (`UDI082`) | `registers.rs` of cobaltite-ir |
| `READY TRACE` with `TRACE` | cobaltite-ir |

## Known limits

- What a page gives a result for and is refused here is a `defect` in the table: `ODOOSVS`; and within a program `CASE`, `FLAG`, `FLAGAS`, `SAA`, `OOCTRL`, and `SWITCH-TYPE` between two uses of a switch.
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
