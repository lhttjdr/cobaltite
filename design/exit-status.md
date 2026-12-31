# The exit status of a run which ends with an error

## 1. Purpose and limits

**A Micro Focus program which a run-time error ends gives the system 255, on Windows 32. What Cobaltite does not do keeps 3, and so does every other dialect.** The same holds in `cobaltite run`, `run --json`, compiled programs and Java.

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
| Was the failure made as one of ours (section 3)? | yes | 255, or 32 on Windows |

- **Windows** is the platform of the rules of the first program (`Program::windows`), and that of the host where the rules have none. A program with `platform = "windows"` gives 32 on Linux too. A `RETURN-CODE` is not changed by it: -1 stays 255 there, as Linux keeps its low 8 bits.
- **The first program decides**, whatever program the error is in: the run-time system is started with it. The run takes the rule for error 163 from it in the same way (`set_invalid_zoned`). So it is with `CHAIN`, whatever dialect the next program has: no page tells of it, this is ours.
- **`RETURN-CODE` does not count** when an error ends the run.

## 3. What is ours

**Whether a failure is ours is settled where its message is made: by the head of the text, or by the constructor. No word inside a text counts, as names of files, paths and data stand there.** `opening F (Cobaltite/undefined.dat) failed with the status 35` and `'not known' is not a number` are errors of the program.

| Way | What | Where |
| --- | --- | --- |
| Head | the text begins with `not supported`, `not yet:`, `not known: `, `not done here: `, `internal error`, `the description of the input `, `in the description of the input, ` or `the program needs ` (its arguments, a switch, the time, a screen, CICS, which the description lacks) | `HEADS` of `unspecified.rs` in cobaltite-rules, as `Refusal::with` asks for them too, and of `Cobol.java` |
| A point of the registry | `Refusal::with(place)` puts `not known: ` before a place without a head. In Java `Cobol.refusal(place, text)` does it, for the places which add the text of a point themselves | `unspecified.rs` of cobaltite-rules; `Cobol.java`, `CobolFile.java` |
| Constructor of an area | EXEC SQL, EXEC CICS, DL/I, OpenTP1, IBM MQ and the communication module: the real system answers there with SQLCODE, RESP or a status and ends no program, so a run which stops there is ours | Rust: the new variants `Wrong::Ours` and `Problem::Ours`; Java: the classes of the exceptions |

- **No message begins with text of the user which can hold a head**: a name of an item or program has no space, data and literals of Java begin with a quotation mark, and a file is behind `opening F (`. `HEADS` is asked at the beginning alone, without the place in the source.
- **An area does not hide an error of the program in it.** An item without an address and a missing parameter come from the common functions which find an item. They stay `Text` in Rust. In `CobolSql.java` the places which tell `it has no address`, `its address is not that of any storage` and `the program was called without it` throw `wrong` today; they get a constructor of their own, `wrongOfProgram`.
- **Limits of our own are ours**: an intermediate result with too many digits (`Fault::TooLarge`), and a number of more than 38. They get a head.
- **Java**: an exception which the runtime did not make is a defect of ours, 3: every class but those of the runtime, `IllegalStateException`, `IllegalArgumentException`, `ArithmeticException` and `IndexOutOfBoundsException` with their subclasses. So is an index of the JVM which `told` finds to be of no COBOL statement.

**`not supported` at the beginning says more than "ours", so no text gets it anew.** `cobaltite test` asks for it, not for `HEADS`, and refuses the whole suite with 42 and without a document; `check` and `java` ask for it too. The new heads are `not known: ` and `not done here: `, which nobody else reads:

| Who reads `not supported` at the beginning | What it does with it | With the new heads |
| --- | --- | --- |
| `unit_test.rs` of the command, `failed_for_runner` in native (`lib.rs`, twice, and `programs.rs`), `CobolUnit.java` | ends the test run with 42 | as today: the case is errored, exit 1, a document with all cases, and `error.id` for a point (EXS-047, 053) |
| `refusals.rs`, `java.rs` of the command; `inherited.rs` of semantics; `lower.rs`, `any_length.rs`, `activations.rs` of ir | which refusal stands alone, how certain a diagnostic is, what a translation refuses | as today: the texts had no head before |
| `emit.rs` of llvm, `library.rs`, `unit.rs` of cobaltite-java, `copy_include.rs` | take the head away to put another before the text | the new head stays behind it |
| `CobolFile.java` (a pipe left open), `configuration.rs`, `run.rs` of plsql | their own texts | none of them changes |
| `precheck.py` | finds refusals without a test by words | `not known` is one of them; `not done here` is added |

