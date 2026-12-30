# 数字的 MOVE 或比较使程序停止时（Micro Focus）

本文是英文版 [`docs/using/numbers.md`](../../using/numbers.md) 的翻译，以英文版为准。

二进制项的值的位数多于它的 PICTURE 而使程序停止时，因 [`MOVE` 中的索引](#索引的-move)被拒绝时，或[文字常量](#把文字常量传送到数字项)、[数字编辑项](#把数字编辑项传送到数字项)作为数字得到零时，应该修改或设置什么；还有哪些 Micro Focus 的数字会使程序停止，或[显示带负号的零](#带负号的零)。

有两节也适用于其他方言：`COMP-3` 或 `COMP-6` 项中[不为零的未使用半字节](#不为零的未使用半字节)，以及[带符号或带 `USAGE` 的 `BLANK WHEN ZERO`](#带符号或带-usage-的-blank-when-zero)。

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
- `check` 把它报告为错误，id 是 `check.moves.not-integer`。它检查 `MOVE` 和 `INITIALIZE … REPLACING`。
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
| 组项的 `PICTURE` 子句，例如 `01 A PIC X(3).` 之后有 `02 B PIC X.` | 可以运行，图像被忽略：`A` 的长度是 `B` 的长度 | 在任何方言下都在运行前拒绝：`A cannot have a PICTURE clause, as it has items in it`。请去掉该子句，或者改变下面各项的层号 |
| 图像中有 `*` 的项的 `BLANK WHEN ZERO`，如 `PIC **9`，并使用级别 11 及以前的版本（`--dialect MF:SX-2.2`、`MF:NE-3.1`、`MF:OC-4.1`） | 能运行，该项为零时显示为空白 | 在运行之前被拒绝，因为这些版本默认是 `NOBWZSTAR`：`BLANK WHEN ZERO cannot be given for the picture **9, which has *`。请指定 `BWZSTAR`（级别 11），或去掉该子句。Object COBOL 4.1 及更早的版本中 `BWZSTAR` 也被拒绝，因为它需要 `EARLY-RELEASE` |
| 带 `S` 的数字项（包括 `SIGN SEPARATE`）、不是 `DISPLAY` 的 `USAGE`、`X(3)` 之类的图像（包括没有 `PICTURE`、只有 `VALUE "ABC"` 的项），以及组项（Micro Focus 屏幕节的组项除外）的 `BLANK WHEN ZERO`；数据项、报表和屏幕都一样 | 向带 `S` 的数字项或大多数二进制、压缩十进制项存入值时崩溃；有 `SIGN SEPARATE` 时，5 和 -5 都显示为 `S05`。没有存入值时能运行；`COMP-1`、`INDEX`、`POINTER`、`X(3)` 和组项也能运行，但该子句不起作用；IBM 和 RM/COBOL 的短 `COMP` 项也能运行。`cobaltite java` 没有崩溃：`S99` 显示为 `S05`，多出一个字符；含有 `PIC 99 COMP` 的程序，其类被 `javac` 拒绝 | 在任何方言下都[在运行之前被拒绝](#带符号或带-usage-的-blank-when-zero) |
| `PIC SZZ9`、`S9,999`、`S99CR`、`SX(3)`：`S` 与 `9`、`V`、`P` 以外的符号同用 | 第一次存入值时崩溃，没有存入值时能运行 | 在任何方言下都[在运行之前被拒绝](#带符号或带-usage-的-blank-when-zero) |
| `cobaltite java`：`DIVIDE A BY Z GIVING R ON SIZE ERROR …`，其中 Z 为零而 A 中的字符不是数字，方言为 Micro Focus 或 IBM | 执行 `ON SIZE ERROR` 短语 | 程序停止，与 `run` 和编译后的程序相同：先读取 A（Micro Focus 为错误 163）。如果 A 可能含有其他字符，请在 `DIVIDE` 之前用 `IF A NUMERIC` 检查 |

## 带负号的零

负数的数字被截成零时，符号仍然保留："It is possible, therefore, for the numeric value to be zero but for the sign to be negative"（HRLHLHDPF60RS005）。`MOVE`、`COMPUTE` 和其他算术语句都是这样，适用于带符号的 `DISPLAY` 和 `COMP-3` 项，以及带 `+`、`-`、`CR` 或 `DB` 的编辑项。

受影响的程序：把 -1 与 0 之间的数存入没有小数位的项，或把很小的负金额存入小数位较少的项。

| 操作 | 旧版 | 现在 |
| --- | --- | --- |
| `-0.04` 存入 `PIC ---9` | `   0` | `  -0` |
| `-0.04` 存入 `PIC 9.9CR` | `0.0  ` | `0.0CR` |
| `-0.04` 存入 `PIC S9`，用 `DISPLAY` 显示 | `0+` | `0-` |
| `-0.04` 在 `PIC S9 COMP-3` 中的字节 | `X"0C"` | `X"0D"` |

这样的零在比较中等于零，`MOVE` 到另一个带符号的数字项时符号一起传送。把它 `MOVE` 到显示符号的编辑项会使程序停止，因为没有页面说明它在那里是否算作负数（[UAR022](../unspecified-behaviour.md#已登记的点)）。下面的程序显示 `  -0`，并在第二个到 `SHOWN` 的 `MOVE` 处停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(3).
       01 SHOWN PIC ---9.
       PROCEDURE DIVISION.
           MOVE -0.04 TO SHOWN
           DISPLAY SHOWN
           MOVE -0.04 TO AMOUNT
           MOVE AMOUNT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

消息为：

```text
not supported: moving zero with the sign of a negative number to or from a numeric-edited item (HRLHLHPDF40G, HRLHLHDPF60RS005)
```

要得到不带符号的零，先用该项做一次运算：`ADD 0` 的结果是零，不是负数。下面的程序显示 `  -0` 和 `   0`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(3).
       01 SHOWN PIC ---9.
       PROCEDURE DIVISION.
           MOVE -0.04 TO SHOWN
           DISPLAY SHOWN
           MOVE -0.04 TO AMOUNT
           ADD 0 TO AMOUNT
           MOVE AMOUNT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

`--unspecified UAR022=unguaranteed` 不修改程序也能得到同样的结果，并给出警告。

数字项也可以从组的 `VALUE` 得到这样的零，例如 `PIC S9(4)` 中的 `000p`。以前 Java 在这里丢失符号，现在与 `run` 一样保留：[请重新翻译这样的程序](other-results.md#java-中组的初值)。

## 其他会停止或被拒绝的数字

| 程序中的情况 | 旧版 | 现在 | 应该怎么做 |
| --- | --- | --- | --- |
| 把 `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG` 或 `BINARY-DOUBLE` `MOVE` 到字符项或组项 | 最后 2、4、9 或 18 位，不带符号：`BINARY-LONG` 的 -12 得到 `000000012`，2147483647 得到 `147483647`。到组项时是它的字节 | 在运行之前拒绝，因为接收项必须是数字项或数字编辑项（HRLHLHPDFA02） | 先 `MOVE` 到编辑项，见下文 |
| 从 4.0 起，把 `PIC X(8)` 的 `COMP-X` 或 `COMP-5` `MOVE` 到字符项，或与字符比较 | 按 18 位运行，更早的版本 `MOVE` 时是 20 位 | 在运行之前拒绝：18 位还是 19 位（[UAR021](../unspecified-behaviour.md#已登记的点)）；使用 `unguaranteed` 时为 18 位 | 先 `MOVE` 到 20 位的 `DISPLAY` 项 |
| 位数为偶数的 `COMP-3`，第一个半字节不为零，例如 `PIC 9(4)` 中的 `X"12345F"` | `run` 得到 12345，Java 停止 | 程序在读取该数字处停止（[UAR020](../unspecified-behaviour.md#已登记的点)）；使用 `unguaranteed` 时为 2345 | 改正数据，或把该项多描述一位 |
| IBM 和 ISO 1985 中的同一情况；RM/COBOL 还包括位数为奇数的 `COMP-6` | `run` 得到 12345；Java 对 IBM 和 ISO 1985 停止，而使用方言自身符号的 RM/COBOL 不能翻译成 Java；`COMP-6` 不加提示地给出各位数字 | 程序在读取该数字处停止，IBM 和 ISO 1985 在做 `NUMERIC` 测试处也停止（[UAR027](../unspecified-behaviour.md#已登记的点)）；使用 `unguaranteed` 时为 2345 | 改正数据，或把该项多描述一位，[见下文](#不为零的未使用半字节) |
| GnuCOBOL 中的同一情况，见下面的例子 | `run` 得到 12345，并在 `ADD` 中把该半字节置零；Java 停止 | 2345，与 cobc 3.2 相同。超出 `PICTURE` 的 `ADD` 和 `SUBTRACT` 把进位的数字留在该半字节中，`MOVE` 到更长的 `COMP-3` 时会带上它 | 和可能过大时：使用 `ON SIZE ERROR`，或把该项多描述一位 |
| 同上，GnuCOBOL 中比较两个压缩项 | `run` 按 12345 比较，`COMP-6` 则按 `PICTURE` 的各位比较；Java 停止 | 按 2345 比较，与 cobc 3.2 相同。带小数、带 `P`、超过 18 位，或两个位数相同且为奇数的 `COMP-6` 项，程序在比较处停止，因为 cobc 3.2 在这些情况下做法不同 | 与 `DISPLAY` 项比较，[见下文](#使用-gnucobol-时) |
| 同上，GnuCOBOL 中作 `SORT` 或 `MERGE` 的键 | `COMP-3` 计入该半字节，但超出 `PICTURE` 的 `ADD` 之后不计入，`COMP-6` 也不计入；其中是 `A` 到 `F` 时程序停止 | 它作为键的多一位数字计入，`A` 到 `F` 为 10 到 15，与 cobc 3.2 相同：9999 加 1 排在 9999 之后 | 需要其他顺序时，用多一位的键，或 `DISPLAY` 项 |
| 同上，GnuCOBOL 的 `PICTURE` 以 `P` 结尾，如 `9(4)P`，用于单个数的 `ADD` 或 `SUBTRACT`，或 `PERFORM VARYING` 的步进，和超出 `PICTURE` 且写有 `ON SIZE ERROR` 时也一样 | `run` 计入该半字节、把它置零，或判为溢出错误 | 运行在该语句处停止：`not supported: ADD or SUBTRACT to a packed number with P at the end of its PICTURE …`，因为 cobc 3.2 的做法随加数而不同 | 改正数据，用 `COMPUTE` 代替 `ADD` 或 `SUBTRACT`，或描述该项时不用 `P` |
| Micro Focus 的 `COMP-6`，位数为奇数，且该半字节不为零 | 不加提示地给出各位数字 | 程序在读取该数字或对其做 `NUMERIC` 测试处停止（[UAR020](../unspecified-behaviour.md#已登记的点)） | 改正数据，[见下文](#不为零的未使用半字节) |
| 在 `UAR001=unguaranteed` 下用 `COMP-1` 或 `COMP-2` 项作指数，如 `4 ** F` | 指数去掉了小数点：1.5 当作 15 | 运行之前拒绝，因为该项的内容可能不是整数（[UAR004](../unspecified-behaviour.md#已登记的点)）；没有任何级别接受它 | 内容是整数时，先 `MOVE` 到 `PIC 9(4)` 这样的项，再用它作指数：内容为 2 时，`4 ** E` 是 16 |

**第一个接收项必须足够大，否则数位或符号会丢失，而且没有任何提示：**

- `BINARY-CHAR` 最多 3 位，`BINARY-SHORT` 5 位，`BINARY-LONG` 10 位，`BINARY-DOUBLE` 20 位。`PIC X(8)` 的项最多 20 位。
- 带 `-` 的编辑项保留符号。带符号的 `DISPLAY` 项在传送到字符项时会丢失符号。

下面的程序显示 `-2147483647` 和 `00000000000000000012`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DIGITS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 COUNT-L BINARY-LONG VALUE -2147483647.
       01 COUNT-X PIC X(8) COMP-X VALUE 12.
       01 COUNT-E PIC -(10)9.
       01 COUNT-D PIC 9(20).
       01 TEXT-X PIC X(20).
       PROCEDURE DIVISION.
           MOVE COUNT-L TO COUNT-E
           MOVE COUNT-E TO TEXT-X
           DISPLAY TEXT-X
           MOVE COUNT-X TO COUNT-D
           MOVE COUNT-D TO TEXT-X
           DISPLAY TEXT-X
           GOBACK.
```

## 不为零的未使用半字节

**位数为偶数的 `COMP-3` 项，最前面有一个不属于任何一位数字的半字节；位数为奇数的 `COMP-6` 项也有。** 它不为零时，IBM、Micro Focus、RM/COBOL 和 ISO 1985 都没有页面说明该项是哪个数字。程序在读取该数字处停止：`MOVE` 该项、算术运算、比较、`SORT` 的键。`MOVE` 它所在的组或整个记录时继续运行。

下面的程序按 IBM 的规则停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HALVES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 REC.
          05 AMOUNT PIC 9(4) COMP-3.
       01 SHOWN PIC 9(5).
       PROCEDURE DIVISION.
           MOVE X"12345F" TO REC
           MOVE AMOUNT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

消息是：

```text
not supported: reading a COMP-3 item whose first half byte, which none of its digits uses, is 1 and not zero (Enterprise COBOL 6.5 Programming Guide, PDF pp. 451 and 464; RM/COBOL 12 Language Reference, COMPUTATIONAL-3 Usage and COMPUTATIONAL-6 Usage; ANSI X3.23-1985, VI-47)
```

- **该数字属于这个数：** 把该项多描述一位，存储保持不变。下面的程序显示 `12345`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HALVES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 REC.
          05 AMOUNT PIC 9(5) COMP-3.
       01 SHOWN PIC 9(5).
       PROCEDURE DIVISION.
           MOVE X"12345F" TO REC
           MOVE AMOUNT TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

- **该数字是无用的内容：** 改正数据，或用 `--unspecified UAR027=unguaranteed` 只取 `PICTURE` 的各位。第一个程序这时显示 `02345`，并给出警告。
- **Micro Focus：** 相同，只是用 `UAR020` 代替 `UAR027`。位数为奇数的 `COMP-6` 也会停止，例如 `PIC 9(3) COMP-6` 中的 `X"1234"`，在读取它和对它做 `NUMERIC` 测试的地方都是如此。

### 使用 GnuCOBOL 时

**超出 `PICTURE` 的和留在该半字节中：** 该项显示 0000，而更长的项得到 10000（NUM-620）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HALVES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(4) COMP-3 VALUE 9999.
       01 P PIC 9(5) COMP-3.
       PROCEDURE DIVISION.
           ADD 1 TO N
           MOVE N TO P
           DISPLAY N "/" P
           GOBACK.
```

**比较两个不带小数、不超过 18 位的压缩项时忽略该半字节**，因此计数器可以超出 `PICTURE` 后再比较（NUM-650、NUM-653 到 NUM-655、NUM-674）。

其中一个在该处有数字，并且符合下列任一条件时，程序停止（NUM-651、NUM-652、NUM-670 到 NUM-673、NUM-675、NUM-676）：

- 其中一个的 `PICTURE` 带小数或 `P`，例如 `N` 与 `PIC 9(5)V99 COMP-3`；
- 其中一个超过 18 位；
- 两者都是 `COMP-6`，位数相同且为奇数；
- 压缩项与某个压缩项的 `FUNCTION ABS`、`MAX`、`MIN`、`MEAN` 或 `MEDIAN` 比较。如果表的各项有这样的半字节，而且使用下标 `ALL`，如 `FUNCTION MAX(T(ALL))`，则无论内容如何都在运行之前拒绝（NUM-678、680 至 685）：请先把结果 `MOVE` 到 `DISPLAY` 项。

消息是：

```text
not supported: a comparison of two packed numbers (COMP-3 or COMP-6), of which one has a digit in its unused half byte: whether cobc 3.2 counts it depends on the descriptions of both
```

请先把其中一个 `MOVE` 到 `DISPLAY` 项，再与它比较：cobc 3.2 这时忽略该半字节（NUM-656、NUM-677）。`P * 1` 这样的表达式没有用，因为 cobc 3.2 把它当作 `P`。

**`PICTURE` 以 `P` 结尾时**，例如 `PIC 9(4)P COMP-3`，单个数的 `ADD` 或 `SUBTRACT` 会停止，带 `CORRESPONDING` 时也一样，`PERFORM VARYING` 的步进也会停止（NUM-645 到 NUM-649、NUM-692 到 NUM-694）：

```text
not supported: ADD or SUBTRACT to a packed number with P at the end of its PICTURE, whose unused half byte has or gets a digit: cobc 3.2 counts it for some amounts and not for others
```

- **`ADD` 或 `SUBTRACT`：** 使用 `COMPUTE`，它忽略该半字节（NUM-695），或描述该项时不用 `P`。
- **`PERFORM VARYING`：** 改正数据，使该半字节为零，或使用不带 `P` 的项。

## 带符号或带 USAGE 的 BLANK WHEN ZERO

**`BLANK WHEN ZERO` 只能用于不带 `S` 的 `DISPLAY` 数字项和不带 `*` 的数字编辑项**（HRLHLHPDF404、HRLHLHPDF40Q）。Micro Focus 在 `BWZSTAR` 下接受 `*`；在其他方言下，带 `*` 的程序尚未被拒绝。其他情况在任何方言下都在运行之前被拒绝。下面的程序被拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BLANKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(4) COMP BLANK WHEN ZERO.
       PROCEDURE DIVISION.
           MOVE -12 TO AMOUNT
           DISPLAY AMOUNT
           GOBACK.
```

消息为

```text
AMOUNT cannot have BLANK WHEN ZERO, as its USAGE, its own or that of a group around it, is not DISPLAY: show the number through an item with an edited picture, such as ZZ9 BLANK WHEN ZERO
```

请去掉数字项的该子句，用带编辑图像的项来显示这个数：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BLANKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(4) COMP VALUE -12.
       01 SHOWN PIC -(4)9 BLANK WHEN ZERO.
       PROCEDURE DIVISION.
           MOVE AMOUNT TO SHOWN
           DISPLAY "[" SHOWN "]"
           MOVE 0 TO AMOUNT
           MOVE AMOUNT TO SHOWN
           DISPLAY "[" SHOWN "]"
           GOBACK.
```

它显示 `[  -12]` 和 `[     ]`。

- `-(4)9` 和 `-9(4)` 显示符号，比 `S9(4)` 多一个字节：如果该项在记录中，记录的布局会改变。从不为负的数只需去掉 `S`。
- 在 `COMP` 组中，请给该项写上 `USAGE DISPLAY`。
- 对于组项（包括报表和屏幕的组项），请把该子句写在其中的每个数字项上。Micro Focus 屏幕节的组项可以有该子句：它[对组中的数字项有效](other-results.md#屏幕上组项的子句)。
- `COMP-1` 和 `COMP-2`：请把该项传送到带编辑图像的项，例如 `ZZ9.99 BLANK WHEN ZERO`。
- `INDEX`：先 `SET N TO X`，再把数字项 `N` 传送到编辑项。`POINTER`：请去掉该子句，因为没有可显示的数。
- `X(3)` 之类的图像，或没有 `PICTURE` 的 `VALUE "ABC"`：请去掉该子句，或写数字的图像，例如 `ZZ9`。
- GnuCOBOL：用 `FROM` 或 `USING` 显示数字而没有 `PICTURE` 的屏幕项：请写上数字的图像。
- `PIC SZZ9` 没有该子句也被拒绝：请写 `-ZZ9` 或 `+ZZ9`。
- `ISO:1985`：关于 `S` 的消息带有 [`UDT072`](../unspecified-behaviour.md#已登记的点)，因为 1985 年的标准没有说明是否允许。`--unspecified` 的任何级别都不接受它。
- RM/COBOL：编译选项 S（符号成为末尾的 `+`）尚不支持；请写 `9(4)+`。

## CORRESPONDING 与 BINARY-LONG 和 PIC X(n) COMP-X

**带 `CORRESPONDING` 的 `ADD` 和 `SUBTRACT` 处理每一对数字，无论其 `USAGE` 是什么**（HRLHLHPDF60U、HRLHLHPDF40Q）：没有 `PICTURE` 的 `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG` 和 `BINARY-DOUBLE`，对 Micro Focus 还包括带 `COMP-X` 或 `COMP-5` 的 `PIC X(n)`。早期的 Cobaltite 会不作提示地漏掉这样的对，`AMOUNT` 仍为 5：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NEW-ONES.
          05 AMOUNT BINARY-LONG VALUE 1.
          05 PIECES PIC 9(4) VALUE 1.
       01 ALL-OF-THEM.
          05 AMOUNT BINARY-LONG VALUE 5.
          05 PIECES PIC 9(4) VALUE 5.
       01 SHOWN PIC 9(4).
       PROCEDURE DIVISION.
           ADD CORRESPONDING NEW-ONES TO ALL-OF-THEM
           MOVE AMOUNT OF ALL-OF-THEM TO SHOWN
           DISPLAY SHOWN " " PIECES OF ALL-OF-THEM
           GOBACK.
```

```text
0006 0006
```

要保持旧的结果，请给两项之一换一个名称。

**使用 Micro Focus 时，这样的对可能结束运行。** 结果放不进该项的字节时（如 `BINARY-CHAR` 中的 100 加 100），语句会像对这两项的 `ADD` 一样停止（HRLHLHPDF60TU903）：

```text
a size error without ON SIZE ERROR, where the result does not fit the bytes of the target
```

请写 `ON SIZE ERROR`，这时该项保持原值，其他各对照常相加；或使用更大的项，如 `BINARY-SHORT`。`cobaltite java` 尚未翻译目标项为二进制数据项的带 `ON SIZE ERROR` 的语句，如此例：它以 `not supported in Java: …` 拒绝；`run` 和编译后的程序会执行。

使用 GnuCOBOL 时，`PIC X(n) COMP-5` 的对仍被漏掉，而 cobc 3.2 会把它相加：尚未支持。请按字节能容纳的位数写 9，记录就保持不变（[布局](../dialects/gnucobol-layout.md)）：`PIC X(1)` 到 `PIC X(8)` 依次写成 `9(2)`、`9(4)`、`9(7)`、`9(9)`、`9(12)`、`9(14)`、`9(16)` 和 `9(18)`。例如 `PIC X(2) COMP-5` 写成 `PIC 9(4) COMP-5`；`9(2)` 只有一个字节。

<a id="display-signs"></a>
## DISPLAY 如何显示数字（Micro Focus）

**`DISPLAY` 和 `EXHIBIT` 只显示数字，不显示小数点；带 `S` 的数总带符号 `+` 或 `-`。** 符号的位置取决于数据描述：

| 数据项 | -12 显示为 | 位数 |
| --- | --- | --- |
| `PIC S9(3)`，以及带 `SIGN TRAILING` 的 | `012-` | PICTURE 的位数 |
| `PIC S9(3) SIGN LEADING`，包括来自组项的子句、`NUMERIC SIGN` 或指令 `SIGN"LEADING"` 的 | `-012` | PICTURE 的位数 |
| `SIGN ... SEPARATE` | 符号在存储的位置 | PICTURE 的位数 |
| `PIC S9(3) COMP-3`、`PACKED-DECIMAL` | `-012` | PICTURE 的位数 |
| `PIC S9(3) COMP` | `-012` | PICTURE 的位数，`NOTRUNC` 时多一位 |
| `PIC S9(3) COMP-5` | `-0012` | 比 PICTURE 多一位 |

没有 `S` 的数不显示符号。`COMP-X` 的显示与没有 `S` 的 `COMP-5` 相同：比 PICTURE 多一位，`PIC X` 为 3 位，`PIC X(2)` 为 5 位，`PIC X(4)` 为 10 位。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIGNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N-ZONED PIC S9(3) VALUE -12.
       01 N-FRONT PIC S9(3) SIGN LEADING VALUE -12.
       01 N-PACKED PIC S9(3) COMP-3 VALUE -12.
       01 N-BYTE PIC X COMP-X VALUE 12.
       PROCEDURE DIVISION.
           DISPLAY "ZONED " N-ZONED
           DISPLAY "FRONT " N-FRONT
           DISPLAY "PACKED " N-PACKED
           DISPLAY "BYTE " N-BYTE
           GOBACK.
```

它显示：

```text
ZONED 012-
FRONT -012
PACKED -012
BYTE 012
```

- 没有页面说明 `COMP-3` 的符号在前面；Micro Focus 的三个编译器打印出的运行结果都是这样（[证据](../../evidence/micro-focus.md#mf-display-signs)）。因此 `run`、`compile` 和 `java` 会把 `run.display-numbers` 列在仅为假定的规则中。需要确定的形式时，请把数传送到编辑项。
- 带 `S` 的 `COMP-X` 被拒绝，因为页面不允许（HRLHLHCLANU943）：请去掉 `S`，或写 `COMP-5`。
- IBM 大型机方言的符号不同：在 3.0 [如下文所述](#30-版与大型机方言)，从 4.0 起由 [`DISPSIGN`](directives.md#大型机方言) 决定。

### 使用大型机指令时的 COMP-3

**使用 `VSC2`、`OSVS`、`DOSVS`、`COBOL370`、`ENTCOBOL`、`MVS` 或 `OS390` 而没有 `DIALECT` 时，以及在 4.0 之前使用大型机的 `DIALECT` 时，带符号的 `COMP-3` 的 `DISPLAY` 在运行之前被拒绝**（[`UDT078`](../unspecified-behaviour.md#已登记的点)）。上面的程序加上 `$SET VSC2` 时给出消息：

```text
not supported: DISPLAY of N-PACKED, COMP-3 with a sign, with a directive or dialect of the IBM mainframe, as the vendor tells that the sign is not shown there (KB 2315), and its book that it is a separate one (HRLHLHPDF80D); MOVE it to an item of USAGE DISPLAY or an edited one and show that
```

请把数传送到 `USAGE DISPLAY` 的项或编辑项：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIGNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N-PACKED PIC S9(3) COMP-3 VALUE -12.
       01 N-ZONED PIC S9(3).
       01 N-EDITED PIC -(3)9.
       PROCEDURE DIVISION.
           MOVE N-PACKED TO N-ZONED N-EDITED
           DISPLAY "ZONED " N-ZONED
           DISPLAY "EDITED " N-EDITED
           GOBACK.
```

```text
ZONED 012-
EDITED  -12
```

- 如果不需要该指令，请去掉它，或在它后面写 `NOVSC2`。
- `--unspecified UDT078=unguaranteed` 按 4.0 的 `DISPSIGN"COMPAT"` 显示符号，并给出警告：-12 为 `01K`，12 为 `012`。它需要 `SIGN"EBCDIC"`；大型机方言会设定它，`VSC2` 不会。

### 3.0 版与大型机方言

**在 3.0 版（`--dialect MF:VC-3.0 --rules MF`）使用 `"ENTCOBOL"` 之类的 `DIALECT` 时，`USAGE DISPLAY` 的数按存储的字符显示**，3.0 的发行说明如此规定：

| 程序 | 早先的 Cobaltite | 现在 |
| --- | --- | --- |
| `PIC S9(3)` 中的 -12 | `012-` | `01K` |
| 同上，使用 `CHARSET"ASCII"` | `012-` | `01r` |
| `PIC S9(3)` 中的 12 | `012+` | `01B` |
| 2.1 到 2.3 Update 2 | `012-` | `012-` |

需要单独的符号时，请写 `SIGN TRAILING SEPARATE`（该项多一个字节），或把数传送到 `PIC -(3)9` 之类的编辑项。
