# 数字的 MOVE 或比较使程序停止时（Micro Focus）

本文是英文版 [`docs/using/numbers.md`](../../using/numbers.md) 的翻译，以英文版为准。

二进制项的值的位数多于它的 PICTURE 而使程序停止时，因 [`MOVE` 中的索引](#索引的-move)被拒绝时，或[文字常量](#把文字常量传送到数字项)、[数字编辑项](#把数字编辑项传送到数字项)作为数字得到零时，应该修改或设置什么。

相关：[文件中的语义规则](../execution/semantic-rules.md) · [手册没有确定的行为](../unspecified-behaviour.md) · [文档目录](../README.md#文档目录)

用旧版本能运行或会停止的程序，现在的结果可能不同：见[旧版本与现在](#旧版本与现在)。

**对于二进制项，程序在运行中停在该语句处：此前显示和写出的内容都保留。** `run`、编译后的程序和 Java 相同。最好的办法是[先 MOVE 到 DISPLAY 项](#保留所有位)，这样保留所有位。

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

## 索引的 MOVE

**索引名和 `USAGE INDEX` 项不能是 `MOVE` 的操作数，无论作为发送项还是接收项。程序在运行之前就被拒绝。** 例如下面的程序：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC X OCCURS 5 INDEXED BY I.
       01 KEPT USAGE INDEX.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           SET I TO 2
           MOVE I TO N
           DISPLAY N
           GOBACK.
```

消息为：

```text
I is an index, which cannot be an operand of MOVE, only of SET (HRLHLHPDFA02)
```

改用 `SET`，接收项写在前面。下面的程序显示 `002`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC X OCCURS 5 INDEXED BY I.
       01 KEPT USAGE INDEX.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           SET I TO 2
           SET N TO I
           DISPLAY N
           GOBACK.
```

- 要把索引保存在 `USAGE INDEX` 项里：`SET KEPT TO I`，取回时用 `SET I TO KEPT`。
- 含有 `USAGE INDEX` 项的组项的 `MOVE` 不受影响。

## 把文字常量传送到数字项

**不是整数的常量得到零，并有警告，程序继续执行。** 文字按无符号整数传送到数字项，所以其中的点不是小数点。下面的程序显示 `00`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC 9V9.
       PROCEDURE DIVISION.
           MOVE "1.5" TO R
           DISPLAY R
           GOBACK.
```

警告为：

```text
warning: "1.5" does not represent an integer, so zero is moved to R (HRLHLHPDFA02)
```

- 数字不要加引号：`MOVE 1.5 TO R`。
- `check` 把它报告为错误，id 是 `check.moves.not-integer`。它只检查 `MOVE`：对于 `INITIALIZE … REPLACING`，只有 `run`、`compile` 和 `java` 给出警告。
- 使用指令 `RM` 时，字符按原样传送，所以既没有警告，也不会被拒绝。
- 超过 38 个字符的文字，取最后 38 个。

### 带符号或空格的数字

**`"-5"` 和 `" 12"` 在程序运行之前就被拒绝，即使该语句永远不会执行**，因为没有页面说明它们是否表示整数（[UAR014](../unspecified-behaviour.md#已登记的点)）。没有任何级别接受它们。下面的程序被拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LEVELS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(3).
       PROCEDURE DIVISION.
           MOVE "-5" TO N
           IF N = -5 DISPLAY "MINUS FIVE" END-IF
           GOBACK.
```

消息为：

```text
not supported: moving "-5" to N, as no page tells whether digits with a sign or with spaces represent an integer (HRLHLHPDFA02)
```

请直接写出数字：`MOVE -5 TO N`。

### 带常量的 ALL

**`MOVE ALL "12"` 到数字项时，文字重复到该项的大小。** 对于 USAGE 不是 `DISPLAY` 或 `NATIONAL` 的数字项，如 `COMP-3`，没有页面说明这个大小，所以结果取决于它时就拒绝（[UAR015](../unspecified-behaviour.md#已登记的点)）；`ALL "0"` 总是零。下面的程序被拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FILLED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3) COMP-3.
       01 D PIC 9(3).
       PROCEDURE DIVISION.
           MOVE ALL "12" TO N
           MOVE N TO D
           DISPLAY D
           GOBACK.
```

消息为：

```text
not supported: MOVE ALL to N, as no page tells how many character positions a number has which is not of USAGE DISPLAY or NATIONAL (HRLHLHCLANU014F004)
```

请直接写出数字：`MOVE 121 TO N`。

## 把数字编辑项传送到数字项

如果该项中的字符与它的 PICTURE 不符，例如在 `MOVE` 到它所在的组项之后，得到的数字是零（HRLHLHPDFA02），并且没有任何提示。下面的程序显示 `000`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 E PIC ZZ9.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           MOVE "N/A" TO G
           MOVE E TO N
           DISPLAY N
           GOBACK.
```

如果程序需要知道，请在 `MOVE` 之前检查这些字符。

使用 `$SET DE-EDIT"1"` 时，不看 PICTURE，按原样取数字；任何其他字符（包括前面的空格）都会使程序停止或被拒绝：`UDI033`，没有级别接受它，因为没有页面说明这时的数字（HRCDRHCDIR2K）。`SCREEN SECTION` 中带 `FROM` 或 `USING` 的项目也是这样；把屏幕上的编辑项用 `ACCEPT` 送入数字项会被拒绝。对这样的 `MOVE` 请去掉该指令，或在它之前写 `$SET DE-EDIT"2"`，之后写 `$SET DE-EDIT"1"`。

## 数字编辑项的条件名

**88 层的值是数字时，按编辑后的字符处理，`SET` 和 `IF` 都一样**（HRLHLHPDF40R）。下面的程序显示 `[  7]`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 E PIC ZZ9.
          88 IS-SEVEN VALUE 7.
       PROCEDURE DIVISION.
           SET IS-SEVEN TO TRUE
           IF IS-SEVEN DISPLAY "[" E "]" END-IF
           GOBACK.
```

- 值是文字时按原样使用：`VALUE "7"` 把 `7` 和两个空格放入该项。
- 带符号的数字在运行之前被拒绝，因为只有带符号的数字项才能有这样的值。

## 旧版本与现在

| 程序中的写法 | 旧版本 | 现在 |
| --- | --- | --- |
| 从索引名或 `USAGE INDEX` 项 `MOVE`，或 `MOVE` 到它们 | 能运行，传送的是出现号 | 在运行之前被拒绝：改写为 [`SET`](#索引的-move) |
| `MOVE "-5" TO N`，以及 `" 12"` 和 `"12 "` | 停在该语句处，消息为 "this is not a valid number"；如果执行不到该语句则能运行 | [在运行之前被拒绝](#带符号或空格的数字)（UAR014）：写不带引号的数字 |
| `MOVE "1.5" TO R` | 停在该语句处，消息相同 | [得到零并给出警告](#把文字常量传送到数字项)，程序继续运行；`check` 报告错误，以 1 结束 |
| 把含有 `N/A` 之类字符的编辑项传送到数字项 | 以错误 163（COBRT163）停止 | [得到零，且没有任何提示](#把数字编辑项传送到数字项)：如果程序依赖这种停止，请在 `MOVE` 之前检查字符 |
| 把超过 31 个字符的文字传送到数字项 | 只计最后 31 个字符 | 计最后 38 个字符 |
