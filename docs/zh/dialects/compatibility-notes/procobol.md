# Pro\*COBOL 和 OpenESQL

[English](../../../dialects/compatibility-notes/procobol.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility-notes/procobol.md)

本文是英文版 [`docs/dialects/compatibility-notes/procobol.md`](../../../dialects/compatibility-notes/procobol.md) 的翻译，以英文版为准。

属于 [版本表的注释](README.md)。相关：[文档目录](../../README.md#文档目录)

<a id="note-17"></a>

## 注 17：Pro\*COBOL 执行的内容

各版本相同。没有数据库时，由描述中的回答代替数据库；有 `[database]` 时，由 Oracle Database 执行这些语句（见下文）。

可以执行：

- 查询、游标（包括可滚动游标和 `WITH HOLD`）；
- `INSERT`、`UPDATE`、`DELETE` 和 `RETURNING`、宿主表和 `FOR`、`VARCHAR` 和 `EXEC SQL VAR`、指示变量；
- 方法 1 到 4 的动态 SQL 和 ANSI 动态 SQL；
- `COMMIT`、`ROLLBACK` 和保存点、`WHENEVER`、`CONNECT` 和 `AT`；
- 作为宿主变量的伪类型、`ALLOCATE` 和 `FREE`（也包括表）、运行时上下文、`ENABLE THREADS`；
- LOB 语句（BFILE 来自输入的描述），以及由 PL/SQL 块按其回答的行打开的游标变量；
- `SQLWARN` 的标志（也可来自回答）和 `PIC N` 按字符截断的文本；
- 字符宿主变量中作为字符的 NUMBER（12.2 的 4-8）；
- MODE=ORACLE 要求在每条语句作用域内的 SQLCA（NESTED=YES 时为 GLOBAL，`SQLCA.ANX` 给出 EXTERNAL 的）；
- ANSI 动态 SQL 中 `PIC X` 的字节类型 VARCHAR、VARRAW、RAW、LONG RAW、LONG VARCHAR 和 LONG VARRAW；
- [Pro\*COBOL 的选项](../../using/input/procobol-options.md#procobol-的选项)中的选项（包括 ASSUME_SQLCODE、DBMS、PICX、SELECT_ERROR、COMMON_PARSER、DEFINE、NESTED 和 ORACA）。ORACA=YES 时每条语句之后填写 ORACA：语句的文本、文件和行号；没有数据库，所以 COMMIT 和 ROLLBACK 之后游标缓存的统计为未知；
- SQLLIB 的例程 `SQLGLM`、`SQLGLS`、`SQLADR`、`SQLPRC`、`SQLPR2`、`SQLNUL` 和 `SQLROWIDGET`（带运行时上下文，或以空地址或 `BY VALUE` 的 0 表示默认上下文，见 [input.md](../../using/input/sql.md#sqlrowidget)）也会被调用，方法 4 及其 SQLDA 在编译后的程序中同样可用。

带理由拒绝：

- 手册称为错误但没有说是哪个错误的 LOB 和游标变量的操作；
- 手册不支持的动态 SQL 中的游标变量；
- [被拒绝的 Pro\*COBOL 语句](../../using/input/sql.md#被拒绝的-procobol-语句)中的那些。其中前两条于 2026-12-21 又在 docs.oracle.com 上查找（Pro\*COBOL 26ai 到 9.2、Pro\*C/C++ 26ai、Pro\*FORTRAN Supplement 21c、SQL Language Reference 26ai、Administrator's Guide 19c、Oracle Call Interface Programmer's Guide），没有找到（页面见 [evidence.md](../../evidence/sql.md#procobol-the-refused-statements-in-the-manuals-on-docsoraclecom)）。超过一张表的子查询作为 DML 的表不被拒绝：由其答案或数据库决定。

### PL/SQL 块

PL/SQL 块像 `CALL` 一样按其回答执行；块中的 PL/SQL 本身不执行。但会按 PL/SQL Language Reference 26 第 14 章的语法图解析其结构（不符合语法图的文本作为 unknown 报告），以找出其中的表以及它对宿主变量做了什么（见[查找动态 SQL](../../using/input/README.md#查找动态-sql)）。

块中的赋值和控制流同样不在这里执行，因为手册把块放在数据库中：

- 程序把“an entire block”发送给服务器（Programmer's Guide 10.2，6-2、C-2）。
- Oracle 在“entering a PL/SQL block”时检查 VARCHAR 宿主变量的长度字段（6-1）。
- 预编译它需要 SQLCHECK=SEMANTICS 和 USERID，让 Pro\*COBOL 对照数据库检查它（6-2）。

PL/SQL 做什么由 PL/SQL User's Guide and Reference 规定，手册引用了它；reference/oracle 中有它的各个版本以及之后的 PL/SQL Language Reference，但按它们执行 PL/SQL 仍未完成。所以由代表数据库的回答说明块做什么。

### 使用数据库时

有 `[database]` 时，改由 Oracle Database 执行这些语句以及其中的块，解释器和编译后的程序都可以；那里执行什么、仍拒绝什么，见 [Pro\*COBOL 的数据库](../../using/input/databases.md#procobol-的数据库)。测试：`apps/cobaltite-cli/tests/oracle`，用 `tools/oracle-test.sh` 运行。

### SQLERRD(3)

SQLERRD(3) 在使用回答和使用数据库时相同：

- `OPEN` 之后为 0（"zeroed after an OPEN statement"，Programmer's Guide 10.2，8-9；23，8-9）。
- PL/SQL 块之后为 1（"set to 1, not the actual number of rows fetched"，10.2，8-9；23，8-11，手册是就取多行的块说的）。
- `CONNECT`、`COMMIT`、`ROLLBACK`、`SAVEPOINT`、`PREPARE` 和 `CLOSE` 之后为 0，这是解读，手册未说明：它们不处理行，而 SQLERRD(3) 是"the number of rows processed by the most recently executed SQL statement"（查过：Pro\*COBOL 8.0.5、9.2、10.2、12.2 和 23，Pro\*C/C++ 11.2，Precompilers 1.8）。
- 数据定义语句、`LOCK TABLE`、`SET TRANSACTION`、`GRANT` 等之后为 0，解读相同。
- 使用宿主表的 `INSERT`、`UPDATE`、`DELETE`、`FETCH` 或 `SELECT INTO` 出错后，为出错行之前的行数；`FETCH` 和 `SELECT INTO` 把这些行放入宿主表（10.2，7-6、8-9）。
- 其他语句失败后它是 "undefined"（10.2，8-9；23，8-9），因此值未知：`USQ118`。此时查看它的程序会结束（[出错之后的 SQLERRD(3)](../../using/input/sql.md#出错之后的-sqlerrd3)）。
- `CREATE TABLE ... AS SELECT` 之后为处理的行数（10.1 和 11.1 的 README，bug 414298）：取应答的 `row-count`；连接数据库时未知。
- `CALL`、`CREATE MATERIALIZED VIEW ... AS SELECT` 以及 `EXPLAIN PLAN` 之后，手册没有说明哪些行计入：`USQ119`，程序同样结束。

Pro\*COBOL 尚未完成的工作记在工作台账中，不在这里。

<a id="note-18"></a>

## 注 18：Pro\*COBOL 各版本的功能

各版本的手册所述功能不同：8.0.5 有游标变量，但没有 LOB、`SQL-CONTEXT`、`SQL-ROWID` 和 ANSI 动态 SQL；8.1.5 有这些以及运行时上下文，但写明「Multithreaded applications are not supported in Pro\*COBOL」；8.1.6 增加了 `ENABLE THREADS` 和 THREADS=YES。从 11.1 起，`COMMON_PARSER=YES` 不接受 `INTO` 中不带冒号的宿主变量；这里按其默认值 `NO` 处理，除非给出 `--precompiler-option COMMON_PARSER=YES`，此时它会被拒绝。DBMS=V7 或 V8 时，没有指示变量的宿主表收到过长的文本，从 8.1 起会被截断（8.1.5 至 26；10.2 的 7-4）；版本 8.0 时被拒绝，因为其指南说这时出现 ORA-01406（8.0.5，10-6），尚未实现。

用 `--sql oracle:V` 时，严格模式对引入之前的版本报告以下内容（依据各版指南中嵌入式 SQL 语句的附录及其「What's New」）：

- 1.8（Precompilers 1.8，附录 F）和 8.0.5（表 F-1，F-2 和 F-3）的 23 条语句相同；游标变量的 `ALLOCATE` 从 1.7 开始（Pro\*COBOL 1.8 Supplement）。
- 8.0.5：`DECLARE CURSOR` 的 `WITH HOLD`（“Starting with Pro\*COBOL 8.0”，8.0.5 版指南 8-5；Precompilers 1.8 没有 `HOLD`）。
- 8.1.5：`CALL`，`CONTEXT ALLOCATE`、`FREE` 和 `USE`，ANSI 动态 SQL 的描述符（`ALLOCATE`、`DEALLOCATE`、`GET` 和 `SET DESCRIPTOR`，以及用字面量、宿主变量或在 `SQL` 之后命名的描述符），`FREE` 和 LOB 语句（8.1.5 版指南的附录 F，F-1 至 F-4）；随没有单独指南的 8.1.3 而来的 LOB 伪类型、`SQL-ROWID`、`RETURNING` 和 `IN SYSDBA MODE`（9.2 版指南第 xl、xli 页）；`WHENEVER ... DO CALL`（第 xxxix 页）；`SQL-CONTEXT`（8.1.5 版指南 4-35）。Oracle 描述符即 COBOL 数据项，如 `USING DESCRIPTOR BIND-DSC`，8.0.5 也有（其指南 11-29）。
- 8.1.6：`ENABLE THREADS`（9.2 版指南第 xxxviii 页）。
- 11.1：可滚动游标，即 `SCROLL` 和 `FETCH` 的方向（11.2 版指南 5-14），以及 Db2 的数组语法，即 `INSERT` 的 `FOR :n ROWS` 和 `FETCH` 的 `ROWSET`（表 7-3，7-19）；COMMON_PARSER=YES 时 `SELECT`、`INSERT`、`DELETE`、`UPDATE` 和 `DECLARE CURSOR` 中的 SQL99 语法（11.1 版指南 2-8 和 14-13），指南只点名了其中的连接：PL/SQL 之外的 `JOIN`。SQL99 的其他形式按各版本的 SQL Reference 报告，从 11.1 起没有 COMMON_PARSER=YES 时也报告 SQL99 新增的那些（[input.md](../../using/input/sql.md#procobol-的-sql-中的-sql99)）。
- 这些语句中 Oracle 自己的 SQL，按各发行版的 SQL Reference：`SAMPLE`（8.1.5），`ORDER SIBLINGS BY` 和 `INSERT ALL`（9.0），`AS OF`（9.2），`VERSIONS BETWEEN`、`MODEL`、`NOCYCLE` 和 `CONNECT_BY_ROOT`（10.1），`LOG ERRORS`（10.2），`PIVOT`、`UNPIVOT` 和 `SKIP LOCKED`（11.1），递归 `WITH`（11.2），`LATERAL`、`APPLY`、`FETCH FIRST`、`MATCH_RECOGNIZE`、`IS JSON` 和 `JSON_TABLE`（12.1），`WINDOW`（20），`GRAPH_TABLE`、没有 `FROM` 的 `SELECT`、`UPDATE` 和 `DELETE` 的连接、`RETURNING` 中的 `OLD` 和 `NEW`、`GROUP BY ALL` 以及 `INSERT` 的 `SET`、`BY NAME` 和 `VALUES` 中的多行（23），`QUALIFY` 和 `JOIN TO ONE`（26），`PARTITION FOR`（11.1），`PERIOD FOR`（12.1），不带 `TABLE` 的表函数（18），`FROM` 中的 `VALUES`（23）（[input.md](../../using/input/sql.md#procobol-中-oracle-自己的-sql)）。
- 12.2：数据库对象的名字最长 128 字节，之前为 30 字节（12.2 版指南「Changes in This Release」第 xxviii 页；Release Notes 12.2 第 1 页）。宿主变量以及游标和语句的名字「can be any length」，只有前 30 个字符（游标为 31 个）有效（10.2 版 2-5、6-22）。
- 23：`EXEC SQL VAR` 的 `BOOLEAN`（23 版指南「New Features in Pro\*COBOL Release 23c」1-2 和 5.4）。
- 23.6：`REQUEST BEGIN` 和 `REQUEST END`（26 版指南「Changes in Pro\*COBOL」和 5.10）。
- 26（23.26.1）：`SQL-VECTOR`（26 版指南 4.1.4 和 4.1.4.11）。

`DECLARE TABLE` 的列使用 Oracle 的内置数据类型（26 版指南 E.17），这些类型随数据库而来，按各版本的 SQL Reference：

- 1.8：`CHAR`、`DATE`、`LONG`、`LONG RAW`、`MLSLABEL`、`NUMBER`、`RAW`、`ROWID` 和 `VARCHAR2`（Precompilers 1.8 Programmer's Guide 第 3 章「Internal Datatypes」）。`FLOAT` 在 Oracle8 SQL Reference 8.0 中称为 ANSI 数据类型（2-12），它和其他 ANSI 及 Db2 类型都不报告。
- 8.0.5：`NCHAR` 和 `NVARCHAR2`（Oracle8 SQL Reference 8.0 的 2-8、2-9），`BLOB`、`CLOB`、`NCLOB` 和 `BFILE`（2-17、2-18）。它是最后一个有 `MLSLABEL` 的版本（2-20）；SQL Reference 8.1.5 只把它列为保留字，所以从 8.1.5 起报告。
- 8.1.5：`UROWID`（Oracle8i SQL Reference 8.1.5 的 2-23）。
- 9.0：长度后的 `BYTE` 或 `CHAR`（Oracle9i SQL Reference 9.0.1 的 character_datatypes::=，2-3），带或不带 `[LOCAL] TIME ZONE` 的 `TIMESTAMP`（2-20），`INTERVAL YEAR TO MONTH` 和 `INTERVAL DAY TO SECOND`（2-22）。
- 10.1：`BINARY_FLOAT` 和 `BINARY_DOUBLE`（SQL Reference 10g Release 1 的「Floating-Point Numbers」，2-14）。
- 20：`JSON`（SQL Language Reference 20c 的「JSON Data Type」，2-31）；其修饰符 `OBJECT`、`ARRAY` 和 `SCALAR` 按 23 版接受（第 2 章第 30 页）。
- 23：`BOOLEAN` 或 `BOOL`（SQL Language Reference 23ai 第 2 章第 34 页「Boolean Data Type」）和 `VECTOR`（第 39 页「Vector Data Type」）。

Trusted Oracle 的伪列 `ROWLABEL`（Precompilers 1.8 Programmer's Guide 表 3-2；Oracle8 SQL Reference 8.0 的 expr_form_I，3-79）从 8.1.5 起报告，因为 8.1.5 的 SQL Reference 中没有它。`INTO` 前的 `BULK COLLECT` 在 PL/SQL 之外的任何版本中都报告：它属于 PL/SQL（PL/SQL Language Reference 26 的「BULK COLLECT Clause」），而嵌入式的 `SELECT`、`FETCH` 和 `RETURNING` 只有 `INTO`（26 版指南 E.54、E.26、E.18、E.30 和 E.56）。

9.0 至 23 的语句与之前相同（各版指南的附录 E）。预编译器不是 Oracle 的时，无论哪种方言都报告其伪类型。

### JSON_VALUE、JSON_QUERY 和 JSON_EXISTS 的子句

这三个函数在语法中有各自的规则，所以每个子句按最早收录它的那一版 SQL Language Reference 报告。函数本身随 12.1 而来（其 SQL Language Reference 的 7-162、7-147、6-24）。`JSON_VALUE` 和 `JSON_QUERY` 只在带子句时报告，因为不带子句的调用可能是用户函数（测试 `oracle_sql_of_pro_cobol`）。

- 12.2：`JSON_VALUE` 和 `JSON_QUERY` 的 `ON EMPTY`，`EMPTY ARRAY` 和 `EMPTY OBJECT`，`JSON_EXISTS` 的 `PASSING`，返回类型 `DATE`、`TIMESTAMP` 和 `SDO_GEOMETRY`（7-176、7-161、6-33）。
- 18：`JSON_VALUE` 的返回类型 `CLOB`，`JSON_QUERY` 的 `CLOB` 和 `BLOB`，`VARCHAR2` 长度中的 `TRUNCATE`（7-173、7-158）。
- 19：`JSON_VALUE` 的对象类型返回值和 `ON MISMATCH`，`JSON_EXISTS` 的 `ON EMPTY`（19c 版第 180 页和第 26 页）。
- 20：`ALLOW` 和 `DISALLOW SCALARS`，`TRUNCATE TIME` 和 `PRESERVE TIME`（20c 的 7-170、7-193）。
- 21：`ALLOW` 和 `DISALLOW BOOLEAN TO NUMBER`，长度之后的 `TRUNCATE`，`JSON_QUERY` 的 `ON MISMATCH`（7-190、7-167）。
- 23：`TYPE (STRICT | LAX)`，`KEEP` 和 `OMIT QUOTES`，`JSON_VALUE` 的返回类型 `BOOLEAN`，`JSON_QUERY` 的返回类型 `JSON` 和 `VECTOR` 以及 `PASSING`（23ai 第 229 页和第 195 页）。

<a id="the-other-sqljson-functions"></a>

### 其他 SQL/JSON 函数

其他 SQL/JSON 函数和条件都有各自的语法规则，SQL 和 PL/SQL 块共用。每个函数及其每个子句，按图中首次出现它的发行版的 SQL Language Reference 报告（reference/oracle/sql-img-text-12.1 到 26；测试 `versions_of_pro_cobol`）。被报告的函数只在函数名处报告一次，其中的子句不再重复报告。

函数本身：

- 12.1：`JSON_TABLE`（7-154）、`IS JSON`（6-21）和 `JSON_TEXTCONTAINS`（6-27）。
- 12.2：`JSON_ARRAY`、`JSON_ARRAYAGG`、`JSON_DATAGUIDE`、`JSON_OBJECT` 和 `JSON_OBJECTAGG`（7-153 到 7-159）。
- 18：`JSON_EQUAL`（18c 的 6-27）。
- 19：`JSON_MERGEPATCH`、`JSON_SERIALIZE` 和 `JSON_TRANSFORM`（第 7 章第 151、165、177 页，E96310-34）。
- 20：`JSON_SCALAR`（7-176）。

括号中只有表达式的调用可能是用户自己的函数，所以与 `JSON_VALUE` 一样，只有带子句时才报告（[input.md](../../using/input/sql.md#procobol-中-oracle-自己的-sql)）。`JSON_TABLE`、`JSON_OBJECTAGG`、`IS JSON`、`JSON_EQUAL` 和 `JSON_TEXTCONTAINS` 总是报告，因为用户函数的调用没有这种形式。

它们的子句：

- 18：
  - `JSON_ARRAY`、`JSON_ARRAYAGG`、`JSON_OBJECT` 和 `JSON_OBJECTAGG` 的 `STRICT` 和 `WITH UNIQUE KEYS`（18c 的 7-147 到 7-156）。
  - `JSON_ARRAY` 和 `JSON_OBJECT` 的返回类型 `CLOB`，以及返回类型 `BLOB`。
  - `JSON_TABLE` 中：没有类型的列、`TRUNCATE`、点号路径、`EXISTS` 以外的列的 `ON EMPTY`、不带 `PATH` 的 `NESTED`（7-164、7-165）。
- 19：
  - `JSON_OBJECT` 中的 `*`、表的所有列（`T.*`）和 `key : value`，以及 `JSON { ... }`（json_object::=，19c 第 152 页）。
  - 没有路径的 `JSON_TABLE`、它的 `ON EMPTY`，以及 `EXISTS` 列的 `ON EMPTY`（第 166 页）。
  - `JSON_DATAGUIDE` 的格式和标志（第 149 页）。
- 20：
  - 返回类型 `JSON` 和 `WITH TYPENAME`。
  - `JSON [ ... ]`（20c 的 7-154）。
  - `JSON_TRANSFORM` 的 `PASSING`（7-190）。
  - `JSON_TABLE` 列的 `ALLOW` 和 `DISALLOW SCALARS`（7-179）。
- 21：
  - `IS JSON` 的 `ALLOW` 和 `DISALLOW SCALARS`（21c 的 6-26）。
  - `JSON_TABLE` 列的 `ON MISMATCH`（7-176）。
- 23：
  - `JSON_ARRAYAGG` 和 `JSON_OBJECTAGG` 的 `FILTER (WHERE ...)`（23ai 第 182、193 页）。
  - `JSON_ARRAY` 中的查询（第 179 页），不当作 SQL99 的标量子查询。
  - `JSON_SERIALIZE` 的 `ORDERED`（第 203 页）。
  - `JSON_SCALAR` 的 `ON ERROR` 和 `EMPTY STRING ON NULL`（第 202 页）。
  - `JSON_TRANSFORM` 的返回类型 `BOOLEAN` 和 `VECTOR`（第 216 页）。
  - `JSON_TRANSFORM` 中 `REMOVE`、`INSERT`、`REPLACE`、`APPEND`、`SET`、`RENAME`、`KEEP`（19 到 21 已有）以外的操作（operation::=，第 217 页）。
  - `IS JSON` 的修饰符、括号中的参数和 `VALIDATE`（第 30 页）。

在 PL/SQL 块中，带子句的 SQL/JSON 函数按 PL/SQL 的发行版报告：从 12.2 起，若其首个子句的发行版更晚，则从那个发行版起。

PL/SQL Language Reference 不允许其中一些函数出现在 PL/SQL 的表达式中，只允许出现在 SQL 语句中（"SQL Functions in PL/SQL Expressions"）。各版本的列表：

- 12.2（2-46）：`JSON_ARRAYAGG`、`JSON_OBJAGG`（`JSON_OBJECTAGG`）、`JSON_TABLE` 和 `JSON_TEXTCONTAINS`。
- 18 和 19（18c 的 2-47）：以上各项加 `JSON_EQUAL`。
- 20（3-47）、21（3-46）、23 和 26：`JSON_ARRAYAGG`、`JSON_DATAGUIDE`、`JSON_MERGEPATCH`、`JSON_OBJECTAGG`、`JSON_TABLE`、`JSON_TRANSFORM` 和 `JSON_TEXTCONTAINS`。`JSON_EQUAL` 不再在列表中。

严格模式在 PL/SQL 表达式中（其 SQL 语句之外）报告这样的函数，并给出该版本的页码：

- `JSON_OBJECTAGG` 和 `JSON_TABLE`，从 12.2 起。
- `JSON_ARRAYAGG`，从 12.2 起，带子句时。
- `JSON_MERGEPATCH` 和 `JSON_TRANSFORM`，从 20 起，带子句时。

不报告：

- PL/SQL 表达式中的 `JSON_TEXTCONTAINS`、`JSON_EQUAL` 和 `JSON_DATAGUIDE`。它们的调用中只有表达式，可能是用户自己的函数，而在 PL/SQL 中用户函数也可以返回 `BOOLEAN`。
- 同样的原因，那里不带子句的 `JSON_ARRAYAGG`、`JSON_MERGEPATCH` 或 `JSON_TRANSFORM` 调用。
- `JSON(expr)` 和 `JSON_ID`，它们的调用与任何函数相同。

<a id="blocks-of-plsql-by-version"></a>

### 各版本的 PL/SQL 块

在 `EXEC SQL EXECUTE` 的块中，严格模式报告较晚的 PL/SQL 版本才有的内容，并在每个版本中报告匿名块不能有的内容（测试 `versions_of_pro_cobol`）。页码是各书「What's New」或正文的页码：10.2 及以前为 PL/SQL User's Guide and Reference，11.1 起为 PL/SQL Language Reference。

任何版本中匿名块都不能有的内容（PL/SQL Language Reference 26，未注明时为第 14 章；`EXECUTE` 块中的子程序都是嵌套的）：

- `PIPELINED`（第 137 页），`PARALLEL_ENABLE`（134），`RESULT_CACHE`（153）。
- `ACCESSIBLE BY`、`DEFAULT COLLATION` 和 `AUTHID`（第 9 章第 3 页；141）。
- 调用规范，`LANGUAGE`、`MLE` 或 `EXTERNAL`（第 26 页）。
- `PRAGMA DEPRECATE`（58），`RESTRICT_REFERENCES`（151），`SERIALLY_REUSABLE`（164），`SUPPRESSES_WARNING_6009`（180）。
- 嵌套块中的 `PRAGMA AUTONOMOUS_TRANSACTION`（第 7 章第 56 页，Example 7-45）；在块本身或嵌套子程序中可以有（第 11 页）。

各版本新增的内容，在其之前的版本中报告：

- 8.0：嵌套表和 `VARRAY`（4-5），LOB 类型（2-19），`NCHAR` 和 `NVARCHAR2`（2-17）。Pro\*COBOL 1.8 的 PL/SQL 2.3 只有 `INDEX BY BINARY_INTEGER` 的表。
- 8.1.5：`EXECUTE IMMEDIATE`（11-58），对字符串的 `OPEN FOR`（10-5），`FORALL`（4-32），`BULK COLLECT`（4-34），`SQL%BULK_ROWCOUNT`（4-36），`NOCOPY`（5-63），`PRAGMA AUTONOMOUS_TRANSACTION`（5-53）。
- 8.1.6：`EXECUTE IMMEDIATE` 的 `RETURNING INTO`（11-61），`FETCH` 的 `LIMIT`（4-39），`DETERMINISTIC`（7-6）。
- 9.0：`CASE` 语句和表达式（4-5、2-31），`TIMESTAMP` 和 `INTERVAL`（3-15），日期时间字面量（2-9），`EXTRACT`（3-21），长度后的 `CHAR` 和 `BYTE`（3-5），`PIPE ROW`（8-35），`SAVE EXCEPTIONS` 和 `SQL%BULK_EXCEPTIONS`（5-38），`EXECUTE IMMEDIATE` 的 `BULK COLLECT`（11-12），`MERGE`（13-117）。
- 9.2：`INDEX BY PLS_INTEGER` 和 `VARCHAR2`（5-4、5-8），`TREAT`（p. xxxi），`INSERT` 和 `UPDATE` 中的记录（5-61、5-62）。
- 10.1：`INDICES OF` 和 `VALUES OF`（11-8），`BINARY_FLOAT`、`BINARY_DOUBLE` 及其字面量（3-3），集合的比较（5-16），`MULTISET UNION`、`INTERSECT` 和 `EXCEPT`（5-13）。
- 10.2：条件编译，`$IF`、`$ERROR` 和 `$$name`（2-31）。
- 11.1：`CONTINUE`（13-31），`PRAGMA INLINE`（13-73），`SIMPLE_INTEGER`、`SIMPLE_FLOAT` 和 `SIMPLE_DOUBLE`（3-3）。
- 12.1：`PRAGMA UDF`（13-115）。
- 12.2：`PRAGMA COVERAGE`（13-46），作为长度的静态表达式（2-49），以及带子句的 `JSON_VALUE`、`JSON_QUERY` 和 `JSON_EXISTS`：它们从 12.2 起才是 PL/SQL 中的 SQL 运算符（p. xxxix，2-46）。
- 18：限定表达式的索引选择（5-18）。
- 20：限定表达式的迭代器选择和 `FOR` 的扩展迭代器（1.1.2、1.1.1）。
- 21：限定表达式的 `OTHERS =>`（6-18）。
- 23：`WHEN` 后的值列表和悬空谓词（1-4、3-44），`VECTOR`（4-15）。

不报告的内容，因为从文本无法与之前已有的形式区分：

- 方法 `EXTEND`、`TRIM` 和 `LIMIT`（8.0）：它们可能是记录的字段。2.3 的表有 `EXISTS`、`COUNT`、`FIRST`、`LAST`、`PRIOR`、`NEXT` 和 `DELETE`；块中的嵌套表或 `VARRAY` 是在块中声明的，因而已在声明处报告。
- `typemark(expr)` 和 `typemark()`（21）：它们是调用。
- `IN` 后的单个表达式（20）：它是游标或表达式。

<a id="note-19"></a>

## 注 19：OpenESQL

埋め込み SQL 文（HRDBRHESQLOE01）的每条语句都能解析，包括其语法的各个格式和各页的示例（解析器的测试 `openesql`）。OpenESQL 与 Pro\*COBOL 和 Db2 共有的部分是同一个语法。没有 `sql = "openesql"` 时，`cobaltite run` 拒绝只属于 OpenESQL 的内容。

能解析的语句和形式：

- `EXECSP`、`QUERY ODBC`、`BEGIN TRAN`、`SAVE TRANSACTION`、`GET NEXT RESULT SET`、`RESET CONNECTION`、`SYNCPOINT`、`GET HDBC`、`GET HENV`、`BIND`、`GET` 和 `UNBIND CONNECTION`；
- `INSERT`、`UPDATE` 或 `DELETE`（带 SQL Server 的 `OUTPUT`）之前的 `INTO`，`AT` 之前的 `FOR`；
- `DECLARE CURSOR` 的选项及其存储过程、`QUERY ODBC` 和 `OUTPUT` 的游标；
- `:R = CALL` 以及带名字和方向的参数；
- `CONNECT` 的六种格式及 `WITH PROMPT` 和 `RETURNING`；
- `SET AUTOCOMMIT`、`CONCURRENCY`、`OPTION`、`SCROLLOPTION`、`TRANSACTION ISOLATION`、`TRACELEVEL` 和 `ERRORMAP`，以及 `SET :H = CURRENT CONNECTION`、`CURRENT DATABASE` 和 `OPTION`；
- `GET CURRENT DIAGNOSTICS`、`DESCRIBE CURSOR`、`FETCH PREVIOUS`；
- 不带 `DO` 的 `WHENEVER ... PERFORM`、不带 `SAVEPOINT` 的 `ROLLBACK TO`、`COMMIT` 和 `ROLLBACK` 的 `TRAN`；
- 不带 `INTO` 的 `INSERT`，以及 `SET OPTION` 示例中 `FROM` 之后的 `INTO`。

`QUERY ODBC` 的示例写 `TABLETYPE`，其语法写 `TYPE`，两者都接受。语义分析知道这些语句设置哪些宿主变量（`GET HDBC`、`CALL` 的结果、`CONNECT` 的 `RETURNING`），`WHENEVER ... PERFORM` 与 `DO PERFORM` 一样执行该段落。

源程序中 Micro Focus 的指令 `SQL` 也选择 OpenESQL，因为对原生代码其默认是 `DBMAN=ODBC`（HRDBRHSQLO0H）；其选项的作用见 [input.md](../../using/input/openesql.md#openesql)。

### 执行的内容

有它时，这些语句与其他语句一样用描述中的答案执行（[input.md](../../using/input/openesql.md#openesql)），内置的 `SQLCA` 是 SQLCA データ構造体（HRDBRHESQL15）页面上的那个：

- `BEGIN TRAN`、`SYNCPOINT`、`RESET CONNECTION`、`BIND` 和 `UNBIND CONNECTION`、`SAVE TRANSACTION`、`COMMIT` 和 `ROLLBACK` 的 `TRAN`，以及 `SET` 的各项设置得到 `sqlcode`，或 `other-sql` 所说的值。
- `SET :H = CURRENT CONNECTION`、`GET HDBC`、`CONNECT` 的 `RETURNING`、带 `OUTPUT` 的 `INSERT`、`UPDATE` 或 `DELETE` 之前的 `INTO`，以及 `:R = CALL` 得到一行；`EXECSP` 以及带名字和方向的参数与 `CALL` 相同。
- 游标可以是存储过程、`QUERY ODBC` 或 `OUTPUT` 的游标；`KEYSET`、`DYNAMIC` 和 `STATIC` 可以滚动，`FORWARD` 不能（SET SCROLLOPTION）。
- `FOR` 之后的 `AT` 是该语句的 `AT`，`SELECT ... INTO` 之前的 `FOR` 与 Pro\*COBOL 相同：行数取各表、`FOR` 和结果行数中最小的（SELECT INTO）。
- `WHENEVER SQLWARNING` 对应 SQLCODE +1，100 以外的其他正值不属于任何条件（WHENEVER）。
- 找到多行的 `SELECT ... INTO` 保留第一行，并给出 +1、`21000` 和 `SQLWARN4`，即没有 `CHECKSINGLETON`、`NOCHECKSINGLETON` 和 `ANSI92ENTRY` 时的结果（SELECT INTO、CHECKSINGLETON）。
- `FETCH` 把它取到的行数放入 `SQLERRD(3)`（FETCH）。
- `SQLERRD(1)` 和 `SQLERRD(2)` 是服务器错误的编号和严重程度，描述不提供它们：查看它们的程序会被拒绝。
- 带表的 `CALL` 如同对每一行（全部行，或 `FOR` 所说的行数）各调用一次过程，一个作为表的参数使其他参数都成为表（ストアド プロシージャおよび結果セットの操作）。只有部分参数是表，或带表又有返回值的 `CALL` 被拒绝。
- `GET NEXT RESULT SET` 在还有结果集时给出 0，最后一个之后给出 100 和 `02000`（GUID-B5756FC8；`OPEN` 的答案在 `result-sets` 中给出它们，见 [input.md](../../using/input/openesql.md#openesql)）；其前的 `AT` 被拒绝。
- `SET AUTOCOMMIT ON` 和 `OFF`，以及指令 `AUTOCOMMIT`、`TRANSACTION=AUTO` 和 `ESQLVERSION=2.0`：在自动提交模式下每条语句之后提交，直到 `BEGIN TRANSACTION`；这是否关闭已打开的游标，没有页面说明，因此那时对其执行 `FETCH` 需要自己的应答（HRDBRHSQLO06、GUID-89019343，见 [input.md](../../using/input/openesql.md#openesql)）。

仍然拒绝的，因为页面没有说明：

- `EXECUTE IMMEDIATE` 之前的 `FOR`（该语句没有宿主变量）；
- 没有游标或 `INTO` 的 `QUERY ODBC` 和 `OUTPUT`；
- `FETCH PREVIOUS`，FETCH 页面把它与 `PRIOR` 并列为“一つ前の行”和“前の行”。

因为这里做不到而拒绝的：

- `WITH PROMPT`（它在对话框中询问）；
- `DATASET`（只用于 OpenESQL Managed Runtime）；
- `DESCRIBE CURSOR`（不执行 OpenESQL 的 SQLDA）。

对这些做了网上搜索（2026-12-17）：

- "OpenESQL FETCH PREVIOUS PRIOR difference Micro Focus embedded SQL"：英文页面用的是同样的词；Informix 把它们当作同义词，但那不是 OpenESQL 的手册。
- "OpenESQL "SET AUTOCOMMIT ON" cursor closed commit Micro Focus"：找到 Visual COBOL 的 CLOSE_ON_COMMIT 和 AUTOCOMMIT 指令；另一产品 Ingres 在 CLOSE 时提交。
- "Micro Focus OpenESQL CALL "FOR :host_integer" stored procedure host arrays"：存储过程的页面，现已放入 reference。

对手册未说明之处做了网上搜索（2026-12-17），搜索词为 "OpenESQL "QUERY ODBC" TABLETYPE Micro Focus" 和 "Micro Focus OpenESQL "SET :host_variable" "OPTION" DATEDELIM embedded SQL"：

- 结果显示 microfocus.com 上 Visual COBOL 3.0 和 6.0 的英文页面有同样带 `TABLETYPE` 的示例。
- 关于 `SET :H = OPTION` 后的值是什么意思，以及不带引号的 `DATEDELIM` 字符，没有找到说明，后者不接受。

### 严格模式

有 `--strict` 和 `sql = "openesql"` 时，这些语句按其语法图检查：HRDBRHESQL 页面的 50 个，以及 埋め込み SQL 文 下其他页面的 12 个（`SAVEPOINT`、`SAVE TRANSACTION`、`RELEASE SAVEPOINT`、`RESET CONNECTION`、`GET DIAGNOSTICS`、`DECLARE STATEMENT`、`INTO`、`SET host_variable`、`GET NEXT RESULT SET`、`SYNCPOINT`、`PERSIST` 和 `SET ERRORMAP`），每个都在 `crates/cobaltite-parser/tests/diagrams/openesql` 中转写一次（测试 `diagrams_of_open_esql`）。

语法图生成的每个句子都被接受；为此在语法中加入了 `PERSIST` 和不带 `=` 的 `SET :H OPTION`（SET host_variable 的示例）。

语法接受而语法图没有、其他这些页面也没有的内容会被报告：

- 页面没有画出 `FOR` 的语句上的 `FOR`（`OPEN`、定位 `DELETE`、`DECLARE CURSOR` 中的语句，即 HRDBRHESQL04 的"FOR 句を使用しないでください"），以及带数字的 `FOR`；
- 页面没有画出 `AT` 的语句上的 `AT`、带宿主变量的 `AT`（HRDBRHESQL09）或 `FOR` 之前的 `AT`；
- 在 OpenESQL 自己处理的语句中其他预编译器才有的内容：`DECLARE CURSOR` 和 `FETCH` 中 Db2 的选项、游标变量、`OPEN`、`CALL` 和 `EXECUTE` 的 `INTO`、ANSI 动态 SQL、`WHENEVER ... STOP`、`DO` 和 `GO TO`、`COMMIT HOLD`、`COMMENT` 和 `FORCE`、Pro\*COBOL 的 `CONNECT` 的选项、寄存器的 `SET`（HRDBRHESQL0H：数据库的 `SET` 要通过 `EXECUTE IMMEDIATE`），以及页面没有的 `SET OPTION` 选项和 `GET DIAGNOSTICS` 项目。

规格中的 `flagged:` 行是示例，并注明页面。交给驱动程序的 SQL 不检查：查询、条件、`INSERT` 的值，以及没有页面的语句，例如 `CREATE TABLE`。

语法图的画法与页面的意思不同时，规格在 `note` 中说明：

- `CALL` 和 `EXECSP` 的 `:result_hvar` 没有画 `=`；
- `DECLARE CURSOR` 的 `OPTIMIZE FOR n ROWS` 被画成第四种查询；
- `SET OPTION` 的值；
- SELECT INTO 的 `select_list` 被画成可选，实际是必需的（HRDBRHESQL0Ta 的 `known:`）。

OpenESQL 的关键字（HRDBRHESQL14：自身的 130 个，ODBC 的 239 个；BKDBDBESQLS010）作为游标名、预处理语句名（`PREPARE`、`EXECUTE` 和 `DESCRIBE` 的）以及数据库对象名时会被报告（测试 `reserved_words_of_open_esql`）。

### 其他版本

其他版本的页面已与 11.0 比较：`reference/micro-focus` 中 Visual COBOL 3.0 到 12.0 和 Enterprise Developer 2.1 到 12.0 的日文和英文页面，按每条语句的页面比较；一个版本指该编号的两个产品。每个语法图都写明画法相同的版本，不同的语法图各有自己的规格 `<id>@<versions>.ebnf`（22 个；连同只有 Enterprise Developer 才有的 3 条语句 `ALLOCATE CURSOR`、`ASSOCIATE LOCATORS` 和 `CALL` 的格式 2，共 87 个规格）。

2026-12-19 的核对：

- Enterprise Developer 2.2 的 update 1 和 update 2 的每个语法图都与 2.2 相同（页面只在 HTML 头部、正文语言和示例的引号上不同）。
- `PERSIST`（BKDBDBESQLS027）：Enterprise Developer 2.1 到 2.3 在“构文は次のとおりです”（The syntax is:）之后用一行给出 `PERSIST cursor_name TO xml_destination`，即 3.0 的语句，没有 `AT`；其规格现为 `BKDBDBESQLS027a@2.1-3.0`。
- 有的页面把宿主变量写作 `:row_count`、有的写作 `:host_integer`（HRDBRHESQL0F、0G、0H、10），或者画的线长一个字符（HRDBRHESQL11），语法相同，只用一个规格。

各版本的差异：

- 4.0 之前大多数语句没有 `AT`。
- 2.1 到 2.3 的 `SET OPTION` 只有 `QUERYTIME`、`LOGINTIME`、`APPLICATION` 和 `HOST`，`FETCH` 没有指示变量，`ROLLBACK` 没有 `TO SAVEPOINT`。
- `SET TRACELEVEL` 到 6.0 为止只到 4。
- 2.2 和 2.3 的 `GET DIAGNOSTICS` 项目较少。
- 2.1 到 2.3 把 `:host_integer` 叫作 `:row_count`，语法相同。
- Visual COBOL 3.0 和 11.0 的英文页面没有日文页面中的 `DATASET`。

由于没有任何东西告诉严格模式 OpenESQL 的版本，所有版本是同一级别：任何版本画出的都接受，需要本机代码所没有的东西的则报告：

- 2.1 到 2.3 以及 Enterprise Developer 7.0 和 8.0 英文页面的 `EXEC ADO`（`BIND`、`GET` 和 `UNBIND CONNECTION`），属于 ADO.NET（Enterprise Developer 7.0 的 GUID-85E9CEC5）；
- `DECLARE CURSOR` 和 `CLOSE` 的 `WITH RETURN`，只用于 SQL CLR 存储过程，即 .NET 程序（Enterprise Developer 7.0 到 10.0 和 Visual COBOL 12.0 英文页面的 HRDBRHESQL08 和 HRDBRHESQL05）。

一个 `DECLARE CURSOR` 中可以写多个查询，每个后面跟 `;`，每个查询给出一个结果集（测试 `cursor_of_several_queries_of_open_esql` 和 `other_precompilers_in_open_esql`）。

- 这不只属于 SQL CLR，而是原生 OpenESQL 的写法。Visual COBOL 11.0 的标准 OpenESQL 程序也可以写：
  - HRDBRHESQL08（DECLARE CURSOR）的正文；
  - GUID-F76DC9CA（OpenESQL カーソルおよび結果セットの操作）的示例。
- 语法图只在 Enterprise Developer 7.0 到 10.0 和 Visual COBOL 12.0 的英文页面中画出这种写法。
- 最后一个查询之后的 `;` 可以省略；GUID-F76DC9CA 的示例写了它。
- `FETCH` 读取第一个结果集，`GET NEXT RESULT SET` 转到下一个结果集。
- 这些查询合起来是输入描述中的一条语句；第二个及以后的结果集写在其 `OPEN` 的回答的 `result-sets` 中。
- 没有 `sql = "openesql"` 时，作为 OpenESQL 的写法拒绝。

### 其他预编译器的语句

其他预编译器的语句也会被报告（测试 `other_precompilers_in_open_esql`）。

- 只有在指令 PROCOB 下才被接受：`VAR`、PL/SQL 块、`INSERT`、`UPDATE` 和 `DELETE` 中的 `RETURNING`、`FETCH` 和 `SELECT INTO` 中不带冒号的宿主变量，以及 `CALL function_name (...) INTO :result_hvar`（Enterprise Developer 7.0 到 10.0 和 Visual COBOL 12.0 中 CALL 的格式 2，"the Pro*COBOL syntax for calling database functions"）。PROCOB 需要 `DBMAN=ADO`，只适用于 .NET 应用程序（Enterprise Developer 7.0 的 GUID-3492935C，8.0 到 10.0 和 Visual COBOL 12.0 相同），而 Visual COBOL 11.0 的指令（HRDBRHSQLO03）中没有 PROCOB。
- `ALLOCATE CURSOR` 和 `ASSOCIATE LOCATORS`（Enterprise Developer 11.0 的 GUID-9AF327F1 和 GUID-CD58633C）用于以 `DBMAN=ODBC` 和 `DIALECT=MAINFRAME` 编译的 SQL CLR 存储过程的客户端，Visual COBOL 11.0 没有这个选项。
- `DECLARE TABLE` 在 MDCLGEN 写入它的工作存储节中被接受，在过程部中被报告（COBES0115，HRDBRHSQLE0O）。
- 过程部之外的 `SELECT` 被报告（COBES0114，HRDBRHSQLE0N）。
- `TYPE`、`ARRAYLEN`、`CONTEXT`、`ENABLE THREADS`、宿主变量的 `ALLOCATE` 和 `FREE`、`ALLOCATE`、`DEALLOCATE`、`GET` 和 `SET DESCRIPTOR`，以及 LOB 语句，没有任何页面提到，并照此报告。

查找范围：`reference/micro-focus` 中 Visual COBOL 3.0 到 12.0 和 Enterprise Developer 2.3 到 12.0 的日文和英文全部页面，以及 Net Express 和 Server Express；其中包括 埋め込み SQL 文（HRDBRHESQL25）、EXEC SQL 文（GUID-442862E5）、关键字（HRDBRHESQL14）、指令（HRDBRHSQLO03 及其后的页面）和预处理器的消息（COBES）。结果：

- 只有 PROCOB 的页面提到 `EXEC SQL VAR`。
- `SQL-CURSOR` 只是保留字（HRLHLHARES04）。
- `LOCK TABLE` 在 XDB 的 SQL 参考（HRQRRHSQLX3N）中，不属于 OpenESQL。
