# 运行的状态被拒绝时（Micro Focus）

Cobaltite 拒绝 `STOP RUN` 或 `GOBACK` 的 `GIVING` 或 `RETURNING` 之后的数据项时，应该修改或设置什么。另外，[Micro Focus 的运行时错误以 255 结束](#a-run-time-error-ends-with-255)，不再是 3。

相关：[GIVING 之后可以写什么，附依据](../dialects/compatibility/execution.md) · [手册没有确定的行为](../unspecified-behaviour.md) · [文档目录](../README.md#文档目录)

**运行的状态需要一个 `COMP-5` 数据项，通常是 `PIC S9(9) COMP-5`；从 Visual COBOL 3.0 起，它的大小与 `RETURN-CODE` 相同。** 手册要求“the type and usage that is expected by the operating system”（HRLHLHPDFC06），没有说明其他数据项会让系统得到什么。

受影响的有：

- 任何程序中的 `STOP RUN GIVING`。
- 最先运行的程序中的 `GOBACK GIVING`，以及带 `EXITPROGRAM"GOBACK"` 时该程序中的 `EXIT PROGRAM GIVING`。
- 不受影响：被其他程序调用的程序中的 `GOBACK GIVING` 和 `EXIT PROGRAM GIVING`、整数、任何大小的 `RETURN-CODE`、没有 `GIVING` 的语句，以及 [`cobaltite test`](../execution/mfunit.md) 的测试用例返回的内容，因为它由测试运行器调用。
- 使用 `run` 和编译后的程序时，内容未知的数据项不能作为状态，例如在没有指示变量时取到 NULL 之后（[OpenESQL](input/openesql.md#null-without-an-indicator)、UNSAFE_NULL=YES 的 [Pro\*COBOL](input/sqlca.md#数字和文本结果有变化的程序)）：运行在返回它的地方结束，给出消息，状态为 3。

什么都不会运行：`run`、`compile` 和翻译成 Java 的程序都在第一条语句之前给出消息。运行永远不会执行到的 `GOBACK GIVING` 也一样，它也会使最先运行的程序停止。只有计算出来的长度（如 `X(1:N)`）在执行到该语句时才比较。

源文件根本不能运行时（`STOP RUN`，以及 `compile` 的所有情况），退出码是 1；只有作为最先运行的程序才被拒绝时，`run` 和 Java 的退出码是 3。

<a id="from-the-message-to-the-remedy"></a>
## 从消息到解决办法

| 消息中有 | 原因 | 怎么做 |
| --- | --- | --- |
| `… after GIVING as the status of the run, as it is not COMP-5`（`UCA041`） | 数据项是 `COMP`、`COMP-3`、`DISPLAY`、组、文本或数据项的一部分 | [使用 COMP-5 数据项或 RETURN-CODE](#the-item-is-not-comp-5)，或者[接受 `UCA041`](#accept-the-point) |
| `… as it is not an integer`（`UCA041`） | `COMP-5` 数据项的 `PICTURE` 中有小数位或 `P` | 使用整数，做法与第一行相同 |
| `… as it is not COMP-5 and cannot be moved to a number` | 数据项是指针或地址 | 给出一个数字 |
| `… and a program which called this one can only get … bytes`（`UCA041`） | 数据项不是 `COMP-5`，大小与状态相同，但与地址不同 | 做法与第一行相同。接受之后它可以作为状态，调用这个程序的程序仍然得不到它 |
| `… has to have the … bytes of the status of the run` | 数据项比状态长或短 | [修改 PICTURE 或指令](#the-item-has-another-size) |
| `… does not fit in the … bytes of the status of the run` | 整数太大 | 给出更小的整数 |
| `… has to have the … bytes of the system area` | 数据项比地址长或短，也不能作为状态 | [修改 PICTURE](#the-item-has-another-size) |

<a id="the-item-is-not-comp-5"></a>
## 数据项不是 COMP-5

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           GOBACK GIVING RC.
       END PROGRAM JOB.
```

```
not supported: RC after GIVING as the status of the run, as it is not COMP-5 (UCA041 …)
```

- **办法 1：** 把数据项描述为 `01 RC PIC S9(9) COMP-5 VALUE 4.`
- **办法 2：** 数据项保持不变，把数字放入 `RETURN-CODE`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           MOVE RC TO RETURN-CODE
           GOBACK.
       END PROGRAM JOB.
```

<a id="the-item-has-another-size"></a>
## 数据项的大小不同

**大小取决于版本（`--dialect MF:VC-2.3`）。** 只写 `MF` 就是最新版本。

| 版本 | 数据项的大小 |
| --- | --- |
| Visual COBOL 3.0 及以后 | `RETURN-CODE` 的大小，由指令 `RTNCODE-SIZE` 给出：2、4（`NOP64` 时的默认值）或 8 字节。IBM 的方言设置 2，`P64` 设置 8 |
| 3.0 之前、Server Express、Net Express | 4 字节，与 `RTNCODE-SIZE` 无关；地址为 8 字节时（`P64`）也可以是 8 字节 |

**在 64 位 UNIX 上，Micro Focus 默认的是 `P64`，所以那里的大小是 8 字节**（[证据](../../evidence/micro-focus.md#mf-p64-default)）。对这样的程序，请在[规则文件](copybooks.md#设置平台)中设置 `platform = "unix"`（[有什么变化](directives.md#指针和-return-code-的大小)）。在同一平台上，从级别 16 起和只写 `MF` 时，程序名默认采用 `CASE`（[程序名](program-names.md#the-default-on-unix)）。

```cobol
      $SET RTNCODE-SIZE"2"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP-5 VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           GOBACK GIVING RC.
       END PROGRAM JOB.
```

```
RC after GIVING has to have the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)
```

- **办法：** 2 字节用 `PIC S9(4) COMP-5`，4 字节用 `PIC S9(9) COMP-5`，8 字节用 `PIC S9(18) COMP-5`，或者改用另一个 `RTNCODE-SIZE`。
- 被其他程序调用的程序返回的数据项，大小是地址的大小，即 4 或 8 字节，与 `RTNCODE-SIZE` 无关。如果一个程序两种方式都用，而两个大小不同，请使用 `RETURN-CODE`。

<a id="in-a-test-suite"></a>
## 在测试套件中

**`cobaltite test` 调用套件，所以在那里 `GOBACK GIVING` 或 `EXIT PROGRAM GIVING` 之后的数据项不必是 `COMP-5`。** 测试用例的返回码是把该数据项 `MOVE` 到数字所得到的值。

有两种情况仍然使整个套件被拒绝：

- 数据项的大小与地址不同（4 或 8 字节），不论 `RTNCODE-SIZE` 是什么；
- `STOP RUN GIVING` 的数据项不是 `COMP-5`（`UCA041`）。

套件的结果可能与较早的 Cobaltite 不同：

| 在测试用例中 | 以前 | 现在 |
| --- | --- | --- |
| `EXIT PROGRAM` | 继续执行下一条语句，但带 `--compiled` 和 `--java` 时不是 | 结束测试用例 |
| `GOBACK GIVING` 有小数位的数据项，如 `PIC S9(7)V99 COMP-5` 中的 5.99 | 它的字节，599 | 整数部分，5 |
| `GOBACK GIVING` 不是 `COMP-5` 的数据项 | 把字节当作 `COMP-5` 数字 | 它的数值 |

```cobol
       PROGRAM-ID. SUITE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           GOBACK.
       ENTRY "MFUT_CODE".
           EXIT PROGRAM GIVING RC.
           DISPLAY "not reached".
       END PROGRAM SUITE.
```

```
MFUT_CODE: failed
  RETURN-CODE 4
```

<a id="the-exit-status-of-a-translated-java-program"></a>
## 翻译成 Java 的程序的退出码

**在每种方言下，翻译后的程序都以与 `cobaltite run` 相同的退出码结束。** 受影响的有：被调用的程序以 `STOP RUN` 结束运行、且 `RETURN-CODE` 不为 0 的 Java 程序。

| 在被调用的程序中 | 较早的 Cobaltite 翻译的 Java | 现在 |
| --- | --- | --- |
| `MOVE 4 TO RETURN-CODE` 和 `STOP RUN` | 退出码可能是 0 | 4 |

请重新翻译程序，并检查启动它的脚本：把 0 当作成功的步骤现在会得到这个码。实现方式见 [java.md](../translation/java.md)。

<a id="a-translated-java-program-with-a-record-without-storage-or-external-numbers"></a>
## 翻译成 Java 的程序中没有存储的记录和 EXTERNAL 数值项

**在以下两种情况下，Java 程序现在与 `cobaltite run` 相同，以前则不同。** 请重新翻译程序。适用于 IBM 和 Micro Focus：

| 程序中 | 较早的 Cobaltite 翻译的 Java | 现在，与 `run` 相同 | 办法 |
| --- | --- | --- | --- |
| 对 `LINKAGE SECTION` 的记录执行 `SET ADDRESS OF ... TO NULL` 之后，用 `CALL` 传递它，而被调用的程序不使用该参数 | 执行了 `CALL` | 运行在 `CALL` 处结束：`L is used, but it has no address` | 在 `CALL` 之前给记录一个地址，或去掉该实参 |
| 对没有设置过的 `EXTERNAL` 记录中的数值项执行 `DISPLAY`、`ACCEPT` 或 `INSPECT` | 运行结束 | 按原样使用其中的字符 | 无需处理 |

<a id="external-records-and-record-areas-of-micro-focus-without-a-value"></a>
## Micro Focus 中没有值的 EXTERNAL 记录和文件记录区

**`WORKING-STORAGE SECTION` 中尚未赋值的 `EXTERNAL` 记录以空格开始，而不是 `LOW-VALUES`；文件的记录区也是如此，包括 `EXTERNAL` 文件和排序文件（`SD`）。** 它与其他没有 `VALUE` 的数据一样，内容是 `DEFAULTBYTE` 的字节，`cobaltite run`、编译后的程序和 Java 都是如此。受影响的是：在赋值之前就使用这种记录、或只给记录的一部分赋值就写出的 Micro Focus 程序。请重新编译和翻译。

这些记录中的对象引用仍为空。指针与其他记录的指针一样，内容是 `DEFAULTBYTE` 的字节，因此默认时不是 `NULL`。

| 程序中 | 较早的 Cobaltite | 现在 | 办法 |
| --- | --- | --- | --- |
| 这种记录中有 `05 P POINTER`，在赋值之前判断 `IF P = NULL` | 真 | 假 | 在最先运行的程序中写 `SET P TO NULL` |
| `01 STATE EXTERNAL PIC X(4)`，用 `IF STATE = LOW-VALUES` 判断是否第一次调用 | 真 | 假 | 改为判断 `STATE = SPACES`，或设置 `DEFAULTBYTE"0"` |
| `01 COUNTS EXTERNAL` 下有 `05 C1 PIC 9(4) COMP-5`，执行 `DISPLAY C1` | 00000 | 08224 | 在最先运行的程序中写 `MOVE 0 TO C1`，或设置 `DEFAULTBYTE"0"` |
| 执行 `MOVE "ABCD" TO NAME-OF` 和 `WRITE R`，而 `R` 中另一个项 `REST` 从未赋值 | 文件中 `REST` 是 `X"00"` | 文件中 `REST` 是空格 | 如果读取该文件的程序需要原来的值，写 `MOVE LOW-VALUES TO REST`，或设置 `DEFAULTBYTE"0"` |
| 同上，但文件是 `ORGANIZATION LINE SEQUENTIAL` | `REST` 的每个字节在文件中是 `X"0000"` | `REST` 在记录末尾时什么都不写，因为末尾的空格不写入文件；后面还有其他项时写空格 | 同上 |
| 对空文件 `READ` 并执行 `AT END` 之后判断 `IF R = LOW-VALUES`（`R` 是该文件的记录） | 真 | 假 | 改为判断文件状态，或使用在 `AT END` 中设置的开关：到达文件末尾后，记录的内容不可依赖 |

在程序之前写 `$SET DEFAULTBYTE"0"` 可得到原来的值，它对该程序其他没有 `VALUE` 的数据也起作用。已设置 `DEFAULTBYTE"0"` 的方言或指令（如 `CHARSET"EBCDIC"`）不受影响。

## 重定义较短的 EXTERNAL 记录的记录

**对 Micro Focus，较长的记录属于 `EXTERNAL` 记录的存储，使用该记录的每个程序都必须有同样长度的重定义**（HRLHLHPDF409）。其他方言不允许这样写：X3.23-1985（VI-38）、Enterprise COBOL 6.4（Language Reference 第 226 页）和 GnuCOBOL（用 cobc 3.2 实测）。下面的例子中，`01 E PIC X(3) EXTERNAL` 被 7 字节的记录 `G` 重定义。

| 程序 | 较早的 Cobaltite | 现在 | 办法 |
| --- | --- | --- | --- |
| `MF`，每个程序中都有 `G` | 可能崩溃，或改动其他数据 | 能运行 | 无 |
| `MF`，被调用的程序 `S` 没有 `G` | 执行了 `CALL` | 运行在 `CALL` 处结束：`the EXTERNAL record E has 3 bytes in S, but 7 bytes in the program before` | 在 `S` 中写同样的 `G`，或在每个程序中把 `E` 写得与 `G` 一样长 |
| 其他所有方言 | 与 `MF` 相同 | 运行前拒绝：`G has 7 bytes, and cannot have more than the EXTERNAL record E, which it redefines and which has 3` | 在每个程序中把 `E` 写得与 `G` 一样长 |

<a id="a-run-time-error-ends-with-255"></a>
## Micro Focus 的运行时错误以 255 结束

**因运行时错误而结束的 Micro Focus 程序，退出码是 255，在 Windows 上是 32，与 Micro Focus 相同（Server Express 2.0 的 emrunt 4.2.6）。** Windows 的数值来自 Server Express；之后的手册没有给出，Cobaltite 对它们取相同的数值。`cobaltite run`、编译后的程序和 Java 都一样。受影响的有：在这种程序之后检查 3 的脚本。请重新编译和翻译程序：以前生成的程序仍然给出 3。

| 运行如何结束 | 以前 | 现在 |
| --- | --- | --- |
| 运行时错误：错误 163、找不到程序、使用了没有人传递的参数、程序在返回之前又被调用、除以零（`CHECKDIV"OSVS"` 等）、下标或部分引用超出数据项、没有 `FILE STATUS` 时的文件错误、没有尽头的 `PERFORM` 或调用、无法写出的输出（Java 尚未做到：输出在那里会丢失，没有任何提示）、无法读取的输入 | 3 | 255；在 Windows 上，或规则中有 `platform = "windows"` 时是 32 |
| 结束运行的其他原因：`not supported`、`not yet:`、内容未知、使用 `NOBOUND` 时的下标（只有超出 `CALL` 或 `SET ADDRESS` 给出的存储时为 255）、输入描述中缺少的内容；以及尚未做到的：`CALL` 一个为 NULL 的指针、函数的参数错误、类库和 `INVOKE` 的错误 | 3 | 3 |
| 什么也没执行：缺少输入描述、消息控制系统或设置，或者它们有误 | 3 | 3 |
| 启动的是其他方言的程序 | 3 | 3 |

需要区分两者的脚本：

```sh
cobaltite run --dialect mf pay.cbl
case $? in
  0) echo "done" ;;
  255) echo "run-time error" ;;
  3) echo "stopped by Cobaltite, or before the run" ;;
  *) echo "the program gave a return code" ;;
esac
```

- 只检查“不为 0”的脚本不用改。
- **255 也可能是别的意思。** `MOVE -1 TO RETURN-CODE` 也给出 255，`STOP RUN GIVING 3` 给出 3。[`run --json`](json.md) 的 `end` 说明是哪一种：`returned` 或 `error`。
- **`ssh` 在连接失败时以 255 结束**，否则给出程序的退出码。如果必须区分，请在另一台机器上把退出码写入文件或输出。
- **`xargs` 遇到 255 就停止**，不再启动后面的程序，而遇到 3 会继续。要继续，请用 `sh -c '… || exit 1'` 包住程序。

<a id="the-exit-status-on-windows"></a>
## Windows 上的退出码

**Windows 取整个返回码；Linux 和 macOS 只保留低 8 位。** `cobaltite run`、编译后的程序和 Java 都一样。受影响的有：在 Windows 上启动 `cobaltite run` 或编译后的程序（`cobaltite compile`）、或读取 `run --json` 的 `exit` 的脚本，且程序的返回码为负数或大于 255。

| 在程序中 | Linux、macOS | Windows | 较早的 Cobaltite 的 `run` 和编译后的程序在 Windows 上 |
| --- | --- | --- | --- |
| `MOVE 300 TO RETURN-CODE` | 44 | 300 | 44 |
| `MOVE 256 TO RETURN-CODE` | 0 | 256 | 0 |
| `MOVE -1 TO RETURN-CODE` | 255 | -1 | 255 |

重新编译程序后才会得到整个数。请检查把退出码与这样的数比较的脚本。0 到 255 的返回码在所有系统上都相同，所以应使用这个范围。

<a id="accept-the-point"></a>
## 接受这个点

**使用级别 `unguaranteed` 时，状态是把数据项 `MOVE` 到 `COMP-5` 数据项的结果，并给出警告。** 不保证 Micro Focus 的编译器也这样做。只用于一条命令：

```
cobaltite run --dialect MF --unspecified UCA041=unguaranteed JOB.cbl
```

用于整个项目，写在 `cobaltite.toml` 中：

```toml
[unspecified]
rules = { UCA041 = "unguaranteed" }
```

`measured` 不能接受它，因为 Micro Focus 没有允许测量的来源。完整说明见[配置](../unspecified-behaviour.md#配置)。
