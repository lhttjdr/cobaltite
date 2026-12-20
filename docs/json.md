# Machine-readable output (`--json`)

`cobaltite check --json`, `cobaltite lint --json`, `cobaltite run --json` and `cobaltite test --json` write their outcome as
one JSON document on standard output, for tools and for AI agents which develop COBOL. Positions and names are written as in the CFG/DFD export
(graph-export.md, "Ids" and "Positions"), so the two can be joined.

The tests are `apps/cobaltite-cli/tests/json.rs`.

## The document of check

```json
{
  "version": 1,
  "command": "check",
  "files": ["src/MAIN.cbl"],
  "diagnostics": [
    {
      "severity": "error",
      "kind": "problem",
      "id": null,
      "text": "UNDEFINED-ONE is not defined",
      "position": {
        "file": "src/INNER.cpy", "line": 1, "column": 22, "end_line": 1, "end_column": 34,
        "copy": [
          { "file": "src/MAIN.cbl", "line": 7, "column": 12 },
          { "file": "src/OUTER.cpy", "line": 2, "column": 14 }
        ]
      }
    }
  ],
  "summary": { "errors": 1, "warnings": 0, "infos": 0 },
  "exit": 1
}
```

- `version`: the version of the format, now 1. It changes only when a field changes its meaning or
  goes away. New fields can come without a new version, so a reader should ignore fields it does
  not know.
