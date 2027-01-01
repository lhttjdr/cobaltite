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
- **如果不想报告，** 去掉 `--strict`，或写 `strict = false`。这样就不会再提示该版本的编译器可能拒绝这个程序，不过在 Micro Focus 9.0，如果把那里新保留的八个单词之一当作名字，仍会给出警告（见下文）。

## 存储规则未知的版本

**在 2.1 之前以及 3.0 到 7.0，无论是否使用严格模式，`run`、`compile` 和 `java` 还会询问数据如何存储。请在 `[source]` 下设置 `rules = ["MF"]`，或给出 `--rules MF`。** 没有它时，它们给出下面的消息并停止，`check` 则把它作为警告：

```
The storage rules of … are not known: give them with …
```

- 2.1 到 2.3 Update 2 以及 8.0 到 12.0 不需要，因为这些版本的存储页面已经读过；不带版本时也不需要。在这些版本，`rules = ["MF"]` 和 `--rules MF` 不改变任何结果，可以保留。
- **这个选择的含义：** 数据按 `MF` 的规则（即 11.0 的规则）存放，包括各种用途的字节数、符号和对齐。没有人核对过您的版本是否相同。如果不同，文件中的记录、组项以及传给其他程序的数据，其字节可能与您的编译器不一样。
- 如果您知道自己的版本以另一种方式存储数据，请指定自己的[规则文件](../execution/semantic-rules.md)来代替 `MF`。
- `rules` 和 `--rules` 不改变严格模式报告的内容。

## Micro Focus 9.0 保留的名字

**在 Micro Focus 9.0，不使用 `--strict` 时，把 9.0 新保留的八个单词之一用作名字，会给出警告，程序照常运行。** 这八个单词是 `ALLOCATE`、`FREE`、`JSON`、`END-JSON`、`JSON-CODE`、`JSON-STATUS`、`DECLARE` 和 `POINTER-32`（HRLHLHARES01U005；ppu1743704978514）。`run`、`compile`、`java`、`check` 和 `lint` 都在名字处显示该警告，它不阻止任何操作。
```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       01 JSON PIC X(4) VALUE "ABCD".
       PROCEDURE DIVISION.
           MOVE JSON TO X
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF NAMES.cbl
```

```
JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and is used as a name. Give it another name, or put $SET REMOVE"JSON" or $SET MFLEVEL"18" at the start of the source (ppu1743704978514).
```

- **要保留这个名字，** 在源程序开头写 `$SET REMOVE"JSON"` 或 `$SET MFLEVEL"18"`，或者给数据项换个名字。`MFLEVEL"18"` 为整个程序设置保留字的级别；这样 `check` 和 `lint` 不报告，`--strict` 也通过。
```cobol
      $SET REMOVE"JSON"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       01 JSON PIC X(4) VALUE "ABCD".
       PROCEDURE DIVISION.
           MOVE JSON TO X
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF NAMES.cbl
```

  它打印 `ABCD`。

- **`FREE` 和 `ALLOCATE`** 的警告相同，但警告只写 `REMOVE`：`$SET MFLEVEL"18"` 不能阻止 9.0 的语法把 `MOVE FREE TO X` 读成语句 `MOVE` 和 `FREE TO X`。
```
FREE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and is used as a name. Give it another name, or put $SET REMOVE"FREE" at the start of the source (ppu1743704978514).
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ALLOC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ALLOCATE PIC X(4) VALUE "WXYZ".
       01 X PIC X(4) VALUE "WXYZ".
       PROCEDURE DIVISION.
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF ALLOC.cbl
```

```
ALLOCATE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and is used as a name. Give it another name, or put $SET REMOVE"ALLOCATE" at the start of the source (ppu1743704978514).
```

  `$SET REMOVE"ALLOCATE"` 或 `$SET REMOVE"FREE"` 会去掉警告。`$SET MFLEVEL"18"` 也会去掉它，但不能阻止 `MOVE FREE TO X` 和 `MOVE ALLOCATE TO X` 被读成两条语句（`TO is not defined` 或 `not understood: TO X`，以及 `not supported: MOVE`）。

- **程序完全没有声明的单词** 如果是 `JSON`、`END-JSON`、`DECLARE` 和 `POINTER-32` 之一，会报告为未定义，原因就是这个保留字。
```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNDEF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY JSON
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF UNDEF.cbl
```

```
JSON is not defined: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22). Give it another name, or declare it and put $SET REMOVE"JSON" or $SET MFLEVEL"18" at the start of the source (ppu1743704978514).
```

- **要使用这个名字，** 声明该数据项，并在源程序开头写 `$SET REMOVE"JSON"` 或 `$SET MFLEVEL"18"`。只写指令仍然会得到 `JSON is not defined`。
```cobol
      $SET REMOVE"JSON"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DECL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 JSON PIC X(4) VALUE "ABCD".
       PROCEDURE DIVISION.
           DISPLAY JSON
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF DECL.cbl
```

  它打印 `ABCD`。用 `$SET MFLEVEL"18"` 也一样。

- **`MOVE FREE TO X`** 在 9.0 被读成 `MOVE` 和 `FREE TO X`：未定义的名字是 `TO`，消息会点出 `FREE` 和它前面的动词。请在源程序开头写 `$SET REMOVE"FREE"` 并声明 `FREE`。
```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FRX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       PROCEDURE DIVISION.
           MOVE FREE TO X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF FRX.cbl
```

```
TO is not defined: FREE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22) and starts a FREE statement, so MOVE has no operand. To use FREE as a name, give it another name, or declare FREE and put $SET REMOVE"FREE" at the start of the source (ppu1743704978514).
```

```cobol
      $SET REMOVE"FREE"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FREE PIC X(4) VALUE "ABCD".
       01 X PIC X(4).
       PROCEDURE DIVISION.
           MOVE FREE TO X
           DISPLAY X
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-9.0 --rules MF FR.cbl
```

  它打印 `ABCD`。用 `$SET MFLEVEL"18"` 和 `01 FREE` 时，`run` 仍然报告 `TO is not defined` 和 `not supported: MOVE`。

- **使用 `--strict` 时，** 报告的是旧消息，程序不运行：`JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22).` `--strict` 还会报告这些位置上的任何保留字，不只是这八个：`DECLARE` 局部名、`FUNCTION-ID`、`RD` 或报表组、类、接口、方法、属性、委托、枚举、迭代器、值类型、特性名和原型名（例如 `DECLARE ACCESS AS BINARY-LONG.`、`CLASS-ID. ACCESS.`、`RD ACCESS.`、`ITERATOR-ID. ACCESS.`），以前这些位置不报告。
- **9.0 还有：** `ASSIGN TO` 到完全没有声明的单词时，按 9.0 的页面拒绝（[程序没有声明的单词](input/README.md#程序没有声明的单词)）；指针上的 `p::a` 按 9.0 的 What's New 拒绝（[pointer dereferencing](../dialects/compatibility-notes/diagrams.md)）。
