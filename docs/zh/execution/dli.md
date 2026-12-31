# 执行使用 IMS 的 DL/I 的程序

本文是英文版 [`docs/execution/dli.md`](../../execution/dli.md) 的翻译，以英文版为准；译自提交 `78f4056`。

`cobaltite run` 如何在没有 IMS 的情况下执行使用 IMS 的 DL/I 的程序。

相关：[input](../using/input/README.md) · [cics](cics.md) · [文档目录](../README.md#文档目录)

带 `EXEC DLI`，或带 `CALL 'CBLTDLI'` 或 `CALL 'AIBTDLI'` 的程序，在没有 IMS 的情况下执行。IMS 会给它的内容写在[其输入的描述](../using/input/README.md)中的表 `ims` 里：PSB 及其 PCB、数据库及其段，以及输入消息。调用和命令在这些数据库中查找并修改它们。输出的内容，例如输出消息和检查点，写到标准输出。描述中没有的内容是一个指出其名字的错误，决不会猜测。

```
cobaltite run --input orders.toml ORDERS.cbl
```

```toml
format = 1

[ims]
psb = "ORDPSB"                         # only for SCHD in CICS

[[ims.pcbs]]                           # in the order of the PSB
type = "io"
[[ims.pcbs]]
type = "db"
name = "SHOP"                          # PCBNAME, for the AIB
database = "SHOPDB"
procopt = "AP"                         # "A" if it is not there

[[ims.databases]]
name = "SHOPDB"
organization = "HIDAM"
segments = [
  { name = "CUST", length = 10, key = { name = "CUSTNO", start = 1, length = 3 },
    fields = [{ name = "CNAME", start = 4, length = 7 }] },
  { name = "ORDER", parent = "CUST", length = 8, key = { name = "ORDNO", start = 1, length = 4 } },
  { name = "NOTE", parent = "CUST", length = [6, 40] },     # variable: LL first
]
records = [
  ["CUST", "001ALICE  "], ["ORDER", "0001AAAA"],
  ["CUST", "002BOB    "], ["NOTE", { hex = "000A" }, "HELLO!"],
]
```

依据是 IBM 的 IMS Application Programming APIs 和 IMS Application Programming。没有与任何 IMS 做过比较。

## 描述

字符是一个文本、`{ hex = "00FF" }`，或由这些依次组成的列表。

| 在 `ims` 中 | |
| --- | --- |
| `psb` | PSB 的名字，在 CICS 中 `EXEC DLI SCHD` 必须指定它 |
| `pcbs` | 按 PSB 中顺序排列的 PCB：如有 I/O PCB 则它在最前，然后是替代 PCB，然后是 DB PCB |
| `databases` | `name`、`organization`（`HSAM`、`SHSAM`、`HISAM`、`SHISAM`、`HIDAM`、`PHIDAM`、`HDAM`、`PHDAM` 或 `DEDB`）、`segments` 和 `records` |
| `messages` | 输入消息，按程序得到它们的顺序：`terminal`，以及 `text` 或 `segments`；如果程序查看 `user`、`group` 和 `mod`，则也要给出 |
| `mode` | 如果每条消息是一个工作单元（与 MODE=SNGL 相同），为 `"single"`；如果只有检查点结束工作单元，为 `"multiple"`。有多于一条消息时需要 |
| `status` | 以状态码结束的调用和命令，见下文 |

| 在 PCB 中 | |
| --- | --- |
| `type` | `"io"`、`"alternate"` 或 `"db"` |
| `name` | PCBNAME，由 AIB 指定。I/O PCB 是 `IOPCB` |
| `database`、`procopt`、`segments` | 用于 DB PCB：数据库、PROCOPT，以及敏感段的名字，没有时为全部段 |
| `destination`、`modifiable`、`express` | 用于替代 PCB：LTERM，`CHNG` 是否能改变它，以及 `PURG` 是否立即发送 |

段有 `name`、`parent`（根段没有）、`length`、带 `name`、`start`（1 是第一个字节）和 `length` 的 `key`（如果多个段可以有相同的键，还有 `unique = false`），以及段查找参数和 `WHERE` 可以指定的 `fields`。变长的段有 `length = [shortest, longest]`，并以两个字节的长度开头。`insert` 为 `"first"`、`"last"` 或 `"here"`：`ISRT` 把一个键与其他段相同的段或没有键的段放在哪里，与 DBD 的 RULES 相同；没有它时是最后的位置。命令代码 `F` 或 `FIRST` 用于 `"here"`，`L` 或 `LAST` 用于 `"here"` 和 `"first"`；对根段，它们只在 `HDAM` 和 `PHDAM` 中有效。段按层次顺序排列：一个段的子段在它之后、在其同级的下一个段之前。

`records` 是数据库的段，按层次顺序排列：每个段在其父段之后。

```toml
[[ims.status]]
call = "GU SHOP CUST ..."             # the function, the PCB, the segments; `...` stands for anything
status = "AO"
repeat = true                         # each time, not only once
```

这种状态的 PCB 是 PCB 的名字，否则对 DB PCB 是数据库的名字，或 `IOPCB`，或目的地。这样的调用不做其他任何事。描述中未用到的内容会在结束时报告。

## 写出的内容

```
DL/I message to LTERM1: 'OK, SHIPPED'
DL/I message to PRINTER1 MOD(MOD1): 'line 1' 'line 2'
DL/I CHKP 'CHKP0001'
DL/I SYNC
DL/I ROLB
DL/I LOG X'A1' 'text'
```

输出消息在工作单元结束时写出：在检查点、`SYNC`、`mode = "single"` 时的下一条消息、CICS 的同步点，以及程序正常结束时。`ROLB` 遗忘它们以及对数据库的修改。快速（express）PCB 的消息在 `PURG` 时写出。

## 调用和命令

| | 状态 |
| --- | --- |
| 作为参数的 PCB：`ENTRY 'DLITCBL' USING`、`PROCEDURE DIVISION USING` | ✔ 它们是描述中按顺序排列的 PCB |
| 带或不带实参个数的 `CALL 'CBLTDLI'` | ✔ `RETURNING` 之后的数据项被拒绝，因为格式中没有它（[UCA040](../unspecified-behaviour.md#已登记的点)） |
| `CALL 'AIBTDLI'` | ✔ 按名字指定 PCB；设置 `AIBRETRN`、`AIBREASN`、`AIBOAUSE`，以及 `AIBRSA1` 中 PCB 的地址 |
| `GU`、`GHU`、`GN`、`GHN`、`GNP`、`GHNP`、`ISRT`、`REPL`、`DLET` | ✔ 带段查找参数，以 `=`、`>=`、`<=`、`>`、`<`、`NE` 及其其他写法限定，`*` `&` `+` `\|` |
| 命令码 `D`、`F`、`L`、`N`、`P`、`U`、`V`、`C`、`Q`、`-` | ✔ 检查 `Q` 的锁类；其他程序不会锁定任何其他东西 |
| 消息：对 I/O PCB 和替代 PCB 的 `GU`、`GN`、`ISRT`、`PURG`、`CHNG` | ✔ |
| `CHKP`、`SYNC`、`ROLB`、`ROLL`、`LOG`、`XRST`、`DEQ` | ✔ `XRST` 仅用于正常启动；符号 `CHKP` 仅在 `XRST` 之后；`ROLL` 以 U0778 结束程序 |
| `EXEC DLI GU`、`GN`、`GNP`、`ISRT`、`REPL`、`DLET` | ✔ 支持 `SEGMENT`、`WHERE`、`FIELDLENGTH`、`KEYS`、`KEYLENGTH`、`INTO`、`FROM`、`SEGLENGTH`、`FIRST`、`LAST`、`CURRENT`、`SETPARENT`、`LOCKED`、`LOCKCLASS`、`KEYFEEDBACK`、`FEEDBACKLEN` 和路径；短于连接键的 `KEYS` 会被拒绝（[UDL004](../unspecified-behaviour.md#已登记的点)） |
| `EXEC DLI SCHD`、`TERM` | ✔ 仅在 CICS 中，支持 `SYSSERVE` 和 `NODHABEND` |
| `EXEC DLI CHKP`、`SYMCHKP`、`XRST`、`ROLB`、`ROLL`、`LOG`、`DEQ`、`ACCEPT`、`QUERY`、`REFRESH`、`RETRIEVE` | ✔ |
| DIB：`DIBSTAT`、`DIBSEGM`、`DIBSEGLV`、`DIBKFBL`、`DIBDBDNM`、`DIBDBORG` | ✔ 不设置 `DIBVER` |
| `LOAD`、PROCOPT `L`、`POS`、`STAT`、`SETS`、`SETU`、`ROLS`、`INIT`、`INQY`、`GSCD`、`ICAL`、`APSB` 及其他调用 | ✘ |
| 子集指针（`MOVENEXT`、`GETFIRST`、`SET`、`SETCOND`、`SETZERO`，命令码 `M`、`R`、`S`、`W`、`Z`）、`OFFSET`、逻辑关系、辅助索引、GSAM | ✘ |
| CICS 中的 `CALL 'CBLTDLI'` 和 `'AIBTDLI'`，带调用 `PCB` 和 UIB | ✘ |
| 独立 AND `#` | ✘ |

`CALL` 只要求它用到的字节有值，并在做任何事之前检查：[只填了一部分的 I/O 区](../using/input/README.md#只填了一部分的-io-区)。

不支持的调用、命令和选项按名字被拒绝（报错）。翻译为 Java 会拒绝（报错）`EXEC DLI`。

## 工作原理

- 每个 PCB 在其数据库中的位置按 IMS 的描述保持：Get 之后紧接在该段之后，`DLET` 之后在被删除的段原来所在处，`ISRT` 之后在新段之后，状态 `GE` 之后在最后查看过的段之后。`GB` 从头重新开始。父子关系（parentage）由 `GU` 和 `GN` 设置，或由 `P` 和 `SETPARENT` 设置。什么也没找到的 `GU` 或 `GN` 结束父子关系，由 `P` 设置的也一样；但在 `GE` 之后，如果找到了带 `P` 或 `SETPARENT` 的层级，该层级的段成为父段。被拒绝的 `GU` 或 `GN` 结束父子关系，其中的 `P` 也不设置它。`ISRT` 一个不在父段之下的段，会结束由 `GU` 和 `GN` 设置的父子关系，不会结束由 `P` 和 `SETPARENT` 设置的。`CHKP`、`SYNC` 和 `ROLB` 丢失所有位置。
- 对较高层级没有段查找参数的 `GU`，如果 PCB 在该层级上位于某个段，则停留在该段之下。对唯一键用 `=` 的限定只查看其父段下的一个段。
- `HDAM`、`PHDAM` 和 `DEDB` 的根段按 `records` 中的顺序排列，因为随机化例程的顺序未知。在那里插入一个根段之后再前进到另一个根段，被拒绝（报错）。
- `REPL` 和 `DLET` 需要在同一 PCB 上先有一个 Get Hold，否则为 `DJ`。对该 PCB 的任何其他调用都结束保持，被拒绝的调用也一样。`REPL` 之后，无论其状态如何，可以再有多个 `REPL` 和一个 `DLET`；用 `EXEC DLI` 时，每个 Get 只有一个 `REPL` 或 `DLET`。改变键的 `REPL` 给出 `DA`。
- `EXEC DLI` 设置 DIB。IMS 不会返回给程序的状态会结束程序：在批处理中以 U1041，在 CICS 中以 DHxx 异常终止。这里该异常终止不是 `HANDLE ABEND` 能捕获的，因为其代码未知。
- 在 CICS 中，`SCHD` 先于其他命令，`SYNCPOINT` 或 `TERM` 提交并结束 PSB。没有 `SYSSERVE` 时，I/O PCB 不在 `USING PCB(n)` 的那些 PCB 之中。
- 没有 `USING PCB` 的 `EXEC DLI` 用于 PSB 中唯一的 DB PCB；有多个时被拒绝（报错）。
- 状态 `AM` 来自 PROCOPT：函数对应 `G`、`I`、`R`、`D` 或 `A`，路径调用对应 `P`。
- 对 I/O PCB 的 `GU` 根据 `now` 设置日期和时间，并设置序号、`mod`、`user` 和 `group`。扩展时间戳中的时区偏移不设置。
- 字节与程序的其余部分一样是 ASCII 或 UTF-8，不是 EBCDIC，所以键按这种顺序排列。
- IMS 的名称是 ASCII：描述中的名称（`must have from 1 to 8 characters of ASCII`），程序以字节给出的名称按字节与之比较。
  - 含其他字节的名称（以 Shift_JIS 或 EUC-JP 读入的源码中的日文字符，或根本不是字符的字节）不指向任何东西，所以调用按 IMS 对不认识的名称的方式结束：SSA 的段为 `AC`，其字段为 `AK`，功能为 `AD`。它从不被读成其他字符（读成 U+FFFD 就是这样）。
  - 发往非 ASCII 目的地的 `CHNG` 被拒绝。
  - 测试 `names_which_are_not_ascii_name_nothing`、`names_of_the_description_are_ascii` 和 `chng_to_a_destination_which_is_not_ascii`（crates/cobaltite-interp/tests/dli.rs）。
- 在 `CHARSET"EBCDIC"` 下，`EXEC DLI` 在编译程序时被拒绝，描述的 `ims` 在程序开始前被拒绝，所以 `CALL 'CBLTDLI'` 也被拒绝：描述的段和键、程序的功能码、段名和搜索参数，以及 DIB 和 PCB 中的状态码和名字都不做转换。

<a id="calls-which-changed"></a>

## 结果与以前的 Cobaltite 不同的调用

| 受影响的程序 | 以前的 Cobaltite | 现在 | 怎么办 |
| --- | --- | --- | --- |
| `REPL` 之后的 `REPL` 或 `DLET`：期待 `DJ` | `DJ`，数据库不变 | 空白，并做出更改。`EXEC DLI` 与以前一样，每个 Get 只有一个 `REPL` | 测试第一个状态；去掉第二个调用 |
| 对同一 PCB 的调用被拒绝（例如查找参数有错）之后的 `REPL` 或 `DLET` | 空白 | `DJ` | 在 `REPL` 之前再做一次 Get Hold |
| 段为 `insert = "here"` 时 `ISRT` 的 `F`、`L`、`FIRST`、`LAST`，或 `"first"` 时的 `L` 和 `LAST` | 没有使用该代码，也没有提示 | 第一个或最后一个位置 | 要保持原来的顺序，就不写该代码 |
| `HDAM`、`PHDAM`、`DEDB` 中键相同的根段：`insert = "first"` 或 `"here"` 的 `ISRT`；`HDAM` 和 `PHDAM` 还有带 `F` 的 | 在它们之后 | 在它们之前 | `insert = "last"` |
| 段为 `insert = "here"`、已有同类型的段时，`ISRT` 中 `F` 与 `L` 并用 | 没有使用 | 停止（`UDL005`） | 只写其中一个 |
| `P`、`SETPARENT`：在该代码的层级之下以 `GE` 结束的 `GU`、`GN` 或 `GNP`，然后 `GNP` | `GP`，`GNP` 则是原父段之下的下一个；`EXEC DLI` 结束程序 | 带该代码的段的从属段 | 测试第一个调用的状态 |
| `GU`、`GN`、`GHU` 或 `GHN` 被拒绝（例如查找参数有错）之后的 `GNP` | 原父段之下的下一个 | `GP` | 测试第一个调用的状态；再做一次 `GU` 或 `GN` |
| `ISRT` 了一个不在父段之下的段，然后 `GNP` | 原父段之下的下一个，或 `GE` | `GP`；用 `EXEC DLI` 时程序结束，因为它得不到 `GP` | 再做一次 `GU` 或 `GN`，或在父段写 `P` 或 `SETPARENT` |
| `P` 和别处的 `ISRT` 之后带查找参数的 `GNP` | PCB 中的键和层级有错，或崩溃 | 该段的键和层级；带限定的参数在其层级没有位置时为 `GE` | 不写父段及其上层的参数 |
| 没有查找参数的 `ISRT`：测试 `AJ` | `AJ` | `AH` | 测试 `AH` |

例子使用这个输入描述和这个程序，各自的调用写在 `GOBACK` 之前：

```toml
format = 1

[ims]
[[ims.pcbs]]
type = "db"
name = "SHOP"
database = "SHOPDB"
procopt = "AP"

[[ims.databases]]
name = "SHOPDB"
organization = "HIDAM"
segments = [
  { name = "CUST", length = 6, key = { name = "CUSTNO", start = 1, length = 3 } },
  { name = "ORDER", parent = "CUST", length = 6, key = { name = "ORDNO", start = 1, length = 4 } },
  { name = "ITEM", parent = "ORDER", length = 5 },
  { name = "NOTE", parent = "CUST", length = 5, insert = "here" },
]
records = [
  ["CUST", "001AAA"], ["ORDER", "0001AA"], ["ITEM", "item1"], ["NOTE", "note1"], ["NOTE", "note2"],
  ["CUST", "002BBB"], ["NOTE", "note3"],
]
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HOLDS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GU PIC X(4) VALUE 'GU'.
       01 GHU PIC X(4) VALUE 'GHU'.
       01 GN PIC X(4) VALUE 'GN'.
       01 GNP PIC X(4) VALUE 'GNP'.
       01 ISRT PIC X(4) VALUE 'ISRT'.
       01 REPL PIC X(4) VALUE 'REPL'.
       01 SEGM PIC X(12).
       LINKAGE SECTION.
       01 SHOP-PCB.
          05 FILLER PIC X(10).
          05 STAT PIC XX.
          05 FILLER PIC X(24).
       PROCEDURE DIVISION USING SHOP-PCB.
           GOBACK.
       SHOW-IT.
           IF STAT = SPACES
               DISPLAY '[' STAT '] ' SEGM(1:6) '|'
           ELSE
               DISPLAY '[' STAT ']'
           END-IF.
```

**一次 Get Hold 之后的多个调用。** “After one Get Hold call, multiple REPL calls or a DLET call following a REPL call are valid, but multiple DLET calls are not”（IMS/ESA 6 Messages and Codes，GC26-8739-05，第 1028 页）：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GHU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
           PERFORM SHOW-IT
           MOVE '001XXX' TO SEGM
           CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM
           PERFORM SHOW-IT
           MOVE '001YYY' TO SEGM
           CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM
           PERFORM SHOW-IT
```

结果是：

```
[  ] 001AAA|
[  ] 001XXX|
[  ] 001YYY|
```

**被拒绝的调用也结束保持**，与对该 PCB 的其他调用一样（IMS 13 Application Programming APIs，SC19-3647-01，第 8-9、15 页）：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GHU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GN SHOP-PCB SEGM
               'NONE    '
           PERFORM SHOW-IT
           MOVE '001XXX' TO SEGM
           CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM
           PERFORM SHOW-IT
```

结果是：

```
[  ] 001AAA|
[AC]
[DJ]
```

**`L` 与 `insert = "here"`**：新的 NOTE 是最后一个（SC19-3647-01，第 28、220 页）：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    '
           PERFORM SHOW-IT
           MOVE 'note9' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    *L'
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    *L'
           PERFORM SHOW-IT
```

结果是：

```
[  ] note1 |
[  ] note9 |
[  ] note9 |
```

**`F` 与 `L` 并用**（`UDL005`）。只写其中一个：

```cobol
           MOVE 'note9' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    *FL'
           PERFORM SHOW-IT
```

结果是：

```
not supported: ISRT of NOTE, which has insert = "here", with the command codes F and L together, as no manual tells which of them counts
```

**在已满足的层级上的 `P` 在 `GE` 之后仍然有效**（SC19-3647-01，第 222 页）：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    *P(CUSTNO  = 002)'
               'ORDER   '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
           PERFORM SHOW-IT
```

结果是：

```
[GE]
[  ] note3 |
```

**被拒绝的 `GU` 或 `GN` 结束父子关系**：“An unsuccessful GU or GN call cancels parentage”（SC19-3647-01，第 18 页），由 `P` 设置的也一样（第 222 页）：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GN SHOP-PCB SEGM
               'NONE    '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
           PERFORM SHOW-IT
```

结果是：

```
[  ] 001AAA|
[AC]
[GP]
```

**别处的 `ISRT` 结束父子关系**（SC19-3647-01，第 18 页）。第一个调用写 `CUST    *P(CUSTNO  = 002)` 则保持，`GNP` 给出 `note3`：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 002)'
           PERFORM SHOW-IT
           MOVE '0009XX' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'ORDER   '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
           PERFORM SHOW-IT
```

结果是：

```
[  ] 002BBB|
[  ] 0009XX|
[GP]
```

**在这样的 `ISRT` 之后，`GNP` 带有父段的参数**：位置在新的根段，所以 ORDER 的层级没有位置。没有该参数时在父段之下查找：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'ORDER   *P(ORDNO   = 0001)'
               'ITEM    '
           PERFORM SHOW-IT
           MOVE '000NEW' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
               'ORDER   (ORDNO   = 0001)'
               'ITEM    '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
               'ITEM    '
           PERFORM SHOW-IT
```

结果是：

```
[  ] item1 |
[  ] 000NEW|
[GE]
[  ] item1 |
```

**没有查找参数的 `ISRT`**（GC26-8739-05，第 1020 页）。要指定段：`CUST` 和四个空格：

```cobol
           MOVE '003CCC' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
           PERFORM SHOW-IT
```

结果是：

```
[AH]
```
