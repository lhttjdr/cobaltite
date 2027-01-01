# PERFORM、NOT 或 SET TO TRUE 的结果出乎意料时（Micro Focus）

本文是英文版 [`docs/using/control-flow.md`](../../using/control-flow.md) 的翻译，以英文版为准。

由于 Micro Focus 关于 `PERFORM`、类条件、缩写条件或 `SET` 的规则，程序的运行与预期不同或中途停止时，应该修改什么。

相关：[规则及其页面](../dialects/compatibility/README.md#micro-focus-的-perform缩写条件和-set-to-true) · [CALL 被拒绝时](calls.md) · [文档目录](../README.md#文档目录)

**使用 `--dialect MF` 时，Cobaltite 在 `run`、编译的程序和 Java 中都遵循 Micro Focus 的页面。** 其他方言有其他规则，所以请选择程序当初面向的编译器的方言。`--dialect GC` 也使被离开的 `PERFORM` 保持活动，与 cobc 3.2 相同；只是在自身之内再次执行的 `PERFORM … TIMES` 共用一个计数。`--dialect ISO:1985` 与 `GC` 相同，因为标准没有定义这一点。使用 `--rules GC,GC+IBM` 和 `GC,GC+MVS` 时，与 cobc 3.2 的 `-std=ibm` 和 `-std=mvs` 相同，[到达任何一个活动范围的末尾都会返回](#使用-cobc--stdibm-和--stdmvs-的规则时)，外层 `PERFORM` 的也是。

## 哪些程序受影响

| 程序中有 | 结果 |
| --- | --- |
| `not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). …`，或 `ALTER in a method, as …` | [用 `LOCAL-STORAGE` 中的数据项写 `GO TO … DEPENDING ON`，或用 `IF`](#ibm-拒绝的-alter) |
| 用 `GO TO` 离开 `PERFORM` 的范围 | [该 `PERFORM` 保持活动](#用-go-to-离开-perform) |
| 执行自身的过程 | 可以运行，每个 `PERFORM` 回到自己的位置 |
| 缩写条件中 `>=`、`<=`、`<>`、`EXCEEDS`、`EQUALS` 或 `UNEQUAL` 之前的 `NOT` | [`NOT` 只对一个关系有效](#缩写条件中的-not)，`--dialect IBM` 也是如此 |
| 对 `JUSTIFIED` 项或编辑项使用 `SET … TO TRUE` | [字面量按 `VALUE` 的方式放置](#set-to-true)，`--dialect IBM` 和 `RM` 也是如此 |
| 字母项的 `NUMERIC`，或数字项使用 `CLASS` 子句中的名称 | 运行之前拒绝：[应该改写成什么](#从消息到办法) |
| `COMP`、`COMP-5` 或 `COMP-X` 项的 `NUMERIC` | 可以运行，值超出 `PICTURE` 的范围时在该处停止 |

## 早期构建与现在的结果

以下程序在 Cobaltite 的早期构建中可以运行，现在得到另一个结果、中途停止，或者终于可以运行。编译的程序和 Java 也是如此。

| 程序 | `--dialect` | 早期 | 现在 |
| --- | --- | --- | --- |
| 执行自身三层、之后显示 `B` 的段落 | MF, GC, ISO:1985 | `B` 两次 | `B` 三次 |
| 用 `GO TO` 离开后又再次执行的 `PERFORM`；以后控制通过 `GO TO` 或顺序执行到达它的末尾 | MF, GC, ISO:1985 | 继续到下一个段落 | 回到被离开的那个 `PERFORM` 之后 |
| `O` 执行 `P`，`P` 用 `GO TO O` 离开，而 `O` 第二次到达自己的末尾（[示例](#go-to-循环中的-perform)） | MF, GC, ISO:1985 | 回到 `PERFORM O` 之后 | 继续到 `O` 后面的段落 |
| 一次运行中用 `GO TO` 离开 `PERFORM` 达 10,000,000 次，例如对大文件的记录循环 | MF, GC, ISO:1985 | 运行到结束；在 Java 中，几千次之后因栈溢出而结束 | 以错误 154 的文字停止；在 Java 中更早停止，即 512 MB 的栈用满时 |
| `PERFORM P 3 TIMES`，其中 `P` 调用一个所含程序，该程序需要 `GLOBAL` 声明过程，而声明过程又执行同一个 `PERFORM`；在 `run` 和编译的程序中 | 全部 | 第一轮之后就结束 | 执行三次 |
| 带 `LOCAL-STORAGE SECTION` 的程序调用自身，并用 `ALTER J TO PROCEED TO P2` 修改 GO TO | MF | 一次调用的修改会被其他调用看到 | 每次调用从原样的 GO TO 开始，内层调用返回后仍有自己的修改 |
| 同上，在独立段（50 及以上）中 | MF | 内层调用之后修改丢失 | 修改仍在 |
| 方法中的 `ALTER`，两次 `INVOKE`，在 `run` 和编译后的程序中 | MF | 修改保留到下一次 `INVOKE` | 每次 `INVOKE` 都从原样的 GO TO 开始。把状态保存在对象的数据项中 |
| 带 `RECURSIVE` 的程序或方法中的 `ALTER` | IBM | 可以运行 | 运行前拒绝：`not supported: ALTER in R, which is RECURSIVE, …`；[怎么办](#ibm-拒绝的-alter) |
| 无休止地调用自己的 `RECURSIVE` 程序、有 `LOCAL-STORAGE SECTION` 的程序或方法 | 全部 | 内存或栈用尽时崩溃 | 停止，消息中有程序名 |
| `IF A = 9 OR NOT >= 5 OR 3`，其中 `A` 是 5 | MF, IBM | 假 | 真 |
| `IF A NOT >= 5 OR 3`，其中 `A` 是 5 | MF, IBM | 假 | 真 |
| `IF A = 9 OR NOT EXCEEDS 4 OR 3`，其中 `A` 是 5；还有 `NOT EQUALS 5 OR 5`、`NOT UNEQUAL TO 7 OR 3`、`NOT <> 7 OR 3` | MF, IBM | 假 | 真 |
| `SET XA TO TRUE`，其中 `X` 是 `PIC X(3) JUSTIFIED`，`XA` 是 `VALUE "A"` | MF, IBM, RM | `[  A]` | `[A  ]` |
| `SET E7 TO TRUE`，其中 `E` 是 `PIC ZZ9`，`E7` 是 `VALUE "7"` | MF, IBM, RM | `[  7]` | `[7  ]` |
| `SET EZ TO TRUE`，其中 `E` 是 `PIC ZZ9`，`EZ` 是 `VALUE ZERO` | MF, IBM, RM | `[  0]`，`IF EZ` 为假 | `[000]`，`IF EZ` 为真 |
| `SET EF TO FALSE`，其中 `E` 是 `PIC ZZ9`，`EF` 是 `VALUE 5 FALSE ZERO` | MF, IBM, RM, GC | 拒绝 | `[000]`；GC 为 `[  0]` |
| `SET E0 TO TRUE`，其中 `E` 是 `PIC ZZ9 BLANK WHEN ZERO`，`E0` 是 `VALUE 0` | MF | 空格 | 运行之前拒绝（`UDT061`） |
| `IF G ALPHABETIC`，其中组 `G` 的长度为 0 | MF | 真 | 在该处停止（`UDT060`） |
| 两个语句之间的 `$SET OLDNEXTSENTENCE` | MF | 拒绝 | 其后的 `NEXT SENTENCE` 与 `CONTINUE` 作用相同 |
| 程序之前的 `OLDNEXTSENTENCE`，在 Java 中，也包括 `SEARCH` 的 `WHEN` 中的 `NEXT SENTENCE` | MF | 转到下一个句子 | 与 `CONTINUE` 作用相同，和 `run` 及编译的程序一样 |
| `ADD 1 TO A`，其中 `A` 是 `PIC 9(3) BLANK WHEN ZERO`，因此是数字编辑项（HRLHLHPDF404） | 全部 | `run` 拒绝，`cobaltite check` 不报告 | `check` 报告 `A is numeric-edited, so it cannot be used in arithmetic` |
| `IF N NUMERIC`，其中 `N` 是字母项 `PIC A(2)` | MF | 检查字符 | 运行之前拒绝（HRLHLHPDF60H） |
| `IF N IS HEX`，其中 `HEX` 是 `CLASS` 子句中的名称，`N` 是 `PIC 9(2)` | MF | 检查字符 | 运行之前拒绝（HRLHLHPDF60H） |
| `IF B NUMERIC`，其中 `B` 是 `COMP`、`COMP-5` 或 `COMP-X` | MF | 拒绝 | 真；如果值超出 `PICTURE` 的范围，在该处停止（`UDT068`） |
| `WHEN NUMERIC`、`WHEN NOT ALPHABETIC`、`WHEN IS HEX` | MF | 拒绝 | 检查 `EVALUATE` 的主体 |
| `WHEN KANJI` 或 `WHEN DBCS`，其中该词是某个项的名称 | MF, IBM | 与该项比较 | 运行前拒绝：Micro Focus（HRLHLHARES01U005）和 IBM（Enterprise COBOL 6.4 Language Reference，第 765、769 页）保留这些词。请给该项改名 |
| `WHEN JAPANESE`，其中该词是某个项的名称 | MF | 与该项比较 | 运行前拒绝：Micro Focus 保留该词（HRLHLHARES01U005）。请给该项改名 |
| `SET YES TO FALSE`，其中 `YES` 是 `VALUE "Y" FALSE "N"` | MF, IBM, RM | 拒绝 | `N` |
| 在 Java 中：其后还有本节其他内容的 `EXIT SECTION`、不带名称的 `GO TO`、`"MF"` 以外的 `PERFORM-TYPE` | MF | 拒绝 | 与 `run` 相同 |
| 在 Java 中：节的最后一个段落里的 `EXIT SECTION`，由 `PERFORM` 该段落，或由以该段落结束的 `PERFORM … THRU` 执行时 | 全部 | 返回到该 `PERFORM` | 与 `run` 一样，从该节之后继续执行：只有 `PERFORM` 整个节时才在那里返回 |

第一、第二、第四和第五行也适用于 `--rules GC,GC+IBM` 和 `GC,GC+MVS`。下面这一行只适用于这两者：

| 程序 | 早期 | 现在 |
| --- | --- | --- |
| 用 `GO TO` 离开了内层 `PERFORM`，或者内层的范围延伸得更远，而控制到达外层 `PERFORM` 的末尾（[示例](#使用-cobc--stdibm-和--stdmvs-的规则时)） | 继续到下一个段落 | 回到外层 `PERFORM` 之后 |

对于 `ADD` 那一行，请在数字项中计算，再传送结果：`ADD 1 TO N` `MOVE N TO A`。要得到第一个 `SET` 的早期结果，请写 `MOVE "A" TO X`。对于 `NOT`，请写出完整的条件。对于被离开的 `PERFORM`，请[让其范围正常结束](#用-go-to-离开-perform)；这样长时间的运行也不会遇到错误 154。

## 从消息到办法

| 消息中有 | 办法 |
| --- | --- |
| `PERFORM nested too deeply: 10000000 of them have not come back; …`，在 Java 中为 `PERFORM or CALL nested too deeply: …` | 让范围[正常结束](#用-go-to-离开-perform)，不要用 `GO TO` 离开 |
| `… is called again before it came back, and there is no room for one more call: …` | 程序无休止地调用自己，或调用得很深：请检查结束递归的条件。另见[调用可以嵌套多深](#调用可以嵌套多深) |
| `not supported: SET of a condition-name of …, which has BLANK WHEN ZERO, with the numeric literal 0 (UDT061 …` | [改用 `MOVE`，或设置该点](#set-to-true) |
| `not supported: a class condition for …, a group which has the length 0 (UDT060 …` | 先测试该组不为空：`IF N > 0 AND G ALPHABETIC`，其中 `N` 是 `DEPENDING ON` 后面的项。没有设置可用，因为 Micro Focus 的两个页面互相矛盾 |
| `N cannot have this class condition`，对字母项使用 `NUMERIC` 时 | 把同样的字符作为字母数字项检查：`IF N(1:2) NUMERIC`，写出 `N` 的长度 |
| `N cannot have this class condition`，对数字项使用类名时 | `NUMERIC` 检查数字。对其他类，请检查重定义 `N` 的字母数字项 |
| `not supported: … tested for the class NUMERIC, with a value which its PICTURE cannot have (UDT068 …` | 改为把数值与界限比较，即 `IF B > 9999`，或用 `--unspecified UDT068=unguaranteed` 把它当作数字 |
| `not supported: a class condition for the function which is the subject of this WHEN` | 把函数的值传送到一个项，在 `EVALUATE` 之后写该项 |
| `YES has no FALSE phrase in its VALUE clause, and cannot be set to FALSE` | 加上该短语 `88 YES VALUE "Y" FALSE "N".`，或改用 `MOVE` |
| `not supported in Java: a PERFORM which comes back after the one it was executed in, with PERFORM-TYPE other than "MF"` | 用 `cobaltite run` 或 `compile` 运行该程序，或不要用 `GO TO` 离开 `PERFORM` |
| `not supported in Java yet: PERFORM-TYPE other than "MF" in a program with …` | 用 `cobaltite run` 或 `compile` 运行：有 `DECLARATIVES`、`ENTRY` 或带参数的节时，Java 只有 `PERFORM-TYPE"MF"` |

## 用 GO TO 离开 PERFORM

只有最后执行且尚未返回的 `PERFORM`，其范围的末尾才被识别。因此下面用 `GO TO` 离开 `CHECK-N` 之后，`STEP-1-EXIT` 的末尾不被识别：控制继续进入 `CHECK-N`，程序显示 `OK`、`CHECKED` 和 `BACK`。

```cobol
       PROGRAM-ID. STEPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM STEP-1 THRU STEP-1-EXIT
           DISPLAY 'BACK'
           STOP RUN.
       STEP-1.
           PERFORM CHECK-N
           DISPLAY 'CHECKED'.
       STEP-1-EXIT.
           EXIT.
       CHECK-N.
           ADD 1 TO N
           IF N = 1 GO TO STEP-1-EXIT.
           DISPLAY 'OK'.
```

请让每个范围自己结束，然后再测试它的结果。下面的程序只显示 `BACK`：

```cobol
       PROGRAM-ID. STEPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM STEP-1 THRU STEP-1-EXIT
           DISPLAY 'BACK'
           STOP RUN.
       STEP-1.
           PERFORM CHECK-N THRU CHECK-N-EXIT
           IF N = 1 GO TO STEP-1-EXIT.
           DISPLAY 'CHECKED'.
       STEP-1-EXIT.
           EXIT.
       CHECK-N.
           ADD 1 TO N
           IF N = 1 GO TO CHECK-N-EXIT.
           DISPLAY 'OK'.
       CHECK-N-EXIT.
           EXIT.
```

### GO TO 循环中的 PERFORM

这里第一次用 `GO TO O` 离开 `P`。第二个 `PERFORM P` 会返回，但 `O` 结束时第一个仍然活动，所以 `O` 的末尾不被识别：程序显示 `O` 和 `N`，从不显示 `BACK`。

```cobol
       PROGRAM-ID. AGAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM O
           DISPLAY 'BACK'
           STOP RUN.
       O.
           ADD 1 TO I
           PERFORM P
           DISPLAY 'O'.
       N.
           DISPLAY 'N'
           STOP RUN.
       P.
           IF I = 1 GO TO O.
```

请不用 `GO TO` 来写循环。下面的程序显示 `O` 和 `BACK`：

```cobol
       PROGRAM-ID. AGAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LINE.
           PERFORM O
           DISPLAY 'BACK'
           STOP RUN.
       O.
           PERFORM WITH TEST AFTER UNTIL I > 1
               ADD 1 TO I
               PERFORM P
           END-PERFORM
           DISPLAY 'O'.
       N.
           DISPLAY 'N'
           STOP RUN.
       P.
           CONTINUE.
```

### 使用 cobc -std=ibm 和 -std=mvs 的规则时

使用 `--rules GC,GC+IBM` 和 `GC,GC+MVS` 时，每个活动 `PERFORM` 的范围末尾都会被识别：控制回到在那里结束的最后一个 `PERFORM` 之后，在它之后执行的 `PERFORM` 随之结束。因此上面第一个示例只显示 `BACK`，带 `GO TO O` 的示例显示 `O` 和 `BACK`。节的末尾与其最后一个段落的末尾是两个位置。

- 如果 `SORT` 的过程到达外层 `PERFORM` 的末尾，该语句随之结束。再次执行同一个 `SORT` 时，以 `… is sorted again before that came to its end` 停止。
- 为所含程序执行的 `GLOBAL` 声明过程有自己的 `PERFORM`。调用该程序时已经活动的 `PERFORM` 不会在声明过程中返回。
- `EXIT SECTION` 转到节的末尾，而不是其最后一个段落的末尾：执行该段落的 `PERFORM` 不会在那里返回。
- 从 `DECLARATIVES` 转出的 `GO TO`、`RECURSIVE` 和 `XML PARSE` 与使用 `--dialect GC` 时一样，在程序运行之前就被拒绝。

## 调用可以嵌套多深

**调用次数没有固定上限：尚未返回的调用使空间不够再调用一次时，运行结束。** Micro Focus 只把操作系统的栈空间列为限制（Server Express 2.0 的 prlimi，4.1.2）。

| 方式 | 限制 | 如何增加 |
| --- | --- | --- |
| `cobaltite run` | 所有尚未返回的调用共 1 GiB。有 `LOCAL-STORAGE SECTION` 的程序再次被调用时，每次占用其 `LOCAL-STORAGE`、索引和语句保存的内容的大小 | 没有设置 |
| 编译后的程序 | 栈，最多用 1 GiB | 在 Linux 和 macOS 上用 `ulimit -s`，最多到 1 GiB；更大的值或 `unlimited` 不会更多 |
| 编译后的程序 | 同一个程序尚未返回的调用共 1 GiB 的 `LOCAL-STORAGE`、索引和语句保存的内容 | 没有设置 |
| Java | 512 MB 的栈 | 没有设置 |
| Java | 堆，其中有每次调用的 `LOCAL-STORAGE` | `java -Xmx…` |

没有设置时，请减小 `LOCAL-STORAGE`，或用循环代替调用。

## 缩写条件中的 NOT

`NOT` 只在 `GREATER`、`>`、`LESS`、`<`、`EQUAL` 和 `=` 之前是运算符的一部分。如果想要别的含义，请写出完整的条件。

| 写法 | 含义 |
| --- | --- |
| `A = 9 OR NOT >= 5 OR 3` | `A = 9 OR NOT (A >= 5) OR A >= 3` |
| `A NOT >= 5 OR 3` | `NOT (A >= 5) OR A >= 3` |
| `A = 9 OR NOT EXCEEDS 4 OR 3` | `A = 9 OR NOT (A > 4) OR A > 3` |
| `A = 9 OR NOT > 5 OR 3` | `A = 9 OR NOT (A > 5) OR NOT (A > 3)` |

## SET TO TRUE

条件名的字面量按 `VALUE` 子句的方式放置：在 `JUSTIFIED` 项中从左边开始，在编辑项中不编辑。数字字面量会被编辑，单词 `ZERO` 不会：它在 `PIC ZZ9` 中得到 `000`。`SET … TO FALSE` 以同样的方式放置 `FALSE` 之后的字面量。如果要让值右对齐或经过编辑，请改用 `MOVE`。

对带 `BLANK WHEN ZERO` 的项使用数字字面量 0，默认拒绝，因为页面没有说明该项得到的是零还是空格（[UDT061](../unspecified-behaviour.md#已登记的点)）。

- 最好的办法：对该项 `MOVE 0 TO`，结果是空格。
- 不改源程序而得到空格，会有警告，并且不保证 Micro Focus 的行为相同：

```sh
cobaltite run --dialect MF --unspecified UDT061=unguaranteed PROG.cbl
```

在项目中写在 `cobaltite.toml` 里：

```toml
[unspecified]
rules = { UDT061 = "unguaranteed" }
```

## IBM 拒绝的 ALTER

**IBM 在带 `RECURSIVE` 的程序和方法中拒绝 `ALTER`。** 其手册说：“Do not use the ALTER statement in programs that have the RECURSIVE attribute, in methods, or in programs compiled with the THREAD option”（Enterprise COBOL 6.4 Language Reference，第 317 页）。Cobaltite 在运行前拒绝，`run`、编译后的程序、Java 和 `check --for` 都是如此：

```
not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF
```

修改前的程序（CTL-411），会被拒绝：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. R IS RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           PERFORM J THRU PX
           ALTER J TO PROCEED TO P2
           GOBACK.
       J.
           GO TO P1.
       P1.
           DISPLAY "P1" GO TO PX.
       P2.
           DISPLAY "P2".
       PX.
           EXIT.
       END PROGRAM R.
```

修改后用 `GO TO P1 P2 P3 DEPENDING ON W`，并在 `LOCAL-STORAGE` 中写 `01 W PIC 9 VALUE 1.`（用 `MOVE 2 TO W` 代替 `ALTER`）：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. R.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 W PIC 9 VALUE 1.
       PROCEDURE DIVISION.
           ADD 1 TO D
           MOVE D TO W
           GO TO P1 P2 P3 DEPENDING ON W
           GOBACK.
       P1.
           DISPLAY "P1" GOBACK.
       P2.
           DISPLAY "P2" GOBACK.
       P3.
           DISPLAY "P3" GOBACK.
       END PROGRAM R.
```

它以状态 0 运行并显示 `P1`。
