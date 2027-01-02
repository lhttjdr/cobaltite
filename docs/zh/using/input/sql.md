# SQL

[English](../../../using/input/sql.md) · 简体中文 · [日本語](../../../ja/using/input/sql.md)

本文是英文版 [`docs/using/input/sql.md`](../../../using/input/sql.md) 的翻译，以英文版为准。

属于 [描述程序的输入](README.md)。相关：[文档目录](../../README.md#文档目录)

没有 `[database]` 时，这里没有数据库，也没有任何部分知道语句做什么：`EXEC SQL` 得到文件中为其文本给出的内容；有它时，由 Oracle Database 执行 Pro\*COBOL 的语句，见 [Pro\*COBOL 的数据库](databases.md#procobol-的数据库)。没有描述时，不执行使用 SQL 的程序。

```toml
other-sql = { sqlcode = 0, row-count = 1 }   # for INSERT, COMMIT, PREPARE...

[[sql]]
statement = "SELECT TABNAME INTO ... FROM CONFIG WHERE ..."
rows = [["CUST2024"]]

[[sql]]                                      # opens a cursor
statement = "SELECT NAME, CITY FROM CUST2024"
rows = [["SMITH", "BERN"], ["MEIER", { null = true }]]

[[sql]]
statement = "DELETE FROM CUST2024 ..."
sqlcode = -911
sqlstate = "40001"
```

`statement` 逐词比较，不区分大小写，不计空格和换行；`...` 代表任意若干词。它可以是程序中原样的语句，例如 `OPEN C1` 或 `EXECUTE S1 ...`，也可以是该语句所执行的语句：游标的查询，或交给 `PREPARE` 或 `EXECUTE IMMEDIATE` 的文本。每个条目对应一次执行，按文件中的顺序；使用 `repeat = true` 时适用于从那时起的所有执行。

| 语句 | 需要什么 |
| --- | --- |
| `SELECT ... INTO`、`VALUES ... INTO`、`SET :A = ...` | 含一行的 `rows`，或不含行表示“未找到” |
| `OPEN` | `rows`，由各 `FETCH` 语句依次取得 |
| `FETCH`、`CLOSE` | 游标已打开时无需任何内容；但也可以有自己的条目 |
| `DESCRIBE`、`PREPARE ... INTO` | `columns`，见下文 |
| 带宿主变量的 `CALL` | `sqlcode`，以及列出它所改变的变量的 `sets`：`sets = { WS-RATE = 1.08 }` |
| Pro*COBOL 中 `USING` 带宿主变量、描述符或 SQLDA 的预编译 `CALL` | 与 `CALL` 相同：`statement = "CALL P(:A)"`，即 `PREPARE` 的文本；使用描述符或 SQLDA 时不写 `sets`。`USING` 中有宿主表而没有自己的回答时，得到 `other-sql` 的结果，表保持原样：[预编译的 CALL](databases.md#procobol-prepared-call) |
| Pro*COBOL 的 `EXECUTE BEGIN ... END;`（PL/SQL 块） | 与 `CALL` 相同：`statement = "EXECUTE BEGIN ..."`；另有 `opens`，给出它打开的游标变量的行，见下文 |
| Pro*COBOL 的 `CALL ... INTO` | 与 `CALL` 相同，另加含一行的 `rows`，给出返回的值，或不含行 |
| Pro*COBOL 的带 `RETURNING ... INTO` 的 `INSERT`、`UPDATE`、`DELETE` | 与 `SELECT ... INTO` 相同：含一行的 `rows`，或不含行表示“未找到” |
| 其他任何语句 | `sqlcode`；没有条目时，按 `other-sql` 所述 |

使用 Pro\*COBOL 时，如果 `PREPARE` 的答案是错误，之后对该语句的 `EXECUTE`、`DESCRIBE` 和 `OPEN` 得到 -1003，"no statement parsed"，与[使用数据库时](databases.md#prepare)相同，不需要条目。其他预编译器则拒绝。

有 `rows` 时，若没有 `sqlcode` 则为 0。一行为每个宿主变量给出一个值，对结构则为其中每个数据项给出一个值。表在每个出现中得到一行。`{ null = true }` 需要指示变量，并使该变量保持原值。宿主变量[不带下标](openesql.md#带下标的宿主变量)。对 Pro*COBOL 的宿主表，`rows` 与负的 `sqlcode` 一起表示某一行出错：给出它之前的行，`SQLERRD(3)` 计这些行（10.2, 7-6, 8-8）。还可以有以下内容：

- `sqlstate`：没有它时，对 0 和“未找到”分别为 `00000` 或 `02000`。对任何其他 `SQLCODE`，如果没有它而某个程序使用了 `SQLSTATE`，就是错误。其存储区的任何名称都算：它下面的条件名（88 层）或数据项、包含它的组、重定义它的项。只给它赋值（如 `INITIALIZE SQLCA`）、或只整体移动或传递 SQLCA 的程序不需要它：见[整个 SQLCA](#整个-sqlca)。
- `row-count`：用于 `SQLERRD(3)`，规则相同，其存储区的任何名称都算，在 `INSERT`、`UPDATE`、`DELETE` 和 `MERGE` 之后。
- `rowid`：Pro*COBOL 中该语句最后插入、更新或选取的行的 ROWID，由 `CALL "SQLROWIDGET"` 给出（G 10.2, 4-27）。
- `parse-offset`：Pro*COBOL 中出错语句的解析错误偏移，用于 `SQLERRD(5)`；第一个字符为 0（G 19, 8.3.3.4, p. 8-7）。出错后没有它、而某个程序查看 `SQLERRD(5)` 时是错误；对没有出错的语句只能为 0。
- `message`：用于 `SQLERRM`，没有它时为空。

一个条目可以只针对语句所用宿主变量的特定值，对 `OPEN` 还包括游标查询中的宿主变量。文本相同的其他条目针对其他值：

```toml
[[sql]]
statement = "SELECT NAME INTO ... FROM CUST WHERE ID = :WS-ID"
with = { WS-ID = 5 }                         # a text, a number, true, false or { null = true }
rows = [["SMITH"]]
```

`with` 中的名字按语句中的写法书写；表中的一个写作 `"NAMES(2)"`，结构中的一个写作 `"REC.ID"`。如果语句没有使用它，就是错误。

在 `OPEN ... USING` 中，`with` 里的名字是游标查询的宿主变量的名字。`USING` 中的表为它的每个元素给出一个值，即 `NAME(1)` 到 `NAME(n)`：`n` 是 `FOR :n OPEN` 中的数目，没有它时为最小那张表的全部元素。答案写不写 `FOR :n` 都可以。标量是只有一个元素的表，起作用的是最小的那张表（G 7-10、7-7）：`USING` 中还有标量时只给出 `NAME(1)`。在 Pro*COBOL 中，查询的 `OPEN` 没有 `FOR`（[集团项和 FOR](#procobol-groups-and-for)）。`VALUES` 中同时有表和标量的 INSERT 也一样：Pro*COBOL 只对表的第一个元素执行，并给出警告（G 7-10），Cobaltite 也是如此。

## 多行，以及非下一行

带 `PRIOR`、`FIRST`、`LAST`、`CURRENT`、`BEFORE`、`AFTER`、`ABSOLUTE` 和 `RELATIVE` 的 `FETCH` 需要带 `SCROLL` 的游标。Pro\*COBOL 的可滚动游标，用应答时和用数据库时一样，按 OCI（见下面“Pro\*COBOL 的数据库”）。其他的越过两端的 `FETCH` 之后游标所在的位置，按 Db2 的 SQL Reference 处理。该文档对最后一行之后的 `NEXT` 和第一行之前的 `PRIOR` 给出了两种说法，所以此时与之相关的 `FETCH` 需要自己的条目。

Pro\*COBOL 的 `FETCH` 没有 `INTO` 或 `USING` 时，无论游标有没有行，都在程序运行之前被拒绝："the INTO clause and list of output host variables are part of the FETCH statement"（Pro\*COBOL Programmer's Guide 19c，5-11，E-37）。消息中有 "as it has no INTO or USING, which tell where the row goes"。同一行中位于它们之前的 `--` 会把它们变成注释，例如 `FETCH C--R INTO :N`：请给游标改名（`two_hyphens_inside_the_name_of_a_cursor_2_2_6`）。

| | Db2：`FETCH NEXT ROWSET FROM C FOR :N ROWS INTO ...` | Oracle 和 HiRDB：带表的 `FETCH C INTO ...` |
| --- | --- | --- |
| 行数 | 按 `FOR` 所述，否则与上一个行集相同 | 与最短的表相同，或按 `FOR :N FETCH` 所述 |
| 剩余行少于此数 | 放入表中，并且结果为“未找到” | 相同 |
| `SQLERRD(3)` | 本次 `FETCH` 的行数 | 游标到目前为止的全部行数 |

由语句的形式决定，而不是由 `--sql` 决定。行集需要游标上的 `WITH ROWSET POSITIONING`。如果之前的行数不足，`PRIOR ROWSET` 给出 `SQLCODE` 20237。

在最后一行之后以及 `FETCH LAST` 之后，Db2 在 `SQLERRD(1)` 和 `SQLERRD(2)` 中给出带 `INSENSITIVE` 或 `SENSITIVE STATIC` 的游标有多少行。这里只把 `SQLERRD(2)` 设为该数字。此时查看 `SQLERRD(1)` 的程序会被停止：SQL Reference 说它也含有该数字，而其他文档说两者合为一个双字。在不清楚 Db2 是否在那里给出该数字时，查看其中任何一个的程序也会被停止：

- 在另一个停在最后一行上的 `FETCH` 之后；
- 对于没有 `INSENSITIVE` 和 `SENSITIVE STATIC` 的游标，此时取决于 Db2；
- 在有自己条目的 `FETCH` 之后。

带表的 `SELECT ... INTO` 在行数少于出现次数时需要 `sqlcode`，因为文档没有说明这种情况。带表的 `INSERT`、`UPDATE`、`DELETE` 和 `EXECUTE` 是一次执行，行数取最短的表，或按 `FOR :N INSERT`、`FOR :N ROWS`（Db2）或 `BY :N ROWS`（HiRDB 的 `EXECUTE`）所述。对 `INSERT ... VALUES`，如果其条目没有 `row-count`，则 `row-count` 就是该数字。`statement` 可以省略语句前的 `FOR :N`。

## 整个 SQLCA

整体移动 SQLCA（`MOVE SQLCA TO SAVED`）或把它传给另一个程序（`CALL "ERR" USING SQLCA`）的程序会继续执行，即使某条语句之后其中有字段的值未知。只有在查看该字段的地方才停止。

- 在 `run`、编译后的程序和 Java 中，该字段的字节都带有标记，副本和得到 SQLCA 的程序中也一样。查看它们会结束程序："S-ROWS is used, but what is in it is not known, as it comes from ..."。`SET P TO ADDRESS OF` 这样的项不算查看：旧版在那里结束。
- 移动 SQLCA 或 ORACA 中的数字字段本身（`MOVE SQLERRD(5) TO WHERE-AT`）不算查看：程序在查看目标数据项的地方结束。`STRING`、`UNSTRING`、`INSPECT` 以及 `TRIM`、`UPPER-CASE`、`LOWER-CASE`、`REVERSE` 也把未知的字符原样传下去，只有在必须比较这样的字符，或要把它变成数字时才算查看。在 Java 中，程序就在这些语句和函数处结束。
- 动态语句的文本中含有这样的字符时，编译后的程序在该语句处结束。`run` 和 Java 继续执行，该语句做了什么则是未知的。
- COMPUTE 等算术语句存入的结果是已知的。发生 ON SIZE ERROR 时数据项保持原样：原来未知的，仍然未知。
- 以存储区的任何名称使用该字段，以及以其他方式使用 SQLCA（如 `DISPLAY SQLCA` 或 `IF SQLCA = ...`），都算查看。`INITIALIZE SQLCA` 和 `LENGTH OF SQLCA` 不算。
- 屏幕的 DISPLAY 和 ACCEPT、EXEC CICS、EXEC DLI、INVOKE，以及用于 JSON、XML 和消息的语句，只有在它们读取的数据项含有带标记的字节时才结束程序，如 `EXEC CICS RETURN ... COMMAREA(SQLCA)`。使用其他数据项时继续执行。Java 对 INVOKE、JSON 和 XML 的处理相同；其余语句它不翻译。
- LINK 和 XCTL 把 COMMAREA 的标记交给它们启动的程序。对于 INVOKE，每个实参都必须已知，方法只写入的实参也一样：请先给它赋值。
- CICS 任务以 RETURN 或 GOBACK 结束时，如果还有待启动的 START，则 CWA 和用 LOAD 加 HOLD 装入的内容不能含有带标记的字节，因为下一个任务会得到它们的副本，即使它从不查看。运行以 "the CWA is used, but what is in it is not known, as it comes from ..." 或 "what LOAD loaded of TABLE1 is used, ..." 结束。请在任务结束前给那里的字段赋值，如 `MOVE 0 TO CWA-ROWS`。
- 从调用方得到 SQLCA（`PROCEDURE DIVISION USING SQLCA`）并执行 SQL 的程序也会给该字段加标记。调用方在查看该字段的地方停止，即使用的是它自己的名称。

以下字段的值可能未知：

| SQL | 字段 | 在什么之后 |
| --- | --- | --- |
| 全部 | `SQLSTATE` | 出错，而描述中的应答没有 `sqlstate` |
| 全部 | `SQLERRD(3)` | `INSERT`、`UPDATE`、`DELETE` 或 `MERGE`，而应答没有 `row-count` |
| Pro*COBOL | `SQLERRD(3)` | 没有指示变量的 NULL，即 ORA-01405（`USQ032`），以及宿主表的 SQL-02112（`USQ035`） |
| Pro*COBOL | `SQLERRD(3)` | 其他失败的语句（`USQ118`），以及 `CALL`、`CREATE MATERIALIZED VIEW ... AS SELECT` 和 `EXPLAIN PLAN`（`USQ119`）：[出错之后的 SQLERRD(3)](#出错之后的-sqlerrd3) |
| Pro*COBOL | `SQLERRMC`、`SQLERRML` | 手册没有给出文本的那些版本的 ORA-01405（`USQ017`） |
| Pro*COBOL | `SQLERRD(5)` | `USQ076` 的各种情况 |
| Pro*COBOL | `SQLSTATE`、`SQLWARN` | [块给出更长的文本](#块给出的文本) |
| Pro*COBOL | `SQLWARN`、`SQLSTATE` | `USQ115` 的各种情况，如没有 WHERE 的 UPDATE 和 DELETE（[警告](sqlca.md#警告与截断的文本)） |
| 经 ODBC 的 OpenESQL | `SQLSTATE` | OpenESQL 自身的错误，如 -19701（hqm1742952528237），以及动态语句丢弃了行之后的 +1（ezh1742952515167） |
| 经 ODBC 的 OpenESQL | `SQLERRMC`、`SQLERRML` | -19701 和 -19702（`USQ059`），以及值被截断（`USQ083`） |
| OpenESQL | `SQLERRD(3)` | -19425，即带 `ANSI92ENTRY` 的 `FETCH` 取到没有指示变量的 NULL（[游标的错误](openesql.md#游标的错误null-和-execute-immediate)） |
| OpenESQL | `SQLERRMC`、`SQLERRML` | -19519，即带 `ANSI92ENTRY` 对未打开的游标执行 `FETCH` |

**编译后的程序。** 它们与 `run` 在同一处结束。对 `SQLERRD(3)` 以外的字段，没有这条规则的版本做法不同：

| 编译后的程序 | 这样的版本 | 现在 |
| --- | --- | --- |
| 写有该字段，但没有执行到查看处 | 在 SQL 语句处停止 | 继续执行 |
| 查看该字段 | 在 SQL 语句处停止 | 在查看处结束，之前显示的内容保留 |
| 在 SQLCA 的副本中，或在得到 SQLCA 的程序中查看该字段 | 用该字段在语句之前的内容继续执行 | 在查看处结束 |

对经 ODBC 的 OpenESQL，前两行也适用于 `run`，涉及 `SQLSTATE` 和 `SQLERRMC`。查看其中之一的程序现在是在语句执行之后才结束。这对更改数据并返回行的动态语句有影响，例如对 `INSERT ... RETURNING` 执行 `EXECUTE IMMEDIATE`：它以 SQLCODE +1 结束，而 +1 没有对应的 SQLSTATE。使用 AUTOCOMMIT 时，程序在查看处结束时更改已经提交；不使用时，因为运行失败，更改会回滚。

- 动态语句之后先查看 SQLCODE，为 +1 时不要查看 SQLSTATE。这样写会继续执行：

```cobol
           EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC
           IF SQLCODE = 1
               DISPLAY "ROWS DISCARDED"
           ELSE
               DISPLAY "SQLSTATE " SQLSTATE
           END-IF
```

- 如果程序必须在更改之前停止，请使用指令 `SQL(TESTSQLSTATE)`：语句在驱动程序执行之前就被拒绝。使用它时 `WHENEVER` 依据 SQLSTATE（[指令](openesql.md)）。

测试：`dynamic_sql_through_odbc_jmt1742952515913`。

对表中最后一种情况，只在该字段的值已知时查看它，或按下文给出使其已知的内容。以下是使用 Pro\*COBOL 的 SQLCA 副本的例子：

```cobol
       01 SAVED-SQLCA.
           05 FILLER PIC X(112).
           05 SAVED-OFFSET PIC S9(9) COMP-5.
           05 FILLER PIC X(20).
```

```cobol
           EXEC SQL COMMIT END-EXEC
           IF SQLCODE NOT = 0
               DISPLAY "FAILED AT " SQLERRD(5)
           END-IF
           MOVE SQLCA TO SAVED-SQLCA
           DISPLAY "COMMITTED"
           DISPLAY "OFFSET " SAVED-OFFSET
```

COMMIT 没有出错时不进入 `IF`，所以程序继续执行，显示 `COMMITTED`，在最后一个 DISPLAY 处结束：

```text
SAVED-OFFSET is used, but what is in it is not known, as it comes from not supported: the program looks at SQLERRD(5) after COMMIT
```

没有这条规则的版本在 COMMIT 处停止，因为程序写有 `SQLERRD(5)`；如果没有这个 `IF`，则显示 COMMIT 之前留下的偏移。去掉最后一个 DISPLAY，程序现在会运行到结束。要保留它，请用 `--unspecified USQ076=unguaranteed` 接受该点：显示 0。

**哪些程序受影响。** `check`、`run`、`compile` 和 `java` 对每个这样的程序给出一次警告，位置是第一个移动或 CALL："the SQLCA goes as a whole to a copy or to another program. ..."。其 ID 为 `check.sql.sqlca-not-filled`（[json.md](../json.md#id)）。它针对含有 `SQLCODE` 且名为 `SQLCA`、或还含有 SQLCA 其他字段的组，不针对程序自己的只含 `SQLCODE` 的记录。警告说明处理办法，并写明上面的字段，以及从不填写的字段；副本中的后者是程序自己放入的内容：

| SQL | 不填写的字段 | 出处 |
| --- | --- | --- |
| Pro*COBOL | `SQLERRD(1)`、`(2)`、`(4)`、`(6)`，保留给将来使用 | Programmer's Guide 19 与 23，8.3.4.5，p. 8-9 |
| OpenESQL | `SQLERRD(1)`、`(2)`、`(4)`、`(5)`、`(6)`；前两个是服务器错误的编号和严重程度 | Visual COBOL 11.0 的 HRDBRHESQL15，12.0 的 iaf1742952518103 |
| Db2 | `SQLERRD(1)`、`(4)`、`(5)`、`(6)`，以及 `(2)`（给出静态游标行数的 `FETCH` 之后除外） | Db2 12 for z/OS SQL Reference，SC27-8859-02，Table 236，p. 2423 |

HiRDB 还没有这个警告，因为 Cobaltite 在那里不填写哪些字段尚未与其手册对照。

**处理办法。** 如果只向副本查询 `SQLCODE` 和总是已知的内容，则无需处理。否则在描述的应答中给出 `sqlstate`、`row-count` 和 `parse-offset`，并为每个可能得到 NULL 的宿主变量加上指示变量。

测试：`the_sqlca_as_a_whole_goes_on_until_a_look_8_9`、`the_sqlca_of_the_program_which_calls_8_9`、`the_sqlca_as_a_whole_after_an_own_error_of_open_esql_hqm1742952528237`、`the_sqlca_of_gen_sqlca_as_a_whole_guid_f3afccf2`、`the_sqlca_as_a_whole_warns_of_fields_not_filled_8_3_4_5`、`fields_of_the_sqlca_by_other_names_of_their_storage`、`json_and_xml_after_sqlerrd5_not_known_8_3_3_4_usq076`、`invoke_after_sqlerrd5_not_known_8_3_3_4_usq076`、`characters_of_sqlerrd5_not_known_move_on_8_3_3_4_usq076`（`crates/cobaltite-interp/tests/sql/cases.rs`）、`screens_after_sqlerrd5_not_known_8_3_3_4_usq076`、`exec_cics_after_sqlerrd5_not_known_8_3_3_4_usq076`、`exec_dli_after_sqlerrd5_not_known_8_3_3_4_usq076`、`copy_of_an_object_after_sqlerrd5_not_known_8_3_3_4_usq076`（`crates/cobaltite-interp/tests/sql.rs`）、`the_sqlca_as_a_whole_goes_on_in_a_compiled_program_8_9_hqm1742952528237`、`parse_error_offset_not_known_stops_a_compiled_program_8_3_3_4_usq076`、`fields_by_other_names_of_their_storage_stop_a_compiled_program_8_20`、`characters_not_known_move_on_in_a_compiled_program_8_9_usq118`、`arithmetic_with_a_number_not_known_in_a_compiled_program_8_3_3_4_usq076`、`a_message_not_known_in_a_compiled_program_8_9_usq017`（`apps/cobaltite-cli/tests/compile.rs`）、`a_copy_of_the_sqlca_is_a_warning_of_each_command_8_3_4_5`（`apps/cobaltite-cli/tests/json.rs`）、`the_example_of_the_sqlca_as_a_whole_8_3_3_4_usq076`（`apps/cobaltite-cli/tests/guide_sqlerrd.rs`）、`characters_not_known_end_a_java_program_at_the_statement_8_3_3_4_usq076`（`crates/cobaltite-java/tests/sql.rs`）。

## 出错之后的 SQLERRD(3)

Pro*COBOL 程序在语句失败之后查看 `SQLERRD(3)` 时，在查看处结束。手册称此时该字段是 "undefined"（Programmer's Guide 10.2，8-9；23，8-9）。消息带有代码 `USQ118`：

```
the program looks at SQLERRD(3) after DELETE FROM ORDERS WHERE ID = :ORDER-ID, which failed with SQLCODE -942, after which the guide calls it undefined
```

- 使用宿主表的 `INSERT`、`UPDATE`、`DELETE`、`FETCH` 或 `SELECT INTO` 出错时不是这样：它是出错行之前的行数，对 `FETCH` 还加上之前各次 FETCH 的行数（7-6），这些行也已放入宿主表。使用应答时由 `row-count` 给出行数，没有它时取带错误的应答中 `rows` 的行数；两者都没有时该字段的值未知。只有取到宿主表的 `SELECT INTO` 或 `FETCH`，其应答才能同时有行和错误：其他语句得到这样的应答时，程序在该语句处停止，不使用宿主表或取到描述符的 `FETCH` 也是如此。带宿主表的 PL/SQL 块不属于这类语句，预编译（PREPARE）的块也一样；对已关闭游标的 `FETCH`（在接受 `USQ077` 时）也不属于，程序以 `USQ118` 结束。
- `CALL`、`CREATE MATERIALIZED VIEW ... AS SELECT` 和 `EXPLAIN PLAN` 正常结束之后，手册没有说明哪些行计入。程序同样结束，代码为 `USQ119`。
- `CREATE TABLE ... AS SELECT` 之后它是处理的行数（Pro*COBOL 10.1 和 11.1 的 README，bug 414298，在 8.1.5 中修正；更早的版本不更新该字段）。README 说的是 `EXECUTE IMMEDIATE`；直接写出的语句也是如此，这是我们的结论。行数由应答的 `row-count` 给出，对每个版本都是如此，包括 8.1.5 之前的版本。数据库的客户端库不提供这个数目，因此连接数据库时该字段的值未知，也没有选项可以接受某个值。连接数据库时，`PREPARE` 就会执行这样的语句（9-4），所以上述情况出现在 `PREPARE` 之后；它的 `EXECUTE` 不执行任何内容，该字段为 0。
- `run`、Java 和编译后的程序都在查看该字段的地方结束，在 SQLCA 的副本中，或在通过 CALL 得到 SQLCA 的程序中查看也一样。下一条正常结束的语句会重新给它赋值。
- 移动或传递 SQLCA 不算查看，把 `SQLERRD(3)` 移到程序自己的数据项也不算，如在检查 `SQLCODE` 之前执行 `MOVE SQLERRD(3) TO WS-ROWS`。程序在查看那个数据项的地方结束。含有该字段的 `COMPUTE` 或条件算查看，从 SQLCA 的副本中 `MOVE` 这个数也算。

**哪些程序受影响。** 出错处理代码显示或检查该字段或整个 SQLCA 的程序，如下例。手册中也有这样的段落，在 `DELETE` 出错之后检查 `SQLERRD(3) = 0`（10.2，8-13；23，8-15），但没有说明那里是什么值。这个例子在第二个 `DISPLAY` 处结束，不会执行 `ROLLBACK`：

```cobol
           EXEC SQL WHENEVER SQLERROR DO PERFORM SQL-ERROR END-EXEC
           EXEC SQL DELETE FROM ORDERS WHERE ID = :ORDER-ID END-EXEC
           STOP RUN.
       SQL-ERROR.
           MOVE SQLERRD(3) TO DELETED
           DISPLAY "SQLCODE " SQLCODE
           DISPLAY "DELETED " DELETED
           EXEC SQL ROLLBACK END-EXEC.
```

| 在什么之后 | 没有这项检查的版本中的值 | 现在 |
| --- | --- | --- |
| 失败的 `INSERT`、`UPDATE`、`DELETE` 或 `MERGE` | 0 | 程序在查看处结束 |
| 其他失败的语句；`CALL`、`CREATE MATERIALIZED VIEW ... AS SELECT`、`EXPLAIN PLAN` | 前一条语句留下的值 | 程序在查看处结束 |
| `CREATE TABLE ... AS SELECT` | 前一条语句留下的值 | 应答的 `row-count`，否则程序在查看处结束 |
| 使用宿主表的 `FETCH` 或 `SELECT INTO`，因数据库错误停在某一行 | 前一条语句留下的值；宿主表保持原样 | 出错行之前的行数，这些行也在宿主表中 |
| 正常结束的 `CREATE`、`ALTER`、`DROP`、`GRANT`、`LOCK TABLE`、`SET TRANSACTION` 等 | 前一条语句留下的值 | 0，因为它们不处理行 |

因此下面的程序显示 0，而不是 `UPDATE` 的行数。请在执行下一条语句之前，把该字段移到程序自己的数据项：

```cobol
           EXEC SQL UPDATE ORDERS SET STATE = 'X' END-EXEC
           EXEC SQL LOCK TABLE ORDERS IN SHARE MODE END-EXEC
           MOVE SQLERRD(3) TO UPDATED
           DISPLAY "UPDATED " UPDATED
```

**处理办法。** 只在正常结束的语句之后查看 `SQLERRD(3)`：

```cobol
           EXEC SQL DELETE FROM ORDERS WHERE ID = :ORDER-ID END-EXEC
           IF SQLCODE = 0
               MOVE SQLERRD(3) TO DELETED
               DISPLAY "DELETED " DELETED
           ELSE
               DISPLAY "FAILED"
           END-IF
```

不修改程序时，接受这类语句之后的值为 0。`compile` 使用同样的选项：

```
cobaltite run --dialect ibm --sql oracle --preprocess --input input.toml --unspecified USQ118=unguaranteed PROG.cbl
```

这时 `run` 给出带有该代码的警告。只要程序在任何地方查看该字段，每条这样的语句都会给出警告，即使这次运行没有走到查看处。对其他语句，`USQ119=unguaranteed` 的作用相同。

测试：`the_example_of_sqlerrd3_after_an_error_8_9`、`the_example_of_sqlerrd3_after_a_definition_statement_8_9`（`apps/cobaltite-cli/tests/guide_sqlerrd.rs`）、`rows_processed_after_a_failure_are_undefined_8_9_usq118`、`rows_of_an_answer_before_its_error_7_6_8_9`、`rows_processed_by_call_and_create_as_select_8_9_usq119`（`crates/cobaltite-interp/tests/sql/cases.rs`）、`rows_processed_not_known_stop_a_compiled_program_8_9_usq118_usq119`（`apps/cobaltite-cli/tests/compile.rs`）、`rows_of_host_tables_before_an_error_7_6`、`rows_processed_which_the_database_does_not_tell_8_9_usq118`（`apps/cobaltite-cli/tests/oracle.rs`）。

## Pro*COBOL 的关键字用作名字

变量可以取 Pro*COBOL 关键字之一作为名字（G 附录 B，B-1 到 B-3；共 256 个词，10.1、10.2 和 11.2 相同）；这样的名字不被拒绝。

- 附录 B 说这样的名字不能「用作程序中的变量」，但 2-5 说「任何合法的 COBOL 标识符都可以用作宿主变量标识符」。
- 手册自己的程序和示例就用这些名字声明变量，并在 SQL 中使用：示例程序 ORACON（10.1、10.2、11.2 和 26 的第 12 章）中的 `CONTEXT`（`EXEC SQL CONTEXT ALLOCATE :CONTEXT`）、示例程序 10（11-33）中的 `PRECISION` 和 `SCALE`、`FILENAME` 和 `DIRECTORY`（13-6、13-19）、`DATA`（10-15），以及 `HOUR` 和 `MINUTE`（4-17）。
- 「如果用作数据库对象（如列）的名字，可能会出错」（B-1）说的是数据库，这里没有数据库。

所有版本都一样：

- 这条规则在 8.1.5 到 9.2 的 Programmer's Guide 附录 C（8.1.5 和 8.1.6 为「should not be used」，从 9.0 起为「cannot」）和 10.1 到 26 的附录 B 中，这些列表都有 HOUR、PRECISION、SCALE 和 CONTEXT。
- 8.0.5 到 26 的指南在示例中都有宿主变量 HOUR、PRECISION 和 SCALE，从 8.1.6 起还有 `:CONTEXT`。
- 8.0.5 的指南只列出 Oracle8 的保留字（附录 C），针对「database objects」；Precompilers 1.8 Programmer's Guide（附录 B）列出 Oracle 的保留字（「cannot be redefined」）和它的关键字（「can be redefined」）；两者都没有这条规则。

程序的名字也不被拒绝：「Reserved Namespaces」的表 B-1（B-3）要求「avoid」以 Oracle 库的名字开头（O、S、L、NS 等）的子程序名，「because of potential name conflicts」，指链接时；它没有列出具体符号。

### SQL 中的 PL/SQL 保留字

在 SQL 中，Pro\*COBOL 不接受作为名字的是 PL/SQL 的保留字：它「generates an error when PL/SQL reserved words are used in SQL statements」，除非放在双引号中（SQLCHECK：10.2 版 Programmer's Guide 14-28，8.1.5 到 26 相同；8.0.5 版 7-35 和 Precompilers 1.8 Programmer's Guide 第 6 章，条件是 SQLCHECK=SYNTAX 或 SEMANTICS，默认为 SYNTAX）。

- 1.8 和 8.0.5 的 SQLCHECK=NONE 写在 `precompiler-options` 中、用 `--precompiler-option` 给出，或写在 EXEC ORACLE OPTION 中（从该处起生效）时，不报告它们。
- 从 8.1.5 起 SQLCHECK 没有 NONE（10.2 版 14-28），因此会被拒绝。
- 程序中的 SQLCHECK 不能高于程序外给出的（8.0.5 版 7-35）。

用 `--sql oracle` 时，严格模式按同一发行版的 PL/SQL 列表报告它们：

- PL/SQL User's Guide and Reference 2.3（对应 1.8）、8.0、8.1.5、8.1.6（对应 8.1.6 和 8.1.7）、9.0.1 和 9.2（对应 9.2 和 10.1）的附录 E 或 F，10.2 的表 D-1；
- PL/SQL Language Reference 11.1 和 11.2 到 26 的表 D-1（85 个词，各版相同）。

9.0.1 的列表在 HTML、PDF 和 Wayback Machine 的副本中都在 TYPE 之后、"UI" 处中断；到此为止它与 9.2 的列表逐词相同，而 9.2 在 TYPE 之后的 21 个词在 8.1.6 和 9.2 的列表中都有，所以 9.0 也采用它们。2.3 的列表是图片。

报告的位置：

- 只在名字指数据库对象的位置报告：表、其模式和别名、列的别名，以及 DECLARE TABLE、INSERT 和 SET 列表中的列，以及表达式中的列。
- 不报告：作为保留字的伪列和无参数函数，即 CURRVAL、LEVEL、NEXTVAL、ROWID（也包括表名之后的）、ROWLABEL、ROWNUM、SYSDATE、UID 和 USER（Precompilers 1.8 Programmer's Guide 表 3-2 和表 3-3）；宿主变量；PL/SQL 中的名字。
- 后来版本的伪列和函数，如 ORA_ROWSCN 或 SYSTIMESTAMP，不是保留字，列可以用它们作名字。

### Pro*COBOL 的 SQLCHECK

严格模式按该选项的页面执行 SQLCHECK：默认的 SYNTAX 下报告 PL/SQL 块；SEMANTICS（或 FULL）下按 DECLARE TABLE 检查数据操作语句中的名字。程序的运行不受 SQLCHECK 影响。

- "When SQLCHECK=SYNTAX ... No semantic checking is done. DECLARE TABLE statements are ignored and PL/SQL blocks are not allowed"（Programmer's Guide 19c，14.7.54，GUID-314BF652；10.2，14-28；8.0.5，7-35，NONE 也一样；Precompilers 1.8 Programmer's Guide 第 6 章）。"You must specify SQLCHECK=SEMANTICS when precompiling a program with an embedded PL/SQL block"（6.1.4，GUID-10E4FE55）。CALL 不是块，不报告。
- SEMANTICS 下，SELECT、INSERT、UPDATE、DELETE 以及 DECLARE CURSOR 的查询（14.7.54 列出的语句）中的表，若没有给出 USERID，必须有 DECLARE TABLE："every table referenced in a data manipulation statement or PL/SQL block must be defined in a DECLARE TABLE statement"（D.3.1.2，GUID-5667B44F）。
- 有 USERID 时 Pro*COBOL 从数据字典读取其他表，严格模式不读；但 "A DECLARE TABLE definition overrides a data dictionary definition"，所以已声明的表的列仍然检查（D.3，GUID-A93A8256）。
- 列不在其表的 DECLARE TABLE 中时报告：用表名或别名限定的列；或者语句的所有表都声明了列时的未限定列。列前的名字指包含它的最近一层、FROM 中有该名字的查询里的表，因为子查询可以再次使用同一个别名。INSERT 的查询看不到该 INSERT 所改的表。三段的名字是 `schema.table.column`，或对象类型的 `alias.column.attribute`（SQL Language Reference 19 第 5 章），由语句中的表来决定。
- 程序中（EXEC ORACLE OPTION）降低的 SQLCHECK 从其所在位置起生效。
- 测试 `sqlcheck_semantics_of_pro_cobol`。

不检查的内容及原因：

- 带 AT 的语句，因为 "Pro*COBOL checks only the syntax of remote data manipulation statements"；数据库链接（`@`）的表。
- PL/SQL 块中的名字，它们可能是块自身的名字；MERGE 和其他语句，14.7.54 没有列出。
- 与数据字典的表、公用表表达式、派生表或 JSON_TABLE 并列时的未限定列，严格模式不知道它们的列。
- 带 `PIVOT`、`UNPIVOT`、`MATCH_RECOGNIZE`、`HIERARCHIES` 或列名清单的表的列，包括用别名限定的列：别名指的是结果，结果有自己的列。
- SQL Language Reference 19 第 3 章的伪列和无参数函数（CURRENT_DATE、SYSTIMESTAMP 等），NULL，以及选择列表的别名。
- 14.7.54 和 6.1.4 还要求 PL/SQL 块配合 USERID，而 D.3.1.2 说不连接数据库也能检查，"as long as your program does not call any stored procedures or functions from an anonymous PL/SQL block"。严格模式无法区分这类调用和块自身的子程序，因此不要求 USERID。

程序中的 MAXLITERAL 只在第一条 EXEC SQL 语句之前生效一次："Otherwise, Pro*COBOL issues a warning message, ignores the extra or misplaced EXEC ORACLE statement"（14.7.31，GUID-EF5CB1FC）。严格模式报告这样的语句；它不改变程序的运行。

## 没有 Pro*COBOL 时超过 8 字节的二进制宿主变量

没有 Pro*COBOL 的选项，也没有 OpenESQL 的指令 `SQL` 时，超过 8 字节的二进制宿主变量在运行之前就被拒绝，因为这些 SQL 可能针对的预编译器都不接受它。这涉及 Micro Focus 的程序：19 位及以上或 `X(9)` 及以上的二进制项超过 8 字节。

- 新旧对照：

  | 程序 | 旧 | 新 |
  | --- | --- | --- |
  | `EXEC SQL` 使用 `PIC S9(19) COMP-5` 或 `PIC X(9) COMP-X` 之类的宿主变量，没有预编译器的选项 | 能运行，数字占用该项的全部字节 | 运行之前被拒绝 |
  | 同上，但用 `PIC S9(18) COMP-5` 或 `COMP-3` | 能运行 | 能运行 |

- 消息为 `… is a binary item of 9 bytes, as none of the precompilers it can be for takes an integer of more than 8 bytes: Db2 …, OpenESQL … and Pro*COBOL …`。使用 HiRDB 时，消息说手头没有手册给出它有超过 8 字节的整数。
- 处理办法：为程序给出它所针对的预编译器的选项（[Pro*COBOL](README.md)、[OpenESQL](openesql.md)），它们有同样的上限；或者用压缩十进制项作宿主变量，再用 `MOVE` 转存：

```cobol
01 HOST-BIG PIC S9(19) COMP-3.
01 BIG PIC S9(19) COMP-5.
PROCEDURE DIVISION.
    EXEC SQL SELECT TOTAL INTO :HOST-BIG FROM T END-EXEC.
    MOVE HOST-BIG TO BIG.
    IF BIG = 1234567890123456789 DISPLAY 'SAME'.
```

- 依据：
  - Db2 的二进制整数只有 `S9(4)`、`S9(9)` 和 `S9(18)`（Db2 12 Application Programming and SQL Guide，SC27-8845-02，第 328 页）。`COMP-3` 是 DECIMAL，最多 31 位（第 354 和 355 页）。
  - OpenESQL 最大的整数 BIGINT 为 8 字节（BKDBDBDTYPS008），Pro*COBOL 的也是（10.2，4-5）。
  - HiRDB 的手册[无法读取](../../../evidence/sql.md#hirdb-binary-host-variables)。
- 测试：`binary_items_of_more_than_8_bytes_refused_without_a_precompiler_sc27_8845_p328`；示例由 `guide_of_binary_items_of_more_than_8_bytes_without_pro_cobol_sc27_8845_p354` 测试。

## Pro*COBOL 的二进制宿主变量中的数字

只要 COMP-5 宿主变量的字节放得下，数字就会放入，与其 PICTURE 无关：`PIC S9(4) COMP-5` 接受 -32768 到 32767，`S9(9)` 接受 4 字节放得下的数字，`S9(18)` 接受 8 字节放得下的数字，Micro Focus 的规则与 IBM 的规则相同。

| 宿主变量 | 上限 |
| --- | --- |
| COMP-5，以及 `MAKESYN "COMP-5" = "COMP"` 下的 COMP | 其字节 |
| Micro Focus 的 NOTRUNC 下的 COMP | 其字节 |
| 数字按 PICTURE 截断的 COMP | 其 PICTURE；只有字节放得下的数字是点 `USQ097`：默认拒绝，`unguaranteed` 时得到完整的数字（[未规定的行为](../../unspecified-behaviour.md)） |
| 没有符号的数据项 | 2 字节为 0 到 65535，4 字节为 0 到 4294967295，8 字节为 0 到 9223372036854775807 |

- 依据：
  - INTEGER "is a signed, 2-byte, 4-byte, or 8-byte binary number"（10.2，4-5），并且 "you can convert a CHAR value of 1234 to a 2-byte integer. But, you cannot convert a CHAR value of 65543 (number too large)"（4-31）。
  - Micro Focus 的 COMP-5 可以存放其存储空间容得下的最大数字；9 的个数只决定是否发生 size error（HRLHLHCLANU943、gor1gbCfj_mv7KpGDb7mTQ）。NOTRUNC 对 COMP 也是如此（HRCDRHCDIR73）。
- 适用于 SELECT INTO、FETCH、表、组、指示变量、描述符、块和 CALL。
- 超过 8 字节的二进制项（Micro Focus 中 19 位及以上、`X(9)` 或 `COMP-5 (16)`）作为宿主变量时被拒绝：INTEGER 为 2、4 或 8 字节（10.2，4-5；测试 `binary_items_of_more_than_8_bytes_refused_4_5`）。`EXEC SQL VAR` 指定为 `INTEGER` 或 `UNSIGNED` 的也被拒绝；指定为 `RAW` 时按原样传送其字节（测试 `binary_items_of_more_than_8_bytes_in_groups_and_with_var_4_5`）。
- 超出字节的数字是 ORA-01455，SQLSTATE 22003（4-31，8-24 的 Table 8-4）：见[数字](sqlca.md#数字)。
- 没有符号的 2 字节和 4 字节数据项接受无符号整数的数字，每种编译器的规则下都一样："unsigned comp will be treated as a 2 or 4 byte unsigned integer"（Pro*COBOL 8.0.5 的 readme，w28.htm；10.1 和 11.1 的 readme 相同）。指南（包括 19c 和 26 的）在这里只允许有符号的数据项（Table 4-6，注 4），因此新的数据项请用 `S` 声明。40000 作为 40000 发送，而不是负数。小于 0 的数字被拒绝。readme 没有提到 8 字节，因此大于有符号 INTEGER 最大值（4-5）的数字在两个方向上都被拒绝，`EXEC SQL VAR ... IS UNSIGNED` 除外。
- 算术、DISPLAY 和 SQL 完整地使用这些数据项中的数字，run 和 Java 相同，`USQ097` 为 `unguaranteed` 时也一样；COBOL 语句向 COMP 存放时仍按 PICTURE 截断。
- 这些限制只针对 Oracle 给出的数字。CALL、EXEC CICS 或 OpenESQL 给出的数字按数据项本身处理：Micro Focus 的 COMP-5 接受其字节放得下的数字，`PIC 9(4) COMP-5` 也接受 65535（HRLHLHCLANU943；OpenESQL 的 `SQL_SMALLINT` 是 `PIC S9(4) COMP-5`，uie1742952528511；CICS TS 5.3 Application Programming Guide，第 26 页）。
- Java 不翻译含有 NOTRUNC 二进制数据项的程序。
- 测试：`numbers_in_comp_5_by_their_bytes_4_5_4_31_hrlhlhclanu943`（run 和 Java）、`numbers_in_comp_with_notrunc_by_their_bytes_4_5_4_31_hrcdrhcdir73`（run）、`numbers_beyond_the_picture_of_comp_usq097_4_5_4_31_9_2`（run 和 Java）、编译后的 `sql-oracle-comp-whole-mf`、`sql-oracle-comp-refused-mf`、`sql-oracle-unsigned-ibm`、`sql-oracle-unsigned-mf` 和 `sql-oracle-unsigned-8-bytes-mf`；没有符号的数据项为 `unsigned_comp_is_a_2_or_4_byte_unsigned_integer_readme_8_0_5_w28_4_5` 和 `unsigned_numbers_of_8_bytes_sent_4_5_readme_8_0_5_w28`（run 和 Java）；算术为 `arithmetic_with_what_binary_items_hold_4_5_hrlhlhclanu943`（run 和 Java），不含 SQL 的为 `arithmetic_with_all_the_bytes_of_comp_5_hrlhlhclanu943`；用于 Oracle 数据库的是 `tests/oracle/comp5mf.cbl`。Pro*COBOL 以外：`numbers_of_calls_in_comp_5_of_micro_focus_hrlhlhclanu943`、`halfwords_beyond_the_picture_in_comp_5_sc34_7401_p26_hrlhlhclanu943`、`numbers_in_comp_5_of_open_esql_by_their_bytes_uie1742952528511_hrlhlhclanu943`。

## Pro*COBOL 的 EXEC SQL VAR 与 ARRAYLEN

`EXEC SQL VAR` 为宿主变量指定 Pro*COBOL 的外部数据类型（G 4-34 至 4-36、E-66），改变它发送和接收时的转换。`PIC N` 或 `PIC G` 的宿主变量不能有 VAR。

- `CHARF` 保留尾随空格，`VARCHAR2` 去掉它们，`STRING` 和 `CHARZ` 以 LOW-VALUE 结尾，`RAW` 按原样收发字节。遇到 NULL 和较短的文本时得到什么：[文本与 NULL](sqlca.md#宿主变量中的文本与-null)。
- `VARCHAR`、`VARRAW`、`LONG VARCHAR` 和 `LONG VARRAW` 在数据前有长度字段（可由组的第一个数据项保存），按机器的字节序存放（见下）。
- `DECIMAL` 和 `DISPLAY` 的 scale 对数值舍入。
- ANSI 动态 SQL 在未设置 `TYPE` 和 `LENGTH` 时取 VAR 的类型码和长度。
- `NUMBER` 和 `VARNUM` 存放 Oracle 数值的内部格式（一个指数字节和最多 20 个百进制数字，G 8.0.5 4-13，10.2 的 4-38 Table 4-13），描述中的数放入其中。只设置数值本身的字节，VARNUM 前面再加一个长度字节，其余字节保持原样。输入时 NUMBER 取宿主变量的全部字节，VARNUM 取长度字节所说的字节数。
- `DATE` 存放 4-4 Table 4-3 的 7 个字节，描述中的文本 `YYYY-MM-DD` 或 `YYYY-MM-DD HH:MI:SS` 放入其中（负的年份是公元前），输入时给出 `YYYY-MM-DD HH:MI:SS`。
- `{ hex = ... }` 把它的字节原样放入其中任何一种。
- `ROWID` 保持描述和宿主变量的字节不变：手册说对其内容“不能作任何假定”（10.2，4-7），其大小因系统而异（8.0.5，4-14）。
- 因为没有字符集之间的转换，`CONVBUFSZ` 不起作用。

`VARCHAR`、`VARRAW`、`LONG VARCHAR` 和 `LONG VARRAW` 的长度字段按机器的字节序读写，字节序由规则给出（`run.byte-order`）；没有这条规则时程序被拒绝。

- "Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)"（Programmer's Guide 19c，F.1.2，GUID-5EBBE48C；23 和 26 相同；Getting Started for Windows 10.2，2-2）。
- 这句话在 Windows（Net Express）的附录中。它在所有小端机器（包括 Linux）上都成立，是推断：指南没有给出其他平台的字节序；只有 PIC N 处写了 Linux 和 Windows 是小端、Solaris 是大端（23，4.14，“Platform Endianness Support”），而 INTEGER 类型的 “the order of the bytes in a word” 依平台而定（19c，4.1.2.8，GUID-282854D2）。
- `PIC X(n)` 的宿主变量把它放在开头的 2 或 4 字节。组的第一个项如果是这么多字节、按机器字节序的二进制项，长度字段就是它：IBM 规则下是 COMP，Micro Focus 规则下是 COMP-5，或在 `MAKESYN "COMP-5" = "COMP"` 下的 COMP（附录 F 用它构建程序，GUID-68A666E6）。其他的组（只有一个项、有三个或更多项、第一个项不是二进制项或字节数不同）属于点 `USQ054`：指南没有说明 SQLLIB 如何处理它。默认拒绝；在 `unguaranteed` 下按组的字节原样处理（`raw-bytes`），长度字段和文本都是如此。
- 在小端规则下，长度字段是 COMP、BINARY 或 COMP-4 项（在那里是大端）或位于其中时，属于点 `USQ053`，在所有级别下都在程序运行之前被拒绝：没有手册说明不给出选项 COMP5 时预编译器是否把该项变成 COMP-5。给出 [COMP5=YES](procobol-options.md#procobol-comp5) 时它是 COMP-5，可以运行（Getting Started for Windows 10.2，2-2）。
- 测试：`var_length_fields_in_the_order_of_the_machine_guid_5ebbe48c` 和 `var_length_field_big_endian_usq053_guid_5ebbe48c`（含 Micro Focus 规则下 `$SET MAKESYN "COMP-5" = "COMP"` 的 COMP 长度项，可以运行）和 `var_group_of_another_shape_usq054`（IBM 和 Micro Focus 规则，默认级别、`measured` 和 `unguaranteed`）（sql/cases.rs，Java 运行时也运行它们），以及连接数据库的 `apps/cobaltite-cli/tests/oracle/varmf.cbl`。
- ANSI 动态 SQL 中 TYPE 为 9、15、94 或 95 的 DATA，其长度字段也按同样的顺序（见“Pro*COBOL 的描述符”；测试 `ansi_dynamic_length_fields_in_the_order_of_the_machine_guid_5ebbe48c`，以及连接数据库的 `apps/cobaltite-cli/tests/oracle/ansivarmf.cbl`）。

使用数据库时，`RAW`、`VARRAW`、`LONG RAW` 和 `LONG VARRAW` 以其字节作为 RAW 发送，并以字节、不经转换地取得 RAW 或 LONG RAW 列；其他宿主变量取得这种列时得到十六进制字符。

- Programmer's Guide 10.2 第 4-31 页的表 4-9 中，RAW 和 VARRAW 与内部类型 RAW 为 I/O；其注 3 规定字符类型取十六进制格式。"RAW data is like CHAR data, except that Oracle assumes nothing about the meaning of RAW data and does no character set conversions"（23，4.1.2.15；VARRAW 见 4.1.2.22）。
- 因此，SELECT INTO、游标的 FETCH 或游标变量的第一次 FETCH 把 RAW 或 LONG RAW 列放入这种宿主变量时，Cobaltite 按原类型定义该列；RETURNING ... INTO 把这种宿主变量作为 RAW 绑定，取得其字节；解释器、编译后的程序和 Java 相同。
- 与 `PIC N` 一样，游标的列在 OPEN 时定义一次。在取任何数据之前拒绝：把某列放入与同一游标的另一个 FETCH、或同一游标变量的第一次 FETCH 不同种类宿主变量的 FETCH（两个方向都拒绝）；以及从另一个 FETCH 把列放入这种宿主变量的游标 FETCH 到 ANSI 描述符或 SQLDA。
- 在静态或动态的 PL/SQL 块以及 CALL（包括 INTO）中，这种宿主变量作为 RAW 发送，并取得块所赋值的字节。
  - 宿主变量不能原样容纳的值在块执行之后、任何宿主变量取得值之前拒绝：字节多于宿主变量，因为手册只写明块会截断文本（26，6.1.3.2、6.5.2）；字节少于定长 `RAW`（`USQ070`）；字节多于 `VARRAW` 的长度字段在块之前的值（`USQ096`）。少于 `VARRAW` 数据部分的是 `USQ078`，见下。
  - 块只读取的宿主变量不取得任何值，所以 `VARRAW` 在其长度之后的数据保持不变。
    - 这由块的文本判断，SQL 函数和 `UTL_RAW` 函数的参数也一样。
    - 对于其他过程或函数的参数，若长度字段小于数据部分，Cobaltite 在块执行之前询问数据库：`DBMS_SQL.PARSE` 只编译块而不执行，编译时宿主变量的位置换成表达式，只有 `IN` 参数接受表达式（PL/SQL Packages and Types Reference 19，GUID-9723D6EA）。带有宿主表或游标变量的块则放在不会执行的分支中询问。
    - 这样判断不了的：`OUT` 和 `IN OUT` 参数。这时这种 `VARRAW` 在块之后是 `USQ078`，除非块给它的字节数与其数据部分相同。PL/SQL 解释器自己能够判断参数的方向。在带有宿主表的块中，传给这类参数且长度为 0 的 `VARRAW` 由 Java 以单独的消息拒绝，而不是 `USQ078`，因为驱动对它给出 `NULL`。
    - 在 Java 中，`CALL` 的 `IN` 参数也保持原值。驱动对它给出 `NULL`，所以 Java 在 `CALL` 之前询问数据库；数据库没有告知时，在执行之前拒绝这个 `CALL`：[预编译的 CALL](databases.md#procobol-prepared-call)。
  - 在块内部，比宿主变量长的值会完整读回，不会出现 ORA-06502；块之后再给它较短的值时，宿主变量得到那个较短的值。Cobaltite 以 32767 字节绑定 RAW，以至少 8191 个字符绑定文本，而不是以数据项的大小绑定（[证据](../../evidence/sql.md#procobol-raw-bind-of-a-block-t0526)）。
  - 块中超过 32767 字节的 `LONG RAW` 作为 LONG RAW 发送，PL/SQL 不把它当作 RAW（ORA-06502，在 Oracle Database Free 23.26.4 上实测）。Java 在发送块之前拒绝它。
  - 块中的 `RAW`、`VARRAW` 或 `LONG VARRAW` 宿主表是 RAW 的 PL/SQL 表，与表 6-1（10.2，6-11）一致，也可以用 `ARRAYLEN`。每个元素取得其字节，拒绝和保留的规则同上。
    - 是否只读取是按整个表判断的。块读取某个元素又给一个元素赋值时，所有元素都会返回：字节数少于其数据部分的另一个 `VARRAW` 元素是 `USQ078`；长度为 0 的元素是 NULL，没有指示变量时为 ORA-01405。两者都发生在块执行之后。
    - 使用数据库时，只给元素赋值而不读取任何元素的块，把该表作为 OUT，文本和数字的宿主表也一样：在最后一个得到值的元素之前，自己没有得到值的元素返回 NULL；其后的元素保持不变（[实测](../../evidence/sql.md#jdbc-plsql-tables-of-raw-t0656)）。
    - 只有 Java 在块执行之后拒绝这样的 `RAW` 表（数据库为 JA16SJIS 时也包括文本表）：其元素只作为调用的 `OUT` 或 `IN OUT` 参数，并且最大下标之前有元素原样返回，而又没有调用肯定处理过它。循环变量肯定从一个数字走到另一个数字的循环，例如 `FOR J IN 1 .. 3 LOOP P(:V(J)); END LOOP`，等于写明了其元素；下标是其他写法时，任何元素原样返回都会被拒绝（[Java](../../translation/java.md)）。
    - 在块执行之前拒绝：`LONG RAW` 的宿主表，因为表 6-1 没有这一行；以及超过 32767 字节的元素，这是 PL/SQL 的 RAW 的上限。
    - 只有 Java 拒绝块整体使用的宿主表，例如作为过程的参数，而不是使用其元素：JDBC 驱动绑定的 PL/SQL 表的值 "can be only numeric or string"（[证据](../../evidence/sql.md#jdbc-plsql-tables-of-raw-t0656)）。
    - 测试：`tests/oracle/rawtable.cbl`，`tests/oracle.rs` 的 `a_host_table_of_raw_in_a_block_t0656` 和 `a_host_table_which_a_block_only_gives_values_t0656`；`LONG RAW` 是 `tests/oracle-refused` 的 `raw-table-block`。
  - 测试：`tests/oracle/rawblock.cbl`（run、编译、Java、PL/SQL 解释器和答案），`tests/oracle.rs` 的 `a_raw_in_a_block_or_call_t0526`，`sql/oracle.rs` 的 `a_raw_bind_of_a_block_t0526`，以及 `tests/oracle-refused` 的 `raw-block`、`raw-block-longer`、`raw-block-shorter` 和 `raw-block-rest`。
- ANSI 描述符中 DATA 为 TYPE VARRAW（15）、RAW（23）、LONG RAW（24）或 LONG VARRAW（95）的项也以字节取得 RAW 列（Oracle 代码，TYPE_CODE=ORACLE，10.2，第 10-9 页表 10-3）。TYPE 到 FETCH 时才知道，此时 OPEN 已把该列定义为文本，所以把它作为的十六进制字符还原为字节，二者完全对应（注 3）；同一游标之后 FETCH 到字符项或 PIC X 宿主变量时得到十六进制字符（`tests/oracle/ansiraw.cbl`，run、编译、Java 和答案）。
- 没有 DATA、由 GET DESCRIPTOR 读取的 ANSI 描述符项，当 TYPE 是上述四者之一（TYPE_CODE=ANSI 时为其负值）时，以字节保留 RAW 列，因为 TYPE 是“宿主变量的外部类型”（10.2，10-12）。
  - 其 LENGTH 按字节计：更长的 RAW 被截断，INDICATOR 为其长度，并设置 SQLWARN1。
  - GET DESCRIPTOR DATA 把字节交给 `EXEC SQL VAR ... IS RAW` 等的宿主变量。从这种项放入其他种类的宿主变量，或从其他 TYPE 的项放入这类宿主变量，被拒绝：点 `USQ071`（[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。
  - 测试：`tests/oracle/ansiraw-get.cbl` 和 TYPE_CODE=ANSI 的 `ansiraw-get-ansi.cbl`（run、编译、Java 和答案）、`tests/oracle-sjis/raw-descriptor-long.cbl`（JA16SJIS 数据库中与 LONG 并列）、`ansi_raw_items_without_data_10_12_4_31`（解释器和 Java）。
- SELDVTYP 为 VARRAW（15）、RAW（23）、LONG RAW（24）或 LONG VARRAW（95）的 Method 4 SQLDA 缓冲区以 EXEC SQL VAR 的格式取得 RAW 列的字节，因为 “These codes determine how Oracle data is converted when stored in the data buffers”（10.2，11-7；第 11-12 页表 11-2）。之后 SELDVTYP 为 1 的 FETCH 得到十六进制字符（`tests/oracle/sqldaraw.cbl`，run、编译、Java 和答案）。
- `VARRAW` 或 `LONG VARRAW` 下的组（长度项加数据，10.2，4-6、4-8；23，4.1.2.22）取得字节，并在长度项中得到字节数，使用数据库和答案的 `{ hex = ... }` 时都一样，与 `PIC X(n)` 宿主变量相同（`crates/cobaltite-interp/tests/sql/cases.rs` 的 `varraw_groups_get_bytes_table_4_9_4_1_2_22`，run 和 Java，以及 `varmf.cbl`）。
- 测试：`apps/cobaltite-cli/tests/oracle/varmf.cbl`（SELECT INTO、游标、游标变量、RETURNING ... INTO、LONG RAW 放入 LONG VARRAW、VARRAW 的 DUMP），`tests/oracle-refused` 的 `raw-fetch-mixed`、`raw-variable-mixed`、`raw-variable-later` 和 `raw-descriptor-mixed`（run、编译和 Java），以及 `sql/oracle.rs` 的 `raw_columns_into_raw_host_variables_are_bytes_table_4_9`。
- 比宿主变量长的 RAW（`VARRAW` 或 `LONG VARRAW` 的数据部分、定长 `RAW` 或 `LONG RAW`）被截断为放得下的字节，不报错：SQLWARN0 和 SQLWARN1 为 'W'，SQLSTATE 为 01004，指示变量得到列值的长度（10.2，4-18、4-19；DBMS=V7 或 V8 时见 7-4），与文本相同。
  - 与文本一样拒绝：MODE=ORACLE 时没有指示变量（4-20 与 5-5 矛盾），以及版本 8.0 且 DBMS=V7 或 V8 时没有指示变量表的宿主表（8.0.5，10-6）。
  - 给出这种字节的块也拒绝。手册写明块会截断[文本](#块给出的文本)，没有写会截断 RAW（26，6.1.3.2、6.5.2）。
  - 测试：`crates/cobaltite-interp/tests/sql/cases.rs` 的 `raw_longer_than_its_host_variable_is_cut_4_18_4_19_7_4`（run 和 Java），`tests/oracle` 的 `rawcut.cbl`（数据库和答案：run、编译和 Java）。
- 字节数少于定长 `RAW` 或 `LONG RAW` 宿主变量的 RAW 或文本（例如 VARCHAR2 列给出的）是点 `USQ070`，在所有级别拒绝，因为没有页面说明宿主变量其余部分得到什么（[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)；测试 `raw_shorter_than_a_fixed_raw_usq070` 和 `tests/oracle-refused` 的 `raw-shorter` 和 `raw-shorter-text`）。
- `VARRAW` 或 `LONG VARRAW`（`PIC X(n)` 或组）得到的字节少于其数据能容纳的字节时，得到这些字节，长度字段得到其个数（4-8），但没有页面说明数据的其余部分得到什么：这是点 `USQ078`（[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。`run` 把这些字节记为未知，使用它们的程序在那里结束；得到的字节以及作为输入宿主变量使用都是已知的。编译后的程序和 Java 拒绝该语句，因为它们不记录字段中部分字节的这种标记（测试 `varraw_rest_is_not_known_usq078_4_8`，`tests/oracle-refused` 的 `varraw-rest`）。
- 为宿主变量截断的值，其长度超过指示变量（2 字节整数）能容纳的范围时，指示变量为 -2（10.2，4-19、5-3），文本和 RAW 相同；2 字节整数能容纳、但指示变量的 PICTURE 容纳不了的长度，在宿主变量得到任何内容之前拒绝，对 COMP 是点 `USQ097`，`unguaranteed` 时接受（测试 `indicator_minus_2_where_the_length_is_too_large_4_19_5_3`，run 和 Java；在 Oracle Database Free 上为 `tests/oracle/indminus2.cbl`（LONG RAW）和 `indminus2-long.cbl`（LONG），后者是 CHARF，在 Java 中连接数据库时被拒绝，因为其 JDBC 驱动不绑定超过 32766 个字符的定长 CHAR，见 [java.md](../../translation/java.md)）。
- 长度字段为 0 的 `VARRAW` 组在块中绑定时不发送字节，Java 与 `run` 相同（6-8；测试 `an_empty_varraw_group_bound_in_a_block_4_8_6_8`）。

`EXEC SQL ARRAYLEN` 指定保存宿主表长度的宿主变量（G 6-12、6-13）：语句使用那么多元素，表更短时则更少。

- `EXECUTE ... USING` 中有一个宿主表带 `ARRAYLEN ... EXECUTE` 时，其中每个宿主变量都必须是这样的表或标量，否则程序有错，因为 Pro*COBOL 在预编译时报错（6-13）。
- PL/SQL 块（`EXEC SQL EXECUTE BEGIN ... END; END-EXEC`）中的宿主表整体传入，或按 ARRAYLEN 所说的元素个数传入，块只执行一次（6-11、6-12）：`with` 给出各元素，写作 `NAMES(1)`。
- 块或它调用的过程也可以把这样的表作为 OUT 或 IN OUT 交回，如 Sample Program 9（6-10、6-18 到 6-21）：`sets` 给出其元素，写作 `"NAMES(2)" = "X"`，没有给出的元素保持原值，块只赋值的表除外。`sets` 不能给出表本身，也不能给出超出传入范围的元素。
- 块只用 `:=`、`INTO` 或 `OUT` 给表的元素赋值而不读取任何元素时，`sets` 给出的最后一个元素之前、`sets` 没有给出的元素都返回 NULL，因为此时 Oracle 把表作为 OUT。
  - 有指示变量时其值为 -1，没有时是 ORA-01405。PL/SQL 解释器也一样。
  - 元素是调用的参数时，文本看不出参数的模式，所以 OUT 参数留下的 NULL 要由 `sets` 给出，写作 `"NAMES(1)" = { null = true }`。
  - 测试：`host_tables_which_a_block_only_gives_values_6_10`（run 和 Java）、`host_tables_which_a_block_only_gives_values_by_the_interpreter_6_10`，使用数据库的是 `a_host_table_which_a_block_only_gives_values_t0656`。

交回 NULL 的 PL/SQL 块或 `CALL`，在 `sets` 中写 `{ null = true }`，例如 `sets = { COMM = { null = true } }`。有 `[database]` 时也一样。

- 有指示变量时，宿主变量保持原样，指示变量得到 -1；交回值时则设为 0（G 6-2、6-9）。
- 没有指示变量时是 ORA-01405，SQLSTATE 22002，与 UNSAFE_NULL 无关，因为该选项“has no effect on host variables in an embedded PL/SQL block”（14-30）。该宿主变量保持原样。手册没有说明此时块的其他宿主变量得到什么，所以一个也不设置；程序在给它们赋值之前使用其中之一，就在使用处结束。

Pro*COBOL 只在 `VARCHAR=YES` 时把两个第 49 层数据项组成的组当作 VARCHAR；默认 `VARCHAR=NO` 时它是两个宿主变量组成的组。从 12.1 起，它的文本可以带 `JUSTIFIED`（[更早的版本](sqlca.md#justified-host-variables)）。`PIC N` 或 `PIC G` 的 VARCHAR 会被拒绝（G 4-21、14-31）。

`EXPLAIN PLAN`、`AUDIT`、`NOAUDIT`、`ANALYZE` 和 `COMMENT ON` 都会被解析；其中 AUDIT、NOAUDIT、ANALYZE 和 COMMENT 是数据定义语句，像其他数据定义语句一样在前后提交事务（SQL Language Reference 23，第 10 章）。

解释器和编译路径都有 `CALL "SQLGLM"` 和 `CALL "SQLGLS"` 这两个例程：

- `CALL "SQLGLM"` 给出最后一条带 `message` 的回答的消息全文（`SQLERRMC` 保存前 70 字节，`SQLERRML` 是它们的长度），按 MAX-SIZE 截断且最多 512 字节，在 MSG-TEXT 中补空格，长度放入 MSG-LENGTH。8.0.5 至 26 的 Programmer's Guide 没有给出超出 SQLERRMC 的消息格式；消息就是描述中的 `message`。
- `CALL "SQLGLS"` 给出最近解析的 SQL 语句的文本——PREPARE 后的预备语句文本，或 EXECUTE IMMEDIATE 和 EXECUTE 的动态语句文本——在 SQLSTM 中补空格，长度放入 STMLEN（没有语句或参数无效时为 0），SQLFC 放入 Table 8-8 的 SQL 功能码（CONNECT、COMMIT、FETCH、ROLLBACK 和 RELEASE 为 0）。
  - SQLSTM 得到 Pro\*COBOL 为该文本持有的字节，解释器、编译后的程序和 Java 相同。即源程序或动态 SQL 宿主变量的字节，属于 NLS_LANG 的字符集（12.2, 4-33；GUID-50BE1BB8），在字符之前截断；STMLEN 按字节计数。
  - 编码中有两种码位的字符保持源程序的码位（GUID-372A5104）：Shift_JIS 的 ≒ 为 X'8790' 时返回 X'8790'，而不是 JA16SJIS 的码位 X'81E0'。
  - 这些字节未知时拒绝（文本中同一字符有两种码位，或文本不是从文件读入的），但只在这样的字符落在给出的字节（STMLEN）之内时；它之前的字节照常给出。预备语句的码位保持到 EXECUTE 和 OPEN。
  - 以下也拒绝：描述没有给出 NLS_LANG 而文本含有 ASCII 以外的字符，以及 NLS_LANG 的字符集没有的字符（NLS_LANG 未设置时为 US7ASCII）。静态文本只有在宿主变量名不是 ASCII 时才会遇到：名字在 Pro\*COBOL 持有的文本中，但不在发给数据库的文本中。测试：`statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22`（Java 也运行）。
  - 测试：`sqlgls_gives_the_codes_of_the_source_8_16`（cobaltite-interp tests/sql/cases.rs，Java 也运行）；tests/compile/sql-oracle-sqlgls-sjis.cbl（cobaltite-cli，编译后与 `run` 相同）。

`CALL "SQLROWIDGET" USING context rowid` 把该运行时上下文中最后插入、更新或选取的行的 ROWID 放入通用 ROWID `rowid`（G 10.2, 4-27）。解释器、编译后的程序和 Java 都支持：

- ROWID 来自该语句的应答中的 `rowid`，有 `[database]` 时来自数据库。Oracle Database Free 23 在 `INSERT`、`UPDATE` 和 `DELETE` 之后给出 ROWID（最后一行的），在查询（即使是 `FOR UPDATE`）和 PL/SQL 块之后不给，所以有 `[database]` 时在这些语句之后调用会被拒绝。测试：crates/cobaltite-interp/tests/sql/cases.rs 的 `sqlrowidget_of_pro_cobol`、apps/cobaltite-cli/tests/compile/sql-oracle-rowid 和 tests/oracle/rowidget。
- 两个参数都必须已分配：上下文由 `CONTEXT ALLOCATE` 分配，ROWID 由 `ALLOCATE` 分配。否则拒绝，因为手册说必须分配，但没说不分配会怎样（4-27）。
- 拒绝：在没有找到行或以错误结束的语句之后调用，在应答没有 `rowid` 或数据库没有给出 ROWID 的语句之后调用，以及在该上下文中还没有这样的语句时调用。手册没说这时 SQLROWIDGET 给出什么。

<a id="sqlrowidget"></a>

`SQLROWIDGET` 的默认运行时上下文是空地址或 `BY VALUE` 的 0，在解释器和编译后的程序中可用；Java 拒绝。手册传递 `NULL`，或者 "If your compiler does not allow using the figurative constant NULL in a CALL statement" 时以 `BY VALUE` 传递 `S9(9) COMP VALUE 0` 的数据项（G 10.2，4-27；26ai，4.8.1）。

- `CALL "SQLROWIDGET" USING NULL rowid`，即手册的写法：只在允许 `NULL` 作为实参的方言中可用，即 GnuCOBOL，它为此传递空地址（[compatibility.md](../../dialects/compatibility/README.md#作为-call-实参的-null)）。Micro Focus、IBM、NetCOBOL、Hitachi、RM/COBOL、ISO 1985 和 cobc 的 `-std=cobol85` 拒绝它，各自给出页面。
- `CALL "SQLROWIDGET" USING BY VALUE NULL-CONTEXT BY REFERENCE rowid`，其中 `01 NULL-CONTEXT PIC S9(9) COMP VALUE ZERO`：在所有有 `BY VALUE` 的方言中可用。`BY VALUE` 传递其他值会被拒绝，因为手册只这样传递 0。
- `CALL "SQLROWIDGET" USING OMITTED rowid`：`OMITTED` 传递的正是 `NULL` 所代表的空地址："equivalent to passing a null address"（Micro Focus，HRLHLHPDF804）；被调用的程序看到参数的地址为 NULL（IBM，"Testing for OMITTED arguments"，Enterprise COBOL 6.4 Programming Guide，p. 567；RM/COBOL Language Reference Manual 第二版，p. 281；cobc 3.2 实测）。
- 以 `BY REFERENCE` 传递值为 0 的 `SQL-CONTEXT` 数据项（`CONTEXT FREE` 之后，E-15）仍是未分配的上下文，不是默认上下文：例程得到的是它的地址，而不是空地址。
- 没有 `VALUE` 的 `SQL-ROWID` 或其他句柄数据项，在指针初始为空的地方同样初始为空，例如 GnuCOBOL，它给没有 `VALUE` 的数据项一个初始值。
- Java 拒绝翻译以 `BY VALUE` 传递上下文的调用，以及任何带 `OMITTED` 或 `NULL` 的 `CALL`，因为 `CobolSql.sqllib` 还不知道实参是怎样传递的。
- 测试：crates/cobaltite-interp/tests/sql/cases.rs 的 `sqlrowidget_in_the_default_context_of_pro_cobol`（GnuCOBOL 用 `NULL`，IBM 和 Micro Focus 用 `OMITTED` 和 `BY VALUE` 的 0）；apps/cobaltite-cli/tests/compile/sql-oracle-rowid-null-gc（GnuCOBOL，`NULL`）和 sql-oracle-rowid-default（Micro Focus，`BY VALUE` 的 0 和 `OMITTED`），各带一个 `.shows`；以及使用 Oracle Database Free 的 tests/oracle/rowidget-default（IBM，`BY VALUE` 的 0）。

没有 `message` 时，以“no data found”结束的语句（SQLCODE +1403，MODE=ANSI 时为 +100）在 SQLERRMC 中得到 `ORA-01403: no data found`，SQLERRML 为其长度，回答和 `[database]` 都如此：

- SQLERRMC 保存“the message text for the error code stored in SQLCODE”（Programmer's Guide 12.2，8-9、8-13；8.0.5 和 26 相同）。
- 文本出自 Oracle Database Error Messages 8.0.5（15-111）、11.2（3-39）、12.2（68-47）和 21（72-59），各版相同。

以 `BEGIN` 或 `DECLARE` 开头的动态 SQL 文本是 PL/SQL 块：在 `PREPARE` 和 `EXECUTE ... USING` 中，宿主变量都在 USING 中，回答用 `sets` 传回输出宿主变量，名字可以用 USING 的宿主变量名或块中的占位符名；块中的表由其中的语句找出（G 9-22）。

以 `CALL` 开头的文本以同样方式传回值：[预编译的 CALL](databases.md#procobol-prepared-call)。文本含有只属于 SQL 的函数（如 `DECODE`）的 `CALL`，在数据库必须告知参数的地方在执行之前拒绝（使用 `plsql = "interpreter"` 时，`CALL` 会运行并给出 ORA-06550 PLS-00204，SQLCODE -6550）：把这个函数写成 PL/SQL，`DECODE` 写成 `CASE`。

<a id="procobol-groups-and-for"></a>

## Pro*COBOL 的集团项、指示变量和 FOR

集团项可以在 `SELECT` 和 `FETCH` 的 `INTO` 以及 `INSERT` 的 `VALUES` 中作为宿主变量，代表它的各个数据项（G 4-17）。`FOR :n` 限制处理宿主表的多少个元素（G 7-12、7-13）。

```cobol
01 EMP.
   05 EMP-ID     PIC S9(4) COMP.
   05 EMP-NAME   PIC X(10).
01 EMP-IND.
   05 EMP-ID-I   PIC S9(4) COMP.
   05 EMP-NAME-I PIC S9(4) COMP.
01 NAME-TAB.
   05 NAME-T     PIC X(10) OCCURS 3.
01 ONE-NAME      PIC X(10).
PROCEDURE DIVISION.
    MOVE 1 TO EMP-ID. MOVE "SMITH" TO EMP-NAME NAME-T(2).
    MOVE 0 TO EMP-ID-I EMP-NAME-I.
    EXEC SQL INSERT INTO STAFF VALUES (:EMP:EMP-IND) END-EXEC.
    EXEC SQL DELETE FROM STAFF WHERE ID = :EMP.EMP-ID END-EXEC.
    MOVE NAME-T(2) TO ONE-NAME.
    EXEC SQL UPDATE STAFF SET NAME = :ONE-NAME END-EXEC.
```

可以运行的写法：

- 集团项的指示变量是一个集团项（其数据项可以更少，对应前面的数据项），或一个基本指示变量表（G 4-20）。含有表的集团项，其指示变量是由指示变量表组成的集团项（G 7-4）。集团项表的指示变量是一个集团项表，或一个基本指示变量表（G 7-15、7-16）；后者在需要知道它属于哪一列的行是 [`USQ139`](../../unspecified-behaviour.md) 点。基本宿主表的更短基本指示变量表仍会被拒绝。
- `:V :I` 与 `:V:I` 相同，中间可以有空格或换行（G 2-5、4-19）。
- `FOR` 大于最小的表时，处理的元素数与该表相同（G E-24、E-35、E-42、E-65；`EXECUTE` 由 E-30 推断）。只有单个数据项时，只要该数大于 0，语句就执行一次（G E-30、E-34、E-41）。
- `FOR` 为 0 时什么也不执行（G 8.0.5，10-12）。此时 SQLCA 的内容是 `USQ138` 点：程序在查看它的地方结束。`FOR` 为 0 的 `OPEN` 在该语句处被拒绝，从 8.1 版起小于 0 的数也是如此（7-13）：请只在该数大于 0 时执行语句。
- 字面量 `FOR 25 INSERT` 从 8.1 版起可以运行，并给出 [`lint.sql.for-literal`](../lint.md)：7-13 称它不合法，而每个语句的语法中都有它（E-23、E-30、E-34、E-40）。在 8.0 版中被拒绝（8.0.5，10-12）。

下列写法以前用描述文件的应答可以运行，其中一些用数据库也可以；现在在程序运行之前被拒绝。消息中写明页码。

| 写法 | 消息中有 | 改写为 |
| --- | --- | --- |
| `WHERE`、`SET`、表达式、`USING`、`CALL`、`CONNECT`、`PREPARE FROM` 或块内调用中的集团项 | `a group is a host variable only in INTO of SELECT and FETCH and in VALUES of INSERT` | 它的数据项 `:G.K, :G.V`；集团项表则为每个数据项各用一个表；两个 49 级数据项则用选项 `VARCHAR=YES` |
| `RETURNING` 的 `INTO`、`MERGE` 的 `VALUES` 或块的语句中的集团项 | `USQ137` | 它的数据项，或 `--unspecified USQ137=unguaranteed` |
| `:G:I`，用单个数据项作集团项的指示变量 | `the indicator of a group is a group or a table of indicators` | 由指示变量组成的集团项 |
| 不是 `PIC S9(4) COMP`、`COMP-5` 或 `BINARY` 的指示变量 | `one is a signed integer of 2 bytes` | `PIC S9(4) COMP` |
| 块之外的 `:T(1)`、`:T(J)` 和 `:V(1:2)` | `has a subscript or is a part of an item` | 用 `MOVE` 移到没有 `OCCURS` 的数据项 |
| 单独使用集团项表中的数据项 `:TG.K` | `is an item of the table` | 整个表 `:TG`，或为每个数据项各用一个表 |
| 同上，而该表中还有表或集团项 | `which has a table or a group in it` | 用 `MOVE` 把元素送到不在其他表中的表，再使用它 |
| `PIC A` 数据项 | `a PIC A item cannot be a host variable` | `PIC X` |
| 编辑数据项 | `an edited item cannot be a host variable` | 与非编辑数据项之间用 `MOVE` 传送 |
| 带小数的二进制数据项 `PIC S9(4)V99 COMP` | `is an integer, without a scale` | `COMP-3` |
| `SELECT`、`CALL`、`EXECUTE IMMEDIATE` 或静态块之前的 `FOR` | `FOR cannot be used in a SELECT statement`、`FOR stands before`、`has no FOR` | 游标加 `FOR :n FETCH`；`PREPARE` 加 `FOR :n EXECUTE` |
| 查询的 `FOR :n OPEN`；预编译的查询在 `OPEN` 时拒绝 | `not for a query` | 不带 `FOR` 的 `OPEN` |
| 8.0 版：集团项表；`VALUES` 中与表并列的单个数据项 | `the release 8.0` | 为每个数据项各用一个表 |

有一种写法在使用数据库时结果不同：同一个宿主变量在一个语句中出现两次，其中一次带指示变量，例如 `UPDATE T SET A = :V:I, B = :V`，且 `I` 为 -1。

- 以前：`A` 和 `B` 都是 NULL，没有消息。
- 现在：`A` 是 NULL，`B` 是 `V` 的值，因为每次使用都有自己的指示变量（G 4-19）。
- 处理：如果两者都应为 NULL，两处都写指示变量，即 `A = :V:I, B = :V:I`。请检查这类语句已经存入的行。

测试：`groups_in_values_4_17_4_20`、`groups_and_indicators_which_are_refused_4_20_7_4_7_16`、`groups_elsewhere_4_17_pcb_00204`、`for_of_pro_cobol_7_12_7_13_e_30_e_42`、`for_of_pro_cobol_refused_7_12_7_13`、`no_host_variables_of_pro_cobol_4_13_4_16_7_3`、`indicators_after_a_blank_4_19`、`the_guide_of_groups_and_for`；使用数据库的是 tests/oracle/hostgroups 和 hostfor。

## 块给出的文本

PL/SQL 块或 CALL 给 VARCHAR 或 `PICX=VARCHAR2` 的 `PIC X` 的文本比它长时，文本被截断，不报错；指示变量得到整个文本的长度（Pro*COBOL Programmer's Guide 26，6.1.3.2 和 6.5.2；8.0.5 至 23 相同）。数据库、解释器和描述文件的答案都是如此，run、编译和 Java 也都一样。默认的 `PICX=CHARF` 的 `PIC X` 则是点 `USQ051`（[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。

使用 `PICX=VARCHAR2` 时：

```cobol
01 NAME PIC X(5).
01 I PIC S9(4) COMP-5.
    EXEC SQL EXECUTE
      BEGIN :NAME:I := 'abcdef'; END;
    END-EXEC.
```

`NAME` 为 `abcde`，`I` 为 6，SQLCODE 为 0。

**哪些程序需要处理。** 对列的截断，SQLWARN 和 SQLSTATE 01004 会报告；对这种截断，没有手册说明是否报告。在这样的块之后查看它们的程序会停止，消息中写明宿主变量：

- 消息为："a block or CALL which gave :NAME a longer text than it holds: … tells that it is cut with no exception and that the indicator gets its length, but not whether SQLWARN and SQLSTATE 01004 tell it"。
- `run`、编译后的程序和 Java 都在查看它们的位置停止。只在不会执行到的语句中写有它们的程序会继续执行。
- 用其存储的任何名字查看都算：SQLWARN0 至 SQLWARN7，SQLSTATE 或 SQLWARN 之下的数据项或条件名（88 层），以及用 REDEFINES 重定义它们的数据项。只移动或传递[整个 SQLCA](#整个-sqlca) 的程序会继续执行，编译后也一样。
- 这种停止没有代码，因此 `--unspecified` 不改变它。
- 涉及的程序：读取 SQLWARN 或 SQLSTATE，使用带动作的 WHENEVER SQLWARNING，或让 ORACA 在警告时保存语句文本（ORASTXTF 为 2）。
- 处理办法：改为读取指示变量（截断后大于 0），或把宿主变量定义得足够长。下一条 SQL 语句会重新设置 SQLWARN 和 SQLSTATE。

**PL/SQL 补了空格的 CHAR。** 宿主变量有指示变量时，8191 个字符以上、放得下的部分之后只有空格的文本予以拒绝，因为长度会是 Cobaltite 绑定的长度。请去掉指示变量，或把所需长度的 CHAR 变量赋给宿主变量。

测试：`crates/cobaltite-interp/tests/sql/cases.rs` 的 `blocks_which_give_back_a_text_too_long`（run 和 Java），`apps/cobaltite-cli/tests/compile.rs` 的 `a_text_cut_by_a_block_stops_a_compiled_program_which_looks_at_sqlwarn_6_1_3_2`，`apps/cobaltite-cli/tests/oracle` 的 `textblock.cbl`（数据库、解释器和答案），`tests/oracle-refused` 的 `text-block-warned`。

## Pro*COBOL 的伪类型

`SQL-CURSOR`、`SQL-CONTEXT`、`SQL-ROWID`、`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB` 和 `SQL-BFILE` 是 Pro*COBOL 的伪类型，用于没有 PICTURE 的宿主变量（G Table 4-6，4-12、4-25、6-23、12-6、13-5）。预编译器把它们换成什么，手册大多没有说明：`SQL-CURSOR` 变量「在 Pro*COBOL 生成的代码中实现为一个 COBOL 组项」（6-22），但没有给出它的字段；其余的是指向 `ALLOCATE` 所分配内存的句柄（E-7、E-37）。查过 8.0.5 到 26 的 Programmer's Guide、12.1 到 23 的 Release Notes、Precompilers 1.8 Programmer's Guide 和 Pro*COBOL 1.8 Supplement：没有哪个版本说得更多。这里把它们当作不透明的句柄：`SQL-CONTEXT` 占 4 字节，与手册示例中传给子程序、在子程序里重新声明为 `SQL-CONTEXT` 的 `S9(9) COMP` 项相同（12-5、12-6），并作为 9 位的带符号二进制数；其余的与方言的地址等长，并作为指针项，所以 COBOL 语句不对它们做运算，输入的描述也不会把值放入它们。

## Pro*COBOL 的句柄与运行时上下文

`ALLOCATE :v` 和 `FREE :v` 接受 `SQL-CURSOR`、`SQL-ROWID`、`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB` 或 `SQL-BFILE` 的宿主变量，`CONTEXT ALLOCATE :c` 和 `CONTEXT FREE :c` 接受 `SQL-CONTEXT` 的宿主变量（E-7、E-14、E-15、E-37、13-6）；其他类型的变量被拒绝。它们都不访问数据库，例外是有数据库时 `ALLOCATE` 的内部 LOB 在数据库上为空（见下）：`ALLOCATE` 把一个不为 0 的新句柄放入变量，`FREE` 把它交还。`CONTEXT FREE` 把空指针（0）放入变量（E-15）；`FREE` 不这样做，因为手册没有这样说。对没有分配或已经释放的句柄执行 `FREE` 会使运行停止，因为手册只说它必须已经分配（E-15、E-37）。定位器表的 `ALLOCATE` 和 `FREE` 作用于 `FOR :n` 所说的那么多个元素，没有 `FOR` 时作用于全部（13-6）。

`CONTEXT USE :c` 和 `CONTEXT USE DEFAULT` 像 `WHENEVER` 一样，作用于源代码中位于其后的可执行语句（12-6、E-15）。每个运行时上下文有自己的连接（12-7 的示例 1），因此这里也有自己的预编译语句、打开的游标和描述符：在一个上下文中打开的游标，在另一个上下文中不是打开的。在 `CONTEXT USE :c` 之后、而 `:c` 没有分配时执行语句，会使运行停止（12-6、E-15）。

其他 SQL 语句中的 `SQL-CONTEXT` 宿主变量会被拒绝：运行时上下文没有外部数据类型（4-12 的 Table 4-6），手册只在 `CONTEXT ALLOCATE`、`USE`、`FREE` 和 `CALL "SQLROWIDGET"` 中使用它（12-6、4-27、E-14、E-15）。测试：crates/cobaltite-interp/tests/sql/cases.rs 的 `handles_of_pro_cobol`。

`ENABLE THREADS` 需要预编译选项 THREADS=YES，否则被拒绝（E-27）。它必须执行一次，且在所有其他可执行语句之前（12-6、E-27）；第二次执行，或在其他语句之后执行，会使运行停止，因为手册没有说是哪个错误。THREADS=YES 时，除 `ENABLE THREADS`、`CONTEXT ALLOCATE` 和 `CONTEXT FREE` 外，每个可执行语句都必须位于某个上下文（不是 `DEFAULT`）的 `CONTEXT USE` 之后，否则像预编译器一样拒绝（12-5、14-29）。线程本身不在这里启动：启动线程的是 COBOL，不是 SQL。

## Pro*COBOL 的游标变量

`SQL-CURSOR` 的游标变量由 PL/SQL 块打开，可以直接用 `OPEN :cv FOR ...`，也可以通过块调用的存储过程（6-23、6-24）。块的回答在 `opens` 中按宿主变量的名称给出查询的行，该宿主变量必须已经分配：

```toml
[[sql]]
statement = "EXECUTE BEGIN demo_cur_pkg.open_emp_cur(..."
sqlcode = 0
[sql.opens]
EMP-CURSOR = [["ADAMS"], ["BLAKE"]]
```

打开已经打开的游标变量会重新打开它，与 PL/SQL 的 `OPEN ... FOR` 相同。`FETCH :cv INTO ...` 像游标的 `FETCH` 一样取下一行，或把后面几行取进表中：行数不够时给出 NOT FOUND，SQLERRD(3) 计入所有已取的行（6-24、8-6）；`FETCH` 本身的回答优先。它没有其他形式，也没有描述符（6-24）。`CLOSE :cv` 关闭它（6-25），`FREE :cv` 也关闭它。对未分配或未打开的游标变量执行 `FETCH` 会使运行停止，因为手册只说不能这样做（6-25）。`COMMIT` 或 `ROLLBACK` 之后的 `FETCH` 需要回答，因为游标变量是否仍然打开取决于它的查询，而 Pro*COBOL 看不到查询。动态 SQL 的 `USING` 中的游标变量被拒绝，动态 SQL 块的回答中的 `opens` 也被拒绝：「Cursor variables are not supported in dynamic SQL」（6-27）。

## Pro*COBOL 的 LOB

`SQL-BLOB`、`SQL-CLOB` 或 `SQL-NCLOB` 的定位器由 `ALLOCATE` 得到一个空的 LOB（13-5）；`SQL-BFILE` 的定位器在 `LOB FILE SET` 或某个语句给它文件之前没有文件（13-6）。NULL 是未初始化的定位器，不需要指示变量（13-8）。

- 把 LOB 取进这种宿主变量的语句，从它的回答中取值：CLOB 或 NCLOB 是文本，BLOB 是文本或 `{ hex = "..." }`，BFILE 是 `"directory/filename"`，在第一个 `/` 处分开。
- 反过来，`VALUES` 或 `WITH` 中的定位器给数据库的是 CLOB 的文本、BLOB 的字节的十六进制（每个字节两位大写数字）或 `directory/filename`，未初始化时为 NULL。
- `SQL-ROWID` 的宿主变量同样保存回答给它的文本。
- PL/SQL 块（包括动态 SQL 的块）通过其回答的 `sets` 设置定位器，作为 OUT 或 IN OUT 参数；手册规定经 LOB Buffering Subsystem 写过且未 flush 的定位器只能作为 IN 参数，这意味着定位器可以作为 OUT 参数（13-7）。这样的定位器，以及对启用了缓冲的定位器执行 `SELECT`，会使运行停止。

BFILE 的文件写在输入的描述中，按 `LOB FILE SET` 或 `BFILENAME` 给出的 `DIRECTORY` 别名和 `FILENAME` 查找，两者必须完全相同，大小写也要相同：

```toml
[[bfiles]]
directory = "LOB_DIR"
filename = "image.gif"
content = { hex = "474946383961" }  # 或文本
```

LOB 语句（13-8 到 13-19、E-42 到 E-50）不访问数据库就执行。数量和偏移量对 BLOB 和 BFILE 以字节计，对 CLOB 和 NCLOB 以字符计；偏移量从 1 开始，默认也是 1（13-7、13-8）：

- `READ` 从偏移量处读入缓冲区。缓冲区的长度是 `WITH LENGTH`，否则是宿主变量的长度、`VARCHAR` 的文本部分，或 `EXEC SQL VAR` 的长度字段之后的部分；字符按 UTF-8 放入，只放得下的那么多。数量为 0 或大于缓冲区时按轮询方式读：每个 `READ` 给出下一段，到达末尾的那一段给出 NOT FOUND（1403，或 MODE 规定的值），数量是这最后一段的长度（13-15、13-20）。一次读完时，只有偏移量在末尾之后才给出 NOT FOUND。定长缓冲区中的 CLOB 用空格补齐；BLOB 则保留缓冲区其余部分原样。BFILE 必须已由该定位器打开（13-16）。
- `WRITE` 把缓冲区写到偏移量处，带 `APPEND` 时写到末尾；如果位置在末尾之后，先填零字节或空格。`ONE`（默认）写入数量所指的部分，缓冲区必须有这么多；`FIRST`、`NEXT` 和 `LAST` 把每段接在上一段之后写入，`LAST` 把总数放进数量，总数不得少于 `FIRST` 的数量（13-17）。带偏移量的 `NEXT` 和 `LAST` 被拒绝，因为手册中那里没有偏移量。
- `COPY` 和 `LOAD FROM FILE` 到源的末尾就停止，不报错，空隙用零字节或空格填充（13-10、13-14）。`LOAD` 把文件的字节作为 AL16UTF16（大端的字节对，见下）不经转换放入 CLOB 或 NCLOB，多出的一个字节被丢弃；并像 `READ` 一样要求 BFILE 已由该定位器打开；手册没有对 `LOAD` 这样说。
- `ERASE` 用零字节或空格覆盖到末尾为止，并返回覆盖了多少（13-12）；`TRIM` 到比当前长度更长是错误（13-17）；`APPEND` 追加同一类型的 LOB（13-8）。
- `ASSIGN` 使两个定位器指向同一个 LOB 或文件（13-9）；BFILE 只对打开它的那个定位器是打开的（13-14）。
- `CREATE TEMPORARY` 给出一个空的临时 LOB，`FREE TEMPORARY` 释放它，并使定位器成为未初始化（13-10、13-13）。
- `OPEN` 以 READ ONLY（默认）或 READ WRITE 打开 LOB，`CLOSE` 关闭它；对内部 LOB 这属于 LOB 本身，对 BFILE 属于定位器（13-14）。同时最多打开 32 个 LOB 和 10 个 BFILE，后者是 `SESSION_MAX_OPEN_FILES` 的默认值。`FILE CLOSE ALL` 关闭所有 BFILE（13-12）。
- 有两个错误来自 DBMS_LOB：这些语句是其例程的“functional equivalent”（13-4，Table 13-1），与连接数据库时相同。
  - 以数量 0 执行 `LOAD FROM FILE` 和 `COPY` 给出 ORA-21560，不改变任何内容：LOADFROMFILE 和 COPY 只接受 1 以上的数量（PL/SQL Packages and Types Reference 19，DBMS_LOB，GUID-25F5EE35、GUID-092C14BA、GUID-4D20E628）。在 Oracle Database Free 23.26.4 上实测，它先于以下错误：BFILE 未打开或其文件不存在、行未加锁、LOB 以 READ ONLY 打开；所以应答在这些情况下也给出它，而数量更大时应答拒绝。`ALLOCATE` 给出的空 LOB 仍是 `USQ004`。
  - 在没有打开过任何 BFILE 的会话中，`FILE CLOSE ALL` 给出 ORA-22289：FILECLOSEALL 在“No file has been opened in the session”时引发 UNOPENED_FILE（GUID-027FBE8C、GUID-35960696）。在 Oracle Database Free 23.26.4 上实测：一旦打开过一个 BFILE，即使之后关闭了它或 OPEN 失败，也不再报错，直到 CONNECT 开始另一个会话。REQUEST BEGIN 可能替换连接（26，5.10），之后若该会话中打开过 BFILE，则拒绝该语句，因为会话是否延续只有数据库知道。带 RELEASE 的 COMMIT 或 ROLLBACK 会注销（10.2，3-11），此后到 CONNECT 之前它和所有需要会话的语句一样属于点 `USQ067`（[未规定行为](../../unspecified-behaviour.md#exec-sql-的点)）。
  - 消息文本是 Oracle Database Free 23.26.4 在 NLS_LANG 为 AMERICAN 时给出的："ORA-21560: argument at position 3 is null, invalid, or out of range" 和 "ORA-22289: cannot perform FILECLOSEALL operation on an unopened file or LOB"。NLS_LANG 为其他语言时文本未知，语句被拒绝。
  - 测试：`lob_errors_of_dbms_lob` 和 `lob_amount_zero`（解释器与 Java）和 `lob_points_measured_usq006_usq007_usq008`（tests/oracle.rs：数据库、应答与 Java 一致）。
- Database Error Messages 连同原因给出的错误，应答与数据库相同：
  - 对取得它的语句没有给其行加锁的表的 LOB 执行 `OPEN ... READ WRITE`，在尚未开始事务时给出 ORA-22292（Database Error Messages 19，84-11；10.2，14-43）。
  - 在 Oracle Database Free 23.26.4 上实测，这样的事务是修改过或锁定过某行的事务：在 UPDATE 某行或 SELECT ... FOR UPDATE 之后（其他行也一样）OPEN READ WRITE 成功；没有事务时，以及在 SAVEPOINT、没有更新任何行的 UPDATE、失败的 INSERT、LOCK TABLE、SET TRANSACTION READ ONLY 或数据定义语句之后，给出 ORA-22292。它先于已打开 LOB 的 ORA-22293（`USQ007`）。临时 LOB 没有事务也能以 READ WRITE 打开。
  - 所以，自事务结束以来没有可能锁行的语句时，应答给出 ORA-22292；有这样的语句之后，在所有级别拒绝，因为是否锁了行只有数据库知道。REQUEST BEGIN 除非替换连接，否则事务继续（26，5.10），所以它也属于这样的语句；REQUEST END 回滚。
  - 消息文本是 "ORA-22292: cannot open a LOB in read/write mode without a transaction"；NLS_LANG 为其他语言时语句被拒绝。
  - 测试：`lob_open_read_write_without_transaction`（解释器与 Java）和 `lob_open_read_write_without_transaction_84_11`（tests/oracle.rs）。
  - 从源末尾之后的偏移量执行 `COPY` 和 `LOAD FROM FILE` 给出 ORA-22994（Database Error Messages 19，84-38），不改变任何内容。手册只说复制中途到达源的末尾不是错误（13-10、13-14），这一点不变：剩余部分照常复制。
  - 在 Oracle Database Free 23.26.4 上实测：`COPY` 接受空源的偏移量 1，不复制任何内容，也不在目标末尾之后写填充；`LOAD FROM FILE` 对空文件的偏移量 1 也给出 ORA-22994。`COPY` 在目标以 READ ONLY 打开或行未加锁（`USQ060`、`USQ061`）之后给出它；`LOAD FROM FILE` 在这两者之前、在以 READ ONLY 打开的临时目标（`USQ062`）和未打开的 BFILE（`USQ008`）之后给出它。
  - 消息文本是 "ORA-22994: source offset is beyond the end of the source LOB"；NLS_LANG 为其他语言时语句被拒绝。连接数据库时，`COPY` 原样发送，没有剩余时 `LOAD FROM FILE` 以所要求的数量发送，所以由数据库给出这些错误。
  - 测试：`lob_after_the_end_of_the_source`（解释器与 Java）和 `lob_copy_and_load_after_the_end_84_38`（tests/oracle.rs）。
- `DESCRIBE` 把各属性放入对应的宿主变量，SQLERRD(3) 给出个数（13-18、13-19）。`DIRECTORY` 和 `FILENAME` 被截断以适应宿主变量，此时其指示变量得到原来的长度。`CHUNKSIZE` 被拒绝，因为它由数据库决定。
- `ENABLE BUFFERING`、`DISABLE BUFFERING` 和 `FLUSH BUFFER` 记录是否启用了缓冲；写入立即生效，但与 LOB Buffering Subsystem 一样，对这种定位器执行 `ASSIGN`、`READ`、`WRITE` 以外的语句、写到末尾之后、在 `FLUSH` 之前 `DISABLE BUFFERING` 以及在 `FLUSH` 之前 `COMMIT` 都被拒绝（13-7、13-11）。

手册称为错误、但没有说是哪个错误的，会使运行停止：

- 未初始化的 LOB 或 BFILE；未分配的定位器；
- `APPEND`、`ASSIGN` 和 `COPY` 中类型不同；
- 只用于内部 LOB 的地方用了 BFILE，或反之；
- 写入以 READ ONLY 打开的 LOB 或写入 BFILE；
- 关闭没有打开的东西；
- LOB 打开时 `COMMIT`（13-9）；
- 一个语句中混用不同数据库的定位器（13-7）；
- 使用在另一个连接或另一个运行时上下文中取得的定位器，作为 `INSERT`、`UPDATE` 或查询的宿主变量时也一样（13-3、13-7），使用数据库时同样拒绝；
- 超过 4 GB 的数量或偏移量（13-7）。

手册没有说明的情况也使运行停止：

- 修改 `ALLOCATE` 给出的、不属于任何表的空 LOB；
- 修改其行没有被锁定的表中的 LOB（锁定由 `FOR UPDATE`，或由给出它的 `RETURNING` 所在的 `INSERT` 或 `UPDATE` 完成，13-5）；
- 在其事务由 `COMMIT`、`ROLLBACK` 或数据定义语句结束之后使用表中 LOB 的定位器（13-3）；
- 打开已经打开的东西。

`ROLLBACK` 丢弃打开着的 LOB（13-9）。

这些规则只针对一个连接的事务。`CONTEXT USE` 的每个运行时上下文都有自己的连接（12-6、12-7），`AT` 的每个名字也各有一个连接：其他上下文或连接的 `COMMIT`、`ROLLBACK` 或数据定义语句，不影响这里的 LOB、它的打开状态和定位器。

**受影响的程序：** 在多个上下文或连接中使用 LOB、并用应答运行的程序。

- 以前的版本中，只要别处有 LOB 打开着或没有 `FLUSH`，`COMMIT` 就会停止；在另一个上下文中 `COMMIT` 之后，定位器也会被拒绝。现在这些程序可以运行。
- 以前的版本中，`ROLLBACK` 会把别处打开着的 LOB 也关闭，所以那里后来的 `COMMIT` 可以执行。现在 LOB 仍是打开的，`COMMIT` 会停止：请在 `COMMIT` 之前关闭它（13-9）。
- 以前的版本中，语句可以读取另一个连接的定位器。现在会停止，消息中有 "has a locator which was got at the connection DB1, and the statement is at the default connection"：请给该语句写上取得定位器的语句的 `AT`，或者用 `CONTEXT USE` 切换到它的上下文。使用数据库时也一样。
- 以前的版本中，使用数据库时不检查一个语句里的两个定位器是否来自不同的连接或上下文。现在会停止，消息中有 "as its locators are of different databases"，与使用应答时相同：请在同一个连接上取得两个定位器。

给定位器一个新 LOB 的语句（`SELECT INTO`、`CREATE TEMPORARY`、`FILE SET`）可以在任何连接上执行。`ASSIGN` 的两个定位器必须属于同一个连接（13-7）：如果目标原来持有另一个连接的 LOB，请先 `FREE` 再 `ALLOCATE`。PL/SQL 块和 `CALL` 可能会设置定位器，因此不检查其中的定位器。

测试：`a_transaction_of_another_session_leaves_the_lobs_13_3_13_7_13_9_12_6`、`a_locator_of_another_session_is_refused_13_3_13_7`，以及使用数据库的 `PST330`、`PST331` 和 `PST345`。

## Pro*COBOL 的 COMMIT

`COMMIT` 的 `COMMENT 'text'` 和 `FORCE 'text' [, integer]` 是二选一，`RELEASE` 写在 `COMMIT [WORK]` 或 `COMMENT` 之后，不在 `FORCE` 之后（G E-11）：
`COMMIT [WORK] [COMMENT 'text' [RELEASE] | FORCE 'text' [, integer] | RELEASE]`。
带 `COMMENT` 的 `COMMIT` 与普通 `COMMIT` 一样结束当前事务；`COMMIT FORCE` 只提交处于 in-doubt 状态的那个事务，不影响当前事务，所以不会关闭 FOR UPDATE 的游标（G 3-17、E-11）。

## DESCRIBE

只填写 Db2 的 `SQLDA`，并带有列名：

```toml
[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"   # or "DESCRIBE S1 ..."
columns = [{ name = "NAME", type = 448, length = 20, ccsid = 37 }, { name = "PRICE", type = 485, length = [7, 2] }]
```

`type` 和 `length` 是 `SQLTYPE` 和 `SQLLEN`，对十进制数是精度和小数位数。不是查询的语句有 `columns = []`。带 `columns` 的条目只用于 `DESCRIBE`，所以 `OPEN` 需要另一个带 `rows` 的条目。如果 `SQLN` 小于列数，只有 `SQLD` 说明这一点；如果数据库会这样做，请加上 `sqlcode = 236`。字符或图形字符的列（`SQLTYPE` 448 到 473）需要其 `ccsid`，它放入 `SQLDATA` 的最后两个字节；对 `FOR BIT DATA` 为 65535。大对象被拒绝（报错）。带描述符的 `OPEN`、`FETCH` 和 `EXECUTE` 需要作为指针的 `SQLDATA` 和 `SQLIND`。长 8 字节、以 `X'0000'` 开头、第 5 和第 6 字节为标志 `X'0001'` 的 `SQLNAME` 描述一个宿主变量数组，第 7 和第 8 字节是其元素个数：行集的 `FETCH` 需要它们，单行的 `FETCH` 填入第一个元素，`EXECUTE ... FOR n ROWS` 从每个数组取 `n` 个。此时最后一个 `SQLVAR` 用于行数，带标志 `X'0002'`。小端规则下那里的整数、长度和指示变量的字节顺序见 [openesql.md](openesql.md#sqlda-order-of-bytes)，也适用于 Db2。

## Pro*COBOL 的描述符

使用 `--precompiler-option DYNAMIC=ANSI`（或 `MODE=ANSI`）时，Pro*COBOL 自行保存 ANSI 动态 SQL 的描述符（Pro\*COBOL Programmer's Guide 10.2，第 10 章）。没有该选项时它们会被拒绝。

- 接受：`ALLOCATE`、`DEALLOCATE`、`SET` 和 `GET DESCRIPTOR`，`DESCRIBE INPUT | OUTPUT ... USING [SQL] DESCRIPTOR`，以及 `EXECUTE` 和 `OPEN` 的 `USING [SQL] DESCRIPTOR`，以及 `FETCH`、`EXECUTE` 和 `OPEN` 的 `INTO [SQL] DESCRIPTOR`。
- `EXECUTE` 和 `OPEN` 的 `INTO DESCRIPTOR` 用于 `RETURNING` 的宿主变量（10-17、10-18）：见 [RETURNING 放入描述符](#returning-放入描述符)。
- 描述符在程序运行期间一直存在；`GLOBAL` 的对所有文件可见，`LOCAL` 的（默认）只对分配它的文件可见。

`DESCRIBE OUTPUT` 需要带 `columns` 的回答，每一列写明数据库对该列的说明：

```toml
[[sql]]
statement = "DESCRIBE OUTPUT S1 ..."
columns = [
  { name = "ENAME", oracle-type = 1, oracle-length = 10, nullable = 1 },
  { name = "EMPNO", oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 0 },
]
```

`oracle-type` 是数据库给出的类型码：`TYPE_CODE=ORACLE` 时为 Oracle 类型，`TYPE_CODE=ANSI` 时为 Table 10-1 的 ANSI 码或 Oracle 码的相反数。`oracle-length` 是 `LENGTH`，NCHAR 时按字符计，其余按字节计。其余为可选项：

- `precision`、`scale`；
- `nullable`（列可以为 NULL 时为 1）；
- `octet-length`、`internal-length`、`character-set`；
- `national-character`（NCHAR 或 NVARCHAR2 为 2，字符列为 1，其余为 0）。

一列要么写 Db2 的 `type` 和 `length`，要么写这些，不能都写。`DESCRIBE INPUT` 给出 `COUNT` 和绑定变量的名字，即语句文本中的写法。

项的 DATA 按其 TYPE 转换，代码见 Table 11-2（11-12）：`TYPE_CODE=ORACLE` 时用这些代码，`TYPE_CODE=ANSI` 时用 Table 10-1（10-3）的代码或 Oracle 代码的相反数。按值语义时，TYPE 必须在 DATA 之前设置。对 `PIC X(n)` 的宿主变量，与 `EXEC SQL VAR` 给出的相同（4-6 到 4-8）：

- VARCHAR（9）和 VARRAW（15）在数据前有 2 字节的长度字段；
- LONG VARCHAR（94）和 LONG VARRAW（95）有 4 字节的；
- 这个长度字段按机器的字节序存放，与 SQLLIB 的读写相同（19c，F.1.2，GUID-5EBBE48C），也与 `EXEC SQL VAR` 相同（见“Pro*COBOL 的 EXEC SQL VAR 与 ARRAYLEN”）：IBM 规则下高位字节在前，Micro Focus 规则下低位字节在前；DATA 与 REF DATA、发送与取回、以及 GET DESCRIPTOR 都如此。测试：`ansi_dynamic_length_fields_in_the_order_of_the_machine_guid_5ebbe48c`（sql/cases.rs，Java 运行时也运行），以及连接数据库的 `apps/cobaltite-cli/tests/oracle/ansivarmf.cbl`；
- RAW（23）和 LONG RAW（24）则是原样的字节；
- NUMBER（2）是 Oracle 内部格式的字节（4-7），与 `EXEC SQL VAR ... IS NUMBER` 相同：Table 11-2 给它的是 `PIC X(n)`。

VARCHAR2（1）在任何 MODE 下都可用于 `PIC X(n)`。Table 11-2 说的是每个代码对应哪种 COBOL 数据类型（“PIC X(n) when MODE=ANSI”是本身就是 VARCHAR2 的那种），而不是可以设置哪些代码：“you must set the type to be the external type of your host variable”（10-12）。Sample Program 12 只用 DYNAMIC=ANSI，对 `PIC X(80)` 设置 1（10-22 到 10-25），Method 4 的示例也转换成 1（11-16）。8.1.5 到 26 的各版指南表格和示例相同；8.0.5 没有 ANSI 动态 SQL。

输出项在 `FETCH` 之前只需要 TYPE 和 LENGTH，可以设置，也可以来自 `DESCRIBE OUTPUT`。没有 DATA 时，`FETCH` 按 TYPE 和 LENGTH 把每个值保存在项中，`GET DESCRIPTOR ... DATA` 像放入任何宿主变量一样把它复制到自己的宿主变量：对 `PIC X` 数字变成字符，放不下时截断并设置 `SQLWARN1`。指南说输出要“before doing a FETCH”设置，并且“After the FETCH of the output descriptor, use GET DESCRIPTOR to access the returned data”（10-4）；ANSI 的值语义“makes a copy”，只有 `REF DATA` 不是这样（10-5）。Sample Program 12 就是这样做的（10-24、10-25），8.1.5 到 26 的各版指南都一样。

只有没有指示变量的宿主变量得到 NULL 时才是错误（10-12、10-13）：

- `FETCH` 把 NULL 保存在项中，返回 0；之后没有 INDICATOR 的 `GET DESCRIPTOR ... DATA` 得到 ORA-01405，SQLSTATE 22002，有 INDICATOR 时得到 0 和 -1；
- 使用 `REF DATA` 时，`FETCH` 直接把它放入宿主变量，所以没有 `REF INDICATOR` 时 `FETCH` 得到 ORA-01405（10-6、5-4）；
- 测试：`a_null_of_a_descriptor_is_of_get_10_13`。

`REF DATA`、`REF INDICATOR` 和 `REF RETURNED_LENGTH` 保存宿主变量的地址：“Reference semantics uses the addresses of your host variables”（10-6）。

- 保存的是 `SET` 时的地址。对于参数，它就是这次 `CALL` 的实参，即使该 `CALL` 已经结束，或之后的 `CALL` 给出别的实参。`SET` 之后的 `SET ADDRESS OF` 不会移动它。
- 输入项发送的是语句执行时宿主变量中的值。没有 `REF` 的 `DATA` 和 `INDICATOR` 发送的是 `SET` 时的值。
- 如果存储已经不存在，程序在 `FETCH`、`EXECUTE` 或 `OPEN` 处停止：`CANCEL` 之后；对于 LOCAL-STORAGE 和 `BY CONTENT` 的实参，则是调用结束之后。没有任何页说明这样的地址会得到什么。
- 对 Micro Focus 参数化节的参数（`PERFORM S(REFERENCE X)`）使用 `REF` 时，Java 翻译会拒绝：Java 只在该 `PERFORM` 期间让参数与实参共用存储。`run` 保存实参的地址。测试：`ref_of_a_section_parameter_10_6`（run）、`ref_of_a_section_parameter_is_refused_in_java_10_6`。
- 测试（run、编译后的程序和 Java）：`ref_of_a_descriptor_keeps_an_address_10_6`。

描述符的数字（COUNT、`VALUE` 的编号、TYPE、LENGTH 等）放在 `PIC S9(9)` 或 `PIC S9(4)` 中，指示变量和 RETURNED_LENGTH 放在 `PIC S9(4)` 中，都可以是 COMP 或 COMP-5：

- 手册写的是 COMP（10-4、10-5）；Table 4-6（4-12）把 COMP-5 作为 "byte-swapped integer" 与它并列，COMP-5=yes（Getting Started for Windows 10.2，2-2）或 MAKESYN "COMP-5" = "COMP"（19c，F.1.2，GUID-5EBBE48C）也会把 COMP 变成 COMP-5；
- 没有符号的数据项会被拒绝，因为 "Only signed numbers (PIC S...) are allowed"（4-13，注 4）；其他用法或大小也会被拒绝；接受这类数据项的 readme 说的是存放数据的宿主变量，而不是描述符的数字，指南给出的后者的声明都有符号（10-4、10-5）；
- 测试 `ansi_numbers_in_comp5_10_4_4_12_f_1_2`（run 和 Java；按 IBM 和 Micro Focus 的规则，以及使用 MAKESYN 时）；用于 Oracle 数据库的是 `tests/oracle/ansivarmf.cbl`。

项的指示变量遵循普通指示变量的规则（10-12；其宿主变量为 `PIC S9(4) COMP`，10-4），`REF INDICATOR` 和 `GET DESCRIPTOR ... = INDICATOR` 相同：

- 值被截断时，指示变量为该值的长度；长度超过 2 字节整数的范围时为 -2（4-19、5-3）；
- 没有 DATA 的项，其 LENGTH、截断、指示变量和 RETURNED_LENGTH 用同一单位计算：“In characters for NCHAR, and otherwise in bytes”（10-12）。NATIONAL_CHARACTER 为 2 的项按 UTF-16 字符计算，字符项按 NLS_LANG 字符集的字节计算，RAW 类型的项按原样的字节计算；
- 对于字符项，如果描述文件中的文本含有非 ASCII 字符而描述文件没有给出 NLS_LANG，`FETCH` 会拒绝，因为无法得知其字节；即使程序从不读取该项或只读取其指示变量，也同样拒绝；
- 对 NATIONAL_CHARACTER 为 2 且没有 DATA 的项，RETURNED_OCTET_LENGTH 被拒绝（点 `USQ093`），因为指南没有说明按哪种字符集计算字节；
- 2 字节整数能容纳、但 `REF INDICATOR` 的 PICTURE 容纳不了的长度，在宿主变量得到任何内容之前拒绝；
- `REF DATA` 与 `REF INDICATOR` 一起使用时，就是带指示变量的宿主变量，因此在 MODE=ORACLE 下截断也不是错误；
- 测试 `indicator_minus_2_in_ansi_descriptors_10_12_10_13_4_19_5_3` 和 `ansi_items_count_in_characters_or_bytes_10_12_4_20_4_7`（run 和 Java）；用于 Oracle 数据库的是 `tests/oracle/indminus2-ansi.cbl` 和 `tests/oracle/ansinchar.cbl`，用于 JA16SJIS 的是 `tests/oracle-sjis/indminus2-ansi-82a0.cbl` 和 `ansinchar-82a0.cbl`。

以下内容会被拒绝，因为手册没有说明：

- VARNUM（6）和 DATE（12），它们的 Oracle 内部格式没有对应的 COBOL 数据类型（Table 4-3，4-4）；以及 ANSI 类型 NUMERIC、SMALLINT、REAL、DOUBLE PRECISION、DATE 和 CHARACTER VARYING，因为手册没有说它们对应哪种 COBOL 数据类型；
- `TYPE_CODE=ANSI` 时没有值的 LENGTH（手册中没有默认长度）；VARCHAR2（1）和 LONG（8）以外的 RETURNED_LENGTH，因为它「对定长字符类型未定义」（10-12、10-19）；`PIC S9(9) COMP` 的 RETURNED_LENGTH，10-4 不允许而 10-6 的示例用了它；
- 运行时错误是什么：n 大于 COUNT 但不大于 WITH MAX 的 SET VALUE n，COUNT 不等于绑定变量个数的描述符用于 OPEN 或 EXECUTE，以及语句有绑定变量却没有 USING 的 OPEN（10-18）。Table 8-4 有「07008 invalid descriptor count」和「07009 invalid descriptor index」，但没有说哪些语句给出它们。
  - 查过 8.1.5 到 26 各版 Programmer's Guide（第 10 章、附录 E、Table 8-4）、Release Notes 12.1 到 23、Getting Started 8.1.6 到 10.2、Pro\*COBOL Supplement 和 Pro\*C/C++ Programmer's Guide 1.8，以及 SQL Language Reference 19、23 和 26；

`FETCH ... USING DESCRIPTOR` 按 `INTO DESCRIPTOR` 处理：10-7 的示例写 USING，10-19 的语法写 INTO。

### 描述符的错误

这些语句以 SQLCODE 和 SQLERRMC 中的错误结束，`WHENEVER SQLERROR` 能看到，并且什么也不做（Database Error Messages 19，154-7）。Table 8-4 中没有它们的 SQLSTATE。

| SQLCODE | 何时 | 示例 |
| --- | --- | --- |
| -2145 | 描述符没有分配，或者已经释放：SET、GET、DESCRIBE、USING、INTO、DEALLOCATE。同名的 `LOCAL` 和 `GLOBAL` 描述符是两个 | `PST108`、`PST251`、`PST252` |
| -2146 | 对已分配的描述符执行 ALLOCATE | `PST102`、`PST253` |
| -2147 | SET VALUE n 的 n 小于 1 或大于 WITH MAX；GET VALUE n 的 n 小于 1 | `PST110`、`PST111`、`PST254` |
| -2148 | SET COUNT 小于 1 或大于 WITH MAX | `PST112`、`PST113`、`PST255` |
| -2150 | LENGTH = 0 的 SET | `PST258` |

GET VALUE n 的 n 大于 COUNT 而不超过 WITH MAX 时是“未找到数据”，即 1403 或 100（10-11）。大于 WITH MAX 时没有定论：SQL-02147 也适用于 GET，但这个数同时大于 COUNT，没有页面说明以哪个为准。程序在那里停止（`USQ124`，`PST254`）；用 `--unspecified USQ124=unguaranteed` 时得到“未找到数据”，并给出警告（`PST263`）。示例是 `apps/cobaltite-cli/tests/oracle-statements/` 的程序；测试 `errors_of_descriptors_sql_02145_to_02150`。

DESCRIBE INPUT 或 OUTPUT 的项数多于 WITH MAX（它的描述符需 Pro\*COBOL 的 `--precompiler-option DYNAMIC=ANSI`）是点 `USQ161`：Sample Program 12（10-22 至 10-23）在两者之后都读取小于 0 的 `COUNT`，而 SQL-02149（Database Error Messages 19，154-7）只说输出项（或列）。默认时程序停在 `DESCRIBE`，描述符保留原有的 `COUNT` 和项。用 `--unspecified USQ161=unguaranteed` 时语句以 SQLCODE 0、SQLSTATE 00000、`COUNT` 为项数的负数且没有项结束，并给出警告；此后 `COUNT` 小于 0 的 `FETCH ... INTO DESCRIPTOR` 什么也不存入，并按 FETCH 本身结束。

### RETURNING 放入描述符

`EXECUTE` 和 `OPEN` 的 `INTO` 描述符的各项，依次是 INSERT、UPDATE 或 DELETE 的 `RETURNING` 的宿主变量（10-17、10-18）。每一项都要用 `REF DATA` 给出宿主变量（10-14）。

```cobol
           EXEC SQL SET DESCRIPTOR 'out' VALUE 1 REF DATA = :RET
             END-EXEC.
           EXEC SQL EXECUTE S USING DESCRIPTOR 'in' INTO DESCRIPTOR
             'out' END-EXEC.
```

- 没有行时是 NOT FOUND，宿主变量保持原值；NULL 在 `REF INDICATOR` 中为 -1（`PST243`、`PST244`）。
- 在语句运行处、执行之前拒绝：COUNT 不等于这些宿主变量的个数（`USQ041`），没有 `REF DATA` 的项，语句没有 RETURNING 却有 `INTO`，以及有 RETURNING 却没有 `INTO`（`PST246` 至 `PST249`）。
- 尚不支持：`FOR n`（10-14 的示例），以及 `REF DATA` 中的 LOB 或其他句柄。多于一行时拒绝，与静态的 RETURNING 相同（`PST250`）。
- 测试：`PST105`、`PST241` 至 `PST245`（使用数据库的 run、编译和 Java），`returning_into_descriptor_10_17_10_18`。

### Method 4 的 SQLDA

Oracle 动态 SQL Method 4 的 SQLDA 是程序自身声明的一个组项，名字不带冒号和引号（Pro\*COBOL Programmer's Guide 10.2，第 11 章）：

- `DESCRIBE [SELECT LIST FOR] statement INTO group` 和 `DESCRIBE BIND VARIABLES FOR statement INTO group`；
- `OPEN`、`EXECUTE` 和 `FETCH` 的 `USING DESCRIPTOR group`。

这些语句的数据从哪里来：

- `DESCRIBE BIND VARIABLES FOR` 从已准备语句的文本中取得占位符的名字，所以不需要回答。
- `DESCRIBE SELECT LIST FOR` 需要带 `columns` 的回答，与 `DESCRIBE OUTPUT` 相同；对 SQLDA 而言 `nullable` 是必需的，NUMBER 列还需要 `precision` 和 `scale`。
- `OPEN` 和 `EXECUTE ... USING DESCRIPTOR` 从 SQLDA 指向的缓冲区读取绑定变量的值，并按语句文本中的名字匹配回答。
- `FETCH ... USING DESCRIPTOR` 按 SQLDA 给出的类型和长度把各行放入这些缓冲区。

缓冲区，按外部数据类型：

- NUMBER (2)、FLOAT (4)、VARNUM (6)、VARCHAR (9)、ROWID (11)、DATE (12)、VARRAW (15)、RAW (23)、LONG RAW (24)、LONG VARCHAR (94) 和 LONG VARRAW (95) 的缓冲区，格式与 EXEC SQL VAR 给出的相同（11-12 的 Table 11-2 为此指向第 4 章），VARCHAR 等的长度字段在缓冲区之内；这个长度字段按机器的字节序存放，与 EXEC SQL VAR 相同（见下文）。所以未经强制转换的 NUMBER 列按 Oracle 的内部格式取出（11-14）。
- DECIMAL (7) 需要转换格式串：SELDFMT 或 BNDDFMT 中的地址处放 `PP.+SS` 或 `PP.-SS`，长度在 SELDFMTL 或 BNDDFMTL，给出精度和小数位数（11-7、11-8）。格式串只对它读取，因为手册说格式串只用于压缩十进制，负的小数位数会被拒绝。
- 被拒绝：STRING (5) 和 CHARZ (97)，因为 Table 11-2 说它们只用于 EXEC SQL VAR；UNSIGNED (68)，因为该表写明不支持；DISPLAY (91)，因为 SQLDA 中没有它的小数位数。

Method 4 在这里的其他做法：

- SQLDA 按字段名找到（11-4 至 11-10）：SQLDNUM、SQLDFND，以及一张 OCCURS 的表（SELDVAR 或 BNDDVAR），含 SELD*/BNDD* 的 V、FMT、VLN、FMTL、VTYP、I、H-VNAME、H-MAX-VNAMEL、H-CUR-VNAMEL，可选 I-VNAME、I-MAX-VNAMEL 和 I-CUR-VNAMEL。SELDFCLP/BNDDFCLP 和 SELDFCRCP/BNDDFCRCP（保留，为零，11-10）不看。`DESCRIBE statement INTO group` 即 `DESCRIBE SELECT LIST FOR`（11-17）。
- `CALL "SQLADR"` 把 BUFFER 的地址存入 ADDRESS（11-10）；`CALL "SQLPRC"` 和 `CALL "SQLPR2"` 从长度中取出精度和小数位数（11-14、11-15）；`CALL "SQLNUL"` 清除数据类型码的最高位并给出 NULL 状态（11-15）。它们与 SQLDA 一样，在解释器和编译后的程序中都可用。
- DESCRIBE BIND VARIABLES FOR 设置 SQLDFND（多于 SQLDNUM 时为负数，11-5）、占位符的名字及其长度（指示变量的名字也一样，写作 `:NAME:IND`），并把数据类型码设为零（11-11）。`?` 占位符的名字手册没有说，这里写 `?`。比 MAX-VNAMEL 长的名字截断到缓冲区长度：缓冲区存放名字的前 MAX-VNAMEL 个字节（Pro\*C/C++ Programmer's Guide 19，15.3.8、15.3.11；与 Pro\*COBOL Programmer's Guide 10.2，11-9、11-10 是同一个 SQLDA；指示变量名和 BNDDI-MAX-VNAMEL 也一样）。长度表取所存内容在 NLS_LANG 字符集中的完整字符数（15.3.9、15.3.12；11-10、11-11）：能放下的名字 `あ`（JA16SJIS 的 X'82A0'）放入 MAX-VNAMEL 10 得到 1；被截断的名字取所存字节的完整字符数（`あい` 的 X'82A0' 放入 2 得到 1；`あいう` 的 X'82A082A282' 放入 5 得到 2）。被截断名字的长度是截断后的还是完整的，是点 `USQ160`：默认时程序若在此后的 DESCRIBE 之后读取该 CUR-VNAMEL 表就停在 DESCRIBE；用 `--unspecified USQ160=unguaranteed` 时以所存截断前缀的完整字符数运行，并给出警告。带 RETURNING ... INTO 的语句会被拒绝：Method 4 不支持 DML RETURNING（11-1）。
- DESCRIBE SELECT LIST FOR 设置 SQLDFND、名字、Table 11-1 的内部数据类型码（列可为 NULL 时最高位置位，11-8、11-15），以及 SELDVLN：`oracle-length`，NUMBER 时次高字节为精度、低字节为小数位数（11-7、11-14）。手册没有说负的小数位数在那里怎么写；这里低字节是二进制补码的有符号字节。Programmer's Guide 10.1 至 26、Pro*COBOL Supplement 1.8 和 Pro*C/C++ Programmer's Guide 1.8 都没有说。
- SQLPRC 对“某些 SQL 数据类型”给出零（11-15）：这里指小数位数为 -127 的类型，即 11-15 的 Table 11-4 中的 FLOAT、FLOAT(n)、REAL 和 DOUBLE PRECISION；SQLPR2 照样给出。
- FETCH 把字符左对齐、数字右对齐（11-28），指示变量在 NULL 时为 -1，否则为 0，文本被截断时为其长度（11-8 只说 "a positive integer"，其含义见下）。描述的行中的 NUMBER 按描述中的写法放入字符缓冲区，因为行没有给出列的小数位数：NUMBER(7,2) 列中的 482.50 在那里是 482.5。
- 截断文本的 FETCH 与取到宿主变量的 FETCH 一样，设置 SQLWARN0、SQLWARN1 和 SQLSTATE 01004，WHENEVER SQLWARNING 也会生效。
  - "This flag is set if a truncated column value was assigned to an output host variable"（10.2，8-9；8-23 的 Table 8-4）。
  - SELDI 没有地址时，适用没有指示变量的宿主变量的规则：MODE=ORACLE 时拒绝，因为 4-20 说是错误而 5-5 说不是；DBMS=V7 或 V8 时截断并给出警告（7-4），但版本 8.0 使用 `FOR :n` 时拒绝（8.0.5，10-6）。
  - NUMBER 不会为字符缓冲区而截断。"If the host variable is too short for the number, scientific notation is used"（12.2，4-8），因此 123456789 放入 6 字节是 1.2E08；手册没有给出写法时，FETCH 被拒绝。
  - 测试：`oracle_method_4_cut_text_warns_8_8_8_9_4_20`（run 和 Java）；使用数据库的是 `tests/oracle/method4ind.cbl`，JA16SJIS 的是 `tests/oracle-sjis/method4ind-82a0.cbl`。
- SELDI/BNDDI 中地址处的指示变量是 2 字节整数，即 `PIC S9(4) COMP`，字节交换平台上为 COMP-5，FETCH、OPEN 和 EXECUTE 都一样。
  - 它们是 "data buffers that store indicator-variable values"（10.2，11-8；26，GUID-50504330），而 "an indicator variable must be declared as a 2-byte integer"（5-3）。Figure 11-1（11-4）、11-29 的宿主表和 Sample Program 10（11-32、11-33；26，GUID-C057FFDB）都这样声明。
  - 截断文本的那个正整数是它的长度，超过 32767 时为 -2。两者都是推断：5-3 对指示变量这样说，第 11 章只提到 -1、0 和正整数。
  - 长度以字节计，也是推断。5-3 说 "in characters, instead of bytes, for multibyte Globalization Support host variables"，那是 PIC N 和 PIC G（4-23），而动态 SQL 不接受它们（"No Dynamic SQL"，4-29）。所以这里与 5-3 没有出入：存放双字节文本的 `PIC X` 缓冲区得到字节数，与静态 FETCH 的 `PIC X` 宿主变量相同。
  - EXECUTE 和 FETCH 带 `FOR :n` 时，第 j 项下一行的元素在前一个之后 SELDVLN(j)/BNDDVLN(j) 字节处（11-29），其指示变量在前一个之后 2 字节处：Pro\*C 在那里给出 `short` 数组（Pro\*C/C++ Programmer's Guide 19c，15.6.19，GUID-94EB52EA）。
  - 在小端规则（Micro Focus）下，指示变量是 COMP、BINARY 或 COMP-4 项，或以这样的项开头的组时，与长度字段一样是点 `USQ053`，在所有级别下都在程序运行之前于 `CALL "SQLADR"` 处拒绝。SQLLIB 按机器的字节序写入，长度 9 会显示成 2304。"For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA"（11-3）。COMP-5 可以运行，给出 [COMP5=YES](procobol-options.md#procobol-comp5) 时的 COMP 以及 `MAKESYN "COMP-5" = "COMP"`（19c，F.1.1，GUID-68A666E6）下的 COMP 也都可以：测试 `oracle_method_4_indicators_big_endian_usq053_11_3`。
  - 大小或格式不同、或没有符号的数字项作指示变量，例如 11-18 的例子中的 `SEL-DI PIC S9(9) COMP`，是点 `USQ095`，在程序运行之前于 `CALL "SQLADR"` 处拒绝（[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。CALL 看不出来的情形，例如 `PIC X` 区域或用其他方式设置的地址，不会被拒绝，那里使用 2 字节。
  - 64 位的 SQLDA（地址为 `PIC S9(18)`，带 SELDFILL1 和 SELDFILL2；26，Figure 11-1）与 32 位的一样可用。
  - 测试：`oracle_method_4_indicators_have_2_bytes_5_3_11_4_11_8` 和 `oracle_method_4_indicators_of_other_sizes_usq095_11_18`（`crates/cobaltite-interp/tests/sql/cases.rs`，run 和 Java）；用数据库的有 `tests/oracle/method4ind.cbl` 和 `method4for.cbl`（run、编译和 Java）。
- INTEGER (3) 的缓冲区和指示变量按机器的字节序读写，字节序由规则给出（`run.byte-order`）；没有这条规则时程序被拒绝。
  - "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA"（10.2，11-3；26，GUID-55C667BD），Table 11-2（11-12）在这类平台上对 INTEGER 也给出 COMP5。
  - 因此在 IBM 规则（大端）下，COMP 按 Figure 11-1 工作；在 Micro Focus 规则（小端）下缓冲区用 COMP-5。那里存着 1 的 COMP 缓冲区会被读成 16777216，SQLLIB 也会这样读。
  - 类型不取自缓冲区的 USAGE：SQLADR 只给出地址。
  - COMP-5 的 SQLDA 字段和 COMP 的一样，能存放其字节容得下的任何值，所以 DESCRIBE 为允许 NULL 的列在 SELDVTYP 中设置的高位（11-8）也放得下。
  - 由 `crates/cobaltite-interp/tests/sql/cases.rs` 中的 `oracle_method_4_integer_byte_order` 固定，Java 运行时也运行它；连接数据库时由 `apps/cobaltite-cli/tests/oracle/method4mf.cbl` 固定，它是改用 COMP-5 和 Micro Focus 规则的 `method4.cbl`。
- 这类缓冲区中 VARCHAR (9)、VARRAW (15)、LONG VARCHAR (94) 和 LONG VARRAW (95) 的长度字段，同样按机器的字节序读写。
  - Table 11-2（11-12）的注 2："Include the n-byte length field"。Pro*COBOL 把它声明为 `PIC S9(4) COMP`（10.2，4-21）。
  - `COMP-5=yes` 时预编译器生成的项都是 COMP-5；`COMP-5=no` 时 "precompiled files generally do not run on Intel platforms"（Getting Started for Windows 10.2，2-2）。所以 SQLLIB 按机器的字节序读长度字段。
  - 因此在 Micro Focus 规则下长度字段必须是 COMP-5。`CALL "SQLADR"` 的缓冲区如果是以 2 或 4 字节的 COMP、BINARY 或 COMP-4 项开头的组，不论其中存着什么，都在程序运行之前被拒绝：按字节交换读取时 256 会变成 1，而手册没有说明 `COMP-5=no` 时会怎样。这是点 `USQ053`，与 EXEC SQL VAR 相同，在所有级别下都被拒绝（测试 `oracle_method_4_length_fields`：默认级别、`unguaranteed` 和 `measured`）。
  - 不给出选项 COMP5 时，`PIC X(n) VARYING` 的 -LEN 是 COMP，所以在这些规则下交给 `CALL "SQLADR"` 的 VARYING 项同样被拒绝。给出 [COMP5=YES](procobol-options.md#procobol-comp5) 时，-LEN 和 COMP 的长度字段都是 COMP-5，这样的缓冲区可以运行（测试 `comp5_converts_comp_items_a96113_04_2_2`）。
  - EXEC SQL VAR 的长度字段也按这个字节序；在小端规则下 COMP 的长度字段是点 `USQ053`（见“Pro*COBOL 的 EXEC SQL VAR 与 ARRAYLEN”）。
- FLOAT (4) 的缓冲区是程序的 COMP-1 或 COMP-2（Table 11-2，11-12）：IBM 规则下是十六进制浮点，Micro Focus 规则下是二进制浮点（`run.floating-point`）。
  - "set SELDVTYP(J) to 4 and SELDVLN(J) to the length of COMP-1 numbers on your system"（10.2，11-14）。
- 两者都由 `crates/cobaltite-interp/tests/sql/cases.rs` 中的 `oracle_method_4_length_fields` 和 `oracle_method_4_float` 固定，Method 4 之外的 COMP-1 和 COMP-2 宿主变量由 `comp_1_and_comp_2_host_variables` 固定。Java 运行时运行这三个测试，结果逐字节相同。
- 未决：SQLDA 自身的字段（SQLDNUM、SELDV、SELDVLN 等）按其 USAGE 读取，所以小端规则下 COMP 的 SQLDA 也能工作，尽管 11-3 的同一条注释要求那里用 COMP5。这类平台上真正的 SQLLIB 很可能会读错；没有页面说明它的行为，所以这里比 SQLLIB 宽松。
- 占位符个数不等于 SQLDNUM 时的 OPEN 或 EXECUTE 会被拒绝，因为手册没有说此时会怎样。
- 曾在一份 Method 4 字段简表中出现的 SELLN、SELTYP、SELPREC、SELSCL、SELNUL 和 SELNAM，不在 Programmer's Guide 8.0.5 至 26 的任何 Method 4 SQLDA 中：SELTYP、SELPREC、SELLEN 和 SELNAME 是 ANSI 动态 SQL 的项（10-6），SELSCL 和 SELNUL 根本没有出现。

<a id="procobol-descriptor-points"></a>

### 名字截断与超过 WITH MAX 的 DESCRIBE

Oracle 动态 SQL Method 4 的名字比缓冲区长时截断到 MAX-VNAMEL 字节，长度表取名字在 NLS_LANG 字符集中的完整字符数：JA16SJIS 的 `あ` 放入 MAX-VNAMEL 10 得到 1（Pro\*C/C++ Programmer's Guide 19，15.3.8、15.3.9；Pro\*COBOL Programmer's Guide 10.2，11-9、11-10）。被截断名字的 CUR-VNAMEL 取截断名的长度还是整个名字的长度，是点 `USQ160`：程序在此后的 DESCRIBE 之后读取该表时停在 DESCRIBE；用 `--unspecified USQ160=unguaranteed` 时取所存截断前缀的完整字符数，并给出警告。DESCRIBE INPUT 或 OUTPUT 的项数多于 WITH MAX（它的描述符需 Pro\*COBOL 的 `--precompiler-option DYNAMIC=ANSI`）是点 `USQ161`：默认在 DESCRIBE 处停止；用 `--unspecified USQ161=unguaranteed` 时 COUNT 为项数的负数，SQLCODE 0、SQLSTATE 00000，且没有项，此后向该描述符的 FETCH 什么也不存入。

算作读取 CUR-VNAMEL 的有：COBOL 语句、块结束，以及字节覆盖该字段的 EXEC SQL 语句宿主变量：PL/SQL 块（有无 `<< label >>` 标签均可）中的表达式或作为调用实参，CLOSE 或 FETCH 的游标变量，PREPARE 或 EXECUTE IMMEDIATE 的文本宿主变量，上下文，语句或已声明游标的 AT 宿主变量，描述符名宿主变量，以及 OPEN 时 USING 中除 FOR 宿主变量外为空时该游标声明的宿主变量。块只给宿主变量赋值（`:WS-N := 1`）、GET DESCRIPTOR 的目标、ALLOCATE 以及 LOB READ 的 INTO 宿主变量不算。带标签的 PL/SQL 块和其他块一样是块，在有数据库时也与无标签块一样作为块发送；带标签块在 EXECUTE IMMEDIATE 或 PREPARE 加 EXECUTE 之后的 SQLERRD(3) 中的行数是 1。

```cobol
01 DISP PIC -(8)9.
01 BNDDSC.
    05 SQLDNUM PIC S9(9) COMP.
    05 SQLDFND PIC S9(9) COMP.
    05 BNDDVAR OCCURS 1 TIMES.
       10 BNDDV PIC S9(9) COMP.
       10 BNDDFMT PIC S9(9) COMP.
       10 BNDDVLN PIC S9(9) COMP.
       10 BNDDFMTL PIC S9(4) COMP.
       10 BNDDVTYP PIC S9(4) COMP.
       10 BNDDI PIC S9(9) COMP.
       10 BNDDH-VNAME PIC S9(9) COMP.
       10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.
       10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.
       10 BNDDI-VNAME PIC S9(9) COMP.
       10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.
       10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.
       10 BNDDFCLP PIC S9(9) COMP.
       10 BNDDFCRCP PIC S9(9) COMP.
01 XBNDDV. 05 BND-DV PIC X(10).
01 XBNDDHVNAME. 05 BND-DH-VNAME PIC X(10).
01 XBNDDIVNAME. 05 BND-DI-VNAME PIC X(10).
01 WS-ALIAS REDEFINES BNDDSC.
    05 FILLER PIC X(34).
    05 WS-N PIC S9(9) COMP.
01 DYN-STATEMENT PIC X(80) VALUE
    "SELECT ENAME FROM EMP WHERE COMM < :DEPARTMENT".
01 CNT PIC S9(9) COMP VALUE 77.
PROCEDURE DIVISION.
    MOVE 1 TO SQLDNUM IN BNDDSC.
    MOVE SPACES TO BND-DV BND-DH-VNAME BND-DI-VNAME.
    MOVE 5 TO BNDDH-MAX-VNAMEL(1).
    MOVE 5 TO BNDDI-MAX-VNAMEL(1).
    CALL "SQLADR" USING BND-DH-VNAME BNDDH-VNAME(1).
    EXEC SQL PREPARE SQLSTMT FROM :DYN-STATEMENT END-EXEC.
    EXEC SQL DESCRIBE BIND VARIABLES FOR SQLSTMT INTO BNDDSC END-EXEC.
    MOVE SQLDFND IN BNDDSC TO DISP.
    DISPLAY "DFND " DISP.
    DISPLAY "NAME [" BND-DH-VNAME "]".
    MOVE BNDDH-CUR-VNAMEL(1) TO DISP.
    DISPLAY "CUR " DISP.
    EXEC SQL EXECUTE <<LBL>> BEGIN :WS-N := 1; END; END-EXEC.
    EXEC SQL ALLOCATE DESCRIPTOR 'out' WITH MAX 2 END-EXEC.
    EXEC SQL PREPARE S FROM 'SELECT A, B, C FROM T' END-EXEC.
    EXEC SQL DESCRIBE OUTPUT S USING DESCRIPTOR 'out' END-EXEC.
    EXEC SQL GET DESCRIPTOR 'out' :CNT = COUNT END-EXEC.
    MOVE CNT TO DISP.
    DISPLAY "COUNT " DISP.
    STOP RUN.
```

这个程序的输入描述的答案：

```toml
other-sql = { sqlcode = 0 }

[[sql]]
statement = 'EXECUTE <<LBL>> BEGIN :WS-N := 1; END'
sqlcode = 0
sets = { WS-N = 1 }

[[sql]]
statement = 'DESCRIBE OUTPUT S ...'
columns = [{ name = 'A', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'B', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'C', oracle-type = 1, oracle-length = 10, nullable = 1 }]
```

用 `--unspecified USQ160=unguaranteed USQ161=unguaranteed` 运行时程序显示 `DFND` 1、`NAME [DEPAR     ]`、`CUR` 5 和 `COUNT` -3；默认时程序停在它读取被截断名字的 DESCRIBE，或停在超过 WITH MAX 的 DESCRIBE OUTPUT。见[未指定行为](../../unspecified-behaviour.md#exec-sql-的点)。

## Pro*COBOL 的 WHENEVER

`WHENEVER` 的作用范围按位置算：一直管到源文件末尾，对它所在程序之后的程序单位中的 SQL 语句也有效，直到同一条件的另一个 `WHENEVER` 取代它（G 8-15、E-69）。它的动作放在语句处，所以其标号所指的段属于语句所在的程序；该程序中没有这个段名时，它未定义。未定义的名字在运行前被拒绝，前提是作用范围内有语句用到它：`DO PERFORM` 在作用范围内的每条语句之后放一个 PERFORM（Pro*COBOL Programmer's Guide 12.2，8-14），适用“the usual rules for PERFORMing a paragraph”（8-15），而动作指向程序单位中没有的东西时，是“at compile or run time”的错误（8-17）；指南和 Error Messages 中都没有预编译器对此的消息，所以报告它的是编译器。作用范围内没有语句时就没有 PERFORM，也不拒绝任何东西。

`DO PERFORM` 或 `GOTO` 指向程序中没有的段时，仍在运行前拒绝，消息说明原因和做法：定义该节或段。没有把拒绝推迟到动作触发时的选项，因为没有编译器接受这样的程序。

- Pro\*COBOL 在那里生成普通的 PERFORM，适用“the usual rules for PERFORMing a paragraph or section”（Programmer's Guide 26，GUID-CA276F71；19c 8.3.9.1，8-15）；`GOTO`“branches to the specified paragraph or section”（GUID-3BA38460；19c 8.3.8.9，8-14）。
- COBOL 编译器把未声明的过程名作为 COBCH0348 拒绝（Visual COBOL 12.0 Messages，ovb1742952362934；SE 4.0 SP2 emsynt 0348）。严重错误是“the compiler will not generate code unless corrected”的错误（SE 4.0 SP2 emsynt）；除非是由指令提升为严重错误的，CHANGE-MESSAGE 不能降低严重错误（Object COBOL Developer Suite 4.2 和 SE 4.0 SP2，cyadir.htm，CHANGE-MESSAGE）。
- 曾考虑为测试替身推迟拒绝，已否决（用户的决定）：这不是编译器接受的行为，也没有手册依据。
- `cobaltite check` 在运行之前就报告它：ID 为 `check.names.no-procedure` 的错误，文字相同，位置在 WHENEVER 的标号处（程序中有未能理解的文字时为警告，并附说明）。解释器、Java 和原生代码共用这一拒绝：它来自三者都用的 lowering。测试：`whenever_of_pro_cobol`、`check_a_whenever_of_pro_cobol_without_its_paragraph`。查证记录：[evidence.md](../../evidence/sql.md#procobol-areas-tabs-host-whenever)。

## Pro*COBOL 中作为表的子查询

INSERT、UPDATE 和 DELETE 的表可以是子查询（G E-23、E-40、E-64），它的行就是其基表的行，和视图一样。

按 SQL Language Reference 23（CREATE VIEW 的“Notes on Updatable Views”以及 DELETE），视图的查询有以下内容时，其行只能通过 INSTEAD OF 触发器修改，而子查询没有这种触发器：

- 集合运算符、DISTINCT、聚合或分析函数；
- GROUP BY、ORDER BY、CONNECT BY 或 START WITH 子句；
- 列列表中有子查询。

这些语句的子查询也根本不能带 ORDER BY（DELETE）。数据库会拒绝这样的语句，所以它的答案必须是错误（负的 SQLCODE），给出其他 SQLCODE 的答案是描述文件的错误。

- HAVING 和 GROUP BY 一样处理，因为它的行是分组。
- 聚合函数是该手册列表（“Aggregate Functions”）中的那些，分析函数由 `OVER` 识别。
- `FROM` 中的查询也会检查。

对以下情况，由答案说明发生什么，因为它取决于数据库：连接、其他函数（数据库中可能有用户定义的聚合函数）和表达式的行会怎样。这取决于哪些表是 key-preserved（CREATE VIEW，以及 DELETE 的 ORA-01752）、哪些函数是聚合函数、引用表达式的 UPDATE 做什么（手册只说不能“update base table rows”）。Oracle Database Administrator's Guide 19c 的 24.1.5（“DML Statements and Join Views”）给出同样的规则，UPDATE 为 ORA-01779、INSERT 为 ORA-01776；SQL Language Reference 26（“Using Subqueries”）说子查询可以在 `INSERT`、`UPDATE` 和 `DELETE` 中代替表。所以超过一张表的子查询不被拒绝，由它的答案或数据库决定。

带有 `FOR UPDATE` 或 `FOR READ ONLY` 子句的子查询，或者其中有未被解析的内容（例如 MODEL 子句或 `WITH READ ONLY`）的子查询，手册没有说明其行能否修改。没有数据库时，该语句在执行时被拒绝。

- 关于 `FOR UPDATE`，SQL Language Reference 23（SELECT）只说它“in general not supported on views”，在优化器合并视图时可能成功。
- 只有 [`[database]`](databases.md#procobol-的数据库) 的数据库能决定，答案不能代替它。
- Oracle Database Free 23 对其中的 `FOR UPDATE` 和 `FOR READ ONLY` 给出 ORA-00907，对 `WITH READ ONLY` 给出 ORA-42399，对 MODEL 给出 ORA-01732（apps/cobaltite-cli/tests/oracle/subquery.cbl）。

## Pro*COBOL 的语句和指令在这里做什么

这些语句和指令按 Pro\*COBOL 10.2 Programmer's Guide（“G”）执行。每一项都对照过 10.2 和 10.1 的 Guide，在它们说得更多的地方也对照了 Pro\*COBOL 1.8 Supplement 和 Precompilers 1.8 Programmer's Guide，每一项都有测试。

| 语句或指令 | 在这里做什么 | 页码 | 测试 |
| --- | --- | --- | --- |
| `EXEC ORACLE OPTION` | 只说明预编译器如何工作的，忽略；改变程序行为的，在任何部中都拒绝该程序（[选项](procobol-options.md#procobol-的选项)） | G 14-5 至 14-7 | `oracle_options`、`options_of_pro_cobol_in_strict_mode` |
| 单独成行的 `EXEC ORACLE DEFINE`、`IFDEF`、`IFNDEF`、`ELSE`、`ENDIF` | 是指令。Pro\*COBOL 可能自己定义的 CMS、MVS、UNIX 和 VMS，除非由 `--define` 定义，否则拒绝该程序；其他符号视为未定义，并给出提示。除这四个以外，Pro\*COBOL 自己定义哪些符号不得而知 | G 2-18 | `conditional_precompilation` |
| `PIC X(n) VARYING` | 是 VARCHAR，作为动态语句的文本也一样 | | `varying_of_pro_cobol` |
| 没有指示变量的 NULL | SQLCODE -1405、SQLSTATE 22002，不再放入行；SQLERRD(3) 的值未知（`USQ032`），查看它的程序会停止，只移动或传递[整个 SQLCA](#整个-sqlca) 的程序不会；SQLERRMC 见[选项](procobol-options.md#procobol-的选项) | G 14-30、7-4、7-7、8-9 | `null_without_indicator`、`defaults_of_pro_cobol` |
| `ROLLBACK TO sp`（带或不带 SAVEPOINT）；`ROLLBACK FORCE` | 不结束任何游标 | G E-56、E-57 | `defaults_of_pro_cobol`、`rollback_force_of_pro_cobol` |
| `COMMIT`、`ROLLBACK` | CLOSE_ON_COMMIT=NO 时只结束 FOR UPDATE 的游标，以及源代码中任何地方用于 CURRENT OF 的游标；为 YES 时结束所有不带 WITH HOLD 的游标。此后对 FOR UPDATE 的游标 FETCH 需要答案，因为由数据库给出 Fetch out of Sequence 错误（G 3-16）；其他游标的 FETCH 属于 `USQ077`，任何已结束游标的 CLOSE 都有定论（见下）。从 11.2 起，除非 CWH_SQL99=NO，ROLLBACK 也结束 WITH HOLD 的游标。MODE=ANSI14 或 ISO14 且未指定 CLOSE_ON_COMMIT 时，其他游标是否结束，页面互相矛盾：这样的游标的下一条 OPEN、FETCH 或 CLOSE 属于 `USQ080`，默认拒绝 | G 3-11、3-12、5-11、14-11；11.2，What's New xxvii；26，E.14；26，3.6、3.7 与 Table 14-1、14.8.6 相对 | `defaults_of_pro_cobol`、`cursors_after_commit`、`cwh_sql99_rollback_closes_held_cursor`、`cursor_after_commit_with_mode_ansi14_usq080` |
| `COMMIT ... RELEASE`、`ROLLBACK ... RELEASE`，然后 `CONNECT` | 释放该运行时上下文中该数据库（AT）上打开的游标和在其上准备的语句。在再次 OPEN 或 PREPARE 之前，这样的游标的 FETCH 和 CLOSE、这样的语句的 EXECUTE 和 DESCRIBE，以及为它声明的游标的 OPEN，在发送之前就被拒绝，在所有级别下都是如此，使用答案时与使用数据库时相同：没有页面说明它们的结果。CONNECT 之前它们属于 `USQ067` | G 3-11、3-12、9-10 | `cursors_and_statements_after_release_3_11_9_10` |
| 已关闭的游标的 `CLOSE` | 被 CLOSE、COMMIT 或 ROLLBACK 关闭的游标：MODE=ORACLE 或 ANSI13 时为 0，MODE=ANSI 或 ANSI14 时为 SQL-02114（SQLCODE -2114，SQLSTATE 24000），不经答案也不经数据库；COMMIT 或 ROLLBACK 之后它也关闭数据库中的语句，游标随后算作被 CLOSE 关闭。从未打开或 OPEN 失败的游标的 CLOSE 属于 `USQ077`（见下）；MODE=ANSI 或 ANSI14 时在所有级别都被拒绝 | G 14-22，Table 8-4（8-24）；Error Messages 19，154-2（SQL-02114）；Precompilers 1.8，Table 6-4 | `statements_on_a_closed_cursor_usq077_5_11_e_10`、`statements_on_a_closed_cursor_usq077`、`open_of_an_open_cursor_and_close_of_a_closed_one_by_mode` |
| 未打开的游标的 `FETCH` | 从未打开、最近一次 OPEN 失败（以前打开过也一样）、被 CLOSE 关闭，或如上被 COMMIT 或 ROLLBACK 结束：在交给答案或数据库之前就被拒绝，属于 `USQ077`，因为程序不能从已关闭的游标 FETCH，但没有页面说明该 FETCH 的结果。用 `USQ077=unguaranteed` 时照旧执行：使用数据库时以 Cobaltite 给出的 ORA-01001 "invalid cursor" 结束；使用答案时采用其答案。不属于该点的是：被 COMMIT 结束的 FOR UPDATE 游标（G 3-16），以及可能被 REQUEST BEGIN 或 END 结束的游标 | G 5-11、E-10、3-16；Error Messages 19，72-13 | `statements_on_a_closed_cursor_usq077_5_11_e_10`、`statements_on_a_closed_cursor_usq077` |
| ALTER、ANALYZE、ASSOCIATE 和 DISASSOCIATE STATISTICS、AUDIT、COMMENT、CREATE、DROP、FLASHBACK、GRANT、NOAUDIT、PURGE、RENAME、REVOKE、TRUNCATE，用 EXECUTE IMMEDIATE 时也一样 | 像 COMMIT 一样结束游标，失败时也一样 | G 3-11、E-57、Table 2-1；SQL Language Reference 19 和 23 第 10 章 | `the_statements_which_commit_by_themselves_2_1_3_11`、`defaults_of_pro_cobol` |
| ALTER SESSION、ALTER SYSTEM、SET ROLE、EXPLAIN PLAN；不带 ON COMMIT PRESERVE DEFINITION 的 CREATE PRIVATE TEMPORARY TABLE；对私有临时表的 DROP TABLE 和 TRUNCATE TABLE | 不提交：游标和 LOB 定位符保持原样。对 DROP 和 TRUNCATE，名称以 `ORA$PTT_`（PRIVATE_TEMP_TABLE_PREFIX 的默认值）开头的表是私有临时表。使用其他前缀时，这两条语句按会提交的语句处理：其后对 FOR UPDATE 游标的 FETCH 被拒绝，有 LOB 打开时语句本身也被拒绝 | G Table 2-1，"To control sessions"；SQL Language Reference 19 第 10 章、CREATE TABLE、DROP TABLE 和 TRUNCATE TABLE | `the_statements_which_commit_by_themselves_2_1_3_11` |
| 对已打开的游标 `OPEN` | MODE=ORACLE 时重新打开；在与打开它时不同的连接上，MODE=ORACLE 时为 SQL-02122，其他模式时被拒绝，直到 `CLOSE`（[PREPARE](databases.md#prepare)）。MODE=ANSI、ANSI14 或 ANSI13 时为 SQL-02117（SQLCODE -2117，SQLSTATE 24000），不经答案也不经数据库，游标保持原位置打开。在这些模式下，对 REQUEST BEGIN 或 END 可能已关闭的游标 `OPEN` 在任何级别都被拒绝，因为没有页面说明它是否仍然打开，除非其后的 COMMIT 或 ROLLBACK 按选项关闭了该游标 | G 14-22、5-11、8-24 的 Table 8-4；Error Messages 19，154-3（SQL-02117）；Precompilers 1.8，Table 6-4 | `open_of_an_open_cursor_sql_02117_table_6_4`、`defaults_of_pro_cobol`、`precompiler_options`、`open_of_an_open_cursor_and_close_of_a_closed_one_by_mode` |
| 行的结束 | `--sql oracle` 时 SQLCODE 为 +1403，或按 END_OF_FETCH；描述写了 `not-found` 时以描述为准 | G 14-14 | `defaults_of_pro_cobol` |
| `SQLERRD(3)` | SELECT INTO 后为 1 或 0；FETCH 后为累计数；[出错之后](#出错之后的-sqlerrd3)未知（`USQ118`） | G 8-6、8-9 | `defaults_of_pro_cobol`、`rows_processed_after_a_failure_are_undefined_8_9_usq118` |
| `SQLERRD(1)`、`(2)`、`(4)`、`(6)` | 保留给将来使用：查看其中之一、或以非数字下标查看 SQLERRD 的程序在运行前被拒绝（`USQ057`）；使用 `USQ057=unguaranteed` 时每条语句在其中留下 0。给它们赋值和移动整个 SQLCA 不被拒绝 | 19 与 23，8.3.4.5，p. 8-9 | `sqlerrd_reserved_for_future_use_usq057` |
| `SQLERRD(5)` | 解析错误的偏移。Oracle 解析且无错误结束的语句之后为 0；出错后取应答的 `parse-offset`，或在文本按程序中的原样发送时取数据库给出的偏移。手册未确定时（CONNECT、FETCH、COMMIT、CLOSE 等手册没说 Oracle 会解析的语句；在带绑定变量的文本中的偏移；没有偏移的错误），该语句之后它的值未知，程序在查看它的地方结束，也包括在[整个 SQLCA](#整个-sqlca) 的副本中查看（`USQ076`）；使用 `USQ076=unguaranteed` 时取数据库的偏移或 0 | 19，8.3.3.4，p. 8-7、8-8；10.2，8-20 | `sqlerrd5_parse_error_offset_8_3_3_4_usq076`、`parse_error_offset_in_sqlerrd5_8_3_3_4`（Oracle） |
| `MINUS`、`START WITH`、`CONNECT BY`；一个或多个表的 `LOCK TABLE` | 解析并执行 | G E-60、3-17 | `start_with`、`sql_of_oracle`、`oracle_sql_of_pro_cobol` |
| `EXECUTE IMMEDIATE` | 文本可以不带引号，也可以是不带冒号的宿主变量 | G E-32、10-17 | `execute_immediate_of_pro_cobol` |
| `WHENEVER ... DO PERFORM`、`DO CALL ... USING`、`STOP`、`NOTFOUND` | 按 Guide 所说（[WHENEVER](#procobol-的-whenever)） | G E-68、8-11 至 8-13 | `whenever_of_pro_cobol` |
| INSERT、UPDATE 和 DELETE 的 `RETURNING ... INTO` | 像 `SELECT ... INTO` 一样返回一行，没有行时为 NOT FOUND | G 5-7、E-23、E-40、E-64、8-15 | `returning_of_pro_cobol` |
| `FOR :n OPEN` | 对由 `OPEN` 执行的预编译语句：处理 `USING` 中的表的多少个元素。对查询则拒绝（[集团项和 FOR](#procobol-groups-and-for)） | G 7-12、E-51、E-52、9-21 | `for_of_pro_cobol_7_12_7_13_e_30_e_42`、`open_with_scalars_of_pro_cobol` |
| `CALL ... INTO` | 接收函数返回的值及其指示变量 | G E-9、6-16 | `call_into_of_pro_cobol` |
| `COMMIT ... COMMENT`、`COMMIT ... FORCE` | COMMENT 像 `COMMIT` 一样结束当前事务；FORCE 只提交有疑问的事务，保留当前事务（[COMMIT](#procobol-的-commit)） | G E-11、3-17 | `commit_of_pro_cobol` |
| INSERT、UPDATE 和 DELETE 的表的 `PARTITION (p)` | 修改表的该分区中的行 | G E-23、E-40、E-64 | `partition_of_pro_cobol` |
| INSERT 的表自己的名字，`INSERT INTO t e (e.a) VALUES ...` | 原样发送给数据库，与 `PARTITION`、子查询、查询、`RETURNING` 一起使用以及在 PL/SQL 块中也是如此。在 `INSERT ALL` 和 `INSERT FIRST` 中以及 `AS` 之后不可用：有宿主变量时在程序运行之前拒绝，没有时由数据库给出错误。不是 Pro\*COBOL 时，这个名字本身也这样处理：有宿主变量时在程序运行之前拒绝，没有时文本原样发送给数据库 | `insert_into_clause::=` 的 `t_alias` 和 “Restriction on Table Aliases”（INSERT，SQL Language Reference 26 第 18 章） | `a_name_for_the_table_of_insert`、`no_name_for_the_tables_of_a_multitable_insert`、`a_name_for_the_table_of_insert_t0622`（Oracle、Java） |
| `INSERT INTO t SET a = :x, ...`，也可以每行用一对括号；`VALUES` 中多于一行；查询之前的 `BY NAME` 和 `BY POSITION` | 原样发送给数据库，数据库必须是 23ai 或更高版本。使用宿主表时对每个元素执行一次，`SQLERRD(3)` 计算每一行；标量与宿主表混用时只使用第一个元素，与 `VALUES` 相同（G 7-10）。不是 Pro\*COBOL 时尚不支持：带宿主变量的语句在程序运行之前拒绝 | INSERT，SQL Language Reference 23ai 第 18 章，第 70、78、79 页 | `set_by_name_and_rows_of_insert`、`set_by_name_and_rows_of_insert_23`（run、Java）、`set_by_name_and_rows_of_insert_t0627`（Oracle、Java） |
| 作为 INSERT、UPDATE 和 DELETE 的表的子查询 | 像视图一样修改其基表的行（[子查询](#procobol-中作为表的子查询)） | G E-23、E-40、E-64 | `subquery_as_the_table` |
| 表或过程之后的数据库链接 | 与名字区分开（[查找动态 SQL](README.md#查找动态-sql)） | | `database_links` |

### 语句中的密码

Oracle、SQL Server 和 Db2 语句中的密码显示为 `***`：在消息（包括 `cobaltite format` 的消息）、语句记录（`run --json`、`cobaltite sql`）、`cobaltite ir` 和 `cobaltite unknown`、`cobaltite analyze` 的图以及 Java 译文的注释中都是如此。数据库收到的是原来的语句，描述文件的答案按原文匹配；翻译出的程序和源程序一样含有密码。对下面的语句，`cobaltite ir` 输出其后的那一行：

```cobol
           EXEC SQL CREATE LOGIN L WITH PASSWORD = 'Secret9' END-EXEC.
```

```text
sql CREATE LOGIN L WITH PASSWORD = '***'
```

与数据库的 `kind` 设置无关：每条语句都按这三种数据库检查密码。

- Oracle：涉及的是 SQL Language Reference 26 中带密码的语句（第 10 至 19 章）：`USER`、`ROLE`、`DATABASE LINK` 和 `PLUGGABLE DATABASE` 的 `CREATE` 与 `ALTER`、`CREATE DATABASE`、`SET ROLE`、`GRANT`、`ALTER SYSTEM` 以及列加密的 `IDENTIFIED BY`；`ALTER USER` 的 `REPLACE`；`ADMINISTER KEY MANAGEMENT` 的密码与密钥；可插拔数据库的传输密钥。
- SQL Server，依据 Transact-SQL 参考：
  - `PASSWORD =`、`OLD_PASSWORD =`、`NEW_PASSWORD =`、`MEDIAPASSWORD =`、`SECRET =`、`KEY_SOURCE =` 和 `IDENTITY_VALUE =` 之后的值，包括散列值：`LOGIN`、`USER`、`APPLICATION ROLE`、`CREDENTIAL`、证书和密钥的 `CREATE` 与 `ALTER`，密钥的 `OPEN`、`BACKUP` 和 `RESTORE`，`ADD SIGNATURE`，`COPY INTO`，`RESTORE`；
  - `PWDENCRYPT`、`PWDCOMPARE`、`ENCRYPTBYPASSPHRASE`、`DECRYPTBYPASSPHRASE`、`CERTPRIVATEKEY`、用证书或非对称密钥签名或解密的函数，以及 `OPENROWSET` 和 `OPENDATASOURCE` 的参数；
  - 系统存储过程（如 `sp_addlogin`、`sp_password`、`sp_setapprole` 和 `sp_addlinkedsrvlogin`）的密码参数，按位置或按名字；以及名字中含有 `passw`、`pwd`、`passphrase` 或 `secret` 的任何参数，也包括您自己的过程的参数。
- Db2，依据 11.5 和 Db2 12 for z/OS 的 SQL Reference：`SET ENCRYPTION PASSWORD`；`ENCRYPT`、`ENCRYPT_TDES` 和 `DECRYPT_...` 的参数；用户映射的 `REMOTE_PASSWORD`；`CREATE SERVER` 的 `PASSWORD` 和 `CONNECTSTRING`；外部表的密钥；`ADMIN_JOB_SUBMIT` 等 Db2 过程的密码。`SET ENCRYPTION PASSWORD` 的提示（`WITH HINT`）照常显示。
- 语句在 `EXECUTE IMMEDIATE`、`PREPARE`、语句块或 `EXEC ('...')` 的字面量中，或者在宿主变量中时，也是如此。
- **如果无法得知哪个值是密码，则整个文本的所有字面量及其宿主变量的所有值都会隐藏**，不论它们位于哪条语句、哪个过程或哪个函数中：
  - 字面量或宿主变量的值中有带密码的子句时：`EXEC MINE 'ALTER LOGIN L WITH PASSWORD = @P', 'Secret9'`；含有 `PWD=` 的连接字符串也一样；
  - 文本中有上述函数或过程之一，或者有 Cobaltite 不能确认不带密码的 `sp_...` 或 `xp_...` 过程时，包括您自己以此命名的过程；
  - Transact-SQL 变量有这样的名字时（`DECLARE @PWD NVARCHAR(50) = 'Secret9'`）；
  - 字面量仅为这类函数或过程的名字时：`EXEC P 'sp_addlogin', 'L', 'Secret9'`；
  - 执行的文本或过程未知时：`EXEC (@S)`、`EXEC @P 'a'`、`EXECUTE IMMEDIATE S USING 'a'`。
  过程的参数不带引号或写在方括号中时也会隐藏：`EXEC sp_addlogin L, Secret9`。
- URL 中的密码在每个字面量和每个值中都会隐藏：`http://U:Secret9@H/P` 显示为 `http://U:***@H/P`。如果 URL 由多个字面量或值拼接而成，则全部隐藏。
- `EXECUTE` 或 `OPEN` 通过 `USING`、描述符或 SQLDA 传给动态语句的值，在该语句与密码有关时，或者只知道其文本的一部分时，全部隐藏。
- 整个文本是一条单纯的 `SELECT`、`INSERT`、`UPDATE` 或 `DELETE`，或者是 `DECLARE CURSOR` 或 `OPEN ... FOR` 的查询，并且其中没有上述任何一项时，名为 `PASSWORD`、`SECRET` 等的列的值照常显示：`SELECT A FROM T WHERE PASSWORD = 'x'`。
- 因此不是密码的值也可能被隐藏：在语句块、触发器、视图、`CHECK`、`CREATE INDEX ... WHERE`、`MERGE` 或 `WITH` 之后的查询中，或者与以其他语句命名的列（`BACKUP`、`CALL`）同时出现时，这种列的值；`ENCRYPT` 的密码旁边的数据；以及 `'PASSWORD = 1'` 或 `'identified by name'` 这类字面量旁边的内容。只有单词本身（`'PASSWORD CHANGED'`）则不会隐藏任何内容。
- 以下几种按原样显示，因为同一文本中没有任何内容表明有密码：
  - PL/SQL 的变量，或 Db2 的 SQL PL 的变量：`PW VARCHAR2(30) := 'Secret9'`；
  - `DBMS_SQL.BIND_VARIABLE(C, ':P', 'Secret9')`，与语句的文本不在同一语句块中时；
  - 字面量或宿主变量的值里的注释：`EXECUTE IMMEDIATE 'ALTER USER A /* IDENTIFIED BY p */ PROFILE P'`。语句本身的注释除 Java 类外不会出现在这些输出中；
  - 宿主变量的值含有子句，而文本不带这些值显示时（如 `cobaltite ir`、图以及 `FETCH` 的记录），该变量旁边的字面量：`EXEC MINE :A, 'Secret9'`。
- 程序中含有密码的 `MOVE` 或 `VALUE` 按原样显示；`cobaltite parse` 和 `query` 以及覆盖率的 HTML 报告按源程序原文输出。Java 译文保留程序的注释：其中完整的 `EXEC SQL ... END-EXEC` 的密码会隐藏，其他文字中只隐藏引号内的密码（包括 `CONNECT` 的密码）或 URL 中的密码。语句内部的注释行（`*`、`D`、`*>`、`--`），在该语句与密码有关时整行显示为 `***`。
- 尚未隐藏：只在 PostgreSQL、MySQL 和 Db2 for i 的参考手册中出现的形式，因为尚未为此查阅这些手册。
- `CONNECT`：见 [OpenESQL](openesql.md)。
- 受影响的情况：在这些输出中查找密码的程序现在得到 `***`。输入描述文件需要程序中原来的密码，因此从 `cobaltite sql` 的输出或消息中复制的答案，要先把 `***` 换成密码才能匹配。

测试：`passwords_of_statements_of_oracle_are_not_shown`（run、Java）、`passwords_of_statements_of_oracle_are_not_in_the_graph`、`commands_show_no_password`、`comments_have_no_password_of_statements_of_oracle`、`each_statement_of_oracle_hides_its_password`、`passwords_of_statements_of_sql_server_and_db2_are_not_shown`（run、Java）、`passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph`、`commands_show_no_password_of_sql_server_and_db2`、`comments_have_no_password_of_statements_of_sql_server_and_db2`、`each_statement_of_sql_server_and_db2_hides_its_password`、`passwords_of_sql_server_and_db2_and_what_is_none`、`values_given_to_a_statement_with_a_password_are_not_shown`、`a_password_which_copy_or_replace_brings_is_not_shown`、`comment_lines_within_a_statement_show_no_password`、`passwords_are_hidden_as_in_rust`（Java）。

## 被拒绝的 Pro*COBOL 语句

以下语句会被拒绝并给出理由，因为手册没有说明它们做什么。“G” 指 Pro\*COBOL 10.2 Programmer's Guide。

- 名字不带引号的 `WHENEVER ... DO CALL`。手册只说这个名字“may have to be in double quotes”（G 8-13），其示例带有引号。8.1.5 到 26 的 Programmer's Guide 都是同一句话和同一示例（8.0.5 没有 DO CALL），11.1 和 26 的日文版也一样（“二重引用符で囲むことが必要な場合があります”）；12.1 到 23 的 Release Notes、Getting Started 指南和 Pro\*COBOL 1.8 Supplement 没有提到它，Precompilers 1.8 Programmer's Guide 中的 DO CALL 是针对 FORTRAN 的。又在 docs.oracle.com 上查了：26ai、21c、19c、12c、11.2 和 9.2 的 Pro\*COBOL Programmer's Guide 有同一句话（Error Handling and Diagnostics；26ai 的 Embedded SQL Statements and Precompiler Directives：“The subprogram to be executed. It may have to be inside quotes”）；21c 的 Pro\*FORTRAN Supplement 有 `EXEC SQL WHENEVER <condition> DO CALL <subroutine_name>`，名字是 FORTRAN 的子程序；Pro\*C/C++ 没有 DO CALL。没有一处说明 COBOL 中不带引号的名字是什么。
- `RETURNING ... INTO` 中的宿主变量表。手册没有说明如何使用它们（G 5-7、E-23、E-40、E-64），8.1.5 到 26 的各版本（8.0.5 没有 RETURNING）、FOR 子句和宿主表一章（G 7-12，26 的日文版也是），以及 EXECUTE 的 `INTO DESCRIPTOR` 用来实现 RETURNING 的 ANSI 动态 SQL 的表（26 的“Using Tables for Bulk Operations”）也都没有。19、23 和 26 的 SQL Language Reference 只说多行时值放入“bind arrays”。又在 docs.oracle.com 上查了：26ai 的 Pro\*COBOL Programmer's Guide 在 DML Returning Clause（Embedded SQL）中仍是同样的话，其 Host Tables 一章只把宿主表列为“input variables in the INSERT, UPDATE, and DELETE statements and as output variables in the INTO clause of SELECT and FETCH statements”，并说不能与标量混用于“in the VALUES, SET, INTO, or WHERE clause”，没有提到 RETURNING；26ai 的 Pro\*C/C++ Programmer's Guide 对 Host Arrays 说同样的话，对 DML Returning Clause 说“Support for DML statements with a DML returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL”；26ai 的 SQL Language Reference 对 INSERT、UPDATE 和 DELETE 仍是“in bind arrays”。DML RETURNING 的数组接口是 OCI 的（Oracle Call Interface Programmer's Guide，“Array Interface for DML RETURNING Statements in OCI”），不是 Pro\*COBOL 的。没有一处说明 `RETURNING ... INTO` 中如何使用宿主表。
- 含有 `q'...'` 或 `nq'...'`（Oracle 自带引号的字面量）的语句，无论是否使用 `--strict`。Pro\*COBOL 的指南都没有说明预编译器如何读它们，而 COBOL 的记号在这种字面量中的每个引号处断开，所以其后直到 `END-EXEC` 的内容都不可靠。PL/SQL 从 10.1 起有它们（PL/SQL User's Guide and Reference 10.1 的 2-6）。查找过、没有找到：
  - Pro\*COBOL 1.8 和 8.0.5 到 26 的 Programmer's Guide（PDF 和 HTML，英文和日文），及其 Release Notes 和 Getting Started；
  - Pro\*C/C++ Programmer's Guide 19；
  - 查找的是 `q'[`、`q'{`、`q'(`、`q'<`、`q'!`、`nq'`、"quoting mechanism" 和 "alternative quoting"。

  只看紧接在单引号字符串前的 Q 或 NQ；其他方言和其他预编译器的记号不变（解释器的测试 `q_quotes_of_pro_cobol`）。动态 SQL 的文本不经预编译器读取，其中的这种字面量按 Oracle 的规则读到它自己的定界符加单引号为止（SQL Language Reference 19，"Text Literals"；测试 `q_quotes_of_dynamic_sql_text_literals`，run 和 Java）。设置 `plsql = "interpreter"` 时，这样的块会被拒绝。

## Pro*COBOL 的 REQUEST BEGIN、REQUEST END 和 BOOLEAN

23.6 的 `REQUEST BEGIN` 和 `REQUEST END`（带不带 `AT` 都可以）与其他语句一样，由输入描述给出回答（26 版指南 5.10）。`REQUEST END` 回滚未提交的事务；如果收到了计划维护的通知，或者连接没有响应，`REQUEST BEGIN` 会用新连接替换它。这些是否发生只有数据库知道：所以 `REQUEST END` 之后，`ROLLBACK` 可能关闭的游标可能已关闭，`REQUEST BEGIN` 之后所有游标都是如此，对它们的 `FETCH` 需要自己的回答；表的 LOB 的定位符也不再能确定指向它。有 LOB 打开时它们会停止，因为 `ROLLBACK` 会丢弃它（13-9）。ORACA 不保存它们的文本。

23 的 BOOLEAN 列在回答中写作 `true` 或 `false`。`PIC 9` 得到 1 或 0，`PIC X` 得到“a true or false value”（23 版指南 5.4；表 4-3 列出 `PIC 9(1)` 和 `PIC X(5)`），即 `TRUE` 或 `FALSE` 后补空格，与 BOOLEAN 到 CHAR(n) 的 CAST 一样；`PIC X` 太短时会停止，因为此时 CAST 是错误（SQL Language Reference 23，Boolean Data Type）。`VAR` 的其他外部数据类型对它会被拒绝，描述符也是，因为指南只讲了 C 的描述符的 BOOLEAN（9.18）。`EXEC SQL VAR ... IS BOOLEAN` 的宿主变量把 "TRUE"、"true" 和非 0 整数给作 TRUE，把 "FALSE"、"false" 和 0 给作 FALSE；其他值会停止（4.1.2.24）。表 4-2 没有给 BOOLEAN 长度和代码，所以 `BOOLEAN(n)` 和方法 4 中的 BOOLEAN 会被拒绝。回答的 `with` 中，`true` 和 `false` 按数据库的接受方式匹配文本：SQL Language Reference 23 表 2-6 的字面量（`true`、`yes`、`on`、`1`、`t`、`y` 及其对应值），不分大小写，以及数字。

## Pro*COBOL 的 SQL 中的 SQL99

Pro\*COBOL 某个版本的 SQL 就是同一发行版的 SQL Reference 中的 SQL。在 SQL Reference 8.0 至 26（`reference/oracle`）中检查了 SQL Language Reference 11.1 附录“Oracle and Standard SQL”（表 B-1 至 B-6：Core SQL:2003 和 SQL/Foundation:2003 的可选特性）中语法位于 `SELECT`、`INSERT`、`UPDATE`、`DELETE`、`MERGE` 或游标查询中的 41 个特性。用 `--strict` 和 `--sql oracle:V` 时，在最早有某个形式的发行版之前的 V 中报告该形式。从 11.1 起，如果它是 SQL99 新增的，没有 COMMON_PARSER=YES 时也报告（11.1 版指南“SQL99 Syntax Support”，2-8 和 14-13）。SQL99 新增的是指：在 SQL Reference 9.0.1 的表 B-1 或 B-2 中（Core SQL:1999，B-3 至 B-7），不在 SQL Reference 8.0 和 8.1.5 关于 SQL92 的说明中（Entry SQL，以及 8.1.5 的表 B-1，B-2），并且有自己的语法，而不是函数调用。测试是解析器的 `forms_of_sql99_of_pro_cobol`；各形式的页码在 `crates/cobaltite-grammars/src/pro_cobol/forms.rs` 中。

| 特性 | 形式 | 最早的发行版 | SQL99 新增 |
| --- | --- | --- | --- |
| E021-09 | `TRIM` | 8.1.5 | 否：SQL92 Transitional 7 |
| E071-03、F302 | `EXCEPT`、`INTERSECT ALL`、`MINUS ALL` | 20 | 否 |
| F051 | `DATE` 和 `TIMESTAMP` 字面量；`CURRENT_DATE`、`CURRENT_TIMESTAMP`、`LOCALTIMESTAMP` | 9.0 | 是 |
| F052 | 间隔字面量 | 8.1.6 | 否：不是 Core SQL:1999 |
| F201 | 转换为内置类型的 `CAST`（8.0 只能转换为集合类型，3-84） | 8.1.5 | 是 |
| F221 | 作为 `INSERT` 和 `UPDATE` 的值的 `DEFAULT` | 9.0 | 是 |
| F261 | 搜索型 `CASE` 8.1.6；简单 `CASE` 9.0；`NULLIF` 和 `COALESCE` 9.0 | 8.1.6、9.0 | 是；`NULLIF` 和 `COALESCE` 否，因为是函数调用 |
| F312 | `MERGE`；只有 `WHEN MATCHED` 和 `WHEN NOT MATCHED` 之一，或带 `DELETE`，10.1 | 9.0、10.1 | 否 |
| F411 | `AT TIME ZONE`、`AT LOCAL` | 9.0 | 否 |
| F421 | `N'text'` | 8.0.5 | 否：SQL92 Intermediate 42 |
| F471 | `VALUES` 中的标量子查询 8.1.7，作为表达式 9.0 | 8.1.7、9.0 | 是 |
| F571 | `IS TRUE`、`IS FALSE` | 23 | 否 |
| S111 | `ONLY` | 9.0 | 否 |
| S151 | `IS OF` | 9.0 | 否 |
| S161 | `TREAT` | 9.0 | 否 |
| T121、T122 | `WITH` | 9.0 | 否 |
| T431、T432 | `ROLLUP` 和 `CUBE` 8.1.5；`GROUPING SETS` 9.0 | 8.1.5、9.0 | 是 |
| T611 | `OVER` | 8.1.6 | 是 |
| T612 | `WITHIN GROUP` 9.0；`WIDTH_BUCKET` 9.0（9.0.1 表 B-2 中的 T612.b） | 9.0 | `WITHIN GROUP` 是；`WIDTH_BUCKET` 否，是函数 |

任何发行版都没有，所以在所有版本中报告：E021-06，`SUBSTRING (... FROM ...)`（只有 `SUBSTR`），以及 E021-11，`POSITION (... IN ...)`（只有 `INSTR`）：11.1 的表 B-2，B-5，9.0.1 至 26 相同；E051-08，`FROM` 中以及 `UPDATE`、`DELETE` 和 `MERGE` 的表之后、表别名前的 `AS`（也是表 B-6 中 F312 和 F591 的例外）：8.0 至 26 的 `table_reference` 中 `t_alias` 前没有 `AS`。

同样任何发行版都没有、在所有版本中报告的还有：T151 和 T152，`IS [NOT] DISTINCT FROM`，适用于所有语句。

- 表 6-1 的条件中没有它（SQL Language Reference 26ai，第 6 章第 3 页），8.0 以来的各版 SQL Reference 中也没有（[检索记录](../../evidence/sql.md#procobol-is-distinct-from-t0646)）。
- 其中的 `FROM` 不会被当作 `UPDATE` 或 `DELETE` 的直接连接，也不会被当作查询的 `FROM`。
- OpenESQL 把该谓词原样交给数据库，因此不报告。
- 测试：`is_distinct_from_in_strict_mode`、`forms_of_sql99_of_pro_cobol`。

E121-17，`DECLARE CURSOR` 的 `WITH HOLD`，属于预编译器，位于 `FOR` 之前，因此不属于 COMMON_PARSER 所管的游标体：它与语句一起在 8.0.5 之前报告（“Starting with Pro\*COBOL 8.0”，8.0.5 版指南 8-5；Precompilers 1.8 没有 `HOLD`；测试 `versions_of_pro_cobol`）。

连接，即 F041、F401、F402（`USING`）和 F403（10.1 的分区外连接，即连接中的 `PARTITION BY`：其 SQL Reference 的“What's New”第 xxxvi 页和 19-4），作为 SQL99 的连接报告（compatibility.md 的注 ¹⁵）：在 10.1 之后的 11.1 之前报告，从 11.1 起没有 COMMON_PARSER=YES 时报告。

不报告的，因为 Oracle8 SQL Reference 8.0 已经有了，或者没有自己的语法：

- T641，`UPDATE` 的 `SET (column, ...) = (subquery)`（语法图，4-543）。
- F591，`FROM` 中的子查询（4-532）。
- F281，模式为值的 `LIKE`，以及 `ESCAPE`（3-8）。
- T631，只有一个元素的 `IN` 列表：`expr_list`（3-91）。
- T441 和 T621：`ABS`、`CEIL`、`EXP`、`FLOOR`、`LN`、`MOD`、`POWER`、`SQRT`（3-18 至 3-24）；SQL:2003 中 T621 的 `WIDTH_BUCKET` 在 9.0.1 中是 T612.b，见上。
- F831，带 `ORDER BY` 的 `FOR UPDATE`：“FOR UPDATE Clause”（4-503）列出了它“cannot be used with”的结构，其中没有 `ORDER BY`。只是没有说明，所以不报告。
- F441、F442 和 F801，表达式的集函数、带 `DISTINCT` 的和带外部引用的；F481，`IS NULL`（8.1.5 表 B-1 中的 SQL92 Intermediate 48）；F561，完整的值表达式；F555，秒的小数部分，只在 9.0 的日期时间类型和字面量中，作为 F051 和在 `DECLARE TABLE` 中报告：都没有自己的语法。
- E021-04 和 E021-05，`CHARACTER_LENGTH` 和 `OCTET_LENGTH`，Oracle 用 `LENGTH` 和 `LENGTHB` 代替（9.0.1 和 11.1 的表 B-2）：是函数调用，可能是用户自己的函数。

## FROM 中带宿主变量的表

`FROM` 中的表里可以有宿主变量；`run` 和 Java 都把语句按程序中的写法发给数据库。语法是 SELECT 的 `table_reference::=` 和 `join_clause::=`（SQL Language Reference 26，第 19 章第 47 到 53 页）。

- 连接：各种形式的 `JOIN`，`NATURAL JOIN`（表有别名时也可以），`CROSS APPLY`，`OUTER APPLY`，`JOIN TO ONE (...)`，以及外连接的 `PARTITION BY`。
- 表：查询，`LATERAL (查询)`，`TABLE (...)`（带或不带 `(+)`），`THE (查询)`，表函数，`(VALUES ...)`，`XMLTABLE`，`JSON_TABLE`，`ONLY (...)`，`CONTAINERS (...)`，`SHARDS (...)` 和 `HIERARCHIES (...)`。
- 表之后：`PARTITION` 和 `SUBPARTITION`（也可带 `FOR`），`SAMPLE`，`AS OF`，`VERSIONS`，`PIVOT` 和 `UNPIVOT`。
- `NATURAL`、`OUTER`、`LATERAL` 和 `APPLY` 不是 Oracle 的保留字：后面没有连接或查询时，它们仍是名字。
- 表或查询之后的 `MATCH_RECOGNIZE (...)`，包括 `row_pattern_clause::=` 的所有子句（第 60 到 64 页）。宿主变量可以在 `DEFINE` 中，它的条件就是 SQL 的条件（第 112 页）；不能在 `PATTERN` 中，因为它的语法图只有数字。`MEASURES` 中的宿主变量照样发送，由数据库决定：手册列出的度量可包含的内容有文字、列和函数，没有宿主变量（第 107 页；12.1，19-45）。Oracle Database Free 接受。在 Java 中，带 `?` 或 `{` 的模式放在驱动程序的转义 `{\ ... \}` 中发送（JDBC Developer's Guide 26，A.4.4，其中只提到 `?`），所以那里不知道解析错误的位置。
- 在动态 SQL 中，该 `PATTERN` 中的 `?` 是量词（第 62 页），不是占位符。文字、带引号的名字或注释中的 `?` 也不是。
- 凡是括号中可以写查询的地方，以及 `INSERT INTO` 之后，查询都可以以 `WITH` 开头（`with_clause`，第 64 页）；其中的查询可以是 `VALUES`（23），也可以带 `SEARCH` 和 `CYCLE`。按手册，嵌套在另一个 `WITH` 中的 `WITH` 不支持 `VALUES` 和递归，递归的 `WITH` 中也不支持嵌套的 `WITH`（第 64 页）；这样的语句照样发送，由数据库决定。`WITH` 的名字只在它自己的查询中有效，表和列的清单也是如此。
- 尚未支持，因为语法中还没有：`GRAPH_TABLE`（它有自己的模式语言），`ANALYTIC VIEW (...)`，查询中的外部表（`EXTERNAL`，其语法图中没有表达式），以及 `WITH` 中的 `FUNCTION` 或 `PROCEDURE`。这样的文本里有宿主变量时，程序被拒绝（"not understood"）；没有时，文本原样发给数据库。
- 测试：`tables_of_from_with_host_variables`、`tables_of_from_with_host_variables_with_the_database`、`names_of_tables_in_from`、`common_sql_of_oracle_is_understood`、`columns_of_queries_as_sources`、`the_pattern_of_match_recognize_in_java`、`question_marks_of_dynamic_sql_which_are_no_placeholders`。

## 带宿主变量的条件

条件的操作数是表达式，每个表达式里都可以有宿主变量，如 `:A || 'X' IS NOT NULL`；`run` 和 Java 都把语句按程序中的写法发给数据库。语法见 SQL Language Reference 26 第 6 章。

- 对一个表达式的测试：`IS [NOT] NULL`（第 21 页），`NAN` 和 `INFINITE`（第 8 页），`JSON`（第 24 页），`OF [TYPE] (...)`（第 41 页），`A SET` 和 `EMPTY`（第 12 和 13 页），`TRUE` 和 `FALSE`，也可用于括号中的条件（第 5 章第 43 页）；`MODEL` 中还有 `IS PRESENT` 和 `IS ANY`（第 10 和 11 页）。
- 与其他表达式一起：比较，包括列表的比较以及 `ANY`、`SOME`、`ALL`（第 5 到 7 页）；`BETWEEN`（第 37 页）；`LIKE`、`LIKEC`、`LIKE2`、`LIKE4` 及 `ESCAPE`（第 15 页）；`IN` 后接列表、列表的列表、查询或 `VALUES`（第 39 页；Oracle Database Free 23.26.4 只在左边是列表时接受 `VALUES`，否则报 ORA-63813）；`MEMBER` 和 `SUBMULTISET`（第 13 和 15 页）。
- 每个表达式中：`COLLATE` 加排序规则名，如 `:A COLLATE BINARY_CI LIKE ENAME`（"COLLATE Operator"，第 4 章第 4 和 5 页）；带表的模式名的列名 `SCOTT.EMP.ENAME`（第 5 章第 3 页），SQL Server 还可以带数据库名。
- `LIKE` 之前语法中没有的文本，如 `AT TIME ZONE 'UTC'`，只要其中没有宿主变量就接受。
- 语法图中没有的写法，若其中有宿主变量则拒绝（"not understood"）；没有宿主变量时，文本照样发给数据库。
- 测试：`conditions_of_expressions_are_understood`、`collations_and_names_with_a_schema_are_understood`、`like_after_text_which_is_not_read`、`conditions_of_expressions_with_host_variables`、`conditions_of_expressions_with_host_variables_with_the_database`。

## Pro*COBOL 中 Oracle 自己的 SQL

同样的语句中 Oracle 自己的 SQL 形式也以同样的方式报告：在最早有该形式的发行版之前报告，依据其 SQL Reference 的“What's New”（到 11.2 为止）或“Changes in This Release”（从 12.1 起）以及该语句的语法图（测试 `oracle_sql_of_pro_cobol` 和 `versions_of_pro_cobol`；页码在 `crates/cobaltite-grammars/src/pro_cobol/forms.rs` 和 `pro_cobol.rs` 中）。逐词比较了 SQL Reference 8.0 至 26（`reference/oracle`）：

| 形式 | 最早的发行版 |
| --- | --- |
| `SAMPLE` | 8.1.5（`sample_clause`，7-542；8.0 的 `SAMPLE` 是 `ANALYZE` 的） |
| INSERT 的表的名字（`t_alias`） | 8.1.5（7-512、7-517；8.0 的 INSERT，4-452，没有；测试 `a_name_for_the_table_of_insert_by_version`） |
| `ORDER SIBLINGS BY`；`INSERT ALL` 和 `INSERT FIRST` | 9.0（17-10；16-56） |
| `AS OF SCN`、`AS OF TIMESTAMP` | 9.2（18-4、18-6） |
| `VERSIONS BETWEEN`；`MODEL`；`CONNECT BY NOCYCLE`；`CONNECT_BY_ROOT` | 10.1（19-6；19-10；9-3；4-6） |
| `LOG ERRORS` | 10.2（17-44） |
| `PIVOT`、`UNPIVOT`；`SKIP LOCKED` | 11.1（19-7；19-13） |
| 递归 `WITH`：查询名之后的列列表 | 11.2（19-5） |
| `WITH FUNCTION` 和 `PROCEDURE`；`LATERAL`；`CROSS APPLY`、`OUTER APPLY`；查询中的 `OFFSET` 和 `FETCH FIRST` 或 `NEXT`；`MATCH_RECOGNIZE`；`IS JSON`；`JSON_TABLE` | 12.1（19-17；19-22；19-32；19-41；19-44；6-21；7-154） |
| `WINDOW` | 20（第 xxxii 页） |
| `GRAPH_TABLE`；没有 `FROM` 的 `SELECT`；`UPDATE` 和 `DELETE` 的 `FROM` 或 `USING`；`RETURNING` 中的 `OLD` 和 `NEW`；`GROUP BY ALL` | 23 |
| INSERT 的 `SET`、`BY NAME`、`BY POSITION`，以及 `VALUES` 中多于一行 | 23（第 18 章第 70 页；21 的 INSERT，18-62，没有；测试 `set_by_name_and_rows_of_insert_by_version`） |
| `PARTITION FOR`、`SUBPARTITION FOR` | 11.1（17-26） |
| `AS OF` 和 `VERSIONS` 中的 `PERIOD FOR` | 12.1（19-7） |
| `FROM` 中不带 `TABLE` 的表函数 | 18（PL/SQL Language Reference 18 的 12-56） |
| `LIKEC`、`LIKE2`、`LIKE4` | 9.0（`like_condition::=`，5-12） |
| `MEMBER OF`、`SUBMULTISET OF`；`IS A SET`、`IS EMPTY`；`IS NAN`、`IS INFINITE` | 10.1（p. xxxix；6-26、6-29；6-17、6-19；6-9） |
| 运算符 `COLLATE` | 12.2（4-3） |
| 带 `VALUES` 的 `IN` | 23（`in_condition::=`，第 6 章第 39 页） |
| 作为 `FROM` 中的表的 `VALUES` | 23（第 19 章第 48 页） |
| `QUALIFY` | 26 |
| `JOIN TO ONE` | 26（第 19 章第 47 页） |
| `ORDER BY` 的 `NULLS FIRST`、`NULLS LAST` | 8.1.6（`order_by_clause`，Oracle8i SQL Reference 8.1.6 的 7-580） |
| `FOR UPDATE` 的 `WAIT n` | 9.0（`for_update_clause`，Oracle9i SQL Reference 9.0.1 的 17-11） |
| `CREATE MATERIALIZED VIEW` | 8.1.5（`CREATE MATERIALIZED VIEW / SNAPSHOT`，Oracle8i SQL Reference 8.1.5 的 7-300） |
| `GLOBAL TEMPORARY TABLE` 及其 `ON COMMIT` | 8.1.5（`CREATE TABLE`，Oracle8i SQL Reference 8.1.5 的 7-359） |
| 虚拟列 `GENERATED ALWAYS AS (...)` | 11.1（`virtual_column_definition::=`，SQL Language Reference 11.1 的 12-9） |
| `GENERATED ... AS IDENTITY` | 12.1（`identity_clause::=`，SQL Language Reference 12.1 的 12-13） |
| `PARTITION BY HASH`；`PARTITION BY LIST` | 8.1.5（`hash_partitioning::=`，Oracle8i SQL Reference 8.1.5 的 7-365）；9.0（`list_partitioning::=`，Oracle9i SQL Reference 9.0.1 的 14-15） |
| 表达式上的索引（函数索引） | 8.1.5（`CREATE INDEX`，Oracle8i SQL Reference 8.1.5 的 7-273） |
| 作为条件的 `REGEXP_LIKE` | 10.1（第 xxxix 页，6-27） |
| `LISTAGG ... WITHIN GROUP` | 11.2（5-136） |
| `FROM` 中的 `CONTAINERS`；作为条件的 `JSON_EXISTS` 和 `JSON_TEXTCONTAINS`；带自身子句的 `JSON_VALUE` 和 `JSON_QUERY` | 12.1（19-6、19-9；6-24、6-27；7-162、7-147） |
| 分析视图的 `HIERARCHIES`；`LISTAGG` 的 `ON OVERFLOW`；带自身子句的 `JSON_ARRAY`、`JSON_ARRAYAGG`、`JSON_OBJECT` 和 `JSON_OBJECTAGG` | 12.2（19-43；7-191；7-153 至 7-159） |
| `FROM` 中的 `SHARDS`；`FROM` 中的 `ANALYTIC VIEW`；`OVER (HIERARCHY ...)`；作为条件的 `JSON_EQUAL` | 18（第 xxxii 页，19-47；19-41、19-43；5-4；6-26） |
| 带自身子句的 `JSON_MERGEPATCH`、`JSON_SERIALIZE` 和 `JSON_TRANSFORM` | 19（第 7 章第 151、165、177 页，E96310-34） |
| 带自身子句的 `JSON_SCALAR` | 20（7-176） |
| 作为条件的 `TRUE`、`FALSE`、名字或宿主变量（`BOOLEAN`）；带 `USING` 的 `VECTOR_EMBEDDING`；`<->`、`<=>` 和 `<#>` | 23（第 ii 页，第 2 章第 34 页；第 7 章第 490 页；第 4 章第 2 页） |
| 视图的 `WITH READ ONLY`、`WITH CHECK OPTION` | 8.0.5（CREATE VIEW，Oracle8 SQL Reference 8.0.5 的 4-364） |
| `DELETE`、`INSERT` 和 `UPDATE` 的子查询的 `WITH READ ONLY`、`WITH CHECK OPTION` | 8.1.5（DELETE，`dml_table_expression_clause::=`，Oracle8i SQL Reference 8.1.5 的 7-438） |
| `CREATE TABLE` 的 `ORGANIZATION HEAP` 和 `INDEX` | 8.0.5（CREATE TABLE，Oracle8 SQL Reference 8.0.5 的 4-308） |
| 带 `KEEP`、`NOKEEP`、`SESSION` 或 `GLOBAL` 的 `CREATE SEQUENCE`；`SHARING`；`SCALE`、`EXTEND`、`NOEXTEND` 或 `NOSCALE`；`SHARD`、`NOSHARD` 或 `IF NOT EXISTS` | 12.1（`create_sequence::=`，SQL Language Reference 12.1 的 15-97）；12.2、18（15-3）；19（第 3 页） |

`ROLLBACK ... FORCE` 和 `ALTER SESSION SET` 早于 8.0：Precompilers 1.8 指南有它们（附录 F "ROLLBACK (Executable Embedded SQL)"；第 3 章 ALTER SESSION SET），Oracle8 SQL Reference 8.0.5 也有；不带上述选项的 `CREATE SEQUENCE` 同样如此（4-281）。这些以及上表的 `WITH READ ONLY`、`ORGANIZATION` 和 `CREATE SEQUENCE` 各行属于测试 `versions_of_pro_cobol`。

最后几行由测试 `versions_of_pro_cobol` 检查；SQL Language Reference 23ai 的语法图名称所对应的常见 SQL（`SELECT`、DML 和 DDL 都必须理解）由 `common_sql_of_oracle_is_understood`（crates/cobaltite-parser/tests/sql_syntax.rs）测试。

本表中的 SQL/JSON 函数都有语法规则；它们的子句（各按自己的发行版）以及 PL/SQL 禁止在表达式中使用的内容，见 [compatibility-notes.md](../../dialects/compatibility-notes/procobol.md#the-other-sqljson-functions)。

预编译器的 `FETCH`（`FETCH NEXT C`、`FETCH NEXT ROWSET FROM C FOR n ROWS`）不是行限制子句，分析视图的 `QUALIFY(...)`（12.2）也不是 26 的 `QUALIFY`。语法在表之后接受闪回子句（`AS OF`、`VERSIONS BETWEEN`）和连接的分区，所以它们都不会被当作别名；`CONNECT BY` 的 `PRIOR`、`INSERT ALL` 和 `GROUP BY ALL` 的 `ALL`，以及 `UPDATE` 和 `DELETE` 连接用的 `FROM` 或 `USING` 不是名字，所以不会作为 PL/SQL 保留字报告。

其余形式按各发行版的 SQL Reference 判定（测试 `oracle_sql_of_pro_cobol`）。

报告，因为没有哪个名字有这种语法：

- 带有自身子句的函数调用：括号中紧跟在值后面的单词，或紧挨在字符串前面的单词，如 `JSON_VALUE(D, '$.a' RETURNING NUMBER)`。用户函数的形式是 `name ( [DISTINCT | ALL] expr, ... )`，不能有这些（user_defined_function::=，SQL Reference 9.2 的 6-222）。
- 作为条件的 `REGEXP_LIKE`、`JSON_EXISTS`、`JSON_TEXTCONTAINS` 或 `JSON_EQUAL` 调用。23 之前用户函数不能作为条件："Oracle SQL does not support calling of functions with boolean parameters or returns"（9.2 的 6-222）。
- 单独作为条件的 `TRUE`、`FALSE`、名字或宿主变量，如 `WHERE TRUE` 或 `CASE WHEN :X THEN`：23 之前没有值能作为条件。
- 作为 `FROM` 中的表的 `CONTAINERS(...)` 和 `SHARDS(...)`，以及 `HIERARCHIES (...)`、`ANALYTIC VIEW (...)` 和 `OVER (HIERARCHY ...)`：在各自的发行版之前，表引用和窗口都没有这种形式。

不报告，因为它们可能是名字；预编译器接受它们，由数据库判断：

- 括号中只有表达式的调用，如 `REGEXP_SUBSTR(A, 'x')`、`JSON_VALUE(D, '$.a')` 或 `VECTOR_DISTANCE(A, B, COSINE)`。用户函数的语法相同，"anywhere SQL functions can appear"（9.2 的 6-222）。
- `CONNECT_BY_ISCYCLE` 和 `CONNECT_BY_ISLEAF`（10.1），以及作为值的 `TRUE` 和 `FALSE`（23）。它们都不在之前各发行版的保留字中（9.2 的附录 C，C-1 至 C-4），所以都可以是列或没有参数的函数（Name Precedence，9.2 的 6-224）。
- 从 23 起，作为条件的任何函数调用，因为那时函数可以返回 `BOOLEAN`。

SQL Language Reference 26 第 7 章中其他带有自身子句的函数也同样报告，按其 SQL Reference 首次带有这些子句的发行版（同一测试，页码在 `forms.rs` 中）。只有表达式的调用不报告，同上。

| 函数或子句 | 首个发行版 |
| --- | --- |
| `TRANSLATE ... USING`、`CHR ... USING NCHAR_CS` | 8.0.5（Oracle8 SQL Reference 8.0 的 3-48、3-25） |
| `EXTRACT (datetime)`，如 `EXTRACT(YEAR FROM D)`；`KEEP (DENSE_RANK FIRST ...)` | 9.0（6-57；6-59） |
| `XMLAGG`、`XMLCOLATTVAL`、`XMLELEMENT` 及其 `XMLATTRIBUTES`、`XMLFOREST` | 9.2（6-210 至 6-217） |
| `FIRST_VALUE` 和 `LAST_VALUE` 括号中的 `IGNORE NULLS` | 10.1（7-79） |
| 带 `USING` 的 `PREDICTION`、`PREDICTION_COST`、`PREDICTION_DETAILS`、`PREDICTION_PROBABILITY`、`PREDICTION_SET`、`CLUSTER_ID`、`CLUSTER_PROBABILITY`、`CLUSTER_SET`、`FEATURE_ID`、`FEATURE_SET`、`FEATURE_VALUE`；`XMLPARSE`、`XMLPI`、`XMLQUERY`、`XMLROOT`、`XMLSERIALIZE`、`XMLTABLE` | 10.2（5-29 至 5-126；5-227 至 5-232） |
| `COLLECT ... ORDER BY`、`PREDICTION_BOUNDS`、`XMLCAST`；作为条件的 `XMLEXISTS` | 11.1（5-49、5-179、5-334；5-344） |
| `RESPECT NULLS`，参数之后或 `LAG`、`LEAD` 中的 `IGNORE NULLS`；`NTH_VALUE` 的 `FROM FIRST` 或 `LAST` | 11.2（5-103、5-124、5-167） |
| `CLUSTER_DETAILS`、`CLUSTER_DISTANCE`、`FEATURE_DETAILS`；带 `OVER` 的数据挖掘函数 | 12.1（7-44、7-48、7-111；p. xxxiii） |
| `DEFAULT ... ON CONVERSION ERROR` 和 `CAST` 中的格式；`VALIDATE_CONVERSION`、`APPROX_MEDIAN`、`APPROX_PERCENTILE`（`DETERMINISTIC`）、`FEATURE_COMPARE` | 12.2（p. xxxvi、7-51；7-395、7-30、7-33、7-119） |
| 带 `PARTITION BY` 和 `ORDER BY` 的 `APPROX_RANK` | 18（7-40） |
| `FROM_VECTOR`、`VECTOR_SERIALIZE`（`RETURNING`）、`VECTOR_CHUNKS`、`TIME_BUCKET`（`ON OVERFLOW`） | 23（第 7 章第 168、493、477 和 412 页） |
| 带 `PASSING` 的 `GRAPHQL` | 26（第 7 章第 194 页） |

该章的其他函数括号中只有表达式或字符串，如 `DATEADD (DAY, 1, D)` 和 `CALENDAR_YEAR (D)`（26）。这些子句中被语法当作名字的词，即 `EXTRACT` 的字段、调用中 `ORDER BY` 之后的 `ASC` 和 `DESC`、数据挖掘函数的 `INTO`，不作为 PL/SQL 保留字报告。

SQL 宏（19）由 `SQL_MACRO` 声明，它 "can appear in the following SQL statement: CREATE FUNCTION Statement"（"SQL_MACRO Clause"，PL/SQL Language Reference 19 第 13 章第 154 页，E96448-09）。程序可以嵌入 `CREATE FUNCTION`（"Creating Stored Subprograms"，Programmer's Guide 19 的 6-16，8.0.5 至 26 相同），因此在那里：

- 19 之前报告 `SQL_MACRO`；
- 21 之前报告 `SQL_MACRO (SCALAR)` 和 `SQL_MACRO (TABLE)`，带或不带 `TYPE =>`（PL/SQL Language Reference 21c 的 14-166）；
- 宏的调用不报告，因为它与任何函数的调用相同：在 `FROM` 中（表宏），或从 21 起在其他函数可以出现的地方（标量宏）。

Pro*COBOL 可以嵌入创建 PL/SQL 单元的语句，可带或不带 `OR REPLACE` 以及 `EDITIONABLE` 或 `NONEDITIONABLE`（Pro\*COBOL Programmer's Guide 10.2，"Creating Stored Subprograms"，6-15、6-16；PL/SQL Language Reference 23 第 15 章）：

| 单元 | 在程序中 | 数据库收到的文本 |
| --- | --- | --- |
| `PROCEDURE`、`FUNCTION`、`PACKAGE`、`PACKAGE BODY`、`TYPE BODY`、带块的 `TRIGGER` | 静态 | 最后一个 `END` 之后带分号 |
| `TYPE`、带 `CALL` 的 `TRIGGER` | 静态 | 末尾不带分号 |
| 任何单元 | `EXECUTE IMMEDIATE` 或 `PREPARE` 的文本 | 与程序中的一样：以 `END` 结束的单元在那里需要自己的分号，否则数据库把它创建为无效；带 `CALL` 的触发器则不能有分号 |

- 语法按 PL/SQL 的规则解析包，因此 `:=` 是赋值而不是宿主变量。
- 触发器的 `:NEW` 和 `:OLD` 只能用 `EXECUTE IMMEDIATE`，或 `PREPARE` 加 `EXECUTE`。在静态语句中冒号后的名字是宿主变量，`:NEW.A` 会作为未定义而被拒绝。
- 编译不通过的单元不是错误："The failure generates a warning, not an error"（6-16）。数据库把它保留为无效。静态 `CREATE` 过程、函数、包或包体之后，SQLCODE 是 0，SQLSTATE 是 01000，SQLWARN0 和 SQLWARN5 是 "W"（8-9），`WHENEVER SQLWARNING` 和 ORASTXTF 为 2 的 ORACA 都会看到它。
- 数据库以同一警告 ORA-24344 结束其他语句时，指南没有说明这些字段的值：`CREATE` 类型、类型体或触发器，`CREATE FORCE VIEW`，`ALTER ... COMPILE`，以及 `EXECUTE IMMEDIATE` 或 `PREPARE` 的任何文本。这是 `USQ120` 点：默认情况下，数据库执行该语句之后程序停止。`--unspecified USQ120=measured` 设置同样的标志，并给出警告（[未写明的行为](../../unspecified-behaviour.md)）。
- 使用描述文件的回答时，`sqlwarn = [5]` 设置这两个标志。没有 `sqlstate = "01000"` 时，SQLSTATE 仍为 00000：

  ```toml
  [[sql]]
  statement = "CREATE PROCEDURE P1 ..."
  sqlcode = 0
  sqlstate = "01000"
  sqlwarn = [5]
  ```

测试：`the_units_of_plsql_which_a_program_makes_6_15_8_9` 和 tests/oracle/packagebody（数据库；run、编译后的程序和 Java）、`create_package_body_of_pro_cobol`、`sqlwarn5_by_an_answer_8_9`、`replace_in_exec_sql_is_no_replace_statement`。

以下也按决定不报告：

- 按别名或位置的 `GROUP BY`（23）。其语法（名字或常量）与旧发行版相同；23 之前由数据库判断名字，常量作为值；从 23 起，位置只在参数 `group_by_position_enabled` 为 true 时才算，默认为 false（SQL Language Reference 23ai 的 "Changes in This Release" p. ii，以及第 19 章 SELECT 的 "Restrictions on the GROUP BY Clause"）。

## Pro*COBOL 中必须先声明的内容

以下内容在运行前被拒绝，因为预编译器不会为它们生成程序。“之前”指源代码中的位置，不是控制流的顺序。

- 在游标的 `DECLARE CURSOR` 之前对它执行 `OPEN`、`FETCH`、`CLOSE` 或 `CURRENT OF`（Pro\*COBOL Programmer's Guide 10.2，5-10、E-18）。
- 两个游标的名字前 31 个字符相同：只有这些字符有效（5-9），所以是同一个游标声明了两次。
- 对 `FOR UPDATE` 的游标使用 `WITH HOLD`（3-11、E-18）；源代码中任何地方用于 `CURRENT OF` 的游标也一样，因为预编译器会给它加上 `FOR UPDATE`（3-16）。
- 在名字的 `DECLARE ... DATABASE` 之前用它写 `AT` 或 `CONNECT ... AT`（3-5、E-19）。`AT` 之后的宿主变量不需要声明。
- 带 `RELEASE` 的 `ROLLBACK TO` 保存点和 `ROLLBACK FORCE`（3-14、E-56、E-57）。

**受此影响的程序。** 示例是 `apps/cobaltite-cli/tests/oracle-statements/` 的程序，它们显示现在的结果。`PST-380` 至 `PST-389` 在 `crates/cobaltite-interp/tests/sql/ref_data.rs` 中，`PST-390` 起的在同一目录的 `cases.rs` 和解析器的 `sql_insert.rs`、`sql_syntax.rs` 中。

| 程序的写法 | 原来的结果 | 现在的结果 | 处理办法 | 示例 |
| --- | --- | --- | --- | --- |
| 在源代码中于 `DECLARE` 上方使用游标 | 可以运行 | 运行前拒绝 | 把 `DECLARE` 移到上面；控制流不必经过它 | `PST063`、`PST224` |
| 有两个只在第 31 个字符之后不同的游标名 | 两个游标 | 运行前拒绝 | 改其中一个名字，使它更早就不同 | `PST064`、`PST226` |
| 声明 `WITH HOLD ... FOR UPDATE` 的游标 | 可以运行 | 运行前拒绝 | 去掉 `WITH HOLD`，或者用 ROWID 代替 `CURRENT OF`（7-14） | `PST067` |
| 声明 `WITH HOLD` 的游标，并把它用于 `CURRENT OF` | 可以运行 | 运行前拒绝 | 去掉 `WITH HOLD`，或者用 ROWID 代替 `CURRENT OF`（7-14） | `PST268` |
| 用没有 `DECLARE DATABASE` 的名字写 `AT` | 可以运行 | 运行前拒绝 | 在它上方加上 `EXEC SQL DECLARE <名字> DATABASE END-EXEC` | `PST123`、`PST233` |
| 用 `ROLLBACK TO ... RELEASE` 结束事务 | 可以运行 | 运行前拒绝 | 使用 `ROLLBACK WORK RELEASE`，或者不带 `RELEASE` 的 `ROLLBACK TO` | `PST142`、`PST147` |
| 执行占位符出现两次的动态块，只给出一个宿主变量 | 两处都用这个值 | 程序在 `EXECUTE` 处停止（`USQ123`），消息说明应该怎么写 | 每次出现都给出一个宿主变量（9-22）：块最多给其中一处赋值时可以重复同一个（`:A := :A + 1` 用 `USING :X, :X`），给两处赋值时要用不同的宿主变量 | `PST240`、`PST239`、`PST238` |
| 执行给两个占位符赋值的动态块，而两处给出同一个宿主变量 | 最后一处的值；两处名称相同时程序停止 | 程序在 `EXECUTE` 处停止（`USQ125`） | 每一处都给出自己的宿主变量 | `PST262`、`PST275`、`PST272` |
| 动态块写入一个占位符，之后只读取另一个名称不同的占位符，而两处给出同一个宿主变量 | 宿主变量保持原来的值 | 块写入的值 | 不需要；要保留原来的值时使用第二个宿主变量 | `PST276` |
| 使用答案（`--input`）运行，给动态语句的宿主变量多于或少于占位符 | 得到答案 | 程序在 `EXECUTE` 或 `OPEN` 处停止（`USQ123`），与使用数据库时相同 | 每个占位符给出一个宿主变量（9-11） | `PST084`、`PST096` |
| 用大于 WITH MAX 的 `VALUE` 设置描述符的项，或者用 `VALUE` 0 取得项 | 程序停止 | -2147，程序继续运行 | 给出 1 到 WITH MAX 的数；检查 SQLCODE | `PST110`、`PST111` |
| 用大于 WITH MAX 的 `VALUE` 从描述符取得项 | 1403 | 程序在 `GET` 处停止（`USQ124`） | 只取得 COUNT 以内的项，或者用 `--unspecified USQ124=unguaranteed` 接受 1403 | `PST254`、`PST263` |
| 在描述符中设置大于 WITH MAX 的 `COUNT` | 程序停止 | -2148，程序继续运行；COUNT 不变 | 用更大的 WITH MAX 分配描述符；检查 SQLCODE | `PST112` |
| 描述列数多于 WITH MAX 的语句 | 程序停止 | 程序停在 DESCRIBE（`USQ161`） | 用更大的 WITH MAX 分配描述符，或用 `--unspecified USQ161=unguaranteed`，此时 COUNT 为 -n、SQLCODE 0，并给出警告 | `PST114`、`PST256`、`PST257` |
| Method 4 的名字比 MAX-VNAMEL 长 | 程序在 DESCRIBE 处停止（`USQ030`） | 名字截断到 MAX-VNAMEL；程序在此后的 DESCRIBE 之后读取该 CUR-VNAMEL 时停在那里（`USQ160`） | 不读取 CUR-VNAMEL 时无需处理；否则不要读取 CUR-VNAMEL，或用 `--unspecified USQ160=unguaranteed`，此时 CUR-VNAMEL 为所存截断名的完整字符数，并给出警告 | `PST-401` 至 `PST-416` |
| 项目文件或命令行设置 `USQ030` 或其旧名 `unspecified.sql.describe-name-too-long` | 设置被接受 | 运行前拒绝：`USQ030 is no longer a point, so remove this setting: ...` | 删除该设置 | `retired_usq030_setting_is_refused` |
| 在描述符中设置 `COUNT = 0` | 0 | -2148；COUNT 不变 | 给出项数；没有项时不写 `USING` | `PST113`、`PST255` |
| 在描述符中设置 `LENGTH = 0` | 0 | -2150；该语句什么也不设置 | 给出宿主变量的长度 | `PST258` |
| 使用没有分配的描述符，或者分配两次 | 程序停止 | -2145 或 -2146，程序继续运行 | 检查 SQLCODE，或者让 WHENEVER SQLERROR 生效 | `PST108`、`PST259` |
| 在一次 `CALL` 中对参数使用 `REF`，在之后带有其他实参的 `CALL` 中使用该描述符 | 使用后一次 `CALL` 的实参 | 使用执行 `SET` 的那次 `CALL` 的实参 | 要使用每次 `CALL` 的实参，就在每次 `CALL` 中重复 `SET` | `PST-380`、`PST-389` |
| 在被调用程序中对参数使用 `REF` 或 `DATA`，在调用者中使用该描述符 | 程序停止；在 Java 中值丢失 | 使用该实参 | 无需处理 | `PST-381`、`PST-383`、`PST-385` |
| 对某项使用 `REF` 之后，用 `SET ADDRESS OF` 移动它所在的记录 | 使用新位置 | 使用 `SET` 时的位置 | 在 `SET ADDRESS OF` 之后重复 `SET` | `PST-384` |
| 对参数化节的参数使用 `REF`，在 `PERFORM` 之后使用该描述符 | 程序停止；在 Java 中值丢失 | 使用实参；Java 翻译会拒绝 | 要翻译成 Java，就对该项本身使用 `REF` | `PST-400` |
| 描述符中有 `REF`，而该项的程序已被 CANCEL，或该项属于已结束调用的 LOCAL-STORAGE | 程序继续，值丢失 | 程序在 `FETCH`、`EXECUTE` 或 `OPEN` 处停止 | 把该项放在 WORKING-STORAGE 中，并且不使用 `CANCEL` | `PST-386` |
| 使用 `INSERT ... SET`、`BY NAME` 或 `BY POSITION`，或者在 `VALUES` 的第一行之后有宿主变量 | 运行之前拒绝（前三种仅在含有宿主变量时） | 由数据库执行；23ai 之前的数据库返回自己的错误 | 无需处理 | `PST-390` 至 `PST-393` |
| 同上，在严格模式下按 23 之前的版本检查 | 报告「not understood」，或不报告 | 报告为该版本没有的形式 | 设置所用的版本，或改用一行的 `VALUES` 或查询 | `PST-395` |
| 使用系统权限的 `GRANT` 或 `REVOKE`、带 `IDENTIFIED BY` 的 `GRANT`，或以前不能识别的其他 `GRANT` 形式 | 运行之前以「not understood」拒绝 | 由数据库执行 | 无需处理 | `PST-399` |
| 执行带 RETURNING 的动态 INSERT、UPDATE 或 DELETE，把其宿主变量写在 `USING` 中 | -925 | 程序在 `EXECUTE` 处停止 | 使用 `INTO DESCRIPTOR` | `PST249`、`PST105` |

一个宿主变量可以对应块的几个占位符（6-14）。它得到块写入的那个占位符的值；块只读取的占位符不给出值（9-22，`PST239`、`PST271`）。如果块给其中两个赋了不同的值，没有页面说明它保留哪一个（`USQ125`）：

- 块的文本给两者都赋值时，程序在块执行之前停止，数据库什么也不做（`PST262`、`PST275`）。
- 两者都是调用的参数时，程序在块执行之后停止，消息说明块已经执行。块已提交的内容保留在数据库中（`PST273`）；其他更改因程序没有 COMMIT 就结束而回滚（3-14，`PST272`）。一个宿主表用于两个 OUT 参数（`PST278`），或用于一个 IN OUT 参数和一个 OUT 参数（`PST277`）时也是如此；用于一个 IN 参数和一个 OUT 参数时，它得到 OUT 参数的值（`PST274`），自治块中也是如此（`PST279`）。为此在块执行之前询问数据库；数据库此时给出的错误（例如连接中断）就是该 `EXECUTE` 的错误。
- 用 `--unspecified USQ125=unguaranteed` 时，宿主变量取块赋值的最后一个占位符的值，并给出警告（`PST264`、`PST266`）。

测试：`what_pro_cobol_refuses_by_the_source_5_9_5_10_3_5_3_11_3_14`、`declared_in_another_program_of_the_source_5_10_3_5_e_18`、`declarations_of_pro_cobol_in_a_copybook`、`another_number_of_host_variables_9_11_9_22_usq123`、`programs_which_are_refused`。

## 同一源文件的程序

游标和已准备的语句可以由同一源文件中的所有程序使用，并且一个游标在其中只能声明一次。三种预编译器的文档都这样说明。如果查询带有宿主变量，在 `DECLARE` 所在程序以外的程序中执行 `OPEN` 会被拒绝（报错），因为没有说明此时指的是哪些宿主变量，除非 `OPEN` 带有 `USING`。`USING` 的宿主变量按一一对应给出查询中宿主变量的值，与 Db2 SQL Reference 中的 `DECLARE CURSOR` 相同；在条目中它们仍使用查询中的名字。

## COMMIT 之后，以及 SQLCA

在 `COMMIT` 之后，不带 `WITH HOLD` 的游标，以及在 `ROLLBACK` 之后的任何游标，可能关闭也可能不关闭，取决于数据库。所以此时 `FETCH` 需要自己的条目。出于同样的原因，打开已打开的游标是错误。

`SQLCA` 的拷贝簿必须能被找到，需要 `--preprocess`，内置的则需要 `--sql`。使用 `--sql hirdb` 时，不需要拷贝簿它也存在，因为 HiRDB 的预处理器会加入它；所有程序中是同一个。对于地址为 64 位的方言，它被拒绝（报错），因为其中的数字取决于操作系统。

- [Pro*COBOL 的 SQLCA 与回答](sqlca.md)
- [Pro*COBOL 的选项](procobol-options.md)
- [Pro\*COBOL 的数据库](databases.md#procobol-的数据库)
- [COBOL 常用的数据库](databases.md#cobol-常用的数据库)
- [PL/SQL 解释器](interpreters.md#plsql-解释器)
- [T-SQL 解释器](interpreters.md#t-sql-解释器)
- [OpenESQL](openesql.md)
