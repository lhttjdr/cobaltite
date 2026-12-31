# COMP-1 或 COMP-2 的 MOVE 把 8.7 变成 8.6 时（Micro Focus）

本文是英文版 [`docs/using/floating-moves.md`](../../using/floating-moves.md) 的翻译，以英文版为准。

浮点项 `MOVE` 到数字项时，最后一位为什么会小 1，以及应该怎样写。

相关：[numbers](numbers.md) · [文件中的语义规则](../execution/semantic-rules.md) · [文档目录](../README.md#文档目录)

**`MOVE` 截断该项保存的二进制数，不舍入。** Micro Focus 对自己的程序也是这样说明的："COBOL does not round numbers by default"，2.3 经过 `COMP-2` 项后显示为 2.29（"Avoiding Data Inaccuracies"，[证据](../../evidence/micro-focus.md#mf-move-floating)）。没有任何消息。`run`、编译后的程序和 Java 的行为相同。

## 哪些结果会偏小

多数十进制小数没有精确的二进制形式。存入 8.7 的 `COMP-1` 项实际是 8.69999980926513671875，所以下面的程序显示 `8.6`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE COMP-1.
       01 SHOWN PIC 9.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           MOVE RATE TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

- 如果接收项的小数位数与该数相同，带一位或两位小数的数大约十个里有四个受影响。
- 能精确表示的数不受影响：12.5、0.25 和整数。
- `INITIALIZE … REPLACING`、`MOVE CORRESPONDING`、`READ … INTO` 和 `WRITE … FROM` 与其中的 `MOVE` 一样截断。
- 使用 `--dialect IBM` 时舍入，使用 `--dialect GC` 时截断。

## 以十进制保存数字

对金额来说这是最好的办法。带十进制 PICTURE 的项保存的就是 8.7 本身，下面的程序显示 `8.7`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC S9(7)V99 COMP-3.
       01 SHOWN PIC 9.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           MOVE RATE TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

## 对数字舍入

如果该项必须保持 `COMP-1` 或 `COMP-2`，用带 `ROUNDED` 的 `COMPUTE`。不带 `ROUNDED` 的 `COMPUTE` 与 `MOVE` 一样截断。下面的程序显示 `8.7`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE COMP-1.
       01 SHOWN PIC 9.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           COMPUTE SHOWN ROUNDED = RATE
           DISPLAY SHOWN
           GOBACK.
```

该项就是整个表达式，所以不需要任何设置。

## 用该项计算

使用浮点项的值的其他算术运算以及与它的比较是点 [UAR001](../unspecified-behaviour.md#已登记的点)：没有页面说明该项有多少位参与运算，所以默认拒绝。使用下面的设置时，这个程序显示 `17.4`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE COMP-1.
       01 SHOWN PIC 99.9.
       PROCEDURE DIVISION.
           MOVE 8.7 TO RATE
           COMPUTE SHOWN ROUNDED = RATE * 2
           DISPLAY SHOWN
           GOBACK.
```

命令中的设置：

```sh
cobaltite run --dialect MF --unspecified UAR001=unguaranteed PRICE.cbl
```

在项目中写在 `cobaltite.toml` 里，由 `cobaltite run --project . PRICE.cbl` 读取：

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { UAR001 = "unguaranteed" }
```

## 该项保存什么

`MOVE`、`VALUE`、`INITIALIZE` 和数据库的列都把最近的二进制数存入 `COMP-1` 或 `COMP-2` 项，它可能比十进制数略大或略小。存入 1.1 的 `COMP-2` 项实际是 1.100000000000000088…，显示为 ` .110000000000000009E 01`，传送到 `PIC 9V9` 得到 1.1。

## 早期构建与现在的结果

Cobaltite 的早期构建存入的是不比原数离零更远的下一个二进制数。因此使用 `--dialect MF` 时，如果程序把最近的二进制数大于自身的十进制数（如 1.1 或 0.1）存入 `COMP-1` 或 `COMP-2` 项，就会得到另一个结果。编译的程序和 Java 也是如此。

| 程序 | 早期 | 现在 |
| --- | --- | --- |
| `MOVE 1.1 TO D` 和 `MOVE D TO N`，其中 `D` 是 `COMP-2`，`N` 是 `PIC 9.9` | `1.0` | `1.1` |
| `MOVE 1.1 TO D` 和 `DISPLAY D` | ` .109999999999999987E 01` | ` .110000000000000009E 01` |
| `MOVE 1.1 TO F` 和 `DISPLAY F`，其中 `F` 是 `COMP-1` | ` .10999999E 01` | ` .11000000E 01` |
| `COMPUTE N = D` 和 `COMPUTE N ROUNDED = D`，其中 `D` 是 `COMP-1` 或 `COMP-2` | 被拒绝（`UAR001`） | 可以运行 |
| `MOVE 0.1 TO D` 之后的 `IF D > 0.1`，使用 `UAR001=unguaranteed` | 假 | 真 |

能精确表示的数，以及最近的二进制数小于自身的数（如 8.7），结果与以前相同。没有恢复早期结果的设置；最后一位重要时，请[以十进制保存数字](#以十进制保存数字)。

## 外部浮点数据项

Micro Focus 有带外部指数的数据项，例如 `PIC +9.9(3)E+99` 或 `PIC -9.9(3)E-99`：它们的字节是符号、尾数、`E`、指数符号和两位数字（HRLHLHPDF40G）。`run`、编译后的程序和 Java 按 Micro Focus 的规则支持它们：大小，形式恰好为外部形式的文本字面量作 `VALUE`（HRLHLHPDF40R），与数字、数字编辑项、`COMP-1`、`COMP-2` 和其他外部浮点数据项之间的精确 `MOVE`，组移动按字符，`DISPLAY` 显示存储的字节，引用修改按字母数字项处理（HRLHLHCLANU045F005），以及 `CALL` 的 `BY REFERENCE` 和 `BY CONTENT`。

下面显示 `+1.250E+01` 和 `00012500`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 SHOWN PIC 9(5)V9(3).
       PROCEDURE DIVISION.
           MOVE 12.5 TO RATE
           DISPLAY RATE
           MOVE RATE TO SHOWN
           DISPLAY SHOWN
           GOBACK.
```

### 拒绝 JUSTIFIED

HRLHLHPDF40G 和 HRLHLHPDF40B 禁止对外部浮点数据项使用 `JUSTIFIED`，因此现在在运行前拒绝，消息是 `RATE cannot have JUSTIFIED, as its picture +9.9(3)E+99 is an external floating-point item: leave the clause out`。请去掉该子句：`JUSTIFIED` 对外部浮点数据项没有作用（HRLHLHPDF40G）。IBM 和 GnuCOBOL 程序仍得到不支持该 PICTURE 的消息。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99 JUSTIFIED.
       PROCEDURE DIVISION.
           DISPLAY "X"
           GOBACK.
```

### 作为“尚未支持”拒绝的情况

以下程序在 `run`、编译后的程序和 Java 中以相同的文字和退出状态结束（运行前为 1，`MOVE` 时为 3）。以 `not yet:` 开头的消息表示没有任何 Micro Focus 页面说明结果；页面规则（`JUSTIFIED`、类条件、带 `REMAINDER` 的 `DIVIDE`）保留该页面的措辞，不以 `not yet:` 开头。

- `VALUE` 不是外部形式的文本字面量，例如数字字面量、`ZERO`、`SPACES` 或不符合 PICTURE 形式的文本。下面的程序以 `not yet: the VALUE of RATE is not yet a text literal of its external form (HRLHLHPDF40R)` 停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99 VALUE 12.5.
       PROCEDURE DIVISION.
           DISPLAY RATE
           GOBACK.
```

- 字母数字或字母数字编辑数据与外部浮点数据项之间的基本 `MOVE`，两个方向都拒绝（HRLHLHPDFA02）。移到该项时以 `not yet: this MOVE to RATE, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02)` 停止，从该项移出时以 `not yet: this MOVE from RATE, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02)` 停止。组移动以及移到重定义该项的数据项的文本只移动字节：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 TEXT PIC X(10).
       PROCEDURE DIVISION.
           MOVE TEXT TO RATE
           GOBACK.
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 TEXT PIC X(10).
       PROCEDURE DIVISION.
           MOVE RATE TO TEXT
           GOBACK.
```

- 零：没有页面说明零的数字或符号。下面的程序以 `not yet: MOVE of zero to the external floating-point item RATE: no page tells the digits or the sign of zero` 停止，全为零的字节以 `not yet: MOVE from the external floating-point item RATE, which is zero: no page tells the value or the sign of zero` 停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           MOVE 0 TO RATE
           GOBACK.
```

- 末位会被截断或舍入：数字多于 PICTURE 的值，或第一个被丢弃的数字为 5 或以上的二进制值。下面的程序以 `not yet: MOVE of 1.2345 to RATE, which has 4 digit positions: the last digit would be cut or rounded, and no page tells which` 停止。第一个被丢弃的数字为 0 到 4 的值可以运行，例如 1.2341 到 4 位：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           MOVE 1.2345 TO RATE
           GOBACK.
```

- `COMP-1` 和 `COMP-2` 读法给出不同数字的值：HRLHLHPDFA02 通过“等价的内部浮点值”转换，而没有页面说明是哪一个。下面的程序以 `not yet: MOVE of a value to RATE, whose picture +9(15)V9E-99 has 16 digits: COMP-1 and COMP-2 do not give the same digits, and no page tells which is the equivalent internal floating-point value (HRLHLHPDFA02)` 停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9(15)V9E-99.
       PROCEDURE DIVISION.
           MOVE 0.1 TO RATE
           GOBACK.
```

- 指数超出 ±99，或 `COMP-1`、`COMP-2` 溢出或下溢。下面的程序以 `not yet: MOVE of a value to RATE: the exponent must be a PIC 99 (HRLHLHPDF40G)` 停止；溢出以 `overflow (COMP-1)` 停止，下溢以 `underflow (COMP-1)` 停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC -.9(4)E-99.
       01 SOURCE PIC +9.9(3)E+99.
       01 SOURCE-X REDEFINES SOURCE PIC X(10).
       PROCEDURE DIVISION.
           MOVE "+1.000E+99" TO SOURCE-X
           MOVE SOURCE TO RATE
           GOBACK.
```

- 不符合 PICTURE 形式的字节：符号、数字、小数点、`E`、指数符号或指数位不合适。下面的程序以 `not yet: MOVE from the external floating-point item RATE, whose bytes +1.2A0E+02 are not those of its picture +9.9(3)E+99: RATE has 'A' in a digit position` 停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       01 RATE-X REDEFINES RATE PIC X(10).
       01 NUMBER PIC 9(4).
       PROCEDURE DIVISION.
           MOVE "+1.2A0E+02" TO RATE-X
           MOVE RATE TO NUMBER
           GOBACK.
```

- 算术（`ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE` 和 `COMPUTE`，以及 `PERFORM VARYING`）、比较、`EVALUATE`、测试 88 层、`INITIALIZE`、`INSPECT`、`SORT` 或 `MERGE` 的键、`ACCEPT`、`STRING`、`UNSTRING`、`SEARCH`、`CALL BY VALUE`、内部函数、JSON 和 XML、`EXEC SQL` 宿主变量、屏幕和报表数据项。页面允许浮点数据项作为数值操作数，却没有说明精度，因此下面的程序以 `not yet: ADD with the external floating-point item RATE: the page allows floating-point items as numeric operands, and no page tells the precision of arithmetic with an external float (slice 2)` 停止；带 `REMAINDER` 的 `DIVIDE` 按 HRLHLHPDF80E 拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           ADD 1 TO RATE
           GOBACK.
```

- 类条件：HRLHLHPDF60H 禁止用于外部浮点数据项。下面的程序被消息 `RATE cannot be used in a class condition, as class conditions cannot be used for external floating-point items` 拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE PIC +9.9(3)E+99.
       PROCEDURE DIVISION.
           IF RATE IS NUMERIC DISPLAY "Y" END-IF
           GOBACK.
```

算术之外的、取数值的语句（如 `PERFORM RATE TIMES`、`GO TO ... DEPENDING ON RATE`、`SET RATE UP BY 1`、`SET ... UP BY RATE`、`WRITE ... ADVANCING RATE`、指针 `UP BY RATE`、以 `RATE` 为大小的 `ALLOCATE` 和 `LINAGE IS RATE LINES`）在运行前以 `not supported: RATE has the picture +9.9(3)E+99` 被拒绝。在 Micro Focus 下，带 `DECIMAL-POINT IS COMMA` 的程序中，带实际小数点的外部浮点数据项在运行前以 `not yet: RATE is an external floating-point item with an actual decimal point, and the program has DECIMAL-POINT IS COMMA: no page tells whether its point byte is a comma (HRLHLHPDF40G)` 被拒绝；带假定小数点（`V`）的数据项可以运行。IBM 和 GnuCOBOL 仍拒绝该 PICTURE。

`check` 和 `lint` 在下一切片之前仍把该项当作浮点数据项；`check --for run,compile,java` 报告这些拒绝。IBM 和 GnuCOBOL 仍给出不支持该 PICTURE 的消息。
