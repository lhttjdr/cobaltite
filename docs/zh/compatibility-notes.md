# 版本表的注释

[English](../compatibility-notes.md) · 简体中文 · [日本語](../ja/compatibility-notes.md)

版本表中个别单元格背后的理由和来源，按注释编号逐条列出。

相关：[compatibility](compatibility.md) · [evidence](evidence.md) · [dialect-versions](dialect-versions.md) · [文档目录](README.md#文档目录)

[compatibility.md](compatibility.md#方言和版本) 中各表注释的详细内容，为使那些注释简短而移到这里。

<a id="note-2"></a>

## 注 2：Micro Focus 的级别和版本

这些数字是指令 `MFLEVEL`（11.0 起为 `LANGLEVEL`）的级别：10 为 COBOL 3.2，11 为 Net Express 3.0，12 为 Net Express 4.0 至 5.1 和 Server Express 4.0 至 5.1，13 至 18 为 Net Express 5.1 WrapPack 2 至 Visual COBOL 和 Enterprise Developer 2.2 Update 2，19 为其 3.0 和 4.0，20 为 5.0，21 为 6.0 和 7.0，22 为 8.0 和 9.0，23 为 10.0，24 为 11.0（2.2 Update 2 和 11.0 的 HRCDRHCDIR4E）。Server Express 2.0、2.2 SP1 和 Net Express 3.1 属于级别 11，即其保留字表中最高的级别。每个有自己保留字表的产品是一个版本（`MF:NE4.0`），有产品的级别代表其中最新的产品（`MF:12` 即 `MF:NE5.1`）；没有产品的级别（如 `MF:5`）取最近产品的表。全部列于 [dialect-versions.md](dialect-versions.md)。12.0 没有新的级别（Cumulative Changes 12.0）。

<a id="micro-focus-diagrams"></a>

## Micro Focus：语言参考和语法图

对 Micro Focus，语法依据的是这里有的语言参考（见最后一列）中读过的部分：带图标的 586 个方言框，以及语法所引用的规则。3.0 到 11.0 的全部语法图都已与语法对照（见下文），所以它们的语法依据手册；3.0 之前仍是“部分”。这些行的格子为什么是 ◐，见注 ⁴ 到 ⁶。

3.0 到 11.0 不缺书：日文的完整语言参考都在。12.0 有英文的语言参考（`visual-cobol-12.0-en`，935 个主题）。

2026-12-19 核对的 3.0 之前的语言参考。它们的语法图都是 GIF 图片或扫描件，不是 3.0 以后的文本形式；也还没有转写成规格：

- `MF:1`：LEVEL II COBOL，语言参考有两份扫描件（`level-ii-cobol/`：1984 年 2 月，1985 年 5 月）。图中的 OCR 文本是乱的。
- `MF:2` 到 `MF:9`：这里没有语言参考，查过的档案中也没有（见 `reference/` 的 README）。只有级别 1 到 10 的保留字，来自 HP MPE/iX 5.0 重印的 COBOL for UNIX 语言参考（`cobol-for-unix-hp-mpeix-5.0/`，只有几页）。
- `MF:OC4.1`（级别 10）：`object-cobol-4.1/` 有语言参考各章（37 页），520 张图中有 210 张；`object-cobol-developer-suite-4.1.40/` 27 页，521 张中有 134 张；`object-cobol-4.1.20-unix/` 18 页，315 张中有 1 张；`object-cobol-developer-suite-4.2/` 7 页。
- `MF:NE3.0`、`MF:NE3.1`、`MF:SX2.0`、`MF:SX2.2`（级别 11）：`net-express-3.0/` 27 页，525 张图都没有；`net-express-3.1/` 28 页，389 张中有 50 张；`server-express-2.0/` 28 页，390 张中有 68 张；`server-express-2.2-sp1/` 27 页，389 张都没有；`server-express-2.2-ja/` 完整的语言参考（118 页，544 张图）。
- `MF:NE4.0`、`MF:NE5.0`、`MF:NE5.1`、`MF:SX4.0SP1`、`MF:SX4.0SP2`、`MF:SX5.0`（级别 12）：`net-express-4.0/` 26 页，378 张图中有 3 张；`net-express-5.0/` 418 页，图不在；`net-express-5.0-ja/lrpubb.pdf`（日文，222 页）；`net-express-5.1-wp1/` 完整的语言参考（832 页，图是指向 Rocket 网站的链接）；`server-express-4.0-sp1/` 完整的语言参考（395 页），页面引用的语法图都在；`server-express-4.0-sp1-ja/` 日文的完整版本（119 页，432 张图，缺 9 张）；`server-express-4.0-sp2/` 有英文和日文（`classic/lr…`）；`server-express-5.0/` 406 页，454 张图中有 3 张；`server-express-5.0-ja/` 和 `server-express-5.1-ja/` 是日文的完整版本（各 287 页、512 张图）；`server-express-5.1-wp2/` 完整的语言参考（832 页，图是链接）。
- `MF:SX1.0`（这里的资料都没说它的级别）：`server-express-1.0/` 有 22 页语言参考，340 张图都没有。Server Express 2.0.11 SP1：27 页，389 张中有 112 张。
- `MF:13` 到 `MF:15`：这里没有语言参考，查过的档案中也没有。
- `MF:2.1`、`MF:2.2`、`MF:2.2U1`、`MF:2.2U2`、`MF:2.3`（级别 16 到 18）：日文的完整语言参考（436、436、428、425、425 页），以及英文的 Enterprise Developer 2.1（886 个文件）。3.0 的 592 个语法图规格中，有 267 个在五个版本中的图片字节与 3.0 完全相同，16 个是另一张图，其余的在 2.x 没有的页面上，或者 2.x 页面引用了但没有的图。

所以 3.0 之前的 Syntax 格子仍为 ◐（“部分”），它们的严格模式也仍为 ◐：`diagrams_of_micro_focus` 的语法图从 3.0 开始。要把 3.0 之前的版本加进去，需要它的每个语法图都写成规格，并给它没有的语法图写 `before:`；目前一个也没有转写。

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
- 12.0：加上 `lists/b12.tsv` 的图，654 个中的 654 个（2026-12-20）；其页面的每张语法图都有带 12.0 的规格（[注 4](#micro-focus-12)）。
- 只有 Visual COBOL 和 Enterprise Developer 3.0 到 10.0 才有的语法图（列表为 `lists/old.tsv`，其中 338 个是语法）也已转写，并带有各自的版本，使规格给出每个级别的语法：338 个中的 338 个（100%，2026-12-17），以测试的输出为准。其中 5 个与 11.0 中相同的图一样是 `run-time`：3.0 和 4.0 中 `NUMVAL` 和 `NUMVAL-C` 的实参（lrpdf735、lrpdf736、lrpdf738、lrpdf739），与 11.0 的相同；以及 `CONTROL` 子句的数据项（lrpdf510），单词比 5.0 起的少，颜色只用整数。
- 第一次清点的 442 个图已全部对照。

### 11.0 各部分带来的改动

**数据部**（含屏幕节），77 个图，已全部转写（2026-12-17；规格在 [mf/](../../crates/cobaltite-parser/tests/diagrams/mf/)，测试 `diagrams_of_micro_focus` 全部通过）。因此修改的有：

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
- 只能靠名字的用途区分的写法，`FLAG` 按数据部中的用途区分：指针，带 `TO` 为写法 3（VSC2），带 `UP` 或 `DOWN` 为写法 5（ISO2002 MF）；过程指针为写法 8（MF）；对象引用为写法 9（ISO2002 MF）；事件、监视器、互斥体和信号量的指针为写法 10 至 17（MF）；条件值为写法 20（NET JVM）；只有一个名字、且该名字是数据项而不是文件的 `START` 是写法 3，即线程的 `START`（MF，HRLHLHPDFC45IMG）。写法 21（.NET 的数据项）没有用途能把它与写法 6 区分开（todo.md）。画同样语法却没有图标的页（JVM COBOL 参考的 GUID-EB68BB01，标识符的 HRLHLHCLAN35IMG 和 HRLHLHCLAN36IMG）有已知行，FLAG 按 HRLHLHPDFC03 的框。
- `FLAG` 现在报告 `STOP RUN` 的 `GIVING` 和 `RETURNING`（写法 2，框为 MF，HRLHLHPDFC20IMG）以及 `STOP ITERATOR`（NET JVM，GUID-BA83AAC3）。
- `STRING` 中最后一组不带 `DELIMITED` 在级别 20 之前不接受，因为 3.0 和 4.0 的 lrpdfc21 每组都画了 `DELIMITED`（5.0 起的 HRLHLHPDFC07 把这一组框为 ANS85 ISO2002 MF）。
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
- HRLHLHCOMP0D 到 HRLHLHCOMP0I：`BASIS`、`DELETE`、`INSERT`、`-INC` 和 `++INCLUDE` 需要 `PREPROCESS(BASIS)`、`LIBRARIAN` 或 `PANVALET`（HRLHLHCOMP0C、HRCDRHCDIRB7），设了这些指令就接受（`(with …)`）；`-INC` 和 `++INCLUDE` 包含其文件，BASIS 机制被拒绝（compatibility.md，`LIBRARIAN` 和 `PANVALET`）。

**语言的概念（第 1 部）和第 3 部的追加主题**（报表编写、调试、分段、双字节字符、面向对象 COBOL 与 XML 的扩展、其他方言），77 个图，已完成，并已全部转写为规格，77 个（2026-12-17）。因此修改的有：

- 限定符之后以算术表达式作下标，此前只有不带限定符的名字可以，现在与后者一样对 ANS85、COBOL370、OS390 和 ENTCOBOL 报告（HRLHLHCLANU045F002、HRLHLHCLAN26IMG）；
- 内联方法调用的参数可以是 `OMITTED`（HRLHLHCLAN33IMG）；
- Micro Focus 的 `ADDRESS OF PROGRAM`，不含该页没有的 `PROCEDURE` 和 `FUNCTION`（HRLHLHCLAN36IMG）；
- 声明节标题中的段号，以及 `USE FOR DEBUGGING` 至少要有一个操作数（HRLHLHDEBU04IMG、HRLHLHPDF601IMG）；
- `CLASS-OBJECT` 之前的部标题（HRLHLHOOXT05IMG）；
- `INVOKED` 必需而 `AS` 可省，`OR` 之后也一样（HRLHLHOOXT08IMG；语法原来正好相反），带 `FUNCTION` 的签名不定义语句；
- 报表组中 `DISPLAY` 之前可省略 `USAGE`，那里的 `SIGN` 必须有 `SEPARATE`（HRLHLHRWRI21IMG、HRLHLHRWRI0Y）；
- FLAG 对没有 `MF` 的方言报告 Micro Focus 的面向对象语法（类控制段、类中的 `OBJECT SECTION`、`WITH DATA`、`CLASS-ID` 的 `EXTERNAL` 和 `EXTEND`、`CLASS-OBJECT`、类体内的方法、作为方法名的字面量、内联调用；HRLHLHOOXT01IMG 至 09IMG），以及 `IDENTIFIED BY`，`MF`（HRLHLHXMLS04IMG）；
- 字面量 `N` 和 `NX`（`ISO2002` `MF`）、`U` 和 `UX`（`ENTCOBOL` `MF`）以及双字节字符的 `N`（`VSC2` `MF`）（HRLHLHCLAN31IMG、HRLHLHCLAN32IMG、GUID-384CA591、GUID-9CE96DF9、HRLHLHDBCS01IMG）；
- `DISPLAY-1`（`VSC2` `MF`）以及 `NCHAR` 和 `JAPANESE`（`MF`）（HRLHLHDBCS02IMG、HRLHLHEDBC01IMG）；
- 数据名的相对下标（`ANS85`）现在对 ANS74 报告，而索引名的相对下标属于 1974 年标准，不报告；`(DN2 + DN3)` 是算术表达式，不是相对下标（GUID-651DDF89）；
- `READY TRACE` 和 `RESET TRACE` 在程序之前由指令读取，FLAG 对没有其页面图标 `OSVS` 和 `VSC2` 的方言报告它们（HRLHLHDEBU08、HRLHLHDEBU09），与其他编译器指示语句相同。

报表编写的文件描述和 `CODE` 的框（HRLHLHRWRI01IMG、HRLHLHRWRI05IMG）放大三倍后可以读清，与语法一致。RM/COBOL 和 BS2000 的 12 个格式设定被拒绝的方言，已知行固定了现在的结果：Micro Focus 的任何级别都不接受的句子为 refused，其余的由 FLAG 报告，因为它们的页面没有图标，而该语法只用于该方言（HRLHLHDRMF01、HRLHLHDSNI01）。用库名限定的文本名（HRLHLHCLAN22IMG）的格式下有图标 `MF` 和 `XOPEN`，但 `COPY` 的页面把它画在任何框之外（HRLHLHCOMP02IMG），FLAG 依从后者；已知行固定了这一不一致。

未修改：

- 报表组中 `BLANK WHEN` 的 `ZEROS` 有 `OSVS` 和 `MF` 而没有 `VSC2`，但带 `VSC2` 的 FLAG 方言都没有报表编写。
- RM/COBOL 和 BS2000 的格式属于 `DIALECT"RM"` 和 `DIALECT"BS2000"`，这两者被拒绝。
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
- `SHARING WITH READ ONLY`（3.0 的 `lrpdf206` 到 `209`；4.0 没有，所以只在级别 19）。
- 在 `DATA DIVISION` 之后、位于最前面时省略工作存储节的节头，只在级别 20 和 21（5.0 到 7.0 的 GUID-CDE1F36E 把它的括号框为 MF，与 `DATA DIVISION` 和 `FILE SECTION` 相同）。没有部头时，一个错误的条目会开启另一个数据部，所以那里不收。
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
- `RELEASE` 和 `REWRITE` 的 `FROM` 后不能是字面量（lrpdfb11、lrpdfc40、lrpdfc02、lrpdfc03）；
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

来自 Enterprise Developer 9.0、10.0 删掉的：`PERFORM VARYING AUTO`、`THROUGH` 字面量、`VARYING ...UNTIL EXIT`、带多个声明或 `AUTO` 的 `USING`（GUID-0A827FF0），作为函数调用的节中的 `BY REFERENCE`、`VALUE` 或 `CONTENT`（GUID-507DB86F），以及参数化节整体（9.0 的 GUID-5F718DAC、GUID-7241BE36 和 GUID-B798A606，10.0 没有这些页面）。11.0 和 12.0 的英文页面重新画出了它们（GUID-4FAFD785、GUID-1C3D56C7、GUID-B01D26E1、GUID-BDFEB990），级别 24，所以只有级别 23（10.0）报告它们（标记 `MF<23 MF>=24` 和 `MF=23`）；测试：`micro_focus_by_the_jvm_cobol_reference`、`by_value_is_no_subscript`。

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
- 9.0 的常量 `__unix`、`__windows`、`__dotnet`、`__jvm` 和 `__native`，它们是 `$IF` 中的名字（预处理器尚未定义它们，见 todo.md）。

内部函数按同样的变更列表：

- 级别 18 起（2.2 Update 2，第 84 页）：`ULENGTH`、`UPOS`、`USUBSTR`、`USUPPLEMENTARY`、`UVALID` 和 `UWIDTH`；
- 级别 21 起（6.0，第 50 页）：`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`HEX-OF`、`HEX-TO-CHAR`、`NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F` 和 `TRIM`，`TEST-DATE-YYYYMMDD` 和 `TEST-DAY-YYYYDDD` 也是（7.0，第 45 页）；
- 级别 22 起（8.0，第 41 页）：`COMBINED-DATETIME`、`FORMATTED-CURRENT-DATE`、`FORMATTED-DATE`、`FORMATTED-DATETIME`、`FORMATTED-TIME`、`INTEGER-OF-FORMATTED-DATE`、`SECONDS-PAST-MIDNIGHT`、`SECONDS-FROM-FORMATTED-TIME`、`TEST-FORMATTED-DATETIME` 和 `UUID4`。

测试：`micro_focus_by_the_list_of_changes`。

托管 COBOL 按级别：

- 级别 12 起：`ENUM-ID`、`DELEGATE-ID`、`VALUETYPE-ID`、`PROPERTY-ID`、修饰符 `STATIC` 和 `TRY`，因为 Net Express 5.0 和 Server Express 5.0 的保留字表（lhares01）在指令 `NET` 下有这些词，更早的表都没有。那是保留字表，不是语法图，而且级别 12 中 5.0 之前的产品（Net Express 4.0）无法区分。变更列表只对 JVM COBOL 把它们定在 2010 R4（第 103 页）。
- 级别 16 起：`SHARING PARENT`、`EXTENSION`（在方法头中也连同 `STATIC`，见 3.0 和 4.0 的 GUID-77E5950C；它们的 `lrpdf109` 是原生的方法头）、`SYNC` 语句（此前保留字表中的 `SYNC` 是子句）和 `GIVING` 在 `USING` 之前的 `CALL`（2010 R4，第 103、104 页）；`DECLARE`、`GETTER`、`SETTER` 和 `INDEXER-ID`（2.0，第 101 页）；`ATTACH`、`DETACH`、委托的 `RUN` 和用 `+`、`-` 组合委托（2.2，第 92 页；该列表说其中一些委托和事件的功能在更早的版本中已有，但没有指明是哪些，这里也没有更早的页面有它们）。
- 级别 18 起：`ATTRIBUTE-ID`（2.3，第 81 页）和 `VOLATILE`（2.3 Update 1，第 75 页）。

测试：`micro_focus_managed_by_level`。

从级别 22 起：`::` 限定（9.0，第 37 页；Cumulative Changes 10.0，第 22 页），即 9.0 的 HRLHLHCLANU045F001 的格式 5 `data-name-2 :: data-name-1`，最外层的名字在前，读作 `data-name-1 OF data-name-2`。10.0 和 11.0 的日文页面不再画这个格式，但从 22 起一直接受，因为没有变更列表说去掉了它，而 10.0 的 release notes 仍提到 `::`（测试 `qualification_with_colons`）。

从级别 23 起：带下标的 `::` 限定，每个名字带自己的下标，从最高的名字往下给出，所以 `x0(2)::x1(2)` 就是 `x1(2, 2)`（10.0 英文页面 Qualification 的格式 5，MINrWe_o30Xc_kMAiR6GUg；12.0 Uniqueness of Reference 的格式 5，rdKjEpNx2UUJISRjn3bDAA；9.0 的格式 5，GUID-CC7AE3C9，没有下标）。

- 语法分析器把这些词读作托管 COBOL 的成员访问；第一个名字是既非对象引用也非指针的数据项、最后一个是其中的数据项时，由分析解析为限定。
- 下标要求它的名字或包含它的数据项有 OCCURS（General Rules for Format 5）。
- 分析在级别 23 之前报告它们；用 MF 以外任何方言的 `FLAG` 时也报告，因为该页面只给格式 5 标了 ROCKET。
- 测试：解释器和 Java 的 `qualification_with_colons_and_subscripts`。

从级别 23 起：指针解引用（10.0，第 32 页），由解释器和 Java 执行，即指针所指地址上该指针 TYPEDEF 的存储（Pointer Dereferencing：10.0 英文页面的 la9sNSuv1cVrJ577_SFSKA，11.0 的 WoWFAJ7zUmUivFsBpzWUHQ，12.0 的 6fVuN8Enwj7ZJXsKAYELdw；Pointer Examples：10.0 的 SxqxYvQ3NfNo9YB4zwNvCw，12.0 的 qqNOPpe~Z704NBM_GMmKGw）。10.0 的页面已在 docs.rocketsoftware.com 以新的 ID 找到（[evidence.md](evidence.md#mf-pointer-dereferencing)）。

- 有类型的指针：`USAGE POINTER [TO] typedef-name-1`，`TO` 无下划线（USAGE，10.0 的 orn0QZ4XgkL2ETAB_kfGIw）；11.0 和 12.0 把 `TO` 标为 ROCKET（GUID-2A637728）。
- 写法 1，`pointer-1 [AS typedef-name-1] :: {typedef-name-1 | typedef-component-1 | DATA}`，组成项后可跟下标和引用修改，如 `p1::array1(2)(2:1)`。`pointer-1 :: name` 与限定写法 5 或托管 COBOL 的词相同，由分析判断出指针。
- 写法 2，`{DATA | typedef-name-2 | typedef-component-2} AT pointer-2 [AS typedef-name-3]`。DISPLAY 和 ACCEPT 中 `AT` 前的名字按屏幕位置解析；`AT` 后的名字是指针时，分析把它当作解引用（示例中的 `display array1(2) at p1`）。
- 用 `AS` 强制转换：写在指针或 `ADDRESS OF` 后，如 SET 中。没有它时，SET 两边的 TYPEDEF 必须一致，除非其中一个是 PIC X。
- 无类型的指针只能用带引用修改的 `DATA`；那些字节没有 TYPEDEF，分析拒绝。
- 语法分析无法判断的部分，分析在级别 23 之前报告，并在 `FLAG` 为 MF 以外的方言时报告（标为 MF）。
- PERFORM 条件中的解引用被拒绝：指针可能改变后条件会再次判断。Java 中每个 TYPEDEF 只有一个区域，所以拒绝一条语句里用两个指向同一 TYPEDEF 的指针。
- Pointer Examples 的第一个程序把 `"abcde"` 移到 `n1::array1(2)(2:5)`，超出 ARRAY1 的 5 个字符，这里会被拒绝，所以测试改为 `(2:4)`。
- 测试：解释器和 Java 的 `pointer_dereferencing`。


<a id="ibm-diagrams"></a>

## IBM Enterprise COBOL：语言参考和语法图

IBM Enterprise COBOL for z/OS 语言参考（4.2、5.2 及 6.1 至 6.4，`reference/ibm/`）的语法图以同样的方式转写到 `tests/diagrams/ibm/`，由测试 `diagrams_of_ibm` 检查：书中有某个图的各版本接受它的每个句子；某个语法是新增的，则它之前的版本报告它（`before: flagged`）。

已转写：300 个中的 298 个（99.3%，2026-12-18），以测试的输出为准。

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

版本：手册我们只有一个版本，方言 `ACU` 没有版本，所以不按版本报告。

- extend 9.0 至 10.2 的发行说明没有改变其中任何格式，所以每行都属于 8.1.3 至 10.2。
- 它们加入了手册中没有格式的语法：`DISPLAY ... UPON ENVIRONMENT-VALUE`（9.0，ECN-3984）、以 `$` 代替 `FUNCTION`（10.2，ECN-4489），以及函数 `TRIM`、`COUNT-LEADING` 和 `COUNT-TRAILING`（10.2，ECN-4490）。语法对 `ACU` 已支持前者，尚未支持后者（todo.md）。
- 这里没有 11.0 的发行说明，只有其附录 F。

### 规格接受的内容

210 个 spec 完全通过。4250 个句子中 2777 个被接受（65.3%）；其余 1473 个各是一行 `known:`，写明语法缺少什么及其页码。其中大部分是图形语句和短语（`MODIFY`、`INQUIRE`、`DESTROY`、`CREATE`，`DISPLAY` 和 `ACCEPT` 的窗口和控件，屏幕节的控件，`USAGE HANDLE OF`）；较小的缺口列在 todo.md 中。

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

<a id="note-4"></a>

## 注 4：Micro Focus 各级别的严格模式

严格模式按 3.0 至 11.0 的各级别（级别 19 至 24）区分。级别改变保留字，而需要某个词的语法只在该词为保留字时才有（HRLHLHNOTN）；其余由语法中带级别的标记（`MF<20`、`MF>=21` 等）完成。

语法图的测试检查这一点（`crates/cobaltite-parser/tests/diagrams.rs` 中的 `diagrams_of_micro_focus`）：

- 每个规格给出图像含有该语法图的版本，这些版本的级别必须接受每个句子；该语法图其他版本的级别，必须报告这些版本画不出的句子。
- 3.0 没有的语法图用 `before:` 说明，在其第一个版本之前的级别：是报告其语法（依据变更列表，该语法随这个版本而来：Cumulative Changes 12.0，以及 Visual COBOL for Visual Studio 10.0 的变更列表），还是接受它（另一页面或更早的图像已有它）。缺少 `before:` 的语法图会使测试失败（67 个中 67 个都有）。
- 级别不区分同一级别的版本（3.0 和 4.0 都是 19，8.0 和 9.0 都是 22），也不区分托管代码和本机代码：页面不同时，该级别接受任一页面有的写法，规格中的 `known:` 行逐句写明这类句子及其页面。

其他情况：

- 用 `::` 限定（9.0）由分析报告，而不是由语法分析器报告（`crates/cobaltite-interp/tests/micro_focus.rs` 中的 `qualification_with_colons`）。
- 10.0 从 9.0 中去掉的语法（`PERFORM VARYING AUTO` 以及[上文](#micro-focus-diagrams)列出的其他语法，还有参数化节）只在级别 23（`MF:10.0`）上报告，由语法的标记 `MF<23 MF>=24` 和 `MF=23`（`=` 只标一个级别）：11.0 和 12.0 的英文页面（级别 24）又画出了它们。
- 3.0 之前的语言参考只有一部分，语法图都只是图片（见[上文](#micro-focus-diagrams)）：级别 19 之前依据保留字、变更列表（见下文）和语法的标记，严格模式对它们仍为 ◐。从 3.0 起每个级别都已测量，但还没有哪个为 ✔：[版本表](compatibility.md)的注 4 给出每个级别报告了多少、有出处的例外和缺口。
- Enterprise Developer 2.1 到 2.3（级别 16 到 18）是语法图书中的“部分”版本，只检查了一部分（见下文）。
- 对所有级别：`FLAG"BS2000"`、`"MVS"` 和 `"SAA"` 与 `FLAGAS"S"` 或 `"E"` 同用时被拒绝，因为没有图标代表它们；`FLAGCD` 被拒绝。

<a id="micro-focus-2x"></a>

### Enterprise Developer 2.1 到 2.3（部分）

Enterprise Developer 2.1、2.2、2.2 Update 1、2.2 Update 2 和 2.3（级别 16、16、17、18、18）作为“部分”版本放进了语法图书（`crates/cobaltite-parser/tests/diagrams.rs` 中 `MICRO_FOCUS` 的 `partial`）。它们的 Strict 和 Syntax 格子仍为 ◐。

- 一个规格只有在该版本文件夹（`reference/micro-focus/enterprise-developer-<v>-ja`）中的图画出了它所转写的 3.0 图片的语法时，才写上该版本。包括 `@2.1-…` 规格在内，2.1 和 2.2 是 677 个图族中的 547 个，2.2 Update 1 是 558 个，2.2 Update 2 是 564 个，2.3 是 571 个（2026-12-22）；测试会打印这些数字。
  - 这些图大多与 3.0 图片字节相同，2.x 页面名称不同时也一样（例如 `PERFORM` 的 `lrpdfb13.gif` 在 2.x 位于 `HRLHLHPDFB01`，在 3.0 位于 GUID-FF194F09）。
  - 其余的是用日语重画的（报告书作成机能的 `atrwri01.gif` 对应 `HRLHLHRWRI01IMG`，存储库段落的 `lrpdf216.gif` 对应它的 9 个规格）。这些图逐个对照规格读过；规格中的 `#` 行写明了图名。
  - 2.1 和 2.2 的页面链接到 `Lrpdf616.gif` 至 `Lrpdf623.gif`（比较运算符表），第一次下载时缺了这些图；网站以 `lrpdf…` 的名字提供它们，字节与 3.0 的图片相同（reference/README.md）。
- 这些版本的级别必须接受这些规格的每个句子，并报告更晚版本在其外画出的语法。
- 级别 19（3.0 的级别）的 `known:` 行对这些级别同样成立，因为语法相同（1306 项检查）。
- `by_level` 和 `before:` 从 2.1 开始（2026-12-22，T0102）：2.x 没有的每个图族都写了 `before:`，其值也在 2.1 到 2.3 的级别上检查。`before: accepted from <version>` 写明语法随哪个版本出现：XML GENERATE 的 `NAME`、`TYPE` 和 `SUPPRESS` 从 2.2 Update 2 起（GUID-117DEEB2、GUID-846684AB），字段上的 `CONSTANT` 从 2.2 Update 1 起（GUID-E062B05B），依据是 12.0 的 Cumulative Changes 第 84 和 88 页。
- `PARTIAL_OPEN` 已清空：47 个图族在 16 到 18 的检查都已运行，全部由 T0103 移出（证据：[evidence.md](evidence.md)，“amc 上留下的 2.1 到 2.3 英文图片”）。
  - 按级别的标记（`Cobol.kg`、`Directives.kg`；测试 `micro_focus_2x_later_syntax_by_level`）。从 19 起：`ACCEPT FROM DATE-AND-TIME` 和 `DAY-AND-TIME`、`ACCEPT FROM ENVIRONMENT`（书写形式 6）、`CHAIN` 的 `ON EXCEPTION` 和 `ON OVERFLOW`、DBCS、KANJI、JAPANESE 字类测试、`$REGION`、托管的 contains 表达式、`[x:y]` 和属性初始化、`COMPUTATIONAL(n)`、`SET` 中 `UP` 和 `DOWN` 之前的 `ADDRESS OF`、`INVOKE` 中不带 `OF` 的 `ADDRESS` 和 `LENGTH` 以及不带 `IS` 的 `SIZE`（2.1 到 3.0 的 lrpdf922 给它们加了下划线，4.0 没有），以及 `SET CONTENT` 值列表中的标识符。从 18 起：不带过程部头的构造函数语句（2.1 到 2.2 Update 2 的 GUID-123C80FB 画的是完整的过程部）、`READ` 中在不带 `NOT` 的短语之前的 `NOT AT END` 或 `NOT INVALID KEY`（按顺序书写时不报告；英文 2.1 的页面 HRLHLHPDFB02 指向固定顺序的图片，2.2 Update 2 和 2.3 的站点上只有任意顺序的图片，也没有页面画出固定顺序）、集合的 `READ` 和 `DELETE` 中字面量键或值之后的 `INVALID KEY`、`NOT INVALID KEY` 和结束标记、既无类型也无值的常量字段、`SET` 中代替 `TO` 的 `=`、`SERIALIZABLE`、不带 `SEPARATE` 的 `NUMERIC SIGN TRAILING`，以及 `BINARY(n)`、`COMP-4(n)`、`COMP-5(n)`。
  - 带页面的 `known:` 行，用于语法从该版本另一页面接受同样词语、或变更列表给出日期的情况：`RECORD DELIMITER`（2.1 文件控制项的书写形式 1）、带算术表达式的 `CALL BY CONTENT` 和 `BY VALUE`（2.1 的 `CALL` 书写形式 2）、`USAGE BIT` 以及 RM 一章中的 `BINARY`、`COMP-3`、`COMP-4`、`COMP-5`（2.1 的 GUID-BA7A2ACD）、原生 `SET` 书写形式中的 `=` 和 18 级的 `(n)`（2.3 的页面）、`SET` 的多个接收项（2.1 的书写形式 1）、带字面量的 `ENTRY` 和 `SET ... TO TRUE` 的重复组（2.1 的英文图片）、`PERFORM VARYING` 以及集合 `READ`、`WRITE`、`REWRITE`、`DELETE` 的 `KEY` 与 `VALUE`（Cumulative Changes 12.0，第 101 页）、列表的 `WRITE`（2.1 的 `WRITE` 书写形式 1 和 3）、只带 `VALUE` 的常量字段（2.1 的书写形式 4）、迭代变量的声明（VS 10.0 的 Cumulative Changes，第 90 页）、`ITERATOR-ID` 的访问修饰符和属性子句（2.1 托管 COBOL 参考的方法头，GUID-CCCCC604，字节为其独有）、`METHOD-ID` 中单独的 `AS`、访问修饰符、`OVERRIDE`、`REDEFINE`、`FINAL` 和 `ABSTRACT`（2.1 的 `HRLHLHPDFX06`）、从 17 起的方法签名（Cumulative Changes 12.0，第 87、88 页），以及 RM 一章中 `ACCEPT` 和 `DISPLAY` 的 `AT` 标识符、`MODE IS BLOCK`、`WITH` 加屏幕短语和 `ON EXCEPTION`（2.1 的 `ACCEPT` 书写形式 5 和 `DISPLAY` 书写形式 3）。
  - 缺口，以不带出处的 `known:` 行记录，并在 [todo.md](../todo.md) 中列为待办：`AT` 之后的 `POSITION`（2.1 到 2.3 没有页面画出它；RM 一章画的 `POSITION` 不带 `AT` 和 `NUMBER`）、`>=`、`<=`、`EQUALS`、`EXCEEDS` 之前的 `NOT`（英文 2.1 的 `HRLHLHPDF605IMG` 和 HRLHLHPDF60C 所画的日文 2.1 的 `lhpdf605.gif` 都没有；语法与 `START` 共用这个运算符，其他规格又按 3.0 的页面在 3.0 之前就接受 `NOT EQUALS`）、16 和 17 级 `PERFORM` 的 `USING`（其他规格按 3.0 的页面在 3.0 之前就接受它）、只有一个值的 `SET CONTENT ... TO (标识符)`（被当作算术表达式），以及布尔 `COMPUTE` 中的 `EQUAL`、`EQUALS` 和布尔函数（2.1 的正文只给出 `=`；语法分不出书写形式 2 和书写形式 1），以及 `METHOD-ID` 修饰符的顺序和组合与 `FOR TYPE`（2.1 到 2.3 的图片画的是固定顺序和 `FOR interface-name`；语法接受任意顺序），以及 RM 一章中不带 `WITH` 的 `ACCEPT`、`DISPLAY` 屏幕短语、带字母数字字面量的 `AT` 或 `COLUMN`、不带 `AT` 的 `COLUMN`、带标识符的 `PROMPT CHARACTER` 和 `ON EXCEPTION` 之后的 `NEXT SENTENCE`（2.1 的 `ACCEPT` 书写形式 5 和 `DISPLAY` 书写形式 3 给 `WITH` 加了下划线）。
  - 只有某版本的 amc 站点上有、却没有该版本可读页面点名的图片，不把级别提前：虽然 2.2 Update 1 的站点上有带 `DATE-AND-TIME` 的图片，它仍从 19 起。
- 画出与 3.0 不同语法的 2.x 图会有自己的规格，并带上它们在 16 到 18 需要的语法标记：以通信记述项名称限定（`lrclan20.gif`、`lrclan26.gif`、`atdebu04.gif`）；没有 `AS`、`FINAL`、`INHERITS` 后多个类以及 `USING` 的 `CLASS-ID`（`lrooxt01.gif`）；`>=` 和 `<=` 前没有 `NOT`、也没有 `NOT EQUALS` 和 `NOT EXCEEDS` 的比较条件（`lrpdf605.gif`）；没有算术式的下标（`lrclan24.gif`），等等。
- 每个图族都写上了 2.1、有自己的 2.x 规格，或写了 `before:`（2026-12-22）。只靠 2.1 英文页面引用的文件名、加上 amc 提供的字节来定年的图不采用：amc 在 2.x 的文件包中提供 3.0 的文件。`STOP ITERATOR`、`INSPECT` 的书写形式 5、`ITERATOR-ID` 和 `XML PARSE` 改为按 2.1 的正文转写（`@2.1-2.3`、`@2.1-2.2U1`）；正文没有确定短语顺序之处，规格在 note 中写明。
- 2.x 页面提到、与 3.0 字节相同的 15 张图（存于 `reference/micro-focus/enterprise-developer-3.0-ja`）已与该页正文核对：11 张一致；4 张（托管 COBOL 参考的 DISPLAY、EXIT、方法和 MOVE）有一部分只靠图，规格中已写明。2.1 的正文指同一项时，2.x 规格用 3.0 的操作数名称（HRLHLHPDF60B 和 60C 的关系条件），并按 3.0 的方式读 RM/COBOL 2.0 版一章中 ACCEPT 和 DISPLAY 的大括号，因此没有检查只因命名或画法而不同。
- 2.x 的托管 COBOL 参考（www.amc.rocketsoftware.co.jp/manuals/ED21 至 ED23）也同样检查：它的每个图族都写上画出它的 2.x 版本、有 `@2.1-2.2U2` 之类的规格，或写了 `before:`（docs/evidence.md）。

<a id="micro-focus-12"></a>

### Visual COBOL 12.0

12.0 的级别与 11.0 相同，都是 24，所以严格模式无法区分两者：在该级别，两者中任一画出的都接受。其语言参考和 JVM COBOL 参考的每张语法图都已于 2026-12-20 与规格对照，653 个规格文件带有 12.0。它的严格模式与其级别一样为 ◐（[版本表](compatibility.md)的注 4）。

其英文语言参考与 11.0 的比较方法（按 571 张图各自的 `data-hash`）：

- 556 张与 11.0 字节相同；6 张是新的，5 张有改动，2 张已去掉。
- 467 个规格的版本加上了 12.0：432 个是 12.0 的图与 11.0 相同、且与规格所转写的日文图大小相同的，35 个是大小不同的 82 张图中语法与其规格相同的（见下文）。
- 新增和改动的 11 个语法图有 12.0 的规格（`@12.0`；名字是新的 7 张图在 `lists/b12.tsv` 中）。

语法在级别 24 接受、在其之前的级别报告的：

- SET 的格式 24 和 25：带 `UP BY` 和 `DOWN BY` 的 `SET LENGTH OF` 与 `SET SIZE OF`；
- 控制字面量：含转义序列的 `C"..."` 或 `c'...'`；
- `ENTRY` 格式 2 中操作数之后的 `CONSTANT`；
- `CALL` 中操作数之后的 `AS FIXED LENGTH`；
- 带 argument-2 和 argument-3 的 `ULENGTH`；
- JSON GENERATE 的 `COUNT BYTES IN` 和 `COUNT CHARACTERS IN`。

其他改动：

- JSON GENERATE 和 JSON PARSE 的 `INDICATING`、`IGNORING` 和 JSON `NULL`，以前对 Micro Focus 拒绝，现在从级别 24 起接受：它们随 11.0 而来（11.0 发行说明的“They now also have NULL support”），11.0 和 12.0 的英文页面都画出了它们。
- 12.0 的限定格式 6 就是 9.0 的格式 5，即 `::`；它也标有 ENT。
- GROUP-USAGE 的画法与 6.0 到 11.0 的日文页面相同。
- 12.0 标为 ENT 而 11.0 没有的语法（过程部首部的 `OPTIONAL`、`CALL` 的 `OMITTED`、`::`、`TYPE TO`、`VOLATILE`），在级别 24 上 `FLAG"ENTCOBOL"` 依从 12.0；画出它们的 11.0 规格在 `known:` 行中列出这些句子。
- 12.0 在 `CALL` 中框为 ROCKET 的 `LENGTH OF` 之后的字面量，在所有级别都属于方言 MF（HRLHLHCLANU020），`FLAG` 会报告它。

11.0 和 12.0 的英文页面有而 11.0 日文页面没有的 18 个语法图，也有了 11.0 和 12.0 的规格（`lists/b12.tsv`）。语法从中接受的：

- JSON PARSE（ENCODING、IGNORING、INDICATING、`NAME OF ... IS OMITTED`、CONVERTING），由 release notes 定出版本（8.0、10.0、11.0）；indicating 短语中不带 `IN identifier` 的 `literal AND literal` 从级别 24 起；
- `OCCURS ... COUNT IN data-name`（OCCURS 格式 4）从级别 22 起：9.0 的英文页面最先画出它，7.0 和 8.0 的没有（The OCCURS Clause，GyHFf_dA_o7BdlHw5wlU5w；HRLHLHPDF40F），变更列表都没有提到它；8.0 也是级别 22；
- PIC N DYNAMIC 的 `SET SIZE OF`（11.0），`OF` 可省；
- FUNCTION-ID 的 `ENTRY-NAME` 和 `ENTRY-INTERFACE` 从级别 23 起（10.0，CC 第 32 页），按英文页面的框标为 ENT；
- 连接表达式格式 2 的 `&`，标为 NET 和 JVM；
- 指针解引用从级别 23 起，可以执行（见上文“从级别 23 起：指针解引用”）。

MOVE 格式 3、方法定义格式 2、限定格式 5 和过程指针的比较，其词句语法本已接受；它们的 `known:` 行写明 `FLAG` 不报告的句子。带下标的限定格式 5 由分析在 `FLAG` 下报告（见上文“从级别 23 起”）。

大小不同的图：

- 12.0 中与 11.0 日文图大小不同的 82 张图已于 2026-12-19 与其规格对照：2 张是 HRLHLHNOTN 的示例；4 张是上面改动的图；35 张语法与其规格相同，现已加上 12.0（其中 4 个规格自 3.0 起把图中不划线的词写成了必需，已改正）；41 张与规格不同（32 张在语法上，9 张只在方框上；`crates/cobaltite-parser/tests/diagrams/mf-12.0-differs.tsv`），已于 2026-12-20 转写：9 张加上了 12.0，因为方框移到了格式上方的图标行里，或只是少了一个句点；32 张有版本为 11.0 和 12.0 的规格 `<id>@12.0`。它们需要的语法已在级别 24 加上：带算术表达式的 VALUE，常量表达式中的 ** 和 B-AND、B-OR、B-XOR、B-NOT，POINTER TO typedef-name，METHOD-ID 的 ASYNC，SET 格式 20 中的条件表达式，以及 9.0 有、10.0 去掉的 PERFORM 短语。12.0 画出的不是语法的东西（EXTERNAL 的字面量前的 F、运算符中的 TRUE | 1、类和接口首部的第二个句点），规格中都写明了，相应的句子被拒绝或按 11.0 写。

其余的于 2026-12-20 对照：最新版本的列表中没能按名字配上 12.0 图的语法图（113 个），以及没有规格的 12.0 图（为此取了 12.0 的 JVM COBOL 参考，见 `reference/README.md`）：

- 89 个与日文图大小相同、语法相同，或只是名字不同，已加上 12.0。RECORDING MODE 格式 2 用的是格式 3 的图，语法相同。
- 13 个不同，有规格 `<id>@12.0`：JVM COBOL 参考的（只有 12.0，因为这里没有它 11.0 的英文页面）NULLABLE、`AS IF`、带 `= default-value` 的参数表、`self` 的 ITERATOR-ID、常量字段、枚举、带 PROPERTY 或 EVENT 的字段、带 NEW 和 ASYNC 的 METHOD-ID、带表达式的 TABLE OF、`[IS] [NOT] CONTAINS`、`NOT INSTANCE OF`；语言参考的（11.0 和 12.0）带 CONTENT 的通用抑制短语和数据部的一般格式。JVM COBOL 参考中 MOVE 的格式 2 是新的（`lists/b12.tsv`）。
- 11.0 的 9 个日文语法图在 12.0 中被已有规格的图取代：FUNCTION-ID 格式 1 和 2、JSON PARSE、限定格式 1、标识符格式 2、带节的过程部、过程指针的比较、JVM COBOL 的 PERFORM；局部数据项的声明少了一张图。
- 10.0 去掉的 9.0 的 11 个语法图，11.0 和 12.0 的英文页面又画了出来（JVM COBOL 的 PERFORM 由 12.0 画出）：参数化节、CONTENT-OF、CALL 格式 2（带 ON EXCEPTION，`@12.0`）、ENTCOBOL 的编译组、限定和标识符格式 1。语法从级别 24 起重新接受它们，只在级别 23 报告，与 PERFORM 短语相同。

语法在级别 24 接受：带算术表达式的 VALUE，常量表达式中的 `**` 和位运算符，POINTER TO typedef-name，METHOD-ID 的 ASYNC，SET 格式 20 中的条件表达式，`[IS] [NOT] CONTAINS`，`NOT INSTANCE OF`。

### 依据变更列表

变更列表是 Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0（下称 CC），以及 Net Express 到 Visual COBOL for Visual Studio 10.0 的同类列表（下称 VS），两者一致；2010 R4 取级别 16，即已知有其产品（2.1）的第一个级别。严格模式在前一级别报告列表中的语法。

从级别 16 起：

- 方法的 `SYNC` 修饰符（2010 R4，CC 第 104 页，VS 第 95 页；Enterprise Developer 2.1 至 4.0 的 lrpdf109 在各版本中是同一张图，是本机方法头的页面，没有这些版本的托管语法）；
- 随 `LIST` 和 `DICTIONARY` 而来的 `CREATE`、`RESET`，以及 `READ`、`WRITE`、`REWRITE`、`DELETE` 和 `PERFORM VARYING` 的 `KEY` 与 `VALUE` 短语（2.0，CC 第 101 页；这两个是类型名，不是保留字）；
- 方括号中的下标（2.0，CC 第 102 页）；
- 方法组前的 `METHOD`（2.1，VS 第 88 页；JVM 上为 2.1 Update 1，CC 第 95 页，那是目标平台而非语法）；
- 具名实参前的 `PARAM` 和 `PARAMETER`，而单独的名字加 `=` 保留，因为自定义属性早已有这种写法；以及可选参数（2.2，CC 第 92 页）。

从级别 17 起：方法、索引器、迭代器、构造函数和委托头部中的参数和 `RETURNING`，以及字段上的 `CONSTANT`（2.2 Update 1，CC 第 87、88 页）。

从级别 18 起：

- 作为类型实参的 `ANY`，如 `TYPE OF type-name[ANY ...]`（2.3，CC 第 81 页）；
- `ITERATOR-ID` 中的 `USING`，即泛型迭代器，语法此前没有（2.3 Update 1，CC 第 75 页；GUID-EE7AAA74 把迭代器列为泛型 `USING` 短语的上下文之一）；
- 类条件 `DBCS`、`KANJI` 和 `JAPANESE`（CC 第 76 页；Enterprise Developer 2.1 的 HRLHLHDBCS0ZU903 以及 Net Express 和 Server Express 5.0 的 lhdbcs0z 说 `DBCS` 和 `KANJI` 检查 "are not supported"，3.0 的页面说明了三者的作用）；
- 指令 `NATIONAL`，它让数值项和编辑项可以有 `USAGE NATIONAL`（2.3 Update 2，CC 第 72 页；national 项在所有级别都被拒绝）。

无需标记的：

- RM/Panels 语法（2.3 Update 1，CC 第 76 页），它是在 `DIALECT"RM"` 下使用的程序 runpan2.cob、其复制文件和 ADISCTRL 配置（Visual COBOL 8.0 的 GUID-30E5A736、GUID-3623E30C）；
- 5.0 的 "portable syntax for SET - set[string]"（CC 第 57 页），没有页面说明其形式：4.0 和 5.0 的 `SET` 页面（HRLHLHPDFC03、GUID-F54BF74D）文字和图都相同，这里没有任何页面有 `>>SET`，两次网络搜索也一无所获（2026-12-17）。

类型表达式（`TYPE OF type-name`）是一次表达式（GUID-CF8F85BD），此前无论单独出现还是在成员之前都被跳过，现在可以解析。

测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `micro_focus_managed_by_the_lists_of_changes`，以及 `crates/cobaltite-rules/src/options.rs` 中的 `micro_focus_levels`。

这些列表中从 2010 R4 到 10.0 的每个语言项（CC 第 32 至 104 页）都已在 2026-12-17 逐一检查过，共 52 项：`docs/mf-item7.tsv` 列出了每一项的版本、级别、页码、种类和处理结果。没有遗留未处理的项。

### 条件编译的常量

9.0 起，编译器自己为条件编译定义常量，均只定义、不带值，供 `$IF ... DEFINED` 使用：

- 编译所在平台的 `__unix` 或 `__windows`；
- 目标代码的 `__dotnet`、`__jvm` 或 `__native`。

来源：Visual COBOL 和 Enterprise Developer 9.0 的 `$IF` 与 `$DISPLAY` 页面，HRLHLHCOMP0N、HRLHLHCOMP0K；CC p. 37 和 VS 都把它们列为 9.0 新增。

哪些版本定义它们：

- `MF:9.0` 及以后、`MF:22` 和 `MF` 定义它们；同属 22 级的 `MF:8.0` 不定义，其页面没有这些常量。
- 10.0 和 11.0 的页面不再提到它们，但两份变更列表都没有删除它们（VS 中 10.0 不支持或弃用的只有 SafeNet 和 `HOSTSIGNS`），所以保留。

它们的值如何确定：

- 平台取规则中的平台（`platform = "windows"` 或 `"unix"`），而不是 Cobaltite 运行所在的计算机。平台未知时两者都不定义，含有它们的 `$IF`、`$ELIF` 或 `$WHEN` 会被拒绝，并说明如何给出平台，除非用 `-D __windows` 或 `-D __unix` 给出（这时另一个不定义）。
- `run`、`compile` 及其他命令算原生代码，`cobaltite java` 算 `__jvm`；这里没有 .NET 代码，所以从不定义 `__dotnet`。
- `-D` 给出的名字照样一并定义。
- 条件里的名字可以以下划线开头（仅限 Micro Focus）；此前 `$IF __native DEFINED` 是未知条件，两个分支都会被编译。

另外查过、没有更多内容的：8.0、10.0、11.0 的同两页（amc 的 VC80、VC100、VC110 及 Enterprise Developer 11.0）；microfocus.com 的英文页面拒绝自动请求。

测试：`crates/cobaltite-parser/tests/dialects.rs` 和 `crates/cobaltite-backend/tests/backend.rs` 的 `constants_which_micro_focus_defines`，`crates/cobaltite-interp/tests/micro_focus.rs` 的 `compiled_as_native_code` 和 `platform_constants_not_known`，`apps/cobaltite-cli/tests/input.rs` 的 `compiled_for_the_jvm_or_natively`。

<a id="note-5"></a>

## 注 5：Micro Focus 各版本的保留字

每个版本取其产品自己的保留字表（`words/mf`），源程序中的 `MF"n"` 选择该表中到该级别为止的词（HRCDRHCDIR4E）。高于版本级别的级别被拒绝，因为没有手册说明它的作用。

这些表：

- COBOL 3.2 语言参考的附录 D（HP 为 MPE/iX 5.0 的重印本），按其发行说明（`changes.1`）修正，用于 COBOL 3.2（[dialect-versions.md](dialect-versions.md#mf-3-2-version)）；
- Object COBOL 4.1、Net Express 3.0、3.1、4.0 和 Server Express 2.0、2.2 SP1 的 `lrares`；
- Net Express 5.0、5.1 WrapPack 1 和 Server Express 4.0 SP1、SP2 和 5.0 的 `lhares01`；
- 2.1 至 9.0 的 HRLHLHARES01U005 和 HRLHLHARES04，2026-12-17 核对；
- docs.rocketsoftware.com 上 10.0 至 12.0 的 Reserved Words Table，2026-12-18 核对。

同一级别中表不同的产品是不同的版本：

- 级别 10 中 COBOL 3.2 不保留 `MODIFIED`、`COMP-6` 和 `COMPUTATIONAL-6`，在 `MF-OO` 下也不保留 `AS` 和 `CLASS-OBJECT`，而 Object COBOL 4.1 保留。
- 级别 11 中 Net Express 3.0 保留 `FORMAT`，3.1 和 Server Express 2.0、2.2 SP1 不保留。
- 级别 12 中有 Net Express 4.0（面向对象的词仅在 `MF-OO` 下保留，没有 SQL 类型名，有 `FORMAT`）、Server Express 4.0 SP1（即 Net Express 4.0 的表加上 `NESTED`，面向对象的词在级别 11）、Server Express 4.0 SP2 以及 Net Express 5.0 和 5.1，后两者在 `INTRINSIC` 上不同。
- 级别 22 中 9.0 只把 `FIXED` 作为上下文相关词，与 8.0 不同。

相同的表合为一个：

- 2.1、2.2 和 2.2 Update 1；
- 2.2 Update 2 和 2.3；
- 3.0、4.0 和 5.0（Enterprise Developer 3.0 的表缺少 `JSON`、`END-JSON`、`ALLOCATE` 和 `FREE`，但其页面有这些语句，所以视为不完整）；
- 6.0 和 7.0；
- 11.0 和 12.0。

不收录的：

- 2.1 至 5.0 的表称为上下文相关的词；
- 6.0 起的 `CHAR-VARYING`：它们的表仍把它给了所有方言，包括 1974 和 1985 的标准，但它和其他 SQL 类型一样是 SQL 类型（11.0 的 GUID-4F4D6B22），也是其上下文表唯一漏掉的一个。

测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `micro_focus_versions_of_reserved_words`、`micro_focus_levels_within_a_version`、`micro_focus_object_orientation_directive` 和 `levels_of_micro_focus`。

### 级别 1 至 9

级别 1 至 9 采用 HP 为 MPE/iX 5.0 重印的 Micro Focus COBOL for UNIX 的语言参考附录 D（第 81 至 83 页，`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/`）的表，其 MF 一栏给出保留每个词的指令级别 MF(1) 至 MF(10)（COBOL 3.2）。在这些级别上它与 Object COBOL 4.1 的表一致，只有三处不同：

- 它没有 `MODIFIED`（Object COBOL 4.1 为级别 7）。
- `RIGHT-JUSTIFY` 只标了 `MF` 而没有数字，这里取 3，即其中 `LEFT-JUSTIFY` 的级别，也是 Object COBOL 4.1 中两者的级别。
- 在 MFOO 下它只保留 `SELFCLASS`（第 83 页），不保留 `SELF`、`METHOD`、`INVOKE` 等面向对象的词。

### 级别 13 至 16

级别 13 至 15 采用 Net Express 5.0 的表，加上 2.0 和 10.0 的指南「Upgrading to Visual COBOL」（第 5、6 页，「MFLEVEL of some Micro Focus product releases and reserved words added for them」）列为新增的词：

- 级别 13：没有新增；
- 级别 14（Net Express 和 Server Express 6.0）：`BIT`、`BOOLEAN`、`GROUP-USAGE`；
- 级别 15（6.0 WrapPack 2 和 5.1 WrapPack 5）：`DATA-POINTER`、`OBJECT-REFERENCE`。

REUZE Developer 6.0d 的表（microfocus.com 上的 `lhares01`，2026-12-17）的级别到 MF14 为止，即「Net Express 6.0 and Server Express 6.0」，它与 Net Express 5.0 的表相同，只差 `BINARY` 的第二行，其中这三个词都不在级别 14；3.0 起的表与指南一样把它们放在 14。

指南列为在级别 16 新增的词（Visual COBOL R4：`ATTRIBUTES`、`ENCODING`、`NAMESPACE`、`NAMESPACE-PREFIX`、`VALIDATING`、`XML-DECLARATION`、`XML-SCHEMA`）在 2.1 至 2.3 的表中也从 16 起保留：这些表没有 MF15 以上的栏，其中五个词列出而无标记。指南印作 `NAMESPACE-` 和 `XML-`，被截断，3.0 的表在 16 有这两个词。

◐：级别 13 至 15 依据的是这些新增词的列表，因为找不到 Net Express 6.0 SP1、5.1 WrapPack 5、Studio Enterprise Edition 6.0 或 Visual COBOL R1 的表，既没有 `lhares01.htm` 也没有 `HRLHLHARES01.html`（2026-12-17，2026-12-18 再查；查找记录见 [evidence.md](evidence.md#mf-reserved-words-13-15)）。

### Server Express 4.0、5.0 和 5.1

- Server Express 5.0 的表就是 Net Express 5.0 的表（Wayback Machine 中 `supportline.microfocus.com/Documentation/books/sx50/` 的 `lhares01.htm`，2006 至 2012 年的七个快照摘要相同），而不是 amc 镜像上 `SE50` 和 `SE51` 的日文 `lhares01.htm`（2006 年）：后者是 Net Express 4.0 的表，没有 4.0 SP1 的 `NESTED`，所以视为未更新。
- 不带服务包的 Server Express 4.0 和 5.1 在这里没有表。这些产品的表找不到，维持现状（2026-12-17；查找记录见 [evidence.md](evidence.md#mf-reserved-words-server-express)）。

### 10.0 至 12.0

12.0 采用 docs.rocketsoftware.com 上其语言参考的 Reserved Words Table（Visual COBOL 12.0 for Eclipse (Windows) 的 `jutqn6Ry1JwIvl3NwdEOsg`，2026-12-02 版，英文；Enterprise Developer 12.0 for Eclipse 和 Visual COBOL 12.0 for Visual Studio 中相同；`reference/micro-focus/visual-cobol-12.0-en/`）。

- 它的级别到 24 为止，与 12.0 的 `LANGLEVEL` 页面所说的一致（「24: Visual COBOL and Enterprise Developer 11.0 or later」），所以 `MF:24` 和 `MF` 是 12.0。
- 与 6.0 至 9.0 的表不同，它在 21 有 `CONSTANT`、`LOC` 和 `UTF-8`，在 22 有 `BOOL` 和 `BYTE-LENGTH`，在 23 有 `CODEPAGE`，在 24 有 `CONDITION-VALUE` 和 `IGNORING`，在 16 有 `VALIDATING`，没有 `FIXED`；`CHAR-VARYING` 与 6.0 起一样不算。
- 它和 3.0 起的表一样在 13 有 `DISJOINING`、`JOINING`、`PREFIXING` 和 `SUFFIXING`，没有 `DATA-POINTER`。

10.0 和 11.0 也采用 docs.rocketsoftware.com 的英文表（Visual COBOL 10.0 for Eclipse (Windows) 的 `ts_AAzlpNLhEtIU66aNXAg`，2026-11-10 版；11.0 的 `FS3BfOSjm3z70o3SWTOicQ`，2026-11-25 版，与 12.0 的相同；`reference/micro-focus/visual-cobol-10.0-en/`、`visual-cobol-11.0-en/`），而不是 amc 的日文表：

- 10.0 和 11.0 的 amc 日文表与 8.0 的文件逐字节相同（VC80、VC100 和 VC110 的 `HRLHLHARES01U005` 一样，分别于 2024-10-28 和 2025-12-17 上传），在 23 和 24 没有任何词，而同一目录下的指令页面给出的默认值却是 `MF"23"`（VC100）和 `LANGLEVEL"24"`（VC110）（HRCDRHCDIR4E）。
- 10.0 的发行说明（2024-06-26）说有「a new default level (MF"23") of reserved words」，以及「a number of reserved and context-sensitive words have been added」（666134）；11.0 的发行说明（2025-09-05）说到 `JSON PARSE` 的 `IGNORING` 短语和原生代码中的 `CONDITION-VALUE`，Visual Studio 版说有「a new LANGLEVEL (LANGLEVEL"24")」。
- microfocus.com 在 2025 年的 9.0 英文表（Wayback Machine，`vc90/EclUNIX`，2025-03-20）与 docs.rocketsoftware.com 上的逐词相同，所以那里的表重新发布时没有改动。
- 与它相比，10.0 在 16 增加 `VALIDATING`，在 21 增加 `CONSTANT`、`LOC` 和 `UTF-8`，在 22 增加 `BOOL` 和 `BYTE-LENGTH`，在 23 增加 `CODEPAGE`，并且只把 `FIXED` 作为上下文相关词；11.0 在 24 增加 `CONDITION-VALUE` 和 `IGNORING`。

没有找到 10.0 或 11.0 当年的英文表（查找记录见 [evidence.md](evidence.md#mf-reserved-words-10-11)），所以单个词没有当年的表来定日期，但所有有日期的证据都与这些表一致，而与 amc 的表不符（2026-12-18）。

<a id="note-6"></a>

## 注 6：Micro Focus 的布局

`SYNCHRONIZED` 和 64 位已完成（见[关于记录布局的补充](compatibility.md#关于记录布局的补充)，注 ²¹ 和 ²⁰）。指针类 usage 的大小：

- `THREAD-POINTER` 与地址一样长，使用 `P64` 时为 8 字节。它存放线程的句柄，库例程把句柄作为 `cblt-pointer`（`USAGE POINTER`）接受，示例把这样的数据项 `BY VALUE` 作为 `CBL_THREAD_IDDATA_GET` 的 thread-id 传递（Server Express 2.2 的 mtwrit 和 mtcblr，Visual COBOL 8.0 的 BKMTMTWRITS012 和 014）。
- `FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER` 和 `SEMAPHORE-POINTER`：没有手册给出它们的大小（2026-12-17 和 2026-12-18 也在网上查过；见下），所以含有它们的数据项被拒绝（「the length of ... is not known」）。
- 「使用大型机方言时」`PROCEDURE-POINTER` 的大小已确定：从 COBOL/370 起的 IBM 方言，因为 COBOL/370 与 VS COBOL II 的唯一区别是 procedure-pointer 默认 8 字节而非 4 字节（2.1 至 11.0 的 HRLHLHNOTN；Object COBOL 4.1、Net Express 3.0 至 4.0、Server Express 2.0 至 4.0 的 lrfrnt）。

测试：`crates/cobaltite-interp/tests/micro_focus.rs` 的 `nchar_items` 和 `crates/cobaltite-rules/src/options.rs` 的 `micro_focus_dialects`。

`PROCEDURE-POINTER` 按方言的大小：

- 设定 `NOCOBOL370` 的 `DIALECT"ENTCOBOL"`、`"MVS"` 和 `"OS390"` 从 8.0（级别 22）起为 8 字节，之前为 4 字节（2.1 至 7.0 的 HRLHLHCLANU945 只写「COBOL370 指令」）。
- `"COBOL370"` 至 `"COBOL372"` 由其设定的 `COBOL370` 得 8 字节。
- `"OSVS"`、`"DOSVS"` 和 `"VSC21"` 至 `"VSC24"` 保持 4 字节。
- Siemens 大型机的 `"BS2000"` 未确定。

但 `DIALECT` 的这些值都因其设定的其他指令而被拒绝。

这些页面在各版本间相同：

- 存储的页面（`HRLHLHCLANU903` 至 `HRLHLHCLANU950`，其中有 POINTER 和 PROCEDURE-POINTER，944 和 945）在 2.1、2.2、2.2 Update 1、2.2 Update 2 和 2.3 中相同，`USAGE` 和 `SYNCHRONIZED` 的页面（`HRLHLHPDF40L` 至 `HRLHLHPDF40Q`）除标题外也相同（去掉标记和空白后比较，2026-12-18；`reference/micro-focus/enterprise-developer-<v>-ja/`）。
- 12.0 的这些页面与 11.0 的相同（`HRLHLHCLANU945`：「If a mainframe dialect or P64 directive is specified, then eight bytes of storage are allocated」；USAGE、SYNCHRONIZED、OCCURS、PICTURE、COMP-X 和 COMP-5、COMP-3、COMP-1 和 COMP-2 的页面文字相同，POINTER 和 POINTER-32 多一个链接；`reference/micro-focus/visual-cobol-12.0-en/`）。

2026-12-18 也查了这五种的大小，都没有找到：

- 同步原语的页面（`BKMTMTSYNCS007` 至 `S011`），其库例程的页面（`HRCLRHCALL36`、`38`、`46`、`48`，句柄是 `USAGE POINTER`，没有提到这些 usage），amc 上 5.0、8.0 和 11.0 的 `HHMXCHMIXL16` 和 GUID-8A3FBCAA，只给出 POINTER 和 PROCEDURE-POINTER 的大小；
- 在 docs.rocketsoftware.com 的所有书中检索「mutex-pointer」「event-pointer」「semaphore-pointer」「monitor-pointer」和「function-pointer」，结果在语言参考（MOVE，HRLHLHPDFA02；SET，HRLHLHPDFC03，说一个引用另一个所引用的项）、保留字表、JSON 和 XML GENERATE，以及 9.0 至 13.0 的 Messages Reference Guide 中，都没有大小；
- Wayback Machine 中 Server Express 2.0 的 `mtsync`、`mtcblr`、`mtwrit` 和 Net Express 3.1 的 `mtsync`；
- 网上。

◐：级别 1 至 9 和 13 至 15 没有自己的语言参考，采用有语言参考的最近版本的布局。

<a id="note-17"></a>

## 注 17：Pro\*COBOL 执行的内容

各版本相同。没有数据库时，由描述中的回答代替数据库；有 `[database]` 时，由 Oracle Database 执行这些语句（见下文）。

可以执行：

- 查询、游标（包括可滚动游标和 `WITH HOLD`）；
- `INSERT`、`UPDATE`、`DELETE` 和 `RETURNING`、宿主表和 `FOR`、`VARCHAR` 和 `EXEC SQL VAR`、指示变量；
- 方法 1 到 4 的动态 SQL 和 ANSI 动态 SQL；
- `COMMIT`、`ROLLBACK` 和保存点、`WHENEVER`、`CONNECT` 和 `AT`；
- 作为宿主变量的伪类型、`ALLOCATE` 和 `FREE`（也包括表）、运行时上下文、`ENABLE THREADS`；
- LOB 语句（BFILE 来自输入的描述），以及由 PL/SQL 块按其回答的行打开的游标变量；
- `SQLWARN` 的标志（也可来自回答）和 `PIC N` 按字符截断的文本；
- 字符宿主变量中作为字符的 NUMBER（12.2 的 4-8）；
- MODE=ORACLE 要求在每条语句作用域内的 SQLCA（NESTED=YES 时为 GLOBAL，`SQLCA.ANX` 给出 EXTERNAL 的）；
- ANSI 动态 SQL 中 `PIC X` 的字节类型 VARCHAR、VARRAW、RAW、LONG RAW、LONG VARCHAR 和 LONG VARRAW；
- [Pro\*COBOL 的选项](input.md#procobol-的选项)中的选项（包括 ASSUME_SQLCODE、DBMS、PICX、SELECT_ERROR、COMMON_PARSER、DEFINE、NESTED 和 ORACA）。ORACA=YES 时每条语句之后填写 ORACA：语句的文本、文件和行号；没有数据库，所以 COMMIT 和 ROLLBACK 之后游标缓存的统计为未知；
- SQLLIB 的例程 `SQLGLM`、`SQLGLS`、`SQLADR`、`SQLPRC`、`SQLPR2`、`SQLNUL` 和 `SQLROWIDGET`（带运行时上下文，或以空地址或 `BY VALUE` 的 0 表示默认上下文，见 [input.md](input.md#sqlrowidget)）也会被调用，方法 4 及其 SQLDA 在编译后的程序中同样可用。

带理由拒绝：

- 手册称为错误但没有说是哪个错误的 LOB 和游标变量的操作；
- 手册不支持的动态 SQL 中的游标变量；
- [被拒绝的 Pro\*COBOL 语句](input.md#被拒绝的-procobol-语句)中的那些。其中前两条于 2026-12-21 又在 docs.oracle.com 上查找（Pro\*COBOL 26ai 到 9.2、Pro\*C/C++ 26ai、Pro\*FORTRAN Supplement 21c、SQL Language Reference 26ai、Administrator's Guide 19c、Oracle Call Interface Programmer's Guide），没有找到（页面见 [evidence.md](evidence.md#procobol-the-refused-statements-in-the-manuals-on-docsoraclecom)）。超过一张表的子查询作为 DML 的表不被拒绝：由其答案或数据库决定。

### PL/SQL 块

PL/SQL 块像 `CALL` 一样按其回答执行；块中的 PL/SQL 本身不执行。但会按 PL/SQL Language Reference 26 第 14 章的语法图解析其结构（不符合语法图的文本作为 unknown 报告），以找出其中的表以及它对宿主变量做了什么（见[查找动态 SQL](input.md#查找动态-sql)）。

块中的赋值和控制流同样不在这里执行，因为手册把块放在数据库中：

- 程序把“an entire block”发送给服务器（Programmer's Guide 10.2，6-2、C-2）。
- Oracle 在“entering a PL/SQL block”时检查 VARCHAR 宿主变量的长度字段（6-1）。
- 预编译它需要 SQLCHECK=SEMANTICS 和 USERID，让 Pro\*COBOL 对照数据库检查它（6-2）。

PL/SQL 做什么由 PL/SQL User's Guide and Reference 规定，手册引用了它；reference/oracle 中有它的各个版本以及之后的 PL/SQL Language Reference，但按它们执行 PL/SQL 仍未完成。所以由代表数据库的回答说明块做什么。

### 使用数据库时

有 `[database]` 时，改由 Oracle Database 执行这些语句以及其中的块，解释器和编译后的程序都可以；那里执行什么、仍拒绝什么，见 [Pro\*COBOL 的数据库](input.md#procobol-的数据库)。测试：`apps/cobaltite-cli/tests/oracle`，用 `tools/oracle-test.sh` 运行。

### SQLERRD(3)

SQLERRD(3) 在使用回答和使用数据库时相同：

- `OPEN` 之后为 0（"zeroed after an OPEN statement"，Programmer's Guide 10.2，8-9；23，8-9）。
- PL/SQL 块之后为 1（"set to 1, not the actual number of rows fetched"，10.2，8-9；23，8-11，手册是就取多行的块说的）。
- `CONNECT`、`COMMIT`、`ROLLBACK`、`SAVEPOINT`、`PREPARE` 和 `CLOSE` 之后为 0，这是解读，手册未说明：它们不处理行，而 SQLERRD(3) 是"the number of rows processed by the most recently executed SQL statement"（查过：Pro\*COBOL 8.0.5、9.2、10.2、12.2 和 23，Pro\*C/C++ 11.2，Precompilers 1.8）。

已知差异：语句失败后它是"undefined"（8-9），数据定义语句之后手册未说明；这两种情况下保持原值。

其余未完成的内容见 todo.md。

<a id="note-18"></a>

## 注 18：Pro\*COBOL 各版本的功能

各版本的手册所述功能不同：8.0.5 有游标变量，但没有 LOB、`SQL-CONTEXT`、`SQL-ROWID` 和 ANSI 动态 SQL；8.1.5 有这些以及运行时上下文，但写明「Multithreaded applications are not supported in Pro\*COBOL」；8.1.6 增加了 `ENABLE THREADS` 和 THREADS=YES。从 11.1 起，`COMMON_PARSER=YES` 不接受 `INTO` 中不带冒号的宿主变量；这里按其默认值 `NO` 处理，除非给出 `--precompiler-option COMMON_PARSER=YES`，此时它会被拒绝。DBMS=V7 或 V8 时，没有指示变量的宿主表收到过长的文本会被拒绝，因为 8.0.5 版指南说这时出现 ORA-01406（10-6）。

用 `--sql oracle:V` 时，严格模式对引入之前的版本报告以下内容（依据各版指南中嵌入式 SQL 语句的附录及其「What's New」）：

- 1.8（Precompilers 1.8，附录 F）和 8.0.5（表 F-1，F-2 和 F-3）的 23 条语句相同；游标变量的 `ALLOCATE` 从 1.7 开始（Pro\*COBOL 1.8 Supplement）。
- 8.0.5：`DECLARE CURSOR` 的 `WITH HOLD`（“Starting with Pro\*COBOL 8.0”，8.0.5 版指南 8-5；Precompilers 1.8 没有 `HOLD`）。
- 8.1.5：`CALL`，`CONTEXT ALLOCATE`、`FREE` 和 `USE`，ANSI 动态 SQL 的描述符（`ALLOCATE`、`DEALLOCATE`、`GET` 和 `SET DESCRIPTOR`，以及用字面量、宿主变量或在 `SQL` 之后命名的描述符），`FREE` 和 LOB 语句（8.1.5 版指南的附录 F，F-1 至 F-4）；随没有单独指南的 8.1.3 而来的 LOB 伪类型、`SQL-ROWID`、`RETURNING` 和 `IN SYSDBA MODE`（9.2 版指南第 xl、xli 页）；`WHENEVER ... DO CALL`（第 xxxix 页）；`SQL-CONTEXT`（8.1.5 版指南 4-35）。Oracle 描述符即 COBOL 数据项，如 `USING DESCRIPTOR BIND-DSC`，8.0.5 也有（其指南 11-29）。
- 8.1.6：`ENABLE THREADS`（9.2 版指南第 xxxviii 页）。
- 11.1：可滚动游标，即 `SCROLL` 和 `FETCH` 的方向（11.2 版指南 5-14），以及 Db2 的数组语法，即 `INSERT` 的 `FOR :n ROWS` 和 `FETCH` 的 `ROWSET`（表 7-3，7-19）；COMMON_PARSER=YES 时 `SELECT`、`INSERT`、`DELETE`、`UPDATE` 和 `DECLARE CURSOR` 中的 SQL99 语法（11.1 版指南 2-8 和 14-13），指南只点名了其中的连接：PL/SQL 之外的 `JOIN`。SQL99 的其他形式按各版本的 SQL Reference 报告，从 11.1 起没有 COMMON_PARSER=YES 时也报告 SQL99 新增的那些（[input.md](input.md#procobol-的-sql-中的-sql99)）。
- 这些语句中 Oracle 自己的 SQL，按各发行版的 SQL Reference：`SAMPLE`（8.1.5），`ORDER SIBLINGS BY` 和 `INSERT ALL`（9.0），`AS OF`（9.2），`VERSIONS BETWEEN`、`MODEL`、`NOCYCLE` 和 `CONNECT_BY_ROOT`（10.1），`LOG ERRORS`（10.2），`PIVOT`、`UNPIVOT` 和 `SKIP LOCKED`（11.1），递归 `WITH`（11.2），`LATERAL`、`APPLY`、`FETCH FIRST`、`MATCH_RECOGNIZE`、`IS JSON` 和 `JSON_TABLE`（12.1），`WINDOW`（20），`GRAPH_TABLE`、没有 `FROM` 的 `SELECT`、`UPDATE` 和 `DELETE` 的连接、`RETURNING` 中的 `OLD` 和 `NEW` 以及 `GROUP BY ALL`（23），`QUALIFY`（26）（[input.md](input.md#procobol-中-oracle-自己的-sql)）。
- 12.2：数据库对象的名字最长 128 字节，之前为 30 字节（12.2 版指南「Changes in This Release」第 xxviii 页；Release Notes 12.2 第 1 页）。宿主变量以及游标和语句的名字「can be any length」，只有前 30 个字符（游标为 31 个）有效（10.2 版 2-5、6-22）。
- 23：`EXEC SQL VAR` 的 `BOOLEAN`（23 版指南「New Features in Pro\*COBOL Release 23c」1-2 和 5.4）。
- 23.6：`REQUEST BEGIN` 和 `REQUEST END`（26 版指南「Changes in Pro\*COBOL」和 5.10）。
- 26（23.26.1）：`SQL-VECTOR`（26 版指南 4.1.4 和 4.1.4.11）。

`DECLARE TABLE` 的列使用 Oracle 的内置数据类型（26 版指南 E.17），这些类型随数据库而来，按各版本的 SQL Reference：

- 1.8：`CHAR`、`DATE`、`LONG`、`LONG RAW`、`MLSLABEL`、`NUMBER`、`RAW`、`ROWID` 和 `VARCHAR2`（Precompilers 1.8 Programmer's Guide 第 3 章「Internal Datatypes」）。`FLOAT` 在 Oracle8 SQL Reference 8.0 中称为 ANSI 数据类型（2-12），它和其他 ANSI 及 Db2 类型都不报告。
- 8.0.5：`NCHAR` 和 `NVARCHAR2`（Oracle8 SQL Reference 8.0 的 2-8、2-9），`BLOB`、`CLOB`、`NCLOB` 和 `BFILE`（2-17、2-18）。它是最后一个有 `MLSLABEL` 的版本（2-20）；SQL Reference 8.1.5 只把它列为保留字，所以从 8.1.5 起报告。
- 8.1.5：`UROWID`（Oracle8i SQL Reference 8.1.5 的 2-23）。
- 9.0：长度后的 `BYTE` 或 `CHAR`（Oracle9i SQL Reference 9.0.1 的 character_datatypes::=，2-3），带或不带 `[LOCAL] TIME ZONE` 的 `TIMESTAMP`（2-20），`INTERVAL YEAR TO MONTH` 和 `INTERVAL DAY TO SECOND`（2-22）。
- 10.1：`BINARY_FLOAT` 和 `BINARY_DOUBLE`（SQL Reference 10g Release 1 的「Floating-Point Numbers」，2-14）。
- 20：`JSON`（SQL Language Reference 20c 的「JSON Data Type」，2-31）；其修饰符 `OBJECT`、`ARRAY` 和 `SCALAR` 按 23 版接受（第 2 章第 30 页）。
- 23：`BOOLEAN` 或 `BOOL`（SQL Language Reference 23ai 第 2 章第 34 页「Boolean Data Type」）和 `VECTOR`（第 39 页「Vector Data Type」）。

Trusted Oracle 的伪列 `ROWLABEL`（Precompilers 1.8 Programmer's Guide 表 3-2；Oracle8 SQL Reference 8.0 的 expr_form_I，3-79）从 8.1.5 起报告，因为 8.1.5 的 SQL Reference 中没有它。`INTO` 前的 `BULK COLLECT` 在 PL/SQL 之外的任何版本中都报告：它属于 PL/SQL（PL/SQL Language Reference 26 的「BULK COLLECT Clause」），而嵌入式的 `SELECT`、`FETCH` 和 `RETURNING` 只有 `INTO`（26 版指南 E.54、E.26、E.18、E.30 和 E.56）。

9.0 至 23 的语句与之前相同（各版指南的附录 E）。预编译器不是 Oracle 的时，无论哪种方言都报告其伪类型。

### JSON_VALUE、JSON_QUERY 和 JSON_EXISTS 的子句

这三个函数在语法中有各自的规则，所以每个子句按最早收录它的那一版 SQL Language Reference 报告。函数本身随 12.1 而来（其 SQL Language Reference 的 7-162、7-147、6-24）。`JSON_VALUE` 和 `JSON_QUERY` 只在带子句时报告，因为不带子句的调用可能是用户函数（测试 `oracle_sql_of_pro_cobol`）。

- 12.2：`JSON_VALUE` 和 `JSON_QUERY` 的 `ON EMPTY`，`EMPTY ARRAY` 和 `EMPTY OBJECT`，`JSON_EXISTS` 的 `PASSING`，返回类型 `DATE`、`TIMESTAMP` 和 `SDO_GEOMETRY`（7-176、7-161、6-33）。
- 18：`JSON_VALUE` 的返回类型 `CLOB`，`JSON_QUERY` 的 `CLOB` 和 `BLOB`，`VARCHAR2` 长度中的 `TRUNCATE`（7-173、7-158）。
- 19：`JSON_VALUE` 的对象类型返回值和 `ON MISMATCH`，`JSON_EXISTS` 的 `ON EMPTY`（19c 版第 180 页和第 26 页）。
- 20：`ALLOW` 和 `DISALLOW SCALARS`，`TRUNCATE TIME` 和 `PRESERVE TIME`（20c 的 7-170、7-193）。
- 21：`ALLOW` 和 `DISALLOW BOOLEAN TO NUMBER`，长度之后的 `TRUNCATE`，`JSON_QUERY` 的 `ON MISMATCH`（7-190、7-167）。
- 23：`TYPE (STRICT | LAX)`，`KEEP` 和 `OMIT QUOTES`，`JSON_VALUE` 的返回类型 `BOOLEAN`，`JSON_QUERY` 的返回类型 `JSON` 和 `VECTOR` 以及 `PASSING`（23ai 第 229 页和第 195 页）。

<a id="the-other-sqljson-functions"></a>

### 其他 SQL/JSON 函数

其他 SQL/JSON 函数和条件都有各自的语法规则，SQL 和 PL/SQL 块共用。每个函数及其每个子句，按图中首次出现它的发行版的 SQL Language Reference 报告（reference/oracle/sql-img-text-12.1 到 26；测试 `versions_of_pro_cobol`）。被报告的函数只在函数名处报告一次，其中的子句不再重复报告。

函数本身：

- 12.1：`JSON_TABLE`（7-154）、`IS JSON`（6-21）和 `JSON_TEXTCONTAINS`（6-27）。
- 12.2：`JSON_ARRAY`、`JSON_ARRAYAGG`、`JSON_DATAGUIDE`、`JSON_OBJECT` 和 `JSON_OBJECTAGG`（7-153 到 7-159）。
- 18：`JSON_EQUAL`（18c 的 6-27）。
- 19：`JSON_MERGEPATCH`、`JSON_SERIALIZE` 和 `JSON_TRANSFORM`（第 7 章第 151、165、177 页，E96310-34）。
- 20：`JSON_SCALAR`（7-176）。

括号中只有表达式的调用可能是用户自己的函数，所以与 `JSON_VALUE` 一样，只有带子句时才报告（[input.md](input.md#procobol-中-oracle-自己的-sql)）。`JSON_TABLE`、`JSON_OBJECTAGG`、`IS JSON`、`JSON_EQUAL` 和 `JSON_TEXTCONTAINS` 总是报告，因为用户函数的调用没有这种形式。

它们的子句：

- 18：
  - `JSON_ARRAY`、`JSON_ARRAYAGG`、`JSON_OBJECT` 和 `JSON_OBJECTAGG` 的 `STRICT` 和 `WITH UNIQUE KEYS`（18c 的 7-147 到 7-156）。
  - `JSON_ARRAY` 和 `JSON_OBJECT` 的返回类型 `CLOB`，以及返回类型 `BLOB`。
  - `JSON_TABLE` 中：没有类型的列、`TRUNCATE`、点号路径、`EXISTS` 以外的列的 `ON EMPTY`、不带 `PATH` 的 `NESTED`（7-164、7-165）。
- 19：
  - `JSON_OBJECT` 中的 `*`、表的所有列（`T.*`）和 `key : value`，以及 `JSON { ... }`（json_object::=，19c 第 152 页）。
  - 没有路径的 `JSON_TABLE`、它的 `ON EMPTY`，以及 `EXISTS` 列的 `ON EMPTY`（第 166 页）。
  - `JSON_DATAGUIDE` 的格式和标志（第 149 页）。
- 20：
  - 返回类型 `JSON` 和 `WITH TYPENAME`。
  - `JSON [ ... ]`（20c 的 7-154）。
  - `JSON_TRANSFORM` 的 `PASSING`（7-190）。
  - `JSON_TABLE` 列的 `ALLOW` 和 `DISALLOW SCALARS`（7-179）。
- 21：
  - `IS JSON` 的 `ALLOW` 和 `DISALLOW SCALARS`（21c 的 6-26）。
  - `JSON_TABLE` 列的 `ON MISMATCH`（7-176）。
- 23：
  - `JSON_ARRAYAGG` 和 `JSON_OBJECTAGG` 的 `FILTER (WHERE ...)`（23ai 第 182、193 页）。
  - `JSON_ARRAY` 中的查询（第 179 页），不当作 SQL99 的标量子查询。
  - `JSON_SERIALIZE` 的 `ORDERED`（第 203 页）。
  - `JSON_SCALAR` 的 `ON ERROR` 和 `EMPTY STRING ON NULL`（第 202 页）。
  - `JSON_TRANSFORM` 的返回类型 `BOOLEAN` 和 `VECTOR`（第 216 页）。
  - `JSON_TRANSFORM` 中 `REMOVE`、`INSERT`、`REPLACE`、`APPEND`、`SET`、`RENAME`、`KEEP`（19 到 21 已有）以外的操作（operation::=，第 217 页）。
  - `IS JSON` 的修饰符、括号中的参数和 `VALIDATE`（第 30 页）。

在 PL/SQL 块中，带子句的 SQL/JSON 函数按 PL/SQL 的发行版报告：从 12.2 起，若其首个子句的发行版更晚，则从那个发行版起。

PL/SQL Language Reference 不允许其中一些函数出现在 PL/SQL 的表达式中，只允许出现在 SQL 语句中（"SQL Functions in PL/SQL Expressions"）。各版本的列表：

- 12.2（2-46）：`JSON_ARRAYAGG`、`JSON_OBJAGG`（`JSON_OBJECTAGG`）、`JSON_TABLE` 和 `JSON_TEXTCONTAINS`。
- 18 和 19（18c 的 2-47）：以上各项加 `JSON_EQUAL`。
- 20（3-47）、21（3-46）、23 和 26：`JSON_ARRAYAGG`、`JSON_DATAGUIDE`、`JSON_MERGEPATCH`、`JSON_OBJECTAGG`、`JSON_TABLE`、`JSON_TRANSFORM` 和 `JSON_TEXTCONTAINS`。`JSON_EQUAL` 不再在列表中。

严格模式在 PL/SQL 表达式中（其 SQL 语句之外）报告这样的函数，并给出该版本的页码：

- `JSON_OBJECTAGG` 和 `JSON_TABLE`，从 12.2 起。
- `JSON_ARRAYAGG`，从 12.2 起，带子句时。
- `JSON_MERGEPATCH` 和 `JSON_TRANSFORM`，从 20 起，带子句时。

不报告：

- PL/SQL 表达式中的 `JSON_TEXTCONTAINS`、`JSON_EQUAL` 和 `JSON_DATAGUIDE`。它们的调用中只有表达式，可能是用户自己的函数，而在 PL/SQL 中用户函数也可以返回 `BOOLEAN`。
- 同样的原因，那里不带子句的 `JSON_ARRAYAGG`、`JSON_MERGEPATCH` 或 `JSON_TRANSFORM` 调用。
- `JSON(expr)` 和 `JSON_ID`，它们的调用与任何函数相同。

<a id="blocks-of-plsql-by-version"></a>

### 各版本的 PL/SQL 块

在 `EXEC SQL EXECUTE` 的块中，严格模式报告较晚的 PL/SQL 版本才有的内容，并在每个版本中报告匿名块不能有的内容（测试 `versions_of_pro_cobol`）。页码是各书「What's New」或正文的页码：10.2 及以前为 PL/SQL User's Guide and Reference，11.1 起为 PL/SQL Language Reference。

任何版本中匿名块都不能有的内容（PL/SQL Language Reference 26，未注明时为第 14 章；`EXECUTE` 块中的子程序都是嵌套的）：

- `PIPELINED`（第 137 页），`PARALLEL_ENABLE`（134），`RESULT_CACHE`（153）。
- `ACCESSIBLE BY`、`DEFAULT COLLATION` 和 `AUTHID`（第 9 章第 3 页；141）。
- 调用规范，`LANGUAGE`、`MLE` 或 `EXTERNAL`（第 26 页）。
- `PRAGMA DEPRECATE`（58），`RESTRICT_REFERENCES`（151），`SERIALLY_REUSABLE`（164），`SUPPRESSES_WARNING_6009`（180）。
- 嵌套块中的 `PRAGMA AUTONOMOUS_TRANSACTION`（第 7 章第 56 页，Example 7-45）；在块本身或嵌套子程序中可以有（第 11 页）。

各版本新增的内容，在其之前的版本中报告：

- 8.0：嵌套表和 `VARRAY`（4-5），LOB 类型（2-19），`NCHAR` 和 `NVARCHAR2`（2-17）。Pro\*COBOL 1.8 的 PL/SQL 2.3 只有 `INDEX BY BINARY_INTEGER` 的表。
- 8.1.5：`EXECUTE IMMEDIATE`（11-58），对字符串的 `OPEN FOR`（10-5），`FORALL`（4-32），`BULK COLLECT`（4-34），`SQL%BULK_ROWCOUNT`（4-36），`NOCOPY`（5-63），`PRAGMA AUTONOMOUS_TRANSACTION`（5-53）。
- 8.1.6：`EXECUTE IMMEDIATE` 的 `RETURNING INTO`（11-61），`FETCH` 的 `LIMIT`（4-39），`DETERMINISTIC`（7-6）。
- 9.0：`CASE` 语句和表达式（4-5、2-31），`TIMESTAMP` 和 `INTERVAL`（3-15），日期时间字面量（2-9），`EXTRACT`（3-21），长度后的 `CHAR` 和 `BYTE`（3-5），`PIPE ROW`（8-35），`SAVE EXCEPTIONS` 和 `SQL%BULK_EXCEPTIONS`（5-38），`EXECUTE IMMEDIATE` 的 `BULK COLLECT`（11-12），`MERGE`（13-117）。
- 9.2：`INDEX BY PLS_INTEGER` 和 `VARCHAR2`（5-4、5-8），`TREAT`（p. xxxi），`INSERT` 和 `UPDATE` 中的记录（5-61、5-62）。
- 10.1：`INDICES OF` 和 `VALUES OF`（11-8），`BINARY_FLOAT`、`BINARY_DOUBLE` 及其字面量（3-3），集合的比较（5-16），`MULTISET UNION`、`INTERSECT` 和 `EXCEPT`（5-13）。
- 10.2：条件编译，`$IF`、`$ERROR` 和 `$$name`（2-31）。
- 11.1：`CONTINUE`（13-31），`PRAGMA INLINE`（13-73），`SIMPLE_INTEGER`、`SIMPLE_FLOAT` 和 `SIMPLE_DOUBLE`（3-3）。
- 12.1：`PRAGMA UDF`（13-115）。
- 12.2：`PRAGMA COVERAGE`（13-46），作为长度的静态表达式（2-49），以及带子句的 `JSON_VALUE`、`JSON_QUERY` 和 `JSON_EXISTS`：它们从 12.2 起才是 PL/SQL 中的 SQL 运算符（p. xxxix，2-46）。
- 18：限定表达式的索引选择（5-18）。
- 20：限定表达式的迭代器选择和 `FOR` 的扩展迭代器（1.1.2、1.1.1）。
- 21：限定表达式的 `OTHERS =>`（6-18）。
- 23：`WHEN` 后的值列表和悬空谓词（1-4、3-44），`VECTOR`（4-15）。

不报告的内容，因为从文本无法与之前已有的形式区分：

- 方法 `EXTEND`、`TRIM` 和 `LIMIT`（8.0）：它们可能是记录的字段。2.3 的表有 `EXISTS`、`COUNT`、`FIRST`、`LAST`、`PRIOR`、`NEXT` 和 `DELETE`；块中的嵌套表或 `VARRAY` 是在块中声明的，因而已在声明处报告。
- `typemark(expr)` 和 `typemark()`（21）：它们是调用。
- `IN` 后的单个表达式（20）：它是游标或表达式。

<a id="note-19"></a>

## 注 19：OpenESQL

埋め込み SQL 文（HRDBRHESQLOE01）的每条语句都能解析，包括其语法的各个格式和各页的示例（解析器的测试 `openesql`）。OpenESQL 与 Pro\*COBOL 和 Db2 共有的部分是同一个语法。没有 `sql = "openesql"` 时，`cobaltite run` 拒绝只属于 OpenESQL 的内容。

能解析的语句和形式：

- `EXECSP`、`QUERY ODBC`、`BEGIN TRAN`、`SAVE TRANSACTION`、`GET NEXT RESULT SET`、`RESET CONNECTION`、`SYNCPOINT`、`GET HDBC`、`GET HENV`、`BIND`、`GET` 和 `UNBIND CONNECTION`；
- `INSERT`、`UPDATE` 或 `DELETE`（带 SQL Server 的 `OUTPUT`）之前的 `INTO`，`AT` 之前的 `FOR`；
- `DECLARE CURSOR` 的选项及其存储过程、`QUERY ODBC` 和 `OUTPUT` 的游标；
- `:R = CALL` 以及带名字和方向的参数；
- `CONNECT` 的六种格式及 `WITH PROMPT` 和 `RETURNING`；
- `SET AUTOCOMMIT`、`CONCURRENCY`、`OPTION`、`SCROLLOPTION`、`TRANSACTION ISOLATION`、`TRACELEVEL` 和 `ERRORMAP`，以及 `SET :H = CURRENT CONNECTION`、`CURRENT DATABASE` 和 `OPTION`；
- `GET CURRENT DIAGNOSTICS`、`DESCRIBE CURSOR`、`FETCH PREVIOUS`；
- 不带 `DO` 的 `WHENEVER ... PERFORM`、不带 `SAVEPOINT` 的 `ROLLBACK TO`、`COMMIT` 和 `ROLLBACK` 的 `TRAN`；
- 不带 `INTO` 的 `INSERT`，以及 `SET OPTION` 示例中 `FROM` 之后的 `INTO`。

`QUERY ODBC` 的示例写 `TABLETYPE`，其语法写 `TYPE`，两者都接受。语义分析知道这些语句设置哪些宿主变量（`GET HDBC`、`CALL` 的结果、`CONNECT` 的 `RETURNING`），`WHENEVER ... PERFORM` 与 `DO PERFORM` 一样执行该段落。

源程序中 Micro Focus 的指令 `SQL` 也选择 OpenESQL，因为对原生代码其默认是 `DBMAN=ODBC`（HRDBRHSQLO0H）；其选项的作用见 [input.md](input.md#openesql)。

### 执行的内容

有它时，这些语句与其他语句一样用描述中的答案执行（[input.md](input.md#openesql)），内置的 `SQLCA` 是 SQLCA データ構造体（HRDBRHESQL15）页面上的那个：

- `BEGIN TRAN`、`SYNCPOINT`、`RESET CONNECTION`、`BIND` 和 `UNBIND CONNECTION`、`SAVE TRANSACTION`、`COMMIT` 和 `ROLLBACK` 的 `TRAN`，以及 `SET` 的各项设置得到 `sqlcode`，或 `other-sql` 所说的值。
- `SET :H = CURRENT CONNECTION`、`GET HDBC`、`CONNECT` 的 `RETURNING`、带 `OUTPUT` 的 `INSERT`、`UPDATE` 或 `DELETE` 之前的 `INTO`，以及 `:R = CALL` 得到一行；`EXECSP` 以及带名字和方向的参数与 `CALL` 相同。
- 游标可以是存储过程、`QUERY ODBC` 或 `OUTPUT` 的游标；`KEYSET`、`DYNAMIC` 和 `STATIC` 可以滚动，`FORWARD` 不能（SET SCROLLOPTION）。
- `FOR` 之后的 `AT` 是该语句的 `AT`，`SELECT ... INTO` 之前的 `FOR` 与 Pro\*COBOL 相同：行数取各表、`FOR` 和结果行数中最小的（SELECT INTO）。
- `WHENEVER SQLWARNING` 对应 SQLCODE +1，100 以外的其他正值不属于任何条件（WHENEVER）。
- 找到多行的 `SELECT ... INTO` 保留第一行，并给出 +1、`21000` 和 `SQLWARN4`，即没有 `CHECKSINGLETON`、`NOCHECKSINGLETON` 和 `ANSI92ENTRY` 时的结果（SELECT INTO、CHECKSINGLETON）。
- `FETCH` 把它取到的行数放入 `SQLERRD(3)`（FETCH）。
- `SQLERRD(1)` 和 `SQLERRD(2)` 是服务器错误的编号和严重程度，描述不提供它们：查看它们的程序会被拒绝。
- 带表的 `CALL` 如同对每一行（全部行，或 `FOR` 所说的行数）各调用一次过程，一个作为表的参数使其他参数都成为表（ストアド プロシージャおよび結果セットの操作）。只有部分参数是表，或带表又有返回值的 `CALL` 被拒绝。
- `GET NEXT RESULT SET` 在还有结果集时给出 0，最后一个之后给出 100 和 `02000`（GUID-B5756FC8；`OPEN` 的答案在 `result-sets` 中给出它们，见 [input.md](input.md#openesql)）；其前的 `AT` 被拒绝。
- `SET AUTOCOMMIT ON` 和 `OFF`，以及指令 `AUTOCOMMIT`、`TRANSACTION=AUTO` 和 `ESQLVERSION=2.0`：在自动提交模式下每条语句之后提交，直到 `BEGIN TRANSACTION`；这是否关闭已打开的游标，没有页面说明，因此那时对其执行 `FETCH` 需要自己的应答（HRDBRHSQLO06、GUID-89019343，见 [input.md](input.md#openesql)）。

仍然拒绝的，因为页面没有说明：

- `EXECUTE IMMEDIATE` 之前的 `FOR`（该语句没有宿主变量）；
- 没有游标或 `INTO` 的 `QUERY ODBC` 和 `OUTPUT`；
- `FETCH PREVIOUS`，FETCH 页面把它与 `PRIOR` 并列为“一つ前の行”和“前の行”。

因为这里做不到而拒绝的：

- `WITH PROMPT`（它在对话框中询问）；
- `DATASET`（只用于 OpenESQL Managed Runtime）；
- `DESCRIBE CURSOR`（不执行 OpenESQL 的 SQLDA）。

对这些做了网上搜索（2026-12-17）：

- "OpenESQL FETCH PREVIOUS PRIOR difference Micro Focus embedded SQL"：英文页面用的是同样的词；Informix 把它们当作同义词，但那不是 OpenESQL 的手册。
- "OpenESQL "SET AUTOCOMMIT ON" cursor closed commit Micro Focus"：找到 Visual COBOL 的 CLOSE_ON_COMMIT 和 AUTOCOMMIT 指令；另一产品 Ingres 在 CLOSE 时提交。
- "Micro Focus OpenESQL CALL "FOR :host_integer" stored procedure host arrays"：存储过程的页面，现已放入 reference。

对手册未说明之处做了网上搜索（2026-12-17），搜索词为 "OpenESQL "QUERY ODBC" TABLETYPE Micro Focus" 和 "Micro Focus OpenESQL "SET :host_variable" "OPTION" DATEDELIM embedded SQL"：

- 结果显示 microfocus.com 上 Visual COBOL 3.0 和 6.0 的英文页面有同样带 `TABLETYPE` 的示例。
- 关于 `SET :H = OPTION` 后的值是什么意思，以及不带引号的 `DATEDELIM` 字符，没有找到说明，后者不接受。

### 严格模式

有 `--strict` 和 `sql = "openesql"` 时，这些语句按其语法图检查：HRDBRHESQL 页面的 50 个，以及 埋め込み SQL 文 下其他页面的 12 个（`SAVEPOINT`、`SAVE TRANSACTION`、`RELEASE SAVEPOINT`、`RESET CONNECTION`、`GET DIAGNOSTICS`、`DECLARE STATEMENT`、`INTO`、`SET host_variable`、`GET NEXT RESULT SET`、`SYNCPOINT`、`PERSIST` 和 `SET ERRORMAP`），每个都在 `crates/cobaltite-parser/tests/diagrams/openesql` 中转写一次（测试 `diagrams_of_open_esql`）。

语法图生成的每个句子都被接受；为此在语法中加入了 `PERSIST` 和不带 `=` 的 `SET :H OPTION`（SET host_variable 的示例）。

语法接受而语法图没有、其他这些页面也没有的内容会被报告：

- 页面没有画出 `FOR` 的语句上的 `FOR`（`OPEN`、定位 `DELETE`、`DECLARE CURSOR` 中的语句，即 HRDBRHESQL04 的"FOR 句を使用しないでください"），以及带数字的 `FOR`；
- 页面没有画出 `AT` 的语句上的 `AT`、带宿主变量的 `AT`（HRDBRHESQL09）或 `FOR` 之前的 `AT`；
- 在 OpenESQL 自己处理的语句中其他预编译器才有的内容：`DECLARE CURSOR` 和 `FETCH` 中 Db2 的选项、游标变量、`OPEN`、`CALL` 和 `EXECUTE` 的 `INTO`、ANSI 动态 SQL、`WHENEVER ... STOP`、`DO` 和 `GO TO`、`COMMIT HOLD`、`COMMENT` 和 `FORCE`、Pro\*COBOL 的 `CONNECT` 的选项、寄存器的 `SET`（HRDBRHESQL0H：数据库的 `SET` 要通过 `EXECUTE IMMEDIATE`），以及页面没有的 `SET OPTION` 选项和 `GET DIAGNOSTICS` 项目。

规格中的 `flagged:` 行是示例，并注明页面。交给驱动程序的 SQL 不检查：查询、条件、`INSERT` 的值，以及没有页面的语句，例如 `CREATE TABLE`。

语法图的画法与页面的意思不同时，规格在 `note` 中说明：

- `CALL` 和 `EXECSP` 的 `:result_hvar` 没有画 `=`；
- `DECLARE CURSOR` 的 `OPTIMIZE FOR n ROWS` 被画成第四种查询；
- `SET OPTION` 的值；
- SELECT INTO 的 `select_list` 被画成可选，实际是必需的（HRDBRHESQL0Ta 的 `known:`）。

OpenESQL 的关键字（HRDBRHESQL14：自身的 130 个，ODBC 的 239 个；BKDBDBESQLS010）作为游标名、预处理语句名（`PREPARE`、`EXECUTE` 和 `DESCRIBE` 的）以及数据库对象名时会被报告（测试 `reserved_words_of_open_esql`）。

### 其他版本

其他版本的页面已与 11.0 比较：`reference/micro-focus` 中 Visual COBOL 3.0 到 12.0 和 Enterprise Developer 2.1 到 12.0 的日文和英文页面，按每条语句的页面比较；一个版本指该编号的两个产品。每个语法图都写明画法相同的版本，不同的语法图各有自己的规格 `<id>@<versions>.ebnf`（22 个；连同只有 Enterprise Developer 才有的 3 条语句 `ALLOCATE CURSOR`、`ASSOCIATE LOCATORS` 和 `CALL` 的格式 2，共 87 个规格）。

2026-12-19 的核对：

- Enterprise Developer 2.2 的 update 1 和 update 2 的每个语法图都与 2.2 相同（页面只在 HTML 头部、正文语言和示例的引号上不同）。
- `PERSIST`（BKDBDBESQLS027）：Enterprise Developer 2.1 到 2.3 在“构文は次のとおりです”（The syntax is:）之后用一行给出 `PERSIST cursor_name TO xml_destination`，即 3.0 的语句，没有 `AT`；其规格现为 `BKDBDBESQLS027a@2.1-3.0`。
- 有的页面把主变量写作 `:row_count`、有的写作 `:host_integer`（HRDBRHESQL0F、0G、0H、10），或者画的线长一个字符（HRDBRHESQL11），语法相同，只用一个规格。

各版本的差异：

- 4.0 之前大多数语句没有 `AT`。
- 2.1 到 2.3 的 `SET OPTION` 只有 `QUERYTIME`、`LOGINTIME`、`APPLICATION` 和 `HOST`，`FETCH` 没有指示变量，`ROLLBACK` 没有 `TO SAVEPOINT`。
- `SET TRACELEVEL` 到 6.0 为止只到 4。
- 2.2 和 2.3 的 `GET DIAGNOSTICS` 项目较少。
- 2.1 到 2.3 把 `:host_integer` 叫作 `:row_count`，语法相同。
- Visual COBOL 3.0 和 11.0 的英文页面没有日文页面中的 `DATASET`。

由于没有任何东西告诉严格模式 OpenESQL 的版本，所有版本是同一级别：任何版本画出的都接受，需要本机代码所没有的东西的则报告：

- 2.1 到 2.3 以及 Enterprise Developer 7.0 和 8.0 英文页面的 `EXEC ADO`（`BIND`、`GET` 和 `UNBIND CONNECTION`），属于 ADO.NET（Enterprise Developer 7.0 的 GUID-85E9CEC5）；
- `DECLARE CURSOR` 和 `CLOSE` 的 `WITH RETURN`，只用于 SQL CLR 存储过程，即 .NET 程序（Enterprise Developer 7.0 到 10.0 和 Visual COBOL 12.0 英文页面的 HRDBRHESQL08 和 HRDBRHESQL05）。

一个 `DECLARE CURSOR` 中可以写多个查询，每个后面跟 `;`，每个查询给出一个结果集（测试 `cursor_of_several_queries_of_open_esql` 和 `other_precompilers_in_open_esql`）。

- 这不只属于 SQL CLR，而是原生 OpenESQL 的写法。Visual COBOL 11.0 的标准 OpenESQL 程序也可以写：
  - HRDBRHESQL08（DECLARE CURSOR）的正文；
  - GUID-F76DC9CA（OpenESQL カーソルおよび結果セットの操作）的示例。
- 语法图只在 Enterprise Developer 7.0 到 10.0 和 Visual COBOL 12.0 的英文页面中画出这种写法。
- 最后一个查询之后的 `;` 可以省略；GUID-F76DC9CA 的示例写了它。
- `FETCH` 读取第一个结果集，`GET NEXT RESULT SET` 转到下一个结果集。
- 这些查询合起来是输入描述中的一条语句；第二个及以后的结果集写在其 `OPEN` 的回答的 `result-sets` 中。
- 没有 `sql = "openesql"` 时，作为 OpenESQL 的写法拒绝。

### 其他预编译器的语句

其他预编译器的语句也会被报告（测试 `other_precompilers_in_open_esql`）。

- 只有在指令 PROCOB 下才被接受：`VAR`、PL/SQL 块、`INSERT`、`UPDATE` 和 `DELETE` 中的 `RETURNING`、`FETCH` 和 `SELECT INTO` 中不带冒号的宿主变量，以及 `CALL function_name (...) INTO :result_hvar`（Enterprise Developer 7.0 到 10.0 和 Visual COBOL 12.0 中 CALL 的格式 2，"the Pro*COBOL syntax for calling database functions"）。PROCOB 需要 `DBMAN=ADO`，只适用于 .NET 应用程序（Enterprise Developer 7.0 的 GUID-3492935C，8.0 到 10.0 和 Visual COBOL 12.0 相同），而 Visual COBOL 11.0 的指令（HRDBRHSQLO03）中没有 PROCOB。
- `ALLOCATE CURSOR` 和 `ASSOCIATE LOCATORS`（Enterprise Developer 11.0 的 GUID-9AF327F1 和 GUID-CD58633C）用于以 `DBMAN=ODBC` 和 `DIALECT=MAINFRAME` 编译的 SQL CLR 存储过程的客户端，Visual COBOL 11.0 没有这个选项。
- `DECLARE TABLE` 在 MDCLGEN 写入它的工作存储节中被接受，在过程部中被报告（COBES0115，HRDBRHSQLE0O）。
- 过程部之外的 `SELECT` 被报告（COBES0114，HRDBRHSQLE0N）。
- `TYPE`、`ARRAYLEN`、`CONTEXT`、`ENABLE THREADS`、宿主变量的 `ALLOCATE` 和 `FREE`、`ALLOCATE`、`DEALLOCATE`、`GET` 和 `SET DESCRIPTOR`，以及 LOB 语句，没有任何页面提到，并照此报告。

查找范围：`reference/micro-focus` 中 Visual COBOL 3.0 到 12.0 和 Enterprise Developer 2.3 到 12.0 的日文和英文全部页面，以及 Net Express 和 Server Express；其中包括 埋め込み SQL 文（HRDBRHESQL25）、EXEC SQL 文（GUID-442862E5）、关键字（HRDBRHESQL14）、指令（HRDBRHSQLO03 及其后的页面）和预处理器的消息（COBES）。结果：

- 只有 PROCOB 的页面提到 `EXEC SQL VAR`。
- `SQL-CURSOR` 只是保留字（HRLHLHARES04）。
- `LOCK TABLE` 在 XDB 的 SQL 参考（HRQRRHSQLX3N）中，不属于 OpenESQL。

<a id="note-21"></a>

## 注 21：Micro Focus 的 `SYNCHRONIZED`

默认（`NOIBMCOMP`）时该子句仅起说明作用（HRLHLHPDF40N）；使用 `IBMCOMP` 时，`COMP` 和 `COMP-5` 按其大小对齐（HRLHLHCLANU936、938）。不确定、没有偏移的：`IBMCOMP` 下带 `SYNC` 的 `POINTER`、`PROCEDURE-POINTER`、`PROGRAM-POINTER`、`INDEX`、`COMP-1`、`COMP-2` 和 `OBJECT REFERENCE`（HRLHLHCLANU944、945 没有给出填充字节数）；`MFSYNC` 下带 `SYNC` 的二进制数据项（HRCDRHCDIR83）；`ACUSYNC` 或 `DIALECT"ACU"` 下所有可对齐的数据项（GUID-363C40C7）。测试：`crates/cobaltite-semantics/tests/model.rs` 中的 `micro_focus_sync_is_documentary_by_default`、`micro_focus_sync_with_ibmcomp`、`micro_focus_mfsync_is_uncertain` 和 `micro_focus_acusync_is_uncertain`，以及 `crates/cobaltite-interp/tests/micro_focus.rs` 中的 `synchronized_items`。

<a id="note-22"></a>

## 注 22：`STRING` 送入数字项，以及关系条件中括号里的数据项（B4）

两者都仍然拒绝。2026-12-19 查了 `reference/micro-focus` 下全部 86 个文件夹，英文和日文，按文字也按页面 ID，并看了每个方言图标（alt 文字、GIF 文件 `dialov.gif`，或注释 `<!--DIAL TYPE=OV-->`）。`STRING` 的规则在每个版本都一样：identifier-3 "must represent an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause"（一意名-3は、基本英数字データ項目とする。編集記号またはJUSTIFIED句を伴っていてはならない），没有图标。接收项上仅有的图标是：`[ANS85]`，不可部分引用；`[MF]` 或 `[MF][OS390]`，可部分引用；`[ENT][MF]`，动态长度项（ED 和 VC 7.0 起，日文）；`[Rocket][Enterprise COBOL for z/OS]`，三者一致时可为 NATIONAL 或 UTF-8（VC 11.0 和 12.0，英文）。关系条件只有 "A nonnumeric literal can be enclosed in parentheses"（文字定数はかっこで囲むことができる），总在 OS/VS COBOL 和 VS COBOL II 之下，从不在 `[MF]` 下。括号里的标识符是算术表达式，其操作数须为数字（HRLHLPDF603）；括号只用于下标、函数参数、部分引用、算术表达式和条件（HRLHLHCLANU904）。

| 文件夹 | `STRING` 的规则 | 关系条件 | 括号中常量上的图标 |
|---|---|---|---|
| LEVEL II COBOL（1984 年 2 月、1985 年 5 月） | 第 3-97 和 3-113 页，作 identifier-7 | 第 3-37 和 3-39 页：无括号中的常量 | 无 |
| OC 4.1、OC 4.1.20 UNIX、OCDS 4.1.40、NX 3.0、3.1、4.0、SX 1.0、2.0、2.0.11 SP1、2.2 SP1、MFE 2.5 SP1 | lrpdfc.htm | lrpdf6.htm | `dialov.gif`（OSVS 和 VSC2） |
| SX 2.2 ja、SX 4.0 SP1 ja、SX 4.0 SP2（classic） | lrpdfc.htm | lrpdf6.htm | `dialov.gif` |
| MFE 3.0 | lrpdfc.htm、lhpdfc07.htm | lrpdf6.htm、lhpdf60a.htm | `dialov.gif`；`[OSVS][VSC2]` |
| NX 5.0、NX 5.1 WP1、SX 4.0 SP1、SX 4.0 SP2、SX 5.0、SX 5.1 WP2 | lhpdfc07.htm | lhpdf60a.htm | `[OSVS][VSC2]` |
| SX 5.0 ja、SX 5.1 ja | lhpdfc07.htm | lhpdf607.htm | `dialov.gif` |
| NX 5.0 ja | 不在 lrpubb.pdf 中，该卷不含语句 | lrpubb.pdf，PDF 第 129 页 | 图片，不在文字层中 |
| NX 5.0 WS3、SX 5.1 | 此处没有该页 | lhpdf60a.htm | `[OSVS][VSC2]` |
| SX 4.0 | 此处没有该页 | lrpdf6.htm | `dialov.gif` |
| OCDS 4.2、Studio EE 6.0 UNIX | lrpdfc.htm；HRLHLHPDFC07 | 此处没有该页 | |
| ED 2.1 en | HRLHLHPDFC07 | HRLHLHPDF60A | `[OSVS][VSC2]` |
| ED 2.1、2.2、2.2 U1、2.2 U2、2.3 ja | HRLHLHPDFC07 | HRLHLHDPF608（条件式） | `dialov.gif` |
| ED 3.0 至 11.0 ja、VC 3.0 至 11.0 ja | HRLHLHPDFC07 | HRLHLHPDF60A | `[OSVS][VSC2]` |
| VC 11.0 en、VC 12.0 en | 5Zs5YF7AJpmroA3MZnRVTg；hTLo1dF188xJCHq_aJW34Q | QIxrHjnntjA2fe1C1WBuqw；vhwR3haDc2wyc8Tsy9uNTA | `[OS/VS COBOL][VS COBOL II]` |

55 个文件夹至少有两页之一。其余 31 个两页都没有：没有 Language Reference（`boxes`、COBOL 4.0.5 DG/UX、`community`、Dialog System、OC 4.1.10 DG/UX、`other-books`、Personal COBOL 1.1、SX 1.1、REUZE 6.0SV、`web`；ED 7.0 至 12.0 en 和 VC 2.0、3.0、5.0 至 10.0 en，只有别的书），或只有它的其他一些页（COBOL for UNIX HP MPE/iX 5.0、MFE 2.0、NX 5.1 WS1、NX 6.0、REUZE 6.0D、SX 6.0、VC 9.0 en UNIX）。

没有指令允许这两种写法。`DIALECT`、`OSVS`、`VSC2`、`ENTCOBOL`、`COBOL370`、`ANS85`、`MF`、`OS390`、`COMP` 和 `IBMCOMP` 的页面（所有文件夹中共 137 处）都没有谈到 `STRING`、括号或关系条件。`DIALECT"ENTCOBOL"` 设置 `NOOSVS` 和 `NOVSC2`（HRCDRHCDIRB5），但这些指令只保留字（HRLHLHNOTN），所以在这里什么也不改变。JVM 和 .NET COBOL 的表达式（GUID-CF8F85BD，VC 3.0 至 11.0 ja）允许 `(expression)`，但那里的关系是两个算术表达式之间的，其操作数须为数字或定义了该运算符的类型，而且它们不是本机代码。

Cobaltite 的处理：`STRING` 送入数字项，以及关系条件中括号里的字母数字项，在降级（lowering）时拒绝，无指令、`OSVS` 和 `VSC2` 下都一样（`crates/cobaltite-interp/tests/micro_focus.rs` 中的测试 `string_into_a_number_is_refused` 和 `alphanumeric_items_in_parentheses_are_refused`）。括号中的非数字常量在关系的两边都接受，因为规则没有限定位置；无指令也接受，因为它不需要保留字（HRLHLHNOTN）。`FLAG` 加 `FLAGAS"S"` 或 `"E"` 时，`ANS85` 和 `ISO2002` 报告它，因为它们没有该框的任何图标；`OSVS`、`VSC2`、`MF` 不报告，`COBOL370`、`OS390`、`ENTCOBOL` 也不报告，因为它们包含所有标有 VSC2 的内容（HRLHLHNOTN）。测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `literals_in_parentheses_in_relations`，以及 `crates/cobaltite-interp/tests/micro_focus.rs` 中的 `literals_in_parentheses_are_compared`。括号中有两个对象时，如 `X = ('A' OR 'B')`，是缩写组合条件，所有方言都有。

## 注 23：数字常量之后不能紧跟的字符

整数或小数的数字常量之后不能直接跟字母、数字、连字符、下划线，或后面带数字的句点；除 GnuCOBOL 的几种情况（见下）外，所有方言都拒绝。因此 `.5E`、`1.5E`、`+1A`、`-1_2` 和 `1.5-A` 都被拒绝。此前解析器把 `VALUE .5E` 当作常量 `.5` 加条件名的字母表名 `E`（`VALUE literal [IN] alphabet-name`），这是在 Fujitsu 的浮点常量中发现的（`tests/diagrams/fujitsu/lr12a.ebnf`，p. 12）。

规则：

- 常量是字符串（character-string），字符串由分隔符界定；紧跟在最后一个数字之后的字母、数字、连字符或下划线属于同一个字符串。因此 `.5E` 是一个字符串，既不是常量也不是 COBOL 字，因为 `.` 不是字中的字符。
- 句点只有在其后跟空格时才是分隔符，所以 `1.5E` 中的 `1` 也不是常量。
- 来源：ISO 1989:1985 4.2.1 Separators 和 4.2.2 Character-Strings（p. IV-4）；ISO/IEC 1989:2002 8.3.1 Character-strings（p. 68）和 8.3.2 Separators（p. 83）；Micro Focus 的 Character-strings（HRLHLHCLANU905）和 Separators（HRLHLHCLANU904）；IBM Enterprise COBOL for z/OS 6.4 Language Reference 第 3 章（p. 11）和第 4 章 Separators（p. 49）。

常量之后仍然接受的：空格、句子或条目末尾的句点、逗号或分号、括号、冒号（`(1:2)`）。浮点常量（`1.5E+3`、`-.5E-3`；Micro Focus HRLHLHCLANU014F002、Fujitsu p. 12、IBM 第 3 章 p. 45）在指数有数字时接受；以数字开头的字，如 `12E` 或 `404-NOT-FOUND`，仍然是字。测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `a_numeric_literal_ends_at_a_separator`，对每个方言都检查。

同一规则也适用于层号和指数之后（T0307），所有方言都检查：

- `05E`、`05-E` 和 `05_E` 是一个字符串，因此不是层号；语法把层号写成常量的 `01E`、`1E`、`66E`、`78E` 和 `88E` 也一样。cobc 3.2 把它们都当作字并报告该条目（2026-12-23 实测：`05-E`、`05_E`、`01E`、`1E`、`66E`、`78E`、`88E` 报“syntax error, unexpected Identifier”；`05 E`、`66 E`、`78 E`、`88 E` 接受）。
- 紧跟在指数之后的句点加数字属于同一个常量：`1.5E+3.5` 被拒绝，与 cobc 3.2 相同（“invalid floating-point literal”）。`1.5E3_X` 也被拒绝；指数已经取走其后的所有字母、数字、连字符和下划线。
- 测试：同一个 `a_numeric_literal_ends_at_a_separator`。

GnuCOBOL 有自己的例外。第一个：在带小数点的常量之后，减号加数字开始另一个常量；在任何常量之后，减号、小数点加数字也开始另一个常量（T0321）。cobc 3.2（2026-12-23 实测）：

| 文本 | cobc 3.2 |
| --- | --- |
| `ADD 1.5-2 TO A` | 接受：加上 1.5 和 -2，A 为 -0.5 |
| `ADD 1.5-.5 TO A`、`ADD 1-.5 TO A` | 接受：A 为 1.0 和 0.5 |
| `MOVE 1.5-2 TO A` | 拒绝：“unexpected Literal, expecting TO”，是两个常量 |
| `ADD 1-2 TO A` | 拒绝：`1-2` 是一个字 |
| `78 A VALUE 1.5-A.`、`1.5E.`、`-1_2.` | 拒绝 |

- 因此 `GC` 接受它们，其他方言的严格模式报告它们（同一测试）。
- 最初测量用的 `78 ... VALUE`（T0307）什么也证明不了：cobc 在那里接受常量列表（`78 A VALUE 1 2.`）。

紧跟在常量之后的运算符、关系字符或引号也被拒绝（T0316），GnuCOBOL 以外的所有方言都是如此。这包括紧跟在数字常量之后的 `+`、`*`、`/`、`**`、`=`、`<`、`>` 和开引号，以及紧跟在闭引号之后的字、数字、运算符、关系字符或开引号。

- 它们都不是分隔符。开引号之前是空格或左括号；闭引号之后是空格、逗号、分号、句点、右括号或伪文本定界符（Micro Focus 分隔符，HRLHLHCLANU904）。
- 算术运算符和关系运算符前后都要有空格（Micro Focus HRLHLPDF603S001 和 HRLHLHPDF60A）。
- 因此 `1*2`、`1=A`、`1'A'`、`1.5E3*2`、`'AB'TO` 和 `'A'"B"` 各是一个字符串，不是常量加后面的内容（HRLHLHCLANU905、HRLHLHCLANU014F002）。
- 其他厂商也这样规定（T0321）：ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4（p. 2-8、2-9）和 Arithmetic Expressions（p. 6-6）；RM/COBOL 12 Language Reference Manual 的 Separators（p. 6、7）和 Arithmetic Operators（p. 205）；NetCOBOL V11.1 Language Reference 1.2.1（p. 2、3）和算术表达式规则 4（p. 242）；ILE COBOL Language Reference 7.3 的 p. 40 和 p. 228；NonStop COBOL Manual 862332-003 的 p. 58 和 p. 274。
- Hitachi 也报告：COBOL2002“支持 COBOL2002 规格（ISO/IEC 1989:2002）的主要功能”（COBOL2002 言語 拡張仕様編 3021-3-605-60 的前言），所以由 ISO 2002 8.3.2 和 8.7 决定。可能有更多说明的標準仕様編没有在网上公开（[证据](evidence.md)）。
- cobc 3.2 全部接受（见下表），所以 `GC` 接受它们，其他方言的严格模式报告它们。
- 测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `an_operator_or_a_quote_is_no_separator`。

紧跟在闭引号之后的字符串是另一个常量（T0321）。解析器以前把 `'A'"B"` 当作一个常量，就像对待续行常量的各部分一样。

- 续行常量的各部分仍然组成一个常量：续行开头的引号是被跳过的文本，位于每个部分之前。
- `MOVE 'A'"B" TO B` 在所有方言中都被拒绝，因为 cobc 3.2 拒绝它（“unexpected Literal, expecting TO”）；`DISPLAY 'A'"B"` 与 cobc 一样被 `GC` 接受，被其他方言报告。
- 闭引号之后可以是闭伪文本定界符（HRLHLHCLANU904），但伪文本从不按常量解析，所以闭引号之后的 `=` 无论后面是什么都被拒绝；`REPLACE =='A'== BY =='B'==` 在所有方言中都被接受。
- 闭引号之后的每个运算符都有自己的用例：`H'0A'*2`、`H'0A'/2`、`H'0A'**2`、`H'0A'-C`、`IF H'0A'>C`，以及带前缀的常量 `X'41'TO` 和 `N'A'TO`。Micro Focus 的严格模式报告它们，加上空格则接受。
- 测试：`a_closing_quote_ends_at_a_separator`。

紧跟着数字的符号不是二元运算符（T0321）：`C +2` 中的 `+2` 是常量，因为二元运算符之后要有空格，而两个操作数不构成表达式。

- 出处：Micro Focus Arithmetic Operators（HRLHLPDF603S001）；ISO/IEC 1989:2002 8.7.1（p. 120）；IBM Enterprise COBOL 6.4 Language Reference 第 27 章 Arithmetic operators（p. 267）；ACUCOBOL-GT p. 6-6；RM/COBOL p. 205；NetCOBOL p. 242；ILE COBOL p. 228；NonStop COBOL p. 274。
- cobc 3.2 在任何位置都把符号加数字读成常量，所以 `GC` 与 cobc 一样拒绝 `COMPUTE A = 1+2`、`1 +2`、`C+2`、`C +2`、`(C)+2`、`C+.5` 和 `MOVE B(C+1:2) TO B`。
- 所有方言都接受 `C + 2`、`C + +2`、`C - -2` 和 `C * -2`；在操作数列表中 `+2` 是下一个操作数，所以 `ADD 1 +2 TO A` 加上 1 和 +2。
- 与上面一样，Hitachi 按 ISO 2002 报告。没有方言有这种写法，所以各方言的严格模式都报告它；不指定方言时仍像 Koopa 一样接受（`cobaltite-interp` 的 `signs_in_lists`）。
- 测试：`a_sign_with_digits_after_it_is_no_operator`。

连接运算符 `&` 前后都要有空格（T0321）。连接表达式的页面（HRLHLHCLANU014F006）没有提到空格，所以由其他页面决定。

- Micro Focus：“&”，前后必须紧接分隔符空格（为 MPE/iX 5.0 再版的 COBOL for UNIX Language Reference，1994 年 4 月版，第 6 页）；Separators（HRLHLHCLANU904）中，可以跟在闭定界符之后、或位于开定界符之前的分隔符里没有 `&`。
- ISO/IEC 1989:2002 8.7.3（p. 120）；NetCOBOL V11.1 Language Reference 1.2.1（p. 3）；RM/COBOL 12：`&` 不是分隔符（p. 6、7），Concatenation Expressions（p. 27）。
- cobc 3.2 接受 `'A'&'B'`、`'A' &'B'` 和 `'A'& 'B'`，所以 `GC` 接受它们；Hitachi 按 ISO 2002 8.7.3 报告。
- 测试：`a_concatenation_operator_has_spaces_around_it`，针对 `MF`、`FUJITSU`、`RM`、`ISO`、`GC` 和 `HITACHI`。

在 DECIMAL-POINT IS COMMA 下，指数之后的逗号加数字属于浮点常量的延续，正如 `1.5E+3` 之后的句点加数字一样（来自 T0307 的评审）。

- `1,5E+3,5` 在所有方言中都被拒绝：cobc 3.2 报告它是无效的浮点常量。
- `1,5E+3.5` 在 `GC` 中被接受，因为 cobc 3.2 接受它；其他方言拒绝：句点之后没有空格（HRLHLHCLANU904）。
- 测试：`a_floating_point_literal_with_a_decimal_comma_ends_at_a_separator`，针对 `MF`、`IBM`、`FUJITSU` 和 `GC`。

DECIMAL-POINT IS COMMA 决定每个程序中数字常量的小数点（T0341）。解析器在解析之前先读出每个程序的这个子句：有该子句时 `1,5` 和 `,5` 是常量，`1.5` 不是；没有该子句时 `1,2` 是两个常量。

- 该子句在数字常量中交换逗号和句点的作用：Micro Focus Special-Names 段落（HRLHLHPDF205）、ISO/IEC 1989:2002 12.2.6 通用规则 14（第 205 页）、IBM Enterprise COBOL 6.4 Language Reference（第 131 页）。
- 常量可以以小数点开头（ISO/IEC 1989:2002 8.3.1.2.2.1 规则 3），所以有该子句时 `,5` 和 `-,5` 是常量，正如没有该子句时的 `.5`。
- 该子句也适用于它所在程序包含的程序（HRLHLHPDF205；ISO/IEC 1989:2002 12.2.3 通用规则 1），不适用于 `END PROGRAM` 之后的下一个程序。
- 浮点常量使用同一个小数点：有该子句时是 `1,5E+0`，没有时是 `1.5E+0`。
- 在以逗号为小数点的常量之后紧跟的逗号加数字属于该常量的延续，所以 `1,5,3` 不是常量（HRLHLHCLANU904/905）；`GC` 接受它，因为 cobc 3.2 把它当作 1,5 加 ,3。
- 限制：解析器无法知道该子句时，两种小数点都接受（与以前相同），也都不检查。这包括单独解析的副本（它不能说明复制它的程序是否有该子句），以及在数据部或过程部之前、或在 PROGRAM-ID 之前有未展开 COPY 的程序：不做预处理的解析，或者找不到的副本，不论 COPY 在哪里（配置节、FILE-CONTROL 等）。测试：`the_decimal_point_of_a_copybook_by_itself_is_not_known` 和 `the_decimal_point_from_a_copybook`。
- 有该子句时，只有 Micro Focus 在默认的 `NODPC-IN-SUBSCRIPT` 下（HRCDRHCDIRCG）以及不指定方言时，`E(1,2)` 才是两个下标；在 `DPC-IN-SUBSCRIPT` 下以及其他方言中，`1,2` 是常量 1.2，降级程序时被拒绝，与 cobc 3.2 一样（`crates/cobaltite-interp/tests/programs.rs` 中的测试 `a_comma_between_digits_in_subscripts_with_decimal_point_is_comma`）。
- 没有该子句时，紧夹在两个数字之间的逗号不是分隔符，因为逗号只有后面跟空格时才是分隔符（HRLHLHCLANU904；ISO/IEC 1989:2002 8.3.2；IBM 第 49 页）：`ADD 1,2 TO A` 和 `ADD 1.5,3 TO A` 被拒绝，严格模式和非严格模式都一样。`GC` 接受它们，与 cobc 3.2 相同；Micro Focus 以及不指定方言的解析把 `E(1,2)` 当作两个下标（HRCDRHCDIRCG 只在有该子句时才使那里的逗号成为小数点）。
- 修改后重新解析时，只有当记号的小数点与以前相同时才重用保留的结果，所以移动 `END PROGRAM` 后，`1,5` 的读法与全新解析相同。
- 测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `the_decimal_point_is_the_one_of_the_program`、`the_decimal_point_of_a_contained_program`、`the_decimal_point_from_a_copybook`、`the_decimal_point_of_a_copybook_by_itself_is_not_known`、`a_comma_between_digits_is_no_separator` 和 `a_parse_again_has_the_decimal_point_of_each_program`。

cobc 3.2，2026-12-23 用 `-std=default`、`mf`、`ibm`、`cobol85` 和 `acu` 实测（结果全部相同）：

| 文本 | cobc 3.2 |
| --- | --- |
| `COMPUTE A = 1*2`、`1/2`、`1**2`、`1.5*2`、`1.5E3*2` | 接受 |
| `COMPUTE A = 1+C`、`1.5+C` | 接受 |
| `IF 1=C`、`1<C`、`1>C`、`1>=C`、`1<=C`、`1<>C`、`1.5=C` | 接受 |
| `DISPLAY 1'A'`、`1"A"`、`1.5'A'`、`1.5E3'A'` | 接受 |
| `MOVE 'AB'TO B`、`DISPLAY 'A'1`、`DISPLAY 'A'+1`、`IF 'A'=B`、`IF B>'A'AND B<'C'CONTINUE` | 接受 |
| `COMPUTE A = H'0A'*2`、`H'0A'/2`、`H'0A'**2`、`H'0A'-C`、`IF H'0A'>C`、`MOVE X'41'TO B`、`DISPLAY N'A'1` | 接受 |
| `DISPLAY 'A'"B"` | 接受：是两个常量，因为 `MOVE 'A'"B" TO B` 被拒绝 |
| `MOVE 'A'&'B' TO B`、`DISPLAY 'A' &'B'`、`DISPLAY 'A'& 'B'` | 接受 |
| `COMPUTE A = 1+2`、`1.5+2`、`1 +2`、`C+2`、`C +2`、`(C)+2`、`C+.5`、`C-.5` | 拒绝：对 cobc 来说，符号加数字是一个常量，前面有没有空格都一样 |
| `COMPUTE A = 1+ 2`、`C+C`、`C + +2`、`C - -2`；`ADD 1+2 TO A`（3） | 接受 |
| `DISPLAY 'A'-'B'`（AB）；`DISPLAY 'A'-1` | 接受；拒绝：“only literals with the same category can be concatenated” |
| `COMPUTE A = 1,5E+3,5`（DECIMAL-POINT IS COMMA） | 拒绝：无效的浮点常量 |
| `COMPUTE A = 1,5E+3`、`1,5E+3.5`（DECIMAL-POINT IS COMMA） | 接受 |
| `ADD 1,2 TO A`、`ADD ,5 TO A`、`ADD 1.5,3 TO A`，无 DECIMAL-POINT IS COMMA | 接受：3.00、5.00 和 4.50，逗号是分隔符 |
| `ADD 1,5E+0 TO A`，无 DECIMAL-POINT IS COMMA | 拒绝 |
| `ADD 1,5 TO A`、`ADD ,5`、`ADD -,5`、`ADD +,5`、`ADD 1 ,5`、`ADD 1, 5`、`ADD 1,5E+0`，有 DECIMAL-POINT IS COMMA | 接受：1,50、0,50、-0,50、0,50、1,50、6,00 和 1,50 |
| `ADD 1,5,3 TO A`，有 DECIMAL-POINT IS COMMA | 接受：加上 1,5 和 ,3（1,80） |
| `ADD 1.5 TO A`、`ADD 1,5.3`、`ADD 1.5E+0`，有 DECIMAL-POINT IS COMMA | 拒绝：“unexpected .” |
| 在有 DECIMAL-POINT IS COMMA 的程序所包含的程序中 `ADD 1,5 TO A`；在其 `END PROGRAM` 之后的下一个程序中 | 1,50；6.00 |

尚未检查：

- COPY、REPLACE 和编译器指令中的常量两种小数点都接受，而该子句并不适用于它们（ISO/IEC 1989:2002 12.2.6 通用规则 14 的注）（[todo](../todo.md#separators-of-literals)）。
- cobc 3.2 把紧跟在闭引号之后的减号读成连接运算符（`'A'-'B'` 即 `AB`），语法没有这种运算符；`GC` 把 `DISPLAY 'A'-1` 当作两个常量接受，而 cobc 拒绝它。
- cobc 3.2 把 `E(C+1)` 读成两个下标（报告“'E' requires one subscript”），而语法把它当作相对下标。
- 紧跟在名字之后的二元运算符（如 `C+C` 或 `C+ 2`）不被报告，尽管 Micro Focus 和其他厂商也要求运算符之前有空格。

## 注 24：GOBACK 的 GIVING 和 RETURNING 之后可写什么

在手册或编译器说明了可写内容的每种方言中，`GOBACK` 的 `GIVING` 和 `RETURNING` 只接受一个操作数，不接受算术表达式。严格模式对 `MF`、`GC` 和 `ACU` 报告 `GOBACK GIVING 1 + 2`，对 `RM` 和 `FUJITSU` 报告该短语本身。

| 方言 | 可写内容 | 依据 |
| --- | --- | --- |
| `MF` | 整数、标识符、`ADDRESS OF` | GOBACK，HRLHLHPDF908 |
| `ACU` | 数字常量或数据项，可带或不带 `RETURNING`、`GIVING`；没有 `RAISING` | ACUCOBOL-GT 8.1.3 Reference Manual，p. 6-229，语法规则 2 |
| `GC` | 任意类别的常量、表意常量、标识符；`RAISING` | cobc 3.2，2026-12-23 实测 |
| `RM` | 没有该短语，也没有 `RAISING` | RM/COBOL 12 Language Reference Manual，p. 328 |
| `FUJITSU` | 根本没有 `GOBACK` 语句 | NetCOBOL V11.1 Language Reference（B1WD-3304-05ENZ0），6.4 |
| `HITACHI` | 不明：这里只有语言手册的扩展规格篇（3021-3-605），其中没有 `GOBACK` | – |

cobc 3.2 对 `GOBACK RETURNING` 的处理（`GIVING` 相同）：

| 操作数 | cobc 3.2 |
| --- | --- |
| `1`、`1.5`、`-1`、`+1`、`"1"`、`X"01"`、`ZERO`、`A`、`A(1:1)`、`FUNCTION LENGTH(A)`、`LENGTH OF A` | 接受 |
| `1 + 2`、`A + 1`、`A * 2`、`-A`、`(1)` | 拒绝：“syntax error” |
| `ADDRESS OF A`、指针 | 能解析，随后作为送往 `RETURN-CODE` 的 `MOVE` 被拒绝 |
| `GOBACK 1`（无关键字） | 拒绝，`-std=acu` 下也一样 |

不指定方言时，解析器仍像 Koopa 一样在此接受表达式，现在也像 GnuCOBOL 一样接受字母数字常量或表意常量（`GOBACK GIVING "foo"`）；Hitachi 没有标记，因此对它不报告任何常量。NetCOBOL 根本没有 `GOBACK` 这一点尚未报告。测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `goback_gives_one_operand`。
