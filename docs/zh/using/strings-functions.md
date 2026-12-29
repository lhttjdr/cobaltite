# 函数或字符串语句被拒绝时（Micro Focus）

本文是英文版 [`docs/using/strings-functions.md`](../../using/strings-functions.md) 的翻译，以英文版为准。

Micro Focus 的程序在 `NUMVAL-F` 处停止，或在 `STRING`、`UNSTRING`、字符函数处被拒绝时，应该修改什么。

相关：[文件中的语义规则](../execution/semantic-rules.md) · [手册没有确定的行为](../unspecified-behaviour.md) · [文档目录](../README.md#文档目录)

## 指数没有符号的数用于 NUMVAL-F

**程序在运行中停在该语句处；此前显示和写出的内容都保留。** 给指数写上符号：写 `1.5E+3`，不写 `1.5E3`。

- 受影响的是：把 `1.5E3` 这样的文本交给 `NUMVAL-F` 的 Micro Focus 程序。没有指数的文本不受影响，其他方言也不受影响。
- 旧的结果是 1500，现在没有结果。`NUMVAL-F` 的页面要求指数带符号（GUID-5166B535），其他形式的实参结果未定义（HRLHLHPDF790）。
- 带指数、且指数前超过 16 位的数也一样，例如 `12345678901234567E+0`：页面只允许 16 位。旧的结果保留全部数字。这样的数请不带指数书写。
- `TEST-NUMVAL-F` 可以事先检查：文本是数时为 0，否则为第一个错误的位置，这里是 5。

下面的程序会停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT-X PIC X(8) VALUE "1.5E3".
       01 AMOUNT-N PIC 9(5)V99.
       PROCEDURE DIVISION.
           COMPUTE AMOUNT-N = FUNCTION NUMVAL-F(AMOUNT-X)
           DISPLAY AMOUNT-N
           GOBACK.
```

`run` 给出消息：

```text
NUMVAL-F cannot get a number from "1.5E3   "
```

改为 `VALUE "1.5E+3"` 后显示 `0150000`。

## STRING、UNSTRING 和函数使用了手册不允许的数据项

**程序在运行之前就被拒绝：不显示也不写出任何内容。** `check` 把每一处报告为错误，`run`、`compile` 和 `java` 用同样的消息拒绝该程序。

- 受影响的是：含有下面四种写法之一的 Micro Focus 程序。其他方言的程序不受影响。
- STRING、UNSTRING、REVERSE、UPPER-CASE 和 LOWER-CASE 的规则见于 Object COBOL 4.1、Net Express 3.0 到 5.1、Server Express 1.0 到 5.1，以及 Visual COBOL 和 Enterprise Developer 2.1 到 12.0 的手册；TRIM 的规则见于 7.0 到 12.0 的手册。对 Micro Focus 的所有方言都给出该错误。
- 长度不固定时（例如含 `OCCURS DEPENDING ON` 的集团项），不检查 `POINTER`。
- `COMP-5`、`COMP-X` 项以及使用 `NOTRUNC` 的 `COMP` 项，按其字节而不是按 PICTURE 来衡量。如果运行时 `PICTURE` 由 `9` 组成的 `COMP-5` 或 `COMP-X` 项得到的位置比其 PICTURE 的位数多，程序仍会在该处停止，因此请给它足够的位数。

| 写法 | 以前的结果 | 应该怎样写 | 页面 |
| --- | --- | --- | --- |
| `STRING ... INTO` 集团项 | 集团项按文本填入 | 写集团项的一部分 `ORDER-G(1:6)`，或写基本项 | HRLHLHPDFC07 |
| `POINTER` 的位数容不下文本长度加 1 | 程序运行，到位置放不下时停止 | 使用位数足够的项 | HRLHLHPDFC07、HRLHLHPDFC0B |
| 没有 `DELIMITED BY` 的 `UNSTRING` 中的 `DELIMITER IN` 或 `COUNT IN` | 计数为接收项的长度 | 去掉它，或加上 `DELIMITED BY` | HRLHLHPDFC0B |
| 对数使用 `REVERSE`、`UPPER-CASE`、`LOWER-CASE` 或 `TRIM` | 数字被当作字符 | 使用重定义该数的字母数字项，或它的一部分 `AMOUNT(1:4)` | HRLHLHPDF71A、HRLHLHPDF71H、HRLHLHPDF70S、GUID-9DE0BF67 |

下面的程序被拒绝；以前它显示 `AB12C3044321`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-G.
          05 ORDER-ID PIC X(4).
          05 ORDER-TY PIC X(2).
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 POS PIC 9 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       PROCEDURE DIVISION.
           STRING "A1" "B2" "C3" DELIMITED BY SIZE INTO ORDER-G
           UNSTRING LINE-X INTO ORDER-ID COUNT IN CNT POINTER POS
           DISPLAY ORDER-G CNT FUNCTION REVERSE(AMOUNT)
           GOBACK.
```

消息如下：

```text
ORDER-G is a group, but the target of STRING has to be an elementary alphanumeric item (HRLHLHPDFC07)
COUNT IN CNT is in an UNSTRING without DELIMITED BY, which it needs (HRLHLHPDFC0B)
POS cannot hold 13, 1 more than the size of LINE-X, as the POINTER of UNSTRING has to (HRLHLHPDFC0B)
AMOUNT is a number, but the argument of REVERSE has to be of letters or other characters (HRLHLHPDF71A)
```

下面的程序被接受，显示的内容相同：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-G.
          05 ORDER-ID PIC X(4).
          05 ORDER-TY PIC X(2).
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 POS PIC 99 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       01 AMOUNT-X REDEFINES AMOUNT PIC X(4).
       PROCEDURE DIVISION.
           STRING "A1" "B2" "C3" DELIMITED BY SIZE INTO ORDER-G(1:6)
           UNSTRING LINE-X INTO ORDER-ID POINTER POS
           MOVE LENGTH OF ORDER-ID TO CNT
           DISPLAY ORDER-G CNT FUNCTION REVERSE(AMOUNT-X)
           GOBACK.
```

显示：

```text
AB12C3044321
```

<a id="names-of-functions"></a>

## 程序中的名称与函数同名

**`REPOSITORY` 段写有 `FUNCTION ALL INTRINSIC` 的程序，如果它自己的名称（数据项、条件、索引、常量、过程、文件、助记名或字母表等的名称）与内部函数同名，就会被拒绝。** 该段以 `INTRINSIC` 列出的函数也是如此。手册页面禁止这样写（HRLHLHPDF206）。

- 受影响的程序：写有该段并且有这种名称的 Micro Focus 程序。从 Net Express 3.1 和 Server Express 2.0 起。更早的版本中，该段没有函数。
- 只计算 Micro Focus 在所设版本中具有的函数：`CURRENCY-SYMBOL` 和 `SUBSTITUTE` 可以使用，`ULENGTH` 在级别 18 之前可以使用。级别 13 是否具有 `BOOLEAN-OF-INTEGER` 和 `INTEGER-OF-BOOLEAN` 尚不清楚，因此这两个名称在那里被拒绝，并由消息说明原因。
- 包含在写有该段的程序之内的程序也受影响。
- 其他程序不受影响：没有该段时，`RANGE` 就是普通名称。

下面的程序在执行任何内容之前被拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RANGES.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       REPOSITORY.
           FUNCTION ALL INTRINSIC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RANGE PIC 9(3) VALUE 7.
       PROCEDURE DIVISION.
           DISPLAY RANGE
           GOBACK.
```

```text
RANGE cannot be a name of the program, as the REPOSITORY paragraph has it as an intrinsic function (HRLHLHPDF206)
```

请给数据项改名，或只列出程序不写 `FUNCTION` 就使用的函数。改成下面的段后，程序显示 `007`：

```cobol
       REPOSITORY.
           FUNCTION UPPER-CASE INTRINSIC.
```
