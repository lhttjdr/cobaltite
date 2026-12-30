# Pro*COBOL 的选项

[English](../../../using/input/procobol-options.md) · 简体中文 · [日本語](../../../ja/using/input/procobol-options.md)

本文是英文版 [`docs/using/input/procobol-options.md`](../../../using/input/procobol-options.md) 的翻译，以英文版为准。

属于 [描述程序的输入](README.md)。相关：[文档目录](../../README.md#文档目录)

改变程序行为的 Pro*COBOL 选项，按其命令行的写法给出：`--precompiler-option MODE=ANSI`（可重复），或在 `cobaltite.toml` 的 `[source]` 或 `[[override]]` 中写 `precompiler-options = ["MODE=ANSI"]`。它们只用于 `sql = "oracle"`；那里的 `pro-cobol = "8.0.5"` 也是，它选择 `--strict` 检查其 SQL 的版本（`--sql oracle:8.0.5`，见 [compatibility.md](../../dialects/compatibility/README.md#预编译器)）。命令行上的排在项目的之后，Pro\*COBOL 配置文件中的选项低于这两者（[配置文件](#procobol-configuration-files)）。MODE 设定其 Table 14-1 中的选项，除非这些选项在同一层或更后一层给出（Pro\*COBOL Programmer's Guide 10.2，14-3）。一个都没有时，按 MODE=ORACLE。

`cobaltite.toml` 也可以像命令行那样在 `sql` 中给出版本：`sql = "oracle:19"` 等于 `sql = "oracle"` 加 `pro-cobol = "19"`，在 `[source]` 和 `[[override]]` 中都可以。

- 版本与 `--sql oracle:V` 的相同；其他版本被拒绝，并列出可用的版本。
- 旁边的 `pro-cobol` 给出不同版本时被拒绝，因为两者矛盾。
- 描述的 `[database]` 中的 `kind = "oracle:23"` 是另一回事：它是服务器的主版本，由 CONNECT 检查（见 [Pro\*COBOL 的数据库](databases.md#procobol-的数据库)）。

| 选项 | 改变什么 |
|---|---|
| `MODE` | ORACLE、ANSI、ANSI14 或 ANSI13（也可写 ISO、ISO14、ISO13），设定其余选项（Table 14-1）。ANSI 和 ANSI14 时，状态变量是 `SQLCODE`、`SQLSTATE` 还是 SQLCA，取决于声明了哪些、声明在哪里，按 Table 8-5（8-28）；它不支持的组合会被拒绝。ANSI 时已打开的游标不会再次打开（5-11），没有指示变量时截断文本不算错误（5-5）。ANSI 和 ISO 时，不是查询的预备语句在每次 COMMIT 或 ROLLBACK 之后都要重新准备，否则程序在它的 EXECUTE 处停止（[PREPARE](databases.md#prepare)，`USQ127`）。 |
| `CLOSE_ON_COMMIT` | YES：COMMIT 和 ROLLBACK 关闭所有没有 WITH HOLD 的游标（5-11、14-11）。 |
| `CWH_SQL99` | 从 11.2 起才有。YES 为默认值：ROLLBACK 也关闭 WITH HOLD 的游标；NO 让它们保持打开，与 11.2 之前的所有版本一样（Programmer's Guide 11.2，What's New xxvii、E-18；26，Table 14-2、E.14）。COMMIT 不受影响。对更早的版本拒绝；在 `EXEC ORACLE OPTION` 中也拒绝，因为它是 “command-line option”（11.2，E-18）。测试 `cwh_sql99_values`、`cwh_sql99_rollback_closes_held_cursor`。 |
| `DECLARE_SECTION` | YES：只有 Declare Section 中的数据项才是宿主变量（2-15、14-13）。因此 SQL 语句中的名字只在这些数据项中查找：Declare Section 之外的同名数据项既不会使它有歧义，在嵌套程序中也不会遮蔽外层程序的 GLOBAL 数据项（2-17、2-18）。几个宿主变量共有的名字会被拒绝，Pro\*COBOL 也以 PCB-00224 "Ambiguously referenced variable" 拒绝它：必须写成 `GROUP.ITEM` 加以限定（4-17、4-18；8.0.5 到 26 的各版指南都相同）。默认值 NO 时，所有数据项都算。`WHENEVER ... DO CALL` 的参数不是宿主变量：即使是 YES，也按 COBOL 的规则查找。 |
| `END_OF_FETCH` | 100 或 1403：没有行时的 `SQLCODE`（14-14）。描述中的 `not-found` 优先。 |
| `DYNAMIC`、`TYPE_CODE` | ANSI：用于 ANSI 动态 SQL 的描述符（10-9）。 |
| `UNSAFE_NULL` | YES：没有指示变量时，NULL 使宿主变量保持原样，其内容随后视为未知（5-4、14-30）：程序继续运行，在查看它的地方停止，PICX=VARCHAR2 时也是如此。请在查询中对该列使用 `NVL`，或加上指示变量。只能与 MODE=ORACLE 一起用。 |
| `VARCHAR` | YES：层号 49 的两项组成的组是 VARCHAR；默认 NO，此时它是两个宿主变量（4-21、14-31）。 |
| `ASSUME_SQLCODE` | YES：MODE=ANSI 或 ANSI14 时，`SQLCODE` 在 Declare Section 之外也是状态变量，并且必须声明（Table 8-6，8-29）。不能与 DECLARE_SECTION=NO 一起用（8-28）。 |
| `DBMS` | V7 或 V8：没有指示变量时截断文本不算错误（7-4）。没有指示变量表的宿主表也是如此：每行都被截断，并设置 SQLWARN1。版本 8.0 时会以 ORA-01406 停止（8.0.5，10-6），这尚未实现，因此被拒绝。 |
| `PICX` | 默认的 CHARF 发送 `PIC X` 宿主变量时带着末尾空格（全是空格的也一样），经数据库时作为与数据项同样大小的 CHAR，Oracle 与 CHAR 比较时补空格比较，与 VARCHAR2 比较时不补；宿主表的元素也一样，各自作为其大小的 CHAR 发送，PL/SQL 块以元素为其字节数的 CHAR 表收到（6-11，Table 6-1；19c，6.6 GUID-F737A34F）；CONNECT 的用户名和密码不带末尾空格；PL/SQL 块也以数据项字节数的 CHAR 收到标量（19c，4.1.2.2 GUID-C6E97CC3），块赋给它的值比这些字节长时属于 `USQ051`（[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)）；Java 也把它放在块中的 CHAR 里，但 CALL 可能赋值的标量被拒绝（尚未支持）。VARCHAR2 去掉末尾空格，作为 VARCHAR2 发送，因此全是空格的成为空文本，Oracle 把它当作 NULL。VARCHAR2 时，`EXEC SQL VAR ... IS CHAR` 是 VARCHAR2（1），会去掉末尾空格；ANSI 动态 SQL 中 PIC X 的类型码是 1（4-23、4-37、14-25）。ANSI 描述符的 TYPE 和 SQLDA 的 BNDDVTYP 不论 PICX 如何都决定其值的发送方式：VARCHAR2（1）去掉空格，LONG（8）和 CHARF（96）保留空格，CHARF 作为 CHAR 发送（10-3，Table 11-2 on 11-12；`descriptor_texts_1_8_96_and_their_blanks_4_23`，tests/oracle `ansicharf`）。Java 用 setFixedCHAR 绑定 CHAR；字节原样发送时（在 AL32UTF8 的数据库中对不是有效 UTF-8 的字节用 setCHAR，或在 JA16SJIS 的数据库中作为 RAW），在语句文本中把它转换为 `CHAR(n BYTE)`，使其同样补空格比较，超过 CHAR 的 2000 字节时，以及字节以单独的 JA16SJIS 首字节结尾时（Oracle Free 23.26.4 在该转换中丢弃它）拒绝（tests/oracle `samecharset-charf`，tests/oracle-sjis `charf-82a0`、`invalid-82`、`invalid-4182`）。无论哪种，回答都按去掉末尾空格的值匹配。 |
| `SELECT_ERROR` | NO：`SELECT ... INTO` 找到的行多于它能容纳的行时不算错误；有 ORDER BY 时取前面的行，没有时取哪些行未知，所以回答必须给出它实际得到的行（14-27）。 |
| `COMMON_PARSER` | YES：没有冒号的宿主变量会被拒绝（Programmer's Guide 11.2，14-33）。那里的其他限制属于连接数据库的预编译器，这里没有。 |
| `DEFINE` | `EXEC ORACLE IFDEF` 的符号（2-18、14-14），与 `--define` 相同。 |
| `NESTED` | NO：`EXEC SQL INCLUDE` 给出的 SQLCA、ORACA 和 SQLDA 不是 GLOBAL（2-17、14-23）；见上文。 |
| `ORACA` | YES：填写 ORACA（8-17）；见上文。也可写在 `EXEC ORACLE OPTION` 中。 |
| `THREADS` | YES：允许 `ENABLE THREADS`，且每个可执行语句都必须位于某个运行时上下文的 `CONTEXT USE` 之后（12-5、14-29）。它不是 MODE 的微选项；默认值为 NO。 |
| `MEMFORPREFETCH` | OPEN 预先取行所用的内存，用于提高单行 FETCH 的速度，没有默认值（Programmer's Guide 12.2，14-35、14-36）。它影响由哪条语句得到某行的错误；取值不为 0 时这是点 `USQ121`（[预取的行](databases.md#预取的行)）。也可写在 `EXEC ORACLE OPTION` 中。从 12.1 起才有，所以更早的版本（`--sql oracle:11.2`）会拒绝；取值 0 到 4294967294（12.1 到 26 的选项表）。只有最后一个有效（26，14.3.1）。 |
| `PREFETCH` | OPEN 为单行 FETCH 预先取多少行，以减少与服务器的往返；默认为 1（10.2，5-13、14-26；26，14.8.50）。取得的行不变，但某行的错误在取得其所在批的语句处出现；对 `FOR UPDATE` 游标不预取（[预取的行](databases.md#预取的行)）。也可写在 `EXEC ORACLE OPTION` 中，从该处起有效。它随 8.1.3 出现（Programmer's Guide 9.2，xli；8.1.5，A-2），所以对 8.0.5 和 1.8 拒绝。取值 0 到 9999（8.1.5，5-20；10.2，5-13）。从 11.1 起，可滚动游标下的第二节写的是 0 到 65535（11.1，5-16；26，5.6.3），与第一节的 9999（11.1，5-13；26，5.5.9）不一致，而各版选项本身那一页都没有给出范围，所以 10000 到 65535 被拒绝（测试 `prefetch_ranges_by_release`）；在还不知道版本的 `PREPROCESS(cobsql)` 中也被拒绝，因为每个版本都拒绝它们。只有最后一个有效（26，14.3.1）。 |
| `FORMAT`、`IRECLEN`、`ORECLEN` | Pro\*COBOL 读取源程序各行的方式，必须与 Cobaltite 读取它们的格式一致：见 [COMP5 与 FORMAT](#comp5-与-format)。不能写在 `EXEC ORACLE OPTION` 中。FORMAT=TERMINAL 被拒绝。 |
| `COMP5` | YES 把可以作宿主变量的 COMP、COMP-4 和 BINARY 项变成 COMP-5；NO 被拒绝：见 [COMP5](#procobol-comp5)。不能写在 `EXEC ORACLE OPTION` 中。 |

UNSAFE_NULL=NO（默认）时，没有指示变量的 NULL 使语句以 SQLCODE -1405 和 SQLSTATE 22002 结束（14-30、7-4、7-7）。此时 SQLERRMC 是 `pro-cobol` 所指版本的 Oracle Database Error Messages 中 ORA-01405 的文本：8.0.5 到 19 为 `ORA-01405: fetched column value is NULL`（8.0.5，15-112；19，72-58；10.1 到 11.2 的手册没有这一条，其前后的手册一致），26 为 `ORA-01405: The fetched column returned a NULL value.`（其 error help 页）。版本为 1.8、20、21 和 23 时，该文本未知，程序在查看 SQLERRM 的地方结束：这里没有 1.8、20 和 23 的这本手册，而 21 的手册（72-59）与其 21c 的 error help 页不一致。SQLERRD(3) 也未知，因为语句失败后它没有定义，而对宿主表，手册没有说含 NULL 的那一行是否计入（8-9）。

只影响列表、消息、生成的代码或运行速度的选项不起作用。第 14 章的其他选项按下表逐个决定，每个拒绝都附有理由和页码；手册不允许同时出现的取值也会被拒绝。

- 不在 8.0.5 到 26 各版指南任何选项表中的名称被拒绝（26，14.7，Table 14-2）。
- 名称的缩写就是它所代表的选项；有歧义的缩写被拒绝，并列出它可能代表的名称：“You can abbreviate the names of options unless the abbreviation is ambiguous”（26，14.3；10.2，14-3）。
  - 命令行、配置、`PREPROCESS(cobsql)` 和 `EXEC ORACLE OPTION` 中都如此。
  - 缩写在 8.0.5 到 26 所有指南的选项名中解析，所以只在较早版本中才唯一的缩写（11.1 之前 PIC 表示 PICX）也作为有歧义被拒绝。
  - 测试 `option_abbreviations_by_14_3`、`cobsql_prefetch_range_and_abbreviations`、`inline_options_by_table_14_2`。
- 取 YES 或 NO 的选项也接受 TRUE 和 1 表示 YES，FALSE 和 0 表示 NO：“Some options take Boolean values, which you can represent with the strings YES or NO, TRUE or FALSE, or with the integer literals 1 or 0, respectively”（26，14.3；10.2，14-2）。
  - 从 Precompilers 1.8（第 6 章“Precompiler Options”）、8.0.5 到 26 的每版指南都这样写，所以对所有版本都成立。
  - 命令行、配置、`PREPROCESS(cobsql)` 和 `EXEC ORACLE OPTION` 中都如此；消息中显示 YES 或 NO。
  - 适用于 `{YES | NO}` 的选项（Table 14-2）。还接受名称的 OUTLINE 和 PLAN_BASELINE，以及取数字的选项，保持所给的值。测试 `boolean_values_by_14_3`。
- 同一选项给出多次时只有最后一个有效，也只检查它的值（26，14.3.1），PREFETCH 和 MEMFORPREFETCH 也一样（测试 `prefetch_checked_at_the_last_one_by_14_3_1`）。DEFINE 和 INCLUDE 例外：每次出现都添加一个符号或一个文件夹（[INCLUDE](#procobol-include-option)）。
- 比 `pro-cobol` 更晚的版本才有的选项，对该版本拒绝。
- 源代码中的 `EXEC ORACLE OPTION` 可以写那些页面上没有说 “Cannot be entered inline” 的选项（26，14.8），前提是它们不起作用。ORACA 和 SELECT_ERROR 按其所在位置执行：它们作用于源代码中位于其后的语句，也包括后面的程序，直到下一个为止（26，14.6；10.2，14-6、14-7、14-27；测试 `select_error_inline_14_27`、`PST046`）。DEFINE 和非空的 INCLUDE 在那里被拒绝。
- 消息中的 USERID 不显示密码。

| 选项 | 接受 | 拒绝及理由 | 26，14.8 |
|---|---|---|---|
| `ERRORS`、`HOLD_CURSOR`、`LTYPE`、`MAXLITERAL`、`MAXOPENCURSORS`、`SQLCHECK`、`XREF` | 各自页面上的值：YES 或 NO；LTYPE 为 LONG、SHORT 或 NONE；MAXLITERAL 和 MAXOPENCURSORS 为整数，页面没有给出范围，因此不检查范围；SQLCHECK 为 SEMANTICS、FULL、SYNTAX 或 LIMITED，1.8 和 8.0.5 还有 NONE | 其他值（19c，14.7；测试 `values_of_the_options_which_do_nothing`）；程序中第一条 EXEC SQL 语句之后或第二次出现的 MAXLITERAL 由严格模式报告（[SQLCHECK](sql.md#procobol-的-sqlcheck)） | .16、.20、.29、.31、.32、.54、.60 |
| `RELEASE_CURSOR` | YES 或 NO，也可以内联。YES 时，预备语句每次执行之前都需要重新 `PREPARE`；不重新准备就再次执行属于 `USQ129`，默认拒绝（[PREPARE](databases.md#prepare)）。其他方面没有变化 | 其他值 | .51 |
| `ASACC`、`LNAME`、`ONAME`、`PAGELEN`、`USERID` | 其允许的任何值 | 内联 | .1、.27、.36、.41、.58 |
| `LRECLEN` | 不超过 132；小于 80 按 80 计 | 超过 132，因为 “an error occurs”；内联 | .28 |
| `FIPS`、`LITDELIM` | YES、NO；APOST、QUOTE：标记器只给警告，分隔符只用于生成的代码 | | .18、.26 |
| `FILE_ID`、`STMT_CACHE` | 0 到 65535 | 11.1 之前（11.1，14-18、14-34） | .17、.55 |
| `IMPLICIT_SVPT` | YES、NO：只作用于缓冲插入 | 11.1 之前 | .22 |
| `OUTLINE`、`OUTLNPREFIX` | NO、NONE；其他值在 SQLCHECK=SEMANTICS 或 FULL 时接受，因为只写出一个 SQL 文件 | 没有它时的其他值，因为 Pro\*COBOL 报错；11.1 之前；内联时 NO 和 NONE 以外的值，因为内联 SQLCHECK 的作用位置未被跟踪 | .39、.40 |
| `RUNOUTLINE` | NO | YES，因为预编译器会在数据库中执行 CREATE OUTLINE | .52 |
| `PLAN_BASELINE`、`PLAN_PREFIX`、`PLAN_FIXED`、`PLAN_ENABLED`、`PLAN_RUN` | 任何值；没有 SQLCHECK=FULL 时它们 “are ignored” | PLAN_RUN=YES 同时有 PLAN_BASELINE 和 SQLCHECK=FULL，会在数据库中执行计划；12.1 之前（12.1，14-31）；内联的 PLAN_RUN=YES，因为内联 SQLCHECK 的作用位置未被跟踪 | .44 到 .48 |
| `AUTO_CONNECT` | NO | YES，会在第一条语句时以 OPS$ 加用户名登录；内联 | .3 |
| `CHARSET_PICX` | DB_CHARSET | NCHAR_CHARSET，按国家字符集转换；10.2 之前；内联 | .4 |
| `CHARSET_PICN` | NCHAR_CHARSET | DB_CHARSET，按数据库字符集转换；10.2 之前；内联 | .5 |
| `DATE_FORMAT` | LOCAL | ISO、USA、EUR、JIS 和格式模型（Table 14-3）；内联 | .9 |
| `DB2_ARRAY` | NO | YES，即 DB2 的数组语法；11.1 之前 | .10 |
| `HOST` | COBOL | COB74，因为没有页面说明它改变什么；平台的取值；内联 | .21 |
| `MAX_ROW_INSERT` | 0 | 1 到 1000，即缓冲插入，会改变某行错误被报告的位置；11.1 之前 | .30 |
| `NLS_LOCAL` | NO | YES，此时 SQLLIB 自己填充和去除空格；内联 | .35 |
| `PICN_ENDIAN` | BIG | OS，即按机器字节序的 UCS2，而这里 PIC N 是 AL16UTF16；11.1 之前 | .42 |
| `INAME` | | 总是：源代码就是交给 Cobaltite 的那个 | .23 |
| `INCLUDE` | 任何文件夹，每次出现一个，空值不添加：`EXEC SQL INCLUDE` 的文件夹（[见下](#procobol-include-option)） | 括号中的列表，即 Pro\*C/C++ 的写法；非空的内联 | .24 |
| `CONFIG` | 文件名，读取其中的选项（[见下](#procobol-configuration-files)）；最后一个有效 | 内联和配置文件中："Can be entered only on the command line"、"You cannot nest configuration files"；无法读取的文件 | .8 |

测试：`listing_and_output_options_do_nothing`、`options_which_only_check_or_speed`、`default_values_accepted_others_refused`、`outline_and_plan_options`、`options_by_release`、`unknown_option_reason_names_its_page`（crates/cobaltite-rules/src/oracle.rs）以及 `inline_options_by_table_14_2`（sql/cases.rs，因此 Java 也运行它）。

<a id="procobol-mode-ansi14"></a>

MODE=ANSI14 或 ISO14 且未指定 CLOSE_ON_COMMIT 时，COMMIT 和 ROLLBACK 是关闭所有游标（26 的 3.6 和 3.7，10.2 的 3-11 和 3-12），还是只关闭 FOR UPDATE 和 CURRENT OF 的游标（Table 14-1），手册的页面互相矛盾。这样的游标的下一条 OPEN、FETCH 或 CLOSE 属于 `USQ080`，默认拒绝（[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。请给出 CLOSE_ON_COMMIT=YES 或 NO，或接受 `USQ080=unguaranteed`，它按已关闭处理。测试：`cursor_after_commit_with_mode_ansi14_usq080`（sql/cases.rs 和 oracle.rs）。

<a id="procobol-configuration-files"></a>

## 配置文件

Pro\*COBOL 的系统配置文件和 CONFIG= 指定的文件中的选项都会被读取，适用于所有接受 Pro\*COBOL 选项的命令和项目，`run` 与 Java 相同。

选项按级别生效，从低到高（Programmer's Guide 26，14.3.1；10.2，14-3）：

1. Pro\*COBOL 的默认值；
2. 系统配置文件；
3. CONFIG= 的文件；
4. `PREPROCESS(cobsql)` 的 END-C 与 ENDP 之间的选项，然后是 `precompiler-options`，然后是 `--precompiler-option`；
5. `EXEC ORACLE OPTION`。

较高级别的 MODE 优先于较低级别中由它设定的选项：文件中有 END_OF_FETCH=1403，命令行上有 MODE=ANSI，结果为 100（26，14.3.2）。

| 版本 | ORACLE_HOME 下的系统配置文件 | 页面 |
|---|---|---|
| 8.0 及以后 | `precomp/admin/pcbcfg.cfg` | 26，14.4.3；Getting Started for Windows 10.2，2-2 |
| 1.8 | `procob/pcccob.cfg`，Windows 上为 `precomp\admin\pcccob.cfg` | Precompilers 1.8，Table 6-2；Getting Started for Windows 10.2，2-2 |

- ORACLE_HOME 取自环境变量。没有它或没有该文件时，不添加任何选项，也不报告。要不使用系统文件，请取消设置 ORACLE_HOME。
- CONFIG= 中的相对文件名以当前文件夹为基准，在项目中以项目的文件夹为基准。多个 CONFIG= 中最后一个有效，命令行上的也优先于项目中的。
- 文件按源程序的编码读取。其中的 FORMAT=VARIABLE、DEFINE= 和 INCLUDE= 与在命令行上一样有效。
- 每行一个选项，写成 `NAME=VALUE`，等号两边可以有空格；空行被跳过。
- 修改后的文件在下一个命令时生效：`export`、`find` 和 `analyze` 的索引会重新建立。语言服务器和桌面应用在项目中的 `.cfg` 文件变化时重新建立索引；文件在别处或使用其他扩展名时，在项目中下一次有变化时重新建立。
- 以下情况被拒绝，并指出文件；问题在某一行时还指出行号：
  - 无法读取的 CONFIG= 文件，以及不是该编码字符的字节；
  - 配置文件中的 CONFIG（26，14.4.3）；
  - 不是 `NAME=VALUE` 的行，注释也一样，因为没有指南说那里可以写注释；
  - 一行中的第二个选项，因为 "Each record (line) in the file contains one option"（26，14.4.3）；
  - 在命令行上会被拒绝的选项，如 `COMP-5= no`（[COMP5](#procobol-comp5)）：[处理方法](#procobol-oracle-home)。
- 查过的内容：[evidence.md](../../evidence/sql.md#procobol-configuration-files)。
- 测试：`levels_by_14_3_1_and_14_3_2`、`system_file_by_release`、`lines_of_a_file` 和 `refused_option_of_one_of_two_files_14_3_1`（crates/cobaltite-rules/src/oracle_config.rs），`pro_cobol_configuration_file_14_8_8`、`an_edited_configuration_file_starts_the_index_again_14_8_8` 和 `system_configuration_file_of_pro_cobol_14_4_3`（crates/cobaltite-project），`pro_cobol_configuration_files_14_3_1_14_4_3_14_8_8`（apps/cobaltite-cli/tests/input.rs），`index_key_has_the_configuration_file_of_pro_cobol_14_8_8`（apps/cobaltite-cli/tests/project.rs）。

<a id="procobol-oracle-home"></a>

### 设置了 ORACLE_HOME 时

如果运行 Cobaltite 的环境设置了 ORACLE_HOME，且其中有系统配置文件，则该文件的选项对每个使用 Pro\*COBOL 的程序生效：使用 `--sql oracle`、项目中写有 `sql = "oracle"`，或使用 `PREPROCESS(cobsql)`。例如，其中的 MODE=ANSI 使没有行时的 SQLCODE 为 100 而不是 1403。语言服务器和桌面应用也一样，以它们启动时的 ORACLE_HOME 为准。`java` 和 `compile` 在翻译时取用这些选项。

- **读取的是哪个文件：** 上表中的文件，只要它存在：`ls "$ORACLE_HOME/precomp/admin/pcbcfg.cfg"`，在 PowerShell 中为 `dir "$env:ORACLE_HOME\precomp\admin\pcbcfg.cfg"`。`cobaltite rules` 显示从中取用的选项及其行号：[哪些选项生效](#procobol-in-force)。
- **覆盖某个选项：** 写在 `precompiler-options` 中，或用 `--precompiler-option` 给出，如 `--precompiler-option MODE=ORACLE`。DEFINE= 和 INCLUDE= 则是追加到文件中的选项上（[两个级别的 INCLUDE](#procobol-include-option)）。文件中有 `COMP-5= no` 时，在更高级别给出的 COMP5=YES 同样有效。
- **不使用该文件：** 取消设置 ORACLE_HOME；如果 Oracle 客户端需要它，则把它设为没有该文件的客户端。空的 ORACLE_HOME 视为没有设置。

示例：Windows 版 Oracle 的 `pcbcfg.cfg` 中有选项 `COMP-5= yes | no`（Getting Started for Windows 10.2，A96113-04，2-2），这里为 `yes`：

```text
include=C:\oracle\dbhome\precomp\public
COMP-5= yes
```

值为 `yes` 时（如上），每个使用 Pro\*COBOL 的程序中的 COMP、COMP-4 和 BINARY 项都是 COMP-5：其字节按机器的字节序存放。REDEFINES、组移动和文件记录都看得到这一点，所以在 Micro Focus 规则下，这样的程序得到的字节与没有该文件的机器不同（[哪些项，附示例](#procobol-comp5)）。此时，把 SQLCA 传给另一个程序或以其他方式使用其字节的程序被拒绝（[该设置什么](#procobol-comp5-sqlca)）。要在没有 ORACLE_HOME 的机器上得到相同的结果，请自己给出该选项：

```powershell
cobaltite run --sql oracle --preprocess --precompiler-option COMP5=YES PROG.cbl
```

值为 `no` 时，每个命令都会拒绝使用 Pro\*COBOL 的程序，并给出以下消息；使用 `--project` 时，消息前面还有程序名：

```text
C:\oracle\dbhome\precomp\admin\pcbcfg.cfg:2: not supported: COMP5=NO of Pro*COBOL (COMP-5=no in pcbcfg.cfg), with which "The precompiler ignores COMP-5 host variables" and "Precompiled files generally do not run on Intel platforms" (Getting Started for Windows 10.2, A96113-04, 2-2), and no manual tells what becomes of such a variable: take the option out, or give COMP5=YES above it, which makes the COMP items COMP-5; without the option, the directive MAKESYN "COMP-5" = "COMP" of the compiler, the workaround of that page, does it too
```

此时如上给出 COMP5=YES，它就取代该行。要让 COMP 项保持源程序中的声明，请去掉该行。Oracle 的预编译器读取同一个文件，如果两者都用，请不要改动它。把它复制一份并去掉该行（这里为 `cobaltite.cfg`），然后指定这份副本：

```text
include=C:\oracle\dbhome\precomp\public
```

```powershell
$env:ORACLE_HOME = ""
cobaltite run --sql oracle --preprocess --precompiler-option CONFIG=cobaltite.cfg PROG.cbl
```

在 UNIX 上：

```sh
env -u ORACLE_HOME cobaltite run --sql oracle --preprocess --precompiler-option CONFIG=cobaltite.cfg PROG.cbl
```

针对 `COMP-5= no`，该页给出了替代办法：Micro Focus 的指令 `MAKESYN "COMP-5" = "COMP"`，它“directs the compiler to treat COMP items as if they are COMP-5 items”。它代替 COMP5=YES：如上去掉该行，并把指令写在程序之前。它对每个 COMP 项都有效，包括 COPY 的拷贝簿中的项：

```cobol
      $SET MAKESYN "COMP-5" = "COMP"
       IDENTIFICATION DIVISION.
```

在项目中，不用该命令行选项，而是在 `[source]` 中写 `precompiler-options = ["CONFIG=cobaltite.cfg"]`。COMP5=YES 也写在同一个列表中：`precompiler-options = ["COMP5=YES"]`。

<a id="procobol-in-force"></a>

### 哪些选项生效

`cobaltite rules` 加 `--sql oracle` 时，在[方言的规则](../../execution/semantic-rules.md)之后列出 Pro\*COBOL 的所有选项、当前生效的值及其来源。可以给出 `run` 中说明如何读取源程序的选项，如 `--dialect`、`--format`、`--sql` 和 `--precompiler-option`；它拒绝 `--unspecified`。预编译器用 `procob ?` 显示这些值，但不显示来源（Programmer's Guide 26，14.3.3；10.2，14-4）。

```powershell
cobaltite rules --sql oracle --precompiler-option NESTED=NO PROG.cbl
```

```text
Options of Pro*COBOL 26:
ASACC            NO             default
...
COMP5            YES            C:\oracle\dbhome\precomp\admin\pcbcfg.cfg:2
...
END_OF_FETCH     100            MODE=ANSI, C:\oracle\dbhome\precomp\admin\pcbcfg.cfg:3
...
NESTED           NO             --precompiler-option

EXEC ORACLE OPTION in PROG.cbl, from its line on:
MAXOPENCURSORS  20  PROG.cbl:14
```

- **最后一列：** `default`、配置文件及其行号、`cobaltite.toml`、`--precompiler-option` 或 `PREPROCESS(cobsql)`。前面有 `MODE=ANSI, …` 时，该值由 MODE 给出（26，Table 14-1），后面是 MODE 的来源。
- **`EXEC ORACLE OPTION`：** 给出的源程序中的这些选项单独列出，因为它们从源程序中所在的位置起生效（26，14.6）。其中哪些被拒绝，由 `cobaltite check` 说明。
- **项目：** `cobaltite rules --project <文件夹> <源程序>...` 列出每个源程序的选项，不列出规则。
- CLOSE_ON_COMMIT 的值为 `USQ080`：只给出 MODE=ANSI14 或 ISO14 时，手册的页面对 COMMIT 是否关闭所有游标说法不一，`run` 会拒绝这样的游标的下一条语句（[MODE=ANSI14](#procobol-mode-ansi14)）。请给出 CLOSE_ON_COMMIT=YES 或 NO。
- `-` 表示该选项没有给出值，也没有默认值。USERID 的值显示为 `...`。COMP5 只在给出时列出，因为没有手册说明它的默认值。
- 有选项被拒绝时，该命令给出相应的消息并停止。
- **JSON：** `--json`（[rules 的文档](../json.md#rules-的文档)）。
- 测试：`options_of_pro_cobol_in_force_with_their_sources_14_3_3`（apps/cobaltite-cli/tests/input.rs）、`options_in_force_are_those_taken_14_3_3` 和 `defaults_by_14_8_and_version`（crates/cobaltite-rules/src/oracle.rs）。

<a id="procobol-include-option"></a>

## INCLUDE：EXEC SQL INCLUDE 的文件夹

INCLUDE= 给出 `EXEC SQL INCLUDE` 查找成员的文件夹，在当前文件夹之后、标准文件之前；`COPY` 不在那里查找，因为 COPY 属于编译器（Programmer's Guide 19c，14.7.24，GUID-FEDE115B；2.3.3.2，GUID-29FE45D4；26，14.8.24）。

- 顺序：当前文件夹（项目中是项目的文件夹，否则是 Cobaltite 运行时所在的文件夹），INCLUDE= 的文件夹按给出的顺序，拷贝簿文件夹（`-I`、项目的文件夹），最后是内置的 SQLCA、ORACA 和 SQLDA。"Pro\*COBOL searches first in the current directory, then in the directory named by path1, then in the directory named by path2, and finally in the directory for standard INCLUDE files"（GUID-FEDE115B）。
- 这一查找中的拷贝簿文件夹是 Cobaltite 的规则，不是 Pro\*COBOL 的，其页面只提到当前目录、INCLUDE 和标准文件：接受 INCLUDE= 之前就查找它们，现在仍然查找（测试 `pro_cobol_include_option_guid_fede115b_29fe45d4`）。
- 在命令行（`--precompiler-option`）、`cobaltite.toml` 及其 `[[override]]` 的 `precompiler-options`、`PREPROCESS(cobsql)` 的 END-C 与 ENDP 之间都接受；缩写（`INC=`）也可以。每次出现都添加一个文件夹，不同于其他选项只有最后一个有效。
- 空值（`include=`）不添加文件夹。相对文件夹以当前文件夹为基准，因为 "the syntax for specifying a directory path is system-specific"（GUID-FEDE115B）。
- INCLUDE= 出现在多个级别时，如果各种解读找到的是字节相同的不同文件，或者一个是 Oracle 的 `pcbcfg.cfg` 所指定的 `precomp/public` 中的文件、另一个是代替它的内置文件，成员也被接受。两个 `precomp/public` 文件夹中内容不同的文件被拒绝，并指出这两个文件（测试 `pro_cobol_standard_files_of_the_system_configuration_guid_29fe45d4`）。
- 拒绝，各附理由：
  - INCLUDE= 出现在多个级别（配置和命令行）时，各种解读找到不同文件、或其中一种找不到的成员：文件夹相加、低级别在前；相加、高级别在前；被最高级别的文件夹取代。指南只规定了命令行中文件夹的顺序，14.3.1 说命令行覆盖配置，但没有说 INCLUDE= 是加到配置上还是取代它。三种解读找到同一个文件时接受。
  - `INCLUDE=(path1,path2)`，Pro\*C/C++ 的列表（其 Programmer's Guide 9.2，INCLUDE），因为 Pro\*COBOL 只写 `INCLUDE=path`。
  - 非空的 `EXEC ORACLE OPTION (INCLUDE=...)`：Table 14-2 允许内联，作用于其后的 `EXEC SQL INCLUDE`，但成员在读取选项之前就已被复制进来。
- 关于级别查过的内容：[evidence.md](../../evidence/sql.md#procobol-include-levels)。
- 测试：`include_option_guid_fede115b_29fe45d4`（crates/cobaltite-rules/src/oracle.rs）、`pro_cobol_include_option_guid_fede115b_29fe45d4`（apps/cobaltite-cli/tests/input.rs）、`inline_options_by_table_14_2`（sql/cases.rs）。

## COMP5 与 FORMAT

<a id="procobol-comp5"></a>

### COMP5：按机器字节序存放的 COMP 项

COMP5=YES 把可以作宿主变量的 COMP、COMP-4 和 BINARY 项变成 COMP-5。命令行、项目、配置文件（`COMP-5= yes`）以及 END-C 与 ENDP 之间都接受它；COMP5=NO 被拒绝。不给出该选项时，这些项保持其声明。检索记录见 [evidence.md](../../evidence/sql.md#procobol-comp5-format)。

示例，使用 Micro Focus 规则（其 COMP 是大端）：

```cobol
01 A PIC S9(4) COMP.
01 AX REDEFINES A PIC X(2).
...
MOVE 1 TO A.
```

不给出该选项时 AX 为 `X'0001'`，在 Intel 上给出 COMP5=YES 时为 `X'0100'`。此时 A 还能存放其两个字节的全部取值范围，而不仅是四位数字。

- **哪些项：** DECLARE_SECTION=NO（MODE=ORACLE 时的默认值）时，所有节中的项；DECLARE_SECTION=YES（MODE=ANSI 时的默认值）时，Declare Section 中的项（26，14.8.12；10.2，2-14；Visual COBOL 12.0，wsr1742952511382），前提是预编译器能完整读取它要修改的条目，即条目写在程序中或 `EXEC SQL INCLUDE` 的成员中。条目位于副本文件的组之下时也是如此；程序中 `01 G COMP.` 之下完整来自副本文件的项随其组成为 COMP-5。
- **`PIC X(n) VARYING` 的 -LEN** 在所有节中都是 COMP-5，DECLARE_SECTION=YES 时也一样：“All data items generated by the precompiler will be declared as COMP-5”（10.2，A96113-04，2-2）。
- **由 Oracle 写入的项**，即 SQLCA、ORACA、SQLDA 和 SQLCODE，手册没有定论：使用其中 COMP 项的字节的程序被拒绝（[谁受影响、该设置什么](#procobol-comp5-sqlca)）。
- **哪些项不变：** USAGE 写在 COPY 的拷贝簿中的项，因为 Pro\*COBOL 不读取它（26，2.2.8，GUID-0499C071）。写在 `COPY` 的 `REPLACING` 中的 `USAGE COMP` 也一样。`EXEC SQL INCLUDE` 成员中的项会被转换。因此，如果某个项不能随该选项变化，请在源程序中声明为 COMP-5，或把它放进 COPY 的拷贝簿。
- **YES 时被拒绝：** 带小数位的二进制项，如 `PIC S9(3)V99 COMP`，因为各页面对它的说法不一致（10.2，4-13；wsr1742952511382）；以及 USAGE 被指令（如 `COMP"DISPLAY"`）或字节数（如 `COMP-4 (2)`）改成另一种的项。请声明为 COMP-5。
- **没有定论，除非您接受，否则被拒绝**（[`USQ141`](../../unspecified-behaviour.md)）：预编译器没有完整读取的 `COMP`、`COMP-4`、`BINARY` 或 `VARYING` 项，即使没有 SQL 语句使用它：条目中有 `COPY`，如 `01 N COMP COPY P9.` 或 `01 N PIC S9(4) COMP COPY VAL.`，`COMP` 写在其组中时也一样（`01 G COMP.` 下的 `05 N COPY P9.`）；或 `PICTURE` 需要副本文件中的 78 级，如 `PIC S9(ML) COMP`。Oracle 转换“All COMP data items (if they are potential host variables)”（A96113-04，2-2），Micro Focus 写的是“all COMP, BINARY or COMP-4 data items”（wsr1742952511382），没有页面说明预编译器是否会修改它没有完整读取的条目。请写出整个条目及其 78 级，或把该项声明为 COMP-5；`--unspecified USQ141=unguaranteed` 保持早期 Cobaltite 采用的 COMP-5。
- **`REPLACE` 也一样**（[`USR013`](../../unspecified-behaviour.md)）：如果 `REPLACE` 改动写有 `USAGE` 的条目、该项的条目或其 `PICTURE` 中 78 级的条目，如 `REPLACE ==UU== BY ==COMP==.` 与 `01 N PIC S9(4) UU.`，没有页面说明预编译器读到的是改动之前还是之后的条目。`REPLACE` 去掉 `USAGE` 或整个项时也一样，如 `==COMP== BY ==COMP-3==`。只改动 `VALUE` 不算，`==COMP== BY ==COMP-5==` 也不算。请按最终内容写出条目，或把该项声明为 COMP-5；`--unspecified USR013=unguaranteed` 保持 COMP-5（[指南](../replace.md#exec-sql-中的-replace)）。
- **NO 被拒绝：** “The precompiler ignores COMP-5 host variables”和“Precompiled files generally do not run on Intel platforms”并没有说明这样的程序会怎样运行。该页给出的替代办法是 `MAKESYN "COMP-5" = "COMP"`（[设置方法](#procobol-oracle-home)）。
- **空值**是错误，消息带文件和行号：`COMP5= is neither YES nor NO`。
- **`EXEC ORACLE OPTION (COMP5=...)` 被拒绝：** 手册只针对 `pcbcfg.cfg` 说明了该选项。
- 1.8 到 26 的 Programmer's Guide 都没有把 COMP5 列入选项表，只说“on byte-swapped platforms the option COMP5 governs the use of certain COMPUTATIONAL items”，并让读者参看各平台的手册（10.2，Table 14-2 之前的注，14-7，以及 A-2；26，GUID-AFBB4EE2 和 GUID-1DC74BAF）。
- Windows 版 Getting Started 描述了它：文件 `pcbcfg.cfg` 中的 `COMP-5= yes | no`（8.1.6 为 `comp5`）（8.1.6 A73024-01，2-3；9.0.1 A90168-01，2-3；9.2 A96113-01，2-3；10.2 A96113-04，2-2；日文版 E05651-01，`build.htm#sthref64`）：YES 时“All COMP data items (if they are potential host variables) are converted to COMP-5”。
- 测试：`comp5_of_pcbcfg_a96113_04_2_2`（crates/cobaltite-rules/src/oracle.rs）、`comp5_converts_comp_items_a96113_04_2_2`、`comp5_outside_the_declare_section_guid_5ebbe48c`、`comp5_areas_of_sqllib_udt053_cpe1742952510998` 和 `comp5_refused_items_wsr1742952511382`（sql/cases.rs）、`pro_cobol_configuration_file_of_windows_a96113_04_2_2` 和 `pro_cobol_comp5_and_the_sqlca_cpe1742952510998`（apps/cobaltite-cli/tests/input.rs）、`cobsql_comp5_leaves_the_sqlca_cpe1742952510998`（crates/cobaltite-interp/tests/cobsql.rs）。
- 从 26 起，COMP5“is not supported on SPARC Solaris 64 bit Computers”（GUID-AFBB4EE2），以及“The COMP5 precompiler option is not available on SPARC Solaris 64 bit computers”（GUID-2A80FF01）。
- 没有这个选项，Cobaltite 也能读取 SQLDA：它的字段按名字查找、按各自的 USAGE 读取，所以 `sqlda5.cob`（COMP-5）和 `sqlda.cob`（COMP）给出相同的值（测试 `oracle_method_4_length_fields`，sql/cases.rs）。SQLLIB 可能误读 COMP 的 SQLDA（[sql.md](sql.md)），所以要用于 Oracle 的程序请声明为 COMP-5。

<a id="procobol-comp5-sqlca"></a>

#### COMP5=YES 与 SQLCA、ORACA、SQLDA 和 SQLCODE

COMP5=YES 时，如果程序使用由 Oracle 写入的 COMP 项的字节，它在运行前就被拒绝，因为没有页面确定这些项是否变成 COMP-5。只使用其值的程序，如 `IF SQLCODE = 1403` 或 `MOVE SQLERRD(3) TO N`，照常运行，没有警告。

涉及的项：SQLCA 和 ORACA 中的项，以及 Declare Section 之外的动态 SQL Method 4 描述符（含 SQLDNUM 和 SQLDFND 的组项，如 SELDSC 和 BNDDSC）中的项和作为状态变量的 SQLCODE（10.2，Table 8-5，8-28）。与 DECLARE_SECTION 的取值无关。

以下用法被拒绝：

- 把整个区域或其中含 COMP 项的组项作为整体使用：`MOVE SQLCA TO SAVED`、`DISPLAY SQLERRM`、`CALL "ERR" USING SQLCA`；
- 其中的 COMP 项用于 `CALL ... USING SQLCODE`，带引用修改，或者与组项之间传送或比较；
- 过程部中使用了它的 REDEFINES，区域是 EXTERNAL，或者区域在文件记录中或在 `PROCEDURE DIVISION USING` 中。

INITIALIZE、MOVE CORRESPONDING、LENGTH OF、`MOVE LOW-VALUES TO SQLCA`、EXEC SQL 语句，以及 Oracle 的例程（如 `CALL "SQLADR"`）不算这类用法。`WHENEVER ... DO CALL "ERR" USING SQLCA` 与 `CALL` 一样，属于这种使用。

示例：ERR 的 Linkage Section 中有一份 COMP 的 SQLCA。如果 P 的 SQLCA 是 COMP-5，SQLCODE 为 1403 时 ERR 读到的是 2063925248。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. P.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
PROCEDURE DIVISION.
    MOVE 1403 TO SQLCODE.
    CALL "ERR" USING SQLCA.
    STOP RUN.
```

消息如下，后面还有点 `UDT053` 的说明：

```
not supported: the bytes of SQLCA, as no page settles whether COMP5=YES of Pro*COBOL makes the COMP items which SQLLIB writes (SQLCA, ORACA, SQLDA, SQLCODE) COMP-5, in another order of the bytes (Visual COBOL 12.0, wsr1742952511382 and cpe1742952510998); their values can be used; include sqlca5.cob, oraca5.cob or sqlda5.cob, whose items are COMP-5, declare the items COMP-5, or set the directive MAKESYN "COMP-5" = "COMP"
```

解决办法任选其一：

- **在源程序中使用 COMP-5 项：** 用 `EXEC SQL INCLUDE SQLCA5 END-EXEC` 代替 SQLCA，被调用的程序中用 `COPY SQLCA5`。自己声明的 SQLCODE 或描述符请声明为 COMP-5。
- **指令 MAKESYN**，在每个得到这些字节的程序中设置。它把所有 COMP 项变成 COMP-5，包括 COPY 的拷贝簿中的项：

  ```cobol
        $SET MAKESYN "COMP-5" = "COMP"
  ```

- **在没有保证的情况下接受 COMP-5**，并给出警告。此时含 COMP 副本的被调用程序会读到别的值：

  ```toml
  [unspecified]
  rules = { UDT053 = "unguaranteed" }
  ```

  命令行上是 `--unspecified UDT053=unguaranteed`。

各页面的说法：

- “All COMP data items (if they are potential host variables) are converted to COMP-5”（Getting Started for Windows 10.2，A96113-04，2-2）；DECLARE_SECTION=NO 时为“all COMP, BINARY or COMP-4 data items”（Visual COBOL 12.0，wsr1742952511382）。
- 与之相反：“If you are using the comp5=yes Oracle directive, you must set the COBSQL directive MAKESYN to convert the COMP items in the SQLCA to COMP-5”（Visual COBOL 12.0，cpe1742952510998）。
- 使用 `PREPROCESS(cobsql)` 时，该页面给出了定论：COMP5=YES 不改变这些项，它们仍是 COMP。COBSQL 本身拒绝的内容见 [COBSQL](../../dialects/compatibility/README.md#cobsql-of-micro-focus)。

### FORMAT 与 IRECLEN

FORMAT，即 Pro\*COBOL 读取源程序的格式，必须与 Cobaltite 读取它的格式（`--format` 或 `[source]` 的 `format`）一致，因为 Cobaltite 只读一次源程序。Pro\*COBOL 会以另一种方式读取其中某些行的程序不会被执行。

- `run`、`compile`、`java`、`sql` 和 `ir` 拒绝它，并指出第一行这样的行以及另外还有多少行。
- `check`、`lint` 等其他命令不执行任何东西，按所给的格式读取源程序。
- 检查源程序的行和 `EXEC SQL INCLUDE` 成员的行，成员中的成员也一样：“each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement”（26，2.3.3，GUID-807D6563；10.2，2-15），而 FORMAT 和 IRECLEN 不能在程序中给出，所以对整个输入有效。拒绝时给出成员名和行号（测试 `pro_cobol_line_rules_in_include_members`）。
- COPY 副本文件的行不按 FORMAT 和 IRECLEN 检查，在成员中也一样，因为“Copy statements are not parsed by Pro\*COBOL”（26，2.2.8，GUID-0499C071；10.2，2-10）。Pro\*COBOL 需要从中读取的内容，即 EXEC SQL 块或宿主变量，则被拒绝（见下）。

<a id="procobol-exec-sql-in-copy"></a>

COPY 的副本文件中的 `EXEC SQL`（或 ORACLE、TOOLS、IAF）块被拒绝，`EXEC SQL INCLUDE` 成员中的 COPY 副本文件也一样：Pro\*COBOL 从不读取它，因此它既不被预编译也不被展开，会原样交给 COBOL 编译器。`run`、`compile`、`java`、`sql` 和 `ir` 指出副本文件和块开始的行（测试 `pro_cobol_exec_sql_in_a_copybook_of_copy`）。

- 9.0 到 26：“Copy statements are not parsed by Pro\*COBOL. Therefore, files included with the COPY command should not contain definitions of Host variables or contain embedded SQL statements. Instead, use the INCLUDE precompiler statement”（26，2.2.8，GUID-0499C071；9.0 和 9.2，2-14；10.2 和 11.1，2-10；12.2 到 23，2-11）。
- 8.1.5 和 8.1.6：“Copy statements are not supported by Pro\*COBOL. Instead, use the INCLUDE precompiler statement”（8.1.6，2-14）。
- 8.0.5：“If a file contains embedded SQL, you must INCLUDE it because only INCLUDEd files are precompiled”（8.0.5，INCLUDE Statements，2-12）。
- `EXEC SQL INCLUDE` 成员中的 `EXEC SQL` 照常执行；只在注释或字面量中写有 EXEC SQL 的副本文件也照常执行。不指定 `--sql oracle` 时没有变化。副本文件中不被编译的 `$IF` 分支里的块不被拒绝，因为编译器在那里丢弃它。
- 带有 Micro Focus 的 `PREPROCESS(cobsql)` 的程序作为 Pro\*COBOL 的程序运行，[COBSQL](../../dialects/compatibility/README.md#cobsql-of-micro-focus) 所列的拒绝除外。
- 条目在 COPY 副本文件中的宿主变量，在 SQL 语句使用它时被拒绝，因为同一句话禁止在那里写“definitions of Host variables”。指示变量、含有来自副本文件的项的组、成员中的副本文件同样适用，DECLARE_SECTION=YES 和 NO 都一样，因为预编译器无论如何都不读这个条目。消息指出副本文件和条目所在的行。没有被 SQL 语句使用的副本文件数据项仍归编译器处理（测试 `pro_cobol_host_variables_in_a_copybook_of_copy`）。使用 Micro Focus 的 `OLDCOPY` 时，`01 P COPY ELEM.` 的数据项也是如此，因为它的描述在副本文件中：`:P` 被拒绝，消息为 `not supported: the host variable P, whose entry is partly in the COPY at PROG.cbl: line 7 (ELEM.cpy: line 1), which Pro*COBOL does not read`。条目[只有一部分在副本文件中](#procobol-host-partly-in-copy)的宿主变量都是如此。
- 出于同样的原因，在找到名字的程序（有该名字的最内层程序）中，COPY 副本文件中的数据项不会让 Pro\*COBOL 认为宿主变量名有歧义。但它选中的条目在其生成的代码中对 COBOL 编译器也必须唯一：生成代码以 `CALL "SQLADR" USING item IN group ...` 传递宿主变量，用它解析到的组来限定（README bug 634854、693570、631374；[evidence.md](../../evidence/sql.md#procobol-areas-tabs-host-whenever)）。编译器要求一组其他条目都没有的限定（Object COBOL 4.1，2.6.5.1；Enterprise Developer 2.1，HRLHLHCLANU045F001）。测试 `host_name_in_source_group_with_copy_twins_passes`、`host_name_level01_with_copy_twins_is_refused`、`host_name_group_outside_declare_section_is_not_a_qualifier`、`pro_cobol_host_variables_in_a_copybook_of_copy`：
  - 程序或 `EXEC SQL INCLUDE` 成员中的一个条目，位于 Pro\*COBOL 读取的组之下，且这些组名使它相对所有条目（含 COPY 中的）唯一（`G-PROG.H` 与 `G-COPY.H`）：照常执行；
  - 副本文件中有同名项的 01 级数据项、其组 Pro\*COBOL 看不到的数据项（组在副本文件中，或 DECLARE_SECTION=YES 或 MODE=ANSI 时在声明节之外），或组不能使它唯一：拒绝，并指出限定规则；
  - Pro\*COBOL 读取的条目有两个：有歧义，PCB-00224（Error Messages 9.2，A96525-01，p. 43-9）；
  - 只在副本文件中：按上文拒绝。嵌套程序中，外层程序的 GLOBAL 数据项不能代替它们；DECLARE_SECTION=YES 且声明节中只有副本文件的条目时也拒绝。
  - 两点推断，没有哪一页明说：01 级数据项生成时不带限定（例子只显示组）；COPY 副本文件中的组不进入限定链（依据 GUID-0499C071，bug 634854 对声明节之外的组表明了同样的做法）。

<a id="procobol-exec-sql-in-replacing"></a>

**只有一部分属于 `COPY` 的块也被拒绝，文本写在 `REPLACING` 中时也一样。** Pro\*COBOL 既不读取副本文件，也不读取 `REPLACING`。早期的 Cobaltite 会运行含有这种块的程序。`TOTAL.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTAL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 AMOUNT PIC X(5).
       PROCEDURE DIVISION.
           COPY STEP REPLACING ==ACTION== BY
           ==EXEC SQL SELECT A INTO :AMOUNT FROM ORDERS END-EXEC==.
           DISPLAY AMOUNT.
           GOBACK.
```

`STEP.cpy`：

```cobol
           ACTION.
```

`run`、`compile` 和 `java` 在运行或写出任何内容之前拒绝它，`check` 和 `lint` 也会指出，文字如下（文件名带有目录）：

```text
not supported: EXEC SQL written by the COPY at TOTAL.cbl: line 8, which Pro*COBOL does not read
```

请在程序中用整个块代替 `COPY`，或把它写在成员中，这里是 `GETSUM.cpy`：

```cobol
           EXEC SQL SELECT A INTO :AMOUNT FROM ORDERS END-EXEC.
```

并在原来 `COPY` 的位置写出该成员：

```cobol
           EXEC SQL INCLUDE GETSUM.cpy END-EXEC.
```

| 程序中的写法 | 消息 |
| --- | --- |
| `REPLACING` 写出整个块，或它开头的 `EXEC` 或 `EXEC SQL` | `EXEC SQL written by the COPY at …` |
| `COPY` 位于 `EXEC` 和 `END-EXEC` 之间，或其文本含有 `END-EXEC`；PL/SQL 块中也一样 | `EXEC SQL at …, which is partly in the COPY at …` |
| `REPLACE` 用副本文件中的一个词生成块 | `EXEC SQL in the text of a copybook of COPY (its text is replaced by REPLACE at …)` |

- 这适用于每一种块：`EXEC SQL INCLUDE`、`WHENEVER`、`DECLARE CURSOR`、`BEGIN DECLARE SECTION` 和 `EXEC ORACLE OPTION` 也一样。
- `EXEC SQL INCLUDE` 没有 `REPLACING`：请为块的每种变体各写一个成员。
- 不受影响的情况：`EXEC SQL` 只出现在 `REPLACING` 的字面量、注释或没有匹配到任何内容的短语中；`REPLACING` 在程序自己的块之前或之后写出 COBOL。
- **作为 SQL 词的 `COPY` 不是 `COPY` 语句**：`EXEC SQL LOB COPY :AMT FROM :A TO :B END-EXEC`（26，13.4.4；10.2，13-9），或名为 `COPY` 的表或列。块中的 `COPY` 语句在 `END-EXEC` 之前以句点加空格结束。没有句点的 `COPY TAB` 是块的文本，消息 `COPY TAB before END-EXEC has no period` 会指出这一点。`EXEC CICS` 和 `EXEC DLI` 中也一样；OpenESQL 也一样，它会执行块中的 `COPY` 语句。
- **使用 Db2 时，块中的 `COPY` 语句被拒绝**：在 `EXEC SQL` 和 `END-EXEC` 之间，“COBOL statements, such as COPY or REPLACE, are not allowed”（SC27-8845-02，p. 289）。请在块中直接写出副本文件的文本。名为 `COPY` 的表或列不是这种语句。
- **块中缺少副本文件的 `COPY` 语句**在任何预编译器下都会使程序不运行；没有 `--preprocess` 时，块中的每条 `COPY` 语句都是如此，Pro\*COBOL 块中的 `-INC` 和 `++INCLUDE` 也一样。使用 OpenESQL 时，请使用 `--preprocess` 并用 `-I` 给出目录。使用 Pro\*COBOL 时没有选项可用，因为它不读取 `COPY`：请在块中直接写出文本，或把整个块写在 `EXEC SQL INCLUDE` 的成员中。
- 对程序自身文本的 `REPLACE` 是另一个问题，即点 `USR013`：[EXEC SQL 中的 REPLACE](../replace.md#exec-sql-中的-replace)。

<a id="procobol-host-partly-in-copy"></a>

**条目只有一部分在副本文件中的宿主变量也被拒绝**，因为 Pro\*COBOL 既不读取副本文件，也不解析 `COPY` 语句。含有这种条目的程序在早期 Cobaltite 中可以运行。`CUST.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 CUST-NAME COPY NAMEPIC.
       PROCEDURE DIVISION.
           EXEC SQL SELECT NAME INTO :CUST-NAME FROM CUSTOMER
           END-EXEC.
           DISPLAY CUST-NAME.
           GOBACK.
```

`NAMEPIC.cpy`：

```cobol
           PIC X(20).
```

`run`、`compile` 和 `java` 在运行或写出任何内容之前拒绝它，`check` 和 `lint` 也会指出，消息如下（文件带有所在文件夹）：

```text
not supported: the host variable CUST-NAME, whose entry is partly in the COPY at CUST.cbl: line 6 (NAMEPIC.cpy: line 1), which Pro*COBOL does not read
```

请把整个条目写在程序中，或写在一个成员中，这里是 `CUSTNAME.cpy`：

```cobol
       01 CUST-NAME PIC X(20).
```

并在原来写 `COPY` 的位置，用该成员代替这个条目。请写出扩展名，否则 Pro\*COBOL 采用源文件的扩展名，通常是 `COB`（10.2，2-15）：

```cobol
           EXEC SQL INCLUDE CUSTNAME.cpy END-EXEC.
```

| 程序中的写法 | Pro\*COBOL 不读取的部分 |
| --- | --- |
| `01 P COPY M.`、`01 P PIC COPY M.`，以及副本文件中有 `OCCURS` 或描述的其他词的 `01 P PIC X(5) COPY M.` | 副本文件中的内容 |
| `COPY M REPLACING ==01 OLD== BY ==01 P==.` | 全部：`REPLACING` 中的词属于 `COPY` 语句 |
| `01 P COPY M REPLACING …`，其中 `REPLACING` 替换了副本文件的每一个词 | `REPLACING` 中的词。消息指出 `COPY` 所在的行 |
| 被 `REPLACE` 改写成 `01 P` 的副本文件条目 | 全部，如同它就写在副本文件中 |
| `78 MAX-LEN` 在副本文件中的 `01 P PIC X(MAX-LEN)` 或 `OCCURS MAX-LEN`，或其中的 78 级的值需要那里的常量或项的长度；引用那里的项或类型的 `SAME AS`、`TYPE` 或 `USAGE`；那里的项的 66 级 | `P` 的大小。只在 `VALUE` 中使用的 78 级没有影响 |
| 组 `P` 中的 `05 F COPY M.`，或 `05 P` 上层的 `01 G COPY M.` | `F` 的条目，或 `G` 的条目，后者多半只有句点在那里（`USQ140`，见下） |

- `EXEC SQL INCLUDE` 没有 `REPLACING`：对于 `COPY M REPLACING ==01 OLD== BY ==01 P==.`，请写一个直接包含 `01 P` 的成员。
- `EXEC SQL INCLUDE` 成员中有这种条目时同样被拒绝：成员中的 `COPY` 也不被读取。
- 如果其他程序需要这个副本文件，请保留该数据项，在程序中另外声明一个宿主变量，并用 `MOVE` 在两者之间传送。没有被 SQL 语句使用的数据项仍归编译器处理。
- 两个条目之间的 `COPY` 不影响它前后的宿主变量，副本文件中只有 66 级或 88 级，或没有任何条目时也一样。
- **副本文件中只有 `VALUE`、句点或注释时**，如 `01 P PIC X(5) COPY VAL.`，没有页面说明 Pro\*COBOL 是否接受 `:P`。这是 [`USQ140`](../../unspecified-behaviour.md) 点：除非您接受它，否则被拒绝。如果您的程序现在就是这样预编译的，请设置 `--unspecified USQ140=unguaranteed`，或在 `cobaltite.toml` 中写

  ```toml
  [unspecified]
  rules = { USQ140 = "unguaranteed" }
  ```

  这时 `:P` 就是整个条目所描述的数据项，并给出警告。
- `WHENEVER ... DO CALL "SUB" USING P` 的参数不是宿主变量，因为 Pro\*COBOL 把它写入 COBOL 的 `CALL`。它可以在副本文件中，也可以在声明节之外。出于同样的原因，副本文件中的同名项也计算在内：这时 `USING P` 有歧义并被拒绝，而早期 Cobaltite 采用程序中的那一个。请给该项起一个唯一的名字，或把它传送到一个单独的项并写那个项的名字。
- 如果程序中另有一个完整的同名条目，`:P` 有歧义并被拒绝：Pro\*COBOL 接受 `01 P COPY M.` 而不报错（11.1 的 README，bug 616243），没有哪一页说明它是否由此知道 `P`。请对另一个条目加限定，写成 `:G.P`；如果那个条目也不是完整地写在程序中，请把它写完整，并放在名字唯一的组中。以 `REPLACING` 中的词开头的条目不是 Pro\*COBOL 读取的条目，不计算在内。

| 取值 | 手册 | Cobaltite 的做法 |
|---|---|---|
| `ANSI`（默认） | 第 1 到 6 列为序号，第 7 列为指示区，A 区为 8 到 11 列，B 区为 12 到 72 列（26，Coding Areas，GUID-776F3ADD；10.2，2-8）。8.0.5 还写道：“You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)”（Programmer's Guide 8.0.5，3-2）；后来的指南删去了括号中的话，不再提第 73 到 80 列 | 只接受 FIXED 格式，它的程序正文同样到第 72 列为止。第 73 到 80 列按 8.0.5 所说被忽略：后来的指南没有说到时，以较早的指南为准；FIXED 格式同样略去这些列，因此 `run` 对它们不作提示，只有当 END-EXEC 本身越过第 72 列、语句没有结尾时，解析器才给出警告；lint 规则 `SQL008`（`lint.sql.identification-area`，info，[lint.md](../lint.md#lint-sql-identification-area)）显示 EXEC SQL 或 EXEC ORACLE 块各行在这些列中的文本。没有给出 FORMAT 时也一样（由用户决定）。按 FREE、VARIABLE 或 TANDEM 格式读取的行被拒绝，Micro Focus 的 `$SET SOURCEFORMAT` 之后的行也一样 |
| `TERMINAL` | 1.8 和 8.0.5：第 1 到 6 列“are dropped”（8.0.5 为“are omitted”），“making column 7 the leftmost column”（Pro\*COBOL Supplement 1.8，A42524-1，第 1 章 Coding Area；Programmer's Guide 8.0.5，3-2）。8.1.5 到 26：“COBOL statements can begin in column 1 (the left-most column), or column 1 can be the indicator area”（8.1.5，2-12；26，GUID-776F3ADD） | 拒绝：各版本的描述有两种，而且 Cobaltite 不读取 TERMINAL 格式（见 [compatibility.md](../../dialects/compatibility/README.md)） |
| `VARIABLE` | 从 11.1 起才有（11.1，14-17；26，GUID-B054DAC4）。“Pro\*Cobol now supports B area length up to 253 when a Pro\*Cobol application is precompiled with the FORMAT=VARIABLE IRECLEN=300 options”（26，5.7 Flexible B Area Length，GUID-B871F7A4；11.1，5-16）。手册没有给出只有 VARIABLE 时的行长，所以行长就是 IRECLEN | VARIABLE 格式：没有给出格式时设为它；按其他格式读取的行被拒绝。11.1 之前的版本拒绝（`--sql oracle:10.2`）。一行有 IRECLEN 列，默认 80 列 |

没有 FORMAT 时适用 ANSI，因为手册把它作为默认值（26，GUID-B054DAC4；10.2，14-16）。用户这样决定。

<a id="procobol-ireclen"></a>

IRECLEN，即输入行的长度，按各版指南所写的接受。ORECLEN，即输出行的长度，只用于下面的检查，因为它在这里不改变别的东西。

| | 手册 | Cobaltite 的做法 |
|---|---|---|
| 语法与默认值 | `IRECLEN=integer`，默认 80，“Specifies the record length of the input file”（8.0.5，7-25；9.2，14-25；10.2，14-19；11.1，14-20；26，14.8.25，GUID-251BA944；Programmer's Guide to the Oracle Precompilers 1.8，A42525-1，第 6 章） | 没有给出时为 80 |
| 内联 | “Cannot be entered inline”（同上各页；ORECLEN 见 10.2，14-24 和 26，GUID-0CB1B401） | IRECLEN、ORECLEN 和 FORMAT 在 `EXEC ORACLE OPTION` 中被拒绝 |
| 取值 | “The maximum value allowed is system-dependent”：没有哪一页给出最大值 | 任何正整数 |
| 与 ORECLEN | “The value you specify for IRECLEN should not exceed the value of ORECLEN”（同上各页）；ORECLEN 默认 80（26，GUID-0CB1B401） | IRECLEN 大于 ORECLEN 时拒绝（由用户决定）。FORMAT=VARIABLE 的例子给了 IRECLEN=300 而没有给 ORECLEN（26，GUID-B871F7A4），与此矛盾；在这里它需要 ORECLEN=300 或更大 |

- 第 IRECLEN 列之后的文本被拒绝，因为没有哪一页说明 Pro\*COBOL 怎样处理它。FORMAT=ANSI 且取默认值 80 时，一行的第 73 到 80 列是标识区，其后不能再有文本。
- 在每种方言中，制表符都移到下一个 8 列的制表位，与 Oracle 的示例 LOBDEMO1.PCO 相同（GUID-F7E1C804）。在 IRECLEN 中它按一个字节计。方言 MF 有两种情况会被拒绝（[见下](#procobol-tab)）。
- 列、IRECLEN 和 ORECLEN 按读取源程序所用编码（`--encoding`）的字节计数，这是用户的决定。依据是间接的，没有哪一页对输入行这样说（[evidence.md](../../evidence/sql.md#procobol-multibyte-columns)）：
  - bug 265143 和 606918（8.0.5 与 10.1 的 README）按字节截断生成的行：“72 *bytes* not columns”；
  - Pro\*C 把源程序按 NLS_LANG 字符集的字节读取（COMP_CHARSET，Pro\*C/C++ 9.2）；
  - 编码区“can be overridden by your compiler's rules”（26，GUID-776F3ADD）。
- 因此 Shift_JIS 或 EUC 的行在字节数放得下时可以执行：文本按字节不超过第 IRECLEN 列。Cobaltite 读取这样的源程序时也按字节计数（[源程序的编码](README.md#源程序的编码)），所以 EUC 的半角片假名占两列，块中其后的文本可能移到第 73 到 80 列而被忽略；同一行在 Shift_JIS 中仍在 B 区（测试 `pro_cobol_columns_of_euc_and_shift_jis`；[evidence.md](../../evidence/micro-focus.md#euc-halfwidth-kana-columns)）。
- 块中一行里跨过 6/7、7/8 或 72/73 列的字符，如占第 72 和 73 列的全角字符或 Shift_JIS 的 §，被拒绝，因为没有哪本指南说明 Pro\*COBOL 把它算入哪个区（不拒绝的情形见[注释行与区边界](#procobol-block-area-ends)）。字节数不明的字符（U+FFFD，代表不成字符的字节，或编码中没有的字符，如 Shift_JIS 中的 U+FFE8 到 U+FFEE）在任何行都被拒绝，因为其后文本的列不明。
- 按 UTF-8 读取的源程序从 11.1 起只能有 ASCII，注释也一样：“Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code”（11.1，B28428-03，4-30；26，GUID-E8EED541）。没有版本的 kind 也按此规则。11.1 之前（`oracle:10.2` 及更早），UTF-8 的行和其他编码一样按字节计数。但发往数据库的 SQL 语句文本含 ASCII 以外的字符、且 NLS_LANG 为 UTF8 或 AL32UTF8 时，这些版本也拒绝：10.2 及更早的手册没有这一页，Pro\*COBOL 这时发送什么未知，而 Cobaltite 拒绝未知的行为（design.md；[与数据库相同的字符集](sqlca.md#与数据库相同的字符集)，测试 `static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`）。Cobaltite 读取 Pro\*COBOL 的源程序时也按 UTF-8 的字节计列，所以只拒绝 IRECLEN 之后的文本和块中跨过某区末尾的字符。
- 项目没有给出 `format` 时，FORMAT=VARIABLE 按每个文件自己的 `sql` 和选项（包括 `--precompiler-option`）决定其格式；其他预编译器，或不含 FORMAT=VARIABLE 的选项，保持 `[source]` 的格式。
- VARIABLE 的 253 列只在“with the FORMAT=VARIABLE IRECLEN=300 options”时成立。Cobaltite 自己的 VARIABLE 格式到第 250 列为止（见 [compatibility.md](../../dialects/compatibility/README.md)），这一界限不以 Oracle 的任何页为依据：IRECLEN 更大时，第 250 列之后的文本按这一界限被拒绝。
- FORMAT 一页把其余的交给平台：“The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler.”
- 测试：`comp5_is_refused`、`format_values`、`ireclen_values` 和 `input_line_problems_by_format_and_ireclen`、`input_line_problems_by_counting`（crates/cobaltite-rules），`oracle_options`（crates/cobaltite-interp/tests/sql），`pro_cobol_format_and_ireclen` 和 `pro_cobol_line_rules_in_include_members`（apps/cobaltite-cli/tests/input.rs），`pro_cobol_format_variable`（crates/cobaltite-project）。

<a id="procobol-tab"></a>

**EXEC SQL 行中的制表符。** 它移到下一个 8 列的制表位，所以制表符后面的块与空格后面的块读法相同。`--tab-length` 可以指定其他制表位，但方言 MF 除外，它用 SOURCETABSTOP 指定。

有两种情况会在执行任何内容之前停止，因为 Micro Focus（HRCDRHCDIRCE）和 `cobc` 3.2（实测）用空格填充制表符，而没有手册说明 Pro\*COBOL 是否也这样做：

- 所有方言中，块的字面量中的制表符：到达数据库的可能是制表符，也可能是空格；
- 方言 MF 中，SOURCETABSTOP 或 NOSOURCETABSTOP 使制表位与 8 列的制表位不同的制表符。

```
line 7: not supported: a tab in a line of EXEC SQL of Pro*COBOL, in a literal or where SOURCETABSTOP gives another stop than that of 8 columns: … (USQ052 …)
```

- 字面量的处理办法：写出想要的内容，即空格或该字符，例如 `WHERE N = 'A' || CHR(9) || 'B'`。
- 其他制表位的处理办法：在块的各行中写空格。
- 如果两种情况都按编译器的读法处理，请使用 `--unspecified USQ052=unguaranteed`。程序会运行，并给出警告。此时 MF 和 GnuCOBOL 的字面量中是空格；IBM 和默认方言保留制表符。
- COPY 的副本中的块作为副本中的块拒绝，在制表符后面时也一样（[见上](#procobol-exec-sql-in-copy)）。在默认方言、IBM 和 GnuCOBOL 下，旧版 Cobaltite 找不到副本中制表符后面的块，会运行该程序。请用 `EXEC SQL INCLUDE` 引入该成员。
- 在 FIXED 格式中，被制表符移到第 72 列之后的文本不会被读取，与空格后面的文本相同。

<a id="procobol-block-area-ends"></a>

在 EXEC SQL 块中，只有三处区边界会改变 Pro\*COBOL 读到的内容：6/7、7/8 和 72/73。注释行第 7 列之后不检查，SQL 注释中跨过 72/73 的字符照常读取（[evidence.md](../../evidence/sql.md#procobol-areas-tabs-host-whenever)）。

- **11/12，A 区的末尾。** 不检查。EXEC SQL 应写在 B 区，“columns 12 through 72”（26，Coding Areas，GUID-776F3ADD；19c，2.2.4，2-10），但关于 A 区的唯一消息只管关键字从哪里开始：“PCB-00403 EXEC statement cannot begin in Area A”（Error Messages 9.2，A96525-01，p. 43-19；11.2，E17766-03，p. 108-15）。多字节字符绝不会是 EXEC 的 E，所以在哪个区读起来都一样。
- **注释行。** 块中第 7 列（按字节计）为 `*` 的行，不检查区边界，也不检查第 7 列之后的制表符：“COBOL comment lines start with an asterisk (*) in the indicator area”（26，Comments，GUID-EA15DD4C；19c，2.2.6，2-10），所以其文本全是注释。第 7 列之前的制表符会把指示区移到它的制表位。第 7 列为 `/` 的行按 SQL 文本检查，因为该页只提到星号。
- **SQL 注释。** SQL 注释中跨过 72/73 的字符照常读取：本行在字面量之外以 `--` 或 `*>` 开始的注释，或 `/* ... */` 之中，包括在块中前面某行开始的。无论 Pro\*COBOL 保留哪些字节，注释都没有意义，因为“columns 73 through 80 are ignored”（8.0.5，3-2）。只有第 8 到 72 列能开始或结束注释。字面量只能在续行上从其引号起延续到下一行（26，Continuation Lines，GUID-11119814；19c，2.2.7，2-10），Cobaltite 也这样读。END-EXEC 之后是 COBOL 文本（“END-EXEC.    -- illegal Comment”，GUID-EA15DD4C），那里不认注释。
- **仍然拒绝：** 任何行中跨过 6/7 或 7/8 的字符；在字面量中、单词中（包括 `:A--B` 这样在 `--` 之后继续的单词）或 END-EXEC 之后跨过 72/73 的字符。
- **COBOL 一侧。** Pro\*COBOL 在编译器读取源程序之前把块中的行变成注释，所以为编译器做的列检查（[源程序的编码](README.md#源程序的编码)）把固定格式块中各行跨过区边界的字符交给上面的规则。这类行只有一条规则，两个检查不会不一致。
- 测试：`pro_cobol_comment_lines_of_a_block_have_no_area_check`、`pro_cobol_multibyte_across_72_in_an_sql_comment_is_read` 和 `pro_cobol_sql_comments_over_lines_of_a_block`（crates/cobaltite-rules），`pro_cobol_comment_lines_of_a_block_are_read`（apps/cobaltite-cli/tests/input.rs，经由 `run`）。
