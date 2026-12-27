# 查找记录：Pro\*COBOL、OpenESQL、COBSQL 和 T-SQL

[English](../../evidence/sql.md) · 简体中文 · [日本語](../../ja/evidence/sql.md)

本文是英文版 [`docs/evidence/sql.md`](../../evidence/sql.md) 的翻译，以英文版为准。

属于 [查找记录](README.md)。相关：[文档目录](../README.md#文档目录)

<a id="mf-cobsql"></a>

## Micro Focus：COBSQL，由编译器运行的预编译器

手册说明了 `PREPROCESS(cobsql)` 如何与 Pro\*COBOL 配合，只留下少数几点没有说。搜索于 2026-12-21 和 2026-12-22。结论：[compatibility.md](../dialects/compatibility/README.md#cobsql-of-micro-focus)。

搜索的地方：

- `reference/micro-focus/`：Visual COBOL 和 Enterprise Developer 的所有版本（3.0 到 12.0，日文和英文）、日文 Enterprise Developer 2.1 到 2.3、Net Express 3.0 到 5.1、Server Express 2.0 到 5.1 和 Object COBOL 4.1 都有 COBSQL 的页面。参考节点的英文页面（PREPROCESS(cobsql)、COBSQL 选项、CSQL 消息）原本就在。
- 整章 COBSQL 合在一页（`BKDBDBCSQL`）的只有日文 Enterprise Developer 2.1 到 2.3。从 3.0 起这一章拆成多页，这些页没有下载过。
- docs-be.rocketsoftware.com 的 bundle `visualcobolvs_ug_120`（Visual COBOL 12.0 for Visual Studio）：2026-12-22 通过 `/api/bundle/<bundle>/page/<page>` 取得该章 13 页，保存在 `reference/micro-focus/visual-cobol-12.0-en/`（`sources.tsv`）。这些页是：COBSQL (Known Issues)、COBSQL、Setting the COBSQL Preprocessor and Compiler Directive Options、Building COBSQL Applications、Troubleshooting、Using the CP Preprocessor、Oracle Considerations、Migration and Development、Oracle 8 and Rocket COBOL、Database Access Preprocessors、Migrating Pro\*COBOL Applications to OpenESQL with ADO.NET，以及 COBSQL 的两页 SQLCA。
- Oracle：Pro\*COBOL Developer's Guide 26ai（G44201-03，附录 F.1.4 "The COBSQL Command"）、Pro\*COBOL Getting Started, Releases 9.2 and 1.8.77 for Windows（A96113-04，2-3 和 2-4）、Programmer's Guide 10.2（3-12）和 26ai（3.5，失败程序的事务会被回滚）。
- 历史：Object COBOL 4.1（1996，`fhorac.htm`，"Interface to Oracle DBMS"）已经提到 COBSQL。Server Express 2.0 的 COBSQLTYPE 有 ORACLE、SYBASE 和 INFORMIX-NEW，Server Express 4.0 SP2 增加了 ORACLE8。
- GnuCOBOL（cobc 3.2，2026-12-22 实测）：`$SET X=1` 和 `$SET CSQLT=ORA NOSEG` 在 `-std=default` 和 `-std=mf` 下都报 "syntax error, unexpected ="，什么都不编译。所以 GnuCOBOL 的 `$SET` 中的 `NAME=value` 也被拒绝。

没有说明的几点：

- `$SET` 中能否写 UNIX 示例里的 `==`（`cob -C "p(cobsql) csqlt==ora …"`）。页面只在 `cob` 命令行中写 `==`。目前拒绝。
- `$SET` 中的 Pro\*COBOL 选项与命令行和 `pcbcfg.cfg` 中的选项的先后：没有页面比较它们。
- COMP 默认转成 COMP-5 是否取决于 Pro\*COBOL 的选项 COMP5。MAKESYN 的页面没有说；KEEPCOMP 的页面提到 `comp5=yes`；CP 的页面说有 `comp5=yes` 时由 MAKESYN 转换 SQLCA。它还取决于 DECLARE_SECTION 和 MODE=ANSI，二者把转换限于 Declare Section（wsr1742952511382）；有 `comp5=yes` 时 BINARY 项也被转换（znh1742952511316）。Oracle 的指南说用 COBSQL 时 MAKESYN“自动提供”（Pro\*COBOL 26ai，F.1），与 MAKESYN 页面（fcx1742952535182）所说的默认既不设 MAKESYN 也不设 NOMAKESYN 不一致。COMP5 本身见[下文](#procobol-comp5-format)。
- 嵌套程序：Known Issues 页面拒绝它们，但同一版本的 Migration and Development 讲了如何把它们迁移到 Pro\*COBOL 8。
- 没有 CSTOP 时 Micro Focus 运行时在异常结束时做什么：没有说明（查过：CSTOP 的页面 kzt1742952534548，在 Visual COBOL 11.0 和 12.0、Enterprise Developer 11.0 和 12.0 中相同；CSTART 的页面 ozg1742952534466 和 Building COBSQL Applications 的页面 zir1742952510930）。这里不影响结论：对于“异常终止”（terminates unusually）的程序，Oracle 会回滚它没有提交的内容（Pro\*COBOL Developer's Guide 26，3.5、3.6、3.9），而这里的每种运行方式不论有没有 CSTOP 都是这样结束的。所以 CSTOP 在 Windows 上被接受，且在那里不改变任何行为（测试 `cstop_abnormal_end_rolls_back_kzt1742952534548`，[兼容性](../dialects/compatibility/README.md#cobsql-of-micro-focus)）。CSTOP 页面的 Comments 一节写着 "This directive is not available on UNIX"，没有说明 COBSQL 在 UNIX 上如何处理它，所以在 UNIX 上以及规则没有指明平台时拒绝。
- CSTART（ozg1742952534466）在 Visual COBOL 11.0 和 12.0、Enterprise Developer 11.0 和 12.0 中有相同的 Comments："This directive is not available on UNIX"，所以它和 CSTOP 一样，在 UNIX 上以及没有平台时被拒绝。其他 COBSQL 选项的页面（vso1742952352784 以及各选项的页面，同样四个版本；SQLBGP 只在 Enterprise Developer 中）都没有提到 UNIX。
- Pro\*COBOL 8 及以后拒绝的项目中，“Constants in a Value clause” 指什么（Oracle 8 and Rocket COBOL，usv1742952511467，Visual COBOL 12.0）：经过 T0448 的查找，没有手册说明（[查找记录](README.md#cobsqlconstants-in-a-value-clauset04482026-12-25)）。决定（PM，2026-12-25）：该页的拒绝全部保留，包括 copybook 之外的 78 级定义和 VALUE 子句中的常量名（cobaltite-interp 的测试 `cobsql_constant_in_value_refused`）。
  - 不是指字面量和表意常量：Oracle 的手册用 `VALUE "SCOTT"` 和 `VALUE ZERO` 初始化宿主变量（Pro\*COBOL Programmer's Guide 8.0.5，3-18 和 2-17）。
  - 按 Micro Focus 的用语来读，这一条符合 78 级条目（“The VALUE clause defines the value of constants”，t62PrCl8FDmbM3_1MLt2iA），也符合代替字面量的常量名（sCuf~87RxfV~V5EqX8y_MQ）。没有页面证实哪一种。
  - Oracle 的示例 `orathrd2.pco` 含 78 级条目、指针、EXTERNAL 项目和 Thread-Local-Storage Section（Pro\*COBOL Programmer's Guide 8.1.6，12-15；19 和 26，12.5，12-12）。它直接由 procob 预编译，而 Micro Focus 的列表说的是经过 COBSQL 的程序，所以它不解除这些拒绝。用户仍可另作决定。

<a id="procobol-the-refused-statements-in-the-manuals-on-docsoraclecom"></a>

## Pro*COBOL：docs.oracle.com 上关于拒绝语句的手册

2026-12-21 为 [input.md](../using/input/sql.md#被拒绝的-procobol-语句)中被拒绝的三条语句，以及超过一张表的子查询作为 DML 的表而检查。全部是 Oracle 在 docs.oracle.com 上的官方手册页面，没有使用其他站点。

- **名字不带引号的 `WHENEVER ... DO CALL`。**
  - Pro\*COBOL Programmer's Guide 26ai，Error Handling and Diagnostics，WHENEVER Directive：`EXEC SQL WHENEVER <condition> DO CALL <subprogram_name> [USING <param1> ...] END-EXEC`，“The action subprogram name may have to be in double quotes in the DO CALL clause of the WHENEVER directive”，示例 `WHENEVER SQLERROR DO CALL "SQL-ERROR"`。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/error-handling-and-diagnostics.html
  - Pro\*COBOL Programmer's Guide 26ai，Embedded SQL Statements and Precompiler Directives，WHENEVER 的 `subprogram_name`：“The subprogram to be executed. It may have to be inside quotes”。
  - 21c、19c（E96466-02）、12c（https://docs.oracle.com/database/121/LNPCB/pco08err.htm）、11.2（e10826）、9.2（A97385_01/a96109.pdf）的指南是同一句话。
  - Pro\*FORTRAN Supplement 21c，Error Handling and Diagnostics，WHENEVER：`EXEC SQL WHENEVER <condition> DO CALL <subroutine_name>`，示例 `DO CALL INSERR`；名字是 FORTRAN 的子程序。https://docs.oracle.com/en/database/oracle/oracle-database/21/zzfor/error-handling-and-diagnostics.html
  - Pro\*C/C++ 没有 DO CALL。
  - 没有一处说明 COBOL 中不带引号的名字是什么。
- **`RETURNING ... INTO` 中的宿主表。**
  - Pro\*COBOL Programmer's Guide 26ai，Embedded SQL，DML Returning Clause：`{RETURNING | RETURN} {expr [,expr]} INTO {:hv [[INDICATOR]:iv] [, :hv [[INDICATOR]:iv]]}`；“The returning_clause is not allowed with a subquery. It is only allowed after the VALUES clause.” 没有提到宿主表或几行。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/embedded-SQL.html
  - Pro\*COBOL Programmer's Guide 26ai，Host Tables：“You can use host tables as input variables in the INSERT, UPDATE, and DELETE statements and as output variables in the INTO clause of SELECT and FETCH statements”；“Mixing scalar host variables with host tables in the VALUES, SET, INTO, or WHERE clause is not allowed.” 没有提到 RETURNING。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/host-tables.html
  - Pro\*C/C++ Programmer's Guide 26ai，Host Arrays：关于 INSERT、UPDATE、DELETE 和 SELECT、FETCH INTO 的同一句话，以及关于混用的同一句话；没有提到 RETURNING。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/host-arrays.html
  - Pro\*C/C++ Programmer's Guide 26ai，Embedded SQL，DML Returning Clause：“Oracle Dynamic SQL Method 4 does not support the DML returning clause; but ANSI Dynamic SQL Method 4 does. Support for DML statements with a DML returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL.” https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/embedded-SQL.html
  - SQL Language Reference 26ai，INSERT，returning_clause：“When operating on multiple rows, a DML statement with the returning_clause stores values from expressions, rowids, and REFs involving the affected rows in bind arrays.” https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/INSERT.html（UPDATE 和 DELETE 相同）。
  - Oracle Call Interface Programmer's Guide，Binding and Defining in OCI，“Array Interface for DML RETURNING Statements in OCI”：是 OCI 的接口，不是 Pro\*COBOL 的。
  - 没有一处说明 `RETURNING ... INTO` 中如何使用宿主表。
- **超过一张表的子查询作为 INSERT、UPDATE 和 DELETE 的表。**
  - SQL Language Reference 26ai，Using Subqueries：“You may use subqueries in place of tables in this way as well in INSERT, UPDATE, and DELETE statements.” https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/Using-Subqueries.html
  - SQL Language Reference 26ai，CREATE VIEW，Notes on Updatable Views（key-preserved 表）；DELETE：连接视图的 DELETE 用第一个 key-preserved 表，没有时为 ORA-01752。https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/CREATE-VIEW.html https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/DELETE.html
  - Oracle Database Administrator's Guide 19c，24.1.5 DML Statements and Join Views（24.1.5.1 规则：只能一张基表；UPDATE 规则及 24.1.5.3.1 的 ORA-01779；DELETE 规则；INSERT 规则及 24.1.5.3.3 的 ORA-01776；24.1.5.2 Key-Preserved Tables）。https://docs.oracle.com/en/database/oracle/oracle-database/19/admin/managing-views-sequences-and-synonyms.html
  - 这些规则取决于数据库的键，所以该语句不被拒绝：由它的答案或数据库决定（crates/cobaltite-ir/src/sql.rs 的 not_updatable；tests/oracle/subquery.cbl）。

<a id="procobol-comp5-format"></a>
## Pro*COBOL：选项 COMP5 与 FORMAT

为 [input.md](../using/input/procobol-options.md#comp5-与-format)（台账 T0069）于 2026-12-21 和 2026-12-22 检查。

- **本地手册 `reference/oracle/`，检索 COMP5、COMP-5、FORMAT=、TERMINAL、VARIABLE、pcbcfg。**
  - Programmer's Guide 8.0.5、8.1.5、8.1.6、9.0（A89865-01）、9.2（A96109-01）、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23 和 26（PDF）以及 26 的日文 HTML：COMP5 从未出现在选项表中。各版指南只有关于 byte-swapped 平台的注（10.2 的 14-7）、“Byte-Order of Binary Data”（10.2 的 A-2；26 的 A.1.7，GUID-1DC74BAF）、byte-swapped 平台上 SQLDA 和 INTEGER 缓冲区用 COMP5（10.2 的 11-3 和 Table 11-2；26 的 GUID-BD97527B 和 GUID-55C667BD），以及从 26 起的“not supported on SPARC Solaris 64 bit”（GUID-AFBB4EE2）和“not available on SPARC Solaris 64 bit”（GUID-2A80FF01）。
  - FORMAT：8.0.5 到 10.2 为 `{ANSI | TERMINAL}`；TERMINAL 在 8.0.5 为“columns 1 through 6 are omitted, making column 7 the left-most column”（3-2），从 8.1.5 起为“can begin in column 1 (the left-most column), or column one can be the indicator area”（8.1.5，2-12；9.0、9.2 和 10.2 相同）；从 11.1 起为 `{ANSI | TERMINAL | VARIABLE}`（11.1，14-17；26，GUID-B054DAC4）；从 11.1 起有“Flexible B Area Length”（11.1，5-16；26，GUID-B871F7A4）。
  - Windows 版 Getting Started 8.1.6（A73024-01，2-3）、9.0.1（A90168-01，2-3）、9.2（A96113-01，2-3）、10.1（A96113-03）、10.2（A96113-04，2-2）以及 10.1（B13655-01）和 10.2（E05651-01，`build.htm#sthref64`）的日文版：唯一描述该选项的地方，即 `pcbcfg.cfg` 中的 `COMP-5= yes | no`，以及 YES 和 NO 的作用。8.1.6 还写了 Fujitsu COBOL 的情形（“comp5 must be set to yes”）。
  - Pro\*COBOL Supplement 1.8（A42524-1，第 1 章 Coding Area；第 4 章 SQLDA）：TERMINAL 去掉第 1 到 6 列；byte-swapped 平台上 SQLDA 用 COMP5。Programmer's Guide to the Oracle Precompilers 1.8（A42525-1，第 6 章）：COMP5 用于“on byte-swapped platforms that use MicroFocus COBOL”；`FORMAT={ANSI|TERMINAL}`。
  - 12.1 到 23 的 Release Notes：“Pro*COBOL no longer creates over 72 columns when a variable is modified by varying with comp5=yes (14708769)”（12.2 和 23，已修正的缺陷）。11.1 的 README（日文，E05740-04）中已修正的缺陷：453141，comp5=yes 时 COMP-4 没有改为 COMP-5（可见 COMP-4 也会被转换）；470161，某些平台上生成了 COMP5 而不是 COMP-5；707568，FORMAT=TERMINAL 时从第 1 列开始的行引起预编译错误；804021，format=terminal 时生成的 sql-runtime-vars 放在第 7 列而不是第 0 列。都没有说明哪些项被转换。
  - IRECLEN，2026-12-22：各版本都是 `IRECLEN=integer`，默认 80，“Cannot be entered inline”，“should not exceed the value of ORECLEN”，最大值“system-dependent”：Precompilers 1.8（A42525-1，第 6 章）、8.0.5（7-25）、9.2（14-25）、10.2（14-19）、11.1（14-20）、26（14.8.25，GUID-251BA944）；ORECLEN 默认 80（26，GUID-0CB1B401）。没有哪一页说明第 IRECLEN 列之后的文本会怎样。
- **网络，2026-12-22。**
  - Pro\*COBOL Precompiler for Windows NT and Windows 95/98, Getting Started, 8.1.5（A67993-01）第 2 章，https://docs.oracle.com/cd/A69464_01/nt_815/server.815/a67993/Output/ch2.htm ：Fujitsu 与 Micro Focus 的表相同；8.1.5 的配置文件“has the following option: comp5=yes”。选项本身没有默认值。
  - 检索含 COMP5 的 Linux 与 UNIX 版 Administrator's Reference：没有找到。一条检索结果提到 My Oracle Support note 412258.1：在 Linux x86-64 和 Solaris x86-64 的 10.2.0.1 到 10.2.0.4 上，用 COMP5 预编译会报“PCB-S-0001: CMD-LINE: Option does not exist: comp5”。该 note 需要登录，未读。
  - www.bnl.gov 上 Getting Started 8.0.4（a55974）的镜像重定向到另一主机，未跟随：它不是 Oracle 的网站。
- **FORMAT=ANSI 时的第 73 到 80 列，2026-12-22。** 只有 8.0.5 提到它们：“You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)”（Programmer's Guide 8.0.5，3-2）。8.1.5、9.2、10.2、11.2、12.2、19、23 和 26 的指南只给出 B 区为第 12 到 72 列（10.2，2-8；26，GUID-776F3ADD），对第 73 到 80 列没有说明。Cobaltite 按 8.0.5 忽略这些列，不给出提示。
- **ANSI 动态 SQL 与 `CALL "SQLADR"` 的缓冲区（T0500，2026-12-25）。** 重新通读 F.1.2，以及 F.1.1、F.1.3 和 F.1.4：它说的是 SQLLIB 读取的二进制数，并不只限于 EXEC SQL VAR，所以 TYPE 为 9、15、94 或 95 的 `PIC X(n)` 的 DATA，其长度字段也按同样的顺序。在 10.2 和 19c 的指南中重新检索了 "endian"、"byte order" 和 "length field"：它们给出了长度字段（10.2 的 4-21 和第 4 章的数据类型，11-12 的 Table 11-2 指向这些页，其注 2 为 "Include the n-byte length field"），但没有给出其字节序；只有 19c 的 4.13 "Platform Endianness Support" 谈到字节序，而且只针对 PIC N。以 COMP 项开头的 `CALL "SQLADR"` 缓冲区与 EXEC SQL VAR 有同样的未决问题，所以也是点 USQ053。
- **Method 4 的指示变量（T0632，2026-12-26）。** 10.2，11-3："For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA"；21 版的 64 位图中 SEL-DI 和 BND-DI 是 COMP-5。那里的 COMP 指示变量得到什么、预编译器是否转换它，没有页面说明：与长度字段是同一个问题，所以是同一个点 USQ053。
- **哪些项是“potential host variables”：** DECLARE_SECTION=NO 时是每个声明，YES 时是 Declare Section 中的声明。
  - DECLARE_SECTION“specifies whether or not only declarations in a Declare Section are allowed as host variables”（Programmer's Guide 26，14.8.12 和 2.3.2；10.2，14-13 和 2-14）。
  - Micro Focus 对这种转换的说法相同（Visual COBOL 12.0，wsr1742952511382），并说 BINARY 也被转换（znh1742952511316）。
  - SQLCA、ORACA、SQLDA 和 SQLCODE：无论 DECLARE_SECTION 取什么值，各页面都不能确定 YES 是否转换它们。这是点 `UDT053`；使用 COBSQL 时，CP 的页面确定 YES 使它们保持 COMP。检索了 SQLCA、SQLDA、ORACA、COMP5 和 `sqlca5`：Programmer's Guide 10.2 和 26，Windows 版 Getting Started 8.1.6 到 10.2，以及 Net Express 3.0 到 5.1、Enterprise Developer 2.1 到 2.3 Update 1（日文）和 Visual COBOL 12.0 的 COBSQL 页面。找到的有：
    - 支持转换：“All COMP data items (if they are potential host variables)”（Getting Started 10.2，2-2），以及 DECLARE_SECTION=NO 时的“all COMP, BINARY or COMP-4 data items”（wsr1742952511382）；
    - 支持转换：“Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)”（19c，F.1.2，GUID-5EBBE48C）；
    - “The SQLCA must be declared outside the Declare Section”（10.2，8-5；26，8.3.2）；
    - `sqlca5.cob`、`oraca5.cob` 和 `sqlda5.cob` 是这些文件的 COMP-5 版本（Getting Started 10.2，Table 1-2；26，1.7.1）；
    - “For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA”（10.2，11-3；26，GUID-55C667BD）；
    - “If you are using the comp5=yes Oracle directive, you must set the COBSQL directive MAKESYN to convert the COMP items in the SQLCA to COMP-5”（反对转换：Visual COBOL 12.0，cpe1742952510998；Net Express 3.0 到 5.1，`dbcsql.htm`；Enterprise Developer 2.1 到 2.3 Update 1，`BKDBDBCSQL.html`）。CP 在 Pro\*COBOL 读取源程序之前展开 SQLCA。
  - COPY 的拷贝簿中的项不被转换，因为“Copy statements are not parsed by Pro*COBOL”（26，2.2.8，GUID-0499C071）。
- **带小数位的二进制项：** 各页面不一致。宿主变量“scaled binary numbers are not supported”（10.2，Table 4-6 的注 6，4-13），但 wsr1742952511382 转换所有项。
- **都没有说明的：** NO 对 COMP-5 宿主变量做什么，不给出该选项时怎样，COMP5 能否内联给出，以及第 IRECLEN 列之后的文本会怎样。

<a id="procobol-var-length-field-byte-order"></a>

## Pro\*COBOL：EXEC SQL VAR 长度字段的字节序（T0445，2026-12-25）

为 [sql.md](../using/input/sql.md) 检索。VARCHAR、VARRAW、LONG VARCHAR 和 LONG VARRAW 的长度字段按机器的字节序；没有 COMP5=YES 时预编译器是否转换存放它的 COMP 项，没有说明（点 USQ053）；它如何处理其他形状的组，也没有说明（点 USQ054）。

- **本地手册 `reference/oracle/`，检索 "Little Endian"、"byte-swapped"、MAKESYN、COMP-5 和 "length field"。**
  - Programmer's Guide 19c，F.1.2（GUID-5EBBE48C）："MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)"。F.1.1 和 F.1.3（GUID-68A666E6、GUID-33EAECC5）用 `MAKESYN "COMP-5" = "COMP"` 构建程序。23 和 26 的指南相同；Getting Started for Windows 10.2（2-2、2-3）也一样。Programmer's Guide 10.2 没有这个附录。
  - 19c，4.1.2.11（GUID-98DB158D）、4.1.2.12（GUID-E2CC1BD7）、4.1.2.19（GUID-967EC0BE）、4.1.2.22（GUID-2B8C56B9）和 VAR（4-38、4-39）：2 或 4 字节的长度字段，VAR 的长度不包括它；LONG VARCHAR 组的例子用 `05 UC-LEN PIC S9(9) COMP`。都没有给出长度字段的字节序。
  - 19c，4.1.2.8 INTEGER（GUID-282854D2）："The order of the bytes in a word is platform-dependent."
  - Getting Started for Windows 10.2，2-2：`COMP-5=yes` 时 "All COMP data items (if they are potential host variables) are converted to COMP-5"；哪些项算这种项，见[上文](#procobol-comp5-format)。
- **其他形状的组（点 USQ054）。** 上述各页以及 10.2 的 4-35 都把 VARCHAR 组描述为长度字段后跟文本字段；都没有说明 SQLLIB 如何处理只有一个项、有三个或更多项、或第一个项不是长度字段大小的二进制项的组。
- **其他平台。** F.1.2 在 Windows（Net Express）的附录中。在 10.2、19c、23 和 26 的指南中检索 "Endian"、"byte order"、Linux 和 Solaris：只有 23 的 4.14 “Platform Endianness Support” 写了 Linux 和 Windows 是小端、Solaris 是大端，而且只针对 PIC N（选项 PICN_ENDIAN）。SQLLIB 在 Linux 上也按机器字节序读长度字段，是从 “machine format” 得出的推断。
- **都没有说明的：** 预编译器是否转换作为 VAR 宿主变量长度字段的 COMP 项；SQLLIB 如何处理其他形状的组。

<a id="openesql-odbc"></a>

## Micro Focus：通过 ODBC 的 OpenESQL

2026-12-22 为 [通过 ODBC 连接数据库](../using/input/openesql.md#通过-odbc-连接数据库) 检索：OpenESQL 怎样找到数据库、CONNECT 的各种形式、驱动错误的 SQLCODE 和 SQLSTATE、宿主变量的绑定。

- **在 `reference/micro-focus/visual-cobol-11.0-ja/` 中找到：** CONNECT（HRDBRHESQL07）、SQL/COBOL データ型マッピング（HRDBRHESQL13）、SQLCA（HRDBRHESQL15）、SQLSTATE 値（HRDBRHESQL16）、SQLCODE 値（HRDBRHESQL17），DB、DBMAN、TARGETDB、ALLOWNULLCHAR、AUTOFETCH（HRDBRHSQLO0G、0H、12、04、07），WHERECURRENT（GUID-DC52546D），DBMAN ユース ケース（GUID-0CF47CF6），COBES0201 和 COBES0208。
- **2026-12-22 下载到 `visual-cobol-11.0-ja/`**，来源 `https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/<page>`：ODBC（GUID-59EAB9A1）、ODBC ドライバーとデータ ソース名（GUID-48A46C68）、ODBC での OpenESQL の使用（GUID-B2350B0D）、OpenESQL 的データベース接続（GUID-CFEF4211）和 JDBC 的（GUID-0FF2CB36），以及数据库文件处理器的两页（GUID-40748F62、GUID-2B444A32），其中的连接字符串是 MFDBFH 用的，不是 `EXEC SQL` 用的。
- **用 `tools/mf-manuals/rocket.js` 从 bundle `visualcobolvs_ug_120` 下载到 `visual-cobol-12.0-en/`：** OpenESQL Preprocessor Options（lnp1742952472170）、DBMAN Use Case Scenarios（hib1742952472498）、Database Connections（nbj1742952474252）、ODBC 子树（ivi1742952477591，含 SQL Error Mapping rzl1742952189757）、COBOL Program Migration Support（xva1742952473999）、Database Management Systems（txg1742951277566），以及日期时间、定长字符串、游标、存储过程、数据类型映射和已知问题的页面。CONNECT（bcj1764777205979）、TARGETDB（qqt1742952490982）和数据类型映射（uie1742952528511）原来就有。
- **从 bundle `vcedmessages_rg_120` 下载到 `vcedmessages-12.0-en/`**，12.0 的 OpenESQL Messages 页（npf1769159809345）指向它：SQLSTATE Values（fne1742952527671）和 SQLCODE Values（hqm1742952528237）。猜测的十个 bundle 名（`visualcobol_msgs_120` 等）都返回 404；它的名字在 npf1769159809345 的链接里。
- **从 `enterprisedevelopereclwin_ug_120` 下载到 `enterprise-developer-12.0-en/`：** HCOSS 的 DIALECT（tko1742951800123）和 HCOPG 的 DIALECT（ogr1742952786371），以及 HCOSS（fic1742951274375）和 HCOPG（yst1742952179873）的子树。
- **驱动错误的 SQLCODE。** SQLSTATE 页面说，除 `01` 和 `IM` 以外的所有类都是 -10000：Server Express 5.1 WP2（rhesql16）、Visual COBOL 11.0（HRDBRHESQL16）和 12.0 的消息手册（fne1742952527671）。SQLCODE 页面从 Visual COBOL 8.0 起写着"database-provided SQLCODE values"（3.0 到 7.0 的 HRDBRHESQL17 列出这些值，但没有这句话），可它对 ODBC 错误给出的唯一值仍是 -10000。没有页面给出类 `IM` 的 SQLCODE，也没有页面说 ODBC 的本机错误进入 SQLCODE。
- **网络**（2026-12-22）：用"-10000"检索消息手册，找到上述 microfocus.com 和 docs.rocketsoftware.com 的页面，以及 Rocket 社区的一个帖子，它不是手册。
- **没有找到：** 选择数据库的指令或选项；没有对话框时 `CONNECT WITH PROMPT` 做什么；ODBC 诊断信息中的什么进入 `SQLERRD(1)` 和 `SQLERRD(2)`（"SQL server error number"、"SQL server severity"：12.0 的 iaf1742952518103，Server Express 5.1 WP2 的 rhesql15）；`INIT` 失败时的 SQLSTATE；`NOALLOWSERVERSELECT` 下 OpenESQL 认识哪些 `SELECT`；Oracle、Db2、SQL Server 以外数据库的操作系统认证。
- **审查时记下的矛盾与缺口（2026-12-22）：** HRDBRHSQLO0G 中 `DB` 是 ODBC DSN，而 GUID-CFEF4211 让 `INIT` 指定数据源、`DB` 指定数据库。11.0 的 `WHERECURRENT` 页面在 HTML 注释中写着"仅 Windows"，页面不显示；12.0 的 hff1742952527287 没有这一说明。"Visual COBOL 没有这个选项"的唯一依据是 Visual COBOL 12.0 的选项列表（iog1742952486558）中没有 `DIALECT`。同日又重新调查了这四点（见下）。

### 重新调查：WITH NO PROMPT、INIT 与 DB、WHERECURRENT、DIALECT、语句前缀

2026-12-22（T0131）调查，应用户要求对不明确之处扩大范围：其他版本、其他语种和网络。

- **`WITH NO PROMPT`：哪里都没有说明；`WITH PROMPT` 因平台而异。**
  - 本地 `reference/micro-focus/`：Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0（`dbembe.htm`）和 5.1 WP2（`rhesql07.htm`），Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的英文和日文（`HRDBRHESQL07`），12.0（`bcj1764777205979`）的 CONNECT 页面。语法里都有 `WITH [NO] PROMPT`，都只说明 `WITH PROMPT`。日文页面翻译的是同一句。
  - Server Express 2.0 至 4.0 的 `dbembe.htm`：“The WITH PROMPT option has no effect in a UNIX environment.” Server Express 5.1 WP2 删去了这条说明。
  - `dbesql.htm` 的 Oracle OCI 下：Net Express 5.0、5.0 WS3、5.1 WP1 和 6.0，Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2（还有日文的 `classic/dbesql.htm`）、5.0 和 5.1 WP2 写着“WITH PROMPT parameter on CONNECT statement (not available on UNIX)”。Net Express 4.0 写的是不带括号的“WITH PROMPT parameter on CONNECT statement”（审查时更正，2026-12-22）；Net Express 3.0 和 3.1 没有这个列表。
  - 本地没有页面含 `NOPROMPT`、`SQL_DRIVER_` 或 `SQLDriverConnect`。
  - docs.rocketsoftware.com 的搜索 API（`https://docs-be.rocketsoftware.com/api/search?q=<words>&page=<n>`，2026-12-22 发现；`/api/bundle` 和 `/api/bundles` 返回 404）：“CONNECT WITH NO PROMPT OpenESQL”、“SQLDriverConnect”、“NOPROMPT ODBC connection OpenESQL”只找到上述 CONNECT 页面和 OpenESQL Assistant 的页面。
  - bundle `netexpress_ug_51wrappack1_html` 没有 `rhesql07.htm`（404）。
  - 网络（英文、日文）：Microsoft 的 SQLDriverConnect 参考、Db2 CLI 和 MariaDB Connector/ODBC 说明的是 ODBC 的 `SQL_DRIVER_NOPROMPT`，不是 OpenESQL。Rocket 社区的一个帖子（2012，“sql error 19703 in connect command ...”）在示例中用了 `CONNECT TO :svr USER :usr-pass WITH NO PROMPT`，但没有解释。microfocus.com 的 `server-express/sx11/books/dbembe.htm` 返回 404；它的 Visual COBOL 4.0 页面重定向到 opentext.com 的 404。
  - Wayback Machine（`archive.org/wayback/available`、CDX）在 2026-12-22 返回“Temporarily Offline”。
  - 审查时（2026-12-22）再次调查不带 `WITH PROMPT` 的形式是否提示，没有找到答案，所以文档把它写成 Cobaltite 的决定：
    - 在 `reference/micro-focus/` 中 grep `NO PROMPT`、`NOPROMPT` 和“prompt(ed) for the connection, login, password or user”：只找到 cbl2xml 的 `-noprompt`（Server Express 4.0 SP2 的 `dixmls.htm`）和 SQL 实用程序的退出确认（Server Express 5.0 的 `rhsqup0h.htm`）。
    - Net Express 3.0 和 3.1 的 `dbesql.htm`，示例 connect.app：“Four tests which perform connects and disconnects using a variety of syntax options are run. The fifth test displays an SQL Data Sources dialog.” 该页没有说每个测试用哪种语法，示例的源代码不在 `reference/` 中。
    - Visual COBOL 11.0 的日文 HRDBRHESQL07 只翻译了关于 `WITH PROMPT` 的那一句，没有更多内容。
    - 搜索 API：“WITH PROMPT CONNECT”只找到 Server Express 5.1 WP2 的 rhesql07 和 Enterprise Developer 10.0 的 CONNECT（cne1764778501751）；“SQL_DRIVER_COMPLETE”、“ODBC driver prompt connection dialog”和“prompt connection details”找到的是 Rocket 其他产品（Vertica、Cypress、SB/XA）的页面。
    - 网络检索 `"WITH NO PROMPT" "EXEC SQL CONNECT" OpenESQL` 找到 Visual COBOL 4.0 以及 Server Express 1.1 和 2.0 的 CONNECT 页面，还有 OpenESQL Assistant 的页面 HCOMDBSASSS022（它根据当前数据源生成“a CONNECT statement”，没有说带哪个子句；`reference/` 中有 Enterprise Developer 2.3 的日文版）。microfocus.com 的 `visual-cobol/vc60/EclWin/HCOMDBSASSS022.html` 返回 301。
- **INIT 与 DB：按选项页面解决。**
  - Net Express 3.0 的 `dbesql.htm`（supportline nx30books 的 Wayback 副本），7.4 Database Connections：“the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option.”
  - `DB` 为“The name of the data source to connect to”：Net Express 3.0、3.1、4.0 和 Server Express 2.0 至 4.0 SP2 的 `dbesql.htm`，Server Express 5.1 WP2 的 `rhsqlo0g.htm`，Enterprise Developer 2.2 和 2.3 日文版的 `HRDBRHSQLO0G`。“An ODBC DSN”：VC 11.0 的 HRDBRHSQLO0G，12.0 的 njx1742952484881。
  - `INIT` 不提供名称：`INIT[={[PROT|P]}]`（12.0 的 ibk1742952485065，8.0 的 HRDBRHSQLO0P）；Db2 预处理器的 `INIT`（pev1742952501134）及其 `DB`（“the name of the database”，vlq1742952498715）是另外的选项。
  - ibk1742952485065（还有 11.0，3.0 至 11.0 的英文和日文 HRDBRHSQLO0P）的 Comments 提到的 `INIT=S` 和 `INIT=X` 是这个 Db2 `INIT` 的值：`INIT[={[PROT|P] | S | X}]`，共享模式和独占模式（11.0 和 12.0 的 pev1742952501134，3.0、10.0 和 11.0 的日文 HRDBRHDB2O10）。OpenESQL 的语法在任何版本中都没有它们：`INIT[={[PROT|P]}]`（ibk1742952485065、HRDBRHSQLO0P），`[NO]INIT`（Server Express 4.0 SP2 的 `dbesql.htm`，5.1 WP2 的 `rhsqlo0p.htm`）。
  - 搜索 API 只在概述页 Database Connections 上找到“INIT - to identify the data source name”：Enterprise Developer 8.0（GUID-CFEF4211）、Visual COBOL 9.0（bxw1743705254836）、Enterprise Developer 10.0（qek1743377705641）和 12.0（nbj1742952474252）。
- **WHERECURRENT 的“仅 Windows”：旧说明，已撤回。**
  - `reference/micro-focus/` 中的 GUID-DC52546D：这条说明在 Visual COBOL 4.0 和 Enterprise Developer 4.0（日文）中显示；在 5.0、6.0、7.0、8.0、10.0 和 11.0 的日文页面中位于 `<!-- -->` 内；9.0 的日文页面和 5.0 至 8.0 的英文页面没有。搜索 API 在 Enterprise Developer 8.0、Visual COBOL 9.0、Enterprise Developer 10.0 和 12.0 中找到它，均无说明。
  - `visualcoboleclux_ug_120` 和 `enterprisedevelopereclux_ug_120`（Linux/UNIX 上 Eclipse 版的 Visual COBOL 和 Enterprise Developer 12.0）的目录有 `WHERECURRENT`（hff1742952527287）。已用 `tools/mf-manuals/rocket.js` 下载到 `reference/micro-focus/visual-cobol-12.0-eclux-en/`，连同该手册的 CONNECT、DB、INIT 和 Database Connections。
  - 为 Linux/UNIX 手册试过的 bundle 名：`visualcoboleclipseunix_ug_{90,100,110,120}`、`visualcobolunix_ug_120`、`enterprisedevelopereclunix_ug_120`、`visualcoboleclipselinux_ug_120`、`enterpriseserverunix_ug_120` 返回 404；`visualcoboleclux_ug_120` 和 `enterprisedevelopereclux_ug_120` 返回 200；搜索 API 还显示了 `visualcoboleclipseux_ug_90`、`_100` 和 `entdeveclipseux_ug_100`。
- **DIALECT：只有 Enterprise Developer 有。**
  - SQL 编译器指令选项的总列表 iog1742952486558 在 Visual COBOL 和 Enterprise Developer 11.0、12.0 中是同一页，两者都没有 `DIALECT`。
  - Enterprise Developer 12.0 把 `DIALECT` 放在“SQL Compiler Directive Options - HCOSS”（rtw1742951807493）和“- HCOPG”（aod1742952786018）下。Visual COBOL 12.0 的 Visual Studio 版（`visualcobolvs_ug_120`）和 Linux/UNIX 的 Eclipse 版（`visualcoboleclux_ug_120`）的目录都没有；Enterprise Developer 12.0 的 Linux/UNIX 手册有 `DIALECT`（tko1742951800123）。
  - rme1742952214503（Enterprise Developer 12.0，Developer: My Application Uses DB2）：“Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server.” 已下载到 `enterprise-developer-12.0-en/`。
  - Enterprise Developer 2.2 Update 1、2.2 Update 2 和 2.3（日文，GUID-CC2FB14F）的默认值是 `DIALECT=MAINFRAME`；12.0 是 `DIALECT=NONE`。
- **语句前缀。**
  - omn1742951800388（HCOSS）：`[NOPLAN]`、`[MAINFRAME]`、`[NODIALECT]`；pul1742952785439（HCOPG）：`[MAINFRAME]`、`[NODIALECT]`。
  - yke1742951800539，Application Progression from DB2 to SQL Server，第 4 阶段，`DIALECT` 为 `NONE`：“Remove all [MAINFRAME] and [NODIALECT] statement prefixes specified for previous stages. These prefixes cause compilation errors when DIALECT is set to NONE. However, you can specify the [NOPLAN] prefix on statements of your choice.”
  - Visual COBOL 没有页面含 `NOPLAN`（本地 grep；搜索 API “NOPLAN statement prefix”只找到 Enterprise Developer 7.0、10.0 和 12.0）。
  - omn1742951800388 和 pul1742952785439 的 Dependencies：“Statement prefixes must be used in conjunction with the DIALECT compiler directive option.” omn1742951800388 关于 `[NOPLAN]`：“not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time”；它的 Example 1 还加上绑定脚本和 `ACCESS` 的存储过程。没有找到页面说这种语句的结果与不带前缀的有何不同（审查时调查，2026-12-22：上述页面、tko1742951800123、yke1742951800539）。
  - HCOPG 的 `DIALECT` 页面没有为 `NONE` 列出前缀（ogr1742952786371），qqt1742952490982 说“When using HCOPG, the TARGETDB directive is mandatory as well as DIALECT=MAINFRAME”；没有页面说 `TARGETDB` 为 PostgreSQL 时 `NONE` 适用两个 `DIALECT` 页面中的哪一个。

<a id="procobol-multibyte-columns"></a>

## Pro*COBOL：多字节字符与列、IRECLEN 和 ORECLEN

2026-12-22 为 [input.md](../using/input/procobol-options.md#procobol-ireclen) 查证（台账 T0139）。没有任何 Oracle 页面说明 Pro\*COBOL 对输入行的列（12 至 72、73 至 80）和 IRECLEN 按字节还是按字符计数，也没有页面提到制表符。Oracle 凡是为 Pro\*COBOL 的行指明单位的地方，单位都是字节。从 11.1 起指南不支持 Unicode 源代码；对其他多字节字符集它没有说什么，但 README 中修正的 bug 表明 Pro\*COBOL 在这些字符集下使用（基于 shift 的字符集、半角假名）。

- **各页的内容。**
  - 从 11.1 起：“Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code.”（Programmer's Guide 11.1，B28428-03，4-30，“Unicode Support for Pro*COBOL”；11.2 至 23 相同；26，4.10，GUID-E8EED541；日文 26：「Pro*COBOLでは、Unicodeで記述されたソース・コードをサポートしていません」）。8.0.5 至 10.2 没有。
  - Pro\*COBOL 1.7.3/1.6.9 修正的 bug 265143：“Pro*Cobol did string continuation based on columns instead of bytes, which caused problems for COBOL compilers that limit the line length to 72 *bytes* not columns.”（8.0.5 所附 Pro\*COBOL 1.8.27 的 README；10.1 的日文 README，B56292-13，相同）。这说的是生成的行：此后按字节切分。
  - Pro\*COBOL 1.8.27 与 8.0.5 修正的 bug 606918（10.1 的日文 README 中也有）：“In a multi-byte environment, the line break could have occurred between bytes of a multi-byte character, causing compile time errors.” 它让换行不落在一个字符内部，没有给出修正后的单位。
  - Pro\*COBOL 8.0.3 修正的 bug 495491：“Source lines longer than IRECLEN usually resulted in spurious errors.”；8.0.4 修正的 bug 547565：“Pro*COBOL would hang when IRECLEN was exceeded.”（Pro\*COBOL 8.0.5 的 README）。它们没有说修正后更长的行怎样处理。
  - 8.1.6 修正的 bug 706465（10.1 的日文 README）：用选项 EOL_PADDING=FALSE 可接受第 72 列之后的代码，此时 IRECLEN 必须大于这些行的长度。没有给出单位。
  - 11.1 的日文 README（E05740-04，`reference/oracle/pro-cobol-11.1-readme-ja/`）修正的 bug：652497（8.1.5），Pro\*COBOL 对基于 shift 的多字节字符集的应用生成错误代码；616759（8.1.5），名称中使用字母数字以外的多字节字符时产生虚假错误；750712（8.1.5），对含多字节字符的程序生成无效代码；1885390（9.2.0），SQL 中含日文半角假名且比最大字面量长时，Pro\*COBOL 为保存该 SQL 的填充项生成的长度不对。没有一条给出列的单位。
  - IRECLEN 和 ORECLEN：各版都是“Specifies the record length of the input file”/“of the output file”，没有单位（26，GUID-251BA944 与 GUID-0CB1B401；日文「入力ファイルのレコード長を指定します」）。“The IRECLEN and ORECLEN parameters do not have maximum values”（Administrator's Reference for Linux and UNIX 19，第 6 章，“Value of IRECLEN and ORECLEN parameters”）。
  - 编码区“can be overridden by your compiler's rules”，并且“The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler.”（26，GUID-776F3ADD 与 GUID-B054DAC4）。
- **其他产品，Pro\*C/C++ 9.2（A97269）的 COMP_CHARSET：**“It is intended for use by developers working in a multibyte client-side environment (for example, when NLS_LANG is set to a multibyte character set)”；“in the second byte of a double-byte character”的反斜杠会被转义；“The need for this feature is common when developing in a Shift-JIS environment”；“This option has no effect when NLS_LANG is set to a single-byte character set.” 该选项涉及的是生成的 C 代码。Oracle 的预编译器把源代码当作 NLS_LANG 字符集的字节来读，这是由此推断的，不是该页的原话。Pro\*COBOL 没有这样的页面。
- **查过但没有结果。**
  - Programmer's Guide 8.0.5、8.1.5、8.1.6、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26（`reference/oracle/` 中的 PDF），11.1 至 26 的日文 HTML，10.1 与 10.2 的日文 PDF：IRECLEN、ORECLEN、multibyte、multi-byte、NLS、NCHAR、PIC N、DBCS、column、character set、tab。多字节相关的页面讲的是宿主变量（NLS_LOCAL、PIC N 与 PIC G、空格填充），不是行。
  - Pro\*COBOL Supplement 1.8（A42524-1）与 Programmer's Guide to the Oracle Precompilers 1.8（A42525-1）：同上；1.8 指南中 CHAR 和 VARCHAR2 的宽度“in bytes, not characters”，指的是数据库列。
  - Release Notes 12.1 至 23，Getting Started for Windows 8.1.6 至 10.2（含 10.1 日文版）：只有示例批处理文件中的 `ireclen=132`。
  - Globalization Support Guide 19 的“Programming with Unicode”（https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html）与 `reference/oracle/dl-nls/`：没有关于预编译器源代码的内容。
  - 2026-12-22 的英文与日文网页搜索（Pro\*COBOL IRECLEN multibyte；全角 72桁 バイト；IRECLEN 漢字 シフトJIS）：只有上面这些页面，以及其他厂商的编译器手册。
  - Pro\*C/C++ 19 指南 PDF（https://docs.oracle.com/en/database/oracle/oracle-database/19/lnpcc/pro-c-c-programmers-guide.pdf）及其 globalization 页面：空响应与 404。
  - docs.oracle.com 上 10.1、10.2、11.2 的英文 README（`readmes.112/e41331`、`readmes.102/b14227`、`readmes.101/b12813`）：404；Wayback Machine 也没有。
- **页面在哪里。** 1.8.27 与 8.0.5 的 README 读自 Brookhaven 的 Oracle 8.0.5 文档镜像（https://www.sdcc.bnl.gov/phobos/Detectors/Computing/Orant/doc/relnote.805/w27.htm 与 w28.htm）；10.1 的日文 README 读自 https://docs.oracle.com/cd/E16338_01/readmes.112/b56292/procobol101_readme.htm 与 https://docs.oracle.com/cd/F25597_01/document/products/oracle10g/101/generic/B13723-07/ch09.htm；Pro\*C/C++ 9.2 读自 https://docs.oracle.com/cd/B10500_01/appdev.920/a97269/pc_10opt.htm；UNIX 参考读自 https://docs.oracle.com/en/database/oracle/oracle-database/19/unxar/using-oracle-precompilers-and-oracle-call-interface.html。
- **对 Cobaltite 的意义。**
  - 以 UTF-8 读入、含有 ASCII 以外字符的源代码，不论列怎样，都在 11.1 至 26 支持的范围之外。在那里按 UTF-8 字节计数没有任何页面依据。
  - Shift_JIS、EUC 或其他多字节字符集（`--encoding`）的源代码没有任何页面拒绝，README 表明这些字符集在使用中（652497、1885390）。Oracle 为 Pro\*COBOL 的行指明的单位是字节（265143），按推断 Pro\*C 把源代码当作 NLS_LANG 字符集的字节来读，指南把行的格式交给编译器。对输入的列和 IRECLEN 来说，这是间接的：没有页面直接这样说。
  - 制表符：各版都没有页面提到。

<a id="procobol-areas-tabs-host-whenever"></a>

## Pro*COBOL：块中的区边界、制表符、COPY 与宿主变量名、WHENEVER DO PERFORM

2026-12-22 查证（台账 T0189，在 T0194 中实施）。在 EXEC SQL 块中，A 区只关系到 EXEC 关键字从哪里开始（PCB-00403）。注释行和 SQL 注释不受第 7 列之后任何区边界的影响。Pro\*COBOL 不解析 COPY。DO PERFORM 的目标不存在时由 COBOL 编译器报告（COBCH0348）。没有哪一页说明制表符怎样计列。Cobaltite 的做法见 [input.md](../using/input/procobol-options.md#procobol-block-area-ends)。

- **找到的。**
  - Pro\*COBOL 26：GUID-776F3ADD、GUID-EA15DD4C、GUID-11119814、GUID-0499C071、GUID-1F3428EE、GUID-3B5CE55B、GUID-97E271FE、GUID-CA276F71 和 GUID-0B66770E（`reference/oracle/pro-cobol-26-programmers-guide-ja/`）。
  - Pro\*COBOL 19c E96466-02：2-9/2-10、2-12、2-17 至 2-19、4-18、8-14 至 8-17、14-6。
  - Database Error Messages 9.2 A96525-01，pp. 43-9 和 43-19，以及 11.2 E17766-03，p. 108-15：PCB-00223、PCB-00224 和 PCB-00403。8.0.5 和 10.2 也有。
  - Visual COBOL/ED Messages 12.0，COBCH0348（ovb1742952362934，经 docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/ 取得）。
  - SE 4.0 SP2 classic/emsynt.htm 和 utcsin.htm；Object COBOL Developer Suite 4.2 cyadir.htm（CHANGE-MESSAGE）。
  - Visual COBOL 12.0 for VS cpe1742952510998（CP）。
- **查过但无结果。**
  - Programmer's Guide 8.0.5、8.1.5、9.2、10.2、11.1、11.2、12.1、12.2、18、19、21、23、26（`reference/oracle/` 中 PDF 的文本）：tab、tab stop、2.2.4 以外的 area A/B、PCB-；没有关于制表符或区边界上多字节字符的内容。
  - Database Error Messages 12.1、12.2、18、19、21：没有 PCB 一章（PCB-00403 零命中）。
  - docs.oracle.com/en/error-help/db/pcb-00403/、pcb-00224、pcb-00223：404。ora-01403 返回 200，所以只是没有 PCB 代码。
  - Visual COBOL 12.0 for VS 的 COBSQL 页面（`reference/micro-focus/visual-cobol-12.0-en/` 中的 13 页）：没有制表符规则。
  - MF 消息列表：没有 0348 的严重级别。
  - 2026-12-22 的网络搜索："Pro*COBOL precompiler tab character source line column" 只找到 HP/Compaq COBOL 的制表位、Actian Ingres ESQL、Sun f77 的 tab 格式和 MF 的第 73 到 80 列。"Pro*COBOL PCB-S-00224 ambiguously referenced variable COPY copybook" 只找到 IBM 的页面。"Pro*COBOL プリコンパイル タブ 全角 コメント EXEC SQL 桁 エラー" 只找到已有的 Oracle 指南。
- **生成的代码如何指称宿主变量（2026-12-22 补充）。** Pro\*COBOL 以 `CALL "SQLADR" USING <item> IN <group> ...` 传递宿主变量，用它解析到的声明所在的组来限定。
  - Bug 634854（8.0.4/8.0.5 修正；11.1 日文 README，E05740-04，`reference/oracle/pro-cobol-11.1-readme-ja/procobol_readme.htm`；10.1 日文 README，ch09.htm）：MODE=ANSI 且声明节从 `01 EMP-REC-VARS. 10 EMP-REC.` 之下开始时，修正后为 `EMP-NAME-LEN IN EMP-NAME`，不含声明节之外的组。
  - Bug 693570（同上 README）：`01 EMP-REC` 中有 FILLER 组时生成 `TEST-NUMBER IN EMP-NUMBER IN EMP-REC`，导致编译错误。
  - Bug 631374（8.0.5 的 README，`reference/oracle/pro-cobol-1.8-8.0.5-readme/w28.htm`；11.1 日文 README）：`01 EMPNAME. 49 EMPNAME-LEN` 曾生成 `EMPNAME-LEN`，修正为 `EMPNAME-LEN IN EMPNAME`。
  - 编译器一侧："The complete set of qualifiers for a data-name must not be the same as any partial set of qualifiers for another data-name"（Object COBOL 4.1 LR 2.6.5.1，lrclan.htm；Enterprise Developer 2.1，HRLHLHCLANU045F001；Net Express 5.1 WP1 lhclan.htm）。
  - 推断，没有明文：01 级宿主变量生成时不带限定；COPY 副本文件中的组不进入限定链（GUID-0499C071）。
  - 查过但无结果：Programmer's Guide 8.0.5 至 26（生成代码中的 SQLADR、"generated code"、SQ0001、SQLCTX、qualif、IN/OF；只有 26 的 5.8.1.1 中 SQ0001 FILLER 字面量和 WHENEVER STOP 的说明）；Pro\*COBOL Supplement 1.8 ch1.htm（SQL 一侧的 `:GROUP.ITEM` 须完全限定，8.0.5 起删去）；Getting Started for Windows 10.1 和 10.2；Database Error Messages 9.2 和 11.2（PCB-00223/00224 不涉及 COBOL 作用域）；2026-12-22 网络搜索 "CALL "SQLADR" USING" "IN" Pro*COBOL generated code（只有 Oracle 指南 A58232 ch04、A96109 及其镜像）。Oracle support 需要登录，未尝试。

<a id="procobol-tab-in-sql-text"></a>

## Pro\*COBOL：EXEC SQL 行中的制表符，USQ052（T0405、T0408，2026-12-25）

Oracle 没有任何一页说明 Pro\*COBOL 如何计算制表符。手册把输入行的格式交给 COBOL 编译器，所以块中行里的制表符是点 `USQ052`（[手册未定的行为](../unspecified-behaviour.md#exec-sql-的点)）：默认拒绝；`unguaranteed` 按编译器的制表位读该行，而 Cobaltite 只知道 Micro Focus 的制表位（SOURCETABSTOP）。

- **指向编译器的说法。**
  - Coding Areas：“These guidelines for source code format can be overridden by your compiler's rules.” … “Consult your COBOL compiler documentation for your own platform to determine the actual acceptable formats for COBOL statements.”（26，2.2.4，GUID-776F3ADD；19c E96466，2.2.4，p. 2-9/2-10）。
  - FORMAT：“The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler.”（26，14.8.19，GUID-B054DAC4；19c，p. 14-20；日文版 26 相同）。8.0.5（p. 7-21）只提到各平台的 Oracle 手册。
  - 平台手册 Database Administrator's Reference 19c for Linux and UNIX，6.4.5 FORMAT Precompiler Option（GUID-455A7B49-DAE8-4C10-9AE6-FEDC578E0F1E）：TERMINAL 去掉第 1 到 6 列；没有关于制表符的内容。
- **编译器一侧。** Micro Focus 的 SOURCETABSTOP，默认每 8 列（HRCDRHCDIRCE），按字节计（◐，[micro-focus.md](micro-focus.md#mf-tab-stops-in-bytes)）。
  - 仅 COBSQL：“COBSQL supports only a SOURCETABSTOP value of 8”（CSQL-I-049；Visual COBOL 9.0 ja GUID-B8B69057-9E0A-4AFF-A4B6-D40298210748，9.0 en adh1743705326097，ED 12.0 en aqq1742952538749）。9.0 才出现；说的是 Cobaltite 拒绝的 COBSQL，不是单独的 procob，也没说由谁展开制表符。
- **检索无结果（2026-12-25，台账 T0405）。**
  - `reference/oracle`：Programmer's Guide 8.0.5、10.2、11.1、11.2、12.1、12.2、19、23 和 26（tab、tabs、white space、input lines）；日文版 HTML 11.1 到 26 与 PDF 10.1、10.2（タブ）；Getting Started for Windows 8.1.6 到 10.2；Release Notes 12.1 到 23；Precompilers 1.8 手册与 Pro\*COBOL 1.8 补充；8.0.5、10.1 ja、11.1 ja 的 README；Error Messages 11.2（除 PCB-00403 外没有关于制表符或列的 PCB 消息）；procobol-samples（没有制表符字节）。
  - 网络：docs.oracle.com 上 Database Administrator's Reference 19c 第 6 章（没有制表符）；搜索 "Pro*COBOL" "tab characters"（只有 HP COBOL、RM/COBOL、ACUCOBOL 和 Actian）及 procob 与 tab、PCB-00400、PCB-00401（只有 CSQL-I-049，Rocket 社区 KM000011842，需要登录）。
  - `reference/micro-focus`：CSQL-I-049 只在 Visual COBOL 与 Enterprise Developer 9.0 到 12.0 中；ED 2.3 到 8.0 ja、VC 3.0、5.0、8.0 ja 中都没有；VC 2.3 ja 与 2.3 Update 2 ja 没有 CSQL 页面。
  - 台账 T0412（2026-12-25）：重新检索 Micro Focus 编译器以及 Pro\*COBOL 与 Micro Focus 配合的页面：没有关于制表符的内容。

<a id="tsql"></a>

## T-SQL：COBOL 通过 OpenESQL 调用的存储过程

2026-12-22 为 [T-SQL 解释器](../using/input/interpreters.md#t-sql-解释器) 调研（台账 T0068）。尚未实现任何东西。OpenESQL 程序只通过存储过程的 `CALL` 或 `EXECSP` 接触 T-SQL，单独调用或作为游标的查询。返回的是输出参数、返回状态、结果集和消息。解释器将执行这些存储过程的主体，并像 PL/SQL 解释器那样，把其中的 SQL 语句交给数据库或答案。它面向 SQL Server 2017、2019、2022 和 2025：这是 Microsoft Learn 上 Transact-SQL 参考所覆盖的版本，也是 Visual COBOL 12.0 的 OpenESQL 测试过的版本。

- **OpenESQL 调用什么**（Visual COBOL 12.0，`reference/micro-focus/visual-cobol-12.0-en/`）：
  - `CALL` 格式 1：`[FOR :host_integer] [:result_hvar =] CALL stored_procedure_name [(parameter, ...)]`。参数是字面量、DECLARE CURSOR（"only with Oracle 8 or later"）或 `[keyword =] :param_hvar [IN | INPUT | INOUT | OUT | OUTPUT]`，INPUT 为 "(default)"。`result_hvar` 是 "A host variable to receive the procedure or function result"（iaq1742951816041）。
  - `CALL` 格式 2，`CALL function_name (parm_list) INTO :result_hvar`，用于 "A *ProCOBOL database function"（iaq1742951816041），不用于 SQL Server。
  - `EXECSP` "is an alternative to the CALL statement and provides backward compatibility with the Rocket Software Embedded SQL Toolkit for Microsoft SQL Server"。参数是字面量或 `[keyword =] :param_hvar [OUT | OUTPUT]`，`WITH RECOMPILE` "Is ignored and has no effect"（gmc1742952483983）。
  - "If a stored procedure returns one or more result sets, you must first declare it using the DECLARE CURSOR statement"，然后 OPEN 和 FETCH。SQLCODE 100 之后，`GET NEXT RESULT SET` "makes the next result set available"，并且 "If additional result sets are not available, GET NEXT RESULT SET returns an SQLCODE of 100 and sets SQLSTATE to 02000"（qez1742952484255）。还有结果集时给 0，这一点只是隐含的：页面和示例都没有明说（yiw1742952217328、qez1742952484255）。DECLARE CURSOR 接受 "A valid stored procedure call which returns a result set"（vrs1742952484075）。
  - 数组："The stored procedure "sees" one call for each "row" of parameters"（yiw1742952217328）。
  - "stored procedure calls are much less portable between data sources than other OpenESQL statements"（yiw1742952217328）。Net Express 3.0（dbesql.htm，7.12，1998）有同样的列表，含 "Return a result"，以及 "Currently OpenESQL supports only a single result set"。
  - "For this release, OpenESQL was tested with: ... SQL Server 2017, 2019, 2022, and 2025"（txg1742951277566）。
  - 用 COBOL 写的 SQL CLR 存储过程（SPDISPLAY、SQLCLRTRANS 以及 yiw1742952217328 下的其他页面）在 SQL Server 内部的 .NET 中运行。它们不是 T-SQL，不在范围内。
- **SQL Server 返回什么**（Microsoft Learn，2026-12-22 取到 `reference/microsoft/sql-server-tsql/`，见其 `sources.tsv`；页面 ID 是 URL 中的页面名）：
  - "SQL Server stored procedures have four mechanisms used to return data"：每个 SELECT 一个结果集、输出参数、游标输出参数，以及 "an integer return code"。"Output parameters and return codes are the last items returned to the client by SQL Server; they are not returned to the application until SQLMoreResults returns SQL_NO_DATA." "any Transact-SQL stored procedure that contains an output cursor parameter cannot be called by ODBC applications"（processing-stored-procedure-results，SQL Server Native Client，moniker 为 2017 和 2019）。
  - RETURN："Stored procedures can return an integer value to a calling procedure or an application"。"If a procedure tries to return a null value (for example, using RETURN @status when @status is NULL), a warning message is generated and a value of 0 is returned"（return-transact-sql）。没有页面给出这个警告带给 OpenESQL 程序的 SQLSTATE 或 SQLCODE，因此解释器拒绝它（见下面的拒绝项）。
  - 消息："PRINT statements cause the SQL statement execution to return SQL_SUCCESS_WITH_INFO, and a subsequent call to SQLGetDiagRec returns a SQLState of 01000. A RAISERROR with a severity of ten or lower behaves the same as PRINT. A RAISERROR with a severity of 11 or higher causes the execute to return SQL_ERROR, and a subsequent call to SQLGetDiagRec returns SQLState 42000."（processing-statements-that-generate-messages，SQL Server Native Client）。结合 OpenESQL 的 SQLSTATE 页面（fne1742952527671），PRINT 即 SQLCODE 1，严重级别 11 以上的 RAISERROR 即 SQLCODE -10000。
  - THROW："When THROW is used to initiate the exception, the severity is always set to 16"；其编号为 50,000 至 2,147,483,647（throw-transact-sql）。带文本的 RAISERROR 引发错误 50000，且 "Severity levels from 20 through 25 are considered fatal. If a fatal severity level is encountered, the client connection is terminated"（raiserror-transact-sql）。
  - TRY...CATCH "catches all execution errors that have a severity higher than 10 that don't close the database connection"，但不捕获同一层级的编译错误和名称解析错误。"Errors trapped by a CATCH block aren't returned to the calling application." ERROR_NUMBER、ERROR_SEVERITY、ERROR_STATE、ERROR_PROCEDURE、ERROR_LINE 和 ERROR_MESSAGE 给出错误（try-catch-transact-sql）。
  - 对数据库执行的语句的错误，驱动给出编号（SQL_DIAG_NATIVE）以及 SQL_DIAG_SS_SEVERITY、SQL_DIAG_SS_MSGSTATE、SQL_DIAG_SS_PROCNAME 和 SQL_DIAG_SS_LINE（SQL Server Native Client 的 sqlgetdiagfield）：这正是 ERROR_* 返回的内容。
  - 对 2022 和 2025 的推断：上面关于输出参数最后返回、PRINT（01000）、RAISERROR（42000）以及诊断字段的页面都是 SQL Server Native Client 的页面，只有 2017 和 2019 的版本标记。没有找到对 2022 和 2025 说明这些规则的页面，而 OpenESQL 也用这两个版本测试过（txg1742951277566）；它们在那里同样成立，是推断。
  - "A local temporary table created in a stored procedure is dropped automatically when the stored procedure is finished. The table can be referenced by any nested stored procedures executed by the stored procedure that created the table. The table can't be referenced by the process that called the stored procedure that created the table."（create-table-transact-sql）。
  - `SELECT @v = ...`："If the SELECT statement returns more than one value, the variable gets the last value that the query returns. If the SELECT statement returns no rows, the variable keeps its current value."（select-local-variable-transact-sql）。
  - EXECUTE："Exceeding the maximum of 32 nesting levels causes the complete calling chain to fail"；"A parameter isn't part of a transaction"；DEFAULT 给出参数的默认值，没有默认值时出错（execute-transact-sql）。
- **版本。**
  - Learn 上 Transact-SQL 参考的页面带有 moniker sql-server-2017、sql-server-ver15（2019）、sql-server-ver16（2022）和 sql-server-ver17（2025），较新的元素有 "Applies to" 行。
  - "To access the online documentation for SQL Server 2005 - 2014, see SQL Server previous versions documentation"，以及 "SQL Server 2014 (12.x) Transact-SQL content is only available offline"（previous-versions-sql-server）。所读页面都没有 SQL Server 2016 的 moniker。
  - 各版本新增的内容，取自该版本的 "What's new" 页面：

| 版本（`kind`） | Learn moniker | 新增的语言元素（按页面所列） |
| --- | --- | --- |
| 2017（`"sqlserver:2017"`） | sql-server-2017 | CONCAT_WS、TRANSLATE、TRIM、STRING_AGG 的 WITHIN GROUP；图表与 MATCH |
| 2019（`"sqlserver:2019"`） | sql-server-ver15 | APPROX_COUNT_DISTINCT；UTF-8 排序规则；标量 UDF 内联（不改变结果） |
| 2022（`"sqlserver:2022"`） | sql-server-ver16 | WINDOW 子句、IS [NOT] DISTINCT FROM、DATE_BUCKET、GENERATE_SERIES、FIRST_VALUE 和 LAST_VALUE 的 IGNORE/RESPECT NULLS、ISJSON、JSON_PATH_EXISTS、JSON_OBJECT、JSON_ARRAY、APPROX_PERCENTILE_CONT 和 _DISC、GREATEST、LEAST、DATETRUNC、LEFT_SHIFT、RIGHT_SHIFT、BIT_COUNT、GET_BIT、SET_BIT；已有函数的新参数：STRING_SPLIT 的 `enable_ordinal`、LTRIM 和 RTRIM 的 characters、TRIM 的 LEADING、TRAILING 和 BOTH |
| 2025（`"sqlserver:2025"`） | sql-server-ver17 | REGEXP_LIKE、_REPLACE、_SUBSTR、_INSTR、_COUNT、_MATCHES、_SPLIT_TO_TABLE；JSON_OBJECTAGG、JSON_ARRAYAGG、json 类型；无长度的 SUBSTRING；DATEADD 的 bigint；UNISTR、PRODUCT、CURRENT_DATE、EDIT_DISTANCE、EDIT_DISTANCE_SIMILARITY、JARO_WINKLER_DISTANCE 和 _SIMILARITY、BASE64_ENCODE 和 _DECODE、`\|\|`；vector 类型与函数 |

2022 的页面把 STRING_SPLIT、LTRIM、RTRIM 和 TRIM 列为新内容，但这些函数更早就有（TRIM 在 2017 一行）。它们的参考页面只把新参数标为 "SQL Server 2022 (16.x) and later"（string-split-transact-sql、ltrim-transact-sql、rtrim-transact-sql、trim-transact-sql，2026-12-22 获取）。版本限制拒绝的是这些参数，而不是函数本身。

- **怎样符合设计**（提议，见 [input.md](../using/input/interpreters.md#t-sql-解释器)）：
  - 独立的 crate `crates/cobaltite-tsql`，依据 Transact-SQL 参考和 SQL Server 的错误；不是 `cobaltite-plsql` 的一种模式。它共享嵌入式 SQL 的框架：宿主变量、SQLCA、答案。
  - `[database] tsql = "database" | "interpreter" | "mock"`，与 `plsql` 相同：这正是 [通过 ODBC 连接数据库](../using/input/openesql.md#通过-odbc-连接数据库) 留待命名的键。`"interpreter"` 需要 `kind = "sqlserver:V"`，V 为 2017、2019、2022、2025 之一；其他 V 或没有 V 时拒绝，并给出列表。
  - 主体从哪里来：程序以 `EXEC SQL` 执行的 `CREATE PROCEDURE`，与 PL/SQL 一样保存在会话中；以及描述文件中列出的 T-SQL 文件（新键 `[database] procedures`）。两者都没有的存储过程，其 `CALL` 在有 `connect` 时交给数据库，没有时拒绝。
  - 主体中的 SQL 语句（SELECT、INSERT、UPDATE、DELETE、MERGE、CREATE TABLE #t、事务）有 `connect` 时交给数据库，没有时交给答案，局部变量作为参数。没有我们自己的 SQL 引擎。
  - 解释器遵守上述页面的规则：返回状态（RETURN NULL 被拒绝，见下文）、输出参数只在最后一个结果集之后、SELECT 的结果集按顺序、PRINT 和 RAISERROR 作为诊断并带有其 SQLSTATE、TRY...CATCH 按严重级别、`SELECT @v` 保留最后一行、临时表在其存储过程结束时删除、32 层。
  - 它还为索引器提供 COBOL 程序之后存储过程的控制流和数据流（优先级 1），有无数据库都可以。
- **固定各结论的测试**（名称由实现任务决定；每个测试注明其页面）：
  - `:RC = CALL P(:A IN, :B OUT)` 把返回状态放入 RC，把输出放入 B（iaq1742951816041、return-transact-sql）。
  - `EXECSP P :A, :B OUT` 效果相同；`WITH RECOMPILE` 不改变任何东西（gmc1742952483983）。
  - `RETURN` NULL 被拒绝，消息写明 return-transact-sql 以及缺少的 SQLSTATE。
  - 在 `DECLARE C CURSOR FOR CALL P` 下，存储过程中有两个 SELECT：FETCH 到 100，`GET NEXT RESULT SET` 给 0（隐含，见上文），然后是 100 和 `02000`（yiw1742952217328、qez1742952484255）。
  - PRINT 和严重级别 10 的 RAISERROR：SQLSTATE 01000，SQLCODE 1；严重级别 16 的 RAISERROR：42000，SQLCODE -10000，错误 50000（processing-statements-that-generate-messages、fne1742952527671、raiserror-transact-sql）。
  - BEGIN TRY 中的错误转到 CATCH 块，带 ERROR_NUMBER 和 ERROR_MESSAGE；不再次引发错误的 CATCH 给程序 SQLCODE 0（try-catch-transact-sql）。
  - 对多行的 `SELECT @v = col` 保留最后一行，对零行保留旧值（select-local-variable-transact-sql）。
  - 存储过程中建立的 `#t` 在其返回后消失，嵌套的存储过程能看到它（create-table-transact-sql）。
  - 第 33 层嵌套的 EXECUTE 失败（execute-transact-sql）。
  - 在 `"sqlserver:2019"` 下使用 2022 的函数、在 `"sqlserver:2022"` 下使用 2025 的函数，均被拒绝；在 `"sqlserver:2019"` 下使用 STRING_SPLIT 的 `enable_ordinal` 也被拒绝，而不带它的 STRING_SPLIT 照常执行（各 what's new 页面、string-split-transact-sql）。
  - `tsql = "interpreter"` 时，`kind = "sqlserver"` 不带版本或 `"sqlserver:2016"` 被拒绝，并给出版本列表（previous-versions-sql-server、txg1742951277566）。
  - 同样的程序以 `tsql = "database"` 对 SQL Server 运行和用解释器运行，得到相同的 SQLCA、宿主变量和结果集。
- **一开始就拒绝的，以及原因：**
  - RETURN NULL：SQL Server 返回 0 并给出警告（return-transact-sql），但没有页面给出这个警告带给程序的 SQLSTATE 或 SQLCODE，也没有说 OpenESQL 是否报告它。
  - 游标输出参数："cannot be called by ODBC applications"（processing-stored-procedure-results）。
  - 以 `DECLARE CURSOR` 调用的存储过程的输出宿主变量：SQL Server 只在最后一个结果集之后才发送它们，而没有 OpenESQL 页面说明何时把它们放进宿主变量（yiw1742952217328 中的 SQL CLR 说明只针对 SQL CLR）。
  - THROW 之后的 SQLSTATE，以及解释器自己引发的错误（除以零、转换）之后的 SQLSTATE：没有页面给出驱动为它们给出的 SQLSTATE。SQLCODE 是 -10000，因为严重级别大于 10，类别既不是 01 也不是 IM（fne1742952527671）。PRINT 和 RAISERROR 的 SQLSTATE 是已知的（见上）。
  - 没有数据库时，解释器自己引发错误之后的 `SQLERRMC` 和 `MFSQLMESSAGETEXT`：文本以驱动放在前面的内容开头，而这只有示例可见。
  - 严重级别 20 至 25 的 RAISERROR：它会关闭连接。
  - 没有数据库时文本的比较和排序，二进制排序规则除外：结果取决于数据库的排序规则，解释器没有自己的排序规则。
  - 表变量、T-SQL 游标（主体中的 DECLARE CURSOR）、没有数据库时的动态 SQL（EXEC 字符串、sp_executesql），以及 SQL CLR 存储过程：留给以后的单元，在此之前拒绝。
  - CALL 格式 2（`INTO`）：Pro\*COBOL 的函数，不是 SQL Server 的（iaq1742951816041）。
- **检索而无结果的。**
  - Visual COBOL 12.0 关于存储过程、CALL、EXECSP、DECLARE CURSOR、GET NEXT RESULT SET、SQLCA 以及 SQLSTATE 和 SQLCODE 值的页面：没有一页说明游标 CALL 的输出参数何时到达宿主变量，也没有说明 CALL 之后 OpenESQL 在 SQLERRD(3) 中放什么。
  - Microsoft Learn：没有找到从 SQL Server 错误编号到 ODBC Driver 17 或 18 for SQL Server 的 SQLSTATE 的对照表。消息的页面是 SQL Server Native Client 的页面（moniker 只有 2017 和 2019），而 Native Client 从 SQL Server 2022 起被移除（"What's new in SQL Server 2022"，Platform）。没有 ODBC Driver for SQL Server 的页面说它给出不同的 SQLSTATE。
  - SQL Server 2014 及更早版本的归档 T-SQL 参考：只能离线获取（previous-versions-sql-server）。由于 Visual COBOL 12.0 没有对这些版本测试，没有下载。
  - 程序：本仓库的语料中没有带 `EXECSP`、`BEGIN TRY` 或 `RAISERROR` 的 OpenESQL 程序（对 `*.cbl`、`*.cob`、`*.sql` 和 `*.toml` 的 `grep`，2026-12-22）。因此程序实际使用哪些元素没有实测。上述范围依据任务说明和页面。

<a id="cobsql-comp-items"></a>

## Micro Focus COBSQL：Oracle 下的 COMP、COMP-4 和 BINARY 项

**查找于 2026-12-22（台账 T0185）。** 没有哪个页面把二进制项到 COMP-5 的转换写得足以实现：各页面对转换哪些项、哪些节、由哪个程序转换说法不一。但它们都只涉及 USAGE COMP、COMP-4 和 BINARY，所以对 COBSQL 程序的拒绝可以收窄到含这类项的程序。结论：[compatibility.md](../dialects/compatibility/README.md#cobsql-comp-items)。

- **已读，本地 `reference/`**（都已存在，没有下载）：
  - MAKESYN，fcx1742952535182（Enterprise Developer 11.0 和 12.0，英文）以及 HRDBRHCSQL09（Visual COBOL 3.0，英文）：有 MAKESYN 时转换 Declare Section 中的 COMP 和 COMP-4；既无 MAKESYN 也无 NOMAKESYN 时 “all variables in Working-Storage defined as COMP or COMP-4” 变成 COMP-5；“Default: None”。
  - KEEPCOMP，vue1742952535100（Enterprise Developer 11.0）和 GUID-180AA399（Visual COBOL 3.0）：“Maintains all COMP variables as COMP when the Oracle Pro*COBOL COMP5=yes directive is specified”；优先于 MAKESYN。
  - Migration and Development，wsr1742952511382（Visual COBOL 12.0）：DECLARE_SECTION=NO 时 “Oracle converts all COMP, BINARY or COMP-4 data items to COMP-5”；DECLARE_SECTION=YES、MODE=ANSI，或 COMP5=NO 加 MAKESYN，把转换限于 Declare Section；在 x86 上 NOMAKESYN 产生的 COMP 宿主变量 “incompatible with the native byte order expected by Oracle”。
  - Oracle Considerations，znh1742952511316（Visual COBOL 12.0）：BINARY 宿主变量按 COMP 处理，“converted to COMP-5 when the Pro*Cobol comp5=yes option is used”。
  - PREPROCESS(cobsql)，qfm1742952511753（Enterprise Developer 12.0）：只有在 END-C 和 ENDP 之间写 `comp5=yes` 的例子；没有说明 COBSQL 传给 Pro\*COBOL 哪个 COMP5 值。
  - Server Express 4.0 SP2 `dbcsql.htm`（及 `classic/dbcsql.htm`）：MAKESYN “Converts all COMP host variables to COMP-5 host variables. If neither MAKESYN nor NOMAKESYN is set (the default), all variables (not just host variables) defined as COMP or COMP-4 are converted to COMP-5”，同一页面却写 “Default: NOMAKESYN”；sqlca.cob、oraca.cob 和 sqlda.cob 含 COMP 项，comp5=yes 时由 MAKESYN 转换 SQLCA；故障排除条目 “COMP/COMP-5 Conflicts” 只说查看厂商文档。
  - Net Express 3.0 至 5.0、Server Express 2.0 和 5.1 的 `dbcsql.htm`：“if MAKESYN is not set, … all variables (not just host variables) are converted from COMP to COMP-5”，没有指明节。
  - Object COBOL 4.1 `fhorac.htm`（Oracle 7）：“If the original source has host variables defined as COMP, the Pro*Cobol option of comp5=no should be used. If comp5=yes is used when host variables are defined as COMP, COBSQL cannot process the program correctly.” 后来的手册说法相反，以后者为准。
  - Pro\*COBOL Getting Started for Windows 10.2（A96113-04，2-2）：COMP-5=yes 转换 “All COMP data items (if they are potential host variables)”；COMP-5=no “ignores COMP-5 host variables”，且 “Precompiled files generally do not run on Intel platforms”；变通办法 `MAKESYN "COMP-5" = "COMP"`。
  - Pro\*COBOL Developer's Guide 26ai（G44201-03），F.1：用 COBSQL 时 “The MAKEYSYN directive is provided automatically”；F.1.2：“MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)”，因此用 `MAKESYN "COMP-5" = "COMP"`。
- **都没有说的：** 转换是否涉及 Linkage、File、Local-Storage Section 以及 Pro\*COBOL 不打开的副本文件；由 COBSQL 还是 Pro\*COBOL 转换；未给出时 COBSQL 传哪个 COMP5 值；Server Express 4.0 SP2 页面上两个默认值哪个成立。没有页面转换 COMP-5、COMP-X 或其他用法。
- **查找无结果：** 在整个 `reference/micro-focus/`（Enterprise Developer 2.1 至 12.0、Net Express 3.0 至 5.1、Object COBOL 4.1、Server Express 2.0）中查 `comp5=yes`：只有上述页面及其副本。`reference/` 已有 Server Express 4.0 SP2 的页面，所以不需要 amc.rocketsoftware.co.jp 镜像。

<a id="procobol-cwh-prefetch-cobsql-twice"></a>

## Pro*COBOL：第 14 章的选项、CWH_SQL99、PREFETCH 的范围、同时出现在 PREPROCESS(cobsql) 和别处的选项

于 2026-12-22 为 [input.md](../using/input/procobol-options.md#procobol-的选项) 检索（台账 T0201、T0203、T0202）。所用指南为 `reference/oracle` 中的 Programmer's Guide 8.0.5 到 23 和 Developer's Guide 26（G44201-03），用 pdftotext 阅读。

- **第 14 章的选项。** 各版指南的 Table 14-2 和 26 的 14.8.1 到 14.8.60 各页。表中每个名称都在 `cobaltite_rules::oracle`（`OPTIONS`）中有决定；任何表中都没有别的名称。26 的 14.3（10.2 的 14-3，8.0.5 相同）允许缩写名称，“unless the abbreviation is ambiguous”，并允许取 YES 或 NO 的选项写 TRUE 或 FALSE、1 或 0；所查的每版指南都有这句话（`pdftotext` 8.0.5、8.1.5、8.1.6、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26，以及 Precompilers 1.8 的 `ch06.htm`），没有缺少它的版本（2026-12-22）。每个选项的版本是语法中首次出现它的指南：CHARSET_PICX 和 CHARSET_PICN 为 10.2；DB2_ARRAY、FILE_ID、IMPLICIT_SVPT、MAX_ROW_INSERT、OUTLINE、OUTLNPREFIX、PICN_ENDIAN、RUNOUTLINE、STMT_CACHE 为 11.1；CWH_SQL99 为 11.2；PLAN_ 系列为 12.1。
- **检索无结果。** HOST=COB74 除 “COB74 refers to the 1974 version” 以外改变什么（26，14.8.21；8.0.5 到 26 都没有）。PREFETCH 选项页上的最大值（各版都没有）。DBMS=NATIVE 且 MODE=ORACLE 时宿主表的截断，26 的 7.4.6 以外（没有）。
- **CWH_SQL99。** 只在 11.2 到 26 中：11.2 What's New xxvii（“By default, CWH_SQL99, is set to YES and held cursors are closed after ROLLBACK. Set CWH_SQL99 to NO for backward compatible behavior”）、Table 14-2 和 E-18 DECLARE CURSOR；26 的 Table 14-2 和 E.14。没有哪版指南有该选项的页面；Table 14-2 中没有星号，E-18 称之为 “command-line option”。11.1 及更早没有。
- **PREFETCH。** 8.0.5 中没有；8.1.3 新增（9.2，xli；8.1.5，A-2）。8.1.5 到 10.2 第 5 章有一节，写 0 到 9999（8.1.5，5-20；9.2，5-18；10.2，5-13）。从 11.1 起，在可滚动游标下另有一节写 0 到 65535（11.1，5-16；26，5.6.3），与第一节（11.1，5-13；26，5.5.9）并存；日文 11.1（pco05sql.htm）和 26（LNPCB370、LNPCB378）也是这一对。各版选项页都没有范围（8.1.5，14-36；10.2，14-26；11.1，14-29；26，14.8.50）。Pro\*C/C++ 9.2（pc_10opt.htm）写 0 到 65535，但那是另一个产品。
- **同时出现在 PREPROCESS(cobsql) 和别处的选项。** Enterprise Developer 11.0 的 qfm1742952511753 及其含 “cobsql” 的页面（55 页）；Visual COBOL 12.0 的 vpw1742952351254，只建议放在一处；Server Express 4.0 SP2（日文）、Net Express 5.0 和 Server Express 5.1 的 dbcsql.htm，规定的是 COBSQL 自己的读取顺序；Pro\*COBOL 26 的 14.3.1，规定的是各层次的顺序；一次网络检索（Visual COBOL 4.0 到 7.0 和 Enterprise Developer 4.0 的 BKDBDBCSQLS005，Oracle 9.2 和 10g 的 pco14opt）。都没有说同一选项给出两次时以哪个为准。
## OpenESQL：BEHAVIOR=UNOPTIMIZED、AUTOCOMMIT、TRANSACTION=AUTO 和 ESQLVERSION=2.0（T0234，2026-12-23）

这些选项的作用见 [input.md](../using/input/openesql.md#openesql)。下面是阅读过的页面和仍然不明的事项。

- Enterprise Developer 11.0（日文）：HRDBRHSQLO08（`BEHAVIOR`：UNOPTIMIZED "未確定カーソルの更新およびスクロールが可能"；其基本指令表只有 OPTIMIZED、MAINFRAME、JCL、ANSI 和 CICS 的列）、GUID-A6D23CA1 和 GUID-773F494B（在 UNOPTIMIZED 下 `CLOSE_ON_COMMIT` 和 `CLOSE_ON_ROLLBACK` 被忽略，游标保持打开）、HRDBRHSQLO05（`ANSI92ENTRY` 在事务结束时关闭非 HOLD 游标）、HRDBRHESQL0Y（`SET SCROLLOPTION` 需要 UNOPTIMIZED；默认 DYNAMIC，`ESQLVERSION=2.0` 时为 KEYSET，驱动程序没有 DYNAMIC 时为 FORWARD）。
- Enterprise Developer 2.3（日文）：GUID-643BE97C（"読み取り専用として明示的に指定されたデータ アクセス以外のすべてに対してスクロール可能かつ更新可能"）和 GUID-F83D3B45（UNOPTIMIZED 用于含 SET CONCURRENCY、SET SCROLLOPTION、SET CURSORTYPE 或 COMMIT 之后的 FETCH 的程序）。
- Enterprise Developer 11.0（日文）：HRDBRHSQLO06（`AUTOCOMMIT`：每条语句都提交；`SET AUTOCOMMIT` 覆盖它；`BEGIN TRANSACTION` 开始一个事务，直到下一个 COMMIT 或 ROLLBACK）、GUID-89019343（`TRANSACTION=AUTO` 相同）、HRDBRHSQLO0K（`ESQLVERSION=2.0` 设置 AUTOCOMMIT 和 CURSORCASE，以及 SET CONCURRENCY=OPTCC、SET SCROLLOPTION=KEYSET）。
- 未找到：在 UNOPTIMIZED 下声明为 `FOR READ ONLY` 的游标能否滚动（滚动它的 `FETCH` 被拒绝）；UNOPTIMIZED 之后的基本指令起什么作用（被拒绝）；ANSI92ENTRY 和 UNOPTIMIZED 谁优先（被拒绝）；自动提交模式的提交是否关闭已打开的游标（那时的 `FETCH` 需要自己的应答）。GEN-SQLCA：见下一节。

<a id="openesql-gen-sqlca"></a>

## OpenESQL：GEN-SQLCA（T0237，T0322，2026-12-23）

程序自己没有 SQLCA、SQLCODE 和 SQLSTATE 时，GEN-SQLCA 给它 `EXEC SQL INCLUDE SQLCA` 的 SQLCA。它做什么见 [input.md](../using/input/openesql.md#openesql)。程序自己声明 SQLCODE 或 SQLSTATE 时会发生什么，几本手册合起来已经说清楚（T0322）：生成的 SQLCA 把这两个字段放在程序用不到的名字下，每条 `EXEC SQL` 语句之后把它们的值复制到程序的数据项中。自 T0325 起 Cobaltite 这样执行，PICTURE 采用 Db2 的规则（测试 `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`、`gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`）。

- GUID-F3AFCCF2（Enterprise Developer 7.0 和 8.0 英文版，3.0 至 11.0 日文版；英文同文的还有 9.0 的 tlz1743705309072、10.0 的 rdc1743377755734、11.0 和 12.0 的 yez1742952524397）："Generates an SQLCA equivalent to coding an EXEC SQL INCLUDE SQLCA statement"。其 Comments：程序定义了 SQLCODE（SQLSTATE）时，"the generated copybook defines SQLCODE and ensures that SQLCODE is updated"；没有定义时，"the generated copybook defines them"；"equivalent to STDSQL(YES) on mainframe DB2 z/OS"。
- HRDBRHSQLE01（Enterprise Developer 11.0 日文版）：COBES0003，"More than one definition exists of one or more of the following fields: SQLCA, SQLCODE, or SQLSTATE"；COBES0004，不支持嵌套或多源程序。
- HRDBRHESQL15（Visual COBOL 11.0 日文版）：SQLCA 的布局，136 字节，与 Cobaltite 自带的副本相同。
- BKDBDBESQLS015（Visual COBOL 11.0 日文版）：没有 `INCLUDE SQLCA` 时编译器仍分配一个程序访问不到的 SQLCA，并把其中的 SQLCODE 和 SQLSTATE 复制到程序声明的同名数据项。
- BKDBDBDATAS003 和 BKDBDBDATAS004（SQLCODE 和 SQLSTATE 变量）：除了指向 GEN-SQLCA 的链接外没有更多内容。
- `EXEC SQL INCLUDE SQLCA` 与 GEN-SQLCA 同时使用，以及程序自己声明 SQLCA 的任何其他名字（SQLERRD、SQLWARN0 等）：页面说添加的 SQLCA "equivalent to coding an EXEC SQL INCLUDE SQLCA statement"，所以那时 SQLCA 或该名字被声明了两次（SQLCA 则是 COBES0003），也没有页面说明这些名字指哪一个。被拒绝（测试 `gen_sqlca_of_open_esql_guid_f3afccf2`）。

GEN-SQLCA 与程序自己的 SQLCODE 和 SQLSTATE（T0322）。GUID-F3AFCCF2 说与之等价的 STDSQL(YES) 由 Db2 for z/OS 描述，现已放入 `reference/ibm/`：

- Db2 12 for z/OS SQL Reference，SC27-8859-02（2017），"SQL standard language"（db2z_sqlstandardlanguage），第 334-335 页：
  - "When STDSQL(YES) is specified, the Db2 precompiler or coprocessor automatically generates an SQLCA that includes the variable name SQLCADE instead of SQLCODE and SQLSTAT instead of SQLSTATE."
  - "After each SQL statement executes, Db2 assigns status information to SQLCODE and SQLSTATE"："Db2 assigns the value in SQLCADE to SQLCODE"，"Db2 assigns the value in SQLSTAT to SQLSTATE"；两者都没有声明时，SQLCADE 赋给 SQLCODE。
  - "SQLCODE should be defined as a fullword integer and SQLSTATE should be defined as a 5-byte character string. SQLCODE and SQLSTATE cannot be part of any structure."
  - "An SQLCA must not be defined in your program, either by coding its definition manually or by using the INCLUDE SQLCA statement." INCLUDE SQLCA 被忽略并给出警告；手写的 SQLCA、SQLCADE 或 SQLSTAT 在编译时与生成的冲突。
- Db2 12 for z/OS Application Programming and SQL Guide，SC27-8845-02（2017）：
  - "Defining the SQL communications area, SQLSTATE, and SQLCODE in COBOL"（db2z_definesqlcommunicationcobol），第 323-324 页："For COBOL programs, when you specify STDSQL(YES), you must declare an SQLCODE variable. Db2 declares an SQLCA area for you in the WORKING-STORAGE SECTION." SQLCODE 声明为 "as PIC S9(9) BINARY, PIC S9(9) COMP-4, PIC S9(9) COMP-5, or PICTURE S9(9) COMP"，SQLSTATE 声明为 "as PICTURE X(5)"；"Do not declare an SQLSTATE variable as an element of a structure."
  - 第 195 页："If you specify the STDSQL(YES) precompiler option, these host variables receive the return codes, and you should not include an SQLCA in your program."
  - 表 141（db2z_descriptionprocessingoptions），第 928 页：STDSQL(YES) "indicates that the precompiled SQL statements in the source program conform to certain rules of the SQL standard"；它隐含 NOFOR。
- ibm.com/docs 上的 Db2 13 for z/OS（SSEPEK_13.0.0，同样两个主题），只通过一个做摘要的抓取工具读到：规则相同。无法下载（403）。
- 复制到程序数据项的做法与 OpenESQL 一样久。Net Express 3.0 `dbesql.htm`（OpenESQL）："if you declare either of the data items sqlcode or sqlstate separately, the COBOL Compiler generates code to copy the corresponding fields in the SQLCA to the user-defined fields after each EXEC SQL statement"。Server Express 4.0 SP2 `dbesql.htm` 有同一句，Visual COBOL 11.0 的 BKDBDBESQLS015 有同样的日文。
- Net Express 3.0 `dbedb2.htm`（DB2 ECM）：同样的复制，"provided for ANSI compatibility"。
- Net Express 3.0 `dbesql.htm` 和 BKDBDBESQLS015（注）：SQLCA、SQLCODE 和 SQLSTATE 不必声明为宿主变量。

解读：

- 名字 `SQLCODE`（`SQLSTATE`）指程序自己的数据项。生成的 SQLCA 把它的字段放在别的名字下（Db2 中是 SQLCADE、SQLSTAT），所以没有第二个定义（COBES0003）。
- 每条 `EXEC SQL` 语句之后，该数据项得到 SQLCA 字段的值：GUID-F3AFCCF2 "updated appropriately on every SQL statement"，BKDBDBESQLS015 "各 EXEC SQL 文の実行後"，Db2 "After each SQL statement executes"。
- 两者中程序没有声明的那个由生成的 SQLCA 定义（"If SQLCODE or SQLSTATE is not defined in the application, the generated copybook defines them"）。Db2 那时根本没有 SQLSTATE；对 OpenESQL 以 Micro Focus 的页面为准。
- 其他字段（SQLERRD、SQLWARN0、SQLERRM 等）是 SQLCA 的字段，与 INCLUDE SQLCA 时相同：Db2 只改名 SQLCODE 和 SQLSTATE。
- 图形和用法：没有 Micro Focus 页面说明。"等价"所指的是 Db2 的规则：SQLCODE 为 `PIC S9(9)`，用法 BINARY、COMP、COMP-4 或 COMP-5；SQLSTATE 为 `PIC X(5)`；两者都不在组项内。其他声明仍被拒绝。
- Db2 在 STDSQL(YES) 下要求的 DECLARE SECTION 不需要：Micro Focus 说这些数据项不必是宿主变量。
- 仍被拒绝：引用 SQLCADE 或 SQLSTAT（没有 Micro Focus 页面给出改名后的字段名）；GEN-SQLCA 与 `EXEC SQL INCLUDE SQLCA` 同时使用（Db2 忽略它并警告，但没有 Micro Focus 页面这样说，而 COBES0003 把第二个 SQLCA 定为错误）；程序声明的其他 SQLCA 名字（两本手册都没有提到）。
- 因此实现该复制是有根据的，适用于 01 或 77 层、具有上述 Db2 图形的 SQLCODE 和 SQLSTATE。

搜索无结果（2026-12-23）：

- ibm.com/docs，Db2 13 和 12（`/docs/api/v1/content/SSEPEK_13.0.0/...`、`/docs/en/SSEPEK_13.0.0/pdf/db2z_13_apsgbook.pdf`、`db2z_13_sqlrefbook.pdf`、主题 URL）：对 curl 返回 403，加不加浏览器头都一样。
- web.archive.org（`db2z_sqlstandardlanguage` 的 availability API 和 CDX）："Temporarily Offline"。
- public.dhe.ibm.com `ps/products/db2/info/vr{11,12,13}/pdf/en_US/db2z_<v>_{apsgbook,sqlrefbook}.pdf`：404。
- publib.boulder.ibm.com `epubs/pdf/`：`dsnsqo00`、`dsnapo00`、`dsnsqq00`、`dsnapq00`、`dsnsqp03`、`dsnapp03` 为 404。在那里除保留的两本外还找到：DB2 10（`dsnsqm00`、`dsnapm00`）、DB2 11（`dsnsqn00`、`dsnapn00`）以及 Db2 12 的 -00 和 -01 版；保留的是 Db2 12 的最新版（-02）。
- `reference/micro-focus/` 中所有版本的 Micro Focus 页面里的 `STDSQL`、`SQLCADE` 和 `SQLSTAT`：只有 GUID-F3AFCCF2 及其英文副本；SQLCADE 无处出现。
- BKDBDBDATAS003、BKDBDBDATAS004：没有关于 SQLCODE 或 SQLSTATE 图形的内容。

<a id="openesql-numbers-into-characters"></a>

## OpenESQL：给字符宿主变量的数字

没有页面说明 `PIC X` 宿主变量从数字得到什么，因此拒绝（[openesql.md](../using/input/openesql.md)）。

- Visual COBOL 12.0：SELECT INTO（ahi1742952516498）写有 "The data type and length of the host variable must be compatible with the value assigned to it"；SQL/COBOL Data Type Mappings（uie1742952528511）中数字只对应数字宿主变量。
- Visual COBOL 12.0 和 Enterprise Developer 10.0 的其他 OpenESQL 页面，查 "conversion" 和 "compatible"：没有关于把数字写成字符的内容。
- Net Express 3.0、5.0、6.0 和 Server Express 4.0 SP2 的数据类型一章（`dbdtyp.htm`），查 "convert"、"conversion" 和 "compatible"：对 OpenESQL，只有日期和时间 "are converted to character representations"；其他类型要声明 "directly onto them" 对应的宿主变量。"the database engine is able to perform some sort of conversion" 只针对 COBSQL。
- 网络，用浏览器：Bing（英文、日文、中文、`site:docs.rocketsoftware.com`）没有给出关于 OpenESQL 的页面；Yahoo! JAPAN 给出同一章的日文版；Google 和 DuckDuckGo 要求确认是人在搜索。

<a id="procobol-configuration-files"></a>

## Pro*COBOL：配置文件

指南说明了文件的名称、位置、顺序，以及每行一个选项。没有指南在这种文件中写注释，也没有说明一行中的第二个选项会怎样（[配置文件](../using/input/procobol-options.md#procobol-configuration-files)）。

- Programmer's Guide 8.0.5 至 26（26：14.3.1、14.3.2、14.4.3、14.8.8）：顺序、每行一个选项、不能嵌套。它们把 1.8 的文件称为 `pccob.cfg`。
- Precompilers 1.8 第 6 章及其 Table 6-2，以及 Getting Started for Windows 8.1.6 至 10.2（2-2 或 2-3）：`pcccob.cfg`。两者一致，因此采用。"If the file is not found, you get a warning but the precompiler continues processing"（1.8，第 6 章）。
- Developer's Guide to the Oracle Precompilers 26（`running-Oracle-precompilers.html`，Table 6-2 及其后的文字）：在多数 UNIX 系统上 `pcbcfg.cfg` "usually located in the $ORACLE_HOME/procob directory"，而 Pro\*COBOL 的 Programmer's Guide 写的是 `precomp/admin`。这里采用后者，因此从 8.0 起不读取 `procob` 中的文件；可以用 CONFIG= 指定它。
- Getting Started for Windows 8.1.6 至 10.2：附带的 `pcbcfg.cfg` 中有 `COMP-5=` 和 `include=`。
- Pro\*C/C++ 写有 "Any options entered on a line after the first option are ignored"：这是另一个预编译器，不作为 Pro\*COBOL 的证据。

<a id="procobol-include-levels"></a>

## Pro*COBOL：多个级别的 INCLUDE=

没有页面说明命令行上 INCLUDE= 的文件夹是加到配置文件的文件夹上还是取代它们，也没有说相加时按什么顺序查找（T0248，2026-12-23）。因此只有三种解读都找到同一个文件时才接受成员（[input.md](../using/input/procobol-options.md#procobol-include-option)）。

- Programmer's Guide 19c：14.7.24 INCLUDE（GUID-FEDE115B）和 2.3.3.2 Search Paths（GUID-29FE45D4）只规定了 "on the command line" 的多个 INCLUDE= 的顺序；14.3.1 规定选项值的级别（命令行高于用户和系统配置文件）；14.4.3 Configuration Files（每行 "one option, with its associated value or values"）没有提到 INCLUDE。26 相同（14.8.24）。
- Programmer's Guide 8.0.5 至 26 和 Precompilers 1.8（第 6 章）：INCLUDE 的文字相同；没有关于选项的 "accumulate"、"cumulative" 或 "multiple INCLUDE"。
- Getting Started for Windows 8.1.6、9.0、9.2、10.1、10.2（2-2 或 2-3）：`pcbcfg.cfg` 中有 `include=ORACLE_BASE\ORACLE_HOME\precomp\public`，使所附的 `.cob` 文件 "without an explicit INCLUDE= option at the command line" 即可被包含。两种解读都符合。
- Pro\*C/C++ Programmer's Guide 9.2 的 INCLUDE：另一个预编译器，有 `INCLUDE=(path_1,...)` 和 SYS_INCLUDE；不作为 Pro\*COBOL 的证据。

## Pro\*COBOL：会话的语言和地区（T0249，2026-12-23）

Cobaltite 的做法见 [input.md](../using/input/sqlca.md#会话的语言和地区)。以下是查阅过的资料和仍未解决的问题。

- Database Globalization Support Guide 19 和 23（`reference/oracle/dl-nls/setting-up-19.html`、`-23.html`）：GUID-86A29834（NLS_LANG 的组成；“If the language is not specified, then the value defaults to AMERICAN”；“If the territory is not specified, then the value is derived from the language value”；没有 `_` 时值“is parsed as a language name”），GUID-1344B558（“If the NLS_LANG parameter is not set, then the server session environment remains initialized with values of NLS_LANGUAGE, NLS_TERRITORY, and other NLS instance parameters”；9.2 和 10.2 相同），GUID-7ADAF88C（ALTER SESSION 覆盖它们），GUID-372A5104（字符集相同时不转换）。
- Database Reference 19 的 NLS_LANGUAGE（GUID-0DD64F19）和 NLS_TERRITORY（GUID-161ABCAF），23 和 26 相同：实例的值“is overridden by a client-side value if the client uses the Oracle JDBC driver or if the client is OCI-based and the NLS_LANG client setting (environment variable) is defined”。
- Database Installation Guide 19，GUID-78A71337：“Oracle JDBC maps the default locale of the Java VM ... to the Oracle Database language and territory settings”；JDBC Developer's Guide 19：NLS_LANG 对 JDBC“has no effect”。
- Oracle 的 NLS_LANG FAQ（oracle.com，faq-nls-lang）：第 5 项，`.WE8MSWIN1252` 得到 AMERICAN_AMERICA；第 4 项，`ITALIAN_.WE8MSWIN1252` 得到 ITALY；第 7 项，没有 NLS_LANG 时取 NLS_INSTANCE_PARAMETERS 的值。SQL*Plus User's Guide 19，11.2（GUID-EABC3386）：默认语言的地区为 AMERICA。
- Oracle8i NLS Guide 8.1.5（1999）：“If territory is not specified, the value defaults to America”；从 9.2 起改为“derived from the language value”，以较新的手册为准。

查找未果：

- 各语言推导出哪个地区：`setting-up-19/23.html`、`loc-appendix-A-locale-data.html`（只有语言和地区的列表，名称只含字母和空格）、Globalization Support Guide 19 的“Customizing Locale Data”（Locale Builder 不给出默认值）、8.1.5 的附录、NLS_LANG FAQ（只有 ITALIAN 到 ITALY）。因此拒绝没有地区的 NLS_LANG。
- Pro\*COBOL Programmer's Guide 19（数据类型和宿主变量）：没有说明未设置 NLS_LANG 的情况。Administrator's Reference 19 for Linux and UNIX：没有 NLS_LANG 的默认值。
- 404：`19/jjdbc/JDBC-and-globalization-support.html`、`19/nlspg/programming-in-multilingual-environment.html`、`19/lnoci/oci-globalization-support.html`、`19/nlspg/database-globalization-support-guide.pdf`、`19/ladbi/setting-language-preferences-for-client-connections.html`。
- 未查：Java locale 到 Oracle 语言和地区的映射（GDK LocaleMapper）；Cobaltite 在 CONNECT 之后自行设置会话，所以不用它。

## Pro\*COBOL：与数据库字符集相同时原样传字节（T0251，2026-12-23）

ODPI-C 可以原样传递宿主变量的字节：连接以 NLS_LANG 的字符集为编码，此后进出的每段文本都是该字符集的字节。JDBC 没有这样的办法，所以 Java 保留 [input.md](../using/input/sqlca.md#与数据库相同的字符集) 中的拒绝。oracle crate 已有相应的函数（`vendor/oracle/README.cobaltite.md`），Rust 运行时自 T0252 起使用它们。以下是查阅的内容。

- ODPI-C（odpi-c.readthedocs.io，`structs/dpiCommonCreateParams.html`）：`encoding` “Specifies the encoding to use for CHAR data ... Either an IANA or Oracle specific character set name is expected”，`nencoding` 对 NCHAR 同理；默认值为 `dpiContextCreateParams.defaultEncoding`，未设置时为 “UTF-8”（`structs/dpiContextCreateParams.html`）。oracle 0.6.3 crate（`vendor/oracle/src/context.rs`）保留默认值，所以 Cobaltite 目前以 UTF-8 连接。
- ODPI-C 中按该编码处理的文本：`dpiConn_prepareStmt` 的 SQL（“as a byte string in the encoding used for CHAR data”，`functions/dpiConn.html`）、用户名和密码、`dpiQueryInfo.name`（列名）、CHAR 值的 `dpiBytes.ptr`，以及 `dpiErrorInfo.message`，其 `encoding` “For OCI errors ... is the CHAR encoding used when the connection was created”（`structs/dpiErrorInfo.html`）。`dpiVar_setFromBytes` 按给定的字节接收（`functions/dpiVar.html`）。
- oracle 0.6.3 crate 把这些都当作 UTF-8 读取（`src/lib.rs` 和 `src/sql_value.rs` 中的 `String::from_utf8_lossy`，`src/sql_type/lob.rs` 中 CLOB 的 `str::from_utf8`），也没有设置 `encoding` 的方法。传字节需要打补丁：连接器的编码、从字节创建语句、以字节处理 CHAR 值和 CLOB、以字节取得错误消息和列名。
- 数据库的字符集要到 CONNECT 之后才知道（T0249 的会话块），而编码在 ODPI-C 连接时就已确定。因此连接必须始终采用 NLS_LANG 的字符集，与 Pro\*COBOL 的 OCI 相同；数据库字符集不同时由 Oracle 转换，而不是 Cobaltite 的转换表。
- JDBC Developer's Guide 19，4.4.3 “Class oracle.sql.CHAR”（GUID-CFA6BCB6）：“All Oracle JDBC drivers handle all character data in the Java UCS2 character set. Using the oracle.sql.CHAR does not prevent conversions between the database character set and UCS2 character set”；GUID-98B72A83：“oracle.sql.CHAR is not an exact representation of the data in Oracle format. oracle.sql.CHAR is constructed from java.lang.String”。第 19 章 “Globalization Support”：NLS_LANG “has no effect”。因此 JDBC 拿不到 CHAR 数据在数据库中的字节；只有转换为 RAW 的 SQL（UTL_RAW）可以，但那会改变语句。T0292 对数据库字符集的 CHAR 测得不同的结果（[见下](#jdbc-bytes)）。
- 测试用的 JA16SJIS 数据库：gvenzl/oracle-free（`tools/oracle-db.sh` 使用的镜像）的数据库是预先建好的，没有设置字符集的选项（其 README 中没有）。oracle/docker-images 的 `OracleDatabase/SingleInstance/dockerfiles/23.26.0/Containerfile.free` 从 download.oracle.com 的 RPM 构建 Oracle Free，其 `createDB.sh` 在 `oracle-free-26ai configure` 建库之前把 `ORACLE_CHARACTERSET`（默认 AL32UTF8）写入 `oracle-free-26ai.conf` 的 `CHARSET`。因此首次启动该镜像时加 `-e ORACLE_CHARACTERSET=JA16SJIS` 即可得到 JA16SJIS 数据库。2026-12-23（T0253）已试过：`tools/oracle-db.sh` 在 `COBALTITE_ORACLE_CHARSET=JA16SJIS` 时用提交 e8be1c6e0738 和 RPM 23.26.4（`--build-arg INSTALL_FILE_1`）构建镜像，NLS_DATABASE_PARAMETERS 中的 NLS_CHARACTERSET 是 JA16SJIS；tests/oracle-sjis 对它运行。

<a id="jdbc-bytes"></a>

## Java 中的 Pro\*COBOL：经 JDBC 传 CHAR 和 VARCHAR2 的字节（T0292，2026-12-23）

Oracle JDBC 驱动能保留字节，尽管其指南说所有字符数据都经过 UCS2。这只在 AL32UTF8 数据库上成立，在 JA16SJIS 数据库上不成立（T0293，见下）。字符集为数据库字符集的 `oracle.sql.CHAR` 按原样发送其字节，`getBytes` 和 `getCHAR` 给出列的字节。自 T0292 起，Java 运行时以这种方式发送宿主变量的字节，自 T0314 起用 `getBytes` 取得 CHAR 数据的字节；在字符集与 NLS_LANG 相同的数据库上，含这类码位的语句文本仍被拒绝（[input.md](../using/input/sqlca.md#与数据库相同的字符集)）。

- 阅读：JDBC Developer's Guide 19 和 23（`reference/oracle/jdbc-{19,23}-developers-guide/`），两版文字相同。
  - 4.4.3 “Class oracle.sql.CHAR”（GUID-CFA6BCB6）：所有驱动都以 UCS2 处理字符数据，CHAR “does not prevent conversions”；其唯一用途是 “character data in the form of raw bytes encoded in an Oracle Globalization Support character set”。
  - 第 19 章 “Globalization Support”（GUID-CE02B998）：NLS_LANG 不起作用；其他字符集需要 orai18n.jar。
  - 两处都没有说 CHAR 列的 `getBytes` 给出什么，也没有说 `setCHAR` 是否转换数据库字符集的 CHAR。
- 实测：Oracle Database Free 23.26.4（AL32UTF8 数据库），ojdbc11 23.26.2 和 23.26.4（测试 `jdbc_keeps_the_bytes_of_the_set_of_the_database`，cobaltite-cli tests/oracle.rs）：
  - `setCHAR` 传 `new CHAR(X'8790', AL32UTF8)`（不是 UTF-8 的字节）存为 87,90（DUMP）。`getBytes` 和 `getCHAR().getBytes()` 给出 X'8790'，`getString` 给出 U+FFFD U+FFFD。
  - VARCHAR2 上的 `setBytes` 绑定 RAW，数据库存为十六进制字符 `8790`。
  - 其他字符集的 CHAR 经过 UCS2：`new CHAR(X'8790', JA16SJIS)` 和 X'81E0' 都存为 U+2252（e2,89,92）；X'ED40' 和 X'FA5C' 都存为 U+7E8A；X'85' 被拒绝（ORA-17154）。没有 orai18n.jar 时 JA16SJIS 的 CHAR 被拒绝（ORA-17056）。在客户端，`new CHAR("≒", JA16SJIS)` 是 X'81E0'。
- 在 JA16SJIS 数据库上实测（T0293，`tools/oracle-db.sh` 的 1522 端口，Oracle Database Free 23.26.4，ojdbc11 23.26.4；测试 `jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6`，cobaltite-cli tests/oracle_sjis.rs）：驱动在那里不保留字节。
  - 没有 orai18n.jar 时 JA16SJIS 的 CHAR 被拒绝（ORA-17056），在该字符集的数据库上也是如此。
  - 有 orai18n.jar 时，`setCHAR` 传 JA16SJIS 的 CHAR 会经过字符转换：X'8790' 和 X'81E0' 都存为 81,e0，X'ED40' 存为 fa,5c。
  - `getBytes` 和 `getCHAR().getBytes()` 以 UTF-8 给出列（81,e0 为 X'E28992'，fa,5c 为 X'E7BA8A'），有没有 orai18n.jar 都一样，所以 Java 无法区分列中的 X'8790' 和 X'81E0'。
  - 因此 `setChars`（T0292）和用 `getBytes` 取值（T0314）只在 AL32UTF8 数据库上保留字节。采用（T0323）：Java 只认为驱动在 AL32UTF8 上保留字节（`CobolDatabase.DRIVER_KEEPS`，唯一实测的字符集）；在 JA16SJIS 数据库上按字符发送和取得文本，并拒绝会与 `run` 不同的情况，tests/oracle-sjis 的每个程序在 Java 中与 `run` 相同或被拒绝。
- 已使用（T0292）：在字符集与 NLS_LANG 相同的数据库上，Java 把字节不是 ASCII 的宿主变量文本作为这些字节的 oracle.sql.CHAR 绑定（`CobolDatabase.java` 的 `Bind.sent`、`setChars`）。其日志写出这些字节，语句文本带其码位写出，与 ODPI-C 的日志相同（`dynamic_text_with_other_codes_in_java_guid_372a5104`）。在那里仍拒绝：语句文本中的码位、PL/SQL 块中的宿主变量。
- 已使用（T0314）：CHAR、VARCHAR2 和 LONG 列、RETURNING 的文本（`getReturnResultSet`）以及块和 CALL 的 OUT 绑定变量（`CallableStatement.getBytes`）的 `getBytes`，作为 `Value.chars`；tests/oracle/samecharset-bytes.cbl 在 1521（AL32UTF8）上逐项与 `run` 比较。
- 查找语句文本的字节形式（T0314）：JDBC Developer's Guide 19 和 23（`reference/oracle/jdbc-*`，第 4 章和第 19 章）只有接收 `java.lang.String` 的 `prepareStatement` 和 `prepareCall`，并说所有驱动以 UCS2 处理字符数据（GUID-CFA6BCB6）；没有字节形式的文本，所以在字符集与 NLS_LANG 相同的数据库上，其中的码位仍被拒绝。

<a id="plane16-ja16sjis"></a>

## Pro\*COBOL：JA16SJIS 没有的字符（T0289，2026-12-23）

Oracle 把 JA16SJIS 没有的字符（包括私用平面 15 和 16 的字符）转换为替代字符 X'8148'。Cobaltite 的表也这样做，因此不再为这些平面保留拒绝。

- 先查阅：Database Globalization Support Guide 19 和 23 没有给出 JA16SJIS 的对应表（Table A-4 只列出字符集名），也没有说明补充字符如何转换到它。
- 在 Oracle AI Database 26ai Free 23.26.4（gvenzl/oracle-free:23-slim，AL32UTF8，NCHAR 为 AL16UTF16）上实测，2026-12-23：

| 字符 | `UTL_I18N.STRING_TO_RAW(UNISTR(..), 'JA16SJIS')` | `CONVERT(TO_CHAR(..), 'JA16SJIS', 'AL32UTF8')` |
| --- | --- | --- |
| U+100041（平面 16） | 8148 | 81,48 |
| U+F0000（平面 15） | 8148 | |
| U+1F600（表情符号） | 8148 | |
| U+0E01（泰文，BMP） | 8148 | |
| U+3042（对照） | 82A0 | |
| U+E000（BMP 私用区） | F040 | |

- 平面 16 字符的 `TO_CHAR` 也得到 X'8148'，所以从 AL16UTF16 经数据库字符集的转换结果相同。
- 测试：`characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104`（sql/oracle.rs）通过 JA16SJIS 的连接重复这一测量，并与 Cobaltite 的表比较。

<a id="procobol-sql-text-not-nls"></a>

## Pro\*COBOL：源代码编码不是 NLS_LANG 字符集时的 SQL 文本（T0301，2026-12-23）

Pro\*COBOL 不会把 SQL 文本从源代码的编码转换过去：Oracle 的页面认为语句使用 NLS_LANG 的客户端字符集，而 Pro\*COBOL 没有任何指定源代码编码的选项。NLS_LANG 为 UTF8 或 AL32UTF8 时，含 ASCII 以外字符的源代码不在 Pro\*COBOL 支持的范围内。其他字符集组合会怎样，没有 Pro\*COBOL 的页面说明。宿主变量按 NLS_LANG 字符集的字节对待，由 Oracle 转换。

- **Pro\*COBOL 与 Unicode。** "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code."（Programmer's Guide 11.1，B28428-03，4-30；11.2 至 23 相同；19，4.9，GUID-E8EED541；26，4.10）。日文 19：「ロケールにUTF8を設定する場合は、ASCIIコードのみを使用してソース・コードを記述する必要があります」。8.0.5 至 10.2 没有。页面说的是 "locale"，不是 NLS_LANG；UTF8 这个名字是 Oracle 的字符集名。
- **语句使用客户端字符集。** "On the client side, the statement is in the client character set, which is determined by the client character set defined in NLS_LANG, or specified in the OCIEnvNlsCreate() call, or predefined as UTF-16 in JDBC. On the server side, the statement is in the database character set."，以及 "When the SQL or PL/SQL statement is transferred from client to the database server, its character set is converted accordingly."（Database Globalization Support Guide 19，E96349-17，"NCHAR String Literal Replacement"，GUID-50BE1BB8；10.2 的 B14225-02 和 23 的页面 G43222-10 相同）。字面量（带不带前缀 N）与语句其余部分是同一字符集。
- **其他产品 Pro\*C/C++。** "Pro*C/C++ does not use the Unicode OCI API for SQL text. As a result, embedded SQL text must be encoded in the character set specified in the NLS_LANG environment variable."（Globalization Support Guide 19，"Pro*C/C++ Programming with Unicode"，GUID-302CBDBC；9.2 的 A96529-01、10.2 的 B14225-02 和 23 的页面有同一句）。9.2、10.2、19、23 的 Globalization Support Guide 都没有提到 COBOL；Pro\*COBOL 的 SQLLIB 也一样，这是推断。
- **NLS_LANG 只是标明，不做转换。** "The character set defined with the NLS_LANG parameter does NOT CHANGE your client's character set. It is used to let Oracle know what character set you are USING on the client side, so Oracle can do the proper conversion."（Oracle，NLS_LANG FAQ）。与数据库字符集相同时 "character set validation or conversion may not be performed. This can lead to corrupt data"（Globalization Support Guide 19，GUID-372A5104）。
- **宿主变量。** 4.9.7 "Working With New Options" 的表中，PIC X 的 "character set of host variables" 是 NLS_LANG；NLS_NCHAR 已设置且 CHARSET_PICX=NCHAR_CHARSET 时为 NLS_NCHAR（Programmer's Guide 19，GUID-1AEFC772）。CHARSET_PICX："the PIC X bind or define buffer is converted according to server-side Database Character Set"（19，14.7.4，GUID-580951D4；CHARSET_PICN 14.7.5，GUID-974C52A4）。没有页面把宿主变量从源代码编码转换；VALUE 字面量就是 COBOL 编译器从源代码字节得到的内容。
- **选项。** 第 14 章的选项（19：ASACC 至 XREF，含 CHARSET_PICX、CHARSET_PICN、NLS_LOCAL、PICX、PICN_ENDIAN）没有指定源代码编码的；NLS_LOCAL 讲的是多字节宿主变量的空格填充（14.7.35）。Pro\*COBOL 没有 NLS_CHAR（那是 Pro\*C 的）。
- **查过但没有结果。**
  - Programmer's Guide 8.0.5、9.2、10.2、11.1、11.2、12.1、12.2、19、26（`reference/oracle/` 中的 PDF）和日文 19 的 HTML，搜 NLS_LANG、Globalization、character set、Unicode、code page、source、convert：只有上述页面。4.8 "Globalization Support"（GUID-77DA3012）说 NLS_LANG 的字符集 "specifies the encoding scheme used for the terminal"；4.9.2（GUID-B1D97B84）只给出 N'...' 的写法。
  - Globalization Support Guide 19 "Supporting Multilingual Databases with Unicode"（https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/supporting-multilingual-databases-with-unicode.html）：没有关于预编译器的内容。
  - OCI Programmer's Guide 19 "OCI Programming Basics" 和 "Statement Functions"（`lnoci/OCI-programming-basics.html`、`lnoci/statement-functions.html`）：OCIStmtPrepare2 只给语句文本和长度，没有字符集。
  - "Programming with Unicode" 的 26 版 URL（`.../26/nlspg/programming-with-unicode.html`）返回与 23 版 URL 相同的字节。
  - 2026-12-23 的网络搜索："Pro*COBOL NLS_LANG source code character set embedded SQL text Shift-JIS" 和「Pro*COBOL ソースコード 文字コード NLS_LANG 埋込みSQL 変換 SJIS UTF8」：只有 Programmer's Guide、Micro Focus 关于 COBLANG 的页面和 NLS_LANG FAQ。My Oracle Support 需要登录，没有尝试。
- **页面位置。** 保存在 `reference/oracle/dl-nls/`：`programming-with-unicode-19.html`、`-23.html`、`-10.2.htm`、`-9.2.htm` 和 `faq-nls-lang.html`（来自 https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html、23 的同一地址、https://docs.oracle.com/cd/B19306_01/server.102/b14225/ch7progrunicode.htm、https://docs.oracle.com/cd/B10501_01/server.920/a96529/ch6.htm 和 https://www.oracle.com/database/technologies/faq-nls-lang.html）。
- **对 Cobaltite 的意义。**
  - 不要把 SQL 文本从源代码编码转换成 NLS_LANG 字符集：没有页面这样做。
  - NLS_LANG 为 UTF8 或 AL32UTF8，而来自另一编码源代码的语句含 ASCII 以外的字符：拒绝，引用 GUID-E8EED541（及 GUID-302CBDBC）。
  - 其他组合（例如 EUC 源代码与 NLS_LANG JA16SJIS）：语句被当作 NLS_LANG 字符集的字节（GUID-50BE1BB8），所以把源代码字节标为该字符集发送是页面所描述的；但在该字符集中无效的文本，哪里都没有描述。两个字符集不同时拒绝非 ASCII 的语句文本，是稳妥的解读。
  - 宿主变量：字节原样传递，标为 NLS_LANG 字符集（GUID-1AEFC772），与 T0251 相同。

<a id="procobol-orasfnmc-bytes"></a>

## Pro\*COBOL：ORASFNMC 中文件名的字节（T0319，2026-12-23）

没有任何 Pro\*COBOL 页面说明 ORASFNMC 以哪些字节保存文件名。Cobaltite 取文件名在源程序编码中的字节（与字面量相同），在字符之前截断；字符没有码位或有多个码位时，字段标为无法得知（[input.md](../using/input/sqlca.md#oraca)）。

- **手册的说法。**「This string field holds the filename. At most, the first 70 characters are stored.」，ORASFNML「holds the length of the filename stored in ORASFNMC」（Programmer's Guide 19，E96466-02，8.4.5.9，8-23）；Figure 8-3（8-20）中为 PIC X(70)。日文版 19（F16159-02，`error-handling-and-diagnostics.html`）：「先頭から最長70文字分が保存されます」。
- **为什么不是 NLS_LANG。** 这是预编译的文件的名字，SQLLIB 填写 ORACA 时只有生成的程序含有它；不涉及数据库的数据，也没有页面把程序自己的数据转换为 NLS_LANG。
- **查过但没有结果。** Programmer's Guide 19（英文 PDF 和日文 HTML）：「ORASFNM」「filename」「file name」「INAME」「NLS_LANG」；没有提到保存这个名字的生成代码及其编码。

<a id="ja16sjis-round-trip"></a>

## Pro\*COBOL：Shift-JIS 各表不一致的 JA16SJIS 编码，以及不是字符的字节（T0328，2026-12-23）

数据库为 JA16SJIS、NLS_LANG 也为 JA16SJIS 时，Oracle 原样保存每个字节，连不是字符的字节也一样，`run` 和编译后的程序也如此；Java 拿到的是服务器转换成 UTF-8 的结果，所以拒绝无法知道的值，但看不到文本末尾被丢掉的首字节。

- 先查的是 Database Globalization Support Guide 19（E96349-17），已保存到 `reference/oracle/dl-nls/`：
  - 表 A-4 "Recommended ASCII Database Character Sets"（GUID-9529D1B5）：JA16SJIS 是 "Shift-JIS 16-bit Japanese"，MB、ASCII、UDC；JA16SJISTILDE 是 "The same as JA16SJIS except for the way that the wave dash and the tilde are mapped to and from Unicode"。23 版的指南相同。
  - 附录 A 的 "Character Sets"（GUID-344E34CA）："Oracle Database does not document individual code page layouts"，字符集合与码位要看 Oracle Locale Builder。所以 X'815F'、X'817C'、X'8191'、X'8192'、X'81CA' 的映射不在任何指南里，是实测的（`sql/nls.rs`，T0251）。
  - "Character Sets with User-Defined Characters"（GUID-EB114CE0）：Shift-JIS 为用户定义字符保留 1880 个码位，X'F040' 到 X'F9FC'（表 12-1），JA16SJIS 有 1880 个（表 12-2）；"User-Defined Character Cross-References Between Character Sets"（GUID-F40ADCD2）："the Shift-JIS UDC value F040 and the IBM Host UDC value 6941 are mapped to the same Unicode PUA value E000"。
  - "Data Conversion for Thin Drivers" 的表 7-6（Programming with Unicode，GUID-B53EF51C）：数据库字符集不是 US7ASCII、WE8ISO8859P1、WE8DEC、WE8MSWIN1252 时，CHAR 数据 "conversion between the UTF-16 encoding of a Java string and UTF-8 happens in the thin driver. Then, conversion between UTF-8 and the database character set happens in the database server."
- 在 JA16SJIS 的 Oracle AI Database Free 23.26.4（`tools/oracle-db.sh` 的 1522 端口）上实测，每个编码分别用 `UTL_RAW.CAST_TO_VARCHAR2` 和宿主变量写入，再取回（tests/oracle-sjis 的 `round-*`、`invalid-*`）：

| 字节 | 保存 | `run`、编译 | JDBC getString | Java |
| --- | --- | --- | --- | --- |
| 8160 815F 817C 8191 8192 | 相同 | 相同 | U+301C U+FF3C U+FF0D U+FFE0 U+FFE1 | 相同字节 |
| F040 F9FC | 相同 | 相同 | U+E000 U+E757 | 相同字节 |
| 81CA | 81CA | 81CA | U+FFE2 | 拒绝：还有 X'EEF9'、X'FA54' |
| 8540 | 8540 | 8540 | U+FFFD U+0040 | 拒绝 |
| 81AD | 81AD | 81AD | U+FFFD | 拒绝 |
| 8220 | 8220；从宿主变量写入为 82，空格被去掉（PICX=VARCHAR2） | 相同 | U+FFFD | 拒绝 |
| EAA7 | EAA7 | EAA7 | U+4953 | 拒绝 |
| 4182 | 4182 | 4182 | U+0041 | X'4120'：尚未支持 |
| 82 | 82 | 82 | NULL | 尚未支持 |

- JDBC 拿到的字符与 `sql/nls.rs` 用 UTL_I18N 取得的一致：测过的编码中，CP932 与 JA16SJIS 只有 X'8160' 不同。
- 缺陷：服务器转换成 UTF-8 时丢掉文本末尾的 JA16SJIS 首字节，单独一个时给出 NULL，Java 从拿到的值里看不出来；上表的 Java 列是 T0328 时的情况。现在查询从服务器取得所存的字节（T0337），宿主变量的文本作为 `UTL_RAW.CAST_TO_VARCHAR2` 中的 RAW 发送（T0350），所以 `invalid-*` 在 Java 中与 `run` 相同，tests/oracle_sjis.rs 的 `JAVA_NOT_YET` 为空。RETURNING 和块在宿主变量中返回的值也按其字节取得（DUMP、UTL_RAW.CAST_TO_RAW，T0353）；包装够不到的 LONG 列、游标变量的列、块返回的宿主表和带文本的 CALL 被拒绝，因为驱动只按字符给出它们（[java.md](../translation/java.md)）。
- 测试：`two_codes_of_one_character_in_ja16sjis` 和 `jdbc_gets_what_the_server_converts_guid_b53ef51c`（apps/cobaltite-cli tests/oracle_sjis.rs）。

<a id="jdbc-stored-bytes-ja16sjis"></a>

## Java 中的 Pro\*COBOL：在 JA16SJIS 数据库上用 JDBC 取得 CHAR 数据的存储字节（T0334，2026-12-23）

thin 驱动没有任何设置能在 JA16SJIS 数据库上取得 CHAR 数据的存储字节。服务器可以给出：在查询的每个 CHAR、VARCHAR2 列外加 `UTL_RAW.CAST_TO_RAW`，就能得到全部存储字节，包括 X'4182'、X'82' 和 X'8790'。

- 查过 Oracle Database JDBC Developer's Guide 19：
  - 21.2.3 "About Defining Column Types" 的表 21-1（GUID-4E1011BD）：CHAR、VARCHAR2 列只能定义为 CHAR 或 VARCHAR，不能定义为二进制类型。`defineColumnType` 自 12.1 起已废弃。
  - 19 "Globalization Support"（GUID-CE02B998）和 4.4.3 "Class oracle.sql.CHAR"（GUID-CFA6BCB6），已在 `reference/oracle/jdbc-19-developers-guide/`：没有设定客户端字符集的属性。
  - `oracle.jdbc.OracleConnection` 的 Javadoc（19 和 23）：没有文档记载的客户端字符集属性。该类有属性 `JDBCDriverCharSetId`，但 Javadoc 里没有它。
- 查过服务器端：PL/SQL Packages and Types Reference 19 的 UTL_RAW "CAST_TO_RAW Function"（GUID-E837A246）："The data itself is not modified in any way, but its datatype is recast to a RAW datatype"。另有 SQL Language Reference 19：
  - DUMP（GUID-A05793C9）：`start_position` 和 `length` 选取内部表示的字节。
  - SUBSTR（GUID-C8A20B57）：SUBSTRB 按字节计数。
  - SELECT（GUID-CFA006CA）：带列别名列表的 `subquery_factoring_clause`。
- 在 JA16SJIS 的 Oracle AI Database Free 23.26.4（1522 端口）上，用 ojdbc11 23.26.4，不带和带 orai18n.jar 各测一次：

| 方式 | X'4182' | X'82' | X'8790' |
| --- | --- | --- | --- |
| getBytes、getBinaryStream、getAsciiStream | 41 | NULL | E28992（UTF-8） |
| defineColumnType VARBINARY、BINARY、RAW | 41 | NULL | E28992 |
| 属性 `JDBCDriverCharSetId=832` | 没有 orai18n.jar 时 ORA-17056；有时 41 | | |
| `UTL_RAW.CAST_TO_RAW(col)` | 4182 | 82 | 8790 |
| `UTL_I18N.STRING_TO_RAW(col)`、`DUMP(col, 16)` | 4182 | 82 | 8790 |

- 服务器端方式的限制（实测）：
  - SQL 中 RAW 最多 2000 字节：更长的值做 CAST_TO_RAW 得 ORA-06502，对它做 UTL_RAW.SUBSTR 也一样。
  - SUBSTRB 把两端被切开的半个字符变成空格，所以不能用它分段：跨第 2000 字节的 X'8790' 取回时两半都变成 X'20'。
  - `DUMP(col, 16, start, length)` 给出准确的字节。它的文本在 3996 个字符处被静默截断，所以每次最多约 1300 字节。起点超过末尾时为 NULL。
  - CHAR 列带着尾部空格返回，NULL 仍是 NULL，NUMBER 变成它的文本。
- 列未知的查询可以包装成 `WITH W (C1, …, Cn) AS (<query>) SELECT …, UTL_RAW.CAST_TO_RAW(Ci), … FROM W`。列在执行前由 `getMetaData` 得到，运行时对 DATE 和 RAW 已经这样做。实测：
  - 同名的两列、`SELECT *`、查询自带的 WITH、UNION ALL、ORDER BY（行保持顺序）、FETCH FIRST 和绑定变量都可以。
  - FOR UPDATE 放在 WITH 里面得 ORA-00907，放在外层查询之后可以。
- 包装的更多情况，T0337 的探针在两个数据库（端口 1521 和 1522）上实测，2026-12-23：
  - 外层查询之后的 FOR UPDATE OF 表的列得 ORA-00904；OF 其别名（Ci）可以。NOWAIT、SKIP LOCKED，以及 WITH 内的 ORDER BY 加外层的 FOR UPDATE 都可以。
  - LONG 列可以通过 WITH。WITH 中的 CURSOR 表达式得 ORA-22902。
  - NULL 的 DUMP 是文本 `NULL`；字节为小写十六进制，没有前导零（`Typ=1 Len=2: a,41`）。
  - `getPrecision` 对 VARCHAR2(10 BYTE) 和 VARCHAR2(10 CHAR) 都给出 10，所以不能由它得知列的字节数。
  - 由 tests/oracle-sjis 的 `raw-long`、`raw-cursor`、`raw-dynamic` 和 `raw-forupdate` 固定；`raw-forupdate` 从第二个连接用 NOWAIT 检查 `run` 中连接的 FOR UPDATE OF 锁定哪些行，Java 拒绝它。
- 块、RETURNING 和发送（实测）：
  - `RETURNING UTL_RAW.CAST_TO_RAW(col) INTO ?` 能得到字节；块内的 CAST_TO_RAW 也可以。
  - 把 VARCHAR2 的 OUT 绑定注册为 VARBINARY 时按十六进制解读（ORA-06502）。
  - 用 `setBytes` 发给 `UTL_RAW.CAST_TO_VARCHAR2(?)` 的字节原样保存：X'8790'、X'4182' 和 X'82'。
- 测试：`jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246`（apps/cobaltite-cli tests/oracle_sjis.rs，探针 tests/jdbc/SjisRaw.java）。自 T0337 起，Java 运行时对查询的 CHAR 和 VARCHAR2 列采用这一方式（`CobolDatabase.raw`）。

<a id="ja16sjis-first-byte"></a>

## Pro\*COBOL：缺少第二个字节的 JA16SJIS 首字节（T0335，2026-12-23）

对没有第二个字节的 JA16SJIS 首字节，Oracle 对全部 55 个首字节按同一条规则转换：后面跟着不能跟随它的字节时两个字节合成一个 U+FFFD，在文本末尾时被丢弃，单独一个时文本为 NULL。`sql/nls.rs` 照此处理，但拒绝单独的首字节和末尾空格之前的首字节。

- 先查过的：Database Globalization Support Guide 19 没有说明多字节字符集中不是字符的字节，而且 Oracle "does not document individual code page layouts"（GUID-344E34CA）。`sql/nls.rs` 的对应关系是用 UTL_I18N 取得的（T0251），它对末尾的首字节报错，所以原来作为"未知"拒绝。
- T0328 在 JA16SJIS 数据库上实测了服务器为 JDBC thin 驱动转换成 UTF-8 的结果（Table 7-6，GUID-B53EF51C）：X'4182' 为 A，X'82' 为 NULL，X'8220' 为一个 U+FFFD（[上文](#ja16sjis-round-trip)）。
- 这里实测的是 Pro\*COBOL 得到的结果：NLS_LANG 为 JA16SJIS 的 OCI 把宿主变量发给 AL32UTF8 的 Oracle AI Database Free 23.26.4（`tools/oracle-db.sh` 的端口 1521），用 RAWTOHEX 读出保存的字节（tests/oracle 的 `sjisend`、`sjislead`、`sjiscut`）：

| 宿主变量的字节 | 保存的结果 | 范围 |
| --- | --- | --- |
| X'41' 加首字节 | 41 | 全部 55 个首字节 |
| 首字节、X'00' 到 X'3F'、X'7F'、X'FD' 到 X'FF' 中的一个字节，再加 A | EFBFBD41 | 全部 3740 个（55 × 68） |
| 本身不是字符的 X'85'、X'86'、X'EB'、X'EC' 或 X'EF'，这样的字节，再加 A | EFBFBD、该字节（X'FD' 到 X'FF' 为 EFBFBD）、41 | 全部 340 个 |
| `PIC X(1)` 中的 X'82' | NULL | |
| `PIC X(2)` 中的 X'8220' | NULL：先去掉空格（PICX=VARCHAR2，10.2，14-25），再丢弃 X'82' | |
| X'82A082' | E38182 | 从 PL/SQL 块发送时也一样 |

- `sql/nls.rs` 拒绝以下情况，消息中写明这些实测：单独的首字节，NLS_LANG 字符集的数据库会保留它（GUID-372A5104），而它前面没有字符可以说明哪些字节会变；以及末尾空格之前的首字节，因为 Pro\*COBOL 发送前先去掉 `PIC X` 的空格，而 Cobaltite 先读出字符（sql.rs 的 `host_text`），两条规则合起来会在 Oracle 为 NULL 的地方得到 U+FFFD。
- T0453（2026-12-25）：在发送空格的地方，不再拒绝空格之前的首字节。CHARF、VARCHAR（长度以内）和 LONG 会发送空格（Pro\*COBOL Programmer's Guide 10.2，4-23，14-25），Oracle 把首字节与第一个空格一起转换成 U+FFFD，与其他不能跟在它后面的字节相同：CHARF 的 `PIC X(2)` 中的 X'8220' 存为 X'EFBFBD'，`PIC X(4)` 中的 X'41822020' 存为 X'41EFBFBD20'（tests/oracle `sjiscut` 第 3 行和第 9 行）。Cobaltite 按发送的字节读取它们（`decode_sent`）。
  - 仍然拒绝：不知道空格是否发送的文本，例如宿主变量中由 SQLLIB 自己保存的描述符名（10.2，10-12）。
  - 宿主变量中的动态 SQL 语句文本曾是未决的情况。它不会走到这条规则：它按编码逐个读取（`decode_coded`），对任何缺少第二字节的首字节都会拒绝，无论后面有无空格。手册只说要用空格填充宿主字符串，以及其中的 null 是语句的一部分（12.2，9-5；8.0.3 和 Precompilers 1.8 相同），没有说 SQLLIB 是否去掉它的空格。
  - 测试：`blanks_go_before_the_characters_are_read_14_25`、`a_first_byte_before_blanks_not_known_to_go_10_12`（解释器和 Java）、`a_first_byte_without_its_second_t0335`（sql/nls.rs）。
- 未实测：JA16EUC，仍然拒绝（GUID-344E34CA）；PL/SQL 解释器拒绝任何含 U+FFFD 的文本（sql/interpreted.rs），所以 `sjislead` 只和数据库一起运行。
- 测试：`a_first_byte_without_its_second_t0335`（sql/nls.rs）；tests/oracle 的 `sjisend`（带 `sjisend.interpreter`）、`sjislead`、`sjiscut`。

## Pro\*COBOL：手册未规定的 EXEC SQL 各点（T0362，2026-12-24）

`crates/cobaltite-rules/unspecified/sql.toml` 中 `USQ001` 到 `USQ047` 的 27 个点，都是 T0362 之前就有的拒绝，各自引用了页码。T0362 把它们移到登记表，并让没有任何位置能到达的 `USQ013` 退役（见 unspecified-behaviour.md）。下面把 T0362 自己核对的内容和沿用而未重新核对的内容分开记录。

- **T0362 阅读核对**的 Pro\*COBOL Programmer's Guide 26（G44201-03）：
  - 13.4.14 OPEN：最多同时打开 32 个 LOB；以 READ WRITE 打开 BFILE、READ ONLY 后写入都是错误；没有说再次 OPEN 已打开的 LOB 或 BFILE 会怎样（`USQ006`、`USQ007`）。
  - 13.4.17 WRITE 和 13.4.19 轮询：轮询以 FIRST 开始，以 NEXT 写后续片段，以 LAST 写最后一片；LOB WRITE NEXT 不需要偏移。没有说轮询写入中执行 ONE 或 FIRST、没有 FIRST 的 NEXT、带偏移的 NEXT 和 LAST 会怎样（`USQ001` 到 `USQ003`）。
  - 5.3.3 DML Returning Clause：只有子句和宿主变量；没有说未返回行时会怎样（`USQ013`）。
- **T0362 按短语检索**了 `reference/oracle/` 中 8.0.5 到 26 的指南文本："already open" 只出现在游标和一个 PL/SQL 示例中；"without flushing" 只出现在缓冲 INSERT（26，7.15）。其他短语（"SQLDNUM"、"RETURNED_LENGTH"、"02112"、"ORA-01405"、"SQLROWIDGET"）只统计了命中数，没有逐条阅读。
- **沿用，T0362 未重新核对**：各拒绝文本在当初写成时引用的页：Pro\*COBOL Programmer's Guide 10.2（13-5、13-11、13-16、8-9、8-20、10-11 到 10-19、11-5 到 11-9、14-30）、23（7-6、8-9）、Programmer's Guide to the Oracle Precompilers 1.8、Error Messages 手册（`USQ017`）、Db2 for z/OS SQL Reference（`USQ029`）、Visual COBOL 11.0 的 OpenESQL 各页（`USQ033`、`USQ044`、`USQ046`、`USQ047`）。
- **未完成**：在其他版本中阅读这些页，以及在 docs.oracle.com 上检索 LOB 各点。
- **T0380 实测（2026-12-25）**：在任务容器的 Oracle Database Free 23.26.4 上，用 SQL\*Plus 中的 DBMS_LOB 以及连接数据库运行的程序（`lob_points_measured_usq006_usq007_usq008`）实测，`USQ006` 到 `USQ008` 的值见 [手册没有确定的行为](../unspecified-behaviour.md#exec-sql-的点)。同时实测到：BFILE 的第二次 OPEN 在 SESSION_MAX_OPEN_FILES 中只算一次（10：另外打开九个定位器，第十个得到 ORA-22290），DBMS_LOB.GETLENGTH 对未打开的 BFILE 也给出长度。对未打开的 BFILE，从末尾之后执行 DBMS_LOB.READ（5 字节文件的偏移 6 和 20）给出 ORA-22289 FILEREAD，从偏移 20 以数量 3 执行 LOADFROMFILE 给出 ORA-22289 LOADFROMFILE；数量为 0 的 LOADFROMFILE 无论是否打开都给出 ORA-21560；对已打开的 BFILE 从末尾之后 READ 给出 NO_DATA_FOUND。没有打开任何文件时 DBMS_LOB.FILECLOSEALL 给出 ORA-22289（FILECLOSEALL）。
- **T0471（2026-12-25）**：以数量 0 执行 LOAD FROM FILE 和没有打开 BFILE 时执行 FILE CLOSE ALL 的错误有文档记载，不是未规定行为。
  - Pro*COBOL Programmer's Guide 10.2，13-4，Table 13-1：这些语句是“a functional equivalent to the PL/SQL interface”，LOAD FROM FILE 对应 LOADFROMFILE()，FILE CLOSE ALL 对应 FILECLOSEALL()。13-12 和 13-14 没有提到这两种情况。
  - PL/SQL Packages and Types Reference 19，DBMS_LOB（`reference/oracle/plsql-packages-19/DBMS_LOB.html`）：FILECLOSEALL 引发 UNOPENED_FILE "No file has been opened in the session"（GUID-027FBE8C）；数量小于 1 时 LOADFROMFILE 引发 INVALID_ARGVAL（GUID-25F5EE35），且只允许正的非零数量（Rules and Limits，GUID-4D20E628）；UNOPENED_FILE 为 22289，INVALID_ARGVAL 为 21560（Exceptions，GUID-35960696）。
  - 在 Oracle Database Free 23.26.4 上实测（任务容器，SQL\*Plus）：FILEOPEN 并 FILECLOSE 之后、再一次之后、FILEOPEN 失败（ORA-22288）之后以及 ROLLBACK 之后，FILECLOSEALL 都不报错；在 `lob_points_measured_usq006_usq007_usq008` 的程序中，关闭唯一打开的 BFILE 的 FILE CLOSE ALL 之后，第二次 FILE CLOSE ALL 也不报错。因此“opened in the session”就是字面意思。
  - Pro*COBOL 程序调用的 OCI 函数（OCILobLoadFromFile2、OCILobFileCloseAll）不在 `reference/` 中；指南列出的是 DBMS_LOB 例程，`run` 连接数据库时发送的也是它们。
- **T0481（2026-12-25）**：以数量 0 执行 COPY 同样有文档记载，哪个错误先出现也已实测。
  - PL/SQL Packages and Types Reference 19，DBMS_LOB，COPY Procedures（GUID-092C14BA）：数量小于 1 时引发 INVALID_ARGVAL；COPY() 是 LOB COPY 的对应例程（Pro*COBOL Programmer's Guide 10.2，13-4，Table 13-1）。
  - 在 Oracle Database Free 23.26.4 上实测（任务容器，SQL\*Plus 中的 DBMS_LOB 块，每种情况都回滚）：

    | 调用 | 结果 |
    | --- | --- |
    | COPY，数量 0，目标行已由 FOR UPDATE 加锁 | ORA-21560（position 3），目标不变 |
    | COPY，数量 0，目标 LOB 以 READ ONLY 打开 | ORA-21560（position 3） |
    | COPY，数量 2，目标 LOB 以 READ ONLY 打开 | ORA-22294 |
    | COPY，数量 0，目标行未加锁 | ORA-21560（position 3） |
    | COPY，数量 2，目标行未加锁 | ORA-22920 |
    | COPY，数量 0，dest_offset 0 | ORA-21560（position 4） |
    | LOADFROMFILE，数量 0，文件不存在 | ORA-21560（position 3） |
    | LOADFROMFILE，数量 2，文件不存在 | ORA-22289（LOADFROMFILE） |
    | LOADFROMFILE，数量 0，目标 LOB 以 READ ONLY 打开，BFILE 打开与否 | ORA-21560（position 3） |
    | LOADFROMFILE，数量 2，目标 LOB 以 READ ONLY 打开，BFILE 已打开 | ORA-22294 |
    | LOADFROMFILE，数量 0，目标行未加锁 | ORA-21560（position 3） |

  - 所以数量 0 的检查先于加锁、打开模式和文件的检查；偏移量的检查在它之前，但 Cobaltite 已经拒绝偏移量 0。ORA-22294 和 ORA-22920 不在 DBMS_LOB 页面中，该页对写入以 READ ONLY 打开的 LOB 只说“an error is returned”（OPEN，Note），所以数量更大时应答曾拒绝这些情况；T0508 把它们登记为点 `USQ060` 和 `USQ061`（见下）。
  - 带 RELEASE 的 COMMIT 或 ROLLBACK “logs off the database”（Pro*COBOL Programmer's Guide 10.2，COMMIT 在 3-11，ROLLBACK 在 3-12）。到下一个 CONNECT 之前的语句没有会话；应答在此拒绝 FILE CLOSE ALL，以前给出的是 ORA-22289。此时 SQLLIB 给出什么没有实测：预编译器不是允许的实测来源。
- **`USQ060` 到 `USQ062`，T0508（2026-12-25）**：数量大于 0 的 COPY 和 LOAD FROM FILE，目标 LOB 以 READ ONLY 打开、目标行未加锁，或目标是以 READ ONLY 打开的临时 LOB。没有页面写明是哪个错误，所以三者都是点（[未规定的行为](../unspecified-behaviour.md#exec-sql-的点)），值在此实测。
  - 检索：Pro*COBOL Programmer's Guide 10.2，13-5（行必须加锁）、13-10 和 13-14（COPY 和 LOAD 到源的末尾就停止，不报错）、13-15（写入以 READ ONLY 打开的 LOB 是错误）；PL/SQL Packages and Types Reference 19，DBMS_LOB：OPEN（GUID-28A86576，Note：“an error is returned”）、Operational Notes（GUID-04F68159：“you must lock the row”）、COPY（GUID-092C14BA）和 LOADFROMFILE（GUID-25F5EE35），其异常表都没有提到这两个错误。
  - 在 Oracle Database Free 23.26.4 上实测（task 容器，在 SQL\*Plus 中执行 DBMS_LOB 块，每个情形都回滚）：

    | 调用 | 结果 |
    | --- | --- |
    | COPY，数量 2，目标 LOB 以 READ ONLY 打开，CLOB 和 BLOB | ORA-22294；LOB 保持打开、内容不变 |
    | COPY，数量 2，目标行未加锁，CLOB 和 BLOB | ORA-22920 |
    | COPY，数量 2，目标 LOB 以 READ ONLY 打开且行未加锁 | ORA-22294 |
    | COPY，数量 2，源为空或从其末尾之后开始，目标以 READ ONLY 打开或行未加锁 | ORA-22294 或 ORA-22920 |
    | COPY 或 LOADFROMFILE，数量 2，目标是以 READ ONLY 打开的临时 LOB | ORA-24823 |
    | LOADFROMFILE，数量 2，目标是以 READ ONLY 打开的临时 LOB，BFILE 未打开 | ORA-24823 |
    | LOADFROMFILE，数量 2，目标以 READ ONLY 打开或行未加锁，BFILE 未打开或文件不存在 | ORA-22289 |
    | LOADFROMFILE，数量 2，目标行未加锁，BFILE 已打开 | ORA-22920 |
    | LOADFROMFILE，数量 2，目标以 READ ONLY 打开且行未加锁，BFILE 已打开 | ORA-22294 |
    | 从 5 字节的文件 LOADFROMFILE 10 字节，或从偏移量 6 或 20 开始 | ORA-22993 或 ORA-22994，目标以 READ ONLY 打开或行未加锁时也一样 |
    | COPY，数量 2，目标是不带 FOR UPDATE 取得的定位符，在对其行执行 SELECT ... FOR UPDATE 或 UPDATE 之后，无论在取得定位符之前还是之后 | 不报错，已复制 |
    | 同上，但 SELECT ... FOR UPDATE 的是另一行 | ORA-22920 |

  - 所以打开模式先于加锁，未打开的 BFILE 先于两者；以 READ ONLY 打开的临时 LOB 是另一个错误，排在最前。锁是写 LOB 时该行的锁，不管事务中哪个语句加的；应答只知道取得定位符的语句，所以在另一个可能给行加锁的语句之后，在所有级别拒绝；只知道部分文本的动态语句也一样，并且按运行时上下文分别记录，因为每个上下文有自己的连接（12-6）。应答在 `measured` 下采用 ORA-22294、ORA-22920 和 ORA-24823，COPY 在源已无剩余时也一样（从文件末尾之后执行 LOAD FROM FILE 先给出 ORA-22994，T0524）：手册只说到达源的末尾不是错误（13-10、13-14），而打开模式和锁仍是错误（13-15、13-5）。
  - 另外观察到：LOADFROMFILE 超过文件剩余量时给出 ORA-22993 和 ORA-22994，而带数据库的 `run` 先取长度，只发送剩余的部分（13-14）；ORA-22994 在 T0524 中采用（见下）。
- **从源末尾之后的偏移量开始时的 ORA-22994，T0524（2026-12-25）**：源偏移量在源末尾之后的 LOB COPY 和 LOAD FROM FILE。Database Error Messages 连同原因给出了这个错误，所以它不是点；此前应答不复制任何内容（但在目标偏移量之前写填充），带数据库的 `run` 什么也不发送。
  - Database Error Messages 19（E95938-07）84-38：ORA-22994 "source offset is beyond the end of the source LOB"，原因 "The source offset for a LOB COPY or LOB LOADFROMFILE is beyond the end of the source LOB"。不采用 ORA-22993（原因 2："the end of the source LOB/FILE value was reached before the specified input amount was copied/loaded"）：Pro\*COBOL Programmer's Guide 10.2 的 13-10 和 13-14 说此时 COPY 和 LOAD 停止且不报错。
  - PL/SQL Packages and Types Reference 19 DBMS_LOB：COPY（GUID-092C14BA）"It is not an error to specify an amount that exceeds the length of the data in the source LOB"；LOADFROMFILE（GUID-25F5EE35）"There is an error if the input amount plus offset exceeds the length of the data in the BFILE"。两者都没有提到偏移量越过末尾的情形。
  - 在 Oracle Database Free 23.26.4 上实测（task 容器，SQL\*Plus，目标是 FOR UPDATE 锁定的行，每个情形都回滚）：

    | 调用 | 结果 |
    | --- | --- |
    | COPY，数量 2，从 XYZ 的偏移量 4 或 20，到 ABCDE 的偏移量 3 或 10 | ORA-22994；不变 |
    | COPY，数量 2，从空 CLOB 或 BLOB 的偏移量 1，到偏移量 10 或 3 | 无错误；长度 5，无填充 |
    | COPY，数量 2，从空 CLOB 的偏移量 2 | ORA-22994 |
    | COPY，数量 5，从 XYZ 的偏移量 2，到偏移量 10 | 无错误；`ABCDE    YZ`，BLOB 为零字节 |
    | COPY，数量 9，从 XYZ 的偏移量 3，到偏移量 10 | 无错误；长度 10 |
    | COPY，数量 2，从偏移量 20，目标行未加锁 | ORA-22920 |
    | COPY，数量 2，从偏移量 20，到临时 CLOB；以 READ ONLY 打开时 | ORA-22994；ORA-24823 |
    | LOADFROMFILE，数量 2，从 HELLO 的偏移量 6，已打开 | ORA-22994 |
    | LOADFROMFILE，数量 2，从空文件的偏移量 1 或 2 | ORA-22994 |
    | LOADFROMFILE，数量 2，从偏移量 6，BFILE 未打开 | ORA-22289 |
    | LOADFROMFILE，数量 2，从偏移量 6 或 20，到以 READ ONLY 打开的临时 LOB，BFILE 打开与否 | ORA-24823 |

  - 所以 COPY 先检查目标的模式和锁，LOADFROMFILE 先检查源（T0508：目标以 READ ONLY 打开或行未加锁时也是 ORA-22994）。应答在这些位置给出 ORA-22994，带数据库的 `run` 原样发送 COPY，没有剩余时以所要求的数量发送 LOADFROMFILE。
- **OPEN READ WRITE 时的 ORA-22292，T0523（2026-12-25）**：对行未加锁的表的 LOB 执行 OPEN READ WRITE。Database Error Messages 连同原因给出了这个错误，所以它不是点：应答与数据库一样给出它。
  - Database Error Messages 19（E95938-07）84-11，以及 10.2 的 14-43：ORA-22292 "Cannot open a LOB in read-write mode without a transaction"，原因 "An attempt was made to open a LOB in read-write mode before a transaction was started"，对策 "issuing a SQL DML or SELECT FOR UPDATE command"；"Opening the LOB in read-only mode does not require a transaction"。
  - Pro\*COBOL Programmer's Guide 10.2 的 13-14（OPEN）和 PL/SQL Packages and Types Reference 19 DBMS_LOB 的 OPEN（GUID-28A86576）没有给出它。
  - 在 Oracle Database Free 23.26.4 上实测（task 容器，在 SQL\*Plus 中执行 DBMS_LOB 块，OPEN 前显示 DBMS_TRANSACTION.LOCAL_TRANSACTION_ID，每个情形都回滚）；除非另行说明，定位器都是不带 FOR UPDATE 取得的：

    | OPEN READ WRITE 之前 | 事务 ID | 结果 |
    | --- | --- | --- |
    | 什么都没有；CLOB 和 BLOB | 无 | ORA-22292 "cannot open a LOB in read/write mode without a transaction" |
    | UPDATE 另一张表的一行 | 有 | 打开；之后对它 COPY 给出 ORA-22920 |
    | 对另一行 SELECT ... FOR UPDATE | 有 | 打开 |
    | 对其所在行 SELECT ... FOR UPDATE（即取得定位器的语句） | 有 | 打开 |
    | SAVEPOINT | 有 | ORA-22292 |
    | 没有更新任何行的 UPDATE | 有 | ORA-22292 |
    | LOCK TABLE ... IN ROW SHARE MODE | 有 | ORA-22292 |
    | SET TRANSACTION READ ONLY | 有 | ORA-22292 |
    | 失败的 INSERT（ORA-00001） | 无 | ORA-22292 |
    | UPDATE 一行后 CREATE TABLE 和 DROP TABLE | 无 | ORA-22292 |
    | CREATETEMPORARY、对其 OPEN READ WRITE 和 WRITEAPPEND | 无 | 临时 LOB 打开；之后 ORA-22292 |
    | 对同一 LOB 先 OPEN READ ONLY | 无 | ORA-22292，先于 ORA-22293 |

  - 所以消息所说的事务是修改过或锁定过某行的事务。自事务结束以来没有可能锁行的语句时（`lob::cannot_lock`，T0508），应答知道没有这样的事务，并在此给出 ORA-22292；在可能锁行的语句之后，在所有级别拒绝。
- **`USQ070`，T0518（2026-12-25）**：`EXEC SQL VAR ... IS RAW` 或 `LONG RAW` 的定长宿主变量从字节数更少的 RAW 或文本（例如 VARCHAR2 列给出的）得到什么。没有页面说明，所以它是点（[未规定的行为](../unspecified-behaviour.md#exec-sql-的点)），在所有级别拒绝：填写宿主变量的是 SQLLIB，Oracle Database Free 无法为此实测。
  - 检索：Pro*COBOL Programmer's Guide 10.2，4-6（RAW 和 LONG RAW 是“fixed-length binary data”）、4-8（VARRAW）、4-31 的 Table 4-9、4-18（“Fetching Truncated Values”）和 4-19（指示变量的值），都只讲更长的值；23，4.1.2.15（RAW）和 4.1.2.22（VARRAW）；OCI Programmer's Guide 19c，Data Types（RAW、VARRAW：没有讲输出的填充）。
  - 同样这些页面已规定、因而不是点的：更长的 RAW 被截断，不报错而给出警告，指示变量得到其长度（4-18、4-19；DBMS=V7 或 V8 时见 7-4）。
- **`USQ078`，T0541（2026-12-25）**：`EXEC SQL VAR ... IS VARRAW` 或 `LONG VARRAW` 的宿主变量得到的字节少于它能容纳的字节时，其数据的其余部分得到什么。没有页面说明，所以是一个点（[未规定的行为](../unspecified-behaviour.md#exec-sql-的点)）：这些字节是未知的，使用它们的程序在那里结束。
  - 检索：Pro*COBOL Programmer's Guide 10.2，4-8（VARRAW：“to get the length of a VARRAW variable, simply refer to its length field”）、4-6（LONG VARRAW）、4-18 和 4-19（只讲更长的值）、5-3、7-4、4-31 的 Table 4-9；19，4.1.2.22 和 4.6.4.2（输出时的 VARCHAR：“Pro*COBOL sets the length field”，没有说其余部分）；8.0.5，4-13 到 4-19。都没有说明得到的字节之后的字节得到什么。
  - T0541 之前，这些字节被设为零字节（`PIC X(n)`）或空格（得到文本的组），没有页面这样说。
- **`USQ055`，T0144 检索（2026-12-25）**：不带 AUTOCOMMIT 的 OpenESQL 运行正常结束时，没有被 COMMIT 或 ROLLBACK 结束的修改怎么处理。没有任何页面说明。
  - Visual COBOL 12.0 中含 "rolled back" 的 OpenESQL 页：ROLLBACK（gmp1742952484448）、SET AUTOCOMMIT（obl1742952483734）、SQLCLRTRANS（enc1742952483561）、OPTION（pdc1742951808147）、Embedded SQL statements（wmr1742952513950）、SAVEPOINT（xtr1742952483652）。都不涉及运行结束。
  - INIT（ibk1742952485065）：PROT "protects the database when an application terminates abnormally"，只针对异常结束。
  - Database Connections（nbj1742952474252）：INIT 的回滚针对异常结束；隐式连接 "OpenESQL automatically disconnects from the data source when the program terminates"，没有说未结束的事务是提交还是回滚。
  - Visual COBOL 11.0（日文版）：AUTOCOMMIT（HRDBRHSQLO06）、ESQLVERSION（HRDBRHSQLO0K）；TRANSACTION（GUID-89019343）在 amc.rocketsoftware.co.jp 上没有页面。
  - Server Express 4.0 SP2 和 Net Express 4.0（`dbesql.htm`）、Server Express 2.0（`dbembe.htm`）：只讲 AUTOCOMMIT 和 ROLLBACK。
  - 事务修改了什么（T0521，2026-12-25）：PostgreSQL 对只锁定行的 `SELECT ... FOR UPDATE` 也分配事务号，所以 `txid_current_if_assigned` 分不出锁定和写入；消息说“写入或锁定了行”。MySQL 在定义语句前后都会提交（"Statements That Cause an Implicit Commit"，MySQL 8.4 Reference Manual 15.3.3，https://dev.mysql.com/doc/refman/8.4/en/implicit-commit.html，2026-12-25 阅读）：DDL 以及 GRANT、REVOKE、TRUNCATE TABLE；带 TEMPORARY 的 CREATE 或 DROP TABLE 除外。
- **`USQ058`，T0509 检索（2026-12-25）**：CONNECT RESET（或 DISCONNECT）怎样处理其连接上没有被 COMMIT 或 ROLLBACK 结束的修改。没有任何页面说明。
  - CONNECT（Visual COBOL 12.0 Linux/UNIX 版的 bcj1764777205979）："Resets (disconnects) the specified connection"，没有提到事务。
  - DISCONNECT（Enterprise Developer 12.0 的 iij1742952484981；Visual COBOL 11.0 日文版的 HRDBRHESQL0D；Server Express 5.1 WrapPack 2 的 `rhesql0d.htm`）："Closes the connection(s) to a database. In addition, all cursors opened for that connection are automatically closed"，没有提到事务。
  - 数据库连接（nbj1742952474252）：INIT=PROT 的回滚只针对异常结束。
  - Server Express 4.0 SP2（`dbesql.htm`、`dbembe.htm`）：示例在 COMMIT 之后或出错之后断开，没有说修改怎样处理。
  - ODBC 3 参考中的 SQLDisconnect：事务未结束时驱动程序返回 SQLSTATE 25000 并保持连接，或交给驱动程序决定。
- **`USQ059`，T0509 检索（2026-12-25）**：-19701 的两个文本（"NULL connection name" 或 "Connection name not found"）和 -19702 的两个文本（"Connection name not found" 或 "Attempt to close non-existent connection"）什么时候出现哪一个。各版本都用 "or" 并列两者，没有其他页面提到它们。
  - SQLCODE 值：hqm1742952528237（Visual COBOL 和 Enterprise Developer 12.0 消息）、dxt1743377759522（10.0）、dnw1743705313671（9.0）、HRDBRHESQL17（Visual COBOL 3.0、5.0 到 8.0；Enterprise Developer 7.0、8.0）、`rhesql17.htm`（Server Express 5.1 WrapPack 2）。
  - Server Express 2.0、2.0.11 SP1、2.2 SP1 和 4.0 SP2（`dbdata.htm`）。
- **`USQ063`，T0510 检索（2026-12-25）**：用 EXECUTE 执行返回结果集的已准备语句会得到什么。各页面只说不能这样做。
  - EXECUTE："Only statements that do not return results are permitted"（Visual COBOL 12.0 的 xhp1742952515067；Visual COBOL 11.0 以及 3.0、5.0、8.0、10.0 日文版的 HRDBRHESQL0G；Server Express 5.1 WrapPack 2 的 `rhesql0g.htm`）。
  - PREPARE："If the prepared statement is used by an EXECUTE statement, :hvar cannot contain a SQL statement that returns results"（jmt1742952515913；HRDBRHESQL0M）。
  - 动态 SQL（Server Express 4.0 SP2 和 5.1 WrapPack 2 的 `dbdyna.htm`）："If a dynamic SQL statement returns a result, you cannot use the EXECUTE statement. Instead, you must declare and use a cursor."
  - SQLCODE 值（hqm1742952528237）：没有对应的代码。只有 EXECUTE IMMEDIATE 说明了它如何处理结果：丢弃，有行时为 +1（ezh1742952515167）。
- **`USQ064`，T0510 检索（2026-12-25）**：动态 SQL 的文本含有不允许的内容，或 USING 的宿主变量个数与参数标记个数不同时会得到什么。页面只说什么不允许，没有说会怎样。
  - PREPARE（jmt1742952515913；HRDBRHESQL0M）：不能有宿主变量或注释，不能有 SELECT INTO，不能有嵌入 SQL 专用的关键字。
  - EXECUTE IMMEDIATE（ezh1742952515167；HRDBRHESQL0H）：不能有参数标记或宿主变量。
  - EXECUTE（xhp1742952515067；HRDBRHESQL0G）和 OPEN（xth1742952515813；HRDBRHESQL0L）：个数 "must match"。
  - SQLCODE 值（hqm1742952528237）：-19199 "ESQL Keyword(s) detected in PREPARE/EXECUTE IMMEDIATE statement"，没有列出关键字；-19313 "Too few host variables"，没有说何时给出；-19957 "Statement text not found or empty"，空文本得到它。
  - Server Express 4.0 SP2 和 5.1 WrapPack 2 的 `dbdyna.htm`：同样的规则，没有更多。
- **`USQ065`，T0510 检索（2026-12-25）**：当前连接不是 PREPARE 时的连接时，EXECUTE 或已准备语句的游标的 OPEN 在哪个连接上运行。没有页面说明。
  - PREPARE（jmt1742952515913；HRDBRHESQL0M）、EXECUTE（xhp1742952515067；HRDBRHESQL0G）、OPEN（xth1742952515813；HRDBRHESQL0L）：没有提到连接。
  - DECLARE CURSOR（HRDBRHESQL08）：只有用 `AT db_name` 声明的游标会在引用它的语句中切换到其连接。
  - SET CONNECTION（HRDBRHESQL0W）、CONNECT（bcj1764777205979）：哪个连接是当前连接，没有提到已准备语句。
  - Server Express 4.0 SP2 和 5.1 WrapPack 2 的 `dbdyna.htm`：同样没有。
- **`USQ057`，T0473 检索（2026-12-25）**：SQLLIB 在 Pro\*COBOL 的 SQLERRD(1)、(2)、(4)、(6) 中留下什么。各版手册都把它们保留给将来使用，没有给出值。
  - Pro\*COBOL Programmer's Guide，8.3.4.5 "SQLERRD"："SQLERRD(1) This field is reserved for future use. SQLERRD(2) This field is reserved for future use."，(4)、(6) 同样，见 8.0.5、9.2、10.2、11.1、11.2、12.1、12.2、19（p. 8-9）、23（p. 8-9）和 26；日文版 19 与 26，GUID-FC85E714。Programmer's Guide to the Oracle Precompilers 1.8 第 8 章 "SQLERRD" 相同。
  - 图 8-2 声明 `SQLERRD OCCURS 6 TIMES PIC S9(9) COMPUTATIONAL`，没有 VALUE。SQLERRD(3) 是处理的行数，SQLERRD(5) 是解析错误偏移（19，8.3.3.4）。
  - 曾提议在 Oracle Database Free 上用 Pro\*C 预编译器观察 SQLLIB 写入的值，未被采纳：预编译器不是允许的来源（用户，2026-12-25），因此没有 `measured` 级别。
  - 完整记录（包括 Db2 for z/OS 方面的 SQLERRD(1)）见[检索记录](README.md#sqlerrd1procobol-与-db2-for-zost04732026-12-25)。
- **`USQ067`，T0522 检索（2026-12-25）**：COMMIT 或 ROLLBACK ... RELEASE 之后、CONNECT 之前的语句得到什么。指南只说 RELEASE 会注销，以及程序在查询或修改数据之前必须登录。
  - Pro\*COBOL Programmer's Guide 10.2：3-1（"must log on to Oracle before querying or manipulating data"），3-11 和 3-12（RELEASE "logs off the database"），3-14（Using the RELEASE Option，只讲程序的结束），9-10（Method 2："you log off and reconnect" 之后要重新 PREPARE），Table 8-4（8-23 到 8-26：SQLSTATE 08003 "connection does not exist" 没有对应的 Oracle 错误），Table E-2（E-3：各语句的用途），12-6（ENABLE THREADS 必须是第一个可执行语句）和 12-8（在 CONNECT 之前执行 CONTEXT ALLOCATE 的示例）；AUTO_CONNECT（14-10）只在第一个可执行语句时连接。19c 中文字相同。
  - Oracle Database Error Messages 8.0.5（15-73）、19 和 21（72-15）：ORA-01012 "not logged on"，原因是宿主语言程序未登录就发出 Oracle 调用，用的是 OCI 的说法（OLON、OLOGON），不是预编译器语句的说法；SQLLIB 的消息 SQL-02100 到 SQL-02140 中没有对应的（SQL-02125 讲的是没有连接时错误的文本）。
  - SQLLIB 无法在 Oracle Database Free 上实测，它不带 Pro\*COBOL。
- **`USQ081` 到 `USQ088`，T0512 检索（2026-12-25）**：OpenESQL 截断值时、下列情形的宿主表、以及超过 `COMP-1` 的双精度数时怎样。页面规定了通常的情形，而没有规定这些。
  - 在 `reference/micro-focus/` 中检索：Visual COBOL 8.0（英）、11.0（日）和 12.0（英）的 OpenESQL 页面，所有含 "truncat"（8.0、12.0）或「切り捨て」（11.0）的页面，以及所有含 "indicator variable" 或「標識」的页面。
  - 截断（`USQ081` 到 `USQ084`）：The SQLCA Data Structure（12.0 的 iaf1742952518103，11.0 和 8.0 的 HRDBRHESQL15）给出截断的 `SQLWARN1` 以及一个 SQLCODE 和 SQLSTATE；SQLSTATE Values（HRDBRHESQL16）给出 `01004`；SQLSTATE（12.0 消息手册的 fne1742952527671）给出类 01 的 SQLCODE +1 和驱动程序的消息。SELECT INTO（HRDBRHESQL0T："If data is truncated, the value of sqlwarn1 is set to 'W'"）和 Variable-length Character Strings（BKDBDBDTYPU015："the data is truncated and the SQLWARN1 flag ... is set"）说明值被截断，但没有说明在字符的哪里截断，也没有说明指示变量得到什么。定长二进制、VARBINARY 和 BLOB 的页面（GUID-54084BF1、GUID-F8175EF7、GUID-A4949848）对字节也是如此。GET DIAGNOSTICS（GUID-4A30C0B6）对每个被截断的列有一条记录，不涉及指示变量。EXTENDEDINDICATOR（GUID-8984903C）和 FETCH（HRDBRHESQL0I）没有给出被截断的值的长度。没有页面说明截断与两行的 SELECT INTO 的 21000 和 `SQLWARN4`（CHECKSINGLETON，HRDBRHSQLO0B）同时出现时得到哪个 SQLCODE 和 SQLSTATE。
  - 宿主表（`USQ085` 到 `USQ087`）：SELECT INTO（HRDBRHESQL0T）填充到 "either the maximum size of the array, the value of host_integer or the number of rows returned, whichever is the smallest"，对不是宿主表的宿主变量的 SELECT INTO 丢弃的行给出 `SQLWARN4`，但没有说明宿主表是否也一样，也没有给出找到的行较少时的 SQLCODE。INSERT（HRDBRHESQL0K）、UPDATE（HRDBRHESQL11）和 DELETE（HRDBRHESQL0B）"once for each set of array elements" 执行；PARAMARRAY（HRDBRHSQLO0V）把它们作为参数数组绑定；没有页面说明某一组失败时怎样。
  - `COMP-1`（`USQ088`）：SQL/COBOL Data Type Mappings（12.0 的 uie1742952528511，11.0 的 HRDBRHESQL13）把 `SQL_REAL` 对应到 `COMP-1`，把 `SQL_DOUBLE` 对应到 `COMP-2`；SELECT INTO（HRDBRHESQL0T）说 "The data type and length of the host variable must be compatible with the value assigned to it"，没有说明不兼容时怎样。SQLCODE 列表（hqm1742952528237）没有对应的代码。
  - Micro Focus 不能实测，所以这些点没有值。
- **`USQ098` 到 `USQ102`，T0637 检索；`USQ103`，T0601 检索（2026-12-26）**：OpenESQL 的 `SET OPTION` 没有规定之处、没有行或列的记录的 `ROW_NUMBER` 和 `COLUMN_NUMBER`，以及 `FOR` 为 0 或更小的语句的 SQLCODE。页面都没有规定。
  - 在 `reference/micro-focus/` 中检索：SET OPTION（11.0 和 12.0 的 zao1742952516965，2.1 到 10.0 的 HRDBRHESQL0X；日期和时间的选项从 3.0 起才有）写出了各个值和 "see the equivalent SQL Compiler Directive Options topic"，没有范围，也没有说明 `DEFAULT` 和 `EXTERNAL`。指令 DATE（gxg1742952483267；它的 `EXTERNAL` 是 Oracle 的格式）、TIME（lnr1742952483182，没有 `EXTERNAL`）、DATEDELIM（erg1742952523196）、TIMEDELIM（ica1742952526758）、TSTAMPSEP（kih1742952526947）和 DETECTDATE（xcz1742952523748）："Behavior at run time: Source file"（GUID-710A224F）。SET TRACELEVEL（dkf1742952517148）：它的 `DEFAULT` 做什么。CONNECT（bcj1764777205979）：没有提到 `APPLICATION` 和 `HOST`。GET DIAGNOSTICS（ykl1742952515265，GUID-4A30C0B6）："The row number associated with the diagnostic record"。
  - `FOR`：ホスト配列（Visual COBOL 11.0 和 Enterprise Developer 2.3 的 BKDBDBHOSTU002；Net Express、Server Express 和 Reuze 的 `dbhost.htm`，"The FOR Clause"）：对每个带 `FOR` 的语句，处理的元素个数是各维数与 `FOR` 中最小的一个；为 0 或更小时不处理任何行。INSERT、FETCH、SELECT INTO、UPDATE、DELETE、EXECUTE 和 CALL 的页面以及 SQLCODE 列表（hqm1742952528237）都没有提到 0。
  - 作为值的依据的 ODBC：Microsoft 的 SQLGetDiagField：`SQL_NO_ROW_NUMBER` 和 `SQL_NO_COLUMN_NUMBER` 为 -1，`SQL_ROW_NUMBER_UNKNOWN` 和 `SQL_COLUMN_NUMBER_UNKNOWN` 为 -2。`APPLICATION` 和 `HOST` 的关键字：Microsoft 的 "DSN and connection string keywords and attributes"（`APP`、`WSID`）；IBM Db2 11.5 的 `ClientApplName` 和 `ClientWrkStnName`；psqlODBC 的 `pqopt`。
  - 网络，通过 Playwright：Google 返回 429；DuckDuckGo 显示验证页；Bing 的英文和中文检索没有可用的结果。Yahoo! JAPAN 的英文、日文和中文检索：`SET OPTION` 找到 amc.rocketsoftware.co.jp 上 Enterprise Developer 2.3 的索引页和 3.0 的 DETECTDATE 页；`ROW_NUMBER` 找到 Visual COBOL 4.0 的 GET DIAGNOSTICS 页；`FOR` 找到 Visual COBOL 6.0 的 ホスト配列 页、`SE/books/dbhost.htm`、`reuze/60d/dbhost.htm`，以及 docs.rocketsoftware.com 上的一份 COBOL-IT 指南，打开后没有正文。
  - Micro Focus 不允许实测。`unguaranteed` 的值，以及其中两个点没有值的原因，见 [unspecified-behaviour.md](../unspecified-behaviour.md#exec-sql-的点)。
- **`USQ091`、`USQ092` 和 `USQ094`，T0624 检索（2026-12-26）**：OpenESQL 的 `SET :h = OPTION ...` 给出什么，以及 `GET DIAGNOSTICS` 在其页面没有说明之处给出什么。`USQ094` 是正常结束的语句的消息。页面都没有规定。
  - 在 `reference/micro-focus/` 中检索：SET host_variable（11.0 和 12.0 的 dvh1742952516867，Visual COBOL 3.0 到 11.0 和 Enterprise Developer 3.0 到 11.0 英文版与日文版的 GUID-AA126AF6）写着 "Provides information about OpenESQL connections and databases"，并说明 `CURRENT CONNECTION` 和 `CURRENT DATABASE` 给出什么；`OPTION` 只出现在语法和两个示例中。SET OPTION（zao1742952516965、HRDBRHESQL0X）没有提到该语句。SQL Error Mapping（12.0 的 rzl1742952189757，11.0 的 GUID-7736738D）把错误映射也用于各条记录，`~` 时给出空格。GET DIAGNOSTICS（12.0 的 ykl1742952515265，2.2 到 11.0 的 GUID-4A30C0B6）："The message text associated with the diagnostic record"（其示例对每条记录都显示），"In most cases when a statement executes successfully, only one record is generated"，"has no effect on the SQLCA or SQLSTATE, SQLCODE"，以及 `INSERT`、`UPDATE`、`DELETE`、`FETCH` 的 `ROW_COUNT`。WHENEVER（HRDBRHESQL12）在 "after running an Embedded SQL statement" 时按 SQLCODE 动作。FETCH、定位式和搜索式的 `UPDATE` 与 `DELETE` 以及 `INSERT` 的页面只把 GET DIAGNOSTICS 列为相关主题。
  - 网络（通过 Playwright）：Google 返回 429；DuckDuckGo 显示人机验证；Bing 用英文检索给出无关页面，用中文检索没有结果；Yahoo! JAPAN 用英文、日文和中文检索都只找到 amc.rocketsoftware.co.jp 的页面：Enterprise Developer 3.0 的 SET host_variable 和 GET DIAGNOSTICS，2.2 和 2.3 的目录，Visual COBOL 7.0 的 OpenESQL 错误消息，以及两份 OpenESQL 介绍资料。
  - 不得测量 Micro Focus。`USQ094` 在 `unguaranteed` 时取空格；其他点没有值，理由见 [unspecified-behaviour.md](../unspecified-behaviour.md#exec-sql-的点)。
- **`USQ110`，T0616 检索（2026-12-26）**：由两个 49 级项目组成、字节不是文本或者用于二进制列的集团项，OpenESQL 是作为 `VARCHAR` 还是作为 `VARBINARY` 发送。页面规定了它接收什么，也规定了动态 SQL 语句、`ALLOWNULLCHAR` 和 SQL TYPE 宿主变量可以把数据放入二进制列（tvg1742952540748），没有规定不用这些方式的静态语句发送什么。
  - 在 `reference/micro-focus/` 中检索：Variable-length Binary Strings（Visual COBOL 12.0 的 tvg1742952540748，11.0 的 GUID-F8175EF7）把这种集团项列为第三种形式 `varbin-field3`，并推荐 `SQL TYPE IS VARBINARY`。Variable-length Character Strings（xmk1742952487196、BKDBDBDTYPU015）把同样的集团项用于 `VARCHAR`。SQL/COBOL Data Type Mappings（uie1742952528511、HRDBRHESQL13）只把 `SQL_VARBINARY` 对应到 `SQL TYPE VARBINARY(n)`。Server Express 和 Mainframe Express Reuze 的 `dbdtyp.htm` 和 `dbhost.htm` 把 49 级留给 `VARCHAR`。
  - 网络（通过 Playwright）：Google 返回 429；DuckDuckGo 要求人机验证；Bing 给出无关页面。Yahoo! JAPAN 用日语和英语：Enterprise Developer 6.0 的 OpenESQL 助手选项（GUID-94901744，"Use level 49" 用于 `VARCHAR`）、`SE50/dbhost.htm`、`SE50/dbdtyp.htm` 和 Visual COBOL 8.0 的指令，都没有 `VARBINARY`；用中文没有结果。
  - 参数是否为二进制由驱动程序得知："SQLDescribeParam returns the description of a parameter marker associated with a prepared SQL statement"（Microsoft 的 ODBC API reference）。驱动程序可能对所有参数给出同一类型："If the SQLDescribeParam function is enabled, the SQL_VARCHAR data type is returned for all parameters"（Oracle Database Development Guide 19c，ODBC 驱动程序）。MySQL Connector/ODBC 的页面没能读到（2,275 字节，没有正文），所以 `kind = "mysql"` 时类型按未知处理。
  - 不能实测 Micro Focus，也没有登记值：作为文本，数据库会转换或拒绝这些字节；作为字节，`VARCHAR` 列不接受它们。
- **`USQ113`，T0616 检索（2026-12-26）**：驱动程序没有给出参数是否为二进制时，动态 SQL 或带有 `ALLOWNULLCHAR` 的静态语句如何发送由两个 49 级项目组成的集团项中的文本。没有页面规定。
  - 在 `reference/micro-focus/` 中检索：上述 `USQ110` 的页面；ALLOWNULLCHAR（Visual COBOL 12.0 的 amb1742952491182）只涉及 `PIC X`；DESCRIBEVARCHAR49（sub1742952523574）只涉及 `DESCRIBE` 和 `PREPARE`。`SQLDescribeParam` 只出现在 DETECTDATE 中（xcz1742952523748；2.2 至 9.0 的 HRDBRHSQLO0J）：`SERVER` “Issues SQLDescribeParam calls to the DBMS”，用于日期和时间。Server Express 2.0 的 `dbodbc.htm` 有一个驱动程序，它 “results in all parameters being described with a data type of SQL_VARCHAR”。
  - 网络（通过 Playwright）：Google 返回 429；DuckDuckGo 要求人机验证；Bing 没有给出 OpenESQL 的页面。Yahoo! JAPAN：英语为上述 GUID-94901744 和 Visual COBOL 9.0 的 DESCRIBEVARCHAR49，日语为 Visual COBOL 8.0 面向 Net Express 和 Server Express 的兼容性指南（只看到标题，没有阅读），中文没有结果。
  - 不能实测 Micro Focus。`unguaranteed` 的 `varchar` 依据 `VARCHAR` 的形式（xmk1742952487196），静态语句就是这样发送该集团项的。
- **`USQ114`，2026-12-26 检索**：调用为返回值和输出参数给出的行为零行或多于一行时，它们的宿主变量在该调用的游标 `CLOSE` 时得到什么。没有页面规定。
  - 在 `reference/micro-focus/` 中检索：OPEN（Visual COBOL 5.0 至 11.0 的 HRDBRHESQL0L，12.0 的 xth1742952515813）：对于给出返回值或输出参数（或两者）以及结果集的存储过程，`CLOSE` 更新其输出宿主变量。CLOSE（HRDBRHESQL05）、Working with Stored Procedures and Result Sets（yiw1742952217328、BKDBDBESQLS017）、CALL（iaq1742951816041）、EXECSP（gmc1742952483983），以及 Net Express 的 `dbesql.htm` 和 `dbstpc.htm` 都没有提到行数。
  - 网络（通过 Playwright）：Google 在 60 秒内没有响应；DuckDuckGo 要求人机验证；Bing 给出无关页面。Yahoo! JAPAN 用英语和日语找到：Visual COBOL 8.0 的 BKDBDBESQLS017、Mainframe Express Reuze 6.0d 的 `dbesql.htm`、Enterprise Developer 2.2 Update 2 的 BKDBDBESQL 和 Enterprise Developer 2.3 Update 1 的已知问题 GUID-1F1C4505，这四个都已阅读；Visual COBOL 7.0 的 GUID-D8BCDC19、Server Express 的 `dbembe.htm` 和 DECLARE CURSOR（vrs1742952484075）只是找到，没有在网上打开。用中文只找到一篇关于 Oracle 的文章。
  - 不得测量 Micro Focus，所以没有值。
- **`EXECSP` 的方向，2026-12-26 检索**：它的 `OUT` 能否用于 `INOUT` 参数。可以，与 `CALL` 的相同。
  - Net Express 5.1 的 `dbesql.htm` 和 Enterprise Developer 2.2 Update 2 的 BKDBDBESQL 为两种语句的参数给出同样的关键字：“indicate the parameter type: IN, INPUT, INOUT, OUT, OUTPUT”。`EXECSP` 的页面（gmc1742952483983）只有 `OUT` 和 `OUTPUT`，语法也只接受这两个。
- **PostgreSQL 调用哪个例程**：PostgreSQL 16 文档的 “Function Type Resolution”（10.3）、“CALL”、“pg_proc”、“pg_cast”、“pg_type” 和 “Constants”（4.1.2）。`CALL` 中 `OUT` 参数的实参不会被求值，习惯上写 NULL。
- **调用中数字的类型**：Visual COBOL 12.0 为每种整数类型的页面列出其宿主变量：Small Integer（jaa1742952539433，“a 2-byte integer”）和 Integer（kpz1742952539497，“a 4-byte integer”）有 `COMP`、`COMP-5`、`COMP-X` 和 `BINARY`；Big Integer（ocn1742952539566，“an 8-byte integer”）有 `COMP-3` 和 `COMP-5` 的 `PIC S9(18)`，以及 `COMP-5` 和 `COMP-X` 的 `PIC X(8)`。SQL/COBOL Data Type Mappings（uie1742952528511）对前两种只列出 `COMP-5`，并把 `PIC S9(18) COMP-3` 列为 `SQL_BIGINT`，而 `COMP-3` 也是 `SQL_DECIMAL`：这里按 `numeric` 发送。`PIC S9(18) COMP` 不在任何一页上。
- **`USQ111`，T0513 检索（2026-12-26）**：带有 OpenESQL 的 `INIT` 的程序在某条 EXEC SQL 语句执行之后启动，或含有 `ENTRY` 时，连接是什么。
  - 在 `reference/micro-focus/` 中检索：INIT（Visual COBOL 12.0 的 ibk1742952485065；3.0 至 11.0 的 HRDBRHSQLO0P）用于“the first SQL program executed in a run unit”，否则“could cause your program to terminate abnormally”。DB（njx1742952484881）、PASS（kwt1742952485167）、Database Connections（nbj1742952474252）和 Net Express 的 `dbesql.htm`（“the compiler inserts a call at the start of the program”）没有提到第二次启动或 `ENTRY`。Net Express 4.0 的 `bkmc.pdf` 第 44 页说 Db2 的 `INIT` 在一个应用程序中只用一次。
  - 连接失败的情况由页面规定，因此 `UDI012` 已退役：SQLCODE 为 -1，“Autoconnect failure”（hqm1742952528237）。
- **`USQ112`，T0513 检索（2026-12-26）**：存储过程向没有游标的 `CALL` 或 `EXECSP` 给出结果集时，程序得到什么。
  - 在 `reference/micro-focus/` 中检索：Working with Stored Procedures and Result Sets（Visual COBOL 12.0 的 yiw1742952217328，11.0 的 BKDBDBESQLS017）要求先声明游标。CALL（iaq1742951816041、HRDBRHESQL04）、EXECSP（gmc1742952483983）和 GET NEXT RESULT SET（qez1742952484255）没有提到没有游标的情况。
- `USQ111` 和 `USQ112` 的网络检索（通过 Playwright）：Google 返回 429；DuckDuckGo 要求人机验证；Bing 给出无关页面；用中文没有结果。Yahoo! JAPAN：
  - 英语：Mainframe Express Reuze 6.0d 的 `dbesql.htm`、Enterprise Developer 2.3 和 Visual COBOL 8.0 的 BKDBDBESQLS017、Enterprise Developer 2.2 Update 2 的 BKDBDBESQL，以及 Visual COBOL 7.0（GUID-D8BCDC19）和 Enterprise Developer 2.3 Update 1（GUID-1F1C4505）的已知问题。
  - 日语：Server Express 的 `dbembe.htm` 和上述 `bkmc.pdf`。
  - 已知问题与 OPEN（5.0 至 11.0 的 HRDBRHESQL0L）的说法相同：用 `OPEN` 调用并给出结果集的存储过程，其输出宿主变量在关闭游标时更新。因此这一点已实现，不是登记点。
- 不能实测 Micro Focus，两个点都没有值：每种选择（保留第一个连接、建立新连接、报错；丢弃这些行、报错）都是猜测。
- **`USQ090`，T0580 检索（2026-12-26）**：OpenESQL 的 `OPEN` 的 `USING` 中的宿主表起什么作用。页面规定了 `INSERT`、`UPDATE`、`DELETE`、`SELECT INTO`、`FETCH`、`CALL` 和 `EXECUTE` 的宿主表，没有规定 `OPEN` 的。
  - 在 `reference/micro-focus/` 中检索：ホスト配列（Enterprise Developer 2.3（日文）的 BKDBDBHOSTU002，以及为此下载的 Visual COBOL 11.0（日文）的同一页面，Visual COBOL 9.0、10.0 和 Enterprise Developer 11.0 的字节相同）：宿主数组用于 `INSERT`、`UPDATE`、`DELETE` 的输入和 `SELECT`、`FETCH` 的 `INTO`，并能执行“多次 CALL、EXECUTE、INSERT 或 UPDATE 操作”；没有提到 `OPEN`。OPEN（这里 30 个版本的 HRDBRHESQL0L；12.0（英文）的 xth1742952515813）有 `USING :hvar`，“与参数标记对应的一个或多个输入宿主变量”，没有数组，也没有 `FOR`；而 EXECUTE（xhp1742952515067）、EXECUTE IMMEDIATE（ezh1742952515167）、CALL（iaq1742951816041）和 EXECSP（gmc1742952483983）有 `FOR :host_integer`，“处理的宿主数组元素的最大个数”。ARRAYCHECK（hwn1742952522094）只检查指示变量数组。
  - 经 Playwright 检索网络：Google 返回 429；DuckDuckGo 要求人机验证；Bing 对 '"OpenESQL" "OPEN" cursor "USING" "host array"' 和 "OpenESQL OPEN USING 主机数组" 给出无关页面；Yahoo! JAPAN（"OpenESQL OPEN USING ホスト配列"）找到上面 Enterprise Developer 2.3 的 ホスト配列 页面、2.2 U2 的 OpenESQL 概述，以及其他产品 Oracle 和 IBM 的页面，（'"OpenESQL" "OPEN" "host array" USING'）找到 docs.rocketsoftware.com 上的 FETCH 页面和一个返回 404 的 COBOL-IT 页面。
  - Micro Focus 不能实测，所以这个点没有值。
- **`USQ089`，T0576 检索（2026-12-26）**：OpenESQL 放进宿主表的 `FETCH` 取到了行、但少于它处理的元素个数时的 SQLCODE。页面规定了没有更多行（100）和 `SQLERRD(3)`（这条 `FETCH` 的行数），没有规定这种情况。
  - 在 `reference/micro-focus/` 中检索：FETCH（Visual COBOL 11.0（日文）以及 Enterprise Developer 3.0 到 11.0（日文）的 HRDBRHESQL0I，2.1 到 2.3 只有第一句；12.0（英文）的 wyi1742952484157）："If there are no more rows to fetch SQLCODE is set to 100 and SQLSTATE is set to 02000"，"SQLERRD(3) contains the number of elements processed. For FETCH it is the number of rows actually fetched"，`FOR :host_integer` 是 "the maximum number of host array elements processed"。Embedded ADO 的 FETCH（tjq1742952519083）内容相同。Visual COBOL 11.0（日文）中含 ホスト配列、12.0（英文）中含 "host array" 的每一页：SELECT INTO（HRDBRHESQL0T，给出 SELECT INTO 的行，不是这个 SQLCODE）、INSERT（HRDBRHESQL0K）、ARRAYCHECK、PREFETCH、OpenESQL Assistant 的数组 FETCH（HCOMTHESQL18，Auxiliary Code tab）；都没有提到最后一批较少的行。
  - amc.rocketsoftware.co.jp 上的 Server Express 4.0（日文）：`SE/books/dbembe.htm`（FETCH，内容同上）和 `SE/books/dbdata.htm`（OpenESQL 的 `SQLERRD(3)` 是“受影响的行数”；那里 FETCH 的累计数是 DB2 的，5.1.6.2）。
  - 经 Playwright 检索网络：Google 返回 429；Bing 对英文查询给出无关页面，对中文查询（"OpenESQL FETCH 宿主数组 SQLCODE 100 SQLERRD"）没有结果；DuckDuckGo 要求人机验证；Yahoo! JAPAN（"OpenESQL FETCH ホスト配列 SQLCODE 100 SQLERRD(3)"、'"OpenESQL" "array fetch" SQLCODE 100 last rows'）找到 ED 3.0 和 7.0 的 FETCH 页面和 docs.rocketsoftware.com（内容相同）、上面的 Server Express 手册，以及 Oracle Pro*C（累计数）和 Db2 for z/OS（不足一个行集时 +100）的页面，它们是其他产品。
  - Micro Focus 不能实测，所以这个点没有值。
- **`USQ077`，T0552 检索（2026-12-25）**：未打开的游标的 FETCH 和 CLOSE 得到什么。已关闭游标的 CLOSE 有定论；其 FETCH，以及从未打开的游标的 CLOSE，没有定论。
  - Pro\*COBOL Programmer's Guide 10.2：5-11（"You cannot fetch from a closed cursor because its active set becomes undefined"），E-10（"Rows cannot be fetched from a closed cursor"），14-22（MODE=ANSI："You cannot open a cursor that is already open or CLOSE a cursor that is already closed"），3-16（COMMIT 之后 FOR UPDATE 游标的 FETCH "generates a Fetch out of Sequence error"），Table 8-4（8-24：ORA-01001 到 ORA-01003 以及 SQL-02114 为 SQLSTATE 24000）。没有为 FETCH 指明错误。19 和 26 中文字相同。
  - Oracle Database Error Messages 19（154-2）和 21（158-2）：SQL-02114 "Invalid SQL Cursor usage: trying to CLOSE a CLOSEd cursor"，"An attempt was made to CLOSE a cursor that was already CLOSEd with MODE={ANSI|ANSI14}. A CLOSEd cursor can be re-CLOSEd only when MODE={ORACLE|ANSI13}."。这确定了再次 CLOSE；关于从未打开的游标什么也没说。
  - Oracle Database Error Messages 19（72-13）和 21（72-14）：ORA-01001 "invalid cursor"，其原因是宿主语言调用中的无效游标，用 OCI 的说法（OOPEN、OLON），而不是预编译器的语句。
  - Programmer's Guide to the Oracle Precompilers 1.8（1997）：Table 6-4 "close an already CLOSEd cursor"：MODE=ANSI 时 error -2114，MODE=ORACLE 时 no error；第 4 章（"You cannot fetch from a closed cursor"，MODE={ANSI|ANSI14} 时 COMMIT 关闭所有显式游标）；附录 F 的 CLOSE（"Rows cannot be fetched from a closed cursor"）。同样没有为 FETCH 指明错误。
  - Pro\*C/C++ Programmer's Guide 19c，"Datatypes and Host Variables"："You cannot FETCH from a CLOSEd cursor variable"，没有错误。
  - SQLLIB 无法在 Oracle Database Free 上实测，那里没有 Pro\*COBOL。
  - T0547 的浏览器检索（Yahoo! JAPAN、docs.oracle.com、Oracle 错误帮助）：没有更多（[检索记录](README.md#exec-sql-browser-search-t0547)）。
- **已打开游标的 OPEN，T0559 查阅（2026-12-25）**：已有定论，不是未规定点。MODE=ORACLE 时重新打开；MODE=ANSI、ANSI14 和 ANSI13 时为 SQL-02117，SQLSTATE 24000。
  - Oracle Database Error Messages 19（154-3）和 21（158-3）：SQL-02117 "Invalid SQL Cursor usage: trying to OPEN an OPENed cursor"，"An attempt was made to OPEN a cursor that was already OPENed with MODE={ANSI|ANSI14|ANSI13}. An open cursor can be re-OPENed only when MODE=ORACLE."
  - Programmer's Guide to the Oracle Precompilers 1.8（1997）：Table 6-4 "open an already OPENed cursor"：MODE=ANSI 时 error -2117，MODE=ORACLE 时 no error（DBMS=V7 和 V6）。
  - Pro\*COBOL Programmer's Guide 10.2：14-22（MODE=ANSI："You cannot open a cursor that is already open ... (When MODE=ORACLE, you can reOPEN an open cursor to avoid re-parsing.)"），5-11（"When MODE=ANSI, you must close the cursor before reopening it"），C-5（重新打开是 Oracle 的扩展），8-24 的 Table 8-4（SQL-02117 的 SQLSTATE 为 24000）。指南只提到 MODE=ANSI；Error Messages 还提到 ANSI14 和 ANSI13，没有页面与之矛盾。
  - 未定：REQUEST BEGIN 或 END 可能已关闭的游标是否仍然打开（26，5.10），因此 MODE=ANSI、ANSI14 或 ANSI13 时它的 OPEN 仍被拒绝。
- **`USQ072`，T0511 检索（2026-12-25）**：SET CONNECTION 指定不是任何连接的名称时得到哪个 SQLCODE。没有页面说明。
  - SQLCODE Values（hqm1742952528237）：-19701 "NULL connection name" 或 "Connection name not found"，-19702 "Connection name not found" 或 "Attempt to close non-existent connection"；两者都 "occur when a program refers to a connection which does not exist"。
  - SET CONNECTION：Visual COBOL 12.0 的 yfj1742952516683，Visual COBOL 3.0 到 11.0 和 Enterprise Developer 2.1 到 11.0 的 HRDBRHESQL0W（`reference/micro-focus/`）：没有提到任何错误。
  - Net Express 4.0 的 `dbesql.htm`：只在关于连接的文字中提到 SET CONNECTION，没有错误。
- **`USQ071`，T0525（2026-12-25）**：TYPE 为 RAW 类型、没有 DATA 的 ANSI 项由 GET DESCRIPTOR ... DATA 放入其他种类的宿主变量，或其他 TYPE 的项放入 RAW 宿主变量。检索（阅读，并对各版手册的文本做短语检索）：
  - Pro\*COBOL Programmer's Guide 10.2：10-4（FETCH 之后由 GET DESCRIPTOR 取得返回的数据）、10-11 和 10-12（GET DESCRIPTOR 的 Usage Notes：“For both input and output, you must set the type to be the external type of your host variable”）、第 4-31 页表 4-9（列与宿主变量之间的转换；RAW 放入字符宿主变量得到十六进制字符，注 3）、第 11-12 页表 11-2（代码）。都没有说明 GET 把一种类型的项放入另一种宿主变量时给出什么。
  - 12.2、19 和 26 版手册中相同的 Usage Notes（`reference/oracle/pro-cobol-*-programmers-guide.pdf`，短语 "external type of your host variable"），没有更多内容。
  - 这一转换由 SQLLIB 而不是数据库完成：Oracle Database Free 无法实测，所以该点没有来源（范围 `SQL`）。
  - 由同样几页确定、不是点的：RAW 类型的项保留字节（10-12 与表 4-9），SELDVTYP 为 RAW 类型的 SQLDA 缓冲区取得字节，因为 “These codes determine how Oracle data is converted when stored in the data buffers”（10.2，11-7）。
  - T0547 的浏览器检索（Yahoo! JAPAN、docs.oracle.com、Oracle 错误帮助）：没有更多（[检索记录](README.md#exec-sql-browser-search-t0547)）。
- **`USQ093`，T0561（2026-12-26）**：NATIONAL_CHARACTER 为 2 且没有 DATA 的 ANSI 项，其 RETURNED_OCTET_LENGTH 是哪种字符集的字节数。没有页面说明。
  - Pro\*COBOL Programmer's Guide 10.2，10-12：Table 10-4 “Length of the returned data in bytes”；Usage Notes “The fields OCTET_LENGTH and RETURNED_OCTET_LENGTH are the lengths in bytes”。现有的从 8.1.5 到 26 的 16 版指南都相同（对其文本做短语检索）；8.0.5 没有 ANSI 动态 SQL。
  - Pro\*COBOL Developer's Guide 26，4.10.7（该表从 11.1 版起就有）：数据的字符集是 NLS_LANG 还是 NLS_NCHAR，取决于 PIC X 或 PIC N、CHARSET_PICX、CHARSET_PICN 以及是否设置 NLS_NCHAR。没有 DATA 的项没有宿主变量。
  - Pro\*C/C++ Programmer's Guide 18、19 和 26，“ANSI Dynamic SQL”，GET DESCRIPTOR（`docs.oracle.com/en/database/oracle/oracle-database/<version>/lnpcc/ANSI-dynamic-SQL.html`）：句子相同，没有提到字符集。
  - 计数的是 SQLLIB 而不是数据库：Oracle Database Free 无法实测（范围 `SQL`）。
  - 搜索引擎：Google `/sorry/`（429）和 DuckDuckGo（图片验证）未绕过；Bing 对英文查询只给出 “returned” 的词典页面。Yahoo! JAPAN 用英文、日文和中文做了六次查询（`"RETURNED_OCTET_LENGTH"` 加 Oracle NCHAR、Pro\*COBOL character set bytes、`site:docs.oracle.com`、各国語文字 バイト単位、国家字符集 字节 描述符）：找到上述 Pro\*COBOL 和 Pro\*C 指南，以及其他产品（Fujitsu、ECPG、GaussDB）的手册，后者不是证据。
- **`USQ095`，T0632（2026-12-26）**：不是 2 字节二进制的 Method 4 指示变量（例如 PIC S9(9) COMP 的表）得到什么。没有页面说明。同一次检索确定了 SELDI/BNDDI 处的指示变量是 2 字节整数。
  - Pro\*COBOL 指南 1.8（Supplement）和 8.0.3 到 26，以及现有的日文版（11.1 除外，这里没有它的 Method 4 一章）：所有版本的 “Declare the SQLDAs” 例子都写 `SEL-DI PIC S9(9) COMP`（10.2，11-18；26，GUID-6F093975）。其他地方都是 `PIC S9(4) COMP`：Figure 11-1（10.2，11-4；21 的 64 位图为 COMP-5）、11-29、Sample Program 10（11-32、11-33；GUID-C057FFDB；`procobol-samples/sample10.cbl`）。SELDI 和 BNDDI 存放 “the addresses of data buffers that store indicator-variable values”（11-8；GUID-50504330），5-3 规定 2 字节整数。
  - Pro\*C/C++ Programmer's Guide 第 15 章，9.2、10.2、11.2、19、21、23 和 26：同一字段为 `short **I`（19，15.2.3，GUID-54CB400D），`FOR :array_size` 时为 `short` 数组（15.6.19，GUID-94EB52EA）。
  - 发行说明、readme、Getting Started：没有提到。Error Messages 8.0.5 到 19：PCC-00024 和 PCB-00229 “Indicator variables must be defined as 2-byte integers”，只针对声明的指示变量。OCI 7.3、19 和 26：`sb2`。
  - 长度超过 32767 时的 -2 是对指示变量说的（5-3），任何 Method 4 一章都没有提到。
  - 读写指示变量的是 SQLLIB 而不是数据库：Oracle Database Free 无法实测（范围 `SQL`）。
  - 网络：WebSearch 用英文和日文只找到这些指南的副本。浏览器：Bing 两次英文、一次日文、一次中文查询，都是无关页面；Google `/sorry/`（429）和 DuckDuckGo（图片验证）未绕过。GitHub 代码搜索（`SEL-DI OCCURS`、`SELDI SQLADR COMP`、`BND-DI SQLADR`）：只有 S9(4) 的程序。
- **`USQ096`，T0634（2026-12-26）**：块或 CALL 给 VARCHAR 宿主变量的值比其长度字段长、但在声明长度之内时会怎样。没有页面说明。
  - Pro\*COBOL Programmer's Guide 19c，6.1.2（GUID-9F511045）和 6.4.3（GUID-823348E3）：程序必须在块之前把长度字段设为最大值。6.8.2.2（10.2，6-16）：同样的概念适用于 CALL。8.0.5 到 26 的指南说法相同。
  - 6.1.3.2（GUID-EDB24807）和 6.5.2（GUID-DB2A26EF）：截断的值不引发异常，指示变量得到原来的长度；没有说按哪个长度截断。
  - Pro\*C/C++ 19c，5.1.4（GUID-6601390B）：对指向 VARCHAR 的指针，在 SELECT 和 FETCH 中长度成员是最大长度。7.3.3（GUID-41DF2AB2）：与 6.4.3 相同的规则，也适用于 CHARZ 和 STRING。
  - 本地手册，按 "length field"、"length component"、"truncated"、"alen" 和 長さフィールド 检索：Pro\*COBOL 指南 8.0.3 到 26，Supplement 和 Precompilers 1.8，readme 和发行说明，Pro\*C 19，OCI 7.3、19 和 26，PL/SQL User's Guide 2.3、8.0.5 和 10.2，PL/SQL Language Reference 19 和 26，示例程序。Error Messages 8.0.5 到 21：ORA-01458、01459、01480、06502、06505 和 SQL-02xxx；没有一条关于过短的长度字段。
  - docs.oracle.com：Pro\*C 2.2、8.0.4、8.1.5、9.2、10.2、19、21、23 和 26，OCI 8.0.4 和 8.1.7，ORA-01406、01458、01459、01460、01480、06502 和 06505 的错误说明。句子相同，没有说后果。
  - 未能打开：`community.oracle.com/thread/536701` 和 community.hpe.com（403）、comp.nus.edu.sg 的镜像（401）。My Oracle Support 需要登录。
  - WebSearch，英文四次、中文一次、日文一次：Oracle 的指南，以及关于 C#、JDBC 和 PHP 绑定的页面。浏览器：Yahoo! JAPAN 四次查询，Oracle 的指南和其他主题的 Ask TOM 问题；Bing 给出词典页面；Google 429 和 DuckDuckGo 的验证未绕过。
  - 绑定什么由 SQLLIB 决定：Oracle Database Free 只能显示我们自己选择的绑定的结果（范围 `SQL`）。
- **`USQ097`，T0648（2026-12-26）**：COBOL 按 PICTURE 截断的 COMP 宿主变量，在 Oracle 放入只有其字节放得下的数字之后，程序会看到什么。存放什么已经确定，程序看到什么没有确定。
  - Pro\*COBOL Programmer's Guide 10.2（19c 相同）：4-5，INTEGER 是有符号的 2、4 或 8 字节二进制数；4-31，只有字节放不下的数字才是错误；9-2，Oracle "gets the addresses of the host variables so that it can read or write their values"。Database Error Messages 10.2、12.2 和 19：ORA-01455 是整数溢出，ORA-01457 是关于 COMP-3 的；没有一条提到 PICTURE。
  - Micro Focus：TRUNC（HRCDRHCDIR73；e_tGrNvvqQi1SuyfwFUsHw；Server Express 4.0 SP2 的 cyadir.htm 和 prwrit.htm；COBOL for UNIX 5.0 的兼容性指南）说的是 COBOL 语句的存放。检索了约 961 个含有 TRUNC 的已有页面，没有一个提到 SQL，或来自外部的超出 PICTURE 的值。COBSQL（wsr1742952511382）只说明 COMP 可以变为 COMP-5。
  - IBM：Enterprise COBOL 6.4 Programming Guide，第 419、420 页：TRUNC(STD) "applies only to USAGE BINARY receiving fields in MOVE statements and arithmetic expressions"；第 509 页，SQL 的宿主变量："the data might not be valid because of the decimal truncation rules"。CICS TS 5.3 Application Programming Guide（SC34-7401-00），第 26 页：这样的值用 COMP-5。
  - 网络，2026-12-26：Google `/sorry/`（429）和 DuckDuckGo（图片验证），没有绕过。Bing，英文和中文：无关的页面，最后一次中文查询未能读取。Yahoo! JAPAN，日文和英文三次查询：只有 Raincode 的用户指南，说的是它自己的编译器。
- **没有符号的数据项中的数字，T0647（2026-12-26）**：作为无符号整数，2 字节为 0 到 65535，4 字节为 0 到 4294967295。
  - Pro\*COBOL 8.0.5 的 readme（w28.htm，"Support of additional datatypes"，从 2.0.2 起）点名了该数据项："unsigned comp will be treated as a 2 or 4 byte unsigned integer"。10.1（ch09.htm）和 11.1 的日文 readme 重复了这一点；11.1 的晚于 10.2 的指南。
  - COBSQL（wsr1742952511382）在 Pro\*COBOL 8.x 或更高版本的类型中列出 `PIC 9(4)` 的 COMP、COMP-4、BINARY 和 COMP-5。
  - 相反的依据：Programmer's Guide 的注 4 "Only signed numbers (PIC S...) are allowed"（10.2，4-13）在晚于这些 readme 的 19c（Table 4-6）和 26（Table 4-7）的指南中没有改变，标在 BINARY、COMP、COMP-4 和 COMP-5 的行上。因此这些指南不支持这样的声明。
  - 为什么仍按 readme：指南没有说这样的数据项会怎样，readme 说了。两者没有给出不同的值，读过的页面也没有提到错误。Table 4-4 也有外部数据类型 UNSIGNED，"2-byte or 4-byte unsigned integer"。
  - 8 字节：readme 只提到 2 和 4，所以最大值是有符号 INTEGER 的最大值（4-5）；超过它则拒绝，Oracle 给出的和发送的都一样。
- **`USQ074` 和 `USQ075`，T0529 检索（2026-12-25）**：OpenESQL 的 DESCRIBE 对各列类型写入什么 SQLTYPE 和 SQLLEN，以及日期时间的默认形式。页面按名称给出 SQLTYPE 的值，SQLLEN 只给出一部分；日期的默认形式各页面说法不一。
  - SQLDA データ構造体（Visual COBOL 和 Enterprise Developer 10.0、11.0 日文版 HRDBRHESQL18；12.0 的 fnw1742952544182）：SQLDA 结构、SQLTYPE 的值（ESQL-CHAR 452 到 ESQL-PICX-VARYING 1208）、SQLLEN 为“值的长度”，DECIMAL 第一个字节为精度、第二个字节为小数位，派生列的 SQLNAMEC 为位置。
  - DESCRIBE（HRDBRHESQL0C）：默认为 DATE-RECORD、TIME-RECORD、TIMESTAMP-RECORD；BEHAVIOR=OPTIMIZED 时为字符串；“大多数驱动程序没有完全实现” DESCRIBE BIND VARIABLES。
  - DESCRIBE 文（BKDBDBDATAS022，取自 amc.rocketsoftware.co.jp/manuals/ED110/Eclipse/）：“DESCRIBE 的返回值取决于数据源”，一般 NUMERIC 和 DECIMAL 为 COMP-3，整数为 COMP-5，整数的 SQLLEN 为 “1、2、4 或 18”；BKDBDBDATAS019 到 BKDBDBDATAS021：带 SQLDA 的 PREPARE INTO、FETCH、OPEN 和 EXECUTE。
  - DESCRIBEDTCHAR（GUID-158F8CE2：“BEHAVIOR=OPTIMIZED 自动设置 DESCRIBEDTCHAR”）、DESCRIBEDTREC（GUID-D9FDAD96：默认 DESCRIBEDTREC）、DESCRIBEVARCHAR49（GUID-AE7E4012）、DESCRIBEVARCHARPICX（GUID-56744C9F：默认）；BEHAVIOR（HRDBRHSQLO08：默认 BEHAVIOR=OPTIMIZED，MAINFRAME 相同）。
  - 未找到：BIGINT 除 “18” 以外的 SQLLEN，日期时间、浮点、长列和 Unicode 列的 SQLLEN，以及 ODBC 的 W 类型是否原样到达 OpenESQL。
- **`USQ076`，T0532 检索（2026-12-25）**：在关于解析错误偏移的手册没有确定的地方，Pro\*COBOL 的 SQLERRD(5) 中是什么。
  - Pro\*COBOL Programmer's Guide 19，8.3.3.4 "Parse Error Offset"，p. 8-7 与 8-8："If Oracle finds an error, an offset is stored in the SQLCA variable SQLERRD(5) ... The offset specifies the character position in the SQL statement at which the parse error begins. The first character occupies position zero"，以及 "If your SQL statement does not cause a parse error, Oracle sets SQLERRD(5) to zero"。Programmer's Guide to the Oracle Precompilers 1.8 第 8 章 "SQLERRD" 相同。
  - 10.2，8-20："Statements parsed by Pro\*COBOL, such as CONNECT, FETCH, and COMMIT, are not saved in the ORACA"。Oracle 在不解析的语句之后是否设置 SQLERRD(5)，没有手册说明；这些语句的范围与 `USQ028` 相同。
  - 带宿主变量的语句，预编译器发给 Oracle 的文本（数据库的偏移在其中计算）没有手册给出。ODPI-C 的 `dpiErrorInfo.offset` 按客户端发送的文本的字节计算（`dpiStmt_executeMany` 时是行的偏移）；ojdbc11 23.26.4.0.0 给出 `oracle.jdbc.OracleDatabaseException` 的 `getErrorPosition`，驱动改写文本时 `isSqlRewritten` 为真（在构建机上用 javap 确认）。
  - 预编译器不是允许的来源（用户，2026-12-25），因此没有 `measured` 级别。
- **DESCRIBE BIND VARIABLES FOR 的参数的 SQLNAME，`USQ074`，T0546 中查找（2026-12-25）**：DESCRIBE BIND VARIABLES FOR 为没有名称的输入参数放入什么 SQLNAME。
  - DESCRIBE（Visual COBOL 11.0 日文 HRDBRHESQL0C；英文 elf1742952514882；Enterprise Developer 11.0 和 Visual COBOL 6.0 相同）：BIND VARIABLES FOR 返回“输入参数的信息，而不是结果列的信息”，没有说 SQLNAME。
  - SQLDA データ構造体（HRDBRHESQL18）：SQLNAMEC 是“列名”，派生列为其在选择列表中的位置；没有说参数。
  - BKDBDBDATAS019 到 BKDBDBDATAS022（SQLDA の使用，Visual COBOL 和 Enterprise Developer 11.0 字节相同；现已存入 `reference/`）：DESCRIBE 之后的 SQLD、SQLTYPE 和 SQLLEN，没有说 SQLNAME。
  - 在 `reference/micro-focus/` 中对 Visual COBOL 6.0、11.0 和 Enterprise Developer 11.0 的所有页面查找 `BIND VARIABLES`，只找到上面的 DESCRIBE 页面。T0547 的浏览器检索没有找到更多（[检索记录](README.md#exec-sql-browser-search-t0547)）。

## Pro\*COBOL：PL/SQL 块中的 CHARF，USQ051（T0384、T0387，2026-12-24）

块中的 CHARF 宿主变量或宿主表按手册作为其字节数的 CHAR 绑定；较长的值怎样处理是 `USQ051` 这一点（[未规定的行为](../unspecified-behaviour.md#exec-sql-的点)）。

- **手册所说**：
  - Pro\*COBOL Programmer's Guide 19c（E96466-02），4.1.2.2 CHARF（GUID-C6E97CC3），21c、23c、26ai 相同：输入时 Oracle 读取宿主变量的字节，保留末尾空格；输出时补空格，较长的值被截断，指示变量得到其长度。
  - 同书 6.6 Host Tables and PL/SQL（GUID-F737A34F）及 Table 6-1，10.2 到 26ai 相同：CHARF “can only be mapped to PL/SQL tables of type CHAR”。
  - 同书 6.6.1 ARRAYLEN（GUID-FD098D13），8.0.5、10.2 和 Precompilers 1.8（A42525-1，第 5 章）也一样：宿主表按其声明的维数绑定。
  - 同书 6.1.3.2（GUID-EDB24807）和 6.5.2（GUID-DB2A26EF）：PL/SQL 为宿主变量截断值时不引发异常，并把指示变量设为原长度。这需要比宿主数据项更大的绑定，但没有说大多少。
  - PL/SQL Language Reference 19c（E96448-09），“How Blank-Padding Works”：CHAR 接收方补空格到其最大大小，绑定变量的最大大小没有给出。
  - OCI Developer's Guide 19c（E96204-10）：CHAR 输入传送全部 `value_sz` 字节（GUID-B57A3BE0）；PL/SQL Indexed Table Binding（GUID-9603C427）只给出客户端一侧的 `value_sz` 和 `maxarr_len`；Buffer Expansion During OCI Binding（GUID-2A4C92CD）和 OCI_ATTR_MAXDATA_SIZE（GUID-AD86F080）把 PL/SQL 变量的大小交给 OCI 的 “best estimates”。26ai（G43197-06）相同；OCI 7.3（A32546-1，1996）没有该属性，同样未说明。
  - Pro\*C/C++ 19c（E96467-01）7.5 Table 7-1：CHARF 只映射到 CHAR 的 PL/SQL 表；CHAR_MAP 没有提到块。Pro\*COBOL 19c 14.7.43 PICX（GUID-A4D334AC）讲的是局部 CHAR 变量，不是绑定。
- **查过但没有结果**：`reference/oracle/` 中的 Pro\*COBOL 手册 8.0.5、10.2、19c、21c、23c、26ai（CHARF、PL/SQL、blank-pad、declared dimension）；Precompilers 1.8 第 5、6、10 章和附录 E；PL/SQL User's Guide 8.0.5、9.2、10.2；docs.oracle.com（2026-12-24）上 OCI 19c 和 26 的绑定与数据类型页面（OCI 23 的 URL 重定向到 26）、OCI 7.3 第 2 到 6 章、Pro\*C 19c 的七个页面；网络检索 PL/SQL 中 SQLT_AFC 的 `value_sz`，只找到 usenet 讨论（未采用）。
- **实测**：Oracle Database Free 23.26.4，原生 OCI 和经 ODPI-C（台账 T0384-afc.c/.out、T0387-afcm.c/.out），AL32UTF8 和 JA16SJIS 的数据库：
  - 客户端与数据库字符集相同：PL/SQL 看到数据项的字节数；较短的值补空格到该长度并补空格比较，较长的值使块以 ORA-06502 结束。
  - 客户端为其他字符集：PL/SQL 看到字节数乘以字符宽度（4 字节在 AL32UTF8 下为 12，在 JA16SJIS 下为 8）；较长的值被截断后返回，指示变量为 0。
  - ODPI-C 对每个 CHAR 绑定都设置 OCI_ATTR_MAXDATA_SIZE（`dpiStmt__bind`），OCI 手册不建议对 PL/SQL 这样做；原生 OCI 设与不设得到相同的大小。
  - Oracle 在会话之间共享块的游标。以更大绑定解析的子游标保留其大小（V$SQL_BIND_METADATA：之前 CHAR(2000) 绑定的子游标 MAX_LENGTH 为 4000，新文本为 4），之后以较小大小绑定的表即使得到较短的值也报 ORA-06502“host bind array too small”。其他字符集的会话也一样（`a_charf_table_in_a_block_is_bound_by_its_bytes_guid_f737a34f`）。
  - 赋给 CHAR 绑定的值末尾单独的 JA16SJIS 首字节被丢弃（tests/oracle-sjis `blocktable-charf`、`block-4182`）。

<a id="procobol-a-text-bind-cut-usq056-t0455-2026-12-25"></a>

## Pro\*COBOL：文本绑定截断为客户端绑定，USQ056（T0455，2026-12-25）

NLS_LANG 不是数据库字符集时，块给文本绑定变量一个比客户端绑定更长的值会怎样，是 `USQ056` 这一点（[未规定的行为](../unspecified-behaviour.md#exec-sql-的点)）。

- **手册所说**：上面 `USQ051` 记录中的 OCI 页面 Buffer Expansion During OCI Binding（GUID-2A4C92CD）和 OCI_ATTR_MAXDATA_SIZE（GUID-AD86F080）把 PL/SQL 变量的大小交给 OCI 的估计。Pro\*COBOL Programmer's Guide 19c 6.1.3.2（GUID-EDB24807）写的是比宿主变量长的值如何截断，不是客户端绑定。
- **检索无果**：与 `USQ051` 相同的手册；没有一本给出客户端字符集不同时 PL/SQL 中 VARCHAR2 绑定的大小。
- **实测**：Oracle Database Free 23.26.4，经 ODPI-C 以 8191 个字符的 VARCHAR2 绑定，数据库为 AL32UTF8 和 JA16SJIS，NLS_LANG 取 AL32UTF8、UTF8、US7ASCII、JA16SJIS、JA16SJISTILDE、JA16EUC、JA16EUCTILDE（`the_size_of_a_text_bind_in_each_character_set_t0455`）：
  - 客户端绑定为其字符集的 8191 个字符：AL32UTF8 为 32764 字节，UTF8 和 JA16EUC 为 24573，JA16SJIS 为 16382，US7ASCII 为 8191。
  - NLS_LANG 为数据库字符集：PL/SQL 就是这些字节；更长的值为 ORA-06502。
  - 其他字符集：PL/SQL 在 AL32UTF8 下为其 3 倍、在 JA16SJIS 下为 2 倍，最多 32767；介于客户端绑定与该大小之间的值截断为客户端绑定以内的整字符返回，不报错（NLS_LANG 为 US7ASCII 时 `RPAD('a', 8192)` 得到 8191 字节）。
- **数据库路径**（T0506）：截断后的值的字节数多于客户端绑定减去一个 NLS_LANG 字符（放不下的那个字符），此外不留痕迹；因此经由数据库返回的这么长的值是这一点，更短的值没有被截断（`a_text_bind_cut_usq056_with_the_database_t0506`；同一个实测测试确认 Oracle 截断的每个值都被发现）。

<a id="procobol-host-tables-and-national-binds-cut-usq056-usq068-t0535-2026-12-25"></a>

## Pro\*COBOL：宿主表元素和国家字符绑定被截断为客户端绑定，USQ056 和 USQ068（T0535，2026-12-25）

NLS_LANG 不是数据库字符集时，块中 VARCHAR2 宿主表的元素与文本一样被截断（`USQ056`）；国家字符绑定在所有字符集下都被截断（`USQ068`）（[未规定的行为](../unspecified-behaviour.md#exec-sql-的点)）。

- **手册所述**：与上面的 `USQ056` 相同：OCI 把 PL/SQL 变量的大小交给它的估计（GUID-2A4C92CD、GUID-AD86F080）；Pro\*COBOL 指南说明比宿主变量长的值如何截断（19c，6.1.3.2 GUID-EDB24807），以及 PIC N 作为 NVARCHAR2 发送（26，14.8.5），没有说明客户端绑定的大小。
- **实测**：经由 ODPI-C 在 Oracle Database Free 23.26.4 上，数据库为 AL32UTF8 和 JA16SJIS，NLS_LANG 不设、取 US7ASCII、UTF8 和 JA16SJIS（`host_tables_and_national_binds_in_each_character_set_t0535`）：
  - VARCHAR2(8000) 的 PL/SQL 表的元素，字符集不同时：无错截断为 NLS_LANG 的 8000 个字符。AL32UTF8 下：US7ASCII 时 8001 字节以上得到 8000；UTF8 时 32767 得到 24000；JA16SJIS 时 16001 以上得到 16000。JA16SJIS 下：AL32UTF8 时 32767 得到 32000；US7ASCII 时 8001 得到 8000，16001 为 ORA-06502。
  - 字符集相同：不截断（AL32UTF8 下 32767 字节为 ORA-06502；JA16SJIS 下 16001 字节为 ORA-06502）。
  - 8191 个字符的 NVARCHAR2：所有字符集下 16383 个 ASCII 字符完整，16384 个为 ORA-06502；10922 个 U+30A2 在 NLS_LANG 不设、UTF8 或 JA16SJIS 时返回为 10921 个（AL16UTF16 的 21842 字节），US7ASCII 时 16383 个返回为 10922 个，但这个实测测试连接时没有 NLS_NCHAR。
  - 按 run 为 PIC N 连接的方式，即 NLS_NCHAR 为 AL16UTF16，在 AL32UTF8 的数据库上于 Oracle Database Free 23.26.4 **实测**（`a_national_bind_cut_usq068_with_the_database_t0535`）：NLS_LANG 为 AL32UTF8、US7ASCII、UTF8 和 JA16SJIS 时，16383 个 U+30A2 都返回为 10921 个（UTF-8 的 32763 字节），即 32764 字节内的完整字符，与 Java 的截断相同。

<a id="procobol-browser-search-t0424"></a>

## Pro\*COBOL：EXEC SQL 中的制表符与宿主表的 CHAR 绑定，用浏览器重新检索（T0424，2026-12-25）

浏览器检索找到了一本以前未收录的指南：Oracle8 8.0.3 的 Pro\*COBOL 指南。它对这两点同样没有说明。两条结论都不变：SQL 文本中的制表符被拒绝（[上文](#procobol-areas-tabs-host-whenever)），块中 CHAR 绑定的大小是 `USQ051`（上文"PL/SQL 块中的 CHARF，USQ051"一节）。浏览器的运行方式：[micro-focus.md](micro-focus.md#mf-browser-search-t0424)。

- **新来源**：Programmer's Guide to the Oracle Pro\*COBOL Precompiler, Release 8.0, A54659-01（8.0.3），取自 UMBC 镜像的 Wayback 副本（`reference/oracle/pro-cobol-8.0.3-programmers-guide/`；前言、第 5 章和附录 C、E 未存档）。
  - "Coding Area"（ch04）："You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)"；FORMAT=TERMINAL 时 "columns 1 through 6 are omitted, making column 7 the left-most column"。没有关于制表符的内容。
  - "Using Host Tables"（ch06）："By default, when binding such a host table, Pro\*COBOL use its declared dimension"；表 6-1 只把 CHARF 映射到 CHAR 类型的 PL/SQL 表；"PL/SQL does not raise an exception when a truncated string value is assigned to a host variable"。与 8.0.5 至 26ai 相同；没有绑定长度。
  - ch03：多字节 NLS 变量的 CHARF 输入 "is stripped of any trailing double-byte spaces"（PIC N，与本点无关）。
- **查询**（q3，12 个，DuckDuckGo 和 Yahoo! JAPAN）："Pro\*COBOL tab character in EXEC SQL source"、"Pro\*COBOL precompiler tab expansion column"、"\"Pro\*COBOL\" tab stop source format TERMINAL ANSI"、"Pro\*COBOL タブ文字 EXEC SQL プリコンパイル"、"Pro\*COBOL 制表符 EXEC SQL 预编译"、"site:docs.oracle.com Pro\*COBOL tab character"、"procob tab character PCB-S error"、"Pro\*COBOL CHARF host table PL/SQL block bind length"、"Pro\*COBOL host table PL/SQL table CHAR ORA-06502 \"host bind array too small\""、"Pro\*COBOL PIC X host array PL/SQL table CHAR VARCHAR2 binding length"、"site:docs.oracle.com \"host bind array too small\""、"Pro\*COBOL ホスト表 PL/SQL 表 CHAR バインド 長さ"。
- **检索结果**：已收录的指南（8.0.5 A58232、9.2 A96109、11.2、12.1、18、19c、21c、23ai 及其日文版），docs.oracle.com/cd/F25597_01 上 8.1.5（A62771-1）、9.0.1（J04180-01）和 9.2（J06298-01）的日文 PDF（已收录英文版的译本），9.2 和 8.0.3 的 Pro\*COBOL 消息（PCB，已收录），21c 的 "Running the Oracle Precompilers"（zzpre），NEC 的《COBOL SQL アクセス プログラミングの手引》（其他厂商），以及关于 ORA-06502 "host bind array too small" 的论坛帖子（Stack Overflow、Experts Exchange、orafaq、Tek-Tips；不算证据）。都没有说明制表符如何计数，或 PL/SQL 中宿主表的 CHAR 绑定有多长。
- **AMC FAQ**（Micro Focus 方面）：CB05007、SX03009 和 VC05001 讲的是加载 Oracle 运行库（`rtsora`、`ORASQL8`）；与制表符和绑定无关。

<a id="openesql-cursor-options-t0539"></a>

## OpenESQL：没有页面说明的 ODBC 游标选项（T0539、2026-12-25）

OPEN 和定位语句的五个点被拒绝，因为检索过的 Micro Focus 页面没有说明 OpenESQL 在这些情况下如何处理。用浏览器检索网络（T0547）没有找到能定下它们的页面，因此仍然拒绝，其中 SCROLL 和 OPTIMISTIC 的选择从 T0545 起是点 `USQ079`（[检索记录](README.md#exec-sql-browser-search-t0547)）。在驱动程序的选项中选择以及读回由描述库的单元测试固定（`scroll_and_optimistic_options_through_odbc_vrs1742952484075`、`attributes_read_back_through_odbc_vrs1742952484075`），因为 psqlODBC 只能到达其中部分情况。

- **没有滚动选项的并发**（`DECLARE C CURSOR LOCKCC FOR …`、FORWARD 类型游标上的 `UPD_CONCURRENCY`）：DECLARE CURSOR（vrs1742952484075）列出了选项但没有说明组合；BEHAVIOR（HRDBRHSQLO08）只给出各 DBMS 的默认值；RO_CURSOR、UPD_CONCURRENCY、UPD_CURSOR（BKDBDBESQL08F004、F005、F006）只说“标准 ODBC 类型”。都没有说明驱动改变并发时如何处理（psqlODBC 把 LOCK 和 VALUES 改为 ROWVER，01S02）。
- **NOCURSORCASE 下的 ODBC 游标名**：UPDATE (Positioned)（bmh1742952517431）和 DELETE (Positioned)（fut1742952514698）说 OpenESQL “把 ODBC 游标名设为与 COBOL 游标名相同”；CURSORCASE（HRDBRHSQLO0F）说明 COBOL 游标名如何比较，没有说明 ODBC 名以何种大小写设置。在 NOCURSORCASE 下，对 DECLARE 以小写书写名称的游标使用 WHERE CURRENT OF 被拒绝。
- **驱动支持多个选项时的 SCROLL 和 OPTIMISTIC**：DECLARE CURSOR（vrs1742952484075）说 OpenESQL 选择驱动支持的一个选项，没有说明选哪个。只有一个时采用它；没有时拒绝该游标；有多个时是点 `USQ079`（T0545），默认拒绝，在 `unguaranteed` 时取驱动支持的 `KEYSET`、`STATIC`、`DYNAMIC` 中的第一个，`OPTCC` 先于 `OPTCCVAL`。
- **kind = "sqlserver" 且没有 RO_CURSOR 的只读游标**：BEHAVIOR（HRDBRHSQLO08）给出的默认值是 “FORWARD or IC_FH”，RO_CURSOR（BKDBDBESQL08F004）说在支持 MARS 的连接上 IC_FH 变为 FORWARD。连接是否支持 MARS 不在输入的描述中，因此拒绝该游标，而不是当作 FORWARD。
- **驱动没有按设置保留属性**（设置后读回）：没有页面说明 OpenESQL 是让 OPEN 失败还是用改变后的属性继续。拒绝。

<a id="procobol-ansi14-close-on-commit-t0574"></a>

## Pro\*COBOL：未指定 CLOSE_ON_COMMIT 时 MODE=ANSI14 下 COMMIT 和 ROLLBACK 关闭什么（T0574，2026-12-25）

没有定论：从 8.0 到 26ai 的每一版 Pro\*COBOL 指南里，Oracle 的页面都互相矛盾，也没有页面调和它们。MODE=ANSI14（或 ISO14）且未指定 CLOSE_ON_COMMIT 时，COMMIT 或 ROLLBACK 可能关闭所有未声明 WITH HOLD 的显式游标，也可能只关闭 FOR UPDATE 和 CURRENT OF 的游标。没有手册说明是哪一种，所以这是 `USQ080` 点（[未规定的行为](../unspecified-behaviour.md#exec-sql-的点)，T0575；默认拒绝）。MODE=ANSI（全部关闭）以及 MODE=ANSI13 和 ORACLE（只关闭 FOR UPDATE 和 CURRENT OF）没有疑问。

- **关闭所有显式游标**（Pro\*COBOL Developer's Guide 26ai，G44201-03；括号内为 19c E96466-02 的页码）：
  - 3.6 Using the COMMIT Statement（LNPCB-GUID-F6D78EC6，19c 3-11）："If MODE=ANSI | ANSI14 or CLOSE_ON_COMMIT=YES is used, then all explicit cursors are closed." 接着："When MODE={ANSI13 | ORACLE}, explicit cursors not referenced in a CURRENT OF clause remain open across commits."
  - 3.7 Using the ROLLBACK Statement（LNPCB-GUID-C323E4D2，19c 3-13）："If MODE={ANSI | ANSI14}, then all explicit cursors are closed."
  - 8.1.6 到 26ai 以及日文 26ai 指南中这两句相同。8.0.3、8.0.5 和 8.1.5 写作 "MODE={ANSI|ANSI14}, closes all explicit cursors"。
  - Developer's Guide to the Oracle Precompilers，Release 26，G44321-01：6.7.47 MODE（ZZPRE-GUID-6D682FBD）说 "Issuing a COMMIT or ROLLBACK closes all explicit cursors. (When MODE={ANSI13|ORACLE}, a commit or rollback closes only cursors referenced in a CURRENT OF clause.)"。这句话位于 "When MODE=ANSI" 之下；ANSI14 在那里属于这一方，只是因为括号里只提到 ANSI13 和 ORACLE。4.4.4 Closing a Cursor（ZZPRE-GUID-9ABBDACE）说 "when MODE={ANSI|ANSI14}, issuing a commit or rollback closes all explicit cursors"，7.5（ZZPRE-GUID-73E5DA28）对 ROLLBACK 也这样说；两处都写明了 ANSI14。7.4（ZZPRE-GUID-A4B199D5）的 COMMIT 一条写作 "when MODE={ANSI13|ORACLE}, closes all explicit cursors"。紧接的一句说的正相反，1.8 中同一条写的是 "MODE={ANSI|ANSI14}"，所以这一条是笔误。
  - Programmer's Guide to the Oracle Precompilers 1.8（A42525-1，1997）写于 CLOSE_ON_COMMIT 出现之前，在 ch04（Closing a Cursor）、ch06（MODE）和 ch07（COMMIT、ROLLBACK）中说法相同。
  - Pro\*COBOL 8.0.3 和 8.0.5 中 CLOSE_ON_COMMIT 的用法说明写着 "Issuing a COMMIT or ROLLBACK closes all explicit cursors. (When MODE={ANSI13|ORACLE}, a commit or rollback closes only cursors referenced in a CURRENT OF clause.)"。8.1.5 到 10.2 的括号里写作 "When MODE=ORACLE"。11.1 起这句被删除。
- **只关闭 FOR UPDATE 和 CURRENT OF 的游标**：
  - 14.3.2 Macro and Micro Options（LNPCB-GUID-B8F5D2F9），Table 14-1（19c 14-4）："MODE=ANSI14 | ANSI13 | ISO14 | ISO13" 一行设定 CLOSE_ON_COMMIT=NO、DECLARE_SECTION=YES 和 END_OF_FETCH=100。日文 26ai 的表相同，8.0.5 起各版指南的这张表（8.0.5 中为 Table 7-1）也相同。
  - CLOSE_ON_COMMIT=NO 的含义：14.8.6 CLOSE_ON_COMMIT（LNPCB-GUID-839B1E64，19c 14-14）说 "When CLOSE_ON_COMMIT=NO (when MODE=ORACLE), issuing a COMMIT or ROLLBACK will close only cursors that are declared using the FOR UPDATE clause or are referenced in a CURRENT OF clause"。5.5.4 Closing a Cursor（LNPCB-GUID-7EFA839A）说法相同。
- **为什么哪一方都不胜出**：
  - 8.0 起每一版指南的同一版次里两种说法并存，所以“较新的手册优先”的规则无法裁定。
  - 只有当 MODE=ANSI14 在微选项之外另行关闭游标时，两种说法才能同时成立。8.0.3 的 CLOSE_ON_COMMIT 说明提到 "the existing behavior which is associated with the MODE option"。但对 MODE=ANSI，指南说 CLOSE_ON_COMMIT=NO 会让游标保持打开（5.5.1 Declaring a Cursor，LNPCB-GUID-925C6FC9："Setting CLOSE_ON_COMMIT=NO when MODE=ANSI results in performance improvement"）。可见在那里 MODE 并不在微选项之外关闭游标，而没有页面说 ANSI14 不同。
  - 14.8.6 和 5.5.4 把 NO 与 MODE=ORACLE、YES 与 MODE=ANSI 对应起来，没有提到 ANSI14。
  - SQL-02114（Database Error Messages 19 和 21）只就 CLOSE 一个已关闭的游标提到 MODE={ANSI|ANSI14}，没有说 COMMIT 关闭什么。
  - Pro\*C/C++ 没有 MODE=ANSI14：Pro\*C 9.2 的 Table 10-1 只列出 ANSI 和 ORACLE。
  - 无法实测。这一行为在预编译器的运行时（SQLLIB）中，不在数据库里，而 Pro\*C 不是允许的来源。
- **查找范围**：`reference/oracle/` 中的指南、docs.oracle.com、Yahoo! JAPAN、Bing 和 WebSearch。Google 和 DuckDuckGo 出现了验证，没有通过。见 [README.md](README.md#procobol-ansi14-close-on-commit-t0574)。

<a id="procobol-is-distinct-from-t0646"></a>

## Pro\*COBOL：Oracle 的 SQL 中的 IS [NOT] DISTINCT FROM（T0646，2026-12-26）

直到 26ai（G57157-02，2026 年 7 月 30 日），Oracle 的任何一版 SQL Reference 都没有这个谓词，因此严格模式在 Pro\*COBOL 的所有版本中报告它。结论见 [sql.md](../using/input/sql.md)。

- **本地**，按文本检索（包括跨行）`DISTINCT FROM`、`T151`、`T152` 和 "DISTINCT predicate"：
  - SQL Reference 8.0.5、8.1.5、8.1.6、8.1.7、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23 和 26，以及 PL/SQL Language Reference 23 和 26：都没有。"distinct from" 只出现在正文叙述中（`SET` 函数）。
  - 26 的表 6-1（第 6 章第 3 页）列出各种条件：有 `IS [NOT] NULL|TRUE|FALSE` 和 `IS OF type`，没有 `IS DISTINCT FROM`。
- **docs.oracle.com**，版本 26：Conditions、Comparison Conditions、Null Conditions 以及 Oracle Support for Optional Features of SQL/Foundation：200，都没有。最后一页从 T141 直接到 T172。
- **26ai 的 Error Help**，ORA-00908（`reference/oracle/database-error-help/ora-00908.html`）："Unexpected token string after IS or IS NOT, when expecting a predicate, like NULL or TRUE." 其中提到 NULL、TRUE、FALSE、JSON、NAN 和 EMPTY，没有 DISTINCT。
- **服务器**：手册可能落后于服务器，因此测试 `is_distinct_from_is_refused_by_the_database_t0646` 询问 Oracle Database Free。在 23.26.4 上实测（2026-12-26）：两种形式都是 ORA-00908，而用 `DECODE` 的同一查询被接受。严格模式的消息只就各版 SQL Language Reference 而言。
- **其他页面**，不是手册，但说法一致：
  - modern-sql.com 的 `is-distinct-from`：Oracle 既没有 T151 也没有 T152；给出的替代写法是 `DECODE(A, B, 0, 1) = 0`。
  - www.cnblogs.com/xjnotxj/p/12734792.html（2020，中文）：Oracle 不支持。
- **无法读取**：forums.oracle.com 上地址为 `support-is-not-distinct-from-syntax-7785` 的帖子：403。
- **搜索引擎**：
  - Yahoo! JAPAN，英文、日文和中文：找到上述页面；其余是关于其他数据库的。
  - Bing，英文和中文：只有无关主题的页面。
  - Google（429）和 DuckDuckGo 要求验证，没有通过。

<a id="procobol-raw-bind-of-a-block-t0526"></a>

## Pro\*COBOL：块的绑定大小与宿主变量大小（T0526，2026-12-26）

没有页面说明 Pro\*COBOL 是否以数据项的大小绑定块的宿主变量。只有块给它更长的值并在块内读回时才看得出差别。由 T0659 决定。

- **页面的内容**：绑定的大小由程序声明（OCI Programmer's Guide 19c，GUID-2A4C92CD）。更长的值为宿主变量截断，"with no exception"（Pro\*COBOL Programmer's Guide 26，6.1.3.2），但没有说明块自己读到什么。
- **查找过**块中缓冲区或绑定的大小：Pro\*COBOL Programmer's Guide 10.2、19、23 和 26。它们给出 VARCHAR 的长度字段（10.2，6-1）、SQLDA 和 LOB 的缓冲区，以及 CONVBUFSZ 的转换缓冲区（19，4.12.2.1），没有给出这个大小。
- **Cobaltite**：RAW 为 32767 字节，文本至少 8191 个字符，所以块完整读到更长的值。
- **实测**（Oracle Database Free 23.26.4）：块给出的值比绑定多一个字节时，RAW 是 ORA-06502；NLS_LANG 与数据库字符集相同时文本也是 ORA-06502，即使块随后换成较短的值。NLS_LANG 为 JA16SJIS、数据库为 AL32UTF8 时，PL/SQL 给文本的空间更大，块读到整个值。
- **测试**：`a_raw_bind_of_a_block_t0526` 固定以上各点。

<a id="jdbc-plsql-tables-of-raw-t0656"></a>

## 块中的 RAW 宿主表：LONG RAW 与 JDBC 驱动（T0656，2026-12-26）

RAW、VARRAW 或 LONG VARRAW 的宿主表是 RAW 的 PL/SQL 表。LONG RAW 的宿主表被拒绝；块整体使用的宿主表被 Java 拒绝。

- **LONG RAW**：Pro\*COBOL Programmer's Guide 10.2（6-11）、19、23 和 26 的表 6-1 "Legal Datatype Conversions" 有 RAW、VARRAW 和 LONG VARRAW 宿主表的行，没有 LONG RAW 的行。Pro\*C/C++ Programmer's Guide 19 的表 7-1 也没有。
- **JDBC**："The database only exports a limited form of this to the client where the keys must be numeric, positive and dense and the values can be only numeric or string"（JDBC Java API Reference 19，`OraclePreparedStatement.setPlsqlIndexTable`）。同一页在 `elemMaxLen` 处提到 RAW，但没有说驱动接受这种表。
- **没有采用**：`createOracleArray`（JDBC Developer's Guide 19，4.7）需要数据库中类型的名称，程序的块不给出这个名称。
- **IN、OUT 还是 IN OUT**：在 Oracle Database Free 23.26.4 上，块只给元素赋值（`:=`、INTO、USING OUT、OUT 参数）时，表是 OUT；块在任何位置读取元素时，表是 IN OUT。作为 OUT 时，最后一个得到值的元素之前的元素返回 NULL，其后的元素不受影响。RAW、文本和数字都一样，JDBC 驱动绑定的表也一样。
- **测试**：`a_host_table_of_raw_in_a_block_t0656` 和 `a_host_table_which_a_block_only_gives_values_t0656`（两个数据库）、`raw_route_host_tables_of_blocks_t0358`（Java 发送的文本）、`tests/oracle-refused/raw-table-block.cbl`。

<a id="jdbc-parameter-modes"></a>

## 例程形参的模式，用于 JDBC 驱动

JDBC 驱动不返回送入 IN 参数的 PL/SQL 表，也没有任何页面说明这一点。所以 Java 从块的文本和数据字典中查明形参的模式。

- **ALL_ARGUMENTS**（Database Reference 19，2.72，GUID-1F535054）：IN_OUT 为 IN、OUT 或 IN/OUT；POSITION 是参数的位置，函数的返回值为 0；OVERLOAD 给包中的重载例程编号；DATA_LEVEL 为 0 的是形参本身。按 OWNER、PACKAGE_NAME 和 OBJECT_NAME 询问，因为其 OBJECT_ID 并不总是 NAME_RESOLVE 的对象编号，例如 DBMS_OUTPUT（9149 和 9147，Oracle Database Free 23.26.4）。
- **DBMS_UTILITY.NAME_RESOLVE**（PL/SQL Packages and Types Reference 19，GUID-4A02342B）：解析名称，"including synonym translation and authorization checking as necessary"；上下文 1 为 "PL/SQL (for 2 part names)"；类型为 7（过程）、8（函数）和 9（包）。数据库链接的名称给出 DBLINK，而不是对象。
- **没有采用**：同一手册的 DBMS_DESCRIBE.DESCRIBE_PROCEDURE 有同样的模式，但以数组给出每个重载例程，并不比 ALL_ARGUMENTS 多。
- **没有页面说明**：程序的调用选中哪一个重载例程。所以只有全部一致时才采用该模式。让数据库以表达式代替元素编译块时，表达式的类型就是元素的类型，数值为 `TO_NUMBER('0')`，因为 PL/SQL 先找 PLS_INTEGER，再找 NUMBER（PL/SQL Language Reference 19，8，"Overloaded Subprograms"）。
- **测试**：`the_mode_of_a_parameter_by_the_data_dictionary_guid_1f535054`（tests/oracle.rs，两个数据库）。

<a id="java-block-bind-size-t0626"></a>

## Java 中块内文本绑定的大小（T0626，2026-12-26）

没有页面写明 JDBC 驱动为文本绑定声明多大，也没有写明 PL/SQL 以多大把变量绑定到自己的语句。因此 Java 的做法由数据库检验，而不是由页面。

- **页面的内容**：绑定的大小由程序声明（OCI Programmer's Guide 19c，GUID-2A4C92CD）。NVL 对字符数据给出 VARCHAR2（SQL Language Reference 23，"NVL"）。VARCHAR2 的 `||` 以 4000 个字符为限，MAX_STRING_SIZE = EXTENDED 时为 32767 个（"Concatenation Operator"）。
- **查找过**：JDBC Developer's Guide 19 和 23，查 `defineParameterType`（没有）和 32767（只用于 PL/SQL 表的元素）；PL/SQL Language Reference 19 到 26。
- **实测**，Oracle Database Free 23.26.4（T0623）：块的局部变量 VARCHAR2(32764) 的值为 10 字节时，语句得到的绑定最多 4000 字节。动态语句的 `USING` 中的宿主变量把自己绑定的大小交给语句，PL/SQL 的变量或参数则交出其值的大小（T0626）。
- **比较**，在同一数据库的 AL32UTF8 和 JA16SJIS 下实测：局部变量 CHAR 和 JDBC 驱动的定长 CHAR（`setFixedCHAR`）与 CHAR 比较时补空格；`NVL(Q, :e)` 和 `COALESCE(Q, :e)` 不补。`CASE WHEN :e IS NULL THEN Q END` 补空格，但 4000 字节的上限不变。4001 字节的局部变量 CHAR 自身就使语句具有更大的上限。
- **较长文本的比较**，在同处以 10、1500、4000、4001 和 32000 字节实测：驱动的定长 CHAR，以及不受 4000 字节限制的局部 CHAR，`f || 'X '` 等于 `f || 'X'`；NVL 则不等。DUMP 显示 96 和 1。在 CONCAT、UPPER、CASE、FROM 中的子查询、LATERAL、APPLY、JOIN USING 和 NATURAL JOIN 中也一样。
- **行的比较**：UNION、DISTINCT、GROUP BY 和 ORDER BY 不补空格：两个这样的文本，其中一个多一个空格，在三种写法下都是两行。
- **分隔符**：LISTAGG 的分隔符和 SYS_CONNECT_BY_PATH 的字符（SQL Language Reference 23）保持原样，不加 NVL。
- **测试**：`a_text_bind_in_sql_of_a_block_t0626`（tests/oracle.rs）比较 run 和 Java 的每种形式。

<a id="procobol-fetch-without-into"></a>

## Pro\*COBOL：没有 INTO 的 FETCH 与 Figure 7-2

Pro\*COBOL 的 FETCH 需要 INTO 或 USING。有一张语法图把 INTO 画成可选的，但它只属于 DB2 的数组语法。

- **FETCH**（Programmer's Guide 19c，5-11，E-37）："the INTO clause and list of output host variables are part of the FETCH statement"。语法图中没有绕过 INTO 和 USING 的路径，FETCH DESCRIPTOR 的图也没有。
- **Figure 7-2，"Additional Fetch Syntax"**（19c，7-20；11.1 到 26 的指南相同）：INTO 可以省略。它只在 `DB2_ARRAY=YES` 时成立（7-21），而该选项被拒绝。以后加入该选项时，必须为它取消对没有 INTO 的 FETCH 的拒绝。
- **测试**：拒绝见 `two_hyphens_inside_the_name_of_a_cursor_2_2_6`；`EXEC ORACLE OPTION (DB2_ARRAY=YES)` 在选项的测试中被拒绝（cobaltite-interp）。
