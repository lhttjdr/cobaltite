# Unit tests of Micro Focus: `cobaltite test`

How `cobaltite test` runs the unit tests of Micro Focus (MFUnit).

Related: [coverage](coverage.md) · [json](../using/json.md) · [input](../using/input/README.md) · [all docs](../README.md)

`cobaltite test` runs the test cases of the Micro Focus Unit Testing Framework (MFUnit) with the
interpreter, as `mfurun` runs them in Visual COBOL and Enterprise Developer. Its rules are from the
pages of Visual COBOL 11.0 (Japanese), which those of 5.0 to 10.0 and of Enterprise Developer 5.0 to
11.0 repeat, and from the tutorials CBVCEL00_1100_NAUT and CBVCEL00_1100_01_JVUT. Each rule names
its page; the tests in `crates/cobaltite-interp/tests/entries.rs` and
`apps/cobaltite-cli/tests/unit_test.rs` cite them. Nothing was compared with the products.

```text
cobaltite test [-<runner option>]... <test suite> [<other source>]...
```

## Test suites and test cases

- The test suite is the first program of the first source, as the `.dll` which `mfurun` gets.
  The other sources are programs which it calls.
- A test case is an entry point whose name begins with `MFUT_`. `MFUS_` and `MFUE_` with the same name
  after the prefix are its set-up and teardown (GUID-E6B7EBE0, GUID-12A1EE74). A program whose
  PROGRAM-ID begins with `MFUT_` is itself the test case (GUID-03EA7C79).
- Each test case runs as if the suite had not run before, which is `-isolate:true` and
  `-process:separate`, the defaults (GUID-E3D17BF8). First the program itself is called. Then
  come the set-up, the test case and the teardown (GUID-E6B7EBE0), in one run, so that
  WORKING-STORAGE and RETURN-CODE stay as the calls before left them (HRLHLHCLANU020).
- A test case passes when its return code is 0 and no unit test routine said that it failed
  (GUID-338FFB06, GUID-530BEEE6). `GOBACK RETURNING` gives the code of that call only
  (HRLHLHPDF907); `MOVE … TO RETURN-CODE` stays for the teardown.
- The runner calls the suite, so what `GOBACK RETURNING` names is not [the status of a run](../using/status.md): the return code is what a `MOVE` of it gives, as for a `CALL` without `GIVING` (HRLHLHPDF804), also of an item which is not `COMP-5`. It has the size of an address, whatever `RTNCODE-SIZE` says. Characters or an address which are no number end the test case with an error. `EXIT PROGRAM` goes back to the runner too. All three runs do the same (test `a_test_case_gives_back_to_the_runner_as_to_a_caller_hrlhlhpdf804_guid_338ffb06`).
- Test cases run in the order of the source; no page tells the order.
- `mfunit.cpy` is built in, with the prefixes, the names of the routines and `MFU-PASS-RETURN-CODE`.
  Without `--project`, `cobaltite test` adds `--dialect MF` and `--preprocess`.

## ENTRY

The `ENTRY` statement of Micro Focus (format 1, HRLHLHPDF902) is executed by `cobaltite run` and
`cobaltite test`, by programs which `compile` makes, and in Java. The programs
`apps/cobaltite-cli/tests/compile/entries*-mf.cbl` do the same and fail with the same messages in
all three (tests `compiled_programs_do_what_run_does` in `apps/cobaltite-cli/tests/compile.rs` and
`micro_focus_entry_points` in `crates/cobaltite-java/tests/files_and_calls.rs`).

- A `CALL` of the name goes on at the next executable statement after the `ENTRY`. The name is a
  literal, or a concatenation of literals and level-78 constants, as `MFU-TC-PREFIX & "Name"`.
- An entry point can be called only after the program itself was called, and again after a `CANCEL`
  (HRPGRHPROG03). Earlier calls stop the program. The page excepts the MFENTMAP feature, and the older
  manuals a program which is linked statically (`prlimi` of Object COBOL 4.1 and of Server Express 2.0
  and 4.0 SP2); neither is done here.
