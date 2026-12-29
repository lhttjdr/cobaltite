# `MOVE` 改变自己的下标时

本文是英文版 [`docs/using/move-subscripts.md`](../../using/move-subscripts.md) 的翻译，以英文版为准。

程序在向多个数据项 `MOVE` 之后，或在带 `CORRESPONDING` 的 `MOVE`、`ADD`、`SUBTRACT` 之后，结果与旧版 Cobaltite 不同，或在该处停止时，应该知道什么。

相关：[`STRING`、`UNSTRING` 和 `INSPECT`](string-subscripts.md) · [共用存储的操作数](overlapping-operands.md) · [其他不同的结果](other-results.md) · [文档目录](../README.md#文档目录)

**`MOVE` 的发送项只确定一次，在第一个接收项得到它之前。每个接收项从左到右，在轮到它时才确定。** 接收项属于多个种类（例如一个数字项和一个组）时，旧版 Cobaltite 会再次确定发送项。

## 哪些程序受影响

只有 `MOVE` 自己改变了决定发送项位置的内容或发送项本身，并且其后还有另一种类的接收项时才受影响：

- `MOVE N(I) TO I SHOWN`，其中 `I` 是数字项，`SHOWN` 是组、编辑项或国家字符项。
- Micro Focus 使用 `TRUNC"ACU"` 时，还有 `MOVE A TO B N(B)`，其中 `B` 是 `COMP-5`：`N(B)` 用新的 `B` 确定。
- 带 `CORRESPONDING` 的 `MOVE`、`ADD` 或 `SUBTRACT`，其第一对改变了某个组的下标：见[下文](#corresponding)。

| 方言 | 发送项 | 来源 |
| --- | --- | --- |
| `IBM` | 在第一个接收项之前确定一次 | Enterprise COBOL 6.4 Language Reference 第 401 页 |
| `ISO:1985`、`RM` | 在第一个接收项之前确定一次 | X3.23-1985 VI-103 |
| `MF` | 在第一个接收项之前确定一次 | HRLHLHPDFA02 |
| `GC` | 没有下标也没有引用修改的数据项对每个接收项重新读取，其他只确定一次 | 用 GnuCOBOL 3.2 实测 |

## 示例

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COLUMN-OF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  NUMBERS VALUE "13542".
           05  N PIC 9 OCCURS 5 TIMES.
       01  I PIC 9 VALUE 2.
       01  SHOWN.
           05  FILLER PIC X.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE N(I) TO I SHOWN
           DISPLAY I " " SHOWN
           STOP RUN.
```

所有方言都显示 `3 3`：`N(2)` 送入两者。旧版显示 `3 5`，因为它对 `SHOWN` 取了 `N(3)`。

要得到第二种结果，请写两条语句。用下面的语句代替上面的 `MOVE`，显示 `3 5`：

```cobol
           MOVE N(I) TO I
           MOVE N(I) TO SHOWN
```

<a id="corresponding"></a>
## 带 `CORRESPONDING` 的 `MOVE`、`ADD` 和 `SUBTRACT`

**组的下标只确定一次，在该组的第一对之前。** 旧版对每一对都重新确定，结果不同而没有任何消息。只有下标是只确定一次的：每一对发送的是轮到它时的内容。

- 来源：Enterprise COBOL 6.4 Language Reference 第 67、787 页；X3.23-1985 IV-18；Micro Focus 相同，因为它的页面没有别的说法。
- `TO` 之后有多个组时，每个组在轮到它时确定。发送的组对所有接收组只确定一次；`RM` 对每个接收组各确定一次。
- `GC` 与以前一样，每一对都重新确定：用 GnuCOBOL 3.2 实测。

这里第一对改变了 `I`，它是表的第一位数字：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAIRS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  PLACES VALUE "123456".
           05  PLACE-OF OCCURS 3 TIMES.
               10  FIRST-N PIC 9.
               10  SECOND-N PIC 9.
       01  I REDEFINES PLACES PIC 9.
       01  NEW-ONES.
           05  FIRST-N PIC 9 VALUE 2.
           05  SECOND-N PIC 9 VALUE 7.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE CORRESPONDING NEW-ONES TO PLACE-OF(I)
           DISPLAY PLACES
           STOP RUN.
```

`IBM`、`ISO:1985`、`MF` 和 `RM` 显示 `273456`：两个数都送入 `PLACE-OF(1)`。旧版与 `GC` 一样显示 `223756`。

要得到以前的结果，请为每一对写一条语句。用下面的语句代替 `MOVE CORRESPONDING`，所有方言都显示 `223756`：

```cobol
           MOVE FIRST-N OF NEW-ONES TO FIRST-N OF PLACE-OF(I)
           MOVE SECOND-N OF NEW-ONES TO SECOND-N OF PLACE-OF(I)
```

<a id="what-stops-now"></a>
## 现在会停止的程序

**对 `IBM` 和 `MF`，如果接收项在轮到它时确定，并且此时位于发送项的存储中，运行就停止。** 下面的程序在旧版中可以运行：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRST-OF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  NUMBERS VALUE "13542".
           05  N PIC 9 OCCURS 5 TIMES.
       01  FIRST-N REDEFINES NUMBERS PIC 9.
       01  I PIC 9 VALUE 2.
       01  SHOWN.
           05  FILLER PIC X.
       01  KEPT PIC 9.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE FIRST-N TO I SHOWN N(I)
           DISPLAY I " " SHOWN " " NUMBERS
           STOP RUN.
```

轮到 `N(I)` 时，`I` 是 1，而 `N(1)` 就是 `FIRST-N`。运行在该处停止，此时 `I` 和 `SHOWN` 已经改变，并报告 [`URR061`](overlapping-operands.md)。请先把数字送入单独的数据项。用下面的语句代替该 `MOVE`，显示 `1 1 13542`：

```cobol
           MOVE FIRST-N TO KEPT
           MOVE KEPT TO I SHOWN N(I)
```

以下程序也会停止：

| 方言 | 情况 | 消息 | 怎么办 |
| --- | --- | --- | --- |
| 使用 `BYTE-MODE-MOVE` 的 `MF` | `MOVE P TO M G`，其中 `CALL` 或地址使 `G` 位于 `P` 之内、第一个字节之后，而 `M` 可能就是 `P` | `not supported: a MOVE from P, of which a copy is sent, to an item which starts within it` | 把 `P` 送入单独的数据项，再发送它 |
| `MF`，仅限 Java | 把函数 `MOVE` 到 `RETURN-CODE` 和一个以 `RETURN-CODE` 为下标的编辑项。尚不支持，因为 Java 没有保存这种结果的变量；以前结果是错的 | `not supported in Java: MOVE of a function to E, which is edited or in floating point, and to RETURN-CODE, which numbers it` | 先把函数送入单独的数据项 |
| `MF`、`IBM`、`ISO:1985` 和 `GC`，仅限 Java | 两个操作数的下标中有同一个函数，而语句在两者之间改变该函数的参数，例如 `MOVE C(FUNCTION NUMVAL(Q)) TO Q G D(FUNCTION NUMVAL(Q))`。尚不支持，因为 Java 在一条语句中对一个函数只有一个变量；以前结果是错的 | `not supported in Java: the same function in the subscripts of two operands which are found at different times, whose argument the statement changes` | 先写 `COMPUTE V = FUNCTION NUMVAL(Q)`，再写 `MOVE C(V) TO Q G D(FUNCTION NUMVAL(Q))` |
| `MF` | `LINKAGE` 数据项的一部分延伸到该项之后，其长度只有运行时才知道，并且需要它的副本 | `not supported yet: L(1:4) is longer than the copy of 1 characters which this statement needs of it` | 见[下文](#a-part-behind-the-end-of-its-item) |

<a id="a-part-behind-the-end-of-its-item"></a>
### 延伸到数据项之后的部分

如果 `L` 是比 `N` 短的 `LINKAGE` 数据项，并且 `M` 可能改变 `L` 或 `N`，则 `MOVE L(1:N) TO M G` 在改变 `M` 之前停止。下标中的函数以这样的部分为参数时也一样，`STRING`、`UNSTRING` 和 `INSPECT` 也是如此。接收项只有一个种类的 `MOVE` 不需要副本，会继续运行。

| 哪种语句 | 应该写成 |
| --- | --- |
| 没有接收项改变该部分，如 `MOVE L(1:N) TO N G` | `MOVE N TO K`，然后 `MOVE L(1:K) TO N` 和 `MOVE L(1:K) TO G`，`K` 在 `WORKING-STORAGE` 中。如果两条都写 `L(1:N)`，第二条会使用新的 `N` |
| 接收项可能改变该部分 | `MOVE N TO K`、`MOVE L(1:K) TO W`，然后 `MOVE W(1:K) TO M G`，`K` 和 `W` 在 `WORKING-STORAGE` 中，`W` 的长度不小于最长的部分 |
| 该部分是函数的参数，如 `STRING … INTO C(FUNCTION NUMVAL(Q(1:N)))` | `COMPUTE V = FUNCTION NUMVAL(Q(1:N))`，然后 `STRING … INTO C(V)` |

## 现在可以运行的程序

旧版在运行前拒绝以下程序，或在运行中停止：

- `MOVE C(I) TO I G`，其中 `I` 和表 `C` 在同一条记录中。
- `MOVE A TO A G`，其中 `A` 是数字项，`G` 是组：`G` 原样得到 `A` 的字符，包括符号。
- `MOVE CORRESPONDING` 的第一对使组的下标过大：这不再有影响。
- `STRING` 和 `UNSTRING` 的下标中有可能带小数的函数（如 `NUMVAL`），而语句改变了它的参数。

对 `MF`，如果 `MOVE` 先改变自己的发送项，再把其字符送入一个从发送项第一个字节之后、在其内部开始的组，则仍然拒绝：`moving A to itself or to what is in the same record, and then its characters to R, which can start within it`。请把 `A` 送入单独的数据项，再发送它。
