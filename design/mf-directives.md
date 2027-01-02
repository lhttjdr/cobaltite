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
- The place of a directive in `$SET`: `first-line` and `initial` (before the first line of code of the source), `any`, `never`; a form of a directive may have its own place (`LIST"…"`, `LIST()`), and the place differs by release where the pages differ (`JVMCLASSPATH`).
- `Program::assigned`: the settings at the `SELECT` clauses and the names in `ASSIGN`, where they differ from those of the program (`ASSIGN`, `ASSIGN-PRINTER`, `PRINT-EXT`, `WRITETHROUGH`, `FDCLEAR`, `FILETYPE`, `IDXFORMAT`, `KEYCHECK`).
- `Program::turned`, read by `settings_at`: the settings at the statements, data descriptions, `FD` entries, names of paragraphs and sections, and `PROCEDURE DIVISION` headers after the first directive in the program which changes a setting. The directives which count so are `COUNTS_BY_PLACE` in `options/mf.rs`; every other one with `any` that changes something is refused within a program. [`REMAINDER` and `SWITCH-TYPE`](#remainder-and-switch-type-between-statements) are among them. `SPZERO`, `DBSPACE`, `BINLIT` and `LEVEL78-PREC` have sets of their own. `IGNOREEXEC` is done by the parser.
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

## REMAINDER, SWITCH-TYPE and RETRYLOCK between statements

**Each statement goes by the last directive before it in the source** (HHBUCHCOMP08: a directive in a `$SET` behind the first ones holds for what is compiled after it; `$SET: Any` on both pages). `of_unit` of `semantics/src/options.rs` has no rule for them: `turned` gets the settings after each directive, and the lowering asks `settings_at` with the node of the statement. A contained program and the next program of the source start with what holds there, as for each directive of `COUNTS_BY_PLACE`, which has the two names.

### REMAINDER: the operation has the rule

- `Operation::Divide` has `of_stored: bool`: the remainder is computed with the quotient as its item has it. `Lowerer::divide` sets it from the rules of `settings_at(s)`, and takes the two questions of `statements.rs` (a quotient which holds more than its picture; `P` in the quotient, `UAR025`) from there too. For every other dialect it is that of the program, as `turned` is empty.
- **No reader asks the rules of the program any more**, and `run.remainder` of `settings_at` is asked in `Lowerer::divide` alone:

| Reader | What it does |
| --- | --- |
| `interp/src/lib.rs`, the operation and `divide` | takes the field |
| `llvm/src/emit.rs` | gives it as a last argument `i1` to `cbl_limited_division` and `cbl_remainder` |
| `native/src/lib.rs`, these two | the argument `of_stored: bool` in place of `ctx.rules(program)`; `program` stays in the first for the other rules |
| `java/src/statements.rs`, `divide_numbers`, `quotient_for_remainder`, and `divide_by_store` | the field as a parameter from each arm with `Operation::Divide`; `divide_of_acos` too |
| `ir/src/show.rs` | ` remainder of the stored quotient` or ` of the whole quotient` behind the operation only where it differs from the rule of the program, so that the text of other programs stays |
| every match on `Operation::Divide` in `ir` and `java` which lists the fields without `..` (`checks.rs`, `when.rs`) | names it, as `of_stored: _` |

### SWITCH-TYPE: one kind for a program

- A program of a run has switches of its own or those of the run unit, not both. So the lowering takes the kind from the statements which use a switch: `switch_kind(node)` is called where `Operation::Switch` is made (`statements.rs`) and where `Condition::Switch` is made (`environment.rs`). It keeps the pair (`own_switches`, `iso_switches`) of `settings_at` for the first one, with its node, and gives an error for a later one with another pair. `Program::own_switches` and `iso_switches` are that pair, or that of the settings of the program where no statement uses a switch.
- **On one side of the directive all uses have one kind, so the program runs**, also with the directive behind them, before them, or without any use. That is what the page says for each of them.
- **On both sides it is refused, not yet**, before anything runs, in run, compiled programs and Java, and told by `check --for`: `not supported: ON1 with SWITCH-TYPE"2", as S1 in line 8 is used with SWITCH-TYPE"1": a program has one kind of switches here (HRCDRHCDIR6V, HHBUCHCOMP08); write the $SET before the first statement which uses a switch, or behind the last`. By the pages each statement would have the kind of its place, so it is no point of unspecified behaviour. `SWITCH-TYPE` without its value names the default, `"1"`.
- Each program asks for itself: a contained or called program can have the other kind (MDR-092, MDR-093).

### RETRYLOCK: the READ has the rule

Cases: MDR-404, MDR-490, MDR-600 to MDR-606, MDR-645 to MDR-658. "When a READ statement finds that a record is locked, the READ operation is to be retried repeatedly" (HRCDRHCDIR5P, `$SET: Any`). So the wait is one of the statement, and the condition, for which files the directive counts, is one of the file.

**`Operation::Read` tells whether this `READ` waits; the description of the file no longer does.**

- `ReadLocking { phrase: ReadLock, retries: bool }` of `runtime/src/record_locks.rs` (`Copy`, `Default`: no phrase, no wait) takes the place of `ReadLock` as `lock` of `Operation::Read`, in `read_locking` and `with_locking` of `connection.rs`, `files.rs` and `keyed.rs`, and in the field of the open file. The two are one value, so what clears the phrase behind a `READ` clears the other too.
- **`ReadLocking::waits() -> Option<bool>`** is the only question: `Some(true)` for `WITH WAIT`, `Some(false)` for `RETRYLOCK`, else `None`. The four places ask it: `after_reading` of `files.rs`; `waiting_possible` and the two arms of `give` in `keyed.rs`. `by_read` and `looks` get the phrase as before, so `WITH IGNORE LOCK` does not look and never waits (MDR-656d).
- **`RecordLocks` loses `retries`.** It is compared as a whole between the programs with one `EXTERNAL` file, and `RETRYLOCK` is no longer in it: such programs run, each `READ` by its own program (MDR-652, 653). `programs_differ` loses the word `RETRYLOCK`, in Rust and Java. It is in the meta of compiled programs: `VERSION` goes up by one.

**Where it is set.** `read` of `ir/src/files.rs`, behind `phrase_for_locks`: `retries = record_locks.is_some() && settings_at(s).repeats_reads(status.is_some(), has_declarative_for(file))`. `s` is the `READ`, so one in `IF`, in a paragraph or in a declarative goes by the `$SET` before its own place, wherever it is executed from (MDR-655). `FILE STATUS` and the declaratives are known there: `assign_declaratives` runs before the statements are lowered, those of the declaratives too.

**Which `USE` counts: `Lowerer::has_declarative_for(file)`** of `declaratives.rs`: one which names the file in the program which describes it, with `GLOBAL` or without. `by_file` of that program of `outwards()` has it; one for a mode names no file.

- Ours: the page has "no declarative specifically for that file" (HRCDRHCDIR5P, ED 2.1 to 2.3) and does not name `GLOBAL`. This is the rule which holds for a file with one setting, so no program with one `RETRYLOCK` for the whole source changes.
- A `USE` in the contained program with the `READ`, or in one between the two, does not count: the `READ` waits (MDR-649, MDR-650, and the fourth program of MDR-651).
- `file.declaratives` of the program with the `READ` must not be asked: a contained program sees only `GLOBAL` ones, and its `READ` would wait where it has 9/068 (MDR-648).

**An `EXTERNAL` file goes by the description in the program with the `READ`**: its `FILE STATUS`, its `USE`, its `$SET`. Ours: no page tells whose count where they differ. Looked up: every page of `reference/micro-focus` with the word (cyadir, HRCDRHCDIR5P, `READ`, `RM`, the file handler, its configuration) and the web in three languages. The reason: a directive is compiled with its program, and the description which a program hands to the file handler with an operation has both, "User Status" and "RETRYLOCK directive enabled" (fhexfh of Object COBOL 4.1.20).

| Reader | What it does |
| --- | --- |
| `interp/src/lib.rs`, `interp/src/files.rs` | hand `lock` on |
| `llvm/src/emit.rs`, `cbl_read` of `native/src/lib.rs` | a last argument `i1 retries` behind `i32 lock`; the number is that of the phrase, as before |
| `java/src/files.rs`, `locking_read` | `reading(CobolFile.ReadLock.<phrase or NONE>, true).` where it waits; else the text of before, so that other programs keep their Java. `.locksRecords(...)` has four arguments |
| `CobolFile.java`, `KeyedFile.java` | a field `retries` beside `phrase`; `reading(lock)` is `reading(lock, false)`. `meetsLock`, `afterReading` and the wait of `KeyedFile` ask the field. `read()` clears both by `reading(NONE)` in its `finally`, and `endPhrase` of `KeyedFile` does so already. A refused `READ` ends the run, so nothing is left behind |
| `ir/src/checks.rs`, and each match which names the fields of `Read` | unchanged, as the field keeps its name; `show.rs` shows neither the phrase nor this |
| `reads_below`, the check for two settings and `locks.retries = …` in `assign_declaratives` | go |

What does not wait: `START`, `REWRITE` and `DELETE` (MDR-606), as the page names `READ`; and `SORT` and `MERGE USING`, which read without a phrase: their files are open `WITH LOCK` (HRLHLHPDFC04), so no other one has a lock there (MDR-657).

**Tests.** The rows are programs of `directive_cases.txt`; MDR-604 needs two runs at once and belongs into `two_runs.rs`: each organization, both orders of the two `READ`s, and each way beside each. That the reader waits is shown by asking whether it still runs before the holder goes on, not by its end alone.

A wait inside one run stays the refusal "so for ever", when the `READ` is executed; with another run it waits as before ([files-between-runs.md](files-between-runs.md)).

**What changes for programs which run:**

| Program | Before | Now | Remedy, tried |
| --- | --- | --- | --- |
| a `GLOBAL` file read by a contained program which has `RETRYLOCK` before it, and the program around has not (MDR-645) | 9/068 | the `READ` waits; for a record locked in the same run the run stops | `$SET NORETRYLOCK` before the contained program (MDR-646) |
| the reverse (MDR-646) | it waited, or the run stopped | 9/068 | `$SET RETRYLOCK` before the contained program (MDR-645b) |
| `READ`s of one file with and without it; an `EXTERNAL` file whose programs differ only in it, with a second file on the path | refused | runs | nothing |

## ARITH: the digits of numeric items (GUID-6BDF1E81)

`>>[NO]ARITH"option"` of Micro Focus has no NO form in its diagram; its page is `GUID-6BDF1E81` (here for VC 5.0 to 11.0 ja, and VC 12.0 en `jymSh3SWJ1pjJ9jlxWIRjA`; the tocs of 5.0 to 11.0 ja, 7.0 and 8.0 en list it), `$SET: any`, default `ARITH"EXTEND"`, phase syntax check. Its abstract is the maximum number of digits of numeric data items: `COMPAT` limits numeric items to 18 digits; `EXTEND` takes the dialect's limit (the page's examples: ENTCOBOL 31, MF/Rocket 38). It does not set `run.arithmetic`: the intermediate results of expressions are those of `ARITHMETIC` (40 digits with MF). **PM decision D1 (2027-01-02): `COMPAT` is `run.max-digits = 18` alone; `EXTEND` sets `run.max-digits` to the limit of the current dialect's `ARITHMETIC`; the order of `DIALECT` is as its page writes.**