- `command`: `check` (for lint, `lint`, see [The document of lint](#the-document-of-lint)).
- `files`: the files which were checked, as `file` of a position gives them.
- `diagnostics`: in the order of the files. In each file, first those of the parser, then those of
  the checks. Last come those of the calls between the files.
- `summary`: how many diagnostics there are of each severity.
- `exit`: the exit code, which is also that of the process.
- The document is written on one line. Nothing else is written on standard output. Standard error
  then only has what ends the command before there is a document (exit codes 2 and 3).

## Diagnostics

| Field | What it is |
|---|---|
| `severity` | `error`, `warning` or `info` |
| `kind` | the word of the text output: `syntax`, `dialect`, `preprocessing`, `problem`, `uncertain`, `remark`, `lint` |
| `id` | the ID of the message: for a remark its lint rule, for a finding of `lint` the rule (`lint.<group>.<name>`, see [lint.md](lint.md)); `null` for the other messages, which have no ID yet |
| `text` | the message, as the text output has it |
| `position` | where it is (see below); only `file` and `copy` when it has no place in the file |

How the kinds map to severities:

| Kind | Severity | Counted for exit code 1 | What it is |
|---|---|---|---|
| `syntax` | `error` | yes, when the file could not be parsed | the parser's errors, and "Could not parse FILE" |
| `syntax` | `warning` | no | the parser's warnings |
| `dialect` | `error` | yes | what `--strict` finds which check counts as problems |
| `preprocessing` | `warning` | no | the preprocessor's problems, such as a missing copybook |
| `problem` | `error` | yes | a certain problem |
| `uncertain` | `warning` | no | a problem which may be due to missing copybooks or unsupported syntax |
| `remark` | `info` | no | a remark |
| `lint` | the severity of the rule | yes for `error` and `warning` | a finding of a rule of the linter (`lint --json`, see [lint.md](lint.md)) |

IDs, related places and fixes are reserved:

- An ID is lowercase, with dots between namespaces: `<tool>.<group>.<name>`. Check's own messages
  will be `check.<group>.<name>`, and those of the linter `lint.<group>.<name>`. An ID is kept once
  given, and one which goes away is not used again.
- `related`, when there is one: `[{"position": P, "text": "..."}]`.
- `fixes`, when there is one: `[{"text": "...", "edits": [{"position": P, "replacement": "..."}]}]`.
  An edit replaces the characters from `line`/`column` to `end_line`/`end_column`, both included.
  An empty replacement deletes them. An insertion has `end_column` = `column` - 1 on the same line.

## Positions

| Field | What it is |
|---|---|
| `file` | the file of the text: relative to the project (`--project`), else to the current folder, with `/`. When the text is in a copybook, it is the copybook. A file outside that folder keeps its full path |
| `line`, `column` | where the text starts. Both count from 1. The column is that of the character in the physical line, counted in characters (not UTF-8 bytes): in fixed form, area A starts at column 8 |
| `end_line`, `end_column` | the last character, included. Left out when it is not known, or when the text ends in another copybook |
| `copy` | the COPY statements (and EXEC SQL INCLUDE statements) which the text came through, the one in the program first. Each is `{"file", "line", "column"}` of the statement. `[]` when the text is not from a copybook |

The COPY chain needs `--preprocess`. Without it, copybooks are not read, and their text is not
checked.

## Exit codes

| Code | `check` |
|---|---|
| 0 | nothing counted: no certain problem, and every file could be parsed |
| 1 | a certain problem, a `dialect` diagnostic, or a file which could not be parsed |
| 2 | the command line or a description is wrong; nothing was checked, and there is no document |
| 3 | a file could not be read, or the output could not be written; there is no document |

These are the same with and without `--json`. `--json` with another command than `check`, `lint`,
`run` and `test` is refused with code 2.

## The document of lint

`cobaltite lint --json` gives the document of check with `"command": "lint"` ([lint.md](lint.md), Output):

- `diagnostics` are those of check, as check gives them (`problem`, `uncertain`, `syntax`, `dialect`,
  `preprocessing`, with `id` null), and the findings of the rules: `kind` is `lint`, `id` is the rule,
  and `severity` its severity under the settings (`error`, `warning` or `info`; a rule which is `off`
  is not there). The remarks of check are among the findings of the rules, not of kind `remark`.
- `files` and `summary` as in check. `exit`: 1 when an error was found, or a finding of error or
  warning; a finding of info does not count.
- The order: in each file, the diagnostics of the parser, then the errors and uncertain findings,
  then the findings of the rules. After the files come the findings of the calls between the files,
  then the suppression comments which turned off nothing (`lint.meta.unused-allow`,
  `lint.meta.bad-allow`), for each file.

## The document of run

```json
{
  "version": 1,
  "command": "run",
  "files": ["FAIL.cbl"],
  "diagnostics": [],
  "end": "error",
  "return_code": null,
  "failure": {
    "text": "there is no program \"NOT-THERE\"",
    "position": { "file": "FAILING.cpy", "line": 1, "column": 12 }
  },
  "output": "BEFORE\n",
  "errors": "",
  "exit": 3
}
```

- `version`, `command` (`run`), `files` and `exit` are as in the document of check.
- `diagnostics`: those of reading the sources, as check gives them, and `not-executable` for what
  the sources have which cannot be executed. Then, as `info` without a position: `assumed` for the
  rules which what the program does depends on and which are only assumed, `unused` for what the
  description of the input has and the program did not need.
- `end`: how the run ended.

| `end` | What happened | `exit` |
|---|---|---|
| `returned` | the run unit ended: STOP RUN, or GOBACK of the first program | the return code, its low 8 bits |
| `error` | the program did something wrong, or what is not supported; `failure` tells what and where | 3 |
| `input` | the description of the input does not fit the programs; nothing was executed | 3 |
| `output` | what the program displays could not be written | 3 |
| `not-run` | a source has mistakes, or what cannot be executed; nothing was executed | 1 |

- `return_code`: the return code (RETURN-CODE) when the run unit ended, else `null`.
- `failure`: `{"text", "position"}` for `error`, `input` and `output`, else `null`. The
  position of a run-time error has no `copy`, as the executed program does not keep the COPY
  statements yet. The position of the others is `null`.
- `output`: what the program displayed on standard output. `errors`: what it displayed upon
  SYSERR (standard error). When the bytes are not UTF-8, the field is `null`, and
  `output_hex` or `errors_hex` has the bytes in hex.
- With `--json`, ACCEPT still reads standard input, and the console is not used, even when standard
  input and output are a terminal.

The exit code of run is the return code, so 1, 2 and 3 can also be return codes. `end` tells
which it is. Without `--json`, the exit codes are the same: 2 for the command line or a
description which is wrong, and 3 for a source which cannot be read, without a document.

## The document of test

`cobaltite test --json` runs the test cases of the Micro Focus Unit Testing Framework as without
`--json` (mfunit.md), and tells each in the document instead of the lines on standard output.
The reports are still written as the options of the runner say.

```json
{
  "version": 1,
  "command": "test",
  "files": ["suite.cbl"],
  "diagnostics": [],
  "cases": [
    { "name": "MFUT_Passes", "outcome": "passed", "return_code": 0, "messages": [], "error": null,
      "millis": 3, "output": "fine\n", "errors": "" },
    { "name": "MFUT_Asserts", "outcome": "failed", "return_code": 0, "messages": ["Condition 6 has failed."],
      "error": null, "millis": 1, "output": "", "errors": "" },
    { "name": "MFUT_Errs", "outcome": "errored", "return_code": null, "messages": [],
      "error": { "text": "there is no program \"NoSuchProgram\"", "position": { "file": "suite.cbl", "line": 19, "column": 8 } },
      "millis": 1, "output": "", "errors": "before\n" }
  ],
  "summary": { "run": 3, "passed": 1, "failed": 1, "errored": 1 },
  "exit": 1
}
```

- `version`, `command` (`test`), `files` and `exit` are as in the document of check.
- `diagnostics`: as in the document of run.
- `cases`: the test cases in the order they ran.

| Field | What it is |
|---|---|
| `name` | the name of the entry point, as the reports have it |
| `outcome` | `passed`, `failed` or `errored` |
| `return_code` | the RETURN-CODE of the test case; `null` when it errored |
| `messages` | the messages of the unit test routines, such as MFU-ASSERT-FAIL-Z, in order |
| `error` | for `errored`: `{"text", "position"}`; else `null` |
| `millis` | how long it ran, in milliseconds |
| `output`, `errors` | what it displayed, and displayed upon SYSERR, as in the document of run |

- A test case fails with a return code which is not 0 (unless `-ignore-return-code`), or with a
  message of a unit test routine (GUID-338FFB06).
- With `--compiled` and `--java` each test case runs as a process of its own. Its output is taken
  into the document as well. The position of an error is then `null`, and its text starts with the
  place, as without `--json`.
- `summary`: how many test cases ran, passed, failed and errored.

The exit codes are those of the runner (GUID-C5A44CCA, mfunit.md), with and without `--json`:

| Code | `test` | Document |
|---|---|---|
| 0 | all passed | yes |
| 1 | one or more failed or errored | yes |
| 36 | the sources have errors | yes, with the diagnostics and no test case; not when the suite which was read cannot be compiled (`--compiled`) or translated (`--java`) |
| 32, 34, 35, 38, 42 | an invalid argument, no suite, no such test case, a report which cannot be written, what is refused | no; standard error tells why |
