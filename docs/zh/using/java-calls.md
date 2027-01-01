# 翻译成 Java 后 CALL 带回什么

哪些程序重新翻译成 Java 后结果会不同，以及 `cobaltite java` 拒绝以前接受的 `CALL`、`INVOKE` 或 `GOBACK` 时应该修改什么。

相关：[Java 中的程序与调用](../translation/java.md#程序和调用) · [CALL 因原型被拒绝时](calls.md) · [全部文档](../README.md)

**如果您的程序属于下表，请重新翻译。早先版本的 Cobaltite 生成的 Java 会保留错误的值，并且没有任何提示。** 正确的值是 `cobaltite run` 的值。运行时的类（`Cobol.java` 等）要与程序的类一起替换。

```sh
cobaltite java --dialect MF MAIN.cbl -o generated
```

| 程序中有 | 早先版本生成的 Java | 现在的 Java，与 `cobaltite run` 相同 |
| --- | --- | --- |
| `LOCAL-STORAGE` 或 `LINKAGE` 中表的索引，在两次 `CALL` 之间保留：有 `LOCAL-STORAGE SECTION` 的 Micro Focus、带 `RECURSIVE` 的 IBM 或方法；或在 `SET … TO`、`PERFORM VARYING` 的 FROM 或 `SEARCH ALL` 给它赋值之前就使用 | 该索引是所有调用共用的一个字段：保留上一次调用的值，递归调用使用内层的索引 | 每次调用有自己的索引；这次调用没有 `SET` 的索引会给出提示或使运行停止，见[`LOCAL-STORAGE` 或 `LINKAGE` 中表的索引](calls.md) |
| Micro Focus：带 `ALTER` 的递归程序或方法，或有独立段的程序 | `ALTER` 是所有调用共用的 | 每次调用开始时 `GO TO` 如书写的那样，外层的调用保留自己的，见[控制流](control-flow.md) |
| 被调用的程序读取 `EXTERNAL` 文件，但不提到其记录 | 调用者得到 `CALL` 之前的记录 | 读到的记录 |
| `EXTERNAL` 数据项作为实参，被调用的程序又用其名字修改它，或者相反 | 两处修改丢失一处 | 两者是同一存储 |
| 数据项作为实参，被调用程序的外层程序的 `GLOBAL` 声明部分（或它调用的程序）又修改它 | 两处修改丢失一处 | 两者是同一存储 |
| `GLOBAL` 声明部分、方法或 entryCallback 调用或取消（`CANCEL`）还在运行的程序 | 该程序重新开始，数据丢失 | 运行以 `cobaltite run` 的消息结束；`RECURSIVE` 程序可以再次调用，每次调用有自己的形参 |
| Micro Focus 中，对从未调用过、但指针中有其地址的程序执行 `CANCEL` | 对指针的 `CALL` 调用该程序 | 该 `CALL` 使运行结束：地址随 `CANCEL` 失效（HRLHLHPDF804） |
| Micro Focus 和 GnuCOBOL 中，含有同名内含程序的程序对指针执行 `CALL` | `CALL` 使运行结束：`P is not among the programs`，或执行 `ON EXCEPTION` | 调用指针所指的程序 |
| Micro Focus 中，entryCallback 的名字是运行的第一个程序，并对它使用 `active` 或 `finalize` | `active` 得到 0，`finalize` 销毁该对象 | `active` 得到 1（clentr01）；`finalize` 使运行结束，因为该程序正在执行（clentr05） |
| 数据项作为实参，被调用的程序又通过指针（`SET ADDRESS OF`）访问它 | 两处修改丢失一处 | 两者是同一存储 |
| 带下标的实参 `USING I T(I)`，被调用的程序修改 `I` | 值进入另一个元素 | `CALL` 时的那个元素 |
| 实参的下标或引用修改越界，而被调用的程序不读取它；或 `BY CONTENT` 且该程序不存在 | 执行被调用的程序或 `ON EXCEPTION` | 运行在 `CALL` 处结束；请在 `CALL` 之前给下标、起始位置或长度一个范围内的值 |
| 带 `OCCURS DEPENDING ON` 的组作为实参，而 `DEPENDING ON` 之后的数据项大于表的最大次数 | 执行被调用的程序 | 运行在 `CALL` 处结束；请在 `CALL` 之前给该数据项一个不超过最大次数的数，或增大最大次数 |
| 同一数据项或其所在的组同时在 `USING` 和 `GIVING` 之后 | 形参的值 | 程序返回的值 |
| `RETURN-CODE` 作为实参 | 形参的值 | 程序结束时的 `RETURN-CODE` |
| 只由 `EXEC SQL`（如 `SELECT INTO`、`FETCH`）设置的形参 | `CALL` 之前的值 | 该语句给出的值 |
| 向多个数据项的 `MOVE`、`STRING` 或带 `TALLYING` 的 `INSPECT`，指针（`SET ADDRESS OF`）使目标位于该语句所用的内容之中 | 语句前面的步骤留下的内容，或 `MOVE SPACES` 之前的字符 | `cobaltite run` 的结果 |
| 对 Micro Focus，向指针使其从发送项内部（不是开头）开始的数据项 `MOVE`（[示例](#move-within-the-sender)） | 全部字符保持原样 | 有 `BYTE-MODE-MOVE` 时逐个传送字符；没有时运行以 `cobaltite run` 的消息结束 |
| 既是 `EXTERNAL` 又是 `GLOBAL` 的数据项，由有自己数据项的内含程序使用 | 内含程序的某个数据项被当作它：值错误，或以 `(1:3) is not within 1 characters` 结束，或 `javac` 拒绝生成的类 | 各数据项有自己的存储 |
| 类的 `EXTERNAL` 项，由方法使用（Micro Focus） | 另一个项被当作它，或 `cobaltite java` 以内部错误结束 | 类的该项 |
| `USAGE DISPLAY` 的数字通过其地址得到其他字符 | 由这些字符得出的数 | 这些字符 |
| 被调用的程序中的 `STOP RUN`，或 `GOBACK`、`EXIT PROGRAM` 的 `GIVING` | 退出码可能是 0 或调用者的值 | `cobaltite run` 的退出码 |

最后一行关系到检查退出码的脚本：以前以 0 结束的运行现在可能以别的数结束。

## 示例

`NEXTLINE` 读取文件，但不提到其记录：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT NEWS ASSIGN TO "NEWS.DAT"
               ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD NEWS EXTERNAL.
       01 LINE-OF-NEWS PIC X(6).
       PROCEDURE DIVISION.
           OPEN OUTPUT NEWS
           MOVE "line 1" TO LINE-OF-NEWS WRITE LINE-OF-NEWS
           MOVE "line 2" TO LINE-OF-NEWS WRITE LINE-OF-NEWS
           CLOSE NEWS
           OPEN INPUT NEWS
           READ NEWS
           DISPLAY LINE-OF-NEWS
           CALL "NEXTLINE"
           DISPLAY LINE-OF-NEWS
           CLOSE NEWS
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. NEXTLINE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT NEWS ASSIGN TO "NEWS.DAT"
               ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD NEWS EXTERNAL.
       01 LINE-OF-NEWS PIC X(6).
       PROCEDURE DIVISION.
           READ NEWS
           GOBACK.
       END PROGRAM NEXTLINE.
```

两个程序的记录是同一个，所以显示如下。早先版本生成的 Java 会显示两次 `line 1`：

```
line 1
line 2
```

## 现在拒绝的程序

这些程序以前能翻译。其中多数可能显示错误的值，[有些原本是对的](#right-before)。解决办法是修改源程序。

如果 `CALL` 的程序名在数据项中，翻译会继续，并用一条说明指出这一点。只有真正调用到那个程序时，运行才以该消息结束。

| 消息 | 怎么做 |
| --- | --- |
| `not supported in Java: CALL: … gets …, an object reference which something else there is too, and Java copies it` | 对象引用只传递一次。程序需要两个时，用 `SET` 让第二个数据项等于第一个，再传递它 |
| `not supported in Java: INVOKE: … gets …, an object reference which something else there is too, and Java copies it`，在执行该 `INVOKE` 时出现 | 同上 |
| `not supported in Java: CALL: … gets … BY REFERENCE, which is used or set there other than by the parameter, and Java copies it` | [传递副本](#return-code-for-a-contained-program) |
| `not supported in Java: CALL: … gets … BY REFERENCE twice, and Java copies it` | 两个中有一个按下文传递副本 |
| `not supported in Java: CALL: … gets LINAGE-COUNTER BY REFERENCE and changes it, and Java cannot set it` | [传递副本](#return-code-for-a-contained-program) |
| `not supported in Java: the address of …, a record of the LINKAGE SECTION of a program around this one` | 在描述该 `GLOBAL` 记录的程序中取地址或执行 `CALL`，再传递指针 |
| `not supported in Java: passing … to a parameter whose address is used, as it is a record of the LINKAGE SECTION of a program around this one` | 同上 |
| `not supported in Java: SET of ADDRESS OF …` | 把 `SET ADDRESS OF` 放到描述该 `GLOBAL` 记录的程序中 |
| `not supported in Java: GIVING of …, an object reference, which has no bytes in Java` | 用方法首部的 `RETURNING` 或用形参返回对象 |

<a id="return-code-for-a-contained-program"></a>
### 被包含的程序与索引名或寄存器

被包含的程序可以按名称使用外层程序的 `GLOBAL` 索引名和一些寄存器，在这里又把其中一个作为实参得到。两者中有一个被改变而另一个被使用时，拒绝该 `CALL`。`CALL` 期间执行的一切都算在内，包括被包含的程序调用的每个程序。

有些语句不写名称也会设置它们：

| 实参 | 那里不写其名称而设置它的语句 |
| --- | --- |
| `GLOBAL` 索引名 | 无 |
| `JSON-CODE`、`JSON-STATUS`、`XML-CODE` | `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` |
| `LINAGE-COUNTER` | 其文件的 `OPEN` 和 `WRITE` |

如果被调用的程序修改其形参，`LINAGE-COUNTER` 也会被拒绝。

<a id="right-before"></a>
**被拒绝的程序中，有些以前的结果是对的。** Cobaltite 不看语句的先后顺序：被包含的程序只显示其形参，然后才设置索引名，也会被拒绝。这时同样传递副本。

对 Micro Focus，`RETURN-CODE` 不在其中：每个被包含的程序有[自己的 `RETURN-CODE`](directive-results.md#被包含的程序的-return-code)，以它为实参的 `CALL` 会被翻译，除非它写了两次，或外层程序的 `GLOBAL` 声明部分使用它。对 IBM 和 GnuCOBOL 它是共用的；不带 `RETURNING` 或 `GIVING` 的 `CALL` 会设置它，`STOP RUN` 和再下一层被包含程序的结束会读它。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PLACE-NOW PIC S9(9) COMP-5.
       01 LETTERS GLOBAL.
          05 LETTER PIC X OCCURS 4 INDEXED BY PLACE.
       PROCEDURE DIVISION.
           SET PLACE TO 2
           CALL "ADDONE" USING PLACE
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADDONE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING N.
           SET PLACE TO 3
           DISPLAY N
           GOBACK.
       END PROGRAM ADDONE.
       END PROGRAM MAIN.
```

如果该程序只需要值，把 `CALL` 改写为：

```
           SET PLACE-NOW TO PLACE
           CALL "ADDONE" USING PLACE-NOW
```

寄存器的副本用 `MOVE` 生成。

<a id="move-within-the-sender"></a>
## 向发送项内部的数据项 MOVE

对 Micro Focus，向从发送项内部（不是开头）开始的数据项 `MOVE` 时，结果取决于指令 `BYTE-MODE-MOVE`（HRCDRHCDIR8G）。如果是指针使数据项位于那里，早先版本生成的 Java 看不出来。现在它与 `cobaltite run` 相同。这里 `B` 位于 `LINE-1` 的第三个字符处：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHIFT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 LINE-1.
          05 HEAD PIC X(2) VALUE "ab".
          05 TAIL PIC X(6) VALUE "cdefgh".
       01 COPY-1 PIC X(8).
       LINKAGE SECTION.
       01 B PIC X(6).
       PROCEDURE DIVISION.
           SET ADDRESS OF B TO ADDRESS OF TAIL
           MOVE LINE-1 TO B
           DISPLAY LINE-1
           STOP RUN.
```

没有该指令时，运行在这个 `MOVE` 处结束：

`not supported: a MOVE from LINE-1 to an item which starts within it, without BYTE-MODE-MOVE, with which several bytes are moved at once, how many depends on the system`

请决定程序应该做什么：

| 写法 | 之后的 `LINE-1` |
| --- | --- |
| 在程序之前写 `$SET BYTE-MODE-MOVE` | `abababab`：逐个传送字符 |
| 如下所示，经过另一个数据项 `MOVE` | `ababcdef`：全部字符保持原样 |

```
           MOVE LINE-1 TO COPY-1
           MOVE COPY-1 TO B
```
