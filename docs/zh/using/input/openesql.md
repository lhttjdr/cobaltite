# OpenESQL

[English](../../../using/input/openesql.md) · 简体中文 · [日本語](../../../ja/using/input/openesql.md)

本文是英文版 [`docs/using/input/openesql.md`](../../../using/input/openesql.md) 的翻译，以英文版为准。

属于 [描述程序的输入](README.md)。相关：[文档目录](../../README.md#文档目录)

设置 `sql = "openesql"`（`--sql openesql`）后，Micro Focus 的预编译器 OpenESQL 的语句也会执行。源程序中有指令 `SQL` 时也一样，因为其默认是 `DBMAN=ODBC`（Visual COBOL 11.0 的 HRDBRHSQLO0H）；内置的 `SQLCA` 仍需 `sql = "openesql"`。

## 改变语句结果的选项

- `CHECKSINGLETON`、`NOCHECKSINGLETON` 和 `ANSI92ENTRY`（见下）。
- `CLOSE_ON_COMMIT=NO` 和 `CLOSE_ON_ROLLBACK=NO` 使游标在 `COMMIT` 和 `ROLLBACK` 之后保持打开（GUID-A6D23CA1、GUID-773F494B），但 `ANSI92ENTRY` 会关闭不是 `WITH HOLD` 的游标（HRDBRHSQLO05）。
- 对已打开的游标执行 `OPEN` 会将其关闭后再次打开，带 `CHECKDUPCURSOR` 时给出 -19516 和 `24000`，带 `ANSI92ENTRY` 时给出 -19516 和 `07005`，两者都不查描述（[游标的错误、NULL 和 EXECUTE IMMEDIATE](#游标的错误null-和-execute-immediate)）。
- `PIC X` 宿主变量发送到其第一个 NUL 为止，带 `ALLOWNULLCHAR` 时整个发送（HRDBRHSQLO04）。
- 带 `CURSORCASE` 时游标名按书写区分大小写，不带时不区分（HRDBRHSQLO0F）。
- `BEHAVIOR` 决定未声明为 `SCROLL`、`KEYSET`、`DYNAMIC`、`STATIC` 或 `FORWARD` 的游标能否滚动：在默认的 `OPTIMIZED` 和 `MAINFRAME` 下，除非是 `FOR UPDATE`，游标为只读；在 `ANSI` 下，除非是 `FOR READ ONLY`（或 `DECLARE` 中的 `READ ONLY`），游标可更新；只读游标只能向前，可更新游标是 `KEYSET` 或 `DYNAMIC`，可以滚动（HRDBRHSQLO08、GUID-F656FCDD、GUID-0B03FC41）。
- 在 `BEHAVIOR` 和 `TARGETDB` 之后，其基本指令 `DEF_CURSOR`、`RO_CURSOR` 和 `UPD_CURSOR` 改变这一点，用于预取、并发和隔离的基本指令在这里不改变任何东西；在它们之前出现的基本指令被拒绝，因为它只在它们之后起作用（RHDBRHSQLO09F008）。
- `BEHAVIOR=UNOPTIMIZED` 恢复以前产品的行为：未声明为只读的游标可以滚动和更新，游标在 `COMMIT` 和 `ROLLBACK` 之后保持打开，无论 `CLOSE_ON_COMMIT` 和 `CLOSE_ON_ROLLBACK` 怎么说。与它一起被拒绝的有：
  - 滚动 `FOR READ ONLY` 游标的 `FETCH`，因为没有页面说明它能否滚动；
  - 基本指令，因为 `BEHAVIOR` 的表中没有 `UNOPTIMIZED` 一列；
  - 在事务结束时关闭游标的 `ANSI92ENTRY`，因为没有页面说明两者谁优先；
  - `SET SCROLLOPTION`，只有这时它才在运行时决定之后声明的游标能否滚动（HRDBRHESQL0Y）；以及这时使之后的游标成为只读的 `SET CONCURRENCY READONLY`（HRDBRHESQL0V）。
  - 这些游标可以滚动，依据的是 `SET SCROLLOPTION` 的默认值 `DYNAMIC`；HRDBRHESQL0Y 还说 ODBC 驱动程序没有 `DYNAMIC` 时它为 `FORWARD`，HRDBRHESQL0V 说驱动程序没有 `LOCKCC` 时并发为 `READONLY`。使用描述时没有驱动程序，因此依赖这类驱动程序的程序不会像那样运行。
  - 页面：HRDBRHSQLO08、GUID-643BE97C 和 GUID-F83D3B45（Enterprise Developer 2.3）、GUID-A6D23CA1、GUID-773F494B、HRDBRHSQLO05。
- `AUTOCOMMIT`、`TRANSACTION=AUTO` 和 `ESQLVERSION=2.0` 在每条语句之后提交；`ESQLVERSION=2.0` 还设置 `CURSORCASE`。这一提交是否关闭已打开的游标，没有页面说明，因此那时对其执行 `FETCH` 需要自己的应答，与 `COMMIT` 之后相同。
  - `SET AUTOCOMMIT OFF` 和 `ON` 对该连接覆盖指令；`BEGIN TRANSACTION` 在自动提交模式下开始一个事务，由下一个 `COMMIT` 或 `ROLLBACK` 结束。
  - 每个连接有自己的模式：`CONNECT` 以指令的模式开始一个连接，`SET CONNECTION` 和 `AT` 选择连接，`DISCONNECT` 和 `CONNECT RESET` 结束连接。由宿主变量命名的连接不被跟踪：一旦某个连接有了自己的模式，带宿主变量的 `CONNECT`、`SET CONNECTION` 和 `DISCONNECT` 被拒绝；宿主变量选择了当前连接之后，`SET AUTOCOMMIT` 和 `BEGIN TRANSACTION` 被拒绝。
  - 在 `2.0` 之后给出其他值的 `ESQLVERSION` 被拒绝，因为页面说明了每个值设置什么，却没有说明之后的值是否撤销 `AUTOCOMMIT` 和 `CURSORCASE`。
  - 其他语句与没有它时一样执行。
  - 页面：HRDBRHSQLO06、GUID-89019343、HRDBRHSQLO0K。

## 在这里不改变任何东西的选项

- `DBMAN=ODBC`、`NOAUTOCOMMIT`、`STMTCACHE`、`PREFETCH`、`CONNECTIONPOOL`、`THREAD`（只有一个线程），以及跟踪（`CTRACE`、`HSFTRACE`、`ODBCTRACE`、`TRACELEVEL`）。
- 只用于编译的：`CHECK`、`FIPSFLAG`、`DB`、`PASS`，还有只让预编译器不把 SQLDA 当作宿主变量的 `USER-SQLDA`（GUID-80529280）。
- `PICXBINDING`，因为它只改变 `PIC X` 宿主变量所发送内容末尾的空格，或对全是空格的变量发送空文本，答案不区分这些（Oracle 把它保存为 NULL 是数据库的行为）；但带 `ALLOWNULLCHAR` 时只接受 `PICXBINDING=DEFAULT`（GUID-B62C5427）。通过 ODBC 连接数据库时，它改变发送的内容：见 [通过 ODBC 运行的内容](#通过-odbc-运行的内容)。
- `TARGETDB`，在程序得到的结果中它只保留或删除 OpenESQL 自己加上的 `FOR READ ONLY`（HRDBRHSQLO12）。它还决定接受哪些其他选项：`BEHAVIOR` 之前需要 `DB2` 或 `ORACLE`，`ORACLE` 不能与 `UPD_CURSOR=DYNAMIC` 一起用（见下面的拒绝）；`MSSQLSERVER`、`PGSQL` 和 `PGSQLAWS` 被拒绝。
- `DECDEL`，即数值传给 ODBC 的文本中的小数点，因为答案按值比较数值（HRDBRHSQLO0I）。
- `ARRAYCHECK` 和 `NOARRAYCHECK`，它们只决定预编译器是否报告 COBES0125 和 COBES0112，而对于带非表宿主变量的指示变量表，预编译器可能错误地给出这些消息（GUID-3970CF2B、GUID-5C18BD3D、HRDBRHSQLE0L）；此时组项按顺序得到各指示变量，与 BKDBDBEDB2S011 所说的相同。

## 被拒绝的选项

- `DBMAN=JDBC`，因为它用于 JVM COBOL。
- `NIST`，因为其页面只说它遵循 NIST 对 ANSI 92 入门级的解释（HRDBRHSQLO0R；Server Express 4.0 SP2 也一样，搜索在 Visual COBOL 2.3 到 5.0 的页面中也没有找到更多内容）。
- `TARGETDB=MSSQLSERVER`，因为那时在默认的 `BEHAVIOR=OPTIMIZED` 下 `AUTOFETCH` 开启，而其页面一处说 `OPEN` 的错误推迟到下一个 `FETCH` 只适用于 UNIX，另一处却没有这个限定（HRDBRHSQLO07）。
- 之前没有 `DB2`、`ORACLE` 或 `MSSQLSERVER` 的 `TARGETDB` 的 `BEHAVIOR`，这是错误（COBES0201，GUID-34A47026）。
- `UPD_CURSOR=DYNAMIC` 与 `TARGETDB=ORACLE` 一起，不论先后顺序，这是错误（COBES0208，GUID-BE5DA735）。
- `TARGETDB=PGSQL` 和 `TARGETDB=PGSQLAWS`，Visual COBOL 12.0 增加了它们（qqt1742952490982），因为这里的规则依据没有它们的 11.0。
- `ODBCV3`，因为其页面说 SQLCODE 和 SQLSTATE 可能不同，却没说哪些不同，而 OpenESQL 自己给出 `02000`、`21000` 和 `24000`，`ANSI92ENTRY` 的页面中 `ODBCV3` 把其中一个 `24000` 改为 `07005`（HRDBRHSQLO0U、HRDBRHSQLO05）。

其他选项见下文 `ERRORMAP` 之后。

## 答案

它们的答案与上表相同：

| 语句 | 需要的内容 |
| --- | --- |
| `BEGIN TRAN`、`SYNCPOINT`、`RESET CONNECTION`、`BIND CONNECTION`、`SET AUTOCOMMIT`、`SET SCROLLOPTION` 及其他设置 | `sqlcode`，或 `other-sql` 所说的值 |
| `SET :H = CURRENT CONNECTION`、`GET HDBC INTO :H`、`CONNECT ... RETURNING :H`、`INTO :H DELETE ... OUTPUT ...` | 只有一行的 `rows` |
| `:R = CALL P(...)` | 与 `CALL ... INTO` 相同：只有一行的 `rows`，以及其参数的 `sets` |
| `EXECSP P :A OUTPUT` | 与 `CALL` 相同：`sqlcode` 和 `sets` |
| `CALL`、`EXECSP`、`QUERY ODBC` 或 `INSERT ... OUTPUT` 的游标的 `OPEN` | `rows`，`statement` 写该语句 |
| `:R = CALL P(:A OUT)` 或 `EXECSP` 的游标的 `CLOSE` | `sets`，给出返回的参数和结果（`R`），它们由 `CLOSE` 给出（OPEN，HRDBRHESQL0L）；`OPEN` 不读取 `R` |
| SQL 指令的 `INIT` | `CONNECT USING 'DSN=...;UID=...;PWD=...'` 的答案，由 `DB` 和 `PASS` 构成（ibk1742952485065） |
| `GET NEXT RESULT SET FOR C` | 不需要：第一个之后的结果集写在 `OPEN` 的答案的 `result-sets` 中 |
| 已准备的 `{call P(?, ? out)}` 的 `EXECUTE`，以及其游标的 `CLOSE` | `sqlcode` 和 `sets`，后者给出 `USING` 中得到值的宿主变量：带 `OUT`、`OUTPUT` 或 `INOUT` 的标记，以及 `{? = call F(?)}` 的结果（cdz1742952471651）。这时 `EXECUTE` 需要答案，因为 `other-sql` 不说明返回什么；只发送值的调用不需要 |
| 一个数据项用于两个参数的调用，`CALL P(:N:IA, :N:IB OUT)` | `N` 的 `sets`：指带 `OUT`、`OUTPUT` 或 `INOUT` 的参数，并设置它的指示变量。若两个都返回，运行停止，因为答案不说明指哪一个：请为每个参数用一个宿主变量。若它们都不返回（所有使用处都不写词，或写 `IN`、`INPUT`），运行同样停止，因为没有参数返回值：请给它写 `OUT`、`INOUT` 或 `OUTPUT`，或去掉 `sets`。`N` 的 `with` 是所发送的值；若它被发送两次而值不同（例如其中一次按指示变量为 NULL），或组中两个 `FILLER` 的值不同，运行也停止：请为每次使用各用一个有自己名称的数据项 |
| 带有组的调用，`CALL P(:G:IND, :N OUT)` | 各数据项的 `with` 和 `sets`，写作 `"G.GA"` |
| 带表的 `FOR :N CALL P(:A, :B)` | 一个答案，与带表的 `INSERT` 相同：`with` 给出元素（`"A(1)"`），`sets` 给出它所针对的行的元素 |

```toml
[[sql]]
statement = ":RC = CALL GETDEPT(:EMP IN, :DEPT OUT)"
rows = [[0]]
sets = { DEPT = "SALES" }
```

存储过程可以给出多个结果集（GUID-B5756FC8、BKDBDBESQLS017）：

- `rows` 是第一个，`result-sets = [[["C"]], []]` 是其后的各个结果集，每个都是行的列表。
- 一个结果集的最后一行之后，`FETCH` 一直给出 100，直到 `GET NEXT RESULT SET` 使下一个结果集可用并给出 0；没有下一个时它给出 100 和 `02000`。
- 其前的 `AT` 被拒绝，因为页面只说明没有它时语句在游标的数据库执行。

由多个查询组成、每个后面跟 `;` 的游标，每个查询给出一个结果集（GUID-F76DC9CA）。它的 `statement` 是全部查询的文本，如 `"SELECT A FROM T; SELECT B FROM U;"`；其 `OPEN` 的答案中，第一个结果集写在 `rows` 中，其余的写在 `result-sets` 中。

## DESCRIBE CURSOR

`DESCRIBE CURSOR C1 INTO :SQLDA` 把打开的游标的结果集的列放入 SQLDA（Enterprise Developer 12.0 的 elf1742952514882）。使用描述的答案时，列写在针对该游标查询的带 `columns` 的答案中，与对语句的 `DESCRIBE` 相同：

```toml
[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"
rows = [["ANN", 1.5], ["BOB", 2]]

[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"
columns = [
  { name = "NAME", type = 452, length = 5, ccsid = 1208 },
  { name = "PRICE", type = 485, length = [7, 2] },
]
```

- `OPEN` 取带 `rows` 的答案，`DESCRIBE CURSOR` 取带 `columns` 的答案。一个答案只用于一条语句；`repeat = true` 使它可用于多条，包括同一文本的 `DESCRIBE S1` 和 `DESCRIBE CURSOR C1`。
- 用 `AT DB1` 声明的游标在查询前写 `AT DB1`，与 `OPEN` 的答案相同。
- 已准备语句的文本取 `OPEN` 时的文本，即使之后又用同一名称执行了 `PREPARE`。
- `GET NEXT RESULT SET` 之后不再取该查询的列，因为那是第一个结果集的列。请为语句本身给出答案：`statement = "DESCRIBE CURSOR C1 INTO :SQLDA"`。
- 不能确定处于打开状态的游标会停止运行，有 `ANSI92ENTRY` 时也一样：页面说的是 "the name of an open cursor"，没有给出其他情况的 SQLCODE。被 `COMMIT`、自动提交模式的提交或其连接的结束关闭或可能关闭的游标也是如此。针对语句本身的答案可以给出结果。
- 最后一个连接结束之后得到 -19701。
- 在程序运行前拒绝：语句前的 `AT`（其语法中没有），以及没有 `DECLARE` 的游标。

**受影响的程序**：含有 `DESCRIBE CURSOR` 的程序；没有这项支持时整个程序被拒绝。这些程序可以运行，并需要带 `columns` 的答案。

测试：`describe_cursor_of_open_esql_elf1742952514882`、`answers_for_describe_cursor_elf1742952514882_qez1742952484255`、`describe_cursor_which_is_not_open_elf1742952514882_pih1742952490398_iij1742952484981`、`describe_cursor_example_of_the_guide_elf1742952514882`；编译：`sql-describe-cursor-mf.cbl`。经数据库的情况见[下文](#通过-odbc-连接数据库)。

<a id="sqlda-order-of-bytes"></a>

## SQLDA 所指数据的字节顺序

在小端规则（Micro Focus、GnuCOBOL）下，带 SQLDA 的 `FETCH`、`OPEN` 和 `EXECUTE` 把 SQLDATA 处的每个整数和 SQLIND 处的每个指示变量当作 COMP-5 项。那里的 COMP 项需要在 SQLTYPE 中加标志：

| 数据项 | OpenESQL 的 SQLTYPE（Visual COBOL 12.0 的 cck1742952470485） | Db2 的 SQLTYPE（Db2 7 Application Development Guide 的 `db2a0180.htm`、`db2a0179.htm`） |
| --- | --- | --- |
| SQLDATA 处的 COMP-5 | 500、496 或 492，即 `DESCRIBE` 写入的值 | 相同 |
| SQLDATA 处的 COMP、COMP-4、BINARY 或 COMP-X | 相同的值 + 8192 | 没有：把它声明为 COMP-5 |
| SQLIND 处的 COMP-5 | 奇数 | 奇数 |
| SQLIND 处的 COMP | 奇数 + 4096 | 没有：把它声明为 COMP-5 |
| 49 级的长度项，SQLTYPE 448 或 456（带指示变量时为 449 或 457） | 从 Server Express 2.0 起无标志时为 COMP-5；在确定长度的版本中加 8192 为 COMP | COMP-5（表 33） |

- 在大端规则（IBM 大型机）下，COMP 与 COMP-5 相同。OpenESQL 在那里也接受这些标志，但不改变任何结果。
- 由预编译器决定，而不是方言：`sql = "openesql"` 或 `sql = "db2"`。
- OpenESQL 的 SQLTYPE 448、449、456 和 457 的长度项从 Server Express 2.0 起（到 12.0；`MF` 单独即 12.0）为 COMP-5。在 Server Express 2.0 之前（`--dialect MF:COBOL-3.2`、`MF:OC-4.1`、`MF:LEVEL-10`、`MF:NE-3.0`、`MF:NE-3.1` 及更早级别）、规则没有 Micro Focus 版本时（`--dialect GC`），以及任何版本中带 8192 时，是点 `USQ143`。
- SQLTYPE 454 和 455 与 452 和 453 一样是定长字符项：Server Express 2.2 和 Server Express 4.0 SP2 的表给出它们，Net Express 4.0 和 5.0、Server Express 4.0 SP1、SP2 和 5.0 也一样，3.0 到 12.0 的常量命名为 454。Server Express 2.0 和 2.0.11 SP1、Net Express 5.1、Enterprise Developer 2.1 到 2.3 以及 3.0 及以后使用 452 和 453。
- 使用描述中的答案时，Java 的规则相同。

如果 SQLDA 描述的是另一种数据项，程序得到字节颠倒的数字，并有一条警告。下面的程序显示 1792，而不是 7：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EMPNO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 EMP-NO PIC S9(4) COMP.
       01 SHOWN PIC ZZZZ9.
       01 SQLDA.
          05 SQLDAID PIC X(8).
          05 SQLDABC PIC S9(9) COMP-5.
          05 SQLN PIC S9(4) COMP-5 VALUE 1.
          05 SQLD PIC S9(4) COMP-5 VALUE 1.
          05 SQLVAR OCCURS 1.
             10 SQLTYPE PIC S9(4) COMP-5.
             10 SQLLEN PIC S9(4) COMP-5.
             10 SQLDATA POINTER.
             10 SQLIND POINTER.
             10 SQLNAME.
                49 SQLNAMEL PIC S9(4) COMP-5 VALUE 0.
                49 SQLNAMEC PIC X(30).
       PROCEDURE DIVISION.
           MOVE 500 TO SQLTYPE(1).
           MOVE 2 TO SQLLEN(1).
           SET SQLDATA(1) TO ADDRESS OF EMP-NO.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT NO FROM EMP END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 USING DESCRIPTOR :SQLDA END-EXEC.
           MOVE EMP-NO TO SHOWN.
           DISPLAY SHOWN.
           STOP RUN.
```

`answers.toml` 中的答案：

```toml
format = 1

[[sql]]
statement = "SELECT NO FROM EMP"
rows = [[7]]
```

```sh
cobaltite run --dialect MF --sql openesql --input answers.toml EMPNO.cbl
```

```text
SQLVAR(1) is at EMP-NO, which is COMP, but its SQLTYPE 500 is for a COMP-5 item, so the bytes of the number are taken in the other order: add 8192 to SQLTYPE, or declare EMP-NO COMP-5 (cck1742952470485 of Visual COBOL 12.0)
```

在 `MOVE 500 TO SQLTYPE(1)` 之后加上这一行就正确了，写成 `EMP-NO PIC S9(4) COMP-5` 也可以：

```cobol
           ADD 8192 TO SQLTYPE(1).
```

**受影响的程序**（小端规则下）：

| 程序 | 以前的 Cobaltite | 现在 | 怎么做 |
| --- | --- | --- | --- |
| 使用 OpenESQL，SQLDATA 处是 COMP、COMP-4、BINARY 或 COMP-X 项，SQLTYPE 为 500、496 或 492 | 正确的数字 | 字节颠倒，7 变成 1792，有警告 | 给 SQLTYPE 加 8192，或把数据项声明为 COMP-5 |
| 使用 Db2 和这样的数据项，或 SQLTYPE 448、456 的长度项为 COMP | 正确的数字或文本 | 字节颠倒，有警告；因此过长的长度被拒绝 | 把数据项或长度项声明为 COMP-5 |
| 使用 OpenESQL 或 Db2，发送的 COMP 指示变量在字节颠倒后符号不同，例如 200 | 发送值 | 发送 NULL，有警告；-2767 则发送值而不是 NULL | OpenESQL：给 SQLTYPE 加 4096。Db2 和 OpenESQL：把指示变量声明为 COMP-5，或只在其中放 0 和 -1 |
| 属于以上情况之一，但地址由没有 SQLDA 的程序取得，或数据项位于 `OCCURS DEPENDING ON` 之后 | 正确的数字或值 | 字节颠倒；200 这样的指示变量发送 NULL，**没有警告** | 同上。请检查每一处设置 SQLDATA 或 SQLIND 的地方 |
| 使用 OpenESQL 或 Db2 和 COMP-5 项，或发送 200 这样的 COMP-5 指示变量 | 字节颠倒，或 NULL | 正确的数字或值 | 无需处理 |
| 使用 Server Express 2.0 或更高版本（到 12.0；`MF` 单独即 12.0）的 OpenESQL，SQLTYPE 为 448、449、456 或 457，也包括 `DESCRIBE` 写入的 | 长度为 COMP 时正确；为 COMP-5 时颠倒或被拒绝 | 长度为 COMP-5 时正确；为 COMP 时字节颠倒，有警告，过长的长度被拒绝 | 把长度项声明为 COMP-5 |
| 使用 Server Express 2.0 之前版本（Micro Focus COBOL 3.2、Object COBOL 4.1 之前的各级、Object COBOL 4.1、Net Express 3.0 和 3.1）的 OpenESQL，或 `--dialect GC` 等规则没有 Micro Focus 版本，SQLTYPE 为 448、449、456 或 457，也包括 `DESCRIBE` 写入的 | 长度为 COMP 时正确；为 COMP-5 时颠倒或被拒绝 | 拒绝，`USQ143` | 把 SQLTYPE 设为 452（带指示变量时为 453）并描述 `PIC X` 项（在那里是我们按 Db2 7 Application Development Guide 表 33 的规定），或使用 `--unspecified USQ143=unguaranteed`，长度为 COMP 时加 8192 |
| 使用 Server Express 2.0 或更高版本的 OpenESQL，并在 SQLTYPE 448、449、456 或 457 上加 8192 | 拒绝，`not supported: SQLTYPE` | 拒绝，`USQ143` | 去掉 8192 并把长度项声明为 COMP-5，或把 SQLTYPE 设为 452（带指示变量时为 453）并描述 `PIC X` 项，在 Server Express 2.2 以及 Net Express 4.0 和 5.0、Server Express 4.0 SP1、SP2 和 5.0 中为 454（455） |
| 没有指定预编译器，SQLTYPE 为 500、496、492、448、449、456 或 457 | COMP 时正确；COMP-5 时颠倒 | 拒绝，`USQ142` | 指定预编译器：SQLTYPE 500、496 和 492 用 `sql = "openesql"` 或 `"db2"`，长度项用 `sql = "db2"`，因为用 `openesql` 时只有从 Server Express 2.0 起长度才是 COMP-5，之前和带 8192 时是 `USQ143`；用 SQLTYPE 484 描述 COMP-3 项，或用该版本 SQLTYPE 表中的定长字符代码描述 `PIC X` 项（452，带指示变量时为 453；在 Server Express 2.2 以及 Net Express 4.0 和 5.0、Server Express 4.0 SP1、SP2 和 5.0 中为 454，带指示变量时为 455；Db2 和没有 Micro Focus 版本时为 452/453）；或对 COMP-5 项使用 `--unspecified USQ142=unguaranteed` |
| 没有指定预编译器，发送 200 这样的指示变量 | COMP 时发送值，COMP-5 时发送 NULL | 拒绝，`USQ142` | 指定预编译器，或对指示变量 `MOVE 0` |
| 使用 HiRDB，并属于上面两种情况之一 | 同上面两行 | 拒绝，`USQ142` | 在 `USING` 或 `INTO` 中写宿主变量，而不用 SQLDA，例如 `FETCH C1 INTO :X` |
| 使用没有说明字节顺序的规则文件 | 大端 | 运行前拒绝 | 在规则文件中设置 `byte-order` |

- 对 SQLVAR 处的每个数据项只警告一次，并给出次数，与其中的值无关；由另一个程序填写 SQLDA，或指针在记录内移动过，也会警告。如果程序还用另一种字节顺序描述同一存储区（`REDEFINES`、同一文件的另一条记录或 `LINKAGE SECTION` 的另一条记录），则没有警告，因为那时无法确定。如果只有另一个程序这样描述它，例如作为参数的实参，请先检查两处，再按警告修改。
- `USQ142` 和 `USQ143` 在 `FETCH` 取行之前拒绝它。对于两种顺序下字节相同的数字（例如 0 和 -1）以及 NULL，`OPEN` 和 `EXECUTE` 照常运行。预编译的调用中会返回值的参数（`OUT`、`INOUT`）无论内容如何，都与 `FETCH` 一样被拒绝。
- HiRDB 的 SQLDA 使用自己的数据代码（UAP 开发指南，8.2.11 和附录 B.1），尚未执行。这里的 SQLTYPE 值是 Db2 的；它的消息只说在 `USING` 或 `INTO` 中写宿主变量。
- `FETCH` 只在指示变量中放入 0 和 -1，它们在两种顺序下相同。
- 测试：`order_of_bytes_behind_an_sqlda`、`example_of_the_guide`（`apps/cobaltite-cli/tests/openesql_sqlda.rs`）。

## 带下标的宿主变量

带下标的或只是数据项一部分的宿主变量及其指示变量，如 `:QTY(2)`、`:QTY-ONE:QTY-IND(2)`、`:NAME(1:2)`，在程序运行之前被拒绝，解释执行、编译和 Java 都一样。"subscripting is not allowed in SQL statements"（Visual COBOL 12.0 的 iwu1742952492283），编译器对此有错误 COBES0124（10.0 的 njz1743377762425）。对 Db2 也是如此："Do not use ... reference modification, and subscripts within SQL statements"（Application Programming and SQL Guide 12，SC27-8845-02，p. 290）。NetCOBOL 也一样："A host variable cannot be reference modified or subscripted in an SQL statement"（V11.1 Language Reference，B1WD-3304-05ENZ0，8.3.5）。

- 消息为 `not allowed: EXECUTE S1 USING :QTY(2), as the host variable :QTY(2) has a subscript or is a part of an item, and in OpenESQL "subscripting is not allowed in SQL statements" …; MOVE it to or from an item without OCCURS, and use that`。
- 不带下标的表是它的全部元素，组可以有指示变量的表，如 `:G:QTY-IND`。`CALL :NAME (:N)` 没有下标。
- `CALL` 或 `EXECSP` 中的组依次代表它的各个数据项，每项带有指示变量表中对应的元素，以及组的 `OUT` 或 `INOUT`（iwu1742952492283）。用于带名称的参数（`K = :G`）或结果（`:G = CALL F(:N)`）时，有多个数据项的组在程序运行之前被拒绝：请分别写出各数据项。
- `CALL` 和 `EXECSP` 的参数可以写在括号内，也可以不写括号（Net Express 5.1 的 dbesql.htm）：`EXECSP P (:A, :B OUT)` 和 `CALL P :A, :B OUT`。动态 SQL 中的调用 `{CALL P (?)}` 需要括号（cdz1742952471651）；在 Db2、HiRDB、Pro\*COBOL 以及没有预编译器时，带宿主变量而不写括号的 `CALL` 也需要括号；不含宿主变量的 `CALL`（如 `CALL P 5` 或 `CALL P CURSOR`）按原样发送给数据库（OES-101）。
- `CALL` 和 `EXECSP` 的参数后面可以写 `IN`、`INPUT`、`INOUT`、`OUT` 或 `OUTPUT`；不写时只发送（iaq1742951816041；Net Express 5.1 的 dbesql.htm 对两种语句都列出这些词；`EXECSP` 的页面 gmc1742952483983 只有 `OUT` 和 `OUTPUT`）。`CALL` 和预备的调用还可以写用于 Oracle 的 `CURSOR`（cdz1742952471651）。其他词或第二个词被拒绝：静态调用在程序运行之前，预备的调用在 `EXECUTE` 或 `OPEN` 处，通过 ODBC 时在 `PREPARE` 处。

```cobol
MOVE QTY(I) TO QTY-ONE.
MOVE QTY-IND(I) TO IND-ONE.
EXEC SQL EXECUTE S1 USING :QTY-ONE:IND-ONE END-EXEC.
```

**哪些程序受影响**：OpenESQL、Db2、HiRDB 和 NetCOBOL 中有这种宿主变量的程序。在 `VALUES`、`WHERE`、`SET`、`USING` 和 `CALL` 中，它们用整个表代替该元素，用第一个指示变量代替所写的那个。用描述的答案运行、而 `{call P(? out)}` 只有 `other-sql` 的程序在 `EXECUTE` 处停止，需要带 `sets` 的答案：宿主变量当时保留旧值。静态 `CALL P(:N:IA, :N:IB OUT)` 的答案给出 `N` 时，原来设置第一个参数的指示变量 `IA`，现在设置 `IB`。在 `K = :G` 或 `:G = CALL F(...)` 中使用多数据项组的程序原来可以运行，现在被拒绝。答案的 `with` 所写的数据项被发送两次而值不同时，原来与第一次使用比较，现在停止：请为每次使用各用一个有自己名称的数据项。答案的 `sets` 所指的数据项没有被任何返回值的参数使用时（所有使用处都不写词、写 `IN` 或 `INPUT`），原来设置第一次使用，现在以 `not supported: an answer which sets <item>, as no parameter of the call gives a value back` 停止：请给该参数写 `OUT`、`INOUT` 或 `OUTPUT`，或去掉 `sets`。`EXECSP P :N INOUT, :M` 原来不被理解，现在可以运行。`CALL P(:N FOO)` 原来当作没有 `FOO` 运行，现在被拒绝：请改正或去掉该词。宿主变量后面的条件或时区，如 `CALL P(:N IS NULL)` 或 `CALL P(:N AT TIME ZONE 'UTC')`，同样被拒绝，因为参数是宿主变量或字面量：请在调用之前把值放入数据项。

测试：`answers_for_one_item_twice_in_a_static_call_iaq1742951816041_gmc1742952483983`、`no_subscript_of_a_host_variable_iwu1742952492283_njz1743377762425`, `guide_of_an_element_of_a_table_in_open_esql_iwu1742952492283`, `a_subscript_in_sql_is_refused_iwu1742952492283`、`answers_for_calls_in_dynamic_sql_cdz1742952471651_hrdbrhesql0l`、`answers_for_a_group_in_a_static_call_iwu1742952492283_iaq1742951816041_gmc1742952483983`、`a_group_for_one_parameter_with_a_name_or_the_result_is_refused_iwu1742952492283_iaq1742951816041`、`with_for_one_item_of_two_uses_hrdbrhesql0l_iaq1742951816041`、`cursor_of_a_call_of_a_procedure_named_by_a_host_variable_iaq1742951816041`、`a_group_in_every_statement_through_odbc_iwu1742952492283_iaq1742951816041`、`with_for_two_filler_of_a_group_iwu1742952492283`、`answers_for_tables_in_a_group_and_a_table_of_groups_iwu1742952492283_iaq1742951816041`、`every_word_behind_a_parameter_dbesql_iaq1742951816041_cdz1742952471651`、`another_word_behind_a_parameter_is_refused_dbesql_cdz1742952471651`。

## 连接、游标和 other-sql

使用描述文件的答案时，连接结束，它的游标也随之关闭；不可能成功的语句不会从 `other-sql` 得到 0（Visual COBOL 和 Enterprise Developer 12.0）。

| 语句 | 它关闭的游标 |
| --- | --- |
| `DISCONNECT`（iij1742952484981）、`CONNECT RESET`（bcj1764777205979）、带 `RELEASE` 的 `COMMIT` 和 `ROLLBACK`（vky1742952484548） | 该连接的所有游标，包括 `WITH HOLD` 的 |
| `RESET CONNECTION`（epa1742952516327） | 所有游标 |
| `SYNCPOINT`（zzu1742952517334） | 除 `WITH HOLD` 以外的所有游标 |
| `COMMIT` 和 `ROLLBACK`，有无 `AT` 均可 | 该连接的游标，按上面的选项。`AT` 写当前连接的名称时，就是当前连接 |

- 还有其他连接时，对这样的游标执行 `FETCH` 会停止运行，因为页面只说明了有 `ANSI92ENTRY` 时的结果（-19519，见下一节）：消息为 "DISCONNECT closed the cursor C1, or may have ..."。为该 `FETCH` 写一个答案即可给出。
- 对这样的游标执行 `CLOSE` 同样会停止运行：游标 "must be declared and opened before it can be closed"（upl1742952514415），没有页面说明否则得到什么。为该 `CLOSE` 写一个答案即可给出。
- 对这样的游标执行 `OPEN` 会打开它，有 `CHECKDUPCURSOR` 时也一样（ssm1742952490517）。
- 最后一个连接结束之后，语句得到 -19701，`DISCONNECT` 和 `CONNECT RESET` 得到 -19702，直到下一个 `CONNECT`。`SET CONNECTION` 不建立连接。
  - 该语句带 `sqlcode` 的答案优先，值为错误的 `other-sql` 也优先。只有 `rows` 的答案不优先：它是数据库给出的内容，而这需要连接。
  - 没有这样的答案时，之后读取 `SQLSTATE` 被拒绝，读取 `SQLERRMC` 是点 `USQ059`。
- 不是任何连接的名称，因为该连接已结束，或者没有 `CONNECT` 建立过它：`SET CONNECTION` 和带该名称 `AT` 的语句是点 `USQ072`，默认拒绝，在 `unguaranteed` 下为 -19701；对它执行 `DISCONNECT` 和 `CONNECT RESET` 得到 -19702。
- 当前连接结束而还有其他连接时，没有页面说明哪一个是当前连接（iij1742952484981）：没有 `AT` 的语句是点 `USQ130`，始终拒绝。用 `SET CONNECTION` 选择一个。
- 在其连接结束之前准备的语句必须重新准备：对它执行 `EXECUTE`，或者 `OPEN` 它的游标，是点 `USQ131`，始终拒绝。
- 宿主变量的值与写在文本中的名称一样指明连接。在任何 `CONNECT` 之前成功的语句，视为别处建立了连接。
- 动态 SQL 不能含有的内容，使用 `other-sql` 时与经 ODBC 时一样是点 `USQ064`：`PREPARE` 文本中的 `SELECT INTO`、宿主变量或注释，`EXECUTE IMMEDIATE` 文本中的 `SELECT INTO`、宿主变量或参数标记，以及宿主变量个数与参数标记个数不同的 `EXECUTE`。默认拒绝；在 `unguaranteed` 下，语句得到 `other-sql` 所说的值。

**受影响的程序**：使用描述文件的答案运行的 OpenESQL 程序，无论是解释执行、编译还是在 Java 中。

| 程序 | 没有此规则时 | 结果 | 怎么做 |
| --- | --- | --- | --- |
| 在表中的某个语句之后继续读取游标 | 下一行，SQLCODE 0 | 运行停止，或 -19701 | 改正程序，或为 `FETCH` 写答案 |
| 在其后再次打开游标，并使用 `CHECKDUPCURSOR` | -19516 | 0 | 无需处理 |
| 在最后一个 `DISCONNECT` 之后执行语句 | `other-sql` 或其答案的 `rows` 所说的值 | -19701 或 -19702 | 改正程序，或为该语句写带 `sqlcode` 的答案 |
| 有两个连接时，对当前连接执行 `DISCONNECT` 之后不用 `SET CONNECTION` 就继续 | `other-sql` 或 `rows` 所说的值 | 以 `USQ130` 停止运行 | 加上 `SET CONNECTION` 或 `AT` |
| 使用已结束的连接的名称 | `other-sql` 所说的值 | 以 `USQ072` 停止运行，或 -19702 | 改正名称，或重新连接 |
| 在表中的某个语句之后关闭游标 | 0 | 运行停止，或 -19701 | 在其之前关闭，或为 `CLOSE` 写答案 |
| 在 `DISCONNECT` 和 `CONNECT` 之后执行之前准备的语句 | `other-sql` 所说的值 | 以 `USQ131` 停止运行 | 重新准备 |
| 准备或执行动态 SQL 不能含有的内容 | `other-sql` 所说的值 | 以 `USQ064` 停止运行 | 改正程序，或为该语句写答案 |

有了这个答案，`DISCONNECT` 之后的 `FETCH` 得到 -501：

```toml
other-sql = { sqlcode = 0 }

[[sql]]
statement = "FETCH C1 INTO :NAME"
sqlcode = -501
```

测试：`cursors_closed_with_their_connection_iij1742952484981_vky1742952484548_epa1742952516327_zzu1742952517334`、`cursor_of_a_connection_which_another_program_ends_iij1742952484981`、`checkdupcursor_after_a_statement_which_closed_the_cursor_ssm1742952490517`、`statements_after_the_last_connection_ended_iij1742952484981`、`dynamic_sql_with_other_sql_usq064`；编译：`sql-connections-mf.cbl`。

## 游标的错误、NULL 和 EXECUTE IMMEDIATE

这些语句给出 Visual COBOL 和 Enterprise Developer 12.0 的页面所说的结果，使用描述文件的答案时和经 ODBC 时都一样。该语句自己的答案优先。

| 语句 | 没有 `ANSI92ENTRY` | 有 `ANSI92ENTRY` |
| --- | --- | --- |
| 对已打开的游标执行 `OPEN` | 关闭后再次打开；有 `CHECKDUPCURSOR` 时为 -19516 和 `24000`（ssm1742952490517） | -19516 和 `07005`（pih1742952490398） |
| 对未打开的游标执行 `FETCH` | 运行停止并要求写答案，因为没有页面说明它给出什么 | -19519 和 `24000` |
| `FETCH` 取到 NULL，而宿主变量没有指示变量（wyi1742952484157） | 0、`22002` 和 `SQLWARN2`；其他列和行照常放入 | -19425、`22002` 和 `SQLWARN2`；之前的列保留，之后的列不再放入 |
| `EXECUTE IMMEDIATE` 执行会返回行的语句（ezh1742952515167） | +1，行被丢弃 | 相同 |

- 对未打开的游标执行 `FETCH` 时，`ANSI92ENTRY` 的页面只给出 SQLSTATE。-19519 来自默认的 SQLCODE 映射，它对应 Db2 的 -501，即 "the cursor identified in a FETCH or CLOSE statement is not open"（rbd1742951809525；Db2 12 for z/OS，SC27-8845-02）。
- 游标在 `OPEN` 之前、`CLOSE` 之后，以及确定关闭了它的语句之后，是未打开的。自动提交模式之后，这一点不确定：`FETCH` 需要答案。
- 第二次 `OPEN` 失败后游标保持关闭，因为 `OPEN` 会先关闭它（ssm1742952490517）。其后的 `FETCH`、`CLOSE` 和 `DESCRIBE CURSOR` 停止运行并要求答案；经 ODBC 时被拒绝，与任何未打开的游标相同。再次 `OPEN` 会打开它。
- `FETCH` 自己的带 `sqlcode` 的答案保持该 SQLCODE，有 `ANSI92ENTRY` 时的 0 也一样；此时其他列照常放入。
- -19516 之后的 `SQLERRMC` 是 "Cursor is duplicated"（hqm1742952528237），-19425 之后是 "NULL value returned but no indicator variable supplied"（Server Express 2.0 和 4.0 SP2 的 `dbdata.htm`；12.0 的表中没有这一行）。没有页面给出 -19519 的文本：查看它的程序被拒绝，-19425 之后查看 `SQLERRD(3)` 的程序也一样。
- 没有页面说明取到这样的 NULL 之后宿主变量的内容。`FETCH` 之后运行继续；如果某个程序在该项得到新值之前使用它，运行在那里结束：`D is used, but what is in it is not known, as it comes from a NULL without an indicator`。使用 `run` 和编译后的程序时，对接收了该项内容的其他项以及得到该项的其他程序也是如此。Java 目前结束得更早：在对该项执行 `MOVE` 或 `STRING` 时，在 `CALL` 把它传给会使用它的程序时，在把 NULL 取到参数中的程序返回时，以及在使用该项中已知的部分时。`SELECT INTO` 取到这样的 NULL 时被拒绝，因为它的页面没有提到。
- 没有页面给出 `EXECUTE IMMEDIATE` 的 +1 之后的 `SQLSTATE`：查看它的程序需要答案中有 `sqlstate`。
- 行中值的个数与宿主变量不同，或文本比宿主变量长，是答案中的错误：运行停止。数据库会设置 `SQLWARN3` 和 `SQLWARN1`；请按程序得到的样子写这一行，并加上 `sqlwarn = [3]`。

**受影响的程序**：OpenESQL 程序，无论是解释执行、编译还是在 Java 中。

| 程序 | 没有此规则时 | 结果 | 怎么做 |
| --- | --- | --- | --- |
| 用 `ANSI92ENTRY` 再次打开已打开的游标 | 运行停止："is open already" | -19516 和 `07005` | 无需处理 |
| 用 `ANSI92ENTRY` 从未打开的游标取行 | 运行停止："is not open" 或 "is still open after" | -19519 和 `24000` | 无需处理 |
| 编译后，取到 NULL 而没有指示变量 | 运行在 `FETCH` 处结束："not supported in a compiled program" | 表中的值；运行在使用该项的地方结束，此前显示和写入的内容保留 | 使用该项之前先查看 `SQLSTATE`，或加上指示变量 |
| 在 -19425 之后读取 `SQLERRMC` 或 `MFSQLMESSAGETEXT`，或有查找其文本的 `ERRORMAP` | 运行在查看处结束；记录不匹配 | 上面的文本；文本含有所查找的内容时记录匹配 | 检查错误映射中适用于任何 SQLCODE 的记录 |
| 用 `run` 时，第一个程序以 `GOBACK RETURNING` 或 `GIVING` 结束，而该项取到了这样的 NULL | 退出状态是该项之前的值，没有任何提示 | 运行在那里结束，消息为 "is used, but what is in it is not known"，状态为 3 | `SQLSTATE` 为 `22002` 时给该项赋值，或加上指示变量 |
| 用 `run` 时，用带 `RETURNING` 的 `CALL` 把 RETURN-CODE 传给把这样的 NULL 取入其中的程序，然后不带数据项结束或返回 | 在第一个程序和有系统区（Micro Focus）的方言中被调用的程序中，退出状态是 RETURN-CODE 之前的值，没有任何提示；没有系统区的方言中被调用的程序已经以该消息结束 | 运行在那里结束，消息相同，状态为 3 | 在 `CALL` 之后给 RETURN-CODE 赋值 |
| 同上，编译后 | 运行在 `FETCH` 处结束："not supported in a compiled program" | 运行在返回 RETURN-CODE 的地方结束，消息相同，状态为 3，所有方言均如此 | 在 `CALL` 之后给 RETURN-CODE 赋值 |
| 使用答案，用 `EXECUTE IMMEDIATE` 执行查询 | 运行停止："has rows" | +1 | 无需处理 |
| 在 `CHECKDUPCURSOR` 的 -19516 之后读取 `SQLERRMC` | 空格 | "Cursor is duplicated" | 无需处理 |
| 使用答案，在第二次 `OPEN` 失败后读取或关闭该游标 | 第一次 `OPEN` 的行，以及 0 | 运行停止："the failed OPEN closed the cursor" | 在 `OPEN` 之后检查 SQLCODE，或为 `FETCH` 或 `CLOSE` 给出答案 |
| 经 ODBC，在第二次 `OPEN` 失败后关闭该游标 | 0 | 运行停止："which is not open" | 在 `OPEN` 之后检查 SQLCODE |

编译后的运行中，只要某个语句或某个程序对某项的使用可能留下内容未知的数据项或 SQLCA 字段（例如 OpenESQL 的 `FETCH` 带有没有指示变量的宿主变量或描述符、`UNSAFE_NULL=YES`、或查看 `SQLCODE` 以外的 SQLCA 字段，如 `SQLSTATE` 或 `SQLWARN2`），该运行的所有程序在每次使用某项之前都会检查其内容是否已知。如果 OpenESQL 的 `FETCH` 的每个宿主变量都有指示变量，且运行中没有这样的其他语句或使用，则没有这种检查。用没有屏幕的程序实测，在没有取到 NULL 时占用 0 到 3 % 的时间；该条件针对整个运行，所以即使某个程序的每个宿主变量都有指示变量，只要运行中另一个语句或程序使它成立，该程序仍有这种检查。

有了这个答案，不带指示变量的 `FETCH` 到 `:N, :NAME, :PRICE` 给出 0、`22002` 和 `SQLWARN2`，`:N` 和 `:PRICE` 得到 1 和 1.5。有 `ANSI92ENTRY` 时给出 -19425，`:PRICE` 保持原样：

```toml
[[sql]]
statement = "SELECT A, B, C FROM T"
rows = [[1, { null = true }, 1.5], [2, "B2", 2.5]]
```

<a id="null-without-an-indicator"></a>
这个程序在使用价格之前先检查 `SQLSTATE`，因此以各种方式都能运行到结束：

```cobol
      $SET SQL
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 SQLSTATE PIC X(5).
       01 ITEM-NAME PIC X(10).
       01 ITEM-PRICE PIC S9(5)V99 COMP-3.
       01 SHOWN PIC ZZZZ9.99.
       PROCEDURE DIVISION.
           EXEC SQL DECLARE C1 CURSOR FOR
               SELECT NAME, PRICE FROM ITEMS
           END-EXEC
           EXEC SQL OPEN C1 END-EXEC
           EXEC SQL FETCH C1 INTO :ITEM-NAME, :ITEM-PRICE END-EXEC
           PERFORM UNTIL SQLCODE NOT = 0
               IF SQLSTATE = "22002"
                   DISPLAY ITEM-NAME "NO PRICE"
               ELSE
                   MOVE ITEM-PRICE TO SHOWN
                   DISPLAY ITEM-NAME SHOWN
               END-IF
               EXEC SQL FETCH C1 INTO :ITEM-NAME, :ITEM-PRICE END-EXEC
           END-PERFORM
           STOP RUN.
```

```toml
format = 1

[[sql]]
statement = "SELECT NAME, PRICE FROM ITEMS"
rows = [["PENCIL", 1.5], ["PAPER", { null = true }], ["INK", 12]]
```

```
cobaltite run --dialect MF --input answers.toml PRICE.cbl
```

```
PENCIL        1.50
PAPER     NO PRICE
INK          12.00
```

有了这些答案，第二次 `OPEN` 给出 -10000，其后的 `FETCH` 给出 -501：

```toml
[[sql]]
statement = "SELECT A FROM T"
rows = [["A1"]]

[[sql]]
statement = "SELECT A FROM T"
sqlcode = -10000

[[sql]]
statement = "FETCH C1 INTO :NAME"
sqlcode = -501
```

测试：`checkdupcursor_of_open_esql`、`open_again_with_ansi92entry_before_its_answer_hrdbrhsqlo0a`、`fetch_of_a_cursor_not_open_with_ansi92entry_pih1742952490398_rbd1742951809525`、`null_without_an_indicator_in_fetch_of_open_esql_wyi1742952484157_iaf1742952518103`、`null_without_an_indicator_wyi1742952484157`、`example_of_the_guide`、`execute_immediate_which_returns_rows_ezh1742952515167`、`rows_which_do_not_fit_the_host_variables_of_open_esql_iaf1742952518103_ahi1742952516498`、`cursor_whose_second_open_failed_ssm1742952490517_upl1742952514415_elf1742952514882`；经 ODBC：`cursor_whose_second_open_failed_through_odbc_ssm1742952490517_elf1742952514882`、`open_again_with_ansi92entry_through_odbc_hrdbrhsqlo0a`、`null_without_an_indicator_in_fetch_through_odbc_wyi1742952484157`；编译：`sql-ansi92-mf.cbl`、`sql-immediate-mf.cbl`、`a_fetch_of_open_esql_which_gets_null_without_an_indicator_wyi1742952484157`。

## 日期和时间

数据库的日期、时间或时间戳写作 `{ date = "2026-12-07" }`、`{ time = "13:05:09" }` 或 `{ timestamp = "2026-12-07 13:05:09.123456" }`，按 ISO 8601 的形式，可用于行和 `with` 中；它只用于 OpenESQL，并且只有 `PIC X` 宿主变量，或日期和时间的 [SQL 类型](#文本日期和时间的-sql-类型) 的宿主变量能得到它。默认按原样得到（GUID-E8BBD698、GUID-33CA5D04、GUID-E47A78EC、GUID-CEFF4D8D、GUID-B051F24F、GUID-297498B4）：

- `DATE`（`USA` 为 mm/dd/yyyy，`EUR` 为 dd.mm.yyyy）和 `DATEDELIM` 改变日期。
- `TIME`（`ISO` 和 `EUR` 为 hh.mm.ss，`USA` 为 hh:mm AM 或 PM）和 `TIMEDELIM` 改变时间。`TIME=USA` 拒绝凌晨 1 点之前的时间，因为其页面把 00:00 AM 当作特例，却没有说明这样的时间写作 12 还是 00。
- `TSTAMPSEP` 改变时间戳中日期与时间之间的字符，`TSTAMPSEP='-'` 时为 yyyy-mm-dd-hh.mm.ss；小数部分与单元格中的相同，因为其位数取决于平台。

带 `DETECTDATE`（`CLIENT` 或 `PICX`）时，发送的 `PIC X` 宿主变量中这些形式的日期、时间或时间戳按 ISO 8601 的形式发送，`with` 针对的就是这个形式；`TIME=USA` 时分钟可以省略，AM 和 PM 大小写均可，前面要有空格（HRDBRHSQLO0J）。

- `DETECTDATE=SQLTYPE` 只用于 `SQLTYPE` 宿主变量，而它们已不再依赖于它。
- `DETECTDATE=SERVER` 只对数据库中类型为日期、时间或时间戳的参数这样做（Visual COBOL 12.0 的 xcz1742952523748）。
  - 通过 ODBC 时，类型由 `SQLDescribeParam` 得知；字符列得到原样的字符。只在两种形式不同时才询问驱动程序，驱动程序不给出类型时，语句被拒绝。测试 `detectdate_server_through_odbc_xcz1742952523748`。
  - 描述文件的答案不给出类型，因此 `CLIENT` 会以另一种形式发送的宿主变量被拒绝。测试 `dates_and_times_of_open_esql`。

### 文本、日期和时间的 SQL 类型

OpenESQL 用于文本、日期和时间的数据类型 `SQL TYPE IS` 生成其页面给出的项，每个都是一个宿主变量。`TYPE` 和 `IS` 可以省略，如 `03 mf-col-date sql type date`（Server Express 5.1 的 `dbdtyp.htm`）。

| 类型 | 生成的项（Visual COBOL 12.0） |
| --- | --- |
| `CHAR(n)`、`CHAR-VARYING(n)` | `PIC X(n)`（szi1742952543271、vae1742952543366） |
| `LONG-VARCHAR(n)` | 由 `-LEN PIC S9(9) COMP-5` 和 `-VAL PIC X(n)` 组成的集团项（nlr1742952543465） |
| `DATE`、`TIME`、`TIMESTAMP`、`TIMESTAMP-OFFSET` | `PIC X(10)`、`X(8)`、`X(29)`、`X(36)`（igx1742952527848、wjt1742952527946、ymh1742952528027、jvj1742952544020） |
| `DATE-RECORD` | 由 `-YEAR`、`-MONTH`、`-DAY` 组成的集团项，都是 `COMP-5`（ick1742952543825） |
| `TIME-RECORD` | 由 `-HOUR`、`-MIN`、`-SEC` 组成的集团项（guj1742952543923） |
| `TIMESTAMP-RECORD` | 以上两者的项，加上 `-FRAC PIC 9(9) COMP-5`（rkz1742952528124） |
| `TIMESTAMP-OFFSET-RECORD` | `TIMESTAMP-RECORD` 的项，加上 `-TZ-HOUR` 和 `-TZ-MIN`（iht1742952544101） |

- `CHAR-VARYING` 发送时去掉末尾的空格，全是空格时发送一个空格，与 `PICXBINDING` 无关。`LONG-VARCHAR` 按其长度项发送文本，接收时长度项得到收到的长度。
- `DATE`、`TIME` 和 `TIMESTAMP` 的文本符合 `DATE`、`TIME` 和 `TSTAMPSEP` 的格式时，按 ISO 8601 的形式发送，没有 `DETECTDATE` 时也一样（xcz1742952523748）。在 `with` 中，这样的值写作 `{ date = ... }`、`{ time = ... }` 或 `{ timestamp = ... }`。其他文本按原样发送。
- 记录也作为日期、时间或时间戳发送，并从这样的值得到各项。小数秒按“左对齐”发送：678000000 就是 .678。
- 在描述中，带偏移的值写作文本：`'1994-05-24 12:34:00.000 +02:00'`。
- 以下情况程序在发送或存入任何内容之前停止：记录中的内容不是日期或时间（如 13 月）；偏移的小时和分钟符号不同；记录得到其他类型的值；`TIME-RECORD` 得到带小数秒的时间，因为它没有对应的项。全为零的小数秒（`13:05:09.0000000`）可以接受。
- 记录得到不为 0 的小数秒是点 `USQ135`，默认拒绝；`unguaranteed` 下给出其各位数字组成的数，.678 为 678。`TIMESTAMP-OFFSET-RECORD` 得到早于 UTC 且带分钟的偏移（如 `-02:30`）是点 `USQ136`，默认拒绝；`unguaranteed` 下分钟与小时同号，即 -2 和 -30（[手册未规定的行为](../../unspecified-behaviour.md)）。
- 没有 OpenESQL（`sql = "openesql"` 或指令 `SQL`）时它们不能作为宿主变量，因为它们是 "OpenESQL only"。`TIMESTAMP` 例外，它属于 "OpenESQL and DB2 ECM"（ymh1742952528027）：方言 MF 使用其他预编译器时，它是 `PIC X(29)` 宿主变量。测试 `timestamp_of_db2_ecm_ymh1742952528027_goy1742952541121`。
- 测试 `characters_of_sql_types_of_open_esql_szi1742952543271_vae1742952543366_nlr1742952543465`、`dates_of_sql_types_of_open_esql_igx1742952527848_wjt1742952527946_ymh1742952528027_xcz1742952523748`、`records_of_dates_of_open_esql_ick1742952543825_guj1742952543923_rkz1742952528124_iht1742952544101`、`fractions_and_offsets_of_records_usq135_usq136_rkz1742952528124_iht1742952544101`、`sql_types_of_openesql_szi1742952543271_to_iht1742952544101_dbdtyp`、`sql_types_of_open_esql_without_it_szi1742952543271_ick1742952543825`；通过 ODBC 的 `sql_types_through_odbc_vae1742952543366_nlr1742952543465_ick1742952543825_rkz1742952528124`。

### 日期和时间的 SET OPTION

`SET OPTION DATE`、`TIME`、`DATEDELIM`、`TIMEDELIM`、`TSTAMPSEP` 和 `DETECTDATE` 为其后执行的语句设置同名指令的选项，使用描述文件的答案时和通过 ODBC 使用数据库时都是如此，`=` 可有可无（SET OPTION，Visual COBOL 12.0 的 zao1742952516965）。使用答案时，Java 中也一样。

- 使用描述文件的答案时，该语句与其他语句一样得到自己的 SQLCODE，例如来自 `other-sql`；以错误结束的语句不设置任何内容。
- 值与指令相同：`DATE` 和 `TIME` 为 `ODBC`、`ISO`、`USA`、`EUR` 和 `JIS`；`DATEDELIM`、`TIMEDELIM` 和 `TSTAMPSEP` 为一个字符，也可以是引号（`''''` 或 `"'"`）；`DETECTDATE` 为 `CLIENT` 和 `OFF`，通过 ODBC 时还有 `SERVER`。格式改变时，已设置的分隔符保留（DATEDELIM，erg1742952523196）。
- 它对哪些源文件有效是点 `USQ098`：另一个源文件的语句得到或发送的日期、时间或时间戳会因此不同时，默认和 `measured` 下被拒绝；`unguaranteed` 下它只对自己的源文件有效，与指令相同。
- `DEFAULT` 是默认格式；指令给出了其他格式时，是否回到指令的格式是点 `USQ099`：默认和 `measured` 下被拒绝，`unguaranteed` 下取指令的格式。
- `TIME EXTERNAL` 是点 `USQ100`，`TIME` 的页面没有它（lnr1742952483182），每个级别都拒绝。`DATE EXTERNAL`（Oracle 的格式，gxg1742952483267）、使用描述文件的答案时的 `DETECTDATE SERVER`，以及这些选项使用宿主变量（页面只为其他选项给出宿主变量），都被拒绝。
- `PREPARE` 或 `EXECUTE IMMEDIATE` 的文本中的 `SET OPTION`（任何选项）作为尚不支持被拒绝，此时既不查找答案，也不询问驱动程序：它只能作为静态语句执行。
- 测试 `set_option_of_dates_and_times_zao1742952516965`、`set_option_of_dates_refused_zao1742952516965_usq099_usq100`、`set_option_in_another_source_file_zao1742952516965_usq098`。

## 错误映射

带 `ERRORMAP=NAME` 时，以 0 以外的 SQLCODE 或 `00000` 以外的 SQLSTATE 结束的语句，其 SQLCODE、SQLSTATE 和消息取自 `error-maps` 中的错误映射 `NAME`，其名字按书写区分大小写（GUID-E6B632EE、GUID-7736738D）。`WHENEVER` 看的是新的 SQLCODE。

- 记录与 .emap 文件中的相同，每条是一个文本：SQLCODE、SQLSTATE、消息须含有的部分、新的 SQLCODE、新的 SQLSTATE，以及可有可无的新消息。
- 0 和 `00000` 适用于任何 SQLCODE 和 SQLSTATE，消息部分为空时适用于任何消息；须含有的部分区分大小写查找，单引号或双引号中的值可以含逗号，并保留其空格。
- 取第一条适用于该语句的记录；新消息为 `~` 时消息变为空格，`SQLERRML` 为 0，没有新消息时保留原消息。
- 被拒绝：把 `~` 用作消息须含有的部分，因为页面只把 `~` 说成消息变成的样子；以及 `SET ERRORMAP`。

```toml
[error-maps]
PgMap = ["1, 21000, , -811, 21000", "0, 00000, 'duplicate', -803, 22002, Unique constraint violation"]
```

## 其他选项

其他选项（HRDBRHSQLO03）。OpenESQL 没有的选项被拒绝。

接受的选项及其在这里的作用：

- `PICXBINARY` 让 `PIC X` 宿主变量原样得到二进制列（`{ hex = "..." }`）的字节，字节数须与其相同；不带它（默认）时这被拒绝，因为页面没有说明那时得到什么，但 `SQL TYPE IS BINARY(n)` 的项会得到它们（GUID-4C913416）。
- `TESTSQLSTATE` 让 `WHENEVER` 按 SQLSTATE 的类别判断，与其示例相同：01 为 `SQLWARNING`，00、01、02 以外的为 `SQLERROR`。此时错误的答案需要 `sqlstate`，`CONTINUE` 以外的 `WHENEVER NOT FOUND` 被拒绝，因为示例中没有它的代码（GUID-299C4668）。
- 带 `GEN-HV-FROM-GROUP` 时，`FETCH` 或单行 `SELECT` 的 `INTO` 之后含有组项的组项是其各基本项，按其顺序；不带它时以及在其他地方被拒绝，因为预编译器给出 COBES0103（GUID-244188B3）。
- `GEN-SQLCA` 让程序得到 `EXEC SQL INCLUDE SQLCA` 会给出的 SQLCA，而不必写该语句（GUID-F3AFCCF2；测试 `gen_sqlca_of_open_esql_guid_f3afccf2`）：
  - 其布局和值是 SQLCA 数据结构的（HRDBRHESQL15），其名字可以用包含它们的组项限定；
  - 程序自己声明 `SQLCA` 时被拒绝：多于一个定义是错误 COBES0003（HRDBRHSQLE01），页面说与之等价的 STDSQL(YES) 也禁止这样做（Db2 12 SQL Reference SC27-8859-02，"SQL standard language"）；
  - 程序在 01 或 77 层自己声明 `SQLCODE` 或 `SQLSTATE` 时，这些名字指程序自己的数据项，每条 `EXEC SQL` 语句之后它们得到 SQLCA 相应字段的值；SQLCA 把自己的字段放在别的名字下，并定义程序没有声明的那一个（BKDBDBESQLS015；GUID-F3AFCCF2，"equivalent to STDSQL(YES)"；Db2 12 SQL Reference SC27-8859-02，"SQL standard language"，p. 334-335；测试 `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`、`gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca_guid_f3afccf2`；[证据](../../evidence/sql.md#openesql-gen-sqlca)）；
  - 该 `SQLCODE` 不是 `PIC S9(9)` 的 `BINARY`、`COMP`、`COMP-4` 或 `COMP-5`，该 `SQLSTATE` 不是 `PIC X(5)`，或其中之一有 `OCCURS`、在组项中、被声明两次、不在 WORKING-STORAGE 和 LOCAL-STORAGE SECTION 中时被拒绝：没有 Micro Focus 页面给出它们的 PICTURE，这里用的是 Db2 在 STDSQL(YES) 下的规则（Db2 12 Application Programming and SQL Guide SC27-8845-02，p. 323-324；测试 `gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`）；
  - 程序这时引用 SQLCA 自己的字段（如 `SQLCODE OF SQLCA`）时被拒绝：它在那里有别的名字（Db2 中为 SQLCADE），没有 Micro Focus 页面给出；
  - 程序自己声明该 SQLCA 的任何其他名字（`SQLERRD`、`SQLWARN0`、`SQLEXT` 等），或用 `EXEC SQL INCLUDE SQLCA` 引入它时被拒绝：那时名字被声明了两次，也没有页面说明它指哪一个；
  - 在嵌套程序中被拒绝，OpenESQL 不支持嵌套程序（COBES0004）；
  - Java 尚不支持，会拒绝这样的程序。

以下选项在这里不改变任何东西：

- `ACCESS` 和 `BIND`，它们把语句做成 SQL Server 的存储过程（GUID-1C2B755B、GUID-ABD2838D）；
- `ALLOWSERVERSELECT`，它把预编译器不认识的 `SELECT` 交给服务器，而答案针对的是所写的文本（GUID-800C6712）；
- 默认的 `CONCAT=33` 和 `NOT=172`；
- `DESCRIBEDTCHAR`、`DESCRIBEDTREC`、`DESCRIBEVARCHAR49` 和 `DESCRIBEVARCHARPICX`，因为 `columns` 中的 `type` 就是 `DESCRIBE` 放入的 SQLTYPE（GUID-158F8CE2、GUID-D9FDAD96、GUID-AE7E4012、GUID-56744C9F）；
- `ESQLVERSION=1.0`、`3.0`（默认）和 `3.1`，因为只有 2.0 改变 `SET CONCURRENCY` 和 `SET SCROLLOPTION` 的默认（HRDBRHESQL0V、HRDBRHESQL0Y），3.1 只给出更详细的消息（HRDBRHSQLO0K）；`ESQLVERSION=2.0` 见上文；
- 只影响预编译器所生成代码的 `GEN-CC2`、`GEN-CLASS-VAR`、`IGNORE-NESTED`、`JIT`、`PRE` 和 `OPTPER`（GUID-0891C8D3、GUID-8D21CEC7、HRDBRHSQLO0O、HRDBRHSQLO16、HRDBRHSQLO0X、GUID-5F42D98C）；
- 用于编译时 `CHECK` 的 `IGNORESCHEMAERRORS`（GUID-5F8603A6）；
- 在程序异常结束时保护数据库的 `INIT=PROT`（HRDBRHSQLO0P）；
- `MARS`、`PARAMARRAY` 和 `RESULTARRAY`，即 SQL Server 如何发送结果集以及 ODBC 如何绑定数组（HRDBRHSQLO17、HRDBRHSQLO0V、HRDBRHSQLO10）；
- 默认的 `ODBCVER=20`（GUID-0D50DB78）；
- 关于内存和锁的 `OPTIMIZECURSORS=YES`（GUID-9800783A）；
- `OPTION=`，它就是它所指的选项（GUID-B3314EA8）；
- `QUALFIX`，即数据库消息中宿主变量的名字（GUID-A06C691A）；
- `SAVE-RETURN-CODE`，因为这些语句不改变 `RETURN-CODE`（GUID-9EF40673）；
- 默认的 `TRANSACTION=LOCAL`（GUID-89019343）；
- ODBC 游标库的 `USECURLIB`（HRDBRHSQLO15）；
- `WHERECURRENT`，即 PostgreSQL 和 MySQL 对定位 `UPDATE`、`DELETE` 的需要（GUID-DC52546D）。

被拒绝的有：

- 其他代码的 `CONCAT` 和 `NOT`，因为其页面没有说明那时该字符在语句中变成什么，而 `CONCAT` 的页面对 `|` 给出 33，即 `!`（HRDBRHSQLO0C、HRDBRHSQLO0S）；
- `GEN-INIT-FLAG`，因为没有页面说明 SQL-INIT-FLAG 的图像和值（HRDBRHSQLO0N）；
- 没有 `DB` 的 `INIT`，或 `PASS` 为保管库密钥（`MFV_...`）的 `INIT`；见下文关于连接的说明；
- 只用于 `DBMAN=JDBC` 的 `JNDI` 和 `JNDIENC`（GUID-32A34C25）；
- `ODBCVER=30` 和 `38`，与 `ODBCV3` 相同；
- 做 Visual COBOL 3.0 之前所做之事的 `OPTIMIZECURSORS=NO`；
- 页面只提到名字的 `OPTION=OPTIMIZESPCURSORS`；
- `NOSAVE-RETURN-CODE`，因为其页面没有说明那时 `RETURN-CODE` 得到什么；
- `SPDISPLAY`，它写出 SQL Server 的信息消息，而答案中没有这些（GUID-542FD1FD）；
- 使用分布式事务管理器的 `TRANSACTION=GLOBAL` 和 `MIXED`（GUID-89019343）；
- `XAID`，即 Enterprise Server 区域的 XAR 的连接（GUID-61CB4D2C）。

## OpenESQL 与 Db2 的不同

`OPEN` 的行就是各 `FETCH` 语句得到的行，对 `KEYSET` 或 `DYNAMIC` 游标也是如此，尽管这类游标会显示打开期间行中的改动。OpenESQL 与 Db2 不同之处：

- 预备语句的 `DECLARE C1 CURSOR FOR S` 后面可以有 `FOR READ ONLY` 或 `FOR UPDATE [OF 列]`（DECLARE CURSOR，Visual COBOL 12.0 的 vrs1742952484075）。以下情况被拒绝，因为没有页面说明以哪个为准：声明为 `READ ONLY` 或 `FAST FORWARD` 的游标带 `FOR UPDATE`；通过 ODBC 时，预备的文本带有另一个子句。测试 `prepared_cursor_for_read_only_and_update_dbdyna_vrs1742952484075`、`prepared_cursor_for_read_only_through_odbc_vrs1742952484075`。
- `INCLUDE sqlca` 无论大小写、在任何平台上都能找到 OpenESQL 的 SQLCA（Visual COBOL 9.0 的 GUID-0BEAA445，Enterprise Developer 12.0 的 rfw1742951802437）。复制文件的文件夹中有自己的 `sqlca.cpy` 时，先取它。测试 `sqlca_of_openesql_in_lower_case_guid_0beaa445_rfw1742951802437`。
- `EXEC SQL` 和 `END-EXEC` 之间的 COBOL `COPY` 语句会被执行（Enterprise Developer 2.1 的 HRLHLHCOMP02；没有 OpenESQL 的页面提到它，[证据](../../../evidence/sql.md#copy-in-exec-sql)）；使用 Db2 时它[被拒绝](procobol-options.md#procobol-exec-sql-in-replacing)（SC27-8845-02，p. 289）。测试 `source_cases`。
- `CALL ... INTO :result` 被拒绝：在 OpenESQL 中它属于指令 `PROCOB`，而该指令 "Applies to .NET applications only"（iwp1742952484631、iaq1742951816041）。`:result = CALL ...` 给出存储过程的返回值。测试 `call_into_of_open_esql_iaq1742951816041_iwp1742952484631`。
- `WHENEVER SQLWARNING` 对应 SQLCODE +1；100 以外的其他正值不属于任何条件。
- 单行 `SELECT ... INTO` 的答案中有多行时保留第一行，并给出 SQLCODE +1、`SQLSTATE` `21000` 和 `SQLWARN4`，除非答案写了 `sqlcode`；有 `NOCHECKSINGLETON` 时给出 0 和 `00000`（HRDBRHSQLO0B）。有 `CHECKSINGLETON`（-811）或 `ANSI92ENTRY`（-1）而答案没有 `sqlcode` 时被拒绝，因为页面没有说明此时宿主变量得到什么。
- `FETCH` 把它取到的行数，即“实际取得的行数”，放入 `SQLERRD(3)`，使用 `FOR :N` 和表时、行来自它自己的回答时也是如此：它不是 Pro*COBOL 那样的累计数（FETCH，HRDBRHESQL0I）。测试 `cursors_of_open_esql`。
  - 大于表的 `FOR` 就是表的大小，因为它是“处理的宿主数组元素的最大个数”（同一页，INSERT HRDBRHESQL0K，SELECT INTO HRDBRHESQL0T）。
  - 点 `USQ089`（没有值，见[手册未规定的行为](../../unspecified-behaviour.md)）：放进表的 `FETCH` 取到了行，但少于表的元素个数。页面给出“没有更多可取的行”时为 100，但没有页面给出这种情况的 SQLCODE。来自 `OPEN` 的行时在每个级别都被拒绝，在表得到任何值之前；它自己的回答需要 `sqlcode`。
- 单独声明的 `MFSQLMESSAGETEXT`（`PIC X(n)`）在 SQLCODE 不为 0 时得到答案的整个 `message`，也包括超出 `SQLERRMC` 70 字节的部分；SQLCODE 为 0 时保持不变（BKDBDBESQLS015）。
- `SQLERRD(1)` 和 `SQLERRD(2)` 是服务器错误的编号和严重程度。查看它们的程序会被拒绝，因为描述不提供它们；通过其存储区的其他名称（如重定义 SQLCA 的项）查看时也一样。整体移动或传递 SQLCA 的程序不会被拒绝，但会得到警告：这时这两个字段是程序自己放入的内容，而不是错误的编号和严重程度（[整个 SQLCA](sql.md#整个-sqlca)）。
- OpenESQL 自身的错误（如 -19701）没有 SQLSTATE（hqm1742952528237）。程序在此后查看 SQLSTATE 的地方结束，在 SQLCA 的副本中查看也一样（[整个 SQLCA](sql.md#整个-sqlca)）；使用 `TESTSQLSTATE` 时在语句处拒绝。
- `sqlwarn` 可以设置 `SQLWARN2` 到 `SQLWARN4`。5 会被拒绝：在 OpenESQL 的 SQLCA 中 `SQLWARN5` 是保留的（iaf1742952518103）。

仍然拒绝的内容见 [compatibility.md](../../dialects/compatibility/README.md#预编译器)。

## 通过 ODBC 连接数据库

OpenESQL 不固定数据库：本机程序在运行时连到它的 ODBC 数据源所指的数据库。所以 Cobaltite 需要 `[database] kind` 才知道是哪一个。已实现其中一部分：有 cargo 特性 `odbc` 且 `[database]` 是 ODBC 种类时，[通过 ODBC 运行的内容](#通过-odbc-运行的内容) 中的语句交给数据库，其他语句被拒绝。检索记录见 [evidence.md](../../evidence/sql.md#openesql-odbc)。

OpenESQL 怎样找到数据库：

- 本机代码经由 ODBC。`DBMAN=ODBC` 是本机代码的默认值，"Uses any ODBC drivers and data providers"，"Connects to one or more ODBC data sources"（Visual COBOL 12.0 的 ivi1742952477591 和 lnp1742952472170，11.0 的 GUID-59EAB9A1）。OpenESQL "supports access to relational databases using ODBC 3.0-compliant drivers"（txg1742951277566）。
- 数据库就是 `CONNECT` 所指数据源的数据库：一个 DSN、一个 ODBC 连接字符串，或者在没有指定时"默认的 ODBC 数据源"（12.0 的 bcj1764777205979，11.0 的 HRDBRHESQL07）。
- 有 `INIT` 时，程序在开始时连接到 `DB` 所指的数据源，使用 `PASS` 的登录信息。它是第一条语句之前的默认连接的 `CONNECT`。测试 `init_with_answers_ibk1742952485065`、`init_db_and_pass_of_open_esql_ibk1742952485065_njx1742952484881_kwt1742952485167`。
  - `DB` 是必需的：“At run time, DB is required when you set SQL(INIT)”（12.0 的 njx1742952484881）。`PASS` 是 `userid.password` 或密码；`MFV_...` 是 Enterprise Server 保管库的密钥（kwt1742952485167），被拒绝。
  - 包含在另一个程序中的程序在启动时不连接。
  - `CONNECT` 的密码在语法的每种形式中都显示为 `***`：在消息、语句记录（`run --json`、`cobaltite sql`）、`cobaltite ir`、`cobaltite analyze` 的图（[密码](../../ai/graph-export/README.md#密码)）和 Java 译文的注释中都是如此，关于 SQL 指令的消息中的 `PASS` 也一样。`CONNECT` 中语法不认识的部分也隐藏。答案按原文匹配；翻译出的程序和源程序一样含有密码。测试 `passwords_of_connect_are_not_in_the_graph_bcj1764777205979`、 `passwords_of_connect_are_not_shown_bcj1764777205979`、`password_of_init_is_not_shown_kwt1742952485167`、`run_shows_no_password_of_connect_bcj1764777205979`、`comments_have_no_password_bcj1764777205979`。
  - 带有 `INIT` 的程序在某条 EXEC SQL 语句执行之后启动，或含有 `ENTRY`，是点 `USQ111`。测试 `init_in_a_later_program_usq111_ibk1742952485065`。
  - `INIT=PROT` 和 `INIT=P` 只生成“exit handling code only”，不建立连接。无论有没有它们，运行失败时未被 `COMMIT` 结束的修改都会回滚。
  - Net Express 3.0 的 OpenESQL，7.4 Database Connections：“the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option”（dbesql.htm）。
  - `DB` 是“The name of the data source to connect to”（Net Express 3.0 至 4.0，Server Express 2.0 至 5.1 的 rhsqlo0g），对 ODBC 运行时是“An ODBC DSN”（11.0 的 HRDBRHSQLO0G，12.0 的 njx1742952484881，12.0 的 Linux/UNIX 手册中也一样）。
  - `INIT` 不带名称：它的值是 `INIT`、`INIT=PROT` 和 `INIT=P`，并且“you can use it with the DB and PASS SQL compiler directive options”（12.0 的 ibk1742952485065，8.0 的 HRDBRHSQLO0P）。
  - `INIT=S` 和 `INIT=X` 被拒绝。ibk1742952485065 的 Comments 提到它们（“instead of using INIT, INIT=S or INIT=X”），但它们是 Db2 预处理器的 `INIT` 的值，`INIT[={[PROT|P] | S | X}]`：`INIT=S` 与 `INIT` 一样以共享模式连接，`INIT=X` “Generates a CONNECT statement in exclusive mode”（12.0 的 pev1742952501134）。
  - OpenESQL 的 `INIT` 的语法在任何版本中都没有这两个值：ibk1742952485065，3.0 至 11.0 的 HRDBRHSQLO0P，Server Express 4.0 SP2 dbesql.htm 和 5.1 WP2 rhsqlo0p 的 `[NO]INIT`。
  - 概述页 Database Connections 写着“INIT - to identify the data source name”和“DB - to identify the database”（8.0 和 11.0 的 GUID-CFEF4211，12.0 的 nbj1742952474252）。只有这一页这样说，而 `INIT` 没有可以用来指定名称的值，所以以选项本身的页面为准。
- 没有哪个指令选择数据库。`TARGETDB` 只是为某个数据库调优："Set this directive if you want to optimize performance for a specific data source"，默认 `NOTARGETDB`（HRDBRHSQLO12；12.0 的 qqt1742952490982 增加了 `PGSQL` 和 `PGSQLAWS`）。这两个值被拒绝，因为这里的规则依据 11.0。
- `TARGETDB` 改变的东西：只有 `DB2` 保留 `FOR READ ONLY`；`AUTOFETCH` 只在 `MSSQLSERVER` 下起作用（HRDBRHSQLO07）；`BEHAVIOR` 之前需要 `DB2`、`ORACLE` 或 `MSSQLSERVER` 的 `TARGETDB`（COBES0201，GUID-34A47026）；`UPD_CURSOR=DYNAMIC` 与 `ORACLE` 一起是错误（COBES0208，GUID-BE5DA735）。这两种错误在这里都被拒绝，后者不论先后顺序（测试 `behavior_of_open_esql`）。
- Enterprise Developer 的 `DIALECT`（HCOSS、HCOPG）把 Db2 的 SQL 改写为 T-SQL 或 PostgreSQL（Enterprise Developer 12.0 的 tko1742951800123、ogr1742952786371）。默认值 `DIALECT=NONE` “Equivalent to not specifying DIALECT”，予以接受。`MAINFRAME` 和 `MIXED` 被拒绝。
- `DIALECT` 只是 Enterprise Developer 的选项，不是 Visual COBOL 的。
  - Enterprise Developer 12.0 把它列在“SQL Compiler Directive Options - HCOSS”（rtw1742951807493）和“- HCOPG”（aod1742952786018）下，不在两个产品共用的总列表（iog1742952486558）中。
  - Visual COBOL 12.0 的目录，无论 Visual Studio 版还是 Linux/UNIX 的 Eclipse 版，既没有 `DIALECT`，也没有这两个列表。
  - “Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server. For details, see HCO for SQL Server (HCOSS)”（Enterprise Developer 12.0 的 rme1742952214503）。
- 语句前缀（`EXEC SQL [prefix] ...`）是 Enterprise Developer 的语法。`[NOPLAN]` 按 Enterprise Developer 在 `DIALECT=NONE` 下的做法接受；`[MAINFRAME]` 和 `[NODIALECT]` 被拒绝，因为 `DIALECT` 是 `NONE`。
  - 前缀有 `[NOPLAN]`、`[MAINFRAME]` 和 `[NODIALECT]`（omn1742951800388，HCOSS）；HCOPG 只有 `[MAINFRAME]` 和 `[NODIALECT]`（pul1742952785439）。
  - 两页都写着：“Statement prefixes must be used in conjunction with the DIALECT compiler directive option”。`DIALECT` 只是 Enterprise Developer 的选项（见上），Visual COBOL 没有页面含 `NOPLAN` 或 `DIALECT`。
  - `NONE` “Supports only the [NOPLAN] statement prefix”（tko1742951800123）。在 `NONE` 下，`[MAINFRAME]` 和 `[NODIALECT]` “cause compilation errors”；“However, you can specify the [NOPLAN] prefix on statements of your choice”（yke1742951800539）。这两页说的正是 `NONE`，即 “Equivalent to not specifying DIALECT”，所以对 `[NOPLAN]` 而言，它们优先于依赖关系那一行。
  - Cobaltite 不区分 Visual COBOL 和 Enterprise Developer。没有页面说 Visual COBOL 如何处理前缀。
  - `[NOPLAN]`：“The SQLStatement is not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time”（omn1742951800388）。它的 Example 1 还加上 `BIND` 的绑定脚本和 `ACCESS` 的存储过程。
  - Cobaltite 不生成这些输出，每条语句都在执行时交给数据库，所以 `[NOPLAN]` 语句与其他语句一样执行。这是 Cobaltite 的决定：没有页面说“as dynamic SQL at run time”处理的语句，其结果与不带前缀的同一语句有何不同。
  - `TARGETDB` 为 PostgreSQL（`POSTGRESQL`、`PGSQL`、`PGSQLAWS`，qqt1742952490982）时 `[NOPLAN]` 也被拒绝：HCOPG 的 `DIALECT` 页面没有为 `NONE` 列出任何前缀，它的前缀页面也没有 `[NOPLAN]`（ogr1742952786371、pul1742952785439）。两个 `DIALECT` 页面在这里不同，没有哪一页说 `NONE` 适用哪一个。
  - 前缀在语句之前解析，交给数据库的语句不含前缀；拒绝发生在程序运行之前，两个部都一样。`INCLUDE` 前的前缀也被拒绝：预处理只在紧跟 `EXEC SQL` 时复制成员，而页面只为 SQL 语句给出前缀。严格模式报告每个前缀，因为 Visual COBOL 11.0 没有 `DIALECT`（HRDBRHSQLO03）。测试 `statement_prefixes_of_open_esql_omn1742951800388`、`statement_prefixes_omn1742951800388`、`other_precompilers_in_open_esql`。

`kind` 决定什么：

| `kind` | 数据源 | 它决定什么 |
| --- | --- | --- |
| `"sqlserver"` | Microsoft ODBC Driver for SQL Server | 只用真实的 SQL Server；`CONNECT` 的 `AS db_name` 同时也是数据库（bcj1764777205979） |
| `"sqlserver:V"`，如 `"sqlserver:2022"` | 同上 | 还允许 Cobaltite 的 T-SQL 解释器，按该版本的 T-SQL 参考构建 |
| `"postgresql"` | psqlODBC | 拒绝 `ALLOWNULLCHAR`，因为 PostgreSQL 的 `CHAR` 不接受 NUL（HRDBRHSQLO04）；定位 `UPDATE` 和 `DELETE` 需要伪列 `oid`（GUID-DC52546D） |
| `"mysql"` | MySQL Connector/ODBC | 定位 `UPDATE` 和 `DELETE` 需要 `_rowid`（GUID-DC52546D） |
| `"db2"` | IBM Db2 ODBC 驱动 | Db2 的 SQL |

- OpenESQL 只接受它认识的语句，语句内部的 SQL 是服务器的。除非 `TARGETDB=DB2`，它会去掉它自己加上的 `FOR READ ONLY`（HRDBRHSQLO12）；它不认识的 `SELECT` 在默认的 `NOALLOWSERVERSELECT` 下是错误，在 `ALLOWSERVERSELECT` 下原样交给服务器（GUID-800C6712）。
  - 在 `NOALLOWSERVERSELECT` 下，Cobaltite 语法不认识的 `SELECT` 被拒绝，因为没有页面列出 OpenESQL 认识哪些 `SELECT`。
- 存储过程因数据库而异："stored procedure calls are much less portable between data sources than other OpenESQL statements"（yiw1742952217328）。
- `kind` 不改变 SQLSTATE 和 SQLCODE（见下）：它们是 OpenESQL 对所有驱动的规则。
- 通过 ODBC 连 Oracle 不在范围内，这不是缺口：页面允许这样做，但 Oracle 有 Pro\*COBOL（`sql = "oracle"`）。

`CONNECT` 的各种形式（bcj1764777205979，HRDBRHESQL07）：

| 形式 | 驱动得到什么 |
| --- | --- |
| 1 `CONNECT TO ds [AS name] USER u[.p]` | DSN `ds`，用户 `u`，密码 `p` |
| 2 `CONNECT u IDENTIFIED BY p [AT name] [USING ds]` | 同上 |
| 3 `CONNECT WITH PROMPT` | 拒绝 |
| 4 `CONNECT RESET [CURRENT \| DEFAULT \| ALL]` | 断开连接 |
| 5 `CONNECT DSN conn`，6 `CONNECT USING conn [AS name]` | 文本 `conn` 作为 ODBC 连接字符串 |

- 接受 `WITH NO PROMPT`，其连接方式与不带该子句的同一形式相同；两者都不提示。这是 Cobaltite 的决定：任何版本都没有页面说明 `WITH NO PROMPT`，也没有页面说不带 `WITH PROMPT` 的形式是否提示。该子句只出现在语法图中（Server Express 2.0 至 5.1，Visual COBOL 和 Enterprise Developer 3.0 至 12.0）。
  - 只有 `WITH PROMPT` 被说明会提示：“To cause the ODBC run-time module to prompt at run-time for entry or confirmation of connection details, use CONNECT WITH PROMPT”（12.0 的 bcj1764777205979，Server Express 5.1 WP2 的 rhesql07）。
  - 明确写出的 `NO` 暗示默认可能不同，因为 ODBC 本身有一种只在缺少信息时才提示的模式。没有 OpenESQL 页面说不带该子句的形式向驱动要求什么。
  - Net Express 3.0 和 3.1 的示例 connect.app（dbesql.htm）只在第五个测试中显示对话框，在此之前是“Four tests which perform connects and disconnects using a variety of syntax options”；该页没有说每个测试用哪种语法。
- 形式 1、2、6 也可以带 `WITH PROMPT`，它在所有形式中都被拒绝。手册让它的效果取决于平台：在 Windows 上是 ODBC 运行时的对话框，在 UNIX 上 Server Express 2.0 至 4.0 说“no effect”，Server Express 5.1 和 Visual COBOL 12.0 的 Linux/UNIX 手册对 UNIX 什么也没说。Cobaltite 不挑选某一个平台的规则。
  - 在 Windows 上 ODBC 运行时会提示，即对话框（上面那句）。
  - “The WITH PROMPT option has no effect in a UNIX environment”（Server Express 2.0、2.0.11 SP1、2.2 SP1 和 4.0 的 dbembe.htm）。Server Express 5.1 和 Visual COBOL 12.0 的 Linux/UNIX 手册有同样的语法，但没有这条说明。
  - 使用 Oracle OCI 时，“WITH PROMPT parameter on CONNECT statement (not available on UNIX)”属于不支持的内容（Net Express 5.0、5.0 WS3、5.1 WP1 和 6.0，以及 Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2、5.0 和 5.1 WP2 的 dbesql.htm）。Net Express 4.0 有这一项，但没有“(not available on UNIX)”。
  - “The CONNECT WITH PROMPT syntax is not supported for applications compiled with SQL(DBMAN=ADO)”（bcj1764777205979）。
- `CONNECT RESET` 接受页面为 `name` 列出的 `CURRENT`、`DEFAULT` 或 `ALL`；其他名称被拒绝，尽管页面说"Resets (disconnects) the specified connection"。
- `RETURNING :out` 得到驱动返回的连接字符串。
- 操作系统认证（用户为单个 `/` 且密码为空格或省略，或者完全没有用户）只写明"When using Oracle, DB2 or SQL Server"。`kind = "postgresql"` 或 `"mysql"` 时被拒绝。
- 这时 `[database]` 的 `connect` 是默认数据源：用于没有数据源的 `CONNECT`。`INIT` 的数据源来自 `DB`。
- `INIT` 连接失败时给出 SQLCODE -1，"Autoconnect failure"（hqm1742952528237、HRDBRHESQL17），程序必须“check SQLCODE immediately on startup”。下一条语句得到 -19701。这些页面没有给出 -1 的 SQLSTATE，所以程序在查看 SQLSTATE 的地方结束。测试 `init_through_odbc_hqm1742952528237`。
- OpenESQL 自身的错误（12.0 消息手册的 hqm1742952528237）：-19701 和 -19702，连接不存在；-19703，无法建立连接；-19707，名称重复。

SQLCODE 和 SQLSTATE 来自驱动的诊断信息：

- SQLSTATE 是驱动给出的值。类 `01` 是警告，SQLCODE 为 1；除 `IM` 外的其他类是错误，SQLCODE 为 -10000（12.0 消息手册的 fne1742952527671，11.0 的 HRDBRHESQL16，Server Express 5.1 WP2 的 rhesql16）。
- SQLCODE 页面写着"database-provided SQLCODE values"，但它对 ODBC 错误给出的唯一值是 -10000，并带有 `SQLError` 的第一条消息（hqm1742952528237；8.0 起的 HRDBRHESQL17）。所以驱动的错误是 -10000。
- 没有更多行是 100 和 `02000`，这是上述类规则的例外：`FETCH`（HRDBRHESQL0I；12.0 的 wyi1742952484157）和 `GET NEXT RESULT SET`（GUID-B5756FC8）。
- `ANSI92ENTRY`、`CHECKDUPCURSOR` 和 `CHECKSINGLETON` "can affect" SQLCODE、SQLSTATE 和 SQLWARN（hqm1742952528237）。它们的作用如 [改变语句结果的选项](#改变语句结果的选项) 和 [OpenESQL 与 Db2 的不同](#openesql-与-db2-的不同) 所述，那里被拒绝的内容在有数据库时仍然被拒绝。
- 消息与答案一样放入 `SQLERRMC`（70 字节）和 `MFSQLMESSAGETEXT`（BKDBDBESQLS015）。之后应用 `ERRORMAP`（rzl1742952189757）。
- 拒绝：类 `IM`，因为没有页面给出它的 SQLCODE；读取 `SQLERRD(1)` 或 `SQLERRD(2)`（"SQL server error number"和"SQL server severity"，12.0 的 iaf1742952518103，Server Express 5.1 WP2 的 rhesql15）的程序，因为没有页面说明它们得到 ODBC 诊断信息中的什么。

宿主变量：

- 输出按 HRDBRHESQL13（12.0 的 uie1742952528511）的表，从 ODBC 类型到 COBOL 项：
  - `SQL_CHAR(n)` 和 `SQL_VARCHAR(n)`：`PIC X(n)`；`SQL_NCHAR(n)` 和 `SQL_NVARCHAR(n)`：`PIC X(n)` 或 `PIC N(n)`。
  - `SQL_LONGVARCHAR`：`PIC X(max)` 或 `SQL TYPE LONG-VARCHAR(max)`；`SQL_NTEXT`：`PIC X(max)` 或 `PIC N(max)`。
  - `SQL_DECIMAL(p,s)` 和 `SQL_NUMERIC(p,s)`：`PIC S9(p-s)V9(s) COMP-3`。无符号压缩十进制被拒绝："OpenESQL doesn't support using unsigned packed decimal host variables"。
  - `SQL_SMALLINT`、`SQL_BIT` 和 `SQL_TINYINT`：`PIC S9(4) COMP-5`；`SQL_INTEGER`：`PIC S9(9) COMP-5`；`SQL_BIGINT`：`PIC S9(18) COMP-3`。Micro Focus 的规则下 COMP-5 接受其字节放得下的数字，`PIC S9(4)` 为 -32768 到 32767（HRLHLHCLANU943）。
  - 超过 8 字节的二进制项（19 位及以上、`X(9)` 到 `X(16)`）作为宿主变量时被拒绝：最大的整数 `BIGINT` 为 8 字节，即 `PIC S9(18) COMP-5`、`PIC X(8) COMP-5` 或 `PIC X(8) COMP-X`（BKDBDBDTYPS008；测试 `binary_items_of_more_than_8_bytes_refused_by_open_esql_bkdbdbdtyps008`）。
  - `SQL_REAL`：`COMP-1`；`SQL_FLOAT` 和 `SQL_DOUBLE`：`COMP-2`。
  - `SQL_BINARY(n)`、`SQL_VARBINARY(n)` 和 `SQL_LONGVARBINARY`：`SQL TYPE BINARY(n)`、`VARBINARY(n)` 和 `LONG-VARBINARY(max)`。
  - `SQL_DATE` 和 `SQL_TYPE_DATE`：`PIC X(10)` 或 `SQL TYPE DATE`，yyyy-mm-dd。
  - `SQL_TIME`、`SQL_TYPE_TIME` 和 `SQL_SS_TIME2`：`PIC X(8)`、`SQL TYPE TIME` 或 `SQL TYPE TIME-RECORD`，hh:mm:ss。
  - `SQL_TIMESTAMP` 和 `SQL_TYPE_TIMESTAMP`：`PIC X(29)`、`SQL TYPE TIMESTAMP` 或 `SQL TYPE TIMESTAMP-RECORD`。
  - `SQL_SS_TIMESTAMPOFFSET`：`PIC X(34)`，带偏移 +/-hh:mm。
  - [日期和时间](#日期和时间) 的选项适用于 `PIC X` 的形式。
- 输入，从 COBOL 项到 SQL 类型，按"COBOL to SQL Data Type Mapping"（12.0 的 djy1742952468182）及其提到的 SQL Data Types 各页（vup1742952488715）。

由什么执行过程，与 Pro\*COBOL 的 `plsql` 相同：

- `"database"`：数据库，通过 `CALL` 或 `EXECSP`。
- `"interpreter"`：Cobaltite 的 T-SQL 解释器，只用于带版本的 kind，如 `"sqlserver:2022"`。
- `"mock"`：文件中的答案。
- 这个键是 `tsql`：`tsql = "database" | "interpreter" | "mock"`。

由哪个数据库来检验：

- PostgreSQL，配 psqlODBC 和 unixODBC：开源，可以在构建机上运行；最先做。PostgreSQL 和 MySQL 需要的 `WHERECURRENT` 在 Linux 上也成立。
  - 它的页面在 Visual COBOL 12.0 的 Linux/UNIX 手册中（`visualcoboleclux_ug_120` 的 hff1742952527287），没有关于平台的说明。
  - “本トピックは Windows 環境にのみ該当します”（本主题只适用于 Windows）这条说明在 Visual COBOL 和 Enterprise Developer 4.0 的日文页面（GUID-DC52546D）上是显示的。从 5.0 到 11.0 它在 HTML 注释里，不显示；9.0 的日文页面和 5.0 至 12.0 的英文页面都没有它。以较新的手册为准。
- SQL Server、MySQL 和 Db2 不与数据库核对：它们的 kind 保持 ◐，“未与数据库核对”。
- Java 翻译与 Pro\*COBOL 一样使用各数据库的 JDBC 驱动，交叉检验测试让它与 Rust 一侧保持一致。OpenESQL 自己的 JVM 路径 `DBMAN=JDBC` 仍然被拒绝。

### 通过 ODBC 运行的内容

有 cargo 特性 `odbc` 且 `[database]` 是 ODBC 种类时，下面这些 OpenESQL 语句经由 unixODBC 或 Windows 的驱动程序管理器交给数据库；OpenESQL 的其余规则照样作用于驱动程序给出的结果，与答案相同。已在构建机上用 PostgreSQL 16 和 psqlODBC 检查（`tools/odbc-test.sh`）；其他种类会读取，但没有检查。

- `[database]` 的 `kind = "postgresql"`、`"sqlserver"`、`"sqlserver:V"`、`"mysql"` 或 `"db2"`，可以有默认数据源 `connect`，也可以没有。它回答每一条语句，所以不能同时有 `sql` 和 `other-sql`；`plsql` 和 `session` 属于 Pro\*COBOL。测试 `a_description_with_a_database_through_odbc_bcj1764777205979`。
- `CONNECT` 的形式 1、2、5、6，带 `AS` 或 `AT` 名称、`WITH NO PROMPT` 和 `RETURNING`；`CONNECT RESET`、`RESET CURRENT`、`RESET DEFAULT` 和 `RESET ALL`（bcj1764777205979）。测试 `forms_of_connect_bcj1764777205979`、`connect_through_odbc_bcj1764777205979`。
  - 没有名称的连接是 `DEFAULT`："If db_name is omitted, DEFAULT is assumed"。同名的第二个连接是 -19707，"Duplicate connection name"；`RESET` 一个不存在的连接是 -19702；在任何 `CONNECT` 之前，或 "after all connections have been disconnected" 时的语句是 -19701（hqm1742952528237）。
  - 凡是需要连接的语句都得到 -19701，包括尚未经 ODBC 实现的语句；也包括对未准备语句的 `EXECUTE`、`DESCRIBE` 和 `OPEN`，因为其 `PREPARE` 同样得到 -19701。程序会继续执行，因此必须检查 `SQLCODE` 或使用 `WHENEVER SQLERROR`。没有连接时的 `DISCONNECT` 与 `RESET` 一样是 -19702。测试 `statements_without_a_connection_through_odbc_hqm1742952528237`。
  - 给出 -19701 会是错误或猜测的语句不需要连接：已实现的语句，不论有没有连接，SQLCODE 都是 0。测试 `statements_which_need_no_connection_through_odbc_zao1742952516965`、`options_and_information_through_odbc_zao1742952516965_dvh1742952516867`。
    - `SET OPTION LOGINTIME` 和 `QUERYTIME`：秒数，0 表示不限，可以是字面量或宿主变量，`=` 可有可无（SET OPTION，zao1742952516965）。其他选项见下面各项。`LOGINTIME` 是其后每个 `CONNECT` 的 `SQL_ATTR_LOGIN_TIMEOUT`，`QUERYTIME` 是其后每条语句的 `SQL_ATTR_QUERY_TIMEOUT`；超过该时间的语句得到驱动程序的错误 -10000。没有 `SET OPTION LOGINTIME` 时，`CONNECT` 等待页面给出的默认值 10 秒；驱动程序不接受这个默认值时，按驱动程序自己的时间继续。驱动程序不能原样接受程序设置的时间时（"not supported by all ODBC drivers"），运行在需要它的语句处以错误结束（psqlODBC 两者都接受；测试 `set_option_not_taken_by_the_driver_zao1742952516965`）。
    - `SET OPTION APPLICATION` 和 `HOST`：应用程序和工作站的名称，“在执行 CONNECT TO 语句时由 OpenESQL 传给数据源”，可以是字面量或字符型宿主变量。其后的每个 `CONNECT` 用驱动程序的关键字传递它们：
      - SQL Server：`APP` 和 `WSID`。Db2：`ClientApplName` 和 `ClientWrkStnName`。PostgreSQL：`APPLICATION` 为 `pqopt` 中的 `application_name`。
      - PostgreSQL 没有 `HOST` 的关键字，MySQL 两者都没有：`CONNECT` 以说明此事的错误结束运行（"not supported by all ODBC drivers"）。
      - 连接字符串中已有该关键字是点 `USQ102`，每个级别都拒绝。
      - 测试 `application_of_connect_through_odbc_zao1742952516965`（PostgreSQL）、`application_and_host_of_set_option_zao1742952516965`（各服务器的关键字）。
    - `SET OPTION DATE`、`TIME`、`DATEDELIM`、`TIMEDELIM`、`TSTAMPSEP` 和 `DETECTDATE`：与没有数据库时相同，见[日期和时间的 SET OPTION](#日期和时间的-set-option)。测试 `dates_by_set_option_and_row_numbers_through_odbc_zao1742952516965_ykl1742952515265`。
    - `SET :h = CURRENT CONNECTION` 给出当前连接的名称，与 `CONNECT` 中的写法相同，没有名称的连接为 `DEFAULT`；`SET :h = CURRENT DATABASE` 给出 `DB2`、`SQLSERVER`、`POSTGRESQL`，`kind = "mysql"` 时为 `OTHER`；没有连接时两者都是 `NONE`（SET host_variable，dvh1742952516867）。宿主变量是没有指示变量的 `PIC X(n)`。`SET :h = OPTION ...` 是点 `USQ091`，因为页面没有说明宿主变量得到什么，每个级别都拒绝。测试 `set_host_variable_to_option_through_odbc_dvh1742952516867`。
    - `SET TRACELEVEL` 0 到 6、`OFF` 和 `DEFAULT`（dkf1742952517148）：与指令 `TRACELEVEL` 一样，不写跟踪文件。要求跟踪的 1 到 6 每次运行警告一次（`run --json` 中为 `run.sql.not-done`），编译后的程序也一样，使用描述文件的答案时也一样。测试 `sql-tracelevel-mf` 和 `sql-tracelevel-answers-mf`（apps/cobaltite-cli/tests/compile）、`traces_of_openesql_are_a_warning_of_run_dkf1742952517148`、`set_tracelevel_with_answers_dkf1742952517148`。
    - `GET HENV`（tmr1742952515452，其句柄供程序自己调用 ODBC）和 `BIND CONNECTION`（Enterprise Developer 12.0 的 oyt1742952487615，共享 JDBC 的连接）被拒绝。
  - `GET DIAGNOSTICS` 说明除 `GET DIAGNOSTICS` 自身以外的最后一条语句，并且 "has no effect on the SQLCA or SQLSTATE, SQLCODE"（ykl1742952515265）。页面说它只用于 Windows；这里在各平台上都执行。测试 `get_diagnostics_without_a_connection_through_odbc_ykl1742952515265`、`get_diagnostics_through_odbc_ykl1742952515265`。
    - `ROW_COUNT` 是 `INSERT`、`UPDATE`、`DELETE` 改变的行数，或 `FETCH` 返回的行数。
    - `NUMBER`，以及带 `CONDITION n` 的 `RETURNED_SQLCODE`、`DB2_RETURNED_SQLCODE`、`RETURNED_SQLSTATE` 和 `MESSAGE_TEXT`，在错误或警告之后是驱动程序各条记录的值；正常结束的语句之后有一条记录，为 0 和 `00000`。其 `MESSAGE_TEXT` 是点 `USQ094`：默认拒绝，`unguaranteed` 时给出空格并警告。
    - `ERRORMAP` 像映射 SQLCA 一样映射驱动程序的每条记录，`~` 使 `MESSAGE_TEXT` 成为空格（SQL Error Mapping，rzl1742952189757）。
    - `ROW_NUMBER`、`DB2_ROW_NUMBER` 和 `COLUMN_NUMBER` 是记录所在的行和列：取自驱动程序（`SQL_DIAG_ROW_NUMBER`、`SQL_DIAG_COLUMN_NUMBER`）；宿主表逐组执行，行为元素的序号。没有行或列的记录是点 `USQ101`：默认和 `measured` 下被拒绝；`unguaranteed` 下给出 ODBC 的数值，没有为 -1，不知道为 -2，并给出警告。
    - 页面没有规定之处，包括其后针对前一条语句所满足条件的 `WHENEVER`，是点 `USQ092`（[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)），每个级别都拒绝。
  - 当前连接被 `RESET` 或 `DISCONNECT` 而其他连接仍然打开时，没有页面说明此时哪个连接是当前连接，或者是否有当前连接。此时的语句，以及对当前连接的 `RESET` 或 `DISCONNECT`，是点 `USQ130`，被拒绝，直到 `SET CONNECTION` 选定一个连接（见下文）。`FETCH`、`CLOSE`、`GET NEXT RESULT SET` 和 `DESCRIBE CURSOR` 发往其游标所在的连接，所以对仍然打开的连接的游标照常运行。
  - `RESET` 和 `DISCONNECT` 关闭其连接的所有游标，包括 `WITH HOLD` 的。对这样的游标执行 `FETCH` 和 `CLOSE` 被拒绝，与 `COMMIT` 之后相同；有 `ANSI92ENTRY` 时 `FETCH` 得到 -19519 和 `24000`（pih1742952490398）。测试 `cursors_after_disconnect_through_odbc_iij1742952484981_bcj1764777205979_pih1742952490398`。
  - 这些页面没有给出 -19701、-19702 和 -19707 的 SQLSTATE，所以程序在此后查看 SQLSTATE 的地方结束。使用 `TESTSQLSTATE` 时语句本身被拒绝。
  - 页面为 -19701 和 -19702 各给出两个文本，没有说什么时候出现哪一个。之后查看 `SQLERRM` 的程序是点 `USQ059`：默认在查看处结束。`unguaranteed` 级别下，没有连接时的语句得到 "NULL connection name"，没有连接时的 `RESET` 或 `DISCONNECT` 得到 "Attempt to close non-existent connection"。测试 `texts_of_minus_19701_and_19702_through_odbc_usq059`。
    - 各版本都用 "or" 并列两个文本：Visual COBOL 12.0（hqm1742952528237）、3.0 和 5.0 到 10.0、Enterprise Developer 7.0 到 10.0、Server Express 2.0 到 5.1（[证据](../../evidence/sql.md)）。
  - `RESET` 或 `DISCONNECT` 一个还有未被 `COMMIT` 或 `ROLLBACK` 结束的修改的连接，是点 `USQ058`：`CONNECT`（bcj1764777205979）和 `DISCONNECT`（iij1742952484981）都没有说这些修改被提交还是回滚。默认在结束任何连接之前拒绝；`unguaranteed` 级别下回滚这些修改，并给出它的警告。请在它之前写 `COMMIT` 或 `ROLLBACK`，或设置 `SQL(AUTOCOMMIT)`。什么算修改，见下面的 `COMMIT`。测试 `connect_reset_with_changes_through_odbc_usq058`、`disconnect_with_changes_through_odbc_usq058_iij1742952484981_sbt1742952477048`、`disconnect_without_changes_through_odbc_iij1742952484981_fim1742952483467`、`disconnect_after_what_may_be_a_change_through_odbc_usq058_iij1742952484981`。
  - 形式 1 或 2 的数据源是 DSN，含 `=` 时是连接字符串。写成 `用户名.密码` 或 `用户名/密码` 的用户给出连接字符串的关键字 `UID`（用户名）和 `PWD`（密码）。
  - 以 `CURRENT`、`DEFAULT` 和 `ALL` 为名称被拒绝：页面说它们 "are invalid"，但没有说程序得到什么。
  - 驱动程序拒绝的 `CONNECT` 被拒绝：页面对驱动程序的错误给出 -10000（fne1742952527671），又有 -19703 "Could not make connection"（hqm1742952528237），没有说它得到哪一个。
  - 对 SQL Server，`AS` 的名称同时是数据库（bcj1764777205979）；在对 SQL Server 检查之前被拒绝。
  - `WITH PROMPT` 在任何形式中都在程序运行之前被拒绝。
- `DISCONNECT`：按名称（单词、字面量或宿主变量）结束一个连接，或结束 `CURRENT`（没有操作数时也是它）、`DEFAULT` 或 `ALL`（Enterprise Developer 12.0 的 iij1742952484981）。它与 `CONNECT RESET` 一样结束连接，上面的各点同样适用。测试 `disconnect_through_odbc_iij1742952484981_hqm1742952528237`、`disconnect_all_after_init_through_odbc_iij1742952484981_ibk1742952485065`、`operands_of_disconnect_through_odbc_iij1742952484981`。
  - 按名称结束时不需要有当前连接。名称不是任何连接时是 -19702，其他连接保持不变。
  - 页面没有的 `DISCONNECT ALL SQL`，以及为 NULL 的宿主变量，被拒绝。
- 带名称、`DEFAULT` 或宿主变量的 `SET CONNECTION` 使该连接成为当前连接，之后的语句都发往那里（SET CONNECTION，Visual COBOL 12.0 的 yfj1742952516683，11.0 的 HRDBRHESQL0W）。其他连接仍打开时当前连接被 `RESET` 或 `DISCONNECT` 之后，它也能再选定一个。测试 `set_connection_through_odbc_yfj1742952516683`。
  - 不是任何连接的名称是点 `USQ072`：-19701 和 -19702 都用于程序 "refers to a connection which does not exist" 的情况，两者的两种文本中都有 "Connection name not found"，没有页面说明出现哪一个（hqm1742952528237）。默认在任何东西执行之前拒绝；在 `unguaranteed` 下为 -19701 "Connection name not found"，并给出其警告，当前连接保持不变。
- `COMMIT [WORK]` 和 `ROLLBACK [WORK]`。
  - 它们针对当前连接，按上面的选项关闭该连接的游标。其他连接的游标保持打开：对它执行 `FETCH` 得到下一行，在 `SET CONNECTION` 之后也是如此；有 `ANSI92ENTRY` 时也不是 -19519。需要在此结束读取的程序，用 `CLOSE` 关闭该游标。测试 `commit_at_another_connection_through_odbc_vky1742952484548_yfj1742952516683`。
  - 自动提交关闭，因为默认是 `NOAUTOCOMMIT`（见上文）。`AUTOCOMMIT`、`TRANSACTION=AUTO` 和 `ESQLVERSION=2.0` 以打开自动提交（`SQL_AUTOCOMMIT_ON`）的方式连接，驱动程序提交每条语句（HRDBRHSQLO06、GUID-89019343、HRDBRHSQLO0K）。测试 `autocommit_through_odbc_hrdbrhsqlo06`。
  - 运行结束时没有被 `COMMIT` 或 `ROLLBACK` 结束的修改被回滚。没有页面说正常结束时怎样，所以这是点 `USQ055`（[手册未规定的行为](../../unspecified-behaviour.md)）：默认级别下运行随后以它的错误结束，`unguaranteed` 级别下给出它的警告。测试 `a_run_which_ends_in_a_transaction_through_odbc_usq055`。
  - 事务修改了什么，以 PostgreSQL 的回答为准：事务第一次写入或锁定行时才得到事务号（`txid_current_if_assigned`）。所以没有匹配行的 `UPDATE` 或 `DELETE`、只读的查询不算修改。调用了写入函数的查询和只锁定行的 `SELECT ... FOR UPDATE` 都会得到事务号，而 PostgreSQL 无法告知是哪一种：这时消息说这些语句“写入或锁定了行”。测试 `what_a_run_changed_through_odbc_usq055`。
  - 其他种类不去询问。那里最后一次 `COMMIT` 或 `ROLLBACK` 之后的每条语句都可能修改了行：查询可以调用写入的函数，没有匹配行的 `UPDATE` 或 `DELETE` 可以触发触发器。这样的运行也是点 `USQ055`，消息会说这些语句可能修改了行。测试 `what_a_run_may_have_changed_through_odbc_usq055`。
  - `kind = "mysql"` 时定义语句会自行提交：MySQL 在定义语句之前提交已开的事务，大多数定义语句之后还会再提交一次；带 `TEMPORARY` 的 `CREATE TABLE` 和 `DROP TABLE` 不提交（"Statements That Cause an Implicit Commit"，MySQL 8.4 Reference Manual 15.3.3）。测试 `definitions_commit_with_mysql_through_odbc_usq055`。
    - 定义语句之后没有开着的事务，所以此时结束的运行不是点 `USQ055`。
    - 在没有 `COMMIT` 或 `ROLLBACK` 结束的语句之后的定义语句（写在程序中的或动态的），在驱动程序执行之前就被拒绝：失败的定义语句是否先提交了它们，目前还不跟踪。
    - `CREATE TEMPORARY TABLE` 不被拒绝，开着的事务仍然开着。
    - MySQL 提交 "in the current session" 中开着的事务，每个连接是一个会话：检查针对当前连接，当前连接由 `SET CONNECTION` 选择，它不向服务器发送任何语句。游标的 `OPEN`（包括滚动游标）执行查询，查询可能已改动行。定位 `UPDATE` 或 `DELETE` 改动的是其游标所在、也是它执行的连接，而不是当前连接。测试 `mysql_definitions_on_the_paths_of_cursors_and_connections_usq055`。
  - 失败的运行同样回滚：运行的会话结束时，驱动程序回滚还开着的事务。测试 `a_failed_run_rolls_back_through_odbc_ibk1742952485065`。
- `INSERT`、`UPDATE`、`DELETE`、`CREATE`、`DROP`、`ALTER`、`GRANT`、`REVOKE` 和 `TRUNCATE` 按原文发送，每个宿主变量换成 `?`。`SQLERRD(3)` 是 `INSERT`、`UPDATE` 和 `DELETE` 改变的行数。没有改变任何行（ODBC 的 SQL_NO_DATA）是 100 和 `02000`："No rows were processed"（hqm1742952528237）。测试 `sqlcode_of_the_driver_through_odbc_fne1742952527671`。
  - `UPDATE` 和 `DELETE` 的 `FROM`、`IS [NOT] DISTINCT FROM` 以及 SQL Server 的表提示 `WITH (...)`，其中和旁边都可以有宿主变量，语句按原文发送。已用描述文件的应答在运行和 Java 中测试。UPDATE（HRDBRHESQL11）交给驱动程序，语法见驱动程序的文档。测试 `host_variables_in_from_of_update_hrdbrhesql11`。
- `INSERT`、搜索式 `UPDATE` 或 `DELETE`、`SELECT INTO` 以及 `FETCH NEXT` 的宿主表（Visual COBOL 11.0 的 INSERT HRDBRHESQL0K、UPDATE HRDBRHESQL11、DELETE HRDBRHESQL0B、SELECT INTO HRDBRHESQL0T、FETCH HRDBRHESQL0I）。测试 `host_tables_through_odbc_hrdbrhesql0k`、`fetch_into_host_tables_through_odbc_hrdbrhesql0i`。带表的 `EXECUTE` 见下。
  - `INSERT` 和搜索式 `UPDATE` 或 `DELETE`“对每组数组元素执行一次”。`SQLERRD(3)` 是它们改变的行的总数。每组都是 SQL_NO_DATA 时为 100。
  - 语句前的 `FOR :n` 是“处理的宿主数组元素的最大个数”（同上各页）：语句只处理这么多元素，发给驱动程序的语句不带它。大于宿主表的 `FOR` 处理表的全部元素，对每个带 `FOR` 的语句都是如此：元素个数是各表的维数与 `FOR` 中最小的一个（ホスト配列，11.0 的 BKDBDBHOSTU002）。为 0 或更小时不处理任何行，而没有页面给出这时的 SQLCODE：这是点 `USQ103`，默认和 `measured` 下被拒绝，`unguaranteed` 下为 100 和 `02000`，`SQLERRD(3)` 为 0。两者在没有数据库时也一样。测试 `for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002`、`for_larger_than_the_tables_bkdbdbhostu002_hrdbrhesql0t`、`for_of_zero_or_less_bkdbdbhostu002_usq103`。
  - `SELECT INTO` 找到的行数等于它处理的元素个数（表的大小和 `FOR` 中较小的一个）时填满这些元素；没有行是 100 和 `02000`，`SQLERRD(3)` 为 0；找到多少行，`SQLERRD(3)` 就是多少。`SELECT` 和 `WITH ... SELECT` 按这条规则，在运行、编译后的程序、Java 和经 ODBC 的数据库中都一样。
  - 行多于元素时：表得到前 n 行，`SQLERRD(3)` 为 n，语句按它的指令结束（SELECT INTO，Visual COBOL 11.0 和 12.0 的 ahi1742952516498；Host Arrays，12.0 的 lld1742952467952；Server Express 4.0 SP2 的 dbhost.htm；The SQLCA Data Structure，12.0 的 iaf1742952518103；ホスト配列，11.0 的 BKDBDBHOSTU002）：

    | 指令 | SQLCODE | SQLSTATE | SQLWARN4 |
    | --- | --- | --- | --- |
    | 无，且没有 `ANSI92ENTRY` | +1 | 21000 | W |
    | `CHECKSINGLETON` | -811 | 21000 | W |
    | `NOCHECKSINGLETON` | 0 | 00000 | 空格 |
    | `ANSI92ENTRY`，没有 `CHECKSINGLETON` 或 `NOCHECKSINGLETON` | -1 | 21000 | W |

    `CHECKSINGLETON` 优先于 `ANSI92ENTRY`，`ANSI92ENTRY` 加 `NOCHECKSINGLETON` 仍为 0 和 `00000`（CHECKSINGLETON，HRDBRHSQLO0B；ANSI92ENTRY，HRDBRHSQLO05，11.0）。描述中的回答说出了 `sqlcode` 时，保留它的结束值和前 n 行；它后面的行不会被查看。页面中的 `DIALECT=MAINFRAME` 是 Enterprise Developer 的选项，在 `SQL(DIALECT=...)` 转换时被拒绝（HRDBRHSQLO03），不会走到。
  - 行少于元素但不为零时：没有页面给出 SQLCODE。这是点 `USQ086`（[手册未规定的行为](../../unspecified-behaviour.md)）；在 `unguaranteed` 下为 0 和 `00000`，`SQLERRD(3)` 为给出的行数，没有警告。说到了 `sqlcode` 的描述中的回答保留它的结束值，在默认级别也运行。0 行是 100 和 `02000`。
  - `USQ085`（找到更多行的 `SELECT INTO`）由页面确定，已经退役：项目文件或 `--unspecified` 仍然设置它或其旧名 `unspecified.sql.openesql-select-into-tables-more-rows` 时，在运行之前停止，并给出 `USQ085 is no longer a point, so remove this setting: ...`（写出所写名字）。测试 `select_into_host_tables_open_esql_ahi1742952516498`、`select_into_host_tables_directives_hrdbrhsqlo0b_hrdbrhsqlo05`、`select_into_host_tables_fewer_rows_usq086`、`select_into_host_tables_of_pro_cobol_unchanged_7_6`、`select_into_host_tables_in_check_lint_and_graph_ahi1742952516498`、`host_tables_through_odbc_hrdbrhesql0k`、`examples_of_host_tables_of_the_guide_ahi1742952516498`、`retired_usq085_setting_is_refused`、`sql-host-tables-mf`、`sql-host-tables-fewer-usq086-mf`。
cobol
            * 被拒绝：QTY 是数字，QTY-TEXT 是 PIC X(10)
                 EXEC SQL SELECT QTY INTO :QTY-TEXT FROM STOCK END-EXEC
            * 可以
                 EXEC SQL SELECT CAST(QTY AS VARCHAR(10)) INTO :QTY-TEXT
                     FROM STOCK END-EXEC
            * 可以：QTY-NUM 是 PIC S9(9) COMP
                 EXEC SQL SELECT QTY INTO :QTY-NUM FROM STOCK END-EXEC
      ```

      例程的输出参数请使用数字宿主变量。
  - 长于其 `PIC X` 宿主变量的文本被截断：SQLCODE 为 +1，与类 01 的每个 `SQLSTATE` 一样（Visual COBOL 12.0 的 fne1742952527671），`SQLWARN1` 表示“输出到字符宿主变量的数据被截断”，`SQLSTATE` 为 `01004`（Visual COBOL 12.0 的 iaf1742952518103；11.0 的 HRDBRHESQL15、HRDBRHESQL16）。测试 `texts_cut_through_odbc_iaf1742952518103`。
  - 此处的点没有值，在每个级别都被拒绝（[手册未规定的行为](../../unspecified-behaviour.md)）：
    - `USQ081`：带指示变量的这种文本，因为没有页面说明指示变量得到什么。
    - `USQ082`：不是 ASCII 的文本，因为没有页面说明放不下的字符如何截断。
    - `USQ083`：程序在查看 `SQLERRMC` 的地方结束，因为 `01004` 的消息来自驱动程序，而这里不询问驱动程序。
    - `USQ084`：同时还有其他警告的截断，例如两行的 `SELECT INTO` 的 `21000`。
  - 二进制列以 `SQL_C_BINARY` 取得，原样放进 `SQL TYPE BINARY(n)`，有 `PICXBINARY` 时放进 `PIC X(n)`：宿主变量较小时截断，并设 `SQLWARN1`、+1 和 `01004`；较大时其余部分填 `X"00"`（GUID-54084BF1）。没有 `PICXBINARY` 时 `PIC X` 宿主变量是点 `USQ033`（GUID-4C913416）。带指示变量的截断是点 `USQ081`。放进两者都不是的宿主变量的二进制列被拒绝。测试 `binary_columns_through_odbc_guid_54084bf1`。
  - 给 `COMP-1` 或 `COMP-2` 宿主变量的浮点列以 `SQL_C_DOUBLE` 取得，原样放进去，`COMP-1` 取最接近的值。超过 `COMP-1` 最大值的是点 `USQ088`，在每个级别都被拒绝：宿主变量“必须与赋给它的值兼容”（HRDBRHESQL0T），而没有页面说明不兼容时怎样。
  - 放进其他宿主变量时，浮点列与其他数字一样以驱动程序的文本取得：`REAL` 0.1 放进 `PIC V9(9)` 是 .1。测试 `floating_point_through_odbc_uie1742952528511`。
- 带宿主变量的动态 SQL：`PREPARE` 对文本调用 SQLPrepare，`EXECUTE` 用 `USING` 的宿主变量替换参数标记，`EXECUTE IMMEDIATE` 执行不带参数的文本，已准备查询的游标用 `USING` 的宿主变量打开（Visual COBOL 12.0 的 PREPARE jmt1742952515913、EXECUTE xhp1742952515067、EXECUTE IMMEDIATE ezh1742952515167、OPEN xth1742952515813）。测试 `dynamic_sql_through_odbc_jmt1742952515913`。
  - 文本原样交给驱动，因此错误出现在 `PREPARE` 还是 `EXECUTE` 由驱动决定；`SQLERRD(3)` 和事务的结束与程序中直接写出的语句相同。与那里一样，只执行查询、原样发送的语句和存储过程的调用，其他语句在驱动之前被拒绝。
  - `EXECUTE IMMEDIATE` 的结果集被丢弃："If any rows are returned, SQLCODE is set to +1"（ezh1742952515167）。没有行的结果集没有返回行，因此为 0。页面没有给出 +1 时的 SQLSTATE，而是否有行只有在语句运行之后才知道，所以程序在 +1 之后查看 SQLSTATE 的地方结束。使用 `TESTSQLSTATE` 时语句本身要依据 SQLSTATE，因此在驱动执行返回结果集的语句之前就被拒绝（`EXECUTE IMMEDIATE` 为此先准备文本）。
  - 空文本为 -19957 "Statement text not found or empty"（hqm1742952528237）。
  - 所在连接被 `CONNECT RESET` 或 `DISCONNECT` 之后，对语句的 `EXECUTE` 是点 `USQ131`，始终拒绝：请重新准备。测试 `prepared_before_disconnect_through_odbc_usq131_iij1742952484981`。
  - 用 `EXECUTE` 执行返回结果集的语句是点 `USQ063`：页面只说不能这样做。默认在驱动执行之前拒绝；在 `unguaranteed` 下结果集像 `EXECUTE IMMEDIATE` 那样被丢弃。测试 `execute_of_a_query_through_odbc_usq063`。
  - 页面说动态语句不能含有的内容是点 `USQ064`：`PREPARE` 文本中的 `SELECT INTO`、宿主变量或注释，`EXECUTE IMMEDIATE` 文本中的 `SELECT INTO`、宿主变量或参数标记，以及宿主变量个数与参数标记个数不同的 `USING`。默认在询问驱动之前拒绝；在 `unguaranteed` 下原样交给驱动。测试 `dynamic_sql_through_odbc_usq064`。
  - 已准备语句属于 `PREPARE` 时的连接。当前连接是其他连接时执行 `EXECUTE` 或打开其游标是点 `USQ065`，由于没有页面说明它在哪个连接上运行，在所有级别都拒绝。测试 `prepared_at_another_connection_through_odbc_usq065`。
  - 存储过程的调用写在花括号里："The whole call statement must be enclosed in braces"（CALL Statements，Visual COBOL 12.0 的 cdz1742952471651）。参数标记后的 `IN`、`INPUT`、`OUT`、`OUTPUT`、`INOUT` 与静态 `CALL` 的宿主变量后的相同。测试 `calls_in_dynamic_sql_through_odbc_cdz1742952471651`。

      ```cobol
      MOVE '{call GETPRICE(?, ? out)}' TO STMT.
      EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
      EXEC SQL EXECUTE S1 USING :ITEM-NO, :PRICE-OF END-EXEC.
      IF SQLCODE = 0 DISPLAY 'PRICE ' PRICE-OF.
      ```

    - `{? = call F(?)}` 的第一个标记得到函数的结果。只返回的参数不会被读取，NULL 需要指示变量。一个数据项可以用于两个标记，各有自己的指示变量，如 `USING :N:IA, :N:IB`；静态 `CALL` 也是如此。测试 `one_item_for_two_parameters_through_odbc_cdz1742952471651_iaq1742951816041`。
    - 给服务器的文本由参数及其值组成，所以 `PREPARE` 什么也不发送：存储过程不存在或参数不同，是 `EXECUTE` 或 `OPEN` 的错误。请在那里检查 SQLCODE，不要只在 `PREPARE` 之后检查。
    - `USING` 中有表时，对表的每一行各执行一次，或按 `FOR` 给出的次数执行。测试 `calls_in_dynamic_sql_with_tables_through_odbc_cdz1742952471651`。
    - 已准备调用的游标可以像厂商的示例那样声明为 `SCROLL ... FOR READ ONLY`（esh1742952471732），但只能 `FETCH NEXT`，因为结果集是 "forward only read only"（yiw1742952217328）。`CLOSE` 把返回的值放进 `OPEN ... USING` 时的宿主变量。测试 `cursors_of_calls_in_dynamic_sql_through_odbc_esh1742952471732_hrdbrhesql0l`。
    - `EXECUTE IMMEDIATE` 执行没有标记的调用，并如上丢弃其结果集。OUT 和 INOUT 参数以及函数的结果也被丢弃：PostgreSQL 以一行给出它们，但它们不是结果集，所以 SQLCODE 是 0 而不是 +1。有两个函数适合该调用而只有一个返回集合时被拒绝：请准备该调用并为它声明游标。测试 `execute_immediate_discards_parameters_through_odbc_ezh1742952515167`。给出结果集的调用的 `EXECUTE` 与静态 `CALL` 一样是点 `USQ112`：请为它声明游标。测试 `result_sets_of_calls_in_dynamic_sql_through_odbc_ezh1742952515167_usq112`。
    - 在 `USQ064` 的任何级别都被拒绝：没有花括号的 `CALL`、文本中的宿主变量、`EXECUTE IMMEDIATE` 中的参数标记、宿主变量个数与标记个数不同。尚未实现：文本中的注释、调用的 `DESCRIBE` 和 `PREPARE INTO`。测试 `refused_calls_in_dynamic_sql_through_odbc_cdz1742952471651`。
  - `DESCRIBE` 和 `PREPARE INTO` 把已准备语句的 SQLDescribeCol 结果写入 SQLDA：SQLD 为列数（不是查询的语句为 0），每列的 SQLTYPE、SQLLEN 和 SQLNAME，无名列取列号（DESCRIBE HRDBRHESQL0C、SQLDA HRDBRHESQL18、BKDBDBDATAS019、BKDBDBDATAS022，Visual COBOL 11.0）。测试 `describe_through_odbc_hrdbrhesql0c`、`sqlvars_of_odbc_types_hrdbrhesql18`。
    - `TINYINT`、`SMALLINT`、`INTEGER` 为 502、500、496，SQLLEN 为 1、2、4（COMP-5）；`NUMERIC` 和 `DECIMAL` 为 484，SQLLEN 第一个字节为精度、第二个字节为小数位（COMP-3）；`CHAR` 为 452，`VARCHAR` 为 452（`DESCRIBEVARCHARPICX`，默认）或 448（`DESCRIBEVARCHAR49`），SQLLEN 为列长。可为 NULL 的列取奇数 SQLTYPE。
    - 日期、时间、时间戳在 `DESCRIBEDTREC`（`BEHAVIOR=ANSI` 或 `UNOPTIMIZED` 也会设置）下为 386、390、394，在 `DESCRIBEDTCHAR`（`BEHAVIOR=OPTIMIZED` 或 `MAINFRAME` 也会设置）下为 384、388、392。都没有指定时各页面说法不一：点 `USQ075`，默认拒绝，`unguaranteed` 时取记录形式。明确指定的 `DESCRIBEDTCHAR` 或 `DESCRIBEDTREC` 不论在 `BEHAVIOR` 之前还是之后都优先：`DESCRIBEDTREC` 覆盖 `BEHAVIOR=OPTIMIZED`（GUID-D9FDAD96），而只有 `OPTIMIZED` 设置 `DESCRIBEDTCHAR`（GUID-158F8CE2）。
    - 手册没有给出的部分是点 `USQ074`，默认在写入 SQLDA 之前拒绝：`BIGINT` 的 SQLLEN（页面写 "1, 2, 4, or 18"）、日期时间的 SQLLEN、浮点列和长列、驱动以 Unicode 给出的列、不知道能否为 NULL 的列。`unguaranteed` 时取同名的 SQLTYPE（ESQL-BIGINT 492 等）。测试 `describe_through_odbc_usq074_usq075`。
    - 二进制列和其他 ODBC 类型（`BIT`、`GUID`、区间）被拒绝。
  - `DESCRIBE CURSOR` 按同样的规则把打开的游标的 SQLDescribeCol 结果放入 SQLDA（Enterprise Developer 12.0 的 elf1742952514882）。它发往游标所在的连接，即使当前连接是另一个；它不移动游标，下一条 `FETCH` 仍给出原来的行。`GET NEXT RESULT SET` 之后描述的是那个结果集。测试 `describe_cursor_through_odbc_elf1742952514882_hrdbrhesql18`。
    - 没有打开的游标被拒绝，有 `ANSI92ENTRY` 时也一样，因为页面没有给出 SQLCODE。使用 AUTOCOMMIT 时每条 `DESCRIBE CURSOR` 都被拒绝，与 `FETCH` 相同：`OPEN` 之后的提交可能已经关闭了游标。请使用默认的 `SQL(NOAUTOCOMMIT)`。测试 `describe_cursor_which_is_not_open_through_odbc_elf1742952514882_bcj1764777205979_hrdbrhsqlo06`。
    - PostgreSQL 中没有声明精度的 `NUMERIC`，例如 `X NUMERIC`、`X + 0` 或 `SUM(D)`，属于点 `USQ074`：SQLLEN 应为结果的精度和小数位（BKDBDBDATAS022），而驱动程序给出的是其默认值 28 和 6，或者到目前为止读取的行的值。默认拒绝；`unguaranteed` 时程序得到驱动程序此刻给出的值。在查询中用 `CAST` 可以解决：`SELECT CAST(X AS NUMERIC(9,3)) ...`。对语句的 `DESCRIBE` 给出驱动程序的默认值，不涉及该点。测试 `describe_cursor_of_a_numeric_through_odbc_usq074_bkdbdbdatas022`。
    - 声明了的精度照常描述，最大为 255。连接字符串中有 `Parse=1`，或者游标带有并发选项时，驱动程序不能区分声明的精度 28 和它的默认值：此时两者都是该点，用 `CAST` 转换为小于 28 的精度即可解决。
    - 被拒绝：已经没有结果集的游标。尚未实现：PostgreSQL 把 `OUT` 参数作为行给出的存储过程的游标。
  - `DESCRIBE SELECT LIST FOR` 就是 `DESCRIBE`，即其默认形式。`DESCRIBE BIND VARIABLES FOR` 改为放入输入参数，即 SQLDescribeParam 给出的内容：SQLD 为参数个数（没有参数的语句为 0），每个参数的 SQLTYPE 和 SQLLEN 与列相同（DESCRIBE HRDBRHESQL0C、BKDBDBDATAS019）。测试 `describe_bind_variables_through_odbc_hrdbrhesql0c`、`describe_select_list_and_bind_variables_hrdbrhesql0c`。
    - 没有页面给出参数的 SQLNAME（HRDBRHESQL18 只说列）。它与 `USQ074` 的其余部分一起保留为未定：默认在触及 SQLDA 之前拒绝，`unguaranteed` 时为参数的位置，与派生列相同。
    - 没有经 ODBC 的数据库时，`DESCRIBE BIND VARIABLES FOR` 在运行时被拒绝：输入描述的应答描述的是列，而不是参数。
    - `DESCRIBE` 和 `USING DESCRIPTOR` 都把 `DECIMAL` 的精度和小数位作为 SQLLEN 的两个字节写入和读取，因此 COMP-5 的 SQLLEN 与 BINARY 的一样可用（测试 `describe_with_a_comp5_sqlda_hrdbrhesql18`）。
  - `FETCH`、`EXECUTE`、`OPEN` 的 `USING DESCRIPTOR`（以及 `FETCH INTO DESCRIPTOR`）按程序设置的 SQLTYPE 和 SQLLEN，使用 SQLDATA 处的宿主变量和 SQLIND 处的指示变量，与没有数据库时相同（BKDBDBDATAS020、BKDBDBDATAS021），[字节顺序](#sqlda-order-of-bytes)也相同：COMP-5 项的 492 作为 BIGINT 发送，加 8192 的 COMP 项作为 numeric 发送。测试 `describe_through_odbc_hrdbrhesql0c`。
- 在询问驱动程序之前被拒绝：无符号压缩十进制宿主变量（uie1742952528511）；`kind = "postgresql"` 时的 `ALLOWNULLCHAR`（HRDBRHSQLO04）；`AT`；需要 `kind = "oracle"` 的 Pro\*COBOL 语句，以及既非 OpenESQL 也非 Pro\*COBOL 的语句；`kind = "oracle"` 时的 OpenESQL。测试 `open_esql_through_odbc_without_a_driver_bcj1764777205979`。
- `INIT=S` 和 `INIT=X` 在任何运行中都被拒绝（测试 `other_options_of_open_esql`）。
- 尚未实现、因而被拒绝：`INSERT`、搜索式 `UPDATE` 或 `DELETE`、`SELECT INTO`、`FETCH NEXT`、`CALL` 以及已准备 `INSERT`、`UPDATE`、`DELETE` 或调用的 `EXECUTE` 以外的语句的宿主表，`NEXT`、`PRIOR`、`FIRST`、`LAST` 以外的 `FETCH`，`AT`，不是 SQL 的 OpenESQL 语句（如 `BEGIN TRAN`、`QUERY ODBC`），宿主变量表的其余部分，以及 Java 翻译：它把 `[database]` 的 ODBC kind 作为尚未实现拒绝（测试 `java_refuses_openesql_through_odbc_bcj1764777205979`）。`CONNECT` 之后的这些语句在驱动程序执行之前被拒绝（测试 `not_done_through_odbc_yet_hrdbrhsqlo0b`）。
  - 点 `USQ087`：多组中的一组发生驱动程序错误，此时之前的各组已经执行。OpenESQL 把宿主表作为数组绑定（`PARAMARRAY`，默认，HRDBRHSQLO0V），所以由驱动程序决定是否执行其余各组，而没有页面给出这时的 SQLCODE 和 `SQLERRD(3)`。在每个级别都被拒绝。
  - `DELETE` 的 `SQLERRD(3)` 是“受影响的行数”（Visual COBOL 12.0 的 iaf1742952518103），因为它自己的页面没有说明。
  - `FETCH NEXT`（唯一能放进表的 `FETCH`）逐行取得下面的行，个数等于它处理的元素个数。`SQLERRD(3)` 是它“实际取得的行数”，不含之前的 `FETCH` 语句的行。没有行是 100 和 `02000`，表保持原值。驱动程序在到达行尾时给出的警告不会被读取，程序也看不到它，因为点 `USQ089` 和 `USQ092` 会拒绝能显示它的情况。
  - 点 `USQ089`：取到了行但少于元素个数，无论是因为行已取完，还是在取到一些行之后驱动程序出错。在每个级别都被拒绝，在表得到任何值之前。
  - `USING` 中带表的已准备 `INSERT`、`UPDATE` 或 `DELETE` 的 `EXECUTE`，对表的每组元素各执行一次，组数为表的元素个数或 `FOR` 给出的个数，即“处理的宿主数组元素的最大个数”（EXECUTE，Visual COBOL 12.0 的 xhp1742952515067，11.0 的 HRDBRHESQL0G）。宿主数组用一条语句执行“多次 CALL、EXECUTE、INSERT 或 UPDATE 操作”（ホスト配列，11.0 的 BKDBDBHOSTU002）。`SQLERRD(3)`、100 和点 `USQ087` 与程序中直接写出的语句相同；只有一组且失败时是驱动程序的错误。测试 `execute_with_host_tables_through_odbc_xhp1742952515067`。
  - 在询问驱动程序之前被拒绝：返回结果集的已准备语句、或 `INSERT`、`UPDATE`、`DELETE` 以外的已准备语句的 `EXECUTE` 在 `USING` 中带表，以及其他语句的宿主表。`CALL` 的宿主表见下。
- `CALL`（Visual COBOL 12.0 的 iaq1742951816041）和 `EXECSP`（gmc1742952483983）以 ODBC 的转义序列 `{? = call name(...)}` 交给驱动程序；对 PostgreSQL 则以 SQL 发送。测试 `calls_through_odbc_iaq1742951816041`、`calls_of_stored_procedures_iaq1742951816041_gmc1742952483983`。
  - 对 PostgreSQL，过程以 `CALL name(...)` 发送，只返回的参数写为 NULL；函数以 `SELECT * FROM name(...)` 发送。psqlODBC 只把转义序列当作函数调用，过程会以 42809 失败。每次调用前在 `pg_proc` 中查询该名称是否为过程，以及它的参数。
  - 按参数的个数和名称只有一个例程符合调用时：数字转换为该参数的类型，因为 PostgreSQL 不会为 `numeric` 找到参数为 `INTEGER` 的例程（42883），带小数的值由 PostgreSQL 舍入，例如对 `INTEGER` 从 2.5 变为 3；哪些参数返回，调用与例程必须一致，否则在调用之前拒绝（见下）。测试 `numbers_for_routines_of_postgresql_through_odbc_iaq1742951816041`、`calls_and_routines_of_postgresql_iaq1742951816041`。
  - 有多个例程（过程和函数一视同仁）符合时，调用 PostgreSQL 按类型会选择的那一个（其文档 10.3 “Function Type Resolution”）。返回的参数在调用之前与它比较，所以 `CALL P(:X, :Y OUT)` 不会把第一个 `INOUT` 参数的值放入 `Y`。测试 `overloads_of_postgresql_through_odbc_iaq1742951816041_uie1742952528511`、`routines_which_postgresql_chooses_iaq1742951816041_uie1742952528511`。
- 同名例程不止一个时（包括参数个数不同的），值都转换为被调用例程的类型，所以不会运行其他例程。参数本身不接受的值不转换：对 `P(INTEGER)` 使用 `CALL P(4.5)` 仍是 PostgreSQL 的错误 42883。测试 `routines_not_known_before_the_call_through_odbc_iaq1742951816041`。
- 数字的类型是页面为其宿主变量给出的类型：带 `COMP`、`COMP-5` 或 `BINARY` 的 `PIC S9(4)` 是 `SMALLINT`（jaa1742952539433），带这些的 `PIC S9(9)` 是 `INTEGER`（kpz1742952539497），`PIC S9(18) COMP-5` 是 `BIGINT`（ocn1742952539566；前两种和 `COMP-3` 也见 uie1742952528511）。`COMP-X` 和 `PIC X(n) COMP-5` 按 2、4、8 字节与上述相同。页面没有列出 `PIC S9(7) COMP-5`；它是 `INTEGER`，是这里根据 “a 4-byte integer” 得出的结论，其他 2、4、8 字节的 PICTURE 也是如此，例如有 `IBMCOMP` 时的 `PIC S9(6) COMP-5`。因此在 `P(INTEGER)` 与 `P(NUMERIC)` 之间，`PIC S9(9) COMP-5` 找到前者，`PIC S9(9) COMP-3` 找到后者。测试 `integers_for_routines_of_postgresql_through_odbc_uie1742952528511_jaa1742952539433_kpz1742952539497_ocn1742952539566`。
- 其他数字都是 `numeric`，与驱动程序发送的一样，包括这些页面都没有列出的 `PIC S9(18) COMP`、页面同时列为 `BIGINT` 和 `DECIMAL` 的 `PIC S9(18) COMP-3`，以及 1、3、5、6、7 字节的数字，例如没有 `IBMCOMP` 时的 `PIC S9(6) COMP-5`。整数类型无法决定例程时也是如此：在 `P(NUMERIC)` 与 `P(INTEGER)` 之间，`PIC S9(4) COMP-5` 找到前者。只有没有例程接受它时，不带小数的数字才取其位数对应的整数类型：在 `P(INTEGER)` 与 `P(TEXT)` 之间，`PIC S9(9) COMP-3` 找到前者。`P(INTEGER)` 与 `P(BIGINT)` 对 `SMALLINT` 同样合适，`PIC S9(4)` 找不到其中任何一个。
- 调用之前无法得知选择时（参数是表达式、`anyelement` 等伪类型、两个模式中类型相同的例程、给文本参数的字节），由 PostgreSQL 选择，再由行的列名判断是哪个例程：列名是例程参数的名称，结果的列名则是函数的名称。语句准备好之后（SQLPrepare、SQLDescribeCol），例程运行之前，psqlODBC 就给出这些列名。测试 `routines_not_known_before_the_call_through_odbc_iaq1742951816041`。类型无法决定时，调用唯一不带 `VARIADIC` 的例程，但参数是表达式时除外。没有任何例程与调用一致时，在调用之前拒绝，多个例程中的一个接受送出的值但没有对应 `OUT` 的内容时也是如此（名称只有一个例程时，它的结果或 `TABLE` 的列给 `OUT` 参数）；列名表明所选例程与调用不一致，或无法表明是哪一个时，同样在调用之前拒绝。
- PostgreSQL 找不到例程时，它的错误就是该语句的错误，表达式中的数字也是如此：对 `F(INTEGER)` 使用 `F(:H)` 得到 42883。
  - `VARIADIC` 接受一个或多个值，只能按位置给出；有默认值时可以省略。`pg_temp.名称` 是会话自己的例程。返回 `void` 的函数不给出结果集，所以不需要游标。测试 `overloads_of_postgresql_through_odbc_iaq1742951816041_uie1742952528511`。
  - `OUT` 和 `INOUT` 可以互相代替，如 `CALL` 页面的示例；写 `OUT` 时过程得到 NULL。数据库中为 `OUT` 的参数，即使调用写 `INOUT` 也得到 NULL，因为 PostgreSQL 不把它的值交给过程（“CALL”）：`PIC X` 中的空格不必是 `DATE`。对返回的参数写 `IN`、不写方向或给出字面量时拒绝，对不返回的参数写 `OUT` 或 `INOUT` 时也拒绝。游标可以只发送 `INOUT` 参数，这时返回的行就是结果集。`EXECSP` 的 `OUT` 和 `OUTPUT`（gmc1742952483983）与 `CALL` 的相同，对 `INOUT` 参数也是如此：页面为两种语句给出同样的方向关键字（Net Express 5.1 的 `dbesql.htm`，Enterprise Developer 2.2 Update 2 的 BKDBDBESQL）。测试 `directions_of_parameters_of_postgresql_through_odbc_iaq1742951816041_gmc1742952483983`。
  - 返回的值取自 PostgreSQL 给出的那一行，按过程声明参数的顺序或按参数名称对应。如果该行的列与接收它们的宿主变量不是一一对应，则拒绝；只有从该行才能看出时，在调用之后拒绝。结果与返回的参数同时出现时，在调用之前拒绝，因为 PostgreSQL 的函数不会两者都有。测试 `calls_of_postgresql_through_odbc_iaq1742951816041`、`calls_for_postgresql_iaq1742951816041`。
  - 参数是送出的（`IN`、`INPUT` 或不写）、返回的（`OUT`、`OUTPUT`）或两者兼有的（`INOUT`）。只返回的参数和结果在调用之前不读取。NULL 通过指示变量返回；没有指示变量时被拒绝。
  - 字面量按原样送出。按名称给出的参数对 PostgreSQL 是 `name => ?`，对其他服务器因未核对而被拒绝。`WITH RECOMPILE` 被忽略。
  - 被拒绝：省略的参数、字面量之后的方向、作为参数的 `DECLARE CURSOR`、名称在宿主变量中的存储过程，以及通过 ODBC 时参数之后的文本（`CALL P (1) FOO`、`CALL P WITH FOO`、`EXECSP P (:N) FOO`）：`CALL with something after its parameters` 或 `EXECSP with something after its parameters`。
  - **受影响的程序**：通过 ODBC 使用 `CALL P WITH FOO` 或 `EXECSP P (:N) FOO` 的 OpenESQL 程序。旧版会运行，驱动程序收到 `{call P WITH FOO()}` 或 `{call P((?) FOO)}`，并给出它的 SQLCODE 错误；现在它们在驱动程序之前停止，消息为 `not supported with a database through ODBC yet: CALL with something after its parameters (iaq1742951816041 of Visual COBOL 12.0)` 或 `not supported with a database through ODBC yet: EXECSP with something after its parameters (gmc1742952483983 of Visual COBOL 12.0)`。请改正或去掉该词。若在输入描述的答案中运行而不经过 ODBC，语句仍按原样作为文本发送（OES-102）。
  - 带宿主表时，对表的每组元素各调用一次，次数由 `FOR` 给出（yiw1742952217328）。多组中有一组出错是点 `USQ087`。测试 `calls_with_host_tables_through_odbc_yiw1742952217328`。
- 存储过程的结果集需要一个用于其调用的游标，它是“forward only read only”的（yiw1742952217328）。测试 `result_sets_through_odbc_yiw1742952217328_qez1742952484255_hrdbrhesql0l`。
  - `GET NEXT RESULT SET` 使下一个结果集可用，对含有多个查询的游标也是如此；没有下一个时给出 100 和 `02000`（qez1742952484255）。其间某条语句的行数不是结果集，会被跳过。对未打开的游标使用它会被拒绝。
  - 结果和返回的参数由 `CLOSE` 给出，而不是 `OPEN`（OPEN，11.0 的 HRDBRHESQL0L）。
- 对 PostgreSQL，这就是调用给出的那一行，`FETCH` 也可以读取它。函数为它们给出的不是恰好一行时，是点 `USQ114`，在 `CLOSE` 时拒绝。行的列与宿主变量不对应时，以此为由拒绝。测试 `close_of_a_call_with_other_than_one_row_through_odbc_usq114_hrdbrhesql0l`。
- 有 `AUTOCOMMIT` 时，这样的 `CLOSE` 与所有游标的 `CLOSE` 一样被拒绝，因为 `OPEN` 之后的提交可能已经关闭了游标。测试 `changes_of_procedures_through_odbc_hrdbrhsqlo06`。
  - 没有游标的 `CALL` 得到结果集是点 `USQ112`。对 PostgreSQL，调用函数而不给出接收结果的宿主变量（返回 `void` 的函数除外），或给出了但函数返回的不是恰好一行，也属于这种情况。
  - 存储过程运行之后的拒绝会说明它所做修改的去向：有 `AUTOCOMMIT` 时保留，因为 “each SQL statement is treated as a separate transaction”（HRDBRHSQLO06）；没有时回滚。调用时不会关闭 `AUTOCOMMIT`，所以自己提交的 PostgreSQL 存储过程可以在它之下运行。测试 `changes_of_procedures_through_odbc_hrdbrhsqlo06`。
  - 返回的日期、时间或时间戳与列中的一样，按 `DATE`、`TIME` 和 `TSTAMPSEP` 放入 `PIC X` 宿主变量（GUID-E8BBD698）。对于其他宿主变量，或长度不够的宿主变量，在调用之后拒绝。测试 `dates_from_routines_through_odbc_guid_e8bbd698_iaq1742951816041`。
  - 返回的二进制值按二进制列处理：由两个 49 级项目组成的集团项和 `VARBINARY` 得到它的字节，没有 `PICXBINARY` 的 `PIC X` 是点 `USQ033`。对于 PostgreSQL，类型由它给出的行得知。对于其他服务器，类型由 `SQLDescribeParam` 得知；无法得知时，返回值的 `PIC X` 或 49 级参数在过程运行之前被拒绝，因为驱动程序可能把字节作为十六进制数字给出。`kind = "mysql"` 总是如此，因为没有核对过它的驱动程序。测试 `binary_parameters_through_odbc_tvg1742952540748_guid_4c913416`。
  - 调用的游标若带有 `FORWARD` 以外的滚动选项、只读以外的并发或敏感性，会被拒绝。
  - `OPEN` 的 `USING` 中的宿主表是点 `USQ090`，在程序转换为中间表示时、在每个级别都被拒绝，有没有数据库都一样：宿主数组的页面没有提到 `OPEN`，`OPEN` 也没有 `FOR`（12.0 的 xth1742952515813）。测试 `host_tables_in_open_of_open_esql_usq090`。
- `SELECT INTO`：一行；没有行是 100；多于一行时保留第一行，按上文 `CHECKSINGLETON` 的规则（HRDBRHSQLO0B）。只有第一行放进宿主变量；第二行只用来说明还有更多行。带 `CHECKSINGLETON` 或 `ANSI92ENTRY` 时，单行 `SELECT INTO` 多于一行被拒绝，因为页面没有说宿主变量这时得到什么。测试 `select_into_and_cursors_through_odbc_hrdbrhsqlo0b`、`not_done_through_odbc_yet_hrdbrhsqlo0b`。
- 查询的 `DECLARE CURSOR`、`OPEN`、`FETCH`（一行）和 `CLOSE`。最后一行之后 `FETCH` 是 100（HRDBRHESQL0I）。
  - 对已打开的游标执行 `OPEN`，在它是错误的情况下（带 `ANSI92ENTRY` 或 `CHECKDUPCURSOR`，见上文），在数据库执行查询之前就给出该错误。测试 `open_again_with_ansi92entry_through_odbc_hrdbrhsqlo0a`。
  - `OPEN` 在查询执行之前向驱动程序请求游标的类型、并发和敏感性，并把 COBOL 游标的名称作为它的游标名。测试 `scrollable_cursors_through_odbc_wyi1742952484157`、`cursors_through_odbc_by_behavior_hrdbrhsqlo08`。
- 类型是 `DECLARE CURSOR` 的滚动选项（`KEYSET`、`DYNAMIC`、`STATIC`、`FORWARD`），即 ODBC 中同名的游标类型（DECLARE CURSOR，Visual COBOL 12.0 的 vrs1742952484075）。
- 没有滚动选项时由 `BEHAVIOR` 决定：可更新的游标取 `UPD_CURSOR`，默认 `KEYSET`，SQL Server 上为 `DYNAMIC`；只读的游标取 `RO_CURSOR`，默认 `FORWARD`（HRDBRHSQLO08、BKDBDBESQL08F004、BKDBDBESQL08F006："standard ODBC types"）。`kind = "sqlserver"` 时没有 `RO_CURSOR` 的只读游标被拒绝：其默认值是 "FORWARD or IC_FH"（HRDBRHSQLO08），在支持 MARS 的连接上 `IC_FH` 变为 `FORWARD`（BKDBDBESQL08F004），而输入的描述没有说明连接是否支持 MARS。
- 预备语句的游标（`DECLARE C CURSOR FOR S1`）在 `OPEN` 时按 `PREPARE` 的文本决定是否可更新，规则与静态 `DECLARE CURSOR` 的查询相同：其中的 `FOR UPDATE` 配合 `UPD_CURSOR` 和 `UPD_CONCURRENCY` 的行为与静态游标一样。测试 `cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004`。
- 并发取 `DECLARE CURSOR` 的并发，否则可更新的游标取 `UPD_CONCURRENCY`，默认 `LOCK`（BKDBDBESQL08F005）；`LOCK` 是 `SQL_CONCUR_LOCK`，`OPTCC` 是 `SQL_CONCUR_ROWVER`，`OPTCCVAL` 是 `SQL_CONCUR_VALUES`。`OPTIMISTIC` "selects an optimistic concurrency mode (OPTCC or OPTCCVAL) that is supported by the driver"：取驱动程序对该游标类型支持的那一个。只读的游标保持 `SQL_CONCUR_READ_ONLY`。
- `SENSITIVE` 和 `INSENSITIVE` 是 `SQL_ATTR_CURSOR_SENSITIVITY`。
- 滚动游标的 `FETCH NEXT`、`PRIOR`、`FIRST` 和 `LAST` 通过 `SQLFetchScroll` 到达相应位置。那里没有行时，"SQLCODE is set to 100 and SQLSTATE is set to 02000"（FETCH，12.0 的 wyi1742952484157，11.0 的 HRDBRHESQL0I）。
- 驱动程序不接受其中某项、或改用另一个值（`01S02`）时，在查询执行之前拒绝，因为页面没有说明此时 OpenESQL 怎么做。psqlODBC 接受 `STATIC`、`KEYSET` 和并发 `OPTCC`；对 `DYNAMIC` 给出另一种类型，对 `LOCK` 和 `OPTCCVAL` 给出另一种并发，也不接受敏感性（`HYC00`）。所以在 PostgreSQL 上，默认 `LOCK` 的 `FOR UPDATE` 游标被拒绝。每个属性设置后都会读回，驱动程序没有按设置保留的属性同样被拒绝（单元测试 `attributes_read_back_through_odbc_vrs1742952484075`）。查询执行时驱动程序的警告就是 `OPEN` 的警告：psqlODBC 对 `KEYSET` 或 `FORWARD` 配合 `OPTCC` 给出 `01S02`（"cursor updatability changed"），所以 `OPEN` 的 SQLCODE 是 1。测试 `cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004`。
- 驱动程序支持多个可选项时的 `SCROLL` 和 `OPTIMISTIC`（psqlODBC 有 `KEYSET` 和 `STATIC`）是点 `USQ079`，因为没有页面说明 OpenESQL 选哪一个。默认在查询执行之前拒绝该游标；在 `unguaranteed` 时取驱动程序支持的 `KEYSET`、`STATIC`、`DYNAMIC` 中的第一个，`OPTCC` 先于 `OPTCCVAL`，并给出该点的警告。测试 `scrollable_cursors_through_odbc_wyi1742952484157`、`scroll_and_optimistic_options_through_odbc_vrs1742952484075`。
- 同样在查询执行之前拒绝：驱动程序不支持任何可选项时的 `SCROLL` 和 `OPTIMISTIC`；`BEHAVIOR=UNOPTIMIZED` 使之滚动的游标，因为其类型取决于驱动程序是否有 `DYNAMIC`（HRDBRHESQL0Y）；没有滚动选项的 `DECLARE CURSOR` 中 `READ ONLY` 以外的并发，因为没有页面说明此时是否由 `UPD_CURSOR` 决定类型；SQL Server 专用的 `FASTFORWARD`、`RO_CURSOR=FF` 和 `IC_FH`；以及这四种以外的 `FETCH`，FETCH 的页面没有它们。
- 打开的游标留在打开它的连接上：`FETCH` "automatically switches to the connection associated with the DECLARE CURSOR statement if different than the current connection, but only for the duration of the statement"（wyi1742952484157），`CLOSE` 关闭该连接上的 ODBC 语句。
  - 定位 `UPDATE` 或 `DELETE`（`WHERE CURRENT OF` 某游标）按原样交给驱动程序，仅在该语句期间在游标的连接上执行（Visual COBOL 12.0 的 UPDATE (Positioned) bmh1742952517431、DELETE (Positioned) fut1742952514698）。测试 `positioned_update_through_odbc_bmh1742952517431`。字面量中的 `CURRENT OF` 不会使语句成为定位语句。
- OpenESQL "sets ODBC cursor names to be the same as COBOL cursor names to facilitate positioned update and delete"（同上页面）。`CURSORCASE` 时是书写的名称；默认的 `NOCURSORCASE` 时是以大写书写的名称。
- 驱动程序是否接受是驱动程序的事（"Not all drivers provide support for positioned update"），其错误就是该语句的错误。psqlODBC 只在连接字符串有 `UseDeclareFetch` 时支持；此时 PostgreSQL 把不带引号的名称折成小写，所以 `WHERE CURRENT OF C1` 是 `34000`，而 `CURSORCASE` 下的 `c1` 可以执行。
- 在驱动程序执行之前拒绝：未打开的游标，因为页面没有给出其 SQLCODE；以及 `NOCURSORCASE` 下以小写书写的游标，因为没有页面说明其 ODBC 游标名是书写的名称还是大写。
- 动态 SQL 中的定位语句在执行时按原样交给当前连接：`PREPARE` 可以在 `OPEN` 之前，每次 `FETCH` 之后的 `EXECUTE` 修改该行。驱动程序按名称查找游标。没有页面说动态 SQL 会切换到游标的连接，所以请先用 `SET CONNECTION` 设定。在该连接上没有打开的游标是驱动程序的错误，SQLCODE -10000，PostgreSQL 给出 `34000`，`COMMIT` 之后给出 `24000`；其他服务器的驱动程序在 `COMMIT` 之后可能仍接受该语句。与静态语句一样，psqlODBC 只有在连接字符串有 `UseDeclareFetch`、使用 `CURSORCASE` 且名称为小写时才能找到游标；缺少其中之一时也是 `34000`。`USING` 中的宿主表被拒绝："You cannot use host arrays with positioned update"。测试 `positioned_in_dynamic_sql_through_odbc_bmh1742952517431_fut1742952514698`。
- SQLCODE 和 SQLSTATE 按上文来自驱动程序的诊断：`01` 是 1，其他类是 -10000，`IM` 被拒绝（测试 `sqlcode_of_sqlstate_fne1742952527671`）。消息进入 `SQLERRMC` 和 `MFSQLMESSAGETEXT`。
  - 错误是 -10000，带 "The first error message returned by the ODBC call SQLError"（hqm1742952528237）：第一个错误记录给出消息和 SQLSTATE，跳过它前面的警告。没有错误的记录被拒绝。测试 `first_error_message_of_sqlerror_hqm1742952528237`。
  - 没有诊断记录的错误是 -10000，"Unable to retrieve ODBC error"，没有 SQLSTATE。
  - `SELECT INTO` 的警告是 1 加上它的 SQLSTATE，行照样放进宿主变量。psqlODBC 把函数发出的警告给成 `01000`。测试 `warnings_of_select_into_through_odbc_fne1742952527671`。
- 宿主变量以文本交给驱动程序，NULL 由指示变量给出。`COMP-1` 作为 `SQL_REAL`、`COMP-2` 作为 `SQL_DOUBLE`、`SQL TYPE BINARY(n)` 作为带全部字节的 `SQL_BINARY` 原样交给驱动程序（Visual COBOL 12.0 的 uie1742952528511；11.0 的 GUID-54084BF1：“OpenESQL 不做数据转换”）。测试 `floating_point_through_odbc_uie1742952528511`、`binary_columns_through_odbc_guid_54084bf1`。
  - 大型机十六进制格式的 `COMP-1` 和 `COMP-2`（IBM 的规则，没有 Micro Focus 的规则时）作为 `SQL_DOUBLE` 交给驱动程序，即最接近其值的 double：`COMP-1` 中的 0.1 是 0.10000002384185791015625。测试 `hexadecimal_floating_point_through_odbc_uie1742952528511`。
  - `SQL TYPE VARBINARY(n)`（`S9(4) COMP-5` 的 49 级长度和 49 级值，GUID-B5BE97B5）作为 `SQL_VARBINARY`、`SQL TYPE LONG-VARBINARY(n)`（`S9(9) COMP-5` 的长度，GUID-03F56450）作为 `SQL_LONGVARBINARY`，以其长度所计的字节交给驱动程序。取入时列以其字节原样放入，不做转换，设置长度，值的其余部分以 x"00" 填充；更长的列截断为值的长度，带 `SQLWARN1` 和 SQLSTATE 01004，输入描述中更长的回答是错误（12.0 的 tvg1742952540748："OpenESQL does not perform data conversion"，较大的字段 "padded with null (x"00") bytes"）。测试 `varbinary_host_variables_of_open_esql_tvg1742952540748`（无数据库）和 `varbinary_through_odbc_tvg1742952540748`。
  - `BINARY`、`VARBINARY` 和 `LONG-VARBINARY` 的字节原样发送，源程序是 Shift_JIS 时也一样。指示变量为 NULL 时不读取长度。测试 `binary_host_variables_by_their_bytes_tkm1742952540666_tvg1742952540748`。
  - 由两个 49 级项目组成的集团项是 tvg1742952540748 的第三种形式，像 `VARBINARY` 一样接收二进制列。发送到字符列时作为 `VARCHAR`，发送到二进制列时作为 `SQL_VARBINARY`。页面指明动态 SQL 和 `ALLOWNULLCHAR` 可以把数据放入二进制列，所以在 `EXECUTE` 和 `OPEN` 的 `USING` 中以及有 `ALLOWNULLCHAR` 时这样发送；在其他静态语句中，二进制列以及不是文本的字节是点 `USQ110`。
- 类型由 `SQLDescribeParam` 得知。对于 PostgreSQL，只在字节不是 ASCII 或含有反斜杠时询问，因为其他字节两种方式都相同。
- 无法得知类型时，没有 `ALLOWNULLCHAR` 的静态语句把文本作为 `VARCHAR` 发送（xmk1742952487196）。`kind = "mysql"` 总是如此，因为没有核对过它的驱动程序。
- 在动态 SQL 中和有 `ALLOWNULLCHAR` 时，不是 ASCII 或含有反斜杠的字节这时是点 `USQ113`：默认拒绝，`unguaranteed` 时作为 `VARCHAR` 发送。其他文本作为 `VARCHAR` 发送；PostgreSQL 以外的服务器的二进制列如何处理它，没有核对过。测试 `level_49_text_of_unknown_type_through_odbc_usq113_xmk1742952487196`。
- 源程序的编码不是 UTF-8（例如 Shift_JIS）时，不是 ASCII 的字节原样发送到二进制列；发送到字符列时被拒绝，因为不知道客户端的代码页。测试 `level_49_group_through_odbc_tvg1742952540748`。
- 询问时 PostgreSQL 对语句本身给出的错误（例如表不存在时的 42P01）就是该语句的错误：程序得到 SQLCODE -10000 和这个 SQLSTATE，`WHENEVER SQLERROR` 起作用。42P18 是 PostgreSQL 无法给出类型（`:VX IS NULL`），只表示类型未知。对于其他服务器，只有连接中断（类 08）、表不存在（42S02）和列不存在（42S22）是语句的错误；对此只有单元测试 `errors_of_a_statement_which_is_described_hqm1742952528237`。测试 `errors_of_the_server_for_level_49_text_through_odbc_hqm1742952528237`。
- 测试 `level_49_text_into_binary_columns_through_odbc_tvg1742952540748`、 `level_49_group_gets_a_binary_column_tvg1742952540748`、`level_49_group_through_odbc_tvg1742952540748`。
  - `VARBINARY` 和 `LONG-VARBINARY` 的声明在使用 OpenESQL 时，以及方言 MF 没有指定预编译器时，生成 OpenESQL 的项目；其他情况生成 Db2 的项目（SC27-8845-02，Table 61）。`SQL TYPE IS ROWID` 被拒绝，因为它是 "Valid for DB2 ECM but only for DB2 for z/OS servers"（rno1742952542912、eqd1742952542107）。测试 `sql_types_by_precompiler_guid_03f56450_guid_b5be97b5_rno1742952542912`、`rowid_of_db2_ecm_rno1742952542912_eqd1742952542107`。
  - `PIC X` 宿主变量按 `PICXBINDING` 发送（Visual COBOL 12.0 的 ski1742952487030，11.0 的 GUID-B62C5427）。`DEFAULT` 去掉末尾空格，全是空格时发送一个空格，作为定长数据（`SQL_CHAR`）。`PAD` 和 `FIXED` 保留空格，作为定长数据。`TRIM` 和 `VARIABLE` 与 `DEFAULT` 相同，但作为变长数据（`SQL_VARCHAR`）。`TRIMALL` 对全是空格的变量发送空字符串。测试 `picxbinding_through_odbc_ski1742952487030`。`DETECTDATE` 转换过的日期、时间或时间戳，在 `PAD` 和 `FIXED` 时用空格补足到宿主变量的长度，其他值时末尾没有空格。测试 `detectdate_server_through_odbc_xcz1742952523748`。
  - 对 SQL Server，`DEFAULT` 在 SBCS 区域设置下发送定长数据，在 DBCS 区域设置下发送变长数据。描述没有给出区域设置，所以 `DEFAULT` 且 `kind = "sqlserver"` 时的 `PIC X` 宿主变量被拒绝。
  - 对未打开的游标，或已被 `COMMIT`、`ROLLBACK` 关闭的游标执行 `CLOSE` 会被拒绝，因为页面没有给出它的 SQLCODE；没有 `ANSI92ENTRY` 时的 `FETCH` 也一样。
  - 长于 `SQLGetData` 缓冲区的值分段读取，驱动程序给出长度 `SQL_NO_TOTAL` 时也一样；其他负的长度被拒绝（测试 `lengths_of_sqlgetdata_with_sql_no_total`）。除了二进制列和给 `COMP-1`、`COMP-2` 的浮点列（见下），列以文本（`SQL_C_CHAR`）返回：数字按其数字，日期、时间和时间戳作为日期时间，由 [日期和时间](#日期和时间) 放进 `PIC X`；时间戳带驱动程序给出的 1 到 9 位小数秒。它们与答案中的相同值一样放进宿主变量，包括指示变量和 NULL（测试 `nulls_and_timestamps_through_odbc_guid_e8bbd698_hrdbrhesql13`）。长于其 `PIC X` 宿主变量的日期、时间或时间戳被拒绝，对宿主变量过大的数字、在 `FETCH` 以外给没有指示变量的宿主变量的 NULL 也被拒绝（[游标的错误、NULL 和 EXECUTE IMMEDIATE](#游标的错误null-和-execute-immediate)）。给非数字宿主变量（如 `PIC X`）的数字被拒绝，无论来自列还是例程：页面中数字只对应数字宿主变量（uie1742952528511），没有页面说明数字会怎样写成字符（[查找记录](../../evidence/sql.md#openesql-numbers-into-characters)）；在 SQL 中用 CAST 可以得到字符。`NaN` 暂时被拒绝，答案中没有的形式的日期或时间也一样（测试 `cells_of_the_driver_hrdbrhesql13`）；psqlODBC 把 `infinity` 给成 9999-12-31 23:59:59。测试 `not_done_through_odbc_yet_hrdbrhsqlo0b`。
- 把数字放入 `PIC X` 时，程序停止，消息为 `not supported: the number 5 which the database gives for QTY-TEXT, which is no numeric host variable, …`，后面是该语句。请改用数字宿主变量，或让数据库按它自己的形式写成字符：

  ```

## SELECT INTO 宿主表

下面是带描述文件回答的 `SELECT INTO` 宿主表示例：

<!-- select-into-host-tables: cobol -->
```cobol
>>SOURCE FORMAT FREE
$SET SQL(GEN-SQLCA)
IDENTIFICATION DIVISION.
PROGRAM-ID. SELECTIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
77 SQLSTATE PIC X(5).
01 SQLCODE PIC S9(9) COMP-5.
01 NUMS.
   05 NUM PIC S9(4) COMP OCCURS 3.
PROCEDURE DIVISION.
    MOVE 0 TO NUM(1) NUM(2) NUM(3)
    EXEC SQL SELECT K INTO :NUM FROM T END-EXEC
    DISPLAY SQLCODE ' ' SQLSTATE ' ' '[' SQLWARN4 ']' ' ' SQLERRD(3)
            ' ' NUM(1) NUM(2) NUM(3)
    STOP RUN.
```
当 `T` 有 4 行时，它显示 `+0000000001 21000 [W] +0000000003 +0001+0002+0003`：
<!-- select-into-host-tables: more -->
```toml
[[sql]]
statement = "SELECT K INTO :NUM FROM T"
rows = [[1], [2], [3], [4]]
```
有 2 行时在默认级别被拒绝（`USQ086`）；带 `--unspecified USQ086=unguaranteed` 时显示 `+0000000000 00000 [ ] +0000000002 +0001+0002+0000`：
<!-- select-into-host-tables: fewer -->
```toml
[[sql]]
statement = "SELECT K INTO :NUM FROM T"
rows = [[1], [2]]
```
