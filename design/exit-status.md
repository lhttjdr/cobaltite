# The exit status of a run which ends with an error

## 1. Purpose and limits

**A Micro Focus program which a run-time error ends gives the system 255, on Windows 32. Everything else keeps 3: what Cobaltite does not do, what stops before the first program, and every other dialect.** The same holds in `cobaltite run`, `run --json`, compiled programs and Java.

- "The run-time system returns a value of -1 for a run-time system error", which UNIX translates "to the unsigned value 255"; on Windows it is 32 (emrunt, 4.2.6 "Return-code Values", Server Express 2.0; the same in 4.0 SP2 ja). "The return code is always 255" on UNIX, "for example, program not found, RTS 114" (RC 9583, KB 14751).
- **The number for Windows is that of Server Express 2.0 and 4.0 SP2.** The books of Net Express 5.1, Visual COBOL and Enterprise Developer have no such page and nothing which says otherwise. That it holds there too is ours.
- The end of a program which ends as it should is in [calls.md](calls.md#the-exit-status): `RETURN-CODE`, `STOP RUN` and `GIVING`. It does not change.
- Cases: [cases/exit-status.tsv](cases/exit-status.tsv). The guide: [json.md](../docs/using/json.md), [status.md](../docs/using/status.md).

## 2. The rule

Three questions, in this order. The first "3" ends it.

| Question | 3 | else |
| --- | --- | --- |
| Is the first program of the run one of Micro Focus (`RunRules::surroundings` is `MicroFocus`)? | no | go on |
| Was the first program entered? | no: nothing of the program was executed | go on |
| Was the failure made as a run-time error (section 3)? | no | 255, or 32 on Windows |

- **Windows** is the platform of the rules of the first program (`Program::windows`), and that of the host where the rules have none. A program with `platform = "windows"` gives 32 on Linux too. A `RETURN-CODE` is not changed by it: -1 stays 255 there, as Linux keeps its low 8 bits.
- **Before the first program is entered** no run-time error of the table is known to be made. The number is set there and not earlier so that this stays true: it is one call.
- **The first program decides**, whatever program the error is in: the run-time system is started with it. The run takes the rule for error 163 from it in the same way (`set_invalid_zoned`). So it is with `CHAIN`, whatever dialect the next program has: no page tells of it, this is ours.
- **`RETURN-CODE` does not count** when an error ends the run.

## 3. What is a run-time error

**A failure is a run-time error only where its place says so, by one constructor. All others give 3, as they do without this rule.** No text is judged by its words, and no text changes, so nothing which reads the texts changes either: `cobaltite test`, `check`, the desktop application.

| Run-time error | Made in Rust (all three ways of `run` and compiled programs use these) | Made in Java |
| --- | --- | --- |
| Error 163: a number with other characters | `statements::not_a_number`; `cannot_get` for UNSTRING into a number and for a typed line (EXS-079, 080); `Fault::NotNumeric` where it is told | `notANumber`, also for UNSTRING, `typedNumber`, `notPacked`, `notGiven`, `NO_NUMBER`, three times `is not what its picture shows`, `NaN is not a valid number`, `has more than … digits`, `is not a digit of a decimal number` (`Cobol.java`); three in `CobolSql.java`, two in `CobolMarkup.java`, `Fault(NOT_NUMERIC)` of `CobolDescription.java` |
| Division by zero (048): with `CHECKDIV` `OSVS`, `VSC2`, `ENTCOBOL` or `COBOL370` and without `ON SIZE ERROR`, or in a function | `Fault::DivisionByZero` where it is told; `UndefinedDivision` is none | in `status`: an `ArithmeticException` of which `told` says `division by zero` |
| A subscript out of its table (153) | `statements::occurrence`; `occurrence_of` if the program asks for the check; `reached` for `Reach::Table`. Not with NOBOUND, which checks nothing: `Reach::Assumed`, `Reach::Record` and a subscript whose `Subscript::is_asked` is false (behind an OCCURS DEPENDING ON with ODOSLIDE, a bit item) are limits of ours, but for a number which is no integer. One which leaves the storage passed or addressed is the error 114 below, with NOBOUND too (TABLE-554) | `outsideTable`; `occurrence` of `CobolSql.java`; an index which the JVM finds in a statement of the program, also where `told` does not know its item (that of `RETURNING`), but not one with `RDW`, whose text is `not supported in Java`. A class of a program with NOBOUND has the field `NOBOUND`, by which `status` leaves its subscripts at 3, but for one which is no integer |
| A part out of its item | `statements`, `is not within its … characters` | the same text, six times in `Cobol.java`; `positionOfPart` for a position or length which is no `int` |
| A missing program (164, 173) | `statements::no_program`, `chain_no_program`; `there is no program` of `pointer::entry`, SET ... TO ENTRY of another dialect | `is not among the programs`, but not for a pointer, and `there is no program`, four in `calls.rs` |
| A program which is called before it came back and is not RECURSIVE (166) | `statements::called_again` | `checkNotCalledAgain`, where only the run tells it (a method, a GLOBAL declarative); else Java refuses the program when it is translated |
| An item which goes beyond its argument or its storage (114) | `statements::beyond_parameter`, `goes up to byte` of `pointer.rs` | six times `goes up to byte` and once `is used up to byte`, which does not name the item, in `Cobol.java` |
| A parameter which nobody gives (203); an item without an address (114) | `statements::missing_parameter`; `is used, but it has no address` of `pointer.rs` | `CalledWithout`, two more in `Cobol.java` and one in `calls.rs`; four; two in `CobolSql.java` |
| A file error without FILE STATUS and USE | `files.rs`, `sorting.rs`: `failed with the status` | two in `CobolFile.java` |
| Error 154; calls without end (168) | `performs::too_deep`, `no_room_for_call` | both exits of `nesting` |
| Output which cannot be written: a DISPLAY, a file left open; input which cannot be read: ACCEPT, the line which the system exception handler of the class library waits for, a file on the standard input | an `io::Error` of the system, by `io_text`; `files::not_closed_text` | `NotClosed` with `could not be written`, for a DISPLAY not yet (section 8); the `UncheckedIOException` of `typedLine` |

That is 20 places in Rust and about 50 in Java. The numbers are those of emrunt; our texts print two of them, 163 and 154.

- **Rust**: `end_of_run::error(text) -> String` gives the text back and keeps it in a list of the thread; each text stands there once, the last one made at the end, `limit(text)` takes one off which is a limit of ours this time, and of more than 256 the oldest goes. When the run ends, its text is a run-time error if the list has exactly this text, or the first line of it: what was lost of several files is told in lines. So the texts can go through `Result<_, String>` as they do, and a text to which somebody adds something is none any more: `a subscript of E is 50 …: with NOBOUND it reaches …` stays 3. More than one is kept as closing the files after an error makes texts too.
- **Java**: `Cobol.error(e)` marks the exception and gives it back: `e.addSuppressed(ERROR)`, with one constant `ERROR`. `CobolSql.Wrong` and `CobolDescription.Fault` take no suppressed ones: they are `Cobol.Marked` and keep the mark themselves. They stay what they are, as the places which catch a `Wrong` go on then, and `Cobol.java` does not name them, as they are not beside every program.
- **The description of the input changes nothing here**: `there is no program "X", and nothing about it in the description of the input` is a text of `given.rs`, 3.

**From the place to the exit.** The list is of the thread which runs, so a text has to be made there, and not changed on the way:

| Way | Where | What is done |
| --- | --- | --- |
| The function is called when the program runs, and its text goes as it is to `Problem::Text` or `Ctx::fail` | `run`, all; compiled: `cbl_no_program`, `cbl_chain_no_program_check`, `cbl_occurrence`, `cbl_bad_occurrence`, `cbl_missing_parameter`, `cbl_beyond_parameter`, `cbl_called_again`, `cbl_not_a_number` and the others with these texts | nothing more |
| **The compiler makes the text**: a CALL of a literal which no program has, `Gen::fail(&no_program(name))` in `emit.rs` | compiled, this one place of the table: the other texts of `Gen::fail` are refusals or limits | new `Gen::run_time_error(text)` and `cbl_run_time_error(ctx, text)`, which is `fail(&error(text))` |
| A `Fault` becomes a text | interp `At::at`; native `Ctx::fault`, twice more in `lib.rs` where a fault is told by `fail`, once by `not_there`; `text_of` of `described.rs`, `text_of_problem` of `cics.rs` and `dli.rs`; in the runtime itself the remainder of `FUNCTION MOD` and `REM` (`calls.rs`), a comparison of SORT and `why_not_read` | `end_of_run::fault_text(&Fault)` in the place of `to_string()`: by `error` for `NotNumeric` and `DivisionByZero` |
| **An `io::Error` becomes a text** | native: `cbl_stop`, `cbl_accept` (three), `pass_output`, `flush_displayed`, `communication.rs`, `markup.rs`, `opentp1.rs`, the system exception handler (`objects/callbacks.rs`, two), `close_files` of `programs.rs` (two), `cics.rs`, `dli.rs`; interp: `described.rs`, `functions.rs`, `sql.rs`, `opentp1.rs`; both: `Opened::feed_first` of `connection.rs` | `end_of_run::io_text(&io::Error)` in the place of `to_string()`: by `error` if the system gave the error (`raw_os_error`) |
| The run ends without `fail` | native: the close in `cbl_stop`, `cbl_display_end`, `cbl_pause`, `write_out`, `screen_ends`, `close_files`; the command: `Failure::Output(e)` | `status` of the text, for an `io::Error` of `io_text` |
| Java | the exception itself comes to `Cobol.failed`, also out of a called program, a SORT procedure or a method | the mark is on the exception. Who catches one and throws another keeps the first: `NotClosed` after an error is not thrown |

## 4. Parts and steps

| Part | What it does |
| --- | --- |
| `end_of_run.rs` in `crates/cobaltite-runtime/src` (new) | A `thread_local` with the number, 3 at first, and the list of section 3. `begins()` sets 3 and empties the list. `enters(rules: &RunRules, windows: Option<bool>)` sets 255, 32 or 3. `error(text: String) -> String`, `fault_text(&Fault) -> String`, `io_text(&io::Error) -> String`. `status(text: &str) -> i32`: the number if the list has the text, else 3 |
| `crates/cobaltite-interp/src/lib.rs` | `start` calls `begins()` first. `Machine::run` calls `enters(&self.programs[0].rules, self.programs[0].windows)` before `run_at`. `At::at` takes the text of a `Fault` by `fault_text`. New `Failure::status(&self) -> i32`: `Input` 3; `Program` `status(text)`; `Output(e)` `status(&io_text(e))` |
| `apps/cobaltite-cli/src/run.rs` | `run` ends with `result.map_or_else(\|f\| ExitCode::from(f.status() as u8), ends)`; `run_document` puts `f.status()` in the place of `i32::from(json::exit::IO)`. `end` stays as it is. The run is on the thread which asks, with coverage too |
| `crates/cobaltite-native/src/lib.rs` | `cbl_start` calls `begins()`. `fault` takes `fault_text`. New `cbl_run_time_error`. New `Ctx::exit_failed(&mut self, status: i32) -> !`; `fail_at` gives `status(text)` |
| `crates/cobaltite-native/src/described.rs` | The body of `cbl_parameters` becomes a function of its own, and `cbl_parameters` calls it and then `enters` with `meta.programs[0]`. In each `main` (`emit.rs`, `chain_main`, `unit_enter`) it is the last which can fail before `@p0`. This needs no change of the text of LLVM |
| `crates/cobaltite-llvm/src/emit.rs` | `Gen::run_time_error` for the CALL of a literal without a program, and the declaration of `cbl_run_time_error`. `VERSION` of cobaltite-native goes up |
| `crates/cobaltite-java/src/Cobol.java` | `static int runTimeError = 3`, `static void entersFirst(Boolean windows)`, where `null` asks `os.name`, `static <E extends RuntimeException> E error(E e)`, `static int status(RuntimeException e)`: the number if `e` is marked, an index outside of its table which Java finds in a statement of the program, or a division by zero, else 3 |
| `crates/cobaltite-java/src/procedures.rs` | For a first program of Micro Focus alone, `main` has the line `Cobol.entersFirst(<on_windows(self.ir.windows)>);`. The Java of other dialects does not change |

**Exits of the native runtime.** These end with `status` of the text which they tell, without its place: `fail_at`, the close at the end of `cbl_stop`, `cbl_display_end`, `cbl_pause` (`lib.rs`), `write_out` (`objects.rs`), `screen_ends` (`screens.rs`), `close_files` (`programs.rs`). These keep 3, as they are before the first program: `end_before`, the wrong `COBALTITE_UNIT_RESULTS`, `not_given`. `wrong` keeps 2.

**Exits of Java.** `Cobol.failed(RuntimeException)` ends with `status(e)`; both exits of `Cobol.nesting` with `runTimeError`. `configurationOfJvm` keeps 3. An error of the JVM, as a full heap, ends with 1 as before.

**The line in `main`** stands behind the lines which make the program and give it its parameters, and before the lines of `copied_parameters` and `run`. So a program of Micro Focus always has the form with `program` as a variable, and not `new C().run()`. A parameter which is missing is an error of the run (CALLS-1810).

| Where `run` fails | Before `enters` | Status |
| --- | --- | --- |
| `start`: `COBCONFIG`, `extfh.cfg`, a CD, EXEC SQL, CICS or DL/I without a description, `refused`, `load(0)`, `returned_by_header`, `any_lengths`, `as_first`, `main_parameters`, `check_main_program` | yes | 3 |
| `Machine::run` | no | 255 for a run-time error, else 3 |
| `finish`: CSPG, DL/I, ODBC, OpenTP1, the screen, files left open, pipes left open | no | a file 255, a pipe (UFI020) 3, whatever `STOP RUN GIVING` or RETURN-CODE says |

Nothing is executed or shown before the status is known which was not before: only the number changes.

## 5. Decisions

| Decision | Reason |
| --- | --- |
| 3 is what is not said to be something else | What is missed keeps the status which it has, and is no wrong new one. Were 255 the default, about 1550 texts would have to be judged, and each new one |
| Micro Focus alone | No page of IBM, ISO, GnuCOBOL, Fujitsu, Hitachi, ACUCOBOL or RM/COBOL gives a number; 3 is ours there |
| Output which cannot be written is a run-time error, 255 | The program stops there for a cause of the system, not of Cobaltite. The three ways have one answer |
| A pipe left open whose command failed (UFI020) keeps 3 | It is a point of the policy: no page tells what the end of the run does |
| `run --json` has the status of the process in `exit` | A tool which compares the two finds the same. `end` tells what happened |
| `cobaltite test` does not change | The outcome of a case comes from the file of results; the status is only told when the process died |
| `cobaltite sql` keeps 3 | It is the status of a command which analyses, not that of the program |
| 16 and 254, the values for a quit interrupt, are not given | A key or signal ends our process by the system itself (130, 143 in a shell) |

## 6. What a test holds

- **Each constructor**: a test in `end_of_run.rs` calls every function of the table and asks for 255, 32 and 3 (before `enters`, and for IBM), and gives `Fault`s other than `NotNumeric` and `DivisionByZero`, the text with something added, and UFI020: 3.
- **Each error number which a text prints.** Today that is 163 (`not_a_number`; `error163` in Java) and 154 (`too_deep`; `nesting`), and nothing else: 048, 114, 153, 164, 166 and the others are not in our texts, so this test says nothing of them; the rows do. Every literal in the sources of the runtime, interp, native and the Java files which has `(error ` and a number, or `COBRT`, is in a function of the table or in `configuration.rs` (error 079, before the run). A new number without the constructor is red.
- **Compiled programs too**: each row with 255 runs in all ways which can have it, those with a device, a pipe and CANCEL as well. A text which is made in another way in one of them is found only so.
- **`three_ways` runs the interpreter in its own process**, not the command, so it asks `Failure::status` too (`forked` of `ways.rs`).
- **The three ways agree**: the rows here, and `three_ways` for all programs of the tests, compare the status byte for byte. A place which has the constructor in Rust and not in Java is red there. So is a program which stops for another reason in one way, as `OPEN` of a file whose name is one space: `run` and compiled programs refuse it, 3, and Java has the status 35, 255. Such a difference was there before and is told as one.

## 7. What changes for tests

In a trial with 255 for all failures of Micro Focus 70 tests expected another status. By the rule above:

| Reason | Tests | What to do |
| --- | --- | --- |
| The helper takes `Some(3)` alone as an error | 34 of `cobaltite-java/tests/sql.rs`, 4 of `tests/markup.rs` | the helper takes 3 and 255 (Windows 32) as an error, and compares the status with that of `run`: `Failure::status()` of the same program. No other status is an error |
| A run-time error of Micro Focus | `call_cases` (CALLS-314, 1810), `any_length_cases` (ANL-015, 016, 037, 058), `program_address_cases` (PGA-099; 132, 137 and 157 keep 3: a CALL of a pointer without a program), `compiled_programs_do_what_run_does` (`external-numbers-without-value-mf.shows`), `warning_uca040_…`, `a_sum_in_a_copybook_…` (REPORT-077), `guide_on_the_number_of_a_group_…`, `the_rows_of_the_table` (`CALL "LIB"`), two of `line_endings`, `a_pipe_left_open_ufi020_…` and `a_pipe_left_open_and_lost_text_…` (their cases with `CALL NAM`), six of `two_runs` | 255, `windows 32`; in tests which go through several dialects by a function of the dialect, 3 for the others |
| A way which stops not yet, at an error which is one of Micro Focus | `shared_storage_cases` (SHS-061, 125, compiled; 127 is an argument of a function and keeps 3), `table_cases` (TABLE-449, 547, 555, Java) | `not_yet::stops_otherwise` asks for 3. The line of the case tells another one: `--- not yet (java 255) <words>` |
| Not a run-time error, or before the run: must be green unchanged | `the_guide_on_return_code_of_another_dialect`, `string_turn_cases`, `library_routine_with_bytes_not_known_…`, `the_sqlca_as_a_whole_…`, `status_of_the_run_refused_before_it_starts_…`, `a_call_which_ends_the_run_is_counted_…`, `directive_cases`, `characters_not_known_which_are_moved_again_…`, `compiled_opentp1_call_by_item_…`, `external_file_of_two_dialects_…`, `run_waits_for_a_two_way_pipe_…`, `class_object_in_a_class_…` | nothing. A red one is a fault of the design or the code, not of the test |

- That is 38, 20 (the second and third row) and 12. It is the most: in the trial each failure had 255, so some of the 38 and of the 20 keep 3 now and need no change. A status is changed only where the error is in the table of section 3.
- The trial did not run the tests with Oracle: `CSTOPERR` and `CSTOPCOM` of `oracle.rs` end at `OPEN` with 35 and get 32, as their rules have `platform = 'windows'`; `CSTOPREF` keeps 3.
- `cfg!(windows)` in a test gives the number of the host; a case with `platform` in its rules has one number for all hosts.
- `three_ways/results.tsv` gets `Changed-results: MF: a run-time error ends with 255 (docs/using/status.md)`.

## 8. Known limits

- **Java: output which cannot be written is lost without a word**, and the status is that of the program: not yet (EXS-039). `System.out` keeps the error to itself.
- **A run-time error which has no constructor keeps 3** (EXS-067). It gets 255 by one call of the constructor in Rust and one in Java.

The errors which emrunt calls fatal (Server Express 2.0) and which a program reaches here:

| emrunt | Here | Status |
| --- | --- | --- |
| 007, 021, 028, 037, 039, 195, 210 and the other errors of files | a file error without FILE STATUS and USE | 255: EXS-009, EXS-071 |
| 048 divide by zero | `division by zero` | 255: EXS-068 |
| 114 item beyond bounds of memory | `goes up to byte`, `it has no address` | 255: EXS-070, EXS-062 |
| 153 subscript, 154 PERFORM, 163 illegal character | the same | 255: EXS-008, 012, 001 |
| 164, 173 program not found | `there is no program` | 255: EXS-005 |
| 166 recursive CALL | `is called again before it came back, but it is not RECURSIVE` | 255: EXS-069 |
| 168 stack overflow | `there is no room for one more call` | 255: EXS-013 |
| 203 CALL parameter not supplied | `the program was called without it` | 255: EXS-011 |
| 079 COBCONFIG syntax | before the first program | 3: EXS-033 |
| 107 not implemented | `not supported` | 3: EXS-018 |
| a CALL of a pointer which is NULL (114, 115) | `the program in P is called, but it is NULL` | limit, 3 |
| 162 arithmetic overflow; a power without a value; a wrong argument of a function | `this power has no value`, `is not a valid argument of the function` | limit, 3 |
| 177 cancel failed | `is cancelled before it came back` | limit, 3 |
| 193 variable length count | `the number of occurrences in G is 9` | limit, 3 |
| 099, 220 SORT in a SORT | `is executed in a procedure of that of` | limit, 3 |
| 105, 116 memory | `there is no room for the storage` | limit, 3 |
| 227 EXTERNAL inconsistent | `the EXTERNAL record E has 7 bytes in B, but 3` | limit, 3 |
| 240 to 243 objects | the errors of the class library and of `INVOKE` | limit, 3 |

- No test runs on Windows here; 32 is tried with `platform = "windows"`, and without a platform by the run of the repository on Windows.

## 9. Docs of the change

The guide gets a section "A run-time error of Micro Focus ends with 255" in [status.md](../docs/using/status.md), before "The exit status on Windows", in en, zh and ja. Its text:

> **A Micro Focus program which a run-time error ends has the exit status 255, on Windows 32, as with Micro Focus (emrunt, 4.2.6, Server Express 2.0).** The number for Windows is that of Server Express; the later books do not tell one, and Cobaltite takes the same for them. `cobaltite run`, compiled programs and Java do the same. Who is affected: scripts which look for 3 behind such a program. Compile and translate the programs again: one which was made before still gives 3.
>
> | How the run ends | Earlier | Now |
> | --- | --- | --- |
> | A run-time error: error 163, a missing program, a parameter which nobody gives, a program called again before it came back, a division by zero (`CHECKDIV"OSVS"` and the like), a subscript or part out of its item, a file error without `FILE STATUS`, PERFORMs or calls without end, output which cannot be written (Java: not yet, it is lost there without a word), input which cannot be read | 3 | 255; 32 on Windows, or with `platform = "windows"` in the rules |
> | Everything else which ends the run: `not supported`, `not yet:`, what is not known, a subscript with `NOBOUND` (255 only where it leaves the storage which a `CALL` or `SET ADDRESS` gave), what the description of the input lacks, and, not yet, a CALL of a pointer which is NULL, a wrong argument of a function, the errors of the class library and of `INVOKE` | 3 | 3 |
> | Nothing was executed: a description, a message control system or a setting is missing or wrong | 3 | 3 |
> | A program of another dialect was started | 3 | 3 |
>
> A script which has to know both:
>
> ```sh
> cobaltite run --dialect mf pay.cbl
> case $? in
>   0) echo "done" ;;
>   255) echo "run-time error" ;;
>   3) echo "stopped by Cobaltite, or before the run" ;;
>   *) echo "the program gave a return code" ;;
> esac
> ```
>
> - A script which asks only for "not 0" needs no change.
> - **255 can be something else.** `MOVE -1 TO RETURN-CODE` gives 255 too, and `STOP RUN GIVING 3` gives 3. `end` of `run --json` (json.md, as a link) tells which it is: `returned` or `error`.
> - **`ssh` ends with 255** when the connection fails, and gives the status of the program else. Write the status on the other machine into a file or to the output if the two must be told apart.
> - **`xargs` stops at 255** and starts no further program, where it went on after 3. Put `sh -c '… || exit 1'` around the program to go on.

The example and the lines on `RETURN-CODE` and `xargs` are run by the test of EXS-052 (`xargs` on UNIX). In the same change, each in three languages where there are three:

| File | Change |
| --- | --- |
| `docs/using/json.md` | The table of `end`: `error` is 255 (Windows 32) for a run-time error of Micro Focus, else 3; `input` 3; `output` as `error`. "so 1, 2 and 3 can also be return codes" gets 32 and 255. The example with `"exit": 3` is of IBM and stays |
| `docs/using/input/README.md` | "A program without `FILE STATUS` ends with exit code 3 and `failed with the status 9/007`": 255. The other places with 3 tell `not supported`, or what is refused before the run, and stay |
| `docs/using/other-results.md` | "stops at this `GENERATE` with the status 3": for Micro Focus 255 |
| `docs/translation/java.md`, `docs/translation/native.md` | "A run-time error ends with 3" and the row of `cbl_fail`: the rule in one sentence, with a link to status.md |
| `docs/using/lint.md`, `status.md` (UCA041), `compiled.md`, `indexed-files.md`, `java-files.md`, `library-routines.md`, `directives.md`, `floating-moves.md`; `docs/dialects/compatibility/execution.md` (pipes) | read: they tell refusals, or no number, and stay |
| `docs/dialects/compatibility/execution.md` | one line for Micro Focus: the status of a run-time error, with its pages |
| `docs/evidence/micro-focus.md` | question, places and result of the search (study), with RC 9583; the page itself goes into `reference/micro-focus/community/` with its row in the list of the reference and its sum |
| `design/cases/calls.tsv` | CALLS-314 and CALLS-1810: `status 255 (Windows: 32)`, source as EXS-001 |
| `design/cases/mf-any-length.tsv`, `design/cases/unknown-contents.tsv` and others | each row of a case which changes in section 7 and tells the number |
| `json.rs` of the command, `mod exit`; the help of `run` if it names 3; the comments of `Cobol.failed` and `Ctx::fail` | the rule instead of "3" |

The programs of the rows are in a new file of cases beside `call_cases.txt`, run by a function of `call_cases.rs` as `mixed_dialects_cases` is: it has the three ways, `windows`, and `called` for a second dialect. What needs a device, `--json`, a description or a command (EXS-026 to 030, 033, 037 to 050, 052) is in a new test file of the command.
