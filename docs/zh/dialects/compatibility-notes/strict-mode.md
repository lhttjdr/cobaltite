# Micro Focus 的严格模式和保留字

[English](../../../dialects/compatibility-notes/strict-mode.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility-notes/strict-mode.md)

本文是英文版 [`docs/dialects/compatibility-notes/strict-mode.md`](../../../dialects/compatibility-notes/strict-mode.md) 的翻译，以英文版为准。

属于 [版本表的注释](README.md)。相关：[文档目录](../../README.md#文档目录)

<a id="note-4"></a>

## 注 4：Micro Focus 各级别的严格模式

严格模式按 2.1 至 12.0 的各级别（级别 16 至 24）区分。级别改变保留字，而需要某个词的语法只在该词为保留字时才有（HRLHLHNOTN）；其余由语法中带级别的标记（`MF<20`、`MF>=21` 等）完成。

语法图的测试检查这一点（`crates/cobaltite-parser/tests/diagrams.rs` 中的 `diagrams_of_micro_focus`）：

- 每个规格给出图像含有该语法图的版本，这些版本的级别必须接受每个句子；该语法图其他版本的级别，必须报告这些版本画不出的句子。
- 2.1 没有的语法图用 `before:` 说明，在其第一个版本之前的级别：是报告其语法（依据变更列表，该语法随这个版本而来：Cumulative Changes 12.0，以及 Visual COBOL for Visual Studio 10.0 的变更列表），还是接受它（另一页面或更早的图像已有它）。缺少 `before:` 的语法图会使测试失败。
- 从 2.1 起，每个版本都作为自己的方言测量：产品的标记区分同一级别的版本（3.0 和 4.0 都是 19，8.0 和 9.0 都是 22），只写级别时代表该级别最新的产品。托管代码和本机代码不区分：同一版本的页面不同时，该版本接受任一页面有的写法，规格中的 `known:` 行逐句写明这类句子及其页面。

其他情况：

- 用 `::` 限定（9.0）由分析报告，而不是由语法分析器报告（`crates/cobaltite-interp/tests/micro_focus.rs` 中的 `qualification_with_colons`）。
- 10.0 从 9.0 中去掉的语法（`PERFORM VARYING` 中 `THROUGH` 之后的字面量以及[上文](diagrams.md#micro-focus-diagrams)列出的其他语法，还有参数化节）在级别 23（`MF:VC-10.0`）上报告，由语法的标记 `MF<23 MF>=24` 和 `MF=23`（`=` 只标一个级别）：11.0 和 12.0 的英文页面（级别 24）又画出了它们。9.0 之前的级别也报告它们，因为那些版本的页面都没有。
- 3.0 之前的语言参考只有一部分，语法图都只是图片（见[上文](diagrams.md#micro-focus-diagrams)）：级别 19 之前依据保留字、变更列表（见下文）和语法的标记，严格模式对 2.1 之前的版本仍为 ◐。从 2.1 起每个版本都已测量：[版本表](../compatibility/README.md)的注 4 给出每个版本报告了多少，以及有出处的例外。
- Enterprise Developer 2.1 到 2.3 Update 2（级别 16 到 18）与之后的级别一样检查（[见下文](#micro-focus-2x)）。
- 对所有级别：`FLAG"BS2000"`、`"MVS"` 和 `"SAA"` 与 `FLAGAS"S"` 或 `"E"` 同用时被拒绝，因为没有图标代表它们；`FLAGCD` 被拒绝。

<a id="micro-focus-2x"></a>

### Enterprise Developer 2.1 到 2.3

级别 16 到 18 与之后的级别一样测量：Enterprise Developer 2.1、2.2、2.2 Update 1、2.2 Update 2 和 2.3，以及 Visual COBOL 和 Enterprise Developer 2.3 Update 1 和 2（级别 16、16、17、18、18、18、18）。这些版本的每张图都已有归属（`crates/cobaltite-parser/tests/diagrams.rs` 中 `MICRO_FOCUS` 的 `settled`）：每个图族或列出该版本，或从更晚的版本开始，或在它之前已结束。严格模式为 ✔（[注 4](../compatibility/README.md)）。

- 一个规格只有在该版本文件夹（`reference/micro-focus/enterprise-developer-<v>-ja`）中的图画出了它所转写的 3.0 图片的语法时，才写上该版本。包括 `@2.1-…` 规格在内，2.1 和 2.2 是 678 个图族中的 549 个，2.2 Update 1 是 560 个，2.2 Update 2 是 566 个，2.3 是 574 个，2.3 Update 1 是 576 个，2.3 Update 2 是 578 个；测试会打印这些数字。
  - 这些图大多与 3.0 图片字节相同，2.x 页面名称不同时也一样（例如 `PERFORM` 的 `lrpdfb13.gif` 在 2.x 位于 `HRLHLHPDFB01`，在 3.0 位于 GUID-FF194F09）。
  - 其余的是用日语重画的（报告书作成机能的 `atrwri01.gif` 对应 `HRLHLHRWRI01IMG`，存储库段落的 `lrpdf216.gif` 对应它的 9 个规格）。这些图逐个对照规格读过；规格中的 `#` 行写明了图名。
  - 2.1 和 2.2 的页面链接到 `Lrpdf616.gif` 至 `Lrpdf623.gif`（比较运算符表），第一次下载时缺了这些图；网站以 `lrpdf…` 的名字提供它们，字节与 3.0 的图片相同（reference/README.md）。
- 这些版本的级别必须接受这些规格的每个句子，并报告更晚版本在其外画出的语法。
- 每个版本都有自己的 `known:` 行，并写明例外所依据的 2.1 到 2.3 Update 2 的页面或变更列表的条目；级别 19 的行不涵盖其他级别。
- `by_level` 和 `before:` 从 2.1 开始：2.x 没有的每个图族都写了 `before:`，其值也在 2.1 到 2.3 Update 2 的级别上检查。`before: accepted from <version>` 写明语法随哪个版本出现：XML GENERATE 的 `NAME`、`TYPE` 和 `SUPPRESS` 从 2.2 Update 2 起（GUID-117DEEB2、GUID-846684AB），字段上的 `CONSTANT` 从 2.2 Update 1 起（GUID-E062B05B），依据是 12.0 的 Cumulative Changes 第 84 和 88 页。
- 2.1 之后才有的语法在语法文件中带有标记（证据：[evidence.md](../../evidence/README.md)，“amc 上留下的 2.1 到 2.3 英文图片”）。
  - 按级别的标记（`Cobol.kg`、`Directives.kg`；测试 `micro_focus_2x_later_syntax_by_level`）：
    - 从 19 起：托管的 contains 表达式、`[x:y]` 和属性初始化，以及 `READ` 中写在不带 `NOT` 的短语之前的 `NOT AT END` 或 `NOT INVALID KEY`（按顺序书写时不报告；2.1 到 2.3 Update 2 的 HRLHLHPDFB03 和英文 2.1 的 HRLHLHPDFB02 画的是固定顺序）。
  - 级别 20 和 21 的标记（测试 `micro_focus_syntax_of_levels_20_and_21`）：
    - 从 20 起，5.0 至 11.0 画出而 2.1 至 4.0 没有画出的语法：`COMPUTE` 中写在 `ON SIZE ERROR` 之前的 `NOT ON SIZE ERROR`（HRLHLHPDF816IMG）、不带 `OF` 的 `GOBACK GIVING ADDRESS`（HRLHLHPDF912IMG）、文件描述中的 `STATIC` 和 `VOLATILE`（HRLHLHPDF301IMG），以及 `XML GENERATE` 的 `SUPPRESS` 短语中不带 `WHEN` 的 identifier-8（HRLHLHPDFC0G）。
    - 从 20 起：`INSPECT` 的 `BEFORE` 和 `AFTER` 之后用 `OR` 连接的多个操作数（7.0 起的 HRLHLHPDF90C）。3.0 至 6.0 的 HRLHLHPDF917IMG 至 920IMG 只有一个操作数，但 5.0 和 6.0 有消息 COBCH0753“INSPECT BEFORE/AFTER 中的 OR 短语”（HRERRHSERRJG），也没有页面说它是错误，所以在这两个版本不报告。
  - 托管语法的标记和产品的标记（测试 `micro_focus_syntax_by_product`）：
    - 从 2.2 起：`PARAM` 和 `PARAMETER`、参数的默认值（Cumulative Changes 12.0，第 92 页），以及 `PERFORM USING`（COBCH1660，2.2 的 GUID-2AE60433；2.1 的页面都没有）。
    - 从 2.3 起：集合的 `DELETE` 中字面量键或值之后的 `INVALID KEY`、`NOT INVALID KEY` 和结束标记（GUID-D45B9275）、既无类型也无值的常量字段（GUID-AD6B1202）、`SET` 中代替 `TO` 的 `=`（GUID-EB68BB01）、`SERIALIZABLE`（GUID-FCE41781）、不带 `SEPARATE` 的 `NUMERIC SIGN TRAILING`（GUID-120E9C49）、`BINARY(n)`、`COMP-4(n)` 和 `COMP-5(n)`（GUID-19C46888），以及 `ATTRIBUTE-ID` 和 `[ANY]`（Cumulative Changes 12.0，第 81 页）。
    - 从 2.3 Update 1 起：`VOLATILE` 和泛型迭代器（Cumulative Changes 12.0，第 75 页），以及 `ACCEPT FROM DATE-AND-TIME` 和 `DAY-AND-TIME`：2.3 Update 1 起的保留字表中二者都有（HRLHLHARES01U005），虽然 2.1 到 3.0 的 lrpdf802 没有画出它们；4.0 的 HRLHLHPDF801 画出了。
    - 从 2.3 Update 2 起：属性或事件的 `FINAL`、`OVERRIDE`、`REDEFINE` 和 `FOR`（GUID-AD6B1202）。
    - 到 3.0 为止：`SHARING WITH READ ONLY`（3.0 的 lrpdf206 至 209；测试 `micro_focus_by_the_diagrams_of_3_0`）。
    - 从 4.0 起：`ACCEPT FROM ENVIRONMENT`（书写形式 6）、`CHAIN` 的 `ON EXCEPTION` 和 `ON OVERFLOW`、`COMPUTATIONAL(n)`、`SET` 中 `UP` 和 `DOWN` 之前的 `ADDRESS OF`、`INVOKE` 中不带 `OF` 的 `ADDRESS` 和 `LENGTH` 以及不带 `IS` 的 `SIZE`（2.1 到 3.0 的 lrpdf922 给它们加了下划线，4.0 没有）、`SET CONTENT` 值列表中的标识符和表达式（只有一个值时也一样），以及 `ACCEPT` 和 `DISPLAY` 中与 `AT` 连用的 `POSITION NUMBER` 或 `POSITION IS`（2.1 的 HRLHLHPDF804IMG、805、821、822 在那里只有 `COLUMN` 和 `COL`）。
    - 从 7.0 起：`DYNAMIC LENGTH` 和 `SET LENGTH OF`（HRLHLHPDFC03），`TEST-DATE-YYYYMMDD` 和 `TEST-DAY-YYYYDDD`（Cumulative Changes 12.0，第 45 页）。
    - 从 9.0 起：`OCCURS ... COUNT IN`（HRLHLHPDF40F）；使用 `PREPROCESS(PREXML)` 时它属于 XML 语法，每个版本都接受（BKDIDIXMLES007）。9.0、11.0 和 12.0 有而 10.0 没有：`CONTENT-OF`（GUID-1DA1E20E），以及参数化节及其实参（GUID-B01D26E1、GUID-BDFEB990）。
    - 从 2.1 起的每个版本：`ATTACH`、`DETACH`、委托的 `RUN` 和用 `+`、`-` 组合委托（英文 2.1 的 HRLHLHCPRO01U944）、集合的 `READ` 中字面量键之后的 `INVALID KEY` 和 `END-READ`（GUID-07B98262 的示例），以及不带过程部头的构造函数语句（GUID-AD6B1202 的示例）。
    - 从 4.0 起：`ITERATOR-ID SELF`（GUID-A1AEE158）。
    - 从 6.0 起：`NULLABLE`（GUID-40C97453）。
    - 从 7.0 起：`PERFORM VARYING AUTO`（7.0 至 11.0 的 GUID-F371F594 和 Visual COBOL 8.0 的 GUID-6F526207 的示例）以及 `CALL` 的 `AS FIXED LENGTH`（7.0 至 11.0 的 HRLHLHPDF804 的规则；12.0 的图）。
    - 9.0 和 12.0：`TABLE OF` 的 `SIZE` 之后的算术表达式（GUID-CF0C407E；其他版本画的是 GUID-0B8BD1F7）。
    - 只有 12.0：`TYPE TO`（GUID-BAE7479C）、迭代器的 `EXTENSION`（GUID-CCCCC604）、属性短语之后的 `ABSTRACT`（GUID-718D1097）、`NOT INSTANCE OF` 和 `NOT CONTAINS`（GUID-8A3CA9A1）、`ULENGTH` 的 argument-2 和 argument-3、`ENTRY` 的 `CONSTANT`、`SET LENGTH OF … UP BY`、`JSON GENERATE` 的 `COUNT BYTES` 和 `COUNT CHARACTERS`，以及控制字面量。
  - 按产品的标记：2.3 Update 1 或 2 画出、2.3 没有画出的语法，三者同为级别 18（测试 `micro_focus_2_3_updates_by_product`）。`MF:LEVEL-18` 代表该级别最新的产品 2.3 Update 2；`MF:VC-2.3` 和 `MF:VC-2.2-U2` 报告这些语法。
    - 从 2.3 起：`ACCEPT` 和 `DISPLAY` 中 `AT`、`COLUMN`、`COL` 之后的字母数字字面量、`POSITION` 之前的 `AT`，以及 `ACCEPT` 的 `ON EXCEPTION` 之后的 `NEXT SENTENCE`（RM/COBOL 一章，GUID-279929B9 和 HRLHLHDRMF07IMG；2.1 的 HRLHLHPDF805IMG 和 822 都没有）。不带 `AT` 的 `POSITION`（包括后跟字面量）在 2.1 的那一章里就有。
    - 从 2.3 Update 1 起：比较条件中紧跟在主语之后、`>=`、`<=`、`GREATER THAN OR EQUAL TO`、`LESS THAN OR EQUAL TO`、`EQUALS`、`EXCEEDS` 之前的 `NOT`（GUID-5654E958；2.1 到 2.3 的 HRLHLHPDF605IMG 没有）。`AND` 和 `OR` 之后的 `NOT` 是逻辑运算符，2.1 就有（HRLHLHPDF60Q）；`START` 有自己的图，画了它（HRLHLHPDFC17IMG）。
    - 从 2.3 Update 2 起：`METHOD-ID` 中与 `STATIC` 或 `EXTENSION` 连用的 `FINAL`（中间夹着其他短语时也一样），以及 `FOR TYPE`（GUID-E8D2C1D1；2.1 到 2.3 Update 1 的 GUID-8A2449BE 画的是多选一和 `FOR interface-name`）；`COMPUTE` 中的 `EQUALS`（2.3 Update 2 的表记页 HRLHLHNOTN 以带它的布尔 `COMPUTE` 为例，即 GUID-DAF10DD2，2.3 Update 1 的表记页没有；2.1 到 2.3 的 HRLHLHPDF816IMG 和 GUID-AC747432 只有 `=` 和 `EQUAL`）。算术表达式之前的 `EQUALS` 从 5.0 起（HRLHLHPDF816IMG）；在单独一个数据项或函数之前，2.3 Update 2 至 4.0 接受它，因为那可能是布尔表达式。
    - 从级别 24 起：`OBJECT` 段中不带句点的 `IMPLEMENTS`（英文 11.0 和 12.0 的 HRLHLHPDZ114IMG；直到 11.0 的日文页面都画了句点），以及过程部标题中不带 `AS` 的参数或返回项之后的 `CUSTOM-ATTRIBUTE IS`（英文 11.0 和 12.0 的 GUID-A39F9673；之前的 HRLHLHDPF602 只把该子句画在 `AS` 短语之内）。
    - 从 2.3 Update 1 起：DBCS 和 KANJI 字类测试（ED23U1、ED23U2 和 VC23U2 的 HRLHLHDBCS0ZU903 画出 GUID-30277FCB；ED21 到 ED23 的该页说它们“不支持”）。JAPANESE 更早，在所有级别都保留。
    - 同样从 2.3 Update 1 起：`$REGION` 和 `$END-REGION`，依据较晚的手册 12.0 的 Cumulative Changes（第 75 页），因为 2.3 Update 1 的页面对此没有记载：ED23U1 的 GUID-9D3EA245 返回 404，其 HRLHLHCOMP0J 只列出 `$IF`、`$ELSE`、`$END` 和 `$DISPLAY`；ED23U2 和 VC23U2 最先有该页（GUID-C858519F）。
    - 从 2.3 Update 2 起：78 级项目的值 `TRUE` 和 `FALSE`（ED23U2 和 VC23U2 的 HRLHLHPDF402 画出 3.0 的 HRLHLHPDF310IMG）。
  - 带页面的 `known:` 行，用于语法从该版本另一页面接受同样词语、或变更列表给出日期的情况：`RECORD DELIMITER`（2.1 文件控制项的书写形式 1）、带算术表达式的 `CALL BY CONTENT` 和 `BY VALUE`（2.1 的 `CALL` 书写形式 2）、`USAGE BIT` 以及 RM 一章中的 `BINARY`、`COMP-3`、`COMP-4`、`COMP-5`（2.1 的 GUID-BA7A2ACD）、原生 `SET` 书写形式中的 `=` 和从 2.3 起的 `(n)`（2.3 的页面）、`SET` 的多个接收项（2.1 的书写形式 1）、带字面量的 `ENTRY` 和 `SET ... TO TRUE` 的重复组（2.1 的英文图片）、`PERFORM VARYING` 以及集合 `READ`、`WRITE`、`REWRITE`、`DELETE` 的 `KEY` 与 `VALUE`（Cumulative Changes 12.0，第 101 页）、列表的 `WRITE`（2.1 的 `WRITE` 书写形式 1 和 3）、只带 `VALUE` 的常量字段（2.1 的书写形式 4）、迭代变量的声明（VS 10.0 的 Cumulative Changes，第 90 页）、`ITERATOR-ID` 的访问修饰符和属性子句（2.1 托管 COBOL 参考的方法头，GUID-CCCCC604，字节为其独有）、`METHOD-ID` 中单独的 `AS`、访问修饰符、`OVERRIDE`、`REDEFINE`、`FINAL` 和 `ABSTRACT`（2.1 的 `HRLHLHPDFX06`）、从 17 起的方法签名（Cumulative Changes 12.0，第 87、88 页），以及 RM 一章中 `ACCEPT` 和 `DISPLAY` 的 `AT` 标识符、`MODE IS BLOCK`、`WITH` 加屏幕短语和 `ON EXCEPTION`（2.1 的 `ACCEPT` 书写形式 5 和 `DISPLAY` 书写形式 3）；还有那里不带 `AT` 的 `COLUMN` 和 `COL`（同样的书写形式只在标识符之前给 `AT` 加下划线）、2.2 到 2.2 Update 2 的 `PERFORM USING`（COBCH1660，2.2 的 GUID-2AE60433）、布尔 `COMPUTE` 中的 `EQUAL`（2.1 的 GUID-AC747432）、`METHOD-ID` 各短语的任意顺序（`method-id Min using T static`，2.1 的 GUID-C9A2889E）和构造函数的访问修饰符（2.1 的 GUID-09EFFEEC）。
  - 这几个级别没有自己独有的缺口：它们没有出处而接受的语法，级别 19 也接受，依据的是同样的 `known:` 行。
  - 只有某版本的 amc 站点上有、却没有该版本可读页面点名的图片，不能单独为语法定年。
- 画出与 3.0 不同语法的 2.x 图会有自己的规格，并带上它们在 16 到 18 需要的语法标记：以通信记述项名称限定（`lrclan20.gif`、`lrclan26.gif`）；`>=` 和 `<=` 前没有 `NOT`、也没有 `NOT EQUALS` 和 `NOT EXCEEDS` 的比较条件（`lrpdf605.gif`）；没有算术式的下标（`lrclan24.gif`），等等。
- 每个图族都写上了 2.1、有自己的 2.x 规格，或写了 `before:`（2026-12-22）。2.1 英文页面引用的图，若 2.1 网站（ED21）提供，就可作为 2.1 的依据：PM 于 2026-12-25 接受了 ED21，因为其中 Wayback Machine 存档过的 140 张图有 139 张与存档字节相同。ED22U1、ED22U2 和 ED23 中仅凭图的字节不作依据，因为 amc 在这些文件包中提供 3.0 的文件。文件包中可读的页面所引用、并保存在 `reference/` 中的图，可作为该版本的依据（PM 2026-12-25）：
  - GUID-F9CE37EA，JVM COBOL 的 `STRING`，由 ED23 的页面 GUID-0BD5F787 引用（2.3）；
  - GUID-7FC564F6，集合的 `REWRITE`，由 ED23 的页面 GUID-54161CCB 引用（2.3）。
    - 它的 `FROM` 字面量仍与其 `KEY` 字面量一样自级别 16 起接受：GUID-54161CCB 的示例自 2.1 起就有它，2.2 至 2.2 Update 2 的 COBCH1644（GUID-CE0C473B）称它为正确写法（PM 2026-12-25）。
- `ENUM-ID` 的 PARTIAL、FINAL、ABSTRACT 和 CUSTOM-ATTRIBUTE 只在级别 16 和 17 保留（2026-12-25）。2.1 至 2.2 Update 1 的日文 HRLHLHPDFX13 画了它们（lhpdfx15），日文页面就是依据；英文 2.1 和 2.2 Update 2 起画的是不含它们的 ENUMID2010IMG，因此现在没有规格包含它们（测试 `micro_focus_enum_id_modifiers_of_lhpdfx15_at_16_and_17`）。
  - 依据 ED21，`OPERATOR-ID`（含 `B-NOT`、`B-LEFT`、`B-RIGHT` 和 `EXTENSION`，因此语法在所有级别都接受它们）、`ITERATOR-ID`、`STOP ITERATOR`、`INSPECT` 的书写形式 5、`USE FOR DEBUGGING`、本机 `CLASS-ID` 和 `XML PARSE` 的 3.0 规格写上了 2.1，画得较少的日文 2.x 规格已删除。2.1 的 `XML GENERATE` 是 2.2 至 2.2 Update 2 的图。
  - 测试 `micro_focus_operators_from_2_1_operatoridext2010img` 固定了从 16 起所有级别的这些运算符。
- 2.x 页面提到、与 3.0 字节相同的 15 张图（存于 `reference/micro-focus/enterprise-developer-3.0-ja`）已与该页正文核对：11 张一致；4 张（托管 COBOL 参考的 DISPLAY、EXIT、方法和 MOVE）有一部分只靠图，规格中已写明。2.1 的正文指同一项时，2.x 规格用 3.0 的操作数名称（HRLHLHPDF60B 和 60C 的关系条件），并按 3.0 的方式读 RM/COBOL 2.0 版一章中 ACCEPT 和 DISPLAY 的大括号，因此没有检查只因命名或画法而不同。
- 2.x 的托管 COBOL 参考（www.amc.rocketsoftware.co.jp/manuals/ED21 至 ED23）也同样检查：它的每个图族都写上画出它的 2.x 版本、有 `@2.1-2.2U2` 之类的规格，或写了 `before:`（docs/evidence/README.md）。

<a id="micro-focus-12"></a>

### Visual COBOL 12.0

12.0 的级别与 11.0 相同，都是 24；产品的标记区分两者，所以 `MF:VC-11.0` 报告 12.0 新增的语法。其语言参考和 JVM COBOL 参考的每张语法图都已于 2026-12-20 与规格对照，653 个规格文件带有 12.0。两者的严格模式都为 ✔，因为都没有缺口（[版本表](../compatibility/README.md)的注 4）。

其英文语言参考与 11.0 的比较方法（按 571 张图各自的 `data-hash`）：

- 556 张与 11.0 字节相同；6 张是新的，5 张有改动，2 张已去掉。
- 467 个规格的版本加上了 12.0：432 个是 12.0 的图与 11.0 相同、且与规格所转写的日文图大小相同的，35 个是大小不同的 82 张图中语法与其规格相同的（见下文）。
- 新增和改动的 11 个语法图有 12.0 的规格（`@12.0`；名字是新的 7 张图在 `lists/b12.tsv` 中）。

语法在 12.0 接受、在之前的版本（包括 11.0）报告的：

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
- `OCCURS ... COUNT IN data-name`（OCCURS 格式 4）从 9.0 起：9.0 的英文页面最先画出它，7.0 和 8.0 的没有（The OCCURS Clause，GyHFf_dA_o7BdlHw5wlU5w；HRLHLHPDF40F），变更列表都没有提到它；同为级别 22 的 `MF:VC-8.0` 报告它；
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
- 10.0 去掉的 9.0 的 11 个语法图，11.0 和 12.0 的英文页面又画了出来（JVM COBOL 的 PERFORM 由 12.0 画出）：参数化节、CONTENT-OF、CALL 格式 2（带 ON EXCEPTION，`@12.0`）、ENTCOBOL 的编译组、限定和标识符格式 1。语法从级别 24 起重新接受它们，在级别 23 报告，与 PERFORM 短语相同。

语法在级别 24 接受：带算术表达式的 VALUE，常量表达式中的 `**` 和位运算符，POINTER TO typedef-name，METHOD-ID 的 ASYNC，SET 格式 20 中的条件表达式；只有 12.0 接受：`[IS] [NOT] CONTAINS`、`NOT INSTANCE OF`。

### 依据变更列表

变更列表是 Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0（下称 CC），以及 Net Express 到 Visual COBOL for Visual Studio 10.0 的同类列表（下称 VS），两者一致；2010 R4 取级别 16，即已知有其产品（2.1）的第一个级别。严格模式在前一级别报告列表中的语法。

从级别 16 起：

- 方法的 `SYNC` 修饰符（2010 R4，CC 第 104 页，VS 第 95 页；Enterprise Developer 2.1 至 4.0 的 lrpdf109 在各版本中是同一张图，是本机方法头的页面，没有这些版本的托管语法）；
- 随 `LIST` 和 `DICTIONARY` 而来的 `CREATE`、`RESET`，以及 `READ`、`WRITE`、`REWRITE`、`DELETE` 和 `PERFORM VARYING` 的 `KEY` 与 `VALUE` 短语（2.0，CC 第 101 页；这两个是类型名，不是保留字）；
- 方括号中的下标（2.0，CC 第 102 页）；
- 方法组前的 `METHOD`（2.1，VS 第 88 页；JVM 上为 2.1 Update 1，CC 第 95 页，那是目标平台而非语法）；
- 具名实参前的 `PARAM` 和 `PARAMETER`，而单独的名字加 `=` 保留，因为自定义属性早已有这种写法；以及可选参数（2.2，CC 第 92 页；同为级别 16 的 `MF:VC-2.1` 报告它们）。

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

这些列表中从 2010 R4 到 10.0 的每个语言项（CC 第 32 至 104 页）都已在 2026-12-17 逐一检查过，共 52 项：`docs/dialects/compatibility-notes/mf-item7.tsv` 列出了每一项的版本、级别、页码、种类和处理结果。没有遗留未处理的项。

### 条件编译的常量

9.0 起，编译器自己为条件编译定义常量，均只定义、不带值，供 `$IF ... DEFINED` 使用：

- 编译所在平台的 `__unix` 或 `__windows`；
- 目标代码的 `__dotnet`、`__jvm` 或 `__native`。

来源：Visual COBOL 和 Enterprise Developer 9.0 的 `$IF` 与 `$DISPLAY` 页面，HRLHLHCOMP0N、HRLHLHCOMP0K；CC p. 37 和 VS 都把它们列为 9.0 新增。

哪些版本定义它们：

- `MF:VC-9.0` 及以后、`MF:LEVEL-22` 和 `MF` 定义它们；同属 22 级的 `MF:VC-8.0` 不定义，其页面没有这些常量。
- 8.0 的页面没有这些常量。11.0 和 12.0 的英文页面有（F_OHIvRdNqw_07PRG8U6Yw、92iUBR5~NysOsdQ2WkhOnw），只有 10.0 和 11.0 的日文页面没有。

它们的值如何确定：

- 平台取规则中的平台（`platform = "windows"` 或 `"unix"`），而不是 Cobaltite 运行所在的计算机。也可以用 `-D __windows` 或 `-D __unix` 给出（这时另一个不定义）。
- 平台未知时，含有它们的 `$IF`、`$ELIF`、`>>IF` 或 `>>WHEN` 的条件以及 `>>DEFINE` 按两种平台分别求出。结果相同就采用；否则拒绝程序，并说明如何给出平台（[指南](../../using/directives.md#if-和-if-的条件)）。
- 没有页面说明 `>>IF` 是否认识这些常量。给出平台时，它们在那里与在 `$IF` 中一样有效。
- `run`、`compile` 及其他命令算原生代码，`cobaltite java` 算 `__jvm`；这里没有 .NET 代码，所以从不定义 `__dotnet`。
- `-D` 给出的名字照样一并定义。
- 条件里的名字可以以下划线开头（仅限 Micro Focus）；此前 `$IF __native DEFINED` 是未知条件，两个分支都会被编译。

另外查过、没有更多内容的：8.0、10.0、11.0 的同两页（amc 的 VC80、VC100、VC110 及 Enterprise Developer 11.0）；microfocus.com 的英文页面拒绝自动请求。

测试：`crates/cobaltite-parser/tests/dialects.rs` 和 `crates/cobaltite-backend/tests/backend.rs` 的 `constants_which_micro_focus_defines`，`crates/cobaltite-interp/tests/micro_focus.rs` 的 `compiled_as_native_code` 和 `platform_constants_not_known`，`apps/cobaltite-cli/tests/input.rs` 的 `compiled_for_the_jvm_or_natively`。

<a id="note-5"></a>

## 注 5：Micro Focus 各版本的保留字

每个版本取其产品自己的保留字表（`words/mf`），源程序中的 `MF"n"` 选择该表中到该级别为止的词（HRCDRHCDIR4E）。高于版本级别的级别被拒绝，因为没有手册说明它的作用。

这些表：

- COBOL 3.2 语言参考的附录 D（HP 为 MPE/iX 5.0 的重印本），按其发行说明（`changes.1`）修正，用于 COBOL 3.2（[dialect-versions.md](../dialect-versions.md#mf-3-2-version)）；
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

### 没有表保留的词

某版本的表不保留的词，在数据名可出现的地方都是名字，即使其他方言把它当作关键字。测试 `words_which_are_names_elsewhere` 对每个版本和级别尝试语法中的每个词；仍在某处被当作关键字的词列在 `crates/cobaltite-parser/tests/names_elsewhere.tsv` 中，该列表有任何变化测试都会失败。

- `DISPLAY` 和 `ACCEPT` 的屏幕短语（`BLINK`、`BELL`、`HIGHLIGHT`、`REVERSE-VIDEO`、`AUTO`、`SECURE`、颜色等）只在 `WITH` 之后识别，`WITH` 带下划线，是必需的（`DISPLAY` 格式 3，HRLHLHPDF80D；`ACCEPT` 格式 5，HRLHLHPDF801；Server Express 4.0 SP2 的 `lhpdf80d` 格式 3 中的 "a WITH phrase"）。没有 `WITH` 时，只有程序声明了该词，它才是另一个操作数：此时 `DISPLAY A BLINK` 显示数据项 `BLINK`。如果没有声明，严格模式把 `BLINK` 报告为缺少 `WITH` 的短语。有 `PREPROCESS"window1"` 时，只有 `ACCEPT` 的 `BEFORE TIME` 不需要 `WITH`（BKUIUIWNSYS003F001）。测试 `micro_focus_screen_phrases_after_with_hrlhlhpdf80d`。
- `BOLD`、`BLINKING`、`UNDERLINED`、`COLOR`、`COLOUR` 和 `SCROLL` 在 `WITH` 之后也不是 Micro Focus 的短语：没有哪个版本的语法图画有它们（HRLHLHPDF80D、HRLHLHPDF801），保留字表也只把它们列给 ACUCOBOL-GT（2.3 Update 2 的 HRLHLHARES01U005 的 ACU 列）。`DISPLAY A WITH BLINK BOLD` 先显示 `A`，再显示数据项 `BOLD`；如果程序没有这个数据项，严格模式会报告该短语。测试 `micro_focus_words_which_are_no_phrases_after_with_hrlhlhpdf80d`。
- `NEW`、`DECIMAL`、`RAISE`、`END-TRY` 和 `CONDITION-VALUE`，以及 2.3 Update 1 起的 `CREATE`、`DECLARE` 和 `END-SYNC`，只在托管 COBOL 中保留（HRLHLHARES01U005 的 MGD 列，2.3 Update 1 之前是 NET 列）。`CONSTANT`、`EXCEPTION-OBJECT` 和 `BIT` 只在有 `ISO2002` 时保留（I2 列）；其中一些词从某个级别起对所有程序保留，这里说的是更低的级别。`AWAIT` 不在任何表中。
  - 使代码成为托管代码的指令，在 .NET COBOL 中是 `ILGEN` 或 `DOTNET`，在 JVM COBOL 中是 `JVMGEN`。它们都不能写在 `$SET` 中（2.3 Update 2 的 HRCDRHCDIRBL、HRCDRHCDIRCR 和 GUID-A042F670），所以从源程序本身看不出是哪一种。默认值是 `NODOTNET` 和 `NOJVMGEN`；.NET COBOL 从 2.3 Update 2 起默认 `ILGEN"MAIN"`（到 2.3 Update 1 为止是 `NOILGEN`）。
  - 没有这些指令时，定义了这种名字的数据项、文件、索引或段落的程序视为本机程序，该词在整个程序中都是名字。对托管 COBOL 的词，这可以从手册得出：这样的词 "only when the appropriate dialect-control directive is present" 才保留（2.1 的 HRLHLHNOTN）。对 `CONSTANT`、`EXCEPTION-OBJECT`、`BIT` 和 `AWAIT`，这是推断：没有页面说托管程序不能定义它们。
  - 没有定义这种名字的程序中，无论有没有这些指令，这些词都是托管语句的关键字。名为 `RAISE`、`END-TRY` 或 `END-SYNC` 的段落不算，因为 `RAISE.` 也是一条语句；如果只有这一个这种名字，它仍被读作语句。
  - 从源程序外部给出 `ILGEN`、`DOTNET` 或 `JVMGEN` 时，如果数据项的名字在该版本的表的 MGD（或 NET）列中，严格模式会报告它。`BYTE` 从 4.0 起在这一列，`ATTACH` 和 `NULLABLE` 从 6.0 起，`PARENT` 从 2.3 Update 1 到 5.0。
  - 测试 `micro_focus_managed_words_are_names_in_native_code_hrlhlhares01u005`、`micro_focus_managed_words_as_keywords_hrlhlhares01u005` 和 `micro_focus_managed_words_of_each_version_hrlhlhares01u005`。
- `END-EXEC` 不在任何表中：只有 `EXEC` 在其末尾使用它。`VALIDATE` 只在 `ISO2002` 下保留（I2 列），而 Micro Focus 没有 `VALIDATE` 语句，所以这个词不会开始一个语句。测试 `micro_focus_end_exec_is_a_name_hrlhlhares01u005`。
- 有 `MS"2"` 时，表在每个级别都保留 `SCREEN`（HRLHLHARES01U005 的 MS(2) 列），所以级别 3 以下也接受屏幕节；`MS"1"` 时不接受。测试 `micro_focus_screen_section_with_ms2_hrlhlhares01u005`。
- NetCOBOL 和 ILE COBOL 的屏幕短语也是如此：在 `ACCEPT` 和 `DISPLAY` 的格式 2 中 `WITH` 带下划线（NetCOBOL V12.2 Language Reference 第 492 和 495 页），在 ILE 中 `WITH` 位于 with-phrase 的主线上（ILE COBOL 7.3 Language Reference 第 267 和 312 页）。RM/COBOL 不同：其手册的示例省略 `WITH`（第 311 和 400 页），所以这些词在数据项之后仍是关键字。测试 `fujitsu_and_ile_screen_phrases_after_with`。
- 在 NetCOBOL 中，数据项之后的短语（位置、`FROM CRT` 或 `UPON CRT`、`MODE IS BLOCK` 和 `WITH`）可以按任意顺序书写，`ACCEPT` 和 `DISPLAY` 都是如此（V12.2 Language Reference 第 493 和 496 页，格式 2 的规则 3；V10.2 第 471 和 473 页有同样的规则）。测试 `fujitsu_screen_phrases_in_any_order_p493_p496`。
  - 同一短语写了两次时，例如 `ACCEPT A AT 0101 AT 0202`，严格模式不会报告，尽管格式中每个短语只有一次。`DISPLAY` 以及 Micro Focus 和 RM/COBOL 也是如此。
  - 使用 Micro Focus 的运行规则时，`cobaltite run` 拒绝第二个位置。只用 NetCOBOL 的规则时，它拒绝所有程序，因为这些规则没有说明程序如何执行。测试 `a_second_position_is_refused`。
- 某方言没有的语法中的词，在该方言中是名字，例如 NetCOBOL 中的 `EXECUTE`（代替 `EXEC`）、`POS`、`NESTED`、`XML` 和 `ALLOCATE`；严格模式会报告这些语法。测试 `words_of_syntax_which_a_dialect_does_not_have`。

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

◐：级别 13 至 15 依据的是这些新增词的列表，因为找不到 Net Express 6.0 SP1、5.1 WrapPack 5、Studio Enterprise Edition 6.0 或 Visual COBOL R1 的表，既没有 `lhares01.htm` 也没有 `HRLHLHARES01.html`（2026-12-17，2026-12-18 再查；查找记录见 [evidence.md](../../evidence/micro-focus.md#mf-reserved-words-13-15)）。

### Server Express 4.0、5.0 和 5.1

- Server Express 5.0 的表就是 Net Express 5.0 的表（Wayback Machine 中 `supportline.microfocus.com/Documentation/books/sx50/` 的 `lhares01.htm`，2006 至 2012 年的七个快照摘要相同），而不是 amc 镜像上 `SE50` 和 `SE51` 的日文 `lhares01.htm`（2006 年）：后者是 Net Express 4.0 的表，没有 4.0 SP1 的 `NESTED`，所以视为未更新。
- 不带服务包的 Server Express 4.0 和 5.1 在这里没有表。这些产品的表找不到，维持现状（2026-12-17；查找记录见 [evidence.md](../../evidence/micro-focus.md#mf-reserved-words-server-express)）。

### 10.0 至 12.0

12.0 采用 docs.rocketsoftware.com 上其语言参考的 Reserved Words Table（Visual COBOL 12.0 for Eclipse (Windows) 的 `jutqn6Ry1JwIvl3NwdEOsg`，2026-12-02 版，英文；Enterprise Developer 12.0 for Eclipse 和 Visual COBOL 12.0 for Visual Studio 中相同；`reference/micro-focus/visual-cobol-12.0-en/`）。

- 它的级别到 24 为止，与 12.0 的 `LANGLEVEL` 页面所说的一致（「24: Visual COBOL and Enterprise Developer 11.0 or later」），所以 `MF:LEVEL-24` 和 `MF` 是 12.0。
- 与 6.0 至 9.0 的表不同，它在 21 有 `CONSTANT`、`LOC` 和 `UTF-8`，在 22 有 `BOOL` 和 `BYTE-LENGTH`，在 23 有 `CODEPAGE`，在 24 有 `CONDITION-VALUE` 和 `IGNORING`，在 16 有 `VALIDATING`，没有 `FIXED`；`CHAR-VARYING` 与 6.0 起一样不算。
- 它和 3.0 起的表一样在 13 有 `DISJOINING`、`JOINING`、`PREFIXING` 和 `SUFFIXING`，没有 `DATA-POINTER`。

10.0 和 11.0 也采用 docs.rocketsoftware.com 的英文表（Visual COBOL 10.0 for Eclipse (Windows) 的 `ts_AAzlpNLhEtIU66aNXAg`，2026-11-10 版；11.0 的 `FS3BfOSjm3z70o3SWTOicQ`，2026-11-25 版，与 12.0 的相同；`reference/micro-focus/visual-cobol-10.0-en/`、`visual-cobol-11.0-en/`），而不是 amc 的日文表：

- 10.0 和 11.0 的 amc 日文表与 8.0 的文件逐字节相同（VC80、VC100 和 VC110 的 `HRLHLHARES01U005` 一样，分别于 2024-10-28 和 2025-12-17 上传），在 23 和 24 没有任何词，而同一目录下的指令页面给出的默认值却是 `MF"23"`（VC100）和 `LANGLEVEL"24"`（VC110）（HRCDRHCDIR4E）。
- 10.0 的发行说明（2024-06-26）说有「a new default level (MF"23") of reserved words」，以及「a number of reserved and context-sensitive words have been added」（666134）；11.0 的发行说明（2025-09-05）说到 `JSON PARSE` 的 `IGNORING` 短语和原生代码中的 `CONDITION-VALUE`，Visual Studio 版说有「a new LANGLEVEL (LANGLEVEL"24")」。
- microfocus.com 在 2025 年的 9.0 英文表（Wayback Machine，`vc90/EclUNIX`，2025-03-20）与 docs.rocketsoftware.com 上的逐词相同，所以那里的表重新发布时没有改动。
- 与它相比，10.0 在 16 增加 `VALIDATING`，在 21 增加 `CONSTANT`、`LOC` 和 `UTF-8`，在 22 增加 `BOOL` 和 `BYTE-LENGTH`，在 23 增加 `CODEPAGE`，并且只把 `FIXED` 作为上下文相关词；11.0 在 24 增加 `CONDITION-VALUE` 和 `IGNORING`。

没有找到 10.0 或 11.0 当年的英文表（查找记录见 [evidence.md](../../evidence/micro-focus.md#mf-reserved-words-10-11)），所以单个词没有当年的表来定日期，但所有有日期的证据都与这些表一致，而与 amc 的表不符（2026-12-18）。

### 9.0 的单词在没有严格模式时当作名字

- 不使用 `--strict` 时，9.0 新保留的八个单词（`ALLOCATE`、`FREE`、`JSON`、`END-JSON`、`JSON-CODE`、`JSON-STATUS`、`DECLARE`、`POINTER-32`；HRLHLHARES01U005）之一用作名字，会在名字处给出一次警告，`run`、`compile`、`java`、`check` 和 `lint` 都显示，且不阻止任何操作。警告给出该单词和 ppu1743704978514 的办法：六个单词可用 `$SET REMOVE"word"` 或 `$SET MFLEVEL"18"`，`FREE` 和 `ALLOCATE` 只能用 `$SET REMOVE"word"`，因为 `MFLEVEL"18"` 不能阻止 9.0 的语法把 `MOVE FREE TO X` 读成 `MOVE` 和 `FREE TO X`。版本的表中不保留该单词时（2.3 Update 2 及更早、`MF:LEVEL-18`）没有警告；从 6.0 起的表加入 `JSON-CODE`、`JSON-STATUS` 和 `DECLARE`，8.0 的表加入 `POINTER-32`。
- 严格模式报告 `defined_names` 现在覆盖的位置上的任何保留字：`DECLARE` 局部名、`FUNCTION-ID`、`RD` 和报表组、类、接口、方法、属性、委托、枚举、迭代器、值类型和特性名，以及程序、函数和调用原型名（`DECLARE ACCESS AS BINARY-LONG.`、`CLASS-ID. ACCESS.`、`RD ACCESS.`、`ITERATOR-ID. ACCESS.` 以前在 `--strict` 下不报告）。严格模式的文本本身不变：`{WORD} is a reserved word of {title}.`
- 未定义的名字如果是 `JSON`、`END-JSON`、`DECLARE` 和 `POINTER-32` 之一，会说明原因和办法：声明它，并写 `$SET REMOVE"word"` 或 `$SET MFLEVEL"18"`。`MOVE FREE TO X` 或 `ADD FREE TO X` 的 `TO` 会点出 `FREE`、前面的裸动词以及办法 `01 FREE` 加 `$SET REMOVE"FREE"`（ppu1743704978514）。`JSON-CODE` 和 `JSON-STATUS` 是寄存器，`FREE` 和 `ALLOCATE` 会拆成语句，所以它们不会产生未定义名的消息。
- 只在 9.0，`ASSIGN TO` 到完全没有声明的单词时，`UFI027` 的消息说明编译器为它生成 `PIC X(255)` 的数据项、程序必须在 `OPEN` 之前给它赋值，并给出字面量、声明的数据项和 `EXTERNAL`（eci1743705375553、HRLHLHPDF209）；2.3 Update 1、2.3 Update 2 和 6.0 仍打开以该单词为名的文件，其他版本保留原来的消息。
- 在 9.0 及更低版本，指针解引用的消息引用 9.0 的 What's New（`GUID-66AAEFB6`），它说 `::` 可用于指针解引用，但没有 9.0 的页面给出其形式（Cumulative Changes 12.0，第 32 和 36 页）；拒绝方式与 10.0 以前相同。
