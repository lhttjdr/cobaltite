# 翻译为 Java：工作原理

本文是英文版 [`docs/translation/java.md`](../../translation/java.md) 的翻译，以英文版为准；译自提交 `5bec3e5e`。

COBOL 如何翻译为 Java，面向修改 `crates/cobaltite-java` 的人。

相关：[native](native.md) · [compatibility](../dialects/compatibility/README.md) · [文档目录](../README.md#文档目录)

面向修改 `crates/cobaltite-java` 的人。支持哪些内容见 [compatibility.md](../dialects/compatibility/README.md#翻译为-java)。

## 目标

- Java 代码是给人阅读和维护的。它不是运行 COBOL 的手段：那是 `cobaltite run` 的用途。
- 段落成为方法，组项成为类，88 级成为方法 `isXxx()`，注释被保留。COBOL 使代码难看的地方，只有那一处难看。
- 程序决不会默默地做出不同的行为。能加注释的地方就加一条注释；不支持的内容以错误拒绝，决不粗略地翻译。
- 仅为假定的规则在翻译时列在错误输出上，与 `compile` 相同，不写在 Java 代码中。
- 运行时尽可能少：`Cobol.java`，以及程序所需的 `CobolFile.java`、`KeyedFile.java`（索引文件和相对文件）、`CobolSort.java`、`HexFloat.java`（IBM 的浮点）、`Functions.java`（`SQRT`、`RANDOM` 等）和 `CobolMarkup.java`（JSON 和 XML）。`main` 在每次运行时读取输入描述，所以带 `main` 的程序还需要 `CobolDescription.java` 及其用到的 `CobolSql.java`、`CobolDatabase.java`、`Unspecified.java`、`HexFloat.java` 和 `Functions.java`。

## 各部分从哪里来

结构来自语法树，含义来自 `cobaltite_ir::lower()`；两者按在源程序中的位置以及把它们复制进来的语句（`COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE`）对应起来，因此多次复制到 `PROCEDURE DIVISION` 中的同一个文件，在每一处复制中都是各自的位置（`syntax.rs` 的 `position`，与 IR 的 `source_place` 相同）。由解释器决定什么是正确的，测试与它比较。

`translate()` 一次得到所有程序，因为它们可能相互调用：

1. 所有程序都被降低。需要 Java 没有对应物的编译器规则的内容，以规则名拒绝（报错）（`rules.rs`）。一个源单元中所有程序的数据项得到彼此不重复的编号（`nest.rs`）。
2. `World`（`calls.rs`）包含名字、类，以及谁调用谁。递归被拒绝（报错）。它还找出哪些参数共享存储（`sharing.rs`）。
3. 找出所有程序的单元（`procedures.rs`）和字段（`data.rs`），嵌套程序的在其外层程序之后。
4. 写出方法，先写嵌套程序的。只有此时才知道哪些组项被作为整体使用，因而需要 `text()` 和 `set()`（`stored.rs`）。
5. 写出声明和类。

## 决定

### EXEC SQL

- `EXEC SQL` 保持纯 Java：不用 JNI，也不用本机库。
- EXEC SQL 的规则有两套实现：
  - Rust 中的 `cobaltite_description::sql`，供 `cobaltite run` 和编译后的程序使用；
  - Java 中的 `CobolSql.java` 和 `CobolDescription.java`。
- Java 的那套逐个方法跟随 Rust 的实现，注释中写有 Rust 的方法名（`Memory::bytes` 等），错误文本以及输入描述所记录的文本也相同。
- 共享的测试使两者保持一致：
  - `crates/cobaltite-interp/tests/sql/cases.rs` 保存 EXEC SQL 的测试，每个测试都对应手册的页面；
  - `crates/cobaltite-java/tests/sql.rs` 包含该文件：每个测试先用解释器运行，然后把程序翻译成 Java 再运行；
  - 显示的内容、运行以何种原因结束，以及描述为每条语句记录的（语句文本、动态语句、宿主变量的值和 SQLCODE），都必须逐字节相同。
- Java 尚未运行的测试放在 `crates/cobaltite-java/tests/sql.rs` 的 `NOT_YET` 中，并写明原因；`not_yet_are_tests` 检查每个名字都是 `cases.rs` 中的测试。
- 输入描述是环境变量 `COBALTITE_INPUT` 指定的文件（与编译后的程序相同），或系统属性 `cobaltite.input` 指定的文件。没有它时，含 `EXEC SQL` 的程序在开始前就结束，与 `run` 相同。
- 有输入描述时，程序查找文件的方式与 `run` 和编译后的程序相同（[输入](../using/input/README.md)，键 `files` 和 `other-files`），没有 `EXEC SQL` 时也是如此：
  - `files` 按文件被 ASSIGN 的名字放置文件，路径相对于描述所在的文件夹，名字大小写相同或仅 ASCII 大小写不同均可；
  - 没有 `other-files = "environment"` 时，打开 `files` 未放置的文件会以 `run` 的消息结束运行，此前程序已做的照常保留；
  - 有它时，这样的文件按其名字查找，与没有描述时相同。
  - 只要给出了描述，`main` 就在程序开始之前读取它（`CobolDescription.describe`），Java 拒绝的内容在执行任何东西之前就被拒绝。不经过翻译程序的 `main` 运行的程序（例如单独翻译、由 Java 代码启动的程序）在第一条语句之前读取描述（`run` 开头的 `Cobol.describe`）。
  - 有描述时，日期和时间与 `run` 一样是它的 `now`（`Cobol.time`）：停在某一时刻，或 `"computer"`；没有 `now` 时，请求日期或时间的程序（`ACCEPT FROM DATE` 等、`CURRENT-DATE`、`WHEN-COMPILED`、`SECONDS-PAST-MIDNIGHT`）在那里以解释器的消息结束。让停住的时间前进的 `tick` 被拒绝（测试 `description_without_sql_files_or_stop_docs_using_input`）。
  - 测试：`files_which_the_description_places_docs_using_input`（`crates/cobaltite-java/tests/files_and_calls.rs`），在解释器和 Java 中运行相同的程序。
- 每条语句是由 IR 生成的 `CobolSql.Statement` 常量。执行时，生成的代码把每个宿主变量的 `Cobol.Area` 交给 `CobolSql`，`CobolSql` 像程序那样读写这些字节。
- 值未知的字节（如 `UNSAFE_NULL=YES` 或 ORACA 的统计值）在被读取处结束程序，与解释器相同。
- 非 ASCII 的字符数据：数据项的每个字节是一个 Java `char`（X'00' 至 X'FF'），`DISPLAY` 按原样写出这些字节（`Cobol.outPrint`、`Cobol.errPrint`），所以字节与解释器相同。字面量、 figurative 常量和初值可以是任意字节。
- national 数据有两种用法在翻译时被拒绝：向 national 编辑项 `MOVE`，以及单独使用带 `USAGE NATIONAL` 的数字。作为组的一部分时可以翻译。
- national 项（`PIC N`，UTF-16，首字节在前）和 Oracle 客户端的字符集：`PIC N` 项保存其 UTF-16 字节；向它 `MOVE` 和与它比较时，转换与解释器相同（`Cobol.nationalOf`、`Cobol.nationalPad`、`Cobol.compareNational`：非 national 文本为 UTF-8，较短的一方在后面补 national 空格 X'0020'）。`NLS_LANG` 和 `NLS_NCHAR` 的字符集与 `sql/nls.rs` 相同（Pro\*COBOL Programmer's Guide 12.2，4.33、4.34）：US7ASCII、AL32UTF8、UTF8、JA16SJIS、JA16SJISTILDE、JA16EUC、JA16EUCTILDE 和 AL16UTF16。日文字符集采用 Oracle AI Database 26ai Free 23.26.4.0.0 的映射：JDK 字符集 `windows-31j` 和 `EUC-JP` 的映射，加上 `nls.rs` 所述的 TILDE 字符集对波浪线等字符的映射、`ONE_WAY_SJIS` 和 `ONE_WAY_EUC` 的单向代码、Shift_JIS 的用户定义字符 X'F040' 至 X'F9FC'，以及对 X'EAA5' 至 X'EAFC' 和不成字符的字节的拒绝。测试：带数据库的程序 nls，以及 varsend 和 descvals；`cases.rs` 的 `literals_in_the_encoding_of_the_source`、`host_text_in_the_character_set_of_the_client`、`var_and_arraylen_of_pro_cobol`、`ansi_types_of_bytes`、`warnings_of_pro_cobol` 和 `oracle_method_4`。
- 第一个程序的参数（描述中的 `parm` 和 `parameters`，按 `given.rs` 的方式填充）：
  - `main` 把参数区域交给 `CobolSql.parameters`，它用描述中的值填充每个参数，其余部分按 `rest` 填空格、低值、初始值或未知字节；
  - `parm` 和 `parameters` 的文本按其字符在源程序编码中的字节放入，与解释器和本机代码相同（`given::text_bytes`、`give_in`；GUID-12D27CD2）：在该编码中没有代码或有多个代码的字符（∪ 在 Shift_JIS 中是 X'81BE' 和 X'879B'）以相同的消息拒绝（`CobolSql.textBytes`，它由 `Cobol.nameOf` 建立 Shift_JIS 和 EUC-JP 的代码）。`parm` 的长度在程序开始时按这些字节计算，读描述时按字符计算。national 项得到 UTF-16。UTF-8、Shift_JIS、EUC-JP、ISO-8859-1 和 US-ASCII 以外的编码拒绝非 ASCII 的文本：Java 以 `not supported in Java` 消息拒绝，而解释器会写入它们。Shift_JIS 的外字（U+E000 至 U+E757）写回 X'F040' 至 X'F9FC'，与 cobaltite-core 相同；¥、‾ 和 − 没有能解码回来的代码，与 cobaltite-core 一样被拒绝。消息按描述中的写法给出数据项名，并像 Rust 的 `{:?}` 那样写出文本（`CobolSql.printable`：Rust 转义的码位表，由测试 `debug_escapes_what_rust_escapes` 与构建它的 Rust 对照）。测试：`crates/cobaltite-java/tests/sql.rs` 的 `description_texts_*`，与解释器对照，含 ソ（X'835C'）和 表（X'955C'）；
  - 数据项与解释器相同，即 IR 数据的 `given::Item`，带有其种类、表和 BASED 记录，所以值按 `given::give_in` 的方式放入：
    - 数字放入数字项，浮点项只接受数字；
    - JUSTIFIED RIGHT 项把文本放在右端；
    - 指针和对象引用只接受其字节，在 `rest = "spaces"` 和 `"initialized"` 下为 NULL；
    - 下标指定某一次出现；`rest = "initialized"` 把 ZERO 放入每个数字项、浮点项和数字编辑项的每次出现（`Z9` 得到 ` 0`）；
    - 名字是程序中的字符，消息中也是如此；
    - 其他区域的名字，或正在填充的参数之后的参数中的名字，以解释器的措辞拒绝。
    测试：`crates/cobaltite-java/tests/sql.rs` 的 `description_parameters_*`，与解释器对照；
  - 程序只以描述给出的内容被调用：有 `parm` 时是长度的 2 个字节和文本的字节，有 `parameters` 时是每个记录的字节（其后更长的 REDEFINES 会超出这些字节），末尾省略的参数则不传。`Cobol.reach` 像解释器的 `range_at` 一样检查语句读或写的参数中的每个位置：语句必定执行到的位置在语句之前检查，其他位置在求值操作数的地方检查，例如 `K > 0 AND T(K)` 的第二部分，或 `STRING` 溢出之前的项目。措辞与解释器相同：`C goes up to byte 102, but the program was called with something of 6 bytes`、`Q is used, but the program was called without it`。测试：`crates/cobaltite-java/tests/sql.rs` 的 `description_parm_shorter_than_the_parameter` 和 `description_parameters_shorter_than_their_area`；
  - 未知字节是私用区的字符（从 `\uE000` 起），每种原因一个，所以 MOVE、STRING、UNSTRING 和 INSPECT 像搬运其他字符一样搬运它；
  - 解释器检查的地方（解释器的 `unknown.rs` 和 `strings.rs`），Java 也检查：在读数据项的语句之前（`Cobol.known`；如果下标、部分引用或地址可能使该位置不存在，则用 `Cobol.knownIfFound`，不存在的位置留给语句处理）、在条件中，以及 STRING、UNSTRING、INSPECT 和 TRIM 比较或分界之处；消息与解释器一样给出数据项的名字；
  - SQL 一侧把这些字符当作未知范围，用于带 PART 的部分文本；
  - 只有带参数的第一个程序有这些检查，其他程序的翻译不变。
  没有描述时，第一个程序没有任何参数：`main` 把这一点记入 `argumentsGiven`，运行在使用参数的语句或比较处以 `P is used, but the program was called without it` 结束（HRLHLHPDF620S001）。这样的参数的 `ADDRESS OF` 是 `NULL`，因为它不使用参数的任何字节。不一定用到所有操作数的语句，例如溢出之后的 `STRING`，只在执行到参数时才使用它。有描述时，对描述没有给出的参数也是如此。自行调用该程序的类的 Java 代码不受影响。测试：`crates/cobaltite-java/tests/first_without_parameters.rs`、`refused_when_run.rs`。
  测试：`cases.rs` 中的 `text_known_in_part`。
- Java 目前继续拒绝 `plsql = "interpreter"`：数据库和描述中的应答（`"database"` 和 `"mock"`）在 Java 中同样执行 PL/SQL 块，而 PL/SQL 解释器是可选的，排在第二位。

### JSON 和 XML

`JSON GENERATE`、`JSON PARSE` 和 `XML GENERATE` 在 Java 中的行为与 `cobaltite run` 相同：`cobaltite_description::markup` 的规则在 `CobolMarkup.java` 中逐个方法地又写了一遍。

- 语句是类的一个常量，由 serde 写出的 JSON 构成。其中有各数据项的名称、类型和位置，因此语句的代码只需给出组的存储。
- 这些语句的记录是 `Cobol.Area`，与 `EXEC SQL` 的记录一样。
- `JSON-CODE`、`JSON-STATUS` 和 `XML-CODE` 是最外层程序的字段 `jsonCode`、`jsonStatus` 和 `xmlCode`。`ON EXCEPTION` 是检查它们的 `if`。
- 手册没有定论的行为以解释器的文本拒绝，因为该文本随语句一起保存。
- 只要输入描述使存储中有任何内容未知，这些语句就会结束运行，与解释器相同。如果只剩下 `Cobol.Area` 之外的副本，Java 看不到它。

以下内容在翻译时被拒绝：

- `XML PARSE`；
- 位置或长度取决于不在末尾的 `OCCURS DEPENDING ON` 的数据项；
- 长度取决于某个数据项的组的一部分；
- 对 GnuCOBOL，`DISPLAY` 的 `NOT ON EXCEPTION`：没有 `END-DISPLAY` 时，它会取走外层语句的这个短语。

解释器的测试就是 Java 的测试：

- `crates/cobaltite-interp/tests/markup/cases.rs` 和 `unspecified.rs` 保存这些测试，用 cobc 3.2 实测的语句在 `cobc.txt` 中；
- `crates/cobaltite-java/tests/markup.rs` 包含这两个文件，用两者运行每个程序，并比较显示的内容和结束的原因。其中的 `REFUSED` 列出含有翻译所拒绝的程序的测试。

### 通过 JDBC 的数据库

有 `[database]` 及其 `connect` 时（[input.md](../using/input/databases.md#procobol-的数据库)），Java 运行时通过 Oracle JDBC 驱动执行 Pro\*COBOL 的语句（`CobolDatabase.java`）。它发送的文本和绑定变量、以及顺序，与 `run` 通过 ODPI-C 发送的相同。驱动做不到 OCI 所做的事时，程序被拒绝并说明原因，不拿别的东西代替。

- **驱动**不属于 Cobaltite。把 `ojdbc11.jar`（JDK 17 及以上）放到 class path 上；没有它时，带 `[database]` 的 `connect` 的程序在第一条交给数据库的语句处结束并说明原因。测试用的是 Maven Central 的 ojdbc11 23.26.4.0.0（`https://repo1.maven.org/maven2/com/oracle/database/jdbc/ojdbc11/23.26.4.0.0/ojdbc11-23.26.4.0.0.jar`，SHA-1 `109dbf464e05f2f1770ea05df582170f069c2d29`，Oracle Free Use Terms and Conditions 许可），对 Oracle Database Free 23.26.4。
- **`plsql`** 与 Rust 相同：`"database"`（有 `connect` 时的默认值）由数据库执行 PL/SQL 块；`"mock"`（没有 `connect` 时的默认值）由描述中的应答代替它们。`"interpreter"` 被拒绝：PL/SQL 解释器不在 Java 运行时中。
- **`kind = "oracle:V"`**：CONNECT 与 `run` 一样核对服务器的主版本；Java 从驱动的 `DatabaseMetaData` 读取它。
- **测试**是 `apps/cobaltite-cli/tests/oracle.rs` 的 `in_java_with_the_database`（`tools/oracle-test.sh`）：
  - `apps/cobaltite-cli/tests/oracle` 的每个程序被翻译、用 `javac` 编译，并连数据库运行；
  - 输出必须是 `<name>.out`，驱动的消息写法不同时是 `<name>.jdbc.out`（见下）；
  - 两个运行时都把发送的内容写进日志：`run` 用 `COBALTITE_DATABASE_LOG`，Java 用系统属性 `cobaltite.database.log`。两份日志必须相同，其中每个 ROWID 记作 `ROWID`，因为每次重建表时它都不同；
  - Java 拒绝的内容在 `REFUSED_IN_JAVA` 中，附原因。
- **语句文本的码位**（`CobolSql.Codes`，`Sql::codes`）：Java 与 `run` 一样，保留源程序或动态 SQL 宿主变量给某个字符的码位，该字符在 NLS_LANG 的字符集中有多个码位，例如 ≒ 的 X'8790'（Pro\*COBOL Programmer's Guide 12.2，4-33）。JDBC 以字符接收文本。字符集不同的数据库把该码位转换为其字符，所以 Java 与 `run` 一样执行该文本。字符集与 NLS_LANG 相同的数据库会保留码位（GUID-372A5104），所以 Java 在那里拒绝这样的文本（`codesKept`）。驱动只以 `java.lang.String` 接收语句文本（`prepareStatement`、`prepareCall`），并从 UCS2 转换（JDBC Developer's Guide 19 和 23，4.4.3，GUID-CFA6BCB6）；`oracle.sql.CHAR` 只在作为绑定值时保留字节（见[证据](../evidence/sql.md#jdbc-bytes)）。
- **宿主变量的字节**（`Bind.sent`）：字节不是 ASCII 的绑定变量文本保留其宿主变量的字节。字符集与 NLS_LANG 相同、且为 AL32UTF8（实测驱动保留字节，`CobolDatabase.DRIVER_KEEPS`）的数据库以其字符集的 `oracle.sql.CHAR` 接收这些字节，驱动按原样发送，所以不是该字符集字符的字节（AL32UTF8 的 X'FF'；`sentChars`，`tests/oracle/samecharset-bytes.cbl`，以及 Method 4 的绑定变量，`samecharset-bnddv.cbl`）在那里不被拒绝；PL/SQL 块中的除外，仍被拒绝；写入 CLOB 的 LOB WRITE 缓冲区也被拒绝，因为驱动只按字符接收 CLOB（`Clob.setString`；`samecharset-lobwrite.cbl`）。日志与 `run` 一样写出这些字节和带码位的语句文本；`dynamic_text_with_other_codes_in_java_guid_372a5104` 比较两份日志。得不到连接字符集的 Oracle ID 时，语句被拒绝，绝不改为按字符发送。测试：`cases.rs` 的 `dynamic_text_with_its_codes_guid_372a5104` 和 `tests/oracle.rs` 的 `dynamic_text_with_other_codes_in_java_guid_372a5104`。
- **驱动会转换字节的、字符集与 NLS_LANG 相同的数据库**：在 JA16SJIS 数据库上，驱动经由字符保存 `oracle.sql.CHAR` 的字节，X'8790' 存为 X'81E0'，并以 UTF-8 给出列（见[证据](../evidence/sql.md#jdbc-bytes)）；其他字符集未实测，所以只有 AL32UTF8 算作保留字节。在那里运行时按字符发送文本（`setString`，不需要 orai18n.jar），但字符保不住其字节的文本按原样发送：
  - 码位不能从其字符还原（X'8790'、X'ED40'）或不是字符（单独的 X'82'、X'4182'）的宿主变量文本，作为其字节的 RAW 放进 `NVL(UTL_RAW.CAST_TO_VARCHAR2(:n), :En)` 发送，其中 `:En` 是空文本，它的绑定使该表达式与 run 的绑定一样最多可达 32767 字节（PL/SQL Packages and Types Reference，UTL_RAW），数据库按原样得到这些字节，与 NLS_LANG 为数据库字符集时的 OCI 相同（GUID-372A5104）。`CobolDatabase.asBytes` 在文本中每个这样的绑定变量外面加上这个函数，它与 `bound` 用同一方式读引号（`quoteEnd`），所以两者看到相同的标记，注释中的也一样；日志中写的是 `run` 发送的文本（`invalid-*`）。
  - 宿主表的各行：某一行的文本这样发送时，该列所有行的文本都这样发送（`bytesSent`）；其中字节未知的文本按 NLS_LANG 字符集中的字符的字节发送（`rawBytes`），X'8790' 旁边的 X'82A0' 按其字节发送（`table-82a0`）。
  - 拒绝：超过 RAW 的 2000 字节的这种文本（`long-8790`、`table-long`），该字符集没有的字符，以及 PL/SQL 块或 CALL 中字符保不住其字节的文本，因为其绑定变量可能返回值（`call-8790`）；字符能保住字节的文本按字符送入块中（`block-82a0`）。块的宿主表的元素不被拒绝：它们按字节送入（`blocktable-8790`，见下）。
  - 没有 orai18n.jar 时，以 ORA-17056 失败的连接被拒绝并说明原因：在 JVM 中已有一次成功登录之后，ojdbc11 23.26.4 在同一 JVM 中对 JA16SJIS 数据库的第二次登录失败，例如 AT 数据库（“ORA-17056: Non supported character set”，实测）；第一次登录时，消息说明这是第一次。有 orai18n.jar 时两个都能连接；测试对每个程序都分别在有和没有它的情况下运行（`second-logon.without-orai18n.out`）。

  - 查询（游标、SELECT INTO、动态 SQL）的 CHAR 和 VARCHAR2 列按数据库所存的字节取得，由服务器给出，因为驱动没有任何办法给出它们（[证据](../evidence/sql.md#jdbc-stored-bytes-ja16sjis)）。查询被包装成 `WITH COBALTITE_RAW (C1, ..., Cn) AS (query) SELECT ... FROM COBALTITE_RAW`，每个这样的列为 `UTL_RAW.CAST_TO_RAW(Ci)`（GUID-E837A246），可能超过 RAW 的 2000 字节时为每 1000 字节一个 `DUMP(Ci, 16, start, 1000)`（GUID-A05793C9）。for_update_clause 放在外层查询之后，在那里 OF 只能指定 WITH 的列（ORA-00904）。OF 只决定哪些表的行被锁定（GUID-CFA006CA）：所以单表查询时省去 OF（`CobolDatabase.forUpdate`）。注释留在文本中，读取单词时不看注释。日志中写的是查询本身的文本（`CobolDatabase.raw`）。
  - RETURNING 把每个送入字符宿主变量的文本按数据库所存的字节取得（`returning-4182`、`returning-8790`）。returning_clause 中每个这样的表达式 `e` 以 33 个 `DUMP(TO_CHAR(e), 16, start, 1000)` 返回，对应 MAX_STRING_SIZE = EXTENDED 时 VARCHAR2 的 32767 字节（`CobolDatabase.returnedRaw`，GUID-A05793C9）：
    - TO_CHAR 把任何值变成数据库字符集的文本，与 Oracle 为字符宿主变量所做的转换相同：CHAR 数据保持原样，NUMBER 或 DATE 使用会话的 NLS 格式；
    - TO_CHAR 给出的文本不会更长，所以语句执行后不再拒绝任何东西；运行时读出的表达式个数与 INTO 不同的 returning_clause 在执行前被拒绝；
    - 日志中写的是程序的文本。
  - 块把每个文本以其包装中变量的 `UTL_RAW.CAST_TO_RAW(Qk)` 返回，即 PL/SQL 所持有的字节（GUID-E837A246；`block-4182`）。
  - 块中 VARCHAR2 的宿主表（Programmer's Guide 10.2，6-10 至 6-13）是块的包装中的局部表 `Qk`，所以其元素按字节送入和返回（`blocktable-4182`、`blocktable-8790`）：
    - 块执行前，元素由一个绑定的表取得，该表存放其字节的十六进制字符，驱动按原样发送，经 `UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW(..))`（UTL_RAW，GUID-E972F35F）转换；块执行后经 `RAWTOHEX(UTL_RAW.CAST_TO_RAW(..))`（GUID-E837A246）放回另一个绑定的表，下标不变；
    - 元素的字节就是其宿主变量的字节，X'8790' 和 X'ED40' 也一样；元素可能超过 16383 字节时，其十六进制字符放不进 PL/SQL 的 VARCHAR2，超出的字节经 `UTL_RAW.CONCAT`（GUID-D193E419）和 `UTL_RAW.SUBSTR`（GUID-B10F57A2）用第二个表送入和返回（`blocktable-long`）；
    - 局部表的元素为 8000 个双字节字符的字节数，即 16000 字节，需要更多时为 32767 字节，与 `run` 的绑定相同（第 32767 个字节放在第三个表中）；该表可以在块中出现多次；不按元素 `:k(i)` 或方法 `:k.COUNT` 而整体使用它的块在执行前被拒绝，因为局部表是自己的类型，不是参数的类型（`blocktable-whole.java.out`）。
  - 块中的 CHARF 宿主变量（PICX 的默认值）在任何数据库上都是包装中的变量 `CHAR(n BYTE)`，CHARF 的宿主表是由这种元素组成的局部表，大小为数据项的字节数，与 `run` 的绑定相同（Programmer's Guide 19c，4.1.2.2 GUID-C6E97CC3，6.6 GUID-F737A34F；`block-4182`、`blocktable-charf`、`raw_route_host_tables_of_blocks_t0358`）：
    - 驱动不能绑定 CHAR 的表：元素经由 VARCHAR2 的表送入和返回，在 JA16SJIS 的数据库上则作为十六进制字符；
    - 块赋的值比数据项长时属于 `USQ051`，与 `run` 相同（`a_longer_value_for_a_charf_table_in_a_block_usq051`）；
    - NLS_LANG 与数据库的字符集不同时，块只读取的变量是其值在数据库字符集中的字节数的 CHAR。块可能赋值的变量在块执行前被拒绝，`USQ051=measured` 时也一样，因为 PL/SQL 不告诉那里绑定的大小；元素在该字符集中字节数不同的表也被拒绝；
    - 值以数据库字符集的不完整字符结尾时（例如 JA16SJIS 的 X'82'、AL32UTF8 的 X'E3'），`run` 完整送入，但 Oracle 会从 CHAR 变量中去掉该字符（`a_charf_which_ends_with_an_incomplete_character_in_a_block_guid_c6e97cc3`）。此时块只读取的宿主变量作为块的 `IN CHAR` 参数，保留该字符，比较时补空格。块可能赋值的宿主变量，以及送入块的宿主表元素，在块执行前被拒绝；
    - 块执行前拒绝：整体使用的 CHARF 宿主表，以及 `EXEC SQL VAR` 的 CHARZ 或 LONG 的宿主表（`host_tables_of_char_which_java_refuses_in_a_block_guid_f737a34f`）。NLS_LANG 和数据库都是 JA16SJIS 时，整体使用的 STRING、VARCHAR 或 LONG VARCHAR 宿主表也拒绝（`host_tables_of_string_varchar_and_charz_in_a_block_6_11`）。CALL 之前拒绝：CALL 赋值的，或数据库没有告知参数方向的 CHARF 宿主变量，因为 CALL 没有自己的变量，而 JDBC 没有以字节为大小的 CHAR 绑定（`a_longer_value_by_call_usq051`，`binds_a_block_may_give_values_in_java_guid_edb24807`）。
  - 驱动能够绑定的文本或数字的宿主表，在块读取其元素或在多处使用其元素时，也是局部表，驱动按原样送入和取回其元素（`host_tables_of_limit_and_bulk_collect_t0686`，`a_host_table_which_a_block_only_gives_values_t0656`）。只被读取的表驱动无法取回：会失败，或返回与表中不同的字符；而且一个占位符它只能绑定一次（ORA-17041）。
    - 块只读取的表完全不返回：宿主变量保持原样。
    - 唯一的使用处得到值时，以及块整体使用该表（需要参数的类型）时，由驱动绑定表本身。只作为 INTO 的目标整体使用（如 `FETCH ... BULK COLLECT INTO`）、又在别处被读取的表是局部表。
  - 块中 RAW、VARRAW 或 LONG VARRAW 的宿主表在任何数据库上都是 `RAW(32767)` 的局部表，其元素的十六进制字符放在三个绑定的表中（第三个用于第 32767 个字节），因为驱动只绑定数字和文本的 PL/SQL 表（[证据](../evidence/sql.md#jdbc-plsql-tables-of-raw-t0656)）。整体使用它的块在执行之前被拒绝，`run` 则执行（`a_host_table_of_raw_in_a_block_t0656`）。
  - 块只给元素赋值时，不向这样的局部表（文本或 RAW）送入任何内容：此时 Oracle 把表作为 OUT，最后一个得到值的元素之前的元素返回 NULL，与 `run` 相同（`a_host_table_which_a_block_only_gives_values_t0656`）。
    - 对元素来说过长的值，在块的异常处理程序继续执行时，会在局部表中留下 NULL，而 `run` 中宿主变量保持原样。因此，带异常处理程序的块执行后，元素为 NULL 时，无论由什么造成，Java 都在块执行后拒绝，数字的表和由驱动绑定的表除外。只声明异常的块没有处理程序（`an_element_which_is_null_after_a_block_with_a_handler_in_java`、`the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3`）。
  - 对于调用的参数，Java 查明形参的模式，`run` 则不需要（`the_mode_of_a_parameter_by_the_data_dictionary_guid_1f535054`；[证据](../evidence/sql.md#jdbc-parameter-modes)）：
    - 块中声明的子程序：按其声明；
    - 存储的子程序：按 `DBMS_UTILITY.NAME_RESOLVE`（也解析同义词；PL/SQL Packages and Types Reference 19，GUID-4A02342B）找到的对象的 `ALL_ARGUMENTS.IN_OUT`（Database Reference 19，2.72，GUID-1F535054）。块每次执行前为其所有参数只询问一次，且仅在块自身不能说明时询问；结果不保留，因为程序运行期间例程可能被替换；
    - 否则让数据库编译该块，这能判断出 IN 参数，但不能区分 OUT 与 IN OUT。
  - 下列情况模式不可知：数据库链接上的例程，该位置或该名称的形参模式不同的重载例程，以及块可能用于其他对象的名称。此时 Java 拒绝：
    - 块执行之前：整体使用的宿主表。可以在块中把其元素 `:k(i)` 复制到形参类型的表中；
    - 块执行之后：局部表中原样返回、且位于块中最大下标之前的元素；其后有值的元素在两种情况下都保持不变。
    - `FOR J IN 1 .. 3 LOOP P(:V(J)); END LOOP` 这样的循环与数字下标一样写明了其元素，这些元素都不会被拒绝，因为每个元素的值就是其调用留下的。循环的边界须是数字或块只读取的宿主变量，并且循环和其中的调用肯定执行：它们不在 `IF`、`CASE`、其他循环或子程序中，块没有异常处理器，也没有 `EXIT`、`CONTINUE`、`GOTO` 或 `RETURN` 能离开它们。
    - 下标是其他写法 `P(:V(I))` 时，最大下标不可知，每个原样返回的元素都会被拒绝。
  - LONG 列（SQL 的任何函数都不接受它）和游标变量（其查询在打开它的块中）通过 DBMS_SQL 读取，每个文本按 PL/SQL 所持有的字节取得（`longcolumn-4182`、`curvar-4182`、`dbms-4182`；PL/SQL Packages and Types Reference 19，DBMS_SQL）：
    - 带 LONG 列的查询在块中作为 REF CURSOR 打开，游标变量是其块的包装中的局部 REF CURSOR；之后由 TO_CURSOR_NUMBER 把它变成 DBMS_SQL 的游标（GUID-C105E213）；
    - DESCRIBE_COLUMNS2（GUID-D78D23FA）给出其类型（列名超过 32 字节时，例如表达式的列名，DESCRIBE_COLUMNS（GUID-E7924792）报 ORA-06502）；有 CHAR、VARCHAR2 或 LONG 列、其余只有 NUMBER 列时，在那里定义每一列（DEFINE_COLUMN，GUID-7D8E4D94），每个文本（LONG 也一样）定义为 32767 字节的 VARCHAR2；否则由 TO_REFCURSOR（GUID-6006977D）把它变回 REF CURSOR；
    - 每次 FETCH 是一个带 FETCH_ROWS 的块，把每个文本以 `UTL_RAW.CAST_TO_RAW`（GUID-E837A246）返回，送入 PIC N 时用 TO_NCHAR；超过 32767 字节的 LONG（COLUMN_VALUE 以其“截断之前”的 actual_length 或 column_error 中的 ORA-01406 表明，GUID-4BD2A96C）在取得任何字节之前被拒绝（`longbig-4182`：40000 字节的 LONG 给出 ORA-01406，actual_length 为 32767，用 Oracle Free 23.26.4 实测，所以消息说“超过 32767 字节”）；LONG 送入 PIC N 只在有行时被拒绝，与 `run` 相同（`picn-long-4182`）；
    - 这些块中的错误去掉 SYS.DBMS_SQL 和块本身的 ORA-06512 行，因为 OCI 直接执行查询，SQLERRMC 中没有这些行；查询调用的函数的行保留，与 `run` 相同（`dbms-error-4182`）；TO_CURSOR_NUMBER 之后的错误在抛出前先关闭该游标；
    - 这些行从最内层的调用向外排列，所以只去掉最后的行：末尾没有单元名的行（运行时的块），然后是 SYS.DBMS_SQL 的行；它们之前没有单元名的行（程序的块用动态 SQL 打开的查询的 WITH 中函数的行）保留（`curvar-with-4182`）。带这种函数的游标查询不在运行时自己的块中打开，因为那里的行无法与函数的行区分：它与其他查询一样处理（`raw`，有 CHAR 数据时在那里被拒绝，`raw-withfunction`）；
    - LONG 不用 DEFINE_COLUMN_LONG 和 COLUMN_VALUE_LONG 读取：FETCH_ROWS 与定义不在同一次调用中时（每次 FETCH 都是如此），对于第二行 LONG 为 NULL 的两行，它们没有给出第一行的任何字节（用 Oracle Free 23.26.4 实测）；
    - NOT FOUND 之后不再发送 FETCH_ROWS，因为 DBMS_SQL 此时会引发 ORA-01002（用 Oracle Free 23.26.4 实测）；CLOSE 发送 CLOSE_CURSOR；
    - DBMS_SQL 不告知组函数忽略了 NULL：有组函数的查询的 SQLWARN2 此时是点 `USQ115`（[无法得知的标志](../using/input/sqlca.md#无法得知的标志)；测试 `flags_of_rows_which_java_gets_through_dbms_sql_8_9_usq115`）；
    - 关闭的游标变量（`curvar-shared`），或在 COMMIT WORK（它在数据库中保留游标打开）之后被块再次打开的游标变量（`curvar-commit`），丢掉其行；打开它的块的语句，其 REF CURSOR 可能仍被其他游标变量读取，只在没有游标变量再读取时才关闭。
  - 拒绝：驱动只按字符给出下列文本，运行时的包装也够不到它们。这种文本末尾的 JA16SJIS 首字节会无声无息地丢失，因为服务器为驱动转换成 UTF-8 时会丢掉它（GUID-B53EF51C）。NULL 不被拒绝。
    - 可滚动游标的 LONG 列、WITH 中带函数的查询的 LONG 列，或与定位符或 CHAR、VARCHAR2、LONG、NUMBER 以外类型的列并列的 LONG 列（`longscroll-4182`、`longwith-4182`、`longdate-4182`）；对于可滚动游标，`run` 在 FETCH FIRST 时得到 SQLCODE -24390（`longscroll-4182.out`），Java 则拒绝该 FETCH；
    - 与这种其他类型的列并列的游标变量的 CHAR 数据列（`dbms-4182.java.out`）；
    - 带文本绑定变量的 CALL，它按原样绑定例程的变量，所以无法在其外面加函数：静态的、动态的（PREPARE 和 EXECUTE USING）以及与游标变量并列的（`call-82a0`、`call-dynamic-82a0`、`call-curvar-82a0`，`.java.out`）。
  - 拒绝：多表查询的 FOR UPDATE，因为不知道连接的 WITH 的 FOR UPDATE 锁定的行是否就是查询本身锁定的行（`raw-forupdate.java.out`）；以及 WITH 中带有函数的查询，Oracle 不在另一个 WITH 内接受它（`raw-withfunction`）。
  - 数据库按字符保存的值（CLOB、NCHAR、NVARCHAR2 或 Oracle 生成的文本），Oracle 给出每个字符唯一的码位，U+2252 为 X'81E0'，Java 也一样（`Value.held`；`held-8790.cbl`）。
  - 测试：`tests/oracle-sjis` 的 68 个程序（`tests/oracle_sjis.rs` 的 `two_codes_of_one_character_in_ja16sjis`），每个在 Java 中与 `run` 相同或被拒绝（`<name>.java.out`）。
- **消息和列名**：驱动在任何数据库上都以字符给出错误消息（SQLERRMC、`CALL "SQLGLM"`）和 DESCRIBE 的列名，而 Pro*COBOL 取得字符集与 NLS_LANG 相同的数据库所存的字节（GUID-372A5104）。在那里 Java 拒绝含有多个码位的字符或 U+FFFD 的消息和列名（`charactersOfTheDatabase`），只看 SQLERRMC 或 MSG-TEXT 存入的部分；由 `tests/oracle-sjis` 的 `glm-8790.cbl`、`glm-long.cbl`（在 SQLERRMC 的 70 字节之后，不拒绝）和 `name-8790.cbl` 测试。
- **来自数据库的文本的字节**（`Value.chars`，即 Rust 的 `Value::Chars`）：在字符集与 NLS_LANG 相同的 AL32UTF8 数据库上（`Database.carriesBytes`），运行时用 `getBytes` 取得数据库所存的字节（见[证据](../evidence/sql.md#jdbc-bytes)）：CHAR、VARCHAR2 和 LONG 列，RETURNING 的文本，以及块或 CALL 在绑定变量中返回的值。它们走与 `run` 相同的路径：
  - 按原样放入 PIC X、VARCHAR 以及字符的外部数据类型（已测试 CHARF 和 STRING），在字符之前截断，指示符计字节数（Pro\*COBOL Programmer's Guide 10.2，4-19）；Method 4 和 ANSI 描述符也一样，WHERE CURRENT OF 的 ROWID 是 ASCII，也照样可用。
  - 放入数值以及 EXEC SQL VAR 的 NUMBER、VARNUM 和 DATE 时严格按字符读取：不是该字符集字符的字节，或不是其字符唯一码位的码位，被拒绝（12.2，4-33，4-34；已测试数值）。放入 PIC N 的列则按国家字符集定义（使用国家字符 form of use 的 `defineColumnType`、`getNString`），与 `run` 相同（14.8.5；[字符集](../using/input/sqlca.md#字符集)）。
  - 不按字节：NCHAR 和 NVARCHAR2（两个运行时中都是国家字符数据）；DATE 和 RAW（由数据库做成文本）；CLOB，驱动只按字符给出（`getString` 以及 LOB READ），字节未知时被拒绝（`Value.charData`）；块返回的宿主表元素，驱动按字符给出（`getPlsqlIndexTable`），字节未知时由 `tableTexts` 拒绝。测试：`tests/oracle/samecharset-table.cbl`，其中的 X'FF' 在 `run` 和编译后的程序中按字节取得，Java 拒绝。
  - 测试（在 AL32UTF8 下使用不是 UTF-8 的 X'E38182FF'）：
    - `tests/oracle/samecharset-bytes.cbl`：SELECT、FETCH、RETURNING、块、VARCHAR 和截断，`run`、编译后和 Java 结果相同；
    - `tests/oracle/samecharset-paths.cbl`：UPDATE 和 DELETE WHERE CURRENT OF，EXEC SQL VAR 的 CHARF 和 STRING，Method 4，以 SELECT 和 LOB READ 取得字符组成的 CLOB；
    - `tests/oracle/samecharset-ansi.cbl`：FETCH INTO ANSI 描述符和 GET DESCRIPTOR DATA；
    - `tests/oracle/samecharset-clob.cbl` 和 `samecharset-lobread.cbl`：含 U+FFFD 的 CLOB，只有 Java 拒绝；
    - `tests/oracle/samecharset-bytes-picn.cbl`：按国家字符集放入 PIC N，X'FF' 按 Oracle 的转换成为 U+FFFD，三者相同；
    - `tests/oracle/samecharset-number.cbl`：放入数值，三者都是 SQLCODE -3400。

**PL/SQL 块被放在运行时自己的块里发送。** JDBC 无法绑定在块中出现多次的占位符（按序号绑定为 ORA-17041，每处都绑定为 ORA-01006），而且对块只读取的绑定变量返回 NULL，OCI 则保持原值。所以每个占位符 `:k` 变成同样长度的局部变量 `Qk`，按其类型声明，通过运行时自己的绑定变量设值和取回：

```sql
DECLARE Q1 NUMBER := :i1; Q2 VARCHAR2(8191 CHAR) := :i2; BEGIN <块，:k 换成 Qk> :o1 := Q1; :o2 := Q2; END;
```

- 前缀放在块的第一行。所以错误的行号就是程序中块的行号，运行时给出的列号与 `run` 相同。错误在 SQL 语句中时，那是 PL/SQL 由该语句生成的文本中的列号，其中每个绑定变量写作 `:B1 `（在 Oracle Database Free 23.26.4 上实测，`the_column_of_an_error_in_sql_of_a_block_t0626`）。
- 自身带有 RETURN 语句的块作为局部过程的主体：`PROCEDURE COBALTITE_RB IS BEGIN <块> END; BEGIN COBALTITE_RB; :o1 := Q1; END;`，因为 RETURN "exits its own block and all enclosing blocks"（PL/SQL Language Reference 19，8），否则值不会返回（`a_block_which_ends_by_return_gives_its_values_back`）。因 CHARF 以不完整字符结尾而带有 `IN CHAR` 参数的块也是如此。错误中去掉该调用的 ORA-06512 行；这种块中的 `DBMS_UTILITY.FORMAT_CALL_STACK` 比 `run` 多一行，其他块中的行与 `run` 相同（`a_block_without_return_has_the_call_stack_of_run`）。
- `Q` 是块中没有任何名字以它加数字构成的字母；所有字母都被这样用到的块被拒绝。
- 块设置的值只在块无错结束时取回，与 ODPI-C 相同（它只在 execute 成功后读取绑定变量）。块设置 `:N` 后出错时，`N` 保持原值（`tests/oracle/plsql.cbl` 的最后一个用例）。
- 游标变量，以及不是局部表（见上文）的宿主表照原样绑定；在块中出现多次的被拒绝。

**错误消息是驱动的。** 照原样记录，不做修改：

- JDBC 写 `ORA-n: text`、一个空行，然后是错误页面的 URL；OCI 写 `ORA-n: text`，然后是 `Help: ` 和 URL。
- 所以文本短于约 70 个字符时，`SQLERRMC` 的前 70 个字符不同：JDBC 为 `ORA-00922: missing or invalid option\n\nhttps://docs.oracle.com/error-he`，ODPI-C 为 `ORA-00922: missing or invalid option\nHelp: https://docs.oracle.com/err`。`SQLCODE` 相同。体现这一点的程序是 commit、forupdate、hosttab、loop、plsql 和 subquery（它们的 `.jdbc.out`）。rowidget-delete 的 `.jdbc.out` 是拒绝：驱动在 DELETE 之后不给出 ROWID。
- ORA-17000 到 ORA-17999 是驱动自身的错误（JDBC Developer's Guide 23，"JDBC Error Messages"），不是数据库的。它们被拒绝，与 ODPI-C 的 DPI- 错误相同。

**取行。** 每次取一行。DATE、RAW、BINARY_FLOAT 和 BINARY_DOUBLE 作为数据库生成的文本取得，与字符宿主变量相同，也与 `cobaltite run` 相同：

- DATE 按会话的 NLS 格式（Pro\*COBOL Programmer's Guide 23，4.12），RAW 和 LONG RAW 为十六进制字符（4.13.5），BINARY_FLOAT 1.5 为 `1.5E+000`，而不是 `Float.toString` 的结果。
- 游标：由驱动的 `defineColumnType` 把 DATE 和 RAW 定义为文本，LONG RAW 作为 LONG。驱动会忽略 BINARY_FLOAT 和 BINARY_DOUBLE 的定义（`getString` 给出 `1.5`，用 ojdbc11 23.26.4 实测），所以它们与下面的游标变量一样转换。
- 块打开的游标变量：驱动不会再次定义其列（ORA-17028，用 ojdbc11 23.26.4 实测），因此 `CobolDatabase.convertedCell` 把 DATE、BINARY_FLOAT 或 BINARY_DOUBLE 原样（`getOracleObject`）送回 `SELECT CAST(:1 AS VARCHAR2(4000)) FROM DUAL`，放入 `PIC N` 时用 `NVARCHAR2`；RAW 和 LONG RAW 由 Java 自己写成十六进制字符。这个查询不写入数据库日志，因为 `run` 不发出这样的请求（`tests/oracle/curvar-text.cbl`、`picn-curvar-*.cbl`）。
- 放入 `EXEC SQL VAR ... IS RAW`、`VARRAW`、`LONG RAW` 或 `LONG VARRAW` 宿主变量的 RAW 或 LONG RAW 列不加定义，以 `getBytes` 取得其字节，与 `run` 相同，游标变量也一样；与同一游标或游标变量的另一个 FETCH 以不同方式放入某列的 FETCH 与 `run` 一样被拒绝；RETURNING ... INTO 为这种宿主变量注册 RAW（`Types.VARBINARY`）并取得其字节，与 `run` 相同；在 PL/SQL 块中它是包装块的局部变量 `RAW(32767)`，在 CALL 中注册为 RAW，其字节与 `run` 一样返回，但超过 32767 字节的在块发送之前被 Java 拒绝；VARRAW 或 LONG VARRAW 的组与 `run` 一样取得字节及其个数，但收到的字节少于其数据区时 Java 拒绝该语句（USQ078；这是 Java 与编译程序的限制，`run` 只把其余部分标记为未知，拒绝读取它的程序）：Java 运行时按整个字段记录未知标记，精确的标记是解决办法；TYPE 为 15、23、24 或 95 的 ANSI 描述符项与 `run` 一样，取得 OPEN 时定义为文本的十六进制字符所表示的字节，没有 DATA、由 GET DESCRIPTOR 读取的这种 TYPE 的项以及这种 SELDVTYP 的 SQLDA 缓冲区也一样（[sql.md](../using/input/sql.md#procobol-的-exec-sql-var-与-arraylen)）。
- PL/SQL 之外超过 32766 个字符的 CHARF 绑定变量（例如用于 LONG 列）在 Java 中于语句发出前被拒绝（“not supported in Java yet”）：Java 用 setFixedCHAR 绑定 CHARF，Oracle JDBC 驱动在超过 32766 个字符时失败（ORA-17157），而绑定其他文本所用的 setString 和 setCHAR 能接受 40000 个字符（以 ojdbc11 在 Oracle Database Free 上实测，`the_text_binds_of_the_jdbc_driver_ora_17157`）。`run` 和编译程序通过 ODPI-C 绑定它，使用应答时 Java 与 `run` 相同（`tests/oracle/indminus2-long.cbl`）。
- Java 在语句发出前拒绝的其他长文本（“not supported in Java yet”；[interpreters.md](../using/input/interpreters.md)）：
  - 块或 CALL 中超过 32767 字节的文本或 CHARF；
  - 超过 16383 个字符，或超过 32764 字节 UTF-8 的 PIC N；
  - run 以至多 32767 字节绑定、但在数据库字符集中超过 32767 字节的文本。
- 在 SQL 语句中，Java 把文本绑定的大小告诉驱动，使含有它的表达式能与 `run` 中一样长（`the_declared_size_of_a_text_bind_t0623`），在 PL/SQL 块内也是如此（`a_text_bind_in_sql_of_a_block_t0626`；被拒绝的内容见 [interpreters.md](../using/input/interpreters.md)）。
- 在 JA16SJIS 数据库上，块中超过 16383 个字符的文本需要 orai18n.jar（没有它时驱动报 ORA-17056；`a_text_in_the_set_of_the_database_t0605`）。
- `n` 为 0 或负数的 `FETCH ABSOLUTE n` 为 NOT FOUND，与 OCI 相同；JDBC 会把负的 `n` 从末尾数起。

**绑定变量的类型。** 绑定变量按数据库接收的类型发送，与通过 OCI 相同（`BindKind`）：`Text` 作为 VARCHAR2，`Number` 作为 NUMBER，`EXEC SQL VAR ... IS DATE` 或 `... IS BOOLEAN` 的宿主变量（Pro\*COBOL Programmer's Guide 10.2，4-4，4-34；23，4.1.2.24）作为 DATE（`java.sql.Timestamp`）或 BOOLEAN。公元 1 年之前的 DATE 被拒绝，因为 `java.sql.Timestamp` 没有公元前年份。在块的包装（`CobolDatabase.wrapped`）中，绑定变量的局部变量按其类型的类型声明：`NUMBER`、`DATE`、`BOOLEAN`，国家字符文本为 `NVARCHAR2(16383)`，文本为经由 OCI 时 PL/SQL 所有字节数的 VARCHAR2：NLS_LANG 与数据库字符集同为 AL32UTF8 时为 `VARCHAR2(32764 BYTE)`，同为 JA16SJIS 时为 `VARCHAR2(16382 BYTE)`，字符集不同时为 `text_bind` 的字节数，未实测字符集的数据库为 `VARCHAR2(8191 CHAR)`。数据库日志按名字写类型：`["5","Number"]`。块中的 DATE 或 BOOLEAN 宿主表被拒绝，与 Rust 相同。

**最后一行的 ROWID（`SQLROWIDGET`）。** OCI 把 `INSERT`、`UPDATE` 或 `DELETE` 最后修改的那一行的 ROWID 保存在 `OCI_ATTR_ROWID` 中（Pro\*COBOL Programmer's Guide 10.2，4-27）。JDBC 没有这个属性；驱动通过 DML returning 取得 ROWID（Oracle JDBC Developer's Guide 19c，"Retrieval of Auto-Generated Keys"，3-4 到 3-6；23，"DML Returning"，4.6）：

- `INSERT ... VALUES` 和 `UPDATE` 以 `Statement.RETURN_GENERATED_KEYS` 执行，驱动自己附加 `RETURNING ROWID INTO :1`；数据库日志中的文本仍是程序的文本。用 ojdbc11 23.26.4.0.0 对 Oracle Database Free 23.26.4 实测：`INSERT ... VALUES` 给插入行的 ROWID，`UPDATE` 按处理顺序给每一修改行的 ROWID；其中最后一个是 OCI 给出的 ROWID（五行 `UPDATE ... WHERE K >= 1` 给出 5 那一行，`WHERE K <= 2` 给出 2 那一行，与通过 OCI 相同）。
- 只有程序调用 `SQLROWIDGET` 时，生成的 `main` 才设置 `CobolSql.rowidUsed`；其他程序不带这个标志运行。
- 未覆盖、因此之后的 `SQLROWIDGET` 被拒绝（如同数据库没有给出 ROWID）：`DELETE`（驱动不给键）；`INSERT ... SELECT` 和 `INSERT ALL`（带标志时以 ORA-03048 和 ORA-03049 失败，因为驱动在 Oracle 不接受的地方附加 `RETURNING ROWID`）；`RETURNING`（不能与自动生成的键合用，23，4.6.4）；PL/SQL 块、`CALL` 和查询（OCI 在那里也不给）；宿主表（`execute_many`）。
- 尚未翻译：默认运行时上下文，即 `BY VALUE` 的 0，或 `OMITTED`、`NULL` 的空地址（[input.md](../using/input/sql.md#sqlrowidget)），因为 `CobolSql.sqllib` 还不知道实参是怎样传递的。

**带数据库的 LOB。** 通过 OCI 时，LOB 定位符是数据库的 LOB（`BindKind::Locator`）；通过 JDBC 时，是驱动的 `oracle.sql.BLOB`、`CLOB`、`NCLOB` 或 `BFILE`。LOB 语句在 PL/SQL 块中调用 `DBMS_LOB`，与 `oracle.rs` 相同（Pro\*COBOL Programmer's Guide 10.2，13-8 至 13-19）。测试是程序 lob、loberr、lobfile 和 lobload：带数据库时 Java 显示相同的输出，并向数据库日志写相同的行。LOB 定位符的宿主表（程序 lobtab）在 Java 中尚未实现，因而拒绝；Rust 已实现。用 ojdbc11 23.26.4.0.0 对 Oracle Database Free 23.26.4 实测：

- 驱动按绑定变量在块中首次出现的顺序绑定，与 OCI 相同，所以 `CobolDatabase` 的包装把 LOB 放在最前（`:1`）。
- 块要修改的每个 LOB 绑定变量（IN OUT）都注册为 OUT 并以 IN 绑定；只作 IN 的不注册，也不读回：只以 IN 绑定的临时 LOB，`DBMS_LOB.WRITE` 以 ORA-22922 失败；值为临时 LOB 的 IN LOB 参数，驱动自身的 `getObject` 失败（`ArrayIndexOutOfBoundsException`）。所以 `APPEND`、`ASSIGN` 和 `COPY` 只回写目的方。
- `EMPTY_BLOB()`、`EMPTY_CLOB()` 和 `CAST(EMPTY_CLOB() AS NCLOB)` 给出 `ALLOCATE` 的空 LOB；驱动把最后一个作为 `oracle.sql.CLOB` 给出，由 `oracle.sql.NCLOB(CLOB)` 包装。BFILE 是 `oracle.sql.BFILE`，用驱动的 `setBfile` 绑定；它的 DIRECTORY 和 FILENAME 取自驱动的 `getDirAlias` 和 `getName`。
- `RETURNING ... INTO` 定位符时注册 LOB 类型的返回参数；`RETURNING`、`SELECT INTO` 和 `FETCH` 进定位符的 LOB 是各行的定位符。
- BFILE 的 `CHUNKSIZE` 以 Pro\*COBOL Programmer's Guide 10.2 Table 13-3 的理由拒绝，与 Rust 相同；`DBMS_LOB.GETCHUNKSIZE` 本身不接受 BFILE（PLS-00306）。
- 与 Rust 通过 OCI 相同，带数据库的 `ENABLE BUFFERING`、`DISABLE BUFFERING` 和 `FLUSH BUFFER` 被拒绝，因为 LOB Buffering Subsystem（Pro\*COBOL Programmer's Guide 10.2，13-7）两种客户端都没有。

**在 Java 中拒绝，因为驱动的做法与 OCI 不同**（用 ojdbc11 23.26.4.0.0 实测）：

| 内容 | 通过 OCI | 通过 JDBC |
|---|---|---|
| TIMESTAMP 或 INTERVAL 列放入字符 | 会话的 NLS 格式（Programmer's Guide 23，4.12） | 驱动自己的格式，不接受 `defineColumnType`。可用 `TO_CHAR` 转为文本 |
| BLOB 列放入字符 | ORA-00932（SQL Language Reference 23，Table 2-9） | 驱动自己的错误 ORA-17004 |
| `CALL` 的 IN 参数 | 绑定变量保持原值 | NULL，与例程设为 NULL 的相同。因此 Java 在 `CALL` 之前用 `DBMS_SQL.PARSE` 询问数据库，带有值的绑定变量的参数是不是 IN，只把其他的注册为 OUT 参数；数据库没有告知时，在执行之前拒绝这个 `CALL`。文本含有只属于 SQL 的函数（如 `DECODE`）的 `CALL`，在执行之前拒绝，可用 `CASE` 解决；使用 PICX=CHARF 的 `PIC X` 时同时改写为块（[预编译的 CALL](../using/input/databases.md#procobol-prepared-call)；`a_prepared_call_with_the_database_6_16_9_22`、`parameters_of_a_call_which_the_database_does_not_tell_9_23`） |
| 块只读取的空文本（长度为 0 的 VARCHAR、`PICX=VARCHAR2` 时全为空格的 PIC X）或长度为 0 的 VARRAW | 保持为空 | NULL，与 PL/SQL 中一样。块只读取它时 Java 保持其为空，调用的参数则按形参的模式（见上文）判断。宿主表的元素作为 OUT 或 IN OUT 参数时，在 `run` 为 NULL 之处也为 NULL。模式不可知时，空文本在块之后被拒绝；这种局部表的空元素也一样，除非编译该块表明形参不是 IN，且该元素或其后的某个元素肯定被调用使用（`an_empty_text_which_a_block_only_reads_t0662`） |
| `DELETE`、`INSERT ... SELECT`、`RETURNING` 或宿主表之后的 `SQLROWIDGET` | 该行的 ROWID（`OCI_ATTR_ROWID`） | 没有 ROWID：调用时拒绝 |
| `DESCRIBE OUTPUT` 中的 `NCHAR` 和 `NVARCHAR2`（程序 ansinat） | 按字节计的 OCTET_LENGTH（`OCI_ATTR_DATA_SIZE`；Programmer's Guide 10.2，10-12、10-13） | 不给出字节数：拒绝 |
| 块只读取的宿主表 | 元素保持原样 | 经局部表或 IN 参数，结果相同；驱动无法取回它，所以整体使用而模式不可知的表在块执行前被拒绝（`an_empty_text_which_a_block_only_reads_t0662`） |
| CHARF（`PICX=CHARF`）宿主表对应 VARCHAR2 的 PL/SQL 表 | PLS-00418（Programmer's Guide 10.2，6-11，Table 6-1） | 整体使用时在块之前被拒绝，因为驱动会把它绑定为 VARCHAR2 的表 |
| 不告知行数的带宿主表的 `INSERT`、`UPDATE`、`DELETE` 或 `MERGE` | `SQLERRD(3)` | `Statement.SUCCESS_NO_INFO` |

### 数字和算术

- **数字**按其值的范围为 `int`、`long` 或 `BigDecimal`。文本保存时去掉末尾的空格。
- **`COMP-1` 和 `COMP-2`** 按 GnuCOBOL 的规则为 `float` 和 `double`。
  - Java 会对每个结果舍入，所以由它们计算出的结果是带全部数字的 `BigDecimal`（`Cobol.exact`），`Cobol.toDouble` 截去放不下的部分。
  - 只有程序知道这种数有多少位小数，所以需要它的商是 `Cobol.quotient`，构成商的各部分用 `setScale` 得到其小数位（`Translator::exact`）。
  - `Cobol.compareFloating` 用于略有差异时也视为相等的两个数据项或字面量。
  - 作为字符时，它们就是数的字节（`stored.rs` 中的 `Format`）。
  - 对 Micro Focus，`DISPLAY` 以带指数的形式显示它们，分别有 8 位和 18 位数字，例如 `-.12500000E-01`（`Cobol.showWithExponent`）。
  - 对 Micro Focus，IR 拒绝用它们计算和比较，因为没有手册说明如何进行（[semantic-rules.md](../../execution/semantic-rules.md)），所以它们只被传送、显示以及在组项中使用。
- **IBM 的浮点**是十六进制的，是一个 `HexFloat`（`hexadecimal.rs`）。如果表达式中某部分是浮点，或接收结果的数据项是浮点，则全部用浮点计算，与 IBM 相同。`SQRT` 等函数也是如此。数字与解释器的相同，因为两者都舍入到最近的数。IBM 出现长度溢出（size error）的地方有 `HexFloat.SizeError`，它结束程序，或为 `ON SIZE ERROR` 而被捕获。`HexFloat` 保存它由之生成的字节，因为组项的 `MOVE` 可能给它任何结果都不会有的字节。
- **没有精确结果的函数**，例如 `SQRT`，在 `Functions.java` 中，带有解释器对 GnuCOBOL 给出的数字：最多 96 位，按 `elementary.rs` 中的方法计算。`HexFloat` 使用相同的级数，并舍入到自己的位数。对 Micro Focus，十三个函数（`SQRT`、`EXP`、`EXP10`、`LOG`、`LOG10`、`MEAN`、`MEDIAN`、`MIDRANGE`、`VARIANCE`、`STANDARD-DEVIATION`、`ANNUITY`、`PRESENT-VALUE` 和 `RANDOM`）的每个结果都在 40 位寄存器中计算，在 `Functions.mfMean`、`mfMedian`、`mfMidrange`、`mfVariance`、`mfStandardDeviation`、`mfAnnuity`、`mfPresentValue` 和 `mfPresentValueOfAll` 中（用 `Cobol.forty` 和 `Cobol.fortyQuotient`），初等函数如上所述由 `Cobol.forty` 截到 40 位；十三个函数的结果都由 `Cobol.thirtyNine` 截到 39 位。其他 Micro Focus 算术仍然截到 40 位。
- 指数不是整数字面量的**乘方**，对 GnuCOBOL 是 `Functions.power`，指数为整数时带全部数字，否则带函数的数字，与 `exact.rs` 中相同。负数的带小数的乘方是 `Functions.NoPower`，它像除以零一样被捕获。有 `ON SIZE ERROR` 时，语句在 `try` 中（`compute_parts_checked`）。零的零次方存为一，但在那里仍是长度溢出：此时 `Functions.power` 设置 `Functions.zeroPower`，语句事先把它设为 false。
- **下标 ALL** 是所有出现的流，为函数做成数组（`functions.rs` 中的 `every`）。
  - 对 IBM，求和的每一步在小数点前的位数不超过最大位数（30）减去各实参的小数位数后所剩的位数，与解释器相同。在和或范围可能更多的地方，`HexFloat.carriedSum` 和 `HexFloat.carried` 截去最前面的位并给出警告（[影响](../using/other-results.md#中间结果超过-30-位)）。
  - 对 IBM，其他实参与其他地方一样计算，带每一步的位数。
  - 在 IBM 用浮点计算函数的地方（对浮点数据项，或对 `MEAN` 等），它是 `HexFloat[]`（`hexadecimal.rs` 中的 `every_hexadecimal`、`all_arguments`）。
- **对返回数字的函数的 DISPLAY** 像 GnuCOBOL 那样用 `Cobol.shownComputed` 显示：能容纳它的二进制数的位数，或者所需的位数。`MAX`、`MIN` 和 `MEDIAN` 显示它们所对应的那个实参，也包括下标 ALL 所代表的实参：`shown_arguments` 生成 `DISPLAY` 对每个实参所显示内容的 `String[]`，其中出现的路径代替数据项（`occurrence`）。`MEDIAN` 只有在实参个数为奇数时才如此，取相同者中的第一个（`Functions.shownMedian`）。
- **RANDOM** 给出与解释器相同的数。一次运行中的所有程序从同一个状态继续，该状态初始为零。每条语句只调用它一次。在 `DISPLAY` 显示 `MAX` 或 `MIN` 的实参而其中有 `RANDOM` 的地方，先计算位置，然后恢复状态，再为显示的内容重新计算实参，与解释器相同（`Functions.pickedAgain`）。
- 在**编译器的规则**有影响的地方，以 `self.ir.rules` 询问它们。
  - 使用精确算术（GnuCOBOL）时，商带有其目标所需的小数位，如果除数是 100 这样的字面量则带全部小数位。如果还要由它计算其他内容，它有 38 位小数，如果被除数的小数位多于除数，则更多（`decimals_of`）。在这取决于函数（例如 `NUMVAL`）结果的地方，程序会像对浮点那样去判断。
    - 除以零在那里不改变任何东西，成为一个 `if`。如果还有可能结束程序、耗时较长或是 `RANDOM` 的函数，就无法事先测试：此时它是 `Functions.DivisionByZero`，会被捕获（`unless_any_is_zero`）。
    - 对 Micro Focus（`run.division-by-zero = "undefined"`，来自 `CHECKDIV"ANSI"`、`CHECKDIV"ISO2002"` 或 `NOCHECKDIV`），没有 `ON SIZE ERROR` 的除以零结果未定义（Z6vC1BSsRIsd7rmAXRBZ4A、HRCDRHCDIR1U）。此时 `if` 带一个 `else`，抛出解释器的拒绝（`refuse_otherwise`），捕获 `Functions.DivisionByZero` 时也抛出它；只有 `Functions.NoPower` 仍被捕获。
    - `MOD` 和 `REM` 中的零在那里结束程序，带 `ON SIZE ERROR` 时也是如此。
  - 对 Micro Focus，每个结果都截断为 40 位，商也是如此（`Cobol.forty`、`Cobol.fortyQuotient`）；它的 `COMP-5` 和 `COMP-X` 在结果装得下其字节时保留整个结果（`stored_as`），超出时没有 `ON SIZE ERROR` 的长度溢出会结束程序（见下）；`ON SIZE ERROR` 按其图像判断。
    - `BINARY(n)`、`COMP-5(n)` 和 `COMP-X` 按 IR 存放它们的方式声明（`number_of_item`）。
    - 乘方先精确计算，再截断为 40 位，指数为负时再用 1 除以它（`Functions.fortyPower`）；0 的不大于零的乘方是 `Functions.NoPower`，作为长度溢出错误被捕获。
- **有多个目标的长度溢出**设置一个 `boolean sizeError`，最后按它选择 `ON SIZE ERROR`。放不下的目标、或其自身的除法除以零的目标保持原样，其他的照常存储。`ADD` 和 `SUBTRACT CORRESPONDING` 的各对共用这个标志。带 `ROUNDED` 或 `ON SIZE ERROR` 的 `DIVIDE ... REMAINDER` 做两次除法，因为余数是未舍入的商的余数；商长度溢出后，只有 GnuCOBOL 仍存储余数（`divide_by_store`）。对带 `P` 的图像，只检查和存储它的数字；对数字编辑项，检查其图像中小数点前的位数（`checked_value`）。
- **没有 `ON SIZE ERROR` 且值未定义的长度溢出**以 `run` 的消息结束程序（IR 的 `Unchecked`，[semantic-rules.md](../execution/semantic-rules.md#micro-focus)）。
  - 翻译这样的语句时，`Translator::unchecked` 指出它的目标。
  - 在存储可能有过多数字的地方，`stored_as` 让值经过 `Cobol.undefined`（小数点前的位数）或 `Cobol.undefinedBytes`（`COMP-5`、`COMP-X`：其字节），`edited` 让值经过 `Cobol.undefined`。装不下的常量变为 `Cobol.undefinedInt`、`undefinedLong` 或 `undefinedBig`。它们抛出 `statements::Undefined` 的消息。
  - 此时存入 4 字节 `COMP-5` 数据项的和不用 `int` 计算，因为那会回绕。
- **将数字编辑项 `MOVE` 到数字**是 `Cobol.deEdit`，移植自解释器的 `Editing::number`。它得到 `Editing::symbol_codes` 给出的图像符号，因此图像只在解释器的运行时中读一次（`de_edited`）。`Cobol.edit` 把数字放进这种项，移植自 `Editing::edit_by_symbols`，得到同样的符号代码以及图像的位数和标度（`edited`）。
- **Micro Focus 的 `HOST-NUMMOVE` 和 `HOST-NUMCOMPARE`**（HRCDRHCDIR8U、HRCDRHCDIR8T）：对 `USAGE DISPLAY` 数字项的 `MOVE`（也包括 `INTO` 和 `FROM`）以及与这种项的比较，在其字符不是有效数字时使程序停止，与 `run` 相同；有效数字的传送和比较与不带指令时相同。Java 只以数值而不以字符保存的数据项（不在区域中）只能是有效数字：不为它写检查，它的 `NUMERIC` 类条件为真。IR 把这些检查降为 `MOVE` 中的 `Operation::Fail`（`check_moved`）和比较中的 `Condition::Fail`；Java 在 `MOVE` 处写出检查（`host_num_move_guard`），并把 `Condition::Fail` 翻译为 `Cobol.fail`。测试 `host_nummove_and_host_numcompare_hrcdrhcdir8u_8t` 在解释器和 Java 中运行同样的程序，并比较失败时的消息。

### 控制流

- **PERFORM 和 GO TO：** 只被 PERFORM 的段落是一个方法。如果有不只是提前返回的跳转，方法给出下一个段落，由一个循环继续执行它。
- **在返回之前再次执行的 PERFORM** 在 Java 中每次都回到自己的位置，与 GnuCOBOL 相同。对于 Micro Focus、GnuCOBOL 和 ISO:1985，解释器也是如此。对于其他方言，解释器的行为与 Enterprise COBOL 相同，一条注释（`AGAIN`）指出这一区别。
- **使用 `--rules GC,GC+IBM` 和 `GC,GC+MVS` 时**，任何一个活动 PERFORM 的末尾都会返回。如果程序能到达最内层以外的末尾，`Cobol.AnyEnd` 保存活动的 PERFORM，异常 `Cobol.CameBack` 逐层离开方法，直到要返回的那一个。在其他程序中，PERFORM 是如上所述的调用。
- **带 AFTER 的 PERFORM WITH TEST AFTER VARYING** 是一个 `while (true)`，在末尾先测试最内层的数据项，用 `continue` 继续（`perform_varying_after`）。
- **`SEARCH`** 是一个 `while (true)` 循环，与解释器相同（`cobaltite-ir/src/searching.rs`）：索引超过开始时的出现次数就执行 `AT END`，依次检查各个 `WHEN`，然后索引和 `VARYING` 的数据项前进。`SEARCH ALL` 用 `low` 和 `high` 把表中剩下的部分逐个键地对半分。`WHEN` 中的 `EXIT PERFORM` 通过标签离开内联 `PERFORM`。
- **ALTER** 把段落的常量放进它所改变的 `GO TO` 所在段落的字段，这个字段为 `null` 时表示去最初的地方；`GO TO` 在它不是 `null` 时像其他跳转一样返回它，没有名字的 `GO TO` 在此之前什么也不做（`procedures.rs`）。
  - 在规则会更新独立段的地方（IBM、Micro Focus、标准），如果这样的 `GO TO` 在独立段中，字段 `segment` 记录控制所在的段，不在独立段中则为 0。
  - 段号从 50 起的段的每个段落，在控制从另一个段进来时（通过 `PERFORM`、`GO TO` 或从前一个段的末尾）更新它的 `GO TO`，并把自己的段号放进去；其他段落放 0。
  - 从被执行的内容返回的控制回到原来的段，不更新它，与解释器相同。
- 被调用程序中的 **STOP RUN** 是异常 `StopRun`。`GOBACK` 是 `return`，如果它在被 PERFORM 的段落中，则是异常 `GoBack`。
- 翻译后程序的**退出码**与 `cobaltite run` 的相同：
  - `StopRun` 带有结束运行的那个程序的 RETURN-CODE，与运行从哪个程序开始无关（HRLHLHPDFC06）。`main` 取这个值，或者取第一个程序运行到末尾时交回的值，然后关闭文件并调用 `Cobol.ends`。
  - Micro Focus 的类库也能结束运行（系统异常处理程序）。它不知道 RETURN-CODE，所以由调用类库的程序或方法的 `run` 把自己的 RETURN-CODE 交给 `StopRun`（`StopRun.in`）。
  - Micro Focus 的运行时错误以 255 结束，在 Windows 上为 32，其他错误都以 3 结束，不管 RETURN-CODE 是什么：[规则](../using/status.md#a-run-time-error-ends-with-255)。
  - `GOBACK` 的 `GIVING` 之后的数据项不能作为状态时（`UCA041`），如果该程序最先运行，`main` 在第一条语句之前以它的消息结束（[应该改写成什么](../using/status.md)）。
  - 在 UNIX 上系统只保留低 8 位：300 变成 44。
  - 退出码不是 0 时，测试把它写在程序显示的内容之后（`tests/common/mod.rs` 的 `with_code`），所以与解释器的每次比较都会比较它。用例在 `design/cases/calls.tsv` 中。
- **长文本** 是由多个常量组成的 `String.join`，因为 Java 的一个常量最多 65535 字节：长的 `EXEC SQL` 语句或 PL/SQL 块、`VALUE`、`DISPLAY` 或 `STRING` 的字面量，中间有数据项时也一样。测试：`statements_longer_than_a_constant_of_java_6_6`、`texts_longer_than_a_constant_of_java` 和 `literals_with_items_between_them_longer_than_a_constant_of_java`。
- **带字面量的 STOP** 是 `Cobol.pause(text)`：与解释器一样，显示该文本并等待标准输入的一行（IBM SC27-8713-03 第 457 页：字面量传给操作员，操作员介入后程序继续）。有输入描述（`COBALTITE_INPUT`）时立即继续，与解释器中没有 `accept = "standard-input"` 的描述相同。`main` 在程序开始之前读取描述，Java 在那里拒绝该键，此时什么都还没有执行。单独翻译、不经过那个 `main` 启动的程序（例如由 Java 代码启动）在第一条语句之前读取描述（`Cobol.describe`；测试 `stop_with_a_literal`）。使用屏幕的运行中带字面量的 STOP 会被拒绝：Java 没有屏幕。
- **运行时错误** 像解释器那样说明出错的位置，在标准错误上输出 `<文件>:<行>:<列>: <文本>`。每个类都有字段 `COBOL_LINES`，对 Java 源码的每一行给出它所翻译自的 COBOL 语句的位置（文件名与传给 `cobaltite java` 的相同，副本文件相对于程序所在的文件夹）；`main` 捕获异常，由 `Cobol.failed` 在其中查找第一个属于翻译出的类的栈帧。类库启动的程序或方法如果在第一条语句之前失败，则说明调用类库的那条语句。除以零、下标超出表、部分引用超出数据项时，虽然由 Java 类库发现，文字仍与解释器相同：字段 `COBOL_SUBSCRIPTS` 记有每条语句中带下标的数据项。一条语句中有几个大小相同而下标不同的表时，信息列出所有这些表（`a subscript of A or B is 4`）。位数可能超过 `int` 的下标、位置或出现次数，在变成 `int` 之前先检查（`Cobol.occurrence`、`Cobol.position`），所以 4294967297 不会被当作 1。位置的信息用 Java 自己的文字。对 Micro Focus，指定 BOUND 时，嵌套表的下标可以超出自己的范围，只要仍在最外层表之内（HRCDRHCDIR1H）：记录是 `Cobol.Area` 时，`Area.reachInTable` 只看该位置。表是 Java 数组时仍为数组，运行在那里结束，尚未支持（测试 `table_cases`，TABLE-009、414 至 416、449、546 至 550、556）。指定 NOBOUND 和 NOBOUNDOPT 时，下标可以到达记录的其余部分：带这种下标的记录是一个 `Cobol.Area`，`Area.reach` 把一个位置的所有下标合起来看；含有这种表的参数就是其实参的存储区（测试 `table_cases`，TABLE-055、421 至 425、540 至 545）。
  - 语句的一部分出错时，给出的是该部分的位置，它在 Java 源码中自成一行：`SEARCH` 和 `EVALUATE` 的 `WHEN`、`SORT` 和 `MERGE` 的文件。
  - 程序返回的内容不能为 `CALL` 所接受时，给出的是所到达的 `GOBACK` 或 `EXIT PROGRAM` 的位置，它在另一个源文件中时也是如此。只有可能发生这种情况的程序才把该位置保存在字段 `leftAt` 中。执行到语句末尾的程序则给出其最后一个字符的位置。

### 程序和调用

- **设置不同的源文件**：一起翻译的文件可以有不同的方言、规则和编码，如项目的 `[[override]]` 所给。每个程序按它文件的规则分析；`translate` 降级每个源文件时把线程的源编码设为它自己的编码（`Options::encodings`），与 `cobaltite run` 读入每个文件后立即降级相同，所以各自的字面量具有各自编码中的字节。有两条规则对整个运行有效，解释器取自运行的第一个程序（`cobaltite_interp::run_in`）：`run.invalid-zoned` 和 `run.zoned-moves`（`run_unit.rs`）。
  - `main` 按它自己的程序（即开始运行的程序）的规则设置 `Cobol.readsLowBits` 和 `Cobol.stopsWith163`；
  - 被调用的程序按开始那些能到达它的运行的程序的规则翻译：哪些存储是区域（`areas.rs`）以及区位数 MOVE 之前的检查（`zoned_move_guard`）都遵循这些规则；
  - 这些程序中有两个在这些规则上不同时，被调用的程序会被拒绝，因为它的 Java 代码无法知道运行从哪里开始。
  - 程序 INVOKE 的类连同其方法都算作被它到达：任何类都算，因为引用的对象、回调或类库可以是任何类；
  - 没有一起翻译的程序开始其运行的程序保留自己的规则，因为开始其运行的程序未知；其中能到达另一个规则不同的程序的会被拒绝，因为没有一个运行能同时有两者；
  - 测试：`crates/cobaltite-java/tests/mixed_sources.rs`，每个用例都用解释器和 Java 各运行一次。
- **CALL：** 被调用的类有一个对象 `program`，因为它在调用之间保存其数据。参数是它的字段：调用方设置它们，调用 `run()`，并取回可能在那里被改变的参数。这是一个副本，只要没有别的东西能看到它，就与存储本身一样好。
- **共享存储的参数：** 如果调用期间还有别的名称能看到实参的存储，而其中一个改变了它，那么两者都是 `Cobol.Area`，参数用 `shareWith` 得到另一个的位置（`sharing.rs`）。`CALL` 和 `INVOKE` 都是如此，也包括经由它们所调用的程序：
  - 同一存储被传递两次，也包括 SAME RECORD AREA 中各文件的记录；
  - 程序或方法以自己的名称使用的 `GLOBAL` 和 `EXTERNAL` 数据项，以及对象的数据；
  - 递归程序再次被调用时的 `WORKING-STORAGE`。
- **调用带回的内容：** 先带回作为副本的参数，再带回程序返回的值，所以既是实参又在 `GIVING` 之后的数据项，或者作为实参的 `RETURN-CODE`，得到的是返回的值。
  - EXEC SQL 在参数中设置的值也会带回。
  - 带下标的实参是 `CALL` 时的那个元素：调用可能改变的下标保存在局部变量中。
  - `CALL` 期间可能执行的内容在一处求出（`executed.rs`）：直接或间接调用的程序和方法，以及那里执行的 `GLOBAL` 声明部分和它们调用的程序。
  - 这样的声明部分、方法或类库的 entryCallback 可能在程序运行期间调用或取消它，对这种程序会计数（`Cobol.enters`），第一个程序和 `cobaltite test` 的测试套件也是如此：运行与解释器一样结束。仅用 `CALL` 就能再次调用的程序，如果不是 `RECURSIVE`，则被拒绝。
  - 位于指针所指位置的记录，可能是任何被某个程序取过地址的存储：如果被调用的程序有这样的记录，取过地址的实参就与它共享。在被包含的程序中对 `LINKAGE` 的 `GLOBAL` 记录使用 `SET ADDRESS OF` 和 `ADDRESS OF` 会被拒绝。
  - 对 Micro Focus，每个内含程序有自己的 `RETURN-CODE`（HRLHLHCLANU020）。
  - 以下情况被拒绝：需要共享的对象引用，以及 `RETURN-CODE` 作为实参时，它被传递两次，或者（对 IBM 和 GnuCOBOL）内含程序也使用它：用它的名称，用设置它的不带 `RETURNING` 或 `GIVING` 的 `CALL`，或用读它的 `STOP RUN` 或再下一层内含程序的结束。`GLOBAL` 索引名、`JSON-CODE`、`JSON-STATUS`、`XML-CODE` 和 `LINAGE-COUNTER` 同样被拒绝。对于 `INVOKE` 和程序名在数据项中的 `CALL`，运行到该处时才结束（[怎么做](../using/java-calls.md#return-code-for-a-contained-program)）。
- **含区位数的参数**（单独的或在组项中）是 `Cobol.Area`，因为程序被调用时实参中不一定是数，`BY CONTENT` 的副本也可能只填满其中一部分。只有在程序读参数的地方才读它的字节，所以不是数的数在那里按 `run.invalid-zoned` 结束程序，与解释器相同。
- **含压缩十进制数的参数**出于同样的原因也是 `Cobol.Area`：传给 `CALL` 的无 `VALUE` 数据项的字节由 `run.data-without-value` 决定，Micro Focus 下是空格（`DEFAULTBYTE"32"`，HRCDRHCDIR2L），不是压缩十进制数。只有当程序在每条路径上、在可能读它们或结束之前都把数存入它们的全部时（`assigned.rs` 中的 `sets_parameter_first`），它们才保持为字段：这时 `CALL` 根本不把实参的字节交给它们，只取回程序存入的值。调用方的这种数据项本身也在区域中，像区位数一样原样交出它的字节。测试：`tests/micro_focus.rs` 中的 `packed_without_value`。
- **压缩数字中未使用的半字节**（`unused_half.rs`）：按 GnuCOBOL 的规则，超出 `PICTURE` 的 `ADD` 会在那里留下一位数字。只有当程序能看到该半字节时，这个数才因此放在 `Cobol.Area` 中：它所在的组或另一个描述被使用，或者它被 `MOVE` 到压缩项、作 `SORT` 的键，或参与可能因它而结束运行的比较。`Cobol.addedPacked` 和 `Cobol.movedPacked` 向那里存入，`Cobol.keyWithHalf` 在键中计入它，`Cobol.compared` 在比较带小数等尚不支持的两个压缩项时结束运行。这样的半字节如何处理由 `main` 告知；Java 代码启动程序时由第一个程序的 `run` 告知。限制：该规则在整个 JVM 中保持不变。在同一个 JVM 中，GnuCOBOL 程序之后用 `run` 启动的 IBM 或 Micro Focus 程序也会忽略该半字节，而且没有任何消息：请用它的 `main` 启动，或在单独的 JVM 中启动。UAR022 也会保留：在 Micro Focus 程序之后，同一个 JVM 中其他方言的程序即使用 `main` 启动，被截断为零的负数也保留其符号，并可能在 UAR022 处停止：请在单独的 JVM 中运行。测试：`arithmetic_cases` 中的 NUM-594 到 NUM-690，以及 `programs.rs` 中的 `unused_half_byte_without_main_uar020_uar027`。
- **实参少于形参的 CALL**（`missing.rs`）：程序运行，在使用没有实参的形参处结束运行，消息与解释器相同（HRLHLHPDF620S001、HRLHLHPDF804）。
  - 调用方设置程序的字段 `argumentsGiven`，由 `Cobol.given` 检查：在 MOVE、SET、DISPLAY、INITIALIZE、ACCEPT、INSPECT、算术语句、GO TO DEPENDING 和 EVALUATE 的 `switch` 之前；在条件中则在每个比较处，因此 AND 和 OR 略过的部分与解释器相同。
  - 只有被某个 CALL 以较少实参调用的程序才有该字段。
  - 如果程序在控制未必到达的其他地方使用该形参，就拒绝该 CALL：其他语句（作为 CALL 的实参，或在 STRING、UNSTRING、READ INTO、PERFORM TIMES、EXEC SQL 中），除法、乘方、函数或带 ON SIZE ERROR 的计算，文件的描述，或其中的程序。
  - 如果使用了会调用程序的类库类（如 Callback），也拒绝该 CALL；以少于方法所用的实参 INVOKE 方法，同样拒绝。
  - 测试：`crates/cobaltite-java/tests/micro_focus.rs` 的 `fewer_arguments_*`。
- **对数据项中名字的 CALL** 是一个 `switch`，包含所有参数相符、且不可能已处于活动状态的给定程序。一条注释列出它们。对 IBM，数据项按程序自己的名字找到本程序中的程序，按模块名找到不在其他程序中的程序，通过 `Cobol.calledName`。如果两者相同，`Cobol.calledApart` 在模块名前加 `/`，`switch` 中不在其他程序内的那些程序的 `case` 标签也是如此。
- **不在给出的程序中的字面量名字的 CALL**：与没有描述该程序的输入描述时 `cobaltite run` 的做法相同（`calls.rs` 的 `not_given`）：有 `ON EXCEPTION` 或 `ON OVERFLOW` 时执行它，否则运行以 "there is no program" 结束。编译器库的例程[被执行或结束运行](../using/library-routines.md)。在此之前，与解释器的 `check_known` 相同，若传递的项含有未知的字节（输入描述只给出一部分的参数，或 EXEC SQL 留下的字节），就结束运行。程序带输入描述运行时（Java 中输入描述不能描述调用，`calls` 被拒绝），与解释器相同，即使有 `ON EXCEPTION` 也在那里以 "there is no program …, and nothing about it in the description of the input" 结束运行。项中的名字不是任何给出的程序时，`CALL` 也是如此（测试 `description_without_sql_files_or_stop_docs_using_input`）。翻译会给出注释，因为输入描述可能描述该程序。IMS（`CBLTDLI`、`AIBTDLI`）和 IBM MQ（`MQ...`）的调用被拒绝。
- IBM 的**带字面量和 NODYNAM 的 CALL**：程序的类在 `calledDynamically` 中保存它是如何被调用的，只要程序还在。既这样调用又被动态调用的程序会存在两份，发生这种情况时被拒绝（报错）。
- 对一起给出的程序的 `CALL`，其 **ON EXCEPTION** 被省略，并带一条注释：这些程序都在。
- **CANCEL** 生成一个新对象。在此之前用 `closeFiles()` 关闭程序的文件。如果名字在数据项中，它是一个 `switch`，与 `CALL` 相同。
- **嵌套程序**是内部类，在外层程序中有一个对象。所以它们像外层程序一样把 GLOBAL 数据作为字段使用。在一个源单元中，除 `run` 和 `closeFiles` 外，没有名字被使用两次。
- **LOCAL-STORAGE** 是 `run()` 首先用 `startLocalStorage()` 设置的字段。每次调用有自己的存储的程序（有 `LOCAL-STORAGE SECTION` 的 Micro Focus、带 `RECURSIVE` 的 IBM、方法）中，`LOCAL-STORAGE` 或 `LINKAGE` 中表的索引，以及程序查看该索引时旁边的字段 `xIsSet`，也是这样的字段。
- **递归程序**同样只有一个对象。
  - 第一个程序调用自身并且是递归程序时，它带 `main`，像 `run` 一样启动运行。
  - 尚未支持：没有任何类带 `main` 的运行，即第一个程序被运行中的另一个程序调用，其余程序也都被调用。`cobaltite java` 会说明：`A is called by a program of the run, so no class has a main and none can start a run; start it by a program which calls it`。
  - 调用一个可能正在运行的程序时，`saveFrame()` 保存正在运行的那次调用自己的东西：LOCAL-STORAGE 以及 `DECLARE` 和参数化节的数据项（`startLocalStorage()` 生成的对象）、每次调用的索引及 `xIsSet`、参数和 RETURNING 之后的数据项（组项或区域保存其字符）、LINKAGE 记录所在的位置、循环的计数器和语句保存的内容（`PERFORM … TIMES` 的次数、节的结果），以及 `ALTER` 的字段和段的字段。程序的任何调用都没有在运行时，`saveFrame()` 给出 null，所以新的调用从程序上次离开时的状态开始，`ALTER` 和段也保持那时的样子，`restoreFrame()` 什么也不做（`Cobol.isRunning`）。
  - 调用之后，先把传回的值放进局部变量，再用 `restoreFrame()` 恢复，然后才存进调用方的数据项，因为它们可能正是这个框架里的数据项（`recursion.rs`）。
  - 其中的程序各有一个对象，因为解释器对它们只有一份存储。
  - 调用使用指针或带有节的 `BY REFERENCE` 参数的此类程序会被拒绝，因为解释器不给这种框架地址。
- Micro Focus 的**带参数的节**与其他节一样是方法。它的参数、RETURNING 数据项和 DECLARE 的数据项是字段。PERFORM（包括把节当作函数使用）先把实参算到局部变量里，再把节的字段保存到另一些局部变量里，设置参数，调用方法，然后把字段恢复原值，所以节可以执行它自己（`sections.rs`）。`BY REFERENCE` 的参数是一个与实参（同样是区域）共享存储的 `Cobol.Area`，直到其框架被恢复为止，所以节按实参名称修改的内容它也能看到；`BY CONTENT` 复制进去。控制落入这样的节时抛出 `IllegalStateException`。
- **RETURN-CODE** 对 IBM 和 GnuCOBOL，是一个程序及其中包含的程序共用的一个字段。对 Micro Focus，每个程序有自己的字段（HRLHLHCLANU020），一个类有一个。在各有自己字段的程序之间，如果任何程序使用它，或者不带 `GIVING` 的 `CALL` 可能调用在 `GOBACK` 或 `EXIT PROGRAM` 后带 `GIVING` 的程序（Micro Focus），就在每次调用之后传递它。按 GnuCOBOL 的规则，如果被调用的程序头部没有 `RETURNING`，`CALL ... RETURNING` 把它的这个字段移到该数据项，调用者自己的不变。两个程序对它的描述不同时（例如两种方言），该字段像 `MOVE` 那样得到该数，所以 IBM 的程序只保留四位。Micro Focus 的程序用 `GIVING` 交给其他方言调用者的数尚未支持，无论是调用者的 `RETURN-CODE` 还是 `RETURNING` 后的数据项（后者得到被调用程序的 `RETURN-CODE`）。Micro Focus 的程序在 `CALL` 其他方言的程序时结束运行，与 `run` 相同（[指南](../using/calls.md#return-code-of-a-program-of-another-dialect)）。
- **Micro Focus 的系统区：** 头部没有 `RETURNING`、并在 `GOBACK` 或 `EXIT PROGRAM` 后带 `GIVING` 的程序，把给出的数保存在 `givenArea` 中，`systemArea()` 给出它，否则给出该程序的 RETURN-CODE。
  - 调用之后，`GIVING` 或 `RETURNING` 后的数据项得到它，否则由调用者的 RETURN-CODE 得到；最先运行的程序把它交给 `Cobol.ends`。
  - `STOP RUN GIVING` 抛出带有该数的 `Cobol.StopRun`，与不带它的 `STOP RUN` 带着 RETURN-CODE 抛出一样。
  - `COMP-5` 的整数按其值给出；其他数据项按其字节给出，`givenArea` 像该区大小的 `COMP-5` 那样保存这些字节；`GIVING ADDRESS OF` 给出地址。
  - `givenKind` 按解释器的区分方式说明所给内容的类型和用法：`CALL` 的 `GIVING` 后的数据项必须与之相同，否则程序结束，相同时得到这些字节（`calls.rs` 中的 `area_kind`）。
  - `CALL` 的 `RETURNING` 之后的数据项是对象引用时拒绝，首部有 `RETURNING` 时也是如此；`GOBACK` 或 `EXIT PROGRAM` 的 `GIVING` 之后是对象引用时同样拒绝。
  - 首部有 `RETURNING` 时，其数据项就是 `CALL` 或 `INVOKE` 的数据项的存储（HRLHLHDPF602）。Java 在调用之前把它复制到程序的字段或区域，调用之后再复制回来（`calls.rs` 中的 `give_returning` 和 `take_back`）；程序先设置该数据项时，省去第一次复制。下标在调用之前保存到局部变量。记录位于指针所指之处时，数据项必须在程序或方法运行之前就在那里的存储区之内（`pointers.rs` 中的 `check_returned_is_there`），否则运行在该语句处结束，与 `run` 相同。程序能以别的名称看到该数据项时，两者是同一个 `Cobol.Area`，与形参一样（`sharing.rs`）。对象引用总是复制：同一对象引用同时在 `INVOKE` 的 `USING` 和 `RETURNING` 之后，并且方法在设置返回值之后还可能使用该形参时，拒绝。
  - 首部有 `RETURNING` 的第一个程序与 `run` 一样被拒绝（[办法](../using/calls.md#a-program-with-returning-which-was-given-first)）；`check --for java` 设置 `Options::is_part`，不拒绝它。
  - RETURN-CODE 按对所给内容的 `MOVE` 得到它们，字符和编辑数字也是如此。8 字节的无符号二进制数据项（`P64`）给出其低 64 位。
  - 调用约定 1024 把 `RETURNING` 的数据项作为第一个参数（HHMXCHMIXL19），这里拒绝它：Micro Focus 的 `DEFAULTCALLS` 只用于本机 COBOL（HRCDRHCDIR2M）。
  - 调用原型（`PROGRAM-ID. X IS EXTERNAL.`）不翻译；与解释器一样，`CALL` 从其原型取得 `BY VALUE` 或 `BY REFERENCE` 以及字面量的大小（[Micro Focus 的调用原型](../dialects/compatibility/execution.md#call-prototypes-of-micro-focus)）。`DELIMITED` 的副本，以及 `BY VALUE` 或 `RETURNING` 之后大小不同的二进制数据项的副本被拒绝。
- **开关**是 `CobolSwitches.on`，所有程序共用，与解释器中一次运行的所有程序相同。它是单独的类，有程序用到开关时才生成，初值由 `cobaltite java --switches` 给出，就像原生代码取 `compile --switches` 的值一样。`SET` 改变它们。

### 源代码编码中的名字

程序、入口点、方法和文件的名字按源代码的编码严格读取，与 `cobaltite run` 相同（`encoded.rs`）。

- 字面量在翻译时用 `Program::name_of_bytes` 读取；不是该编码字符的字节被拒绝，并指出这些字节。
- 数据项在运行时读取：`Cobol.programName`、`Cobol.fileName` 和 `Cobol.methodName` 调用 `Cobol.nameOf`，这是纯 Java 实现的 WHATWG 编码标准解码器，支持 UTF-8、Shift_JIS 和 EUC-JP（以及 ISO-8859-1、US-ASCII）。JDK 的 `windows-31j` 和 `EUC-JP` 只用作 jis0208 和 jis0212 的表。其他编码在运行时读取名字的地方拒绝。
- 测试 `decoders_are_those_of_cobaltite_core`（`tests/names_in_source_encoding.rs`）对所有一字节和两字节序列（EUC-JP 还有三字节）比较 `Cobol.nameOf` 与 cobaltite-core 的 `decode_strict_with`：字符相同，或者在相同位置拒绝相同的字节。
- 错误文本与解释器相同：`not supported: the name of the program in N: bytes X'8EFF' at offset 0 are no character of EUC-JP, the encoding in which the source is read`。
- `Cobol.Objects` 把方法名保存为其 UTF-8 的字节（每个字节一个字符），只按 ASCII 字母的大小写比较，与解释器相同。
- 指名方法或入口点的消息显示其字符（从这些字节严格解码），与解释器的文本逐字节相同：`does not understand "出金"`，以及 Callback 和 entryCallback 的消息（`"invoke" of an entryCallback for "未定"`）。测试 `messages_show_japanese_method_names_clcalb06` 在 Shift_JIS 和 EUC-JP 中比较它们。
- 指名数据名或类文件的消息同样显示其字符，与解释器的文本逐字节相同：INVOKE 的参数（`"becomes" with 依存`）、INVOKE 和 Callback 的 RETURNING 之后的数据项、Callback 所调用方法的 BY VALUE 参数及其 RETURNING 数据项，以及类 `口座`（`an object of 口座 does not understand "出金"`）。
  - 翻译器把数据名作为其字符写入 Java 源码（`\uXXXX`）。
  - 类文件名仍保存为其 UTF-8 的字节（每个字节一个字符），因为 CALL 类扩展时要比较它；消息中严格解码。
  - 测试 `messages_show_japanese_data_and_class_names_hrlhlhdbcs01s007` 在 Shift_JIS 和 EUC-JP 中比较它们。
- 语句和运行时检查的消息同样以字符显示数据名：指针（`指標 would point outside the record which it points into`）、通过指针的 CALL（`the program in 手続 is called, but it is NULL`）、带符号数的 INSPECT、未知或未定义字节的检查、STRING 和 UNSTRING、单元测试的例程，以及带文件名或程序名的拒绝。
  - 同时用于比较的名字仍保存为其 UTF-8 的字节：EXTERNAL 记录和文件的键、拥有未定义字节的程序，以及 SQL 参数名。
  - 类库把 CLASS-ID 中的名字与类文件（`className`、`display`）按字符转成小写后比较，与解释器相同；Java 以前对其 UTF-8 的字节转小写，也会改变 X'C0' 到 X'DE'（类 `口座Α` 的希腊字母 `Α`）。
  - 测试 `messages_of_statements_show_japanese_data_names_hrlhlhdbcs01s007` 和 `class_names_for_people_are_compared_as_characters_clbase06` 在 Shift_JIS 和 EUC-JP 中比较它们。
  - 类库交给程序的类名（`className`、`description`、`display`、`Name`）和 `whatdidntIUnderstand` 的消息使用源代码的编码，而不是 UTF-8，与解释器相同：`bytesForPeople` 按 cobaltite-runtime 的 `text_in_encoding` 编码字符（EUC-JP 中不写 JIS X 0212），没有唯一编码的字符以同样的消息拒绝（测试 `class_names_in_the_encoding_of_the_source_clbase06`）。
  - `tests/messages_in_source_encoding.rs` 为其余每处在 Shift_JIS 中用 Java 和解释器各运行一个程序：EXTERNAL 记录、入口点、指针、FREE、READ 之后未定义的字节、不明的参数、CALL 的系统区域。把没有地址的 LINKAGE 记录的项传给取其地址的程序时，与解释器一样以记录的名字拒绝。RETURNING 的项没有经系统区域返回之物的类型和用法时，与解释器一样指出 RETURN-CODE 或 GIVING 的项（以前是“the system area”）。
  - 被调用程序的对象变量在名字没有大小写之分时（`副`）不再与类同名，因为那样会遮住类。
  - 如果类名会与翻译或其运行时直接用简单名称使用的 Java 类相同，类名就带一个数字：程序 `SHORT` 是 `Short2`，还有 `String2`、`BigDecimal2`。组项的类和数据项 `JAVA` 的字段也是如此（测试 `programs_and_groups_named_as_classes_of_java`）。
- 在 UNIX 上，超出 ASCII 的文件名以程序的字节交给文件系统。Java 只能给出字符，由 JVM 按文件名编码（`sun.jnu.encoding`）变成字节。文件名映射之后，`CobolFile` 检查名字中原样交给文件系统的每一部分：JVM 必须由它生成程序的字节，否则拒绝，例如在 UTF-8 的 JVM 上运行的 Shift_JIS 程序：此时请用该编码的 locale 运行 Java。在 Windows 上，文件名以其字符交给文件系统。这由运行的机器决定，而不是规则的 `platform`。由环境变量映射的元素不受影响：`dd_フォルダ` 设为 ASCII 路径时，`フォルダ/a.txt` 在任何 JVM 上都能打开。
- 以 ISO-2022-JP 读入的程序中超出 ASCII 的字面量文件名，在翻译程序时、运行之前被拒绝：其汉字是 ESC $ B 之后的 ASCII 字节（WHATWG Encoding Standard 12.2.1），`Cobol.nameOf` 无法读取，而解释器把这些字节交给文件系统，而不是 JVM 会生成的 UTF-8。测试 `assign_file_names_in_iso_2022_jp_refused_bkfhfhnameu002`（crates/cobaltite-java/tests/names_in_source_encoding.rs）。
- OPEN 以及 SORT 的 `USING` 和 `GIVING` 都这样给出文件名。给出文件位置的环境变量（`dd_`、`DD_`、`COBDATA`）的值在 UNIX 上若有不是该编码字符的字节则拒绝，因为 JVM 把它们读成 U+FFFD，会给出别的字节。
- 类库从数据中取得的名字也这样读取，依据 `Cobol.Objects.encoding`：当一次运行中有程序的编码不是 UTF-8 时，程序在 `INVOKE` 之前设置它。包括 "respondsTo"（clbeha0m）和 "implements"（clbeha0b）的消息、Callback（clcalb06）和 SortedCollection 的消息，以及 entryCallback 的入口点（clentr09）。
- 程序设置的环境变量（`DISPLAY UPON ENVIRONMENT-NAME` 和 `ENVIRONMENT-VALUE`，HRLHLHPDF80D；GnuCOBOL 的 `SET ENVIRONMENT`）保存在 `Cobol.Environment` 中，在整个运行单元有效；文件名映射先读它们，再读系统的变量（BKFHFHNAMEU002），与 `cobaltite run` 相同。名字在给出时读取，值在用它映射文件时按打开该文件的程序的编码读取（文件的 `namesIn`）；在 UNIX 上它的字节必须就是 JVM 生成的字节，与文件名相同。
- 在 UNIX 上，解释器以程序的字节保存变量名，Java 以字符保存：
  - 运行环境中超出 ASCII 的名字，按 JVM 给每个变量名生成的字节查找；若有 JVM 读成 U+FFFD 的变量名，它可能就是要找的，此时拒绝该名字；
  - 在源代码编码中有多个编码的字符（Shift_JIS 的 X'ED40' 和 X'FA5C' 都是 U+7E8A），出现在程序设置的变量名、在环境中查找的变量名或文件名的某一部分中时拒绝，因为 Java 不知道程序给出的是哪个字节序列（`Cobol.bytesIn`，测试 `variables_with_a_character_of_two_codes_are_refused_hrlhlhpdf80d`）。
- 组件框架按源代码编码读取信号、套接字和方法的名字，并拒绝与之前某个名字字符相同而字节不同的名字；Callback 和 entryCallback 的 `getMessage` 返回程序给出的字节（clentr06），与解释器相同（测试 `component_signals_in_japanese_clbase0a`、`get_message_gives_the_bytes_of_the_program_clentr06`）。
- 尚不支持：从参数、命令行和环境变量 `ACCEPT`，以及 `DISPLAY UPON ARGUMENT-NUMBER` 和 `COMMAND-LINE`，这些被拒绝。
- `tests/names_in_source_encoding.rs` 在两边运行解释器 `run_time_names_*` 的程序，比较显示和写出的内容（`check_groups`）。Java 拒绝而解释器执行的情况（UTF-8 的 JVM 上 Shift_JIS 或 EUC-JP 程序中超出 ASCII 的文件名部分，或含有多个编码的字符的名字）改为固定该拒绝。

### Micro Focus 的原生 OO COBOL

**Micro Focus 的原生 OO COBOL**（`objects.rs`）：类是一个 Java 类，它唯一的对象 `program` 持有类的 WORKING-STORAGE，它的 `KIND` 告诉运行库的 `Cobol.Objects` 如何创建它的对象、它有哪些方法。

- 它的 CLASS-OBJECT 段落是内部类 `Factory`，OBJECT 段落是 `Instance`；每个对象和每个类对象对其层次中的每个类各有一个，与解释器相同。
- 方法是这些类的内部类，每次调用都是它的一个新对象，所以方法可以调用自身。
- 对象引用是 `long`，即其对象从 1 起的编号，没有对象时为 0，所以 "hash" 给出与解释器相同的值。
- `INVOKE` 向 `Cobol.Objects` 查找方法，Base、Behavior、NilObject、CharacterArray、ByteArray、集合 Dictionary、IdentityDictionary、Bag、Array、OrderedCollection、ValueSet、IdentitySet，以及 Association 和固有类的方法也由它执行，做法与 cobaltite-runtime 的类库相同，消息也相同。
  - 作为实参的 CLASS-CONTROL 中的类是一个局部变量，由 `Cobol.Objects.libraryClass` 给出。
  - 类库的方法在 `Cobol.Area` 中读取实参，并把字符放进 `RETURNING` 后的数据项，所以 `INVOKE` 的每个数据项都有一个 `Cobol.Area`。
  - 类库方法的字面量实参放在它自己的 `Cobol.Area` 中，与 BY CONTENT 复制它相同。
  - 可能具有该名字的方法随后像程序一样被调用，`doesNotUnderstand` 不带实参，前后调用 `Cobol.Objects.understanding` 和 `understood`，为 "whatdidntIUnderstand" 保存消息。
- 方法的 WORKING-STORAGE 由它的所有调用共享（OOCTRL(-W)），是它的类的静态字段；-W 时对象或类对象的 WORKING-STORAGE 由它的所有对象共享，也是静态字段。
- 类的 `PROCEDURE DIVISION` 是其 `KIND` 的 `initialize`，在第一条消息之前执行，它所继承的类的先执行。
- 以 `WITH DATA` 继承的类，其段落扩展另一个类的段落，复制来的数据项就是那个类的字段。
- 类扩展有一个 `KIND`，其 `extended` 是它所扩展的类，那个类在 `extensions` 中列出它。
  - 以字面量或数据项中的名字 `CALL` 它，就在 `Cobol.Objects` 中注册它，之后在类的方法之后查找它的方法；在注册之前调用它的方法，或者类连同其扩展有两个同名方法时，与解释器给出相同的错误。
  - 它的方法的每次调用都在该扩展为这个对象新建的 `Factory` 或 `Instance` 中，扩展没有自己的数据；有 `WITH DATA` 时指向它所扩展的类的数据。
  - 其中的 `SUPER` 指那个类。
- SortedCollection、Callback、entryCallback 和 ExceptionManager 会执行用 COBOL 写的方法：排序方法和 "lessThanOrEqual"（opfwcl、rhclex05）、Callback 的方法（clcalb05）、entryCallback 的程序（clentr08）以及异常处理程序（clexpt06、20.2）。
  - 这时方法或程序实现 `Cobol.Objects.Entered`，运行库通过它传入实参并调用它。
  - 作为对象引用的实参带着读取和设置它的方式，因为 Callback 保存它的地址。
  - `INVOKE` 设置的 `Cobol.Objects.entries` 给出 entryCallback 可以调用的程序，与该程序查找它们的方式相同。

拒绝的有：

- 以 `WITH DATA` 继承的组项、表或重定义；
- 类扩展的 `PROCEDURE DIVISION`（IR 也拒绝它）；
- 数据中有组项或表的对象的 "copy"（在执行时）；
- 同一段落中名字只有大小写不同的两个方法；
- 执行时：Callback 或 entryCallback 的 "invoke" 的 `RETURNING` 后不是对象引用的数据项，方法会与它共享 `RETURNING`；
- `INVOKE` 的 `ON EXCEPTION`：它不在 Micro Focus 的一般格式中（HRLHLHPDF90D），IR 拒绝它。没有找到有它的其他手册：查过 amc.rocketsoftware.co.jp 上的 Server Express 4.0 SP2 手册（没有 `lrpdf9` 和 `lrooxt`，`opclap` 只说 Base 的 `doesNotUnderstand` 引发异常），搜索词为 "Micro Focus COBOL INVOKE statement "ON EXCEPTION" object oriented"；
- IBM 的面向对象 COBOL：在 z/OS 上它的类是 Java 类，其方法按签名区分，为它们写的 Java 代码必须适合那些类。

### 指针

**指针**是 `long` 数值，即解释器给出的地址（`pointers.rs`、`Cobol.Addresses`）。

- 一块存储（一个记录）在程序第一次要它的地址时得到地址：从 0x10000 开始，在前一块的末尾向上取整到 16 之后再隔 16 个字节，所以同一程序在 Java 中显示的地址与 `cobaltite run` 相同。
- 程序取其地址的记录，以及指针所指的记录，都是 `Cobol.Area`。`LINKAGE SECTION` 的记录开始时是 `Cobol.Area.unset`，`pointTo` 找到该地址处的存储。它不必放得下，与解释器相同：只有用到的部分必须在那里，所以引用修改的部分单独读写。
- Micro Focus 不带 `STICKY-LINKAGE` 时，解除 `LINKAGE SECTION` 中不是参数的记录的链接（HRCDRHCDIR6S）：程序的 `run()` 和 `enterAt` 在每次调用时解除。
- 对 Micro Focus，程序中指针所指记录的区域有自己的类，所以在它没有地址时使用它的字节会像 `cobaltite run` 那样指出记录的名字。`ADDRESS OF` 和 `SET ADDRESS OF` 不使用字节。
- `CALL ... RETURNING` 或 `GIVING ADDRESS OF` 某个记录，把程序交回的地址给它。
- 不属于任何存储、或属于已不存在的存储的地址，在使用处结束程序。
- `DISPLAY` 对 GnuCOBOL 显示 `0x` 加 16 位十六进制数字，否则显示 10 位数字；地址按无符号数比较；`SET UP BY` 和 `DOWN BY` 做加法，Micro Focus 只能在记录之内。
- 在组项或以字节存放的记录中，指针按规则的字节顺序存放地址的字节，4 字节的指针放不下地址时结束程序。
- `CANCEL` 之后，以及调用结束后的 `LOCAL-STORAGE`，`forgetStorage()` 和 `forgetLocalStorage()` 忘掉这些存储的地址。
- 程序使用其地址的参数就在实参所在之处：调用者算出实参的地址（为此实参的记录是 `Cobol.Area`），参数在 `run()` 之前按记录的顺序通过 `pointTo` 得到它，与解释器在程序开始时所做的相同。
  - 所以程序放进去的内容调用者立即可见，缺少的实参给出 `NULL`（IBM 下没有地址的实参结束程序），对参数 `SET ADDRESS OF` 只改变程序看的位置。
  - 给它的 `BY CONTENT` 或 `BY VALUE` 副本是一个新的 `Cobol.Area`，有自己的地址，在 `run()` 之后被忘掉。
- 程序只是继续传给其地址被使用的参数的参数，与实参连同其所在的那块存储一起共享（`Cobol.shareWith(parameter, area, first, size)`），`Cobol.addressShared` 由那块存储给出地址。
  - 其地址被使用的参数化节的参数也是如此，它的 `BY CONTENT` 副本是每个实参一个的 `Cobol.copyAt`，每次是同一块存储，与解释器相同。
  - 被拒绝的有：把指针所指的记录继续传给这样的参数，因为不知道它在哪块存储中。
- `ALLOCATE` 给出新的存储（全为零，或 `INITIALIZED` 放入的内容），作为有自己地址的 `Cobol.Area`；与解释器相同，总共至多 2^30 字节，没有空间时（包括堆中没有空间）指针得到 `NULL`。它的字符是一个 Java `char` 数组，直接以零创建，从不复制，所以最大的 `ALLOCATE`（2^30 个字符）占 2 GiB 堆。
- `FREE` 忘掉它的地址并使指针为 `NULL`；不是 `ALLOCATE` 给出的地址结束程序，但 GnuCOBOL 下什么也不做。位于指针所指记录中的实参与参数共享，所以该存储被释放后，被调程序也不能再用它。
- `SET ... TO ENTRY` 用同一套数给程序一个地址，每次相同，记在从地址到程序的表中，通过指针的 `CALL` 在那里找到它；`CANCEL` 使它失效，但 GnuCOBOL 下不会。嵌套在其他程序中的程序没有地址，会被拒绝；未知的名字也被拒绝，GnuCOBOL 下则为 `NULL`。
- [MF] `ADDRESS OF PROGRAM` 由 `calls.rs` 的 `outermost_address` 处理：文字在翻译时确定，数据项中的名字用覆盖所有独立程序的 `switch`。`0L` 即 `NULL`，名字在数据项中时的警告由 `Cobol.noted` 记录。条件在到达之前不能执行任何内容，因此条件中数据项里的名字被拒绝。对指针的 `CALL` 可以找到所有独立程序，即使有同名的内含程序。

解释器在哪里给出地址（`crates/cobaltite-interp/src`），以及 Java 在哪里给出：

| 位置 | 解释器 | Java |
| --- | --- | --- |
| 数据项的 `ADDRESS OF`：`SET`、比较、`INITIALIZE ... REPLACING DATA-POINTER`、`CALL ... ADDRESS OF` | `pointers.rs` 的 `address`、`address_at` | `pointers.rs` 的 `pointer_value` 生成的 `Cobol.address`、`Cobol.addressIn` |
| 程序使用其地址的参数，在程序开始时 | `pointers.rs` 的 `tell_addresses` | `calls.rs` 的 `tell_addresses`：在 `run()` 之前 `pointTo` |
| `GOBACK` 和 `EXIT PROGRAM` 的 `GIVING ADDRESS OF`（Micro Focus） | `address` | `calls.rs` 的 `give_back` |
| `ALLOCATE` | `pointers.rs` 的 `new_storage` | `pointers.rs` 的 `allocate` 生成的 `Cobol.Addresses.allocate` |
| `SET ... TO ENTRY`、程序的 `ADDRESS OF` | `pointers.rs` 的 `address_of_program` | `calls.rs` 的 `program_address` 生成的 `Cobol.Addresses.ofProgram`，入口点用 `ofEntry` |
| Pro*COBOL 的 `CALL "SQLADR"` | `sql.rs` | `sql.rs` 的 `sqllib`：参数的 `Cobol.address`，交给 `CobolSql.sqllib` |
| `EXEC CICS ADDRESS`、`GETMAIN`、`DFHCOMMAREA` | `cics.rs` | ✘ Java 没有 `EXEC CICS` |
| DL/I 的 PCB | `dli.rs` | ✘ Java 没有 `EXEC DLI` |

### 数据和存储

- **以多种方式查看的存储**是 `Cobol.Area`，它保存字符（`areas.rs`）：文件的多个记录、使用了多于一个数据项的 `REDEFINES`、`RENAMES`，以及可能不是数字的数字项，例如有 `IS NUMERIC` 时，或对其组项 `MOVE HIGH-VALUES` 之后。每个描述是一个类，带有获取和设置其数据项的方法。所有其他数据仍是字段，只使用一边的 `REDEFINES` 也是如此。两边的名称都没有使用时，初始字节不是数字的数字项仍是一个区域，因为它的组具有这些字节。
- **没有 `VALUE` 的数据**的初值是解释器给它的字节：IBM 为 `LOW-VALUES`，GnuCOBOL 为规则 `initialized` 放入的内容。文本就是这些字符，例如 `"\000".repeat(8)`。
  - 字节不是数字的 `DISPLAY` 或 `COMP-3` 数字项，如果程序在使用前总会先设置它，仍是字段，判断方法与 Java 判断变量是否已明确赋值相同（`assigned.rs`）。`PERFORM` 之后，只有在 `PERFORM` 之前和过程结尾处都可能未设的数才算可能未设，所以程序开头执行过一次的段落不影响后面的 `PERFORM`。
  - 只按值使用的数（只出现在算术、数字比较和 `MOVE` 到数字中，见 `only_by_value`）总是字段，初值是解释器用 `Number::get` 从这些字节读出的值，程序重新开始时也一样。例外是规则保留负号时的带负号的零（`run.sign-of-zero`），字段无法表示它。
  - 否则它在 `Cobol.Area` 中，并有注释说明原因：在某条路径上可能先读后写，或者无法确定。
  - 出现不超过 64 个的表，在下标都是数字的地方，每个出现单独跟踪。
  - 对于位于更大的表中、带 `REDEFINES`、`GLOBAL` 或 `EXTERNAL`、传给 `CALL`、被读入一行的 `ACCEPT`、`STRING`、`UNSTRING`、`INSPECT REPLACING`、文件，或对其所在组项或其一部分的、不是把数存入整个数字项的写入改变的数字项，以及有指针或 `ALTER` 的程序中的数字项，这是无法确定的。
  - `BINARY`、`COMP-5` 和浮点数的任何字节都是数字，仍是字段。
- **超出 `PICTURE` 的 `BINARY`** 取其全部字节表示的数，与解释器相同。Micro Focus 的 `TRUNC`（HRCDRHCDIR73）和 IBM 的 `TRUNC(STD)` 在存入时截断数字，读取时不截断。
  - 只有可能被“存入数字”以外的方式设置的数据项，才按其字节决定类型和范围（`filled.rs`，`Program::filled`）：此时 `9(9) COMP` 是 `long`，`9(18) COMP` 是 `BigDecimal`。其他数据项仍按 `PICTURE`。
  - 这些数据项是：带 `REDEFINES` 或 `RENAMES` 的、所在组会得到字符的、所在记录会被读入的、`EXTERNAL` 的、指针可能指向的、`LINKAGE SECTION` 中的、`BY REFERENCE` 传递的、`RETURNING` 之后的，以及没有 `VALUE` 且可能在设置之前被使用的。
  - 按 IBM 的规则，中间结果的位数由各 `PICTURE` 决定。超出即为长度错误：有 `ON SIZE ERROR` 时事先检查（`size_tests`），没有时运行结束（`HexFloat.limited`）。对这种数据项使用 `ABS`、`MAX`、`MIN` 等函数时也是如此。某一步的位数已达上限（30 或 31）时，超出不是长度错误：`HexFloat.carried` 截去最前面的位（`cuts_digits`），`SUM` 和 `RANGE` 的每一步（`limited_steps`），以及带 `REMAINDER` 的 `DIVIDE` 的商、乘积和差也一样（`carried_quotient`、`carried_remainder`，与解释器的 `limited_division` 相同）。只有在 `PICTURE` 或二进制数据项的字节允许这么多位时才写出它。
  - 在 Micro Focus 的 `ARITHMETIC"OSVS"` 和 `"VSC2"`（HRCDRHCDIR1A）下，此时不存入任何内容，运行继续。若同时还有以数据项为除数的除法，则用 `try` 保持先后顺序：只有先发生的除以零才会结束运行。在那里，`SUM` 和 `RANGE` 的某一步可能位数过多且没有 `ON SIZE ERROR` 时，拒绝翻译。
  - 超过 8 字节的 `BINARY (n)`（HRLHLHPDF40Q）是 `BigDecimal`。16 字节、无符号且最高位为 1 的数在读取时结束运行，与解释器相同（见[语义规则](../execution/semantic-rules.md)），因此这样的 `COMP-5` 项总是放在存储区中（`find_areas`），`BINARY` 项则在 `CALL` 可能设置其字节时放入：`CALL` 只传递其字符，不读取数值。
  - Micro Focus 的 19 到 38 位 `COMP`、`COMP-5` 和 `COMP-X`，以及 `X(9)` 到 `X(16)`，也是如此（HRLHLHCLANU935、HRLHLHCLANU943；测试 `binaries_of_19_to_38_digits_hrlhlhclanu935_hrlhlhclanu943`）。
  - `TALLYING` 的计数器装不下时运行结束（`counting_range`）：`COMP` 和 Micro Focus 的 `COMP-5`（HRLHLHCLANU943）以 `PICTURE` 为限，IBM 和 GnuCOBOL 的 `COMP-5` 以字节为限。
  - `POINTER` 和 `GO TO DEPENDING ON` 接受这样的数据项：不是 `int` 的数既不是位置也不是过程的序号（`Cobol.intOrZero`），此时指针保持不变。用作下标时运行结束（`Cobol.occurrence`）。位数超过 `int` 的其他 `POINTER`（如 `PIC 9(12)`）也同样处理（`tests/programs.rs` 中的测试 `pointers_of_twelve_digits`）。
  - `CALL` 的 `RETURNING` 得到的数与解释器一样按 `MOVE` 存放，因此更大的数按 `PICTURE` 截断（`calls.rs` 中的 `take_returned`，测试 `filled_in_other_ways_hrcdrhcdir73`）。
  - 分别翻译的程序不会互相调用（见对不在给定程序之中的字面量名称的 `CALL`），因此以不同的 USQ097 级别生成的类之间不会传递这样的数据项。
  - 测试：`tests/filled_binaries.rs`。
- 通过 `MOVE`（但不包括把 `ZERO` 传送到区位十进制数）、`ACCEPT`、`STRING`、`UNSTRING` 或 `INSPECT` **得到任意字符的组项中的数字项**，以及程序读取的记录中的数字项，在 `Cobol.Area` 中（`areas.rs` 中的 `items_with_any_characters`），以便像解释器中那样保留这些字符。数字只在被使用时才被检查；区位十进制数按其字符显示和传送（`xxxText()`），组项到数字的 `MOVE` 把字符放到那里（`setXxxText`）。在其他地方，例如嵌套程序读取的记录，这种数字中的空格变成零，其他不是数字的字符结束程序；每处都有一条注释。
- **带 OCCURS DEPENDING ON 的组项**总是拥有其整个表。只有在组项被作为整体使用时，其文本才用 `substring` 截断。对记录长度相同的文件的 `WRITE` 和 `REWRITE` 除外，它们写出整个记录区（`writes_whole_area`）。`INITIALIZE` 是一个带出现次数的方法。
- **Micro Focus 的 `USAGE NCHAR` 和 `JAPANESE`** 是保存其字节的字段，与字母数字数据项相同。IR 拒绝单独使用它们的一切，所以只有含它们的组项会用到它们（`data.rs` 中的 `is_text`）。
- **向多个数据项的 MOVE** 对每个目标重新取被传送的内容。如果设置其中一个可能改变它，则在第一个目标之前只取一次，放进局部变量（`sent.rs`）：
  - 发送项的下标、引用修改或函数只求值一次（Enterprise COBOL 6.4 语言参考第 429 页 "MOVE statement"；HRLHLHPDFA02）；
  - 发送项与某个目标共用存储时（按名字或通过指针），没有手册说明后面的目标得到什么：Java 与解释器相同；
  - 按 GnuCOBOL 的规则，没有下标和引用修改的数据项会重新读取，这是用 cobc 3.2 测得的。
- **Micro Focus 中向可能从被传送内容内部开始的数据项 MOVE** 时，在程序运行时求出距离（HRCDRHCDIR8G）。没有 `BYTE-MODE-MOVE` 时结束运行（`Cobol.notWithin`）；有时逐个传送字符（`Cobol.movedOver`），`READ INTO` 也一样：传送的是当时在那里的字符，在同一 `MOVE` 的另一个目标之后也是如此（[示例](../using/java-calls.md#move-within-the-sender)）。
- **GnuCOBOL 的外部十进制数** 向与其共用字节的数据项 MOVE 时结束运行，与解释器相同（`run.zoned-moves`）。只有指针能说明这一点时，在程序运行时检查（`Cobol.shareBytes`）。
- **指针能到达的数字** 保留其字符，因为其他描述可以设置它们（`is_at_address`）。
- **带 REPLACING 的 INITIALIZE**（`BY` 之后为字面量），以及编辑项的 INITIALIZE，把 IR 给出的字节放进它们所覆盖的每个数据项（`initialize_replacing`）。每个数据项使用 `INITIALIZE` 之后所指明的项的下标，该项自己可以带 `OCCURS`；需要多行时，下标存放在局部变量中，因为第一行就可能改变它们（`found_once`）；GnuCOBOL 除外，它对每个项重新求值。以字节存放的组项则直接放进它的区域。其中带 `OCCURS` 或 `REDEFINES` 的组项为此以字节存放（`find_areas`）：IR 给出所有出现的字节，不给重定义其他数据项的数据项。`BY` 之后为数据项时，是 IR 的各个 `MOVE`。IR 按地址把值移到表中数据项的每个出现，只带 `INITIALIZE` 之后那个组项的下标；Java 根据该地址和它的 `Datum` 中的表，把其余下标补成数字（`element_of`；GLOBAL 数据项用拥有它的程序的 `Datum`），找不到时拒绝。这种 `MOVE` 带过去的未定义标记也落到同一个出现上。Micro Focus 的 FASTINIT 下，若表的第一个元素要把 `FILLER` 数据项或指针复制给其他元素，`BY` 之后为数据项时拒绝，因为没有可在其中复制的组项。
- Micro Focus 的 **FASTINIT**：IR 在 `INITIALIZE` 之前把表的第一个元素中的 `FILLER` 数据项复制到其他元素。这时记录是 `Cobol.Area`，这些复制就是复制它的字节（`fast_copy`、`cobaltite_ir::undefined::first_element_copy`），并带有未定义字节和未知字节的标记：`Cobol.copyMarks` 把源部分的标记交给接收部分，包括 `ACCEPT ... FROM ENVIRONMENT` 的标记和 NULL 的标记，源不被当作使用它的字节（HRLHLHPDF90B）。
- **`PROGRAM COLLATING SEQUENCE`** 是字段 `collation`，一个 `Cobol.Order`，记着每个字符的位置以及每个位置上的第一个字符。字符的比较用它（`collation.compare(a, b)`），字符的 `MAX`、`MIN`、`ORD-MAX`、`ORD-MIN` 也用它；`run.ord-and-char` 为 `by-sequence` 时，`ORD` 和 `CHAR` 也用它。`SORT` 或 `MERGE` 的键取语句的顺序，没有则取程序的顺序。
- **WHEN-COMPILED** 为程序启动的时间，与 `cobaltite run` 相同：`Cobol.STARTED`，在加载 `Cobol` 时取时间。属性 `cobaltite.clock` 为测试把这个时钟设为固定的。
- **日期和时间**来自 `Cobol.clock`，以便测试可以设置它。

### 字符串

- **STRING** 是文本的和，由 `Cobol.insert` 放入其目标。如果前一行只是清空目标或 `INSPECT TALLYING` 的计数器，语句会自己设置它（`take_clearing`）。后面的数据项、分隔符或指针项可能在目标中时，`Cobol.Stringing` 像解释器那样逐项放入（`string_by_items`）；没有手册说明此时什么是正确的。GnuCOBOL 依次计算它们，因此下标、长度或函数的参数按名字就在目标中时，被拒绝（报错）。可能使运行停止的数据项、分隔符或函数，例如下标在数据项中的，如果语句不一定执行到它（在可能的溢出之后，或带有 `POINTER`），也这样逐项放入，写在 `if (!string.overflows())` 中。
- **UNSTRING** 从一个对象 `Cobol.Pieces` 中取得其各片段。语句只计算一次的下标是它之前的局部变量。可能使运行停止的接收项写在 `if (pieces.hasNext())` 中；带有 `POINTER` 时，这样的分隔符也是如此。在没有短语从另一个短语那里拿走内容的地方，**INSPECT** 使用 `String.replace`、`Cobol.count` 等，否则使用 `Cobol.tally` 和 `Cobol.replacing`。
- **INSPECT** 在带符号的数字中统计不含符号的数字，与解释器相同（`inspected`）。对这类数字（只允许区位十进制数）的 `REPLACING` 和 `CONVERTING` 改变它的数字并保留符号，即使变成零也一样，与 `Number::put_characters` 相同；放入非数字字符时程序结束。Java 的数字没有负零，所以这个数字保留它的字符：它在 `Cobol.Area` 中（`items_with_any_characters`），由 `Cobol.fieldDigits` 和 `Cobol.putDigits` 读取和设置。
- **PICTURE 中带 `P` 的数字**：`DISPLAY` 显示它的数字，加上 `P` 代表的零或其前面的小数点，与运行库 `moves.rs` 的 `display` 相同（`Cobol.showScaled`）。把带 `P` 的编辑项 `MOVE` 到数字时，取它显示的数，包括 `P` 代表的零（`Cobol.deEdit`，标度为负）。按 Micro Focus 的规则（`run.display-numbers = "micro-focus"`），`DISPLAY` 只显示存储的数字，不加 `P` 代表的零，也没有小数点：其他数字也同样转换为 USAGE DISPLAY（HRLHLHPDF80D），而 `P` 不是该项的字符（HRLHLHPDF40G）；`moves.rs` 的 `display_as` 也是如此。
- 变得过大的**计数器和指针**用 `Cobol.counted` 结束程序。

### 文件和报表

- **文件：** `read()` 在结束时返回 null。对 Micro Focus 的 `FDCLEAR`，每次 `write` 之后，记录区都得到 `DEFAULTBYTE` 的字节；有键的文件在 `INVALID KEY`、`NOT INVALID KEY` 和说明性过程之前（`clear_record`）。键无效或超出文件边界的 `write` 不改变记录区（`leavesRecordArea()`）。只被 `WRITE ... FROM` 和 `READ ... INTO` 使用的记录，如果是组项或普通文本，就没有字段，因为 `MOVE` 不改变其字符。数字、编辑项和 `JUSTIFIED` 的记录有自己的字段，按 `MOVE` 的规则传送。
- **RECORD VARYING ... DEPENDING ON：** `length()` 给出读取内容的长度，`withLength(n)` 在 `write` 之前。写出的是记录区的开头部分，与 COBOL 中相同，所以有多种长度的记录是 `Cobol.Area`。
- **带键的文件**是 `KeyedFile`（`keyed.rs`），先告诉它键，再告诉它做什么：`c.at(id).find()`。带 `try` 的方法在 COBOL 有 `INVALID KEY` 的地方返回 false；不带的方法结束程序，或只设置 `FILE STATUS`。`READ PREVIOUS`（`readPrevious()`）从当前读取位置继续，与解释器相同，`KeyedFile.Reading` 复制了解释器的状态。对 Micro Focus，`locksRecords(...)` 按 `LOCK MODE` 和指令说明文件怎样锁定记录，`reading(...)` 给出 `READ` 的锁短语。`UNLOCK`（`unlock(...)`）释放这些锁，`COMMIT` 和 `ROLLBACK` 释放所有文件的锁（`CobolFile.freeAllRecords()`）。对 GnuCOBOL 没有记录锁，`UNLOCK` 只设置 `FILE STATUS`。
- **文件的规则**各自独立遵循，与解释器相同：`asGnuCobol()` 表示 GnuCOBOL 的状态码（`files.status`），`counted()`、`varying()` 或 `headed(...)` 表示记录前的长度（`files.length-of-record`），带键的文件也一样：用 `headed()` 的索引文件与 `run` 写出的字节相同，`ofMicroFocus()` 表示行（`files.line-sequential`），`over(...)` 以及相对文件的 `keepsRest()` 表示记录区的其余部分（`files.rest-of-area`）。所以标准可以有 IBM 的状态码，同时有 GnuCOBOL 的长度和记录区。
- 带 `LOCK`、`NO REWIND`、`REEL` 或 `UNIT` 的 **`CLOSE`** 是 `closeWithLock()`、`closeNoRewind()` 或 `closeReel()`，`OPEN … NO REWIND` 是 `noRewind()`。它们给出与解释器相同的状态码：用 `LOCK` 关闭的文件再打开时得到 38，不是磁带的文件得到 07。
- **名字在数据项中的文件**在每次打开之前被告知名字：`f.named(path).openInput()`。
- **OPTIONAL 文件**被这样告知（`optional()`）。不存在的这种文件对输入没有记录，对其余方式则会被创建，与解释器相同；此时 `OPEN` 的状态为 "05"，对 `OUTPUT` 仅限 GnuCOBOL 的行顺序文件。与 cobc 相同，目录不存在的 GnuCOBOL 的 I-O 文件（顺序文件或相对文件），以及以 I-O 打开的行顺序文件，不会被创建：它们没有记录，`REWRITE` 给出 "43"，对相对文件的 `WRITE` 给出 "24"。对 GnuCOBOL，按键对不存在的这种文件的第一次 `READ` 报告结束。
- **记录区的其余部分**在读取较短记录时按 GnuCOBOL 的规则保留。所以在 `read()` 之前由 `over(area.text())` 说明那里有什么。`READ ... INTO` 只得到读取的内容，`whole(text)`。在相对文件中，整个记录区连同记录的长度都被保留。
- 文件末尾**不完整的定长记录**按 GnuCOBOL 和 ISO 1985 的规则读取，程序继续运行：每个 `READ` 都带有 `over(…)`，给出程序中记录的内容。如果程序没有该记录的字段（只有 `INTO` 和 `FROM` 提到它），则由文件自己保存：`keepsRecord()`。
- 对 IBM，**READ 留下的未定义字节**在较短记录之后，在解释器结束程序的地方结束程序，按 `cobaltite_ir::undefined` 的规则（`undefined.rs`）。这种文件的记录是一个区域，`Cobol` 保存区域的未定义字节：`READ` 之后的 `Cobol.readTo`，语句所用内容的 `Cobol.used`（在语句开始时检查），条件中的 `Cobol.defined`，`WRITE` 和 `REWRITE` 之前的 `checking`，以及 `INITIALIZE` 之前的 `Cobol.passedOver`：它保留这些标记，并在使用这些字节时给出提示。语句不会遗忘它没有存入的字节的标记。放入区域的内容不再是未定义的；向这种数据项的一部分 `MOVE` 只放入那一部分。
- **用 `CALL` 传递这类记录的一部分**时，在进入程序之前用 `Cobol.usedBehind` 检查实际参数之后的内容，范围以被调用程序的形式参数为限。传给更长形式参数的形式参数有第二个字段，例如 `behindA`，每个 `CALL` 都把从实际参数开始的记录放入其中（`undefined::carried`）。像 `R(1:N)` 这样的部分传给更长的形式参数时，得到记录中其后的字节（`Cobol.charactersFrom`）。尚不支持：被调用程序使用的更长的形式参数（[指南](../using/other-results.md#用-call-传递较短记录的一部分)）。
- **`SAME RECORD AREA`**：共用它的文件，其记录在同一个 `Cobol.Area` 中，大小取最大的记录；较小的记录是它的一部分。即使程序只用到其中另一个文件的记录名，`READ` 也会填充这个区。`SORT` 文件的记录也是如此。不论 `SELECT` 的顺序如何，这个区都在最先描述的记录之前声明。
- **字符数多于记录的 `RECORD CONTAINS`**（`has_longer_area`）：记录是一个与该子句一样长的 `Cobol.Area`，与解释器的存储相同；第一条记录之后的字节开始时与解释器中的相同。所有记录都是该子句的长度时（IBM，以及带 `RECMODE"F"` 的 Micro Focus），较短记录的 `WRITE` 和 `REWRITE` 把整个区交给文件。带它的 `SORT` 文件仍被拒绝。
- **`EXTERNAL`** 记录是区域，其存储由 `Cobol.external(record, name, size, byteAtFirst, program, canBeShorter, nulls...)` 给出：第一个程序创建它，Micro Focus 用该程序的 `DEFAULTBYTE` 的字节填满，只有对象引用为空（`nulls` 给出每个的位置和大小），其他方言字节都为 0；其他程序在长度允许时得到同一个存储。把它描述得更长的程序（或在规则不允许时更短的程序）在第一次被调用时结束运行，什么都不执行，消息与解释器相同（`the EXTERNAL record 共有 has 6 bytes in 副, but 4 bytes in the program before`）：它的对象此时在类的初始化中创建，`main` 报告 `ExceptionInInitializerError` 里的失败（`Cobol.failed`）。对尚未调用的程序的 `CANCEL` 与解释器一样什么都不做，也不触及它的类（`Cobol.isLoaded`）。`EXTERNAL` 文件是同一个 `CobolFile`，由 `CobolFile.external(name, () -> ...)` 为第一个程序创建；每个程序仍设置自己的 `FILE STATUS`，并有自己的说明性过程。
- **`LINAGE`**：每次 `OPEN` 之前，文件取得该子句此时的值 `f.paged(lines, footing, top, bottom)`；`WRITE` 之前只在它转到下一页时才取得，`if (f.turnsPage(1)) { f.paged(...); }`。文件像运行时的 `write_on_page` 那样自己记住页面和 `LINAGE-COUNTER`（`f.linageCounter()`）。带 `END-OF-PAGE` 的 `WRITE` 之后询问 `f.isAtEndOfPage()`；`WRITE` 没有出错且没有到达页尾时执行 `NOT END-OF-PAGE`。
- **文件错误的说明性过程**是类 `CobolFile.Declarative` 的字段，执行它们的节。语句告诉文件程序为它准备了哪些说明性过程：`f.declaring(errors).openInput()`；`f.declare()` 执行此时需要的那个，即对文件打开方式而言的第一个。如果执行了，语句的其余部分就被略过：`if (!f.declare()) { ... }`。`unexpected()` 表示文件结束或无效键是错误，因为语句没有处理它的短语。外层程序中的 `USE GLOBAL` 说明性过程是该程序的类的字段，这个类包含本程序的类：`Outer.this.errUse`。除 Micro Focus 外，所有方言都是 `Outer.this.errUse.apart()`，它有自己的 PERFORM 和 `TIMES` 计数。
- **文件错误的说明性过程**是类 `CobolFile.Declarative` 的字段，执行它们的节。语句告诉文件程序为它准备了哪些说明性过程：`f.declaring(errors).openInput()`；`f.declare()` 执行此时需要的那个，即对文件打开方式而言的第一个。如果执行了，语句的其余部分就被略过：`if (!f.declare()) { ... }`。`unexpected()` 表示文件结束或无效键是错误，因为语句没有处理它的短语。外层程序中的 `USE GLOBAL` 说明性过程是该程序的类的字段，这个类包含本程序的类：`Outer.this.errUse`。对 Micro Focus，`SORT` 和 `MERGE` 也为 `USING` 和 `GIVING` 的每个文件调用 `f.declare()`；过程返回后语句是否继续，由 `CobolSort.goOn` 决定（`UFI043`）。
- **SORT** 是 `CobolSort`（`sorting.rs`），一个内存中的列表。每个键是一个比较器，从记录的文本中取出它的部分。区位数字按解释器的读法读取（`Cobol.fromZoned`），字符不是数字时也一样：按规则 `run.invalid-zoned`，对 GnuCOBOL 取每个字符的最后四位，对其他方言则结束程序，对 Micro Focus 给出错误 163。程序的 main 方法按该规则设置 `Cobol.readsLowBits` 和 `Cobol.stopsWith163`。如果记录长度不同，每个记录保留属于它的末尾空格，但按 GnuCOBOL 的规则（`asGnuCobol`），所有记录都与记录区一样长。
- **报表**（`reports.rs`）：IR 把报表语句做成其他操作，作用于不属于任何数据项的位置（`ReportStorage`）。LINE-COUNTER、PAGE-COUNTER、SUM 的计数器以及控制项的已知内容是字段；每个要打印的行是一个 `Cobol.Area`，其中的项像区域中的项一样有方法。IR 的每个例程（例如打印一个组的例程）是一个方法：控制会返回时，它的块是循环中 `switch` 的各个 case，否则依次排列。`GENERATE` 所加的内容按带 `SUM` 的条目的位置查找，条目在 copybook 中时也一样。`CobolFile.print` 和 `printPage` 打印行并换到下一页，与解释器相同。

## 测试

- `programs.rs`、`files_and_calls.rs`、`nested_and_shared.rs` 和 `keyed_and_sorted.rs` 包含针对每种特性的程序，还以文本形式比较整个类。
- `hexadecimal.rs` 用于 IBM 的浮点，`gnucobol.rs` 包含针对 GnuCOBOL 规则的程序，随机程序如果没有被拒绝，也按这些规则比较。
- `random.rs` 生成带有随机数据、字符串、控制流、记录、有多种描述或长度的记录、嵌套程序、记录长度不同的文件以及带键文件的程序；`COBALTITE_FUZZ` 是生成多少个，`COBALTITE_SEED` 是从哪里开始。

它们需要 JDK（17 或更新）。将 `COBALTITE_COBC` 设为 `cobc` 的路径时，带注释 `AGAIN` 的程序会与 GnuCOBOL 比较；没有它时，这些程序被略过。

`COBALTITE_NIST_JAVA=1` 使 `apps/cobaltite-cli/tests/nist.rs` 也翻译 COBOL 85 测试套件的程序，并将其报告与 `cobaltite run` 的报告比较；见该文件开头。带输入描述的程序通过 `COBALTITE_INPUT` 得到描述；NC214M 的描述让日期和时间停住（`now`），所以显示它们的报告也整体比较。
