# Linter

`cobaltite lint` 的设计和规则。

相关：[未使用的值](unused-values.md)，`DAT001` 和 `DAT003` 为什么与旧版不同 · [formatter](formatter.md) · [json](json.md) · [semantic-rules](../execution/semantic-rules.md) · [文档目录](../README.md#文档目录)

`cobaltite lint` 报告合法但可疑、有风险或违反风格的 COBOL 代码，每条结果都带稳定的规则代码，如 `SQL003`。它先运行 `cobaltite check` 的分析，所以 `check` 的错误也一并报告；`check` 本身的结果不变。本页是设计：什么算 lint、什么不算，规则及其设置，源码中的抑制，以及输出。

状态：[步骤](#步骤)的第 1 到 5 步已完成，第一批 7 条规则全部完成，后续规则已完成 17 条。规则分批加入，每条都由自己的测试固定；[规则](#规则)中的表说明哪些已经有了。

## 错误与 lint

`check` 报告的内容保持原来的类别和严重度。只有合法但可疑的才是 lint：

| `check` 现在报告的 | 类别 | 是否 lint |
|---|---|---|
| 不能解析的源码 | syntax error | 否：总是错误 |
| 所选方言之外的语法（`--strict`） | dialect | 否：由方言检查决定 |
| 失败的 COPY、REPLACE 和指令 | preprocessing | 否 |
| 错误的程序（`Certainty::Sure`）：未定义的名字、错误的类型和长度、参数不匹配 | problem | 否：总是错误，不能抑制 |
| Cobaltite 无法判断的（`Certainty::Unsure`）：缺少或没有读取的 copybook（[副本](copybooks.md#没有完成的-copy-会让程序停下)）、尚未支持的语法 | uncertain | 否：这是关于 Cobaltite 的，不是关于程序的 |
| 能编译但什么也不做的（`Certainty::Remark`） | remark | 是：每种都有下面的规则代码 |

因此：

- 错误和 uncertain 不能关闭也不能抑制。lint 设置不会掩盖缺陷。
- `check` 的 remark 成为 lint 规则，代码见[表](#规则)。`check` 仍像现在一样输出它们，并带上代码；`lint` 可以像其他规则一样配置它们。

## 规则

每条规则有：

- **代码：** 组的三个字母加三位数字，如 `SQL003`，和 ruff 的代码一样。每组按这里各表的顺序从 `001` 起编。代码一经给出不改、不复用：退役的规则在表中保留代码并标明退役。各组：`FLW` flow、`DAT` data、`SQL` sql、`SCP` scope、`STY` style、`SIZ` size、`CPY` copy、`CIC` cics、`FIL` file、`NAM` names、`CAL` call、`PRT` portability、`MET` meta。
- **名称：** `lint.<group>.<name>`，小写，说明规则是关于什么的；同样不改、不复用。
- **来源：** 规则的出处：`ISO`（标准）、`MF`、`IBM`、`CICS`、`Oracle`（编译器或产品的手册）、`check`（`check` 的分析）、`style`（风格），或 `lint`（linter 自身的注释）。
- **默认严重度：** `error`、`warning`、`info` 或 `off`。
- **依据：** 手册页、标准，或"风格"。风格规则注明是风格。说某事未定义或已废弃的规则写明出处页，其测试也写明该页。
- **测试：** 至少一个被报告的程序和一个相似但不被报告的程序，在 `crates/cobaltite-lint/tests`。

`cobaltite lint --list-rules` 每行列出一条规则，用 tab 分隔：代码、名称、默认值、来源、内容和依据。有测试比较它和这里的表，使两者不会走样。

凡是指定规则的地方，即 `--rule`、`[lint] rules` 和抑制注释，都可以写代码（大小写不限）、名称，或像 ruff 的 `select` 那样写代码的开头：组（`SQL`）或组加若干位数字（`SQL0`）选中代码以它开头的所有规则。

### `check` 的 remark 对应的规则

这些已经存在，现在给它们代码和设置。`check` 输出每条 remark 时带上代码：`remark: text [FLW001]`。

| 代码 | 名称 | 默认 | 来源 | 内容 | 依据 |
|---|---|---|---|---|---|
| `FLW001` | `lint.flow.never-executed` | warning | check | 没有路径能到达的段落、节或语句（只含 `EXIT`、`CONTINUE`、`GO TO`、`NEXT SENTENCE`、`GOBACK`、`STOP RUN`，或不带 `RESP` 和 `NOHANDLE` 的 `EXEC CICS` `RETURN`、`XCTL`、`ABEND` 的除外：它们常常只是形式上写在那里） | `check` 的控制流分析 |
| `DAT001` | `lint.data.never-used` | warning | check | 赋给数据项后从未使用的值。Micro Focus：如果某个程序可能从它得到的数据项[到达旁边的这一项](unused-values.md#提示中的附加说明传给程序的存储)，后面会加上 `, unless it is reached through A, which T gets`；`DAT002` 和 `DAT003` 也是如此 | `check` 的数据流 |
| `DAT002` | `lint.data.used-before-set` | warning | check | 在任何语句赋值之前使用、且没有 `VALUE` 的数据项。同一条 CALL 在多个位置传递该项、且被调用程序给其中任何一个赋值时不报告：不考察被调用程序内的先后顺序。程序头中没有 `RETURNING` 的程序，要到结束时才给 `RETURNING` 之后的项赋值，所以不算（`CALL 'SUB' USING A RETURNING A`）。在 `XML PARSE` 的处理过程中，一个事件留下的值对下一个事件有效：其中的 `DISPLAY A. MOVE 1 TO A.` 不报告（Enterprise COBOL 6.4 Language Reference SC27-8713-03，第 491、493 页） | `check` 的数据流 |
| `DAT003` | `lint.data.never-set` | warning | check | 被使用但从未被赋值的数据项 | `check` 的数据流 |
| `DAT004` | `lint.data.impossible-value` | warning | check | 条件名的值是其数据项不可能取到的 | `check` |
| `DAT005` | `lint.data.never-equal` | warning | check | 与数据项永远不可能相等的字面量做相等比较 | `check` |
| `DAT006` | `lint.data.truncated` | warning | check | 值在去处丢失符号、小数、高位数字或字符 | `check` |
| `DAT007` | `lint.data.not-a-number` | warning | check | 给数值项的值不是数字 | `check` |
| `DAT008` | `lint.data.subscripts` | warning | check | 表中数据项的下标少于所需，有的编译器当作第一个元素。指全部元素的地方不报：`LENGTH OF`、`SEARCH`、JSON 和 XML 的 `NAME`、`TYPE`、`SUPPRESS`、`CONVERTING` 短语，以及 RM/COBOL 的 `COUNT OF` | `check` |
| `DAT009` | `lint.data.undefined-after-constant` | warning | check | 常量条件之后未定义的名字，cobc 对此只给警告 | `check` |
| `CAL001` | `lint.call.unknown-program` | info | check | 所调用的程序不全已知的 `CALL` | `check` |
| `CAL002` | `lint.call.arguments` | warning | check | 就已知的部分看，可能与被调程序参数不符的实参。带 `EXEC CICS` 而没有 `USING` 的程序不报告：CICS 的翻译程序会给它加上参数 `DFHEIBLK` 和 `DFHCOMMAREA`，源程序中看不到，所以传给它的实参按既被读取又被写入处理 | `check` |
| `CAL003` | `lint.call.library-routine` | warning | check | 对 Cobaltite 没有的编译器库例程的 `CALL` 或 `SET ... TO ENTRY`：运行在那里结束，`CALL` 有 `ON EXCEPTION` 时也是如此 | 每个例程的页面，在其文本中；[编译器库的例程](library-routines.md) |
| `PRT001` | `lint.portability.not-all-compilers` | warning | check | 不是所有编译器都能做的：某些数据的移动、比较、计算或传递 | `check`，按各编译器的规则 |
| `CIC001` | `lint.cics.commarea` | warning | check | 可能放不下的 COMMAREA、容器或 `START` 的数据 | `check` |
| `SQL001` | `lint.sql.oracle-ifdef` | info | check | `EXEC ORACLE IFDEF` 和 `IFNDEF` 中没有任何地方定义的符号 | `check` |
| `SQL002` | `lint.sql.values-first-element` | warning | Oracle | `VALUES` 中宿主表与标量混用，只用到第一个元素 | Pro\*COBOL Programmer's Guide 10.2，7-10 |
| `SQL009` | `lint.sql.for-literal` | warning | Oracle | 带宿主表的语句的 `FOR` 中写了字面量（`FOR 25 INSERT`）：有一页说它不合法，而各语句的语法中有它；照常执行。不用于 8.0 版（`run` 会拒绝），也不用于带描述符的 `FOR` | Pro\*COBOL Programmer's Guide 10.2，7-13、E-40 |
| `SQL007` | `lint.sql.cobsql-type` | info | MF | `PREPROCESS(cobsql)` 最后一个 `COBSQLTYPE` 的值不对，COBSQL 改用 Oracle：即提示 CSQL-I-003 | Visual COBOL 12.0，CSQL-I-003 (xqe1742952536056)；COBSQLTYPE (pbg1742952534367) |
| `PRT002` | `lint.portability.cobol-dir-rejected` | warning | MF | `cobol.dir` 中所选级别的编译器没有的指令；2.3 Update 1 之前的 Enterprise Developer 2.1 到 2.3 与 Server Express 4.0 SP2 的编译器跳过它继续编译，Cobaltite 也一样。其他级别拒绝这样的指令 | Enterprise Developer 2.1 到 2.3 的 HHBUCHCOMP09；Server Express 4.0 SP2 cycobc 的 10.2.6.2.1 |
| `PRT003` | `lint.portability.not-in-set` | warning | MF | `$SET` 中其页面不允许放在那里的指令：到 2.2 Update 1 为止，小于 4 的 `INTLEVEL` 和 `NOINTLEVEL`，以及什么都不改变的 `ARITHMETIC`（如 `"MF"`）；从 2.2 Update 2 到 2.3 Update 2，任何 `INTLEVEL`，其值被忽略；以及页面不允许在其所在位置写进 `$SET` 的其他指令（[列表](directives.md#程序中间的指令)），如 `INT`、`REFNO`、`NOWB`、`NODOTNET`、`NOILGEN`、`NOJVMGEN`、`NOILINCREMENTALBUILD`、11.0 之前的 `NOJVMCLASSPATH`，以及写法 `LIST"filename"`、`LIST()`、`PRINT"filename"` 和 `PRINT()`。它们被接受；到 2.2 Update 1 为止，4 及以上的 `INTLEVEL` 和有所改变的 `ARITHMETIC` 被拒绝。在 `P64` 或外部给出的更高 `INTLEVEL` 之后，更低的值使二进制项最多只有 18 位：更长的项在其所在处被拒绝 | HRCDRHCDIR0X（`不可`、`なし`）、HRCDRHCDIRCR、HRCDRHCDIRBL、GUID-A042F670、GUID-1DEEB8CC、HRCDRHCDIR43、HRCDRHCDIR57、GUID-26225580、GUID-6508FD4C；Enterprise Developer 2.1 到 2.3 Update 2 的 HRCDRHCDIR3T，2.2、2.2 Update 1 和 Studio Enterprise Edition 6.0 SP1 的 HRCDRHCDIR1A；REUZE Developer 6.0d 的 rhcdir1a；Object COBOL 4.1 和 Server Express 1.0 到 5.1 的 cyadir |
| `PRT004` | `lint.portability.assigned-word` | warning | MF | `ASSIGN TO` 之后、程序其他地方都没有的单词，在 2.3 Update 1、2.3 Update 2 和 6.0 中按文件名处理；在其他版本中它是数据项。请把名称写成文字，或声明该数据项并赋值，见 [ASSIGN](input/README.md#assign) | 2.3 Update 1、2.3 Update 2、6.0 的 HRCDRHCDIR1D；2.3、3.0 到 5.0、7.0 到 11.0 的 HRCDRHCDIR1D；HRLHLHPDF209 |
| `DAT011` | `lint.data.empty-group` | warning | MF | 没有从属数据项的组，在 `DIALECT"RM"` 下长度为 0 | `DIALECT"RM"` 下的 COBCH0217 和 COBCH0256（sjz1742952238557） |
| `DAT012` | `lint.data.odd-hexadecimal` | warning | MF | 位数为奇数的十六进制字面量 `X"…"`，在其前面补一个零：`X"0"` 就是 `X"00"` | 消息 1080（Server Express 4.0 SP2 的 emsynt）；HRLHLHCLANU014F001 |
| `DAT013` | `lint.data.empty-literal` | warning | MF | 没有字符的字母数字字面量 `""` 或 `c""`，它是一个空格 | 消息 1010（Server Express 4.0 SP2 的 emsynt；COBCH1010，qbf1742953214218）和 COBCH1178（son1742953227627） |
| `DAT014` | `lint.data.part-beyond-item` | warning | MF | 起点和长度都是文字、超出 `LINKAGE SECTION` 数据项末尾的部分引用，如 `PIC X` 的 `L(1:10)`：它取用数据项之后的字节。在 `SSRANGE"2"` 或 `"3"` 下是错误，见 [SSRANGE](directives.md#ssrange) | Rocket Messages 12.0 的 COBCH1111（jvq1742953222662）；HRLHLHCLANU045F005；HRCDRHCDIR6Q |
| `FIL002` | `lint.file.close-no-rewind` | warning | MF | 对行顺序文件使用 `CLOSE ... WITH NO REWIND`，编译器只在 `DIALECT"RM"` 下接受。该短语不起作用，请删除 | Enterprise Developer 11.0 的 HRLHLHPDF807（只用于记录顺序文件）；sjz1742952238557（没有 `DIALECT"RM"` 时不能用于行顺序文件） |
| `FIL003` | `lint.file.plain-write` | warning | MF | 磁盘上的记录顺序文件中不带 `ADVANCING` 的 `WRITE`，而程序的其他 `WRITE` 用该短语写同一文件：只写记录区，不另起一行。打印机、`LINAGE`、可变格式和 EBCDIC 数据除外；见[文件](files.md#是哪个-write) | Enterprise Developer 2.1 的 HRLHLHPDFC0E；COBOL for UNIX 5.0 的 system-reference-2-54 |
| `NAM002` | `lint.names.implicit-data-name` | warning | MF | 数据部中没有定义的数据名，`DIALECT"RM"` 为它在工作存储节假设一个数据项 | sjz1742952238557；RM/COBOL Language Reference Manual 第二版，第 69、70、78、79、81、83、88、105、107、120 页 |

抑制注释本身也是规则的结果：

| 代码 | 名称 | 默认 | 来源 | 内容 | 依据 |
|---|---|---|---|---|---|
| `MET001` | `lint.meta.unused-allow` | warning | lint | 什么也没关闭的抑制注释 | 本页 |
| `MET002` | `lint.meta.bad-allow` | error | lint | 没有写规则、或不是规定写法的抑制注释 | 本页 |

### 第一批规则

按此顺序实现，测试加入后即算完成：7 条都已完成。

| 代码 | 名称 | 默认 | 来源 | 内容 | 依据 |
|---|---|---|---|---|---|
| `FLW002` | `lint.flow.alter` | warning | ISO | `ALTER` | ANSI X3.23-1985 中的废弃元素（附录 C），ISO/IEC 1989:2002 中已没有；GnuCOBOL 3.2 的 `config/cobol85.conf`（`alter-statement: obsolete`）和 `cobol2002.conf`（`unconformable`） |
| `FLW003` | `lint.flow.go-to` | off | style | `GO TO` | 风格 |
| `FLW004` | `lint.flow.fall-through` | info | style | 被 `PERFORM` 执行、又会穿透到下一段落或程序末尾的段落；由同一个 `PERFORM` 执行这两个段落（用 `THRU`，或作为它所指节中的段落）时的穿透不报告 | 风格；由 `check` 的控制流分析找出 |
| `DAT010` | `lint.data.unreferenced` | info | style | 没有任何语句和其他数据项引用的数据项 | 风格 |
| `SCP001` | `lint.scope.implicit-end` | info | style | `IF`、`EVALUATE`、`READ` 等有范围结束符的语句，用句号而不是其 `END-` 结束 | 风格；显式范围结束符始于 ISO 1989:1985 |
| `SQL003` | `lint.sql.no-where` | warning | style | 嵌入 SQL 中没有自身 `WHERE` 的 `UPDATE` 或 `DELETE`（`WHERE CURRENT OF` 算有），且目标内联视图中也没有 `WHERE`（它选出要改动的行） | 风格：会改动所有行 |
| `SQL004` | `lint.sql.select-star` | warning | style | `SELECT *` 或 `SELECT t.*`，列经 `INTO` 或游标读入宿主变量；子查询和 `INSERT ... SELECT` 中的不算 | 风格：列变化后宿主变量就不再对应 |

### 以后的规则

以下后续规则已完成：

| 代码 | 名称 | 默认 | 来源 | 内容 | 依据 |
|---|---|---|---|---|---|
| `STY001` | `lint.style.magic-number` | off | style | 过程部中 0 和 1 以外的数值字面量，以及 `allowed` 所列之外的值 | 风格 |
| `SIZ001` | `lint.size.nesting` | warning | style | 嵌套深度超过 `max-depth` 的语句（`IF`、`EVALUATE`、内联 `PERFORM`、`SEARCH`） | 风格 |
| `SIZ002` | `lint.size.paragraph` | warning | style | 行数超过 `max-lines` 的段落 | 风格 |
| `SQL005` | `lint.sql.unchecked` | warning | style | 嵌入 SQL 没有生效的 `WHENEVER SQLERROR`（转到段落、执行段落或停止），之后的控制流在下一个 SQL 语句之前也没有检查 `SQLCODE` 或 `SQLSTATE`；`PERFORM` 执行的段落里、该 `PERFORM` 之后或其 `UNTIL` 里的检查都算（`WITH TEST AFTER` 的检查在它执行的语句之后才进行），`WS-SQLCODE` 之类的其他项不算，把它们 `MOVE` 到程序中某个条件会检查的项也算，它们的条件名（88 层）也算。`WHENEVER` 对源文件中它后面的所有语句有效，包括后面的程序；声明（`DECLARE`、`VAR`、`INCLUDE`）不报告 | 风格：错误没有被处理；WHENEVER 见 Pro*COBOL Programmer's Guide 10.2, 8-15 |
| `FLW005` | `lint.flow.go-to-out-of-range` | warning | MF | 从活动的 `PERFORM` 范围内 `GO TO` 到范围外 | 风格：此时由哪个 `PERFORM` 返回因编译器和设置而异（HRCDRHCDIR6T，PERFORM-TYPE；docs/dialects/compatibility/README.md） |
| `CPY001` | `lint.copy.replacing-clash` | warning | style | `COPY ... REPLACING` 后与程序中其他名字相同的名字 | 风格：两个名字相同 |
| `SQL006` | `lint.sql.host-length` | warning | Oracle | 字符型宿主变量的字符数少于它从 `SELECT ... INTO` 或 `FETCH INTO` 得到的 VARCHAR2 或 CHAR 列的 `CHAR_LENGTH` | Pro*COBOL Programmer's Guide 10.2, 4-19（文本按宿主变量截断）；需要数据库 |
| `CIC002` | `lint.cics.resp-unchecked` | warning | CICS | 可能返回异常条件的 `EXEC CICS` 命令，没有 `RESP`、`RESP2` 或 `NOHANDLE`，且程序中也没有 `HANDLE CONDITION` 或 `IGNORE CONDITION`。`XCTL` 以及带 `TRANSID`、`COMMAREA`、`CHANNEL`、`INPUTMSG` 或 `IMMEDIATE` 的 `RETURN` 属于这类命令，不带这些选项的 `RETURN` 不属于 | CICS TS 5.3 Application Programming Reference（SC34-7402-00），547–549、882 页；CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1，1991），1.5 节，42–44 页：没有 `RESP`、`NOHANDLE` 或 `HANDLE CONDITION` 时，多数条件的标准动作是异常结束任务；风格：条件没有被处理 |
| `CIC003` | `lint.cics.resp2-without-resp` | warning | CICS | 有 `RESP2` 而没有 `RESP` 的 `EXEC CICS` 命令 | CICS TS for z/OS，RESP and RESP2 options：`RESP2` 只能在给出 `RESP` 时给出；风格：命令有误 |
| `FIL001` | `lint.file.status-unchecked` | warning | ISO | 带 `FILE STATUS` 的文件，其输入输出语句之后、同一文件的下一个输入输出语句之前，没有可达语句检查状态或其一部分；`PERFORM` 执行的段落里、该 `PERFORM` 之后或其 `UNTIL` 里的检查都算（`WITH TEST AFTER` 的检查在它执行的语句之后才进行），把状态 `MOVE` 到程序中某个条件会检查的项也算 | ISO/IEC FCD 1989:2001（COBOL 2002），9.1.13 与 12.3.4.7：`CLOSE`、`DELETE`、`OPEN`、`READ`、`REWRITE`、`START`、`UNLOCK`、`WRITE` 的 I-O 状态在 `FILE STATUS` 项中；风格：没有检查状态 |
| `SCP002` | `lint.scope.missing-end-program` | warning | MF | 包含其他源单元、被包含在其他源单元中或位于其他源单元之前，却没有 `END PROGRAM` 的程序 | Micro Focus Language Reference（Enterprise Developer 10.0 的 HRLHLHPDF102），End markers，语法规则：包含其他源单元、被包含在其他源单元中或位于其他源单元之前的源单元必须有结束标记；风格：编译器需要它 |
| `NAM001` | `lint.names.duplicate-procedure` | warning | ISO | 与同一节（不在节中时为同一程序）的另一段落同名，或与程序另一节同名的段落或节 | ISO/IEC FCD 1989:2001（COBOL 2002），8.4.1.1.2 第 5 条：被显式引用时，段落名在同一节内不得重复；风格：两个过程同名 |
| `FLW006` | `lint.flow.repeated-when` | warning | style | `EVALUATE` 中重复同一语句前面 `WHEN` 值的 `WHEN`，实际先取前面的 | style：`WHEN` 按顺序检查，取第一个匹配的 |
| `STY002` | `lint.style.evaluate-no-other` | info | style | 没有 `WHEN OTHER` 的 `EVALUATE` | style：没有 `WHEN` 匹配时，该 `EVALUATE` 不执行任何语句 |
| `SCP003` | `lint.scope.exit-program-main` | warning | ISO | 主程序（含 `STOP RUN` 的程序）中的 `EXIT PROGRAM` | ISO/IEC FCD 1989:2001（COBOL 2002），EXIT PROGRAM：在未通过 CALL 调用的程序中不起作用；style：看起来是程序结尾，实际不是 |
| `SCP004` | `lint.scope.main-no-stop-run` | info | style | 既无 `STOP RUN` 也无 `GOBACK` 的主程序 | style：程序执行到过程部末尾结束；让结尾显式 |
| `CIC004` | `lint.cics.handle-after-command` | warning | CICS | 没有 `RESP`、`RESP2` 或 `NOHANDLE`，且可能在 `HANDLE CONDITION` 或 `IGNORE CONDITION` 生效之前执行的 `EXEC CICS` 命令 | CICS TS for z/OS，HANDLE CONDITION：对它之后的命令生效；CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1，1991），1.5，pp. 42-44：没有 `RESP`、`NOHANDLE` 或 `HANDLE CONDITION` 时，多数条件的标准动作是结束任务；style：条件未被处理 |
| `SQL008` | `lint.sql.identification-area` | info | Oracle | 固定格式（Pro\*COBOL 的 FORMAT=ANSI）下 `EXEC SQL` 或 `EXEC ORACLE` 块的行中标识区（第 73 到 80 列）的文本，它被忽略 | Pro\*COBOL Programmer's Guide 8.0.5，3-2：“columns 73 through 80 are ignored” |

目前没有候选。

**`lint.sql.host-length` 的数据库：** 对 `SELECT ... INTO` 以及游标的 `FETCH INTO`，当选择列表全都是普通列引用时，按顺序把每个字符型宿主变量（`PIC X`、`A` 或字母数字编辑型：其 `PICTURE` 的字符位数）和选择列表的列比较。只检查 `VARCHAR2` 或 `CHAR` 列，且其 `CHAR_LENGTH` 大于宿主变量的字符数；`NUMBER` 列和数值型宿主变量暂不检查。长度来自 `ALL_TAB_COLUMNS`（`CHAR_LENGTH` 和 `DATA_LENGTH`，表取自程序写明的模式，如 `SCOTT.EMP`，没有写明时取自连接用户的模式），所以这条规则需要数据库。不检查的列：`FROM` 或 `WITH` 中查询的列、数据库链接（`@`）的表的列，以及带有 `PIVOT`、`UNPIVOT`、`MATCH_RECOGNIZE`、`HIERARCHIES` 或列名列表的表的列：

- `cobaltite lint --sql oracle --input <desc.toml>`：描述文件中的 `[database]` 有 `connect`。没有 `--input`、没有 `connect`，或规则为 `off` 时，它什么也不做，也不连接数据库。`--project` 中设置为 `sql = "oracle"` 的文件暂不检查。
- 凭据不写在文件里，而是环境变量 `COBALTITE_DATABASE_USER` 和 `COBALTITE_DATABASE_PASSWORD`。缺少其中任一个时，lint 给出明确消息并以退出码 2 停止；数据库连不上或拒绝凭据时以退出码 3 停止。
- 需要 cargo feature `oracle`。和其余 Oracle 测试一样，没有 `COBALTITE_ORACLE` 时 Oracle 测试为 `ignored` 并说明（`tools/oracle-test.sh`）。

<a id="lint-sql-identification-area"></a>

**`lint.sql.identification-area`（`SQL008`）：** 显示固定格式下 `EXEC SQL` 或 `EXEC ORACLE` 块的行中标识区（第 73 到 80 列）的文本，因为在第 72 列被截断的语句会缺少其余部分被读取。Pro\*COBOL 在 FORMAT=ANSI 下忽略这些列，Cobaltite 也一样（[FORMAT](input/procobol-options.md#comp5-与-format)）；只有当 `END-EXEC` 本身越过第 72 列时，解析器才给出警告，因为语句此时没有结尾。

- 依据：“You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)”（Pro\*COBOL Programmer's Guide 8.0.5，3-2）。后来的指南删去了括号中的话，不再提这些列。
- 每行一条结果，位于标识区开始处，并给出该文本。它前面的文本不留空格直到标识区时，结果会补充说明一个词可能在那里被截断。
- 标识区按读取该行时的列（字节、制表符）计算，也包括第 80 列之后的内容。
- 作为语句的 `EXEC ORACLE`（`OPTION`）与 `EXEC SQL` 一样检查。单行的指令（`EXEC ORACLE IFDEF ... END-EXEC.`）把该行其余部分作为注释，所以结果位于该指令处，并显示从第 73 列起的文本。
- 块内的注释行（其文本全是注释）和块外的行不报告：块外第 73 到 80 列是编译器的标识区。
- 默认 info，因为这些列常放序号或修改标记；`--rule SQL008=warning` 会使命令失败。
- 固定格式的行在第 72 列之后没有放 `*>` 的位置，所以用 `allow-next`、`allow-paragraph` 或 `allow-file` 关闭它。
- 测试 `sql_identification_area_by_programmers_guide_805_page_3_2` 和 `sql_identification_area_of_exec_oracle_by_programmers_guide_805_page_3_2`（crates/cobaltite-lint/tests/sql.rs）。

## 设置

设置写在 `cobaltite.toml` 的 `[lint]` 节，和其他命令一样通过 `--project` 读取：

```toml
[lint]
# 某个来源的全部规则的严重度："error"、"warning"、"info" 或 "off"。
sources = { style = "info" }
# 按代码、代码开头或名称设置规则的严重度。未写的规则用默认值。
rules = { FLW003 = "warning", SQL004 = "off", SIZ = "info" }

# 只对部分文件：在 [lint] 之后，所以对这些文件优先。
[[override]]
files = "old/**"
lint = { rules = { FLW003 = "off" } }
```

- 每个文件的顺序：默认值，然后 `[lint]` 和 `files` 匹配它的每个 `[[override]]` 的 `sources`，然后按同样顺序是它们的 `rules`，最后是命令行的 `--rule CODE=severity`（可以给多次）。所以单独指定的规则优先于它的来源。
- 不是规则的代码、代码开头或名称，不是[规则](#规则)中所列来源的来源，或不是这四种之一的严重度，是 `cobaltite.toml` 的错误。不论读哪些文件，`check` 和 `lint` 都以退出码 2 停止。
- 对 `check` 的错误或 uncertain 的设置也是这种错误：它们在这里没有代码。
- 有 `--project` 时，`check` 和 `lint` 按项目对每个文件的设置（格式、方言、copybook、SQL 等）读取，和 `run` 一样。命令行上表示同样内容的选项会被拒绝，和其他命令一样。
- `--grammars` 和 `--word-length` 也在其中，凡是接受 `--project` 的命令都拒绝，文件夹不存在时也一样：项目在其 `[parser]` 的 `grammars` 和 `word-length` 中给出它们，错误信息会说明这一点（测试 `grammars_with_a_project_are_refused`）。
- `[lint]` 不改变 `check` 的输出。
- 有选项的规则在 `[lint.options."CODE"]` 中按代码或名称设置选项：`SIZ002` 的 `max-lines`（默认 100）、`SIZ001` 的 `max-depth`（默认 5）、`STY001` 的 `allowed`（数字列表，默认为空；0 和 1 总是允许）。对没有选项的规则写选项、写了不存在的选项名、值的类型不对、或数字小于最小值（1），都是文件错误，和不是规则的代码一样。`[[override]]` 也可以为其中的文件设置选项。
- 尚未支持：非通常的换行符（`[parser]` 的 `line-endings`、`sticky-line-endings`）。有 `--project` 时 `check` 和 `lint` 拒绝它们，因为它们的解析器不能对单个文件采用这些设置。

## 源码中的抑制

用注释关闭某一部分源码的规则。它是普通注释，所以任何编译器都会忽略：

- 固定格式下用注释行：指示区为 `*`，所有方言都接受（Micro Focus 用 `MFCOMMENT` 时也一样，HRCDRHCDIR4F）。
- 行内 `*>` 只用于有它的方言；解析器也只在这些方言中接受它。

注释标记之后的文本：

| 文本 | 关闭范围 |
|---|---|
| 行尾 `*>` 之后的 `cobaltite-lint: allow CODE[, CODE...]` | 该行 |
| 单独一行的 `cobaltite-lint: allow-next CODE[, CODE...]` | 下一个非注释行 |
| 段落或节中的 `cobaltite-lint: allow-paragraph CODE[, CODE...]` | 该段落或节 |
| 任意位置的 `cobaltite-lint: allow-file CODE[, CODE...]` | 该文件，或它所在的 copybook |

```cobol
      * cobaltite-lint: allow-next FLW003
           GO TO 9000-ABEND.
```

- 规则要逐个写出，每个是代码、代码开头（`SQL`）或名称，没有"all"。不是规则的报告为错误（`MET002`）。
- 什么也没关闭的抑制本身被报告为 `MET001`（warning），以便找出过时的抑制。所列规则都被设置关闭时不报告。
- `check` 的错误和 uncertain 不能抑制。

## 输出

- **文本：** 与 `check` 相同：`file:line:column: severity: text [CODE]`。
- **JSON：** `cobaltite lint --json`，即 `check --json` 的文档，`"command":"lint"`。每条结果以代码为 `id`，并有 `name`、`group`、`source`、`severity` 和 `position`，写法与 `check --json` 相同，位置与控制流、数据流导出一致：行从 1 开始，列按字符计，`copy` 为 `COPY` 语句链。规则可以附加 `related`（例如穿透的 `PERFORM`），改法确定时附加 `fixes`。
- **退出码：**
  - 0 没有发现；
  - 1 有错误，或有严重度为 error 或 warning 的 lint 结果；
  - 2 设置或命令行有误；
  - 3 文件无法读取。

  严重度为 info 的结果不影响退出码，`check` 不能确定的内容（例如源程序中没有程序）也不影响，[无法单独读取的 copybook](source-units.md#a-copybook-which-is-a-part-of-an-entry) 也不影响。

## 实现位置

- **crate：** `crates/cobaltite-lint`。每组规则在 `src/rules/` 下有自己的文件（见[编写规则](#编写规则)），带名称、代码、默认值、依据和查找函数。它们遍历 `cobaltite-semantics` 的模型：`Program`、其控制流和数据流，以及语法树。
- **设置：** `cobaltite-project` 的 `Config` 中的 `[lint]` 字段。
- **命令：** `apps/cobaltite-cli` 中与 `check` 并列的 `lint`。
- **以后：** 语言服务器显示结果，规则代码作为诊断的 code。

## 编写规则

每条规则放在 `crates/cobaltite-lint/src/rules/` 下所属组的文件里，一人一个文件：

- `flow.rs`、`scope.rs`、`sql.rs`、`data.rs`、`size.rs`、`style.rs`、`copy.rs`、`cics.rs`、`file.rs`、`names.rs` 是各组的规则；`meta.rs` 放关于 linter 自身的规则的名称；`mod.rs` 按顺序调用各组函数。新组是新文件，并在 `rules/mod.rs` 中加 `pub mod <组>;`。
- `crates/cobaltite-lint/src/lib.rs` 中的 `RULES` 表和 `RuleOption` 是注册表。只有 linter 负责人改它和 `rules/mod.rs`：新规则在这里登记名称、代码、来源、默认严重度、`what`、`basis` 和选项。
- 规则返回 `(name, node, text)`：node 是结果所在，其第一个 token 的行和列就是输出的位置。严重度、`off`、抑制注释和 `--rule` 由 `lib.rs` 的 `finding()` 统一处理，规则本身不看它们。基于模型的规则和 `check` 的 remark 一样，跳过有缺口的程序（`flow.complete`、`gaps`）。

同一次提交里还要写：

- **名称与代码：** 在组文件中声明 `pub const X: &str = "lint.<组>.<名>";`（小写，名字中用 `-`，组就是文件名），并在 `rules/mod.rs` 中导出；在 `RULES` 中给它本组下一个未用的代码（新组在 `GROUPS` 中有自己的三个字母）和来源。两者一经给出都不改、不复用。
- **依据：** 手册页（写明页 ID，如 `HRLHLHPDF…`、`HRCDRHCDIR…` 或 `GUID-…`）及其内容；标准（如 ANSI X3.23-1985 附录 C）；"实测"并写明方法；或"风格"并用几句话说明理由。不与厂商编译器比较（GnuCOBOL 任意 `-std` 都可以）。文档或规则中引用的手册页由 `cargo test -p cobaltite-rules --test manual_pages` 检查，需要测试中写出该页 ID。
- **选项：** 有选项的规则在 `RULES` 中以 `RuleOption`（名字、说明、默认值、最小值）列出，用 `settings.int`/`settings.ints` 读取，测试覆盖默认值和被拒绝的情况。
- **文档，同一次提交：** 在 `docs/using/lint.md`、`docs/zh/using/lint.md`、`docs/ja/using/lint.md` 的[规则](#规则)表中加一行：`| `CODE` | `name` | 默认 | 来源 | 内容 | 依据 |`。`the_docs_have_the_rules` 比对名称、默认值和来源与 `RULES`；`every_remark_has_a_rule` 和 `codes_and_sources` 检查名称和代码的格式与唯一性。在[设置](#设置)中提到选项。
- **测试：** `crates/cobaltite-lint/tests/<组>.rs`，用 `mod common; use common::*;`（`lint`、`lint_with`、`lint_options`、`lint_in` 返回行号、名称和严重度）。测试要找到的、不应找到的，以及注释关闭规则；测试注释中写出依据。CLI 的端到端测试（`--project`、`--rule`、`--json`）放在新文件 `apps/cobaltite-cli/tests/lint_<组>.rs`：`--json` 的结果 `id` 是规则代码，`kind` 为 `"lint"`，位置与 `check --json` 相同。
- **提交前：** 先合 `main`，少量多次；`cargo check --tests` 无警告；跑 `cobaltite-lint` 和 `cobaltite-cli` 的测试；报告 sha。

## 带所属组的名称，以及用作函数的节

**`FILE STATUS` 数据项用 `::` 书写时（如 `G::ST`），`FIL001` 同样能找到它，所以把它当作 error 的 `lint` 可能因这样的程序而失败。** 涉及 Micro Focus 9.0 及以后的级别。例子 `SHOW.cbl`：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F ASSIGN "show.dat" FILE STATUS IS G::ST.
DATA DIVISION.
FILE SECTION.
FD F.
01 R PIC X(10).
WORKING-STORAGE SECTION.
01 G.
    05 ST PIC XX.
PROCEDURE DIVISION.
    OPEN OUTPUT F
    MOVE "A" TO R
    STOP RUN.
```

```
cobaltite lint --dialect MF --format free --rule FIL001=error SHOW.cbl
```

```
SHOW.cbl:15:5: error: OPEN of file F has no test of FILE STATUS ST which control reaches after it [FIL001]
```

在 `OPEN` 之后检查状态，或用 `--rule FIL001=off` 关闭该规则：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F ASSIGN "show.dat" FILE STATUS IS G::ST.
DATA DIVISION.
FILE SECTION.
FD F.
01 R PIC X(10).
WORKING-STORAGE SECTION.
01 G.
    05 ST PIC XX.
PROCEDURE DIVISION.
    OPEN OUTPUT F
    IF ST NOT = "00" DISPLAY "no file" END-IF
    MOVE "A" TO R
    STOP RUN.
```

其他情况：

| 程序 | Cobaltite 的处理 |
| --- | --- |
| `DEPENDING ON N OF G` 或 `G::N`，N 在 G 中位于表之前 | 没有消息；使用 `ODOSLIDE` 时也能运行 |
| 未指定平台的 `MOVE RETURN-CODE TO N OF G` | 运行；只有接收方本身是组时才拒绝 |
| 用户函数中的 `SET G::C TO TRUE` | 运行 |
| `cobaltite analyze` 中的同类名称 | 语句读取的是 N，不是 G；`SEARCH G::T` 使用 T 的索引 |
| 没有路径能到达的 `STOP "WAIT FOR TAPE"` | 报 `FLW001`：它显示文字后继续执行 |
| `DECLARE D AS BINARY-LONG = PLUS(3)`，PLUS 是节 | PLUS 算作会执行：不报 `FLW001`，其中的语句会得到其他 remark，如 `DAT003` |

## 数据项中的程序名

`CALL PGM` 调用名称在数据项中的程序。`check`、`lint`、图和索引取 `VALUE` 子句和 `MOVE` 语句给它的名称，不论这些语句在何处。对数据项一部分的 `MOVE`，如 `MOVE "B" TO PGM (4:1)`，改变名称中的这些字节。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 PGM PIC X(8) VALUE "SUBA".
01 OTHER PIC X(8) VALUE "SUBA".
01 A PIC X(2) VALUE "ab".
PROCEDURE DIVISION.
    MOVE "B" TO PGM (4:1).
    CALL PGM USING A.
    MOVE "X" TO OTHER (1:1).
    MOVE "SUBB" TO OTHER (1:4).
    CALL OTHER USING A.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. SUBA.
DATA DIVISION.
LINKAGE SECTION.
01 L PIC X(2).
PROCEDURE DIVISION USING L.
    DISPLAY "SUBA " L.
    GOBACK.
END PROGRAM SUBA.
IDENTIFICATION DIVISION.
PROGRAM-ID. SUBB.
DATA DIVISION.
LINKAGE SECTION.
01 L PIC X(2).
PROCEDURE DIVISION USING L.
    DISPLAY "SUBB " L.
    GOBACK.
END PROGRAM SUBB.
```

`PGM` 有 `VALUE`，各部分在同一位置：它可以是 SUBA 和 SUBB，`CALL` 的参数与两者比较。`OTHER` 得到两个相互重叠的部分，最后有哪些字节取决于语句的顺序，所以它的名称不能全部知道。`check` 说明这一点，不做比较：

```text
SHOW.cbl:13:10: remark: the programs which OTHER names are not all known: OTHER is given values in parts; it can name SUBA [CAL001]
```

| 数据项得到 | `check` 和 `lint` 的报告 |
|---|---|
| 同一位置的部分，并且有 `VALUE` | 没有；参数不适合其中一个程序时为 `CAL002`：请改正参数。`MOVE SPACE TO PGM (4:1)` 得到名称 SUB |
| 两个位置的部分、一个部分加一个整体 `MOVE`，或集团中两个都会改变的数据项构成的前缀和后缀 | `CAL001`。图中该语句没有 `CALLS` |
| 用变量表示的部分，`PGM (N:1)` | `CAL001` |

与旧版本的 Cobaltite 相比的变化，适用于所有方言：

| 源程序中有 | 以前的结果 | 现在的结果 | 应做的事 |
|---|---|---|---|
| 对同一位置的部分的 `MOVE`，如 `MOVE "B" TO PGM (4:1)` | 参数与程序 B 比较，`check` 可能因此以状态 1 结束 | 与 SUBA 和 SUBB 比较 | 无需处理，或改正 SUBB 的参数 |
| `MOVE SPACE TO PGM (4:1)` | 没有提示 | 与 SUB 比较，`check` 可能以状态 1 结束 | 改正参数 |
| 前缀和后缀都会改变（`VALUE SPACES` 时也是），或两个位置的部分 | 参数与所有能拼出的名称比较 | `CAL001`，不做比较；图中没有 `CALLS` | 要进行比较，请把整个名称给数据项 |
| 重定义带 `VALUE` 的数据项 | 不知道那个名称 | 它是名称之一 | 无需处理，或改正参数 |

每种情况下运行结果都相同。要让程序可以知道，请把整个名称给数据项：

```cobol
    MOVE "SUBB" TO OTHER.
```

## 下标中的部分引用

**`check` 和 `lint` 对 `T(FUNCTION NUMVAL(P(1:1)))` 的报告与对 `T(2)` 的相同，因为部分引用属于 P（HRLHLHCLANU045F005）。** 有些程序以前 `check` 以状态 0 结束，现在以 1 结束。运行结果的不同见[其他结果](other-results.md#下标中的部分引用)。

| 方言 | 报告为问题的内容 | 怎么做 |
| --- | --- | --- |
| Micro Focus | 把文字移到这种数字，或用 `INITIALIZE` 放入：`"ab" does not represent an integer, so zero is moved to T (HRLHLHPDFA02)` | 移动 `ZERO` 或数字 |
| Micro Focus、IBM、GnuCOBOL | 对这种指针或索引执行 `MOVE`；索引与指针之间的 `SET`；把它们与文字比较，IBM 和 GnuCOBOL 还包括指针与数字比较 | 使用 `SET`，与另一个指针或索引比较 |
| IBM、GnuCOBOL；Micro Focus 限与 `PIC A` 之间 | 把这种带小数的数字或浮点数 `MOVE` 到字符 | 使用 `USAGE DISPLAY` 的整数或编辑项 |
| IBM | 把这种二进制、压缩十进制或带小数的数字与 `PIC X` 的数据项比较 | 同上 |
| IBM、GnuCOBOL；Micro Focus 限指针和索引 | 对这种不是 `USAGE DISPLAY` 的数据项使用 `STRING` | 先移到 `USAGE DISPLAY` 的数据项 |
| Micro Focus、IBM、GnuCOBOL | `INSPECT … REPLACING ALL "a" BY X(…)`，元素的长度不同 | 使用长度相同的文字 |
| Micro Focus、IBM | 对这种任何用法的数字使用 `UPPER-CASE`、`REVERSE`、`TRIM` | 使用 `PIC X` 的数据项 |
| IBM、GnuCOBOL | 把 `SPACES` 移到这种数字编辑项 | `MOVE ZERO`，或使用 `PIC X` 的数据项 |
| Micro Focus、IBM、GnuCOBOL | `CALL` 的这种参数是二进制，而形参不是 | 按实参描述形参 |
| Micro Focus、IBM、GnuCOBOL | `CALL` 的这种参数的小数位数与形参不同，或连同其后的存储也少于程序使用的字节 | 按形参描述实参 |
| Micro Focus | 库例程的这种参数比其页面规定的短：`CALL "CBL_CHECK_FILE_EXIST" with an item for file-details which is shorter than its 16 bytes` | 使用该长度的数据项；较短的在运行时也被拒绝 |
| Micro Focus、IBM、GnuCOBOL | 程序使用其形参的这种元素，而实参在它之前就结束；形参本身在那里作为下标、部分引用的起点或函数的参数时也一样 | 让实参与形参一样长 |

对这个程序，`cobaltite check` 以状态 1 结束：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 A PIC X(5) VALUE "abcde".
01 G.
   05 LN PIC S9(9) COMP-5 OCCURS 3 VALUE 3.
PROCEDURE DIVISION.
    CALL "SHOWN" USING LN(FUNCTION NUMVAL(P(1:1)))
    CALL "SHOWT" USING A
    STOP RUN.
END PROGRAM SHOW.
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOWN.
DATA DIVISION.
LINKAGE SECTION.
01 L PIC 9(4).
PROCEDURE DIVISION USING L.
    DISPLAY L
    GOBACK.
END PROGRAM SHOWN.
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOWT.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "131".
LINKAGE SECTION.
01 L.
   05 F PIC X(4).
   05 T PIC X(3) OCCURS 3.
PROCEDURE DIVISION USING L.
    DISPLAY T(FUNCTION NUMVAL(P(1:1)))
    GOBACK.
END PROGRAM SHOWT.
```

```text
SHOW.cbl:10:24: problem: LN(FUNCTION NUMVAL(P(1:1))) is binary, but L of SHOWN is DISPLAY
SHOW.cbl:11:24: problem: SHOWT uses 7 bytes of L, but A has only 5 bytes
```

把 SHOWN 的 `L` 改为 `PIC S9(9) COMP-5`，把 `A` 改为 `PIC X(13)`，就不再报告，以状态 0 结束。

## 在 MF、Pro*COBOL 和 CICS 代码上的验证

用每条规则的默认设置在面向 Micro Focus 和 Pro*COBOL 的非 NIST 代码上运行了 linter。语料是 355 个能解析的程序，另有 8 个不能解析，未计入。规则共报告 35,272 条结果。在六条规则中修正了误报；其余都是对所找到代码成立的结果。生成的语料来自 `parse_speed write-corpus DIR 200 120`（24 个副本只计一次时为 25,252 行）。

| 语料 | 文件 | 能解析 | lint 结果 | 有结果的规则数 |
|---|---:|---:|---:|---:|
| 生成的 Pro*COBOL 程序，每个约 120 行，MF，共享副本，EXEC SQL | 200 | 200 | 34,167 | 7 |
| `apps/cobaltite-cli/tests/oracle` 中的 Pro*COBOL 示例，带上各自的选项 | 38 | 38 | 755 | 6 |
| `crates/cobaltite-interp/tests` 和 `crates/cobaltite-java/tests` 字符串字面量中的完整程序，去重；按其测试读取时用的 MF、GC 或 RM 方言；自由格式 | 125 | 117 | 350 | 11 |

| 规则 | 默认 | 生成 | Oracle | 测试源码 | 合计 | 内容 |
|---|---:|---:|---:|---:|---:|---|
| `DAT010` | info | 28,322 | 4 | 36 | 28,362 | 从未被引用的数据项；共享副本中的记录带有很多程序不用的字段 |
| `SCP001` | info | 1,600 | 38 | 191 | 1,829 | 没有以 `END-` 结束的语句；测试程序很短，用句号结束句子 |
| `DAT003` | warning | 1,725 | 0 | 1 | 1,726 | 使用了但从未赋值的项；生成程序中 SQL 发送的记录字段没有赋值，一个测试对未初始化的 `COMP-2` 做加法 |
| `SQL005` | warning | 800 | 695 | 5 | 1,500 | 没有错误处理的 SQL；生成的错误段在 `WHENEVER SQLERROR CONTINUE` 之后执行 `ROLLBACK`，Pro*COBOL 示例是不检查错误的测试 |
| `DAT001` | warning | 1,113 | 3 | 5 | 1,121 | 赋值后从未使用的值：在读取前被覆盖或从未读取；出现在生成的程序和三个示例中 |
| `FLW001` | warning | 600 | 0 | 3 | 603 | 从不执行的段落和节；每个生成程序复制了三个从不 PERFORM 的错误段落 |
| `FIL001` | warning | 0 | 0 | 87 | 87 | 输入输出后没有检查 `FILE STATUS`；测试程序显示状态但不检查它 |
| `SCP004` | info | 0 | 0 | 19 | 19 | 没有 `STOP RUN` 或 `GOBACK`、没有其他代码调用、没有 `LINKAGE SECTION` 和参数的程序：执行到末尾而结束 |
| `SQL003` | warning | 0 | 11 | 1 | 12 | 没有 `WHERE` 的 `UPDATE` 或 `DELETE`：示例故意改动单行表的每一行或全部行 |
| `CAL002` | warning | 7 | 0 | 0 | 7 | 传给程序大小不同的记录：生成的记录大小不同 |
| `FLW002` | warning | 0 | 4 | 1 | 5 | 已废弃的 `ALTER` |
| `STY002` | info | 0 | 0 | 1 | 1 | 没有 `WHEN OTHER` 的 `EVALUATE` |

其他默认开启的规则没有找到任何结果。CICS 规则没有试：语料中没有 CICS 程序。

修正的误报：

- `SCP003` 和 `SCP004` 把所有非嵌套程序都当作主程序。现在，被另一个程序调用、有 `LINKAGE SECTION` 或有参数的程序视为子程序，不报；`SCP003` 只报含 `STOP RUN` 的程序中的 `EXIT PROGRAM`，`SCP004` 也跳过含 `EXIT PROGRAM` 的程序。`SCP003` 之前找到 6 个程序，现在 0 个；`SCP004` 之前 31 个，现在 19 个。
- `CAL001` 不认识作为程序名的国家字符或 DBCS 字面量（`CALL G"日本"`、`CALL N'SUB'`）：两者都不指向项。现在能把它们识别为程序名；之前 2 条，现在 0 条。
- `DAT001` 和 `DAT003` 报告了由 `DESCRIBE`、`OPEN ... USING DESCRIPTOR` 等使用的 Pro*COBOL 描述符的字段，其名字不带冒号（`INTO BNDDSC`），还报告了地址由描述符保存的 `SET DESCRIPTOR ... REF` 的指示变量：现在 SQL 与主机变量一样使用描述符中的项，`REF` 主机变量由后续语句读写。
- `SQL003` 报告了 `DELETE FROM (SELECT ... WHERE ...)`，其内联视图有 `WHERE`，不会改动每一行。现在目标的内联视图中的 `WHERE` 也算。

### CICS 规则

用默认设置在一批 EXEC CICS 程序上运行了 `CIC001` 到 `CIC004`：409 个程序能解析，另有 69 个未计入。它们共报告 482 条结果，没有一条是误报。

| 语料 | 文件 | 能解析 | CIC 结果 | `CIC001` | `CIC002` | `CIC003` | `CIC004` |
|---|---:|---:|---:|---:|---:|---:|---:|
| 仓库中的 EXEC CICS 程序：`apps/cobaltite-cli/tests/compile`（含 `refused` 下）和 `apps/cobaltite-cli/tests/graph` 的示例，按其测试以固定或自由格式读取 | 20 | 20 | 68 | 0 | 67 | 0 | 1 |
| `parse_speed write-cics DIR 140` 生成的 EXEC CICS 程序（`tests/common/cics_corpus.rs`）：140 个程序及其 LINK 的 `CICSUB` 程序，自由格式，`--dialect ibm` | 141 | 141 | 70 | 10 | 20 | 10 | 30 |
| `crates/cobaltite-interp/tests` 及其他测试套件字符串字面量中的 EXEC CICS 程序：展开 `CICS{...}`，每个过程用其测试的 DATA 和 LINKAGE 包装，去重；自由格式，`--dialect ibm` | 317 | 248 | 344 | 0 | 343 | 1 | 0 |

这些结果都成立：

- `CIC001`（10 条）：生成程序中模式 13 的程序把 4 字节传给 `CICSUB`，而后者声明了 100 字节的 DFHCOMMAREA、使用 10 字节。
- `CIC002`（430 条）：没有 RESP、RESP2 或 NOHANDLE，且程序中没有 HANDLE CONDITION 或 IGNORE CONDITION 的命令。示例和测试程序很小，没有写处理；生成程序中的模式 10 只有 HANDLE AID。
- `CIC003`（11 条）：生成程序中模式 4 的程序给了 RESP2 而没有 RESP，一个测试也一样。
- `CIC004`（31 条）：生成程序中模式 5、7、11 的程序在 HANDLE 之前、取消之后或未设置的路径上执行命令；`cics-handle-ibm.cbl` 中的程序 HNDB 在其 HANDLE CONDITION 之前执行 ASSIGN。

规则不需要修改。

## 步骤

1. 本设计（en/zh/ja）。
2. 已完成：crate、文本输出的 `cobaltite lint`、`--rule` 和 `--list-rules`、抑制注释，以及 `check` 的 remark 的代码。
3. 已完成：`cobaltite.toml` 的 `[lint]`（`[[override]]` 中也可以），以及 `check` 和 `lint` 的 `--project`，按项目对每个文件的设置读取。
4. 已完成：第一批规则，各带测试。
5. 已完成：`lint` 的 JSON 输出，用 `check --json` 的文档，`"command": "lint"`（docs/using/json.md）。
6. 以后的规则。已完成：`lint.style.magic-number`、`lint.size.nesting`、`lint.size.paragraph`、`lint.sql.unchecked`、`lint.flow.go-to-out-of-range`、`lint.copy.replacing-clash`、`lint.sql.host-length`、`lint.cics.resp-unchecked`、`lint.cics.resp2-without-resp`、`lint.file.status-unchecked`、`lint.scope.missing-end-program`、`lint.names.duplicate-procedure`。
