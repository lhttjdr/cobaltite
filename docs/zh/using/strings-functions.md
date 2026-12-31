# 函数或字符串语句被拒绝时

本文是英文版 [`docs/using/strings-functions.md`](../../using/strings-functions.md) 的翻译，以英文版为准。

Micro Focus 的程序在 `NUMVAL-F` 处停止，或在 `STRING`、`UNSTRING`、字符函数处被拒绝时，应该修改什么。IBM、ISO 1985、RM/COBOL 和 GnuCOBOL 见[关于它们的一节](#ibmiso-1985rmcobol-和-gnucobol-的程序)。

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

## STRING、UNSTRING 和函数使用了 Micro Focus 手册不允许的数据项

**程序在运行之前就被拒绝：不显示也不写出任何内容。** `check` 把每一处报告为错误，`run`、`compile` 和 `java` 用同样的消息拒绝该程序。

- 受影响的是：含有下面四种写法之一的 Micro Focus 程序。其他方言有[自己的规则](#ibmiso-1985rmcobol-和-gnucobol-的程序)。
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

<a id="approximate-functions"></a>

## 结果为近似值的函数（UAR012）

**在 ARITHMETIC"MF" 下，数值函数的结果有 39 位，在 40 位寄存器中计算，并在第 39 位截断。`MEAN`、`MEDIAN` 和 `MIDRANGE` 可以运行；十个函数是点 `UAR012`，默认拒绝；六个三角函数在所有级别都拒绝。**

- 受影响的是：使用这些函数之一的、带 ARITHMETIC"MF" 的 Micro Focus 程序。其他方言不受影响：在那里 `MEAN(1 2 4) * 3` 对 IBM 得到 7.0000，对 GnuCOBOL 得到 6.9999。
- `MEAN`、`MEDIAN` 和 `MIDRANGE` 由其页面确定（smh1742952184402、fzh1742952184503、alv1742952184588），不需要设置。`E` 和 `PI` 不是点：它们的页面给出了 18 位小数（xjn1742952182451、jaz1742952185536）。
- 默认和 `measured` 在运行之前拒绝 `SQRT`、`LOG`、`LOG10`、`EXP`、`EXP10`、`VARIANCE`、`STANDARD-DEVIATION`、`ANNUITY`、`PRESENT-VALUE` 和 `RANDOM`，因为没有页面说明它们的 39 位中有多少位正确，也没有说明 `RANDOM` 给出哪些数（[手册没有确定的行为](../unspecified-behaviour.md)）。用 `--unspecified UAR012=unguaranteed` 接受它们，或者在 `cobaltite.toml` 中设置后用 `cobaltite run --project . ROOT.cbl`；警告会指出 `UAR012` 和 `39-digits`，各位的精度和 `RANDOM` 的数是我们的。
- `SIN`、`COS`、`TAN`、`ASIN`、`ACOS` 和 `ATAN` 在所有级别都拒绝，使用 `UAR012=unguaranteed` 时也一样：它们的结果是 COMP-2，尚未实现（HRLHLHCLANU038、pzm1742953020927）。
- 第 39 位是截断，不是舍入：页面没有说明是哪一种，而寄存器是截断的（HRLHLPDF603S005、zqh1742953045959）。
- 结果超过 39 位的精确数值函数尚未确定：没有页面说明 39 位以上的截断或长度溢出。

结果有变化的程序：

| 程序 | 以前 | 现在 |
| --- | --- | --- |
| `FUNCTION MEAN(1 2 4)` 与 ARITHMETIC"MF"，默认 | 拒绝（UAR012） | `     2.3333`，无需设置 |
| `(1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38`，`PIC 9V9(4)`，`UAR012=unguaranteed` | `10000`（1.0000，38 个 3） | `01000`（0.1000，39 个 3），默认设置下也一样 |
| `(FUNCTION SQRT(2) - 1) * 10 ** 38 ROUNDED`，`PIC 9(38)`，`UAR012=unguaranteed` | `41421356237309504880168872420969807857`（40 位） | `41421356237309504880168872420969807856`（39 位） |
| `FUNCTION SIN(1)` 不带 `ROUNDED` 放入 `PIC 9V9(17)`，`UAR012=unguaranteed` | 可以运行，显示 `084147098480789650` | 在所有级别都拒绝 |

下面的程序在默认设置下运行，显示 `     2.6667`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AVERAGE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC -(5)9.9(4).
       PROCEDURE DIVISION.
           COMPUTE SHOWN ROUNDED = FUNCTION MEAN(1 2 5)
           DISPLAY SHOWN
           GOBACK.
```

下面的程序在默认设置下被拒绝，消息以 `not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus` 开头；消息后面接着点 `UAR012` 和查过的内容：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ROOT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC -(5)9.9(4).
       PROCEDURE DIVISION.
           COMPUTE SHOWN ROUNDED = FUNCTION SQRT(2)
           DISPLAY SHOWN
           GOBACK.
```

命令 `cobaltite run --dialect MF --unspecified UAR012=unguaranteed ROOT.cbl` 显示 `     1.4142` 并给出警告；使用下面的 `cobaltite.toml` 运行 `cobaltite run --project . ROOT.cbl` 也一样：

```toml
[source]
dialect = "mf"

[unspecified]
rules = { UAR012 = "unguaranteed" }
```

下面的程序在默认设置下被拒绝，使用 `--unspecified UAR012=unguaranteed` 和 `UAR012=measured` 时也被拒绝，消息为 `not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SINE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC -(5)9.9(4).
       PROCEDURE DIVISION.
           COMPUTE SHOWN ROUNDED = FUNCTION SIN(1)
           DISPLAY SHOWN
           GOBACK.
```

文中，在 `PIC 9V9(4)` 中的 `COMPUTE N = (1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38` 显示 `01000`（0.1000；39 个 3）。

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

## IBM、ISO 1985、RM/COBOL 和 GnuCOBOL 的程序

**IBM、ISO 1985 和 RM/COBOL 的程序若含有其手册禁止的操作数，在运行之前就被拒绝：不显示也不写出任何内容。** `check` 把每一处报告为错误。GnuCOBOL 接受所有这些写法，与 cobc 3.2 相同。

| 写法 | 以前的结果 | 应该怎样写 | IBM | ISO 1985 | RM/COBOL 12 |
| --- | --- | --- | --- | --- | --- |
| `STRING` 的 `POINTER` 位数容不下接收项长度加 1 | 程序运行，到位置放不下时停止 | 使用位数足够的项 | SC27-8713-03，第 458 页 | X3.23-1985，VI-131 | PDF 第 441 页 |
| `UNSTRING` 的 `POINTER` 同样如此 | 同上 | 同上 | 第 466 页 | VI-136 | 不是错误 |
| 没有 `DELIMITED BY` 的 `UNSTRING` 中的 `DELIMITER IN` 或 `COUNT IN` | 计数为接收项的长度 | 去掉它，或加上 `DELIMITED BY` | 第 467 页 | VI-136 | PDF 第 448 页 |
| 对数使用 `REVERSE`、`UPPER-CASE`、`LOWER-CASE` 或 `TRIM` | 数字被当作字符 | 使用重定义该数的字母数字项 | 第 627、663、589、657 页 | X3.23a-1989，A-67、A-51 | 没有函数 |
| `STRING ... INTO A(2:3)`、`UNSTRING A(1:4)` | 使用该部分 | 在重定义该项的集团项中，为这一部分写一个基本项 | 不是错误 | VI-131、VI-136 | PDF 第 441、448 页 |

下面的程序被拒绝；以前在 IBM 和 ISO 1985 下它显示 `AB12044321`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 ORDER-ID PIC X(4).
       01 POS PIC 9 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       PROCEDURE DIVISION.
           UNSTRING LINE-X INTO ORDER-ID COUNT IN CNT POINTER POS
           DISPLAY ORDER-ID CNT FUNCTION REVERSE(AMOUNT)
           STOP RUN.
```

IBM 的消息如下；ISO 1985 的消息写的是它自己的页码：

```text
COUNT IN CNT is in an UNSTRING without DELIMITED BY, which it needs (SC27-8713-03, p. 467)
POS cannot hold 13, 1 more than the size of LINE-X, as the POINTER of UNSTRING has to (SC27-8713-03, p. 466)
AMOUNT is a number, but the argument of REVERSE has to be of letters or other characters (SC27-8713-03, p. 627)
```

下面的程序被接受，显示的内容相同：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LINE-X PIC X(12) VALUE "AB12CD".
       01 ORDER-ID PIC X(4).
       01 POS PIC 99 VALUE 1.
       01 CNT PIC 99.
       01 AMOUNT PIC 9(4) VALUE 1234.
       01 AMOUNT-X REDEFINES AMOUNT PIC X(4).
       PROCEDURE DIVISION.
           UNSTRING LINE-X INTO ORDER-ID POINTER POS
           MOVE 4 TO CNT
           DISPLAY ORDER-ID CNT FUNCTION REVERSE(AMOUNT-X)
           STOP RUN.
```

显示：

```text
AB12044321
```

### 带小数的位置

`N` 有小数时，`A(N:1)` 或 `A(1:N)` 的行为取决于方言：

| 方言 | 规则 | `N` 为 2.6 |
| --- | --- | --- |
| IBM | 定点数截断，浮点数舍入（SC27-8714-03，第 110 页）；浮点数恰好以 .5 结尾时，运行停止，点 `UAR023` | 2；浮点数为 3 |
| ISO 1985 | 运行在此停止，因为它必须是整数（X3.23-1985，IV-23） | 停止 |
| RM/COBOL | 运行在此停止，点 `UAR024`（Language Reference 12，PDF 第 199 页） | 停止 |
| GnuCOBOL | 每个操作数和每个商都截断，与 cobc 3.2 相同 | 2 |

- **ISO 1985 的表达式**按整个值判断。设 `K PIC 9 VALUE 5`，`A(K / 2 * 2:1)` 是 `A(5:1)`，与以前相同。`A(K / 2:1)` 以 `a start or length of reference modification is 2.5` 停止，`A(K / 3 * 3:1)` 以 `4.99999999999999` 停止，因为三分之一没有最后一位。两者以前也停止，只是消息不同。请先把这样的位置计算到整数项中，或使用 `FUNCTION INTEGER`。
- **GnuCOBOL 的结果不同：** 由带小数的数计算出的位置，或带除法的位置。`W` 为 1.5 时，`A(W + W:1)` 是 `A(2:1)`；以前是 `A(3:1)`。商带小数的整数也一样：`K` 为 5 时，`A(K / 2 * 2:1)` 是 `A(4:1)`；以前是 `A(5:1)`。如果需要的是两数之和，请先把位置计算到整数项中。
- **GnuCOBOL 在运行之前拒绝：** 位置中带小数的字面量（如 `A(1.5:1)`），以及 `USAGE` 不是 `DISPLAY` 的带小数的项。cobc 3.2 取它们去掉小数点后的数字，读到数据项之外。以前，算出的位置是数据项之内的整数时，这样的程序能运行：`K` 为 5 时，`A(K * 0.6:1)` 是 `A(3:1)`。
- **要在每种方言中都正确，** 请自己截断或舍入：`COMPUTE POS ROUNDED = N`，其中 `POS` 是整数项。
- 以前，这样的位置在大多数程序中使运行停止，消息例如 `A(0:1) is not within its 6 characters`。

### 现在可以运行的写法

- **`UNSTRING`** 可以拆分给出字符的函数，如 `UNSTRING FUNCTION UPPER-CASE(S)`，适用于 IBM、ISO 1985 和 GnuCOBOL。GnuCOBOL 在此还接受字面量，并把各段送入任何 `USAGE` 的数和编辑项。接收项为浮点数时，含有数字以外字符的段使运行停止。
- **`NUMVAL`、`NUMVAL-C` 和 `NUMVAL-F`** 可以与 `DECIMAL-POINT IS COMMA` 一起使用：`NUMVAL("1,5")` 对 IBM、ISO 1985 和 GnuCOBOL 都是 1,5（ISO 1985 没有 `NUMVAL-F`）。`NUMVAL("1.5")` 对 IBM 和 ISO 1985 使运行停止，对 GnuCOBOL 是 15，它跳过句点。
- GnuCOBOL 的 **`STRING`** 把字符原样放入编辑项和 `JUSTIFIED` 项；RM/COBOL 的 `STRING` 可以送入 `USAGE DISPLAY` 的数。
- Java 尚未支持：`UNSTRING` 送入浮点项，`STRING` 送入编辑项或 `JUSTIFIED` 项，以及函数 `TEST-NUMVAL`、`TEST-NUMVAL-C` 和 `TEST-NUMVAL-F`。
