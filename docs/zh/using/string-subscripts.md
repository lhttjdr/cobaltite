# `STRING`、`UNSTRING` 或 `INSPECT` 改变自己的下标时

本文是英文版 [`docs/using/string-subscripts.md`](../../using/string-subscripts.md) 的翻译，以英文版为准。

使用方言 IBM、ISO 1985 或 Micro Focus 的程序，在 `STRING`、`UNSTRING` 或 `INSPECT TALLYING` 之后的结果与旧版 Cobaltite 不同时，应该知道什么。

相关：[规则](../execution/semantic-rules.md) · [自己的规则文件](rule-files.md) · [文档目录](../README.md#文档目录)

**所有操作数的下标、引用修改、长度和函数只计算一次，在语句改变任何内容之前。** 旧版 Cobaltite 在语句执行过程中才计算其中一部分。

## 哪些程序受影响

只有语句自己改变了某个操作数所依赖的数据项时才受影响：

- `UNSTRING ... INTO N PART(N)`；`DELIMITER IN`、`COUNT IN`、`POINTER` 或 `TALLYING` 的数据项以 `N` 为下标时也一样。
- `STRING ... INTO R`，其中发送项、分隔符或指针的下标或长度是 `R` 的一部分。

| 方言 | 规则 | 来源 |
| --- | --- | --- |
| `IBM` | 开始时计算一次 | Enterprise COBOL 6.4 Language Reference 第 487、498 和 499 页 |
| `ISO:1985` | 开始时计算一次 | X3.23-1985，XVII-68 和 XVII-69 |
| `MF` | 开始时计算一次 | `UNSTRING`：HRLHLHPDFC0B，规则 22；`STRING`：由指令 `OLDSTRSUB` 推出，其默认值为 `NOOLDSTRSUB` |
| `GC` | 轮到每个操作数时计算；指针只计算一次，`DELIMITER IN` 和 `COUNT IN` 在传送该段之前计算 | 用 GnuCOBOL 3.2 实测 |
| `RM` | 有影响时拒绝，因为其手册没有说明 | RM/COBOL Language Reference 8.0，第 6 章 |

## 示例

第一段是第二段所在列的编号：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COLUMNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(5) VALUE "3,ABC".
       01  N PIC 9 VALUE 1.
       01  POS PIC 99 VALUE 1.
       01  ALL-PARTS VALUE "---------".
           05  PART PIC X(3) OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           UNSTRING TEXT-IN DELIMITED BY "," INTO N PART(N)
           DISPLAY N " " ALL-PARTS
           STOP RUN.
```

使用 `IBM`、`ISO:1985` 和 `MF` 时显示 `3 ABC------`，因为语句开始时 `N` 为 1。使用 `GC` 时显示 `3 ------ABC`。

**下标在语句之前没有有效值的程序会停止。** 如果这个程序中的 `N` 是 0 而不是 1，使用 `IBM`、`ISO:1985` 和 `MF` 时不显示任何内容，并以 `a subscript of PART is 0, and has to be from 1 to 3` 结束。旧版与 `GC` 一样显示 `3 ------ABC`。请按下文改用两条语句。

## 应该怎么写

用两条带指针的语句，使第二条以新的 `N` 开始。用下面几行代替上面的 `UNSTRING`，在每种方言下都显示 `3 ------ABC`：

```cobol
           UNSTRING TEXT-IN DELIMITED BY "," INTO N
               WITH POINTER POS
           UNSTRING TEXT-IN DELIMITED BY "," INTO PART(N)
               WITH POINTER POS
```

对于 `STRING`，在语句之前把下标传送到单独的数据项，或同样改用两条语句。

如果不改程序而得到 GnuCOBOL 的结果，在[自己的规则文件](rule-files.md)的 `[run]` 下设置 `string-subscripts = "in-turn"`。这样就不再符合手册。

## `INSPECT TALLYING`

**有多个计数器的 `INSPECT ... TALLYING` 也一样，只要其中一个是后面短语中的下标，或同一语句 `REPLACING` 短语中的下标。** RM/COBOL 对此也有规则。

| 方言 | 规则 | 来源 |
| --- | --- | --- |
| `IBM` | 开始时计算一次 | Enterprise COBOL 6.4 Language Reference 第 360 页 |
| `ISO:1985` | 开始时计算一次 | X3.23-1985，VI-96，规则 4；`REPLACING` 短语：VI-99，规则 15 |
| `MF` | 开始时计算一次 | HRLHLHPDF90C |
| `RM` | 开始时计算一次 | RM/COBOL Language Reference 8.0 第 6-100 页，规则 4 |
| `GC` | 逐个短语计算 | 用 GnuCOBOL 3.2 实测 |

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(4) VALUE "AABB".
       01  I PIC 9 VALUE 1.
       01  ALL-N VALUE "000".
           05  N PIC 9 OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           INSPECT TEXT-IN TALLYING I FOR ALL "A" N(I) FOR ALL "B"
           DISPLAY I " " ALL-N
           STOP RUN.
```

使用 `IBM`、`ISO:1985`、`MF` 和 `RM` 时显示 `3 200`，因为语句开始时 `I` 为 1。使用 `GC` 时显示 `3 002`。要在每种方言下都得到 GnuCOBOL 的结果，请为每个计数器各写一条 `INSPECT`，`REPLACING` 也另写一条。

同一语句中带 `REPLACING` 时：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LETTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(4) VALUE "AAxB".
       01  I PIC 9 VALUE 1.
       01  ALL-LETTERS VALUE "PQR".
           05  LETTER PIC X OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           INSPECT TEXT-IN TALLYING I FOR ALL "A"
               REPLACING ALL "x" BY LETTER(I)
           DISPLAY I " " TEXT-IN
           STOP RUN.
```

使用 `IBM`、`ISO:1985`、`MF` 和 `RM` 时显示 `3 AAPB`，使用 `GC` 时显示 `3 AARB`。对 `IBM` 和 `MF` 来说这是推论：其手册说整条 `INSPECT`“只计算一次”，同时又说两个短语相当于两条语句。

## 拒绝的情况

**这些程序在旧版中可以运行，现在在启动之前就被拒绝：不显示也不写入任何内容。** 旧版的结果并不总是该方言的结果。请写成两条语句，或在语句之前把值传送到单独的数据项。

| 方言 | 情况 | 消息 |
| --- | --- | --- |
| `GC` | 要查找的内容或 `BEFORE`、`AFTER` 之后的内容依赖于前面短语的计数器的 `INSPECT TALLYING` | `INSPECT TALLYING with P in a phrase after one whose counter changes it` |
| `GC` | 一个 `DELIMITED BY` 之前有多个数据项，而语句可能改变该分隔符位置的 `STRING` | `STRING with several items before DELIMITED BY A, whose place this STRING can change` |
| `GC` | 同上，但 `DELIMITED BY` 之后是函数，而语句可能改变其值 | `STRING with several items before DELIMITED BY a function, whose value this STRING can change` |
| `RM` | 改变了某个操作数的位置所依赖的内容的 `STRING` 或 `UNSTRING` | `there is no rule for run.string-subscripts` |
| `IBM`、`ISO:1985`、`MF`、`RM` | 同时带 `TALLYING` 和 `REPLACING`，且 `REPLACING` 之后的函数依赖于计数器的 `INSPECT` | `INSPECT with TALLYING and REPLACING, with a function after REPLACING which depends on a counter` |

以下情况只有转换为 Java 时才拒绝，`run` 和编译后的程序可以执行：

- 使用 `GC` 时，操作数的位置在执行过程中变化的 `STRING` 或 `UNSTRING`。
- 使用 `IBM`、`ISO:1985` 和 `MF` 时，语句所改变的下标、位置或长度，其数据项的 `PICTURE` 带 `P` 或超过 18 位数字。

**两个参数被当作两个不同的数据项。** 如果 `CALL` 为两者传递了同一个数据项，上述 `GC` 和 `RM` 的拒绝不会发现这一点，结果可能与编译器不同。请为每个参数传递各自的数据项。

## 不存在的操作数

**`STRING` 和 `UNSTRING` 只有执行到某个操作数时，才因它不存在而停止。** 这适用于超出范围的下标、部分引用或出现次数，以及 `LINKAGE SECTION` 中没有地址的数据项。以下操作数是语句执行不到的：

- `STRING` 溢出之后的发送项和分隔符；`POINTER` 不在目标之内时，所有发送项和分隔符；
- `UNSTRING` 中没有分到文本段的接收项，以及它的 `DELIMITER IN` 和 `COUNT IN`；
- `POINTER` 不在文本之内时，`UNSTRING` 的分隔符、接收项和 `TALLYING IN` 的数据项。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NO-ROOM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(6) VALUE "abcdef".
       01  K PIC 9 VALUE 0.
       01  ALL-PARTS VALUE "pqr".
           05  PART PIC X OCCURS 3 TIMES.
       01  R PIC X(3).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           STRING TEXT-IN PART(K) DELIMITED BY SIZE INTO R
               ON OVERFLOW DISPLAY "NO ROOM " R
           END-STRING
           UNSTRING TEXT-IN DELIMITED BY "," INTO R PART(K)
           DISPLAY R " " ALL-PARTS
           STOP RUN.
```

使用 `IBM`、`ISO:1985`、`MF` 和 `GC` 时，它显示 `NO ROOM abc` 和 `abc pqr`：没有空间放 `PART(K)`，也没有文本段给它。如果 `R` 有七个字符，语句就会执行到 `PART(K)`，运行停止，消息是 `a subscript of PART is 0, and has to be from 1 to 3`。

- **哪些程序受影响：** 用旧版 `cobaltite java` 翻译的这四种方言的程序。它们在这样的语句处停止，消息如上，或者是 `a record is used, but it has no address`。请重新翻译：程序会继续运行，与 `run` 和编译后的程序相同，下面 Java 中尚未做到的情况除外。为此不需要在语句之前写 `IF K > 0` 这样的判断。
- **函数在开始时计算**：使用 `IBM`、`ISO:1985` 和 `MF` 时，溢出之后的函数也是如此，所以 `STRING TEXT-IN FUNCTION UPPER-CASE(PART(K)) DELIMITED BY SIZE INTO R` 会停止，除非 `POINTER` 不在目标之内。使用 `GC` 时，函数在轮到它时才计算。
- **使用 `GC` 时尚未做到**的情况：有些字节的内容未知，例如[输入描述](input/README.md)中有 `rest = "unknown"`。这时 `run` 和编译后的程序会停止，因为它们在语句之前查看所有操作数。
- **Java 中尚未做到，仅限 `STRING`**：数据项的字符未知时，例如 `B` 从 `CBL_ALLOC_MEM` 的新内存 `MOVE` 而来，Java 在急于检查这些字符的地方仍会停止，消息指出数据项或函数的结果。`P` 为 0 时的 `STRING FUNCTION TRIM(B) DELIMITED BY SIZE INTO R POINTER P`，或溢出之后的 `B DELIMITED BY ","`，会以 `B is used, but what is in it is not known` 停止；溢出之后的 `FUNCTION UPPER-CASE(B) DELIMITED BY ","` 的消息是 `the result of the function is used, but what is in it is not known`。在其他情况下，如 `STRING W DELIMITED BY SIZE B DELIMITED BY SIZE INTO A`，Java 与 `run` 一样继续运行；`UNSTRING` 没有这种停止，例如 T 未知时的 `UNSTRING W DELIMITED BY "," INTO A T` 与 `run` 一样继续运行。请先给 `B` 赋值，或在语句外加 `IF P > 0`。
- **`STRING` 的目标和 `UNSTRING` 的发送项在任何情况下都必须存在**，即使 `POINTER` 不在文本之内。
