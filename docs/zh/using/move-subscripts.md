# `MOVE`、`INITIALIZE` 或 `SET` 改变自己的下标时

本文是英文版 [`docs/using/move-subscripts.md`](../../using/move-subscripts.md) 的翻译，以英文版为准。

程序在向多个数据项 `MOVE` 之后，或在带 `CORRESPONDING` 的 `MOVE`、`ADD`、`SUBTRACT` 之后，或在 `INITIALIZE`、`SET` 之后，结果与旧版 Cobaltite 不同，或在该处停止时，应该知道什么。

相关：[`STRING`、`UNSTRING` 和 `INSPECT`](string-subscripts.md) · [共用存储的操作数](overlapping-operands.md) · [其他不同的结果](other-results.md) · [文档目录](../README.md#文档目录)

**`MOVE` 的发送项只确定一次，在第一个接收项得到它之前。每个接收项从左到右，在轮到它时才确定。** 接收项属于多个种类（例如一个数字项和一个组）时，旧版 Cobaltite 会再次确定发送项。

## 哪些程序受影响

`MOVE` 自己改变了决定发送项位置的内容或发送项本身，并且其后还有另一种类的接收项时，受影响：

- `MOVE N(I) TO I SHOWN`，其中 `I` 是数字项，`SHOWN` 是组、编辑项或国家字符项。
- Micro Focus 使用 `TRUNC"ACU"` 时，还有 `MOVE A TO B N(B)`，其中 `B` 是 `COMP-5`：`N(B)` 用新的 `B` 确定。
- 带 `CORRESPONDING` 的 `MOVE`、`ADD` 或 `SUBTRACT`，其第一对改变了某个组的下标：见[下文](#corresponding)。
- 改变自己操作数下标的 `INITIALIZE`：见[下文](#initialize)。
- 有多个接收项的 `SET`，其中一个改变了发送的内容或后面接收项的下标：见[下文](#set)。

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

<a id="initialize"></a>
## `INITIALIZE`

**`INITIALIZE` 在设置第一个项之前，一次性求出所有操作数的下标和引用修改（`MF`、`IBM`、`ISO:1985`、`RM`）。** 旧版 Cobaltite 对后面的项会重新求值。`GC` 不变。

- 来源：X3.23-1985 IV-18 和 VI-93；Enterprise COBOL 6.4 Language Reference 第 67、352 页；RM/COBOL 12 Language Reference PDF 第 195、350 页；Micro Focus 为 HRLHLHPDF90B。该页没有说明 `BY` 后面的项，因此以标准为准。
- `BY` 后面的项的内容仍是轮到每个项时的内容，只有它的位置是一次求出的。

受影响的是自己改变了某个项或 `BY` 后面的项的下标、位置或长度的语句：

| 语句 | 以前 | 现在 |
| --- | --- | --- |
| `INITIALIZE K N(K)`：多个项，其中一个是后面某项的下标 | 新的 `K` 所指的 `N` | 语句执行前的 `K` 所指的 `N` |
| `INITIALIZE G(I) REPLACING NUMERIC BY V`，其中 `I` 位于 `G(I)` 的存储中；`BY V(I)` 也一样 | 第一次改变之后的项属于另一个表元素 | 全部属于同一个表元素 |
| `MF`：这样的组含有位数据项、指针或对象引用，或使用 `FASTINIT`；`VALUE` 且 `BY` 之后为数据项；`NCHAR BY` 字母数字字面量；使用指令 `COMP` 时 `NUMERIC BY` 数字 | 同上，或运行停止 | 全部属于同一个表元素 |
| 以上任何一种，只有新的下标无效 | 运行停止 | 可以运行 |
| 以上任何一种，会用到语句执行前的下标而它无效：为 0、超出表、超出过短参数的末尾，该项还没有数值（在 `ISO:1985` 中即为 0），或该项的内容未知 | 用新的下标运行 | **运行停止**在这条 `INITIALIZE` |

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RESETS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  K PIC 9 VALUE 3.
       01  ALL-N VALUE "13542".
           05  N PIC 9 OCCURS 5 TIMES.
       PROCEDURE DIVISION.
           INITIALIZE K N(K) REPLACING NUMERIC BY 2
           DISPLAY K " " ALL-N
           GOBACK.
```

`IBM`、`ISO:1985`、`MF` 和 `RM` 显示 `2 13242`：设置的是 `N(3)`。旧版与 `GC` 一样显示 `2 12542`。

要得到以前的结果，请为每个项各写一条 `INITIALIZE`。用下面的语句代替上面的 `INITIALIZE`，所有方言都显示 `2 12542`，即使 `K` 之前为 0 或没有值：

```cobol
           INITIALIZE K REPLACING NUMERIC BY 2
           INITIALIZE N(K) REPLACING NUMERIC BY 2
```

- 同一个组内也是如此：先写 `INITIALIZE A(I) REPLACING NUMERIC BY V`，再写 `INITIALIZE B(I) REPLACING NUMERIC BY V`。
- `MF`：如果 `K` 位于 [`CBL_ALLOC_MEM`](library-routines.md) 新分配、尚未放入任何内容的内存中，`INITIALIZE K N(K)` 现在以 [`UCA072`](../unspecified-behaviour.md#已登记的点) 停止，因为在设置 `K` 之前要先读取它。上面的两条语句在这种情况下也可以运行。对于[输入描述](input/README.md)中有 `rest = "unknown"` 的参数也是如此：`K is used, but what is in it is not known`。
- 使用 `--debugging` 的 `MF` 和 `ISO:1985`：对于这样的项（包括 `INITIALIZE N(K) K`，以及 `I` 位于其中的 `G(I)`），`USE FOR DEBUGGING` 的节以前得到新下标所指元素的 `DEBUG-SUB-1` 和 `DEBUG-CONTENTS`，现在得到所设置的那个元素的。
- 使用 Micro Focus 的 `FASTINIT` 时，现在只改变语句执行前所指的那个表元素。以前的结果改变了两个元素的各一部分，没有替代写法。
- 有两处错误的语句现在可能报告另一处：没有有效数值的下标先于超出范围的出现次数报告。

<a id="set"></a>
## `SET`

**`SET` 在改变第一个接收项之前，只取一次发送的内容（`MF`、`IBM`、`ISO:1985`、`RM`、`HITACHI`）。** 旧版 Cobaltite 对每个索引名和索引数据项都重新确定。`GC` 不变：实测 GnuCOBOL 3.2 对每个接收项重新确定。

| 接收项 | 发送的内容 | 后面接收项的下标 | 来源 |
| --- | --- | --- | --- |
| 索引名和索引数据项，`TO`、`UP BY` 和 `DOWN BY` | 在第一个接收项之前取一次 | 使用前面的接收项改变后的值 | HRLHLHPDFC03；Enterprise COBOL 6.4 Language Reference 第 470 页；ANSI X3.23-1985 VI-128；RM/COBOL 12 Language Reference 第 195、423 页；`HITACHI` 和 `HITACHI64` 依据 ISO/IEC FCD 1989:2001 第 549 页，因为其手册指向标准 |
| 指针 | 一次 | `MF`：使用改变后的值。`IBM`：语句执行前的值 | ISO/IEC FCD 1989:2001 第 550 页，因为 HRLHLHPDFC03 没有说明；Enterprise COBOL 6.4 第 95 页 |
| 对象引用 | 一次 | 语句执行前的值 | Enterprise COBOL 6.4 第 95 页；`MF` 依据 ANSI X3.23-1985 IV-18，因为其页面没有说明 |

受影响的是有多个接收项的 `SET`，其中前面的接收项改变了发送的数据项或它的下标；对 `IBM` 还有指针，对 `IBM` 和 `MF` 还有对象引用，当它位于后面接收项的下标的存储中时。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T. 05 E PIC X OCCURS 9 INDEXED BY IX.
       01 TT. 05 TI USAGE INDEX OCCURS 3 INDEXED BY JX.
       01 N PIC 9.
       PROCEDURE DIVISION.
           SET JX TO 3
           SET TI(1) TO JX
           SET JX TO 2
           SET TI(3) TO JX
           SET JX TO 1
           SET JX IX TO TI(JX)
           SET N TO IX
           DISPLAY N
           GOBACK.
```

对 `MF`、`IBM`、`ISO:1985`、`RM` 和 `HITACHI` 显示 `3`：两者都得到 `TI(1)`。旧版显示 `2`，与 `GC` 相同。`HITACHI` 在这里需要 `--unspecified URR070=unguaranteed`，因为程序用 `DISPLAY` 显示数字。

需要以前的结果时，为每个接收项各写一条 `SET`。用下面的语句代替有两个接收项的 `SET`，所有方言都显示 `2`：

```cobol
           SET JX TO TI(JX)
           SET IX TO TI(JX)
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
| 使用 `BYTE-MODE-MOVE` 的 `MF` | `MOVE P TO G1 N G2`，其中 `CALL` 或地址使组 `G1` 和 `G2` 位于 `P` 之内、第一个字节之后。以前可以运行，`N` 和 `G2` 得到 `G1` 改变后的 `P` | `not supported: a MOVE from P, of which a copy is sent, to an item which starts within it` | 需要以前的结果：先 `MOVE P TO G1`，再 `MOVE P TO N G2`。全部需要原来的 `P`：先 `MOVE P TO W`，再 `MOVE W TO G1 N G2` |
| `MF`，仅限 Java | 把函数 `MOVE` 到 `RETURN-CODE` 和一个以 `RETURN-CODE` 为下标的编辑项，例如 `MOVE FUNCTION INTEGER(X) TO RETURN-CODE E(RETURN-CODE)`。尚不支持，因为 Java 没有保存这种结果的变量。以前可以运行，但改变了错误的元素 | `not supported in Java: MOVE of a function to E, which is edited or in floating point, and to RETURN-CODE, which numbers it` | 先把函数送入数字项 `V`，再写 `MOVE V TO RETURN-CODE E(RETURN-CODE)` |
| `MF` | 下标中函数的参数是 `LINKAGE` 数据项的一部分，它延伸到该项之后，其长度只有运行时才知道，并且语句可能改变它 | `not supported yet: Q(1:2) is longer than the copy of 1 characters which this statement needs of it` | 见[下文](#a-part-behind-the-end-of-its-item) |

<a id="a-part-behind-the-end-of-its-item"></a>
### 延伸到数据项之后的部分

如果 `Q` 是比 `N` 短的 `LINKAGE` 数据项，并且 `M` 可能就是 `Q`，则 `MOVE C(FUNCTION NUMVAL(Q(1:N))) TO M G` 在改变 `M` 之前停止。`STRING`、`UNSTRING` 和 `INSPECT` 中的这种函数也一样。请先计算函数：`COMPUTE V = FUNCTION NUMVAL(Q(1:N))`，然后 `MOVE C(V) TO M G`。

把这样的部分本身送入数字项、组和编辑项的 `MOVE`，如 `MOVE L(1:N) TO M G`，不需要副本，会继续运行。

## 现在可以运行的程序

旧版在运行前拒绝以下程序，或在运行中停止：

- `MOVE C(I) TO I G`，其中 `I` 和表 `C` 在同一条记录中。
- `MOVE A TO A G`，其中 `A` 是数字项，`G` 是组：`G` 原样得到 `A` 的字符，包括符号。
- `MOVE CORRESPONDING` 的第一对使组的下标过大：这不再有影响。
- GnuCOBOL：`MOVE P(I) TO N V`，其中 `P` 是 `USAGE DISPLAY` 数字的表，`V` 与 `P(I)` 共用字节：`V` 得到以前的数字，与 cobc 3.2 相同。
- `STRING` 和 `UNSTRING` 的下标中有可能带小数的函数（如 `NUMVAL`），而语句改变了它的参数。

对 `MF`，如果 `MOVE` 先改变自己的发送项，再把其字符送入一个从发送项第一个字节之后、在其内部开始的组，则仍然拒绝：`moving A to itself or to what is in the same record, and then its characters to R, which can start within it`。请把 `A` 送入单独的数据项，再发送它。