- `SET` of a procedure pointer `TO ENTRY` finds an entry point as a `CALL` does (HRLHLHPDFC03), but for `FOLD-CALL-NAME`,
  which does not affect its name (HRCDRHCDIR3F). Whether the letters count is a matter of the file with the statement
  ([names of programs](../using/program-names.md)). Where its program
  was not called before, or was cancelled since, the pointer has "the address of a COBOL system error
  procedure": a `CALL` through it stops the program, also after the program was called.
- No `ENTRY` in a program which is in another (HRLHLHPDF902, HRPGRHPROG03). A name of more than 127
  bytes is refused, as the page says names are cut to 127 bytes but not what a `CALL` of the whole
  name finds (HRPGRHPROG03). MAPNAME changes the names as those of the outermost programs
  (HRCDRHCDIR8X).
- `ENTRY ... USING` takes the arguments of the `CALL` of its name, in its own order and with its own `BY REFERENCE` and
  `BY VALUE` (HRLHLHPDF902). A parameter which it does not name has no address then, unless `STICKY-LINKAGE` keeps it
  (HRCDRHCDIR6S). Not yet in Java.
- Refused: `ENTRY` with another calling convention than the header, with
  `RETURNING`, or with `USING` in a program for CICS or IMS; and control reaching an `ENTRY`
  from the statement before it. HRLHLHPDF902 and HRPGRHPROG03 do not tell what happens then, nor
  do the pages listed in [What was looked for](#what-was-looked-for).
- An initial program starts in its initial state each time it is called (HRLHLHCPRO01U042), as
  after a `CANCEL`, so its entry points cannot be called after it came back.
- Refused in Java only: an `ENTRY` in a block of statements in another statement, as in an `IF`
  without its end, which HRLHLHPDF902 does not allow when translating to JVM COBOL; `NEXT SENTENCE`
  before an `ENTRY` of the same sentence; and a `CALL` of an entry point of a program which can be
  running then, or which has items after `USING` in its header, as Java has one object for each
  program and its parameters are fields of it.

`cobaltite test` runs the suite with the interpreter. With `--compiled` it compiles the suite as
`cobaltite compile` does (with `--clang` and `--native-lib` if they are given) and runs each test
case as a process of its own, as `-process:separate` has it: "one for the test runner and one for
each test case within the run", so that "the parent test runner process can log errors and continue
with the test run in the event of a test case failure" (GUID-E3D17BF8, in English in Visual COBOL
9.0). In that process the runtime calls the program and then the set-up, test case and teardown
entry points, has the unit test routines, and tells the runner what came of each call; the rules
and the messages are those of the interpreter, and the text report says `compiled` where it says
`interpreted` (test `test_suites_do_the_same_compiled_and_in_java` in
`apps/cobaltite-cli/tests/unit_test.rs`). With `--java` it translates the suite as `cobaltite java`
does, with a class `CobaltiteUnitTest` which runs a test case in the same way, compiles them with
`javac`, and runs each test case in a JVM of its own with `java`; both have to be on the `PATH`.
The text report says `in Java`. A run-time error tells where it happened, as in the interpreter, so the
messages are the same in all three runs; what Java does not translate, as a `CALL` of a program which is not
given, is refused before the run, with 42.

At the end of a test case the files which it left open are closed, also after a run-time error, so that what it wrote is
saved. If such a file cannot be written, the test case errored with `F could not be written`; after a run-time error that
error is told. All three runs do the same (tests `files_left_open_at_an_error_are_saved_guid_4f11d926` and
`files_left_open_which_cannot_be_written_guid_e3d17bf8`).

## The unit test routines

From the unit test routines (GUID-D6AC86CD), only in a test case which `cobaltite test` runs:

| Routine | Page | Takes |
| --- | --- | --- |
| `MFU_ASSERT_FAIL`, `MFUFMSG` | GUID-4F11D926, GUID-7412461D | the message by reference, its length by value |
| `MFU_ASSERT_FAIL_Z`, `MFUFMSGZ` | GUID-E42A30E9, GUID-655B7E7E | a message which ends with a null |