**Texts which get a head** (28 places in Rust, 8 in Java):

| Text | Places |
| --- | --- |
| `<item> is used, but what is in it is not known`, `… READ left it undefined`, `… ACCEPT ... FROM ENVIRONMENT left it undefined`: `not known: ` | `unknown.rs`, `undefined.rs` of the runtime; three in `Cobol.java` |
| `an intermediate result has too many digits`; `a number has more than 38 digits`: `not done here: ` | `lib.rs` of the runtime, of interp and of native; `HexFloat.java` |
| `a subscript of <item> is <n> …: with NOBOUND it reaches …`: `not known: ` | `statements.rs` (`Reach::Record`); `reach` of `Cobol.java` |
| `P is called, but it has the address … which no pointer can call in Cobaltite`: `not done here: ` | what `NO_POINTER` of `services.rs` is put behind; the same in Java |
| `P in the edited picture …`, `the currency sign …`: `not done here: ` | `edit.rs` |
| `… is of a later version of Cobaltite …`: `not done here: ` | `one_path.rs`, `CobolFile.java` |
| `reading F: …, the longest time which COBALTITE_PIPE_WAIT allows`: `not done here: ` | `pipes.rs`, `CobolFile.java` |
| `the size of the system area of <program> is not known`: `not known: ` | `calls.rs` of cobaltite-ir |
| `there is no class "X" in this run: of the class library only … are executed`, `there is no class X in this run: classes of Java are not executed`, `the class X inherits from …: classes of Java are not executed`: `not done here: ` | `objects.rs` of the runtime (line 1590, the new object of a class), of interp (two), of native. Java refuses such a program when it is translated |
| `the program has USE FOR DEBUGGING, but there is no `debugging` …` becomes `the program needs the switch for USE FOR DEBUGGING, but …`; `this needs a screen: …` becomes `the program needs a screen: …` | interp, native, `screens.rs` |
| `value <n> of `keys` in the description of the input …` | `in the description of the input, value <n> of `keys` …`: `screens.rs`, `gnucobol.rs` |
| `there is no program "X", and nothing about it in the description of the input` | `in the description of the input, there is nothing about "X", and there is no such program`: `given.rs`, two in `calls.rs` of cobaltite-java |

**A new message without an answer turns a test red**: `messages_have_an_answer` of cobaltite-rules (section 6).

## 4. Parts and steps

