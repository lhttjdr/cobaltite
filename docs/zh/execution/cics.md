# 执行带 EXEC CICS 的程序

本文是英文版 [`docs/execution/cics.md`](../../execution/cics.md) 的翻译，以英文版为准；译自提交 `78f4056`。

`cobaltite run` 如何在没有 CICS 的情况下执行带 `EXEC CICS` 的程序。

相关：[input](../using/input/README.md) · [dli](dli.md) · [precompilers](precompilers.md) · [compatibility](../dialects/compatibility/README.md) · [文档目录](../README.md#文档目录)

带 `EXEC CICS` 的程序作为一个任务执行，不需要 CICS；它用 `START` 启动的任务也一个接一个地执行。CICS 会给它的内容写在[其输入的描述](../using/input/README.md)中的表 `cics` 里，从任务中输出的内容写到标准输出。描述中没有的内容是一个指出其名字的错误，决不会猜测。

![不需要 CICS 的 EXEC CICS 任务](../../execution/cics-tasks.svg)

任务模型：表 `cics` 提供 CICS 本会给出的内容；一次只运行一个任务，它写出、发送、启动或返回的内容输出到标准输出。`START` 启动的任务在它之后运行，顺序见[时间与任务](#时间与任务)。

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
| `ccsid` | 区域的 CCSID，即 LOCALCCSID，用于容器的 `FROMCCSID`、`INTOCCSID`、`FROMCODEPAGE`、`INTOCODEPAGE` 和 `CCSID`；需要它而它未设置的命令被拒绝（[容器的转换](#conversion-of-containers)） |
| `aid`、`cursor` | 启动任务的键，例如 `"ENTER"`、`"CLEAR"`、`"PA1"` 或 `"PF3"`，以及光标的位置。没有它们时取第一个 `input` 的 |
| `commarea` | 带其字符的 `value`；或者像[参数](../using/input/README.md#参数)那样的 `values`、`rest`，如果它比 `DFHCOMMAREA` 短，还有 `length` |
| `date-format` | `YYMMDD`、`DDMMYY` 或 `MMDDYY`：`FORMATTIME DATE` 给出的格式 |
| `files` | `name`、带 `start`（1 是第一个字节）和 `length` 的 `key`、`record-length`、`records`；对有多种长度的记录用 `variable = true`，此时 `record-length` 是最长的长度；相对记录用 `relative = true` 且没有 `key`，其 `records` 从 1 开始编号，或写作 `{ rrn = 5, record = "..." }`；按输入顺序的文件用 `entry-sequenced = true` 且没有 `key`，扩展寻址的再加 `extended = true`，其 `records` 每条都写作 `{ rba = 0, record = "..." }`，`new-rbas` 是 `WRITE` 按顺序给新记录的地址；以 RLS 方式访问的文件用 `rls = true`，它的浏览可以为更新而读（[下文](#five-options-of-enterprise-developer)） |
| `ts` | 临时存储队列：`name` 和 `items`。这就是存在的全部队列；没有时写 `ts = []` |
| `td` | 暂时数据队列：`name` 和 `records` |
| `input` | 每个 `RECEIVE` 得到的内容，按文件中的顺序：`aid`、`cursor`，以及 `text` 或用于映像字段的 `values`，例如 `values = { NAMEI = "BOB" }`，如果只用于某一个映像则带 `map` |
| `retrieve` | 第一个任务的每个 `RETRIEVE` 得到的内容：`data`、`rtransid`、`rtermid`、`queue`。没有时为 `[]` |
| `transactions` | `START` 或 CSPG 的链接请求启动的每个事务的程序，例如 `CU09 = "INQ2"`。`cobaltite.toml` 中 `[cics.transactions]` 和 `--transaction` 给出的也会加入，但描述中已有的事务以描述为准 |
| `assign` | `ASSIGN` 按其选项给出的内容：`APPLID = "PROD"`。`CWALENG` 和 `TWALENG` 也是 `ADDRESS CWA` 和 `TWA` 所给区域的长度 |
| `tctua` | TCTUA 的字符，供 `ADDRESS TCTUA` 使用；没有 TCTUA 时不写它，而在 `assign` 中写 `TCTUALENG = 0` |
| `load` | `LOAD` 按程序名给出的内容：`TABLE1 = "..."` |
| `templates` | `DOCUMENT CREATE` 和 `INSERT` 的 `TEMPLATE` 所用的文档模板，按名称给出：`GREET = "Hello, &WHO;!"` |
| `web` | 作为 HTTP 服务器的 CICS 收到的请求，由第一个任务得到：`method`、`path`、`version`（如 `"HTTP/1.1"`）、`scheme`（`"http"` 或 `"https"`）、`host`，以及可选的 `port`、`query`（转义形式）、`headers`（如 `[{ name = "Accept", value = "text/html" }]`）和 `body`；USER 协议的消息则写 `user = true` 和 `body` |
| `mapsets` | BMS 映像集，按名称给出：其宏文件的路径（从描述所在的文件夹算起），如 `S = "s.bms"`，或带有宏的 `{ path = "..." }` 或 `{ source = "..." }`，宏不是 UTF-8 时都加上 `encoding`（见 [映像集的编码](#映像集的编码)）。对这些映像集的 `SEND MAP` 会生成屏幕，见 [BMS 映像集](#bms-映像集) |
| `screen` | 终端的行数和列数，即其 `DEFINE TYPETERM` 的 DEFSCREEN；没有时为 `[24, 80]`，与该页面一致（HRMTRHCSDS08） |
| `page` | `ACCUM` 的页面大小，即同一定义的 PAGESIZE，没有时也为 `[24, 80]` |
| `paging` | 用于 `PAGING`：`retrieve` 和 `purge` 是 CSPG 请求的代码，即 SIT 的 PGRET 和 PGPURGE，它们没有默认值（dfha2_sitparm_descriptions），例如 `"P/"` 和 `"T/"`；`chain` 和 `copy` 是区域有 PGCHAIN 和 PGCOPY 时它们的代码，规则与 PGRET 相同（dfha2_pgchain、dfha2_pgcopy）；`ati` 表示终端是否有 ATI，有 ATI 时 CSPG 在任务结束时自行启动（dfhp320）。请求是 `input` 中带 `text` 的输入 |
| `systems` | `SYSID` 可以指明的远程系统，写作带 `name` 的 `[[cics.systems]]`，以及命令被传送过去的它们自己的 `files`、`ts` 和 `td`，链路停用的系统写 `out-of-service = true`，见[功能传送](#function-shipping)；对这些和本地系统（`assign` 的 `SYSID`）以外名字的命令以 `SYSIDERR` 结束，见[下文](#five-options-of-enterprise-developer) |
| `conditions` | 以某个条件结束的命令，见下文 |

如果程序改变文件和队列然后使用 `SYNCPOINT ROLLBACK`，它们还需要 `recoverable = true` 或 `false`。

```toml
[[cics.conditions]]
command = "READ FILE('CUST') ..."     # `...` stands for anything, as for SQL
condition = "NOTOPEN"
resp2 = 60                            # only needed if the program looks at it
repeat = true                         # each time, not only once
```

这样的命令不做其他任何事。`LINK`、`XCTL` 或 `CALL` 启动的程序如果在给定的源程序中，就会被执行。否则由 `[[calls]]` [说明](../using/input/README.md#调用)它做什么；使用 `missing = true` 时出现 `PGMIDERR`。

## 写出的内容

写入、发送、启动或返回某些东西的命令写成一行，带有其选项的值。映像在其下方列出不是 `LOW-VALUES` 的字段：

```
EXEC CICS SEND MAP('M1') MAPSET('S') CURSOR ERASE
    NAMEL = -0001
    NAMEO = 'SMITH'
EXEC CICS RETURN TRANSID('CU01') COMMAREA('0042')
```

有映像集的宏时，`SEND MAP` 改为按操作员所见显示屏幕：有内容的行，从 1 开始编号，属性字节、空值和 `DRK` 字段显示为空白，最后是光标的位置：

```
EXEC CICS SEND MAP('M1') MAPSET('S') ERASE
    01| Name: Bob
    02|       here
    cursor 01,08
```

## 命令

| | 状态 |
| --- | --- |
| EIB、`DFHCOMMAREA`、`DFHRESP`、`DFHVALUE` | ✔ 不含用于 APPC 的字段，例如 `EIBSIG` |
| `RESP`、`RESP2`、`NOHANDLE`、`HANDLE CONDITION`、`IGNORE CONDITION`、`HANDLE AID`、`PUSH HANDLE`、`POP HANDLE` | ✔ |
| `ABEND`、`HANDLE ABEND` | ✔ |
| `LINK`、`XCTL`、`RETURN` | ✔ 支持 `COMMAREA` 或 `CHANNEL`（不能同时使用），不支持到其他系统 |
| `READ`、`WRITE`、`REWRITE`、`DELETE`、`UNLOCK`、`STARTBR`、`READNEXT`、`READPREV`、`RESETBR`、`ENDBR` | ✔ 用于按键排序的文件、使用 `RRN` 的相对记录文件，以及使用 `RBA` 或 `XRBA` 的按输入顺序的文件，对后者 `WRITE` 取 `new-rbas` 的下一个地址；`TOKEN` 可用于 `READ`、`REWRITE`、`DELETE` 和 `UNLOCK`，也可用于带 `rls = true` 的文件的 `READNEXT` 和 `READPREV`（没有它时是 `INVREQ` 54）。`DATASET` 即 `FILE`：“supported by the translator as a synonym for FILE”（系统编程参考的 SET FILE） |
| 用于 `TS` 和 `TD` 的 `READQ`、`WRITEQ`、`DELETEQ` | ✔ 也支持 `READQ` 的 `SET` |
| `SEND` 和 `RECEIVE`，也包括 `TEXT`、`MAP` 和 `CONTROL` | ✔ 描述中有映像集的宏时，`SEND MAP` 据此生成屏幕（[BMS 映像集](#bms-映像集)），否则映像在屏幕上的样子是未知的；映像的 `ACCUM` 和 `PAGING` 只在有宏时支持；`PURGE MESSAGE` |
| `START`、`RETRIEVE` | ✔ 也支持 `START CHANNEL`，不支持 `RETRIEVE SET`；如果 `transactions` 中有其程序且该程序在源程序之中，该任务在当前任务之后执行 |
| `ASKTIME`、`FORMATTIME`、`DELAY` | ✔ 不支持 `DATESTRING` 和 `DAYCOUNT` |
| `CANCEL` | ✔ `START` 的 `REQID` |
| `LOAD`、`RELEASE` | ✔ 描述中 `load` 的内容，不支持 `ENTRY` |
| `SPOOLOPEN OUTPUT`、`SPOOLWRITE`、`SPOOLCLOSE` | ✔ 不支持 `OUTDESCR`；不支持 `SPOOLOPEN INPUT` 和 `SPOOLREAD`，Enterprise Developer 也不支持它们（HRRHCAPIAS1Y、AS28） |
| `DOCUMENT CREATE`、`INSERT`、`SET`、`RETRIEVE`、`DELETE` | ✔ 支持模板和符号；不支持 `DOCSIZE`、代码页，以及不带 `DATAONLY` 的 `RETRIEVE`（HRRHCAPIAD1C 至 AD1G） |
| `WEB EXTRACT`、`READ`、`STARTBROWSE`、`READNEXT`、`ENDBROWSE`、`RECEIVE`、`SEND`、`WRITE HTTPHEADER`、`RETRIEVE`、`PARSE URL` | ✔ 作为 HTTP 服务器的 CICS；不支持作为 HTTP 客户端的命令和选项、代码页转换、`DOCSTATUS` 以及 multipart/form-data 的表单（HRRHCAPIAW0A 至 AW0W、HRRHCAPISE0I） |
| `SYNCPOINT`、`ENQ`、`DEQ`、`ASSIGN` | ✔ |
| `GETMAIN`、`FREEMAIN` | ✔ |
| `ADDRESS` | ✔ 不支持 `ACEE` |
| 通道的 `PUT`、`GET`、`MOVE`、`DELETE CONTAINER` | ✔ 不做转换（UTF-16 的 CCSID 1200、1201 和 1202 之间除外）：支持 `FROMCCSID`、`INTOCCSID`、`FROMCODEPAGE`、`INTOCODEPAGE`、`CONVERTST(NOCONVERT)` 和 `CCSID`，不支持 `PREPEND`（[容器的转换](#conversion-of-containers)） |
| `DELETE CHANNEL`、浏览容器、BTS 的容器，以及所有其他命令 | ✘ |

不支持的命令和选项在执行任何东西之前按名字被拒绝（报错）。翻译为 Java 会拒绝（报错）`EXEC CICS`。

## 翻译器选项

CICS 翻译器的选项，凡是改变程序行为的都会照做，在这里属于这一类的是 `LINKAGE` 和 `NOLINKAGE`、`NOLENGTH`，以及 `CICSECM` 的 `FUNCTION`。其他会改变程序行为的选项都被拒绝（报错），并各自注明页码。只影响列表、消息或 EDF 的选项没有效果。

选项写在哪里：

- IBM：独立翻译器用 `CBL XOPTS(...)`，集成翻译器用 `CBL CICS('...')`。集成翻译器不接受 `XOPTS`（CICS TS 5.3 Application Programming Guide SC34-7401-00，第 79-80、95 页）。两种写法接受同样的选项；同一选项给出多次时，以最后一个为准（第 96 页）。
- Micro Focus：Enterprise Developer 的指令 `CICSECM(...)`，只能来自源代码之外（`cobol.dir`、`--directives`、项目的 `directives`）。写在 `$SET` 中会被拒绝（报错），因为它的页面写着“$SET: なし”（Enterprise Developer 11.0 的 HRCDRHCDIR9K）。`NOCICSECM` 是默认值；之后从源代码之外再给出它，会撤销先前的 `CICSECM(LINKAGE=NO)`（例如来自 `cobol.dir` 的）。
- 无论给出哪一种，`EXEC CICS` 都会执行；不给也照样执行，就像没有编译选项 `CICS` 时一样。
- IBM 的 `CICS('NOLINKAGE')` 后面跟着 `NOCICS` 时，`NOLINKAGE` 保留。用 `NOCICS` 时，编译器诊断并丢弃 CICS 语句，不运行集成翻译器（Enterprise COBOL 6.4 Programming Guide SC27-8714-03，第 352、499 页），所以这些子选项实际无处可去。Cobaltite 照样执行 `EXEC CICS`，就像独立翻译器已按给出的选项运行过一样。手册没有说 `NOCICS` 会丢弃先前给出的子选项。

| 选项 | 这里 |
| --- | --- |
| `LINKAGE`、`LIN`（第 89 页）；`LINKAGE=YES`、`LINK=Y`（HRCORHCPRE04） | ✔ 默认：EIB 的名字可用，`DFHCOMMAREA` 是第一个参数 |
| `NOLINKAGE`（第 91 页）；`LINKAGE=NO`、`LINK=N`（HRCORHCPRE04） | ✔ 翻译器既不声明 EIB，也不声明 `DFHCOMMAREA`。程序自己声明记录，用 `ADDRESS EIB` 和 `ADDRESS COMMAREA` 取得它们 |
| `LENGTH`（第 89 页） | ✔ 默认值：省略了 `LENGTH` 的命令取其数据区的长度 |
| `NOLENGTH`（第 91 页） | ✔ 省略了 `LENGTH` 且带有数据区的命令被拒绝（报错），见[下文](#nolength) |
| `FUNCTION=NOOP`（HRCORHCPRE02） | ✔ Enterprise Developer 不支持的命令被当作注释，什么也不做，见[下文](#cicsecm-的-function-和-option) |
| `FUNCTION=ABEND`（HRCORHCPRE02）；异常终止码 `FUNC`（HCOMCMDEVES009） | ✔ Enterprise Developer 不支持的命令在执行时以 `FUNC` 异常终止 |
| `OPTION=NOOP`、`IGNORE`、`ABEND`（HRCORHCPRE05） | ✔ 接受，没有效果：没有页面列出它所涉及的受支持命令的选项，页面没有列出的选项对 Micro Focus 被拒绝（报错），见[下文](#cicsecm-的-function-和-option) |
| `DLI`（第 87 页）；`EXECDLI`（GUID-32A6B455） | ✔ 有没有它们，`EXEC DLI` 都会执行 |
| `SP`、`FEPI`（第 88、94 页） | ✔ 没有效果：它们只是让翻译器接受系统命令和 FEPI 命令，而这些命令在这里本来就会被拒绝（报错） |
| `HIDE=nnnn`、`SEVERITY=nnnnX`（HRCORHCPRE03、HRCORHCPRE06） | ✔ 没有效果：它们只改变消息，预处理器拒绝的东西在这里本来就会被拒绝（报错） |
| `APOST`、`QUOTE`、`CBLCARD`、`COBOL2`、`COBOL3`、`DEBUG`、`EDF`、`FLAG`、`LINECOUNT`、`NATLANG`、`NUM`、`OPTIONS`、`SEQ`、`SOURCE`、`SPACE`、`SPIE`、`VBREF`、`XREF`，以及它们的缩写和手册给出的 `NO` 形式（第 86-94 页）；`EXCI=NO` | ✔ 没有效果 |
| `OPT`、`NOOPT`：5.3 的手册中没有，见 CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1，1991，第 15 页） | ✔ 没有效果：`OPT` 只让翻译器为 EIB 和 `DFHCOMMAREA` 生成 `SERVICE RELOAD` 语句，供优化编译器使用 |
| `SYSEIB`（第 94 页） | ✘ 命令不会更新程序的 EIB，且表现得如同指定了 `NOHANDLE` |
| `EXCI`（第 88 页）；`EXCI=YES`（HRCORHCPRE07） | ✘ External CICS Interface 的命令，用于批处理程序 |
| `CPSM`（第 87 页） | ✘ `EXEC CPSM` |
| 用于其他语言的选项（`GRAPHIC`、`MARGINS`、`LEASM`、`PROLOG`、`GDS`）、`DBCS`，以及页面上没有的名字 | ✘ |

`NOLINKAGE` 和 `LINKAGE=NO` 的要求：

- 程序没有声明的 EIB 名字（例如 `EIBCALEN`）会被拒绝（报错），因为这时翻译器不声明它。
- 有参数的程序在被 CICS 进入时会被拒绝（报错）：作为事务的程序、通过 `LINK` 或通过 `XCTL`。这时 CICS 把 EIB 和 COMMAREA 作为它的前两个参数传入（第 89、91 页），而 Cobaltite 不这样做。程序可以用 `ADDRESS EIB` 和 `ADDRESS COMMAREA` 取得它们。
- 通过 `CALL` 到达的程序原样得到调用者的实参，因为翻译器没有往它的 `USING` 短语里添加任何东西。
- 在数据流（调用图及其发现）中，头部的 `USING DFHEIBLK DFHCOMMAREA` 让 `LINK` 的 COMMAREA 进入第二个参数 `DFHCOMMAREA`。头部没有它的程序什么也得不到。

程序通过自己的记录读取 EIB 的哪些部分，按其在 EIB 中的位置判定，而不是按名字；`LINKAGE` 和 `NOLINKAGE` 都是如此。输入描述必须给出这些字段，和 EIB 的名字一样。

- LINKAGE SECTION 的记录通过 `ADDRESS EIB(ADDRESS OF record)`，或者先 `ADDRESS EIB(pointer)` 再 `SET ADDRESS OF record TO pointer`，得到 EIB 的地址（CICS TS 5.3 Application Programming Reference SC34-7402-00，第 38-39 页）。
- 这种记录中的每个名字，使用其字节所覆盖的 EIB 字段；在表中则是整个表所覆盖的字段。
- 以下情况会被拒绝（报错），因为无法判定读取了哪些字段：指针有其他用法（被移动、传递、比较；在 LINKAGE SECTION 中、GLOBAL 或 EXTERNAL），包括通过重定义它的项目使用，这种记录的 `ADDRESS OF` 有其他用法，这种记录是 GLOBAL 或 EXTERNAL，以及翻译器的 `DFHEIBLK` 作为整体出现在 `CALL` 按 BY REFERENCE 传递的实参以外的地方。
- 作为 `CALL` 按 BY REFERENCE 传递的实参得到 EIB 或其中某个字段的程序，在调用时检查：它通过该参数读取的部分按其在 EIB 中的位置判定，必须由输入描述给出。对使用 `NOLINKAGE` 且有自己的 `DFHEIBLK` 的 CICS 程序，以及不是 CICS 程序的程序，都是如此。
  - 整个 EIB：`USING DFHEIBLK`，或从首字节起覆盖在 EIB 上的记录。
  - 一个字段，或从某个字段开头开始的片段：`USING EIBTRNID`、`DFHEIBLK(9:4)`。其字节从该字段起计算，所以比该字段长的参数还需要其后的字段（从 `EIBTRNID` 起 8 个字节还需要 `EIBTASKN`）。
  - 在调用时拒绝（报错）：不从字段开头开始的片段，例如 `DFHEIBLK(10:3)` 或 `EIBTRNID(2:3)`，前提是程序通过该参数读取的字节已知。无法判定时（见下一项），这种片段不会被拒绝，而是需要全部字段。
  - 无法判定读取了什么时，不论实参从哪里开始，都需要 EIB 的全部字段：GLOBAL 参数，因为它包含的程序也会读取它；以及程序取其地址的参数，因为从那里也能到达它之前的字段（从 `EIBTRNID` 起 `SET ... DOWN BY 8` 就是 `EIBTIME`）。下标和引用修改不会超出其项目，因为它们总是被检查。
- 在运行时拒绝（报错）：按 BY REFERENCE 把 EIB、其字段或其任何片段传给不是本次运行中程序的例程，或传给方法。无法判定那里读取了什么，因此需要全部字段，而有些字段永远未知（APPC 用的字段，例如 `EIBATT`）。
  - 对 DL/I（`CBLTDLI`、`AIBTDLI`）、Pro*COBOL 的 SQLLIB 或单元测试例程的 `CALL`，名字在字面量中或在项目中都一样；把得到 EIB 的参数再传下去也一样。
  - 带这种实参的 `INVOKE`，在查找方法之前拒绝。`INVOKE` 中作为整体的 `DFHEIBLK` 在运行前就被拒绝（见上文）。
  - 不拒绝：BY CONTENT 和 BY VALUE，因为例程得到的是副本，调用方对字段的使用按它自己的使用检查；对什么也不是的名字（`missing = true`）的 `CALL`，它什么也不读，转到 `ON EXCEPTION`；没有 CICS 的运行。
  - 同样不拒绝：通过 `CALL`、`LINK` 或 `XCTL` 调用输入描述所描述的例程。它只设置项目，不读取任何实参，因此不需要 EIB 的任何字段：`CALL 'SUB' USING DFHEIBLK DFHCOMMAREA` 的替身可以运行。
  - 在运行前拒绝（报错）：作为值传递的 EIB 地址。任何地方的 EIB 字段的 `ADDRESS OF`（`BY VALUE ADDRESS OF EIBTRNID`）；按 BY REFERENCE 或 BY VALUE 传递来自 `ADDRESS EIB` 的指针，以及得到 EIB 地址的记录的 `ADDRESS OF`，与上文关于记录的一项相同。

测试：`crates/cobaltite-rules/tests/cics_translator.rs`（每个选项）、`crates/cobaltite-interp/tests/cics_options.rs`（`LINKAGE`、`NOLINKAGE`、`DLI` 和 `EXECDLI` 对程序的作用，`NOLINKAGE` 下的 `CALL`、`LINK` 和 `XCTL`，程序自己覆盖在 EIB 上的记录，以及传到运行之外的 EIB）、`crates/cobaltite-semantics/tests/calls.rs`（`commareas_with_nolinkage_apg_page_91_hrcorhcpre04`），以及编译后与 run 对照的 `apps/cobaltite-cli/tests/compile/cics-nolinkage-mf.cbl`、`cics-eib-argument-mf.cbl`、`cics-eib-field-mf.cbl`、`cics-eib-inside-mf.cbl`、`cics-eib-down-mf.cbl`、`cics-eib-before-mf.cbl`、`cics-eib-outside-mf.cbl`、`cics-eib-on-mf.cbl`、`cics-eib-unit-mf.cbl`、`cics-eib-sqllib-mf.cbl`、`cics-eib-invoke-mf.cbl` 和 `cics-eib-xctl-mf.cbl`。

### NOLENGTH

使用 `NOLENGTH` 时，省略了 `LENGTH` 且带有数据区的命令被拒绝（报错），因为 CICS 得不到长度。带有 `LENGTH` 的命令和没有数据区的命令，与默认的 `LENGTH` 一样执行。

- `NOLENGTH` "instructs the translator not to generate a default length if the LENGTH option is omitted"（CICS TS 5.3 Application Programming Guide SC34-7401-00，第 91 页）。
- 翻译器 "defaults certain lengths, if the NOLENGTH translator option is not specified. This means they are optional in programs that specify data areas. In C, all LENGTH options must be specified"（Application Programming Reference SC34-7402-00，第 10 页）。
- 数据区是 `FROM`、`INTO`、`COMMAREA`、`BINARY`、`VALUE`、`SYMBOLLIST`、`STATUSTEXT`、`HTTPHEADER`、`FORMFIELD` 和 `QUERYPARM`，各自带有其页面上的长度选项：一般是 `LENGTH` 或 `FLENGTH`；`WEB` 命令中 `FROM` 用 `FROMLENGTH`，`STATUSTEXT` 用 `STATUSLEN`（或 `LENGTH`），`VALUE` 用 `VALUELENGTH`，`HTTPHEADER`、`FORMFIELD` 和 `QUERYPARM` 用 `NAMELENGTH`；`DOCUMENT CREATE` 的 `SYMBOLLIST` 用 `LISTLENGTH`。`SEND TEXT` 的 `TEXT` 是命令中的词，不是数据区。
- 没有 `LENGTH` 时，`ENQ` 和 `DEQ` 的 `RESOURCE` 是该区的地址（APR 第 200 页），所以这两个命令不被拒绝。
- 没有 `LENGTH` 的容器命令省略 `FLENGTH` 时也被拒绝（报错）：页面只说 "certain lengths"，没有说 `NOLENGTH` 时翻译器是否生成 `FLENGTH`。
- 没有 `FROM`、`MAPONLY` 和 `LENGTH` 的 `SEND MAP` 也被拒绝（报错）：这时数据区 "defaults to the name of the map suffixed with an O"（APR，`SEND MAP`），没有页面说明 `NOLENGTH` 时翻译器是否生成它的长度。
- 测试：`nolength_apg_page_91_apr_page_10`、`length_and_nolength_cics_ts_apg_pages_89_91_96`。

### CICSECM 的 FUNCTION 和 OPTION

`CICSECM` 的 `FUNCTION` 和 `OPTION` 决定 Enterprise Developer 的预处理器不支持的命令和选项如何处理。`FUNCTION=NOOP` 和 `FUNCTION=ABEND` 照做。`OPTION` 被接受，但在这里不改变任何东西，因为它可能涉及的选项无论如何都被拒绝（报错）。

- `FUNCTION=NOOP` 把不支持的函数"当作注释"，"コメントとして扱う"（HRCORHCPRE02）：在这里什么也不做。
  - 不支持的命令是 [cics-support.tsv](../../../reference/README.md) 中标为 "command not supported" 的 237 个，例如 `ROUTE`（HRRHCAPIAR0Q）、`DELETE COUNTER`（HRRHCAPIAD0C）以及 GUID-8E9BC9BF 中的 SPI 命令。
  - Enterprise Developer 支持而 Cobaltite 不执行的命令，例如 `INQUIRE FILE`（HRRHCAPISI0R），仍被拒绝。
- `FUNCTION=ABEND` 使不支持的函数在运行时异常终止，"実行時に異常終了する"（HRCORHCPRE02），异常终止码为 `FUNC`："サポートされていない CICS API 関数を要求すると、FUNC 異常終了コードが発行されます"（Enterprise Developer 11.0 的 HCOMCMDEVES009）。这里在执行该命令时像 `ABEND ABCODE('FUNC')` 一样异常终止；`RESP` 和 `NOHANDLE` 不能阻止异常终止。
- `OPTION=NOOP`、`IGNORE` 和 `ABEND` 作用于预处理器不支持的选项；没有 `OPTION` 时，这样的选项是编译错误（HRCORHCPRE05）。它的消息区分三类选项：
  - "option is ignored"（COBEC0019I、COBEC1214I）：无论有没有 `OPTION` 都当作注释。这些是 cics-support.tsv 中标为 構文チェック 的选项，在这里也什么都不做。
  - "option not supported"（COBEC0020W、COBEC1213E）：按 `OPTION` 成为注释、异常终止或 no-op。cics-support.tsv 中没有这样标记的选项行；構文許容 只出现在不支持的命令的选项上。
  - "is not a valid option"（COBEC0021E、COBEC1210E）：错误。
- 所以没有哪一页列出受 `OPTION` 支配的、受支持命令的选项。Cobaltite 执行但该命令页面没有列出的选项（见[下文](#micro-focus-的-enterprise-developer)）要么无效，要么不受支持，没有页面说明是哪一种。因此对 Micro Focus，无论有没有 `OPTION` 都拒绝（报错）它们：`DEQ` 的 `UOW`（HRRHCAPIAD0K）、`GET CONTAINER` 的 `BYTEOFFSET`（HRRHCAPIAG0F）、`GETMAIN` 的 `EXECUTABLE`（HRRHCAPIAG0I）、`READNEXT`、`READPREV` 和 `REWRITE` 的 `NOSUSPEND`（HRRHCAPIAR02、HRRHCAPIAR03、HRRHCAPIAR0P）。对 IBM 按 CICS 的 API 参考处理。
- 后面的 `CICSECM` 保留它没有设置的项；`NOCICSECM` 恢复默认值。
- 测试：`cicsecm_function_hrcorhcpre02_hcomcmdeves009`、`unlisted_options_cobec1210_cobec1213_hrcorhcpre05`、`cicsecm_function_and_option_hrcorhcpre02_05`。

## 工作原理

#### 程序与条件

- 任务有一个 EIB。在 `LINK` 之后，程序重新拥有自己的 `EIBCALEN`。
- 命令中放不进 8 字节的数字，例如 `LENGTH(18446744073709551616)`，如果由字面量和常量用 `+`、`-`、`*` 构成，则在运行之前被拒绝。其他情况下，程序在该命令处结束。命令的数字中不支持 `/`，在运行之前被拒绝。
- 每个 `LINK` 和 `XCTL` 得到一个带新存储的程序。`CALL` 启动的程序保持其存储，与没有 CICS 时相同。如果它也有 `EXEC CICS`，则调用它时必须先传 `DFHEIBLK` 和 `DFHCOMMAREA`，因为翻译器需要这样。
- 程序所处理的条件不适用于它所调用的程序，与 `CBLPSHPOP(ON)` 相同。如果被包含的程序有一个只由其外层程序处理的条件，则被拒绝（报错）。
- 未被处理的条件以其异常终止码结束任务，例如 `NOTFND` 对应 `AEIM`。这种情况和 `ABEND` 都转到该程序的 `HANDLE ABEND LABEL`，或用 `LINK` 启动它的那些程序的 `HANDLE ABEND LABEL`。COBOL 本身的错误，例如不是数字的数字项，与没有 CICS 时一样结束程序，不会转到那里。
- 默认动作为继续执行的条件：`EOC`、`RDATT`、`WRBRK`、`RETPAGE`、`EXPIRED`，以及 `OVERFLOW`、`SIGNAL`、`SESSBUSY`、`SYSBUSY`、`RTEFAIL`、`RTESOME`（CICS TS 5.3 API 参考）。`ENDINPT` 以 `AEIH`、`NOTALLOC` 以 `AEYY` 结束任务，依据 CICS/MVS 2.1.2 Messages and Codes（SC33-0514-2，1991）第 232 页。没有任何页面给出默认动作的条件被拒绝，即点 `UCI010`（[证据](../evidence/cics-mq.md#cics-and-dli-points-no-manual-settles)）。
- `HANDLE ABEND PROGRAM` 在发出它的程序所在的层级上运行该程序（它必须在源代码中），使用该层级的 COMMAREA 和通道，依据 CICS 的“How it works: Abend exit code”（dfht2c00140）和“Creating a program-level abend program or routine”（dfhp3mh）。
  - 出口在该程序运行前就被停用，所以其中的异常终止转到上面层级的出口。
  - 它的 `RETURN` 回到上一层级 `LINK` 之后；在最高层级则正常结束任务。
- `HANDLE ABEND CANCEL`（以及单独的 `HANDLE ABEND`）使该程序的出口停用；`HANDLE ABEND RESET` 使它重新生效，在异常终止已转到该出口之后，以及在 `HANDLE ABEND PROGRAM` 指定的程序中也是如此（SC34-7402-00 第 315 页，SC34-7401-00 第 372 页；示例见[指南](../using/input/README.md#cics)）。两者只针对发出它的程序的出口，不针对其他层级的出口。

#### 时间与任务

- `DELAY` 不等待：所描述的时间继续流逝。带 `TIME` 或 `UNTIL` 时，时间推进到那个时刻，依据编程指南的“Expiration times”（dfhp3mq）：
  - 该时刻在当前时间之前的那个午夜之后；
  - 但若它在当前时间之前六小时以内（即使在那个午夜之前），则已到期，`DELAY` 引发 `EXPIRED`，程序不处理时忽略；
  - 更早的时刻是第二天的；
  - 恰好在当前时间之前六小时的时刻会被拒绝，因为该页只说“within the previous six hours”。
- 如果 `transactions` 指明了事务的程序，且该程序在源程序之中，`START` 启动的任务在当前任务结束后执行；否则与 `RETURN TRANSID` 一样只是写出。CSPG 的链接请求也会启动事务（见下文 BMS），它排在这些任务之前。
- 同一时刻只有一个任务。下一个任务是按 `INTERVAL`、`AFTER`、`TIME` 或 `AT` 最早到期的那个，同时到期的则是最先启动的那个。
  - API 参考把这类任务何时、按什么顺序执行留给了 CICS：这个顺序是 Cobaltite 自己的选择。
  - 所描述的时间会推进到该任务到期之时。
  - `TIME` 和 `AT` 与 `DELAY` 的处理相同：已到期的时刻使任务立即启动。
- 每个任务有自己的 EIB，其 `EIBTRNID` 和 `EIBTRMID` 来自 `START`；`EIBTASKN`、`EIBAID` 和 `EIBCPOSN` 未知。
  - 它的 `RETRIEVE` 得到一次 `START` 给出的内容，之后是 `ENDDATA`；`ASSIGN STARTCODE` 给出 `S`，有 `FROM` 时给出 `SD`。
  - 它得到 `START` 时通道的一份副本，此时 `RETRIEVE` 和 `ASSIGN STARTCODE` 会被拒绝。
  - 有 `TERMID` 时它的 `RECEIVE` 得到下一个 `input`；没有时 `SEND` 和 `RECEIVE` 会被拒绝。
  - `SYNCPOINT ROLLBACK` 会取消在它之前由 `START PROTECT` 启动的任务。
  - 任务的结束是一个同步点。未被处理的异常终止会结束整个运行，尚未执行的任务也随之不再执行。
- `CANCEL REQID` 去掉 `START` 启动的任务，如同没有过那个 `START`；只是写出的 `START` 则通过也写出 `CANCEL` 来取消。没有 `START` 再有该 `REQID` 时为 `NOTFND`。以下情况会被拒绝：
  - 没有 `REQID`（那是用于 `POST` 的）；
  - `START PROTECT` 尚未提交，因为 API 参考只说提交后 `CANCEL` 才取消它；
  - 有多个 `START` 带同一 `REQID`，因为 API 参考说它应当唯一。

#### 存储与通道

- `LOAD` 给出描述中 `load` 为该程序所写内容的一份副本，任务中对它的下一次 `LOAD` 给出同一份副本。
  - 没有 `HOLD` 时它在任务结束时释放；有 `HOLD` 时下一个任务得到它在那时的样子。
  - 对未装入的内容执行 `RELEASE` 为 `INVREQ`，`RESP2` 为 6；对程序自身为 5。
  - 对源程序中的程序执行 `LOAD` 会被拒绝，因为不知道其装入模块的内容；`ENTRY` 也会被拒绝，因为其第一位取决于所装入内容的 `AMODE`。
- `READQ TS` 和 `READQ TD` 的 `SET` 给出存有数据的 CICS 存储。存储消失之后使用它的程序会失败：
  - `READQ TS` 的存储在下一个 `READQ TS` 时消失（“valid until the next READQ TS command”）；
  - `READQ TD` 的存储在下一个用于暂时数据队列的命令时消失（“retained until another transient data command is executed”）。
  - `LENGTH` 得到长度；`READQ TS` 需要它，`READQ TD` 则拒绝它，因为 API 参考只说明了带 `INTO` 时 `LENGTH` 的含义。
- `RETRIEVE SET` 会被拒绝，因为没有任何资料说明它所指向的存储有效到何时：
  - CICS TS 3.1、3.2、4.1、4.2、5.2、5.5、5.6 和 6.x 的 API 参考“RETRIEVE”页只说明 `START` 的数据何时释放；
  - 3.2、4.1、4.2 和 5.2 的编程指南（publibfp.dhe.ibm.com 上的 PDF SC34-6434、6818、6819、7022、7023、7158、7159、7266 和 7267）也没有说明；
  - 网上搜索找到的 TXSeries 9.1 的 INTO and SET 页（[查找记录](#search-retrieve-set)）说“the minimum life of a SET buffer varies from command to command and is documented with each command”，而 `RETRIEVE` 没有写。
- `READ` 的 `SET` 在对该文件的下一个 `READ` 时消失，在对它的 `REWRITE`、`DELETE` 或 `UNLOCK` 之后消失，带 `UPDATE` 时在 `SYNCPOINT` 之后也消失（“valid until the next READ command for the same file or until completion of a corresponding REWRITE, DELETE, or UNLOCK command or a SYNCPOINT in the case of READ UPDATE SET”）。
- `READNEXT` 和 `READPREV` 的 `SET` 在该浏览中下一个带 `SET` 的这两种命令时消失，在 `ENDBR` 或 `SYNCPOINT` 之后也消失。`LENGTH` 得到长度，不是必需的。
- 程序可以使用启动它时传入的当前通道、它自己的链接层建立的通道，以及 `DFHTRANSACTION`。链接层建立的通道在该层结束后即不复存在。
  - `LINK` 传递的是通道本身，因此调用它的程序能看到其中的改动；`RETURN TRANSID` 和 `START` 在命令下方写出其容器。
  - 字符容器的 CCSID 是其第一次 `PUT` 的 `FROMCCSID` 或“the CCSID of the region”，`GET` 以 `INTOCCSID` 或区域的 CCSID 给出数据（PUT CONTAINER dfhp4_putcontainerchannel、GET CONTAINER dfhp4_getcontainerchannel）。
  - 代码页是 IANA 名字或 CCSID；CCSID 会改变的数据被拒绝（1200、1201 和 1202 之间除外），因为 CICS 用它自己的表和“the z/OS conversion services”（dfhp3_dcprep）转换，而没有页面给出它们；见[容器的转换](#conversion-of-containers)。
  - 带 `BYTEOFFSET` 且剩余数据多于可容纳空间的 `GET CONTAINER` 会被拒绝，因为 API 参考没有说明这是否为 `LENGERR`。
  - `check` 把容器与得到它的程序以及这些程序再传给的程序相比较。通道必须由字面量、值已知的数据项，或在该命令之前只由 `ASSIGN CHANNEL` 设置的数据项指明：后者就是当前通道，即程序被启动时所带的通道。
    - “A program's current channel is the channel - if there is one - with which it was invoked”，并且在这次调用中“does not change”（“The current channel”，dfhp3_ch_curif）。
    - `ASSIGN CHANNEL`“Returns the 16-character name of the current channel of the program, if one exists; otherwise blanks”（ASSIGN，dfhp4_assign；“Discovering which containers were passed to a program”，dfhp3_ch_whichcon）。短于 16 个字符的数据项不予采用。
    - 不比较：在该命令处仍可能有其他值的数据项，以及程序放入自己当前通道的容器，其名字只有调用者知道。
    - 测试：`cobaltite-semantics` 的 `containers_passed_on_in_the_current_channel`。
- `GETMAIN` 得到的存储一直保留到 `FREEMAIN` 或任务结束，在得到它的程序结束后也是如此。
  - 其长度与 CICS 一样向上取整为 16 的倍数。没有 `INITIMG` 时其中为零（CICS 未规定其内容）。
  - 由于不知道 CICS 存储的上限，可能没有足够空间的 `GETMAIN` 会被拒绝，对已归还的存储执行 `FREEMAIN` 也会被拒绝。
- 工作区：
  - `ADDRESS CWA` 给出 `assign` 中 `CWALENG` 个字节，开始时为零（系统初始化参数 `WRKAREA`：“initially set to binary zeros”），并从一个任务保留到下一个任务，因为 CWA 与 CICS 同在。
  - `ADDRESS TWA` 给出 `TWALENG` 个字节，每个任务开始时为零（“Transaction work area (TWA)”：“initialized to binary zeroes”）。
  - `ADDRESS TCTUA` 给出描述中的 `tctua`，因为 CICS 没有哪一页说明 TCTUA 开始时的内容；由 `START` 启动且没有 `TERMID` 的任务没有 TCTUA，有 `TERMID` 时会被拒绝，因为描述只有第一个任务的 TCTUA。
  - 长度为 0 时给出 API 参考中的“the null value, X'FF000000'”。

#### 浏览

页码取自 API 参考 5.3（SC34-7402-00），“指南”是 Application Programming Guide 5.3（SC34-7401-00）。

- `READNEXT` 从上一条记录之后继续。`RIDFLD` 改变时，浏览从新的位置重新开始；在通用键浏览中，只有当前键长度之内的字节改变才算（第 460 页）。
- 通用键浏览中 `READNEXT` 的 `KEYLENGTH`：别的长度从此成为当前长度，并使浏览重新开始；0 每次都从第一条记录开始；完整长度不改变任何东西（第 459-460 页）。大于完整长度是 `INVREQ` 25，小于 0 是 `INVREQ` 42（第 464 页）。通用键浏览的 `READPREV` 是 `INVREQ` 24（第 474 页）。
- `STARTBR` 或 `RESETBR` 用 X'FF' 之后，`READPREV` 给出最后一条记录，`READNEXT` 是 `NOTFND` 80（第 457、466 页）。之后才放进 `RIDFLD` 的 X'FF'，对 `READNEXT` 也是 `NOTFND` 80，但没有页面说明这一点。到了浏览的末尾，`READNEXT` 是 `ENDFILE` 90。
- 浏览中出现 `NOTFND` 之后，`RIDFLD` 换成别的键就从那里继续（第 457、468 页）。如果结果取决于 `NOTFND` 之后 CICS 保存的是什么（没有任何页面说明），运行就停止。
- `READNEXT` 或 `READPREV` 的 `ILLOGIC` 结束浏览（第 463、474 页）：下一次是 `INVREQ` 34 或 41，`ENDBR` 是 `INVREQ` 35。`RESETBR` 的 `ILLOGIC` 之后，没有页面说明浏览是否继续，所以对它的每个后续命令都使运行停止，通常要写的 `ENDBR` 也一样；`SYNCPOINT` 和任务结束会结束该浏览。

<a id="browses-which-changed"></a>

#### 会停止或结果与以前的 Cobaltite 不同的浏览和 READ

| 受影响的程序 | 以前的 Cobaltite | 现在 | 怎么办 |
| --- | --- | --- | --- |
| 通用键浏览：在两次 `READNEXT` 之间改变 `RIDFLD` 中通用部分之后的字节，例如对键的其余部分 `MOVE SPACES` | 从改变后的键继续：漏掉记录或重复给出 | 从上一条记录之后继续 | 要从别处开始，就改变通用部分，或用 `RESETBR` |
| 循环中每次都用带 `KEYLENGTH(0)` 的 `READNEXT` | 继续；如果浏览是别的长度则停止 | 每次都从第一条记录开始：这样的循环不会结束 | 第一次 `READNEXT` 之后不再写它 |
| `KEYLENGTH(0)` 之后：`RIDFLD` 的第一个字节改变，或用 `KEYLENGTH(1)` | 从那个键之后继续；`KEYLENGTH(1)` 停止 | 两种页面给出不同记录时停止（`UCI053`） | 用该键做 `RESETBR` |
| `KEYLENGTH(0)` 与 `EQUAL` | 第一条记录 | 停止（`UCI054`） | `GTEQ` |
| `READNEXT` 用别的 `KEYLENGTH` | 停止 | 可以执行，或 `INVREQ` 25、42 | - |
| 按输入顺序的文件：`STARTBR`、`RESETBR` 或改变后的 `RIDFLD` 的地址处没有记录开始，不论有无 `GTEQ` | 下一条记录；在最后一条之后是 `NOTFND` 80 | `ILLOGIC`，`RESP2` 110，异常终止 `AEIU`；`READNEXT` 和 `READPREV` 之后浏览已结束，`RESETBR` 之后对它的每个后续命令都停止（`UCI056`），`ENDBR` 也一样 | 给出某条记录的地址，文件有记录时也可以给 0；测试或处理 `ILLOGIC` |
| 按输入顺序的文件：用这样的地址 `READ` | `NOTFND` 80，异常终止 `AEIM`；带 `GTEQ` 时停止 | `ILLOGIC`，`RESP2` 110；有无 `GTEQ` 相同 | 测试或处理 `ILLOGIC` |
| 没有记录的按输入顺序的文件：在 0 处 `STARTBR` 或 `RESETBR` | `NOTFND` 80，异常终止 `AEIM` | `ILLOGIC`，`RESP2` 110，异常终止 `AEIU` | 测试或处理 `ILLOGIC`：那里没有正确的地址，0 也不是 |
| 浏览中 `NOTFND` 之后，用同样的 `RIDFLD` 或之前的 `RIDFLD` 继续；还有 X'FF' 和 `READNEXT` 之后的 `READPREV`。依次给出一串键中下一个键的程序不受影响 | 像 `NOTFND` 之前那样继续 | 页面没有定下是哪条记录时停止（`UCI056`） | 用该键做 `RESETBR`；X'FF' 之后先用 `READPREV` |
| X'FF' 之后 `READNEXT`：测试或处理 `ENDFILE` | `ENDFILE` 90 | `NOTFND` 80 | 也处理 `NOTFND`，或先用 `READPREV` |
| 带 `RRN` 和 `GTEQ` 的 `READ`，该号码没有记录 | 下一条记录 | `NOTFND` 80 | `STARTBR` 和 `READNEXT` |
| 没有浏览时的 `READPREV`：测试 `RESP2` | 34 | 41 | 测试 41 |
| 通用键浏览中带 `KEYLENGTH` 的 `READPREV` | 停止，或 `INVREQ` 24 | `INVREQ` 24 | - |
| 9 到 16 个字符的临时存储队列名 | 停止 | 可以执行；`EIBRSRCE` 是前 8 个 | - |
| 带 `QUEUE` 的 `START` 之后的 `EIBRSRCE` | 队列 | 事务 | 测试事务 |
| `EIBRCODE`：`RECEIVE` 的 `EOC` 之后，以及 `RECEIVE` 的 ENDINPT、SYSBUSY、SESSBUSY、NOTALLOC、WRBRK、RDATT、NOPASSBKRD、NOPASSBKWR、IGREQCD、CBIDERR、PARTNERIDERR、NETNAMEIDERR、INBFMH、NOSTART、NONVAL，BMS 的 PARTNFAIL、INVPARTN、INVPARTNSET、UNEXPIN、IGREQCD 之后 | `EOC` 是第 0 字节 X'C2'，其他是第 3 字节中的 `EIBRESP` | 与 `EIBRCODE` 的表相同（第 895-897 页） | 测试新的值，或 `EIBRESP` |
| 使用 `EIBRCODE` 的程序，在文件命令的 `ILLOGIC` 或 `cics.conditions` 的 `SESSIONERR` 之后 | X'02' 和零；第 3 字节中的 `EIBRESP` | 在该命令处停止 | 测试 `RESP` 或 `EIBRESP` |

下面是每种停止的例子，以及应改成的写法；末尾的注释是它给出的记录。它们使用这个输入描述：

```toml
format = 1

[cics]
transaction = "BR01"
terminal = "T001"

[[cics.files]]
name = "CUST"
key = { start = 1, length = 2 }
record-length = 5
records = ["A1aaa", "A2bbb", "C1eee"]

[[cics.files]]
name = "LOG"
entry-sequenced = true
record-length = 5
records = [{ rba = 0, record = "one  " }, { rba = 100, record = "two  " }]

[[cics.conditions]]
command = "RECEIVE ..."
condition = "SESSIONERR"
resp2 = 0
```

程序这样开始，并以 `GOBACK` 结束：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BROWSES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 REC PIC X(5).
       01 K PIC X(2) VALUE 'A1'.
       01 PLACE PIC S9(8) COMP VALUE 0.
       01 R PIC S9(8) COMP.
       PROCEDURE DIVISION.
```

**`UCI053`**：`KEYLENGTH(0)` 之后第一个字节改变。按第 459 页当前键长度是零，按指南（第 595-597 页）是一，所以下一条记录会是 `A2bbb` 或 `C1eee`：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'C1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
```

```
not supported: READNEXT after KEYLENGTH(0), with another first byte in RIDFLD or with KEYLENGTH(1), as the pages of CICS give the current key length then as 0 and as 1, and the next record differs
```

改成：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'C1' TO K
           EXEC CICS RESETBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(1) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
      *> C1eee
```

**`UCI054`**：`KEYLENGTH(0)` 与 `EQUAL`，结果“unpredictable”（第 459、694 页）：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) EQUAL END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
```

```
not supported: KEYLENGTH(0) with EQUAL in a browse, whose results are unpredictable
```

改成：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
      *> A1aaa
```

**`UCI056`**：`NOTFND` 之后回到之前的键。下一条记录会是 `A1aaa` 或 `A2bbb`：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K) END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'D1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                RESP(R) END-EXEC
           MOVE 'A1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
```

```
not supported: READNEXT after NOTFND in the same browse, where the next record depends on what CICS holds then, which no page says
```

改成：

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K) END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'D1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                RESP(R) END-EXEC
           MOVE 'A1' TO K
           EXEC CICS RESETBR FILE('CUST') RIDFLD(K) END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
      *> A1aaa
```

**`UCI056`**：`RESETBR` 的 `ILLOGIC` 之后对该浏览的任何命令：

```cobol
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
           MOVE 50 TO PLACE
           EXEC CICS RESETBR FILE('LOG') RIDFLD(PLACE) RBA RESP(R)
                END-EXEC
           EXEC CICS ENDBR FILE('LOG') END-EXEC
```

```
not supported: ENDBR after ILLOGIC of RESETBR in the same browse, as no page says whether that ends the browse
```

改用别的 `REQID`，并且不对第一个浏览写 `ENDBR`：

```cobol
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
           MOVE 50 TO PLACE
           EXEC CICS RESETBR FILE('LOG') RIDFLD(PLACE) RBA RESP(R)
                END-EXEC
           MOVE 100 TO PLACE
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA REQID(1)
                END-EXEC
           EXEC CICS READNEXT FILE('LOG') INTO(REC)
                RIDFLD(PLACE) RBA REQID(1) END-EXEC
           EXEC CICS ENDBR FILE('LOG') REQID(1) END-EXEC
      *> two
```

**`AEIU`**：没有记录的地址（CICS/MVS 2.1.2 Application Programmer's Reference，SC33-0512-1，第 80 页）：

```cobol
           MOVE 50 TO PLACE
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
```

```
the task ends with the abend AEIU: ILLOGIC after STARTBR FILE('LOG') RIDFLD(PLACE) RBA
```

改成从文件开头开始：

```cobol
           MOVE 0 TO PLACE
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
           EXEC CICS READNEXT FILE('LOG') INTO(REC)
                RIDFLD(PLACE) RBA END-EXEC
      *> one
```

**`ILLOGIC` 之后的 `EIBRCODE`**：

```cobol
           MOVE 50 TO PLACE
           EXEC CICS READ FILE('LOG') INTO(REC) RIDFLD(PLACE) RBA
                RESP(R) END-EXEC
           IF EIBRCODE(1:1) = X'02' MOVE 'NONE' TO REC END-IF
```

```
not supported: ILLOGIC in a program which uses EIBRCODE, as its bytes 1 to 4 have the codes of VSAM (figure 10 of EIBRCODE in the API reference), which are not known here
```

改成：

```cobol
           MOVE 50 TO PLACE
           EXEC CICS READ FILE('LOG') INTO(REC) RIDFLD(PLACE) RBA
                RESP(R) END-EXEC
           IF R = DFHRESP(ILLOGIC) MOVE 'NONE' TO REC END-IF
      *> NONE
```

**`SESSIONERR` 之后的 `EIBRCODE`**：

```cobol
           EXEC CICS RECEIVE INTO(REC) RESP(R) END-EXEC
           IF EIBRCODE(1:1) = X'D2' MOVE 'NONE' TO REC END-IF
```

```
not supported: SESSIONERR of the description of the input in a program which uses EIBRCODE, as its bytes 1 and 2 tell the cause (figure 6 of EIBRCODE in the API reference), which the description does not give
```

改成：

```cobol
           EXEC CICS RECEIVE INTO(REC) RESP(R) END-EXEC
           IF R = DFHRESP(SESSIONERR) MOVE 'NONE' TO REC END-IF
      *> NONE
```

#### 值与字符

- `RESP2` 是 API 参考中为该条件给出的值。
- 字节与程序的其余部分一样是 ASCII 或 UTF-8，不是 EBCDIC。所以文件按这种顺序排列，`DFHAID` 的键与 3270 上是相同的字符，但字节不同。`PF22` 和 `CLRPARTN` 在 ASCII 中没有对应字节。
- 内置的拷贝簿没有 `DFHBMSCA` 的值。使用其中某个值的程序需要 IBM 的拷贝簿。
- 命令在运行时给出的名称（`PROGRAM`、`FILE`、`QUEUE`、`MAP`、`MAPSET`、`TRANSID`、`CHANNEL`、`CONTAINER` 等）是其字符在源码编码（`--encoding`）中的字节，与 CALL 给出的名称相同（HRLHLHPDF902）。
  - 因此以 Shift_JIS 或 EUC-JP 读入的程序中的 `LINK PROGRAM('日本語')` 会找到 PROGRAM-ID 为它的程序，描述中日文名称的队列或文件也按其字符找到。
  - 不是该编码字符的字节在命令执行任何操作之前被拒绝，并指出选项和字节（`not supported: PROGRAM of EXEC CICS LINK: bytes X'81FD' at offset 0 are no character of Shift_JIS`），不会读成 U+FFFD，否则会对另一个名称给出 `PGMIDERR` 或 `NOTFND`。
  - 测试 `cics_names_*`（crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs）。
- CICS 放入程序数据的内容也采用其源码的编码，与其字面量相同：描述中的文本，以及 CICS 给出的名称。
  - `cics` 的文本（`commarea`、`input`、`retrieve`、`files`、`ts` 和 `td` 的记录、`tctua`、`load`、`templates`）是其字符在该编码中的字节，因此 `records = ['日本ABCD']` 在 Shift_JIS 和 EUC-JP 中是 8 字节，记录的长度和键的位置都按这些字节计算。`{ hex = "..." }` 保持原样。
  - 非 ASCII 的文本在程序确定后、任务开始前重新读取；只有 ASCII 的描述在任何编码中都相同。此时不合长度的记录会被报告，UTF-8 也一样。
  - `cics.assign` 的值和输入的 `values` 也以同样的字节放入其数据项。
  - `ASSIGN PROGRAM`、`INVOKINGPROG`、`RETURNPROG` 和 `CHANNEL` 以这些字节给出名称（dfhp4_assign，与 CALL 相同，HRLHLHPDF902），`RETRIEVE` 给出 `RTRANSID`、`RTERMID` 和 `QUEUE` 的名称（dfhp4_retrieve），`EIBTRNID`、`EIBTRMID` 给出事务和终端。`EIBRSRCE`、`EIBDS` 和 `EIBREQID` 得到命令所给名称的字节；临时存储队列名在 `EIBRSRCE` 中只有前 8 个字节（API 参考 5.3，第 904 页），最后可能是半个字符。
  - 编码中没有代码（Shift_JIS 中的 한）或有多个代码（∪ 在 Shift_JIS 中是 X'81BE' 和 X'879B'）的字符，在任务开始前或命令执行任何操作前被拒绝并指出该字符：`not supported: text has '한', for which Shift_JIS, the encoding in which the source of the program is read, has no code, or more than one`。
  - 按这些字节比 CICS 给出的长度更长的名称（`ASSIGN PROGRAM` 为 8）被拒绝：`日本語` 在 Shift_JIS 中是 6 字节，在 UTF-8 中是 9 字节。
  - 描述中的名称也按这些字节计算：`transaction`、`terminal`、`rtransid` 和 `rtermid` 最多 4 字节，因此 `'端末'` 在 Shift_JIS 和 EUC-JP 中放得下，在 UTF-8 中放不下（`terminal has 4 bytes at most in the encoding of the source`）。`transactions`（4）、`load`（8）和 `templates`（48）的名称也一样。放不进 EIB 字段的文本被拒绝，而不是截断。
  - 操作员在映射中输入的内容（输入的 `values`，dfhp4_receivemap）也是这些字节：`LENGTH=4` 的字段中的 `'日本'` 在 Shift_JIS 中是 X'93FA967B'，NAMEL 为 4。CSPG 的链请求（`C/取引`）中的事务也按这些字节，最多 4 字节；不是该编码字符的输入字节在发送请求的 ENTER 下被拒绝，在其他键下以十六进制显示（`PF3 X'81FD'`）。
  - 源码以不同编码读入的程序在任务开始前被拒绝，因为 `cics` 的文本只读一次：`not supported: EXEC CICS with programs whose sources are read in different encodings`。
  - `cics.web` 的请求也是这些字节，因为 CICS 以 “in the EBCDIC code page specified by the LOCALCCSID” 给出它：`WEB EXTRACT` 给出 `HOST`、`HTTPMETHOD`、`HTTPVERSION`、`PATH` 和 `QUERYSTRING`（dfhp4_webextract，HRRHCAPISE0I），`WEB READ` 和 `WEB READNEXT` 给出头和查询字符串，长度按这些字节计算：`path = '/日本'` 在 Shift_JIS 中是 5。没有唯一代码的字符被拒绝并指出该字符。名称只在单字节字符中不区分大小写：`QUERYPARM('ヂ')`（X'8361'）找不到 `ア`（X'8341'）。
  - `web.body` 仍为 UTF-8：它是客户端发送的内容。
  - 不存在的程序通过 `LINK` 设置的内容（描述的 `calls`，dfhp4_link）以这些字节放入 COMMAREA，与 CALL 相同（[input.md](../using/input/README.md#texts-of-the-description)）。
  - NAMEL 按字节计数，DBCS 字符的字段也一样。这是从 LENGTH 和 GINIT 推断的：没有页面给出那里 NAMEL 的单位，而字段及其初始值都按字节计数（`LENGTH`，“1-256 bytes”，SC34-7402-00 第 940 页；`GINIT`，“the number of bytes in the string (that is, not the number of DBCS characters)”，第 939 页；Enterprise Developer 的 CASXB0012E，“When PS=8, LENGTH= must be even”）。搜索记录：[evidence.md](../evidence/cics-mq.md#bms-namel-dbcs)。
  - 测试 `cics_texts_*`（crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs），编译用例 `cics-texts-shift-jis-mf`（apps/cobaltite-cli/tests/compile）。
- `--dialect ibm` 也以 ASCII 运行：只有 Micro Focus 的 `CHARSET"EBCDIC"` 使数据成为 EBCDIC（见下）。

#### `CHARSET"EBCDIC"`

在 `CHARSET"EBCDIC"`（`DIALECT"ENTCOBOL"` 和其他大型机方言会设定它）下，EXEC CICS 的一部分像在 CICS TS 上一样以 EBCDIC 运行：其字符只是名字和 CICS 设定的文本的那些命令。其余的在程序运行前被拒绝，因为它从输入描述读取或写到输出的内容不做转换。

- 依据：
  - CICS TS 以 EBCDIC 运行；EIBDATE 和 EIBTIME 是 `PIC S9(7) COMP-3`，EIBCALEN 是 `PIC S9(4) COMP`（EIB fields，CICS TS 5.3 Application Programming Reference SC34-7402-00，附录 A）。
  - Enterprise Server 的区域在 `MF_CHARSET=E` 下以 EBCDIC 运行，其程序需要相同的 `CHARSET`（Enterprise Developer 11.0 的 HCOMCMJCLOS027）。`CHARSET"EBCDIC"` 使数据和字面量成为 EBCDIC（HRCDRHCDIR1T）。
- 执行的命令：`ABEND`、`ADDRESS`（不带 `TCTUA`）、`ASKTIME`、`ASSIGN`、`DELAY`、`DEQ`、`ENQ`、`FORMATTIME`、`FREEMAIN`、`GETMAIN`、`HANDLE ABEND`、`HANDLE AID`、`HANDLE CONDITION`、`IGNORE CONDITION`、`LINK`、`POP HANDLE`、`PUSH HANDLE`、`RETURN`、`SYNCPOINT` 和 `XCTL`。
  - EIBTRNID、EIBTRMID、EIBRSRCE、EIBDS 和 EIBREQID 是 EBCDIC，所以 `EIBTRNID = 'CU01'` 成立，其第一个字节是 `X'C3'`。
  - EIBAID 是大型机上 `DFHAID` 的字节：ENTER 为 `X'7D'`，PF3 为 `X'F3'`。
  - `ASSIGN` 和 `FORMATTIME` 设定的内容是 EBCDIC，`cics.assign` 的文本也是（只限 ASCII，放入字母数字项）；它的数按 `MOVE` 的方式放入，所以区位数字是 `X'F0'` 到 `X'F9'`。
  - 名字（`PROGRAM`、`ABCODE` 等）转换为 ASCII 后再查找。
  - 压缩和二进制字段与 ASCII 下相同，`COMMAREA` 原样传递。
  - 到只有描述说明的程序的 `LINK` 和 `XCTL`：它设置的内容和所有数据一样是 EBCDIC（文本转换，区位数字是 `X'F0'` 到 `X'F9'`），不存在的程序是 `PGMIDERR`。
- 拒绝的，各带原因：
  - 其他所有命令（文件、TS 和 TD 队列、终端和 BMS、`START` 和 `RETRIEVE`、`LOAD`、容器、spool、文档、web）以及 `ADDRESS TCTUA`，在编译程序时；
  - `cics.commarea`，以及超出 ASCII 的 `cics.transaction` 或 `cics.terminal`，在程序开始前；
  - 键 `PF22` 和 `CLRPARTN`，它们在 `DFHAID` 中的字符（`X'4A'` 和 `X'6A'`）不是 ASCII；
  - `EXEC DLI` 和描述的 `ims`（也包括 `CALL 'CBLTDLI'`），见 [DL/I](dli.md)。
- `run` 与编译后的程序做相同的事（`apps/cobaltite-cli/tests/compile` 中的 `cics-ebcdic-mf` 和 `cics-link-described-ebcdic-mf`）。

## BMS 映像集

`mapsets` 中映像集的宏 DFHMSD、DFHMDI 和 DFHMDF 按 BMS 的方式读取。Enterprise Developer 11.0 没有说明这些宏的操作数的页面，只有其加载器（CASXB）和编译器（BMSCH、BMSCM）的消息，所以操作数的含义取自 IBM 的 CICS TS 页面：DFHMSD（dfhp47j）、DFHMDI（dfhp47g）、DFHMDF（dfhp473）、“Writing BMS macros”（dfhp3cf）和“Building the output screen”（dfhp3c3）。

#### 映像集的源码

源码按汇编程序的规则：

- 标号在第 1 列，然后是宏及其操作数，直到第 71 列，操作数在引号外的第一个空白处结束。
- 第 72 列的标记表示在下一行的第 16 列继续，引号中的文本总是从那里继续（dfhp3cf）。
- 成对的引号和 `&` 表示一个。
- 注释在第 1 列有 `*`。

与 Micro Focus 一样：

- 引号外的小写视为大写（CASXB0032）。
- 续行可以从第 2 到 16 列开始（CASXB0027）。
- 空行被忽略（CASXB0033），`TITLE`、`EJECT`、`SPACE` 和 `PRINT` 也被忽略（CASXB0003）。
- 一个文件中只有一个映像集，到 `DFHMSD TYPE=FINAL` 结束（CASXB0002），它也可以写在 DFHMDI 上（CASXB0058），其标号可以不同（BMSCH1040W，只是警告）。
- 比 `LENGTH` 长的 `INITIAL` 被截断（BMSCH1083W）。
- DFHMSD 和 DFHMDI 都有 `CTRL` 时，DFHMDI 的被忽略（CASXB0049）。

#### 映像集的编码

宏文件按映像集的 `encoding` 给出的编码读取，没有它时为 UTF-8；引号中的文本按其在文件中的字节写到屏幕上。

- 第 71 列和第 72 列是文件的字节，与汇编程序相同（dfhp3cf）。
- 以下情况被拒绝，并指出行和字节：
  - 不是该编码字符的字节；
  - 字节同时位于第 71 列和第 72 列的字符，因为此时不知道第 72 列是否续行；
  - 把 `INITIAL` 的一个字符切成两半的 `LENGTH`（BMSCH1083W 把 `INITIAL` 截到 `LENGTH`，没有页面说明半个字符怎么处理）；
  - 引号外、`PICIN`、`PICOUT` 和 `XINIT` 中不是 ASCII 的字节。
- `XINIT` 是字节，与编码无关。
- 源码以不同于映像集的编码读入的程序，不能发送 `INITIAL` 不是 ASCII 的映像：其字节不是程序中这些字符的字节，所以 `SEND MAP` 被拒绝，并指出两个编码。`encoding` 与 `--encoding` 相同时，屏幕显示这些字符。
- `{ source = "..." }` 是其字符在 `encoding` 中的字节；编码中没有的字符，或由多个字节序列表示的字符，被拒绝。
- 屏幕把多字节字符显示为它本身，占两列；不是字符的字节显示为空白，从一行末尾延续到下一行的字符也显示为空白。
- 每个字段从它的属性字节到下一个属性字节单独读取，与程序持有的其数据文本一致。
- 测试 `macros_in_shift_jis_and_euc_jp_dfhp3cf` 和 `what_the_bytes_of_macros_cannot_be_dfhp3cf_bmsch1083w`（crates/cobaltite-description）、`cics_names_mapset_*`（crates/cobaltite-interp）。

ISO-2022-JP 的映像集按字符读取，而不只按字节，因为它的每个字节都是 ASCII 字节：日是 ESC $ B、F| 和 ESC ( B（WHATWG Encoding Standard 12.2.1 "ISO-2022-JP decoder"）。

- 汉字或转义序列的字节不是引号、逗号或字母：`INITIAL='挨穐'`（ESC $ B 0' 0, ESC ( B）是一个文本。
- 引号外或 `XINIT` 中的汉字作为非 ASCII 被拒绝，并指出该字符及其字节。
- 与位于第 71 列和第 72 列的字符一样被拒绝（`UCI001`）：位于第 72 列的转义序列，以及第 1 到 71 列在 ESC $ B 之后、而不是在 ESC ( B 之后结束的行。
- 与切断字符一样被拒绝（`UCI002`）：切断转义序列的 `LENGTH`（消息指明是转义序列），以及 `'日本'` 上的 `LENGTH=5`，它保留 ESC $ B 和日，却没有结束它们的 ESC ( B。
- 与其他编码一样，源码以其他编码读入的程序不能发送含汉字的 `INITIAL`。
- ISO-2022-JP 程序的屏幕把汉字显示为汉字，而不是其字节的字母（日本不是 `$BF|K\`），每个转义序列显示为三个空白，即它占的位置。每个字段从 ASCII 开始读取，所以一行末尾的 ESC $ B 与下一行的汉字一起读取，在 ESC $ B 之后被截断的字段也不会使下一个字段成为汉字。
- 这种程序中 `WEB READ` 和 `WEB STARTBROWSE` 的名称按字符比较：`HTTPHEADER('メ')`（ESC $ B %a ESC ( B）找不到 `チ`（ESC $ B %A ESC ( B）；只有 ASCII 字符才分隔查询字符串的对并表示转义：`界`（ESC $ B 3& ESC ( B）和 `ア`（ESC $ B %" ESC ( B）在 `チ=1&界=4&ア=5` 中是名称。
- 测试 `initial_in_iso_2022_jp_cut_by_length_bmsch1083w_whatwg_12_2_1`、`column_72_in_iso_2022_jp_dfhp3cf_whatwg_12_2_1`、`kanji_bytes_of_ascii_in_iso_2022_jp_dfhp473_whatwg_12_2_1` 和 `initial_in_iso_2022_jp_for_a_program_in_shift_jis_dfhp3cf`（crates/cobaltite-description），`screen_shown_in_iso_2022_jp_whatwg_12_2_1` 和 `screen_shown_character_across_lines_dfhp3cf`（crates/cobaltite-description），`points_no_manual_settles_dfhp473`、`cics_names_mapset_in_iso_2022_jp_for_shift_jis_is_refused_dfhp3cf`、`cics_names_mapset_in_iso_2022_jp_shown_as_kanji_dfhp3cf_whatwg_12_2_1` 和 `description_texts_web_names_in_iso_2022_jp_fold_only_single_bytes_dfhp4_webread_whatwg_12_2_1`（crates/cobaltite-interp），以及编译后的程序 `cics-iso-2022-jp-mf` 和 `cics-web-names-iso-2022-jp-mf`（apps/cobaltite-cli/tests/compile）。

其他宏（如 `COPY`）是错误，消息中的错误也是：

- DFHMSD 或 DFHMDI 没有标号；
- 两个同名的映像或字段；
- 宏的顺序不对；
- `POS` 在映像之外。

#### 符号映像与映像的位置

- 符号映像就是 `FROM` 的记录：12 字节的 TIOA 前缀（Micro Focus 总是有，CASXB0035），然后对每个有标号的字段及其每个 `OCCURS`：长度（2 字节）、属性或标志字节、`DSATTS` 的扩展属性（按 Micro Focus 的顺序 C、P、H、V、U、M、T，GUID-F62B3657），以及 `LENGTH` 或 `PICIN` 和 `PICOUT` 长度的数据。长度不同的记录是错误。
- 映像放在 `LINE` 和 `COLUMN` 处，`JUSTIFY=RIGHT` 时从右边缘算起，`JUSTIFY=BOTTOM` 时在底部（dfhp47g）。
  - 没有它们时在第 1 行第 1 列：IBM 的页面没有这样说，但 IBM Rational Developer 的 BMS 映像编辑器把 `COLUMN=1` 写作默认值，z390 的 zCICS 也取 `LINE=1` 和 `COLUMN=1`。
  - `JUSTIFY=LEFT` 是默认值（dfhp332）。
  - `POS` 是属性字节在映像中的位置，数据在其后；超过行尾的字段在下一行继续。

#### 写到屏幕上的内容

写到屏幕上的内容按 dfhp3c3。

- 没有 `ERASE` 时屏幕保留原有内容；任务开始时屏幕是擦除的。
- `ERASEAUP` 把未保护的字段置为空值，`FRSET`（或命令没有写控制字符的选项时的 `CTRL=FRSET`）关闭修改数据标记。
- 每个字段的属性字节取程序的，除非它是 X'00'、X'80'、X'02' 或 X'82'；否则（除非 `DATAONLY`）取 `ATTRB` 的，没有时为 `ASKIP,NORM`。
- 数据取程序的，如果其第一个字节不是空值；否则（除非 `DATAONLY`）取 `INITIAL` 或 `XINIT`，用空值补足到 `LENGTH`。
- 没有标号的字段只在没有 `DATAONLY` 时发送。`MAPONLY` 只发送映像。
- 程序的属性字节是一个字符，如 `ASKIP` 的 `0`，与 `DFHAID` 的字符一样；不是 3270 的 64 个属性字节之一的是错误。
- 光标：`CURSOR(n)`，从 0 算起；不带值的 `CURSOR` 是长度为 -1 的第一个字段（dfhp326）；否则是映像中最后一个有 `IC` 的字段，否则为 0。
- 映像没有字段而有 `FROM` 且没有 `DATAONLY` 时为 `INVREQ`，映像比屏幕宽时为 `INVMPSZ`（dfhp4_sendmap）。

#### 逻辑消息

`SEND MAP ACCUM` 生成逻辑消息，其页面送到终端（处置方式 `TERMINAL`）。第一个命令开始它，它的所有命令都要有 `ACCUM`，否则为 `INVREQ`（APG 5.3，“BMS logical messages”）。页面大小是描述的 `page`，即 PAGESIZE，没有时为 24×80（HRMTRHCSDS08）；映像需要 `SIZE`（dfhp47g）。

映像按 dfhp332 放置：

- `JUSTIFY=FIRST` 转到新页，除非页上只有溢出处理中的页眉。
- `JUSTIFY=LAST` 和 `BOTTOM` 尽量放低到能放下为止。
- 否则按 `LINE`：数字须在上一个映像的起始行或其下方（否则换新页），`NEXT` 是所有映像下方的第一行，`SAME` 是上一个映像的起始行。
- 然后按 `COLUMN` 从左算起，`JUSTIFY=RIGHT` 时从右算起：数字，`NEXT` 是该行第一个空闲的列，`SAME` 是上一个 `JUSTIFY` 相同且不是页眉或页脚的映像的列。
- 放不下的映像每次下移一行。
- 放置后的映像占用其上方的行，以及从其对齐的一侧到其另一边缘的列，直到最后使用的行。

放不下的映像在 `HANDLE CONDITION OVERFLOW` 有标号时，或有 `NOFLUSH` 且有 `RESP` 或 `NOHANDLE` 时引发 `OVERFLOW`，且不发送；这时除非映像本身是页脚，否则为映像集中最大的页脚（`TRAILER=YES`）保留空间，溢出处理持续到一个既不是页眉也不是页脚的映像为止（dfhp331）。否则当前页送到终端，映像放到新页上。

页面：

- 页面写到屏幕上其映像写过的位置，若消息中某个命令有 `ERASE` 则先擦除；光标取最后一个命令的 `CURSOR`，否则取最后一个有 `IC` 的字段，`FRSET` 和 `CTRL` 也取最后一个命令的（APG 5.3，“BMS logical messages”）。
- 显示为 `page` 加页号，位于发送它的命令下方。
- `SEND PAGE` 发送最后一页并结束消息（dfhp37j）；`SYNCPOINT` 结束消息，其最后一页丢失（dfhp37j）。
- 映像比页面宽，或在溢出被拦截时比页面长，为 `INVMPSZ`（dfhp4_sendmap）。

#### 分页与 CSPG

命令带 `PAGING` 时，消息的页面改为进入临时存储（dfhp4_sendmap），`SEND PAGE` 把消息交给 CSPG 完成（dfhp37j）。描述需要 `paging`。

- 没有 `RETAIN` 和 `RELEASE` 时控制返回，输出交给 CSPG 的页数；任务结束后，终端有 ATI 时 CSPG 显示第一页，否则等待请求（dfhp320、dfha724）。
- `RELEASE` 立即发送第一页，并像链接级别 0 的 `RETURN` 那样结束任务，`TRANSID` 用于下一次输入；然后由 CSPG 继续（dfhp320）。
- `RETAIN` 立即发送第一页，并在任务内做 CSPG 所做的事（dfhp320）。

CSPG 取 `input` 中随后的输入，按 ENTER：

- `retrieve` 的代码加 `n`、`+n`、`-n`、`N`、`P`、`C`（清屏后再显示该页）或 `L` 检索页面（dfha72e）；
- `purge` 的代码加 `A`、`B` 或 `C` 清除消息，`A` 带 DFHTP4122（dfha72c）；此后检索请求得到 DFHTP4104，即没有页面（dfha7p5），清除或复制请求得到 DFHTP4103，即 "no pages are currently connected to this terminal"。

错误的请求得到 CICS TS 6.x 的 DFHTP41xx 消息：

- 不存在的页面得到 DFHTP4108，且 "The last valid page displayed is still the current page"。
- 不是 A、C、L、N、P、Q、`X` 或数字的检索功能得到 DFHTP4110，以数字开头但不是数字的得到 DFHTP4127（"must be a number"）。
- 不是 A、B、C、H 或 R 的清除功能得到 DFHTP4111。
- 有 `copy` 时，复制到描述中 `terminal` 以外的终端得到 DFHTP4112，即 "The terminal identifier termid is unknown or is not supported"，因为描述只有一个终端。

其他任何输入都会删除消息（dfhp322）：任务结束后 CSPG 在此结束，`RETAIN` 时程序用下一个 `RECEIVE` 得到它。有 `OPERPURGE` 时只有清除请求才删除消息（dfhp4_sendpage）。

- CSPG 所做的事显示在 `CSPG` 或 `SEND PAGE RETAIN` 之下，每个输入显示为其键和文本。
- `AUTOPAGE` 和 `NOAUTOPAGE` 不起作用，因为它们不用于 3270 显示终端（dfhp4_sendpage）。
- 消息中处置方式改变时，或有 `TRAILER` 时（只由 `SEND MAP` 构成的消息不能有它），`SEND PAGE` 引发 `INVREQ`（dfhp4_sendpage）。
- `PURGE MESSAGE` 删除正在构建的消息及其在临时存储中的页面（dfhp4_purgemessage）。`SYNCPOINT` 如上结束消息。
- `REQID` 在消息的所有命令中都相同，即第一个命令的值，没有时为 `**`，否则引发 `IGREQID`（dfhp4_sendmap）。

#### 链接

链接（chaining）依据 CICS TS 页面没有说明之处的 1991 年 CICS/MVS 2.1.2 手册：CICS-Supplied Transactions（SC33-0511-1，第 123–131 页）和 Messages and Codes（SC33-0514-2，第 128–131 页）。

- 按 ENTER，`chain` 的代码加一个事务（例如 `C/PREC 1043`），在任务结束后于 `terminal` 启动该事务，前提是 `transactions` 中有其程序且该程序在源程序之中（第 127 页）。
- `TERMINAL` 的输出立即显示，事务结束后 CSPG 在原来查看的级别上继续（第 127 页）。
- 带 `RELEASE` 或 `RETAIN` 的 `PAGING` 消息成为链的新级别；不带它们的消息进入队列，在所有级别终止后，通过 ATI 或按请求出现（第 127–128 页）。
- 在较低级别发出的链接请求会清除其上的级别（第 127、129 页）。
- `P/(a)b` 检索级别 `a` 的 `b`，`a` 为 `n`、`+n`、`-n`、`P`、`C`、`N` 或 `L`（第 124 页）；不存在的级别得到 DFHTP4107，以数字开头但不是数字的得到 DFHTP4127。
- 终止级别（第 129–130 页）：
  - `T/C` 终止当前级别及其上的级别，并显示剩下的最后一个级别；
  - `T/H` 终止基础消息之上的级别，并显示基础消息最后显示的页；
  - `T/B` 终止所有级别，`T/A` 还终止队列中的消息。
- `T/R` 终止路由的消息，但没有这样的消息，因为 `ROUTE` 被拒绝且没有 CMSG，然后再次显示该页（第 130 页）。
- 显示页面时，`P/Q` 和按编号指定消息得到 DFHTP4116；有 `OPERPURGE` 消息时的其他输入，任务结束后得到 DFHTP4114，在 `SEND PAGE RETAIN` 中得到 DFHTP4115（CICS TS 6.x 的消息；SC33-0514-2 第 129–130 页）。
- 在链接事务的 `RETAIN` 中可以检索下面的级别，其级别终止后任务继续。

#### BMS 拒绝的内容

- `SET`，因为没有页面说明 BMS 为一页映像写出哪些指令。
  - 页列表和页缓冲区有描述（5.3 的 dfhp32q；HCOMCMDEVEUSET、HCOMCMDEVES019 到 ES024），数据之后的页控制区也有（5.4 数据区的 DFHPGAKS、dfhs3c0078、dfhp32h），3270 数据流的指令和缓冲区地址同样有（5.5 的 dfhp3az 到 dfhp3b4、GA23-0059-07）。
  - 但没有说明 BMS 在哪里设置缓冲区地址、何时用 SF 或 SFE、如何处理空字符，以及光标放在哪里。
  - 还查过 dfhp3ao、dfhp3bz、dfhp3cb、dfhs3c0084、dfhs3c0088、6.x 的 dfhp4_sendtextmapped、TXSeries 8.2 和 CICS TX 10.1 的 SEND MAP（它们没有 `SET`），以及 CICS/DOS/VS 的 3270 Data Stream Device Guide（SC33-0096-2），它只说 `ERASEAUP` 生成 EUA。
- `ASSIGN MAPLINE`、`MAPCOLUMN`、`MAPHEIGHT` 和 `MAPWIDTH`，因为没有页面说明行和列从 0 还是从 1 数。
  - 它们是 "the origin of the map (the position of the upper left corner)"（5.3 和 6.x 的 dfhp333）、"the line on the display that contains the origin of the most recently positioned map"（6.x 的 ASSIGN；3.2 的 SC34-6819-03；5.3 的 dfhp4_assign）。
  - 还查过 5.4 的 dfhp332、CICS TX 11.1 的 ASSIGN，以及只写着「完全サポート」的 HRRHCAPIAA08。
- 没有映像集的宏的 `ACCUM` 和 `PAGING`。
- 没有 `ACCUM` 的 `PAGING`，因为读过的页面只描述了带 `ACCUM` 时它的页面。
- `TERMINAL` 消息的 `RETAIN`、`RELEASE`、`OPERPURGE`、`AUTOPAGE` 和 `NOAUTOPAGE`，因为 dfhp320 是为 `PAGING` 描述它们的。
- 没有页面说明 CSPG 如何处理的情况：
  - 显示页面之前的 `N`、`P`、`C`、`+n` 和 `-n`；
  - 消息标识符，它由 CICS 生成，只有 `P/Q` 的显示会给出，而该显示的页面没有页面说明（SC33-0511-1 第 126 页，DFHTP4117），因此显示页面之前或全部清除之后的 `P/Q` 和 `T/R` 也被拒绝；
  - `retrieve` 的 `A` 和 `X`（`X` 作为非请求输入处理）；
  - 上述以外的级别；
  - 显示页面之前、在 `OPERPURGE` 级别之下（"you will be asked to purge them"）或在 `RETAIN` 中（"further chaining requests are rejected"）的链接请求，其消息没有页面给出名称（第 127 页）；
  - 链有多个级别时的其他输入，因为第 128 页只说 "all pages on levels higher than the current level are deleted"，以及有消息在队列中时的其他输入；
  - 链接事务中的 `RECEIVE`、`RETRIEVE`、`ASSIGN STARTCODE` 和 TCTUA，因为第 127 页只说它得到 "parameters required by transaction yyyy"（还查过 Application Programmer's Reference SC33-0512-1，以及无法读取的 CICS TS dfha72b）；
  - 路由的消息，它们需要 `ROUTE` 或 CMSG；
  - 复制到终端自身，没有页面说明。
- `ROUTE`，Enterprise Developer 不支持它（"ROUTE コマンドはサポートされていません"，HRRHCAPIAR0Q），CICS TS 把它的消息交给其他终端，只发给本终端时引发 `RTEFAIL`（dfhp4_route），之后消息如何没有页面说明。
- CSPG 显示第一个 `PAGING` 消息之前的第二个。
- 没有消息时的 `PURGE MESSAGE`，没有页面说明它做什么。
- 映像消息中的 `SEND TEXT ACCUM`、`PRINT`、`ALTERNATE`（描述只有 DEFSCREEN）。
- 没有 `ACCUM` 时的 `SAME`，因为页上它之前没有映像（dfhp330）。
- 超出屏幕底部的映像，没有页面说明没有 `ACCUM` 时 BMS 如何处理，以及溢出未被拦截时比页面长的映像。
- `GRPNAME`，因为找到的页面都没有给出其符号映像（查过 dfhp473、dfhp4b00178 “Field groups”、dfhp3bn）。
- `GINIT`；`DATA=BLOCK`、`FIELDS=NO`、`TERM` 和 `SUFFIX`；用于打印机的 `CTRL`。
- 字段有 `POS` 而没有 `SIZE` 的映像，`POS` 需要 `SIZE`（dfhp47g），Micro Focus 则给它其配置中的大小（CASXB0046）。

#### `RECEIVE MAP`

对这样的映像集，`RECEIVE MAP` 按字段数据的名称（如 `NAMEI`，`OCCURS` 的某一个则如 `CODEI(2)`）取输入的 `values`。字段受保护（由 `ATTRB` 或屏幕上的属性）以及字符数超过 `LENGTH` 是描述的错误。

- 输入的内容写到屏幕上并打开修改数据标记；标记打开的字段也会送来，内容是屏幕上的内容去掉空值，与 3270 发送的方式一样（dfhp31g）：有 `FSET` 的字段和之前输入过的字段。
- 记录先置为空值；然后对每个送来的字段：送来内容的长度、标志字节和数据，数据按 `JUSTIFY` 靠左补空白或靠右补零，没有 `JUSTIFY` 时有 `NUM` 的字段靠右补零，否则靠左补空白（dfhp473）。
- 空值表示被擦除的字段，其标志字节为 DFHBMEOF，即 X'80'（dfhp31j）。
- 有 `CURSLOC=YES` 时，输入的 `cursor` 所在的字段会送来，带有 DFHBMCUR，即 X'02'，即使其中没有内容（dfhp47g）。
- `CLEAR` 和 PA 键以及没有字段送来时为 `MAPFAIL`，这时记录不变（dfhp31o）。
- 小写不会转换为大写，因为决定这一点的终端和事务在描述中没有。

## Micro Focus 的 Enterprise Developer

Enterprise Developer 11.0 的“CICS サポート”页面（日文，[reference](../../../reference/README.md) 中的 `COBEC*.html`）对每个命令给出是否支持，对其每个选项给出四种标签之一。没有任何页面说明这些标签的含义，因此下表是从页面本身看出的含义：

| 标签 | 此处理解为 |
| --- | --- |
| 完全サポート（完全支持） | 该选项的作用与 CICS 相同 |
| 部分的サポート（部分支持） | 标签后面的文字说明其作用，例如 `ASSIGN ABDUMP` 给出 `x"00"` |
| 構文チェック（语法检查） | 检查后忽略。它只出现在受支持命令的选项上（371 次），而消息 COBEC0019I、COBEC1214I 和 COBEC6007I 说这样的选项 “is ignored”、“treated as comments” |
| 構文許容（语法接受） | 接受，但命令什么也不做。它只出现在不受支持命令的选项上（620 次），而消息 COBEC0016W、COBEC1201E、COBEC1202E 和 COBEC6003W 说这样的命令是 “Unsupported Function” 异常结束调用或什么也不做 |

为找到解释这些标签的页面所做的搜索（也试过页面 ID HRRHCAPIAR01）见[查找记录](#search-ed-labels)。没有与 Enterprise Developer 做任何比较。

这对 Cobaltite 的命令意味着：

- [上面](#命令)表中的每个命令 Enterprise Developer 都支持。
- Enterprise Developer 只做检查的选项，即 `GETMAIN` 的 `BELOW`、`USERDATAKEY` 和 `CICSDATAKEY`，`READ`、`READNEXT` 和 `READPREV` 的 `UNCOMMITTED`、`CONSISTENT` 和 `REPEATABLE`，以及 `WRITE` 和 `WRITEQ TS` 的 `NOSUSPEND`，在这里也不起作用：一次只有一个任务，存储也不按键或 16 MB 线划分。
- 在 Enterprise Developer 中 `ASSIGN ABDUMP` 和 `ABPROGRAM` 给出 `x"00"`，`USERNAME` 给出空格。这里它们与 `ASSIGN` 的其他选项一样来自描述中的 `assign`；这类程序的描述应当写上这些值。
- 文件、队列、`LINK`、`START` 和 `CANCEL` 命令的 `SYSID` 必须指明本地系统，本地系统由 `cics.assign` 中的 `SYSID` 给出，与 `ASSIGN SYSID` 相同。
  - 这时命令针对本系统：“in which case the resource to be accessed is assumed to be on the local system”（ASSIGN，dfhp4_assign），“unless the SYSID option names the local system”（function shipping，dfht124），`LINK` 则是“CICS ignores the name”（dfhp4_link）。
  - 其他系统是 `SYSIDERR`，除非 `cics.systems` 描述了它：这时文件和队列的命令被传送到那里，见[功能传送](#function-shipping)。`cics.conditions` 可以为这样的命令给出别的条件。
- 页面没有列出 `DEQ` 的 `UOW`、`GET CONTAINER` 的 `BYTEOFFSET`、`READNEXT`、`READPREV` 和 `REWRITE` 的 `NOSUSPEND`，以及 `GETMAIN` 的 `EXECUTABLE`。对 IBM，Cobaltite 按 CICS 的 API 参考处理它们；对 Micro Focus 则拒绝（报错）（见 [CICSECM 的 FUNCTION 和 OPTION](#cicsecm-的-function-和-option)）。
- Enterprise Developer 支持许多在这里被拒绝的选项，还有一些命令。页面说受支持的命令约有 220 个，这里执行其中的 79 种形式。
  - 选项，例如 `LINK` 和 `CANCEL` 指向描述中远程系统的 `SYSID`、`SEND MAP` 的 `SET`、容器数据的转换、`ADDRESS ACEE`，以及 `ASSIGN` 中关于屏幕的选项。前三项 CICS 怎么做见[下文](#five-options-of-enterprise-developer)。
  - 命令，例如资源的 `INQUIRE` 和 `SET`。
- 语法把 `FEPI`、`GDS` 和 `TRACE` 作为命令接受，因为 Enterprise Developer 的页面有它们；运行时它们会被拒绝。

<a id="five-options-of-enterprise-developer"></a>
#### Enterprise Developer 的五个选项

Enterprise Developer 11.0 完全支持（完全サポート）五个曾被 Cobaltite 拒绝的选项。它的页面只给出标签；这些选项做什么来自 CICS TS。下面是手册的说法，以及描述需要提供什么。

- 已执行：既非本地、也不在描述中的系统的 `SYSIDERR`，文件、队列和 `START` 指向描述中系统的 `SYSID`（[功能传送](#function-shipping)），带 `RBA` 或 `XRBA` 的 `WRITE`，`READNEXT` 和 `READPREV` 的 `TOKEN`，以及容器的代码页和 `CONVERTST(NOCONVERT)`。
- 仍被拒绝：`LINK` 和 `CANCEL` 指向描述中系统的 `SYSID`、`SEND MAP` 的 `SET`，以及容器到另一个 CCSID 的转换。
- 查找记录见 [evidence.md](../evidence/cics-mq.md#cics-five-options-of-enterprise-developer)。

| 选项 | Enterprise Developer 11.0 的页面 |
| --- | --- |
| `SYSID` | READ、READNEXT、READPREV、WRITE（HRRHCAPIAR01、AR02、AR03、AW0X），READQ TS、WRITEQ TS（AR06、AW13），LINK（AL01），START、START CHANNEL（AS2C、AS2F） |
| `WRITE` 的 `RBA`、`XRBA` | HRRHCAPIAW0X |
| `READNEXT`、`READPREV` 的 `TOKEN` | HRRHCAPIAR02、HRRHCAPIAR03 |
| `SEND MAP` 的 `SET` | HRRHCAPIAS03；带 `MAPPINGDEV` 时只是構文許容（HRRHCAPIAS04） |
| 容器的转换 | PUT CONTAINER（HRRHCAPIAP0H：`DATATYPE`、`CHAR`、`BIT`、`FROMCCSID`、`FROMCODEPAGE`），GET CONTAINER（HRRHCAPIAG0F：`INTOCCSID`、`INTOCODEPAGE`、`CONVERTST`、`NOCONVERT`、`CCSID`） |

API 参考读的是 CICS TS 5.3 的 PDF（SC34-7402-00），引文注明 6.x 的则是 6.x 的页面。页面 ID 是 IBM Documentation 的。

其他系统的 `SYSID`。既不是本地系统、也不是描述中远程系统的名字是 `SYSIDERR`；描述中的系统则把文件和队列的命令传送过去，见[功能传送](#function-shipping)。两者都已执行。

- “The SYSID option specifies a name that is neither the local system nor a remote system that is defined by a CONNECTION or IPCONN definition”是 `SYSIDERR`（READ，dfhp4_read；WRITE，dfhp4_write，6.x 相同）。
- 这个 `SYSIDERR` 的 `RESP2`：
  - 文件命令为 130；
  - `READQ TS` 和 `WRITEQ TS` 为 4；
  - `LINK` 为 18，“The SYSID specified cannot be found in the intersystem table”（dfhp4_link）；
  - `DELETEQ TS`、临时数据命令和 `CANCEL` 没有；
  - `START` 也没有：它的 `RESP2` 1“The dynamic routing program rejected the START request”和 2（`CHANNEL` 被送到不支持它的系统）与名字无关（dfhp4_start）。
- `EIBRCODE`：文件、队列、`START` 和 `CANCEL` 命令的第 0 字节是 X'D0'，并且“When SYSIDERR occurs, further information is provided in bytes 1 and 2 of EIBRCODE”（API 参考 5.3 的 EIB 字段，EIBRCODE，注 1 和图 5，第 899 页）。
  - 对没有任何系统使用的名字，它们是 X'0C00'，“name not that of TCTSE”；X'0C04' 是“name not that of remote TCTSE”。
  - 该表中 `LINK` 没有 `SYSIDERR` 一行，所以它的第 3 字节是 `EIBRESP`，即 X'35'，与所有没有行的条件一样：“byte 3 of EIBRCODE has the same value as EIBRESP”（EIBRCODE 的注）。
  - 链路停用的描述中系统是 X'0800'，见[下文](#function-shipping)。
  - `cics.conditions` 因别的原因（例如链路繁忙）给出的 `SYSIDERR` 会有别的第 1、2 字节，描述没有给出：这时使用 `EIBRCODE` 的程序被拒绝。`cics.conditions` 的 `SESSIONERR` 之后也一样，其第 1、2 字节同样说明原因（注 2 和图 6）；文件命令的 `ILLOGIC` 之后也一样，其第 1 至 4 字节是 VSAM 的代码（注 6 和图 10，第 901 页）。
- 带 `SYSID` 时，“If you specify SYSID and omit RBA, XRBA, and RRN, you must also specify LENGTH and KEYLENGTH; they cannot be found in the resource definition”（dfhp4_write）。缺少它们时“an INVREQ with RESP2=23 might occur”：“might”不是规则，所以这样的命令被拒绝。
  - `READ`、`READNEXT`、`READPREV`、`WRITE` 和 `REWRITE` 总是需要 `LENGTH`，“This option must be specified if SYSID is specified”（dfhp4_read、dfhp4_readnext、dfhp4_readprev、dfhp4_write、dfhp4_rewrite）；前四个在没有 `RBA` 和 `RRN`（`WRITE` 还有 `XRBA`）时还需要 `KEYLENGTH`。
  - `DELETE`、`STARTBR` 和 `RESETBR` 没有 `RBA` 和 `RRN` 时需要 `KEYLENGTH`（dfhp4_delete、dfhp4_startbr、dfhp4_resetbr）。
  - `WRITE` 的 `LENGTH`“must either be specified explicitly or must be capable of being defaulted from the FROM option”，这只针对汇编语言和 PL/I；没有提到 COBOL，所以必须写出。
- 带 `SYSID` 的 `LINK` 在另一个区域中把程序作为分布式程序链接（DPL）的服务器运行：“A remote system name specified on the SYSID option takes priority over any remote system name specified on the PROGRAM resource definition”（dfhp4_link）。在那里终端等命令是 `INVREQ` 200，“A distributed program link server application ...”，并且“RESP2 values are not returned for conditions occurring on DPL requests”。这还没有执行。
- 描述用 `[[cics.systems]]` 给出每个远程系统的 `name`，1 到 4 个字符，不能是本地系统，以及[功能传送](#function-shipping)所需的内容。

带 `RBA` 或 `XRBA` 的 `WRITE`。CICS 把记录加在末尾，并在 RIDFLD 中返回它的地址；这个地址由 VSAM 算出，CICS 的页面没有说怎么算，所以由描述给出，这已经执行。

- “For a VSAM ESDS or VSAM extended format, extended addressing ESDS, the record is always added at the end of the data set. CICS does not use the identification field specified in RIDFLD when calculating the relative byte address”，以及“the new RBA or XRBA is returned to the application in the record identification field specified in the RIDFLD option”（dfhp4_write，5.3 与 6.x）。
- RIDFLD“is an output field that contains the relative byte address (greater than or equal to zero) of the record if the command is successful. This RBA value is calculated for you by CICS.”
- 条件：`INVREQ` 59，“XRBA was specified, but the data set is not an extended addressing ESDS”；`INVREQ` 51，对 RLS 方式的键顺序文件用 `RBA`；`LENGERR` 10、12 和 14，与其他文件相同；`NOSPACE`。
- `RBA` 只用于“VSAM ESDS base data sets only”；对非 RLS 方式的键顺序文件用 `RBA` 的 `WRITE` 做什么没有说明，所以仍被拒绝。
- Micro Focus 的 File Handler 说明了它把记录地址放在哪里（Server Express 4.0 SP2，`fhexfh.htm`，“Relative Byte Addressing”），没有说明怎么计数。
- 描述用 `new-rbas` 按 `WRITE` 的顺序给出文件每条新记录的地址，每个都在已有记录和前面的地址之后；超出列表的 `WRITE` 被拒绝。
- 对可恢复文件做了这样的 `WRITE` 之后的 `SYNCPOINT ROLLBACK` 被拒绝：“CICS cannot remove new records added by the unit of work”；站点的全局用户出口 XFCLDEL 可以把记录标为已删除，没有它时“CICS handles the unit of work as backout-failed”（Recovery and Restart Guide 5.3，SC34-7424-00，“BDAM files and VSAM ESDS files”）。这里两者都不知道。

`READNEXT` 和 `READPREV` 的 `TOKEN`。对不以 RLS 方式打开的文件（这是默认），`UPDATE` 或 `TOKEN` 是 `INVREQ` 54。描述中带 `rls = true` 的文件为更新而读并得到令牌，令牌在浏览的下一条命令之前，或在带它的 `REWRITE`、`DELETE` 或 `UNLOCK` 之前有效。

- “If you specify UPDATE for a file accessed in non-RLS mode, CICS returns INVREQ”，“TOKEN without the UPDATE keyword implies UPDATE”，`INVREQ` 54 是“UPDATE is not allowed because the file is not a VSAM file that is accessed in RLS mode”（dfhp4_readnext、dfhp4_readprev；6.x 相同）。
- 默认值：“If you specify RLSACCESS(NO) or allow it to default, CICS opens the file in LSR or NSR access mode”（FILE attributes，dfha4_attributes，5.5）。
- RLS 方式下“CICS supports only one active TOKEN at a time for a given REQID. Thus, a TOKEN value remains valid only until the following READNEXT, READPREV, RESETBR, or ENDBR command for this browse, or until a REWRITE, DELETE, or UNLOCK command (whichever is first)”（dfhp4_readnext；5.3 的 READPREV 没有列出 RESETBR）。`STARTBR` 和 `RESETBR` 不允许 `UPDATE`。
  - `RESETBR` 也结束 `READPREV` 的令牌。这是推断：5.3 的 READPREV 页面没有列出 `RESETBR`，但“CICS supports only one active TOKEN at a time for a given REQID”，而且“CICS supports only one TOKEN in a browse sequence”（READNEXT，第 457 页）。
  - 不再有效的令牌对 `REWRITE`、`DELETE` 和 `UNLOCK` 是 `INVREQ` 47。这也是推断：47 的文本说的是为更新而读，而 `UNLOCK`“invalidates the TOKEN value so that it cannot be used to complete an update”（dfhp4_unlock，第 721 和 722 页）。令牌接着 `READ` 的令牌计数。
  - “If you specify UPDATE, you must also specify TOKEN”，不论是否 RLS 方式：不带 `TOKEN` 的 `UPDATE` 在任何东西运行之前就被拒绝。
  - 记录的锁在这里不起作用，因为一次只运行一个任务：“The UNLOCK command does not free an exclusive lock held by VSAM against a record acquired by READNEXT UPDATE”。
- 被拒绝的，因为页面没有说那时怎样：
  - 在它没有指明的浏览令牌有效期间，对该文件的 `REWRITE`、`DELETE` 或 `UNLOCK`；消息列出每个这样的令牌。“An UNLOCK in a browse invalidates the TOKEN returned by the last request”（dfhp4_readnext），而 `UNLOCK` 和 `DELETE` 只说到它们指明的令牌（dfhp4_unlock；`DELETE` 的令牌是“returned on a previous READ UPDATE or BROWSE for UPDATE request”，dfhp4_delete，第 150 页）。
  - 对任务已为更新而读的记录使用带 `TOKEN` 的 `READNEXT` 或 `READPREV`。
- `TOKEN` 的查找记录见 [evidence.md](../evidence/cics-mq.md#cics-five-options-of-enterprise-developer)。
- 同样这些页面让非 RLS 方式文件的 `CONSISTENT`、`REPEATABLE` 和 `NOSUSPEND` 成为 `INVREQ` 52、53 和 55。Cobaltite 忽略它们，因为 Enterprise Developer 只检查它们（[上文](#micro-focus-的-enterprise-developer)）；它的页面没有说它的文件是否是 RLS 方式。

`SEND MAP` 的 `SET`。`SET` 给出一个页面列表，页面里是 BMS 为设备构造的数据流；没有手册逐字节给出这个数据流，IBM 还说它可能改变，所以 `SET` 仍被拒绝。

- “BMS returns formatted output by setting the pointer variable named in the SET option to the address of a page list. This list consists of one or more 4-byte entries”：第 0 字节是终端类型，第 1 到 3 字节是一个 TIOA 的地址；“An entry containing -1 (X'FF') in the terminal type signals the end of the page list”（Application Programming Guide 5.3，SC34-7401-00，“Using SET”，表 51 和 52）。
- TIOA 有 `TIOASAA`（8 字节）、`TIOATDL`（2）、2 个保留字节和 `TIOADBA`，即“Formatted output page”。“When you use BMS, CICS builds the entire data stream for you”（“The output datastream”）；用哪些命令序列、按什么顺序，没有说明。
- “Modify the device dependent data stream returned by BMS. This is not recommended because the format of the data stream is not guaranteed to remain unchanged”（CICS/MVS 2.1.2 Application Programmer's Reference，SC33-0512-1，1991，“Full function BMS”，第 189 页）。
- 带 `TIOAPFX=YES` 时“the pointer returned contains the address of the TIOA prefix. The user data starts at offset X'0C'”（SEND MAP，dfhp4_sendmap）。
- 这里程序的字符是 ASCII，不是 EBCDIC，所以由它们构造的 3270 数据流也不会是 3270 实际收到的。
- 可以做的：`SET` 之后对该页做 `SEND TEXT MAPPED`（Enterprise Developer 支持，HRRHCAPIAS09），作为一次往返，前提是解释器拒绝读取页面字节的程序。

<a id="conversion-of-containers"></a>
容器的转换。代码页、`CONVERTST(NOCONVERT)` 以及 CCSID 不变的数据都会执行；CCSID 会改变的数据被拒绝，因为那需要没有任何页面给出的转换表，UTF-16 的 CCSID 1200、1201 和 1202 之间除外。区域的 CCSID 是描述中 `cics` 的 `ccsid`；需要它而它未设置的命令被拒绝，消息会指出这个设置。

- 代码页：`FROMCODEPAGE` 和 `INTOCODEPAGE` 接受“an IANA-registered alphanumeric charset name or a Coded Character Set Identifier (CCSID)”，并且“CICS converts the IANA name into a CCSID”（PUT CONTAINER dfhp4_putcontainerchannel，GET CONTAINER dfhp4_getcontainerchannel）。
  - 名字是“CICS-supported conversions”（dfht8kn，Intercommunication Guide 5.3，SC34-7415-00，第 35 章，表 33 到 69）中“IANA character set name”一栏的名字：例如 37 是 `ibm037`，819 是 `iso-8859-1` 和 `iso_8859-1`，1200 是 `utf-16`，1208 是 `utf-8`，1047 没有。
  - 大小写相同，因为“no distinction is made between use of upper and lower case letters”（IANA 注册表“Character Sets”）。
  - 数字就是 CCSID：“Also use this option if you prefer to specify the CCSID in alphanumeric characters”。
  - 不在列表中的名字是 `CODEPAGEERR` 1；与 `DATATYPE(BIT)` 一起是 `INVREQ` 34，“A data-type of BIT is invalid with a CCSID”。
- `CONVERTST(NOCONVERT)`：“The container data is retrieved without being converted”，`CCSID` 给出“the CCSID of the data returned by the CONVERTST(NOCONVERT) option”；它不需要区域的 CCSID。其他值是 `INVREQ` 5。与 `INTOCCSID` 或 `INTOCODEPAGE` 一起时被拒绝，因为 API 参考没有说那时怎样。
- `BIT` 容器带 `INTOCCSID` 是 `CCSIDERR` 3，带 `INTOCODEPAGE` 是 `CODEPAGEERR` 3，并且“The data was returned without any code page conversion”。如果区域同时也太短，命令被拒绝，因为页面没有说哪个条件在先。
- 程序没有当前通道时，不带通道的 `PUT` 的 `DATATYPE` 是 `INVREQ` 1，`PUT` 的 `FROMCCSID` 和 `GET` 的 `INTOCCSID` 是 `INVREQ` 2，其余的（包括 `FROMCODEPAGE`、`INTOCODEPAGE` 和 `CONVERTST`）是 `INVREQ` 4，“outside the scope of a currently-active BTS activity”。`DATATYPE` 与 `FROMCCSID` 同时出现时被拒绝，因为页面没有说那是 1 还是 2。
- 1 到 65535 以外的 CCSID 是 `CCSIDERR` 1，“outside the range of valid CCSID values”，这样的数字代码页是 `CODEPAGEERR` 1。容器的页面没有给出范围；CICS“accepts any decimal number of up to 8 digits ... in the range 1 to 65535 as a code page name”（DOCUMENT CREATE 的 HOSTCODEPAGE，API 参考 5.3，第 174 页；WEB OPEN，第 780 页）。
- UTF-16：CICS 自己在 1200、1201 和 1202 之间转换，“without calling the z/OS conversion services”（Application Programming Guide 5.3，“Handling CCSID 1200”，dfhp3_dcprep，第 296 页）。
  - 1201 是“Unicode UTF-16 big-endian”，1202 是“Unicode UTF-16 little-endian”（Internet Guide 5.3，SC34-7416-00，附录 A，表 27，第 396 页；5.6 dfhtldy）。IBM 的 CCSID 文档说法相同，并说 1200 也是大端序，与 1201 只在专用区的默认值上不同（[查找记录](../evidence/cics-mq.md#cics-container-conversion)）。
  - 所以没有字节序标记的 1200 数据与 1201 之间字节不变，与 1202 之间每个 16 位单元交换字节。
  - “CICS respects the byte order marker for inbound conversions, but is not able to retain that information when handling a related outbound conversion. All outbound data for CCSID 1200 is UTF16-BE”（dfhp3_dcprep）给出以标记开头的 1200 数据的字节序，但没有说标记是否传下去；Unicode Standard 与 IBM 的 CCSID 1200 文档在这一点上不一致（[查找记录](../evidence/cics-mq.md#cics-container-conversion)）。所以以 FE FF 或 FF FE 开头的 1200 数据被拒绝。
  - 同样被拒绝的：1201 或 1202 数据开头的字节序标记，因为没有页面说它怎样；以及奇数个字节。
- 仍被拒绝的转换：
  - 按 CICS 自己的表：“Earlier releases of CICS used a set of tables to carry out conversions, and conversions that use those tables continue to be supported. If CICS needs to carry out a conversion between a pair of CCSIDs that are not supported by these tables, the z/OS conversion services are used”（dfhp3_dcprep）。没有找到给出这些表字节的页面。
  - 按 z/OS 转换服务：“Those CCSIDs used as part of CICS applications must be made known to the system programmers responsible for maintaining the z/OS Conversion Image”（Application Programming Guide 5.3，“Preparing for code page conversion with channels”，dfhp3_dcprep）。所以 `CCSIDERR` 2，“an unsupported combination”，取决于站点。IBM CDRA 的表（[reference](../../../reference/README.md)，目前一对）给出每种技术的字节，但 CICS 没有说它的映像用哪种技术。

<a id="function-shipping"></a>
#### 功能传送

带 `SYSID` 的文件或队列命令，若该系统在 `cics.systems` 中有描述，就被传送到那里：它针对那个系统的文件和队列执行，条件与本地相同。指向这种系统的 `START` 只写出。链路停用的系统给出 `SYSIDERR`。

```toml
[cics.assign]
SYSID = "CICA"                        # 本地系统

[[cics.systems]]
name = "CICB"
[[cics.systems.files]]
name = "CUST"
key = { start = 1, length = 2 }
record-length = 5
records = ["01REM"]
recoverable = true
[[cics.systems.ts]]
name = "Q"
items = ["one"]

[[cics.systems]]
name = "CICC"
out-of-service = true
```

- 一个系统的 `files`、`ts` 和 `td` 与 `cics` 中的写法相同。没有 `ts` 时，针对它的临时存储队列的命令被拒绝，与本地相同。
- “The mirror transaction executes the request on your behalf”，并且“the resource definitions on the local system are not referenced, unless the SYSID option names the local system”（Intercommunication Guide 5.3，SC34-7415-00，“Introduction to programming for function shipping”，第 251 页）。
  - 远程文件的浏览、`READ UPDATE` 和 `READ` 的 `SET` 不是本地同名文件的。
  - `TOKEN` 在所有系统之间唯一。
- “Requests that are shipped to a remote system can raise any of the exception conditions for the command that can occur if the resource is local”（“Function shipping exception conditions”，第 253 页）：`NOTFND`、`KEYLENGTH` 的 `INVREQ` 26、`LENGERR` 等，以及它们的 `RESP2`。
- 同步点也是远程系统的同步点，所以 `SYNCPOINT ROLLBACK` 会恢复它们 `recoverable = true` 的文件和队列中的改动。
  - “the intercommunication component exchanges sync point messages with any mirror transactions that have not yet ended”（“CICS function shipping”，第 45 页）。
  - 同步级别 2“is the equivalent of full CICS syncpointing, including rollback”（“Synchronization levels”，第 28 页）。
- 带 `SYSID` 的 `START`“is thus essentially a special case of CICS function shipping”（“Starting a transaction on a remote system”，第 259 页）。任务在另一个系统上运行，所以命令只写出，这里不启动任务。
- 远程队列为定长记录时，`WRITEQ TD` 需要记录长度（第 252 页）。COBOL 中翻译器从 `FROM` 给出 `LENGTH`（“LENGTH options in CICS commands”，API 参考 5.3，第 11 页）。
- 仍被拒绝：
  - 指向这种系统的 `LINK`，它会在那里把程序作为分布式程序链接的服务器运行；
  - `CANCEL`，因为描述没有给出那个系统有哪些 `START` 请求；
  - 指向链路停用系统的 `START NOCHECK`，见下文。
- 只有真实链路才有的条件不会凭空产生：达到 `QUEUELIMIT` 的繁忙链路、`ISCINVREQ`，以及镜像事务的异常终止 `AIPM`、`ATNI` 和 `AZI6`（第 253 页）。前两个可以由 `cics.conditions` 给出。

`out-of-service = true`。“The link to the remote system is out of service”是 `SYSIDERR`（第 253 页），各命令的 `RESP2` 如下：

| 命令 | `RESP2` | 出处 |
| --- | --- | --- |
| 文件 | 130 | “SYSIDERR also occurs when the link to the remote system is closed”（dfhp4_read、dfhp4_delete） |
| `READQ TS`、`WRITEQ TS` | 4 | “The link to the remote system is closed”是其情形之一（dfhp4_readqts、dfhp4_writeqts） |
| `DELETEQ TS`、临时数据、`START`、`CANCEL` | 无 | dfhp4_deleteqts、dfhp4_writeqtd、dfhp4_start、dfhp4_cancel |
| `LINK` | 28 | “The remote system specified by SYSID is not in service”（dfhp4_link） |

- `EIBRCODE` 的第 1、2 字节是 X'0800'，“no session available, all sessions are out of service, or released, or being quiesced”，属于 X'08..'“sysid is not available”（EIBRCODE 的图 5，API 参考 5.3，第 899 页）。`LINK` 的第 3 字节是 `EIBRESP`，同上。
- `START NOCHECK` 被拒绝：带 `NOCHECK` 时，站点可以让它“queued locally, and forwarded when the required link is in service”，方法是 `LOCALQ(YES)` 或出口 `XISLCLQ` 和 `XISQLCL`（“Local queuing of START commands”，第 59 页），描述没有给出这些。

#### 带 `TOKEN` 的 `READ`

带 `TOKEN` 的 `READ` 是为更新而读，依据“If you specify TOKEN it implies update”（READ，dfhp4_read），任务可以这样持有一个文件的多条记录。

- 带该 `TOKEN` 的 `REWRITE`、`DELETE` 和 `UNLOCK` 针对它的记录；不在使用中的 `TOKEN` 是 `INVREQ` 47，不带 `TOKEN` 时它们针对不带 `TOKEN` 的 `READ UPDATE`（REWRITE dfhp4_rewrite、DELETE dfhp4_delete、UNLOCK dfhp4_unlock）。
- 页面只说这个值是唯一的；这里从 1 开始计数。

被拒绝的有：

- 页面都没有说明的：
  - 对任务已为更新而读的记录再做 `READ UPDATE`；
  - 另一个文件的记录的 `TOKEN`；
  - 同时带 `TOKEN` 和 `RIDFLD` 的 `DELETE`，Enterprise Developer 对它只检查语法（HRRHCAPIAD0F）。

#### 按输入顺序的文件

按输入顺序的文件的记录按其地址排列，地址由描述给出，因为 CICS 没有任何页面说明它们如何计算：“each record is identified by its relative byte address (RBA)”，“After a record has been stored in an ESDS, its RBA remains constant”（dfhp3mk）。

- 所以对它的 `WRITE` 取描述中 `new-rbas` 的下一个地址（[上文](#five-options-of-enterprise-developer)）；Enterprise Developer 完全支持它（HRRHCAPIAW0X）。
- RIDFLD 需要 `RBA`，扩展寻址的文件需要 `XRBA`（dfhp3a8）；对其他文件用 `XRBA` 是 `INVREQ` 59，`DELETE` 是 `INVREQ` 21（READ dfhp4_read、DELETE dfhp4_delete）。
- 没有记录开始的地址是 `ILLOGIC`，`RESP2` 110，对 `READ` 和浏览都是如此，带 `GTEQ` 也一样：“If no record is found matching the RBA specified in the STARTBR command, the ILLOGIC condition is raised”（CICS/MVS 2.1.2 Application Programmer's Reference，SC33-0512-1，第 80 页）。对于浏览，0 是文件的开头，不论第一条记录的地址是多少，但在没有记录的文件中是 `ILLOGIC`；X'FF' 是末尾（Application Programming Guide 5.3，SC34-7401-00，第 595-596 页）。

被拒绝的有：

- 按键排序的文件的 `RBA`，其地址“can change during the transaction”（dfhp3a8），且不在描述中；
- 扩展寻址的文件的 `RBA`，“CICS treats ... as being the top half of 8-byte XRBAs”（dfhp3_esds_upgrade）；
- 改变长度的 `REWRITE`，因为“You cannot ... alter their lengths”（dfhp3mk）没有说明是哪个条件。

#### 假脱机报告

`SPOOLCLOSE` 保留的内容在该命令之后写到标准输出：“In all other cases, the default disposition is KEEP”（SPOOLCLOSE，dfhp4_spoolclose）。页面说令牌是“CICS-allocated”且有 8 个字符，没有说它的内容；这里按顺序计数。EIBFN 的值取自 CICS TS for OS/390 应用编程参考（SC33-1688-02）的附录 A。

被拒绝的有：

- 在 `SYNCPOINT`、`RETURN` 或任务结束时仍打开的报告，因为 SPOOLOPEN OUTPUT（dfhp4_spoolopenoutput）说 CICS 这时删除它，而 SPOOLCLOSE 说保留它；
- 第二个打开的报告，因为页面没有说这是否是 `SPOLBUSY`；
- 字母或数字以外的 `CLASS`，因为页面没有说哪些有效。

#### 文档

文档在任务期间存在。`DOCTOKEN` 按顺序计数，因为页面只说它有 16 个字节。EIBFN 取自 CICS TS 5.3 的 API 参考。

- 模板接受 `#set`、`#echo`、`#include`（最多 32 层，否则为 `TEMPLATERR`）和 `&NAME;`，但 HTML 注释内不替换；`#set` 只在程序没有设置该符号时给出值，模板中最后一个 `#set` 有效（CICS TS 5.3 应用编程指南 SC34-7403 的“Embedded template commands”“Using symbols in document templates”“Symbols in HTML comments”）。
- `SET` 给出的值会被反转义：`+` 为空格，`%XX` 为该字节；`DELIMITER` 不能是空字符、shift-out、shift-in、空格、`+`、`:`、`=`、`%` 或 `\`（“Rules for specifying symbols and symbol lists”）。

被拒绝的有：

- `#exec` 等其他模板命令；
- 不带 `DATAONLY` 时 `RETRIEVE` 给出的内容，其格式在 5.3（SC34-7402-00）和 TS for OS/390（SC33-1688-02）的 API 参考、应用编程指南、Enterprise Developer 的页面以及网络搜索（"DOCUMENT RETRIEVE" DATAONLY format bookmarks）中都没有描述；
- 需要转换的 `DOCSIZE`、`HOSTCODEPAGE`、`CLNTCODEPAGE` 和 `CHARACTERSET`；
- 名称无效的符号列表或没有值的符号，因为页面没有说 `SYMBOLERR` 和 `TEMPLATERR` 在 RESP2 中的偏移从哪里算起；
- 书签 `TOP`；
- `FROMDOC` 会重复的书签；
- 覆盖含书签数据的 `INSERT`。

#### CICS Web 支持

CICS Web 支持是作为 HTTP 服务器的 CICS 的支持，请求为 `cics.web`，由第一个任务得到；由 `START` 启动的任务没有请求，因此其命令为 `INVREQ` 1。EIBFN 取自 CICS TS 5.3 的 API 参考（SC34-7402-00）。

请求：

- URL 不是 ASCII 的 `WEB PARSE URL` 和 `MEDIATYPE` 不是 ASCII 的 `WEB SEND` 被拒绝，并指出字节：URL（RFC 3986, 2）和媒体类型（RFC 6838, 4.2）是 ASCII，API 参考没有说明 CICS 如何处理其他字节（测试 `cics_names_url_and_media_type_which_are_not_ascii_dfhp4_webparseurl`）。

- 请求中的文本是程序的字符，就像 CICS 以 LOCALCCSID 的代码页给出它们一样；没有转换选项时，正文“no code page conversion takes place”（WEB RECEIVE）。
- 表单字段和查询参数的名称按页面所说不区分大小写比较，头的名称也按 RFC 7230 不区分大小写。
- 表单字段在 GET 时位于查询字符串中，在 POST 时位于 `application/x-www-form-urlencoded` 的正文中；其他类型的正文是“The form type is unknown”，按页面所写，READ 为 `LENGERR` 153，STARTBROWSE 为 `INVREQ` 153。
- `WEB RECEIVE TOCONTAINER` 的容器对于“a type that begins with text/ or a type that contains +xml”（CICS TS 5.4 的“IANA media types and character sets”）或没有类型的请求是 CCSID 819（ISO-8859-1）的 CHAR，否则是 BIT。
- 语法中可选的长度（如 WRITE HTTPHEADER 的 `NAMELENGTH`）取其区域的长度，因为“the translator defaults certain lengths”（“LENGTH options in CICS commands”）。

发送的内容写到标准输出；默认的 `ACTION(EVENTUAL)` 在任务结束时输出，且只输出最后一个这样的响应：

- `WEB response`、状态码和原因短语；
- 程序写的头；
- `MEDIATYPE` 的 `Content-Type` 和 `CLOSE` 的 `Connection: close`（程序已写时除外）；
- 以及正文。

CICS 还会加上 Date、Content-Length 等其他头，这里不显示；页面没有说没有 `STATUSTEXT` 时 CICS 给出什么原因短语，所以不显示。没有 `CHUNKEND` 的分块响应使任务以异常终止 AWBP 结束。

被拒绝的有：

- WEB OPEN、CONVERSE、CLOSE 以及 `SESSTOKEN`、`URIMAP`、`REALM`，它们属于作为 HTTP 客户端的 CICS，而这里没有服务器；
- 代码页转换（`SRVCONVERT`、`CHARACTERSET`、`CLNTCODEPAGE`、`HOSTCODEPAGE`，以及 CHAR 容器的 ISO-8859-1 以外的字符集）；
- `DOCSTATUS`，因为 DOCDELETE 和 NODOCDELETE 不在 CVDA 列表中，不过可以写 `DOCDELETE` 和 `NODOCDELETE`；
- multipart/form-data 的表单，以及 GET 和 POST 以外方法的表单字段；
- 不带 `MAXLENGTH` 的 `INTO`，WEB RECEIVE 说这是 `INVREQ` 16，而其条件列表中没有；
- `IMMEDIATE` 之后的第二个响应，页面只说“an error is returned”；
- 尾部头，因为页面没有说哪些是“not allowed as a trailing header”，以及 `ACTION(EVENTUAL)` 响应之后的 WEB WRITE HTTPHEADER；
- 请求中出现多次的头的 WEB READ HTTPHEADER；
- 请求没有 Content-Type 时 WEB RECEIVE 的 `MEDIATYPE`；
- 页面没有给出条件的非正长度（READ HTTPHEADER 的 `NAMELENGTH`、`METHODLENGTH`、`QUERYSTRLEN`、PARSE URL 的长度）；
- PARSE URL 中的片段、没有路径的 URL、没有端口的 HTTP 和 HTTPS 以外的方案。

查阅过：

- 5.3 和 TS for OS/390 的 API 参考；
- 5.3 的应用编程指南；
- Enterprise Developer 的页面（只有支持表）；
- IBM 的页面“CVDAs and numeric values in numeric sequence”（dfha813，5.5）、“IANA media types and character sets”（dfhtl_iana，5.4）和“Code page conversion for CICS as an HTTP server”（dfhtl_cpcserver，5.5）；
- 网络搜索（"DOCDELETE" CVDA numeric value；"text media type" WEB RECEIVE TOCONTAINER）。

## 查找记录

<a id="search-retrieve-set"></a>
#### `RETRIEVE SET` 有效到何时

为 [`RETRIEVE SET`](#存储与通道) 做的网上搜索用了 `"RETRIEVE" "SET" CICS pointer "valid until"`、`"The minimum life of a SET buffer" CICS Transaction Server` 和 `"EXEC CICS RETRIEVE" SET pointer storage freed released "end of task" OR "syncpoint"` 等。它们找到了 TXSeries 9.1 的 INTO and SET 页，而该页不是关于 `RETRIEVE` 的。

<a id="search-ed-labels"></a>
#### Enterprise Developer 的标签

为找到解释这些标签的页面所做的搜索：

- docs.rocketsoftware.com 和 microfocus.com 上的 Enterprise Developer 帮助（microfocus.com 的英文页面现在跳转到找不到的页面）；
- amc.rocketsoftware.co.jp 上 Enterprise Developer 3.0、5.0、8.0、10.0 和 11.0 的页面（3.0 没有标签；8.0 英文版用 “Full” 和 “Recognized”）；
- 网络搜索 `Enterprise Developer "CICS Support" operand "Syntax checked" "Syntax accepted"`、`Micro Focus Enterprise Server CICS commands "syntax checked" meaning ignored`、`"The READ function is supported" CICS Micro Focus` 和 `docs.rocketsoftware.com enterprise developer HRRHCAPIAR01 READ CICS`。其中第二个找到了 COBEC 消息。
