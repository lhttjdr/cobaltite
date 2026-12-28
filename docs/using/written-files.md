# Files which a command writes over

Which files `-o` writes over, and what to do when a command refuses to write.

Related: [the output folder of analyze](../ai/graph-export/README.md#the-output-folder) · [coverage](../execution/coverage.md) · [formatter](formatter.md) · [all docs](../README.md)

**A command writes over its own earlier output, an empty file, and the file which `-o` names itself. It refuses any other file, and a file which it reads.** It looks at all files before it writes the first one, so after a refusal none was written. The same command can be run into the same folder again and again.

| Command | Files | Written over if |
| --- | --- | --- |
| `java -o <folder>` | `<Class>.java` and the runtime, such as `Cobol.java` | nobody changed them |
| `probe -o <folder>` | `PROBE01.cbl` and the others | nobody changed them |
| `export -o <folder>` | `calls.csv` and the others | the first row has the columns of `export` |
| `parse -o <file or folder>` | `<name>.xml` | it is a tree of `parse`; two sources with one name are refused |
| `test` | the text report, the JUnit reports and, with `--coverage`, the file of coverage | they are such files |
| `coverage report --format html` | `index.html`, `f0.html` and so on | they are such reports |
| `coverage merge`, `coverage dump`, `coverage jacoco`, `run --coverage`, `COBALTITE_COVERAGE` | the file of coverage | it is a file of coverage |
| `compile -o <program>` | the program; `<program>.ll` with `--emit-llvm` | it is a program; it is LLVM IR of cobaltite |
| `sql -o`, `probe <files> -o`, `coverage report -o` in the other formats | the file named | always, unless the command reads it |
| `format` | the sources | always: that is what it is for. `--check` writes nothing |

`analyze` has [rules of its own](../ai/graph-export/README.md#the-output-folder), as it also removes files.

## When a command refuses

```
out/Hello.java: this file is not from cobaltite, or was changed since. Nothing was written; move it away, or give -o another place
```

The exit status is 2 (`coverage report --format html` and `coverage dump`: 3, `coverage jacoco`: 1, `test`: 38). Give another folder, or move the file away:

```
cobaltite java -o out2 hello.cbl
```

- **A Java class or a probe which you changed**: two comment lines at its end tell cobaltite whether it was changed. To have the new translation, move your file away, translate again, and compare the two. Line ends changed by Git do not count.
- **Java classes and probes of a cobaltite which did not write these two lines** are written over only if the new text is the same. Remove them once.

`run` and a compiled program which find another file at the place of the counts execute the program as always, and tell at the end:

```
counts.json: not a file of cobaltite coverage, so it was left as it is and the counts were not written
```