| Part | What it does |
| --- | --- |
| `end_of_run.rs` in `crates/cobaltite-runtime/src` (new) | The rule: a `thread_local` `Cell<i32>`, 3 at first. `begins()` sets 3. `enters(rules: &RunRules, windows: Option<bool>)` sets 255, 32 or 3. `status(ours: bool) -> i32` is 3 if ours, else the cell. `HEADS` and `has_head(text: &str) -> bool` are in cobaltite-rules |
| `crates/cobaltite-interp/src/lib.rs` | `start` calls `begins()` first. `Machine::run` calls `enters(&self.programs[0].rules, self.programs[0].windows)` before `run_at`. `Failure::Program` gets `ours: bool`. `At::at` sets it: `Problem::Ours`, or a head. New `Failure::status(&self) -> i32`: `Input` 3; `Program` by `ours`; `Output(e)` by the head of its text |
| `Wrong` (`statements.rs` of the runtime), `Problem` (`executing.rs` of cobaltite-description) | The variant `Ours(String)`. About 24 matches take it over, the compiler names them. `fn wrong` of `sql.rs`, `cics/exec.rs`, `dli/exec.rs` and of the interp files `sql.rs`, `dli.rs`, and the texts written there without it, make `Ours`; what OpenTP1, MQ and the communication module give as `String` becomes `Ours` where interp takes it (`map_err(Problem::Ours)`) |
| `apps/cobaltite-cli/src/run.rs` | `run` ends with `result.map_or_else(\|f\| ExitCode::from(f.status() as u8), ends)`; `run_document` puts `f.status()` in the place of `i32::from(json::exit::IO)`. `end` stays as it is. The run is on the thread which asks, with coverage too |
| `crates/cobaltite-native/src/lib.rs` | `cbl_start` calls `begins()`. `Ctx::fail_at` gets `ours: bool`; `fail` gives `has_head(text)`, new `fail_ours` gives true, new `fail_wrong(Wrong)` and `fail_problem(Problem)` take the variant and replace `text_of` before a `fail`. `Ctx::exit_failed(text)` is for the exits without a place: `self.exit(status(has_head(text)))` |
| `sql.rs`, `cics.rs`, `dli.rs`, `opentp1.rs`, `mq.rs`, `communication.rs` of cobaltite-native | the 47 calls of `fail` there: `fail_wrong`, `fail_problem`, or `fail_ours` for a text of the area; `fail` for an item which is not there |
| `crates/cobaltite-native/src/described.rs` | The body of `cbl_parameters` becomes a function of its own, and `cbl_parameters` calls it and then `enters` with `meta.programs[0]`. In each `main` (`emit.rs`, `chain_main`, `unit_enter`) it is the last which can fail before `@p0`. The text of LLVM does not change |
| `crates/cobaltite-java/src/Cobol.java` | `static int runTimeError = 3`, `static void enters(Boolean windows)`, `static int status(RuntimeException e, String text)`, `private static final String[] HEADS`, the interface `Ours` for `CobolSql.Wrong`, `CobolDescription.Problem` and `Fault`, `CobolDatabase.Failed` where it leaves as one. `Cobol.At` keeps what it wraps. `null` asks `os.name` |
| `crates/cobaltite-java/src/procedures.rs` | For a first program of Micro Focus alone, `main` has the line `Cobol.enters(<on_windows(self.ir.windows)>);`. The Java of other dialects does not change |

**Exits of the native runtime.** These take `exit_failed` with the text which they tell, without its place: `fail_at`, the close at the end of `cbl_stop`, `cbl_display_end`, `cbl_pause` (`lib.rs`), `write_out` (`objects.rs`), `screen_ends` (`screens.rs`), `close_files` (`programs.rs`). These keep 3, as they are before the first program: `end_before`, the wrong `COBALTITE_UNIT_RESULTS`, `not_given`. `wrong` keeps 2.

**Exits of Java.** `Cobol.failed(RuntimeException)` takes `status(e, told(e))`, without the place; both exits of `Cobol.nesting` give the status of an error of the program. `configurationOfJvm` keeps 3. An error of the JVM, as a full heap, ends with 1 as before.

**The line in `main`** stands behind the lines which make the program and give it its parameters, and before the lines of `copied_parameters` and `run`. So a program of Micro Focus always has the form with `program` as a variable, and not `new C().run()`. A parameter which is missing is an error of the run (CALLS-1810).

| Where `run` fails | Before `enters` | Status |
| --- | --- | --- |
| `start`: `COBCONFIG`, `extfh.cfg`, a CD, EXEC SQL, CICS or DL/I without a description, `refused`, `load(0)`, `returned_by_header`, `any_lengths`, `as_first`, `main_parameters`, `check_main_program` | yes | 3 |
| `Machine::run` | no | by section 3 |
| `finish`: CSPG, DL/I, ODBC, OpenTP1, the screen, files left open, pipes left open | no | by section 3: a file 255, a pipe (UFI020) 3, whatever `STOP RUN GIVING` or RETURN-CODE says |

Nothing is executed or shown before the status is known which was not before: only the number changes.

## 5. Decisions

