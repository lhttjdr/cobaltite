# The exit status of a run which ends with an error

## 1. Purpose and limits

**A Micro Focus program which a run-time error ends gives the system 255, on Windows 32. What Cobaltite does not do keeps 3, and so does every other dialect.** The same holds in `cobaltite run`, `run --json`, compiled programs and Java.

- "The run-time system returns a value of -1 for a run-time system error", which UNIX translates "to the unsigned value 255"; on Windows it is 32 (emrunt, 4.2.6 "Return-code Values", Server Express 2.0; the same in 4.0 SP2 ja). "The return code is always 255" on UNIX, "for example, program not found, RTS 114" (RC 9583, KB 14751).
- The end of a program which ends as it should is in [calls.md](calls.md#the-exit-status): `RETURN-CODE`, `STOP RUN` and `GIVING`. It does not change.
- Cases: [cases/exit-status.tsv](cases/exit-status.tsv). The guide: [json.md](../docs/using/json.md), [status.md](../docs/using/status.md).

## 2. The rule

Three questions, in this order. The first "3" ends it.

| Question | 3 | else |
| --- | --- | --- |
| Is the first program of the run one of Micro Focus (`RunRules::surroundings` is `MicroFocus`)? | no | go on |
| Was the first program entered? | no: nothing of the program was executed | go on |
| Does the text of the failure say that it is ours (section 3)? | yes | 255, or 32 on Windows |

- **Windows** is the platform of the rules of the first program (`Program::windows`), and that of the host where the rules have none. A program with `platform = "windows"` gives 32 on Linux too.
- **The first program decides**, whatever program the error is in: the run-time system is started with it. The run takes the rule for error 163 from it in the same way (`set_invalid_zoned`). `CHAIN` starts no other run-time system.
- **`RETURN-CODE` does not count** when an error ends the run.

## 3. What is ours

A failure is ours if its text, without what stands between two quotation marks, has one of these words. They are one list, `OURS`, and each has a text which only it marks (EXS-051):

`not supported` · `not yet:` · `internal error` · ` unspecified.` · `description of the input` · `in the description` · `not known` · `undefined` · `no page` · `not executed` · `Cobaltite` · `COBALTITE_`

| Word | What it covers |
| --- | --- |
| `not supported`, `not yet:`, `not executed` | what is not executed |
| ` unspecified.` | each point of the registry, which writes `<code> unspecified.<name>` into the text |
| `not known`, `undefined`, `no page` | what no page tells: the real system goes on there with a value which we do not know |
| `description of the input`, `in the description` | what the user's description lacks |
| `internal error`, `Cobaltite`, `COBALTITE_` | defects and limits of our own |

- **Quoted text does not count**, as it is of the program: `there is no program "not supported"` is a run-time error (EXS-007). Pairs of `"` are taken from the left; behind a single one at the end the text counts.
- **Why words, and not a kind of failure:** in the interpreter, both runtimes and the lowering about 2240 places give a text to a failure, and Java throws the same texts as exceptions. A mark at each of them would be one more thing to forget, three times.. Only a failure during the run is asked: before it the place decides, as texts like `C1 needs a message control system` and `R gives back R with RETURNING` have none of the words.
- **A new refusal** which has none of the words would give 255. The review asks for it; the texts of the refusals in the case tables are checked by EXS-051.

## 4. Parts and steps

| Part | What it does |
| --- | --- |
| `end_of_run.rs` in `crates/cobaltite-runtime/src` (new) | The rule: a `thread_local` `Cell<i32>`, 3 at first. `begins()` sets 3. `enters(rules: &RunRules, windows: Option<bool>)` sets 255, 32 or 3. `status(text: &str) -> i32` is 3 if `is_ours(text)`, else the cell. `pub const OURS: [&str; 12]`, `pub const NOT_EXECUTED: i32 = 3` |
| `crates/cobaltite-interp/src/lib.rs` | `start` calls `begins()` first. `Machine::run` calls `enters(&self.programs[0].rules, self.programs[0].windows)` before `run_at`. New `Failure::status(&self) -> i32`: `Input` 3; `Program` `status(text)`; `Output(e)` `status(&e.to_string())` |
| `apps/cobaltite-cli/src/run.rs` | `run` ends with `result.map_or_else(\|f\| ExitCode::from(f.status() as u8), ends)`; `run_document` puts `f.status()` in the place of `i32::from(json::exit::IO)`. `end` stays as it is. The run is on the thread which asks, with coverage too |
| `crates/cobaltite-native/src/lib.rs` | `cbl_start` calls `begins()`. New `Ctx::exit_failed(&mut self, text: &str) -> !` is `self.exit(end_of_run::status(text))` |
| `crates/cobaltite-native/src/described.rs` | The body of `cbl_parameters` becomes a function of its own, and `cbl_parameters` calls it and then `enters` with `meta.programs[0]`. In each `main` (`emit.rs`, `chain_main`, `unit_enter`) it is the last which can fail before `@p0`. The text of LLVM does not change |
| `crates/cobaltite-java/src/Cobol.java` | `static int runTimeError = 3`, `static void enters(Boolean windows)`, `static int status(String text)`, `private static final String[] OURS`. `null` asks `os.name` |
| `crates/cobaltite-java/src/procedures.rs` | For a first program of Micro Focus alone, `main` has the line `Cobol.enters(<on_windows(self.ir.windows)>);`. The Java of other dialects does not change |

**Exits of the native runtime.** These take `exit_failed` with the text which they tell, without its place: `fail_at`, the close at the end of `cbl_stop`, `cbl_display_end`, `cbl_pause` (`lib.rs`), `write_out` (`objects.rs`), `screen_ends` (`screens.rs`), `close_files` (`programs.rs`). These keep 3, as they are before the first program: `end_before`, the wrong `COBALTITE_UNIT_RESULTS`, `not_given`. `wrong` keeps 2.

**Exits of Java.** `Cobol.failed(RuntimeException)` takes `status(told(e))`, without the place; both exits of `Cobol.nesting` take `status` of their text. `configurationOfJvm` keeps 3. An error of the JVM, as a full heap, ends with 1 as before.

**The line in `main`** stands behind the lines which make the program and give it its parameters, and before the lines of `copied_parameters` and `run`. So a program of Micro Focus always has the form with `program` as a variable, and not `new C().run()`. A parameter which is missing is an error of the run (CALLS-1810).

| Where `run` fails | Before `enters` | Status |
| --- | --- | --- |
| `start`: `COBCONFIG`, `extfh.cfg`, a CD, EXEC SQL, CICS or DL/I without a description, `refused`, `load(0)`, `returned_by_header`, `any_lengths`, `as_first`, `main_parameters`, `check_main_program` | yes | 3 |
| `Machine::run` | no | by the text |
| `finish`: CSPG, DL/I, ODBC, OpenTP1, the screen, files left open, pipes left open | no | by the text |

Nothing is executed or shown before the status is known which was not before: only the number changes.

## 5. Decisions

| Decision | Reason |
| --- | --- |
| Micro Focus alone | No page of IBM, ISO, GnuCOBOL, Fujitsu, Hitachi, ACUCOBOL or RM/COBOL gives a number; 3 is ours there |
| Output which cannot be written is a run-time error, 255 | The program stops there for a cause of the system, not of Cobaltite. The three ways have one answer |
| A pipe left open whose command failed (UFI020) keeps 3 | It is a point of the policy: no page tells what the end of the run does |
| `run --json` has the status of the process in `exit` | A tool which compares the two finds the same. `end` tells what happened |
| `cobaltite test` does not change | The outcome of a case comes from the file of results; the status is only told when the process died |
| `cobaltite sql` keeps 3 | It is the status of a command which analyses, not that of the program |
| 16 and 254, the values for a quit interrupt, are not given | A key or signal ends our process by the system itself (130, 143 in a shell) |

## 6. Java: output which is lost

`System.out` of Java keeps an error of writing to itself. A Java program on a full disk or a broken device ends as if all was written, in every dialect (EXS-039). `run` and compiled programs tell it. This part stands alone and comes second:

- `Cobol.ends(int)` begins with `if (System.out.checkError()) fail("what the program displays could not be written");`. It is inside the `try` of `main`, so `failed` tells it and gives the status.
- `main` ends with `Cobol.ends(0)` where it has no code today, so that each program asks.
- The error is told at the end of the run, and not at the DISPLAY: `checkError` flushes, and would do so for each line.
- It gives 3 for the other dialects, where the status was that of the program: the guide says so.

## 7. What changes for tests

In a trial with 255 for all failures of Micro Focus 70 tests expected another status. By the rule above:

| Reason | Tests | What to do |
| --- | --- | --- |
| The helper takes `Some(3)` alone as an error | 34 of `cobaltite-java/tests/sql.rs`, 4 of `tests/markup.rs` | the helper takes 3 and, for a program of Micro Focus, 255 (Windows 32), and compares the status with that of `run`: `Failure::status()` of the same program. No other status is an error |
| A run-time error of Micro Focus | `call_cases` (CALLS-314, 1810), `any_length_cases` (ANL-015, 016, 037, 058), `program_address_cases` (PGA-099, 132, 137, 157), `compiled_programs_do_what_run_does` (`external-numbers-without-value-mf.shows`), `warning_uca040_…`, `a_sum_in_a_copybook_…` (REPORT-077), `guide_on_the_number_of_a_group_…`, `the_rows_of_the_table` (`CALL "LIB"`), two of `line_endings`, `a_pipe_left_open_ufi020_…` and `a_pipe_left_open_and_lost_text_…` (their cases with `CALL NAM`), six of `two_runs` | 255, `windows 32`; in tests which go through several dialects by a function of the dialect, 3 for the others |
| A way which stops not yet, at an error which is one of Micro Focus | `shared_storage_cases` (SHS-061, 125, 127, compiled), `table_cases` (TABLE-449, 547, 555, Java) | `not_yet::stops_otherwise` asks for 3. The line of the case tells another one: `--- not yet (java 255) <words>` |
| Ours, or before the run: must be green unchanged | `the_guide_on_return_code_of_another_dialect`, `string_turn_cases`, `library_routine_with_bytes_not_known_…`, `the_sqlca_as_a_whole_…`, `status_of_the_run_refused_before_it_starts_…`, `a_call_which_ends_the_run_is_counted_…`, `directive_cases`, `characters_not_known_which_are_moved_again_…`, `compiled_opentp1_call_by_item_…`, `external_file_of_two_dialects_…`, `run_waits_for_a_two_way_pipe_…`, `class_object_in_a_class_…` | nothing. A red one is a fault of the design or the code, not of the test |

- That is 38, 20 (the second and third row) and 12.
- The trial did not run the tests with Oracle: `CSTOPERR` and `CSTOPCOM` of `oracle.rs` end at `OPEN` with 35 and get 255; `CSTOPREF` stays if its text has a word of section 3.
- `cfg!(windows)` in a test gives the number of the host; a case with `platform` in its rules has one number for all hosts.
- `three_ways/results.tsv` gets `Changed-results: MF: a run-time error ends with 255 (docs/using/status.md)`.

## 8. Known limits

- An exception of the Java runtime which has no text of ours, as a `NullPointerException`, is a defect of Cobaltite and gives 255: no program is known which reaches one.
- `NOBOUND` with `BOUNDOPT`: a subscript behind the table is told as a subscript error and gives 255, although the real system does not check it. Only with `NOBOUNDOPT` the text says that what is there is not known.
- No test runs on Windows here; 32 is tried with `platform = "windows"`, and without a platform by the run of the repository on Windows.

## 9. Docs of the change

The guide gets a section "A run-time error of Micro Focus ends with 255" in [status.md](../docs/using/status.md), before "The exit status on Windows", in en, zh and ja. Its text:

> **A Micro Focus program which a run-time error ends has the exit status 255, on Windows 32, as with Micro Focus (emrunt, 4.2.6, Server Express 2.0).** `cobaltite run`, compiled programs and Java do the same. Who is affected: scripts which look for 3 behind such a program. Compile and translate the programs again: one which was made before still gives 3.
>
> | How the run ends | Earlier | Now |
> | --- | --- | --- |
> | A run-time error: error 163, a missing program, a subscript, a file which cannot be opened, output which cannot be written | 3 | 255; 32 on Windows, or with `platform = "windows"` in the rules |
> | Cobaltite does not do it: `not supported`, `not yet:`, a value which is not known, something which the description of the input lacks | 3 | 3 |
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

The programs of the rows are in a new file of cases beside `call_cases.txt`, run by a function of `call_cases.rs` as `mixed_dialects_cases` is: it has the three ways, `windows`, and `called` for a second dialect. What needs a device, `--json`, a description or a command (EXS-026 to 030, 033, 037 to 050, 052) is in a new test file of the command.
