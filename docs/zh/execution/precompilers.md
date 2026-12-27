# 预编译器、编译器、方言、数据库与子系统

预编译器、编译器、方言、数据库和子系统之间的关系，以及各由哪个设置选择。

相关：[input](../using/input/README.md) · [cics](cics.md) · [compatibility](../dialects/compatibility/README.md) · [文档目录](../README.md#文档目录)

方言属于 COBOL 编译器，数据库属于预编译器。每个预编译器只对一种数据库，Micro Focus 的 OpenESQL 除外。编译器和预编译器可以自由组合。Cobaltite 把三者分开设置：`--dialect`、`--sql` 和 `[database]`。子系统取决于产品，而不是方言。

![预编译器、编译器、方言、数据库与子系统](../../execution/precompilers.svg)

## 带 EXEC SQL 的程序怎样构建

带 `EXEC SQL` 的程序在访问数据之前要经过三步：

1. 预编译器把每个 `EXEC SQL` 换成对其数据库函数库的调用。
2. COBOL 编译器编译预编译器写出的代码。方言就是这个编译器的方言。
3. 运行时，链接了客户端库的程序访问数据库。

## 预编译器与数据库：一对一，OpenESQL 除外

预编译器由某一种数据库提供或为它而做，所以选了预编译器就选定了数据库。

| 预编译器 | 数据库 |
| --- | --- |
| Pro\*COBOL | Oracle Database |
| Db2 的预编译器 | Db2 |
| HiRDB 的预编译器 | HiRDB（日立） |
| ESQL/COBOL | Informix |
| OCESQL，与 GnuCOBOL 一起使用 | PostgreSQL |
| Micro Focus 的 OpenESQL | 任意，经 ODBC、JDBC 或 ADO.NET：由连接决定 |

- [input.md](../using/input/databases.md#cobol-常用的数据库) 的表里有同样的对应，以及每种数据库的过程语言。
- OpenESQL 没有选择数据库的指令：`TARGETDB` 只针对某种数据库做调优，由连接决定（[OpenESQL](../using/input/openesql.md#通过-odbc-连接数据库)）。

## 编译器与预编译器：多对多

预编译器写出的是大多数编译器都能接受的 COBOL，所以 Micro Focus 的程序可以用 Pro\*COBOL，IBM 的程序可以用 Db2。因此方言并不决定数据库。

- 预编译器的选项让它写出的代码适合编译器。Pro\*COBOL 的这类选项（Programmer's Guide 26，“Precompiler Options”）：
  - `COMP5`：二进制项写成 COMP-5 还是 COMP，手册说要看各平台的文档；
  - `FORMAT=ANSI | TERMINAL | VARIABLE`：源码行的格式；
  - `NESTED`：编译器是否接受嵌套程序。
- 有些编译器自己调用预编译器。Micro Focus 有三个这样的指令：
  - `SQL`：OpenESQL，Cobaltite 视同 `sql = "openesql"`（[compatibility.md](../dialects/compatibility/README.md#预编译器)）；
  - `DB2`：把 `EXEC SQL` 变成对 Db2 的调用（HRCDRHCDIR7Z），Cobaltite 拒绝它；
  - `COBSQL`：在编译过程中调用外部预编译器，比如 Pro\*COBOL；还待调研。
- 所以，一个看起来通过方言绑定了数据库的程序，其实是通过编译器的某个指令或选项绑定的，那个指令或选项指定了预编译器。

## 在 Cobaltite 中

Cobaltite 不生成第 1 步的 COBOL：它的解释器直接执行 `EXEC SQL`。每一步各有自己的设置：

| 步骤 | 设置 | 决定什么 |
| --- | --- | --- |
| 编译器 | `--dialect` | COBOL 本身的语法和规则 |
| 预编译器 | `--sql oracle \| openesql`，或 Micro Focus 的指令 `SQL` | 允许哪些 `EXEC SQL` 写法、SQLCA、预编译器的选项（[input.md](../using/input/databases.md#procobol-的数据库)） |
| 数据库 | `[database] kind`、`connect` | 只在连真实数据库时需要；目前只有 Oracle（[input.md](../using/input/databases.md#procobol-的数据库)） |

- 用 Pro\*COBOL、Db2 和 HiRDB 时，预编译器已经决定了数据库，`kind` 只用来给出版本。
- 用 OpenESQL 时必须另外指定数据库，因为预编译器不决定它。
- 只为让写出的 COBOL 适合某个编译器的选项，在这里大多没有意义。Pro\*COBOL 的 `COMP5=YES` 把 COMP 项变成 COMP-5；`COMP5=NO` 和 `FORMAT=TERMINAL` 被拒绝（[COMP5 与 FORMAT](../using/input/procobol-options.md#comp5-与-format)）。
- 不给 `--sql` 时，按语句的写法识别，比如 Db2 的 rowset（[input.md](../using/input/README.md)）。

## 子系统：由产品决定，不由方言决定

子系统不像 `EXEC SQL` 那样绑定到某一种数据库。CICS、IMS、IBM MQ 和 OpenTP1 各自只有一套由厂商定义的接口，COBOL 方言不改变调用的含义。编译器只在两处起作用：程序的字符集（`CHARSET`），以及二进制项的布局。

| 程序怎样调用 | 由谁实现 | 要适配什么 |
| --- | --- | --- |
| `EXEC CICS`，经翻译器 | CICS TS；Enterprise Developer，同一 API 的子集 | `CHARSET`；翻译器选项 |
| `EXEC DLI` 经翻译器，或 `CALL 'CBLTDLI'` | IMS；Enterprise Developer | 同 CICS |
| `CALL 'MQxxx'`，没有预编译器 | IBM MQ，z/OS 和分布式系统 | 编译器的二进制布局 |
| `CALL 'CBLDCxxx'`，以及 OpenTP1 的 `CD` | 只有日立的 OpenTP1（COBOL85、COBOL2002） | 服务用 COMP，XATMI 和 TX 用 COMP-5 |
| ISO 的 `CD`、`SEND`、`RECEIVE` | COBOL 系统本身 | 方言：有没有这些语句 |

- **CICS 和 IMS：**
  - Enterprise Developer 自称是 IBM CICS API 的广泛子集，部分值是固定的（ED 11.0，BKMDMDINTRS007）。所以仍以 CICS TS 的手册为规范，Cobaltite 不需要设置“实现”；ED 固定的值来自[描述文件](cics.md#micro-focus-的-enterprise-developer)。
  - 真正的差别是字符集。CICS TS 用 EBCDIC。ED 由程序的 `CHARSET` 决定，`DIALECT"ENTCOBOL"` 等主机方言会设成 `CHARSET"EBCDIC"`（HRCDRHCDIRB5）。Cobaltite 目前在 `CHARSET"EBCDIC"` 下拒绝 `EXEC CICS` 和 `EXEC DLI`。
  - 翻译器选项会改变程序看到的结果，和预编译器的选项一样：CICS TS 的 `LINKAGE`、`SYSEIB`、`LENGTH`、`SP`、`DLI`，ED 中 `CICSECM` 的 `LINKAGE`、`FUNCTION`、`OPTION`、`EXECDLI`（HRCORHCPRE01 至 HRCORHCPRE07）。Cobaltite 照做 `LINKAGE` 和 `NOLINKAGE`，拒绝（报错）其他会改变程序行为的选项（[翻译器选项](cics.md#翻译器选项)）。
  - EIB 和 PCB 的二进制字段是 COMP，在两者中都是大端（ED 2.1，HRLHLHCLANU943）。
  - ED、TXSeries 和 IMS 的手册没写的内容：[搜索记录](../evidence/cics-mq.md#cics-ims-implementations)。
- **IBM MQ：** 普通的 `CALL`。结构遵循编译器的二进制布局，所以本机编码因编译器和平台而异：Windows 上的 Micro Focus COBOL 是 17，不是 546（IBM MQ q091390_、q103960_）。手册没给出的值一律拒绝。手册没写的内容，例如 Linux 和 AIX 上 Micro Focus COBOL 的 MQENC_NATIVE：[搜索记录](../evidence/cics-mq.md#mq-opentp1-implementations)。
- **OpenTP1：** 只有日立。服务用 `PIC S9(9) COMP`，XATMI 和 TX 用 COMP-5（3000-3-D55-A0）。日立的 `CD`、`SEND`、`RECEIVE` 属于 OpenTP1，不是 ISO 的通信模块，所以对 `CD` 而言，方言确实决定了由谁执行。
- **ISO 的通信模块：** ISO 2002 起已废弃；富士通 NetCOBOL V11.1 没有它。

## 尚未解决

尚未完成的工作记在工作台账中：

- 真实的 Db2（T0062）、经 ODBC 的 OpenESQL 的其余部分（T0512、T0513、T0514、T0545、T0580）和 SQL PL 的解释器（T0067）；T-SQL 的解释器已经设计（T0068），暂时搁置；
- IBM MQ：由描述文件给出结果（T0355），然后是 Cobaltite 自己的 MQI，并以真实的 IBM MQ 核对（T0117）；MQCNO、MQOD 和 MQPMO 的后续版本（T0472）；
- CICS 的翻译器选项，以及 `CHARSET"EBCDIC"` 下的 CICS 和 DL/I（T0470）；
- 日立 OpenTP1 的通信功能（T0470）。
