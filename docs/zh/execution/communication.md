# 消息：通信模块

本文是英文版 [`docs/execution/communication.md`](../../execution/communication.md) 的翻译，以英文版为准；译自提交 `78f4056`。

`cobaltite run` 如何执行 COBOL 85 的通信模块（`CD`、`RECEIVE`、`SEND`）。

相关：[input](../using/input/README.md) · [cics](cics.md) · [semantic-rules](semantic-rules.md) · [文档目录](../README.md#文档目录)

带 `--dialect GC` 或 `--dialect ISO:1985` 的 `cobaltite run` 执行 COBOL 85 的通信模块：`CD` 条目、`RECEIVE`、`SEND`、`ENABLE`、`DISABLE`、`PURGE` 和 `ACCEPT ... MESSAGE COUNT`。这是规则 `run.communication`。

- 后来的标准没有它。
- cobc 3.2 能编译这些语句，但它们在那里什么也不做，所以这一点不予遵循。
- IBM 的编译器没有它们，对 `--dialect IBM` 它们被拒绝（报错）。

Hitachi 和 Fujitsu 也没有通信模块：对 `--dialect HITACHI`、`HITACHI64`、`FUJITSU` 和 `FUJITSU64`，`run.communication` 为 `"none"`，所以 `CD` 绝不会交给消息控制系统（[HITACHI-run.toml](../../../crates/cobaltite-rules/rules/HITACHI-run.toml)、[FUJITSU-run.toml](../../../crates/cobaltite-rules/rules/FUJITSU-run.toml)）。

- Hitachi：`CD`、`SEND`、`RECEIVE`、`ENABLE` 和 `DISABLE`，连同 `COMMIT` 和 `ROLLBACK`，是数据通信功能，其含义由 OpenTP1 规定；编译器只做语法分析（COBOL2002 言語 拡張仕様編 3021-3-605-60，第 8 章）。在 OpenTP1 中它们是 DML，源自 CODASYL COBOL 1981，只能用于 TP1/Server Base（OpenTP1 V7 プログラム作成リファレンス COBOL 言語編 3000-3-D55-A0，第 3 章，p. 419）。DML 尚未执行。
- Fujitsu：NetCOBOL 的十个模块中没有通信模块（NetCOBOL V11.1 Language Reference B1WD-3304-05ENZ0，第 2 章）。
- Hitachi COBOL2002 的程序按 `HITACHI-run.toml` 的规则执行，所以 `CD` 被拒绝，消息为 `this compiler does not have the communication module of COBOL 85, by the rule run.communication`；Fujitsu 没有执行程序的规则，所以 `cobaltite run` 仍然整体拒绝它的程序，并列出缺少的规则。

Micro Focus 到 12 级为止有该模块（`--dialect MF:LEVEL-12` 及更低，或规则中的 `syntax = "MF:LEVEL-12"`）：

- 1974 年标准的通信模块总是有；
- 加上指令 `COMS85` 时，还有 1985 年标准对它的补充，即《语言参考 - 附加主题》中该模块一章标为 ANS85 的部分（Server Express 4.0 SP2 的 atcomm，日文；cyadir）：`I-O` 的 `CD`、`ENABLE` 和 `DISABLE` 的 `I-O TERMINAL`、`RECEIVE` 的 `WITH DATA` 和 `END-RECEIVE`、`SEND` 的 `REPLACING LINE`，以及 `PURGE`。`DIALECT"ANS85"` 也会设定 `COMS85`，`DIALECT"MF"` 则设定 `NOCOMS85`（Server Express 4.0 SP2 的 rhcdirb0 和 rhcdirb7）。

该章所述与标准相同，因此以同样方式执行。

- Object COBOL 4.1 和 Net Express 3.0 说明支持通信（lrpdf1）；之后版本的简介不再提它，但 12 级的 Server Express 4.0 SP2 仍有该章和 `COMS85`。
- 运行时由 Cobaltite 的消息控制系统代替，与标准相同。该章把模块在运行时如何工作交给《COBOL 系统参考》，这里没有它的副本；www.amc.rocketsoftware.co.jp 上的 Server Express 4.0 SP2 手册（`srpubb.htm`、`srindx.htm`、`sxpubb.htm`：运行时配置）和本地各版本的手册（搜索了 COMS85、"message control system"、通信管理システム）都没有更多内容。
- 从 13 级起，编译器不支持该模块（COBCH1895）：带 `CD` 的程序被拒绝。`COMS85` 到 4.0 为止仍是指令，`DIALECT"ANS85"` 和大型机方言在那里会设定它（HRCDRHCDIR22、HRCDRHCDIRB0），它被接受但不改变任何东西；从 5.0 起没有该指令，给出时被拒绝。带 `communication = "standard"` 的规则文件用于需要它的其他程序。

带 `CD` 的程序需要一个消息控制系统（MCS），它拥有存放消息的队列。这里它是 Cobaltite 的一部分，即 crate `cobaltite-mcs`。

## 有哪些东西

一个文件说明有哪些队列、终端和目的地：

```toml
format = 1                    # has to be there
capacity = 100000             # the most messages in each queue; this is what it is without it

[[queues]]
name = ["ORDERS", "EAST"]     # a queue and its sub-queues, at most four names; or one name as a text
key = "SECRET"                # what ENABLE and DISABLE need after KEY

[[queues]]
name = ["ORDERS", "WEST"]

[[terminals]]
name = "T1"
enabled = false               # until a program enables it

[[destinations]]
name = "REPLIES"              # somebody at a terminal takes the messages

[[destinations]]
name = "PRINTER"
file = "printer.txt"          # they are written to a file, from the folder of this one
width = 72                    # the characters of a line; 80 without it

[[destinations]]
name = "FORWARD"
queue = ["ORDERS", "WEST"]    # they arrive in a queue
source = "T1"                 # as if they were from this terminal; without it no source is known
```

名字最多 12 个字符，键最多 10 个。没有 `key` 时接受任何键；没有 `enabled` 时为已启用。未知的键是错误。键决不会显示在消息中。

## 运行一个程序

`cobaltite run --dialect GC --mcs mcs.toml PROG.cbl` 拥有只属于本次运行的队列。它们在开始时为空，目的地的文件重新开始。

- 如果程序把消息发送到带 `queue` 的目的地，或者[输入的描述](../using/input/README.md#消息)中有消息，队列中就有消息。
- `--started-by ORDERS/EAST` 用于带 `INITIAL INPUT` 的 `CD`：程序为之启动的那条消息所在队列的名字，1 到 4 个名字，每个 1 到 12 个字符。名字是否放得进其项的 12 个字节，在程序启动时按源程序的编码计数（见[规则](#规则)中的“`CD` 区域中的名字”）：六个汉字在 Shift_JIS 和 EUC-JP 中放得下，尽管它们在 UTF-8 中是 18 个字节。编译后程序的 `COBALTITE_STARTED_BY` 也一样。
- `--started-by-terminal T1` 对 `INITIAL I-O` 起同样作用。

程序结束后，会报告哪些消息没有人收到。

没有 `NO DATA` 的 `RECEIVE` 会等待消息。如果没有其他人能发送消息（在这样的运行中正是如此），程序改为以错误结束。

## 同时运行多个程序

`cobaltite mcs --config mcs.toml` 是供其他进程中的程序使用的 MCS。它一直运行，直到用 Ctrl+C 停止。

```
cobaltite run --dialect GC --mcs 127.0.0.1:7585 PROG.cbl        # any number of them
cobaltite mcs send --queue ORDERS/EAST --source T1 "ONE ORDER"  # somebody at a terminal types a message
cobaltite mcs receive --destination REPLIES --wait              # and another one reads what is sent
```

`--mcs` 接受带端口的主机，否则接受文件。此时 `RECEIVE` 真正等待，直到有消息，或 Ctrl+C 结束程序。消息带有服务所在计算机的时间。端口号是我们选定的。

- `mcs send` 放入一条消息，每个文本一个段。没有任何文本时，标准输入的每一行是一条消息。
- `--ends-group` 结束一个组。
- 用 `--terminal T1` 代替 `--queue` 用于带 `CD FOR I-O` 的程序。
- `mcs receive` 像设备的行那样显示消息，每行 `--width` 个字符。没有 `--wait` 时，它显示已有的消息。
- 地址是上面那个，除非 `--mcs` 给出另一个。

### 消息会被保存

服务在答复之前把每个变化写入日志。日志是配置旁边的 `mcs.toml.journal`，或 `--journal` 所指定的文件。重新启动后，它拥有所有没有人接收的完整消息，崩溃之后也是如此。启用状态重新按配置所说的设置。目的地的文件从结束处继续。

- 如果服务在写入时停止，最后一个条目不完整。它会被略去，并报告这一点：没有人得到过对它的答复。
- 如果日志中其他任何内容损坏，或者配置中不再有日志中仍有消息的某个队列，服务不会启动。
- 一个日志同一时间只能由一个服务使用，文件 `mcs.toml.journal.lock` 就是为此而设。
- 如果日志无法写入，服务结束。

一条消息交给一个程序，并且只交一次。如果该程序在得到它的那一刻结束，或在接收完整条消息之前结束，消息就丢失了。

### 谁可以连接

只有同一台计算机上的程序，因为服务在 127.0.0.1 上监听。`--listen 0.0.0.0:7585` 让网络中的其他机器可以连接。

**连接不加密，也没有人需要证明自己的身份**：任何能连接的人都能读取和发送消息，并能看到其他人发送的键。只在你信任其中每个人的网络中这样使用。

`ENABLE` 和 `DISABLE` 的键只保护这两个语句所做的事，这正是标准的要求。它们既不显示，也不在日志中。

### 协议

它用于 TCP。发送的每样东西前面都有四个字节的长度，高位字节在前，最长 4 MiB。双方都以文本 `COBALTITE-MCS` 和一个表示版本的字节（值为 1）开始。然后程序发送一个请求，得到答复，依此类推。最多可以有 1000 个连接。连接的结束就是运行单元的结束。

数字占一个字节，未另行说明时占四个字节。文本和列表前面有其长度，是和否分别为 1 和 0。一个队列是四个文本。可能是不同东西的内容以一个说明它是哪一种的字节开头：

| | |
| --- | --- |
| 请求 | 0 接收：来源，是否只要一个段，最多字符数，是否等待 · 1 计数：队列 · 2 发送：去向，是否有文本，有则为文本，是否过长，结束，位置 · 3 清除：去向 · 4 启用或禁用：是否启用，对象，键 · 5 作为终端放入：去向（作为“来源”），来源，段的列表，是否结束一个组 · 6 作为终端取出：来源（作为“去向”），是否等待 |
| 来源 | 0 队列 · 1 终端的名字 |
| 去向 | 0 目的地的列表 · 1 终端的名字 |
| 启用的对象 | 0 队列 · 1 作为来源的终端 · 2 `CD FOR I-O` 的终端 · 3 目的地的列表 |
| 结束 | 0 无 · 1 `ESI` · 2 `EMI` · 3 `EGI` |
| 位置 | 是否在前，是否替换，以及 0 加行数，或 1 表示换页 |
| 答复 | 1、一个字节的状态、错误键的列表和数据；或者 0 和错误的文本，此时连接结束 |
| 数据 | 0 无 · 1 无消息 · 2 已接收：队列，日期，时间，来源，文本，一个字节的结束键 · 3 计数 · 4 一条完整的消息：来源，日期，时间，带位置的段的列表，是否结束一个组 · 5 被拒绝的原因文本 |

日志对消息使用相同的格式，在写有其名字的一行之后。每个条目有其长度、其内容的 CRC-32，以及这八个字节的 CRC-32。

## 规则

它们是标准的规则，按 Micro Focus 的 *Object COBOL 4.1 Language Reference* 中“Communication Module”一章的描述：三种 `CD` 的区域，以及 `STATUS KEY`、`ERROR KEY` 和 `END KEY` 的值。

- 它们用 COBOL 85 测试套件的程序 CM101M 到 CM105M、CM201M 和 CM202M 检查过。没有其他实现可供比较。
- [标准的文本](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf)在第 XIV 部分有这些内容；它是后来才找到的，这里的内容尚未全部与之比较。

标准把很多事留给实现者决定，那本手册也没有说明一切。以下是我们的选择：

| 情况 | 这里的做法 |
| --- | --- |
| 队列的名字代表多个队列 | 按配置文件中的顺序，取第一个有消息的（CM105M 期望如此）。如果程序已在其中一个队列中接收了某条消息的一部分，则该消息优先 |
| `MESSAGE COUNT` | 所有这些队列中的完整消息，加上本程序已接收一部分的那条消息 |
| 未知的队列 | `STATUS KEY` 20。此时 `RECEIVE` 不等待，并像有数据那样继续 |
| 没有消息，带 `NO DATA` | `STATUS KEY` 00；区域中其他内容都不变 |
| 未接收到结尾的消息的其余部分 | 在运行单元结束时丢失。消息在第一次 `RECEIVE` 时离开其队列，所以没有人会得到它两次 |
| 发送时没有 `EMI` 或 `EGI` 的内容 | 对其他人不存在，运行单元结束时消失 |
| 多处出错 | 先是 30（目的地数），然后是 50（长度）、60（无可发送的内容），然后才是未知的目的地。其他目的地得到消息。对 `ENABLE` 和 `DISABLE`，未知的名字先于错误的键，对其中某一个错误的键不改变任何一个。65 和 70 先于 10 和 20，80 用于多种其他情况 |
| `STATUS KEY` 15 | 仅当它们全都已经启用或已经禁用时 |
| 被指定两次的目的地 | 只得到一次消息 |
| 单独的结束（`SEND O WITH EMI`） | 结束已开始的消息。在 `ESI` 之后它不添加空段；之前没有任何内容时，它是一条空消息 |
| 队列或终端已禁用 | 发往它的消息在外面等待，在它被启用时到达。这就是程序得到的时间。已在队列中的消息仍可被接收 |
| 目的地已禁用 | `STATUS KEY` 10，消息等待到它被启用 |
| 限制 | 一次 `RECEIVE` 或 `SEND` 9999 个字符，一条消息 1 MiB 和 100000 个段，以及 `capacity`；超过时 `STATUS KEY` 为 65 |
| `CD` 区域中的名字 | 项中的字符，按 `--encoding` 给出的源程序编码读取：它们是 12 个字符位置的项（Server Express 4.0 SP2 的 atcomm）。不是该编码字符的字节以错误结束程序；放入其中的名字（`--started-by`、`--started-by-terminal`）在该编码下 12 个字节容纳不下时也一样（[input.md](../using/input/README.md#源程序的编码)） |
| `ADVANCING` | 0 到 9999 行；其他数字以错误结束程序 |
| 对 `CD` 的 `USE FOR DEBUGGING ON` | 在每条带该 `CD` 的语句之后执行该节，但带 `NO DATA` 继续的 `RECEIVE` 之后不执行。`DEBUG-CONTENTS` 是语句之后 `CD` 的区域（DB205A 期望如此） |

`CD` 之后的第一个记录可以有 `VALUE`。带 `DESTINATION TABLE` 的 `CD FOR OUTPUT` 的描述有 10 个字符，每个目的地再加 13 个，其他长度的记录是错误。

### 目的地的文件

按 `ADVANCING` 所说，在文本之前或之后换行；没有 `ADVANCING` 时在文本之前换一行。所以第一行在大多数情况下是空的。

- `PAGE` 是换行加换页符。
- 长于一行的文本在下一行继续。
- 写在已有内容的行上的文本覆盖原有内容，空格保留原有内容。
- 使用 `REPLACING LINE` 时先清空该行。

### 没有的东西

- 在消息到达时启动程序的 MCS。`--started-by` 只是告诉程序它是这样启动的。
- 翻译为 Java 会拒绝（报错）带 `CD` 的程序，并指出每个 `CD`。因此其区域中的名字在 Java 中不会以任何编码被读取（atcomm；cobaltite-java 的 `tests/communication.rs`，Shift_JIS 和 EUC-JP）。
- 包含另一个程序的程序的 `CD` 不能在被包含的程序中使用。

<a id="ibm-mq-against-a-real-queue-manager"></a>
## 用真实的队列管理器检验 IBM MQ

模式 `"ibm-mq"` 把调用交给真实的 IBM MQ 队列管理器（[模式](#ibm-mq-the-mode-ibm-mq)）。测试使用构建机上容器中的 IBM MQ Advanced for Developers（[已实现的部分](#ibm-mq-what-is-built)）。Cobaltite 自己的 MQI 尚未实现，实现后将用这个队列管理器检验。

- 现代消息中间件（RabbitMQ、Kafka、Artemis）以后可以作为传输层，但绝不作为 MQ 行为的依据。
- IBM MQ 的手册仍是规范。与队列管理器的差异是 Cobaltite 的缺陷，而不是从它那里取来的规则。

### 许可

用户作为被许可方于 2026-12-22 接受了 L-HYGL-6STWD6，用于 EC2 构建机上的测试。自动测试是否算“unit testing”仍不明确（见下文）。搭建所用的一切都由一份许可涵盖：L-HYGL-6STWD6。检索记录见 [evidence.md](../evidence/cics-mq.md#ibm-mq-developers-licence)。

| 对象 | 许可 |
| --- | --- |
| 镜像 `icr.io/ibm-messaging/mq:9.4.5.1-r1` | L-HYGL-6STWD6，IBM MQ Advanced for Developers 9.4 |
| C 可再分发客户端 9.4.5.1 | L-HYGL-6STWD6，同上（其 `Developer` 一组） |
| 从镜像复制的 `com.ibm.mq.allclient.jar` 9.4.5.1 及其所需的 jar，用于 Java 测试 | L-HYGL-6STWD6，同上 |

- 允许：“internal development and unit testing”，安装在“servers that allow the participation of multiple developers”上（L-HYGL-6STWD6）。IBM 的软件策略适用（Z125-3301-14，1.a），而 Eligible Public Cloud BYOSL 策略列出了 EC2。
- 不需要：许可工具。BYOSL 策略只在“only when deploying capacity-based products”（PVU 或 VPC）时要求它，而开发者许可不计算任何数量；IBM 为它给出的容器注解是 productMetric“FREE”。
- 不收集：使用数据。“Deployment and Usage Data”条款只在 10.0 的许可 L-GWLM-M6WVZU 中，收集从 IBM MQ 10.0.1 开始（`setmqinst -u`）；IBM MQ 9.4.x 两者都没有。
- 不允许：再分发；“commercial IT, hosting or timesharing services to any third party”；逆向工程（Z125-3301-14）。
- 不使用：Maven Central 的 `com.ibm.mq.allclient`。其 POM 写的是付费版本的许可 L-ASCR-N5A7RX，其中由用途决定适用哪份协议：用于生产适用 IPLA，“evaluation, testing, trial”适用评估许可 i125-5543-06 和 IPLA。我们没有付费授权的测试属于测试，所以该 jar 将是 90 天的评估（“IBM MQ 9.4 - 02/2025 (Evaluation)”），之后十天内销毁所有副本。同一 jar 就在开发者镜像中，适用 L-HYGL-6STWD6，IBM 把它记为可移动的 JAR 文件（relocatable JAR file）。
- 不明确：自动测试是否算“unit testing”。许可的任何语言版本都没有定义这个词。我们的测试在 Cobaltite 开发过程中检查其自身代码，由其开发者在共用的服务器上运行，不用于生产，也不为第三方服务：无论如何都是“internal development”。是否也算“unit testing”只有 IBM 能说。找到的唯一一位 IBM 员工的回答（mq-container issue #484，2022）说，“not limited to "unit testing"”的测试流水线“should be licensed”：这是线索，不是证据，且指向不利的方向。用户作为被许可方于 2026-12-22 决定运行这些测试。

因此：

- 镜像和 C 客户端在运行测试的机器上拉取，绝不保存到仓库、构建产物或其他镜像仓库。
- 客户端的任何东西都不提交：库、头文件和 copybook、jar 都不提交，也不进入 Cobaltite 生成的 Java。
- 监听器绑定到 127.0.0.1，其他人访问不到队列管理器。
- 只通过有文档的 MQI 使用队列管理器，用来检验 Cobaltite。
- 运行 IBM MQ 不等于运行厂商的 COBOL 编译器。后者仍然禁止。

脚本 `tools/mq-qm.sh` 在两种情况下拒绝启动：

- 没有 `COBALTITE_MQ_LICENSE=accept` 时。它打印“IBM MQ Advanced for Developers 9.4 (image, C client and Java client from the image): licence L-HYGL-6STWD6”后停止。由运行测试的人接受；在构建机上，由用户作为被许可方接受一次。只有这样，脚本才把 `LICENSE=accept` 传给容器。
- `COBALTITE_MQ_IMAGE` 指定的不是所固定的镜像（`9.4.5.1-r1` 及其摘要）时。别的镜像可能适用与脚本所列不同的许可：9.4.0 和 9.4.1 的镜像适用 L-CLXQ-ADXTK3，只有 9.4.2 到 9.4.5 适用 L-HYGL-6STWD6；而且从 10.0.1 起，镜像在 L-GWLM-M6WVZU 下收集使用数据，直到 `setmqinst -u DISABLED` 将其关闭，这一步还没有实现和测试。更换固定的镜像就是修改脚本，并要核对新镜像的许可。

### 搭建

仿照 `tools/oracle-db.sh` 和 `tools/oracle-test.sh`：

| 项目 | 计划 |
| --- | --- |
| 脚本 | `tools/mq-qm.sh` 启动队列管理器、等待它，并通过客户端通道检查它；`tools/mq-test.sh` 引入（source）它，并用 `--include-ignored` 运行 `apps/cobaltite-cli/tests/mq_queue_manager.rs`（feature `mq` 随 Rust 客户端一起加入） |
| 镜像 | `icr.io/ibm-messaging/mq:9.4.5.1-r1@sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986`，2026-12-22 时最新；`COBALTITE_MQ_IMAGE` 只能重复它（见上） |
| 容器 | `cobaltite-mq`，设置 `COBALTITE_MQ_KEEP=1` 时保留，与 `cobaltite-oracle` 相同；否则为 `cobaltite-mq-$$`，退出时删除 |
| 队列管理器 | `MQ_QMGR_NAME=COBALTITE`，使用默认的开发者对象：DEV.QUEUE.1 到 3、DEV.DEAD.LETTER.QUEUE、通道 DEV.APP.SVRCONN |
| 用户 | 只有 `app`，密码来自 secret `mqAppPassword`：以只读方式挂载在 `/run/secrets/mqAppPassword` 的文件，镜像从这里读取（mq-container 9.4.5，`internal/simpleauth/simpleauth.go`）；普通 Docker 为此不需要 Swarm |
| 端口 | `-p 127.0.0.1:${COBALTITE_MQ_PORT:-1414}:1414`；关闭 Web 控制台（`MQ_ENABLE_EMBEDDED_WEB_SERVER=false`）；不发布 9443 和 9157 |
| 测试用对象 | 启动后用 `docker exec -i … runmqsc COBALTITE` 执行 `tools/mq/cobaltite.mqsc`：每个测试程序使用自己名字下的队列（`CBL.<program>.*`），使测试可以像 Oracle 的测试一样同时运行 |
| 就绪 | 反复执行 `docker exec … dspmq -m COBALTITE` 直到 `STATUS(Running)`，最多 `COBALTITE_MQ_WAIT` 分钟（3）；然后建立测试用对象、复制 jar，并用 C 客户端的示例程序 `amqsputc` 和 `amqsgetc` 以 `app` 身份通过 DEV.APP.SVRCONN 向 `CBL.SETUP.QUEUE` 放入一条消息再取回 |
| 提供给测试 | `COBALTITE_MQ=127.0.0.1(1414)/DEV.APP.SVRCONN/COBALTITE`、`COBALTITE_MQ_USER=app`、`COBALTITE_MQ_PASSWORD`；没有 `COBALTITE_MQ` 时跳过测试 |
| Rust 客户端 | Linux x64 的 IBM MQ C 可再分发客户端 9.4.5.1（public.dhe.ibm.com 的 `9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz`，按 SHA-256 校验），与镜像同版本，使一份许可涵盖两者；解压到 `~/mq/redist`，与 Instant Client 在 `~/oracle` 中一样；由 feature `mq` 在运行时加载 |
| Java 客户端 | 从运行中的镜像复制的 `com.ibm.mq.allclient.jar` 9.4.5.1，连同 IBM 列为必需的 jar（`bcprov-jdk18on.jar`、`bcpkix-jdk18on.jar`、`bcutil-jdk18on.jar`、`org.json.jar`）和 `jms.jar`（`docker cp …:/opt/mqm/java/lib/…`），使其仍适用 L-HYGL-6STWD6；按 IBM 的说法是可移动的 JAR 文件（SSFKSJ_9.4.0 q134770_）；纯 Java；绝不提交，也绝不与翻译出的程序一起打包。不用 Maven Central 的副本，它适用 L-ASCR-N5A7RX |
| EC2 | 唯一的那台 Spot 机器；与 Oracle 一样从 apt 安装 Docker；只有经用户批准才启动 |

<a id="ibm-mq-what-is-built"></a>
已实现的部分，由 `apps/cobaltite-cli/tests/mq_queue_manager.rs` 测试：

- `tools/mq-qm.sh` 的拒绝：没有 `COBALTITE_MQ_LICENSE=accept` 时，以及指定的不是所固定的镜像时（不带摘要的同一标签也拒绝）。这些测试在有 bash 的地方都能运行，不启动任何东西。
- 脚本遵守的约定：固定的摘要、以只读方式挂载的 secret、绑定到 127.0.0.1 的监听器、按 SHA-256 校验的 C 客户端、取自镜像而绝不取自 Maven Central 的 jar。
- 有队列管理器时（没有 `COBALTITE_MQ` 时忽略）：C 客户端报告 `Version: 9.4.5.1`（`dspmqver`），jar 报告 `Implementation-Version: 9.4.5.1`，因此一份许可涵盖两者。
- 2026-12-22 在 EC2 上实测：按摘要拉取了固定的镜像；包括下载在内，启动后约 76 秒队列管理器进入运行状态；检查用的消息以 `app` 身份放入并取回。

尚未实现，按以下顺序：

- 根据描述应答的模式 `"mock"`，以及用两种方式运行同一批程序的测试。

<a id="ibm-mq-the-mode-ibm-mq"></a>
## IBM MQ：模式 "ibm-mq"

输入描述中有 `[mq] mode = "ibm-mq"` 时，`cobaltite run` 和编译为本机代码的程序通过 IBM MQ 的 C 客户端，把 `CALL 'MQCONN'` 及另外十一个 MQI 调用交给真实的队列管理器。IBM MQ 9.4.x 参考页面没有确定的部分会被拒绝，并指明页面，调用不会发出。

```toml
format = 1
[mq]
mode = "ibm-mq"
```

- 需要在 Linux 上以 feature `mq` 构建的 `cobaltite`，以及动态链接器能找到的 C 客户端 `libmqic_r.so`（对 `tools/mq-qm.sh` 的可再发行客户端，把 `LD_LIBRARY_PATH` 设为它的 `lib64`）。缺少时运行不会开始。
- 客户端连接到哪里，由客户端自己的配置决定（`MQSERVER`、通道定义表），Cobaltite 不读取它。
- 通道要求用户和密码时，取自 `COBALTITE_MQ_USER` 和 `COBALTITE_MQ_PASSWORD`，两者都设或都不设。它们按 IBM MQ 9.4 q095610_ 的 C 声明放进版本 1 的 MQCSP，交给 MQCONNX。
- 有 `[mq]` 但没有 `mode`、是别的模式或有别的键的描述，在读取时就被拒绝。
- 编译为本机代码的程序按同样的规则发出同样的调用（`crates/cobaltite-native/src/mq.rs`，与解释器一样经由 `cobaltite_description::mq`）：每个整数的字节序、CCSID 和 Encoding 的检查、结构的版本，以及运行开始前的拒绝。它的运行时也需要 feature `mq`（`cargo build -p cobaltite-native --features mq`）；没有时程序不会开始，消息与 `cobaltite run` 相同。
- 翻译为 Java 的程序在开始前拒绝带 `[mq]` 的描述：Java 保持纯 Java，没有 IBM MQ 的客户端（`crates/cobaltite-java/tests/descriptions.rs`）。

由 `crates/cobaltite-description/tests/mq.rs`（用代替 C 客户端的客户端）和 `apps/cobaltite-cli/tests/mq_mode.rs`（针对 `tools/mq-qm.sh` 的队列管理器）测试；`tools/mq-test.sh` 以 feature `mq` 运行两者。`mq_mode.rs` 的每个程序都用 `cobaltite run` 和编译后各运行一次，两者的退出状态、输出和消息必须相同。2026-12-23 在 EC2 上用 C 客户端 9.4.5.1 实测：一条消息放入并取回，空队列给出 MQRC_NO_MSG_AVAILABLE（2033）；队列深度表明 MQPUT1 的消息被 MQBACK 撤回、被 MQCMIT 保留；对 InhibitPut 执行 MQSET 后得到 MQRC_PUT_INHIBITED（2051）。

### 调用

| 调用 | 页面（IBM MQ 9.4） | 在模式 "ibm-mq" 中 |
| --- | --- | --- |
| MQCONN | q101760_ | 执行，针对队列管理器测试 |
| MQCONNX | q101770_ | 以版本 1 的 MQCNO 执行，针对队列管理器测试 |
| MQDISC | q101800_ | 执行，针对队列管理器测试 |
| MQOPEN | q101870_ | 以版本 1 的 MQOD 执行，针对队列管理器测试 |
| MQCLOSE | q101740_ | 执行，针对队列管理器测试 |
| MQPUT | q101880_ | 执行，针对队列管理器测试 |
| MQPUT1 | q101890_ | 执行，针对队列管理器测试 |
| MQGET | q101830_ | 执行，针对队列管理器测试 |
| MQINQ | q101840_ | 执行，针对队列管理器测试 |
| MQSET | q101900_ | 执行，针对队列管理器测试 |
| MQCMIT、MQBACK | q101750_、q101690_ | 执行，针对队列管理器测试 |
| MQBEGIN | q101700_ | 拒绝：尚未实现 |
| MQBUFMH、MQCRTMH、MQMHBUF、MQDLTMH、MQDLTMP、MQINQMP、MQSETMP | q101710_、q101780_、q101860_、q101810_、q101820_、q101850_、q101910_ | 拒绝：不创建消息句柄 |
| MQCB | q101720_ | 拒绝：回调会由 C 客户端调用运行中的程序；MQCB_FUNCTION（q101730_）只描述传给它的参数 |
| MQSUB | q101930_ | 拒绝：MQSD 的 COBOL 声明（q100010_）无法使用 |
| MQCTL、MQSTAT、MQSUBRQ | q101790_、q101920_、q101940_ | 拒绝：它们的选项结构未读 |

程序用字面量指名的调用若被拒绝，或参数个数与页面不同，运行在开始前就结束。

- 能找到本次运行中某个程序或入口的名字，或者在描述的 `[[calls]]` 中的名字，是那个程序或那个描述的调用，不是 MQI 调用：运行前不检查它，也不交给队列管理器。用 `[[calls]] program = "MQBEGIN"` 和 COBOL 程序 `MQSUB` 测试。

### 参数

作为参数的整数（Hconn、Hobj、Options、BufferLength、CompCode、Reason 等）是 MQLONG，在页面的 COBOL 声明中是 `PIC S9(9) BINARY`。MQI 读写它们的 4 个字节，所以这个模式也这样做。

- 这些参数对应的实参必须是 4 字节的二进制项；否则在调用发出前就拒绝，输出参数也一样。
- 句柄可能超过 PICTURE 的范围：C 客户端给出的 Hconn 是 `2113929222`，S9(9) 容纳不下。它按 MQI 写入的 4 个字节保留。

结构就是实参的字节，按其页面上 COBOL 声明的位置排列。只接受所有字段都是字符和整数的版本：这时 C 声明的字段和偏移相同（[evidence.md](../evidence/cics-mq.md#ibm-mq-structures)）。

| 结构 | 接受的版本 | 拒绝 |
| --- | --- | --- |
| MQMD（q097390_） | 1（324 字节）和 2（364） | 其他版本 |
| MQOD（q098100_） | 1（168 字节） | 2 及以后：指针 |
| MQPMO（q098650_） | 1（128 字节） | 2 及以后：指针和消息句柄 |
| MQGMO（q096710_、q096715_） | 1 到 4（72、80、100、112 字节） | 不是 MQHM_NONE 的 MsgHandle |
| MQCNO（q095410_） | 1（StrucId、Version、Options） | 2 到 5：指针，而且 SecurityParmsPtr 所指的 MQCSP 在 Reserved2 之后没有 COBOL 声明（q095610_、q095615_）；6 到 8：页面上没有 PIC |

- MQOD 和 MQPMO 的版本 1 在第一个指针之前结束，所以对 Micro Focus，程序执行 `MQOPEN`、`MQPUT` 和 `MQPUT1` 不需要 `platform`（[指南](../using/directives.md#指针和-return-code-的大小)）。
- `PIC X(n)` 字段原样传递。整数字段按程序在该位置声明的二进制项读取（BINARY 高位字节在前，COMP-5 按机器的字节序），作为本机的 MQLONG 或 MQINT64 交给 C 客户端。调用之后再以同样方式交回程序。没有页面说明 MQI 从 COBOL 取什么字节序（[evidence.md](../evidence/cics-mq.md#ibm-mq-structures)）。
- 程序在该位置没有声明同样大小的二进制项，或声明了两个字节序不同的项，该字段会被拒绝；不是接受的版本的 Version 也被拒绝。
- MQGET 只把消息的字节放进 Buffer，最多 BufferLength 个；Buffer 的其余部分保持原样。BufferLength 比 Buffer 长时拒绝。C 客户端给出负的 DataLength 时，运行以错误结束。
- MQINQ 和 MQSET 接受 MQLONG 的数组（Selectors、IntAttrs）；每个元素按其声明的字节序读写，和结构的字段一样。个数超过数组时拒绝。用 COMP-5 的数组对队列管理器测试过。

### 调用使用的字节

**调用只要求手册页规定程序填写的字节有值，不要求其他字节。** 其中某个字节没有值时，运行在 `CALL` 处停止，客户端不会被调用，消息中有参数名或其字段名：`BUF is used, but …`、`MsgId of MD is used, but …`。没有值的字节来自：`CBL_ALLOC_MEM` 的新内存、较短记录之后的部分（IBM，以及带 `HOSTFD` 的 Micro Focus）、`UNSAFE_NULL=YES` 时得到的 NULL、变量不存在的 `ACCEPT ... FROM ENVIRONMENT`。

| 调用或结构 | 必须有值的内容 |
| --- | --- |
| MQPUT、MQPUT1 | Buffer 中 BufferLength 以内的部分 |
| MQGET | Buffer 和 DataLength 都不要求；带 MQGMO_UNLOCK 时只要求 MQGMO |
| MQINQ | Selectors；IntAttrs 和 CharAttrs 不要求 |
| MQSET | Selectors，以及 IntAttrs 和 CharAttrs 中其计数所指的部分 |
| MQPUT 和 MQPUT1 的 MQMD | 除 BackoutCount 外的全部；带 MQPMO_NEW_MSG_ID 和 MQPMO_NEW_CORREL_ID 时不要求 MsgId 和 CorrelId；UserIdentifier 至 ApplIdentityData 只在带 MQPMO_SET_IDENTITY_CONTEXT 或 MQPMO_SET_ALL_CONTEXT 时要求，PutApplType 至 ApplOriginData 只在带 MQPMO_SET_ALL_CONTEXT 时要求；MQPUT 带 MQPMO_LOGICAL_ORDER 时不要求版本 2 的 GroupId 至 Offset |
| MQGET 的 MQMD | StrucId 和 Version；MsgId 等每个选择字段在 MatchOptions 中有相应选项时要求（版本 1 的 MQGMO 为 MsgId 和 CorrelId）；带 MQGMO_CONVERT 时要求 Encoding 和 CodedCharSetId |
| MQGMO | StrucId、Version、Options；带 MQGMO_WAIT 或 MQGMO_SET_SIGNAL 时要求 WaitInterval；MatchOptions 和该版本的保留字段；带 MQMO_MATCH_MSG_TOKEN 时要求 MsgToken |
| MQPMO | StrucId、Version、Options；带 MQPMO_PASS_IDENTITY_CONTEXT 或 MQPMO_PASS_ALL_CONTEXT 时要求 Context |
| MQOD | StrucId 至 ObjectQMgrName；MQOPEN 要求 DynamicQName；带相应选项时要求 AlternateUserId |

这些是 IBM MQ 9.4 Developing Applications Reference（第 339 至 359、391 至 427、444 至 447、464 至 473、667、689、723、745 页）没有称为输出或被忽略的字段。副本库（`CMQMDV`、`CMQPMOV`、`CMQGMOV`、`CMQODV`）中的初始值也算有值。

**调用之后，恰好是客户端写入的内容有值。** 失败之后 "Other parameters are unchanged"（第 846 页）：DataLength 和 Hobj 保持原有内容。下面的程序把 5 个字节的消息取入 100 个字节的缓冲区。用 `cobaltite run --preprocess --dialect MF --input mq.toml REPLY.cbl` 运行时，它显示 `HELLO               |`，并在最后一个 `DISPLAY` 处停止，消息为 `BUF is used, but what is in it is not known`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 QM PIC X(48) VALUE 'QM1'.
       01 H PIC S9(9) BINARY.
       01 O PIC S9(9) BINARY.
       01 OPTS PIC S9(9) BINARY VALUE 17.
       01 CC PIC S9(9) BINARY.
       01 RC PIC S9(9) BINARY.
       01 L PIC S9(9) BINARY.
       01 D PIC S9(9) BINARY.
       01 W PIC X(100).
       01 P POINTER.
       01 OD.
           COPY CMQODV.
       01 MD.
           COPY CMQMDV.
       01 PMO.
           COPY CMQPMOV.
       01 GMO.
           COPY CMQGMOV.
       LINKAGE SECTION.
       01 BUF PIC X(100).
       PROCEDURE DIVISION.
           CALL 'CBL_ALLOC_MEM' USING P BY VALUE 100 0
           SET ADDRESS OF BUF TO P
           CALL 'MQCONN' USING QM H CC RC
           IF CC = 2 DISPLAY 'NO CONNECTION ' RC STOP RUN END-IF
           MOVE 'CBL.REPLY' TO MQOD-OBJECTNAME
           CALL 'MQOPEN' USING H OD OPTS O CC RC
           MOVE 273 TO MQMD-ENCODING
           MOVE 819 TO MQMD-CODEDCHARSETID
           MOVE 'HELLO' TO BUF(1:5)
           MOVE 5 TO L
           CALL 'MQPUT' USING H O MD PMO L BUF CC RC
           MOVE 100 TO L
           CALL 'MQGET' USING H O MD GMO L BUF D CC RC
           MOVE BUF(1:D) TO W
           DISPLAY W(1:20) '|'
           DISPLAY BUF
           STOP RUN.
```

- **处理方法：** 只使用收到的内容，如 `MOVE BUF(1:D) TO W`。或者在 MQGET 之前写 `MOVE SPACES TO BUF`：此时最后一个 `DISPLAY` 显示消息和空格。
- **MQCONN 或 MQCONNX 失败之后，Hconn 是未定义的**（第 638、641、643 页）。使用它会使运行停止：`H is used, but what is in it is not known, as it comes from CALL 'MQCONN', which failed`。请像该程序那样先检查 CompCode，或在调用失败之处写 `MOVE 0 TO H`。
- `BY CONTENT` 参数在调用之前被复制。读到较短的记录或执行这种 `ACCEPT` 之后，复制要求整个数据项有值。

### Encoding

这个模式不设置也不转换 MQMD-ENCODING：队列管理器得到程序放在那里的值。Encoding 不是由每类常量各取一个组成的 MQPUT 或 MQPUT1 会被拒绝（q103990_、q091390_）。

- IBM MQ 9.4 q091390_ 给出 Windows 上 Micro Focus COBOL 的 MQENC_NATIVE 为 17，Linux 或 AIX 上的 Micro Focus COBOL 没有值。所以 Cobaltite 自带的拷贝簿不给 MQENC-NATIVE 值。
- 程序把它移入 MQMD-ENCODING，移入的是该项没有值时的字节，不构成编码：MQPUT 被拒绝，此前 MQCONN 和 MQOPEN 已经执行。

这个模式也不选择 CCSID：MQMD-CODEDCHARSETID 必须是数据的 CCSID。带 MQCCSI_Q_MGR（0）或其他 0 及以下值的 MQPUT 或 MQPUT1 会被拒绝，带 MQGMO_CONVERT 和这种值的 MQGET 也一样（q097390_）。

- 用 MQCCSI_Q_MGR 时，C 客户端给消息标上从其环境取得的 CCSID。没有找到说明取法的页面（[evidence.md](../evidence/cics-mq.md#ibm-mq-client-ccsid)），而那个 CCSID 不一定是程序的编码：Shift_JIS 的程序可能放入标为 UTF-8 的 Shift_JIS 字节。
