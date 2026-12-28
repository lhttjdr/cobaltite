# 数字的 MOVE 或比较使程序停止时（Micro Focus）

本文是英文版 [`docs/using/numbers.md`](../../using/numbers.md) 的翻译，以英文版为准。

二进制项的值的位数多于它的 PICTURE 而使程序停止时，应该修改或设置什么。

相关：[文件中的语义规则](../execution/semantic-rules.md) · [手册没有确定的行为](../unspecified-behaviour.md) · [文档目录](../README.md#文档目录)

**程序在运行中停在该语句处：此前显示和写出的内容都保留。** `run`、编译后的程序和 Java 相同。最好的办法是[先 MOVE 到 DISPLAY 项](#保留所有位)，这样保留所有位。

## 哪些程序会停止

同时满足以下两点时，二进制项会使程序停止：

- 它的值的位数多于 PICTURE 中 9 的个数。例如 `PIC 9(4) COMP-5` 的字节最多能容纳 65535。
- 它被传送到字符（字母数字项、组项），或与字符比较。

以下各项可能有这样的值：

- PICTURE 为 9 的 `COMP-5` 和 `COMP-X`；
- 使用指令 `NOTRUNC` 时的 `COMP`、`BINARY` 和 `COMP-4`；
- 默认的 `TRUNC` 下的同样各项，如果它们的字节不是通过对该项本身的 `MOVE` 填入的：通过组项、`REDEFINES` 或读入的记录；
- 超过 38 位的 `PIC X(16) COMP-X` 和 `COMP-5`。

`DISPLAY`、算术运算、与数字比较以及 `MOVE` 到数字项不受影响。

下面的程序会停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-N PIC 9(4) COMP-5.
       01 CODE-X PIC X(5).
       PROCEDURE DIVISION.
           MOVE 65535 TO CODE-N
           MOVE CODE-N TO CODE-X
           DISPLAY CODE-X
           GOBACK.
```

消息为：

```text
not supported: moving a binary item with the value 65535 to characters, or comparing it with them, as its picture or its type has 4 digits and no page tells what becomes of the others
```

Micro Focus 没有页面说明字符得到哪些位，所以这是 [UAR013](../unspecified-behaviour.md#已登记的点) 这一点。

## 保留所有位

先把该项传送到 9 的个数足够的 `DISPLAY` 项，再把后者传送到字符项。下面的程序显示 `65535`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-N PIC 9(4) COMP-5.
       01 CODE-D PIC 9(5).
       01 CODE-X PIC X(5).
       PROCEDURE DIVISION.
           MOVE 65535 TO CODE-N
           MOVE CODE-N TO CODE-D
           MOVE CODE-D TO CODE-X
           DISPLAY CODE-X
           GOBACK.
```

比较时，用这个 `DISPLAY` 项比较，或者与数字比较。

## 只取最后几位

要不改程序就运行，可以接受这一点。字符得到最后几位，位数与 PICTURE 相同：这里是 `5535`。前面的位会丢失，会有警告，并且不保证 Micro Focus 的行为相同。

```sh
cobaltite run --dialect MF --unspecified UAR013=unguaranteed CODES.cbl
```

在项目中写在 `cobaltite.toml` 里，由 `cobaltite run --project . CODES.cbl` 读取：

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { UAR013 = "unguaranteed" }
```
