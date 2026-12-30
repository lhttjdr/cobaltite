# 与早期 Cobaltite 不同的结果

本文是英文版 [`docs/using/other-results.md`](../../using/other-results.md) 的翻译，以英文版为准。

哪些程序计算、写出或显示的内容与早期 Cobaltite 不同，以及应该怎么做。

相关：[文件中的语义规则](../execution/semantic-rules.md) · [翻译为 Java](../translation/java.md) · [文档目录](../README.md#文档目录)

| 受影响的程序 | 早期 Cobaltite | 现在 | 怎么做 |
| --- | --- | --- | --- |
| IBM 大型机方言：[中间结果超过 30 位](#中间结果超过-30-位)，`ARITH(EXTEND)` 时超过 31 位 | 执行 `ON SIZE ERROR`，或运行停止；Java 按全部位数计算 | 丢掉最前面的位，给出警告，运行继续 | 改变运算的顺序 |
| GnuCOBOL：文件没有为此打开时，[`WRITE` 或 `REWRITE` 过短的记录，或 `REWRITE` 过长的记录](#过短或过长的记录) | 状态 44 | `WRITE` 为 48，`REWRITE` 为 49，没有先 `READ` 的 `REWRITE` 为 43 | 也要检查这些状态 |
| 其他所有方言：同样的情况，以及 `WRITE` 过长的记录 | 状态 44 | 运行在该处以 `UFI056` 停止 | 先打开文件，或用 `--unspecified UFI056=unguaranteed` 接受 GnuCOBOL 的状态 |
| IBM、ISO 1985 和 Micro Focus：[`STRING`、`UNSTRING` 或 `INSPECT TALLYING` 改变自己操作数的下标](string-subscripts.md) | 部分操作数使用改变后的下标 | 全部使用语句执行前的下标 | 需要改变后的下标时，用两条语句 |
| 所有方言：向多个数据项的 [`MOVE`](move-subscripts.md) 改变了发送项的下标或发送项本身 | 其后另一种类的接收项（如组）得到改变后的下标所指的元素 | 全部得到语句执行前的发送项。对 GnuCOBOL，没有下标也没有引用修改的发送项对每个接收项重新读取 | 需要改变后的内容时，用两条语句 |
| IBM、ISO 1985、Micro Focus 和 RM/COBOL：带 [`CORRESPONDING` 的 `MOVE`、`ADD` 或 `SUBTRACT`](move-subscripts.md#corresponding)，其中一对改变了组的下标 | 下一对使用另一个元素 | 所有各对都使用语句执行前的元素 | 为每一对写一条语句 |
| IBM、ISO 1985、RM/COBOL 和 Micro Focus：改变自己操作数下标的 [`INITIALIZE`](move-subscripts.md#initialize) | 后面的项使用改变后的下标 | 全部使用语句执行前的下标；如果会用到它而它无效，运行停止 | 需要改变后的下标时，为每个项各写一条 `INITIALIZE` |
| GnuCOBOL：`MOVE P(I) TO N G`，把带下标、符号无效（如 `12A`）的 `USAGE DISPLAY` 数字送入多个数据项 | `P(I)` 中的符号也被改为有效 | `P(I)` 保持不变，与 cobc 3.2 相同；`G` 仍得到有效的数字 | 如果要改正 `P(I)`，先写 `MOVE P(I) TO N`，再写 `MOVE P(I) TO G` |
| 使用 `URR061=unguaranteed` 的 IBM：向多个数据项的 [`MOVE`](overlapping-operands.md#按步骤的顺序继续运行)，其中一个已经改变了发送项，后面的一个从发送项内部开始 | 后面的接收项得到语句已经放在那里的内容 | 得到语句执行前的发送项 | 无需处理，或先把发送项送入单独的数据项 |
| GnuCOBOL：[由带小数的数或除法算出的位置](strings-functions.md)，如 `A(W + W:1)` | 对总和截去小数 | 每个操作数和每个商都截去小数，与 cobc 3.2 相同 | 先把位置算到整数项中 |
| Java：文件已打开，`OCCURS DEPENDING ON` 使 `WRITE` 或 `REWRITE` 的记录过短 | 写出记录，状态 00 | 不写出，状态 44，与 `run` 相同；[Micro Focus 和 IBM 会停止运行](occurs-count.md) | 重新翻译，并重新生成文件 |
| Java：`DISPLAY … UPON ENVIRONMENT-VALUE` 或 `ENVIRONMENT-NAME` 的 [`ON EXCEPTION` 和 `NOT ON EXCEPTION`](#environment-value-的异常) | Micro Focus：两者都不执行；GnuCOBOL：拒绝 | 执行，与 `run` 相同 | 重新翻译 |
| Java：[`PIC N` 项](#java-中的国家字符)与 `ZERO` 或 `SPACE` 的比较、类别条件、引用修改、`STRING`、`UNSTRING` 和 `INSPECT` | 把字节当作字符 | 每个国家字符是一个位置，与 `run` 相同 | 重新翻译 |
| Java：商的 `PICTURE` 中有 `P` 的 [`DIVIDE … REMAINDER`](#商中有-p-时的余数) | 余数不同 | 按商中实际保存的值求余数 | 重新翻译 |
| `run`、编译后的程序和 Java，使用 IBM 大型机方言，或使用 Micro Focus 和 `ARITHMETIC"OSVS"`、`"VSC2"`、`"ENTCOBOL"` 或 `"OS390"`：[同一语句](#商中有-p-时的余数) | 按整个商求余数 | 按商中实际保存的值求余数 | 重新编译和翻译。需要整个商时，把商放入没有 `P` 的项 |
| IBM 大型机方言：带 `ROUNDED` 或商为数字编辑项的[同一语句](#商中有-p-时的余数) | 可以运行 | 运行前拒绝（`UAR026`） | 把商放入没有 `P` 的项，或接受按商中实际保存的值求出的余数 |
| 使用 `REMAINDER"2"` 的 Micro Focus：[同一语句](#商中有-p-时的余数) | 可以运行 | 运行前拒绝（`UAR025`） | 把商放入没有 `P` 的项，或接受按商中实际保存的值求出的余数 |
| 没有预编译器选项的 Micro Focus：`EXEC SQL` 使用[超过 8 字节的二进制宿主变量](input/sql.md#没有-procobol-时超过-8-字节的二进制宿主变量)，如 `PIC S9(19) COMP-5` | 能运行 | 运行之前被拒绝 | 给出预编译器的选项，或改用 `COMP-3` 项再转存 |
| Pro\*COBOL：[条目有一部分在 `COPY` 副本文件中的宿主变量](input/procobol-options.md#procobol-host-partly-in-copy)，如 `01 P COPY M.`，或条目在其 `REPLACING` 中 | 可以运行 | 运行前拒绝 | 把整个条目写在程序中，或写在 `EXEC SQL INCLUDE` 的成员中；副本文件中只有 `VALUE`、句点或注释时，`--unspecified USQ140=unguaranteed` 保持原来的结果 |
| Pro\*COBOL：[由副本文件中的条目描述的宿主变量](input/procobol-options.md#procobol-host-partly-in-copy)：`PICTURE` 或 `OCCURS` 中的 78 级、`SAME AS`、类型、66 级，或改写整个条目的 `REPLACE` | 可以运行 | 运行前拒绝 | 把描述它的内容写在程序中，或写在 `EXEC SQL INCLUDE` 的成员中 |
| 使用 COMP5=YES 的 Pro\*COBOL：[`USAGE COMP` 写在 `COPY` 的 `REPLACING` 中的二进制项](input/procobol-options.md#procobol-comp5) | `COMP-5` | `COMP`，与副本文件中的项相同 | 需要 `COMP-5` 时，声明为 `COMP-5` |
| 使用 COMP5=YES 的 Pro\*COBOL：[`WHENEVER ... DO CALL "SUB" USING SQLCA`](input/procobol-options.md#procobol-comp5-sqlca)，或 Oracle 写入的其他区域 | 可以运行 | 运行前拒绝（`UDT053`），与 `CALL "SUB" USING SQLCA` 相同 | 包含 `SQLCA5`，或用 `--unspecified UDT053=unguaranteed` 接受 COMP-5 |
| Pro\*COBOL：[`WHENEVER ... DO CALL "SUB" USING P`](input/procobol-options.md#procobol-host-partly-in-copy)，而 `COPY` 副本文件中另有一个 P | 传递程序中的那一个 | 运行前拒绝，因为 P 对 COBOL 有歧义 | 给该项起一个唯一的名字，或用 `MOVE` 传送到这样的项并写那个项的名字 |
| 使用 COMP5=YES 的 Pro\*COBOL：[条目中有 `COPY`，或 `PICTURE` 需要副本文件中 78 级的 `COMP`、`COMP-4`、`BINARY` 或 `VARYING` 项](input/procobol-options.md#procobol-comp5)，如 `01 N COMP COPY P9.` | `COMP-5` | 运行前拒绝（`USQ141`） | 写出整个条目，或声明为 `COMP-5`；`--unspecified USQ141=unguaranteed` 保持 `COMP-5` |
| Java：Micro Focus 的 [`INIT-BY-TYPE` 下的索引名](#索引名的初始值) | 其他值 | 1 | 重新翻译 |
| Java：[`SYNCHRONIZED` 空出的字节](#synchronized-空出的字节) | X'00' 处是空格 | 与 `run` 相同 | 重新翻译 |
| Java：由对组的 `MOVE` 或被调用的程序放入组内数值项的[非数字字符](#非数字字符) | 变成了数字 | 保持不变，与 `run` 相同 | 重新翻译 |
| Java：IBM 大型机方言，读入较短的记录后 [`MOVE` 到记录区的一部分](#记录区的其余部分) | 其余部分当作已有定义 | 使用其余部分时运行停止，与 `run` 相同 | 只读取记录中有的内容，或填满整个记录区 |
| IBM 大型机方言：在指针比较、`ADVANCING`、`LINAGE`、`JSON GENERATE`、`XML GENERATE` 中，或作为 `RELATIVE KEY`、`LINK` 与 `XCTL` 的程序名，使用[较短的记录留下的未定义数据项](#较短的记录留下的未定义数据项) | 用这些字节里原有的内容继续运行 | 运行在该处停止 | 先检查记录的长度 |
| Java，且[输入描述](input/README.md)没有说明参数的全部内容：`GO TO … DEPENDING ON` 的数字或 `CALL` 的名称[在没有说明的部分中](#描述没有说明的数字和名称) | `GO TO` 继续执行下一条语句；`CALL` 停止，消息中没有可读的程序名 | 运行在该处停止，与 `run` 相同 | 在描述中给该数据项一个值，并重新翻译 |
| `run`，且[输入描述](input/README.md)没有说明参数的全部内容：对该部分中[含有 `FILLER` 的组执行 `INITIALIZE`](#initialize-不改变的-filler)，然后使用整个组 | 用没有人给出的字节继续运行 | 运行在该处停止，与 Java 相同 | 在 `INITIALIZE` 之前向该组传送内容，或在描述中给出其余部分 |
| `run`，且有这样的描述：对该部分中的指针执行 `SET`，或对其中的数据项执行 `ACCEPT`，然后使用它 | 运行停止，因为该数据项未知 | 运行继续，因为该数据项已有值 | 无需处理 |
| Java：[类名会与翻译所用的 Java 类同名的程序](#java-的类名)，例如 `SHORT`、`INTEGER` 或 `LOCAL-DATE` | javac 拒绝这些类 | 类名带数字，如 `Short2` 或 `LocalDate2` | 启动带数字的类 |
| Java：没有 `FILE STATUS` 和 `USE` 过程的[文件语句失败](files.md)，文件名在数据项中（`ASSIGN TO DYNAMIC`），而文件从未打开，或该项后来改变了 | 消息中没有文件名，`reading F () failed with the status 47`，或是上次 `OPEN` 时的文件名 | 消息中是该项当时的文件名，`reading F (f.dat) failed with the status 47`，与 `run` 相同 | 无需处理。重新翻译后消息才会改变 |
| Java：[对数据项的一部分执行 `INITIALIZE`](#对数据项的一部分执行-initialize)，如 `INITIALIZE A(3:2)` | 翻译被拒绝 | 该部分变成空格，与 `run` 相同；数值项的一部分尚不支持 | 重新翻译 |
| Java：对表中的项执行 `REPLACING` 后为字面量的 `INITIALIZE`，或对表中的编辑项执行 `INITIALIZE` | `javac` 拒绝该类，或翻译被拒绝 | 与 `run` 相同 | 重新翻译 |
| Java，`GC` 以外的方言：`REPLACING` 后为字面量的 `INITIALIZE G(I)`，其中 `I` 位于 `G(I)` 的存储中，并且两个被设置的项之间有一个不设置的项 | 后面的项属于另一个表元素，没有任何消息 | 全部属于同一个表元素，与 `run` 相同 | 重新翻译 |
| 所有方言：[PICTURE 后面跟着逗号和空格](#picture-后面的逗号)，例如 `PIC 99, VALUE 5` | 逗号被当成图形的一部分：该项成为编辑项并多出一个字节，或者程序被拒绝 | 逗号是分隔符 | 重新编译和翻译；记录中含有这种项的文件要重新写出 |
| Java：[带 `SUM` 的报表](#java-中位于-copybook-的报表)，其 `RD` 或 `GENERATE` 在 copybook 中 | 合计为 0。copybook 中 `GENERATE` 前面的语句可能执行两次 | 与 `run` 相同 | 重新翻译，并重新生成报表 |
| Micro Focus：[屏幕节组项上的子句](#屏幕上组项的子句)，例如 `01 S BLANK SCREEN JUSTIFIED` | 有的只对组项本身有效，`JUSTIFIED` 完全无效 | 对组中的各项有效，与写在每一项上相同；`BELL`、`ERASE`、`BLANK LINE` 和 `SIGN` 写在组项上会被拒绝（`USC051`、`USC052`） | 把子句写在需要它的项上 |
| Micro Focus：[一个程序中是 `EXTERNAL AS "rec"`，另一个中是 `AS "REC"`](calls.md#external-as-中的大小写)，或 `01 REC EXTERNAL.` 和 `AS "rec"` | 一个记录 | 两个记录，各有自己的内容；没有任何提示 | 在所有程序中用相同的大小写写该文字 |
| GnuCOBOL、IBM 和 ISO 1985：[两个运行同时使用一个相对文件或索引文件](#另一个运行打开着的相对文件或索引文件)，其中一个写入 | 双方的状态都是 00，修改可能无提示地丢失 | 第二个 `OPEN` 的状态为 61（GnuCOBOL）或 93（IBM）；ISO 1985 的第二个运行停止 | 依次运行，或检查状态，稍后再运行 |
| Micro Focus：[`OPEN` 相对文件或索引文件](#调用方是其他方言程序时的文件)，而调用它的 GnuCOBOL、IBM 或 ISO 1985 程序打开着该文件，使用 `run` 或编译 | 状态 00 | 9/065，除非双方都是 `INPUT`；Java 以前就是如此 | 在 `CALL` 之前 `CLOSE` 该文件 |
| Micro Focus：一个运行正以 deny-mode 3 读某文件，再次用 [`CBL_OPEN_FILE`](library-routines.md) 打开它来写，而另一个运行也在读它 | `run` 和编译后的程序：每种情况下运行都停止。Java：每种情况下都是 14657 | 另一个运行拒绝写入时为 14657。双方都可以使用该文件时运行停止，Java 也是如此，因为这里不支持 | 先在另一个运行中关闭该文件，或检查 `RETURN-CODE` 是否为 14657，稍后再试 |
| Micro Focus：用 `CBL_OPEN_FILE` 读取另一个运行正在读的文件，而那个运行用来写的句柄未能打开或已经关闭 | 被拒绝，或运行停止 | 可以打开 | 无需改动 |
| IBM 和 ISO 1985：同时打开着的[同一运行的两个 `SELECT` 使用一个索引文件](#一个索引文件的两个-select)，其中一个写入 | 先关闭的一方的修改无提示地丢失，另一方读到旧记录 | 两项修改都保留，各自能读到对方写入的内容。两者的键或记录长度不同时，第二个得到 39 | 两者使用相同的键和记录长度 |

## 中间结果超过 30 位

**`ARITH(COMPAT)` 下，语句的中间结果最多有 30 位。超过时丢掉最前面的位，这不是长度错误。** Enterprise COBOL 6.5 的 Programming Guide 说明每一步保留多少位，并说 "the program continues running"（附录 A，第 837-840 页）。`ON SIZE ERROR` "applies only to final results, not to any intermediate results"（Language Reference 6.4，第 297 页）。

第一条语句的乘积有 31 位，所以丢掉第一位。第二条语句先做除法：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(18) VALUE 100000000000000000.
       01 B PIC 9(18) VALUE 20000000000005.
       01 R PIC 9(18).
       PROCEDURE DIVISION.
           COMPUTE R = A * B / A
           DISPLAY R
           COMPUTE R = A / A * B
           DISPLAY R
           GOBACK.
```

用 `--dialect IBM` 时显示

```text
000000000000000005
000020000000000005
```

并在一次运行中给出一次这个警告：

```text
warning: an intermediate result has more than 30 digits: its first digits are cut off
```

请先除后乘。第一行写 `CBL ARITH(EXTEND)` 时有 31 位，第一条语句也会正确；`cobaltite java` 拒绝这个选项。

超过 30 位的乘方（`**`）还不是这样：仍是长度错误，因为手册没有说明乘方的内部结果有多少位。

## 过短或过长的记录

**在 GnuCOBOL 中，文件的状态先于记录的长度。** 对没有为输出打开的文件执行 `WRITE`，无论长度如何都得到 48。只有在记录本来可以写出或替换时，字符过少的记录才得到 44。这是用 cobc 3.2 测得的。

ISO 由实现者决定，IBM 和 Micro Focus 的手册没有说明。所以在其他所有方言中，两种情况同时成立时运行停止，点为 [`UFI056`](../unspecified-behaviour.md)。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOSHORT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD 3 TO 5.
       01 R.
          02 C PIC 9.
          02 T PIC X OCCURS 2 TO 4 DEPENDING ON C.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           MOVE 1 TO C
           WRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

用 `--dialect GC`，或用 `--dialect IBM --unspecified URR060=unguaranteed --unspecified UFI056=unguaranteed` 时，显示如下。早期 Cobaltite 的第一行是 44，Java 的第二行是 00。用 `--dialect MF --unspecified URR060=unguaranteed` 时显示 48 和 00：在那里，只有 `RECORD VARYING … DEPENDING ON` 的数值会给出无效的长度。

没有 `URR060=unguaranteed` 时，用 `--dialect MF` 或 `IBM` 运行会停在第一个 `WRITE`：出现次数[小于 `OCCURS` 的第一个数](occurs-count.md)。

```text
48
44
```

**过长的记录同样受影响。** 这里 `N` 给出 9 个字符，而文件的记录最多 5 个：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOOLONG.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'long.dat' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 5 DEPENDING ON N.
       01 R PIC X(5).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 N PIC 9 VALUE 9.
       PROCEDURE DIVISION.
           WRITE R
           DISPLAY S
           REWRITE R
           DISPLAY S
           OPEN OUTPUT F
           WRITE R
           DISPLAY S
           CLOSE F
           GOBACK.
```

用 `--dialect MF` 或 `IBM` 时，运行在第一个 `WRITE` 处以 `UFI056` 停止；早期 Cobaltite 三次都是 44。用 `--unspecified UFI056=unguaranteed` 时显示：

```text
48
49
44
```

## ENVIRONMENT-VALUE 的异常

**在 Java 中，用于环境变量的 `DISPLAY` 的短语会执行。** 没有选定名称就给出值，就是异常（HRLHLHPDF80D）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETTING.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC X(5) VALUE 'on'.
       01 W PIC X(7).
       PROCEDURE DIVISION.
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           DISPLAY 'MODE' UPON ENVIRONMENT-NAME
           DISPLAY V UPON ENVIRONMENT-VALUE
              ON EXCEPTION MOVE 'no name' TO W
              NOT ON EXCEPTION MOVE 'set' TO W
           END-DISPLAY
           DISPLAY W
           GOBACK.
```

用 `--dialect GC` 或 `MF` 时显示如下；早期 Java 在 Micro Focus 下显示两个空行：

```text
no name
set    
```

## Java 中的国家字符

**在 Java 中，`PIC N` 项的每个字符是一个位置。** `ZERO` 和 `SPACE` 与该项一样长（Enterprise COBOL 6.4 的 Language Reference，第 75、277 和 358 页）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WIDE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC N(4).
       01 K PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           MOVE ZERO TO N
           IF N = ZERO DISPLAY 'zero' ELSE DISPLAY 'not zero' END-IF
           MOVE N'abcd' TO N
           IF N(2:2) = N'bc' DISPLAY 'bc' ELSE DISPLAY 'not bc' END-IF
           INSPECT N TALLYING K FOR CHARACTERS
           DISPLAY K
           GOBACK.
```

用 `--dialect IBM` 时显示如下；早期 Java 显示 `not zero`、`not bc` 和 `8`：

```text
zero
bc
4
```

## 商中有 P 时的余数

**余数按商的项中保存的值计算。** 商 176 在 `PIC 9(3)PP` 中是 100，1234 - 7 * 100 是 534。IBM 大型机方言也是如此：“identifier-3, the quotient”（Enterprise COBOL 6.4 Language Reference，第 338 页）。用 `--dialect IBM` 时程序显示 `001 534`，以前显示 `001 002`。

**对 IBM，带 `ROUNDED` 或商为数字编辑项的同一语句在运行前被拒绝。** 这时商在中间字段中，该页没有说明中间字段是否有该项所没有的那些位。这是 [UAR026](../unspecified-behaviour.md#已登记的点) 这一点；这样的程序以前可以运行，得到 002。请把商放入没有 `P` 的项，或接受 534 并得到警告：`cobaltite run --dialect IBM --unspecified UAR026=unguaranteed PROG.cbl`，或在 `cobaltite.toml` 的 `[unspecified]` 下写 `rules = { UAR026 = "unguaranteed" }`。

**对 Micro Focus，`ARITHMETIC` 不改变余数，而 `REMAINDER"2"` 在这里被拒绝。**

- 用 `$SET ARITHMETIC"VSC2"` 时程序显示 `001 534`，以前显示 `001 002`。求余数用的商是该项中的商（HRLHLHPDF80E）；`ARITHMETIC` 只涉及表达式的中间结果。
- 用 `$SET REMAINDER"2"` 时程序在运行前被拒绝，因为该指令的页面没有说明其商的最后一位在哪里（HRCDRHCDIR96）。这是 [UAR025](../unspecified-behaviour.md#已登记的点) 这一点。请把商放入没有 `P` 的项，或接受 534 并得到警告：`cobaltite run --dialect MF --unspecified UAR025=unguaranteed PROG.cbl`，或在 `cobaltite.toml` 的 `[unspecified]` 下写 `rules = { UAR025 = "unguaranteed" }`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HUNDREDS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC 9(3)PP.
       01 R PIC 9(3).
       PROCEDURE DIVISION.
           DIVIDE 1234 BY 7 GIVING T REMAINDER R
           DISPLAY T ' ' R
           GOBACK.
```

用 `--dialect GC` 时显示如下；早期 Java 显示 `00100 002`。用 `--dialect MF` 时显示 `001 534`：

```text
00100 534
```

## 索引名的初始值

**在 Java 中，`INIT-BY-TYPE` 打开时，`WORKING-STORAGE SECTION` 中的索引名从 1 开始**（GUID-FC6FFD2F）。

```cobol
      $SET INIT-BY-TYPE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRSTONE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          02 C PIC X OCCURS 3 INDEXED BY K.
       01 I PIC 9(9).
       PROCEDURE DIVISION.
           SET I TO K
           DISPLAY I
           GOBACK.
```

用 `--dialect MF` 时显示如下；早期 Java 显示 `538976288`：

```text
000000001
```

## SYNCHRONIZED 空出的字节

**在 Java 中，空出的字节与 `run` 相同。** 这个程序把其中的 X'00' 显示为句点：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SLACK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 M.
          02 N PIC X VALUE 'N'.
          02 O PIC S9(4) COMP-5 SYNC.
       PROCEDURE DIVISION.
           INSPECT M REPLACING ALL LOW-VALUE BY '.'
           DISPLAY M
           GOBACK.
```

用 `--dialect GC` 或 `IBM` 时显示如下；早期 Java 显示 `N ..`：

```text
N...
```

## 非数字字符

**在 Java 中，组保留 `MOVE` 放入的字符，即使其中的数据项是数值。** 被调用的程序放入其参数的字符也是如此。把这样的数值项与字符比较或移动到字符项时，使用它自己的字符；符号在前或单独存放时，早期 Java 会停止。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LETTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          02 N PIC 9(4) VALUE 0.
       PROCEDURE DIVISION.
           MOVE ALL '1A' TO G
           DISPLAY G
           GOBACK.
```

用 `--dialect GC`、`IBM` 或 `MF` 时显示如下；早期 Java 显示 `1111`：

```text
1A1A
```

## 记录区的其余部分

**在 Java 中，`MOVE` 到记录区的一部分不会使其余部分有定义。** 读入较短的记录后，其余部分 "is undefined"（Enterprise COBOL 6.4 的 Language Reference，第 429 页），使用它时运行停止。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REST.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'rest.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           MOVE 'XY' TO R(4:2)
           DISPLAY R(1:5)
           DISPLAY R
           CLOSE F
           GOBACK.
```

用 `--dialect IBM` 时，第一个 `DISPLAY` 显示如下，第二个使运行停止；早期 Java 把其余部分显示为空格：

```text
ABCXY
```

消息：

```text
R is used, but READ left it undefined
```

## 较短的记录留下的未定义数据项

**使用 IBM 大型机方言时，语句用到所读记录末尾之后的字节时，运行就在该语句停止。** 这些字节的内容 "is undefined"（Enterprise COBOL 6.4 的 Language Reference，第 429 页）。有两种使用尚未检查，运行会带着字节中的内容继续：`FILE STATUS` 或 `RELATIVE KEY` 之前的表的元素个数，以及 `GIVING` 或 `RETURNING` 之后的数据项的下标和长度。以下也算使用：

- 条件中的指针，如 `IF P = NULL`；
- `WRITE … ADVANCING` 的行数；
- `LINAGE` 的数据项，在一页开始时：`OPEN OUTPUT` 和 `OPEN EXTEND`，以及带 `ADVANCING PAGE` 的或本页已写不下的 `WRITE`（第 190 页）。不换页的 `WRITE` 不使用它们；
- `JSON GENERATE` 和 `XML GENERATE` 写出的内容，以及带 `SUPPRESS … WHEN` 的数据项，因为条件要用到它。不带 `WHEN` 的 `SUPPRESS` 略去的数据项不算使用：因此可以用它略去较短的记录中没有的数据项；
- 语句需要的 `RELATIVE KEY`；
- `JSON GENERATE`、`JSON PARSE` 或 `XML GENERATE` 没有写入、而在其后使用的数据项。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHORTREC.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'short.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R.
          05 K PIC X(3).
          05 N PIC 9(3).
       WORKING-STORAGE SECTION.
       01 L PIC 9.
       01 J PIC X(40).
       01 C PIC 99.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'ABC123' TO R
           MOVE 3 TO L
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           IF L < 6
              JSON GENERATE J FROM K COUNT C
              DISPLAY J(1:C)
           END-IF
           JSON GENERATE J FROM R COUNT C
           DISPLAY J(1:C)
           CLOSE F
           GOBACK.
```

用 `--dialect IBM` 时，第一个 `JSON GENERATE` 显示如下，第二个使运行停止：

```text
{"K":"ABC"}
```

消息：

```text
N is used, but READ left it undefined
```

使用这样的数据项之前先检查记录的长度，如程序中对 `L` 的检查，或者在 `READ` 之后向该数据项写入内容。

## PICTURE 后面的逗号

**逗号后面是空格或行尾时，图形到逗号之前结束，逗号不属于图形。** 所以 `PIC 99, VALUE 5` 是两位数字。以前的 Cobaltite 把逗号算进图形，该项就成了编辑项，多出一个字节，它所在的组和记录也随之变长。这条规则适用于每种方言（Micro Focus：HRLHLHCLANU904；Enterprise COBOL 6.4 Language Reference，第 50 页）。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PART.
          05 PART-COUNT PIC 99, VALUE 5.
          05 PART-PRICE PIC 9,999, VALUE "1,234".
          05 PART-SHELF PIC 99,.
       PROCEDURE DIVISION.
           MOVE 7 TO PART-SHELF.
           DISPLAY PART "/".
           GOBACK.
```

程序显示如下。以前的 Cobaltite 在 Micro Focus 下显示 `05,1,234 07,/`，在其他方言下拒绝该程序：

```text
051,23407,/
```

- **文件：** 含有这种项的记录现在变短了。请重新写出文件，或者在描述旧文件时把逗号写进图形。
- **要在项中保留逗号，** 请把该子句放在描述项的末尾，逗号后面紧跟句点，如 `PART-SHELF`。
- **现在会被拒绝：**
  - `PIC 99, VALUE "05,"`，消息是 `a number needs a numeric VALUE`。请写 `VALUE 5`。
  - `PIC 9,999, VALUE "1,234,"`，消息是 `the VALUE is longer than the item`。请写 `VALUE "1,234"`。
- **逗号与描述项末尾的句点之间有空格时，** 例如 `PIC 99, .`，逗号是分隔符。在 IBM 方言下它属于图形，`PIC 99. .` 的第一个句点也是如此（Language Reference，第 794 页），前提是图形带上该符号仍然有效。因此在 IBM 方言下，`PIC 99. .` 的项及其记录现在多一个字节：请重新写出文件，或者去掉一个句点。在 ISO 2002 及以后的标准和 Hitachi 方言下，程序被拒绝（`UDT076`）：请写 `PIC 99,.` 或 `PIC 99.`
- **没有空格时，** 例如 `PIC 99,VALUE 5`，逗号属于图形，程序被拒绝。
- **GnuCOBOL** 最多去掉两个逗号（`PIC 99,, VALUE 5`），与 cobc 3.2 相同，并拒绝 `PIC 99., VALUE "12."` 以及紧跟在图形后面的全角空格。

## 描述没有说明的数字和名称

**在 Java 中，如果数字或名称位于输入描述留作未知的参数部分，`GO TO … DEPENDING ON` 和 `CALL` 会使运行停止。** 早期 Java 把这些字节当作数字，所以 `GO TO` 继续执行下一条语句；`CALL` 停止时的消息中，程序名无法读出。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHOICE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P.
          05 K PIC X.
          05 N PIC S9(9) COMP-5.
          05 P-NAME PIC X(8).
       PROCEDURE DIVISION USING P.
           DISPLAY K
           GO TO FIRST-WAY OTHER-WAY DEPENDING ON N.
           DISPLAY 'NONE'
           GOBACK.
       FIRST-WAY.
           DISPLAY 'FIRST'
           GOBACK.
       OTHER-WAY.
           DISPLAY 'OTHER'
           GOBACK.
```

使用下面的描述（其文件由 `COBALTITE_INPUT` 指定）：

```toml
format = 1

[[parameters]]
name = "P"
rest = "unknown"
[parameters.values]
K = "A"
```

程序显示如下并停止：

```text
A
```

消息：

```text
N is used, but what is in it is not known, as it comes from the parameter P, of which the description of the input does not tell all
```

在 `[parameters.values]` 下给这样的数据项一个值：

```toml
N = 2
P-NAME = "SUBPROG"
```

## 对数据项的一部分执行 INITIALIZE

**Java 可以翻译带引用修改的数据项的 `INITIALIZE`，与 `run` 和编译后的程序相同：该部分变成空格。** 以前翻译被拒绝，消息是 `not supported in Java: INITIALIZE CODE-1(3:2)`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLEARS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-1 PIC X(6) VALUE "ABCDEF".
       PROCEDURE DIVISION.
           INITIALIZE CODE-1(3:2)
           DISPLAY CODE-1
           STOP RUN.
```

显示：

```text
AB  EF
```

Java 尚不支持数值项（如 `PIC 9(6)`）的一部分：翻译被拒绝，消息是 `not supported in Java: setting some of the digits of CODE-1`。

## INITIALIZE 不改变的 FILLER

**`INITIALIZE` 不向 `FILLER` 放入任何内容，所以输入描述没有说明的 `FILLER` 仍然未知。** 此后使用整个组会使运行停止（HRLHLHPDF90B）。组中有名称的数据项可以使用。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EMPTIED.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P.
          05 K PIC X.
          05 FILLER PIC XX.
          05 N PIC 9.
       PROCEDURE DIVISION USING P.
           INITIALIZE P
           DISPLAY N
           IF P = SPACES DISPLAY 'EMPTY' END-IF
           GOBACK.
```

使用上面程序 `CHOICE` 的描述，但不给出 `K` 的值，程序显示以下内容后停止：

```text
0
```

消息：

```text
P is used, but what is in it is not known, as it comes from the parameter P, of which the description of the input does not tell all
```

在 `INITIALIZE` 之前写 `MOVE SPACES TO P`，或在描述中给出 `rest = "spaces"`。

## Java 中位于 copybook 的报表

**无论 `RD` 和 `GENERATE` 在哪里，Java 程序都会累加报表的合计，与 `run` 和编译后的程序相同**（HRLHLHRWRI10）。在早期 Cobaltite 中，如果条目与 `GENERATE` 不在同一个文件中，每个带 `SUM` 的项都是 0：`RD` 在 copybook 中、`GENERATE` 在 copybook 中，或者两者在两个 copybook 中。当时没有任何提示。例如，程序的报表节中有 `copy "list.cpy".`，而 `list.cpy` 是：

```cobol
rd r1 control is c.
01 d1 type detail line plus 1.
 02 column 1 pic x value "D".
 02 column 2 pic 9(6) source a.
01 type control footing c line plus 1.
 02 column 1 pic x value "T".
 02 column 2 pic 9(6) sum a.
```

`A` 先为 1、再为 20 时执行 `GENERATE D1`，打印以下内容，而以前最后一行是 `T000000`：

```text
D000001
D000020
T000021
```

还有一个结果是错的。`ag.cpy` 中有 `ADD 1 TO A` 和 `GENERATE D1`，并且两次复制前后相接时，第二份中的 `ADD` 执行了两次：

```cobol
    copy "ag.cpy".
    copy "ag.cpy".
```

**以前能继续运行的程序现在可能停止。** 如果 `SUM` 的项中有不是数字的字符，例如 `PIC 9(4)` 中的 `ab12`，早期的 Java 程序在 `RD` 或 `GENERATE` 位于 copybook 时不累加该项，打印 0 并继续运行。现在它在这条 `GENERATE` 处以状态 3 停止，与 `run` 和编译后的程序相同。Micro Focus 下它写出以下内容，其中没有源代码中的位置，而 `run` 会指出位置：

```text
'ab12' is not a number (error 163, COBRT163: the characters of a numeric item do not agree with its picture)
```

请在 `GENERATE` 之前给该项赋一个数值，或者用 `IF A NUMERIC` 检查它。

- **受影响的程序：** 翻译为 Java、有报表节并使用 `COPY` 的程序。`run` 和编译后的程序一直是正确的。
- **怎么做：** 重新翻译程序，并重新生成报表。这种程序改变过的项（如这里的 `A`）在文件中也可能是错的。

## 屏幕上组项的子句

**Micro Focus 屏幕节中组项上的子句，对组中每个可以有该子句的项都有效**，即使 `DISPLAY` 或 `ACCEPT` 只指定其中一项。同一子句出现在多个层次时，最内层的有效（HRLHLHPDF501）。`run` 和编译后的程序都是如此；Java 拒绝所有屏幕。

| 组项上的子句 | 早期 Cobaltite | 现在 |
| --- | --- | --- |
| `JUSTIFIED` | 被忽略 | 对字母数字项和字母项有效，对数字项和编辑项无效（HRLHLHPDF50G、HRLHLHPDF40B） |
| `BLANK WHEN ZERO`，组中有数字项 | 被忽略，后来被拒绝 | 对不带 `S` 的数字项和数字编辑项有效（HRLHLHPDF506）；在 `NOBWZSTAR` 下对带 `*` 的图像无效 |
| `BLANK SCREEN`，并且 `DISPLAY` 组中的一项 | 屏幕的其余部分保留 | 先清除屏幕，与 `DISPLAY` 该组相同（HRLHLHPDF505）。使用过窗口语法（`DISPLAY WINDOW`）之后，运行在此以 `USC038` 停止，与 `BLANK SCREEN` 写在该项上时相同 |
| 项或组项的 `CONTROL` 中有 `NO BLANK SCREEN`，而外层组项有 `BLANK SCREEN` | `DISPLAY` 该组时清除屏幕 | 这些词对该项有效。如果所显示的另一项仍有 `BLANK SCREEN`，屏幕会被清除（HRLHLHPDF509） |
| `BLANK SCREEN` 写在不是第一个的组项或项上 | 它前面的条目所显示的内容被清除 | 无论子句写在哪里，屏幕都在显示任何内容之前清除一次（HRLHLHPDF505） |
| 项或组项的 `CONTROL` 数据项中有 `NO` 加上某子句的另一种形式：`NO BLANK LINE` 与 `BLANK SCREEN`、`NO LOWLIGHT` 与 `HIGHLIGHT`、`NO LOWER` 与 `UPPER`、`NO ERASE EOL` 与 `ERASE EOS`，以及各自相反的情形 | 子句被取消 | 子句保留：`NO` 只取消它指明的那种形式（HRLHLHPDF509） |
| `CONTROL` 的数据项中有 `BLANK SCREEN` | 组中的每一项都清除屏幕，只剩下最后一项 | 在显示所有项之前清除一次 |
| `PROMPT CHARACTER '*'`，而项上有不带字符的 `PROMPT` | `*` | 默认的提示字符，这里是空格 |
| `BELL`、`ERASE`、`BLANK LINE` | 对该组执行一次 | 运行之前拒绝（`USC051`） |
| `SIGN … SEPARATE` | 被忽略 | 运行之前拒绝（`USC052`） |

无论写在项上还是组项上，光标位于字段中时 `BLANK WHEN ZERO` 不起作用：此时 `ACCEPT` 显示其中的零（HRLHLHPDF506）。早期 Cobaltite 显示空格。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GROUPED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 STOCK PIC 99 VALUE 0.
       01 KIND-OF PIC XX VALUE "kg".
       SCREEN SECTION.
       01 STOCK-FORM BLANK SCREEN JUSTIFIED BLANK WHEN ZERO.
          05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF.
          05 F-STOCK LINE 2 COLUMN 1 PIC 99 FROM STOCK.
          05 LINE 3 COLUMN 1 VALUE "end".
       PROCEDURE DIVISION.
           DISPLAY STOCK-FORM
           MOVE 7 TO STOCK
           DISPLAY F-STOCK
           STOP RUN.
```

第一条 `DISPLAY` 显示 `   kg` 和 `end`，库存处没有内容。第二条清除屏幕，所以最后剩下以下内容（[输入描述](input/README.md#按键)中为 `keys = []`）：

```text
--- screen at the end, cursor at 2,3 ---

07
---
```

如果只想在显示整个画面时清除屏幕，请把 `BLANK SCREEN` 写成单独的条目，Micro Focus 的示例就是这样写的：

```cobol
       01 STOCK-FORM.
          05 BLANK SCREEN.
          05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF.
```

**组项上的 `BELL`、`ERASE`、`BLANK LINE` 和 `SIGN` 默认被拒绝。** 它们各自的页面只允许用于基本项，而屏幕条目的页面把组项的每个子句都传给下面的项（[证据](../../evidence/micro-focus.md#mf-screen-group-clauses)）。写 `01 STOCK-FORM ERASE EOS.` 时，消息的开头是：

```text
not supported: ERASE EOS at the screen group STOCK-FORM, as it is allowed only with elementary items (HRLHLHPDF50A): write it at the first elementary item in the group, with its LINE and COLUMN (USC051
```

- 请把 `BELL`、`ERASE` 或 `BLANK LINE` 写在第一个基本项上，而不是组中的组项上：`05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF ERASE EOS.` 此时 `ERASE` 和 `BLANK LINE` 从该项的位置开始。如果组项原来有别的 `LINE` 或 `COLUMN`，或者没有，以前清除的范围会有所不同。
- 请在每个带 `S` 的基本项上写 `SIGN LEADING SEPARATE` 或 `SIGN TRAILING SEPARATE`。没有 `SEPARATE` 的 `SIGN` 在那里也不支持。
- `--unspecified USC051=unguaranteed` 在显示组项本身时执行一次该子句，并给出警告。`--unspecified USC052=unguaranteed` 忽略 `SIGN`。
- 对其他方言的源代码使用 Micro Focus 的规则时，例如 `--dialect ACU --rules MF`，只有 `CONTROL` 中 `NO` 的那一行适用。除此之外，这样的程序显示的内容与以前相同。

## 另一个运行打开着的相对文件或索引文件

**一个运行正在写的相对文件或索引文件，其他运行都不能打开；一个运行正在读的文件，其他运行只能以 `INPUT` 打开。** 早期 Cobaltite 让双方都以状态 00 打开，最后关闭文件的运行会抵消另一个运行写入的内容。这适用于 GnuCOBOL、IBM 大型机的各方言和 ISO 1985，`run`、编译后的程序和 Java 都是如此，彼此同时运行时也一样。它们的顺序文件仍像以前一样打开。Micro Focus 有[自己的规则](input/README.md#另一个运行打开着的文件micro-focus)。

| 方言 | 失败的 `OPEN` | 依据 |
| --- | --- | --- |
| GnuCOBOL | 61 | cobc 3.2 对相对文件给出此状态。使用 Berkeley DB 的索引文件在那里双方都能打开，并丢失一项修改；这里同样是 61 |
| IBM | 93 | 除 QSAM 以外的所有文件："Resource unavailable"（Enterprise COBOL 6.5 Language Reference，第 312 页）。一个运行写，或几个运行读，与 `SHAREOPTIONS(1)` 相同（SC23-6855-02，第 199 页） |
| ISO 1985 | 没有状态：运行以退出码 3 停止 | 标准把编号留给实现者（VIII-5、IX-6），这里没有定义 |

失败的 `OPEN` 不作任何改动，`OPEN OUTPUT` 也不清空文件。程序可以检查状态：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUSY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK ASSIGN TO "stock.dat"
               ORGANIZATION IS RELATIVE
               ACCESS MODE IS DYNAMIC
               RELATIVE KEY IS STOCK-NUMBER
               FILE STATUS IS FILE-STATE.
       DATA DIVISION.
       FILE SECTION.
       FD STOCK.
       01 STOCK-RECORD PIC X(6).
       WORKING-STORAGE SECTION.
       01 FILE-STATE PIC XX.
       01 STOCK-NUMBER PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           OPEN I-O STOCK.
           IF FILE-STATE = "61" OR "93"
               DISPLAY "STOCK is in use, start this program again later"
               STOP RUN
           END-IF.
           READ STOCK.
           DISPLAY FILE-STATE " " STOCK-RECORD.
           CLOSE STOCK.
           STOP RUN.
```

使用 `--dialect GC` 或 `IBM` 时，如果另一个运行打开着该文件，显示如下内容，否则显示记录：

```text
STOCK is in use, start this program again later
```

使用 `--dialect ISO:1985` 时，无论程序有没有 `FILE STATUS` 或 `USE` 过程，运行都以下面的消息停止：

`not supported: OPEN I-O of the file STOCK (stock.dat), which another run has open: X3.23-1985 leaves the status for that to the implementor (9x, VIII-5, IX-6), and there is none here; the file was not opened. Start this run again when the other one has closed it`

- **没有 `FILE STATUS` 和 `USE` 过程时**，运行以退出码 3 停止，消息为 `opening STOCK (stock.dat) failed with the status 61` 或 `93`。请加上 `FILE STATUS`，或依次启动各个运行。
- **只读取的程序**，例如清单或报表，在另一个运行写文件时也不能打开它。请在另一个运行关闭文件之后再启动，或使用副本。
- **`SORT` 的 `USING` 或 `GIVING`** 使用这样的文件时：GnuCOBOL 的 `SORT-RETURN` 为 16，不进行排序；ISO 1985 的运行停止。IBM 的运行也停止，消息为 `opening STOCK (stock.dat) failed with the status 93`；如果该文件有 `USE` 过程，则先执行它，它把 16 放入 `SORT-RETURN` 时程序继续运行。
- **用两个 `SELECT` 同时读和写该文件的运行**，在写入的一方关闭之前不让其他运行打开它。之后只有读取的一方打开着时，其他运行也可以读取。
- **GnuCOBOL 中有关共享的子句不起作用**，与 cobc 3.2 相同：`LOCK MODE`、`SHARING` 和 `WITH LOCK`。IBM 的 `SHAREOPTIONS` 2 至 4 和 `DISP` 不在程序中，无法指定。
- **运行不能在文件夹中创建文件时**，运行像以前一样继续，写文件的运行给出警告 `other runs are not kept from the file`。请让运行有权在该文件夹中创建文件：锁是数据旁边的空文件 `stock.dat.cobaltite-lock`。
- **被强制结束的运行**不会妨碍其他运行：系统会释放它的锁。
- **在 Windows 上没有试过。** 系统可能在运行结束后短时间内仍保留它的锁；要写文件的 `OPEN` 在失败之前会重试 0.2 秒。

## 调用方是其他方言程序时的文件

**Micro Focus 程序打开同一运行中另一个程序打开着的相对文件或索引文件时，无论那个程序是哪种方言，状态都是 9/065，除非双方都是 `INPUT`。** `OPEN` 的表适用于每个文件连接符（HRLHLHPDFA07）。以前使用 `run` 和编译后的程序时，`OPEN` 的状态为 00，而对索引文件的两项修改会丢失一项。请在 `CALL` 之前 `CLOSE` 该文件。

- 对这样的文件，Micro Focus 程序的 `CBL_COPY_FILE`、`CBL_OPEN_FILE` 和 `DELETE FILE` 会停止运行（`UCA060`、`UCA056`、`UFI069`），与 Micro Focus 的文件相同。请先 `CLOSE`。
- COBOL 3.2、Object COBOL 4.1 和级别 10 及以下不检查自己运行单元中的文件。这些版本的程序在 `OPEN` 处以 `UFI024` 停止，除非双方都是 `INPUT`；以前状态为 00。请在 `CALL` 之前 `CLOSE` 该文件，或用 `--unspecified UFI024=unguaranteed` 接受双方同时打开：这时索引文件的内容由最后的 `CLOSE` 决定。
- 反过来，GnuCOBOL、IBM 或 ISO 1985 程序打开 Micro Focus 程序在该运行中没有关闭的文件时，状态与以前一样为 00。如果那个程序共享该文件（例如使用 `LOCK MODE IS AUTOMATIC`）并修改了记录，`OPEN` 会被拒绝，消息含 `has changes of Micro Focus programs which are not in the data file yet`，这也与以前一样：请先在 Micro Focus 程序中 `CLOSE` 该文件。

## 一个索引文件的两个 SELECT

**使用 IBM 和 ISO 1985 时，一个运行中打开同一索引文件的两个文件共用它的记录。** 各自立即看到对方写入的内容，无论按什么次序关闭，都不会丢失修改。两者在同一个程序中，还是在互相调用的程序中，都一样。相对文件以前就是如此。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWICE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "twice.dat" ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC RECORD KEY IS F-KEY
               FILE STATUS IS S.
           SELECT G ASSIGN TO "twice.dat" ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC RECORD KEY IS G-KEY
               FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 F-RECORD.
          02 F-KEY PIC X.
          02 F-TEXT PIC X(4).
       FD G.
       01 G-RECORD.
          02 G-KEY PIC X.
          02 G-TEXT PIC X(4).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "1 old" TO F-RECORD. WRITE F-RECORD.
           MOVE "2 old" TO F-RECORD. WRITE F-RECORD.
           CLOSE F.
           OPEN I-O F.
           OPEN I-O G.
           MOVE "1 new" TO F-RECORD. REWRITE F-RECORD.
           MOVE "2 new" TO G-RECORD. REWRITE G-RECORD.
           CLOSE F.
           CLOSE G.
           OPEN INPUT F.
           READ F NEXT RECORD. DISPLAY F-RECORD.
           READ F NEXT RECORD. DISPLAY F-RECORD.
           CLOSE F.
           STOP RUN.
```

使用 `--dialect IBM` 或 `ISO:1985` 时，显示两项修改。早期 Cobaltite 显示 `1 old`：

```text
1 new
2 new
```

一个数据集使用一套控制块结构是 VSAM 的默认方式（SC23-6855-02，第 194 页），`REWRITE` 替换文件中的记录（X3.23-1985，IX-33）。

| 程序中 | 早期 Cobaltite | 现在 |
| --- | --- | --- |
| 双方都写入同一个键的记录 | 双方都是 00 | 第二个为 22 |
| 两者对文件的描述有不同的备用键或记录长度，且其中一个可以写 | 双方都是 00 | 第二个的 `OPEN` 为 39（Enterprise COBOL 6.5 Programming Guide，第 207 页；X3.23-1985，IX-11、XVII-75） |
| 同上，但双方都以 `INPUT` 打开，或其中一个已关闭 | 00 | 00 |
| 同上，但一个以 `INPUT` 打开，另一个 `OPEN OUTPUT`：转换文件的程序 | 00 | 00：读取方保留它原有的记录 |
| 一方 `OPEN OUTPUT`，而另一方以 `I-O`、`OUTPUT` 或 `EXTEND` 打开着 | 另一方的 `CLOSE` 把旧记录写回 | 文件对双方都清空 |
| 一方 `OPEN OUTPUT`，而另一方以 `INPUT` 打开着 | 读取方保留它原有的记录 | 相同：程序可以用一个 `SELECT` 读文件，用另一个重新写入 |
| 对另一方在 `READ` 之后删除的记录进行顺序存取的 `REWRITE` 或 `DELETE` | 00，修改丢失 | 运行停止（[`UFI028`](input/README.md#被本运行的另一个文件删除的记录)） |

- **备用键的次序和 `WITH DUPLICATES` 可以不同**：这不算不同的描述。每个 `WRITE` 依照它所用的 `SELECT`。
- **同一文件的两个名称算作一个文件**，符号链接和硬链接都是如此。有些网络驱动器不说明一个名称指向哪个文件：在那里两个硬链接各有自己的记录，最后的 `CLOSE` 生效。在 Windows 上，`CLOSE` 修改过的文件之后也是如此：`CLOSE` 为该名称建立新文件，另一个硬链接保留旧记录。请在两者中使用同一个名称。
- **39 总是给第二个 `OPEN`，即使错的是第一个。** 数据文件不说明自己的键。键不同的 `SELECT` 单独打开时像以前一样得到 00，此时正确的那个得到 39。请在两者中写相同的键和相同的记录长度。
- **GnuCOBOL 保持不变**，与使用 Berkeley DB 的 cobc 3.2 相同：各自使用 `OPEN` 时的文件内容，最后的 `CLOSE` 生效。请在第二个写入之前 `CLOSE` 第一个。

## Java 的类名

**如果程序的类会遮住翻译所用的 Java 类，类名后面就加一个数字。** COBOL 名称不变：`CALL` 和消息仍用它。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LOCAL-DATE.
       PROCEDURE DIVISION.
           DISPLAY 'today'
           GOBACK.
```

翻译后启动带数字的类：

```sh
cobaltite java --dialect GC --classes -o out LOCAL-DATE.cbl
java -cp out LocalDate2
```

显示：

```text
today
```