| Decision | Reason |
| --- | --- |
| Micro Focus alone | No page of IBM, ISO, GnuCOBOL, Fujitsu, Hitachi, ACUCOBOL or RM/COBOL gives a number; 3 is ours there |
| Output which cannot be written is a run-time error, 255 | The program stops there for a cause of the system, not of Cobaltite. The three ways have one answer |
| A pipe left open whose command failed (UFI020) keeps 3 | It is a point of the policy: no page tells what the end of the run does |
| `run --json` has the status of the process in `exit` | A tool which compares the two finds the same. `end` tells what happened |
| `cobaltite test` does not change for a run-time error | The outcome of a case comes from the file of results; the status is only told when the process died |
| `cobaltite sql` keeps 3 | It is the status of a command which analyses, not that of the program |
| 16 and 254, the values for a quit interrupt, are not given | A key or signal ends our process by the system itself (130, 143 in a shell) |

## 6. The checked list of messages

A test reads the sources and asks for an answer to every text which begins a message: `messages_have_an_answer` in the tests of cobaltite-rules, with the list `error_texts.tsv` beside it. It comes with the first slice; the second reads what is unread.

- **Read are** the crates interp, runtime, description, native, `calls.rs` of ir, and the Java files of cobaltite-java, without tests and comments. A text begins a message if it is the first literal in `format!`, `Text`, `Ours`, `Err`, `fail`, `wrong`, `error`, `with`, before `.into()` or `.to_string()`, or a constant; in Java in an argument, behind `return`, `=`, `?` or `:`. Texts with less than four words are left out.
- **It needs no line** if it has a head, or stands in a file of an area.
- **Every other text has a line** `file, answer, text`: `error` (of the program), `before` (made before the first program is entered; a whole file can have this answer), `part` (never the beginning of what is told), `shown` (told, and ends nothing), or `unread 2026-12-31`.
- **`unread`** is for the texts which are there when the list is made. They give 255, as a text without a head does. The test takes no other date, and its constant `UNREAD` is the number of these lines: a line which is read lowers it. `precheck.py` refuses a diff which adds a line with `unread` or raises the constant, so a new or changed text needs another answer.
- **Red**: a text without a line, a line without a text, and a text with `error` or `unread` which holds, outside of quotation marks, one of `no page`, `no manual`, `not known`, `undefined`, `not tell`, `executed`, `not done`, `Cobaltite`, unless its line says in a fourth field why it is one of the program (`XML PARSE is executed by the processing procedure of another one`). These, about 116, are read in the first slice.
- `HEADS` of Rust and Java are compared here.

A first count with a script: 2312 texts have a head or stand in an area in Rust, 1119 in Java; 159 are made before the run; 187 are parts; 807 in Rust and 747 in Java have neither. Without the 116 about 1440 stay unread, most of them of the class library ("the method "atPut" has two parameters"), which are errors of the program.

## 7. What changes for tests

In a trial with 255 for all failures of Micro Focus 70 tests expected another status. By the rule above:

| Reason | Tests | What to do |
| --- | --- | --- |
| The helper takes `Some(3)` alone as an error | 34 of `cobaltite-java/tests/sql.rs`, 4 of `tests/markup.rs` | the helper takes 3 and, for a program of Micro Focus, 255 (Windows 32), and compares the status with that of `run`: `Failure::status()` of the same program. No other status is an error |
| A run-time error of Micro Focus | `call_cases` (CALLS-314, 1810), `any_length_cases` (ANL-015, 016, 037, 058), `program_address_cases` (PGA-099, 132, 137, 157), `compiled_programs_do_what_run_does` (`external-numbers-without-value-mf.shows`), `warning_uca040_…`, `a_sum_in_a_copybook_…` (REPORT-077), `guide_on_the_number_of_a_group_…`, `the_rows_of_the_table` (`CALL "LIB"`), two of `line_endings`, `a_pipe_left_open_ufi020_…` and `a_pipe_left_open_and_lost_text_…` (their cases with `CALL NAM`), six of `two_runs` | 255, `windows 32`; in tests which go through several dialects by a function of the dialect, 3 for the others |
| A way which stops not yet, at an error which is one of Micro Focus | `shared_storage_cases` (SHS-061, 125, 127, compiled), `table_cases` (TABLE-449, 547, 555, Java) | `not_yet::stops_otherwise` asks for 3. The line of the case tells another one: `--- not yet (java 255) <words>` |
| Ours, or before the run: must be green unchanged | `the_guide_on_return_code_of_another_dialect`, `string_turn_cases`, `library_routine_with_bytes_not_known_…`, `the_sqlca_as_a_whole_…`, `status_of_the_run_refused_before_it_starts_…`, `a_call_which_ends_the_run_is_counted_…`, `directive_cases`, `characters_not_known_which_are_moved_again_…`, `compiled_opentp1_call_by_item_…`, `external_file_of_two_dialects_…`, `run_waits_for_a_two_way_pipe_…`, `class_object_in_a_class_…` | the status stays. A red one is a fault of the design or the code, not of the test; only `compiled_opentp1_…` looks for `there is no program`, whose text changes (section 3) |

