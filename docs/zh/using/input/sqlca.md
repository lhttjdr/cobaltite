# Pro*COBOL 的 SQLCA 与回答

[English](../../../using/input/sqlca.md) · 简体中文 · [日本語](../../../ja/using/input/sqlca.md)

本文是英文版 [`docs/using/input/sqlca.md`](../../../using/input/sqlca.md) 的翻译，以英文版为准。

属于 [描述程序的输入](README.md)。相关：[文档目录](../../README.md#文档目录)

MODE=ORACLE 和 ANSI13 时，状态在 SQLCA 中，SQLCA 必须在 SQL 语句的作用范围内（G 2-7、2-20，8.0.5 到 26 各版 Programmer's Guide 都如此）；只有自己的 `SQLCODE` 而没有 SQLCA 的程序会被拒绝。只有 8-9 暗示另一种情况（「if you have explicitly declared SQLCODE and not included SQLCA」），而那是关于 SQLGLM 的。

- NESTED=YES（默认）时，`EXEC SQL INCLUDE` 给出的 SQLCA、ORACA 和 SQLDA 是 GLOBAL，所以没有自己 SQLCA 的嵌套程序也有它们（2-17、14-23）。
- 程序自己声明的按写法处理，NESTED=NO 时都不是 GLOBAL。
- `EXEC SQL INCLUDE SQLCA.ANX` 给出 EXTERNAL 的 SQLCA（2-20）；这个名字的文件先于 `SQLCA.cpy` 被找到。

## ORACA

ORACA=YES 时，每条语句之后填写 ORACA（8-17 至 8-21）；这时 ORACA 必须在语句的作用范围内，来自 `EXEC SQL INCLUDE ORACA`（14-24），否则程序被拒绝。ORACA=YES 和 NO 可以像下面其他选项那样给出，也可以写在源代码的 `EXEC ORACLE OPTION` 中，从该处起作用到文件末尾（14-6）。

- ORASTXTF 决定何时保存语句文本：0 从不，1 在 SQLERROR 时，2 在 SQLERROR 或 SQLWARNING 时，3 总是（8-19）；其他值会使程序停下，因为手册没有说明。
- ORASTXTC 存放 `CALL "SQLGLS"` 给出的字节，最多 70 个，ORASTXTL 是整个文本的字节数（19, 8.4.5.8, 8-22：“At most, the first 70 characters of text are saved”，存入 Figure 8-3 的 PIC X(70)）。
  - 因此编码中有两种码位的字符保持源程序的码位，文本在字符之前截断，解释器、编译后的程序和 Java 相同。
  - 这些字节未知，或有 NLS_LANG 字符集没有的字符时，这些字段成为未知，而不像 SQLGLS 那样拒绝：语句照常执行，读取它们的程序停下。这样的字符在 70 个字节之后时，只有 ORASTXTL 未知。包含它们的 ORASTXT 和整个 ORACA 也未知（测试 `oraca_groups_with_orastxtc_not_known_8_22`）；Java 在那里同样停下，但报出的是字段名而不是组名（Java 尚未对应）。
  - 测试：`orastxtc_holds_the_bytes_which_sqlgls_gives_8_22` 和 `statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22`（cobaltite-interp tests/sql/cases.rs，Java 也运行）；tests/compile/sql-oracle-orastxtc-sjis.cbl（cobaltite-cli，编译后与 `run` 相同）；`oraca_text_not_known_stops_a_compiled_program_8_22`（cobaltite-cli tests/compile.rs：编译后的程序继续执行，在查看处结束）。
- CONNECT、FETCH、COMMIT 和 ROLLBACK 由 Pro\*COBOL 解析，所以不保存其文本（8-20）。EXECUTE IMMEDIATE、PREPARE、EXECUTE、OPEN 以及其他送给 Oracle 的语句保存文本；方法 2 和 3 的示例在 EXECUTE 或 OPEN 失败后显示已准备语句的文本（9-11 至 9-17）。对 CLOSE、DESCRIBE 等，手册没有说 Oracle 是否解析它们，所以之后文本各字段为未知。
- ORASFNMC 是源文件名（不含文件夹），最多 70 字节，ORASFNML 是存入的字节数（19, 8.4.5.9, 8-23：「At most, the first 70 characters are stored」）。ORASLNR 是 `EXEC SQL` 开始的行（手册说「at (or near)」，8-20）。
  - 字节是文件名在源程序编码中的字节，与字面量相同，在字符之前截断；与 NLS_LANG 无关，因为 SQLLIB 填写 ORACA 时只有 Pro\*COBOL 生成的程序含有这个名字。手册没有说是哪些字节；解释器、编译后的程序和 Java 做法相同。
  - 70 字节内的字符在该编码中没有码位或有多个码位（≒，Shift_JIS 的 X'81E0' 和 X'8790'）时，两个字段都无法得知：语句照常执行，读取它们的程序停止。Java 拒绝编码不是 UTF-8、Shift_JIS、EUC-JP、ISO-8859-1、US-ASCII 时的非 ASCII 文件名。
  - 测试：`orasfnmc_holds_the_bytes_of_the_name_of_the_file_8_23`（cobaltite-interp tests/sql/cases.rs，Java 也运行）；`orasfnmc_in_the_encoding_of_the_source_compiled_8_23`（cobaltite-cli tests/compile.rs，Shift_JIS 的 顧客更新.cbl，编译后与 `run` 相同）。
- 游标缓存的统计（ORAHOC、ORAMOC、ORACOC、ORANOR、ORANPR、ORANEX）是 SQLLIB 与数据库交互的结果，而这里没有数据库：设置它们的 COMMIT 或 ROLLBACK 之后（8-20），它们为未知。
- ORACCHF、ORADBGF 和 ORAHCHF 只让 SQLLIB 自检，这里不起作用。
- ORACAID 和 ORACABC 保持程序中的值，因为手册没有说 SQLLIB 何时设置它们。

对值未知的字段，`run`、编译后的程序和 Java 的做法相同：语句之后程序继续执行，在查看该字段的地方结束并说明原因（[整个 SQLCA](sql.md#整个-sqlca)）。

## 警告与截断的文本

回答可以设置 SQLCA 的 SQLWARN2 到 SQLWARN5 标志（8-8、8-9），此时也设置 SQLWARN0：

```toml
[[sql]]
statement = "SELECT AVG(SAL) ..."
rows = [[1500]]
sqlwarn = [2]          # 组函数忽略了 NULL
```

- 文本被截断时设置 SQLWARN1。SQLWARN4、6 和 7 已不再使用（8-9）；版本 8.0 时，没有 WHERE 的 UPDATE 和 DELETE 之后设置 SQLWARN4（8.0.5，9-25）。
- 使用数据库时，以下各项的 SQLCODE 均为 0（6-16、8-7）：
  - SQLWARN2：组函数忽略了 NULL，SQLSTATE 为 01003（8-9、8-22）。在 `SELECT INTO` 时设置，也在取得该行的 `FETCH` 时设置；预取行时（[`PREFETCH`](databases.md#预取的行)）在取得其所在批的 `FETCH` 时设置。以 NOT FOUND 结束的 `FETCH` 不设置，因为 Oracle 客户端此时不给出警告。
  - SQLWARN3：查询的列多于宿主变量，宿主变量得到前面的列（8-9）。宿主变量多于列是点 `USQ116`，被拒绝。
  - SQLWARN5：静态的 `EXEC SQL CREATE` 过程、函数、包或包体编译不通过（6-16、8-9）。其他编译出错的语句（类型、触发器、视图、`ALTER`、动态 SQL）之后，该标志是点 [`USQ120`](../../unspecified-behaviour.md#exec-sql-的点)；块之后是 `USQ115`。
  - 只有 SQLWARN3、SQLWARN4 或 SQLWARN5 时，SQLSTATE 为 01000，即表 8-4 中的“warning”类；文本被截断时为 01004。
- 有些标志没有页面或实测能确定：[无法得知的标志](#无法得知的标志)。
- 测试：tests/oracle/sqlwarn 和 sqlstate（run、编译后和 Java），`flags_of_sqlwarn_in_doubt_usq115_8_9_5_8`、`flags_of_sqlwarn_which_are_not_known_8_9_5_8_usq115`。
- `WHENEVER SQLWARNING` 也针对 SQLWARN0，即使 `sqlcode = 0`（8-11）。
- 比宿主变量长的文本会被截断，其长度放入指示变量；对 `PIC N` 和 `PIC G`，两者都按字符计（4-30）。

### 无法得知的标志

在下列语句之后，所列标志是点 [`USQ115`](../../unspecified-behaviour.md#exec-sql-的点)；没有设置其他标志时，SQLWARN0 也是：

| 语句 | 标志 |
| --- | --- |
| 没有 WHERE 的 UPDATE 或 DELETE：静态的、`EXECUTE IMMEDIATE` 的，或在其 `PREPARE` 时，从版本 8.1 起（5-8、E-66 与 8-9 矛盾） | SQLWARN4、SQLWARN5 |
| 有组函数的 INSERT、UPDATE、DELETE、MERGE、CREATE TABLE ... AS SELECT 或 CREATE MATERIALIZED VIEW（8-9），也包括预备语句的 `EXECUTE`；使用数据库时，`CREATE` 由 `PREPARE` 执行（9-4），所以是在 `PREPARE` 时；`COUNT(*)` 和带 `OVER` 的函数除外，不执行查询的 BUILD DEFERRED 或 ON PREBUILT TABLE 视图也除外 | SQLWARN2 |
| 版本 8.0 时数据库的警告（8.0.5 的 9-20 与 9-25 矛盾） | SQLWARN2、SQLWARN5 |
| 块编译的对象有错误（8-9） | SQLWARN5、SQLSTATE |

- 不看这些标志的程序照常运行。`cobaltite run`、编译后的程序和 Java 在程序查看这样的标志时停止，没有设置其他标志时也在 `WHENEVER SQLWARNING` 处停止；只查看表示文本截断的 SQLWARN1 时继续运行。
- 消息中有 `SQLWARN after DELETE without WHERE`、`SQLWARN after INSERT with a group function` 等文字，以及互相矛盾的页面。
- 视图的查询中有组函数时不会告知：程序看不到标志。

要继续运行，请把语句写得没有疑问：

```cobol
           EXEC SQL DELETE FROM CBL_SWT WHERE 1 = 1 END-EXEC.
```

```cobol
           EXEC SQL SELECT SUM(V) INTO :N FROM CBL_SWT END-EXEC.
           IF SQLWARN2 = "W" DISPLAY "NULLS LEFT OUT" END-IF.
           EXEC SQL INSERT INTO CBL_SWT VALUES (2, :N) END-EXEC.
```

请在两条语句之间查看 SQLWARN2：组函数忽略了 NULL 时由 `SELECT` 设置，`INSERT` 会将其复位。

也可以用 `--unspecified USQ115=unguaranteed` 接受空白的标志，此时会给出警告。

**受此影响的程序。** 在以前的版本中，无论用 `run`、编译后运行还是用 Java，上表中的标志都是空白。

| 程序的写法 | 原来的结果 | 现在的结果 | 处理办法 |
| --- | --- | --- | --- |
| 在表中的语句之后查看这样的标志或 SQLWARN0 | 看到空白并继续运行 | 在查看处停止；该语句以及两者之间的内容已经执行 | 按上面的写法改写语句，或者接受空白的标志 |
| 执行这样的语句时，带动作的 `WHENEVER SQLWARNING` 正在生效 | 不执行该动作 | 在该语句之后停止，语句已经执行 | 同上 |
| 对数据库执行 `SELECT INTO` 或 `FETCH`，组函数忽略了 NULL，而程序查看 SQLWARN2，或者带动作的 `WHENEVER SQLWARNING` 正在生效 | 标志为空白 | SQLWARN0 和 SQLWARN2 为“W”，并执行该动作 | 如果 NULL 不应引起警告，请在查询中排除它们，例如 `WHERE V IS NOT NULL` |
| 用静态 `CREATE` 建立的过程、函数或包不能通过编译，而程序查看 SQLWARN5，或者带动作的 `WHENEVER SQLWARNING` 正在生效 | 标志为空白 | SQLWARN0 和 SQLWARN5 为“W”，并执行该动作 | 改正该程序单元的文本 |

下面的程序显示 `DELETED`，然后在 `IF` 处停止：

```cobol
           EXEC SQL DELETE FROM CBL_SWT END-EXEC.
           DISPLAY "DELETED".
           IF SQLWARN0 = "W" DISPLAY "WARNING" END-IF.
```

消息中有：

```text
what is in it is not known, as it comes from SQLWARN after DELETE without WHERE
```

在 `DELETE` 中写上 `WHERE 1 = 1` 就会继续运行。不修改源代码时，用下面的命令可以继续运行，并给出警告：

```sh
cobaltite run --dialect ibm --sql oracle --preprocess --input input.toml --unspecified USQ115=unguaranteed PROG.cbl
```

## 数字

- 对宿主变量过大的数字是 Oracle 的错误，使用回答和使用数据库时相同。错误码取决于数据项：

  | 宿主变量 | 错误 | SQLSTATE |
  | --- | --- | --- |
  | COMP、BINARY、COMP-4、COMP-5 | ORA-01455 | 22003 |
  | COMP-3，以及带 `SIGN LEADING SEPARATE` 的 DISPLAY | ORA-01457 | 22003 |
  | 其他形式的 DISPLAY：`PIC S9(n)`、`PIC 9(n)`、`SIGN LEADING`、`SIGN TRAILING SEPARATE` | ORA-24353 | 99999 |
  | COMP-1，对它过小的数字也是如此，例如 1E-38；COMP-2 容得下任何 NUMBER | ORA-01426 | 22003 |

  - SQLSTATE 按 Table 8-4（8-24），其中没有 ORA-24353。错误码是用 Oracle Database Free 23.26.4 的客户端实测的；文本见 Error Messages 10.2。对 DISPLAY 项判断 `SQLCODE = -1457` 的程序，也要判断 -24353，或判断 `SQLCODE < 0`。
  - 此时若 8 个字节容得下该数字，二进制项得到其低位字节，例如 65543 放入 `PIC S9(4) COMP` 为 7。只因四舍五入才过大的数字，例如 999.5 放入 `PIC S9(3)`，使 DISPLAY 项的各位数字变为 `:`。其他项保持原值。它之前的宿主变量已得到值，它之后的宿主变量和它的指示变量不变（在 Oracle Database Free 23.26.4 上实测）。
  - 该游标的下一次 `FETCH` 是点 `USQ117`，被拒绝：请 `CLOSE` 后重新 `OPEN`。
  - 查询给没有符号的 DISPLAY 项一个小于 0 的数字时，是 ORA-24355，SQLSTATE 为 99999，该项得到其各位数字：-1.5 放入 `PIC 9(3)` 为 002（实测）。请用 `S` 声明该项。由 CALL、RETURNING、块或描述符给出时被拒绝，尚未实现。对没有符号的 COMP-3 项被拒绝，因为没有页面说明它变成什么（4-12）。
  - 测试：tests/oracle/sqlrows、tests/oracle/hostdisp、tests/oracle-refused/negative-unsigned、`a_number_too_large_for_its_host_variable_4_31_8_24`、`the_sign_of_a_number_cut_to_0_and_the_limits_of_comp_1_4_5`。
- `PIC N` 发送的是它的字符。
- 给字符宿主变量（`PIC X`、`VARCHAR`，以及 `EXEC SQL VAR` 的 CHAR、CHARF、LONG、LONG VARCHAR、VARCHAR 和 VARCHAR2）的数字变成它的字符，左对齐并补空格；放不下时用科学记数法，如指南的例子：123456789 放入 6 个字符为 `1.2E08`（12.2 的 4-8；从 Precompilers 1.8 指南到 26 都相同）。
- 数字的小数位比数字宿主变量多时，多出的小数会丢失。是截断还是四舍五入取决于数据项：`SELECT 2 / 3 INTO :D FROM DUAL` 的结果为

  | 宿主变量 | 小数 | 2 / 3 |
  | --- | --- | --- |
  | `PIC S9(4) COMP`、BINARY、COMP-4、COMP-5 | 截断 | 0 |
  | `PIC S9(5)V99 COMP-3` | 截断 | .66 |
  | `PIC S9(5)V99 SIGN LEADING SEPARATE` | 截断 | .66 |
  | `PIC S9(5)V99`、`PIC 9(5)V99`、`SIGN LEADING`、`SIGN TRAILING SEPARATE` | 四舍五入，一半时远离零 | .67 |

  - COMP、COMP-4、COMP-5 和 BINARY 是 INTEGER，COMP-3 和 PACKED-DECIMAL 是 DECIMAL（Table 4-6，4-12）：“digits after the decimal point are truncated”（4-5）。DISPLAY 没有页面说明，这是用 Oracle Database Free 23.26.4 的客户端，对 Table 4-6 中 DISPLAY 的五种类型逐一实测的。
  - 各数据项需要一致时，请在查询中写 `TRUNC(x, 2)` 或 `ROUND(x, 2)`：这样每个数据项得到相同的数字。
  - 对四舍五入的 DISPLAY 项，小于末位一个单位的数字为 0，但从 0.9995 个单位起为 1 个单位：放入 `PIC S9(3)` 时 .9 为 0，.9995 为 1（实测）。
  - 值以任何方式到来时都是如此：SELECT、FETCH、RETURNING、CALL、ANSI 描述符和 SQLDA 的 INTEGER。
  - 块给 COMP-3 或 DISPLAY 数据项的数字会四舍五入：`EXEC SQL EXECUTE BEGIN :D := 1.999; END; END-EXEC` 使 `PIC S9(5)V99 COMP-3` 得到 2.00，而查询给出 1.99。在块中该数据项是 `NUMBER(7,2)`，其小数位数“determines where rounding occurs”（PL/SQL User's Guide 10.2，3-3；用 Oracle Database Free 23.26.4 的客户端实测）。COMP 和 COMP-5 在块中也是截断。
  - `EXEC SQL VAR ... IS DECIMAL(p,s)` 或 `DISPLAY(p,s)` 的小数位数会四舍五入（4-35）：2 / 3 为 .67。
  - SQLDA 的 DECIMAL（7）的格式的小数位数少于数字时，默认拒绝，即点 `USQ128`：11-14 说小数位数决定在哪里四舍五入，4-5 说 DECIMAL 被截断，没有页面说明格式适用哪一个。有这种 FETCH 的程序以 `not supported: the number ... for select-list item 1, a DECIMAL whose format has 2 decimals` 结束。请在查询中舍入，如 `ROUND(X, 2)`，或用 `--unspecified USQ128=unguaranteed` 运行，此时四舍五入：格式 `05.+02` 时 2 / 3 为 .67。
  - 小于 0 而截断后为 0 的数字，放入 COMP 或 COMP-3 项时为 0，没有符号的项也是如此。有符号的 DISPLAY 项保留符号：-1 / 3 在 `PIC S9(3) SIGN LEADING SEPARATE` 中为 `-000`，在 `PIC S9(3)` 中为 `00p`；由块给出时是没有负号的零（实测）。按数字比较时它等于 0，只是字节不同。
  - 指示变量为 0，SQLWARN1 为空白，因为没有文本被截断（5-3、8-9）。
  - 测试：tests/oracle/hostcut、tests/oracle/hostdisp、tests/oracle/hostsign、tests/oracle/hostlong、`numbers_with_more_decimals`、`a_number_of_40_digits_by_each_way_into_a_numeric_item_4_5_10_12_11_12`。
- COMP-1 和 COMP-2 最多以 15 位数字发送：COMP-2 的 .1 在 NUMBER 中为 .1；二进制浮点数不能精确表示的 COMP-1 的 .1 为 .100000001490116（用 Oracle Database Free 23.26.4 实测）。`WHERE` 能找到存入该 COMP-2 值的行。测试：tests/oracle/hostfloat、hostfloat-sent、hostfloat-mf、hostfloat-where、hostfloat-fetched。
- COMP-1 和 COMP-2 得到 Oracle 客户端由 NUMBER 换算出的二进制数，逐位相同。它往往不是最接近的数：1.9、.35 和 .7 比最接近的数大最后一位的 1 个单位，12 / 7 小 20 个单位。
  - 指南只说“FLOAT stores binary (not decimal) numbers”（4-5）。这里使用的算法，与用 Oracle Database Free 23.26.4 的客户端实测的每个数都相同：1 到 40 位、指数从 -130 到 125 的 10000 多个数，来自查询、块和 CALL（[探测程序](../../../../design/probes/procobol-sqlca/README.md)）。其他版本没有实测。
  - 客户端最多使用前 18 位，因此 39 或 40 位的 NUMBER（例如 1 / 3）也可以放入。COMP-1 由 COMP-2 的数得出。
  - 二进制数可能比十进制数略小，.29 就是如此，`MOVE` 到十进制项时截断为 .28。带小数的列应取到 COMP-3 项。
  - 测试：tests/oracle/hostfloat-digits、hostmf、`a_number_into_floating_point_is_that_of_the_client_4_5`、`a_number_of_40_digits_into_floating_point_4_5`、`numbers_as_the_client_of_oracle_gives_them_4_5`。
- 查询的 CHAR、VARCHAR2、NCHAR 或 NVARCHAR2 列，如果其文本是数字，可以取到数字宿主变量：'1234' 得到 1234（4-31）。之后与该值的 NUMBER 相同。
  - 算作数字的文本：符号、带小数点的数字以及 `E` 加指数，两侧可以有空格、制表符和换行符，例如 ' 12 '、'-1.5'、'.5'、'5.'、'1E3'、'1e-3'（用 Oracle Database Free 23.26.4 的客户端实测）。
  - 不是数字的文本，例如 '10F'、'- 5'、'5-'、'1E'、'1.2.3' 或空格，在 Oracle Database 23 中为 SQLCODE -3400，SQLSTATE 99999。含有非 ASCII 字符的文本也是如此，例如全角数字或全角空格。该项及其指示变量不变；同一行中位于它之前的宿主变量得到各自的值。程序查看 SQLERRMC 时被拒绝。
  - 得到 -3400 之后，该游标的下一次 `FETCH` 是点 `USQ117`，被拒绝：请 `CLOSE` 后重新 `OPEN`，或在查询中使用 `TO_NUMBER(x)`。
  - 超出 NUMBER 范围的文本，例如 '1E126'，因为不清楚 Oracle 按什么规则转换而被拒绝。在查询中写 `TO_NUMBER(x)`，文本就不再由客户端转换。
  - 小数点字符是会话的 NLS_NUMERIC_CHARACTERS 所指定的：为逗号时，'1,5' 是 1.5，'1.5' 不是数字（4-31）。
- 把 DATE、TIMESTAMP、INTERVAL、RAW、BLOB、CLOB、NCLOB 或 BFILE 列取到数字宿主变量，在 Oracle Database 23 中为 SQLCODE -932，SQLSTATE 42000（Table 4-9；用 23.26.4 实测）。
  - 起决定作用的是类型而不是值：值为 NULL 或查询没有行时也是如此。该语句的宿主变量都得不到值，位于该列之前的也一样。`OPEN` 不出错，每次取到数字的 `FETCH` 都出错。
  - 游标停在原来的行：取到 `PIC X` 的 `FETCH` 得到以 -932 结束的 `FETCH` 没有取到的那一行（对游标和游标变量实测）。
  - 在 Java 中，如果 `SELECT INTO` 的第一行本身有错误，例如 DATE 旁边有除以零，则 SQLCODE 是该错误的代码，因为 JDBC 在执行时就取第一行。`run` 和编译后的程序与 Oracle 一样为 -932。
  - 把 ROWID、UROWID、LONG、LONG RAW 或 JSON 类型的列取到数字被拒绝，BINARY_FLOAT 或 BINARY_DOUBLE 的值也被拒绝。后两者尚未支持：不清楚 Oracle 按什么规则转换它们。
- 在 23 之前的版本中，是数字的文本被接受；不是数字的文本和上述类型的列被拒绝，因为没有手册说明它们给出哪个错误。
- 尚不支持而被拒绝的有：由块、CALL、RETURNING、描述符和描述中的回答给数字的文本。
- 测试：tests/oracle/hosttextnum、tests/oracle/hosttextnum-time、tests/oracle/hosttextnum-cursor、tests/oracle-refused/text-number-*、tests/oracle-refused/fetch-after-no-number、`texts_into_numbers_4_31`、`texts_into_numbers_as_in_rust_4_31`。
- `rows` 和 `sets` 中以及来自数据库的数字可以是 Oracle 的任何 NUMBER。
  - NUMBER 从小数点向两侧最多有 20 对数字，即 39 或 40 位（SQL Language Reference 10.2，2-10），指数从 -130 到 125（23，2-12）。1 / 3 有 40 位，12 / 7 有 39 位，多数除法和 AVG 的结果也是如此。超过 20 对的被拒绝。
  - 39 或 40 位的数字可以放入 COMP、COMP-5、COMP-3、DISPLAY、COMP-1 和 COMP-2。`PIC X`、`VARCHAR` 以及 `EXEC SQL VAR` 的 NUMBER 或 VARNUM 需要它的全部数字，尚不支持；IBM 方言的十六进制 COMP-1 和 COMP-2 也尚不支持：程序以 `not supported yet: the number ... of 40 digits into :H` 结束。在查询中，`ROUND(x, 10)` 给出可放入 NUMBER 和 VARNUM 的数字，`TO_CHAR(x, 'FM0.9999999999')` 给出其余变量可用的文本。
  - 给 Oracle 以外的 SQL 的回答，以及通过 ODBC 的数据库，最多 38 位。
  - 测试：tests/oracle-refused/long-*、`a_number_of_40_digits_is_refused_where_its_digits_are_needed_4_5_4_8_8_0_5_4_13`、`a_number_of_40_digits_is_of_oracle_only_sql_2_10`。

-1 和 1 之间的数字转为字符时，小数点前没有 0：.5 和 -.5（用 Oracle Database Free 23.26.4 实测；指南没有说明）。需要 0 时，请在查询中写 `TO_CHAR(x, 'FM0.99')`。测试：tests/oracle/hosttext、`numbers_into_character_host_variables`。

数字转为字符时，指南没有说明的会被拒绝：在有区别时省去的数字是四舍五入还是截断，三位的指数，比例子的形式 `d.dEdd` 还短的宿主变量，以及终止符可能计入长度的 CHARZ 和 STRING。

## 宿主变量中的文本与 NULL

字符宿主变量得到什么，取决于它的数据类型（Table 4-6，4-12）：`EXEC SQL VAR` 指定的类型，或对 `PIC X` 由 `PICX` 决定的类型，默认为 CHARF。

| 数据类型 | NULL（有指示变量） | 较短的文本 |
| --- | --- | --- |
| PICX=CHARF 时的 `PIC X`、`VAR ... IS CHARF`、`LONG` | 保持原值（4-4） | 后面补空格 |
| PICX=VARCHAR2 时的 `PIC X`、`VAR ... IS VARCHAR2` | 空格（4-8） | 后面补空格 |
| `VAR ... IS CHAR` | 按 PICX，同 CHARF 或 VARCHAR2（4-4） | 后面补空格 |
| `VAR ... IS STRING`、`CHARZ` | 保持原值 | 紧接其后为 X'00'，该项的其余部分不变（用 Oracle Database Free 23.26.4 实测） |

- 对查询、块和 CALL 都是如此。块只读取的宿主变量，或传给 IN 参数的宿主变量，不会返回 NULL：以 NULL 发送（指示变量为 -1）的宿主变量保持原文本（tests/oracle/hostnull-in）。PL/SQL 当作 NULL 的空文本也一样：没有指示变量时 SQLCODE 为 0，为 0 的指示变量保持 0。使用数据库、PL/SQL 解释器和 Java 时都如此，预编译的 `CALL` 也是（tests/oracle/precall）。宿主表中以 NULL 发送的元素，在块只读取该表，或只把该表或其元素传给 IN 参数时，也保持原文本；只要块中有一处写入该表，其中所有以 NULL 发送的元素都变为空格（tests/oracle/hostnull-in-tab）。
- FETCH 得到 NULL 之后，请判断指示变量，而不是文本：使用 CHARF 时该项仍是上一行的文本。
- 读取 STRING 或 CHARZ 项的程序应查找第一个 X'00'，例如 `INSPECT H TALLYING N FOR CHARACTERS BEFORE LOW-VALUE`；其后的内容没有意义。
- 从 12.1 版起，带 `JUSTIFIED` 的数据项可以作宿主变量（12.1 发行说明，bug 9266470）。文本靠左存放，后面补空格：没有手册说明这种数据项里文本的位置，这是从 4-4 和 4-24 推断的。8.0.5 至 11.2 版的 Pro\*COBOL 以 PCB-00214 拒绝它，Cobaltite 用 `--sql oracle:8.0.5` 至 `oracle:11.2` 时也拒绝：[处理办法](#justified-host-variables)。用那里的办法，也可以让数据项的文本靠右；再描述一次的组和 `VARCHAR` 中，文本与 12.1 一样靠左。
- 只有空格的 `PIC N` 发送一个空格（4-30），而不是 NULL。
- 在 SQLDA 的缓冲区中，数据类型 VARCHAR2（1）遇到 NULL 时也得到空格（4-8，11-12）。
- 测试：tests/oracle/hostnull-picx、hostnull-var、hostnull-in、hostnull-in-tab、hoststring、hostjust 和 hostpicn-blank，`texts_in_and_out_of_a_host_variable_4_4_4_7_4_8_4_24_4_30`，`oracle_method_4_cut_text_warns_8_8_8_9_4_20`。

<a id="justified-host-variables"></a>

### 带 JUSTIFIED 的宿主变量

**使用 `--sql oracle:8.0.5` 至 `oracle:11.2`，或在项目里把 `pro-cobol` 设为这些版本时，如果 SQL 用到带 `JUSTIFIED` 的数据项，程序在运行前停止。** 以前可以运行。不写版本、版本为 1.8，或版本为 12.1 及以后时，没有变化。如果程序实际用 12.1 或更新的版本预编译，请写明该版本：`--sql oracle:12.1`。SQL 使用整个组时，组里的数据项同样算在内，除非该组是一个值（`PIC X(n) VARYING`，或带 `EXEC SQL VAR` 类型的组），该数据项自己的条目没有 `JUSTIFIED`（类型的项或组，或带 `SAME AS` 的项），或该数据项重定义其他数据项。

```cobol
       01 A PIC X(5) JUSTIFIED RIGHT.
...
           EXEC SQL SELECT ENAME INTO :A FROM EMP END-EXEC.
```

```
A cannot be a host variable of Pro*COBOL 11.2 in SELECT, as it is described with JUSTIFIED (PCB-00214, Database Error Messages 11.2; allowed from 12.1 on): use an item of its own without the clause in the SQL statement; MOVE A to it before a statement which reads it, and after one which fills it MOVE its text to A, if there is a row and no NULL (docs/using/input/sqlca.md#justified-host-variables)
```

指示变量保持原样：新数据项用程序原有的指示变量；原来没有的，不要添加。

**SQL 读取该数据项**（`VALUES`、`WHERE`、`IN`、`USING`、`PREPARE FROM`、`CONNECT`，以及只读取它的块或 `CALL`）：先把它移到不带该子句的数据项；用于游标时，在 `OPEN` 之前移动。语句得到的字符与以前相同。

```cobol
       01 A-SQL PIC X(5).
...
           MOVE A TO A-SQL.
           EXEC SQL INSERT INTO EMP VALUES (:A-SQL) END-EXEC.
```

**SQL 写入该数据项**（`SELECT` 和 `FETCH` 的 `INTO`）：连同长度一起取回文本，再移回去。

```cobol
       01 A     PIC X(5) JUSTIFIED RIGHT.
       01 A-SQL PIC X(5) VARYING.
       01 A-IND PIC S9(4) COMP.
...
           EXEC SQL SELECT ENAME INTO :A-SQL:A-IND FROM EMP
           END-EXEC.
           IF SQLCODE = 0
               MOVE SPACES TO A
               IF A-IND NOT < 0 AND A-SQL-LEN > 0
                   MOVE A-SQL-ARR (1:A-SQL-LEN) TO A
               END-IF
           END-IF.
```

- 文本为 "AB" 时，`A` 为 `   AB`；空文本和 NULL 时为空格；没有行或出错时保持原值。
- 没有指示变量时，去掉 `A-IND NOT < 0 AND`。这时 NULL 与以前一样得到 SQLCODE -1405，`A` 保持原值。
- 有指示变量时，以前 `A` 遇到 NULL 会保留原文本（`PICX=CHARF`，即默认值）。如果程序需要这样，请把第一行写成 `IF SQLCODE = 0 AND A-IND NOT < 0`。
- `CHAR` 列的值带有后面的空格，所以文本仍然靠左：请查询 `RTRIM(ENAME)`。
- 这些判断一个也不能省：省掉后，遇到 NULL、空文本或没有行时，`MOVE` 会使程序停止，或者移动上一行的文本。
- 用普通的 `PIC X(5)` 再 `MOVE A-SQL TO A` 没有用：空格也会一起移动，文本仍然靠左。

**PL/SQL 块或 `CALL` 写入该数据项**，或它是 `IN OUT` 参数时：开始之前就要设好长度（11.2，6-1）。在它前面加上下面几行，后面用同样的 `IF`。只读取该数据项的块不要这样做：`VARCHAR` 与 `CHAR` 列比较时不补空格。

```cobol
           MOVE A TO A-SQL-ARR.
           MOVE 5 TO A-SQL-LEN.
```

- **同一语句在一处读取、在另一处写入：** 各用一个数据项。
- **组：** [再描述一次](#justified-groups)，不需要移动，文本靠左。如果文本要靠右，再描述一个有自己存储的组，在 `A` 的位置放这样的数据项，并逐项移动；执行语句之前也要移动，这样得到 NULL 的数据项才能保持原值。其中的 `VARCHAR` 作为一个组移动；数字项在移动之前必须先有值。
- **`EXEC SQL VAR`、`ARRAYLEN` 和声明节**中写的 `A`，要改为新数据项。

**宿主表：** 另设一个不带该子句的表，对取到的每一行的元素做同样的处理。最后几行随 SQLCODE 1403 一起到达，所以循环前的判断是 `IF SQLCODE = 0 OR 1403`：如果写 `IF SQLCODE = 0`，这几行会在没有任何提示的情况下丢失。

```cobol
       01 T.
         05 A     PIC X(5) JUSTIFIED RIGHT OCCURS 2.
       01 T-SQL.
         05 A-SQL PIC X(5) VARYING OCCURS 2.
       01 T-IND.
         05 A-IND PIC S9(4) COMP OCCURS 2.
       01 I         PIC S9(9) COMP.
       01 BEFORE-IT PIC S9(9) COMP VALUE 0.
       01 GOT       PIC S9(9) COMP.
...
           EXEC SQL FETCH C INTO :A-SQL:A-IND END-EXEC.
           IF SQLCODE = 0 OR 1403
               COMPUTE GOT = SQLERRD (3) - BEFORE-IT
               MOVE SQLERRD (3) TO BEFORE-IT
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > GOT
                   MOVE SPACES TO A (I)
                   IF A-IND (I) NOT < 0 AND A-SQL-LEN (I) > 0
                       MOVE A-SQL-ARR (I) (1:A-SQL-LEN (I)) TO A (I)
                   END-IF
               END-PERFORM
           END-IF.
```

- `FETCH` 之后，行数是 `SQLERRD(3)` 减去同一游标上次 `FETCH` 之后的值，因为它累计该游标到目前为止的所有行（7-6）。每次 `OPEN` 之后把 0 移到 `BEFORE-IT`。
- `SELECT` 之后，行数就是 `SQLERRD(3)`。
- SQL 读取的表不带 `VARYING`，在语句之前用 `MOVE A (I) TO A-SQL (I)` 逐个移动元素。

<a id="justified-groups"></a>

**SQL 写的是组，或由两个 49 层数据项组成的 `VARCHAR`**（`VARCHAR=YES`）时：把它的存储再描述一次，内容相同但不带该子句，并在 SQL 中使用这个组。对于没有 `OCCURS` 的组，紧跟在它后面写 `REDEFINES` 即可：

```cobol
       01 G.
         05 NUM         PIC X(3).
         05 A.
           49 A-LEN     PIC S9(4) COMP.
           49 A-TXT     PIC X(5) JUSTIFIED RIGHT.
       01 G-SQL REDEFINES G.
         05 NUM-SQL     PIC X(3).
         05 A-SQL.
           49 A-SQL-LEN PIC S9(4) COMP.
           49 A-SQL-TXT PIC X(5).
...
           EXEC SQL SELECT ENO, ENAME INTO :G-SQL FROM EMP
           END-EXEC.
```

- 两者是同一块存储，所以不需要移动。`G` 得到的内容与 12.1 相同：文本靠左，`VARCHAR` 的长度在 `A-LEN` 中；没有行或出错时，以及在默认的 `PICX=CHARF` 下遇到 NULL 时，保持原值。
- 要再描述的是 SQL 中写的那个组：`:A` 就是 `A`，`:G` 就是 `G`。第二个组的层号相同，紧跟在第一个后面。`VALUE`、`EXTERNAL` 和 `INDEXED BY` 只写在第一个描述中；`GLOBAL` 两个都要写。如果该组本身重定义了另一个组，第二个组也重定义那个组。
- COBOL 并不允许重定义所有的描述项，所以有三种组要用别的写法：

| SQL 中写的 | 写法 | 原因 |
| --- | --- | --- |
| 表：带 `OCCURS` 的组 | 重定义它外面的组：`01 T.` 中有 `05 A OCCURS 3.` 时，写 `01 T-SQL REDEFINES T.` 和 `05 A-SQL OCCURS 3.` | 被重定义的项本身不能有 `OCCURS`（Enterprise COBOL 6.4 Language Reference，p. 225；Micro Focus HRLHLHPDF40K，在那里是扩展） |
| `FILE SECTION` 中的 01 层记录，或其中的表 | 在它后面写第二个 01 层记录，不写 `REDEFINES`：`01 A-SQL.` | 同一文件的各个记录是同一块存储，不能对它们使用 `REDEFINES`（p. 226；HRLHLHPDF40K，在那里是扩展） |
| 01 层的表，或没有名字的组中的表 | 先把表放进有名字的组，例如 `01 T.` 中的 `05 A OCCURS 3.`，再按表处理。程序的其余部分不变 | 01 层不能使用 `OCCURS`（p. 201；HRLHLHPDF40F，在那里是扩展），`FILLER` 也不能被重定义 |

- 如果用 `EXEC SQL VAR` 给 `A` 指定了类型，带该子句的 `VARCHAR` 在任何版本下都尚不支持。

## 数字和文本结果有变化的程序

在以前的版本中，无论用 `run`、编译后运行还是用 Java，这些程序都得到另一个结果。除了表中写明程序停止的情况，都没有任何提示。

| 程序的写法 | 原来的结果 | 现在的结果 | 处理办法 |
| --- | --- | --- | --- |
| 通过查询、块或 CALL 把数字取到 COMP-2 或 COMP-1 | 不大于它的二进制数，或与 Oracle 给出的数相邻的数：1.9 转移到 `PIC S9(5)V99` 得到 1.89 | Oracle 客户端给出的数：1.90 | 把该项声明为 COMP-3；对 COMP-2 用范围比较，不用 `=` |
| 从数据库取到的数字对该项过大，或把负数取到无符号的 DISPLAY 项 | 以 `does not fit into` 停止 | SQLCODE 为 -1455、-1457、-24353、-1426 或 -24355（见[数字](#数字)），WHENEVER SQLERROR 起作用；在该游标的下一次 `FETCH` 处停止（`USQ117`） | 在语句之后判断 SQLCODE，出现这种错误之后 `CLOSE` 并重新 `OPEN` 游标 |
| 从数据库查询的列多于宿主变量 | 停止 | 取得前面的列，SQLWARN0 和 SQLWARN3 为“W”，`WHENEVER SQLWARNING` 起作用 | 只写宿主变量要取的列 |
| 把 CHAR、VARCHAR2、NCHAR 或 NVARCHAR2 取到数字项 | 以 `needs a number, not a text` 停止 | 文本中的数字，或 SQLCODE 为 -3400；遇到 '1E126' 这样的文本时，以及在 -3400 之后的下一次 `FETCH`（`USQ117`）处，仍会停止，23 之前的版本遇到任何不是数字的文本也会停止 | 在语句之后判断 SQLCODE，得到 -3400 之后 `CLOSE` 并重新 `OPEN` 游标；或在查询中使用 `TO_NUMBER(x)` |
| 把 DATE、TIMESTAMP、INTERVAL、RAW、BLOB、CLOB、NCLOB 或 BFILE 取到数字项 | 以同一消息停止；值为 NULL 时指示变量为 -1 或 SQLCODE 为 -1405，没有行时 SQLCODE 为 1403 | 这些情况下 SQLCODE 都为 -932，每次 `FETCH` 都如此；23 之前的版本则停止 | 在查询中转换该列，例如 `TO_NUMBER(TO_CHAR(D, 'YYYYMMDD'))` |
| 把 ROWID、UROWID 或 LONG 取到数字项 | 有值时以同一消息停止；为 NULL 或没有行时继续运行 | 在该语句处停止 | 取到 `PIC X` 项 |
| 编译后运行，在 UNSAFE_NULL=YES 时不带指示变量得到 NULL，或由块得到 ORA-01405 | 在该语句处停止 | 继续运行，在查看该项或块的其他宿主变量处停止 | 使用指示变量，或在查询中使用 `NVL` |
| 用 `run` 时，第一个程序以 `GOBACK RETURNING` 或 `GIVING` 结束，而该项在 UNSAFE_NULL=YES 时取到了没有指示变量的 NULL | 退出状态是该项之前的值 | 运行在那里结束并给出消息，状态为 3 | 使用指示变量，或在查询中使用 `NVL`，或给该项赋值 |
| 用带 RETURNING 的 CALL 把 RETURN-CODE 传给把这样的 NULL 取入其中的程序，然后不带数据项结束或返回 | 用 `run` 时，在第一个程序和有系统区（Micro Focus）的方言中被调用的程序中，返回 RETURN-CODE 之前的值；没有系统区的方言中被调用的程序已经在那里以该消息停止。编译后：第一个程序已经在那里以该消息停止；被调用的程序返回旧值，没有任何提示 | 运行在那里结束并给出消息，状态为 3；Java 更早停止，在被调用的程序返回时 | 在 CALL 之后给 RETURN-CODE 赋值 |
| 已编译，并把这样的项或内容未知的 SQLERRD 用作屏幕的 LINE、COLUMN、SIZE、颜色或 TIME-OUT | 使用了旧值 | 在那里结束 | 同上 |
| 用 `run` 时或编译后，把 RETURN-CODE 按引用传给一个把这样的 NULL 取入其中的程序，然后查看 RETURN-CODE 或结束 | 运行停止 | RETURN-CODE 是被调用程序的返回码，因为它在 CALL 之后返回 | 无 |
| 发送 COMP-1 | 能还原它的最短数字 .1 | 它的二进制值 .100000001490116，与 Oracle 相同：`WHERE V = :C1` 找不到 NUMBER 为 .1 的行 | 使用 COMP-3 或 COMP-2，或与 `ROUND(:C1, 6)` 比较 |
| 发送超过 15 位的 COMP-2 | 全部位数 | 15 位，与 Oracle 相同 | 需要更多位数时使用 COMP-3 |
| 把小于 1.18E-38 的数字（例如 1E-38）取到 COMP-1 | 位数较少的数字或 0 | SQLCODE 为 -1426 | 把该项声明为 COMP-2 |
| 带指示变量，把 NULL 取到 VARCHAR2：PICX=VARCHAR2 时的 `PIC X`、`VAR ... IS VARCHAR2` 或 SQLDA 的类型 1；来自查询、块或 CALL，也包括作为 NULL 传给 IN OUT 形参的宿主表元素 | 该项保持原来的文本 | 空格 | 使用文本之前先判断指示变量 |
| 把文本取到 `VAR ... IS STRING` 或 CHARZ | 文本后面是空格，该项末尾是 X'00' | 紧接文本之后是 X'00'，该项的其余部分不变 | 查找第一个 X'00' |
| 把文本取到 `JUSTIFIED` 项 | 文本在右侧 | 文本在左侧 | [连同长度取回文本](#justified-host-variables) |
| 在 PICX=VARCHAR2 时发送 `VAR ... IS CHAR` | 带末尾的空格 | 不带末尾的空格 | 需要保留空格时声明为 `VAR ... IS CHARF` |
| 发送只有空格的 `PIC N` | 空文本，即 NULL | 一个空格 | 用指示变量 -1 发送 NULL |
| 使用 `FETCH LAST`，而数据库有错误，例如 FOR UPDATE 游标在 `COMMIT` 之后 | 没有行时的 SQLCODE | 数据库的错误，例如 -1002 | 同时判断 `SQLCODE < 0` |
| 使用 PL/SQL 解释器，把指示变量为 -1 的 NULL VARCHAR2 传给块或 `CALL` 的 IN 参数 | 空格 | 数据项保持原文本 | 不用改；判断指示变量 |
| 使用解释器，把没有指示变量的空文本传给 IN 参数：PICX=VARCHAR2 时的空格，或没有字符的 VARYING、`VAR ... IS STRING`、CHARZ、VARCHAR 或 LONG VARCHAR | 块执行之后 SQLCODE -1405 | 0，与数据库相同 | 不用改；在那里判断 -1405 不会成立 |
| 同上，但指示变量为 0 | 指示变量变成 -1 | 保持 0，与数据库相同 | 判断数据项，而不是指示变量 |
| 使用解释器，把长度字段小于其数据部分的 `VARRAW` 传给 IN 参数 | 使用其余数据时停止，`USQ078`；编译后的程序在该语句停止 | 数据保持不变 | 不用改 |
| 使用解释器，预编译块的一个 IN 参数和一个 OUT 参数在 `USING` 中用同一个数据项 | 块执行之后停止，`USQ125` | OUT 参数的值，与数据库相同 | 不用改 |
| 在同时含有宿主表的块中，把长度字段小于其数据的 `VAR ... IS VARRAW` 传给过程的 IN 形参 | 在块之后以 `USQ078` 停止；在 Java 中长度为 0 时是另一条消息 | 继续运行，该项保持原来的数据（[块中的 RAW](sql.md#procobol-的-exec-sql-var-与-arraylen)） | 无需处理 |
| 用 `--dialect ibm` 运行，并且只有 SQL 语句把数值放入 COMP-1 和 COMP-2 项 | 错误输出中有消息 "What the program does may depend on rules which are only assumed: run.moved-floats" | 没有这条消息，因为这些数值就是 Oracle 客户端的数值；如果 `MOVE` 或 `VALUE` 把 0 以外的数值放入这样的项，消息仍然出现 | 无需处理；若有脚本期待这条消息，请修改脚本 |

使用这些数据项

```cobol
       01 RATE COMP-2.
       01 AMOUNT PIC S9(5)V99 COMP-3.
       01 SHOWN PIC -(5)9.99.
```

并且列的值为 1.9 时，这个程序

```cobol
           EXEC SQL SELECT RATE INTO :RATE FROM CBL_PAY
             END-EXEC.
           MOVE RATE TO AMOUNT.
           MOVE AMOUNT TO SHOWN.
           DISPLAY SHOWN.
```

显示

```text
     1.90
```

原来显示 1.89。用下面的命令运行：

```sh
cobaltite run --dialect mf --sql oracle --preprocess --input input.toml PROG.cbl
```

测试：`the_example_of_a_number_in_comp_2_4_5`、`a_number_into_floating_point_is_that_of_the_client_4_5`、`a_number_of_40_digits_into_floating_point_4_5`、`the_sign_of_a_number_cut_to_0_and_the_limits_of_comp_1_4_5`、`blocks_which_give_back_null`、`texts_in_and_out_of_a_host_variable_4_4_4_7_4_8_4_24_4_30`、`a_cursor_for_update_is_answered_by_the_database_3_16`、`a_raw_in_a_block_or_call_t0526`（VARRAW）、`samples_of_the_guide`（sample9，没有该消息）、`moved_floats_are_told_where_a_program_has_them`，tests/oracle/hostfloat-sent、hostnull-picx、hostnull-in-tab、hoststring、hostjust 和 hostpicn-blank。

## 字符集

Pro*COBOL 按 NLS_LANG 的字符集接收宿主变量的文本，`PIC N` 的文本则按 NLS_NCHAR 的字符集，未设置 NLS_NCHAR 时按 NLS_LANG 的（12.2，4.9.7，4-33 和 4-34）。

- 描述文件在 `environment` 中给出它们，如 `environment = { NLS_LANG = "JAPANESE_JAPAN.JA16SJIS" }`；`NLS_LANG = false` 表示未设置，这时它是 AMERICAN_AMERICA.US7ASCII（Database Globalization Support Guide 19 和 23，“Choosing a Locale with the NLS_LANG Environment Variable”）。
- 宿主变量的字节按该字符集读写，与源程序的编码无关；只有 ASCII 的文本两者都不需要。
- 支持的字符集为 US7ASCII、AL32UTF8、UTF8（拒绝 U+FFFF 以上的字符）、JA16SJIS、JA16SJISTILDE、JA16EUC、JA16EUCTILDE，以及用于 NLS_NCHAR 的 AL16UTF16。NLS_LANG 必须写明字符集，因为不使用各语言的默认字符集。
- 这里 `PIC N` 存放 UTF-16，所以其字符集必须是 AL16UTF16，其他的会被拒绝。

`PIC N` 宿主变量作为 NVARCHAR2（国家字符文本）发送给数据库，由数据库转换为其国家字符集。CHARSET_PICN=NCHAR_CHARSET 是默认值，也是唯一接受的值，它把“the PIC N bind or define buffer”按服务器端的国家字符集转换（Developer's Guide 26，14.8.5；12.2，4.9.6.2，4-34）。

- 因此它的每个字符都能到达数据库，包括 NLS_LANG 字符集没有的字符，如 JA16SJIS 下的 é 或 U+1F600。PL/SQL 块返回给它的值也完整返回。
- PL/SQL 解释器（绑定变量在那里是 NVARCHAR2，块中的 SQL 里也是，例如 `INSERT ... VALUES (:K)`）、编译后的程序和 Java（`setNString`）都相同。
- COBALTITE_DATABASE_LOG 的日志把它的值写成其 AL16UTF16 的字节 `["bytes","00E9"]`，类型为 `National`。
- 拒绝：PL/SQL 块中的 `PIC N` 宿主表，因为还不绑定国家字符文本的 PL/SQL 表；`PIC N` 数据项作为描述符中项目的 DATA，无论其 TYPE 是什么，因为 Table 11-2（10.2，11-12）没有给 `PIC N` 任何 Oracle 类型：字符类型用于 `PIC X(n)`，NUMBER（2）用于存放其字节的 `PIC X(n)`。
- 只有绑定变量接受 `PIC N` 数据项，因此它的字符不会被当作 NLS_LANG 字符集的字符使用：预编译器拒绝把 `PIC N` 用于 LOB FILE SET 的 DIRECTORY 和 FILENAME（13-7、13-15）、SET DESCRIPTOR 的 CHARACTER_SET_NAME（10-12、10-13）以及 VAR，因而也拒绝 VAR ... IS BOOLEAN（4-34）。
- 测试：`national_texts_are_al16utf16_4_32` 和 `texts_are_bytes_of_the_connection_guid_372a5104`（sql/database.rs）、`texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104` 和 `pic_n_is_refused_where_no_bind_takes_it_14_8_5`（cobaltite-interp tests/sql/cases.rs），以及使用 Oracle Database Free 的 `pic_n_goes_as_nvarchar2_14_8_5`（sql/oracle.rs，以 JA16SJIS 连接）、tests/oracle/picn-nvarchar2.cbl（run、编译、PL/SQL 解释器与数据库并用、Java）和 tests/oracle-refused/picn-table-block.cbl、picn-descriptor-number.cbl。

数据库放入 `PIC N` 宿主变量的值也以国家字符集传来，因为 CHARSET_PICN=NCHAR_CHARSET 按它定义 PIC N 缓冲区（26，14.8.5；12.2，4-34 的 4.9.6.2）。所以 VARCHAR2 中的 é 或 U+1F600 完整地传来，而 NLS_LANG 的字符集会换成别的字符（JA16SJIS 把 é 变成 `e`，把 U+1F600 变成 X'8148'）。

- SELECT INTO 和 FETCH：放入 `PIC N` 的每一列都定义为 NVARCHAR2，由数据库转换为国家字符集；数据库变成字符的 DATE、RAW 或 BINARY_FLOAT 也一样。对游标，OPEN 定义程序中任何 FETCH 放入 `PIC N` 的列。
- 这个 NVARCHAR2 的大小以字符计，与列的字节数相同（Java：文本绑定的大小），所以 VARCHAR2(2 CHAR) 中的 é 和 U+1F600（三个 UTF-16 代码）不会被截断。
- PL/SQL 块或存储过程打开的游标变量“as you would from a static cursor”地取出（10.2，6-25）。它的列由块定义，所以它的第一个 FETCH 在取出任何行之前重新定义它放入 `PIC N` 的列；再次打开后重新开始。
  - Rust：打过补丁的 `oracle` crate 的 `ResultSet::define`（vendor/oracle/README.cobaltite.md）。
  - Java：驱动以数据库转换好的 Unicode 字符给出 CHAR 数据，由 `getNString` 读取。驱动不会再次定义游标变量的列（“ORA-17028: Cannot do new defines until the current ResultSet is closed”，用 ojdbc11 23.26.4 实测），因此 DATE、BINARY_FLOAT 或 BINARY_DOUBLE 被原样送回数据库，由数据库用 CAST 转换为 NVARCHAR2；RAW 由 Java 写成十六进制数字（`CobolDatabase.convertedCell`，[java.md](../../translation/java.md)）。
  - COBALTITE_DATABASE_LOG 的日志写 `nationals`，带游标和这些列的列表。
- RETURNING ... INTO `PIC N`：NVARCHAR2 的绑定变量。Java 注册为国家字符 form of use（`setFormOfUse`）的 VARCHAR，并用 `getNString` 读取，因为 JDBC 驱动在这里拒绝 NVARCHAR（ORA-17068，用 ojdbc11 23.26.4 实测）；所以在 JA16SJIS 数据库上 NVARCHAR2 列的 é 也保持不变，与 `run` 相同。
- PL/SQL 解释器与数据库并用、编译后的程序和 Java（使用国家字符 form of use 的 `defineColumnType`、`getNString`）都相同。不是数据库字符的字节按 Oracle 的转换传来：AL32UTF8 的 X'FF' 成为 U+FFFD（在 Oracle Database Free 23.26.4 上实测）。COBALTITE_DATABASE_LOG 的日志在有这样的列时给 `open` 加上这些列的列表，`returning` 的这种列写作 `National`。
- 在取出任何数据之前拒绝：
  - LONG、LONG RAW 或 CLOB 放入 `PIC N`，它们不按国家字符定义，会以 NLS_LANG 的字符集传来（TO_NCHAR 使其成为国家字符），Rust 和 Java 的消息相同；
  - 同一游标的另一个 FETCH 放入 `PIC N` 的列，FETCH 放入 `PIC X`，因为 OPEN 以国家字符而不是 NLS_LANG 的字节取得它；
  - 另一个 FETCH 放入 `PIC N` 的游标，FETCH 到 ANSI 描述符或 SQLDA，理由相同；
  - 游标变量的后续 FETCH 把其第一个 FETCH 放入 `PIC N` 的列放入 `PIC X`，与游标相同；
  - NLS_LANG 的字符集缺少数据库的字符（既不是 Unicode，也不是数据库的字符集）时，游标变量的后续 FETCH 把其第一个 FETCH 没有放入 `PIC N` 的列放入 `PIC N`，因为该列没有按国家字符定义，以 NLS_LANG 的字符集传来。
- 到来时拒绝：NLS_LANG 的字符集缺少数据库的字符时，GET DESCRIPTOR 把 ANSI 描述符的 CHAR 数据放入 `PIC N`。描述符按其 TYPE 以该字符集取得它（10.2，10-4），所以 Oracle 已经替换了那些字符。Java 也相同，它标记驱动以 NLS_LANG 字符集给出的 CHAR 数据文本。
- 不属于此情况：方法 4 把 SELDVTYP 指定的外部数据类型的字节写入 SELDV 的项目（11-12，表 11-2），该表中没有国家字符的代码，所以那里没有任何值作为 `PIC N` 宿主变量接收。
- 测试：`pic_n_is_fetched_in_the_national_character_set_14_8_5`（sql/oracle.rs，以 JA16SJIS 连接）、tests/oracle/picn-receive.cbl（SELECT INTO、FETCH 和 RETURNING；run、编译、PL/SQL 解释器与数据库并用、Java），tests/oracle-refused/picn-clob.cbl、picn-longraw.cbl、picn-fetch-mixed.cbl、picn-descriptor-mixed.cbl、picn-descriptor-char.cbl、picn-variable.cbl、picn-variable-mixed.cbl 和 picn-variable-clob.cbl（Java 也是），tests/oracle/picn-curvar.cbl（块和存储过程的游标变量、两次 FETCH、再次打开；run、编译和 Java）以及 picn-curvar-date.cbl、picn-curvar-raw.cbl、picn-curvar-bfloat.cbl 和 picn-curvar-bdouble.cbl（NLS 格式的 DATE、十六进制数字的 RAW、1.5E+000 的 BINARY_FLOAT 和 BINARY_DOUBLE；Java 中相同）、picn-binary.cbl（游标和 SELECT INTO 的 BINARY_FLOAT 和 BINARY_DOUBLE，以及 NULL），以及在 JA16SJIS 数据库上的 tests/oracle-sjis/picn-8790.cbl（VARCHAR2 中的 X'8790' 放入 `PIC N` 是 U+2252，用 NLS_LANG 的字节则无法与 X'81E0' 区分）、picn-variable-8790.cbl（经由游标变量的同一情况）和 picn-returning.cbl（RETURNING 带 é 的 NVARCHAR2），run、编译和 Java。
- 为宿主变量截断的文本在客户端字符集的字符之前截断，指示变量得到以该字符集字节计的长度，与真实 Oracle 相同（tests/oracle/nls.cbl）。
- SQLERRMC 存放错误消息的开头，SQLERRML 存放其长度，都以该字符集的字节计，并在字符之前截断；`CALL "SQLGLM"` 的 MSG-TEXT 和 MSG-LENGTH 也是如此（19，8.3.4.4，8-11；10.2，8-9、8-10）。消息不全是 ASCII 时，描述文件需要给出 NLS_LANG（测试 `sqlerrmc_and_sqlglm_in_bytes_of_nls_lang`）。
- 对其他预编译器，编码不是 UTF-8 时不是 ASCII 的文本会被拒绝。

Globalization Support Guide 没有给出日文字符集的对应表，只说 JA16SJISTILDE 和 JA16EUCTILDE 与 JA16SJIS 和 JA16EUC 的区别在于波浪线和波浪号（19 和 23，Table A-4，GUID-9529D1B5）；19 版指南说 Oracle "does not document individual code page layouts"（GUID-344E34CA）。因此采用 Oracle AI Database 26ai Free 23.26.4.0.0 的对应，对每个码位和 BMP 的每个字符都取得了（用 UTL_I18N，部分也用设置了 NLS_LANG 的 SQL*Plus）：

- JA16SJISTILDE 是 Windows 的 Shift_JIS，含 NEC 和 IBM 扩展字符以及用户自定义字符（X'F040' 到 X'F9FC'，即 U+E000 到 U+E757），JA16SJIS 与之相同，只是 X'8160' 为 U+301C 而非 U+FF5E。
- JA16EUC 含 JIS X 0208、半角片假名和 JIS X 0212，X'A1C1' 为 U+301C（JA16EUCTILDE 中为 U+FF5E），X'A1C2' 为 U+2016，X'A1DD' 为 U+2212，不含 NEC 和 IBM 的行。
- 字符转换为它的码位，另有一些如 Oracle 那样转换为相近字符的码位（U+FF5E 和 U+301C 都到 X'8160'，U+2016 到 X'8161'，U+00A5 到 X'5C'，U+00C0 到 X'41'），其他字符转换为替代字符 X'8148' 或 X'A1A9'；不是字符的字节为 U+FFFD。
- 以下会被拒绝：Shift_JIS 的 X'EAA5' 到 X'EAFC'，对其中一些 Oracle Free 给出的字符并不是对应关系，以及它转换成这些字节的字符（如 U+00EA）；还有 JA16EUC 中不构成一个编码的字节，这些未经实测，因为 Oracle 不公开其字符集的编码布局（GUID-344E34CA）。
- 缺少第二个字节的 JA16SJIS 首字节按 Oracle 的转换来处理：在 NLS_LANG 为 JA16SJIS、数据库为 AL32UTF8 时经 OCI 对全部 55 个首字节实测，服务器为 JDBC 转换成 UTF-8 时也一样（GUID-B53EF51C）。PL/SQL 解释器和描述文件的应答得到的就是这样的文本，Java 按字符发送的也是这样（`CobolSql.sjisLeadWithoutTrail`），它在其他字符集的数据库上也拒绝单独的首字节，而 Oracle 会把它变成 NULL（tests/oracle `sjiscut`）；数据库与 NLS_LANG 字符集相同时字节保持原样，因此在那里使用 PL/SQL 解释器时这种文本会被拒绝（GUID-372A5104）。
  - 后面跟着不能跟随它的字节（X'00' 到 X'3F'、X'7F'、X'FD' 到 X'FF'）时，两个字节合成一个 U+FFFD：X'822041' 为 U+FFFD A。
  - 在文本末尾时被丢弃：X'4182' 为 A。
  - 在 PICX=VARCHAR2 的 `PIC X`（以及 `EXEC SQL VAR` 的 VARCHAR2 和 STRING）末尾空格之前的首字节，去掉空格后就在末尾，因此被丢弃：Cobaltite 先从字节中去掉空格再读出字符，与 Pro\*COBOL 在发送前去掉空格一致（PICX=VARCHAR2，10.2，4-23，14-25）。`PIC X(4)` 的 X'82A08220' 为あ；`PIC X(2)` 的 X'8220' 成为单独的 X'82'。
  - 在发送的空格之前，即 PICX=CHARF（默认）的 `PIC X`、`EXEC SQL VAR` 的 CHARF 以及 VARCHAR 长度以内的空格之前（4-23），首字节与第一个空格一起成为一个 U+FFFD，与其他不能跟在它后面的字节相同：在 AL32UTF8 的数据库中，Oracle 把 `PIC X(2)` 的 X'8220' 存为 X'EFBFBD'，把 `PIC X(4)` 的 X'41822020' 存为 X'41EFBFBD20'（tests/oracle `sjiscut`）。NLS_LANG 字符集的数据库保留这些字节，Cobaltite 把它们原样发送给这样的数据库。PL/SQL 解释器在任何数据库下都会拒绝这样的文本，因为它拒绝 JA16SJIS 的所有 U+FFFD；在 NLS_LANG 字符集的数据库旁边，语句在此之前就会被拒绝，因为 U+FFFD 会被存为 X'8148'（`as_they_are`，GUID-372A5104）。Cobaltite 按发送的字节读取它们（sql/nls.rs 的 `decode_sent`，CobolSql.java 的 `decodeSent`）。
  - 拒绝：单独一个首字节，Oracle 把它变成 NULL，而 NLS_LANG 字符集的数据库会保留它；以及不知道空格是否发送的文本末尾空格之前的首字节，例如宿主变量中由 SQLLIB 自己保存的描述符名（10.2，10-12）。宿主变量中的动态 SQL 语句文本对任何缺少第二字节的首字节都会拒绝（无论后面有无空格），因为它的编码随文本一起发送，所以 SQLLIB 是否去掉其空格（12.2，9-5 只说要用空格填充）在那里不影响结果。
  - 使用 PL/SQL 解释器时，不能后接字节之前的首字节也被拒绝：X'822041' 是 U+FFFD A，Oracle 在 AL32UTF8 的数据库中存为 X'EFBFBD41'（tests/oracle `sjiscut`），而 NLS_LANG 字符集的数据库保留 X'822041'，持有字符的解释器不知道这些字节。测试：tests/oracle-refused 的 `sjiscut-fffd-interpreter` 和 `sjiscut-fffd-block-interpreter`。
  - 测试：`a_first_byte_without_its_second_t0335`（sql/nls.rs），`blanks_go_before_the_characters_are_read_14_25`（解释器和 Java），tests/oracle 的 `sjisend` 和 `sjispad`（也用 PL/SQL 解释器）、`sjislead` 和 `sjiscut`（PICX=CHARF 时 `PIC X(2)` 的 X'8220' 和 `PIC X(4)` 的 X'41822020' 含 U+FFFD），`a_first_byte_before_blanks_not_known_to_go_10_12`（解释器和 Java）、`a_first_byte_before_sent_blanks_for_the_interpreter_4_23`（cobaltite-interp）、`a_first_byte_before_sent_blanks_with_the_interpreter_t0453`（tests/oracle_sjis.rs）（[证据](../../evidence/sql.md#ja16sjis-first-byte)）。
- 数据库与 NLS_LANG 都是 JA16SJIS 时，Shift-JIS 各表不一致的编码（X'8160'、X'815F'、X'817C'、X'8191'、X'8192'、X'81CA'）、用户自定义字符 X'F040' 和 X'F9FC'，以及不是字符的字节，无论用 SQL 还是从宿主变量写入，取回时在 `run` 和编译后的程序中都保持原来的字节，与数据库保存的一致（GUID-372A5104）。Java 从查询的 CHAR 和 VARCHAR2 列按原样取得这些字节，由服务器给出（UTL_RAW.CAST_TO_RAW，GUID-E837A246），并在 SQL 语句中把宿主变量的字节作为 RAW 放进 UTL_RAW.CAST_TO_VARCHAR2 发送；经由 RETURNING、块和 LONG 列仍取得字符，在那里文本末尾的首字节尚看不到，服务器为 JDBC 驱动转换成 UTF-8 时会丢掉它（GUID-B53EF51C）。测试：tests/oracle-sjis 的 `round-*`、`invalid-*` 和 `raw-*`，`jdbc_gets_what_the_server_converts_guid_b53ef51c`（[证据](../../evidence/sql.md#ja16sjis-round-trip)）。

## 会话的语言和地区

有数据库时，每个会话在 CONNECT 之后取描述文件中 NLS_LANG 的语言和地区，没有 NLS_LANG 时取实例的，Rust 和 Java 相同。OCI 读取的进程环境和 JDBC 驱动采用的 JVM locale 都不起作用。CONNECT 之后由一个块设置它们（`ALTER SESSION SET NLS_LANGUAGE = ... NLS_TERRITORY = ...`），并查询数据库的字符集。

- 它们决定数据库消息的语言、星期和月份的名称，以及日期和数字的默认格式（Database Globalization Support Guide 19，“Choosing a Locale with the NLS_LANG Environment Variable”，GUID-86A29834；“Overriding Default Values for NLS_LANGUAGE and NLS_TERRITORY During a Session”，GUID-7ADAF88C）。
- NLS_TERRITORY 也决定 NLS_DATE_FORMAT、NLS_NUMERIC_CHARACTERS 和 NLS_CURRENCY，所以 SQL 中日期的文本以及文本和数字之间的转换按描述文件的地区进行。数字的宿主变量按 NUMBER 发送，不受地区影响。
- 没有语言（`_JAPAN.JA16SJIS`）时如手册所述为 AMERICAN；只有字符集（`.JA16SJIS`）时为 AMERICAN_AMERICA（Oracle 的 NLS_LANG FAQ 第 5 项；SQL*Plus User's Guide 19，11.2）。
- NLS_LANG 未设置（`false`）或不在描述文件中：取实例的值，即 NLS_INSTANCE_PARAMETERS 的 NLS_LANGUAGE 和 NLS_TERRITORY。客户端只在“the client is OCI-based and the NLS_LANG client setting (environment variable) is defined”时覆盖它们（Database Reference 19，NLS_LANGUAGE GUID-0DD64F19，NLS_TERRITORY GUID-161ABCAF；“Overriding Language and Territory Specifications”，GUID-1344B558）。JDBC 驱动则会采用 JVM 的 locale（Installation Guide 19，GUID-78A71337）。
- 没有地区（`JAPANESE.JA16SJIS`、`JAPANESE_.JA16SJIS`）时拒绝：手册说它“is derived from the language value”，但没有手册说是哪个地区（[evidence.md](../../evidence/sql.md#procobol会话的语言和地区t02492026-12-23)）。
- 手册 Table A-1 和 A-3 中的名称只含字母和空格；含引号或句点的名称被拒绝。
- 测试：`session_language_and_territory_from_nls_lang_guid_86a29834`（crates/cobaltite-description），以及用 Oracle Database Free 的 apps/cobaltite-cli/tests/oracle/nlssession.cbl。

## 与数据库相同的字符集

Cobaltite 像 OCI 为 Pro\*COBOL 所做的那样，以 NLS_LANG 的字符集连接 Oracle Database，宿主变量的字节原样发送、原样接收。该字符集与数据库的相同时，Oracle 不做任何转换：字节原样存储，取回的也是数据库中的字节（Database Globalization Support Guide 19，“Should the NLS_LANG Setting Match the Database Character Set?”，GUID-372A5104）。字符集不同时由数据库转换。

- 以该字符集传送的有：语句文本；CHAR、VARCHAR2、LONG 和 CLOB 数据的值（绑定变量、绑定到 PL/SQL 表的宿主表元素、行、块和 RETURNING 返回的值、LOB READ 和 WRITE 的分段）；DESCRIBE 的列名（也以该字符集写入 Method 4 的 SQLDA，11-9）；错误消息（ODPI-C `dpiCommonCreateParams.encoding`；[vendor/oracle/README.cobaltite.md](../../../../vendor/oracle/README.cobaltite.md)）。NCHAR、NVARCHAR2 和 NCLOB 数据，以及作为 NVARCHAR2 发送的 `PIC N` 宿主变量（见[字符集](#字符集)），仍为 UTF-8。
- 从其字符转换回来后字节不同的码位，也原样到达数据库：NEC 第 13 区的 X'8790'（U+2252，X'81E0' 也是它）、X'ED40'（U+7E8A，X'FA5C' 也是它），以及不是字符的字节。宿主变量的值和 LOB WRITE 的片段以数据项的字节发送；LOB WRITE 发送 AMOUNT 个字符的字节（10.2，13-17）。测试：`lob_write_from_a_varchar_in_the_bytes_of_nls_lang_4_33`（cobaltite-interp tests/sql/cases.rs）、`the_bytes_of_the_first_characters_13_17`（sql/nls.rs），以及使用 Oracle Database Free 的 tests/oracle/lobvarchar.cbl（AL32UTF8：VARCHAR 的 AMOUNT 1 存入 あ 的三个字节，LENGTH 为 1，用 DUMP 显示）。
- 这些字节的字符（写入 CLOB 的 LOB WRITE 的 AMOUNT 按字符计数，10.2，13-17）是该字符集读出的字符（`run`；Java 运行时也这样读）：JA16SJIS 的 X'4182' 是一个字符 A，因为 Oracle 丢弃文本末尾的首字节（在 Oracle Database Free 上实测，`tests/oracle_sjis.rs`）。所以 AMOUNT 1 写入 A，AMOUNT 2 超过缓冲区所有的字符而被拒绝。只有该字符集拒绝这些字节时，每个码位才算一个 U+FFFD，Java 对 CLOB 拒绝这种情况（`samecharset-lobwrite.cbl`）。使用 Oracle Database Free 的测试：tests/oracle-sjis/lobwrite-4182.cbl（`run` 和编译；Java 在那里拒绝该 WRITE，因为 JDBC 驱动只按字符接收 CLOB，X'4182' 无法原样发送）。
  - X'822041' 是两个字符 U+FFFD A，所以 AMOUNT 2 发送全部三个字节：JA16SJIS 的数据库给出 ORA-22921（输入缓冲区比请求的数量短），什么也不存储（在 Oracle Database Free 23.26.4 上实测）。这是 SQLCODE；Java 拒绝该 WRITE，因为它会把 X'8220' 作为 U+FFFD 发送。测试：tests/oracle-sjis/lobwrite-822041.cbl。
- 数据库返回的内容也保持为字节：行和 FETCH 的 CHAR 数据、块和 RETURNING 返回的值、LOB READ 的片段、DESCRIBE 的列名，以及 SQLERRMC 和 CALL "SQLGLM" 中的错误消息（12.2，4-33；10.2，8-9）。
  - `PIC X` 或 VARCHAR 宿主变量，以及字符类的外部数据类型，原样得到这些字节，按字符集读取码位的方式在字符之前截断，不会截在字符中间（4-19）；指示变量和 SQLERRML 按字节计数。数据库为 JA16SJIS 时它保留字节，X'8790' 以 X'8790' 返回；AL32UTF8 的数据库存的是 U+2252，返回 X'81E0'（`texts_go_as_bytes_guid_372a5104`）。
  - 数值以及 EXEC SQL VAR 的 NUMBER、VARNUM 和 DATE 得到字符，严格读取：不是字符的字节，或不是其字符唯一码位的码位，予以拒绝，因为字符无法确定。
  - Cobaltite 内部不再有代表字节的字符：私用平面 15 和 16 的字符是普通字符，字符集没有它时，按 Oracle 的转换放入替换字符（JA16SJIS 的 X'8148'）。在 Oracle Database Free 23.26.4 上对 U+100041、U+F0000、U+1F600 和 U+0E01 实测，UTL_I18N.STRING_TO_RAW 和以 JA16SJIS 连接都给出该值（[证据](../../evidence/sql.md#plane16-ja16sjis)）；测试 `characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104`（sql/oracle.rs）。
  - CHARSET"EBCDIC" 时，数据库的文本是 ASCII 的转换为 EBCDIC，与描述文件的文本相同；其他的予以拒绝。测试：`texts_of_a_database_with_charset_ebcdic_hrcdrhcdir1t`（given.rs）。
  - 绑定到 PL/SQL 表的宿主表，块返回的元素同样是字节，与 OCI 给出的一致（10.2，6-10 至 6-13）。Oracle Database Free 测试：tests/oracle/samecharset-table.cbl（AL32UTF8，PICX=VARCHAR2：VARCHAR2 列的 X'E38182FF' 原样进入元素，作为 あい 发送的元素原样返回；`run` 和编译后相同）。此处拒绝：Java 中拒绝，因为 JDBC 驱动以字符给出元素（`tableTexts`）；在数据库旁使用 PL/SQL 解释器时拒绝，因为解释器按字符工作（tests/oracle-refused/samecharset-table-interpreter.cbl）。
  - 测试：`bytes_as_they_are_guid_372a5104`（sql/nls.rs）、`pic_n_with_the_bytes_of_nls_lang_4_33` 和 `messages_in_the_bytes_of_nls_lang_8_9`（sql.rs）、`texts_go_as_bytes_guid_372a5104`（sql/oracle.rs），以及使用 Oracle Database Free 的 tests/oracle/nchar-plane16-picx.cbl 和 nchar-plane16-picn.cbl（NVARCHAR2 的 U+100041 放入 `PIC X` 是 X'8148'，放入 `PIC N` 是其 UTF-16）。
- 没有 NLS_LANG 或其字符集不受支持时，连接为 UTF-8：CHAR 数据和错误消息以字符返回，不是 ASCII 的予以拒绝，因为 Pro\*COBOL 给出哪些字节无从得知。使用 Oracle Database Free 的测试：tests/oracle-refused/nls-not-told-char.cbl（SELECT UNISTR('\3042') INTO `PIC X`）和 nls-not-told-message.cbl（SQLERRMC）。
- EXEC SQL VAR ... IS ROWID 的宿主变量保存 ROWID 的文本，它是 ASCII（SQL Language Reference 23，"ROWID Pseudocolumn"）：其中有其他字节时予以拒绝，并指出该字节。测试：`var_rowid_of_pro_cobol_is_ascii_4_7`（cobaltite-interp tests/sql/cases.rs）。
- 静态语句的文本不从源程序编码转换。Pro\*COBOL 发送源程序的字节，Oracle 把它们当作 NLS_LANG 字符集的字节（Database Globalization Support Guide 19，GUID-50BE1BB8；Pro\*C/C++ 见 GUID-302CBDBC），而 Cobaltite 持有的是字符。因此，发往数据库的文本含有 ASCII 以外的字符时，只有 NLS_LANG 的字节就是源程序的字节时才执行。
  - 执行：Shift_JIS 源程序配 JA16SJIS 或 JA16SJISTILDE，EUC-JP 源程序配 JA16EUC 或 JA16EUCTILDE；只有 ASCII 的文本配任何字符集。
  - UTF8 或 AL32UTF8 时拒绝，不论源程序是什么编码，UTF-8 也一样："Pro*COBOL does not support source code written with Unicode"（Programmer's Guide 19，4.9，GUID-E8EED541）。
  - 其他字符集（包括 US7ASCII）时拒绝，因为没有页面说明这时字节会变成什么（[证据](../../evidence/sql.md#procobol-sql-text-not-nls)）。
  - 描述文件中没有 NLS_LANG 时拒绝，没有数据库时也一样，因为字符集未知。
  - 检查的是发往数据库的文本：去掉宿主变量和 INTO 的静态文本（包括 CALL）、OPEN 所打开游标的查询、PREPARE 和 EXECUTE IMMEDIATE 的字面量。宿主变量中的动态 SQL 文本和宿主变量的值是 NLS_LANG 字符集的字节（GUID-50BE1BB8，GUID-1AEFC772），不因源程序编码而拒绝。
  - 测试：`static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`（cobaltite-interp tests/sql/cases.rs，Java 也运行），以及使用 Oracle Database Free 的 tests/oracle-refused/twocodes.cbl（Shift_JIS，AL32UTF8）和 sqltext-other-set.cbl（Shift_JIS，JA16EUC），`run`、编译后和 Java。
- 静态语句的文本，以及 OPEN 所打开游标的查询，对于源程序编码中有多个码位的字符，按源程序所用的码位发送（`Sql::codes`）。读取器记录每个这种字符的码位，降级时保留与字符集给出的码位不同的那些：NEC 第 13 区的 X'8790' 以 X'8790' 到达数据库，X'81E0' 照原样。
  - 测试：`static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-interp tests/sql/cases.rs，Java 也用应答运行），以及使用 Oracle Database Free 的 `static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-cli tests/oracle.rs：INSERT、SELECT 和 OPEN 的查询，日志中为 X'8790'；直接连接数据库运行，也在数据库旁使用解释器运行）。
- 数据库的字符集与 NLS_LANG 相同时拒绝：源程序中码位未知的语句。即不是从源程序编码的文件读入的文本（如编辑器给出的），以及同一语句中一个字符的两个码位（X'8790' 和 X'81E0'，或 X'ED40' 和 X'FA5C'），只有这样的数据库才会把它们区分开；其他情况下这样的字符按字符发送，与动态 SQL 的文本相同。消息中写出该字符及其码位。
  - Pro\*COBOL 以源程序的字节发送文本，这样的数据库会原样保存。Cobaltite 只有字符：在 Shift_JIS 中 ≒（U+2252）是 JIS X 0208 的 X'81E0' 或 NEC 第 13 区的 X'8790'，纊（U+7E8A）是 X'ED40' 或 X'FA5C'。
  - 数据库的字符集与 NLS_LANG 不同、而 NLS_LANG 的字节就是源程序的字节时照常执行（Shift_JIS 配 JA16SJIS 或 JA16SJISTILDE，EUC-JP 配 JA16EUC 或 JA16EUCTILDE），因为数据库把两个码位都转换成同一个字符；使用描述文件的应答时也照常执行，应答针对的是字符。NLS_LANG 的字节不是源程序的字节时，上面的规则先拒绝该文本：含 ≒ 的 Shift_JIS 源程序、NLS_LANG 为 AL32UTF8、数据库为 JA16SJIS 时拒绝。
  - 测试：`statement_text_with_two_codes_guid_372a5104`（cobaltite-interp tests/sql/cases.rs，Java 也运行），以及使用 Oracle Database Free 的 tests/oracle-refused/twocodes2.cbl（同一语句中有 X'8790' 和 X'81E0'，两端都是 AL32UTF8；`run`、编译后和 Java）。
- 无论在哪里执行都拒绝：静态语句的文本或 OPEN 发送的查询中不是源程序编码字符的字节，与动态 SQL 的文本相同。测试：`statement_text_with_two_codes_guid_372a5104`。
- 有数据库时拒绝：源程序的码位在 NLS_LANG 的字符集中不是该字符的码位，Pro\*COBOL 会以该字符集发送这些字节（`nls::encode_coded`）。静态文本先由上面的规则拒绝：Shift_JIS 源程序而 NLS_LANG 为 AL32UTF8 时，因含 ASCII 以外的字符而拒绝（tests/oracle-refused/twocodes.cbl）。
- 宿主变量中的动态 SQL 文本（PREPARE、EXECUTE IMMEDIATE）以宿主变量的字节发往数据库。Cobaltite 把它读作字符，并对字符集中有多个码位的字符记下文本所用的码位；文本按这些码位发送。
  - NEC 第 13 区的 X'8790' 以 X'8790' 到达数据库，而不是 X'81E0'。测试用的 AL32UTF8 数据库把它转换为 U+2252，取回时是 X'81E0'。
  - 静态语句的文本同样按源程序的码位发送（见上）。准备好的语句保留其码位，直到 EXECUTE 或 OPEN 发送它。
  - 拒绝：不是该字符集字符的字节（单独的 X'85'），以及在 NLS_LANG 的字符集中不是该字符码位的码位。
  - 同一文本中一个字符的两个码位（X'8790' 和 X'81E0'）只在数据库字符集与 NLS_LANG 相同时拒绝，因为那样的数据库会把它们区分开。其他情况下数据库把两者都转换成同一个字符，描述文件的应答也针对字符，所以发送字符。
  - 描述文件的应答针对字符。PL/SQL 解释器拿到的是字符：含有这种码位的文本，在数据库字符集不同时执行，在数据库字符集与 NLS_LANG 相同时拒绝，因为那样的数据库会原样保存字节。
  - Java 也保留码位，静态和动态都一样，拒绝的情况也相同，但交给 JDBC 的是文本的字符。数据库字符集不同时，数据库把每个码位转换为其字符，所以 Java 与 `run` 一样执行该文本。数据库字符集与 NLS_LANG 相同时会保留码位，而 JDBC 不发送码位，所以 Java 拒绝含这种码位的文本（"not supported in Java"），因为 JDBC 驱动只以 `java.lang.String` 接收语句文本，只有绑定值才保留字节（见[证据](../../evidence/sql.md#jdbc-bytes)）。
    - 测试：`dynamic_text_with_its_codes_guid_372a5104` 和 `static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-interp tests/sql/cases.rs，Java 也用应答运行）；使用 Oracle Database Free 的 `dynamic_text_with_other_codes_in_java_guid_372a5104`（cobaltite-cli tests/oracle.rs，AL32UTF8 数据库）。
    - 在 JA16SJIS 数据库上：tests/oracle-sjis/static-8790.cbl 和 dynamic-8790.cbl 在解释执行和编译执行中存入 X'8790'，在 Java 中被拒绝；dynamic-two.cbl（一个文本中有 X'8790' 和 X'81E0'）在三者中都被拒绝。
  - `CALL "SQLGLS"` 给出的文本也带这些码位（见上文的 SQLLIB 例程）。
  - 测试：`statement_texts_with_their_codes_guid_372a5104`（sql/nls.rs，也遍历 JA16SJIS、JA16EUC 及其 TILDE 字符集的每个码位）；`dynamic_text_with_its_codes_guid_372a5104` 和 `dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104`（cobaltite-interp tests/sql/cases.rs）；使用 Oracle Database Free 的 `dynamic_text_with_its_codes_guid_372a5104`（cobaltite-cli tests/oracle.rs，直接连接数据库运行，也在数据库旁使用解释器运行）。
- `PIC N` 宿主变量改为得到国家字符（[字符集](#字符集)）；拒绝：不是 ASCII 的用户名或口令。
- ODPI-C 的语句缓存关闭。同一文本一次带 LOB 定位符、一次不带地准备时，会拿到另一次的语句，服务器回答 ORA-03106（在 Oracle Database Free 23.26.4 上实测）。
- 使用 PL/SQL 解释器（`plsql = "interpreter"`）时，它处理的是字符而不是字节，Cobaltite 像以前一样以 UTF-8 连接，因此数据库的字符集与 NLS_LANG 的相同时，Cobaltite 拒绝不能保持原字节的值。发送时：从其字符转换回来后字节不同的值。取回时：该字符集中有多个码位对应的字符（U+7E8A，在 X'ED40' 和 X'FA5C'），以及 U+FFFD。这只针对数据库放入宿主变量的值，不针对程序自身的文本，如 ORACA 中的文本。使用 Oracle Database Free 的测试：tests/oracle-refused/samecharset-fffd-interpreter.cbl（使用解释器时 AL32UTF8 的 U+FFFD）。
- PL/SQL 解释器像 Oracle 一样接收程序的文本：作为 NLS_LANG 字符集的字节，并严格读取。没有数据项以这种字节保存的字符，即语句文本中的字符，按 Oracle 的转换编码到该字符集（`PIC N` 的值是 NVARCHAR2，保留全部字符），该字符集不接受时拒绝。不是该字符集字符的字节被拒绝。AL32UTF8 中以自身字节（X'EFBFBD'）表示的 U+FFFD 是字符，予以通过。
  - JA16SJIS 时 é 变为 e，ā 变为 X'8148'（？），与 Oracle Database Free 23.26.4 的转换相同；US7ASCII（`NLS_LANG = false`）时拒绝 é。
  - 测试：`texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104`（cobaltite-interp tests/sql/cases.rs）、`the_interpreter_takes_the_bytes_of_nls_lang_guid_372a5104`（sql/interpreted.rs）。
- 数据库错误消息末尾的空白按 NLS_LANG 字符集的字符去掉（U+3000 是 JA16SJIS 的 X'8140'；测试 sql/nls.rs 的 `messages_without_the_white_space_at_their_end`）。
- 在这样的 AL32UTF8 数据库上，Java 也按原样发送和取得字节（JA16SJIS 不行，见下）。驱动指南说 JDBC 驱动以 UCS2 处理所有字符数据（JDBC Developer's Guide 19，4.4.3，GUID-CFA6BCB6），但驱动按原样发送数据库字符集的 `oracle.sql.CHAR` 的字节，并用 `getBytes` 给出列的字节（实测，见[证据](../../evidence/sql.md#jdbc-bytes)）。
  - 发送：宿主变量的字节，与 `run` 一样，也包括不是该字符集字符的字节，例如 AL32UTF8 中的 X'E38182FF'（tests/oracle/samecharset-bytes.cbl）；PL/SQL 块中会改变或不是字符的字节仍被拒绝。
  - 取回：行和 FETCH 的 CHAR、VARCHAR2、LONG 列，RETURNING 的值，以及块或 CALL 在绑定变量中返回的值，放入与 `run` 相同的宿主变量，在相同的宿主变量（PIC N）处被拒绝。
  - 字节未知时仍被拒绝：行中或 LOB READ 读取的 CLOB，以及块返回的宿主表元素（两者驱动都按字符给出），以及语句文本中的码位（见上）。
  - 用 Oracle Database Free 的测试，`run`、编译后和 Java：tests/oracle/samecharset-bytes.cbl（在 AL32UTF8 下以 SELECT、FETCH、RETURNING、块、VARCHAR 和截断取回 X'E38182FF'）、samecharset-paths.cbl（WHERE CURRENT OF、EXEC SQL VAR 的 CHARF 和 STRING、Method 4、字符组成的 CLOB）、samecharset-ansi.cbl（ANSI 描述符）、samecharset-fffd.cbl 和 samecharset-bytes-picn.cbl（按国家字符集放入 `PIC N`：X'FF' 按 Oracle 的转换成为 U+FFFD），以及 samecharset-number.cbl（放入数字：SQLCODE -3400）；samecharset-clob.cbl 和 samecharset-lobread.cbl（含 U+FFFD 的 CLOB）只在 Java 中被拒绝。
- 数据库的字符集是 NLS_DATABASE_PARAMETERS 的 NLS_CHARACTERSET，每次 CONNECT 时在设置会话的块中查询。
- 测试：`bytes_as_they_are_guid_372a5104` 和 `codes_which_do_not_come_back_as_they_are_guid_372a5104`（sql/nls.rs）、`pic_n_with_the_bytes_of_nls_lang_4_33`（sql.rs）、`the_connection_is_in_the_character_set_of_nls_lang_guid_372a5104`（sql/database.rs）、`a_user_name_or_password_which_is_not_ascii_dpi_common_create_params`（sql/oracle.rs），以及 `oracle_method_4` 中 JA16SJIS 的名字（cobaltite-interp tests/sql/cases.rs）。使用 AL32UTF8 的 Oracle Database Free：`texts_go_as_bytes_guid_372a5104` 和 `clobs_and_the_statement_cache`（sql/oracle.rs，以 JA16SJIS 连接，由数据库转换）、tests/oracle/nls.cbl、samecharset-fffd.cbl（两侧都是 AL32UTF8，U+FFFD 以其字节取回）、lobvarchar.cbl，以及 nchar-plane16-picx.cbl 和 nchar-plane16-picn.cbl（NVARCHAR2 的 U+100041）。
- 用不做任何转换的 JA16SJIS 数据库（`COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh`）测试：tests/oracle-sjis（tests/oracle_sjis.rs），解释执行、编译执行和 Java。解释执行和编译执行保持原来的字节，尽管 JA16SJIS 把 X'8790' 和 X'81E0' 读作同一个字符，X'ED40' 和 X'FA5C' 也是：
  - 来自宿主变量、宿主表、经 RETURNING 返回以及由 SQL 存入的 X'8790'、X'81E0'、X'ED40'、X'FA5C'，存入和取回时都保持原来的字节。
  - 数据库的消息（SQLERRMC、`CALL "SQLGLM"`）和 ANSI 描述符中的列名原样带有 X'8790'。
  - PL/SQL 块得到其宿主变量的字节；使用 PL/SQL 解释器时被拒绝，并指出第一个会改变的宿主变量。
  - CLOB 列是例外：X'8790' 在解释执行和编译执行中以 X'81E0' 返回，因为数据库做了转换，Java 拒绝取回它（实测；Globalization Support Guide 19 “Programming with Unicode” 说 NCLOB 以与 UCS-2 兼容的形式保存）。
  - Java 无法保留这些字节：JDBC 驱动在 JA16SJIS 数据库上会转换它们，并以 UTF-8 给出列（[证据](../../evidence/sql.md#jdbc-bytes)）。因此在那里 Java 按字符发送和取得文本（有无 orai18n.jar 都一样），并拒绝会与 `run` 不同的情况：
    - PL/SQL 块或 CALL 的宿主变量或宿主表中的 X'8790' 和 X'ED40'，它们会被存为 X'81E0' 和 X'FA5C'；在 SQL 语句中它们作为 RAW 放进 UTL_RAW.CAST_TO_VARCHAR2 发送（最多 2000 字节），与 `run` 一样保存（bind-8790，table-8790）；
    - 错误消息中 SQLERRMC 或 MSG-TEXT 存入的部分以及列名中的 ≒ 和 纊 这类有两个码位的字符；
    - 块返回的宿主表和 CALL 中的任何文本、超过 32767 字节或可滚动游标的 LONG 列或与 CHAR、VARCHAR2、LONG、NUMBER 以外类型的列并列的 LONG 列，以及有这种列的游标变量，驱动只按字符给出它们，末尾的首字节会无声无息地丢失（GUID-B53EF51C）；RETURNING 和块在宿主变量中返回的值按其字节取得（returning-4182、block-4182），其他 LONG 列和游标变量通过 DBMS_SQL 取得（longcolumn-4182、curvar-4182、dbms-4182）。
  - 在 Java 中，宿主变量中的 X'81E0' 和 X'FA5C' 与 `run` 一样存入；保存 U+2252 的 CLOB 或 NVARCHAR2 以 Oracle 给出的唯一码位 X'81E0' 取回，与 `run` 相同（held-8790）。tests/oracle-sjis 的每个程序在 Java 中与 `run` 相同或被拒绝（`<name>.java.out`）。
