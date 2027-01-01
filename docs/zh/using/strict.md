# 严格模式报告较晚的语法时（Micro Focus）

`--strict` 指出所设版本没有某种形式、它由较晚的版本带来时，应改写或设置什么。

相关：[各版本的语法及依据](../dialects/compatibility-notes/diagrams.md#级别-11-和-12-的书) · [版本之间的差别](../dialects/dialect-versions.md) · [全部文档](../README.md)

**用 `--strict`，或在 `cobaltite.toml` 中写 `strict = true`，并且所设版本早于程序使用的某种形式时，程序受影响。**

| 严格模式的设置方式 | `check` 和 `lint` | `run`、`compile` 和 `java` |
| --- | --- | --- |
| 命令行上的 `--strict` | 把该形式算作问题 | 给出消息并停止：不执行也不转换任何内容 |
| `cobaltite.toml` 中的 `strict = true`，配合 `--project` | 把该形式算作问题 | 把消息作为警告给出，并执行或转换程序 |
| 都没有 | 不报告 | 不报告 |

- **在项目中，`strict = true` 不会让 `run`、`compile` 或 `java` 停止。** 如果希望程序被拦下，请先运行 `cobaltite check --project .`。`--strict` 不能与 `--project` 同时使用。
- 不带版本（如 `--dialect MF`）时，本页的内容都不报告。
- `run`、`compile` 和 `java` 还可能因另一个原因拒绝某个版本：[它的存储规则未知](#存储规则未知的版本)。

## 哪种形式从哪个版本开始

| 形式 | 从何时起 | 在此之前怎样写 |
| --- | --- | --- |
| 级别 78 的值中的括号、`EXCLUSIVE OR`、`NOT`、`SIZE OF`、数值的 `LENGTH OF` | 5.0（级别 20） | [每一步用一个常量，并用 `LENGTH OF`](#级别-78-的常量) |
| 带 `ENCODING` 或 `VALIDATING` 的 `XML PARSE` | Visual COBOL R4（级别 16） | 不带该短语的 `XML PARSE` |
| 带 `RETURNING NATIONAL` 的 `XML PARSE` | 级别 14 | 不带该短语的 `XML PARSE` |
| `ASSEMBLY-ATTRIBUTES` | Net Express 5.0、Server Express 5.0 | 没有替代：它属于托管 COBOL |
| 作为下标的算术表达式，如 `E(J * 2)` | Server Express 4.0 SP1 | 用 `COMPUTE` 存入数据项，再用该项作下标。`E(J + 1)` 在每个版本都接受 |
| 算术表达式中的 `B-AND`、`B-OR`、`B-XOR`、`B-EXOR` 和 `B-NOT` | Server Express 4.0 SP2、Net Express 5.0 | `CALL` 库例程 `CBL_AND`、`CBL_OR`、`CBL_XOR` 和 `CBL_NOT`（[它们的作用](library-routines.md)） |
| 作为 `CALL` 或 `INVOKE` 参数的算术表达式 | Net Express 4.0（级别 12） | 用 `COMPUTE` 存入数据项，再用该项作参数 |
| 带 `AS NESTED` 或 `AS` 原型的 `CALL` | Net Express 4.0（级别 12） | 只写名称的 `CALL` |
| `INVOKE` 中的 `OMITTED` | Net Express 4.0（级别 12） | 写一个参数 |
| 表中的 `VALUE … FROM` | Net Express 4.0（级别 12） | 用 `MOVE` 给元素赋值 |
| `INHERITS` 后的多个类 | Net Express 4.0（级别 12） | 一个类 |

## 级别 78 的常量

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-NO PIC X(4).
       78 MAX-LEN VALUE (2 + 3) * 4.
       78 CODE-LEN VALUE SIZE OF CODE-NO.
       PROCEDURE DIVISION.
           DISPLAY MAX-LEN " " CODE-LEN
           STOP RUN.
```

```sh
cobaltite check --strict --dialect MF:VC-2.3 SIZES.cbl
```

```
… (: … (MFLEVEL 18) does not have this …, which came with 20.
… SIZE: … (MFLEVEL 18) does not have this …, which came with 20.
```

- **如果您的编译器接受这个程序，** 说明版本设得过低。请在 `cobaltite.toml` 中或命令行上设置您使用的版本：

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-5.0"
strict = true
rules = ["MF"]
```

```sh
cobaltite check --project . SIZES.cbl
cobaltite run --project . SIZES.cbl
cobaltite check --strict --dialect MF:VC-5.0 --rules MF SIZES.cbl
cobaltite run --strict --dialect MF:VC-5.0 --rules MF SIZES.cbl
```

  在 5.0 上，`run`、`compile` 和 `java` 需要 `rules` 或 `--rules`：见[下文](#存储规则未知的版本)。

- **如果版本没有设错，** 您的编译器就没有这种形式。给括号中的每一部分单独定义一个常量，并把 `SIZE OF` 写成 `LENGTH OF`。用下面几行代替那两行，在每个版本上值都相同：

```cobol
       78 PART-LEN VALUE 2 + 3.
       78 MAX-LEN VALUE PART-LEN * 4.
       78 CODE-LEN VALUE LENGTH OF CODE-NO.
```

- **不要只去掉括号。** 运算符从左到右计算，所以 `4 * 2 + 3` 不等于 `4 * (2 + 3)`。
- **如果不想报告，** 去掉 `--strict`，或写 `strict = false`。这样就不会再提示该版本的编译器可能拒绝这个程序。

## 存储规则未知的版本

**在 2.1 之前以及 3.0 到 7.0，无论是否使用严格模式，`run`、`compile` 和 `java` 还会询问数据如何存储。请在 `[source]` 下设置 `rules = ["MF"]`，或给出 `--rules MF`。** 没有它时，它们给出下面的消息并停止，`check` 则把它作为警告：

```
The storage rules of … are not known: give them with …
```

- 2.1 到 2.3 Update 2 以及 8.0 到 12.0 不需要，因为这些版本的存储页面已经读过；不带版本时也不需要。在这些版本，`rules = ["MF"]` 和 `--rules MF` 不改变任何结果，可以保留。
- **这个选择的含义：** 数据按 `MF` 的规则（即 11.0 的规则）存放，包括各种用途的字节数、符号和对齐。没有人核对过您的版本是否相同。如果不同，文件中的记录、组项以及传给其他程序的数据，其字节可能与您的编译器不一样。
- 如果您知道自己的版本以另一种方式存储数据，请指定自己的[规则文件](../execution/semantic-rules.md)来代替 `MF`。
- `rules` 和 `--rules` 不改变严格模式报告的内容。
