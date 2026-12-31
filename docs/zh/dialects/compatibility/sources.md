# 源格式和嵌入语言

[English](../../../dialects/compatibility/sources.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility/sources.md)

本文是英文版 [`docs/dialects/compatibility/sources.md`](../../../dialects/compatibility/sources.md) 的翻译，以英文版为准。

属于 [版本与支持情况](README.md)。相关：[文档目录](../../README.md#文档目录)

| | 状态 |
| --- | --- |
| 固定、自由、可变、TANDEM 格式 | ✔ |
| 字面量中的制表符 | GC ✔ 到下一个制表位为止的空格，制表位由 `--tab-length` 或 `--tab-stops` 决定，默认 8 列（cobc 3.2，实测），[受影响的程序](../../using/other-results.md#gnucobol-字面量中的制表符)；MF ✔ 按 `SOURCETABSTOP`（HRCDRHCDIRCE）；NetCOBOL ✔ 保留制表符（J2UL-2305-03Z0，第 583 页）；RM/COBOL（User's Guide 12，第 150 页）、ACUCOBOL-GT（Reference Manual 8.1.3，第 2-10、2-11 页）和日立（3021-3-602-50，第 741 页）✘ 应为空格，但这里保留制表符：尚未实现；其他方言 ◐ 保留制表符，因为[没有找到说明的手册](../../../evidence/README.md#tabs-in-a-source)。Pro\*COBOL 的 `EXEC SQL` 字面量中默认拒绝（`USQ052`） |
| 每字符多字节的编码中固定格式和可变格式的列 | ◐ MF、IBM、GC 和 Pro\*COBOL 按 `--encoding` 的字节计数，包括 UTF-8，副本文件也一样；其他方言用 Koopa 的列。UTF-8：IBM ◐，因为 Enterprise COBOL for z/OS 只读取 EBCDIC 源程序（SC27-8714-03，第 353 页），而直接证据，即列是字节位置（SC28-3117-01，第 648 页），来自 COBOL for Linux on x86 1.2，它不是该方言的版本；GC ✔（cobc 3.2，实测），MF ◐，因为它的页面只对自由格式（UTF8 的 256 字节，`qEqyn_rdUHZxTI1S~ofKyA`）和一般意义上的列（术语表）这样说；Pro\*COBOL 从 11.1 起拒绝非 ASCII 的 UTF-8。制表位也按这些字节计（MF ◐：没有页面直接就制表符这样说）。不执行：跨过区末尾的字符、字节数未知的字符，以及按字节计列时的 UTF-16（[input.md](../../using/input/README.md#源程序的编码)） |
| 可变格式程序文本的结尾 | ◐ 第 250 列，按字节计数。GC ✔：其后的文本被忽略（cobc 3.2，实测）；MF ◐：其后的文本被拒绝，因为其页面只给出上限 "250 single-byte or 125 double-byte characters"（HRLHLHINTR01U999，`OBGYGeKWSP4ZyaeXvNcpBQ`）；IBM：拒绝，因为不支持其扩展源格式（B 区到第 252 列，SC28-3117-01，第 45 页），`PROCESS` 或 `CBL` 语句中的 `SRCFORMAT` 也被拒绝（SC28-3118-01，第 284 页）；其他方言拒绝。跨第 250 列的字符不执行（[input.md](../../using/input/README.md#源程序的编码)） |
| 含多字节字符的字面量的续写 | IBM ✔ 拒绝，DBCS 字面量也拒绝（SC28-3117-01，第 48 页；DBCS 字符见 SC27-8713-03，第 58 页）；MF ✔ 续写混合字面量（HRLHLHDBCS01S015，"This restriction has been removed"），拒绝 N 或 G 字面量（HRLHLHDBCS01S012、HRLHLHDBCS01S013）；GC 全部续写（[input.md](../../using/input/README.md#源程序的编码)） |
| 字面量给出的名字（每字符多于一个字节的编码） | ◐ 降级为该字面量在 `--encoding` 中的字符，与程序名相同：ENTRY（HRLHLHPDF902）、EXTERNAL、METHOD-ID（HRLHLHOOXT07）、类的文件、MAP、国家字面量的 CALL 名、MAPNAME（HRCDRHCDIR8X；含 ASCII 以外字符且超过 8 字节的名字被拒绝，因为没有页面说明按字符还是按字节计数）；入口点名字的 127 字节按该编码计数（HRPGRHPROG03）；不是字符的字节被拒绝。`cobaltite run` 在运行时按该编码读取 CALL、CANCEL、INVOKE、ASSIGN 和环境变量的名字，拒绝不是字符的字节（BKFHFHNAMEU002）；在 UNIX 上文件名以及环境变量的名字和值按程序的字节交给系统，在 Windows 上按字符。EXEC CICS 命令的名字（如 `LINK PROGRAM`、`FILE`、`QUEUE` 和 `MAPSET`）也一样（[cics.md](../../execution/cics.md#值与字符)），CICS 放入数据的内容也一样：描述中 `cics` 的文本，以及 `ASSIGN PROGRAM`、`RETRIEVE` 和 EIB 给出的名字，都是该编码的字节，在其中没有唯一代码的字符被拒绝。描述中的这些文本也一样（[input.md](../../using/input/README.md#texts-of-the-description)）：`ACCEPT` 的值（HRLHLHPDF801）、`parm`、`parameters`、`calls` 通过 CALL（HRLHLHPDF902）和 `LINK` 设置的内容、`environment`（HRLHLHPDF80D）、`arguments`、`communication` 的消息、`WEB EXTRACT` 给出的 `cics.web` 的请求（HRRHCAPISE0I）、`ims` 的文本（段和消息），以及在屏幕上为 `ACCEPT` 输入的 `keys`；Java 也以该编码放入 `parm` 和 `parameters`，以相同的消息拒绝相同的字符；DL/I 的名字按 ASCII 字节比较，其他字节不指向任何东西（[dli.md](../../execution/dli.md#工作原理)）。编译后的程序也一样；两者对 CD 区域中的名字也如此（atcomm），在该编码下 12 个字节容纳不下的名字被拒绝。Java 也一样，包括类库从数据中取得的名字和程序设置的环境变量，但在 UNIX 上，若 JVM 会给出别的字节，则拒绝文件名映射之后原样交给文件系统的、超出 ASCII 的文件名部分，并在需要字节时拒绝含有多个编码的字符的名字（见[翻译为 Java](README.md#翻译为-java)）。Java 拒绝每个带 CD 的程序并指出该 CD，因此不会以任何编码读取 CD 中的名字（atcomm；cobaltite-java 的 `tests/communication.rs`）。`--started-by` 和 `COBALTITE_STARTED_BY` 按 12 个字符计数，填入区域时再按该编码的字节计数（[communication.md](../../execution/communication.md#运行一个程序)）。◐，因为 Java 对 CD 中的名字只是拒绝而没有实现（[input.md](../../using/input/README.md#源程序的编码)） |
| 字面量中编码有两种码位的字符（Shift_JIS 的 ≒ X'8790'/X'81E0'、纊 X'ED40'/X'FA5C'） | ✔ 解释器、编译后的程序和 Java 在字母数字字面量中保持源程序的码位（VALUE、88、MOVE、比较、DISPLAY、WRITE、`ALL`、78 常量），跨续行、COPY 和 REPLACING；两个码位是两个字符（GUID-8D8BB85B、HRLHLHDBCS0ZU902）。`analyze` 的图中这样的语句带 `bytes`（[graph-export.md](../../ai/graph-export/README.md#有两种码位的字符)）。拒绝：不是从文件读取的文本、无法得知的码位、含这种字符的国家字面量（HRLHLHCLANU014F003）。仅 EXEC SQL 文本为 ◐：解释器和编译后的程序把源程序的码位发给 Oracle，而 Java 发送字符（字符集不同的数据库也会把该码位转换为这个字符），在字符集与 NLS_LANG 相同的数据库上拒绝这样的语句；在 JA16SJIS 数据库上由 tests/oracle-sjis 测试（static-8790、dynamic-8790；[input.md](../../using/input/sqlca.md#与数据库相同的字符集)）；`CALL "SQLGLS"` 在解释器、编译后的程序和 Java 中都给出源程序的码位（Pro\*COBOL Programmer's Guide 10.2, 8-16），ORACA 的 ORASTXTC 也一样（19, 8.4.5.8）；ORASFNMC 是文件名在源程序编码中的字节，文件名含这种字符时无法得知（19, 8.4.5.9） |
| 其他格式，例如 GnuCOBOL 的 COBOLX | ✘ |
| 条件编译：`>>IF`、`>>EVALUATE`、`$IF` | ✔ MF：`CONSTANT` 和 78 级的常量、生效的指令、带计算的 `>>DEFINE`；无法求出的条件被拒绝（[指南](../../using/directives.md#if-和-if-的条件)）；从 11.0 起，单独的布尔值需要 `BINLIT"BOOLEAN"`；没有给出平台时，`__unix` 或 `__windows` 的条件若结果因平台不同，则被拒绝 |
| 页面禁止的 `COPY` 和 `REPLACE` 写法、续行 A 区中的文本、自由格式中超过 256 字节的行 | MF ✔ 拒绝，`check` 也会报告（[指南](../../using/replace.md#被拒绝的写法)） |
| `$SET`、`$IF`、`$ELSE`、`$END`、`$DISPLAY` 行的 `$` | MF ✔ 固定格式和可变格式为第 7 列，自由格式为第 1 列；其他位置被拒绝，包括制表符之后和副本中（Visual COBOL 11.0 的 HHBUCHCOMP08；Enterprise Developer 2.1 的 HRLHLHCOMP0J；Visual COBOL 12.0 的 qEqyn_rdUHZxTI1S~ofKyA）。GC ◐：在固定格式和可变格式中也接受更靠右的位置 ✔（cobc 3.2，实测）；自由格式中缩进的行在 `EXEC SQL` 块之外被拒绝，尽管 cobc 3.2 会把它当作指令执行：要读入它，指令解析需要知道这些块。MF 和不指定方言时这样的行也被拒绝。见 [input.md](../../using/input/README.md#micro-focus-的指令) |
| 带 `PREFIXING`、`SUFFIXING` 和 `JOINING` 的 `COPY` | ◐ 依据 Micro Focus 的手册（Visual COBOL 11.0 的 HRLHLHCOMP02），没有与编译器比较过 ²³ |
| Pro\*COBOL 的条件预编译：`EXEC ORACLE DEFINE`、`IFDEF`、`IFNDEF`、`ELSE`、`ENDIF` | ◐ 每条独占一行时作为指令处理 ²⁴ |
| 使用 Pro\*COBOL 时，`EXEC SQL` ... `END-EXEC` 中第 1 列为 `$` 的行，例如 PL/SQL 的 `$IF` | ✔ 属于该块，不是 Micro Focus 的指令，因为 Pro\*COBOL 在编译器读入程序之前就处理了该块（Pro\*COBOL Programmer's Guide 10.2 第 1-1 页）。在块外，以及使用 OpenESQL 或不使用预编译器时，它们照旧是指令；OpenESQL 的页面没有说块内的情况（测试 `dollar_lines_in_blocks_of_pro_cobol`） |
| `EXEC SQL` | ◐ 常用语句；其余被跳过 ²⁵ |
| `EXEC CICS` | ✔ 命令及其选项；EIB 字段 |
| `EXEC DLI` | ✔ |
| `CALL 'CBLTDLI'` | ◐ 对数据流而言与其他调用无异；使用 `--input` 时执行，参见 [dli.md](../../execution/dli.md) |
| `EXEC HTML` 等 | ◐ 保留文本，但不分析其内容 |

²³ 带 `PREFIXING`、`SUFFIXING` 和 `JOINING` 的 `COPY`，依据 Visual COBOL 11.0 的 HRLHLHCOMP02：

- `PREFIXING` 和 `SUFFIXING` 把它们的单词放在以下名称的前面和后面：层号之后的名称（`FILLER` 除外）、`REDEFINES` 之后的名称（层号 01 的条目除外）、`RENAMES` 之后的名称和限定词，以及 `OCCURS` 中的索引名和 `KEY IS` 之后的名称和限定词；对这些名称的其他引用不改变。
- 该页还提到地址名（“アドレス名”；Wayback Machine 于 2024-11-11 保存的 Visual COBOL 7.0 英文页面写的是 "address name"）。只有 Hitachi 的 `ADDRESSED` 子句定义这种名称（COBOL2002 言語 拡張仕様編，3021-3-605-60，15.2.1 和 15.3.1，第 308-309 页），而 Micro Focus 没有这个子句，所以 Micro Focus 的拷贝簿里没有地址名：含有 `ADDRESS OF` 的拷贝簿和其他拷贝簿一样被复制（测试 `copy_prefixing`）。
- 那里这几种格式同样没有方言图标，所以只在 `PREFIXING`、`SUFFIXING`、`JOINING` 和 `DISJOINING` 是保留字的地方接受它们：表中有这些词的产品（3.0 到 11.0，HRLHLHARES01U005）从 `MF"13"` 起，2.3 及更早版本、`NOMF` 和 `DIALECT"OSVS"` 下不接受；其他情况下拷贝簿会被略去，并给出问题（`crates/cobaltite-parser/tests/micro_focus.rs` 中的测试 `copy_prefixing`、`copy_joining_names` 和 `copy_formats_need_their_words`）。
- 不带 `DISJOINING` 的 `JOINING w AS PREFIX` 在层号之后和 `REDEFINES` 之后的名称（层号 01 的条目除外）前面加上 `w-`，`AS SUFFIX` 则在后面加上 `-w`；对 Fujitsu 只适用于其 `XMDLIB` 和 `XFDLIB` 的描述符，层号 01 也包括在内（NetCOBOL V11.1 语言参考）。
- 带 `DISJOINING` 时，它替换到连字符为止或从连字符起的单词部分。
- 其他情况下拷贝簿会被略去，并给出问题。

²⁴ Pro\*COBOL 的条件预编译：

- 每条指令独占一行；跨行的拒绝运行，SQL 预编译器不是 Oracle（`--sql oracle`）时也拒绝。
- 符号由 `EXEC ORACLE DEFINE` 或 `-D` 定义，`-D` 相当于预编译器的 `DEFINE=`。
- Pro\*COBOL 安装时会自行定义一些符号，手册点名的有 CMS、MVS、UNIX、VMS：这几个若未定义，程序拒绝运行。
- 其他符号算未定义，并有一条备注列出这些符号（G 2-18）。

²⁵ `EXEC SQL`：

- 注释 `/* ... */`，包括 Oracle 的提示，按其 SQL Language Reference 为注释，不在语句的文本中；`--` 到行尾也是，包括提示 `--+`，按 Pro\*COBOL 指南（12.2、23）的 2.2.6 "Comments"，但 `END-EXEC` 之后不是，那里是 COBOL。
- 紧接在单词之后的 `--` 也开始注释：`:N--(note)` 和 `COL--note`。在带冒号的宿主变量名内部，如 `:A--B`，它是名字的一部分。不带冒号的 COBOL 名字也一样：`VAR` 的项、描述符、`FETCH` 的 `INTO`、`WHENEVER` 中的段落。`SELECT` 的 `INTO A--B` 被拒绝，因为数据库会把其余部分当作注释。测试 `two_hyphens_inside_a_name_without_a_colon_4_34`、`oracle_method_4`、`two_hyphens_after_a_word_start_a_comment_2_2_6` 和 `two_hyphens_inside_the_name_of_a_host_variable_2_2_6`（run 和 Java）。
- `DELETE` 可以给它的表一个名称（`DELETE FROM T A WHERE A.C = :X`），即该指南 E.18 "DELETE (Executable Embedded SQL)" 中的 alias。
- 在 `sql = "oracle"`（`--sql oracle`）下，`SELECT` 和 `FETCH` 的 `INTO` 中没有冒号的名称，若是数据项，就是宿主变量（也可以是用组项限定的 `GROUP.ITEM`，见指南 4.3.2.1 "Group Items as Host Variables"），因为 Pro\*COBOL 接受它：从 Precompilers 1.8 到 26ai 的所有手册中，FIPS 标记器都把它列为 Oracle 的扩展（FIPS 选项）。从 11.1 起，其统一解析器（`COMMON_PARSER=YES`）不接受它，给出该选项（`--precompiler-option COMMON_PARSER=YES`，见 input.md）时会被拒绝；默认值是 `NO`。其他预编译器不接受。
- Pro\*COBOL 样例中的以下 Oracle SQL 也能理解：`ROLLBACK [WORK] FORCE 'text'`（指南 12.2 的 E.52 "ROLLBACK"、E-60 和 E-61、3.13、3-19）；带会话参数的 `ALTER SESSION SET`（SQL Language Reference 23ai 第 11 章第 106 页）；日期、时间戳和间隔字面量（第 2 章第 66 至 71 页），`TRUE` 和 `FALSE` 以及布尔值单独作条件（第 2 章第 34 至 37 页）；`MODEL` 子句（第 19 章第 41、51 和 52 页），不含单元赋值的 FOR 循环和规则的 ORDER BY；子查询的 `WITH READ ONLY` 和 `WITH CHECK OPTION`（第 15 章第 205 页）；带各选项的 `CREATE SEQUENCE`（第 15 章第 3 页）；表的 `ORGANIZATION HEAP` 或 `INDEX`（第 15 章第 53 页）。测试 `rollback_force_of_pro_cobol`、`alter_session_set_of_oracle`、`datetime_and_boolean_literals_of_oracle`、`sequences_and_organization_of_oracle` 和 `subquery_restriction_and_model_of_oracle`，在 crates/cobaltite-parser/tests/issues.rs。
- `EXEC SQL INCLUDE` 的拷贝簿按 Pro\*COBOL 手册中 INCLUDE 选项的顺序查找：先在预编译器的当前文件夹，再按顺序在 INCLUDE= 的文件夹中（19c，14.7.24，GUID-FEDE115B；2.3.3.2，GUID-29FE45D4），再按顺序在拷贝簿文件夹中（这是 Cobaltite 的规则，不是 Pro\*COBOL 的），最后在内置拷贝簿中（代表其标准文件的目录）；在这些文件夹中先找 `.cob`，即其源文件的默认扩展名，"usually COB"（其指南 12.2 和 23 的 2.3.3.1 "Filename Extensions"），再找任何扩展名。

解析所需的时间，单位为每行 µs，由 `parse_speed time` 和 `parse_speed time sql` 在测试用的机器上测得：1,000 到 30,000 行的虚构 COBOL 程序为 37 到 44，与之前相同。嵌入的 SQL 更慢，子查询嵌套得越深越慢，因为 `SQL.kg` 中每一层括号都有自己的 `%upto` 和 `%balancing`：

| 子查询嵌套层数 | 1 | 2 | 3 | 4 | 5 | 6 | 2,000 行 SQL |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 之前 | 176 | 318 | 481 | 663 | 873 | 1,106 | 581 |
| 现在 | 117 | 197 | 285 | 389 | 514 | 658 | 345 |

慢的原因：每个限制器（limiter）在每个 token 处都要试一次，每个平衡器（balancer）也在每个 token 处查找配对的开始或结束；每次尝试都会往后读，从而又让其他的也去尝试。

改了什么：现在尝试之前先看下一个 token，每个位置只看一次；解析器不可能以它开头的就不再尝试。这只在尝试不会把读到的 token 告诉平衡器的地方进行：

- 平衡器自己的尝试中。
- 没有平衡器的地方。

其他地方，平衡器会记住在试限制器时找到的东西，不去尝试就会改变树（`embedded_select_with_a_subquery`）：

- 平衡器把配对记在其括号之前的那个 token 上，并在当时有效的限制下尝试能闭合它的东西。
- 在 `WHERE X NOT IN ( SELECT Y FROM T2 ) ORDER BY A` 中，子查询的 `%notnested ')'` 让流停在它的 `)` 处，因此解析器读到 `T2` 时，外面 `WHERE` 的平衡器找不到这个 `)` 闭合了它们的配对。
- 只有在 `T2` 处试 `WHERE` 的 `whereBoundary` 时（那时限制不起作用）它们才找得到，并把结果留到解析器再次读到 `T2` 时使用。
- Koopa 也是如此：保留这类匹配正是它对这个程序的修正（37fc33c，测试也是由它加入的），但那里没有说明为什么平衡器自己不能再次找到这个 `)`。

树没有变化：各项测试、完整的 golden 文件，以及对虚构 SQL（`parse_speed write-sql`）和测试中的程序运行 `parse_speed digest`，结果都与之前相同。

在平衡器监听的地方记住规则的结果（按平衡器记住的全部内容和限制器的顺序区分，并恢复它们之后的状态），树不变，但更慢：嵌套 6 层时只有 22% 的匹配能再次用上，其余的在平衡器记住的内容或限制器的顺序上不同（6 层每行 939 µs，2,000 行 SQL 每行 495）。所以没有采用。

没有 `END-EXEC` 的 `EXEC SQL`、`EXEC CICS`、`EXEC DLI` 或其他 `EXEC` 语句，现在以线性时间解析。

- 以前：这样的语句（例如固定格式下 `END-EXEC` 在第 72 列之后）每遇到一条都要读到源程序末尾，因此时间随它们数量的平方增长：500、1,000、2,000 个段落、每段一条没有 `END-EXEC` 的 `UPDATE`，分别用时 10.6、35.9、138.9 s（`parse_speed time unterminated`）。
- 现在：`EXEC` 语句先向前查找它的 `END-EXEC`（反正结尾也需要它），而且解析器会记住：在没有限制、也没有询问平衡器的情况下查找一个关键字或字面量，直到源程序末尾都没有找到的位置，只要此后源程序没有被改动。现在分别用时 0.21、0.45、0.88 s。
- `crates/cobaltite-parser/tests/speed.rs` 中的测试 `statements_without_end_exec_take_linear_time` 统计解析器读取的次数，因此不受机器负载影响；没有这项修改时它会失败（100 个段落用时 4.7 s，400 个 79.4 s）。

树、token 和消息都没有变化（各项测试、完整的 golden 文件，以及对这类程序修改前后的 `parse_speed dump`），只有两处例外，都是因为不再对无法结束的语句尝试 SQL 规则：

- 程序能被理解时，最远匹配的规则（`final_rule_stack`）是该语句外层的规则，而不再是第一条没有 `END-EXEC` 的 `EXEC`（它一直读到源程序末尾）的 SQL 规则；位置（`final_position`）是程序匹配到的最后一个 token，而不是那些规则在它之后读到的内容（例如最后一行的行尾）。
- 这样的语句使程序无法理解时，出于同样的原因，错误“Incomplete parse”落在该语句外层规则取到的最后一个单词上，例如最后的 `STOP RUN.` 中的 `RUN`，并给出这些规则，而不再落在其后的句点上、给出 SQL 规则（测试 `place_of_a_statement_without_end_exec`）。

用 `check`（以及 `layout`、`flow`、`uses`）扫描整个代码库时，文件在多个线程上处理：线程数等于 CPU 数，或由 `--jobs` 指定。无论线程数多少，输出都相同，并按文件的顺序给出。

在测试用的机器（128 个 CPU）上测量，使用一个虚构的代码库：1,000 个面向 Micro Focus 的 Pro\*COBOL 程序，每个 3,000 行（`parse_speed write-corpus DIR 1000 3000`）：

- 104 个共用的 copybook（100 个记录，4 个段落），用 `REPLACING` 复制；
- 共 3,004,090 行，103 MB；
- `check --dialect MF --sql oracle --preprocess -I copy`。

| | 时间 | CPU | 内存峰值 |
| --- | --- | --- | --- |
| 以前，逐个文件处理 | 9 min 21 s | 99% | 225 MB |
| `--jobs 8` | 58 s | 785% | 513 MB |
| `--jobs 32` | 16 s | 2,939% | 1.3 GB |
| `--jobs 128`（该机器上的默认值） | 7.6 s | 9,475% | 4.1 GB |

用同一语料在[内存步骤](../../execution/performance.md#整个仓库扫描的内存2026-12-21)之后重新测量：`--jobs 32` 924 MB，`--jobs 128` 2.9 GB（14.4 s 和 8.1 s，机器上有其他测试在跑）；输出相同。单个 3,000 行的文件：`scan_mem` 测得峰值 30.4 MB，原为 39.0 MB。

- 单线程处理一个文件要 0.48 s，约每行 160 µs。其中解析（含预处理和 COPY）占 0.39 s（读文件不到 1 ms），语义模型占 0.074 s，检查以及调用的单元占 0.0004 s（100 个文件，`check --jobs 1`）。解析的 0.39 s 中，从源读取记号（预处理、COPY 与 REPLACING、记号化）占 0.054 s，语法匹配和建树占 0.33 s。
- 语义模型在 Micro Focus 下只做一遍，0.074 s：只是假定或开放的规则都是运行时行为的规则，没有一条会改变分析（`run.pointers` 只在它是 GnuCOBOL 的值时影响分析）。去掉这些规则再分析一遍、用来标出依赖它们的结果的第二遍，只在其中有规则能改变分析时才做（例如 COBOL 85 标准留下开放的规则），再做一遍需 0.074 s。一遍中：建立模型 0.020 s，解析引用 0.017 s，数据项的使用 0.015 s，流程 0.008 s，类型 0.004 s，其余各步均不到 0.003 s。
- 语法只构建一次，由所有线程共用。每个解析对自己复制进树的名称和标记使用自己的 `Rc`，各线程不共享引用计数：若在那里用 `Arc`，32 个线程要 52 s 而不是 16 s。
- 128 个线程时 CPU 时间为 615 s，32 个线程时是 460 s：这 128 个 CPU 是 64 个核，每核两个线程。
- 每个线程持有正在解析的文件的树，3,000 行约 20 MB（[内存步骤](../../execution/performance.md#整个仓库扫描的内存2026-12-21)），所以内存峰值随线程数增长。
- `analyze`（图导出，docs/ai/graph-export/README.md）对其中 100 个程序（每个 3,000 行）：

  | | 时间 | CPU | 内存峰值 | 写出 |
  | --- | --- | --- | --- | --- |
  | 全量，`--jobs 32` | 29 s | 490% | 12.7 GB | 4.9 GB |
  | 全量，`--jobs 128` | 27 s | 1,532% | 16.8 GB | 4.9 GB |
  | `--base`，改动一个程序，`--jobs 32` | 24 s | 577% | 7.3 GB | 68 MB |
  | `--base`，改动一个程序，`--jobs 128` | 24 s | 1,685% | 11.5 GB | 68 MB |

  输出主要是 `graph.ndjson`（2.5 GB）和各单元（2.5 GB，每个程序 25 MB）。CPU 使用不多：大部分时间用于写文件（128 线程时系统时间 299 s）和内存。增量运行仍会重新读取全部单元，不只改动的那个。

- 测试 `check_of_a_repository_is_the_same_with_any_number_of_threads`（apps/cobaltite-cli/tests/scan.rs）用 1、4、32 个线程检查一个这样的小代码库，并与 `tests/scan/check.txt` 比较。

固定格式下，第 73 到 80 列是标识区，不是程序文本。若 `END-EXEC` 越过第 72 列，或整个在第 72 列之后，它所在的语句就没有结尾；源程序可能是为读取更长行的编译器写的。这时会给出一条提示。这只是提示：源程序仍按原样读取。

- 提示每个源程序一次，指出第一处这样的行、共有几行、有多少行在第 72 列之后还有文本。
- 它说明告诉 Cobaltite 的方法：`--format VARIABLE`、`cobaltite.toml` 的 `[source]` 中的 `format = "variable"`，或作为 Micro Focus 指令的 `SOURCEFORMAT"VARIABLE"`，写在源程序开头的 `$SET` 中，或来自源程序之外（`--directives`、`cobaltite.toml` 的 `[source]` 中的 `directives`、`cobol.dir`），见下文“源程序中的选项”（测试 `remark_on_end_exec_cut_at_column_72` 和 `end_exec_past_column_72_and_the_format_of_a_project`）。
- 其他单词不检查，因为许多程序中单词正好在第 72 列结束，序号紧接着开始（COBOL 85 测试套件 CM103M 中的 `TIME-RECEIVEDCM1034.2`）。

## 副本在哪里查找

名称中不带文件夹的副本先在一个文件夹中查找，再在副本路径（`-I`，或项目的 `paths`）中查找，然后在方言读取 COBCPY 时查找其文件夹（[见下文](#cobcpy-与-copypath)），最后在内置副本中查找。先查哪个文件夹取决于方言：

| | 先查的文件夹 |
| --- | --- |
| IBM（默认） | 编译器的当前文件夹，而不是程序的文件夹：在项目（`cobaltite.toml`）中是项目的文件夹，与 `cobol.dir` 相同，否则是运行 Cobaltite 的文件夹（Enterprise COBOL 6.1 和 6.2 的 "Copy member search order"，rlcdscopc；4.2 的 Programming Guide，SC23-8529-01，第 283、288、364 页："1. In the current directory 2. In the paths you specify with the -I cob2 option 3. In the paths you specify in the SYSLIB environment variable"） |
| Micro Focus | 主源程序的文件夹，副本中复制的副本也是如此（HHBUCHCOMP0D；Server Express 4.0 SP2 编译器一章的 6.6.1 "检索顺序"）。程序名不带文件夹时（`cobaltite run MAIN.cbl`），该文件夹就是当前文件夹。使用 `COPYSEARCH"RM-EXPANDED"` 时先查当前文件夹，再查副本路径。使用 `COPYSEARCH"RM"`（`DIALECT"RM"` 会设定它）时只查当前文件夹；只有副本路径中才有的副本会被拒绝，因为该页没有说明 `"RM"` 是否查找副本路径（GUID-FBE3DF53）。2.1 至 3.0 中副本路径排在该文件夹之前（[见下文](#cobcpy-与-copypath)） |
| GnuCOBOL | 编译器的当前文件夹，然后是 `-I`，不是程序的文件夹，与 cobc 3.2 的实际行为相同（见下文 "GnuCOBOL：先查的文件夹"） |
| 其他方言 | 程序的文件夹，与以前相同 |
| Pro\*COBOL 的 `EXEC SQL INCLUDE` | 当前文件夹：Pro\*COBOL "searches first in the current directory, then in the directory specified by INCLUDE"（其指南 8.0.5 至 26 的 INCLUDE 选项），之后按顺序在 INCLUDE= 的文件夹中，在拷贝簿文件夹之前（[INCLUDE](../../using/input/procobol-options.md#procobol-include-option)）。`COPY` 由编译器处理。OpenESQL 的 `EXEC SQL INCLUDE` 与 `COPY` 的查找方式相同 |

**使用默认方言 IBM 或使用 GnuCOBOL 时，只有从程序所在的文件夹运行 Cobaltite，或者该文件夹是副本路径之一，才能找到程序旁边的副本。**

- 如果找不到某个副本，或者取了同名的内置副本，而程序旁边有同名文件，消息会列出查找过的文件夹，并说明为什么没有取那个文件。
- 消息还会说明如何取到它：从那个文件夹运行 Cobaltite，把该文件夹加入副本路径（`-I`），或者选择一个查找程序文件夹的方言（`--dialect`）。

**GnuCOBOL：先查的文件夹。** Cobaltite 按 cobc 3.2 的实际行为，与其指南不同；与执行程序时一样，GnuCOBOL 以此为准。

- cobc 3.2.0，Linux 和 Windows：在 `main` 的上一级文件夹中运行 `cobc -E -I lib main/T.cbl`，没有找到 `T.cbl` 旁边的副本，但找到了当前文件夹中的副本。
- 指南说 "the folder in which the program being compiled resides"：OpenCOBOL 1.1 Programmers Guide 的 7.1.8；GnuCOBOL Programmer's Guide 3.1 的 10.1.4 "Locating Copybooks"。

### COBCPY 与 COPYPATH

**Micro Focus 和 GnuCOBOL 在副本路径之后查找 COBCPY 的文件夹；Cobaltite 只取明确给出的 COBCPY（`--cobcpy`，或 `cobaltite.toml` 的 `[copybooks]` 中的 `cobcpy`），从不读取自己的环境变量。** 对 UNIX 上的 Micro Focus，`cobopt` 或 `COBOPT` 中的 `set COBCPY=…` 行优先于它们，文件夹不同时给出警告（Server Express 4.0 SP2 的 cycobc 10.2.2.1.2；[options.md](options.md)）。其他方言不查找它，因为它们的编译器不读取 COBCPY。

- `--cobcpy <folders>` 接受 COBCPY 那样的值，按运行 Cobaltite 的计算机上 `PATH` 的分隔方式（UNIX 上是 `:`，Windows 上是 `;`），可以多次给出；文件夹保持顺序。相对文件夹和空文件夹都相对于编译器的当前文件夹。
- `[copybooks]` 中的 `cobcpy = ["copy", ""]`：相对于项目文件夹；`""` 就是该文件夹，即那里编译器的当前文件夹。不存在的文件夹照样查找，与编译器相同。
- COBCPY 中的空文件夹就是当前文件夹："COBCPY=/home/group/sharedcopy::mydir/mycpy" 第二个查找当前文件夹（Server Express 4.0 SP2 的 cyaenv）。

**Micro Focus：文件夹的顺序取决于版本。** 每个版本的 "コピーブックの検索順序"（HHBUCHCOMP0D）都列出这些文件夹：

| 版本 | 顺序 |
| --- | --- |
| 4.0 至 11.0（以及最新的 `MF`） | 库或主源程序的文件夹、副本路径、按 "指定順" 的 COBCPY 文件夹（Visual COBOL 与 Enterprise Developer 4.0 至 11.0 的 HHBUCHCOMP0D） |
| 2.1 至 3.0 | 先查副本路径，再查库或主源程序的文件夹，然后是 COBCPY（Enterprise Developer 2.1、2.2、2.2 Update 1 和 2、2.3、2.3 Update 1 和 2、3.0，以及 Visual COBOL 2.3 Update 2 和 3.0 的 HHBUCHCOMP0D） |
| 2.1 之前 | 库的文件夹或主源程序的文件夹，然后是 COBCPY（Server Express 4.0 SP2 编译器一章的 6.6.1 "检索顺序"）。那里没有任何一页说明副本路径与 COBCPY 谁先：两种顺序找到不同文件的副本会被拒绝，并列出两者 |

- 副本路径是 `-I` 和项目的 `paths`，相当于 IDE 项目的副本路径。
- `COPY X OF LIB` 的库不是 COBCPY 各文件夹下的子文件夹：COBCPY 为 `/dir2` 时，`COPY f1 IN dir1` 先找 `dir1/f1`，再找 `/dir2/f1`（同一章的表 6-1）。
- 其后的 `DIALECT"MF"` 不改变 `COPYSEARCH`，由 `DIALECT"RM"` 设定的也一样，因为它的列表中没有这条指令（HRCDRHCDIRB7、HRCDRHCDIR0X；[依据](../../evidence/micro-focus.md#mf-dialect-mf-leaves)）。
- 使用 `COPYSEARCH"RM"` 时不查 COBCPY：它只查当前文件夹，而 `"RM-EXPANDED"` "与 RM 相同"，但加上 COBCPY（GUID-FBE3DF53）。使用 `"RM-EXPANDED"` 时先查当前文件夹；副本路径与 COBCPY 谁先，该页没有说明，所以两种顺序找到不同文件的副本会被拒绝。
- OpenESQL 的 `EXEC SQL INCLUDE` 与 `COPY` 的查找方式相同，也查 COBCPY（HRDBRHESQL0J）。Pro\*COBOL 的不查 COBCPY。

**Micro Focus：名字中带文件夹的副本（`COPY "sub/book.cpy"`）从 Object COBOL 4.1 起只在该文件夹中查找**，不查副本路径，也不查 COBCPY。在此之前（`MF:COBOL-3.2` 和级别 1 至 9），先查该文件夹，再查这些地方。

- 2.1 至 11.0，以及不带版本的 `MF`：每个版本的 "コピーブックの検索順序"（HHBUCHCOMP0D）都这样说。
- Object COBOL 4.1 和 Server Express 1.0 至 5.0：编译器 "only looks for the file in the directory specified in the COPY filename"，COBCPY 无效（Compiler 一章 cycomp 的 "Search Sequence" 和 "COBCPY Environment Variable"）。这里的 Net Express 页面没有说明这一点，按前后一致的相邻版本处理。
- COBOL for UNIX（HP MPE/iX 5.0），用于更早的版本：文件不在 "a path-name incorporated in the file-name" 中时，也查 COBCPY 的文件夹（system-reference-1-45）。副本路径与不带文件夹的名字一样有效：副本路径与 COBCPY 中的文件不同时，拒绝这个 `COPY`。
- 带扩展名时就是那个文件；不带时尝试 `COPYEXT` 的扩展名。文件夹中的句点（`"../copy/book"`）不是扩展名。
- 该文件夹相对于编译器的当前文件夹，或相对于主源程序的文件夹；`COPY` 没有库时，后者代替库（同一章的 6.6）。两处的文件不同时，拒绝这个 `COPY`，并列出两者。使用 `COPYSEARCH"RM"` 和 `"RM-EXPANDED"` 时只看当前文件夹。有库时，该文件夹在库之下。
- 从 Object COBOL 4.1 起，只有副本路径或 COBCPY 中才有时，不取用，消息会指出该文件。
- 在 Windows 上，`/` 和 `\` 都分隔文件夹；在 UNIX 上只有 `/`。
- 测试 `micro_focus_copybook_names_with_folders_hhbuchcomp0d` 和 `micro_focus_names_with_folders_and_cobcpy_hhbuchcomp0d`；[检索记录](../../evidence/micro-focus.md#mf-copy-names-with-folders)。

**从 2.3 Update 2 起，COPYPATH 列出的文件夹取代 COBCPY**（各版本的 HRCDRHCDIRCQ）："この指令を使用すると、コンパイラは COBCPY 環境変数の検索を行いません"。

- 在各版本和各平台上，文件夹都用分号分隔（HRCDRHCDIRCQ；9.0 的 mqm1743705986778_1）。含空格的文件夹放在引号中，`COPYPATH"cpy;'/u/my copy'"`。相对文件夹相对于编译器的当前文件夹。
- 在 UNIX 上（按规则的 `platform`），从 10.0 起以及不带版本时，冒号也分隔文件夹（10.0 的 avm1743378378012_1，11.0 和 12.0 的 mtq1742953117195_1）。
  - 在其他情形，以及规则没有说明平台时，列表中的冒号被拒绝。请写 `;`，名称中含有冒号的文件夹请放在引号中。
  - 驱动器保持完整：`C:\copy` 和 `C:/copy` 在各平台上如此，`C:copy` 只在 Windows 上如此。在 UNIX 上，`:/` 之前只有一个字母的文件夹请写成 `./c:/u`。
- 只能在源程序之外给出（`--directives`、`[source]` 的 `directives`、`cobol.dir`、`directives.mf`）：其页写着 "$SET: なし"，所以 `$SET COPYPATH` 会被拒绝。
- 到 2.3 Update 1 为止，其页说它用于 Visual Studio 中的 .NET 程序，对 UNIX 和 Windows 非托管代码 "無効"：那里它不改变任何东西，COBCPY 照样有效，列表中的环境变量和空文件夹都不会被拒绝。
- `COPYPATH($COBCPY)` 是各版本所写的默认值，视为 COBCPY 的文件夹，与没有 COPYPATH 相同。
- 从 2.3 Update 2 起拒绝并注明其页：含其他环境变量的文件夹，因为 "環境変数はこの指令のパラメーターとして指定できません"；列表中的空文件夹，该页没有解释；以及没有列表的 `COPYPATH`，其语法不允许。
- NOCOPYPATH：该页没有说明编译器此时是重新查找 COBCPY 还是不查任何文件夹。两种理解找到不同文件的副本会被拒绝。

**从 11.0 起（以及不带版本时），COPYDIR 给出的文件夹先于 COPYPATH 的文件夹查找**（nge1742953117033）：每条 `COPYDIR"folder"` 按给出的顺序向列表添加一个文件夹，NOCOPYDIR 清空列表。

- 列表之后仍查找 COPYPATH 的文件夹；没有 COPYPATH 时查找 COBCPY 的（"in addition to those specified by the COPYPATH directive, with the list of COPYDIR directories being searched first"；mtq1742953117195）。
- `$SET COPYDIR"folder"` 可以写在源程序的任何位置，对其后的 `COPY` 语句有效（"$SET: Any"）。也可以像其他指令一样在源程序之外给出。
- 相对文件夹相对于编译器的当前文件夹，与 COPYPATH 相同。含空格的文件夹写在指令的引号中，`COPYDIR"/u/my copy"`。不存在的文件夹会被跳过。
- 带文件夹的名字不在其中查找，与其他列表的文件夹相同（HHBUCHCOMP0D）。
- OpenESQL 的 `EXEC SQL INCLUDE` 与 `COPY` 一样查找它们（HRDBRHESQL0J）；Pro\*COBOL 的不查找。

没有任何一页说明 COPYDIR 与其他文件夹的先后（[检索记录](../../../evidence/micro-focus.md#mf-copydir)）。答案会影响结果的 `COPY` 会被拒绝，消息列出两个文件：

| 未说明的地方 | 接受 | 拒绝 |
| --- | --- | --- |
| 列表先于程序所在的文件夹和副本路径，还是只先于 COPYPATH 和 COBCPY | 只有其中一处有该副本，或两处是同一个文件 | 两处的文件不同 |
| `COPY X OF LIB` 的库是否是 COPYDIR 各文件夹下的子文件夹 | COPYDIR 的文件夹中既没有 `X` 也没有 `LIB/X`，或两种情况下是同一个文件 | 其中有，而两种情况下不是同一个文件 |
| 只查当前文件夹的 `COPYSEARCH"RM"` 是否查找它们 | COPYDIR 的文件夹中没有该副本，或是同一个文件 | 其中有该副本，而当前文件夹中没有或是另一个文件 |

在指令处拒绝的有：文件夹中含 `$`，因为其页没有说明那里能否写环境变量；多个文件夹（`COPYDIR"a;b"`），因为它 "Specifies a single directory"；没有文件夹（`COPYDIR""`）；以及 11.0 之前的 COPYDIR 和 NOCOPYDIR，那些版本没有它们。

**GnuCOBOL：当前文件夹，按顺序的 `-I`，再按顺序的 COBCPY**，一个文件夹的所有扩展名都试完再到下一个。有库时，库也是 COBCPY 各文件夹下的子文件夹。

- cobc 3.2.0，Windows（COBCPY 用 `;` 分隔）和 Linux（用 `:`）：`COBCPY=cpy cobc -E -I inc main/T.cbl` 取了 `inc/X.cpy` 而不是 `cpy/X.cpy`；`COBCPY=cpy2;cpy` 取了 `cpy2/X.cpy`；`COBCPY=cpy` 时 `COPY X OF L` 取了 `cpy/L/X.cpy`。

**扩展名。** 对于没有扩展名的名字，各方言按以下顺序尝试：

- GnuCOBOL：先取名字本身，再取项目的 `[copybooks] extensions` 设定的扩展名（即 `-ext` 的扩展名），然后是 `.CPY`、`.CBL`、`.COB`、`.cpy`、`.cbl`、`.cob`；在一个文件夹中全部试过之后才查下一个文件夹，不取其他扩展名。
- IBM：单词依次取 `.cpy`、`.CPY`、`.cbl`、`.CBL`、`.cob`、`.COB`，最后是名字本身；在一个文件夹中全部试过之后才查下一个文件夹，不取其他扩展名。字面量就是文件名，不试扩展名（见下文 "IBM：副本的名字"）。
- Micro Focus：`COPYEXT` 中的扩展名（HRCDRHCDIR27）；默认在 Windows 上是 `cbl,CPY`，在 UNIX 上是 `,cbl,cpy`。
- 其他方言：先取写出的名字，再取任何副本扩展名。

项目没有设定 `extensions` 时，副本的扩展名是 `cpy` 和 `copy`，但它们不算 `-ext`：GnuCOBOL 不取 `X.copy`。

GnuCOBOL 的顺序与指南不同之处，按 cobc 3.2 的实际行为：

- cobc 3.2.0，Linux 和 Windows：在 `T.cbl` 所在的文件夹中运行 `cobc -E [-ext inc] -I ../lib T.cbl`，副本放在该文件夹和 `../lib` 中。
- 指南给出相同的扩展名和相同的顺序，但把名字本身放在最后：OpenCOBOL 1.1 Programmers Guide 的 7.1.8 "Locating Copybooks at Compilation Time"；GnuCOBOL Programmer's Guide 3.1 的 10.1.4 "Locating Copybooks"。
- 对 `-ext` 只说 "Add default file extension"（GnuCOBOL 3.2 手册的 2.1.8）。
- 在 Linux 上，cobc 3.2.0 也与指南一样先试 `.CPY` 再试 `.cpy`。

**名字的大小写。** GnuCOBOL、Micro Focus 和 IBM 比较副本名与文件名时，按规则的平台（`platform`，见 [semantic-rules.md](../../execution/semantic-rules.md)），而不是按运行 Cobaltite 的计算机。

- `platform = "unix"`：整个名字区分大小写，扩展名和 `COPY x OF lib` 的库名也是。使用 GnuCOBOL 时，`COPY x` 找不到 `X.cpy`；使用 Micro Focus 时，除非 `COPYEXT` 列出，`COPY X` 找不到 `X.CPY`。
- Micro Focus 和 IBM 在比较之前把单词转换成大写，字面量不转换（见下文的 "FOLD-COPY-NAME" 和 "IBM"）。
- `platform = "windows"`：不区分大小写，与那里的文件系统相同，库名也是。
- 没有平台：两种比较方式必须找到同一个文件，否则这个 `COPY` 是错误，消息列出两者。所以文件夹是 `SUB` 时，`COPY x OF "sub"` 是错误，在 Windows 上也一样：请设定平台。
- 副本名中的文件夹（`COPY "sub/x"`），以及 IBM 的环境变量给出的路径，与库名的比较方式相同。
- 其他方言比较名字时不区分大小写。

IBM 在 z/OS UNIX shell 中自己也这样说："Because UNIX is case sensitive, if your file-name is lowercase or mixed case, you must specify it as a literal"（Enterprise COBOL 6.4 Programming Guide 第 440 页）。

GnuCOBOL 的依据：

- cobc 3.2.0，Linux，在含有 `X.cpy`、`y.cpy`、`Z.CPY` 和 `z.cpy` 的文件夹中运行 `cobc -E T.cbl`：`COPY x` 和 `COPY Y` 找不到，`COPY z` 取了 `z.cpy`。

Micro Focus 的依据：

- COPYEXT 说，对于从大型机迁移来的程序，要设定"大写的和小写的扩展名"，"仅限 UNIX"（Visual COBOL 11.0 的 HRCDRHCDIR27），所以在 UNIX 上名字区分大小写。
- 它在 UNIX 上的默认值是 `,cbl,cpy`，即小写的扩展名（HRCDRHCDIR27；Server Express 4.0 SP2 的 cyadir）。
- 库名：FOLD-COPY-NAME 也转换库名（Visual COBOL 11.0 的 HRCDRHCDIR3G）。没有它时，在区分大小写的文件系统上，字面量必须与文件夹一致。

**FOLD-COPY-NAME。** 使用 Micro Focus 时，`FOLD-COPY-NAME"UPPER"` 或 `"LOWER"` 在查找之前把副本名和库名转换成该大小写，无论写成单词还是字面量；默认是 `NOFOLD-COPY-NAME`（Visual COBOL 11.0 的 HRCDRHCDIR3G；Server Express 4.0 SP2 的 cyadir）。

**使用 `NOFOLD-COPY-NAME` 时，不带引号的名字转换成大写，字面量按原样使用。** 所以在 UNIX 上，`COPY book` 查找 `BOOK`，`COPY x OF lib` 在文件夹 `LIB` 中查找 `X`；文件名是小写时，请写 `COPY "book"`，或设定 `FOLDCOPYNAME"LOWER"`。找不到副本时，消息会说明这一点。

- "If NOFOLDCOPYNAME is set, text-names and unquoted external-file-name-literals are converted to upper case"：Visual COBOL 11.0 和 12.0 英文版的 COPY 语句。
- 之前的版本（COBOL for UNIX（HP MPE/iX 5.0）至 Visual COBOL 7.0）以及 2.1 至 11.0 的日文版写的是"总是"转换（HRLHLHCOMP02）。
- 从 Visual COBOL 9.0 起，FOLD-COPY-NAME 的页面也这样说：使用 NOFOLDCOPYNAME 时，"text-names and unquoted literal copy names are converted to upper case, and quoted literal copy names are left unchanged"（9.0 blf1743706002736、10.0 zbf1743378393214、11.0 和 12.0 kig1742953131879）。
- 所有版本都说，不带引号的库名"总是"转换成大写。
- 测试 `micro_focus_words_of_copy_in_upper_case_hrlhlhcomp02`；[检索记录](../../evidence/micro-focus.md#mf-copy-words-upper-case)。

- 不带连字符的 `FOLDCOPYNAME` 也可以。
- 它必须带值：单独的 `FOLDCOPYNAME` 或带其他值时会被拒绝，`FOLDCALLNAME` 也一样（HRCDRHCDIR3G 和 HRCDRHCDIR3F 的语法）。测试 `foldcopyname_from_every_place_hrcdrhcdir3g` 和 `each_directive_of_the_list`。
- 大型机方言的 `DIALECT` 设定 `FOLDCOPYNAME"UPPER"`；`DIALECT"MF"` 设定 `NOFOLDCOPYNAME`（HRCDRHCDIRB0 起；HRCDRHCDIRB7）。
- `DIALECT"ACU"`（GUID-04C1CFF2）和 `DIALECT"RM"`（GUID-FFB75D4D）的列表中两者都没有，所以之前设定的 `FOLDCOPYNAME` 保持不变。测试 `micro_focus_fold_copy_name`。

**IBM：副本的名字。** IBM 与在 z/OS UNIX shell 中一样查找副本：单词转换为大写，字面量按原样。

- "User-defined words are folded to uppercase. Literals are not folded."
- 字面量 "is used directly: as a file-name, a relative path name, or an absolute path name"，所以 `COPY "MyInc"` 只找文件 `MyInc`。
- 单词若 "an environment variable of that name is defined"，就用该变量的值作为文件名，不试扩展名；有库时两者拼在一起，即 `MYLIB/值`。
- 否则单词 "searched for under the following names, in this order"：`.cpy`、`.CPY`、`.cbl`、`.CBL`、`.cob`、`.COB`，最后是名字本身。项目的副本扩展名不起作用：`COPY X` 不取 `X.copy` 或 `X.inc`。
- 出处：Enterprise COBOL 6.4 Programming Guide 第 440 页 "Compiling in the z/OS UNIX shell" 下的 COPY 语句，以及第 283 页的 "text-name"；其 Language Reference 的 "Copy member search order"，它在 "a z/OS UNIX directory" 中试这些名字，所以一个文件夹试完再查下一个。

**库。** 使用 IBM 时，`COPY X OF LIB`（或 `IN LIB`）的库与在 z/OS UNIX shell 中一样指明文件夹，只查找这些文件夹。没有指明任何文件夹时，这个 `COPY` 就是错误。

- 单词是一个环境变量，变量名为大写。其值是库的文件夹，也可以是多个，分隔方式与 `PATH` 相同（`:`；Windows 上为 `;`）。
- 字面量 `COPY X OF "lib"` 就是该文件夹本身，相对于当前文件夹。
- 不查副本路径：副本路径只用于 "COPY statements in which you have not coded an explicit library-name"。
- 变量没有设定是错误："If the environment variable is not set, an error occurs"。
- 出处：Enterprise COBOL 6.4 Programming Guide 第 440 页 "Compiling in the z/OS UNIX shell" 下的 COPY 语句，以及第 283 页的 "library-name"。

其他方言中，库是每个被查找的文件夹下与库同名的文件夹。
