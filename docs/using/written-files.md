# Files which a command writes over

Which files `-o` writes over, and what to do when a command refuses to write.

Related: [the output folder of analyze](../ai/graph-export/README.md#the-output-folder) · [coverage](../execution/coverage.md) · [formatter](formatter.md) · [all docs](../README.md)

**A command writes over its own earlier output, an empty file, and the file which `-o` names itself. It refuses any other file, and a file which it reads.** It knows most of its files by their form only, so [what you changed in some of them is lost](#what-is-not-noticed). It looks at all files before it writes the first one, so after a refusal none was written. The same command can be run into the same folder again and again.

| Command | Files | Written over if |
| --- | --- | --- |
| `java -o <folder>` | `<Class>.java` and the runtime, such as `Cobol.java` | nobody changed them |
| `java --classes -o <folder>` | `<Class>.class` too | `<Class>.java` of cobaltite is beside it |
| `probe -o <folder>` | `PROBE01.cbl` and the others | nobody changed them |
| `export -o <folder>` | `calls.csv` and the others | the first row has the columns of `export`, those of an [earlier version](contained-calls.md#what-changes-for-you) too |
| `--index <file>` of `export` and `find` | the index kept between runs | it is such an index |
| `parse -o <file or folder>` | `<name>.xml` | it is a tree of `parse`; two sources with one name are refused |
| `test` | the text report, the JUnit reports and, with `--coverage`, the file of coverage | they are such files |
| `coverage report --format html` | `index.html`, `f0.html` and so on | they are such reports |
| `coverage merge`, `coverage dump`, `coverage jacoco`, `run --coverage`, `COBALTITE_COVERAGE` | the file of coverage | it is a file of coverage |
| a program in Java with `-Dcobaltite.record=<file>` | the [record](../execution/coverage.md#run-it-with-a-record), to which each run is added | it is such a record; else the run says so and goes on |
| `compile -o <program>` | the program; `<program>.ll` with `--emit-llvm` | it is a program; it is LLVM IR of cobaltite |
| `sql -o`, `probe <files> -o`, `coverage report -o` in the other formats | the file named | always, unless the command reads it |
| `format` | the sources | always: that is what it is for. `--check` writes nothing |

`analyze` has [rules of its own](../ai/graph-export/README.md#the-output-folder), as it also removes files.

`.cobaltite/` and `.cobaltite-analyze/` in a project are folders of cobaltite, for what it keeps between runs. Put no file of yours there: `index.json` and `names.json` in them are written anew whatever they hold.

## What is not noticed

- **Changes by hand in a CSV of `export`, an XML of `parse`, an HTML page or a report of `test`** are lost at the next run into the same place. Keep a changed one under another name.
- **A class file of yours beside a Java source of cobaltite with its name**, such as your `Hello.class` beside the `Hello.java` of cobaltite, is written over by `java --classes`.

## When a command refuses

```
out/Hello.java: this file is not from cobaltite, or was changed since. Nothing was written; move it away, or give another place
```

The exit status is 2 (`coverage report --format html` and `coverage dump`: 3, `coverage jacoco`: 1, `test`: 38). Give another folder, or move the file away:

```
cobaltite java -o out2 hello.cbl
```

- **A Java class or a probe which you changed**: two comment lines at its end tell cobaltite whether it was changed. To have the new translation, move your file away, translate again, and compare the two. Line ends changed by Git do not count.
- **Two files of one command at one place**, such as `export -o out --index ./out/calls.csv`: `two of the files to write have this name`, however the path is written. An earlier Cobaltite ended with 0 for `--index ./out/calls.csv`, and the table took the place of the index. Give the index another name.
- **Java classes and probes of a cobaltite which did not write these two lines** are written over only if the new text is the same. Remove them once, the Java classes together with their `.class` files.

`run` and a compiled program which find another file at the place of the counts execute the program as always, and tell at the end:

```
counts.json: not a file of cobaltite coverage, so it was left as it is and the counts were not written
```
