# What the commands write over

What a command does with a file which is already where it writes. What a user sees: [the guide](../docs/using/written-files.md). Cases: [cases/written-files.tsv](cases/written-files.tsv). The folder of `analyze` has [a page of its own](analyze-output.md).

## Purpose and limits

No command writes over a file which it did not make, unless the user names that file. None of these commands removes a file of the user.

## Parts

- `apps/cobaltite-cli/src/targets.rs`: `checked`, the rule for all commands; `marked`, the lines at the end of Java classes and probes; `write`, which writes a file whole or not at all; `own_folder`, a temporary folder of the run.
- `java.rs`, `probe.rs`, `project.rs` (export, and `--index` of export and find), `main.rs` (parse, format), `compile.rs`, `sql.rs`, `unit_test.rs`, `coverage.rs` and `coverage_report.rs` name their files and by what each is known (`Made`).
- `crates/cobaltite-native/src/coverage.rs`: the same check of the file of coverage for compiled programs.

## Data and states

| `Made` | By what a file is known | Used for |
| --- | --- | --- |
| `Named` | the user named it | `sql`, measured rules of `probe`, `coverage report` but for HTML |
| `Marked` | two comment lines at its end with the SHA-256 of the lines above, without CR; or the same text without them | Java classes and runtime, probes |
| `Shape` | its first text, and one within it | CSV of `export`, XML of `parse`, LLVM IR, HTML, reports of `test` |
| `Coverage` | `"format": "cobaltite-coverage"` | `coverage merge` and `dump`; `run`, `jacoco` and compiled programs check the same where they write |
| `Index` | JSON with the numbers `form` and `runs` and the object `files` | `--index` of `export` and `find` |
| `Program` | the first bytes of a program for Linux, Windows or macOS | `compile` |

An empty file, a device and a pipe hold nothing to lose.

## Steps

1. All files to write are known. Two of one name are refused, by whatever path the name is written (`place`: separators, `.`, `..`, links), and so is a file which was read (the sources, the inputs, for `sql` the copybooks too).
2. Each file which is there is read and has to be known.
3. The files are written, each to a new file beside it which takes its place. A link stays, and so do the permissions. A file with other names (hard links) is written in place on Linux and macOS, so that they keep one text.

`export` and `find` do steps 1 and 2 before the project is indexed, for the file of `--index` and the tables together. `test` does them before a test case is executed, `coverage dump` before it asks the program, as `--reset` makes that forget its counts.

## Decisions

- Java classes and probes are for people to go on with, so a changed one is refused; a hash tells. The lines are at the end, as the line tables of the classes and the messages name lines.
- Reports and tables are not for changes: their form is enough, and those of earlier versions are known too.
- A list of the files written, beside them, was ruled out: it would be one more file in the folder of the user, and it would not know earlier outputs.
- `run` and compiled programs do not stop for a wrong file of coverage: the program is what the user wants. They tell it at the end and leave the file.
- `java --classes`: a class file has no mark. It is from an earlier run if its Java source, checked before, is beside it.
- `.cobaltite/` and `.cobaltite-analyze/` in the project are folders of cobaltite: `index.json` and `names.json` in them are written anew whatever they hold.
- `test --compiled`, `test --java` and `analyze --program` work in a temporary folder which they made, so only that is removed.
- No option forces a file: who wants it moves the old one away.

## Refusals

Before the first file is written: status 2; `coverage report --format html` and `coverage dump` 3, `coverage jacoco` 1, `test` 38.

## Known limits

- A report or table which somebody changed is written over, as its form is the same.
- `java --classes`: a class file of the user beside a Java source of cobaltite with its name is written over.
- A file which is written anew belongs to the user who runs the command. On Windows a hard link is cut.
- `analyze --program` needs room in the temporary folder of the system: for the unit files of all sources if none has the name.
- `format` writes its sources, and the desktop application the file chosen in its save dialog, which asks itself, and `cobaltite.toml` when the user saves it. `mcs` writes the files which its configuration names. The language server writes none.
