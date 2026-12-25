# 用于试验的程序

本文是英文版 [`docs/ai/corpus.md`](../../ai/corpus.md) 的翻译，以英文版为准；译自提交 `78f4056`。

改动前后用来试验的公开 COBOL 仓库。

相关：[performance](../execution/performance.md) · [compatibility](../dialects/compatibility/README.md) · [文档目录](../README.md#文档目录)

除了本仓库的测试数据之外，改动还会在来自公开仓库的 COBOL 程序上试验：在改动前后检查 1393 个文件，每一条新出现或消失的消息都会被查看。它们不属于本仓库；各有其自己的许可证。需要时请重新克隆：

| 仓库 | 提交 |
|---|---|
| <https://github.com/shamrice/COBOL-Examples> | `5c6dc7ceda` |
| <https://github.com/gaessaki/COBOLCalc> | `3e4af9afba` |
| <https://github.com/nuranjanagit/COBOL_TANDEM_CONVERSION-NURANJANA> | `a239740119` |
| <https://github.com/ojunkes/CobolWeb> | `2f49e78311` |
| <https://github.com/shreemithran/Hp-NonStop-Bootcamp> | `bfe7940e68` |
| <https://github.com/IBM/IBM-Z-zOS> | `b92569eeaa` |
| <https://github.com/wenhan-sqs-org/NetCobol-scan> | `797e0d3e5c` |
| <https://github.com/angeloa/TANDEM-COBOL> | `96c386d3f0` |
| <https://github.com/aws-samples/aws-mainframe-modernization-carddemo> | `59cc6c2fd7` |
| <https://github.com/cicsdev/cics-async-api-credit-card-application-example> | `c32c52fcfd` |
| <https://github.com/cicsdev/cics-banking-sample-application-cbsa> | `6727d03718` |
| <https://github.com/cicsdev/cics-genapp> | `f6f3f4b258` |
| <https://github.com/ve3wwg/cobcurses> | `fffa1142c1` |
| <https://github.com/Apress/cobol-VB-on-.net> | `1113fe35af` |
| <https://github.com/neopragma/cobol-check> | `c79624bd28` |
| <https://github.com/openmainframeproject/cobol-programming-course> | `780b1c9624` |
| <https://github.com/neopragma/cobol-samples> | `11ad5f8c9f` |
| <https://github.com/bpdts/cobol-task> | `4e96e4960b` |
| <https://github.com/neopragma/cobol-unit-test> | `8e2c04fc8c` |
| <https://github.com/IBM/dbb-zappbuild> | `796f48dd82` |
| <https://github.com/OlegKunitsyn/fuji-bitwise> | `eb305ac50c` |
| <https://github.com/OCamlPro/gnucobol-contrib> | `789bc95d2d` |
| <https://github.com/debinix/openjensen> | `62cf0e3bc4` |
| <https://github.com/darmin/sample-mainframe-repo> | `61e51d123a` |
| <https://github.com/rsduapitue-del/visual-cobol> | `f35f2820bf` |
| <https://github.com/walmartlabs/zFAM> | `f57e36adec` |
| <https://github.com/IBM/zopeneditor-sample> | `8f9835308d` |

对于 Micro Focus，还有数据集 [X-COBOL](https://doi.org/10.5281/zenodo.7968845)，其中有 84 个公开仓库的 COBOL 文件。其中 `abrignoli/COBSOFT` 的是为 Micro Focus 编写的 45 个程序，带有屏幕和索引文件。除一个以外都可以解析：使用 `--dialect MF`，并在 `-I` 之后给出该文件夹本身。

下面这些也是为 Micro Focus 编写的。第一个远比其他的大，有 4520 个文件。并非所有仓库都有许可证，因此其中的任何内容都不得复制到本仓库中。

| 仓库 | 提交 |
|---|---|
| <https://github.com/shujuuu/kello> | `c73a3c9860` |
| <https://github.com/pingleware/apac-accounting-code> | `bee104c735` |
| <https://github.com/ssalvatella/CitaME> | `1ba1cd156b` |
| <https://github.com/RoySpino/InGen_Soda_Machine> | `511b1365e4` |
| <https://github.com/paolopig/cobol_vs> | `e0e86e9793` |
| <https://github.com/petli/VisualCobolCodeExamples> | `2f49a144a5` |
| <https://github.com/10thTARDIS/COBOL_Projects_Spring_2017> | `f056f335ba` |
| <https://github.com/alto4/CobolFinalProject> | `20afc20d64` |
| <https://github.com/smitpatelx/cobol_project> | `f643b5eba6` |
| <https://github.com/kiranhexaware/visual-cobol-qa-2> | `a1dfc46457` |
| <https://github.com/brokenprogrammer/CobolGL> | `ddbbc3660e` |
| <https://github.com/cledirjusto/cobol> | `3a83d6b247` |
| <https://github.com/hpaluch/cobol-demoseq> | `3f6256ad37` |

`kello` 的程序使用 Dialog System 的词汇：例如 `MOVE-OBJECT-HANDLE` 这样的语句，由拷贝簿 `DSLANG.CPY` 用 `INVOKED AS` 定义。只有借助该拷贝簿才能解析它们：使用 `--preprocess`，并在 `-I` 之后给出文件夹 `src/copybook_files`、`CPY` 和 `CPB`。1417 个中有 1414 个可以解析，其余 3 个是同一个文件的副本，其中部分内容被覆盖了。随 Micro Focus COBOL 提供的 `DS-CNTRL.MF` 是内置的。还有一些其他拷贝簿也不在该仓库中。

在“手册未规定的行为”策略的任何级别下，它们的解析结果都相同，但调用原型中的 `INVOKED` 是未规定点 `UCA017`（见[未规定行为](../unspecified-behaviour.md#registered-points)）：`check` 默认拒绝 `DSLANG.CPY` 的原型，`--unspecified UCA017=unguaranteed` 则接受它们并给出警告。

`apac-accounting-code` 的程序来自两个时期。文件夹 `New Development` 之外的 717 个中有 703 个可以解析。其余 14 个有错误：拼错或缺少的单词、多余的句点、写错列的文本。在 `New Development` 中是 339 个中的 108 个：其余程序中有 211 个，许多行的文本从错误的列开始。

重现方法：

    cobaltite check --preprocess -I <folder of the file> -I <folders with copybooks> \
        --encoding windows-1252 --format FIXED|VARIABLE|FREE <file>

格式因文件而异：选用使未知文本最少的那种（`cobaltite unknown`）。存放拷贝簿的文件夹大多名为 `cpy`、`copy`、`copybooks`、`cpy-bms` 或 `copylib`，位于程序所在文件夹的旁边。不是完整程序的文件被排除在外。

GnuCOBOL 的规则也在其测试套件中的程序上试验（GnuCOBOL 3.2 源代码中的 `tests/testsuite.src/*.at`）：即 `AT_CHECK` 期望编译器返回 0 的那些 `AT_DATA` 部分，共 1257 个程序。在 cobc 位于路径中时，下面的命令列出 `check` 在 cobc 能编译的那些程序中报告的内容：

    cargo run -p cobaltite-semantics --example compare_cobc -- --names <folder>/*.at

这些程序带有它们在测试套件中的选项和拷贝簿。在这些选项中，我们的检查把 `-std=ibm` 当作 `--rules GC,GC+IBM`，`-std=mf` 当作 `GC,GC+MF`，`-fintrinsics` 当作规则 `names.intrinsics`，`-fhp-octal-literals` 当作 `types.hp-octal-literals`，`-freserved-words` 当作 `names.reserved-words`，`-fregister` 当作 `names.registers`，`-freserved` 和 `-fnot-reserved` 当作 `[names.words]`。在 cobc 能编译的 1255 个程序中，有 16 个报告了问题（参见 [todo.md](../../todo.md#data-of-gnucobols-test-suite)）。C 的 `long` 的大小取决于运行 cobc 的计算机：`GC-LP64`，在 Windows 上为 `GC-LLP64`。

## 实际项目中的程序（2026-12-19）

**用户用自己的 263 个 Micro Focus Pro\*COBOL 批处理程序试运行：29% 原样被接受，打上六个本地补丁后达到 98%。** 这些程序不在本仓库中。他们发现的问题，先按手册（Micro Focus、Pro\*COBOL、Oracle）确定，再改动代码，并附上写明页码的测试；手册没有说明的，在查过手册后拒绝。

- 源代码为 Shift_JIS，`PIC N` 为 Shift_JIS 双字节字符。
- 运行命令为 `cobaltite run --dialect MF --encoding Shift_JIS --preprocess --sql oracle:19 --precompiler-option MODE=ORACLE`，启用 cargo 特性 `oracle`，连接 Oracle XE 21c，作为进入真正测试环境前的检查。
- 不含 CALL 的 97 个程序中 96 个、含 CALL 的 98 个程序中 85 个运行到结束。
- 一个批处理主程序在 19 个测试周期中的 12 个给出了预期的错误消息；另有 1 个只因发现 B1 而不同：“no data found” 之后 SQLERRMC 为空，现在已经设置（[input.md](../using/input/README.md)，“no data found” 的 SQLERRMC）。
- 第一次核对（2026-12-19，对照代码和 Pro\*COBOL 12.2 指南日文版）覆盖了他们 17 项发现（A1 至 A6、B1 至 B5、C1 至 C6）中的 5 项：A1、A6、B1、B2 以及 C1 中关于别名和提示的部分成立；C1 中关于没有冒号的部分不成立。
- 他们测得的内存（COPY 展开后每个单词约 1.1 KB）已减少四分之一：见 [performance.md](../execution/performance.md#包含大量-copy-的程序的内存2026-12-21)。
