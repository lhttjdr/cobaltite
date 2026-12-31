# `WRITE FROM` 停止或结果不同时

带 `WRITE ... FROM`、`REWRITE ... FROM` 或 `RELEASE ... FROM` 的程序被拒绝、停止，或写出的数与旧版 Cobaltite 不同时，应了解的内容：[哪些程序受影响](#哪些程序受影响)，以及[字符不是数字](#字符不是数字)、[字母与数字](#字母与数字)和 [`TRUNC"ACU"`](#truncacu) 时怎么办。

相关：[`READ INTO`](read-into.md) · [`MOVE` 允许什么](move.md) · [全部文档](../README.md)

**`FROM` 就是把数据项或字面量用 `MOVE` 传送到记录，然后执行不带 `FROM` 的语句。** `MOVE` 拒绝的，`FROM` 也拒绝；对 `MOVE` 起作用的指令，对 `FROM` 也起作用。旧版漏掉了其中一些规则。依据：Enterprise COBOL 6.5 的 WRITE、REWRITE 和 RELEASE（第 443、445、487 页）；Micro Focus 的 HRLHLHPDFC0E、HRLHLHPDFB05 和 HRLHLHPDFB03；X3.23-1985，VII-48、VII-53 和 XI-13。GnuCOBOL 也是如此（cobc 3.2）。

## 哪些程序受影响

`FROM` 代表这三种语句。

| 受影响的程序 | 旧版 | 现在 | 怎么办 |
| --- | --- | --- | --- |
| 带 `HOST-NUMMOVE` 的 `MF`：`USAGE DISPLAY` 的数字项，其字符不是数字 | 写出这些字符，或出现错误 163；文件未打开时给出状态 48 | 在写出任何内容之前程序停止，文件未打开时也是如此 | [见下文](#字符不是数字) |
| `IBM`、`MF`、`GC`：`PIC A` 项写到数字记录 | 数字字符可以运行，字母使程序停止 | 运行前拒绝 | 项用 `PIC X`，[见下文](#字母与数字) |
| `IBM`、`MF`、`GC`：整数、编辑过的数、数字字面量或 `ZERO` 写到 `PIC A` 记录；使用 `ISO:1985` 时为字面量和 `ZERO` | 写出字符 | 运行前拒绝 | 记录用 `PIC X`，[见下文](#字母与数字) |
| `IBM`、`MF`：索引数据项或索引名，或 `USAGE INDEX` 的记录 | 写出其值 | 运行前拒绝 | 用 `SET` 把整数项设为该索引，再从该项写出 |
| `MF`：对象引用 | 写出其地址；Java 生成的类不能编译 | 运行前拒绝 | 对象没有可写入文件的字符：写出其方法返回的内容 |
| 带 `TRUNC"ACU"` 的 `MF`：数的位数多于 `COMP-5` 记录的 PICTURE | 全部写出；如果数的位数超过记录的字节一定能容纳的位数（例如从 `S9(9)` 到 `S9(5)`），`java` 拒绝 | 只写出 PICTURE 的位数，在 Java 中也一样 | [见下文](#truncacu) |
| `IBM`、`MF`：结果为数的函数，如 `FUNCTION MAX(3 2.5)` | 作为不支持而拒绝 | 拒绝，并给出页面 | 先传送到数字项，再从该项写出 |
| `ISO:1985`：这样的函数 | 作为不支持而拒绝 | 拒绝，不给出页面 | 先传送到数字项，再从该项写出 |
| `GC`：这样的函数 | 拒绝 | 可以运行，与 cobc 3.2 相同 | 不用做什么 |
| 带 `DBCS(3)` 的 `MF`：`G"..."` 和 `N"..."`；使用 `run` 时还有 `USAGE BIT` 项 | 拒绝 | 可以运行 | 不用做什么 |

- 使用 Micro Focus 的 `NOIOCONV` 时，从数据项 `WRITE FROM` 是组项传送：不检查 `MOVE` 是否允许，也不检查 `HOST-NUMMOVE`，本页的规则中只有对象引用仍然被拒绝；与记录共用存储的项仍按 [`URR061`](overlapping-operands.md) 拒绝。字面量和级别 78 常量不是数据项，传送方式与不带该指令时相同。`REWRITE` 和 `RELEASE` 仍作转换。
- 使用 `--strict` 时，`IBM` 和 `ISO:1985` 拒绝从字面量 `WRITE` 和 `REWRITE FROM`，`SPACES`、`ZERO` 这样的表意常量也一样，与以前的 `RELEASE` 相同：它们的格式只有标识符。不带 `--strict` 时可以运行。怎么办：先把字面量 `MOVE` 到记录，再执行不带 `FROM` 的语句。
- 使用 `ISO:1985` 时，`PIC A` 项写到数字，以及数字写到 `PIC A` 记录仍可运行：`check` 会说明并非所有编译器都能这样传送。
- 带 `JUSTIFIED` 的记录：见 [`READ INTO`](read-into.md#带-justified-的项或记录)。

## 字符不是数字

使用 `MF` 和 `--directives HOST-NUMMOVE` 时，这个程序在 `WRITE` 处停止，文件中没有记录：

```cobol
       identification division.
       program-id. checked.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic x(6).
       working-storage section.
       01 code-x.
       05 code-n        pic 9(4).
       procedure division.
       main-paragraph.
           move "1a2b" to code-x.
           open output f.
           write r from code-n.
           close f.
           open input f.
           read f.
           display r ".".
           close f.
           stop run.
```

```text
not supported: moving CODE-N with HOST-NUMMOVE, as its characters are not a valid number
```

旧版写出 `1a2b`。怎么办，两种方法任选其一：

- 要原样写出字符，请从该项所在的组项写出：`write r from code-x`。程序显示 `1a2b  .`
- 只写出数字时，请先检查该项：`if code-n is numeric`，然后再 `WRITE`。

## 字母与数字

使用 `IBM`、`MF` 和 `GC` 时，`check`、`run`、`compile` 和 `java` 都拒绝这个程序：

```cobol
       identification division.
       program-id. letters.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(4).
       working-storage section.
       01 code-a        pic a(4).
       procedure division.
       main-paragraph.
           move "0123" to code-a.
           open output f.
           write r from code-a.
           close f.
           open input f.
           read f.
           display r.
           close f.
           stop run.
```

```text
code-a is alphabetic, so it cannot be moved to r, which is numeric: WRITE FROM moves it as MOVE does; an item with PICTURE X is moved as an integer
```

请把该项描述为 `pic x(4)`。程序显示 `0123`。

这个程序也一样：

```cobol
       identification division.
       program-id. toletters.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic a(6).
       working-storage section.
       01 amount        pic 9(4).
       procedure division.
       main-paragraph.
           move 12 to amount.
           open output f.
           write r from amount.
           close f.
           open input f.
           read f.
           display r ".".
           close f.
           stop run.
```

```text
amount is numeric, so it cannot be moved to r, which is alphabetic: WRITE FROM moves it as MOVE does; a record with PICTURE X takes it
```

请把记录描述为 `pic x(6)`。程序显示 `0012  .`

## `TRUNC"ACU"`

使用 `MF` 和 `--directives TRUNC"ACU"`（`DIALECT"ACU"` 也会设定它）时，`FROM` 与 `MOVE` 一样，把数截断为 `COMP-5` 记录的位数（GUID-04C1CFF2）。这个程序显示 `     34567`；旧版显示 `   1234567`：

```cobol
       identification division.
       program-id. digits.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic s9(5) comp-5.
       working-storage section.
       01 amount        pic s9(9).
       01 shown         pic -(9)9.
       procedure division.
       main-paragraph.
           move 1234567 to amount.
           open output f.
           write r from amount.
           close f.
           open input f.
           read f.
           move r to shown.
           display shown.
           close f.
           stop run.
```

请按数的位数描述记录：使用 `pic s9(9) comp-5` 时，程序显示 `   1234567`。记录是组项时得到的是字节，不作截断。
