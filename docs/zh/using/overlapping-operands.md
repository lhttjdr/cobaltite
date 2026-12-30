# 两个操作数共用存储时（Micro Focus、IBM）

本文是英文版 [`docs/using/overlapping-operands.md`](../../using/overlapping-operands.md) 的翻译，以英文版为准。

语句的两个操作数共用存储而使程序停止时，应该修改或设置什么；仅 IBM，`INSPECT TALLYING` 中被检查的数据项与 `BEFORE` 或 `AFTER` 后的文本共用字节时也会停止。

相关：[手册没有确定的行为](../unspecified-behaviour.md) · [文件中的语义规则](../execution/semantic-rules.md) · [文档目录](../README.md#文档目录)

**程序在该语句改变任何内容之前停止：此前显示和写出的内容都保留。** 有三种情况不同，程序在语句中途停止：由前一个接收项编号的接收项，例如 `MOVE X TO I T(I)`，当 I 的新值使 T(I) 与 X 重叠时（此时 I 已有新值）；向多个种类的数据项（例如一个数字项和一个组）`MOVE` 时靠后的接收项，例如 `MOVE P TO M G`，当 `CALL` 或地址使 G 与 P 重叠时（此时 M 已有新值；[详情](move-subscripts.md#what-stops-now)）；以及因规则点 URR068（见下文）停止的 `STRING`，在轮到该项时停止。`run`、编译后的程序和 Java 相同。最好的办法是在两者之间[使用单独的项](#使用单独的项)。

## 哪些程序会停止

语句读取一个操作数并改变另一个，而两者有共同的字节时，程序停止：由于 `REDEFINES`、组项与其中的项、引用修饰或下标，或者由于地址。在 `CALL` 或 `INVOKE` 中给出两次的同一项，对被调用程序或方法的两个名称来说是同一存储：在 `USING` 后给出两次，或在 `USING` 和 `RETURNING` 后各给出一次。Micro Focus 告诫不要写 `INVOKE … USING X RETURNING X`（Server Express 4.0 SP2 的 `opusob`）。Micro Focus 和 IBM 称其结果未定义。仅 IBM：`INSPECT TALLYING` 中被检查的数据项与 `BEFORE` 或 `AFTER` 后的文本（identifier-4）共用字节时也会停止，即使两者都没有改变（Enterprise COBOL 6.4 Language Reference 第 387 页）；Micro Focus 对 `TALLYING` 没有这样的规则。这些语句是：

- `MOVE`、`STRING`、`UNSTRING`、`INSPECT` 和 `INITIALIZE`；
- `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE` 和 `COMPUTE`；
- 带 `INTO` 的 `READ` 和 `RETURN`，带 `FROM` 的 `WRITE`、`REWRITE` 和 `RELEASE`，当该项与记录共用存储时。

下面这些继续运行：

| 语句 | Micro Focus | IBM |
| --- | --- | --- |
| 项到其自身的 `MOVE`，`ADD A TO A` | 继续 | 继续 |
| 同一项的各部分之间的 `MOVE`、`STRING` 或算术，例如 `MOVE X(3:6) TO X(1:6)` | 继续；向右的 `MOVE` 取决于 `BYTE-MODE-MOVE` | 停止 |
| 字符的 `MOVE`，目标是从同一字节开始的另一项 | 停止 | 继续，但目标为 `JUSTIFIED` 项时除外 |
| 把数字 `MOVE` 到重定义它的字符项，例如 `MOVE WS-9 TO WS-X` | 停止 | 停止 |
| `ADD 1 TO A B`，其中 B 重定义 A | 继续，依次执行 | 停止 |
| 字符的 `MOVE`，目标紧接在用来填充它的字符之后，例如 `MOVE SPACE TO X(1:1)` 之后的 `MOVE X TO X(2:7)` | 取决于 `BYTE-MODE-MOVE` | 继续，并填充该项 |
| 同上，但有多个字符，例如用第一个元素填充表：`MOVE TAB TO REST-OF-TAB` | 取决于 `BYTE-MODE-MOVE` | 停止 |

这个程序会停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NAME-FIELD PIC X(9) VALUE "KATOYUMI".
       01 NAME-PARTS REDEFINES NAME-FIELD.
          05 LAST-NAME PIC X(4).
          05 FIRST-NAME PIC X(5).
       PROCEDURE DIVISION.
           STRING FIRST-NAME DELIMITED BY SPACE
                  " " LAST-NAME DELIMITED BY SIZE
                  INTO NAME-FIELD
           DISPLAY NAME-FIELD
           GOBACK.
```

消息是：

```text
not supported: STRING with FIRST-NAME and NAME-FIELD, which share storage, as the manual calls the result undefined
```

它是 [URR061](../unspecified-behaviour.md#已登记的点) 这一点。只凭各项的描述就能确定时，`cobaltite check` 以 `check.storage.shared` 报告这样的语句。

## 使用单独的项

让语句改变一个不共用存储的项，再移动该项。这会显示 `YUMI KATO`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NAME-FIELD PIC X(9) VALUE "KATOYUMI".
       01 NAME-PARTS REDEFINES NAME-FIELD.
          05 LAST-NAME PIC X(4).
          05 FIRST-NAME PIC X(5).
       01 NEW-NAME PIC X(9).
       PROCEDURE DIVISION.
           MOVE SPACE TO NEW-NAME
           STRING FIRST-NAME DELIMITED BY SPACE
                  " " LAST-NAME DELIMITED BY SIZE
                  INTO NEW-NAME
           MOVE NEW-NAME TO NAME-FIELD
           DISPLAY NAME-FIELD
           GOBACK.
```

## 按步骤的顺序继续运行

要不改程序就运行，可以接受这一点。语句于是依次执行各个步骤，每一步都使用当时存储中的内容：这里是 `YUMI YUMI`，因为读取 `LAST-NAME` 时其中已经是名字。会有警告，并且不保证厂商的编译器行为相同。

有一种语句例外：向多个种类的数据项（例如一个数字项和一个组）`MOVE`，并且其中一个改变了发送项。所有接收项都得到语句执行前的发送项（[详情](move-subscripts.md)）。

```sh
cobaltite run --dialect MF --unspecified URR061=unguaranteed NAMES.cbl
```

在项目中写在 `cobaltite.toml` 里，由 `cobaltite run --project . NAMES.cbl` 读取：

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { URR061 = "unguaranteed" }
```

## 同一首字节的两个名称之间的 MOVE（Micro Focus）

从同一字节开始的两个项之间的 `MOVE` 也会停止，例如一个项与它的重定义，或组项与其第一个项。Micro Focus 只把同一数据描述项的操作数除外（HRLHLHDPF60RU031），而这里是两个。IBM 说明了这种写法的结果，所以在 IBM 中继续运行。

这个程序会停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-FIELD PIC X(8) VALUE "ABC-1234".
       01 CODE-PARTS REDEFINES CODE-FIELD.
          05 CODE-KIND PIC X(3).
          05 FILLER PIC X(5).
       PROCEDURE DIVISION.
           MOVE CODE-KIND TO CODE-FIELD
           DISPLAY "[" CODE-FIELD "]"
           GOBACK.
```

`cobaltite check` 在运行之前就报告它，标为 `uncertain`，因为该语句可能永远不会执行到：

```text
MOVE with CODE-KIND and CODE-FIELD, which share storage: the manual calls the result undefined, and the run stops here by default (URR061)
```

用该项自身的引用修饰来指明这些字符。这时两个操作数属于同一数据描述项，会显示 `[ABC     ]`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-FIELD PIC X(8) VALUE "ABC-1234".
       01 CODE-PARTS REDEFINES CODE-FIELD.
          05 CODE-KIND PIC X(3).
          05 FILLER PIC X(5).
       PROCEDURE DIVISION.
           MOVE CODE-FIELD(1:3) TO CODE-FIELD
           DISPLAY "[" CODE-FIELD "]"
           GOBACK.
```

## 结果不同的语句

这些语句运行时没有消息，结果取决于字符或项的顺序：

- **Micro Focus，从一项到其自身的 `STRING`：** 字符逐个移动，所以已放入的字符会再次被读取。`STRING X(1:4) DELIMITED BY SIZE INTO X(2:7)` 把 `abcdefgh` 变成 `aaaaafgh`。字符盖住分隔符时，例如 `STRING X DELIMITED BY SPACE INTO X(2:7)`，程序以 [URR068](../unspecified-behaviour.md#已登记的点) 这一点停止。
- **IBM，填充一项的 `MOVE`：** `X(1:1)` 为空格时，`MOVE X TO X(2:7)` 使整个 `X` 成为空格。
- **GnuCOBOL，向自己的发送项或分隔符 `UNSTRING`：** 对 `INTO` 的每一项都重新读取两者。

## 不存在的操作数

只有存在的操作数才能共用存储。以下情况操作数不存在：`LINKAGE SECTION` 中的记录没有地址；调用程序时没有给出它，或给出的字节较少；下标、引用修饰或 `OCCURS DEPENDING ON` 的次数超出范围。这样的操作数只有在语句用到它时才使程序停止，并给出该项的消息，例如 `L is used, but it has no address`。如果语句还有别的错误，报告的是语句先遇到的那个。两个操作数都存在时，程序在语句开始时停止，即使语句本来不会用到其中一个。

这个程序显示 `NO PIECES` 和 `0007`，因为 `DIVIDE` 不会用到 `REMAINDER`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTAL PIC 9(4) VALUE 7.
       01 PIECES PIC 9 VALUE 0.
       01 WHERE-IT-IS USAGE POINTER.
       LINKAGE SECTION.
       01 LEFT-OVER PIC 9(4).
       PROCEDURE DIVISION.
           SET WHERE-IT-IS TO ADDRESS OF TOTAL
           SET ADDRESS OF LEFT-OVER TO NULL
           DIVIDE TOTAL BY PIECES GIVING PIECES REMAINDER LEFT-OVER
             ON SIZE ERROR DISPLAY "NO PIECES"
           END-DIVIDE
           DISPLAY TOTAL
           GOBACK.
```

以下情况尚未做到，程序停止并说明缺少什么；Java 的消息是 `a record is used, but it has no address`，不含该项的名称：

- Java 中，`STRING` 发送的项和 `UNSTRING` 放入内容的项：语句开始时就查找所有这些项；
- 编译后的程序中，`COMPUTE` 的值里、除以零之后的没有地址的项。

这时请在语句之前先判断：地址用 `IF ADDRESS OF L NOT = NULL`，下标用 `IF K > 0`。

## 自己的数据项作为形参返回

程序可能以另一个名称得到自己在 `WORKING-STORAGE SECTION` 或 `FILE SECTION` 中的数据项：调用自己，或调用又调用它的程序时，作为形参；或者通过得到该项的程序所保留的地址。这时两个名称是同一存储，两者之间的语句使程序停止。这适用于 `CALL`、对带 `BY REFERENCE` 形参的节的 `PERFORM`、Pro\*COBOL 的 `EXEC SQL WHENEVER … DO CALL`，以及 Micro Focus 的 `INVOKE`。以下情况不会停止：形参是另一个数据项；实参以 `BY CONTENT` 或 `BY VALUE` 给出；`LOCAL-STORAGE SECTION` 的数据项，因为每次调用都有新的一份。由 `EXEC CICS LINK` 或 `XCTL` 启动的程序有自己的 `WORKING-STORAGE SECTION`，即使是同一个程序，所以继续运行；只有它在 `COMMAREA` 中交回的地址才指向该数据项。

这个程序在 `MOVE` 处停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. START-IT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIRST-ONE PIC X(8).
       PROCEDURE DIVISION.
           CALL "AGAIN" USING FIRST-ONE
           GOBACK.
       END PROGRAM START-IT.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AGAIN RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KEPT PIC X(8) VALUE "ABCDEFGH".
       01 DEPTH PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 COPIED PIC X(8).
       LINKAGE SECTION.
       01 GIVEN PIC X(8).
       PROCEDURE DIVISION USING GIVEN.
           ADD 1 TO DEPTH
           IF DEPTH = 1
              CALL "AGAIN" USING KEPT
              DISPLAY KEPT
           ELSE
              MOVE GIVEN(3:6) TO KEPT(1:6)
           END-IF
           GOBACK.
       END PROGRAM AGAIN.
```

消息是：

```text
not supported: MOVE with GIVEN and KEPT, which share storage, as the manual calls the result undefined
```

先把形参移到单独的项。这会显示 `CDEFGHGH`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. START-IT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIRST-ONE PIC X(8).
       PROCEDURE DIVISION.
           CALL "AGAIN" USING FIRST-ONE
           GOBACK.
       END PROGRAM START-IT.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AGAIN RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KEPT PIC X(8) VALUE "ABCDEFGH".
       01 DEPTH PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 COPIED PIC X(8).
       LINKAGE SECTION.
       01 GIVEN PIC X(8).
       PROCEDURE DIVISION USING GIVEN.
           ADD 1 TO DEPTH
           IF DEPTH = 1
              CALL "AGAIN" USING KEPT
              DISPLAY KEPT
           ELSE
              MOVE GIVEN TO COPIED
              MOVE COPIED(3:6) TO KEPT(1:6)
           END-IF
           GOBACK.
       END PROGRAM AGAIN.
```

## INSPECT TALLYING 共用存储时

`INSPECT TALLYING` 中，如果某个短语的模式或 `BEFORE`、`AFTER` 之后的文本与另一个短语的计数器共用一个字节，程序就会停止。两个计数器之间不算。仅 IBM：被检查的数据项与 `BEFORE` 或 `AFTER` 之后的文本（identifier-4）共用一个字节时也会停止，即使两者都没有改变（Enterprise COBOL 6.4 Language Reference 第 387 页）；Micro Focus 对 `TALLYING` 没有这样的规则。

下面的程序会停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TEXT-IN PIC X(8) VALUE "12131441".
       01 COUNT-1 PIC 9 VALUE 0.
       01 COUNT-X REDEFINES COUNT-1 PIC X.
       01 COUNT-2 PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           INSPECT TEXT-IN TALLYING COUNT-1 FOR ALL "1"
                   COUNT-2 FOR ALL COUNT-X
           DISPLAY COUNT-1 COUNT-2
           GOBACK.
```

并给出消息：

```text
not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined
```

为模式使用单独的数据项，会显示 `42`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TEXT-IN PIC X(8) VALUE "12131441".
       01 COUNT-1 PIC 9 VALUE 0.
       01 COUNT-X REDEFINES COUNT-1 PIC X.
       01 COUNT-2 PIC 9 VALUE 0.
       01 PATTERN-X PIC X VALUE "4".
       PROCEDURE DIVISION.
           INSPECT TEXT-IN TALLYING COUNT-1 FOR ALL "1"
                   COUNT-2 FOR ALL PATTERN-X
           DISPLAY COUNT-1 COUNT-2
           GOBACK.
```

在 `URR061=unguaranteed` 下，程序按语句的步骤依次执行，每一步都使用当时存储中的内容：先读取所有操作数，然后从左到右比较字符，每个位置按短语的顺序执行所有短语，最后给计数器加数。它会给出警告并显示 `40`，而不是 `42`。

仅 IBM，下面的程序会停止：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. IBM-BEFORE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SS PIC X(8) VALUE "12131441".
       01 PP REDEFINES SS PIC X.
       01 CC PIC 9 VALUE 0.
       01 DD PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           INSPECT SS TALLYING CC FOR ALL "1"
                   DD FOR CHARACTERS BEFORE PP
           DISPLAY CC DD
           GOBACK.
```

并给出消息：

```text
not supported: INSPECT with PP and SS, which share storage, as the manual calls the result undefined
```

Micro Focus 没有这条规则：在那里它没有消息地显示 `40`。在 IBM 上，`URR061=unguaranteed` 会警告并显示 `40`。
