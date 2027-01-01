# 版本与支持情况

[English](../../../dialects/compatibility/README.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility/README.md)

本文是英文版 [`docs/dialects/compatibility/README.md`](../../../dialects/compatibility/README.md) 的翻译，以英文版为准；译自提交 `ba59da53`。

支持哪些方言、版本和功能，每个单元格都注明来源。

相关：[compatibility-notes](../compatibility-notes/README.md) · [dialect-versions](../dialect-versions.md) · [dialect-history](../dialect-history.md) · [evidence](../../evidence/README.md) · [文档目录](../../README.md#文档目录)

截至 2026 年 12 月 13 日的状态。[README](../../../../README.zh.md) 中有概要。

| 符号 | 含义 |
| --- | --- |
| ✔ | 支持 |
| ◐ | 部分支持；对于版本：支持，但依据的是另一版本的规则或不完整的列表，因此可能有偏差 |
| ✘ | 不支持 |
| – | 不适用 |

## 方言和版本

查找你的编译器及其版本。表中给出了**名称**的版本，严格模式按该版本的规则进行，例如 `--dialect IBM:6.2`；不指定版本时为最新版本。某方言的其他所有版本都使用同一套规则，这些规则来自表中有来源的那些版本。只有在已知存储规则在该版本成立时，版本才沿用其方言的存储规则：`MF:VC-2.1` 到 `MF:VC-2.3-U2`、`MF:VC-8.0` 到 `MF:VC-12.0`、`IBM:6.4` 和 `FUJITSU:10.2`（[dialect-versions.md](../dialect-versions.md)），例如 `--dialect MF:VC-2.3-U2` 或 `cobaltite.toml` 中的 `dialect = "MF:VC-2.3-U2"`；其他版本 `layout` 和 `run` 要求 `--rules`，其布局为 ◐。未列出的版本的程序同样会被解析，文法不认识的文本会被跳过并报告。各版本的年代见 [dialect-history.md](../dialect-history.md)。

- **语法依据**：我们对其语法的了解从何而来；如果我们没有查看该版本，则为*无*。
- **严格模式**：对该方言没有的语法发出警告。
- **保留字**：严格模式也报告属于保留字的名称。在 9.0，把 9.0 新保留的八个单词之一用作名字时，不用严格模式也会给出警告；严格模式也报告 `defined_names` 新增的十六个位置上的任何保留字，即 9.0 名字使用的 `DECLARE` 局部名、`FUNCTION-ID`、`RD` 和报表组、类、接口、方法、属性、委托、枚举、迭代器、值类型、特性名和原型名。
- **布局**：数据项的偏移量和长度。
- **已比较**：与编译器本身的结果做过比较。`–` 表示厂商[不允许这样做](#不做比较的编译器)，或者没有编译器。
- **参考资料**：我们是否有该版本的手册，并附链接：✔ 完整，◐ 部分、草案或其他类型的文档，✘ 没有。它可能比编写语法时所依据的版本更新。文件及其版次见 [reference](../../../../reference/README.md)。

| 方言 | 版本（名称） | 语法依据 | 严格模式 | 保留字 | 布局 | 已比较 | 参考资料 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **IBM** | | | | | | | |
| Enterprise COBOL for z/OS | 3.x、4.1 | 无 | ◐ | ◐ | ◐ | – | ◐ [3.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr00.pdf)（SC27-1408-00）、[3.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr10.pdf)（SC27-1408-01）、[3.3](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr20.pdf)（SC27-1408-02）、[3.4](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr30.pdf)（SC27-1408-03）和 [4.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr40.pdf)（SC23-8528-00）的语言参考；没有编程指南。其语法图尚未转写，因此语法并非依据它们（[说明](../compatibility-notes/diagrams.md#ibm-diagrams)） |
| `IBM` | 4.2（`IBM:4.2`） | 手册 | ✔ | ✔ | ◐ | – | ✔ [语言参考](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr50.pdf) |
| | 5.1（`IBM:5.1`） | 变更列表 | ✔ | ✔ | ◐ | – | ◐ [5.1.1 的语言参考](https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr11.pdf)（SC14-7381-02，较晚的修订级别，作为辅助证据）和 [6.4 的迁移指南](https://publibfp.dhe.ibm.com/epubs/pdf/igy6mg40.pdf)；没有 5.1.0 的（`igy5lr10` 返回 404，[evidence.md](../../evidence/README.md#browser-search-t0435)） |
| | 5.2、6.1、6.2、6.3（`IBM:5.2` ...） | 保留字、变更列表 ¹ | ✔ | ✔ | ◐ | – | ✔ [5.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr20.pdf)、[6.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr10.pdf)、[6.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr20.pdf)、[6.3](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr30.pdf) |
| | 6.4（`IBM:6.4`） | 手册（部分）；变更列表 ¹ | ✔ | ✔ | ✔ | – | ✔ [语言参考](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr40.pdf) |
| | 6.5 | 无 | ◐ | ◐ | ◐ | – | ✔ [语言参考](https://www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf)（SC27-8713-04，2026），另有[日文版](https://web.archive.org/web/20260608225319/https://www.ibm.com/docs/ja/SS6SG3_6.5/pdf/lrmvs.pdf)（2025）和[迁移指南](https://web.archive.org/web/20260607084029/https://www.ibm.com/docs/en/SS6SG3_6.5/pdf/mg.pdf)（GC27-8715-04）（[evidence.md](../../evidence/README.md#ibm-6-5-manuals)） |
| COBOL for OS/390 & VM、COBOL for VSE/ESA | 2.2；1.1 | 无 | ◐ | ◐ | ◐ | – | ✔ OS/390 & VM 2.2：[语言参考](https://publibfp.dhe.ibm.com/epubs/pdf/igylr205.pdf)（SC26-9046-04）、[编程指南](https://publibfp.dhe.ibm.com/epubs/pdf/igypg205.pdf)（SC26-9049-05）、[迁移指南](https://publibfp.dhe.ibm.com/epubs/pdf/igymg202.pdf)（SC28-1939-02）；VSE/ESA 1.1：[语言参考](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268073.pdf)（SC26-8073-02）、[编程指南](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268072.pdf)（SC26-8072-02） |
| ILE COBOL | IBM i 7.3 | 手册 | ✔ | ✔ | ✘ | – | ✔ [语言参考](https://www.ibm.com/docs/en/ssw_ibm_i_73/rzasb/sc092539.pdf) |
| `ILE` | 其他 | 无 | ◐ | ◐ | ✘ | – | ◐ [1994 年的 COBOL/400](https://fenix.tecnico.ulisboa.pt/downloadFile/3779575735022/COBOL%20IBM.pdf)；[V6R1 的语言参考](https://public.dhe.ibm.com/systems/power/docs/systemi/v6r1/en_US/sc092539.pdf)（SC09-2539-06），尚未用于版本 |
| OS/VS COBOL、VS COBOL II | | 个别子句 | ✘ | ✘ | ✘ | – | ◐ OS/VS COBOL：[IBM VS COBOL for OS/VS 2.4](https://mirrorservice.org/sites/www.bitsavers.org/pdf/ibm/370/OS_VS/cobol/GC26-3857-3_IBM_VS_COBOL_for_OS_VS_Rel_2.4_Aug83.pdf)（GC26-3857-3，1983，扫描件）；没有 VS COBOL II 的 |
| **Micro Focus** | | | | | | | |
| Micro Focus COBOL | 级别 1 至 9（`MF:LEVEL-1` 至 `MF:LEVEL-9`）² | 保留字、手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ LEVEL II COBOL 的语言参考（级别 1；1984 年和 1985 年），HP MPE/iX 5.0 版 COBOL for UNIX（COBOL 3.2，1994 年 4 月 Issue 14；其保留字给出级别 1 至 9）的语言参考及其 Additional Topics、User Guide、Getting Started 和 Compatibility Guide，以及 Solaris 2.3 版和 DG/UX 版 COBOL 3.2.20 的发行说明（[dialect-versions.md](../dialect-versions.md#cobol-32-and-32j)）：见 [reference](../../../../reference/README.md) |
| `MF` | COBOL 3.2 和 3.2J（`MF:COBOL-3.2`） | 保留字、手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ HP 为 MPE/iX 5.0 重印的 3.2 语言参考（1994 年 4 月 Issue 14）、其 System Reference 第 1、2 卷（B2433-90044 和 B2433-90046，1994 年 4 月 Issue 2：文件名映射、COBDATA 和运行时配置文件，[execution.md](execution.md#environment-variables-of-files-for-micro-focus)，及其 14 个运行时可调参数，[execution.md](execution.md#tunables-of-cobol-3-2)）和 Solaris 2.3 版 3.2.20 的发行说明；没有 3.2J 的手册（[dialect-versions.md](../dialect-versions.md#mf-3-2-version)） |
| | Object COBOL 4.1（`MF:OC-4.1`、`MF:LEVEL-10`） | 手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ Object COBOL 4.1 和 4.1.20 的语言参考及其他书：参见 [reference](../../../../reference/README.md) |
| | Net Express 3.0（`MF:NE-3.0`） | 手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ 日文版 3.0 J 的完整语言参考及其补充主题（PDF，含语法图），以及英文版的 27 页（不含图片）；日文语法图中与后来版本相同的已与语法比对：参见 [reference](../../../../reference/README.md)、[说明](../compatibility-notes/diagrams.md#级别-11-和-12-的书) |
| | Net Express 3.1、Server Express 2.0 和 2.2 SP1（`MF:NE-3.1`、`MF:SX-2.0`、`MF:SX-2.2`、`MF:LEVEL-11`） | 手册（部分）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ 语言参考，以及 Server Express 1.0 和 2.0 的其他书：参见 [reference](../../../../reference/README.md) |
| | Net Express 4.0（`MF:NE-4.0`） | 手册（部分）³、DIALECT 设定组（`MF`、`ANS85`；由前后版本的手册推定，[rhcdirb7、rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)） | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ 日文版 4.0 J 的完整语言参考（741 页的 PDF，含语法图），以及英文版的 26 页（含 3 张图片）；日文语法图中与后来版本相同的已与语法比对：参见 [reference](../../../../reference/README.md)、[说明](../compatibility-notes/diagrams.md#级别-11-和-12-的书) |
| | Server Express 4.0 SP1（`MF:SX-4.0-SP1`） | 手册（部分）³、DIALECT 设定组（`MF`、`ANS85`；由前后版本的手册推定，[rhcdirb7、rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)） | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ 语言参考，英文和日文：参见 [reference](../../../../reference/README.md) |
| | Server Express 4.0 SP2（`MF:SX-4.0-SP2`） | 手册（部分）³、DIALECT 设定组（`MF`、`ANS85`；[rhcdirb7、rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)） | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ 语言参考（日文），Server Express 4.0、5.0、5.1 语言参考的部分页面：参见 [reference](../../../../reference/README.md) |
| | Net Express 5.0 和 5.1、Server Express 5.0（`MF:NE-5.0`、`MF:SX-5.0`、`MF:NE-5.1`、`MF:LEVEL-12`） | 手册（部分）³、DIALECT 设定组（`MF`、`ANS85`；[rhcdirb7、rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)） | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ 5.0 的语言参考，5.0 WrapPack 3 语言参考的部分页面，5.1 WrapPack 1 的保留字，Server Express 5.0 和 5.1 的语言参考（日文），Net Express 5.1 WrapPack 1 和 Server Express 5.1 WrapPack 2 的语言参考（英文）：参见 [reference](../../../../reference/README.md) |
| | Net Express 5.1 WrapPack 2 至 6.0 SP1、Visual COBOL R1（`MF:LEVEL-13` 至 `MF:LEVEL-15`） | 各级别新增的保留字、手册（部分）³、DIALECT 设定组（`MF`、`ANS85`；由前后版本的手册推定，[rhcdirb7、rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)） | ◐ ⁴ | ◐ ⁵ | ◐ ⁶ | – | ◐ Net Express 6.0、Server Express 6.0 和 Studio Enterprise Edition 6.0 语言参考的部分页面：参见 [reference](../../../../reference/README.md) |
| | Enterprise Developer 2.1、Visual COBOL 和 Enterprise Developer 2.2（`MF:VC-2.1`、`MF:VC-2.2`、`MF:LEVEL-16`） | 保留字、指令默认值、DIALECT 设定组、手册 ⁷、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ Enterprise Developer 2.1（英文，426 页；以及日文）和 2.2（日文）的语言参考，以及文件名映射、COBDATA、COBCONFIG_ 和 SEARCHONCREATE 的页面（[execution.md](execution.md#文件的环境变量micro-focus)）：参见 [reference](../../../../reference/README.md) |
| | 2.2 Update 1（`MF:VC-2.2-U1`、`MF:LEVEL-17`） | 手册 ⁷、保留字、指令默认值、DIALECT 设定组、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考、保留字和 `MFLEVEL`（日文），以及文件名映射、COBDATA、COBCONFIG_ 和 SEARCHONCREATE 的页面（[execution.md](execution.md#文件的环境变量micro-focus)）：参见 [reference](../../../../reference/README.md) |
| | 2.2 Update 2 和 2.3（`MF:VC-2.2-U2`、`MF:VC-2.3`） | 手册 ⁷、保留字、指令默认值、DIALECT 设定组、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考、保留字和 `MFLEVEL`（日文），以及文件名映射、COBDATA、COBCONFIG_ 和 SEARCHONCREATE 的页面（[execution.md](execution.md#文件的环境变量micro-focus)）：参见 [reference](../../../../reference/README.md) |
| | 2.3 Update 1（`MF:VC-2.3-U1`） | 手册 ⁷、保留字、指令、DIALECT 设定组、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考和编译器指令（日文，amc `ED23U1`，通过索引 `manuals.asp` 找到），以及其 Visual Studio 手册中不同的页面，以及文件名映射、COBDATA、COBCONFIG_ 和 SEARCHONCREATE 的页面（[execution.md](execution.md#文件的环境变量micro-focus)）：参见 [reference](../../../../reference/README.md)、[dialect-versions.md](../dialect-versions.md#japanese-manuals-of-micro-focus) |
| | 2.3 Update 2（`MF:VC-2.3-U2`、`MF:LEVEL-18`） | 手册 ⁷、保留字、指令、DIALECT 设定组、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ Enterprise Developer 和 Visual COBOL 的语言参考和编译器指令（日文，amc `ED23U2` 和 `VC23U2`，Eclipse 版），Visual Studio 2015 手册中不同的页面，以及 Visual COBOL 的文件处理器配置（`extfh.cfg` 及其选项，[execution.md](execution.md#micro-focus-的文件处理器配置)），以及文件名映射、COBDATA、COBCONFIG_ 和 SEARCHONCREATE 的页面（[execution.md](execution.md#文件的环境变量micro-focus)）：参见 [reference](../../../../reference/README.md)、[dialect-versions.md](../dialect-versions.md#japanese-manuals-of-micro-focus) |
| | 3.0 和 4.0（`MF:VC-3.0`、`MF:VC-4.0`、`MF:LEVEL-19`） | 手册 ⁷、保留字、DIALECT 设定组、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件)、[3.0 中 `SUPPRESS` 什么都不剩时 `JSON GENERATE` 的 `null`](../../using/json-null.md#suppress-使组项什么都不剩micro-focus) | ✔ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ 语言参考（日文），以及环境变量和运行时配置（Windows 上的 COBCONFIG_，[execution.md](execution.md#micro-focus-的运行时配置)）：参见 [reference](../../../../reference/README.md) |
| | 5.0（`MF:VC-5.0`、`MF:LEVEL-20`） | 手册 ⁷、保留字、DIALECT 设定组、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ 语言参考（日文），以及环境变量和运行时配置（Windows 上的 COBCONFIG_，[execution.md](execution.md#micro-focus-的运行时配置)）：参见 [reference](../../../../reference/README.md) |
| | 6.0 和 7.0（`MF:VC-6.0`、`MF:VC-7.0`、`MF:LEVEL-21`） | 手册 ⁷、保留字、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ 语言参考（日文）：参见 [reference](../../../../reference/README.md) |
| | 8.0（`MF:VC-8.0`） | 手册 ⁷、保留字、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ [8.0](https://www.amc.rocketsoftware.co.jp/manuals/VC80/Eclipse/) 的语言参考（日文）：参见 [reference](../../../../reference/README.md) |
| | 9.0（`MF:VC-9.0`、`MF:LEVEL-22`） | 手册 ⁷、保留字、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（日文）：参见 [reference](../../../../reference/README.md) |
| | 10.0（`MF:VC-10.0`、`MF:LEVEL-23`） | 手册 ⁷、保留字、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（日文），英文版的部分页面（Qualification、Pointer Dereferencing、USAGE、OCCURS，以及存储相关页面），保留字（英文）：参见 [reference](../../../../reference/README.md) |
| | 11.0（`MF:VC-11.0`） | 手册 ⁷、保留字、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（日文），保留字（英文）：参见 [reference](../../../../reference/README.md) |
| | 12.0（`MF:VC-12.0`、`MF:LEVEL-24`；`MF`） | 手册 ⁷、11.0 的保留字、[大型机方言可以运行](option-effects.md#可以运行的大型机方言)、[从 `INDD` 的文件 `ACCEPT`](option-effects.md#从-indd-的文件-accept)、[`DISPLAY` 写到 `OUTDD` 的文件](option-effects.md#display-写到-outdd-的文件) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 语言参考（英文）：参见 [reference](../../../../reference/README.md)；[Cumulative Changes 12.0](https://docs-be.rocketsoftware.com/bundle/visualcobol_rn12_120_pdf/raw/resource/enus/visual_cobol_cumulative_changes_sx_to_vc_eclipse_vvc120.pdf) |
| ACUCOBOL-GT | 6 | 手册（部分）³ | ◐ | ✘ | ✘ | – | ✘ |
| `ACU` | 8.1.3 | 手册 ⁸，其 275 张[语法图](../compatibility-notes/diagrams.md#acucobol-diagrams) | ◐ | ✘ | ✘ | – | ◐ [参考手册](http://web.archive.org/web/2022/https://supportline.microfocus.com/documentation/books/acu/813/acugt_reference_manual_v813.pdf)，不含附录 |
| | 9.0 至 10.2.1 | 发行说明；同 8.1.3（[注](../compatibility-notes/diagrams.md#acucobol-diagrams)） | ◐ | ✘ | ✘ | – | ◐ 发行说明；各版本新增的内容见 [dialect-versions.md](../dialect-versions.md)；也有 10.1.1 和 10.2.1 的发行说明，都不改变语法（[evidence.md](../../evidence/README.md#versions-and-iso-t0015)）。9.2.5、10.0、10.0.1 和 10.2 的参考手册，以及附录 B（保留字）和 F（内置函数）；10.x 的取自被截断在 5 MiB 的帮助文件，其中参考手册的页面是完整的。尚未与 8.1.3 的语法图比对，因此语法仍同 8.1.3。没有 9.0、9.1、9.2.0 至 9.2.4 和 10.1 的（[evidence.md](../../evidence/README.md#browser-search-t0435)） |
| RM/COBOL、`RM` | 12 ⁹ | 手册 ⁸ | ✔ | ✔ | ◐ ⁹ | – | ✔ [12](http://web.archive.org/web/20260927113603/https://supportline.microfocus.com/documentation/books/Relativity/v12/rmlangref_e02_v12.pdf) |
| **Fujitsu** | | | | | | | |
| NetCOBOL | 10.2（`FUJITSU:10.2`） | 手册 ⁹ | ✔ | ✔ | ✔ | – | ✔ [语言参考](https://resources.global.fujitsu/software/manual/b1wd-1361/03z001/b1wd-1361-03z0.pdf) |
| `FUJITSU`、`FUJITSU64` | 10.4、11.0、11.1、12（`FUJITSU:10.4` ...） | 保留字、发行说明、11.0、11.1 和 12.2 的语法图 | ✔ | ◐ | ◐ | – | ✔ [11.0](https://resources.global.fujitsu/software/manual/b1wd-3304/01enz000/b1wd-3304-01enz0.pdf)、[11.1](https://resources.global.fujitsu/software/manual/b1wd-3304/05enz000/b1wd-3304-05enz0.pdf)、[12.2](https://resources.global.fujitsu/software/manual/b1wd-3477/04enz000/b1wd-3477-04enz0.pdf), [12.2 COBOL文法書](https://resources.global.fujitsu/software/manual/b1wd-3442/06z000/b1wd-3442-06z0.pdf)（B1WD-3442-06Z0，日文）；✘ 10.4 |
| | 13（`FUJITSU:13`） | 用户指南 ⁹ | ◐ | ◐ | ◐ | – | ◐ [用户指南](https://resources.global.fujitsu/software/manual/b1wd-3698/01z000/b1wd-3698-01z0.pdf)和[发布信息](https://resources.global.fujitsu/software/manual/b1wd-3695/01z000/b1wd-3695-01z0.pdf)（B1WD-3695-01Z0），其中列出 V13 新增的内容；没有 V13 的 COBOL文法書，它只能在产品中阅读（[evidence.md](../../evidence/README.md#browser-search-t0435)）；[V13.0.0 Linux(64) ソフトウェア説明書](https://resources.global.fujitsu/software/manual/j2ul-s566/01z000/j2ul-s566-01z0.pdf)（J2UL-S566-01Z0）3.1 说明它（cobrxl.pdf）只在产品 CD-ROM 中（[evidence.md](../../evidence/README.md#netcobol-acu-hitachi-t0009)） |
| NetCOBOL for .NET | | 个别子句 | ✘ | ✘ | ✘ | – | ✘ |
| **Hitachi** | | | | | | | |
| COBOL2002、`HITACHI`、`HITACHI64` | 未记录 ⁹ | 手册、拡張仕様編 04-70 的语法图 | ✔ | ✘ | ✔ | – | ◐ 仅扩展部分：[04-70](https://itpfdoc.hitachi.co.jp/manuals/3021/3021360560/H0360560.PDF)、[01-02 至 03-05](https://itpfdoc.hitachi.co.jp/manuals/3020/30203D45Q0/B03D45Q0.PDF)；日文的变更履历（[evidence.md](../../evidence/README.md#versions-and-iso-t0015)）；按给出的值执行程序，文件尚未支持 |
| **HP** | | | | | | | |
| NonStop COBOL | TNS/E | 手册 | ✔ | ✔ | ✘ | ✘ | ✔ [手册](https://support.hpe.com/hpesc/public/api/document/a00022741en_us) |
| `TANDEM` | TNS、TNS/X | 无 | ◐ | ◐ | ✘ | ✘ | ✔ TNS/X：同一手册；✘ TNS |
| **开源** | | | | | | | |
| GnuCOBOL | OpenCOBOL 1.1、GnuCOBOL 2.0 | 手册（部分） | ◐ | ◐ | ◐ | ✘ | ◐ [1.1](https://gnucobol.sourceforge.io/guides/OpenCOBOL%20Programmers%20Guide.pdf)、[早期 2.0 的文法](https://gnucobol.sourceforge.io/guides/grammar.pdf) |
| `GC` | 3.2 | 手册和编译器 | ✔ | ✔ | ✔ | ✔ ¹⁰ | ✔ [手册](https://gnucobol.sourceforge.io/)，3.2-dev 版 |
| | 其他 | 无 | ◐ | ◐ | ◐ | ✘ | ✘ |
| **标准** | | | | | | | |
| ISO COBOL | 1968、1974 | 无 | ✘ | ✘ | – | – | ✘ |
| `ISO` | 1985（`ISO:1985`）¹¹ | NIST 测试套件、2014 年的草案 | ✔ | ◐ ¹² | ◐ ¹¹ | ◐ ¹³ | ✔ [作为 FIPS 21-2](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf)；内置函数[作为 FIPS 21-3](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-3.pdf) |
| | 2002（`ISO:2002`） | 2014 年的草案 | ✔ | ✔ | – | ◐ ¹³ | ◐ [2001 年的草案](http://web.archive.org/web/2002/http://www.ncits.org/tc_home/j4htm/iso_iec_fcd1989.pdf) |
| | 2014（`ISO:2014`） | 草案 | ✔ | ✔ | – | ◐ ¹³ | ◐ [2009 年的草案](http://web.archive.org/web/20110721193009/http://www.cobolstandard.info/j4/files/std.zip)；[2010 年的 FCD](https://www.open-std.org/jtc1/sc22/open/ISO-IECJTC1-SC22_N4561_ISO_IEC_FCD_1989__Information_technol.pdf)，保留字和函数相同 |
| | 2023（`ISO:2023`） | 已公布的变更列表 | ◐ | ✘ | – | ✘ | ◐ [样本](https://cdn.standards.iteh.ai/samples/74527/8c3bd1fa28cd4ba8b3786298facf714a/ISO-IEC-1989-2023.pdf)，仅目录；[新功能列表](https://www.cobol.gr.jp/next_standard/standard006/)，不含函数和指令（[evidence.md](../../evidence/README.md#versions-and-iso-t0015)） |

`IBM` 之类是 `--dialect` 接受的值。

只作为旁证、不作为方言版本使用的手册：IBM COBOL for Linux on x86 1.2 的 Language Reference SC28-3117-01 和 Programming Guide SC28-3118-01（见 [reference](../../../../reference/README.md)）。它的术语表把列定义为字节位置（第 648 页），并且可以编译 UTF-8 源程序（第 201 和 205 页），这支持了 UTF-8 源程序按字节计列（[input.md](../../using/input/README.md#源程序的编码)）。它不是 `IBM` 方言，`IBM` 方言是 Enterprise COBOL for z/OS。

¹ 来自语言参考和迁移指南，包括更新（PTF）为各版本添加的内容。随某次更新引入的内容被视为从该版本一开始就有。

² 指令 `MFLEVEL`（11.0 起为 `LANGLEVEL`）的级别（HRCDRHCDIR4E）。每个有自己保留字表的产品是一个版本（`MF:NE-4.0`）；级别代表其中最新的产品（`MF:LEVEL-12` 即 `MF:NE-5.1`），没有产品的级别取最近的产品。列表：[dialect-versions.md](../dialect-versions.md)；详情：[compatibility-notes.md](../compatibility-notes/README.md#note-2)。

³ 其余部分属于常识，因此警告比应有的要少。

各方言已转写的语法图，按其手册的各部分列出每张图的页、版本、规格以及严格模式检查的内容：[syntax-diagrams.md](../syntax-diagrams.md)。

对 Micro Focus，语法依据这里有的语言参考：3.0 到 11.0 的全部语法图都已与语法对照，并写成由测试 `diagrams_of_micro_focus` 检查的规格；3.0 之前的语法图都是图片：2.1 到 2.3 Update 2 的图在同一批规格中，都逐张读过（注 7）；2.1 之前的版本仍是“部分”。哪些书有或没有、各语法图改变了什么：[compatibility-notes.md](../compatibility-notes/diagrams.md#micro-focus-diagrams)。

2.1 到 11.0 的日文手册来自 amc 的索引 `manuals.asp`，Cobaltite 引用其中的 Eclipse 手册（[dialect-versions.md](../dialect-versions.md#japanese-manuals-of-micro-focus)）。

- Visual Studio 手册列出相同的页面；文字不同的页面（多是 Eclipse 写 JVM 的地方写成 .NET（ILGEN））按各版本最新的 IDE 放在 `reference/` 中。
- 2.1 到 2.3 Update 2 的指令在 `DBSPACE"MIXED"`、`NATIONAL`、`COMMAND-LINE-LINKAGE`、`EBC-COL-SEQ`、`cobol.dir`，`DBCS`、`PRESERVECASE`、`FASTINIT` 和 `SOURCE-ENCODING` 的默认值，`ARITHMETIC` 和 `DBSPACE` 的 `$SET`（前者在 2.2、2.2 Update 1 和级别 15 及以前不允许，见[表](options.md)；后者在程序中从所在行起生效）以及拒绝 `CHECKREFMOD` 的理由上按各自的页面处理。2.3 之后才有的取值（`SIGN`、`RECMODE`、`COMP`、`SOURCETABSTOP`、`DIALECT`、`CHECKDIV` 和 `PRINT-EXT` 的取值，以及 11.0 的参数 `ROCKET`）在其产品之前被拒绝；`DIALECT` 设定的内容以及 `DIALECT`、`RECMODE` 和 `PERFORM-TYPE` 的名称 `COB370` 从 2.1 到 5.0 按各产品的页面处理（[列表](../../evidence/micro-focus.md#mf-amc-ja-editions)）。`COMP5-BYTE-ORDER` 只在 2.1 到 2.2 Update 2 中被接受（HRCDRHCDIRCD）；级别 16 之前 `DIALECT"MF"` 和 `DIALECT"ANS85"` 设定各产品联机帮助中的列表（级别 12 到 15 依据 Server Express 4.0 到 5.1、Net Express 5.0 和 5.1、REUZE Developer 6.0d），在级别 11 因 cyadir 的表所设定的内容被拒绝，到级别 10 为止因没有 `DIALECT` 被拒绝（[dialect-versions.md](../dialect-versions.md)）。`FILETYPE"21"` 从 2.2 Update 2 起接受，这是其页面有该值的第一个产品（HRCDRHCDIR37；之前 12 到 255 为保留值）；有它时，只拒绝索引文件或 `FILE STATUS`（[execution.md](execution.md#micro-focus-的文件处理器配置)）。`DIALECT"RM"` 在它出现的 2.3 Update 1 之前（GUID-FFB75D4D）被拒绝，因此在 Server Express 和 Net Express 中也被拒绝；从 2.3 Update 1 起，它设定各版本其页面的列表（2.3 Update 1 和 2 为 26 个指令，3.0 起为 27 个）：在 2.3 Update 1 中该列表的 `COMP"UNPACKED"` 被拒绝，从 2.3 Update 2 起，带该方言的程序在运行前被拒绝，因为该方言改变的其他行为这里没有全部实现（sjz1742952238557，[option-effects.md](option-effects.md)）。`COMP"UNPACKED"` 是 2.3 Update 2 起 `COMP` 的一个值，使 `COMP` 数据项采用 RM/COBOL 12 的字节，每字节一位数字，符号字节为 0Dh 或 0Ch（[options.md](options.md)）。`ASSIGN-PRINTER` 带空值时（所有版本写作 `()`，2.3 Update 1 起也可写作 `""`），`ASSIGN TO PRINTER` 的文件以其 `SELECT` 命名，并加上 `PRINT-EXT` 的扩展名（[option-effects.md](option-effects.md)）；默认情况下，没有名称的子句在 UNIX 上写入文件 `LPT1`，由 `dd_LPT1` 映射，在 Windows 上是设备 `LST:`，因此被拒绝。
- 使用 `FILETYPE"21"` 时，所有文件的状态都是 RM/COBOL 的状态，包括 93、98 和 99，从 Enterprise Developer 2.3 起（BKCGCGRMSCS003）；9/007、9/009、9/018、9/021、9/029、9/041、9/042 和 9/129 是 `UFI061`。`extfh.cfg` 的 `INTEROP=RM` 可用于记录长度相同的记录顺序文件，其他文件被拒绝（GUID-D5474B13）。见[面向 RM/COBOL 的文件](../../using/rm-files.md)。
- `PERFORM-TYPE"OSVS"` 及同类取值：节的结尾和其最后一个段落的结尾，从 Server Express 4.0 SP2 起（包括 2.1 到 11.0）是不同处，在此之前的版本中是同一处（HRCDRHCDIR53、cyadir；[效果](option-effects.md)、[依据](../../evidence/micro-focus.md#mf-perform-type-section-ends)）。`run` 和 `compile` 两种都执行；Java 拒绝这些取值。
- `DBSPACE` 的默认值取决于产品：级别 8 及以前为 `NODBSPACE`，从级别 9 起为 `DBSPACE`；`MF"n"` 只从级别 10 起改变它（[各产品的 DBSPACE](option-effects.md#各产品的-dbspace)）。
- `LEVEL78-PREC` 从引入它的 11.0 起接受（chq1747658133654）：78 级的运算符按算术表达式的次序计算，没有它时从左到右计算（[options.md](options.md#level78-prec)）。78 级中的 `**`、`B-AND`、`B-OR` 和 `B-XOR` 也从 11.0 起计算。
- 在条件名（层级 88）的 `VALUE` 中，凡是可以写字面量的位置都可以写层级 78 或 `$SET CONSTANT` 的常量：单个值、列表、`THRU` 的两端以及 `FALSE` 之后；`ALL` 加文本常量等同于 `ALL` 加它的字面量（HRLHLHCLANU014F005；实测 cobc 3.2 相同）。`run`、编译后的程序、Java、`check`、`lint` 和图都把它当作该字面量。
- 算术表达式（包括下标中的）里的 `B-AND`、`B-OR`、`B-XOR`、`B-EXOR` 和 `B-NOT` 可以执行（`run`、编译后的程序和 Java），操作数为不带符号、不超过 8 字节的 `COMP-5` 和 `COMP-X` 数据项以及数字字面量（HRLHLPDF603S002）。它们从 Server Express 4.0 SP2 和 Net Express 5.0 起才有，对更早的版本严格模式会报告。被拒绝的情况见[指南](../../using/bitwise.md)。
- `COPYDIR` 和 `NOCOPYDIR` 从引入它们的 11.0 起接受（nge1742953117033）：先于 COPYPATH 的文件夹查找副本的文件夹。程序所在的文件夹或副本路径中有同名的另一个文件时，拒绝这个 `COPY`，因为没有任何一页说明谁先（[sources.md](sources.md#cobcpy-与-copypath)）。
- 使用 `ODOSLIDE` 时，同一记录中的布尔数据项和可变长表在页面不允许之处被拒绝，其中表在该项之后的情形只从 5.0 起（GUID-653C3E8B、HRCDRHCDIR4N；[效果](option-effects.md)）。
- 指令的取值按产品处理：`SSRANGE"2"` 和 `"3"` 从 3.0 起，`COMP-6"3"` 从 2.2 Update 2 起（HRCDRHCDIR6Q、HRCDRHCDIR21、GUID-338E190E）。面向更早产品的项目若给出 `SSRANGE"3"`，会被拒绝并指明页面；另外两个值在那里是点 `UDI073` 和 `UDI074`，默认拒绝，用 `unguaranteed` 时接受（[列表](../dialect-versions.md)）。
- `HOST-NUMMOVE` 和 `HOST-NUMCOMPARE` 的 `"1"` 和 `"2"` 是 level 11 及以下的值（Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir），在每个版本中都按不带值的形式处理（[option-effects.md](option-effects.md)）。
- `DIALECT"ANS85"` 从级别 12 起在每个版本中都被接受；它到 4.0 为止设定的 `COMS85`（HRCDRHCDIRB0）从级别 13 起不改变任何东西，那里带通信模块的程序被拒绝（[communication.md](../../execution/communication.md)）。
- `COBFSTATCONV`（HRCDRHCDIR1W）在每个版本中都被接受；由于不调用转换文件状态的模块，当环境变量 `COBFSTATCONV` 或文件处理程序的 `CONVERTSTATUS` 指定了模块时，运行被拒绝（[option-effects.md](option-effects.md#cobfstatconv)）。
- `NATIVE"EBCDIC"`（HRCDRHCDIR4I）在每个版本中都被接受：没有 `CHARSET"EBCDIC"` 时，ASCII 数据按 EBCDIC 的顺序比较和排序（HRLHLHACHA01）。◐ 因为 `STANDARD-1`、`STANDARD-2` 和 `ASCII` 以外的字母表、带 `THRU` 或编号的 `CLASS` 以及没有 `IN` 的 `SYMBOLIC CHARACTERS` 尚不能与它一起使用，并且 `[`、`]`、`^`、`|` 和 `X"7F"` 以上的字节的顺序决定结果时由 `UDI084` 拒绝；`unguaranteed` 采用代码页 37 的顺序（[指南](../../using/directives.md#使用-nativeebcdic-时字符的顺序)）。
- `HOSTFD`（HRCDRHCDIR8S）在每个版本中都被接受：文件的记录区只在文件打开期间存在，EXTERNAL 文件、SORT 文件和 `SAME RECORD AREA` 的文件除外。在文件未打开时使用其中的数据项默认被拒绝（`UFI039`），使用自 `OPEN` 以来没有任何内容填入的字节（`UFI040`）和 `READ` 得到较短记录时其后的字节（`UFI041`）也是如此；`unguaranteed` 按没有 `HOSTFD` 一样使用记录区。见[指令效果](option-effects.md#hostfd)和[文件打开期间的记录区](../../using/input/README.md#record-areas-of-files-while-open-micro-focus)。
- UNIX 上启动进程的文件名（`>`、`<`、`|`；BKFHFHNAMES012）从 Net Express 3.0 和 Server Express 1.0 起执行，包括 2.3 Update 2 和 11.0；12.0 是由此推断的。COBOL 3.2、Object COBOL 4.1 和级别 10 及以前会拒绝它们。没有名称的 `ASSIGN TO PRINTER-1` 在 UNIX 上的每个版本中都是文件 `LPT2`。`ASSIGN-PRINTER"filename"` 在每个版本中都为 `ASSIGN TO PRINTER` 的文件命名（HRCDRHCDIR1E、cyadir）。见 [Micro Focus 的管道](execution.md#micro-focus-的管道)。
- 在最早有这两个指令的 Object COBOL 4.1 中，超出 `INDD` 和 `OUTDD` 的文件的记录长度的部分被丢弃（cyadir 的 `SYSIN`）。从 Net Express 3.0 和 Server Express 2.0 起，`DISPLAY` 在下一行继续（HRLHLHPDF80D），过长的行则使 `ACCEPT` 停止。见[从 INDD 的文件 ACCEPT](option-effects.md#从-indd-的文件-accept) 和 [DISPLAY 写到 OUTDD 的文件](option-effects.md#display-写到-outdd-的文件)。
- 一个运行单元中同时打开同一路径的两个文件，除非都以 `INPUT` 打开，否则状态为 9/065，从 Net Express 3.0 和 Server Express 1.0 起（HRLHLHCPRO01U019、BKFHFHSHAFS012）。COBOL 3.2、Object COBOL 4.1 和级别 10 及以前在 `OPEN` 处拒绝（`UFI024`）。使用 `AUTOLOCK`、`FILESHARE`、`MS`、`RM`、`LOCK MODE` 或 `SHARING` 时，两者可以同时打开该路径，从 Server Express 5.0 和级别 13 起带有记录锁和状态 9/068（HRFLRHEXFH1W、BKFHFHSHAFS012）；`cobaltite run` 中 OpenTP1 的两个进程也是如此，每个进程是一个单独的运行单元（PCBL0114）。顺序文件用 `EXTEND` 时不需要锁，行顺序文件从不需要（HRLHLHPDF611）。对记录的描述不同的两个文件、同一文件的两个硬链接、其间在磁盘上被改动的索引文件、更早的版本在 `OPEN` 处拒绝。见 [Micro Focus 的记录锁](execution.md#micro-focus-的记录锁)。对另一个文件已删除的记录执行顺序存取的 `REWRITE` 或 `DELETE` 默认会被拒绝（`UFI028`、`UFI030`）。见 [同一路径上打开的两个 Micro Focus 文件](execution.md#同一路径上打开的两个-micro-focus-文件)。
- `LOCK MODE`、`SHARING`、`OPEN ... WITH LOCK`、`READ` 的锁短语、`COMMIT` 和 `ROLLBACK` 都会执行（HRLHLHPDF209、HRLHLHPDFA07、HRLHLHPDFB03），适用于每个版本，只有 `SELECT` 的 `SHARING WITH READ ONLY` 例外：4.0 起没有它。带有 `LOCK MODE IS EXCLUSIVE`，或 `MS` 的 `LOCKING IS EXCLUSIVE` 或 `NO LOCKING`（HRLHLHDMSO01U913、HRLHLHDMSO01U914、HRLHLHPDF61F）的文件即使以 `INPUT` 也只能打开一次，行顺序文件除外；需要对记录加锁的第二个 `OPEN` 按上一项处理。要等待同一个运行中的记录的 `READ`（`WITH WAIT`，或使用 `RETRYLOCK`）在那里拒绝。`RETRY` 以及文件不能使用的短语（`COBCH0350` 到 `COBCH0352`）在执行之前拒绝。见 [Micro Focus 的 LOCK MODE 和 SHARING](execution.md#micro-focus-的-lock-mode-和-sharing)。
- 不带 `ASSIGN"EXTERNAL"` 时，`ASSIGN TO` 之后程序没有声明的单词在所有版本中都是由程序赋值的数据项（HRLHLHPDF209、BKFHFHNAMES005）。如果程序其他地方都没有该单词，2.3 Update 1、2.3 Update 2 和 6.0 打开以它为名的文件（这些版本的 HRCDRHCDIR1D），`check` 和 `lint` 对此给出警告 `PRT004`；其他版本默认拒绝（`UFI027`）。在 Micro Focus 9.0，`UFI027` 的消息引用 9.0 的页面，说明编译器生成 `PIC X(255)` 的数据项、程序必须在 `OPEN` 之前给它赋值，并给出三种办法。级别 10 以前默认拒绝这样的数据项，因为没有说明其大小（`UFI032`）。见 [execution.md](execution.md)。
- `READ PREVIOUS` 在每个版本中都对相对文件和索引文件执行（HRLHLHPDFB03；[Micro Focus 的 READ PREVIOUS](execution.md#micro-focus-的-read-previous)）。它在第一条记录之前没有找到记录之后，`READ NEXT` 默认被拒绝（`UFI038`）。
- 同时进行的两个运行打开同一个相对文件、索引文件或顺序文件：除非双方都是 `INPUT`，否则第二个 `OPEN` 的状态为 9/065，对每个版本都是如此（HRLHLHCPRO01U019、BKFHFHSHAFS012）。`AUTOLOCK`、`FILESHARE`、`MS`、`RM`、`LOCK MODE` 或 `SHARING` 允许双方都打开时，几个运行可以同时扩展一个顺序文件（HRLHLHPDF611），或以 `I-O` 打开一个记录顺序文件、相对文件或索引文件，并带有记录锁和状态 9/068（BKFHFHSHAFS012），或由 `READ` 等待（HRLHLHPDFB03）；相对文件和索引文件的修改保存在 `<name>.cobaltite-records` 中，最后由能写入的运行在 `CLOSE` 时写入数据文件。无法加锁时，运行仍继续，会写入的运行发出警告。见 [两个运行使用同一个 Micro Focus 相对文件或索引文件](execution.md#两个运行使用同一个-micro-focus-相对文件或索引文件)。
- GnuCOBOL、IBM 和 ISO 1985 的所有版本：一个运行正在写的相对文件或索引文件，其他运行都不能打开，只有 `INPUT` 可以与 `INPUT` 同时打开。`OPEN` 的状态为 61（GnuCOBOL，与 cobc 3.2 的相对文件相同）或 93（IBM，Enterprise COBOL 6.5 Language Reference，第 312 页），ISO 1985 的运行停止。◐ GnuCOBOL 的顺序文件不加锁：尚未实现。见[指南](../../using/other-results.md#另一个运行打开着的相对文件或索引文件)。
- IBM 和 ISO 1985 的所有版本：一个运行的两个 `SELECT` 打开同一索引文件时共用它的记录，因此不会丢失修改（SC23-6855-02，第 194 页；X3.23-1985，IX-33）；键不同时，只要其中一个可以写，第二个 `OPEN` 就得到 39；记录长度不同时总是得到 39，相对文件也是如此；与 `INPUT` 同时的 `OUTPUT` 除外。使用 GnuCOBOL 时，记录长度不同会使运行停止。两个硬链接也算作一个文件，但不说明名称指向哪个文件的驱动器除外；Windows 也除外：在那里 `CLOSE` 为该名称建立新文件，另一个链接保留旧记录。GnuCOBOL 中最后的 `CLOSE` 生效，与 cobc 3.2 相同。见[指南](../../using/other-results.md#一个索引文件的两个-select)。
- Micro Focus 程序创建的索引文件记录自己的键，键不同的程序得到 39（HRLHLHPDF209、HRLHLPDF613U907），`run`、编译后的程序和 Java 都是如此，各版本相同。没有这份记录的文件只在记录与键矛盾时得到 39，否则得到 00：[索引文件及其键](../../using/indexed-files.md)。见 [options.md](options.md) 中的 `KEYCHECK`。
- `ALTERNATE RECORD KEY` 的 `SUPPRESS` 在每个版本中都执行，`run`、编译后的程序和 Java 都是如此（fhmisc、HRLHLHPDF209），变长记录也一样，COBOL/2 1.2 起支持（COBOL 3.2 的 changes.1）：键全部由被抑制的字符组成的记录不进入该键的索引，第二个这样的记录的 `WRITE` 得到 00。由不同字符组成的值被拒绝（`UFI057`），没有 `DUPLICATES` 的键也被拒绝（`UFI058`）：[副键中被抑制的值](../../using/sparse-keys.md)。
- `OPEN INPUT REVERSED`、`DELETE FILE`、`START WITH SIZE`、由几部分组成的键、`ASSIGN TO LINE ADVANCING FILE` 和 `ASSIGN TO DISK` 在 `run`、编译后的程序和 Java 中都执行（HRLHLHPDFA07、HRLHLHPDF80C、HRLHLHPDFC05、HRLHLHPDF209）。`REVERSED` 用于定长记录的记录顺序文件，`SIZE` 用于索引文件。`WRITE` 相对记录 0 时为 9/129。页面没有说明的情况默认拒绝，或在每个级别都拒绝（`UFI064` 到 `UFI067`、`UFI069`）：[文件](../../using/files.md#使运行结束的文件语句)。
- 文件处理器配置文件中的 `IDXFORMAT` 和 `KEYCHECK` 与指令的先后取决于版本：Server Express 和 Net Express 中文件优先。对 `IDXFORMAT`，Enterprise Developer 和 Visual COBOL 中指令优先，COBOL 3.2 及更早和级别 13 到 15 未确定（`UFI050`）；对 `KEYCHECK`，其他版本都未确定（`UFI051`）。适用于 `run`、编译的程序和 Java。见 [execution.md](execution.md#directives-and-the-file-handler-configuration-file)。
- `$SET` 中的指令要写在其页面规定的位置。页面写 `$SET: Any` 的指令可以写在任何位置，例如把 `REMAINDER`、`RETRYLOCK` 和 `SWITCH-TYPE` 写在两条语句之间（HRCDRHCDIR96、HRCDRHCDIR5P、HRCDRHCDIR6V）；但在 Server Express 中 `REMAINDER` 只能在第一行代码之前（cyadir）。`JVMCLASSPATH` 在 2.3 到 2.3 Update 2 不能写进 `$SET`，11.0 之前也按此处理，从 11.0 起必须写在最前面（GUID-1DEEB8CC）；`NLS-CURRENCY-LENGTH` 从 2.3 起必须写在最前面，其带值写法不改变任何结果，放在第一行代码之后会被拒绝（GUID-6508FD4C）。不带目标名的 `LIST`、`NOLIST`、`PRINT` 和 `NOPRINT` 可以写在任何位置；`LIST"filename"`、`LIST()`、`PRINT"filename"` 和 `PRINT()` 不能写进 `$SET`，会被接受并给出 `PRT003`（HRCDRHCDIR43、HRCDRHCDIR57）。尚未支持：改成另一个值的 `SWITCH-TYPE` 前后都有语句使用开关。必须写在最前面的指令放在后面会被拒绝，即使它不改变任何结果；不允许写在 `$SET` 中的指令若不改变任何结果则被接受，由 `check` 给出提示、`lint` 给出警告 `PRT003`（[指南](../../using/directives.md#程序中间的指令)）。
- 磁盘已满时，文件状态是 9/007，出现在每条写入语句和 `CLOSE` 上：COBOL for UNIX（MPE/iX）、Object COBOL 4.1、Net Express 3.0 和 3.1、Server Express 1.0、2.0 和 4.0 SP2、Visual COBOL 2.3 Update 2 至 12.0（system-reference-2-62、fhstat、fhfsta、BKFHFHFSTAS008、hfq1742952287070）。这里其他版本的手册页没有提到它（[哪些版本](../../evidence/micro-focus.md#mf-full-disk)），对这些版本沿用同样的状态。使用指令 `WRITETHROUGH`（HRCDRHCDIR7D）或文件处理器的 `WRITETHRU=ON`（HRFLRHEXFH26）时，由 `WRITE`、`REWRITE` 或 `DELETE` 自己给出：见[磁盘已满的状态](execution.md#the-status-of-a-full-disk)。
- `OPEN OUTPUT` 打开一个文件夹时状态为 9/021，在不存在的文件夹中 `OPEN OUTPUT` 时为 9/009，所有版本都是如此；保存的页面属于 Server Express 2.0 和 4.0 SP2（emrunt），其他版本沿用。见 [OPEN OUTPUT 与文件夹](execution.md#open-output-and-folders)。
- 对行顺序文件的 `WRITE BEFORE ADVANCING` 从 Object COBOL 4.1 起执行（HRLHLHPDFC0E）：行数为 1，在 UNIX 上也可以更多；`AFTER`、`PAGE`、0 行以及 Windows 上的 2 行或更多默认被拒绝（`UFI042`）。在 COBOL 3.2 及更早版本中，这类文件不得使用该短语（file.1），所有 `ADVANCING` 都被拒绝。见 [execution.md](execution.md) 中 LINE SEQUENTIAL 文件一节。
- 在磁盘上固定格式的记录顺序文件中，与带 `ADVANCING` 的 `WRITE` 并存的、不带该短语的 `WRITE` 只写记录区（HRLHLHPDFC0E；COBOL for UNIX 5.0 的 system-reference-2-54）。对可变格式、设备和 EBCDIC 数据，它与打印机一样相当于 `AFTER ADVANCING 1 LINE`，因为没有页面说明。见[文件](../../using/files.md#同时有带和不带-advancing-的-write-的报表)。
- 针对 `INPUT`、`OUTPUT`、`I-O` 或 `EXTEND` 的 `USE` 在所有版本中按 X3.23-1985（VII-51、X-34）执行，因为 `USE` 的页面（HRLHLHPDFC0C）没有说明适用于哪些文件。`SORT` 和 `MERGE` 在所有版本中都为 `USING` 和 `GIVING` 的文件执行这些过程（HRLHLHPDFC04、HRLHLHPDFA01）；页面没有说明的情况默认被拒绝（`UFI043`、`UFI044`、`UFI060`）。见 [Micro Focus 的文件](../../using/files.md)。
- 各版本的文件状态：以 `OPEN I-O` 或 `EXTEND` 打开只读文件是 37（HRLHLPDF613U907）；在不存在的文件夹中创建文件的 `OPEN` 是 9/009（HRERRHRERR0B）；记录长度相同的文件末尾有不完整的记录是 9/018，其后的 `READ` 是 46（HRLHLPDF613U908）。默认拒绝：用更短的行 `REWRITE` 一行（`UFI009`），以及在不存在的文件夹中不会创建文件的 `OPEN`（`UFI055`）。见[文件状态](../../using/file-statuses.md)。
- 在 `NCHAR` 下，只含 DBCS 字符的带引号字面量到级别 15 为止是 NCHAR 字面量，从 2.1 起是字母数字的；这是旧产品的缺陷，在 Visual COBOL 中已修正（AMC 白皮书《Visual COBOL アプリケーション互換性ガイド》第 6.1 节第 2 项；[national-dbcs.md](national-dbcs.md)）。从 2.1 起其 `FUNCTION LENGTH` 给出字节数；到 15 为止在 `NCHAR` 下是点 `UNC020`，默认拒绝，与所有 DBCS 和 NCHAR 字面量的 `LENGTH` 相同，而 DBCS 和 NCHAR 数据项的 `LENGTH` 按字符计数（[证据](../../evidence/README.md#length-nchar-t0443)）。测试：`nchar2_quoted_dbcs_literal_white_paper_6_1_2`、`nchar2_quoted_dbcs_literal_length_white_paper_6_1_2`、`nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2`、`dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`、`nchar_item_length_characters_lhedbc01_white_paper_074`、`length_dbcs_refused_mf32_language_reference_48`。
- 调用约定 1024（`DEFAULTCALLS"1024"`、`CALL-CONVENTION 1024`）把 `RETURNING` 的数据项作为第一个参数，从 2.1（级别 16）起可以运行和编译（HHMXCHMIXL19、HRCDRHCDIR2M）。更早的版本拒绝它，因为找到的页面中位 10 是保留的；对 Net Express 4.0 至 5.1 和 Server Express 4.0 至 5.1，这是推断。首部中 `RETURNING` 的非数字数据项需要源程序中有约定为 1024 的原型（sjz1742952238557）。Java 在所有版本中都拒绝它。见[调用约定 1024](execution.md#the-call-convention-1024)。
- `>>IF` 和 `>>EVALUATE` 见于级别 11 和 12 直到 Server Express 4.0 SP2 的手册，之后从 5.0（级别 20）起才再有：严格模式在 20 之前的其他级别以及 `MF:NE-5.0`、`MF:SX-5.0` 报告它们，`>>DEFINE` 则在 20 之前的每个级别都报告。见[兼容性说明](../compatibility-notes/diagrams.md)。
- 运行时错误以退出码 255 结束运行，在 Windows 上为 32（Server Express 2.0 的 emrunt 4.2.6），`run`、编译后的程序和 Java 都一样；Cobaltite 不做的内容以 3 结束（[指南](../../using/status.md#a-run-time-error-ends-with-255)）。
- `__unix` 和 `__windows` 从 9.0 起是常量（HRLHLHCOMP0N；11.0 的 F_OHIvRdNqw_07PRG8U6Yw）。没有给出平台时，含有它们的 `$IF`、`>>IF` 或 `>>EVALUATE` 的条件按两种平台分别求出，结果不同则拒绝；9.0 之前它们是没有定义的名称。见[条件](../../using/directives.md#if-和-if-的条件)。
- 调用原型（`PROGRAM-ID. X IS EXTERNAL.`，HRLHLHPDFX02）起作用，手册从 COBOL 3.2（级别 10）起有它：原型本身不执行；带字面量的 `CALL` 按原型检查，`CALL` 没有写明的内容取自原型（HRLHLHDPF602、HRLHLHPDF804）。带字面量的 `CALL` 也按程序原型（`IS PROTOTYPE`）检查，但不从中取得任何内容（`UCA037`）。手册从级别 12（Net Express 4.0、Server Express 4.0 SP1）起有程序原型；在更低的级别下也会读取，只有 `--strict` 会拒绝。使用它或 `NESTED` 的 `CALL ... AS` 从级别 12 起接受；不读取外部存储库（HRLHLHPDF206）。`PROTOTYPE` 的 `REQUIRED`、`OPTIONAL` 和严重级别从 6.0（级别 21）起接受（HRCDRHCDIR7K）。见 [Micro Focus 的调用原型](execution.md#call-prototypes-of-micro-focus)。
- 用户函数（`FUNCTION-ID`，HRLHLHPDFX08）从 Net Express 3.1 和 Server Express 2.0 起见于手册；定义在同一源文件中、位于程序之前时（HRLHLHPDF206），可以执行和编译。`REPOSITORY` 必须写出它们的名称（HRLHLHCLANU013），只有从 9.0 起在 `DIALECT"ENTCOBOL"` 中带 `FUNCTION` 一词的引用除外。尚不支持的写法在运行之前拒绝，或者在 `EVALUATE` 各手册说法不同的地方于运行中停止（[列表](../../using/functions.md#目前还没有的)）；Java 拒绝该源文件。测试：`user_function_cases.rs`。
- 标准约定下，`CALL` 的 `RETURNING` 或 `GIVING` 之后的数据项在任何版本中都不必是数字（HRLHLHPDF804），`run` 和编译后的程序如此，Java 也是，但某些种类的数据项除外。它可以是数据项的一部分，如 `T(2:4)` 或 `T(J:N)`，`INVOKE` 的 `RETURNING` 之后也可以（HRLHLHCLANU045F005）。字节数超过系统区的数据项被拒绝（`UCA022`）；如果 `CALL` 的是不返回值的运行时系统例程（如 DL/I 或 SQLLIB），任何数据项都被拒绝（`UCA040`）。首部的 `RETURNING` 数据项就是该数据项的存储，数字和 `INVOKE` 也是如此（HRLHLHDPF602、HRLHLHPDF307），内含程序的首部也一样（HRLHLHPDF403）。见 [BY VALUE 和 RETURNING](execution.md#by-value-和-returning)。
- `EXHIBIT` 和 `EXHIBIT NAMED`（HRLHLHPDF906）在每个版本中都可以执行，`run`、编译后的程序和 Java 都支持：显示与 `DISPLAY` 相同的一行，名称为大写并带其所有的组。`EXHIBIT CHANGED` 和 `CHANGED NAMED` 在 `run` 和编译后的程序中可以执行，Java 尚未支持。语句中没有写出组的数据项的名称是一个登记的点（`URR065`），带下标的数据项或其一部分的名称（`URR066`）以及 `CANCEL` 之后的 `CHANGED`（`URR067`）也是。
- `ASSIGN TO DISK FROM` 数据项（HRLHLHPDF209）和含非 ASCII 字符的货币字符串（HRLHLHPDF205）在 `run`、编译后的程序和 Java 中都可以执行：见 [option-effects.md](option-effects.md) 和 [national-dbcs.md](national-dbcs.md)。
- 从 Object COBOL 4.1 起，首部 `USING` 之后的参数可以是 `WORKING-STORAGE` 或 `FILE SECTION` 中的 01 或 77 层数据项（HRLHLHDPF602）：执行第一条语句之前，它得到实参的内容，之后什么都不传回。初始程序的 `WORKING-STORAGE` 保持初始值。`run`、编译后的程序和 Java 都支持。被拒绝的有：不允许的 `LOCAL-STORAGE` 数据项（HRLHLHPDF306）、01 层以下的数据项，以及尚未支持的两种情况：使用 `STICKY-LINKAGE"2"`，或在 CICS 程序中。
- `PROGRAM-ID` 带有 `AS "文字"` 的程序用该文字找到，即它在操作环境中的名称（HRLHLHPDFX02），用程序名找不到：`CALL`、`CANCEL` 和 `SET ... TO ENTRY` 都如此，`run`、编译后的程序、Java 以及图都支持。被拒绝的有：包含在另一个程序中的程序带 `AS`（HRLHLHPDFX02），以及 `MAPNAME` 会改变的文字，因为该指令的页面没有提到它（HRCDRHCDIR8X）。如果 `CALL`、`CANCEL` 或 `SET ... TO ENTRY` 的文字既是一个程序的程序名，又是另一个程序 `AS` 后的名字，则在运行之前拒绝；名字在数据项中时，运行到该语句停止。HRLHLHCLANU008 不允许两个程序的程序名相同，对被包含的程序则是 HRLHLHPDFX02 不允许；这样的程序，以及 `AS` 相同的两个副本，只在运行到使用该名字的语句时使运行停止，在 Java 中也是如此，`check --for run,compile` 会给出警告。对现有源程序的影响见[用户指南](../../using/program-names.md)。对 GnuCOBOL（cobc 3.2），该文字区分大小写，被包含的程序也可以带 `AS`。
- 如果没有别的东西使用该名字，`CALL` 和 `CANCEL` 也能用源文件的名字找到程序（Server Express 2.0 的 `prcall`；HRLHLHPDF804），`run`、编译后的程序、Java、`check`、`lint` 和图都支持（[指南](../../using/program-names.md#a-program-called-by-the-name-of-its-file)）。有多个程序的 `PROGRAM-ID` 相同时，`CALL`、`CANCEL` 和 `CHAIN` 使用文件名就是该名字的那一个（`prcall` 2.1.1.1；[指南](../../using/program-names.md#a-copy-of-a-program)）；如果副本已装载，运行停止。被拒绝的有：一次运行中同一个程序的第二个名字（`UCA083`）。◐ 尚未支持：用文件名的 `CHAIN`、名字中的文件夹或扩展名，以及 `find`、`export` 和语言服务器中的文件名。
- `CASE` 和 `FOLD-CALL-NAME`（HRCDRHCDIR1R、HRCDRHCDIR3F）在所有版本中都起作用，`run`、编译后的程序和 Java 都支持，可以单独使用，也可以同时使用：
  - 使用 `CASE` 时，独立程序、`ENTRY` 和原型的名字区分大小写，内含程序的名字从不区分（Enterprise Developer 2.1 的 HRLHLHPDFX02）。
  - 使用 `CASE` 时，不带引号的 `PROGRAM-ID` 保持原样（HRCDRHCDIR1R）：大小写不同的 `CALL`、`CANCEL`、`SET ... TO ENTRY` 或 `ADDRESS OF PROGRAM` 找不到程序。使用 `NOCASE` 和 `FOLD-CALL-NAME"LOWER"` 时，`SET ... TO ENTRY` 或 `ADDRESS OF PROGRAM` 的名字中有大写字母会使运行停止（`UCA082`，[处理办法](../../using/program-names.md#small-letters-with-case)）。
  - 在 Windows 上和级别 15 及以前默认值是 `NOCASE`；在 UNIX 上从级别 16 起和只写 `MF` 时默认值是 `CASE`（[有什么变化](../../using/program-names.md#the-default-on-unix)）；级别 13 和 15 没有 `CASE` 的页面，保持 `NOCASE`。规则文件没有写明 `platform = "unix"` 时，运行使用 `NOCASE`。`check`、`lint`、图和语言服务器的诊断[按名字的大小写](../../using/program-names.md#arguments-with-case)连接 `CALL`。数据项里的名字也按大小写。尚未支持（不区分大小写）：`lint` 的规则 `SCP003` 和 `SCP004`，`find`、`export` 和语言服务器的查找。在 `CASE` 为默认值的地方，程序内的 `$SET CASE` 会被接受，而程序内的 `$SET NOCASE` 被拒绝。页面没有给出值或平台未知时，[运行时会说明](../../execution/semantic-rules.md#micro-focus-的假定规则)。
- 除非程序是递归的，否则 `COMMON` 程序的名称在该程序自身以及它所包含的程序中不可见（HRLHLHCLANU008）：在那里的 `CALL` 或 `CANCEL` 指的是同名的独立程序。包含在另一个程序中的递归程序，没有 `COMMON` 也可以调用自身。GnuCOBOL（cobc 3.2）在任何情况下都能在那里找到该程序。`analyze` 的图按同样的作用域连接 `CALL`。
- 如果数据项不是连接节的记录，`CALL ... USING ADDRESS OF` 传递的是其地址的副本，与 `BY CONTENT` 相同（HRLHLHPDF804）：被调用的程序可以访问该数据项，但不能改变它的地址。`run` 和编译后的程序支持。
- `BY VALUE` 之后的 `OMITTED` 相当于 `BY VALUE` 传递 0，大小与系统区相同，其后的参数仍为 `BY VALUE`；`BY REFERENCE` 的参数得到空地址（HRLHLHPDF804）。`run` 和编译后的程序支持；Java 拒绝 `OMITTED`。
- 把指针、数据项的 `ADDRESS OF` 或 `NULL` 用 `MOVE` 传给指针和 `ADDRESS OF`，作用与 `SET` 相同：Micro Focus 从 Visual COBOL 和 Enterprise Developer 2.1（level 16）起支持（Enterprise Developer 2.1 的 HRLHLHPDFA02），更早的版本拒绝；其中带 `TYPEDEF` 的 `AS` 从 10.0 起（orn0QZ4XgkL2ETAB_kfGIw）。GnuCOBOL 也有，但不能传给 `ADDRESS OF`；IBM 只有 `SET`。
- `SET ... TO ENTRY` 除了程序名，也接受 `ENTRY` 语句的名称。如果没有这个名称，`SET` 不会停止：指针得到系统错误过程的地址，它不是 `NULL`，对它执行 `CALL` 会停止运行，带 `ON EXCEPTION` 时也一样（HRLHLHPDFC03）。指针设为运行时系统的例程（例如 `MQCONN`）时，`CALL` 该指针也会停止运行，因为指针不能调用该例程（[处理办法](../../using/program-names.md#set-to-entry-of-a-routine)）。`run`、编译后的程序和 Java 都支持。
- `ADDRESS OF PROGRAM` 给出独立程序的地址，没有给出该程序时为 `NULL` 并带有警告（HRLHLHCLANU045F012），可以用在 `SET`、条件和 `EVALUATE` 中，以及 `INITIALIZE` 的 `BY` 之后，从级别 12 开始。`run`、编译后的程序和 Java 都支持；◐ 尚不支持作为实参、在 `GIVING` 之后和使用原型，在 Java 中条件里的名字还不能在数据项中（[指南](../../using/program-names.md#address-of-program)）。

IBM Enterprise COBOL for z/OS 语言参考（4.2、5.2 及 6.1 至 6.4）的语法图以同样的方式转写，由测试 `diagrams_of_ibm` 检查。已转写：300 个中的 298 个（99.3%），全部九个部分及附录；剩下的 2 个属于 `no-rule`。`NUMVAL` 和 `NUMVAL-F` 的实参、assignment-name 以及文件环境变量的内容对照运行时检查。方法以及语法从中得到的内容见 [compatibility-notes.md](../compatibility-notes/diagrams.md#ibm-diagrams)。

《COBOL2002 言語 拡張仕様編》04-70（3021-3-605-60）的格式以同样的方式转写，由测试 `diagrams_of_hitachi` 检查。已转写：348 个中的 348 个（100%），第 1 至 25 章。这本书只有扩展部分；标准部分《COBOL2002 言語 標準仕様編》只以 CD-ROM 发行，无法获得，所以它的格式不计入。方法以及语法从中得到的内容见 [compatibility-notes.md](../compatibility-notes/diagrams.md#hitachi-diagrams)。

⁴ 从 2.1 起为 ✔：每个版本都单独测量，都没有缺口（缺口是指某版本接受、但它的页面都没有的语法）。2.1 之前的版本为 ◐。

- 每个版本是一个方言（`MF:VC-3.0`）；级别（`MF:LEVEL-19`）代表该级别最新的产品，即 4.0。产品的标记区分同一级别的版本：`MF:VC-11.0` 报告 12.0 新增的语法，例如 `ULENGTH` 的 argument-2 和 argument-3（GUID-089C6A29）、`TYPE TO`（GUID-BAE7479C），以及 `ENTRY` 中 `BY REFERENCE` 之后的 `CONSTANT`（HRLHLHPDF902IMG；测试 `micro_focus_syntax_by_product`）。
- 每个版本都必须依据规格的版本和变更列表，报告只有后来或其他版本的语法图才能构成的句子。11.0 有而 12.0 的图没有画出的语法不算作 12.0 的检查，因为 Cumulative Changes 12.0 没有列出 12.0 不再支持的内容（p. 148）。
- 级别 16 之前的语法图只测量了一部分。在 `MF:NE-3.0`、`MF:NE-4.0` 和 `MF:SX-4.0-SP1`，与后来版本相同的图中没有任何语法被报告（`diagrams_of_micro_focus_levels_11_and_12_by_the_readings`）；随级别 11 和 12 的某个产品出现的语法，在该产品之前予以报告（`micro_focus_syntax_by_the_books_of_levels_11_and_12`，[级别 11 和 12 的书](../compatibility-notes/diagrams.md#级别-11-和-12-的书)）。级别 12 有九张图有自己的规格（`diagrams_of_micro_focus_level_12`，[级别 12 的图](../compatibility-notes/diagrams.md#级别-12-的图)）。

测试 `diagrams_of_micro_focus` 打印每个版本报告了多少并加以固定（`crates/cobaltite-parser/tests/diagrams.rs` 中的 `MF_STRICT`）：

| 版本 | 方言 | 严格模式 | 已报告的检查 | 有出处的例外 | 缺口 |
| --- | --- | --- | --- | --- | --- |
| 2.1 | `MF:VC-2.1` | ✔ | 583 / 845（69.0%） | 262 | 0 |
| 2.2 | `MF:VC-2.2`、`MF:LEVEL-16` | ✔ | 572 / 845（67.7%） | 273 | 0 |
| 2.2 Update 1 | `MF:VC-2.2-U1`、`MF:LEVEL-17` | ✔ | 556 / 846（65.7%） | 290 | 0 |
| 2.2 Update 2 | `MF:VC-2.2-U2` | ✔ | 499 / 814（61.3%） | 315 | 0 |
| 2.3 | `MF:VC-2.3` | ✔ | 407 / 660（61.7%） | 253 | 0 |
| 2.3 Update 1 | `MF:VC-2.3-U1` | ✔ | 394 / 650（60.6%） | 256 | 0 |
| 2.3 Update 2 | `MF:VC-2.3-U2`、`MF:LEVEL-18` | ✔ | 385 / 645（59.7%） | 260 | 0 |
| 3.0 | `MF:VC-3.0` | ✔ | 373 / 628（59.4%） | 255 | 0 |
| 4.0 | `MF:VC-4.0`、`MF:LEVEL-19` | ✔ | 332 / 521（63.7%） | 189 | 0 |
| 5.0 | `MF:VC-5.0`、`MF:LEVEL-20` | ✔ | 238 / 378（63.0%） | 140 | 0 |
| 6.0 | `MF:VC-6.0` | ✔ | 199 / 376（52.9%） | 177 | 0 |
| 7.0 | `MF:VC-7.0`、`MF:LEVEL-21` | ✔ | 183 / 339（54.0%） | 156 | 0 |
| 8.0 | `MF:VC-8.0` | ✔ | 142 / 301（47.2%） | 159 | 0 |
| 9.0 | `MF:VC-9.0`、`MF:LEVEL-22` | ✔ | 117 / 282（41.5%） | 165 | 0 |
| 10.0 | `MF:VC-10.0`、`MF:LEVEL-23` | ✔ | 113 / 273（41.4%） | 160 | 0 |
| 11.0 | `MF:VC-11.0` | ✔ | 52 / 195（26.7%） | 143 | 0 |
| 12.0 | `MF:VC-12.0`、`MF` | ✔ | 20 / 95（21.1%） | 75 | 0 |

- 一项检查是其他级别的版本能构成、而本级别的版本不能构成的句子；一个句子对每个级别只计一次。
- 每个级别的检查包括 3 个只有 Enterprise Developer 2.1 至 2.3 的图能构成的句子（规格 `@2.1-…`、`@2.2U2`、`@2.3`），都是有出处的例外：INHERITS 之后的多个类型说明符、FOR interface-name、NUMERIC SIGN IS TRAILING SEPARATE。2.x 的规格在 2.1 的正文指同一项时用 3.0 的操作数名称（HRLHLHPDF60B 和 60C），并按 3.0 的方式读 RM/COBOL 2.0 版一章的大括号（短语跟在 identifier-1 之后），因此没有检查只因命名或画法而不同。
- 每个级别的检查不包括 2.1 至 2.2 Update 1 日文版 `ENUM-ID` 图的 6 个句子（PARTIAL、FINAL、ABSTRACT、CUSTOM-ATTRIBUTE），因为 2.1 的英文页面画的是 3.0 的图（ENUMID2010IMG，Wayback Machine 2013 年的存档）。
- 2.1 网站（ED21）的图是 2.1 语法的依据，有七个规格据此标明 2.1。因此每个级别的检查不包括 2.1 至 2.3 日文 `atdebu04.gif` 中带 cd-name 的 5 个句子（`USE FOR DEBUGGING`）。在级别 19，没有 `DELIMITED` 的 `STRING` 的 17 个句子是有出处的例外，因为 2.3 至 4.0 的 JVM COBOL 参考画了它们（GUID-F9CE37EA）。
- 级别 22 不必报告 `TABLE OF … SIZE (arithmetic-expression)`，因为它自己的一个版本画了这一语法：9.0 日文版的表达式页（GUID-CF8F85BD）显示的是 12.0 的图（GUID-CF0C407E），而不是 GUID-0B8BD1F7。
- 有出处的例外是级别有意不报告的句子，其 `known:` 行注明了页面：
  - `flagged (sourced)`：该级别的其他页面、规则、示例或变更列表有其图中缺少的语法（同一版本的托管 COBOL 参考、Cumulative Changes 12.0、`CALL` 的一般规则 HRLHLHPDF804）；
  - `flagged (elsewhere)`：由分析报告（用 `::` 限定、指针解引用），或程序不写一个会被报告的句子就无法写出它（cd-name，因为通信节被拒绝）。
- 测量过的版本都没有缺口（缺口是版本接受、但其任何页面都没有的语法）。严格模式无法区分的是：
  - 级别 18 和 19 中，单独一个数据项或函数之前的 `COMPUTE … EQUALS`：2.3 Update 2 至 4.0 只在布尔表达式之前有 `EQUALS`（GUID-DAF10DD2），而单独的操作数两者都可能是。在符号、数字或带算术运算符的操作数之前，这些级别会报告它。
- 不计入：`FLAG` 的检查，它们属于 `FLAG` 的方言而不是级别。
- 2.1 之前的语言参考只有一部分，语法图都只是图片，所以这些级别依据保留字、变更列表和语法的部分标记。
- 没有缺口的版本，严格模式为 ✔。数字一变测试就失败，所以本表随之更新。详情：[compatibility-notes.md](../compatibility-notes/strict-mode.md#note-4)。

⁵ 每个版本取其产品自己的保留字表（`words/mf`），`MF"n"` 选择到该级别为止的词（HRCDRHCDIR4E）。级别 1 至 9 采用 HP MPE/iX 5.0 版 COBOL for UNIX 的语言参考附录 D 的表，它给出每个词的级别；3.2 采用该表，并加上和去掉其发行说明（`changes.1`）所说的词；10.0 至 12.0 采用其语言参考的英文表，因为 amc 上 10.0 和 11.0 的表就是 8.0 的表。◐：在查过的所有手册和存档中都找不到自己的表，所以级别 13 至 15 采用 Net Express 5.0 的表，加上指南「Upgrading to Visual COBOL」列为在 14 和 15 新增的词。详情：[compatibility-notes.md](../compatibility-notes/strict-mode.md#note-5)。

⁶ `THREAD-POINTER` 与地址一样长；含 `FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER` 或 `SEMAPHORE-POINTER` 的数据项被拒绝，因为没有手册给出其大小。◐：级别 1 至 9 和 13 至 15 没有自己的语言参考，采用最近版本的布局；3.2 的语言参考尚未就布局做过对照。同样为 ◐ 的是 2.1 到 2.3 Update 2 和 8.0 到 12.0 以外的级别：其存储相关页面尚未与 MF.toml 核对，因此 `layout` 和 `run` 要求 `--rules`（[dialect-versions.md](../dialect-versions.md)）。详情：[compatibility-notes.md](../compatibility-notes/README.md#note-6)。

⁷ 3.0 至 11.0 语言参考的全部语法图都已与语法对照（见[compatibility-notes.md](../compatibility-notes/diagrams.md#micro-focus-diagrams)），只有 10 张图无法获得（Enterprise Developer 5.0 的 6 张、Visual COBOL 8.0 的 1 张，以及 3 张并非图片的）。2.1 至 2.3 Update 2 日文语言参考的图也逐张与规格对照过：页面画出该图的版本由家族的规格列出；其余家族或从更晚的版本开始，由其 `before:` 说明该版本的级别如何对待，或在该版本之前已结束。

- 678 个家族中画出的：2.1 和 2.2 各 549，2.2 Update 1 为 560，2.2 Update 2 为 566，2.3 为 574，2.3 Update 1 为 576，2.3 Update 2 为 578。
- 对不列出某版本的每个家族，还向网站查询了它的页面：PERFORM 的 JVM 页面（GUID-F6C97724）在 2.1 至 4.0 中都有，ATTACH 和 DETACH 的页面在 2.3 中也有。
- 未读：2.1 英文版（`enterprise-developer-2.1-en`）的约 20 张图，因为依据的是日文版。ED23 不提供图 GUID-F6C97724（404），所以 2.3 是推断列出的：其页面引用该图，而 2.2 Update 2 和 2.3 Update 1 提供的该图字节与 4.0 相同。
- 已结束：RM/COBOL 2.0 版一章的 VALUE OF LABEL 子句（`HRLHLHDRMF03IMG`，2.1 至 2.2 Update 2），2.3 连同页面一起删去。
- 测试 `diagrams_of_micro_focus` 在某家族列出 2.1 至 2.3 Update 2 之一的之前和之后的版本却不列出该版本时失败。

6.0 到 12.0 已完整：除有出处的例外外，其级别接受由其语法图生成的每个句子。2.1 到 5.0 也没有缺口；2.3 和 3.0 到 5.0 有网站不提供的图。测试 `diagrams_of_micro_focus` 打印每个版本的覆盖率并把它固定下来（`crates/cobaltite-parser/tests/diagrams.rs` 中的 `MF_COVERAGE`）：

| 版本 | 级别 | 语法 | 没有缺口的语法图 | 被接受的句子 | 有出处的例外 | 缺口 | 缺失的图 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2.1 | `MF:VC-2.1` | ✔ | 544 / 544 | 4056 / 4136 (98.1%) | 80 | 0 | 0 |
| 2.2 | `MF:LEVEL-16` | ✔ | 544 / 544 | 4056 / 4136 (98.1%) | 80 | 0 | 0 |
| 2.2 Update 1 | `MF:LEVEL-17` | ✔ | 555 / 555 | 4235 / 4319 (98.1%) | 84 | 0 | 0 |
| 2.2 Update 2 | `MF:VC-2.2-U2` | ✔ | 561 / 561 | 4241 / 4325 (98.1%) | 84 | 0 | 0 |
| 2.3 | `MF:VC-2.3` | ◐ | 568 / 568 | 4376 / 4460 (98.1%) | 84 | 0 | 1 |
| 2.3 Update 1 | `MF:VC-2.3-U1` | ✔ | 570 / 570 | 4388 / 4472 (98.1%) | 84 | 0 | 0 |
| 2.3 Update 2 | `MF:LEVEL-18` | ✔ | 572 / 572 | 4391 / 4475 (98.1%) | 84 | 0 | 0 |
| 3.0 | `MF:VC-3.0` | ◐ | 588 / 588 | 4487 / 4571 (98.2%) | 84 | 0 | 1 |
| 4.0 | `MF:LEVEL-19` | ◐ | 510 / 510 | 4053 / 4109 (98.6%) | 56 | 0 | 3 |
| 5.0 | `MF:LEVEL-20` | ◐ | 601 / 601 | 4542 / 4625 (98.2%) | 83 | 0 | 6 |
| 6.0 | `MF:VC-6.0` | ✔ | 614 / 614 | 4640 / 4722 (98.3%) | 82 | 0 | 0 |
| 7.0 | `MF:LEVEL-21` | ✔ | 618 / 618 | 4680 / 4762 (98.3%) | 82 | 0 | 0 |
| 8.0 | `MF:VC-8.0` | ✔ | 625 / 625 | 4782 / 4864 (98.3%) | 82 | 0 | 0 |
| 9.0 | `MF:LEVEL-22` | ✔ | 631 / 631 | 4795 / 4876 (98.3%) | 81 | 0 | 0 |
| 10.0 | `MF:VC-10.0` | ✔ | 629 / 629 | 4797 / 4879 (98.3%) | 82 | 0 | 0 |
| 11.0 | `MF:VC-11.0` | ✔ | 687 / 687 | 5560 / 5649 (98.4%) | 89 | 0 | 0 |
| 12.0 | `MF` | ✔ | 647 / 647 | 4917 / 4999 (98.4%) | 82 | 0 | 0 |

- 每个版本有 36 个句子被拒绝而不计入，即 RM/COBOL 一章中带屏幕短语但没有 `WITH` 的句子（`ACCEPT ID1 AUTO`、`DISPLAY ID1 BLINK`；GUID-279929B9、HRLHLHDRMF07IMG），因为 Micro Focus 的 `WITH` 带下划线（HRLHLHPDF80D、HRLHLHPDF801），而 `DIALECT"RM"` 被拒绝。
- 有出处的例外是级别有意不接受的句子，其 `known:` 行写明说明原因的页面：
  - 页面只在某个指令（`OSVS`、`DOSVS`、`VSC2`、`PREPROCESS(BASIS)`、`LIBRARIAN` 或 `PANVALET`）下才有的语法：测试检查级别在 `$SET OSVS` 之后接受它；BASIS 机制本身在由源文件之外给出 `PREPROCESS(BASIS)` 时完成，5.0 之前作为点 `UDI069`（[input](../../using/input/README.md#the-basis-mechanism)）；
  - 其他页面纠正了的图的笔误，或只有图能生成、而规则禁止的句子（如语句写在同一行的 `INSERT`，写在 BASIS 机制所没有的自由格式中的 `BASIS`、`DELETE` 和 `INSERT`，或写在没有第 8 列的自由格式中的 `++INCLUDE`）。
- 没有缺口。以下也接受：
  - 自产品 2.3 起接受没有 `DELIMITED` 的 `STRING`（同为级别 18 的 2.2 Update 2 不接受）：2.3 至 4.0 的 JVM COBOL 参考画了它（GUID-F9CE37EA），而级别分不清托管代码和本机代码，所以 2.3 至 4.0 接受任一页面所有的语法；本机的句子在那里是严格模式的有出处的例外；
  - 自级别 16 起接受集合的 `REWRITE … FROM` 字面量，与其 `KEY` 字面量相同：依据 2.1 起 GUID-54161CCB 的示例、2.2 至 2.2 Update 2 的 COBCH1644（GUID-CE0C473B）和 2.3 起的图（GUID-7FC564F6），以其 `KEY` 区分；记录的 `REWRITE` 在级别 19 仍不接受字面量（lrpdfc02、lrpdfc03）；
  - 在级别 20 和 21，接受既没有数据部首部、也没有其节首部的工作存储项（GUID-CDE1F36E），需在标识部或环境部之后。
- 缺失的图：3.0 至 5.0 中网站不提供（404）的图（[reference](../../../../reference/README.md)）。8.0 的那张（GUID-1BC55C38）已收录：是 Adis 键列表的流程图，不是语法。
- 不计入：被所在页面的规则拒绝的句子（`known: … | refused`），以及运行时给出的字符串（`check:`）。“缺失的图”不含列表中并非图片的行（按钮、`about:blank`、脚本）。
- 版本没有缺口且没有缺失的图时，“语法”为 ✔。数字一变测试就失败，因此此表随之更新。

⁸ 手册中未提及的内容被标记为缺失。ACUCOBOL-GT 8.1.3 的函数和保留字在另一本书中，我们没有这本书，因此对这些没有警告。9.2.5、10.0、10.0.1 和 10.2 的附录 B 和 F 列出了它们，现已收入 [reference](../../../../reference/README.md)，但尚未使用。ACUCOBOL-GT 的窗口和控件只认识一部分。

⁹ 所依据的手册：

- RM/COBOL：Language Reference Manual 第二版，以及 Micro Focus 的 Syntax Summary。
- Fujitsu：NetCOBOL V10.2 的 COBOL文法書（B1WD-1361-03Z0）和 V13 的 ユーザーズガイド（B1WD-3698）。
- Hitachi：言語 拡張仕様編（3021-3-605-60）和 使用の手引。

RM/COBOL 的布局来自其 User's Guide 第二版的附录 C（规则 `RM`）：

- `COMP` 每字节一位数字，另有一个符号字节。
- `COMP-1` 占两字节。
- `COMP-6` 每字节两位数字，不带符号。
- 组的字节数（如 `BINARY (4)`）用于组内没有 `USAGE` 子句的项（Language Reference Manual，p. 141；测试 `usage_bytes_cases`）。有哪些变化：[用户指南](../../using/other-results.md#rmcobol-中组的字节数)。
- 带 `SYNCHRONIZED` 的任何用法的数据项以及 `INDEX` 数据项从偶数字节开始，长度为奇数时加一个 FILLER 字节（Language Reference Manual，pp. 139–140、145；测试 `synchronized_on_even_bytes`）。重定义带 `RIGHT` 的数据项时，也包括其前面的那个字节（第 139 页）。被拒绝的：没有页面说明该字节位置的四种布局（UDT050），长度为奇数的数据项同时带该子句和 `OCCURS`，以及重定义带 `RIGHT` 的这种记录。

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

RM/COBOL 的其他语法和语义也有（Language Reference Manual 第二版）：

- 带设备类型 `SORT-WORK`、`CARD-PUNCH`、`CARD-READER`、`CASSETTE`、`DISC`、`PRINTER` 和 `PRINTER-1` 的 `ASSIGN`（没有多一个字符的 `PRINTER`；文件访问名 `"PRINTER?"` 由默认的 `DEFINE-DEVICE` 表映射，User's Guide 第 342 页）；设备没有名字时使用 `SELECT` 的文件名；带限定的数据名；未定义时假设为 `PIC X(256)` 的 `ASSIGN` 数据名（pp. 79、80、88）；
- 文件组织为索引的 `RECORD KEY`、`ALTERNATE RECORD KEY`、`READ` 和 `START` 的键，如果文件不是其最后一个限定词，就以该文件限定；键的下标中的名字以及 `START` 的 `RELATIVE KEY` 不用文件限定（pp. 86、380、416；rdi1742952335634、sxw1742952255288、xha1742952401834）；
- `CRT STATUS`、`CURSOR`、`RELATIVE KEY`、`FILE STATUS`、`PADDING CHARACTER`、`LINAGE`、`RECORD ... DEPENDING ON`、`OCCURS ... DEPENDING ON` 和 `VALUE OF LABEL` 中假设的数据名（pp. 69、70、78、81、83、105、107、120）；
- 带 `USAGE DISPLAY` 的整数数据项或整数常量的 `STOP RUN`，它设置 `RETURN-CODE`（p. 424；HRLHLHDRMF01U922）。

`SYMBOLIC CHARACTERS` 的符号字符（pp. 26、73）在所有方言中都是表意常量，`ALL` 之后也是：即按字节顺序或 `IN` 之后的字母表，从 1 开始数到该位置的字符。

¹⁰ 在其默认配置下，64 位。不适用于 `-std=ibm`、`-std=mf` 等选项，这些选项以其他大小存储二进制数据项。

¹¹ 程序可以按此标准执行。标准将布局留给编译器决定，因此布局采用 GnuCOBOL 的，`cobaltite layout` 用 `!` 标出依赖于此的内容。这些规则以及每条规则的依据，见 [ISO1985.toml](../../../../crates/cobaltite-rules/rules/ISO1985.toml)。

¹² GnuCOBOL 与 IBM 手册一致的那些。

¹³ 使用 GnuCOBOL 3.2 及其选项 `-std=cobol85`、`-std=cobol2002` 和 `-std=cobol2014`，在其测试套件的程序上比较。大多数差异是标准中没有、而严格模式未报告的语法。

### 预编译器

预编译器、编译器、方言与数据库之间的关系，见 [precompilers.md](../../execution/precompilers.md) 中的图。

Oracle 的 Pro\*COBOL 用 `--sql oracle`（`sql = "oracle"`）处理。`--sql oracle:8.0.5`（`sql = "oracle:8.0.5"` 或 `pro-cobol = "8.0.5"`）为严格模式选择版本（注 ¹⁵），否则接受所有版本的 SQL，所以每一行说明该版本的程序能被理解到什么程度。各列与上表相同，另加 **运行**：`--input` 按[描述](../../using/input/sql.md#sql)中的回答执行其 SQL 能到什么程度。

| 预编译器 | 版本 | 语法依据 | 严格模式 | 保留字 | 运行 | 参考资料 |
| --- | --- | --- | --- | --- | --- | --- |
| Pro\*COBOL | 1.8（Precompilers 1.8） | 手册（部分）¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ Supplement 和 Programmer's Guide，HTML（[参考资料](../../../../reference/README.md)） |
| | 8.0.3（Oracle8 8.0.3） | 10.2 的手册 ¹⁴；本指南只查过 SQL 文本中的制表符和宿主表的 CHAR 绑定，它对两者都没有说明（[证据](../../evidence/sql.md#procobol-browser-search-t0424)） | ◐ 8.0.3 不是 `--sql oracle:V` 的版本（未知版本被拒绝，测试 `sql_with_the_version_of_pro_cobol`）；最接近的 `oracle:8.0.5` 报告 8.0.5 之后才有的内容 ¹⁵ | ◐ 同 8.0.5 ¹⁶；其附录 C（保留字）没有存档 | ◐ ¹⁷ | ◐ Programmer's Guide A54659-01，HTML，缺前言、第 5 章和附录 C、E（[参考资料](../../../../reference/README.md)） |
| | 8.0.5、8.1.5、8.1.6 和 8.1.7 ¹⁸ | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../../../reference/README.md) |
| | 9.0、9.2 | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../../../reference/README.md) |
| | 10.1、10.2 | 手册 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../../../reference/README.md)，另有日文版 |
| | 11.1、11.2 ¹⁸ | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../../../reference/README.md)；日文版有 11.2，以及 11.1 的 8 章 |
| | 12.1、12.2 | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../../../reference/README.md)，另有日文版和发行说明 |
| | 18、19 | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../../../reference/README.md)，另有日文版和发行说明 |
| | 20、21 | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../../../reference/README.md)；20 另有日文版，21 另有发行说明 |
| | 23 | 10.2 的手册；部分内容依据本版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../../../reference/README.md)，另有发行说明 |
| | 26 | 10.2 的手册；部分内容依据本版及其语法图 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考资料](../../../../reference/README.md)，另有日文版；Oracle 预编译器开发者指南 26 的三章，为 MODE=ANSI14 下 COMMIT 和 ROLLBACK 关闭什么而读（[证据](../../evidence/sql.md#procobol-ansi14-close-on-commit-t0574)） |
| Micro Focus 的 COBSQL（`PREPROCESS(cobsql)`） | Visual COBOL 和 Enterprise Developer 3.0 至 12.0 | 同 Pro\*COBOL | 同 Pro\*COBOL | 同 Pro\*COBOL | ◐ 按 Pro\*COBOL 执行，带 END-C 与 ENDP 之间的选项 (qfm1742952511753)；拒绝：USAGE COMP、COMP-4 和 BINARY 的项 (fcx1742952535182, wsr1742952511382)，NOMAKESYN 和 KEEPCOMP (vue1742952535100)，SQLCA、ORACA 和 SQLDA 的字节，以及 [COBSQL](#cobsql-of-micro-focus) 列出的其他内容 | ✔ Visual COBOL 12.0 的页面（[reference](../../../../reference/README.md)） |

¹⁴ 语法和执行的内容依据 10.2 的 Programmer's Guide，文档中引用的页码（G）出自此书。在它不清楚或没有说明的地方，查阅了其他版本，[input.md](../../using/input/README.md) 在各处写明了查过哪些：例如伪类型、`WHENEVER ... DO CALL`，以及依据 26 的语法图的 `COMMIT ... RELEASE`。Precompilers 1.8 只在这类地方查阅。

¹⁵ 用 `--strict` 时，`--sql oracle:V`（`cobaltite.toml` 中为 `sql = "oracle:V"` 或 `pro-cobol = "V"`）报告版本 V 之后才有的内容，并注明出处页码（解析器的测试 `versions_of_pro_cobol`）。只写 `--sql oracle` 即为 26。报告的内容：

- 各版指南中嵌入式 SQL 语句的附录和新功能列表所列的语句、子句和伪类型。
- `DECLARE CURSOR` 的 `WITH HOLD`（8.0.5）。
- SQL99 的连接（11.1）。
- SQL Language Reference 11.1 附录“Oracle and Standard SQL”中的 SQL99 形式（按最早有该形式的版本的 SQL Reference），以及在所有版本中的 `SUBSTRING`、`POSITION` 和表别名前的 `AS`（[input.md](../../using/input/sql.md#procobol-的-sql-中的-sql99)；测试 `forms_of_sql99_of_pro_cobol`）。
- 同样语句中 Oracle 自己的 SQL，从 `SAMPLE`（8.1.5）到 `QUALIFY`（26），以及 INSERT 的表的名字（8.1.5）、`REGEXP_LIKE`（10.1）、条件 `LIKEC`、`LIKE2`、`LIKE4`（9.0）、`MEMBER`、`SUBMULTISET`、`IS A SET`、`IS EMPTY`、`IS NAN`、`IS INFINITE`（10.1）和带 `VALUES` 的 `IN`（23）、运算符 `COLLATE`（12.2）、`LISTAGG`（11.2）、`CONTAINERS`（12.1）、带自身子句的 JSON 函数和 `JSON_EQUAL`（12.1、12.2、18、19、20）、`SHARDS`（18）、分析视图（12.2、18）和 `BOOLEAN`、`VECTOR_EMBEDDING` 及向量距离运算符（23），按最早有该形式的版本的 SQL Reference（[input.md](../../using/input/sql.md#procobol-中-oracle-自己的-sql)；测试 `oracle_sql_of_pro_cobol`，INSERT 的是 `a_name_for_the_table_of_insert_by_version`）。
- `JSON_VALUE`、`JSON_QUERY` 和 `JSON_EXISTS` 的每个子句，按最早有该子句的版本的 SQL Language Reference，从 12.1 到 23；在 PL/SQL 块中从 12.2 起。
- PL/SQL 块中各 PL/SQL 版本新增的内容，从 8.0（嵌套表、`VARRAY`、LOB 类型）到 23（`CASE` 中的值列表、`VECTOR`），以及在每个版本中匿名块不能有的内容，如 `PIPELINED` 或 `PRAGMA SERIALLY_REUSABLE`（[compatibility-notes.md](../compatibility-notes/procobol.md#blocks-of-plsql-by-version)）。
- SQL Language Reference 26 第 7 章中其他带有自身子句的函数，如 `EXTRACT`（9.0）、XML 函数（9.2 至 11.1）、数据挖掘函数（10.2 至 12.2）、`IGNORE NULLS` 和 `RESPECT NULLS`（10.1、11.2）、`ON CONVERSION ERROR`（12.2）和 `GRAPHQL`（26），规则相同（同一测试）。
- `VAR` 的 `BOOLEAN`（23），`REQUEST BEGIN` 和 `REQUEST END`（23.6）。
- `DECLARE TABLE` 各列中 Oracle 的内置数据类型（按最早有该类型的版本的 SQL Reference；`MLSLABEL` 只到 8.0.5）。
- 数据库对象的名字长度：12.2 之前超过 30 字节、从 12.2 起超过 128 字节的会被报告，语法取作字符串之处（如 SELECT 的列表）写在双引号中的名字也一样（10.2 版指南“Delimiters”，2-10；`WHENEVER ... DO CALL` 的子程序除外，8-13；测试 `names_in_quotation_marks_of_pro_cobol`）。

另外：

- 没有 `--sql oracle` 时，无论哪种方言都报告伪类型。
- 从 11.1 起，没有 COMMON_PARSER=YES（默认为 NO；11.1 版指南 2-8、14-13）时会报告连接以及 SQL99 新增的形式，该选项由 `precompiler-options` 和 `--precompiler-option` 给出。
- 11.1 之前的 COMMON_PARSER 以及写在 EXEC ORACLE OPTION 中的 COMMON_PARSER（那里不能写）会被拒绝（测试 `options_of_pro_cobol_in_strict_mode`）。
- ✔：本注释中已没有待做的内容。按决定不报告的，是无法与名字或用户函数区分的写法；预编译器接受它们，由数据库判断（[input.md](../../using/input/sql.md#procobol-中-oracle-自己的-sql)）：
  - 括号中只有表达式的函数调用，可能是用户自己的函数；
  - 10.1 之前的 `CONNECT_BY_ISCYCLE` 和 `CONNECT_BY_ISLEAF`，以及 23 之前作为值的 `TRUE` 和 `FALSE`，可能是名字；
  - 按别名或位置的 `GROUP BY`（23），其语法（名字或常量）与旧发行版相同；
  - SQL 宏的调用，与任何函数的调用相同。它的声明，即程序嵌入的 `CREATE FUNCTION` 中的 `SQL_MACRO`，会被报告（19；带 `SCALAR` 或 `TABLE` 的为 21）。
- 其他 SQL/JSON 函数和条件，如 `JSON_TABLE` 和 `IS JSON`，连同每个子句，按首次出现的发行版报告。在 PL/SQL 块中，还报告该版本的 PL/SQL Language Reference 禁止在表达式中使用的内容（12.2 的 2-46 到 21 的 3-46；[compatibility-notes.md](../compatibility-notes/procobol.md#the-other-sqljson-functions)）。
- 语法不认识的 SQL 会被跳过并报告，与其他预编译器相同。

各版本增加了什么：[compatibility-notes.md](../compatibility-notes/procobol.md#note-18)。

¹⁶ 已检查所有版本（[input.md](../../using/input/sql.md#procobol-的关键字用作名字)）：

- Pro\*COBOL 的关键字（附录 B 或 C）用作名字不会被拒绝，因为禁止这样做的 8.1.5 到 26 的指南自己就有这些名字的宿主变量。
- 同一发行版的 PL/SQL 保留字，在 SQL 中不加双引号地用作数据库对象的名字时，`--strict` 会报告，因为 Pro\*COBOL 在那里拒绝它们，表达式中的列也是如此，但作为保留字的伪列（如 SYSDATE）除外（SQLCHECK，10.2 版指南 14-28；解析器的测试 `reserved_words_of_pro_cobol`）。
- 遵循 `precompiler-options`、`--precompiler-option` 和 EXEC ORACLE OPTION（从该处起）的 SQLCHECK：1.8 和 8.0.5 的 SQLCHECK=NONE 时不报告它们，从 8.1.5 起没有 NONE，因此拒绝（8.0.5 版指南 7-35；10.2 版 14-28）。
- SQLCHECK=SYNTAX（默认）下报告 PL/SQL 块，因为 "PL/SQL blocks are not allowed"；SEMANTICS 下按 DECLARE TABLE 检查 SELECT、INSERT、UPDATE、DELETE 和游标查询中的表和列，没有 USERID 时报告未被声明的表（14.7.54，GUID-314BF652；D.3.1.2，GUID-5667B44F；[input.md](../../using/input/sql.md#procobol-的-sqlcheck)，测试 `sqlcheck_semantics_of_pro_cobol`）。
- PL/SQL 9.0.1 的列表在 TYPE 之后中断，之后采用 8.1.6 和 9.2 的词（测试 `options_of_pro_cobol_in_strict_mode`）。

¹⁷ 各版本相同：

- 查询、游标、宿主表、动态 SQL、事务、LOB、运行时上下文、SQLCA 和 ORACA，以及[选项](../../using/input/procobol-options.md#procobol-的选项)，都按描述中的回答执行。
- 使用 `--unspecified measured`（或 `USQ006` 到 `USQ008`）时，指南没有规定的 LOB 语句，即对已打开的 LOB 或 BFILE 再次 OPEN、对未打开的 BFILE 执行 READ 或 LOAD FROM FILE，按 Oracle Database Free 23.26.4 的做法执行，并给出警告；默认拒绝（13-14、13-16；[手册没有确定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。
- 以数量 0 执行 LOAD FROM FILE 和 COPY 给出 ORA-21560，在没有打开过 BFILE 的会话中 FILE CLOSE ALL 给出 ORA-22289，应答与连接数据库相同，这是 DBMS_LOB 为其对应例程记载的行为（13-4；PL/SQL Packages and Types Reference 19，DBMS_LOB；[LOB](../../using/input/sql.md#procobol-的-lob)）。RELEASE 之后的 FILE CLOSE ALL 属于下面的点。
- COMMIT 或 ROLLBACK ... RELEASE 之后、CONNECT 之前，需要会话的语句（CONNECT、ALLOCATE、FREE、CONTEXT ALLOCATE 和 FREE、ENABLE THREADS 以及 ANSI 描述符的语句以外的所有语句）在发送之前被拒绝，使用应答和使用数据库时相同，解释器和 Java 相同；用 `--unspecified unguaranteed`（或 `USQ067`）时以 ORA-01012 "not logged on" 结束并给出警告（10.2，3-1、3-11、3-12；[未规定行为](../../unspecified-behaviour.md#exec-sql-的点)）。
- RELEASE 还释放其运行时上下文中其数据库（AT）上打开的游标和在那里准备的语句：CONNECT 之后，在再次 OPEN 或 PREPARE 之前，这样的游标的 FETCH 和 CLOSE、这样的语句的 EXECUTE 和 DESCRIBE，以及为它声明的游标的 OPEN，在发送之前就被拒绝，在所有级别下都是如此，使用应答和使用数据库时相同，解释器和 Java 相同（10.2，3-11、3-12、9-10；[表格](../../using/input/sql.md)）。
- 被 CLOSE、COMMIT 或 ROLLBACK 关闭的游标的 CLOSE，MODE=ORACLE 或 ANSI13 时以 0 结束，MODE=ANSI 或 ANSI14 时以 SQL-02114 结束，不经答案也不经数据库（10.2，14-22；Database Error Messages 19，154-2）。未打开的游标的 FETCH，以及从未打开的游标的 CLOSE，在发送之前就被拒绝，使用答案时与使用数据库时相同，解释器和 Java 都是如此；用 `--unspecified unguaranteed`（或 `USQ077`）时照旧执行，使用数据库时 FETCH 以 ORA-01001 结束，并给出警告（10.2，5-11、E-10；[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。
- 已打开的游标的 OPEN，MODE=ORACLE 时重新打开，MODE=ANSI、ANSI14 或 ANSI13 时以 SQL-02117 结束，不经答案也不经数据库，解释器和 Java 相同（10.2，14-22；Database Error Messages 19，154-3；Precompilers 1.8，Table 6-4；[表](../../using/input/sql.md)）。
- MODE=ANSI14 或 ISO14 且未指定 CLOSE_ON_COMMIT 时，COMMIT 或 ROLLBACK 时打开着的游标的下一条 OPEN、FETCH 或 CLOSE 在所有版本都被拒绝，解释器和 Java 相同：它是否已关闭，页面互相矛盾（26，3.6 和 3.7 与 Table 14-1 和 14.8.6 相对）。使用 `--unspecified USQ080=unguaranteed` 时游标算作已关闭，并给出警告。CLOSE_ON_COMMIT=YES 或 NO 可以确定它（[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。
- 数量大于 0 的 COPY 和 LOAD FROM FILE，目标是以 READ ONLY 打开的表的 LOB 或行未加锁的 LOB 时，使用 `--unspecified measured`（或 `USQ060`、`USQ061`）按 Oracle Database Free 23.26.4 的做法给出 ORA-22294 和 ORA-22920，并给出警告，COPY 从源末尾之后的偏移量开始时也一样；目标是以 READ ONLY 打开的临时 LOB 时给出 ORA-24823（`USQ062`）。默认拒绝（13-5、13-15；[手册没有确定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。目标行可能已被事务中另一个语句加锁时，在所有级别拒绝。
- 对行未加锁的表的 LOB 执行 OPEN READ WRITE，在尚未开始事务时给出 ORA-22292，应答与数据库相同（Database Error Messages 19，84-11；[LOB](../../using/input/sql.md#procobol-的-lob)）；在可能锁了行的语句之后，应答在所有级别拒绝。
- 从源末尾之后的偏移量执行 COPY 和 LOAD FROM FILE 给出 ORA-22994，应答与数据库相同（Database Error Messages 19，84-38；[LOB](../../using/input/sql.md#procobol-的-lob)）；从空源的偏移量 1 执行 COPY 不复制任何内容，也不写填充。
- SQLERRD(1)、(2)、(4)、(6) 在各版手册中都保留给将来使用；程序查看其中任何一个时，在运行前拒绝（`USQ057`）；使用 `--unspecified unguaranteed`（或 `USQ057=unguaranteed`）时每条语句在其中留下 0，并给出警告（19 与 23，8.3.4.5，p. 8-9；[手册没有确定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。
- 语句失败之后的 SQLERRD(3) 是 "undefined"，只有宿主表出错时是出错行之前的行数（10.2，8-9；23，8-9）；CALL、CREATE MATERIALIZED VIEW ... AS SELECT 和 EXPLAIN PLAN 之后，各版手册都没有说明。CREATE TABLE ... AS SELECT 之后它是处理的行数（10.1 和 11.1 的 README，bug 414298），只有应答能给出。其他情况下它的值未知，程序在查看它的地方结束，编译后的程序也一样（`USQ118`、`USQ119`）；`--unspecified USQ118=unguaranteed` 取 0，并给出警告（[出错之后的 SQLERRD(3)](../../using/input/sql.md#出错之后的-sqlerrd3)）。
- SQLERRD(5)（解析错误的偏移）：Oracle 解析且正常结束的语句之后为 0；出错后取应答的 `parse-offset`，有数据库时，若文本按程序中的原样发送则取数据库给出的偏移；手册未确定的地方（CONNECT、FETCH、COMMIT 等；在带绑定变量的文本中的偏移；没有偏移的错误），该语句之后它的值未知，程序在查看它的地方结束，在 SQLCA 的副本中查看时也一样（`USQ076`），使用 `--unspecified unguaranteed`（或 `USQ076=unguaranteed`）时取数据库的偏移或 0，并给出警告（19，8.3.3.4，p. 8-7、8-8；10.2，8-20；[手册没有确定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。
- 指南第 14 章的每个选项各有决定：只影响列表、生成的代码、预编译时检查或速度的选项不起作用；AUTO_CONNECT、CHARSET_PICX、CHARSET_PICN、DATE_FORMAT、DB2_ARRAY、HOST、MAX_ROW_INSERT、NLS_LOCAL 和 PICN_ENDIAN 只接受默认值；INCLUDE 给出 `EXEC SQL INCLUDE` 的文件夹（[INCLUDE](../../using/input/procobol-options.md#procobol-include-option)）；其他取值以及 INAME、CONFIG 都附理由和页码被拒绝，不是选项的名称和有歧义的缩写也一样，没有歧义的缩写则是它所代表的选项，取 YES 或 NO 的选项也接受 TRUE、FALSE、1 和 0（26，14.3、14.7、14.8；[表](../../using/input/procobol-options.md#procobol-的选项)）。不起作用的选项只接受其页面上的值（19c，14.7；测试 `values_of_the_options_which_do_nothing`）。
- 或由 Oracle Database 执行：CONNECT、逐行取的查询和游标、DML、COMMIT 和 ROLLBACK、PL/SQL 块及其游标变量、方法 1 到 4 的动态 SQL 以及 ANSI 动态 SQL 的描述符，解释器和编译后的程序都可以（[Pro\*COBOL 的数据库](../../using/input/databases.md#procobol-的数据库)）。
- 有数据库时，每个会话的语言和地区取描述文件中 NLS_LANG 的值，没有时取实例的值，而不是进程环境或 JVM 的（GUID-86A29834、GUID-1344B558）。SQLERRMC、SQLERRML 和 `CALL "SQLGLM"` 按 NLS_LANG 字符集的字节计数（19，8.3.4.4，8-11）。Cobaltite 像 OCI 一样以该字符集连接，宿主变量的字节原样发送、原样接收，字符集相同的数据库会原样保存（GUID-372A5104）；使用 PL/SQL 解释器时，这时会改变的字节被拒绝。缺少第二个字节的 JA16SJIS 首字节（PL/SQL 解释器和应答把它作为字符接收）按 Oracle 经 OCI 的转换处理，对全部 55 个首字节实测：与不能跟随它的字节合成一个 U+FFFD，在文本末尾时丢弃；单独的首字节被拒绝，PICX=VARCHAR2 的 `PIC X` 末尾空格之前的首字节则因先从字节中去掉空格而位于末尾，与 Pro\*COBOL 相同（PICX=VARCHAR2，14-25），而 CHARF、VARCHAR 和 LONG 发送的末尾空格之前的首字节与第一个空格一起成为一个 U+FFFD（4-23）（[input.md](../../using/input/sqlca.md#字符集)）；Java 也一样，但它发送字符，所以在其他字符集的数据库上也拒绝单独的首字节，而 Oracle 会把它变成 NULL。在 AL32UTF8 数据库上，Java 与 `run` 一样以 oracle.sql.CHAR 发送字节（也包括不是字符的字节），并用 `getBytes` 取得字节（见[证据](../../evidence/sql.md#jdbc-bytes)），但在 PL/SQL 块的宿主变量和宿主表中，会改变时拒绝（[与数据库相同的字符集](../../using/input/sqlca.md#与数据库相同的字符集)）。在 JA16SJIS 数据库上 JDBC 驱动会转换字节，因此 Java 在那里按字符发送，并拒绝不能从字符还原的字节；查询的 CHAR 和 VARCHAR2 列由服务器按存储的字节给出（UTL_RAW.CAST_TO_RAW，GUID-E837A246），RETURNING 的文本和块在宿主变量或宿主表中返回的值也按其字节取得（DUMP、UTL_RAW.CAST_TO_RAW），并拒绝消息和列名中有多个码位的字符；CLOB 和国家字符数据以 Oracle 给出的唯一码位取回，与 `run` 相同（tests/oracle-sjis）。LONG 列和游标变量在 Java 中也通过 DBMS_SQL 按其字节取得（TO_CURSOR_NUMBER、COLUMN_VALUE），LONG 最多 32767 字节。Java 拒绝：超过 32767 字节的 LONG、可滚动游标的 LONG 或与 CHAR、VARCHAR2、LONG、NUMBER 以外类型的列并列的 LONG、与这种列并列的游标变量的 CHAR 数据、块整体使用的宿主表和带文本的 CALL，JDBC 驱动只按字符给出它们，服务器会丢掉末尾的 JA16SJIS 首字节（GUID-B53EF51C，[证据](../../evidence/sql.md#ja16sjis-round-trip)）。在这样的数据库上，语句文本中含有源程序编码里不止一个码位的字符（例如 ≒，Shift_JIS 的 X'81E0' 和 X'8790'）时拒绝执行，因为 Pro\*COBOL 发送的是源程序的字节；Java 相同。
- 集团项可以在 `SELECT` 和 `FETCH` 的 `INTO` 以及 `INSERT` 的 `VALUES` 中作为宿主变量（10.2，4-17）；`FOR` 位于 `INSERT`、`UPDATE`、`DELETE`、`EXECUTE`、`FETCH` 以及执行语句的 `OPEN` 之前（7-12、E-52），从 8.1 版起可以用字面量。Pro\*COBOL 不接受的写法在运行之前拒绝：块之外的下标（7-3）、`PIC A` 和编辑数据项（4-16）、带小数的二进制数据项（4-13）（[集团项和 FOR](../../using/input/sql.md#procobol-groups-and-for)）。
- PICX 决定 `PIC X` 宿主变量的发送方式：默认的 CHARF 带着末尾空格，发往数据库时作为与数据项同样大小的 CHAR，Oracle 与 CHAR 比较时补空格；VARCHAR2 去掉末尾空格，作为 VARCHAR2 发送（Pro\*COBOL Programmer's Guide 10.2，4-23，14-25）。宿主表的元素相同；ANSI 描述符的 TYPE 和 SQLDA 的 BNDDVTYP 决定其值的发送方式（VARCHAR2（1）去掉空格，LONG（8）和 CHARF（96）保留，CHARF 作为 CHAR）。Java 相同（setFixedCHAR；字节原样发送时在语句文本中转换为 `CHAR(n BYTE)`，超过 2000 字节或以单独的 JA16SJIS 首字节结尾时拒绝）。在 PL/SQL 块中，标量和宿主表的元素作为其字节数的 CHAR 发送，表的元素个数为其 OCCURS（19c，4.1.2.2 GUID-C6E97CC3，6.6 GUID-F737A34F，6.6.1 GUID-FD098D13）；块赋给它们的值比这些字节长时属于 `USQ051`（见[未规定的行为](../../unspecified-behaviour.md#exec-sql-的点)）。PL/SQL 解释器（`plsql = "interpreter"`）也同样绑定（[解释器](../../using/input/interpreters.md)）。Java 把它们放在块中的 CHAR 和 CHAR 的表里；尚未支持整体使用的 CHARF 表、CALL 赋值或数据库没有告知的标量，以及 NLS_LANG 与数据库字符集不同时块可能赋值的变量，都在语句执行前拒绝（[java.md](../../translation/java.md)）。CONNECT 的用户名和密码不带末尾空格。NULL 使 VARCHAR2 填满空格，而 CHARF 保持原值（4-4、4-8）；STRING 和 CHARZ 的文本后紧接 X'00'（[文本与 NULL](../../using/input/sqlca.md#宿主变量中的文本与-null)）。
- `PIC N` 宿主变量作为 NVARCHAR2 发送给数据库，因为默认的 CHARSET_PICN=NCHAR_CHARSET 按服务器的国家字符集转换它（26，14.8.5；12.2，4.9.6.2，4-34）：它的每个字符都能到达数据库，包括 NLS_LANG 字符集没有的字符；解释器、编译后的程序、PL/SQL 解释器和 Java 都相同。拒绝：PL/SQL 块中的 `PIC N` 宿主表。数据库放入 `PIC N` 的值也以国家字符集传来：SELECT INTO、FETCH（游标变量在其第一个 FETCH 时也是，10.2，6-25）和 RETURNING 把列定义为国家字符（14.8.5），所以没有字符变成 NLS_LANG 的替换字符；拒绝：LONG、LONG RAW 或 CLOB 放入 `PIC N`，另一个 FETCH 放入 `PIC N` 的列 FETCH 到 `PIC X`、ANSI 描述符或 SQLDA，游标变量的后续 FETCH 以不同于第一个 FETCH 的方式放入列，以及 NLS_LANG 缺少数据库的字符时 GET DESCRIPTOR 取出的 ANSI 描述符 CHAR 数据放入 `PIC N`（[字符集](../../using/input/sqlca.md#字符集)）。游标变量的 DATE、RAW、BINARY_FLOAT 或 BINARY_DOUBLE 放入 `PIC N` 和 `PIC X` 时，Java 给出相同的文本，尽管 JDBC 驱动不会重新定义它的列（[java.md](../../translation/java.md)）。
- `CALL "SQLROWIDGET"` 也可用于默认运行时上下文，即空地址（方言允许时的 `NULL`，如 GnuCOBOL，或 `OMITTED`）或 `BY VALUE` 的 0（G 10.2，4-27），在解释器和编译后的程序中可用，Java 尚不支持（[input.md](../../using/input/sql.md#sqlrowidget)）。
- 语句的文本以其在 NLS_LANG 字符集中的字节发往数据库：X'8790' 原样发送，而不是 X'81E0'（4-33，GUID-372A5104），动态 SQL 用宿主变量的字节，静态 SQL 用源程序的字节。不是字符的字节被拒绝；同一文本中一个字符的两个码位只在数据库字符集与 NLS_LANG 相同时拒绝，因为那样的数据库会区分它们。数据库字符集不同时 Java 也一样，因为数据库把每个码位转换为其字符；数据库字符集与 NLS_LANG 相同时，Java 拒绝含这种码位的文本，因为 JDBC 只以 String 接收语句文本（[与数据库相同的字符集](../../using/input/sqlca.md#与数据库相同的字符集)）。
- 静态语句的文本不从源程序编码转换：含 ASCII 以外的字符时，只有 NLS_LANG 的字节就是源程序的字节时才执行（Shift_JIS 配 JA16SJIS(TILDE)，EUC-JP 配 JA16EUC(TILDE)）；UTF8 和 AL32UTF8 时不论源程序编码都拒绝（GUID-E8EED541），其他字符集时拒绝（GUID-50BE1BB8，没有页面说明会怎样），没有 NLS_LANG 时也拒绝；解释器、编译后的程序和 Java 相同（[input.md](../../using/input/sqlca.md#与数据库相同的字符集)）。
- 源程序和 `EXEC SQL INCLUDE` 成员的各行（COPY 的副本文件除外，GUID-0499C071）按 Pro\*COBOL 的 FORMAT 和 IRECLEN 读取：FORMAT=ANSI（默认）时只接受 FIXED 格式，FORMAT=VARIABLE（从 11.1 起）时为 VARIABLE 格式，第 IRECLEN 列之后不能有文本；否则程序不被执行。列和 IRECLEN 按 `--encoding` 的字节计数（依据是间接的，用户决定；EUC 的半角片假名占两列，测试 `pro_cobol_columns_of_euc_and_shift_jis`）；UTF-8 的源程序从 11.1 起只能有 ASCII，注释也一样（GUID-E8EED541）。块中跨过 6/7、7/8 或 72/73 的字符和制表符被拒绝，但注释行第 7 列之后、跨过 11/12（PCB-00403）以及 SQL 注释中跨过 72/73 的除外（GUID-EA15DD4C；[块中的区边界](../../using/input/procobol-options.md#procobol-block-area-ends)）。FORMAT=TERMINAL 被拒绝（[COMP5 与 FORMAT](../../using/input/procobol-options.md#comp5-与-format)；测试 `pro_cobol_format_and_ireclen`、`pro_cobol_line_rules_in_include_members` 和 `input_line_problems_by_counting`）。
- COMP5=YES，即 Windows 版 Oracle 的 `pcbcfg.cfg` 中的 `COMP-5= yes`，把可以作宿主变量的 COMP、COMP-4 和 BINARY 项变成 COMP-5；COMP5=NO、`EXEC ORACLE OPTION` 中的 COMP5，以及 COMP5=YES 时带小数位的二进制项被拒绝（Getting Started for Windows 10.2，A96113-04，2-2；wsr1742952511382；[COMP5](../../using/input/procobol-options.md#procobol-comp5)）。COMP5=YES 时，SQLCA、ORACA、SQLDA 和 SQLCODE 的字节被拒绝（`UDT053`；cpe1742952510998），`--unspecified UDT053=unguaranteed` 按 COMP-5 处理；使用 COBSQL 时它们保持 COMP。测试：`comp5_areas_of_sqllib_udt053_cpe1742952510998`、`cobsql_comp5_leaves_the_sqlca_cpe1742952510998`、`comp5_converts_comp_items_a96113_04_2_2`、`comp5_outside_the_declare_section_guid_5ebbe48c`、`comp5_refused_items_wsr1742952511382`、`pro_cobol_configuration_file_of_windows_a96113_04_2_2`。
- 系统配置文件（ORACLE_HOME 下的 `pcbcfg.cfg`，1.8 为 `pcccob.cfg`）和 CONFIG= 的文件中的选项在所有版本中都会被读取，级别低于项目和命令行的选项（26，14.3.1、14.4.3、14.8.8；[配置文件](../../using/input/procobol-options.md#procobol-configuration-files)）。测试 `pro_cobol_configuration_files_14_3_1_14_4_3_14_8_8`。
- COPY 副本文件中的 `EXEC SQL` 块被拒绝，成员中的副本文件也一样，[只有一部分在那里或在 REPLACING 中](../../using/input/procobol-options.md#procobol-exec-sql-in-replacing)的块也一样；程序中被 `REPLACE` 改动的块，以及条目被它改动的宿主变量，是 `USR013` 点（[指南](../../using/replace.md#exec-sql-中的-replace)）；SQL 语句使用的、在那里声明的宿主变量也被拒绝，[条目只有一部分在那里](../../using/input/procobol-options.md#procobol-host-partly-in-copy)的也一样，例如使用或不使用 `OLDCOPY` 的 `01 name COPY member`，或条目在 REPLACING 中，因为 Pro\*COBOL 不读取副本文件；如果条目只有 VALUE、句点或没有任何内容在那里，则是 `USQ140` 点，而 `WHENEVER ... DO CALL` 的参数不是宿主变量；当生成的 `item IN group` 对编译器唯一地指称该条目时，那里的数据项不会使宿主变量名产生歧义，否则拒绝（README bug 634854；HRLHLHCLANU045F001）（GUID-0499C071；8.1.6，2-14；8.0.5，2-12；[input.md](../../using/input/procobol-options.md#procobol-exec-sql-in-copy)，测试 `pro_cobol_exec_sql_in_a_copybook_of_copy`、`pro_cobol_host_variables_in_a_copybook_of_copy`）。
- 带 `JUSTIFIED` 的数据项从 12.1 版起可以作宿主变量（12.1 发行说明，bug 9266470），文本靠左。8.0.5 至 11.2 版在运行前以 PCB-00214 拒绝它，SQL 使用的组里的数据项，以及由两个 49 层数据项组成的 `VARCHAR` 的文本，也一样；1.8 版接受它，因为该版的消息里没有这个编号（[处理办法](../../using/input/sqlca.md#justified-host-variables)，测试 `host_variable_cases`）。
- 使用 Db2 时，`EXEC SQL` 块中的 `COPY` 语句也被拒绝（SC27-8845-02，p. 289）；使用 OpenESQL 时会执行它（HRLHLHCOMP02；[证据](../../../evidence/sql.md#copy-in-exec-sql)）；作为 SQL 词的 `COPY`（如 `LOB COPY`）不是这种语句（[指南](../../using/input/procobol-options.md#procobol-exec-sql-in-replacing)，测试 `source_cases`）。
- `EXEC SQL VAR ... IS VARCHAR`、`VARRAW`、`LONG VARCHAR` 和 `LONG VARRAW` 的长度字段按机器的字节序读写，与 Method 4 相同，ANSI 动态 SQL 中 TYPE 为 9、15、94 或 95 的 `PIC X(n)` 的 DATA 也一样（19c，F.1.2，GUID-5EBBE48C）；在小端规则下，位于 COMP、BINARY 或 COMP-4 项中的长度字段被拒绝（`USQ053`），以这样的项开头的 `CALL "SQLADR"` 缓冲区也被拒绝，不是“二进制长度项后跟文本”的组也被拒绝（`USQ054`，IBM 和 Micro Focus 规则下相同）（[input](../../using/input/sql.md#procobol-的-exec-sql-var-与-arraylen)）。
- 使用数据库时，`EXEC SQL VAR ... IS RAW`、`VARRAW`、`LONG RAW` 或 `LONG VARRAW` 的宿主变量以其字节作为 RAW 发送，并通过 SELECT INTO、游标和游标变量的 FETCH 以及 RETURNING ... INTO 以字节取得，也取得 PL/SQL 块或 CALL 所赋值的字节（长度项加数据的组也一样；TYPE 为 15、23、24 或 95 的 ANSI 描述符项也一样，无论有 DATA，还是没有 DATA、由 GET DESCRIPTOR 读取；这种 SELDVTYP 的 Method 4 SQLDA 缓冲区也一样）RAW 或 LONG RAW 列（10.2，第 4-31 页表 4-9；23，4.1.2.15、4.1.2.22），解释器、编译后的程序和 Java 相同；拒绝：把某列放入与同一游标或游标变量的另一个 FETCH 不同种类宿主变量的 FETCH，从另一个 FETCH 把列放入这种宿主变量的游标 FETCH 到 ANSI 描述符或 SQLDA，以及 PL/SQL 块中 `LONG RAW` 的宿主表（`RAW`、`VARRAW` 和 `LONG VARRAW` 的宿主表可以运行，第 6-11 页表 6-1；Java 中只能按元素使用，不能整体使用），还有 GET DESCRIPTOR DATA 在没有 DATA 的这种 TYPE 的项与其他种类宿主变量之间（`USQ071`）（[输入](../../using/input/sql.md#procobol-的-exec-sql-var-与-arraylen)）。
- PL/SQL 块中，STRING、VARCHAR 或 LONG VARCHAR 的宿主表是 VARCHAR2 的 PL/SQL 表，CHARZ 或 LONG 的是 CHAR 的表（10.2，6-11，Table 6-1）；32767 字节的文本或元素完整传送（26，4.1.2.20）。NLS_LANG 与数据库字符集不同时，CHAR 表的过长元素被拒绝；Java 拒绝 CHARZ 或 LONG 的表。见 [interpreters.md](../../using/input/interpreters.md)。
- 比这种宿主变量长的 RAW 被截断为放得下的字节，不报错，SQLWARN0 和 SQLWARN1 为 'W'，SQLSTATE 为 01004，指示变量得到其长度（10.2，4-18、4-19；DBMS=V7 或 V8 时见 7-4）；在文本会被拒绝的地方同样拒绝（MODE=ORACLE 时没有指示变量、DBMS=V7 或 V8 时没有指示变量的宿主表、块）；字节数少于定长 `RAW` 或 `LONG RAW` 的 RAW 或文本是点 `USQ070`，在所有级别拒绝（解释器、编译后的程序和 Java，[输入](../../using/input/sql.md#procobol-的-exec-sql-var-与-arraylen)）。
- `VARRAW` 或 `LONG VARRAW` 得到较少字节后其数据的其余部分是点 `USQ078`：解释器把它记为未知，使用它的程序在那里结束；编译后的程序和 Java 拒绝该语句。截断的值的长度超过指示变量（2 字节整数）能容纳的范围时，指示变量为 -2（10.2，4-19、5-3），ANSI 描述符的项也相同（10-12）；Java 连接数据库时拒绝 PL/SQL 之外超过 32766 个字符的 CHARF 绑定（例如用于 LONG），其 JDBC 驱动不把它作为定长 CHAR 绑定（ORA-17157；实测只有 setFixedCHAR 如此）。长度字段为 0 的 `VARRAW` 组在块中绑定时，Java 与解释器相同。见[输入](../../using/input/sql.md#procobol-的-exec-sql-var-与-arraylen)。
- Oracle 动态 SQL Method 4 的指示变量（SELDI 和 BNDDI 中的地址）是 2 字节整数，带 `FOR :n` 时相隔 2 字节，截断长度超过 32767 时为 -2（10.2，5-3、11-4、11-8），解释器、编译后的程序和 Java 都一样；是数字项但不是有符号的 2 字节二进制的，例如 11-18 的例子中的 `PIC S9(9) COMP`，被拒绝（`USQ095`）；在小端规则下必须用 COMP-5，COMP 的指示变量被拒绝（11-3；`USQ053`）（[输入](../../using/input/sql.md)）。
- `SET` 和 `GET DESCRIPTOR` 的数字、指示变量和长度除 COMP 外也可以是 COMP-5（10.2，10-4，4-12 的 Table 4-6；19c，F.1.2，GUID-5EBBE48C），解释器、编译后的程序和 Java 都是如此；没有符号的数据项会被拒绝（4-13）（[输入](../../using/input/sql.md#procobol-的描述符)）。
- 数字按字节而不是按 PICTURE 放入 COMP-5 宿主变量，Micro Focus 的规则下也是如此：32767 可以放入 `PIC S9(4) COMP-5`（10.2，4-5、4-31；HRLHLHCLANU943），解释器、编译后的程序和 Java 都是如此；NOTRUNC 下的 COMP 也一样（HRCDRHCDIR73），但 Java 除外；按 PICTURE 截断的 COMP 是点 `USQ097`：默认拒绝，`unguaranteed` 时得到完整的数字并给出警告。没有符号的数据项在 2 字节中接受 0 到 65535，在 4 字节中接受 0 到 4294967295（Pro*COBOL 8.0.5 的 readme，w28.htm）（[输入](../../using/input/sql.md#procobol-的二进制宿主变量中的数字)）。
- Oracle 动态 SQL 方法 4 的 FETCH 截断文本时设置 SQLWARN0、SQLWARN1 和 SQLSTATE 01004（10.2，8-9），解释器、编译后的程序和 Java 都是如此；SELDI 没有地址时，与没有指示变量的宿主变量一样拒绝或截断（4-20、5-5、7-4）；NUMBER 写成较短的形式，不截断（12.2，4-8）（[输入](../../using/input/sql.md)）。
- PL/SQL 块或 CALL（包括 INTO）给 VARCHAR 的值比语句之前的长度字段长、但在声明长度之内时，是点 `USQ096`（10.2，6-1、6-8、6-16）：默认拒绝，`unguaranteed` 时得到完整的值并给出警告，解释器、编译后的程序和 Java 都一样。请按指南所说，在语句之前把声明长度放入长度字段（[输入](../../using/input/interpreters.md)）。
- 动态 SQL 中的 `CALL` 通过 `EXECUTE`、`EXECUTE IMMEDIATE` 和 `OPEN` 把值交回 `USING` 的宿主变量，与 `EXEC SQL` 的 `CALL` 相同（10.2，6-16、9-22、11-22），使用数据库、PL/SQL 解释器和回答时都如此，`run`、编译后的程序和 Java 都一样。块或 `CALL` 只读取的、或传给 IN 参数的宿主变量，保持其文本和指示变量。尚未支持：`CALL` 把值放进描述符或 SQLDA（9-23），在执行之前拒绝；在 Java 中，PICX=CHARF 的 `PIC X` 用于 OUT 参数；文本含有只属于 SQL 的函数（如 `DECODE`）的 `CALL`，在必须知道参数的地方在执行之前拒绝，可用 `CASE` 解决（[预编译的 CALL](../../using/input/databases.md#procobol-prepared-call)）。
- `PREPARE` 让数据库解析文本：-900、-942 等错误由 `PREPARE` 给出，其后的 EXECUTE 和 OPEN 得到 -1003，没有占位符的数据定义语句在 `PREPARE` 时执行，第二个 EXECUTE 是 `USQ122` 点；在与 `PREPARE` 不同的连接上执行语句是 `USQ126` 点，MODE=ANSI 时在 COMMIT 之后执行不是查询的语句是 `USQ127` 点，从 8.1.6 起 RELEASE_CURSOR=YES 时不重新准备就再次执行是 `USQ129` 点，对查询执行 EXECUTE 是 `USQ133` 点，EXECUTE 中宿主表与单个数据项并列是 `USQ134` 点；支持不带冒号的宿主变量和不带引号的语句（9-14、E-55）（10.2，3-6、9-3、9-10、9-4、9-14；Database Error Messages 19，72-14；Precompilers 1.8，第 10 章）。解释器、编译后的程序和 Java 相同，Java 需要包 DBMS_SQL 和 DBMS_UTILITY：[PREPARE](../../using/input/databases.md#prepare)。
- 动态 SQL：`EXECUTE` 和 `OPEN` 的 `INTO DESCRIPTOR` 通过 `REF DATA` 得到 `RETURNING` 给出的一行（10.2，10-14、10-17、10-18），尚不支持 `FOR n`；描述符的错误是 SQL-02145 至 SQL-02148 和 SQL-02150（Database Error Messages 19，154-7）；超过 WITH MAX 的 DESCRIBE INPUT 或 OUTPUT 是 `USQ161` 点，Method 4 比 MAX-VNAMEL 长的名字截断，在读取 CUR-VNAMEL 时其长度表是 `USQ160`；动态块中占位符每次出现都使用自己的宿主变量（10.2，9-22），个数不同时是 `USQ123` 点，块给对应同一个宿主变量的两个占位符赋了不同的值时是 `USQ125`；大于 WITH MAX 的 GET DESCRIPTOR 是 `USQ124` 点；用于 `CURRENT OF` 的游标不能带 `WITH HOLD`（10.2，3-16、3-11）；解释器、编译后的程序和 Java 相同：[描述符](../../using/input/sql.md#procobol-的描述符)。
- 内联的 `SELECT_ERROR` 作用于其后的语句（10.2，14-7、14-27）。运行前拒绝：在 `DECLARE` 之前使用游标（5-10）、前 31 个字符相同的游标名（5-9）、`WITH HOLD` 与 `FOR UPDATE`（3-11）、没有 `DECLARE DATABASE` 的 `AT` 名字（3-5）、带 `RELEASE` 的 `ROLLBACK TO` 或 `FORCE`（3-14、E-57）：[必须先声明的内容](../../using/input/sql.md#procobol-中必须先声明的内容)。
- 游标的预备语句不是查询时，`OPEN` 执行该语句，如示例程序 10 和 12（10.2，11-22），解释器、编译后的程序和 Java 相同；之后的 FETCH 会被拒绝：[OPEN](../../using/input/databases.md#对非查询语句执行-open)。
- 使用数据库时，宿主表某一行的错误会保留它之前的行，并计入 SQLERRD(3)（10.2，7-6、8-6）；对宿主变量过大的数字是错误，按其 USAGE 和 SIGN 为 ORA-01455、ORA-01457、ORA-24353 或 ORA-01426（4-31、8-24；[数字](../../using/input/sqlca.md#数字)）；由数字组成的文本可以放入数字项，不是数字的文本或 DATE 是错误（ORA-03400、ORA-00932；4-31）；SQLWARN2、SQLWARN3 和 SQLWARN5 会被设置（8-9），解释器、编译后的程序和 Java 都是如此。OPEN 按 PREFETCH 预先取行，8.1 起默认为 1，所以第一行的错误在 OPEN 时出现（10.2，5-13、14-26；行数未说明时是 `USQ121`）；FOR UPDATE 游标不预取（3-16）。没有 WHERE 的 UPDATE 和 DELETE 之后、更改行的语句中有组函数时，以及块编译出错之后，个别标志是点 `USQ115`；宿主变量多于列（`USQ116`）和数字过大之后的 FETCH（`USQ117`）被拒绝（[输入](../../using/input/sqlca.md#警告与截断的文本)）。
- 39 或 40 位的 NUMBER（SQL Language Reference 10.2，2-10），例如 1 / 3 和多数 AVG 的结果，除块以外无论以何种方式到来，都像其他小数位比数据项多的数字一样放入 COMP、COMP-5、COMP-3 和 DISPLAY：在 COMP、COMP-5、COMP-3（10.2，4-5）和带 `SIGN LEADING SEPARATE` 的 DISPLAY 中截断，在其他形式的 DISPLAY 中四舍五入（用 Oracle Database Free 23.26.4 实测）；放入 COMP-1 和 COMP-2 时是 Oracle 客户端换算出的二进制数；放入 `PIC X`、`VARCHAR`、NUMBER 和 VARNUM 则被拒绝，尚不支持（[数字](../../using/input/sqlca.md#数字)）。解释器、编译后的程序和 Java 都是如此。块给 COMP-3 和 DISPLAY 的数字会四舍五入。查询给没有符号的 DISPLAY 项小于 0 的数字时是 ORA-24355；对 COMP-3 则被拒绝。SQLDA 的 DECIMAL 的格式的小数位数少于数字时是点 `USQ128`，默认拒绝（11-14 与 4-5 矛盾）。COMP-1 和 COMP-2 得到 Oracle 客户端给出的二进制数，它往往不是最接近的数（用 Oracle Database Free 23.26.4 实测）。
- `CREATE PROCEDURE`、`FUNCTION`、`PACKAGE`、`TRIGGER`、`TYPE` 以及它们的主体，静态和动态 SQL 都可执行，解释器、编译后的程序和 Java 相同。静态的 `CREATE PROCEDURE`、`FUNCTION`、`PACKAGE` 或 `PACKAGE BODY` 编译不通过时，SQLWARN0 和 SQLWARN5 为 'W'，SQLSTATE 为 01000，SQLCODE 为 0（10.2，6-16、8-9）。其他语句（包括动态语句）得到数据库的这一警告时，除非设置 `USQ120=measured`，否则程序停止。触发器的 `:NEW` 和 `:OLD` 只能用 EXECUTE IMMEDIATE 和 PREPARE：[存储子程序](../../using/input/sql.md)。
- ◐：PL/SQL 块由数据库或其回答执行，`plsql = "interpreter"` 时由 Oracle 19、21、23 或 26 的 [PL/SQL 解释器](../../using/input/interpreters.md#plsql-解释器)执行，它目前只做了语言的一部分；块内的 SQL 语句交给数据库，或取描述中的回答。有些语句[被拒绝](../../using/input/sql.md#被拒绝的-procobol-语句)。解释器按数据库字符集计算 CHAR 和 VARCHAR2 的字节数：AL32UTF8、UTF8、US7ASCII、JA16SJIS、JA16EUC 及其 TILDE 形式；其他字符集的数据库在块执行前拒绝（PL/SQL Language Reference 23，3-1，4-23）。文本绑定变量和宿主表的元素按其值和声明长度，具有 Oracle Database Free 在 AL32UTF8 或 JA16SJIS 的数据库下对每种 NLS_LANG 给 PL/SQL 的字节数；超过 32767 字节的值对 Oracle 是 LONG，在块之前拒绝；在其他字符集的数据库下，可能给它赋值的块拒绝，Oracle 会无错截断的值是 USQ056 这一点。`plsql = "database"` 时，返回的值与截断后的值一样长也是这一点，在块之后判断，Java 也一样。使用数据库时，文本绑定按其值确定大小，所以超过 8191 个字符的宿主变量值会送到数据库，只剩下 Oracle 自己的限制，run 和 Java 相同；块或 CALL 中超过 32767 字节的文本和超过 32764 字节 UTF-8 的 PIC N，Java 作为尚不支持拒绝；超过 16383 个字符的 PIC N 也是，其 JDBC 结果取决于 Oracle 是否共享游标，而 run 的结果不取决于此；块或 CALL 中超过 32767 字节的 CHARF，以及在数据库字符集中增长到超过 32767 字节的文本也是。含文本绑定的表达式在 Java 中与 run 有同样的上限，在块内也是，只有少数由 Java 拒绝。得到超过 PL/SQL 所有字节数的值的 CALL，作为不支持拒绝并说明原因，run 和 Java 相同。块中 VARCHAR2 宿主表的元素在 run 和 Java 中最多以 32767 字节传送，更长的在块之前拒绝。返回的长度与截断后一样的 VARCHAR2 宿主表元素同样是 USQ056，同样长的国家字符绑定变量在所有字符集下是 USQ068 这一点；Java 块中文本局部变量的大小与经由 OCI 时 PL/SQL 的一样，字符集相同时也是。

详情：[compatibility-notes.md](../compatibility-notes/procobol.md#note-17)。

¹⁸ 各版本的功能不同：8.0.5 没有 LOB、运行时上下文和 ANSI 动态 SQL，8.1.5 不支持多线程（8.1.6 增加了 `ENABLE THREADS`），从 11.1 起 `COMMON_PARSER=YES` 拒绝 `INTO` 中不带冒号的宿主变量；FORMAT=VARIABLE 从 11.1 起才有，之前的版本拒绝它（Programmer's Guide 11.1，14-17）。较晚版本才有的选项在之前的版本被拒绝：PREFETCH 在 8.1 之前（9.2，xli），CHARSET_PICX 和 CHARSET_PICN 在 10.2 之前，DB2_ARRAY、FILE_ID、IMPLICIT_SVPT、MAX_ROW_INSERT、OUTLINE、OUTLNPREFIX、PICN_ENDIAN、RUNOUTLINE 和 STMT_CACHE 在 11.1 之前，CWH_SQL99 在 11.2 之前，PLAN_ 系列选项和 MEMFORPREFETCH 在 12.1 之前（测试 `options_by_release`）。从 11.2 起，除非 CWH_SQL99=NO，ROLLBACK 也关闭 WITH HOLD 的游标；11.2 之前它们保持打开（11.2，What's New xxvii；26，E.14；测试 `cwh_sql99_rollback_closes_held_cursor`、`pro_cobol_release_of_the_command_line`）。详情：[compatibility-notes.md](../compatibility-notes/procobol.md#note-18)。

Micro Focus 的预编译器 OpenESQL 用 `sql = "openesql"`（`--sql openesql`）选择；无论 `--sql` 是什么，都解析它的 SQL。

| 预编译器 | 版本 | 语法依据 | 严格模式 | 保留字 | 运行 | 参考资料 |
| --- | --- | --- | --- | --- | --- | --- |
| OpenESQL（Micro Focus） | Visual COBOL 11.0；语法图为 Visual COBOL 3.0 到 12.0 和 Enterprise Developer 2.1 到 12.0 | 手册 ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ 需 `sql = "openesql"` 或指令 `SQL`，使用回答；◐ ¹⁹ 通过 ODBC 连接数据库 | ✔ 埋め込み SQL 文，日文 HTML（[参考资料](../../../../reference/README.md)） |

¹⁹ 埋め込み SQL 文（HRDBRHESQLOE01）的每条语句都按其页面的格式和示例解析（测试 `openesql`）；有 `--strict` 时按其所有版本的语法图（87 个规格）检查，其关键字不能作为 SQL 中的名称（测试 `diagrams_of_open_esql`）。`VAR`、`ARRAYLEN` 等其他预编译器的语句会被报告（测试 `other_precompilers_in_open_esql`）。Enterprise Developer 的语句前缀（omn1742951800388）可以解析：`[NOPLAN]` 与不带前缀的语句一样执行，`[MAINFRAME]` 和 `[NODIALECT]` 被拒绝，严格模式报告每个前缀（测试 `statement_prefixes_of_open_esql_omn1742951800388`）。有 `sql = "openesql"` 或指令 `SQL` 时，这些语句用描述中的回答执行；页面没有说明的被拒绝。有 cargo 特性 `odbc` 且 `[database]` 是 ODBC 种类时，CONNECT（bcj1764777205979）、DISCONNECT（iij1742952484981）、COMMIT、ROLLBACK、AUTOCOMMIT（HRDBRHSQLO06）、SELECT INTO、改变行或定义的语句以及向前的游标在数据库上运行，SQLCODE 来自驱动程序的 SQLSTATE（fne1742952527671）；已用 PostgreSQL 16 和 psqlODBC 检查（`tools/odbc-test.sh`）。SQL Server、MySQL 和 Db2 的种类会读取，但按决定不与数据库核对。运行结束时、DISCONNECT 时或 CONNECT RESET 时还没有被 COMMIT 结束的修改是点 `USQ055` 和 `USQ058`；PostgreSQL 没有写入的不算修改。文本、日期和时间的数据类型 `SQL [TYPE] [IS]`（包括各 `-RECORD` 集团项）可作宿主变量（[openesql.md](../../using/input/openesql.md#文本日期和时间的-sql-类型)），有点 `USQ135` 和 `USQ136`；预备语句的游标可以有 `FOR READ ONLY` 或 `FOR UPDATE`（vrs1742952484075）。带宿主变量的动态 SQL 也在数据库上运行（PREPARE jmt1742952515913、EXECUTE xhp1742952515067、EXECUTE IMMEDIATE ezh1742952515167），花括号中的存储过程调用也可以（cdz1742952471651），页面未说明之处为点 `USQ063` 到 `USQ065`；DESCRIBE（包括其 SELECT LIST FOR 和 BIND VARIABLES FOR 形式，以及 DESCRIBE CURSOR，elf1742952514882）、PREPARE INTO 和 USING DESCRIPTOR 也在数据库上运行（HRDBRHESQL0C、HRDBRHESQL18、BKDBDBDATAS019），未说明之处为点 `USQ074` 和 `USQ075`；SQLDA 所指的项为 COMP-5，SQLTYPE 加 8192 和 4096 时为 COMP（cck1742952470485；[字节顺序](../../using/input/openesql.md#sqlda-order-of-bytes)）；SQLTYPE 448 和 456（带指示变量时为 449 和 457）的长度从 Server Express 2.0 起为 COMP-5，在 Server Express 2.0 之前、没有 Micro Focus 版本以及带 8192 时是点 `USQ143`；SQLTYPE 454 和 455 与 452 和 453 一样是定长字符项。`SET CONNECTION`（yfj1742952516683；不是任何连接的名称是点 `USQ072`）、`SET OPTION` 页面上的所有选项（zao1742952516965；页面没有规定之处是点 `USQ098` 到 `USQ100` 以及 `USQ102`；`HOST` 要求驱动程序有相应的关键字，`DETECTDATE SERVER` 要求驱动程序有 `SQLDescribeParam`）、`SET :h = CURRENT CONNECTION` 和 `CURRENT DATABASE`（dvh1742952516867；`OPTION` 是点 `USQ091`）、不写跟踪并对此警告的 `SET TRACELEVEL`（dkf1742952517148）、`GET DIAGNOSTICS`（ykl1742952515265；页面没有规定之处是点 `USQ092`、`USQ094` 和 `USQ101`）以及驱动程序接受其 DECLARE CURSOR 或 BEHAVIOR 的类型和并发的游标（psqlODBC 为 `STATIC` 和 `KEYSET`、`OPTCC`；驱动程序支持多个时，`SCROLL` 和 `OPTIMISTIC` 的选择是点 `USQ079`）配合 `FETCH NEXT`、`PRIOR`、`FIRST` 和 `LAST`（wyi1742952484157、HRDBRHSQLO08），以及定位 `UPDATE` 和 `DELETE`（bmh1742952517431、fut1742952514698）也能运行，在动态 SQL 中也可以。INSERT、搜索式 UPDATE 或 DELETE、SELECT INTO、FETCH NEXT 以及已准备 INSERT、UPDATE 或 DELETE 的 EXECUTE 的宿主表（`SQLERRD(3)` 是每条 FETCH 取得的行数；HRDBRHESQL0K、HRDBRHESQL0T、HRDBRHESQL0I、xhp1742952515067、BKDBDBHOSTU002），作为 `SQL_REAL` 和 `SQL_DOUBLE` 的 COMP-1 和 COMP-2（十六进制的作为 `SQL_DOUBLE`） 以及二进制列（uie1742952528511、GUID-54084BF1）、`SQL TYPE VARBINARY` 和 `LONG-VARBINARY` 宿主变量和接收二进制列的 49 级集团项（GUID-B5BE97B5、GUID-03F56450、tvg1742952540748；动态 SQL 和 ALLOWNULLCHAR 可以把 49 级集团项的字节放入二进制列，其他静态语句则是点 `USQ110`；参数类型未知时，静态语句把文本作为 VARCHAR 发送，前两种方式则是点 `USQ113`），以及以 `SQLWARN1` 截断的文本（iaf1742952518103）也能运行，带 `FOR :n` 时也一样，页面未规定之处是点 `USQ081` 到 `USQ084` 以及 `USQ086` 到 `USQ090`（`USQ085` 已退役；`USQ086` 在 `unguaranteed` 下取 0 和 00000；`USQ090`：OPEN 的 USING 中的宿主表，有没有数据库都一样）和 `USQ103`（0 或更小的 `FOR`）。存储过程的 `CALL` 和 `EXECSP`（iaq1742951816041、gmc1742952483983；也可带宿主表）、通过游标取得的结果集和 `GET NEXT RESULT SET`（yiw1742952217328、qez1742952484255；没有游标的结果集是点 `USQ112`，为返回的参数给出的不是恰好一行的调用的 `CLOSE` 是点 `USQ114`；PostgreSQL 有多个例程时，是它按类型选择的那一个），以及 `INIT` 在开始时的连接（ibk1742952485065；失败时 SQLCODE 为 -1，hqm1742952528237；后启动的程序的 `INIT` 是点 `USQ111`）也能运行。动态 SQL 中的 `CALL`、其他语句的宿主表、动态 SQL 中的 `WHERE CURRENT OF` 和 Java 尚未实现（[openesql.md](../../using/input/openesql.md#通过-odbc-运行的内容)）。详情：[compatibility-notes.md](../compatibility-notes/procobol.md#note-19)。

<a id="cobsql-of-micro-focus"></a>

#### Micro Focus 的 COBSQL

`PREPROCESS(cobsql)`（简写 `P(cobsql)`）现在会被读取，其选项也会被检查；带它的程序按 Pro\*COBOL 程序执行，下面列为拒绝的除外。有了它，Micro Focus 编译器在编译时自己运行 Pro\*COBOL，所以 Oracle 的程序可以在 `$SET` 行里带上预编译器。把这样的程序按 `sql = "oracle"` 运行所需的大部分内容手册都有说明，但还有几点没有说。搜索记录和未说明的几点见 [evidence.md](../../evidence/sql.md#mf-cobsql)。

已完成的部分（测试在 `crates/cobaltite-rules/tests/cobsql.rs` 和 `crates/cobaltite-interp/tests/cobsql.rs`）：

- 指令按页面所说拆分：到 END-COBSQL、END-C 或 END 为止是 COBSQL 的选项，到 ENDP 为止是 Pro\*COBOL 的选项，指令之前和 ENDP 之后是编译器指令。没有 ENDP 时其余部分都归 COBSQL，不会到达编译器。测试 `cobsql_end_markers`、`cobsql_without_endp`（qfm1742952511753）。
- `$SET` 中的 `NAME=value` 现在会被读取，值和名字由多个记号组成时也一样（`csqlt=oracle8`、`declare_section=yes`）；以前这样的行被悄悄略过。语法仍然读不了的 `$SET` 作为文本保留，并作为无法理解的选项拒绝，不再丢掉。没有 PREPROCESS(cobsql) 接收 `NAME=value` 时，作为无法理解的选项拒绝；对 GnuCOBOL 这与 cobc 3.2 的行为一致（`-std=default` 和 `-std=mf` 下都报 "syntax error, unexpected ="，[evidence.md](../../evidence/sql.md#mf-cobsql)）。测试 `cobsql_options_with_values_are_read`、`cobsql_values_of_more_tokens`、`unreadable_set_is_refused`、`name_equals_value_in_set_of_gnucobol`。
- 简写 CSQLT、CST、CSP、DEB 和 DIS，以及选项页面中给出的 NO 形式（`cobsql_short_names`，vso1742952352784）。
- COBSQLTYPE：ORACLE、ORACLE8、不指定或错误的值都选择 Oracle；只有最后一个有效，最后一个错误时保留下来，用于 CSQL-I-003 的提示。ORA 和 ORA8 算作错误的值，因为页面只列出 ORACLE、ORACLE8、SYBASE 和 INFORMIX-NEW，尽管 PREPROCESS(cobsql) 的示例写的是 `csqlt=ora`，Oracle 的指南写的是 `CSQLT=ORA8`；它们仍然选择 Oracle。SYBASE 和 INFORMIX-NEW 被拒绝，因为这里没有它们的预编译器。测试 `cobsql_type_chooses_oracle`、`cobsql_last_type_counts`、`cobsql_sybase_informix_refused`（pbg1742952534367，xqe1742952536056，qfm1742952511753）。
- END-C 与 ENDP 之间的选项按 `--precompiler-option` 的方式检查（[input.md](../../using/input/procobol-options.md#procobol-的选项)），因此 COMP5=NO、FORMAT=TERMINAL、未知选项和 10000 到 65535 的 PREFETCH 被拒绝；更晚版本的选项在知道版本的地方被拒绝。测试 `cobsql_options_reach_pro_cobol`、`cobsql_prefetch_range_and_abbreviations`（qfm1742952511753）。
- 在这里不起作用的选项，因为它们只影响列表、消息、调试文件或构建：DEBUGFILE、DISPLAY、HSFTRACE（SMFTRACE）、KEEPCBL、SQLBGP、SQLDEBUG、STOPCHK、TRACE、VERBOSE，以及 BELL、BRIEF、CONFIRM、LIST、WARNING。拒绝：XAID（Enterprise Server）、页面上没有的 NO 形式、带 `=` 的 LIST 和 WARNING（ysj1742952534248 没有这种形式），以及其他一切。MAKESYN 和 KEEPCOMP 被保留，供转换为 COMP-5 时使用。测试 `cobsql_options_which_do_nothing`。
- CSTOP 和 CSP 在 Windows 上被接受，且在那里不改变任何行为：它们加载的模块在程序异常结束时回滚（kzt1742952534548），而这里的每种运行方式本来就会做这个回滚。在 UNIX 上它们的每种形式都被拒绝，因为页面的 Comments 写着 "This directive is not available on UNIX"；规则没有指明平台时也拒绝，并说明如何设置。
  - 对于“异常终止”（terminates unusually）的程序，Oracle 会回滚它没有提交的内容（Pro\*COBOL Developer's Guide 26，3.5、3.6、3.9）。使用数据库时，`run`、编译后的程序（ODPI-C）和 Java（JDBC）在结束时都不会提交；描述文件在运行结束后什么也不保留。
  - 平台取自规则文件中的 `platform`；`cobsql_cstart_cstop_by_platform`（interp）测试在检查程序处的拒绝。
  - 测试：`cobsql_cstop`（rules：Windows、UNIX、无平台）；`cobsql_cstop_kzt1742952534548`（`sql/cases.rs`，因此 Java 也跑，用描述文件）；`cstop_abnormal_end_rolls_back_kzt1742952534548`（CLI `tests/oracle.rs`，用数据库，平台为 Windows：在运行时错误、拒绝以及没有 COMMIT 的 STOP RUN 之后，`run`、编译后的程序和 Java 中那一行都已消失，且表可以立刻加锁；先 COMMIT 时那一行保留）。
- CSTART 和 CST 同样在 Windows 上被接受，在那里什么也不做，因为它们只影响程序如何链接和加载（zir1742952510930）；在 UNIX 上以及规则没有指明平台时，它们的每种形式都被拒绝，因为页面的 Comments 写着 "This directive is not available on UNIX"（ozg1742952534466）。测试 `cobsql_cstart`（rules：Windows、UNIX、无平台）、`cobsql_cstart_cstop_by_platform`（interp）、`cobsql_cstop_kzt1742952534548`（`sql/cases.rs`，Java 也跑）。
- `==`（如 `csqlt==ora`）被拒绝：页面只在 UNIX 的 `cob` 命令行中出现它。
- 这个指令在解析源代码之前选择 Pro\*COBOL，和 `--sql oracle` 一样，CLI 和项目（`Project::settings_for`，桌面应用也用它，因为它的编辑器只显示保存后的文件；LSP 见下文）都是如此。END-C 与 ENDP 之间的选项成为 Pro\*COBOL 选项中最低的一层（qfm1742952511753）。测试 `cobsql_pre_scan_of_the_start`、`cobsql_chosen_before_parsing`、`cobsql_options_named_twice`、`cobsql_pre_scan_bytes_and_formats`、`cobsql_with_nopreprocess`（rules），`cobsql_chooses_pro_cobol`、`cobsql_conflicts`、`cobsql_in_free_format_by_directives`、`cobsql_of_unsaved_text`（project），`cobsql_chooses_pro_cobol`（CLI `tests/input.rs`），`cobsql_of_unsaved_text`（LSP `tests/server.rs`）。
  - 在哪里找：先找源代码外的指令（`--directives`、`cobol.dir`、项目的 `directives`），再找源代码开头的 `$SET` 行，与编译器的处理顺序相同（Visual COBOL 8.0 的 GUID-BC811861）。源代码外指令中的 SOURCEFORMAT 决定开头几行的读法，带 SOURCEFORMAT 的 `$SET` 决定后续行的读法；字面量中的 SOURCEFORMAT 不算。固定格式和可变格式中 `$` 在第 7 列（Visual COBOL 11.0 的 HHBUCHCOMP08）；自由格式只认第 1 列。列按字节计算，与 Micro Focus 相同，所以固定格式的文本在第 72 个字节处结束。
  - 在哪里停：遇到第一行既不是空行、注释，也不是 `$SET` 或 `$DISPLAY` 的行就停。所以程序中、副本中、`$IF` 或 `>>` 之后的 `$SET` 不会选择 Pro\*COBOL；这样的程序在检查其指令时被拒绝。
  - 拒绝的情况：`--sql` 指定了别的预编译器（`none` 也算）；项目中 `sql` 指定了 `none` 以外的预编译器，因为项目里 `none` 是默认值，提议生成的 `cobaltite.toml` 也会写上它。同一个 Pro\*COBOL 选项既在 END-C 与 ENDP 之间，又在 `--precompiler-option` 或 `precompiler-options` 中，因为没有页面说明哪个生效（DEFINE 可以两边都有，因为每个 DEFINE 都添加一个符号，Pro\*COBOL 26ai，14-14）。与这个指令一起出现的 NOPREPROCESS，无论在它之前还是之后：它不能写在 `$SET` 中（“$SET: No (with NOPREPROCESS)”，Visual COBOL 11.0 的 HRCDRHCDIR56，以及 Server Express 2.0 的 cyadir），而且没有页面说明在源代码外它对 PREPROCESS(cobsql) 起什么作用。在 CLI 中，给出的源代码有的带指令有的不带，或者传递的选项不同，因为预编译器对所有给出的源代码只选一次（项目按文件逐个选择）。
  - 项目给这样的文件的设置中，`refused` 里写明原因；用这些设置读文件时就以这个原因失败，CLI、LSP 和桌面应用都一样（`cobaltite_backend::session::options`）。
  - LSP 从编辑器中的文本取这个指令，而不是从保存后的文件（`Project::settings_of_text`），所以添加或删除的 `$SET P(cobsql)` 在保存之前就生效。测试 `cobsql_of_unsaved_text`（project、LSP）。
    - 它的各行按读取文件所用编码中的字节来读，所以列和保存后的文件一样按字节计算。这个编码是文件的 `[[override]]` 给出的编码（如果有），否则是项目的编码；保存后的文件以 UTF-8 字节顺序标记开头时为 UTF-8（GUID-8D8BB85B）。文本以 U+FEFF 开头而保存后的文件没有标记时，按文件的编码读取，和解析时一样。ISO-2022-JP 的编码取决于前面的转义序列，所以一行中已知的开头部分整体编码。跨第 72 和 73 列的汉字（ESC $ B 之后的两个 ASCII 字节）或转义序列，在保存后的文件和编辑器中都予以拒绝，和其他编码中跨这两列的字符一样（测试 `cobsql_pre_scan_in_iso_2022_jp_columns_72_and_73_hhbuchcomp08`，rules；`cobsql_of_unsaved_text`，project）。项目没有给出编码而 `COBALTITE_ENCODING` 指定的不是已知编码时，予以拒绝。
    - 由多个相同长度的编码表示的字符（Shift_JIS 中的 Ⅰ、≒、∵）按编码器给出的编码处理，这个编码解码后仍是该字符。
    - 不知道字节的字符（编辑器为不构成字符的字节显示的 U+FFFD、编码中没有的字符、各编码长度不同的字符）只在改变查找结果的地方被拒绝：固定格式和可变格式的第 1 到 6 列（因为这时不知道第 7 列在哪里），以及指令行直到行末的文本（固定格式到第 72 列）。在注释行中、第 72 列之后、结束查找的那一行中，或没有指令的文件中，则不算。
- 带这个指令的程序按 Pro\*COBOL 程序执行，带 END-C 与 ENDP 之间的选项，下面拒绝的除外：测试 `cobsql_without_binary_items_runs`（interp）和 `cobsql_runs_with_its_options`（CLI，针对描述文件：END_OF_FETCH=100 使无行时的 SQLCODE 为 100）和 `cobsql_end_of_fetch`（sql/cases.rs，所以 Java 也运行它并得到相同结果）。拒绝：任何节和副本中 USAGE 为 COMP、COMP-4 或 BINARY 的项（`cobsql_comp_items_refused`、`cobsql_items_in_copybooks`）；NOMAKESYN 和 KEEPCOMP（`cobsql_keepcomp_nomakesyn_still_refused`）；SQL 语句之外，对 SQLCA 或 ORACA 中含有二进制项的任何项（整个区域、SQLERRM）的字节使用（MOVE、DISPLAY、REDEFINES、引用修饰），以及任何 SQLDA；二进制字段按值读取可以；没有页面给出可代替使用的 COBSQL 用 COMP-5 SQLCA（`cobsql_sqlca_bytes_refused`）。原因见下一段。
- 检查解析后源程序的指令时，若解析前的查找没有找到 PREPROCESS(cobsql)（在副本中、`$IF` 或 `>>` 之后、程序第一行之后，或 `$` 不在第 7 列：手册写明“$ 字符必须写在第 7 列”，HHBUCHCOMP08；自由格式只认第 1 列），用它自己的理由拒绝，而不是笼统的理由（在程序内部，它已作为只能放在程序之前的指令被拒绝，HRCDRHCDIR56）。没有选择 Pro\*COBOL 时也拒绝。作为检查，解析后源程序给出的指令必须与解析前读到的一致；两边对 `$` 所在列用同一条规则（`cobsql::dollar_column`）。COBSQL 由程序第一行或源程序之外设定 (vpw1742952351254)。测试 `cobsql_found_late`（interp）和 `cobsql_chooses_pro_cobol`（CLI，副本）。
- 带这个指令的嵌套程序、类和方法被拒绝：COBSQL 不接受面向对象程序和嵌套程序（COBSQL (Known Issues)，qzy1742952329320；pda1742952467598）。测试 `cobsql_refused_programs`。
- 带这个指令时拒绝以下各项，各附页面（`crates/cobaltite-semantics/src/cobsql.rs`，测试 `cobsql_refused_items_and_lines`）：自由格式 (CSQL-F-047，zak1742952538582)；副本之外 Pro\*COBOL 8 及以后不接受的内容：指针项、88 级项、external-form 项、Local-Storage 节和 Thread-Local-Storage 节（usv1742952511467；只有 COPY 的副本例外，因为 Pro\*COBOL 会打开 EXEC SQL INCLUDE 的文件，测试 CLI 的 `cobsql_items_in_copybooks`）；Data Division 中以 `*>` 开头的注释和后面没有句号的 SQL 语句 (wsr1742952511382)；第 73-80 列有文字且后面没有句号的嵌入 SQL 语句，因为 Pro\*COBOL 会把下一行注释掉（CSQL-W-040，qzy1742952329320）。单独的 Pro\*COBOL 忽略第 73-80 列（“columns 73 through 80 are ignored”，Pro\*COBOL Programmer's Guide 8.0.5，3-2），所以最后这条只在 COBSQL 下成立。指令文件所在目录（当前目录，再是 COBOL 系统的目录）中有 `cobsql.dir` 时拒绝，因为这里不读它（vpw1742952351254，测试 `cobsql_dir`）。同一页面的“constants in a Value clause”页面没有解释；不可能指字面量，因为 Oracle 手册里的宿主变量都带 VALUE 字面量，所以副本之外 VALUE 子句中的常量名（78 级）和 78 级定义本身都被拒绝（[evidence.md](../../evidence/sql.md#mf-cobsql)，测试 `cobsql_constant_in_value_refused`）。
- 最后一个 COBSQLTYPE 的值不对时，给出 CSQL-I-003 的提示 (xqe1742952536056)，即 lint 规则 `SQL007`（`lint.sql.cobsql-type`，[lint.md](../../using/lint.md)）；ORA 和 ORA8 也会得到它，因为 COBSQLTYPE 的页面 (pbg1742952534367) 没有列出它们。测试 `cobsql_wrong_type_remark`。

<a id="cobsql-comp-items"></a>
COBSQL 下的二进制项：没有哪个页面把到 COMP-5 的转换写得足以实现，但所有页面都只涉及 USAGE 为 COMP、COMP-4 和 BINARY 的项。因此只拒绝含有这类项的程序，其余程序都当作普通 Pro\*COBOL 运行。被转换的项按机器字节序存放，所以程序在 REDEFINES、组移动和记录中看到的字节不同。检索记录见 [evidence.md](../../evidence/sql.md#cobsql-comp-items)。

- 各页面对转换范围说法不一：
  - Working-Storage 中所有 COMP 和 COMP-4 项（MAKESYN，fcx1742952535182，Visual COBOL 和 Enterprise Developer 3.0 至 12.0）；
  - “all variables (not just host variables) defined as COMP or COMP-4”，而同一页面写的默认值是 NOMAKESYN（Server Express 4.0 SP2，`dbcsql.htm`）；
  - DECLARE_SECTION=NO 时所有 COMP、BINARY 或 COMP-4 项（wsr1742952511382）；`comp5=yes` 时还有 BINARY 项（znh1742952511316）；
  - COMP-5=yes 时 “All COMP data items (if they are potential host variables)”（Pro\*COBOL Getting Started for Windows 10.2，A96113-04，2-2）。
- 字节不同的原因：“MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)”。因此需要编译器指令 `MAKESYN "COMP-5" = "COMP"`，用 COBSQL 时它“自动提供”（Pro\*COBOL Developer's Guide 26ai，G44201-03，F.1 和 F.1.2）。
- 不转换时（NOMAKESYN 或 KEEPCOMP），在 x86 上 COMP 宿主变量 “are incompatible with the native byte order expected by Oracle”（wsr1742952511382；vue1742952535100）。这类程序同样拒绝。
- SQLCA、ORACA 和 SQLDA 的副本文件含有 COMP 项（Server Express 4.0 SP2，`dbcsql.htm`）。按值读取其字段得到的值相同；使用其字节的程序也必须拒绝。
- 没有页面转换 COMP-5 或其他用法。END-C 与 ENDP 之间或 Pro\*COBOL 的 `pcbcfg.cfg` 中的 COMP5=YES 被接受，COMP5=NO 被拒绝，无论是否使用 COBSQL（[COMP5](../../using/input/procobol-options.md#procobol-comp5)）。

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
| `USAGE BIT` | – | ◐ ²³ | ✔ | ✔ | ✔ |

²⁰ 使用 `$SET P64` 或 `--directives P64` 时：`POINTER`、`PROCEDURE-POINTER` 和 `PROGRAM-POINTER` 占 8 字节（HRCDRHCDIR92；8.0 至 11.0 的 HRLHLHCLANU945），`OBJECT REFERENCE` 和 `INDEX` 仍为 4 字节（HRLHLHPDF40Q）。`P64` 设定 `RTNCODE-SIZE"8"`，即 8 字节的 `RETURN-CODE`：从级别 20 起只在 UNIX 上（HRCDRHCDIR5S），所以规则中有 `platform = "unix"` 时程序可以运行，在 Windows 上或没有 `platform` 时只有布局；级别 16 至 19 在任何平台上；级别 15 及以下只有布局。在 64 位 UNIX 上默认的是 `P64`（[证据](../../../evidence/micro-focus.md#mf-p64-default)）。所以 `platform = "unix"` 时也是如此；没有 `platform` 时，大小会显现的程序在运行前被拒绝：移动、显示或传递含有指针的组，以及把 `RETURN-CODE` 作为实参。传给 IBM MQ 的 `MQOPEN`、`MQPUT` 和 `MQPUT1` 的 MQOD 和 MQPMO 不需要平台。请设置 `platform`，需要 4 字节时也可设置 `NOP64`（[指南](../../using/directives.md#指针和-return-code-的大小)）。测试：`crates/cobaltite-interp/tests/micro_focus_p64.rs`、`crates/cobaltite-semantics/tests/model.rs` 中的 `micro_focus_64_bits` 和 `crates/cobaltite-rules/src/options.rs` 中的 `micro_focus_run_time_directives`。

²¹ 默认（`NOIBMCOMP`）时该子句仅起说明作用（HRLHLHPDF40N）；使用 `IBMCOMP` 时，`COMP` 和 `COMP-5` 按其大小对齐。页面没有给出填充的（`IBMCOMP` 下的指针、`INDEX`、`COMP-1`、`COMP-2`；`MFSYNC` 下不是 1、2、4 或 8 字节的项）为不确定，没有偏移。使用 `ACUSYNC` 时，二进制项按其字节数对齐到 2、4 或 8，组按其中最大的边界对齐，并填充到其倍数（GUID-363C40C7、BKRFRFDATAS046）；页面没有说明的由 `UDI081` 拒绝。`MFSYNC` 把 2、4、8 字节的 `COMP`、`COMP-X` 和 `COMP-5` 按其大小对齐，最多到它的值（HRCDRHCDIR83）。详情：[compatibility-notes.md](../compatibility-notes/README.md#note-21)。

²² 这类数据项被报告为不确定，且没有偏移量。

²³ 部分支持：Micro Focus 的 `USAGE BIT` 从级别 14 起有布局（某些表和 `ALIGNED` 除外），`run` 部分执行；`java` 和 `compile` 尚不执行。

- 同一层级的位数据项和位组（`GROUP-USAGE BIT`）逐位相连；其他数据项都从字节开始（HHPFCHPERF1K、HRLHLHPDF40V）。`SYNCHRONIZED` 不改变这一点。
- `1` 的 PICTURE 和位组最多 64 位（HRLHLHPDF40G、HRLHLHPDF40V）。
- 表：各次出现为整字节且从字节开始的，有位置。没有页面说明其他表的各次出现从哪里开始，所以默认拒绝，这些表、其后的数据项以及包含它们的组都没有位置（[UDT052](../../unspecified-behaviour.md#已登记的点)）。
- `ALIGNED`：Micro Focus 没有页面描述该子句。除非数据项没有它也是从字节开始的整字节，否则默认拒绝，在位组中也一样（[UDT054](../../unspecified-behaviour.md#已登记的点)）。
- 级别 14 之前的手册没有这两个子句：严格模式给出警告，长度未知。
- `run` 在以下各处执行位数据项和位组：
  - `VALUE` 和层级 88：布尔字面量（如 `B"1110"`）、带布尔字面量的 `ALL` 或 `ZERO`（HRLHLHPDF40G、HRLHLHPDF40R）；用 `SET` 把条件名设为 `TRUE`；
  - `MOVE`，包括 `CORRESPONDING`：在布尔项和字母数字项之间，以及到字母数字编辑项（HRLHLHPDFA02），从第一位开始（HHPTCHPTIP05），并补零（HRLHLHPDFA02），因此补在右边；字母数字项中有 `0` 和 `1` 以外的字符时，程序停止；
  - 关系条件，只有等于和不等于（HHPTCHPTIP05），与另一个位数据项、布尔字面量、`ZERO` 或带布尔字面量的 `ALL` 比较（HRLHLHPDF60A）；
  - `INITIALIZE`，包括 `REPLACING BOOLEAN`（HRLHLHPDF90B）；
  - `DISPLAY`，每一位显示一个字符 `0` 或 `1`（HRLHLHPDF80D）；
  - `COMPUTE`、比较和条件中带 `B-AND`、`B-OR`、`B-XOR`、`B-EXOR` 和 `B-NOT` 的布尔表达式（HRLHLHPDF809、HRLHLPDF603S002、HRLHLPDF603U007）；
  - 把一位的数据项或表达式作为条件，`1` 为真（HHPTCHPTIP05），以及主体和对象为布尔值的 `EVALUATE`，不带 `THRU`（HRLHLHPDF903）；
  - 在以上各处的 `BOOLEAN-OF-INTEGER`（HRLHLHPDF910），以及 `INTEGER-OF-BOOLEAN`（HRLHLHPDF911）。
- 没有页面说明、因此在程序执行之前拒绝的：比较中（[UDT055](../../unspecified-behaviour.md#已登记的点)）和布尔表达式中（[UDT070](../../unspecified-behaviour.md#已登记的点)）长度不同的操作数、0 的 `BOOLEAN-OF-INTEGER`（[UDT071](../../unspecified-behaviour.md#已登记的点)；数据项在其值为 0 时拒绝）、位数据项与字母数字组一起使用（[UDT056](../../unspecified-behaviour.md#已登记的点)）以及 `INIT-BY-TYPE`（[UDT057](../../unspecified-behaviour.md#已登记的点)）。
- 布尔数据项的已知问题（GUID-653C3E8B）不允许、因此拒绝的：引用修改、`JUSTIFIED` 和 `CHARSET"EBCDIC"`。
- 只有 `BINLIT` 能使 `b""` 字面量成为布尔值，`PICTURE 1` 的数据项会设置它（GUID-9B910ADC，[选项](options.md)）。默认时它们是数：`b"101"` 是 5。◐ 因为位数有影响的地方由 `UDI083` 拒绝。
- 用一个 `MOVE` 把位数据项同时移动到组和其他数据项会被拒绝，因为只有移动到其他数据项时才转换（HRLHLHPDFA02）。
- 尚不执行、在程序执行之前拒绝的：其他函数、`CALL` 及其他语句、`USAGE DISPLAY` 的 `PIC 1`，以及各次出现不从字节开始的表。
- `java` 和 `compile` 拒绝含有这类数据项的程序："… has USAGE BIT (HRLHLHPDF40Q)"。不含这类数据项的布尔表达式和那两个函数在那里也能执行。
- 测试：`crates/cobaltite-semantics/tests/model.rs` 的 `micro_focus_bit_items_hhpfchperf1k_hrlhlhpdf40v` 和 `crates/cobaltite-interp/tests/micro_focus_bits.rs`。依据：[micro-focus.md](../../evidence/micro-focus.md#mf-bit-items)。

### 与方言无关的内容

- 名称、控制流和数据使用对所有方言都会求出。
- 项目和桌面应用程序提供有记录布局的方言供选择，严格模式则提供所有方言和版本。

程序只按 IBM、Micro Focus、Hitachi COBOL2002、GnuCOBOL 或 COBOL 85 标准的规则执行，参见[下文](execution.md#执行程序)。对 Micro Focus，63 条规则中已知 60 条。依赖其余规则的程序会被拒绝（报错），规则文件可以[补充这些规则](../../execution/semantic-rules.md#运行时规则)。Hitachi COBOL2002 有[运行时规则](../../execution/semantic-rules.md#hitachi-cobol2002)中的规则，规则没有值时按名称拒绝；带文件的程序在文件规则有值之前被拒绝。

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

`CALL 'SUB' USING NULL` 在 GnuCOBOL 接受它的地方传递空地址，在其他地方被拒绝，因为手册不允许在那里写 `NULL`，或者没有说明它传递什么。Pro\*COBOL 用它表示 `SQLROWIDGET` 的默认运行时上下文，并为不允许它的编译器给出以 `BY VALUE` 传递 `S9(9) COMP VALUE 0` 数据项的写法（G 10.2，4-27；[input.md](../../using/input/sql.md#sqlrowidget)）。测试：crates/cobaltite-interp/tests/pointers.rs 中的 `null_as_an_argument_of_call`（覆盖除日立外的每一行，日立由 `constants_of_hitachi_call_25_4_5` 覆盖），以及 `sqlrowidget_in_the_default_context_of_pro_cobol`。规则是 `calls.null-arguments`。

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

日立 COBOL2002 在 `BY CONTENT` 和 `BY VALUE` 中接受常量，在 `BY REFERENCE` 中不接受。Cobaltite 按手册检查它们，并按下表传递。日立的程序按已有值的规则执行；带文件的程序在文件规则有值之前被拒绝。`NULL BY VALUE` 仍不执行，因为日立没有 `run.by-value` 的规则。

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
- 標準仕様編 的 CALL 语句（10.8.4）仍然无法获得；25.4.5 已说明有哪些常量，因此常量方面不再需要它。搜索记录：[evidence.md](../../evidence/README.md#hitachi-call-constants)。

### Micro Focus 的以 null 结尾的字面量

`Z"…"` 是字符之后带一个 null 字节 `X"00"` 的字母数字字面量，`LENGTH OF` 把它计算在内："a nonnumeric literal can be null-terminated (i.e. have a null byte x"00" at the end of the lietral) by expressing it as: Z"string""（Server Express 5.1、Net Express 5.0 WS3 和 6.0 的 lhclan；HRLHLHCLANU014F001）。较早的 Language Reference 没有这句话，但 Server Express 2.0 和 4.0 SP2 的手册使用这种字面量（prenvi，其中 C 的 `strlen` 量出的 `z"Hello world"` 长度不含 null；以及 opfwcm），因此从级别 11 起接受；级别 10 的 Object COBOL 4.1 中没有，级别 11 以下严格模式会报告（解析器和解释器的测试 `null_terminated_literals`，以及 `oo-components-mf` 编译后和在 Java 中）。其他方言拒绝。

`PROGRAM-ID. z"SUB".` 和 `ENTRY z"E1"` 给出名称 SUB 和 E1，`CALL z"SUB"` 调用 SUB：null 不是名称的一部分。控制字面量和十六进制字面量（如 `c"SUB"` 和 `x"535542"`）以同样的方式命名程序（HRLHLHPDFX02、HRLHLHPDF902）。名称中有控制字符（如 `c"SUB\n"`）时拒绝，字面量中没有名称的字符（如 `x"00"`）时也拒绝。

### Micro Focus 中没有字符的字面量

没有字符的字母数字字面量（`""` 或控制字面量 `c""`）是一个空格，在可以写这种字面量的任何地方都是如此："Nonnumeric literal has length of zero. One SPACE assumed"（消息 1010，Server Express 4.0 SP2 的 `emsynt`；Visual COBOL 12.0 的 COBCH1010，qbf1742953214218，和 COBCH1178，son1742953227627）。`check` 和 `lint` 会警告（`DAT013`）。`G""` 和 `N""` 尚不接受。其他方言拒绝 `""`。

### Micro Focus 的控制字面量

`C"…"` 或 `c'…'` 是字母数字字面量，其中反斜杠和它后面的字符合为一个字符，从 Visual COBOL 和 Enterprise Developer 12.0 起有（8kfo6_Dgq24rHRNIhKKfRg）；低于 12.0 时严格模式会报告。凡是可以写字母数字字面量的地方，`run`、编译的程序和 Java 都接受它。

| 写法 | 字节 | 写法 | 字节 |
| --- | --- | --- | --- |
| `\'` | `X"27"` | `\b` | `X"08"` |
| `\"` | `X"22"` | `\f` | `X"0C"` |
| `\\` | `X"5C"` | `\n` | `X"0A"` |
| `\0` | `X"00"` | `\r` | `X"0D"` |
| `\a` | `X"07"` | `\t` | `X"09"` |
| | | `\v` | `X"0B"` |

- `LENGTH OF c"\n"` 为 1。
- 拒绝：反斜杠后的其他任何字符，包括 `\N`，因为转义序列区分大小写；`CHARSET"EBCDIC"` 下的转义序列，因为该页给出的是 ASCII 代码（`UDT062`）。
- 没有 `C` 的字面量中，反斜杠就是它本身。
- 测试：解析器和解释器的 `control_literals_8kfo6_dgq24rhrnihkkfrg`、`control_literals_refused_8kfo6_dgq24rhrnihkkfrg`，以及编译的 `literals-mf`。

### 位数为奇数的字符十六进制字面量

对 Micro Focus，`X"0"` 就是 `X"00"`，`X"142"` 就是 `X"0142"`："the number of hexadecimal digits may be odd"（HRLHLHCLANU014F001；Object COBOL 4.1 起的 lrclan），并在前面补一个零（消息 1080，Server Express 4.0 SP2 的 emsynt）。`check` 和 `lint` 用 [`DAT012`](../../using/lint.md) 提示。

- 在 `DIALECT"ACU"` 或 `ACU` 下，零补在后面：`X"414"` 是 `X"4140"`（BKRFRFSTRCRF2.1.2.2）。
- 其他方言拒绝这种字面量。
- 测试：`odd_hexadecimal_literals_hrlhlhclanu014f001`、`odd_hexadecimal_literals_with_acu_bkrfrfstrcrf2_1_2_2`。

### Micro Focus 的带空格的 `< >` 和八进制字面量

- `IF A < > B` 就是 `IF A <> B`，`FS_STATUS` 的示例就是这样写的（Object COBOL 4.1.20 的 fhfsha；测试 `not_equal_with_a_space_fhfsha`）。对其他方言这是错误。
- `o"52"` 被拒绝（`UDT064`）：只有关于托管 COBOL 的页面有它（[检索记录](../../../evidence/micro-focus.md#mf-octal-literals)）。`h"2a"` 是同一个数。

### Micro Focus 的十六进制数值字面量

`H"nn"` 是一个数，其值为十六进制数字的二进制值："hexadecimal binary values can be attributed to numeric literals by expressing literals as: H"nn" ... nn can be repeated up to 8 times, but the number of hexadecimal digits must be even"（Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的 HRLHLHCLANU014F002；Object COBOL 4.1 至 Net Express 6.0 的 lrclan）。因此 `COMP-5` 项的 `VALUE H"8AE9"` 是 35561；接受 2 至 16 个数字，且个数为偶数，其他的会带页面拒绝。级别 10 之前的手册没有它（MPE/iX 5.0 上的 COBOL for UNIX、DG/UX 的 cobol-4.0.5、Level II COBOL），因此级别 10 以下严格模式会报告。页面没有说明 `DISPLAY` 显示什么，因此拒绝。在 `ACU` 下，`H"…"` 与 `X"…"` 一样是字符字面量（BKRFRFSTRCRF2.1.2.2），保持不变（解析器和解释器的测试 `hexadecimal_numeric_literals`，以及 `acu_extensions`）。

`COMP-5` 和 `COMP-X` 上的 `VALUE` 可以超过 PICTURE 中 9 的个数，直到字节能容纳的值：`PIC 9(4) COMP-5 VALUE H"8AE9"` 可以运行，值为 35561。

- “The value that can be stored is limited to the largest binary number for which the allocated storage has space”，且 TRUNC 不适用（HRLHLHCLANU943）；VALUE 在“the range of values indicated by the PICTURE clause or the USAGE clause”之内（HRLHLHPDF40R）。
- 拒绝：超出字节数的值（`PIC S9(4) COMP-5 VALUE H"8AE9"`）、没有 S 时的负值、会丢掉非零小数位的值。
- `COMP`、`BINARY`、`COMP-3` 和 `DISPLAY` 保持 PICTURE 的限制。
- 细节和测试：[semantic-rules.md](../../execution/semantic-rules.md)（`comp-5 = "wraps"`）；检索记录见 [evidence.md](../../evidence/micro-focus.md#mf-comp5-value-storage)。

#### Micro Focus 的 19 到 38 位二进制项

19 到 38 位数字的 `COMP`、`BINARY`、`COMP-5` 和 `COMP-X`，以及 `COMP-5` 和 `COMP-X` 的 `X(9)` 到 `X(16)`，占 8 到 16 字节（HRLHLHCLANU935、HRLHLHCLANU943）。布局、`run`、编译的程序和 Java 都支持。

| 版本 | 支持 | 页面 |
| --- | --- | --- |
| Object COBOL 4.1 及以前 | ✘ 拒绝：最多 18 位 | 没有更多位数的说明 |
| Net Express 3.0 到 5.1、Server Express 2.0 到 5.1，以及 2.1 到 2.2 Update 1 | ✔ 需要在源程序之外给出 `INTLEVEL"4"` 或更高的值，或者给出 `P64`，否则拒绝 | HRLHLHCLANU943、HRCDRHCDIR3T |
| 2.2 Update 2、2.3 及其更新 | ✔ 不需要指令 | HRCDRHCDIR3T、HRLHLHPDF40G |
| 3.0 | ✔ 不需要指令：那里的 INTLEVEL 不供用户使用，也没有列出值，尽管 HRLHLHCLANU943 仍写有 `INTLEVEL(4)` | HRCDRHCDIR3T、HRLHLHPDF40G |
| 4.0 及以后 | ✔ 不需要指令 | HRLHLHCLANU943、HRLHLHPDF40Q |

在 Net Express、Server Express 和 3.0 到 7.0，`layout` 和 `run` 与对所有数据项一样，要求先给出 `--rules`（[dialect-versions.md](../dialect-versions.md)）。

- 字节数：有符号时 19-21 位占 9，22-23 位占 10，24-26 位占 11，27-28 位占 12，29-31 位占 13，32-33 位占 14，34-35 位占 15，36-38 位占 16；无符号时 19 位占 8，20-21 位占 9，22-24 位占 10，25-26 位占 11，27-28 位占 12，29-31 位占 13，32-33 位占 14，34-36 位占 15，37-38 位占 16。使用 `IBMCOMP` 时 `COMP` 和 `COMP-5` 占 16 字节，但无符号的 19 位占 8 字节。
- `COMP` 和 `COMP-X` 先存最高字节，`COMP-5` 按机器的字节序。`COMP` 按图形截断；`COMP-5` 和 `COMP-X` 容纳其字节所能容纳的值，9 的个数决定 `ON SIZE ERROR`。
- 值的位数多于 9 的个数时，传送到字符项或与字符比较会在该语句处拒绝（[UAR013](../../unspecified-behaviour.md#已登记的点)），因为没有页面说明取哪些位。
- `DISPLAY` 显示 `COMP-X` 与 `COMP-5` 相同，比其 PICTURE 多一位；带符号的被拒绝，因为页面不允许（HRLHLHCLANU943）。
- 拒绝：读取无符号 16 字节中 2 ** 127 及以上的值；`IBMCOMP` 下超过 8 字节的 `SYNCHRONIZED`（UDT051）；`BY VALUE`；Pro*COBOL（10.2，4-5）、OpenESQL（BKDBDBDTYPS008）以及没有两者的选项时任何 `EXEC SQL`（Db2：SC27-8845-02，第 328 页）的宿主变量；`EXEC CICS` 命令的数字中超过 8 字节的值，由字面量构成时在运行之前拒绝。
- 测试：`micro_focus_binary_sizes`、`micro_focus_long_binaries_by_level_hrlhlhclanu943` 和 `micro_focus_long_binaries_hrlhlhclanu935_hrlhlhclanu943`（布局），`binaries_of_19_to_38_digits_hrlhlhclanu935_hrlhlhclanu943`（运行和 Java），`binary-38-digits-mf`（编译），`binary_items_of_more_than_8_bytes_refused_by_open_esql_bkdbdbdtyps008`（OpenESQL），`numbers_in_items_of_more_than_8_bytes_hrlhlhclanu943` 和 `literals_of_more_than_8_bytes_are_refused_before_the_run_hrlhlhclanu943`（CICS），`binary_items_of_more_than_8_bytes_refused_without_a_precompiler_sc27_8845_p328`（没有预编译器、HiRDB）。

#### Micro Focus 的带符号的零、未使用的半字节以及 MOVE 中的二进制类型

| 内容 | 支持情况 | 页面 |
| --- | --- | --- |
| `MOVE` 或算术语句把负数截成零时的符号 | ✔ 所有版本都保留 | HRLHLHDPF60RS005、`orj1742953047960`（12.0） |
| 把这样的零 `MOVE` 到带符号的数字项 | ✔ 带着符号 | HRLHLHPDFA02 |
| 把这样的零 `MOVE` 到显示符号的编辑项，或从这种项 `MOVE` 出来 | ◐ 在该语句处拒绝，或取不带符号的零：[UAR022](../../unspecified-behaviour.md#已登记的点) | 没有说明 |
| 未使用的半字节不为零的 `COMP-3` 或 `COMP-6`（[其他编译器](execution.md#压缩数字中未使用的半字节)） | ◐ 在该语句处拒绝，或忽略该半字节：[UAR020](../../unspecified-behaviour.md#已登记的点) | HRLHLHCLANU942、HRLHLHDPF60RU033 |
| `PIC X(8)` 的 `COMP-X` 和 `COMP-5` 作为字符，3.0 及以前 | ✔ 18 位 | HRLHLHPDF40Q |
| 同上，从 4.0 起 | ◐ 在运行之前拒绝，或取 18 位：[UAR021](../../unspecified-behaviour.md#已登记的点) | HRLHLHPDF40Q 列出 18 和 19 |
| 把 `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG` 和 `BINARY-DOUBLE` 传送到字符项或组项 | ✔ 按页面拒绝 | HRLHLHPDFA02、`ipv1742952255825`（12.0） |

测试：`arithmetic_cases`（NUM-103、NUM-370 到 NUM-383）、`binary_types_are_only_moved_to_numbers_hrlhlhpdfa02`、`eight_bytes_by_version_hrlhlhpdf40q`。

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

### Micro Focus 中没有语句的 ELSE 和 WHEN OTHER，以及代替 THAN 的 THEN

Micro Focus 中没有语句的 `ELSE` 或 `WHEN OTHER` 当作 `CONTINUE`，位于 `END-IF`、`END-EVALUATE` 或句号之前。语法图在那里总有语句（HRLHLHPDF90A），但编译器假定为 `CONTINUE`。

- 消息 COBCH1113，“无条件语句缺失 - 假定为 CONTINUE”（Enterprise Developer 2.3 和 11.0 的 HRERRHSERRN6）。
- 测试：解释器和 Java 的 `empty_else_and_when_other_and_then_for_than_hrerrhserrn6_hrlhlhpdf60a`。

代替 `THAN` 的 `THEN`（`GREATER THEN`、`LESS THEN`）就是 `THAN`。

- “THEN may be used instead of THAN”（Enterprise Developer 2.3 Update 2 和 11.0 的 HRLHLHPDF60A）。
- 编译器以消息 COBCH0676“THEN used instead of THAN”指出它（2.3 和 11.0 的 HRERRHSERRHC）；`FLAG` 报告它，见 [options.md](options.md)。

### Micro Focus 的 PERFORM、缩写条件和 SET TO TRUE

有三条规则与其他编译器不同。

- 每个 `PERFORM` 都保持活动，直到控制作为最内层的一个到达其范围的末尾（HRLHLHPDFB01）。
  - 过程可以直接或通过其他过程执行自身。`TIMES` 对每次 `PERFORM` 有自己的计数。
  - 用 `GO TO` 离开范围后，该 `PERFORM` 仍然活动，再次执行它时也一样。控制以后到达那个末尾时，会回到第一个之后；在此之前，外层 `PERFORM` 的末尾不被识别。
  - 活动的达到 10,000,000 个时，运行以错误 154 的文字结束。手册没有给出机器代码的数目。在 Java 中数目取决于栈的大小（512 MB）：栈满时，运行以同一错误的文字结束。
- 缩写条件中的 `NOT` 只在 `GREATER`、`>`、`LESS`、`<`、`EQUAL` 和 `=` 之前是运算符的一部分。在其他运算符（如 `>=` 和 `<>`）之前，它只否定那一个关系，下一个宾语沿用不带它的运算符（HRLHLHPDF60Q）：`A = 9 OR NOT >= 5 OR 3` 即 `A = 9 OR NOT (A >= 5) OR A >= 3`。IBM 也是如此；对 RM/COBOL 和 GnuCOBOL，它是每个运算符的一部分。
- 级别 88 的 `VALUE 1 -1` 在每种方言中都是两个字面量：运算符前后都要有空格（HRLHLPDF603S001）。`VALUE 1 - 1` 是表达式，级别 88 不能使用它（HRLHLHPDF40R）；`run`、`compile` 和 `java` 拒绝它。
- Micro Focus 的 `78 K VALUE 10 -1` 因同样的原因被拒绝；`10 - 1` 是 9。GnuCOBOL 把符号当作运算符，所以两者都是 9。如何修改：[用户指南](../../using/value.md)。
- 数据项的 `VALUE 1 1` 在每种方言中都被拒绝：它的格式只有一个字面量（HRLHLHPDF40R；SC27-8713-03，第 245 页；X3.23-1985，VI-48；RM/COBOL Language Reference 12，PDF 第 162 页）。尚未支持：GnuCOBOL 接受的表的 `VALUES ARE` 列表，以及 BS2000 COBOL 的形式。
- 在每种方言中，后面有空格的逗号都结束 `PICTURE`：`PIC 99, VALUE 5` 是数字（HRLHLHCLANU904；Enterprise COBOL 6.4 Language Reference，第 50 页；X3.23-1985，4.2.1；RM/COBOL Language Reference 12，第 6 和 27 页）。GnuCOBOL 最多去掉两个逗号（cobc 3.2，实测）。有什么变化：[用户指南](../../using/other-results.md#picture-后面的逗号)。
  - `PIC 99, .`，即描述项的句点之前有空格：在 IBM 方言下逗号属于该项（第 794 页）。在 ISO 2002 及以后和 Hitachi 方言下默认拒绝（[UDT076](../../unspecified-behaviour.md#已登记的点)）。
  - 尚未支持：`REPLACE` 和 `COPY … REPLACING` 的伪文本末尾的逗号。它会丢失。
- `BLANK WHEN ZERO` 只能用于不带 `S` 的数字基本项或不带 `*` 的数字编辑基本项，而且 `USAGE` 必须是 `DISPLAY`（IBM 也可以是 `NATIONAL`）。Micro Focus 在 `BWZSTAR` 下接受 `*`。除 `*` 以外的其他情况，以及 `S` 与 `9`、`V`、`P` 以外的符号同用的图像，在每种方言中都在运行之前被拒绝，数据项、报表和屏幕都一样（HRLHLHPDF404、HRLHLHPDF40G、HRLHLHPDF40Q；SC27-8713-03，第 195 和 218 页；X3.23-1985，VI-22 和 VI-30；RM/COBOL Language Reference 12，第 117 和 125 页；cobc 3.2，实测）。`ISO:1985` 下的 `S` 是 [UDT072](../../unspecified-behaviour.md#已登记的点)。如何修改：[用户指南](../../using/numbers.md#带符号或带-usage-的-blank-when-zero)。
  - Micro Focus 屏幕节的组项可以有该子句：它对组中的数字项有效（HRLHLHPDF501；[屏幕](screens.md#micro-focus-的屏幕)）。
  - 尚未拒绝：Micro Focus 以外的方言中与 `*` 同用的该子句，如 `PIC **9`。程序能运行，该项为零时显示为空白。
  - 尚未支持：RM/COBOL 的编译选项 S；GnuCOBOL 中显示数字而没有 `PICTURE` 的屏幕项上的该子句。
- Micro Focus 的 `CONSTANT`、`REDEFINES`、`VALUE`、`EXTERNAL` 和级别 78，凡页面禁止之处，所有版本都在运行之前拒绝，`check` 也会报告。应该怎么做：[用户指南](../../using/data-descriptions.md)。
  - `CONSTANT` 用于 `WORKING-STORAGE` 和 `LINKAGE SECTION` 中级别 01 的项，不能与 `COMP-1`、`COMP-2`、`PIC 1`、指针、`REDEFINES`、`EXTERNAL-FORM`、索引名或 `THREAD-LOCAL` 同用，并且要有 `VALUE`（GUID-7F6B6B3B）。任何语句都不能把它作为可能改变的操作数（bfc1742953038379）；基本 `TYPEDEF` 带有该子句时，使用该类型的项也是这样的常量（HRLHLHPDF40Q）。
  - `REDEFINES` 与其对象之间不能有自带存储的描述项（HRLHLHPDF40K）。
  - 重定义另一个项的项及其中的项都不能有 `VALUE`，条件名可以有（HRLHLHPDF40K、HRLHLHPDF40R）。
  - 带 `VALUE` 的组项中，任何项都不能再有 `VALUE`，条件名可以有（HRLHLHPDF40R）。以下情况页面也禁止，但不拒绝：组项带 `VALUE`，而其中的项不是 `DISPLAY`，或带 `JUSTIFIED` 或 `SYNCHRONIZED`。如该页所述，这个值的字节填满整个组项。
  - `EXTERNAL` 记录和 `EXTERNAL` 文件的记录都不能有 `VALUE`，条件名可以有（HRLHLHPDF409、HRLHLHPDF40D）。
  - `EXTERNAL` 只用于文件，以及 `WORKING-STORAGE SECTION` 中级别 01、有名字、不带 `REDEFINES` 和 `THREAD-LOCAL` 的项（HRLHLHPDF402、HRLHLHPDF409、HRLHLHPDF306、HRLHLHPDF304）。尚未拒绝：带 `EXTERNAL` 或 `GLOBAL` 的文件的无名记录，以及类的实例数据的 `EXTERNAL`。
  - 级别 78 中的 `LENGTH OF` 和 `SIZE OF` 只能取已由后面的项结束的组项，以及在前面描述过的项（HRLHLHPDF40R）。常量必须先描述后使用（HRLHLHCLANU014F005）。
  - 没有页面能够决定，因此默认拒绝：[UDT073、UDT074、UDT075 和 UDT077](../../unspecified-behaviour.md#已登记的点)。
  - 尚未拒绝：带 `REENTRANT"2"` 的 `CONSTANT`。组的 `INITIALIZE` 不改变类型带 `CONSTANT` 的项（HRLHLHPDF90B）。从级别 21 起 `01 CONSTANT` 是没有名字的项，因为该词是保留字（fac1742952204520）：使用其名字的语句被拒绝，`REMOVE"CONSTANT"` 使它成为名字。
  - 没有页面能够决定或位置未知，因此改变时没有消息：通过指针改变的常量，或由以 `BY REFERENCE` 得到它的程序或方法改变的常量；以及类型带 `CONSTANT` 的项，当它位于 `READ` 填充的记录中，或通过文件的另一条记录、通过一部分 `V(1:n)`、通过表中的重定义、通过其组的地址改变时。
- `SET` 条件名 `TO TRUE` 按 `VALUE` 的规则放置字面量，`TO FALSE` 则放置 `FALSE` 短语的字面量（HRLHLHPDFC03、HRLHLHPDF40R）：在 `JUSTIFIED` 项中从左边开始，在编辑项中不编辑，数字字面量除外。IBM 和 RM/COBOL 也是如此；GnuCOBOL 传送它。
  - 单词 `ZERO` 的 `VALUE` 在编辑项中得到零，`SET` 也一样：`PIC ZZ9` 中是 `000`，而 0 得到 `  0`。这是我们对 HRLHLHPDF40R 和 HRLHLHPDFA02 的解读（[证据](../../../evidence/micro-focus.md#mf-value-zero-edited)）。
  - 没有 `FALSE` 短语的 `TO FALSE` 被拒绝（HRLHLHPDFC03）。
  - 默认拒绝：对带 `BLANK WHEN ZERO` 的项使用数字字面量 0（[UDT061](../../unspecified-behaviour.md#已登记的点)）。
- `NUMERIC` 检查二进制项、压缩项和 `DISPLAY` 项，但不检查字母项；`CLASS` 子句中的名称不用于数字项（HRLHLHPDF60H）。
  - 二进制项只要其值在 `PICTURE` 的范围内就是数字；值超出范围时运行停止（[UDT068](../../unspecified-behaviour.md#已登记的点)）。
- `WHEN` 之后的类条件可以不带操作数：`WHEN NUMERIC`、`WHEN NOT HEX`、`WHEN IS ALPHABETIC`（HRLHLHPDF903）。
- `SET` 条件名 `TO FALSE` 放置 `VALUE` 子句中 `FALSE` 短语的字面量，方式与 `TO TRUE` 放置第一个字面量相同；没有该短语时拒绝（HRLHLHPDFC03）。IBM 和 RM/COBOL 也是如此（RM Language Reference Manual 第二版，pp. 406、408）。

尚未实现：

- 页面允许，但 `run`、`compile` 和 `java` 都拒绝：在一个 `WHEN` 中，把不带操作数的类与其他条件组合，如 `WHEN NUMERIC OR = SPACES`（HRLHLHPDF903）；对函数的类条件，如 `IF FUNCTION TRIM(X) NUMERIC`（HRLHLHPDF60H）；以及 `IF` 和 `WHEN` 之后的类 `DBCS`、`KANJI` 和 `JAPANESE`（HRLHLHDBCS0ZU903）。
- 只有 `java` 拒绝：有 `DECLARATIVES`、`ENTRY` 或带参数的节的程序中 `"MF"` 以外的 `PERFORM-TYPE`，以及使用它时，在包含自己的 `PERFORM` 之后才返回的 `PERFORM`（HRCDRHCDIR53）。

### Micro Focus 的数据描述

`check`、`run`、编译后的程序和 Java 都接受以下写法：

| 写法 | 版本 | 页面 |
| --- | --- | --- |
| 78 层中对限定名或表元素（`T(2)`）使用 `LENGTH OF`、`SIZE OF` 和 `START OF` | 有该操作数的版本 | HRLHLHPDF40R |
| 78 层中对浮点字面量使用 `LENGTH OF` | 从级别 20 起 | HRLHLHPDF40R |
| 省略 `PICTURE`，`VALUE` 为文本 | 从级别 12 起 | HRLHLHPDF402 |
| `COMP` 或 `COMP-3` 组中的字母数字或编辑型数据项 | 全部 | HRLHLHPDF40Q |
| `FLOAT-SHORT` 和 `FLOAT-LONG`，与 `COMP-1` 和 `COMP-2` 相同 | 有这些词的版本 | HRLHLHPDF40Q |
| `COMP-1` 或 `COMP-2` 数据项的 88 层，使用浮点字面量；对它做测试就是与这种数据项比较，默认拒绝（`UAR001`） | 全部 | HRLHLHPDF40R |
| 对另一个 66 层使用 `RENAMES` | Server Express 从 2.2 起（其手册从 2.0.11 SP1 起允许，2.0 禁止），以及从级别 12 起的所有版本 | HRLHLHPDF40L |
| 用 `FROM` 和 `TO` 给表的元素指定 `VALUE` | 从级别 12 起 | HRLHLHPDF40R |
| 程序中的 `THREAD-LOCAL-STORAGE SECTION`，与 `WORKING-STORAGE` 相同；方法中的尚不支持，在运行之前拒绝 | 有该节的版本 | HRLHLHPDF304 |

外部浮点数据项（`PIC +9.9(3)E+99`，1 到 16 位数字，实际或假定小数点）在 Micro Focus 下由 `check`、`run`、编译后的程序和 Java 接受：大小（HRLHLHPDF40G），形式为外部形式的文本字面量作 `VALUE`（HRLHLHPDF40R），与数字、数字编辑项、`COMP-1`、`COMP-2` 和其他外部浮点数据项之间的精确 `MOVE`（HRLHLHPDFA02、HRLHLHCLANU036），组移动按字符，`DISPLAY` 显示存储的字节，引用修改按字母数字项处理（HRLHLHCLANU045F005），以及 `CALL` 的 `BY REFERENCE` 和 `BY CONTENT`。`JUSTIFIED` 被拒绝（HRLHLHPDF40B、HRLHLHPDF40G）。在 Micro Focus 下，带 `DECIMAL-POINT IS COMMA` 的程序中，带实际小数点的外部浮点数据项在运行前被拒绝，假定小数点（`V`）可以运行；算术之外取数值的语句（`PERFORM n TIMES`、`GO TO ... DEPENDING ON`、`SET ... UP BY`、`ADVANCING`、指针 `UP BY`、`ALLOCATE` 的大小、`LINAGE`）以不支持该 PICTURE 的消息拒绝。尚不支持：零，会被截断或舍入的末位，`COMP-1` 与 `COMP-2` 给出不同数字的等价内部值，超出 ±99 的指数，以及不符合 PICTURE 形式的字节（在 `MOVE` 运行时拒绝）；不是精确外部文本的 `VALUE`；外部浮点与字母数字或字母数字编辑数据之间的基本 `MOVE`（HRLHLHPDFA02）；算术、比较、`EVALUATE`、测试 88 层、类条件（HRLHLHPDF60H）、`INSPECT`、`SORT` 或 `MERGE` 的键、`INITIALIZE`、`ACCEPT`、`STRING`、`UNSTRING`、`SEARCH`、`CALL BY VALUE`、内部函数、JSON 和 XML、`EXEC SQL` 宿主变量、屏幕和报表数据项。IBM 和 GnuCOBOL 仍拒绝该 PICTURE。

程序的 `PIC X` 形参带 `ANY LENGTH` 时，`run` 和编译后的程序支持它，Java 不支持：内部程序从 2.1 到 4.0，最外层程序从 5.0 起（HRLHLHPDF403；Net Express 4.0 的 lrpdf4；[说明](../../using/any-length.md)）。

### Micro Focus 的程序结构

`check`、`run`、编译后的程序和 Java 都接受以下写法：

- 文件中的第一个程序没有标识部或 `PROGRAM-ID`：程序名就是文件名（HRLHLHPDFX01），使用 `CASE` 时大小写与文件名一致（HRCDRHCDIR1R）。后面的程序这样写会被拒绝。
- 没有过程部的程序，它什么都不做（HRLHLHPDF601）。只有句子、没有过程部标题的程序还不能执行，会被拒绝。写在程序或类的头之前的部会自成一个这样的无名程序，因此在启动运行的源程序中被拒绝，在其他源程序中给出警告，如果它吞没了 `PROGRAM-ID` 则同样被拒绝（HRLHLHPDF101，[什么都不执行的源程序](../../using/source-units.md)）。
- 固定格式和可变格式中，写在程序名之后同一行或下一行 B 区的头（HRLHLHCPRO01U984 到 U986），所有方言都是如此。使用 `PROGID-COMMENT` 时它是注释（HRCDRHCDIR94）。`AUTHOR` 等段的注释项中的头会被报告；其后 A 区的其他文本被拒绝（HRLHLHPDFX01），但使用 `OSVS` 和 `DOSVS` 时除外（[指南](../../using/source-units.md#a-header-behind-the-program-name-or-in-a-comment)）。
- 在标识部之前或紧接在 `PROGRAM-ID` 之前、文本不在的 `COPY`：它后面的程序是一个程序，以该 `PROGRAM-ID` 为名；没有 `PROGRAM-ID` 时以文件名为名；`check` 和 `lint` 只报告副本没有被读取（HHCLCHCALL17）。原型（`IS EXTERNAL`、`IS PROTOTYPE`），或位于另一个部之后的 `PROGRAM-ID`，保持原来的结果。
- 内部函数前不写 `FUNCTION`，条件是 `REPOSITORY` 段以 `INTRINSIC` 列出该函数，或写有 `FUNCTION ALL INTRINSIC`（HRLHLHPDF206），从 Net Express 3.1 和 Server Express 2.0 起。程序自己的名称与所设版本的函数同名时会被拒绝。
- `CURSOR IS` 和 `CRT STATUS IS` 中的限定名（HRLHLHPDF205）。

用户函数见[单独的一页](../../using/functions.md)。`CHAIN` 和 `CHAINING` 可在 Micro Focus 的 `cobaltite run` 和编译程序中运行（CHAIN USING 只接受 BY REFERENCE 的标识符）；Java、USING 的其他形式和[文件名](../../using/calls.md#chain-语句)尚未支持。尚不支持：使用 text-name 的 `EXEC`。

### Micro Focus 中 77 级的 TYPEDEF

在 Micro Focus 的所有版本中，77 级基本项上的 `TYPEDEF` 与 01 级一样被 `check`、`run` 和 Java 接受；02 至 49 级上的则被拒绝（`check.types.typedef-level`）。

- 语法规则只允许 01 级（2.1 至 11.0 的 HRLHLHPDF40P，以及直到 COBOL 3.2 的语言参考手册）。
- 调用原型的示例把 C 的基本类型声明为“将所有 C 基本数据类型映射到 COBOL typedef 的 77 级项”（HRLHLHEXAM02 和 HRLHLHEXAM01 的 `sample.cpy`、Server Express 4.0 SP2 的 lhexam02、COBOL 3.2 的 Additional Topics），h2cpy 也生成 77 级的 typedef（prh2cp）。
- 没有任何 COBCH 消息把 `TYPEDEF` 与级别联系起来，因此按示例处理（PM 裁定）。检索记录：[证据](../../evidence/README.md#mf-typedef-level-77)。
- 测试：`cobaltite-semantics` 的 `micro_focus_typedef_at_level_77_hrlhlhexam02`（原样的 `sample.cpy`），解释器和 Java 的 `typedef_at_level_77_hrlhlhexam02`。

### 编译器库的例程

**对 Cobaltite 没有的库例程的 `CALL` 在第一条语句之前列出，运行到达它时在那里结束，有 `ON EXCEPTION` 时也是如此。** 应该做什么：[编译器库的例程](../../using/library-routines.md)。

| 方言 | 列表 | `run`、编译、Java | `check`、`lint`、图 |
| --- | --- | --- | --- |
| Micro Focus | Enterprise Developer 11.0、Visual COBOL 11.0 和 Object COBOL 4.1 手册以及少数更早手册中的名字和编号，适用于所有版本 | ◐ 执行其中 28 个，[见下文](#执行的-micro-focus-例程)；`X"AF"`（HRCLRHCALL6W）的部分功能会执行；其余列出但不执行 | ✔ |
| GnuCOBOL | 3.2 的 `cobc --list-system`，只限大写 | ◐ 列出但不执行，给出的程序同名时也是如此 | ✔ |
| IBM | Enterprise COBOL 6.4 的 Programming Guide 和 Migration Guide 提到的服务 | ◐ 列出但不执行 | ✔ |
| RM/COBOL、ACUCOBOL-GT | 其手册中的子程序库 | ✘ 不执行任何 `CALL` | ✔ |

- 其他名字是缺少的程序：执行 `ON EXCEPTION`。
- 给出的同名程序代替例程，GnuCOBOL 除外。Java 不接受 `[[calls]]`。
- 尚未支持：Fujitsu 和 Hitachi 的列表，因为还没有从其手册中整理。

#### 执行的 Micro Focus 例程

| 例程 | 页面（Enterprise Developer 7.0） | `run`、编译 | Java | `check`、图 |
| --- | --- | --- | --- | --- |
| `CBL_TOUPPER`、`CBL_TOLOWER` | HRCLRHCALL53、HRCLRHCALL52、BKPPPPLIBRS092 | ◐ 第二个字节是字母的双字节字符除外，没有页面说明（`UCA042`），`CHARSET"EBCDIC"` 也除外（HRCLRHCALL13） | ◐ 用字面量 | ✔ |
| `CBL_AND`、`CBL_OR`、`CBL_XOR`、`CBL_EQ`、`CBL_IMP`、`CBL_NOT` | HRCLRHCALL0E、HRCLRHCALL1E、HRCLRHCALL3I、HRCLRHCALL5H、HRCLRHCALL1T、HRCLRHCALL2Q、HRCLRHCALL3F | ✔ | ◐ 用字面量 | ✔ |
| `X"F4"`、`X"F5"` | HRCLRHCALL74、HRCLRHCALL75 | ✔ | ◐ 用字面量 | ✔ |
| `CBL_CREATE_FILE`、`CBL_OPEN_FILE`、`CBL_READ_FILE`、`CBL_WRITE_FILE`、`CBL_CLOSE_FILE`、`CBL_FLUSH_FILE` | HRCLRHCALL1O、HRCLRHCALL3G、HRCLRHCALL3K、HRCLRHCALL57、HRCLRHCALL1K、HRCLRHCALL25、HRCLRHCALL7J | ◐ 库（`.lbr`）中的文件、字节锁、`CHARSET"EBCDIC"`（HRCLRHCALL04）以及没有页面说明的情况（`UCA051`、`UCA053` 到 `UCA056`）除外 | ◐ 用字面量 | ✔ |
| `CBL_CHECK_FILE_EXIST`、`CBL_COPY_FILE`、`CBL_DELETE_FILE`、`CBL_RENAME_FILE` | HRCLRHCALL1I、HRCLRHCALL1M、HRCLRHCALL1S、HRCLRHCALL3R、HRCLRHCALL7J | ◐ 库（`.lbr`）中的文件、数据存储 URL、`CHARSET"EBCDIC"`（HRCLRHCALL0A）以及没有页面说明的情况（`UCA057`、`UCA059`、`UCA060`）除外 | ◐ 用字面量 | ✔ |
| `CBL_CREATE_DIR`、`CBL_DELETE_DIR`、`CBL_CHANGE_DIR`、`CBL_READ_DIR`、`CBL_GET_CURRENT_DIR` | HRCLRHCALL1N、HRCLRHCALL1R、HRCLRHCALL1H、fhdire（Server Express 4.0 SP2）、HRCLRHCALL2C | ◐ `CHARSET"EBCDIC"`（HRCLRHCALL0A）以及没有页面说明的情况（`UCA057`、`UCA058`、`UCA060`、`UCA061`）除外 | ◐ 用字面量 | ✔ |
| `CBL_SPLIT_FILENAME`、`CBL_JOIN_FILENAME`、`CBL_LOCATE_FILE` | HRCLRHCALL4D、HRCLRHCALL2S、HRCLRHCALL2T | ◐ 库（`.lbr`）中的文件、`CHARSET"EBCDIC"`（HRCLRHCALL0A）以及没有页面说明的情况（`UCA061` 到 `UCA065`）除外 | ◐ 用字面量 | ✔ |
| `CBL_ALLOC_MEM`、`CBL_FREE_MEM` | HRCLRHCALL1B、HRCLRHCALL27 | ◐ 没有页面说明的情况（`UCA069` 到 `UCA077`）除外 | ◐ 用字面量 | ✔ |

- 状态放入 `RETURNING` 的数据项，没有时放入 `RETURN-CODE`（HRCLRHCALL18）：字节流文件、整个文件和文件夹的例程给出文件状态（HRCLRHCALL7J），`CBL_GET_CURRENT_DIR`、处理名字的例程和内存例程（157 和 181）有自己的编号，其他例程给出 0。逻辑例程不改变 `RETURN-CODE`（HRCLRHCALL0E）。
- Java 还拒绝：长度或位置取决于 `OCCURS DEPENDING ON` 的参数，以及超出 `LINKAGE SECTION` 数据项末尾的长度。
- 每个 `CALL` 都接受 `BY VALUE LENGTH OF item SIZE 4`，与 HRCLRHCALL2C 的写法相同。

### 程序所用的产品

| 产品 | 版本 | 从中获得的内容 |
| --- | --- | --- |
| CICS Transaction Server | 5.2；`DOCUMENT`、`WEB`、浏览以及 EIBFN、EIBRCODE 和 EIBRSRCE 的值取自 5.3，媒体类型和 CVDA 取自 5.4 和 5.5 的页面；功能传送取自 Intercommunication Guide 5.3（SC34-7415-00）；翻译器选项取自 Application Programming Guide 5.3（SC34-7401-00） | 命令，以及传送到远程系统的命令 |
| CICS/MVS | 2.1.2（1991 年），用于 CICS TS 页面没有说明之处：CICS-Supplied Transactions（SC33-0511-1）、Messages and Codes（SC33-0514-2）和 Application Programmer's Reference（SC33-0512-1） | CSPG 的链接及其级别；按输入顺序的文件中没有记录的地址 |
| Language Environment | z/OS 1.13 | 符号反馈码 |
| Micro Focus Unit Testing Framework | Visual COBOL 11.0，5.0 至 10.0 以及 Enterprise Developer 5.0 至 11.0 的页面与之相同；教程 CBVCEL00_1100_NAUT 和 CBVCEL00_1100_01_JVUT | 运行器 `cobaltite test`（解释执行、编译后执行 `--compiled` 和 Java 中执行 `--java`）、`mfunit.cpy`、单元测试例程、报告、每个测试用例的覆盖率（`--coverage`，[coverage.md](../../execution/coverage.md#单元测试)）；参见 [mfunit.md](../../execution/mfunit.md) |
| Hitachi HiRDB | 10 | SQLCA、SQLDA、SQLCSNA |
| Oracle Database，用于 PL/SQL 解释器 | 19、21、23、26（`kind = "oracle:V"` 加 `plsql = "interpreter"`） | PL/SQL 解释器：19 和 21 的文本取自 Error Help 页面的 19c 和 21c 标签以及 Database Error Messages 19 和 21，23 和 26 的文本在 Oracle AI Database 26ai Free 23.26.4 上实测；对 19，`FOR` 的扩展迭代器和限定表达式的 `OTHERS`（21c）拒绝（[input.md](../../using/input/interpreters.md#plsql-解释器)、[evidence.md](../../evidence/plsql.md#plsql-versions)）；CHAR 和 VARCHAR2 的字节数按数据库字符集计算（3-1，4-23） |
| Micro Focus Dialog System | 2；字符模式为 Net Express 3.0 所带的版本 | 控制块 `DS-CNTRL.MF`，以及用于字符模式的 `DS-CNTRL.ANS`。两个同名控制块包含不同的数据项。具体指哪一个，由程序本身使用的名称决定，例如字符模式的 `DS-SYSTEM-ERROR-NO` 或 `DS-PANEL-NAME`。没有任何这类名称时，为用于图形屏幕的那个。`--dialog-system graphical` 或 `character`，以及 `cobaltite.toml` 中的 `dialog-system`，可以指定它。 |
| 日立 OpenTP1 | Version 7：プログラム作成リファレンス COBOL言語編 3000-3-D55-A0（2024）和プロトコル TP1/NET/TCP/IP編 3000-3-D70-50（2024） | `cobaltite run` 中带 `[opentp1]` 的 `CALL` 接口：CBLDCRPC 的 OPEN、CLOSE，以及对由描述回答或由运行中的服务程序执行的服务的同步、链式和无应答 CALL，用描述中的服务请求执行的 CBLDCRSV 的 MAINLOOP，CBLDCADM 的 COMPLETE，CBLDCTRN，CBLDCLCK，CBLDCLOG 的 PRINT，CBLDCJNL 的 UJPUT，在 MHP 服务组中 TP1/NET/TCP/IP 上的 CBLDCMCF 消息调用（OPEN、CLOSE、MAINLOOP、RECEIVE、SEND、REPLY、COMMIT、ROLLBACK RTN、CONTEND、TEMPGET、TEMPPUT），以及在主机文件上的 CBLDCDAM 和 CBLDCTAM，但闭塞和表的状态除外，分别启动的运行只有都只读取时才能同时使用这些文件（另据 3000-3-D51-A0、3000-3-D52-E0 和 3000-3-D53-C0），XATMI 的 TPCALL、TPSVCSTART 和 TPRETURN，以及 TX 的所有调用；其他程序和请求码带着页面拒绝（XATMI 的异步和会话型调用；MCF 的同步和定时器调用），ERREVT3 等 MCF 事件的 MHP 也拒绝，产生该事件的 MHP 结束和要求 SCMPEVT 的 SEND 也拒绝，除非 `mcf-events = []` 说明系统没有这种 MHP；编译后的程序像 `run` 一样执行 `[opentp1]` 的单进程部分（没有 `requests`、RPC 或 XATMI 的服务程序、MCF 或 DAM/TAM 文件），并在开始前拒绝范围外的描述；Java 拒绝 `[opentp1]`；在方言 `HITACHI` 和 `HITACHI64` 中，这些调用与所有 `CALL` 一样被拒绝，所以需要其他方言的规则，例如 `MF`；见 [input.md](../../using/input/README.md#opentp1)；XATMI 和 TX 的拷贝簿，其版本我们没有记录 |
| IBM MQ | IBM MQ 9.4.x 参考：各调用以及 MQMD、MQOD、MQPMO、MQGMO、MQCNO 的页面（[evidence.md](../../evidence/cics-mq.md#ibm-mq-calls)）；C 客户端 9.4.5.1 | `cobaltite run` 和编译后的程序（两者行为相同）在模式 "ibm-mq" 中的 MQI 调用：执行 12 个，每个都以两种方式针对真实队列管理器测试，拒绝 13 个并指明页面；Java 拒绝 `[mq]`（[communication.md](../../execution/communication.md#ibm-mq-the-mode-ibm-mq)） |
| Db2 for z/OS、Oracle Pro\*COBOL、IBM MQ | 我们没有记录 | 拷贝簿，以及预编译器对数据项的处理 |

## 功能

| 功能 | 命令行 | 桌面应用程序 |
| --- | --- | --- |
| 语法树、XML | `parse` | ✔ |
| XPath 1.0 | `query` | ✔ |
| 每个文件的统计 | `batch` | ✔ 概览，导出为 CSV |
| 文法不认识的文本 | `unknown` | ✔ |
| 并非所有方言都有的语法 | `dialects` | ✘ |
| 源程序是为哪个编译器编写的 | `detect`，[判断方式](../dialect-versions.md#detect-如何判定) | ✘ |
| 严格模式 | `--strict` | ✔ |
| `COPY`、`REPLACE`、`EXEC SQL INCLUDE` | `--preprocess` | ✔；各方言中名字对应哪个文件，见 [sources.md](sources.md#cobcpy-与-copypath)；MF：`REPLACE` 改动什么，以及被拒绝的 `EXEC SQL` 中的 `REPLACE`：[指南](../../using/replace.md)；各方言中 `REPLACE` 在哪里结束：[指南](../../using/replace.md#end-of-replace) |
| COBCPY 与 COPYPATH，按各版本的顺序，见 [sources.md](sources.md#cobcpy-与-copypath) | `--cobcpy`、`[copybooks]` 中的 `cobcpy`、`COPYPATH`、`COPYDIR` | ✔ Micro Focus（HHBUCHCOMP0D、HRCDRHCDIRCQ；COPYDIR 从 11.0 起，nge1742953117033）与 GnuCOBOL（cobc 3.2）；其他方言不读取，因为它们的编译器不读取 |
| 9.0 起的 `directives.mf`、11.0 起的 `directives.CONFIG.mf`，以及 `cobopt` 中的 `set`，见 [options.md](options.md) | 这些文件、`MFCROW_CONFIG`、`MFCROW_DISABLE` | ✔ Micro Focus（12.0 的 yqb1776857029111、chw1776857187575、pby1745568686328；cycobc 10.2.2.1.2）；各页面没有说明之处被拒绝 |
| 条件编译的变量 | `-D` | ✘ |
| 内置拷贝簿 | `--preprocess`、`--sql` | ✔ |
| 记录布局 | `layout` | ✔ |
| 某方言的规则，以及每条规则的出处 | `rules` | ✘ |
| 未定义和有歧义的名称、错误的数据描述 | `check` | ✔ |
| 永远不会执行的代码 | `check` | ✔ |
| 从未使用的值、没有值的数据项 | `check` | ✔ |
| 程序间调用，包括通过 `EXEC CICS LINK` 和 `XCTL` 的调用，以及在 `cobaltite.toml` 中的 `[cics.transactions]`（或 `--transaction`）指明某事务启动哪个程序时，通过 `RETURN TRANSID` 和 `START` 的调用；包括容器和 `START` 的数据；容器还与它被继续传给的程序相比较，条件是通道由字面量、值已知的数据项，或只由 `ASSIGN CHANNEL` 设置的数据项（当前通道）指明（[cics.md](../../execution/cics.md#存储与通道)，dfhp3_ch_curif，dfhp4_assign）。用数据项的调用，其目标是由其 `VALUE`、字面量的 `MOVE`，以及从目标已知的其他数据项的 `MOVE` 所给出的程序，组项也是如此，其值是各子项的值依次相连（最多 64 个），名字表的项也是如此，名字表是 `REDEFINES` 一个以名字为 `VALUE` 的数据项的表（字面量下标给出那一项，其他下标给出全部项作为候选）；其余的，`check` 说明为何不知道，例如 `ACCEPT` 或参数，并仍把该数据项得到的字面量列为候选：至少是这些程序 | 对多个文件使用 `check` | ✔ 在项目中 |
| 类型或长度错误的数据项和常量 | `check` | ✔ |
| 控制流 | `flow`，以文本形式 | ✔ 以图的形式 |
| 数据项在哪里被赋值和使用 | `uses` | ◐ 引用，但不区分是哪一种 |
| 流向文件、表、屏幕和程序的数据流，以及哪个程序用 `COPY`、`EXEC SQL INCLUDE`、`-INC` 和 `++INCLUDE` 复制哪个 copybook | `analyze`，写成供图数据库使用的 JSON lines（[graph-export](../../ai/graph-export/README.md)） | ✔ 以图的形式 |
| 定义、引用、在项目中搜索 | ◐ `find`，参见[下文](#导出项目以及在其中查找) | ✔ |
| 执行程序 | `run`、`ir` | ✔ 在终端中，带输入描述（`--input`）或参数；不含 `--switches`、`--mcs` 和 `--debugging` |
| 通过执行程序找出程序拼接的 SQL | `sql` | ✔ 在数据图中 |
| 同时运行的程序之间的消息，参见 [communication.md](../../execution/communication.md) | `mcs`，以及 `run` 的 `--mcs` | ✘ |
| Micro Focus Unit Testing Framework 的单元测试，参见 [mfunit.md](../../execution/mfunit.md) | `test` | ✘ |
| 翻译为 Java | ◐ `java` | ◐ 同左 |
| 编译为本机程序，参见[下文](#编译程序) | ◐ `compile` | ✘ |
| 合法但可疑的代码，参见 [lint.md](../../using/lint.md) | `lint` | ✘ |
| 整理源程序的版面，参见 [formatter.md](../../using/formatter.md) | `format` | ✘ |
| 运行的覆盖率，参见 [coverage.md](../../execution/coverage.md) | `run --coverage`、`coverage` | ✘ |
| 编辑源程序 | – | ✘ |
| 将调用、外部程序和拷贝簿导出为 CSV，参见[下文](#导出项目以及在其中查找) | `export` | ◐ 概览，导出为 CSV |

### 导出项目，以及在其中查找

`cobaltite export --project DIR -o OUT` 像桌面应用程序和语言服务器那样，用同一个索引为项目建立索引，并向文件夹 `OUT` 写出五个 CSV 文件（RFC 4180）。路径相对于项目。`export`、`find` 和 `analyze` 只使用项目的设置：`--dialect` 之类的选项，以及给 `export` 和 `analyze` 的源文件，都会拒绝。

`export` 和 `find` 把索引保存在项目的 `.cobaltite/index.json` 中（`--index FILE` 放到别处，`--no-cache` 不保存），这样下次运行只重新索引有变化的文件：文件本身、它的设置、本程序，或索引它时读取的其他东西。后者是读取该文件时记录下来的：

- 为查找拷贝簿而列出的文件夹，这样，若现在有一个拷贝簿排在找到的那个之前（在更早的文件夹中或扩展名更早），或原来缺失的拷贝簿出现了，该文件就会重新索引，即使进入这样的文件夹的只是一个不是该拷贝簿的文件也一样。
- 读取或查找过的文件，例如拷贝簿、`cobol.dir`、指令文件和规则文件。
- 用到的环境变量，还有 `COBDIR` 和 `COBOPT`。

索引先写到旁边的一个文件，再换到原位，因此不会只写了一半；无法读取或不是本程序写的索引会给出警告，并重新索引所有文件。用 `--index` 指定的文件如果不是索引，会[被拒绝并保持原样](../../using/written-files.md)。请把 `.cobaltite/` 加到仓库的忽略文件中。

| 文件 | 列 |
| --- | --- |
| `calls.csv` | `file`、`line`、`caller`、`callee`、`kind`、`name`、`found`、`unknown`、`known`、`within`、`caller within`：调用可能到达的每个程序各占一行；`found` 是该程序在项目中的文件，外部程序则为空，只包含在别的程序中、因而调用无法到达的程序也为空；对于目标程序未知的调用，只有一行，`callee` 为空，`unknown` 中说明为何不知道；`known` 为 `yes` 表示调用的程序全部已知，`partly` 表示只知道一部分，这些行的 `unknown` 中有原因（至少是这些程序），`no` 表示一个也不知道；`within` 是被调用程序外面的程序，即 `OUTER` 或 `OUTER/MID`，不在其他程序中时为空，`caller within` 是调用者外面的程序（[对嵌套程序的调用](../../using/contained-calls.md)） |
| `call-graph.csv` | `caller`、`callee`、`calls`、`known`、`within`、`caller within`：每个调用另一程序的程序各占一行，并给出有几个调用到达那里；外层程序名不同的程序中的同名程序各有自己的行，由最后两列区分，含义与 `calls.csv` 相同；两个文件的外层程序名也相同时共用一行（[对嵌套程序的调用](../../using/contained-calls.md#清单不能说明的内容)）；只要其中一个完全已知，`known` 就为 `yes`，被调用程序在所有调用中都只是候选时为 `partly` |
| `external.csv` | `program`、`caller`、`file`、`line`：对不在项目中的程序，或调用无法到达的程序的调用 |
| `missing-copybooks.csv` | `copybook`、`library`、`file`、`programs`、`copied in`、`line`：没有找到的拷贝簿；`file` 是程序的文件，`copied in` 是含有该 `COPY` 的文件 |
| `copybooks.csv` | `copybook`、`path`、`file`、`programs`、`copied in`、`line`：找到的每个拷贝簿在何处被复制，以及被哪些程序复制 |

用字面量的调用，`kind` 为 `static`；用数据项的调用为 `dynamic`。使用字面量的调用成为动态调用的编译器选项，例如 IBM 的 `DYNAM`，不予考虑。用数据项的调用，其目标程序就是 `check` 找到的那些：由其 `VALUE`、字面量的 `MOVE`，以及从目标已知的其他数据项的 `MOVE` 所给出的程序。数据项还从别处得到值时（例如 `ACCEPT`），它得到的字面量仍保留为候选，`known` 为 `partly`。组项的值是其各子项的值依次相连，来自它们的 `VALUE` 和 `MOVE` 以及组项本身的，最多 64 个；超过则一个也不给出。名字表的项，即 `REDEFINES` 一个各子项以名字为 `VALUE` 的数据项的表中的项，取其中该项对应的部分：字面量下标给出一项，其他下标给出全部项作为候选。

`cobaltite find --project DIR …` 用同一个索引作答，以 CSV 形式输出到标准输出：

| 形式 | 回答 |
| --- | --- |
| `find callers PROG` | 对 `PROG` 的调用，列与 `calls.csv` 相同；`OUTER/PROG` 是 `OUTER` 中的那个，`callees`、`path` 和 `copybooks` 也是如此 |
| `find callees PROG` | 从 `PROG` 发出的调用 |
| `find unresolved` | 程序并非全部已知的调用，列与 `calls.csv` 相同：一个也不知道的 `known` 为 `no`，有候选的为 `partly` |
| `find path FROM TO` | 从 `FROM` 到 `TO` 的最短已知调用链（不含只知道一部分的调用）：`step`、`program`，调用的 `file`、`line`，以及 `within`；调用链从程序到程序，因此不会穿过调用无法到达的程序；没有时退出码为 1 |
| `find table NAME [OPERATION]` | `program`、`table`、`operation`、`file`、`line`：使用该表的程序，按表的全名或其最后一部分查找（`CUSTOMER` 能找到 `SHOP.CUSTOMER`）；`OPERATION` 为 `SELECT`、`INSERT`、`UPDATE`、`DELETE` 或 `MERGE` |
| `find copies COPYBOOK` | 该拷贝簿在何处被复制，列与 `copybooks.csv` 相同 |
| `find copybooks PROG` | 反过来：`PROG` 所在文件复制的拷贝簿，包括未找到的（`path` 为空），列相同 |

这些表只来自源程序中的 `EXEC SQL`，不来自动态 SQL，后者只有 [`cobaltite sql`](../../using/input/README.md#查找动态-sql) 能找到。语句所修改的表带有该语句的操作，语句所读取的表带有 `SELECT`；`DECLARE CURSOR` 算作 `SELECT`。

- [源格式和嵌入语言](sources.md)
- [执行程序](execution.md)

## 翻译为 Java

`cobaltite java` 为每个程序生成一个类，适用于 Java 17 或更高版本，并拒绝含有任何不支持内容的程序。它遵循 `--dialect IBM` 的规则，以及 `--dialect GC`、`--dialect ISO:1985` 和 `--dialect MF` 的几乎全部规则。对 Micro Focus 来说，这些规则还包括：没有 `VALUE` 的数据为空格、40 位的算术、它对数字的 `DISPLAY`，以及保留数字最后几个字节（连同符号）的 `COMP-5` 和 `COMP-X`（也包括 `BINARY(n)` 和 `COMP-5(n)`），还有它的文件：带头部的长度不同的记录，以及 `LINE SEQUENTIAL`。层级 78 的常量、`TYPEDEF`、`FDCLEAR`、`DECLARE`、带参数的节和指针也会被翻译；节的 `BY REFERENCE` 参数就是实参的存储，节按名称使用该实参或两次得到同一个记录时也是如此。递归程序也会被翻译。Micro Focus 的 `COMP-1` 和 `COMP-2` 在 `cobaltite run` 执行它们的范围内被翻译：传送、带指数显示以及在组项中使用；到定点数据项的 `MOVE` 截断精确的二进制值，到 `COMP-1` 或 `COMP-2` 的 `MOVE` 存入最近的数（[floating-moves.md](../../using/floating-moves.md)）；表达式只有一个这种项的 `COMPUTE` 可以执行；用它们作其他计算和比较则两者默认都拒绝（点 `UAR001`），但[页面的任何解读都存入同样结果的接收项](../../unspecified-behaviour.md)除外；用 `--unspecified UAR001=unguaranteed` 时两者都在 40 位寄存器中计算，并把浮点接收项舍入到最近的数（`crates/cobaltite-java/tests/micro_focus.rs` 的 `floating_items_unguaranteed_uar001_hrlhlpdf603s005`）。尚未做到：`java` 不为该点给出警告，因为它在一次调用中翻译所有源文件，而该调用不返回下降时接受的点（`UDI007` 也一样）；`run` 和 `compile` 会给出。有指令 `NCHAR` 时，NCHAR 类数据项（`PIC N`、`USAGE NCHAR` 或 `JAPANESE`）被拒绝，因为 Java 运行时没有 DBCS 数据项；`cobaltite run` 执行它们（HRLHLHEDBC0O、HRLHLHEDBC0Y）。没有该指令时，作为整体使用的组项中 `USAGE NCHAR` 或 `JAPANESE` 的数据项就是该组项的字节，因为 `cobaltite run` 拒绝对它们的其他一切使用。需要其他规则的程序会被拒绝，并给出规则名称，例如 `run.arithmetic = "limited-31"`。由合并测试实测（`tests/nist.rs` 的 `COBALTITE_NIST_JAVA=1`）：COBOL 85 测试套件中 `IBM`、`GC` 和 `ISO:1985` 的 392、403 和 403 个程序里，分别有 384、387 和 386 个能翻译，每个的报告都与 `cobaltite run` 的相同。这些数字还没有测试固定。

一起翻译的文件可以有不同的方言、规则和编码（项目的 `[[override]]`），与 `cobaltite run` 相同（[做法](../../translation/java.md#程序和调用)）：

- 每个程序遵循它自己文件的方言和规则，它的字面量具有它自己文件的编码中的字节；
- `RETURN-CODE` 以数值交给调用者，各方言的描述不同时按 `MOVE` 处理，`run`、编译后的程序和 Java 都是如此，但 Micro Focus 的程序用 `GOBACK GIVING` 或 `EXIT PROGRAM GIVING` 给出的数在 Java 中尚未支持；Micro Focus 的程序在 `CALL` 其他方言的程序时停止（[指南](../../using/calls.md#return-code-of-a-program-of-another-dialect)）；
- `run.invalid-zoned` 和 `run.zoned-moves` 对整个运行单元有效，与解释器相同，取运行开始时那个程序的规则；
- 能从两个开始运行、而 `run.invalid-zoned` 或 `run.zoned-moves` 不同的程序到达的程序会被拒绝：它做什么将取决于运行从哪里开始；
- 程序 INVOKE 的类属于该程序的运行（Micro Focus OO COBOL：任何类都算，因为对象引用可以指向任何类）；
- 没有一起翻译的程序开始其运行的程序（例如带参数而无人调用的程序）保留自己的 `run.invalid-zoned` 和 `run.zoned-moves`；其中调用另一个规则不同的程序的会被拒绝，因为没有一个运行能同时有两者。
- 测试：与解释器比较的 `crates/cobaltite-java/tests/mixed_sources.rs`；`apps/cobaltite-cli/tests/terminal.rs` 的 `settings_of_the_project`。

| | 状态 |
| --- | --- |
| `MOVE`、`INITIALIZE`、`SET`，带 `ROUNDED` 和 `ON SIZE ERROR` 的算术运算 | ◐ 指数只能是 1 至 100 的整数字面量，对 IBM 还可以是 -100 至 -1，浮点下可以是任意指数。对 GnuCOBOL 可以是任意指数，对 Micro Focus 可以是任意整数。对 Micro Focus，没有 `ON SIZE ERROR` 且值未定义的长度错误会结束程序，与 `run` 相同（[semantic-rules.md](../../execution/semantic-rules.md#micro-focus)）。对 Micro Focus，`MOVE` 中的索引被拒绝，不是整数的文字常量得到零并有警告（[numbers](../../using/numbers.md)）。对 Micro Focus 尚不支持：把函数 `MOVE` 到 `RETURN-CODE` 和以它为下标的编辑项（[改写方法](../../using/move-subscripts.md#what-stops-now)） |
| `IF`、`EVALUATE`、`PERFORM`、`GO TO`、`EXIT`、`STOP RUN`、带字面量的 `STOP`、`DISPLAY`、`SEARCH` | ◐ 对 Micro Focus，`WHEN` 和 `PERFORM-TYPE` 的一些形式尚未实现（[列表](#micro-focus-的-perform缩写条件和-set-to-true)）。带字面量的 `STOP` 按 SC27-8713-03 第 457 页；在使用屏幕的运行中被拒绝 |
| `PROGRAM COLLATING SEQUENCE`、`SORT` 和 `MERGE` 的 `COLLATING SEQUENCE` | ✔ 用于字符的比较、键、`MAX`、`MIN`、`ORD-MAX`、`ORD-MIN`，方言的规则要求时也用于 `ORD` 和 `CHAR` |
| Micro Focus 的 `NATIVE"EBCDIC"`，没有 `CHARSET"EBCDIC"` | ◐ 与 `cobaltite run` 相同（[指南](../../using/directives.md#使用-nativeebcdic-时字符的顺序)） |
| `DISPLAY`、`COMP`、`COMP-3`、`COMP-5` 和编辑型数据项、表、带 `P` 的 PICTURE；`COMP-6`（每字节两位数字，不带符号）和每字节一位数字的数据项（带 `COMP2"DECIMAL"` 的 `COMP-2`） | ✔ 不支持向带 `P` 的编辑型数据项 `ROUNDED`；不支持带 `COMP"UNPACKED"` 的 `COMP`（同样每字节一位数字），含有它的程序在翻译时被拒绝（zms1742952256573）。使用 IBM 的 `DISPSIGN(SEP)` 和 Micro Focus 的 `DISPSIGN"SEP"` 时，`DISPLAY` 语句把符号显示在前面 |
| `COMP-1`、`COMP-2` | ◐ 对 IBM，也包括浮点字面量；不能在同时有浮点函数和 `ON SIZE ERROR` 时进行定点除法；`ARITH(EXTEND)` 下仅限按 `ARITH(COMPAT)` 方式计算之处（SC27-8714-03，第 800 页） |
| `REDEFINES`、`RENAMES`、`IS NUMERIC` | ◐ 尚不支持：组作为整体使用，其中有重新定义较短项的项，而程序没有使用较长的项的名称（[指南](../../using/other-results.md#java-中组的初值)） |
| 没有 `VALUE` 的数据 | ✔ 初值与 `cobaltite run` 的字节相同，例如 IBM 的 `LOW-VALUES`。字节不是数字的 `DISPLAY` 或 `COMP-3` 数字项，只在可能先读后写时才是 `Cobol.Area`。有 `VALUE` 的组具有该 `VALUE` 的字符，组中的项是数字或被重新定义时也是如此。数据记录被较长的记录重新定义时，其后的字节是 `run.data-without-value` 的值，例如空格或 `DEFAULTBYTE` 的字节（HRCDRHCDIR2L），GnuCOBOL 为 X"00"（cobc 3.2），`run` 和编译的程序也是如此（[指南](../../using/other-results.md#java-中组的初值)） |
| 作为整体使用的组项 | ✔ 数字保留放入其组项的字符，与 `cobaltite run` 相同。嵌套程序读取的记录以及 `CALL` 设置的组项尚不支持：在那里数字中的空格变为零，其他任何不是数字的内容使程序终止 |
| `CALL`、`CANCEL`、`LINKAGE SECTION`、`LOCAL-STORAGE SECTION` | ◐ 适用于一起给出的程序，调用者放在最前：首部有 `RETURNING` 的第一个程序会被拒绝，与 `cobaltite run` 相同（[办法](../../using/calls.md#a-program-with-returning-which-was-given-first)）。递归的程序（`RECURSIVE`，Micro Focus 下也包括有 `LOCAL-STORAGE SECTION` 的程序）可以在返回之前再次被调用（也可以经过其他程序），其中也可以含有其他程序、带参数的节和 `DECLARE`，但使用指针或带有节的 `BY REFERENCE` 参数的程序除外，因为解释器拒绝这种情况；其他程序如果可能这样被调用则会被拒绝。运行的退出码与 `cobaltite run` 相同：执行 `STOP RUN` 的程序的退出码，或被调用程序交回的值。`GOBACK GIVING` 或 `EXIT PROGRAM GIVING` 返回给不带 `GIVING` 的 `CALL` 的内容，由 `RETURN-CODE` 按 `MOVE` 得到（Micro Focus）。对 IBM 大型机方言，读入较短的记录之后，`CALL` 只使用记录其余部分中形式参数所及的范围，与 `run` 相同；尚不接受被调用程序使用的更长的形式参数（[指南](../../using/other-results.md#用-call-传递较短记录的一部分)） |
| 程序的 `ANY LENGTH` 形参 | ✘ 写出类之前拒绝：`not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it`；请把长度作为一个额外实参传入，或使用 `OCCURS UNBOUNDED`（[说明](../../using/any-length.md)） |
| 指针、`ADDRESS OF`、`SET ADDRESS OF` | ◐ 指针是一个数，即 `cobaltite run` 给出的地址，所以显示的地址相同：`SET`、`SET UP BY` 和 `DOWN BY`（Micro Focus 在记录之内）、所有比较、`DISPLAY`、指针的 `MOVE`、含指针的组项整体使用、`INITIALIZE`（也包括 `REPLACING DATA-POINTER`）、带指针的 `CALL`、`LINKAGE SECTION` 和文件的记录、程序使用其地址的参数（这时参数就在实参所在之处，调用者只是继续传递自己的参数时也是如此），给这样的参数的 `BY CONTENT` 和 `BY VALUE` 副本（在调用结束前有自己的存储），参数化节的参数（`BY REFERENCE` 在实参所在之处，`BY CONTENT` 是每个实参各有自己存储的副本），Micro Focus 的 `GIVING` 和 `RETURNING ADDRESS OF`、`ALLOCATE` 和 `FREE`，以及 `SET ... TO ENTRY` 和通过指针的 `CALL`。`CANCEL` 之后、以及调用结束后的 `LOCAL-STORAGE` 中已不存在的存储，在使用其地址处结束程序，与解释器相同。通过指针共用存储的记录之间的 `MOVE` 和 `STRING` 与 `cobaltite run` 相同；对 Micro Focus，向从发送项内部开始的数据项 `MOVE` 时取决于 `BYTE-MODE-MOVE`（HRCDRHCDIR8G）。被拒绝的有：把指针所指的记录继续传给其地址被使用的参数，因为 Java 不知道它在哪块存储中，以及嵌套在其他程序中的程序的地址；也拒绝对外层程序 `LINKAGE SECTION` 中的 `GLOBAL` 项使用 `SET ADDRESS OF`（HRLHLHPDF40A），尚不支持 Micro Focus 方法中不是参数的 `LINKAGE` 记录获得地址 |
| `BY VALUE`、`RETURNING` | ◐ 数据项需要与形参有相同的描述。内含程序也可以有 `RETURNING`；IBM 不行，其页面禁止（Enterprise COBOL 6.4 Language Reference，pp. 263-264）。对 GnuCOBOL 不能是带数据项的 `RETURNING`。`OMITTED` ✘；`run` 执行的条件 `IS OMITTED`（HRLHLHPDF60L）和 `IS INSTANCE OF`（HRLHLHPDF60M）被拒绝，并给出其页面 |
| Micro Focus 的用户函数，`FUNCTION-ID` | ✘ 在 `FUNCTION-ID` 所在的行拒绝（[用户函数](../../using/functions.md)） |
| Micro Focus 的 `ENTRY` | ◐ 与 `cobaltite run` 相同（[mfunit.md](../../execution/mfunit.md#entry)），也可以对数据项中的名字 `CALL`；`CANCEL` 生成新的对象，其入口点要等程序下一次被 `CALL`。另外拒绝：带 `USING` 的 `ENTRY`；在另一条语句的语句块中的 `ENTRY`（如没有结束符的 `IF` 中），HRLHLHPDF902 规定翻译为 JVM COBOL 时不允许；同一句子中 `ENTRY` 之前的 `NEXT SENTENCE`；对这时可能正在运行的程序、或程序头的 `USING` 之后有数据项的程序的入口点的 `CALL` |
| 源代码编码（Shift_JIS、EUC-JP）中的程序名、入口点名、方法名和文件名 | ◐ 与 `cobaltite run` 读取的相同（HRLHLHPDF902、HRLHLHOOXT07、BKFHFHNAMEU002）：字面量在翻译时读取，字节不是字符时拒绝；数据项在运行时由运行时库中按 WHATWG 编码标准实现的解码器（`Cobol.nameOf`）读取，对所有一字节和两字节序列都与 `cobaltite run` 的相同（`names_in_source_encoding`）。只支持 UTF-8、Shift_JIS、EUC-JP、ISO-8859-1 和 US-ASCII；其他编码在运行时读取名字的地方拒绝。在 UNIX 上（指运行的机器，而不是规则的 `platform`），超出 ASCII 的文件名以程序的字节交给文件系统，在 Windows 上以其字符；Java 只能给出字符，由 JVM 按其文件名编码（`sun.jnu.encoding`）变成字节，所以这些字节不同时拒绝，例如在 UTF-8 的 JVM 上运行的 Shift_JIS 程序；它检查文件名映射之后交给文件系统的部分，所以 `dd_` 映射为 ASCII 路径的日文元素可以打开。在解释器使用字节的地方（程序设置的变量、文件名的部分、在 UNIX 上查找的系统变量），含有多个编码的字符（Shift_JIS 的 X'ED40' 和 X'FA5C' 都是 U+7E8A）的名字被拒绝。类库从数据中取得的名字（"respondsTo" clbeha0m、"implements" clbeha0b、Callback clcalb06、entryCallback clentr09、SortedCollection）以及程序设置的环境变量的名字和值（`DISPLAY UPON ENVIRONMENT-NAME` 和 `ENVIRONMENT-VALUE`，HRLHLHPDF80D；GnuCOBOL 的 `SET ENVIRONMENT`）也这样读取，文件名映射先读这些变量，再读系统的（BKFHFHNAMEU002）；组件框架的信号、套接字和方法名（clbase0a）也一样；Callback 的 `getMessage` 返回程序的字节（clentr06）。解释器 `run_time_names_*` 的程序在两边运行并比较（`check_groups`）。文件名末尾的空格和 X'00' 不算在内，字面量和数据项都一样（[受影响的程序](../../using/other-results.md#java-中文件名末尾的空格)）。尚不支持：从参数、命令行和环境变量 `ACCEPT`，以及 `DISPLAY UPON ARGUMENT-NUMBER` 和 `COMMAND-LINE` |
| 嵌套程序，带 `COMMON` 和 `GLOBAL` | ✔ |
| 类、方法、`INVOKE`、对象引用 | ◐ Micro Focus 的用 COBOL 写的类，以及类库的 Base、Behavior、NilObject、CharacterArray、ByteArray、Dictionary、IdentityDictionary、SystemDictionary、SymbolTable、Association、CobolComp5Association、Bag、Array、OrderedCollection、SortedCollection、ValueSet、IdentitySet、COBOLComp5、SignedCobolComp5、cobolcompx、cobolpicx、CobolPicX32 和 PicXToObject，以及 Callback、entryCallback、Filename 和带 Base 的 "raiseException" 的 ExceptionManager（运行时让代码调用它们的排序方法、方法、程序和异常处理程序），与 `run` 相同；方法可以调用自身；方法的 WORKING-STORAGE（它的所有调用共享它）；类的 `PROCEDURE DIVISION`；`WITH DATA`；由 `CALL` 注册的类扩展。拒绝：方法的 WORKING-STORAGE 中的组项或区域、以 `WITH DATA` 继承的组项、表或重定义、类扩展的类 WORKING-STORAGE 或 `PROCEDURE DIVISION`、数据中有组项或表的对象的 "copy"，以及同一段落中名字只有大小写不同的两个方法。`INVOKE` 的 `ON EXCEPTION` 不在 Micro Focus 的格式中，IR 拒绝它。IBM 的 ✘：在 z/OS 上它的类是 Java 类，为它们写的 Java 代码必须适合那些类，见[翻译为 Java](../../translation/java.md) |
| `SEQUENTIAL` 和 `LINE SEQUENTIAL` 文件，包括有多种记录布局的 | ✔ 也包括 Micro Focus 所有版本（fhform、BKFHFHORGSS004）和 GnuCOBOL 的 `ORGANIZATION RECORD SEQUENTIAL`，以及 GnuCOBOL 的 `BINARY SEQUENTIAL` 和 `RECORD BINARY SEQUENTIAL`。Micro Focus 的 `BINARY SEQUENTIAL` 是记录顺序文件，使用 `RM"ANSI"` 时是行顺序文件（HRLHLHDRMF01U904）；级别 1 到 3 没有它。被 `OCCURS DEPENDING ON` 缩短的记录把[整个记录区](../../using/other-results.md#java-中短记录的末尾)写入定长记录的文件，相对文件和索引文件也是如此。定长记录文件的最后一条记录可以是[不完整的](../../translation/java.md)：读取方式与 `cobaltite run` 相同 |
| UNIX 上名称启动进程的 Micro Focus 文件（`>`、`<`、`\|`；BKFHFHNAMES012） | ✔ 与 `cobaltite run` 相同，拒绝的情况也相同：见 [Micro Focus 的管道](execution.md#micro-focus-的管道) |
| 同一路径上打开的两个 Micro Focus 文件（HRLHLHCPRO01U019、BKFHFHSHAFS012） | ◐ 9/065、记录锁（9/068）以及各种拒绝与 `cobaltite run` 相同；见 [同一路径上打开的两个 Micro Focus 文件](execution.md#同一路径上打开的两个-micro-focus-文件) |
| 两个运行使用同一个 Micro Focus 相对文件或索引文件（HRLHLHCPRO01U019、BKFHFHSHAFS012） | ✔ 与 `cobaltite run` 相同，与它同时运行时也是如此：9/065、9/068、共享和相同的拒绝，见 [两个运行使用同一个 Micro Focus 相对文件或索引文件](execution.md#两个运行使用同一个-micro-focus-相对文件或索引文件) |
| 两个运行使用同一个 GnuCOBOL、IBM 或 ISO 1985 相对文件或索引文件 | ✔ 与 `cobaltite run` 相同，与它同时运行时也是如此：61、93，或运行停止，见[指南](../../using/other-results.md#另一个运行打开着的相对文件或索引文件) |
| 一个运行的两个 `SELECT` 使用同一索引文件，IBM 和 ISO 1985 | ✔ 与 `cobaltite run` 相同：共用记录，见[指南](../../using/other-results.md#一个索引文件的两个-select) |
| `OPTIONAL` 文件 | ✔ 采用解释器的状态，目录缺失时也是如此 |
| 有输入描述时文件的位置（`files`、`other-files`） | ✔ 与 `cobaltite run` 相同：由 `files` 放置；没有 `other-files` 时，打开未放置的文件会以 `run` 的消息结束运行；在程序开始前读取，没有 `EXEC SQL` 时也是如此（`files_which_the_description_places_docs_using_input`，[java.md](../../translation/java.md#exec-sql)） |
| 每个程序的输入描述（`COBALTITE_INPUT`） | ◐ 只要给出，`main` 就在程序开始之前读取，没有 `EXEC SQL`、文件或带字面量的 STOP 时也是如此，并在那里拒绝 Java 不接受的键（`accept`、`calls`、`switches`、`tick` 等）；此时调用未给出的程序会与 `run` 一样结束运行，有 `ON EXCEPTION` 时也是如此；日期和时间是它的 `now`（停住的时刻或 `"computer"`），没有它时请求日期或时间会与 `run` 一样结束运行；不经过该 `main` 启动的程序在第一条语句之前读取（`description_without_sql_files_or_stop_docs_using_input`、`stop_with_a_literal`，[java.md](../../translation/java.md#exec-sql)） |
| `WITH DEBUGGING MODE` 程序的调试行 | ✔ |
| `USE FOR DEBUGGING` | ◐ 略去，与 `cobaltite run` 不带 `--debugging` 时相同：Java 中没有调试开关。`run` 拒绝的写法，`java` 也拒绝 |
| `INDEXED` 和 `RELATIVE` 文件 | ✔ 与 `cobaltite run` 使用相同的文件；对 GnuCOBOL 和 Micro Focus 有 `READ PREVIOUS` 和 `UNLOCK` |
| 用于文件的 `SORT` 和 `MERGE`、`RELEASE`、`RETURN` | ✔ [不能写在哪里](../../using/sort-files.md) |
| `RECORD VARYING ... DEPENDING ON` | ✔ |
| 长度与记录不同的 `RECORD CONTAINS` | ✔ 与 `cobaltite run` 相同：记录区与该子句一样长；所有记录都是该长度时，`WRITE` 较短的记录会把记录区的其余部分也交给文件。`SORT` 文件除外，带它时会被拒绝（IBM：SC27-8713-03，第 186-187 页；Micro Focus：HRLHLHPDF40J、HRCDRHCDIR5H） |
| 用于文件错误的说明性过程：`USE AFTER ERROR` | ◐ 与 `cobaltite run` 相同，也包括文件所在程序的外层程序中的 `USE GLOBAL` 说明性过程。说明性过程在执行到结束之前再次被需要，只在它因错误而被执行时才能发现，`PERFORM` 执行它时发现不了 |
| `ALTER` | ✔ 与 `cobaltite run` 相同，也包括独立段，在规则要求的地方更新它们。对 IBM，带 `RECURSIVE` 的程序和方法中的 ALTER 在运行前拒绝（Enterprise COBOL 6.4 Language Reference，第 317 页） |
| 报表：`INITIATE`、`GENERATE`、`TERMINATE`、`SUPPRESS`、`USE BEFORE REPORTING` | ✔ 与 `cobaltite run` 相同，适用于 GnuCOBOL、按 COBOL 85 的 IBM 和 Micro Focus |
| `CLASS`、用于表的 `SORT`、`SORT-RETURN`、`SORT` 文件中长度与记录不同的 `RECORD CONTAINS`、通信模块、Micro Focus 的 `SIGN"EBCDIC"` 和 `CHARSET"EBCDIC"` | ✘ |
| 开关 | ✔ 初值由 `cobaltite java --switches` 给出，所有程序共用类 `CobolSwitches` 中的开关 |
| `LINAGE`、`LINAGE-COUNTER`、带 `END-OF-PAGE` 的 `WRITE` | ✔ 页面与 `cobaltite run` 相同，但不能用外层程序的文件的 `LINAGE-COUNTER` |
| `EXTERNAL` 数据和文件 | ✔ 与 `cobaltite run` 相同，由所有程序共用。把 `EXTERNAL` 记录描述得比之前的程序更长的程序在第一次被调用时失败，即使它不使用该记录。一起翻译的所有程序中，`EXTERNAL` 文件的描述必须相同，是否有 `FILE STATUS`、是否用 `ADVANCING` 也必须一致；对于 Micro Focus，如果文件在所有程序中都是固定格式（在设备上还需要 `UFI052`），或使用 `UFI052` 且不使用它的程序描述为固定格式，可以只有部分程序使用 `ADVANCING`。这时，不使用它的程序只能写该文件，且不能把它声明为 `GLOBAL`；否则 Java 在运行之前拒绝，因为尚未实现，而 `cobaltite run` 和编译后的程序会写入文件；如果不使用 `ADVANCING` 的程序还读取该文件，则在其 `OPEN INPUT` 处结束。对 Micro Focus，[`AS` 之后的文字区分大小写](../../using/calls.md#external-as-中的大小写)。 |
| `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` | ✔ 与 `cobaltite run` 相同：文本、`COUNT`、`JSON-CODE`、`JSON-STATUS`、`XML-CODE` 和异常都一致，适用于 IBM、GnuCOBOL 和 Micro Focus；它拒绝的，Java 以相同的文本拒绝。如果数据项的位置或长度取决于不在末尾的 `OCCURS DEPENDING ON`，或者使用长度取决于某个数据项的组的一部分，则不支持 |
| `XML PARSE` | ✘ |
| `STRING`、`UNSTRING`、`INSPECT`、`ACCEPT` | ◐ 对 GnuCOBOL，不支持操作数的位置在执行过程中变化的 `STRING` 和 `UNSTRING`（[指南](../../using/string-subscripts.md)）；对 IBM，`ACCEPT` 不能超过 80 个字符，`FROM CONSOLE` 除外；不支持 `STRING` 送入 USAGE DISPLAY 的数字项，ISO、IBM、RM/COBOL 和 GnuCOBOL 允许它，`cobaltite run` 也执行它；对 GnuCOBOL，不支持 `STRING` 送入编辑项或 `JUSTIFIED` 项，也不支持 `UNSTRING` 送入浮点项；`ACCEPT ... FROM ENVIRONMENT`（HRLHLHPDF801）尚未实现。共用存储的操作数与 `cobaltite run` 相同（`URR061`）；仅 IBM：`INSPECT TALLYING` 中被检查的数据项与 `BEFORE` 或 `AFTER` 后的文本（identifier-4）共用存储，即使两者都没有改变（Enterprise COBOL 6.4 Language Reference 第 387 页）。`STRING` 和 `UNSTRING` 与 `cobaltite run` 一样，执行到某个操作数时才查找它（[指南](../../using/string-subscripts.md#不存在的操作数)），但对 `STRING`，数据项的字符未知时尚未如此 |
| `ABS`、`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`CHAR`、`CONCATENATE`、`CURRENT-DATE`、`DATE-OF-INTEGER`、`DATE-TO-YYYYMMDD`、`DAY-OF-INTEGER`、`DAY-TO-YYYYDDD`、`FACTORIAL`、`FRACTION-PART`、`HEX-OF`、`HEX-TO-CHAR`、`INTEGER`、`INTEGER-OF-DATE`、`INTEGER-OF-DAY`、`INTEGER-PART`、`LENGTH`、`LOWER-CASE`、`MAX`、`MIN`、`MOD`、`NUMVAL`、`NUMVAL-C`、`ORD`、`ORD-MAX`、`ORD-MIN`、`RANGE`、`REM`、`REVERSE`、`SECONDS-PAST-MIDNIGHT`、`SIGN`、`SUBSTITUTE`、`SUBSTITUTE-CASE`、`SUM`、`TEST-DATE-YYYYMMDD`、`TEST-DAY-YYYYDDD`、`TRIM`、`UPPER-CASE`、`YEAR-TO-YYYY` | ◐ `ORD` 只能用于单个字符，不能对 `TRIM` 和 `SUBSTITUTE` 的结果做引用修饰，且不能用于国家字符；字符函数不能使用下标 `ALL` |
| `MEAN`、`MEDIAN`、`MIDRANGE` | ◐ 对 IBM 和 GnuCOBOL；✔ 对 Micro Focus（HRLHLHCLANU038、pzm1742953020927） |
| `ANNUITY`、`EXP`、`EXP10`、`LOG`、`LOG10`、`PRESENT-VALUE`、`RANDOM`、`SQRT`、`STANDARD-DEVIATION`、`VARIANCE` | ◐ 对 IBM 和 GnuCOBOL；对 Micro Focus 只在 `UAR012` 为 `unguaranteed` 时（[手册没有确定的行为](../../unspecified-behaviour.md)） |
| `ACOS`、`ASIN`、`ATAN`、`COS`、`SIN`、`TAN` | ◐ 对 IBM 和 GnuCOBOL；对 Micro Focus ✘：结果是 COMP-2，尚未实现（HRLHLHCLANU038、pzm1742953020927） |
| `E`、`PI`、`NUMVAL-F` | ✔ 对 Micro Focus，`E` 和 `PI` 为各自页面给出的 18 位小数 |
| 下标 `ALL` | ✔ 在 `SUM`、`MAX`、`MIN`、`RANGE`、`ORD-MAX`、`ORD-MIN`、`MEAN`、`MEDIAN`、`MIDRANGE`、`VARIANCE` 和 `STANDARD-DEVIATION` 中，对 GnuCOBOL 还可以在 `PRESENT-VALUE` 中，对 IBM 还可以用于浮点以及有计算得出的实参的情况 |
| 给出数字的函数的 `DISPLAY` | ◐ 对 GnuCOBOL，也可以带下标 `ALL`；不包括 `RANDOM` 的 `MEDIAN` |
| 其他内部函数 | ✘ |
| 作为整体使用的组项的 `OCCURS DEPENDING ON` | ◐ 不包括与象征常量的比较、出现次数在组项之外时对该组项的 `STRING INTO` 和 `ACCEPT`，以及用组项的一部分执行 `CALL` |
| 带 `OCCURS DEPENDING ON` 的表之后的数据项，以及内含这种表的表 | ✘ 随元素个数移动时；✔ 位置不变的数据项（使用 `NOODOSLIDE` 的 Micro Focus），以及它们所在的组项，该组项具有[所有出现](../../using/occurs-count.md) |
| `OCCURS UNBOUNDED` | ◐ 与 `cobaltite run` 相同（[指南](../../using/occurs-unbounded.md)）；不支持一个记录中有两个这种表、对这种表的 `SORT`、字符函数中的下标 `ALL`、使用 `SSRANGE"3"` 时长度可能为 0 的部分，以及方法和 `INVOKE` 中的使用 |
| `EXEC SQL` | ◐ 使用输入描述，与 `run --input` 相同，不使用数据库：宿主变量和指示符（也包括 `COMP-1` 和 `COMP-2`：IBM 规则下为十六进制浮点，Micro Focus 规则下为二进制浮点）、SQLCA 和 SQLSTATE、`WHENEVER`、单行语句、游标、动态 SQL、Db2 和 Oracle 方式 4 的 SQLDA、ANSI 动态 SQL 的描述符、LOB 和 BFILE 语句、SQLLIB 的例程，以及大多数 Pro*COBOL 和 OpenESQL 的回答；通过 Oracle JDBC 驱动的 Pro*COBOL `[database]`（ojdbc11，用 23.26.4.0.0 和 Oracle Database Free 23.26.4 测试），驱动与 OCI 做法不同之处被拒绝（[java.md](../../translation/java.md#通过-jdbc-的数据库)）；DATE、RAW、BINARY_FLOAT 和 BINARY_DOUBLE（游标变量的也一样）取得数据库生成的文本，与 `run` 相同，而 RAW 和 LONG RAW 放入 EXEC SQL VAR RAW、VARRAW、LONG RAW 和 LONG VARRAW 的宿主变量时取得其字节，也与 `run` 相同；在字符集与 NLS_LANG 相同的数据库上，宿主变量的字节按原样发送（作为 oracle.sql.CHAR），CHAR 数据的文本也按原样取回（用 `getBytes`，见[证据](../../evidence/sql.md#jdbc-bytes)），这在 AL32UTF8 数据库上成立，在驱动会转换字节的 JA16SJIS 数据库上，文本按字符发送，但字符保不住字节的宿主变量文本在 SQL 语句中作为 RAW 放进 UTL_RAW.CAST_TO_VARCHAR2 发送（在块中（其宿主表除外）、CALL 中以及超过 2000 字节时拒绝，没有 orai18n.jar 时第二个连接也拒绝，ORA-17056），查询的 CHAR 和 VARCHAR2 列由服务器按存储的字节给出（UTL_RAW.CAST_TO_RAW；在那里拒绝连接的 FOR UPDATE 和 WITH 中的函数），RETURNING 的文本和块在宿主变量或宿主表中返回的值也按其字节取得（DUMP、UTL_RAW.CAST_TO_RAW），LONG 列和游标变量通过 DBMS_SQL 取得，会与 `run` 不同的情况被拒绝：超过 32767 字节的 LONG、可滚动游标的 LONG 或与 CHAR、VARCHAR2、LONG、NUMBER 以外类型的列并列的 LONG、与这种列并列的游标变量的 CHAR 数据、块整体使用的宿主表和带文本的 CALL，驱动只按字符给出它们，服务器会丢掉末尾的 JA16SJIS 首字节（GUID-B53EF51C），以及字节会改变时的 CLOB 和语句文本中的码位。尚未支持：`crates/cobaltite-java/tests/sql.rs` 的 `NOT_YET` 中列出的内容（经 MOVE 传递的描述中没有的参数所占的字节，PL/SQL 解释器的块，以及 OpenESQL 的 GEN-SQLCA 生成的 SQLCA，它不是程序的数据项）。规则是第二套实现，纯 Java（`CobolSql.java`）；与解释器共享的测试使两者保持一致（[java.md](../../translation/java.md#exec-sql)） |

有两件事在 COBOL 中未作定义，可能与 `cobaltite run` 不同：没有 `VALUE` 的数据项中有什么，以及（Micro Focus、GnuCOBOL 和 ISO:1985 以外的方言）在返回之前再次被执行的 `PERFORM`。对于后者会有一条注释说明。

## 编译程序

`cobaltite compile` 用 LLVM 生成本机程序（[native.md](../../translation/native.md)），其行为与 `cobaltite run` 相同。含有任何尚不支持内容的程序会被拒绝，并给出其位置。

| | 状态 |
| --- | --- |
| `MOVE`、`INITIALIZE`、算术运算和 `COMPUTE`，带 `ROUNDED` 和 `ON SIZE ERROR` | ✔ 按 `run` 支持的每种方言的规则 |
| `IF`、`EVALUATE`、各种形式的 `PERFORM`、`GO TO`、`GO TO … DEPENDING ON`、`ALTER`、`EXIT`、`STOP RUN`、`GOBACK` | ◐ 对 Micro Focus，`WHEN` 之后单独的类或符号尚未实现（[列表](#micro-focus-的-perform缩写条件和-set-to-true)）。对 IBM，带 `RECURSIVE` 的程序和方法中的 ALTER 在运行前拒绝（Enterprise COBOL 6.4 Language Reference，第 317 页） |
| 表、`OCCURS DEPENDING ON`、引用修饰、编辑型数据项、`COMP`、`COMP-3`、`COMP-5`、`COMP-1`、`COMP-2` | ✔ |
| `DISPLAY`，从标准输入 `ACCEPT`，以及日期、日和时间的 `ACCEPT` | ✔ |
| 屏幕上的 `ACCEPT` 和 `DISPLAY`、`SCREEN SECTION`、`CALL X"AF"` | ✔ 在终端上，或使用输入描述中的 `keys` |
| `INSPECT`、`STRING`、`UNSTRING`、`CLASS`、`PROGRAM COLLATING SEQUENCE` | ✔ |
| 内部函数 | ✔ 不包括 `EXCEPTION-STATUS` 和 `EXCEPTION-FILE` |
| 开关 | ✔ 使用 `compile --switches` |
| 对字面量或对字母数字数据项中的名称 `CALL`、`CANCEL`、`LINKAGE SECTION`、嵌套程序、`GLOBAL`、`COMMON`、`INITIAL` | ✔ 适用于一起编译的程序，以及输入描述中说明的程序，`BY REFERENCE`、`BY CONTENT`、`BY VALUE`、`OMITTED` 和 `RETURNING`（也包括 Micro Focus 的调用约定 1024）、`RECURSIVE` 和 `LOCAL-STORAGE`，也可以通过指向程序的指针；`run` 执行的条件 `IS OMITTED` 被拒绝，并给出其页面（HRLHLHPDF60L） |
| 程序的 `ANY LENGTH` 形参 | ✔ 与 `cobaltite run` 相同，用于被其他程序调用的程序（[说明](../../using/any-length.md)） |
| Micro Focus 的用户函数，`FUNCTION-ID` | ◐ 与 `run` 相同：在同一源文件中，位于程序之前（[用户函数](../../using/functions.md)） |
| Micro Focus 的 `ENTRY` | ◐ 与 `run` 相同，也可以带 `USING`，拒绝的也相同（[mfunit.md](../../execution/mfunit.md#entry)） |
| 顺序文件、行顺序文件、相对文件和索引文件：`OPEN`、`CLOSE`、`READ`（下一条、上一条、按键）、带 `ADVANCING` 的 `WRITE`、`REWRITE`、`DELETE`、`START`、`UNLOCK` | ✔ 也包括 Micro Focus 所有版本（fhform、BKFHFHORGSS004）和 GnuCOBOL 的 `ORGANIZATION RECORD SEQUENTIAL`，以及 GnuCOBOL 的 `BINARY SEQUENTIAL` 和 `RECORD BINARY SEQUENTIAL`。Micro Focus 的 `BINARY SEQUENTIAL` 是记录顺序文件，使用 `RM"ANSI"` 时是行顺序文件（HRLHLHDRMF01U904）；级别 1 到 3 没有它；`LINAGE`、长度存放在数据项中的记录、说明性过程（包括文件所在程序的外层程序中的 `USE GLOBAL` 说明性过程）、`EXTERNAL` 文件、`INITIAL` 程序中的文件，以及位于 `LINKAGE SECTION` 中、位于 `LOCAL-STORAGE SECTION` 中、被 `OCCURS DEPENDING ON` 移位或位于指针所指记录中的名称、FILE STATUS、RELATIVE KEY 或记录长度，它们在使用时才被找到，与解释器的做法相同 |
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
| `EXEC SQL`，包括 `PREPARE`、`EXECUTE`、游标、`DESCRIBE`、`SQLDA` 和 `WHENEVER` | ✔ 使用输入描述，其中写明了[它给出的结果](../../using/input/sql.md#sql)，与 `run --input` 相同 |
| `EXEC CICS` | ◐ 使用输入描述，与 `run --input` 相同；如果新链接级别上的某个程序的存储仍带有 `COMMAREA`，或其地址已被给出，`LINK` 会以不支持为由结束运行（参见 [native.md](../../translation/native.md)）；`START` 启动的任务在第一个任务之后执行，与 `run` 相同；功能传送和容器的代码页与 `run` 相同。在 `CHARSET"EBCDIC"` 下只运行字符仅为名字和 CICS 设定的文本的命令，EIB 为 EBCDIC，以及到只有描述说明的程序的 `LINK` 和 `XCTL`，其值转换为 EBCDIC 后放入；其余拒绝（[CHARSET"EBCDIC"](../../execution/cics.md#charsetebcdic)） |
| DL/I | ◐ `EXEC DLI` 使用输入描述，与 `run --input` 相同，PCB 作为第一个程序的参数，以及 `CALL 'CBLTDLI'` 和 `CALL 'AIBTDLI'`，其实参中[只有调用用到的字节](../../using/input/README.md#只填了一部分的-io-区)需要有值；`ISRT` 中 `F` 与 `L` 并用而没有页面说明哪个算数时被拒绝（`UDL005`） |
| `JSON GENERATE`、`JSON PARSE`、`XML GENERATE`、`XML PARSE` | ✔ 与 `run` 中相同 |
| 面向对象 COBOL | ◐ Micro Focus 的用 COBOL 编写的类，带类库的 Base 和 Behavior，以及 `NIL` 和空对象引用所指的 NilObject，CharacterArray、ByteArray、各集合类和内在数据的类，还有类扩展、类的 `PROCEDURE DIVISION`（设置其类对象的数据）和 `WITH DATA`，以及 SortedCollection、Callback、entryCallback、Filename 和带 Base 的 "raiseException" 的 ExceptionManager（运行库调用它们的排序方法、方法、程序和异常处理程序），与 `run` 相同；与 `run` 一样拒绝：`METHOD-ID` 中 `OBJECT` 段的 `STATIC`、`EXTENSION`、`REDEFINE` 和 `ASYNC`，并默认拒绝与超类的 `PRIVATE` 方法同名的方法（[列表](oo-micro-focus.md#方法和-invoke)，HRLHLHPDFX06）；执行时拒绝：Callback 或 entryCallback 的 "invoke" 的 `RETURNING` 后不是对象引用的数据项；编译时拒绝：`run` 执行的条件 `IS INSTANCE OF`（HRLHLHPDF60M）。IBM ✘ |

在 Linux 和 Windows 上测试过，参见 [native.md](../../translation/native.md#windows)。在 Linux 上，COBOL 85 测试套件中，按 `IBM` 的规则，全部 392 个程序都能编译；按 `GC` 和 `ISO:1985` 的规则，403 个中有 395 个能编译，只有通信模块的 8 个除外，它们需要输入描述；每个程序给出的报告都与 `cobaltite run` 给出的相同。

## 与什么做了比较

| 内容 | 比较对象 | 结果 |
| --- | --- | --- |
| 语法树 | Java 版 Koopa，在 COBOL 85 测试套件上 | 相同，已记录的更正除外 |
| `GC` 的严格模式 | GnuCOBOL 3.2，在其自身的测试套件上 | 对它能编译的程序中的 7 个提出异议 |
| `GC` 的记录布局 | GnuCOBOL 3.2，随机记录中的 12,266 个数据项 | 无差异 |
| 数据项在哪里被使用 | `cobc -Xref`，NIST 套件的 423 个程序 | 129,223 个引用中约 97 % 相同；其余做了抽样检查 |
| 按 `GC` 执行程序 | GnuCOBOL 3.2，179 个含算术运算、字符串和 `SEARCH` 的随机程序 | 39,402 行输出，无差异；不包括 GnuCOBOL 的错误，参见 [fuzz_cobc.rs](../../../../crates/cobaltite-interp/examples/fuzz_cobc.rs) |
| `GC` 的索引文件和相对文件、`SORT` 和 `MERGE` | GnuCOBOL 3.2，为其编写的 8 个程序 | 相同，上文提到的错误以及未定义的内容除外 |
| 按 `IBM` 执行程序 | 带 `-std=ibm` 的 GnuCOBOL 3.2，同类程序 | 在两者规则相同之处相同；未与 IBM 的编译器做过比较 |
| 按 `ISO:1985`、`IBM` 和 `GC` 执行程序 | COBOL 85 测试套件（NIST），403、392 和 403 个自检程序 | 全部执行到底：`ISO:1985` 通过 9,582 项测试，无失败；`IBM` 通过 9,435 项，无失败；`GC` 通过 9,546 项，失败 35 项，失败之处是 GnuCOBOL 的做法与标准不同。对 `IBM` 另有 11 个程序被略过，因为它们属于 IBM 没有的模块；[详情](#cobol-85-测试套件) |
| 翻译为 Java | `cobaltite run`，1,300 个含算术运算和 `MOVE` 的随机程序，1,900 个含 `PERFORM` 和 `GO TO` 的，200 个含记录、`CALL` 和文件的，300 个含嵌套程序和共享参数的，300 个含 `OCCURS DEPENDING ON` 的，300 个含长度不同记录的；按 `GC` 的规则，250 个含商的，150 个含长度不同记录的，100 个含带键文件的，8,900 条含没有精确结果的函数的语句（对 `IBM` 也有 8,900 条），500 个对这些函数使用极端值的，以及含算术运算、文本、控制流、记录和嵌套程序的各约 100 个 | 相同；对于在返回之前再次被执行的 `PERFORM`，结果与 GnuCOBOL 3.2 相同 |

语法的消息也做了比较。“Incomplete parse” 和 Koopa 一样报在最后一个匹配成功的记号之后，这可能比无法解析的文本早几行，例如段落名后的句点。所以命令行还会给出那段文本的开头（“The text which could not be parsed starts at 9:5.”），编辑器和语言服务器则把错误标在那里。

### COBOL 85 测试套件

该套件的所有程序都会执行到底，每个失败的测试都连同原因列出。

- `apps/cobaltite-cli/tests/nist.rs` 执行这些程序；调用方式写在它的开头，结果在它旁边 `tests/nist` 中的表格里。
- `tests/nist/dialects.tsv` 说明哪些程序适用于哪些方言。
- `tests/nist/failures.tsv` 列出每个必然失败的测试及其原因。驱动程序会将它与报告比较：失败但不在其中的测试算作错误，在其中却没有失败的测试也算作错误。

| `--dialect` | 程序 | 通过的测试 | 失败 |
| --- | --- | --- | --- |
| `ISO:1985` | 403 | 9,582 | 0 |
| `IBM` | 392 | 9,435 | 0 |
| `GC` | 403 | 9,546 | 35 |

`ISO:1985` 是该套件所针对的方言。另外两个是编译器，可以与标准有所不同。

按 `IBM` 时略过 11 个程序：根据其 Language Reference 的附录 "Industry specifications"，它们属于 IBM 编译器没有的可选模块。`cobaltite` 拒绝它们。

- 通信模块的 7 个程序。
- 调试模块第 2 级的 4 个程序，其中 `USE FOR DEBUGGING` 用于数据项（DB201A）、文件（DB202A、DB203A）或 `CD`（DB205A），而不只是过程。

按 `GC` 有 35 个测试失败，因为 GnuCOBOL 3.2 在默认配置下并不做标准所要求的事，而 `GC` 应当做它所做的事。用它编译时，同样的测试也失败。使用 `cobc -std=cobol85` 时，关于段的 31 个通过，另外 4 个同样失败。

| 测试 | 标准 | `cobc -std=default` 和 `GC` | 规则 |
| --- | --- | --- | --- |
| 31：SG102A 1、SG103A 3、SG201A 23、SG203A 4 | 编号从 50 起的段，每次控制从另一个段转入时都恢复到初始状态。被 `ALTER` 改过的 `GO TO` 重新转到它原来的目标 | 保持 `ALTER` 留下的状态 | `run.independent-segments` |
| 3：NC204M | `ACCEPT` 会继续读入更多行，直到数据项（这里为 200 个字符）填满 | 只读一行。于是后面两个测试得到本该给第一个测试的行 | `run.accept` |
| 1：SM206A | `COPY` 的 `REPLACING` 也作用于调试行中的词 | 在此之前就把这样的行当作注释 | 无：取决于方言 |

在[标准文本](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf)中，第一条在第 XVI-2 页，第二条在第 VI-71 页，第三条在第 XII-4 页。

## 平台

| | 命令行 | 桌面应用程序 |
| --- | --- | --- |
| Windows 11，x64 | ✔ | ✔ |
| Linux | 未试过 | 未试过 |
| macOS | 未试过 | 未试过 |