- `directives/MF.toml`: `[ARITH]` keeps `has = false; since."VC-3.0" = { has = true }` (the page is here from VC 5.0; no page here contradicts 3.0 and 4.0) and gets `page = "GUID-6BDF1E81"`, `set = "any"`, and the forms:
  - `value = "COMPAT"`, `rules = { "run.max-digits" = 18 }`.
  - `value = "EXTEND"`, `code = "arith-extend"`.
  - `plain = true`, `refused = "as its page gives it a value, COMPAT or EXTEND (GUID-6BDF1E81)"`.
  - `other-than = ["COMPAT", "EXTEND"]`, `refused = "as its page gives it the values COMPAT and EXTEND (GUID-6BDF1E81)"`.
  - `no = true`, `any = true`, `refused = "as its page has no NO form (GUID-6BDF1E81)"`.
- `Effect::ArithmeticExtend` (new, returned by `by_code` for `"arith-extend"`, added to `knows_code`) is handled in `Settings::take` (`crates/cobaltite-rules/src/options/settings.rs`), the only place which knows `self.mf_dialect`: the list of `directive_sets::micro_focus().dialect` of the current dialect (`"MF"` when `mf_dialect` is empty) has an `ARITHMETIC` entry; its outcome in `directives/MF.toml` gives its `run.max-digits` (MF, ANSI, ISO2002, ROCKET 38; ENTCOBOL, OS390 31; VSC2, OSVS 18); `SAA1`, `SAA2` and `RM` have no `ARITHMETIC` in their list and take 38, the default of `rules/MF-run.toml`. `Settings` sets that `run.max-digits` on a copied `Rules` and leaves `run.arithmetic` (precision) as it is. Like the ALIGN examples of the DIALECT page (HRCDRHCDIR2P), `DIALECT` applies its list at its place and a later directive wins (HRCDRHCDIR0X): `ARITH"COMPAT"` before `DIALECT"ENTCOBOL"` is overwritten by its `ARITHMETIC"ENTCOBOL"` (31 digits), and `ARITH"COMPAT"` after it gives 18 digits with the precision of ENTCOBOL (Limited31); `ARITH"EXTEND"` after `ARITH"COMPAT"` restores 38 (MF) or 31 (ENTCOBOL).
- `$SET: any`: before a program taken. Inside a program the rule of "Where a directive can stand" holds: `ARITH"EXTEND"` which changes nothing (38 already with MF, or 31 after `DIALECT"ENTCOBOL"`) is taken without a word; a form which changes `max-digits` is refused `not supported: the option …, which is not before a program: its page lets it be in any $SET (GUID-6BDF1E81), but only one before a program is done here`.
- The rule `run.max-digits = 18` refuses numeric items over 18 digits (`N has more than 18 digits`, `lower.rs:3753`), numeric literals over 18 digits (`a number can have 18 digits at most`, `operands.rs:880`), national items and the other places of the rule, as `ARITHMETIC"VSC2"` does today.
- Options dump: `tests/options_dump/mf.txt` gets `ARITH"COMPAT"` and `ARITH"EXTEND"` (the forms of the table, `dump.rs:575`); `options_dump/hashes.tsv` is regenerated with `COBALTITE_WRITE_OPTIONS_DUMP=1`; `mf_directives.rs` (277 pages, 58/34/185) does not move.
- Rows MDR-731 to MDR-747.

