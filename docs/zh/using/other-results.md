# 与早期 Cobaltite 不同的结果

本文是英文版 [`docs/using/other-results.md`](../../using/other-results.md) 的翻译，以英文版为准。

哪些程序计算、写出或显示的内容与早期 Cobaltite 不同，以及应该怎么做。

相关：[文件中的语义规则](../execution/semantic-rules.md) · [翻译为 Java](../translation/java.md) · [文档目录](../README.md#文档目录)

| 受影响的程序 | 早期 Cobaltite | 现在 | 怎么做 |
| --- | --- | --- | --- |
| IBM 大型机方言：[中间结果超过 30 位](#中间结果超过-30-位)，`ARITH(EXTEND)` 时超过 31 位 | 执行 `ON SIZE ERROR`，或运行停止；Java 按全部位数计算 | 丢掉最前面的位，给出警告，运行继续 | 改变运算的顺序 |
| GnuCOBOL：文件没有为此打开时，[`WRITE` 或 `REWRITE` 过短的记录，或 `REWRITE` 过长的记录](#过短或过长的记录) | 状态 44 | `WRITE` 为 48，`REWRITE` 为 49，没有先 `READ` 的 `REWRITE` 为 43 | 也要检查这些状态 |
| 其他所有方言：同样的情况，以及 `WRITE` 过长的记录 | 状态 44 | 运行在该处以 `UFI056` 停止 | 先打开文件，或用 `--unspecified UFI056=unguaranteed` 接受 GnuCOBOL 的状态 |
| Java：文件已打开，`OCCURS DEPENDING ON` 使 `WRITE` 或 `REWRITE` 的记录过短 | 写出记录，状态 00 | 不写出，状态 44，与 `run` 相同；[Micro Focus 和 IBM 会停止运行](occurs-count.md) | 重新翻译，并重新生成文件 |
| Java：`DISPLAY … UPON ENVIRONMENT-VALUE` 或 `ENVIRONMENT-NAME` 的 [`ON EXCEPTION` 和 `NOT ON EXCEPTION`](#environment-value-的异常) | Micro Focus：两者都不执行；GnuCOBOL：拒绝 | 执行，与 `run` 相同 | 重新翻译 |
| Java：[`PIC N` 项](#java-中的国家字符)与 `ZERO` 或 `SPACE` 的比较、类别条件、引用修改、`STRING`、`UNSTRING` 和 `INSPECT` | 把字节当作字符 | 每个国家字符是一个位置，与 `run` 相同 | 重新翻译 |
| Java，IBM 大型机方言和 Micro Focus 的 `ARITHMETIC"VSC2"` 除外：商的 `PICTURE` 中有 `P` 的 [`DIVIDE … REMAINDER`](#商中有-p-时的余数) | 余数不同 | 按商中实际保存的值求余数 | 重新翻译 |
| Java：Micro Focus 的 [`INIT-BY-TYPE` 下的索引名](#索引名的初始值) | 其他值 | 1 | 重新翻译 |
| Java：[`SYNCHRONIZED` 空出的字节](#synchronized-空出的字节) | X'00' 处是空格 | 与 `run` 相同 | 重新翻译 |
| Java：IBM 大型机方言，读入较短的记录后 [`MOVE` 到记录区的一部分](#记录区的其余部分) | 其余部分当作已有定义 | 使用其余部分时运行停止，与 `run` 相同 | 只读取记录中有的内容，或填满整个记录区 |
| Java：[类名会与翻译所用的 Java 类同名的程序](#java-的类名)，例如 `SHORT`、`INTEGER` 或 `LOCAL-DATE` | javac 拒绝这些类 | 类名带数字，如 `Short2` 或 `LocalDate2` | 启动带数字的类 |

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

**在 Java 中，余数按商的项中保存的值计算。** 商 176 在 `PIC 9(3)PP` 中是 100，1234 - 7 * 100 是 534。IBM 大型机方言没有变化：商在中间字段中，余数是 2（第 338 页）。Micro Focus 的 `$SET ARITHMETIC"VSC2"` 按大型机的方式计算，也没有变化。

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