Refused: an item after `RETURNING` of the `CALL`, as the pages have none
([UCA040](../unspecified-behaviour.md#registered-points)), a length which is more than the item, a message without a null, these routines in the
set-up, the teardown or outside `cobaltite test`, and `MFU_GET_FILE` / `MFUGETF` (GUID-232346CA,
GUID-80E9EDC2), which are for data-driven tests.

## Options of the runner

These are the options of `mfurun` (GUID-E3D17BF8). Cobaltite's own options, such as `-I` or
`--project`, can be given as well.

| Option | |
| --- | --- |
| `-testcase:name,…` | Only these test cases, with names as the report shows them (`MFUT_…`), as in the sections of a test fixture file (GUID-D730F1F8). `-testcase:@file` is refused: no page tells how the file is written |
| `-verbose[:true\|false]` | What Cobaltite shows of each test case. The screen output is Cobaltite's own, not that of `mfurun` |
| `-ignore-return-code[:true\|false]` | The return code does not make a test case fail |
| `-report:printfile`, `noprintfile`, `junit`, `nojunit` | The text report (the default) and the JUnit reports |
| `-reportfile:file`, `-outdir:folder` | The name of the text report, by default `<suite>-report.txt`, and the folder of the reports, by default the current one. Without `-outdir` a suite in another folder is refused (42), unless there is no report: the description of `-outdir` puts the reports where the tests were run (GUID-E3D17BF8), and GUID-F0EE10E3 where the suite is (also in English, Visual COBOL 9.0) |
| `-junit-packname:name` | The package name of the JUnit reports, which they need |
| `-process:separate`, `-isolate:true` | The defaults; `single` and `false` are refused, as no page tells what the test cases then share |

All the other options are refused, with code 42: `-report:markdown`, `-report:timings-csv`,
`-trait`, the fixture files (`.mfu`, `-generate-mfu`), data-driven tests, `-jit`, the debugger,
`-application-exe`, `-jenkins-ci`, `-silk-central`, `-diagnostics-color`, `-high-res-timer`,
`-generate-flist` and `-shortcuts`.

`--coverage[=<file>]` and `COBALTITE_COVERAGE`, which are Cobaltite's own, count the statements,
procedures and branches of each test case, in a session named after it, interpreted and with
`--compiled`; with `--java` JaCoCo counts ([coverage.md](coverage.md#unit-tests)).

## Reports and exit codes

- The text report has the format of GUID-F0EE10E3: a test case which passed (`Completed / Passed`)
  or errored, with the time and the return code, and the summary. "Overall Result : Passed" is from
  CBVCEL00_1100_NAUT (p. 26). The first two lines name Cobaltite.
- The JUnit report, one file `TEST-<package>-<test case>.xml` for each test case (GUID-E3D17BF8),
  is as the picture of GUID-8BC34B95. A test case which errored has an `error` element, with the first
  line of the error as its message.
- An error is Cobaltite's message of what stopped the program, with its place in the source.
- How the reports tell a test case which failed no page shows: the Status line, the messages and the
  `<failure>` element. So a report with such a test case is not written, with code 42. Without
  reports (`-report:noprintfile`), the run tells it with code 1.
- The exit codes are those of GUID-C5A44CCA: 0 all passed, 1 one or more failed or errored, 32
  an invalid argument, 34 the suite is not there, 35 no such test case or none, 36 the sources have
  errors, 38 a report cannot be written, 42 what is refused.
- `--json`, which is Cobaltite's own, gives the outcome of each test case as one JSON document
  instead of the lines on standard output, with the same exit codes (json.md, "The document of test").
- The warnings of the points of behaviour which no manual settles and a level accepts
  ([unspecified behaviour](../unspecified-behaviour.md)), such as `UCA040`, go to standard error for each
  test case, as `cobaltite run` tells them. With `--json` they are the list `unspecified` of the test
  case; those of `--compiled` and `--java` are in its `errors`.
- What is refused at run time also ends the run with 42: STOP RUN in a test case, a return code
  which is not 0 from the program, the set-up or the teardown, and whatever the interpreter does
  not support.

## Not yet

- The metadata of test cases (`MFUM_`), data-driven tests (`MFUDS_`, `MFUDE_`), and the global entry
  points (`MFUGM_`, `MFUGA_`): a suite with such an entry point is refused. Timeouts and fixture files
  are not done either.
- The items `MFU-MD-…` and `MFU-DD-…`, whose descriptions no page gives in full, and
  `MFU-FAIL-RETURN-CODE`, whose value no page gives: `mfunit.cpy` does not have them, so a program
  which uses them does not compile.
- The restrictions of GUID-EA6054B9 (no native object-oriented COBOL nor syntax of the user interface
  in test cases) are not checked.

## What was looked for

- The text report of a failed test case, the `<failure>` element and the value of
  `MFU-FAIL-RETURN-CODE`: the MFUnit pages of Visual COBOL 5.0 to 11.0 and Enterprise Developer 5.0
  to 11.0 (Japanese; GUID-56868D50, GUID-D6AC86CD and GUID-10D3F8CE and the pages below them), and
  CBVCEL00_1100_NAUT and CBVCEL00_1100_01_JVUT. The examples use `MFU-FAIL-RETURN-CODE` but none
  gives its value. microfocus.com answers 403 to the English pages; of the 76 MFUnit pages of Visual
  COBOL 9.0 for Eclipse (UNIX), the Wayback Machine kept 59, captured in 2025
  (`http://web.archive.org/web/<capture>id_/https://www.microfocus.com/documentation/visual-cobol/vc90/EclUNIX/<page>`,
  each in `reference/micro-focus/visual-cobol-9.0-en-unix/sources.tsv`), and none of them shows these
  either: they say what the Japanese pages say, GUID-338FFB06 that a test case which runs to its end
  without a routine of failure or with return code zero passes, and GUID-5C286FF5 and GUID-82574520
  use `goback returning MFU-FAIL-RETURN-CODE` without its value. The other 17 were not
  kept.
- The same, again, in the English and Japanese pages of Visual COBOL and Enterprise
  Developer 7.0 to 12.0 on docs.rocketsoftware.com, through its search
  ([evidence.md](../evidence/micro-focus.md#mfunit-failed-test-cases)):
  - GUID-F0EE10E3 of 12.0 still shows only test cases which passed or errored;
  - GUID-82AD0B05 uses `MFU-FAIL-RETURN-CODE` without its value;
  - no page has a Status line for a failed test case or a `<failure>` element. The Jenkins example
    of 7.0 to 9.0 shows only the console: `Completed test case : … - Failed`.
- Falling into `ENTRY`: the page of the `ENTRY` statement in every version which is here, and none tells
  of it; each tells only of a `CALL` of the name. These are `lrpdf9` of Object COBOL 4.1 (also 4.1.20 for
  UNIX and Developer Suite 4.1.40), Net Express 3.0, 3.1 and 4.0 and Server Express 1.0 to 2.2 SP1, and
  the Japanese ones of Server Express 2.2 and 4.0 SP2. Also `lhpdf902` of Net Express 5.0 and Server
  Express 5.0, and HRLHLHPDF902 of Visual COBOL 3.0 to 11.0 and Enterprise Developer 2.1 to 11.0
  (Japanese). Besides these: HRPGRHPROG03 of Visual COBOL 11.0; `prlimi`, `prwrit` and `prcall` (entry
  points) of Object COBOL 4.1 and Server Express 2.0 and 4.0 SP2; `lhpdf40q` and `lhpdf620` of Server
  Express 4.0 SP2; and the class library source of Personal COBOL 1.1, which has no `ENTRY` statement.
  The PDFs of Net Express 5.0 in Japanese could not be read as text.