## JAVA-CALLABLE and the other Java directives: VC 9.0 and later

The five directives `JAVA-CALLABLE`, `JAVAGENPROGS`, `JAVAGENSTRG`, `JAVAOUTPUTPATH`, `JAVAPACKAGENAME` are listed in the contents of 9.0 ja and 10.0 ja and in none of 8.0 ja (`9.0-ja/toc.tsv`, `10.0-ja/toc.tsv`, `8.0-ja/toc.tsv`); Cumulative Changes 12.0 p. 37 names `JAVA-CALLABLE` and `JAVA-SHAREABLE` as new in 9.0. In `directives/MF.toml` all five say `since."VC-8.0" = { has = true }` (:3153, :3167, :3173, :3179, :3185): the release key is wrong for 8.0, the level of both 8.0 and 9.0.

- `directives/MF.toml`: each of the five changes `since."VC-8.0" = { has = true }` to `since."VC-9.0" = { has = true }` with `why = "java-came-with-9.0"`; `[why]` gets `"java-came-with-9.0" = "which came with Visual COBOL and Enterprise Developer 9.0: the contents of 8.0 do not have it and those of 9.0 and 10.0 have it (Cumulative Changes 12.0, p. 37)"`. Their `set` keys stay (`JAVA-CALLABLE` `first-line`; the other four `since."VC-11.0" = { set = "first-line" }`), and no form and no `[JAVA-SHAREABLE]` entry is added in this slice (PM decision (2)). At VC-8.0 each is refused `not supported: the option JAVA-CALLABLE, which came with Visual COBOL and Enterprise Developer 9.0: …`; at VC-9.0 to VC-12.0 their outcomes are as today (`JAVA-CALLABLE` plain and NO taken as nothing; the other four, without forms, still refused `not supported: the option …` bare).
- `kg/Directives.kg:100-101`: `%except(IBM<6.4 MF<22 FLAGOSVS FLAGDOSVS FLAGVSC2 ICONENT ICONMF)` for `javaCallable` and `javaShareable` becomes `%except(IBM<6.4 MF<VC-9.0 FLAGOSVS FLAGDOSVS FLAGVSC2 ICONENT ICONMF)`; the comment at :71 already says 9.0. At MF:VC-8.0 `>>JAVA-CALLABLE` and `>>JAVA-SHAREABLE ON` are refused as unknown directives (`not supported: the directive JAVA-CALLABLE`, `... JAVA-SHAREABLE`), while at VC-9.0 to VC-12.0 they run as today.
- Tests: `crates/cobaltite-parser/tests/dialects.rs (line 3418)` and `:7143` add `MF:VC-8.0` refused (MF:LEVEL-22, which stands for VC-9.0, stays accepted); options dump regenerated (the hashes of the five at 8.0 change); rows MDR-748 to MDR-760.
- The forms and reasons of the Java interoperation directives, `>>JAVA-PACKAGE-NAME` and `CALL "Java.…"` are slice 5 of this work (D5), not here.

