# 版本与支持情况

[English](../compatibility.md) · 简体中文 · [日本語](../ja/compatibility.md)

本文是英文版 [`docs/compatibility.md`](../compatibility.md) 的翻译，以英文版为准；译自提交 `ba59da53`。

支持哪些方言、版本和功能，每个单元格都注明来源。

相关：[compatibility-notes](compatibility-notes.md) · [dialect-versions](dialect-versions.md) · [dialect-history](dialect-history.md) · [evidence](evidence.md) · [文档目录](README.md#文档目录)

截至 2026 年 12 月 13 日的状态。[README](README.md) 中有概要。

| 符号 | 含义 |
| --- | --- |
| ✔ | 支持 |
| ◐ | 部分支持；对于版本：支持，但依据的是另一版本的规则或不完整的列表，因此可能有偏差 |
| ✘ | 不支持 |
| – | 不适用 |

## 方言和版本

查找你的编译器及其版本。表中给出了**名称**的版本，严格模式按该版本的规则进行，例如 `--dialect IBM:6.2`；不指定版本时为最新版本。某方言的其他所有版本都使用同一套规则，这些规则来自表中有来源的那些版本。记录布局从不依赖于版本。未列出的版本的程序同样会被解析，文法不认识的文本会被跳过并报告。各版本的年代见 [dialect-history.md](dialect-history.md)。

- **语法依据**：我们对其语法的了解从何而来；如果我们没有查看该版本，则为*无*。
- **严格模式**：对该方言没有的语法发出警告。
- **保留字**：严格模式也报告属于保留字的名称。
- **布局**：数据项的偏移量和长度。
- **已比较**：与编译器本身的结果做过比较。`–` 表示厂商[不允许这样做](#不做比较的编译器)，或者没有编译器。
- **参考资料**：我们是否有该版本的手册，并附链接：✔ 完整，◐ 部分、草案或其他类型的文档，✘ 没有。它可能比编写语法时所依据的版本更新。文件及其版次见 [reference](../../reference/README.md)。

| 方言 | 版本（名称） | 语法依据 | 严格模式 | 保留字 | 布局 | 已比较 | 参考资料 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **IBM** | | | | | | | |
| Enterprise COBOL for z/OS | 3.x、4.1 | 无 | ◐ | ◐ | ◐ | – | ◐ [3.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr10.pdf)（SC27-1408-01）、[3.4](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr30.pdf)（SC27-1408-03）和 [4.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr40.pdf)（SC23-8528-00）的语言参考；没有 3.1 和 3.3 的，也没有编程指南 |
| `IBM` | 4.2（`IBM:4.2`） | 手册 | ✔ | ✔ | ✔ | – | ✔ [语言参考](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr50.pdf) |
| | 5.1（`IBM:5.1`） | 变更列表 | ✔ | ✔ | ◐ | – | ✘，只有 [6.4 的迁移指南](https://publibfp.dhe.ibm.com/epubs/pdf/igy6mg40.pdf) |
| | 5.2、6.1、6.2、6.3（`IBM:5.2` ...） | 保留字、变更列表 ¹ | ✔ | ✔ | ◐ | – | ✔ [5.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr20.pdf)、[6.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr10.pdf)、[6.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr20.pdf)、[6.3](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr30.pdf) |
| | 6.4（`IBM:6.4`） | 手册（部分）；变更列表 ¹ | ✔ | ✔ | ✔ | – | ✔ [语言参考](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr40.pdf) |
| | 6.5 | 无 | ◐ | ◐ | ◐ | – | ◐ [日文语言参考](https://web.archive.org/web/20260608225319/https://www.ibm.com/docs/ja/SS6SG3_6.5/pdf/lrmvs.pdf)（2025）和[迁移指南](https://web.archive.org/web/20260607084029/https://www.ibm.com/docs/en/SS6SG3_6.5/pdf/mg.pdf)（GC27-8715-04）；没有英文语言参考（[evidence.md](evidence.md#ibm-6-5-manuals)） |
| COBOL for OS/390 & VM、COBOL for VSE/ESA | 2.2；1.1 | 无 | ◐ | ◐ | ◐ | – | ✔ OS/390 & VM 2.2：[语言参考](https://publibfp.dhe.ibm.com/epubs/pdf/igylr205.pdf)（SC26-9046-04）、[编程指南](https://publibfp.dhe.ibm.com/epubs/pdf/igypg205.pdf)（SC26-9049-05）、[迁移指南](https://publibfp.dhe.ibm.com/epubs/pdf/igymg202.pdf)（SC28-1939-02）；VSE/ESA 1.1：[语言参考](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268073.pdf)（SC26-8073-02）、[编程指南](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268072.pdf)（SC26-8072-02） |
| ILE COBOL | IBM i 7.3 | 手册 | ✔ | ✔ | ✘ | – | ✔ [语言参考](https://www.ibm.com/docs/en/ssw_ibm_i_73/rzasb/sc092539.pdf) |
| `ILE` | 其他 | 无 | ◐ | ◐ | ✘ | – | ◐ [1994 年的 COBOL/400](https://fenix.tecnico.ulisboa.pt/downloadFile/3779575735022/COBOL%20IBM.pdf) |
| OS/VS COBOL、VS COBOL II | | 个别子句 | ✘ | ✘ | ✘ | – | ◐ OS/VS COBOL：[IBM VS COBOL for OS/VS 2.4](https://mirrorservice.org/sites/www.bitsavers.org/pdf/ibm/370/OS_VS/cobol/GC26-3857-3_IBM_VS_COBOL_for_OS_VS_Rel_2.4_Aug83.pdf)（GC26-3857-3，1983，扫描件）；没有 VS COBOL II 的 |
| **Micro Focus** | | | | | | | |
| Micro Focus COBOL | 级别 1 至 9（`MF:1` 至 `MF:9`）² | 保留字、手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ LEVEL II COBOL 的语言参考（级别 1；1984 年和 1985 年），HP MPE/iX 5.0 版 COBOL for UNIX（COBOL 3.2，1994 年 4 月 Issue 14；其保留字给出级别 1 至 9）的语言参考及其 Additional Topics、User Guide、Getting Started 和 Compatibility Guide，以及 Solaris 2.3 版和 DG/UX 版 COBOL 3.2.20 的发行说明（[dialect-versions.md](dialect-versions.md#cobol-32-and-32j)）：见 [reference](../../reference/README.md) |
| `MF` | COBOL 3.2 和 3.2J（`MF:3.2`） | 保留字、手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ HP 为 MPE/iX 5.0 重印的 3.2 语言参考（1994 年 4 月 Issue 14）和 Solaris 2.3 版 3.2.20 的发行说明；没有 3.2J 的手册（[dialect-versions.md](dialect-versions.md#mf-3-2-version)） |
| | Object COBOL 4.1（`MF:OC4.1`、`MF:10`） | 手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ Object COBOL 4.1 和 4.1.20 的语言参考及其他书：参见 [reference](../../reference/README.md) |
| | Net Express 3.0（`MF:NE3.0`） | 手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ 语言参考：参见 [reference](../../reference/README.md) |
| | Net Express 3.1、Server Express 2.0 和 2.2 SP1（`MF:NE3.1`、`MF:SX2.0`、`MF:SX2.2`、`MF:11`） | 手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ 语言参考，以及 Server Express 1.0 和 2.0 的其他书：参见 [reference](../../reference/README.md) |
| | Net Express 4.0（`MF:NE4.0`） | 手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ 语言参考：参见 [reference](../../reference/README.md) |
| | Server Express 4.0 SP1（`MF:SX4.0SP1`） | 手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考，英文和日文：参见 [reference](../../reference/README.md) |
| | Server Express 4.0 SP2（`MF:SX4.0SP2`） | 手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ 语言参考（日文），Server Express 4.0、5.0、5.1 语言参考的部分页面：参见 [reference](../../reference/README.md) |
| | Net Express 5.0 和 5.1、Server Express 5.0（`MF:NE5.0`、`MF:SX5.0`、`MF:NE5.1`、`MF:12`） | 手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ 5.0 的语言参考，5.0 WrapPack 3 语言参考的部分页面，5.1 WrapPack 1 的保留字，Server Express 5.0 和 5.1 的语言参考（日文），Net Express 5.1 WrapPack 1 和 Server Express 5.1 WrapPack 2 的语言参考（英文）：参见 [reference](../../reference/README.md) |
| | Net Express 5.1 WrapPack 2 至 6.0 SP1、Visual COBOL R1（`MF:13` 至 `MF:15`） | 各级别新增的保留字、手册（部分）³ | ◐ ⁴ | ◐ ⁵ | ◐ ⁶ | – | ◐ Net Express 6.0、Server Express 6.0 和 Studio Enterprise Edition 6.0 语言参考的部分页面：参见 [reference](../../reference/README.md) |
| | Enterprise Developer 2.1、Visual COBOL 和 Enterprise Developer 2.2（`MF:2.1`、`MF:2.2`、`MF:16`） | 保留字、手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ Enterprise Developer 2.1（英文，426 页；以及日文）和 2.2（日文）的语言参考：参见 [reference](../../reference/README.md) |
| | 2.2 Update 1（`MF:2.2U1`、`MF:17`） | 保留字 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考、保留字和 `MFLEVEL`（日文）：参见 [reference](../../reference/README.md) |
| | 2.2 Update 2 和 2.3（`MF:2.2U2`、`MF:2.3`、`MF:18`） | 保留字 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考、保留字和 `MFLEVEL`（日文）：参见 [reference](../../reference/README.md) |
| | 3.0 和 4.0（`MF:3.0`、`MF:4.0`、`MF:19`） | 手册 ⁷、保留字 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（日文）：参见 [reference](../../reference/README.md) |
| | 5.0（`MF:5.0`、`MF:20`） | 手册 ⁷、保留字 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（日文）：参见 [reference](../../reference/README.md) |
| | 6.0 和 7.0（`MF:6.0`、`MF:7.0`、`MF:21`） | 手册 ⁷、保留字 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（日文）：参见 [reference](../../reference/README.md) |
| | 8.0（`MF:8.0`） | 手册 ⁷、保留字 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ [8.0](https://www.amc.rocketsoftware.co.jp/manuals/VC80/Eclipse/) 的语言参考（日文）：参见 [reference](../../reference/README.md) |
| | 9.0（`MF:9.0`、`MF:22`） | 手册 ⁷、保留字 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（日文）：参见 [reference](../../reference/README.md) |
| | 10.0（`MF:10.0`、`MF:23`） | 手册 ⁷、保留字 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（日文），英文版的部分页面（Qualification、Pointer Dereferencing、USAGE、OCCURS），保留字（英文）：参见 [reference](../../reference/README.md) |
| | 11.0（`MF:11.0`） | 手册 ⁷、保留字 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（日文），保留字（英文）：参见 [reference](../../reference/README.md) |
| | 12.0（`MF:12.0`、`MF:24`；`MF`） | 手册 ⁷、11.0 的保留字 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（英文）：参见 [reference](../../reference/README.md)；[Cumulative Changes 12.0](https://docs-be.rocketsoftware.com/bundle/visualcobol_rn12_120_pdf/raw/resource/enus/visual_cobol_cumulative_changes_sx_to_vc_eclipse_vvc120.pdf) |
| ACUCOBOL-GT | 6 | 手册（部分）³ | ◐ | ✘ | ✘ | – | ✘ |
| `ACU` | 8.1.3 | 手册 ⁸，其 275 张[语法图](compatibility-notes.md#acucobol-diagrams) | ◐ | ✘ | ✘ | – | ◐ [参考手册](http://web.archive.org/web/2022/https://supportline.microfocus.com/documentation/books/acu/813/acugt_reference_manual_v813.pdf)，不含附录 |
| | 9.0 至 10.2 | 发行说明；同 8.1.3（[注](compatibility-notes.md#acucobol-diagrams)） | ◐ | ✘ | ✘ | – | ◐ 发行说明；各版本新增的内容见 [dialect-versions.md](dialect-versions.md)；没有找到 10.1.1 和 10.2.1 的发行说明 |
| RM/COBOL、`RM` | 12 ⁹ | 手册 ⁸ | ✔ | ✔ | ◐ ⁹ | – | ✔ [12](http://web.archive.org/web/20260927113603/https://supportline.microfocus.com/documentation/books/Relativity/v12/rmlangref_e02_v12.pdf) |
| **Fujitsu** | | | | | | | |
| NetCOBOL | 10.2（`FUJITSU:10.2`） | 手册 ⁹ | ✔ | ✔ | ✔ | – | ✔ [语言参考](https://resources.global.fujitsu/software/manual/b1wd-1361/03z001/b1wd-1361-03z0.pdf) |
| `FUJITSU`、`FUJITSU64` | 10.4、11.0、11.1、12（`FUJITSU:10.4` ...） | 保留字、发行说明、11.0、11.1 和 12.2 的语法图 | ✔ | ◐ | ◐ | – | ✔ [11.0](https://resources.global.fujitsu/software/manual/b1wd-3304/01enz000/b1wd-3304-01enz0.pdf)、[11.1](https://resources.global.fujitsu/software/manual/b1wd-3304/05enz000/b1wd-3304-05enz0.pdf)、[12.2](https://resources.global.fujitsu/software/manual/b1wd-3477/04enz000/b1wd-3477-04enz0.pdf)；✘ 10.4 |
| | 13（`FUJITSU:13`） | 用户指南 ⁹ | ◐ | ◐ | ◐ | – | ◐ [用户指南](https://resources.global.fujitsu/software/manual/b1wd-3698/01z000/b1wd-3698-01z0.pdf) |
| NetCOBOL for .NET | | 个别子句 | ✘ | ✘ | ✘ | – | ✘ |
| **Hitachi** | | | | | | | |
| COBOL2002、`HITACHI`、`HITACHI64` | 未记录 ⁹ | 手册、拡張仕様編 04-70 的语法图 | ✔ | ✘ | ✔ | – | ◐ 仅扩展部分：[04-70](https://itpfdoc.hitachi.co.jp/manuals/3021/3021360560/H0360560.PDF)、[01-02 至 03-05](https://itpfdoc.hitachi.co.jp/manuals/3020/30203D45Q0/B03D45Q0.PDF) |
| **HP** | | | | | | | |
| NonStop COBOL | TNS/E | 手册 | ✔ | ✔ | ✘ | ✘ | ✔ [手册](https://support.hpe.com/hpesc/public/api/document/a00022741en_us) |
| `TANDEM` | TNS、TNS/X | 无 | ◐ | ◐ | ✘ | ✘ | ✔ TNS/X：同一手册；✘ TNS |
| **开源** | | | | | | | |
| GnuCOBOL | OpenCOBOL 1.1、GnuCOBOL 2.0 | 手册（部分） | ◐ | ◐ | ◐ | ✘ | ◐ [1.1](https://gnucobol.sourceforge.io/guides/OpenCOBOL%20Programmers%20Guide.pdf)、[早期 2.0 的文法](https://gnucobol.sourceforge.io/guides/grammar.pdf) |
| `GC` | 3.2 | 手册和编译器 | ✔ | ✔ | ✔ | ✔ ¹⁰ | ✔ [手册](https://gnucobol.sourceforge.io/)，3.2-dev 版 |
| | 其他 | 无 | ◐ | ◐ | ◐ | ✘ | ✘ |
| **标准** | | | | | | | |
| ISO COBOL | 1968、1974 | 无 | ✘ | ✘ | – | – | ✘ |
| `ISO` | 1985（`ISO:1985`）¹¹ | NIST 测试套件、2014 年的草案 | ✔ | ◐ ¹² | ◐ ¹¹ | ◐ ¹³ | ✔ [作为 FIPS 21-2](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf) |
| | 2002（`ISO:2002`） | 2014 年的草案 | ✔ | ✔ | – | ◐ ¹³ | ◐ [2001 年的草案](http://web.archive.org/web/2002/http://www.ncits.org/tc_home/j4htm/iso_iec_fcd1989.pdf) |
| | 2014（`ISO:2014`） | 草案 | ✔ | ✔ | – | ◐ ¹³ | ◐ [2009 年的草案](http://web.archive.org/web/20110721193009/http://www.cobolstandard.info/j4/files/std.zip) |
| | 2023（`ISO:2023`） | 已公布的变更列表 | ◐ | ✘ | – | ✘ | ◐ [样本](https://cdn.standards.iteh.ai/samples/74527/8c3bd1fa28cd4ba8b3786298facf714a/ISO-IEC-1989-2023.pdf)，仅目录 |

`IBM` 之类是 `--dialect` 接受的值。

只作为旁证、不作为方言版本使用的手册：IBM COBOL for Linux on x86 1.2 的 Language Reference SC28-3117-01 和 Programming Guide SC28-3118-01（见 [reference](../reference/README.md)）。它的术语表把列定义为字节位置（第 648 页），并且可以编译 UTF-8 源程序（第 201 和 205 页），这支持了 UTF-8 源程序按字节计列（[input.md](input.md#源程序的编码)）。它不是 `IBM` 方言，`IBM` 方言是 Enterprise COBOL for z/OS。

¹ 来自语言参考和迁移指南，包括更新（PTF）为各版本添加的内容。随某次更新引入的内容被视为从该版本一开始就有。

² 指令 `MFLEVEL`（11.0 起为 `LANGLEVEL`）的级别（HRCDRHCDIR4E）。每个有自己保留字表的产品是一个版本（`MF:NE4.0`）；级别代表其中最新的产品（`MF:12` 即 `MF:NE5.1`），没有产品的级别取最近的产品。列表：[dialect-versions.md](dialect-versions.md)；详情：[compatibility-notes.md](compatibility-notes.md#note-2)。

³ 其余部分属于常识，因此警告比应有的要少。

各方言已转写的语法图，按其手册的各部分列出每张图的页、版本、规格以及严格模式检查的内容：[syntax-diagrams.md](syntax-diagrams.md)。

对 Micro Focus，语法依据这里有的语言参考：3.0 到 11.0 的全部语法图都已与语法对照，并写成由测试 `diagrams_of_micro_focus` 检查的规格；3.0 之前仍是“部分”：它们的语言参考只有一部分，而且语法图都只是图片，还没有转写。哪些书有或没有、各语法图改变了什么：[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)。

IBM Enterprise COBOL for z/OS 语言参考（4.2、5.2 及 6.1 至 6.4）的语法图以同样的方式转写，由测试 `diagrams_of_ibm` 检查。已转写：300 个中的 298 个（99.3%，2026-12-18），全部九个部分及附录；剩下的 2 个属于 `no-rule`。`NUMVAL` 和 `NUMVAL-F` 的实参、assignment-name 以及文件环境变量的内容对照运行时检查。方法以及语法从中得到的内容见 [compatibility-notes.md](compatibility-notes.md#ibm-diagrams)。

《COBOL2002 言語 拡張仕様編》04-70（3021-3-605-60）的格式以同样的方式转写，由测试 `diagrams_of_hitachi` 检查。已转写：348 个中的 348 个（100%，2026-12-18），第 1 至 25 章。这本书只有扩展部分；标准部分《COBOL2002 言語 標準仕様編》只以 CD-ROM 发行，无法获得，所以它的格式不计入。方法以及语法从中得到的内容见 [compatibility-notes.md](compatibility-notes.md#hitachi-diagrams)。

⁴ 所有版本均为 ◐。严格模式按各级别区分。语法图的测试测量级别 19 至 22（3.0 至 9.0），以及 10.0 至 12.0 的最新级别 `MF`；只有 10.0 才有的级别 23 不单独测量：每个级别必须依据规格的版本和变更列表，报告只有后来或其他版本的语法图才能构成的句子。3.0 至 12.0 中还没有哪个级别能全部报告。测试 `diagrams_of_micro_focus` 打印每个级别报告了多少并加以固定（`crates/cobaltite-parser/tests/diagrams.rs` 中的 `MF_STRICT`，2026-12-22）：

| 版本 | 级别 | 严格模式 | 已报告的检查 | 有出处的例外 | 缺口 |
| --- | --- | --- | --- | --- | --- |
| 3.0、4.0 | `MF:19` | ◐ | 296 / 542（54.6%） | 169 | 77 |
| 5.0 | `MF:20` | ◐ | 216 / 389（55.5%） | 100 | 73 |
| 6.0、7.0 | `MF:21` | ◐ | 165 / 350（47.1%） | 140 | 45 |
| 8.0、9.0 | `MF:22` | ◐ | 107 / 296（36.1%） | 152 | 37 |
| 10.0、11.0、12.0 | `MF` | ◐ | 26 / 106（24.5%） | 71 | 9 |

- 一项检查是其他级别的版本能构成、而本级别的版本不能构成的句子；一个句子对每个级别只计一次。
- 自 2026-12-22（T0102）起，每个级别的检查包括 3 个只有 Enterprise Developer 2.1 至 2.3 的图能构成的句子（规格 `@2.1-…`、`@2.2U2`、`@2.3`），都是有出处的例外：INHERITS 之后的多个类型说明符、FOR interface-name、NUMERIC SIGN IS TRAILING SEPARATE。2.x 的规格在 2.1 的正文指同一项时用 3.0 的操作数名称（HRLHLHPDF60B 和 60C），并按 3.0 的方式读 RM/COBOL 2.0 版一章的大括号（短语跟在 identifier-1 之后），因此没有检查只因命名或画法而不同。
- 有出处的例外是级别有意不报告的句子，其 `known:` 行注明了页面：
  - `flagged (sourced)`：该级别的其他页面、规则、示例或变更列表有其图中缺少的语法（同一版本的托管 COBOL 参考、Cumulative Changes 12.0、`CALL` 的一般规则 HRLHLHPDF804）；
  - `flagged (elsewhere)`：由分析报告（用 `::` 限定、指针解引用），或程序不写一个会被报告的句子就无法写出它（cd-name，因为通信节被拒绝）。
- 缺口（未完成项见 [todo.md](../todo.md)）是级别接受、但其版本的任何页面都没有的语法：
  - 只有 12.0 或 9.0 的 JVM COBOL 参考画出的托管语法（`PERFORM … UNTIL EXIT`、`PERFORM USING`），在之前的级别；
  - 7.0 的 `INSPECT … BEFORE x OR y`，在级别 19 和 20；
  - 只有 3.0 和 4.0 画出（在 ANS85 的框中）的不带 `TO` 的 `ADD`，在级别 20 及以后；
  - `OBJECT` 的 `IMPLEMENTS` 不带句点（12.0），以及 `XML GENERATE` 的 suppress 短语中的 `CONTENT`（IBM），在之前的级别；
  - 5.0 画出的语法，在级别 19：`COMPUTE … EQUALS`、不带 `NAMED` 的 `EXHIBIT`、`EVALUATE` 的布尔主体、`ENTRY` 中的助记名、不带 `OF` 的 `GOBACK GIVING ADDRESS`、`XML GENERATE` 中不带 `WHEN` 的 `SUPPRESS` identifier-8；以及文件描述中的 `STATIC` 或 `VOLATILE`。
- 不计入：`FLAG` 的检查，它们属于 `FLAG` 的方言而不是级别；部分版本的级别 16 至 18。
- 3.0 之前的语言参考只有一部分，语法图都只是图片，所以这些级别依据保留字、变更列表和语法的部分标记。
- 级别没有缺口时严格模式为 ✔。数字一变测试就失败，所以本表随之更新。详情：[compatibility-notes.md](compatibility-notes.md#note-4)。

⁵ 每个版本取其产品自己的保留字表（`words/mf`），`MF"n"` 选择到该级别为止的词（HRCDRHCDIR4E）。级别 1 至 9 采用 HP MPE/iX 5.0 版 COBOL for UNIX 的语言参考附录 D 的表，它给出每个词的级别；3.2 采用该表，并加上和去掉其发行说明（`changes.1`）所说的词；10.0 至 12.0 采用其语言参考的英文表，因为 amc 上 10.0 和 11.0 的表就是 8.0 的表。◐：在查过的所有手册和存档中都找不到自己的表，所以级别 13 至 15 采用 Net Express 5.0 的表，加上指南「Upgrading to Visual COBOL」列为在 14 和 15 新增的词。详情：[compatibility-notes.md](compatibility-notes.md#note-5)。

⁶ `THREAD-POINTER` 与地址一样长；含 `FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER` 或 `SEMAPHORE-POINTER` 的数据项被拒绝，因为没有手册给出其大小。◐：级别 1 至 9 和 13 至 15 没有自己的语言参考，采用最近版本的布局；3.2 的语言参考尚未就布局做过对照。详情：[compatibility-notes.md](compatibility-notes.md#note-6)。

⁷ 3.0 至 11.0 语言参考的全部语法图都已与语法对照（2026-12-17，见[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)），只有 10 张图无法获得（Enterprise Developer 5.0 的 6 张、Visual COBOL 8.0 的 1 张，以及 3 张并非图片的）。

9.0 到 12.0 已完整：除有出处的例外外，其级别接受由其语法图生成的每个句子。3.0 到 8.0 仍有缺口（其级别不接受的、由它自己的语法图生成的句子）或缺失的图。测试 `diagrams_of_micro_focus` 打印每个版本的覆盖率并把它固定下来（`crates/cobaltite-parser/tests/diagrams.rs` 中的 `MF_COVERAGE`，2026-12-22）：

| 版本 | 级别 | 语法 | 没有缺口的语法图 | 被接受的句子 | 有出处的例外 | 缺口 | 缺失的图 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3.0 | `MF:19` | ◐ | 584 / 586 | 4479 / 4578 (97.8%) | 84 | 15 | 1 |
| 4.0 | `MF:19` | ◐ | 507 / 509 | 4061 / 4132 (98.3%) | 56 | 15 | 3 |
| 5.0 | `MF:20` | ◐ | 600 / 601 | 4573 / 4658 (98.2%) | 83 | 2 | 6 |
| 6.0 | `MF:21` | ◐ | 613 / 614 | 4671 / 4755 (98.2%) | 82 | 2 | 0 |
| 7.0 | `MF:21` | ◐ | 617 / 618 | 4711 / 4795 (98.2%) | 82 | 2 | 0 |
| 8.0 | `MF:22` | ◐ | 625 / 625 | 4815 / 4897 (98.3%) | 82 | 0 | 1 |
| 9.0 | `MF:22` | ✔ | 631 / 631 | 4827 / 4908 (98.3%) | 81 | 0 | 0 |
| 10.0 | `MF` | ✔ | 629 / 629 | 4830 / 4912 (98.3%) | 82 | 0 | 0 |
| 11.0 | `MF` | ✔ | 687 / 687 | 5593 / 5682 (98.4%) | 89 | 0 | 0 |
| 12.0 | `MF` | ✔ | 647 / 647 | 4950 / 5032 (98.4%) | 82 | 0 | 0 |

- 有出处的例外是级别有意不接受的句子，其 `known:` 行写明说明原因的页面：
  - 页面只在某个指令（`OSVS`、`DOSVS`、`VSC2`、`PREPROCESS(BASIS)`、`LIBRARIAN` 或 `PANVALET`）下才有的语法：测试检查级别在 `$SET OSVS` 之后接受它；
  - 其他页面纠正了的图的笔误，或只有图能生成、而规则禁止的句子（如语句写在同一行的 `INSERT`，写在 BASIS 机制所没有的自由格式中的 `BASIS`、`DELETE` 和 `INSERT`，或写在没有第 8 列的自由格式中的 `++INCLUDE`）。
- 缺口（在 [todo.md](todo.md) 中待办）：
  - 3.0 和 4.0，15 个句子：托管 COBOL 参考所画的没有 `DELIMITED` 的 `STRING` 和 `REWRITE … FROM` 字面量（GUID-F9CE37EA、GUID-7FC564F6）；严格模式按级别判断，分不清托管代码和本机代码；
  - 5.0 到 7.0，2 个句子：既没有数据部首部、也没有其节首部的工作存储项（GUID-CDE1F36E）。
- 不计入：被所在页面的规则拒绝的句子（`known: … | refused`），以及运行时给出的字符串（`check:`）。“缺失的图”不含列表中并非图片的行（按钮、`about:blank`、脚本）。
- 版本没有缺口且没有缺失的图时，“语法”为 ✔。数字一变测试就失败，因此此表随之更新。

⁸ 手册中未提及的内容被标记为缺失。ACUCOBOL-GT 的函数和保留字在另一本书中，我们没有这本书，因此对这些没有警告。ACUCOBOL-GT 的窗口和控件只认识一部分。

⁹ 所依据的手册：

- RM/COBOL：Language Reference Manual 第二版，以及 Micro Focus 的 Syntax Summary。
- Fujitsu：NetCOBOL V10.2 的 COBOL文法書（B1WD-1361-03Z0）和 V13 的 ユーザーズガイド（B1WD-3698）。
- Hitachi：言語 拡張仕様編（3021-3-605-60）和 使用の手引。

RM/COBOL 的布局来自其 User's Guide 第二版的附录 C（规则 `RM`）：

- `COMP` 每字节一位数字，另有一个符号字节。
- `COMP-1` 占两字节。
- `COMP-6` 每字节两位数字，不带符号。
- 带 `SYNCHRONIZED` 的数据项会被拒绝，因为它把任何用法的数据项补齐到偶数长度（Language Reference Manual，pp. 139–140），而规则无法表达这一点。

RM/COBOL 的特殊寄存器都有（pp. 14–21）：

- 表的 `COUNT`、`COUNT-MAX` 和 `COUNT-MIN`。
- 按图形的 `HIGHEST-VALUE` 和 `LOWEST-VALUE`，按字节的 `MAX-VALUE` 和 `MIN-VALUE`。
- `INITIAL-VALUE`。没有 `VALUE` 的组项和数字编辑项的 `INITIAL-VALUE` 会被拒绝：手册没有说明它是什么。
- `PROCEDURE-NAME`、`PROGRAM-ID`。
- `WHEN-COMPILED`（“hh.mm.ssMmm dd, yyyy”，即 User's Guide p. 334 的默认格式；`VALUE` 子句中的不支持）。
- `ADDRESS` 和 `LENGTH` 之后除 `OF` 外也可用的 `IN`。

RM/COBOL 的 `LIKE` 条件也有（pp. 209–217）：

- 模式可以是字面量或字母数字数据项，数据项末尾的空格不属于模式（User's Guide，p. 355）。
- 指针中的模式（只有 `C$CompilePattern` 会生成）和 `START ... WHILE` 中的 `LIKE` 不支持。
- 字符是 Unicode 码位 00h 到 FFh。
- 结果取决于手册没有说明的内容时，运行会出错终止：`CASE-INSENSITIVE` 是否把 80h 到 FFh 的字母视为另一种大小写的字母，以及 A7h、AAh、ADh、B6h 和 BAh 的类别按哪个 Unicode 版本（它们在 Unicode 4.0 和 6.1 中有变化）。

`SYMBOLIC CHARACTERS` 的符号字符（pp. 26、73）在所有方言中都是表意常量，`ALL` 之后也是：即按字节顺序或 `IN` 之后的字母表，从 1 开始数到该位置的字符。

¹⁰ 在其默认配置下，64 位。不适用于 `-std=ibm`、`-std=mf` 等选项，这些选项以其他大小存储二进制数据项。

¹¹ 程序可以按此标准执行。标准将布局留给编译器决定，因此布局采用 GnuCOBOL 的，`cobaltite layout` 用 `!` 标出依赖于此的内容。这些规则以及每条规则的依据，见 [ISO1985.toml](../../crates/cobaltite-rules/rules/ISO1985.toml)。

¹² GnuCOBOL 与 IBM 手册一致的那些。

¹³ 使用 GnuCOBOL 3.2 及其选项 `-std=cobol85`、`-std=cobol2002` 和 `-std=cobol2014`，在其测试套件的程序上比较。大多数差异是标准中没有、而严格模式未报告的语法。

### 预编译器

预编译器、编译器、方言与数据库之间的关系，见 [precompilers.md](precompilers.md) 中的图。

Oracle 的 Pro\*COBOL 用 `--sql oracle`（`sql = "oracle"`）处理。`--sql oracle:8.0.5`（`sql = "oracle:8.0.5"` 或 `pro-cobol = "8.0.5"`）为严格模式选择版本（注 ¹⁵），否则接受所有版本的 SQL，所以每一行说明该版本的程序能被理解到什么程度。各列与上表相同，另加 **运行**：`--input` 按[描述](input.md#sql)中的回答执行其 SQL 能到什么程度。

| 预编译器 | 版本 | 语法依据 | 严格模式 | 保留字 | 运行 | 参考资料 |
| --- | --- | --- | --- | --- | --- | --- |
| Pro\*COBOL | 1.8（Precompilers 1.8） | 手册（部分）¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ Supplement 和 Programmer's Guide，HTML（[参考资料](../../reference/README.md)） |
| | 8.0.5、8.1.5、8.1.6 和 8.1.7 ¹⁸ | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../reference/README.md) |
| | 9.0、9.2 | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../reference/README.md) |
| | 10.1、10.2 | 手册 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../reference/README.md)，另有日文版 |
| | 11.1、11.2 ¹⁸ | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../reference/README.md)；日文版有 11.2，以及 11.1 的 8 章 |
| | 12.1、12.2 | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../reference/README.md)，另有日文版和发行说明 |
| | 18、19 | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../reference/README.md)，另有日文版和发行说明 |
| | 20、21 | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../reference/README.md)；20 另有日文版，21 另有发行说明 |
| | 23 | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../reference/README.md)，另有发行说明 |
| | 26 | 10.2 的手册；部分内容依据本版及其语法图 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../reference/README.md)，另有日文版 |
| Micro Focus 的 COBSQL（`PREPROCESS(cobsql)`） | Visual COBOL 和 Enterprise Developer 3.0 至 12.0 | 同 Pro\*COBOL | 同 Pro\*COBOL | 同 Pro\*COBOL | ◐ 按 Pro\*COBOL 执行，带 END-C 与 ENDP 之间的选项 (qfm1742952511753)；拒绝：USAGE COMP、COMP-4 和 BINARY 的项 (fcx1742952535182, wsr1742952511382)，NOMAKESYN 和 KEEPCOMP (vue1742952535100)，SQLCA、ORACA 和 SQLDA 的字节，以及 [COBSQL](#cobsql-of-micro-focus) 列出的其他内容 | ✔ Visual COBOL 12.0 的页面（[reference](../reference/README.md)） |

¹⁴ 语法和执行的内容依据 10.2 的 Programmer's Guide，文档中引用的页码（G）出自此书。在它不清楚或没有说明的地方，查阅了其他版本，[input.md](input.md) 在各处写明了查过哪些：例如伪类型、`WHENEVER ... DO CALL`，以及依据 26 的语法图的 `COMMIT ... RELEASE`。Precompilers 1.8 只在这类地方查阅。

¹⁵ 用 `--strict` 时，`--sql oracle:V`（`cobaltite.toml` 中为 `sql = "oracle:V"` 或 `pro-cobol = "V"`）报告版本 V 之后才有的内容，并注明出处页码（解析器的测试 `versions_of_pro_cobol`）。只写 `--sql oracle` 即为 26。报告的内容：

- 各版指南中嵌入式 SQL 语句的附录和新功能列表所列的语句、子句和伪类型。
- `DECLARE CURSOR` 的 `WITH HOLD`（8.0.5）。
- SQL99 的连接（11.1）。
- SQL Language Reference 11.1 附录“Oracle and Standard SQL”中的 SQL99 形式（按最早有该形式的版本的 SQL Reference），以及在所有版本中的 `SUBSTRING`、`POSITION` 和表别名前的 `AS`（[input.md](input.md#procobol-的-sql-中的-sql99)；测试 `forms_of_sql99_of_pro_cobol`）。
- 同样语句中 Oracle 自己的 SQL，从 `SAMPLE`（8.1.5）到 `QUALIFY`（26），以及 `REGEXP_LIKE`（10.1）、`LISTAGG`（11.2）、`CONTAINERS`（12.1）、带自身子句的 JSON 函数和 `JSON_EQUAL`（12.1、12.2、18、19、20）、`SHARDS`（18）、分析视图（12.2、18）和 `BOOLEAN`、`VECTOR_EMBEDDING` 及向量距离运算符（23），按最早有该形式的版本的 SQL Reference（[input.md](input.md#procobol-中-oracle-自己的-sql)；测试 `oracle_sql_of_pro_cobol`）。
- `JSON_VALUE`、`JSON_QUERY` 和 `JSON_EXISTS` 的每个子句，按最早有该子句的版本的 SQL Language Reference，从 12.1 到 23；在 PL/SQL 块中从 12.2 起。
- PL/SQL 块中各 PL/SQL 版本新增的内容，从 8.0（嵌套表、`VARRAY`、LOB 类型）到 23（`CASE` 中的值列表、`VECTOR`），以及在每个版本中匿名块不能有的内容，如 `PIPELINED` 或 `PRAGMA SERIALLY_REUSABLE`（[compatibility-notes.md](compatibility-notes.md#blocks-of-plsql-by-version)）。
- SQL Language Reference 26 第 7 章中其他带有自身子句的函数，如 `EXTRACT`（9.0）、XML 函数（9.2 至 11.1）、数据挖掘函数（10.2 至 12.2）、`IGNORE NULLS` 和 `RESPECT NULLS`（10.1、11.2）、`ON CONVERSION ERROR`（12.2）和 `GRAPHQL`（26），规则相同（同一测试）。
- `VAR` 的 `BOOLEAN`（23），`REQUEST BEGIN` 和 `REQUEST END`（23.6）。
- `DECLARE TABLE` 各列中 Oracle 的内置数据类型（按最早有该类型的版本的 SQL Reference；`MLSLABEL` 只到 8.0.5）。
- 数据库对象的名字长度：12.2 之前超过 30 字节、从 12.2 起超过 128 字节的会被报告，语法取作字符串之处（如 SELECT 的列表）写在双引号中的名字也一样（10.2 版指南“Delimiters”，2-10；`WHENEVER ... DO CALL` 的子程序除外，8-13；测试 `names_in_quotation_marks_of_pro_cobol`）。

另外：

- 没有 `--sql oracle` 时，无论哪种方言都报告伪类型。
- 从 11.1 起，没有 COMMON_PARSER=YES（默认为 NO；11.1 版指南 2-8、14-13）时会报告连接以及 SQL99 新增的形式，该选项由 `precompiler-options` 和 `--precompiler-option` 给出。
- 11.1 之前的 COMMON_PARSER 以及写在 EXEC ORACLE OPTION 中的 COMMON_PARSER（那里不能写）会被拒绝（测试 `options_of_pro_cobol_in_strict_mode`）。
- ✔：本注释中已没有待做的内容。按决定不报告的，是无法与名字或用户函数区分的写法；预编译器接受它们，由数据库判断（[input.md](input.md#procobol-中-oracle-自己的-sql)）：
  - 括号中只有表达式的函数调用，可能是用户自己的函数；
  - 10.1 之前的 `CONNECT_BY_ISCYCLE` 和 `CONNECT_BY_ISLEAF`，以及 23 之前作为值的 `TRUE` 和 `FALSE`，可能是名字；
  - 按别名或位置的 `GROUP BY`（23），其语法（名字或常量）与旧发行版相同；
  - SQL 宏的调用，与任何函数的调用相同。它的声明，即程序嵌入的 `CREATE FUNCTION` 中的 `SQL_MACRO`，会被报告（19；带 `SCALAR` 或 `TABLE` 的为 21）。
- 其他 SQL/JSON 函数和条件，如 `JSON_TABLE` 和 `IS JSON`，连同每个子句，按首次出现的发行版报告。在 PL/SQL 块中，还报告该版本的 PL/SQL Language Reference 禁止在表达式中使用的内容（12.2 的 2-46 到 21 的 3-46；[compatibility-notes.md](compatibility-notes.md#the-other-sqljson-functions)）。
- 语法不认识的 SQL 会被跳过并报告，与其他预编译器相同。

各版本增加了什么：[compatibility-notes.md](compatibility-notes.md#note-18)。

¹⁶ 已检查所有版本（[input.md](input.md#procobol-的关键字用作名字)）：

- Pro\*COBOL 的关键字（附录 B 或 C）用作名字不会被拒绝，因为禁止这样做的 8.1.5 到 26 的指南自己就有这些名字的宿主变量。
- 同一发行版的 PL/SQL 保留字，在 SQL 中不加双引号地用作数据库对象的名字时，`--strict` 会报告，因为 Pro\*COBOL 在那里拒绝它们，表达式中的列也是如此，但作为保留字的伪列（如 SYSDATE）除外（SQLCHECK，10.2 版指南 14-28；解析器的测试 `reserved_words_of_pro_cobol`）。
- 遵循 `precompiler-options`、`--precompiler-option` 和 EXEC ORACLE OPTION（从该处起）的 SQLCHECK：1.8 和 8.0.5 的 SQLCHECK=NONE 时不报告它们，从 8.1.5 起没有 NONE，因此拒绝（8.0.5 版指南 7-35；10.2 版 14-28）。
- SQLCHECK=SYNTAX（默认）下报告 PL/SQL 块，因为 "PL/SQL blocks are not allowed"；SEMANTICS 下按 DECLARE TABLE 检查 SELECT、INSERT、UPDATE、DELETE 和游标查询中的表和列，没有 USERID 时报告未被声明的表（14.7.54，GUID-314BF652；D.3.1.2，GUID-5667B44F；[input.md](input.md#procobol-的-sqlcheck)，测试 `sqlcheck_semantics_of_pro_cobol`）。
- PL/SQL 9.0.1 的列表在 TYPE 之后中断，之后采用 8.1.6 和 9.2 的词（测试 `options_of_pro_cobol_in_strict_mode`）。

¹⁷ 各版本相同：

- 查询、游标、宿主表、动态 SQL、事务、LOB、运行时上下文、SQLCA 和 ORACA，以及[选项](input.md#procobol-的选项)，都按描述中的回答执行。
- 指南第 14 章的每个选项各有决定：只影响列表、生成的代码、预编译时检查或速度的选项不起作用；AUTO_CONNECT、CHARSET_PICX、CHARSET_PICN、DATE_FORMAT、DB2_ARRAY、HOST、MAX_ROW_INSERT、NLS_LOCAL 和 PICN_ENDIAN 只接受默认值；INCLUDE 给出 `EXEC SQL INCLUDE` 的文件夹（[INCLUDE](input.md#procobol-include-option)）；其他取值以及 INAME、CONFIG 都附理由和页码被拒绝，不是选项的名称和有歧义的缩写也一样，没有歧义的缩写则是它所代表的选项，取 YES 或 NO 的选项也接受 TRUE、FALSE、1 和 0（26，14.3、14.7、14.8；[表](input.md#procobol-的选项)）。不起作用的选项只接受其页面上的值（19c，14.7；测试 `values_of_the_options_which_do_nothing`）。
- 或由 Oracle Database 执行：CONNECT、逐行取的查询和游标、DML、COMMIT 和 ROLLBACK、PL/SQL 块及其游标变量、方法 1 到 4 的动态 SQL 以及 ANSI 动态 SQL 的描述符，解释器和编译后的程序都可以（[Pro\*COBOL 的数据库](input.md#procobol-的数据库)）。
- 有数据库时，每个会话的语言和地区取描述文件中 NLS_LANG 的值，没有时取实例的值，而不是进程环境或 JVM 的（GUID-86A29834、GUID-1344B558）。SQLERRMC、SQLERRML 和 `CALL "SQLGLM"` 按 NLS_LANG 字符集的字节计数（19，8.3.4.4，8-11）。Cobaltite 像 OCI 一样以该字符集连接，宿主变量的字节原样发送、原样接收，字符集相同的数据库会原样保存（GUID-372A5104）；使用 PL/SQL 解释器时，这时会改变的字节被拒绝。缺少第二个字节的 JA16SJIS 首字节（PL/SQL 解释器和应答把它作为字符接收）按 Oracle 经 OCI 的转换处理，对全部 55 个首字节实测：与不能跟随它的字节合成一个 U+FFFD，在文本末尾时丢弃；单独的首字节被拒绝，PICX=VARCHAR2 的 `PIC X` 末尾空格之前的首字节则因先从字节中去掉空格而位于末尾，与 Pro\*COBOL 相同（PICX=VARCHAR2，14-25，T0342）（T0335，[input.md](input.md#字符集)）；Java 也一样，但它发送字符，所以在其他字符集的数据库上也拒绝单独的首字节，而 Oracle 会把它变成 NULL（T0337）。在 AL32UTF8 数据库上，Java 与 `run` 一样以 oracle.sql.CHAR 发送字节（T0292，也包括不是字符的字节，T0323），并用 `getBytes` 取得字节（T0314，见[证据](evidence.md#jdbc-bytes)），但在 PL/SQL 块的宿主变量和宿主表中，会改变时拒绝（[与数据库相同的字符集](input.md#与数据库相同的字符集)）。在 JA16SJIS 数据库上 JDBC 驱动会转换字节，因此 Java 在那里按字符发送，并拒绝不能从字符还原的字节；查询的 CHAR 和 VARCHAR2 列由服务器按存储的字节给出（UTL_RAW.CAST_TO_RAW，GUID-E837A246，T0337），RETURNING 的文本和块在宿主变量或宿主表中返回的值也按其字节取得（DUMP、UTL_RAW.CAST_TO_RAW，T0353，T0358），并拒绝消息和列名中有多个码位的字符；CLOB 和国家字符数据以 Oracle 给出的唯一码位取回，与 `run` 相同（T0293，T0323，tests/oracle-sjis）。LONG 列和游标变量在 Java 中也通过 DBMS_SQL 按其字节取得（TO_CURSOR_NUMBER、COLUMN_VALUE，T0357），LONG 最多 32767 字节。Java 拒绝：超过 32767 字节的 LONG、可滚动游标的 LONG 或与 CHAR、VARCHAR2、LONG、NUMBER 以外类型的列并列的 LONG、与这种列并列的游标变量的 CHAR 数据、块整体使用的宿主表和带文本的 CALL，JDBC 驱动只按字符给出它们，服务器会丢掉末尾的 JA16SJIS 首字节（GUID-B53EF51C，T0328，T0353，[证据](evidence.md#ja16sjis-round-trip)）。在这样的数据库上，语句文本中含有源程序编码里不止一个码位的字符（例如 ≒，Shift_JIS 的 X'81E0' 和 X'8790'）时拒绝执行，因为 Pro\*COBOL 发送的是源程序的字节；Java 相同。
- PICX 决定 `PIC X` 宿主变量的发送方式：默认的 CHARF 带着末尾空格，发往数据库时作为与数据项同样大小的 CHAR，Oracle 与 CHAR 比较时补空格；VARCHAR2 去掉末尾空格，作为 VARCHAR2 发送（Pro\*COBOL Programmer's Guide 10.2，4-23，14-25；T0352）。宿主表的元素相同；ANSI 描述符的 TYPE 和 SQLDA 的 BNDDVTYP 决定其值的发送方式（VARCHAR2（1）去掉空格，LONG（8）和 CHARF（96）保留，CHARF 作为 CHAR）。Java 相同（setFixedCHAR；字节原样发送时在语句文本中转换为 `CHAR(n BYTE)`，超过 2000 字节或以单独的 JA16SJIS 首字节结尾时拒绝）。尚未如此的：在 PL/SQL 块中标量带着空格但作为 VARCHAR2 发送（todo.md）。CONNECT 的用户名和密码不带末尾空格。
- `PIC N` 宿主变量作为 NVARCHAR2 发送给数据库，因为默认的 CHARSET_PICN=NCHAR_CHARSET 按服务器的国家字符集转换它（26，14.8.5；12.2，4.9.6.2，4-34）：它的每个字符都能到达数据库，包括 NLS_LANG 字符集没有的字符；解释器、编译后的程序、PL/SQL 解释器和 Java 都相同。拒绝：PL/SQL 块中的 `PIC N` 宿主表。数据库放入 `PIC N` 的值也以国家字符集传来：SELECT INTO、FETCH（游标变量在其第一个 FETCH 时也是，10.2，6-25）和 RETURNING 把列定义为国家字符（14.8.5），所以没有字符变成 NLS_LANG 的替换字符；拒绝：LONG、LONG RAW 或 CLOB 放入 `PIC N`，另一个 FETCH 放入 `PIC N` 的列 FETCH 到 `PIC X`、ANSI 描述符或 SQLDA，游标变量的后续 FETCH 以不同于第一个 FETCH 的方式放入列，以及 NLS_LANG 缺少数据库的字符时 GET DESCRIPTOR 取出的 ANSI 描述符 CHAR 数据放入 `PIC N`（[字符集](input.md#字符集)，T0282，T0324，T0332）。游标变量的 DATE、RAW、BINARY_FLOAT 或 BINARY_DOUBLE 放入 `PIC N` 和 `PIC X` 时，Java 给出相同的文本，尽管 JDBC 驱动不会重新定义它的列（[java.md](java.md)，T0344）。
- `CALL "SQLROWIDGET"` 也可用于默认运行时上下文，即空地址（方言允许时的 `NULL`，如 GnuCOBOL，或 `OMITTED`）或 `BY VALUE` 的 0（G 10.2，4-27），在解释器和编译后的程序中可用，Java 尚不支持（[input.md](input.md#sqlrowidget)）。
- 语句的文本以其在 NLS_LANG 字符集中的字节发往数据库：X'8790' 原样发送，而不是 X'81E0'（4-33，GUID-372A5104），动态 SQL 用宿主变量的字节，静态 SQL 用源程序的字节。不是字符的字节被拒绝；同一文本中一个字符的两个码位只在数据库字符集与 NLS_LANG 相同时拒绝，因为那样的数据库会区分它们。数据库字符集不同时 Java 也一样，因为数据库把每个码位转换为其字符；数据库字符集与 NLS_LANG 相同时，Java 拒绝含这种码位的文本，因为 JDBC 只以 String 接收语句文本（[与数据库相同的字符集](input.md#与数据库相同的字符集)）。
- 静态语句的文本不从源程序编码转换：含 ASCII 以外的字符时，只有 NLS_LANG 的字节就是源程序的字节时才执行（Shift_JIS 配 JA16SJIS(TILDE)，EUC-JP 配 JA16EUC(TILDE)）；UTF8 和 AL32UTF8 时不论源程序编码都拒绝（GUID-E8EED541），其他字符集时拒绝（GUID-50BE1BB8，没有页面说明会怎样），没有 NLS_LANG 时也拒绝；解释器、编译后的程序和 Java 相同（[input.md](input.md#与数据库相同的字符集)，T0301）。
- 源程序和 `EXEC SQL INCLUDE` 成员的各行（COPY 的副本文件除外，GUID-0499C071）按 Pro\*COBOL 的 FORMAT 和 IRECLEN 读取：FORMAT=ANSI（默认）时只接受 FIXED 格式，FORMAT=VARIABLE（从 11.1 起）时为 VARIABLE 格式，第 IRECLEN 列之后不能有文本；否则程序不被执行。列和 IRECLEN 按 `--encoding` 的字节计数（依据是间接的，用户于 2026-12-22 决定；EUC 的半角片假名占两列，测试 `pro_cobol_columns_of_euc_and_shift_jis`）；UTF-8 的源程序从 11.1 起只能有 ASCII，注释也一样（GUID-E8EED541）。块中跨过 6/7、7/8 或 72/73 的字符和制表符被拒绝，但注释行第 7 列之后、跨过 11/12（PCB-00403）以及 SQL 注释中跨过 72/73 的除外（GUID-EA15DD4C；[块中的区边界](input.md#procobol-block-area-ends)）。FORMAT=TERMINAL 和 COMP5 被拒绝（[COMP5 与 FORMAT](input.md#comp5-与-format)；测试 `pro_cobol_format_and_ireclen`、`pro_cobol_line_rules_in_include_members` 和 `input_line_problems_by_counting`）。
- COPY 副本文件中的 `EXEC SQL` 块被拒绝，成员中的副本文件也一样；SQL 语句使用的、在那里声明的宿主变量也被拒绝，因为 Pro\*COBOL 不读取副本文件；当生成的 `item IN group` 对编译器唯一地指称该条目时，那里的数据项不会使宿主变量名产生歧义，否则拒绝（README bug 634854；HRLHLHCLANU045F001）（GUID-0499C071；8.1.6，2-14；8.0.5，2-12；[input.md](input.md#procobol-exec-sql-in-copy)，测试 `pro_cobol_exec_sql_in_a_copybook_of_copy`、`pro_cobol_host_variables_in_a_copybook_of_copy`）。
- ◐：PL/SQL 块由数据库或其回答执行，`plsql = "interpreter"` 时由 Oracle 19、21、23 或 26 的 [PL/SQL 解释器](input.md#plsql-解释器)执行，它目前只做了语言的一部分；块内的 SQL 语句交给数据库，或取描述中的回答。有些语句[被拒绝](input.md#被拒绝的-procobol-语句)。

详情：[compatibility-notes.md](compatibility-notes.md#note-17)。

¹⁸ 各版本的功能不同：8.0.5 没有 LOB、运行时上下文和 ANSI 动态 SQL，8.1.5 不支持多线程（8.1.6 增加了 `ENABLE THREADS`），从 11.1 起 `COMMON_PARSER=YES` 拒绝 `INTO` 中不带冒号的宿主变量；FORMAT=VARIABLE 从 11.1 起才有，之前的版本拒绝它（Programmer's Guide 11.1，14-17）。较晚版本才有的选项在之前的版本被拒绝：PREFETCH 在 8.1 之前（9.2，xli），CHARSET_PICX 和 CHARSET_PICN 在 10.2 之前，DB2_ARRAY、FILE_ID、IMPLICIT_SVPT、MAX_ROW_INSERT、OUTLINE、OUTLNPREFIX、PICN_ENDIAN、RUNOUTLINE 和 STMT_CACHE 在 11.1 之前，CWH_SQL99 在 11.2 之前，PLAN_ 系列选项和 MEMFORPREFETCH 在 12.1 之前（测试 `options_by_release`）。从 11.2 起，除非 CWH_SQL99=NO，ROLLBACK 也关闭 WITH HOLD 的游标；11.2 之前它们保持打开（11.2，What's New xxvii；26，E.14；测试 `cwh_sql99_rollback_closes_held_cursor`、`pro_cobol_release_of_the_command_line`）。详情：[compatibility-notes.md](compatibility-notes.md#note-18)。

Micro Focus 的预编译器 OpenESQL 用 `sql = "openesql"`（`--sql openesql`）选择；无论 `--sql` 是什么，都解析它的 SQL。

| 预编译器 | 版本 | 语法依据 | 严格模式 | 保留字 | 运行 | 参考资料 |
| --- | --- | --- | --- | --- | --- | --- |
| OpenESQL（Micro Focus） | Visual COBOL 11.0；语法图为 Visual COBOL 3.0 到 12.0 和 Enterprise Developer 2.1 到 12.0 | 手册 ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ 需 `sql = "openesql"` 或指令 `SQL` | ✔ 埋め込み SQL 文，日文 HTML（[参考资料](../../reference/README.md)） |

¹⁹ 埋め込み SQL 文（HRDBRHESQLOE01）的每条语句都按其页面的格式和示例解析（测试 `openesql`）；有 `--strict` 时按其所有版本的语法图（87 个规格）检查，其关键字不能作为 SQL 中的名称（测试 `diagrams_of_open_esql`）。`VAR`、`ARRAYLEN` 等其他预编译器的语句会被报告（测试 `other_precompilers_in_open_esql`）。有 `sql = "openesql"` 或指令 `SQL` 时，这些语句用描述中的回答执行；页面没有说明的被拒绝。详情：[compatibility-notes.md](compatibility-notes.md#note-19)。

<a id="cobsql-of-micro-focus"></a>

#### Micro Focus 的 COBSQL

`PREPROCESS(cobsql)`（简写 `P(cobsql)`）现在会被读取，其选项也会被检查；带它的程序按 Pro\*COBOL 程序执行，下面列为拒绝的除外。有了它，Micro Focus 编译器在编译时自己运行 Pro\*COBOL，所以 Oracle 的程序可以在 `$SET` 行里带上预编译器。把这样的程序按 `sql = "oracle"` 运行所需的大部分内容手册都有说明，但还有几点没有说。剩下的工作见 [todo.md](../todo.md)，搜索记录和未说明的几点见 [evidence.md](evidence.md#mf-cobsql)。

已完成的部分（测试在 `crates/cobaltite-rules/tests/cobsql.rs` 和 `crates/cobaltite-interp/tests/cobsql.rs`）：

- 指令按页面所说拆分：到 END-COBSQL、END-C 或 END 为止是 COBSQL 的选项，到 ENDP 为止是 Pro\*COBOL 的选项，指令之前和 ENDP 之后是编译器指令。没有 ENDP 时其余部分都归 COBSQL，不会到达编译器。测试 `cobsql_end_markers`、`cobsql_without_endp`（qfm1742952511753）。
- `$SET` 中的 `NAME=value` 现在会被读取，值和名字由多个记号组成时也一样（`csqlt=oracle8`、`declare_section=yes`）；以前这样的行被悄悄略过。语法仍然读不了的 `$SET` 作为文本保留，并作为无法理解的选项拒绝，不再丢掉。没有 PREPROCESS(cobsql) 接收 `NAME=value` 时，作为无法理解的选项拒绝；对 GnuCOBOL 这与 cobc 3.2 的行为一致（`-std=default` 和 `-std=mf` 下都报 "syntax error, unexpected ="，[evidence.md](evidence.md#mf-cobsql)）。测试 `cobsql_options_with_values_are_read`、`cobsql_values_of_more_tokens`、`unreadable_set_is_refused`、`name_equals_value_in_set_of_gnucobol`。
- 简写 CSQLT、CST、CSP、DEB 和 DIS，以及选项页面中给出的 NO 形式（`cobsql_short_names`，vso1742952352784）。
- COBSQLTYPE：ORACLE、ORACLE8、不指定或错误的值都选择 Oracle；只有最后一个有效，最后一个错误时保留下来，用于 CSQL-I-003 的提示。ORA 和 ORA8 算作错误的值，因为页面只列出 ORACLE、ORACLE8、SYBASE 和 INFORMIX-NEW，尽管 PREPROCESS(cobsql) 的示例写的是 `csqlt=ora`，Oracle 的指南写的是 `CSQLT=ORA8`；它们仍然选择 Oracle。SYBASE 和 INFORMIX-NEW 被拒绝，因为这里没有它们的预编译器。测试 `cobsql_type_chooses_oracle`、`cobsql_last_type_counts`、`cobsql_sybase_informix_refused`（pbg1742952534367，xqe1742952536056，qfm1742952511753）。
- END-C 与 ENDP 之间的选项按 `--precompiler-option` 的方式检查（[input.md](input.md#procobol-的选项)），因此 COMP5、FORMAT=TERMINAL、未知选项和 10000 到 65535 的 PREFETCH 被拒绝；更晚版本的选项在知道版本的地方被拒绝。测试 `cobsql_options_reach_pro_cobol`、`cobsql_prefetch_range_and_abbreviations`（qfm1742952511753）。
- 在这里不起作用的选项，因为它们只影响列表、消息、调试文件或构建：CSTART、DEBUGFILE、DISPLAY、HSFTRACE（SMFTRACE）、KEEPCBL、SQLBGP、SQLDEBUG、STOPCHK、TRACE、VERBOSE，以及 BELL、BRIEF、CONFIRM、LIST、WARNING。拒绝：XAID（Enterprise Server）、页面上没有的 NO 形式、带 `=` 的 LIST 和 WARNING（ysj1742952534248 没有这种形式），以及其他一切。MAKESYN 和 KEEPCOMP 被保留，供转换为 COMP-5 时使用。测试 `cobsql_options_which_do_nothing`。
- CSTOP 和 CSP 被拒绝：还没有测试表明每种运行方式（Rust 的 ODPI-C、Java 的 JDBC、描述文件）在程序异常结束时都会回滚（kzt1742952534548）。测试 `cobsql_cstop`。
- `==`（如 `csqlt==ora`）被拒绝：页面只在 UNIX 的 `cob` 命令行中出现它。
- 这个指令在解析源代码之前选择 Pro\*COBOL，和 `--sql oracle` 一样，CLI 和项目（`Project::settings_for`，LSP 和桌面应用也用它）都是如此。END-C 与 ENDP 之间的选项成为 Pro\*COBOL 选项中最低的一层（qfm1742952511753）。测试 `cobsql_pre_scan_of_the_start`、`cobsql_chosen_before_parsing`、`cobsql_options_named_twice`、`cobsql_pre_scan_bytes_and_formats`、`cobsql_with_nopreprocess`（rules），`cobsql_chooses_pro_cobol`、`cobsql_conflicts`、`cobsql_in_free_format_by_directives`（project），`cobsql_chooses_pro_cobol`（CLI `tests/input.rs`）。
  - 在哪里找：先找源代码外的指令（`--directives`、`cobol.dir`、项目的 `directives`），再找源代码开头的 `$SET` 行，与编译器的处理顺序相同（Visual COBOL 8.0 的 GUID-BC811861）。源代码外指令中的 SOURCEFORMAT 决定开头几行的读法，带 SOURCEFORMAT 的 `$SET` 决定后续行的读法；字面量中的 SOURCEFORMAT 不算。固定格式和可变格式中 `$` 在第 7 列（Visual COBOL 11.0 的 HHBUCHCOMP08）；自由格式只认第 1 列。列按字节计算，与 Micro Focus 相同，所以固定格式的文本在第 72 个字节处结束。
  - 在哪里停：遇到第一行既不是空行、注释，也不是 `$SET` 或 `$DISPLAY` 的行就停。所以程序中、副本中、`$IF` 或 `>>` 之后的 `$SET` 不会选择 Pro\*COBOL；这样的程序在检查其指令时被拒绝。
  - 拒绝的情况：`--sql` 指定了别的预编译器（`none` 也算）；项目中 `sql` 指定了 `none` 以外的预编译器，因为项目里 `none` 是默认值，提议生成的 `cobaltite.toml` 也会写上它。同一个 Pro\*COBOL 选项既在 END-C 与 ENDP 之间，又在 `--precompiler-option` 或 `precompiler-options` 中，因为没有页面说明哪个生效（DEFINE 可以两边都有，因为每个 DEFINE 都添加一个符号，Pro\*COBOL 26ai，14-14）。与这个指令一起出现的 NOPREPROCESS，无论在它之前还是之后：它不能写在 `$SET` 中（“$SET: No (with NOPREPROCESS)”，Visual COBOL 11.0 的 HRCDRHCDIR56，以及 Server Express 2.0 的 cyadir），而且没有页面说明在源代码外它对 PREPROCESS(cobsql) 起什么作用。在 CLI 中，给出的源代码有的带指令有的不带，或者传递的选项不同，因为预编译器对所有给出的源代码只选一次（项目按文件逐个选择）。
  - 项目给这样的文件的设置中，`refused` 里写明原因；用这些设置读文件时就以这个原因失败，CLI、LSP 和桌面应用都一样（`cobaltite_backend::session::options`）。
- 带这个指令的程序按 Pro\*COBOL 程序执行，带 END-C 与 ENDP 之间的选项，下面拒绝的除外：测试 `cobsql_without_binary_items_runs`（interp）和 `cobsql_runs_with_its_options`（CLI，针对描述文件：END_OF_FETCH=100 使无行时的 SQLCODE 为 100）和 `cobsql_end_of_fetch`（sql/cases.rs，所以 Java 也运行它并得到相同结果）。拒绝：任何节和副本中 USAGE 为 COMP、COMP-4 或 BINARY 的项（`cobsql_comp_items_refused`、`cobsql_items_in_copybooks`）；NOMAKESYN 和 KEEPCOMP（`cobsql_keepcomp_nomakesyn_still_refused`）；SQL 语句之外，对 SQLCA 或 ORACA 中含有二进制项的任何项（整个区域、SQLERRM）的字节使用（MOVE、DISPLAY、REDEFINES、引用修饰），以及任何 SQLDA；二进制字段按值读取可以；没有页面给出可代替使用的 COBSQL 用 COMP-5 SQLCA（`cobsql_sqlca_bytes_refused`）。原因见下一段。
- 检查解析后源程序的指令时，若解析前的查找没有找到 PREPROCESS(cobsql)（在副本中、`$IF` 或 `>>` 之后、程序第一行之后，或 `$` 不在第 7 列：手册写明“$ 字符必须写在第 7 列”，HHBUCHCOMP08；自由格式只认第 1 列），用它自己的理由拒绝，而不是笼统的理由（在程序内部，它已作为只能放在程序之前的指令被拒绝，HRCDRHCDIR56）。没有选择 Pro\*COBOL 时也拒绝。作为检查，解析后源程序给出的指令必须与解析前读到的一致；两边对 `$` 所在列用同一条规则（`cobsql::dollar_column`）。COBSQL 由程序第一行或源程序之外设定 (vpw1742952351254)。测试 `cobsql_found_late`（interp）和 `cobsql_chooses_pro_cobol`（CLI，副本）。
- 带这个指令的嵌套程序、类和方法被拒绝：COBSQL 不接受面向对象程序和嵌套程序（COBSQL (Known Issues)，qzy1742952329320；pda1742952467598）。测试 `cobsql_refused_programs`。
- 带这个指令时拒绝以下各项，各附页面（`crates/cobaltite-semantics/src/cobsql.rs`，测试 `cobsql_refused_items_and_lines`）：自由格式 (CSQL-F-047，zak1742952538582)；副本之外 Pro\*COBOL 8 及以后不接受的内容：指针项、88 级项、external-form 项、Local-Storage 节和 Thread-Local-Storage 节（usv1742952511467；只有 COPY 的副本例外，因为 Pro\*COBOL 会打开 EXEC SQL INCLUDE 的文件，测试 CLI 的 `cobsql_items_in_copybooks`）；Data Division 中以 `*>` 开头的注释和后面没有句号的 SQL 语句 (wsr1742952511382)；第 73-80 列有文字且后面没有句号的嵌入 SQL 语句，因为 Pro\*COBOL 会把下一行注释掉（CSQL-W-040，qzy1742952329320）。单独的 Pro\*COBOL 忽略第 73-80 列（“columns 73 through 80 are ignored”，Pro\*COBOL Programmer's Guide 8.0.5，3-2），所以最后这条只在 COBSQL 下成立。指令文件所在目录（当前目录，再是 COBOL 系统的目录）中有 `cobsql.dir` 时拒绝，因为这里不读它（vpw1742952351254，测试 `cobsql_dir`）。同一页面的“constants in a Value clause”页面没有解释；不可能指字面量，因为 Oracle 手册里的宿主变量都带 VALUE 字面量，所以副本之外 VALUE 子句中的常量名（78 级）和 78 级定义本身都被拒绝（[evidence.md](evidence.md#mf-cobsql)，测试 `cobsql_constant_in_value_refused`）。
- 最后一个 COBSQLTYPE 的值不对时，给出 CSQL-I-003 的提示 (xqe1742952536056)，即 lint 规则 `SQL007`（`lint.sql.cobsql-type`，[lint.md](lint.md)）；ORA 和 ORA8 也会得到它，因为 COBSQLTYPE 的页面 (pbg1742952534367) 没有列出它们。测试 `cobsql_wrong_type_remark`。

<a id="cobsql-comp-items"></a>
COBSQL 下的二进制项：没有哪个页面把到 COMP-5 的转换写得足以实现，但所有页面都只涉及 USAGE 为 COMP、COMP-4 和 BINARY 的项。因此只拒绝含有这类项的程序，其余程序都当作普通 Pro\*COBOL 运行。被转换的项按机器字节序存放，所以程序在 REDEFINES、组移动和记录中看到的字节不同。检索记录见 [evidence.md](evidence.md#cobsql-comp-items)。

- 各页面对转换范围说法不一：
  - Working-Storage 中所有 COMP 和 COMP-4 项（MAKESYN，fcx1742952535182，Visual COBOL 和 Enterprise Developer 3.0 至 12.0）；
  - “all variables (not just host variables) defined as COMP or COMP-4”，而同一页面写的默认值是 NOMAKESYN（Server Express 4.0 SP2，`dbcsql.htm`）；
  - DECLARE_SECTION=NO 时所有 COMP、BINARY 或 COMP-4 项（wsr1742952511382）；`comp5=yes` 时还有 BINARY 项（znh1742952511316）；
  - COMP-5=yes 时 “All COMP data items (if they are potential host variables)”（Pro\*COBOL Getting Started for Windows 10.2，A96113-04，2-2）。
- 字节不同的原因：“MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)”。因此需要编译器指令 `MAKESYN "COMP-5" = "COMP"`，用 COBSQL 时它“自动提供”（Pro\*COBOL Developer's Guide 26ai，G44201-03，F.1 和 F.1.2）。
- 不转换时（NOMAKESYN 或 KEEPCOMP），在 x86 上 COMP 宿主变量 “are incompatible with the native byte order expected by Oracle”（wsr1742952511382；vue1742952535100）。这类程序同样拒绝。
- SQLCA、ORACA 和 SQLDA 的副本文件含有 COMP 项（Server Express 4.0 SP2，`dbcsql.htm`）。按值读取其字段得到的值相同；使用其字节的程序也必须拒绝。
- 没有页面转换 COMP-5 或其他用法。Pro\*COBOL 从 `pcbcfg.cfg` 取得哪个 COMP5 值，是普通 Pro\*COBOL 的未决问题（[input.md](input.md#comp5-与-format)），不是 COBSQL 的问题。

手册的内容（未另行注明的均为英文版 Visual COBOL 12.0 for Visual Studio）：

- 语法：`{PREPROCESS | P}(cobsql) [COBSQL 选项] END-C [预编译器选项] ENDP [编译器指令]`。END-C 之前的交给 COBSQL，END-C 与 ENDP 之间的经 COBSQL 交给预编译器，ENDP 之后的交给编译器。END-COBSQL、END-C 和 END 都结束 COBSQL 选项。没有 ENDP 时，后面的指令都由 COBSQL 接收，不会交给编译器（PREPROCESS(cobsql)，qfm1742952511753；vso1742952352784）。例：`p(cobsql) csqlt=ora makesyn end-c xref=yes mode=ansi endp list()`。
- 预编译器：`{COBSQLTYPE | CSQLT}={ORACLE | ORACLE8 | SYBASE | INFORMIX-NEW}`，默认 ORACLE8；ORACLE 和 ORACLE8 都表示 Oracle 8 及以后（COBSQLTYPE，pbg1742952534367）。值缺失、错误或已废弃时 COBSQL 使用 Oracle。最后一个 COBSQLTYPE 的值错误时给出 CSQL-I-003，所以只有最后一个有效（xqe1742952536056）。Oracle 自己的指南写作 `CSQLT=ORA8`，Pro\*COBOL 8.0 之前为 ORACLE 或 ORA（Pro\*COBOL Developer's Guide 26ai，G44201-03，F.1.4）。
- 设置的位置：程序第一行的 `$SET`（固定格式下在第 7 列）、命令行、`cobol.dir` 或用户指令文件（到 ENDP 为止写在一行），或者 `cobsql.dir`，COBSQL 先在当前目录、再沿 COBDIR 查找它（Setting the COBSQL Preprocessor and Compiler Directive Options，vpw1742952351254）。
- COBSQL 选项（vso1742952352784），括号内为其简写：COBSQLTYPE（CSQLT）、CSTART（CST）、CSTOP（CSP）、DEBUGFILE（DEB）、DISPLAY（DIS）、END-COBSQL、HSFTRACE、KEEPCBL、KEEPCOMP、MAKESYN、SQLDEBUG、STOPCHK、TRACE、VERBOSE、XAID。Eclipse 版还有 SQLBGP，用于远程项目的后台解析（Enterprise Developer 12.0 for Eclipse，oxs1742952535268）。编译器还把 BELL、BRIEF、CONFIRM、LIST 和 WARNING 交给 COBSQL，不论它们写在哪里（COBOL Directives，ysj1742952534248）。
- 二进制项：既无 MAKESYN 也无 NOMAKESYN 时，Working-Storage 中所有 COMP 和 COMP-4 项都变成 COMP-5。MAKESYN 只转换 Declare Section 中的项，NOMAKESYN 不转换。KEEPCOMP 保留 COMP，优先于前两者（MAKESYN，fcx1742952535182；KEEPCOMP，vue1742952535100）。在 x86 上不应使用 NOMAKESYN（Migration and Development，wsr1742952511382）。以下几点页面没有说清楚：
  - DECLARE_SECTION=NO（默认）时，Oracle 把所有 COMP、BINARY 和 COMP-4 项转换成 COMP-5。DECLARE_SECTION=YES 或 MODE=ANSI 把转换限于 Declare Section，COMP5=NO 加 MAKESYN 也是如此（wsr1742952511382）。
  - 有 `comp5=yes` 时 BINARY 项也被转换（Oracle Considerations，znh1742952511316）。
  - Oracle 的指南说用 COBSQL 时 MAKESYN 指令“自动提供”（Pro\*COBOL 26ai，F.1），而 MAKESYN 的页面（fcx1742952535182）说默认既不设 MAKESYN 也不设 NOMAKESYN。
- 不接受的程序：面向对象程序和嵌套程序（COBSQL (Known Issues)，qzy1742952329320；Database Access Preprocessors，pda1742952467598），尽管 Migration and Development（wsr1742952511382）讲了如何把嵌套程序迁移到 Pro\*COBOL 8；FIXED 以外的 SOURCEFORMAT，但用 Pro\*COBOL 时也可以是 TERMINAL 和 VARIABLE（CSQL-F-047，zak1742952538582）；.NET 和 JVM 代码（CSQL-F-048，npw1742952538665）。
- Pro\*COBOL 8 及以后拒绝指针、88 级项、VALUE 子句中的常量、external-form 项以及 Local-Storage 和 Thread-Local-Storage 节，除非它们在 Pro\*COBOL 不打开的副本中（Oracle 8 and Rocket COBOL，usv1742952511467）。在 Data Division 中，SQL 语句要以句点结束，不支持以 `*>` 开头的注释（Migration and Development，wsr1742952511382）。COBSQL 自己不展开副本；指定了预处理器 CP 时由 CP 展开（cpe1742952510998）。
- 运行时：用 CSTART 或 CSTOP 编译的模块要链接 `csqlsupp.lib`，`csqlsupp.dll` 随应用一起发布（Building COBSQL Applications，zir1742952510930）。CSTART 和 CSTOP 在 UNIX 上不可用（ozg1742952534466，kzt1742952534548）。
- Micro Focus 只建议已经使用 COBSQL 的程序继续用它，其他情况用 OpenESQL（COBSQL，mwm1742952510851）。

### 不做比较的编译器

有些厂商不允许为了与其他产品比较结果而执行其编译器。我们认为 IBM、Micro Focus（包括 ACUCOBOL-GT 和 RM/COBOL）、Fujitsu 和 Hitachi 的编译器属于这种情况。因此 Cobaltite 没有与它们做过比较，今后也不会。这并不是尚待填补的空白。我们对这些方言的了解来自手册和其他已公开的文档。

GnuCOBOL 是自由软件，可以与之比较，也可以使用其选项 `-std=ibm` 和 `-std=mf`。这些选项反映的是 GnuCOBOL 为模仿其他编译器所做的事，而不是那些编译器本身所做的事。因此，用这些选项测得的规则属于 `GC+IBM` 或 `GC+MF`，不能作为 `IBM` 或 `MF` 的证据。

### 关于记录布局的补充

| | IBM | Micro Focus | Fujitsu | Hitachi | GnuCOBOL |
| --- | --- | --- | --- | --- | --- |
| 32 位 | ✔（31 位） | ✔ | ✔ | ✔ | ✘ |
| 64 位 | ✘ | ✔ ²⁰ | ✔ | ✔ | ✔ |
| `SYNCHRONIZED` | ✔ | ✔ ²¹ | ✔ | ✘ ²² | ✔ |
| `USAGE BIT` | – | ✘ | ✔ | ✔ | ✔ |

²⁰ 使用 `$SET P64` 或 `--directives P64` 时：`POINTER`、`PROCEDURE-POINTER` 和 `PROGRAM-POINTER` 占 8 字节（HRCDRHCDIR92；8.0 至 11.0 的 HRLHLHCLANU945），`OBJECT REFERENCE` 和 `INDEX` 仍为 4 字节（HRLHLHPDF40Q）。`P64` 设定 `RTNCODE-SIZE"8"`，即 8 字节的 `RETURN-CODE`：从级别 20 起只在 UNIX 上（HRCDRHCDIR5S），所以规则中有 `platform = "unix"` 时程序可以运行，在 Windows 上或没有 `platform` 时只有布局；级别 16 至 19 在任何平台上；级别 15 及以下只有布局。测试：`crates/cobaltite-semantics/tests/model.rs` 中的 `micro_focus_64_bits` 和 `crates/cobaltite-rules/src/options.rs` 中的 `micro_focus_run_time_directives`。

²¹ 默认（`NOIBMCOMP`）时该子句仅起说明作用（HRLHLHPDF40N）；使用 `IBMCOMP` 时，`COMP` 和 `COMP-5` 按其大小对齐。页面没有给出填充的（`IBMCOMP` 下的指针、`INDEX`、`COMP-1`、`COMP-2`；`MFSYNC`；`ACUSYNC`）为不确定，没有偏移。详情：[compatibility-notes.md](compatibility-notes.md#note-21)。

²² 这类数据项被报告为不确定，且没有偏移量。

### 与方言无关的内容

- 名称、控制流和数据使用对所有方言都会求出。
- 项目和桌面应用程序提供有记录布局的方言供选择，严格模式则提供所有方言和版本。

程序只按 IBM、Micro Focus、GnuCOBOL 或 COBOL 85 标准的规则执行，参见[下文](#执行程序)。对 Micro Focus，63 条规则中已知 60 条。依赖其余规则的程序会被拒绝（报错），规则文件可以[补充这些规则](semantic-rules.md#运行时规则)。

### 作为 CALL 实参的数值字面量

只有在已知其传递方式的情况下，才将其与形参做比较：

| 方言 | `CALL 'SUB' USING 5` |
| --- | --- |
| IBM | 一条备注：其 Language Reference 只允许 `BY VALUE` 这样做 |
| GnuCOBOL | 能放下则为 4 字节的 `COMP-5`，否则为 8 字节；带小数点时总是 8 字节，且去掉小数点。用 cobc 3.2 测得 |
| Micro Focus | 去掉小数点的 32 位整数，不为负时为 `COMP-X`，为负时为 `COMP`。地址为 8 字节时也是如此：HRLHLHPDF804 的这句话没有条件，而旁边关于 `BY VALUE` 的那句区分了 32 位和 64 位 |
| NetCOBOL | 拒绝：其 Language Reference 的 `CALL` 参数中没有数值字面量 |
| COBOL2002 | `BY VALUE` 和 `BY CONTENT`，为 4 字节的二进制数，`BY CONTENT` 时与形参比较；带小数点或超过 9 位时拒绝，`BY REFERENCE` 也拒绝，因为它不接受常量（[见下](#constants-as-arguments-of-call-in-cobol2002)） |
| 其他 | 未知：ACUCOBOL-GT、RM/COBOL、HP NonStop COBOL 和 ISO 标准（1985、2002、2014 和 2023） |

### 作为 CALL 实参的 NULL

`CALL 'SUB' USING NULL` 在 GnuCOBOL 接受它的地方传递空地址，在其他地方被拒绝，因为手册不允许在那里写 `NULL`，或者没有说明它传递什么。Pro\*COBOL 用它表示 `SQLROWIDGET` 的默认运行时上下文，并为不允许它的编译器给出以 `BY VALUE` 传递 `S9(9) COMP VALUE 0` 数据项的写法（G 10.2，4-27；[input.md](input.md#sqlrowidget)）。测试：crates/cobaltite-interp/tests/pointers.rs 中的 `null_as_an_argument_of_call`（覆盖除日立外的每一行，日立由 `constants_of_hitachi_call_25_4_5` 覆盖），以及 `sqlrowidget_in_the_default_context_of_pro_cobol`。规则是 `calls.null-arguments`。

| 方言 | 不带 `BY VALUE` 的 `NULL` | `BY VALUE NULL` |
| --- | --- | --- |
| GnuCOBOL | 空地址，与 `OMITTED` 相同，带不带 `BY REFERENCE` 或 `BY CONTENT` 都一样。用 cobc 3.2 的 `-std=default`、`mf`、`mf-strict`、`ibm`、`mvs`、`gcos`、`cobol2002`、`cobol2014`、`bs2000`、`acu`、`realia` 和 `rm` 测得 | 拒绝：cobc 3.2 为它生成的 C 代码无法编译（`-std=rm` 除外） |
| GnuCOBOL 的 `-std=cobol85`、ISO 1985 | 拒绝："'NULL' is not defined, but is a reserved word in another dialect"（cobc 3.2，`-std=xopen` 也一样），而且 COBOL 85 没有表意常量 `NULL`（ANSI X3.23-1985，4.2.2.2.3，IV-10） | 拒绝，理由相同 |
| Micro Focus | 拒绝："literal-3, literal-4 and literal-5 cannot be figurative constants"（HRLHLHPDF804，Visual COBOL 和 Enterprise Developer 4.0 至 11.0），而 `NULL` 是表意常量（HRLHLHCLANU014F004）。`OMITTED` 传递空地址 | 拒绝，理由相同 |
| IBM | 拒绝：`BY CONTENT` 的字面量是 "a figurative constant (except ALL literal or NULL/NULLS)"，`BY REFERENCE` 不接受字面量（Enterprise COBOL 6.4 Language Reference，`CALL`；COBOL for Linux on x86 1.2 相同） | 拒绝：`BY VALUE` 的字面量只能是数值、`ZERO` 或一个字符 |
| NetCOBOL | 拒绝：`BY CONTENT` 只接受字母数字、十六进制和国家字面量（NetCOBOL 12.2 Language Reference，6.4.6） | 拒绝：`BY VALUE` 只接受标识符 |
| Hitachi COBOL2002 | 拒绝：`BY REFERENCE` 不接受常量，`BY CONTENT` 的常量是字母数字、整数、浮点数或 `ZERO`，不能是 `NULL`（04-70 的言語 拡張仕様編，25.4.5，语法规则 1；25.1.4，一般规则 1 (e)） | 地址长度的空指针：`HITACHI` 为 4 字节，`HITACHI64` 为 8 字节；不知道该长度时拒绝。尚不执行，因为日立没有 `run.by-value` 的规则（[见下](#constants-as-arguments-of-call-in-cobol2002)） |
| RM/COBOL | 不支持：允许 `NULL` 出现在 "the USING phrase of the CALL statement"（Language Reference Manual 第二版，p. 26），它像字面量一样以 `BY CONTENT` 传递（p. 282），是一个指针，即 "a 24-byte structure"，其字段取决于实现（p. 145），所以被调用的程序得到什么没有说明 | 不在 `CALL` 的格式中（p. 281） |
| 其他 | 不支持：它们的规则（`--rules`）没有 `calls.null-arguments`。ISO 2002 至 2023 只在 `CALL` 的程序原型格式中允许 `NULL`（2009 年的 CD 1.2，8.4.2.10.2） | 不支持，理由相同 |

<a id="constants-as-arguments-of-call-in-cobol2002"></a>

### COBOL2002 中作为 CALL 实参的常量

日立 COBOL2002 在 `BY CONTENT` 和 `BY VALUE` 中接受常量，在 `BY REFERENCE` 中不接受。Cobaltite 按手册检查它们，并按下表传递。日立的程序目前还不执行，因为不知道日立如何执行程序（`HITACHI-run.toml`）。

- 以 25.4.5 语法规则 1 为理由拒绝：`BY REFERENCE` 或不带短语的任何常量；带小数点或超过 9 位的数值常量；`ZERO` 和 `NULL` 以外的表意常量；其他常量，例如国家常量；以及 `BY VALUE` 以外的 `NULL`。
- `BY CONTENT` 时，形参与所传递的内容比较：4 字节的二进制数、`COMP-2`，或与字母数字常量等长的字节。
- `NULL BY VALUE` 是地址长度的空指针：`HITACHI` 为 4 字节，`HITACHI64` 为 8 字节。不知道该长度或长度为其他值时拒绝；因为日立没有 `run.by-value` 的规则，尚不执行。17.1.3 没有给出 Windows 的大小。
- 表 17-1 的接收数据项尚不检查，因为日立的 `BY VALUE` 不执行。
- 测试：crates/cobaltite-semantics/tests/calls.rs 中的 `constants_of_hitachi_call_25_4_5`（检查），以及 crates/cobaltite-interp/tests/pointers.rs 中的同名测试（所传递的内容，用 Micro Focus 和 IBM 的运行规则，加上日立关于 `CALL` 和地址的规则来运行）。

| 指定 | 允许的常量 | 被调用的程序得到什么 |
| --- | --- | --- |
| `BY REFERENCE` | 没有（格式中只有 `identifier-2` 和 `ADDRESS OF`） | |
| `BY CONTENT` | 字母数字常量、不带小数点且不超过 9 位的整数、浮点数、`ZERO` | 以 `BY REFERENCE` 接收的形参：字母数字常量为与其等长的数据项，数值常量和 `ZERO` 为 4 字节的二进制数，浮点常量为 `COMP-2` |
| `BY VALUE` | 同上，另加 `NULL` | 数值和 `ZERO` 为 4 字节的二进制数，浮点数为双精度，`NULL` 为 4 字节（AIX(32)、Linux(x86)）或 8 字节（AIX(64)、Linux(x64)）的指针 |

- 04-70 的言語 拡張仕様編（3021-3-605-60），25.4.5「CALL 文の引数指定の拡張」，p. 502：格式中 `定数3` 在 `BY CONTENT` 下，`定数4` 在 `BY VALUE` 下；语法规则 1「定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数 NULL も指定できる」；一般规则 3 给出 `定数3` 的形参。已转录为 `lr502a`（测试 `diagrams_of_hitachi`）。
- 这里的每个版本都有同一节：3021-3-605-40 和 -50 的 25.4.5，3020-3-D45-Q0（2017，HTML 页 GD450550）的 26.4.5，3020-3-D45-J0（2013，HTML 页 GD450532）的 24.4.5。
- 25.1.4（表意定数（POINTER 項目）），一般规则 1 (e)：`NULL` 可以写在「CALL 文，INVOKE 文の BY VALUE に指定する定数」中。
- 16.3.2（C 言語インタフェース機能）的语法规则 3 没有 `NULL`，也没有 `BY CONTENT` 的常量，但 25.4.5 补上了它们；16.3.2 的一般规则 4 把接收方的规则交给用户指南。
- 使用の手引 手引編（3021-3-602-50，-30 和 -40 也一样），17.1.3 (2)，p. 345：`BY VALUE` 时的大小，以及表 17-1：每种常量可以对应哪些接收数据项（`NULL`：索引数据项、地址数据项和指针数据项）。该页只讲 `BY VALUE`。
- 表 17-1（pp. 345-346）是从 3021-3-602-50 渲染后的页面读取的，因为该 PDF 的文本层没有日文：
  - ○「指定できる」：数值常量和 `ZERO` 到二进制数据项；字母数字常量到字母、字母数字和外部十进制数据项；浮点常量到双精度内部浮点数据项；`NULL` 到索引数据项、地址数据项和指针数据项。
  - 空白：「受け渡しできるかどうかはプラットフォームに依存するため，動作保証についてはユーザ責任とする」。
  - ×「指定してはならない（指定したときの結果は保証しない）」：其中包括所有常量到单精度浮点数据项，浮点以外的所有常量到双精度浮点数据项，以及浮点常量到其他所有数据项。
  - 注 ※：数值常量和 `ZERO` 到索引数据项、对象引用、地址数据项和指针数据项为 ×，但在 AIX(32) 和 Linux(x86) 上为空白。
- 標準仕様編 的 CALL 语句（10.8.4）仍然无法获得；25.4.5 已说明有哪些常量，因此常量方面不再需要它。搜索记录：[evidence.md](evidence.md#hitachi-call-constants)。

### Micro Focus 的以 null 结尾的字面量

`Z"…"` 是字符之后带一个 null 字节 `X"00"` 的字母数字字面量，`LENGTH OF` 把它计算在内："a nonnumeric literal can be null-terminated (i.e. have a null byte x"00" at the end of the lietral) by expressing it as: Z"string""（Server Express 5.1、Net Express 5.0 WS3 和 6.0 的 lhclan；HRLHLHCLANU014F001）。较早的 Language Reference 没有这句话，但 Server Express 2.0 和 4.0 SP2 的手册使用这种字面量（prenvi，其中 C 的 `strlen` 量出的 `z"Hello world"` 长度不含 null；以及 opfwcm），因此从级别 11 起接受；级别 10 的 Object COBOL 4.1 中没有，级别 11 以下严格模式会报告（解析器和解释器的测试 `null_terminated_literals`，以及 `oo-components-mf` 编译后和在 Java 中）。其他方言拒绝。

### Micro Focus 的十六进制数值字面量

`H"nn"` 是一个数，其值为十六进制数字的二进制值："hexadecimal binary values can be attributed to numeric literals by expressing literals as: H"nn" ... nn can be repeated up to 8 times, but the number of hexadecimal digits must be even"（Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的 HRLHLHCLANU014F002；Object COBOL 4.1 至 Net Express 6.0 的 lrclan）。因此 `COMP-5` 项的 `VALUE H"8AE9"` 是 35561；接受 2 至 16 个数字，且个数为偶数，其他的会带页面拒绝。级别 10 之前的手册没有它（MPE/iX 5.0 上的 COBOL for UNIX、DG/UX 的 cobol-4.0.5、Level II COBOL），因此级别 10 以下严格模式会报告。页面没有说明 `DISPLAY` 显示什么，因此拒绝。在 `ACU` 下，`H"…"` 与 `X"…"` 一样是字符字面量（BKRFRFSTRCRF2.1.2.2），保持不变（解析器和解释器的测试 `hexadecimal_numeric_literals`，以及 `acu_extensions`）。

`COMP-5` 和 `COMP-X` 上的 `VALUE` 可以超过 PICTURE 中 9 的个数，直到字节能容纳的值：`PIC 9(4) COMP-5 VALUE H"8AE9"` 可以运行，值为 35561。

- “The value that can be stored is limited to the largest binary number for which the allocated storage has space”，且 TRUNC 不适用（HRLHLHCLANU943）；VALUE 在“the range of values indicated by the PICTURE clause or the USAGE clause”之内（HRLHLHPDF40R）。
- 拒绝：超出字节数的值（`PIC S9(4) COMP-5 VALUE H"8AE9"`）、没有 S 时的负值、会丢掉非零小数位的值。
- `COMP`、`BINARY`、`COMP-3` 和 `DISPLAY` 保持 PICTURE 的限制。
- 细节和测试：[semantic-rules.md](semantic-rules.md)（`comp-5 = "wraps"`）；检索记录见 [evidence.md](evidence.md#mf-comp5-value-storage)。

### Micro Focus 的参数化节

Visual COBOL 和 Enterprise Developer 9.0 中的节可以有参数和 `RETURNING` 数据项（GUID-5F718DAC、HRLHLHPDF601），由 `PERFORM` 给出实参（GUID-FF194F09 的格式 4），并可作为函数使用（GUID-7241BE36）。10.0 和 11.0 既没有这些页面，也没有 `PERFORM` 的格式 4。这些页面带有 MF 标记，所以其他方言的 `FLAG` 会报告参数、实参和 `RETURNING`。`check` 检查：

- 参数、`RETURNING` 数据项和 `DECLARE` 局部变量的类型：`BINARY-CHAR` 等 `binary-*`、`FLOAT-SHORT`、`FLOAT-LONG`、`POINTER` 或 `TYPEDEF`（HRLHLHPDF601、GUID-E7356F19）。局部变量不能使用组项的 `TYPEDEF`（GUID-A509BE56，9.0 至 11.0）。
- 带默认值的参数放在最后，且为 `BY VALUE`，默认值必须放得下（HRLHLHPDF601）。
- `PERFORM` 或函数调用须为每个没有默认值的参数给出实参，且不多于参数个数。每个实参必须是 `MOVE` 能送到该参数的；`BY CONTENT` 需要 `BY REFERENCE` 的参数；`BY REFERENCE` 传递的必须具有参数的 `TYPEDEF` 或相同描述，但一个 `PIC X` 的 `TYPEDEF` 接受任何 `PIC X`。`RETURNING` 数据项必须是 `MOVE` 能送到 `PERFORM` 的 `RETURNING` 之后数据项的（GUID-7241BE36、GUID-FF194F09）。
- 参数化节中的段落不能被 `PERFORM`（GUID-4987D1E4）。
- `DECLARE` 声明的名字从声明处一直有效到所在段落或节的末尾，参数在其节内有效（GUID-E7356F19、GUID-A3B817EE）。这些页面称之为最内层的块，并列出段落、节和方法作为块，但 9.0 至 11.0 都没有说明 `IF` 之类的语句是否也是块；这里认为不是。

`run` 和 `compile` 会执行它们：

- `PERFORM` 和函数为每个 `BY VALUE` 的参数给出一份副本，先按 `MOVE` 的方式送入；`BY REFERENCE` 的参数就是实参本身；`BY CONTENT` 传递它的副本。以节的方式为准，而不是语句的方式，GUID-B798A606 的例 6 如此说明。
- 没有实参的参数取其默认值。
- `RETURNING` 数据项被送到 `PERFORM` 的 `RETURNING` 之后的数据项，或者作为函数的值；函数在其所在语句之前执行，实参中的先执行。
- `DECLARE` 每次执行时为其数据项赋值。
- 节可以执行自身，如 GUID-5F718DAC 的斐波那契例子：每次 `PERFORM` 保存该节的参数、`RETURNING` 数据项、局部变量及其语句所用的内容，之后恢复。
- 在递归程序中，每次调用都有自己的 `DECLARE` 数据项和参数化节的数据项，并且为初始状态，因为默认的 `DECLARE"2"` 在每次进入其块时重新分配它们，`DECLARE"1"` 则把它们放进 `LOCAL-STORAGE`（GUID-E7356F19）。
- 控制流继续进入参数化节时程序结束，因为 HRLHLHPDF601 不允许这样做。

GUID-B798A606 的例子给出那里所示的输出，有以下差异：

- 例 2 的输出把 `i1 =` 写成了 `i0 =`。
- 例 6 的输出比 `BINARY-LONG` 少一位。
- 例 4 写的是 `b(a(8,9 + c(5)))`，输出却按两个实参计算；而逗号只有后跟空格时才是分隔符（HRLHLHCLANU904），所以这里 `8,9` 是小数。

Enterprise Developer 9.0 的同一页面相同，10.0 和 11.0 没有这个页面。

以下被拒绝，因为 9.0 的 GUID-5F718DAC、HRLHLHPDF601、GUID-FF194F09、GUID-7241BE36、GUID-E7356F19、GUID-4987D1E4 和 GUID-B798A606 的例子都没有说明，10.0 和 11.0 没有这些页面：

- 没有 `AS` 的参数、`RETURNING` 数据项或 `DECLARE`（例子省略了它，没有页面给出类型），以及带 `OCCURS` 的 `DECLARE`，GUID-E7356F19 只对托管 COBOL 给出了它。
- 在可能取其值多次或一次也不取的语句中把节当作函数使用，如 `PERFORM UNTIL`、`PERFORM VARYING` 或 `EVALUATE`：GUID-7241BE36 没有说明此时何时执行它。
- 带 `BY REFERENCE` 参数的函数。
- 把节自身的数据项 `BY REFERENCE` 或 `BY CONTENT` 传给它，以及从节自身 `BY CONTENT` 传递：再次执行会改变参数所指的内容。
- 带 `THRU`、`TIMES`、`UNTIL` 或 `VARYING` 的参数化节的 `PERFORM`：GUID-4987D1E4 只允许简单的 `PERFORM`。
- Java，它不为节内的 `PERFORM` 保存节的数据项。

没有说明、因而不检查的：哪些常量可以 `BY REFERENCE` 传递，以及 `BY VALUE` 的指针。

### 程序所用的产品

| 产品 | 版本 | 从中获得的内容 |
| --- | --- | --- |
| CICS Transaction Server | 5.2；`DOCUMENT`、`WEB`、EIBFN 的值和 `SYSIDERR` 的 EIBRCODE（图 5）取自 5.3，媒体类型和 CVDA 取自 5.4 和 5.5 的页面；功能传送取自 Intercommunication Guide 5.3（SC34-7415-00）；翻译器选项取自 Application Programming Guide 5.3（SC34-7401-00） | 命令，以及传送到远程系统的命令 |
| CICS/MVS | 2.1.2（1991 年），用于 CICS TS 页面没有说明之处：CICS-Supplied Transactions（SC33-0511-1）和 Messages and Codes（SC33-0514-2） | CSPG 的链接及其级别 |
| Language Environment | z/OS 1.13 | 符号反馈码 |
| Micro Focus Unit Testing Framework | Visual COBOL 11.0，5.0 至 10.0 以及 Enterprise Developer 5.0 至 11.0 的页面与之相同；教程 CBVCEL00_1100_NAUT 和 CBVCEL00_1100_01_JVUT | 运行器 `cobaltite test`（解释执行、编译后执行 `--compiled` 和 Java 中执行 `--java`）、`mfunit.cpy`、单元测试例程、报告、每个测试用例的覆盖率（`--coverage`，[coverage.md](coverage.md#单元测试)）；参见 [mfunit.md](mfunit.md) |
| Hitachi HiRDB | 10 | SQLCA、SQLDA、SQLCSNA |
| Oracle Database，用于 PL/SQL 解释器 | 19、21、23、26（`kind = "oracle:V"` 加 `plsql = "interpreter"`） | PL/SQL 解释器：19 和 21 的文本取自 Error Help 页面的 19c 和 21c 标签以及 Database Error Messages 19 和 21，23 和 26 的文本在 Oracle AI Database 26ai Free 23.26.4 上实测；对 19，`FOR` 的扩展迭代器和限定表达式的 `OTHERS`（21c）拒绝（[input.md](input.md#plsql-解释器)、[evidence.md](evidence.md#plsql-versions)） |
| Micro Focus Dialog System | 2；字符模式为 Net Express 3.0 所带的版本 | 控制块 `DS-CNTRL.MF`，以及用于字符模式的 `DS-CNTRL.ANS`。两个同名控制块包含不同的数据项。具体指哪一个，由程序本身使用的名称决定，例如字符模式的 `DS-SYSTEM-ERROR-NO` 或 `DS-PANEL-NAME`。没有任何这类名称时，为用于图形屏幕的那个。`--dialog-system graphical` 或 `character`，以及 `cobaltite.toml` 中的 `dialog-system`，可以指定它。 |
| 日立 OpenTP1 | Version 7：プログラム作成リファレンス COBOL言語編 3000-3-D55-A0（2024）和プロトコル TP1/NET/TCP/IP編 3000-3-D70-50（2024） | `CALL` 接口（CBLDC… 程序、请求码和状态码、XATMI 和 TX），已调研；尚不执行，见 [input.md](input.md#opentp1)；XATMI 和 TX 的拷贝簿，其版本我们没有记录 |
| IBM MQ | IBM MQ 9.4.x 参考：各调用以及 MQMD、MQOD、MQPMO、MQGMO、MQCNO 的页面（[evidence.md](evidence.md#ibm-mq-calls)）；C 客户端 9.4.5.1 | `cobaltite run` 和编译后的程序（两者行为相同）在模式 "ibm-mq" 中的 MQI 调用：执行 12 个，每个都以两种方式针对真实队列管理器测试，拒绝 13 个并指明页面；Java 拒绝 `[mq]`（[communication.md](communication.md#ibm-mq-the-mode-ibm-mq)） |
| Db2 for z/OS、Oracle Pro\*COBOL、IBM MQ | 我们没有记录 | 拷贝簿，以及预编译器对数据项的处理 |

## 功能

| 功能 | 命令行 | 桌面应用程序 |
| --- | --- | --- |
| 语法树、XML | `parse` | ✔ |
| XPath 1.0 | `query` | ✔ |
| 每个文件的统计 | `batch` | ✔ 概览，导出为 CSV |
| 文法不认识的文本 | `unknown` | ✔ |
| 并非所有方言都有的语法 | `dialects` | ✘ |
| 源程序是为哪个编译器编写的 | `detect`，[判断方式](dialect-versions.md#detect-如何判定) | ✘ |
| 严格模式 | `--strict` | ✔ |
| `COPY`、`REPLACE`、`EXEC SQL INCLUDE` | `--preprocess` | ✔ |
| 条件编译的变量 | `-D` | ✘ |
| 内置拷贝簿 | `--preprocess`、`--sql` | ✔ |
| 记录布局 | `layout` | ✔ |
| 某方言的规则，以及每条规则的出处 | `rules` | ✘ |
| 未定义和有歧义的名称、错误的数据描述 | `check` | ✔ |
| 永远不会执行的代码 | `check` | ✔ |
| 从未使用的值、没有值的数据项 | `check` | ✔ |
| 程序间调用，包括通过 `EXEC CICS LINK` 和 `XCTL` 的调用，以及在 `cobaltite.toml` 中的 `[cics.transactions]`（或 `--transaction`）指明某事务启动哪个程序时，通过 `RETURN TRANSID` 和 `START` 的调用；包括容器和 `START` 的数据；容器还与它被继续传给的程序相比较，条件是通道由字面量、值已知的数据项，或只由 `ASSIGN CHANNEL` 设置的数据项（当前通道）指明（[cics.md](cics.md#存储与通道)，dfhp3_ch_curif，dfhp4_assign）。用数据项的调用，其目标是由其 `VALUE`、字面量的 `MOVE`，以及从目标已知的其他数据项的 `MOVE` 所给出的程序，组项也是如此，其值是各子项的值依次相连（最多 64 个），名字表的项也是如此，名字表是 `REDEFINES` 一个以名字为 `VALUE` 的数据项的表（字面量下标给出那一项，其他下标给出全部项作为候选）；其余的，`check` 说明为何不知道，例如 `ACCEPT` 或参数，并仍把该数据项得到的字面量列为候选：至少是这些程序 | 对多个文件使用 `check` | ✔ 在项目中 |
| 类型或长度错误的数据项和常量 | `check` | ✔ |
| 控制流 | `flow`，以文本形式 | ✔ 以图的形式 |
| 数据项在哪里被赋值和使用 | `uses` | ◐ 引用，但不区分是哪一种 |
| 流向文件、表、屏幕和程序的数据流 | ✘ | ✔ 以图的形式 |
| 定义、引用、在项目中搜索 | ◐ `find`，参见[下文](#导出项目以及在其中查找) | ✔ |
| 执行程序 | `run`、`ir` | ✔ 在终端中，带输入描述（`--input`）或参数；不含 `--switches`、`--mcs` 和 `--debugging` |
| 通过执行程序找出程序拼接的 SQL | `sql` | ✔ 在数据图中 |
| 同时运行的程序之间的消息，参见 [communication.md](communication.md) | `mcs`，以及 `run` 的 `--mcs` | ✘ |
| Micro Focus Unit Testing Framework 的单元测试，参见 [mfunit.md](mfunit.md) | `test` | ✘ |
| 翻译为 Java | ◐ `java` | ◐ 同左 |
| 编辑源程序 | – | ✘ |
| 将调用、外部程序和拷贝簿导出为 CSV，参见[下文](#导出项目以及在其中查找) | `export` | ◐ 概览，导出为 CSV |

### 导出项目，以及在其中查找

`cobaltite export --project DIR -o OUT` 像桌面应用程序和语言服务器那样，用同一个索引为项目建立索引，并向文件夹 `OUT` 写出五个 CSV 文件（RFC 4180）。路径相对于项目。

`export` 和 `find` 把索引保存在项目的 `.cobaltite/index.json` 中（`--index FILE` 放到别处，`--no-cache` 不保存），这样下次运行只重新索引有变化的文件：文件本身、它的设置、本程序，或索引它时读取的其他东西。后者是读取该文件时记录下来的：

- 为查找拷贝簿而列出的文件夹，这样，若现在有一个拷贝簿排在找到的那个之前（在更早的文件夹中或扩展名更早），或原来缺失的拷贝簿出现了，该文件就会重新索引，即使进入这样的文件夹的只是一个不是该拷贝簿的文件也一样。
- 读取或查找过的文件，例如拷贝簿、`cobol.dir`、指令文件和规则文件。
- 用到的环境变量，还有 `COBDIR` 和 `COBOPT`。

索引先写到旁边的一个文件，再换到原位，因此不会只写了一半；无法读取或不是本程序写的索引会给出警告，并重新索引所有文件。请把 `.cobaltite/` 加到仓库的忽略文件中。

| 文件 | 列 |
| --- | --- |
| `calls.csv` | `file`、`line`、`caller`、`callee`、`kind`、`name`、`found`、`unknown`、`known`：调用可能到达的每个程序各占一行；`found` 是该程序在项目中的文件，外部程序则为空；对于目标程序未知的调用，只有一行，`callee` 为空，`unknown` 中说明为何不知道；`known` 为 `yes` 表示调用的程序全部已知，`partly` 表示只知道一部分，这些行的 `unknown` 中有原因（至少是这些程序），`no` 表示一个也不知道 |
| `call-graph.csv` | `caller`、`callee`、`calls`、`known`：每个调用另一程序的程序各占一行，并给出有几个调用到达那里；只要其中一个完全已知，`known` 就为 `yes`，被调用程序在所有调用中都只是候选时为 `partly` |
| `external.csv` | `program`、`caller`、`file`、`line`：对不在项目中的程序的调用 |
| `missing-copybooks.csv` | `copybook`、`library`、`file`、`programs`、`copied in`、`line`：没有找到的拷贝簿；`file` 是程序的文件，`copied in` 是含有该 `COPY` 的文件 |
| `copybooks.csv` | `copybook`、`path`、`file`、`programs`、`copied in`、`line`：找到的每个拷贝簿在何处被复制，以及被哪些程序复制 |

用字面量的调用，`kind` 为 `static`；用数据项的调用为 `dynamic`。使用字面量的调用成为动态调用的编译器选项，例如 IBM 的 `DYNAM`，不予考虑。用数据项的调用，其目标程序就是 `check` 找到的那些：由其 `VALUE`、字面量的 `MOVE`，以及从目标已知的其他数据项的 `MOVE` 所给出的程序。数据项还从别处得到值时（例如 `ACCEPT`），它得到的字面量仍保留为候选，`known` 为 `partly`。组项的值是其各子项的值依次相连，来自它们的 `VALUE` 和 `MOVE` 以及组项本身的，最多 64 个；超过则一个也不给出。名字表的项，即 `REDEFINES` 一个各子项以名字为 `VALUE` 的数据项的表中的项，取其中该项对应的部分：字面量下标给出一项，其他下标给出全部项作为候选。

`cobaltite find --project DIR …` 用同一个索引作答，以 CSV 形式输出到标准输出：

| 形式 | 回答 |
| --- | --- |
| `find callers PROG` | 对 `PROG` 的调用，列与 `calls.csv` 相同 |
| `find callees PROG` | 从 `PROG` 发出的调用 |
| `find unresolved` | 程序并非全部已知的调用，列与 `calls.csv` 相同：一个也不知道的 `known` 为 `no`，有候选的为 `partly` |
| `find path FROM TO` | 从 `FROM` 到 `TO` 的最短已知调用链（不含只知道一部分的调用）：`step`、`program`，以及调用的 `file`、`line`；没有时退出码为 1 |
| `find table NAME [OPERATION]` | `program`、`table`、`operation`、`file`、`line`：使用该表的程序，按表的全名或其最后一部分查找（`CUSTOMER` 能找到 `SHOP.CUSTOMER`）；`OPERATION` 为 `SELECT`、`INSERT`、`UPDATE`、`DELETE` 或 `MERGE` |
| `find copies COPYBOOK` | 该拷贝簿在何处被复制，列与 `copybooks.csv` 相同 |
| `find copybooks PROG` | 反过来：`PROG` 所在文件复制的拷贝簿，包括未找到的（`path` 为空），列相同 |

这些表只来自源程序中的 `EXEC SQL`，不来自动态 SQL，后者只有 [`cobaltite sql`](input.md#查找动态-sql) 能找到。语句所修改的表带有该语句的操作，语句所读取的表带有 `SELECT`；`DECLARE CURSOR` 算作 `SELECT`。

## 源格式和嵌入语言

| | 状态 |
| --- | --- |
| 固定、自由、可变、TANDEM 格式 | ✔ |
| 每字符多字节的编码中固定格式和可变格式的列 | ◐ MF、IBM、GC 和 Pro\*COBOL 按 `--encoding` 的字节计数，包括 UTF-8，副本文件也一样；其他方言用 Koopa 的列。UTF-8：IBM ◐，因为 Enterprise COBOL for z/OS 只读取 EBCDIC 源程序（SC27-8714-03，第 353 页），而直接证据，即列是字节位置（SC28-3117-01，第 648 页），来自 COBOL for Linux on x86 1.2，它不是该方言的版本；GC ✔（cobc 3.2，实测），MF ◐，因为它的页面只对自由格式（UTF8 的 256 字节，`qEqyn_rdUHZxTI1S~ofKyA`）和一般意义上的列（术语表）这样说；Pro\*COBOL 从 11.1 起拒绝非 ASCII 的 UTF-8。制表位也按这些字节计（MF ◐：没有页面直接就制表符这样说）。不执行：跨过区末尾的字符、字节数未知的字符，以及按字节计列时的 UTF-16（[input.md](input.md#源程序的编码)） |
| 可变格式程序文本的结尾 | ◐ 第 250 列，按字节计数。GC ✔：其后的文本被忽略（cobc 3.2，实测）；MF ◐：其后的文本被拒绝，因为其页面只给出上限 "250 single-byte or 125 double-byte characters"（HRLHLHINTR01U999，`OBGYGeKWSP4ZyaeXvNcpBQ`）；IBM：拒绝，因为不支持其扩展源格式（B 区到第 252 列，SC28-3117-01，第 45 页），`PROCESS` 或 `CBL` 语句中的 `SRCFORMAT` 也被拒绝（SC28-3118-01，第 284 页）；其他方言拒绝。跨第 250 列的字符不执行（[input.md](input.md#源程序的编码)） |
| 含多字节字符的字面量的续写 | IBM ✔ 拒绝，DBCS 字面量也拒绝（SC28-3117-01，第 48 页；DBCS 字符见 SC27-8713-03，第 58 页）；MF ✔ 续写混合字面量（HRLHLHDBCS01S015，"This restriction has been removed"），拒绝 N 或 G 字面量（HRLHLHDBCS01S012、HRLHLHDBCS01S013）；GC 全部续写（[input.md](input.md#源程序的编码)） |
| 字面量给出的名字（每字符多于一个字节的编码） | ◐ 降级为该字面量在 `--encoding` 中的字符，与程序名相同：ENTRY（HRLHLHPDF902）、EXTERNAL、METHOD-ID（HRLHLHOOXT07）、类的文件、MAP、国家字面量的 CALL 名、MAPNAME（HRCDRHCDIR8X；含 ASCII 以外字符且超过 8 字节的名字被拒绝，因为没有页面说明按字符还是按字节计数）；入口点名字的 127 字节按该编码计数（HRPGRHPROG03）；不是字符的字节被拒绝。`cobaltite run` 在运行时按该编码读取 CALL、CANCEL、INVOKE、ASSIGN 和环境变量的名字，拒绝不是字符的字节（BKFHFHNAMEU002）；在 UNIX 上文件名以及环境变量的名字和值按程序的字节交给系统，在 Windows 上按字符。EXEC CICS 命令的名字（如 `LINK PROGRAM`、`FILE`、`QUEUE` 和 `MAPSET`）也一样（[cics.md](cics.md#值与字符)），CICS 放入数据的内容也一样：描述中 `cics` 的文本，以及 `ASSIGN PROGRAM`、`RETRIEVE` 和 EIB 给出的名字，都是该编码的字节，在其中没有唯一代码的字符被拒绝。描述中的这些文本也一样（[input.md](input.md#texts-of-the-description)）：`ACCEPT` 的值（HRLHLHPDF801）、`parm`、`parameters`、`calls` 通过 CALL（HRLHLHPDF902）和 `LINK` 设置的内容、`environment`（HRLHLHPDF80D）、`arguments`、`communication` 的消息、`WEB EXTRACT` 给出的 `cics.web` 的请求（HRRHCAPISE0I）、`ims` 的文本（段和消息），以及在屏幕上为 `ACCEPT` 输入的 `keys`；Java 也以该编码放入 `parm` 和 `parameters`，以相同的消息拒绝相同的字符；DL/I 的名字按 ASCII 字节比较，其他字节不指向任何东西（[dli.md](dli.md#工作原理)）。编译后的程序也一样；两者对 CD 区域中的名字也如此（atcomm），在该编码下 12 个字节容纳不下的名字被拒绝。Java 也一样，包括类库从数据中取得的名字和程序设置的环境变量，但在 UNIX 上，若 JVM 会给出别的字节，则拒绝文件名映射之后原样交给文件系统的、超出 ASCII 的文件名部分，并在需要字节时拒绝含有多个编码的字符的名字（见[翻译为 Java](#翻译为-java)）。Java 拒绝每个带 CD 的程序并指出该 CD，因此不会以任何编码读取 CD 中的名字（atcomm；cobaltite-java 的 `tests/communication.rs`）。`--started-by` 和 `COBALTITE_STARTED_BY` 按 12 个字符计数，填入区域时再按该编码的字节计数（[communication.md](communication.md#运行一个程序)）。◐，因为 Java 对 CD 中的名字只是拒绝而没有实现（[input.md](input.md#源程序的编码)） |
| 字面量中编码有两种码位的字符（Shift_JIS 的 ≒ X'8790'/X'81E0'、纊 X'ED40'/X'FA5C'） | ✔ 解释器、编译后的程序和 Java 在字母数字字面量中保持源程序的码位（VALUE、88、MOVE、比较、DISPLAY、WRITE、`ALL`、78 常量），跨续行、COPY 和 REPLACING；两个码位是两个字符（GUID-8D8BB85B、HRLHLHDBCS0ZU902）。`analyze` 的图中这样的语句带 `bytes`（[graph-export.md](graph-export.md#有两种码位的字符)）。拒绝：不是从文件读取的文本、无法得知的码位、含这种字符的国家字面量（HRLHLHCLANU014F003）。仅 EXEC SQL 文本为 ◐：解释器和编译后的程序把源程序的码位发给 Oracle（T0279），而 Java 发送字符（字符集不同的数据库也会把该码位转换为这个字符），在字符集与 NLS_LANG 相同的数据库上拒绝这样的语句；在 JA16SJIS 数据库上由 tests/oracle-sjis 测试（static-8790、dynamic-8790；[input.md](input.md#与数据库相同的字符集)）；`CALL "SQLGLS"` 在解释器、编译后的程序和 Java 中都给出源程序的码位（T0300，Pro\*COBOL Programmer's Guide 10.2, 8-16），ORACA 的 ORASTXTC 也一样（T0315，19, 8.4.5.8）；ORASFNMC 是文件名在源程序编码中的字节，文件名含这种字符时无法得知（T0319，19, 8.4.5.9） |
| 其他格式，例如 GnuCOBOL 的 COBOLX | ✘ |
| 条件编译：`>>IF`、`>>EVALUATE`、`$IF` | ✔ |
| `$SET`、`$IF`、`$ELSE`、`$END`、`$DISPLAY` 行的 `$` | MF ✔ 固定格式和可变格式为第 7 列，自由格式为第 1 列；其他位置被拒绝，包括制表符之后和副本中（Visual COBOL 11.0 的 HHBUCHCOMP08；Enterprise Developer 2.1 的 HRLHLHCOMP0J；Visual COBOL 12.0 的 qEqyn_rdUHZxTI1S~ofKyA）。GC ◐：在固定格式和可变格式中也接受更靠右的位置 ✔（cobc 3.2，实测）；自由格式中缩进的行在 `EXEC SQL` 块之外被拒绝，尽管 cobc 3.2 会把它当作指令执行：要读入它，指令解析需要知道这些块（todo.md）。MF 和不指定方言时这样的行也被拒绝。见 [input.md](input.md#micro-focus-的指令) |
| 带 `PREFIXING`、`SUFFIXING` 和 `JOINING` 的 `COPY` | ◐ 依据 Micro Focus 的手册（Visual COBOL 11.0 的 HRLHLHCOMP02），没有与编译器比较过 ²³ |
| Pro\*COBOL 的条件预编译：`EXEC ORACLE DEFINE`、`IFDEF`、`IFNDEF`、`ELSE`、`ENDIF` | ◐ 每条独占一行时作为指令处理 ²⁴ |
| 使用 Pro\*COBOL 时，`EXEC SQL` ... `END-EXEC` 中第 1 列为 `$` 的行，例如 PL/SQL 的 `$IF` | ✔ 属于该块，不是 Micro Focus 的指令，因为 Pro\*COBOL 在编译器读入程序之前就处理了该块（Pro\*COBOL Programmer's Guide 10.2 第 1-1 页）。在块外，以及使用 OpenESQL 或不使用预编译器时，它们照旧是指令；OpenESQL 的页面没有说块内的情况（测试 `dollar_lines_in_blocks_of_pro_cobol`） |
| `EXEC SQL` | ◐ 常用语句；其余被跳过 ²⁵ |
| `EXEC CICS` | ✔ 命令及其选项；EIB 字段 |
| `EXEC DLI` | ✔ |
| `CALL 'CBLTDLI'` | ◐ 对数据流而言与其他调用无异；使用 `--input` 时执行，参见 [dli.md](dli.md) |
| `EXEC HTML` 等 | ◐ 保留文本，但不分析其内容 |

²³ 带 `PREFIXING`、`SUFFIXING` 和 `JOINING` 的 `COPY`，依据 Visual COBOL 11.0 的 HRLHLHCOMP02：

- `PREFIXING` 和 `SUFFIXING` 把它们的单词放在以下名称的前面和后面：层号之后的名称（`FILLER` 除外）、`REDEFINES` 之后的名称（层号 01 的条目除外）、`RENAMES` 之后的名称和限定词，以及 `OCCURS` 中的索引名和 `KEY IS` 之后的名称和限定词；对这些名称的其他引用不改变。
- 含有 `ADDRESS` 的拷贝簿会被略去，因为该页还提到地址名，却没有说明（Wayback Machine 于 2024-11-11 保存的 Visual COBOL 7.0 英文页面也写的是 "address name"）。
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

2026-12-20 在测试用的机器（128 个 CPU）上测量，使用一个虚构的代码库：1,000 个面向 Micro Focus 的 Pro\*COBOL 程序，每个 3,000 行（`parse_speed write-corpus DIR 1000 3000`）：

- 104 个共用的 copybook（100 个记录，4 个段落），用 `REPLACING` 复制；
- 共 3,004,090 行，103 MB；
- `check --dialect MF --sql oracle --preprocess -I copy`。

| | 时间 | CPU | 内存峰值 |
| --- | --- | --- | --- |
| 以前，逐个文件处理 | 9 min 21 s | 99% | 225 MB |
| `--jobs 8` | 58 s | 785% | 513 MB |
| `--jobs 32` | 16 s | 2,939% | 1.3 GB |
| `--jobs 128`（该机器上的默认值） | 7.6 s | 9,475% | 4.1 GB |

2026-12-21 用同一语料在[内存步骤](performance.md#整个仓库扫描的内存2026-12-21)之后重新测量：`--jobs 32` 924 MB，`--jobs 128` 2.9 GB（14.4 s 和 8.1 s，机器上有其他测试在跑）；输出相同。单个 3,000 行的文件：`scan_mem` 测得峰值 30.4 MB，原为 39.0 MB。

- 单线程处理一个文件要 0.48 s，约每行 160 µs。其中解析（含预处理和 COPY）占 0.39 s（读文件不到 1 ms），语义模型占 0.074 s，检查以及调用的单元占 0.0004 s（100 个文件，`check --jobs 1`）。解析的 0.39 s 中，从源读取记号（预处理、COPY 与 REPLACING、记号化）占 0.054 s，语法匹配和建树占 0.33 s。
- 语义模型在 Micro Focus 下只做一遍，0.074 s：只是假定或开放的规则都是运行时行为的规则，没有一条会改变分析（`run.pointers` 只在它是 GnuCOBOL 的值时影响分析）。去掉这些规则再分析一遍、用来标出依赖它们的结果的第二遍，只在其中有规则能改变分析时才做（例如 COBOL 85 标准留下开放的规则），再做一遍需 0.074 s。一遍中：建立模型 0.020 s，解析引用 0.017 s，数据项的使用 0.015 s，流程 0.008 s，类型 0.004 s，其余各步均不到 0.003 s。
- 语法只构建一次（0.4 s，约 80 MB），由所有线程共用。每个解析对自己复制进树的名称和标记使用自己的 `Rc`，各线程不共享引用计数：若在那里用 `Arc`，32 个线程要 52 s 而不是 16 s。
- 128 个线程时 CPU 时间为 615 s，32 个线程时是 460 s：这 128 个 CPU 是 64 个核，每核两个线程。
- 每个线程持有正在解析的文件的树，3,000 行约 20 MB（2026-12-21 [内存步骤](performance.md#整个仓库扫描的内存2026-12-21)之前为 30 MB），所以内存峰值随线程数增长。
- `analyze`（图导出，docs/graph-export.md）对其中 100 个程序（每个 3,000 行）：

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

### 副本在哪里查找

名称中不带文件夹的副本先在一个文件夹中查找，再在副本路径（`-I`，或项目的 `paths`）中查找，最后在内置副本中查找。先查哪个文件夹取决于方言：

| | 先查的文件夹 |
| --- | --- |
| IBM（默认） | 编译器的当前文件夹，而不是程序的文件夹：在项目（`cobaltite.toml`）中是项目的文件夹，与 `cobol.dir` 相同，否则是运行 Cobaltite 的文件夹（Enterprise COBOL 6.1 和 6.2 的 "Copy member search order"，rlcdscopc；4.2 的 Programming Guide，SC23-8529-01，第 283、288、364 页："1. In the current directory 2. In the paths you specify with the -I cob2 option 3. In the paths you specify in the SYSLIB environment variable"） |
| Micro Focus | 主源程序的文件夹，副本中复制的副本也是如此（HHBUCHCOMP0D；Server Express 4.0 SP2 编译器一章的 6.6.1 "检索顺序"）。使用 `COPYSEARCH"RM-EXPANDED"` 时先查当前文件夹，再查副本路径。使用 `COPYSEARCH"RM"`（`DIALECT"RM"` 会设定它）时只查当前文件夹；只有副本路径中才有的副本会被拒绝，因为该页没有说明 `"RM"` 是否查找副本路径（GUID-FBE3DF53） |
| GnuCOBOL | 编译器的当前文件夹，然后是 `-I`，不是程序的文件夹，与 cobc 3.2 的实际行为相同（见下文 "GnuCOBOL：先查的文件夹"） |
| 其他方言 | 程序的文件夹，与以前相同 |
| Pro\*COBOL 的 `EXEC SQL INCLUDE` | 当前文件夹：Pro\*COBOL "searches first in the current directory, then in the directory specified by INCLUDE"（其指南 8.0.5 至 26 的 INCLUDE 选项），之后按顺序在 INCLUDE= 的文件夹中，在拷贝簿文件夹之前（[INCLUDE](input.md#procobol-include-option)）。`COPY` 由编译器处理。OpenESQL 的 `EXEC SQL INCLUDE` 与 `COPY` 的查找方式相同 |

**使用默认方言 IBM 或使用 GnuCOBOL 时，只有从程序所在的文件夹运行 Cobaltite，或者该文件夹是副本路径之一，才能找到程序旁边的副本。**

- 这是一项变更：以前所有方言都先查程序的文件夹。
- 如果找不到某个副本，或者取了同名的内置副本，而程序旁边有同名文件，消息会列出查找过的文件夹，并说明为什么没有取那个文件。
- 消息还会说明如何取到它：从那个文件夹运行 Cobaltite，把该文件夹加入副本路径（`-I`），或者选择一个查找程序文件夹的方言（`--dialect`）。

**GnuCOBOL：先查的文件夹。** Cobaltite 按 cobc 3.2 的实际行为，与其指南不同；与执行程序时一样，GnuCOBOL 以此为准。

- cobc 3.2.0，2026-12-19，Linux 和 Windows：在 `main` 的上一级文件夹中运行 `cobc -E -I lib main/T.cbl`，没有找到 `T.cbl` 旁边的副本，但找到了当前文件夹中的副本。
- 指南说 "the folder in which the program being compiled resides"：OpenCOBOL 1.1 Programmers Guide 的 7.1.8；GnuCOBOL Programmer's Guide 3.1 的 10.1.4 "Locating Copybooks"。

**扩展名。** 对于没有扩展名的名字，各方言按以下顺序尝试：

- GnuCOBOL：先取名字本身，再取项目的 `[copybooks] extensions` 设定的扩展名（即 `-ext` 的扩展名），然后是 `.CPY`、`.CBL`、`.COB`、`.cpy`、`.cbl`、`.cob`；在一个文件夹中全部试过之后才查下一个文件夹，不取其他扩展名。
- IBM：单词依次取 `.cpy`、`.CPY`、`.cbl`、`.CBL`、`.cob`、`.COB`，最后是名字本身；在一个文件夹中全部试过之后才查下一个文件夹，不取其他扩展名。字面量就是文件名，不试扩展名（见下文 "IBM：副本的名字"）。
- Micro Focus：`COPYEXT` 中的扩展名（HRCDRHCDIR27）；默认在 Windows 上是 `cbl,CPY`，在 UNIX 上是 `,cbl,cpy`。
- 其他方言：先取写出的名字，再取任何副本扩展名。

项目没有设定 `extensions` 时，副本的扩展名是 `cpy` 和 `copy`，但它们不算 `-ext`：GnuCOBOL 不取 `X.copy`。

GnuCOBOL 的顺序与指南不同之处，按 cobc 3.2 的实际行为：

- cobc 3.2.0，2026-12-19，Linux 和 Windows：在 `T.cbl` 所在的文件夹中运行 `cobc -E [-ext inc] -I ../lib T.cbl`，副本放在该文件夹和 `../lib` 中。
- 指南给出相同的扩展名和相同的顺序，但把名字本身放在最后：OpenCOBOL 1.1 Programmers Guide 的 7.1.8 "Locating Copybooks at Compilation Time"；GnuCOBOL Programmer's Guide 3.1 的 10.1.4 "Locating Copybooks"。
- 对 `-ext` 只说 "Add default file extension"（GnuCOBOL 3.2 手册的 2.1.8）。
- 在 Linux 上，cobc 3.2.0 也与指南一样先试 `.CPY` 再试 `.cpy`。

**名字的大小写。** GnuCOBOL、Micro Focus 和 IBM 比较副本名与文件名时，按规则的平台（`platform`，见 [semantic-rules.md](semantic-rules.md)），而不是按运行 Cobaltite 的计算机。

- `platform = "unix"`：整个名字区分大小写，扩展名也是。默认情况下 `COPY x` 找不到 `X.cpy`；使用 Micro Focus 时，除非 `COPYEXT` 列出，`COPY X` 也找不到 `X.CPY`。
- `platform = "windows"`：不区分大小写，与那里的文件系统相同。
- 没有平台：两种比较方式必须找到同一个文件，否则这个 `COPY` 是错误，消息列出两者。
- 其他方言比较名字时不区分大小写。

IBM 在 z/OS UNIX shell 中自己也这样说："Because UNIX is case sensitive, if your file-name is lowercase or mixed case, you must specify it as a literal"（Enterprise COBOL 6.4 Programming Guide 第 440 页）。

GnuCOBOL 的依据：

- cobc 3.2.0，Linux，2026-12-19，在含有 `X.cpy`、`y.cpy`、`Z.CPY` 和 `z.cpy` 的文件夹中运行 `cobc -E T.cbl`：`COPY x` 和 `COPY Y` 找不到，`COPY z` 取了 `z.cpy`。

Micro Focus 的依据：

- COPYEXT 说，对于从大型机迁移来的程序，要设定"大写的和小写的扩展名"，"仅限 UNIX"（Visual COBOL 11.0 的 HRCDRHCDIR27），所以在 UNIX 上名字区分大小写。
- 它在 UNIX 上的默认值是 `,cbl,cpy`，即小写的扩展名（HRCDRHCDIR27；Server Express 4.0 SP2 的 cyadir）。

**FOLD-COPY-NAME。** 使用 Micro Focus 时，`FOLD-COPY-NAME"UPPER"` 或 `"LOWER"` 在查找之前把副本名和库名转换成该大小写，无论写成单词还是字面量；默认是 `NOFOLD-COPY-NAME`（Visual COBOL 11.0 的 HRCDRHCDIR3G；Server Express 4.0 SP2 的 cyadir）。

- 不带连字符的 `FOLDCOPYNAME` 也可以。
- 大型机方言的 `DIALECT` 设定 `FOLDCOPYNAME"UPPER"`；`DIALECT"MF"` 设定 `NOFOLDCOPYNAME`（HRCDRHCDIRB0 起；HRCDRHCDIRB7）。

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

## 执行程序

`cobaltite run` 会拒绝（报错）含有任何不支持内容的程序。它遵循 `--dialect IBM`（默认）、`--dialect MF`、`--dialect GC` 或 `--dialect ISO:1985` 的规则，拒绝其他方言。

- IBM 和 Micro Focus 的规则来自其手册；GnuCOBOL 的规则是 cobc 3.2 在默认配置下的行为。关于标准，参见[上文](#方言和版本)的 ¹¹。
- `--dialect RM` 有 RM/COBOL 的存储规则，以及 63 条执行规则中取自其手册的 36 条（[RM-run.toml](../../crates/cobaltite-rules/rules/RM-run.toml)）；其余规则（如中间结果保留多少位）手册未说明，因此其程序仍会被拒绝，并给出这些规则的名称。
- `--dialect HITACHI` 和 `--dialect FUJITSU` 各有一条取自其手册的执行规则 `run.communication`（[HITACHI-run.toml](../../crates/cobaltite-rules/rules/HITACHI-run.toml)、[FUJITSU-run.toml](../../crates/cobaltite-rules/rules/FUJITSU-run.toml)）：两者都没有标准的通信模块。Hitachi 的 `CD`、`SEND` 和 `RECEIVE` 属于 OpenTP1，尚不执行。其余规则尚不清楚，因此其程序仍会被拒绝，并给出这些规则的名称。

IBM 与 GnuCOBOL 的不同之处列于 [run.rs](../../crates/cobaltite-rules/src/run.rs)。无效的数字和越界的下标对两者都会使程序出错终止，`USING` 或 `GIVING` 的文件无法读取或写入时也是如此。只有在文件无法打开时，GnuCOBOL 才会将其略去，并在 `SORT-RETURN` 中放入 16。

使用 `--input` 时，输入来自描述它的文件，参见 [input.md](input.md)。该文件没有说明的内容即为错误。不使用它时，`CALL` 一个不在给定源程序之中的程序也是错误，除非有 `ON EXCEPTION`。

### BY VALUE 和 RETURNING

这是规则 `by-value`。凡 IBM 的手册或 cobc 未作定义之处，一律不作猜测：程序会被拒绝，或在 `CALL` 处出错终止。

| | IBM，依据其 Language Reference | GnuCOBOL，按 cobc 3.2 的做法 |
| --- | --- | --- |
| `BY VALUE` | 二进制数据项、`COMP-1`、`COMP-2`、单个字符（包括国家字符）、`LENGTH OF`、最多 9 位的整数作为 4 字节、浮点字面量作为 `COMP-2` | 任何数字，作为去掉小数点的 8 字节整数：-1.25 传递为 -125。对 `COMP-3` 和 `DISPLAY` 数据项，只使用其中的最后 4 个字节。`COMP-1` 和 `COMP-2` 按原样传递。其他任何数据项按 `BY CONTENT` 传递 |
| 形参 | 同样为 `BY VALUE`，大小和种类相同 | 同样为 `BY VALUE`，且为 `COMP-5`（可以更短），或相同的 `COMP-1` 或 `COMP-2` |
| `BY REFERENCE` 或 `BY CONTENT` 的数值字面量 | 拒绝 | 4 字节的 `COMP-5` 数据项，有小数或更大时为 8 字节 |
| `CALL ... RETURNING` | 另一程序头部中 `RETURNING` 之后的数据项，其描述须相同 | 另一程序的 `RETURN-CODE` |
| 头部中的 `RETURNING` | 在被调用且非嵌套的程序中 | 拒绝：cobc 不为该数据项分配存储，使用它会导致崩溃 |

对 RM/COBOL（`by-value = "giving-by-reference"`，RM/COBOL 12 的 Language Reference Manual 第 189-191 页和第 283 页）：没有 `BY VALUE`。`CALL` 和头部的 `GIVING` 或 `RETURNING` 是 `USING` 之后多出的一个 `BY REFERENCE` 实参；在头部它也可以在 `USING` 之前，其数据项须为 `LINKAGE SECTION` 中层号 01 或 77 且没有 `REDEFINES` 的数据项。`CALL` 的 `USING` 实参较少时，该数据项仍然对应 `GIVING` 的数据项。头部没有 `GIVING` 时，`CALL` 的数据项不变；`CALL` 没有 `GIVING` 时，头部的数据项只能作为 `ADDRESS OF` 的操作数，其值为 `NULL`。在解释器和编译后的程序中都测过（`apps/cobaltite-cli/tests/compile` 中的 `giving-rm`）；Java 拒绝 RM/COBOL。

对 Micro Focus，依据其 Language Reference：

- 系统区的大小与地址相同：4 字节，在地址为 8 字节的规则下为 8 字节。两种大小在解释器和编译后的程序中都测过（`apps/cobaltite-cli/tests/compile` 中的 `giving-address-mf` 和 `giving-address-8-mf`，后者使用地址为 8 字节的规则）。
- `BY VALUE` 将数值字面量、`ZERO` 和 `LENGTH OF` 作为带符号的 `COMP-5` 传递，其字节数与系统区相同，不带小数点。形参是该大小的二进制数据项，`USAGE` 和 PICTURE 不限。数值字面量后面有 `SIZE` 时，具有该字节数，从 1 到系统区的大小。
- 它将二进制数据项作为 `COMP-5` 传递。形参除 `USAGE` 外描述相同，`USAGE` 可以是 `BINARY`、`COMP`、`COMP-4`、`COMP-5` 或 `COMP-X`，字节按其顺序放入。
- 其他不超过系统区大小的数据项和字面量按原样传递，形参的描述须相同。字母数字字面量和国家字符字面量还须少于 8 个字符。
- 浮点数据项、更大的数据项以及数据项的一部分会被拒绝。
- 以 `BY REFERENCE` 或 `BY CONTENT` 传递的数值字面量是去掉小数点的 32 位整数：不为负时为 `COMP-X`，为负时为 `COMP`。形参必须具有相同的描述。地址为 8 字节时也是如此：Visual COBOL 和 Enterprise Developer 4.0 至 11.0 的 HRLHLHPDF804 中这句话没有条件，而旁边关于 `BY VALUE` 的那句区分了 32 位和 64 位。Visual COBOL 和 Enterprise Developer 3.0、Net Express 3.0 至 4.0、Server Express 2.0 和 Object COBOL 4.1 在这里根本不允许数值字面量。
- NetCOBOL 的 `CALL` 参数中没有数值字面量（其 Language Reference 的 6.4.6，语法规则 8，V11.0 到 V12.2；V10.2 的 COBOL文法書 第 262 页和 V10.5 的第 264 页也是同样的规则）。因此 NetCOBOL 在那里会被拒绝。COBOL2002 以 `BY VALUE` 和 `BY CONTENT` 把数值常量作为 4 字节的二进制数传递，`BY REFERENCE` 不接受常量（拡張仕様編 的 25.4.5，使用の手引 手引編 的 17.1.3）；`BY CONTENT` 时与形参比较（[见下](#constants-as-arguments-of-call-in-cobol2002)）。
- `GOBACK` 和 `EXIT PROGRAM` 可以带 `GIVING` 或 `RETURNING`，后接整数、大小与系统区相同的数据项，或某数据项的 `ADDRESS OF`。其值放入系统区，程序自身的 `RETURN-CODE` 保持不变。没有该短语时，系统区得到 `RETURN-CODE`，与 `MOVE` 到该大小的 `COMP-5` 所放入的相同。更小的数据项会被拒绝：在 Visual COBOL 和 Enterprise Developer 3.0 至 11.0 以及 Net Express 3.0 至 4.0 和 Server Express 2.0 中，EXIT 和 STOP（HRLHLHPDF907、HRLHLHPDFC06）都要求数据项具有系统区所需的字符位置数；返回值可以小于系统区（HRLHLHPDF804）并没有说明此时系统区其余部分是什么。
- 如果另一程序的头部没有 `RETURNING`，`CALL ... GIVING`（或 `RETURNING`，带或不带 `INTO`）需要一个大小与系统区相同的数据项，并得到系统区的字节。没有 `GIVING` 时，`RETURN-CODE` 得到系统区，如同对该大小的 `COMP-5` 进行 `MOVE`。程序返回时，该数据项的类型和 `USAGE` 必须与对方返回的内容一致：整数或 `RETURN-CODE` 为 `COMP-5`，`ADDRESS OF` 为 `USAGE POINTER`，否则与 `GIVING` 之后的数据项相同。对于数字，只看 `USAGE`。否则运行以错误停止。`COMP-5` 和 `COMP-X` 靠字节顺序区分，因此在高位字节在前的机器上不行。不是数字的数据项会被拒绝：HRLHLHPDF804 让它取得所返回内容的类型，但关于不用 `DIALECT"RM"` 的 RM/COBOL 程序的页面（Visual COBOL 8.0 的 GUID-DE0AF376）说它必须是数字，这里没有其他页面说得更多。另一程序有 `RETURNING` 时，与 IBM 相同。
- `CALL ... GIVING ADDRESS OF` 将 `LINKAGE SECTION` 中某记录的地址设为系统区中的内容，该内容必须是地址。
- Java 翻译通过系统区给出和接收以上全部内容，只有从非整数（例如 `GIVING` 之后的字母数字数据项）得到 `RETURN-CODE` 会被拒绝。

使用 `RETURNING` 时，`CALL` 不改变 `RETURN-CODE`。在另一程序设置之前，其返回值为 `LOW-VALUES`，因为 IBM 的手册未对此作定义。使用 `OMITTED` 的形参是错误；用 `IF X OMITTED` 检查它不受支持，`CALL` 中的 `SIZE` 和 `UNSIGNED` 也不受支持。

`SORT` 总是保持键相同的记录和表元素的原有顺序。cobc 3.2 对表不这样做，即使有 `DUPLICATES` 也是如此。如果程序的两个 `SORT` 使用同一个工作文件，而只有第二个有 `COLLATING SEQUENCE`，cobc 对两者都使用它。

在下一行继续的字面量，一直到第 72 列都含有空格，即使文件中因编辑器删除而没有这些空格也是如此。在 VARIABLE 格式中是第 250 列，与 cobc 3.2 相同；其后的文本不是程序文本，GC 忽略它，其他方言拒绝它（[input.md](input.md#源程序的编码)）。按 IBM 的手册，并且对 GnuCOBOL 以外的所有其他方言，`REPLACING` 和 `REPLACE` 查找调试行中的单词时，就像 `D` 不存在一样：对 cobc 3.2 而言，这些行是注释。如果程序是 `WITH DEBUGGING MODE`，`cobaltite run` 和 `java` 会执行这些行。对 cobc 而言，该子句也适用于文件中其后的所有程序。在 `REPLACING` 和 `REPLACE` 比较的文本中，按标准（4.2.1，分隔符）和 Micro Focus 的语言参考，连字符不是分隔符：`==AB1234==` 不匹配 `AB1234-NAME` 中的部分。括号和冒号是分隔符，所以像 `==(TAG)==` 这样的伪文本会在 `(TAG)-WEEK` 中匹配，与 Micro Focus 关于部分单词替换的示例相同。IBM 也是如此：“parenthesis can also be used as delimiters, as in (TAG)”（Enterprise COBOL 6.4 Language Reference，SC27-8713-03，第 693-694 页），所以在 IBM 方言下，`(TAG)-ERR-NO` 经 `REPLACING ==(TAG)== BY ==X==` 成为 `X-ERR-NO`（测试 `ibm_replaces_parts_of_words_in_parentheses_lr_6_4_p_694`）。库文本可以在冒号中放置占位符，如 `:TAG:-NAME` 中的 `:TAG:`，用于部分单词替换（Visual COBOL 11.0 的 HRLHLHCOMP02，“The COPY Statement”）：它是单词的一部分，段名中也是如此（`:TAG:-SQL-ERROR-00.`）；单独出现时（`:CLAUSES:`）当作 REPLACING 要在那里放入的文本（测试 `placeholder_paragraph_names` 和 `issue_66_and_54_replacing`，在 crates/cobaltite-parser/tests/issues.rs）。

`REPLACING` 和 `REPLACE` 逐字符匹配文本，同一字符的两个编码算两个字符（T0281）。
- 例：Shift_JIS 的 ≒ 有 X'8790'（NEC 第 13 区）和 X'81E0'（JIS X 0208），纊 有 X'ED40' 和 X'FA5C'。解码后每对都是同一个 Unicode 字符，所以读取时保留这类字符各自的编码；含其中一个编码的伪文本、单词和字面量，不匹配含另一个编码的库文本，`LEADING` 和 `TRAILING` 也一样。
- Micro Focus：COPY（HRLHLHCOMP02）和 REPLACE（HRLHLHCOMP03）"if, and only if, ... equal, character for character" 时才匹配；一个字符的两种表示不视为等价（HRLHLHDBCS01S007）。IBM Enterprise COBOL 6.4 语言参考 p.702 相同。调查记录在 [evidence.md](evidence.md#two-code-characters)。
- 不是从文件读入的文本（编辑器）只有 Unicode 字符，用不同编码读入的文件的编码无法比较：这两种情况按文本判断。
- 测试：crates/cobaltite-parser/tests/two_codes.rs。

用户定义的名字和字面量的比较也区分这两个编码（T0281）。
- 名字：数据名、条件名、文件名、段落名和节名，只在这类字符的编码上不同的，是两个名字；引用找到用相同编码写的定义，限定符（`OF`、`IN`）也找到用相同编码写的组、文件或节。没有定义使用其编码的引用是未定义的，消息会说明有同样字符但编码不同的名字（HRLHLHDBCS01S007）。
- 字面量保留源程序的编码（T0276），所以关系条件、`88 VALUE ... THRU` 和 `EVALUATE` 比较字节：DBCS 字面量 `G"..."` 按编码的二进制值（HRLHLHDBCS0ZU902），字母数字字面量按本机排序序列（HRLHLHPDF60C）。含这类字符的 DBCS 字面量，在哪个编码下都是 DBCS 字面量。
- 含这类字符的国家字面量被拒绝：手册没有指出转换它们的表（HRLHLHCLANU014F003；测试 `national_literals_with_two_code_characters_refused_hrlhlhclanu014f003`）。
- 测试：crates/cobaltite-interp/tests/two_code_comparisons.rs。

带 `USE FOR DEBUGGING` 的节只在使用 `--debugging` 时执行，相当于 GnuCOBOL 的 `COB_SET_DEBUG=1` 和 IBM 的运行时选项 `DEBUG`。`cobaltite java` 略去这些节，因为 Java 没有这样的开关。`DEBUG-ITEM` 中的内容由规则 `debug-item` 决定。IBM 的手册没有说明 `DEBUG-LINE` 中的行号如何存放，也没有说明 `DEBUG-CONTENTS` 有多长。我们存放前面补零的行号，`DEBUG-CONTENTS` 中为 30 个字符。在以下情况中，我们不照 cobc 3.2 的做法，因为那必定是错误：

- cobc 的 `LENGTH OF DEBUG-ITEM` 总是 86，即使对某个数据项而言 `DEBUG-CONTENTS` 更长。
- `DEBUG-SUB-1` 至 `DEBUG-SUB-3` 和 `DEBUG-NAME` 中的限定名对 `PERFORM` 中的数据项同样存在。cobc 会略去它们，或给出之前某条语句的下标。没有下标时，它们为空格，`DISPLAY` 会照样显示为空格。
- 如果节执行调试用节之外的段落，下一次 `DEBUG-LINE` 仍然是语句本身的行。对 cobc 而言则是该段落中的某一行。
- `ON SIZE ERROR` 和其他短语以语句本身为准。对 cobc 而言，调试用节中的错误也算在它们头上。
- `WRITE` 和 `DELETE` 的 `INVALID KEY` 短语中的语句与其他地方一样计入。

`DEBUG-SUB-1` 和 `DEBUG-CONTENTS` 在语句之后取值。如果语句改变了自己的下标，使其不再位于表内，例如 `MOVE T (I) TO I` 可能做到的那样，程序会出错终止。

字符采用 ASCII，对 IBM 也是如此。因此没有 `COLLATING SEQUENCE` 时的顺序为 ASCII 的顺序，`ALPHABET` 子句中的数字是 ASCII 字符的编号。

国家字符数据项（`USAGE NATIONAL`、`N"…"`、`NX"…"`、`GROUP-USAGE NATIONAL`）只按 IBM 的规则执行，采用高字节在前的 UTF-16，与其手册所述相同。其他字符在转换为国家字符时被视为 UTF-8，转换回来后又成为 UTF-8：ASCII 和 UTF-8 源程序中的字面量本来就是如此。因此，一个字符可能在字母数字数据项中占多个字节，而在 EBCDIC 代码页中只占一个。

- 不是有效 UTF-8 的文本，以及代理对的一半，会使程序出错终止；如果是字面量，则会被拒绝。在大型机上会有替换字符，具体取决于代码页。
- `NATIONAL-OF` 和 `DISPLAY-OF` 的第二个实参只能是 1208，即 UTF-8。
- `DISPLAY` 按原样以 UTF-16 输出国家字符。只有 `UPON CONSOLE` 会转换它们，与手册相同。`ACCEPT` 在 `FROM CONSOLE` 时也会转换，从其他设备则被拒绝。
- 源程序中没有 `NSYMBOL` 时，没有 `USAGE` 的 `PIC N` 对 IBM 而言是国家字符，因为 IBM 的默认值是 `NSYMBOL(NATIONAL)`。对 Micro Focus 而言是 DBCS，因为那里的默认值是 `NSYMBOL"DBCS"`（Visual COBOL 8.0，HRCDRHCDIR8A），`N"…"` 字面量也是如此。
- `HIGH-VALUE` 为 `NX"FFFF"`。在有 `PROGRAM COLLATING SEQUENCE` 的程序中，它和 `LOW-VALUE` 用于国家字符时会被拒绝。该子句对国家字符的比较没有影响。

以下内容会被拒绝：用于国家字符的 `ORD`、`SUBSTITUTE`、`CONCATENATE`、`STORED-CHAR-LENGTH`、`HEX-TO-CHAR` 和 `BIT-TO-CHAR`，`LINE SEQUENTIAL` 文件和报表中的国家字符数据项，以及对带符号的国家字符数字使用 `STRING`、`UNSTRING` 和 `INSPECT`。`USAGE DISPLAY-1` 数据项的代码页未知。因此它们只能移动到不比它更长的其他数据项，只能在长度相同时比较，只能用于组项、文件和 `CALL`；`VALUE`、`DISPLAY`、空格以及 `G"…"` 之类的字面量会被拒绝。带 `PIC U` 的数据项也会被拒绝。

对 GnuCOBOL，以上全部会被拒绝：cobc 3.2 警告其国家字符数据项尚未完成，并且在从其他数据项 `MOVE` 时向其中放入单字节字符，而从 `N"…"` 则放入双字节字符。

#### 其他方言的国家字符和 DBCS 数据项

NetCOBOL 和 COBOL2002 的手册说明了国家字符数据项采用哪种编码：由编译选项在 Shift_JIS 和 UTF-16（NetCOBOL 还有 UTF-32）之间选择，所以程序本身并不表明这一点。Cobaltite 不执行其中任何一种：`cobaltite run` 整体拒绝 NetCOBOL 和 COBOL2002 的程序（`FUJITSU-run.toml`、`HITACHI-run.toml`），而 ACUCOBOL-GT、RM/COBOL 和 1985 年的标准没有国家字符数据项。查找记录见 [evidence.md](evidence.md#national-items-of-other-dialects)。

当这些方言的程序因为规则文件补全了执行程序的规则而走到其国家字符或 DBCS 数据项时，拒绝信息会说出缺少该方言的哪条规则（`crates/cobaltite-ir/src/national.rs`，测试在 `crates/cobaltite-interp/tests/national.rs`）：

- NetCOBOL：`ENCODING` 子句或选项 `ENCODE`，以及其默认值所依赖的平台；Cobaltite 的规则两者都没有。
- COBOL2002：选项 `-UniObjGen`（以及 `-UniEndian`）；不指定时只有一个示例说明国家字符空格。
- ILE COBOL（语法 `ILE`）：选项 `NTLCCSID`、`NATIONAL` 和 `NTLPADCHAR`；Cobaltite 没有 ILE COBOL 的规则。
- ACUCOBOL-GT（语法 `ACU`）、RM/COBOL 12 和 1985 年的标准：它们没有国家字符和 DBCS 数据项，页码见下文。2002 年以后的标准把编码交给实现者。

NetCOBOL（Fujitsu）：

- `PIC N` 是只能为 `USAGE DISPLAY` 的国家字符数据项；没有 `USAGE NATIONAL`（Language Reference 12.2，5.4.9，p. 167）。字面量为 `N"…"`、`NC"…"` 和 `NX"…"`（1.2.3.4，pp. 13–14）。
- `ENCODING` 子句给数据项指定 SJIS（每字符 2 字节）、UTF16（2）或 UTF32（4），小端或大端（5.4.4，pp. 159–160；ALPHABET，4.2.3.4，p. 96）。
- 没有该子句时由编译选项 `ENCODE` 决定。其默认值在 Windows 上为 ENCODE(SJIS,SJIS)，国家字符数据项为 Shift_JIS（User's Guide V13.0 Windows，6.2.3，p. 67）；在 Linux(64) 上为 ENCODE(UTF8,UTF16,LE)，即 UTF-16LE（User's Guide V12.2 Linux(64)，6.2.3，p. 60）。选项未指定字节序时按系统的字节序（A.3.14，p. 690）；V11 之前由选项 RCS 选择（A.3.42，p. 704）。
- 国家字符空格在 Shift_JIS 中为 NX"8140"，在 Unicode 中为 NX"3000" 或 NX"00003000"，在 EUC 中为 NX"A1A1"，在 EBCDIC-JEF 中为 NX"4040"（User's Guide V13.0，M.4.1，p. 958）。指定 NSPCOMP(ASP) 时，它与两个单字节空格（UTF-32 为四个）比较相等（A.3.36，p. 701）。
- 两种编码的数据项既不能比较也不能移动；`MOVE CONV` 进行转换（User's Guide V13.0，6.3.1 和 6.3.2，pp. 71–72；Language Reference 12.2，6.3.4，p. 259）。

COBOL2002（Hitachi）：

- `PIC N` 是隐含 `USAGE NATIONAL` 的日本语项目（日本語項目），每字符 2 字节（言語 拡張仕様編 04-70，1.6.4 和 1.6.5，pp. 42–44）。
- 默认为 Shift_JIS。指定编译选项 `-UniObjGen` 时为 UTF-16，除非 `-UniEndian` 另行指定，在 AIX 上为大端，在 Linux 上为小端（1.2，p. 30；使用の手引 手引編 3021-3-602-50，27.1.1 和表 27-2，pp. 621–627）。Linux 必须指定 `-UniObjGen`；运行时 `CBLLANG=UNICODE` 和 `CBLUNIENDIAN` 必须与之一致（表 27-3，p. 629）。
- 指定 `-UniObjGen` 时，国家字符的 `SPACE` 为 U+3000，`ZERO` 为 U+FF10（1.2.1 和表 1-1，pp. 30–33）。
- ◐ 不指定时，只有一个示例说明空格：24.3.5（pp. 467–468）中 `PIC N(2) VALUE SPACE` 存放四个 X'20'，移动和比较也用 X'20' 填充；指定 `-JPN,V3JPNSpace` 时三者都取 X'8140'。没有任何一页给出 AIX 的 EUC 环境下 `PIC N` 的编码（25.5.1 只列出函数）。

其他：

- ILE COBOL（IBM i 7.3），在 Cobaltite 中没有自己的规则：`USAGE NATIONAL` 为 UCS-2，CCSID 13488，除非 `NTLCCSID` 指定其他值，如 1200（Language Reference，pp. 7–8 和 10–11）。除非给出 PROCESS 选项 `NATIONAL`，`PIC N` 是 DBCS（`DISPLAY-1`）；只有指定 `NATIONALPICNLIT` 时 `N"…"` 才是国家字符字面量（pp. 11 和 34）。`SPACE` 为 NX"0020"，但比较时默认用 NX"3000" 填充，`NTLPADCHAR` 可改变它（pp. 34 和 240）。
- ACUCOBOL-GT 8.1.3：没有国家字符数据项。PICTURE 给出五种类别之一，其中没有国家字符（Reference Manual，p. 5-52）；`NATIONAL` 和 `NATIONAL-EDITED` 只是保留字（Appendices，pp. B-10–B-11）。双字节字符放在字母数字数据项中；CODE_SYSTEM 告诉 `ACCEPT` 和 `DISPLAY` 其代码体系（SJC、EUC、BIG5、KSC、GB、DBC；p. H-44），`LC_ALL` 在 Windows 上指定区域设置（p. H-107）。extend 10.1 增加了 COBOL_CHARACTER_SET（OEM、ANSI、UTF-8 或代码页），作用于程序的全部数据（发行说明，ECN-4363）。
- RM/COBOL 12：没有国家字符数据项：五种类别（Language Reference，p. 124），没有 `USAGE NATIONAL`（p. 140）。DBCS 字符只存在于 UNIX 下的终端，由 `TERM-ATTR DBCS-CHARACTERS` 指定，默认没有前导字节（User's Guide，p. 374）。
- ISO 2002 和 2014：国家编码字符集及其编码由实现者决定；每个字符的字节数相同，且不少于字母数字字符（FCD 1989:2001 和 2009 年的 CD 1.2，8.1.1）。仅凭标准的程序本身，国家字符数据项没有编码。

`PIC U` 和 IBM 的 DBCS 数据项的代码页：

- 在 `reference/` 的手册中，有 `PIC U` 的是 Enterprise COBOL 6.4 和 Visual COBOL 与 Enterprise Developer 6.0 起的 Micro Focus（见 [Micro Focus](#utf-8-items-of-micro-focus)）。IBM 的 `PIC U` 总是 UTF-8，CCSID 1208，与 CODEPAGE 无关（Language Reference 6.4，pp. 7–8；Programming Guide 6.4，p. 353）。上述方言都没有它。
- IBM 的 `PIC U` 数据项和 `U"…"` 字面量会被拒绝，并给出这些页码：运行时没有它的三种形式，即每字符 4 字节、用 UTF-8 空格填充的 `PIC U(n)`（p. 176）、`BYTE-LENGTH`（p. 207）和 `DYNAMIC LENGTH`（p. 195），也没有它们的移动、比较和函数。IBM 和 Micro Focus 以外的方言把它们作为只有这两者才有的数据项拒绝。
- IBM 的 DBCS 数据项（`USAGE DISPLAY-1`）采用 CODEPAGE 的 CCSID 中的 DBCS 部分，该 CCSID 必须是表 47 中的混合 EBCDIC 代码页之一：930、939、1390、1399、5026、5035、933、1364、935、1388 或 937。默认的 1140 没有 DBCS 部分（Programming Guide 6.4，pp. 353–354）。由于 Cobaltite 以 ASCII 运行 IBM 的程序，上文对 DBCS 数据项的拒绝保持不变。

#### Micro Focus 的国家字符和 DBCS 数据项

对 Micro Focus，国家字符数据项同样会被拒绝，理由如下；在指令 `DBCS` 下的 DBCS 数据项则受支持，见下文。其手册关于国家字符数据项讲到的：

- `USAGE NATIONAL` 为 UTF-16（6.0 起的 HRLHLHPDF40Q；HHNLCHUNIC01），字节序为机器的字节序，在 Intel 上低字节在前，除非给出指令 `UNICODE"PORTABLE"`（HHNLCHUNIC03；HRCDRHCDIR8B）；由于这些数据项被拒绝，`UNICODE"PORTABLE"` 在这里不改变任何东西。`NX"…"` 给出代码单元，高字节在前（HHNLCHUNIC05）。
- `N"…"` 在运行时从区域设置（locale）的代码页转换为 UTF-16（HHNLCHUNIC02）。在默认的 `NSYMBOL"DBCS"` 下它是 DBCS 字面量，没有 `USAGE` 的 `PIC N` 是 DBCS（HRCDRHCDIR8A）。
- 国家字符的 `SPACE` 是 `NX"0020"`，`HIGH-VALUE` 是 `NX"FFFF"`，`QUOTE` 是 `NX"0022"`（HRLHLHCLANU014F004，6.0 起）；右对齐的数据项用 `NX"0020"` 填充（HRLHLHPDF40B）。`NATIONAL"2"` 允许带 `USAGE NATIONAL` 的数字和编辑数据项，默认是 `NATIONAL"1"`（GUID-485FD903）。

任何版本都没有讲到的：

- 国家字符数据项如何显示和接受（HRLHLHPDF80D、HRLHLHPDF801）。
- 如何比较、用哪个排序序列、与字母数字数据项如何比较（HRLHLHPDF60A、HRLHLHPDF60C）。
- `MOVE` 中字母数字数据项和数字如何变成国家字符。到 4.0 为止这种 `MOVE` 不被允许，且不做转换；从 5.0 起 HRLHLHPDFA02 的表允许它，但没有规则说明如何转换。
- 国家字符数据项的 `ZERO` 和 `LOW-VALUE` 没有给出。
- 两个页面对 `PIC N` 是什么意见不一：USAGE（HRLHLHPDF40Q）使其为国家字符，HRLHLHCLANU950 使其为 `DISPLAY-1`；由 `NSYMBOL` 决定。

仅在国家字符数据项之间的移动可以执行，但程序无法显示或比较它们。

我们查阅了 Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的日文手册，包括 Programmer's Guide 中关于 Unicode 的页面（HHNLCHUNIC01 到 05）以及 5.0、8.0 和 11.0 的指令 `NATIONAL`、`NSYMBOL`、`UNICODE`、`NCHAR` 和 `DBCS`，还有 Net Express 3.0 到 4.0、Server Express 1.0 到 5.0 和 Object COBOL 4.1。Net Express 4.0 最先有国家字符字面量和 `USAGE NATIONAL`；更早的版本只有 `NATIONAL-OF`、`DISPLAY-OF` 和 `CHAR-NATIONAL`。

<a id="utf-8-items-of-micro-focus"></a>

Micro Focus 的 UTF-8 数据项（`PIC U`、`U"…"`、`UX"…"`）在每个级别都会被拒绝：低于级别 21 时因为该版本没有它们，从级别 21 起因为运行时还没有它们的规则。它们并非只属于 IBM（[evidence.md](evidence.md#mf-pic-u)）。

| 级别 | 手册所述 | Cobaltite 的处理 |
| --- | --- | --- |
| 20 及以下（5.0 及更早；COBOL Server 2.3J 为 18） | 3.0 到 5.0 的 Language Reference 中没有 `PIC U`、`BYTE-LENGTH` 和 UTF-8 字面量 | 作为该版本没有的内容拒绝：Micro Focus 从 6.0（级别 `MF"21"`）起才有它们（HRLHLHPDF40G、HRCDRHCDIR4E） |
| 21（6.0、7.0）及以上，以及单独的 `MF` | `PIC U`、`BYTE-LENGTH`、`U"…"`、`UX"…"`、`GROUP-USAGE UTF-8`（6.0 的新功能 GUID-60E2DD1E；PICTURE，HRLHLHPDF40G；级别，HRCDRHCDIR4E） | 拒绝，给出下列规则并说明 “not executed yet” |
| 22（8.0）及以上 | 指令 `DISPLAY-PICU`（GUID-44E3F22D、GUID-D7ABC936） | 接受但不起作用，见[指令](#哪些选项改变程序的行为) |

- 运行时需要的规则，拒绝信息中逐一给出：每字符 4 字节，用 x'20' 填充，在字符边界截断（UTF-8 数据，GUID-ED574236）；`BYTE-LENGTH n` 恰好 n 字节（HRLHLHPDF40G）；`VALUE` 转换字母数字字面量（HRLHLHPDF40R）；`U` 和 `UX` 字面量按 UTF-8 检查（GUID-03D75585）；`MOVE` 把其他发送项转换为 UTF-8（HRLHLHPDFA02）；比较时用 UTF-8 空格填充并忽略排序序列（HRLHLHPDF60C）；`GROUP-USAGE UTF-8` 只含 `BYTE-LENGTH` 数据项（HRLHLHPDF40V）；`LENGTH` 计算字符数（HRLHLHPDF70O）；`DISPLAY-PICU` 为显示而转换它们（GUID-D7ABC936）。
- 测试：`micro_focus_utf8_items_from_level_21_are_refused_with_their_pages` 和 `micro_focus_utf8_items_below_level_21_are_refused_as_not_in_the_version`（`crates/cobaltite-interp/tests/national.rs`）。

在指令 `DBCS` 下适用 Language Reference 的 “DBCS Support” 一章（HRLHLHDBCS01），其数据项受支持：没有 `USAGE` 的 `PIC N`（在默认的 `NSYMBOL"DBCS"` 下为 DBCS，HRCDRHCDIR8A）或带 `USAGE DISPLAY-1` 的 `PIC N`、`PIC G`，以及 `N"…"` 和 `G"…"` 字面量（HRLHLHDBCS0T、HRLHLHDBCS0W）。

适用哪一级 `DBCS`：

- `DBCS"3"` 允许所有这些，`DBCS"2"` 只允许 `PIC G` 和 G 字面量（HRCDRHCDIR2I）。
- 级别由程序给出，否则取默认值：Windows 上为 `DBCS"3"`，UNIX 上为 `NODBCS`（HRCDRHCDIR2I）。因此规则必须给出 `platform`（见 semantic-rules.md），否则这些数据项被拒绝。
- 在 UNIX 上，除非程序给出 `DBCS` 或 `NODBCS`，它们也被拒绝，因为默认方言 `DIALECT"MF"` 设置 `DBCS"3"`（HRCDRHCDIR2P、HRCDRHCDIRB7），与该页面相矛盾。
- `SAA`、`VSC2"2"`、`VSC2"3"` 和 `MF"7"` 设置 `DBCS"2"`；`COBOL370`、`MF"8"` 及以上和 `XOPEN` 设置 `DBCS"3"`（HRCDRHCDIR2I）。

字符和空格：

- 字符采用源程序的代码页，由 `--encoding` 给出，即 Shift_JIS 或 EUC-JP；没有它则这些数据项被拒绝。
- 固定格式和可变格式的列按该代码页的字节计数，所以 EUC 的半角片假名占两列（FLAGEUC 的消息 1092，HRCDRHCDIRCH；HRLHLHINTR01U999）；IBM 和 GC 也一样（[input.md](input.md#源程序的编码)）。
- 在 `DBSPACE`（`MF"7"` 以上的默认值）下，DBCS 空格在 Shift JIS 中为 X'8140'，在 EUC 中为 X'A1A1'（HRLHLHEDBC0N）；在 `NODBSPACE` 下为 x"2020"（HRCDRHCDIR2J）。
- `DBSPACE"MIXED"` 被接受（自 T0228 起）。它是 `DBSPACE` 的一种形式，所以 DBCS 空格和填充与 `DBSPACE` 相同；它自己的规则只针对与 `SPACE` 的比较（HRCDRHCDIR2J）。
  - 在 `IF`、`EVALUATE` 和 `PERFORM UNTIL` 中，数据项与 `SPACE` 的等于或不等于比较按该页面进行。PIC G 或 N 的项，若每两个字节是一个 DBCS 空格或两个单字节空格，则等于 `SPACE`。字母数字项（也包括组项和引用修改的部分），若只含单字节空格和 DBCS 空格，则等于 `SPACE`；DBCS 空格可在任何字节位置，但须在项内。
  - 长度不同的两个数据项，在较短者的长度内没有差异时，若较长者的其余部分按上述规则等于 `SPACE`，则相等。
  - 页面没有提到其他比较：大小顺序（`<`、`>`、`THRU`）、字面量、88 级、`SEARCH` 和其他表意常量。它们按一般规则执行。只有当页面规则认为两者相等、一般规则认为不等，并且该关系因此给出与相等时不同的结果时，程序才停止，并给出指明 HRCDRHCDIR2J 的消息。
    - X = x"208140208140" 时，`X >= SPACE`、`SPACE <= X` 和 `WHEN SPACE THRU "Z"` 照常执行；`X > SPACE` 和 `X <= SPACE` 停止。
    - `SEARCH ALL` 和顺序 `SEARCH` 遵循同一规则，`SEARCH ALL` 折半查找表时的大小比较也是如此。
  - 只有类别为字母数字的项才算页面所说的英数字：PIC X 项、组项和引用修改的部分。PIC A 和字母数字编辑项按一般规则执行，与上面相同，只在结果不同处停止。
  - 拒绝：`DBSPACE"MIXED"` 与 `CHARSET"EBCDIC"` 同用（顺序不限），页面称其行为未定义；在它之后作为依赖设置 `DBSPACE` 的指令（`NCHAR"2"`、`SAA` 等），因为没有页面说明规则是否保留；源代码的代码页未给出时的这些比较，因为系统的 DBCS 空格取决于它。其后的 `DBSPACE` 和 `NODBSPACE` 关闭这些规则。
  - 解释器、编译后的程序（`cbl_compare_mixed`）和 Java（自己的实现 `Cobol.compareMixed`）结果相同。测试：cobaltite-runtime 的 `mixed_spaces_hrcdrhcdir2j`，options.rs 的 `micro_focus_dbspace_mixed_hrcdrhcdir2j`，interp micro_focus_dbcs.rs 的 `dbspace_mixed_comparisons_hrcdrhcdir2j` 和 `dbspace_mixed_refusals_hrcdrhcdir2j`，cobaltite-java micro_focus.rs 的 `dbspace_mixed_hrcdrhcdir2j`，以及编译的程序 `dbspace-mixed-mf.cbl`。

各语句对 DBCS 数据项的作用：

- `MOVE`：DBCS 数据项与字母数字和字母数据项可以混用，字节保持原样，DBCS 接收项用 DBCS 空格填充（HRLHLHDBCS16）。被拒绝的：奇数个字节的填充；把 DBCS 字面量移到非 DBCS 数据项。
- 把 DBCS 数据项 `MOVE` 到更长的字母数字项，只在 `NODBSPACE` 下执行，用 x"20" 填充（[证据](evidence.md#mf-dbcs-strictness)）：
  - `NODBSPACE` 时 DBCS 空格是两个单字节空格 x"2020"（HRCDRHCDIR2J），因此 HRLHLHDBCS16 的 DBCS 空格与 Mixed Data Items 的单字节空格是相同的字节。
  - `DBSPACE`（`MF"7"` 以上的默认值）时拒绝：各页面互相矛盾（HRLHLHDBCS16 为 DBCS 空格，Mixed Data Items 为单字节空格，一般 `MOVE` 页面不允许这种 `MOVE`），消息列出这些页面。
  - 奇数个填充字节，即半个 DBCS 空格，被拒绝，因为没有页面说明。
  - 没有固定长度的发送项或接收项（引用修改、可变长度）被拒绝，因为填充多少要到运行时才知道。
- DBCS 数据项的 `VALUE` 为 DBCS 字面量或 `SPACE`（HRLHLHDBCS0X、HRLHLHDBCS01U777）。带引号的字面量即使含 DBCS 字符也被拒绝，因为它是字母数字的（HRLHLHDBCS01S015）；带引号的 NCHAR 字面量属于指令 `NCHAR`，它与 `DBCS` 互斥（HRCDRHCDIR4J）。
- 能用字母数字数据项的地方就能用 DBCS 数据项（HRLHLHDBCS01S010）：`DISPLAY` 显示其字节，`INITIALIZE` 用 DBCS 空格填充（HRLHLHDBCS14）。引用修改按 DBCS 字符计数。
- 能用字母数字字面量的地方就能用 DBCS 字面量（HRLHLHDBCS01S014）：在 `EVALUATE` 中与关系条件相同；在 `STOP` 之后（HRLHLHDBCS18）；作为 `CALL` 的参数时传递其字节；在表的 `VALUE` 中；`DISPLAY` 显示其字节。带 `ALL` 时它是表意常量（HRLHLHDBCS01S012），可用于 `MOVE` 和比较。它不能用在 `CURRENCY SIGN`、`ALPHABET` 或 `CLASS` 中（HRLHLHDBCS0P）。
- `STRING`、`UNSTRING` 和 `INSPECT`：只要有一个数据项或字面量属于 DBCS 类，除指针和计数外全部都必须是，指针和计数按 DBCS 字符计（HRLHLHDBCS19、HRLHLHDBCS1A、HRLHLHDBCS15）；此时 `SPACE` 是 DBCS 字面量。`UNSTRING` 的各段按 `MOVE` 移动（HRLHLHDBCS10）；另一类的接收项被拒绝，因为这种移动可能需要填充，而 HRLHLHDBCS16 未作说明。
- `INITIALIZE ... REPLACING DBCS`、`NATIONAL` 或 `NATIONAL-EDITED` 作用于 DBCS 数据项（HRLHLHDBCS14），它们按 `MOVE` 得到 DBCS 字面量、数据项或 `SPACE`。同时给出其中多个类别会被拒绝，因为页面没有说明以哪个为准。
- DBCS 数据项的 88 层数据项的值为 DBCS 字面量或 `SPACE`，并且只有这样的数据项才有 DBCS 字面量（HRLHLHDBCS0X）。
- 比较为二进制比较，按字节进行，不管 `PROGRAM COLLATING SEQUENCE`，较短的操作数用 DBCS 空格补齐。每个操作数为 DBCS 数据项、组项、DBCS 字面量或 `SPACE`（HRLHLHDBCS0ZU902）；字母数字项或带引号的字面量被拒绝，消息说明原因（HRLHLHDBCS01S015）。
- 带 DBCS 字符的 `SORT` 键以同样方式比较（HRLHLHPDFC04）。

仍被拒绝的：

- 类条件 `DBCS`、`KANJI` 和 `JAPANESE`，它们调用操作系统（HRLHLHDBCS0ZU903）。
- 向 DBCS 数据项 `ACCEPT`，其填充方式页面未作说明（HRLHLHDBCS11）。
- 带 `DBCSSOSI` 的 DBCS 字面量（HRCDRHCDIR8M）。
- `INIT-BY-TYPE` 下没有 `VALUE` 的 DBCS 数据项，其页面未列出它们（GUID-FC6FFD2F）。
- 没有页面描述的 `NODBCS` 和 `DBCS"1"`。
- DBCS 字面量含有不是该代码页 DBCS 字符的字符：在默认的 `DBCHECK` 下这是错误 1048；在 `NODBCHECK` 下不检查，而没有页面说明它这时有哪些字节，因此拒绝（HRCDRHCDIR2H）。

名字、编辑和函数：

- 由 DBCS 字符组成的 `PROGRAM-ID` 与其他名字一样处理（HRLHLHDBCS0L）。
- 由于 MF 不再禁止，DBCS 字面量可以作为 `CALL` 和 `CANCEL` 中的程序名（HRLHLHDBCS12、HRLHLHDBCS13）以及 `ASSIGN` 中的文件名（HRLHLHDBCS0Q）：名字就是其字符，与由这些字符组成的字母数字字面量相同；DBCS 类数据项中的名字被拒绝，因为页面没有说明其末尾的 DBCS 空格是否属于名字。
- `JUSTIFIED` 的 DBCS 数据项从右边填充，从左边截断（HRLHLHDBCS0S）。
- 带 `B` 的 `PIC G` 是 DBCS 编辑数据项，每个 `B` 插入一个 DBCS 空格（HRLHLHDBCS0T）；这种数据项不能是 `JUSTIFIED`，也不能是 `STRING` 或 `UNSTRING` 的接收项；`B` 与 `N` 一起时被拒绝，因为页面只有 `G` 和 `B`。
- `LENGTH` 和 `BYTE-LENGTH` 接受 DBCS 字面量（HRLHLHDBCS01S014）和 DBCS 数据项，以字节计，与国家字符以外任何类的数据项相同（HRLHLHPDF70O）；IBM 的 `LENGTH` 不接受 DBCS 数据项（其 6.4 Language Reference 第 583 页）。
- 其他函数不接受 DBCS 字面量，因为其页面没有说明它们按一个字节还是两个字节取字符，而 `REVERSE` 和 `UPPER-CASE` 必须知道这一点（测试见 `micro_focus_dbcs.rs`）。

指令 `NCHAR"2"`（以及不带值的 `NCHAR` 和 `JAPANESE`）自 2026-12-22 起被接受。从字母数字数据项到 NCHAR 数据项的 `MOVE` 也会执行：只有遇到空格以外的单字节字符时才使程序停止，因为任何版本的手册都没有“对应的双字节字符”对照表（[evidence.md](evidence.md)）。

- 由 `N` 组成的图形（也可带 `B`、`/` 或 `0`，即 NCHAR-EDITED，不带 `USAGE`），以及带这种图形的 `USAGE NCHAR` 或 `JAPANESE`，构成 NCHAR 类数据项，每个字符 2 个字节，采用源程序的代码页（Shift JIS 或 EUC）；`SYNCHRONIZED` 被忽略，`BLANK WHEN ZERO` 被拒绝（HRCDRHCDIR4J、HRCDRHCDIR8V、HRLHLHEDBC0O）。没有该指令时 `USAGE NCHAR` 被拒绝，因为这些扩展由该指令开启（HRLHLHEDBC01）。
- “NCHAR 和 DBCS 是互斥的指令”（HRCDRHCDIR4J）：与 `NCHAR` 一起给出的 `DBCS` 无论顺序如何都被拒绝（`NODBCS` 不算），`PIC G` 和 G 字面量也被拒绝。默认的 `LANGLEVEL"24"` 立即设置的 `DBCS"3"`（HRCDRHCDIR4E）不是程序给出的 `DBCS`，因此单独的 `NCHAR"2"` 在 Windows 上也能执行。
- `NCHAR"2"` 设置 `DBSPACE`，因此 DBCS 空格在 Shift JIS 中为 X"8140"，在 EUC 中为 X"A1A1"（HRCDRHCDIR2J、HRLHLHEDBC0N）；其后的 `NODBSPACE` 按指令顺序重新设为 x"2020"。
- 代码集是区域设置（locale）的代码集。在 UTF-8 区域设置下，DBCS 空格输出为单字节空格（Rocket 白皮书 MFWPV3-2402-00MFB，第 4 页），没有页面说明此时 NCHAR 类是什么：Shift JIS 和 EUC 以外的编码被拒绝。
- 执行：没有 `VALUE` 的数据项为单字节空格（lhedbc01.htm “Spaces”）；`VALUE` 中的 N 字面量和 `SPACE`（HRLHLHEDBC0P）；`SPACE` 和不带 `REPLACING` 的 `INITIALIZE`，给出 DBCS 空格（Net Express 5.1 WP1 的 lhedbc01.htm）。
- `INITIALIZE ... REPLACING NCHAR` 或 `JAPANESE` 初始化 NCHAR 类别的数据项，且只初始化它们，与 `MOVE` 相同：N 字面量或 `SPACE` 以 DBCS 空格填充，字母数字字面量或数据项按下表转换。两者同时给出，或与 `DBCS`、`NATIONAL` 一起给出，按该页的语法规则是错误（HRLHLHEDBC0W；COBOL 3.2 的 additional-topics-49.htm）；`NATIONAL-EDITED` 可以同时给出，它不指 NCHAR 数据项。`BY` 后的 `ZERO`、`QUOTE`、`HIGH-VALUE` 和数字与 `MOVE` 一样被拒绝；没有指令 `NCHAR`（它开启该扩展，HRLHLHEDBC01）时两个类别都被拒绝。测试 `nchar2_initialize_replacing_nchar_hrlhlhedbc0w`。
- 类测试 `JAPANESE` 以及 `INITIALIZE` 的类别 `NCHAR` 和 `JAPANESE` 从级别 10（`MF:10`）起是语法：COBOL 3.2 的 Additional Topics 中的 NCHAR 一章有它们（additional-topics-49.htm，HP 为 MPE/iX 5.0 印行的版本），Net Express 5.0（lhedbc0u.htm、lhedbc0w.htm）和 Enterprise Developer 2.1（HRLHLHEDBC0U、HRLHLHEDBC0W）也有。`DBCS` 和 `KANJI` 仍从级别 19 起。测试 `nchar_extension_of_cobol_3_2_additional_topics_49`。

`MOVE` 按 HRLHLHEDBC0Y 的表执行：

| 发送项 | 接收项 | 结果 |
| --- | --- | --- |
| NCHAR 数据项或 N 字面量 | NCHAR、NCHAR-EDITED、JUSTIFIED NCHAR | 字节不变，用 DBCS 空格填充（G3、G4、G5） |
| NCHAR 数据项或 N 字面量 | 不带 `JUSTIFIED` 的字母数字 | 字节不变，截断或用单字节空格填充（G2） |
| 字母数字、字母或组数据项 | NCHAR、NCHAR-EDITED | DBCS 字符不变，x"20" 变为一个 DBCS 空格（G1、G4；HRCDRHCDIR4J）；其他字节使程序停止 |
| 字母数字字面量（包括十六进制）或带它的 `ALL` | NCHAR、NCHAR-EDITED | 在降级（lower）程序时同样转换；其他单字节字符此时被拒绝 |
| NCHAR 以外的任何项 | JUSTIFIED NCHAR | 错误（S2） |
| NCHAR-EDITED | 任何项 | 错误（S1） |

- 只转换被传送的部分：被截掉的部分不检查。DBCS 字符的首字节后面没有能结束它的字节时，程序也停止。EUC 中的半角片假名（x"8E" 加一个字节）和三字节字符（x"8F" 加两个字节）同样使程序停止，消息给出它们的长度；`MOVE CORRESPONDING` 对每一对作同样的检查。
- NCHAR-EDITED 对 `B` 放入 X"8140"/X"A1A1"，对 `0` 放入 X"824F"/X"A3B0"，在 EUC 中对 `/` 放入 X"A1BF"（HRLHLHEDBC0N）。拒绝：Shift JIS 中的 `/`，各版本都印为 x"851E"，这不是 Shift JIS 的字符；带 `NODBSPACE` 的 `B`，它可能是 X"8140" 也可能是 x"2020"（HRCDRHCDIR2J）。
- 本机程序用同一个运行时传送。Java 拒绝 NCHAR 类数据项，因为它没有 DBCS 数据项。
- 比较按字节进行，两个 NCHAR 操作数中较短的用 DBCS 空格填充；长度不同的组数据项被拒绝，因为页面只对 DBCS 操作数填充（HRLHLHEDBC0T）。`STRING`、`UNSTRING` 和 `INSPECT` 拒绝混合操作数（HRLHLHEDBC0X、HRLHLHEDBC10、HRLHLHEDBC11）。

仍被拒绝的，各附上未作规定的页面：

- `VALUE` 中只含 DBCS 字符的带引号字面量，以及 `VALUE` 或 `MOVE` 中的 `ZERO`、`HIGH-VALUE`、`LOW-VALUE` 或 `QUOTE`。Net Express 5.1 WP1 把它们算作 NCHAR 字面量（lhedbc01.htm “NCHAR Literals”“Figurative Constants”，带有值），但 Visual COBOL 把 NCHAR 章的字面量交给 DBCS 章（HRLHLHEDBC01S010），那里带引号的字面量是字母数字的（HRLHLHDBCS01S015），只有 `SPACE` 是 DBCS 字面量（HRLHLHDBCS01U777）。`VALUE` 中的字母数字字面量是错误（HRLHLHEDBC0P）。
- `IS JAPANESE`：没有页面说明哪些字节对是有效的双字节字符，而且 Net Express 5.1 WP1 把全为空格的数据项算在内，Visual COBOL 则不算（lhedbc0u.htm、HRLHLHEDBC0U）。
- `ACCEPT` 格式 1，它不转换，但没有页面说明较短的行用什么填充（HRLHLHEDBC0V）；屏幕上的 `ACCEPT`，它用同一张缺失的表转换单字节字符（HRLHLHEDBC0V 格式 4 和 5），包括作为一个字段输入的、含有 NCHAR 数据项的组（块模式、`MS`）。
- `INITIALIZE ... REPLACING DBCS`、`NATIONAL` 或 `NATIONAL-EDITED`，因为 NCHAR 数据项属于 NCHAR 类别（HRLHLHEDBC0W）。
- `NCHAR"1"`，除空格的扩展外没有页面描述它的规则（HRCDRHCDIR4J）。

含有 `USAGE NCHAR` 或 `JAPANESE` 数据项的记录在没有该指令时也能布局，图形中每个 `N`、`B`、`/` 和 `0` 占 2 个字节（Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的 HRLHLHEDBC0N、HRLHLHEDBC0O），可以整体移动和写出。

“对应的双字节字符”对照表查过的手册：Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的日文手册、Net Express 3.0 到 4.0、Server Express 1.0 到 5.0，以及 Object COBOL 4.1，2026-12 又查了一次（[evidence.md](evidence.md)）。

`DISPLAY` 显示 IBM 的带符号数字时，与 `DISPSIGN(COMPAT)`（其编译器的默认值）相同：没有小数点，符号在最后一位数字中，因此 `-12.2` 显示为 `12K`。正数只有在是区位十进制时才有这样的字母（`12B`）。这里区位十进制数总是带有该字母；而在大型机上，向其所属组项移入无符号数字之后则不带。为便于阅读，可在规则文件的 `[run]` 下设置 `display-numbers = "readable"`。这是 GnuCOBOL 的做法。使用 `-std=ibm`（`--rules GC,GC+IBM`）时显示为 `122-`。

规则 `run.byte-order` 规定 IBM 的 `COMP-5`、指针和索引的字节顺序：`big-endian`，最高字节在前，或 `little-endian`，最低字节在前。IBM 为 `big-endian`，其 Language Reference 对所有二进制数据都是这样说的；cobc 3.2 为 `little-endian`，使用 `-std=ibm` 时也是如此，与 Intel 上相同。对 Micro Focus，手册将其留给系统决定，这里取 `little-endian`，即 Windows 的情况。`BINARY` 和 `COMP` 总是 `big-endian`。

`BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` 等与 2、4、9 和 18 位的 `COMP-5` 数据项相同，对 cobc 3.2 也是如此。如果 `ADD` 或 `SUBTRACT` 给这类无符号数据项或 `COMP-5` 数据项一个小于零的数，cobc 保留其位模式，因此 -1 在一个字节中为 255。`cobaltite run` 则去掉符号，与 cobc 对 `COMPUTE` 和 `MOVE` 的做法相同。

按 GnuCOBOL 的规则，`SYNCHRONIZED` 在没有 `VALUE` 的数据之后留出的空闲字节，与这些数据一样填充：填空格或 `0`。在组项的表中，cobc 3.2 对第一个元素中的少数这类字节填充方式不同，这一点不予遵循。

使用 `-std=ibm` 和 `-std=mf` 时，cobc 不会将 `BINARY` 和 `COMP` 中的数字截断为 `PICTURE` 的位数：它们可以容纳其字节所能放下的任何数，与 `COMP-5` 一样。这是 `[run]` 下的规则 `binary = "bytes"`。上文关于 `COMP-5` 的 `ADD` 和 `SUBTRACT` 的说明同样适用于它们。

程序也可以按 cobc 3.2 的 `-std=mf` 方式执行，即 `--rules GC,GC+MF`。此时所有没有 `VALUE` 的数据开始时都是空格，包括任何 `USAGE` 的数字和索引。只有带 `SIGN SEPARATE` 的数据项为零，`EXTERNAL` 数据和文件记录为 `LOW-VALUES`。Micro Focus 本身是否也这样做，尚不清楚。重定义另一数据项且带 `SIGN SEPARATE` 的 01 层或 77 层数据项，在 cobc 3.2 中一开始就为零，即使另一数据项有 `VALUE`。这被视为错误，不予遵循。

`SEARCH ALL` 每次将表中剩余部分对半分。表必须有序，且最多只能有一个元素具有这些键；否则找到哪一个（如果能找到的话）是未定义的。IBM 的手册没有说明找不到时索引位于何处。这两点都与 cobc 3.2 相同，对 cobc 3.2 而言，索引位于最后查看的那个元素。`WHEN` 必须符合 IBM 手册的要求，对 GnuCOBOL 也是如此：cobc 还接受索引以外的其他下标，并且不要求排在其他键之前的键。对 GnuCOBOL，`VARYING` 之后的数据项在每次继续时获得索引的值。对 IBM，它每次加一。

`COMP-1` 和 `COMP-2` 对 GnuCOBOL 是二进制的，对 IBM 是十六进制的：其中可以存放的数不同，字节也不同。按 GnuCOBOL 的规则，两个这样的数如果相差不到千万分之一则视为相等，带小数的数也是如此，但整数或表达式不是。这与 cobc 3.2 相同。cobc 3.2 中 `ROUNDED` 对它们的作用不予遵循：它使 1 / 1000 比 0.001 稍大。

IBM 的这类数据项按其手册所述处理，未与大型机做过比较。`ROUNDED` 对它们不起作用，因为结果总是经过舍入。手册没有说明如何舍入；这里取最接近的可表示数，因此最后一位十六进制数字可能不同。定点数从 `COMP-1` 获得 9 位数字，从 `COMP-2` 获得 18 位。`VALUE` 必须是浮点字面量，例如 `1.5E0`，或者是零。

说明性过程在执行完毕之前因自身出错而再次被需要时，同样使程序出错终止。COBOL 对此未作定义；GnuCOBOL 会再次执行它。对 IBM，即使错误属于其手册所说的严重错误（对此手册未作说明），程序在说明性过程之后也继续执行。

按 IBM 的规则，含有 `SQRT`、`MEAN` 或 `ANNUITY` 等函数的表达式整体以浮点计算，结果按 Programming Guide 所述进行舍入，有 14 位十六进制数字。大型机上的函数末尾几位可能不同。按 GnuCOBOL 的规则，这些函数有 96 位数字。`DISPLAY` 显示全部数字，与 cobc 相同。1000000000 至 2147483647 之间的结果显示全部数字，而 cobc 3.2 会丢掉第一位。`SQRT(-1)` 之类的无效实参对两者都会使程序终止，而 cobc 给出零。`RANDOM` 有自己的一套数，`WHEN-COMPILED` 为程序启动的时间。

对 IBM，`NUMVAL` 和 `NUMVAL-C` 也是这类函数，尽管它们从文本中精确地得到数：它们 "return long (64-bit) floating-point values"（Enterprise COBOL 6.4 的 Programming Guide，"Converting to numbers (NUMVAL, NUMVAL-C, NUMVAL-F)"，第 115 页；其 Language Reference 称结果为 "a floating-point approximation"，第 605 页）。因此整个表达式以浮点计算（Programming Guide，"Fixed-point contrasted with floating-point arithmetic"，第 62 页），取最接近文本中那个数的数。

IBM 某版本没有的函数：

- Enterprise COBOL 6.4 没有 `FRACTION-PART`、`CONCATENATE`、`SUBSTITUTE` 和 `SUBSTITUTE-CASE`。按其 Language Reference，这些名称此时是用户函数的名称，程序会被拒绝。
- 规则的 `syntax` 中给出的 IBM 版本尚没有的函数（按该版本的 Language Reference）也会被拒绝，例如 `IBM:6.1` 下的 `TRIM`。5.1 具有 5.2 的函数，因为 6.4 的 Migration Guide 说明了 5.1 的变更。
- 对不在这些版本之中的版本，函数是未知的，每一个都会被拒绝。

对 Micro Focus，同样按 `syntax` 中 `MFLEVEL` 的级别（`syntax = "MF:21"`）处理，函数取自其 Language Reference（`crates/cobaltite-ir/src/functions.rs` 中的 `OF_MF`）。级别和 IBM 的版本一样：`--dialect` 带版本时取它的（例如 `--dialect MF:12`，有 `--rules` 时也一样），否则取 `syntax` 的；源程序中的选项也用它（`FLAGCD`）。一个级别具有其所有产品的函数。任何级别都没有的名称，例如 `CONCATENATE`，与 IBM 一样被拒绝。

各级别有的函数：

- Net Express 3.0、3.1 和 4.0、Server Express 2.0，以及 Visual COBOL 和 Enterprise Developer 3.0 和 4.0（级别 11 到 19）有相同的 56 个函数（`lrpdf7.htm`、`HRLHLHPDF795`）。
- 2.2 Update 2 和 2.3（级别 18）增加了 `ULENGTH`、`UPOS`、`USUBSTR`、`USUPPLEMENTARY`、`UVALID` 和 `UWIDTH`，参数为 UTF-8 文本的字母或字母数字数据（ED22U2 的 ULENGTH，GUID-B1074B5A；ED21、ED22 和 ED22U1 的该页为 404）。它们的表 HRLHLHPDF795 没有列出这些函数，但页面存在，所以 3.0 到 5.0（19、20）也有；6.0 增加了国家字符和 UTF-8 参数（GUID-60E2DD1E）。它们作为尚未执行的函数被拒绝，并给出该页码（[evidence.md](evidence.md#mf-pic-u)）；级别 18 以下则作为该级别没有的函数被拒绝。
- 6.0（21）增加了 `BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`HEX-OF`、`HEX-TO-CHAR`、`NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F`、`TRIM`，以及有单独页面但不在表中的 `BOOLEAN-OF-INTEGER` 和 `INTEGER-OF-BOOLEAN`。
- 同一级别的 7.0 增加了 `TEST-DATE-YYYYMMDD` 和 `TEST-DAY-YYYYDDD`。
- 8.0（22）增加了 `COMBINED-DATETIME`、五个 `FORMATTED-` 函数、`INTEGER-OF-FORMATTED-DATE`、`SECONDS-FROM-FORMATTED-TIME`、`SECONDS-PAST-MIDNIGHT`、`TEST-FORMATTED-DATETIME` 和 `UUID4`。
- 9.0 增加了 `CONTENT-OF`，10.0 和 11.0 的手册没有它，12.0 的又有。
- Visual COBOL 和 Enterprise Developer 2.1 到 2.3（级别 16 到 18）也有这 56 个（amc.rocketsoftware.co.jp 上 ED21、ED22、ED22U1、ED22U2 和 ED23 的 HRLHLHPDF795），Net Express 5.0、5.0 WS3 和 5.1 WS1 以及 Server Express 5.1（级别 12；其目录 `lhtocc.htm` 和 `lrtocc.htm` 中的“... Function”条目）也一样。
- Visual COBOL 12.0 属于级别 24（其 Directives 中 `LANGLEVEL` 的“11.0 or later”），它的 87 个函数（“Definitions of Functions”下的“The ... Function”主题）就是 8.0 的那些，`CONTENT-OF` 也在其中。
- 级别 13 到 15（Net Express 5.1 WS2 到 6.0 SP1、Visual COBOL R1，HRCDRHCDIR4E）按其前后级别都有的 56 个函数处理，因为没有找到它们的函数列表。级别 12 之后才有的函数（例如 `TRIM`）在这些级别被拒绝时，理由是无法确定有没有，而不是说这些级别没有它。
  - 被存档截断的 Studio Enterprise Edition 6.0 SP1 for UNIX 帮助与此相符：其目录列出 56 个函数页，代码与 Enterprise Developer 2.1 相同，仍完整的 23 页（ABS 到 INTEGER-PART）名称也相同。其函数表（`HRLHLHPDF795`）已丢失，其 MFLEVEL 页只列到级别 12。
  - 查找记录：[evidence.md](evidence.md#mf-functions-13-15)。
- Object COBOL 4.1（级别 10，它的默认值）有这 56 个中的 53 个，只缺 `YEAR-TO-YYYY`、`DATE-TO-YYYYMMDD` 和 `DAY-TO-YYYYDDD`（`lrpdf7.htm` 的 11.9 节）。级别 10 有 Object COBOL 4.1 的 53 个，因为一个级别具有其所有产品的函数。
- 级别 9（COBOL 3.1、COBOL Workbench 3.1）也有 1989 年 Addendum 的 42 个；其余 11 个在级别 9 被拒绝（见下文）。
- 级别 7 和 8 有 1989 年 Addendum 的 42 个函数，其余 11 个被拒绝：Microsoft COBOL 4.5（级别 7，“MF(7)”）完全支持它们（其第一张磁盘的 README.DOC，“Intrinsic Functions”）；Microsoft COBOL 5.0 的帮助默认 `MF "8"`（cobol2.hlp 的主题 MF），列出的正是这 42 个（cobol1.hlp 的主题“Intrinsic Functions”）。
- 级别 7 以下没有函数：`FUNCTION` 是“when using MF(7)”时的新保留字（4.5 的 CBL-CMPT.DOC；`lrares.htm`）。

级别 9 为什么也有这 42 个（它自己的手册没有找到）：

- HP 为 MPE/iX 5.0 重印的 Micro Focus COBOL Language Reference（“Copyright (c) 1978-1994 Micro Focus”，3kranger.com 上的 BB243390047.15064，`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-*.htm`）是级别 10 的书：它列出 MF(10)，即“additional features in Micro Focus COBOL Version 3.2”（第 81 页），有 V3.2 随 MF(10) 加入的 `TYPEDEF`（第 33 页；COBOL 4.0.5 的变更说明），也有 V3.1 加入的 DBCS 和 NCHAR 数据项。
- 它的内部函数正是这 42 个，没有别的（第 47 到 49 页）；一个级别不会有同一产品线中更晚的产品所没有的函数，所以其余 11 个在级别 9 被拒绝。

找到这本书之前的查找记录：[evidence.md](evidence.md#mf-functions-level-9)。

其他方言同样只认其手册中的函数（`crates/cobaltite-ir/src/functions.rs` 中的 `functions_of`），按 `syntax` 中的方言名称，对 ISO 还按其版本；别的名称被拒绝：方言有用户函数的（ISO 2002 起、GnuCOBOL），作为用户函数拒绝，否则作为该方言没有的函数拒绝。

COBOL 85 的 1989 年修正（ISO 1989:1985/Amd 1）的 42 个函数，就是 COBOL 2002 最终委员会草案的 76 个（`iso/iso-iec-fcd-1989-2001.pdf` 的 15.6 到 15.81）减去其附录 D 第 77 项列为新增的 34 个；COBOL 85 本身没有函数（FIPS PUB 21-2）。各方言如下（2026-12-17 查）：

| 方言 | 函数 | 来源 |
| --- | --- | --- |
| `ISO:1985` | 这 42 个 | 这份修正，语法把它当作 COBOL 85 的一部分；修正本身不在这里，这 42 个取自 2001 年 Final Committee Draft 的 Annex D，依据是草案：它的样本（`iso/iso-1989-1985-amd-1-1992-sample.pdf`）在函数之前就结束了，FIPS PUB 21-4 只提到这个模块，没有列出函数（2026-12-18） |
| `ISO:2002` | 76 个：这 42 个和附录 D 第 77 项的 34 个 | 2001 年的最终委员会草案，第 15 章 |
| `ISO:2014` | 87 个：以上加 11 个，其中有 `TRIM` | 2009 年的委员会草案 1.2，第 15 章和附录 D.2 第 4 项（第 855 页） |
| `ISO:2023`、`ISO` | 2014 年的 87 个；别的名称未知 | 这里只有 ISO/IEC 1989:2023 的目录，止于第 15 章之前 |
| `GC` | GnuCOBOL 3.2 的 115 个，包括它未实现的 12 个 | GnuCOBOL Manual 3.2-dev 的附录 C（第 66 到 68 页），与 3.2 的 `cobc/reserved.c` 中的 `function_list` 相同，只差 `ABSOLUTE-VALUE`，它只由 `acu.words` 打开 |
| `ACU` | 这 42 个、`ABS`（也作 `ABSOLUTE-VALUE`）、`COUNT-LEADING`、`COUNT-TRAILING`、`INTERVAL-TIMER`、`TRIM` | extend 11.0 的附录 F（docs.rocketsoftware.com）；后四个随 10.2 加入（其发行说明第 31、32 页的 ECN-4487、ECN-4490）。它的 `TRIM` 有第二个参数，即要去掉的字符：只取它的第一个字符，从开头和结尾去掉；全部去掉时结果没有字符；它没有的 `LEADING` 和 `TRAILING` 被拒绝 |
| `RM` | 没有 | RM/COBOL 12 的 Language Reference 没有内部函数；`FUNCTION` 只是保留字（附录 A，第 445 页） |
| `ILE` | 60 个：这 42 个和另外 18 个，其中有 `TRIM`、`TRIML`、`TRIMR` 和日期时间函数 | ILE COBOL Language Reference 7.3（SC09-2539-09）的表 39 和第 483 到 519 页 |
| `TANDEM` | 这 42 个、`TEST-NUMVAL`、`TEST-NUMVAL-C` | NonStop COBOL Manual（862332-003）的表 97 到 100 和第 699 到 742 页 |
| `FUJITSU` | 56 个：这 42 个和另外 14 个，例如 `ADDR`、`STORED-CHAR-LENGTH` 和五个 .NET 函数 | NetCOBOL Language Reference V10.2 到 V12.2 的 2.7、6.6 和 12.9，五本都相同 |
| `HITACHI` | 拡張仕様編和使用の手引提到的那些，其中有 1989 年 42 个中的 40 个（没有 `ORD-MAX`、`ORD-MIN`）；别的名称未知 | 拡張仕様編（3021-3-605-60）和《COBOL2002 使用の手引 手引編》（3021-3-602-40）；其标准函数在《COBOL2002 言語 標準仕様編》中，无法获得 ²⁶ |

²⁶ `HITACHI` 的函数：

- 其标准函数在《COBOL2002 言語 標準仕様編》第 11 章，它只以 CD-ROM 提供（itpfdoc.hitachi.co.jp 的手册列表）。
- 拡張仕様編（3021-3-605-60）提到 `ADDR`（15.4.3）、OLE2（18.5）和 Unicode（25.5）的函数、21.10.2 扩展位数的那些（`ANNUITY`、`INTEGER`、`MAX`、`MOD` 等）、`TRIM`、`LENGTH`、`CURRENT-DATE` 和 `WHEN-COMPILED`。
- 《COBOL2002 使用の手引 手引編》（3021-3-602-40）提到会引发异常的函数（21.8.1 (1)，第 426、427 页）、四个 `EXCEPTION-` 函数（21.7.1，第 420 页），以及 `STANDARD-DEVIATION` 和 `VARIANCE`（-PortabilityCheck，第 723 页）。
- 它们引用的標準仕様編章节（11.18 `CURRENT-DATE`、11.22 到 11.25 四个 `EXCEPTION-` 函数、11.32 `LENGTH`、11.72 `WHEN-COMPILED`）不是 ISO 的顺序，所以其列表不能从 ISO 推出。
- 標準仕様編第 11 章至少有 71 节（`WHEN-COMPILED` 按拡張仕様編的版次是 11.71 或 11.72），比这里已知的函数多，所以还有别的函数，但不知道是哪些。
- 查过的其他手册没有提到上面以外的函数；25.5.5 中的 `NCHARPOS` 是数据项。

为找標準仕様編和函数名的查找记录：[evidence.md](evidence.md#hitachi-functions)。

因此 `ISO:1985`、`ISO:2002` 和 `ISO:2014` 的函数取自草案，因为正式出版的标准不在这里（2014 和 2023 的样本在目录的 15.3 处结束）。拒绝消息也写明这一点：`FUNCTION TRIM, which ISO COBOL 2002 does not have, as a function of the user; by its Final Committee Draft (2001), a draft, as the published standard is not here`。

编辑型 PICTURE 可以在其所有数字之后有 `P`，例如 `ZZZPP`；如果数字都是 `9`，也可以在其前面。其他形式会被拒绝，例如 `VPPZZ`，cobc 3.2 对它会得出奇怪的结果。对于这类数据项放不下的过大的数，会产生长度溢出错误（size error），而 cobc 只有在多出的位数与 `P` 的个数一样多时才能发现。

`NUMVAL-C` 采用其第二个实参中的货币符号，否则采用程序的货币符号。其中的字母必须大小写一致。对大多数格式不正确的文本，cobc 3.2 都能得出一个数，而 `cobaltite run` 会出错终止；cobc 3.2 的 `TEST-NUMVAL-C` 只认识符号的第一个字符。这两点都不予遵循。

`CURRENCY SIGN` 的字面量可以是任何字母数字字面量，因此也可以是十六进制字面量：`X"40"` 就是 `@`，与 cobc 3.2 相同。没有 `PICTURE SYMBOL` 时它必须是一个字符；有它时，图像中的符号是 `PICTURE SYMBOL` 的字面量。十六进制字面量只能由成对的十六进制数字组成：`X"+4"` 被拒绝。

各编译器排除的字符会被拒绝：

- IBM 按 Enterprise COBOL 6.4 Language Reference 第 129–130 页该子句的规定。
- Micro Focus 按 HRLHLHPDF205 中方言 MF 的规定（`C` 和 `R` 可以用，`E`、`N` 和 `G` 不可以，小写的符号就是其大写）。
- GnuCOBOL 按 cobc 3.2 所拒绝的（与 IBM 相同，但 `G` 和 `U` 可以用）。
- `PICTURE SYMBOL` 的货币字符串不能有数字和 `+ - . ,`（Micro Focus 和 GnuCOBOL 还有 `*`），对 Micro Focus 最多 32 字节，按源程序的编码计：Shift_JIS 在 X'81E0' 和 X'8790' 都有的 ≒ 都算 2 字节；字节未知的 U+FFFD 被拒绝（测试 `currency_string_bytes_in_the_encoding_of_the_source`）。

货币字符串如何编辑：

- 当该字符串不是符号本身时，例如 `"EUR" WITH PICTURE SYMBOL "@"`，图像中该符号的第一次出现给数据项的长度加上该字符串的字符数，之后每次出现加 1；编辑时在符号所在的位置放入该字符串，固定插入和浮动插入都是如此；从该数据项移出时再去掉它（Enterprise COBOL 6.4 Language Reference 第 210 页和第 221–223 页，HRLHLHPDF40G）。
- 当零使数据项全为空格或全为星号时（`BLANK WHEN ZERO`，或每一位都是 `Z` 或 `*`，第 224 页），该字符串所加的位置也是如此。
- 没有 `PICTURE SYMBOL` 的小写符号，例如 `"f"`，对 IBM 和 Micro Focus 按所写的放入；对 IBM，`"F"` 和 `"f"` 是不同的符号（第 129–130 页），只有大小写不同的两个符号会被拒绝，因为这里按大写读取图像（测试 `symbols_in_lower_case`）。
- 对 IBM，图像中与货币符号大小写不同的字母不是该符号：符号为 `"f"` 时，`PIC FF9.99` 被拒绝（"Unlike all other PICTURE clause symbols, currency symbols are case sensitive"，第 129 页）。Micro Focus 把它当作同一个符号（HRLHLHPDF205），这里的其他方言也是如此。选项 `CURRENCY('f')` 的符号同样如此。
- cobc 3.2 只放入符号，GnuCOBOL 照此执行。
- 没有第二个实参时，`NUMVAL-C` 对 Micro Focus 取货币字符串（HRLHLHPDF711），对 IBM 取 “the currency symbol specified for the program”（第 607 页）；GnuCOBOL 没有说明，因此被拒绝。

同样被拒绝的有：含非 ASCII 字符的货币字符串（这里数字以 ASCII 编辑），以及 Java 后端，其编辑中符号只代表它自己（cobaltite-interp 中的测试 `currency_signs`）。

`NUMVAL-F` 和 `TEST-NUMVAL-F` 实参的符号可以放在哪里，由规则 `run.numval-f-sign` 决定。IBM 和 Micro Focus 为 `"before"`：它们的页面只把符号画在数之前（SC27-8713-03 第 609 页；GUID-5166B535 和 GUID-65449310），因此 `1.5-` 和 `12CR` 在那里不是数，`TEST-NUMVAL-F` 给出符号的位置。GnuCOBOL 为 `"before-or-after"`，用 cobc 3.2 实测（`PROBE63`，`-std=default`、`ibm` 和 `mf`）：没有指数时，符号可以在数之后，也可以是 `CR` 或 `DB`，与 `NUMVAL` 相同。COBOL 85 标准没有 `NUMVAL-F`；`ISO1985` 与 IBM 一样为 `"before"`。

对 GnuCOBOL，整数指数的乘方保留全部数字，其他的有 96 位，`2 ** 3 ** 2` 为 2 ** 9。对 IBM 则为 8 ** 2，带小数的指数使整个表达式以浮点计算，结果为最接近精确值的数。否则，按 Programming Guide 所述，结果在截去某些位之前保留全部数字。指数中含有除法或 `**` 时，在 IBM 下会被拒绝。如果没有结果，例如 `0 ** 0` 或 `(-3) ** 0.5`，会产生长度溢出错误；没有 `ON SIZE ERROR` 时，按 IBM 的手册所述继续执行，但不输出其消息，与 cobc 3.2 相同。条件中出现这种情况时，对 GnuCOBOL 会使程序终止。如果两者都是字面量，cobc 3.2 将 `3 ** -1` 计算为 9，这一点不予遵循。

移动到数字的编辑型数字，是被编辑之前的那个数。它必须符合其 PICTURE 的格式，否则程序出错终止，而 cobc 3.2 会取其中找到的数字。cobc 3.2 还会丢掉 `DB` 的符号，这一点不予遵循。

对带符号数字使用 `INSPECT` 时只看其数字，符号保持不变。数字只能被其他数字替换。在 `INSPECT` 的短语中，带符号数字对 GnuCOBOL 会被拒绝，因为 GnuCOBOL 按其存储的字节查找。

带字面量的 `STOP` 显示该字面量，并等待标准输入的一行。到达标准输入末尾时，程序立即继续，与 cobc 3.2 相同；当[输入描述](input.md)中没有 `accept = "standard-input"` 时也是如此。

`EXTERNAL` 文件对所有拥有它的程序都是同一个。每个程序设置自己的 `FILE STATUS`，并执行自己的说明性过程。在 cobc 3.2 中，`CANCEL` 会关闭这类文件，`INITIAL` 程序结束时也会；按 IBM 的手册，它只关闭其他文件。IBM 的手册还要求各描述一致，且 `RELATIVE KEY` 为 `EXTERNAL`。cobc 不检查这一点，而采用第一个程序的描述，包括其 `DEPENDING ON` 的数据项，但不包括其 `RELATIVE KEY`；这种情况会被拒绝。如果某程序用 `ADVANCING` 写这样的文件，那么所有程序都按行写。对 IBM，此时没有 `ADVANCING` 的程序不能写该文件，因为不知道会发生什么。

对于索引文件和相对文件，cobc 3.2 的某些行为被视为错误，不予遵循：相对文件的顺序 `DELETE` 或 `REWRITE` 依据 `RELATIVE KEY`，而不是依据读到的记录；`REWRITE` 会生成不存在的相对记录；文件有备用键时，顺序 `REWRITE` 以 22 失败；`GIVING` 将所有记录写到 `ACCESS DYNAMIC` 的相对文件中的同一个编号。也不遵循以下两点：索引文件的顺序 `REWRITE` 可以改变主键（这里 `FILE STATUS` 为 21）；在 `ACCESS DYNAMIC` 的相对文件中，对另一条记录的 `WRITE`、`REWRITE` 和 `DELETE` 会改变 `READ NEXT` 读到的内容。

`READ PREVIOUS` 可用于 GnuCOBOL 的索引文件，适用于每个键以及重复键，在 `START` 之后、在文件两端，以及与 `READ NEXT` 交替使用时，其行为都与 cobc 3.2 相同。对相对文件它会被拒绝，因为 cobc 3.2 在那里会读到错误的记录。

锁的作用只有另一个打开了同一文件的程序才能看到。`cobaltite run` 不排斥其他程序，也不注意它们的锁：`LOCK MODE`、`SHARING`、`RETRY`、与锁有关的短语以及 `UNLOCK` 对 GnuCOBOL 会被接受，但不起作用。在单个程序内，cobc 3.2 也不显示任何效果。`ALLOWING`、`MASS-UPDATE` 和 `FOR LOCK` 会被拒绝，其他方言的锁也会被拒绝。Micro Focus 有 `UNLOCK`，在 `MS` 下还有 `LOCKING`，它们同样不起作用（参见 Micro Focus 的指令）。

`EXCEPTION-STATUS` 和 `EXCEPTION-FILE` 给出最近一次异常，与 cobc 3.2 在不带 `-debug` 时相同。在不知道最近一次异常是哪个的情况下，例如在没有 `ON SIZE ERROR` 而结果被截断之后，或在 `SORT` 之后，查询它会使程序出错终止。`MODULE-DATE`、`MODULE-TIME` 和 `MODULE-FORMATTED-DATE` 为程序启动的时间，与 `WHEN-COMPILED` 相同。以下函数会被拒绝，因为它们依赖于程序以外的东西：`EXCEPTION-STATEMENT` 和 `EXCEPTION-LOCATION` 依赖于 cobc 的选项，`MODULE-PATH` 和 `MODULE-SOURCE` 依赖于计算机，`LOCALE-…` 依赖于其区域设置。

在报表方面两者差别很大。Enterprise COBOL 本身没有报表，只有一个可选的预编译器，而我们手头没有。因此对 IBM，报表按 COBOL 85 的规则处理，页与页之间为换页符。对 GnuCOBOL，打印出的文件与 cobc 3.2 的相同：页以空行结束，在大多数情况下比 `PAGE LIMIT` 所说的少一行，并且只在 `GENERATE` 开始时检查页是否已满。凡 cobc 打印出不合理内容之处，程序都会被拒绝：没有 `PAGE LIMIT` 的报表、带行号的 `NEXT GROUP`、带 `LINE PLUS` 的 `PAGE FOOTING`、在 `NEXT PAGE` 上的 `CONTROL HEADING`、有多行或在 `NEXT PAGE` 上的 `REPORT FOOTING`、用于控制组以外的其他组的 `USE BEFORE REPORTING`、对 `PAGE-COUNTER` 的修改，以及 `PROCEDURE DIVISION` 中带 `SUM` 的数据项。

cobc 3.2 的某些行为被视为错误，不予遵循。它不遵循 `UPON` 和 `RESET`，组中有多个总计时，其他总计会加错。多个控制有标题时，它会重复标题，并且从不打印 `CONTROL HEADING FINAL`。在超出页面的 `NEXT GROUP` 或超出 `PAGE FOOTING` 的 `LINE PLUS` 之后，下一页的行位置不对。它在前面没有 `TERMINATE` 的 `INITIATE` 之后继续执行，在没有 `INITIATE` 的 `GENERATE` 或 `TERMINATE` 之后也继续执行，而这里程序会出错终止。

对于带 `LINAGE` 的文件，两者在不带 `ADVANCING` 的 `WRITE` 的作用上不同。对 IBM，它相当于 `AFTER ADVANCING 1`。在 cobc 3.2 中，每条记录单独成为一行，不含末尾的空格。如果行数无效，对 GnuCOBOL `FILE STATUS` 为 57，对 IBM 程序出错终止。

只有一个数字的 `RECORD CONTAINS` 对 IBM 而言规定了所有记录的长度，即使程序描述的记录更短：其余部分为记录区中原有的内容。对 GnuCOBOL，每条记录保持自己的长度，该数字只是最大长度。如果该数字与记录不一致，对 IBM 程序会被拒绝，对 GnuCOBOL 则以记录的长度为准，与 cobc 3.2 相同。cobc 3.2 在打开以不同长度记录描述的空文件时还会给出 `FILE STATUS` 39；这一点不予遵循。

`READ` 得到一条比记录区短的记录后，对 IBM 而言记录区的其余部分是未定义的；对 GnuCOBOL，记录区的其余部分保持原样（`kept`）。

- IBM 的依据：参见 6.4 版 Language Reference 中的 "READ statement notes" 和 "Processing files with variable-length records or multiple record descriptions"，以及 6.4 版 Programming Guide 中的 "VLR"。顺序文件、相对文件和索引文件都是如此。
- 例外是行顺序文件，其余部分为空格（6.4 版 Programming Guide 中的 "Reading records from line-sequential files"），这里对所有编译器都是如此。
- 没有任何 IBM 手册说明这些字节的内容：从 1983 年的 OS/VS COBOL 到 Enterprise COBOL 6.4，凡提到它们的都称其为未定义。检索记录见 [evidence.md](evidence.md#ibm-rest-of-area)，错误消息也指明了这次检索。
- 使用这些字节的程序继续拒绝：用户于 2026-12-22 作出这一决定（ANSI X3.23-1985 READ 通用规则 13；ISO/IEC FCD 1989:2001 B.2 第 39 项；CD 2009 A.2 第 42 项）。相关的 14 个 NIST 程序中没有一个让这些字节决定 PASS 或 FAIL；其中 12 个继续被拒绝，RL207A 和 RL209A 按下面的 `MOVE` 规则运行（表格见 [evidence.md](evidence.md#ibm-rest-of-area)）。

这是规则 `rest-of-area = "undefined"`（`crates/cobaltite-ir/src/undefined.rs` 中有这些规则）：

- 当某条语句在这些字节被赋值之前就使用它们时，解释器、Java 和编译后的程序都以同样的错误终止程序：`MOVE`、`DISPLAY`、比较、计算、下标和引用修饰，以及 `WRITE` 和 `REWRITE` 写出的那部分记录。
- 字符到字符的 `MOVE` 不使用它移动的字节：它把这些字节原样放进每个接收项，未定义的字节在那里仍是未定义的。只有之后使用它们才算错误。
  - 证据：6.4 版 Language Reference 的 "Alignment rules"（第 174 页：从左对齐，右侧截断或用空格填充）、"Elementary moves"（第 403 页）、"JUSTIFIED clause"（第 198 页：从右对齐）和 "Group moves"（第 405 页：组移动按字母数字到字母数字的移动处理，接收项是数值项或编辑项时也一样）。
  - 因此像 NIST IX217A 和 SQ224A 那样把整条记录 `MOVE` 到另一个数据项不算错误；被截断的部分根本不会到达接收项。
  - 把基本项移到数值项或编辑项时要进行转换，这会使用它的全部字节。
  - `WRITE ... FROM`、`REWRITE ... FROM` 和 `INITIALIZE` 也这样移动（6.4 版 Language Reference 的 "FROM phrase"，第 304、432、473 页；"INITIALIZE statement"，第 352 页），Java 也一样：记录先得到标记，再检查写出的部分。
  - `RELEASE ... FROM` 是一个 `MOVE` 加上 `RELEASE`（"RELEASE statement"，第 430 页）。含有 `SORT` 的程序不携带标记，因此这个 `MOVE` 使用它的发送项。`RELEASE` 不改变存储中的其他内容，因此之后标记仍然保留。
  - Java 只在这些语句中这样处理；其他语句的发送项按被使用来检查。
- 只有在能看到所有改变内存的操作时才能判断这一点。`ACCEPT` 把值放进它的整个数据项，因此只遗忘该数据项的标记。
  - `STRING` 只改变它填入的那部分数据项（"STRING statement"，第 461 页），`INSPECT` 只改变部分字符，`UNSTRING` 改变什么也不被跟踪。因此这些语句使用的一切（包括接收项）都会被检查，之后所有标记都被遗忘，与 `INVOKE`、`EXEC CICS` 等相同。
  - 含有这类语句的程序中 `MOVE` 不携带标记：在那里 `MOVE` 未定义的字节就是错误，使用未定义字节仍被拒绝。
  - 标记也不会被带进其他程序使用的存储：`LINKAGE`、`EXTERNAL` 和 `GLOBAL` 数据项。把未定义字节 `MOVE` 到这些数据项就是错误。
  - 能回到调用者的程序（有 `USING`，或能到达 `GOBACK`、`EXIT PROGRAM` 或过程部的末尾）也不携带标记，除非它是运行单元的第一个程序。它自己的 `WORKING-STORAGE` 的内容会保留到下一次调用，带到那里的标记必须跨调用保留；这一点没有实现，因此在那里 `MOVE` 未定义字节就是错误。
    - Java 中运行单元的第一个程序是其类拥有 `main` 的程序，即没有其他程序调用的那个；它不一定是第一个源文件（`ksub.cbl kmain.cbl` 从 `KMAIN` 开始）。被其他程序调用的程序永远不是第一个。
- 不被跟踪、又不说明改变了什么的语句，只遗忘其所在程序自身存储中的标记，这些标记也只由该程序产生。因此被调用程序中的 `STRING` 不会让调用者记录中的未定义字节变成已定义。
- `CALL` 使用它的参数，传递未定义字节就是错误，在 `CALL` 处报告。
  - 证据：`BY REFERENCE` 时该数据项 "occupies the same storage area as the data item in the called program"，`BY CONTENT` 时被调用程序得到它的值（"CALL statement"，第 320、321 页）。被调用程序不检查其 `LINKAGE` 数据项中的内容，因此无法携带标记。
  - 被调用程序能接触到更多内容，此时整条记录都算被使用：`BY REFERENCE` 时是参数所在记录的其余部分，也包括通过其地址访问，因为 `ADDRESS OF` 从来不能取记录区的地址（"ADDRESS OF"，第 19 页）；以及 `GLOBAL` 文件的记录，被包含的程序把它们当作自己的来用。因此以 `BY REFERENCE` 传递这类记录的一部分，或在 `GLOBAL` 记录中有未定义字节时调用，也是错误。
  - 如果运行单元中有程序取得或设置 `LINKAGE` 数据项的地址，同时有 `CALL` 以 `BY REFERENCE` 传递这类记录中的数据项，则在开始前拒绝运行：被调用程序可能保存该地址，并在之后的调用中读取记录，而这无法跟踪。
  - 只跟踪程序自己文件的记录区。包含程序对外层程序的 `GLOBAL` 文件、或对 `EXTERNAL` 文件执行 `READ`，若得到较短的记录，则以“不支持”结束运行；与记录区等长的记录照常读取。
  - `INVOKE` 以及带 `COMMAREA` 的 `EXEC CICS LINK`、`XCTL` 也是调用。`INVOKE` 以 `BY VALUE` 传递参数（p. 363），因此参数被使用，且不遗忘其任何标记；`COMMAREA` 按 `BY REFERENCE` 传递（LINK，CICS TS 5.3 Application Programming Reference 第 391 页），因此它被使用，`LINK` 之后遗忘其标记，并计入上文对保存地址的拒绝。
  - 其他 `EXEC CICS` 命令、`EXEC DLI` 和 `EXEC SQL` 也会交出数据，因此像参数一样检查它们发送的内容。它们都不预先遗忘标记：CICS、DL/I 或 SQL 放入存储的内容只在放入之处失去标记。
    - `EXEC CICS`：命令之前检查数据项中的每个名称或数值；命令从数据区发送的字节在取用之处检查，恰好是发送的那些：除 `INTO` 外的每个数据区（`WRITEQ TS` 的 `FROM`，“the data to be written to temporary storage”，CICS TS 5.3 Application Programming Reference 第 864 页；还有 `WRITEQ TD`、`START`、`SEND`、`WEB SEND`、`PUT CONTAINER`、`WRITE`、`REWRITE`、`RETURN COMMAREA`、`RIDFLD`、`DOCUMENT` 的数据、`SYMBOLLIST` 和 `VALUE`、`URL`、`HTTPHEADER`）。带 `LENGTH`、`FLENGTH` 或 `FROMLENGTH` 时，发送的字节可以少于数据项，也可以越过它直到记录末尾；下标和引用修改会移动它们。`INTO` 只得到数据那么长的字节，`QIDERR`、`ITEMERR` 或 `NOTFND` 之后什么也得不到；其余部分保留标记。`SET` 和命令设置的 `LENGTH` 所得到的字节失去标记。没有 `cics.mapsets` 时，`SEND MAP FROM` 只发送符号映像中有名字且不是 LOW-VALUES 的字段（dfhp4_sendmap），所以只检查这些字段的字节，不检查 `FILLER`。
    - `EXEC DLI`：命令之前检查每个名称或数值；发送的字节在取用之处恰好检查：`ISRT`、`REPL`、`DLET` 和 `LOAD` 的 I/O 区中的段（没有 `SEGLENGTH` 时可以越过数据项）、`KEYS` 以及 `LOG`、`CHKP`、`SYMCHKP` 的区域。`INTO` 和 `KEYFEEDBACK` 是接收的；`GE` 之后不放入任何内容。
    - `EXEC SQL`，在语句读取之处：输入宿主变量及其指示变量，“to pass data to the database”（Pro*COBOL Programmer's Guide 10.2，2-5），还有 `OPEN` 所打开游标的宿主变量、`PREPARE` 和 `EXECUTE IMMEDIATE` 的文本、`FOR`、`ABSOLUTE`、LOB 缓冲区、描述符和 SQLDA；宿主表按发送的行逐行检查，行数以 `FOR` 为准。`VARCHAR` 输入值只检查其长度覆盖的字符；存放动态语句文本的宿主变量整体检查，`VARCHAR` 也一样。输出宿主变量不检查，什么也没得到的宿主变量（`NULL`、`NOT FOUND`、`COMMIT`）保留标记。
  - `CALL` 之后只遗忘其 `BY REFERENCE` 参数和 `RETURNING` 数据项的标记：只传递了一部分的记录，其余部分仍是未定义的。
  - `GLOBAL`、`EXTERNAL` 记录、`GLOBAL` 文件的记录或有语句取了其地址的记录，其标记也保留，尽管其他程序可能改变它：之后使用其中的未定义字节会被拒绝，而不是放过。
  - 含有 `CALL` 的程序仍然不用 `MOVE` 携带标记。
  - 被调用程序放在其参数末尾之后、记录其余部分中的内容仍带有标记：之后使用这些字节会被拒绝。
- Micro Focus 的 `ACCEPT ... FROM ENVIRONMENT` 留下的未定义字节也不被携带：HRLHLHPDF801 只说该数据项未定义，因此 `MOVE` 它就是错误。
- 只检查程序自身位于记录区中的数据项以及 `MOVE` 把这些字节带到的数据项，不检查指向那里的数据项，并且只检查那些按其描述记录可能比记录区短的文件。
- 这些字节本身是空格，也就是程序在未被告知的地方所看到的内容。`READ ... INTO` 只移动读到的记录，因此接收它的数据项的其余部分为空格，就像 `MOVE` 进行填充一样。
- Java 在语句开始时检查语句涉及的位置，因此 `FROM` 或 `BY` 使用这类数据项的 `PERFORM VARYING` 不会被翻译。

按 GnuCOBOL 的规则，控制字符不会写入 `LINE SEQUENTIAL` 文件，此时 `FILE STATUS` 为 71，读取含有控制字符的行得到 09。制表符和其他少数几个字符在读取时不算错误。对 IBM，它们与其他字符一样写入和读取。

`RECORD DELIMITER`、`PADDING CHARACTER` 和 `VALUE OF` 不起作用，因为没有块，也没有磁带。只有对 GnuCOBOL，`RECORD DELIMITER IS LINE-SEQUENTIAL` 会使文件成为 `LINE SEQUENTIAL` 文件。

对于浮动符号的 PICTURE 放不下的过长数字，情况也一样。cobc 3.2 将 -10156.00 移动到 `PIC +(4)9.99` 时得到 `-0156.00`：丢掉的那一位数字仍然终止了零的消除。`cobaltite run` 则得到 ` -156.00`。

### 字符不是数字的数

`USAGE DISPLAY` 的数值数据项含有不是数字的字符、而语句把它当作数来读时（算术、比较、`MOVE` 到其他用法的数、下标、`SORT` 的键），由规则 `run.invalid-zoned` 决定结果。它涵盖各位数字、含有符号的那个字符，以及单独的符号：

- GnuCOBOL 为 `"low-four-bits"`，用 cobc 3.2 对 `-std` 的所有值实测（`PROBE62`）：每位数字是其字符的最后四位，10 到 15 也算，不会出错。`'AB1'` 是 121，`' 1 '` 是 10，`'1:2'` 是 202，`PIC 999` 中的 `'-12'` 是 1312。含有符号的字符，其区位是负数的区位 X'7_' 时为负：`PIC S999` 中的 `'12}'` 是 -133。单独的符号只有是 `-` 时才为负，所以 `'*012'` 是 12。
- IBM 和 COBOL 85 标准为 `"error"`，依据为 `open`：这样的数据结果未定义。参见标准的 VI-70 和 XVII-96，以及 Enterprise COBOL 6.4 Programming Guide 第 53 页的 "Checking for incompatible data"，在默认的 `NOINVDATA` 下结果甚至取决于 `OPTIMIZE`（第 377 页）。程序出错终止，错误中给出数据项及其字节。数字必须是 `0` 到 `9`，含有符号的字符必须是该数据项的符号之一，单独的符号必须是 `+` 或 `-`。`INVDATA` 和 `NUMCHECK` 不予遵循。
- Micro Focus 为 `"error-163"`，依据其手册：中间代码默认以运行时错误 163 终止，因为默认打开的运行时开关 `F` 会检查它（Visual COBOL 8.0 和 11.0 的 HRRTRHRTSW0E；COBRT163 "Illegal character in numeric field"）。不带 `CHECKNUM`（默认）的本机代码把数据当作有效，结果未定义（"Incompatible Data"，HRLHLHDPF60RU033；旧知识库文章 3791 和 2343），所以 `cobaltite run` 按中间代码的方式执行。哪些字符无效与 IBM 相同，错误中给出数据项及其字节，后接 `(error 163, COBRT163: the characters of a numeric item do not agree with its picture)`。空格也不算零，因为 `SPZERO` 不是默认值（HRCDRHCDIR64）。`CHECKNUM` 和开关 `-F` 不予遵循。源程序中的 `SPZERO` 予以遵循，见下文“SPZERO”。

在线资料同样让 IBM 保持 open，并为 Micro Focus 找到了上述页面（2026-12-17 检索；页面在 `reference/` 中，见其 README）：

- IBM：ibm.com/docs 上 Enterprise COBOL 6.4 的 `ZONEDATA` 页面：默认的 `PFD` 下所有数据都被当作有效，只有 `MIG` 和 `INVDATA(FORCENUMCMP)` 在比较中忽略区位。IBM Support 上的 technote 531373（数据无效时结果不受保证，不同 `OPT` 级别之间也可能不同）和 APAR PH37328（`NOINVDATA`：程序不处理无效数据）。z/Architecture Principles of Operation SA22-7832-13 中的 `PACK` 忽略区位，但编译器不一定用它。
- Micro Focus：运行时开关 `F`（amc.rocketsoftware.co.jp 上 Visual COBOL 8.0 和 11.0 的 HRRTRHRTSW0E）只检查中间代码和用 `CHECKNUM` 生成的代码，否则结果无效。旧知识库文章 3791 和 2343（现在在 community.rocketsoftware.com 上）：没有 `CHECKNUM` 的本机代码把数据当作有效，结果未定义。只有中间代码默认给出错误 163（COBRT163，见 microfocus.com 上 Reuze Developer 6.0 的帮助）。
- 未找到：microfocus.com/documentation 上 Visual COBOL 的页面返回 403 或 444；Wayback Machine 没有 HRRTRHRTSW0E 和 HHPFCHPERF0E 的副本，amc.rocketsoftware.co.jp 上也没有 HHPFCHPERF0E（404）。
- 所用的检索词：查找记录见 [evidence.md](evidence.md#invalid-zoned-search-terms)。

类条件 `NUMERIC` 不受此规则影响。Java 以同样的方式读这样的数（`Cobol.fromZoned`），对 Micro Focus 也给出错误 163；编译后的程序也一样，包括代码自己读这个数的地方。从这样的数据项 `MOVE` 到另一个 `USAGE DISPLAY` 的数值项有自己的规则，见下一节。

### 字符不是数字的 DISPLAY 数的 MOVE

对 GnuCOBOL，从 `USAGE DISPLAY` 的数值项 `MOVE` 到另一个这样的数据项时，按小数点对齐移动字符，字符不是数字时也一样（`run.zoned-moves = "by-characters"`）。Micro Focus、IBM 和标准是 `"by-value"`：移动的是数值，所以这样的字符按 `run.invalid-zoned` 使程序结束。

用 cobc 3.2 于 2026-12-23 实测，`-std` 的每个值结果相同（`acu` 和 `acu-strict` 加 `-fno-console-is-crt`）：

| 源 | 目标 | 结果 |
| --- | --- | --- |
| `'12A'`，`PIC 999` | `PIC 9999`、`PIC 99`、`PIC 99V99` | `012A`、`2A`、`2A00` |
| `' 1 '`，`PIC 999` | `PIC 9999`；`PIC 999` | `0010`；` 1 `，字节原样 |
| `'-12'`，`PIC 999` | `PIC S9999 SIGN LEADING SEPARATE` | `+0-12` |
| `'12y'`，`PIC S999`（-129） | `PIC S9999`、`SIGN LEADING`、`TRAILING SEPARATE` | `012y`、`p129`、`0129-` |
| `'12:'`，`PIC S999` | `PIC 9999` | `0120`，源变为 `120` |
| `'-1A2'`，`PIC S999 SIGN LEADING SEPARATE` | `PIC S9999` | `01Ar` |
| `'-12A'`、`'-12 '`、`'-000'`，同上 | `PIC S999` | `12A`、`12p`、`00p` |
| `'1?2'`，`PIC 999`；`'12:'`，`PIC S999` | `PIC 9(4) BINARY` | 252；130 |
| `'12:'`、`'12 '`、`'1A2'`、`'12y'`，`PIC S999` | `PIC XBXXX` | `1 20 `（源变为 `120`）、`1 2  `、`1 A2 `、`1 29 ` |
| `'12:'`、`'1A}'`，`PIC S999` | `PIC X(5)`；`X5(2:3)` | `120  `、`1A0  `，源同样改变；` 120 ` |
| `'*1:'`，`PIC S999 SIGN LEADING SEPARATE` | `PIC XBXXX` | `1 :  `，源变为 `+1:` |
| `'12:'`，`PIC S999` | 组项 | `12:  `，字节原样，源不变 |
| `'45:'`，`ZS(I)`，`PIC S999` | `PIC 9999` | `0450`，`ZS(I)` 变为 `450` |

由此得出的规则：

- 描述相同（位数、小数位、符号及其位置）时，字节原样移动。
- 否则目标的每一位取源中距小数点同一位置的字符，源没有该位时为 `0`。空格或 X'00' 变为 `0`。
- 源中带符号的那个字符：数字即该数字，`p` 到 `y` 为该数字且为负，其他为 `0`。单独的符号只有 `-` 为负。
- 目标中单独的符号为 `+` 或 `-`。数字中的负号把该字符的位 X'40' 置上，不论它是什么字符（`A` 仍为 `A`，`?` 变为 X'7F'）；正号不改变它。
- 源中无效的符号在源中被改为有效：数字中为 `0`（空格除外），单独的符号为 `+`。同一 `MOVE` 中其后的目标得到改过的源。
- 字母数字和字母数字编辑目标得到按上述规则读出的数字，符号位置的空格保留，源按 zoned 目标的方式改为有效。组项目标得到原样的字节。
- 二进制和浮点目标得到 `run.invalid-zoned` 读出的数值。

以下情况拒绝并说明原因，因为 cobc 3.2 移动字符所按的规则尚未实现：

- 到数值编辑项：空格保留，浮动符号放在空格之后（`' 1 '` 到 `$$$9` 得 `  1$`）。
- 到压缩十进制项：最后一位取决于 `-std`（`'12:'` 在 `default` 下得 0120，在 `ibm` 下得 012:）。
- 到 national 和 DBCS 项：cobc 3.2 说它的 `USAGE NATIONAL` 尚未完成，并移动单字节的字符。
- 到与源共享字节的数据项（经 `REDEFINES`），描述相同的除外：cobc 得到零或源的字节，字符是数字时也一样（`PIC S999` 中的 `123` 到覆盖它的 `PIC 9999` 得 `0000`，`-123` 到 `PIC 999` 得 `00p`）。
- 带下标、引用修饰或 `OCCURS DEPENDING ON` 的源符号无效，且移动到多个数据项：前面的目标可能改变源的位置，此时 cobc 不在原位置把符号改为有效（`MOVE ZS(I) TO I A4`）。
- 来自或去往 picture 中带 `P` 的数据项，未实测。

`cobaltite run` 和编译后的程序都这样做（cobaltite-interp 的测试 `zoned_moves`、`zoned_moves_to_characters` 和 `zoned_moves_refused`，`tests/compile/zoned-moves-gc.cbl`）。Java 做得少一些（cobaltite-java 的 `zoned_moves`）：

- 字符是数字时移动数值，到字符项也一样。
- 不是数字的字符移动到 zoned 数据项或字符项，以 Java 自己的文本拒绝：`run` 和 cobc 一样移动它们（`PIC S999` 中的 `'1A2'` 到 `PIC XBXXX` 得 `1 A2 `）。
- 负零移动到带符号的 zoned 数据项，以 Java 自己的文本拒绝：cobc 和 `run` 保留负号（`-000` 得 `00p`）。
- 上述拒绝的情况以相同的文本拒绝。

### 指针

规则 `run.pointers` 指定程序使用谁的指针：`ibm`，依据 Enterprise COBOL 6.4 的 Language Reference；`gnucobol`，按 cobc 3.2 的做法；或 `micro-focus`，依据 Visual COBOL 8.0 的 Language Reference。其字节顺序与 `COMP-5` 相同（见上文）。

| | IBM | GnuCOBOL | Micro Focus |
| --- | --- | --- | --- |
| `USAGE POINTER`、`POINTER-32` | 4 字节 | 8 字节 | 4 字节 |
| `PROCEDURE-POINTER`、`FUNCTION-POINTER`、`PROGRAM-POINTER` | 8、4、✘ | 各 8 字节 | 4、✘ 手册中没有、4 |
| 作为发送项的 `ADDRESS OF` | `WORKING-STORAGE`、`LOCAL-STORAGE` 和 `LINKAGE` 中的数据项 | 还有 `BASED` 数据项的 | 还有 `FILE SECTION` 中的 |
| `SET ADDRESS OF` | `LINKAGE` 中 01 层或 77 层的记录 | 以及 `BASED` 数据项；但不能是被其他数据项重定义的记录，也不能是外层程序的 `GLOBAL` 数据项，cobc 无法编译这些 | 与 IBM 相同 |
| `SET ... UP BY`、`DOWN BY` | ✘ 手册中没有 | ✔ | ✔ 在记录之内；超出记录是错误 |
| 比较 | `=` 和 `NOT =`，不能是 `NULL = NULL` | 还有 `<`、`>` 等 | 与 IBM 相同 |
| `MOVE`、`MOVE CORRESPONDING`、`INITIALIZE` | 不允许；略过 | 移动；设为 `NULL` | 不允许；不带 `REPLACING` 时设为 `NULL` |
| `DISPLAY` | 10 位数字；过程指针和函数指针不能显示 | `0x` 加 16 位十六进制数字 | 不允许 |
| `BY REFERENCE`、`BY CONTENT`、`BY VALUE` | ✔ 也可以是 `ADDRESS OF` | ✔ 但不能是 `BY VALUE ADDRESS OF`，cobc 3.2 对它处理有误 | 与 IBM 相同 |
| `ALLOCATE`、`FREE` | ✔ `CHARACTERS` 或 `LINKAGE` 中 01 层或 77 层的记录、`INITIALIZED`、`LOC 24` 和 `31`、`RETURNING` | ✔ `BASED` 数据项的，长度不能带小数 | 与 IBM 相同 |
| `SET ... TO ENTRY`、通过指针 `CALL` | ✔ 不能是嵌套程序的 `ENTRY` | ✔ 未知名称得到 `NULL` | 与 IBM 相同 |
| Java | ◐ 见[翻译为 Java](#翻译为-java) | ◐ 同左 | ◐ 同左 |

Micro Focus 的 `USAGE EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER` 和 `SEMAPHORE-POINTER` 会被拒绝；`THREAD-POINTER` 与地址一样长（注 ⁶）。没有手册给出其余的大小：Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的 `USAGE` 子句没有，Net Express 3.1、4.0 和 Server Express 2.0 的也没有。关于 `CBL_EVENT_OPEN` 等例程的页面不在我们手头。它们的 `OPEN`、`CLOSE`、`SET` 和 `WAIT` 还需要运行时系统的线程，使用 `THREAD-POINTER` 的 `START` 和 `WAIT` 也一样。

地址是解释器的地址，而不是计算机的地址：是数据项字节中的一个数，因此组项或文件的 `MOVE` 会将其保留下来。

- 地址从不重复分配，因此指向已不存在的存储的指针，例如已结束的程序的 `LOCAL-STORAGE`、已被取消的程序的存储，或 `FREE` 已归还的存储，在使用时都是错误；同样，没有地址的 `LINKAGE` 数据项、`CALL` `NULL`，以及 `FREE` 一个不是 `ALLOCATE` 给出的地址，也都是错误。IBM 的手册说此时发生的事情是未定义的；cobc 3.2 会读取其他存储、崩溃或什么都不做。对 GnuCOBOL，这是我们所知的唯一差异，除此之外只是地址的数值不同。
- 不带 `INITIALIZED` 的 `ALLOCATE` 给出零。
- 调用者没有给出的形参，对 IBM 而言没有地址，与其手册所述相同；对 GnuCOBOL，其 `ADDRESS OF` 为 `NULL`，与 cobc 3.2 的做法相同。

对 Micro Focus，`INITIALIZE` 与指针：

- 在指令 `INITPTR`（默认打开）下，`INITIALIZE` 将指针设为 `NULL`。在 `NOINITPTR` 下，它保持指针不变。
- `INITIALIZE ... REPLACING DATA-POINTER BY` 或 `PROGRAM-POINTER BY` 某数据项，会把该种类的每个指针都设为该数据项，与 `SET` 相同。
- 在指令 `FASTINIT`（默认打开）下，在组项的每个表中，先由第一个元素把其 `FILLER` 数据项和指针给予其他元素，再设置各数据项；在带 `OCCURS DEPENDING ON` 的表之后不这样做，在可变长度的数据项中也不这样做。`NOFASTINIT` 保持它们不变。
- 这里的手册关于 `FASTINIT` 只有 HRLHLHPDF90B 中的那一句：它自己的页面（GUID-4ADDAE29）出现在 Visual COBOL 和 Enterprise Developer 5.0 至 11.0 的目录中，但不在已有的页面里，所以上述情况仍被拒绝。
- `REPLACING OBJECT-REFERENCE` 会被拒绝，因为对象引用只对 IBM 执行；`REPLACING FUNCTION-POINTER` 对所有方言都会被拒绝，指针的类别对 IBM 和 GnuCOBOL 也会被拒绝。

没有任何页面说明 `FUNCTION-POINTER` 的大小，所以这样的数据项会被拒绝：

- Visual COBOL 和 Enterprise Developer 3.0 至 11.0 中它只出现在保留字表（MF12）、`JSON GENERATE`、`JSON PARSE` 和 `XML GENERATE` 不处理的类型中，以及一个用它重定义 `PIC S9(9) COMP-5` 的 `JSON GENERATE` 例子中（GUID-7D25F3CC）。
- Net Express 3.0 至 4.0、Server Express 2.0 和 Object COBOL 4.1 只有 C 的函数指针。

使用 [CICS](cics.md) 时，`ADDRESS OF DFHCOMMAREA` 是 COMMAREA 的地址，`EXEC CICS ADDRESS COMMAREA` 给出的也是。`LINK` 执行的程序的存储在该程序结束后即不复存在，但 `GETMAIN` 得到的除外。

### Micro Focus 的屏幕

用于屏幕的 `ACCEPT` 和 `DISPLAY`、`SCREEN SECTION`、`CONSOLE IS CRT`、`CURSOR` 和 `CRT STATUS` 在 `--dialect MF` 下按 Visual COBOL 8.0 的手册执行。没有终端时，需要在输入描述中提供[按键](input.md#按键)。这些都没有与编译器做过比较。编译后的程序（`cobaltite compile`）也执行这些内容。

支持的有：通过 `AT` 和 `(line, column)` 指定的位置、作为多个字段的组项、用于清除的表意常量、颜色，以及 `WITH` 之后除下列以外的选项。在按编号调用的例程中，只有功能为 1 的 `X"AF"`，用于打开功能键。功能键起初是关闭的，因此 `ACCEPT` 会拒绝它们。

`BACK` 和 `FORE`（如某个程序中的 `DISPLAY (1, 1) SPACES WITH BACK 1 FORE 7`）可以解析，但严格模式对所有方言都会报告，`run` 也拒绝它们：没有任何手册提到它们。指令 `MS` 的 `ACCEPT` 和 `DISPLAY` 页面（HRLHLHDMSO01U908 至 U911，Visual COBOL 和 Enterprise Developer 3.0 至 11.0 中相同）只有 `BACKGROUND-COLOR` 和 `FOREGROUND-COLOR`；保留字表中只有 ACUCOBOL-GT 的 `GO-BACK`；Net Express 3.0 至 4.0、Server Express 2.0 和 Object COBOL 4.1 中两个词都没有，并把 `MS` 的语法留给一本这里没有的书（Net Express 3.0 的 lrasyn 中的“Language Reference – Additional Topics”）。`BCOLOR` 和 `FCOLOR` 也不是语法：它们是 `CONTROL` 子句数据项值中的词，在程序运行时读取（HRLHLHPDF509）。

手册没有说明以下内容，我们的做法如下：

| 问题 | 做法 |
| --- | --- |
| 没有给出 `PROMPT` 的字符时 | 一个空格 |
| 只清除某些内容的 `DISPLAY` 在何处结束 | 在其开始处 |
| 只有 `TO` 的屏幕项的 `DISPLAY` | 不显示 |
| 使用屏幕时针对控制台的 `DISPLAY` 和 `ACCEPT` | 在光标处继续，在同一屏幕上 |

以下内容会被拒绝，因为不知道它们的行为：

- 没有行或没有列的位置。
- `DISPLAY` 中带 `SIZE` 的 `SPACE`：它是否仍然清除屏幕的其余部分。
- `CONTROL` 的数据项中不属于其任何单词的文本（HRLHLHPDF509 只说必须是其中某些单词），以及颜色之前的 `NO`。
- `CURSOR` 的位置不在任何字段内时光标放在哪里：Language Reference（Visual COBOL 11.0 的 HRLHLHPDF205，Server Express 2.0 的 lrpdf2）说放在其后的下一个字段，否则为第一个字段；"Adis" 一书（Visual COBOL 11.0 的 BKCICIADISS018，Object COBOL 4.1 的 uiadis）说放在第一个字段的开头。
- `ACCEPT` 因从最后一个字段继续前进而结束（如 `AUTO`）之后的 `CRT STATUS`：Language Reference 给出字符 1（"PIC 9 DISPLAY"），"Adis" 一书给出数字 1（BKCICIADISS031、032）。
- 码值小于 32 的字符的 `DISPLAY`（用于清除的那些除外）："Adis" 一书显示该码值的字符，例如 7 显示为菱形，"or in some environments a space"（BKCICIADISS011）。

这些拒绝，以及下面窗口语法和 Adis 缓冲区的拒绝，都是“手册未确定的行为”登记表中的点，`USC003` 到 `USC046`（[unspecified-behaviour.md](unspecified-behaviour.md)）。消息保留原来的文字，并加上代码和查找过的地方。`[unspecified]` 或 `--unspecified` 的任何级别都不接受它们，因为都没有来源，也没有记录的选择（测试见 `crates/cobaltite-interp/tests/unspecified_screens.rs` 和 `crates/cobaltite-rules/tests/unspecified_screens.rs`）。

这两处分歧都出现在同一版本之内，而不是版本之间。Object COBOL 4.1 和 Server Express 4.0 SP2 各自的 Language Reference（lrpdf2）和 Adis 一书（uiadis）之间就有这两处分歧，Visual COBOL 8.0 和 11.0（HRLHLHPDF205 与 BKCICIADISS018、032）也是如此。Visual COBOL 和 Enterprise Developer 3.0 至 11.0、Net Express 3.0 至 4.0、Server Express 2.0 和 2.2 SP1 的 Language Reference 写法相同。microfocus.com 上 Visual COBOL 2.3 至 5.0 的英文页面与这些一致。2026-12-17 用 "Micro Focus "CRT STATUS" "auto-skip" last field key-code-1 value 1" 和 "Micro Focus "CURSOR IS" ACCEPT position "does not correspond" input field "next such field" Adis "first field"" 做了搜索，没有找到能确定任何一处的页面。

"Adis" 一书（Visual COBOL 11.0，BKCICIADISS001 至 067）还说明：`CURSOR` 的位置落在数字编辑字段中不能键入的字符上时，移到其后可以键入的下一个字符，否则移到第一个字段（BKCICIADISS018）。书中以固定格式键入数字的示例是运行库的测试。

"Adis" 一书在另外四点上与 `run` 的行为一致，均有测试固定（`crates/cobaltite-interp/tests/screens.rs`）：

- `SCREEN SECTION` 的项目有工作区。只有 `DISPLAY` 从数据填入它，只有 `ACCEPT` 把它转记回数据，工作区保留其内容，所以两次 `ACCEPT` 之间没有 `DISPLAY` 时，第二次从第一次留下的内容开始（BKCICIADISS017）。
- 组中每个基本项目各是一个字段，`FILLER` 只占位置：屏幕上那里原有的内容保持不变（BKCICIADISS013、015）。
- `AT` 的位置在屏幕之外时，屏幕上移一行；组中超出屏幕的行丢失（BKCICIADISS021）。
- 项目在屏幕上占的列数等于其字节数（EUC 等 DBCS 编码中存储大小与显示大小不同的字符除外），二进制项目按存储的字节显示，`9(4) COMP` 占两列。只有 ANSI 的 `DISPLAY` 先把数字转换为 `USAGE DISPLAY`（BKCICIADISS008、009）。

Backspace 和 Delete 按页面所述使用 Adis 的恢复缓冲区和溢出缓冲区，后进先出（Server Express 4.0 SP2 的 `uikeyc` 中 Standard Adis Key Functions 的 Backspace Character、Delete Character、Insert Single Character 和各清除功能；Visual COBOL 11.0 BKCICIADISS043 的功能 14）。每条规则都有测试固定（`crates/cobaltite-runtime/src/screen.rs`、`crates/cobaltite-interp/tests/screens.rs`）。

- 恢复缓冲区：覆盖输入、Delete（数字中除外）、Clear to End of Field 和 Clear Field 向其中压入字符。替换模式下的 Backspace 放回最后压入的字符；缓冲区为空时放入空格，数字中放入零。
- 覆盖输入会压入字符，是因为 ADISCTRL 选项 "Auto-restore during backspace in replacement editing mode" 的默认值恢复 "previously overtyped characters"（BKCICIADCFS023）。放入空格的选项 2 不可用：`run` 不读取 ADISCTRL 文件。
- 溢出缓冲区：Insert Single Character 挤出字段末尾的字符进入其中。两种模式下的 Delete 以及插入模式下的 Backspace 把字段其余部分左移，并用它填补末尾。
- 不带零抑制的数字按文本编辑，因为 "Data entry of simple numeric and numeric-edited fields with no zero suppression is similar to that for alphanumeric fields"（Server Express 4.0 SP2 的 `uiadis`）：Backspace 在小数点左侧也放回恢复缓冲区中最后的数字，只清除数字的清除功能会把这些数字压入缓冲区。
- 页面未说明之处采用的解读：缓冲区没有大小限制；插入模式下键入时挤出的字符也进入溢出缓冲区，与 Insert Single Character 键相同；一个字符覆盖多个字符时（两字节字符覆盖两个单字节字符），被覆盖的字符作为一项压入，Backspace 把它们一起放回；字节数多于目标位置的内容会占用其后的空格（在字段末尾时占用其前的空格），没有空格时放不下，按 "not valid for the field" 的字符处理，放入空格；Undo 不改变缓冲区；不保留重新输入缓冲区，因为没有键具有 Retype Character 功能。
- 不支持（页面没有说明移到另一字段或 `ACCEPT` 结束时是否清空缓冲区，只说 Clear Screen 会清空）：Backspace 或 Delete 取出光标进入该字段之前压入缓冲区的字符，或者在之前的 `ACCEPT` 留下字符后遇到空缓冲区。两种解读都得到空格时照常执行。
- 带零抑制的数字中不支持：小数点左侧的 Backspace，除非紧接在该处键入数字之后（页面只说那里的动作 "slightly different"）；在别处取回使数字变长一位的数字。所有数字中都不支持：取回清除功能取走的内容，如果取走的不只是数字，或者取自带零抑制的数字。
- 搜索记录：[evidence.md](evidence.md#mf-backspace-replace-mode)。

以下内容尚未实现：`ACCEPT` 中的 `SIZE`；`TIME-OUT`；`CONTROL` 的数据项中的 `PROTECT`、`GRID`、`LEFTLINE`、`OVERLINE`、`TAB` 和 `ECHO`；`SCREEN SECTION` 中的 `OCCURS` 和 `GLOBAL`；带 `USING` 或 `FROM` 的 `SECURE`；带符号的数字，除非是 `SEPARATE`；语句中屏幕项之后的选项；嵌套程序外层程序的屏幕。

ACUCOBOL-GT 的窗口语法（Micro Focus 在设置指令 `PREPROCESS"window1"` 时具有它；Visual COBOL 11.0 的书 "ACUCOBOL-GT window syntax"，BKUIUIWNSY，以及 Server Express 4.0 SP2 的 uiwnsy）会被解析：`DISPLAY WINDOW`、`DISPLAY LINE` 和 `DISPLAY BOX`，其短语顺序任意，`CLOSE WINDOW` 以及 `ACCEPT` 中的 `BEFORE TIME`（BKUIUIWNSY01IMG 到 03IMG，BKUIUIWNSYS003F001 到 F003）。该指令保留 BOX、BOXED、CENTERED、POP-UP、SCROLL、SHADOW、WINDOW 和 WRAP，在 `ENDP` 之前把 COLOR 交给预处理器时还保留 COLOR（BKUIUIWNSYS002、004）；给预处理器的指令中接受 COLOR 和 NOERRQ，拒绝 AUTOCLOSE。只有 Micro Focus 具有这一语法，所以其他方言的 `FLAG` 会报告 `DISPLAY WINDOW`、`LINE` 和 `BOX`：这些页面没有图标。

以下内容会执行（BKUIUIWNSYS003F001 到 F003，uiwnsy）：

- 带 `LINE`、`COLUMN`、`SIZE`、`LINES`、`ERASE`、`REVERSED` 和 `POP-UP AREA` 的 `DISPLAY WINDOW`。未给出、为零或在屏幕之外的位置取最上面一行或第一列；未给出或为零的大小一直到屏幕边缘。`REVERSED` 交换窗口的前景色和背景色，并隐含 `ERASE`。`POP-UP AREA` 的数据项得到 "system information"：这里是 10 位数字的窗口编号。没有 `BOXED` 时 `TITLE` 不起作用，`NO SCROLL` 和 `NO WRAP` 只是说明性的。
- `DISPLAY WINDOW` 的颜色是窗口的颜色：`ERASE` 用它们清除窗口，窗口中的 `ACCEPT` 和 `DISPLAY` 未给出颜色时取用它们，`HIGHLIGHT` 或 `LOWLIGHT` 的亮度也是如此。窗口未给出的部分取自当前窗口。Micro Focus 的页面有这些短语，但没有说明其作用，所以按 ACUCOBOL-GT 8.1.3 的 Reference Manual 执行（第 6-148、6-149 页；测试 `window_colours_are_the_defaults_in_the_window_acu_6_148_6_149`）。
  - `FOREGROUND-COLOR` 和 `BACKGROUND-COLOR` 为 0 到 7（BKUIUIWNSYS003F003）。
  - 没有给出颜色、也不在给出颜色的窗口之中的窗口，保留原有的颜色，与屏幕上相同。
- `REVERSED` 交换窗口中每条 `ACCEPT` 和 `DISPLAY` 的颜色，语句自己给出的颜色也交换，因为它 "affects every ACCEPT and DISPLAY statement in the new window"（BKUIUIWNSYS003F003，uiwnsy；第 6-148 页；测试 `reversed_window_exchanges_the_colours_of_every_statement_bkuiuiwnsys003f003`）。
- 把 COLOR 交给预处理器时的 `WITH COLOR`，按 BKUIUIWNSYS003F003 的表（测试 `window_with_color_bkuiuiwnsys003f003`）：
  - 前景黑 1 到白 8，背景黑 32 到棕 224，低亮度 2048，高亮度 4096；
  - 0 表示 "the default system attribute"：前景为白，背景为黑，因为 "The default run-time system attribute is white foreground on black background, unless defined otherwise in the terminfo database"（Server Express 4.0 SP2 的 uidatt；这里没有 terminfo 数据库）。Micro Focus 的这一页面优先于 ACUCOBOL-GT 的手册，后者让未给出的颜色取当前窗口的颜色（第 6-26 页，规则 3）；
  - 同时有 `FOREGROUND-COLOR` 或 `BACKGROUND-COLOR` 时，按页面所说忽略其颜色，采用其亮度。
- `CLOSE WINDOW`：重新显示窗口下面原有的内容，创建该窗口时的当前窗口再次成为当前窗口。数据项中不是某个打开的窗口放入的内容时报错，因为页面说这时 "undefined results"。
- 当前窗口中带位置的 `ACCEPT` 和 `DISPLAY` 从窗口的角开始计算，并限于窗口之内，因为窗口是 "a virtual terminal screen"：文本在窗口的下一行继续，窗口中放不下的部分被舍去。`DISPLAY SPACES UPON CRT` 把窗口设为空格，外观不变。针对控制台的不带位置的 `ACCEPT` 和 `DISPLAY` 不在窗口中。
- 以百分之一秒为单位的 `BEFORE TIME`：如果在时限内没有输入，`ACCEPT` 结束；输入第一个字符时停止计时。仅在有终端时。

以下内容会被拒绝，因为页面没有说明其结果：

- `DISPLAY LINE`、`DISPLAY BOX`、`BOXED` 和 `SHADOW`：用哪些字符画（"the line-drawing set of the terminal"，或 "equivalent ASCII characters"）。ACUCOBOL-GT 8.1.3 的手册也把它们交给终端和它自己的运行时设置 DOS_BOX_CHARS 与 SHADOW-STYLE；搜索记录见 [evidence.md](evidence.md#acu-window-characters)。
- 带 `REVERSED` 的窗口中：`REVERSE-VIDEO`，因为没有页面说明它是否把颜色换回来；语句或窗口的 `HIGHLIGHT`、`LOWLIGHT` 或 8 以上的颜色，因为没有页面说明交换颜色时亮度是否跟随前景（BKUIUIWNSYS003F003；ACUCOBOL-GT 8.1.3，第 6-148 页）。
- `WITH COLOR` 中（BKUIUIWNSYS003F003，uiwnsy）：反显 1024（它是否就是 `REVERSED`，后者还会清除窗口）、下划线 8192 和闪烁 16384（它们对窗口有什么作用），以及白色背景：页面给出 25，而其他背景以 32 递增，ACUCOBOL-GT 8.1.3 的手册给出 256（第 6-25 页）。不是表中数值之和的值是错误。
- 超出屏幕边缘的窗口：页面只说它 "extends off the screen"。
- 在窗口中：不带位置的 `ACCEPT` 或 `DISPLAY`（其数据项 "do not appear in the windows"）、`CURSOR`（是否从窗口的角开始计算），以及窗口最后一行以下的位置（是窗口上移还是屏幕上移）。
- 创建窗口之后，`DISPLAY SPACES UPON CRT` 以外的清除：`BLANK`、`ERASE`、`ALL X"01"`、`ALL X"02"` 以及在某个位置的 `SPACE`。
- 关闭不是最后一个打开的窗口的 `CLOSE WINDOW`：页面说明了之后哪个窗口是当前窗口，但没有说明之后创建的窗口还显示什么。
- 带 `ON EXCEPTION` 或 `CRT STATUS` 的 `BEFORE TIME`（超时结束是否算异常，给出什么状态）、输入描述中有按键时的 `BEFORE TIME`，以及时限内输入的不是字符的键。
- 窗口语法开始和结束时重新显示什么，这是 `AUTOCLOSE` 的用途。

只要 `PREPROCESS"window1"` 在指令中的任何位置成立过，严格模式就在读入源代码时检查窗口语法的限制（BKUIUIWNSYS004，uiwnsy；测试为 `crates/cobaltite-parser/tests/dialects.rs` 中的 `micro_focus_window1_*_bkuiuiwnsys004`）：

- `DISPLAY WINDOW`、`DISPLAY BOX`、`DISPLAY LINE`、`CLOSE WINDOW` 和 `EXIT PROGRAM` 各自单独占一行：它所在的任何一行上都没有别的语句、段落名或其他文本。它可以延续到多行，因为页面说到在 "any line which includes a windowing statement" 中续行的字面量；它后面的句点不算其他文本。
- 这些语句的行末不能有续行的字母数字字面量。
- 只限固定格式：自由格式和可变格式只报告一次，报告在其第一个单词上。
- 第 73 列 "must not be used"，按字面理解：从第 73 列起任何非空格字符都会报告，标识区中的序号也一样。
- 没有 `COPY REPLACING`，也没有 `REPLACE`，无论是否进行预处理。
- ANS85 "is implied"，不得取消：`NOANS85`，或像 `DIALECT"OSVS"` 那样设置它的指令，报告在使它与窗口语法同时成立的那条指令上；源代码外部的指令同时设置两者时，报告在第一个单词上。

### GnuCOBOL 的屏幕

在 `--dialect GC` 下，用于屏幕的 `ACCEPT` 和 `DISPLAY` 以及 `SCREEN SECTION` 按 cobc 3.2 在 curses 和默认配置下的做法执行。这些都不是来自手册：用 cobc 编译了 413 个小程序，在 25 行 80 列的终端中执行，并向其中键入按键。[tools/screens](../../tools/screens/README.md) 中有这些程序、驱动程序以及观察到的结果：每组按键之后屏幕上的内容及其颜色、光标和响铃，以及之后的数据项、`CRT STATUS` 和 `CURSOR`。一个不用终端的测试执行同样的程序并进行比较，每个程序要么行为相同，要么被拒绝：287 个相同，117 个被拒绝，9 个依赖于环境设置，例如 `COB_SCREEN_ESC`，这些设置不会被读取。使用 `GC+IBM` 和 `GC+MF` 时会被拒绝，因为 cobc 在 `-std=ibm` 和 `-std=mf` 下显示的内容不同。编译后的程序也执行这些内容。

支持的有：

- 在 `AT`、`LINE` 和 `COLUMN` 处的 `DISPLAY`，带 `HIGHLIGHT`、`LOWLIGHT`、`REVERSE-VIDEO`、`UNDERLINE`、`BLINK`、`BELL`、`ERASE EOL` 和 `EOS`、`BLANK LINE` 和 `SCREEN`，以及颜色。多个操作数依次排列。
- 在某位置对数据项的 `ACCEPT`，数据项可以是字母数字、字母数字编辑型，或区位十进制和数值编辑型，带 `UPDATE`、`PROMPT`、`SECURE`、`NO ECHO`、`AUTO`、`REQUIRED`、`FULL`、`TAB`、带字面量的 `SIZE`、`TIMEOUT`、`ON EXCEPTION`。
- 带 `USING`、`FROM`、`TO` 和 `VALUE` 的 `SCREEN SECTION`，带 `PLUS` 的 `LINE` 和 `COLUMN`，同样的选项、组项，以及在字段之间移动的按键：Tab、BackTab、Up、Down、Home 和 End。
- 4 位数字的 `CRT STATUS`（作为数字或 3 个字节）、`CURSOR`、`ACCEPT FROM ESCAPE KEY`、功能键 F1 至 F24、`CONSOLE IS CRT`，以及使用屏幕时不带位置的 `DISPLAY` 和 `ACCEPT`。

cobc 在以下情况中的做法，我们也照做：

| 问题 | 它的做法 |
| --- | --- |
| 不在屏幕上的行或列 | 上一个结束的位置 |
| 有 `LINE` 无 `COLUMN`，或有 `COLUMN` 无 `LINE` | 第 1 列，或第 1 行 |
| 第 0 行或第 0 列 | 从上一个 `DISPLAY` 或上一个 `ACCEPT` 结束处算起：两者各自独立 |
| 使用屏幕时不带位置的 `DISPLAY` | 在第 1 行第 1 列；没有 `NO ADVANCING` 时光标移到下一行 |
| 颜色 8 至 15，以及更大的值 | 8 至 15 是带 `HIGHLIGHT`（前景）和 `BLINK`（背景）的 0 至 7；更大的值为无颜色 |
| `ERASE` 和 `BLANK` 的颜色 | 语句本身的颜色；一个 `DISPLAY` 不会沿用前一个的颜色 |
| 被接受的屏幕字段中的空格 | 显示为 `_`，但键入的空格除外 |
| 字段为 `REQUIRED` 且为空、为 `FULL` 且未填满，或数字无效时按 Enter | 响铃，光标不动 |
| `CRT STATUS` | 0000；F1 至 F12 为 1001 至 1012，带 Shift 时从 1013 起；Tab 和 BackTab 到达尽头时为 2007 和 2008；屏幕没有字段时为 8000；`TIMEOUT` 之后为 8001 |
| 屏幕字段中的数字 | 去掉空格后的数字，作为整数；光标离开字段时按存储的值重新显示 |
| `BEFORE TIME` | 与 `TIMEOUT` 相同，以秒为单位 |
| 无符号整数的 `UPDATE` 加 `SIZE` | 字段有 `SIZE` 个位置：显示的数字，截断或在后面补空格 |
| 无符号整数的 `SECURE`、`NO ECHO`、`UPPER` 和 `LOWER` | 每个位置显示 `*`、什么都不显示、没有变化 |
| `BELL` | 每个带它的条目响一次；只有一个字段的被接受屏幕中，该字段响两次 |
| 被接受的屏幕中的 `BLANK` 和 `ERASE` | `BLANK SCREEN` 清屏；`BLANK LINE`、`ERASE EOL` 和 `ERASE EOS` 不起作用 |
| 数字中的 Backspace 和 Delete | 其余部分左移，末尾补 0 |
| 第一个字段开头的 Left、最后一个字段末尾的 Right | 到最后一个字段的末尾，或第一个字段的开头 |

最后七行于 2026-12-24 为[没有手册规定的行为](unspecified-behaviour.md)清单中 GnuCOBOL 的行实测（用例 `u01a` 到 `u28e`）。

以下内容会被拒绝，消息中都附有原因：

- cobc 不接受或会导致其崩溃的内容：作为 `ACCEPT` 语句短语的 `ERASE` 和 `BLANK`（`SCREEN SECTION` 中的见上表），`SCREEN SECTION` 中的 `PROMPT`、`UPPER` 和 `LOWER`，`DISPLAY` 中针对 `SCREEN SECTION` 数据项的选项，带选项但不带位置的 `ACCEPT`。
- cobc 把内容放到别处的情况：在不在屏幕上的位置进行 `ACCEPT`，不在本行结束的字段，字段内部的 `CURSOR`，在 `ACCEPT` 的 `ON EXCEPTION` 之后的 `ACCEPT` 或 `DISPLAY`。
- Esc，因为 curses 会等待其后是否还有内容，并将其与下一个按键合在一起。
- 依赖于超出测量范围的内容：被接受的屏幕中除字母数字或纯数字以外的 PICTURE，含空格的数字中的 Backspace 和 Delete，向数字中插入，不是最先键入的符号，在屏幕字段中键入空格之后的 Backspace、Delete 和插入，`ZERO-FILL`、`RIGHT-JUSTIFY`、`GRID`、`SCROLL`，`CONTROL`，`SCREEN SECTION` 中的 `OCCURS` 和 `SIZE`，那里的 `NO UPDATE` 和 `NO ECHO`，没有字段或多于一个字段的被接受屏幕中的 `BELL`，带 `UPDATE` 的 `BLANK WHEN ZERO`，`ACCEPT OMITTED`，`ACCEPT FROM CRT`，不可打印的 ASCII 以外的字符，以及二进制数和压缩十进制数的字节。

没有终端时，需要在输入描述中提供[按键](input.md#按键)，此时 `TIMEOUT` 会被拒绝。

### XML 和 JSON

这些语句按 IBM 的规则执行，依据其 Language Reference 和 Programming Guide，`GENERATE` 也可以按 cobc 3.2 的做法执行。它们也对 Micro Focus 执行，见下文的 [JSON](#micro-focus-的-json) 和 [XML](#micro-focus-的-xml)。对其他方言它们会被拒绝，因为对这些方言一无所知。所有文本都是 UTF-8；对 IBM，如果在国家字符数据项或组项中，则为 UTF-16。此时 `XML PARSE` 有 `XML-NTEXT`、`XML-NNAMESPACE` 和 `XML-NNAMESPACE-PREFIX`，使用 `RETURNING NATIONAL` 时也有。

两个编译器的不同之处包括：

| | IBM | cobc 3.2 |
| --- | --- | --- |
| 接收项中文本之后的部分 | 保持不变 | 变为空格 |
| 接收项太小 | `COUNT` 为接收项的大小 | `COUNT` 为整个文本的大小，对 XML 再加一 |
| 空元素 | `<A></A>` | `<A/>` |
| `WITH ATTRIBUTES` | 对所有组项 | 只对直接位于记录中的数据项 |
| XML 不能包含的字符 | 拒绝 | 在元素 `hex.NAME` 中用十六进制数字表示，`XML-CODE` 为 417，不算异常 |
| `XML-DECLARATION` | 带编码 | 不带编码，并带一个换行 |
| 表 | ✔ | 拒绝：cobc 只取第一个元素 |

如果接收项太小，对 IBM 而言 `COUNT` 是 "the count of character positions that were actually generated"。这被理解为接收项的大小。

以下内容会被拒绝，因为不知道编译器的行为：

- 对 IBM：
  - 除 1208 以外的所有 `ENCODING`，以及用于国家字符文本的 1200。
  - 含 DBCS 字符的数据项。
  - 带第一个元素属性的 `NAMESPACE`。
  - `JSON PARSE` 为非国家字符数据项给出的 ASCII 以外的字符。
  - `WITH DETAIL`。
  - `VALIDATING`，其模式是 z/OS XML System Services 的 Optimized Schema Representation（OSR，SC27-8714-03 第 634-636 页），这种格式没有公开：SA38-0681-40 只给出存放其地址的控制区（第 210 页）。
  - 按编译器选项 `XMLPARSE(COMPAT)` 方式的 `XML PARSE`。
- 对 `XML PARSE` 而言格式不正确的文档会使程序出错终止，因为手册只给出了少数几种异常的代码：结束标签不匹配，以及前缀未声明。这些会交给处理过程。
- Micro Focus 的 XML 语法：`ORGANIZATION IS XML`、`XD`、`IDENTIFIED BY`、`IS ATTRIBUTE`、`COUNT IN`、`NAMESPACE`、`PROCESSING-INSTRUCTION`，以及这类文件的 `OPEN`、`READ`、`WRITE`、`REWRITE`、`DELETE`、`START` 和 `CLOSE`。它能解析，但含有它的程序会被拒绝。
  - 它的页面（Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的 HRLHLHXMLS01 到 HRLHLHXMLS17，以及 XML 语法扩展的指南，含 BKDIDIXMLOS002 和 BKDIDIXMLES002 到 009）给出了语法、状态码和示例。Net Express、Server Express 和 Object COBOL 4.1 没有这种语法。
  - 它需要预处理器：`$SET PREPROCESS(PREXML) ENDP`（BKDIDIXMLOS002、BKDIDIXMLEIDBC、HRLHLHXMLS16），而且 `XD` 中不能有 `TYPEDEF`、`EXTERNAL`、`THREAD-LOCAL`、`VALUE` 或 `ANY LENGTH`（BKDIDIXMLES004）。这两点都会检查：没有 `PREPROCESS(PREXML)` 时严格模式会报告这些语法，`XD` 中出现这些子句是错误。
  - HRLHLHXMLS16（“XML Preprocessor Restrictions”，Enterprise Developer 2.1 到 11.0，Visual COBOL 3.0 到 11.0）的其他限制也会检查，适用于“使用 XML 预处理器的应用程序”：设置了 `PREPROCESS(PREXML)`，或源程序中有 `XD` 或 `ORGANIZATION IS XML`：
    - 在 `XD` 中使用的 78 层必须在该 `XD` 中描述，而 `XD` 的 78 层只能在该 `XD` 和过程部中使用（`check.data.xd-constant`），包括子句中和其他 78 层的值中。该页面并没有禁止在 `XD` 中写 78 层。
    - 对 XML 文件的 `READ` 和 `WRITE` 带 `AT END` 或 `INVALID KEY` 是错误（`check.files.xml-phrase`）。页面没有提到的 `NOT AT END` 和 `NOT INVALID KEY` 被拒绝。同一程序中其他组织的文件保留这些短语，这是我们对“Use the XML FILE status variable instead”的解读，不是页面的原话。
    - 数据部中以 `PREXML--` 开头的名字是错误（`check.names.prexml`）。
    - 测试：`crates/cobaltite-interp/tests/micro_focus.rs` 中的 `level_78_of_an_xd_stays_in_it`、`xml_files_have_no_at_end_or_invalid_key` 和 `prexml_names_are_kept_for_the_preprocessor`。
  - 含有它的程序为何被拒绝：示例显示 PIC X(80) 数据项的 `"Alpha value"` 写出时去掉了尾部空格，PIC 9(18) 的 1235 去掉了前导零（BKDIDIXMLOS002），以及 `<my_tag>data<?somepi?>data</my_tag>`（BKDIDIXMLES006）。它们没有说明符号、小数点、`<` 和 `&` 这类字符、`READ` 在没有对应元素的数据项里留下什么、什么会被截断、写出哪种声明和换行（`LINE ADVANCING`），以及编码。`WRITE` 的状态是写出内容的大小，所以这些都必须精确。
  - `CHECK VALIDITY` 需要模式（schema），流还可以是 URL、管道和 CGI。
- XML 扩展（Visual COBOL 11.0 的书 "XML Extensions"，GUID-94C902E2，与 RM/COBOL 和 ACUCOBOL-GT 的相同）：含有它们的程序会停在找不到的副本上。
  - `XML INITIALIZE`、`XML EXPORT FILE`、`XML IMPORT TEXT`、`XML TRANSFORM FILE` 等语句不是编译器的语法。复制到 WORKING-STORAGE 中的副本 `lixmlall.cpy` 用 `REPLACE` 把它们变成对库 xmlif 的调用（GUID-A1EA9089、GUID-5C5BE432；RM/COBOL XML Extensions User's Guide 12.20 中的 "source text replacement"，`reference/rm-cobol/rm-cobol-12.20-xml-extensions.pdf`）。
  - 两本书都没有给出 `lixmlall.cpy` 和 `lixmlrpl.cpy` 的文本，`lixmldef.cpy` 只给出了数据项 `XML-data-group`（GUID-889B3758），也没有给出 xmlif 的入口点，而它们读写的文档遵循指令 XMLGEN 生成的模型文件，其格式没有说明（GUID-8813ACAB、GUID-F39B1215）。
  - 查找记录：[evidence.md](evidence.md#mf-xml-extensions)。
- 对 GnuCOBOL：作为属性的 `COMP` 和 `COMP-3` 数据项（cobc 会按原样写出其字节）、`COMP-1` 和 `COMP-2`，以及无效的数字。还有 `SUPPRESS` 中 `WHEN` 与 `TYPE` `ATTRIBUTE` 或 `CONTENT` 一起使用的情况：此时 cobc 3.2 可能一直写到磁盘写满。

依据的手册页什么也没写的拒绝，是“手册未规定的行为”登记表中的点：`UXJ001` 至 `UXJ028`（[unspecified-behaviour.md](unspecified-behaviour.md#已登记的点)）。

- 消息在程序在该处做的事之后，写出代码、点和查过的内容。
- `[unspecified]` 和 `--unspecified` 的任何级别都不接受它们，因为这些语句没有可取的值。
- 运行时才遇到的点在运行前就已决定，所以编译后的程序以同样的文本拒绝。
- 测试：`crates/cobaltite-interp/tests/unspecified_markup.rs` 中的 `markup_points_are_refused_at_every_level`，以及 `apps/cobaltite-cli/tests/compile` 中的 `markup-unspecified-mf`。

#### Micro Focus 的 JSON

Visual COBOL 和 Enterprise Developer 关于 `JSON GENERATE`（GUID-EA039140，3.0 起）和 `JSON PARSE`（GUID-B0078DBA，5.0 起）的页面及其附录、代码（GUID-199F7690、GUID-77942915）和特殊寄存器（HRLHLHCLANU020，`JSON-CODE` 和 `JSON-STATUS` 为 `S9(9) BINARY`）是 IBM 的翻译：数字和文本如何转换和修剪、名字、转义、`NAME`、`SUPPRESS`、`CONVERTING … BOOLEAN`、`OMITTED`、`COUNT` 以及 `JSON-CODE` 1。因此使用 IBM 的实现，有以下不同：

- 文本为 UTF-8，国家字符接收项则为 UTF-16；没有 `ENCODING`、`INDICATING`、`IGNORING` 和 `CONVERTING … NULL`，它们是错误。国家字符数据项[被拒绝](#micro-focus-的国家字符和-dbcs-数据项)。
- 对没有 `CONVERTING` 的 `true` 或 `false`，`JSON PARSE` 给出 `JSON-CODE` 105（IBM：107）；对 `SUPPRESS` 排除的数据项的名字给出 `JSON-STATUS` 2（其附录 E），如同没有该数据项。
- `JSON-CODE` 没有 102、103、107 和 108，也没有 `JSON-STATUS` 4。因此程序运行时拒绝：JSON 值之后还有文本、一个对象中出现两次同一名字、以及为数组的 JSON 文本。对非数字数据项的 JSON 数字（IBM 将其作为整数移动），以及其名字不在文本中的数据项的 `SUPPRESS`（唯一的例子是有名字的）也会被拒绝。
- `JSON GENERATE` 在程序运行时拒绝：没有出现次数的表，对此语句页面写 `[]`，而其附录 B 省略该表或写 `null`；什么都不剩的 `SUPPRESS`，3.0 和 4.0 写 `null`，5.0 起写 `{}`；以及字母数字数据项中 ASCII 以外的字符，因为没有页面说明它们从哪个代码页变成 UTF-8。程序运行前拒绝 `COMP-1` 和 `COMP-2`，因为附录 C 给 `COMP-2` 的图形被它自己称为无效，也没有说明 `COMP-1` 如何舍入。`NAME` 中 ASCII 以外的名字出于与字符相同的理由被拒绝。
- `WITH DETAIL` 与 IBM 一样被拒绝：它写出运行时的消息。

#### Micro Focus 的 XML

指令 `XMLPARSE`（GUID-958A71F1）在 Visual COBOL 3.0 到 11.0 中默认为 `XMLSS`，它给出“IBM Enterprise COBOL Version 4 的信息和事件”（GUID-DC36414C）；其事件表（HRLHLHCLANU020）与 IBM 的相同，`XML-CODE` 为 `S9(9) COMP`，`XML-INFORMATION` 为 `S9(9) BINARY`。`XML GENERATE` 的页面（HRLHLHPDFC0G）所讲的数字和文本如何转换和修剪以及转义，与 IBM 的做法相同；默认的 `PRESERVECASE`（HRCDRHCDIRC9）保留名字的大小写。因此使用 IBM 的实现，有以下不同；`XMLPARSE"COMPAT"` 被拒绝，`NOPRESERVECASE` 使 `XML GENERATE` 的数据名变为大写（见“未定义的情况在发生时拒绝”）：

- `XML PARSE` 在程序运行时拒绝含 `&` 的文档：关于引用，`XMLPARSE` 的页面只说本机代码中的 `COMPAT` 把它们作为单独的事件给出，JVM 中的 `XMLSS` 把它们与文本合并，没有说本机代码中的 `XMLSS` 怎么做。未声明的前缀也被拒绝：IBM 对它给出警告，但 XMLSS 的代码（HRLHLHAXME01）只有返回码 0、`C`、10 和 18。不匹配的结束标签给出 `000C3035`，与 IBM 相同。
- `XML GENERATE` 把 XML 不能包含的字符写成名为 `hex.` 加名字的元素，其中是字节的十六进制，与 IBM 相同，但 `XML-CODE` 保持为 0，因为 400 是它唯一的代码。只有十六进制数字都在 0 到 9 之间的字节才这样写出，因为页面没有说字母是大写还是小写，也没有说属性和内容怎么处理；其他情况在程序运行时被拒绝。
- `ENCODING` 只是说明性的，文本为 UTF-8。国家字符数据项、`RETURNING NATIONAL` 以及 `XML-NTEXT`、`XML-NNAMESPACE` 和 `XML-NNAMESPACE-PREFIX` 被[拒绝](#micro-focus-的国家字符和-dbcs-数据项)。
- 因页面没有讲而被拒绝的有：`WITH XML-DECLARATION`，页面只讲了国家字符接收项的编码；没有内容的元素（`XML GENERATE` 在程序运行时拒绝它）；以 `xml` 开头的名字，因为页面只说以数字开头的名字加 `_`；ASCII 以外的字符；`COMP-1`、`COMP-2` 和没有出现次数的表，与 JSON 相同。

阅读了 Enterprise Developer 和 Visual COBOL 3.0 到 11.0 的页面（`XML GENERATE`，HRLHLHPDFC0G；`XML PARSE`，HRLHLHPDFC0F；`XMLPARSE`，GUID-958A71F1；特殊寄存器，HRLHLHCLANU020），它们在这些方面一致。四个未决点都没有写：

1. 原生代码中 `XMLSS` 的引用。
2. `hex.` 元素中字母的大小写。
3. 空元素。
4. 接收项不是 national 时的声明，以及以 `xml` 开头的名字。

Enterprise Developer 3.0 和 4.0 甚至没有关于引用的那句话。较早的产品：

- Net Express 4.0（`lrpdfc`）和 5.0（`lhclan`）以及 Server Express 4.0（`lrclan`）的 `XML PARSE` 给出 IBM Enterprise COBOL 3 的事件，即 `COMPAT`。
- Net Express 3.0 和 3.1、Server Express 1.0 到 5.0 以及 Object COBOL 4.1 没有 XML 语句。
- Net Express 5.0 的 `XML GENERATE`（`lhpdfc0g.htm`，后来取得）是 IBM Enterprise COBOL 3 的文字，没有 `WITH XML-DECLARATION`，4 个点一个都没有说明。`hex.` 的例子只是由 0 组成的数字对，看不出字母的大小写。浮点数的转换与 Visual COBOL 的页面相同。
- Net Express 的默认值 `COMPAT`（GUID-DC36414C）不是 Visual COBOL 的。

这四点也在网上搜索过（2026-12-17），又在 Enterprise Developer 和 Visual COBOL 2.1 到 2.3 的页面（文字与 3.0 到 11.0 相同，没有 `GUID-958A71F1` 页面）、Net Express 5.1 WS1 和 6.0 以及 Server Express 5.1 和 6.0 中查过，没有能解决它们的结果。找到的内容中，Visual COBOL 4.0 的“XML considerations”（GUID-FC9A4AF5）讲的是 XML Extensions，不是这一语法。查找记录见 [evidence.md](evidence.md#mf-xml-four-points)。所以这些拒绝保持不变，每一项都由测试 `xml_of_micro_focus` 固定。

### IBM 的面向对象 COBOL

对 IBM，用 COBOL 编写的类和方法按 Enterprise COBOL 6.4 的 Language Reference 和 Programming Guide 的描述执行。在 z/OS 上这类类是 Java 类，`java.lang.Object` 是所有类的根。这里不执行任何 Java：一次运行中的类就是随运行给出的那些类，可位于其任一文件中；`java.lang.Object` 只是根，带有 Programming Guide 提到的方法 `equals`，以及 `NEW`。

- 带 `INHERITS` 和一个父类的 `CLASS-ID`，带或不带外部名称的 `REPOSITORY` 段落（不带时按手册所述推导），带其 `WORKING-STORAGE` 的 `FACTORY` 和 `OBJECT`：每个类一份工厂数据，每个对象一份实例数据，继承来的部分也是如此。
- 带 `USING BY VALUE` 和 `RETURNING` 的 `METHOD-ID`、`LOCAL-STORAGE`、`EXIT METHOD` 和 `GOBACK`。方法可以递归。重载方法通过其签名区分：形参的 Java 类型按 Programming Guide 的表格确定，字面量的 Java 类型按其规则确定，例如最多 9 位的整数为 `int`，浮点字面量为 `double`。
- 对对象、类、`SELF` 和 `SUPER` 的 `INVOKE`，方法名为字面量，或者对通用对象引用而言放在数据项中；带 `RETURNING` 的 `NEW`；`ON EXCEPTION` 和 `NOT ON EXCEPTION`。没有 `ON EXCEPTION` 时，方法不存在会使程序终止。
- 通用的或某个类的 `USAGE OBJECT REFERENCE`，带 `VALUE NULL`；对它们的 `SET`（包括设为 `NULL` 和 `SELF`），以及对它们的比较（包括与 `NULL` 比较）。有类型的对象引用只能设为其类的对象或继承自其类的对象。
- `RECURSIVE` 程序，类的客户端必须是这种程序。其 `WORKING-STORAGE` 在所有调用中是同一个，而其 `LOCAL-STORAGE`、形参以及为其所调用程序准备的 `BY CONTENT` 和 `BY VALUE` 副本，在每次调用中各自独立，在前一次调用尚未返回时到来的调用中也是如此。

以下内容会被拒绝：

- Java 的类，例如 `java.lang.String`：对它们的 `INVOKE`，以及继承自它们的类，即使程序只是提到它们。`REPOSITORY` 段落中的 `jobjectArray`，以及 `JNIENVPTR`，因为 JNI 的服务是 Java 的服务。
- 带 `USING` 的 `NEW`（只用于 Java 类），以及 `BY REFERENCE` 或 `BY CONTENT` 的实参。
- `MOVE`、`DISPLAY` 和 `INITIALIZE` 中的对象引用，因为手册只在 `SET`、`INVOKE`、`CALL` 和条件中使用它们。组项的 `INITIALIZE` 保持它们不变。
- 使用指针的程序或方法的递归调用。

对象从不释放，程序无法察觉这一点。

GnuCOBOL 没有面向对象机制，所以对它以上内容都会被拒绝。Micro Focus 有自己的面向对象机制，参见[下文](#micro-focus-的面向对象-cobol)。

### Micro Focus 的面向对象 COBOL

对 Micro Focus，原生 OO COBOL 按 Server Express 2.0（1999）的《OO Programming with Object COBOL》及其类库参考的描述执行；语法依据 HRLHLHOOXT01 至 08。Visual COBOL 3.0 至 11.0 的类库无法核对，因为它的参考（nxrclr.chm）不在这里。测试是 `crates/cobaltite-interp/tests/objects.rs` 中的 `micro_focus_*`。

#### 类和对象

- `OBJECT SECTION` 中的 `CLASS-CONTROL`，为每个类指定其文件；类按这个名字在本次运行的文件中查找。
- 带 `INHERITS FROM` 和 `DATA IS PROTECTED`、`PRIVATE` 或 `RESTRICTED` 的 `CLASS-ID`。
- 没有 `INHERITS` 的类是一个独立层次的根：它的类对象仍有元类 Behavior 的 `new`，但它的对象没有 Base 的方法（11.3）。
- `CLASS-CONTROL` 中的类名作为值，用在 `INVOKE` 的 `USING` 之后和 `SET` 中："It creates a data item for each class named. At run-time, these data items hold an object handle to the class object"（5.1.2）；不能设置到某个类的对象引用中。

类和对象的数据：

- 类的 `WORKING-STORAGE`，由它的所有对象共享（11.5.2）。
- `CLASS-OBJECT` 及其 `OBJECT-STORAGE`，类对象为其层次中的每个类各有一份（11.4.1）。
- `OBJECT` 及其 `OBJECT-STORAGE`，每个对象一份，继承来的也是（11.3.2）。

#### 类的初始化

类的 `PROCEDURE DIVISION`，其中是 "class initialization code"，以句子的形式写在方法之前（11.4.1）："it is only ever executed once during an application run"，并且 "a class is guaranteed to be loaded and initialized by the time it receives its first message"（11.4.2）。

- 它在第一个发给该类、该类的对象或继承它的类的消息之前执行；它所继承的类的 `PROCEDURE DIVISION` 先执行，因为每个类都有它们数据的副本。
- 类究竟何时装入，手册说 "you can't predict"，所以输出依赖于此的程序，手册并没有说明其结果。
- 类扩展的 `PROCEDURE DIVISION` 会被拒绝，因为手册没有说明它何时执行：类 "is guaranteed to be loaded and initialized by the time it receives its first message"（Server Express 4.0 SP2 的 opclap），而扩展收不到消息。

#### WITH DATA

`INHERITS` 和 `EXTEND` 之后的 `WITH DATA`，类借此按名字使用它所继承或扩展的类的数据。

- "the WITH DATA clause causes the Checker to look for two files: a.cls and a.ins"，即类对象数据和实例数据定义的复制文件，Checker 把它们 "inserts ... at the start of the Object-Storage Sections"。
- 带 `DATA IS PROTECTED`（或 `RESTRICTED`）的类生成这些文件，"with all the definitions for inherited data" 开头（Server Express 2.0 的 "OO Programming with Object COBOL" 11.3.2.1），"generated by the Compiler from the Object-Storage Sections"，该类要先编译（15.2.1）。
- 这样它的数据就是所继承的类的数据："the data item that gets updated is instanceItemA held in instance object B1's storage"（11.3.2.2）。
- 定义按原样从那个类的源程序复制，`VALUE` 和 `REDEFINES` 也一样，那个源程序在运行中排在前面：文件中是什么文本，没有手册说明（Object COBOL 4.1、Net Express 3.0、3.1 和 4.0 的 lrooxt 以及 Visual COBOL 11.0 的 HRLHLHOOXT02 只有规则；HRCDRHCDIR4U 的 OOCTRL L 在其中加入目录位置的注释），而布局和值就是运行时能看到的全部。
- 级别 78 的常量也随之复制。类对象的 Object-Storage Section 中的常量，在其后也可用于类方法、实例数据和实例方法，因为 "a constant-name may be used wherever a literal appears in a format"（Visual COBOL 11.0 的 GUID-286A88B5），且 "your COBOL system replaces each reference to a constant-name by its value"（Object COBOL 4.1 的 lrpdf4 8.1.1）：常量不是数据，而数据 "may only be accessed in class methods"（Object COBOL 4.1 的 lrooxt 17.9.1）。Personal COBOL 1.1（1996）的类库也这样做：`base.cbl` 的 `maxNumberBytes` 和 `objectReferenceSize` 用于 WITH DATA 继承它的类。值为十六进制数值字面量（如 `H"0FFFFFFF"`）的常量，在 `PICTURE` 和 `OCCURS` 中算作那个数（HRLHLHCLANU014F002）。常量名也可作数据项的 `VALUE`，如 `bag.cbl` 的 `VALUE objectReferenceSize`。
- 类库的 Base 不需要其源程序出现在运行中，运行本身就有 Base：直接或经由这样继承的类以 `WITH DATA` 继承它的类，得到它的两个常量 `maxNumberBytes`（`H"0FFFFFFF"`）和 `objectReferenceSize`（4）。这就是 Base 的全部数据：Personal COBOL 1.1 的 `base.cbl` 在两个 Object-Storage Section 中没有别的内容，Server Express 4.0 SP2 的类库参考也没有列出 Base 的数据。该类库的 `dependnt.cbl`、`callback.cbl` 和 `exptnmgr.cbl` 就是这样继承的（测试 `micro_focus_with_data_of_base_pcw`）。

按手册拒绝的有：

- 数据为私有的类，即 `DATA IS PRIVATE` 或没有 `DATA` 短语（HRLHLHOOXT02）；
- 排在继承它的类之后的类；
- 类扩展的 Object-Storage Section 中的数据（17.3）；
- OOCTRL(+W) 时对象的 WORKING-STORAGE，因为写入文件的只有 Object-Storage Section。

ISO2002 下 "OBJECT-STORAGE は .cls/.ins ファイルに書き込まれません"（HRCDRHCDIR3V），而 ISO2002 本身会被拒绝。

#### 类扩展

类扩展，即 `CLASS-ID. extension-name-1 EXTEND class-name-1`（Object COBOL 4.1 和 Server Express 2.0 的 lrooxt 中的 17.3，HRLHLHOOXT03），执行如下：

- "a COBOL call statement to extension-name-1"，按 `CLASS-CONTROL` 中它的文件名调用，登记它的方法；此后这些方法属于 class-name-1，因而也属于继承它的所有类，"existing and new"；其中的 `SUPER` 是 class-name-1 的 `SUPER`。
- 调用一个没有经 `CALL` 登记的扩展的方法时运行结束，因为手册说该 `CALL` "must be executed before"。
- 它自己的 WORKING-STORAGE，因为除空的 Object-Storage Section 外，"the only other sections that may be specified in the Data Division of a Class Extension are the Working-Storage Section and the Linkage Section"（17.3）。
- OOCTRL(-W) 时它的 CLASS-OBJECT 和 OBJECT 段落的 WORKING-STORAGE，因为它 "cannot declare new class or instance data of its own, although it can declare its own working storage"（Server Express 4.0 SP2 的 opmfdi）：各一份，由它的方法访问（测试 `micro_focus_class_extensions`，以及编译后和 Java 中的 `oo-extension-data-mf`）。
- +W 时段落的 WORKING-STORAGE 会是它的 Object-Storage Section，而那是空的，所以是错误。

被拒绝的有：

- 带 `USING` 或 `RETURNING` 的对它的 `CALL`；
- 发给扩展本身的消息；
- 一个类连同其扩展有不止一个同名方法的情形，因为手册没有说明执行哪一个（查过：Object COBOL 4.1 的 lrooxt 的 17.3、Server Express 4.0 SP2 的 opmfdi、Visual COBOL 11.0 的 HRLHLHOOXT03 以及网络：扩展 "adds methods"，效果 "as if you had changed and recompiled class A"，而没有页面说明有两个同名方法的类会怎样）。

#### OOCTRL

OOCTRL 的选项（Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR4U）：

- +F（方法名不区分大小写）和 -G，即所有页面一致给出的默认值；A、L 和 Q 在这里不改变任何行为。
- +P 为 COM 向运行时系统提供参数类型，这在这里不改变任何行为，但 "the number of parameters in any method called or declared is limited to 31, plus an optional return value"（Server Express 4.0 SP2 的 optrbl），所以声明或调用时参数超过 31 个的方法被拒绝（测试 `micro_focus_parameter_types`）。
- W 会被记录：
  - +W 时对象或类对象的 WORKING-STORAGE 就是其对象存储，每个对象各有一份（"the Working-Storage Section is treated as the Object-Storage Section"，Server Express 2.0 的 lrooxt，HRLHLHOOXT01）；-W 时方法的 WORKING-STORAGE 在调用之间保留其值（HRLHLHOOXT07）；
  - -W 时对象或类对象的 WORKING-STORAGE 被读作 "as a Working-Storage Section"，其 "scope ... is restricted to the factory (class object) or instance object in which the section appears"，与它的 Object-Storage Section 并存（Server Express 4.0 SP2 的 opmfdi）：只有一份，由它的所有对象共享（测试 `micro_focus_working_storage_of_objects`，以及编译后和 Java 中的 `oo-shared-data-mf`）。

默认值是哪一个，手册并不一致：

- Visual COBOL 的指令页面和 Server Express 4.0 SP2 的 OO 手册（"The default is OOCTRL(+F-G-P+Q+W)"，optrbl）为 +W；
- Visual COBOL 的原生 OO COBOL 参考（HRLHLHOOXT01）、Object COBOL 4.1、Net Express 3.0、3.1、4.0 和 Server Express 2.0 的 lrooxt，以及 Server Express 1.0、2.0、2.2 的指令手册（cyadir）都为 -W。

因此：

- 到级别 11 为止（Object COBOL 4.1、Net Express 3.0 和 3.1、Server Express 1.0 到 2.2）所有页面都给出 -W，所以那里以它为默认值（`micro_focus_working_storage_of_objects` 中的 MF:11 和 MF:SX2.0）。
- 从级别 12 起同一版本的页面彼此不一致（Server Express 4.0 SP2 的 optrbl 和 cyadir，Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR4U 和 HRLHLHOOXT01），所以那里对象或类对象的 WORKING-STORAGE 需要 OOCTRL(+W) 或 (-W)。
- 方法的 WORKING-STORAGE 在 -W 时保持其值（HRLHLHOOXT07），在 +W 时是 "Working-Storage to mean Local-Storage in methods"（Server Express 1.0、2.0、2.2 SP1 和 4.0 SP2 的 cyadir；Visual COBOL 的没有说明），所以每次调用都从其 VALUE 开始（`oo-local-data-mf` 编译后及 Java 中）；从级别 12 起没有 OOCTRL W 时拒绝。
- +W 时 "a Local-Storage Section or Object-Storage Section, respectively, must not be specified"（Server Express 2.0 的 cyadir；HRCDRHCDIR4U 相同），所以与它并存的 OBJECT-STORAGE SECTION 是错误。

拒绝：

- OOCTRL(-F)，它让程序调用的方法名保留大小写，"for Java"，因为 Java 方法名 "are case-sensitive"，而没有页面说明 COBOL 方法名的大小写（INVOKE "must contain the method-name contained in the METHOD-ID paragraph"，Object COBOL 4.1 的 lrooxt）。
- OOCTRL(+G)，实例可全局访问类数据，从 Object COBOL 4.1 起每个页面都称之为 "not recommended" 且没有更多说明，既没说名字如何查找，也没说子类的对象访问哪一份（查过：Object COBOL 4.1 的 lrooxt、Server Express 2.0 的 cyadir、4.0 SP2 的 optrbl、Net Express 5.0 的 lhooxt01、Visual COBOL 11.0 的 HRCDRHCDIR4U 和 HRLHLHOOXT01）。
- 从级别 12 起既没有 OOCTRL(+W) 也没有 (-W) 时对象或类对象的 WORKING-STORAGE，因为同一版本的页面彼此不一致，方法的也因此拒绝。

#### 方法和 INVOKE

- 名字为字面量或单词的 `METHOD-ID`；`USING`（也可以 `BY VALUE`）和 `RETURNING` 与被调用的程序相同（11.6.1，lrpdf9 的 13.1.13）；`LOCAL-STORAGE`、`EXIT METHOD`。
- 对类、对象引用、`SELF`、`SELFCLASS`、`SUPER` 和 `NIL` 的 `INVOKE`，方法名为字面量或放在数据项中。
- `USING` `BY REFERENCE`、`BY CONTENT` 和 `BY VALUE`，`SELF`、`SELFCLASS`、`NIL` 和类名也可以作实参；`RETURNING` 和 `GIVING`。
- 与 ISO2002 不同，对 Micro Focus，`BY CONTENT`、`BY VALUE` 和数据项中的方法名适用于任何对象引用（lrpdf9 的 13.1.13，HRLHLHPDF90D）。
- 实参是 `INVOKE` 执行时的那些数据项（HRLHLHPDF90D）：SELF 的 `OBJECT-STORAGE` 数据项传给另一个对象（也包括同一类的对象）的方法时，方法得到的是 SELF 的数据项，`BY REFERENCE` 改的也是它（测试 `micro_focus_object_storage_passed_to_another_object`，以及编译后和 Java 中的 `oo-object-storage-arguments-mf`）。
- 方法按名字查找，不分大小写（因为 OOCTRL(+F) 会折叠名字），先在该类及其继承的类中，类对象再到 Behavior，然后到 Base。

都没有时，Base 把 "doesNotUnderstand" 发回给该对象（11.3.1）：

- 类自己定义的同名方法如果没有参数也没有 `RETURNING`，就会执行，之后程序从 `INVOKE` 之后继续；没有这样的方法时运行结束。
- 它通过 Base 的 "whatdidntIUnderstand" 得到消息，即 "Return the message this object did not understand. This should only be called for a user defined exception handler for the doesnotunderstand message otherwise, you may get unpredictable results"（Server Express 2.0 和 4.0 SP2 的 clbase25）：对仍在运行的最内层这样的方法，如果对象相同，给出含该消息的 CharacterArray，否则运行结束。
- +F 把字面量中的名字折叠为小写，是否也折叠数据项中的名字，没有页面说明，所以含大写字母的消息被拒绝（测试 `micro_focus_what_was_not_understood`，以及编译后和 Java 中的 `oo-not-understood-mf`）。

拒绝：

- 类方法中的 `SELFCLASS`，那是元类 Behavior。
- 类自己定义的、带参数或 `RETURNING` 的 "doesNotUnderstand"，或者带 `RETURNING` 的 `INVOKE` 走到它时，因为手册没有说明它得到什么（消息由 "whatdidntIUnderstand" 得到，clbase25）；以及没有 Base 的类的对象收到的、它没有对应方法的消息。
- `INVOKE` 的 `ON EXCEPTION`：查过的 Micro Focus 格式中都没有它，包括 Server Express 2.0 的图（lrooxt14）和 Enterprise Developer、Visual COBOL 3.0 至 11.0 的图（lrpdf922、HRLHLHPDF922）；这些版本以及 Object COBOL 4.1（lrooxt）、Net Express 3.0、3.1 和 4.0（lrpdf9、lrooxt）中 INVOKE 的正文也都没有提到 exception 或 overflow。检索记录见 [evidence.md](evidence.md#mf-oo-invoke-on-exception)。

#### NIL 和 null 对象引用

- `NIL`，即 "an object reference referencing a nil object"，由 Checker 插入每个程序（11.7）：它为 null，因为 "An object handle with value x"0000" always refers to the NilObject"（14.2.1）。
- 它在 Visual COBOL 中不是保留字（HRLHLHARES01U005），所以程序中有同名数据项时用的是该数据项。
- 对象引用一开始为 `NULL`，其他数据为空格时也是："A data item of class object is initialized to null"（lrpdf4，HRLHLHPDF40R）。
- `INITIALIZE` 像对指针一样设置它们（HRLHLHPDF90B）：在 INITPTR 下设为 `NULL`，有 `REPLACING OBJECT-REFERENCE` 时设为 identifier-2，FASTINIT 会复制它们。

发给 null 对象引用（因而也包括 `NIL`）的消息发给 NilObject，即 "the object invoked whenever you try to invoke an object with a null object reference"（clnill00，10.6.1）：

- 它的 `equal`，即 "Return true if anObject is equal to NULL"，以 1 或 0 表示（clnill06）；
- `shallowCopy`、`copy`、`deepCopy` 和 `finalize`（"Cannot finalize this class. Return Null"），返回 `NULL`（clnill0a、clnill03、clnill04、clnill07）；
- `asParameter`，以 PIC 9(9) COMP-5 "Return NULL"，即 0（clnill01）；
- `getAddress`，在 POINTER 中返回 `NULL`（clnill08）；
- `display`，显示 "nil" 而不换行，与 Base 的 `display` 相同（clnill05）；
- `new`，引发异常，"as there can be no instances of NULL"（clnill09）。

除 `equal` 和 `shallowCopy` 外，这些页面在 Rocket Software 的 Server Express 4.0 SP2 类库参考副本中（amc.rocketsoftware.co.jp/manuals/SE40SP2），Wayback Machine 上的 Server Express 2.0 副本中没有。对它没有的方法名，运行以 "doesNotUnderstand" 结束（10.6.1）。

NilObject 的以下方法被拒绝（clnill02）：

- `storingObjects`，其页面（clnill0b）没有说明它对 NilObject 返回什么：它的文字与 intrinsic 和 Association 的相同，"whether this static structure contains objects or not"（clintr0p、classn0t），而 NilObject 不是这样的结构。Server Express 2.0 的页面相同；检索记录见 [evidence.md](evidence.md#mf-oo-nilobject-storingobjects)。
- Base 和 Behavior 的方法，参考没有说明 NilObject 对它们做什么。

#### Base 和 Behavior 的方法

类库中的：

- Behavior 的 `new`；Behavior 的 `initializeClass`，即 "Empty initialization method for classes"（clbeha0c）；
- `isClass`；
- `finalize`，销毁对象并返回 `NULL`，之后在它上面调用方法会结束运行；
- `class`，即类对象；
- `copy` 和 `basicCopy`，浅拷贝；
- `equal`，是否为同一对象，以 1 或 0 表示（17.2.1）；
- `hash`，"the object reference to the object"（17.3），这里是 Cobaltite 自己的编号。

对象的 Base 方法，以其类名的小写形式为名，如 CheckAccount 为 "checkaccount"（17.4.1）：

- `className`，把这个名字放在 CharacterArray 中返回（clbase06）；
- `description`，把 "an instance of the class checkaccount" 放在 CharacterArray 中返回（clbase0j，17.4.1）；
- `display`，显示这个描述（clbase0m）。

在以 Shift_JIS、EUC-JP 或其他编码读取的源代码中，类库以该编码给出这些名字，与程序的其他名字相同，而不是其 UTF-8：文件 "口座Α" 的 `口座α` 在 Shift_JIS 中是 X'8CFB8DC083BF'，在 EUC-JP 中是 X'B8FDBAC2A6C1'。

- Behavior 的 `Name`（clbeha0i）、`displayRecursion`、类对象的描述、系统异常处理程序显示的内容，以及 `whatdidntIUnderstand` 给出的消息（clbase25）也是如此。
- 小写后的名字中有该编码没有的字符，或有多个编码的字符时拒绝，因为程序得到哪些字节无从知道：如文件 "Å"（埃符号 U+212B）的小写 `å`，在 Shift_JIS 和 EUC-JP 中都拒绝。
- Shift_JIS 的用户自定义字符（外字）X'F040' 到 X'F9FC' 读作 U+E000 到 U+E757，在这里以及所有把源代码字符重新变成字节的地方（cobaltite-core 的 `encode_with`），都还原为它唯一的编码（CP932 的映射）。
- `whatdidntIUnderstand` 按字符检查消息中的大写字母，所以 `飛ぶα` 照样返回（clbase25）。
- 测试：`run_time_names_class_names_in_the_encoding_of_the_source_clbase06`，编译的 `class-names-shift-jis-mf` 和 `class-names-euc-jp-mf`，以及 Java 的 `class_names_in_the_encoding_of_the_source_clbase06`。

Behavior 的 `respondsTo`（clbeha0m）：类对象是否有 CharacterArray 中那个名字的方法，包括它的类、它继承的类、Behavior 和 Base 的方法；不区分大小写，去掉末尾空格，与 `INVOKE` 相同；返回 1 或 0。页面写的是 "Return true if this class responds to the message lnkMessage"（Server Express 2.0 和 4.0 SP2 的 clbeha0m），而 Personal COBOL for Windows 1.1 的 Behavior 源代码对该类及其继承的每个类发送 `implements`，问的是其实例的方法；两者不一致，按页面实现，所以只有实例才有的方法返回 0（测试 `micro_focus_character_array`）。

Base 和 Behavior 的其他方法，按其页面：

- `basicnew`，"Return an instance of the receiver"，与 `new` 相同（clbeha05）；`Name`，"Return the name of this class"，与 `className` 一样放在 CharacterArray 中返回（clbeha0i）；这两个页面在 Server Express 4.0 SP2 的副本中。
- 判断接收者是否为某种类库对象的谓词 `isBitmap`、`isColor`、`isDesktop`、`isIcon`、`isMenu`、`isMenubar`、`isMenuParent`、`isPopUp`、`isPrinter`、`isProcessItem`、`isSequenced`、`isSubMenu`、`isWindow` 和 `isDBCSCharacterArray`（"Answer true if the receiver is a bitmap, else answer false"，clbase0z 等）对用 COBOL 编写的类的对象及其类对象返回 0。
- `isComp5` 和 `isCompX` "Return 0"（clbase12、clbase13）。
- `isMetaClass` 在 Base 中返回 0，在 Behavior 中返回 1（clbase1b、clbeha0e）。
- `doIdleProcessing` 什么也不做并返回 1（clbase0p）。
- `prepareToBeSaved`、`readyForApplicationStart` 和 `initializeClassExtension` 什么也不做（clbase1o、clbase1p、clbeha0l）。
- `species` 与 `class` 相同（clbase22）。
- `baseClass` 是类本身，它不是克隆（clbeha04）。
- `superclass` 是它所继承的类的类对象，对直接继承 Base 的类拒绝（clbeha0o）。
- `isTypeOf`、`isSubclass` 和 `isimmediatesubclass` 接受用 COBOL 编写的类的类对象（clbase1j、clbeha0f、clbeha0n）。

测试：`micro_focus_other_methods_of_base_and_behavior`，以及 `oo-base-methods-mf` 编译后和在 Java 中。

这些页面说明不足之处，由 Personal COBOL for Windows 1.1 的类库源代码（"Copyright (c) Micro Focus Ltd 1991, 1996"）确定：

- `size` 和 `sizeInBytes` 以 PIC 9(9) COMP-5 给出 4，即其 `objectReferenceSize`（clbase20、clbase21）；
- `containsCharacters` 和 `containsDBCSCharacters` 给出 0（clbase0c、clbase08）；
- 类对象的 `description` 和 `display` 是 "the class " 加类名，来自 Behavior 的 `Description`；
- `displayRecursion` 显示 "...recursive reference to "、描述和 "..."，不换行（clbase0n）；
- `implements` 在类本身有该名字的实例方法时给出 1，不区分大小写，不含继承的方法（clbeha0b）；
- `malloc` 给出所需大小（0 则为一字节）的新内存的地址（clbase1m），CBL_ALLOC_MEM 不初始化其内容（prcblr），程序不能依赖其内容，没有内存时引发异常 89；`dealloc` 释放它（clbase0f）；
- `CompatibilityError` 引发异常 10，返回异常处理程序返回的值（clbase09）。

测试：`micro_focus_methods_of_base_from_its_source`，以及 `oo-base-source-mf` 编译后和在 Java 中。

Base 和 Behavior 的其他方法被拒绝：

- 对类对象的 `className`，因为 Base 给出接收者的类的名字（Personal COBOL for Windows 1.1 的 Base 源代码），而对类对象这是什么，没有页面说明；
- 对 CLASS-ID 的小写形式与 CLASS-CONTROL 给出的文件名不同的类的对象，`className`、`description`、`display` 和 `displayRecursion`，因为手册没有说明运行时用哪一个名字称呼类（11.2）；
- 已注册的类扩展所扩展的类的 `implements`，因为 Behavior 的源代码在类的方法字典中查找，而没有页面说明其中是否有类扩展的方法；
- `dealloc` 的地址不是 `malloc` 给出的，因为 "This memory must have been allocated using malloc method"（clbase0f）；
- 事件的方法（`dispatchEvent`、`doEvent`、`setEvent`、`translateEvent`、`translateEventToSignal`），属于 GUI 类库的类；
- 其余各方法则因其页面说明不足而拒绝，错误信息会指明页面：
  - spy（`addSpy`、`addSpyCallback`、`removeSpy`、`removeSpyCallback`：clbase01、clbase02、clbase1s、clbase1t）；
  - `getSignalHandlers`（clbase0v）、`disconnectSignal`（clbase0k）、`removeSignalDependant`（clbase1v）、`duplicatesNotOK`（clbase0r）；
  - `copyContents`（clbase0e）、`deepCopy`、`deepfinalize`、`deepfinalizeWithDepth` 和 `reallydeepfinalize`（clbase0g、clbase0h、clbase0q、clbase1q）；
  - `getTraceLevel` 和 `setTraceLevel`（clbase0w、clbase1z）；
  - 没有规则 `run.dbcs-environment` 时的 `isDBCSEnvironment`（clbase14；Base 的源代码询问 CBL_GET_OS_INFO，见下文 DBCSCharacterArray）；
  - `registerBaseMessageFile`（clbase1u）；
  - `allClasses`、`allInstances`、`allmethods` 和 `immediatesubclasses`（clbeha01、clbeha02、clbeha03、clbeha0g）；
  - `getFileName`（clbeha08）、`GetNumberOfObjects`（clbeha09）、`handlefromfilename` 和 `handlefromfilenameAndClassName`（clbeha0a、clbeha0h），以及 `newIndexedInstance`（clbeha0k）。

#### 组件框架

组件框架，"an alternative mechanism for objects to communicate"（《OO Programming with Object COBOL》第 21 章，opfwcm），执行如下：

- `makeComponent` 把对象变成组件（clbase1l）；
- `defineOutSignal` 定义它发送的信号，`defineInSocket`（clbase0i；章中为 `declareSocket`）定义输入套接字，`defineInSignal` 把套接字的信号映射到方法；
- `connect` 带输入组件和套接字（21.2.3），或连同输出组件（clbase0a），以及 `connectTo`（clbase0b）把它们连接起来；
- `signal` 带名字以及可选的一个对象，"in the order that the components were connected together" 调用识别该信号的套接字的方法并传递该对象，不识别的套接字忽略它（21.2.4）；
- `isOutputSignal` 和 `isInputSignal` 返回 1 或 0（clbase1d、clbase17），`duplicatesOK` 之后重复定义的信号被忽略（clbase0s）；
- 名字以 null 结尾，"up to 32 characters long"（21.2.1、21.2.2），与方法名一样严格按源代码编码读取；同一名字即相同的字节。

`defineOutSignal`、`defineInSignal`、`declareSocket` 和 `signal` 不在 Base 的页面上（clbase00），但该章和 `connect` 的页面把它们发给组件。也查过 Personal COBOL for Windows 1.1（1996）的类库源代码，其中还没有组件框架。

因为没有页面说明这时会怎样而拒绝：

- 再次定义的名字（没有 `duplicatesOK` 的信号、套接字、套接字上信号的方法）；
- 组件未定义的信号；
- 连接到同一套接字两次的组件；
- 对带对象的信号没有参数或反之的方法，以及带 RETURNING 的方法；
- 被 `finalize` 销毁的组件；
- 与之前某个名字字符相同而字节不同的名字，例如 X'ED40' 之后的 X'FA5C'（在 Shift_JIS 中都是 U+7E8A），因为各页只说名字以 null 结尾（21.2），没有说这样的两个名字是否相同；以及不是该编码字符的字节。

测试：`micro_focus_components`，`run_time_names_component_signals_in_japanese_clbase0a`（Shift_JIS 和 EUC-JP，也在 Java 中），以及 `oo-components-mf` 编译后和在 Java 中。

#### 委托

Base 的 `setDelegate`，"Specify an object (aDelegate) that acts as the delegate for this object if the message is not understood"（clbase1x），以及 `removeDelegate`，"Remove any delegate for this object"（clbase1r），执行如下：

- 对象的类、Behavior 和 Base 都没有的消息，带着 `INVOKE` 的参数和 `RETURNING` 转给委托对象。这与 DelegateManager 的说明一致：它 "used internally by the class library"，决定 "whether a message should be forwarded on (delegated to) another object, when the original receiver has not understood the message"（cldelg00）。
- 委托对象可以是用 COBOL 编写的对象（此时它自己的 "doesNotUnderstand" 可能收到该消息），也可以是类库的对象。

因为没有页面说明而拒绝：

- 以 null 调用 `setDelegate`；
- 类自己有 "doesNotUnderstand" 的对象的委托；
- 发给 `SUPER` 的消息；
- 绕回到原对象的委托链；
- 对有委托的对象执行 `copy`。

#### becomes

Base 的 `becomes`，"Change references to this object to point to lnkObject and vice versa"（clbase04）：两个对象互换位置，于是指向其中一个的每个引用都指向另一个，连同它的数据和类。这个页面在 Server Express 2.0 和 4.0 SP2 中相同。

因为页面只说了这些，并且 "It is not advised to send this message to a class or to send a class as a parameter"，所以拒绝：

- 类对象；
- null 参数；
- 有委托、有依赖者或本身是依赖者、或 ExceptionManager 为其注册了处理程序的对象；
- 其中一个对象的方法正在执行时的 `becomes`，否则该方法的 SELF 和数据会在执行中改变。

#### 依赖者

继承 Dependent 的用 COBOL 编写的类。`Dependent is class "dependnt"` 是 "an abstract class"，其超类是 Base："To use the dependency mechanism, subclass Dependent"（cldepn00）。这些类拥有 Base 的方法和 Dependent 的方法。页面没有说明依赖者收到哪些参数，因此按 Personal COBOL for Windows 1.1 的 Dependent 源代码（dependnt.cbl，1996）执行：

- `addDependent` 把依赖者加入一次，并向它发送 Dependent 的方法 "addAssociate"，所以不继承 Dependent 的对象会使运行停止（cldepn01）；
- `changed` 和 `deleted` "Send the changed message to all the Dependents of this object"（cldepn02、cldepn04），带着它们自己的参数，所以没有同名方法的依赖者会把消息再转给它自己的依赖者；
- `removeDependent` 删除存在的那一个，`removeDependencies` 删除全部（cldepn07、cldepn06）；
- `finalize` "Cleans up the dependency links before finalizing this object"。

类对象不理解这些消息，因为 "The notification scheme only works for instances and not classes"（cldepn00）。

Dependent 的源程序在运行中时（如 `dependnt.cbl` 本身），它就是文件 `dependnt` 的类，执行的是它的方法；Base 与 `base.cbl` 也一样。解释器、编译后的程序和 Java 翻译都这样做（测试 `micro_focus_dependent_of_the_run_pcw`、`oo-dependent-source-mf`、cobaltite-java 的 `dependent_of_the_run_pcw`）。Base 与 `base.cbl` 依靠同一段代码，但只在解释器中用类库本身测试过（`class_library_classes_run_pcw`）。

Personal COBOL 1.1 类库中有五个类按原样运行，每个都有一个注明所依据页面的驱动程序：delegate、recurset、text、event 和 dependnt（cobaltite-interp 的测试 `class_library_classes_run_pcw`）。

- 它从 `reference/` 或 COBALTITE_PCW 指定的文件夹读取源程序；源程序不在仓库中，没有时输出 "Skipped"。
- 类库其余部分还遇到的问题见 [todo.md](../todo.md) 的 "Executing whole programs of the references"。

拒绝：

- 发给多个依赖者的 `changed` 和 `deleted`，它们按 IdentitySet 的顺序收到，没有页面说明这个顺序；
- 没有参数的 `changed` 和 `deleted`，依赖者会收到 null；
- 回到已经转发过它的对象的消息；
- `getDependents`，它返回 "a list of dependents"（cldepn05），没有页面说明是哪个类，dependnt.cbl 也没有这个方法；
- 对有依赖者或本身是依赖者的对象执行 `copy`。

继承 Dependent 的类库对象有同样的方法：集合（包括 CharacterArray 和 ByteArray，clcoll00、clarry00）以及 Callback 和 entryCallback（clentr00）；Filename 的超类是 Base（clflnm00），不是依赖者。对它们拒绝：

- 对象有依赖者或本身是依赖者时，Personal COBOL 1.1 类库源代码中会复制该对象的方法：
  - `copy` 和 `basicCopy`，base.cbl；
  - `do`、`select`、`collect`、`detect`、`reject` 等在副本上迭代的方法，sequence.cbl、bag.cbl、valueset.cbl 和 dictinry.cbl；
  - `asArray`（clcoll03）等发送 `withAll` 的转换，collectn.cbl；
  - OrderedCollection 和 SortedCollection 的 `copyWith` 与 `display`，dynarray.cbl；
- 会复制有依赖者的参数的方法（`addAll`（clcoll02）、`removeAll`、`withAll`、`addAllFirst` 和 `removeAllAssociations` 向它发送 `do` 之类，`resetValue` 向它发送 `copy`）；
- 含有这样元素的集合的 `deepCopy`（clcoll0g）。

浅复制（clbase03）与原对象共用依赖者和关联者的列表，副本的 `finalize` 会清空并销毁这些列表（dependnt.cbl），没有页面说明这一点。这些页面在 Server Express 2.0 和 4.0 SP2 中相同，这里的其他手册都没有讲到依赖者。

测试：`micro_focus_dependent`，以及编译和 Java 中的 `oo-dependent-library-mf`。

#### CharacterArray 和 ByteArray

CharacterArray（`CharacterArray is class "chararry"`，clchar00）和 ByteArray（`ByteArray is class "bytearry"`，clbyar00，它 "stores strings as objects"）的方法。二者都是 Array 的子类，它们的页面对这些方法说法相同。

创建：

- `withLengthValue` 和 `withByteLengthValue`，取数据项中指定字节数（clchar1f、clchar1h、clbyar1e、clbyar1g）；
- `withAll`，复制同类的另一个实例（clchar1d；Server Express 1.0 的 clbyar1c）；
- `withValue`，取以 null 结尾的字符串（clchar1g、clbyar1f）；
- `withSpaceOrNullTerminator`（clchar1i、clbyar1h）和 `fromBuffer`，取到最后一个既非空格也非 null 的字符为止（clchar0n、clbyar0m）；ByteArray 的这些页面在 Server Express 4.0 SP2 的副本中（amc.rocketsoftware.co.jp/manuals/SE40SP2），2.0 和 1.0 的副本中没有；
- `ofReferences` 引发异常（clchar15、clbyar14）；
- `new` 和 `withLength` 生成给定大小、"contents are undefined" 的实例（clchar14、clchar1e、clbyar13、clbyar1d）：在 `setValue`、`moveValue` 或 `resetValue` 给它字符之前，只执行这三个方法以及其大小、`containsCharacters`、`finalize` 和 `isClass`。

实例的方法：

- `display`，显示其字符（clchar0k）；
- `getValue`，放入至少同样长的数据项（clchar0p）；
- `getValueZ` 和 `asParameter`，后面加一个 null（clchar0r、clchar07）；
- `getValueWithSize`，至多为其大小（clchar0q）；
- `setValue`，读取 "the same number of bytes ... as the current size"（clchar19）；
- `moveValue`，截断或用空格补足到其大小（clchar12）；
- `resetValue`，它 "also resets the size"（clchar18）；
- `PIC X` 字符的 `atPut` 和放入这样一个字符的 `at`，超出 1 到大小的范围时引发异常（clchar0b、clarry01）；
- `sizeInBytes` 和 `size`（clchar1a、clseqn11）；
- `equal`，返回 1 或 0（clchar0l），以及 `equalsIgnoreCase`（clchar0m），限于 ASCII 字母；
- `containsCharacters`（clchar0h）；
- 只含数字时的 `asCOMP5`（clchar02）；
- 从其中某位置开始的 `indexOfSubCollection`（clchar13）；
- 生成新实例的 `concat`（与同类的另一个实例或 cobolpicx 的实例，clchar0f）、`concatZ`（clchar0g）、范围在其内的 `copyFromTo`（clchar0i）、限于 ASCII 的 `asLowercase` 和 `asUppercase`（clchar06、clchar0a）、去掉两端引号或撇号的 `asInternalFilename`（clchar05）、`trimBlanks`（clchar1c）、`reverse`（clseqn0x）、`asCharacterArray` 和 `asByteArray`（clchar01、clbyar01）；
- `asArrayOfSubStrings` 生成 Array，按不大于 x"20" 的字符切分（clchar1b），`asSeparateLines` 生成 OrderedCollection，按 x"0A" 切分（clchar09）；
- `asPicX`，返回按其长度克隆的 cobolpicx 的实例（clchar08），`asCOMP5Object`，把 `asCOMP5` 的结果放进 COBOLComp5 的实例（clchar03）；
- 一到八个十六进制数字的 `asHEX`，结果为 PIC 9(9) COMP-5（clchar04、clbyar04）；
- CharacterArray 的 `copy`，生成含相同字符的新对象，因为 chararry.cbl 调用 Base 的 `basicCopy`（clbase0d、clbase03），以及这个 `basicCopy`；
- Base 的 `finalize` 和 `isClass`。

页面没有说明之处，以 CharacterArray 的源代码，即 Personal COBOL for Windows 1.1（1996）的 chararry.cbl 为准：

- `compareTo`（-1、0 或 1）、`lessThan`、`greaterThan`、`lessThanOrEqual`、`greaterThanOrEqual`、`GreaterThanbyLengthValue` 和 `lessThanbyLengthValue`（clchar0e、clchar0z、clchar0s、clchar10、clchar0t、clchar0v、clchar11），其页面没有说明顺序，按字母数字项比较，较短者后补空格，对方可以是 CharacterArray、ByteArray 或 cobolpicx 的实例；`equal` 也这样比较，`equalsIgnoreCase` 和 `equalsIgnoreCasebyLengthValue`（clchar17，其页面文字中断）转成大写后比较；
- `hash`（clchar0x），从最后一个非空格字符向前，每次把已有的值乘 47 再加上该字符，计算途中超过 9 位时拒绝；
- `description`（clchar0j），用引号括起其字符；
- `isCompatible`（clchar0y），无论什么集合都返回 1；
- `withSpaceTerminator`（clchar1j），取到第一个空格为止，虽然其页面说的是 null；
- `ofValues`（clchar16），与 `new` 生成的相同；
- `growTo`（clchar0u），chararry.cbl 继承自 SequencedCollection（类 "sequence"），字符之后补 low-values，并返回接收者；
- `asSeparateLines` 不生成长度为 0 的行。

Personal COBOL 没有 ByteArray 的源代码；ByteArray 在 picx.cbl 做法相同之处按 chararry.cbl 执行，因为 "The CobolPicx class provides the same functionality as ByteArray"（clbyar00）：各比较、`equal`、`hash`、`asSeparateLines` 和 `growTo`；`isCompatible` 只限于 ByteArray。

类库的 "display" 不换行：集合的 "display" 通过向每个元素发送 "display" 把所有元素显示在 "between parentheses" 之中（17.4.1），而集合教程在 CharacterArray 的 "display" 之后有 `display " "`（7.1）。

##### 双字节环境中

按规则 `run.dbcs-environment`（见下文 DBCSCharacterArray），chararry.cbl 在 "if not isSBCSEnv" 时另有做法：

- `withValue`、`withSpaceTerminator` 和 `withSpaceOrNullTerminator` 把整个工作交给 DBCSCharacterArray（第 130、157、185 行）；
- `withByteLengthValue` 向它询问 "isDBCSStringByteLengthValue"（第 85 行），`atPut` 询问字符的 "charLengthInBytes"（第 773 行），`setValue` 询问 "isDBCSStringLengthValue"（第 487 行），`withLengthValue` 发送 `setValue`（第 64 行），`concat`、`asLowercase`、`asUppercase`、`asSeparateLines`、`trimBlanks`、`description` 和 `equalsIgnoreCasebyLengthValue` 也经由它发送（第 574、658、746、694 与 714、849、1077、438 行）。

按规则的取值：

- 取 `false` 时执行单字节的做法。
- 取 `true` 时这些都被拒绝，与 DBCSCharacterArray 相同。
- 取 `"system"` 时，把整个工作交给 DBCSCharacterArray 的方法被拒绝，因为没有页面说明它给出什么，其他方法只有在那里读取的字节都小于 x"80" 时才执行，否则拒绝并给出规则的名字。

`moveValue` 和 `concat` 还向参数询问 "containsDBCSCharacters"（第 1014、548 行），对 CharacterArray 或 cobolpicx 这是 Base 的方法，给出 false（base.cbl），与单字节环境相同：因此 `moveValue` 在每种取值下都执行，不分支的 `fromBuffer`、`withAll` 和 `copy` 也一样。ByteArray 没有源代码，不分支。解释器、编译程序和 Java 行为一致。

##### CharacterArray 和 ByteArray 被拒绝的方法

CharacterArray 和 ByteArray 的其他方法被拒绝，其中有：

- 在 `setValue`、`moveValue` 或 `resetValue` 给出字符之前，读取 `new`、`withLength` 或 `ofValues` 所生成实例内容的方法，因为内容未定义（clchar14、clchar1e、clbyar13、clbyar1d），而 chararry.cbl 用 "oopsnewindexedinstance" 和 "initialize" 生成它，两者都不设置内容；
- `getValueWithSizeAtPosition`，页面没有说明偏移从 0 还是从 1 算起（clchar0w、clbyar0v，Server Express 2.0 相同），chararry.cbl 也没有这个方法；
- `getAddress`（clchar0o、clbyar0n），因为类库对象的字符不在运行中指针所能指向的存储里；
- `charLengthInBytes`，哪些字符是双字节取决于代码页（clchar0c）；
- 其他内容的 `asHEX`（Server Express 2.0 和 4.0 SP2 相同，DBCSCharacterArray 的 cldbar06 也一样；chararry.cbl 没有 `asHEX`）；
- 计算途中超过 9 位、chararry.cbl 的 COMPUTE 放不下的 `hash`；
- 在取接收者之类的地方混用两个类，无论作为 `equal` 的参数还是在集合中；
- 读写超出数据项末尾的情况；
- 继承 CharacterArray 的类。

ByteArray 中 chararry.cbl 与 picx.cbl 不同或 picx.cbl 没有的方法：

- `description`（clbyar0i），chararry.cbl 给出接收者之类的实例，picx.cbl 给出 CharacterArray；
- 仅末尾空格不同、长度不同的字符串的 `equalsIgnoreCase` 和 `equalsIgnoreCasebyLengthValue`，chararry.cbl 为 true，picx.cbl 为 false；
- 名字与页面（clbyar1i）不一致的 `withSpaceTerminator`；
- `ofValues`（clbyar15）；
- 与其他类的 `isCompatible`；
- `copy` 和 `basicCopy`，因为没有 ByteArray 的源代码说明它是否有自己的 `copy`。

只有 Server Express 4.0 SP2 副本才有、chararry.cbl 没有的方法：

- `getDBCSClass` 和 `getSBCSClass`，"the class used for dbcs environments"（clchar1k 至 clchar1n），以及 `asDBKatakana`、`asDoubleByte`、`asHiragana`、`asSBKatakana` 和 `asSingleByte`（clchar1o 至 clchar1s），因为没有页面说明什么使运行成为双字节环境，与 dbcspicx 和 DBCSCharacterArray 相同；
- `AsUnicode`，页面没有说明编码和类（clchar1t）；
- `fromResource`、`ToOEM` 和 `ToOEMInLine`，涉及系统的资源和 OEM 字符集（clchar1u、clchar1w、clchar1x）；
- `initializeClassExtension`，其页面放的是其他方法的文字（clchar1v）。

这些方法在 Server Express 2.0 和 4.0 SP2 中的页面已于 2026-12-17 重读，没有更多信息；这里也没有其他书用到它们。Personal COBOL for Windows 1.1 有 CharacterArray 的源代码，但没有 ByteArray、Filename 和 DBCSCharacterArray 的（后者只有编译过的 DBCSARRY.GNT）。

#### DBCSCharacterArray

DBCSCharacterArray 按规则 `run.dbcs-environment` 被拒绝，该规则说明运行是否处于双字节环境。什么使一次运行成为双字节环境，类库参考（`isDBCSEnvironment`，clbase14）和语言参考的 DBCS 章节（lhdbcs01、lhedbc01，讲的是编译器指令）都没有说明：

- Personal COBOL for Windows 1.1 的 Base 源代码把它取作 CBL_GET_OS_INFO 给出的 DBCS 支持的第 0 位（base.cbl），在 UNIX 上区域设置则是 LANG 及其代码页（cyaenv）。
- 1996 年的 chararry.cbl 和 picx.cbl 读取 EXTERNAL 数据项 dbcsEnvironmentStatus，而这些源代码中没有哪个设置它。

规则的取值：

- 各方言取 `"system"`：这时 `isDBCSEnvironment` 和 DBCSCharacterArray 被拒绝，并给出规则的名字。
- 取 `false` 时，`isDBCSEnvironment` 返回 0，DBCSCharacterArray 被拒绝："It is illegal to create instances of DBCSCharacterArray in a single-byte environment"（cldbar00），而没有页面说明之后怎样。
- 取 `true` 时，它返回 1，DBCSCharacterArray 同样被拒绝，因为页面没有说清它做什么：
  - 哪些字节构成 1 字节或 2 字节的字符（`charLengthInBytes`，cldbar0l；`atAndByteLength`，cldbar0i）取决于区域设置的字符集，例如日语的 Shift-JIS 或 EUC（cyswit、lhedbc01），或中文和韩文的字符集（gsfeat），类库的页面没有指明是哪一个；
  - `at` 和 `atAndByteLength` 在 GROUP 中给出字符（cldbar0g、cldbar0i），没有页面说明它的大小，也没有说明 1 字节的字符放在其中哪里；
  - EUC 有 3 字节的字符，"1 或 2 字节"（cldbar0l）没有包括它；
  - `asUppercase` 和 `asLowercase`（cldbar0e、cldbar09）没有说明 2 字节的字母是否转换。

Personal COBOL 1.1 没有 DBCSCharacterArray 的源代码（它的类库中与环境有关的是 base.cbl 和 guibase.cbl，另有调用 DBCSCharacterArray 的 chararry.cbl 和 picx.cbl），Server Express 2.2、5.0 和 5.1 的页面也相同（amc 网站上的 SE22、SE50、SE51）；这里的 Net Express 手册没有类库的页面，amc 的手册则从 Server Express 开始。解释器、编译程序和 Java 行为一致。

#### Filename

Filename（`Filename is class "filename"`，Server Express 4.0 SP2 副本的 clflnm00），即 "an operating system filename"，执行如下。

生成实例：

- `withValue`，取以 null 结尾的字符串（clflnm13）；
- `withName`，取 CharacterArray（clflnm12）；
- `withLengthValue`，取数据项的相应字节数（clflnm11）；
- `withBufferLengthValue`，去掉末尾空格（clflnm14）。

实例的方法：

- `getValue`，把名字放进至少同样长的数据项（clflnm0l）；
- `getValueZ` 和 `asParameter`，后面加 null（clflnm0m、clflnm04）；
- `size` 和 `sizeInBytes`，名字的长度，PIC 9(9) COMP-5（clflnm0y、clflnm0z）；
- `copy`（clflnm09）；
- 与另一个 Filename 的 `equal` 和 `equalsIgnoreCase`，与 CharacterArray 相同（clflnm0a、clflnm0b）；
- `asExternalFilename`，用引号括起名字的 CharacterArray（clflnm02）；
- `containsCharacters`，1（clflnm08）；
- `exists`、`IsDirectory` 和 `sizeOfFile`，按原样取该名字的文件，不存在时为 0（clflnm0c、clflnm0n、clflnm10）；
- `setPathZ`、`setBasenameZ` 和 `setExtensionZ`，限于其示例那样的名字，即 c:\dos\fred.txt 这种路径以 "\" 结尾、其后有一个点的名字（clflnm0x、clflnm0t、clflnm0v），以及用 CharacterArray 做同样事情的 `setPath`、`setBasename` 和 `setExtension`，CharacterArray 是 `withName` 作为名字接受的对象的类（clflnm0w、clflnm0s、clflnm0u、clflnm12）；
- Base 的 `finalize`（clflnm0g）和 `isClass`。

拒绝（clflnmzz）：

- `basename`、`extension`、`path` 和 `filenameWithOutDir`，其页面没有说明返回对象的类，是 CharacterArray 还是 Filename（路径也是一种 Filename）（clflnm05、clflnm0e、clflnm0r、clflnm0f）；
- 参数不是 CharacterArray 而是其他类对象的 `setBasename`、`setExtension` 和 `setPath`；
- 设置其他形式名字之部分的方法；
- `fullfilename`，其页面写的是 `basename` 的返回值（clflnm0j）；
- `AppendDir`，其示例把 c:\windows\tmp 放在原来 c:\dos 的位置（clflnm01）；
- `expandWildcards`、`findFirst` 和 `findNext`，页面没有说明有哪些通配符以及文件的顺序（clflnm0d、clflnm0h、clflnm0i）；
- `containsDBCSCharacters`，其页面写的是 `containsCharacters` 的作用（clflnm07）；
- `IsHidden`、`IsReadOnly` 和 `IsSystemFile`，页面没有说明系统中哪些文件属于此类（clflnm0o、clflnm0p、clflnm0q）；
- `asInternalFilename`，"Return the internal filename"（clflnm03）；
- `getAddress`，在 OBJECT 中返回地址（clflnm0k）；
- 对目录或超过 999999999 字节的文件的 `sizeOfFile`；
- 集合中的 Filename。

Server Express 2.0 有同样的页面，只是没有 `withLengthValue` 和 `withName` 的页面；Server Express 2.2、5.0 和 5.1 的页面一字不差（检索记录见 [evidence.md](evidence.md#mf-oo-filename)）：2.2 和 5.0 的类概要（clflnm00）把 `basename`、`extension`、`path`、`filenameWithOutDir` 和 `fullfilename` 返回的东西叫 "lnkPath"，但没有说明它的类。Personal COBOL for Windows 1.1 没有 Filename 的源代码；它的 Base 的 `containsDBCSCharacters` 返回 false（base.cbl），这不能说明 Filename 的（它有自己的页面）返回什么。这里的 Visual COBOL 和 Enterprise Developer 的书中没有类库，也没有书用到 Filename。

#### event 类

event（`event is class "event"`，Server Express 4.0 SP2 副本的 clevnt00），它 "contains information about an event raised by an object"：

- `withObjectEventId`，即 "Create a new event object for lnkObject and lnkEventId"（clevnt05），取一个可以为 null 的对象引用和一个 PIC 9(9) COMP-5 项；
- 实例的 `getId`（clevnt02）和 `setId`（clevnt04），用 PIC 9(9) COMP-5；
- `getObject`，即 "the object that received the event"（clevnt03），也就是生成它时给的那个对象；
- Base 的 `finalize` 和 `isClass`。

拒绝：

- Base 的 `new`，因为没有页面说明这样的 event 有哪个对象和 id；
- 发送事件的 Base 的 `dispatchEvent` 和 `setEventTo` 不执行。

#### 字典

Dictionary（`dictionary is class "dictinry"`，cldict00）的 "ofValues"，以 Association 类本身（`Association is class "associtn"`，classn00）为模板，键和数据都是对象（7.3）：

- `atPut`、`at`、`atOrNil`、`includesKey`、`removeKey`、对数据的 `includes` 和 `occurrencesOf`、`size`（clbagg0d）、`isEmpty`（clcoll0s）和 `finalize`；
- 键和数据像集合那样用 "equal" 比较（7.1）：Base 的（比较对象引用）、NilObject 的以及 CharacterArray 的；
- 对没有的键执行 `at` 和 `removeKey` 会引发异常，由于没有登记处理程序，运行结束（20.2.6）。

IdentityDictionary（`identitydictionary is class "idictnry"`，clidic00）的 "ofValues"，以 Association 为模板，与上面的 Dictionary 相同，只是查找键时 "only if the dictionary contained the same object reference"。键为固有数据时按字节比较，`includes` 和 `occurrencesOf` 按 "equal" 比较数据，这在页面没有说明之处依据 Personal COBOL for Windows 1.1 的类库源代码（idictnry.cbl、dictinry.cbl，1996）。

##### "ofAssociations" 的字典

Dictionary 或 IdentityDictionary 的 "ofAssociations"，它 "will actually store instances of assocTemplate"（cldict0r）："the actual dictionary only stores the object handles to the associations"（opfwcl），所以对其中某个 association 用 `setData` 存入的数据，就是 `at` 返回的数据。

- 对其模板的实例执行 `add`："If the dictionary already contains this association then it is not added"（cldict01）；
- `atPut`，把数据存入该键的 association，或者新建一个 association（cldict07）；
- `associationAt`（cldict02），对它持有的 association 执行 `includesAssociation` 和 `removeAssociation`（cldict0p、cldict0y）；
- 与 "ofValues" 的 Dictionary 相同的 `at`、`atOrNil`、`includesKey`、`removeKey`、`size` 和 `isEmpty`；
- `finalize`，它先销毁这些 association（cldict0h），但不销毁其键和数据（clcoll0n）。

Personal COBOL 1.1 的 dictinry.cbl 用 "equal" 查找 association，association 的 "equal" 来自 Intrinsic，比较的是键（intrnsic.cbl、associtn.cbl）：

- 所以与已持有的 association 键相同的另一个 association 不会被加入，算作已包含，对它执行 `removeAssociation` 会移除已持有的那个；
- 对不持有其键的 association 执行 `removeAssociation` 会引发异常 12，"The element searched for does not exist"（oocobol.err）；
- `includes` 和 `occurrencesOf` 查找的是数据。

因为没有页面说明而拒绝：其他模板的实例。

##### 两种字典的方法

两种 Dictionary 和 IdentityDictionary 的方法，依据页面，页面没有说明之处依据 dictinry.cbl：

- 对只持有一次的数据执行 `keyAtData`，对对象执行 `keyAtDataByIdentity`（cldict0k、cldict0o），对不持有的数据引发异常；
- 对固有数据的字典中没有的键执行 `atOrNil` 返回 low-values（cldict06）；
- `keys`，与字典大小相同、由键组成的 ValueSet（cldict0l）；
- 只有一个条目或没有条目的字典的 `data` 和 `associations`，以及各条目数据全都相同时的 `data`，返回 OrderedCollection（cldict0c、cldict03；对有一个条目的 "ofValues" 字典拒绝 `associations`，因为 dictinry.cbl 以 association 的模板生成值）；
- 只有一个条目或没有条目、或各条目显示的内容全都相同的字典的 `display` 和 `displayKeysAndData`（clcoll0i、clcoll0j）：照 collectn.cbl 和 dictinry.cbl，先显示 "("，再对每个条目显示数据，或键、"->" 和数据，各由其 `display` 显示（CharacterArray、ByteArray 和 cobolpicx 数据显示其字符，null 显示 "nil"，clnill05），后跟一个空格，最后显示 ")"，不换行；
- `copy` 和 `basicCopy`，浅复制（cldict0a、cldict08）；
- `deepCopy`，键和数据对的浅复制，对 "ofAssociations" 则是每个 association 的 copy（cldict0d、collectn.cbl）；
- `copyEmptyWithSize`（cldict0b）；
- `grow`（cldict14）；
- 深度为 1 或以上的 `deepFinalizeWithDepth`，先 finalize 各 association 或为对象的键和数据，再 finalize 字典（cldict0g、clcoll0m）；
- 以另一个 "ofAssociations" 的 Dictionary 的 association 执行 `removeAllAssociations`（cldict10），对另一种 Dictionary 引发异常 10，"Collections are incompatible"；
- `ofValuesAuto` 和 `ofAssociationsAuto`，以键和数据的模板生成 association 模板（cldict0v、cldict0s）。

`remove`、`ofReferences` 和 `withAll` 引发异常 16，"Class should not implement this method"（cldict0x、cldict0t、cldict13、base.cbl）。

##### 字典的迭代器

Dictionary 和 IdentityDictionary 的迭代器方法，限于只有一个条目或没有条目的字典，照 Personal COBOL 1.1 的 dictinry.cbl：

- `do` 和 `doWithOutCopy` 传数据（cldict0e、cldict0f），`keysdo` 传键（cldict0n），`keysAndDatado` 先传键再传数据（cldict0m）；各为对象引用，或其模板的数据。
- `select` 和 `reject` 返回同类的新字典，含保留的条目（cldict11、cldict0w）；"ofAssociations" 的字典保留的是同一些 association。
- `associationsDo` 和 `associationsDoWithOutCopy` 传 "ofAssociations" 字典的 association（cldict04、cldict12）。

多于一个条目且各条目数据全都相同时，也执行 `do` 和 `doWithOutCopy`；方法对所有条目返回相同值时，也执行 `select` 和 `reject`：它们传出和返回的内容看不出任何顺序。解释器、编译程序和 Java 行为一致。

拒绝：

- 其他多于一个条目的情况：Dictionary 是 ValueSet，它 "stores non-ordered elements"（cldict00、clvalu00），没有页面说明按什么顺序传条目（dictinry.cbl 按键的哈希表的顺序传，见下）。
- 方法对部分条目返回 1、但不是对全部条目返回 1 的 `select` 和 `reject`，在向每个条目发送之后拒绝：新字典持有哪些条目取决于该顺序。
- 有条目的 "ofValues" 字典的 `associationsDo` 和 `associationsDoWithOutCopy`：它不持有 Association 的实例，dictinry.cbl 按存放的样子传键和数据。
- `reverseDo`、`collect`、`detect` 等从 ValueSet 继承的迭代器：dictinry.cbl 没有它们，而它们会按存放的样子传条目。

测试：`micro_focus_iterators_of_dictionaries` 和 `micro_focus_order_of_dictionaries`，以及编译后和 Java 中的 `oo-dictiter-mf` 和 `oo-dictionary-order-mf`。

##### 键的位置

Dictionary 的键的位置，以及有用 COBOL 编写的 "equal" 和 "hash" 的键，页面没有说明之处依据 Personal COBOL 1.1 的 dictinry.cbl 和 valueset.cbl：

- Dictionary 的位置数等于创建时的大小（cldict0u、cldict0r）。
- `findKey` 向键发 "hash"（clbase0x），从它除以容量的余数处开始，向每个位置上的键发 "equal"（clbase0t），参数是要找的键，直到某个返回 1 或遇到空位置。
- `atPut` 和 `add` 在容量的十分之七不大于其大小时先扩大到 (容量 + 5) × 2 个位置，并按位置的顺序重新加入各项，再次发 "hash"，并向所加入的键（"ofValues"，经 Association 的 "equalbyLengthValue"）或位置上的键（"ofAssociations"，经 Intrinsic 的 "equal"）发 "equal"。
- `removeKey` 和 `removeAssociation` 把其后的各项重新放回它们的位置（fixCollisionsFrom），同样发 "hash" 和 "equal"。
- `grow`（cldict14）也重新加入，"ofAssociations" 的 `deepCopy` 把副本加入容量等于其大小的字典。
- 内部数据的键使用其类的哈希。IdentityDictionary 两者都不发（idictnry.cbl）。
- 解释器、编译后的程序和 Java 都调用这些方法，"equal" 以 PIC X COMP-5 返回 1 或 0，"hash" 返回 PIC S9(9) COMP-5。
- 对 Dictionary "ofAssociations" 持有的 association 执行 `setkey` 和 `setValue`（classn0r、classn0s）会把新键放入其中，association 留在原位置，`findKey` 只有从该位置或其前面开始时才能凭新键找到它（associtn.cbl）。

因为没有页面说明而拒绝：

- 有自己的 "equal" 但使用 Base 的 "hash"（即对象句柄）的键；
- 在键没有 COBOL "hash" 的字典中加入有 COBOL "hash" 的键，或者反过来，因为它们的位置取决于不保留的类库哈希；
- 负的哈希；
- 在重新放置时说所持有的两个键相等的 "equal"；
- association 的位置或新键的哈希未知时的 `setkey` 和 `setValue`，以及 IdentityDictionary 的，其对象句柄的哈希不保留；
- 键有这种方法的字典的 `select`、`reject` 和 `collect`。

##### 条目的顺序

Dictionary 的：在条目顺序能被看出时依赖该顺序的方法被拒绝，因为没有页面说明这个顺序。Personal COBOL 1.1 的 dictinry.cbl 按键的哈希表排列，但 Dictionary 是 ValueSet，它 "stores non-ordered elements"（cldict00、clvalu00），且 "In non-indexed collections, elements are not stored in a defined order"（opfwcl），所以没有可以依赖的顺序。为寻找顺序或不依赖顺序的用法查过该类的页面和面向对象编程指南；检索记录见 [evidence.md](evidence.md#mf-oo-dictionary-order)。

因此拒绝：

- 各条目显示内容不全相同时的 `display` 和 `displayKeysAndData`；
- 多于一个条目时传键或 association 的迭代器，以及所传数据不全相同的迭代器（见上）；
- 多于一个条目且数据不全相同时的 `data`，以及多于一个条目时的 `associations`；
- 对持有多于一次的数据执行 `keyAtData`，因为 "the first occurrence"（cldict0k）是该顺序中的第一个，而各条目的键从不相同；
- 字典对自身执行 `removeAllAssociations`。

Dictionary 还拒绝：

- 键或数据不是 CharacterArray、ByteArray、cobolpicx 数据或 null 时的 `display` 和 `displayKeysAndData`；
- 两个模板相同的 "ofValues" 字典之间的 `removeAllAssociations`，因为它们是否兼容取决于生成它们的 Association 类；
- 深度为 0，或深度为 2 或以上且有元素是集合时的 `deepFinalizeWithDepth`；
- 其类自己定义了 "equal" 或 "hash" 的数据：只有键的位置会发送这样的方法（见上），数据的比较拒绝它们；其他集合会发送 "equal"（[Collection 的方法](#collection-的方法)）；
- CharacterArray 与其他类的对象的比较。

#### SystemDictionary、SymbolTable 和 CobolComp5Association

SystemDictionary（`systemDictionary is class "systemd"`，clsyst00），它 "Enables you to store objects associated with 32 character keys"：

- 对 32 个字符的键执行 `at`、`atPut`、`removeKey`，对以 null 结尾的键执行 `atz`、`atzPut`、`removeKeyz`，Personal COBOL 1.1 的 systemd.cbl 用空格填充这种键（clsyst01 至 clsyst08）；
- `new` 引发异常 16（clsyst06）。

拒绝：

- 以 "MFCL" 开头的键，"all class library keys" 都以它开头，而这里类库不保存自己的键；
- 33 个字符内没有 null 的键，它超过 "a maximum of 32 bytes"；
- 空的以 null 结尾的键，对此 systemd.cbl 会移动长度为零的引用修改。

SymbolTable（`SymbolTable is class "symbtab"`，clsymb00）：`new`（clsymb04），对 "a null-terminated string which can be up to 32 characters long" 的键执行 `atPut` 和 `atOrNil`（clsymb02、clsymb01），`size`、`isEmpty` 和 `finalize`。拒绝：

- 以空格结尾的键，因为页面没有说明它是否就是去掉空格的键；
- 其他方法，页面没有说明它们对这种键做什么，Server Express 2.0、4.0 SP2 和 5.1 都一样，Personal COBOL 1.1 也没有其文件 symbtab.cbl 的源代码。

CobolComp5Association（`CobolComp5Association is class "compasoc"`，clcmpa00），它 "maps pic x(4) comp-5 items to object references"：作为键为 COBOLComp5、数据为对象的 Association 克隆，与 Personal COBOL 1.1 的 compasoc.cbl 的做法相同。

#### Bag 和集合

Bag（`Bag is class "bag"`，clbagg00）的 "ofReferences"，即 "a collection which stores non-ordered elements"，如上用 "equal" 比较：`add`、`addwithOccurrences`、`includes`、`occurrencesOf`、对已有元素的 `remove`、`size`、`isEmpty`、`isIndexed`（0）和 `finalize`。

Bag 的以下内容被拒绝：对没有的元素执行 `remove`，页面没有说明；以及 null 元素。它的 `copy`（clbagg04）和迭代器（clbagg05）会执行，见 [Collection 的方法](#collection-的方法) 和 [集合的迭代器](#集合的迭代器)。

ValueSet（`ValueSet is class "valueset"`，clvalu00）的 "ofReferences"，其中 "Duplicates are not allowed"，如上用 "equal" 比较；以及 IdentitySet（`IdentitySet is class "iset"`，cliset00），它 "compares object references instead of values"：

- `add`、`includes`、`occurrencesOf`（1 或 0，clvalu0b）、不带 `RETURNING` 的 `remove`（没有该元素时引发异常，clvalu0f）、`size`、`hash`（即大小，clcoll0o）、`isEmpty`、`capacity`、`grow`、`copy`（浅复制，clvalu05）、以 Bag、Array、OrderedCollection 或集合为参数的 `concat` 和 `minus`（clvalu04、clvalu0a）以及 `finalize`；
- "equal" 只发给 "findElement" 从 hash 的位置起探查到的位置中的元素（见下）；
- 与已有元素相等的元素不会被加入，`concat` 也一样："If you attempt to add a duplicate element, it is ignored"（Server Express 1.0 的 clvalu01；2.0 的副本缺少 ValueSet 的 `add`、`do` 和 `includes` 页面）。教程既说它 "will cause an exception"，又说它 "will not be added a second time"（opcolu），以类页面为准。

拒绝：

- `remove` 没有列出返回参数，却说它返回该元素，所以带 `RETURNING` 会被拒绝；
- 以比较方式不同的集合为参数的 `minus` 也会被拒绝，因为没有页面说明用哪种比较。

ValueSet 和 Bag 像 valueset.cbl 和 bag.cbl 那样按位置查找元素，所以带有用 COBOL 写的 "equal" 和 "hash" 的元素会被执行（测试 `micro_focus_collections_send_equal`）：

- ValueSet 向要找的元素发送 "hash"，从它除以容量的余数处开始，并向每个位置的元素发送 "equal"，直到有一个返回 true 或遇到空位置（valueset.cbl 的 "findElement"）；
- `add` 在容量的十分之七不大于其大小时先扩大到 (容量 + 5) × 2 个位置，按位置顺序重新加入各元素；`grow` 也一样，之后 `capacity` 返回新的大小；
- `remove` 清空该位置，其后的元素重新放到各自的位置（"fixCollisionsFrom"）；
- Bag 保存一个由元素及其计数构成的 Dictionary（bag.cbl），所以 `add`、`occurrencesOf` 和 `remove` 在其中查找元素；bag.cbl 先问 "includesKey" 再问 "associationAt" 或 "at" 的地方查找两次。

自己定义了 "equal" 但 "hash" 是 Base 的（对象句柄）的元素会被拒绝，因为没有页面说明它的位置。IdentitySet 比较对象引用，两者都不发送。

#### Array 和 OrderedCollection

Array（`Array is class "array"`，clarry00）的 "ofReferences"，即 "an indexed collection of objects"，其下标 "range in value between 1 and the size of the array"：

- `atPut` 和 `at`，超出范围时引发异常（clarry01、clarry02）；
- `first` 和 `last`（clseqn0g、clseqn0o），`size`、`includes`、`occurrencesOf`（clseqn0r）；
- 不带 `RETURNING` 的 `growTo`（clseqn0k）；
- 引发异常的 `add`（clarrd01）；
- `finalize`。

`atPut` 没有存入的元素存放什么，没有页面说明，所以使用它会被拒绝。

OrderedCollection（`OrderedCollection is class "ordrdcll"`，clordc00）的 "ofReferences"，按 `add`、`addFirst`、`addLast`、`addAfter`、`addBefore`、`addAfterIndex` 和 `addBeforeIndex` 的顺序存放：

- `at`，对已加入的元素的 `atPut`（7.1），`after`、`before`、`first`、`last`；
- `remove`、`removeAtIndex`、`removeFirst`、`removeLast`；
- `size`，在尚未增长时的 `capacity` 和 `clear`（没有页面说明它增长多少）；
- `includes`、`occurrencesOf`、`isEmpty` 和 `finalize`（cldyar、clseqn）。

页面所说的异常会结束运行，因为没有登记异常处理程序（20.2.6）。集合作为另一个集合的元素时会被拒绝，因为它的 "equal" 比较其元素（clseqn0d）。

Array 和 OrderedCollection 的，以及 SortedCollection 中保持其顺序的：

- 两个下标之间的 `firstIndexOf`、`lastIndexOf` 和 `firstIndexOfIdentity`，元素不在时返回 0（clseqn0h、clseqn0p、clseqn0i）；
- `isatIdentity`（clseqn0m）；
- 从某个下标起的 `indexOfSubCollection`，Array、OrderedCollection 或 SortedCollection 不在其中时返回 0（clseqn0q）；
- OrderedCollection 的 `isat`（cldyar0i）；
- Array 和 OrderedCollection 的 `atAllPut`（clseqn01）和两个下标之间的 `replaceAll`（clseqn0w）；
- OrderedCollection 的 `addAllFirst` 和 `addAllLast`，加入 Array、OrderedCollection 或 SortedCollection 的元素（clordc03、clordc04），以及 `addSubCollectionFirst` 和 `addSubCollectionLast`，加入其中的一部分，对其他对象引发异常（clordc0a、clordc0b）。

因为页面没有说明而拒绝：

- 越界或顺序相反的下标；
- 空的子集合；
- 没有顺序的集合的元素；
- "ofValues" 元素的按同一性比较。

OrderedCollection 和 SortedCollection 的 `removeFirstandFinalize` 和 `removeLastandFinalize`，"Remove and destroy the first aNumber of elements. Raise an exception if there are fewer than aNumber of elements"（cldyar0r），后者是 "the last"（cldyar0s；Server Express 2.0 和 4.0 SP2 相同）。页面没有说明如何销毁；按 Personal COBOL for Windows 1.1（1996）的 dynarray.cbl 的做法：

- "ofReferences" 集合的每个元素从第一个或最后一个起依次收到 "finalize"：执行它自己用 COBOL 编写的、不带参数的方法，没有时执行 Base 的方法，即销毁它，类库的对象也这样销毁；
- "ofValues" 集合的元素不收到 "finalize"。

拒绝：

- 向类对象发送 "finalize"，因为没有页面说明此时会怎样；
- 在元素收到 "finalize" 期间向该集合发送消息，因为这里一开始就移除了全部元素，而 dynarray.cbl 在每个元素的 "finalize" 之后才移除它。

##### 同 species 的新集合

Array、OrderedCollection 和 SortedCollection 中生成同 species 新集合的方法，新集合是 Array 或 OrderedCollection，因为 "Return OrderedCollection as the species of SortedCollections"（clsrtd0d）：

- `copyFromTo`（clseqn05、cldyar0c）、`copyReplace`（clseqn06、cldyar0d）、`copyReplaceAll`（clseqn07、cldyar0e）、`copyWith`（clseqn08、cldyar0f）、`copyWithOut`（clseqn09、cldyar0g）、`reverse`（clseqn0x、cldyar0q）；
- Array 和 OrderedCollection 的 `insertAllAfter`（clseqn0l、clordc0c）、`concat`（clseqn04）、`copyEmpty` 和 `copyEmptyWithSize`（clcoll0e、clcoll0f）；
- 修改集合本身的 `replaceSubCollection`（clseqn0z）。

页面没有说明之处，按 Personal COBOL for Windows 1.1（1996）的类库执行：

- `concat` 生成参数所属 species 的集合，并向参数发送 `insertAllAfter`（sequence.cbl），所以参数是 SortedCollection 时引发 clsrtd08 的异常；
- Array 的 `copyReplaceAll` 从上一处出现之后查找下一处（sequence.cbl）；
- 新 OrderedCollection 的容量与 dynarray.cbl 给出的相同，`copyReplaceAll` 时是原集合大小的两倍；
- 从 fromSource 起的元素少于两个下标之间的个数时，`replaceSubCollection` 引发异常 4 "Size of the replacement collection does not match size indicated by indices"（sequence.cbl、oocobol.err），对 SortedCollection 则引发 `atPut` 的异常（clsrtd05）；
- SortedCollection 的 `copyWith` 发送 `copy`（保留排序方法），再向副本发送 `add`（dynarray.cbl），所以副本是 SortedCollection，元素位于 `add` 放置的位置（srtdclln.cbl），其间可能调用用 COBOL 编写的排序方法。

拒绝：

- OrderedCollection 的 `copyReplaceAll` 中互相重叠的出现，dynarray.cbl 从上一处的下一个位置开始查找；
- 要替换的集合为空；
- 下标越界或顺序颠倒；
- 以无序集合作参数。

测试：`micro_focus_copies_of_sequenced_collections`、`micro_focus_sorted_collection`，以及编译和 Java 中的 `oo-sorted-mf`。

#### SortedCollection

SortedCollection（`sortedcollection is class "srtdclln"`，Server Express 4.0 SP2 的 clsrtd00）的 "ofReferences" 和 "ofValues"：`add`、`addAll`、`addNoSort` 和 `reSort` 按排序方法的顺序存放元素（clsrtd01 到 clsrtd03、clsrtd0a）。

- 默认向对象元素发送 "lessThanOrEqual"：可以是用 COBOL 编写的方法，因为 "There is no default method for this in Base"（opfwcl），也可以是 CharacterArray 或 ByteArray 的该方法（clchar10、clbyar0z）。
- `setSortMethod` 指定一个用 COBOL 编写的对象的方法，它接收两个元素，第一个在前时返回 1，否则返回 0，类型为 PIC X COMP-5（clsrtd0c、opfwcl、rhclex05）。
- 这些方法都从 INVOKE 进入，返回后 INVOKE 继续执行，与类初始化之后相同。
- "ofValues" 的元素按模板的 "lessThanOrEqualByLengthValue" 比较：COBOLComp5 和 cobolcompx 按无符号二进制数（clintr0g），SignedCobolComp5 按有符号数（clscm506），cobolpicx 按 COBOL 比较字符的方式（picx.cbl）。

比较哪些元素、按什么顺序比较、相等元素放在哪里，页面都没有说明（2026-12-17 在本地手册和网上查过：Object COBOL 4.1、Server Express 2.0 和 REUZE 6.0d 的 opfwcl 只说 "duplicates allowed"）；按 Personal COBOL for Windows 1.1（1996）的 srtdclln.cbl 执行：

- `add` 用二分法查找位置，把元素放在排序方法排在它前面的那些元素之后（"indexForInserting"），所以按 "lessThanOrEqual" 时放在相等元素之后；
- `addAll` 先把元素加在末尾，`reSort` 和 `setSortMethod` 不动现有元素，然后都用它的快速排序（"sort"）对全部元素排序，因此 `setSortMethod` 也会重新排序已有的元素；
- `withAllandSortMethod`（clsrtd0e）按 aCollection 的模板和大小创建集合，再发送 `setSortMethod` 和 `addAll`；
- SortedCollection、OrderedCollection、Array、Bag、ValueSet 和 IdentitySet 的 `withAll`："Creates a new instance of a collection with the same members as aCollection"（clcoll14、clarrd03），按 aCollection 的模板和大小创建集合，再像 `addAll` 那样加入其元素（collectn.cbl），Array 则逐个依次放入（arrayed.cbl）。

测试：`micro_focus_sorted_collection_by_its_source`，以及编译后和在 Java 中运行的 `oo-sorted-mf`。

`atPut` 和 `insertAllAfter` 引发异常（clsrtd05、clsrtd08）；保持顺序的 OrderedCollection 方法与上面相同。SortedCollection 还有 `atAllPut`（clsrtd04），之后其元素全部相等，因而仍然有序；以及 `finalize`（clsrtd07），与其他集合的一样销毁它。

拒绝：

- "ofValues" 集合的 `setSortMethod` 和 `withAllandSortMethod`（该方法接收对象引用）；
- 用 Bag、ValueSet 或 IdentitySet 对 Array 或 OrderedCollection 执行 `withAll`，因为没有页面说明它们的顺序；
- `setSortEntry`，它的页面提到一个它没有的参数；
- `addNoSort` 之后、`reSort` 之前的其他方法，这 "has undefined behavior"（clsrtd03）；
- 在集合排序期间发给它的消息；
- SortedCollection 的 `replaceAll`（clsrtd09），因为页面没有说明是否把新元素放到排序方法所定的位置。

#### Collection 的方法

Bag、ValueSet、IdentitySet、Array、OrderedCollection 和 SortedCollection 继承的 Collection 方法：

- `asBag`、`asValueSet` 和 `asIdentitySet`（clcoll04、clcoll08、clcoll05），`asArray` 和 `asOrderedCollection`（clcoll03、clcoll12），对 Bag、ValueSet 或 IdentitySet 只在有一个元素或没有元素时执行，因为没有页面说明其顺序（Personal COBOL 1.1 的 dependnt.cbl 对其依赖者这样调用；测试 `micro_focus_unordered_with_one_element_or_none_pcw`、`oo-unordered-one-mf`）；
- 按模板判断的 `isCompatible`（clcoll0r）；
- 对每个元素发送 `add` 或 `remove` 的 `addAll` 和 `removeAll`（clcoll02、clcoll0y、cldyar02），所以 Array 引发 clarrd01 和 clseqn0v 的异常；
- `indexOf`（没有该元素时为 0，clcoll0q）；
- `isIndexed`（除 Bag 外都为真，clcoll0t、clbagg08）；
- cobolpicx 集合的 `containsCharacters`（clcoll0c）；
- `display`（"("、每个元素加一个空格、")"，clcoll0i）；
- `AsSeparatedString` 和 `As0ASeparatedString`（clcoll06、clcoll0z）；
- Array 和 Bag 的 `capacity`，即其大小（clcoll09）；
- 另有 Bag 的 `copy`（clbagg04），OrderedCollection 的 `atNoGC`，与 `at` 相同（cldyar05），以及 Array 的 `grow`（变为其大小加 10 的两倍，clseqn0j）和引发异常的 `remove`（clseqn0v）。

页面没有说明之处，按 Personal COBOL for Windows 1.1 的 collectn.cbl、sequence.cbl 和 bag.cbl 执行。

方法以 PIC S9(9) COMP-5 返回的数（如 `size`），在不小于零时也可放入 4 字节无符号二进制项（如 dependnt.cbl 的 `pic x(4) comp-5`）：RETURNING 之后的项就是方法放置结果的地方，与被调用的程序一样（HRLHLHOOXT07），字节相同。解释器、编译后的程序和 Java 都如此（测试 `micro_focus_unordered_with_one_element_or_none_pcw`、`oo-unordered-one-mf`）。小于零时拒绝：那时这些字节在该项中是另一个数，没有页面说方法返回它。

集合把 "equal" 发给它持有的元素，参数是传给它的那个；用 COBOL 写的 "equal" 会被执行（collectn.cbl 和 dynarray.cbl 的 isat 中的 "invoke anelement2 as object "equal" using anelement"；OO Programming with Object COBOL 7.1；clbase0t）。Array、OrderedCollection 和 SortedCollection 发送它的次数和顺序都与其源码相同（测试 `micro_focus_collections_send_equal`）：

- `includes`、`firstIndexOf`、`indexOf`、`remove`、`after`、`before`、`addAfter` 和 `addBefore`：从第一个元素起，直到有一个返回 true；
- `lastIndexOf`：从最后一个向前，直到有一个返回 true；
- `occurrencesOf`、`copyWithOut` 和 `replaceAll`：每个元素一次；
- `indexOfSubCollection` 和 `copyReplaceAll`：在每个位置，依次发给子集合的元素，直到有一个返回 false。

解释器、本机代码和 Java 翻译都如此。它们不做散列，所以不发送 "hash"。Bag 和 ValueSet 做散列（[Bag 和集合](#bag-和集合)）；Dictionary 的数据仍然拒绝自己定义了 "equal" 或 "hash" 的元素，因为哪些元素收到 "equal"、按什么顺序，取决于其条目的顺序。

拒绝：

- 取决于 Bag、ValueSet 或 IdentitySet 元素顺序的操作（`asArray`、以它们为参数的 OrderedCollection 的 `addAll`、`display`）；
- 它们的 `indexOf`，因为它们没有下标位置；
- 固有数据的 `asIdentitySet`；
- 其他集合的 `containsCharacters`，因为 collectn.cbl 去问模板，而没有页面说明模板的回答；
- 元素不是 CharacterArray、ByteArray 或 cobolpicx 数据时的 `display`；
- 元素不是 CharacterArray 或集合为空时的 `AsSeparatedString`；
- RecursiveSet，"a private class which is used by the class library to prevent recursive display of collections"（clrcrs00、clrcrs02 到 clrcrs09），因为这里集合的 `display` 不显示集合，而 `getSet` 返回的集合属于哪个类，没有页面说明。

Collection 自己的 `add`、`remove` 和 `doWithOutCopy`，"Raise an exception as this should be implemented by a subclass"（clcoll01、clcoll0x）或 "in a subclass of Collection"（clcoll0l），没有集合会用到，因为每个集合都有自己的。

#### 集合的迭代器

Array、OrderedCollection、SortedCollection、Bag、ValueSet 和 IdentitySet 的迭代器方法：把每个元素传给 Callback 指向的方法，该方法用 COBOL 编写。"To use any of the iterator methods you need to provide a Callback object. The Callback is passed each element of the collection as a parameter in turn"（opfwcl）。方法先得到 Callback 的 `new` 存下的参数（clcalb05），再得到元素：对象引用，或 "ofValues" 集合元素的数据。

- `do`、`doWithOutCopy` 和 `reverseDo`（clcoll0k、clseqn0b、clseqn0c、clseqn0y、clbagg05、clvalu06、clvalu07、clvalu0g）。
- `keysAndDatado`，元素前面另传 PIC S9(9) COMP-5 的下标（clseqn0n）。
- `withDo`，元素后面另传另一个集合的对应元素（clseqn12）；两个集合大小不同时引发异常。
- `select` 和 `reject`，方法以 PIC X COMP-5 返回 1 或 0（clcoll11、clcoll0w、clseqn10、clseqn0u、cldyar0t、cldyar0k）。
- `collect`，方法返回新元素（clcoll0b、clseqn03、cldyar0b）。
- `detect`（clcoll0h），找不到元素时引发异常。
- `findFirst` 和 `findLast`（clseqn0e、clseqn0f），`removeAllSuchThat`（cldyar0m），`quitIteration`（clcoll0v）。

`select`、`reject` 和 `collect` 生成与本集合同 species 的新集合；SortedCollection 的是 OrderedCollection（clsrtd0d）。页面没说的部分，照 Personal COBOL for Windows 1.1 的 collectn.cbl、sequence.cbl、dynarray.cbl、bag.cbl 和 valueset.cbl 处理：

- `do`、`reverseDo`、`keysAndDatado`、`withDo`、`collect` 和 `detect` 传的是副本的元素，所以方法可以改动集合。
- `removeAllSuchThat` 在方法返回 1 时立即删除该元素。
- 没有迭代进行时，`quitIteration` 什么也不做；`findFirst`、`findLast` 和 `removeAllSuchThat` 不看它。
- 引发的异常是 oocobol.err 的 6 和 12。

解释器、编译程序和 Java 行为一致。

拒绝：

- `doWithOutCopy`、`findFirst`、`findLast`、`removeAllSuchThat`，以及 Array 的 `select` 和 `reject`，读的是集合本身；方法在其间改动集合的，拒绝，因为没有页面说明这时传哪些元素。
- 含两个不相等元素的 Bag 或集合，因为它 "stores non-ordered elements"（clbagg00、clvalu00）。
- `do` 的方法带 RETURNING，其接口没有 RETURNING（opfwcl）。
- "ofValues" 集合的 `withDo`。
- entryCallback。
- 最内层迭代属于另一个集合时的 `quitIteration`：页面说的是 "this collection"，而 collectn.cbl 不分集合，退出最内层的任何迭代。
- Java 中 cobolpicx 数据的 `collect`。

#### 排序副本、深复制和深度 finalize

同样这些集合的：

- `asSortedCollection` 和 `asDefaultSortedCollection`（clcoll07、clcoll10）：生成含这些元素的 SortedCollection，按默认排序方法排序；`asSortedCollectionWithSort`（clcoll13）则按 lnkReceiver 和 lnkMessage 指定的方法排序，与 `setSortMethod` 相同。新集合取本集合的模板和大小，因为 Personal COBOL for Windows 1.1 的 collectn.cbl 向 SortedCollection 发 `withAll`。
- `deepCopy`（clcoll0g、clseqn0a、cldyar0h）生成与本集合同 species、同大小的集合（SortedCollection 的是 OrderedCollection，clsrtd0d），并像 collectn.cbl、sequence.cbl 和 dynarray.cbl 那样向每个元素发 `copy`：
  - CharacterArray 连同字符一起复制（chararry.cbl 中 Base 的 `basicCopy`，clbase03）；
  - Bag、ValueSet、IdentitySet 和 Filename 按各自的 `copy` 复制（clbagg04、clvalu05、clflnm09）；
  - 用 COBOL 编写的对象按它自己的 `copy` 方法复制（在生成副本之前先询问），没有这个方法的按 Base 的 `copy`（clbase0d）复制，即数据相同的新实例；
  - ValueSet 按其相等关系加入副本；
  - "ofValues" 集合则返回 `copy`。
- `deepFinalizeWithDepth`（clcoll0m、clbagg0e）像 collectn.cbl 的 `deepfinalize` 那样，先向每个元素发 `finalize`（用 COBOL 编写的方法或 Base 的），再向集合发；lnkDepth 为 2 或更大时，作为集合的元素以少一层的深度收到 `deepFinalizeWithDepth`。

测试 `micro_focus_deep_copy_of_objects_written_in_cobol`、Java 测试 `deep_copy_of_objects_written_in_cobol` 和编译的 `oo-deep-copy-mf` 固定了这些行为。解释器、编译程序和 Java 行为一致。

拒绝：

- 元素是类库其他类的对象时的 `deepCopy`，这里的类库没有它们的 `copy`。
- 元素自己的 `copy` 返回 null 时的 `deepCopy`，因为集合不持有 null 元素。
- 元素是类对象时的 `deepCopy`，没有页面说明类对象的 `copy` 生成什么。
- 元素没有自己的 `copy` 而有 delegate 时的 `deepCopy`，没有页面说明副本是否也有它。
- "ofValues" 的 SortedCollection 的 `deepCopy`：页面说新集合是 OrderedCollection，而 dynarray.cbl 返回 SortedCollection。
- "ofValues" 集合的 `asSortedCollectionWithSort`，与 `setSortMethod` 相同。
- lnkDepth 为 0 的 `deepFinalizeWithDepth`，页面没有说明；集合多次持有同一对象时的 `deepFinalizeWithDepth`，页面没说是否再销毁一次；以及 lnkDepth 层以内的 Dictionary。
- `displayKeysAndData`（clcoll0j）：collectn.cbl 用 COBOLComp5 的 `display` 显示每个下标，而 comp5.cbl 没有这个方法，于是 Base 的方法会显示数据，这没有页面说明。

#### 值的集合和固有类

"ofValues" 的集合，它们存放 "intrinsic data instead of object handles"（7.2），执行如下：

- 以模板生成的 Bag、Array、OrderedCollection 和 ValueSet（clbagg0b、clseqn0t、clvalu0d）；
- 以 Association 克隆生成的 Dictionary 或 IdentityDictionary（7.3）。

ValueSet 的 `privatenew`，"PRIVATE. Method to create a ValueSet of any type"（clvalu0e），生成与 `ofValues` 和 `ofReferences` 相同的集合，它们发送它时带上模板数据的长度或对象引用的长度（valueset.cbl）；长度不同则拒绝（测试 `micro_focus_collection_pages`）。

模板：

- 模板是类库的固有类 COBOLComp5（`COBOLComp5 is class "comp5"`，clcmp500）、cobolcompx（`cobolcompx is class "compx"`，clcmpx00）或 cobolpicx（`cobolpicx is class "picx"`，clpicx00），它们分别 "can store data" 4、4、1 字节长，或者是 `newClass` 为其他长度生成的克隆："only data of the same length can be stored in collections"（18.2.1、clintr0j）。
- COMP-X 数据项至多 8 字节（18.3.1），COMP-5 也一样：没有页面说明，而 Personal COBOL for Windows 1.1 的类库源代码（comp5.cbl，1996）中 COBOLComp5 的 `maximumSize` 返回 8。
- Association 的 `newClass` 接受键和数据的模板，对象部分用 null（7.3）。

##### Association

Association 及其克隆的实例 "store key/data pairs"（classn00）：

- `keyData` 和 `key` 生成实例，`key` 把数据设为 "low values or NULL"（classn0l、classn0k）；
- `getkey`、`getData`、`setkey` 和 `setData`（classn0e、classn0b、classn0r、classn0q）；
- 对有模板的部分，`keySize`、`dataSize`、`getkeySize` 和 `getDataSize` 给出其长度（PIC 9(9) COMP-5），`keyType`、`dataType`、`getkeyTemplate` 和 `getDataTemplate` 给出固有类或克隆（classn0m、classn04、classn0f、classn0c、classn0n、classn05、classn0g、classn0d）；
- `baseClass`（classn02）；
- `storingObjects`，说明是否有部分是对象（classn0t）；
- `hash`，即固有键的哈希（classn0j、associtn.cbl）；
- 以键的长度对键执行 `equalbyLengthValue`、`lessThanbyLengthValue` 和 `GreaterThanbyLengthValue`（classn0a、classn0o、classn0i），键为对象时 `equalbyLengthValue` 按 "equal" 比较；
- 固有部分的 `getValue` 和 `setValue`，先键后数据的字节（classn0h、classn0s、intrnsic.cbl）；
- `displayKey` 和 `displayData`，对该部分执行 "display"（classn08、classn07）；
- 同一模板的数字的 `asCharacterArray`，给出 "("、键的数字、"->"、数据的数字和 ")"（classn01；associtn.cbl 以键的模板描述数据）；
- `deepFinalizeWithDepth`（classn09）。

拒绝：

- 对象部分的大小和类型（页面没有说明）；
- 键为对象时的 `hash`；
- 对象部分的 `getValue` 和 `setValue`（其字节是对象句柄）；
- 其他部分的 `asCharacterArray`；
- `deepCopy`，它的页面在 Server Express 2.0、4.0 SP2、5.0 和 5.1 中都是另一个方法的文字，Personal COBOL 1.1 中也没有它（associtn.cbl、intrnsic.cbl、base.cbl）。

##### 值的集合的方法

集合的方法与上面相同，取得或返回元素之处是模板长度的数据："Because a data item is returned, we can show it using the display verb"（7.2）。同一模板的数据，字节相同即相等。

拒绝：

- 给固有类的其他消息（下面的除外）；
- "ofValues" 的 IdentitySet，它没有可比较的对象引用；
- 在一个集合中混放对象和数据，因为 "You can't mix objects and intrinsics inside a single collection"（7.2）。

##### INVOKE ... AS

`INVOKE 数据项 AS 类`："You can send a message to COBOL intrinsic data by using INVOKE...AS"，它 "uses the data item as an instance of the cloned class"（opfwin、18.2.2）。类是 COBOLComp5、SignedCobolComp5、cobolcompx、cobolpicx、CobolPicX32（`CobolPicX32 is class "picx32"`，它 "equivalent to sending the "newClass" message to CobolPicX and specifying a 32 character length"，clpi3200），或者对象引用中它们的克隆。Server Express 4.0 SP2 的页面没有说明之处，以 Personal COBOL for Windows 1.1 的类库源代码（1996：intrnsic.cbl、comp5.cbl、compx.cbl、picx.cbl）为准；两者不同时以页面为准。

执行：

- `size` 和 `sizeInBytes`（clintr0l、clintr0n）；
- `isComp5` 和 `isCompX`，对自己的类返回 true（clcmp50a、clcmpx09），对其他类如 Base 一样返回 false（clbase12、clbase13）；
- `isIndexed` 返回 true，`isComponent` 返回 false（clintr0b、clintr0a）；
- `setValue`，它读取参数中 "the current size of the Intrinsic" 的字节来设置数据项（clintr0k）；
- 4 字节的 `getValue`（clintr06），因为页面给出 PIC 9(9) COMP-5；
- 比较 `equalbyLengthValue`、`lessThanbyLengthValue`、`GreaterThanbyLengthValue`、`lessThanOrEqualByLengthValue` 和 `greaterThanOrEqualByLengthValue`（clintr04、clintr0e、clintr09、clintr0g、clintr0f、clcmp50b、clcmp508、clcmpx0a、clcmpx07、clpicx0k、clpicx0h、clpicx0l），比较数据项与参数给出的长度和数据：数字不带符号，按 COMP-5 或 COMP-X 的字节序，1 到 8 字节；字符按 COBOL 的比较，较短者后补空格（comp5.cbl、compx.cbl、picx.cbl）；结果是 1 字节的真值；
- `hash`（clcmp509、clcmpx08、clpicx0i），数字就是数字本身，字符则从最后一个非空格字符向前，每次把已有的值乘 47 再加上该字符（picx.cbl）；
- `asCharacterArray`，以及数字的 `description`，即 "with no leading zeroes" 的数字的 CharacterArray（clcmp501、clcmpx01、clintr02），或字符的 CharacterArray（clpicx01）；
- cobolpicx 的 `description`，即其字符的 CharacterArray 的 `description`（clpicx0e、picx.cbl），也就是用引号括起的字符（chararry.cbl）。

cobolpicx 还有：

- `display`（clpicx0f）；
- `at` 和 `atPut`（clpicx06、clpicx07），下标超出数据时引发异常；
- `containsCharacters` 返回 true（clpicx0c、clpicx0d）；
- `equalsIgnoreCasebyLengthValue`（clpicx0m），长度不同时为 false，否则转成大写后比较（picx.cbl）；
- `asUppercase`、`asLowercase`、`asPicX` 和 `trimBlanks`（clpicx05、clpicx02、clpicx03、clpicx0o），用 `INVOKE ... AS` 时 "a static will be returned"，即与数据项等长的数据，`trimBlanks` 是去掉空格的字符后补空格。

给类的消息：

- `size` 和 `sizeInBytes`；
- 数字类的 `maximumSize` 返回 8（clintr01、clcmp50c、clcmpx0b、comp5.cbl、compx.cbl），cobolpicx 的则是 intrinsic 的，h"0FFFFFFF"（clintr0h；intrnsic.cbl 的 maxnumberbytes，base.cbl 中 "Limit is 256Meg"）；
- `storingObjects` 返回 false；
- COBOLComp5 的 `isComp5`（clcmp507）；
- cobolpicx 的 `containsCharacters`（clpicx09）；
- `baseClass`。

PicXToObject（`PicXToObject is class "picxtoob"`）是 Association 的 "newClass" "with CobolPicX32 as key and a null object reference as data" 给出的类（clpixt00）。

##### 固有类的实例

实例由以下方法生成：

- `new`，页面只说明 "an undefined value"（clintr0i）：取 low-values，依据是 Personal COBOL for Windows 1.1 的源代码 picx.cbl（1996），其中 `withLength` 就是 "newClass" 之后的 `new`，而 `withLength` 的页面说明值为 "low-values"（clpicx0p）；
- `withValue`（clintr0q）；
- cobolpicx 的 `withLength` 和 `withLengthValue`（clpicx0p、clpicx0q）。

实例响应上面的方法，`setValue` 和 `atPut` 改变实例，返回字符的方法返回新的实例。对实例和用 `INVOKE ... AS` 时还执行：

- 与另一个实例比较的 `equal`、`lessThan`、`greaterThan`、`lessThanOrEqual` 和 `greaterThanOrEqual`（clintr03、clintr0c、clintr07、clintr0d、clintr08），按其大小和值，结果为 PIC 99 COMP-5；
- `asCOMP5` 和 `asCompX`，自己类的实例返回它本身，否则返回值和大小相同的新实例（clcmp502、clcmp503、clcmpx02、clcmpx03）；
- 数字的 `asPicX`，返回数字字符的实例（clcmp505、clcmpx04）；
- cobolpicx 的 `compareTo`，返回 -1、0 或 1（clpicx0a），`equalsIgnoreCase`（clpicx0g），`indexOfString`，下标超出数据时引发异常（clpicx0j），`concat`（clpicx0b），以及 `asSeparateLines`，返回 OrderedCollection，其中每个换行符之间的非空部分各为一个实例（clpicx04）；
- Base 的 `finalize` 和 `isClass`（clbase0u、clbase10）。

因为没有页面说明而拒绝：

- 长度与类不同的数据项，手册没有说明这时实例有哪些字节；
- 比这个大小短的 `setValue` 参数，否则会读过它的末尾；
- 其他长度的 `getValue`，页面给出 4 字节，而源代码给出数据的字节；
- 计算途中超过 9 位的 hash，源代码没有说明；
- 全是空格的 `trimBlanks`，源代码会取长度为 0 的部分；
- `asHEX`（clcmp504），页面和源代码都没有说明其格式；
- `getAddress`（clintr05）；
- 应取实例之处不是固有类实例的参数；
- 固有类的其他方法；
- `AS OBJECT` 以外的标识符对象视图，Object COBOL 的手册对它们没有说明。

`INVOKE item AS OBJECT`（HRLHLHPDF922IMG）对数据项中对象引用所指的对象调用方法，与对对象引用的 `INVOKE` 相同。Personal COBOL 1.1 的类库用它处理没有模板的 "ofReferences" 集合的元素（associtn.cbl、dictinry.cbl、collectn.cbl）。测试：`micro_focus_invoke_as_object`。

##### 双字节环境中的固有数据

按规则 `run.dbcs-environment`（见上文 DBCSCharacterArray）：picx.cbl 在 "if not isSBCSEnv" 时另有做法，向 DBCSCharacterArray 询问：

- "...byLengthValue" 比较的值的 "StringLengthInBytes"（clpicx0h、clpicx0k、clpicx0l；第 123、192、268、304 行），intrnsic.cbl 的 `equal`、`lessThan` 等发送这些比较；
- `atPut` 的字符的 "charLengthInBytes"（clpicx07；第 451 行）；
- `setValue` 的值的 "isDBCSStringLengthValue"（第 859 行），`withValue` 和 `withLengthValue` 发送它（intrnsic.cbl；picx.cbl 第 67 行），为实例生成新 cobolpicx 数据的方法也是如此（`concat`、`asUppercase`、`asLowercase`、`trimBlanks`、`asSeparateLines`、`equalsIgnoreCasebyLengthValue`；第 165、353、544、712、755、811、829 行），以及数值和 CharacterArray 的 `asPicX`（comp5.cbl 第 326 行；compx.cbl 第 279 行；chararry.cbl 第 816 行）；
- `asCharacterArray` 和 `description` 用 "withLengthValue" 生成 CharacterArray，其 "setValue" 也同样询问（chararry.cbl 第 64、487 行）。

Dictionary 用模板的 "equalbyLengthValue" 比较有模板的键和数据（dictinry.cbl 第 954 行），"ofValues" 的其他集合则直接比较数据（collectn.cbl 第 269 行；valueset.cbl、dynarray.cbl）。

- 取 `false` 时执行单字节的做法。
- 取 `true` 时这些都被拒绝，与 DBCSCharacterArray 相同。
- 取 `"system"` 时，只有在那里读取的字节都小于 x"80" 时才执行，因为这样的字节在任何字符集中都是单字节字符（cyswit、lhedbc01、gsfeat），否则拒绝并给出规则的名字。

解释器、编译程序和 Java 行为一致；Java 本来就不接受 x"80" 及以上的数据。

##### SignedCobolComp5 和 dbcspicx

SignedCobolComp5（`SignedCobolComp5 is class "scomp5"`），它 "stores a signed COBOL pic x(n) comp-5"（clscm500），是 COBOLComp5 的子类，数据 4 字节长，可作为模板、用于 `INVOKE ... AS` 和实例：

- 执行上面 COBOLComp5 的方法，但它自己的 `lessThanbyLengthValue` 和 `GreaterThanbyLengthValue` 带符号比较（clscm506、clscm505），因此 `lessThan`、`greaterThan`、"or equal" 的比较以及值的 SortedCollection 的顺序也带符号；
- `asCOMP5` 返回 SignedCobolComp5 的实例（comp5.cbl）；
- `maximumSize` 返回 8，以及 `isComp5`（clscm504）。

拒绝：

- 长度不同且有一方为负数的 "equal"，因为它的 `equalbyLengthValue` 是 COBOLComp5 的（clscm5zz），不带符号比较（comp5.cbl）；
- 负数的 `asCharacterArray`、`description` 和 `asPicX`，页面说明 "no leading zeroes"，但没有说明符号如何表示（clscm501、clscm502）；
- 负数的 `asCompX`（clcmp503）。

dbcspicx（`dbcspicx is class "dbcspicx"`，cldbpi00）被拒绝：它的 `size` 是 "the length in characters"（cldbpi0c），取决于双字节环境，而没有页面说明什么使运行成为双字节环境（clbase14、lhdbcs01、lhedbc01）。

#### Callback 和 entryCallback

Callback（`Callback is class "callback"`，clcalb00）和 entryCallback（`entryCallback is class "entrycll"`，clentr00），执行如下：

- Callback 的 `new` 接受接收者、消息名和至多六个对象引用，"addresses ... are stored"（clcalb06）；entryCallback 的 `new` 接受入口点名和对象引用（clentr09）；
- 名字在空格处结束，因为 `getMessage` 以 81 个字符返回它，"includes the space terminator"（clentr06）：返回程序给出的字节，而不是其字符的 UTF-8，方法按这些字符查找（测试 `run_time_names_get_message_gives_the_bytes_of_the_program_clentr06`，也在 Java 中）；
- `invoke` 把存下的参数（取调用时的值）放在它自己的参数之前，传给接收者的方法或那个程序，并返回其返回值（clcalb05、clentr08）；`new` 超过六个参数、`invoke` 超过九个参数时引发异常。

另外执行：

- `getReceiver`（clcalb04）、`getParameter`（clentr07）；
- `equal`（按接收者和不区分大小写的消息名，或按入口点比较，clcalb02、clentr04）；
- `active`（接收者的方法或那个程序是否正在执行，clentr01）；
- `finalize`（clcalb03、clentr05）。

依赖者的方法与集合一样，是 Dependent 的方法。

拒绝：

- 接收者为 null 或类库的对象，以及只有 Base 或 Behavior 回答的消息，因为只调用用 COBOL 编写的方法；
- 超过 30 个字符的名字，因为 "The maximum message length is 30 characters"，页面没有说更长时会怎样，以及含 x"00" 的名字；
- BY VALUE 的参数，以及 `new` 的 BY CONTENT 参数；
- entryCallback 带四到九个参数的 `invoke`，因为它的页面说 "The maximum number of parameters that can be passed with the invoke call is three"，却列出了九个；
- 存下的参数以外的 `getParameter`；
- entryCallback 与 Callback 的 `equal`，以及名字只差大小写的 `equal`；
- 程序正在执行时 entryCallback 的 `finalize`，页面只说 "if it is not on the stack" 时销毁；
- entryCallback 的 `description`，它以 PIC X(81) 返回 "a description for this instance"（clentr03），没有页面说明它是什么；
- Callback 的 `prepareToBeSaved`，"Reset the cache. Not valid on a second run"（clcalb07），没有页面说明是哪个缓存，也没有说明什么是第二次运行。

Personal COBOL for Windows 1.1 没有 entryCallback，它的 callback.cbl 也没有 `prepareToBeSaved`。这些页面在 Server Express 2.0 和 4.0 SP2 中相同（clentr03 和 clcalb07 在 5.0 和 5.1 中也相同），这里的其他手册都没有类库参考。

ThreadedCallback（`ThreadedCallback is class "mcallbck"`，clmclb00）在收到消息时被拒绝，因为 "The ThreadedCallback instance starts a new thread for each "invoke" message you send it"（clmclb02），而线程不执行。

#### ExceptionManager

ExceptionManager（`Exceptionmanager is class "exptnmgr"`，clexpt00）：

- `register` 把一个 Callback 存为用 COBOL 编写的类的对象或类对象的异常处理程序（clexpt06、20.2.3）；
- `cancel` 删除它，返回 1，若没有注册过则返回 0（20.2.4），类型是 PIC 99 COMP-5（clexpt01）。

`raiseException`（20.2.2，Base 的页面没有列出）和 Base 的 `raiseExceptionWithTextCollection`（clbase1n）调用为该对象注册的处理程序，没有时调用为其类注册的（20.2.2），参数是该对象、PIC X(4) COMP-5 的异常号，后者还有 null 或由 CharacterArray 组成的 OrderedCollection，它 "is optional"（clexpt06）；随后 INVOKE 取得处理程序的返回值，程序从它之后继续（20.2.2、8.3）。

- 参数顺序按类页面。
- 教程把异常号放在前面（8.3），框架一章和类页面都把对象放在前面（20.2.5、clexpt06）。

没有注册的处理程序时，异常交给系统处理程序：

- `getSystemHandler` 返回它（clexpt04），`setSystemHandler` 设置另一个并返回之前的（clexpt09）。
- 在此之前它是 ExceptionManager 的 "DefaultHandler" 的 Callback，系统处理程序为 null 或本应调用的处理程序 "active" 时也调用它，与 Personal COBOL for Windows 1.1 的 exptnmgr.cbl 相同。
- 这个处理程序 "displays the error number and message, then terminates the application"（20.2.2），做法与该版本 base.cbl 的 "defaultHandler" 相同：显示一行空格，带对象 "description" 的 "Exception: 18 not trapped by an instance of the class guard."，若有消息则显示带 `errorMessage` 消息的 `Description: "Cannot create instances of NIL" `，以及 "Hit enter to terminate program."；随后读一行，像 STOP RUN 一样结束运行。
- 对异常 23 它显示 "23 not trapped instance not created"。

拒绝：

- 其中的异常 24，它显示 base.cbl 没有描述的数据项；`errorMessage` 拒绝的编号；类对象的异常和其类有自己的 "description" 的对象的异常；
- 不是 Callback 或是 entryCallback 的系统处理程序；
- 程序设置了自己的系统处理程序之后类库的异常，其编号没有页面给出；
- 只为对象所属类的祖先类注册的处理程序；
- 为同一对象第二次 `register`；
- 以 entryCallback 作处理程序；
- 类库对象的处理程序，类库的异常仍不交给处理程序。

异常的消息：

- `errorMessage` 以 CharacterArray 返回类库异常的消息，因为对小于 10,000 的编号 "it looks in the file OOCOBOL.LNG"（clexpt03）：消息逐字取自 Personal COBOL for Windows 1.1（1996）的 oocobol.err 的第 1 组，其类库比 Server Express 4.0 SP2 的旧，编号 1 到 92，即 "approximately ninety exception conditions"（8.1），例如 18，"Cannot create instances of NIL"；小于 10,000 的其他编号返回没有字符的 CharacterArray，与该版本的 exptnmgr.cbl 相同。
- `querymessagefile` 返回 0，因为 "If the file has not been registered, zero is returned"（clexpt05），而没有文件被注册。

拒绝：

- 编号从 10,000 起的 `errorMessage`，它们在 USERDF.LBR\USER.LNG 或注册过的文件里，以及页面没有说明的负数编号；
- `registermessagefile` 和 `registermessagestring`，因为没有页面说明如何读取消息文件，也没说明它们返回哪个偏移量或编号（clexpt07、clexpt08），而 Personal COBOL for Windows 1.1 的类库没有它们；
- MessageFileHandler（`MessageFileHandler is class "msgfh"`，clmsgf00）的全部十个方法：`getMessage` 读取 National Language 文件（clmsgf04），即 mfmsg 由 .err 文件生成的 .lng 文件（opfwex），其格式没有页面说明；没有它，MessageFileHandler 只保存名称，而 `getLanguageLibrary` 和 `getLanguageFilename` 以没有页面说明其类的对象返回它们（clmsgf03、clmsgf05）。Personal COBOL for Windows 1.1 的类库没有这个类。

#### 类库的其他类

类库的其他类被拒绝：程序在 `CLASS-CONTROL` 中以 `"<file>"` 指定其中一个类时，向它发消息会结束运行，因为没有这个名字的类。

### 命令行和环境

在 `--dialect GC` 和 `MF` 下，程序得到 `--` 之后的内容，例如 `cobaltite run PROG.cbl -- one "two 2"`，以及计算机的环境变量。使用 `--input` 时，两者都[在描述中](input.md)。

| | GnuCOBOL | Micro Focus |
| --- | --- | --- |
| `ACCEPT ... FROM ARGUMENT-NUMBER`、`ARGUMENT-VALUE`、`COMMAND-LINE`、`ENVIRONMENT-VALUE` | ✔ | ✔ |
| `DISPLAY ... UPON ARGUMENT-NUMBER`、`COMMAND-LINE`、`ENVIRONMENT-NAME`、`ENVIRONMENT-VALUE` | ✔ | ✔ |
| `ACCEPT ... FROM ENVIRONMENT "X"` | ✔ | ✔ `ACCEPT` 的格式 6（Enterprise Developer 4.0 到 11.0 的 HRLHLHPDF801），名称须放在字母数字数据项中，不能是文字，接收项也须是字母数字项；`DISPLAY ... UPON ENVIRONMENT-NAME` 和 `ENVIRONMENT-VALUE` 设定的值优先。变量不存在时执行 `ON EXCEPTION`，接收项的值不定（Visual COBOL 和 Enterprise Developer 4.0 到 11.0；3.0、Net Express、Server Express 和 Object COBOL 没有这个格式）：这里不改变它，`ON EXCEPTION` 中读取它的语句会被拒绝；之后在放入新值之前使用它，程序会终止，规则与 `READ` 留下的未定义字节相同（`cobaltite run` 和编译后的程序都是如此；Java 不执行这个语句） |
| `SET ENVIRONMENT` | ✔ | ✘ 其手册中没有 |
| 变量所设值末尾的空格 | 被截去 | 是值的一部分 |
| 对不存在的实参编号 `DISPLAY ... UPON ARGUMENT-NUMBER` | 异常 | 手册未定义，因此程序出错终止 |

对 GnuCOBOL，这是 cobc 3.2 的做法。对 Micro Focus，这来自其手册；手册没有说明三点，我们按 GnuCOBOL 的方式处理：`COMMAND-LINE` 含有不带程序名的实参，实参之间以一个空格分隔；如果没有更多实参，数据项保持不变；如果没有这样的变量，数据项得到空格。程序名，即实参 0，不受支持。程序所设置的内容只对其自身有效，并用于查找其文件。

### 源程序中的选项

源程序中的编译器选项对其所针对的程序有效，在 `check`、`layout` 和 `java` 中也是如此：IBM 的 `CBL` 和 `PROCESS`，Micro Focus 的 `$SET`，以及对 GnuCOBOL 而言 cobc 3.2 对这些和 `>>SET` 的处理。它们在 `--dialect`、`--rules` 和项目选项之后生效，因此以源程序所写的为准。`CBL` 或 `PROCESS` 卡片只在 IBM 放置它的地方被采用："before the IDENTIFICATION DIVISION header of an outermost program"，"before any comment lines or other compiler-directing statements"，一张接一张（Enterprise COBOL 6.4 Language Reference 第 113 章 PROCESS(CBL) statement，第 686 页），也就是源程序开头或 `END PROGRAM` 之后，其间最多只有空行。在其他地方这些词是名字，例如程序中的 `PROCESS SECTION.`，Micro Focus 的程序也是如此，它没有这种卡片（测试 `where_cards_are`）。

CICS 翻译器的选项见 [cics.md](cics.md#翻译器选项)：IBM 的 `CBL XOPTS(...)` 和 `CBL CICS('...')`，以及 Enterprise Developer 的 `CICSECM(...)`，后者只从源程序之外采用（HRCDRHCDIR9K）。

- `LINKAGE` 和 `NOLINKAGE`，以及 `LINKAGE=YES` 和 `LINKAGE=NO`（HRCORHCPRE04），会照做。
- `DLI` 和 `EXECDLI`（GUID-32A6B455）被接受。
- `OPT` 和 `NOOPT` 被接受，没有效果（CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1，1991，第 15 页）。
- 用 `NOLINKAGE` 时，有参数的程序在被 CICS 进入时会被拒绝（报错）；`CALL` 原样传递实参。程序通过自己的记录读取 EIB 的哪些部分，按其在 EIB 中的位置判定（CICS TS 5.3 Application Programming Reference SC34-7402-00，第 38-39 页）。
- `NOLENGTH` 照做：省略了 `LENGTH` 且带有数据区的命令被拒绝（报错）（CICS TS 5.3 Application Programming Guide SC34-7401-00，第 91 页；Application Programming Reference SC34-7402-00，第 10 页）。
- `FUNCTION=NOOP` 使 Enterprise Developer 不支持的命令什么也不做，`FUNCTION=ABEND` 使其以 `FUNC` 异常终止（HRCORHCPRE02、HCOMCMDEVES009）。`OPTION` 被接受，没有效果（HRCORHCPRE05）：没有页面列出它所涉及的受支持命令的选项。对 Micro Focus，Enterprise Developer 页面没有列出的 API 参考选项（`DEQ` 的 `UOW`、`BYTEOFFSET`、`EXECUTABLE`、`READNEXT`、`READPREV`、`REWRITE` 的 `NOSUSPEND`）被拒绝（报错），因为没有页面说明它们是无效（COBEC1210E）还是不受支持（COBEC1213E）。
- `SYSEIB`、`EXCI` 和 `CPSM` 被拒绝（报错），各自注明页码（`EXCI=YES` 为 HRCORHCPRE07）。
- 测试：`crates/cobaltite-rules/tests/cics_translator.rs`、`crates/cobaltite-interp/tests/cics_options.rs`、`crates/cobaltite-semantics/tests/calls.rs`。

对 Micro Focus 而言，指令也可以来自源程序之外，顺序按其手册（Visual COBOL 8.0 的 GUID-BC811861）。这些只用于 Micro Focus 方言，用于其他方言时会被拒绝。在项目中，当前文件夹即项目的文件夹。如何设定格式见下文。

1. `cobol.dir`（在当前文件夹中，否则在 `COBDIR` 的 `etc` 中；`NOCOBOLDIR` 时不读）。
2. 仅在 UNIX 上（按规则的 `platform`）：`$COBDIR/etc/cobopt` 和 `COBOPT` 中的 `-C` 选项，在 `cobol.dir` 与下面这些之间生效。没有 `platform` 时，两者中任何一个存在都是错误。
3. `--directives` 给出的，例如 `--directives 'IBMCOMP USE"proj"'`，或 `cobaltite.toml` 中 `[source]` 的 `directives`，例如 `directives = ["IBMCOMP", 'USE"proj"']`。
4. `$SET`。

**Micro Focus 源程序的格式。** `SOURCEFORMAT` 和 `DIALECT` 决定源程序的读取格式，在源程序之外和 `$SET` 中都有效。

- 顺序：先是 `--format` 或 `cobaltite.toml` 的 `format`，然后按上面的顺序是各指令，最后是 `$SET`。
- `SOURCEFORMAT` 可以在任何地方给出（HRCDRHCDIR63）。
- `DIALECT` 除 ACU、RM、SAA1 和 SAA2 外都设为 FIXED（HRCDRHCDIR2P；RM 见 GUID-FFB75D4D；HRCDRHCDIR63 提到 ENTCOBOL）。在同一行中，它与 `SOURCEFORMAT` 按先后顺序起作用。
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
- 这些文件按源程序的编码（`--encoding`，例如 Shift_JIS 或 EUC-JP）读取；不属于该编码字符的字节是错误。单引号中的文件名（`USE'name'`）被拒绝，因为查过的页面只接受双引号或括号（HRCDRHCDIR0X）。用单引号括起的其他参数（如 `OOCTRL'-W'`）同样被拒绝，`cob` 的 `-C` 文本内部也一样；`cob` 的 `-C name=value` 按 `name(value)` 读取（cycomp 6.5.1；[evidence.md](evidence.md#mf-directive-quotes)）。所选级别的手册中没有的 `cobol.dir` 指令，在 Enterprise Developer 2.1 到 2.3 和 Server Express 4.0 SP2 被跳过并给出提示 `PRT002`，因为这些编译器跳过它继续编译；在其他级别被拒绝（HHBUCHCOMP09；[evidence.md](evidence.md#mf-directive-files)）。

Micro Focus 指令的写法（Visual COBOL 11.0 的 HRCDRHCDIR0X 和 HHBUCHCOMP08）：

- 参数放在引号或括号中，两者相同，放在括号中时不能有空格。
- 指令名前可以加 `/`，例如 `/NOTRUNC`，其他方言不认这种写法。
- 固定格式和可变格式中 `$SET` 的 `$` 在第 7 列，自由格式中在第 1 列（其他位置被拒绝，见 [input.md](input.md#micro-focus-的指令)）；`$SET` 行不能以句点结尾。
- `CONSTANT name` 接受括号中的 0 或正整数，或引号中的字符。
- `DEFINE name` 接受括号中带可选符号的整数、`TRUE` 或 `FALSE`，或引号中的字符（GUID-57C303C9），并把值交给 `>>DEFINE name AS PARAMETER`，值可以来自 `$SET`，也可以来自源程序之外的指令；这时 `TRUE` 和 `FALSE` 即 `B'1'` 和 `B'0'`。
- 名字写在 `CONSTANT` 或 `DEFINE` 自己的括号中、没有名字、值既不在括号中也不在引号中，都会被拒绝。
- 页面列出但这里没有规则实现的值，会连同理由一起拒绝：`SEQUENTIAL"ADVANCING"` 和 `"ANSI"`（HRCDRHCDIR5X 对这类文件只给了名字）。

Visual COBOL 11.0 中有语法图的 369 个指令（连同同义词共 376 个名字，430 页中的 371 页，HRCDRHCDIR01）逐个按名字、`NO` 形式和参数值与这里的选项对照过。其中 103 个当时（2026-12-17）没有规则，作为未知指令拒绝，除非其默认形式被接受而不起作用：62 个用于 .NET 和 JVM 代码（`IL…`、`JVM…`、`JAVA-…`、`DOTNET`、`MANAGED-FNC-PARAM-BY`），Cobaltite 不生成这类代码；其余 41 个，其中仍没有规则的列在 todo.md 中。

**逐个实测的全部指令（2026-12-19）。** Visual COBOL 11.0 日文手册中有页面的 277 个指令里，180 个接受，32 个部分拒绝，65 个整个拒绝（`ARITHMETIC"OSVS"` 自 2026-12-22 起接受，`LIBRARIAN`、`PANVALET`、`HOSTARITHMETIC`、`NATIVE-FLOATING-POINT` 和 `SSRANGE"3"`（见下文的复查）也是，`NCHAR` 和 `JAPANESE` 除级别 1 外也是；`PARAMCOUNTCHECK` 和 `PRESERVECASE` 自那时起整个接受，见“未定义的情况在发生时拒绝”，`KEYCHECK` 和 `STICKY-LINKAGE` 也是，见“运行时指令，第二批”；`RWHARDPAGE` 也是，见“报表的页和 Initial 指令”；`DIRECTIVES-IN-COMMENTS` 也是，见“注释行中的指令”；`DBSPACE"MIXED"` 也是，见“Micro Focus 的国家字符和 DBCS 数据项”）。每个被拒绝的形式都给出原因；只有页面不允许的形式被拒绝时不给原因（见下文）。

测试方法：

- 每个指令都用 `cobaltite check --dialect MF --directives "…"` 在一个小程序上跑过，也放进 `$SET` 跑过，两种方式结果相同。
- 测试的形式有：不带值的形式、`NO` 形式、一个典型值，以及页面参数中列出的每个值，共 800 个形式。
- `crates/cobaltite-rules/tests/mf_directives.rs` 每个指令一行，写明页 ID、结论、被拒绝的形式和被接受的形式。

整个拒绝（除 `NO` 形式外的所有形式）：

- 33 个用于 .NET 和 JVM 代码，Cobaltite 不生成这种代码：`DOTNET`、`ILSTATIC` 和另外 31 个 `IL…` 指令。
- 另外 32 个，原因见本节或 `options.rs` 的测试：

| 指令 | 页 | 指令 | 页 |
|---|---|---|---|
| `ACTUAL-PARAMS` | HRCDRHCDIR11 | `ISO2002` | HRCDRHCDIR3V |
| `AMODE` | HRCDRHCDIR9E | `IXNLSKEY` | HRCDRHCDIR3W |
| `ASSIGN-PRINTER` | HRCDRHCDIR1E | `IXNUMKEY` | HRCDRHCDIR3X |
| `BS2000` | HRCDRHCDIR1K | `LNKALIGN` | HRCDRHCDIR48 |
| `CALL-RECOVERY` | HRCDRHCDIR1M | `NLS` | HRCDRHCDIR4L |
| `CMPR2` | HRCDRHCDIR8K | `ODOOSVS` | HRCDRHCDIR8Z |
| `COBFSTATCONV` | HRCDRHCDIR1W | `OLDCOPY` | HRCDRHCDIR90 |
| `DATA-CONTEXT` | HRCDRHCDIR2D | `OLDREADINTO` | HRCDRHCDIR4R |
| `DB2` | HRCDRHCDIR7Z | `OUTDD` | HRCDRHCDIR4Z |
| `DEFAULTCALLS` | HRCDRHCDIR2M | `PCOMP` | HRCDRHCDIRC1 |
| `DG` | HRCDRHCDIR2O | `PROTECT-LINKAGE` | HRCDRHCDIR5A |
| `FASTCALL` | HRCDRHCDIR30 | `SIGN-FIXUP` | HRCDRHCDIR98 |
| `FCDREG` | HRCDRHCDIR34 | `USE` | HRCDRHCDIR74 |
| `HOSTFD` | HRCDRHCDIR8S | `WB` | HRCDRHCDIR78 |
| `INDD` | HRCDRHCDIR3O | `WB2` | HRCDRHCDIR79 |
| `INITCALL` | HRCDRHCDIR3Q | `WB3` | HRCDRHCDIR7A |

部分拒绝（某些值，或默认开启的指令的 `NO` 形式）：

| 指令 | 页 | 拒绝的形式 |
|---|---|---|
| `ALPHASTART` | HRCDRHCDIR15 | 不带值 |
| `ANS85` | HRCDRHCDIR18 | `NOANS85`、`ANS85"SYNTAX"` |
| `CALLFH` | HRCDRHCDIR1N | `"ACUFH"`、`"FHREDIR"`、用户自己的处理程序 |
| `CALLSORT` | HRCDRHCDIR1P | 不带值 |
| `CHECKDIV` | HRCDRHCDIR1U | `"ILZERO"` |
| `COMP` | HRCDRHCDIR1Z | `"UNPACKED"` |
| `CURRENT-DATE` | HRCDRHCDIR2C | 不带值、`"DDMMYY"` |
| `DATACOMPRESS` | HRCDRHCDIR2E | `"1"`、`"3"` |
| `DBCS` | HRCDRHCDIR2I | 不带值 |
| `DE-EDIT` | HRCDRHCDIR2K | 不带值、`"1"`、`"3"` |
| `FDCLEAR` | HRCDRHCDIR35 | `"2"`、`"3"` |
| `FILETYPE` | HRCDRHCDIR37 | `"1"`、`"3"` 到 `"6"`、`"8"` 到 `"21"` |
| `IDXFORMAT` | HRCDRHCDIR3N | 不带值、`"1"`、`"3"` 到 `"6"`、`"8"` 到 `"21"` |
| `JAPANESE` | HRCDRHCDIR8V | `"1"` |
| `KEYCOMPRESS` | HRCDRHCDIR40 | `"1"`、`"2"`、`"4"` |
| `LINKALIAS` | HRCDRHCDIR0Z | 不带值、`"PARAMDISJOINT"`、`"NONE"` |
| `LITVAL-SIZE` | HRCDRHCDIR47 | 大于 `"4"` 的值；地址为 8 字节时的任何值 |
| `LOCKTYPE` | HRCDRHCDIR4A | 不带值、`"1"` |
| `NCHAR` | HRCDRHCDIR4J | `"1"` |
| `OOCTRL` | HRCDRHCDIR4U | `-F` |
| `PERFORM-TYPE` | HRCDRHCDIR53 | `"MVS"` |
| `PROTOTYPE` | HRCDRHCDIR7K | `"STRICT"`、`"NORMAL"`、`"REQUIRED"` |
| `RM` | HRCDRHCDIR5R | `"BEEP"` |
| `SEQUENTIAL` | HRCDRHCDIR5X | `"ANSI"` |
| `SWITCH-TYPE` | HRCDRHCDIR6V | `"3"` |
| `SYMBSTART` | HRCDRHCDIR6W | 不带值、`"0"` 和 `"1"` 以外的数 |
| `SOURCEFORMAT` | HRCDRHCDIR63 | 不带值、`"TERMINAL"` |
| `XOPEN` | HRCDRHCDIR7E | `"1"`，其页面上没有这个级别 |
| 另外 4 个 | | 只有 `NO` 形式，见下一个列表 |

默认开启的指令的 `NO` 形式，以及不带值的 `COMP`，逐个按页面判定（2026-12-19）：

- 接受并实现：
  - `NOALTER`（HRCDRHCDIR16）：拒绝 `ALTER`，因为页面只说程序中没有它。
  - `NOBWZSTAR`（1L）：图像中有 `*` 时，`BLANK WHEN ZERO` 不起作用。
  - `NOIOCONV`（3U）：`READ INTO` 和 `WRITE FROM` 按组项传送。
  - `NOQUAL` 和 `NOQUALPROC`（5B、5C）：拒绝限定名或限定的过程名，因为页面只说源程序中没有它们。
  - `NOTERMPAGE`（6Y）：报表的最后一页不填充（见下文 TERMPAGE）。
  - `NOREWRITE-LS`（5Q）：拒绝对行顺序文件的 `OPEN I-O`。只能从源程序外给出，因为页面不允许它出现在 `$SET` 中。
  - `NOCOBOLDIR`（1Y）：不读 `cobol.dir`。同样只能从源程序外给出。
  - `NOCHECKDIV`（1U）、`NOPARAMCOUNTCHECK`（51）和 `NOPRESERVECASE`（C9），自 2026-12-22 起：见下文“未定义的情况在发生时拒绝”。
  - `NOKEYCHECK`（3Z）和不带值的 `COMP`（1Z），自 2026-12-22 起：见下文“运行时指令，第二批”。
- 接受但不起作用，因为它们要求的正是这里的做法：
  - `NOCANCELLBR`（1Q）：只在 `COPYLBR` 下起作用，而这里不读 `.lbr` 库。
  - `NODETECT-LOCK`（2N）：这里看不到其他程序的记录锁。
- 读取源程序时按页面实现：
  - 默认的 `CONVSPACE`（26）在 `NODBSPACE` 下：源程序中的每个双字节空格变成两个单字节空格，字面量中和其他地方都一样；UTF-8 源程序中，在空格个数有影响的地方拒绝。
    - 变成两个，是因为 `NODBSPACE` 下双字节空格“was two ASCII space characters (x"2020")”（2J）。这样行的字节数和列都不变。
    - UTF-8 中拒绝（自 2026-12-22，T0218）：U+3000 在 UTF-8 中有三个字节，因此占三列，而没有页面说明它变成几个单字节空格（[evidence.md](evidence.md#convspace-utf8)）。它保持原样；在个数有影响的地方程序不执行：在序号区或标志区中、在字面量中，或在该行其他文本之前（也包括第 73、74 列的文本，它们会移入程序文本）。注释行、`*>` 之后的文本、标识区，或其后只有空白时不拒绝。`NOCONVSPACE` 或 `DBSPACE` 下总是保留原样。
    - 在 `DBSPACE`（`MF"7"` 以上的默认）下不起作用，正如其页面所说（“only has an effect when the DBSPACE Compiler directive is off”）。
    - `$SET DBSPACE` 和 `NODBSPACE` 从所在行起生效；`DBCS"2"`、`SAA`、`VSC2"2"` 和 `"3"`、`COBOL370` 以及 7 以上的 `MF` 会设置 `DBSPACE`（2I、2J）。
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

这次测试带来的修改：

- 默认值 `CALLFH"EXTFH"` 原先被拒绝，现在与不带值的 `CALLFH` 一样被接受。
- 默认值 `NOILSTATIC` 和 `NODOTNET` 原先被拒绝，现在被接受；`ILSTATIC` 和 `DOTNET` 与其他 `IL…` 指令一样，以用于 .NET 和 JVM 代码为由拒绝。
- 以下形式现在给出原因：`CALLFH` 的其他值，`AMODE"24"`、`"31"` 和 `"64"`，以及 `COMP"UNPACKED"`（`COMP"PACKED"` 自 2026-12-22 起接受，见下文）。

**再次复查的拒绝（2026-12-22）。** Micro Focus 指令的拒绝又逐一对照其页面复查了一遍；过时或过宽的拒绝现在接受，原因中也写明了页面。

- 接受：
  - `INITIAL"1"`（GUID-757FB533），即默认值：`IS INITIAL` 程序在每次进入时先填 `DEFAULTBYTE`，再赋 `VALUE`，这里就是这样做的。与 `INIT-BY-TYPE` 同用时无论顺序都拒绝，因为页面说两者同用是错误。`INITIAL"2"` 仍然拒绝。
  - `SSRANGE"3"`（HRCDRHCDIR6Q）：程序运行时引用修饰的长度可以为 0，与 IBM 的 `SSRANGE(ZLEN)` 相同；长度为字面量 0 仍是错误。Java 与 IBM 时一样执行它们，见下文的 `SSRANGE(ZLEN)`。
  - `COMP"DISPLAY"`（HRCDRHCDIR1Z）：`COMP` 数据项即 `DISPLAY`；`COMP"BINARY"` 恢复为二进制数据项。
  - `LITVAL-SIZE"1"` 到 `"4"`（HRCDRHCDIR47）：不带 `SIZE` 的 `BY VALUE` 数字字面量以该字节数传递。地址为 8 字节时拒绝，因为此时字面量填满 8 字节的系统区（HRLHLHPDF804），两个页面都没有说哪个优先。
  - 级别 12 及以下的 `ANALYZE`、`EANIM`、`EDITOR`、`GANIM`、`LOGICOPT`、`RNIM`、`STRUCT` 和 `XNIM`（Object COBOL 4.1 的 cyadir）：与 `COBOLDIR` 一样从命令行和指令文件接受，因为它们用于工具，条目只禁止 `$SET`。`CICS-CPY`、`CICSOPT` 和 `CICSOPTIMIZE` 仍然拒绝，因为它们改变 CICS 的 BLL 单元的处理方式。
- 拒绝，理由更窄：
  - `CURRENCY-SIGN`（HRCDRHCDIR2B）为 `PICTURE` 符号时，页面不允许：数字，大小写的 `A B C D E G L N P R S V X Z`，以及 `+ - , . * / ; ( ) " =`，依据 `CURRENCY SIGN` 子句的规则（Visual COBOL 11.0 的 UzGKIpm87v9hkZzljl_NVA；某些方言在那里允许的 `C`、`L` 和 `R` 也拒绝）。不是符号的小写字母（`"97"` 到 `"122"`）也拒绝，因为同一页面有一种方言“不允许小写字母”，并把小写符号当作大写。128 及以上的代码拒绝，因为不知道 ANSI 代码页；`"92"`，即反斜杠（Shift-JIS 的日元符号），接受。
  - COBOL 代码第一行之后的 `DBCHECK` 和 `NODBCHECK`（HRCDRHCDIR2H，“Initial”）。
- 现在写明页面的理由：`BS2000`（Server Express 4.0 SP2 和 Net Express 5.0 的 lhdsni01 列出用它时行为不同的语法，其余交给 Siemens 的手册）、`SWITCH-TYPE"3"`（6V）、`CHECKDIV"ILZERO"`（Visual COBOL 12.0 的 Z6vC1BSsRIsd7rmAXRBZ4A：只用于 JVM COBOL）、`DEFAULTBYTE"255"`（2L）、`FDCLEAR"2"` 和 `"3"`（35）、`NOCANCEL`（CF），以及 `TRUNCCALLNAME`（99）、`TRUNCCOPY`（9A）和 `COPYEXT`（27）超出范围的值。
- `CHECKDIV"ANSI"` 的除以零此前仍保持接收项不变，自 2026-12-22 起在发生时拒绝：见下一段。
- 测试：options.rs 中的 `micro_focus_directives_of_the_audits_t0204`、mf_directives.rs 的各行、`micro_focus_parts_of_length_0_hrcdrhcdir6q`（interp 的 options.rs）、`literal_value_size_hrcdrhcdir47` 和 `comp_display_hrcdrhcdir1z`（interp 的 micro_focus.rs）。搜索记录：[evidence.md](evidence.md#mf-directive-audit-2026-12-22)。

**未定义的情况在发生时拒绝（2026-12-22）。** 以下指令现在接受；页面没有定义的情况在程序执行到它时（或运行开始前）拒绝，而不是一开始就拒绝指令。

- `CHECKDIV`、`CHECKDIV"ANSI"`（默认）、`"ISO2002"` 和 `NOCHECKDIV`（Visual COBOL 12.0 的 Z6vC1BSsRIsd7rmAXRBZ4A，HRCDRHCDIR1U）：
  - 没有 `ON SIZE ERROR` 的除以零“以未定义的结果继续”，`NOCHECKDIV` 时“行为未定义”；
  - 因此在发生时拒绝，此前的部分照常执行；`run`、编译后的程序和 Java 都这样做，文本相同（规则 `run.division-by-zero = "undefined"`，现为 `MF-run.toml` 的默认）；
  - 没有 `ON SIZE ERROR` 的其他尺寸错误仍保持接收项不变；有 `ON SIZE ERROR` 时不变，因为该指令对其“没有影响”；
  - `CHECKDIV"COBOL370"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"`、`"OSVS"` 和 `"VSC2"` 以错误结束运行，`"ACOS"` 给出被除数，与以前相同。
- `COMP"PACKED"`（HRCDRHCDIR1Z）：有符号的 `COMP` 数据项是带符号半字节的压缩十进制，即 `COMP-3`；`COMP"BINARY"` 恢复二进制。无符号的 `COMP` 数据项或组的 `USAGE COMP` 拒绝，因为无符号压缩数据项没有符号半字节，即 `COMP-6` 的形式，而 Micro Focus 的 `COMP-6` 被拒绝。
- `SYMBSTART"0"`（HRCDRHCDIR6W）：`SYMBOLIC CHARACTERS` 的编号从 0 开始，如页面的示例（`bee is 67` 是 `C`）；默认的 `"1"` 从 1 开始。其他数仍拒绝，因为页面只讲这两个。
- `NOPARAMCOUNTCHECK`（HRCDRHCDIR51）：此时程序必须得到其 `USING` 的全部参数。默认是 `PARAMCOUNTCHECK`；没有哪个 `DIALECT` 设置 `NOPARAMCOUNTCHECK`（`DIALECT"RM"` 设置 `PARAMCOUNTCHECK`）。
  - `run` 在实参较少的 `CALL` 发生时拒绝，因为页面此时要求 `PARAMCOUNTCHECK`。
  - 有 `LINKAGE SECTION` 的主程序也需要 `PARAMCOUNTCHECK`；`run` 只在其 `USING` 的参数得不到存储时于运行开始前拒绝。由 `COMMAND-LINE-LINKAGE` 或描述的 `parm` 和 `parameters` 给出的参数、没有 `USING` 的 `LINKAGE SECTION`，以及由运行给出 EIB 和 COMMAREA 的 CICS 程序，都照常运行。
  - Java 和编译后的程序不检查实参个数，所以带 `NOPARAMCOUNTCHECK` 且有参数的程序在翻译时拒绝（编译后的程序也包括 CICS 程序）。
- `NOPRESERVECASE`（HRCDRHCDIRC9；ED 2.1 HRLHLHPDFC0G）：`XML GENERATE` 写出的数据名为大写，“如 COBOL 通常所做”；`NAME OF` 给出的名字保持原样。`$SET` 可以在任何地方写它，但这里只在程序之间。
  - 有它时拒绝 `JSON GENERATE`，因为页面只提到 `XML GENERATE`。
  - 有它时拒绝 `PROPERTY`，因为页面此时把属性的外部名变为大写，这里没有这样做。
- 程序中的 `LITVAL-SIZE`（“$SET：任意”，HRCDRHCDIR47）以该页面为理由拒绝，因为这里程序的设置是程序之前的设置；在程序之间接受。
- `DBSPACE"MIXED"`（2J）自 T0228 起接受，见“Micro Focus 的国家字符和 DBCS 数据项”。`RWHARDPAGE` 自 T0217 起接受，见“报表的页和 Initial 指令”；`DIRECTIVES-IN-COMMENTS` 自 T0226 起接受，见“注释行中的指令”；`SPZERO`（64）自 T0232 起接受，见“SPZERO”。
- 测试：options.rs 中的 `micro_focus_run_time_refusals_t0205` 和 mf_directives.rs 的各行；interp 的 micro_focus.rs 中的 `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a`、`comp_packed_hrcdrhcdir1z`、`symbolic_characters_from_zero_hrcdrhcdir6w`、`parameter_count_check_hrcdrhcdir51` 和 `names_upper_case_without_preservecase_hrcdrhcdirc9`，以及 micro_focus_probes.rs 的 PROBE14；cobaltite-java 的 micro_focus.rs 中的 `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a` 和 `parameter_count_check_off_hrcdrhcdir51`；cobaltite-cli 的 compile.rs 中的 `parameter_count_check_off_is_not_supported` 和程序 `division-undefined-mf.cbl`。

**运行时指令，第二批（T0216，2026-12-22）。** 审查中的另外四个指令现在接受；页面未规定的情况在程序执行到时拒绝。

- 不带值的 `COMP`（HRCDRHCDIR1Z）：二进制 `COMP` 项目的代码“在数值溢出时以非 ANSI 的方式动作”，页面没有说明是怎样的方式。
  - `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE`（无论有无 `ON SIZE ERROR`）或 `MOVE` 存入放不下的数到二进制项目（`COMP`、`COMP-4`、`BINARY`）时拒绝，`ACCEPT`（`FROM DATE` 等、环境）和 `INITIALIZE ... REPLACING` 也是如此；放得下的数照常存入。对 Micro Focus，`UNSTRING` 到二进制项目和 `ACCEPT` 一行到二进制项目本来就被拒绝（项目“必须是 USAGE DISPLAY”）。
  - 为什么也包括算术以外的存储以及 `COMP-4` 和 `BINARY`，为什么“把 COMP 项目当作 COMP-X 处理”不能定义结果：见 [evidence.md](evidence.md) 的 T0216。
  - 与 `COMP"DISPLAY"` 或 `"PACKED"` 同用时不起作用（“COMP は無効”）；默认为 `NOCOMP`；`$SET` 只能在第一个程序之前（“Initial”）。
  - Java 和编译后的程序不做此检查，因此拒绝带它的程序。
- `NOKEYCHECK`（HRCDRHCDIR3Z）：文件处理程序在 `OPEN` 时不检查索引文件的键，只有指名不匹配的键的输入输出得到 3/9。
  - 这里文件的键就是程序的键。不匹配的键只在 `OPEN` 读文件时以不符合键的记录出现（没有 `DUPLICATES` 的键中同一个值出现两次）；默认的 `KEYCHECK` 在此给出 39。
  - 带 `NOKEYCHECK` 时，`run` 和编译后的程序拒绝这个 `OPEN`，也拒绝 `SORT` 或 `MERGE` 为 `USING` 的文件所做的打开，因为页面没有说明不指名键的输入输出对这样的文件做什么。键匹配的文件和其他 39 与 `KEYCHECK` 相同。
  - `NOKEYCHECK` 允许程序只指名文件的部分备用键（Server Express 4.0 SP2 的 mgfile）。如果文件为其余的键保存了记录顺序，而没有这些键就无法读取，它的 `OPEN` 也被拒绝；否则正常打开。
  - Java 拒绝带它的索引文件。`$SET` 可以放在任何位置，这里在程序之间。
- `SWITCH-TYPE"2"`（HRCDRHCDIR6V）：ISO 2002 的开关，由运行单元的所有程序共享。
  - A 设置的开关，A 调用 B 时 B 能看到；B 设置的，B 返回时 A 能看到；A 结束时仍在活动的程序能看到 A 的设置。
  - “A 结束后再调用 B，A 所做的更改会丢失”，页面没有说明剩下什么：A 结束后被调用的程序读取最后由 A 设置的开关时，`run` 拒绝。
  - 运行包含多个程序时，Java 和编译后的程序拒绝带它的开关 `SET`。`"3"` 仍拒绝；设置 `"2"` 的 `DIALECT"BS2000-OFFLOAD"` 因其他指令仍被拒绝。
- `STICKY-LINKAGE"2"`（HRCDRHCDIR6S）：调用时保留连接节所有记录的链接，包括调用没有传递的参数，但程序处于初始状态（第一次调用或 `CANCEL` 之后）时除外，这时它们没有链接。
  - 页面的示例“正常执行到最后”：`run` 和编译后的程序都如此。Java 在其类的字段中保留链接，用不传参数的调用测试。
  - 从 `BY CONTENT` 传递参数的调用保留下来的链接指向为那次调用做的副本，页面没有说明调用之后它的内容：`run` 拒绝会沿用这个链接的调用；运行中传递副本时，Java 和编译后的程序拒绝这样的程序。
  - `$SET` 只能在第一个程序之前（“Initial”）。
- 测试：
  - options.rs 的 `micro_focus_run_time_directives_t0216` 和 mf_directives.rs 的各行；
  - cobaltite-runtime keyed.rs 的 `unchecked_keys_hrcdrhcdir3z`；
  - interp mf_run_time_directives.rs：`comp_without_value_overflow_hrcdrhcdir1z`、`iso_switches_hrcdrhcdir6v`、`sticky_linkage_2_hrcdrhcdir6s`、`key_check_hrcdrhcdir3z`；
  - cobaltite-java micro_focus.rs 的 `run_time_directives_t0216`；
  - cobaltite-cli compile.rs：`comp_and_iso_switches_are_not_supported` 以及程序 `sticky-linkage-2-mf.cbl` 和 `nokeycheck-mf.cbl`。

**报表的页和 Initial 指令（T0217，2026-12-22）。** `RWHARDPAGE` 现在接受；页面只允许在 COBOL 代码第一行之前的指令，写在其后时拒绝，即使它不改变任何设置。

- `RWHARDPAGE`（HRCDRHCDIR5T）：报表一页的最后一行之后，报表编写器写一个换页符，代替直到页末的空行，因此下一页与 COBOL 85 一样继续。默认为 `NORWHARDPAGE`。
  - 满页之后也是如此：页面对其第一句没有设任何条件。
  - 默认的 `TERMPAGE` 仍用空行填满最后一页直到页末（HRCDRHCDIR6Y）。`RWHARDPAGE` 的换页符是为下一页准备纸张，而报表的最后一页没有下一页；讲最后一页的是 `TERMPAGE` 的页面。
  - 关于 `CODE IS` 的说明不适用：这里 `CODE` 子句被拒绝。
- Initial 指令：Visual COBOL 11.0 有 135 个页面写着“$SET: 最初の行”（125 个）或“初期”（10 个），两者都表示 Initial，意思是只能写在 COBOL 代码第一行之前的 `$SET` 中（HRCDRHCDIR0X，指令的读法）。
  - 这样的指令写在程序之间或程序之中时，连同其页面及该页面的原话一起拒绝，包括其默认值、`NO` 形式和带连字符的名称（`$SET TERMPAGE`、`NOALTER`、`NO-SOURCETABSTOP`）。以前不改变设置时会放行。
  - “$SET: 任意”的指令仍可写在任何位置（`KEYCHECK`，HRCDRHCDIR3Z）。
- 测试：options.rs 的 `micro_focus_late_initial_directives_t0217` 和 mf_directives.rs 中 `RWHARDPAGE` 的行；interp reports.rs 的 `hard_pages_of_micro_focus`；Java 中同样的页（cobaltite-java reports.rs 的 `hard_pages_of_micro_focus_hrcdrhcdir5t`）和编译后的程序（`rwhardpage-hardpg1-mf.cbl`、`rwhardpage-hardpg2-mf.cbl`，自 T0228 起）。
- `DBSPACE"MIXED"`（HRCDRHCDIR2J）自 T0228 起接受，见“Micro Focus 的国家字符和 DBCS 数据项”。`DIRECTIVES-IN-COMMENTS` 自 T0226 起接受，见“注释行中的指令”；`SPZERO` 自 T0232 起接受，见“SPZERO”。

**注释行中的指令（T0226，2026-12-22）。** 接受 `DIRECTIVES-IN-COMMENTS`：它有效时，第 7 列为星号、星号后第一个内容是 `$SET` 的注释行按该 `$SET` 读取。

- 页面原文："$SET can appear anywhere on a line, provided it is the first thing on the line. However, if this directive is set, the $SET statement is processed even if the line is a comment line (asterisk in column 7)"（Object COBOL 4.1 的 cyadir；Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR2S 以及 Server Express 4.0 SP2 内容相同）。
- 默认是 `NODIRECTIVES-IN-COMMENTS`，没有 `DIALECT` 设置它。"$SET: 任意"：来自源程序外部、来自该行之前的 `$SET`（该行之后的不算）、来自注释行中的 `$SET` 都有效，在副本文件中也一样。
- 接受：星号和 `$SET` 之间的空格、第 1 到 6 列的序号、小写、其后的行内注释、固定格式和可变格式。在续行的前一行和续行之间，该行与那里的 `$SET` 行相同。
- 仍为注释行：`*>` 以及 `$SET` 之前有其他文字的行，因为 `$SET` 不再是行中的第一个内容；`$IF`、`$DISPLAY` 等不是 `$SET` 的指令。
- 它有效时拒绝，因为页面没有提到其他注释行：第 7 列为 `/` 的注释行，以及自由格式第 1 列为 `*` 或 `/` 的注释行中第一个内容为 `$SET` 的情况。含有这种行的程序不执行；分析时给出警告。
- 测试：cobaltite-parser micro_focus.rs 和 options.rs 的 `directives_in_comments_hrcdrhcdir2s`，cobaltite-grammars directives.rs 的 `set_in_a_comment_line_hrcdrhcdir2s`，mf_directives.rs 的那一行。

**SPZERO（HRCDRHCDIR64，T0232，2026-12-22）。** 用 `SPZERO` 编译的语句使用 `USAGE DISPLAY` 数字项的值时，`cobaltite run` 把其中的空格当作数字 0；字节仍是空格。手册没有说明的情形，遇到空格时终止程序。查找记录见 [evidence.md](evidence.md#micro-focusspzerot02272026-12-22)。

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

#### Micro Focus 的 FLAG 和框的图标

严格模式下，`FLAG"OSVS"`、`FLAG"DOSVS"` 或 `FLAG"VSC2"` 加上 `FLAGAS"S"` 或 `"E"`（`DIALECT"OSVS"`、`"DOSVS"` 和 `"VSC21"` 到 `"VSC24"` 也会设置它们）会报告手册标为其他方言的语法，例如对 OS/VS COBOL 而言的 `EVALUATE` 或 `CALL` 的 `BY VALUE`（HRLHLHNOTN），范围是全部四个部、报表编写器、内部函数，以及 `COPY` 和 `REPLACE` 的 `LEADING` 与 `TRAILING`；省略的部分（如环境部）也会报告。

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

`reference/micro-focus/boxes/boxes.all.tsv` 的 953 行中，`marked.tsv` 的 586 行就是全部的框；其余 367 行是 13 张不是语法的图和 353 张图（354 行）没有框，2026-12-17 已逐张重看。其中 48 个当时没有标记的框，上面三处现在有了标记，其余的此前已加上，或者是本节写明不需要标记的。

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

#### Micro Focus 的 FLAGSTD、FLAGMIG 和 FLAGCD

`FLAGSTD` 报告不属于 1985 年标准指定级别和可选模块的语法，加上 `O` 时还报告其废弃元素（HRCDRHCDIR3E）；只要它的报告不是错误，就不改变任何东西，`DIALECT"ANS85"` 就是这样，它同时设定 `NOFLAGAS`。

加上 `FLAGAS"S"` 或 `"E"` 并选高级子集 `FLAGSTD"H"` 时，它按取自标准本身的标记（ANSI X3.23-1985 各模块的元素表和附录 C 的废弃元素列表）报告：

- 没有 `R` 时的报表编写器。
- 没有 `D1` 时的调试模块，没有 `D2` 时其第 2 级的 `USE FOR DEBUGGING ON ALL REFERENCES OF`。
- 没有 `S1` 时的段号，没有 `S2` 时的 `SEGMENT-LIMIT`。
- 有 `O` 时的废弃元素（`AUTHOR` 到 `SECURITY` 各段落、`MEMORY SIZE`、`RERUN`、`MULTIPLE FILE TAPE`、`LABEL RECORDS`、`VALUE OF`、`DATA RECORDS`、`ALTER`、`ENTER`、没有过程名的 `GO TO`、`REVERSED`、带字面量的 `STOP`，以及分段模块和调试模块）。
- 不属于标准、手册标框而没有 ANS85 图标的语法，例如第一个段落之前的语句或源文件中的第二个程序。
- Micro Focus 到 12 级为止有通信模块（参见 [communication.md](communication.md)）；没有 `C1` 时报告其元素，没有 `C2` 时报告第 2 级的元素，例如 `ENABLE`、`DISABLE`、`PURGE` 和 `RECEIVE SEGMENT`，有 `O` 时报告 `ENABLE` 和 `DISABLE` 的 `KEY` 短语。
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

`COPY` 的格式 2 到 4 是日立和富士通的语法，Enterprise Developer 和 Visual COBOL 从 5.0 起才有（HRLHLHCOMP02），任何版本中都没有框和图标，所以 `FLAG` 的方言都不报告它们；3.0 和 4.0、Net Express 3.0 到 4.0、Server Express 2.0 到 4.0 和 Object COBOL 4.1 只有格式 1。查找记录见 [evidence.md](evidence.md#mf-copy-formats-icons)。

#### Micro Focus 各级别的指令

Micro Focus 某一级别有哪些指令，取自其手册。一个级别具有其任一产品所具有的。使用低于 24 的 `--dialect MF:n` 时，直接给出的指令（在 `$SET` 中或来自源程序之外）如果该级别的手册中没有，就会被拒绝，理由中写明是哪些手册。有 212 个指令并非所有手册都有（`crates/cobaltite-rules/src/options.rs` 中的 `MF_LEVELS`），例如从 6.0（级别 21）起才有的 `DPC-IN-DATA`，以及级别 12 及以下的手册中都没有的 `INITPTR`、`ACU` 和 `RTNCODE-TYPE`。`MF` 和 `MFLEVEL` 是 `LANGLEVEL` 的旧名字，仍然可以使用。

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
- 级别 16 至 19 用 amc.rocketsoftware.co.jp 上的指令列表（HRCDRHCDIR0W）：16 用 Enterprise Developer 2.1 和 2.2 的，17 用 2.2 Update 1 的，18 用 2.2 Update 2 和 2.3 的，19 用 Visual COBOL 和 Enterprise Developer 3.0、4.0 的（`MF_LEVELS_16_TO_19`，2026-12-17）。
  - 这些列表漏掉了一些指令，例如 2.2 Update 1 及以前的所有 IL 指令和 4.0 的 `DISPSIGN`，所以如果某个指令自己的页面（其在 Visual COBOL 11.0 中的 ID）在其中某个产品的站点上存在，它也算作该级别的指令；有这种 ID 的 101 个指令都这样查过。
  - 如果更改列表（Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0）说某个指令是在晚于有列表的那个产品中新增的，就从那个产品算起：`NATIONAL`、`COMMAND-LINE-LINKAGE` 和 `EBC-COL-SEQ` 从级别 18 的 2.3 Update 2 起（第 72 页）。
  - 因此 `ILPARAMS` 在 16 被拒绝、在 17 不被拒绝，`EOF-1A` 在 17 被拒绝、在 18 不被拒绝，`DISPSIGN` 在 18 被拒绝、在 19 不被拒绝；级别 12 及以下手册中的 `TRUNCALLNAME` 在 2.1 至 2.3 的列表中有，在 3.0 和 4.0 的列表中没有。
- 级别 20 至 24 用这些版本的 Visual COBOL 和 Enterprise Developer 的目录（`mf-toc.html`），级别 24 还用其指令页面。级别 24 和不带级别时，指令就是这些页面上的，页面本身说明哪些不支持。
- 级别 13 至 15（Net Express 5.1 WS2 至 6.0 SP1、Visual COBOL R1）的指令列表这里没有：这里的 Net Express 3.0 至 6.0 和 Server Express 4.0 至 6.0 的手册中都没有，只有级别 12 的 Server Express 4.0 SP2 有（查找记录见 [evidence.md](evidence.md#mf-directives-13-15)）。所以这三个级别的指令是从两头推定的：如果级别 12 及以下的手册和级别 16 的列表都有某个指令，就认为它存在，否则拒绝，拒绝理由中写明这是推定。
- `DIALECT` 等所设置的指令不这样检查，因为它们的列表取自 11.0 的页面。

`FLAGCD` 与 `FLAG` 一起使用时，标记与该方言冲突的指令。它就是这样一个级别 12 及以下的指令：

- Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的指令手册（cyadir）中有它，Server Express 4.0 SP2 的也有（Rocket 镜像上日文手册的 cyadir）。在这些级别它不起作用，除非它和 `FLAG` 一起把这些标记变成错误：严重度为 `S` 或 `E`，或不带严重度而 `FLAGAS"S"` 或 `"E"`。这种情况会被拒绝，因为页面没有列出哪些设定冲突。
- Visual COBOL 和 Enterprise Developer 5.0 至 11.0 的目录以及 11.0 指令的 430 页（HRCDRHCDIR01）中都没有它，所以级别 20 及以上和不带级别时会被拒绝。
- Enterprise Developer 2.1 和 2.2 的指令列表（HRCDRHCDIR0W）中有它，2.2 Update 1 至 4.0 的没有：所以在级别 16，以及被认为具有 12 和 16 共有指令的 13 至 15，它按级别 12 处理，在 17 至 19 则被拒绝。

#### Micro Focus 的其他指令

用于查找源文件和副本、只产生警告，或用于这里没有实现的预编译器和文件的指令（Visual COBOL 11.0 的各页）：

- `COPYSEARCH` 取 `"MF"`、`"RM"` 或 `"RM-EXPANDED"` 决定先在哪个文件夹查找副本（见"副本在哪里查找"）。
- `OSEXT` 不起作用，因为源文件以全名给出；`SHOWPERFORMOVERLAP` 只产生警告 COBCH1663 和 COBCH1664，同样不起作用。
- `LIBRARIAN` 和 `PANVALET` 两个级别都接受；`-INC` 和 `++INCLUDE` 在所在位置包含其文件，与不带 `REPLACING` 的 `COPY` 相同（HRLHLHCOMP0G 至 0I；HRCDRHCDIR8W、HRCDRHCDIR93）：
  - 级别 `"2"`（默认）包含文件；级别 `"1"` 在任何情况下都忽略该语句，不给消息；
  - 文件没有被包含时，`check` 和 `run` 拒绝该程序，与缺少副本的 `COPY` 相同：没有其指令（Micro Focus 不识别它并报错，HRCDRHCDIR8W、93）、找不到文件、关键字不是大写、没有名称、包含自身，以及下面的情况；
  - 名称是关键字后的词；该行其余部分是注释；
  - `TRUNCINC` 截断 `++INCLUDE` 的名称，默认截到 10 个字符；8 到 255 以外的值被拒绝（HRCDRHCDIRCC）；它只能在 COBOL 代码第一行之前设定（“$SET: Initial”，Visual COBOL 12.0 的 BRiMJM_KwBhc0QKOTiep9A、lEF4ca4sYyeWktZC6C4gow），因此之后的 `$SET TRUNCINC` 或 `NOTRUNCINC` 被拒绝；带扩展名且更长的名称不包含，因为页面没有说明扩展名是否也被截断；
  - 在默认的 `INC-FORMAT"PC"` 下，名称中的句点给出扩展名，不再尝试 `COPYEXT`；在 `INC-FORMAT"MAINFRAME"` 下不包含任何文件，因为其页面没有说明 superset.subset 名称对应哪个文件（GUID-EDF17D22）；
  - `++INCLUDE` 按语言参考在第 8 列接受（HRLHLHCOMP0I；Visual COBOL 12.0 的 HETE0En8QamYlmViTKEfDA）；`PANVALET` 的页面说在 A 区或 B 区（HRCDRHCDIR93；12.0 的 J4cMXaAKOg3eOwXUuYa1dg），因此注释行中或程序文本行首的其他列的 `++INCLUDE` 不包含，消息列出这两个页面；在 `PANVALET"1"` 下注释行不给消息；自由格式中页面没有规定，任何列都被拒绝（见 [evidence.md](evidence.md#micro-focus-include-column)）；在其他地方它不是指令；
  - 在默认的 `PANVALET-INCLUDES-IN-COMMENTS` 下，注释行中从第 8 列开始的 `++INCLUDE` 也执行（GUID-5E14B067）；
  - `PANVALET` 与 `LIBRARIAN` 同时指定时，给出程序与大型机不兼容的警告（HRCDRHCDIR93）。
- `PREPROCESS(BASIS)` 被拒绝，源中的 `BASIS`、`INSERT` 和 `DELETE` 也被拒绝：BASIS 机制按行的序号编辑另一个源文件（HRLHLHCOMP0C 至 0F），这里不做。严格模式在设了该指令时接受其语法；该机制只用于固定格式（HRLHLHCOMP0C），严格模式不检查这一点。
- `DB2`（把 EXEC SQL 变为 DB2 LUW 的调用）、`PCOMP`（以用户程序作为预编译器）、`XMLGEN`（为 XML Extensions 生成 XML 模型文件）、`HOSTRW`（报表编写器的文件带 ASA 字符）、`EXECSQL-FLAG`（按 DB2 预处理器或协处理器检查 EXEC 语句）和 `ACUOPT`（ACUCOBOL-GT 编译器的选项）以相应理由拒绝；它们的默认值 `NODB2`、`NOXMLGEN`、`NOHOSTRW` 和 `NOEXECSQL-FLAG` 被接受。

有 `IGNOREEXEC` 时，过程部的 EXEC 语句是注释（Visual COBOL 11.0 的 GUID-BD48A3B0）：无论这个指令来自源文件之外还是来自 `$SET`，解析器都把它们从树中去掉，直到 `NOIGNOREEXEC`。数据部的 EXEC 语句保留。与其他对整个源文件有效的指令一样，它出现在第一个程序开始之后会被拒绝。

`SOURCETABSTOP"n"`（HRCDRHCDIRCE）取 1 到 255，可以来自源文件之外，也可以在第一个程序之前的 `$SET` 中；它把每个制表符用空格填充到下一个制表位，制表位从第一列起每 n 列一个。默认是 `"8"`，即命令行的默认值（IDE 为 `"4"`）。

- 这在读入各行时、在指令和各区域之前完成，取代项目设置的制表符长度和制表位：制表位决定固定格式和可变格式的各个区域，字面量中的制表符也变成空格。
- 制表位和列一样按 `--encoding` 的字节计，所以制表符前一个两字节的字符占到制表位为止的两列（[input.md](input.md#源程序的编码)、[evidence.md](evidence.md#mf-tab-stops-in-bytes)）。
  - 证据是间接的（◐）：该页只说“下一个指定的制表位”，制表符在划分区域之前展开（GUID-66D06BD6），而列是字节（HRCDRHCDIRCH、HRLHLHINTR01U999）。
  - 测试：`tab_stops_count_bytes_of_the_encoding`（apps/cobaltite-cli/tests/input.rs），`tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce`（crates/cobaltite-core）。
- `ALPHA-LIT-CONT"margin"` 给续行字面量补的空格也按同样的列计算：从该行最后一个字符之后的列起，到第 72 列为止。
  - 2026-12-22（T0218）之前，把该字符之后在行内的位置当作它的列，制表符展开过的行因此多补了空格。
  - 测试：`literals_continued_after_tabs_hrcdrhcdirce`（crates/cobaltite-interp/tests/micro_focus.rs），`columns_past_the_end_of_the_line_hrcdrhcdirce`（crates/cobaltite-core）。
- `NO-SOURCETABSTOP` 时制表符不被填充：它占一列，在字面量中保留为 x"09"，这正是该页所说的用途。
- 指定 `--dialect MF` 时，与 `SOURCETABSTOP` 的制表位不同的 `--tab-length`（给出 `SOURCETABSTOP"4"` 时显式的 8 也算）和任何 `--tab-stops` 在所有命令中都被拒绝，而不是不起作用地被忽略。
- 项目以及桌面应用和语言服务器的设置也一样：语法为 Micro Focus 的语法时（`dialect = "mf"`，除非 `syntax` 或规则指定了其他语法），`cobaltite.toml` 中未设置的 `tab-length` 取 `SOURCETABSTOP` 的值（`NO-SOURCETABSTOP` 时为 1），因此列的显示与读取一致；设置为其他值的 `tab-length`（override 中的也算）和任何 `tab-stops` 都被拒绝，设置中与之不同的制表符宽度或制表位也被拒绝。
- `cobaltite detect` 用同样的制表位读入（[dialect-versions.md](dialect-versions.md#detect-如何判定)）。它不再另外尝试每 4 列一个的制表位（那只是 IDE 的默认值），以免命令行构建不会得到的读法决定方言。
- 该页的日文说 `NO-SOURCETABSTOP` 会插入空格，这与该用途相悖；Visual COBOL 8.0 的该页也这样写，更早的手册（Net Express 3.0 到 4.0、Server Express 2.0 和 4.0 SP2、Object COBOL 4.1）没有这个指令。

`ALPHA-LIT-CONT"margin"` 是默认值：续行的字面量保留到第 72 列为止的空格，与标准相同。`ALPHA-LIT-CONT"CR"` 时，字面量在行末结束，只含该行上实际有的空格（Visual COBOL 11.0 的 GUID-134D0D5E：“模拟其他编译器，例如富士通的”）。

- 两者都可以出现在 `$SET` 的任何位置，也可以来自源文件之外。
- 固定格式中，若被续行在第 72 列之后还有文本，`"CR"` 时会被拒绝，因为该页没有说明此时字面量是否一直延续到行末；Visual COBOL 8.0 和 9.0 的英文页以及 NetCOBOL 12.2 的语言参考（1.5.8）也没有更多说明。

`BINLIT"NUMERIC"` 和 `BINLIT"BOOLEAN"`（GUID-9B910ADC）决定 `b""` 字面量是数还是布尔值，在这里不起作用，因为无论哪种，Micro Focus 的这类字面量都被拒绝。

`SOURCE-ENCODING`（GUID-8D8BB85B）和 `RUNTIME-ENCODING`（GUID-12D27CD2）：源文件按项目或 `--encoding` 的设定读取，带 UTF-8 字节顺序标记的文件用 UTF-8 读取（[input.md](input.md#byte-order-mark)），而字母数字数据按这两个指令所定的源文件编码来编码：

- 默认是 `ANSI`；有字节顺序标记时是 UTF（读取时会去掉它；`run` 等命令会在文件中检查它，语言服务器不知道它）；给出 `RUNTIME-ENCODING` 时按它的值，任何 UTF 都对应 UTF-8。
- 两者相同时，字面量的字节就是文件中的字节。
- 两者不同，或者不知道源文件的编码时，字母数字字面量中的非 ASCII 字符会被拒绝，因为这里不知道转换所涉及的系统代码页 `ANSI` 和 `OEM`；ASCII 在所有这些编码中都相同。
- `SOURCE-ENCODING` 接受 `ANSI`、`OEM`、`UTF8` 和 `UTF16`，出现在 `$SET` 中会被拒绝，因为它的页面不允许；`RUNTIME-ENCODING` 接受 `ANSI`、`OEM` 和 `UTF8`，须在第一个程序之前。

#### 关于 Micro Focus 的 FLAG 的补充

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
- 程序名之后的注释项，如 `PROGRAM-ID. P. THIS IS A COMMENT.`（HRLHLHPDFX05IMG；指令 `PROGID-COMMENT`，HRCDRHCDIR94），在其第一个词处报告；它从 B 区开始，第一个词不是 `IS`、`AS` 或属性词，在自由格式中到行尾结束，或者到开始另一个段或部的词之前（自由格式没有 A 区），其他格式中到下一个 A 区的词之前结束（Net Express 3.1，lrpdfx），因此其后 A 区的 `REPLACE OFF.` 仍是语句。
- 功能名为 `C01` 到 `C12`（HRLHLHPDF205）。
- 作为下标的算术表达式（如 `T(I * 2)`）会被报告：使用这些 `FLAG` 时无法定义函数（`REPOSITORY` 段落、原型和定义都会被报告），所以名字后面跟括号而没有 `FUNCTION` 的就是表（HRLHLHCLANU045F004）。
- `NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C` 和 `TEST-NUMVAL-F` 与 `ABS` 一样会被报告：它们的语法图没有框，但页面开头有 `ISO2002`、`ENT` 和 `MF` 图标（Visual COBOL 和 Enterprise Developer 6.0 至 11.0 的 GUID-5166B535、BDDC067E、3BEA678D、65449310）。
- 报表文件描述的 `LABEL` 子句中的数据名在 `VSC2` 下会被报告，因为它们的框只有 `OSVS` 图标（HRLHLHRWRI01IMG，这里全部 18 个版本都相同）。

使用 `FLAG"VSC2"` 时，`VSC2` 的级别会起作用（HRCDRHCDIR76；Object COBOL 4.1 的 cyadir）：

- 级别 1 下，没有条件短语的语句中的显式范围终止符会被报告，例如没有 `ON SIZE ERROR` 的 `END-ADD`；级别 1 和 2 下还会报告 `NOT` 短语、`CLASS` 和 `SYMBOLIC CHARACTERS`，级别 1 下还有 `EVALUATE` 的 `ALSO`。
- `END-IF`、`END-EVALUATE`、`END-PERFORM` 和 `END-SEARCH` 在所有级别下都保留：这些语句带的是条件表达式（Net Express 3.1 的 lrglos），不是条件短语（其示例为 `AT END` 和 `ON SIZE ERROR`），而且 `IF` 的语法图中 `END-IF` 带有 `VSC2` 图标。
- 级别 4 与级别 3 相同：Object COBOL 4.1 和 Server Express 1.0 的该页面如此说明，保留字表中两者的词也相同。英文页面（Reuze 6.0d，以及在网上搜索 `VSC2` 的级别时找到的一个 DOS 版 COBOL 的帮助）对各级别的说明相同。

#### 哪些选项改变程序的行为

| | 改变程序行为的选项 |
| --- | --- |
| IBM | `ADV`、`APOST`、`ARITH`、`CURRENCY`、`DEFINE`、`DISPSIGN`、`DYNAM`、`INITIAL`、`INTDATE`、`LP`、`NSYMBOL`、`PGMNAME`、`QUALIFY`、`QUOTE`、`SSRANGE`、`TRUNC`、`VLR`、`ZWB` |
| Micro Focus | 表下列出的指令 ²⁷，以及它们带 `NO` 的形式 |
| GnuCOBOL | 带 `DYNAMIC` 或 `EXTERNAL` 的 `ASSIGN`、`ODOSLIDE` |

²⁷ 改变程序行为的 Micro Focus 指令：
`ACU-UNDERSCORE`、`ACUCOMMENT`、`ADV`、`ALPHA-LIT-CONT`、`ALPHASTART`、`ALTCOMMENT`、`APOST`、`AREACHECK`、`ARITHMETIC`、`ASSIGN`、`BYTE-MODE-MOVE`、`CASE`、`CHARSET`、`CHECKDIV`、`CHECKREFMOD`、`COBOL370`、`COMMAND-LINE-LINKAGE`、`COMP`、`COMP-1`、`COMP-2`、`COMP-5`、`COPYEXT`、`CURRENCY-SIGN`、`DBCS`、`DBCSSOSI`、`DECLARE`、`DEFAULTBYTE`、`DIALECT`、`DISPLAY`、`DISPLAY-AT`、`DISPLAY-PICU`、
`DOSVS`、`DPC-IN-DATA`、`DPC-IN-SUBSCRIPT`、`DYNAM`、`EBC-COL-SEQ`、`ENTCOBOL`、`EOF-1A`、`EXITPROGRAM`、`EXTINDEX`（级别 12 及以下）、`FASTINIT`、`FCDCAT`、`FDCLEAR`、`FCDALIGN`、`FILESHARE`、`FOLD-CALL-NAME`、`FP-ROUNDING`、`GNTLITLINKSTD`、`HOST-NUMCOMPARE`、`HOST-NUMMOVE`、`HOSTCONTZERO`、`IBMCOMP`、`IDENTIFIERLEN`、`IGNOREEXEC`、`INIT-BY-TYPE`、`INITPTR`、`INTDATE`、`LANGLEVEL`、`LITVAL-SIZE`、`LOCALSOURCEFORMAT`、`MAINFRAME-FLOATING-POINT`、`MAPNAME`、`METHODDEFAULT`、
`MF`、`MFCOMMENT`、`MFSYNC`、`MS`、`MVS`、`NATIVE`、`NORM`、`NSYMBOL`、`NULL-ESCAPE`、`ODOSLIDE`、`OLDBLANKLINE`、`OLDINDEX`、`OLDNEXTSENTENCE`、`OOCTRL`、`OPTIONAL-FILE`、`OS390`、`OSVS`、`P64`、`PERFORM-TYPE`、`PROTOTYPE`、`QUOTE`、`RDW`、`RECMODE`、`REMAINDER`、`REPORT-LINE`、`RESTRICT-GOTO`、`RETRYLOCK`、`RM`、`RM-FILE-ERRORS`、`RTNCODE-SIZE`、`RTNCODE-TYPE`、`RUNTIME-ENCODING`、
`SAA`、`SEG`、`SEQUENTIAL`、`SIGN`、`SIGNDISCARD`、`SORTTYPE`、`SOURCE-ENCODING`、`SOURCETABSTOP`、`SSRANGE`、`STICKY-LINKAGE`、`STICKY-PERFORM`、`SYNC`、`SYSPUNCH`、`TRACE`、`TRUNC`、`TRUNCALLNAME`（级别 12 及以下）、`TRUNCCALLNAME`、`TRUNCCOPY`、`VSC2`、`WRITELOCK`、`WRITETHROUGH`、`XOPEN`、`ZEROLENGTHFALSE`、`ZWB`，以及它们带 `NO` 的形式。

- Micro Focus 的 `DIALECT"x"` 设定该方言页面列出的指令（HRCDRHCDIR2P），每条都如同单独给出。`DIALECT"MF"` 和 `DIALECT"ANS85"` 可以使用；其他方言会被拒绝，并指出其页面中第一条不受支持的指令。`DIALECT"MF"` 把各指令设为默认值，但它的页面既没有 `NOTRUNCCALLNAME` 也没有 `NODPC-IN-SUBSCRIPT`，这两条就保持原样。`DIALECT"SAA1"` 和 `"SAA2"` 在 Visual COBOL 和 Enterprise Developer 中没有页面；它们设定 Server Express 1.0、2.0 和 2.2 SP1 的 cyadir 中所列的指令（三者相同），其中有 `ODOOSVS`，因此被拒绝。
- Micro Focus 的 `SIGN`（HRCDRHCDIR61）：
  - 有 `SIGN"EBCDIC"` 或 `SIGN"IBM"` 时，不分离的区位数项的符号按 DISPLAY 格式的表（HRLHLHCLANU933）放在数字里：正数为 `{` 及 `A` 至 `I`，负数为 `}` 及 `J` 至 `R`（规则 `storage.embedded-sign`）。`NUMERIC` 测试在那个位置只接受这些字符，因为它要求有效的符号（HRLHLHPDF60H），所以此时没有符号的数字不是数字项。带 `SIGN"ASCII"` 符号的数字也能读，因为页面说运行时系统会这样做。
  - `SIGN"LEADING"`、`"TRAILING"` 或 `"INCLUDED"`、`"LEADING-SEPARATE"`、`"TRAILING-SEPARATE"` 或 `"SEPARATE"` 决定没有 `SIGN` 子句的项的符号位置，除非有 `NUMERIC SIGN`（规则 `storage.default-sign`）。
  - `CHARSET"ASCII"` 设定 `SIGN"ASCII"` 和 `DEFAULTBYTE"32"`（HRCDRHCDIR1T）。
  - 页面完整说明了 `ncr` 和 `vax`：符号与 `EBCDIC` 相同，但正的 `COMP-3` 项为 `x"B"`（`ncr`），无符号的为 `x"C"`（`vax`）。
  - 对 `acu`、`mbp` 和 `realia`，页面没有给出字符，但其措辞与 ACUCOBOL-GT 的选项 `-Dca`、`-Dcb` 和 `-Dcr` 相同，而 ACUCOBOL-GT 的 Reference Manual（8.1.3，5-69 和 5-70）给出了它们：正数为数字本身，负数为 `}` 及 `J` 至 `R`（`acu`）、数字加 `x"40"` 即 `@` 及 `A` 至 `I`（`mbp`），或数字加 `x"20"` 即空格及 `!` 至 `)`（`realia`）；`acu` 下正的 `COMP-3` 项为 `x"F"`。这里采用这些。
  - 页面还说运行时系统能读其他约定的符号，但 `mbp` 除外：除 `ASCII` 和 `mbp` 外，也读 `ASCII` 的符号；除 `ncr` 外，`x"B"` 是负的 `COMP-3` 符号，与页面对 `ASCII` 的说明一致。
  - Java 拒绝 `ASCII` 以外的所有符号约定。
- Micro Focus 的 `CHARSET"EBCDIC"`（HRCDRHCDIR1T；Server Express 2.0 的 Programmer's Guide to Writing Programs 第 8.11 节，prnals）：数据和字面量是 EBCDIC，与“用大型机编译器在 EBCDIC 环境中编译时完全相同”，只在离开程序的地方转换为 ASCII。
  - 它立即设定 `DEFAULTBYTE"0"`，所以没有 `VALUE` 的数据是低值；并在最后设定 `SIGN"EBCDIC"` 和 `NATIVE"EBCDIC"`，之后的指令不能改变它们。
  - 代码页是默认 `MFCODESET"0437"` 的：EBCDIC CCSID 37 和 PC 代码页 437（Visual COBOL 8.0 的 HHDATHCONF03）。转换表是 IBM CDRA 中这两个代码页的表：包 `002501B5`，文件 `01B50025.S-RC-D` 和 `002501B5.S-RC-D`，变体 `S-RC-D`（往返，CDRA 的默认），取自 IBM 的 `cdctables.zip`，下载于 2026-12-17（SHA-256 见 [reference](../../reference/README.md) 和 [charset.rs](../../crates/cobaltite-runtime/src/charset.rs)）。
  - 两张表互为逆表，所以 256 个字节都能转换，并原样转换回来；0x7F 以上的“ASCII”是手册所说的代码页 437（8.11）。
  - 含 ASCII 以外字符的字面量被拒绝，因为手册把源程序当作该代码页，而 UTF-8 源程序中的这些字符对应它的哪些字符，这里无从得知。
  - 字面量、表意常量、`VALUE` 以及运行时生成的内容（如填充用的空格和数的数字）都是 EBCDIC：`"A"` 是 `X"C1"`，`SPACE` 是 `X"40"`，`ZERO` 是 `X"F0"`。十六进制字面量就是它给出的字节。
  - 区位数的数字是 `X"F0"` 至 `X"F9"`，符号像大型机一样在数字里：正数为 `X"C0"` 至 `X"C9"`，负数为 `X"D0"` 至 `X"D9"`（HRLHLHCLANU933）；分离的符号是 `X"4E"` 或 `X"60"`。此时不读带 `SIGN"ASCII"` 符号的数字，因为 `SIGN` 只对 ASCII 数据这样说。
  - 字符按字节比较，即 EBCDIC 的顺序：小写字母、大写字母，然后是数字（8.11.3）。`ALPHABET … IS NATIVE` 就是这个顺序；此时 `STANDARD-1`、`STANDARD-2` 和 `ASCII` 被拒绝。
  - `DISPLAY` 和带字面量的 `STOP` 把显示的内容转换为 ASCII，`ACCEPT` 把得到的内容转换为 EBCDIC，对数也是如此。项中的程序名在 `CALL`、`CANCEL` 和 `SET … TO ENTRY` 时转换；字面量就是名字本身。
  - 输入描述给程序的内容和所有数据一样是 EBCDIC，`run` 和编译后的程序相同：
    - `parm`、`parameters` 以及不存在的程序通过 `calls` 设置的内容：文本会转换，放进组项和编辑项时也一样，`rest = "spaces"` 是 `X"40"`；
    - 数按 `MOVE` 的方式放入：区位数字是 `X"F0"` 到 `X"F9"`，符号用 IBM 的方式，压缩数和二进制数保持原样；`{ hex = … }` 给出字节本身；
    - 含 ASCII 以外字符的文本在第一个程序开始之前就被拒绝，和字面量一样。
  - 行顺序文件、用 `ADVANCING` 写的文件和打印机的记录在磁盘上是 ASCII：`READ` 之后转换，`WRITE`、`REWRITE` 和报表的行在写之前转换（8.11.1）。所以末尾空格的省略、制表符变为空格、控制字符前加 NUL 都和 ASCII 记录一样：`X"05"` 写成 NUL 和制表符。`FILE STATUS` 和所有数据一样是 EBCDIC；文件名不论是字面量还是在项中，都转换为 ASCII。
  - “Both the called and the calling programs must be compiled with the same setting for the CHARSET directive”（8.11.1）。所以一次运行只有一种字符集，`run` 和编译后的程序拒绝两种都有的程序。
  - DISPLAY 格式的表（HRLHLHACHA01）中，`X"C0"` 和 `X"D0"` 在 Net Express 3.1、Visual COBOL 8.0 和 11.0、Enterprise Developer 11.0 的手册里是 `(` 和 `)`，在 Object COBOL 4.1 和 Server Express 2.0 的手册（lracha）里是 `{` 和 `}`。我们采用 `{` 和 `}`：符号表（HRLHLHCLANU933）对这两个字节给出的是它们，CDRA 也是如此，而 `(` 和 `)` 在 CCSID 37 中是 `X"4D"` 和 `X"5D"`。
  - 索引文件：8.11.3 把 “writing data to indexed files” 列为 EBCDIC 顺序会影响的地方，而 `NATIVE` 页面（Visual COBOL 11.0 的 HRCDRHCDIR4I）说 “索引ファイルの場合は、キーが常に ASCII 照合順序で並べられています”（索引文件的键总是按 ASCII 顺序排列）。我们的理解是：`NATIVE` 页面说的是 ASCII 数据加 `NATIVE"EBCDIC"`，8.11.3 说的是 EBCDIC 数据；两种情况下键都按其存储的字节排序，而在 `CHARSET"EBCDIC"` 下这些字节是 EBCDIC。其他文件的记录保持原样，即 EBCDIC：“data accessible to the user (such as file records and Working-Storage) should always appear exactly as on the mainframe”（8.11.1）。
  - `SORT` 和 `MERGE` 按字节即 EBCDIC 的顺序排列字符，按值排列数；它们填充记录用的是 EBCDIC 空格。
  - 编辑项按 ASCII 的方式生成后再转换：符号、小数点、空格、货币符号、星号和插入的字符都是 EBCDIC，从编辑项 `MOVE` 时也按此读取。
  - 内部函数处理相同的 ASCII 字符并给出 EBCDIC 字符，例如 `UPPER-CASE`、`NUMVAL` 和 `CURRENT-DATE`；`ORD`、`CHAR`、`MAX`、`MIN`、`ORD-MAX` 和 `ORD-MIN` 取字节本身，按 EBCDIC 的顺序（`ORD("A")` 是 194），`HEX-OF` 和 `BIT-OF` 以及 `HEX-TO-CHAR` 和 `BIT-TO-CHAR` 的结果也是如此。`NUMVAL-C` 的货币符号是程序的货币符号，和字面量一样是 EBCDIC。
  - 目前拒绝并给出原因的有：national 项和 DBCS 项（包括 `NATIONAL-OF` 和 `DISPLAY-OF`），程序得到命令行时的 `COMMAND-LINE-LINKAGE`（没有手册说明命令行是否转换，见[证据](evidence.md#micro-focus-command-line-linkage-with-charsetebcdic)），Micro Focus 对 `ACCEPT` 和 `DISPLAY` 的扩展（8.11.2 说对 EBCDIC 数据不支持），屏幕，通信模块，`EXEC SQL`，读取输入描述或写到输出的 `EXEC CICS` 命令，`EXEC DLI`，XML 和 JSON，对象和调试。`EXEC CICS` 的其他命令连同 EIB 以 EBCDIC 运行（[CICS](cics.md#charsetebcdic)）。Java 拒绝 `CHARSET"EBCDIC"`。没有它的 `NATIVE"EBCDIC"` 被拒绝，因为那会按 EBCDIC 顺序比较 ASCII 字符；`CHARSET"ASCII"` 立即设定 `NATIVE"ASCII"`（HRCDRHCDIR4I）。
  - 设定它的方言（`DIALECT"OSVS"`、`"DOSVS"`、`"VSC21"` 到 `"VSC24"`、`"COBOL370"` 到 `"COBOL372"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"` 和 `"BS2000"`）设定其页面上的指令，并和所有 `DIALECT` 一样，以其中第一个不支持的指令为由被拒绝：`DIALECT"OSVS"` 是 `NOANS85`，`DIALECT"MVS"` 是 `COBFSTATCONV`。只有其页面上的每个指令都被支持时才接受该方言（HRCDRHCDIR2P）。逐一检查的结果（2026-12-17；由 options.rs 中的测试 `micro_focus_dialects_and_what_keeps_them_refused` 固定）：`ACU`、`ANS85` 和 `MF` 被接受。其余的因以下指令被拒绝（各自的拒绝理由和搜索记录见下文）：
    - 其中最接近的 `"VSC23"`、`"VSC24"`、`"COBOL370"` 至 `"COBOL372"`、`"ENTCOBOL"` 和 `"OS390"`：仅因 `COBFSTATCONV`、`HOSTFD`、`INDD` 和 `OUTDD`。
    - `"VSC21"` 和 `"VSC22"`：还因 `NOANS85`。
    - `"OSVS"` 和 `"DOSVS"`：还因 `NOANS85` 和 `ODOOSVS`。
    - `"MVS"`：还因 `PERFORM-TYPE"MVS"` 以及与 `FLAG"MVS"` 同用的 `FLAGAS"S"`。
    - `"ISO2002"`：因 `NOANS85` 和 `ISO2002`。
    - `"BS2000"` 和 `"BS2000-OFFLOAD"`：因 `NOANS85`、`BS2000`、`ISO2002`、与 `FLAG"BS2000"` 同用的 `FLAGAS"S"` 以及 `SWITCH-TYPE"3"` 或 `"2"`。
    - `"SAA1"` 和 `"SAA2"`：因 `COMS85`、`FLAGCD"W"`、`NESTCALL`、`NOCOBOLDIR` 和 `ODOOSVS`（`"SAA1"` 还因 `NOANS85`）。
    - `NESTCALL`、`NOCOBOLDIR` 和 `SWITCH-TYPE"2"` 被拒绝但没有理由，也未调查，因为它们都只与有拒绝理由的指令（`ODOOSVS`、`BS2000`）一起出现。
- Micro Focus 的 `FDCLEAR`（HRCDRHCDIR35）：在程序之前设定时，`FDCLEAR` 或 `FDCLEAR"1"` 在每次 `WRITE` 之后用 `DEFAULTBYTE` 的字节填满文件的记录区，`SAME RECORD AREA` 中的文件除外，页面把它们排除在外。`FDCLEAR"2"` 还在第一次 `OPEN` 之后清空记录区，它被拒绝，因为页面没有说明那是文件的第一次 `OPEN` 还是运行中的第一次；`FDCLEAR"3"` 也被拒绝，因为页面没有说明哪些文件是打印文件。这里的副本中只有 Visual COBOL 11.0 有带数字的这一页；Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1（cyadir）的 `FDCLEAR` 没有数字，也没有别的页面说明什么是打印文件：`ASSIGN-PRINTER`（HRCDRHCDIR1E）和 `FILETYPE"11"` 的大型机打印文件（HRCDRHCDIR37，Object COBOL 4.1 的 fhexfh）都没有说就是它所指的。
- 严格模式下，Micro Focus 的指令 `COBOL370`、`ENTCOBOL`、`MVS`、`OS390`、`SAA`、`ISO2002`、`BS2000` 和 `XOPEN` 保留保留字表（HRLHLHARES01U005）中 `C370`、`ENT`、`MVS`、`OS390`、`SAA`、`I2`、`BS` 和 `XO` 各列的词，与 `OSVS`、`DOSVS` 和 `VSC2` 保留各自的词一样；不带级别的 `COBOL370` 和 `SAA` 是级别 2（HRCDRHCDIR8L、97）。
  - 无论对应的 `DIALECT` 是否被拒绝，保留字都按其页面设定（HRCDRHCDIRB0 到 BC）：`DIALECT"MF"` 的页面没有 `MVS`、`ISO2002` 和 `BS2000`，所以它们保持原样。
  - `XOPEN` 的级别是 3 和 4（HRCDRHCDIR7E），`XO` 列的级别是 1 和 2，但该列每个词都同时有这两个级别，Net Express 4.0 的该列（lrares）也没有级别，所以级别不影响保留字。`XOPEN` 无论是否在严格模式下，还会立即设置 `RTNCODE-SIZE"4"`（HRCDRHCDIR7E）；3 和 4 以外的级别被拒绝。
  - `MS` 保留 `MS` 列的词。`MS` 的级别是 1 和 2，该列也一样，其中 33 个词只属于级别 2；不带级别的 `MS` 等于 `MS"2"`，`IBM-MS` 和 `PC1` 等于 `MS"1"`（Visual COBOL 8.0 的 HRCDRHCDIR4H，这里只有它有该页面；11.0 的 3L 和 52）。
  - `DG` 没有级别（HRCDRHCDIR2O）。
  - 这两列在 Visual COBOL 和 Enterprise Developer 6.0 到 11.0 中相同；3.0 到 5.0 多出 SQL 类型名和一些屏幕用词；Net Express 3.0 到 4.0、Server Express 2.0 和 Object COBOL 4.1 把 `MS` 的词都标为 `MS2`，也没有 `DG` 列。`DIALECT` 的各页面都有 `NOMS`、`NOIBM-MS`、`NOPC1` 和 `NODG`。
  - 执行程序时 `DG` 被拒绝，因为它为 Data General Interactive COBOL 1.3 所改变的内容（如开关 A 到 Z 和文件的锁）这里没有实现（HRLHLHDDGI01）。
  - 无论是否在严格模式下，`DG` 也不保留任何词：该章在这里的所有版本中都这样说（Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的 HRLHLHDDGI01，Server Express 4.0 SP2 的 lhddgi01）。保留字表从 Visual COBOL 3.0 起有 `DG` 列，但表的图例（为其他每个代码写明对应的指令）在这里的任何版本中都没有 `DG`（Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的 HRLHLHARES01U005），Enterprise Developer 2.1 至 2.3、Net Express 3.0 至 5.0、Server Express 2.0 至 4.0 SP2 和 Object COBOL 4.1 的表也没有这一列；因此该列表示的是 Data General Interactive COBOL 的词，而不是该指令的作用，两页并不矛盾。
- `MS`、`MS"2"`、`IBM-MS` 和 `PC1` 设定 `DEFAULTBYTE"0"` 和 `ACCEPTREFRESH`（Visual COBOL 8.0 的 HRCDRHCDIR4H，Object COBOL 4.1 的 cyadir）。它们的其他改变写在语言参考的 Microsoft COBOL 一章（HRLHLHDMSO01，Visual COBOL 和 Enterprise Developer 5.0 到 11.0 中相同，以及 Net Express 5.0 的 lhdmso01），`run` 和 `java` 按以下方式实现：
  - `COMP` 等于 `DISPLAY`。最多四位且没有小数的 `COMP-0` 等于 `PIC S9(4) COMP`，否则等于 `DISPLAY`。五位的从级别 19 起以及没有级别时（`--dialect MF:n`）等于 `DISPLAY`，低于 19 则被拒绝，因为级别 12 的书互相矛盾（见下）。
  - 寄存器 `LIN` 和 `COL` 是 `PIC S9(4) COMP`。位置 `(LIN + 2, COL - 1)` 可以是寄存器、名字或整数，各自可以加上或减去一个整数。
  - 带屏幕短语的 `ACCEPT` 和 `DISPLAY` 把组项当作一个基本项，没有位置时从光标处开始；屏幕节中的项仍从第 1 行第 1 列开始。`ERASE` 从光标处起清除。
  - 不带 `UPDATE` 的 `ACCEPT` 开始时字段里是空格，而不是数据项的值，结束时数据项得到字段中的内容。对数值字段或编辑字段，该章没有说明这时得到什么，所以 `run` 拒绝不带 `UPDATE` 的这种 `ACCEPT`。`LENGTH-CHECK` 隐含 `EMPTY-CHECK`。
  - 有 `ACCEPTREFRESH` 时（HRCDRHCDIR10），在 `ACCEPT` 屏幕节的屏幕之前，`USING` 的每个数据项被移入其字段，只有 `TO` 的字段被设为空格或零。同时有 `FROM` 和 `TO` 的字段被 `run` 拒绝，因为该页没有说明以哪个为准。
  - `MS` 的颜色 0 到 15（8 到 15 在前景加高亮、在背景加闪烁）、`SPECIAL-NAMES` 中的 `PRINTER IS` 和 `SWITCH-n` 原本就已支持。不带字符的 `PROMPT` 与以前一样显示空格。`EXHIBIT`（在 `MS` 下默认是 `NAMED`）对 Micro Focus 仍被拒绝。
  - `UNLOCK` 释放 `LOCKING IS MANUAL` 的锁（Server Express 4.0 SP2 的 atamso），即运行单位在该文件上持有的所有锁（Visual COBOL 11.0 的 HRLHLHPDFC0A）；只有一个运行单位，所以它只把状态设为 `00`。文件必须已打开，否则运行结束，因为该页没有说更多。`UNLOCK` 的页面是 Micro Focus 本身的，所以没有 `MS` 时也是如此。
  - `MS"2"`（Microsoft COBOL V2）为 `SELECT` 和 `OPEN` 加上 `LOCKING IS EXCLUSIVE`、`MANUAL` 或 `AUTOMATIC`（`NO LOCKING` 等于 `EXCLUSIVE`）；顺序文件只能有 `EXCLUSIVE`，其他值会被报告。`READ` 的 `WAIT` 以及 `START` 的 `LOCK` 和 `WAIT` 在运行时不起作用。这里同一时间只运行一个程序，所以锁定方式也不起作用。
  - 没有位置也没有屏幕短语的 `DISPLAY` 和 `ACCEPT` 仍是控制台的。在终端上输出相同。
  - Server Express 4.0 SP2 的“Language Reference – Additional Topics”第 11 章（`atamso.htm`，日文）有 HRLHLHDMSO01 的规则，但有两处不同：
    - 它把不超过 `S9(5)` 的 `COMP-0` 变成 `PIC S9(4) COMP`，它的消息 1213（`emsynt.htm`）也是如此；而同一级别的英文页面（Net Express 5.0 和 Server Express 4.0 SP2 的 lhdmso01）以及 Visual COBOL 3.0 到 11.0 的 HRLHLHDMSO01U906 写的是 `S9(4)`。因此五位的从级别 19（Visual COBOL 3.0）起以及没有级别时等于 `DISPLAY`，低于 19 则被拒绝：级别 12 两种说法都有，级别 13 到 18 以及 12 以下这里没有这样的页面。
    - 另外，在 `LOCKING IS MANUAL` 下，它说 `UNLOCK` 释放所有锁，这已经实现（见上）。
    - 它没有说明不带 `UPDATE` 的数值字段、同时有 `FROM` 和 `TO` 的字段，也没有 `BACK` 和 `FORE`。网上也搜索过这些（2026-12-17），找到的有 Visual COBOL 2.3 到 6.0 的 HRLHLHDMSO01U909、2.3 到 4.0 的 HRCDRHCDIR10 和 3.0 到 9.0 的 HRLHLHDMSO01U906 等；结论没有改变（查找记录见 [evidence.md](evidence.md#mf-ms-web-search)）。
- Micro Focus 不保留 `COLUMNS`（HRLHLHARES01U005），其报表编写器也只有 `COLUMN NUMBER`（HRLHLHRWRI0S）。级别号之后、后面紧跟整数的单词不被当作名称，所以报表中的 `05 COLUMNS 1 PIC X` 是 ISO 2002 的列子句，由严格模式报告，而不是解析错误；`05 COLUMNS COLUMN 1 PIC X` 和 `05 COLS COLUMN 1 PIC X` 则声明 `COLUMNS` 和 `COLS`。
- Visual COBOL 11.0 把 `MFLEVEL` 和 `MF` 改名为 `LANGLEVEL`，`MFCOMMENT` 改为 `ALTCOMMENT`，`MFSYNC` 改为 `SYNC`，并把 `ARITHMETIC`、`COPYSEARCH`、`DIALECT`、`FLAG`、`FP-ROUNDING`、`PERFORM-TYPE`、`SIGN` 的值 `"MF"` 改为 `"ROCKET"`；旧名称仍可使用，作用相同（12.0 的 Cumulative Changes 第 28 页 "What was new in 11.0"）。新名称按旧名称处理。`SIGN"MF"` 即 `SIGN"ASCII"`（HRCDRHCDIR61）。`FP-ROUNDING` 的页面（HRCDRHCDIR8R）没有值 `"MF"`，`COPYSEARCH` 不支持，所以无论用哪个名称都仍被拒绝。
- Micro Focus 的 `CHECKDIV"ACOS"`（HRCDRHCDIR1U；只有 Visual COBOL 11.0 的页面提到它，Server Express 2.0 和 ReUZE 6.0 的页面没有，网上也没有找到更多内容）：在没有 `ON SIZE ERROR` 的 `DIVIDE` 中，除数为零时商和余数都取被除数的值；没有 `GIVING` 的 `DIVIDE ... INTO` 保持其目标（即被除数）不变（规则 `run.division-by-zero = "dividend"`）。有 `ON SIZE ERROR` 时照常是尺寸错误。其他语句（如 `COMPUTE` 或条件）中没有 `ON SIZE ERROR`、除数又不是非零字面量的除法被拒绝，因为页面只说了商和余数。
- 12.0 新增的 `CHECKDIV"ILZERO"` 被拒绝：12.0 的 `CHECKDIV` 页面（Z6vC1BSsRIsd7rmAXRBZ4A，2026-12-22 获取）和其发行说明都只说它用于“编译为 JVM COBOL 代码时”（没有 `ON SIZE ERROR` 时除以零的结果为 0）。8.0 和 11.0 的 `CHECKDIV`（HRCDRHCDIR1U）和 `TRUNC`（HRCDRHCDIR73）页面既没有它，也没有 `TRUNC"ACU"`。
- `TRUNC"ACU"` 只出现在 `DIALECT"ACU"` 和 `ACU` 设定的指令中（8.0 的 GUID-338E190E、11.0 的 GUID-04C1CFF2），以及 12.0 的说明中：从 12.0 起，`MOVE` 到 `COMP-5` 项时按十进制截断（累积变更第 23 页）。
  - 它设定 `run.comp-5-moves = "picture"`：`MOVE`（也包括 `MOVE CORRESPONDING` 和函数的 `MOVE`）把数截断到 `COMP-5` 项图形的位数；算术运算不截断。
  - 对于 `COMP`、`BINARY` 和 `COMP-4`，Micro Focus 没有页面说明它做什么。不带截断选项的 ACUCOBOL-GT 采用“full ANSI COBOL rules”，每个数据项只容纳到其图形为止的数（extend 9.2.5、10.0.1 和 10.5.1 的 Truncation Options，BKUSUSCOMPUS2.2.10.1；Visual COBOL 3.0 和 6.0 的 GUID-FEFEB219 列出了这些选项，但没有默认值），所以它设定 `run.binary = "picture"`，与 `TRUNC"ANSI"` 相同。
  - 这两条规则都标为 open：前者在 12.0 之前并非如此，而 12.0 与 11.0 的级别相同；后者只是取自 ACUCOBOL-GT。
  - `MOVE` 到这样的数据项、同时又到同一记录中的其他数据项时会被拒绝，因为该项在其他项之后才得到它的数。
- `DIALECT"ACU"` 设定的指令中（GUID-04C1CFF2）：`COMP1"BINARY"` 使 `COMP-1` 项成为 `S9(4) COMP`，与其图形无关，即“ACUCOBOL-GT 和 RM/COBOL 的行为”（GUID-45C29E5B；规则 `storage.comp-1 = "s9(4)-comp"`）；`COMP6"1"`、`"2"` 和 `"3"` 只改变 `COMP-6` 项（HRCDRHCDIR21），而 Micro Focus 的 `COMP-6` 项会被拒绝；有 `DISPLAY"CRT"` 时，不带 `UPON` 的 `DISPLAY` 如同带 `UPON CRT`（GUID-4A9B6F3D），直到 `DISPLAY"CONSOLE"`。其页面允许 `$SET DISPLAY` 出现在任何位置；在程序之内它会被拒绝，与其他对整个程序有效的指令一样。有 `IDENTIFIERLEN"n"` 时，名称只有前 30 或 31 个字符、或前 62 或 128 个字节有效（GUID-E0DE015B；默认为 128），因此只在其后才不同的名称会成为同一个：数据项、条件、索引、常量、文件、段落或节的名称以及其他名称若更长，会被拒绝，而不是截断。解析器接受任意长度的字，所以在默认值下 100 个字符的名称也可以使用。
- 名称的最大长度由规则 `names.length`（按字符计）给出，在解析之后检查，因为解析器接受任意长度的字：IBM 为 30（“The maximum size of a COBOL user-defined word is 30 bytes”，6.4）、Fujitsu（B1WD-3304-05ENZ0）和 1985 年标准（IV-5）为 30；Hitachi 为 31（拡張仕様編第 24 章，3021-3-605-60）；GnuCOBOL 为 63，用 cobc 3.2 实测，`-std=ibm`、`mf`、`acu`、`rm`、`gcos`、`mvs`、`bs2000` 和 `realia` 也是如此，`-std=cobol85` 则为 30。更长的名称是程序的错误。对于 Micro Focus，改用 `IDENTIFIERLEN`。
- 有 Micro Focus 的 `ACU-UNDERSCORE` 时（`DIALECT"ACU"` 和 `ACU` 会设定它），COBOL 字中的下划线就是连字符（GUID-EBF6F038），所以 `WS_A` 就是 `WS-A`，保留字也是如此，例如 `WORKING_STORAGE`。其页面说的是 COBOL 字，所以字面量以及 `EXEC` 与 `END-EXEC` 之间的内容保持原样，`COPY` 中的名称也一样，因为它们先被处理。它从设定之处起有效，直到 `NOACU-UNDERSCORE`。
- 有 Micro Focus 的 `ACUCOMMENT` 时（`DIALECT"ACU"` 和 `ACU` 也会设定它），指示区中有 `|` 的行是注释行，自由格式中则是第一列有 `|` 的行；`$SET` 可以在任何位置打开或关闭它。其页面（GUID-200F1867，网上有 Visual COBOL 2.3 至 7.0 的版本；这里只有 Enterprise Developer 5.0 至 11.0 和 Visual COBOL 5.0 至 11.0 的目录中有它）说的是“lines of code starting with a pipe”，没有说哪一列。ACUCOBOL-GT 只在终端格式中有 `|`，它在字面量之外的任何位置开始标识区，即直到行尾的注释（8.1.3 版 Reference Manual 的 2.2.2），而 Micro Focus 的终端格式没有它（GUID-E09B1605）。这里取指示区，因为其他注释行也在那里标记；其他位置的 `|` 不被接受，编译会失败。
- `REMAINDER"1"`（默认）按“ANSI 85 的算法”计算余数，`REMAINDER"2"` 则用带符号、位数足够的辅助商，与 IBM 的编译器相同（HRCDRHCDIR96）。按 `DIVIDE` 的规则，这个商就是 identifier-3（HRLHLHPDF80E）；ANSI X3.23-1985 规定，它是编辑项或带 `ROUNDED` 时，用与 identifier-3 位数、小数点位置和有无符号相同的字段，截断而不舍入（VI-81）。
  - 因此用 `"1"` 时，`Q PIC 9` 的 `DIVIDE -7 BY 2 GIVING Q REMAINDER R` 得到 `Q` 3、`R` -13，`DIVIDE 100 BY 3` 得到 3 和 91；用 `"2"` 时为 -1 和 1。
  - 这就是规则 `run.remainder`（`"stored-quotient"` 或 `"whole-quotient"`），`ISO1985` 取 `"stored-quotient"`。
  - `COMP-5`、`COMP-X` 或不带 `TRUNC` 的 `COMP` 中的商可以比其图形位数多，用 `"1"` 且不带 `ROUNDED` 时这样的 `DIVIDE` 会被拒绝。
  - cobc 3.2 在 `-std=default`、`ibm`、`mf` 和 `cobol85` 下都用整个商（-7 / 2 存入 `PIC 9` 时 `R` 为 -1），与以前相同；IBM 的手册只说“the quotient”（Enterprise COBOL 6.4 Language Reference 第 338 页 DIVIDE），所以对 IBM 用整个商是 open 的。
- 在默认的 `NOIBMCOMP` 下，Micro Focus 的 `SYNCHRONIZED` 只起说明作用：“When NOIBMCOMP is specified, the SYNCHRONIZED clause is treated as documentary only”（HRLHLHPDF40N；Object COBOL 4.1、Net Express 3.0 和 Server Express 2.0 的 lrpdf4，以及 Server Express 4.0 SP2 和 Net Express 5.0 的 lhpdf40n 也这样说），在字节存储模式下它没有效果（Server Express 4.0 SP2 的 lhclan）。因此没有项会得到松弛字节。
  - Visual COBOL 和 Enterprise Developer 3.0 与 4.0 的日文版 HRLHLHPDF40N 说的正相反，日文版 HRLHLHCLANU936 则说该子句“启用”字存储模式，而英文是“if word-storage mode is enabled”才对齐：两处都是误译。
  - `IBMCOMP` 打开字存储模式：`COMP` 和 `COMP-5` 项按位数占 2、4 或 8 字节（lhclan 的表 5，HRLHLHCLANU935），`COMP-X` 项不变（HRLHLHCLANU943），带 `SYNC` 的项从记录开头算起放在与其大小相同的边界上（“S9(5) ... would be aligned to the next nearest 4-byte boundary”，HRLHLHCLANU936）；含这种项的表，其每次出现会被填充，如 HRLHLHCLANU938 的图所示：16 字节的出现从 2 和 18 开始，记录共 50 字节。
  - 在 `IBMCOMP` 下，带 `SYNC` 的 `POINTER`、`PROCEDURE-POINTER`、`PROGRAM-POINTER`、`INDEX`、`COMP-1`、`COMP-2` 和 `OBJECT REFERENCE` 项不确定，没有偏移：指针之前“padding bytes can be generated”（HRLHLHCLANU944、945、GUID-1DBCBAE5），但没有页面说有几个，其他几种则什么也没说。
  - `ALIGN"n"` 只把 01 级和 77 级项放在内存的边界上（HRCDRHCDIR14），所以不改变记录中的偏移。
  - `MFSYNC`（Visual COBOL 11.0 起名为 `SYNC`）把带 `SYNC` 的 2、4、8 字节 `COMP`、`COMP-X` 和 `COMP-5` 项放在与其大小相同的边界上，最多到它的值：2、4（不带值时也是 4）或 8（HRCDRHCDIR83，只有 Visual COBOL 11.0 有这一页；默认为 `NOMFSYNC`）。它没有说其他大小，也没有说与 `NOIBMCOMP`（此时该子句只起说明作用）如何共存，所以有它时这些项不确定（规则 `storage.sync.binary` 和 `storage.sync.comp-x` 为未知），`COMP-X` 直到 `NOMFSYNC`，其他直到 `IBMCOMP` 或 `NOIBMCOMP`。
  - `DIALECT"ACU"` 设定的 `ACUSYNC`“使 SYNC 与 ACU 程序一致”：组按其中对齐要求最严的带 `SYNC` 项对齐，并填充到其倍数，因此含 `DOUBLE SYNC` 项的组总在 8 字节边界上（Visual COBOL 11.0 的 GUID-363C40C7，它唯一的一页）。它既没有说每种用法的边界，也没有说与 `IBMCOMP` 或 `REDEFINES` 如何共存，所以有它时，除 `DISPLAY`、国家字符和压缩十进制项外，带 `SYNC` 的项都不确定（规则 `storage.sync.groups` 为未知）。
  - `crates/cobaltite-semantics/tests/model.rs` 中的测试 `micro_focus_sync_is_documentary_by_default`、`micro_focus_sync_with_ibmcomp`、`micro_focus_mfsync_is_uncertain` 和 `micro_focus_acusync_is_uncertain` 给出每种用法带 `SYNC` 时的偏移和长度，`crates/cobaltite-interp/tests/micro_focus.rs` 中的 `synchronized_items` 运行它们。
- Micro Focus 的地址为 4 字节，与其 32 位环境相同：`POINTER`、`PROCEDURE-POINTER`（“at least 4 bytes”，HRLHLHCLANU945）以及作为过程指针的 `PROGRAM-POINTER`（HRLHLHPDF40Q）。
  - `OBJECT REFERENCE` 总是 4 字节（Visual COBOL 和 Enterprise Developer 4.0 至 11.0 的 HRLHLHPDF40Q，Server Express 4.0 SP2 和 Net Express 5.0 的 lhpdf40q），`INDEX` 为 4，只有 `AMODE"64"` 时为 8（HRLHLHPDF40Q），而 `AMODE"64"` 被拒绝。
  - `P64` 保留给 COBOL 系统，为 64 位环境设定（HRCDRHCDIR92），它使 `POINTER` 为 8 字节，`PROCEDURE-POINTER` 和 `PROGRAM-POINTER` 也是（“with a mainframe dialect or the P64 directive, 8 bytes”，Visual COBOL 和 Enterprise Developer 8.0 至 11.0 的 HRLHLHCLANU945）。默认的 `NOP64` 恢复 4 字节和 `RTNCODE-SIZE"4"`。
  - `P64` 还立即设定 `RTNCODE-SIZE"8"`（HRCDRHCDIR92），即 8 字节的 `RETURN-CODE`。在 Windows 上是否如此取决于版本，所以带 `P64` 的程序这样运行：
    - 级别 16 至 19（`MF:16` 至 `MF:19`）：任何平台。Enterprise Developer 2.1 至 4.0 和 Visual COBOL 3.0、4.0 的页面（HRCDRHCDIR92、HRCDRHCDIR5S）没有提平台。
    - 从级别 20（`MF:20`）起以及只有 `MF` 时：规则写明 `platform = "unix"` 时运行，因为 Visual COBOL 和 Enterprise Developer 5.0 至 11.0 的 HRCDRHCDIR5S 说“只在 UNIX 上”。在 Windows 上该页面与 HRCDRHCDIR92 说法不一，没有 `platform` 时也不知道哪个成立：这样的程序有布局但不运行，消息会指出 `P64`、这两个页面以及如何设置 `platform`。
    - 级别 15 及以下：不运行，见下面的 `RTNCODE-SIZE"8"`。
    - `P64` 之后的 `RTNCODE-SIZE` 给出大小，程序就能运行。
    - `P64` 设定的其他指令 `FCD3` 以及 Enterprise Developer 2.1 至 4.0 中的 `INTLEVEL"5"` 不改变什么：`FCD3` 本来就是默认值，`INTLEVEL` 只涉及中间代码。
    - 测试：`crates/cobaltite-rules/src/options.rs` 中的 `micro_focus_run_time_directives`，以及下面 `RTNCODE-SIZE"8"` 的测试。
  - `COBOL370` 使 `PROCEDURE-POINTER` 和 `PROGRAM-POINTER` 为 8 字节（“controls whether 4 or 8 bytes are allocated”，HRLHLHPDF40Q；Server Express 4.0 SP2 和 Net Express 5.0 的 lhclan，Enterprise Developer 2.1 的 HRLHLHCLANU945），`NOCOBOL370` 恢复原样。
  - 8.0 至 11.0 的 HRLHLHCLANU945 没有说它的“mainframe dialect”指哪些；大型机编译器的 `DIALECT` 值都因其设定的其他指令而被拒绝，将来接受其中一个时须先确定这一点。
  - 这里没有手册说明 `FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER` 和 `THREAD-POINTER` 的大小（查过：Object COBOL 4.1、Server Express 2.0 和 4.0 SP2、Net Express 3.0 和 5.0、Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的语言参考；2026-12-17 在网上用这些名称加“Micro Focus”和“bytes”、以及“P64”加“pointer”搜索过；网上较新的 HRLHLHCLANU945 说指针和过程指针在 32 位下为 4 字节、64 位下为 8 字节，对上述几种则什么也没说），所以带它们的项不确定。
  - `crates/cobaltite-semantics/tests/model.rs` 中的测试 `micro_focus_64_bits` 和 `micro_focus_cobol370_procedure_pointers`，以及 `crates/cobaltite-rules/src/options.rs` 中的 `micro_focus_run_time_directives` 固定了这些结论。
- 有 Micro Focus 的 `COMP2"DECIMAL"` 时（`DIALECT"ACU"` 和 `DIALECT"RM"` 会设定它），`COMP-2` 项每个字节存一位数字，即 ACUCOBOL-GT 的行为，带符号的项在数字之后还有一个符号字节（GUID-01D331BD，Visual COBOL 8.0；规则 `storage.comp-2 = "decimal"`）；有默认的 `COMP2"FLOAT"` 时它是 8 字节的浮点项。
  - 该页面没有说符号是哪个字节。在 ACUCOBOL-GT 中，负数为 x'0D'，正数在其默认的 `-Dca` 下为 x'0B'，在 `-Dcb`、`-Dci`、`-Dcm`、`-Dcn` 和 `-Dcr` 下为 x'0C'（8.1.3 版 Reference Manual 的 5-70；默认值见 Visual COBOL 8.0 的 GUID-B64330E4）。
  - 这些选项就是 Micro Focus 的 `SIGN` 的值：其页面（HRCDRHCDIR61）对 `acu`、`mbp`、`ncr`、`realia` 和 `vax` 的说明与 GUID-B64330E4 对这些选项的说明相同，并且在 `mbp` 处说 MBP COBOL 没有 COMP-2，所以 `SIGN` 对这些项有效。因此在 `DIALECT"ACU"` 设定的 `SIGN"ACU"` 下为 x'0B'，在其他值下为 x'0C'；在 `SIGN"VAX"` 下这些项会被拒绝，因为那张表没有 `-Dcv`。读取时只有 x'0D' 是负数。
  - 由于 ACUCOBOL-GT 只对二进制项按 `SYNC` 对齐（5.7.1.11），这些项按单字节对齐。
- 有 Micro Focus 的 `LOCALSOURCEFORMAT` 时（`ACU` 和 `DIALECT"ACU"` 会设定它，GUID-338E190E），在副本中设定的 `SOURCEFORMAT` 随副本结束，复制它的源程序的格式重新生效（GUID-7E443122，Visual COBOL 8.0，日文版；最初下载手册时漏掉了这一页）。其默认值是 `NOLOCALSOURCEFORMAT`，所以没有它时，副本中设定的格式在副本之后仍然有效。`$SET` 可以在任何位置打开或关闭它。其他方言保持标准的规则，即格式随副本结束。
- Micro Focus 的 `ACU` 由 `DIALECT"ACU"` 和 `ACUOPT` 设定，它设定 `ACUSYNC`、`ACUCOMMENT`、`ACU-UNDERSCORE`、`LOCALSOURCEFORMAT`、`MFSYNC"8"`、`ALIGN"8 OPT"`、`COMP-5"1"`、`COMP-6"3"`、`DISPLAY"CRT"`、`IDENTIFIERLEN"62"`、`NOMFCOMMENT`、`NORESEQ`、`SIGN"ACU"` 和 `TRUNC"ACU"`（Visual COBOL 8.0 的 GUID-338E190E），并允许其章节中的 ACUCOBOL-GT 扩展（GUID-E09B1605）。其中：
  - 数组中项的 `LENGTH OF` 不需要下标，不带自身下标的数组的 `LENGTH OF` 是整个数组，20 个 12 字节的元素为 240，过程部和 78 层常量中都是如此。
  - `H"..."` 与 `X"..."` 相同。
  - `B#`、`O#`、`X#` 和 `H#` 以二进制、八进制或十六进制写数，最大 4294967295，因为它成为“无符号 long 整数”，“大多数情况下”为 32 位（更大的被拒绝），`DISPLAY` 以十进制数字显示它。
  - 有它时过程部的浮点字面量被拒绝，因为它把它们保存为 `USAGE DOUBLE`（ACUCOBOL-GT 8.1.3 手册 2.1.2.1，第 2-5 页也如此），其值可能与十进制值不同，例如 `0.3E0`。
  - `ACCEPT FROM CENTURY-DATE`、`ACCEPT FROM ENVIRONMENT`、`SET ENVIRONMENT`、`INSPECT ... TRAILING` 及该章的其他扩展照旧被拒绝。
  - `ACU` 之后的 `NOACU` 被拒绝，因为其页面没有说明它恢复哪些指令。
- 用 `FP-ROUNDING"COBOL370"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"`、`"OSVS"` 或 `"VSC2"` 时，算术语句只要有一个发送项是浮点数，所有接收项都舍入；除 `"OSVS"` 外，接收项是浮点数时也是如此（HRCDRHCDIR8R）。默认的 `NOFP-ROUNDING` 和 `FP-ROUNDING"ISO2002"` 只在有 `ROUNDED` 时舍入。Micro Focus 下用 `COMP-1` 和 `COMP-2` 计算会被拒绝，所以剩下的只有浮点文字：用这些值时 `COMPUTE N = +7.6E0` 使 `N PIC 999` 为 8，与该页的例子相同，不用时为 7。`ON SIZE ERROR` 的语句中的文字不算。该页没有说明这时 `DIVIDE` 的余数是否舍入，所以带这种文字的 `REMAINDER` 会被拒绝。
- `ODOOSVS` 被拒绝，设定它的方言（`OSVS`、`DOSVS`）也一样。它使含可变长度表的组的长度、以及这种表之后各项的位置，在 `OCCURS DEPENDING ON` 的对象被改变时求出，而不是在使用时（Visual COBOL 11.0 的 HRCDRHCDIR8Z；Object COBOL 4.1 和 Server Express 2.0 的 cyadir）。这些手册，以及 Net Express 3.0 到 4.0、Server Express 2.0 和 Object COBOL 4.1 的 lrpdf4，还有 Enterprise COBOL 6.4 的 Migration Guide（它说 OS/VS COBOL 总是取对象的当前值，第 76 页），都没有说明哪些改变算数（`MOVE` 到组、通过 `REDEFINES`、`READ` 或被调用的程序所做的改变），也没有说明第一次改变之前长度是多少。这里的 Enterprise Developer 3.0 到 11.0 和 Visual COBOL 3.0 到 10.0 只在 `OCCURS` 的页面（HRLHLHPDF40F）中有一行，以及 `DIALECT` 的列表。
- IBM 的方言设定的 `RTNCODE-SIZE"2"` 使 `RETURN-CODE` 为 `PIC S9(4) COMP`，默认的 `"4"` 使它为 `PIC S9(9) COMP`（HRCDRHCDIR5S）；`"8"` 使它为 8 字节的 `PIC S9(18) COMP`（Enterprise Developer 2.1 至 11.0 和 Visual COBOL 3.0 至 11.0 的同一页面），解释器、编译后的程序和 Java 都执行它，Java 中为 `long`。用 `RTNCODE-SIZE"2"` 和 `TRUNC` 时它容纳 4 位数字，不用 `TRUNC` 时容纳 2 个字节所能容纳的值。没有 `RETURNING` 的程序把它留在系统区中的值交给调用它的程序，所以两个 `RETURN-CODE` 大小不同的程序之间的 `CALL` 会被拒绝，因为这时有些字节没有定义或者丢失。
  - 没有 `P64` 时系统区与地址一样为 4 字节（HRLHLHPDF804）：8 字节的 `RETURN-CODE` 经由它作为向 4 字节 `COMP-5` 的 `MOVE` 返回，所以高位字节被截掉。
  - 级别 15 及以下 `RTNCODE-SIZE"8"` 被拒绝：这里的指令手册把它写成 `PIC S9(16) COMP`（Server Express 2.0、2.2 SP1 和 4.0 SP2 的 cyadir），或者没有它（Object COBOL 4.1、Server Express 1.0），而级别 13 至 15 的手册这里一本也没有。
  - Java 与解释器一样，在 `RETURN-CODE` 大小不同的程序之间的 `CALL` 或 `INVOKE` 执行时才拒绝，所以从不执行的调用不会让运行停止。
  - 系统从 8 字节中得到什么：见 [semantic-rules.md](semantic-rules.md) 中的运行状态。
  - 测试：`crates/cobaltite-interp/tests/micro_focus.rs` 和 `crates/cobaltite-java/tests/micro_focus.rs` 中的 `return_code_of_eight_bytes_hrcdrhcdir5s`，后者中的 `return_codes_of_other_sizes_hrcdrhcdir5s`，以及 `apps/cobaltite-cli/tests/compile` 中的 `return-code-8-mf` 和 `return-code-8-area-4-mf`。
- Micro Focus 的 `RTNCODE-TYPE"COMP5"`（Visual COBOL 11.0 的 GUID-A34A0AD2）使 `RETURN-CODE` 成为 `RTNCODE-SIZE` 所给大小的 `COMP-5`，因此用 `RTNCODE-SIZE"2"` 时，即使有 `TRUNC` 它也容纳 2 个字节所能容纳的值；`"COMP"` 是默认值。页面说它只用于原生 COBOL，所以 Java 拒绝 `"COMP5"`。
- Micro Focus 的 `SORT-RETURN` 不论 `RETURN-CODE` 多大都是 `PIC S9(4) COMP`：有 `TRUNC` 时容纳 4 位数字，没有 `TRUNC` 时容纳 2 个字节所能容纳的值。解释器和编译后的程序都如此；Java 拒绝 `SORT-RETURN`。
  - 来源：Visual COBOL 3.0 至 11.0 和 Enterprise Developer 2.1 至 11.0 的 HRLHLHCLANU020，以及 Net Express 3.0 至 4.0、Mainframe Express 2.5 SP1 和 3.0、Object COBOL 4.1 的 lrclan。
  - 该页关于 `XOPEN`、`RTNCODE-SIZE` 和 `RTNCODE-TYPE` 的注 5 只针对 `RETURN-CODE`。
  - 测试：`crates/cobaltite-interp/tests/micro_focus.rs` 中的 `sort_return_is_s9_4_comp_hrlhlhclanu020`，以及 `apps/cobaltite-cli/tests/compile` 中的 `sort-return-mf`。
- `TRUNCCOPY` 把 `COPY` 中副本的名称截到它的长度，取值 8 到 255（Visual COBOL 11.0 的 HRCDRHCDIR9A，Object COBOL 4.1 的 cyadir）；IBM 的方言设定 `TRUNCCOPY"8"`，其他方言设定默认的 `NOTRUNCCOPY`。这些页面没有说明文字（它可以带文件夹和扩展名）是否也被截断，所以带更长文字的 `COPY` 会被拒绝。Object COBOL 4.1 也截断 `++INCLUDE` 的名称，这由 `TRUNCINC` 完成（见 `LIBRARIAN` 和 `PANVALET`）。
- `COPYEXT` 给出 `COPY` 对不带扩展名的名称依次尝试的扩展名，只试这些，`""` 表示没有扩展名（Visual COBOL 11.0 的 HRCDRHCDIR27）；带扩展名的名称就是该文件的名称。
  - 它的默认值在 Windows 上是 `"cbl,CPY"`，在 UNIX 上是 `",cbl,cpy"`，所以取自规则的 `platform`（见 semantic-rules.md）；没有它时，若两者会取不同的文件，例如同一文件夹中有 `BARE` 和 `BARE.cpy`，该副本会被拒绝。
  - `DIALECT` 的每个方言都设定它：`MF` 为 `"cbl,CPY,"`（HRCDRHCDIRB7），IBM 的方言为 `"CPY,CBL"`。
  - 文件夹与以前相同：先是主程序的文件夹（副本中的副本也是如此，而不是复制它的那个副本的文件夹），再是副本的文件夹（HHBUCHCOMP0D；Server Express 4.0 SP2 编译器一章 cycomp 的 6.6.1 "检索顺序"）。先换下一个扩展名还是先换下一个文件夹，两个页面都没有说明，所以两种顺序取不同文件时，该副本会被拒绝。
  - OpenESQL 的 `EXEC SQL INCLUDE` 与 `COPY` 的查找方式相同，因为它"与 COBOL 的 COPY 相同"（HRDBRHESQL0J）。
  - 其他方言先取完全同名的文件，再取任何副本扩展名。
- Micro Focus 的 `SAA`（HRCDRHCDIR97）保留保留字表中给其级别的词（HRLHLHARES01U005），例如 `FORMAT` 和 `TRANSACTION`；不带级别时为 `SAA"2"`。它还设定的 `DBSPACE` 和 `DBCS"2"` 只对 DBCS 项起作用，而 DBCS 项会被拒绝。
- `NORM` 设定 `COMP-6"2"`、`SEQUENTIAL"RECORD"`、`TRUNC"ANSI"`、`NOOLDINDEX`、`OPTIONAL-FILE`、`NORETRYLOCK` 和 `ALIGN"8 OPT"`（HRCDRHCDIR5R），但在方言的页面中不这样做，因为该页面给出的是最终的设定：`ANS85` 的页面在 `NORM` 之前有 `NOOPTIONAL-FILE`。
- `NOANS85` 和 `ANS85"SYNTAX"` 被拒绝，因为它们给出 ANSI'74 的文件状态（HRCDRHCDIR18；Server Express 2.0 的 fhmisc），而对于在 ANSI'85 中有其他状态的条件，手册只给出了少数几个：文件不存在时为 9/013（fhmisc），04、05 和 07 为 00（Server Express 2.0 的 emfsta），14 和 35 至 49 则没有给出。设定 `NOANS85` 的 `DIALECT"ISO2002"` 也因此被拒绝。
  - `NOANS85` 还改变三件事，同样没有页面说明：`ALPHABETIC` 测试不把小写字母算作字母，`PERFORM` 按 ANSI'74 的顺序设定控制变量，传送到可变长度的组项时不取其最大长度（HRCDRHCDIR18；Object COBOL 4.1 和 Server Express 1.0 至 4.0 SP2 的 cyadir 相同）。
  - `DIALECT"BS2000"` 设定的指令 `ISO2002` 也被拒绝：它的页面（Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR3V；Server Express 4.0 SP2 的 cyadir 只有其名称）提到 ISO2002 给文件状态增加的值，以及 `PROCEDURE DIVISION` 和 `CALL` 的 `RETURNING` 的行为，但没有说明它们，Language Reference 也只标出 ISO2002 的语法。
  - 2026-12-17 重新查过，没有找到更多：查找记录见 [evidence.md](evidence.md#mf-noans85-iso2002)。
- Micro Focus 的 `RM`（HRCDRHCDIR5R）设定 `COMP-6"1"`、`DISPLAY"CRT"`、`SEQUENTIAL"LINE"`、`NOTRUNC`、`OLDINDEX`、`NOOPTIONAL-FILE`、`RETRYLOCK` 和 `ALIGN"2 FIXED"`，有符号的数值项的符号在尾部且分离。
  - `RM"ANSI"` 设定的相同，但为 `SEQUENTIAL"RECORD"`，不设 `DISPLAY"CRT"`，符号在尾部且不分离。`NORM` 恢复此前的符号。
  - `SEQUENTIAL"LINE"` 使组织为顺序的文件（无论是否写明）成为行顺序文件（HRCDRHCDIR5X）。
  - 有 `OLDINDEX` 时，索引和 `USAGE INDEX` 项占 2 字节，是不带符号的二进制下标，最大 65535，更长的表的索引会被拒绝（HRCDRHCDIR4P）。
  - `RETRYLOCK` 以及 `RM` 为每个文件假定的 `LOCK MODE IS AUTOMATIC` 涉及其他程序的锁，而 `cobaltite run` 看不到这些锁（见上文关于锁的说明）。
  - RM/COBOL 一章（Net Express 5.0 的 lhdrmf01，Visual COBOL 11.0 的 HRLHLHDRMF01）还讲了 `RM` 的其他行为：把字符 `MOVE` 到 `USAGE DISPLAY` 的数值项时，右对齐放入，左边补空格（HRLHLHDRMF01U917，Visual COBOL 8.0 的 BKCGCGRMCIS002F002）；移到其他数值项会被拒绝，因为这些页面只给出了 `DISPLAY`。
  - 有 `RM`（不是 `RM"ANSI"`）时，`EXIT PROGRAM` 返回调用它的程序时关闭本程序打开的文件（HRLHLHDRMF01U912）；在有 `EXTERNAL` 文件的程序中会被拒绝，因为该页面没有说是否关闭它们。
  - 下标不检查（HRLHLHDRMF01U913），这不改变什么，因为这里下标越界无论如何都会结束程序；数据部中的非数值字面量可以有 2047 个字符，不带 `RM` 时也接受。
  - 两者下的 `FILE STATUS` 从级别 19（3.0）起保持原有的状态，到级别 18 为止被拒绝：Net Express 5.0 和 Enterprise Developer 2.1 在 `RM` 下把状态映射为 RM/COBOL 的状态（lhdrmf01、2.1 的 HRLHLHDRMF01U923），但其对照表（Server Express 1.0 和 2.0 的 fhscod）是为带 `rmstat` 的 `CONVERTSTATUS` 准备的，而它需要 `NOANS85`（fhcnfg）。3.0 到 11.0 的同一页面只在 `FILETYPE"21"`（由 `DIALECT"RM"` 设定）下给出这些状态，其他方言下只能通过 `COBFSTATCONV` 或 `CONVERTSTATUS` 得到（HRLHLHDRMF01U923、BKCGCGRMSCS003），所以单独的 `RM` 不改变状态；文件不存在时为 35。2.2 和 2.3（级别 17 和 18）的页面这里没有，网站也拒绝提供（2026-12-17）。
  - `RM"BEEP"` 会被拒绝，因为其页面没有说它是否也设定 `RM"ANSI"`。
  - `DIALECT"RM"`（GUID-FFB75D4D）设定 `RM"ANSI"`，但不带 `RM"ANSI"` 单独设定时所设的指令；它会被拒绝：除了 `FILETYPE"21"` 等不支持的指令之外，它还设定 `IBMCOMP` 的一部分标志（其页面没有指明是哪些），以及 `CALL` 的 `GIVING` 和 `RETURNING` 的一个标志。它还为所有文件设定的 `LOCK MODE IS AUTOMATIC` 与 `RM` 一样，在这里不改变什么。
- Visual COBOL 11.0 指令字母顺序列表（HRCDRHCDIR0W）中其余的 111 个指令，此前没有理由就被拒绝，现已逐个按其页面处理（2026-12-17；options.rs 中的测试 `micro_focus_rest_of_the_list` 固定了每一个，其默认值都接受）：
  - 已实现的有 `OLDNEXTSENTENCE`（HRCDRHCDIR4Q），使 `NEXT SENTENCE` 与 `CONTINUE` 相同；`ALPHASTART"0"`（HRCDRHCDIR15），使 `ALPHABET` 子句中的数字从 0 开始数字符，66 即 `B`；`OLDBLANKLINE`（HRCDRHCDIR4O），使屏幕节的 `BLANK LINE` 像 `ERASE EOL` 一样只清除该项右边的部分。
  - 不起作用而接受的有：页面说只用于 .NET 或 JVM COBOL 的指令（`ILGEN` 及其他 `IL` 指令、`JVMGEN`、`JVMCLASSPATH`、`JVMDECIMAL`、`JVMTARGET`、`MANAGED-FNC-PARAM-BY`）的 `NO` 形式，不带 `NO` 时拒绝，因为这里的程序不编译为这种代码；用于目标代码、中间代码或供 Java 调用程序的类的 `FASTLINK`、`FIXOPT`、`INTLEVEL`、`LOCALCOUNT`、`PROGID-INT-NAME` 和 `JAVA-CALLABLE`；以及只对本来就拒绝的功能起作用的 `PRINT-EXT`（没有文件名的 `ASSIGN TO PRINTER`）、`SHARE-OUTDD`（多个线程写 `OUTDD`）、`DISPSIGN`（大型机的方言）、`NLS-CURRENCY-LENGTH`（`NLS`）、`OLDSTRMIX`（国家字符项）和 `DATA`（`AMODE`）。
  - 拒绝并给出理由的有：页面不允许写在源程序中的 `WB`、`WB2`、`WB3` 和 `LNKALIGN`；从文件读取指令的 `USE`；`"EXTSM"` 以外的 `CALLSORT`；`"0"` 以外的 `DATACOMPRESS`、`KEYCOMPRESS` 和 `IDXFORMAT`，以及 `IXNLSKEY`、`IXNUMKEY`、`LOCKTYPE"1"` 和 `"2"`、`FCDREG`，因为这里文件不以这些形式或带这些块保存；`ACTUAL-PARAMS`、`NCHAR"1"`、`JAPANESE"1"` 和 `OLDCOPY`，因为这里不这样读源程序（`LIBRARIAN`、`PANVALET` 以及自 T0226 起的 `DIRECTIVES-IN-COMMENTS` 被接受，见上文）；`"0"` 和 `"1"` 以外的 `SYMBSTART`（`"0"` 自 2026-12-22 起接受）；`CURRENT-DATE"DDMMYY"`，因为特殊寄存器 `CURRENT-DATE` 不受支持；用于 CICS 的 `CALL-RECOVERY` 和 `DATA-CONTEXT`；以及页面说明不足或其行为这里没有实现的 `CMPR2`、`DE-EDIT"1"`、`DEFAULTCALLS`、`FASTCALL`、`INITCALL`、`INITIAL"2"`、`"ALL"` 以外的 `LINKALIAS`、大于 `"4"` 或地址为 8 字节时的 `LITVAL-SIZE`、`NLS`、`NUMPROC`、`OLDREADINTO`、`PROTECT-LINKAGE` 和 `SIGN-FIXUP`（`RWHARDPAGE` 自 T0217 起接受）。
- `HOSTARITHMETIC` 在任何位置被接受，`NATIVE-FLOATING-POINT` 在第一个程序之前被接受（2026-12-22）。
  - `HOSTARITHMETIC`（Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR8C；Server Express 4.0 SP2 的 cyadir，文字相同）设定规则 `run.size-error-decimal = "host-arithmetic"`（2026-12-22 起）。没有 `ON SIZE ERROR` 时，对 `DISPLAY` 或 `COMP-3` 目标过大的结果丢掉高位数字；有它时目标不变。
  - 页面排除的情况（浮点源项、`**` 或函数、超过 31 位）和数字编辑目标与没有该指令时一样未定义：发生这样的长度错误时程序结束（[semantic-rules.md](semantic-rules.md#micro-focus)）。Micro Focus 的 `COMP-6` 数据项仍被拒绝。
  - 它的页面允许任何位置的 `$SET` 对整个程序有效：这里它对整个源文件有效，以最后一个为准。
  - `NATIVE-FLOATING-POINT`（HRCDRHCDIRBD）使 `COMP-1` 和 `COMP-2` 不论 `MAINFRAME_FLOATING_POINT` 或调节项 `mainframe_floating_point` 如何都是 IEEE（HCOMCMFLTPS002、HCOMCMFLTPS007）。这里只有 IEEE 一种格式，所以它改变的只是：运行中所有程序都带它时，即使那两者要求十六进制格式，运行也会开始（见下文的运行时配置）。
  - 它的“$SET: Initial”使它只能在第一个程序之前；之后的 `$SET` 被拒绝。
  - 它的默认值是 `NONATIVE-FLOATING-POINT`。Server Express 4.0 SP2、5.0、5.1 的日文 cyadir 写的是 `NATIVE-FLOATING-POINT`，但 5.1 WrapPack 2 的英文原文和其他所有页面都写 `NONATIVE`（[evidence.md](evidence.md#native-floating-point-default)）。
- 只有级别 12 及以下的手册才有的 72 个指令（Object COBOL 4.1 和 Server Express 1.0 至 4.0 SP2 的 cyadir；见 options.rs 中的 `MF_LEVELS`），已逐个按其中的条目处理（2026-12-17；options.rs 中的测试 `micro_focus_directives_up_to_level_12` 固定了每一个）。
  - 从级别 13 起，该级别的列表中没有的就被拒绝：16 至 19 按其产品的指令列表，这些列表中 `EDITOR`、`ENSUITE`、`HOSTSIGNS`、`KEEPINT` 和 `TRUNCALLNAME` 到 18 都有，`FAULTFIND`、`FLAGCD` 和 `GNTANLZ` 在 16 有（在那里按级别 12 及以下处理）；13 至 15 是级别 16 没有的；20 至 23 按其产品的目录；最后的级别因为 Visual COBOL 11.0 的 430 个指令页面（HRCDRHCDIR01）中都没有；`COMS85` 按 COBCH1895 拒绝（见 [communication.md](communication.md)）。
  - 级别 12 及以下：已实现的有 `EXTINDEX`（Object COBOL 4.1 的 0107），使 `EXTERNAL` 记录中的表的索引名也成为 `EXTERNAL`，在所有有它们的程序中相同（Java 拒绝，因为那里索引是其程序的字段）；`TRUNCALLNAME`（Server Express 4.0 SP2 的 0172a），像后来的 `TRUNCCALLNAME` 一样截短 `CALL` 调用的名字。`FLAGCD` 见上文。
  - 不起作用而接受的有：用于列表、构建和调试用的文件、为 16 位机器生成的代码的指令（`64KPARA`、`64KSECT`、`ASMLIST`、`ASSUME`、`BROWSE`、`CHECKSTACK`、`CHIP`、`DATALIT`、`DEFFILE`、`DEFFILETYPE`、`DLL`、`FAULTFIND`、`FIXING`、`FLAG-CHIP`、`GNTANLZ`、`GNTLEVEL`、`INCLUDE-FILLER`、`KEEP-INT`、`LINKLIB`、`MASM`、`MFSCCS`、`MODEL`、`OPTSIZE`、`OPTSPEED`、`PARAS`、`PROTMODE`、`PUBLICENTRY`、`REALOVL`、`REGPARM`、`SEGCROSS`、`SEGSIZE`、`SHOWSHUFFLE`、`SMALLDD`、`SOURCE-EXT`、`TABLESEGCROSS`、`TARGET`、`TRICKLECHECK`，以及 `SIGNCOMPARE`，因为中间代码本来就像带它时那样比较）；允许这里本来就允许的东西的 `NESTCALL`、`NESTLOCALSTORAGE`、`MF-OO`（其保留字在该级别的语法中）和 `LINKCOUNT`（Object COBOL 4.1 的 0154，链接节项和 `EXTERNAL` 项的最大个数）；以及下面各指令的默认值。Personal COBOL for Windows 1.1 类库源程序中的 18 个 `$SET` 行（`MFOO`、`LINKCOUNT(n)`、`NOSMALLDD`、`LOCALCOUNT(n)`）在 `--dialect MF:OC4.1` 或 12 及以下任一级别下照此接受，在最后的级别下除 `LOCALCOUNT` 外均拒绝（测试 `personal_cobol_class_library_directives`）。
  - 只从源程序之外接受：用于工具、条目不允许写在 `$SET` 中的 `ANALYZE`、`EANIM`、`EDITOR`、`GANIM`、`LOGICOPT`、`RNIM`、`STRUCT` 和 `XNIM`（在 `$SET` 中拒绝）。
  - 拒绝并给出理由的有：改变 CICS 的 BLL 单元处理方式的 `CICS-CPY`、`CICSOPT` 和 `CICSOPTIMIZE`；没有说明无效符号得到什么的 `BADSIGNS` 和 `HOSTSIGNS`；没有说明如何调用其指定程序的 `CALLADIS`、`CALLMAP` 和 `CALLMCS`；把重定义 `POINTER` 的项与机器中地址的字节联系起来的 `CONVERTPTR` 和 `RDEFPTR`；只供内部使用的 `ENSUITE` 和 `OLDFILEIO`；使 `IS INITIAL` 和 `CANCEL` 不再设置初值的 `EXPANDDATA`，以及没有说明 `CANCEL` 何时不设置初值的 `OBJLITE`；没有说明改变哪些行为的 `ISO2000`（Server Express 2.2 SP1）；没有说明每个下标在语句的哪一次传送之后求值的 `OLDSTRSUB`；与 `INDD` 同理的 `SYSIN`；以及没有说明增加哪些语法的 `EARLY-RELEASE`。
- Micro Focus 的 `ZEROLENGTHFALSE`（HRCDRHCDIR7G）：两个长度为 0 的组之间，以及长度为 0 的数据项与表意常量之间的所有比较都为假，不论是什么关系。
- Micro Focus 的 `ADV` "has no effect unless FILETYPE"11" is set"（Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR7J；Object
  COBOL 4.1、Server Express 1.0 和 2.0 的 cyadir），而 `FILETYPE"11"` 被拒绝，所以它按不起作用处理。
- Micro Focus 的 `AREACHECK`（HRCDRHCDIR8F；Server Express 2.0 的 cyadir）：过程部中在 A 区开始一行的词，不论前面是什么，都被当作段落或节的名称。那里的其他词被拒绝；在没有句号的句子之后的这种名称也被拒绝，因为页面只说明消息的严重程度较低。不带它时，句子也可以从 A 区开始。
- Micro Focus 的 `HOST-NUMMOVE` 和 `HOST-NUMCOMPARE`（HRCDRHCDIR8U、8T）：从 `USAGE DISPLAY` 的数字数据项进行的 `MOVE`，以及与这种数据项的比较，在其字符不是有效数字时使程序停止。页面只说明它们对这类传送和比较的"一部分"与大型机相同，并非"100%"，并且同时说它们避免运行时错误 163，又说在大型机出现 S0C7 之处给出该错误；Server Express 1.0 和 2.0 给出值 `"1"` 和 `"2"`，但没有说明其作用。有效数字的传送和比较与不带它们时相同。比较中算术表达式里的数据项也算在内，函数实参中的则不算。Java 拒绝这样的比较。
- Micro Focus 的 `PERFORM-TYPE`（HRCDRHCDIR53；Object COBOL 4.1、Server Express 1.0 和 2.0 的 cyadir）：带 `"OSVS"`、`"VSC2"`、`"COBOL370"`、`"ENTCOBOL"` 和 `"OS390"`，以及带 `"RM"` 时，过程的结尾从在那里结束且尚未返回的任何 `PERFORM` 返回，最后一个优先：每个这样的结尾有一个桶，`PERFORM` 填入，结尾取出并清空（HRCDRHCDIR6T）。因此从内层 `PERFORM` 用 `GO TO` 跳到外层的结尾时，从外层返回，而默认的 `"MF"` 则继续执行。在手册没有说明会发生什么之处程序停止：在同一处结束的 `PERFORM` 多于两个（`"RM"` 为一个）时；`PERFORM` 在返回之前再次执行时，例如用 `GO TO` 跳出其范围又跳回时；以及除 `"RM"` 外，同时有节和其最后一个段落的 `PERFORM` 时，对于它们的结尾，Server Express 2.0 说是同一处，Visual COBOL 11.0 说是不同处。只有 `DIALECT"MVS"` 的页面提到的 `PERFORM-TYPE"MVS"`（HRCDRHCDIRB8；Visual COBOL 11.0、Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 `PERFORM-TYPE` 页面都没有它）被拒绝。Java 拒绝 `"MF"` 以外的值。
- Micro Focus 的 `STICKY-PERFORM`（HRCDRHCDIR6T）：带 `PERFORM-TYPE"OSVS"` 或与之类似的值，或带 `"RM"` 时，`EXIT PROGRAM` 和 `GOBACK` 不清空桶，所以程序尚未返回的内容在下一次调用中仍在；`CANCEL` 清空它们。带 `PERFORM-TYPE"MF"` 时不起作用。
- Micro Focus 的 `STICKY-LINKAGE`（HRCDRHCDIR6S）：不带它时，每次调用都解除连接节中不是参数的记录的链接，所以 `SET ADDRESS` 给它们的地址在下一次调用中消失。`STICKY-LINKAGE"1"` 只解除被调用的入口点的参数的链接，其他记录保留地址；由于带 `USING` 的 `ENTRY` 会被拒绝，这些就是首部的参数。`STICKY-LINKAGE"2"` 下调用也不解除未传递的参数的链接，除初始状态外保留所有链接（见“运行时指令，第二批”）。Java 拒绝被调用的程序中会被解除链接的记录。
- Micro Focus 的 `BYTE-MODE-MOVE`（HRCDRHCDIR8G）：从字母数字项或组 `MOVE` 到一个在其内部、起点在其起点之后的项时，逐字节移动，所以已移动的内容会再次被移动：`MOVE X(1:5) TO X(2:5)` 使整个 `X` 都成为它的第一个字符。不带它时（默认），一次移动多个字节，个数取决于系统，所以这样的 `MOVE` 会使程序停止；移动到右对齐项的，以及在这样一个目标之后还有更多目标的，也会停止，因为不知道它们得到的是源原来的内容还是当时的内容。其他方言在移动前先取得源。Java 拒绝各项可能重叠的这种移动。
- Micro Focus 的 `NODYNAM`（HRCDRHCDIR8O）：`CANCEL` 什么也不做，无论程序是用文字还是用数据项调用的。
- Micro Focus 的 `MAPNAME`（HRCDRHCDIR8X）：最外层程序的名字和用文字的 `CALL` 的名字截为 8 个字符，开头的数字变为字母（`0` 变为 `J`，`1` 到 `9` 变为 `A` 到 `I`），每个连字符变为 `0`。包含在其他程序中的程序的名字不变，所以名字被它改变、而又是这样一个程序的名字的 `CALL` 会被拒绝；名字被它改变的 `CANCEL` 和 `SET ... TO ENTRY` 也会被拒绝（该页面没有提到它们），被它赋予相同名字的两个最外层程序也是如此。它也改变 `ENTRY` 的名字，`ENTRY` 只在最外层程序中。`cobaltite java` 拒绝它，因为该页面说它只支持本机 COBOL。
- Micro Focus 的 `HOSTCONTZERO`（HRCDRHCDIRCT）：带 `RECORD CONTAINS 0` 时，记录长度来自 Enterprise Server 的目录，所以带它时这样的文件会被拒绝。
- Micro Focus 的 `RDW`（HRCDRHCDIR95）：文件记录区之前的 4 个字节存放 `READ` 得到的记录的长度。这里不保留它们：到达它们的下标（0 或更小）像任何越界的下标一样结束程序，带它时指针不能上移或下移，因为指针可能指向它们。
- Micro Focus 的 `EXITPROGRAM"GOBACK"`（GUID-4C982429）：`EXIT PROGRAM` 如同 `GOBACK`，而 `GOBACK` 在被调用的程序中如同 `EXIT PROGRAM`（HRLHLHPDF908），所以只有主程序不同：在那里它结束运行（带 `RETURNING` 时也一样），而不是继续执行下一条语句。带 `RM` 时被调用的程序仍像以前一样关闭它的文件。
- Micro Focus 的 `RESTRICT-GOTO`（GUID-52D8FC04）：`GO TO` 到它所在节之外的段落或节是错误。
- Micro Focus 的 `INIT-BY-TYPE`（GUID-FC6FFD2F）：工作存储节中没有 `VALUE`、不是 `EXTERNAL`、也不在 `REDEFINES` 之下的项，按类型得到值：字母、字母数字和编辑项为空格，数字编辑项在 `OSVS`（`DIALECT"OSVS"` 设置它）下为零，数字项为零，指针和对象引用为空，其表的索引名为 1。带它时拒绝没有 `VALUE` 的 `USAGE INDEX` 项，因为页面（"index items are initialized to the value 1"，Visual COBOL 2.3 和 4.0 相同）没有说是否指这些项。
- Micro Focus 的 `RM-FILE-ERRORS"1"`（GUID-E8684D0C）：文件状态的第一位大于 2 时，即使文件有 `FILE STATUS` 也结束运行，除非为它执行了声明过程；`"2"` 对无效键（状态 `2x`）也如此，除非语句有 `INVALID KEY` 短语。两者下文件结束都不是错误。`EXTERNAL` 文件必须在这一点上一致。默认的 `NORM-FILE-ERRORS` 取消它；不带数字的 `RM-FILE-ERRORS` 被拒绝，因为页面没有说那时做什么。
- Micro Focus 的 `SIGNDISCARD`（GUID-FC4EC52A，Visual COBOL 8.0 相同；网上没有更多内容）：把 `USAGE DISPLAY` 的有符号数字项 `MOVE` 到组项时，把组项当作字母数字项，因此数字不带符号、左对齐、以空格填充；带小数的数与字母数字项一样被拒绝。没有它时按字节原样移动，包括符号。
- Micro Focus 的 `COMMAND-LINE-LINKAGE`（GUID-5C6BEF2F；运行时调优参数 `command_line_linkage`，HRRTRHRTCF05，指令优先于它）：运行的第一个程序把命令行作为唯一的参数得到，与那里的示例一样。
  - 先是两字节的长度，如 `PIC 9(4) COMP`，然后是文本，即程序名之后的参数，彼此以一个空格分隔，与 `ACCEPT ... FROM COMMAND-LINE` 得到的相同。之后没有更多字节：页面没有说示例中的 `PIC X(256)` 会被填满，所以超出文本的项被拒绝，与输入描述的 `parm` 一样。
  - 没有参数的第一个程序什么也得不到；有多个参数、或该参数为 `BY VALUE` 时，运行以消息结束；描述中有 `parm` 或 `parameters`，或者是 CICS、IMS 时也一样。
  - 被其他程序调用的程序与没有该指令时相同，因为指令页面说它只对运行单元的顶层程序有效。
  - Java 不把有参数的程序作为第一个程序运行，所以翻译时拒绝。
  - 该页面只用示例展示这个参数：没有说文本中是否包含程序名，也没有说参数之间如何分隔，这些按 `ACCEPT ... FROM COMMAND-LINE` 处理。`command_line_linkage` 的页面（HRRTRHRTCF05，`reference/micro-focus/` 中 Visual COBOL 3.0 至 11.0 和 Enterprise Developer 5.0 至 11.0 的日文版）展示同样的结构，只说文本是传递的实际参数，对这两个问题同样没有回答。
- Micro Focus 用于 .NET 和 JVM 代码的指令（Visual COBOL 11.0 的 HRCDRHCDIR01）不予处理，因为 Cobaltite 不生成这类代码。其余指令在这里都有规则，或者按 [options.rs](../../crates/cobaltite-rules/src/options.rs) 中的列表被接受、拒绝或不起作用。
- Micro Focus 的 `DECLARE"1"`（GUID-7A717371；`DECLARE` 语句见 GUID-E7356F19）：`DECLARE` 的项位于局部存储节，从一次进入其节或段落到下一次都保留原来的内容，因此 `PERFORM` 不会把它们恢复为执行前的值。默认的 `DECLARE"2"` 在每次进入时重新分配这些项，没有值的项此时内容未定义。页面说带参数化节的程序不支持 `DECLARE"1"`，所以在这种程序中拒绝它；1、2 以外的值也被拒绝。
- Micro Focus 的 `EOF-1A`（GUID-F58A04C3）：字符 x"1A" 结束源文件，其后的内容（该行的行尾除外）被舍弃；在副本中则在 `COPY` 之后继续读源程序。`NOEOF-1A` 把它当作普通字符。默认是哪个，按手册所说取决于平台：Windows 上是 `EOF-1A`，UNIX 上是 `NOEOF-1A`。平台由规则给出（`platform = "windows"` 或 `"unix"`），而不是读取源程序的计算机；平台未知时，含有会结束源程序的 x"1A" 的程序不执行，因为这时不知道源程序在哪里结束。x"00" x"1A" 是字符 x"1A"（`NULL-ESCAPE`），在文件末尾也是如此（Object COBOL 4.1 fhfile 的 30.2.1.1："except when preceded by a null character"），所以 Micro Focus 的源程序读取时保留末尾的 x"1A"；其他方言的源程序读取时不含它，x"1A" 单独成行时也一样。
- Micro Focus 的 `NULL-ESCAPE`（GUID-4B78F3D5），默认开启：字符 x"00" 代表其后的控制字符，该字符按原样使用，因此即使有 `EOF-1A`，x"00" x"1A" 也是字符 x"1A"。页面只说它转义不可打印的字符，所以 x"00" 后面是可打印字符、制表符或行尾时不支持：含有它的程序不会被执行。`NONULL-ESCAPE` 时 x"00" 是普通字符，与其他方言相同。这两个指令（以及 `EOF-1A`）可以写在任何位置，也可以从源程序外部给出。
- Micro Focus 的 `SEQUENTIAL"ADVANCING"`（HRCDRHCDIR5X）使组织为顺序的文件（无论是否写明）成为行进纸文件，与 `LINE ADVANCING FILE`（HRLHLHPDF209）相同，供打印机使用。其格式是 Net Express 3.1 的 fhorgs 中打印机顺序文件的格式：`OPEN` 写一个回车；`WRITE` 写去掉尾部空格的记录，其后跟一个回车；`AFTER` 时在记录之前、`BEFORE` 时在记录之后写换行（`PAGE` 时写换页）；没有 `ADVANCING` 时为 `AFTER ADVANCING 1 LINE`（HRLHLHPDF209）。`OPEN INPUT` 和 `I-O` 被拒绝，因为这种文件 "should not be opened for INPUT or I/O"；对这种文件的 `GIVING`、`LINAGE`、`REPORT` 和 `NOADV` 也被拒绝，因为没有页面说明它们一起时的行为。`SEQUENTIAL"ANSI"` 被拒绝：Object COBOL 4.1、Server Express 1.0 至 4.0 SP2 和 Visual COBOL 11.0 的指令手册只称它为 "ANSI-conforming RECORD SEQUENTIAL"，这里的文件处理手册和网络（以该短语和 `SEQUENTIAL"ANSI"` 检索，2026-12-17）都没有更多说明。
- Micro Focus 的 `PROGID-COMMENT`（HRCDRHCDIR94）使 `PROGRAM-ID` 采用格式 1（程序名之后可有注释项），而不是格式 2（带 `AS` 和属性）（Enterprise Developer 11.0 的 HRLHLHPDFX02）。因此在严格模式下，没有它时（默认）报告注释项，有它时报告 `AS` 和属性；`FLAG` 在任何情况下都报告注释项。`ASSIGN-PRINTER`（HRCDRHCDIR1E）和 `"0"` 以外的 `FILETYPE`（HRCDRHCDIR37）被拒绝，因为没有文件名的 `ASSIGN TO PRINTER` 写到哪里、以及其他格式的文件，这里都没有实现。
- Micro Focus 的 `DEFAULTBYTE"n"`（HRCDRHCDIR2L）：工作存储节中没有 `VALUE` 的每个字节（包括任何 `USAGE` 的数字和索引），以及有 `FDCLEAR` 时 `WRITE` 之后记录区的每个字节，都是字节 `n`（0 到 254），原样使用，与数据的字符集无关：页面说 EBCDIC 的空格用 `DEFAULTBYTE"64"`。默认是 `DEFAULTBYTE"32"`，`"0"` 时数据为 `LOW-VALUES`。规则 `run.data-without-value` 以数字的形式接受这样的字节。
- Micro Focus 的 `DISPLAY-AT"fore back"`（GUID-3EEF8A6D）：带 `AT`（或其他指定位置的短语）、且既没有 `FOREGROUND-COLOR` 也没有 `BACKGROUND-COLOR` 的 `DISPLAY` 和 `ACCEPT` 取这两个颜色（0 到 15）。两者都指定的保持原样；不指定位置的语句和屏幕节的项不受影响。只指定其中一个时拒绝，因为页面没有说那时另一个是否取自该指令。默认的 `NODISPLAY-AT` 取消它。
- Micro Focus 中作为无效果接受：
  - `GNTLITLINKSTD`（32 位 x86 上 `.gnt` 文件中的调用约定 8，GUID-941DC9BB、HRCDRHCDIR0H）。
  - `FCDALIGN`（`SYSIN`、`SYSOUT`、`SYSPUNCH` 的 FCD 如何对齐，GUID-333747C2）。
  - 默认值 `EBC-COL-SEQ"1"` 和 `SORTTYPE"DFSORT"`（GUID-AFB39961、GUID-F509BF2B）。
  - 带 `RELAXED` 和 `OPTIONAL` 的 `PROTOTYPE`（无论严重级别，HRCDRHCDIR7K）。
  - `DISPLAY-PICU`（GUID-D7ABC936，8.0 起），因为 Micro Focus 从 6.0 起才有的 `PIC U` 项会被拒绝（见[那里](#utf-8-items-of-micro-focus)）。
  - 默认值 `METHODDEFAULT"reference"`、`NOCHECKREFMOD`、`NOMAINFRAME-FLOATING-POINT` 和 `NOFCDCAT`。
  - `AUTOLOCK`、`WRITELOCK` 以及两者合一的 `FILESHARE`（HRCDRHCDIR1F、HRCDRHCDIR7C、HRCDRHCDIR36）改变的是其他程序看到的锁，`cobaltite run` 看不到它们（见上文关于锁的部分）。
  - `WRITETHROUGH`（HRCDRHCDIR7D）绕过系统的缓冲区写入，只有崩溃时才看得出来。
  - `P64` 和 `NOP64` 被接受（见上文 Micro Focus 的地址）。
- 拒绝：
  - `EBC-COL-SEQ"2"`（`MFCODESET` 所设代码集表的顺序）。
  - `SORTTYPE"SYNCSORT"`（页面只给出名字）。
  - `METHODDEFAULT"value"`、`CHECKREFMOD` 和 `MAINFRAME-FLOATING-POINT`（页面说只用于 JVM COBOL）。
  - `FCDCAT`（GUID-9803B53C，使用 Enterprise Server 的目录）。
  - `PROTOTYPE` 的其他值（这里不按调用原型检查调用）。
- Micro Focus 的 `ZWB` 只是把 `HOST-NUMCOMPARE` 适用的比较缩小到无符号项的比较（Server Express 2.0 的 cyadir；Visual COBOL 11.0 只说它不是给用户用的，HRCDRHCDIR9B），而 `HOST-NUMCOMPARE` 在它可能适用的任何比较处都会使程序停止，所以 `ZWB` 被接受且没有效果。`SYSPUNCH"n"`（HRCDRHCDIR7I）只是 `SYSPUNCH` 的记录长度，而 `DISPLAY UPON SYSPUNCH` 会被拒绝，所以它也被接受且没有效果。
- Micro Focus 拒绝：`COBFSTATCONV`（HRCDRHCDIR1W；Server Express 2.0 和 Object COBOL 4.1 的 cyadir），因为不会调用环境变量 `COBFSTATCONV` 指定的、转换文件状态的模块；`HOSTFD`（HRCDRHCDIR8S），因为文件的记录区只在文件打开期间存在，在其他时候使用它“可能”出错，而这里不跟踪这一点；`INDD` 和 `OUTDD`（HRCDRHCDIR3O、4Z；Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir），它们使 `ACCEPT` 和 `DISPLAY` 读写一个文件，因为没有哪个版本说明文件何时打开和关闭，也没有说明放不进记录的内容以及到达文件末尾时会怎样。
- Micro Focus 的 `ARITHMETIC"VSC2"`、`"ENTCOBOL"` 和 `"OS390"`（Visual COBOL 8.0 日文版的 HRCDRHCDIR1A；Enterprise Developer 2.1 英文版的 HRLHLPDF603S005（下文引用的是这一页），以及 Visual COBOL 8.0 日文版的同一页）：大型机的中间结果。`"VSC2"` 是 Enterprise COBOL 的 `ARITH(COMPAT)`，即 “the same results as COBOL/370 1.1, thru COBOL for OS/390 & VM 2.1”（其 6.4 迁移指南的表 24）；另外两个是 31 位的，同 `ARITH(EXTEND)`。中间结果在小数点前或后超过 18 位时，以及在浮点数中，Micro Focus 不再像大型机那样截断，所以带这些指令时这样的表达式会被拒绝。
- Micro Focus 的 `ARITHMETIC"OSVS"`：OS/VS COBOL 的中间结果（`run.arithmetic = "os-vs"`）。Enterprise Developer 2.1 的 HRLHLPDF603S005 说这些规则 “are documented in appendices of the IBM VS COBOL for OS/VS manual”，即 IBM VS COBOL for OS/VS 第 2.4 版，GC26-3857-3（1983）的附录 D “Intermediate Results”，第 419 至 421 页。附录没有说明的情况一律拒绝。cobaltite-interp 的 `micro_focus.rs` 中的测试 `os_vs_arithmetic` 固定了下面每一点。
  - 小数点前的位数：取中间结果可能的最大值的位数。数据项按其图像的值计（9V99 为 9.99），文字按其本身的值计，除数按其不为零的最小值计（第 420 页）。所以 `L PIC 9(18)` 时 `L * 1` 有 18 位，而 VS COBOL II 算作 19 位。
  - 小数点后的位数：`+` 和 `-` 取 d1 与 d2 中较大者，`*` 为 d1 + d2，`/` 为 dmax，以整数文字 n 为指数的 `**` 为 d1 × n（第 420 页）。VS COBOL II 的商在 d1 − d2 大于 dmax 时保留 d1 − d2 位小数。
  - 图 105（第 421 页）与 VS COBOL II 一样把它们截断到 30 位。扫描件的文字层把该图识别错了，这里按页面图像读取。
  - 最后一个运算直接存入接收项，如第 420 页例子中的 “ADD ir5 TO ir1 yielding Y”。有多个接收项或没有接收项（条件）时，它也产生中间结果。存入接收项不是中间结果，所以图 105 及其 30 位对它都不适用。
  - 只有一对操作数的语句 “when the TRUNC option is specified for COMPUTATIONAL items” 时产生中间结果（第 419 页）。测试 `os_vs_single_pair` 固定了这一点。
    - TRUNC 把存入 COMPUTATIONAL（二进制）接收字段的值截到其图像（第 67 页），Micro Focus 的默认值 `TRUNC"ANSI"` 对 `COMP` 数据项也是如此。所以存入这种数据项的一对操作数按上述规则作为中间结果计算。
    - 第 419 页没有说明存入其他接收项时 `COMP` 操作数是否也算：只有两种读法存入的值相同时才执行，否则拒绝。
    - 商为这种数据项的带 `REMAINDER` 的 `DIVIDE`，在中间结果会存入不同的值时拒绝，因为商是连同余数一起为接收项计算的。中间结果的位数与商的接收项不同时也拒绝：余数由截到其接收项的商算出（第 170 页），而中间结果会给它哪个商没有说明。
    - 一对操作数按语句计数：`B ** 3` 是一对，尽管它按乘积计算。
  - 与 `"VSC2"` 一样，小数点前或后超过 18 位以及浮点数会被拒绝（HRLHLPDF603S005）。对于存入接收项（不是中间结果），该页同样没有说明 Micro Focus 如何计算超过 18 位的情况。
  - 因附录没有说明会怎样而拒绝的有：图 105 截掉小数点前的位数；小数点前的位数不确定时图 105 截掉小数，即在减法或带符号数的加法之后（取各最大值之和，还是结果能取到的最大值），或者有 `ROUNDED` “may” 增加的一位整数时（第 419 页）；把 `ROUNDED` 的那一位小数计入 dmax 会改变某个中间结果时的 `ROUNDED`；指数不是 1 至 30 的整数文字的 `**`（第 420 页给出这种幂有 dmax 位小数，但没有说明其值如何计算）；内部函数及其经过运算的参数，因为 OS/VS COBOL 没有内部函数；能容纳比其图像更多位数的数据项，例如 `COMP-5`；以浮点数据项为接收项的表达式。
  - Enterprise COBOL 6.4 的 Migration Guide 补充说 `MULTIPLY` 和 `DIVIDE` 的 `ON SIZE ERROR` 也作用于中间结果。这里没有中间结果会过大，因为图 105 截掉小数点前位数的情况都被拒绝。
  - Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir 只说 “Truncate according to the rules of OS/VS COBOL”。
  - HRLHLPDF603S005 提到的另一本书，COBOL for OS/390 & VM 2.2 Programming Guide（SC26-9049-05，附录 A，第 559 至 567 页），给出的是 COBOL/370 及以后的规则，即 `"VSC2"`、`"ENTCOBOL"` 和 `"OS390"` 的规则，没有 OS/VS COBOL 的内容。
- Micro Focus 的 `NOSEG`（HRCDRHCDIR5V）：所有段号都视为 0，所以没有独立段，段中的 `ALTER` 保持其改变后的状态（`run.independent-segments = "as-left"`）。
- Micro Focus 的 `TRACE`（HRCDRHCDIR71）：带 `NOTRACE`（默认）时，`READY TRACE` 和 `RESET TRACE` 什么也不做。带 `TRACE` 时它们被拒绝，因为页面没有说明段落和节的名称如何显示。
- Micro Focus 的 `REPORT-LINE"n"`（HRCDRHCDIR5M）：报表的一行最长为 `n` 个字符，默认 256。更长的行被拒绝，因为没有手册说明它们会怎样。没有 `PAGE LIMIT` 的报表在其报表标题中有 `NEXT PAGE` 时，Micro Focus 下被拒绝，因为它用空行把一页填到这个界限。
- Micro Focus 的 `RECMODE"OSVS"`、`"VSC21"` 和 `"VSC22"`（Visual COBOL 8.0 的 HRCDRHCDIR5H）：只有所有记录都以同一长度描述时，文件的记录才是定长的；`RECORD CONTAINS n` 不会像在 `RECMODE"COBOL370"` 等之下那样使其定长（`run.files.record-contains = "by-records"`）。`RECMODE"RMCOBOL"` 也是如此，而且 `RECORD CONTAINS` 中的范围即使在所有记录都以同一长度描述时也使记录可变（`"by-records-or-range"`）。`RECMODE"V"` 时所有顺序文件的记录都是可变的，长度写在文件中，除非 `RECORDING MODE F` 使其定长（`"variable"`）。
- 因语法已具备它们所改变的内容而作为无效果接受：`OSVS`、`DOSVS`、`MVS`、`OS390`、`ENTCOBOL` 和 `COBOL370"n"` 保留这些编译器的字，它们的页面除了默认的 `DBSPACE` 和 `DBCS"3"` 外没有提到别的（HRCDRHCDIR4Y、8N、8Y、91、9D、8L），只是 `COBOL370` 还使 `PROCEDURE-POINTER` 项为 8 字节（见上文 Micro Focus 的地址）；`VSC2"n"` 保留 VS COBOL II 的字，并在 `"1"` 和 `"2"` 时去掉其 1.0 和 2.0 版所没有的语法（HRCDRHCDIR76）。`DBCS"n"` 和 `DBCSSOSI`（HRCDRHCDIR2I、8M）只说明 DBCS 字面量和数据项的写法，而它们在 Micro Focus 下被拒绝。
- Micro Focus 拒绝：`BS2000`（HRCDRHCDIR1K；Server Express 2.0 和 2.2 SP1 的 cyadir 相同），其页面只说它改变编译器的某些功能，没有说是哪些；“Siemens BS2000 COBOL Syntax Support”（Server Express 4.0 SP2 和 Net Express 5.0 的 lhdsni01）列出了用它时行为不同的语法，这里不支持，其余则交给 Siemens 的手册；`SWITCH-TYPE"3"`（HRCDRHCDIR6V），用于 BS2000 COBOL 的开关 `TSW-n` 和 `USW-n`，需要 BS2000 的运行时附加组件，没有手册说明它。
- 2026-12-17 在网上搜索了这里因手册说明不足而拒绝的 Micro Focus 指令（`COBFSTATCONV`、`HOSTFD`、`INDD`、`OUTDD`、`BS2000`、`SWITCH-TYPE"3"`、`ARITHMETIC"OSVS"`、`PERFORM-TYPE"MVS"`、`RTNCODE-TYPE`、`DPC-IN-DATA`）；在哪里、用什么词搜索：查找记录见 [evidence.md](evidence.md#mf-refused-directives-web)。找到的有：
  - `RTNCODE-TYPE` 和 `DPC-IN-DATA` 的页面（Visual COBOL 11.0 的 GUID-A34A0AD2、GUID-CBAA6E54），现已支持。
  - 关于 `COBFSTATCONV`，状态只由环境变量 `COBFSTATCONV` 指定的程序（16 位系统，Object COBOL 4.1 §4.6.1）或文件处理程序的选项 `CONVERTSTATUS`（Enterprise Developer 11.0 的 BKFHFHFSTAS007、HRFLRHEXFH0V；REUZE Developer 6.0d）转换，后者用 `hoststat` 给出 IBM 的状态，但哪里都没有列出这些状态，而这里两者都不读取，所以仍然拒绝。
  - 关于 `HOSTFD`，COBRT114 和 COBRT203（HRERRHRERR2B、4D）只把不存在的记录区列为可能的原因之一，所以仍然拒绝。
  - 旧知识库中关于 `INDD` 的两篇文章（其中有 KB 3780）只说了其页面所说的内容。
  - 其他指令没有找到更多内容。
- Micro Focus 的 `TRUNCCALLNAME"n"`（HRCDRHCDIR99）：`CALL` 所调用的程序名，无论是文字还是数据项中的，都截为 `n` 个字符。手册没有说明同一源程序中的程序名是否也截断：某个这样的程序的名字与另一个名字被截断后相同，或者名字在一个能容纳截断后名字的数据项中时，该调用会被拒绝。名字超过 `n` 个字符的 `CANCEL` 和 `ENTRY` 会被拒绝，因为该页面只讲了 `CALL` 所调用的名字。
- Micro Focus 的 `DPC-IN-SUBSCRIPT`（HRCDRHCDIRCG）：使用 `DECIMAL-POINT IS COMMA` 时，下标中数字之间的逗号（如 `A(1,2)`）是小数点；这样的下标会被拒绝。逗号旁边有空格时它是分隔符，如 `A(1, 2)`。
- Micro Focus 的 `DPC-IN-DATA`（Visual COBOL 11.0 的 GUID-CBAA6E54）：使用 `DECIMAL-POINT IS COMMA` 时，用 `"XML"`（默认值）时 `XML GENERATE` 以逗号作小数点写出数字，用 `"JSON"` 时 `JSON GENERATE` 这样写，用 `"ALL"` 时两者都这样写，用 `NODPC-IN-DATA` 时两者都不这样写。对 IBM，`JSON GENERATE`“无论”有无该子句都写句点（Enterprise COBOL 6.4 的 Language Reference），而 `XML GENERATE` 中带小数的数字在 IBM 下仍然被拒绝。
- Micro Focus 的 `NOMF`（HRCDRHCDIR4E）：超过 30 个字符的名字会被拒绝，因为该页面说 `LANGLEVEL"10"` 及以下把数据名截为 30 个字符，却没说 `NOLANGLEVEL` 是哪个级别。
- Micro Focus 的 `FOLD-CALL-NAME"UPPER"`（HRCDRHCDIR3F）：`CALL` 和 `CANCEL` 使用的名字都是大写，反正没有 `CASE` 时就是这样。`FOLD-CALL-NAME"LOWER"` 把 `CALL`、`CANCEL`、`ENTRY` 和 `PROGRAM-ID` 的名字变为小写（规则 `run.program-names = "lower-case"`），因此带它的程序和不带它的程序按名字互相找不到，就像在文件名区分大小写的系统上一样。与 `CASE` 同时使用时两者都会被拒绝。
- Micro Focus 的 `MFCOMMENT` 和 `NOMFCOMMENT`（HRCDRHCDIR4F）可以出现在任何位置：从那里起，第一列是 `*` 的行是注释行，或者不是。`SOURCEFORMAT"FREE"` 会设定 `NOMFCOMMENT`。第一列是小于空格的控制字符的行也是注释行（Visual COBOL 8.0 的 HRLHLHINTR01U905 和 HRLHLHCPRO01U979 中的序号，以及 Net Express 3.0 至 4.0 和 Server Express 2.0 的 `lrintr` 和 `lrcpro`）。其他方言不受影响（测试 `control_characters_by_sequence_numbers`）。
  - 第一列的制表符先由默认的 `SOURCETABSTOP`（HRCDRHCDIRCE）展开到其制表位，所以该行是程序文本，从该制表位开始；使用 `NO-SOURCETABSTOP` 时，制表符仍是一个小于空格的字符，该行是注释行。
  - 没有哪一页直接说明这个顺序。证据是间接的：Upgrading to Visual COBOL for Visual Studio 10.0 的“Building the project”（Upgrading_to_VC_for_VS_100.pdf 第 15 页；Cumulative Changes from Net Express to Visual COBOL for Visual Studio 10.0 第 148–149 页是同样的文字；其 HTML 页是 GUID-66D06BD6）说，COBOL 的制表符宽 8 个字符而 IDE 的宽 4 个，所以代码行可能从序号区和指示区（第 1 到 7 列）开始，而不是从第 8 列开始；`SOURCETABSTOP(n)` 可以修正这一点，n 是编译时一个制表符展开成的空格数。可见各区是在制表符展开之后才区分的。
  - Visual COBOL 3.0 for Eclipse 日文版的 GUID-52F3D647 说法相同；据报告，Net Express 5.1 WP1 的 `rhcdirce`（“由检查器解析时”）也这样说，该页不在 reference/ 中。
  - 查过但对这个顺序没有说明的：HRLHLHINTR01U903、U904、U906、U907、U008 和 U999，HRLHLHCPRO01U065、U066、U070、U981 和 U989，`MFCOMMENT`，`SEQCHK`（HRCDRHCDIR5W），`RESEQ`（HRCDRHCDIR5O），`SOURCEFORMAT`（HRCDRHCDIR63），以及 Server Express 4.0 SP2 的兼容性指南。
- Micro Focus 的 `ADDRSV`、`ADDSYN`、`MAKESYN`、`OVERRIDE` 和 `REMOVE` 从其所在位置起改变保留字，无论写在 `$SET` 中还是来自源程序之外（Visual COBOL 11.0 的 HRCDRHCDIR12、13、4C、50 和 5L，以及 Server Express 2.0 的 `cyadir.htm`）。`ADDRSV "w" ...` 保留一个或多个单词；`REMOVE "w" ...` 把它们从列表中去掉，使其可以作为名称。`ADDSYN "r" = "w"` 使一个非保留字代表保留字 `r`；`OVERRIDE` 对一对或多对单词这样做，并且此后 `r` 不再是保留字；`MAKESYN "r1" = "r2"` 使保留字 `r2` 代表 `r1`。`=` 两边必须有空格。不是保留字的单词不能被取别名，保留字也不能作为 `ADDSYN` 或 `OVERRIDE` 的新单词；这样的指令是错误。这些没有与编译器比较过。规则中的 `[names.words]` 对 Micro Focus 也适用。

- **不起作用**的是那些用于列表、消息、速度或程序链接方式的选项，例如 `LIST`、`MAP` 和 `OPT`。它们列于 [options.rs](../../crates/cobaltite-rules/src/options.rs) 中。只有默认值与我们的做法一致的选项也列在那里，例如 Micro Focus 的 `NATIVE"ASCII"`。对 Micro Focus 而言，这类选项就是 `DIALECT"MF"` 的设置（HRCDRHCDIRB7），以及 Visual COBOL 11.0 手册中其他每个指令页面上给出的默认值，例如 `TERMPAGE` 或 `CANCEL`，只要它不依赖别的设置。
- **其他所有选项都会被** `run` 和 `java` **拒绝**，并给出其位置，无论是不受支持还是未知。`check` 对它们给出一条不确定的消息。
- 对 IBM，选项作用于文件中的下一个程序，再下一个程序重新开始。对 Micro Focus 和 GnuCOBOL，选项对其后的所有程序都保持有效。在文件中出现得太晚、无法对其应作用的内容生效的选项，例如两个程序之间的 `$SET NOTRUNC`，会被拒绝。
- 一次运行中的各程序可以有不同的选项。每个程序按自己的选项行事。
- 按 6.4 版 Programming Guide（SC27-8714-03）中各自页面检查的 IBM 选项（测试 `ibm_mdeck_javaiop_currency_sc27_8714_03_pages_358_379_386`）：
  - `CBL` 和 `PROCESS` 中的 `MDECK` 被拒绝："You cannot specify the MDECK option in a PROCESS (or CBL) statement"（第 386 页）。默认值 `NOMDECK` 被接受，与 `NOADATA` 和 `NOEXIT` 一样。
  - 默认值 `NOJAVAIOP`（`NOJIOP`）被接受，不起作用（第 379 页）。`JAVAIOP`（`JIOP`）仍被拒绝。
  - `CURRENCY` 为数字、`A B C D E G N P R S U V X Z` 之一或其小写、空格或 `* + - / , . ; ( ) " =` 之一时被拒绝，因为字面量不得是这些字符（第 358 页）。
  - `CURRENCY` 的字面量保留大小写：`CURRENCY('f')` 使符号为 `f`，而不是 `F`（第 358 页；测试 `ibm_currency_literal_case_quotes_hex_sc27_8714_03_p358`）。它必须写在双引号或单引号中，因此 `CURRENCY(F)` 和表意常量被拒绝，以 null 结尾的字面量、DBCS 字面量和国家字面量也被拒绝。
  - 十六进制字面量被接受，因为该页允许它：`CURRENCY(X'24')` 是 `$`。其字节按源程序的编码解释为字符，与 `CURRENCY SIGN` 子句相同。在该编码中不是一个字符的字节被拒绝。
- `TRUNC(OPT)` 与 `TRUNC(STD)` 相同，但标记为 `open`：只有在数字能放进其 PICTURE 时结果才是确定的。
- `ARITH(EXTEND)` 以 31 位数字计算。浮点在该选项下会被拒绝，但按 `ARITH(COMPAT)` 方式计算之处除外（见下文）；不精确的乘方也会被拒绝。`COMBINED-DATETIME` 与 `INTDATE(LILIAN)` 一起使用时也会被拒绝。
- `cobaltite java` 拒绝 `ARITH(EXTEND)` 和 `DISPSIGN(SEP)`。
- `cobaltite java` 在读取或移入部分之处，与解释器一样执行 `SSRANGE(ZLEN)` 下的引用修饰（cobaltite-java 的测试 `ibm_parts_of_length_0` 比较两者）。在大小随 `OCCURS DEPENDING ON` 变化的组中，以及作为 `CALL` 的实参（BY REFERENCE 或 BY CONTENT）时，它拒绝这样的部分。Micro Focus 的 `SSRANGE"3"` 也是如此，该测试也检查它。
- 在 `SSRANGE(ZLEN)` 下，程序执行时引用修饰的长度可以为 0（6.4 版 Programming Guide 中的 "SSRANGE"）。其起始位置仍须在数据项内。这样的部分是一个零字符的数据项，各语句按其适用于任意大小数据项的规则处理它：从它 `MOVE` 时用空格填充目标（目标为数字时用零），向它 `MOVE` 不改变任何东西，比较时将其视为空格，`DISPLAY`、`STRING` 和 `INSPECT` 在其中找不到任何东西。字面量 0 作为长度无论如何都是错误的，因为 Language Reference 要求长度为正。否则长度必须至少为 1，不是时程序出错终止。`ABD` 和 `MSG` 只决定检查失败时发生什么，而在这里无论哪种情况都是错误。
- 在 `NODYNAM`（IBM 的默认值）下，用字面量 `CALL` 会使被调程序成为调用程序的一部分，`CANCEL` 对它不起作用。一个既以这种方式调用、又被动态调用（通过用数据项 `CALL` 或通过 `DYNAM`）的程序将会存在两份，在这种情况发生时会被拒绝。`SET` 为程序地址时，以同样方式查找程序。
- 在 `PGMNAME(COMPAT)`（IBM 的默认值）下，不在其他程序之中的程序的名称就是其模块的名称：大写，截取前 8 个字符，每个连字符变为 `0`，首字符不是字母时变为一个字母。`PGMNAME(LONGUPPER)` 不截断，`PGMNAME(LONGMIXED)` 按原样取自字面量：此时作为单词的 `PROGRAM-ID` 会被拒绝。无论该选项如何，动态调用和 `CANCEL` 都按模块名查找这样的程序。其他程序之中的程序的名称只用大写。
- 在 `QUALIFY(COMPAT)`（IBM 的默认值）下，名称必须按 1985 年标准的规则唯一，对其他编译器也是如此；cobc 3.2 在任何 `-std` 下都这样做。在 `QUALIFY(EXTEND)` 下，带有其所在全部组项名称的名称即指该数据项，即使另一个数据项在更多的名称中也包含这些名称。对 01 层数据项而言，就是其名称本身。
- 在 `NOZWB` 下，`USAGE DISPLAY` 的带符号整数与字符比较时按 `DISPLAY` 显示的样子进行，符号在某位数字中，因此可以与 `SPACES` 比较。在 `ZWB`（IBM 的默认值）下，比较时不带符号。PICTURE 中有 `P` 的数据项无论如何都会丢失符号；符号单独占一个字符的数据项在 `NOZWB` 下会被拒绝，因为手册没有说明此时比较的是什么。`cobaltite java` 在 `NOZWB` 下拒绝这样的比较。
- 在 `NOADV` 下，用 `ADVANCING` 写的文件的每条记录的第一个字节用于打印机控制字符，不写出。此时带 `LINAGE` 或 `REPORT` 的文件会被拒绝，因为手册没有说明其记录是否有该字节。
- `VLR` 用于长度不同的顺序文件、相对文件或索引文件的记录。在 `VLR(STANDARD)`（默认值）下，对于比程序的记录短或长的记录，`READ` 将 `FILE STATUS` 设为 04。在 `VLR(COMPAT)` 下，如果记录不符合 `RECORD VARYING FROM … TO …`，或在该子句未作说明时不符合程序的记录，则设为 04。这就是 6.4 版 Programming Guide 中 "VLR" 的表格。它也适用于相对文件和索引文件，因为 6.4 版 Language Reference 对每个 `READ` 都有这一规定（"READ statement notes"，以及 "File status key" 中的 04），6.4 版 Migration Guide 的表 11 对 VSAM 文件也给出 04。记录比记录区长的相对文件或索引文件在这里无法打开（39），因此记录永远不会被截断；手册对此没有更多说明。记录长度单一、每条记录前不带长度的顺序文件，仍然只对不完整的最后一条记录给出 04。
- 被拒绝的是 `NUMCHECK` 在针对二进制数据项时带 `ABD`：带 `BIN`、不带任何数据类型，或带多个类型而既无 `BIN` 也无 `NOBIN`，对这些情况 6.4 版 Programming Guide 中的 "NUMCHECK" 没有说明。二进制数据项（但不是 `COMP-5`）的数值位数多于其 PICTURE 时，在其作为发送项使用之处会使程序终止。手册没有说明是哪些用法：6.4 版 Language Reference 只说 2002 年标准定义了这些术语。没有说明的是：二进制数据项作为下标、在引用修饰中、作为 `OCCURS DEPENDING ON` 的对象、作为 `CALL` 的实参（那里的 "Restriction" 对 `BY REFERENCE` 只提到 `ZON` 和 `PAC`），或在 `PERFORM … TIMES` 和 `VARYING`、`SET`、`SEARCH` 和 `GO TO … DEPENDING ON` 中时是否被检查。在大型机不检查的某些地方进行检查，或者反之，会使程序在本应继续执行之处终止，或者反之。按同样的数据类型规则，针对区位十进制数或压缩十进制数带 `ABD` 的 `NUMCHECK` 也被拒绝。这样的无效数字在这里同样会使程序终止（上文的规则 `run.invalid-zoned`），但终止于读取其值之处，而不是 `NUMCHECK` 检查它之处：在每条语句之前检查每个发送项，带 `ALPHNUM` 时也检查移入数字的字母数字发送项，带 `LAX` 时某些值算作有效（6.4 版 Programming Guide 中的 "NUMCHECK"，SC27-8714-03，第 388-390 页）。`NUMCHECK` 带 `MSG` 时不起作用，因为它只增加一条消息。
- 手册也没有说明编译器会去掉 `NUMCHECK` 的哪些检查。因此，带这类数据的程序在运行时是否终止，取决于没有任何页面描述的分析，二进制数据项与区位或压缩十进制数据项都是如此。
  - 从 6.3 起，编译时发现的无效数据会给出错误级消息，"and the check is removed"，无论 `MSG` 还是 `ABD`（6.4 版 Migration Guide，GC27-8715-03，第 xl、172 页）。
  - "There may be fewer messages at higher OPT levels"（6.4 版 Programming Guide，第 389 页）。
  - 检索记录见 [evidence.md](evidence.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove)。
- 在 `ARITH(EXTEND)` 下，接收项和操作数全部为 `COMP-1` 或 `COMP-2` 数据项、且没有乘法和乘方的算术语句会被执行。它以单精度或长精度计算，与 `ARITH(COMPAT)` 相同（6.4 版 Programming Guide 中的 "Floating-point data and intermediate results"，SC27-8714-03，第 800 页）。
  - 其中若有浮点字面量或外部浮点数据项，就成为扩展精度，会被拒绝。
  - cobaltite-interp 的测试 `ibm_extended_floats_sc27_8714_03_p800` 用两个选项比较这类语句。编译后的程序使用相同的下降；Java 整体拒绝 `ARITH(EXTEND)`。
- 被拒绝的是 `ARITH(EXTEND)` 下其他的浮点运算，包括与浮点字面量的比较，它以 128 位的十六进制浮点计算（6.4 版 Programming Guide 中的 "Intermediate results and arithmetic precision" 和 "Floating-point data and intermediate results"）。对此手册没有说明：每次运算的结果有多少位十六进制数字，以及如何舍入到这些位数；定点数据项从这样的数中获得多少位数字（"Conversions and precision" 对 `COMP-1` 给出 9 位、对 `COMP-2` 给出 18 位，对扩展精度则没有说明）；以及 `SQRT` 和 `LOG` 等浮点函数在扩展精度下的结果。在 `ARITH(COMPAT)` 下，运算结果取最接近的可表示数，如上文所述；而扩展精度下的函数需要的不止于此。

用 cobc 3.2 探明的情况：它接受 `$SET` 和 `>>SET` 之后的任何名称，而它不认识的名称，例如 `TRUNC`、`APOST` 和 `IBMCOMP`，不起作用。它忽略 `CBL`、`PROCESS` 和 `>>PROPAGATE`，并给出警告。我们也这样做。因此 `CBL` 或 `PROCESS` 行中的 `DEFINE` 不会给 `>>DEFINE … AS PARAMETER` 提供值（用 `-std=default`、`ibm` 和 `mf` 实测；测试 `gnucobol_ignores_define_in_cbl_cobc_3_2_measured`）。读取器按给它的方言跳过该 `DEFINE` 以及 `NODEFINE`。以库方式调用时，若解析时没有给方言，或给的方言与规则所针对的不同，程序会被拒绝，而不是在它们被另作处理的情况下运行：GnuCOBOL 的规则下它们已生效时，IBM 的规则下它们被忽略时（6.4 版 Programming Guide，SC27-8714-03，第 360-361 页；测试 `define_in_cbl_read_otherwise_refused_cobc_3_2_measured_sc27_8714_03_pp_360_361`）。我们不支持而它支持的内容会被拒绝：`ASSIGN` 的其他值，以及处理程序不是 `EXTFH` 的 `CALLFH`，此时每条文件语句都以 FCD3 调用该程序（GnuCOBOL 3.2 手册只有 "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module"）。单独的 `CALLFH` 和 `CALLFH"EXTFH"` 被接受，因为 cobc 3.2 生成的代码与没有它们时相同（用 `-C` 实测）。`REMOVE` 被拒绝，因为 cobc 3.2 遇到任何 `REMOVE` 都会中止（在 Windows 上状态为 127，在 Linux 上为浮点异常）；见 [evidence.md](evidence.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove)。`ADDRSV`、`ADDSYN`、`MAKESYN` 和 `OVERRIDE` 从其所在位置起改变保留字，在拷贝簿中以及对其后的程序也是如此。`COMP1"BINARY"` 使 `COMP-1` 成为与 `BINARY-SHORT SIGNED` 相同的数据项，其 PICTURE 不起作用；文件中最后一个 `COMP1` 对整个文件有效，无论它在何处（规则 `storage.comp-1`，`"float"` 或 `"binary-short"`）。`ASSIGN"EXTERNAL"` 和 `ASSIGN"DYNAMIC"` 对其后 `ASSIGN` 子句中的名称有效，在同一程序中也是如此，即使位于 `ASSIGN` 与名称之间，对其后的程序也有效。在 `ASSIGN"EXTERNAL"` 之后，这样的名称在未声明之处不会成为数据项。

### cobc 的选项

cobc 的某些选项是规则，由 `--rules` 和项目的 `rules` 给出：

| cobc 3.2 | 规则 |
| --- | --- |
| `-std=ibm`、`-std=mf` | `GC,GC+IBM`、`GC,GC+MF` |
| C 的 `long` 为 8 字节（如在 Linux 上）或 4 字节（如在 Windows 上） | `GC,GC-LP64`、`GC,GC-LLP64` |
| `-fintrinsics=PI,E`、`-fintrinsics=ALL` | 在规则文件中 `[names]` 下的 `intrinsics = ["PI", "E"]` 或 `["ALL"]` |
| `-freserved=EXAMINE`、`-fnot-reserved=FILE`、`-freserved=FOO=DISPLAY` | `[names.words]` 下的 `EXAMINE = "reserved"`、`FILE = "not-reserved"`、`FOO = { alias = "DISPLAY" }` |
| `-freserved-words=ibm`，以及 cobc 的其他列表 | `[names]` 下的 `reserved-words = "ibm"` |
| `-fregister=LIN,COL` | 在 `[names]` 下的 `registers` 中，在方言的寄存器之后加上 `"LIN"` 和 `"COL"` |
| `-fhp-octal-literals=ok`（或 `warning`、`archaic`、`obsolete`） | `[types]` 下的 `hp-octal-literals = true` |

使用 `hp-octal-literals` 时，`%377` 是数 255，与 cobc 3.2 的理解相同：在需要字符的地方也是如此，`DISPLAY %17` 显示 `15`。它最多有 22 位八进制数字。没有该规则时，这样的字面量是错误，与 cobc 相同。`-fhp-octal-literals=skip` 和 `ignore`（cobc 在其下将其视为 0）没有建模。

别名必须代表该方言保留的一个单词。方言没有其语法的保留字因此不能作为名称，但也不会被理解。

GnuCOBOL 的保留字，以及 `-freserved-words` 的各列表（`acu`、`bs2000`、`cobol85`、`cobol2002`、`cobol2014`、`gcos`、`ibm`、`mf`、`mvs`、`realia`、`rm`，以及与不带该选项相同的 `default`），就是 3.2 的 `cobc --list-reserved` 在使用它们时给出的单词，不含它所说的上下文相关的单词。不支持自己文件中的列表。`[names.words]` 修改列表中的单词。GnuCOBOL 保留而这些列表不保留的单词，在源程序声明它之处是名称；作为关键字使用时，严格模式会报告它，因为此时 cobc 什么都编译不了。带 `OVERRIDE` 的 `$SET` 所释放的单词在那里不予考虑。`names.reserved-words` 对其他方言会被拒绝，`[names.words]` 则对 GnuCOBOL 和 Micro Focus 以外的方言会被拒绝；Micro Focus 也用指令改变其保留字（参见[源程序中的选项](#源程序中的选项)）。

使用 `intrinsics` 时，内部函数的名称不带 `FUNCTION` 即表示该函数，即使有数据项同名也是如此。`check` 认识它；`run` 和 `java` 拒绝这样的函数，就像它们拒绝 `REPOSITORY` 中的 `FUNCTION ALL INTRINSIC` 一样。

不带选项时，cobc 3.2 还会做以下事情，我们在 `--dialect GC` 下也这样做：

- 不在 `COPY ... IN` 或 `OF` 所指定的库中的拷贝簿，会从别处获取，就像没有指定库一样，并给出警告。
- 未定义的名称，在由整数、字符字面量和常量构成的、永远不为真的条件之后，只给出警告，例如在有 `78 K VALUE 115` 时的 `IF K < 16`：作用于其后直至下一个条件或 `ELSE` 的语句，在 `END-IF` 之后也是如此，直到句子结束。模型在 `crates/cobaltite-semantics/src/never.rs` 中，包括 `EVALUATE`、`WHEN` 和 `PERFORM ... UNTIL`；规则为 `names.warn-after-constant-conditions`。`check` 对此给出一条备注，`run` 拒绝它。

### Micro Focus 的 LINE SEQUENTIAL 文件

按其手册，使用默认的运行时开关 N（开）和 T（关）：在 x"1F" 及以下的每个字符之前写一个 NUL，读取时再去掉；前面没有 NUL 的制表符变为空格，直到 8 的倍数之后的下一列；空格不写成制表符。行在 Windows 上以 x"0D0A" 结束，在 UNIX 上以 x"0A" 结束（BKFHFHORGSS005）。哪一种由规则的 `platform` 决定，而不是由运行 Cobaltite 的机器决定（[semantic-rules.md](semantic-rules.md)）；没有 `platform` 时，这类文件既不读也不写。这类文件可以 `I-O` 方式打开，`REWRITE` 用一条在磁盘上同样长的行替换最后读取的行，如果更长则给出 44。手册没有说明的情况会使程序以不支持为由终止：在磁盘上更短的行的 `REWRITE`，比记录更长的行（其余部分由下一个 `READ` 读到），以及前面没有 NUL 的控制字符。Java 也是如此。

### Micro Focus 中不存在的文件

使用指令 `OPTIONAL-FILE`（默认，HRCDRHCDIR4W）时，`OPEN I-O` 和 `OPEN EXTEND` 把文件当作 `OPTIONAL`，除非它是 `NOT OPTIONAL`（HRLHLHPDFA07 中的 `OPEN`）：不存在的文件会被创建，状态为 05，即 `OPTIONAL` 文件原本不存在时的状态。顺序文件、行顺序文件、相对文件和索引文件都是如此。以前只有带 `OPTIONAL` 的文件会被创建，其他文件给出 35，与 IBM 和 GnuCOBOL 相同。使用 `NOOPTIONAL-FILE` 时，`I-O` 给出 35。这时对这样的文件 `EXTEND` 会被拒绝，因为 `OPEN` 说会创建文件，而该指令说这是错误。

### IBM 中文件的环境变量

文件位于环境变量 `DD_` 加文件名所指之处，或者只用文件名的那个环境变量所指之处；都没有时，就用文件名本身。对 IBM，这个文件名是 assignment-name 的外部名，即 `label-` 和 `S-` 或 `AS-` 之后的部分（SC27-8713-03 第 142 页）。解释器、原生代码和 Java 都这样做。

对 IBM，只用文件名的那个变量存放的是动态分配的选项，而不是路径（规则 `run.files.variable-contents = "allocation"`，"Assignment name for environment variable"，第 143-145 页）：

- QSAM 文件和行顺序文件用 `PATH(` 加绝对路径，此时文件就是它。
- 或者用 `DSN(` 加 z/OS 的数据集，并带第 144 和 145 页为 QSAM 文件和 VSAM 文件画出的选项。这里无法分配数据集，所以 `OPEN` 给出状态 98，选项无效时也一样（第 143 页），对 `SORT ... USING` 和 `GIVING` 也是如此；选项按图检查，选项的值本身属于 z/OS。

其他方言把这个值当作路径：

- GnuCOBOL（cobc 3.2，`-std=default` 和 `ibm`，手工测量）把这个值当作路径，即 `"path"`，RM/COBOL 也是如此（RM/COBOL 12 的 User's Guide 第 24-25 页和第 68-70 页）：这时 `PATH(...)` 是一个不存在的文件夹 `PATH(` 中的名字。
- Micro Focus 也把它当作路径，但查找方式不同，见下文。

### 文件的环境变量：Micro Focus

Micro Focus 对文件名（常量、数据项的内容或 `ASSIGN TO EXTERNAL` 的名字）逐个元素进行映射（规则 `run.files.variable-contents = "micro-focus"`；Enterprise Developer 11.0 的「ファイル名マッピング」BKFHFHNAMEU002，与 Visual COBOL 11.0 的 Filename Mapping，xyn1742952235418 相同）。

元素如何映射：

- 元素是分隔符之间的部分，Windows 上分隔符是 `\`，UNIX 上是 `/`。
- 对每个元素，先去掉前面的 `$`，查找环境变量 `dd_` 加该元素，再查找 `DD_` 加该元素（Server Express 4.0 SP2 mgfile 的「Filename Mapping」，例 1 和例 2），只有在 `ASSIGN TO EXTERNAL` 或带 `$` 时才查找只用该元素的变量。
- 找到的值替换该元素，否则保留该元素，但在含有分隔符的名字中，带 `$` 的元素连同其分隔符一起去掉。
- 因此 `ASSIGN TO "$file1"` 位于 `dd_file1`，其次是 `file1`，否则就是 `$file1`（HHFLCHNAME06）；常量 `"F"` 不会用变量 `F`。
- `ASSIGN TO EXTERNAL UT-S-MASTER` 的名字是最后一个连字符之后的部分，即 `MASTER`（HRLHLHPDF209、BKFHFHNAMES006）；其后什么都没有时，程序不执行。
- IBM 的选项 `PATH(` 和 `DSN(` 不读取。
- 分隔符取平台的，平台由规则给出（`platform = "windows"` 或 `"unix"`），而不是运行程序的计算机；平台未知时，两种平台映射结果不同的名字不会打开，程序停止并说明理由。

不支持且出现时拒绝的有：

- `$$` 和 Fileshare 服务器。
- 含 `;` 的值（多条路径，BKFHFHNAMES009）。
- 以 `<`、`>` 或 `|` 开头的值（管道，BKFHFHNAMES012）。
- 在含分隔符的名字末尾、没有变量映射的带 `$` 元素，因为手册没有说明此时剩下什么。

引号和转义字符，两者都在运行时配置中设置（见下文）：

- 含空格的名字放在引号中，引号不是名字的一部分（「ファイル名の動的割り当て」BKFHFHNAMES005 的例 2），在所有平台上都如此：引号是调节项 `filename_quote_char`，默认为 `"`，两个引号表示一个引号（HRRTRHRTCF11，没有指明平台）。
- 设置了调节项 `filename_escape_char` 时，其后的字符原样作为名字的一部分，转义字符本身不是（HRRTRHRTCF12）；`$`、`\` 或 `/` 前的转义字符以及末尾的转义字符会被拒绝，因为没有页面说明映射如何处理它。

映射的步骤按规则给出的版本（`syntax = "MF:<version>"`）；不给版本时按最新版本，即上文所述。各版本的手册在三处不同，每个版本按自己的手册：

- 从 Server Express 4.0 SP2 和 Net Express 5.0 起映射每个元素（Server Express 4.0 SP2 和 5.0、Net Express 5.0 的 fhname；Net Express 5.1 WrapPack 1 和 Server Express 5.1 WrapPack 2 的 fhname_7；Enterprise Developer 3.0 到 11.0 的 BKFHFHNAMEU002）。Enterprise Developer 2.1 到 2.3 的页面不在镜像上，它们夹在映射每个元素的版本之间，也映射每个元素。
- Server Express 1.0、2.0、2.2 和 Net Express 3.0、3.1、4.0 只映射第一个元素（各自的 fhname；Server Express 2.2 用的是唯一找到的日文页）。名字的其余部分照原样保留。
- 从 Server Express 4.0 SP2 起在 `dd_` 之后找 `DD_`（4.0 SP2 的 mgfile，BKFHFHNAMEU002）。更早的 fhname 都只说 `dd_`，但没说不找 `DD_`（Object COBOL 4.1 两者都找），所以在这些版本中，只有 `DD_` 变量能映射的名字被拒绝。
- Server Express 1.0 到 2.2 在变量名中把元素里的 `.` 写作 `_`（"you must replace the "." with the underscore character"，fhname）；Net Express 不这样，Server Express 4.0 SP2 起也不这样。

Object COBOL 4.1（`MF:OC4.1`，以及级别 10）有自己的步骤（其 fhname 的 2.3）：

- 只映射第一个元素，用 `dd_` 或 `DD_`，`.` 写作 `_`；`ASSIGN TO EXTERNAL` 时也用元素本身；
- 以分隔符、`-` 或数字开头的名字不映射；
- 拒绝：`$`，该页没有说明；带连字符的 EXTERNAL 名字，该页只说 "the last element of the filename following the final hyphen is significant"，没说是哪个文件；`dd_` 和 `DD_` 都设置且路径不同。

只给级别 11（`MF:11`）时，Windows 上是 Net Express 3.0、3.1，UNIX 上是 Server Express 2.0、2.2，由规则的平台决定。

手册分不出版本时，只有该版本可能的每种步骤都得到同一个文件，才打开这个名字；否则程序停止，并说明各步骤得到的文件：

- 级别 12：Net Express 4.0 只映射第一个元素，Server Express 4.0 SP2 映射每个元素。
- Server Express 4.0 SP1（`MF:SX4.0SP1`）：其英文 File Handling 不在任何镜像上，Wayback Machine 也没有存档。其日文 fhname 与 2.2 的字节相同，而 Server Express 5.0 和 5.1 的日文页仍写第一个元素、英文页已写每个元素，所以 2.2 之后的日文页不能说明步骤。
- 级别 1 到 9：有 `dd_` 映射（DG/UX 的 COBOL 4.0.5），但没有找到其步骤的页面，所以上面每种步骤都算。

`ASSIGN TO DYNAMIC data-item` 在打开文件时从数据项取文件名（HRLHLHPDF209；BKFHFHNAMES005 及其示例 HHFLCHNAME02），并像其他数据项的内容一样映射，即用 `dd_` 和 `DD_`，不用只有名字的变量。它不能带常量（HRLHLHPDF209）。程序没有声明该数据项时，Micro Focus 的编译器会自动生成一个 PIC X(255) 的数据项（BKFHFHNAMES005），Cobaltite 也这样做：在工作存储节中生成一个 77 级、不带 VALUE 的数据项，程序可以向它 MOVE。HRLHLHPDF209（以及 Server Express 4.0 SP2 的 lhpdf209、Object COBOL 4.1 的 lrpdf2）中的一句 "If the DYNAMIC option is used, the word specified for the external file-name is interpreted as external-file-reference" 与同一页（"the value of literal-1 or data-name-1 ... is the specified file's name"）和 BKFHFHNAMES005 相矛盾；这里遵循后两者。

COBDATA 给出若干位置，Windows 上以 `;` 分隔，UNIX 上以 `:` 分隔；经过上述映射后名字中不含 `\` 或 `/` 的文件，在这些位置中查找（Visual COBOL 11.0 的「環境変数」HRENRHENVV01，4.0 起相同）。

- 该页没有说明的部分取自 Server Express 4.0 SP2 的 COBDATA（cyaenv，付録 A）：空的位置表示当前目录；取第一个能读取该文件的位置；哪里都没有的文件在第一个位置创建。
- COBDATA 已设置时，以 `-` 开头的名字会被拒绝，因为该页说 `dd_` 和 COBDATA 都不映射它，而 11.0 的页面没有说明；平台未知时任何名字都会被拒绝，因为位置的分隔符取决于平台。

用 `DIALECT"ACU"` 编译时，带子路径的名字也在 COBDATA 的各位置中查找，与不带子路径的名字相同："RM/COBOL または ACUCOBOL-GT レガシー コードを最新化するユーザーはファイルの割り当てでサブパスを使用できますが、各ファイル処理システムの関連する DIALECT 値または IDXFORMAT 値を使用してコンパイルする必要があります"（Enterprise Developer 和 Visual COBOL 3.0 到 11.0 的 HRENRHENVV01）。

- 因此 `COBDATA=/a:/b` 时，`d/in.txt` 是 `/a/d/in.txt` 或 `/b/d/in.txt` 中第一个能读取的。
- 这里只有 `DIALECT"ACU"` 这样做：`DIALECT"RM"` 和 `"0"` 以外的 `IDXFORMAT` 在编译时被拒绝，单独的 `ACU` 指令不是 DIALECT。
- 拒绝：从根开始的名字（以 `/` 或 `\` 开头，或 Windows 上带驱动器），因为该页没有说明它是否接在位置之后。
- 测试：`cobaltite-runtime` 的 `cobdata`，`cobaltite-java` 的 `cobdata_subpaths`，以及 `cobaltite-cli` 编译测试的 `cobdata-acu-mf`（解释器和原生代码）。

`cobaltite-interp` 的测试 `variables_hold_paths_for_micro_focus`、`assign_to_dynamic` 和 `platform_constants_not_known`，`cobaltite-runtime` 的 `filename_mapping_of_micro_focus` 和 `cobdata`，以及 `cobaltite-java` 的 `filename_mapping` 和 `assign_to_dynamic` 固定了这些行为。解释器、原生代码和 Java 都这样做。

扩展文件映射器 Mfextmap（Enterprise Developer 11.0 的 BKFHFHNAMEU003、BKFHFHNAMES016 至 BKFHFHNAMES019，示例 HHFLCHNAME04；Visual COBOL 没有这些页面）在运行时配置含有 `set environment_mapper=TRUE` 时读取（HRRTRHRTCF06；默认为 FALSE；运行时配置见下文）。

- 在哪里找 `mfextmap.dat`（BKFHFHNAMES017）：设置了 MFEXTMAP 时，在它的每个目录中找，第一个有该文件的目录给出条目；都没有时只看环境变量。没有 MFEXTMAP 时：先当前目录，再 COBDIR 的每个目录。
- 多条路径：MFEXTMAP 和 COBDIR 都可以有多条（"Both MFEXTMAP and COBDIR can have multiple paths defined"，BKFHFHNAMES017 和 Net Express 5.1 fhname 的 Mapper File Location），用 `;` 分隔，即 Windows 上 COBDIR 的形式（`[;] path-name [; path-name ] ...`，Object COBOL 4.1 的 prwrit 1.12）。空路径是当前目录。
- 它的每一行是一个分配名，后面是物理名，含空格时放在引号中（BKFHFHNAMES016）；在上述映射中，它的名字算作环境变量。
- 该调节项只用于原生 COBOL（HRRTRHRTCF06），所以解释器和原生代码读取映射器，Java 不读取。

会被拒绝并说明理由的有：

- UNIX 上的映射器，因为 MFEXTMAP 只出现在 Windows 的环境变量中（HRENRHENVV01），不在 UNIX 的环境变量中（BKCYCYAENV），Object COBOL 4.1 也说 UNIX 上没有它；平台未知时的映射器。
- `mfextmap.dat` 和环境变量给出不同值的名字，或者只有大小写不同才匹配的名字，因为没有页面说明哪个优先。
- 物理名后面的选项，例如 `(printer)`，没有页面说明。

`cobaltite-runtime` 的测试 `external_file_mapper` 固定了这些行为。

常量名字保留其中的空格，因为编译器会给它加上引号（BKFHFHNAMES004）。数据项的值含有空格而不在引号中时，打开文件时会被拒绝：

- BKFHFHNAMES005 说在 Windows 上这样的名字必须放在引号中，而 11.0 及以前的页面都没有说明不加引号时是什么（查阅过：BKFHFHNAMES002、BKFHFHNAMES005、HRRTRHRTCF11 `filename_quote_char`、Server Express 4.0 SP2 的 cyaenv，以及 HRCLRHCALL0A，其中名字在第一个空格处结束，但那是程序名）。
- 在 UNIX 上值也可以放在引号中：虽然只有 BKFHFHNAMES005 的 Windows 示例有引号，但 HRRTRHRTCF11 没有指明平台；以前仅凭该示例而拒绝了它们。

`cobaltite-runtime` 的测试 `filename_mapping_of_micro_focus` 和 `quotes_and_escapes_of_the_configuration` 固定了这些行为；解释器、原生代码和 Java 都这样做，Java 使用默认的引号，因为它不读取配置（见下文）。

查过而没有说明的（2026-12-19）：Server Express 1.0 至 5.1、Net Express 3.0 至 5.1 WrapPack 1 和 Server Express 5.1 WrapPack 2 的 fhname，Object COBOL 4.1（fhname 2.3 和 2.3.5，pradva 2.4，prwrit 1.12），Enterprise Developer 3.0 至 11.0（BKFHFHNAMEU002、BKFHFHNAMES016 至 BKFHFHNAMES019、HRLHLHPDF209、HRLHLHCLANU005、HRRTRHRTCF06），Enterprise Developer 11.0 的英文 File Handling 页面，Server Express 4.0 SP2 的 cyaenv 和 cyconf，以及 Personal COBOL 1.1（1996）的示例和 `oocobol.err`：

- `ASSIGN TO EXTERNAL` 的字用于 `dd_` 时的大小写：HRLHLHCLANU005 说 COBOL 字中小写等于大写，没有常量时外部名转为大写，但没有列出 external-file-reference；没有页面说明 `dd_` 得到的大小写。Cobaltite 按大写取这个字。
- 带分隔符的名字的最后一个元素以 `$` 开头且没有变量映射它：各 fhname 都说该元素与 "the first slash" 一起去掉，而没有说明它是最后一个元素时剩下什么。
- 映射器与环境变量给出不同值，以及仅大小写不同才匹配的名字：fhname 的 Mapper File Location 和 BKFHFHNAMES017 说没有文件时只看环境变量，BKFHFHNAMEU002 把映射器的条目叫作扩展环境变量，但没有页面说明两者都有这个名字时哪个优先。
- 物理名后面的选项：BKFHFHNAMES016 和 Net Express 5.1 fhname 的 Mapper File Structure 给出 `myfile "my file name(printer)"` 作为文件处理器选项的位置，但这些版本的页面都没有说明有哪些选项、各做什么。

### Micro Focus 的设备名

`device_name_detection` 为 TRUE（默认值，HRRTRHRTCF1S）时，文件名经过文件名映射后若是设备名，文件就在该设备上打开；名字可以来自静态、动态或外部分配（BKFHFHNAMES011）。哪些名字，在哪个平台上：

| 名字 | UNIX | Windows | 是什么 |
| --- | --- | --- | --- |
| `:CI:`、`stdin` | ✔ | ✔ | 标准输入，`ACCEPT` 也读它 |
| `:CI`、`RDR` | 拒绝 | ✔ | 同上 |
| `:CO:`、`stdout` | ✔ | ✔ | 标准输出，`DISPLAY` 也写它 |
| `:CO` | 拒绝 | ✔ | 同上 |
| `:CE:`、`stderr` | ✔ | ✔ | 标准错误，`DISPLAY UPON SYSERR` 也写它 |
| `ERR`、`ERR:` | 拒绝 | ✔ | 同上 |
| `CON`、`CON:` | 拒绝 | ✔ | 控制台：`OPEN INPUT` 时是标准输入，`OUTPUT` 和 `EXTEND` 时是标准输出 |
| `NUL`、`:BB` | 拒绝 | ✔ | 写入的内容被丢弃 |
| `LPT1`、`LPT2` | 文件 | 拒绝 | 打印机 |
| `PRN`、`LST`、`LPT`、`:LP`、`LPT3` 及以后 | 拒绝 | 拒绝 | 打印机 |
| `COM1`、`COM2` 及以后、`AUX` | 拒绝 | 拒绝 | 通信端口 |
| `PUN` | 拒绝 | 拒绝 | 标准辅助流 |

名字的来源：

- 在 UNIX 上，设备是 Server Express 4.0 SP2 的那些，大小写须一致（prdevc 的 15.2.1）；`PRINTER` 和 `PRINTER-1` 分配到的 `LPT1` 和 `LPT2` 是当前目录中的文件（prdevc 的 15.2.3；BKCGCGRMCIS002F004）。HRRTRHRTCF1S（没有指明平台）和 BKFHFHNAMES011 的其他名字，以及这 6 个名字的其他大小写写法，在 UNIX 上都会被拒绝，因为没有页面说明在 UNIX 上以哪个为准。
- 在 Windows 上，名字是 Object COBOL 4.1 的 32 位运行时系统的那些（prdevc 的表 14-1）和 HRRTRHRTCF1S 的那些，不分大小写，因为 BKFHFHNAMES011 和 HHFLCHNAME05 分配的是 `con` 和 `lpt1:`；`CON`、`PRN`、`LPT1` 至 `LPT3`、`COM1` 和 `COM2` 后可以带冒号（BKFHFHNAMES011），`ERR` 也可以（表 14-1）。
- 打印机和端口会被拒绝，因为没有页面说明打印或发送什么。
- 平台未知时，名字除非在两个平台上相同，否则会被拒绝。

只有顺序文件和行顺序文件可以在设备上（Object COBOL 4.1 prdevc 的 16.2.2）：

- 相对文件和索引文件会被拒绝，记录长度可变的顺序文件也会被拒绝，因为没有页面说明其头部是否在那里读写。
- 设备的 `OPEN I-O`、读标准输出、标准错误或 `NUL`、写标准输入都会被拒绝，因为没有页面说明它们做什么。
- 记录从 `ACCEPT` 所读的输入中读取：行顺序文件一次一行，其他文件一次读最长记录那么多字节，这样 `ACCEPT` 得到的是其后的内容；写入的内容去往 `DISPLAY` 所写之处，并与之保持顺序。
- `SORT` 和 `MERGE` 的 `USING` 和 `GIVING` 也同样读写它们。
- `device_name_detection` 为 FALSE 时，这些名字是文件名。
- JVM COBOL 默认使用 Micro Focus 的文件处理程序（GUID-531C23B5），其中没有 `LPT2` 及以后的设备（BKDNDNMIGRS006），而 `device_name_detection` 是原生 COBOL 的调节项，因此 Java 像默认值那样把这些名字当作设备。

`cobaltite-runtime` 的测试 `device_names_of_micro_focus` 和 `files_on_devices`、`cobaltite-interp` 的 `devices_of_micro_focus` 和 `device_name_detection`、`cobaltite-java` 的 `devices`，以及编译程序的 `devices-mf` 固定了这些行为。

### Micro Focus 的运行时配置

运行开始时、执行第一条语句之前，按规则 `run.configuration = "micro-focus"` 读取运行时配置文件（Enterprise Developer 11.0 的 HRRTRHRTCF01）。

文件在哪里：

- COBCONFIG 指定该文件；没有 COBCONFIG 时，UNIX 上是 `$COBDIR/etc/cobconfig`（Server Express 4.0 SP2 cyconf 的 14.2），Windows 上是 `$COBDIR\cobopt.cfg`（Net Express 3.1 fhname 的 3.5.3）。
- 平台未知时，只有这两个文件之一存在才拒绝运行。
- 文件不存在不是错误（HRRTRHRTCF01）。

文件的内容：

- 各行按 HRRTRHRTCF01S001：`set tuner=value`、`setenv name value`、`#` 注释和空行，每行最多 80 个字符；以 0 开头的数是八进制，以 `0x` 开头的是十六进制（cyconf 的 14.3）。
- 错误的行，或者超出调节项范围的值，会像 COBRT079 那样使运行停止（HRERRHRERR1T），除非之前已将 `cobconfig_error_report` 设为 FALSE，此时跳过该行（HRRTRHRTCF04）。
- 不是调节项的名字不报告（cyconf 的 14.4）；大小写不同的调节项会被拒绝，因为没有页面说明大小写是否有区别。
- `setenv` 在 UNIX 上为本次运行设置变量，优先于环境（HRRTRHRTCF01）；在 Windows 上以及平台未知时会被拒绝。

HRRTRHRTCF02 的 53 个调节项中，以下会改变 Cobaltite 的结果，按其页面实现：

| 调节项 | 页面 | 作用 |
| --- | --- | --- |
| `cobconfig_error_report` | HRRTRHRTCF04 | FALSE：跳过其后的错误行 |
| `command_line_accept` | HRRTRHRTCF0R | TRUE：第一个 ACCEPT 的作用与 ACCEPT FROM COMMAND-LINE 相同，标准输入上行顺序文件的第一个 READ 得到命令行；之后的都读取输入（Micro Focus COBOL for UNIX 的 Passing the Command Line，MPE/iX 5.0）。各页面说法不一致的情况会被拒绝：ACCEPT 取走命令行之后，另一个程序的 ACCEPT 或 READ；READ 取走之后，ACCEPT 或另一个文件、另一次打开的 READ；第一个 ACCEPT 的目标不是字母数字项；第一个 READ 的文件不是行顺序文件 |
| `current_year`、`current_month`、`current_day` | HRRTRHRTCF0V、HRRTRHRTCF0U、HRRTRHRTCF0T | `ACCEPT` 和函数得到的日期；未设置的部分仍取计算机的 |
| `current_hour`、`current_minute`、`current_second` | HRRTRHRTCF1A、HRRTRHRTCF1B、HRRTRHRTCF1C | 时间，同上 |
| `datewarp_dynamic`、`timewarp_dynamic` | HRRTRHRTCF1D、HRRTRHRTCF1N | TRUE：日期或时间从所设的值起像时钟一样前进 |
| `device_name_detection` | HRRTRHRTCF1S | 默认的 TRUE：设备名就是设备（见上文的设备名）；FALSE：它们是文件名 |
| `environment_mapper` | HRRTRHRTCF06 | 上文的外部文件映射器；仅 Windows |
| `filename_quote_char`、`filename_escape_char` | HRRTRHRTCF11、HRRTRHRTCF12 | 上文的文件名引号和转义字符 |

不成立的日期，例如月份只有 30 天时的 `current_day=31`，以及部分动态、部分静态设置的日期或时间，会被拒绝，因为页面没有说明此时如何。

`mainframe_floating_point`（HRRTRHRTCF1I，默认 FALSE，仅原生 COBOL）和优先于它的环境变量 `MAINFRAME_FLOATING_POINT`（“環境変数の設定はチューナーの設定よりも優先されます”；HCOMCMFLTPRUNNING）决定 COMP-1 和 COMP-2 的格式：`true` 是 IBM 十六进制格式，其他任何值是 IEEE（“「true」以外に設定した場合は、「false」に設定した場合と同じ効果があります”，HCOMCMFLTPS006、HCOMCMFLTPS007；Server Express 4.0 SP2 的 cyaenv）。

- Micro Focus 的规则给出的就是 IEEE（默认的 NONATIVE-FLOATING-POINT，HRCDRHCDIRBD），所以调节项 FALSE 以及 `true` 以外的变量值都被接受。
- 配置文件中的 `setenv` 优先于环境。
- 运行中所有程序都用 `NATIVE-FLOATING-POINT` 编译时不拒绝，因为它使这些程序不论变量和调节项如何都是 IEEE（HRCDRHCDIRBD、HCOMCMFLTPS002、HCOMCMFLTPS007）。只要有一个程序没有它，运行就像下面那样被拒绝。
- 十六进制格式在运行开始时被拒绝：变量为 `true`，或变量未设置而调节项为 TRUE 时。页面给出了它的范围（HCOMCMFLTPS010），并说结果“IBMメインフレームと互換性のある”（cyaenv），但没有说明运行时如何用它计算，也没有说明 DISPLAY 显示这种数据项的什么；而这里格式在下降程序时就已确定。
- `TRUE`、`True` 等 `true` 的其他写法会被拒绝，因为页面没有说明它们是否算作 `true`。
- 在 JVM COBOL 中由 MAINFRAME-FLOATING-POINT 指令决定格式（GUID-1A961A27）。

2026-12-19 查过：HRRTRHRTCF1I、HRCDRHCDIRBD、GUID-1A961A27、HRENRHENVV01、BKCYCYAENV、HCOMCMFLPT、HCOMCMFLTPUSING、HCOMCMFLTPS002、HCOMCMFLTPRUNNING、HCOMCMFLTPEVAR、HCOMCMFLTPS005 到 HCOMCMFLTPS008、HCOMCMFLTPS010（Enterprise Developer 11.0），以及 Server Express 4.0 SP2 的 cyaenv。

其余 38 个调节项都按各自的页面逐个做了决定（2026-12-19）。按页面只影响速度、内存、跟踪、日志或转储、调试器，或程序之外的环境的调节项，接受其页面允许的任何值；语法不允许的值会像 COBRT079 那样终止运行：

| 调节项 | 页面 | 为什么运行结果不变 |
| --- | --- | --- |
| `default_cancel_mode`、`subsystem_cancel_mode` | HRRTRHRTCF0Y、GUID-F8CFC95F | "プログラムの動作については、論理キャンセルでも物理キャンセルでも変わりはありません" |
| `dynamic_dictionary_limit`、`memory_free_check_size`、`memory_strategy`、`shared_memory_segment_size`（从 8192 起） | HRRTRHRTCF10、HRRTRHRTCF0N、HRRTRHRTCF0O、HRRTRHRTCF18 | 内存，以及这里的程序无法破坏的内存检查；`memory_strategy` 只接受其页面允许的组合 |
| `core_filename`、`stackdump_on_error`、`stackdump_filename`、`debug_on_error`、`debugger_command`、`profile_behavior`、`mfpm_logging(option)`、`os_error_log` | HRRTRHRTCF1U、GUID-01F265AD、GUID-416FFB20、HRRTRHRTCF0W、HRRTRHRTCF0X、HRRTRHRTCF16、HRRTRHRTCF1L、HRRTRHRTCF1R | 转储、调试器、性能分析器、跟踪和 Windows 事件日志 |
| `signal_regime(sig)`、`signal_regime=1`、`reduce_java_signals`、`putenv_interface`、`no_mfredir`、`remote_64bit_access` | HRRTRHRTCF0J、GUID-CB638058、GUID-9725BA66、HRRTRHRTCF1Q、GUID-ECF9AC56 | 外部信号、JVM 的选项、设置环境变量所用的函数、对 _MFREDIR 的搜索、远程文件系统 |
| `lock_mode`、`printer_redirection` | HRRTRHRTCF0C、HRRTRHRTCF0E | 为其他进程在文件中加锁的方式，仅在 FILEMAXSIZE=4 时；打印行是否经过 Windows 的打印后台程序 |
| `keisen_white`、`dbcs_text_enable_clip` | GUID-16C13212、GUID-348A29A9 | Windows GUI 窗口中的颜色和像素 |
| `mfpm_access_cancelled_data`、`mfpm_external_data31`、`entry_point_mapper_alias_exists_error`、`entry_point_mapper_search_order` | HRRTRHRTCF1J、HRRTRHRTCF1K、HRRTRHRTCF1P、HRRTRHRTCF1F | 只对 AMODE 程序起作用，而 AMODE 指令在这里被拒绝；或只与入口点映射器一起起作用，而它在下面被拒绝 |

`core_on_error` 接受 0 和 3，在 Windows 上还接受 131：1、2、129 和 130 时，进程在生成核心文件后不关闭文件就结束，页面说"データ ファイルが破損されることがあります"，但没有说怎样损坏；129 到 131 只用于 Windows（HRRTRHRTCF0M）。以下调节项只接受默认值：

| 调节项 | 页面 | 为什么拒绝其他值 |
| --- | --- | --- |
| `acu_library` | GUID-DD639017 | aculibs 此时给 F-ERRNO 等外部数据项的值来自 filesys.def 和文件系统，没有页面列出 |
| `ansi_input_mode` | HRRTRHRTCF03 | ANSI 和 OEM 字符集包含哪些字符取决于 Windows 的代码页，页面没有说明 |
| `arguments_are_initial` | HRRTRHRTCF0P | 它区分由触发程序（`run`、`cobrun`）运行和由可执行文件运行，而这里的运行两者都不是 |
| `command_line_linkage` | HRRTRHRTCF05 | 只在链接后的可执行文件中起作用；COMMAND-LINE-LINKAGE 指令已实现。默认值在 Windows 上为 FALSE，在 UNIX 上为 TRUE，所以平台未知时拒绝 |
| `entry_point_mapper` | HRRTRHRTCF1E | 页面没有说明它映射的名字从哪里来 |
| `error_on_duplicate_entry_point` | HRRTRHRTCF1T | RTS 119 在装入程序时发生，页面没有说明那是什么时候 |
| `intra_process_record_locking` | HRRTRHRTCF0S | FALSE 把进程内两次打开的文件的共享和锁交给操作系统，页面没有说明 |
| `screen_cols`、`screen_lines` | HRRTRHRTCF0F、HRRTRHRTCF0G | 屏幕是终端的屏幕或输入描述中的屏幕；页面没有说明 0 是什么，也没有说明控制台不能是那个大小时会怎样。默认值无法写出，所以任何值都被拒绝 |
| `strict_file_locking` | GUID-0DC41FD2 | FALSE 恢复的旧锁和共享方式没有说明 |

该配置用于原生 COBOL；JVM COBOL 读取 COBCONFIGJVM，这是一个 Java 属性文件，没有页面列出其键（HRRTRHRTCF01），因此设置了 COBCONFIGJVM 时 Java 拒绝运行。`cobaltite-runtime` 的测试 `tuners_of_the_configuration_file`、`where_the_file_is` 和 `date_and_time_of_the_configuration` 、`cobaltite-interp` 的 `run_time_configuration` 以及 `cobaltite-java` 的 `configuration_of_jvm_cobol` 固定了这些行为；原生代码与解释器相同。

### 可以执行的内容

| | 状态 |
| --- | --- |
| `MOVE`、`INITIALIZE`、`SET` | ✔ `BY` 之后为数据项的 `INITIALIZE REPLACING` 不适用于带 `OCCURS DEPENDING ON` 的组项 |
| 带 `ROUNDED`、`ON SIZE ERROR` 的 `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE` | ✔ 对 Micro Focus（以及 RM/COBOL），手册说值未定义的、没有 `ON SIZE ERROR` 的长度错误会结束程序；`HOSTARITHMETIC`、`TRUNC` 和保留其字节的数据项按其页面执行（[semantic-rules.md](semantic-rules.md#micro-focus)） |
| `IF`、`EVALUATE`、`PERFORM`、`GO TO`、`EXIT`、`CONTINUE`、`STOP RUN`、带字面量的 `STOP`、`GOBACK` | ✔ |
| `MOVE`、`ADD` 和 `SUBTRACT` 的 `CORRESPONDING` | ✔ 其中某个数据项的名称出现多次时不行，其中某次移动不被允许时也不行 |
| `ALTER` | ✔ 不能针对带 `DEPENDING ON` 的 `GO TO`，cobc 3.2 允许这样做。对 IBM 和标准，每当控制从编号不同的节进入时，编号 50 及以上的节都恢复初始状态，从其中的 `PERFORM` 返回时除外。对 GnuCOBOL，它们保持原样 |
| `STRING`、`UNSTRING`、`INSPECT` | ✔ |
| `SEARCH`、`SEARCH ALL` | ✔ 不能有不带语句的 `WHEN`，也不能 `VARYING` 存放元素个数的数据项 |
| `DISPLAY` | ✔ 对 Micro Focus，不能是带符号的 `COMP-3`、非分离的 `SIGN LEADING`，也不能是 `COMP-X` |
| `CALL`、`CANCEL`、嵌套程序、`LOCAL-STORAGE` | ✔ 在给定的源程序之间，其他程序按 `--input` 的描述 |
| 第一个程序的参数 | ✔ 按 `--input` 的描述，也可以作为 `PARM` |
| Micro Focus 的 `ENTRY` | ◐ 只有名字，在最外层程序中，并且在程序本身被调用之后；不支持 `USING`，也不支持控制从前一条语句来到它，参见 [mfunit.md](mfunit.md#entry) |
| `CALL` 中和 `PROCEDURE DIVISION` 头部中的 `BY VALUE` 和 `RETURNING`、`OMITTED` | ◐ 参见[下文](#by-value-和-returning) |
| 顺序文件和 `LINE SEQUENTIAL` 文件、长度不同的记录、`FILE STATUS` | ✔ 对 Micro Focus，带其手册所描述的头部，但不含文件的创建时间。短记录连同头部占 8 字节，这是我们对手册的理解 |
| 索引文件，带备用键 | ✔ 以顺序文件形式保存；不读取其他产品的索引文件 |
| 相对文件 | ✔ 按 GnuCOBOL 的方式保存 |
| 用于文件的 `SORT` 和 `MERGE`、`RELEASE`、`RETURN` | ✔ |
| 用于表的 `SORT` | ✔ |
| `SORT-RETURN` | ✔ 对 IBM，在手册未说明会发生什么的情况下不能放入 16 |
| 程序的 `COLLATING SEQUENCE`、`SORT` 和 `MERGE` 的 `COLLATING SEQUENCE` | ✔ 不能是 `EBCDIC`，也不适用于索引文件 |
| `LINAGE`、`LINAGE-COUNTER`、带 `END-OF-PAGE` 的 `WRITE` | ✔ 不适用于 `EXTERNAL` 文件，这类文件也不能被读取，程序也不能修改 `LINAGE-COUNTER` |
| `RECORD CONTAINS`，包括长度与记录不同的情况 | ✔ |
| `RECORD DELIMITER`、`PADDING CHARACTER`、`VALUE OF`、`LABEL RECORDS` | ✔ |
| `CODE-SET` | ✔ 只适用于由 ASCII 字符构成的字母表 |
| `SAME RECORD AREA` | ✔ |
| 带 `LOCK`、`REEL`、`UNIT` 和 `NO REWIND` 的 `CLOSE`，带 `NO REWIND` 的 `OPEN` | ✔ 没有磁带，因此 `REEL` 和 `UNIT` 使文件保持打开，`FILE STATUS` 为 07 |
| `OPTIONAL` 文件 | ✔ |
| 开关：`UPSI-0` 至 `UPSI-7`，对 GnuCOBOL 还有 `SWITCH-0` 至 `SWITCH-36` | ✔ 起初为关，或按 `--switches` 或 `--input` 的指定 |
| `SPECIAL-NAMES` 中用于 `DISPLAY`、`ACCEPT` 和 `ADVANCING` 的设备名 | ✔ 不包括 `SYSPUNCH`。对于 `ADVANCING`，IBM 在这里只有表示下一页的 `C01` 和表示同一行的 `CSP`，因为其他的取决于打印机；对 GnuCOBOL，它们全部转到下一页；对 Micro Focus，`C01` 至 `C12`、`S01` 至 `S05` 和 `CSP` 相当于 `AFTER ADVANCING 1 LINE` |
| 连接表达式（`&`） | ◐ 对 Micro Focus 和 GnuCOBOL，字面量和级别 78 常量的连接表达式：一个字面量，其值是它们依次相连，表意常量是一个字符，类别与其他操作数相同；不能把字母数字和国家字面量放在一起，不能有数字或带 `ALL` 的表意常量，对 Micro Focus 不能超过 160 个字符（HRLHLHCLANU014F006；cobc 3.2 接受更长的，`-std=mf` 下也是如此）。带其他操作数的属于托管 COBOL，会带理由拒绝：它用 `ToString` 或 `toString` 转换不是字符串的操作数（Visual COBOL 8.0 的 GUID-CF8F85BD，只有这一版这样说），这对 `PIC X` 项（保留或去掉尾部空格）或数字会给出什么，Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的语言参考都没有说明；更早的手册只有字面量。它们会被解析，其中的名字会被检查 |
| `SPECIAL-NAMES` 中的 `CLASS` | ✔ 字符为 ASCII 字符，其编号也是 ASCII 编号 |
| `SPECIAL-NAMES` 中的 `NUMERIC SIGN` | ✔ 用于自身及所在组都没有 `SIGN` 子句的项。cobc 3.2 只接受 `TRAILING SEPARATE`；对 GnuCOBOL 不拒绝其他形式 |
| `READ PREVIOUS` | ✔ 只适用于 GnuCOBOL 的索引文件，参见上文 |
| `LOCK MODE`、`SHARING`、`UNLOCK` 以及与锁有关的短语 | ◐ 只适用于 GnuCOBOL，以及 Micro Focus 的 `UNLOCK`（和 `MS` 下的 `LOCKING`）；不排斥其他程序，参见上文 |
| 调试行、`USE FOR DEBUGGING`、`DEBUG-ITEM` | ✔ 对 IBM 只适用于过程，与其手册相同。对 GnuCOBOL 和标准也适用于数据项和文件，但不包括 cobc 略过数据项的地方：`STRING`、`UNSTRING`、`INSPECT`、`ACCEPT`、`CALL`、`INTO` 以及 `ADD` 或 `SUBTRACT CORRESPONDING` 所改变的内容，除非是 `ALL REFERENCES`；以及在后一种情况下 `INTO`、`FROM`、`RELEASE`、`SORT` 的键，以及 `PERFORM` 中 `UNTIL` 以外的短语。也不适用于数据项的一部分，也不适用于其他说明性过程中 |
| 用于文件错误的说明性过程：`USE AFTER ERROR` | ✔ 不适用于 `USING` 和 `GIVING` 的文件 |
| 报表：`REPORT SECTION`、`INITIATE`、`GENERATE`、`TERMINATE`、`SUPPRESS`、`USE BEFORE REPORTING` | ✔ COBOL 85 的报表，不包括 `CODE`、`GLOBAL` 以及后来的标准才有的内容，例如 `PRESENT WHEN`、`OCCURS`、多栏以及 `SOURCE` 的表达式。程序不能修改 `LINE-COUNTER`。对 GnuCOBOL 支持更少，参见上文 |
| 其他说明性过程，从说明性过程中 `GO TO` 出去 | ✘ |
| 从标准输入、日期和时间 `ACCEPT` | ✔ 也可以按 `--input` 的描述。对 IBM 和标准，超过 80 个字符的数据项获得多行，作为 80 个字符的记录，`FROM CONSOLE` 除外 |
| 用于屏幕的 `ACCEPT` 和 `DISPLAY`、`SCREEN SECTION` | ◐ 对 Micro Focus（包括 ACUCOBOL-GT 的窗口语法）和 GnuCOBOL，参见 [Micro Focus](#micro-focus-的屏幕) 和 [GnuCOBOL](#gnucobol-的屏幕) |
| 用于命令行和环境的 `ACCEPT` 和 `DISPLAY` | ✔ 对 GnuCOBOL 和 Micro Focus，参见[上文](#命令行和环境) |
| 通信模块：`CD`、`RECEIVE`、`SEND`、`ENABLE`、`DISABLE`、`PURGE`、`ACCEPT MESSAGE COUNT` | ✔ 对 COBOL 85 标准，对 GnuCOBOL 也同样处理，因为 cobc 3.2 对它们什么都不做；✔ 对 12 级为止的 Micro Focus，1985 年的部分需要 `COMS85`；✘ 对 IBM，IBM 没有它；✘ 对 Hitachi（其 `CD` 是 OpenTP1 的数据通信功能，3021-3-605-60 第 8 章）和 Fujitsu（B1WD-3304-05ENZ0 第 2 章），它们也没有。参见 [communication.md](communication.md) |
| COBOL 85 的所有内部函数 | ✔ |
| `ABS`、`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`COMBINED-DATETIME`、`CONCATENATE`、`DATE-TO-YYYYMMDD`、`DAY-TO-YYYYDDD`、`DISPLAY-OF`、`E`、`EXP`、`EXP10`、`FORMATTED-CURRENT-DATE`、`FORMATTED-DATE`、`FORMATTED-DATETIME`、`FORMATTED-TIME`、`FRACTION-PART`、`HEX-OF`、`HEX-TO-CHAR`、`HIGHEST-ALGEBRAIC`、`INTEGER-OF-FORMATTED-DATE`、`LOWEST-ALGEBRAIC`、`NATIONAL-OF`、`NUMVAL-F`、`PI`、`SECONDS-FROM-FORMATTED-TIME`、`SECONDS-PAST-MIDNIGHT`、`SIGN`、`STORED-CHAR-LENGTH`、`SUBSTITUTE`、`SUBSTITUTE-CASE`、`TEST-DATE-YYYYMMDD`、`TEST-DAY-YYYYDDD`、`TEST-FORMATTED-DATETIME`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F`、`TRIM`、`YEAR-TO-YYYY` | ✔ 对于无效的日期、时间和数字，程序出错终止，而 GnuCOBOL 给出空格或 0 |
| 用于任意个数实参的函数的下标 `ALL`，例如 `SUM(T(ALL))` | ✔ 在 `--dialect GC` 下也可以，尽管 cobc 3.2 没有它 |
| 给出数字的函数的 `DISPLAY` | ✔ 对 GnuCOBOL；IBM 的手册中没有 |
| 其他内部函数 | ✘ |
| `DISPLAY`、`COMP`、`COMP-3`、`COMP-5` 和编辑型数据项 | ✔ |
| Micro Focus 的 `BINARY (n)`、`COMP-5 (n)` 等，占 n 个字节 | ◐ 字节能容纳 PICTURE 的所有值时，与其他二进制数据项相同；字节更少时，没有哪一页说明放不下的数会怎样（HRLHLHPDF40Q） |
| Micro Focus 带表达式的 78 级常量 | ◐ 整数，不带 `OCCURS` 的数据项或字面量的 `LENGTH OF` 和 `SIZE OF`，以及 `LINKAGE SECTION` 中或 `EXTERNAL` 记录中数据项的 `NEXT` 和 `START OF`，此时从其 01 级数据项起算（HRLHLHPDF40R、HRLHLHEXAM0B）。其他情况从 `DATA DIVISION` 的起点起算，而其记录位于何处没有说明，所以只计算同一记录中两个这样的偏移之差，如 `NEXT - START OF R`（记录本身的布局是确定的；Personal COBOL 1.1 的 `widget.cbl`）；带 `OCCURS` 的数据项的 `LENGTH OF` 是否为一次出现的长度也没有说明。这些以及 `DATE-COMPILED` 会被拒绝 |
| `COMP-1`、`COMP-2` | ✔，但不能用于函数需要整数之处，不能与 `REMAINDER` 一起使用，对 GnuCOBOL 也不能与 `ROUNDED` 一起使用 |
| 国家字符数据项、`PIC N` | ◐ 只对 IBM，参见[上文](#执行程序)；对 Micro Focus 拒绝并给出理由，参见[那里](#micro-focus-的国家字符和-dbcs-数据项)；其他方言拒绝并说出所需的选项或说明没有这种数据项，参见[那里](#其他方言的国家字符和-dbcs-数据项) |
| DBCS 数据项、`PIC G` | ◐ 对 IBM 只限不依赖于其代码页的内容；对 Micro Focus 在指令 `DBCS` 下按源程序的代码页（Shift_JIS 或 EUC-JP）执行，拒绝的内容见[那里](#micro-focus-的国家字符和-dbcs-数据项) |
| `PIC U` | ✘ 拒绝并给出其三种形式的页码（IBM：总是 UTF-8，参见[那里](#其他方言的国家字符和-dbcs-数据项)）；Micro Focus 从 6.0（级别 21）起给出其页码拒绝，低于该级别则作为该版本没有的内容拒绝，参见[那里](#utf-8-items-of-micro-focus) |
| `PIC X` 和 `PIC U` 的 `DYNAMIC LENGTH` | ✘ 在所有方言中拒绝，并给出页码：这种数据项的长度在运行时变化，从零到它的 `LIMIT`，包含它的组项也是如此（IBM：Enterprise COBOL 6.4 Language Reference，pp. 177、195–196；Micro Focus：Visual COBOL 7.0 到 12.0 的 GUID-281996F7；Hitachi：COBOL2002 言語 拡張仕様編 3021-3-605-60，22.5.1，p. 435；其他：ISO/IEC 1989:2014，13.18.19）。它们没有布局，`check` 报告 `check.layout.length`。在 T0347 之前，它们按 PICTURE 当作定长数据项布局并执行。cobc 3.2 没有这个子句（任何 `-std` 都是语法错误）。测试：`crates/cobaltite-interp/tests/dynamic_length.rs` |
| 指针、`ADDRESS OF`、`ALLOCATE`、`FREE`、`BASED` | ◐ 参见[上文](#指针) |
| 位于组项末尾的 `OCCURS DEPENDING ON` | ✔ |
| 其后还有内容或位于表内的 `OCCURS DEPENDING ON` | ✔ 对 IBM：其后的内容随元素个数移动，元素的长度与其中的内容一致。对 GnuCOBOL 的 `-std=ibm`，只适用于其后还有内容的情况，且记录中不能有 `REDEFINES`，因为此时 cobc 3.2 找不到这些数据项。不适用于其他方言：cobc 在 `-std=default` 下拒绝它，在 `-std=mf` 下行为不一致。记录中还有 `SYNCHRONIZED` 二进制数据项时不行，在 `RENAMES` 中、作为文件的键、在报表中或与下标 `ALL` 一起使用时也不行。对 IBM，对这类数据项 `INITIALIZE` 是错误 |
| `GLOBAL` 数据、文件和说明性过程 | ✔ |
| `EXTERNAL` 数据 | ✔ 对 IBM 不能带 `VALUE` |
| `EXTERNAL` 文件 | ✔ 前提是所有程序以同样方式描述它们，且含有其名称、键和长度的数据项也是 `EXTERNAL` |
| `EXEC SQL`，包括 `PREPARE`、`EXECUTE` 和游标 | ◐ 只在使用 `--input` 时，其中写明了[它给出的结果](input.md#sql) |
| 多行的或非下一行的 `FETCH`，多行的 `INSERT`、`UPDATE`、`DELETE`，作为宿主变量的表 | ◐ [使用 `--input` 时](input.md#多行以及非下一行) |
| `DESCRIBE`、`PREPARE ... INTO` | ◐ 用于 Db2 的 `SQLDA`，不含 `INPUT` 和标签 |
| 带描述符的 `OPEN`、`FETCH`、`EXECUTE` | ◐ 用于带指针的 Db2 `SQLDA`，`SQLTYPE` 为 448、452、456、480、484、492、496、500 和 504；`FETCH` 的行集和带 `FOR n ROWS` 的 `EXECUTE` 可用宿主变量数组。编译后的程序拒绝 IBM 的 480（十六进制） |
| 存储过程的结果集 | ✘ |
| `EXEC CICS` | ◐ 只在使用 `--input` 时；[常用命令](cics.md#命令)。`START` 启动的任务一个接一个地执行；API 参考把顺序留给了 CICS，因此该顺序是 Cobaltite 自己的选择。带描述中远程系统 `SYSID` 的文件和队列命令被传送到该系统的文件和队列；到那里的 `START` 只写出；到那里的 `LINK` 和 `CANCEL` 被拒绝（[功能传送](cics.md#function-shipping)）。容器接受 IANA 名字或 CCSID 的代码页以及 `CONVERTST(NOCONVERT)`；CCSID 会改变的数据被拒绝，UTF-16 的 CCSID 1200、1201 和 1202 之间除外（[容器的转换](cics.md#conversion-of-containers)）。在 `CHARSET"EBCDIC"` 下只运行字符仅为名字和 CICS 设定的文本的命令，EIB 为 EBCDIC，以及到只有描述说明的程序的 `LINK` 和 `XCTL`，其值转换为 EBCDIC 后放入；其余拒绝（[CHARSET"EBCDIC"](cics.md#charsetebcdic)） |
| `EXEC DLI`、`CALL 'CBLTDLI'`、`CALL 'AIBTDLI'` | ◐ 只在使用 `--input` 时，其中有 PCB、数据库和消息；[常用调用和命令](dli.md#调用和命令) |
| `JSON GENERATE`、`XML GENERATE` | ◐ 对 IBM、Micro Focus 和 GnuCOBOL，参见 [XML 和 JSON](#xml-和-json) |
| `JSON PARSE`、`XML PARSE` | ◐ 对 IBM 和 Micro Focus；cobc 3.2 没有它们 |
| 面向对象 COBOL：类、方法、`INVOKE`、对象引用 | ◐ 对 IBM，限于用 COBOL 编写的类，参见[上文](#ibm-的面向对象-cobol)；对 Micro Focus，限于用 COBOL 编写的类（包括类扩展）以及类库的 Base、Behavior 和 CharacterArray、ByteArray、Dictionary、IdentityDictionary、SystemDictionary、SymbolTable、CobolComp5Association、Bag、Array、OrderedCollection、SortedCollection、ValueSet、IdentitySet、COBOLComp5、SignedCobolComp5、cobolcompx、cobolpicx、CobolPicX32、PicXToObject、Callback、entryCallback、ExceptionManager、Filename 和 event 的一部分，依据 Server Express 2.0，参见[上文](#micro-focus-的面向对象-cobol) |
| `RECURSIVE` | ✔ 对 IBM，但不能带指针。对 Micro Focus，有 `LOCAL-STORAGE SECTION` 的程序是递归的，其中的程序也是；带 `RECURSIVE` 而没有该节的程序会被拒绝，因为手册既说它是递归的，又说只有带 `LOCAL-STORAGE SECTION` 的程序才能再次被调用（HRLHLHPDFX02、HRLHLHPDF306） |

## 翻译为 Java

`cobaltite java` 为每个程序生成一个类，适用于 Java 17 或更高版本，并拒绝含有任何不支持内容的程序。它遵循 `--dialect IBM` 的规则，以及 `--dialect GC`、`--dialect ISO:1985` 和 `--dialect MF` 的几乎全部规则。对 Micro Focus 来说，这些规则还包括：没有 `VALUE` 的数据为空格、40 位的算术、它对数字的 `DISPLAY`，以及保留数字最后几个字节（连同符号）的 `COMP-5` 和 `COMP-X`（也包括 `BINARY(n)` 和 `COMP-5(n)`），还有它的文件：带头部的长度不同的记录，以及 `LINE SEQUENTIAL`。层级 78 的常量、`TYPEDEF`、`FDCLEAR`、`DECLARE`、带参数的节和指针也会被翻译；节的 `BY REFERENCE` 参数就是实参的存储，节按名称使用该实参或两次得到同一个记录时也是如此。递归程序也会被翻译。Micro Focus 的 `COMP-1` 和 `COMP-2` 在 `cobaltite run` 执行它们的范围内被翻译：传送、带指数显示以及在组项中使用；用它们计算和比较则两者都拒绝。有指令 `NCHAR` 时，NCHAR 类数据项（`PIC N`、`USAGE NCHAR` 或 `JAPANESE`）被拒绝，因为 Java 运行时没有 DBCS 数据项；`cobaltite run` 执行它们（HRLHLHEDBC0O、HRLHLHEDBC0Y）。没有该指令时，作为整体使用的组项中 `USAGE NCHAR` 或 `JAPANESE` 的数据项就是该组项的字节，因为 `cobaltite run` 拒绝对它们的其他一切使用。需要其他规则的程序会被拒绝，并给出规则名称，例如 `run.arithmetic = "limited-31"`：参见 [todo.md](../todo.md#translating-to-java)。

| | 状态 |
| --- | --- |
| `MOVE`、`INITIALIZE`、`SET`，带 `ROUNDED` 和 `ON SIZE ERROR` 的算术运算 | ◐ 指数只能是 1 至 100 的整数字面量，对 IBM 还可以是 -100 至 -1，浮点下可以是任意指数。对 GnuCOBOL 可以是任意指数，对 Micro Focus 可以是任意整数。对 Micro Focus，没有 `ON SIZE ERROR` 且值未定义的长度错误会结束程序，与 `run` 相同（[semantic-rules.md](semantic-rules.md#micro-focus)） |
| `IF`、`EVALUATE`、`PERFORM`、`GO TO`、`EXIT`、`STOP RUN`、带字面量的 `STOP`、`DISPLAY`、`SEARCH` | ✔ 带字面量的 `STOP` 按 SC27-8713-03 第 457 页；在使用屏幕的运行中被拒绝 |
| `PROGRAM COLLATING SEQUENCE`、`SORT` 和 `MERGE` 的 `COLLATING SEQUENCE` | ✔ 用于字符的比较、键、`MAX`、`MIN`、`ORD-MAX`、`ORD-MIN`，方言的规则要求时也用于 `ORD` 和 `CHAR` |
| `DISPLAY`、`COMP`、`COMP-3`、`COMP-5` 和编辑型数据项、表、带 `P` 的 PICTURE；`COMP-6`（每字节两位数字，不带符号）和每字节一位数字的数据项（带 `COMP2"DECIMAL"` 的 `COMP-2`） | ✔ 不支持向带 `P` 的编辑型数据项 `ROUNDED` |
| `COMP-1`、`COMP-2` | ◐ 对 IBM，也包括浮点字面量；不能在同时有浮点函数和 `ON SIZE ERROR` 时进行定点除法；`ARITH(EXTEND)` 下仅限按 `ARITH(COMPAT)` 方式计算之处（SC27-8714-03，第 800 页） |
| `REDEFINES`、`RENAMES`、`IS NUMERIC` | ✔ |
| 没有 `VALUE` 的数据 | ✔ 初值与 `cobaltite run` 的字节相同，例如 IBM 的 `LOW-VALUES`。字节不是数字的 `DISPLAY` 或 `COMP-3` 数字项，只在可能先读后写时才是 `Cobol.Area` |
| 作为整体使用的组项 | ✔ 数字保留放入其组项的字符，与 `cobaltite run` 相同。嵌套程序读取的记录以及 `CALL` 设置的组项尚不支持：在那里数字中的空格变为零，其他任何不是数字的内容使程序终止 |
| `CALL`、`CANCEL`、`LINKAGE SECTION`、`LOCAL-STORAGE SECTION` | ◐ 适用于一起给出的程序。递归的程序（`RECURSIVE`，Micro Focus 下也包括有 `LOCAL-STORAGE SECTION` 的程序）可以在返回之前再次被调用（也可以经过其他程序），其中也可以含有其他程序、带参数的节和 `DECLARE`，但使用指针或带有节的 `BY REFERENCE` 参数的程序除外，因为解释器拒绝这种情况；其他程序如果可能这样被调用则会被拒绝 |
| 指针、`ADDRESS OF`、`SET ADDRESS OF` | ◐ 指针是一个数，即 `cobaltite run` 给出的地址，所以显示的地址相同：`SET`、`SET UP BY` 和 `DOWN BY`（Micro Focus 在记录之内）、所有比较、`DISPLAY`、指针的 `MOVE`、含指针的组项整体使用、`INITIALIZE`（也包括 `REPLACING DATA-POINTER`）、带指针的 `CALL`、`LINKAGE SECTION` 和文件的记录、程序使用其地址的参数（这时参数就在实参所在之处，调用者只是继续传递自己的参数时也是如此），给这样的参数的 `BY CONTENT` 和 `BY VALUE` 副本（在调用结束前有自己的存储），参数化节的参数（`BY REFERENCE` 在实参所在之处，`BY CONTENT` 是每个实参各有自己存储的副本），Micro Focus 的 `GIVING ADDRESS OF`、`ALLOCATE` 和 `FREE`，以及 `SET ... TO ENTRY` 和通过指针的 `CALL`。`CANCEL` 之后、以及调用结束后的 `LOCAL-STORAGE` 中已不存在的存储，在使用其地址处结束程序，与解释器相同。被拒绝的有：把指针所指的记录继续传给其地址被使用的参数，因为 Java 不知道它在哪块存储中，以及嵌套在其他程序中的程序的地址 |
| `BY VALUE`、`RETURNING` | ◐ 数据项需要与形参有相同的描述。对 GnuCOBOL 不能是带数据项的 `RETURNING`。`OMITTED` ✘ |
| Micro Focus 的 `ENTRY` | ◐ 与 `cobaltite run` 相同（[mfunit.md](mfunit.md#entry)），也可以对数据项中的名字 `CALL`；`CANCEL` 生成新的对象，其入口点要等程序下一次被 `CALL`。另外拒绝：在另一条语句的语句块中的 `ENTRY`（如没有结束符的 `IF` 中），HRLHLHPDF902 规定翻译为 JVM COBOL 时不允许；同一句子中 `ENTRY` 之前的 `NEXT SENTENCE`；对这时可能正在运行的程序、或程序头的 `USING` 之后有数据项的程序的入口点的 `CALL` |
| 源代码编码（Shift_JIS、EUC-JP）中的程序名、入口点名、方法名和文件名 | ◐ 与 `cobaltite run` 读取的相同（HRLHLHPDF902、HRLHLHOOXT07、BKFHFHNAMEU002）：字面量在翻译时读取，字节不是字符时拒绝；数据项在运行时由运行时库中按 WHATWG 编码标准实现的解码器（`Cobol.nameOf`）读取，对所有一字节和两字节序列都与 `cobaltite run` 的相同（`names_in_source_encoding`）。只支持 UTF-8、Shift_JIS、EUC-JP、ISO-8859-1 和 US-ASCII；其他编码在运行时读取名字的地方拒绝。在 UNIX 上，超出 ASCII 的文件名以程序的字节交给文件系统；Java 只能给出字符，由 JVM 按其文件名编码（`sun.jnu.encoding`）变成字节，所以这些字节不同时拒绝，例如在 UTF-8 的 JVM 上运行的 Shift_JIS 程序；它检查文件名映射之后交给文件系统的部分，所以 `dd_` 映射为 ASCII 路径的日文元素可以打开。在解释器使用字节的地方（程序设置的变量、文件名的部分、在 UNIX 上查找的系统变量），含有多个编码的字符（Shift_JIS 的 X'ED40' 和 X'FA5C' 都是 U+7E8A）的名字被拒绝。类库从数据中取得的名字（"respondsTo" clbeha0m、"implements" clbeha0b、Callback clcalb06、entryCallback clentr09、SortedCollection）以及程序设置的环境变量的名字和值（`DISPLAY UPON ENVIRONMENT-NAME` 和 `ENVIRONMENT-VALUE`，HRLHLHPDF80D；GnuCOBOL 的 `SET ENVIRONMENT`）也这样读取，文件名映射先读这些变量，再读系统的（BKFHFHNAMEU002）；组件框架的信号、套接字和方法名（clbase0a）也一样；Callback 的 `getMessage` 返回程序的字节（clentr06）。解释器 `run_time_names_*` 的程序在两边运行并比较（`check_groups`）。尚不支持：从参数、命令行和环境变量 `ACCEPT`，以及 `DISPLAY UPON ARGUMENT-NUMBER` 和 `COMMAND-LINE` |
| 嵌套程序，带 `COMMON` 和 `GLOBAL` | ✔ |
| 类、方法、`INVOKE`、对象引用 | ◐ Micro Focus 的用 COBOL 写的类，以及类库的 Base、Behavior、NilObject、CharacterArray、ByteArray、Dictionary、IdentityDictionary、SystemDictionary、SymbolTable、Association、CobolComp5Association、Bag、Array、OrderedCollection、SortedCollection、ValueSet、IdentitySet、COBOLComp5、SignedCobolComp5、cobolcompx、cobolpicx、CobolPicX32 和 PicXToObject，以及 Callback、entryCallback、Filename 和带 Base 的 "raiseException" 的 ExceptionManager（运行时让代码调用它们的排序方法、方法、程序和异常处理程序），与 `run` 相同；方法可以调用自身；方法的 WORKING-STORAGE（它的所有调用共享它）；类的 `PROCEDURE DIVISION`；`WITH DATA`；由 `CALL` 注册的类扩展。拒绝：方法的 WORKING-STORAGE 中的组项或区域、以 `WITH DATA` 继承的组项、表或重定义、类扩展的类 WORKING-STORAGE 或 `PROCEDURE DIVISION`、数据中有组项或表的对象的 "copy"，以及同一段落中名字只有大小写不同的两个方法。`INVOKE` 的 `ON EXCEPTION` 不在 Micro Focus 的格式中，IR 拒绝它。IBM 的 ✘：在 z/OS 上它的类是 Java 类，为它们写的 Java 代码必须适合那些类，见[翻译为 Java](java.md) |
| `SEQUENTIAL` 和 `LINE SEQUENTIAL` 文件，包括有多种记录布局的 | ✔ |
| `OPTIONAL` 文件 | ✔ 采用解释器的状态，目录缺失时也是如此 |
| `WITH DEBUGGING MODE` 程序的调试行 | ✔ |
| `USE FOR DEBUGGING` | ◐ 略去，与 `cobaltite run` 不带 `--debugging` 时相同：Java 中没有调试开关 |
| `INDEXED` 和 `RELATIVE` 文件 | ✔ 与 `cobaltite run` 使用相同的文件；对 GnuCOBOL 有 `READ PREVIOUS` 和 `UNLOCK` |
| 用于文件的 `SORT` 和 `MERGE`、`RELEASE`、`RETURN` | ✔ |
| `RECORD VARYING ... DEPENDING ON` | ✔ |
| 长度与记录不同的 `RECORD CONTAINS` | ✔ 与 `cobaltite run` 相同：记录区与该子句一样长；所有记录都是该长度时，`WRITE` 较短的记录会把记录区的其余部分也交给文件。`SORT` 文件除外，带它时会被拒绝（IBM：SC27-8713-03，第 186-187 页；Micro Focus：HRLHLHPDF40J、HRCDRHCDIR5H） |
| 用于文件错误的说明性过程：`USE AFTER ERROR` | ◐ 与 `cobaltite run` 相同，也包括文件所在程序的外层程序中的 `USE GLOBAL` 说明性过程。说明性过程在执行到结束之前再次被需要，只在它因错误而被执行时才能发现，`PERFORM` 执行它时发现不了 |
| `ALTER` | ✔ 与 `cobaltite run` 相同，也包括独立段，在规则要求的地方更新它们 |
| 报表：`INITIATE`、`GENERATE`、`TERMINATE`、`SUPPRESS`、`USE BEFORE REPORTING` | ✔ 与 `cobaltite run` 相同，适用于 GnuCOBOL、按 COBOL 85 的 IBM 和 Micro Focus |
| `CLASS`、用于表的 `SORT`、`SORT-RETURN`、`SORT` 文件中长度与记录不同的 `RECORD CONTAINS`、通信模块、Micro Focus 的 `SIGN"EBCDIC"` 和 `CHARSET"EBCDIC"` | ✘ |
| 开关 | ✔ 初值由 `cobaltite java --switches` 给出，所有程序共用类 `CobolSwitches` 中的开关 |
| `LINAGE`、`LINAGE-COUNTER`、带 `END-OF-PAGE` 的 `WRITE` | ✔ 页面与 `cobaltite run` 相同，但不能用外层程序的文件的 `LINAGE-COUNTER` |
| `EXTERNAL` 数据和文件 | ✔ 与 `cobaltite run` 相同，由所有程序共用。把 `EXTERNAL` 记录描述得比之前的程序更长的程序在第一次被调用时失败，即使它不使用该记录（T0317）。一起翻译的所有程序中，`EXTERNAL` 文件的描述必须相同，是否有 `FILE STATUS`、是否用 `ADVANCING` 也必须一致 |
| `JSON` 和 `XML` 语句 | ✘ |
| `STRING`、`UNSTRING`、`INSPECT`、`ACCEPT` | ✔ 对 IBM，`ACCEPT` 不能超过 80 个字符，`FROM CONSOLE` 除外 |
| `ABS`、`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`CHAR`、`CONCATENATE`、`CURRENT-DATE`、`DATE-OF-INTEGER`、`DATE-TO-YYYYMMDD`、`DAY-OF-INTEGER`、`DAY-TO-YYYYDDD`、`FACTORIAL`、`FRACTION-PART`、`HEX-OF`、`HEX-TO-CHAR`、`INTEGER`、`INTEGER-OF-DATE`、`INTEGER-OF-DAY`、`INTEGER-PART`、`LENGTH`、`LOWER-CASE`、`MAX`、`MIN`、`MOD`、`NUMVAL`、`NUMVAL-C`、`ORD`、`ORD-MAX`、`ORD-MIN`、`RANGE`、`REM`、`REVERSE`、`SECONDS-PAST-MIDNIGHT`、`SIGN`、`SUBSTITUTE`、`SUBSTITUTE-CASE`、`SUM`、`TEST-DATE-YYYYMMDD`、`TEST-DAY-YYYYDDD`、`TRIM`、`UPPER-CASE`、`YEAR-TO-YYYY` | ◐ `ORD` 只能用于单个字符，不能对 `TRIM` 和 `SUBSTITUTE` 的结果做引用修饰，且不能用于国家字符；字符函数不能使用下标 `ALL` |
| `ACOS`、`ANNUITY`、`ASIN`、`ATAN`、`COS`、`EXP`、`EXP10`、`LOG`、`LOG10`、`MEAN`、`MEDIAN`、`MIDRANGE`、`PI`、`PRESENT-VALUE`、`SIN`、`SQRT`、`STANDARD-DEVIATION`、`TAN`、`VARIANCE`、`RANDOM`、`NUMVAL-F` | ◐ 只对 IBM 和 GnuCOBOL |
| 下标 `ALL` | ✔ 在 `SUM`、`MAX`、`MIN`、`RANGE`、`ORD-MAX`、`ORD-MIN`、`MEAN`、`MEDIAN`、`MIDRANGE`、`VARIANCE` 和 `STANDARD-DEVIATION` 中，对 GnuCOBOL 还可以在 `PRESENT-VALUE` 中，对 IBM 还可以用于浮点以及有计算得出的实参的情况 |
| 给出数字的函数的 `DISPLAY` | ◐ 对 GnuCOBOL，也可以带下标 `ALL`；不包括 `RANDOM` 的 `MEDIAN` |
| 其他内部函数 | ✘ |
| 作为整体使用的组项的 `OCCURS DEPENDING ON` | ◐ 只在数据项不带符号时 |
| 带 `OCCURS DEPENDING ON` 的表之后的数据项，以及内含这种表的表 | ✘ |
| `EXEC SQL` | ◐ 使用输入描述，与 `run --input` 相同，不使用数据库：宿主变量和指示符（也包括 `COMP-1` 和 `COMP-2`：IBM 规则下为十六进制浮点，Micro Focus 规则下为二进制浮点）、SQLCA 和 SQLSTATE、`WHENEVER`、单行语句、游标、动态 SQL、Db2 和 Oracle 方式 4 的 SQLDA、ANSI 动态 SQL 的描述符、LOB 和 BFILE 语句、SQLLIB 的例程，以及大多数 Pro*COBOL 和 OpenESQL 的回答；通过 Oracle JDBC 驱动的 Pro*COBOL `[database]`（ojdbc11，用 23.26.4.0.0 和 Oracle Database Free 23.26.4 测试），驱动与 OCI 做法不同之处被拒绝（[java.md](java.md#通过-jdbc-的数据库)）；DATE、RAW、BINARY_FLOAT 和 BINARY_DOUBLE（游标变量的也一样）取得数据库生成的文本，与 `run` 相同（T0344）；在字符集与 NLS_LANG 相同的数据库上，宿主变量的字节按原样发送（作为 oracle.sql.CHAR，T0292），CHAR 数据的文本也按原样取回（用 `getBytes`，T0314，见[证据](evidence.md#jdbc-bytes)），这在 AL32UTF8 数据库上成立，在驱动会转换字节的 JA16SJIS 数据库上（T0293），文本按字符发送，但字符保不住字节的宿主变量文本在 SQL 语句中作为 RAW 放进 UTL_RAW.CAST_TO_VARCHAR2 发送（T0350；在块中（其宿主表除外）、CALL 中以及超过 2000 字节时拒绝，没有 orai18n.jar 时第二个连接也拒绝，ORA-17056），查询的 CHAR 和 VARCHAR2 列由服务器按存储的字节给出（UTL_RAW.CAST_TO_RAW，T0337；在那里拒绝连接的 FOR UPDATE 和 WITH 中的函数），RETURNING 的文本和块在宿主变量或宿主表中返回的值也按其字节取得（DUMP、UTL_RAW.CAST_TO_RAW，T0353，T0358），LONG 列和游标变量通过 DBMS_SQL 取得（T0357），会与 `run` 不同的情况被拒绝（T0323）：超过 32767 字节的 LONG、可滚动游标的 LONG 或与 CHAR、VARCHAR2、LONG、NUMBER 以外类型的列并列的 LONG、与这种列并列的游标变量的 CHAR 数据、块整体使用的宿主表和带文本的 CALL，驱动只按字符给出它们，服务器会丢掉末尾的 JA16SJIS 首字节（GUID-B53EF51C，T0353，T0357），以及字节会改变时的 CLOB 和语句文本中的码位。尚未支持：`crates/cobaltite-java/tests/sql.rs` 的 `NOT_YET` 中列出的内容（经 MOVE 传递的描述中没有的参数所占的字节，PL/SQL 解释器的块，以及 OpenESQL 的 GEN-SQLCA 生成的 SQLCA，它不是程序的数据项）。规则是第二套实现，纯 Java（`CobolSql.java`）；与解释器共享的测试使两者保持一致（[java.md](java.md#exec-sql)） |

有两件事在 COBOL 中未作定义，可能与 `cobaltite run` 不同：没有 `VALUE` 的数据项中有什么，以及在返回之前再次被执行的 `PERFORM`。对于后者会有一条注释说明。

## 编译程序

`cobaltite compile` 用 LLVM 生成本机程序（[native.md](native.md)），其行为与 `cobaltite run` 相同。含有任何尚不支持内容的程序会被拒绝，并给出其位置。

| | 状态 |
| --- | --- |
| `MOVE`、`INITIALIZE`、算术运算和 `COMPUTE`，带 `ROUNDED` 和 `ON SIZE ERROR` | ✔ 按 `run` 支持的每种方言的规则 |
| `IF`、`EVALUATE`、各种形式的 `PERFORM`、`GO TO`、`GO TO … DEPENDING ON`、`ALTER`、`EXIT`、`STOP RUN`、`GOBACK` | ✔ |
| 表、`OCCURS DEPENDING ON`、引用修饰、编辑型数据项、`COMP`、`COMP-3`、`COMP-5`、`COMP-1`、`COMP-2` | ✔ |
| `DISPLAY`，从标准输入 `ACCEPT`，以及日期、日和时间的 `ACCEPT` | ✔ |
| 屏幕上的 `ACCEPT` 和 `DISPLAY`、`SCREEN SECTION`、`CALL X"AF"` | ✔ 在终端上，或使用输入描述中的 `keys` |
| `INSPECT`、`STRING`、`UNSTRING`、`CLASS`、`PROGRAM COLLATING SEQUENCE` | ✔ |
| 内部函数 | ✔ 不包括 `EXCEPTION-STATUS` 和 `EXCEPTION-FILE` |
| 开关 | ✔ 使用 `compile --switches` |
| 对字面量或对字母数字数据项中的名称 `CALL`、`CANCEL`、`LINKAGE SECTION`、嵌套程序、`GLOBAL`、`COMMON`、`INITIAL` | ✔ 适用于一起编译的程序，以及输入描述中说明的程序，`BY REFERENCE`、`BY CONTENT`、`BY VALUE`、`OMITTED` 和 `RETURNING`、`RECURSIVE` 和 `LOCAL-STORAGE`，也可以通过指向程序的指针 |
| Micro Focus 的 `ENTRY` | ◐ 与 `run` 相同，拒绝的也相同（[mfunit.md](mfunit.md#entry)） |
| 顺序文件、行顺序文件、相对文件和索引文件：`OPEN`、`CLOSE`、`READ`（下一条、上一条、按键）、带 `ADVANCING` 的 `WRITE`、`REWRITE`、`DELETE`、`START`、`UNLOCK` | ✔ 也包括 `LINAGE`、长度存放在数据项中的记录、说明性过程（包括文件所在程序的外层程序中的 `USE GLOBAL` 说明性过程）、`EXTERNAL` 文件、`INITIAL` 程序中的文件，以及位于 `LINKAGE SECTION` 中、位于 `LOCAL-STORAGE SECTION` 中、被 `OCCURS DEPENDING ON` 移位或位于指针所指记录中的名称、FILE STATUS、RELATIVE KEY 或记录长度，它们在使用时才被找到，与解释器的做法相同 |
| `EXTERNAL` 数据 | ✔ |
| 独立段，由 `ALTER` 在方言规定之处使其恢复初始状态 | ✔ |
| 实参、命令行和环境（`ACCEPT … FROM ARGUMENT-VALUE`、`ENVIRONMENT` 等，`SET ENVIRONMENT`） | ✔ 程序在执行时获得其实参 |
| `USE FOR DEBUGGING` | ✔ 程序执行时由 `COBALTITE_DEBUGGING=1` 打开，与 `run --debugging` 相同 |
| 带字面量的 `STOP` | ✔ |
| `--input`（输入描述）、`--mcs` | ✔ 程序执行时作为 `COBALTITE_INPUT` 和 `COBALTITE_MCS` |
| 带 `USING`、`GIVING`、`INPUT PROCEDURE`、`OUTPUT PROCEDURE` 的 `SORT` 和 `MERGE`、`RELEASE`、`RETURN`、`SORT-RETURN`；表的 `SORT` | ✔ |
| 报表编写器 | ✔ |
| 通信模块 | ✔ 使用输入描述中的消息，或 `COBALTITE_MCS` 的系统 |
| 指针、`ADDRESS OF`、`ALLOCATE`、`FREE`、`BASED`、`PROCEDURE-POINTER`、`FUNCTION-POINTER`、`PROGRAM-POINTER`、`SET … TO ENTRY` | ✔ 与解释器中相同，使用其地址 |
| `EXEC SQL`，包括 `PREPARE`、`EXECUTE`、游标、`DESCRIBE`、`SQLDA` 和 `WHENEVER` | ✔ 使用输入描述，其中写明了[它给出的结果](input.md#sql)，与 `run --input` 相同 |
| `EXEC CICS` | ◐ 使用输入描述，与 `run --input` 相同；如果新链接级别上的某个程序的存储仍带有 `COMMAREA`，或其地址已被给出，`LINK` 会以不支持为由结束运行（参见 [native.md](native.md)）；`START` 启动的任务在第一个任务之后执行，与 `run` 相同；功能传送和容器的代码页与 `run` 相同。在 `CHARSET"EBCDIC"` 下只运行字符仅为名字和 CICS 设定的文本的命令，EIB 为 EBCDIC，以及到只有描述说明的程序的 `LINK` 和 `XCTL`，其值转换为 EBCDIC 后放入；其余拒绝（[CHARSET"EBCDIC"](cics.md#charsetebcdic)） |
| DL/I | ◐ `EXEC DLI` 使用输入描述，与 `run --input` 相同，PCB 作为第一个程序的参数，以及 `CALL 'CBLTDLI'` 和 `CALL 'AIBTDLI'` |
| `JSON GENERATE`、`JSON PARSE`、`XML GENERATE`、`XML PARSE` | ✔ 与 `run` 中相同 |
| 面向对象 COBOL | ◐ Micro Focus 的用 COBOL 编写的类，带类库的 Base 和 Behavior，以及 `NIL` 和空对象引用所指的 NilObject，CharacterArray、ByteArray、各集合类和内在数据的类，还有类扩展、类的 `PROCEDURE DIVISION` 和 `WITH DATA`，以及 SortedCollection、Callback、entryCallback、Filename 和带 Base 的 "raiseException" 的 ExceptionManager（运行库调用它们的排序方法、方法、程序和异常处理程序），与 `run` 相同；执行时拒绝：Callback 或 entryCallback 的 "invoke" 的 `RETURNING` 后不是对象引用的数据项。IBM ✘ |

在 Linux 和 Windows 上测试过，参见 [native.md](native.md#windows)。在 Linux 上，COBOL 85 测试套件中，按 `IBM` 的规则，全部 392 个程序都能编译；按 `GC` 和 `ISO:1985` 的规则，403 个中有 395 个能编译，只有通信模块的 8 个除外，它们需要输入描述；每个程序给出的报告都与 `cobaltite run` 给出的相同。

## 与什么做了比较

| 内容 | 比较对象 | 结果 |
| --- | --- | --- |
| 语法树 | Java 版 Koopa，在 COBOL 85 测试套件上 | 相同，已记录的更正除外 |
| `GC` 的严格模式 | GnuCOBOL 3.2，在其自身的测试套件上 | 对它能编译的程序中的 7 个提出异议 |
| `GC` 的记录布局 | GnuCOBOL 3.2，随机记录中的 12,266 个数据项 | 无差异 |
| 数据项在哪里被使用 | `cobc -Xref`，NIST 套件的 423 个程序 | 129,223 个引用中约 97 % 相同；其余做了抽样检查 |
| 按 `GC` 执行程序 | GnuCOBOL 3.2，179 个含算术运算、字符串和 `SEARCH` 的随机程序 | 39,402 行输出，无差异；不包括 GnuCOBOL 的错误，参见 [fuzz_cobc.rs](../../crates/cobaltite-interp/examples/fuzz_cobc.rs) |
| `GC` 的索引文件和相对文件、`SORT` 和 `MERGE` | GnuCOBOL 3.2，为其编写的 8 个程序 | 相同，上文提到的错误以及未定义的内容除外 |
| 按 `IBM` 执行程序 | 带 `-std=ibm` 的 GnuCOBOL 3.2，同类程序 | 在两者规则相同之处相同；未与 IBM 的编译器做过比较 |
| 按 `ISO:1985`、`IBM` 和 `GC` 执行程序 | COBOL 85 测试套件（NIST），403、392 和 403 个自检程序 | 全部执行到底：`ISO:1985` 通过 9,582 项测试，无失败；`IBM` 通过 9,435 项，无失败；`GC` 通过 9,546 项，失败 35 项，失败之处是 GnuCOBOL 的做法与标准不同。对 `IBM` 另有 11 个程序被略过，因为它们属于 IBM 没有的模块；[详情](../todo.md#the-cobol-85-test-suite) |
| 翻译为 Java | `cobaltite run`，1,300 个含算术运算和 `MOVE` 的随机程序，1,900 个含 `PERFORM` 和 `GO TO` 的，200 个含记录、`CALL` 和文件的，300 个含嵌套程序和共享参数的，300 个含 `OCCURS DEPENDING ON` 的，300 个含长度不同记录的；按 `GC` 的规则，250 个含商的，150 个含长度不同记录的，100 个含带键文件的，8,900 条含没有精确结果的函数的语句（对 `IBM` 也有 8,900 条），500 个对这些函数使用极端值的，以及含算术运算、文本、控制流、记录和嵌套程序的各约 100 个 | 相同；对于在返回之前再次被执行的 `PERFORM`，结果与 GnuCOBOL 3.2 相同 |

语法的消息也做了比较。“Incomplete parse” 和 Koopa 一样报在最后一个匹配成功的记号之后，这可能比无法解析的文本早几行，例如段落名后的句点。所以命令行还会给出那段文本的开头（“The text which could not be parsed starts at 9:5.”），编辑器和语言服务器则把错误标在那里。

## 平台

| | 命令行 | 桌面应用程序 |
| --- | --- | --- |
| Windows 11，x64 | ✔ | ✔ |
| Linux | 未试过 | 未试过 |
| macOS | 未试过 | 未试过 |
