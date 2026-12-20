# Machine-readable output (`--json`)

`cobaltite check --json` writes its outcome as one JSON document on standard output, for tools
and for AI agents which develop COBOL. Positions and names are written as in the CFG/DFD export
(graph-export.md, "Ids" and "Positions"), so the two can be joined.

The tests are `apps/cobaltite-cli/tests/json.rs`.

## The document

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
- `command`: `check`.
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
| `kind` | the word of the text output: `syntax`, `dialect`, `preprocessing`, `problem`, `uncertain`, `remark` |
| `id` | the ID of the message: for a remark its lint rule (`lint.<group>.<name>`, see [lint.md](lint.md)); `null` for the other messages, which have no ID yet |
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

These are the same with and without `--json`. `--json` with another command than `check` is
refused with code 2.
