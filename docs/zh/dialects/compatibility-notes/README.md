# 版本表的注释

[English](../../../dialects/compatibility-notes/README.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility-notes/README.md)

版本表中个别单元格背后的理由和来源，按注释编号逐条列出。

相关：[compatibility](../compatibility/README.md) · [evidence](../../evidence/README.md) · [dialect-versions](../dialect-versions.md) · [文档目录](../../README.md#文档目录)

[compatibility.md](../compatibility/README.md#方言和版本) 中各表注释的详细内容，为使那些注释简短而移到这里。

<a id="note-2"></a>

## 注 2：Micro Focus 的级别和版本

这些数字是指令 `MFLEVEL`（11.0 起为 `LANGLEVEL`）的级别：10 为 COBOL 3.2，11 为 Net Express 3.0，12 为 Net Express 4.0 至 5.1 和 Server Express 4.0 至 5.1，13 至 18 为 Net Express 5.1 WrapPack 2 至 Visual COBOL 和 Enterprise Developer 2.2 Update 2，19 为其 3.0 和 4.0，20 为 5.0，21 为 6.0 和 7.0，22 为 8.0 和 9.0，23 为 10.0，24 为 11.0（2.2 Update 2 和 11.0 的 HRCDRHCDIR4E）。Server Express 2.0、2.2 SP1 和 Net Express 3.1 属于级别 11，即其保留字表中最高的级别。每个有自己保留字表的产品是一个版本（`MF:NE-4.0`），有产品的级别代表其中最新的产品（`MF:LEVEL-12` 即 `MF:NE-5.1`）；没有产品的级别（如 `MF:LEVEL-5`）取最近产品的表。全部列于 [dialect-versions.md](../dialect-versions.md)。12.0 没有新的级别（Cumulative Changes 12.0）。

- [Micro Focus：语言参考和语法图](diagrams.md#micro-focus语言参考和语法图)
- [IBM Enterprise COBOL：语言参考和语法图](diagrams.md#ibm-enterprise-cobol语言参考和语法图)
- [RM/COBOL：语言参考和语法图](diagrams.md#rmcobol语言参考和语法图)
- [Hitachi COBOL2002：拡張仕様編和语法图](diagrams.md#hitachi-cobol2002拡張仕様編和语法图)
- [ACUCOBOL-GT：参考手册和语法图](diagrams.md#acucobol-gt参考手册和语法图)
- [注 4：Micro Focus 各级别的严格模式](strict-mode.md#注-4micro-focus-各级别的严格模式)
- [注 5：Micro Focus 各版本的保留字](strict-mode.md#注-5micro-focus-各版本的保留字)

<a id="note-6"></a>

## 注 6：Micro Focus 的布局

`SYNCHRONIZED` 和 64 位已完成（见[关于记录布局的补充](../compatibility/README.md#关于记录布局的补充)，注 ²¹ 和 ²⁰）。指针类 usage 的大小：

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
- 8.0 和 9.0 的这些页面与 11.0 的相同（日文，去掉标记和空白后比较）。10.0 的英文页面与 12.0 的说法相同；10.0 的日文页面就是 8.0 和 9.0 的文件（[表](../dialect-versions.md)）。

2026-12-18 也查了这五种的大小，都没有找到：

- 同步原语的页面（`BKMTMTSYNCS007` 至 `S011`），其库例程的页面（`HRCLRHCALL36`、`38`、`46`、`48`，句柄是 `USAGE POINTER`，没有提到这些 usage），amc 上 5.0、8.0 和 11.0 的 `HHMXCHMIXL16` 和 GUID-8A3FBCAA，只给出 POINTER 和 PROCEDURE-POINTER 的大小；
- 在 docs.rocketsoftware.com 的所有书中检索「mutex-pointer」「event-pointer」「semaphore-pointer」「monitor-pointer」和「function-pointer」，结果在语言参考（MOVE，HRLHLHPDFA02；SET，HRLHLHPDFC03，说一个引用另一个所引用的项）、保留字表、JSON 和 XML GENERATE，以及 9.0 至 13.0 的 Messages Reference Guide 中，都没有大小；
- Wayback Machine 中 Server Express 2.0 的 `mtsync`、`mtcblr`、`mtwrit` 和 Net Express 3.1 的 `mtsync`；
- 网上。

◐：级别 1 至 9 和 13 至 15 没有自己的语言参考，采用有语言参考的最近版本的布局。

- [注 17：Pro\*COBOL 执行的内容](procobol.md#注-17procobol-执行的内容)
- [注 18：Pro\*COBOL 各版本的功能](procobol.md#注-18procobol-各版本的功能)
- [注 19：OpenESQL](procobol.md#注-19openesql)

<a id="note-21"></a>

## 注 21：Micro Focus 的 `SYNCHRONIZED`

默认（`NOIBMCOMP`）时该子句仅起说明作用（HRLHLHPDF40N）；使用 `IBMCOMP` 时，`COMP` 和 `COMP-5` 按其大小对齐（HRLHLHCLANU936、938）。不确定、没有偏移的：`IBMCOMP` 下带 `SYNC` 的 `POINTER`、`PROCEDURE-POINTER`、`PROGRAM-POINTER`、`INDEX`、`COMP-1`、`COMP-2` 和 `OBJECT REFERENCE`（HRLHLHCLANU944、945 没有给出填充字节数）；`MFSYNC` 下带 `SYNC`、而大小不是 1、2、4 或 8 字节的二进制数据项（HRCDRHCDIR83）。使用 `ACUSYNC` 或 `DIALECT"ACU"` 时，二进制项按其字节数位于 2、4 或 8 的倍数，组位于其中最大的边界，长度是它的倍数（GUID-363C40C7、BKRFRFDATAS046）；其余由 `UDI081` 拒绝。测试：`crates/cobaltite-semantics/tests/model.rs` 中的 `micro_focus_sync_is_documentary_by_default`、`micro_focus_sync_with_ibmcomp`、`micro_focus_mfsync_hrcdrhcdir83`、`micro_focus_acusync_guid_363c40c7` 和 `micro_focus_acusync_untold_guid_363c40c7_hrcdrhcdir83`，以及 `crates/cobaltite-interp/tests/micro_focus.rs` 中的 `synchronized_items`。

<a id="note-22"></a>

## 注 22：`STRING` 送入数字项，以及关系条件中括号里的数据项（B4）

两者默认仍被拒绝。没有页面说明编译器如何处理这样的程序（其消息的严重度取决于指令，HRERRHSERR01），因此它们是[登记表](../../unspecified-behaviour.md)中的点 `UDT042` 和 `UDT043`，`unguaranteed` 接受它们。ISO、IBM 和 GnuCOBOL 接受 USAGE DISPLAY 的数字项目作为 `STRING` 的接收项，GnuCOBOL 把括号中的项目按没有括号的方式比较（[证据](../../evidence/README.md#mf-syntax-rule-violations-t0412)）。

`EVALUATE` 中括号里的选择主体或选择对象也是算术表达式（HRLHLHPDF903，语法规则 6a 和一般规则 1c），同样如此：

- MF：那里的字母数字项目是 `UDT042`，无论作为主体、对象、在 NOT 之后、嵌套还是在范围中；数字项目不涉及任何点（测试 `alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903`）。
- ISO 1985（6.13.3 规则 6a，VI-85）、ISO 2002（14.10.12 规则 7a）和 IBM（EVALUATE，p. 356）：以关系条件的页面拒绝（测试 `alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85`）。
- GnuCOBOL：cobc 3.2 用 -std=default、mf、ibm 和 cobol85 都按没有括号的方式比较，GC 方言也这样做（同一测试）。

2026-12-19 查了 `reference/micro-focus` 下全部 86 个文件夹，英文和日文，按文字也按页面 ID，并看了每个方言图标（alt 文字、GIF 文件 `dialov.gif`，或注释 `<!--DIAL TYPE=OV-->`）。`STRING` 的规则在每个版本都一样：identifier-3 "must represent an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause"（一意名-3は、基本英数字データ項目とする。編集記号またはJUSTIFIED句を伴っていてはならない），没有图标。接收项上仅有的图标是：`[ANS85]`，不可部分引用；`[MF]` 或 `[MF][OS390]`，可部分引用；`[ENT][MF]`，动态长度项（ED 和 VC 7.0 起，日文）；`[Rocket][Enterprise COBOL for z/OS]`，三者一致时可为 NATIONAL 或 UTF-8（VC 11.0 和 12.0，英文）。关系条件只有 "A nonnumeric literal can be enclosed in parentheses"（文字定数はかっこで囲むことができる），总在 OS/VS COBOL 和 VS COBOL II 之下，从不在 `[MF]` 下。括号里的标识符是算术表达式，其操作数须为数字（HRLHLPDF603）；括号只用于下标、函数参数、部分引用、算术表达式和条件（HRLHLHCLANU904）。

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

同一规则也适用于层号和指数之后，所有方言都检查：

- `05E`、`05-E` 和 `05_E` 是一个字符串，因此不是层号；语法把层号写成常量的 `01E`、`1E`、`66E`、`78E` 和 `88E` 也一样。cobc 3.2 把它们都当作字并报告该条目（2026-12-23 实测：`05-E`、`05_E`、`01E`、`1E`、`66E`、`78E`、`88E` 报“syntax error, unexpected Identifier”；`05 E`、`66 E`、`78 E`、`88 E` 接受）。
- 紧跟在指数之后的句点加数字属于同一个常量：`1.5E+3.5` 被拒绝，与 cobc 3.2 相同（“invalid floating-point literal”）。`1.5E3_X` 也被拒绝；指数已经取走其后的所有字母、数字、连字符和下划线。
- 测试：同一个 `a_numeric_literal_ends_at_a_separator`。

GnuCOBOL 有自己的例外。第一个：在带小数点的常量之后，减号加数字开始另一个常量；在任何常量之后，减号、小数点加数字也开始另一个常量。cobc 3.2（2026-12-23 实测）：

| 文本 | cobc 3.2 |
| --- | --- |
| `ADD 1.5-2 TO A` | 接受：加上 1.5 和 -2，A 为 -0.5 |
| `ADD 1.5-.5 TO A`、`ADD 1-.5 TO A` | 接受：A 为 1.0 和 0.5 |
| `MOVE 1.5-2 TO A` | 拒绝：“unexpected Literal, expecting TO”，是两个常量 |
| `ADD 1-2 TO A` | 拒绝：`1-2` 是一个字 |
| `78 A VALUE 1.5-A.`、`1.5E.`、`-1_2.` | 拒绝 |

- 因此 `GC` 接受它们，其他方言的严格模式报告它们（同一测试）。
- 最初测量用的 `78 ... VALUE` 什么也证明不了：cobc 在那里接受常量列表（`78 A VALUE 1 2.`）。

紧跟在常量之后的运算符、关系字符或引号也被拒绝，GnuCOBOL 以外的所有方言都是如此。这包括紧跟在数字常量之后的 `+`、`*`、`/`、`**`、`=`、`<`、`>` 和开引号，以及紧跟在闭引号之后的字、数字、运算符、关系字符或开引号。

- 它们都不是分隔符。开引号之前是空格或左括号；闭引号之后是空格、逗号、分号、句点、右括号或伪文本定界符（Micro Focus 分隔符，HRLHLHCLANU904）。
- 算术运算符和关系运算符前后都要有空格（Micro Focus HRLHLPDF603S001 和 HRLHLHPDF60A）。
- 因此 `1*2`、`1=A`、`1'A'`、`1.5E3*2`、`'AB'TO` 和 `'A'"B"` 各是一个字符串，不是常量加后面的内容（HRLHLHCLANU905、HRLHLHCLANU014F002）。
- 其他厂商也这样规定：ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4（p. 2-8、2-9）和 Arithmetic Expressions（p. 6-6）；RM/COBOL 12 Language Reference Manual 的 Separators（p. 6、7）和 Arithmetic Operators（p. 205）；NetCOBOL V11.1 Language Reference 1.2.1（p. 2、3）和算术表达式规则 4（p. 242）；ILE COBOL Language Reference 7.3 的 p. 40 和 p. 228；NonStop COBOL Manual 862332-003 的 p. 58 和 p. 274。
- Hitachi 也报告：COBOL2002“支持 COBOL2002 规格（ISO/IEC 1989:2002）的主要功能”（COBOL2002 言語 拡張仕様編 3021-3-605-60 的前言），所以由 ISO 2002 8.3.2 和 8.7 决定。可能有更多说明的標準仕様編没有在网上公开（[证据](../../evidence/README.md)）。
- cobc 3.2 全部接受（见下表），所以 `GC` 接受它们，其他方言的严格模式报告它们。
- 测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `an_operator_or_a_quote_is_no_separator`。

紧跟在闭引号之后的字符串是另一个常量。解析器以前把 `'A'"B"` 当作一个常量，就像对待续行常量的各部分一样。

- 续行常量的各部分仍然组成一个常量：续行开头的引号是被跳过的文本，位于每个部分之前。
- `MOVE 'A'"B" TO B` 在所有方言中都被拒绝，因为 cobc 3.2 拒绝它（“unexpected Literal, expecting TO”）；`DISPLAY 'A'"B"` 与 cobc 一样被 `GC` 接受，被其他方言报告。
- 闭引号之后可以是闭伪文本定界符（HRLHLHCLANU904），但伪文本从不按常量解析，所以闭引号之后的 `=` 无论后面是什么都被拒绝；`REPLACE =='A'== BY =='B'==` 在所有方言中都被接受。
- 闭引号之后的每个运算符都有自己的用例：`H'0A'*2`、`H'0A'/2`、`H'0A'**2`、`H'0A'-C`、`IF H'0A'>C`，以及带前缀的常量 `X'41'TO` 和 `N'A'TO`。Micro Focus 的严格模式报告它们，加上空格则接受。
- 测试：`a_closing_quote_ends_at_a_separator`。

紧跟着数字的符号不是二元运算符：`C +2` 中的 `+2` 是常量，因为二元运算符之后要有空格，而两个操作数不构成表达式。

- 出处：Micro Focus Arithmetic Operators（HRLHLPDF603S001）；ISO/IEC 1989:2002 8.7.1（p. 120）；IBM Enterprise COBOL 6.4 Language Reference 第 27 章 Arithmetic operators（p. 267）；ACUCOBOL-GT p. 6-6；RM/COBOL p. 205；NetCOBOL p. 242；ILE COBOL p. 228；NonStop COBOL p. 274。
- cobc 3.2 在任何位置都把符号加数字读成常量，所以 `GC` 与 cobc 一样拒绝 `COMPUTE A = 1+2`、`1 +2`、`C+2`、`C +2`、`(C)+2`、`C+.5` 和 `MOVE B(C+1:2) TO B`。
- 所有方言都接受 `C + 2`、`C + +2`、`C - -2` 和 `C * -2`；在操作数列表中 `+2` 是下一个操作数，所以 `ADD 1 +2 TO A` 加上 1 和 +2。
- 与上面一样，Hitachi 按 ISO 2002 报告。没有方言有这种写法，所以各方言的严格模式都报告它；不指定方言时仍像 Koopa 一样接受（`cobaltite-interp` 的 `signs_in_lists`）。
- 测试：`a_sign_with_digits_after_it_is_no_operator`。

连接运算符 `&` 前后都要有空格。连接表达式的页面（HRLHLHCLANU014F006）没有提到空格，所以由其他页面决定。

- Micro Focus：“&”，前后必须紧接分隔符空格（为 MPE/iX 5.0 再版的 COBOL for UNIX Language Reference，1994 年 4 月版，第 6 页）；Separators（HRLHLHCLANU904）中，可以跟在闭定界符之后、或位于开定界符之前的分隔符里没有 `&`。
- ISO/IEC 1989:2002 8.7.3（p. 120）；NetCOBOL V11.1 Language Reference 1.2.1（p. 3）；RM/COBOL 12：`&` 不是分隔符（p. 6、7），Concatenation Expressions（p. 27）。
- cobc 3.2 接受 `'A'&'B'`、`'A' &'B'` 和 `'A'& 'B'`，所以 `GC` 接受它们；Hitachi 按 ISO 2002 8.7.3 报告。
- 测试：`a_concatenation_operator_has_spaces_around_it`，针对 `MF`、`FUJITSU`、`RM`、`ISO`、`GC` 和 `HITACHI`。

在 DECIMAL-POINT IS COMMA 下，指数之后的逗号加数字属于浮点常量的延续，正如 `1.5E+3` 之后的句点加数字一样。

- `1,5E+3,5` 在所有方言中都被拒绝：cobc 3.2 报告它是无效的浮点常量。
- `1,5E+3.5` 在 `GC` 中被接受，因为 cobc 3.2 接受它；其他方言拒绝：句点之后没有空格（HRLHLHCLANU904）。
- 测试：`a_floating_point_literal_with_a_decimal_comma_ends_at_a_separator`，针对 `MF`、`IBM`、`FUJITSU` 和 `GC`。

DECIMAL-POINT IS COMMA 决定每个程序中数字常量的小数点。解析器在解析之前先读出每个程序的这个子句：有该子句时 `1,5` 和 `,5` 是常量，`1.5` 不是；没有该子句时 `1,2` 是两个常量。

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
| `DISPLAY 'A'- 'B'`、`"A"-'B'`、`'A'-X'42'`、`'A'-'B'-'C'`、`'A'-'B'&'C'`、`'A'&'B'-'C'`、`'A'-QUOTE` | 接受：AB、AB、AB、ABC、ABC、ABC 和 A" |
| `DISPLAY 'A' -'B'`、`'A' - 'B'`、`X'41'-'B'`、`Z'A'-'B'`；`'A'-ZERO`、`'A'-N'B'` | 拒绝：语法错误；“only literals with the same category can be concatenated” |
| `COMPUTE A = C*2`、`C/2`、`C**2`、`C*C`、`C +C`、`C *C`、`C* 2`、`C+ 2`、`C- 2`、`C -C`、`(C)*2`、`(C)+C` | 接受 |
| `DISPLAY 'A'-  'B'`、`'A'- X'42'`、`NC'A'-N'B'`、`'AB'-'C'- 'D'`、`DISPLAY'A'-'B'`、`VALUE'A'-'B'`、`'A'- *> c` 加下一行的 `'B'`（2026-12-25） | 接受：AB、AB、AB、ABCD、AB、AB 和 AB |
| `DISPLAY NX'41'-N'B'`、`X'41'- 'B'`；`MOVE ALL'A'-'B' TO B`、`MOVE ALL 'A' & 'B' TO B`（2026-12-25） | 拒绝：“unexpected -”；“unexpected &” |
| `DISPLAY 'A' & ZERO`、`'A'&ZERO`、`'A'-ZEROS`、`'A' & ZEROES`、`ZERO & 'A'`；`'A' & SPACE`、`'A' & QUOTE`、`'A' & HIGH-VALUE`（2026-12-25） | 拒绝：“only literals with the same category can be concatenated”；接受 |
| `COMPUTE A = C-  C`、`(C- 2) * 3`、`A1- 2`、`MOVE 1 TO E(C- 1)`；`DISPLAY C- 2`（2026-12-25） | 接受；拒绝：“unexpected -” |
| `IF C=5`、`C>4`、`C= 5`、`C<>4`、`C>=5`、`C NOT=4`（2026-12-25） | 接受 |
| `MOVE 'Q' TO E(C+1)`、`E(C +1)`、`E(C+C+1)`，E 为一维 | 拒绝：“'E' requires one subscript” |
| `MOVE 'Q' TO E(C+ 1)`、`E(C + 1)`、`E(C+C)`；`E2(C+1)`，E2 为二维 | 接受；`E2(C, 1)` |
| 对内容为 `ADD V TO A` 的副本 `COPY ... REPLACING V BY 1,5`、`BY 1.5`、`BY ,5`，有 DECIMAL-POINT IS COMMA | 作为文本接受：1,50；拒绝，因为 `ADD 1.5` 被拒绝；0,50 |
| 同上但没有 DECIMAL-POINT IS COMMA；对 `ADD 1,5 TO A` 的 `REPLACING 1,5 BY 2,5`，没有和有该子句 | 作为文本接受：6.00、1.50 和 5.00；7.00 和 2,50 |


COPY 语句中常量的小数点是句点，有 DECIMAL-POINT IS COMMA 时也一样：在这样的程序中 `COPY ... REPLACING 1.5 BY 2` 被接受，`1,5` 在那里被报告。

- ISO/IEC 1989:2002 12.2.6 通用规则 14 的注（p. 205）：该子句“is not processed until after the text manipulation stage of the compilation process and therefore does not impact literals specified in compiler directives, COPY statements, or REPLACE statements”。
- Micro Focus：翻译含 COPY 语句的翻译组，逻辑上等于先处理所有 COPY 语句，再处理所得的翻译组（HRLHLHCOMP02，通用规则）。
- 语句结束于其后有空格、且不在伪文本中的句点，或 RM/COBOL 的 END-COPY（p. 44）。由预处理器解析该语句时如此，由解析器解析（COPY 未展开）时也如此；程序其余部分照旧按该子句读取。
- REPLACE 除伪文本外没有常量（ISO/IEC 1989:2002 7.1.3.1）。标准的编译器指令以句点读取数字（`Directives.kg` 的 `cdfNumber`），Micro Focus 的 `$IF` 的数字常量是零或正整数（HRLHLHCOMP0N，语法规则 2）。
- `GC` 在那里两种小数点都接受，因为 cobc 3.2 把 `COPY ... REPLACING` 的常量当作文本（见上表）。
- 测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `the_decimal_point_of_copy_and_directives_is_the_period`。

`GC` 在紧跟于无前缀或前缀为 N 的常量的闭引号之后的减号处连接常量，与 cobc 3.2 相同。其他方言没有这一点：减号在闭引号之后不是分隔符（HRLHLHCLANU904；ISO/IEC 1989:2002 8.3.2）。

- 因此在 `GC` 中 `DISPLAY 'A'-'B'` 显示 AB，`'A'-'B'-'C'` 显示 ABC；`DISPLAY 'A'-1` 在程序降级时被拒绝，与含数字的连接表达式一样，而以前 `GC` 把它当作两个常量接受。
- `'A' -'B'`、`X'41'-'B'` 和 `Z'A'-'B'` 被拒绝，与 cobc 相同（见上表）。
- `'A'- 'B'` 也显示 AB，与 cobc 相同。闭引号之后紧跟的减号只有在行尾时才是浮动常量续行标志：该行在那里“terminates within”常量，且续行标志之后不得有行内注释（ISO/IEC 1989:2002 6.2.4 和 6.1.2.1 语法规则 2b）。以前无论在哪里，减号及其后的空格都被当作续行标志，该行其余部分丢失。
- 紧挨开引号之前的单词（如 `VALUE'A'-'B'` 和 `DISPLAY'A'-'B'` 中）不是前缀；`NC` 与 `N` 一样是国家字符前缀。其他前缀（如 `X` 和 `NX`）之后的减号被拒绝，与 cobc 相同。
- 在 `GC` 中 `ALL` 不接受连接表达式：严格模式报告 `MOVE ALL'A'-'B' TO B` 和 `MOVE ALL 'A' & 'B' TO B`，cobc 拒绝它们。
- 测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `a_minus_sign_after_a_closing_quote_concatenates_for_gnucobol`，`crates/cobaltite-interp/tests/programs.rs` 中的 `a_minus_sign_after_a_closing_quote_concatenates` 和 `a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation_for_gnucobol`，以及 `crates/cobaltite-java/tests/gnucobol.rs` 中的 `a_minus_sign_after_a_closing_quote`（Java 结果相同）；`crates/cobaltite-core/src/sources/separation.rs` 中的 `separation`。

`GC` 在程序降级时拒绝连接表达式中的 ZERO、ZEROS 和 ZEROES，与 cobc 3.2 相同（“only literals with the same category can be concatenated”）。

- 因此 `'A' & ZERO`、`'A'-ZERO` 和 `ZERO & 'A'` 被拒绝；SPACE、QUOTE 和 HIGH-VALUE 被接受，与 cobc 相同（见上表）。
- Micro Focus 把 ZERO 当作与其他操作数同类的一个字符（HRLHLHCLANU014F006）：`DISPLAY ZERO & ZERO` 显示 00。
- 测试：`crates/cobaltite-interp/tests/programs.rs` 中的 `a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation_for_gnucobol`，以及 `crates/cobaltite-java/tests/gnucobol.rs` 中的 `a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation`（Java 结果相同，含 `'A'- 'B'`、`C- 2` 和 `C=5`）。

二元算术运算符前后都有空格，不论其旁边是什么；相对下标的运算符也一样。严格模式在除 `GC` 外的所有方言中报告 `C+C`、`C+ 2`、`C +C`、`C*2`、`(C)*2` 和 `E(C+ 1)`。

- ISO/IEC 1989:2002 8.7.1（p. 120）：运算符“shall be preceded by a space and followed by a space except that no space is required between a left parenthesis and a unary operator or between a unary operator and a left parenthesis”；Micro Focus HRLHLPDF603S001；IBM Enterprise COBOL 6.4 Language Reference p. 267，相对下标见 p. 74：“The operators + and - must be preceded and followed by a space”；其他厂商的页见上文“符号后紧跟数字”一段。
- cobc 3.2 全部接受（见上表），所以 `GC` 接受它们。
- `C- 2` 是 `C` 减 2，与 cobc 的读法相同，其他方言的严格模式报告它。单词不以连字符结尾（ISO/IEC 1989:2002 8.3.1.1），所以单词末尾其后有空格的连字符是分隔符。在行尾也是如此：`C-` 加下一行的 `2` 是减法，与 cobc 相同。固定格式中在连字符后断开、于续行继续的单词（如 `CONT-` 加续行上的 `INUED`）仍是一个单词 `CONT-INUED`：解析器跨续行把单词的各部分连同连字符拼起来。以前解析器把 `C-` 读成一个单词，然后拒绝它。
- 两边都没有空格的 `E(C+1)` 在除 `GC` 外的所有方言中被报告。
- 测试：`an_arithmetic_operator_has_a_space_before_and_after_it`。

由字符构成的关系运算符前后都有空格，严格模式在除 `GC` 外的所有方言中报告 `C=1`、`C= 1`、`C =1`、`C>=1`、`C NOT=1` 和 `(C)=1`。

- ISO/IEC 1989:2002 8.7.5（p. 120）：“A space shall precede and follow each reserved word of the relational operator”，其中 `>`、`<`、`=`、`>=` 和 `<=` 是保留字（8.3.1.1.3.1）；Micro Focus HRLHLHPDF60A；IBM Enterprise COBOL 6.4 Language Reference p. 273：“Each relational operator must be preceded and followed by a space”。对其他厂商，关系字符不是分隔符（页见上文“符号后紧跟数字”一段）。
- `1=C` 和 `'A'=B` 以前就被报告；运算符前是名字或右括号时以前不报告。
- 紧挨在它之前可以是左括号，如 OS/VS COBOL 的 `IF A (= 'X' OR > 'Y')`（HRLHLHPDF60Q），因为分隔符之后的空格可有可无（ISO/IEC 1989:2002 8.3.2 规则 9）；测试 `micro_focus_has_these_with_the_words_of_ibm`。
- cobc 3.2 全部接受（见上表），所以 `GC` 接受它们。
- 测试：`a_relational_operator_has_a_space_before_and_after_it`。

对 `GC`，紧跟在名字之后的符号加数字开始一个常量，所以 `E(C+1)` 有 `C` 和 `+1` 两个下标，与 cobc 3.2 的读法相同。

- 由方言决定，命令行和后端都按方言解析：一维表因此被拒绝（“E needs 1 subscripts, not 2”），二维表的 `E2(C+1)` 即 `E2(C, 1)`。`E(C+ 1)` 在那里是相对下标，与 cobc 相同。
- 其他方言以及不指定方言的解析把它当作相对下标，严格模式报告缺少的空格。
- 测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `a_sign_with_digits_after_a_name_is_a_subscript_for_gnucobol` 和 `crates/cobaltite-interp/tests/programs.rs` 中的 `a_sign_with_digits_after_a_name_is_another_subscript_for_gnucobol`。
- Java 中尚未核对：Java 交叉核对不指定方言地解析源程序（`crates/cobaltite-java/tests/common/mod.rs`），所以那里 `E(C+1)` 是相对下标，而不是 `GC` 的两个下标。翻译与解释器从同一个降级后的程序出发，所以缺的只是测试框架。

## 注 24：GOBACK 的 GIVING 和 RETURNING 之后可写什么

在手册或编译器说明了可写内容的每种方言中，`GOBACK` 的 `GIVING` 和 `RETURNING` 只接受一个操作数，不接受算术表达式。严格模式对 `MF`、`GC` 和 `ACU` 报告 `GOBACK GIVING 1 + 2`，对 `RM` 和 `FUJITSU` 报告该短语本身。

| 方言 | 可写内容 | 依据 |
| --- | --- | --- |
| `MF` | 整数、`ZERO`、标识符、`ADDRESS OF` | GOBACK，HRLHLHPDF908；`H"nn"` 是数字常量，HRLHLHCLANU014F002；`ZERO` 代替数字常量，HRLHLHCLANU014F004；例子中有 0，GUID-3F646409 |
| `ACU` | 数字常量或数据项，可带或不带 `RETURNING`、`GIVING`；没有 `RAISING` | ACUCOBOL-GT 8.1.3 Reference Manual，p. 6-229，语法规则 2 |
| `GC` | 任意类别的常量、表意常量、标识符；`RAISING` | cobc 3.2，2026-12-23 实测 |
| `RM` | 没有该短语，也没有 `RAISING` | RM/COBOL 12 Language Reference Manual，p. 328 |
| `FUJITSU` | 根本没有 `GOBACK` 语句 | NetCOBOL V11.1 Language Reference（B1WD-3304-05ENZ0），6.4 |
| `HITACHI` | 不明：这里只有语言手册的扩展规格篇（3021-3-605），其中没有 `GOBACK` | – |

cobc 3.2 对 `GOBACK RETURNING` 的处理（`GIVING` 相同）：

| 操作数 | cobc 3.2 |
| --- | --- |
| `1`、`1.5`、`-1`、`+1`、`"1"`、`X"01"`、`H"07"`、`ZERO`、`A`、`A(1:1)`、`FUNCTION LENGTH(A)`、`LENGTH OF A` | 接受 |
| `1 + 2`、`A + 1`、`A * 2`、`-A`、`(1)` | 拒绝：“syntax error” |
| `ADDRESS OF A`、指针 | 能解析，随后作为送往 `RETURN-CODE` 的 `MOVE` 被拒绝 |
| `GOBACK 1`（无关键字） | 拒绝，`-std=acu` 下也一样 |

不指定方言时，解析器仍像 Koopa 一样在此接受表达式，现在也像 GnuCOBOL 一样接受字母数字常量或表意常量（`GOBACK GIVING "foo"`）；Hitachi 没有标记，因此对它不报告任何常量。NetCOBOL 根本没有 `GOBACK` 这一点尚未报告。测试：`crates/cobaltite-parser/tests/dialects.rs` 中的 `goback_gives_one_operand`。

对 `MF` 和 `GC`，`EXIT PROGRAM` 和 `STOP RUN` 在 `GIVING` 和 `RETURNING` 之后接受相同的操作数：

- `MF`：HRLHLHPDF907 和 HRLHLHPDFC06。语法图在每个级别都给 `ADDRESS OF` 的 `OF` 加了下划线（HRLHLHPDF911IMG、HRLHLHPDFC20IMG），所以严格模式报告不带它的 `ADDRESS`。`STOP RUN` 的整数之后还可以有 `SIZE`。
- `GC`：cobc 3.2 在这三个语句之后都接受任意类别的常量和 `ZERO`，不接受 `SIZE`。
- 测试：同一文件中的 `exit_program_gives_one_operand_hrlhlhpdf907` 和 `stop_run_gives_one_operand_hrlhlhpdfc06`。
