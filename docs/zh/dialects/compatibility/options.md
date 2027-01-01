# 源程序中的选项

[English](../../../dialects/compatibility/options.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility/options.md)

本文是英文版 [`docs/dialects/compatibility/options.md`](../../../dialects/compatibility/options.md) 的翻译，以英文版为准。

属于 [版本与支持情况](README.md)。相关：[文档目录](../../README.md#文档目录)

源程序中的编译器选项对其所针对的程序有效，在 `check`、`layout` 和 `java` 中也是如此：IBM 的 `CBL` 和 `PROCESS`，Micro Focus 的 `$SET`，以及对 GnuCOBOL 而言 cobc 3.2 对这些和 `>>SET` 的处理。它们在 `--dialect`、`--rules` 和项目选项之后生效，因此以源程序所写的为准。`CBL` 或 `PROCESS` 卡片只在 IBM 放置它的地方被采用："before the IDENTIFICATION DIVISION header of an outermost program"，"before any comment lines or other compiler-directing statements"，一张接一张（Enterprise COBOL 6.4 Language Reference 第 113 章 PROCESS(CBL) statement，第 686 页），也就是源程序开头或 `END PROGRAM` 之后，其间最多只有空行。在其他地方这些词是名字，例如程序中的 `PROCESS SECTION.`，Micro Focus 的程序也是如此，它没有这种卡片（测试 `where_cards_are`）。

CICS 翻译器的选项见 [cics.md](../../execution/cics.md#翻译器选项)：IBM 的 `CBL XOPTS(...)` 和 `CBL CICS('...')`，以及 Enterprise Developer 的 `CICSECM(...)`，后者只从源程序之外采用（HRCDRHCDIR9K）。

- `LINKAGE` 和 `NOLINKAGE`，以及 `LINKAGE=YES` 和 `LINKAGE=NO`（HRCORHCPRE04），会照做。
- `DLI` 和 `EXECDLI`（GUID-32A6B455）被接受。
- `OPT` 和 `NOOPT` 被接受，没有效果（CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1，1991，第 15 页）。
- 用 `NOLINKAGE` 时，有参数的程序在被 CICS 进入时会被拒绝（报错）；`CALL` 原样传递实参。程序通过自己的记录读取 EIB 的哪些部分，按其在 EIB 中的位置判定（CICS TS 5.3 Application Programming Reference SC34-7402-00，第 38-39 页）。
- `NOLENGTH` 照做：省略了 `LENGTH` 且带有数据区的命令被拒绝（报错）（CICS TS 5.3 Application Programming Guide SC34-7401-00，第 91 页；Application Programming Reference SC34-7402-00，第 10 页）。
- `FUNCTION=NOOP` 使 Enterprise Developer 不支持的命令什么也不做，`FUNCTION=ABEND` 使其以 `FUNC` 异常终止（HRCORHCPRE02、HCOMCMDEVES009）。`OPTION` 被接受，没有效果（HRCORHCPRE05）：没有页面列出它所涉及的受支持命令的选项。对 Micro Focus，Enterprise Developer 页面没有列出的 API 参考选项（`DEQ` 的 `UOW`、`BYTEOFFSET`、`EXECUTABLE`、`READNEXT`、`READPREV`、`REWRITE` 的 `NOSUSPEND`）被拒绝（报错），因为没有页面说明它们是无效（COBEC1210E）还是不受支持（COBEC1213E）。
- `SYSEIB`、`EXCI` 和 `CPSM` 被拒绝（报错），各自注明页码（`EXCI=YES` 为 HRCORHCPRE07）。
- 测试：`crates/cobaltite-rules/tests/cics_translator.rs`、`crates/cobaltite-interp/tests/cics_options.rs`、`crates/cobaltite-semantics/tests/calls.rs`。

对 Micro Focus 而言，指令也可以来自源程序之外，顺序按其手册（Visual COBOL 8.0 的 GUID-BC811861）。这些只用于 Micro Focus 方言，用于其他方言时会被拒绝。在项目中，当前文件夹即项目的文件夹。如何设定格式见下文。

1. `cobol.dir`（在当前文件夹中，否则按版本在 `COBDIR` 的 `etc` 或 `COBDIR` 本身中；`NOCOBOLDIR` 时不读）。
2. 从 9.0 起，当前文件夹及其上级文件夹中的 `directives.mf`，用于与其模式匹配的源程序。
3. 仅在 UNIX 上（按规则的 `platform`）：`$COBDIR/etc/cobopt` 和 `COBOPT` 中的 `-C` 选项，在这些文件与下面各项之间生效。没有 `platform` 时，两者中任何一个存在都是错误。
4. `--directives` 给出的，例如 `--directives "IBMCOMP USE(proj)"`（[各个 shell 中的引号](../../using/input/README.md#quotation-marks-on-the-command-line)），或 `cobaltite.toml` 中 `[source]` 的 `directives`，例如 `directives = ["IBMCOMP", 'USE"proj"']`。
5. `$SET`。

这些文件的位置，以及被拒绝的情形（[查找记录](../../evidence/README.md#mf-cobdir-place)、[如何设置](../../using/directives.md#cobol-dir-and-cobopt-by-version)）：

- `cobol.dir` 在 `COBDIR` 本身中：3.2（COBOL for UNIX 的 system-reference-1-39）、Server Express 4.0 SP2 至 5.1（cycobc），以及 2.1 至 2.2 Update 1 和 2.3（HHBUCHCOMP09）。在其 `etc` 中：2.2 Update 2、2.3 Update 1 及以后（HHBUCHCOMP09）。
- `cobopt` 在 `COBDIR` 本身中：3.2。在其 `etc` 中：从 Server Express 4.0 SP2 起（cycobc 10.2.2.1.1；GUID-BC811861）。
- 没有页面说明位置时，两处的文件都被拒绝；没有设定版本时，拒绝 `COBDIR` 本身中的；对 2.3，拒绝 `etc` 中的 `cobol.dir`，因为 2.2 Update 2 和 2.3 Update 1 在那里查找。
- `COBOPT` 是选项，或含有选项的文件的路径（Server Express 4.0 SP2 的 cyaenv 和 cycobc 10.2.2.1.2）。路径所指的文件不存在则是错误。
- `directives.mf`（9.0 的 GUID-F4E050FE；10.0 的 ocv1760453527613；11.0 的 abv1742951388503；12.0 的 yqb1776857029111）在 `cobol.dir` 之后、`cobopt` 之前（9.0 的 yrq1743705125260、10.0 的 kdj1743377586382、11.0 和 12.0 的 iqb1742952353169）。其中、`cobopt` 中或命令行上的 `NOCOBOLDIR` 使 `cobol.dir` 不被读取；以最后一个为准。
  - 文件夹：从当前文件夹向上，直到标有 `@root` 的文件夹，后者的指令在先（12.0 的 syf1742953090009、9.0 的 GUID-10EA0775）。
  - 模式、注释和变量：12.0 的 chw1776857187575、10.0 的 cdq1761133693009、9.0 的 tqm1743705955857；模式与 `.editorconfig` 相同（Visual Studio Code 扩展的 GUID-73AE92B6）。指令之后的注释：从 10.0 起。
  - 与 `MFCROW_CONFIG` 一起使用的 `directives.CONFIG.mf`：从 11.0 起（pby1745568686328）。
  - `MFCROW_DISABLE` 为 `Y`（9.0 的 GUID-18794181、12.0 的 omy1763463770907）或 `true`（yqb1776857029111）时关掉它。
  - 各页面没有说明之处，在对源程序起作用时被拒绝（[列表](../../using/directives.md#directives-mf)）。
- `cobopt` 和 `COBOPT` 中的 `set NAME=value` 为编译器设置变量（Server Express 4.0 SP2 的 cycobc 10.2.2.1.1 和 10.2.2.1.2；COBOL for UNIX 的 system-reference-1-39 和 system-reference-2-78）。它对 COBCPY、`MFCROW_DISABLE`、`MFCROW_CONFIG`，以及 `USE`、`DIRECTIVES` 和 `directives.mf` 所用的变量起作用。对 `COBDIR` 和 `COBOPT` 则拒绝，除非环境中的值相同。
  - 每行一个变量。含有 `$`、引号或空格的值，以及一行中的第二个变量，在被读取时拒绝，因为页面只说明由 shell 代入值（cycobc 10.2.2.1.2）。对 COBCPY，只看最后一行，并且只在它之前的文件夹中都没有该副本时拒绝；副本路径与 COBCPY 的先后不明时（[sources.md](sources.md#cobcpy-与-copypath)），副本路径中的副本也被拒绝。
  - 它给出的 COBCPY 文件夹与 `--cobcpy` 或项目的 `cobcpy` 不同时，警告说明以哪些为准。
- 测试（`directives.rs`）：`place_of_cobol_dir_by_version_hhbuchcomp09`、`place_of_cobopt_by_version_guid_bc811861`、`cobopt_names_a_file_cyaenv`、`order_of_directives_mf_yrq1743705125260_kdj1743377586382_iqb1742952353169` 和其他 `…_of_directives_mf_…`、`configurations_pby1745568686328`、`configuration_by_cobopt_cycobc_pby1745568686328`、`mfcrow_disable_guid_18794181_omy1763463770907_yqb1776857029111`、`set_lines_of_cobopt_cycobc_system_reference_1_39_system_reference_2_78`、`cobcpy_of_cobopt_instead_of_the_one_given_cycobc_system_reference_1_39`；`copybooks_by_directives_mf_and_cobopt_chw1776857187575_avm1743378378012_1_mtq1742953117195_1_system_reference_1_39`（`copybooks.rs`）；`files_of_directives_by_version_hhbuchcomp09_cycobc` 和 `directives_mf_of_the_guide_guid_f4e050fe_chw1776857187575_pby1745568686328`（`guide_directives.rs`）。

`COBDIR` 含有多个路径时，如果其中之一有这些文件中会起作用的一个，就被拒绝（[查找记录](../../evidence/README.md#mf-cobdir-list)）：

- 路径用 `;`（Object COBOL 4.1 的 prwrit 1.12）或 `:`（Server Express 2.0 的 prcall 2.2.1.2）分隔。空路径是当前文件夹。
- 没有指令的文件不起作用：空文件、只有注释的文件，或只有 `cobextn:` 和设置此处不读取的变量的 `set` 的 `cobopt`（Server Express 4.0 SP2 的 cycobc 10.2.2.1.1）。
- `cobol.dir`：有 `NOCOBOLDIR`，或当前文件夹中有一个（它优先，HHBUCHCOMP09）时，不拒绝。
- `cobopt`：仅在 UNIX 上拒绝（GUID-BC811861）。
- `DIRECTIVES` 或 `USE` 的文件：在当前文件夹中，或以完整路径给出时，不拒绝（HHBUCHCOMP0A、HRCDRHCDIR2R）。
- `cobsql.dir` 按其页面沿各路径查找（vpw1742952351254）。
- 测试：`cobdir_with_several_paths_hhbuchcomp09_guid_bc811861_hhbuchcomp0a`（`directives.rs`）、`cobdir_with_several_folders_hhbuchcomp09_guid_bc811861`（`guide_directives.rs`）、`cobsql_dir`（`cobsql.rs`）。

**Micro Focus 源程序的格式。** `SOURCEFORMAT` 和 `DIALECT` 决定源程序的读取格式，在源程序之外和 `$SET` 中都有效。

- 顺序：先是 `--format` 或 `cobaltite.toml` 的 `format`，然后按上面的顺序是各指令，最后是 `$SET`。
- `SOURCEFORMAT` 可以在任何地方给出（HRCDRHCDIR63）。
- `DIALECT` 除 ACU、RM、SAA1 和 SAA2 外都设为 FIXED（HRCDRHCDIR2P；RM 见 GUID-FFB75D4D；HRCDRHCDIR63 提到 ENTCOBOL）。在级别 11，只有 ANS85、BS2000、BS2000-OFFLOAD 和 ISO2000 这样做（Server Express 2.2 SP1 的 cyadir）。在同一行中，它与 `SOURCEFORMAT` 按先后顺序起作用。
- `$SET DIALECT` 只能出现在第一行 COBOL 代码之前，之后的会被拒绝，即使它不改变任何设置：
  - 它的页面上写着“$SET：初期”（HRCDRHCDIR2P）；
  - “Initial”的意思是只能用在第一行 COBOL 代码之前的 `$SET` 语句中（Object COBOL 4.1 和 Server Express 2.0 的 cyadir）。
- 在命令行上，`--format` 不能指定与这些指令不同的格式。
- TERMINAL 在这里不能读取。它会被拒绝（`$SET` 中也是），而不是按别的格式读取源程序。

测试：`source_format_from_outside_the_source`、`source_formats_which_are_not_read`、`micro_focus_dialects`。

指令文件和 `cob` 的选项：

- `DIRECTIVES`、`DIR` 和 `USE` 在其所在之处读入一个指令文件：一行可有一个或多个指令，行首的 `&` 表示注释；文件先在当前文件夹中找，否则在 `COBDIR` 中找，名字没有扩展名时先试 `.dir`（HHBUCHCOMP09、0A）。
- IDE 项目的 `DIALECT` 不会被读取。
- `cob` 的选项中只读取这些文件里的 `-C`，其文本与 `$SET` 之后的相同（Visual COBOL 11.0 的 HRCDRHCDIR13）：可以用单引号、双引号或不加引号（Visual COBOL 11.0 的 HRCDRHCDIR13、4C、50 和 BT，8.0 的 GUID-5A026D58，Server Express 2.0 的 cyadir 和 prprep）。
- 像 `-CNOMF` 这样与文本连写的 `-C` 不在任何手册中，不读取；那里的其他选项设置什么没有说明（Visual COBOL 和 Enterprise Developer 3.0 的 BKCYCYAENV、Net Express 3.0 的 fhname 中也没有）。
- 这些文件按源程序的编码（`--encoding`，例如 Shift_JIS 或 EUC-JP）读取；不属于该编码字符的字节是错误。单引号中的文件名（`USE'name'`）被拒绝，因为查过的页面只接受双引号或括号（HRCDRHCDIR0X）。用单引号括起的其他参数（如 `OOCTRL'-W'`）同样被拒绝，`cob` 的 `-C` 文本内部也一样；`cob` 的 `-C name=value` 按 `name(value)` 读取（cycomp 6.5.1；[evidence.md](../../evidence/micro-focus.md#mf-directive-quotes)）。所选级别的手册中没有的 `cobol.dir` 指令，在 Enterprise Developer 2.1 到 2.3 和 Server Express 4.0 SP2 被跳过并给出提示 `PRT002`，因为这些编译器跳过它继续编译；在其他级别被拒绝（HHBUCHCOMP09；[evidence.md](../../evidence/micro-focus.md#mf-directive-files)）。

Micro Focus 指令的写法（Visual COBOL 11.0 的 HRCDRHCDIR0X 和 HHBUCHCOMP08）：

- 参数放在引号或括号中，两者相同，放在括号中时不能有空格。
- 指令名前可以加 `/`，例如 `/NOTRUNC`，其他方言不认这种写法。
- 固定格式和可变格式中 `$SET` 的 `$` 在第 7 列，自由格式中在第 1 列（其他位置被拒绝，见 [input.md](../../using/input/README.md#micro-focus-的指令)）；`$SET` 行不能以句点结尾。
- `CONSTANT name` 接受括号中的 0 或正整数，或引号中的字符。
- `DEFINE name` 接受括号中带可选符号的整数、`TRUE` 或 `FALSE`，或引号中的字符（GUID-57C303C9），并把值交给 `>>DEFINE name AS PARAMETER`，值可以来自 `$SET`，也可以来自源程序之外的指令；这时 `TRUE` 和 `FALSE` 即 `B'1'` 和 `B'0'`。
- `CONSTANT(name(3))` 和 `CONSTANT(name "x")` 把名字和值一起放在括号中，与不加外层括号相同（HRCDRHCDIR24）。`DEFINE` 没有页面有这种写法，因此被拒绝；没有名字，或值既不在括号中也不在引号中，也会被拒绝。
- 页面列出但这里没有规则实现的值，会连同理由一起拒绝：`SEQUENTIAL"ADVANCING"` 和 `"ANSI"`（HRCDRHCDIR5X 对这类文件只给了名字）。

Visual COBOL 11.0 中有语法图的 369 个指令（连同同义词共 376 个名字，430 页中的 371 页，HRCDRHCDIR01）逐个按名字、`NO` 形式和参数值与这里的选项对照过。其中 62 个用于 .NET 和 JVM 代码（`IL…`、`JVM…`、`JAVA-…`、`DOTNET`、`MANAGED-FNC-PARAM-BY`），Cobaltite 不生成这类代码。这里没有规则的指令作为未知指令被拒绝。

**逐个实测的全部指令。** Visual COBOL 11.0 日文手册中有页面的 277 个指令里，185 个接受，34 个部分拒绝，58 个整个拒绝。`NCHAR` 和 `JAPANESE` 只在级别 1 被拒绝，`DBSPACE"MIXED"` 从 2.3 Update 1 起接受。每个被拒绝的形式都给出原因；只有页面不允许的形式被拒绝时不给原因（见下文）。

测试方法：

- 每个指令都用 `cobaltite check --dialect MF --directives "…"` 在一个小程序上跑过，也放进 `$SET` 跑过，两种方式结果相同。
- 测试的形式有：不带值的形式、`NO` 形式、一个典型值，以及页面参数中列出的每个值，共 800 个形式。
- `crates/cobaltite-rules/tests/mf_directives.rs` 每个指令一行，写明页 ID、结论、被拒绝的形式和被接受的形式。

整个拒绝（除 `NO` 形式外的所有形式）：

- 33 个用于 .NET 和 JVM 代码，Cobaltite 不生成这种代码：`DOTNET`、`ILSTATIC` 和另外 31 个 `IL…` 指令。
- 另外 25 个，原因见本节或 `options.rs` 的测试：

| 指令 | 页 | 指令 | 页 |
|---|---|---|---|
| `ACTUAL-PARAMS` | HRCDRHCDIR11 | `IXNUMKEY` | HRCDRHCDIR3X |
| `AMODE` | HRCDRHCDIR9E | `LNKALIGN` | HRCDRHCDIR48 |
| `BS2000` | HRCDRHCDIR1K | `NLS` | HRCDRHCDIR4L |
| `CALL-RECOVERY` | HRCDRHCDIR1M | `ODOOSVS` | HRCDRHCDIR8Z |
| `CMPR2` | HRCDRHCDIR8K | `OLDREADINTO` | HRCDRHCDIR4R |
| `DATA-CONTEXT` | HRCDRHCDIR2D | `PCOMP` | HRCDRHCDIRC1 |
| `DB2` | HRCDRHCDIR7Z | `PROTECT-LINKAGE` | HRCDRHCDIR5A |
| `DG` | HRCDRHCDIR2O | `SIGN-FIXUP` | HRCDRHCDIR98 |
| `FASTCALL` | HRCDRHCDIR30 | `USE` | HRCDRHCDIR74 |
| `FCDREG` | HRCDRHCDIR34 | `WB2` | HRCDRHCDIR79 |
| `INITCALL` | HRCDRHCDIR3Q | `WB3` | HRCDRHCDIR7A |
| `ISO2002` | HRCDRHCDIR3V | `WB` | HRCDRHCDIR78 |
| `IXNLSKEY` | HRCDRHCDIR3W | | |

部分拒绝（某些值，或默认开启的指令的 `NO` 形式）：

| 指令 | 页 | 拒绝的形式 |
|---|---|---|
| `ALPHASTART` | HRCDRHCDIR15 | 不带值或不是数；大于 255 的数（Cobaltite 的限制） |
| `ANS85` | HRCDRHCDIR18 | `NOANS85`、`ANS85"SYNTAX"` |
| `ASSIGN-PRINTER` | HRCDRHCDIR1E | 不带值（[option-effects.md](option-effects.md)） |
| `CALLFH` | HRCDRHCDIR1N | `"ACUFH"`、`"FHREDIR"`、用户自己的处理程序 |
| `CALLSORT` | HRCDRHCDIR1P | 不带值 |
| `CHECKDIV` | HRCDRHCDIR1U | `"ILZERO"` |
| `DATACOMPRESS` | HRCDRHCDIR2E | `"1"`、`"3"` |
| `DBCS` | HRCDRHCDIR2I | 不带值 |
| `DE-EDIT` | HRCDRHCDIR2K | 不带值，以及 `"1"` 和 `"2"` 以外的值；`"1"` 用于不全是数字的内容时（[option-effects.md](option-effects.md)） |
| `DEFAULTCALLS` | HRCDRHCDIR2M | `"0"` 和 `"1024"` 以外的所有数；2.1 之前的 `"1024"` |
| `FDCLEAR` | HRCDRHCDIR35 | `"2"`、`"3"` |
| `FILETYPE` | HRCDRHCDIR37 | `"1"`、`"3"` 到 `"6"`、`"8"` 到 `"20"`、`"22"` 及以上；2.2 Update 2 之前的 `"21"`，以及 2.2 Update 2 中文件带 `FILE STATUS` 时的 `"21"`（[rm-files.md](../../using/rm-files.md)） |
| `IDXFORMAT` | HRCDRHCDIR3N | 不带值、`"2"`；`"0"`、`"8"` 以及 2.2 Update 2 起的 `"21"` 以外的值在打开索引文件处拒绝（[execution.md](execution.md#micro-focus-的文件处理器配置)） |
| `JAPANESE` | HRCDRHCDIR8V | `"1"` |
| `KEYCOMPRESS` | HRCDRHCDIR40 | `"1"`、`"2"`、`"4"` |
| `LINKALIAS` | HRCDRHCDIR0Z | 不带值、`"PARAMDISJOINT"`、`"NONE"` |
| `LITVAL-SIZE` | HRCDRHCDIR47 | 大于 `"4"` 的值；地址为 8 字节时的任何值 |
| `LOCKTYPE` | HRCDRHCDIR4A | 不带值、`"1"` |
| `NCHAR` | HRCDRHCDIR4J | `"1"` |
| `OOCTRL` | HRCDRHCDIR4U | `-F` |
| `PERFORM-TYPE` | HRCDRHCDIR53 | `"MVS"` |
| `RM` | HRCDRHCDIR5R | `"BEEP"` |
| `SEQUENTIAL` | HRCDRHCDIR5X | `"ANSI"` |
| `SWITCH-TYPE` | HRCDRHCDIR6V | `"3"` |
| `SYMBSTART` | HRCDRHCDIR6W | 不带值或不是数；大于 255 的数（Cobaltite 的限制） |
| `SOURCEFORMAT` | HRCDRHCDIR63 | 不带值、`"TERMINAL"` |
| `XOPEN` | HRCDRHCDIR7E | `"1"`，其页面上没有这个级别 |
| 另外 4 个 | | 只有 `NO` 形式，见下一个列表 |

默认开启的指令的 `NO` 形式，以及不带值的 `COMP`，逐个按页面判定：

- 接受并实现：
  - `NOALTER`（HRCDRHCDIR16）：拒绝 `ALTER`，因为页面只说程序中没有它。
  - `NOBWZSTAR`（1L）：图像中有 `*` 时，`BLANK WHEN ZERO` 是错误 `check.data.bwz-star`，报在该子句上，数据部的每个节都一样，什么都不执行（Server Express 1.0 至 2.2 SP1 的 cyadir 说 "rejected"；Enterprise Developer 2.1 至 11.0 的 HRCDRHCDIR1L 说"使用できない"）。`BWZSTAR` 下，该项为零时显示为空白。级别 12 起默认是 `BWZSTAR`（Server Express 4.0 至 5.1 的 rhcdir1l、HRCDRHCDIR1L），级别 11 及以前默认是 `NOBWZSTAR`（cyadir）。Object COBOL 4.1 及更早的版本中 `BWZSTAR` 需要 `EARLY-RELEASE`，所以在那里被拒绝。
  - `NOIOCONV`（3U）：`READ INTO` 和 `WRITE FROM` 按组项传送。该页没有提到 `RETURN INTO`，它仍按 `MOVE` 的规则传送。
  - 不论哪种形式，如果 `FD` 或 `SD` 有 `RECORD VARYING`，`READ INTO` 和 `RETURN INTO` 都按组项传送（HRLHLHPDFB04；`READ` 依据 X3.23-1985 VII-45）。行顺序文件除外，该子句对它不起作用（HRLHLHPDF40I）。没有该子句且只有一个记录描述时，`INTO` 就是对记录的 `MOVE`，带 `HOSTFD` 时也一样：见[指南](../../using/read-into.md)。
  - `NOQUAL` 和 `NOQUALPROC`（5B、5C）：拒绝限定名或限定的过程名，因为页面只说源程序中没有它们。
  - `NOTERMPAGE`（6Y）：报表的最后一页不填充（见下文 TERMPAGE）。
  - `NOREWRITE-LS`（5Q）：拒绝对行顺序文件的 `OPEN I-O`。只能从源程序外给出，因为页面不允许它出现在 `$SET` 中。
  - `NOCOBOLDIR`（1Y）：不读 `cobol.dir`。同样只能从源程序外给出。
  - `NOCHECKDIV`（1U）、`NOPARAMCOUNTCHECK`（51）和 `NOPRESERVECASE`（C9）：见下文“未定义的情况在发生时拒绝”。
  - `NOKEYCHECK`（3Z）和不带值的 `COMP`（1Z）：见下文“运行时指令，第二批”。
- 接受但不起作用，因为它们要求的正是这里的做法：
  - `NOCANCELLBR`（1Q）：只在 `COPYLBR` 下起作用，而这里不读 `.lbr` 库。
  - `NODETECT-LOCK`（2N）：这里看不到其他程序的记录锁。
- 读取源程序时按页面实现：
  - `CONVSPACE`（26）从级别 9 起才有，并且是默认值（级别 8 及以前拒绝它，源程序保持不变）。在 `NODBSPACE` 下：源程序中的每个双字节空格变成两个单字节空格，字面量中和其他地方都一样；UTF-8 源程序中，在空格个数有影响的地方拒绝。
    - 变成两个，是因为 `NODBSPACE` 下双字节空格“was two ASCII space characters (x"2020")”（2J）。这样行的字节数和列都不变。
    - UTF-8 中拒绝：U+3000 在 UTF-8 中有三个字节，因此占三列，而没有页面说明它变成几个单字节空格（[evidence.md](../../evidence/README.md#convspace-utf8)）。它保持原样；在个数有影响的地方程序不执行：在序号区或标志区中、在字面量中，或在该行其他文本之前（也包括第 73、74 列的文本，它们会移入程序文本）。注释行、`*>` 之后的文本、标识区，或其后只有空白时不拒绝。`NOCONVSPACE` 或 `DBSPACE` 下总是保留原样。
    - 在 `DBSPACE`（`MF"7"` 以上的默认；[级别 8 和 9 的产品](option-effects.md#各产品的-dbspace)）下不起作用，正如其页面所说（“only has an effect when the DBSPACE Compiler directive is off”）。
    - `$SET DBSPACE` 和 `NODBSPACE` 从所在行起生效；`DBCS"2"`、`SAA`、不带值或值大于 1 的 `VSC2`、`COBOL370`、7 以上的 `MF`，以及从级别 12 起的 `ENTCOBOL`、`OS390` 和 `MVS` 会设置 `DBSPACE`（2I、2J、76、8L、9D、91、8Y），但 `MF` 在级别 8 或 9 的产品中不会。
    - 各版本的页面相同：Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR26，Object COBOL 4.1、Server Express 2.0 和 4.0 SP2 的 cyadir（测试 `double_byte_spaces_of_the_source`）。
  - `NOCONVSPACE`（26）：双字节空格保持原样。
- 拒绝，并给出页面上的原因：
  - `NOCANCEL`（CF）：页面说明了它的作用，但也说它保留给 Micro Focus 内部使用，出现在 Micro Focus 提供的源代码中。
  - `NOCSI`、`NOFASTSORT` 和 `NOFCD3`（2A、32、8P）：保留给 COBOL 系统使用。

**报表的最后一页（TERMPAGE，HRCDRHCDIR6Y）。** 按默认的 `TERMPAGE`，`TERMINATE` 现在用空行把最后一页填到 `PAGE LIMIT`。

- 以前最后一页不填充，对默认值来说是错的。
- `NOTERMPAGE` 下不填充。
- `crates/cobaltite-interp/tests/reports.rs`（`last_page_of_micro_focus`）测试了两者。

另有 50 个页面不允许的形式被拒绝，也不给原因，这是正确的。例如：缺少必需值的指令，如 `ARITHMETIC` 或 `DIALECT`；页面上没有的值，如 `MFSYNC"1"` 或 `FDCLEAR"0"`。`ADDRSV`、`ADDSYN`、`MAKESYN`、`OVERRIDE` 和 `REMOVE` 不带单词时，命令报错终止。

默认值和理由：

- 默认值 `CALLFH"EXTFH"` 与不带值的 `CALLFH` 一样被接受。
- 默认值 `NOILSTATIC` 和 `NODOTNET` 被接受；`ILSTATIC` 和 `DOTNET` 与其他 `IL…` 指令一样，以用于 .NET 和 JVM 代码为由拒绝。
- 拒绝并给出原因：`CALLFH` 的其他值，以及 `AMODE"24"`、`"31"` 和 `"64"`。

**按页面拒绝。** 各页面允许的都接受，拒绝的原因写明其页面。

- 接受：
  - `INITIAL"1"`（GUID-757FB533），即默认值：`IS INITIAL` 程序在每次进入时先填 `DEFAULTBYTE`，再赋 `VALUE`，这里就是这样做的。与 `INIT-BY-TYPE` 同用时无论顺序都拒绝，因为页面说两者同用是错误。`INITIAL"2"` 仍然拒绝。
  - `SSRANGE"3"`（HRCDRHCDIR6Q）：程序运行时引用修饰的长度可以为 0，与 IBM 的 `SSRANGE(ZLEN)` 相同；长度为字面量 0 仍是错误。Java 与 IBM 时一样执行它们，见下文的 `SSRANGE(ZLEN)`。
  - `SSRANGE"1"`、`"2"` 和不带值的 `SSRANGE`（HRCDRHCDIR6Q）：`"2"` 和 `"3"` 检查连接节数据项的部分引用是否在该项内结束。使用 `"1"` 和默认的 `NOSSRANGE` 时，它可以到达实参所在的 01 级末尾。不带值时，从 3.0 起是 `"2"`，更早是 `"1"`（[哪些程序受影响](../../using/directives.md#ssrange)）。
  - `COMP"DISPLAY"`（HRCDRHCDIR1Z）：`COMP` 数据项即 `DISPLAY`；`COMP"BINARY"` 恢复为二进制数据项。
  - `LITVAL-SIZE"1"` 到 `"4"`（HRCDRHCDIR47）：不带 `SIZE` 的 `BY VALUE` 数字字面量以该字节数传递。地址为 8 字节时拒绝，因为此时字面量填满 8 字节的系统区（HRLHLHPDF804），两个页面都没有说哪个优先。
  - 级别 12 及以下的 `ANALYZE`、`EANIM`、`EDITOR`、`GANIM`、`LOGICOPT`、`RNIM`、`STRUCT` 和 `XNIM`（Object COBOL 4.1 的 cyadir）：与 `COBOLDIR` 一样从命令行和指令文件接受，因为它们用于工具，条目只禁止 `$SET`。`CICS-CPY`、`CICSOPT` 和 `CICSOPTIMIZE` 仍然拒绝，因为它们改变 CICS 的 BLL 单元的处理方式。
- 拒绝，理由更窄：
  - 当 `COMP` 不是二进制时，`COMP (n)` 或 `COMPUTATIONAL (n)`：与 `COMP"DISPLAY"`、`COMP"PACKED"`、`COMP"UNPACKED"` 或 `MS` 一起使用时，在运行前以 COBCH1804（afs1742953264826，“A non-BINARY usage should not have a length specifier”）拒绝；`COMP"BINARY"` 或设定它的方言（`DIALECT"MF"`、`DIALECT"ACU"`）允许它。这些指令不改变 `BINARY (n)` 和 `COMP-4 (n)`。
  - `CURRENCY-SIGN`（HRCDRHCDIR2B）为 `PICTURE` 符号时，页面不允许：数字，大小写的 `A B C D E G L N P R S V X Z`，以及 `+ - , . * / ; ( ) " =`，依据 `CURRENCY SIGN` 子句的规则（Visual COBOL 11.0 的 UzGKIpm87v9hkZzljl_NVA；某些方言在那里允许的 `C`、`L` 和 `R` 也拒绝）。不是符号的小写字母（`"97"` 到 `"122"`）也拒绝，因为同一页面有一种方言“不允许小写字母”，并把小写符号当作大写。128 及以上的代码拒绝，因为不知道 ANSI 代码页；`"92"`，即反斜杠（Shift-JIS 的日元符号），接受。
  - 没有 `CURRENCY-SIGN` 时，图像的货币符号只有 `$`，即 HRCDRHCDIR2B（Enterprise Developer 2.3）的默认值 `CURRENCY-SIGN"36"`；`\` 和 `¥` 此时使图像出错。有 `CURRENCY-SIGN"92"` 时只有 `\`；在 Shift_JIS 源程序中它就是显示为日元符号的字节 X'5C'，编辑时放入的也是这个字节。
  - COBOL 代码第一行之后的 `DBCHECK` 和 `NODBCHECK`（HRCDRHCDIR2H，“Initial”）。
- 写明页面的理由：`BS2000`（Server Express 4.0 SP2 和 Net Express 5.0 的 lhdsni01 列出用它时行为不同的语法，其余交给 Siemens 的手册）、`SWITCH-TYPE"3"`（6V）、`CHECKDIV"ILZERO"`（Visual COBOL 12.0 的 Z6vC1BSsRIsd7rmAXRBZ4A：只用于 JVM COBOL）、`DEFAULTBYTE"255"`（2L）、`FDCLEAR"2"` 和 `"3"`（35）、`NOCANCEL`（CF），以及 `TRUNCCALLNAME`（99）、`TRUNCCOPY`（9A）和 `COPYEXT`（27）超出范围的值。
- `CHECKDIV"ANSI"` 的除以零在发生时拒绝：见下一段。
- 测试：options.rs 中的 `micro_focus_directives_of_the_audits_t0204`、mf_directives.rs 的各行、`micro_focus_parts_of_length_0_hrcdrhcdir6q`（interp 的 options.rs）、`literal_value_size_hrcdrhcdir47` 和 `comp_display_hrcdrhcdir1z`（interp 的 micro_focus.rs）。搜索记录：[evidence.md](../../evidence/micro-focus.md#mf-directive-audit-2026-12-22)。

**未定义的情况在发生时拒绝。** 以下指令接受；页面没有定义的情况在程序执行到它时（或运行开始前）拒绝，而不是一开始就拒绝指令。

- `CHECKDIV`、`CHECKDIV"ANSI"`（默认）、`"ISO2002"` 和 `NOCHECKDIV`（Visual COBOL 12.0 的 Z6vC1BSsRIsd7rmAXRBZ4A，HRCDRHCDIR1U）：
  - 没有 `ON SIZE ERROR` 的除以零“以未定义的结果继续”，`NOCHECKDIV` 时“行为未定义”；
  - 因此在发生时拒绝，此前的部分照常执行；`run`、编译后的程序和 Java 都这样做，文本相同（规则 `run.division-by-zero = "undefined"`，现为 `MF-run.toml` 的默认）；
  - 没有 `ON SIZE ERROR` 的其他尺寸错误仍保持接收项不变；有 `ON SIZE ERROR` 时不变，因为该指令对其“没有影响”；
  - `CHECKDIV"COBOL370"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"`、`"OSVS"` 和 `"VSC2"` 以错误结束运行，`"ACOS"` 给出被除数，与以前相同。
- `COMP"PACKED"`（HRCDRHCDIR1Z）：有符号的 `COMP` 数据项是带符号半字节的压缩十进制，即 `COMP-3`；`COMP"BINARY"` 恢复二进制。无符号的 `COMP` 数据项或组的 `USAGE COMP` 拒绝，因为无符号压缩数据项没有符号半字节，即 `COMP-6` 的形式，而 `COMP` 尚未支持这种形式。
- `COMP"UNPACKED"`（自 Enterprise Developer 和 Visual COBOL 2.3 Update 2 起）：`COMP` 数据项采用 RM/COBOL 12 的 `COMP` 字节，每字节一位数字（00h 到 09h）；有符号的数据项在数字后有一个符号字节，负号为 0Dh，正号为 0Ch。无符号的数据项没有符号字节。
  - 依据：zms1742952256573 和 HRCDRHCDIR1Z（`COMP` 的页面），ldo1742952238637 和 BKCGCGRMDF（`DIALECT"RM"` 的数据类型），以及 RM/COBOL User's Guide 12 附录 C 第 461-462 页（`S9(3)V99` 中的 `-731.24` 为 `07 03 01 02 04 0D`）；检索记录见[证据](../../evidence/micro-focus.md#mf-comp-unpacked-assign-printer)。
  - 读取数字字节大于 09h、或符号字节不是 0Ch 和 0Dh 的此类数据项时，在发生处拒绝（未规定点 UDI016，任何级别都拒绝），`run` 和编译后的程序给出相同文本；之前的部分照常执行。对此类数据项，类条件 `NUMERIC` 为假（HRLHLHPDF60H；RM/COBOL 12 Language Reference 第 219 页）。
  - 2.3 Update 2 之前 `COMP` 的页面没有参数，因此与其他值一样在那里被拒绝。`COMP"BINARY"` 恢复二进制数据项。
  - 在控制台上 `DISPLAY` 会显示无符号的数据项；有符号的被拒绝（未规定点 UDT049，任何级别都拒绝），因为没有页面说明分离的符号放在哪里。在屏幕上 `DISPLAY`（`AT`、`UPON CRT`）时两者都被拒绝，无论单独出现还是在组中，因为那里的基本项必须是 `USAGE DISPLAY`（HRLHLHPDF80D）。这类数据项的一部分（`U(1:3)`）在两处都被拒绝。
  - Java 在翻译时拒绝含有它的程序，因为 Java 不检查这些字节。
- `SYMBSTART"n"`（HRCDRHCDIR6W）：`SYMBOLIC CHARACTERS` 的编号从 n 开始数，n 是 "the number to use"（Object COBOL 4.1 的 cyadir 相同）。
  - `"0"` 用于旧产品：`bee is 67` 是 `C`，如页面的示例；默认的 `"1"` 用于 ANSI：是 `B`。
  - 其他数也同样数：`"2"` 时 `bee is 67` 是 `A`，小于 n 的编号不是字符，是错误。
  - 大于 255 的拒绝，这是 Cobaltite 的限制。
- `ALPHASTART"n"`（HRCDRHCDIR15）：`ALPHABET` 子句的编号从 n 开始数，n 是 "the number to be used"（Object COBOL 4.1 和 Server Express 4.0 SP2 的 cyadir 相同）。
  - 默认的 `"1"` 用于 ANSI：`ALPHABET A1 IS 66` 把 `A` 排在最前；`"0"` 如页面的示例：是 `B`。
  - 其他数也同样数：`"2"` 时 66 是 `@`，小于 n 的编号不是字符，是错误。
  - 大于 255 的拒绝，这是 Cobaltite 的限制。
  - `CLASS` 子句的编号不论它是多少都从 1 开始数：HRLHLHPDF205 只把 `ALPHABET` 的编号和该指令联系起来。
  - HRLHLHPDF205 中的概述 "can begin with 0 or with 1" 举出的是指令页面举出的两个值，并不拒绝其他值。
  - 测试：`directives_of_older_compilers`（interp micro_focus.rs）、`alphabet_numbers_from_alphastart_hrcdrhcdir15`（Java）、`micro_focus_rest_of_the_list`（options.rs）。
- `NOPARAMCOUNTCHECK`（HRCDRHCDIR51）：此时程序必须得到其 `USING` 的全部参数。默认是 `PARAMCOUNTCHECK`；没有哪个 `DIALECT` 设置 `NOPARAMCOUNTCHECK`（`DIALECT"RM"` 设置 `PARAMCOUNTCHECK`）。
  - `run` 在实参较少的 `CALL` 发生时拒绝，因为页面此时要求 `PARAMCOUNTCHECK`。
  - 有 `LINKAGE SECTION` 的主程序也需要 `PARAMCOUNTCHECK`；`run` 只在其 `USING` 的参数得不到存储时于运行开始前拒绝。由 `COMMAND-LINE-LINKAGE` 或描述的 `parm` 和 `parameters` 给出的参数、没有 `USING` 的 `LINKAGE SECTION`，以及由运行给出 EIB 和 COMMAREA 的 CICS 程序，都照常运行。
  - Java 和编译后的程序不检查实参个数，所以带 `NOPARAMCOUNTCHECK` 且有参数的程序在翻译时拒绝（编译后的程序也包括 CICS 程序）。
- `NOPRESERVECASE`（HRCDRHCDIRC9；ED 2.1 HRLHLHPDFC0G）：`XML GENERATE` 写出的数据名为大写，“如 COBOL 通常所做”；`NAME OF` 给出的名字保持原样。`$SET` 可以在任何地方写它，但这里只在程序之间。到 2.3 为止它是默认值（2.1 到 2.3 的 HRCDRHCDIRC9；`MF:LEVEL-16`、`MF:LEVEL-17`），所以在这些版本中不给出 `PRESERVECASE` 时，不带 `AS` 的 `PROPERTY` 被拒绝；2.3 Update 1 起默认为 `PRESERVECASE`（测试 `preservecase_default_until_2_3_hrcdrhcdirc9`）。
  - 有它时拒绝 `JSON GENERATE`，因为页面只提到 `XML GENERATE`。
  - 有它时拒绝不带 `AS` 的 `PROPERTY`，因为页面此时把属性的外部名变为大写，这里没有这样做。带 `AS` 时由字面量给出外部名（GUID-AD6B1202），所以接受。
- `LITVAL-SIZE`（“$SET：任意”，HRCDRHCDIR47）对其后的 `CALL` 有效，在程序之内也是，与[其他可以在任何位置的指令](option-effects.md)一样。
- `DBSPACE"MIXED"`（2J）被接受（从 2.3 Update 1 起），见“Micro Focus 的国家字符和 DBCS 数据项”。`RWHARDPAGE` 被接受，见“报表的页和 Initial 指令”；`DIRECTIVES-IN-COMMENTS` 被接受，见“注释行中的指令”；`SPZERO`（64）被接受，见“SPZERO”。
- 测试：options.rs 中的 `micro_focus_run_time_refusals_t0205` 和 mf_directives.rs 的各行；interp 的 micro_focus.rs 中的 `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a`、`comp_packed_hrcdrhcdir1z`、`symbolic_characters_from_zero_hrcdrhcdir6w`、`parameter_count_check_hrcdrhcdir51` 和 `names_upper_case_without_preservecase_hrcdrhcdirc9`，以及 micro_focus_probes.rs 的 PROBE14；cobaltite-java 的 micro_focus.rs 中的 `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a` 和 `parameter_count_check_off_hrcdrhcdir51`；cobaltite-cli 的 compile.rs 中的 `parameter_count_check_off_is_not_supported` 和程序 `division-undefined-mf.cbl`。

**运行时指令，第二批。** 审查中的另外四个指令现在接受；页面未规定的情况在程序执行到时拒绝。

- 不带值的 `COMP`（HRCDRHCDIR1Z）：二进制 `COMP` 项目的代码“在数值溢出时以非 ANSI 的方式动作”，页面没有说明是怎样的方式。
  - `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE`（无论有无 `ON SIZE ERROR`）或 `MOVE` 存入放不下的数到二进制项目（`COMP`、`COMP-4`、`BINARY`）时拒绝，`ACCEPT`（`FROM DATE` 等、环境）和 `INITIALIZE ... REPLACING` 也是如此；放得下的数照常存入。对 Micro Focus，`UNSTRING` 到二进制项目和 `ACCEPT` 一行到二进制项目本来就被拒绝（项目“必须是 USAGE DISPLAY”）。
  - 为什么也包括算术以外的存储以及 `COMP-4` 和 `BINARY`，为什么“把 COMP 项目当作 COMP-X 处理”不能定义结果：见 [evidence.md](../../evidence/README.md)。
  - 与 `COMP"DISPLAY"` 或 `"PACKED"` 同用时不起作用（“COMP は無効”）；默认为 `NOCOMP`；`$SET` 只能在第一个程序之前（“Initial”）。
  - Java 和编译后的程序不做此检查，因此拒绝带它的程序。
- `NOKEYCHECK`（HRCDRHCDIR3Z）：文件处理程序在 `OPEN` 时不检查索引文件的键，只有指名不匹配的键的输入输出得到 3/9。
  - Micro Focus 程序创建的文件以键的记录开头，`OPEN` 会比较这些键。默认的 `KEYCHECK` 下，键不同得到 39；副键的顺序不计。谁会受影响，以及怎样重新创建现有文件，见[索引文件及其键](../../using/indexed-files.md)。
  - 带 `NOKEYCHECK` 时，这个 `OPEN` 得到 00，而 `READ` 或 `START` 用 `KEY` 写出文件中没有的键时得到 39。Object COBOL 4.1、Net Express 3 和 Server Express 2.0 在 `OPEN` 时就给出 39；Net Express 4.0 和 5.0 没有这个指令的页面，与 Net Express 5.1 相同。记录键不同时，在使用它而没有写出它的语句处拒绝，因为页面没有说明此时会怎样：这是[手册没有确定的行为](../../unspecified-behaviour.md)的点 `URR055`，没有哪一级接受。
  - `NOKEYCHECK` 允许程序只写出文件的部分副键（Server Express 4.0 SP2 的 mgfile）。文件保留其余的键，以及它们的顺序和唯一性。
  - 没有键记录的文件（由旧版本、其他方言或其他工具创建）不说明自己的键：只能发现与记录矛盾的键，例如没有 `DUPLICATES` 的键中同一个值出现两次。此时得到 39，带 `NOKEYCHECK` 时拒绝（`URR055`），`SORT` 和 `MERGE` 的 `USING` 也一样。
  - `run`、编译后的程序和 Java 的行为相同。`$SET` 可以放在任何位置，这里在程序之间。
- `SWITCH-TYPE"2"`（HRCDRHCDIR6V）：ISO 2002 的开关，由运行单元的所有程序共享。
  - A 设置的开关，A 调用 B 时 B 能看到；B 设置的，B 返回时 A 能看到；A 结束时仍在活动的程序能看到 A 的设置。
  - “A 结束后再调用 B，A 所做的更改会丢失”，页面没有说明剩下什么：A 结束后被调用的程序读取最后由 A 设置的开关时，`run` 拒绝。
  - 运行包含多个程序时，Java 和编译后的程序拒绝带它的开关 `SET`。`"3"` 仍拒绝；设置 `"2"` 的 `DIALECT"BS2000-OFFLOAD"` 因其他指令仍被拒绝。
- `STICKY-LINKAGE"2"`（HRCDRHCDIR6S）：调用时保留连接节所有记录的链接，包括调用没有传递的参数，但程序处于初始状态（第一次调用或 `CANCEL` 之后）时除外，这时它们没有链接。
  - 页面的示例“正常执行到最后”：`run` 和编译后的程序都如此。Java 在其类的字段中保留链接，用不传参数的调用测试。
  - 从 `BY CONTENT` 传递参数的调用保留下来的链接指向为那次调用做的副本，页面没有说明调用之后它的内容：`run` 拒绝会沿用这个链接的调用；副本可能到达这样的程序时，Java 和编译后的程序在运行之前拒绝它。
  - `$SET` 只能在第一个程序之前（“Initial”）。
- 测试：
  - options.rs 的 `micro_focus_run_time_directives_t0216` 和 mf_directives.rs 的各行；
  - cobaltite-runtime keyed.rs 的 `unchecked_keys_hrcdrhcdir3z`；
  - interp mf_run_time_directives.rs：`comp_without_value_overflow_hrcdrhcdir1z`、`iso_switches_hrcdrhcdir6v`、`sticky_linkage_2_hrcdrhcdir6s`、`key_check_hrcdrhcdir3z`；
  - cobaltite-java micro_focus.rs 的 `run_time_directives_t0216`；
  - cobaltite-cli compile.rs：`comp_and_iso_switches_are_not_supported` 以及程序 `sticky-linkage-2-mf.cbl` 和 `nokeycheck-mf.cbl`。

**报表的页和 Initial 指令。** `RWHARDPAGE` 现在接受；页面只允许在 COBOL 代码第一行之前的指令，写在其后时拒绝，即使它不改变任何设置。

- `RWHARDPAGE`（HRCDRHCDIR5T）：报表一页的最后一行之后，报表编写器写一个换页符，代替直到页末的空行，因此下一页与 COBOL 85 一样继续。默认为 `NORWHARDPAGE`。
  - 满页之后也是如此：页面对其第一句没有设任何条件。
  - 默认的 `TERMPAGE` 仍用空行填满最后一页直到页末（HRCDRHCDIR6Y）。`RWHARDPAGE` 的换页符是为下一页准备纸张，而报表的最后一页没有下一页；讲最后一页的是 `TERMPAGE` 的页面。
  - 关于 `CODE IS` 的说明不适用：这里 `CODE` 子句被拒绝。
- Initial 指令：页面的指令在 `directives/MF.toml` 中的 Visual COBOL 11.0 页面里，有 135 个写着“$SET: 最初の行”（125 个）或“初期”（10 个）；Visual COBOL 11.0 和 Enterprise Developer 11.0 的日文手册相同。两者都表示 Initial，意思是只能写在 COBOL 代码第一行之前的 `$SET` 中（HRCDRHCDIR0X，指令的读法）。
  - 11.0 手册中带有 Initial 字样的页面，在 Visual COBOL 11.0 日文手册中有 183 个（161 个 `最初の行`、21 个 `初期`、1 个 `INITIAL`），在 Enterprise Developer 11.0 日文手册中有 180 个（158、21、1 个 `INITIAL`）。`tools/mf-manuals/set-words.py` 得到 182 个不同的 VC-11.0 名称（161/20/1），其中 Visual COBOL 11.0 日文手册 181 个，Enterprise Developer 11.0 日文手册 178 个。
  - 这样的指令写在程序之间或程序之中时，连同其页面及该页面的原话一起拒绝，包括其默认值、`NO` 形式和带连字符的名称（`$SET TERMPAGE`、`NOALTER`、`NO-SOURCETABSTOP`）。
  - “$SET: 任意”的指令仍可写在任何位置（`KEYCHECK`，HRCDRHCDIR3Z）。
  - `DBSPACE` 和 `NODBSPACE` 按版本处理：其页面在 2.1 到 2.3 写“$SET: 任意”，在 2.3 Update 1 到 4.0 写“初期”，从 5.0 起写“最初の行”（各版本的 HRCDRHCDIR2J）。
    - 更早的手册也允许写在任何位置：Object COBOL 4.1（级别 10）和 Server Express 2.2 SP1（级别 11）的 cyadir 写“$SET: Any”，Server Express 4.0 SP2（级别 12）的 cyadir 写“$SET 任意の行”。级别 13 到 15 取 12 和 16 共同的内容。
    - `MF:VC-2.1` 到 `MF:VC-2.3` 以及 17 及以下的级别，写在程序之间和程序之中都接受。
    - 写在程序之中时，对该 `$SET` 之后编译的部分有效（Enterprise Developer 2.3 的 HHBUCHCOMP08）。其后每个数据描述的 `VALUE` 和其后每个语句按该设置取 DBCS 空格，用于 `SPACE` 和填充；`$SET` 之前的部分保持之前的设置。
      - 外层程序的 GLOBAL 数据项在嵌套程序中使用时，取使用它的语句处的设置。
      - DBCS 数据项的 88 级条件名，若其条目处与使用它的语句处的 DBSPACE 不同，则在条件和 `SET ... TO TRUE` 中拒绝。没有页面说明其值的 DBCS 空格取条目处的还是语句处的。这是 `UNC019` 点（[unspecified-behaviour.md](../../unspecified-behaviour.md)）：`unguaranteed` 取语句处的 DBCS 空格，并给出警告。
      - 带 `B` 的 `NCHAR` 编辑数据项在每个 `NODBSPACE` 下的语句处仍被拒绝，写在后面的 `$SET` 之后也是如此。
      - 测试：cobaltite-interp 的 micro_focus_dbcs.rs 中的 `dbspace_later_set_hhbuchcomp08`、`dbspace_later_set_move_to_alphanumeric_hhbuchcomp08`、`dbspace_later_set_convspace_hhbuchcomp08`、`dbspace_later_set_nchar_edited_b_refused_hhbuchcomp08`、`dbspace_later_set_nested_global_hhbuchcomp08` 和 `dbspace_later_set_level_88_hhbuchcomp08`；编译：`dbspace-later-set-mf.cbl` 和 `dbspace-later-set-nested-mf.cbl`。
      - Java 没有 DBCS 数据项，总是拒绝它们。
    - `MF:VC-2.3-U1` 及以后，以及代表 2.3 Update 2 的 `MF:LEVEL-18` 下，写在 COBOL 代码第一行之后时拒绝，并给出页面的原话。
    - 测试：options.rs 的 `micro_focus_dbspace_set_anywhere_until_2_3_hrcdrhcdir2j`。
  - `$SET` 中的 `ARITHMETIC` 取决于版本。页面不允许它出现在那里时，改变表达式求值方式的取值在任何 `$SET` 中都被拒绝，请用 `--directives` 给出；什么都不改变的取值（如默认的 `"MF"`）被接受，并给出警告 `PRT003`。

    | 版本 | `$SET` | 页面 |
    | --- | --- | --- |
    | Object COBOL 4.1 及以前 | 不可 | cyadir；1994 年的 System Reference |
    | Server Express 1.0 到 5.1、Net Express 3.0 到 5.1 | 不可 | Server Express 的 cyadir |
    | 级别 13 | 不可，与级别 12 和 14 相同 | 这里没有 |
    | 级别 14，REUZE Developer 6.0d | 不可 | rhcdir1a |
    | 级别 15，Studio Enterprise Edition 6.0 SP1 | 不可 | HRCDRHCDIR1A |
    | 2.1 | Initial | HRCDRHCDIR1A |
    | 2.2、2.2 Update 1；单独的级别 16 和 17 | 不可 | HRCDRHCDIR1A |
    | 2.2 Update 2 及以后 | Initial | HRCDRHCDIR1A |

    测试：options.rs 的 `micro_focus_arithmetic_not_in_set_cyadir_hrcdrhcdir1a`，cobaltite-semantics 的 `arithmetic_in_set_cyadir_hrcdrhcdir1a`。
- 测试：options.rs 的 `micro_focus_late_initial_directives_t0217` 和 mf_directives.rs 中 `RWHARDPAGE` 的行；interp reports.rs 的 `hard_pages_of_micro_focus`；Java 中同样的页（cobaltite-java reports.rs 的 `hard_pages_of_micro_focus_hrcdrhcdir5t`）和编译后的程序（`rwhardpage-hardpg1-mf.cbl`、`rwhardpage-hardpg2-mf.cbl`）。
- `DBSPACE"MIXED"`（HRCDRHCDIR2J）被接受（从 2.3 Update 1 起），见“Micro Focus 的国家字符和 DBCS 数据项”。`DIRECTIVES-IN-COMMENTS` 被接受，见“注释行中的指令”；`SPZERO` 被接受，见“SPZERO”。

**注释行中的指令。** 接受 `DIRECTIVES-IN-COMMENTS`：它有效时，第 7 列为星号、星号后第一个内容是 `$SET` 的注释行按该 `$SET` 读取。

- 页面原文："$SET can appear anywhere on a line, provided it is the first thing on the line. However, if this directive is set, the $SET statement is processed even if the line is a comment line (asterisk in column 7)"（Object COBOL 4.1 的 cyadir；Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR2S 以及 Server Express 4.0 SP2 内容相同）。
- 默认是 `NODIRECTIVES-IN-COMMENTS`，没有 `DIALECT` 设置它。"$SET: 任意"：来自源程序外部、来自该行之前的 `$SET`（该行之后的不算）、来自注释行中的 `$SET` 都有效，在副本文件中也一样。
- 接受：星号和 `$SET` 之间的空格、第 1 到 6 列的序号、小写、其后的行内注释、固定格式和可变格式。在续行的前一行和续行之间，该行与那里的 `$SET` 行相同。
- 仍为注释行：`*>` 以及 `$SET` 之前有其他文字的行，因为 `$SET` 不再是行中的第一个内容；`$IF`、`$DISPLAY` 等不是 `$SET` 的指令。
- 它有效时拒绝，因为页面没有提到其他注释行：第 7 列为 `/` 的注释行，以及自由格式第 1 列为 `*` 或 `/` 的注释行中第一个内容为 `$SET` 的情况。含有这种行的程序不执行；分析时给出警告。
- 测试：cobaltite-parser micro_focus.rs 和 options.rs 的 `directives_in_comments_hrcdrhcdir2s`，cobaltite-grammars directives.rs 的 `set_in_a_comment_line_hrcdrhcdir2s`，mf_directives.rs 的那一行。

<a id="level78-prec"></a>
**`LEVEL78-PREC`（chq1747658133654，11.0 和 12.0）。** 78 级 `VALUE` 中的运算符按算术表达式的次序计算；默认的 `NOLEVEL78-PREC` 严格从左到右计算。`run`、编译后的程序和 Java 两种都支持。

- 次序（3vJulV6IiNNG6rwOOvyK~w）：先 `**`，再 `*` 和 `/`、`+` 和 `-`、`B-AND`、`B-XOR`、`B-OR`；同级从左到右，括号优先。数仍是整数，所以 `7 / 2 * 2` 是 6。
- “$SET: Any”：每个 78 级采用它之前的 `$SET` 行的设置。
- `AND`、`OR`、`EXCLUSIVE OR` 或 `NOT` 与另一种运算符并列，或 `NOT` 的操作数后面还有运算符（`6 AND NOT 3 AND 5`）时，在使用该常量的地方拒绝，因为没有页面给它们排序：即点 `UDT059`（[怎么办](../../using/directives.md#使用-level78-prec-时-78-级的运算符)）。
- 11.0 之前两种形式都拒绝，因为那些版本没有该指令。
- 测试：interp micro_focus.rs 的 `level_78_*`、cobaltite-java micro_focus.rs 的 `level_78_in_normal_order_chq1747658133654`、cobaltite-cli compile 的 `level-78-order-mf.cbl`。

**SPZERO（HRCDRHCDIR64）。** 用 `SPZERO` 编译的语句使用 `USAGE DISPLAY` 数字项的值时，`cobaltite run` 把其中的空格当作数字 0；字节仍是空格。手册没有说明的情形，遇到空格时终止程序。查找记录见 [evidence.md](../../evidence/micro-focus.md#micro-focusspzerot02272026-12-22)。

- 当作零：算术运算的操作数（Micro Focus COBOL for UNIX 用户指南第 15 章；旧 KB 3871 "calculations"）、数值比较，包括与 `ZERO` 的比较（DG/UX 的 `changes.html`；KB 3871 "IF statements"），以及向数字项或数字编辑项的 `MOVE`（KB 3871 "MOVEs"）。
- 每个空格都是 0，数字之间的也是（`"1 2"` 为 102），与 Visual COBOL 3.0 到 11.0 和 Server Express 5.0 一致；Server Express 2.0.11 SP1 到 5.1 只说全为空格的数据项，以较新的页面为准。
- 不变：`DISPLAY` 和 `STRING` 显示空格（KB 3871），`ACCEPT` 照收到的内容存放，组 `MOVE` 复制字节。
- 其他用法（如 `COMP-3`）仍以错误 163 终止：其结果“不可预测”（用户指南第 15 章）。
- 含空格的数据项遇到以下情形时拒绝，因为没有页面说明：向非数字项的 `MOVE`、与字符或 `ZERO` 以外的表意常量的比较（`IF N = SPACES`）、类别 `NUMERIC`、符号单独占一个字符时该位置的空格，以及 `XML GENERATE` 或 `JSON GENERATE`。
- 按语句：页面写的是 "$SET: Any" 和 Phase Both，所以每条语句取源程序中它之前的 `$SET` 行的设定，直到 `NOSPZERO`，而不是执行它的那条语句的设定。不带它编译的语句保持 run.invalid-zoned，从带它的程序传来的数据也一样。没有页面谈到这种混合的运行单元；这是从 Phase 和 $SET 推出的。
- `RM` 不设定它（Server Express 4.0 SP2 的 cgrmsc）；每个 `DIALECT` 都设定 `NOSPZERO`（HRCDRHCDIRB0 到 BC）。`NORM` 按 Visual COBOL 11.0 的 `NORM` 列表保留它（HRCDRHCDIR5R）；Server Express 4.0 SP2 的 cgrmsc 还会重设为 `NOSPZERO`，这只在 `SPZERO` 和 `RM` 之后才有区别。
- Java 和编译后的程序拒绝带 `SPZERO` 的程序。Micro Focus 的 JVM COBOL 拒绝 `SPZERO` 与 `HOST-NUMMOVE` 或 `HOST-NUMCOMPARE` 的组合，本机 COBOL 允许（HRCDRHCDIR64）；`run` 按本机 COBOL 执行，在两者之下都拒绝含空格数据项的 `MOVE` 或比较。
- 测试：interp micro_focus.rs 中的 `spzero_*` 和 `directive_pages`；options.rs 中 `micro_focus_directive_pages` 的 SPZERO 部分；cobaltite-java micro_focus.rs 中的 `spzero_refused_hrcdrhcdir64`；cobaltite-cli compile.rs 中的 `spzero_is_not_supported`。

**每个程序自己的开关（SWITCH-TYPE，HRCDRHCDIR6V）。** Micro Focus 下每个程序有自己的开关，这是默认值 SWITCH-TYPE"1" 的行为：

- 程序第一次被调用时以及 `CANCEL` 之后，开关与运行开始时相同。
- 程序设置的开关保留到它下一次被调用；其他程序看不到。
- `SWITCH-TYPE"2"`（ISO 2002）共享开关，见上文“运行时指令，第二批”。`"3"`（BS2000）被拒绝。
- `run` 照此执行。`java` 和 `compile` 整个运行只有一组开关，所以运行中有多个程序时拒绝对开关的 `SET`。
- 其他方言仍然整个运行共用一组开关。

## Micro Focus 的 FLAG 和框的图标

严格模式下，`FLAG"OSVS"`、`FLAG"DOSVS"` 或 `FLAG"VSC2"` 加上 `FLAGAS"S"` 或 `"E"`（`DIALECT"OSVS"`、`"DOSVS"` 和 `"VSC21"` 到 `"VSC24"` 也会设置它们）会报告手册标为其他方言的语法，例如对 OS/VS COBOL 而言的 `EVALUATE` 或 `CALL` 的 `BY VALUE`（HRLHLHNOTN），范围是全部四个部、报表编写器、内部函数，以及 `COPY` 和 `REPLACE` 的 `LEADING` 与 `TRAILING`；省略的部分（如环境部）也会报告。其后的 `DIALECT"MF"` 或 `DIALECT"ANS85"` 会取消先前的 `FLAG` 和 `FLAGAS`，因为它们的页面中有 `NOFLAG` 和 `NOFLAGAS`（HRCDRHCDIRB7、HRCDRHCDIRB0）。

- 省略的部分在它前面的词处报告（如缺少的句点），或在源程序的第一个词处报告。
- 检查的是放入了拷贝簿的源程序，所以在 `COPY` 之前省略的标题，除非拷贝簿里有，否则会被报告；只有找不到拷贝簿时才无法得知，这时报告的是缺少的拷贝簿。

`FLAG"ANS85"`、`"COBOL370"`、`"OS390"`、`"ENTCOBOL"`、`"ISO2002"` 和 `"MF"` 加上 `FLAGAS"S"` 或 `"E"` 按框上的图标报告（HRLHLHNOTN）：

- ANS85 有带图标 `ANS85` 的部分。
- COBOL370 有这些以及 `VSC2` 和 `COB370`，OS390 再加 `OS390`，ENTCOBOL 再加 `ENT`。
- ISO2002 有 `ANS85` 和 `ISO2002`。
- MF 全有，因为“只为自己的 COBOL 环境开发时可以使用任何功能”（Net Express 4.0 的 lrfrnt），所以框里的东西它都不报告。
- `FLAG"ANS74"` 报告框里的一切，因为没有框的是 1974 年标准的。
- FLAG 页面也列出的 `FLAG"BS2000"`、`"MVS"` 和 `"SAA"`（Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR39，两版相同）什么都不报告：没有代表它们的图标，手册也没说它们标记什么。

因此 `UNEQUAL` 除 MF 外都报告，`CALL` 的 `BY VALUE` 对 ANS85 和 ISO2002 报告，`SET ... TO FALSE` 对 ANS85、COBOL370 和 OS390 报告。

语法里每个标记都带有其框的图标，或其页面上方图标行的图标；有些是在其他版本里找到的（行内 `PERFORM` 在 Object COBOL 4.1 中有框，`END-UNSTRING` 在 HRLHLHPDFC0B 的语法图中）。有 4 个标记没有图标，所以它们所标的内容对这些方言不报告：数据描述项的 `VOLATILE` 和 `INITIALIZE ONLY`（任何版本都没有框），以及 `END-DELETE`（两个标记，只有一条规则带图标 `ANS85`）；查过的是 Enterprise Developer 和 Visual COBOL 3.0 到 11.0、Net Express 3.0 到 4.0、Server Express 1.0 到 5.0 以及 Object COBOL 4.1。

原先语法里没有单独部分对应的框，现在都有了自己的部分，带着框的图标：

- `COPY` 中命名拷贝簿或库的字面量（`OSVS`、`VSC2`、`XOPEN`、`MF`）和 `SUPPRESS`（`OSVS`、`VSC2`、`MF`）。
- `BLANK WHEN` 的 `ZEROS` 和 `ZEROES`（GUID-BAE7479C、HRLHLHPDF404）。
- 带 `DEPENDING` 而没有下界的 `OCCURS`，以及重复的 `INDEXED BY`。
- `COMP-5` 和 `COMPUTATIONAL-5`（GUID-2A637728）。
- `GOBACK`（HRLHLHPDF912IMG，14 个版本中是同一张图；`GIVING` 只有 `MF`）。
- 过程部或节中第一个段落之前的语句（还有 `ISO2002`）。
- 所有单位的 `ID` 标题（HRLHLHPDFX01）。
- `ACCEPT ... FROM` 或 `DISPLAY ... UPON` 之后代替助记名的功能名，即 `SPECIAL-NAMES` 没有定义的名字，由于语法把两者当作同一个名字，这根据程序其他部分判断（`OSVS`、`VSC2`、`MF`）。

这些都带 `OSVS`、`VSC2` 和 `MF`，所以对 ANS85 和 ISO2002 报告，第一个段落之前的语句只对 ANS85 报告。

图标不被遵循的框，或只有 `FLAG"ANS74"` 报告的框：

- `COMP` 和 `COMPUTATIONAL` 与 `COMP-5` 在同一个框里，但 1974 年和 1985 年的标准都有它们，所以把这个框看作错误，它们不加标记。
- 过程部标题中的 `RETURNING` 也不加标记：它的框（GUID-429DB6B2，有它的 18 个版本中是同一张图）上的图标读作 `RM`、`ENTCOBOL`、`VSC2`、`OSVS`、`OS390` 和 `MVS`，不是图例中的图标。
- 省略配置节、`SOURCE-COMPUTER` 或 `OBJECT-COMPUTER`，或者省略它们的条目，框为 `ANS85` `OSVS`（GUID-D063F048、HRLHLHPDF203IMG、HRLHLHDEBU01IMG）；`IF` 条件后的 `THEN` 框为 `OSVS` `ANS85`（GUID-49AC93D0）。这些方言都有 `ANS85`，所以只有 `FLAG"ANS74"` 报告它们。
- 不带过程名、等待 `ALTER` 的 `GO TO` 也一样：它的框带 `ANS85`、`OSVS`、`VSC2`、`COB370` 和 `ENT`（HRLHLHPDF913IMG）。1974 年标准也有这种写法，但 FLAG 按框来报告，而记法把不属于该标准的都放进框里。

`reference/micro-focus/boxes/boxes.all.tsv` 的 953 行中，`marked.tsv` 的 586 行就是全部的框；其余 367 行是 13 张不是语法的图和 353 张图（354 行）没有框，都已逐张看过。其中 48 个当时没有标记的框，上面三处现在有了标记，其余的此前已加上，或者是本节写明不需要标记的。

说明部分：

- `DECLARATIVES` 之后不在节中的语句和段落带 `ISO2002`、`OSVS`、`VSC2` 和 `MF`（HRLHLHPDF601），所以对 ANS85 报告，位置是 `END DECLARATIVES` 的句点。
- 省略标题的说明节带 `OSVS` 和 `VSC2`（HRLHLHRWRI23）；Micro Focus 可以使用任何功能，所以接受它，对 ANS85 和 ISO2002 在 `USE` 前面的句点处报告。

下面根据程序其他部分判断的内容，对这些方言也按各自框的图标报告。已被报告的语法里面的内容不再重复报告。

- 作为下标的算术表达式（`ISO2002`、`MF`；没有 `REPOSITORY` 段落时——它只有 `ISO2002`——带括号的名字是表）。
- 索引名之后的数据名（`MF`）。
- `READ`（`ISO2002`、`MF`）和 `START`（`MF`）中的拆分键。
- `CALL` 中的过程指针（`MF`、`COB370`）。
- 顺序文件的 `NOT INVALID KEY` 和 `END-WRITE`（`MF`）。
- 行顺序文件（`MF`、`XOPEN`）。
- 相对文件或索引文件的 `RECORDING MODE`（`MF`）。
- 排序文件的 `EXTERNAL`、`DYNAMIC` 和 `FILE STATUS`（`MF`）。
- 报表文件的 `RECORDING MODE`、`DATA RECORDS` 和 `LABEL` 中的数据名（`OSVS`；`OSVS` 和 `MF`；`OSVS`）。

其他个别情况：

- 数据名的相对下标带 `ANS85`（GUID-651DDF89），这些方言都有。
- 程序或其他单位的 `ID`（代替 `IDENTIFICATION`）只对 ANS85 和 ISO2002 报告：它的框带 `OSVS`、`VSC2` 和 `MF`（HRLHLHPDZ113IMG、GUID-B2F1DD02、HRLHLHPDFX01）。
- `ACCEPT ... FROM` 之后的 `COMMAND-LINE`、`ARGUMENT-NUMBER` 和 `ARGUMENT-VALUE` 对 OSVS、DOSVS 和 VSC2 报告，图标为 `MF` 和 `XOPEN`：那里功能名的框带 `OSVS`、`VSC2` 和 `MF`，但这些名字不在 OS/VS COBOL 和 VS COBOL II 的功能名表中（HRLHLHPDF205），关于它们的规则带 `MF` 和 `XOPEN`（HRLHLHPDF801）。
- `DISPLAY ... UPON` 之后的 `ARGUMENT-NUMBER`、`COMMAND-LINE`、`ENVIRONMENT-NAME` 和 `ENVIRONMENT-VALUE` 也是这样，它们的规则带 `MF`，或带 `MF` 和 `XOPEN`（HRLHLHPDF80D）。
- 文件描述项的 `THREAD-LOCAL` 是 `MF`，因为它自己的页面（HRLHLHPDF40O）、书写格式 3 和相关规则都是 `MF`，尽管书写格式 1 的语法图标的是 `ANS85`（所有版本都是同一张图）。
- Micro Focus 在 `OSVS`、`DOSVS` 或 `VSC2` 下也接受框（在记录键之后）没有放置的位置上的 `PASSWORD`，因为在那里它是注释（HRLHLHPDF209）。

`FLAG"SAA"`、`"MVS"` 和 `"BS2000"` 没有图标，也没有手册列出 `FLAG"XOPEN"`，所以它们加上 `FLAGAS"S"` 或 `"E"` 会被拒绝。

## Micro Focus 的 FLAGSTD、FLAGMIG 和 FLAGCD

`FLAGSTD` 报告不属于 1985 年标准指定级别和可选模块的语法，加上 `O` 时还报告其废弃元素（HRCDRHCDIR3E）；只要它的报告不是错误，就不改变任何东西，`DIALECT"ANS85"` 就是这样，它同时设定 `NOFLAGAS`。

`FLAGSTD` 之后的 `DIALECT`，如果其列表中有 `NOFLAGSTD`，就取消它：

- 从级别 12 起，除 ANS85（它设定自己的值）、ACU、RM、SAA1 和 SAA2 外，所有列表都有它（HRCDRHCDIRB1 到 BC、GUID-890698BF；GUID-04C1CFF2、GUID-FFB75D4D）。
- 在级别 11，只有 MF、BS2000、BS2000-OFFLOAD 和 ISO2000 有它（Server Express 2.2 SP1 的 cyadir）。
- `PROGID-COMMENT`、`COMS85` 和保留单词的指令也是如此：`DIALECT` 改变该版本列表中列出的指令，其余保持不变。

带 `FLAGAS"S"` 或 `"E"` 时，如果读完程序之前的所有指令后 `FLAG` 与 `FLAGSTD` 仍同时有效，就会被拒绝，所以后面的 `NOFLAG` 或 `NOFLAGSTD` 可以取消其中之一。原因是 "only one can be used"（HRCDRHCDIR3E）。所以 `DIALECT"ANS85" FLAG"ANS85" FLAGAS"S"` 需要 `NOFLAGSTD`。没有 `FLAGAS"S"` 或 `"E"` 时，两者同时有效不改变任何东西。

加上 `FLAGAS"S"` 或 `"E"` 并选高级子集 `FLAGSTD"H"` 时，它按取自标准本身的标记（ANSI X3.23-1985 各模块的元素表和附录 C 的废弃元素列表）报告：

- 没有 `R` 时的报表编写器。
- 没有 `D1` 时的调试模块，没有 `D2` 时其第 2 级的 `USE FOR DEBUGGING ON ALL REFERENCES OF`。
- 没有 `S1` 时的段号，没有 `S2` 时的 `SEGMENT-LIMIT`。
- 有 `O` 时的废弃元素（`AUTHOR` 到 `SECURITY` 各段落、`MEMORY SIZE`、`RERUN`、`MULTIPLE FILE TAPE`、`LABEL RECORDS`、`VALUE OF`、`DATA RECORDS`、`ALTER`、`ENTER`、没有过程名的 `GO TO`、`REVERSED`、带字面量的 `STOP`，以及分段模块和调试模块）。
- 不属于标准、手册标框而没有 ANS85 图标的语法，例如第一个段落之前的语句或源文件中的第二个程序。
- Micro Focus 到 12 级为止有通信模块（参见 [communication.md](../../execution/communication.md)）；没有 `C1` 时报告其元素，没有 `C2` 时报告第 2 级的元素，例如 `ENABLE`、`DISABLE`、`PURGE` 和 `RECEIVE SEGMENT`，有 `O` 时报告 `ENABLE` 和 `DISABLE` 的 `KEY` 短语。
- 不是语法中的语法的废弃元素不报告：双字符替换、用于数值项的 `ALL` 字面量、调试行和 `DEBUG-ITEM`。

选中级子集 `FLAGSTD"I"` 时，它还报告必需模块的第 2 级元素：

- 算术表达式，条件之间的 `AND`、`OR` 和 `NOT`，符号条件，限定，引用修改，表意常量和字面量前的 `ALL`，66 级和 88 级条目，带 `DEPENDING` 或 `KEY` 的 `OCCURS`，`ACCEPT FROM`、`COMPUTE`、`CORRESPONDING`、`DISPLAY UPON` 和 `WITH NO ADVANCING`、`DIVIDE REMAINDER`、`EVALUATE`、`INITIALIZE`、`INSPECT CONVERTING`、`PERFORM VARYING` 和 `WITH TEST`、`SEARCH`、设为 `TRUE` 的 `SET`、`STRING`、`UNSTRING`。
- 嵌套程序、`END PROGRAM`、`COMMON`、`INITIAL`、`EXTERNAL`、`GLOBAL`、调用标识符的 `CALL`、`BY REFERENCE`、`BY CONTENT`、`ON OVERFLOW`、`ON EXCEPTION`、`CANCEL`。
- `OPTIONAL`、`RESERVE`、`PADDING`、`RECORD DELIMITER`、动态存取、替换键、`SAME RECORD AREA`、`LINAGE` 和 `LINAGE-COUNTER`、带范围的 `BLOCK` 和 `RECORD VARYING`、带 `NO REWIND`、`LOCK` 或 `REMOVAL` 的 `CLOSE` 和 `OPEN`、`OPEN EXTEND`、`READ NEXT`、`READ KEY`、`START`、针对多个文件或 `EXTEND` 的 `USE`、带助记名或 `END-OF-PAGE` 的 `WRITE`。
- 带库名或 `REPLACING` 的 `COPY` 和 `REPLACE`。
- 属于多个模块的元素，例如在顺序、相对和索引 I-O 中为第 2 级、在排序合并中为第 1 级的 `RECORD VARYING`，只在字符串一个都没有选时才报告，因为语法不知道文件的组织。
- 只限制数量或含义的第 1 级规则不报告：三层下标、`INSPECT` 各短语只有一个操作数、`ACCEPT` 和 `DISPLAY` 只传送一次、`MOVE` 的反编辑、嵌套的 `REDEFINES`、`IF` 中只有无条件语句，以及单词的续行。

选最小子集 `FLAGSTD"M"` 时，除第 2 级元素外，它还报告只属于该子集缺少的模块的语法：

- 相对 I-O 和索引 I-O 的 `ORGANIZATION RELATIVE` 和 `INDEXED`、`RELATIVE KEY`、`RECORD KEY`、随机存取、`DELETE` 和 `INVALID KEY`。
- 排序合并的排序合并文件描述、`SAME SORT AREA`、`SORT`、`MERGE`、`RELEASE` 和 `RETURN`。
- 源文本处理的 `COPY`。

不是 `M`、`I`、`H` 之一加上每个可选模块至多一个级别和 `O` 的字符串会被拒绝。

其他标记指令：

- `FLAGMIG` 只给出警告（HRCDRHCDIR8Q）。
- `FLAGCD` 报告与 `FLAG` 的方言冲突的指令设定，Object COBOL 4.1 和 Server Express 1.0 到 4.0 SP2（级别 12 及以下）的指令手册中有它，Reuze 6.0d 的手册和 Enterprise Developer、Visual COBOL 5.0 到 11.0 的目录中没有；各级别如何处理见下文。

`COPY` 的格式 2 到 4 是日立和富士通的语法，Enterprise Developer 和 Visual COBOL 从 5.0 起才有（HRLHLHCOMP02），任何版本中都没有框和图标，所以 `FLAG` 的方言都不报告它们；3.0 和 4.0、Net Express 3.0 到 4.0、Server Express 2.0 到 4.0 和 Object COBOL 4.1 只有格式 1。查找记录见 [evidence.md](../../evidence/micro-focus.md#mf-copy-formats-icons)。

## Micro Focus 各级别的指令

Micro Focus 某一级别有哪些指令，取自其手册。一个级别具有其任一产品所具有的。使用低于 24 的 `--dialect MF:LEVEL-n` 时，直接给出的指令（在 `$SET` 中或来自源程序之外）如果该级别的手册中没有，就会被拒绝，理由中写明是哪些手册。有 213 个指令并非所有手册都有（`crates/cobaltite-rules/directives/MF.toml`），例如从 6.0（级别 21）起才有的 `DPC-IN-DATA`，以及级别 12 及以下的手册中都没有的 `INITPTR`、`ACU` 和 `RTNCODE-TYPE`。`MF` 和 `MFLEVEL` 是 `LANGLEVEL` 的旧名字，仍然可以使用。

`LANGLEVEL`（Visual COBOL 11.0 的 HRCDRHCDIR4E）列出了各级别的产品：

| 级别 | 产品 |
| --- | --- |
| 12 | Net Express 4.0 至 5.1 和 Server Express 4.0 至 5.1 |
| 13 至 18 | Net Express 5.1 WS2 至 Visual COBOL 和 Enterprise Developer 2.2 Update 2 |
| 19 | 它们的 3.0 和 4.0 |
| 20 | 5.0 |
| 21 | 6.0 和 7.0 |
| 22 | 8.0 和 9.0 |
| 23 | 10.0 |
| 24 | 11.0 |

各级别所用的手册：

- 级别 12 及以下用 Object COBOL 4.1 和 Server Express 1.0、2.0、2.2 SP1、4.0 SP2 的指令手册（cyadir，按每个指令的标题，共 317 个名字）。
- 级别 16 至 19 用 amc.rocketsoftware.co.jp 上的指令列表（HRCDRHCDIR0W）：16 用 Enterprise Developer 2.1 和 2.2 的，17 用 2.2 Update 1 的，18 用 2.2 Update 2 和 2.3 的，19 用 Visual COBOL 和 Enterprise Developer 3.0、4.0 的。
  - 这些列表漏掉了一些指令，例如 2.2 Update 1 及以前的所有 IL 指令和 4.0 的 `DISPSIGN`（12.0 的 Cumulative Changes 第 63 页说它是 4.0 新增的，所以 3.0 没有），所以如果某个指令自己的页面（其在 Visual COBOL 11.0 中的 ID）在其中某个产品的站点上存在，它也算作该级别的指令；有这种 ID 的 101 个指令都这样查过。
  - 如果更改列表（Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0）说某个指令是在晚于有列表的那个产品中新增的，就从那个产品算起：`NATIONAL`、`COMMAND-LINE-LINKAGE` 和 `EBC-COL-SEQ` 从级别 18 的 2.3 Update 2 起（第 72 页）。
  - 因此 `ILPARAMS` 在 16 被拒绝、在 17 不被拒绝，`EOF-1A` 在 17 被拒绝、在 18 不被拒绝，`DISPSIGN` 在 18 被拒绝、在 19 不被拒绝；级别 12 及以下手册中的 `TRUNCALLNAME` 在 2.1 至 2.3 的列表中有，在 3.0 和 4.0 的列表中没有。
- 级别 20 至 24 用这些版本的 Visual COBOL 和 Enterprise Developer 的目录（`mf-toc.html`），级别 24 还用其指令页面。级别 24 和不带级别时，指令就是这些页面上的，页面本身说明哪些不支持。
- 级别 13 至 15（Net Express 5.1 WS2 至 6.0 SP1、Visual COBOL R1）的指令列表这里没有：这里的 Net Express 3.0 至 6.0 和 Server Express 4.0 至 6.0 的手册中都没有，只有级别 12 的 Server Express 4.0 SP2 有（查找记录见 [evidence.md](../../evidence/micro-focus.md#mf-directives-13-15)）。所以这三个级别的指令是从两头推定的：如果级别 12 及以下的手册和级别 16 的列表都有某个指令，就认为它存在，否则拒绝，拒绝理由中写明这是推定。
- `DIALECT` 等所设置的指令不这样检查，因为它们的列表取自 11.0 的页面。

`FLAGCD` 与 `FLAG` 一起使用时，标记与该方言冲突的指令。它就是这样一个级别 12 及以下的指令：

- Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的指令手册（cyadir）中有它，Server Express 4.0 SP2 的也有（Rocket 镜像上日文手册的 cyadir）。在这些级别它不起作用，除非它和 `FLAG` 一起把这些标记变成错误：严重度为 `S` 或 `E`，或不带严重度而 `FLAGAS"S"` 或 `"E"`。这种情况会被拒绝，因为页面没有列出哪些设定冲突。
- Visual COBOL 和 Enterprise Developer 5.0 至 11.0 的目录以及 11.0 指令的 430 页（HRCDRHCDIR01）中都没有它，所以级别 20 及以上和不带级别时会被拒绝。
- Enterprise Developer 2.1 和 2.2 的指令列表（HRCDRHCDIR0W）中有它，2.2 Update 1 至 4.0 的没有：所以在级别 16，以及被认为具有 12 和 16 共有指令的 13 至 15，它按级别 12 处理，在 17 至 19 则被拒绝。

## Micro Focus 的其他指令

用于查找源文件和副本、只产生警告，或用于这里没有实现的预编译器和文件的指令（Visual COBOL 11.0 的各页）：

- `COPYSEARCH` 取 `"MF"`、`"RM"` 或 `"RM-EXPANDED"` 决定先在哪个文件夹查找副本（见"副本在哪里查找"）。
- `OSEXT` 不起作用，因为源文件以全名给出；`SHOWPERFORMOVERLAP` 只产生警告 COBCH1663 和 COBCH1664，同样不起作用。
- `LIBRARIAN` 和 `PANVALET` 两个级别都接受；`-INC` 和 `++INCLUDE` 在所在位置包含其文件，与不带 `REPLACING` 的 `COPY` 相同（HRLHLHCOMP0G 至 0I；HRCDRHCDIR8W、HRCDRHCDIR93）：
  - 级别 `"2"`（默认）包含文件；级别 `"1"` 在任何情况下都忽略该语句，不给消息；
  - 文件没有被包含时，`check` 和 `run` 拒绝该程序，与缺少副本的 `COPY` 相同：没有其指令（Micro Focus 不识别它并报错，HRCDRHCDIR8W、93）、找不到文件、关键字不是大写、没有名称、包含自身，以及下面的情况；
  - 名称是关键字后的词；该行其余部分是注释；
  - `TRUNCINC` 截断 `++INCLUDE` 的名称，默认截到 10 个字符；8 到 255 以外的值被拒绝（HRCDRHCDIRCC）；它只能在 COBOL 代码第一行之前设定（“$SET: Initial”，Visual COBOL 12.0 的 BRiMJM_KwBhc0QKOTiep9A、lEF4ca4sYyeWktZC6C4gow），因此之后的 `$SET TRUNCINC` 或 `NOTRUNCINC` 被拒绝；带扩展名且更长的名称不包含，因为页面没有说明扩展名是否也被截断；
  - 在默认的 `INC-FORMAT"PC"` 下，名称中的句点给出扩展名，不再尝试 `COPYEXT`；在 `INC-FORMAT"MAINFRAME"` 下不包含任何文件，因为其页面没有说明 superset.subset 名称对应哪个文件（GUID-EDF17D22）；
  - `++INCLUDE` 按语言参考在第 8 列接受（HRLHLHCOMP0I；Visual COBOL 12.0 的 HETE0En8QamYlmViTKEfDA）；`PANVALET` 的页面说在 A 区或 B 区（HRCDRHCDIR93；12.0 的 J4cMXaAKOg3eOwXUuYa1dg），因此注释行中或程序文本行首的其他列的 `++INCLUDE` 不包含，消息列出这两个页面；在 `PANVALET"1"` 下注释行不给消息；自由格式中页面没有规定，任何列都被拒绝（见 [evidence.md](../../evidence/micro-focus.md#micro-focus-include-column)）；在其他地方它不是指令；
  - 在默认的 `PANVALET-INCLUDES-IN-COMMENTS` 下，注释行中从第 8 列开始的 `++INCLUDE` 也执行（GUID-5E14B067）；
  - `PANVALET` 与 `LIBRARIAN` 同时指定时，给出程序与大型机不兼容的警告（HRCDRHCDIR93）。
- 由源文件之外给出的 `PREPROCESS(BASIS)` 开启 BASIS 机制，由预处理完成：该文件是编辑控制文件，其中的 `INSERT` 和 `DELETE` 编辑首行所指的主题程序（HRLHLHCOMP0C 至 0F；Visual COBOL 12.0 的 VXx5lDb2L5_aJr7hhpO9UQ）。在 `$SET` 中它被拒绝，因为 BASIS 语句必须是第一行（HRLHLHCOMP0D）；没有它时不接受 `BASIS`、`INSERT` 和 `DELETE`；5.0 之前它是点 `UDI069`。规则和其他点见 [input](../../using/input/README.md#the-basis-mechanism)。
- `DB2`（把 EXEC SQL 变为 DB2 LUW 的调用）、`PCOMP`（以用户程序作为预编译器）、`XMLGEN`（为 XML Extensions 生成 XML 模型文件）、`HOSTRW`（报表编写器的文件带 ASA 字符）、`EXECSQL-FLAG`（按 DB2 预处理器或协处理器检查 EXEC 语句）和 `ACUOPT`（ACUCOBOL-GT 编译器的选项）以相应理由拒绝；它们的默认值 `NODB2`、`NOXMLGEN`、`NOHOSTRW` 和 `NOEXECSQL-FLAG` 被接受。

有 `IGNOREEXEC` 时，过程部的 EXEC 语句是注释（Visual COBOL 11.0 的 GUID-BD48A3B0）：无论这个指令来自源文件之外还是来自 `$SET`，解析器都把它们从树中去掉，直到 `NOIGNOREEXEC`。数据部的 EXEC 语句保留。与其他对整个源文件有效的指令一样，它出现在第一个程序开始之后会被拒绝。

`SOURCETABSTOP"n"`（HRCDRHCDIRCE）取 1 到 255，可以来自源文件之外，也可以在第一个程序之前的 `$SET` 中；它把每个制表符用空格填充到下一个制表位，制表位从第一列起每 n 列一个。默认是 `"8"`，即命令行的默认值（IDE 为 `"4"`）。

- 这在读入各行时、在指令和各区域之前完成，取代项目设置的制表符长度和制表位：制表位决定固定格式和可变格式的各个区域，字面量中的制表符也变成空格。
- 制表位和列一样按 `--encoding` 的字节计，所以制表符前一个两字节的字符占到制表位为止的两列（[input.md](../../using/input/README.md#源程序的编码)、[evidence.md](../../evidence/micro-focus.md#mf-tab-stops-in-bytes)）。
  - 证据是间接的（◐）：该页只说“下一个指定的制表位”，制表符在划分区域之前展开（GUID-66D06BD6），而列是字节（HRCDRHCDIRCH、HRLHLHINTR01U999）。
  - 测试：`tab_stops_count_bytes_of_the_encoding`（apps/cobaltite-cli/tests/input.rs），`tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce`（crates/cobaltite-core）。
- `ALPHA-LIT-CONT"margin"` 给续行字面量补的空格也按同样的列计算：从该行最后一个字符之后的列起，到第 72 列为止。
  - 测试：`literals_continued_after_tabs_hrcdrhcdirce`（crates/cobaltite-interp/tests/micro_focus.rs），`columns_past_the_end_of_the_line_hrcdrhcdirce`（crates/cobaltite-core）。
- `NO-SOURCETABSTOP` 时制表符不被填充：它占一列，在字面量中保留为 x"09"，这正是该页所说的用途。
- 指定 `--dialect MF` 时，与 `SOURCETABSTOP` 的制表位不同的 `--tab-length`（给出 `SOURCETABSTOP"4"` 时显式的 8 也算）和任何 `--tab-stops` 在所有命令中都被拒绝，而不是不起作用地被忽略。
- 项目以及桌面应用和语言服务器的设置也一样：语法为 Micro Focus 的语法时（`dialect = "mf"`，除非 `syntax` 或规则指定了其他语法），`cobaltite.toml` 中未设置的 `tab-length` 取 `SOURCETABSTOP` 的值（`NO-SOURCETABSTOP` 时为 1），因此列的显示与读取一致；设置为其他值的 `tab-length`（override 中的也算）和任何 `tab-stops` 都被拒绝，设置中与之不同的制表符宽度或制表位也被拒绝。
- `cobaltite detect` 用同样的制表位读入（[dialect-versions.md](../dialect-versions.md#detect-如何判定)）。它不再另外尝试每 4 列一个的制表位（那只是 IDE 的默认值），以免命令行构建不会得到的读法决定方言。
- 该页的日文说 `NO-SOURCETABSTOP` 会插入空格，这与该用途相悖；Visual COBOL 8.0 的该页也这样写，更早的手册（Net Express 3.0 到 4.0、Server Express 2.0 和 4.0 SP2、Object COBOL 4.1）没有这个指令。

`ALPHA-LIT-CONT"margin"` 是默认值：续行的字面量保留到第 72 列为止的空格，与标准相同。`ALPHA-LIT-CONT"CR"` 时，字面量在行末结束，只含该行上实际有的空格（Visual COBOL 11.0 的 GUID-134D0D5E：“模拟其他编译器，例如富士通的”）。

- 两者都可以出现在 `$SET` 的任何位置，也可以来自源文件之外。
- 固定格式中，若被续行在第 72 列之后还有文本，`"CR"` 时会被拒绝，因为该页没有说明此时字面量是否一直延续到行末；Visual COBOL 8.0 和 9.0 的英文页以及 NetCOBOL 12.2 的语言参考（1.5.8）也没有更多说明。

默认的 `BINLIT"NUMERIC"` 和 `BINLIT"BOOLEAN"`（GUID-9B910ADC）从指令处起决定 `b""` 字面量是数还是布尔值。`PICTURE 1` 的数据项从其描述起设置 `BOOLEAN`，写在 `PICTURE` 之前的 `VALUE` 也包括在内。作为数时，其值是二进制的值（`b"101"` 是 5），可以用在能写数字字面量的任何位置，最多 64 位；位数有影响的地方（如 `DISPLAY` 或 `MOVE` 到 `PIC X`）以及位数更多时，由 `UDI083` 拒绝（[指南](../../using/directives.md#二进制字面量与-binlit)）。作为布尔值时可以与位数据项一起使用（[注 ²³](README.md)），也可以 `MOVE` 到字母数字项。数据项所设置的值在同一源文件的下一个程序中是否仍然有效，没有说明，因此在那里这些字面量又是数。测试：`binlit_guid_9b910adc`、`a_number_where_one_is_taken_guid_9b910adc`、`a_number_whose_size_counts_guid_9b910adc`，以及用例 MDR-533 至 MDR-538。

默认的 `CURRENT-DATE"MMDDYY"` 和 `CURRENT-DATE"DDMMYY"`（HRCDRHCDIR2C）从指令处起决定特殊寄存器 `CURRENT-DATE` 的形式是 `MM/DD/YY` 还是 `DD/MM/YY`。该寄存器只能作为 `MOVE` 的发送项（HRLHLHCLANU020）。Server Express 2.0 和 2.2 的默认值 `"MMDDYYYY"` 以及 `"DDMMYYYY"` 在那里以及 4.0 至 5.1 中被接受，但该 `MOVE` 由 `UDI082` 拒绝（[指南](../../using/directives.md#特殊寄存器-current-date)）。测试：用例 MDR-549 至 MDR-555、`current_date_elsewhere_hrlhlhclanu020`、`current_date_with_long_years_hrcdrhcdir2c`。

`SOURCE-ENCODING`（GUID-8D8BB85B）和 `RUNTIME-ENCODING`（GUID-12D27CD2）：源文件按项目或 `--encoding` 的设定读取，带 UTF-8 字节顺序标记的文件用 UTF-8 读取（[input.md](../../using/input/README.md#byte-order-mark)），而字母数字数据按这两个指令所定的源文件编码来编码：

- 默认是 `ANSI`（2.1 到 2.3 Update 1、`MF:LEVEL-16` 和 `MF:LEVEL-17` 为 `OEM`：这些版本的 GUID-8D8BB85B；测试 `source_encoding_default_until_2_3_update_1_guid_8d8bb85b`）；有字节顺序标记时是 UTF（读取时会去掉它；`run` 等命令会在文件中检查它，语言服务器不知道它）；给出 `RUNTIME-ENCODING` 时按它的值，任何 UTF 都对应 UTF-8。
- 两者相同时，字面量的字节就是文件中的字节。
- 两者不同，或者不知道源文件的编码时，字母数字字面量中的非 ASCII 字符会被拒绝，因为这里不知道转换所涉及的系统代码页 `ANSI` 和 `OEM`；ASCII 在所有这些编码中都相同。
- `SOURCE-ENCODING` 接受 `ANSI`、`OEM`、`UTF8` 和 `UTF16`，出现在 `$SET` 中会被拒绝，因为它的页面不允许；`RUNTIME-ENCODING` 接受 `ANSI`、`OEM` 和 `UTF8`，须在第一个程序之前。

## 关于 Micro Focus 的 FLAG 的补充

手册正文中带图标的规则，凡是许可了语法能看到的语法的，现在也加了标记（`tools/mf-manuals/texticon-candidates.sh` 从 `reference/micro-focus/boxes/texticons.txt` 中挑出它们，`tools/mf-manuals/texticon-review.tsv` 记录了判断）：在 439 个许可或禁止某事、且缺少 FLAG 某个方言的句子中，保留了 34 个。只对 ANS85 禁止某事的句子，使之成为 ANS85、ANS85 所代表的 VS COBOL II 以及所有含 ANS85 的 FLAG 方言的限制，因此只有 MF 有它，或者许可它的句子所带的方言有它。现在会报告的是：

- 代替 `THAN` 的 `THEN`（`OSVS`、`MF`；在 `START` 中只有 `MF`，HRLHLHPDF60A、HRLHLHPDFC05）。
- `= TO`、`> THAN` 和 `< THAN`（`OSVS`）。
- 与 `END-IF` 或 `END-SEARCH` 同用的 `NEXT SENTENCE`（`VSC2`、`MF`；HRLHLHPDF90A、HRLHLHPDFC01）。
- 带部分引用的 `STRING` 接收项（`MF`、`OS390`；HRLHLHPDFC07）。
- `CORRESPONDING` 中的部分引用（不是 ANS85，HRLHLHPDF60U）。
- 两个无条件语句之间的 `THEN` 或 `AND`（`OSVS`，HRLHLHCPRO01U），语法现在把它当作连接词，而不是跳过。
- 同一序列中 `STOP RUN` 之后的语句（`OSVS`、`VSC2`、`MF`；HRLHLHPDFC06）。
- 书写格式 1 中的 `VALUES`（`OSVS`，HRLHLHPDF40R）。
- 在其他子句之后的 `REDEFINES`（`MF`）和对象带限定的 `REDEFINES`（`OSVS`；HRLHLHPDF40K）。
- `X` 字面量（`VSC2`、`MF`）、`Z` 和 `H` 字面量（`MF`）以及连接的字面量（`ISO2002`、`MF`、`XOPEN`；HRLHLHCLANU01）。
- 标识部段落名和程序名之后省略的句点，以及 `I-O-CONTROL` 每个子句之后的句点（`OSVS`、`VSC2`；HRLHLHPDFX01、HRLHLHPDF20A）。
- 作为程序名的字面量（`OSVS`、`VSC2`、`MF`；HRLHLHPDFX02）。
- 与 `END-OF-PAGE` 同用的 `ADVANCING PAGE`（不是 ANS85，HRLHLHPDFC0E）。
- 省略环境部标题（`MF`，HRLHLHPDF201）。

其他句子不加标记：

- 它们不涉及语法能看到的语法（操作数的类别、节或层号之类的上下文、程序运行时做什么、说明）。
- 或者是数量（下标、限定词、`AFTER` 短语、`PICTURE` 的字符数）。
- 或者在字面量或 `PICTURE` 字符串的字符里（整数的符号、奇数个十六进制数字、货币符号），或者在列表指令里（不带句点的 `SKIP1`，它们在解析前就被取出）。
- 或者已经按其框加了标记（省略的部和标题、正负条件中的 `ZEROS`、`CALL` 的 `GIVING` 和 `OMITTED`）。

按图标，`FLAG"ISO2002"` 会报告 `X` 字面量，尽管 2002 年标准有它：关于它的唯一句子带 `VSC2` 和 `MF`。

语法本身分辨不出的，根据程序的其余部分来判断：

- `READ` 和 `START` 中的分键（`RECORD KEY IS K = A B` 的 `K`；READ 格式 5、START 格式 2）。
- 作为 `CALL` 所调用程序的过程指针（GUID-53ED6D97）。
- 下标中索引名的 `+` 或 `-` 之后的数据名，78 级常量不算（HRLHLHCLANU045F002）。
- 在 `FLAG"VSC2"` 加 `VSC2"3"` 或 `"4"`（默认）时，对非相对、非索引、非行顺序文件的 `WRITE` 中的 `NOT INVALID KEY` 和 `END-WRITE`，只有格式 3 才有它们（HRLHLHPDFC33IMG；格式 4 对所有方言都有）。
- 省略头部的过程部（HRLHLHPDF602IMG）在其前一个词处报告；它只在程序的其他部分之后才被识别，一直到程序末尾，并且在固定格式和可变格式中只从 A 区的词（段名、节名或 `DECLARATIVES`）开始；因此只有语句（如副本文件中）不构成程序，前面的部无法接受的内容也不会被当作过程部来尝试。
- 程序名之后的注释项，如 `PROGRAM-ID. P. THIS IS A COMMENT.`（HRLHLHPDFX05IMG；指令 `PROGID-COMMENT`，HRCDRHCDIR94），在其第一个词处报告；它从 B 区开始，第一个词不是 `IS`、`AS` 或属性词，在自由格式中到行尾结束，或者到开始另一个段或部的词之前（自由格式没有 A 区），其他格式中到下一个 A 区的词之前结束（Net Express 3.1，lrpdfx），因此其后 A 区的 `REPLACE OFF.` 仍是语句。没有 `PROGID-COMMENT` 时，那里的头不是注释（[什么都不执行的源程序](../../using/source-units.md#a-header-behind-the-program-name-or-in-a-comment)）；它写在 B 区时，自己会被报告，因为“可以从 B 区开始”带有图标 `ISO2002` 和 `MF`（HRLHLHCPRO01U984）。
- 功能名为 `C01` 到 `C12`（HRLHLHPDF205）。
- 作为下标的算术表达式（如 `T(I * 2)`）会被报告：使用这些 `FLAG` 时无法定义函数（`REPOSITORY` 段落、原型和定义都会被报告），所以名字后面跟括号而没有 `FUNCTION` 的就是表（HRLHLHCLANU045F004）。
- `NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C` 和 `TEST-NUMVAL-F` 与 `ABS` 一样会被报告：它们的语法图没有框，但页面开头有 `ISO2002`、`ENT` 和 `MF` 图标（Visual COBOL 和 Enterprise Developer 6.0 至 11.0 的 GUID-5166B535、BDDC067E、3BEA678D、65449310）。
- 报表文件描述的 `LABEL` 子句中的数据名在 `VSC2` 下会被报告，因为它们的框只有 `OSVS` 图标（HRLHLHRWRI01IMG，这里全部 18 个版本都相同）。

使用 `FLAG"VSC2"` 时，`VSC2` 的级别会起作用（HRCDRHCDIR76；Object COBOL 4.1 的 cyadir）：

- 级别 1 下，没有条件短语的语句中的显式范围终止符会被报告，例如没有 `ON SIZE ERROR` 的 `END-ADD`；级别 1 和 2 下还会报告 `NOT` 短语、`CLASS` 和 `SYMBOLIC CHARACTERS`，级别 1 下还有 `EVALUATE` 的 `ALSO`。
- `END-IF`、`END-EVALUATE`、`END-PERFORM` 和 `END-SEARCH` 在所有级别下都保留：这些语句带的是条件表达式（Net Express 3.1 的 lrglos），不是条件短语（其示例为 `AT END` 和 `ON SIZE ERROR`），而且 `IF` 的语法图中 `END-IF` 带有 `VSC2` 图标。
- 级别 4 与级别 3 相同：Object COBOL 4.1 和 Server Express 1.0 的该页面如此说明，保留字表中两者的词也相同。英文页面（Reuze 6.0d，以及在网上搜索 `VSC2` 的级别时找到的一个 DOS 版 COBOL 的帮助）对各级别的说明相同。

- [哪些选项改变程序的行为](option-effects.md)
