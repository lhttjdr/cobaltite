# 语言参考和语法图

[English](../../../dialects/compatibility-notes/diagrams.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility-notes/diagrams.md)

本文是英文版 [`docs/dialects/compatibility-notes/diagrams.md`](../../../dialects/compatibility-notes/diagrams.md) 的翻译，以英文版为准。

属于 [版本表的注释](README.md)。相关：[文档目录](../../README.md#文档目录)

<a id="micro-focus-diagrams"></a>

## Micro Focus：语言参考和语法图

对 Micro Focus，语法依据的是这里有的语言参考（见最后一列）中读过的部分：带图标的 586 个方言框，以及语法所引用的规则。3.0 到 11.0 的全部语法图都已与语法对照（见下文），所以它们的语法依据手册；2.1 到 2.3 Update 2 的每张图也都与规格对照过；2.1 之前仍是“部分”。这些行的格子为什么是 ◐，见注 ⁴ 到 ⁶。

3.0 到 11.0 不缺书：日文的完整语言参考都在。12.0 有英文的语言参考（`visual-cobol-12.0-en`，935 个主题）。

3.0 之前的语言参考。它们的语法图都是 GIF 图片、扫描件或 PDF 中的绘图，不是 3.0 以后的文本形式；2.1 到 2.3 Update 2 的图已转写（每个家族都列出它们、为它们另有规格，或写有 `before:`；见下文）；其余的只转写了级别 12 的九张图（[下文](#级别-12-的图)）：

- `MF:LEVEL-1`：LEVEL II COBOL，语言参考有两份扫描件（`level-ii-cobol/`：1984 年 2 月，1985 年 5 月）。图中的 OCR 文本是乱的。
- `MF:LEVEL-2` 到 `MF:LEVEL-9`：这里没有语言参考，查过的档案中也没有（见 `reference/` 的 README），用浏览器搜索也没有找到（[证据](../../evidence/README.md#browser-search-t0435)）。只有级别 1 到 10 的保留字，来自 HP MPE/iX 5.0 重印的 COBOL for UNIX 语言参考（`cobol-for-unix-hp-mpeix-5.0/`，只有几页）。
- `MF:OC-4.1`（级别 10）：`object-cobol-4.1/` 有语言参考各章（37 页），520 张图中有 210 张；`object-cobol-developer-suite-4.1.40/` 27 页，521 张中有 134 张；`object-cobol-4.1.20-unix/` 18 页，315 张中有 1 张；`object-cobol-developer-suite-4.2/` 7 页。
- `MF:NE-3.0`、`MF:NE-3.1`、`MF:SX-2.0`、`MF:SX-2.2`（级别 11）：`net-express-3.0/` 27 页，525 张图都没有；`net-express-3.1/` 28 页，389 张中有 50 张；`server-express-2.0/` 28 页，390 张中有 68 张；`server-express-2.2-sp1/` 27 页，389 张都没有；`server-express-2.2-ja/` 完整的语言参考（118 页，544 张图）；`net-express-3.0-ja/` 日文 Net Express 3.0 J 的完整语言参考及其补充主题（678 页和 171 页的 PDF，语法图画在其中；其文本没有 Unicode 映射，因此按页面阅读），尚未转写。amc 上 Server Express 2.0 J 的语言参考与 `server-express-2.2-ja/` 字节相同，因此没有新的图（[证据](../../evidence/README.md#browser-search-t0435)）。
- `MF:NE-4.0`、`MF:NE-5.0`、`MF:NE-5.1`、`MF:SX-4.0-SP1`、`MF:SX-4.0-SP2`、`MF:SX-5.0`（级别 12）：`net-express-4.0/` 26 页，378 张图中有 3 张；`net-express-4.0-ja/bklr.pdf` 日文 Net Express 4.0 J 的完整语言参考（741 页，2003 年 5 月，含语法图；文本同 3.0 J），尚未转写；`net-express-5.0/` 418 页，图不在；`net-express-5.0-ja/lrpubb.pdf`（日文，222 页）；`net-express-5.1-wp1/` 完整的语言参考（832 页，图是指向 Rocket 网站的链接）；`server-express-4.0-sp1/` 完整的语言参考（395 页），页面引用的语法图都在；`server-express-4.0-sp1-ja/` 日文的完整版本（119 页，432 张图，缺 9 张）；`server-express-4.0-sp2/` 有英文和日文（`classic/lr…`）；`server-express-5.0/` 406 页，454 张图中有 3 张；`server-express-5.0-ja/` 和 `server-express-5.1-ja/` 是日文的完整版本（各 287 页、512 张图）；`server-express-5.1-wp2/` 完整的语言参考（832 页，图是链接）。
- `MF:SX-1.0`（这里的资料都没说它的级别）：`server-express-1.0/` 有 22 页语言参考，340 张图都没有。Server Express 2.0.11 SP1：27 页，389 张中有 112 张。
- `MF:LEVEL-13` 到 `MF:LEVEL-15`：这里没有语言参考，查过的档案中也没有，用浏览器搜索也没有找到（[证据](../../evidence/README.md#browser-search-t0435)）。
- `MF:VC-2.1`、`MF:VC-2.2`、`MF:VC-2.2-U1`、`MF:VC-2.2-U2`、`MF:VC-2.3`（级别 16 到 18）：日文的完整语言参考（436、436、428、425、425 页），以及英文的 Enterprise Developer 2.1（886 个文件）。3.0 的 592 个语法图规格中，有 267 个在五个版本中的图片字节与 3.0 完全相同，16 个是另一张图，其余的在 2.x 没有的页面上，或者 2.x 页面引用了但没有的图。
- `MF:VC-2.3-U1`、`MF:VC-2.3-U2`（级别 18；`MF:LEVEL-18` 代表 VC-2.3-U2）：Enterprise Developer 2.3 Update 1 和 2 以及 Visual COBOL 2.3 Update 2 的日文语言参考（456、457、464 页；`enterprise-developer-2.3-u1-ja`、`enterprise-developer-2.3-u2-ja`、`visual-cobol-2.3-u2-ja`，[证据](../../evidence/micro-focus.md)）。多数页面显示 2.3 的图，部分显示 3.0 的图，由 3.0 的规格写明；语法需要区分时，其标记写明产品，如 `MF<VC-2.3-U1`（[strict-mode.md](strict-mode.md#micro-focus-2x)）。

所以 2.1 之前的 Syntax 格子仍为 ◐（“部分”），所有级别的严格模式也仍为 ◐。2.1 到 2.3 Update 2 的每张图都已与规格对照，其句子与之后的版本一样计入覆盖率；2.3 有一张网站不提供的图（GUID-F6C97724）。

- 页面画出该图的版本由家族的规格列出。若某个家族列出了这七个版本之一的之前和之后的版本却没有列出该版本，测试 `diagrams_of_micro_focus` 就失败；它还打印其中每个版本被多少个家族列出（2.1 和 2.2 为 678 个中的 549 个，2.2 Update 1 为 560 个，2.2 Update 2 为 566 个，2.3 为 574 个，2.3 Update 1 为 576 个，2.3 Update 2 为 578 个）、多少个家族从更晚的版本开始，以及多少个在此之前已结束。
- 其余家族（2.3、2.3 Update 1 和 2 为 103、101 和 99 个）都从更晚的版本开始，并写有 `before:`。它们在 ED23U2 和 VC23U2 中的页面要么不存在（65，其中网站上有一页，即 GUID-A20DC585），要么显示字节与 3.0 相同的图（20），要么是 2.x 托管代码的表达式页面（GUID-CF8F85BD，17），其 `before:` 写明了这一页。
- 在 2.1、2.2、2.2 Update 1 和 2.2 Update 2 中，其余家族（129、129、118 和 112 个）也都从更晚的版本开始。网站上该版本没有它们的页面（逐页查询，2026-12-25），或者该页面与 3.0 的同一页面显示的相同且该家族在 3.0 之后才开始，或者显示列出该版本的其他家族的图或不显示图（托管代码的表达式页面、RM/COBOL 的页面、XML GENERATE、术语表）。除下面所列的重画外，这四本书中没有一张图的字节属于不列出该版本的规格。
- 向网站逐页查询（2.1 至 2.3 Update 2）找到三个文件夹中缺少的页面：PERFORM 的 JVM 页面 GUID-A20DC585 在 2.1 至 3.0 中画出字节与 4.0 相同的 GUID-F6C97724（ED23 不提供该图），所以该规格列出 2.1 至 4.0；2.3 的 ATTACH 和 DETACH 页面画出字节与 3.0 相同的 GUID-75666983 和 GUID-DB8D444E，所以这两个规格列出 2.3；HRLHLHPDF60F 在 2.1 至 2.2 Update 1 中没有图，从 2.2 Update 2 起是 3.0 的 gif，与 HRLHLHPDF607IMG 的 `before:` 所说一致。
- RM/COBOL 2.0 版一章的 VALUE OF LABEL 子句（HRLHLHDRMF01U906 上的 `HRLHLHDRMF03IMG`，2026-12-25 下载）是一个独立的家族，到 2.2 Update 2 为止：2.3 没有这一页。它列在 `lists/old.tsv` 中。
- 字节不同的图是用日文重画的，大多在一页给出整章的页面上：`atamso01.gif` 到 `atamso12.gif`（HRLHLHDMSO01）、`atadgi01.gif` 到 `atadgi03.gif`（HRLHLHDDGI01）、`lrpdf605.gif` 和 `lrpdf607.gif`（HRLHLHDPF608），以及 2.1 到 2.3 Update 1 的 `lrpdf307.gif`、`lrpdf308.gif`（HRLHLHPDF402）和 `lhxmls01.gif`、`lhxmls02.gif`、`lhxmls09.gif`、`lhxmls13.gif`（HRLHLHXMLS01 等）。各规格的 `#` 行写明其图画的内容。
- 2.1 至 2.2 Update 2 还有：过程部首部的格式 1 和 3，`HRLHLHPDF603IMG` 和 `HRLHLHPDF625IMG`（HRLHLHDPF602），语法与 GUID-429DB6B2 和 GUID-A39F9673 相同；以及 RM/COBOL 2.0 版一页整章（HRLHLHDRMF01）的 `atarmf01.gif` 到 `atarmf08.gif`（即 Server Express 4.0 SP2 至 5.1 的图，2026-12-25 下载），语法与各格式的页面相同。
- 2.2 Update 2 的英文 PERFORM 页面 GUID-FF194F09 画出的 GUID-C3B69CFA 和 GUID-D82F2E72 字节与 4.0 不同：是 3.0 的 PERFORM（没有内联声明，EXIT 是 UNTIL 的选项之一），即 lrpdfb14 至 lrpdfb16 所转写的。
- 在 2.2 Update 2 中，`atarmf06.gif` 和 `atarmf07.gif` 仍有 POS，而重画的页面 HRLHLHDRMF01U915 和 U916 与 3.0 一样去掉了它；2.2 Update 2 的规格依从这些页面。
- 其中两张与该格式的页面不同，规格依从该页面：`atamso04.gif` 在 HRLHLHDMSO04IMG 写标识符的地方写的是整数，`atadgi03.gif` 在 `USING` 之后没有省略号。
- ED23 和 ED23U1 还提供一个英文页面 GUID-FF194F09，画的是 4.0 的 `PERFORM` 图（GUID-C3B69CFA、GUID-D82F2E72、GUID-4FAFD785）。它们的日文页面 HRLHLHPDFB01 画的是 3.0 的图，规格依从后者，与 2.2 Update 2 的英文页面的处理相同。
- 插图（`lrclan02.gif` 等、流程图 `lrpdfc01.gif`）、勾号（`lhglos01.gif`）、截图、2.1 和 2.2 的导航箭头（`a_left.gif`、`a_right.gif`）以及语言参考以外页面的图（DB2、OpenESQL Assistant、2.1 新增的功能）都不是语法。

### 语法图如何检查

Enterprise Developer 11.0 的语法图（544 个，加上第五批发现的 JVM COBOL 参考中的 84 个，共 628 个；Visual COBOL 11.0 相同）按章与语法对照。每个图还各转写一次为规格，由测试 `diagrams_of_micro_focus` 与语法对照（`crates/cobaltite-parser/tests/diagrams/`，格式见其中的 README）：

- 它的各版本的级别接受每个分支、可选项和重复。
- `FLAG` 报告经过一个它没有任何图标的框的部分。
- 只有解析器一点也没有跳过的句子才算接受。语法中的恢复 `-->` 跨过的文本被标为 water，不产生任何消息，所以测试把它算作失败（2026-12-18）。

这样找到了以前未经解析就通过的句子：

- Micro Focus 中，现已加入语法：`SELECT` 的 XML 形式（`LINE` 不带 `ADVANCING`，`ADDRESS` 不带 `OF`，`CHECK` 不带 `VALIDITY`，HRLHLHXMLS01）；句点前没有条目的 `CONSTRAINTS`、`REPOSITORY` 和 `I-O-CONTROL`，以及每个约束后的句点（HRLHLHPDF202IMG、HRLHLHPDF211IMG、GUID-C9A2889E）；`DG` 的 `DATA SIZE` 和 `INDEX SIZE`（HRLHLHDDGI01U905、U906）。
- Micro Focus 中，现在拒绝，写成 `known: ... | refused`：只带一个数据名或字面量的 `VALUE OF`，以及没有 `LINAGE` 的 `TOP` 或 `BOTTOM`，HRLHLHPDF301IMG 到 303IMG 这样画，但子句自己的页面不这样画（HRLHLHPDF417IMG、HRLHLHPDF321IMG）；只属于 `DIALECT"RM"` 的 `SELECT` 中的 `CODE-SET`（GUID-B364669E）。
- IBM 中：不带 `IS` 的 `UPSI-0` 到 `UPSI-7`，以及 `SD` 中的 `VALUE OF`、`LINAGE` 和 `CODE-SET`（SC27-8713-03 第 125 和 183 页）。

### 运行时给出的字符串的语法图

其中 6 个画的是程序在运行时给出的字符串，属于 `run-time` 类：`NUMVAL` 和 `NUMVAL-C` 的参数（HRLHLHPDF735IMG 到 HRLHLHPDF739IMG），以及 `CONTROL` 子句的数据项（GUID-895E0A58，和 `DIALECT"RM"` 的 GUID-EE1CD0E2）。它们的规格用 `check:` 代替程序中的位置：每个句子交给运行时，运行时必须接受；每个 `wrong:` 字符串（图画不出的）必须被拒绝。这样的图算作已转写：它的规格固定了运行时对每个句子的处理，接受，或以某个理由拒绝。

- `NUMVAL` 和 `NUMVAL-C`：检查的是解释器和原生代码运行时中的 `TEST-NUMVAL` 和 `NUMVAL` 的值，`cobaltite-java` 的测试 `arguments_of_numval` 把同样的字符串交给 Java。这样发现两个连在一起的逗号（如 `1,,234`）曾被接受，而每个逗号都应在数字之间；现已拒绝。
- `CONTROL`：检查的是 ACCEPT 和 DISPLAY 所用的、对数据项中单词的读取。页面列出的子句的单词都接受。以下几个拒绝，各写成 `known: ... | refused` 并附理由：
  - `ECHO`、`GRID`、`LEFTLINE`、`OVERLINE`、`PROTECT` 和 `TAB`，屏幕节不实现它们的子句；
  - 单独的 `BLANK` 和 `ERASE`，因为它们的子句带 `LINE` 或 `SCREEN`、`EOL` 或 `EOS`（HRLHLHPDF505、HRLHLHPDF50A），没有页面说明单独一个词做什么；
  - `DIALECT"RM"` 的 `WINDOW-CREATE`、`WINDOW-REMOVE` 和 `CONVERT`，因为 GUID-728852C4 没有说明窗口是什么，而 `CONVERT` 的输入转换是 RM/COBOL 的 `ACCEPT` 的转换（其 Language Reference 12，p. 259），屏幕节不做。

外部浮点数据项的 PICTURE 字符串（HRLHLHPDF401IMG）转写为一个 PICTURE 字符串的各部分。解析器接受任意 PICTURE 字符串，由分析按 Micro Focus 和 IBM 的规则检查其形式：尾数前和指数前各有一个符号，尾数 1 到 16 位数字且有一个小数点，指数为 `99`（HRLHLHPDF40G 的规则 12；Enterprise COBOL 6.4 语言参考第 214 页）。GnuCOBOL 还接受其他形式，如 `9(3)E+99`。`FLAG` 不报告这种形式，因为它不查看 PICTURE 字符串的内部。

### 被跳过的文本是错误

恢复本身现在在所有方言中都是错误（2026-12-18）。ENVIRONMENT DIVISION 各段落（`SPECIAL-NAMES`、`I-O-CONTROL`、`CONSTRAINTS`、`CLASS-ATTRIBUTES`、`ASSEMBLY-ATTRIBUTES`、`SOURCE-COMPUTER`、`OBJECT-COMPUTER` 以及各节的正文）和 `FD`、`SD` 条目末尾的 `-->` 跳过的内容，由分析报告为“... is not known in ...: the grammar skips it”，程序因此被拒绝（`crates/cobaltite-semantics/src/water.rs` 中的 `skipped`，cobaltite-semantics 的测试 `water`）。

在此之前先列出了被跳过的文本（`COBALTITE_WATER=report`）：

- COBOL 85 测试套件的程序按 GnuCOBOL、IBM 和 1985 年标准编译时的形式中：一处也没有（NIST 测试中的 `water_of_the_recovery`，在 `COBALTITE_GOLDEN=full` 下检查确实没有）。
- golden 程序中：只有 IX302M、NC174A、NC254A、RL302M 和 SQ302M 有，它们的原始源程序含有占位符 `XXXXX053` 和 `XXXXX090`，必须先替换才能被任何编译器接受。

所以没有哪个能被其编译器接受的程序有被跳过的文本，也就没有要补的语法缺口。

### 进度

- 11.0：已转写 628 个中的 628 个（100%，2026-12-17），以测试的输出为准。
- 12.0：加上 `lists/b12.tsv` 的图，654 个中的 654 个（2026-12-20）；其页面的每张语法图都有带 12.0 的规格（[注 4](strict-mode.md#micro-focus-12)）。
- 只有 Visual COBOL 和 Enterprise Developer 3.0 到 10.0 才有的语法图（列表为 `lists/old.tsv`，其中 338 个是语法）也已转写，并带有各自的版本，使规格给出每个级别的语法：338 个中的 338 个（100%，2026-12-17），以测试的输出为准。其中 5 个与 11.0 中相同的图一样是 `run-time`：3.0 和 4.0 中 `NUMVAL` 和 `NUMVAL-C` 的实参（lrpdf735、lrpdf736、lrpdf738、lrpdf739），与 11.0 的相同；以及 `CONTROL` 子句的数据项（lrpdf510），单词比 5.0 起的少，颜色只用整数。
- 第一次清点的 442 个图已全部对照。

### 11.0 各部分带来的改动

**数据部**（含屏幕节），77 个图，已全部转写（2026-12-17；规格在 [mf/](../../../../crates/cobaltite-parser/tests/diagrams/mf/)，测试 `diagrams_of_micro_focus` 全部通过）。因此修改的有：

- `EXTERNAL` 的 `AS`，原来语法不接受（HRLHLHPDF316IMG，该子句唯一的图，文件和数据通用：`AS` 带 `ISO2002` 和 `MF`，`BY` 带 `MF`）；
- 重复的 `OCCURS`，即数组的数组（HRLHLHPDF333IMG）；
- 屏幕项的 `LINE`、`COLUMN`、`FOREGROUND-COLOR` 和 `BACKGROUND-COLOR` 中带限定或下标的名字，以及不带符号、只有名字的 `LINE`（HRLHLHPDF519IMG、HRLHLHPDF508IMG、HRLHLHPDF512IMG、HRLHLHPDF503IMG）；
- 值前没有 `CHARACTER` 的 `PROMPT`，以及没有 `RECORDS` 或 `CHARACTERS` 的 `BLOCK CONTAINS`，现在会报告（HRLHLHPDF524IMG、HRLHLHPDF312IMG）；
- `CUSTOM-ATTRIBUTE` 的图标 `NET` 和 `JVM`，`EVENT` 的图标 `NET`（GUID-BAE7479C、GUID-2A637728）。

屏幕节里带 `MF` 的框不需要单独的标记：屏幕节本身的框带 `XOPEN` 和 `MF`，而 FLAG 的方言里没有只有 `XOPEN` 没有 `MF` 的。

**过程部的第一部分**（部标题、条件、函数、`ACCEPT`、`ADD` 和托管代码的语句），108 个图，已完成（2026-12-17）。因此修改的有：

- 不带 `ON` 也不带 `END-SYNC` 的 `SYNC`（`END-SYNC` 可省略），以及遍历集合的 `PERFORM VARYING` 中 `VALUE` 写在 `KEY` 之前（GUID-B920BABB、GUID-4FAFD785）；
- Micro Focus 的 `ACCEPT ...FROM ENVIRONMENT`，即 Enterprise Developer 4.0 到 11.0 的格式 6（GUID-8DFE6307），语法原先只给 `DIALECT"ACU"`；
- 不带 `KEY` 的 `ESCAPE`，以及格式 3 的其他操作数之后的异常短语，现在对 Micro Focus 报告（HRLHLHPDF803IMG）；
- 空括号的 `RANDOM`（HRLHLHPDF745IMG）和 `PERFORM ...FOREVER` 现在只属于 GnuCOBOL，因为 Micro Focus 的手册里都没有（`FOREVER` 查过：Enterprise Developer 和 Visual COBOL 3.0 到 11.0、Net Express 3.0 到 4.0、Server Express 2.0 的 `PERFORM`，这个词只作为 ISO2002 的 `RETRY` 短语出现）；
- `FRACTION-PART`、`LENGTH-AN`、`DECLARE` 和 `INSTANCE OF` 的图标 `MF`，集合的 `CREATE` 和 `RESET`、`PERFORM` 的集合与资源形式，以及过程部标题中代替 `USING` 的 `GIVING`、参数和返回项之后的 `AS`、`YIELDING` 的图标 `NET` 和 `JVM`（GUID-A39F9673）；
- `ACCEPT` 格式 4 中框为 `MF` 的 `COL`（HRLHLHPDF804IMG）。

未修改：只有一条语句、没有 `END-PERFORM` 的内联 `PERFORM`，11.0 的语法图没有画出，但对 Micro Focus 保留，因为 Enterprise Developer 和 Visual COBOL 3.0 以及 Net Express 3.0 到 4.0 有一条带 `MF` 图标的语法规则：写了语句时可以省略 `END-PERFORM`。

**从 `ALTER` 到 `XML` 的语句**，108 个图，已完成（2026-12-17）。因此修改的有：

- 除 `EXEC` 外也接受 `EXECUTE`（HRLHLHPDF924IMG、HRLHLHPDF906IMG）；
- 调用原型的 `ENTRY` 中不带 `BY` 的 `DELIMITED SIZE`（HRLHLHPDF902IMG）；
- `DISPLAY` 的 `MODE IS BLOCK` 和 `ENTRY` 现在按图中的框报告（HRLHLHPDF822IMG、HRLHLHPDF902）；
- `INVOKE` 中不带 `OF` 的 `LENGTH`，一个 `BY CONTENT` 或 `BY VALUE` 之后的所有操作数都按该方式传递，以及 `AS OBJECT` 对 2002 标准报告（HRLHLHPDF922IMG）；
- 同步数据项的 `OPEN` 在非 Micro Focus 方言下报告（HRLHLHPDFA12IMG）；
- `CHAIN ...USING` 在 `OMITTED` 之前可以不写 `BY REFERENCE`，且至少要有一个操作数（GUID-0A73140E）；
- `SET SIZE OF` 可以为每一维给一个值（GUID-C49355E8），`SET CONTENT OF` 中可以用括号分出子数组（HRLHLHPDFC03）；
- 线程的 `START` 中 `BY`、`INTO` 和 `BY` 可省略（HRLHLHPDFC45IMG）；
- 没有过程的 `XML PARSE` 可以出现在任何语句之前（HRLHLHPDFC48IMG）；
- 只有 `COMMIT`（HRLHLHPDF815IMG）；
- `EXHIBIT` 的 `NAMED` 和 `CHANGED` 对所有操作数只写一次，GnuCOBOL 则可以在每个操作数之前写（HRLHLHPDF12907IMG）；
- `GIVING` 只能在 `EXIT PROGRAM` 之后（HRLHLHPDF911IMG）；
- `GO TO` 的多个过程名只能与 `DEPENDING` 一起（HRLHLHPDF913IMG、HRLHLHPDF914IMG）；
- 图标：`WHEN` 之后没有语句，`SEARCH` 为 `MF`，`SEARCH ALL` 为 `VSC2` `MF`（HRLHLHPDFC05IMG、HRLHLHPDFC06IMG，放大三倍后读取）；`INVOKE` 中框为 `MF` 的部分（HRLHLHPDF922IMG）；`SET ...TO TRUE` 或 `FALSE` 的多组，`MF` `JVM` `NET`（GUID-5A2A8882）；没有 `OR` 的 `UNSTRING`，`OSVS` `MF`；`CALL` 的 `BY CONTENT` 之后的字面量、表达式和 `LENGTH OF` 为 `VSC2` `MF`，标识符为 `ANS85`（GUID-53ED6D97）；`NEXT SENTENCE` 之后的 `END-IF`，`VSC2` `MF`（GUID-49AC93D0）；指针比较中的 `ADDRESS OF` 和 `NULL`，`VSC2` `MF`（HRLHLHPDF60E）。

`GO TO` 格式 1 的第二个选择框为 `MF`，`END-STRING` 为 `ANS85`，语法已有。

**第二部分（从 `READ` 起）：**

- 不带 `KEY` 的 `INVALID` 与 `NOT INVALID`：Micro Focus 现在在 `WRITE` 中（所有级别）和 `REWRITE` 中（级别 20 起）报告它们，因为这些图给 `KEY` 加了下划线（Net Express 3.1 的 lrpdfc34，Server Express 4.0 SP2 及 3.0 至 5.0 的 lrpdfc33 和 lrpdfc34，HRLHLHPDFC33IMG 和 HRLHLHPDFC34IMG；5.0 起的 HRLHLHPDFC03IMG，而 Object COBOL 4.1 至 4.0 的 lrpdfc03 没有下划线）。`DELETE`、`READ` 和 `START` 在所有版本中都不给 `KEY` 加下划线，与 1985 年标准一致（HRLHLHPDF818IMG、HRLHLHPDFB09IMG、HRLHLHPDFC17IMG）。
- 单独的 `END-READ` 或 `END-REWRITE` 由 `FLAG"ANS74"` 报告，因为 3.0 和 4.0 把它框为 `ANS85`（lrpdfb06 至 b10、lrpdfc03），尽管 HRLHLHPDFB06IMG 至 B10IMG 和 HRLHLHPDFC02IMG 画它时不带框。
- `FLAG` 现在报告键写在右边（`值 = 键`）的 `SEARCH ALL` 的 `WHEN`，它被框为 `OSVS`（HRLHLHPDFC06IMG）；键取自 `OCCURS` 的 `KEY` 短语，因为语法在 `WHEN` 之后接受任意条件。
- `SET`（HRLHLHPDFC03）中，不带 `OF` 的 `SIZE` 和 `CONTENT` 现在可以解析；只属于某一种写法的词带上了该写法的图标供 `FLAG` 使用：`ADDRESS OF`、`NULL` 和 `NULLS` 为 VSC2（写法 3），`ENTRY` 为 MF（写法 8），监视器的值为 MF，`=`、`SIZE`、`CONTENT`、字面量和算术表达式为 NET JVM（写法 18 至 21），`ON`、`OFF` 和 `TRUE` 为 ANS85。
- 只能靠名字的用途区分的写法，`FLAG` 按数据部中的用途区分：指针，带 `TO` 为写法 3（VSC2），带 `UP` 或 `DOWN` 为写法 5（ISO2002 MF）；过程指针为写法 8（MF）；对象引用为写法 9（ISO2002 MF）；事件、监视器、互斥体和信号量的指针为写法 10 至 17（MF）；条件值为写法 20（NET JVM）；只有一个名字、且该名字是数据项而不是文件的 `START` 是写法 3，即线程的 `START`（MF，HRLHLHPDFC45IMG）。写法 21（.NET 的数据项）没有用途能把它与写法 6 区分开，因此不加区分（这里不生成 .NET 代码）。画同样语法却没有图标的页（JVM COBOL 参考的 GUID-EB68BB01，标识符的 HRLHLHCLAN35IMG 和 HRLHLHCLAN36IMG）有已知行，FLAG 按 HRLHLHPDFC03 的框。
- `FLAG` 现在报告 `STOP RUN` 的 `GIVING` 和 `RETURNING`（写法 2，框为 MF，HRLHLHPDFC20IMG）以及 `STOP ITERATOR`（NET JVM，GUID-BA83AAC3）。
- `STRING` 中不带 `DELIMITED` 的组在产品 2.3 之前不接受（2.2 Update 2 同为级别 18，也不接受）。2.1 至 4.0 的 lrpdfc21 每组都画了 `DELIMITED`，但 2.3 至 4.0 的 JVM COBOL 参考把它画成可选（GUID-F9CE37EA，由 ED23 的页面 GUID-0BD5F787 引用），而级别接受任一页面所有的语法；5.0 起的 HRLHLHPDFC07 把不带它的最后一组框为 ANS85 ISO2002 MF。
- `SORT` 的 `DUPLICATES` 之后的 `IN` 和 `ORDER` 各自可省略（HRLHLHPDFC15IMG、HRLHLHPDFC16IMG；原来是一个方括号）。
- `UNLOCK` 之后的 `RECORD` 或 `RECORDS`，以及 `UNSTRING` 中分隔符之间的 `OR`（框为 OSVS MF），从级别 20 起可以省略，因为 3.0 和 4.0 的 lrpdfc26 和 lrpdfc27 把它们画成必需的（5.0 起的 HRLHLHPDFC26IMG、GUID-A38A015F）。
- Enterprise Developer 3.0 和 4.0 较窄的 `XML PARSE`（lrpdfc48，`PROCESSING PROCEDURE` 必需）有自己的规格，因为 Visual COBOL 3.0 和 4.0 画的是 5.0 起的 HRLHLHPDFC48IMG。

**标识部、环境部、编译组和编译指示语句**，72 个图，已转写并完成（2026-12-17）。因此修改的有：

- `APPLY REORG-CRITERIA` 的 `TO` 和 `ON` 可省略，因为它们没有下划线（HRLHLHPDF211IMG）；
- `SEQUENCE` 结束 `OBJECT-COMPUTER` 的计算机名（HRLHLHPDF203IMG、HRLHLHPDF204）；
- 类里的运算符、迭代器、枚举、委托、值类型和属性对 FLAG 来说是 `NET` 和 `JVM`，与顶层一样；
- `FUNCTION-ID` 前的标识部标题属于该函数，而不是一个没有 `PROGRAM-ID` 的程序（HRLHLHPDZ118IMG）；
- 整个省略标识部是 `MF`，现在对 ISO2002 会报告（HRLHLHPDZ113IMG）；
- 没有句点的 `CONSTRAINTS ...IMPLEMENTS` 列表不再吞掉 `END CLASS` 的 `END`（HRLHLHPDF212IMG）；
- FLAG 按各页的图标覆盖在程序之前读入的编译指示语句，因为它标记方言没有的一切语法（HRCDRHCDIR39）：`EJECT` 和 `SKIP1` 到 `SKIP3` 为 `OSVS` `VSC2` `MF`（HRLHLHCOMP0P、HRLHLHCOMP0Q），`TITLE` 为 `VSC2` `MF`（HRLHLHCOMP0R），`$DISPLAY`、`$IF`、`$ELSE`、`$END` 和 `$REGION` 为 `MF`（HRLHLHCOMP0K 到 HRLHLHCOMP0N、GUID-9D3EA245），`>>DEFINE`、`>>IF` 和 `>>EVALUATE` 为 `ISO2002` `ENT` `MF`（GUID-1A4F8633、GUID-FA468BC8、GUID-6AF0F900），`JAVA-CALLABLE` 和 `JAVA-SHAREABLE` 为 `ENT` `MF`（9.0 的 GUID-A5EBE446），`REPLACE` 为 `ANS85`（HRLHLHCOMP03）；
- 空的编译组，或只有指令的编译组，对没有 `ISO2002` 和 `MF` 的 FLAG 方言（GUID-2E962680）以及 GnuCOBOL 不针对某个词地报告，因为 cobc 3.2 两者都拒绝（"PROGRAM-ID header missing"）；
- `>>IF` 同一行里条件之后的文本，Micro Focus 现在会报告，因为该指令独占一行，text-1 从新的一行开始（GUID-FA468BC8）；
- 作为条件的布尔字面量 `>>IF B"1"`（GUID-0A232387），原先被当作未知条件，现在会被解析并求值；
- `COPY ...REPLACING` 的操作数可以是带限定或下标的标识符，对所有方言都是，因为标准也有（HRLHLHCOMP02IMG）；
- `LEADING` 和 `TRAILING` 的图标 `ISO2002`、`MF`；
- 编译组中的第二个源单位，现在对 ANS85、COBOL370、OS390 和 ENTCOBOL 报告，以及没有源单位的编译组，对 Micro Focus 和 2002 年标准接受（HRLHLHPDF101）；
- `END OPERATOR` 后的运算符（HRLHLHPDF102；HRLHLHPDF101 的格式没有它，所以可以省略）；
- `END STATIC`，`CLASS-ID` 的 `STATIC`、属性子句和 `USING`，`METHOD-ID` 的 `SYNC`、`EXTENSION`、访问修饰符、`REDEFINE`、`ABSTRACT`、`FOR`、属性子句和 `USING`，`INTERFACE-ID` 的属性子句和 `USING`，以及 `CONSTRAINTS`、`CLASS-ATTRIBUTES` 和 `ASSEMBLY-ATTRIBUTES` 的图标 `NET`、`JVM`；
- `REPOSITORY` 中各说明符的图标；
- `LOCK MODE` 的 `EXCLUSIVE`、`ROLLBACK`（`MF`）和 `MULTIPLE`（`ISO2002`），以及拆分键的 `=`（`MF`）和 `SOURCE IS`（`ISO2002`）（GUID-7691A938）；
- 省略配置节标题，`MF`（GUID-D063F048）。

未修改：

- 只有 `END PROGRAM name.` 的程序，图允许（HRLHLHPDZ113IMG），但仍然拒绝，因为 program-name-1 是它之前的 Program-ID 段落声明的名字（HRLHLHPDF102；Net Express 4.0 的 `lrpdf1` 中的 End Markers）。
- `BASIS`、`DELETE`、`INSERT`、`-INC` 和 `++INCLUDE` 仍然只在提供它们的指令（`PREPROCESS(BASIS)`、`LIBRARIAN`、`PANVALET`）下有效。
- `>>DEFINE` 的 `OFF OVERRIDE` 语法图里没有，但它无论如何都归入未知指令。
- 委托在一个图里带 `NET` 和 `JVM`，在其他图里只带 `NET`，FLAG 的方言无法区分这两者。

这些图与语法的其他差异都以 `known:` 写在规格里，各带说明它的页面。按页面：

- HRLHLHPDF101：`END FACTORY` 和 `END STATIC` 各自结束自己的部分（HRLHLHPDF102）；`CLASS-ID` 和 `INTERFACE-ID` 的 `USING` 为 `NET` `JVM`（CLASSIDID2010IMG、INTERFACEID2010IMG）；空的源是空的编译组，而不是空的程序。
- HRLHLHPDF102：FLAG"ANS74" 下没有 `END PROGRAM`，其标准没有结束标记。
- HRLHLHPDF209：`ASSIGN` 和 `FILE STATUS` 对所有文件是同一个子句，因为格式 1（HRLHLHPDF206IMG）把它们画在框外；`PASSWORD` 需要保留它的 OSVS、DOSVS 或 VSC2；`LOCK MODE` 和 `SHARING` 不按组织区分。
- HRLHLHPDF20A 和 HRLHLHPDFX01：`APPLY` 和 `REMARKS` 需要保留其单词的指令（HRLHLHARES01U005）。
- HRLHLHPDFX04：`STATIC` 只对托管 COBOL 保留。
- HRLHLHCOMP0D 到 HRLHLHCOMP0I：`BASIS`、`DELETE`、`INSERT`、`-INC` 和 `++INCLUDE` 需要 `PREPROCESS(BASIS)`、`LIBRARIAN` 或 `PANVALET`（HRLHLHCOMP0C、HRCDRHCDIRB7），设了这些指令就接受（`(with …)`）；`-INC` 和 `++INCLUDE` 包含其文件，在源程序外设了 `PREPROCESS(BASIS)` 时 BASIS 机制编辑程序；5.0 之前是点 `UDI069`（[BASIS 机制](../../using/input/README.md#the-basis-mechanism)）。

**语言的概念（第 1 部）和第 3 部的追加主题**（报表编写、调试、分段、双字节字符、面向对象 COBOL 与 XML 的扩展、其他方言），77 个图，已完成，并已全部转写为规格，77 个（2026-12-17）。因此修改的有：

- 限定符之后以算术表达式作下标，此前只有不带限定符的名字可以，现在与后者一样对 ANS85、COBOL370、OS390 和 ENTCOBOL 报告（HRLHLHCLANU045F002、HRLHLHCLAN26IMG）；
- 内联方法调用的参数可以是 `OMITTED`（HRLHLHCLAN33IMG）；
- Micro Focus 的 `ADDRESS OF PROGRAM`，也可用在 `EVALUATE` 中和 `INITIALIZE` 的 `BY` 之后，不含该页没有的 `PROCEDURE` 和 `FUNCTION`（HRLHLHCLAN36IMG）；
- 声明节标题中的段号，以及 `USE FOR DEBUGGING` 至少要有一个操作数（HRLHLHDEBU04IMG、HRLHLHPDF601IMG）；
- `CLASS-OBJECT` 之前的部标题（HRLHLHOOXT05IMG）；
- `INVOKED` 必需而 `AS` 可省，`OR` 之后也一样（HRLHLHOOXT08IMG；语法原来正好相反），带 `FUNCTION` 的签名不定义语句；
- 报表组中 `DISPLAY` 之前可省略 `USAGE`，那里的 `SIGN` 必须有 `SEPARATE`（HRLHLHRWRI21IMG、HRLHLHRWRI0Y）；
- FLAG 对没有 `MF` 的方言报告 Micro Focus 的面向对象语法（类控制段、类中的 `OBJECT SECTION`、`WITH DATA`、`CLASS-ID` 的 `EXTERNAL` 和 `EXTEND`、`CLASS-OBJECT`、类体内的方法、作为方法名的字面量、内联调用；HRLHLHOOXT01IMG 至 09IMG），以及 `IDENTIFIED BY`，`MF`（HRLHLHXMLS04IMG）；
- 字面量 `N` 和 `NX`（`ISO2002` `MF`）、`U` 和 `UX`（`ENTCOBOL` `MF`）以及双字节字符的 `N`（`VSC2` `MF`）（HRLHLHCLAN31IMG、HRLHLHCLAN32IMG、GUID-384CA591、GUID-9CE96DF9、HRLHLHDBCS01IMG）；
- `DISPLAY-1`（`VSC2` `MF`）以及 `NCHAR` 和 `JAPANESE`（`MF`）（HRLHLHDBCS02IMG、HRLHLHEDBC01IMG）；
- 数据名的相对下标（`ANS85`）现在对 ANS74 报告，而索引名的相对下标属于 1974 年标准，不报告；`(DN2 + DN3)` 是算术表达式，不是相对下标（GUID-651DDF89）；
- FLAG 对没有其页面图标 `OSVS` 和 `VSC2` 的方言报告 `READY TRACE` 和 `RESET TRACE`（HRLHLHDEBU08、HRLHLHDEBU09），与其他编译器指示语句相同。

报表编写的文件描述和 `CODE` 的框（HRLHLHRWRI01IMG、HRLHLHRWRI05IMG）放大三倍后可以读清，与语法一致。RM/COBOL 和 BS2000 的 12 个格式设定被拒绝的方言，已知行固定了现在的结果：Micro Focus 的任何级别都不接受的句子为 refused，其余的由 FLAG 报告，因为它们的页面没有图标，而该语法只用于该方言（HRLHLHDRMF01、HRLHLHDSNI01）。用库名限定的文本名（HRLHLHCLAN22IMG）的格式下有图标 `MF` 和 `XOPEN`，但 `COPY` 的页面把它画在任何框之外（HRLHLHCOMP02IMG），FLAG 依从后者；已知行固定了这一不一致。

未修改：

- 报表组中 `BLANK WHEN` 的 `ZEROS` 有 `OSVS` 和 `MF` 而没有 `VSC2`，但带 `VSC2` 的 FLAG 方言都没有报表编写。
- RM/COBOL 和 BS2000 的格式属于 `DIALECT"RM"` 和 `DIALECT"BS2000"`，这两者被拒绝。两者按版本设置和启用什么、目前被什么拒绝：见[证据](../../evidence/micro-focus.md#mf-dialect-rm-bs2000)。
- 没有 `FUNCTION` 的名字只有在 `REPOSITORY` 段命名后才是函数，没有该段时仍是数据名（HRLHLHCLAN30IMG）。

### 其他标题下的图像

第二次清点在 11.0 的页面上又找到 121 个图像，它们在一般形式以外的标题下。这样 11.0 共有 544 个语法图：

- 95 个是可以与语法对照的语法图，它们也已对照（2026-12-17）；
- 7 个没有规则解析（RM/COBOL 的 `CONTROL` 控制项的内容，`NUMVAL` 和 `NUMVAL-C` 的参数格式，外部浮点数据的 PICTURE 字符串）；
- 19 个不是语法（流程图、插图、记法说明，以及两个不是图像的）。

这 95 个带来的修改：

- `CLASS-ID` 中的 `SERIALIZABLE`（GUID-FCE41781）；
- 参数、返回项和过程部首部参数的类型之后的数组类型，即带大小或 `ANY` 的 `OCCURS`（GUID-C37C8AC1）；
- 方法签名可以出现在 `METHOD-ID` 列表的任意位置（GUID-E8D2C1D1）；
- JSON 布尔值两个值之间的 `AND` 可以省略（GUID-003D2E80）；
- Micro Focus 的 `COPY ...JOINING` 中 `AS` 可以省略，且只有一个 `DISJOINING`（HRLHLHCOMP02，格式 3 和 4）；
- 常量中的 `DATE-COMPILED`（HRLHLHPDF40R）；
- 接口、对象或工厂的过程部中的说明部分（HRLHLHPDF615IMG）；
- `>>EVALUATE FALSE`，条件为假时执行该 `>>WHEN`（GUID-6AF0F900），原来把 `FALSE` 当作值来比较；
- `DECLARATIVES` 和 `END DECLARATIVES` 之后的句点必须写，语法原来允许 Micro Focus 省略，但没有图这样画（5.0 到 11.0 的 HRLHLHPDF601IMG 以及 3.0 和 4.0 的 `lrpdf601.gif` 都把它们画在框外）；
- 不带 `TO` 的 `EQUALS`（HRLHLHPDF621IMG）；
- `USE` 至少要有一个文件（HRLHLHPDFC28IMG 到 C30IMG）；
- `JSON GENERATE` 和 `XML GENERATE` 的 `WHEN` 之后只能是零、空格、低值和高值（GUID-27D6C615，GUID-846684AB）；
- 图标：不带句点的说明节首部为 `OSVS` `MF`，与其他节首部相同（HRLHLHPDF601IMG），XML 语法为 `MF`（HRLHLHXMLS01 到 13），现在 FLAG 会报告它们；
- `WRITE` 的 `POSITIONING` 现在只能是 `AFTER POSITIONING` 加标识符或整数再加 `LINES`（HRLHLHPDFC32IMG；Object COBOL 4.1 和 Net Express 3.0 到 4.0 的规则写作 "AFTER POSITIONING"）；
- 没有 `USE` 句的说明节按 HRLHLHPDF601 的规则处理：凡有这条规则的手册（Object COBOL 4.1、Net Express 3.0 到 4.0、Server Express 2.0 和 4.0、Enterprise Developer 11.0）都标为 `VSC2` `MF`，而图中的框只有 `MF`；现在 FLAG"VSC2" 不再报告它；
- 第一个节之前的段落与 `DECLARATIVES` 之后的段落一样报告，因为 HRLHLHPDF601IMG（以及 3.0 的 `lrpdf601.gif`）中带 `ISO2002` `OSVS` `VSC2` `MF` 的框在 `DECLARATIVES` 的方括号之外；分段的图（HRLHLHSEGM01IMG）把省略节首部框为 `OSVS` `MF`，但这里按一般形式处理。

未修改：

- 文件描述骨架中 `THREAD-LOCAL` 的框在格式 1 中为 `ANS85`（HRLHLHPDF301IMG），而在格式 3 和该子句的页面上为 `MF`（HRLHLHPDF303IMG，HRLHLHPDF40O）；语法保持 `MF`。
- 过程部首部格式 1 的 `RETURNING` 不加 `FLAG` 项。它的框读作 `RM`、`ENTCOBOL`、`VSC2*`、`OSVS`、`OS390` 和 `MVS`（Enterprise Developer 和 Visual COBOL 3.0 到 11.0 是同一张图），其中两个不是记法中的图标；而规则把程序中的 `RETURNING` 标为 `MF`（Net Express 3.1 和 4.0、Server Express 4.0）或 `ISO2002` `MF` `NET` `JVM`（11.0）。旧手册的图 `lrpdf603.gif` 在 Wayback Machine 中没有 Object COBOL 4.1、Net Express 3.0、3.1、4.0 或 Server Express 2.0、4.0 的存档（2026-12-17 查过）。

通用格式以外标题下的图中，以下几处也改动了语法（2026-12-17）：

- 常量表达式中的 `EXCLUSIVE` 可以不带 `OR`，因为 `OR` 没有下划线（GUID-B76959B4）；
- Microsoft COBOL 的位置指定、`ERASE` 以及 `EXHIBIT` 的操作数和 `UPON` 只在 `MS` 下才有（HRLHLHDMSO01U908、U910、U911），而 `LOCKING` 和 `START ...LOCK WAIT` 由各方言的 FLAG 报告，因为该章没有图标（U913、U914、U916）；
- Data General Interactive COBOL 的 `CALL PROGRAM` 在 `DG` 下才有（HRLHLHDDGI01U914、HRCDRHCDIR2O）；
- Siemens BS2000 COBOL 的 `VALUE` 书写形式 4 在 `BS2000` 下才有，`DIALECT"BS2000"` 会设置它（HRLHLHDSNI01U936）；
- `>>EVALUATE FALSE` 只有图标 `MF`（GUID-6AF0F900）；
- 标号声明有 `OSVS` 和 `VSC2`（HRLHLHPDFC0C）；
- 对顺序文件的 `WRITE` 的 `INVALID KEY`（`OSVS`、`VSC2`、`MF`）和 `TYPE` type-name（GUID-40C97453）由 FLAG 报告。

### 放大后读取的框

以前读不清的框放大三倍后重读：

- `COMPUTE` 的 `ROUNDED` 在 5.0 到 11.0 的图（HRLHLHPDF816IMG）中框为 `MF`，但 3.0 和 4.0 的 `lrpdf816.gif` 中没有框，而且它属于 1974 年标准，所以不加 `FLAG` 项。
- 以下与语法一致：配置节（GUID-D063F048：首部为 `MF`，省略该节和计算机段落为 `ANS85` `OSVS`，`REPOSITORY` 为 `ISO2002`）、行顺序文件的文件描述（HRLHLHPDF302IMG：整个格式为 `MF`，`ANS85` 的位置与格式 1 相同）和没有名字的数据项（GUID-BAE7479C：`ANS85`）。
- `SET ...UP BY` 中 `LENGTH OF identifier-4` 外面的括号（4.0 到 11.0 的 HRLHLHPDFC11IMG）不采用：同一页的规则以及 3.0（`lrpdfc11.gif`）、Net Express 3.1 和 Object COBOL 4.1 的图都没有括号。
- 屏幕项中不带值的 `LINE` 和 `COLUMN`（下一行或下一列）现在对没有它们的方言（包括 GnuCOBOL）会报告：只跟一个否定前瞻的标记不会被记录，所以改用 `%at` 形式。

### 过程部的句点

过程部（HRLHLHPDF601IMG、HRLHLHPDF602IMG）把段落名之后和节头之后的句点用虚线框起来，标 `OSVS`。没有任何记法说明虚线框：

- 11.0 的 HRLHLHNOTN，以及 Net Express 4.0 和 Object COBOL 4.1 的 lrfrnt，只说明了框、框上的图标和双线框。
- Server Express 4.0 SP2 的 lrpdf602.gif 画的是同样的虚线框，Net Express 3.0 和 4.0、Object COBOL 4.1、Server Express 2.0 的 lrpdf6 都没有提到省略句点。
- 两次网络搜索也没有结果（2026-12-17）。

因此语法保持原样：

- 段落名之后的句点只在语句之前可以省略，节头之后的句点在后续内容之前可以省略。
- FLAG"VSC2" 和没有图标 `OSVS` 的方言的 FLAG 都会报告。

过程部的头在书写形式 2 中框着 `MF`，只有在它之前没有任何部、并且该部以完结句开始时才可以省略（11.0 和 Visual COBOL 8.0 的 HRLHLHPDF601；Net Express 3.0 和 4.0、Object COBOL 4.1、Server Express 2.0 的 lrpdf6）。这样的程序在源的开头或 `END PROGRAM` 之后才收下，而在别的部之后省略头的过程部会被拒绝，以前的语法是收下的（2026-12-17）。

段号是整数字面量（HRLHLHSEGM01S008F001），所以节头省略句点后的段落名不再被当作段号。

### 仅 3.0 到 10.0 有的语法图

只有 Enterprise Developer 和 Visual COBOL 3.0 到 10.0 才有的图（第五批，2026-12-17）：464 张图。

- 10 张与 11.0 相同。
- 10 张取不到：3 个不是图，6 个是 Enterprise Developer 5.0 网站上没有的（见 reference/README.md），1 个是 Visual COBOL 8.0 的。
- 对照了 444 张，其中 21 张不是语法。
- 其中 84 张出自 Visual COBOL 8.0 的 JVM COBOL 参考，与 11.0 的图字节相同，只是本地缺了 11.0 的这些页面；它们是 11.0 的图，11.0 的总数因此是 628（544 加这 84）。

从旧图中为 Micro Focus 收下的：

- `GIVING` 前不写 `TO` 的 `ADD`：3.0 和 4.0 的 `lrpdf807` 把 “...TO” 框为 ANS85 OSVS，所以不写是 1974 年标准的写法，各版规则也都是把 `GIVING` 前的作用对象相加。
- `CALL [...AS] NESTED` 和 `CALL ...AS` 原型（3.0 的 `lrpdf829`，ISO2002 MF）。
- `SHARING WITH READ ONLY`（3.0 的 `lrpdf206` 到 `209`；4.0 起没有）。
- 在 `DATA DIVISION` 之后、位于最前面时省略工作存储节的节头，只在级别 20 和 21（5.0 到 7.0 的 GUID-CDE1F36E 把它的括号框为 MF，与 `DATA DIVISION` 和 `FILE SECTION` 相同）。部头也省略时，只在标识部或环境部之后接受（2026-12-25）：条目之前没有任何头的程序会从任何错误的条目开始。
- 方法中两个头都省略、条目紧跟 `METHOD-ID`、其后是 `LOCAL-STORAGE SECTION`：级别 10（Object COBOL 4.1）、20 和 21。级别 10 的证据是 Personal COBOL 1.1 的类库（guibase.cbl 的方法 "ConvertErrorCode"）；Object COBOL 4.1 的 lrcpro03 并未把节头框起。其后没有 `LOCAL-STORAGE SECTION` 时，这样的条目是托管 COBOL 的局部数据项。省略节头时，常量（78）可以是第一个条目。

不收的：

- `COMMUNICATION SECTION`，3.0 的概要提到它，但没有一版 Micro Focus 手册给出它的语法。
- 看来是画错的：`CHAIN` 中的 `literal SIZE identifier`（3.0；11.0 是 `integer SIZE integer`）、没有句点的 `END PROGRAM`（`lrpdf113`）、对象引用的 `SET` 中没有下划线的 `TO`、.NET 数据的 `SET` 中省略号放在发送项上。

其余与 11.0 相同、是其一部分，或只是图标不同。

### 按级别区分的语法（来自旧图）

3.0 到 5.0 的语法图与 6.0 到 11.0 不同之处，语法按级别区分（19 是 3.0 和 4.0，20 是 5.0，21 是 6.0 和 7.0，22 是 8.0 和 9.0），旧版规格中的 known 行也都成了断言。

级别 21 之前：

- `RELATIVE KEY` 只能紧跟在 `ACCESS MODE` 之后，且相对文件用 `RANDOM` 和 `DYNAMIC` 时必须写（`lrpdf208`，4.0 和 5.0 的 HRLHLHPDF208IMG）；
- `LOCK ON` 和 `ROLLBACK` 前必须写 `WITH`；
- `SUPPRESS` 可以写不带 `ALL` 的字面量，而 6.0 到 11.0 把 `ALL` 画为必需（GUID-7691A938）；
- 没有 6.0 才有的主键上的 `DUPLICATES` 和 `SUPPRESS`、`NO DUPLICATES` 以及 `GROUP-USAGE UTF-8`（HRLHLHPDF206IMG、GUID-7691A938、HRLHLHPDF422IMG）。

级别 20 之前：

- 只有 `SYMBOLIC CHARACTERS`，`NUMERIC SIGN` 没有 `LEADING` 也没有 `CHARACTER`，没有 `XML-SCHEMA`（`lrpdf204`，3.0 的 HRLHLHPDF205）；
- `RELEASE` 和记录的 `REWRITE` 的 `FROM` 后不能是字面量（lrpdfb11、lrpdfc40、lrpdfc02、lrpdfc03）；集合的 `REWRITE` 与其 `KEY` 字面量一样自级别 16 起可以：GUID-54161CCB 的示例自 2.1 起就有它，2.2 至 2.2 Update 2 的 COBCH1644（GUID-CE0C473B）称它为正确写法，2.3 起的 JVM COBOL 参考也画了它（GUID-7FC564F6），只是 2.1 至 2.2 Update 2 的图没有画；
- `METHOD-ID` 没有 `SYNC`、`STATIC`、`EXTENSION`、属性子句和 `USING`，访问修饰符、`FINAL` 和 `ABSTRACT` 只能写在 `IS` 之后（lrpdf109）。

3.0 和 4.0 的 lrpdfx03 虽然不画，级别 19 仍保留：

- `CLASS-ID` 的 `STATIC`、`PUBLIC`、`INTERNAL`、`IMPLEMENTS`、属性子句和不带 `IS` 的修饰符，因为 3.0 的托管 COBOL 参考的类头部有它们（GUID-44DDA603）；
- 文件描述中的 `THREAD-LOCAL`，lrpdf301 到 lrpdf303 虽然不画，3.0 和 4.0 的 `THREAD-LOCAL` 子句的语法规则 1 允许它（HRLHLHPDF40O）。

级别 20 起拒绝：

- `CLASS-ID` 中 `PARTIAL`、`FINAL`、`ABSTRACT` 前各写一个 `IS`，这是 3.0 和 4.0 的写法（lrpdfx03；5.0 到 11.0 在它们全部之前只写一个 `IS`，CLASSIDID2010IMG），但对象 COBOL 的 `IS FINAL IS ABSTRACT` 除外（HRLHLHOOXT02）；
- `METHOD-ID` 中的 `CUSTOM-ATTRIBUTE IS`（lrpdf109），它的位置由属性子句取代，而属性子句只有 `ATTRIBUTE`（GUID-AFDE1C5D、GUID-88EDFF44）。

没有头部和各部的程序在所有级别都接受，级别 19 也接受（3.0 的 lrpdf113）。

规则允许语法图省略的写法，在所有级别都保留：

- 不带文件名的设备名（11.0 的 HRLHLHPDF209：单独的 `DISK` 指 `VALUE OF FILE-ID` 所给的文件，否则为 file-name-1，关键字只在后面跟着名字时才被忽略）；
- `BINARY SEQUENTIAL`（3.0 的 GUID-C343BC7C 和 HRLHLHDRMF01U904）；
- 不带 `IS` 的 `FILE STATUS`（11.0 的 HRLHLHXMLS01 的例子）；
- `PICTURE SYMBOL`（3.0 的 HRLHLHPDF205 的规则）；
- 不带 `SEPARATE` 的 `NUMERIC SIGN TRAILING`（3.0 到 11.0 的 GUID-120E9C49）；
- `CONSTRAINTS`、`CLASS-ATTRIBUTES` 和 `ASSEMBLY-ATTRIBUTES`（3.0 到 11.0 的 GUID-5D2A7FDC）；
- .NET 的结束标记（3.0 的页面：HRLHLHCPRO01U944、HRLHLHPDFX11、HRLHLHCPRO01U992、HRLHLHPDFX13、HRLHLHPDFX12）；
- 不带名字的 `END METHOD`（GUID-123C80FB）。

`FLAG` 按级别取框：标记中的图标可以带级别（`ICONISO2002>=21`），语法图测试在规格各版本的最后一个级别上检查 `FLAG`。因此：

- `LOCK MODE` 在级别 21 之前框为 MF 和 XOPEN，从 21 起加上 ISO2002；
- 级别 21 之前，相对文件和索引文件的 `OPTIONAL` 以及不带 `ORGANIZATION` 的 `INDEXED` 框为 ANS85（从 21 起为 XOPEN），不带 `RECORD` 的 `ALTERNATE` 框为 OSVS、VSC2 和 MF；
- `WHEN SET TO FALSE` 在 19 框为 MF，从 20 起加 ISO2002，从 21 起加 ENT（HRLHLHPDF415IMG、GUID-EF1A710F）；
- `READ` 中的分割键在 19 框为 MF，从 20 起为 ISO2002 和 MF（`lrpdfb10`、HRLHLHPDFB10IMG）；
- `SET` 中不带 `OF` 的 `ADDRESS` 在级别 22 之前为 ISO2002 和 MF，因为 4.0 到 6.0 在格式 3 之外还有不给 `OF` 加下划线的格式 4（HRLHLHPDFC55IMG、HRLHLHPDFC10IMG）；格式 2 的 `FALSE` 在 19 和 20 只在格式的图标 ANS85 之下，从 21 起框为 MF、ENT 和 ISO2002（HRLHLHPDFC09IMG、GUID-5A2A8882）；
- `CLASS-ID` 的 `USING` 和 `METHOD-ID` 的 `REDEFINE` 在 19 不带框，只在页面的图标 ISO2002 和 MF 之下（lrpdfx03、lrpdf109），从 20 起框为 NET 和 JVM。

`FLAG` 不报告 `SET` 的格式 21（NET JVM，GUID-CAD90412），它设置 .NET 的数据项：只有 .NET 程序集的类型才能把它与格式 6（identifier-5 TO identifier-6，HRLHLHPDFC12IMG）区分开，而 Cobaltite 不读取这些类型；GUID-CAD90412 的规格中的 known 行固定了这一点。

只有 3.0 与 4.0 不同的地方（行顺序文件的格式也框了 ISO2002，`lrpdf207`；COMP-5 框为 MF、XOPEN 和 OS390），级别 19 也代表 4.0，`FLAG` 按 4.0。

### 级别 12 的图

级别 12 有九张图比后来版本的图画得少。它们作为单独的一本书转写（`crates/cobaltite-parser/tests/diagrams/mf12`，测试 `diagrams_of_micro_focus_level_12`），严格模式在级别 12 报告它们没有的语法（测试 `micro_focus_level_12_reports_what_its_pictures_do_not_draw`）。NE 5.1 指 Net Express 5.1 WrapPack 1，其图与 Server Express 5.1 WrapPack 2 的图字节相同。

| 页 | 图 | 级别 12 有的 | 在该级别报告的 |
| --- | --- | --- | --- |
| `lhpdf804`，`CALL` | `lhpdf810`（NE 5.1） | `BY VALUE integer-1 [SIZE IS integer-2]`，没有算术表达式 | 无：同一页的格式 2（`lhpdf829`）有算术表达式 |
| `lhpdf40q`，`USAGE` | `lhpdf413`（NE 5.1） | 2.1 到 3.0 的格式 | `POINTER TO`、`POINTER-32`、`UTF-8` 和字节数，与引入它们之前的其他级别相同 |
| `lhpdfb01`，`PERFORM` | `lhpdfb18`（NE 5.1） | `VARYING identifier-8 THROUGH identifier-9` | `KEY`、`VALUE`、`AS`、`AUTO`、`THROUGH` 之后的字面量、`PERFORM USING`；`VARYING ... FROM` 的 `AS` 也报告 |
| `lhpdfc03`，`SET` | `lhpdfc50` 到 `lhpdfc53`（NE 5.1） | `TO`，`SET CONTENT` 中只有字面量 | `=`，以及 `SET CONTENT` 中的标识符和表达式；不报告多个接收项，因为格式 6 和 9 有它们（`lhpdfc12`、`lhpdfc35`） |
| `lhpdfx03`，`CLASS-ID` | `lhpdfx03`（NE 5.1） | `AS`、`PARTIAL`、`FINAL`、`ABSTRACT`、`INHERITS`、`USING`，以及句点之后的 `CUSTOM-ATTRIBUTE` | `STATIC`、访问修饰符、`IMPLEMENTS` 和 `ATTRIBUTE`；在其他级别报告句点之后的 `CUSTOM-ATTRIBUTE` |
| `lhxmls01`，XML 语法的 `SELECT` | `lhxmls01`（Server Express 4.0 SP2 和 5.0、NE 5.1） | `CHECK VALIDITY` 从 5.0 起，`[NOT] LINE ADVANCING` 从 5.1 起 | 各自在其版本之前报告；不报告名字或字面量之前的 `LINE ADVANCING`，因为任何文件的 `ASSIGN` 都有它（`lhpdf206`） |

- 级别 13 到 15 在这里没有图，所以级别 12 缺少的语法中，`CLASS-ID` 的各项以及 `PERFORM VARYING` 的 `AS`，在那里不报告。有自己级别的语法则报告：`PERFORM VARYING` 的 `KEY` 和 `VALUE`（从 16 起）、`AUTO`（从 7.0 起）和 `THROUGH` 之后的字面量（从 9.0 起），`PERFORM USING`（从 2.2 起），`SET` 的 `=`（从 2.3 起）。12 之前的级别与级别 12 相同。
- `lhpdf80d` 的格式 4 `DISPLAY SUBWINDOW` 和 `DISPLAY WINDOW`（`lhpdf830`）不接受：只有 Net Express 5.1 WrapPack 1 画了这个格式，其页面没有任何相关规则，图中的花括号也没有闭合，因此无法得知哪些短语可以省略。带 `PREPROCESS"window1"` 的 `DISPLAY WINDOW` 是另一种语法（BKUIUIWNSYS003F003），予以接受（测试 `display_subwindow_of_lhpdf830_is_not_taken`）。

### 级别 11 和 12 的书

这些书中的图如果与后来版本的图相同，该级别就接受图中的全部语法。这些图已逐一与规格对照阅读，测试 `diagrams_of_micro_focus_levels_11_and_12_by_the_readings` 按各书的级别解析这些规格的每个句子：

| 书 | 版本 | 图相同的规格 | 句子 |
| --- | --- | --- | --- |
| Net Express 3.0 J | `MF:NE-3.0` | 298 | 2170 |
| Net Express 4.0 J | `MF:NE-4.0` | 329 | 1924 |
| Server Express 4.0 SP1 | `MF:SX-4.0-SP1` | 402 | 2993 |

- 不计入的句子：页面规则拒绝的，以及需要 `OSVS` 等指令的。
- 阅读结果是 `crates/cobaltite-parser/tests/diagrams` 中的表 `mf-ne30-ja-reading.tsv`、`mf-ne40-ja-reading.tsv` 和 `mf-sx40sp1-reading.tsv`。

下列语法在书中首次出现之前的产品中，由严格模式报告（测试 `micro_focus_syntax_by_the_books_of_levels_11_and_12`，其中写有页面）：

| 首个产品 | 语法 |
| --- | --- |
| Net Express 3.0 | `REPOSITORY`、`FLOAT-SHORT`、`FLOAT-LONG` |
| Net Express 3.1、Server Express 2.0 | `FUNCTION-ID`、`REPOSITORY` 中的 `FUNCTION`、过程部头中的 `OPTIONAL`、`WAIT`、启动线程的 `START`、数据项的 `THREAD-LOCAL`、线程的指针（`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER`、`THREAD-POINTER`） |
| Server Express 2.0.11 SP1、Net Express 4.0 | `RECURSIVE`、`COPY` 和 `REPLACE` 中的 `LEADING` 和 `TRAILING` |
| Net Express 4.0 | `USAGE NATIONAL`、`ANY LENGTH`、`INITIALIZE` 的 `FILLER`、`VALUE` 和 `DEFAULT`、对象视图（`AS`）、`FINAL`、`OVERRIDE`、`FACTORY` 和 `OBJECT` 的 `IMPLEMENTS`、`REPOSITORY` 中的 `PROGRAM`、`INHERITS` 后的多个类、表元素的 `VALUE ... FROM`、带 `AS NESTED` 或原型的 `CALL`、`INVOKE` 中的 `OMITTED`、作为 `CALL` 和 `INVOKE` 参数的算术表达式 |
| Server Express 4.0 SP1 | 页面上框为 `NET` 的语法：`USAGE` 的 `STRING`、`CHARACTER`、`OBJECT` 和 `CONDITION-VALUE`，`STATIC`、`DELEGATE-ID`、`PROPERTY-ID`、`ITERATOR-ID`，子句 `ATTRIBUTE` 和 `CUSTOM-ATTRIBUTE`，`TRY`，对集合的 `PERFORM VARYING ... THROUGH`，`REPOSITORY` 的 `DELEGATE` 和 `ENUM`；以及作为下标的算术表达式 |
| Server Express 4.0 SP2 | `XML GENERATE`、`ENUM-ID`、`VALUETYPE-ID`、`CLASS-ATTRIBUTES`、`INTERNAL` |
| Net Express 5.0、Server Express 5.0 | `PARTIAL`、`REDEFINE`、`PUBLIC`、`PRIVATE`、`PROTECTED`、`OPERATOR-ID`、`CONSTRAINTS`、`ASSEMBLY-ATTRIBUTES`，`USAGE` 的 `DECIMAL` 和 `EVENT` |
| Studio Enterprise Edition 6.0（级别 14） | `XML PARSE` 的 `RETURNING NATIONAL`（测试 `micro_focus_xml_parse_phrases_by_level_hrlhlhclanu020`） |
| Visual COBOL R4（级别 16） | `XML PARSE` 的 `ENCODING` 和 `VALIDATING`（同一测试） |
| 5.0（级别 20） | 级别 78 中的 `SIZE OF`、数值的 `LENGTH OF`、括号、`EXCLUSIVE OR` 和 `NOT`（测试 `micro_focus_level_78_expressions_from_5_0_hrlhlhpdf40r`） |

- `MF:SX-2.0` 代表 Server Express 2.0 及其服务包，所以接受 2.0.11 SP1 带来的语法。
- 托管语法的起始版本，取第一张在指令 `NET` 一列中列有该字的保留字表（lhares01）。`PROPERTY-ID`、`ITERATOR-ID` 和子句 `ATTRIBUTE` 不在级别 12 的这一列中：从第一个有这一列的产品起接受，那是可能的最早产品。

- 级别 11 只在指令 `ISO2000` 下保留 `FLOAT-SHORT`、`FLOAT-LONG` 和 `REPOSITORY`（`lrares`），所以定义了同名数据项的程序仍把它们当作名称。
- 算术表达式下标，是指除“名称加 `+` 或 `-` 加整数”以外带运算符的下标，例如 `E(J * 2)`，或 `K` 为数据项时的 `E(J + K)`。在 `REPOSITORY` 中列出函数的源程序里，带参数的名称可能是函数，因此不报告。
- 以下各项没有书能确定，所以仍然接受（[检索记录](../../evidence/micro-focus.md#mf-later-syntax-levels-11-12)）：
  - 级别 12 上没有 `PROCESSING PROCEDURE` 的 `XML PARSE`；
  - 级别 12 上不带 `AS` 的 `CALL` 中的算术表达式，只有原型的格式才有它。
- 被报告的形式可以改写成什么，见[用户指南](../../using/strict.md)。
- 没有找到级别 13 的书：这些短语在该级别上按级别 12 处理。
- 字母数字字面量的 `LENGTH OF` 在每个级别都接受：这个特殊寄存器后面可以跟字母数字字面量，并可设置级别 78 的值（Object COBOL 4.1 的 lrclan、2.1 的 HRLHLHCLANU020）。
- 2.1 到 4.0 的书（HRLHLHPDF40R）说明，级别 78 的值中不能使用括号，逻辑运算符也只列出 `AND` 和 `OR`。

### JVM COBOL 参考

11.0 的 JVM COBOL 参考的 84 张图为 Micro Focus 带来：

- 索引器，即带过程部头的 `INDEXER-ID` 和 `END INDEXER`（GUID-3148BD21）；
- 属性类型 `ATTRIBUTE-ID` ...`END ATTRIBUTE`（GUID-61E69698），以及属性中属性名前的 `NAME`（GUID-88EDFF44）；
- 属性的访问器前的 `PROCEDURE DIVISION` 两个词（GUID-DC9A6B61）；
- 签名中的 `YIELDING`（GUID-6B8BB4BF）；
- 过程部头中的 `PARAMS`（GUID-ED0FD1A6）；
- 省略 `IS` 的 `CONSTRAINTS`（HRLHLHPDF212IMG 中它也没有下划线），以及类型说明符（GUID-C9A2889E）；
- 带类型、`STATIC`、访问修饰符和属性的 78 层（GUID-AD6B1202、GUID-F371F594）；
- 表达式：不带类型或带 `SIZE` 的 `TABLE OF`、命名参数前的 `PARAM`/`PARAMETER` 和属性初始化前的 `PROP`/`PROPERTY`、`NAME OF TYPE ...`（单独一个成员的 `NAME OF` 仍是限定数据名）、`CONTAINS`、`AWAIT` 和 `INVOKE AWAIT`（NET）、`RUN` 和 `METHOD`（GUID-CF8F85BD）。

来自 Enterprise Developer 9.0、10.0 删掉的：`PERFORM` 中的 `THROUGH` 字面量、`VARYING ...UNTIL EXIT`、带多个声明或 `AUTO` 的 `USING`（GUID-0A827FF0），作为函数调用的节中的 `BY REFERENCE`、`VALUE` 或 `CONTENT`（GUID-507DB86F），以及参数化节整体（9.0 的 GUID-5F718DAC、GUID-7241BE36 和 GUID-B798A606，10.0 没有这些页面）。11.0 和 12.0 的英文页面重新画出了它们（GUID-4FAFD785、GUID-1C3D56C7、GUID-B01D26E1、GUID-BDFEB990），级别 24，所以级别 23（10.0）报告它们（标记 `MF<23 MF>=24` 和 `MF=23`），9.0 之前的级别也报告；测试：`micro_focus_by_the_jvm_cobol_reference`、`by_value_is_no_subscript`。GUID-0A827FF0 同样画出的 `PERFORM VARYING AUTO` 从 7.0 起就出现在示例中，10.0 也有（GUID-F371F594）。

- `IF` 中的 `OTHERWISE`（GUID-59F456BD）没有 `OSVS`、`DOSVS` 或 `VSC2"1"`、`"2"` 时不收：只有它们保留这个词（HRLHLHARES01U005，托管 COBOL 不保留），而需要某个词的语法只在该词保留时才有（HRLHLHNOTN）。
- 布尔项的 `COMPUTE`（HRLHLHPDF809 的书写形式 2）已经通过算术式的布尔运算符收下了。

已转写的还有：JVM COBOL 参考的 84 个图（2026-12-17）。它的页面不画框和图标，所以这些规格只检查 Micro Focus 接受每个句子（`flag: none`）；`FLAG` 由语言参考的图检查。因此修改的有：

- `ADD ...TO` 在 `GIVING` 前有多个操作数，`FLAG` 对没有 `JVM` 的方言报告（GUID-44434CA3）；
- 委托的 `RUN` 的参数，包括具名参数（GUID-23BEDA32）；
- 操作数前的 `AWAIT` 和 `RUN` 开始一个表达式，而不是名字；
- `SIZE OF` 的 `OF` 可省略（`ERROR` 前除外），其后可以是字面量（GUID-59636E7F）；
- `CLASS-ATTRIBUTES` 和 `ASSEMBLY-ATTRIBUTES` 中任意多个子句及其后的句点，空段落原先被当作 water（GUID-7F66976D、GUID-D063F048）；
- 属性和索引器中没有标题的局部数据项，与方法相同（GUID-CECE5B23、GUID-C995F192）；
- `INDEXER-ID` 没有名字，类型在前，手册的所有示例都这样写（GUID-DE841EF9）；
- 78 级字段名后的 `ATTRIBUTE` 和访问修饰符，原先被当作它的类型（GUID-DFCD0020）；
- 操作数前的符号可以重复（如 `- - ID1`，级别 16 起），`INSTANCE OF` 前可以是任何表达式（级别 19 起）（GUID-CF8F85BD）。

视为绘图笔误、并由规格的 `known` 行固定的有：

- `INSPECT ...REPLACING TRAILING` 中 `BY` 没有下划线（GUID-33597538；其他地方都有）；
- 方法签名中 `RETURNING` 的类型后的省略号（GUID-39FA2022；方法只返回一项）；
- 数据名后没有 `OF` 或 `IN` 的名字（GUID-A564417D；限定词需要它们，HRLHLHCLANU045）。

本参考从不加下划线的大写词（`NEW`、强制转换的 `AS`、`TYPE OF`、`METHOD`）视为必需。`ATTRIBUTE-ID` 的句点画在名字之后，写在各短语之后，与 GUID-88EDFF44 的示例相同；`CONSTRAINTS` 的句点没有画出，按该页示例和 HRLHLHPDF212IMG 写出。

这份参考的页面早于 8.0，8.0 只是把“マネージ COBOL リファレンス”改了名（3.0 的 GUID-8C5F2B20 链接到它们；2026-12-18）：

- spec 原写 8.0-11.0 的 89 张图中，81 张在 Visual COBOL 3.0 到 7.0 的页面中字节相同（RAISE 文在 4.0 除外，4.0 的页面画的是另一张图），所以 spec 改为 3.0-11.0，本书的所有级别都接受。
- 递归的 unary-expression 在 Enterprise Developer 2.1 的页面中就有（级别 16），任意表达式的 instance-of-expression 从 3.0 起（级别 19；2.3 没有）。
- `AWAIT` 和 `INVOKE AWAIT` 随 5.0 出现（级别 20；Cumulative Changes of Visual COBOL for Visual Studio 10.0，p. 45），`NAME OF` 以及 JSON 的 `CONVERTING`、`SUPPRESS` 短语随 8.0 出现（级别 22；Cumulative Changes 12.0，p. 41）：它们的 spec 写 `before: flagged`。

测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `micro_focus_managed_expressions_by_level` 和 `diagrams_of_micro_focus`。

### 按引入版本划分的语法

按引入它的版本划分的语法，依据各版本的变更列表（Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0），严格模式下在它之前的级别报告：

- 级别 18（2.2 Update 2，第 84 页）起：`XML GENERATE` 的 `NAME`、`TYPE` 和 `SUPPRESS`。
- 级别 19（3.0，第 68 页）起：`AS IF`，失败时给出 null 的转换，GUID-CF8F85BD 的 cast-expression 的正文提到它，图中没有。
- 级别 20（5.0，第 57 页）起：ISO 2002 的条件编译 `>>DEFINE`、`>>IF`、`>>ELSE`、`>>END-IF`、`>>EVALUATE`、`>>WHEN` 和 `>>END-EVALUATE`（3.0 和 4.0 没有 GUID-2C559AC9）。
  - 级别 11 和 12 接受其中除 `>>DEFINE` 以外的全部指令，以及 `>>REPOSITORY UPDATE`，因为这两个级别较旧的手册写有它们：Net Express 3.0 到 4.0 和 Server Express 1.0 到 4.0 的 `lrcomp`，Server Express 4.0 SP1 的 lhcomp04、lhcomp09 和 lhcomp0b，以及日文版 4.0 SP2。
  - `MF:NE-5.0` 和 `MF:SX-5.0` 报告它们，因为这两个产品的手册没有它们。Net Express 5.1 的手册也没有，但 `MF:NE-5.1` 与 `MF:LEVEL-12` 是同一个版本，所以接受。
- 级别 22 起，由 8.0（第 41 页）带来的：`JSON GENERATE` 和 `JSON PARSE` 的 `NAME` 中的 `OMITTED`；`SUPPRESS` 的 `WHEN` 短语和 `CONVERTING`（8.0 的 GUID-EA039140、GUID-B0078DBA 最先画出它们）；JVM COBOL 的 `NAME OF` 表达式（从这个级别起先于被另一个名字限定的名字尝试：`NAME OF TYPE ...`、`NAME OF` 成员）。
- 级别 22 起，由 9.0（第 37 页）带来的：带参数的节、对它们的 `PERFORM` 和作为函数调用的节，以及指令 `>>JAVA-CALLABLE` 和 `>>JAVA-SHAREABLE`。
- 级别 23（10.0，第 32 页）起：
  - `FREE ADDRESS OF`，虽然 10.0 和 11.0 的 GUID-AA225442 仍只画 `FREE` 数据名-1；
  - `JSON GENERATE` 和 `JSON PARSE` 中的 `ENCODING`，虽然 10.0 和 11.0 的 GUID-EA039140、GUID-B0078DBA 不画它，写法同 IBM Enterprise COBOL 6.4；
  - `FUNCTION-ID` 的 `ENTRY-NAME` 和 `ENTRY-INTERFACE`，10.0 只当作注释，Micro Focus 没有页面画它们，写法同 IBM Enterprise COBOL 6.4（其 Language Reference 第 95、97、114 页：`ENTRY-INTERFACE [IS] {STATIC | DYNAMIC | DLL}`、`ENTRY-NAME [IS] {COMPAT | LONGUPPER | LONGMIXED}`，顺序任意），IBM 也从 6.4 起。

无需标记：

- 6.0 的原生 COBOL 中数据项上的 `CONSTANT` 和 `DECLARE`（第 51 页），因为托管 COBOL 此前已有相同语法（2.0，第 101 页；2.2 Update 1，第 88 页），而程序是否为托管由指令 `ILGEN` 和 `JVMGEN` 决定，而不是由源代码决定；
- 6.0 的 `PIC U`（第 51 页），它在所有级别都被拒绝，因为不支持 `USAGE UTF-8` 的项；
- 9.0 的 ENTCOBOL 方言的用户定义函数（第 37 页），因为 3.0 起就画了 `FUNCTION-ID`（HRLHLHPDFX08）；
- 9.0 的调用 Java 静态方法，它是对字面量的 `CALL`；
- 9.0 的常量 `__unix`、`__windows`、`__dotnet`、`__jvm` 和 `__native`，它们是 `$IF` 中的名字（从 9.0 起，`__native` 总是有定义，因为在这里运行的程序是本机代码，测试 `compiled_as_native_code`；`__unix` 和 `__windows` 取决于规则所指的平台，没有给出平台时，含有它们且结果因平台不同的条件会被拒绝，消息说明如何给出平台，测试 `platform_constants_not_known`，两者都在 `crates/cobaltite-interp/tests/micro_focus.rs` 中；`__dotnet` 从不定义）。

内部函数按同样的变更列表：

- 级别 18 起（2.2 Update 2，第 84 页）：`ULENGTH`、`UPOS`、`USUBSTR`、`USUPPLEMENTARY`、`UVALID` 和 `UWIDTH`；
- 级别 21 起（6.0，第 50 页）：`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`HEX-OF`、`HEX-TO-CHAR`、`NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F` 和 `TRIM`，`TEST-DATE-YYYYMMDD` 和 `TEST-DAY-YYYYDDD` 也是（7.0，第 45 页）；
- 级别 22 起（8.0，第 41 页）：`COMBINED-DATETIME`、`FORMATTED-CURRENT-DATE`、`FORMATTED-DATE`、`FORMATTED-DATETIME`、`FORMATTED-TIME`、`INTEGER-OF-FORMATTED-DATE`、`SECONDS-PAST-MIDNIGHT`、`SECONDS-FROM-FORMATTED-TIME`、`TEST-FORMATTED-DATETIME` 和 `UUID4`。

测试：`micro_focus_by_the_list_of_changes`。

托管 COBOL 按级别：

- 级别 12 起：`ENUM-ID`、`DELEGATE-ID`、`VALUETYPE-ID`、`PROPERTY-ID`、修饰符 `STATIC`（在 `CLASS-ID` 中从级别 13 起，见[上文](#级别-12-的图)）和 `TRY`，因为从 Server Express 4.0 SP1 起保留字表（lhares01）有 `NET` 一列；Net Express 4.0 没有这一列，所以在那里予以报告，`ENUM-ID` 和 `VALUETYPE-ID` 在 Server Express 4.0 SP1 中也予以报告（[级别 11 和 12 的书](#级别-11-和-12-的书)）。那是保留字表，不是语法图。变更列表只对 JVM COBOL 把它们定在 2010 R4（第 103 页）。
- 级别 16 起：`SHARING PARENT`、`EXTENSION`（在方法头中也连同 `STATIC`，见 3.0 和 4.0 的 GUID-77E5950C；它们的 `lrpdf109` 是原生的方法头）、`SYNC` 语句（此前保留字表中的 `SYNC` 是子句）和 `GIVING` 在 `USING` 之前的 `CALL`（2010 R4，第 103、104 页）；`DECLARE`、`GETTER`、`SETTER` 和 `INDEXER-ID`（2.0，第 101 页）；`ATTACH`、`DETACH`、委托的 `RUN` 和用 `+`、`-` 组合委托（2.2，第 92 页；该列表说其中一些委托和事件的功能在更早的版本中已有，但没有指明是哪些，这里也没有更早的页面有它们）。
- 级别 18 起：`ATTRIBUTE-ID`（2.3，第 81 页）和 `VOLATILE`（2.3 Update 1，第 75 页）。

测试：`micro_focus_managed_by_level`。

从级别 22 起：`::` 限定（9.0，第 37 页；Cumulative Changes 10.0，第 22 页），即 9.0 的 HRLHLHCLANU045F001 的格式 5 `data-name-2 :: data-name-1`，最外层的名字在前，读作 `data-name-1 OF data-name-2`。10.0 和 11.0 的日文页面不再画这个格式，但从 22 起一直接受，因为没有变更列表说去掉了它，而 10.0 的 release notes 仍提到 `::`（测试 `qualification_with_colons`）。

从级别 23 起：带下标的 `::` 限定，每个名字带自己的下标，从最高的名字往下给出，所以 `x0(2)::x1(2)` 就是 `x1(2, 2)`（10.0 英文页面 Qualification 的格式 5，MINrWe_o30Xc_kMAiR6GUg；12.0 Uniqueness of Reference 的格式 5，rdKjEpNx2UUJISRjn3bDAA；9.0 的格式 5，GUID-CC7AE3C9，没有下标）。

- 语法分析器把这些词读作托管 COBOL 的成员访问；第一个名字是既非对象引用也非指针的数据项、最后一个是其中的数据项时，由分析解析为限定。
- 凡是以名字指定数据项的语句都可以这样写，如 `MULTIPLY 2 BY x0(2)::x1(2)`、`READ F INTO x0(2)::x1(2)` 或 `INSPECT A TALLYING x0(2)::x1(2) FOR ALL "X"`。`READ` 和 `SORT` 的 `KEY` 指定的是键，不带下标。
- 下标要求它的名字或包含它的数据项有 OCCURS（General Rules for Format 5）。
- 分析在级别 23 之前报告它们；用 MF 以外任何方言的 `FLAG` 时也报告，因为该页面只给格式 5 标了 ROCKET。
- 测试：解释器和 Java 的 `qualification_with_colons_and_subscripts`。

从级别 23 起：指针解引用（10.0，第 32 页），由解释器和 Java 执行，即指针所指地址上该指针 TYPEDEF 的存储（Pointer Dereferencing：10.0 英文页面的 la9sNSuv1cVrJ577_SFSKA，11.0 的 WoWFAJ7zUmUivFsBpzWUHQ，12.0 的 6fVuN8Enwj7ZJXsKAYELdw；Pointer Examples：10.0 的 SxqxYvQ3NfNo9YB4zwNvCw，12.0 的 qqNOPpe~Z704NBM_GMmKGw）。10.0 的页面已在 docs.rocketsoftware.com 以新的 ID 找到（[evidence.md](../../evidence/micro-focus.md#mf-pointer-dereferencing)）。

- 在级别 23 以前，指针上的 `::`、`name AT pointer` 和带下标的指针被拒绝，消息引用 9.0 的 What's New（`GUID-66AAEFB6`）：它说 `::` 可用作数据名的限定符和指针解引用，但没有 9.0 的页面给出其形式。9.0 上 `DATA ... AT` 可以运行。

- 有类型的指针：`USAGE POINTER [TO] typedef-name-1`，`TO` 无下划线（USAGE，10.0 的 orn0QZ4XgkL2ETAB_kfGIw）；11.0 和 12.0 把 `TO` 标为 ROCKET（GUID-2A637728）。
- 写法 1，`pointer-1 [AS typedef-name-1] :: {typedef-name-1 | typedef-component-1 | DATA}`，组成项后可跟下标和引用修改，如 `p1::array1(2)(2:1)`。`pointer-1 :: name` 与限定写法 5 或托管 COBOL 的词相同，由分析判断出指针。
- 写法 2，`{DATA | typedef-name-2 | typedef-component-2} AT pointer-2 [AS typedef-name-3]`。DISPLAY 和 ACCEPT 中 `AT` 前的名字按屏幕位置解析；`AT` 后的名字是指针时，分析把它当作解引用（示例中的 `display array1(2) at p1`）。
- 用 `AS` 强制转换：写在指针或 `ADDRESS OF` 后，如 SET 和 MOVE 中。没有它时，这两种语句两边的 TYPEDEF 必须一致，除非其中一个是 PIC X。
- 无类型的指针只能用带引用修改的 `DATA`；那些字节没有 TYPEDEF，分析拒绝。
- 语法分析无法判断的部分，分析在级别 23 之前报告，并在 `FLAG` 为 MF 以外的方言时报告（标为 MF）。
- PERFORM 条件中的解引用被拒绝：指针可能改变后条件会再次判断。Java 中每个 TYPEDEF 只有一个区域，所以拒绝一条语句里用两个指向同一 TYPEDEF 的指针。
- Pointer Examples 的第一个程序把 `"abcde"` 移到 `n1::array1(2)(2:5)`，超出 ARRAY1 的 5 个字符，这里会被拒绝，所以测试改为 `(2:4)`。
- 测试：解释器和 Java 的 `pointer_dereferencing`。


<a id="ibm-diagrams"></a>

## IBM Enterprise COBOL：语言参考和语法图

IBM Enterprise COBOL for z/OS 语言参考（4.2、5.2 及 6.1 至 6.4，`reference/ibm/`）的语法图以同样的方式转写到 `tests/diagrams/ibm/`，由测试 `diagrams_of_ibm` 检查：书中有某个图的各版本接受它的每个句子；某个语法是新增的，则它之前的版本报告它（`before: flagged`）。

已转写：300 个中的 298 个（99.3%，2026-12-18），以测试的输出为准。

3.1 至 3.4、4.1 和 5.1.1 的语言参考也在 `reference/ibm/` 中，但其语法图尚未转写，因此版本表中 3.x、4.1 和 5.1 的行并不依据它们。

### 语法图是如何找出的

- 这些 PDF 中的语法图是矢量图形，其文本只有单词而没有线条，因此按页面图像转写。
- 列表（`lists/ibm/`，书的每个部分一个）列出 6.4 中带框的语法图，其中 300 个是语法。它们是根据 PDF 中的框找出的，每转写一个部分就对照页面核对一次。
- 最初按框数出 327 个；对照页面后，其中 27 个是框里的表格（第 720-721 页预定义编译变量的表 75；第 729-743 页附录 A“IBM 扩展”的表 79；第 788 页附录 I 的表 85），因此属于 `not-syntax`，总数变为 300。
- 每个不属于 `syntax` 的行都在其列表的 `why` 列中写明理由（页码和表格）。

### 按部分列出已转写的内容

- 第 1 部分，语言结构（字面量、限定、下标、引用修改和函数引用）。
- 第 2 部分，源单元的结构。
- 第 3 部分，IDENTIFICATION DIVISION。
- 第 4 部分，ENVIRONMENT DIVISION。第 142 页 assignment-name 的形式和第 144-145 页文件环境变量的内容属于 `run-time`，对照运行时从中取得的内容检查，规则为 `run.files.variable-contents`。第 132 页 `XML PARSE ... VALIDATING` 的 XML 模式的值属于 `no-rule`，因为 `VALIDATING` 在程序降级时被拒绝。
- 第 5 部分，DATA DIVISION。第 208-210 页的 PICTURE 符号表和第 250 页的表格属于 `not-syntax`，第 214 页外部浮点图片字符串的形式按其各部分转写。
- 第 6 部分，PROCEDURE DIVISION。第 303 页上一个看似带框的表格属于 `not-syntax`。
- 第 7 部分，内部函数，其中 `NUMVAL` 和 `NUMVAL-F` 参数的三种格式（第 605、609 页）是运行时的字符串，与 Micro Focus 的一样对照运行时检查（`check:`，类型 `run-time`；`NUMVAL-F` 的符号只在数之前，即规则 `run.numval-f-sign`）。
- 第 8 部分，编译器指示语句和编译器指令。第 720-721 页预定义编译变量的表，以及第 729-743 页附录 A“IBM 扩展”的表，属于 `not-syntax`。
- 附录：附录 D 中带 `DEBUGGING MODE` 的 `SOURCE-COMPUTER`（第 760 页）。附录 G 中 QSAM 文件的 assignment-name 形式（第 782 页）与第 142 页一样属于 `run-time`，附录 I 的一张表（第 788 页）属于 `not-syntax`。

### 按版本列出的改动

第 2 至第 8 部分的较早版本已逐页与 6.4 比对：画法相同的从 4.2 起检查，新增的由之前的版本报告，画法不同的有自己的规格（`lr318a@4.2-6.2.ebnf` 等）。

- `CONTENT-OF` 在 6.4 中被接受（SC27-8713-03 第 41 章，第 537 页），各函数加入之前的版本会报告它。
- `CALL` 从 6.3 起接受 `AS FIXED LENGTH`（第 318 页）。
- `JSON GENERATE` 和 `JSON PARSE` 的 `INDICATING`、`ENCODING`（整数或 `FROM CODEPAGE`）、`IGNORING` 和 `JSON NULL` 只在 6.4 中被接受（第 370-371 页和第 383-384 页），`IGNORING` 的形式是 `[JSON] NULL FOR {ALL | identifier}`。
- `RETURN` 在所有版本中都可以省略 `AT END`（第 431 页，4.2 和 5.2 相同），因此原先拒绝 `RETURN MY-FILE` 的 Koopa stage 测试现在接受它。
- `INITIALIZE` 的 `REPLACING` 前的 `THEN` 与 `FILLER`、`VALUE`、`DEFAULT` 一样从 6.1 起被接受（4.2 和 5.2 只画了 `REPLACING`）。
- `JSON GENERATE` 的 `CONVERTING` 和 `SUPPRESS` 的 WHEN 短语从 6.2 起被接受（APAR PH28546 和 PH32356，6.2 的 Summary of changes），6.1 两者都没有画。
- `SET LENGTH OF`（格式 8）从 6.3 起被接受。
- `COPY` 和 `REPLACE` 的 `LEADING`、`TRAILING` 从 5.2 起被接受（4.2 只替换操作数和伪文本）。
- 编译器指令按各版的 Summary of changes：`CALLINTERFACE` 从 5.2 起，`INLINE` 从 6.1 起，`DEFINE`、`EVALUATE`、`IF` 及其条件从 6.2 起，`DATA` 从 6.3 起，`JAVA-CALLABLE` 和 `JAVA-SHAREABLE` 在 6.4 中；4.2 没有编译器指令。

不采用或不报告：

- 6.2 的 `XML GENERATE` 图中有 `CONVERTING phrase-1`，但不予采用：phrase-1 只在 `JSON GENERATE` 下定义（6.2 第 333 页），`XML GENERATE` 的正文没有 `CONVERTING`，6.1、6.3 和 6.4 也没有画它。
- `SET`（格式 6）的 `ENTRY identifier-9` 是 6.4 的用户定义函数（第 445 页），在解析器看来与 `identifier-8` 相同，因此之前的版本不报告它（lr445a 的 `known` 行）。

### 按部分列出的改动

来自第 5 部分：

- `GROUP-USAGE UTF-8`（第 198 页）从 6.3 起被接受，用法之后的 `NATIVE`（第 237 页）在所有版本中都被接受（4.2 也画了它，SC23-8528-01 第 242 页）。
- 千年语言扩展的 `DATE FORMAT [IS] date-pattern` 只在 4.2 中被接受（SC23-8528-01 第 193、196 页；5.2 没有画 date-format-clause，第 187 页）。
- 图片字符串的符号 U 是 6.3 加入的（第 207 页），但之前的版本不报告它，因为解析器不检查图片字符串的符号（lr207a 的 `known` 行）。
- `RECORD VARYING` 在所有版本中都接受不带 `FROM` 的 `TO integer` 或单独的 `CHARACTERS`（第 187 页）。

来自第 4 部分，所有版本：

- environment-name 和它的 mnemonic-name 之间可以省略 `IS`（第 125 页）。
- `FILE-CONTROL` 的顺序和相对文件条目中也有 `PASSWORD`（第 139、141 页）。
- `RERUN` 中可以省略 `ON`（第 154 页）。

来自第 3 部分：第 114 页把函数定义的 `ENTRY-INTERFACE` 和 `ENTRY-NAME` 画成像 `AUTHOR` 那样带注释条目，但第 115 页赋予了它们含义（“ENTRY-INTERFACE controls the type of generated code for an invocation to this user-defined function or function prototype”）。因此语法在这里也接受原型的值（`STATIC`、`DYNAMIC`、`DLL`；`COMPAT`、`LONGUPPER`、`LONGMIXED`），带注释条目的句子是 lr114a 的 `known` 行。

来自第 2 部分：第 84 页把嵌套源程序画在四个部之后，四个部都可省略，因此对 IBM 而言，没有过程部的程序后面也可以跟嵌套程序。Micro Focus 把它们画在过程部之内（HRLHLHPDF101），其他方言仍是如此。

来自第 8 部分：`BASIS`、`DELETE` 和 `INSERT` 前的序号位于第 1 至第 6 列（第 685、697、699 页），即固定格式的序号区，在那里会被接受。测试使用自由格式，没有序号区，因此这些句子是 `known` 行。

来自第 1 部分：引用修改和函数标识符的图（第 75、77 页）对任何函数都允许任意个参数，但语法会检查每个函数的参数，因此给 `RANDOM`（只接受零个或一个参数，第 621 页）两个参数的句子是 `known` 行。

<a id="rm-diagrams"></a>

## RM/COBOL：语言参考和语法图

RM/COBOL Language Reference Manual 第 12 版第二版（`reference/rm-cobol/rm-cobol-12-language-reference.pdf`）的通用格式转录到 `tests/diagrams/rm/`，由测试 `diagrams_of_rm` 以方言 `RM` 检查。已转录：第 1 到 6 章，即全书，335/335 行（100%，2026-12-18，依测试输出）。

RM 方言只有一个版本，XML 语句不计入，因为第 12 版的另外两本书没有语法图：

- 12.14 补充说明不改任何通用格式。它唯一的规则修正 RPI 608784 允许文件控制项中 ORGANIZATION LINE 或 BINARY 写在 RECORD DELIMITER 之后。
- 12.20 的 XML Extensions 指南用参数表而不是语法图给出语句。

语法图的转录方法：

- 这本 PDF 中语法图的单词是文本，所以连同必需单词的下划线一起抽取，再对照页面图像核对。
- 清单（`lists/rm/`，每章一个）每个语法图一行；语法图延续到下一页时，延续部分单独一行。
- 图（源程序格式、LINAGE 页面布局、PERFORM VARYING 和 SEARCH 的流程图、执行范围的示意）各占一行，类型为 not-syntax 并写明原因，不计入总数。

根据这些页面修正的语法：

- 用 `END-COPY` 和 `END-REPLACE` 代替句点（第 44、48 页）；
- 指令 `>>IMP MARGIN-R`（第 50 页）；
- 特殊寄存器 `COUNT`、`COUNT-MAX`、`COUNT-MIN`、`HIGHEST-VALUE`、`INITIAL-VALUE`、`LENGTH`、`LOWEST-VALUE`、`MAX-VALUE`、`MIN-VALUE`、`PROCEDURE-NAME` 和 `PROGRAM-ID`，可带 `IN` 或 `OF`（第 14–22 页；以及 `ADDRESS IN`，第 14 页；`LENGTH IN` 也可用于字面量，第 17 页）；
- 不带 `IS` 的助记名子句（第 71 页）；
- 不写 `ALPHABET` 的字母表子句（第 64 页没有给这个词加下划线）。

最后这种写法只在 SPECIAL-NAMES 段本身中接受，不在副本文件中接受：在副本文件里，名字后跟 `IS` 和字面量也可能是语句或其他部的子句。它的类型除 EBCDIC 外从不是名字，EBCDIC 是 RM/COBOL 唯一的代码名（表 2，第 11 页；第 66 页），所以开关名后跟不带 `IS` 的助记名（第 71 页）不会被当作这种子句。

另有几处此前被解析器跳过的文本也已修正：

- 文件控制项中的 `CODE-SET`（第 80 页）、不带 `COLLATING` 的 `SEQUENCE`（第 81 页），以及排序合并文件的设备 `SORT`、`SORT-MERGE` 和 `MERGE`（第 87 页）；
- `VALUE OF LABEL`（第 107 页）。

不写 `ALPHABET` 的字母表子句 ACUCOBOL-GT 也有（其 Reference Manual 第 4-6 页，类型相同）。

根据第 4、5 章修正的语法：

- 带 `TO` 而不带 `FROM` 的 `RECORD VARYING`（第 105 页）；
- 由关系运算符和字面量构成的条件名值（第 115、146 页）；
- `AS` 可省略的 `SAME AS`（第 136 页），此前语法没有依据就对 RM 拒绝了它；
- 带字节数的 `BINARY`、`COMPUTATIONAL-4` 和 `COMPUTATIONAL-5`，但 `COMPUTATIONAL` 不带（第 140 页）；
- 层号 78 的常量表达式，可在任何操作数前写 `NOT`，可用 `**`、`EXCLUSIVE [OR]`、`SIZE`、字面量的 `LENGTH`、`DATE-COMPILED` 和括号（第 149 页）；
- 屏幕子句：带颜色名的 `BACKGROUND` 和 `FOREGROUND`（第 168、172 页；这两个词在那里是上下文相关的关键字，表 37，第 450 页，所以不是屏幕名）、`BLANK REMAINDER`（第 169 页）、不带数字的 `COLUMN` 和 `LINE`（第 170、173 页）以及 `NO HIGHLIGHT`（第 173 页）；
- 引用修改中的 `JUSTIFIED [RIGHT]`（第 182 页）；
- 过程部头中 `GIVING` 或 `RETURNING` 写在 `USING` 之前（第 189 页）；
- USE 语句可写文件名、`INPUT`、`OUTPUT`、`I-O` 和 `EXTEND` 中的一个或多个（第 198 页）。

根据第 6 章修正的语法：

- 命令语句之间的 `THEN`（第 251 页）；
- 不带 `STATUS` 的 `ACCEPT ... FROM EXCEPTION`（第 252 页）；
- 终端 I-O 的 ACCEPT 和 DISPLAY 中，`WITH` 可写在位置短语和 `MODE IS BLOCK` 之前，各短语顺序任意，ACCEPT 还可写多个项，各带自己的短语（第 255、264、265、303、308、309 页）；
- CALL 中 `GIVING` 或 `RETURNING` 写在 `USING` 之前（第 279 页）；
- DISABLE 和 ENABLE 的 KEY 短语和方式可省，也可只写 `TERMINAL`（第 298、318 页）；
- `ENTER` 后可写任何语言名（第 321 页）；
- INITIALIZE 在 `TO VALUE` 前可写多个类别（第 333 页）；
- INSPECT TALLYING 中的 `FIRST`（第 337 页）；
- `OPEN EXCLUSIVE`（第 358 页）；
- READ 中 `INTO` 写在 LOCK 短语之后（第 379 页）；
- RECEIVE 中不带 `WITH` 的 `DATA`（第 387 页）；
- 不带 `AT END` 的 RETURN（第 391 页）；
- SEND 的 `FROM` 后可写字面量（第 401 页）；
- 索引名和指针的 SET 可写多组（第 405、406 页）；
- `START ... KEY IS FIRST` 或 `LAST`（第 416 页）；
- 带标识符的 `STOP`（第 424 页）；
- WRITE 的 `BEFORE` 或 `AFTER` `TO LINE`，可带 `ON NEXT PAGE`（第 436、439 页）。

既没有过程名也没有命令语句的 PERFORM 被拒绝，因为第 365 页要求二者有其一；spec 用 `known:` 写明。

<a id="hitachi-diagrams"></a>

## Hitachi COBOL2002：拡張仕様編和语法图

《COBOL2002 言語 拡張仕様編》04-70（`reference/hitachi/3021-3-605-60.pdf`）的格式转写到 `tests/diagrams/hitachi/`，由测试 `diagrams_of_hitachi` 以方言 `HITACHI` 检查。已转写：第 1 至 25 章，348 个中的 348 个（100%，2026-12-18），以测试打印的为准。

- 页面有疑问时也查了较早的版本（3021-3-605-50、605-40 和 3020-3-D45-Q0）。
- 这本书只给出扩展部分。标准格式在《COBOL2002 言語 標準仕様編》中，它只以 CD-ROM 发行，我们没有；列表把它们标为缺失，不计入。
- 编号按 `pdfimages` 给出的每页图片。以方框文本而非图片排版的格式（第 9 章和第 22 章）是逐页对照 形式 和 一般形式 标题与图片找到的。
- 没有下划线的词按该书的记法是可选的，除非那样不可能是本意：SET 的 `TO`、ACCEPT 的 `FROM`、`SELECT`、`SYSCSV` 以及关系运算符的 `OR`。
- 99 行是示例、插图和表格（not-syntax），5 行是標準仕様編的格式（missing），第 21 和 23 章没有自己的格式。

语法从这些页面得到的修正，都只对 `HITACHI`：

- 不带 `IS` 的功能名（`ARGUMENT-NUMBER`、`ARGUMENT-VALUE`、`ENVIRONMENT-NAME` 和 `ENVIRONMENT-VALUE`，第 190 页；`COMMAND-LINE`，第 193 页；`SYSCSV`，第 334 页；`CDECL`、`STDCALL` 和 `PASCAL`，第 487 页）；
- `literal [IS] mnemonic-name`，即报表 CODE 子句的字符（第 122 页）；
- `DYNAMIC LENGTH STRUCTURE`（第 433 页）；
- 文件控制项中 ALTERNATE RECORD KEY 的 `FOR`（第 71 页）和 `PASSWORD`（第 490 页）；
- 带 `FIRST` 或 `LAST` 的 START（第 80 页）；
- 有 `TO` 而无 `FROM` 的 `RECORD VARYING`（第 56 页）；
- 文件描述中不带 `OF` 的 `VALUE`（第 382 页）；
- 通信描述中作为子句的 `NATIVE AREA`（第 141 页）；
- 屏幕中单独的 `COLUMN`、`LINE` 和 `PROMPT`（第 215、219、222 页）；
- INITIALIZE 的一个短语中多个类别（第 48 页）；
- 带编辑字符串的 `USING` 和 CANCEL MESSAGE 中可选的 `WITH`（第 282、286 页）；
- 不带子句名的 CHARACTER TYPE 子句的词，以及作为注释的 `FREE`、`SHORT` 和 `SHORT-1`（第 301-302 页）；
- `ADDRESSED [BY]` 之前省略的数据名（第 309 页）；
- `OF` 可选的 `NULLIFY CURRENT OWNER` 或 `MEMBER`（第 369 页）；
- 数据库条件 `CURRENT ... [IS] [NOT] ALSO CURRENT ...`、`CURRENT ... [IS] [NOT] NULL` 和 `set-view CONTAINS CURRENT ...`（第 372-373 页）。

语法有意保留的，在规格中写为 `known:`：

- START 的关系运算符中 `OR` 仍是必需的，虽然第 80 页没有给它加下划线，因为关系运算符是標準仕様編的，而 ISO 给 `OR` 加了下划线；
- SQL `IN` 谓词的列表要用括号（第 165 页）；
- 既无过程名也无无条件语句的 PERFORM 被拒绝（第 460 页，备考 (a)）。

<a id="acucobol-diagrams"></a>

## ACUCOBOL-GT：参考手册和语法图

ACUCOBOL-GT 8.1.3 参考手册（`reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf`）的格式以同样的方式转写到 `tests/diagrams/acucobol/`，由测试 `diagrams_of_acucobol` 以方言 `ACU` 的严格模式检查。已转写：275 个中的 275 个（100%，2026-12-18）。

分母是 275：

- 第 2 至 6 章的每个 "General Format" 和 "Format N" 标题；
- 正文中没有标题的格式（浮点和十六进制字面量，第 2-5、2-6 页；`$END` 和 `$ELSE`，第 2-30、2-31 页；程序，第 2-34 页；条件，第 6-8 至 6-15 页；对象表达式，第 6-49 页；表的 `SORT`，第 6-344 页）；
- 6.4.9 的短语。

`lists/acucobol/` 中每章一个列表（第 6 章分为三个），275 行全部是 `syntax`。带下划线的词是必需的，其余大写词是可选的；这从页面图像读出，因为 PDF 的文本没有这些线。

版本：格式转写自手册的一个版本，方言 `ACU` 没有版本，所以不按版本报告。9.2.5、10.0、10.0.1 和 10.2 的参考手册也已在 `reference/acucobol/` 中，但尚未与这些格式比对；在此之前，每行依据下面的发行说明代表 8.1.3 至 10.2：

- extend 9.0 至 10.2 的发行说明没有改变其中任何格式，所以每行都属于 8.1.3 至 10.2。
- 它们加入了手册中没有格式的语法：`DISPLAY ... UPON ENVIRONMENT-VALUE`（9.0，ECN-3984）、以 `$` 代替 `FUNCTION`（10.2，ECN-4489），以及函数 `TRIM`、`COUNT-LEADING` 和 `COUNT-TRAILING`（10.2，ECN-4490）。语法对 `ACU` 已支持前者，尚未支持后者。
- 这里没有 11.0 的发行说明，只有其附录 F。

### 规格接受的内容

210 个 spec 完全通过。4250 个句子中 2777 个被接受（65.3%）；其余 1473 个各是一行 `known:`，写明语法缺少什么及其页码。其中大部分是图形语句和短语（`MODIFY`、`INQUIRE`、`DESTROY`、`CREATE`，`DISPLAY` 和 `ACCEPT` 的窗口和控件，屏幕节的控件，`USAGE HANDLE OF`）；较小的缺口如下：

- `RECORD-POSITION OF`（第 5-19 页）和 `IS SPECIAL-NAMES`（第 5-45 页）；
- 屏幕项的 `PROCEDURE` 短语和 `POSITION`（第 5-115、5-117 页）；
- `ACCEPT` 的 `DEFAULT`、`SAME`、`NUMERIC-FILL`、`CONTROL KEY`、`ALLOWING MESSAGES`、`UNTIL`、`FROM CONFIGURATION` 和 `FREE`（第 6-32 页，第 6-64 至 6-71 页）；
- 不带 `ADVANCING` 的 `NO`、不带 `JUSTIFIED` 的 `OUTPUT LEFT`、不带 `UP` 的 `SCROLL`（第 6-44、6-45、6-51 页）；
- `ADD TABLE` 和 `SUBTRACT TABLE`（第 6-105、6-361 页），`CALL` 的 HP COBOL 参数（第 6-110 页）和 `CLOSE WINDOW`（第 6-121 页）；
- 以任意顺序书写的 `READ` 和 `WAIT` 的短语（第 6-300、6-382 页）；
- 代替 `FUNCTION` 的 `$`（10.2 的 ECN-4489），它没有语法图。

有两个句子只是因为某个词被当作数据名才通过：`SET H1 TO HANDLE OF PB1` 和 `SUBTRACT TABLE E1 FROM E2`。语法有了这些规则后要再检查它们。

有两张图与其规则不一致，spec 按规则写：

- `EVALUATE` 的 `ALSO` 没有下划线（第 6-221 页），但主体和对象按它计数（第 6-222 页语法规则 5、6、8）。
- `INSPECT` 的 `TALLYING` 在图中重复（第 6-246 页），但语法规则 6（第 6-246 页）和一般规则 8（第 6-248 页）说的是一个短语。

由此改变的：

- `COPY RESOURCE`（格式 2，第 2-15 页），不向程序文本加入任何内容；
- `COPY` 后的 `INDEXED`，被忽略（第 2-17 页一般规则 3）；
- 没有 `PROGRAM-ID` 的标识部段落（第 3-2 页）；
- `ACTUAL KEY`（格式 2，第 4-24 页），解析但不执行。

为 `ACU` 加入的（语法中各注明页码）：

- 没有 `FROM` 的 `RECORD VARYING ... TO`；
- `CANCEL ALL` 和 `CANCEL SORT`；
- `CHAIN ... ON EXCEPTION`；
- `CALL` 和 `PERFORM` 的 `IN THREAD` 与 `HANDLE`；
- `LOCK THREAD`、`STOP THREAD` 和等待线程的 `WAIT`；
- `UNLOCK ... ALL`；
- `ROLLBACK TRANSACTION`；
- `USE` 格式 2、3、6；
- `READ BACKWARD` 和 `ALLOWING UPDATERS`；
- `WRITE ... NO CONTROL`；
- `UPON COMMAND-LINE`、`ENVIRONMENT-NAME` 和 `ENVIRONMENT-VALUE`；
- `SET` 格式 5、6、10、13；
- 只带值的 `EXIT PROGRAM` 和 `GOBACK`；
- `MERGE` 和 `SORT` 的 `KEY AREA`，以及只有一个文件的 `MERGE`；
- `EVALUATE` 的 `= cond-obj`；
- `ASSIGN TO SORT`、`WITH COMPRESSION`、`COMPRESSION CONTROL`、没有 `COLLATING` 的 `SEQUENCE`、没有名字的 `RECORD DELIMITER`、没有 `RELATIVE` 的 `ACCESS RANDOM KEY`、`LOCK ON RECORD WITH ROLLBACK`，以及 `APPLY LOCK-HOLDING` 和 `PRINT-CONTROL`（第 4-24 至 4-34 页）；
- `VALUE OF LABEL`，按手册所说被忽略（第 5-30 页）。

其中解释器不执行的都会拒绝（crates/cobaltite-interp/tests/programs.rs 中的 `statements_of_acucobol_which_are_not_run`）。

遇到 `USE ... OBJECT`（第 6-374 页）时，解析器在所有方言中都会无休止地重复一个空的说明节：现在省略节头的说明节需要完整的 `USE` 句子，并且什么都没读的重复会停止（tests/issues.rs 中的 `declaratives_with_a_use_which_does_not_parse`）。