- That is 38, 20 (the second and third row) and 12.
- The trial did not run the tests with Oracle: `CSTOPERR` and `CSTOPCOM` of `oracle.rs` end at `OPEN` with 35 and get 255; `CSTOPREF` stops in EXEC SQL and keeps 3.
- **Texts with a new head**: most tests look for a part of the text and stay. Those which compare the whole of it get the head (`is used, but` in the tests of interp and java: 39 lines with such a comparison at most). `messages.tsv` of three_ways has its parts without the head and stays.
- `cfg!(windows)` in a test gives the number of the host; a case with `platform` in its rules has one number for all hosts.
- `three_ways/results.tsv` gets `Changed-results: MF: a run-time error ends with 255 (docs/using/status.md)`.

## 8. Known limits

- **Java: output which cannot be written is lost without a word**, and the status is that of the program: not yet (EXS-039). `System.out` keeps the error to itself.
- `NOBOUND` with `BOUNDOPT`: a subscript behind the table is told as a subscript error and gives 255, although the real system does not check it. With `NOBOUNDOPT` a place outside of the record is ours, 3.
- No test runs on Windows here; 32 is tried with `platform = "windows"`, and without a platform by the run of the repository on Windows.

## 9. Docs of the change

The guide gets a section "A run-time error of Micro Focus ends with 255" in [status.md](../docs/using/status.md), before "The exit status on Windows", in en, zh and ja. Its text:

> **A Micro Focus program which a run-time error ends has the exit status 255, on Windows 32, as with Micro Focus (emrunt, 4.2.6, Server Express 2.0).** The number for Windows is that of Server Express; the later books do not tell one, and Cobaltite takes the same for them. `cobaltite run`, compiled programs and Java do the same. Who is affected: scripts which look for 3 behind such a program. Compile and translate the programs again: one which was made before still gives 3.
>
> | How the run ends | Earlier | Now |
> | --- | --- | --- |
> | A run-time error: error 163, a missing program, a subscript, a file which cannot be opened, output which cannot be written (Java: not yet, it is lost there without a word) | 3 | 255; 32 on Windows, or with `platform = "windows"` in the rules |
> | Cobaltite does not do it: `not supported`, `not yet:`, a value which is not known, more digits than it can count with, an EXEC statement which it cannot answer, something which the description of the input lacks | 3 | 3 |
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
>   3) echo "Cobaltite does not do this" ;;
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
| `docs/evidence/micro-focus.md` | question, places and result of the search (study), with RC 9583; the page itself goes into `reference/micro-focus/community/` with its row in `reference/README.md` and `SHA256SUMS` |
| `design/cases/calls.tsv` | CALLS-314 and CALLS-1810: `status 255 (Windows: 32)`, source as EXS-001 |
| `design/cases/mf-any-length.tsv`, `design/cases/unknown-contents.tsv` and others | each row of a case which changes in section 7 and tells the number |
| `json.rs` of the command, `mod exit`; the help of `run` if it names 3; the comments of `Cobol.failed` and `Ctx::fail` | the rule instead of "3" |
| `docs/using/input/databases.md`, `sql.md`, `docs/translation/java.md` | the text `there is no program …, and nothing about it in the description of the input` in its new form |

The programs of the rows are in a new file of cases beside `call_cases.txt`, run by a function of `call_cases.rs` as `mixed_dialects_cases` is: it has the three ways, `windows`, and `called` for a second dialect. What needs a device, `--json`, a description or a command (EXS-026 to 030, 033, 037 to 050, 052) is in a new test file of the command.
