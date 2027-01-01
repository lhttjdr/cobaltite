# 文档目录

[English](../README.md) · 简体中文 · [日本語](../ja/README.md)

全部文档按章节列出，每篇一行。此目录对应英文版 [docs/README.md](../README.md)。

相关：[README](../../README.zh.md) · [compatibility](dialects/compatibility/README.md)

## 1. 入门

- [README](../../README.zh.md#cobaltite)：Cobaltite 做什么、方言、命令行、crate 和测试。
- [架构](start/architecture.md)：整个系统的六层结构，以及源码的处理流水线。
- [研发与交付系统](start/delivery.md)：AI 团队中谁运行在哪台机器上：共享开发机、PM 服务、看板、EC2 Spot 池和 GitHub，以及与真人团队的对照。

## 2. 使用

- [命令行](../../README.zh.md#命令行)：`cobaltite` 的命令及常用选项。
- [桌面应用程序与项目](using/gui-features.md)：桌面应用程序中的项目（`cobaltite.toml`），与 Java 版本比较。
- [copybooks](using/copybooks.md)：找不到 Micro Focus 项目的副本时要设置什么：大小写、文件夹、扩展名；程序为什么因未执行的 `COPY` 而停止；以及使用 `OLDCOPY` 的 `COPY`。
- [replace](using/replace.md)：Micro Focus 的 `REPLACE` 和 `COPY … REPLACING` 改动哪些文本、作用到哪里，以及 `EXEC SQL` 中或宿主变量条目中的 `REPLACE` 被拒绝时该怎么做。
- [input](using/input/README.md)：`cobaltite run` 的程序输入，以及 `EXEC SQL`：Pro*COBOL、Oracle 数据库、PL/SQL 解释器、OpenESQL、查找动态 SQL、Micro Focus 的指令。
- [calls](using/calls.md)：Micro Focus 的 `CALL` 因原型或因一个参数得到两个实参被拒绝，或第一个程序因其 `RETURNING` 被拒绝时，应该修改或设置什么；对带 `REDEFINES` 的数据项使用 `SET ADDRESS OF`；以及 `CHAIN`。
- [程序名](using/program-names.md)：`CALL` 会找到哪个程序，以及找不到程序或与较早的 Cobaltite 结果不同时应该修改什么，例如使用 `CASE`（Micro Focus 在 UNIX 上的默认值）时。
- [项目清单中对嵌套程序的调用](using/contained-calls.md)：一个程序包含在另一个程序中时，`export` 和 `find` 对 `CALL` 给出哪个程序，以及读取这些 CSV 的工具需要修改什么。
- [什么都不执行的源程序](using/source-units.md)：Micro Focus 的源程序在程序之前有文本而被拒绝，或者没有程序时，应该修改什么；程序名之后和注释中的头；如何检查只是描述项一部分的 copybook；以及 `check` 和 `lint` 如何处理描述项中不认识的文本。
- [编译器库的例程](using/library-routines.md)：程序调用 Cobaltite 没有的例程（如 `PC_PRINT_FILE`、`X"91"`、`CEEDAYS`）时应该做什么，如何使用 `CBL_ALLOC_MEM` 的内存，以及与早期构建的不同。
- [Java 中的调用](using/java-calls.md)：哪些程序重新翻译成 Java 后结果会不同，调用被拒绝时应该修改什么。
- [status](using/status.md)：Micro Focus 的 `STOP RUN` 或 `GOBACK` 的 `GIVING` 之后的数据项被拒绝时，应该修改或设置什么；以及哪些测试套件的结果和翻译成 Java 的程序的退出码与较早的 Cobaltite 不同。还有 Micro Focus 运行时错误的退出码 255，以及 Micro Focus 中没有值的 `EXTERNAL` 记录和文件记录区以什么开始。
- [返回的值](using/returning.md)：为什么 `CALL` 或 `INVOKE` 的 `RETURNING` 或 `GIVING` 之后的数据项或 `RETURN-CODE` 与较早的版本不同，以及应该怎样写。
- [用户函数](using/functions.md)：Micro Focus 的程序怎样引用源文件中的函数（`FUNCTION-ID`），条件和 `EVALUATE` 中的函数何时激活，以及被拒绝时应该怎样写。
- [methods](using/methods.md)：Micro Focus 的 `METHOD-ID` 中的短语或 `OPERATOR-ID` 被拒绝时，应该改写成什么。
- [控制流](using/control-flow.md)：Micro Focus 的 `PERFORM`、`NOT` 或 `SET … TO TRUE` 结果出乎意料或使运行停止时，应该修改什么。
- [有两个数的 `VALUE`](using/value.md)：`VALUE 10 -1` 或 `VALUE 1 1` 被拒绝时，应该修改什么。
- [`CONSTANT`、`REDEFINES`、`VALUE`、`EXTERNAL` 和级别 78](using/data-descriptions.md)：Micro Focus 程序中它们被拒绝时，应该修改或设置什么。
- [`WITH DATA`](using/with-data.md)：Micro Focus 中名字带数字的类，结果为什么与旧版不同，或者为什么现在可以执行。
- [move](using/move.md)：GnuCOBOL 中对多个项的 `MOVE` 为什么与旧版的值不同，以及该怎么做。
- [类的 `PROCEDURE DIVISION`](using/class-initialization.md)：Micro Focus 中初始化类的语句为什么现在可以执行，以及哪些方法不能再使用类的 `LOCAL-STORAGE`。
- [numbers](using/numbers.md)：Micro Focus 的程序在数字的 `MOVE` 或比较处停止、在运行之前被拒绝或得到零时，应该修改或设置什么，以及 `DISPLAY` 如何显示数字；对所有方言，还有未使用的半字节不为零的 `COMP-3` 或 `COMP-6` 项，以及被拒绝的 `BLANK WHEN ZERO`。
- [overlapping-operands](using/overlapping-operands.md)：一条语句的两个操作数共用存储时（包括自己的数据项作为形参返回时），以及在 IBM 上 `INSPECT TALLYING` 中被检查的数据项与 `BEFORE` 或 `AFTER` 后的文本共用存储时，应该修改或设置什么（Micro Focus、IBM）。
- [floating-moves](using/floating-moves.md)：Micro Focus 的 `COMP-1` 或 `COMP-2` 项的 `MOVE` 为什么把 8.7 变成 8.6，以及应该怎样写；还有外部浮点数据项，如 `PIC +9.9(3)E+99`。
- [literals](using/literals.md)：Micro Focus 的程序因数据项 `O` 紧挨着字面量而停止时，应该修改什么。
- [位运算符](using/bitwise.md)：Micro Focus 的 `B-AND`、`B-OR`、`B-XOR` 或 `B-NOT` 的操作数被拒绝时，应该修改什么。
- [strings and functions](using/strings-functions.md)：函数或字符串语句被拒绝或使程序停止时，应该修改什么（Micro Focus、IBM、ISO 1985、RM/COBOL 和 GnuCOBOL）；以及 Micro Focus 的哪些函数结果是近似的。
- [`EXHIBIT`](using/exhibit.md)：Micro Focus 的 `EXHIBIT NAMED` 或 `EXHIBIT CHANGED` 被拒绝或使运行停止时，应该写什么或设置什么。
- [屏幕上的 `ACCEPT`](using/screens.md)：Micro Focus 的 `TIME-OUT AFTER`，如何设置其单位，以及何时停止运行；Tab、Backtab、方向键、Home、End 和 Undo 把光标移到哪里，以及还没有的键。
- [other results](using/other-results.md)：哪些程序计算、写出或显示的内容与早期 Cobaltite 不同，以及应该怎么做。
- [directives](using/directives.md)：Micro Focus 的指令或指令的值被拒绝时，应该修改或设置什么，`LINKAGE` 数据项的部分引用可以到哪里（`SSRANGE`），以及 `NATIVE"EBCDIC"` 按什么顺序比较和排序。
- [指令与结果](using/directive-results.md)：Micro Focus 的哪些程序因指令而得到与旧版 Cobaltite 不同的结果，以及应该怎么做。
- [严格模式](using/strict.md)：`--strict` 报告较晚版本的 Micro Focus 语法时，应改写或设置什么，以及 Micro Focus 9.0 保留的名字。
- [版本的名字](using/versions.md)：设置中 Micro Focus 各版本的写法，附新旧名字对照表。
- [从 2.3 Update 2 到 9.0 的程序](using/from-2-3-to-9-0.md)：程序在 9.0 下比 2.3 Update 2 给出另一种结果或被拒绝的地方，附示例。
- [索引文件及其键](using/indexed-files.md)：键与文件不同时的状态 39（Micro Focus）、谁会受影响，以及怎样重新创建文件。
- [Java 写出的索引文件](using/java-files.md)：如何转换旧的 Java 运行时写出的、记录长度不同的索引文件。
- [编译后的程序](using/compiled.md)：用 `cobaltite compile` 生成的程序为什么停止或显示的内容与旧版不同，以及怎么办。
- [改变自己下标的 `STRING`、`UNSTRING` 和 `INSPECT`](using/string-subscripts.md)：结果为什么与旧版不同，以及应该怎么写。
- [改变自己下标的 `MOVE`（包括 `CORRESPONDING`）、`INITIALIZE` 和 `SET`](using/move-subscripts.md)：结果为什么与旧版不同，哪些会停止，以及应该怎么写。
- [`READ INTO`](using/read-into.md)：结果为什么与旧版不同，以及应写什么或设置什么。
- [`WRITE FROM`](using/write-from.md)、`REWRITE FROM` 和 `RELEASE FROM`：程序为什么被拒绝、停止或写出与旧版不同的数，以及应写什么。
- [Micro Focus 的文件](using/files.md)：`OPEN OUTPUT` 遇到文件夹时给出什么状态，`WRITE ADVANCING` 被拒绝时应写什么，同时有带和不带 `ADVANCING` 的 `WRITE` 的报表写出什么，`SORT`、`MERGE` 和再次 `OPEN` 执行哪个 `USE` 过程，相对记录 0 和带 `NOT OPTIONAL` 的 `OPEN EXTEND` 的状态，哪些文件语句会使运行结束，以及 `$`、`dd_` 和 `EXTERNAL` 如何映射文件名。
- [Micro Focus 的 `RECORD DELIMITER`](using/record-delimiter.md)：程序为什么因 `UFI053` 停止，以及应写什么或设置什么。
- [Micro Focus 副键中被抑制的值](using/sparse-keys.md)：`SUPPRESS` 做什么，以及程序为什么因 `UFI057` 或 `UFI058` 停止。
- [面向 RM/COBOL 的 Micro Focus 程序的文件](using/rm-files.md)：`FILETYPE"21"` 下的状态、`INTEROP=RM`、`CODE-SET` 和 `CLOSE WITH NO REWIND`。
- [未使用的值](using/unused-values.md)：`check` 和 `lint` 对它们的提示为什么与旧版不同。
- [对含 `OCCURS DEPENDING ON` 的组项执行 `INITIALIZE`](using/initialize-depending.md)：哪些方言拒绝它、其他方言设置多少次出现，以及应写什么或设置什么。
- [程序在带 `OCCURS DEPENDING ON` 的表处停止](using/occurs-count.md)：每种方言允许哪些出现次数、含该表的组项有多长，以及应写什么或设置什么。
- [没有最大次数的表，`OCCURS UNBOUNDED`](using/occurs-unbounded.md)：哪些方言有它、怎样给它存储区，以及被拒绝时应写什么。
- [`ANY LENGTH`：长度取实参的形参](using/any-length.md)：谁可以使用、哪些被拒绝，以及应改写为什么。
- [程序在对文件的 `SORT` 或 `MERGE` 处停止](using/sort-files.md)：它们不能写在哪里、`USING` 或 `GIVING` 的文件出错时会怎样，以及应写什么。
- [Micro Focus：下标超出表的范围](using/table-bounds.md)：`BOUND`、`NOBOUND` 和 `BOUNDOPT` 的作用，它们与 `SSRANGE` 的先后次序，以及哪些程序现在会继续执行。
- [翻译成 Java 的程序中的 `GO TO`](using/java-go-to.md)：为什么翻译后的程序会在旧版 Java 代码结束的地方继续执行。
- [带 `VALUE OF FILE-ID` 的文件](using/file-id.md)：程序打开的文件为什么与旧版不同，以及应写什么。
- [JSON 和 XML 中带 `#` 的数据名](using/json-names.md)：Micro Focus 程序读写的名字为什么与以前不同，以及如何保留 `#`。
- [JSON 中的 null](using/json-null.md)：Micro Focus 和 IBM 的 `JSON GENERATE` 和 `JSON PARSE` 如何处理 `null`，`SUPPRESS` 什么都不剩时 `JSON GENERATE` 写什么，以及 IBM 程序为什么现在停在读取 `JSON-STATUS` 的地方。
- [JSON 和 XML 中表的元素个数](using/json-tables.md)：Micro Focus 程序为什么现在停在 `JSON GENERATE`、`JSON PARSE` 或 `XML GENERATE`，以及应写什么。
- [GnuCOBOL 中把字符 `MOVE` 到数字](using/characters-to-numbers.md)：结果为什么与旧版不同，以及程序何时停止。
- [文件状态](using/file-statuses.md)：Micro Focus 的哪些文件状态与旧版不同，以及 `OPEN` 或 `REWRITE` 使程序停止时怎么办。
- [用报表名执行 `GENERATE`](using/report-totals.md)：报表的合计为什么与旧版不同，有多个 DETAIL 的程序为什么被拒绝，应写什么，以及怎样指明两个报表中同名的组。
- [自己的规则文件](using/rule-files.md)：如何添加 Cobaltite 不知道的发行版、随发行版而不同的规则和指令，以及规则来自哪里。
- [Hitachi COBOL2002 的程序](using/hitachi.md)：`run`、`compile` 和 `java` 如何处理它们。
- [覆盖哪些文件](using/written-files.md)：`-o` 会覆盖哪些文件，以及命令拒绝写入时怎么办。
- [formatter](using/formatter.md)：只改变版式的 `cobaltite format`。
- [lint](using/lint.md)：`cobaltite lint` 及其规则、代码和抑制方式。
- [json](using/json.md)：`check`、`lint`、`run`、`test` 和 `rules` 的 JSON 输出。

## 3. 面向 AI 和索引器

- [ai-loop](ai/ai-loop.md)：AI 代理的反馈闭环，用样例项目演练。
- [graph-export](ai/graph-export/README.md)：`cobaltite analyze` 输出的控制流和数据流 JSON lines。
- [corpus](ai/corpus.md)：用来试验改动的公开 COBOL 仓库。

## 4. 执行

- [semantic-rules](execution/semantic-rules.md)：描述各编译器差异的规则文件。
- [cics](execution/cics.md)：不需要 CICS 执行带 `EXEC CICS` 的程序。
- [dli](execution/dli.md)：不需要 IMS 执行使用 IMS 的 DL/I 的程序。
- [communication](execution/communication.md)：COBOL 85 的通信模块。
- [precompilers](execution/precompilers.md)：预编译器、编译器、方言、数据库和子系统。
- [mfunit](execution/mfunit.md)：用 `cobaltite test` 运行 Micro Focus 单元测试。
- [coverage](execution/coverage.md)：运行的覆盖率及其报告。
- [performance](execution/performance.md)：速度和内存的测量。

## 5. 翻译与编译

- [java](translation/java.md)：把 COBOL 翻译为 Java。
- [native](translation/native.md)：用 LLVM 生成本机程序（`cobaltite compile`）。

## 6. 方言与兼容性

- [compatibility](dialects/compatibility/README.md)：按方言和版本列出支持情况。
- [compatibility-notes](dialects/compatibility-notes/README.md)：版本表个别单元格的理由和来源，按注释列出。
- [dialect-versions](dialects/dialect-versions.md)：方言版本的工作原理及来源。
- [dialect-history](dialects/dialect-history.md)：各编译器及其版本的发布时间。
- [syntax-diagrams](dialects/syntax-diagrams.md)：转写后的语言参考语法图。
- [gnucobol-layout](dialects/gnucobol-layout.md)：GnuCOBOL 3.2 的记录布局。
- [typedef](dialects/typedef.md)：`TYPEDEF` 和 `SAME AS`。

## 7. 证据与进度

- [evidence](evidence/README.md)：在哪里查找过手册和页面。
- [unspecified-behaviour](unspecified-behaviour.md)：手册没有确定的行为由 Cobaltite 如何处理：拒绝、按实测值或不保证地接受。
- [design](../../design/README.md)：各部分的内部工作方式及其用例表（只有英文）。
- 尚未完成的工作不记在文档里，而记在维护者的工作台账中。

## 翻译

`docs/zh` 和 `docs/ja` 中的译文跟随英文版，以英文版为准，并在同一个提交中修改。`docs/evidence` 和 `docs/unspecified-inventory.tsv` 只维护英文版：`docs/zh` 和 `docs/ja` 中的依据副本不再更新。

英文改动后更新译文：

- 翻译英文文件的差异；
- 代码块、表格和标题数量与英文保持一致；
- 检查每个相对链接和锚点（GitHub 的锚点保留中日韩字符，去掉标点）；
- 中文或日文段落内不换行，因为 GitHub 会把换行显示为空格；
- 中文或日文字符与拉丁字母、数字或行内代码之间加一个半角空格（`Micro Focus の画面`、`Micro Focus 的屏幕`、`3 つ`），与全角标点相邻时不加。
