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
