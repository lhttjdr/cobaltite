# 数据库

[English](../../../using/input/databases.md) · 简体中文 · [日本語](../../../ja/using/input/databases.md)

本文是英文版 [`docs/using/input/databases.md`](../../../using/input/databases.md) 的翻译，以英文版为准。

属于 [描述程序的输入](README.md)。相关：[文档目录](../../README.md#文档目录)

## Pro\*COBOL 的数据库

`[database]` 指定 Pro\*COBOL（`--sql oracle`）的语句交给哪个 Oracle Database，以及由谁执行 PL/SQL 块：

```toml
[database]
kind = "oracle:23"                    # "oracle"，或带上服务器的主版本
connect = "//localhost:1521/FREEPDB1" # CONNECT 没有 USING 时连接到这里
plsql = "database"                    # "database"、"interpreter" 或 "mock"
```

- `kind` 为 `"oracle"`，或 `"oracle:"` 加主版本，如 `"oracle:23"`。Oracle AI Database 26ai 的发行号是 23.26，主版本为 23。
  - 带版本时，`CONNECT` 核对服务器的主版本，不符则拒绝，消息中给出两个版本。
- 写了 `connect` 时，语句由数据库执行。
  - 程序的 `CONNECT ... USING` 优先于 `connect`。
  - 旧名 `default` 报错，消息提示改用 `connect`。
- 没写 `connect` 时，文件中的答案（`[[sql]]`、`other-sql`）代替数据库，没有答案的语句被拒绝。
- `plsql` 指定由谁执行 PL/SQL 块：
  - `"database"`，有 `connect` 时的默认值：数据库。没有 `connect` 时拒绝。
  - `"interpreter"`：Cobaltite 自己的解释器，见 [PL/SQL 解释器](interpreters.md#plsql-解释器)。
  - `"mock"`，没有 `connect` 时的默认值：文件中的答案。
- 有 `connect` 时文件中不能有 `[[sql]]` 和 `other-sql`；`plsql = "mock"` 例外，此时它们回答 PL/SQL 块。
- `[database.session]` 在没有数据库时给解释器提供 USER、UID 和 SYS_CONTEXT('USERENV', ...) 的值；它需要 `plsql = "interpreter"`，与 `connect` 同时出现是错误，见 [PL/SQL 解释器](interpreters.md#plsql-解释器)。
- 测试：`a_description_with_a_database`（crates/cobaltite-description）、`a_database_for_pro_cobol`（crates/cobaltite-interp/tests/sql），以及在 Oracle Database Free 上运行的 `the_version_of_kind_is_that_of_the_server`。

Oracle 客户端可能需要的 ORACLE_HOME，也会使其中 `pcbcfg.cfg` 的选项对程序生效。如果结果与没有设置它的机器不同，或 `COMP-5= no` 被拒绝，见 [设置了 ORACLE_HOME 时](procobol-options.md#procobol-oracle-home)。

`CONNECT :USR IDENTIFIED BY :PWD [USING :DB]`，或以 `user/password` 形式的 `CONNECT :USR-PWD`，按程序所写连接。数据库得到每条语句的文本，其中宿主变量作为绑定变量：数值项作为 `NUMBER`，其他作为文本，指示符为负时为 NULL。它给出的结果与答案一样放入宿主变量、SQLCA 和 `SQLSTATE`；错误 `ORA-n` 为 `SQLCODE` `-n`，带其消息，`SQLSTATE` 按 Programmer's Guide 的表 8-4。

可以记录发送给数据库的内容：环境变量 `COBALTITE_DATABASE_LOG` 指定一个文件时，`run` 和编译后的程序对每次调用往其中写一行 JSON，如 `["execute","UPDATE T SET N = :1",[["5","Number"]]]`：文本、每个绑定变量的值（NULL 为 null），以及发送的类型：`Text`（VARCHAR2）、`Number`、`Date`、`Boolean` 或 `Raw`（RAW，为其字节的十六进制字符）；LOB 定位符为 `Blob`、`Clob`、`Nclob` 或 `Bfile`。通过 JDBC 的 Java 翻译用系统属性 `cobaltite.database.log` 写同样的行（[java.md](../../translation/java.md#通过-jdbc-的数据库)）。

日志记录的是数据库收到的字节。ASCII 文本写成 JSON 字符串；其他文本（语句、值、主机表的元素、CLOB 的片段）写成 `["bytes","<hex>"]`，即它在连接所用的 NLS_LANG 字符集（没有时为 UTF-8）中的字节，例如 JA16SJIS 的 X'8790' 写成 `["bytes","8790"]`（Pro*COBOL Programmer's Guide 12.2，4-33；Globalization Support Guide 19，GUID-372A5104）。NCLOB 的文本以 UTF-8 发送，写成 JSON 字符串。使用 `plsql = "interpreter"` 时，日志是解释器内部连接的日志，该连接以 UTF-8 建立，因此文本是 UTF-8 的字节。

- `OPEN` 执行查询并预取行：见[预取的行](#预取的行)。`SQLERRD(3)` 计到目前为止各 `FETCH` 取到的行数。
- 日期、时间、间隔、LOB、RAW 和 BOOLEAN 列进入字符宿主变量时，由数据库转换，与 Pro\*COBOL 对字符宿主变量所做的转换相同：
  - `DATE`、`TIMESTAMP`、`TIMESTAMP WITH TIME ZONE` 和间隔是会话格式的文本：`NLS_DATE_FORMAT`、`NLS_TIMESTAMP_FORMAT` 和 `NLS_TIMESTAMP_TZ_FORMAT`（Pro\*COBOL Programmer's Guide 10.2 的 4-36“Explicit Control Over DATE String Format”，23 的 4.12）。字符宿主变量写入 `DATE` 列时也由数据库用同一格式转换（10.2，4-36）。
  - `CLOB` 和 `NCLOB` 是其全部文本（SQL Language Reference 23，Table 2-9），像任何文本一样按宿主变量截断，指示变量得到其长度（G 4-19）；5000 个字符的 CLOB，Oracle Free 给出 5000。
  - `RAW` 和 `LONG RAW` 转换为十六进制字符，与 `RAWTOHEX` 相同（Pro\*COBOL Programmer's Guide 23，4.13.5）。
  - `BLOB` 不能转换为字符（Table 2-9）：数据库给出 ORA-00932。
  - Oracle 23 的 `BOOLEAN` 进入 `PIC 9` 为 1 或 0，进入 `PIC X` 为 `TRUE` 或 `FALSE`（23，5.4）。
  - 测试：apps/cobaltite-cli/tests/oracle/datetime.cbl。
- 每个连接是一个独立的会话，有自己的事务和 NLS 设置：默认连接，以及每个运行时上下文中每个 `AT` 名字的连接（G 3-3 至 3-6、12-7）。
  - `AT name CONNECT ...`、`CONNECT ... AT name USING ...` 和 `AT :host` 连接并使用该名字的连接（3-3 至 3-5、E-12；19c，E.9 CONNECT，GUID-8E024106）；`AT` 的宿主变量给出名字，不是绑定变量。只有 `CONNECT ... AT` 时不建立默认连接。
  - `AT a CONNECT ... AT b ...` 在 CONNECT 前面和内部都有 AT，程序运行前即被拒绝：AT 只能在其中一处（19c，E.9 CONNECT，GUID-8E024106；3-4）。
  - `OPEN`、`FETCH` 和 `CLOSE` 在其游标的 `DECLARE` 所在的连接上执行（3-5）。
  - `COMMIT`、`ROLLBACK` 和 `RELEASE` 结束自己连接的事务；`RELEASE` 只结束那个连接。
  - 在不存在或已结束的连接上执行的语句得到 ORA-01012 “not logged on”，与第一个 `CONNECT` 之前的语句相同。
  - `CONTEXT USE :c` 之后的语句使用该运行时上下文的连接，一个上下文的游标不是另一个上下文的游标（12-7）。
  - 测试：apps/cobaltite-cli/tests/oracle/at.cbl；apps/cobaltite-cli/tests/oracle.rs 和 crates/cobaltite-interp/tests/sql/cases.rs 中的 `connect_at_a_database_using_guid_8e024106`。
- 声明了 `SCROLL` 的游标是 OCI 的可滚动游标（Pro\*COBOL Programmer's Guide 23，5.6.1.3）。
  - `FETCH` 的 `FIRST`、`PRIOR`、`NEXT`、`LAST`、`CURRENT`、`ABSOLUTE n` 和 `RELATIVE n` 把游标移到某一行并取出该行。行号从 1 开始，`CURRENT` 就是 `RELATIVE 0`（OCI Programmer's Guide 19c 的“About Using Scrollable Cursors in OCI”、OCIStmtFetch2）。`BEFORE` 和 `AFTER` 是 Db2 的，被拒绝。
  - 没有取到行的 `FETCH` 为 NOT FOUND：+1403，MODE=ANSI、ANSI14 或 ANSI13 时为 +100。Oracle Database Free 对 `ABSOLUTE 0` 和 `ABSOLUTE -1` 也给出 NOT FOUND。
  - `SQLERRD(3)` 是 `OPEN` 以来该游标取到过的最大行号（同一运行库的 Pro\*C/C++ Programmer's Guide 19c，8.4.4）。
  - 越过行之后的 `FETCH` 之后游标的位置，用应答时和用数据库时一样被拒绝：没有手册说明。经 ODPI-C，Oracle Free 在越过 5 行的 `NEXT` 之后对 `CURRENT` 给出 NOT FOUND、对 `PRIOR` 给出第 4 行，但那是 ODPI-C 自己的计数（`dpiStmt_scroll`），不是 Oracle 的。查过而没有说明的：OCI Programmer's Guide 19c 的 `OCIStmtFetch2`；Pro\*C/C++ Programmer's Guide 19c 的 6.6.1.3、8.4.4；Pro\*COBOL Programmer's Guide 8.1.5 到 26 的 23，5.6.1.3。不依赖位置（`FIRST`、`LAST`、`ABSOLUTE`）的 `FETCH` 照常进行。
  - 测试：apps/cobaltite-cli/tests/oracle/scroll.cbl 和 oracle-refused/scroll-beyond.cbl。
- 没有处理任何行的语句：
  - `UPDATE` 和 `DELETE` 没有处理任何行时为 NOT FOUND：+1403，MODE=ANSI、ANSI14 或 ANSI13 时为 +100（G 8-7、8-15）。静态和动态 SQL 都一样。
  - `INSERT` 没有插入任何行时，MODE=ANSI、ANSI14 或 ANSI13 下为 +100（8-7），MODE=ORACLE 下正常结束。
  - `MERGE` 没有处理任何行时正常结束。手册里没有 `MERGE`。
- 带 `RETURNING` 或 `RETURN ... INTO` 的 `INSERT`、`UPDATE` 和 `DELETE` 把数据库返回的值放入 `INTO` 的宿主变量，与 `SELECT ... INTO` 取得其行相同（G 5-7、E-24、E-42、E-65）。
  - NULL 把指示变量设为 -1。
  - 没有行时宿主变量保持原值，`UPDATE` 和 `DELETE` 为 NOT FOUND。
  - 多于一行会被拒绝，用应答时和用数据库时都一样。此时不是表的宿主变量得到什么，由 Pro*COBOL 的运行库 SQLLIB 决定，而不是由服务器决定：服务器返回所有行，ODPI-C 全部取得而不报错。查过而没有说明的：
    - Programmer's Guide 8.1.5 到 26 的“DML Returning Clause”（10.2 的 5-7，23 的 5.3.3）；8.0.5 没有 RETURNING。
    - 附录 E 的 DELETE、INSERT 和 UPDATE（10.2 的 E-24、E-42、E-65）。
    - SQL Language Reference 23 的 returning_clause，多行时用绑定数组。
    - 同一运行库的 Pro*C/C++ Programmer's Guide：19c（6.4）和 23ai 的“The DML Returning Clause”，其中关于多行的话只针对 ANSI 动态 SQL；8.0、8.1.5、9.2 和 19c 的“Host Arrays”。
    - SELECT_ERROR、SQL-02112 和 ORA-01422（Pro*COBOL 和 Pro*C 的 Guide，Error Messages 8.0.5 到 21）：都只针对 `SELECT ... INTO`。
    - Programmer's Guide to the Oracle Precompilers 1.8 和 Pro*COBOL Supplement 1.8：没有 RETURNING。
    - OCI Programmer's Guide 9.2 和 19c 的“Array Interface for DML RETURNING Statements”：一行的缓冲区得到多行时返回 OCI_SUCCESS_WITH_INFO，DML 已完成。SQLLIB 是否传递它、宿主变量留下哪一行，没有任何一页说明。
- `CURRENT OF` 指游标最后取到的那一行（G 4-6、5-12）。
  - `CURRENT OF` 所指的游标如果没有 `FOR UPDATE`，就像 Pro*COBOL 那样加上（3-16）。它的查询把每一行的 ROWID 一起带回。
  - `FETCH` 到宿主表之后，它是这次 `FETCH` 返回的最后一行；带 `FOR n` 时，以及行数不足、结果为 NOT FOUND 的最后一批，也是如此：CURRENT OF 指 “to the latest row returned by a FETCH statement”（7-13）。它只是一行，不是整批：`UPDATE` 或 `DELETE` 本身使用宿主表会被拒绝（7-5）。要修改一批中的每一行，指南的做法是把 ROWID 取到宿主表（7-14）。测试：`current_of_after_a_fetch_of_host_tables_7_13`。
  - 事务结束之后从 `FOR UPDATE` 游标 `FETCH`，结果为 ORA-01002 “fetch out of sequence”（3-16），无论事务由什么结束：`COMMIT`、`ROLLBACK`、数据定义语句，或 PL/SQL 块、过程或另一个程序中的 `COMMIT`。这种游标的行从不[预取](#预取的行)。测试：`no_row_of_a_cursor_for_update_after_commit_or_rollback_3_16`、`a_cursor_for_update_is_answered_by_the_database_3_16`。
  - 在 Java 中，声明了 `SCROLL` 的 `FOR UPDATE` 游标，其行保存在 JDBC 驱动程序里。在 `COMMIT`、`ROLLBACK`、数据定义语句，或文本中含有这些语句的块之后 `FETCH`，结果同样是 ORA-01002。在其他 PL/SQL 块、`CALL` 或 `ROLLBACK TO` 之后，只有数据库知道事务是否已结束：`FETCH` 驱动程序尚未取得的行，结果是 ORA-01002；`FETCH` 它已有的行，会以 “not supported in Java” 停止。请在这类语句之后重新打开游标，或声明时不用 `SCROLL`。测试：`a_scrollable_cursor_for_update_after_a_procedure_in_java_3_16`。
  - 动态 SQL 中不允许使用 `CURRENT OF`（5-13）：数据库以 ORA-03001 拒绝该语句。
  - 对未打开的游标或没有当前行的游标使用 `CURRENT OF`，结果是 SQL-02118 “Invalid row for a WHERE CURRENT OF operation”，SQLSTATE 24000，不修改任何行。还没有 `FETCH`、或上一次 `FETCH` 没有取到行时，游标没有当前行。手册只说这“results in an error and processes no rows”（5-12）；错误码出自 Database Error Messages，SQLSTATE 出自 Table 8-4。
  - `CONTEXT USE` 的每个运行时上下文都有自己的游标（12-6、12-7），因此也有自己的当前行，游标同名时也一样（`PST327` 到 `PST329`）。**受影响的程序：** 以前的版本中，`CURRENT OF` 取的是任一上下文最后一次 `FETCH` 得到的行，可能修改了那一行。程序不需要改动；请检查这类程序修改过的数据。
  - 对多表游标（连接、表的列表、`UNION`）使用 `CURRENT OF` 是不允许的，用应答时和用数据库时都一样：“You cannot use the CURRENT OF clause with a cursor declared with a join”（5-12）。测试：apps/cobaltite-cli/tests/oracle-refused。
- `SELECT ... INTO` 比它能接收的多取一行：没有行为"未找到"，两行为 `-2112` 和 `21000`（表 8-4 的 SQL-02112），`SELECT_ERROR=NO` 时取第一行。
- PL/SQL 块（`EXECUTE BEGIN ... END; END-EXEC`）和 `CALL` 交回它们赋给宿主变量的值；块中一个宿主变量无论出现在哪里都是同一个绑定变量。`CALL` 就是 SQL 的 CALL，原样交给数据库（G E-9），所以不存在的名字得到 ORA-06576；带 `INTO` 时，函数返回的值像查询的一行那样放进它的宿主变量，NULL 也一样（6-16）。动态 SQL 中的 `CALL` 也这样做：[预编译的 CALL](#procobol-prepared-call)。
- `COMMIT`、`ROLLBACK` 和 `RELEASE` 结束事务和连接。`COMMIT COMMENT 'text'`（也可以带 `RELEASE`）、`ROLLBACK TO SAVEPOINT`，以及结束一个存疑分布式事务、不影响当前事务的 `COMMIT` 和 `ROLLBACK FORCE`（G E-11、E-56），原样交给数据库。SQL Language Reference 23（COMMIT 的 FORCE Clause）有 `FORCE 'text', integer`，但 Oracle Database Free 23 对它给出 ORA-00922。方法 1 到 3 的动态 SQL 也执行；数据库在 [`PREPARE`](#prepare) 时解析文本。

- `FETCH` 到 `EXEC SQL VAR` 的宿主变量：得到的值与回答时一样，经过外部数据类型（G 4-34 到 4-38）。游标查询中的宿主变量也是如此。
- 语句发送的 `VAR` 宿主变量是其文本或数值。
  - `NUMBER` 和 `VARNUM` 发送其字节所表示的数（4-7、4-8，4-38 的 Table 4-13）。
  - `RAW`、`LONG RAW`、`VARRAW` 和 `LONG VARRAW` 把其字节作为 RAW 发送，Oracle 不经转换地接收（Pro\*COBOL Programmer's Guide 10.2，第 4-31 页表 4-9；23，4.1.2.15、4.1.2.22）：对它的 `DUMP` 给出类型 23（varmf.cbl）。SELECT INTO 或 FETCH 放入它们的 RAW 或 LONG RAW 列以字节取得（[sql.md](sql.md#procobol-的-exec-sql-var-与-arraylen)）。
  - `ROWID` 发送语句放进去的 ROWID 文本，不带填充的空格。手册对其字节什么都没说（“you can assume nothing about its contents”，4-7），而数据库以文本给出 ROWID（4-14 的 Table 4-7，注 6）。Oracle Free 在 `WHERE ROWID =` 中接受了它。
  - 描述的应答把 `RAW`、`LONG RAW`、`VARRAW` 或 `LONG VARRAW` 作为字节比较。构成 UTF-8 文本的字节与 `with` 中的该文本相符；任何字节都与 `{ hex = "..." }` 相符，如 X'0102ABFF'，或以 Shift_JIS 读入的源码中 日 的字节（`{ hex = "93FA" }`）。它们不读成 U+FFFD（否则其他字节也会是它），不比较它们的语句照常执行（varsend.cbl）。`ROWID` 是其 ASCII 文本，其他字节被拒绝并指出字节（测试 `raw_bytes_compared_as_bytes_and_rowid_as_ascii_g_4_6`，Java 翻译也运行它）。
  - `DATE` 由其 7 个字节（4-4）作为数据库的 DATE 发送；`BOOLEAN` 作为 BOOLEAN 发送，"TRUE"、"true" 和非 0 整数为 TRUE，"FALSE"、"false" 和 0 为 FALSE（Programmer's Guide 23，4.1.2.24）。PL/SQL 块也以同样的类型还回它们。Oracle Free 在 `INSERT` 和 `WHERE` 中接受了它们，并还回了加 1 后的 DATE 和 BOOLEAN 的 `NOT`；之后 BOOLEAN 的 `PIC X(5)` 中为 `FALSE`。
  - 拒绝：PL/SQL 块中的 raw 类，因为块会还回字符；以及块中 `DATE` 或 `BOOLEAN` 的宿主表，因为它会被绑定到字符的 PL/SQL 表。
  - 测试：tests/oracle/varsend、varrowid 和 vardate（也用 PL/SQL 解释器）；crates/cobaltite-interp/tests/sql/cases.rs 的 `var_rowid_of_pro_cobol`。
- `FETCH` 到宿主表时，取得的行数等于表的元素数，或 `ARRAYLEN` 所说的数；最后一批行数较少，以 NOT FOUND 结束，`SQLERRD(3)` 计入至今的全部行（G 7-4 到 7-7）。测试：tests/oracle/fetchvar。
  - 某一行出错时，`SELECT INTO` 和游标变量也一样，它之前的行留在表中，`SQLERRD(3)` 计入这些行（7-6、8-6）。测试：tests/oracle/sqlrows。
- 某一行的错误在取得该行的语句处出现：[预取的行](#预取的行)。
- 带宿主表的 `INSERT`、`UPDATE`、`DELETE` 和 `MERGE`（动态 SQL 中 `USING` 的宿主表也一样）对全部元素或 `FOR :n` 所说的元素只执行一次（G 7-9 到 7-12）。`VALUES` 中的集团项按其数据项发送（[集团项和 FOR](sql.md#procobol-groups-and-for)）。
  - `SQLERRD(3)` 是全部元素一共处理的行数。错误在其所在的行停下，此时 `SQLERRD(3)` 是它之前的行数（7-6）：第二行主键重复时，Oracle Free 给出 1。
  - 对任何元素都没有找到行的 `UPDATE` 和 `DELETE` 为 NOT FOUND，与没有宿主表时相同（8-7、8-15）。
  - 宿主表不能与 `CURRENT OF` 一起使用（7-5、7-11），`FOR` 也不能，即使宿主变量不是表：当前行只有一行（7-13）。程序在执行之前就被拒绝（`PST321` 到 `PST324`）；请去掉 `FOR`。字面量中的 `WHERE CURRENT OF` 不算 `CURRENT OF`（`PST325`）：以前的版本会拒绝带有宿主表的这种语句。
- `SELECT INTO` 宿主表时，取得的行数等于最小的表的元素数（7-5、7-7）。
  - 没有行为 NOT FOUND，与没有宿主表时相同。多于这个数时为 SQL-02112，`SELECT_ERROR=NO` 时取前面的行（7-5、14-40）。
  - 行数比表的元素少但不为零时，用数据库会被拒绝，因为没有手册说明 Pro\*COBOL 此时给出什么；应答必须给出 `sqlcode`。`FETCH` 此时为 NOT FOUND（7-6）。查过而没有说明的：Pro\*COBOL Programmer's Guide 8.1.5 到 26 的“Selecting into Tables”（10.2，7-5）；Pro\*C/C++ Programmer's Guide 19c，8.4；OCI Programmer's Guide 19c 的 `OCIStmtExecute`。
  - SQL-02112 之后 `SQLERRD(3)` 的值未知，程序读它时运行结束并说明原因，用应答和用数据库都一样。手册说出错后它“undefined”，只有“during a table operation”的错误例外：那时它是出错那一行之前处理的行数；但手册没说 SQL-02112 是否属于这种错误，也没说在哪一行。查过：Pro\*COBOL Programmer's Guide 8.0.5、10.2 和 23（7-5 到 7-7、8-9、SELECT_ERROR 14-27）、Programmer's Guide to the Oracle Precompilers 1.8（第 8、9 章），Error Messages 8.0.5 和 19 的 SQL-02112（ORA-02112）。测试：`more_precompiler_options`。没有表时，它与其他错误之后一样保持前一条语句的值。
- 测试：tests/oracle/tables 和 oracle-refused/select-fewer。
- PL/SQL 块中的宿主表绑定到块所调用过程的 PL/SQL 表（`INDEX BY BINARY_INTEGER`），可以是 IN、IN OUT 或 OUT，块只执行一次（6-10 到 6-12）。
  - 传入全部元素，或 `ARRAYLEN` 所说的个数（6-12）。
  - 块执行后，宿主表得到 PL/SQL 表中现有的那么多元素，之后的元素保持原值。Oracle Free 对 Sample Program 9（6-18 到 6-21）就是这样：最后一批 1 行留下了前一批的 2 行。
  - 数值宿主表是 NUMBER 的表。`PIC X` 的宿主表是 CHARF，“can only be mapped to PL/SQL tables of type CHAR”，`PICX=VARCHAR2` 时是 VARCHAR2（6-11，Table 6-1）。默认设置下对 VARCHAR2 的表，Oracle Free 给出 ORA-06550 和 PLS-00418 “array bind type must match PL/SQL table row type”。
  - 动态 SQL 在有 `ARRAYLEN ... EXECUTE` 时这样绑定（6-13）。
  - 没有它时块“will be executed multiple times”，每个元素执行一次（6-13）。
    - 执行次数为最小的表的元素数，或 `ARRAYLEN` 所指定的数；每次取各自的元素。
    - 每次返回的值放入该次的元素。
    - 出错时在那一次停止。之前各次的元素保留它们返回的值，因为“processing stops at the row that caused the error”（7-6）。Oracle Free 在第二次给出 ORA-00001，第一次的行已插入。
    - 与表并列的标量属于 `USQ134`（[PREPARE](#prepare)）。
    - 与其他块一样，不设置 `SQLERRD(3)`。
    - 测试：tests/oracle/dynblock，即 6-13 的示例。
  - 测试：tests/oracle/calldemo（按 Sample Program 9 的说明用 `PICX=VARCHAR2`）和 calldemo-charf。
- 游标变量（`SQL-CURSOR`）用数据库时与用应答时一样工作：PL/SQL 块或它所调用的过程打开它，`FETCH` 和 `CLOSE` 使用它（6-23 到 6-25）。
  - 块把它作为 REF CURSOR 绑定。块执行后它是数据库的一个游标，每次 `FETCH` 从中取自己的行，与程序的游标一样。
  - `FETCH` 取一行，或者对宿主表取表的元素数那么多行。最后一行之后为 NOT FOUND，`SQLERRD(3)` 计入至今的全部行（6-24、7-6）。`FREE` 也关闭它。
  - 拒绝：传给块的游标变量仍然打开时，因为它也会作为 IN 传入，这一点尚未实现。先关闭它，就像 Sample Program 11 那样。
  - 与没有数据库时一样拒绝：动态 SQL 中的游标变量（6-27）。
  - 测试：tests/oracle/curvar（Sample Program 11 及其 `OPEN_CUR`，然后是块中的 `OPEN :cv FOR`）和 oracle-refused/curvar-open。
- 通用 ROWID（`SQL-ROWID`）就是数据库为 ROWID 给出的文本。`SELECT ROWID INTO` 和 PL/SQL 块设置它，`WHERE ROWID = :rid` 把它送回，由数据库转换（4-25、4-26）。
  - 堆表的物理 ROWID 和索引组织表的逻辑 ROWID 都可以。
  - 它与任何文本一样绑定，最多 32767 字节，PL/SQL 把它当作 `VARCHAR2`；ROWID “requires from 18 to 4000 bytes”（4-14 的 Table 4-7，注 6）。超过 32767 字节的绑定在块的 SQL 中是 `CLOB`，Oracle Free 23 对把 ROWID 放进它给出 ORA-00932。
  - 测试：tests/oracle/rowid（静态 SQL、块，以及 `USING` 中带 ROWID 的动态 SQL 块）。
- ANSI 动态 SQL 的描述符和方法 4 的 SQLDA 用数据库时与用应答时一样工作。
  - `DESCRIBE INPUT` 和 `DESCRIBE BIND VARIABLES` 与没有数据库时一样，从语句文本取名字。
  - `DESCRIBE BIND VARIABLES` 设置到 `SQLDNUM` 为止的表：在找到的变量之后，数据类型代码和名称长度为 0（11-11，11-23 的 Figure 11-5）。
  - `DESCRIBE OUTPUT` 和 `DESCRIBE SELECT LIST` 请数据库描述查询而不执行它（OCI 的 describe only）。
  - `USING DESCRIPTOR` 按各项或缓冲区的外部数据类型发送其值（11-12 的 Table 11-2）：NUMBER、INTEGER、FLOAT、VARNUM、DECIMAL 和 DISPLAY 作为 NUMBER；字符类型以及 ROWID（11）作为文本（VARCHAR2），ROWID 的文本由数据库转换成 ROWID（4-6、4-7、4-25）；DATE（12）作为 DATE，取自它的 7 个字节（4-4 的 Table 4-3）；RAW（23）、LONG RAW（24）、VARRAW（15）和 LONG VARRAW（95）作为 RAW，即这些字节本身（VARRAW 和 LONG VARRAW 含长度字段）。主机变量是相应外部数据类型的变量：由 `EXEC SQL VAR` 指定，或是 11-12 的 Table 11-2 中对应的 COBOL 数据类型（PIC X(n)，字节按该类型的格式，4-4、4-6 至 4-8；ROWID 为其文本，4-25、4-26）。`TYPE_CODE=ANSI` 时，这些类型也由 Oracle 代码的负数给出（10-3）。
  - `FETCH ... INTO DESCRIPTOR` 和 `FETCH ... USING DESCRIPTOR` 取行，最后一行之后为 NOT FOUND（11-27）。
  - 测试：tests/oracle/ansidyn（Sample Program 12，10-21 至 10-25）、method4（Sample Program 10，加上用 `INTEGER` 绑定的 `UPDATE`）和 descvals（ROWID、DATE、RAW、VARRAW 和 LONG RAW 的值，含 NULL）。
- 带描述符或 SQLDA 的 `FOR n`，即 Oracle 的批量操作（10-7；“Using Host Tables with Method 4”，11-29 至 11-33），每个项取 n 个值，每行一个：
  - 预编译的 `INSERT`、`UPDATE`、`DELETE` 或 `MERGE` 的 `FOR n EXECUTE` 是一次执行 n 行绑定，与宿主表相同（7-9 至 7-12）。`SQLERRD(3)` 为处理的行数。
  - `FOR n FETCH ... INTO DESCRIPTOR` 和 `FOR n FETCH ... USING DESCRIPTOR` 取 n 行。行数不足的最后一批为“no data found”，`SQLERRD(3)` 为至此的行数，与宿主表相同（7-7、8-6）。
  - 指示变量为 -1 时发送 NULL，取到 NULL 时把指示变量设为 -1。
  - 测试：tests/oracle/ansifor 和 method4for（照程序 DYN4INS，11-29 至 11-31），用数据库、用应答，以及在 Java 中。
- `DESCRIBE` 为每列给出的内容，来自数据库：
  - TYPE：11-11 的 Table 11-1 的代码，10.2 至 26 版指南相同：`VARCHAR2` 1、`NUMBER` 2、`DATE` 12、`RAW` 23、`CHAR` 96。
  - LENGTH 和 OCTET_LENGTH：`VARCHAR2`、`CHAR`、`RAW` 为以字节计的最大长度（11-6、10-12）。`NUMBER` 为 22，即 OCI 描述它的长度（OCI Developer's Guide 19c，Table 8-13，`OCI_ATTR_DATA_SIZE`）。`DATE` 为 7，“fixed at 7 bytes”（4-2 的 Table 4-1）。
  - `NUMBER` 的 PRECISION 和 SCALE 照数据库所给：没有精度的，Oracle Free 给出 0 和 -127。`SELDVLN` 的低两个字节放它们（11-7），INTERNAL_LENGTH 与它的值相同（10-13）。
  - NULLABLE 和 `SELDVTYP` 的 NULL 位（11-15）照数据库所给；NATIONAL_CHARACTER 对 `VARCHAR2` 和 `CHAR` 为 1，其他为 0（10-13）。
  - ANSI 描述符的 `NCHAR` 和 `NVARCHAR2`：TYPE 为 96 和 1，LENGTH 按字符计，OCTET_LENGTH 和 INTERNAL_LENGTH 按字节计，NATIONAL_CHARACTER 为 2（10-12 的 Table 10-4、10-13、Table 10-5）。对 AL16UTF16 的 NCHAR(5) 和 NVARCHAR2(10)，Oracle Free 给出 10 和 20 字节。测试：tests/oracle/ansinat。
  - CHARACTER_SET_NAME 不设置，因为没有指南说明它是哪个名字（10-13）；对它的 GET 会被拒绝。
- 用数据库时拒绝的，各自写明查过的页：
  - `LONG`、`ROWID`、`LONG RAW` 的 `DESCRIBE`：没有指南说明其长度（10-12、11-6、11-7、4-2 的 Table 4-1），OCI 也没有（Table 8-13）。
  - `FLOAT`：SQLPRC 和 SQLPR2 给出的精度不同（11-14，Table 11-4）。
  - 放入 Method 4 的 SQLDA（`DESCRIBE SELECT LIST`）的 `NCHAR` 和 `NVARCHAR2`：NCHAR 列是 ANSI 动态 SQL 的 Oracle 扩展（10.4），而对 Method 4，指南只说明 `CHAR` 的 `SELDVLN` 按字节计（11-8）。查过：Pro\*COBOL Programmer's Guide 10.2、23、26 第 11 章。测试：tests/oracle-refused/describe-nchar-method4。
  - 不在 Table 11-1 中的类型，如 `TIMESTAMP`、`CLOB`、`BINARY_FLOAT`。
  - `TYPE_CODE=ANSI` 时的 `DESCRIBE OUTPUT`：代码“when ANSI type exists”时为 ANSI 的（10-9 的 Table 10-3），但没有指南说明 `NUMBER`、`CHAR`、`DATE` 列得到哪一个。查过：Pro\*COBOL Programmer's Guide 10.2 至 26（10-3、10-9、10-12）；Pro\*C/C++ Programmer's Guide 19c（14.2、14.4、14.5.3）。
  - n 大于 1 时带描述符或 SQLDA 的 `FOR n OPEN`：查询的每个绑定变量会得到 n 个值，而查询怎样用它们，没有指南说明。`SELECT` 中不允许 `FOR`，因为“its meaning is unclear”（7-13），对 `OPEN` 指南只说明大小（10-7）。查过：Pro\*COBOL Programmer's Guide 10.2（7-12、7-13、10-7、11-29 至 11-33）。可滚动游标的 `FETCH` 中的 `FOR` 也拒绝。
  - 带描述符或 SQLDA 的 PL/SQL 块。
  - 测试：tests/oracle-refused/describe-rowid、typecode-ansi 和 descriptor-for-open。
- 编译后的程序把 `SET DESCRIPTOR` 给出的项（`DATA`、`INDICATOR`、`RETURNED_LENGTH`）按其地址保留，供之后的语句使用（10-4、10-5）。测试：tests/compile/sql-ansi-descriptors-ibm。

尚未支持、以原因拒绝的：上述以外语句中的宿主表，以及不是由 `SELECT INTO` 或 `FETCH` 取得的 LOB 定位符（见下）。

有数据库时，LOB 定位符指向数据库的 LOB（G 10.2，13-5 至 13-19）。测试：tests/oracle/lob，用数据库和 lob.toml 的应答各运行一次。

- 由 `SELECT INTO` 和 `FETCH` 取得；多于一行时为 SQL-02112，任何定位符都不取得 LOB（Table 8-4）：没有宿主表时取进单个定位符；取进定位符的宿主表时，每个元素取得一行的 LOB（7-5、7-6、13-6；tests/oracle/lobtab）。程序的 `FETCH` 取进定位符的列，打开游标时就按定位符取得。
- 语句发送的定位符宿主表，每个元素是一个定位符，与 `INSERT` 和 `UPDATE` 的宿主表相同（7-10；tests/oracle/lobtab）。它的元素是 `ALLOCATE :table` 按 `FOR` 所述或全部给出的句柄（13-6）。
- `ALLOCATE` 给出的 BLOB、CLOB 或 NCLOB 在数据库上为空，不属于任何表（13-5），与应答模式给出的空 LOB 相同；`FREE` 将其丢弃。
- 语句发送定位符时，发送它持有的数据库 LOB；没有 LOB 时发送该定位符类型的 NULL（13-5、13-8）。`RETURNING ... INTO` 定位符取得该行的 LOB（5-7、13-5）。
- LOB 的语句在数据库上执行：`DESCRIBE`、`READ`、`WRITE`、`WRITE APPEND`、`TRIM`、`ERASE`、`APPEND`、`COPY`、`ASSIGN`、`OPEN`、`CLOSE`、`CREATE TEMPORARY` 和 `FREE TEMPORARY`。它们经由 PL/SQL 块中的 DBMS_LOB 执行，因为该 crate 以 UTF-16 单位计算 CLOB 中的位置；`ASSIGN` 是 PL/SQL 的赋值，会复制临时 LOB（13-9）。
- 数据库的错误就是 SQLCODE；应答模式则拒绝（代码见下）。
- 以原因拒绝的：
  - PL/SQL 块中定位符的宿主表，因为 Pro*COBOL Programmer's Guide 10.2 的 Table 6-1（6-11）没有 LOB 的 PL/SQL 表；以及由 PL/SQL 解释器执行时把定位符作为块绑定变量的情况，因为该 LOB 是输入描述或数据库中 Pro\*COBOL 定位符的 LOB，不是解释器持有的 LOB（Pro\*COBOL 在块中绑定 SQL-CLOB 定位符：在 Oracle Database Free 23.26.4 上实测，`DBMS_LOB.SUBSTR(:L, 10, 1)` 读到其文本，SQLCODE 0；13-5 至 13-8）；
  - LOB Buffering Subsystem（`ENABLE BUFFERING`、`DISABLE BUFFERING`、`FLUSH BUFFER`；13-7），因为 ODPI-C 没有缓冲。
- `FILE SET` 由 tests/oracle/lobfile 测试：其中的 BFILE 定位符的 DIRECTORY 不是数据库的对象，文件也不在机器上；测试检查 `FILE SET` 与 `DESCRIBE` 给出的结果，以及语句发送、查询取得和 `RETURNING ... INTO` 给出的 BFILE。
- `LOAD FROM FILE` 和 `FILE CLOSE ALL` 由 tests/oracle/lobload 测试：BFILE 是目录对象 `CBL_LOB_DIR` 中的 `image.gif`，该目录对象和内容为 `HELLO` 的文件由 `tools/oracle-db.sh` 在容器中建立。测试把它装入 BLOB，也装入 CLOB：数据库把文件的字节当作 AL16UTF16（见下）。

Oracle Database Free 23 通过 `oracle` crate（OCI）的实测结果：

- 在末尾之后写入时，CLOB 用空格、BLOB 用零字节填补空隙，与应答相同（13-10、13-12）。
- 手册只说是错误、没给代码的情况：TRIM 超过长度为 ORA-22926，第二次 OPEN 为 ORA-22293，CLOSE 未打开的 LOB 为 ORA-22289，在末尾之后 READ 为 ORA-01403。有数据库时这些就是 SQLCODE；应答模式则拒绝。经由 DBMS_LOB 时，偏移 0 为 ORA-21560；Cobaltite 与应答模式一样拒绝偏移 0。测试：tests/oracle/loberr，它没有 toml，所以没有数据库时被拒绝。
- 以数量 0 执行 LOAD FROM FILE 和 COPY 给出 ORA-21560（无论 BFILE 是否打开、其文件是否存在，目标 LOB 以 READ ONLY 打开或所在行未加锁时也是如此），在没有打开过 BFILE 的会话中 FILE CLOSE ALL 给出 ORA-22289，与 DBMS_LOB 的记载一致；应答给出相同结果（[LOB](sql.md#procobol-的-lob)）。测试：`lob_points_measured_usq006_usq007_usq008`。
- 不带 `FOR UPDATE` 的 `SELECT` 取得的定位符之所以能写入，是因为同一事务中先前的 `SELECT ... FOR UPDATE` 已经锁定了它所在的行：数据库在写入 LOB 时检查行锁，不论是哪个语句加的锁，没有语句加锁时给出 ORA-22920（13-5；实测）。应答只知道取得定位符的那个语句，所以拒绝这种写入。测试：tests/oracle/loberr、`lob_points_measured_usq060_usq061`。
- 表中 CLOB 的块大小为 8060。测试：tests/oracle/loberr。
- 临时 LOB 可以绑定到 `INSERT ... VALUES`，插入的是它的值。测试：tests/oracle/loberr。
- `ALLOCATE` 给出的空 NCLOB 用 `CAST(EMPTY_CLOB() AS NCLOB)`：`TO_NCLOB(EMPTY_CLOB())` 是临时 LOB，`ISTEMPORARY` 会按临时 LOB 报告。测试：tests/oracle/lob。
- `LOAD FROM FILE` 装入 CLOB 时把文件的字节当作 AL16UTF16，即大端的字节对：`AB` 得到 U+4142，`ABCD` 得到 U+4142 U+4344，`HELLO` 得到 U+4845 U+4C4C，多出的一个字节被丢弃。手册说不做字符集转换（13-14）。测试：tests/oracle/lobload。

程序员指南 12.1（日文版，`reference/` 中的 HTML）的示例程序，由 `apps/cobaltite-cli/tests/oracle.rs` 的测试 `samples_of_the_guide` 用 `run` 对 Oracle Database Free 运行，`tools/oracle-test.sh` 会运行这个测试。测试从指南中取出程序、DEPT 和 EMP 表及其行（"DEPT表およびEMP表のサンプル"），以及 CALLDEMO.SQL 和 SAMPLE11.SQL 的包。每个程序运行前，它都为用户 SCOTT 重新建立这些对象；示例程序以 SCOTT/TIGER 登录，这个用户由 `tools/oracle-db.sh` 建立。然后输入 `<name>.in`，把每个程序显示的内容与 `tests/oracle-samples/<name>.out` 比较。没有指南时，测试失败，并说明在哪里找过。

- 运行，结果与 Oracle 对指南中的行所做的相同：1、2、3、6、7、8、9、10、11 和 14。示例程序 2 在 TURNER 处以 ORA-01405 停止：指南中 TURNER 的 COMM 为 NULL，而程序取它时没有指示变量。
- 10 和 12 还用输入的 INSERT、UPDATE、DELETE 和 CREATE TABLE 运行，也编译运行和在 Java 中运行：`OPEN` [会执行它们](#对非查询语句执行-open)。
- 运行到被拒绝的地方为止：
  - 4，到显示图像为止。没有指示变量、又比宿主变量长的 LONG RAW，指南 4-20 说是错误，5-5 说不是。
  - 输入查询的 12，在 `GET DESCRIPTOR` 取 PRECISION 时被拒绝，因为没有 `SET DESCRIPTOR` 设过它。
- 对正文的一处修正：指南把 1 和 4 开头的注释行排在没有六列序号区的位置，`*` 落在第 1 列；测试把它们放到第 7 列，与其他示例相同。
- 拒绝：ORACON，以及第 12 章的 ORATHRD2、THREAD-1 和 THREAD-2，因为它们需要 Micro Focus 线程的 `START`，而它被拒绝。它们使用的运行时上下文已经完成（单元 9；[句柄与运行时上下文](sql.md#procobol-的句柄与运行时上下文)）。
- 不运行：示例程序 5，Oracle Forms 用户出口（8.0.5 版指南 13-9，8.1.5 版 12-9；之后的指南没有示例程序 5）；示例程序 13，指南只写了 "See SAMPLE13.PCO in the demo directory"（12.2 版 2.4.1.2 "Nested Program Example"，2-20），没有正文。

### PREPARE

`PREPARE` 让数据库解析文本，所以文本中的错误在 `PREPARE` 时就报告，早于 `EXECUTE` 或 `OPEN`（Pro\*COBOL Programmer's Guide 10.2，9-4、9-14、E-55）。

| 文本 | `PREPARE` | `EXECUTE`、`OPEN`、`DESCRIBE` |
| --- | --- | --- |
| 查询、INSERT、UPDATE、DELETE、MERGE | 报告其错误，例如 -900、-904、-942，错误位置在 SQLERRD(5) 中 | 执行、打开或描述它 |
| PL/SQL 块或 `CALL` | 报告其错误，例如 -6550。有占位符时只报告语法错误，因为没有值时数据库无法判断其他错误 | 此时报告名称的错误 |
| 没有占位符的数据定义语句，例如 CREATE、DROP、GRANT、TRUNCATE | 执行并提交，或者报告其错误（Precompilers 1.8，第 10 章；Pro\*COBOL 8.0.3，第 11 章） | 第一个 `EXECUTE` 或 `OPEN` 返回 0，不做任何事；第二个，以及 MODE=ANSI 时 `COMMIT` 或 `ROLLBACK` 之后的第一个，被拒绝（`USQ122`，见[未写明的行为](../../unspecified-behaviour.md)） |
| ALTER SESSION、ALTER SYSTEM、COMMIT、ROLLBACK 等 | 只解析 | 执行 |
| 任何文本，没有连接时 | -1012 | -1012 |
| 出错的 `PREPARE` 之后 | | -1003，"no statement parsed"，SQLSTATE 24000（Database Error Messages 19，72-14）；同名语句以前 `PREPARE` 成功过也一样 |

- `plsql = "mock"` 或 `"interpreter"` 时，PL/SQL 块以及 PROCEDURE、FUNCTION、PACKAGE 的 CREATE 和 DROP 在 `PREPARE` 时不解析，`"interpreter"` 时 `CALL` 也不解析：它们的错误在 `EXECUTE` 时报告。没有连接时它们同样得到 -1012。
- 游标在一个连接上打开时，在另一个连接上对它的语句执行 `PREPARE`，或者在另一个连接上 `OPEN` 这个游标，得到 SQL-02122，SQLSTATE 82117（Database Error Messages 19，154-3）。MODE=ANSI、ANSI14 和 ANSI13 时拒绝这样的 `OPEN`，因为 SQL-02117 也适用。
- 在与 `PREPARE` 不同的连接上对数据定义语句执行 `EXECUTE` 或 `OPEN` 会被拒绝：它在那里没有被执行过（3-6）。请在那个连接上准备它。
- 在与 `PREPARE` 不同的连接上对其他任何语句执行 `EXECUTE`、`OPEN` 或 `DESCRIBE`，属于 `USQ126`，默认拒绝。连接由 `AT` 指定，而它的宿主变量此时可能已有另一个值；只含空格的宿主变量表示默认连接（E-56）。那里没有连接时得到 -1012。
- MODE=ANSI 或 ISO 时，语句 `PREPARE` 之后，它的连接上只要有事务结束，对不是查询的语句执行 `EXECUTE`、`OPEN` 或 `DESCRIBE` 就属于 `USQ127`，默认拒绝：指南只对其他模式说明不需要重新 `PREPARE`（9-10）。查询不属于此点（C-6），8.1 之前的 Pro\*COBOL 的所有语句也不属于（8.0.5，11-14）。
  - 结束事务的有：`COMMIT`、`ROLLBACK`、数据定义语句（E-57）、`REQUEST END`、以 ORA-02091 结束的 `COMMIT`，以及文本中含有 `COMMIT` 或 `ROLLBACK` 的 PL/SQL 块；块中 `EXECUTE IMMEDIATE` 之后的字面量含有它们或数据定义语句时也算。是否执行到那里不影响。带有 `PRAGMA AUTONOMOUS_TRANSACTION` 的块，或者块中声明的带有它的子程序，只结束自己的事务，程序的事务继续进行（PL/SQL Language Reference 19，第 6 章）。
  - 看不到的有：存储过程中的 `COMMIT`，以及块中放在变量里的文本。这时语句照常执行，没有警告。
  - 执行 `COMMIT` 的程序或执行 `EXECUTE` 的程序有一个是 MODE=ANSI 就算，因为没有页面说明以哪一个为准。
- RELEASE_CURSOR=YES 时，语句在 `PREPARE` 之后执行过一次，再对它执行 `EXECUTE`、`OPEN` 或 `DESCRIBE` 就属于 `USQ129`，默认拒绝：从 8.1.6 起 "the statement has to be prepared again before each execution"（9-4）。8.1.5 及之前的 Pro\*COBOL 照常执行（8.1.5，9-6）。
  - 以 `EXECUTE` 时或游标 `OPEN` 时有效的选项为准，内联给出的也算（14-6、14-7、14-26）。游标在 `CLOSE` 时释放它的语句；不 `CLOSE` 而再次 `OPEN` 已打开的游标照常执行（C-6、C-8）。
  - 事务结束时如果关闭了游标，也算作 `CLOSE`：MODE=ANSI 或 CLOSE_ON_COMMIT=YES 时如此；带 `FOR UPDATE` 或用于 `CURRENT OF` 的游标在任何模式下都如此（3-11、3-12）。因此，循环中 `COMMIT` 之后的 `OPEN` 也属于这一点。
  - 以错误结束的 `EXECUTE` 或 `OPEN` 也算执行过，例如 ORA-00054 之后：再次尝试之前请重新 `PREPARE`。
  - 同时给出 HOLD_CURSOR=YES 也没有区别（Table C-1）。
  - 静态语句、自带查询的游标和 `EXECUTE IMMEDIATE` 与不使用该选项时相同。
- 对查询执行 `EXECUTE` 或 `EXECUTE IMMEDIATE` 属于 `USQ133`，默认在执行任何内容之前拒绝：指南说语句 "must not be a query"（9-3、9-6、9-10），没有页面说明这样做得到什么。请为预备语句声明游标，然后 `OPEN` 和 `FETCH`（9-14）。给出 `--unspecified USQ133=unguaranteed` 时执行查询，SQLCODE 为 0，丢弃它的行；带有 `FOR` 或宿主表时仍然拒绝。`PREPARE` 的错误（-1003）和不存在的连接（-1012）先报告。
- `EXECUTE ... USING` 中宿主表与单个数据项并列属于 `USQ134`，默认在运行之前拒绝：它们 "must be either all scalars or all arrays"（E-30），没有页面说明两者并列时 `EXECUTE` 做什么。请全部使用表，或者全部使用单个数据项。给出 `--unspecified USQ134=unguaranteed` 时处理一条记录，取每个表的第一个元素。使用 `ARRAYLEN ... EXECUTE` 时允许单个数据项（6-13）。
- 文本可以来自宿主变量，带冒号或不带冒号都可以（“`PREPARE S FROM MY-STMT` … is also correct”，9-14）；也可以直接写在语句中，带引号或不带引号都可以（“The quotes may be omitted”，E-55）：`PREPARE S FROM SELECT ENAME FROM EMP WHERE DEPTNO = :D`。
  - 不带引号的文本中，`:D` 与带引号时一样是占位符（E-55），它的值来自 `USING`。
  - COMMON_PARSER=YES 时拒绝不带冒号的名称（11.2，14-33）。`EXECUTE IMMEDIATE` 不带引号的文本可以是 INSERT、UPDATE、DELETE 或 PL/SQL 块（E-32）：`EXECUTE IMMEDIATE BEGIN DELETE FROM T; END;`。
- 已打开游标的语句被重新 `PREPARE` 之后，对该游标的 `FETCH` 和 `WHERE CURRENT OF` 会被拒绝，直到有一次 `OPEN` 成功：程序必须重新打开游标（C-6）。用相同的文本 `PREPARE` 也一样。
- `OPEN` 出错之后游标就是未打开的，即使它以前是打开的：`FETCH` 和 `CLOSE` 属于 `USQ077`，`CURRENT OF` 得到 SQL-02118（5-12）。
- 在 Java 中，`PREPARE` 使用包 DBMS_SQL 和 DBMS_UTILITY，因为 JDBC 不能只做解析。连接的用户不能调用它们时，拒绝执行。
- 带描述符的 `CALL`，以及 Java 中每个参数带有值的 `CALL`，也通过 DBMS_SQL 询问数据库：[预编译的 CALL](#procobol-prepared-call)。

**受影响的程序。** 早期版本的 `PREPARE` 只保存文本并返回 0。示例是 `apps/cobaltite-cli/tests/oracle-statements/` 中的程序，它们显示新的结果。

| 程序的写法 | 原来的结果 | 现在的结果 | 处理办法 | 示例 |
| --- | --- | --- | --- | --- |
| 只在 `EXECUTE` 或 `OPEN` 之后检查 SQLCODE | 在那里得到文本的错误 | 在那里得到 -1003；文本的错误在 `PREPARE` 时给出 | 在 `PREPARE` 之后检查 SQLCODE，或者让 WHENEVER SQLERROR 在那里生效 | `PST194` |
| 先准备数据定义语句，以后才执行或者根本不执行 | 在 `EXECUTE` 时执行，或者从不执行 | 在 `PREPARE` 时执行，并提交事务 | 在应当执行的地方准备它，或者使用 `EXECUTE IMMEDIATE` | `PST187` |
| 准备一次数据定义语句，执行多次，例如循环中的 TRUNCATE | 每次都执行 | 只在 `PREPARE` 时执行一次；程序在第二个 `EXECUTE` 处停止（`USQ122`） | 每次都重新准备，或者使用 `EXECUTE IMMEDIATE` | `PST213`、`PST201` |
| 在文本所用的表建立之前，或者在 CONNECT 之前准备文本 | 0 | -942 或 -1012 | 把 `PREPARE` 移到它们之后 | `PST184` |
| 用 `AT` 声明游标，而它的语句没有带 `AT` 的 `DECLARE STATEMENT` | 文本在游标的连接上执行 | 文本在默认连接上解析：在那里得到 -1012 或 -942，`OPEN` 得到 -1003 | 加上 9-21 要求的 `EXEC SQL AT ... DECLARE ... STATEMENT` | `PST214` |
| 游标用 `AT` 加宿主变量，不 `CLOSE` 就在另一个连接上打开 | MODE=ORACLE 时为 0；MODE=ANSI 时为 -2117 | MODE=ORACLE 时为 -2122；MODE=ANSI 时程序停止 | 先 `CLOSE` 游标（3-6） | `PST212` |
| 把 NULL 取到 ANSI 描述符中 | `FETCH` 得到 -1405 | `FETCH` 得到 0；没有 INDICATOR 的 `GET DESCRIPTOR` 得到 -1405 | 在 `GET DESCRIPTOR` 中取 INDICATOR（[描述符](sql.md)） | `PST215` |
| 游标的语句重新准备之后，仍从已打开的游标取行 | 得到旧文本的行 | 程序在 `FETCH` 处停止 | `PREPARE` 之后重新 `OPEN` 游标 | `PST205` |
| 游标的语句重新准备之后，用该游标的 `WHERE CURRENT OF` 修改行 | 修改旧文本的行 | 程序在 `UPDATE` 或 `DELETE` 处停止 | `PREPARE` 之后重新 `OPEN` 游标并 `FETCH` | `PST217` |
| 对已打开的游标（包括自带查询的游标）再次 `OPEN` 出错后继续使用它 | `FETCH` 得到第一次 `OPEN` 的行；`CLOSE` 为 0 | 程序在 `FETCH` 或 `CLOSE` 处停止（`USQ077`）；`CURRENT OF` 得到 -2118 | 在 `OPEN` 之后检查 SQLCODE，成功后才继续 | `PST219`、`PST218` |
| 在与 `PREPARE` 不同的连接上执行或打开预备的数据定义语句 | 在那里执行 | 程序在 `EXECUTE` 或 `OPEN` 处停止 | 在那个连接上准备它，或者使用带 `AT` 的 `EXECUTE IMMEDIATE` | `PST202`、`PST203` |
| 游标打开时，在另一个连接上准备它的语句 | 0 | -2122；游标和它的语句保持不变 | 先 `CLOSE` 游标，或者使用另一个语句名 | `PST191` |
| MODE=ANSI 或 ISO 时，在事务结束之后执行预备的数据定义语句 | 在 `EXECUTE` 时执行 | 在 `PREPARE` 时执行；程序在 `EXECUTE` 处停止（`USQ122`） | `COMMIT` 之后重新准备（9-10），或者使用 `EXECUTE IMMEDIATE` | `PST210` |
| MODE=ANSI14 或 ANSI13 时，在事务结束之后执行预备的数据定义语句 | 在 `EXECUTE` 时执行 | 在 `PREPARE` 时执行；第一个 `EXECUTE` 返回 0，不做任何事 | 在应当执行的地方准备它，或者使用 `EXECUTE IMMEDIATE` | `PST314` |
| MODE=ANSI 或 ISO 时，`COMMIT` 或 `ROLLBACK` 之后不重新 `PREPARE` 就再次执行语句，例如循环中的 INSERT | 照常执行 | 程序在事务结束后的第一个 `EXECUTE`、`OPEN` 或 `DESCRIBE` 处停止（`USQ127`） | 每次 `COMMIT` 之后重新 `PREPARE`，或者给出 `--unspecified USQ127=unguaranteed`，此时语句执行并给出警告 | `PST296`、`PST297`、`PST298` |
| RELEASE_CURSOR=YES 时，不重新 `PREPARE` 就再次执行语句，在执行之后对它 `DESCRIBE`，或者在 `CLOSE`、关闭了游标的 `COMMIT` 或 `ROLLBACK`、出错的 `OPEN` 之后再次打开它的游标 | 照常执行 | 程序在该 `EXECUTE`、`DESCRIBE` 或 `OPEN` 处停止（`USQ129`） | 每次 `EXECUTE` 或 `OPEN` 之前重新 `PREPARE`，使用 RELEASE_CURSOR=NO，或者给出 `--unspecified USQ129=unguaranteed`，此时语句执行并给出警告 | `PST332`、`PST333`、`PST334`、`PST337`、`PST339`、`PST346`、`PST347`、`PST360`、`PST361` |
| `COMMIT` 或其他提交事务的语句以 ORA-02091 "transaction rolled back" 结束之后继续执行 | 游标和 LOB 定位符照常使用，如同事务没有结束 | 与 `ROLLBACK` 之后相同：11.2 及以后的版本中，程序在 WITH HOLD 游标的 `FETCH` 处停止（`USQ077`），也在使用 LOB 定位符的语句处停止 | 在 `COMMIT` 之后检查 SQLCODE；重新 `OPEN` 游标，重新查询 LOB | `PST317` |
| 在与 `PREPARE` 不同的连接上执行、打开或描述语句，例如 `AT` 的宿主变量改变之后 | 在那里执行 | 程序在该处停止（`USQ126`） | 在那个连接上 `PREPARE`，或者给出 `--unspecified USQ126=unguaranteed`，此时语句在那里执行并给出警告 | `PST280`、`PST291`、`PST281` |
| 用 `EXECUTE` 或 `EXECUTE IMMEDIATE` 执行查询 | Java 中为 0，使用应答时各种方式都为 0；连接数据库时 `run` 和编译后的程序因客户端错误而停止 | 程序在该处停止（`USQ133`） | 使用游标，或者给出 `--unspecified USQ133=unguaranteed`，此时执行查询并给出警告，丢弃它的行 | `PST348`、`PST349`、`PST355`、`PST350` |
| 在 `DESCRIBE BIND VARIABLES` 之后读取 SQLDA 中 `SQLDFND` 之后、`SQLDNUM` 以内的元素 | 保留程序先前放入的值 | 数据类型代码和名称长度为 0（11-11、11-23） | 在 `DESCRIBE` 之后而不是之前设置它们 | `PST367` |
| 为不是查询的预备语句打开游标 | 使用数据库时程序停止；使用回答时取带 `rows` 的回答 | 执行该语句（[见下](#对非查询语句执行-open)）；使用回答时取该语句的回答 | 使用数据库时不需要改；使用回答时为该语句给出 `row-count` | `PST195` |

`PST194` 显示 `not prepared`：

```cobol
           EXEC SQL PREPARE S1 FROM
             'DELETE FROM NO_SUCH_TABLE' END-EXEC.
           IF SQLCODE < 0
             DISPLAY "not prepared"
           ELSE
             EXEC SQL EXECUTE S1 END-EXEC
           END-IF.
```

`PST213` 每次都清空表：

```cobol
           PERFORM 2 TIMES
             EXEC SQL INSERT INTO CBL_PS213 VALUES (1, 'a')
               END-EXEC
             EXEC SQL PREPARE S1 FROM 'TRUNCATE TABLE CBL_PS213'
               END-EXEC
           END-PERFORM.
```

`PST297` 在每次 `COMMIT` 之后重新准备语句，这是 MODE=ANSI 所需要的：

```cobol
           PERFORM 2 TIMES
             EXEC SQL PREPARE S1 FROM
               'INSERT INTO CBL_PS297 VALUES (1, ''a'')' END-EXEC
             EXEC SQL EXECUTE S1 END-EXEC
             EXEC SQL COMMIT END-EXEC
           END-PERFORM.
```

如果把 `PREPARE` 放在循环之前，程序在第二个 `EXECUTE` 处停止（`PST296`），消息为 "as COMMIT ended the transaction after the PREPARE of S1"。给出 `--unspecified USQ127=unguaranteed`，或者在 `cobaltite.toml` 的 `[unspecified]` 中写 `rules = { USQ127 = "unguaranteed" }`，程序就会执行，两行都会写入（`PST298`）。

`PST212` 在两个连接上打开同一个游标：

```cobol
           MOVE "DB1" TO DBN.
           EXEC SQL AT :DBN DECLARE C1 CURSOR FOR SELECT 1 FROM DUAL
             END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE "DB2" TO DBN.
           EXEC SQL OPEN C1 END-EXEC.
```

### 对非查询语句执行 OPEN

游标对应的预备语句不是查询时，`OPEN` 会执行该语句，与 `EXECUTE` 相同（Pro\*COBOL Programmer's Guide 10.2，11-22、11-25）。指南的示例程序 10 和 12 对输入的任何语句都这样用。

- `USING` 的宿主变量或描述符就是该语句的宿主变量或描述符。
- SQLCODE 和 `SQLERRD(3)`（处理的行数）是该语句的结果；`DESCRIBE SELECT LIST` 得到 0 项（11-25）。
- 每次 `OPEN` 都会再执行一次；`CLOSE` 得到 0。
- 数据定义语句在 `PREPARE` 时已经执行，之后的第一个 `OPEN` 不再做任何事；第二个与第二个 `EXECUTE` 一样被拒绝。
- 对这样的游标执行 `FETCH` 会被拒绝，因为没有任何一页说明结果。
- 使用描述文件的回答时，取该语句的回答（带 `row-count`），而不是带 `rows` 的回答。

<a id="procobol-prepared-call"></a>

### 预编译的 CALL

`PREPARE` 或 `EXECUTE IMMEDIATE` 文本中的 `CALL` 就是 `EXEC SQL` 的 `CALL`（Pro\*COBOL Programmer's Guide 10.2，6-16）。例程赋给 OUT 或 IN OUT 参数的值，以及带 `INTO` 的函数值，都放进 `USING` 的宿主变量（9-22）。对它的游标执行 `OPEN` 也一样（11-22）。

```cobol
01 RATE-NO PIC S9(4) COMP VALUE 7.
01 RATE PIC S9(3)V99 COMP-3 VALUE 0.
01 RATE-I PIC S9(4) COMP.
01 SHOWN PIC Z9.99.
01 STMT PIC X(40).
PROCEDURE DIVISION.
    MOVE "CALL SET_RATE(:NO, :NEW)" TO STMT.
    EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
    EXEC SQL EXECUTE S1 USING :RATE-NO, :RATE:RATE-I END-EXEC.
    IF SQLCODE = 0 AND RATE-I = 0
        MOVE RATE TO SHOWN
        DISPLAY SHOWN.
    STOP RUN.
```

- 使用数据库时，如果 `SET_RATE` 把第二个参数设为 1.08，程序显示 ` 1.08`。
- 使用 `plsql = "interpreter"` 时，过程是程序自己创建的那个。
- 使用描述中的回答时，`sets` 写出返回的值，名字用宿主变量名或占位符名：

```toml
other-sql = { sqlcode = 0 }

[[sql]]
statement = "CALL SET_RATE(:NO, :NEW)"
sqlcode = 0
sets = { RATE = 1.08 }
```

被拒绝的情况，以及应改成的写法：

| 情况 | 消息 | 写法 |
| --- | --- | --- |
| 使用数据库或解释器，`USING` 中有宿主表 | `and blocks of PL/SQL; for a CALL write the block BEGIN ...; END; in its place` | `BEGIN P(:A); END;` |
| 使用数据库或解释器，带描述符或 SQLDA，且参数是 OUT 或 IN OUT，或使用数据库时数据库没有告知；在 `CALL` 执行之前拒绝 | `a CALL with a descriptor or an SQLDA which gives the place-holder :A a value, or may give it one: name the host variables in USING` | `USING :V:I` |
| 使用数据库时，`CALL` 的文本含有只属于 SQL 的函数（如 `DECODE`），使用描述符，所有参数都是 IN 时也一样；在 `CALL` 执行之前拒绝 | `a CALL with a descriptor or an SQLDA whose text has a function which only SQL has, as DECODE, so that the database does not tell its parameters: write the function in PL/SQL, as CASE for DECODE, and name the host variables in USING` | `CALL P(CASE WHEN 1 = 1 THEN 2 END, :A)` 和 `USING :V:I` |
| 使用数据库时，同上，`USING` 中有 NULL 文本或短的 `VARRAW`，静态或预编译；在 `CALL` 执行之前拒绝 | `whether the CALL only reads a host variable, which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE` | `CALL P(CASE WHEN 1 = 1 THEN 2 END, :A)` |
| 使用回答：`USING` 中有宿主变量、描述符或 SQLDA，而只有 `other-sql`；所有参数都是 IN 时也一样 | `the description of the input has no answer for` | 加上如上的回答；使用描述符或 SQLDA 时不写 `sets` |
| Java，使用数据库：PICX=CHARF 的 `PIC X` 用于 OUT 或 IN OUT 参数；静态 CALL 也一样 | `for which the JDBC driver has no CHAR bind of a size in bytes; write the block BEGIN ...; END; in its place` | `BEGIN P(:A); END;` |
| Java，使用数据库：参数带有值，而数据库没有告知参数的方向；静态 CALL 也一样 | `which the database does not tell, as where the user may not call DBMS_SQL: write the block BEGIN ...; END; in its place` | 同上 |
| Java，使用数据库：这种 `CALL` 的参数带有值；静态 CALL 也一样 | `which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE` | `CALL P(CASE WHEN 1 = 1 THEN 2 END, :A)` |
| Java，使用数据库：这种 `CALL` 的参数使用 PICX=CHARF 的 `PIC X`；静态 CALL 也一样 | `write the function in PL/SQL, as CASE for DECODE, and write the block BEGIN ...; END; in its place` | `EXECUTE BEGIN P(CASE WHEN 1 = 1 THEN 2 END, :A); END; END-EXEC.` |
| 询问时数据库不能编译这个 `CALL`，执行时却成功 | `as the database compiled it when it ran, but not when it was asked` | 同上；使用描述符时写 `USING :V:I` |

- 询问数据库时使用 `DBMS_SQL.PARSE`，它只编译 `CALL` 而不执行：在带描述符的 `CALL` 之前询问，Java 则在每个参数带有值的 `CALL` 之前询问。用户不能调用 DBMS_SQL 时，得到上面的拒绝。
- 使用数据库时，文本含有只属于 SQL 的函数（如 `DECODE`、`DUMP` 或 `VSIZE`）的 `CALL` 不是 PL/SQL 块：询问得到 PLS-00204，不能告知任何参数；解析 `CALL` 本身也不能告知。因此在必须知道参数的地方，在 `CALL` 执行之前拒绝：使用描述符、Java 中参数带有值或使用 PICX=CHARF 的 `PIC X`，以及 `USING` 中有 NULL 文本或短的 `VARRAW`。把这些函数写成 PL/SQL，`DECODE` 写成 `CASE`；这样询问就能编译，`CALL` 也能执行。使用 `plsql = "interpreter"` 时，这样的 `CALL` 会运行并给出 ORA-06550 PLS-00204（SQLCODE -6550）：PLS-00204 的询问只属于数据库。
- 使用回答、`USING` 中有宿主表而只有 `other-sql` 时，表保持原样，SQLCODE 是 `other-sql` 的值。

结果会改变的程序：

| 程序 | 旧结果 | 新结果 | 怎么做 |
| --- | --- | --- | --- |
| 使用数据库时，执行预编译的 `CALL`，过程给出值 | 数据项保持原值，SQLCODE 0 | 数据项得到该值；NULL 而没有指示变量时 SQLCODE 为 -1405 | 可能为 NULL 时加上指示变量 |
| 同上，或 `EXECUTE IMMEDIATE 'CALL ...'`，使用 `plsql = "interpreter"` 而没有 `connect` | 由回答或 `other-sql` 代替 | 过程真正执行，错误也会出现；程序没有创建的过程是 -6576 | 在程序中创建过程，或用 `plsql = "mock"` 使用回答 |
| 执行预编译的 `CALL`，`USING` 中有宿主变量（不是宿主表）、描述符或 SQLDA，而只有 `other-sql` | `other-sql` 的 SQLCODE | 运行停止：没有回答 | 加上回答：宿主变量用 `sets`，描述符或 SQLDA 不写 `sets` |
| 执行预编译的 `CALL`，它给 VARYING 或 `VAR ... IS VARCHAR` 的字符数多于长度字段原来的值 | 值丢失 | 运行停止，`USQ096` | 在此之前把声明长度 `MOVE` 到长度字段 |
| 预编译 `CALL` 的两个 OUT 参数用同一个数据项，而得到不同的值 | 值丢失 | 运行停止，`USQ125` | 每个参数使用自己的数据项 |
| 使用数据库或解释器，用描述符或 SQLDA 通过 `EXECUTE` 或 `OPEN` 执行预编译的 `CALL`，过程给出值 | 什么也没有返回 | 在 `CALL` 之前停止 | 在 `USING` 中写出宿主变量 |
| 用宿主表执行预编译的 `CALL`，由没有 `connect` 的解释器执行 | 过程没有执行 | 停止 | `BEGIN P(:A); END;` |
| 使用数据库时，执行文本含有只属于 SQL 的函数（如 `DECODE`）的 `CALL`：使用描述符（所有参数都是 IN 时也一样），或 Java 中参数带有值或使用 PICX=CHARF 的 `PIC X` | 可以运行 | 在 `CALL` 之前停止 | 把这些函数写成 PL/SQL，`DECODE` 写成 `CASE`，并在 `USING` 中写出宿主变量；Java 中写 `CASE`，使用 PICX=CHARF 的 `PIC X` 时改写为块 |
| 使用数据库时，把 NULL 文本或短的 `VARRAW` 传给文本含有只属于 SQL 的函数（如 `DECODE`）的 `CALL` 的参数 | 可以运行；NULL 文本得到空格，静态 `CALL` 中短的 `VARRAW` 以 `USQ078` 停止 | 在 `CALL` 之前停止 | 把这些函数写成 PL/SQL，`DECODE` 写成 `CASE` |
| 翻译成 Java，并给 `CALL` 的 IN 参数传值，或 OUT 参数把 NULL 交给已有值的数据项；静态 CALL 也一样 | `CALL` 执行之后停止 | 继续运行 | 重新翻译 |
| 翻译成 Java，`CALL` 的 OUT 参数的数据项中有值，而用户不能调用 DBMS_SQL | 可以运行 | 在 `CALL` 之前停止 | `BEGIN P(:A); END;`，或授予用户该权限 |
| 由这样的用户用描述符执行预编译的 `CALL` | 可以运行，返回的值丢失 | 在 `CALL` 之前停止，所有参数都是 IN 时也一样 | 在 `USING` 中写出宿主变量，或授予该权限 |

测试：`the_guide_of_a_prepared_call`、`a_prepared_call_with_answers_6_16_9_22`、`a_prepared_call_by_the_interpreter_6_16_9_22`、`a_prepared_call_with_the_database_6_16_9_22`、`parameters_of_a_call_which_the_database_does_not_tell_9_23`。

### 使用数据库的测试

解释器和编译后的程序需要 cargo 特性 `oracle`，运行时需要 Oracle Instant Client。`tools/oracle-test.sh` 在容器中启动 Oracle Database Free，用它执行 `apps/cobaltite-cli/tests/oracle` 中的程序（解释执行和编译执行），并用它们的答案代替数据库再执行一次：结果都相同。没有答案的程序属于只有数据库能决定的情况，没有数据库时被拒绝。容器只属于这次运行，使用空闲的端口；设置 `COBALTITE_ORACLE_KEEP=1` 时使用容器 `cobaltite-oracle`，它保留到下一次运行。它也用 Oracle 执行 PL/SQL 解释器的用例。单独运行 `tools/oracle-db.sh` 只启动数据库并保留它（容器 `cobaltite-oracle`）：用固定的镜像，即 Oracle Database Free 23.26.4，因为用例是用它实测的。完整的合并测试用同样的数据库运行同样的测试，但自己启动 `cargo`，不经过这个脚本。

JA16SJIS 的数据库是第二个容器，供 `tests/oracle_sjis.rs` 使用：`COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh` 在一台机器上第一次运行时从 oracle/docker-images 构建镜像（约 30 到 40 分钟；gvenzl 的镜像只有 AL32UTF8），并保留容器 `cobaltite-oracle-ja16sjis`，端口 1522，连接串在 `COBALTITE_ORACLE_JA16SJIS` 中。设置 `COBALTITE_ORACLE_JA16SJIS=start` 时 `tools/oracle-test.sh` 也启动它；没有这个数据库时这些测试被跳过。

`tools/oracle-test.sh` 在这些容器中为每个测试套件建立自己的数据库（PDB），所以套件之间、不同的运行之间都不会碰到对方的表。多次运行可以同时使用同一套容器。

| 套件 | 测试 | 数据库 |
| --- | --- | --- |
| `plsql` | `cobaltite-description` 的用例 | AL32UTF8、JA16SJIS |
| `oracle` | `apps/cobaltite-cli/tests/oracle.rs` | AL32UTF8、JA16SJIS |
| `sjis` | `apps/cobaltite-cli/tests/oracle_sjis.rs` | JA16SJIS |
| `settings` | `apps/cobaltite-cli/tests/settings.rs` | AL32UTF8 |

- `tools/oracle-pdb.sh` 在测试前建立它们，每个都有用户 COBALTITE 和 SCOTT；测试后删除，测试失败时也删除。建立一个约 8 秒；新机器上的第一个最多 2 分钟。
- 数据库的名称含有其运行的进程。进程已不存在的数据库是中断的运行留下的，由下一次运行删除；仍在进行的运行的数据库不受影响。
- Oracle Database Free 最多有 18 个这样的数据库（MAX_PDBS），FREEPDB1 是其中之一。位置不够时，运行最多等待 20 分钟（`COBALTITE_ORACLE_PDB_WAIT`），然后失败，并列出现有的数据库。
- `COBALTITE_ORACLE_SUITES="plsql settings"` 只运行这些套件。
- 套件依次运行；每个套件最多同时运行 12 个测试，一个测试最多同时运行 6 个程序，除非设置了 `RUST_TEST_THREADS` 和 `COBALTITE_TEST_JOBS`。
- `tools/oracle-pdb-test.sh` 用正在运行的容器测试以上各点。
- 单独运行 `tools/oracle-db.sh` 得到的是 FREEPDB1，由所有使用它的人共用。

`COBALTITE_ORACLE_SLOT` 在两套容器中选一套，用于需要更多数据库同时运行的情况。镜像是共用的，所以第二套不需要再构建镜像。

| 槽位 | 容器 | 端口 |
| --- | --- | --- |
| `task`（默认） | `cobaltite-oracle`、`cobaltite-oracle-ja16sjis` | 1521、1522 |
| `merge` | `cobaltite-oracle-merge`、`cobaltite-oracle-merge-ja16sjis` | 1531、1532 |

每个实例至少有 400 个 PROCESSES（`COBALTITE_ORACLE_PROCESSES`），使同时运行的测试的 CONNECT 不被拒绝。镜像中是 200，其中约 90 个是后台进程。全部用尽时，监听程序以 TNS-12516 拒绝 CONNECT；程序在没有连接的情况下继续，下一条语句以 ORA-01012 失败。这曾发生在负载很高的机器上的合并测试中（实测和依据见[证据](../../evidence/README.md#oracle-测试数据库负载下-connect-被拒随后-ora-01012t05822026-12-25)）。

- `tools/oracle-db.sh` 把 PROCESSES 写入 spfile 并重新启动实例，每个容器一次；容器保留这个值。有测试运行的数据库在其中，或测试的用户已连接时，它拒绝这样做。
- `tools/oracle-test.sh` 结束时列出运行期间监听程序记录的 TNS 拒绝，以及每个实例自启动以来最多的进程数和会话数，其中也包括同一容器上的其他运行。只报告本机上运行的本槽位容器；这份报告不会中止运行，也不改变其退出码。

数据库测试同时运行，而不是逐个运行。`tests/oracle` 的每个程序建立并删除自己的表（`CBL_...`），运行这些程序的测试最多用 6 个线程运行它们（`COBALTITE_TEST_JOBS`），共享同一个表的程序（`nothing` 和 `nothing-ansi`）依次运行。`with_the_database_and_with_the_answers` 和 `in_java_with_the_database` 运行相同的程序，都用用户 COBALTITE，因此互相等待：这个用户不能改，因为 `loop` 和 `tables` 在数据库的错误信息中打印其模式名（`COBALTITE.CBL_EMP_PK`）。

在 EC2 构建机上实测：

- 改前，逐个程序运行，共 330 秒：`in_java_with_the_database` 162 秒，`with_the_database_and_with_the_answers` 131 秒，`refused_with_the_database` 21 秒，`samples_of_the_guide` 9 秒，`host_length_with_the_database` 2.5 秒，`cobaltite-description` 的用例 2 秒。
- 现在，全部同时运行：`apps/cobaltite-cli/tests/oracle` 24–30 秒，`cobaltite-description` 的用例 1 秒。

### 预取的行

使用数据库时，`OPEN` 按 `PREFETCH` 预先取行（Programmer's Guide 10.2，5-13、14-26）。程序以同样的顺序得到同样的行，但某行的错误（如查询中的除以零）在取得其所在批的语句处出现，该批的行全部丢失。下一次 `FETCH` 为 ORA-01002。

| `PREFETCH` | `OPEN` 取得 | 第 1、2、3、4 行的错误出现在 |
| --- | --- | --- |
| 1，版本 8.1 起的默认值 | 第 1 行 | `OPEN`、第二次 `FETCH`、第二次 `FETCH`、第四次 `FETCH` |
| 0，版本 8.0 时总是如此 | 不取行 | 该行的 `FETCH` |
| n | 第 1 至 n 行，此后每当 `FETCH` 发现没有剩余的行时取 n + 1 行 | |

- 组函数忽略 NULL 的警告（SQLWARN2）也是这样，在从该批取行的第一次 `FETCH` 时出现；如果数据库在给出第一组之前先算完所有组，例如 `GROUP BY` 加 `ORDER BY`，则在第一次 `FETCH` 时出现。
- 选择列表中的 `NEXTVAL` 对预取的行也会推进序列，包括没有 `FETCH` 取到的行。
- `FETCH` 到宿主表、LONG 或 LOB 类型的列、`SELECT INTO` 和游标变量都不预取。
- 对 `FOR UPDATE` 游标或 `CURRENT OF` 指名的游标，无论 `PREFETCH` 是什么都不预取：某行的错误在取该行的 `FETCH` 处出现，事务结束后不再给出任何行（3-16）。其 `WHERE` 中的错误在 `OPEN` 时出现，因为 `OPEN` 会锁定这些行。
- **受影响的程序：** 以前的版本中，用 `run` 或编译后运行时 `OPEN` 返回 0，每行的错误在取该行的 `FETCH` 处出现；用 Java 时第一行的错误已经在 `OPEN` 处出现。期望第一行的错误在 `FETCH` 时出现的程序会在 `OPEN` 时得到它，此时游标没有打开。如果程序在 `OPEN` 之后不检查 SQLCODE，就会在该游标的下一次 `FETCH` 或 `CLOSE` 处停止，这是点 [`USQ077`](../../unspecified-behaviour.md#exec-sql-的点)，消息中写明原因：

  ```text
  not supported: FETCH C1 INTO :K, as the cursor C1 is not open: its OPEN, which fetches rows ahead and has their errors, ended with ORA-01476 (PREFETCH=1, 14-26; test SQLCODE after OPEN, or set PREFETCH=0): a program cannot fetch from a closed cursor ...
  ```

  请在 `OPEN` 之后也检查 SQLCODE，或关闭该选项，使错误在 `FETCH` 时出现：用 `--precompiler-option PREFETCH=0`，或写在源程序中该 `OPEN` 之前（5-13）：

  ```cobol
             EXEC ORACLE OPTION (PREFETCH=0) END-EXEC.
  ```

  `--unspecified USQ077=unguaranteed` 则继续运行，`FETCH` 为 ORA-01001，`CLOSE` 为 0。

- 没有页面说明预取多少行时，某行的错误是点 [`USQ121`](../../unspecified-behaviour.md#exec-sql-的点)：可滚动游标、`MEMFORPREFETCH` 不为 0，以及同一游标既有取一行的 `FETCH` 又有取到宿主表的 `FETCH`，或程序中没有它的 `FETCH`。程序在该行的 `FETCH` 处停止；`PREFETCH=0` 可以消除疑问，`--unspecified USQ121=unguaranteed` 则在该 `FETCH` 处给出错误。
- 指南说明 `OPEN` 取 n 行（5-13、14-26）。以下各点只是用 Oracle Database Free 23.26.4 及其客户端实测的（design/probes/procobol-sqlca）：此后每批取 n + 1 行，由哪条语句得到某行的错误或警告，随之丢失的行，以及没有 `FETCH` 取到的行的 `NEXTVAL`。
- 测试：`rows_which_an_open_fetches_ahead_14_26_5_13_usq121`、`no_row_of_a_cursor_for_update_after_commit_or_rollback_3_16`、`a_cursor_for_update_is_answered_by_the_database_3_16`、tests/oracle/sqlrows。

## COBOL 常用的数据库

程序访问其中哪一种，由预编译器决定，而不是由方言决定：见 [precompilers.md](../../execution/precompilers.md)。

COBOL 程序常用的数据存储、访问方式和过程语言（如有）：

| 数据库 | COBOL 的访问方式 | 过程语言 |
|---|---|---|
| Oracle | Pro\*COBOL（`EXEC SQL`） | PL/SQL |
| Db2 for z/OS 与 Db2 LUW | COBOL 的 SQL 预编译器 | SQL PL |
| Informix | ESQL/COBOL | SPL |
| PostgreSQL | GnuCOBOL 经 OCESQL；ODBC 或 JDBC | PL/pgSQL（以及其它 PL/\*） |
| MySQL、MariaDB | OCESQL；ODBC 或 JDBC | 存储程序（SQL/PSM 风格） |
| SQL Server、Sybase | Micro Focus OpenESQL（ODBC），T-SQL 方言 | T-SQL |
| SQLite | GnuCOBOL 等经 SQL 接口或扩展 | 无自己的过程语言 |
| IMS | COBOL 调用 DL/I | 无（DL/I，不是 SQL） |
| IDMS | IDMS COBOL 方言的 DML | 无（其 DML） |
| CICS 下的 VSAM；Micro Focus、ACUCOBOL-GT Vision 和 RM/COBOL 文件 | 文件 I/O 与运行时调用 | 无 |
| Fujitsu NetCOBOL、Hitachi COBOL2002 | 经 ODBC 或 JDBC 访问上述数据库；Hitachi 另有 HiRDB | 随数据库 |

Cobaltite 的 PL/SQL 解释器只覆盖 Oracle 的 PL/SQL，即 Pro\*COBOL 的块。它不执行其他数据库的过程语言：Db2 SQL PL 以及 Informix、Teradata SPL 是各自的语言；经 OpenESQL 的 T-SQL 是 Micro Focus OpenESQL 的 SQL（见下文“OpenESQL”）；PostgreSQL 的 PL/pgSQL 与 MySQL 的存储程序不由 Cobaltite 解释；ISO/IEC 9075-4（SQL/PSM）这一标准过程语言也不是上述任何一种数据库的现成语言。

如果要做读懂、运行、测试各地 COBOL 程序的泛用工具，按 COBOL 程序的使用量，支持顺序为：

1. Oracle PL/SQL（Pro\*COBOL）：即本仓库的解释器，覆盖过程、函数、包、游标、集合和块内静态 SQL。
2. Db2 SQL PL（Db2 for z/OS 与 Db2 LUW）：大型机 COBOL 的第一大 SQL 数据库；复合语句、异常处理、游标、动态 SQL 与 PL/SQL 相近，但语义、SQLCODE 和 SQLSTATE 是 Db2 的，因此应作为独立解释器，而不是 PL/SQL 解释器的一个模式。
3. Micro Focus OpenESQL 及其选项和 SQL Server 接受的 T-SQL：这是预编译器的 SQL 与语句（见下文“OpenESQL”），不是过程语言；T-SQL 解释器只做 COBOL 会调用的存储过程（变量、IF/WHILE、TRY/CATCH、函数、临时表），并以实测需求为准逐步扩大。
4. Informix SPL（ESQL/COBOL）：Informix 的存储过程，旧金融系统仍有使用。
5. PostgreSQL 的 PL/pgSQL，然后是 MySQL/MariaDB 的存储程序：COBOL 中较少，多见于迁移到开源数据库的项目。
6. ISO/IEC 9075-4（SQL/PSM）：没有数据库原样运行它，只作为标准的参照。
7. IMS DL/I、IDMS DML，以及 VSAM 和厂商文件（Micro Focus、ACUCOBOL-GT Vision、RM/COBOL）：不是过程语言；泛用工具需要的是它们的调用、DML 方言和文件语义，CICS 与 IMS 等章节及输入说明已有描述。

Pro\*COBOL 这一层（宿主变量、SQLCA、答案、嵌入 SQL）是共用的；每种过程语言各自一个 crate，按各自数据库的手册和错误码实现。本仓库用 Oracle Database Free 23.26.4 对照；PostgreSQL 和 MySQL/MariaDB 可以作为开源数据库运行对照；Db2、SQL Server、Informix 和大型机系统按各自手册、错误码和真实程序样本实现。
