# 执行带 EXEC CICS 的程序

本文是英文版 [`docs/cics.md`](../cics.md) 的翻译，以英文版为准；译自提交 `50744e7`。

带 `EXEC CICS` 的程序作为一个任务执行，不需要 CICS。CICS 会给它的内容写在[其输入的描述](input.md)中的表 `cics` 里，从任务中输出的内容写到标准输出。描述中没有的内容是一个指出其名字的错误，决不会猜测。

```
cobaltite run --input inquiry.toml INQUIRY.cbl PRICES.cbl
```

```toml
format = 1
now = 2024-12-31T08:30:05+01:00       # for ASKTIME, EIBDATE and EIBTIME

[cics]
transaction = "CU01"                  # EIBTRNID
terminal = "T001"                     # EIBTRMID
task = 42                             # EIBTASKN
commarea = { value = "0042" }         # without it EIBCALEN is 0

[[cics.files]]
name = "CUST"
key = { start = 1, length = 4 }
record-length = 20
records = ["0042SMITH           "]

[[cics.input]]
aid = "PF3"
```

以上每一项只在程序使用它时才需要。与描述的其余部分一样，未用到的内容会在结束时报告。依据是 CICS Transaction Server for z/OS 的 API 参考和编程指南。没有与任何 CICS 做过比较。

## 描述

字符是一个文本、`{ hex = "00FF" }`，或由这些依次组成的列表。

