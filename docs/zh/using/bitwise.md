# B-AND、B-OR、B-XOR 或 B-NOT 的操作数被拒绝时（Micro Focus）

本文是英文版 [`docs/using/bitwise.md`](../../using/bitwise.md) 的翻译，以英文版为准。

`run`、`compile` 或 `java` 拒绝带位运算符的算术表达式时，应该修改什么。

相关：[数字](numbers.md) · [严格模式](strict.md) · [手册没有确定的行为](../unspecified-behaviour.md) · [文档目录](../README.md#文档目录)

**操作数必须是不带符号、没有小数的 `COMP-5` 或 `COMP-X` 数据项，或者数字字面量**（HRLHLPDF603S002）。办法几乎总是一样：先把值放进这样的数据项。

| 操作数 | 结果 | 应该怎么写 |
| --- | --- | --- |
| `DISPLAY`、`COMP`、`COMP-3`、`COMP-1`、`COMP-2`、函数 | 运行之前拒绝：页面不允许 | 用 `MOVE` 传送到 `COMP-5` 数据项，再用该项作操作数 |
| 带符号的数据项，或负的字面量 | 运行之前拒绝，点 `UAR016` | 如果它从不为负，用 `MOVE` 传送到不带符号的 `COMP-5` 数据项 |
| 计算得到的操作数，如 `A B-AND B - 1` | 值小于零时，程序停在该语句处，点 `UAR016`；值超出操作数中最大数据项的容量时也一样，点 `UAR017`。`B-AND` 只在其结果超出时停止 | 如果两种情况都不会发生，不用改。否则用 `COMPUTE` 存入能容纳它的 `COMP-5` 数据项，再用该项作操作数 |
| 对字面量，或对 `+`、`-`、`*`、`/`、`**` 的计算结果使用 `B-NOT` | 运行之前拒绝，点 `UAR017` | 对具有该值的数据项使用 `B-NOT`，以该项的大小为准。`B-NOT (A B-OR B)` 可以运行，以较大的项的大小为准 |
| `B-OR`、`B-XOR` 与大于操作数中所有数据项的字面量，如两字节的 `A B-OR 70000` | 运行之前拒绝，点 `UAR017` | 用 `MOVE` 把该字面量传送到能容纳它的数据项 |
| 有小数的数据项，PICTURE 中有 `P` 的数据项，或商 | 运行之前拒绝，点 `UAR018` | 先用 `COMPUTE` 存入 `COMP-5` 整数项 |
| `B-NOT` 与另一个一元运算符相邻，如 `- B-NOT A` 和 `B-NOT - A` | 运行之前拒绝：不允许（HRLHLPDF603S003） | `- (B-NOT A)`。`B-NOT (- A)` 的操作数带符号，见上文 |
| 超过 8 字节的数据项，或超过 127 位的计算结果 | 数据项在运行之前拒绝，计算结果在该语句处拒绝：尚未支持 | 目前没有办法 |

6.0 至 12.0 版本的页面上的示例按第一行被拒绝：其中有 `n2 b-or n1`，而 `n1` 是 `DISPLAY`。2.1 至 5.0 的页面用的是 `COMP-5` 的 `n3`，可以运行。

这三个点的结果没有页面说明，所以 `--unspecified` 的任何级别都不接受它们（[列表](../unspecified-behaviour.md)）。

下面的程序被拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FLAG-N PIC 9(4) COMP.
       01 FLAG-D PIC 9(4).
       PROCEDURE DIVISION.
           MOVE 6 TO FLAG-N
           COMPUTE FLAG-D = FLAG-N B-AND 3
           DISPLAY FLAG-D
           GOBACK.
```

消息为：

```text
of USAGE COMP, is an operand of a bitwise operator, which takes only COMP-5 and COMP-X items and numeric literals
```

使用 `COMP-5` 数据项后显示 `0002`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FLAG-N PIC 9(4) COMP.
       01 FLAG-B PIC 9(4) COMP-5.
       01 FLAG-D PIC 9(4).
       PROCEDURE DIVISION.
           MOVE 6 TO FLAG-N
           MOVE FLAG-N TO FLAG-B
           COMPUTE FLAG-D = FLAG-B B-AND 3
           DISPLAY FLAG-D
           GOBACK.
```

对和使用 `B-NOT` 需要单独一条语句。用下面几行代替 `COMPUTE`，显示 `0008`：

```cobol
           ADD 1 TO FLAG-B
           COMPUTE FLAG-D = B-NOT FLAG-B B-AND 15
```

## 次序和大小

- 没有括号时的次序是：`B-NOT` 和正负号，`**`，`*` 和 `/`，`+` 和 `-`，`B-AND`，`B-XOR` 和 `B-EXOR`，`B-OR`，最后是关系运算符（HRLHLPDF603U007）。所以 `A B-AND B = A` 是把 `A B-AND B` 与 `A` 比较。
- `B-NOT` 把数据项各字节的所有位取反，而不只是 PICTURE 的位数：两个字节中的 2 经 `B-NOT` 得到 65533。对括号中的 `B-AND`、`B-OR` 或 `B-XOR` 使用时，是其中最大数据项的字节数。
- 下标中也可以使用，如 `E(I B-OR 1)`，对操作数的规则相同（HRLHLHCLANU045F002）。
- 这些运算符从 Server Express 4.0 SP2 和 Net Express 5.0 起才有。对于更早的版本，[严格模式](strict.md)会报告它们。
