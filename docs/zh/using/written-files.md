# 命令会覆盖哪些文件

`-o` 会覆盖哪些文件，以及命令拒绝写入时怎么办。

相关：[analyze 的输出目录](../ai/graph-export/README.md#输出目录) · [coverage](../execution/coverage.md) · [formatter](formatter.md) · [全部文档](../README.md)

**命令只覆盖自己以前的输出、空文件，以及 `-o` 直接指定的文件。其他文件和命令要读取的文件一律拒绝覆盖**。大多数文件只凭格式识别，因此[其中一些文件里您改过的内容会丢失](#不会察觉的情况)。写第一个文件之前会先检查所有文件，所以被拒绝时一个文件都没有写。同一个命令可以反复写入同一个目录。

| 命令 | 文件 | 何时覆盖 |
| --- | --- | --- |
| `java -o <folder>` | `<Class>.java` 和运行时（如 `Cobol.java`） | 没有人改过 |
| `java --classes -o <folder>` | 还有 `<Class>.class` | 旁边有 cobaltite 的 `<Class>.java` |
| `probe -o <folder>` | `PROBE01.cbl` 等 | 没有人改过 |
| `export -o <folder>` | `calls.csv` 等 | 第一行是 `export` 的列名，[较早版本](contained-calls.md#对您有什么变化)的列名也算 |
| `export` 和 `find` 的 `--index <file>` | 两次运行之间保存的索引 | 是这种索引 |
| `parse -o <file or folder>` | `<name>.xml` | 是 `parse` 写的树；两个同名的源文件会被拒绝 |
| `test` | 文本报告、JUnit 报告，使用 `--coverage` 时还有覆盖率文件 | 是这类文件 |
| `coverage report --format html` | `index.html`、`f0.html` 等 | 是这类报告 |
| `coverage merge`、`coverage dump`、`coverage jacoco`、`run --coverage`、`COBALTITE_COVERAGE` | 覆盖率文件 | 是覆盖率文件 |
| 带 `-Dcobaltite.record=<file>` 的 Java 程序 | [记录](../execution/coverage.md#运行时写下记录)，每次运行追加到其中 | 是这样的记录；否则运行给出提示并继续 |
| `compile -o <program>` | 程序；使用 `--emit-llvm` 时为 `<program>.ll` | 是程序；是 cobaltite 的 LLVM IR |
| `sql -o`、`probe <files> -o`、其他格式的 `coverage report -o` | 指定的文件 | 总是覆盖，除非命令要读取它 |
| `format` | 源文件 | 总是覆盖，这正是它的用途。`--check` 不写任何文件 |

`analyze` 还会删除文件，因此有[自己的规则](../ai/graph-export/README.md#输出目录)。

项目中的 `.cobaltite/` 和 `.cobaltite-analyze/` 是 cobaltite 的目录，用来保存两次运行之间的内容。不要把您的文件放进去：其中的 `index.json` 和 `names.json` 无论内容是什么都会重写。

## 不会察觉的情况

- **手工改过的 `export` 的 CSV、`parse` 的 XML、HTML 页面和 `test` 的报告**，下次写到同一位置时改动会丢失。改过的文件请另存为别的名字。
- **cobaltite 的 Java 源文件旁边您自己的同名类文件**，例如 cobaltite 的 `Hello.java` 旁边您的 `Hello.class`，会被 `java --classes` 覆盖。

## 命令拒绝时

```
out/Hello.java: this file is not from cobaltite, or was changed since. Nothing was written; move it away, or give another place
```

退出码是 2（`coverage report --format html` 和 `coverage dump` 为 3，`coverage jacoco` 为 1，`test` 为 38）。请指定另一个目录，或把该文件移走：

```
cobaltite java -o out2 hello.cbl
```

- **您改过的 Java 类或 probe 程序**：文件末尾的两行注释让 cobaltite 知道它是否被改过。需要新的翻译时，请先移走您的文件，重新翻译，再比较两者。Git 改变的换行符不算改动。
- **同一命令的两个文件在同一位置**，例如 `export -o out --index ./out/calls.csv`：`two of the files to write have this name`，无论路径怎样写。较早的 Cobaltite 对 `--index ./out/calls.csv` 以 0 结束，表取代了索引。请给索引另一个名称。
- **没有这两行注释的旧版 cobaltite 写的 Java 类和 probe 程序**，只有新内容与它相同时才会覆盖。请删除一次，Java 类要连同它的 `.class` 文件一起删除。

`run` 和编译后的程序在计数文件的位置发现其他文件时，照常执行程序，并在结束时提示：

```
counts.json: not a file of cobaltite coverage, so it was left as it is and the counts were not written
```