| 在 `cics` 中 | |
| --- | --- |
| `transaction`、`terminal`、`task` | 用于 EIB |
| `aid`、`cursor` | 启动任务的键，例如 `"ENTER"`、`"CLEAR"`、`"PA1"` 或 `"PF3"`，以及光标的位置。没有它们时取第一个 `input` 的 |
| `commarea` | 带其字符的 `value`；或者像[参数](input.md#参数)那样的 `values`、`rest`，如果它比 `DFHCOMMAREA` 短，还有 `length` |
| `date-format` | `YYMMDD`、`DDMMYY` 或 `MMDDYY`：`FORMATTIME DATE` 给出的格式 |
| `files` | `name`、带 `start`（1 是第一个字节）和 `length` 的 `key`、`record-length`、`records`；对有多种长度的记录用 `variable = true`，此时 `record-length` 是最长的长度；相对记录用 `relative = true` 且没有 `key`，其 `records` 从 1 开始编号，或写作 `{ rrn = 5, record = "..." }` |
| `ts` | 临时存储队列：`name` 和 `items`。这就是存在的全部队列；没有时写 `ts = []` |
| `td` | 暂时数据队列：`name` 和 `records` |
| `input` | 每个 `RECEIVE` 得到的内容，按文件中的顺序：`aid`、`cursor`，以及 `text` 或用于映像字段的 `values`，例如 `values = { NAMEI = "BOB" }`，如果只用于某一个映像则带 `map` |
| `retrieve` | 每个 `RETRIEVE` 得到的内容：`data`、`rtransid`、`rtermid`、`queue`。没有时为 `[]` |
| `assign` | `ASSIGN` 按其选项给出的内容：`APPLID = "PROD"` |
| `conditions` | 以某个条件结束的命令，见下文 |

如果程序改变文件和队列然后使用 `SYNCPOINT ROLLBACK`，它们还需要 `recoverable = true` 或 `false`。

```toml
[[cics.conditions]]
command = "READ FILE('CUST') ..."     # `...` stands for anything, as for SQL
condition = "NOTOPEN"
resp2 = 60                            # only needed if the program looks at it
repeat = true                         # each time, not only once
```

这样的命令不做其他任何事。`LINK`、`XCTL` 或 `CALL` 启动的程序如果在给定的源程序中，就会被执行。否则由 `[[calls]]` [说明](input.md#调用)它做什么；使用 `missing = true` 时出现 `PGMIDERR`。

## 写出的内容

写入、发送、启动或返回某些东西的命令写成一行，带有其选项的值。映像在其下方列出不是 `LOW-VALUES` 的字段：

```
EXEC CICS SEND MAP('M1') MAPSET('S') CURSOR ERASE
    NAMEL = -0001
    NAMEO = 'SMITH'
EXEC CICS RETURN TRANSID('CU01') COMMAREA('0042')
```

## 命令

| | 状态 |
| --- | --- |
| EIB、`DFHCOMMAREA`、`DFHRESP`、`DFHVALUE` | ✔ 不含用于 APPC 的字段，例如 `EIBSIG` |
| `RESP`、`RESP2`、`NOHANDLE`、`HANDLE CONDITION`、`IGNORE CONDITION`、`HANDLE AID`、`PUSH HANDLE`、`POP HANDLE` | ✔ |
| `ABEND`、`HANDLE ABEND` | ✔ 不支持 `PROGRAM` |
| `LINK`、`XCTL`、`RETURN` | ✔ 支持 `COMMAREA` 或 `CHANNEL`（不能同时使用），不支持到其他系统 |
| `READ`、`WRITE`、`REWRITE`、`DELETE`、`UNLOCK`、`STARTBR`、`READNEXT`、`READPREV`、`RESETBR`、`ENDBR` | ✔ 用于按键排序的文件，以及使用 `RRN` 的相对记录文件；不支持按输入顺序的文件、`RBA`、`XRBA`、`SET` 或 `TOKEN` |
| 用于 `TS` 和 `TD` 的 `READQ`、`WRITEQ`、`DELETEQ` | ✔ |
| `SEND` 和 `RECEIVE`，也包括 `TEXT`、`MAP` 和 `CONTROL` | ✔ 映像在屏幕上的样子是未知的；映像不支持 `ACCUM` |
| `START`、`RETRIEVE` | ✔ 也支持 `START CHANNEL`；被启动的任务不执行 |
| `ASKTIME`、`FORMATTIME`、`DELAY` | ✔ 不支持 `DATESTRING` 和 `DAYCOUNT` |
| `SYNCPOINT`、`ENQ`、`DEQ`、`ASSIGN` | ✔ |
| `GETMAIN`、`FREEMAIN` | ✔ |
| `ADDRESS` | ✔ `COMMAREA` 和 `EIB`，不支持 `ACEE`、`CWA`、`TCTUA` 和 `TWA` |
| 通道的 `PUT`、`GET`、`MOVE`、`DELETE CONTAINER` | ✔ 不做转换：不支持 `FROMCCSID`、`FROMCODEPAGE`、`INTOCCSID`、`INTOCODEPAGE`、`CONVERTST`、`CCSID` 和 `PREPEND` |
| `CANCEL`、`DELETE CHANNEL`、浏览容器、BTS 的容器，以及所有其他命令 | ✘ |

不支持的命令和选项在执行任何东西之前按名字被拒绝（报错）。翻译为 Java 会拒绝（报错）`EXEC CICS`。

## 工作原理

- 任务有一个 EIB。在 `LINK` 之后，程序重新拥有自己的 `EIBCALEN`。
- 每个 `LINK` 和 `XCTL` 得到一个带新存储的程序。`CALL` 启动的程序保持其存储，与没有 CICS 时相同。如果它也有 `EXEC CICS`，则调用它时必须先传 `DFHEIBLK` 和 `DFHCOMMAREA`，因为翻译器需要这样。
- 程序所处理的条件不适用于它所调用的程序，与 `CBLPSHPOP(ON)` 相同。如果被包含的程序有一个只由其外层程序处理的条件，则被拒绝（报错）。
- 未被处理的条件以其异常终止码结束任务，例如 `NOTFND` 对应 `AEIM`。这种情况和 `ABEND` 都转到该程序的 `HANDLE ABEND LABEL`，或用 `LINK` 启动它的那些程序的 `HANDLE ABEND LABEL`。COBOL 本身的错误，例如不是数字的数字项，与没有 CICS 时一样结束程序，不会转到那里。
- `DELAY` 不等待：所描述的时间继续流逝。
- 程序可以使用启动它时传入的当前通道、它自己的链接层建立的通道，以及 `DFHTRANSACTION`。链接层建立的通道在该层结束后
  即不复存在。`LINK` 传递的是通道本身，因此调用它的程序能看到其中的改动；`RETURN TRANSID` 和 `START` 在命令下方写出其容器。
  由于只有一个代码页，数据从不转换。带 `BYTEOFFSET` 且剩余数据多于可容纳空间的 `GET CONTAINER` 会被拒绝，因为 API
  参考没有说明这是否为 `LENGERR`。
- `GETMAIN` 得到的存储一直保留到 `FREEMAIN` 或任务结束，在得到它的程序结束后也是如此。其长度与 CICS 一样向上取整为
  16 的倍数。没有 `INITIMG` 时其中为零（CICS 未规定其内容）。由于不知道 CICS 存储的上限，可能没有足够空间的
  `GETMAIN` 会被拒绝，对已归还的存储执行 `FREEMAIN` 也会被拒绝。
- `RESP2` 是 API 参考中为该条件给出的值。
- 字节与程序的其余部分一样是 ASCII 或 UTF-8，不是 EBCDIC。所以文件按这种顺序排列，`DFHAID` 的键与 3270 上是相同的字符，但字节不同。`PF22` 和 `CLRPARTN` 在 ASCII 中没有对应字节。
- 内置的拷贝簿没有 `DFHBMSCA` 的值。使用其中某个值的程序需要 IBM 的拷贝簿。
