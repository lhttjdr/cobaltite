# 方言的版本：工作原理及来源

本文是英文版 [`docs/dialects/dialect-versions.md`](../../dialects/dialect-versions.md) 的翻译，以英文版为准；译自提交 `78f4056`。

方言的版本在代码中如何实现，以及其规则的来源。

相关：[compatibility](compatibility/README.md) · [dialect-history](dialect-history.md) · [syntax-diagrams](syntax-diagrams.md) · [文档目录](../README.md#文档目录)

面向从事这部分工作的人。可以选择哪些版本见 [README](../../../README.zh.md#版本)，支持哪些内容见 [compatibility.md](compatibility/README.md)。各版本的发布时间见 [dialect-history.md](dialect-history.md)。

## 在代码中

- `crates/cobaltite-rules/releases/*.toml`：各方言的版本，从最旧的开始，以及每个版本的前一版本；对 Micro Focus 还有级别、保留字表和产品名（见 [semantic-rules](../execution/semantic-rules.md#编译器的发行版)）。没有版本时，名字表示最新版本。
- `crates/cobaltite-grammars/src/dialects.rs`：各方言。
- `crates/cobaltite-grammars/kg/Cobol.kg`：规则某部分之前的标记，例如 `%only(MF GC)`、`%except(ISO<2002)`、`%only(IBM>=6.1)`。比较符之后的版本必须是这些文件中的一个，或 Micro Focus 的一个级别。
  - `OSVS`、`DOSVS` 和 `VSC2<3` 是带有该指令的 Micro Focus，该指令保留 IBM 旧编译器的词；这样的语法只在有该指令时才存在，在 `%except(MF OSVS)` 中也是如此。
  - 这些指令只保留词（HRLHLHNOTN），所以手册中标为 `OSVS` 但不需要这些词中任何一个的语法是 `%only(MF)`，例如 `= TO`、`> THAN`、`A (= B OR > C)`，以及没有句点的节头和段落头。
  - `$SET` 把 `VSC2(2)` 读作 `VSC2"2"`，因为括号可以代替引号（HRCDRHCDIR0X）。
- `crates/cobaltite-grammars/words/MF-OSVS.txt`、`MF-DOSVS.txt`、`MF-VSC2.txt`、`MF-COBOL370.txt`、`MF-ENTCOBOL.txt`、`MF-MVS.txt`、`MF-OS390.txt`、`MF-SAA.txt`、`MF-ISO2002.txt`、`MF-BS2000.txt`、`MF-XOPEN.txt`、`MF-MS.txt`：这些指令所保留的词，来自 Visual COBOL 8.0 的表（`WORD 1 2` 表示 VSC2、COBOL370、SAA 和 MS 的级别；`RETURNING` 的 `C370,(2)` 在所有版本中都读作 `C370(2)`）。该表的 `DG` 列不采用，因为 `DG` 不保留任何词（见 compatibility.md）。
  - `MF-ANS85.txt` 和 `MF-ANS74.txt` 是该表的 `85` 列（指令 ANS85）和 `74` 列（无指令）。它们在每个级别都算数，因为级别（`MF"n"`）只改变 Micro Focus 自身的词（HRCDRHCDIR4E），而 ANS85 默认打开（HRCDRHCDIR18）：所以 `words/mf` 中自级别 7 起才有的 `BINARY` 从级别 1 起就是保留的。在级别 22，`words/mf` 包含它们全部。
  - 使用 `NOMF`（`DIALECT"OSVS"`、`"DOSVS"`、`"VSC21"` 到 `"VSC24"` 和 `"ANS85"` 会设置它）时，只有它们算数。
  - 使用 `NOMF` 或 `NOANS85` 时，严格模式会报告不再保留的关键字，因为需要某个词的语法只在该词被保留的地方才存在。`EXEC ... END-EXEC` 中不报告：其中的文本在 `END-EXEC` 之前可以是任何内容，交给预处理器或其他组件（HRLHLHPDF905）。
  - 这些指令由 `$SET` 和 `DIALECT` 设定，需要其保留字的语法随之变化（`crates/cobaltite-grammars/src/dialects.rs` 中的 `WordDirectives`；测试为 `crates/cobaltite-parser/tests/dialects.rs` 中的 `micro_focus_has_these_with_the_words_of_ibm`、`micro_focus_without_its_own_words` 和 `notes_of_os_vs_cobol`）。
  - 所有这些文件都略去了 SQL 类型的名字 `CHAR-VARYING`；`words/mf` 与其他 SQL 类型名一起只保留它到 5.0 为止（见下文）。
  - 要重新生成它们，取 `HRLHLHARES01U005.html` 第一个表的各行：第一个单元格是词（去掉 `[EVALUATE]` 的 `[ ]` 和 `1. SELF` 的编号），然后是列 MF、74、85、I2、XO、SAA、OS、DVS、VS、C370、MVS、RM、MS、DG、BS、OS390、ENT、MGD 和 ACU；`...` 是空单元格。
  - `FILE-LIMIT`、`TRACK-AREA`、`TRACK-LIMIT`、`ACTUAL KEY` 和 `TOTALING` 由 `OSVS` 保留，但 Micro Focus 的手册都没有使用它们的语法，所以文法不对 Micro Focus 提供它们：
    - 从 Object COBOL 4.1 到 Visual COBOL 和 Enterprise Developer 11.0，这些词只出现在保留字表中（lrares、HRLHLHARES01U005），`ACTUAL` 只出现在 `ACTUAL-PARAMS` 中；
    - Object COBOL 4.1 的 prlimi 说不支持 `NOMINAL KEY`。
- `crates/cobaltite-grammars/words/MF-WINDOW1.txt`：`PREPROCESS"window1"` 为 ACUCOBOL-GT 的窗口语法保留的词（Visual COBOL 11.0 的 BKUIUIWNSYS004）；在 `ENDP` 之前把 COLOR 交给该预处理器时，COLOR 也被保留。该语法标记为 `WINDOW1`，Micro Focus 只有在设置该指令时才有它。
- `PREXML`：Micro Focus 的 XML 语法（`ORGANIZATION IS XML`、`XD`、`COUNT IN`、`NAMESPACE`、`PROCESSING-INSTRUCTION`、`IS ATTRIBUTE`、`DOCUMENT-TYPE`、`CHECK VALIDITY` 以及 `ASSIGN` 的流）的标记，Micro Focus 只有在设置 `PREPROCESS(PREXML)` 时才有这些语法（BKDIDIXMLOS002、HRLHLHXMLS16）；没有该指令时，严格模式会报告这些语法。
  - `DELETE`、`REWRITE`、`START` 和 `WRITE` 的 `KEY` 短语没有标记，因为 JVM COBOL 的字典也有 `KEY`。
  - 没有页面列出该预处理器保留的词。
- OS/VS COBOL 的 NOTE（HRLHLHPDFA05、Object COBOL 4.1 的 lrpdfa），在 `OSVS`、`DOSVS` 或 `VSC2` 1、2 保留它时，以及 Fujitsu：它到句点为止的文本是注释，在固定格式中由它开始的段落也是注释。
  - 该文本中的引号不开始字面量，对 `COPY` 和 `REPLACE` 也是如此：`NOTE DON'T. COPY A.` 会复制 `A`。
  - 在自由格式中，由于没有 A 区，它只注释到句点为止，作为段落的第一个句子时也是如此：没有手册说明自由格式中的 NOTE（Net Express 3.0 至 4.0、Server Express 2.0 和 Object COBOL 4.1 的 lrintr 中“Free Format”一节只说不区分 A 区和 B 区）。
  - 其文本先被切分成记号，所以为此必须给出源程序的方言。
  - 这只发生在过程部中，或在任何部之前（如副本文件中）：在其他地方 NOTE 是名称，如 `CLASS NOTE IS 'A'`，在 NOTE 被保留时由严格模式报告。
- `crates/cobaltite-grammars/words/*.txt`：保留字。`WORD 6.1` 表示自该版本起保留，`WORD 12 21` 表示从 12 起到 21 之前保留，`WORD` 表示在所有版本中保留。ISO 每个标准一个文件。
- `crates/cobaltite-parser/tests/dialects.rs`：测试，例如 `versions_of_compilers`。
- 项目：`dialect` 选择记录布局，`syntax` 在严格模式的方言不同时选择严格模式的方言。
- 版本的存储规则：只有在已知内置存储规则在该版本成立时（`releases/*.toml` 的 `checked`），版本才沿用其方言的存储规则。其他版本一律被 `layout`、`run` 和 `rules` 拒绝，命令行和项目（`dialect` 加 `syntax`）都一样，消息会指明 `--rules` 或 `rules`；`check` 则继续使用该方言的规则。
  - 已知：`MF:VC-11.0` 和 `IBM:6.4`，即 MF.toml 和 IBM.toml 所引用手册的版本；存储相关页面与 11.0 相同的 `MF:VC-12.0`（[注 6](compatibility-notes/README.md#note-6)）；`FUJITSU:10.2`，因为 FUJITSU.toml 依据 V10.2 的 COBOL文法書（B1WD-1361-03Z0：1.3.5、5.4.12、5.4.15；BINARY 为 2、4、8 字节，INDEX 和 POINTER 为 4 字节，SYNCHRONIZED 对齐到 2 和 4 字节）；`MF:VC-2.1`、`MF:VC-2.2`、`MF:VC-2.2-U1`、`MF:VC-2.2-U2`、`MF:VC-2.3`、`MF:VC-2.3-U1`、`MF:VC-2.3-U2`（以及代表它们的级别 16 到 18），其存储相关页面与 MF.toml 一致（见下面第一张表）；`MF:VC-8.0`、`MF:VC-9.0`、`MF:VC-10.0`（以及代表 9.0 和 10.0 的级别 22 和 23），其存储相关页面的内容相同（见下面第二张表）。
  - 未知：Micro Focus 的其他级别（2.1 之前、3.0 到 7.0）、6.4 之前的 IBM、V10.2 之后的 Fujitsu。从 4.0 起 USAGE BINARY 可指定字节数（HRLHLHPDF40Q），说明方言的布局会随版本变化。
  - `cobaltite.toml` 中的 `dialect = "MF:VC-2.3-U2"` 等同于 `dialect = "mf"` 加 `syntax = "MF:VC-2.3-U2"`；`ibm:` 和 `fujitsu:` 同理。
  - 已知版本特有的差异写在 `rules/MF.toml` 和 `rules/MF-run.toml` 的 `since` 中，例如 Net Express 的截断表，以及到 2.2 Update 1 为止没有 `INTLEVEL"4"` 时二进制项最多 18 位（[依据](../evidence/micro-focus.md#mf-long-binaries)）。
  - 在这样的版本下，`check` 对每个文件警告一次（`check.dialect.storage-unchecked`，种类 `uncertain`），并继续使用该方言的规则。`layout` 不接受 `--project`。
  - 在这样的版本下，语言服务器和桌面应用程序不显示偏移量和长度。名字、子句和记录的各行保留；文件有一条警告说明原因。
    - 数据项的悬停提示写 "Offset and length not shown" 并附上原因。
    - 桌面应用程序的检查器和布局表显示原因，而不是字节。
    - 测试：`storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q`（backend）、`hover_withholds_layouts_where_the_storage_rules_are_not_known_hrlhlhpdf40q`（语言服务器），各在规则未知的 `MF:VC-3.0` 以及规则已知的 `MF:VC-8.0` 到 `MF:VC-11.0` 下。
  - 索引工具读取的 `analyze` 图导出在这样的版本下也不写偏移、长度和组的大小；每个 `Program` 以 `storage_unknown` 给出原因，每个 `DataItem` 带 `unknown: ["storage-rules"]`（[图导出](../ai/graph-export/README.md#存储规则未知)）。测试：`apps/cobaltite-cli/tests/graph.rs` 的 `storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q`，在规则未知的 `MF:VC-3.0` 以及规则已知的 `MF:VC-8.0` 到 `MF:VC-11.0` 下。

Micro Focus 2.1 到 2.3 Update 2 的存储相关页面（各版本的日文 Enterprise Developer 手册，以及 Visual COBOL 2.3 Update 2）。每页在这七个版本中说法相同，且与 MF.toml 一致：

| 页面 | 内容 | 规则 |
| --- | --- | --- |
| HRCDRHCDIR61 | 默认 SIGN"ASCII"；从 2.3 Update 1 起默认还包括 SIGN"TRAILING" | `storage.embedded-sign`、`storage.default-sign` |
| HRLHLHCLANU933 | 没有 SIGN 子句的带符号项，符号在末位数字中 | `storage.default-sign` |
| HRCDRHCDIR1T | 默认 CHARSET"ASCII" | `storage.charset` |
| HRCDRHCDIR83 | 默认 NOMFSYNC | `storage.sync` |
| HRLHLHPDF40N | 没有 IBMCOMP 时 SYNCHRONIZED 仅作说明 | `storage.sync` |
| HRLHLHCLANU935 | COMP 的字节存储大小：最多 38 位数字占 1 到 16 字节，各版本表格相同 | `storage.binary`、`storage.comp-5` |
| HRLHLHPDF40Q | 对象引用占 4 字节；COMP-X 为 1 到 8 字节，对应 2、4、7、9、12、14、16、18 位数字；没有指定字节数的 USAGE BINARY | `storage.usage.OBJECT-REFERENCE`、`storage.comp-x` |
| HRLHLHCLANU943、HRCDRHCDIR3T | COMP-5 和 COMP-X 最多 38 位数字或 X(16)；到 2.2 Update 1 为止需要 `INTLEVEL"4"`，否则为 18 位或 X(8)；从 2.2 Update 2 起 `INTLEVEL` 总是 7 | `storage.binary`、`storage.comp-5`、`storage.comp-x` |
| HRCDRHCDIR4N | 默认 NOODOSLIDE | `storage.after-variable-table`。从 5.0 起页面有关于布尔数据项的注释，见[效果](compatibility/option-effects.md) |
| HRLHLHEDBC0O | NCHAR 的图形字符串只含 N、B、/ 和 0；SYNCHRONIZED 被忽略 | `storage.usage.NCHAR` |

`storage.binary.given-bytes` 涉及指定字节数的 USAGE BINARY，2.x 没有这种写法。

Micro Focus 8.0、9.0 和 10.0 的存储相关页面：

| 版本 | 读过的页面 | 结论 |
| --- | --- | --- |
| 8.0、9.0 | HRCDRHCDIR61、HRCDRHCDIR1T、HRCDRHCDIR83、HRCDRHCDIR3T、HRLHLHPDF40N、HRLHLHPDF40Q、HRLHLHCLANU935、HRLHLHCLANU943、HRLHLHEDBC0O（日文） | 与 11.0 的文字相同 |
| 10.0 | 英文，来自 docs.rocketsoftware.com：SIGN `1U3j1G6nhak1523L~VSFDw`、CHARSET `8EGNbV3pZV81aLSsNi05VQ`、MFSYNC `_KVHXWchv22AT6vWyjAYeA`、SYNCHRONIZED `LB42amr2UjmCPsqZYCDhDw`、USAGE `orn0QZ4XgkL2ETAB_kfGIw`、Computer Memory Natural Boundaries `Db5HBKCaSkXQZ2eBDb04gA` | 与 12.0 的说法相同 |

10.0 的日文页面就是 8.0 和 9.0 的文件，因此不作为 10.0 的依据。

无论版本如何，一切都会被解析；版本只对严格模式有意义。只有在该方言的各版本有差异时，警告才指出版本。

语法包含所有方言的语法，所以一个词可能在一种方言中是关键字，在另一种中是名字：例如 IBM 的 `COLOR`。一个词在以下情况下被视为名字：

- 源程序在层号、`FD`、`SD`、`SELECT` 或 `INDEXED BY` 之后声明了它，并且
- 已知该方言不保留它。

此时，标记为其他方言的语法不能以这样的词开头。所以在没有同名数据项的源程序中，`WAIT` 仍是语句，严格模式会对它给出警告。拷贝簿只有在被展开时才算数。

## detect 如何判定

`cobaltite detect`（`crates/cobaltite-parser/src/detect.rs`）有三类证据，不带任何权重：

1. 排除方言或版本的：按语法中的标记，它们没有的语法，以及它们保留的名字。
2. 只有一种方言才有的：这样的语法、某些指令，以及 Visual COBOL 的项目文件（`.cblproj`、`.cobolProj`、`.project`），它们说明源程序用什么编译。
3. 提示，即在某个编译器中常见、但在其他编译器中也可能出现的：注释、库例程、计算机的名字，或 makefile、脚本或 JCL 中编译器的命令。

只有给出了文件夹时，项目文件和脚本才算数。按 `cobc --list-system`，GnuCOBOL 也有的例程是对两者的提示，其余的 `CBL_` 例程是对 Micro Focus 的提示。

源程序只用一种制表符长度读入；每 4 列一个的制表位只有在给出时才使用：那是 Micro Focus IDE 的默认值，而构建所用的命令行默认是 8（HRCDRHCDIRCE）。

- 未指定 `--dialect MF` 时：用 `--tab-length` 的，默认 8，以及 `--tab-stops`。使用 `--dialect GC` 时，制表符是[到制表位为止的空格](../using/other-results.md#gnucobol-字面量中的制表符)。
- 指定 `--dialect MF` 时：用源程序之外的指令中 `SOURCETABSTOP` 的，来源有 `cobol.dir`、`directives.mf`（从 9.0 起）、`$COBDIR/etc/cobopt` 和 `COBOPT`（仅 UNIX）以及 `--directives`，以最后一个为准；没有时为 `"8"`，`NO-SOURCETABSTOP` 时一个制表符占一列。
- 指定 `--dialect MF` 时，与 `SOURCETABSTOP` 不同的 `--tab-length`（给出 `SOURCETABSTOP"4"` 时显式的 8 也算）和任何 `--tab-stops` 都被拒绝，退出码为 2：Micro Focus 没有项目的制表符长度，只有 `SOURCETABSTOP`。`check`、`run` 和其他所有命令都同样拒绝，因为它们读 MF 源程序时用同样的制表位。

| 回答 | 何时 |
| --- | --- |
| 该方言 | 源程序中有某些内容只属于这种方言 |
| 很可能 | 其他方言都被排除，或者提示指向它 |
| 不明确 | 剩下多种方言，会将它们列出 |
| 通用 COBOL | 没有任何东西能区分编译器 |

一个文件夹得到一个回答，所以请给它一个项目。面向多种编译器的源程序集合没有正确的回答。

结果只与标记一样好：语法错误地限定于某一方言的内容会导致错误的方言。所以会列出所找到的内容，以及每项的第一个位置。

## 来源

我们拥有的这些资料见 [compatibility.md](compatibility/README.md#方言和版本) 中的表。


| 方言 | 来源 | 未说明的内容 |
| --- | --- | --- |
| ISO | 1985 年：其内部函数模块 ANSI X3.23a-1989，即 FIPS PUB 21-3（42 个函数，2.5 到 2.46 节）；2014 年：草案 CD 1.2（2009）及其变更列表，以及 FCD 1.0（2010，SC22 N4561），其保留字（8.9）和 87 个函数（第 15 章，15.7 到 15.93）与 CD 1.2 相同；GnuCOBOL 3.2 的 `-std=cobol85`、`2002`、`2014` | 2014 年的正式出版本：FCD 1.0 是公开文本中最新的。2023：只有一份已发布的新特性列表（COBOL コンソーシアム，2024），没有保留字、函数和指令（[证据](../evidence/README.md#versions-and-iso-t0015)） |
| IBM | Enterprise COBOL 语言参考 4.2、5.2、6.1 到 6.4，以及 6.4 的迁移指南 | 5.1 只有变更列表。PTF 增加的内容视为从其版本开始时就有 |
| Micro Focus | Object COBOL 4.1、Net Express 3.0、3.1、4.0、5.0 和 5.1 WrapPack 1、Server Express 2.0 和 4.0 SP2、Enterprise Developer 2.1 到 2.3、Enterprise Developer 2.3 Update 1，以及 Visual COBOL 和 Enterprise Developer 2.3 Update 2 和 3.0 到 11.0（日文版通过索引 `manuals.asp` 获得，[见下](#japanese-manuals-of-micro-focus)）的保留字表和上下文相关词表，带有每个词的 `MFLEVEL` 级别；发行说明 | 级别 1 到 9（HP MPE/iX 5.0 的 COBOL 3.2 的表除外）和 13 到 15（它们新增的词除外）的产品的表 |
| ACUCOBOL-GT | Reference Manual 8.1.3 | 函数，在另一本书中；保留字在附录 B（8.1.3、9.2.5、10.0、10.0.1、10.2）中，语法尚未遵循它；GnuCOBOL 3.2 的 `-std=acu` 知道其中一些词，但那不是证据 |
| RM/COBOL | Language Reference Manual 12 及其补充 12.14 | 无；即使只有 2.0 版本的选项才使其成为名字，它的词也是保留的 |
| Fujitsu | NetCOBOL V10.2 和 V10.5 的 COBOL文法書（B1WD-1361-03Z0、-06Z0），V11.0 到 V12.2 的 Language Reference（B1WD-3304-01ENZ0 到 -05ENZ0，B1WD-3477-01ENZ0 到 -04ENZ0），V12.2 的 COBOL文法書（B1WD-3442-06Z0，2020），Linux 版 V12 和 Windows 版 V13 的发行说明，Linux 版 V13 的软件说明书（J2UL-S566-01Z0） | V10.4 的保留字列表，以及 V13 新增的保留字（如果有的话）：V13 的 COBOL文法書只在产品 CD-ROM 上（J2UL-S566-01Z0，3.1；[证据](../evidence/README.md#netcobol-acu-hitachi-t0009)） |

#### 没有版本的方言

没有版本的方言，以及 `reference/` 中有关它们的资料（2026-12）：

- ILE COBOL：有 IBM i 7.3 和 V6R1（SC09-2539-06，2008）的 Language Reference；COBOL/400 V3R0M5 是 ILE 之前的编译器。这里 ILE COBOL 仍只有一个版本：V6R1 还没有用来标记版本。
  - V6R1 的附录 E（第 637 页）把 `COMP-5` 和 `COMPUTATIONAL-5` 标为不支持；7.3 把它们标为 IBM 扩展。
  - 7.3 的「What's New」（第 5-7 页）列出了 7.1、7.2 和 7.3 新增的内容。
  - V5R3 和 V5R4 在同一个 IBM 服务器上，V7R1 不在（[证据](../evidence/README.md#versions-and-iso-t0015)）。
- ACUCOBOL-GT：8.1.3 的 Reference Manual，以及 extend 9.0、9.1、9.2（含 9.2.1 至 9.2.5）、10.0（含 10.0.1）、10.1（含 10.1.1）和 10.2（含 10.2.1）的发行说明（`reference/acucobol/`）。按发行说明，各版本在语言上新增的内容（附 ECN 编号）：
  - 9.0：`DISPLAY ... UPON ENVIRONMENT-VALUE`（ECN-3984；8.1.3 只有 `UPON ENVIRONMENT-NAME`，即 `DISPLAY` 的格式 17）；`>>IMP MARGIN-R IS AFTER END OF RECORD` 和选项 `-Sl`（ECN-3892）；`$XFD` 中的续行和 `WHEN` 的复杂条件（ECN-3953、ECN-3973）；.NET 组件的内联 `DISPLAY`（ECN-3983）和 .NET 对象（ECN-4031）。
  - 9.1：程序末尾隐含 `EXIT PROGRAM`（ECN-4042）；对网格属性的 `INQUIRE`（ECN-4059）。
  - 9.2：属性 `FOREGROUND-RGB`、`BACKGROUND-RGB`、`ITEM-COLOR`、`SELECTION-COLOR`、`TRANSPARENT-COLOR` 和 `SORT-TYPES`（ECN-4218）；`LOCK MODE AUTOMATIC WITH LOCK ON RECORD WITH ROLLBACK` 可以解析，这是一个修正（ECN-4181）；只有 RM/COBOL 才有的非数值项的 `CALL ... RETURNING` 不再接受（ECN-4204）。9.2.1 至 9.2.5 只有修正。
  - 10.0：带排序序列的表的 `SORT`（ECN-4279）；属性 `AUTOFILL-*`（ECN-4341）；选项 `-Wu`（ECN-4348）。10.0.1 只有修正。
  - 10.1：Unicode 运行时（ECN-4363）；语法没有变化。
  - 10.1.1：只有 ECN-4483（OEM 数据，`TRANSLATE-TO-ANSI` 恢复）；其余都是修正。语法没有变化。
  - 10.2：用 `$` 代替 `FUNCTION`（ECN-4489）；函数 `INTERVAL-TIMER`、`COUNT-LEADING`、`COUNT-TRAILING` 和去除指定字符的 `TRIM`（ECN-4487、ECN-4490）；属性 `ATW-CSS-CLASS` 和 `ATW-CSS-ID`（ECN-4484）。
  - 10.2.1：ECN-4540（`RETURN-CODE` 和 `RETURN-UNSIGNED` 按线程保存）、ECN-4552、ECN-4560、ECN-4577、ECN-SQL160 和 ECN-SQL161。语法没有变化。

  这些都没有改变 8.1.3 手册中的格式，所以它的每张语法图（`crates/cobaltite-parser/tests/diagrams/acucobol/`）都适用于所有版本，即 `versions: 8.1.3-10.2`。测试：`acucobol_10_1_1_and_10_2_1_add_no_syntax_ecn_4483_4540`。

  这里 ACUCOBOL-GT 只有一个版本：9.0 至 10.2 新增的内容中 Cobaltite 只有去除指定字符的 `TRIM`，按 extend 11.0 的说明执行，所以版本没有可区分的内容。

  10.1.1 和 10.2.1 的发行说明是 Wayback Machine 的副本；docs.rocketsoftware.com 上 10.5.1 和 11.0 文档的附录 C 列出了相同的变更（[证据](../evidence/README.md#versions-and-iso-t0015)）。
- RM/COBOL：12 的 Language Reference 和 12.14 的补充；补充中 12.01 到 12.14 的编译器条目都是修正，不改变语法，所以这里 12 是一个版本。
  - `reference/` 里也有更早版本的手册：7.5 和 8.0 的 Language Reference、Syntax Summary 和 User's Guide，9 的第一版，10 的 10.01 readme，11 的 Supplement A，以及 12 的 User's Guide 和 12.07 到 12.13 的补充。
  - 语法图还没有按版本标记。
- Hitachi COBOL2002 在这里只有一个版本 04-70，所以它有之前每个版次增加的内容。它的变更历史把每项变更同时绑定到平台和版本，所以没有按版次区分的版本；测试固定了下面列出的函数和格式都在 04-70 中（04-70 的 `STRING` 规则没有格式，除外）：`hitachi_functions_by_edition_gd450576_gd450588` 和 `hitachi_syntax_by_edition_gd450576_gd450588`。
  - 来源：拡張仕様編 3021-3-605-40、-50 和 -60（04-00 到 04-70）以及 3020-3-D45-Q0（01-00 到 03-05），连同 itpfdoc.hitachi.co.jp 上 HTML 形式的日文变更历史：各版次的「変更内容」，-60 的付録D（3021-3-605 到 -50）和 D45-Q0 的付録C（A0 到 P0）。PDF 要有 poppler-data 才能取出日文，HTML 不需要（[证据](../evidence/README.md#versions-and-iso-t0015)）。
  - 函数：03-05 中 `COUNT-CHAR`、`DISPLAY-OF`、`LENGTH-OF-SUBSTRING`、`NATIONAL-OF` 和 `SUBSTRING` 支持代理对和 IVS，AIX 和 Linux 上还支持 UCS-4；Windows 的历史说这些函数是新增的（「追加した」），AIX 和 Linux 的说是开始支持（「対応した」）。04-00 中 `COUNT-CHAR`、`LENGTH-OF-SUBSTRING` 和 `SUBSTRING` 支持日文 EUC。04-60 中 Linux x64 上有了 `CONVERT-CODE`。
  - 语法：命令行用的 `SPECIAL-NAMES` 格式（03-00）；`FILE-CONTROL` 的 `ALTERNATE RECORD KEY` 和 `I-O-CONTROL` 的 `APPLY FILE-SHARE`（03-01）；动态长度基本项和日文组项（见 Windows 和 Linux 的 03-01、AIX 的 03-02 的历史）；`STRING` 的一条语法规则，为了更长的数字项（04-70），这里没有它的格式：`STRING` 在標準仕様編中。
  - 其余是平台、选项和运行时行为，例如选项 `-FunctionECSup,CodeConvErr`，它让 `CONVERT-CODE`、`DISPLAY-OF` 和 `NATIONAL-OF` 在转换出错时不引发 `EC-ARGUMENT-FUNCTION`（04-70）。
- NonStop COBOL：只有一本手册（862332-003，2018），也没有找到 HP 或 HPE 自己发布的其他发行版，所以无法比较两个版次的保留字（[证据](../evidence/README.md#versions-and-iso-t0015)）。
  - 520347-006（2010）只有第三方网站上的副本，不使用。
  - HP 自己的 520347-003 和 -004（Wayback Machine，2008）不完整，打不开。
  - HPE 的 c02126620 是 862332-001（2016），即我们这本手册的第一版。
- GnuCOBOL：cobc 3.2 本身、3.2-dev 的手册，以及 3.2 源码中的 `NEWS`（不在 `reference/` 中），后者列出了自 OpenCOBOL 1.0 以来每个发行版的新语法。3.2 之前发行版的保留字没有资料。

#### 严格模式对标准的检查

对标准，严格模式还检查文法分辨不了的内容（2026-12）：

- 所有版本的标准都不允许 01 或 77 级的 `OCCURS`：ANSI X3.23-1985（FIPS 21-2）5.8.3 规则 (1)a、2001 年 FCD 的 13.16.36.2 规则 1a、2009 年 CD 1.2 的 13.18.37.2 规则 1a，针对 01、66、77 和 88 级。其他方言不做这项检查。
- 调试行：1985 报告 `>>D`，2014 和 2023 两者都报告。
  - 1985 年的标准有指示区中的 `D`（7.3）。
  - 2002 年的标准还有浮动的 `>>D`，并称两者都已过时（FCD 的 6.2.7）。
  - 2014 年的标准连同 `WITH DEBUGGING MODE` 一起删除了它们（2009 年 CD 1.2 的附录 D.2）。

2023 年的标准我们只有样章，因此假定它没有恢复 2014 年删除的内容。

#### NetCOBOL

关于 NetCOBOL 已知的情况：

- 按发行说明，`LOCAL-STORAGE` 和 `RECURSIVE` 随 V10.4 出现（用于其他系统的 V10.5 两者都没有：它的词与 V10.2 的相同）。
  - V11.0 多了五个词，我们认为它们属于该版本，因为它们与 UTF-32 和字符转换相关。
  - V10.4 本身的列表没有找到。
- `COMP-6` 在 V11.1 中只用于 .NET，到 V12.0 才用于其他平台。自 V11.1 起，它的词表中有 `COMP-6` 和 `COL`。V12.0 和 V12.2 的列表相同。
- 逐节比较 V11.0、V11.1 和 V12.2 语言参考的语法图：
  - V11.1 带来了 `ALPHABET` 中的 `ASCII`、代替 `COLUMN` 的 `COL`、`ON ESCAPE` 和 `NOT ON ESCAPE`，以及第 10 章 `ACCEPT` 和 `DISPLAY` 中的 `AUTO-SKIP`、`BEEP`、`LENGTH-CHECK`、`EMPTY-CHECK`、`NO-ECHO`、`FOREGROUND-COLOUR` 和 `BACKGROUND-COLOUR`，此外还有 `COMPUTE` 的 `EQUAL` 和 `EQUALS`，以及 `CLOSE` 中 `REEL` 和 `UNIT` 之后的 `LOCK`。
  - V12 带来了 `IS <>`，以及 `->` 之前带下标的指针外的括号，V11.0 和 V11.1 画的是没有括号的形式（1.4.4）。
  - 测试是 `crates/cobaltite-parser/tests/diagrams/fujitsu` 中富士通语法图的变体 `@11.0` 和 `@11.0-11.1`。
- 把 V10.2 和 V10.5 的 COBOL文法書 与 V11.0 的语言参考逐节比较，除 V11.0 新增的内容外都相同。V11.0 新增的有：
  - `ALPHABET` 中的 `FOR ALPHANUMERIC`、`FOR NATIONAL`、多个字母表名、`SJIS`、`UTF8` 和各 UTF 名（两版都在第 89 页）；
  - `ENCODING` 子句；
  - `INITIALIZE` 的 `WITH FILLER`；
  - 6.4.34 中 `READ` 的格式 4（V10.2 在 Micro Focus 功能的 10.5.1.1 中有它，第 474 页）；
  - `MOVE CONVERSION`；
  - `COPY` 的 `ENCODING`；
  - 第 10 章 `ACCEPT` 和 `DISPLAY` 的 `CONTROL` 短语；
  - 第 10 章的 `CONTROL` 子句（V10.2 的画面描述项列出了它，但没有一节画它）；
  - 以及 `FETCH` 的 `FIRST` 和 `LAST`（V10.5 只在 .NET 中有；嵌入式 SQL 的语法没有版本标记，所以不报告）。

  `RECURSIVE` 和 `LOCAL-STORAGE` 来自 V10.4。第 12 章（.NET）两版都没有。V10.5 与 V10.2 只在这个 `FETCH` 上不同。测试是变体 `@10.2-10.5`、`@10.2-11.0` 和 `@10.2-11.1`，以及 `ENCODING` 规格中的 `before: flagged`。
- V13.0 增加了：
  - `COPY` 和 `REPLACE` 中词的一部分；
  - `ADD` 和 `SUBTRACT CORRESPONDING` 中含有非数字数据项的组项；
  - `INSPECT` 的 `TRAILING` 短语；
  - 作为 `MOVE` 源的整数函数和数值函数；
  - 可以出现整数的任何地方的 `LENGTH`；
  - `ACCEPT` 和 `DISPLAY` 的 `COMMAND-LINE`；
  - 以及与其他编译器相同的用户定义字和区位十进制数。

  发行说明没有提到保留字，选项 `RSV` 也没有为 V12 或 V13 指定词集，但这证明不了什么：它对 V11.1 的词也没有指定词集。

#### Micro Focus 的级别

`MFLEVEL` 的级别，依据：

- 关于该指令的页面（自 11.0 起称为 `LANGLEVEL`，Visual COBOL 11.0 的 HRCDRHCDIR4E）；
- 1 至 9 按保留字表的图例（Server Express 4.0 SP2、Net Express 5.0 和 REUZE Developer 6.0d 的 `lhares01.htm`）；
- 11 和 12 还按 Net Express 5.0、5.1 和 Server Express 4.0 SP2 的保留字表（`lhares01.htm`）：

| 级别 | 产品 | 级别 | 产品 |
| --- | --- | --- | --- |
| 1 | LEVEL II COBOL、LEVEL II COBOL/ET、Professional COBOL | 6 | COBOL/2 V2.4、COBOL/2 Workbench V2.4 |
| 2 | VS COBOL Workbench V1.2 | 7 | COBOL/2 V2.5、COBOL/2 Workbench V2.5 |
| 3 | VS COBOL Workbench V1.3 和 V2.0、Professional COBOL V2.0、Micro Focus V1.5 | 8 | COBOL V3.0、COBOL Workbench V3.0 |
| 4 | COBOL/2 V1.1、Microsoft COBOL V3.0、IBM COBOL V2 | 9 | COBOL V3.1、COBOL Workbench V3.1 |
| 5 | COBOL/2 V1.2、COBOL/2 Workbench V2.3 | | |
| 10 | COBOL 3.2 | 18 | Visual COBOL 和 Enterprise Developer 2.2 Update 2 |
| 11 | Net Express 3.0、Visual Object COBOL 1.0 | 19 | 3.0、4.0 |
| 12 | Net Express 4.0 到 5.1、Server Express 4.0 到 5.1、Mainframe Express 3.0 和 3.1 | 20 | 5.0 |
| 13 | 带 WrapPack 2 的 Net Express 5.1 | 21 | 6.0、7.0 |
| 14 | Net Express 6.0 | 22 | 8.0、9.0 |
| 15 | 带 service pack 1 的 6.0，带 WrapPack 5 的 5.1，Visual COBOL R1 | 23 | 10.0 |
| 16 | Visual COBOL R3、Enterprise Developer 2.0 | 24 | 11.0 |
| 17 | Visual COBOL 和 Enterprise Developer 2.2 Update 1 | | |

级别 23 和 24 是 10.0 和 11.0；不带版本的 `MF` 是 12.0，取其默认级别 `LANGLEVEL"24"`：

- 12.0 的 `LANGLEVEL` 页面（`~E4ZeWhLTSvyOkPcN7EanA`）写明 23 为 10.0，24 为 11.0 及以后，默认为 `LANGLEVEL"24"`；11.0 的页面（HRCDRHCDIR4E）相同。
- 这些级别的保留字取自 10.0 至 12.0 的英文 Reserved Words Table（docs.rocketsoftware.com）：10.0 在 16 和 21 至 23 增加了词，11.0 在 24 增加了 `CONDITION-VALUE` 和 `IGNORING`（见下文）。
- amc 上 10.0 和 11.0 的日文表就是 8.0 的文件，没有 23 或 24 的词，所以不采用（[compatibility-notes.md 注 5](compatibility-notes/strict-mode.md#note-5)）。
- 规则同样把单独的 `MF` 当作最后的级别（`Rules::level_of_micro_focus` 返回 none），因此解析器、语言服务器和规则一致。
- 源程序中或外部给出的 `MFLEVEL"n"`（`LANGLEVEL`）从该版本的表中选出到 n 为止的词。不带版本时用的是 12.0 的表，而不是级别 n 的产品的表：`MF"10"` 不保留 `FORMAT`，而 Object COBOL 4.1 保留它。
- 测试：`crates/cobaltite-grammars/src/dialects.rs` 中的 `micro_focus_without_a_version_e4zewhltsvyokpcn7eana`。

Visual COBOL 12.0（2026 年 10 月）没有自己的级别：

- 它的 "Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0"（docs-be.rocketsoftware.com，`visualcobol_rn12_120_pdf`）把 `LANGLEVEL"23"` 归于 10.0，`"24"` 归于 11.0，与手册一致。
- `MFLEVEL` 改名为 `LANGLEVEL`，以及 `ARITHMETIC`、`COPYSEARCH`、`DIALECT`、`FLAG`、`FP-ROUNDING`、`PERFORM-TYPE`、`SIGN` 的值 `"MF"` 改为 `"ROCKET"`，这份说明也都归于 11.0，而不是 12.0。
- 说明没有提到 12.0 的保留字。

按 "What's New in Visual COBOL 12.0"（第 22、23、25 页）和 "Significant Changes in Release 12.0"（第 105 页），12.0 对程序的改变是：

- 控制字面量（control literals）：一种新的字面量，其中的转义字符表示换行、制表等控制字符。说明没有给出语法，所以不支持。
- `CHECKDIV"ILZERO"`：没有 `ON SIZE ERROR` 时除以零的结果为 0。`TRUNC"ACU"`：`MOVE` 的目标是 `COMP-5` 项时按十进制截断。前者在这里被拒绝；后者被接受，作为 open 规则（见[兼容性](compatibility/options.md#源程序中的选项)）。
- 新指令 `JVMGENERICREFERENCE` 只用于 JVM COBOL。
- 运行时系统在锁定文件时，把指向同一文件的硬链接当作同一个文件；打开期间被替换的文件当作新文件。

因此 12.0 在这里是一个版本，级别与 11.0 相同，为 24，保留字表也是 11.0 的，因为两者的英文表相同。

#### Micro Focus 各版本的保留字

Micro Focus 的每个版本取其产品自己的保留字表（`words/mf`），源程序中的 `MF"n"` 选择该表中到该级别为止的词（HRCDRHCDIR4E：级别"启用"该级别的保留字）。这些表是：

- COBOL 3.2 语言参考的附录 D（HP 为 MPE/iX 5.0 的重印本），按 `changes.1` 修正，用于 COBOL 3.2（级别 10，`MF:COBOL-3.2`）；
- Object COBOL 4.1（级别 10）、Net Express 3.0 和 3.1、Server Express 2.0 和 2.2 SP1（11）以及 Net Express 4.0（12）的 `lrares`；
- Net Express 5.0、5.1 WrapPack 1 和 Server Express 4.0 SP1、SP2 和 5.0（12）的 `lhares01`；
- Enterprise Developer 2.1，Visual COBOL 和 Enterprise Developer 2.2、2.2 Update 1、Update 2、2.3，以及 3.0 至 9.0 的 HRLHLHARES01U005 和 HRLHLHARES04；
- 还有 10.0 至 12.0 的 Reserved Words Table（docs.rocketsoftware.com）。

级别与版本：

- 每个产品的级别是其表中最高的级别；2.1 至 2.3 则按 2.2 Update 2 的 `MFLEVEL` 页面，它是第一个列出级别 13 至 18 的：16 为 "Visual COBOL R3 or later; Enterprise Developer 2.0"，17 为 2.2 Update 1，18 为 2.2 Update 2（默认 `MF"18"`），所以 2.1 和 2.2 为 16；更早的 2.1、2.2 和 2.2 Update 1 的页面只列出 1 至 12。
- 同一级别中表不同的产品是不同的版本（`MF:NE-3.0`、`MF:NE-3.1`）。
- 有产品的级别代表其中最新的产品：`MF:LEVEL-10` 即 `MF:OC-4.1`，`MF:LEVEL-11` 即 `MF:SX-2.2`，`MF:LEVEL-12` 即 `MF:NE-5.1`，`MF:LEVEL-16` 即 `MF:VC-2.2`，`MF:LEVEL-17` 即 `MF:VC-2.2-U1`，`MF:LEVEL-18` 即 `MF:VC-2.3-U2`，`MF:LEVEL-19` 即 `MF:VC-4.0`，`MF:LEVEL-20` 即 `MF:VC-5.0`，`MF:LEVEL-21` 即 `MF:VC-7.0`，`MF:LEVEL-22` 即 `MF:VC-9.0`，`MF:LEVEL-23` 即 `MF:VC-10.0`，`MF:LEVEL-24` 即默认的 `MF:VC-12.0`（12.0 没有新增级别；11.0 是 `MF:VC-11.0`）。
- 级别 1 至 9 取 HP MPE/iX 5.0 版 COBOL for UNIX 的语言参考附录 D 的表，13 至 15 取 Net Express 5.0 的表加上在 14 和 15 新增的词（见下），因为找不到它们的产品的表。
- 高于版本级别的级别被拒绝，因为没有手册说明它在那里的作用。

各表的差别：

- 级别 11：Net Express 3.0 保留 `FORMAT`（MF7）；表在其他方面相同的 3.1 和 Server Express 2.0、2.2 SP1 不保留。
- 级别 12：
  - Net Express 4.0 只在 `MF-OO` 下保留面向对象的词（见下），不保留 SQL 类型名、`END-XML`、`EXTERNAL-FORM`、`FUNCTION-POINTER`、`GET`、`IMPLEMENTS`、`NESTED`、`SIGNED` 和屏幕的词（`AUTO`、`BELL` 等），但保留 `FORMAT`。
  - Server Express 4.0 SP1 是 Net Express 4.0 加上 `NESTED`，面向对象的词在级别 11。
  - Server Express 4.0 SP2 和 Net Express 5.0 保留除 `FORMAT` 外的所有这些词，两者在 `INTRINSIC` 上不同，只有 Net Express 5.0 和 5.1 WrapPack 1 保留它。
  - Server Express 5.0 的表就是 Net Express 5.0 的表（Wayback Machine 中 supportline 上 `sx50` 的 `lhares01.htm`）；amc 镜像上 `SE50` 和 `SE51` 的日文 `lhares01.htm`（"V1.3.12 060827"）是 Net Express 4.0 的表，没有 4.0 SP1 的 `NESTED`，所以视为未更新。
  - 不带服务包的 Server Express 4.0 和 5.1 在这里没有表：Wayback Machine 没有 `sx40`、`sx40sp1`、`sx51` 和 `sx51ws02` 的表。
- 级别 16 至 18：2.1、2.2 和 2.2 Update 1 的表相同；2.2 Update 2 和 2.3 的主表相同，其上下文相关词表用 `ELEMENT`、`NAME` 和 `NONNUMERIC` 代替了 `ATTRIBUTE`，所以 `NAME` 不再保留。它们的级别到 `MF15` 为止，`MF15` 增加了 `OBJECT-REFERENCE`。
- 2.3 Update 1 和 2：它们的主表（`ED23U1` 和 `VC23U2` 的 HRLHLHARES01U005，两者相同）是 3.0 的表去掉 3.0 在 19 保留的 `ALLOCATE`、`FREE`、`JSON` 和 `END-JSON`，上下文相关词表与 2.3 相同；所以到 18 为止它们采用 3.0 的表。与 2.3 不同，它们在 13 保留 `JOINING`，在 14 保留 `BIT`、`BOOLEAN` 和 `GROUP-USAGE`，在 17 保留 `DATE-AND-TIME`，在 18 保留 `ATTRIBUTE`，不保留 `TRANSACTION`。
- 2.3 Update 1 和 2 的指令也与 2.3 不同（amc 上 `ED23`、`ED23U1` 和 `VC23U2` 的页面；`ED23U2/html/` 返回 404，因为该版本按 IDE 分目录）：
  - `DBSPACE"MIXED"` 从 2.3 Update 1 起才有（HRCDRHCDIR2J）；`MF:VC-2.3` 及以前拒绝。
  - `$SET DBSPACE` 和 `NODBSPACE` 到 2.3 为止可写在任何位置（“$SET: 任意”），从 2.3 Update 1 起是 Initial（“初期”，HRCDRHCDIR2J）；见 compatibility/options.md 的“报表页和 Initial 指令”。
  - `CHECKREFMOD` 在 2.3 中没有限制，从 2.3 Update 1 到 5.0 只用于托管 COBOL，从 6.0 起只用于 JVM COBOL（GUID-874F9C72、HRCDRHCDIR0D）；各级别都拒绝，理由按其产品给出；到 2.3 为止，页面没有说检查失败时怎样，这是 unspecified-behaviour.md 的 `UDI008` 点。
  - `NATIONAL`、`COMMAND-LINE-LINKAGE` 和 `EBC-COL-SEQ` 从 2.3 Update 2 起才有（其指令列表 HRCDRHCDIR0W）。
  - 从 2.3 Update 1 起，`cobol.dir` 中被编译器拒绝的指令会终止编译，与 3.0 以后相同（HHBUCHCOMP09）；2.3 及以前忽略它继续。
  - `DBCS` 的页面对 Net Express 5.1 和 REUZE Developer 6.0d（Windows）给出 `DBCS"3"`，对 Server Express（UNIX）给出 `NODBCS`（rhcdir2i）；2.1 至 4.0 的页面在所有平台上给出 `NODBCS`；5.0 起 Windows 为 `DBCS"3"`、UNIX 为 `NODBCS`（HRCDRHCDIR2I）。在 UNIX 上，以及 2.1 至 4.0 在所有平台上，这与 `DIALECT"MF"` 矛盾：即 unspecified-behaviour.md 的点 `UDI007`。
  - 级别 12 之前：UNIX 上的级别 11 为 `NODBCS`，因为那里默认的 `DIALECT"ANS85"` 也有它；Windows 上的级别 11 和所有平台上的级别 8 至 10 为 `UDI007`，因为 `MF` 的默认值设置 `DBCS"3"`（cyadir；System Reference Volume 2，B2433-90046；Net Express 3.0 和 3.1 的 mcdire）；级别 7 及以前被拒绝。
- 2.1 到 2.3 Update 2 的默认值按它们自己的页面（测试在 `options.rs` 和 cobaltite-interp 的 `micro_focus_defaults.rs`）：
  - 到 2.3 为止为 `NOPRESERVECASE`，2.3 Update 1 起为 `PRESERVECASE`（HRCDRHCDIRC9）；使用 `DIALECT"ENTCOBOL"` 时每个版本都是 `PRESERVECASE`，除非给出 `NOPRESERVECASE`；
  - 到 2.3 Update 2 为止为 `NOFASTINIT`，3.0 起为 `FASTINIT`（GUID-4ADDAE29）；级别 16 之前按 `NOFASTINIT`（到级别 12 为止 cyadir 中没有 `FASTINIT`，级别 13 到 15 取 12 和 16 都有的；见 evidence/micro-focus.md）；
  - 到 2.3 Update 1 为止为 `SOURCE-ENCODING"OEM"`，2.3 Update 2 起为 `"ANSI"`（GUID-8D8BB85B）；
  - 2.2 和 2.2 Update 1 中 `ARITHMETIC` 不能写在任何 `$SET` 中（"$SET: 不可"，HRCDRHCDIR1A）。
- `DIALECT` 设定的内容从 2.1 到 5.0 按各产品的页面处理；6.0 到 10.0 的页面与 11.0 相同（HRCDRHCDIRB0 到 HRCDRHCDIRBC，DOSVS 为 GUID-890698BF，测试为 `options.rs` 中的 `micro_focus_dialect_sets_by_product_hrcdrhcdirb0_bc` 和 cobaltite-interp 的 `micro_focus_dialects.rs`）：
  - `DIALECT"MF"` 从 3.0 起才设定 `FASTINIT`（HRCDRHCDIRB7），因此在 2.1 到 2.3 Update 2 中，它之前的 `FASTINIT` 或 `NOFASTINIT` 保持不变；在 2.1 到 2.2 Update 1 中它还设定默认值 `COMP5-BYTE-ORDER"NATIVE"`，不改变任何东西（HRCDRHCDIRCD）；
  - `DIALECT"ANS85"` 到 4.0 为止设定 `COMS85`（HRCDRHCDIRB0），在每个版本中都被接受；从级别 13 起，带通信模块的程序不论有没有它都被拒绝（COBCH1895）；
  - `DIALECT"DOSVS"` 在 2.1 和 2.2 中被拒绝：它们的 DIALECT 页面链接到不存在的 HRCDRHCDIRB4，也没有 GUID-890698BF；
  - 大型机方言还有更多项不同（`HOSTNUMMOVE"2"`、`COMS85`、`RECMODE"COB370"` 等）。其中 VS COBOL II 第 3 版及以后的方言（`MVS` 除外）按各版本的列表运行（[具体做法](compatibility/option-effects.md#可以运行的大型机方言)）：决定 `DISPLAY` 如何显示其符号的 `DISPSIGN` 从 4.0 起存在；到 2.2 Update 1 为止，`VSC23`、`VSC24` 和 `COBOL370` 到 `COBOL372` 的列表中 `STICKY-LINKAGE` 没有值；`BS2000` 因它同时设定的指令 `BS2000` 被拒绝（HRCDRHCDIR1K）；
  - COBOL/370 的方言在 2.1 到 2.3 的 DIALECT 页面列表中叫 `COBOL370`（HRCDRHCDIR2P），在 2.1 到 2.3 Update 2 自己的页面上叫 `COB370`、`COB371` 和 `COB372`（HRCDRHCDIRB3）：这些版本两个名称都接受；在其他级别，`COB370` 因名称被拒绝；
  - `RECMODE"COB370"` 在 2.1 到 2.3 中接受，`COBOL370` 从 2.3 Update 1 起接受（HRCDRHCDIR5H）；`PERFORM-TYPE"COB370"` 在 2.1 到 4.0 中接受，`COBOL370` 从 3.0 起接受（HRCDRHCDIR53，3.0 的英文版），`OS390` 从级别 12 起接受，因为这些版本的 `DIALECT"OS390"` 会设定它（REUZE Developer 6.0d 的 rhcdirb9、HRCDRHCDIRB9；[依据](../../evidence/micro-focus.md#mf-perform-type-section-ends)）；在其他级别各自被拒绝。
  - `FP-ROUNDING"COB370"` 从级别 11（Server Express 2.0 的 cyadir 中方言 `COBOL370` 的列表）到 4.0 接受，`COBOL370` 从 5.0 起接受，`ISO2002` 从 2.2 Update 2 起接受（HRCDRHCDIR8R；`options.rs` 中的测试 `fp_rounding_by_release_hrcdrhcdir8r`）。`ENTCOBOL`、`MVS` 和 `OS390` 随级别 12 而来，与下面的 `RECMODE` 和 `PERFORM-TYPE` 一样。
  - `SSRANGE"3"` 从引入它的 3.0 起接受（12.0 的 Cumulative Changes）。3.0 之前是否有 `SSRANGE"2"` 是点 `UDI073`：到 2.3 Update 2 为止页面只列出 `"1"`（HRCDRHCDIR6Q），但 3.0 的变更列表只把 `"3"` 称为新增；
  - `COMP-6"3"` 从 2.2 Update 2 起接受，该版本的 `ACU` 列表最先提到它（GUID-338E190E）；COMP-6 的页面从 5.0 起才有它（HRCDRHCDIR21）。此前是否有它是点 `UDI074`。两个点默认都拒绝，`unguaranteed` 接受该值并给出警告（[证据](../evidence/micro-focus.md#mf-values-of-ssrange-and-comp-6)）；
  - `DEFAULTBYTE"255"` 在所有级别被拒绝：5.0 及以后的页面说不能使用 255，之前的页面没有给出范围（HRCDRHCDIR2L）；
  - `PROTECT-LINKAGE` 在所有级别被拒绝；5.0 起在 UNIX 上的理由是那里不支持它（HRCDRHCDIR5A）；
  - `IDXFORMAT"16"` 从 6.0 起只作注释，页面没有说明文件此时的格式（HRCDRHCDIR3N）：用它打开索引文件在所有级别被拒绝。
  - 测试：`options.rs` 中的 `values_by_product_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hrcdrhcdir2l_hrcdrhcdir5a`，`mf_run_time_directives.rs` 中的 `index_format_hrcdrhcdir3n`。
- 级别 16 之前，`DIALECT"MF"` 和 `DIALECT"ANS85"` 设定各产品手册中的列表（`options.rs` 中的测试 `micro_focus_dialects_before_16_rhcdirb7_rhcdirb0` 和 cobaltite-interp 的 `micro_focus_dialects.rs` 中的 `dialect_mf_and_ans85_before_level_16_rhcdirb7_rhcdirb0`；[证据](../evidence/micro-focus.md#mf-dialect-before-16)）；大型机方言在那里被拒绝：
  - 级别 13 到 15、单独的级别 12 和 Net Express 5.1：Server Express 5.1、5.1 WrapPack 2、Net Express 5.1 WrapPack 1 和 REUZE Developer 6.0d 的联机帮助，与 2.1 的列表逐字相同（HRCDRHCDIRB7、B0）。`DIALECT"MF"` 重新设定默认值，不设定 `FASTINIT`；`DIALECT"ANS85"` 在这些级别都被接受；
  - Server Express 4.0、4.0 SP1、4.0 SP2 和 5.0，Net Express 4.0 和 5.0：Server Express 4.0、4.0 SP2、5.0 和 Net Express 5.0 的联机帮助，列表相同，但多 `NOAMODE`，没有 `COMP5-BYTE-ORDER"NATIVE"` 和 `DPC-IN-SUBSCRIPT`；两个方言都被接受；
  - 级别 11（Server Express 2.0 和 2.2）：cyadir 的表。有无 `DIALECT"MF"`，程序的行为都相同：其中的 `NOAPOST` 就是表中也有的 `QUOTE`，单独给出的 `NOAPOST` 被拒绝，因为 `APOST` 的页没有 `NO` 形式（测试 `quote_with_dialect_mf_of_level_11_cyadir`）。其中的 `MF"11"` 不是默认值（默认为 `MF"10"`），但不改变任何行为，因为无论有没有它，这些产品都按级别 11 的保留字读取（[证据](../evidence/micro-focus.md#mf-dialect-before-16)）。`DIALECT"ANS85"` 设定 `CURRENT-DATE"MMDDYYYY"`，因此被拒绝。Net Express 3.0 和 3.1 这里没有指令手册，被拒绝；
  - 到级别 10 为止没有 `DIALECT`（Object COBOL 4.1 的 cyadir）：所有 `DIALECT` 都被拒绝；
  - Server Express 4.0 SP2、5.0 和 5.1 的 cyadir 重复了 2.2 SP1 的表（含 `MF"11"` 和 `SEG`），但其中 `MF` 的页面仍止于级别 11，而同一产品的联机帮助是级别 12：不采用。
- `RECMODE"COB370"` 和 `PERFORM-TYPE"COB370"` 以及大型机方言的其他取值（`ENTCOBOL`、`VSC2`；`MVS`、`OS390`、`VSC21`、`VSC22`、`VSC24`）随级别 12 而来（Server Express 4.0 到 5.1 和 REUZE Developer 6.0d 的 rhcdir5h、rhcdir53）：在级别 12 到 15 被接受，到级别 11 为止被拒绝（`micro_focus_dialects.rs` 中的测试 `recmode_cob370_up_to_2_3_hrcdrhcdir5h` 和 `perform_type_cob370_up_to_4_0_hrcdrhcdir53`）：
  - 到级别 11 为止的 cyadir（Object COBOL 4.1、Server Express 2.0、2.0.11 SP1 和 2.2 SP1）的 RECMODE 页面以 `F`、`V`、`OSVS` 为参数，并在 Comments 中按 rhcdir5h 的规则说明了 `VSC23`：`RECMODE"VSC23"` 在那里被接受；
  - 其 PERFORM-TYPE 页面只说明 `MF`、`OSVS` 和 `RM`；同一手册的 DIALECT 表设定 `PERFORM-TYPE"VSC2"` 和 `"COB370"`，但没有页面说明它们，因此单独给出时仍被拒绝。
  - 使用 `OSVS` 时，节的结尾在级别 11 及以下以及 Net Express 4.0 和 Server Express 4.0 SP1 中与其最后一个段落的结尾是同一处，从 Server Express 4.0 SP2 起是不同处（[依据](../evidence/micro-focus.md#mf-perform-type-section-ends)；测试 `perform_type_ends_of_sections_hrcdrhcdir53`）。
- `COMP5-BYTE-ORDER` 只是 2.1 到 2.2 Update 2 的指令（HRCDRHCDIRCD；`micro_focus_dialects.rs` 中的测试 `comp5_byte_order_of_2_1_to_2_2_update_2_hrcdrhcdircd`）：
  - 默认值 `NATIVE` 被接受，不改变任何东西；
  - `PORTABLE`（不论机器，COMP-5 一律为大端序）被拒绝，因为这里 COMP-5 项按机器的字节序存放；
  - 从 2.3 起，以及单独的级别 18（代表 2.3 Update 2），该指令被拒绝：它的页面已不存在（`tools/mf-manuals/ja-editions-directives.tsv`）；其他级别也没有它。
- 2.3 之后才有的取值和写法，在它们之前的产品和更低的级别上被拒绝，来自源程序之外时也一样（测试在 `options.rs` 和 cobaltite-interp 的 `micro_focus_values.rs`）：
  - 2.3 Update 1 起：`NO-SOURCETABSTOP`（HRCDRHCDIRCE）、`SIGN` 的方言值和模式值（HRCDRHCDIR61；2.3 只有 `ASCII` 和 `EBCDIC`）、`RECMODE"RMCOBOL"`（HRCDRHCDIR5H）、`DIALECT"ACU"`（HRCDRHCDIR2P）和 `NOPRINT-EXT`（HRCDRHCDIR58）；
  - 2.3 Update 2 起：`COMP"opt"`（HRCDRHCDIR1Z）；
  - 4.0 起：`CHECKDIV"ACOS"` 和 `"ISO2002"`（HRCDRHCDIR1U）；
  - 11.0 起：`SIGN`、`DIALECT`、`ARITHMETIC`、`PERFORM-TYPE` 和 `FLAG` 的参数 `ROCKET`，即 `MF` 的新名称（“What was new in 11.0”，12.0 的 Cumulative Changes 第 28 页）。
- 级别 19 至 22：
  - 3.0、4.0 和 5.0 的表相同，但 Enterprise Developer 3.0 的表没有 `JSON`、`END-JSON`、`ALLOCATE` 和 `FREE`，尽管其页面有这些语句（`JSON GENERATE`、`ALLOCATE`），所以视为不完整。
  - 6.0 和 7.0 的表相同；8.0 增加 `POINTER-32`。
  - 9.0 只把 `FIXED` 列在上下文相关词中，而 8.0 自级别 3 起保留它，10.0 至 12.0 也只把它列为上下文相关词。
- 级别 23 和 24：10.0 和 11.0 采用英文表（docs.rocketsoftware.com），因为 amc 上它们的日文表就是 8.0 的文件（compatibility-notes.md 注 5）：
  - 10.0 增加 `VALIDATING`（16）、`CONSTANT`、`LOC` 和 `UTF-8`（21）、`BOOL` 和 `BYTE-LENGTH`（22）以及 `CODEPAGE`（23）；
  - 11.0 增加 `CONDITION-VALUE` 和 `IGNORING`（24）；
  - 12.0 的表与 11.0 相同。
- 3.0 起的表把一些词追溯到其产品并未保留它们的级别：3.0 给 `JOINING`、`DISJOINING`、`PREFIXING` 和 `SUFFIXING` 级别 13，`BIT`、`BOOLEAN` 和 `GROUP-USAGE` 14，XML 的词 16，`DATE-AND-TIME` 和 `DAY-AND-TIME` 17，`ATTRIBUTE` 18；所以在 11.0 下 `MF"13"` 保留 `JOINING`，而 `MF:VC-2.3` 从不保留。

<a id="japanese-manuals-of-micro-focus"></a>

#### Micro Focus 的日文手册

Visual COBOL 和 Enterprise Developer 2.1 到 11.0 的日文手册来自一个索引：`https://www.amc.rocketsoftware.co.jp/support/manuals.asp`。只有它有 2.3 Update 1 和 2。查找记录和各版本的覆盖情况见 [evidence](../evidence/micro-focus.md#mf-amc-ja-editions)。

- 同一页面在各版本中 ID 相同，所以 11.0 的页面可以按同名在 2.3 或其 Update 中查到。
- 三种布局：2.1 到 2.3 Update 1 每本手册一个 `html/` 目录（2.3 和 2.3 Update 1 另有 Visual Studio 手册 `html2/`）；2.3 Update 2 起按 IDE 分目录（`Eclipse/`、`VS2012/` …、`VS2022/`）。
- Cobaltite 引用 Eclipse 手册。Visual Studio 手册列出相同的页面；文字不同之处大多是 Eclipse 写 JVM 的地方写成 .NET（ILGEN）；这些页面没有逐页细读。
- 2.1 到 11.0 之间，351 个指令页面中有 346 个改动过，多数在 2.3 Update 1（重新翻译）、5.0 和 6.0。只细读了 2.3 及其 Update 的页面；其规则见上。
- 任何版本都没有向 NCHAR 数据项 `MOVE` 时所用的双字节字符对照表，也没有 `NCHAR"1"` 除展开 X"2020" 以外的规则（[national-dbcs.md](compatibility/national-dbcs.md)）。

#### 上下文相关词

表称为上下文相关的词在其他地方是名字，所以不在这些文件中，尽管 2.1 至 5.0 的表也把它们列在保留字中。

- 6.0 起两张表有几个词含义不同地重叠（`BINARY`、`NO-ECHO`），只算第一张。
- 6.0 把 `PARSE`、`ENCODING` 等，以及 Server Express 4.0 SP2、Net Express 5.0 和 5.1、2.1 至 5.0 对所有方言自级别 1 起保留的 SQL 类型名（`BLOB`、`CHAR`、`SQL` 等）移到了上下文相关词中。
- 它的表仍把 `CHAR-VARYING` 给了所有方言，也包括并不保留它的 1974 和 1985 的标准，但它和其他 SQL 类型一样是 SQL 类型（11.0 的 GUID-4F4D6B22：`SQL [TYPE] [IS] CHAR-VARYING(n)`，仅限 OpenESQL），也是 6.0 至 11.0 的上下文表唯一漏掉的一个：所以视为错误，6.0 起 `CHAR-VARYING` 是名字。
- 2.1 的表把 `NCHAR` 写成 "N CHAR"，排在 `NCHAR` 的位置。

#### 面向对象

到 Net Express 4.0 为止，面向对象的词只在指令 `MF-OO`（`MFOO`；"MF-OO sets MF immediately"，默认 NOMF-OO，Object COBOL 4.1 的 cyadir）下保留，在文件中标为 `OO`：

- Object COBOL 4.1 的表中 16 个；
- Net Express 3.0、3.1 和 Server Express 2.0、2.2 SP1 的表中 17 个；
- 4.0 的表中 14 个。

自 Server Express 4.0 SP1 起它们有级别：11，自 4.0 SP2 起 `OOSTACKPTR`、`SELF`、`SELFCLASS` 和 `SUPER` 为 10。

<a id="cobol-32-and-32j"></a>

#### COBOL 3.2 和 3.2J

Micro Focus COBOL 3.2 是 1994 年的 UNIX 编译器，级别 10。“3.2J”沿用 Micro Focus 日本对日文版的命名方式，如“V3.1J for UNIX”。没有找到日文版的手册。Cobaltite 把它作为版本 `MF:COBOL-3.2`（[见下](#mf-3-2-version)）；`MF:LEVEL-10` 仍是该级别最新的产品 Object COBOL 4.1（`MF:OC-4.1`）。

- Solaris 2.3（SunOS 5.3）SPARC 版 Micro Focus COBOL V3.2.20 的发行说明（`main.1`，typewritten.org）列出了 3.2 的印刷手册，其中有 Language Reference（Issue 14，1994 年 4 月）、Language Reference - Additional Topics（Issue 2，1994 年 4 月）和 COBOL System Reference（Issue 2，1994 年 4 月）。
- HP 为 MPE/iX 5.0 重印的语言参考写着“Issue 14 April 1994”（`language-reference-2.htm`）。因此它就是 3.2 的语言参考，其附录 D 就是 3.2 的保留字表（`MPE5.0`）。
- 到级别 10 为止，`MPE5.0` 与 Object COBOL 4.1 的表有差别。Object COBOL 4.1 有 `MODIFIED`（7），以及 `COMP-6`、`COMPUTATIONAL-6` 和 `TYPEDEF`（10）。`MPE5.0` 把 `INVOKED` 列为早期发布（early release）的词。3.2 的说明（`changes.1`，“Compatibility issues in release V3.2”）在新的默认值 `MF(10)` 上加了 `TYPEDEF`、`REPEATED` 和 `OMITTED`。面向对象的词只有在 `MFOO` 下才保留。
- 3.2 改变的其他默认值（`changes.1`）：运行时参数 `lock_mode` 从 0 变为 2，`COBNOFED` 不再支持。
- 日文扩展是 Additional Topics 的第 6 章“Micro Focus Extensions for Double-Byte Character Support”（`additional-topics-38.htm` 至 `-49.htm`），由指令 NCHAR 或 JAPANESE 打开。它“incorporates every implementation of Japanese language support from earlier Micro Focus products”。其规则与 Cobaltite 为 `NCHAR"2"` 实现的后来的页面（HRLHLHEDBC01 及其后各页）一致，只有两处例外：
  - 类条件 `JAPANESE`（“true if all characters ... are valid single-byte Katakana or double-byte characters, or if the data item contains all spaces”，`additional-topics-49.htm`；Net Express 5.0 的 `lhedbc0u.htm`）。语法只从级别 19 起接受它。
  - `INITIALIZE ... REPLACING NCHAR` 或 `JAPANESE`（`additional-topics-49.htm`，HRLHLHEDBC0W）。语法中没有。
- 字符集由安装决定，而不是由平台决定。`$COBDIR/cobver` 中的产品类型标识是“Kanji-EUC”或“Kanji-SHIFTJIS”（`main.1`，“Configuration”）。EUC 中 DBCS 空格是 X"A1A1"，Shift JIS 中是 X"8140"（`additional-topics-46.htm`）。运行时相应地用 `--encoding EUC-JP` 或 `Shift_JIS`。
- 字节序：COMP-X“with the most significant byte first”存放，COMP-5 和 POINTER 则“in native byte format”（User Guide，“Interfacing - The Environment”，`user-guide-23.htm`）。SPARC 先存最高字节。因此来自 Solaris 的程序需要在规则文件中设 `byte-order = "big-endian"` 和 `platform = "unix"`。`MF-run.toml` 假定的是 Intel 上的 Windows。
- `NCHAR"1"`，即“compatibility with previous versions of Nihongo Micro Focus products”（Object COBOL 4.1 的 `cyadir`，HRCDRHCDIR4J），仍被拒绝。它唯一有文档的差别是 X"2020" 展开为一个 DBCS 空格。3.1 的说明写道：“For compatibility with previous products use NCHAR(1) NODBSPACE”（`changes.1`）。
- 没有找到：3.2 的 COBOL System Reference（其中有指令及其默认值），以及 3.2J 的任何手册。Compatibility Guide 的指令表对语言级别 1.3 至 1.5 的 `DBCS` 标为“Feature absent; no directive”，但“Y for the Japanese market”（不需指令即有），自 2.0 起是默认关闭的指令（`compatibility-guide-90.htm`、`-91.htm`）。所以日文版可能有过别的默认值。程序编译时用的指令必须取自它的 `cobol.dir` 和 `$SET` 行。搜索记录见 [evidence.md](../evidence/micro-focus.md#mf-cobol-32j)。

<a id="mf-3-2-version"></a>

`MF:COBOL-3.2` 是级别 10，用附录 D 的表，并按 3.2 的发行说明修正（`words/mf/3.2.txt`）。所以它保留 `TYPEDEF`，但不保留 `MF:OC-4.1` 保留的 `MODIFIED` 和 `COMP-6`。

- 级别 10：MF(10) 是“9 plus additional features in Micro Focus COBOL Version 3.2”（附录 D，`language-reference-81.htm`），并且“The default setting of the MF directive is now MF(10)”（`changes.1`，“Compatibility issues in release V3.2”）。
- 附录 D 有第十一栏，在 HP 的重印本中没有栏名，用 `ER` 标出早期发布（early release）的词：`AS`、`COMP-6`、`COMPUTATIONAL-6`、`TYPEDEF` 和面向对象的词。在 MF 栏中，`INVOKED` 为 `MFER`，`SELFCLASS` 为 `MFOO`（`language-reference-81.htm` 至 `-83.htm`）。
- `TYPEDEF` 自级别 10 起保留：`changes.1` 把它与 `REPEATED`、`OMITTED` 一起列为 MF(10) 的新词。`REPEATED` 在附录 D 中也是 MF10；`OMITTED` 本来就是 1974 和 1985 年标准的词。
- 有 `MFOO` 时，保留 `changes.1` 列出的十四个词：`SELF`、`SELFCLASS`、`OOSTACKPTR`、`SUPER`、`FACTORY`、`METHOD`、`OBJECT`、`INHERITING`、`OBJECT-STORAGE`、`PRIVATE`、`PUBLIC`、`INVOKE`、`END-INVOKE` 和 `INVOKED`。Object COBOL 4.1 在 MF-OO 下保留的 `AS` 和 `CLASS-OBJECT` 不在其中。
- 不保留：`MODIFIED`（不在附录 D 中；Object COBOL 4.1 中为 MF7），以及 `COMP-6` 和 `COMPUTATIONAL-6`（`ER`）。`changes.1` 中 3.0 的说明写道，COMP-6 需要指令 `COMP-6` 和 `ADDRSV(COMP-6)`；在这里用 `ADDRSV"COMP-6"` 也会保留它。没有它时，严格模式在 `MF:COBOL-3.2` 下报告 `USAGE COMP-6`，因为只有这个词保留时才有该语法；`words/mf/3.2.txt` 中标为 `ER` 的词都是如此。
- 运行时参数 `lock_mode` 的新默认值 2 在这里不改变任何东西：Cobaltite 接受任何 `lock_mode`，它只决定为其他进程在文件中如何加锁（HRRTRHRTCF0C）。
- 测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `micro_focus_3_2_changes_1_and_mpe_appendix_d`。

#### 级别 1 至 9 和 13 至 15

级别 1 至 9：HP 为 MPE/iX 5.0 重印的 Micro Focus COBOL for UNIX 的语言参考附录 D（第 81 至 83 页）给出每个词的 MF(1) 至 MF(10)（COBOL 3.2）级别，文件中为 `MPE5.0`。它在这些级别上就是 Object COBOL 4.1 的表，只是

- 没有 `MODIFIED`，
- `RIGHT-JUSTIFY` 标为不带数字的 `MF`（这里与 `LEFT-JUSTIFY` 一样取 3），
- MFOO 下只有 `SELFCLASS`。

级别 13 至 15：2.0 和 10.0 的指南「Upgrading to Visual COBOL」（第 5、6 页）列出在以下级别新增的词：

- 14（Net Express 和 Server Express 6.0：`BIT`、`BOOLEAN`、`GROUP-USAGE`），
- 15（6.0 WrapPack 2 和 5.1 WrapPack 5：`DATA-POINTER`、`OBJECT-REFERENCE`），
- 16（Visual COBOL R4：`ATTRIBUTES`、`ENCODING`、`NAMESPACE`、`NAMESPACE-PREFIX`、`VALIDATING`、`XML-DECLARATION`、`XML-SCHEMA`）。

13 至 15 采用 Net Express 5.0 的表加上前五个（文件中为 `NX6.0WP2`），2.1 至 2.3 的表没有 MF15 以上的栏，后七个中有五个列出而无标记，这里把这七个放在 16。

REUZE Developer 6.0d 的表（microfocus.com 上的 `lhares01.htm`）的级别到 14 为止，即「Net Express 6.0 and Server Express 6.0」，它与 Net Express 5.0 的表相同，只差 `BINARY` 的第二行，其中没有级别为 13 或 14 的词；3.0 起的表与指南一样把 `BIT`、`BOOLEAN` 和 `GROUP-USAGE` 放在 14。

没有找到其他的表：Net Express 5.1 WrapPack 2 至 6.0 SP1、Server Express 5.1 的 WrapPack 和 6.0、Studio Enterprise Edition 6.0、Visual COBOL R1 至 R4 或 Enterprise Developer 2.0 的表：

- Wayback Machine：`supportline.microfocus.com/documentation/books/` 下的 `nx51ws02` 至 `nx51ws06`、`nx60`、`nx60sp1`、`nx60sp2`、`sx51ws02`、`sx51ws05`、`sx60`、`sx60sp1`、`se60`、`see60`、`studio60`、`vcr1` 至 `vcr3`、`vc20` 至 `vc22`、`ed20`、`ed21`、`mx31` 至 `mx40` 的 `lhares01.htm` 和 `HRLHLHARES01.html` 页面；
- 有 Studio Enterprise Edition 6.0 其他页面的 infocenter `com.microfocus.eclipse.infocenter.studee60ux`；
- amc：只有 `ED21`、`ED22`、`ED22U1`、`ED22U2` 和 `ED23`，没有 `ED24`、`VC20` 至 `VC22`、`VCR3`、`NX60` 和 `SX60`。索引 `manuals.asp` 只多出 2.3 的 Update（`ED23U1`、`ED23U2`、`VC23U2`），它们是级别 18。

测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `micro_focus_versions_of_reserved_words`、`micro_focus_levels_within_a_version`、`micro_focus_object_orientation_directive`、`micro_focus_3_2_changes_1_and_mpe_appendix_d` 和 `levels_of_micro_focus`。

#### 方言不保留的词

方言不保留、但其他方言用来开始某种语法的词，在源程序把它定义为名字的地方就是名字，此时不再按那种语法解析：

- 数据、文件和索引的名字，
- 以及自 2026-12 起过程部中段落和节的名字，即两个句点之间或 `SECTION` 之前的词。

对 Micro Focus 来说，这些词是 `ERASE`、`EXAMINE`、`NOTE`、`SERVICE`、`TRANSFORM` 和 `INITIALISE`（都不在 `words/mf` 中；`EXAMINE`、`NOTE`、`SERVICE` 和 `TRANSFORM` 只在 `OSVS`、`DOSVS` 或 `VSC2` 下保留）。

`DEFAULT` 自级别 11 起保留，而 `INITIALIZE ... TO DEFAULT` 随级别 12 出现：Net Express 4.0 的 `INITIALIZE` 有这个短语，Net Express 3.0 和 3.1（级别 11）、Object COBOL 4.1 和 Server Express 2.0 的没有（`lrpdf9.htm`）。所以在级别 11 以下，`INITIALIZE DEFAULT OF G` 指的是数据项 `DEFAULT`。

Pro\*COBOL 在这里不增加词，因此不拒绝它的关键字：

- 其 Programmer's Guide（10.1 到 26；8.1.5 到 9.2 为附录 C）的附录 B 列出了它的关键字，其中有 `DEFAULT` 和 `ERASE`，并说它们不能作为变量；
- 但同一本指南把该列表中的 `HOUR` 和 `MINUTE` 用作宿主变量（第 4 章的宿主结构），
- 而 Precompilers 指南 1.8（附录 B）称 Oracle 关键字可以被重新定义。

#### 保留字不明时的 INITIALIZE

这里不知道其保留字的方言（ACUCOBOL-GT、Hitachi）没有这样的名字，因此改为查了它们的 `INITIALIZE`（2026-12）：

- ACUCOBOL-GT 8.1.3（Reference Manual，INITIALIZE Statement，6-232）有 `WITH FILLER` 和 `REPLACING`，但既没有 `ALL TO VALUE` 也没有 `TO DEFAULT`；extend 9.0 到 10.2 的发行说明对它没有补充。所以这两个短语对 `ACU` 是外来语法，严格模式下那里的 `INITIALIZE DEFAULT OF G` 会得到警告。它仍按短语解析：语法还没有遵循 ACUCOBOL-GT 的保留字（附录 B，`reference/` 中有 8.1.3、9.2.5、10.0、10.0.1 和 10.2 的），所以 `DEFAULT` 不能成为名字。
- NonStop COBOL（TNS/E 和 TNS/X 的手册 862332-003，2018，INITIALIZE）只有 `REPLACING`，所以 `WITH FILLER`、`ALL TO VALUE` 和 `TO DEFAULT` 对 `TANDEM` 是外来语法；`DEFAULT` 不在 `TANDEM.txt` 中，在源程序把它定义为名字的地方就是名字。
- Hitachi 方面我们只有 COBOL2002 的扩展规格卷（言語 拡張仕様編，3021-3-605-40/50/60 和 3020-3-D45-Q0）；`INITIALIZE` 的语法在标准规格卷（標準仕様編）中，我们没有。COBOL2002 在这里遵循 ISO 2002，后者三个短语都有，所以保留它们。

#### 助记名

保留字不能作为助记名，在设备名之后也不能，例如 `SYSOUT IS PRINTER` 中的 `PRINTER`：会被报告。

- 助记名是用户定义字（Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的 HRLHLHPDF205、Server Express 5.0 的 lhpdf205、Net Express 3.0 至 4.0、Server Express 2.0 和 Object COBOL 4.1 的 lrpdf2），而保留字与用户定义字、系统名以及函数名互不重叠（HRLHLHCLANU005、lrclan）。
- 函数名可以用在使用助记名的地方，但这并不让它定义助记名。
- 从 Object COBOL 4.1 起，`PRINTER`、`CONSOLE` 和 `SYSOUT` 都在保留字表中（lrares；HRLHLHARES01U005 中分别为 MF3、MF1 和 `OSVS`），所以在它们是保留字的地方，它们不是助记名。`CONSOLE IS CRT` 是一个独立的子句。
- 该词不是保留字时（例如 `MF"2"` 下的 `PRINTER`），它在那里是名字，不会被当作已不再保留的关键字报告。

其他方言的规则相同，也会报告：

- Enterprise COBOL 6.4 和 ILE COBOL 7.3（「COBOL words」、`SPECIAL-NAMES`）、NetCOBOL 11.1（1.2.2.3）、ACUCOBOL-GT 8.1.3、RM/COBOL 12、HPE COBOL for NonStop 和 1985 年标准都这样说。
- cobc 3.2 拒绝 `SYSOUT IS COMMAND-LINE`，以及在 `-std=mf` 或 `realia` 的保留字下拒绝 `SYSOUT IS PRINTER`，但接受其保留字以外的词。

所以 ILE COBOL 的 `CONSOLE` 会被报告；IBM、Fujitsu 和 HP NonStop COBOL 不把这些名字作为保留字。

#### 继续工作之前

手册的位置（2026-12）：

- Micro Focus：`https://www.amc.rocketsoftware.co.jp/manuals/<product>/Eclipse/`，包括 `HRLHLHARES01U005.html`（保留字）、`HRLHLHARES04.html`（上下文相关词）和 `HRCDRHCDIR4E.html`（级别）；产品为 `VC40`、`VC60`、`VC80`、`VC100`、`VC110`、`ED30` 等。所有版本的变更在 docs-be.rocketsoftware.com 的 "Cumulative Changes from Server Express to Visual COBOL" 中。这些可以由程序读取。
- Fujitsu：`https://resources.global.fujitsu/software/manual/<number>/<edition>/`，例如 `b1wd-3477/04enz000/b1wd-3477-04enz0.pdf`。这些也可以。

继续工作之前值得了解的：

- IBM 的 PDF 中的词表会丢失列，除非用 `pdftotext -table` 提取。
- Micro Focus 的表把 SQL 类型的名字（`CHAR`、`BLOB` 等）给了所有方言。它们被略去了，因为 NIST 程序中把它们用作名字。
- 在 Visual COBOL 8.0 的表中：
  - `XML` 带有所有列，也包括 74、OS 和 DVS，尽管它不是任何一个标准的词；它被排除在 `MF-ANS74.txt` 和 `MF-ANS85.txt` 之外，否则它会在每个级别都是保留的，而 `words/mf` 自 12 起才有它。
  - DVS 没有 74 所有的 `OUTPUT`、`LENGTH`、`TABLE`、`LINAGE-COUNTER` 和通信的词；74 不需要指令（表中写着 "none"），所以这些词在 `DOSVS` 下也仍是保留的。
  - `EVALUATE` 写作 `[EVALUATE]`，这曾使它从 `MF-VSC2.txt` 中缺失。
- microfocus.com 和 docs.rocketsoftware.com（Visual COBOL 的手册）不希望被程序读取，software.fujitsu.com 会检查机器人。所有这些都可以用浏览器阅读。
- Fujitsu 词表中各系统的列，只有用 `pdftotext -table` 才在正确的位置。CODASYL 和 ANSI 列中的标记不是 NetCOBOL 的词。
- GnuCOBOL 的 NEWS 说 3.2 修改了保留字，但没有列出任何一个。gnucobol.sourceforge.io/guides 上有一份 2.2 的 Programmer's Guide，其中的列表可以拿来比较。
- GnuCOBOL 采用 GPL：从中获取事实，而不是其文本或代码。

## 比较了什么

在加入其他方言的版本之前，用 GnuCOBOL 3.2 对其测试套件中的程序做了比较。数字是程序数。

| 标准 | 两者都接受 | 两者都拒绝 | 只有 Cobaltite 接受 | 只有 GnuCOBOL 接受 |
| --- | --- | --- | --- | --- |
| 1985 | 364 | 1004 | 191 | 30 |
| 2002 | 811 | 485 | 243 | 48 |
| 2014 | 862 | 476 | 195 | 54 |

COBOL 85 的 NIST 测试套件的 510 个文件在严格模式下：使用 `ISO:1985` 时只报告占位符（`XXXXX`），使用 `IBM:4.2` 时还报告通信功能，使用 `FUJITSU:10.2` 和 `MF:LEVEL-12` 时什么也不报告。

510 个文件中有 18 个未被完整解析，没有一个是因为缺少语法：

- 459 个程序中有 5 个（`IX302M`、`RL302M`、`SQ302M`、`NC174A`、`NC254A`）在子句或字面量的位置有 `XXXXX053` 这样的占位符，需要为每个编译器填写。
- 51 个拷贝簿中有 13 个单独来看不是 COBOL：它们在数据描述、文件描述或 `IF` 之中开始或结束（`K101A`、`K1FDA`、`K1P01`、`K1PRC`、`K1W01`、`K1W02`、`K1W03`、`K3SML`、`K5SDA`、`K5SDB`、`KP009`），或者含有由 `REPLACING` 去掉的无意义内容（`KP004`、`KP010`）。在复制它们的程序中（`--preprocess -I`），它们的全部文本都会被解析。

IBM、Micro Focus 或 Fujitsu 的任何版本都没有与编译器本身比较过。这一点 [不会去做](compatibility/README.md#不做比较的编译器)，因为厂商不允许。
