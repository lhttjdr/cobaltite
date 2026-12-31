# PL/SQL 和 T-SQL 解释器

[English](../../../using/input/interpreters.md) · 简体中文 · [日本語](../../../ja/using/input/interpreters.md)

本文是英文版 [`docs/using/input/interpreters.md`](../../../using/input/interpreters.md) 的翻译，以英文版为准。

属于 [描述程序的输入](README.md)。相关：[文档目录](../../README.md#文档目录)

## PL/SQL 解释器

PL/SQL 是 Oracle 对其过程语言（procedural SQL）的专名，不是通用术语；下文的 `plsql = "interpreter"` 只针对 Oracle 的 PL/SQL。SQL 标准的过程语言是 SQL/PSM（ISO/IEC 9075-4），其他数据库各有名称：

- PostgreSQL：PL/pgSQL（另有 PL/Python、PL/Perl、PL/Tcl 等，统称 PL/*）；
- SQL Server 与 Sybase：T-SQL，存储过程属于该语言的一部分；
- Db2：SQL PL；MySQL 与 MariaDB：存储程序（stored programs / stored routines），风格接近 SQL/PSM；
- Informix：SPL（也支持 SQL/PSM）；Teradata：SPL；SAP HANA：SQLScript；Snowflake：Snowflake Scripting；BigQuery：GoogleSQL scripting。

`plsql = "interpreter"` 时，由 Cobaltite 自己的解释器（crates/cobaltite-plsql）代替数据库执行 PL/SQL 块：

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"
```

- 只有这样才用解释器：没有 `[database]`，或 `plsql` 为其他值时，块与其他语句一样处理（有 `connect` 交数据库，没有则由答案回答）。
- 有 `connect` 时，其他语句交给数据库；没有时由文件中的答案回答。
- 解释器的版本取自 `kind`，与 Pro\*COBOL 的 release 无关。支持 19、21、23 和 26：19 和 21 的文本取自各自版本的 Error Help 页面和 Database Error Messages，23 和 26 的文本在 Oracle AI Database 26ai Free（23.26.4）上实测（[evidence.md](../../evidence/plsql.md#plsql-versions)）。`kind` 不带版本或带其他版本时拒绝，消息中列出支持的版本。对 19，随 21c 出现的 `FOR` 扩展迭代器和限定表达式的 `OTHERS` 都拒绝。
- 块中的静态 SQL 也一样，交给数据库或答案（见下）。
- 存储过程、函数和包（Pro\*COBOL 6-16 的 CREATE [OR REPLACE] PROCEDURE、FUNCTION、PACKAGE 和
  PACKAGE BODY 以及 DROP）保存在连接的会话中：块调用它们，SQL 的 CALL 也运行它们，动态 SQL 中的也一样（[预编译的 CALL](databases.md#procobol-prepared-call)），其中的 SQL
  语句与块一样执行；块和包中的重载按实参类型选择（[evidence.md](../../evidence/plsql.md#plsql-stored)、
  [evidence.md](../../evidence/plsql.md#plsql-overloads)）。NOCOPY、AUTHID 以及 OR REPLACE 和 EDITIONABLE
  以外的 CREATE 子句予以拒绝。
- 解释器只有程序自己创建的单元。使用或 DROP 只在数据库中存在的单元时拒绝，消息给出名称：`…, which the database has and the interpreter of PL/SQL does not`。对这样的单元执行 CREATE OR REPLACE 也拒绝；不带 OR REPLACE 的 CREATE，或种类不同的 CREATE，是 ORA-00955，与模式中的表或其他对象同名时也一样。这样的块可以用 `plsql = "database"` 执行。
- 过程、函数和包各占一个名称：CREATE OR REPLACE 即使参数不同也会替换原来的单元，同名的其他种类是 ORA-00955。
- CREATE 和 DROP 会提交 `connect` 的数据库中此前的更改，失败时也一样；但没有名称时（ORA-04050）不提交。
- 不能编译的单元仍然存在，与 Oracle 相同：CREATE 以警告结束（[SQLWARN5](sql.md)），CALL 它是 ORA-06575，在块中使用它是 PLS-00905。数据库中没有这个单元，所以 USER_ERRORS 中没有它的错误。包体缺失或不能编译的包，使用时拒绝。程序本身用 EXECUTE IMMEDIATE 执行 CALL 来调用程序所创建的单元会运行它；在块中，这样的 EXECUTE IMMEDIATE 会被拒绝，请直接在块中调用该单元。
- 块以错误结束或被拒绝时，它在 `connect` 的数据库中自最后一次 COMMIT 或 ROLLBACK 以来的更改都不保留，与 Oracle 相同。CALL 和 EXECUTE IMMEDIATE 的块也一样，但子程序以没有处理程序接收的 NO_DATA_FOUND 结束时，没有手册说明 CALL 的结果。这是 `UPL003` 点，予以拒绝；`--unspecified UPL003=measured` 与 Oracle Database Free 23.26.4 相同：不是错误，更改保留，宿主变量得不到值。为此解释器设置名为 `COBALTITE$BLOCK1` 等的保存点（[evidence.md](../../../evidence/plsql.md#plsql-transactions)）。如果 EXECUTE IMMEDIATE 调用的数据库过程中有 COMMIT，此后失败的块会被拒绝，并给出两个错误（ORA-01086）；COMMIT 之后的更改会留下，直到程序执行 ROLLBACK。
- 不带格式的转换以会话为准（[evidence.md](../../../evidence/plsql.md#plsql-territories)）：
  - 有 `connect` 时，日期和时间戳格式、小数点字符、货币符号、一周的第一天和时区取自 NLS_LANG 和 ALTER SESSION，后者可以由程序执行，也可以在块中用 EXECUTE IMMEDIATE 执行。
  - 没有 `connect` 时取 NLS_LANG 的地区；没有 NLS_LANG 时取 AMERICA。手册写明的设置直接使用：AMERICA 的格式和字符，JAPAN 和 GERMANY 的小数点字符和组分隔符，GERMANY 的货币符号和一周的第一天，FRANCE 的小数点字符。
  - 其余的是 `UPL004` 点，予以拒绝：AMERICA 以外各地区的日期和时间戳格式，AMERICA 的一周的第一天（`TO_CHAR(D, 'D')`），以及 CHINA 和 UNITED KINGDOM 的全部设置。`--unspecified UPL004=measured` 使用 Oracle Database Free 23.26.4 的设置，并给出警告。其他任何地区，需要这些设置的转换在每一级都予以拒绝。
  - 没有 `connect` 时，对 NLS 参数或 TIME_ZONE 执行 ALTER SESSION 之后，这样的转换也予以拒绝，因为此时无从得知设置。在块中用 EXECUTE IMMEDIATE 执行这样的语句或 CALL DBMS_SESSION 会被拒绝。
  - 予以拒绝的有：日期语言不是 AMERICAN 时的月份和星期名称、AM 和 AD；按语言比较文本的 NLS_COMP 和 NLS_SORT；GREGORIAN 以外的历法；NLS_LENGTH_SEMANTICS = CHAR 时的 CHAR 或 VARCHAR2。
  - 数据库的 DATE 和 TIMESTAMP 列完整地放入变量，包括时间和世纪；放入 VARCHAR2 时用会话的格式。公元 1 年以前的日期会被拒绝。
  - WITH TIME ZONE 和 WITH LOCAL TIME ZONE 的列是会话格式（NLS_TIMESTAMP_TZ_FORMAT、NLS_TIMESTAMP_FORMAT）的文本。放入 DATE 或 TIMESTAMP 变量时，如果格式没有带世纪和纪元的年份（SYYYY；YYYY 对公元 44 年和公元前 44 年相同），或缺少值的其他部分，就予以拒绝，默认格式就是如此；RETURNING INTO TIMESTAMP 变量也一样。列表中单独的 SYSTIMESTAMP 和 CURRENT_TIMESTAMP 可以接受，因为世纪是已知的，但含有 UNION、INTERSECT、MINUS 或 EXCEPT 的查询除外。请在查询中使用带完整格式的 TO_CHAR，或执行 `ALTER SESSION SET NLS_TIMESTAMP_TZ_FORMAT = 'SYYYY-MM-DD HH24:MI:SS.FF TZR'`。
  - 无论 NLS_LANGUAGE 是什么，错误消息都是英文。
- 受影响的程序：使用 `plsql = "interpreter"` 并依赖以下某一点的程序。“以前”指没有这条规则的版本的结果。

  | 程序 | 以前 | 现在 | 处理方法 |
  | --- | --- | --- | --- |
  | 用不同的参数再次创建过程或函数 | CREATE OR REPLACE 增加一个重载 | 替换原来的；用旧参数调用是 PLS-00306（SQLCODE -6550） | 使用两个名称，或放进包中 |
  | 创建不能编译的单元 | CREATE 以 SQLCODE -6550 结束 | SQLCODE 为 0，SQLWARN5 为 `W`；CALL 是 ORA-06575 | 检查 SQLWARN5 |
  | 有未提交的更改时执行单元的 CREATE 或 DROP | 更改仍未提交 | 更改被提交，之后的 ROLLBACK 不能撤销 | 在更改之前执行 CREATE 和 DROP |
  | NLS_LANG 的地区不是 AMERICA，或执行了 ALTER SESSION，并且转换不带格式 | 使用 AMERICA 的格式 | 使用会话的格式；没有 `connect` 且没有手册写明格式时拒绝（`UPL004`） | 在 TO_CHAR 和 TO_DATE 中写明格式，或使用 `measured` |
  | 没有 `connect`，也没有 NLS_LANG 或地区为 AMERICA，并使用格式元素 D | 星期日为 1 | 拒绝（`UPL004`） | 使用 `measured` 或 `connect` |
  | CREATE 的最后一个 END 没有 `;` | 自动补上 `;` | 成为不能编译的单元：SQLWARN5 为 `W` | 写成 `END;` |
  | 创建的单元与 `connect` 的模式中已有的名称相同 | 解释器有自己的单元 | ORA-00955；同种类的 OR REPLACE 被拒绝 | 换一个名称，或使用 `plsql = "database"` |
  | CALL 因 NO_DATA_FOUND 结束的过程 | SQLCODE -1403，更改保留 | 拒绝（`UPL003`） | 在过程中处理该异常，或使用 `measured` |
  | 有 `connect` 时，把带时区的列放入 TIMESTAMP 或 DATE 变量 | 世纪可能错误 | 会话的格式缺少某一部分时拒绝 | 在查询中使用 TO_CHAR，或使用含 SYYYY 的格式 |
  | 在 EXECUTE IMMEDIATE 的 USING IN OUT 中使用宿主变量，或在另一个 EXECUTE IMMEDIATE 的文本中这样使用绑定变量 | 得到新值；Oracle Database Free 保留旧值 | 拒绝（`UPL005`） | 在 USING 中使用块的变量，然后 `:H := V;`；或用 `measured` 取旧值，用 `unguaranteed` 取新值 |

  - 下面的程序在 `NLS_LANG = "JAPANESE_JAPAN.AL32UTF8"` 和 `--unspecified UPL004=measured` 时显示其后的各行。没有该选项时，它在最后一个块结束。以前是 `GREET     0`、`WRONG -6550`、`31-DEC-99`：

    ```cobol
               EXEC SQL CREATE OR REPLACE PROCEDURE GREET(A VARCHAR2) IS
                 BEGIN NULL; END; END-EXEC
               EXEC SQL CREATE OR REPLACE PROCEDURE GREET(A VARCHAR2,
                 B VARCHAR2) IS BEGIN NULL; END; END-EXEC
               EXEC SQL EXECUTE BEGIN GREET('Ann'); END; END-EXEC
               MOVE SQLCODE TO SHOWN
               DISPLAY "GREET" SHOWN
               EXEC SQL CREATE PROCEDURE WRONG IS
                 BEGIN NOWHERE; END; END-EXEC
               MOVE SQLCODE TO SHOWN
               DISPLAY "WRONG" SHOWN " " SQLWARN5
               EXEC SQL EXECUTE
                 BEGIN :TODAY := DATE '1999-12-31'; END;
               END-EXEC
               DISPLAY TODAY
    ```

    ```
    GREET -6550
    WRONG     0 W
    99-12-31
    ```

  - 测试：`the_example_of_units_and_formats_by_the_interpreter`（`apps/cobaltite-cli/tests/guide_sqlerrd.rs`）。
- 重载名称的参数在 PLS_INTEGER 与 NUMBER 上不同，而实参是对 NULL 的 NVL、GREATEST 等（`P(NVL(NULL, 5))`）时，予以拒绝：
  `a call of the overloaded P with an argument whose type is not known before it runs, such as a CASE with results of different types, or a function whose numeric type was not measured`。请先把值放入所需类型的变量，再传该变量。
- 子程序有 `OUT CHAR` 或 `IN OUT CHAR`（或 NCHAR）参数，而实参不是 CHAR 时，在块执行之前拒绝；存储子程序和 CALL 也一样：
  `not supported yet in PL/SQL: an OUT or IN OUT parameter of CHAR or NCHAR whose argument is of another type, as no manual tells its length`（`UPL001`）。
  - `--unspecified UPL001=measured` 取实参的长度，与 Oracle Database Free 相同，并给出警告（[手册未规定的行为](../../unspecified-behaviour.md#plsql-解释器的点)）。它适用于块中的变量。宿主变量至少按 8191 个字符绑定，补了空格的值比宿主变量长，因此被[截断](sql.md#块给出的文本)，`plsql = "database"` 时也一样。有指示变量时在块执行之后拒绝，因为指示变量会得到该绑定的长度：请去掉指示变量，或把所需长度的 CHAR 变量赋给宿主变量。实参不是文本时仍然拒绝。
  - 受影响：VARCHAR2 变量，以及不是 CHAR 的宿主变量，即 `PICX=VARCHAR2` 时的 `PIC X` 和 VARCHAR。
  - 不受影响：`PICX=CHARF`（默认）时的 `PIC X`、CHAR 变量，以及 `IN CHAR` 参数。
  - NAME 为 `PIC X(5)` 时，下面的块在 `PICX=VARCHAR2` 下被拒绝：

  ```cobol
  EXEC SQL EXECUTE
    DECLARE
      PROCEDURE GIVE(X OUT CHAR) IS BEGIN X := 'AB'; END;
    BEGIN
      GIVE(:NAME);
    END;
  END-EXEC
  ```

  - 办法：传给它一个所需长度的 CHAR 变量。下面的块在两种 PICX 下都能执行：

  ```cobol
  EXEC SQL EXECUTE
    DECLARE
      C CHAR(5);
      PROCEDURE GIVE(X OUT CHAR) IS BEGIN X := 'AB'; END;
    BEGIN
      GIVE(C);
      :NAME := C;
    END;
  END-EXEC
  ```

  - 也可以把参数改为 VARCHAR2，或用 `PICX=CHARF` 编译。
  - 查找记录：[evidence.md](../../evidence/plsql.md#plsql-char-parameters)。测试：`a_char_out_parameter_of_another_type_in_the_guide`（cobaltite-interp）。
- DBMS_LOB 处理块内部的 LOB，不需要数据库或答案：CLOB、BLOB 和 NCLOB 变量，临时 LOB（CREATETEMPORARY 和 FREETEMPORARY），把文本赋给 CLOB 或 NCLOB，以及 OPEN、CLOSE、ISOPEN、GETLENGTH、READ、WRITE、WRITEAPPEND、APPEND、ERASE、TRIM、SUBSTR、INSTR、COPY 和 COMPARE（[evidence.md](../../evidence/plsql.md#plsql-dbms-lob)）。块的绑定变量是 LOB 定位符时拒绝，因为该 LOB 属于输入描述或数据库。
- `||`、LENGTH、INSTR 和 SQL 的字符函数接受 CLOB 或 NCLOB，比较、IN、BETWEEN、LIKE 和 CASE 的选择器把 CLOB 当作非补空格文本比较。UPPER、LOWER、NLS_UPPER、NLS_LOWER、SUBSTR、REPLACE、TRIM、LTRIM、RTRIM、LPAD、RPAD、CONCAT、REGEXP_SUBSTR 和 REGEXP_REPLACE 返回 CLOB（参数为 NCLOB 时返回 NCLOB）；TO_CHAR、INITCAP、NLS_INITCAP、TRANSLATE、SOUNDEX、COMPOSE、DECOMPOSE、NLSSORT、SUBSTRC、SUBSTR2 和 SUBSTR4 把 CLOB 转换成 VARCHAR2，超过 32767 字节时是 ORA-06502。`||` 的结果也是 LOB，可以超过 32767 字节。EXECUTE IMMEDIATE 和 OPEN FOR 接受 CLOB，EMPTY_CLOB()、TO_CLOB、TO_NCLOB 和 TO_BLOB 得到 LOB（[evidence.md](../../evidence/plsql.md#plsql-dbms-lob)）。
  - 没有字符的结果是空 CLOB，与 Oracle 相同不是 NULL：`REPLACE(C, 'banana', '') IS NULL` 为 FALSE。
  - CLOB 与文本、RAW 和 ROWID 以外的值比较时，与 Oracle 相同是 PLS-00306。在 IN、BETWEEN 和 CASE 中，CLOB 只能与文本、CLOB 或 NCLOB 一起：其他类型（包括 RAW 和 ROWID）在 IN 中是 PLS-00383，在 BETWEEN 中是 PLS-00392，在 CASE 中是 PLS-00615。LIKE 把数字、日期、RAW 和 ROWID 当作其文本。
  - CLOB 的 LENGTHB、INSTRB 和 SUBSTRB 在 AL32UTF8 和 JA16SJIS 中是 ORA-22998。
  - 没有实测的情况以 `not supported yet in PL/SQL: …` 终止块：CLOB 或 BOOLEAN 与记录或集合的 IN、BETWEEN 或 CASE，以及记录或集合的 LIKE；切开 U+FFFF 以上字符或从第一个字符之前开始的 SUBSTR；对空 CLOB、到小于 1 或超过 1000000 个字符的 LPAD 或 RPAD；与日期的 GREATEST 或 LEAST；已释放 CLOB 的 REGEXP_COUNT 以外的 REGEXP 函数；以及其他数据库字符集中的 LENGTHB、INSTRB 或 SUBSTRB（[evidence.md](../../evidence/plsql.md#plsql-dbms-lob)）。这些情况请用 VARCHAR2：`V := C; IF V = 'abc' THEN …`。
  - BOOLEAN 是 IN 或 BETWEEN 的第一个值或 CASE 的选择器、另一侧是数字或文本时，Oracle 会转换（`TRUE IN (1)` 为 TRUE）。这一点尚未实现，以 `not supported yet in PL/SQL: …` 终止块。请把 BOOLEAN 与 TRUE 或 FALSE 比较。
- CLOB 不能转换为数值：`N` 是 NUMBER 时，`N := C || '1'` 是 PLS-00382，`(C || '1') + 1` 和 `ABS(C || '1')` 是 PLS-00306，与 Oracle 相同，`C` 为 NULL 时也一样。请用 VARCHAR2：`V := C || '1'; N := V;`。`||` 旁有 BLOB 时是 PLS-00306。
- 时区：TIMESTAMP WITH TIME ZONE 和 TIMESTAMP WITH LOCAL TIME ZONE 的变量和带偏移的字面量，SESSIONTIMEZONE、DBTIMEZONE、SYSDATE、CURRENT_DATE、CURRENT_TIMESTAMP、LOCALTIMESTAMP、SYSTIMESTAMP、FROM_TZ、SYS_EXTRACT_UTC、TZ_OFFSET、AT TIME ZONE 和 AT LOCAL，以及 TIMEZONE_HOUR、TIMEZONE_MINUTE、TIMEZONE_REGION、TIMEZONE_ABBR 的 EXTRACT（[evidence.md](../../evidence/plsql.md#plsql-time-zones)）。块或存储子程序的文本含时区字样时，解释器从数据库读取会话和数据库的时区；没有数据库时二者都是 `+00:00`。SYSDATE 和 SYSTIMESTAMP 是数据库服务器的时间，因此程序在 `plsql = "interpreter"` 和 `"database"` 下结果相同；没有数据库时是本机时钟，时区为 `+00:00`。需要偏移的地方拒绝时区区域名（Europe/Paris、US/Eastern），因为它需要数据库的时区文件。
- 还没做的，以及手册没写的，用 `not supported yet` 拒绝，不做猜测（[evidence.md](../../evidence/plsql.md#plsql-number-arithmetic)）。
- 错误消息用 `kind` 对应版本的文本：19 和 21 没有 `Help:` 行，23 和 26 有（[evidence.md](../../evidence/plsql.md#plsql-versions)）。
- 测试：`blocks_of_pl_sql_by_the_interpreter`（crates/cobaltite-interp/tests/sql），以及 apps/cobaltite-cli/tests/oracle/plsql（用答案加解释器，和用数据库各跑一次）。

块内的静态 SQL（SELECT INTO，也可以带 WITH 子句；INSERT、UPDATE、DELETE、MERGE、COMMIT、ROLLBACK、SAVEPOINT、LOCK TABLE、SET TRANSACTION）有 `connect` 时交给数据库执行；没有时交给输入描述的答案，没有答案的语句拒绝。

- 有数据库时，编译块时由数据库解析每条语句，与 Oracle 相同：其中不是列的 PL/SQL 名字成为绑定变量（LR 23，附录 B）；SQL 的编译错误（例如 ORA-00904、ORA-00942、ORA-00932，以及语法错误 ORA-00936、ORA-00907、ORA-00923、ORA-03047、ORA-03049）按 Oracle 的行、列和消息给出；ORA-00979 和 ORA-00937 与 Oracle 一样在执行时引发。手册没有说明的其余编译错误拒绝（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- 用答案时，按块中语句的文本（绑定变量写成宿主变量名）和 `with` 找答案。查询取 `rows`；INSERT、UPDATE、DELETE、MERGE 需要 `row-count`；带 RETURNING INTO 的 INSERT、UPDATE 和 DELETE 取 `rows`（它返回的值）和 `row-count`；错误写 `sqlcode` 和 `message`（SQLERRM 给出它）。语句中的 PL/SQL 变量是它的绑定变量，在 `with` 中按名字匹配（同名的表列写在答案的文本里）：
  ```toml
  [[sql]]
  statement = "SELECT S INTO :NAME FROM T WHERE K = :N"
  with = { N = 2 }
  rows = [["two"]]
  ```

- 带 `columns` 的答案（见下文的 `DESCRIBE OUTPUT`）也告诉没有数据库时 SQL 查询的列：表（`SELECT * FROM T`）、显式游标和游标 FOR 循环隐式记录的 `%ROWTYPE` 从它取得字段。没有这样的答案时 `%ROWTYPE` 带着原因被拒绝。
- SELECT INTO 没有行时引发 NO_DATA_FOUND，多于一行时引发 TOO_MANY_ROWS；SQL%ROWCOUNT、SQL%FOUND、SQL%NOTFOUND、SQL%ISOPEN 与 Oracle 相同。列数与目标数不同时，在目标之后的记号（FROM、WHERE 或分号）处报 ORA-00947 或 ORA-00913。
- SELECT INTO 没有行（NO_DATA_FOUND）时，它的变量保持原来的值：Example 12-3（LR 23，12-8）在处理程序中显示这样的值，并给出了结果。宿主变量和 EXECUTE IMMEDIATE 的 INTO 也保持原来的值，这是在 Oracle Database Free 23.26.4 上测得的。只有没有行的 SELECT INTO 才这样保持原值。
- 引发其他异常（如 TOO_MANY_ROWS、ORA-06502，或由下标引发的 NO_DATA_FOUND，即关联数组没有该元素）的 SELECT 或 FETCH 之后，以及带 RETURNING INTO 的 INSERT、UPDATE、DELETE 或 MERGE 没有处理任何行之后，INTO 的变量没有确定的值（LR 23，7-2）。这是 `UPL002`：
  - 块在读取这样的变量处结束。先得到新值，或者没有被读取，就没有影响；OUT 参数会把它原样传出。
  - 块留下的这种宿主变量，其值未知：`run` 和编译后的程序都在查看它的地方结束。
  - `--unspecified UPL002=measured` 取 Oracle Database Free 23.26.4 留下的值，并给出警告：多于一行时为第一行，但宿主变量仍为原来的值；RETURNING INTO 没有行时为原来的值。
  - 哪些程序受影响：异常处理程序不给宿主变量赋值，而程序随后查看它。下面的程序在第二个 `DISPLAY` 处结束，消息如下。没有这项检查的版本会继续执行，但使用的值是手册没有保证的：

    ```cobol
               EXEC SQL EXECUTE
                 BEGIN
                   SELECT NAME INTO :CUST-NAME FROM CUST WHERE CITY = :CITY;
                 EXCEPTION
                   WHEN TOO_MANY_ROWS THEN :HOW-MANY := 2;
                 END;
               END-EXEC
               DISPLAY "FOUND " HOW-MANY
               DISPLAY CUST-NAME
    ```

    ```
    CUST-NAME is used, but what is in it is not known, as it comes from what the block of PL/SQL left in :CUST-NAME, as a variable of INTO has no defined value after a SELECT or FETCH which raised an exception
    ```

    只在块找到一行时查看该变量，或在处理程序中给它赋值，如 `:CUST-NAME := ' ';`。不修改程序时，`measured` 像 Oracle Database Free 那样继续执行。
  - 另一种受影响的程序：`SELECT INTO`、`FETCH` 或 `EXECUTE IMMEDIATE ... INTO` 的目标下标引发 NO_DATA_FOUND，而处理程序读取这个目标。下例中查询有一行，但没有 `PLACES(9)`。块在处理程序中结束；没有这项检查的版本会继续执行，显示 `none`：

    ```cobol
               EXEC SQL EXECUTE
                 DECLARE
                   TYPE T_PLACES IS TABLE OF PLS_INTEGER
                     INDEX BY PLS_INTEGER;
                   TYPE T_NAMES IS TABLE OF VARCHAR2(5)
                     INDEX BY PLS_INTEGER;
                   PLACES T_PLACES;
                   NAMES T_NAMES;
                 BEGIN
                   NAMES(1) := 'none';
                   SELECT NAME INTO NAMES(PLACES(9)) FROM CUST
                     WHERE CITY = :CITY;
                 EXCEPTION
                   WHEN NO_DATA_FOUND THEN :CUST-NAME := NAMES(1);
                 END;
               END-EXEC
               DISPLAY CUST-NAME
    ```

    ```
    the block reads NAMES, but a variable of INTO has no defined value after a SELECT or FETCH which raised an exception
    ```

    在语句之前检查下标（`IF PLACES.EXISTS(9) THEN`），或在处理程序中直接赋值而不读取目标（`:CUST-NAME := 'none';`）。`measured` 显示 `none`。
  - 测试：`single_handler_for_multiple_exceptions_12_8`、`variables_of_into_undefined_7_2`（`crates/cobaltite-plsql/tests/sessions.rs`）、`variables_of_into_undefined_7_2_upl002`（`crates/cobaltite-interp/tests/sql/cases.rs`）、`host_variables_of_a_block_not_known_in_a_compiled_program_7_2_upl002`（`apps/cobaltite-cli/tests/compile.rs`）、`the_example_of_a_variable_of_into_7_2`（`apps/cobaltite-cli/tests/guide_sqlerrd.rs`）。
- 带 WITH 子句的 SELECT INTO 是查询，WITH 子句中的 PL/SQL 变量和其他地方一样是绑定变量。LOCK TABLE 和 SET TRANSACTION 不改变行：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE，用答案时也不需要 `row-count`。编译块时由数据库解析这两条语句；SET TRANSACTION 不是事务中的第一条语句时数据库报 ORA-01453（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- BULK COLLECT INTO 集合（LR 23 第 13 章“BULK COLLECT Clause”）：查询返回全部行，这些行替换每个集合的元素（关联数组失去原有的下标；null 的嵌套表或 varray 被初始化）。没有行时不引发异常：集合为空，结果为 not found。SQL%ROWCOUNT 是行数。列像赋值一样转换为元素类型（数字放入 VARCHAR2，表示数字的文本放入 NUMBER）。整个宿主表 `:T` 和任何集合一样作为目标。以 VARCHAR2 为索引的关联数组在目标处报 PLS-00657，并带 ORA-03056 和 Statement ignored；不是集合的目标报 PLS-00497，并带 ORA-03056（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- INSERT、UPDATE 和 DELETE 的 RETURNING ... INTO（LR 23 第 14 章“RETURNING INTO Clause”）：值像赋值一样转换后放入变量、记录或宿主变量。没有行时 SQL%ROWCOUNT 为 0，目标的值未定义（`UPL002`，见上）；多于一行时是 TOO_MANY_ROWS（ORA-01422，带“DML Returning: Too many rows”）：第一行放入目标，语句的修改像失败的 PL/SQL 语句一样被撤销，SQL%ROWCOUNT 对 UPDATE 和 DELETE 为 2（三行时也是），对 MERGE 为 0（动态 MERGE；带 RETURNING INTO 的静态 MERGE 被拒绝）。数据库收到 `RETURNING expr INTO :placeholders`，并把值返回。未声明的目标在目标处报 PLS-00201，常量报 PLS-00403，两者都带 ORA-03057；目标数与 RETURNING 表达式数相比过少或过多时，在语句后的分号处报 ORA-00947 或 ORA-00913，记录的字段数也一样。记录与其他目标一起出现时（BULK COLLECT INTO 中的记录集合也一样），在 DML 语句处报 PLS-00494，在第一个目标处带 ORA-03057，先于值的个数检查；记录之前有错误的目标时只报该目标的错误。数字、文本和日期以外类型的目标被拒绝（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- RETURNING ... BULK COLLECT INTO 集合（LR 23 第 13 章“BULK COLLECT Clause”；第 14 章“RETURNING INTO Clause”），用于静态 DML、FORALL 和 `EXECUTE IMMEDIATE ... RETURNING BULK COLLECT INTO`。规则：
  - 每个集合得到所有行的值，按元素类型转换，并整体替换。多于一行不是错误；没有行时集合为空，SQL%ROWCOUNT 为 0。
  - FORALL 中所有迭代的行一起放入；某次迭代失败时，之前各次迭代的行仍然放入。
  - 元素类型：数字、文本、DATE、RAW 和 BOOLEAN。
  - 行数超过 VARRAY 的 LIMIT 是 ORA-22165：VARRAY 保留能放下的元素，语句（FORALL 中为该次迭代）被撤销，SQL%ROWCOUNT 仍计入它的行。
  - 编译时：标量或记录目标报 PLS-00497；以 VARCHAR2 为键的关联数组报 PLS-00657；未声明的目标报 PLS-00201；常量报 PLS-00308 和 PLS-00403。静态 DML 中每一项都带 ORA-03057。
  - 目标过少或过多时，在分号处报 ORA-00947 或 ORA-00913。
  - 详见 [evidence.md](../../evidence/plsql.md#plsql-static-sql)。
- FORALL（LR 23 第 13 章“FORALL Statement”）：INSERT、UPDATE、DELETE 或 MERGE 对每个下标执行一次；迭代变量在 DML 语句中只能作为集合的下标 `a(i)` 使用，它以数组绑定（在其他地方，在它处报 PLS-00430，在语句处报 PLS-00435；完全没有时只报 PLS-00435）。范围是 `low .. high`、集合的 `INDICES OF` [BETWEEN]，或 PLS_INTEGER 集合的 `VALUES OF`。SQL%ROWCOUNT 是所有迭代的行数；出错时停止，保留之前迭代的行，不执行之后的迭代。SQL%BULK_ROWCOUNT(i) 给出最后一次 FORALL 中下标为 i 的迭代的行数（超出其范围是 ORA-06532，任何 FORALL 之前是 ORA-06531）。
  - `SAVE EXCEPTIONS` 保存每次迭代的错误并继续；只要有错误，迭代结束后引发 ORA-24381 "error(s) in array DML"。SQL%BULK_EXCEPTIONS.COUNT 是错误数；SQL%BULK_EXCEPTIONS(i).ERROR_INDEX 是从 1 起数的迭代序号（INDICES OF 也一样），`.ERROR_CODE` 是其正的 ORA 错误码。NULL 下标是 ORA-06502，1 到 COUNT 之外的下标是 ORA-06532，任何 FORALL 之前两者都是 ORA-06531。
  - 下界大于上界的范围什么也不做：SQL%ROWCOUNT、SQL%BULK_ROWCOUNT 和 SQL%BULK_EXCEPTIONS 保持原样。空集合的 `VALUES OF` 不执行迭代：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE，SQL%BULK_ROWCOUNT 和 SQL%BULK_EXCEPTIONS 为空。
  - INDICES OF 和 VALUES OF（LR 23 第 14 章“FORALL Statement”，14-106 和 14-107）：每个错误之后都在关键字 INDICES 或 VALUES 处报 `PL/SQL: Statement ignored`，且不检查 DML 语句。未声明的名字在它处是 PLS-00201；不是集合的变量，以及以 VARCHAR2 为下标类型的关联数组，在它处是 PLS-00668。VALUES OF 也不接受任何元素的 VARRAY：在类型的 VARRAY 处是 PLS-00707；元素不是 PLS_INTEGER、BINARY_INTEGER 或其子类型的集合：在类型的 TABLE 处是 PLS-00667。
  - 集合没有的元素（没有该键、已删除的元素、超出末尾、VARRAY 的下标 0、未初始化的集合），不论集合种类，在它的迭代处是 ORA-22160 "element at index [i] does not exist"：SQL%ROWCOUNT 是之前迭代的行数。`VALUES OF` 的 NULL 值同样在它的迭代处是 ORA-22160 "element at index [null] does not exist"；`SAVE EXCEPTIONS` 把它们和其他错误一样保存。
  - FORALL 中放入标量或记录的 RETURNING INTO：第一次迭代可以返回一行，之后的迭代不能返回行。之后的迭代返回一行时（第一次没有行也一样）是 TOO_MANY_ROWS：其修改被撤销，目标保持第一次迭代给的值。此时 SQL%ROWCOUNT 对 UPDATE 和 DELETE 加 1，对 INSERT 和 MERGE 加 0。带 SAVE EXCEPTIONS 时每个这样的迭代以代码 1422 保存。
  - 使 FORALL 停止的错误之后，该迭代及其后各迭代的 SQL%BULK_ROWCOUNT 为 0（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- UPDATE 和 DELETE 中的 WHERE CURRENT OF（LR 23 第 14 章“UPDATE Statement Extensions”、“DELETE Statement Extension”；第 7 章 7-53“SELECT FOR UPDATE and FOR UPDATE Cursors”）：游标必须是声明为 FOR UPDATE 的显式游标，语句修改它上一次 FETCH 取到的行，不再次 FETCH 以及 COMMIT 或 ROLLBACK 之后也是同一行。FETCH 之前或 FETCH 没有取到行之后是 ORA-01410；游标未打开或已关闭是 ORA-01001。没有 FOR UPDATE 的游标是 PLS-00404，未声明的是 PLS-00201，游标变量是 PLS-00413，都在名字处，并带 ORA-03058 和 SQL Statement ignored。有数据库时游标查询额外选出 ROWID 列，语句中为 `ROWID = :placeholder`；用答案时游标查询给出其列，UPDATE 或 DELETE 的答案是按原样写的语句。存储子程序走同一路径（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- 静态 SQL 接受 DATE、TIMESTAMP、RAW、ROWID 和 BOOLEAN 的变量和列（LR 23 第 4 章）：SELECT INTO、BULK COLLECT 和 RETURNING INTO 把它们放入这些类型的变量（数据库的 DATE 或 TIMESTAMP 保持原值；RAW 为十六进制字符，超过 2n 时是 ORA-06502 "raw variable length too long"；ROWID 为其字符；BOOLEAN），RAW、DATE 和 BOOLEAN 变量在 SQL 中按这些类型绑定。用答案时值的文本以同样方式放入变量，存储子程序也一样（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- 块的文本绑定变量可容纳 8191 个字符（32764 字节）：这些字符的 `LENGTH(:1)` 为 8191，SELECT INTO 列或 ROWID 写入其中，`WHERE ROWID = :1` 是 ORA-01410，`WHERE DUMMY = :1` 是 ORA-01722，以空格补到 8191 个字符的日期文本放入 DATE 变量后等于该日期（[evidence.md](../../evidence/plsql.md#plsql-static-sql)）。
- NCHAR 和 NVARCHAR2 变量（国家字符集 AL16UTF16，长度按字符计），以及表达式中的 SOUNDEX、COMPOSE、DECOMPOSE、NCHR 和 CAST（SQL Language Reference 23 第 7 章，表 7-1，第 61 页）。CAST 写成 `CAST(expr AS type)`，在 PL/SQL 中类型不能带长度、精度或标度；数字到 INTEGER、SMALLINT、DECIMAL 或 NUMERIC 舍入为整数。与默认 PLSQL_OPTIMIZE_LEVEL（2）的 Oracle 一样（为 0 和 1 时 Oracle 会舍入），文本的 CAST 单独使用，或与不改变值的字面量（如 `+ 0`）一起使用，并直接进入数值宿主变量，或作为函数值、构造器的参数时不舍入：`:HV := CAST('12.5' AS INTEGER)` 得到 12.5。要得到 13，请在块中声明 `N NUMBER`，写成 `N := CAST('12.5' AS INTEGER); :HV := N;`。如果这样的 CAST 在循环中、在有 GOTO 的块中，或块中还有另一个文本可能相同的 CAST，块就会结束（`…: Oracle computes it once …`），因为 Oracle 对第一个给出 12.5，对其余的给出 13。在 Oracle 只在部分情况下舍入的位置（进入参数或外层子程序的变量；用于 OTHERS；`+`、`-`、`*`、`/` 的另一个操作数不是字面量；在 NVL、NVL2、TO_NUMBER 中），块会终止：`not supported yet in PL/SQL: a CAST of a text to INTEGER, SMALLINT, DECIMAL or NUMERIC with digits after the point, or more than 38 before it, which goes straight into a NUMBER …: Oracle does not always round it there. Put it into a variable of the block first`。N 不是 NULL，而 T 过长、不是数或是程序自己的函数时，`RETURN NVL(N, CAST(T AS INTEGER))` 也会使块终止；进入参数或外层子程序的变量，NVL 位于 NVL2 或 TO_NUMBER 中，或在构造器中与运算符一起使用或位于 NVL 中时也一样：`not supported yet in PL/SQL: a CAST of a text to INTEGER, SMALLINT, DECIMAL or NUMERIC in the second argument of NVL whose first is not NULL … with some settings Oracle converts it although it is not needed. Put it into a variable of the block first`。CAST 接受的转换、结果的字符集和错误见 [evidence.md](../../evidence/plsql.md#plsql-national-functions)。
- NLS_UPPER、NLS_LOWER、NLS_INITCAP、NLSSORT（BINARY 和 BINARY_CI）、NLS_CHARSET_NAME、NLS_CHARSET_ID、NLS_CHARSET_DECL_LEN，以及日期时间和间隔的 EXTRACT（SQL Language Reference 23 第 7 章）；Oracle 没有的 NLS_SORT 是 ORA-06502，NLSSORT 的语言排序予以拒绝（[evidence.md](../../evidence/plsql.md#plsql-nls-functions)）。
- 函数中 ASCII 以外的字符：UPPER、LOWER 和 INITCAP 使用 Oracle 的大小写表（按码点，分 AL32UTF8 和 AL16UTF16；数据库字符集不做使字符变长的大小写转换），ASCII 给出字节数或 UTF-16 单元数，127 以上的 CHR 给出该数在 AL32UTF8 中的字节（在字符中间结束时是 ORA-29275），切到字符中间的 SUBSTRB 为其字节补空格（NCHAR 或 NVARCHAR2 中取完整的 UTF-16 单元），NEXT_DAY 按 LOWER 的大小写读星期，日期 ROUND 或 TRUNC 的格式含 ASCII 以外的字符是 ORA-01821（[evidence.md](../../evidence/plsql.md#plsql-other-characters)）。
- 在任何字符集中（包括 NCHAR 和 NVARCHAR2），只要 ASCII 以外的字符会被计数（在文本中，或在用到的填充字符中），LPAD 和 RPAD 就被拒绝，消息会说明是文本还是填充字符。n 是结果在终端上显示的长度，在某些多字节字符集中与字符数不同（SQL Language Reference 19c、23ai 和 26ai 第 7 章 LPAD、RPAD），而没有手册给出字符的显示长度。
  - ASCII 字符（包括控制字符）各算 1 列，与 Oracle Database Free 23.26.4 在 AL32UTF8 和 JA16SJIS 中的结果相同。
  - Oracle 在两种字符集中都把 日 和 ア 算作 2 列，Α 和 Ж 依字符集为 1 列或 2 列，被切开的宽字符变成空格（`RPAD('日本', 3, '*')` 是 `日 `）；表见 [evidence.md](../../evidence/plsql.md#plsql-other-characters)。
- 数据库字符集：PL/SQL 用它表示 CHAR 和 VARCHAR2 的值（PL/SQL Language Reference 23，3-1），所以解释器按 `connect` 的数据库的字符集计算它们的字节数，没有 `connect` 时按 AL32UTF8。支持 AL32UTF8、UTF8、US7ASCII、JA16SJIS、JA16EUC 及其 TILDE 形式，日文字符集使用 Oracle Database Free 的映射；其他字符集的数据库在块执行前拒绝。
  - 按该字符集计算：`CHAR(n)` 和 `VARCHAR2(n)` 的大小以及 CHAR 的补空格；任何一种最多 32,767 字节，`CHAR(n CHAR)` 和 `VARCHAR2(n CHAR)` 也是，它们的大小按字符计，CHAR 补空格到 n 个字符（4-22 至 4-24，"Declaring Variables for Multibyte Characters"，其中举了 JA16SJIS）；LENGTHB、取整字符的 SUBSTRB、ASCII、NLSSORT、UTL_RAW.CAST_TO_RAW；比较的顺序、关联数组键的顺序和键的大小；DBMS_OUTPUT 的缓冲区；NLS_CHARSET_ID('CHAR_CS')。
  - 在 AL32UTF8 以外的字符集中拒绝，因为只在 AL32UTF8 中实测过：含 ASCII 以外字符的 INSTRB、COMPOSE、DECOMPOSE、INITCAP 和 NLS_INITCAP；对有另一种大小写的字符做 UPPER、LOWER、NLS_UPPER、NLS_LOWER 以及 BINARY_CI 的 NLSSORT；大于 127 的 CHR；切开字符的 SUBSTRB；ASCII 以外字节的 UTL_RAW.CAST_TO_VARCHAR2；把 ASCII 以外的字符 DBMS_LOB.READ 到文本中。
  - 该字符集没有原样对应的字符（JA16SJIS 的 é 和 ¥，Oracle 在那里会变成别的字符）拒绝：在块和传给块的值中于执行前拒绝，在计算其字节数的地方也拒绝。
  - 补空格后会超过 32,767 字节的 `CHAR(n CHAR)` 拒绝，因为没有手册写明 Oracle 此时的行为。
  - 文本绑定变量具有数据库路径给 PL/SQL 的字节数，OCI 手册未定（OCI Programmer's Guide 19c，GUID-2A4C92CD），按在 AL32UTF8 和 JA16SJIS 的数据库下、NLS_LANG 取各字符集时在 Oracle Database Free 上的实测：客户端绑定其字符集的 8191 个字符（AL32UTF8 为 32764 字节，JA16SJIS 为 16382，US7ASCII 为 8191）；NLS_LANG 与数据库字符集相同时 PL/SQL 就是这些字节，否则在 AL32UTF8 下为其 3 倍、在 JA16SJIS 下为 2 倍，最多 32767。更长的值为 ORA-06502。
    - 值或声明长度更长时，绑定也更大，与使用数据库时相同（见下），适用于块、CALL 和宿主表的元素。
    - PICX=VARCHAR2 的 `PIC X(32767)` 得到全部 32767 字节，`plsql = "database"` 时以及宿主表的元素也一样：绑定按字节计算（Developer's Guide 26，4.1.2.20）。块在 AL32UTF8 下给出 32765 字节以上，或在 JA16SJIS、UTF8、JA16EUC 下给出 32767 字节的程序，得到该值和 SQLCODE 0，以前是 ORA-06502（SQLCODE -6502）。除非程序检查这个错误，否则无需改动。
    - `EXECUTE IMMEDIATE` 执行的块中，`USING OUT` 或 `IN OUT` 的文本具有该变量的长度，参数具有其实参的长度，只作 OUT 的 CHAR 或 NCHAR 为 2000 字节或 1000 个字符，按在 Oracle Database Free 23.26.4 上的实测。
    - 以超过 32767 字节传送的值对 Oracle 是 LONG，解释器没有这种类型。带有这种宿主变量的块或 CALL 在执行前拒绝，信息为 `not supported yet in PL/SQL: the value of the text bind variable 1 of a block of PL/SQL or CALL has 40000 bytes`。涉及的是 32768 字节起的文本和 RAW。请让数据库执行这种程序的块：

      ```toml
      [database]
      kind = "oracle:23"
      connect = "//localhost:1521/FREEPDB1"
      plsql = "database"
      ```

    - 还有三种情况在块执行前拒绝，块只读取该值时也一样：
      - 比最大绑定还长的宿主表元素，例如 40000 字节的元素。`plsql = "database"` 同样拒绝：请缩短表的元素，或用不是表的宿主变量传递该文本。
      - 超过 32767 字节的 CHARF 宿主变量。`plsql = "database"` 可以执行。
      - 在 NLS_LANG 中不超过 32767 字节、在数据库字符集中却超过的文本，例如 JA16SJIS 的 10923 个半角片假名在 AL32UTF8 中有 32769 字节。用 `plsql = "database"` 时是 ORA-01460。

    - NLS_LANG 不是数据库字符集时，Oracle 会把超过客户端绑定的值无错截断；解释器同样截断，`USQ056` 这一点默认在块之后拒绝（[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。
    - 在其他字符集的数据库下，可能给文本绑定变量或宿主表元素赋值的块在执行前拒绝。
    - 使用数据库时（`plsql = "database"` 以及 SQL 语句），文本绑定按其值确定大小，因为 OCI 手册把绑定的大小留给程序。所以超过 8191 个字符的宿主变量值会送到数据库，只剩下 Oracle 自己的限制：
      - 其字节能放进 NLS_LANG 的 8191 个字符时用 8191 个字符：即上面那种绑定，其大小和截断都实测过。
      - 否则在块或 CALL 中为 32767 字节，块把它当作 VARCHAR2。在 SQL 语句中为 32767 字节内最多的字符数（US7ASCII 为 32767，JA16SJIS 为 16383，UTF8 为 10922）。
      - 再否则用其字节所需的字符数，数据库把它当作 LONG：块接受它，SQL 除了放入 LONG 或 CLOB 列以外以 ORA-01461 拒绝。
      - PIC N 的值同样处理，按 UTF-8：8191 个最多 4 字节的字符，否则为 LONG。
      - 块、SQL 语句、OPEN、RETURNING 以及 INSERT、UPDATE、DELETE 中的宿主表都适用，宿主表的各行取其最长值的大小。不会出现 ODPI-C 的 DPI-1019。
      - 块中 VARCHAR2 宿主表（6-10 至 6-13）的元素按其中最长的值和声明长度确定大小（`an_element_of_a_host_table_sized_to_it_t0569`）：
        - 放得下时为 NLS_LANG 的 8000 个字符（按 CHAR 传送的表，如 EXEC SQL VAR CHARZ，为 2000 个），否则为 32767 字节，这是 PL/SQL 的 VARCHAR2 的上限（PL/SQL Language Reference 19，"VARCHAR2 Data Type"）。
        - 超过 32767 字节的元素，CHARF 也一样，run 和 Java 都在块之前拒绝：ODPI-C 没有用于表的动态缓冲区。
        - Java 还把恰好 32767 字节的元素作为尚不支持拒绝，因为 JDBC 驱动最多收发 32766 字节：传入的元素在块之前拒绝，块给出的元素在块之后拒绝，并撤销块在其最后一次 COMMIT 之后所做的更改。NLS_LANG 和数据库都是 JA16SJIS 时不受此限，因为元素以十六进制字符传送。
      - Java 做法相同，只有 JDBC 无法像 run 那样发送的值除外：块或 CALL 中超过 32767 字节的文本（Java 把它放在块的局部 VARCHAR2 中）和超过 32764 字节 UTF-8 的 PIC N（JDBC 以 NCLOB 发送）在发送任何内容之前作为 Java 中尚不支持拒绝，在默认级别和 `unguaranteed` 下都一样。
      - run 的结果不取决于 Oracle 是否共享之前以其他绑定长度执行过的同一语句文本的游标。在 Oracle Database Free 23.26.4 上实测：动态 SQL 准备一次，以升序、降序和每次一个新文本的长度执行，覆盖 CHAR（PICX=CHARF）、VARCHAR2（PICX=VARCHAR2）、PIC N 和静态 SQL 中的 VARCHAR，NLS_LANG 取 US7ASCII、AL32UTF8 和 JA16SJIS，长度在 2000、4000、8191、16383 和 32767 字节附近。NLS_LANG 为 US7ASCII 时，静态的块（8191 到 32767 字节）和 INSERT（9000 到 40000 字节，包括插入 CLOB、宿主表和带 RETURNING 的）也一样。Java 与 run 的结果相同。
      - Java 把超过 16383 个字符（超过 32767 字节 AL16UTF16）的 PIC N 在发送该语句之前作为 Java 中尚不支持拒绝，在默认级别和 `unguaranteed` 下都一样。run 把它作为 NVARCHAR2 发送，Oracle 拒绝（ORA-01460、ORA-01461）。JDBC 驱动把它作为 LONG 发送：插入 LONG 列时，新游标上得到一行，与较短的值共享的游标上是 ORA-01401。
      - 字节数超过块的标准绑定的 CHARF，Java 给它 PL/SQL 为其所有的字节数，最多 32767，因为 run 把它作为其字节数的 CHAR 绑定。
      - Java 还在发送语句之前把下列值作为 Java 中尚不支持拒绝：
        - 块或 CALL 中超过 32767 字节的 CHARF。run 把它作为 LONG 发送：PL/SQL 给出它的 LENGTH，对 LENGTHB 则是 ORA-22998；
        - run 以至多 32767 字节绑定、但在数据库字符集中超过 32767 字节的文本，例如 AL32UTF8 数据库中 10923 个 JA16SJIS 半角片假名。Oracle 在 run 中拒绝它（ORA-01460、ORA-01461），却接受 JDBC 驱动把它送入 LONG 或 CLOB 列。
      - 在 JA16SJIS 数据库上，块中超过 16383 个字符的文本需要 orai18n.jar，没有它时 JDBC 驱动以 ORA-17056 失败；有它时 Java 与 run 的结果相同。
      - 在块或 CALL 中，PICX=VARCHAR2 的 `PIC X` 的声明长度比其值长时，按声明长度绑定，最多 32767 字节：Oracle 给输出宿主变量的值最长为其声明长度（Programmer's Guide 10.2，VARCHAR2，4-7 和 4-8），而传入时不带末尾空格（4-23）。
        - 由 EXEC SQL VAR 设为没有长度字段的文本（VARCHAR2、STRING）的 `PIC X` 也一样，与 PICX 无关。
        - VARCHAR 按其长度字段中的长度绑定，程序必须在块之前把它设为声明长度（6-1、6-2、6-8）。
        - CALL ... INTO 给宿主变量（VARCHAR 也是）最多 4000 字节：函数返回更长的值时是 ORA-06502，与绑定的大小无关（在 Oracle Database Free 23.26.4、MAX_STRING_SIZE=STANDARD 上实测）。MAX_STRING_SIZE=EXTENDED 时没有实测。
      - VARCHAR 的长度字段不是声明长度时，目前的行为：
        - 较短，且块或 CALL（包括 INTO）给出的值比长度字段长：点 USQ096，默认拒绝；`unguaranteed` 时得到完整的值（[未规定的行为](../../unspecified-behaviour.md)）。
        - 较短，且值还超过上面的绑定（至少 8191 个字符）：NLS_LANG 与数据库字符集不同时先是 USQ056（`a_text_bind_cut_usq056_with_the_database_t0506`），相同时是 ORA-06502（`a_text_bind_of_32764_bytes_in_the_same_set_in_java_t0534`）。
        - 为负或大于声明长度：在块或 CALL 之前拒绝，什么都不执行。这不是策略的点（`a_length_field_out_of_range_before_a_block_t0571`，tests/oracle.rs；`a_length_field_out_of_range_before_a_block_6_1`，cobaltite-interp 和 Java）。
      - 在块或 CALL 中还有：
        - PIC N 仍按其值绑定，PL/SQL 解释器仍是 8191 个字符。
        - 测试：`a_text_bind_of_a_block_has_the_declared_length_t0571`（tests/oracle.rs，run 和 Java）和 `a_text_bind_of_a_block_has_the_declared_length_4_8`（cobaltite-description）。
      - 在 SQL 中，含绑定的表达式能有多长，由绑定的大小而不是它的值决定（在 Oracle Database Free 23.26.4、MAX_STRING_SIZE=STANDARD 上实测）。绑定在数据库字符集中超过 4000 字节时，`:1 || x` 最多给出 32767 字节；较小时，`||` 的结果超过 4000 字节就是 ORA-01489，RPAD 则把结果无错截断为 4000 字节。
        - run 把文本和 PIC N（包括 NULL）绑定为超过 4000 字节的绑定，把 CHARF 绑定为其宿主变量大小的 CHAR：n 字节按 NLS_LANG 的 n 个最宽字符计算；NLS_LANG 与数据库字符集不同时，在 AL32UTF8 的数据库下再乘以 3，在 JA16SJIS 下乘以 2。
        - Java 在查询、INSERT、宿主表和 RETURNING 中，以及对 ANSI 描述符或 SQLDA 的项（包括 NULL），用相同的大小绑定。
        - 在 PL/SQL 块内的 SQL 语句中，Java 把文本放在块的变量里，PL/SQL 按其值绑定该变量。语句含有 `||` 或 RPAD、REPLACE 等函数时，Java 把它与一个 32764 字节绑定的空文本一起放进 NVL，使该语句具有同样的上限。
        - 块中的动态语句也通过 `EXECUTE IMMEDIATE` 或 `OPEN` 的 `USING` 得到绑定的大小。Java 在那里绑定宿主变量本身。
        - CHARF 在两者中都保持为 CHAR，因此与 CHAR 比较时补空格（SQL Language Reference 23，"Blank-Padded and Nonpadded Comparison Semantics"），而 NVL 会给出 VARCHAR2：Java 只在它是较长文本的操作数时把它放进 NVL，在它自身被比较时不放。
        - NLS_LANG 和数据库都是 AL32UTF8 时，块外的 SQL 对 1001 到 2000 字节、不是有效 UTF-8 的 CHARF（Java 把它放进到 CHAR 的 CAST 中发送）也这样做。
        - Java 尚未做到，并在执行任何内容之前拒绝：在块外，这样的 CHARF 位于产生较长文本的表达式中的其他函数或 CASE 内，或其形式不在下面的列表中；在块中，`GROUP BY`（或带 `DISTINCT` 的 `ORDER BY`）里的文本同时出现在产生较长文本的语句的其他位置；以及可能产生较长文本的动态语句的 `USING` 中的文本，如果块可能给它赋值。
        - Java 还会在块之前拒绝：使用 `PICX=CHARF` 时，run 绑定为超过 4000 字节的宿主变量，位于块中含有 `||` 或 RPAD、UPPER 等函数的 SQL 语句内，而其形式不在下面的列表中。无法确定 Java 在那里给出的结果与 run 相同。
          - 受影响的程序：超过 4000 字节的 `PIC X`；NLS_LANG 与数据库字符集不同时，按 run 的计算方法（见上）超过 4000 字节的也受影响，例如 US7ASCII 和 AL32UTF8 数据库下的 1334 字节。更短的不受影响。
          - 消息："not supported in Java yet: the CHARF of the bind variable 1, which run binds as one of more than 4000 bytes, in a statement of SQL of a block of PL/SQL which has || or a function such as RPAD or UPPER, here in …"，后面是该形式和解决办法。
          - 接受：变量本身，无论被比较还是作为值；作为值的 `||` 和 CONCAT（查询带 UNION、DISTINCT、GROUP BY 或 ORDER BY 时也接受），但不能被比较；CASE；以及函数 `ASCIISTR`、`CONVERT`、`LPAD`、`LTRIM`、`NVL`、`REGEXP_REPLACE`、`REGEXP_SUBSTR`、`REPLACE`、`RPAD`、`RTRIM`、`SUBSTR`、`SUBSTRB`、`TRANSLATE`、`TRIM`、`INITCAP`、`LOWER`、`UPPER`、`COUNT`、`INSTR`、`LENGTH`、`LENGTHB`；以及对变量本身的 `DUMP`。
          - 拒绝的例子：`K = :A || 'X'`；把值传出去的子查询（`FROM (SELECT :A …)`、MERGE 的 `USING`、LATERAL、APPLY、WITH），即使结果本来正确；其他所有函数，例如 COALESCE 或 MAX；COLLATE。
          - 宿主变量超过 4000 字节时的解决办法：把值赋给块中声明的、与宿主变量一样长的变量，这里是 `PIC X(5000)`。更短的宿主变量不能这样做，因为用这种变量得到的文本上限是 4000 字节，RPAD 会不给消息就截断：

          ```sql
          DECLARE V CHAR(5000) := :A;
          BEGIN
            SELECT COUNT(*) INTO :N FROM T WHERE K || 'X' = V || 'X';
          END;
          ```

          - 更短的宿主变量的解决办法：`cobaltite run`，它也适用于更长的；或把 NLS_LANG 设为数据库字符集。
        - 测试：`the_declared_size_of_a_text_bind_t0623` 和 `a_text_bind_in_sql_of_a_block_t0626`（tests/oracle.rs），`a_text_bind_in_sql_of_a_block_in_java_t0626`（cobaltite-java）；关于比较：`a_charf_in_a_block_which_makes_a_longer_text_is_compared_blank_padded` 和 `a_charf_in_sql_of_a_block_in_java_stays_a_char_where_it_is_compared`。
      - 测试：`a_shared_cursor_with_binds_of_other_lengths_t0605` 和 `a_text_in_the_set_of_the_database_t0605`（tests/oracle.rs；后者在 AL32UTF8 和 JA16SJIS 的数据库上使用一、二、三字节的字符）。
      - 测试：`a_text_bind_sized_to_its_value_guid_2a4c92cd`（tests/oracle.rs，在 Oracle Database Free 23.26.4 上以 US7ASCII 的 NLS_LANG 实测）；`a_text_bind_is_sized_to_its_value_guid_2a4c92cd`（cobaltite-description）和 Java 的探测检查这些大小。
    - 过程给出的值超过 PL/SQL 所有字节数的 CALL，在其值返回之前作为不支持拒绝（DPI-1037 和 ORA-01406）。run 和 Java 相同；这不是策略的点（在默认级别和 `unguaranteed` 下测试，测试 `a_text_bind_cut_usq056_with_the_database_t0506`，tests/oracle.rs）。
    - 测试：`the_bytes_of_a_text_bind_guid_2a4c92cd`（cobaltite-description），`the_size_of_a_text_bind_in_each_character_set_t0455`（Oracle 与解释器，sql/oracle.rs）。
  - 测试：`cobaltite-plsql/tests/cases-ja16sjis` 的用例，由解释器（`cases_in_ja16sjis`）和 JA16SJIS 的 Oracle Database Free（`cases_of_plsql_in_ja16sjis_by_oracle`）运行；`the_database_character_sets_of_the_interpreter_t0455`（cobaltite-description）。
- 静态 SQL 接受 INTERVAL YEAR TO MONTH 和 DAY TO SECOND、NCHAR 和 NVARCHAR2、UROWID、CLOB 和 NCLOB 的列和变量，以及语句中的记录字段 `r.f` 和集合元素 `c(i)`（[evidence.md](../../evidence/plsql.md#plsql-static-sql)，`tests/cases/static_types.toml`）：
  - INTERVAL 列经 SELECT INTO、BULK COLLECT 和 FETCH 放入 INTERVAL 变量、%ROWTYPE 字段和集合元素，WHERE 中的 INTERVAL 变量按其文本绑定；INTERVAL 列放入 VARCHAR2 时用默认格式（`+01-02`、`+03 04:05:06.700000`）。%ROWTYPE 字段带有列的精度，超出时是 ORA-01873。
  - NCHAR 或 NVARCHAR2 列的 %ROWTYPE 字段是 NCHAR 或 NVARCHAR2，长度按字符计；这些字段彼此兼容，与 CHAR 或 VARCHAR2 字段不兼容（PLS-00382）。
  - SELECT INTO 文本变量可从 UROWID、CLOB 或 NCLOB 列取值，按 Oracle 的方式转换（UROWID 为其 rowid 字符，CLOB 或 NCLOB 为其文本）。文本太短放不下 UROWID、CLOB 或 NCLOB 列时是不带细节的 ORA-06502，与文本或 ROWID 列不同。
  - SQL 语句中整体记录或关联数组在其名字处是 PLS-00382，块中的嵌套表或 varray 在其名字处是 PLS-00642，都不带 SQL Statement ignored；编译继续进行。
- ROWID 是独立的类型：ROWID 和 VARCHAR2 可以互相赋值，ROWID 和 RAW 不可以（赋值时是 PLS-00382）。SELECT INTO 记录或变量时，不相容的列（ROWID 到 RAW，RAW 或 NUMBER 到 ROWID，DATE 到 NUMBER）在该列处是 ORA-00932；DATE 列放入 TIMESTAMP 字段时为当天零点（在 Oracle Free 23.26.4 上实测；[evidence.md](../../evidence/plsql.md#plsql-records)）。
- 仍然拒绝：数字、文本、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN、INTERVAL YEAR TO MONTH、INTERVAL DAY TO SECOND、UROWID、CLOB 和 NCLOB 以外类型的列或变量；记录中数字、文本、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN、NCHAR、NVARCHAR2 和 INTERVAL 以外类型的列；数字或文本放入 BOOLEAN 字段；BLOB 列（实测：放入 RAW 得到其字节，放入 VARCHAR2 得到字节对应的字符）；UROWID 变量（实测：只接受合法的 rowid，否则是 ORA-01410）；以及 ORA-00904、ORA-00932、PLS-00382、PLS-00642 和目标数以外的编译错误。

游标和动态 SQL 已在解释器中支持（LR 23 第 7 章 "PL/SQL Cursors"、第 8 章 "PL/SQL Dynamic SQL"、第 13 章 "BULK COLLECT Clause" 和第 14 章 "Explicit Cursor Declaration and Definition"、"OPEN Statement"、"OPEN FOR Statement"、"FETCH Statement"、"CLOSE Statement"、"Named Cursor Attribute"、"EXECUTE IMMEDIATE Statement"、"Cursor FOR LOOP Statement"）：

- 显式游标：带参数和默认值的 DECLARE、OPEN（位置参数和命名参数）、FETCH（也包括 `FETCH c BULK COLLECT INTO collections [LIMIT n]`）、CLOSE、`%ISOPEN`、`%FOUND`、`%NOTFOUND`、`%ROWCOUNT`，以及 `FOR r IN c` 循环。`FOR r IN (SELECT ...)` 或对游标的 FOR 循环为隐式记录描述列。
- 游标变量：弱 `REF CURSOR` 类型、`SYS_REFCURSOR` 和强 `REF CURSOR RETURN rowtype`；`OPEN cv FOR` 静态查询或动态字符串 `[USING ...]`，同样的属性、赋值（游标共享）和重新打开。对强游标，静态 `OPEN FOR` 查询的列数和可赋值性必须与 RETURN 记录的字段相符（PLS-00382），动态 `OPEN FOR` 是 PLS-00455；RETURN 类型不是记录或未声明是 PLS-00362 或 PLS-00201。弱游标变量可赋给任何游标类型，强游标只能赋给自身类型（赋值 PLS-00382、参数 PLS-00306、RETURN 中 PLS-00382）。对游标变量的 FOR 循环使用强游标的行类型，或显式的迭代类型（记录或标量）；没有类型的弱游标变量是 PLS-00859，循环结束后游标变量仍保持打开，ROWTYPE_MISMATCH（ORA-06504）不会被异常处理程序捕获（实测）。
- BULK COLLECT：`FETCH` 到集合时把各列的值放入集合并替换原有元素，支持 `LIMIT n`（大于零的数；无效 LIMIT 是 PLS-00438，没有 BULK 是 PLS-00439，0 或负数是运行时 ORA-06502，NULL 变量是 ORA-06500）；`%ROWCOUNT` 统计已取的行数，`%FOUND` 在取满 LIMIT 行时为真，在游标提前结束或没有 LIMIT 时为假。标量目标是 PLS-00497，以 VARCHAR2 为键的关联数组是 PLS-00657。`EXECUTE IMMEDIATE ... BULK COLLECT INTO` 也可用；带 BULK COLLECT 或 INTO 的静态 `OPEN FOR` 查询被拒绝，因为 Oracle 把它作为 SQL 语法拒绝（ORA-03049）。
- 动态 SQL：`EXECUTE IMMEDIATE` 的 `INTO`、`USING [IN | OUT | IN OUT]`、`RETURNING INTO`、`BULK COLLECT INTO` 和动态 PL/SQL 块；`OPEN cv FOR` 动态字符串；没有 `INTO` 的 `SELECT` 不执行。重复的占位符名在 SQL 语句中是各自独立的绑定，在 PL/SQL 块中是一个绑定。缺少或多余参数是 ORA-01008 和 ORA-01006；IN 绑定在 OUT 位置或 OUT 绑定在 IN 位置是 ORA-06536 或 ORA-06537；带 `INTO` 或用 `OPEN FOR` 字符串时使用 OUT 或 IN OUT 是 PLS-00254。返回多行的动态 DML `RETURNING INTO` 把第一行放入目标后引发 TOO_MANY_ROWS，捕获时的 SQLERRM 是 DML Returning 的消息；SQL%ROWCOUNT 对 UPDATE 和 DELETE 为 2，对 MERGE 为 0。
- 有数据库时，游标通过 `Sql::open`、`fetch`、`close`、`describe` 和 `execute_returning` 使用数据库的真实游标；没有数据库时，由描述的答案给出查询的行，动态语句按文本和占位符匹配。
- BULK COLLECT 到记录集合：`SELECT ... BULK COLLECT INTO`、`FETCH ... BULK COLLECT INTO ... [LIMIT n]` 和 `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` 把每一行作为集合的一个记录，字段按位置对应。
  - 编译错误：列少于或多于字段，SELECT 是 ORA-00913 或 ORA-00947，显式游标或强游标变量的 FETCH 是 PLS-00394；记录集合与其他目标一起出现，SELECT 是 PLS-00494，FETCH 和 EXECUTE IMMEDIATE 是 PLS-00597；显式游标的列类型不相容时 FETCH 是 PLS-00386。
  - 运行时错误：对动态字符串打开的弱游标变量或 EXECUTE IMMEDIATE，列少时是 ORA-01007，列多时是 ORA-00932；行数超过 varray 的上限是 ORA-22165；值过长是 ORA-06502 “Bulk Bind: Truncated Bind”，数超出精度是 ORA-06502 “Bulk bind: Error in define”。
  - 拒绝：记录或集合类型的字段、与 BOOLEAN 之间的转换，以及无法转换的值（[evidence.md](../../evidence/plsql.md#plsql-cursors)，`tests/cases/bulk_records.toml`）。
- 仍然拒绝：带 `USING`、`BULK COLLECT` 或 `INTO` 的静态 `OPEN FOR` 查询（Oracle 的 SQL 解析器以 ORA-03049 拒绝）。
- 测试：`crates/cobaltite-plsql/tests/cases/cursors.toml`，对照 Oracle Database Free 23.26.4 检查；以及 `cursors_and_dynamic_sql_by_the_interpreter`（crates/cobaltite-interp/tests/sql）。

记录和 %ROWTYPE（LR 23 第 5 章“Using %ROWTYPE”、第 6 章“PL/SQL Collections and Records”、第 14 章“%ROWTYPE Attribute”“Record Variable Declaration”）：RECORD 类型和集合按第 6 章支持；表或视图的 `T%ROWTYPE`、显式游标的 `c%ROWTYPE` 和强 REF CURSOR 的 `v%ROWTYPE` 是记录，字段的名字和类型来自列（NUMBER、VARCHAR2、CHAR、DATE、TIMESTAMP、RAW、ROWID 和 BOOLEAN；NCHAR 和 NVARCHAR2，长度按字符计；INTERVAL YEAR TO MONTH 和 INTERVAL DAY TO SECOND，带年或日以及小数秒的精度）；弱 REF CURSOR 或 SYS_REFCURSOR 没有行类型（在变量处是 PLS-00320，并结束编译）。没有数据库时，`SELECT * FROM T` 和游标查询的列来自带 `columns` 的答案（见上）；没有时 %ROWTYPE 带着原因被拒绝。两个 %ROWTYPE 记录和游标 FOR 循环记录在字段种类和顺序相同时兼容，也与相同字段种类的 RECORD 类型兼容；两个 TYPE RECORD 类型不兼容。SELECT INTO、RETURNING INTO、FETCH INTO 和 EXECUTE IMMEDIATE INTO 按位置把一行放入记录字段，像赋值一样转换：列少于字段是 ORA-00913，位置在 INTO 列表之后；列多是 ORA-00947；记录与其他目标一起出现时，SELECT INTO 是 PLS-00494 和 ORA-03056，FETCH 是 PLS-00597；显式游标或强游标变量的列不同是 PLS-00394。未知表在表名处是 PLS-00201（[evidence.md](../../evidence/plsql.md#plsql-records)，`tests/cases/rowtype.toml`）。

文本中的日期，TO_DATE 和 TO_TIMESTAMP（SQL Language Reference 19 第 2 章“String-to-Date Conversion Rules”）：

- 不带 FX 时，可以用别的标点代替格式中的标点。文本中的空格和标点可以比格式多，也可以比格式少：`TO_DATE('Jan  5 2024', 'Mon DD YYYY')` 和 `TO_DATE('Jan 5 2024', 'Mon  DD YYYY')` 都是 2024 年 1 月 5 日。
- 文本中完全没有与格式的标点和空格对应的字符时，其后的数字必须位数齐全。`'Jan05 2024'` 符合 `Mon DD YYYY`；`'Jan5 2024'` 是 ORA-01861。
- 在下列情况下，块以 `not supported yet in PL/SQL: …` 终止，因为结果取决于当前日期。最后一列是可用的写法。

| 使块终止 | 消息 | 改写为 |
| --- | --- | --- |
| `TO_DATE('31-01-24', 'DD-MM-YY')` | `YY in TO_DATE, whose century is that of the current year` | `TO_DATE('31-01-24', 'DD-MM-RR')` |
| `TO_DATE('31-01', 'DD-MM')` | `a date without a year in TO_DATE, whose year is that of the current date` | `TO_DATE('31-01-2024', 'DD-MM-YYYY')` |
| `TO_DATE('2024', 'YYYY')` | `a date without a month in TO_DATE, whose month is that of the current date` | `TO_DATE('2024-01', 'YYYY-MM')` |

块中的 RAW 值（SQL Language Reference 23，HEXTORAW 和 RAWTOHEX；PTR 23，UTL_RAW 一章）：

- 表达式中的 HEXTORAW 和 RAWTOHEX，以及 UTL_RAW（也写作 SYS.UTL_RAW）的函数和常量 BIG_ENDIAN、LITTLE_ENDIAN、MACHINE_ENDIAN：位运算、字节、比较、连接、转换、复制、覆盖和范围函数，与文本、BINARY_INTEGER、NUMBER、BINARY_FLOAT、BINARY_DOUBLE 的互转，以及 AL32UTF8、UTF8、WE8ISO8859P1、US7ASCII 之间的 CONVERT。包内的错误带有 Oracle 给出的 SYS.UTL_RAW 行号（[evidence.md](../../evidence/plsql.md#plsql-utl-raw)）。
- 拒绝：不是合法 UTF-8（CAST_TO_VARCHAR2）或 AL16UTF16（CAST_TO_NVARCHAR2）的字节、NaN 和无穷，以及其他字符集。
- 测试：crates/cobaltite-plsql/tests/cases/utl_raw.toml，对照 Oracle Database Free 23.26.4 检查。

块中的 BINARY_FLOAT 和 BINARY_DOUBLE（LR 23 第 3 章；SQL Language Reference 23 第 2 章和第 7 章）：

- 类型、SIMPLE_FLOAT 和 SIMPLE_DOUBLE、字面量 `1.5f` 和 `2d`，以及 BINARY_FLOAT_NAN、BINARY_DOUBLE_INFINITY 等常量。
- 带 NaN 和无穷的 IEEE 算术和比较，IS [NOT] NAN 和 IS [NOT] INFINITE。
- 与 NUMBER、PLS_INTEGER 和文本之间以 Oracle 的文本形式（`1.5E+000`）转换，TO_BINARY_FLOAT、TO_BINARY_DOUBLE、NANVL、TO_CHAR 和 TO_NUMBER，以及 DATE 加天数。
- 单个值的 ABS、CEIL、FLOOR、ROUND、TRUNC、SQRT 和 SIGN，指定位数的 ROUND 和 TRUNC（NUMBER），以及 EXP、LN、LOG、POWER、ATAN2、SIN、COS、TAN、ASIN、ACOS、ATAN、SINH、COSH、TANH、REMAINDER、GREATEST、LEAST 和 NULLIF。
- EXP、LN、LOG、POWER、ATAN2 以及三角函数和双曲函数的最后一位数字不取自系统的 C 库。在 Linux（x86-64）上对 42000 个值的测量中，有 11 个的最后一位与 Oracle 不同：EXP 8 个，SIN 2 个，COSH 1 个（[证据](../../../evidence/plsql.md#plsql-binary-float)）。
- Oracle 与 IEEE 754 不同之处，给出 Oracle 的值：1 或 -1 的 POWER 和 `**`，指数为无穷大时是 NaN；`POWER(-Inf, Inf)` 是 -Inf；`/`、MOD 和一元负号得到的零没有符号，所以 `1 / -0d` 是 Inf（[证据](../../../evidence/plsql.md#plsql-binary-float)）。
- 静态 SQL 中的这两种类型的变量和列。
- 拒绝：无穷或 1.0E+126 以上的值放入 NUMBER（Oracle 给出显示为 `~` 的 NUMBER）、这两种类型的其他 SQL 函数、它们到文本或 BOOLEAN 的 CAST，以及其列的 BULK COLLECT（[evidence.md](../../evidence/plsql.md#plsql-binary-float)）。
- 测试：crates/cobaltite-plsql/tests/cases/binary_float.toml，对照 Oracle Database Free 23.26.4 检查。

会话函数 USER、UID、SYS_CONTEXT 和 SYS_GUID（SQL Language Reference 23 第 7 章）有 `connect` 时取数据库的值，没有时取 `[database.session]` 的值：

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"

[database.session]
user = "COBALTITE"        # USER，以及 SYS_CONTEXT('USERENV', 'SESSION_USER')
uid = 136                 # UID，以及 SYS_CONTEXT('USERENV', 'SESSION_USERID')

[database.session.userenv]
CURRENT_SCHEMA = "APP"    # SYS_CONTEXT('USERENV', 'CURRENT_SCHEMA')
PROXY_USER = false        # false 表示 NULL
```

- `user` 是文本，`uid` 是 32 位整数。`userenv` 为程序要问的每个 USERENV 参数给出文本，或用 `false` 表示 NULL；名字大小写皆可，只能出现一次。
- `userenv` 中不是 USERENV 参数的名字（SQL Language Reference 23，SYS_CONTEXT，Table 18，以 Oracle Database Free 23.26.4 接受的为准）在读文件时就是错误：那样的调用会引发 ORA-02003。
- 只有两个值由其他值推出，因为手册说它们相同：SESSION_USER 是 `user`，SESSION_USERID 是 `uid` 的数字（Table 18 的 “the session user (the user who logged on)”，即 USER 和 UID 所指的用户），除非 `userenv` 给出了它们。
- 没有数据库时，以下内容带着原因被拒绝：SYS_GUID（只有数据库能生成）、USERENV 以外的命名空间，以及文件没有给出的值。
- `[database.session]` 与 `connect` 同时出现时，读文件即报错（此时由数据库回答）；没有 `plsql = "interpreter"` 时也一样。
- 无论有无数据库，解释器自己处理：不是参数的名字引发 ORA-02003、长度的转换（ORA-01722 及 Oracle 的详情行）、NULL 实参或 1 到 4096 以外的长度得到 NULL、长度保留的字节数，以及编译错误（PLS-00306、PLS-00221、PLS-00321、PLS-00382）（[evidence.md](../../evidence/plsql.md#plsql-session-functions)）。
- Java 运行时以相同的键读取 `[database.session]`，以相同的消息拒绝相同的内容；它还没有 PL/SQL 解释器。
- 测试：crates/cobaltite-plsql/tests/cases/session.toml，对照 Oracle Database Free 23.26.4 检查（其中 `database = true` 的用例让解释器连着数据库运行）；`session_functions_by_the_interpreter`（crates/cobaltite-interp/tests/sql）；`session_values_of_the_description`（crates/cobaltite-description）；`database_and_its_session_read_the_same_in_rust_and_java`（crates/cobaltite-java/tests/descriptions.rs）。

块中的宿主表（Pro\*COBOL Programmer's Guide 10.2，6-10 至 6-13）是 `INDEX BY BINARY_INTEGER` 的 PL/SQL 表：宿主表的第 1 到第 n 个元素就是其 PL/SQL 表的第 1 到第 n 个元素，块返回的元素个数与执行后的 PL/SQL 表相同。

- 块只给元素赋值的表是 OUT，与数据库相同：块开始时没有这些元素，最后一个得到值的元素之前的元素返回 NULL，之后的元素在程序中保持不变。块只读取的表保持原样，空文本也一样（在 Oracle Database Free 23.26.4 上实测，测试 cobaltite-plsql 的 `a_host_table_which_a_block_only_gives_values_6_10` 和 `a_host_table_which_a_block_only_gives_values_t0656`）。
- 块以 `:T(i)` 读写元素，块中的 SQL 语句也可以（作为值，或作为 `SELECT ... INTO` 的目标）；单独的 `:T` 是整个表（Pro\*COBOL 把它绑定到子程序的表）。解释器接受块中的 `:T(i)`，块的语法（SQL.kg：`plsqlHostParameter`，以及 `comparand` 和 SELECT 的 INTO 目标）也接受。
- 元素类型与数据库绑定的一致（Pro\*COBOL Programmer's Guide 10.2，6-11，Table 6-1）：数值宿主表为 NUMBER，PIC X 宿主表（CHARF）为元素字节数的 CHAR（19c，4.1.2.2 GUID-C6E97CC3，6.6 GUID-F737A34F），PICX=VARCHAR2、VARCHAR，以及 EXEC SQL VAR 的 VARCHAR2、STRING、VARCHAR 和 LONG VARCHAR 为 VARCHAR2(8000)，CHARZ 和 LONG 为 CHAR(2000)；对更长的元素，与数据库路径的更大的大小相同（[见上](#plsql-解释器)）。表之外的 CHARF 宿主变量在块中也是其字节数的 CHAR。
  - CHARF 元素或变量的值就是传来的值，带着数据项的尾随空格；块赋给它的值补空格到字节数，比较时按补空格语义（实测：对 PIC X(4)，"AB  " 的 `LENGTH(:T(1))` 为 4，`:T(2) := 'ZZ'` 和 `:C := 'Q'` 之后也为 4）。
  - 更长的值是 VALUE_ERROR，块的异常处理器可以捕获；结束了块的则与数据库一样是 `USQ051`（[未规定行为](../../unspecified-behaviour.md#exec-sql-的点)）。
  - 解释器按数据库字符集计算 CHAR 的字节数（见下），所以 NLS_LANG 与数据库字符集相同时（两者都是 JA16SJIS：PIC X(4) 中的 U+30A2 为 X'8341' 加两个空格），给这种变量或元素赋值的块照常执行。字符集不同时，可能给它赋值的块在执行前拒绝：默认级别由 `USQ051` 拒绝，`measured` 时由解释器拒绝，因为此时 Oracle 给 PL/SQL 的较大 CHAR 没有任何手册写明；只读取它们的块照常执行。测试：`a_charf_given_a_value_with_the_interpreter_at_this_database_t0391`（tests/oracle_sjis.rs），`a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455`（cobaltite-description）。
  - 受影响的程序：PICX=CHARF 时，在块中使用 STRING、VARCHAR 或 LONG VARCHAR 宿主表的程序，它们以前按 CHAR(2000) 传送。

    | 程序 | 以前 | 现在 | 需要做的 |
    | --- | --- | --- | --- |
    | 给元素赋值，`:S(2) := 'ZZ'` | 用空格补到数据项末尾 | `ZZ`，其后是 STRING 的 LOW-VALUE，VARCHAR 则长度为 2 | 无，或在块中用 RPAD 补空格 |
    | 把元素与带末尾空格的文本比较，`:S(1) = 'A '` | `A` 时为真 | 为假 | 使用 RTRIM，或改用 CHARF 宿主表 |
    | 把表传给 TABLE OF VARCHAR2 形参 | ORA-06550（SQLCODE -6550） | 执行；NLS_LANG 和数据库都是 JA16SJIS 时 Java 拒绝 | 无 |
    | 把表传给 TABLE OF CHAR 形参 | 执行 | ORA-06550（SQLCODE -6550，PLS-00418），因为表的类型不同 | 把形参改为 TABLE OF VARCHAR2，或把宿主表改为 CHARF：`EXEC SQL VAR S IS CHARF(n)`，或不带 EXEC SQL VAR 的 `PIC X`。Java 只接受前一种 |
    | 在 Java 中使用 | 拒绝 | 按元素使用时执行；整体使用时如上所述 | 无 |

  - `plsql = "database"` 且 NLS_LANG 与数据库字符集不同时，按 CHAR 传送的元素如果太长，Oracle 可能给块过小的 LENGTH（NLS_LANG 为 US7ASCII 时，3000 个字母得到 2846），因此在块执行前拒绝。CHARZ 和 LONG 的界限是：US7ASCII 超过 2000 字节，JA16SJIS 超过 4000 字节（全部为 ASCII 字符时 8001），UTF8 超过 6000 字节，AL32UTF8 超过 8000 字节；CHARF 是超过 8001 字节，JA16SJIS 除外。请把 NLS_LANG 设为数据库的字符集，或让该表按 VARCHAR2 传送。块只给元素赋值的表照常执行，解释器和 Java 使用自己的变量，也照常执行（[evidence.md](../../../evidence/sql.md#plsql-char-tables-in-another-set)）。
  - CHAR(2000) 元素保留 OCI 给它的长度，以及从同一表的其他元素复制来的长度；其他赋值会把它补空格到 2000 个字符（实测：值为长度为 1 的 "C" 时 `LENGTH(:T(3))` 为 1；`:T(2) := 'ZZ'` 得到 2000 个字符）。
  - 测试：`charf_host_variables_by_the_interpreter_guid_c6e97cc3`（cobaltite-interp），`a_charf_bind_is_a_char_of_its_bytes_guid_c6e97cc3` 和 `a_charf_host_table_is_a_table_of_char_of_its_bytes_guid_f737a34f`（cobaltite-plsql），`the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3`（tests/oracle.rs，连接数据库）。
  - 读取 1 到 n 以外的下标是 NO_DATA_FOUND。写入则是块返回宿主表时的 ORA-06513，此时任何绑定变量都不返回（实测）。
  - 数据库路径（OCI）在第一个元素之后的元素被补到 2000 个字符、而第一个没有时还会报 ORA-01405，没有手册写这一点；解释器在这里按 PL/SQL 的语义（[evidence.md](../../evidence/plsql.md#plsql-host-tables)）。
- 块外的宿主表语句（SELECT INTO、FETCH、INSERT、UPDATE、DELETE、MERGE）与以前一样：有 `connect` 时交给数据库，没有时交给输入描述的答案。有 `connect` 时，解释器执行块，数据库执行这些语句。
- 测试：`host_tables_in_blocks_by_the_interpreter`（crates/cobaltite-interp/tests/sql）、`host_tables_in_blocks`（crates/cobaltite-parser/tests/plsql.rs，语法），以及 apps/cobaltite-cli/tests/oracle/hosttab（用答案、用数据库、数据库旁用解释器）。

解释器的用例（Oracle Database 也跑同一批）在 `crates/cobaltite-plsql/tests/cases/*.toml`；第二份实现也可以跑。每个 `[[case]]` 有：

| 键 | 含义 |
|---|---|
| `name`、`manual` | 演示什么，以及手册的版本和页码 |
| `block` | 块的文本，绑定变量 `:1`、`:2`…… 按首次出现的顺序编号 |
| `binds` | 每个绑定变量一项，按上述顺序：`type = "number"`、`"text"`、`"date"`（`YYYY-MM-DD HH:MI:SS`）、`"boolean"`（`TRUE`、`FALSE`）或 `"raw"`（十六进制字符），`value` 为文本，NULL 省略 |
| `gives` | 块执行后各绑定变量的值：`{ value = "..." }`，NULL 为 `{}` |
| `error`、`message` | ORA 码和消息各行；以 `...` 结尾的行表示行首，最后一行 `...` 表示后面还有任意多行 |
| `refused` | `not supported yet` 消息的一部分；Oracle Database 不跑这个用例 |
| `oracle = false` | 手册有结论而 Oracle Database Free 23.26.4 做得不同的用例；Oracle Database 不跑它 |
| `database = true` | SQL 需要数据库的用例：解释器借助 Oracle Database 跑它，文件开头的 `setup` 和 `cleanup` 语句建立和删除它的表 |

## T-SQL 解释器

已调研，目前不计划实现：用户搁置了实现，下面的设计留待以后启动时使用。它是一个 T-SQL 解释器，用于 OpenESQL 程序以 `CALL` 或 `EXECSP` 调用的 SQL Server 存储过程（iaq1742951816041、gmc1742952483983）。它将以 PL/SQL 解释器为模型，放在独立的 crate 中。调研、范围、版本、测试和拒绝项见 [evidence.md](../../evidence/sql.md#tsql)。

- `[database] tsql = "database" | "interpreter" | "mock"`（提议的名称），与 Pro\*COBOL 的 `plsql` 相同。`"interpreter"` 需要 `kind = "sqlserver:2017"`、`"sqlserver:2019"`、`"sqlserver:2022"` 或 `"sqlserver:2025"`。这些是 Microsoft Learn 上 Transact-SQL 参考的版本，也是 Visual COBOL 12.0 的 OpenESQL 测试过的版本（txg1742951277566）。
- 解释器执行存储过程的主体：变量、IF 和 WHILE、RETURN、对其他存储过程的 EXECUTE、TRY...CATCH、RAISERROR、THROW 和 PRINT，以及其版本的内置函数。主体中的 SQL 语句（包括临时表）有 `connect` 时交给数据库，没有时交给答案。没有我们自己的 SQL 引擎。
- 存储过程给程序的是返回状态（`:R = CALL`）、输出参数、结果集（CALL 的游标、`GET NEXT RESULT SET`）和消息。它们遵循 SQL Server 的规则：PRINT 为 SQLSTATE 01000，严重级别 11 以上的 RAISERROR 为 42000（按 OpenESQL 的规则即 SQLCODE 1 和 -10000，fne1742952527671）。这些 SQLSTATE 来自 2017 和 2019 的 SQL Server Native Client 页面，对 2022 和 2025 是推断。
- 一开始就拒绝：RETURN NULL（没有页面给出其警告的 SQLSTATE）、游标输出参数、以游标调用的存储过程的输出宿主变量、THROW 以及解释器自己引发的错误的 SQLSTATE，以及没有数据库时除二进制排序规则外的文本比较。