## Where a directive can stand

**One table says it for every directive: `page` and `set` in `directives/MF.toml`, and `set` on a form where the forms differ.** Nothing in the code names one of them.

| `$SET` on the page | `set` | A directive behind the first line of code |
| --- | --- | --- |
| 最初の行, Initial | `first-line` | refused, also where it changes nothing: `late_initial`, with the page and its word |
| 初期, Initial | `initial` | the same |
| 不可, なし, No | `never` | anywhere in the source, also before the program: one which changes nothing is taken, and check (a remark) and lint (a warning, `PRT003`) tell it; one which changes something is refused |
| 任意, どこでも可, Any | `any` | taken from its place on, or refused as not yet |

- **The first line of code counts for "Initial"** (HRCDRHCDIR0X; HHBUCHCOMP08: before every line of the source file but other `$SET` lines), so between two programs it is late too.
- **`never` in general** (`apply_passing` of `settings.rs`): the test which ARITHMETIC has, `does_same`, is asked for each directive or form with `never` whose form is not refused by itself. `InSource::Never` has an `Option` as the others have, and `place` of `directive_files.rs` asks for a `page` or a `set-why` with `never` too. Without `set-why`, `not_in_source` gives the text `its page does not let it be in $SET (<page>)` (by `page_of`) and the remedy `: leave it out, or give it with --directives`; the warning in full is `the directive INT"x" in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR3R): leave it out, or give it with --directives`. With a `set-why` the text of `[why]` stands in its place and there is no remedy (`ARITHMETIC` and `INTLEVEL`, which have texts and conditions of their own). This payload is the one for a directive, a form and the guide.
- **A form can have a place of its own.** `Form` has `in_source: Option<InSource>`, from `set` and `set-why` on `[[X.form]]` (through `place`, with the directive's `page`; no `since` on a form here), `None` meaning the place of the directive. `Setting` has `parenthesized: bool`, set `false` wherever a setting is constructed by the parser (`reading.rs`), `true` in its `'('` branch (the quote branch stays `false`), and kept by struct-updated copies. `Which` has `empty-parens = true`: no argument and `parenthesized`, told from a plain form; `empty-parens` is part of the duplicate-form check (`twice` in `directive_files.rs`). `Which::matches` takes `parenthesized`; `Directives::outcome` takes it too (its callers in `options/mf.rs` and the tests of `directive_files.rs` pass it), and `Directives::place_of(name, arguments, parenthesized, release)` finds the first matching form and uses its `in_source` if it is there, else the directive's. The two questions of `settings.rs` (`apply_passing` and `take`) ask `place_of` with the setting. A rule file of a user can give `set` on a form too: `says_place` asks the matching form of the file first, then what the file says of the directive. A form with `set = "never"` follows the same policy as a directive with `never`: one which changes nothing is taken with the warning (`PRT003`, the page is the directive's), one which changes something is refused. At the default `MF`, which is the latest release VC-12.0, 163 directives are `first-line`, 28 `initial` and 23 `never` (at VC-11.0 27 are `initial`, as `SYNC` has `since."VC-12.0"`).
- A form with `refused` in the table stays refused with its own words (`REWRITELS`, `COBOLDIR`, `CICSECM`, `COPYPATH`, `WB`, `WB2`, `WB3`, `LNKALIGN`).
- What another directive sets, as `DIALECT` does, does not count; nor does `cobol.dir` or `--directives`.
- **The entries (75 directives).** Except for `JVMCLASSPATH` and the forms of `LIST` and `PRINT` (below), the word is the same kind, first or never, on every page of the directive which is here; no edition here says otherwise. Which editions are here differs: `COBIDY`, `INT` and the other `never` entries, `CHECKREFMOD` and `TRUNCALLNAME` nearly all from 2.1 or 2.2 on; most others 2.3 and 11.0 to 12.0; `COLLECTION`, `DPC-IN-DATA`, `GNTLITLINKSTD`, `INITIAL`, `JAVA-CALLABLE`, `RMFILEERRORS` and `RTNCODE-TYPE` 11.0 and 12.0 alone. The editions write the word as 初期, 最初の行, Initial or INITIAL, which mean the same (HRCDRHCDIR0X; `ILCLR` 2.1 to 2.3 say INITIAL); the message gives the word of the kind (初期 or 最初の行) and the page named in `page`.
  - `first-line` (35): ACU GUID-338E190E, ACUOPT GUID-3597A3CB, ACUSYNC GUID-363C40C7, ACUUNDERSCORE GUID-EBF6F038, CHECKREFMOD GUID-874F9C72, COMMAND-LINE-LINKAGE GUID-5C6BEF2F, COMP1 GUID-45C29E5B, COMP2 GUID-01D331BD, COPYSEARCH GUID-FBE3DF53, DISPLAYAT GUID-3EEF8A6D, DPC-IN-DATA GUID-CBAA6E54, HOSTRW GUID-AD0BD38F, ILCLR GUID-31B345A6, ILCUTPREFIX GUID-C3288F92, ILOPTIMIZEDATA GUID-E7281B1E, ILSMARTLINKAGE GUID-220FB407, ILSMARTSERIAL GUID-6D647352, INIT-BY-TYPE GUID-FC6FFD2F, INITIAL GUID-757FB533, INITPTR GUID-71314EC2, JAVA-CALLABLE GUID-33E808B1, JAVAGENPROGS GUID-3AE8EA6C, JAVAGENSTRG GUID-5CF2C49C, JAVAOUTPUTPATH GUID-800119FA, JAVAPACKAGENAME GUID-9068EB4A, JVMCLASSPATH GUID-1DEEB8CC (from 11.0 on; before it `never`, below), JVMTARGET GUID-8161C854, MAINFRAME-FLOATING-POINT GUID-1A961A27, MANAGED-FNC-PARAM-BY GUID-3D585817, METHODDEFAULT GUID-DEF6AB39, RMFILEERRORS GUID-E8684D0C, RUNTIME-ENCODING GUID-12D27CD2, SIGNDISCARD GUID-FC4EC52A, SORTTYPE GUID-F509BF2B, XMLPARSE GUID-958A71F1.
  - `initial` (17): CALLMCS HRCDRHCDIR1O, COLLECTION GUID-05F16B25, COMP5-BYTE-ORDER HRCDRHCDIRCD, COMS85 HRCDRHCDIR22, EBC-COL-SEQ GUID-AFB39961, FASTINIT GUID-4ADDAE29, GNTLITLINKSTD GUID-941DC9BB, HOSTSIGNS HRCDRHCDIR3K, ILSMARTRESTRICT GUID-29164C36, ILSTRINGLOAD GUID-9EC23537, JVMDECIMAL GUID-49876D96, NATIONAL GUID-485FD903, NLS-CURRENCY-LENGTH GUID-6508FD4C, NUMPROC GUID-BF6AE898, RTNCODE-TYPE GUID-A34A0AD2, SYNC ucu1742953136427, TRUNCALLNAME HRCDRHCDIR99.
  - `never` (23): COBIDY HRCDRHCDIR1X, CONFIRM HRCDRHCDIR23, COPYLBR HRCDRHCDIR28, DATE HRCDRHCDIR2G, DOTNET HRCDRHCDIRCR, ECHOALL HRCDRHCDIR2V, ERRLIST HRCDRHCDIR2Y, FCD3 HRCDRHCDIR8P, FLAGSINEDIT HRCDRHCDIR3D, IDYSRCPATH HRCDRHCDIRCB, ILGEN HRCDRHCDIRBL, ILINCREMENTALBUILD GUID-26225580, INT HRCDRHCDIR3R, JVMGEN GUID-A042F670, LNKALIGN HRCDRHCDIR48, PREPLIST HRCDRHCDIR55, PROFILE HRCDRHCDIR59, REFNO HRCDRHCDIR5K, TIME HRCDRHCDIR70, VERBOSE HRCDRHCDIR75, WB HRCDRHCDIR78, WB2 HRCDRHCDIR79, WB3 HRCDRHCDIR7A.
  - `NLS-CURRENCY-LENGTH` (page GUID-6508FD4C of 2.3, 2.3 Update 1, 2.3 Update 2, VC 2.3 Update 2, 11.0 and VC 12.0 en fpk1742953132486 says `$SET: 初期` / Initial): `page = "GUID-6508FD4C"; since."VC-2.3" = { set = "initial" }` (the page starts at 2.3; before 2.3 as without the entry, value forms taken silently without a word). From 2.3 its value form changes nothing and is refused behind the first line, and its form without a value is refused (`other-than = []` matches only a value). Row MDR-619.
- **Pages with Initial or No which are not in the lists.** `SOURCE-ENCODING` (GUID-8D8BB85B, page No/不可) is refused in the source by `Effect::SourceEncoding` ("in the source, as it can only be given outside it (GUID-8D8BB85B)"); `CICSECM` (HRCDRHCDIR9K), `COBOLDIR` (HRCDRHCDIR1Y), `COPYPATH` (HRCDRHCDIRCQ) and `REWRITELS` (HRCDRHCDIR5Q) are refused in the source by their own effects or `outside-only` forms; so these five have no `set = "never"`. Pages whose directive `MF.toml` does not name (`SOURCEASM`, `XDB`, `ILPOINTER-REFERENCE`, `ILSTDLIB`, `OMF`, `TRICKLE`) are refused in every place as unknown, so they need no entry and `the_word_of_every_page_is_that_of_the_table_hrcdrhcdir0x` passes them over by name.
- **`JVMCLASSPATH` by release.** The pages GUID-1DEEB8CC of Enterprise Developer 2.3, 2.3 Update 1, 2.3 Update 2 and Visual COBOL 2.3 Update 2 have `$set 不可` (lower case `$set`, no colon) and say "この指令は、$SET 文では使用できません": `set = "never"`. The pages of Enterprise Developer 11.0 and Visual COBOL 11.0 have `$SET： 最初の行`: `since."VC-11.0" = { set = "first-line" }`. No page content is here for VC-2.1 to VC-2.2 or VC-3.0 to VC-10.0 (the toc of 5.0 to 10.0 names GUID-1DEEB8CC, but its page content is not in `reference/`): ours, treated as `never`. That is safe: `JVMCLASSPATH"…"` is refused by its form and `NOJVMCLASSPATH` changes nothing, so only a `PRT003` warning is added (at 2.1 to 10.0). VC-12.0 follows 11.0 as for the other `since` entries (no page content there either: ours). Entry: `[JVMCLASSPATH] page = "GUID-1DEEB8CC"; set = "never"; since."VC-11.0" = { set = "first-line" }`. Row MDR-615.
- **`DOTNET`, `ILGEN`, `JVMGEN`.** Their pages say that the directive is not allowed in the `$SET` statement ("この指令は、$SET 文では使用できません" / "This directive is not allowed in the $SET statement") in every edition whose page is here: DOTNET and ILGEN 2.1 to 12.0 (HRCDRHCDIRCR, HRCDRHCDIRBL; 12.0 en air1742953125193, dnf1742952482998), JVMGEN 2.1 to 2.3 Update 2 and 11.0 (GUID-A042F670). No page content is here for JVMGEN at 3.0 to 10.0 or 12.0 (the toc of 12.0 names it): ours, the entry applies `never` by default, as every page here says. `set = "never"` with those pages: their `NO` forms change nothing and are taken with the warning (`PRT003`); their other forms are refused by themselves ("as it is for programs compiled to .NET or JVM code, which this is not"). Row MDR-616.
- **`LIST` and `PRINT` by form.** `LIST` (HRCDRHCDIR43; 12.0 en unc1742952352384) has `$SET: Any (for LIST and NOLIST) None (for LIST"filename" and LIST())`, and its comment says destination or `()` cannot be used in `$SET` while `LIST` and `NOLIST` without a parameter can. `PRINT` (HRCDRHCDIR57; 12.0 en ypx1742953121470) has `$SET: Any` in its properties and the same comment for destination or `()`. `[LIST]` and `[PRINT]` have `page` and `set = "any"`. Forms, in this order: `empty-parens = true` (`LIST()`, `PRINT()`), `set = "never"`, `nothing = true`; `plain = true` (`LIST`, `PRINT`), `nothing = true`; `any = true` (`LIST"filename"`, `PRINT"filename"` and other arguments), `set = "never"`, `nothing = true`; the `no = true` forms are `any` and `nothing`. The never forms change nothing here, so they are taken in the source (before the program, between two programs and behind a statement) with the warning `the directive LIST"a.lst" in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR43): leave it out, or give it with --directives`, and from outside the source without a word; plain `LIST`, `NOLIST`, `PRINT` and `NOPRINT` keep `any`, no warning. Rows MDR-617, MDR-618.
- **An entry holds from the first release whose page is here, where only one edition is**: `since."VC-12.0"` for `SYNC`, `since."VC-11.0"` for `ILSTRINGLOAD`, `JAVAGENPROGS`, `JAVAGENSTRG`, `JAVAOUTPUTPATH`, `JAVAPACKAGENAME` and `JVMTARGET`. Before it a late one is taken where it changes nothing, refused where it does (MDR-628). For the others an edition between two which agree is taken to say the same.
- **REMAINDER of Server Express**: it has to stand first in cyadir of 1.0, 2.0, 2.0.11, 2.2, 4.0 SP2, 5.0 and 5.1: `since."SX-2.0" = { set = "initial", set-why = "remainder-of-server-express" }`, which holds for all releases of that line and for `MF:LEVEL-11`, which stands for 2.2; the later ones come from Net Express. **The default stays `"1"`**: the page of the directive has `"2"`, but the default `DIALECT"ANS85"` sets `"1"`, and `DIVIDE` of the same books takes the quotient of identifier-3 ([evidence](../docs/evidence/micro-focus.md#mf-remainder-server-express)). The books of Net Express 3.0 to 5.1 here have no page of the directive, so it is `any` there; Object COBOL 4.1 does not have it.

## Refusals

| What | Where |
| --- | --- |
| division by zero without `SIZE ERROR` with `CHECKDIV`, `"ANSI"`, `"ISO2002"` and `NO`: the program goes on with a result which HRCDRHCDIR1U (VC 11.0 ja) leaves open | when it is executed |
| `DISPLAY"CRT"` without a screen, `NOANS85`, letters in a number with `HOST-NUMMOVE`, a line longer than `REPORT-LINE`, and a second call of a program which is not `RECURSIVE` | cobaltite-ir, and when it is executed |
| a directive behind the place which its page has; `CASE`, `FLAG`, `FLAGAS`, `SAA`, `OOCTRL` and `P64` within a program | `options/settings.rs` of cobaltite-rules |
| statements which use a switch on both sides of a `SWITCH-TYPE` with another value: not yet | `switch_kind` of cobaltite-ir |
| `OPEN`, `SORT` and `MERGE` of an indexed file with another format, or `KEYCHECK` in place of `NOKEYCHECK`, than at its `SELECT`, and `FILE STATUS` with `FILETYPE"21"` after the `SELECT` | `files.rs` of cobaltite-ir |
| `ARITH` without a value, with a value other than `COMPAT` or `EXTEND`, or as `NOARITH`: `not supported: the option …, as its page gives it a value/values … or has no NO form (GUID-6BDF1E81)` | `options/mf.rs`, from `directives/MF.toml` | GUID-6BDF1E81 |
| `ARITH"COMPAT"` or `ARITH"EXTEND"` which changes `run.max-digits` behind the first line of code: not before a program, `$SET: any` (GUID-6BDF1E81) | `options/settings.rs` (`is_late`), as for the other `any` directives | GUID-6BDF1E81 |
| `ARITH"COMPAT"`: a numeric item over 18 digits (`N has more than 18 digits`), a numeric literal over 18 digits (`a number can have 18 digits at most`); `ARITH"EXTEND"` with a 39-digit item under MF (`has more than 38 digits`) or a 32-digit item under ENTCOBOL (`has more than 31 digits`) | `lower.rs`, `operands.rs`, `national.rs` of cobaltite-ir | GUID-6BDF1E81 |
| `JAVA-CALLABLE`, `JAVAGENPROGS`, `JAVAGENSTRG`, `JAVAOUTPUTPATH`, `JAVAPACKAGENAME` at MF:VC-8.0: `not supported: the option …, which came with Visual COBOL and Enterprise Developer 9.0 …`; `>>JAVA-CALLABLE` and `>>JAVA-SHAREABLE` at MF:VC-8.0: `not supported: the directive JAVA-CALLABLE` / `JAVA-SHAREABLE` | `options/mf.rs` (`missing_at_level`), `Directives.kg:100-101` | GUID-33E808B1, GUID-9068EB4A, GUID-3AE8EA6C, GUID-5CF2C49C, GUID-800119FA |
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
- The forms and reasons of `JAVA-CALLABLE` and the other four Java directives at 9.0 and later, of `>>JAVA-PACKAGE-NAME` and of `CALL "Java.…"` are slice 5 of this work (D5); this slice moves only their release key and grammar guard to 9.0. The five `$SET` forms at 9.0 to 12.0 are as before (`JAVA-CALLABLE` taken as nothing; the other four refused without a reason).

## Interfaces touched

- `rules.directives` — `crates/cobaltite-rules/directives/MF.toml` (`[ARITH]` page/set/forms, `[why]` `java-came-with-9.0`, the five `since."VC-9.0"` keys), `crates/cobaltite-rules/src/options/mf.rs` (`knows_code`, `by_code` `"arith-extend"`), `crates/cobaltite-rules/src/options/settings.rs` (`Effect::ArithmeticExtend`); tests `test:rules:options_dump` (regenerated), `test:rules` (`directive_files`, `options`, `mf_directives`), `test:cli:directive_cases` (rows MDR-731 to MDR-760).
- `grammar.preprocessing` — `crates/cobaltite-grammars/kg/Directives.kg (line 100-101)`; tests `test:parser:dialects` (`micro_focus_does_not_have_these_directives`, `micro_focus_does_not_have_these`).
- `docs.compatibility`, `docs.three_languages`, `docs.guide_messages` — the guide and tables named in the slice-1 docs plan of [strings-functions.md](strings-functions.md#user-guide-and-docs); tests `test:cli:strings_cases`, `test:cli:directive_cases`, `test:cli:arithmetic_cases` (`the_guide_on_other_results`), `test:rules:design_cases`, `docs`.
- `cases.tables` — rows MDR-731 to MDR-760 of `design/cases/mf-directives.tsv` and programs in `apps/cobaltite-cli/tests/directive_cases.txt`, added with the code (planned in `the planned rows of the selfcheck folder`); tests `test:cli:directive_cases`, `test:rules:design_cases`.
