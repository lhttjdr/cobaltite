# Micro Focus 的国家字符和 DBCS 数据项

[English](../../../dialects/compatibility/national-dbcs.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility/national-dbcs.md)

本文是英文版 [`docs/dialects/compatibility/national-dbcs.md`](../../../dialects/compatibility/national-dbcs.md) 的翻译，以英文版为准。

属于 [版本与支持情况](README.md)。相关：[文档目录](../../README.md#文档目录)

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

Micro Focus 的 UTF-8 数据项（`PIC U`、`U"…"`、`UX"…"`）在每个级别都会被拒绝：低于级别 21 时因为该版本没有它们，从级别 21 起因为运行时还没有它们的规则。它们并非只属于 IBM（[evidence.md](../../evidence/micro-focus.md#mf-pic-u)）。

| 级别 | 手册所述 | Cobaltite 的处理 |
| --- | --- | --- |
| 20 及以下（5.0 及更早；COBOL Server 2.3J 为 18） | 3.0 到 5.0 的 Language Reference 中没有 `PIC U`、`BYTE-LENGTH` 和 UTF-8 字面量 | 作为该版本没有的内容拒绝：Micro Focus 从 6.0（级别 `MF"21"`）起才有它们（HRLHLHPDF40G、HRCDRHCDIR4E） |
| 21（6.0、7.0）及以上，以及单独的 `MF` | `PIC U`、`BYTE-LENGTH`、`U"…"`、`UX"…"`、`GROUP-USAGE UTF-8`（6.0 的新功能 GUID-60E2DD1E；PICTURE，HRLHLHPDF40G；级别，HRCDRHCDIR4E） | 拒绝，给出下列规则并说明 “not executed yet” |
| 22（8.0）及以上 | 指令 `DISPLAY-PICU`（GUID-44E3F22D、GUID-D7ABC936） | 接受但不起作用，见[指令](option-effects.md#哪些选项改变程序的行为) |

- 运行时需要的规则，拒绝信息中逐一给出：每字符 4 字节，用 x'20' 填充，在字符边界截断（UTF-8 数据，GUID-ED574236）；`BYTE-LENGTH n` 恰好 n 字节（HRLHLHPDF40G）；`VALUE` 转换字母数字字面量（HRLHLHPDF40R）；`U` 和 `UX` 字面量按 UTF-8 检查（GUID-03D75585）；`MOVE` 把其他发送项转换为 UTF-8（HRLHLHPDFA02）；比较时用 UTF-8 空格填充并忽略排序序列（HRLHLHPDF60C）；`GROUP-USAGE UTF-8` 只含 `BYTE-LENGTH` 数据项（HRLHLHPDF40V）；`LENGTH` 计算字符数（HRLHLHPDF70O）；`DISPLAY-PICU` 为显示而转换它们（GUID-D7ABC936）。
- 测试：`micro_focus_utf8_items_from_level_21_are_refused_with_their_pages` 和 `micro_focus_utf8_items_below_level_21_are_refused_as_not_in_the_version`（`crates/cobaltite-interp/tests/national.rs`）。

在指令 `DBCS` 下适用 Language Reference 的 “DBCS Support” 一章（HRLHLHDBCS01），其数据项受支持：没有 `USAGE` 的 `PIC N`（在默认的 `NSYMBOL"DBCS"` 下为 DBCS，HRCDRHCDIR8A）或带 `USAGE DISPLAY-1` 的 `PIC N`、`PIC G`，以及 `N"…"` 和 `G"…"` 字面量（HRLHLHDBCS0T、HRLHLHDBCS0W）。

适用哪一级 `DBCS`：

- `DBCS"3"` 允许所有这些，`DBCS"2"` 只允许 `PIC G` 和 G 字面量（HRCDRHCDIR2I）。
- 级别由程序给出，否则取默认值：从级别 12 起，Windows 上为 `DBCS"3"`，UNIX 上为 `NODBCS`（HRCDRHCDIR2I）。因此规则必须给出 `platform`（见 semantic-rules.md），否则这些数据项被拒绝。
- 在 UNIX 上，除非程序给出 `DBCS` 或 `NODBCS`，它们默认被拒绝：这是 [unspecified-behaviour.md](../../unspecified-behaviour.md) 的点 `UDI007`。`unguaranteed` 采用 `DBCS"3"` 并给出警告。设置方法见[指令](../../using/directives.md#没有-dbcs-的-pic-n-和-pic-g)。
  - 默认方言 `DIALECT"MF"` 设置 `DBCS"3"`（HRCDRHCDIR2P、HRCDRHCDIRB7），与该页面相矛盾。
  - 这适用于级别 12 及以后，以及不带版本的 `MF`。
  - UNIX 上的级别 11：默认值是 `NODBCS`，不属于这个点，因为那里的默认方言 `DIALECT"ANS85"` 也有 `NODBCS`（Server Express 1.0 至 2.2 SP1 的 cyadir）。这些数据项被拒绝，与程序中写有 `NODBCS` 时一样。
- 级别 8 至 10：在所有平台上都是 `UDI007`，Windows 也一样。那里没有 `DIALECT`，`DBCS` 的页面给出 `NODBCS`（"Environment: All"），但 `MF` 的默认值 `MF"9"` 或 `MF"10"` 设置 `DBCS"3"`（System Reference Volume 2，B2433-90046；Object COBOL 4.1 的 cyadir）。级别 8 的依据是级别 9 和 10 的页面，因为 `MF"8"` 也大于 7。
- Windows 上的级别 11（Net Express 3.0 和 3.1）：`UDI007`，因为那里的默认值是 `NODIALECT`，而且所有默认值都与 Object COBOL 4.0 相同（mcdire）。
- 级别 7 及以前：在所有平台上，策略的任何级别都拒绝。按这些页面，`MF"7"` 设置 `DBCS"2"`，更低的值不设置 `DBCS`，所以 `DBCS"3"` 是错的。
- 级别 11 而没有 `platform`：拒绝，并提示写上 `DBCS"3"`，因为它在两个平台上都不是默认值。
- 在 2.1 至 4.0（`MF:VC-2.1` 至 `MF:VC-4.0`，以及 `MF:LEVEL-16` 至 `MF:LEVEL-19`）中，`DBCS` 的页面在所有平台上都给出 `NODBCS`，所以 `UDI007` 在 Windows 上也适用。
- 程序中有 `NODBCS` 时不涉及这个点，这些数据项被拒绝，因为没有页面说明此时它们是什么。
- `SAA`、不带值或值大于 1 的 `VSC2` 和 `MF"7"` 设置 `DBCS"2"`；`COBOL370`、`MF"8"` 及以上、`XOPEN`，以及从级别 12 起的 `ENTCOBOL`、`OS390` 和 `MVS` 设置 `DBCS"3"`（HRCDRHCDIR2I、HRCDRHCDIR76、HRCDRHCDIR9D、HRCDRHCDIR91、HRCDRHCDIR8Y）。级别 8 及以前，`VSC2"2"` 设置 `DBCS"1"`（Microsoft COBOL 4.5 和 5.0 的帮助），此时 `PIC G` 和 `PIC N` 被拒绝。以最后一个指令为准。

字符和空格：

- 字符采用源程序的代码页，由 `--encoding` 给出，即 Shift_JIS 或 EUC-JP；没有它则这些数据项被拒绝。
- 固定格式和可变格式的列按该代码页的字节计数，所以 EUC 的半角片假名占两列（FLAGEUC 的消息 1092，HRCDRHCDIRCH；HRLHLHINTR01U999）；IBM 和 GC 也一样（[input.md](../../using/input/README.md#源程序的编码)）。
- 在 `DBSPACE`（`MF"7"` 以上的默认值；[级别 8 和 9 的产品](option-effects.md#各产品的-dbspace)）下，DBCS 空格在 Shift JIS 中为 X'8140'，在 EUC 中为 X'A1A1'（HRLHLHEDBC0N）；在 `NODBSPACE` 下为 x"2020"（HRCDRHCDIR2J）。
- `DBSPACE"MIXED"` 从 2.3 Update 1 起被接受；`MF:VC-2.3` 及以前拒绝，因为 2.3 的页面没有 MIXED（ED23 的 HRCDRHCDIR2J）。它是 `DBSPACE` 的一种形式，所以 DBCS 空格和填充与 `DBSPACE` 相同；它自己的规则只针对与 `SPACE` 的比较（HRCDRHCDIR2J）。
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
- 把 DBCS 数据项 `MOVE` 到更长的字母数字项，只在 `NODBSPACE` 下执行，用 x"20" 填充（[证据](../../evidence/micro-focus.md#mf-dbcs-strictness)）：
  - `NODBSPACE` 时 DBCS 空格是两个单字节空格 x"2020"（HRCDRHCDIR2J），因此 HRLHLHDBCS16 的 DBCS 空格与 Mixed Data Items 的单字节空格是相同的字节。
  - `DBSPACE`（`MF"7"` 以上以及级别 9 的产品的默认值）时拒绝：各页面互相矛盾（HRLHLHDBCS16 为 DBCS 空格，Mixed Data Items 为单字节空格，一般 `MOVE` 页面不允许这种 `MOVE`），消息列出这些页面。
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
- DBCS 数据项的 `LENGTH` 按字符计数，因为 "the length of the data item for all purposes is the number of" 其 `G` 和 `B`（Net Express 5.1 WP1 的 lhdbcs01.htm，HRLHLHDBCS01S010）；AMC 白皮书 074（MFWPV3-2402-00MFB）也按字符计算这类数据项。`BYTE-LENGTH` 给出 DBCS 数据项和字面量的字节数（HRLHLHDBCS01S014）。测试 `lengths`；查找记录见[证据](../../evidence/README.md#length-nchar-t0443)。
  - DBCS 字面量的 `LENGTH` 是点 `UNC020`，默认拒绝：`LENGTH` 的 Returned Values 只提到 "alphanumeric literal" 和 "national literal"（HRLHLHPDF70O）。`unguaranteed` 按字符计数（[unspecified-behaviour.md](../../unspecified-behaviour.md)）。测试 `dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`。
  - COBOL 3.2（`MF:COBOL-3.2`）在此拒绝 DBCS 数据项或字面量："For MF only: It must not be DBCS"（Language Reference，Issue 14，language-reference-48.htm）。测试 `length_dbcs_refused_mf32_language_reference_48`。
  - IBM 的 `LENGTH` 不接受 DBCS 数据项（其 6.4 Language Reference 第 583 页）。
  - Java 拒绝 DBCS 数据项；字面量只在 `unguaranteed` 下以折叠好的数到达 Java。测试 `dbcs_length_unc020_hrlhlhpdf70o`（cobaltite-java）。
- 其他函数不接受 DBCS 字面量，因为其页面没有说明它们按一个字节还是两个字节取字符，而 `REVERSE` 和 `UPPER-CASE` 必须知道这一点（测试见 `micro_focus_dbcs.rs`）。

指令 `NCHAR"2"`（以及不带值的 `NCHAR` 和 `JAPANESE`）被接受。从字母数字数据项到 NCHAR 数据项的 `MOVE` 也会执行：只有遇到空格以外的单字节字符时才使程序停止，因为任何版本的手册都没有“对应的双字节字符”对照表（[evidence.md](../../evidence/README.md)）。

- 由 `N` 组成的图形（也可带 `B`、`/` 或 `0`，即 NCHAR-EDITED，不带 `USAGE`），以及带这种图形的 `USAGE NCHAR` 或 `JAPANESE`，构成 NCHAR 类数据项，每个字符 2 个字节，采用源程序的代码页（Shift JIS 或 EUC）；`SYNCHRONIZED` 被忽略，`BLANK WHEN ZERO` 被拒绝（HRCDRHCDIR4J、HRCDRHCDIR8V、HRLHLHEDBC0O）。没有该指令时 `USAGE NCHAR` 被拒绝，因为这些扩展由该指令开启（HRLHLHEDBC01）。
- “NCHAR 和 DBCS 是互斥的指令”（HRCDRHCDIR4J）：与 `NCHAR` 一起给出的 `DBCS` 无论顺序如何都被拒绝（`NODBCS` 不算），`PIC G` 和 G 字面量也被拒绝。默认的 `LANGLEVEL"24"` 立即设置的 `DBCS"3"`（HRCDRHCDIR4E）不是程序给出的 `DBCS`，因此单独的 `NCHAR"2"` 在 Windows 上也能执行。
- `NCHAR"2"` 设置 `DBSPACE`，因此 DBCS 空格在 Shift JIS 中为 X"8140"，在 EUC 中为 X"A1A1"（HRCDRHCDIR2J、HRLHLHEDBC0N）；其后的 `NODBSPACE` 按指令顺序重新设为 x"2020"。
- 代码集是区域设置（locale）的代码集。在 UTF-8 区域设置下，DBCS 空格输出为单字节空格（Rocket 白皮书 MFWPV3-2402-00MFB，第 4 页），没有页面说明此时 NCHAR 类是什么：Shift JIS 和 EUC 以外的编码被拒绝。
- 执行：没有 `VALUE` 的数据项为单字节空格（lhedbc01.htm “Spaces”）；`VALUE` 中的 N 字面量和 `SPACE`（HRLHLHEDBC0P）；`SPACE` 和不带 `REPLACING` 的 `INITIALIZE`，给出 DBCS 空格（Net Express 5.1 WP1 的 lhedbc01.htm）。
- `INITIALIZE ... REPLACING NCHAR` 或 `JAPANESE` 初始化 NCHAR 类别的数据项，且只初始化它们，与 `MOVE` 相同：N 字面量或 `SPACE` 以 DBCS 空格填充，字母数字字面量或数据项按下表转换。两者同时给出，或与 `DBCS`、`NATIONAL` 一起给出，按该页的语法规则是错误（HRLHLHEDBC0W；COBOL 3.2 的 additional-topics-49.htm）；`NATIONAL-EDITED` 可以同时给出，它不指 NCHAR 数据项。`BY` 后的 `ZERO`、`QUOTE`、`HIGH-VALUE` 和数字与 `MOVE` 一样被拒绝；没有指令 `NCHAR`（它开启该扩展，HRLHLHEDBC01）时两个类别都被拒绝。测试 `nchar2_initialize_replacing_nchar_hrlhlhedbc0w`。
- 类测试 `JAPANESE` 以及 `INITIALIZE` 的类别 `NCHAR` 和 `JAPANESE` 从级别 10（`MF:LEVEL-10`）起是语法：COBOL 3.2 的 Additional Topics 中的 NCHAR 一章有它们（additional-topics-49.htm，HP 为 MPE/iX 5.0 印行的版本），Net Express 5.0（lhedbc0u.htm、lhedbc0w.htm）和 Enterprise Developer 2.1（HRLHLHEDBC0U、HRLHLHEDBC0W）也有。`DBCS` 和 `KANJI` 仍从级别 19 起。测试 `nchar_extension_of_cobol_3_2_additional_topics_49`。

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
- NCHAR 数据项的 `FUNCTION LENGTH` 在所有级别都按字符计数，`PIC N(3)` 或 `PIC NBN` 为 3：每个 `N`、`B`、`/` 或 `0` 是 "one 2-byte character position"，而 "except where otherwise stated, the length of the data item for all purposes is the number of" 它们（Net Express 5.1 WP1 的 lhedbc01.htm；HRLHLHEDBC01；COBOL 3.2 additional-topics-45）；AMC 白皮书 074 也按字符计算这类数据项。`BYTE-LENGTH` 给出字节数。测试 `nchar_item_length_characters_lhedbc01_white_paper_074`。
- 比较按字节进行，两个 NCHAR 操作数中较短的用 DBCS 空格填充；长度不同的组数据项被拒绝，因为页面只对 DBCS 操作数填充（HRLHLHEDBC0T）。`STRING`、`UNSTRING` 和 `INSPECT` 拒绝混合操作数（HRLHLHEDBC0X、HRLHLHEDBC10、HRLHLHEDBC11）。

在 `NCHAR` 下，只含 DBCS 字符的带引号字面量到级别 15（Visual COBOL 之前的产品）为止是 NCHAR 字面量，从 Visual COBOL 2.1（级别 16）起是字母数字的。白皮书称旧的解释是“在 Visual COBOL 中修正的缺陷”；Cobaltite 在凡是可以写 NCHAR 字面量的地方按级别依照它。

- 来源：AMC 白皮书《Visual COBOL アプリケーション互換性ガイド》（2025-12）第 6.1 节第 2 项，位于 `reference/micro-focus/other-books/t0424/`。它的示例是 `A-WK PIC X(08)`，先 `MOVE "あいう" TO A-WK`，再 `IF A-WK = "あいう"`：在 Visual COBOL 中为真（字面量用单字节空格填充），在旧产品中为假（用 DBCS 空格填充）。
- 到级别 15：作为 NCHAR 数据项的 `VALUE`，用 DBCS 空格填充，不能比数据项长（MF COBOL 3.2、Server Express 4.0 SP2、Net Express 5.0 与 5.1 WP1 的 “NCHAR Literals”）；与 NCHAR 数据项比较（HRLHLHEDBC0T）；传送给 `JUSTIFIED` 的 NCHAR 数据项（HRLHLHEDBC0Y S2）；带它的 `ALL` 就是带 NCHAR 字面量的 `ALL`。
- 到级别 15 仍拒绝：与字母数字数据项比较，和 `N"..."` 一样。白皮书只给出 DBCS 填充的一个例子，不是规则，而 HRLHLHEDBC0T 只对 DBCS 操作数填充。
- 到级别 15，只有当关系条件的某个操作数就是这种字面量时，拒绝信息才提到白皮书；只有 `N"..."` 时不提。例如 `A-WK = N"あいう" OR "日本"` 中第一个关系被拒绝，不带此说明。测试 `nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2`。
- 从 2.1 起 `FUNCTION LENGTH` 给出其字节数，Shift JIS 下 `"日本"` 为 4，与字母数字字面量相同（HRLHLHPDF70O）。不用 `NCHAR` 时它在所有级别都是混合字面量，"of category alphanumeric"（lhedbc01.htm），按字节计，`"あいうえお"` 为 10，与 AMC 白皮书 074 相同。测试 `nchar2_quoted_dbcs_literal_length_white_paper_6_1_2`。
  - 到级别 15 在 `NCHAR` 下它是 NCHAR 字面量，没有页面说明其 `LENGTH`：与 `N"..."` 一样是点 `UNC020`，默认拒绝。NCHAR 一章说 "All DBCS literals can be used wherever nonnumeric literals can be used, subject to rules and exceptions given in the appropriate places in this chapter"（Net Express 5.1 WP1 lhedbc01.htm，"Category of NCHAR Literals"），但 `LENGTH` 的 Returned Values 只提到 "alphanumeric literal" 和 "national literal"（同书 lhpdf70o.htm；2.1 起的 HRLHLHPDF70O 措辞相同）。测试 `dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`。
  - `BYTE-LENGTH` 从级别 21 起才有（GUID-60E2DD1E），此时该字面量是字母数字的，同样为 4；更低级别作为该级别没有的函数被拒绝。
- `"日" & "本"` 这样的连接表达式在任何级别都不是 NCHAR 字面量，其中带引号的部分也不是：与字母数字数据项比较时照常执行（lhedbc01.htm "NCHAR Literals"；HRLHLHCLANU014F006）。测试 `nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2`。
- 到级别 15 也拒绝：在 `STRING`、`UNSTRING` 和 `INSPECT` 中与字母数字操作数混用，因为只要有一个是 NCHAR，所有操作数都是（HRLHLHEDBC0X、HRLHLHEDBC10、HRLHLHEDBC11）；从 2.1 起可以执行。
- 传送给字母数字数据项时保持字节不变，用单字节空格填充，所有级别相同（HRLHLHEDBC0Y G2）。作为所属数据项不是 NCHAR 类的级别 88 的值，所有级别下都是字母数字的（Net Express 5.1 WP1 lhedbc0s.htm “Condition-name”；2.3 Update 2 的日文版 HRLHLHEDBC01）。
- 从级别 16 起：是字母数字的，因此作为 NCHAR 数据项的 `VALUE`、与 NCHAR 数据项比较、作为传送给 `JUSTIFIED` NCHAR 数据项的发送项都被拒绝。同一节第 1 项给出了这种情况：`PIC G(10) VALUE "あいう"` 此时带的是字母数字字面量，与数据项的类不符。2.1 到 2.3 Update 2 的日文版 HRLHLHEDBC01 仍称它为 NCHAR 字面量（“NCHAR 定数”，s012、s013），较晚的白皮书纠正了这一点。从 3.0 起 DBCS 章也这样说（HRLHLHEDBC01S010、HRLHLHDBCS01S015）。
- 没有 `NCHAR` 时，以及有 `DBCS` 时，所有级别下都是字母数字的（HRLHLHDBCS01S015、HRCDRHCDIR4J）。
- 其他地方，例如作为字母数字数据项的 `VALUE`，两种解释下字节相同。
- 测试：`crates/cobaltite-interp/tests/micro_focus_dbcs.rs` 中的 `nchar2_quoted_dbcs_literal_white_paper_6_1_2` 和 `nchar2_value_by_version_hrlhlhedbc01_s012`。

到级别 18 为止（Enterprise Developer 与 Visual COBOL 2.3 Update 2，以及更早的产品），NCHAR 数据项的 `VALUE` 还可以是 `ZERO`、`HIGH-VALUE`、`LOW-VALUE`、`QUOTE`。从 3.0 起，以及不带版本的 `MF`，它们被拒绝（见下）。

- 页面：Enterprise Developer 2.1 到 2.3 Update 2 与 Visual COBOL 2.3 Update 2 的日文版 HRLHLHEDBC01，“表意定数”（s015）、“表意定数の値”（s016）和 `VALUE` 子句（s030）；MF COBOL 3.2、Server Express 4.0 SP2、Net Express 5.0 与 5.1 WP1 的 “NCHAR Literals”。白皮书没有提到它们。
- 值：`ZERO` X"824F"（EUC 为 X"A3B0"），`HIGH-VALUE` X"FFFF"，`LOW-VALUE` X"0000"，`QUOTE` X"818D"（EUC 为 X"A1ED"）。
- 手册在 2.1 处不一致。英文版 Enterprise Developer 2.1 已把 HRLHLHEDBC01S010 “Literals” 移到 DBCS 章（HRLHLHDBCS01）之下，只作交叉引用，没有定义 NCHAR 字面量。到级别 18 为止依照日文 2.x 页面的明文，更早的英文手册与之一致。
- 这些级别下仍拒绝：带 `APOST` 的 `QUOTE`，以及有 `PROGRAM COLLATING SEQUENCE` 时的 `HIGH-VALUE`、`LOW-VALUE`，表中没有给出它们的值；带字母数字字面量的 `ALL`；符号字符。
- 所有级别下，由于 s012 按形式（带引号的字符串）定义 NCHAR 字面量，十六进制字面量、连接表达式（HRLHLHCLANU014F006）和常量名（GUID-286A88B5）无论字节如何都被拒绝。
- 测试：`crates/cobaltite-interp/tests/micro_focus_dbcs.rs` 中的 `nchar2_value_by_version_hrlhlhedbc01_s012`。

仍被拒绝的，各附上未作规定的页面：

- 从 Visual COBOL 2.1（级别 16）起：`VALUE` 中只含 DBCS 字符的带引号字面量（见上）。从 3.0 起以及不带版本的 `MF`：`VALUE` 中的 `ZERO`、`HIGH-VALUE`、`LOW-VALUE` 或 `QUOTE`；所有版本下 `MOVE` 中的这些表意常量。3.0 起的 Visual COBOL 与 Enterprise Developer 把 NCHAR 章的字面量交给 DBCS 章（HRLHLHEDBC01S010），那里带引号的字面量是字母数字的（HRLHLHDBCS01S015），只有 `SPACE` 是 DBCS 字面量（HRLHLHDBCS01U777）。表意常量只在只能用 NCHAR 字面量的地方才是 NCHAR 字面量（s015），而向 NCHAR 数据项的 `MOVE` 也接受字母数字的发送项（HRLHLHEDBC0Y G1）。`VALUE` 中的字母数字字面量是错误（HRLHLHEDBC0P）。
- `IS JAPANESE`：没有页面说明哪些字节对是有效的双字节字符，而且 Net Express 5.1 WP1 把全为空格的数据项算在内，Visual COBOL 则不算（lhedbc0u.htm、HRLHLHEDBC0U）。
- `ACCEPT` 格式 1，它不转换，但没有页面说明较短的行用什么填充（HRLHLHEDBC0V）；屏幕上的 `ACCEPT`，它用同一张缺失的表转换单字节字符（HRLHLHEDBC0V 格式 4 和 5），包括作为一个字段输入的、含有 NCHAR 数据项的组（块模式、`MS`）。
- `INITIALIZE ... REPLACING DBCS`、`NATIONAL` 或 `NATIONAL-EDITED`，因为 NCHAR 数据项属于 NCHAR 类别（HRLHLHEDBC0W）。
- `NCHAR"1"`，除空格的扩展外没有页面描述它的规则（HRCDRHCDIR4J）。

含有 `USAGE NCHAR` 或 `JAPANESE` 数据项的记录在没有该指令时也能布局，图形中每个 `N`、`B`、`/` 和 `0` 占 2 个字节（Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的 HRLHLHEDBC0N、HRLHLHEDBC0O），可以整体移动和写出。

“对应的双字节字符”对照表查过的手册：Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的日文手册、Net Express 3.0 到 4.0、Server Express 1.0 到 5.0，以及 Object COBOL 4.1，2026-12 又查了一次（[evidence.md](../../evidence/README.md)）。

`DISPLAY` 显示 IBM 的带符号数字时，与 `DISPSIGN(COMPAT)`（其编译器的默认值）相同：没有小数点，符号在最后一位数字中，因此 `-12.2` 显示为 `12K`。正数只有在是区位十进制时才有这样的字母（`12B`）。这里区位十进制数总是带有该字母；而在大型机上，向其所属组项移入无符号数字之后则不带。为便于阅读，可在规则文件的 `[run]` 下设置 `display-numbers = "readable"`。这是 GnuCOBOL 的做法。使用 `-std=ibm`（`--rules GC,GC+IBM`）时显示为 `122-`。

规则 `run.byte-order` 规定 IBM 的 `COMP-5`、指针和索引的字节顺序：`big-endian`，最高字节在前，或 `little-endian`，最低字节在前。IBM 为 `big-endian`，其 Language Reference 对所有二进制数据都是这样说的；cobc 3.2 为 `little-endian`，使用 `-std=ibm` 时也是如此，与 Intel 上相同。对 Micro Focus，手册将其留给系统决定，这里取 `little-endian`，即 Windows 的情况。`BINARY` 和 `COMP` 总是 `big-endian`。

`BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` 等与 2、4、9 和 18 位的 `COMP-5` 数据项相同，对 cobc 3.2 也是如此。如果 `ADD` 或 `SUBTRACT` 给这类无符号数据项或 `COMP-5` 数据项一个小于零的数，cobc 保留其位模式，因此 -1 在一个字节中为 255。`cobaltite run` 则去掉符号，与 cobc 对 `COMPUTE` 和 `MOVE` 的做法相同。

按 GnuCOBOL 的规则，`SYNCHRONIZED` 在没有 `VALUE` 的数据之后留出的空闲字节，与这些数据一样填充：填空格或 `0`。在组项的表中，cobc 3.2 对第一个元素中的少数这类字节填充方式不同，这一点不予遵循。

使用 `-std=ibm` 和 `-std=mf` 时，cobc 不会将 `BINARY` 和 `COMP` 中的数字截断为 `PICTURE` 的位数：它们可以容纳其字节所能放下的任何数，与 `COMP-5` 一样。这是 `[run]` 下的规则 `binary = "bytes"`。上文关于 `COMP-5` 的 `ADD` 和 `SUBTRACT` 的说明同样适用于它们。

程序也可以按 cobc 3.2 的 `-std=mf` 方式执行，即 `--rules GC,GC+MF`。此时所有没有 `VALUE` 的数据开始时都是空格，包括任何 `USAGE` 的数字和索引。只有带 `SIGN SEPARATE` 的数据项为零，`EXTERNAL` 数据和文件记录为 `LOW-VALUES`。Micro Focus 本身则把这些记录也用 `DEFAULTBYTE` 的字节填充，`--dialect MF` 也是如此。重定义另一数据项且带 `SIGN SEPARATE` 的 01 层或 77 层数据项，在 cobc 3.2 中一开始就为零，即使另一数据项有 `VALUE`。这被视为错误，不予遵循。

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

对 Micro Focus，同样按 `syntax` 中 `MFLEVEL` 的级别（`syntax = "MF:LEVEL-21"`）处理，函数取自其 Language Reference（`crates/cobaltite-rules/src/intrinsics.rs` 中的 `OF_MF`）。级别和 IBM 的版本一样：`--dialect` 带版本时取它的（例如 `--dialect MF:LEVEL-12`，有 `--rules` 时也一样），否则取 `syntax` 的；源程序中的选项也用它（`FLAGCD`）。一个级别具有其所有产品的函数。任何级别都没有的名称，例如 `CONCATENATE`，与 IBM 一样被拒绝。

各级别有的函数：

- Net Express 3.0、3.1 和 4.0、Server Express 2.0，以及 Visual COBOL 和 Enterprise Developer 3.0 和 4.0（级别 11 到 19）有相同的 56 个函数（`lrpdf7.htm`、`HRLHLHPDF795`）。
- 2.2 Update 2 和 2.3（级别 18）增加了 `ULENGTH`、`UPOS`、`USUBSTR`、`USUPPLEMENTARY`、`UVALID` 和 `UWIDTH`，参数为 UTF-8 文本的字母或字母数字数据（ED22U2 的 ULENGTH，GUID-B1074B5A；ED21、ED22 和 ED22U1 的该页为 404）。它们的表 HRLHLHPDF795 没有列出这些函数，但页面存在，所以 3.0 到 5.0（19、20）也有；6.0 增加了国家字符和 UTF-8 参数（GUID-60E2DD1E）。它们作为尚未执行的函数被拒绝，并给出该页码（[evidence.md](../../evidence/micro-focus.md#mf-pic-u)）；级别 18 以下则作为该级别没有的函数被拒绝。
- 6.0（21）增加了 `BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`HEX-OF`、`HEX-TO-CHAR`、`NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F` 和 `TRIM`。
- 同一级别的 7.0 增加了 `TEST-DATE-YYYYMMDD` 和 `TEST-DAY-YYYYDDD`。
- 8.0（22）增加了 `COMBINED-DATETIME`、五个 `FORMATTED-` 函数、`INTEGER-OF-FORMATTED-DATE`、`SECONDS-FROM-FORMATTED-TIME`、`SECONDS-PAST-MIDNIGHT`、`TEST-FORMATTED-DATETIME` 和 `UUID4`。
- 9.0 增加了 `CONTENT-OF`，10.0 和 11.0 的手册没有它，12.0 的又有。
- Visual COBOL 和 Enterprise Developer 2.1 到 2.3（级别 16 到 18）也有这 56 个（amc.rocketsoftware.co.jp 上 ED21、ED22、ED22U1、ED22U2 和 ED23 的 HRLHLHPDF795），Net Express 5.0、5.0 WS3 和 5.1 WS1 以及 Server Express 5.1（级别 12；其目录 `lhtocc.htm` 和 `lrtocc.htm` 中的“... Function”条目）也一样。
- Visual COBOL 12.0 属于级别 24（其 Directives 中 `LANGLEVEL` 的“11.0 or later”），它的 87 个函数（“Definitions of Functions”下的“The ... Function”主题）就是 8.0 的那些，`CONTENT-OF` 也在其中。
- Net Express 6.0（14）及以后各版本都有 `BOOLEAN-OF-INTEGER` 和 `INTEGER-OF-BOOLEAN`（REUZE Developer 6.0d 的 `lhpdf910` 和 `lhpdf911`，HRLHLHPDF910、HRLHLHPDF911），它们有单独的页面，但不在表中。两者都执行；布尔值可以用在哪里，见[位数据项](README.md)的说明。
- 级别 13 到 15（Net Express 5.1 WS2 到 6.0 SP1、Visual COBOL R1，HRCDRHCDIR4E）有级别 12 和 16 的 56 个函数，没有级别 18 及以后的函数。`TRIM` 在这些级别作为该级别没有的函数被拒绝。
  - 没有手册说明级别 13 是否有那两个布尔函数，因此在该级别以此为由拒绝。
  - 依据：[evidence.md](../../evidence/micro-focus.md#mf-functions-13-15)。
- Object COBOL 4.1（级别 10，它的默认值）有这 56 个中的 53 个，只缺 `YEAR-TO-YYYY`、`DATE-TO-YYYYMMDD` 和 `DAY-TO-YYYYDDD`（`lrpdf7.htm` 的 11.9 节）。级别 10 有 Object COBOL 4.1 的 53 个，因为一个级别具有其所有产品的函数。
- 级别 9（COBOL 3.1、COBOL Workbench 3.1）也有 1989 年 Addendum 的 42 个；其余 11 个在级别 9 被拒绝（见下文）。
- 级别 7 和 8 有 1989 年 Addendum 的 42 个函数，其余 11 个被拒绝：Microsoft COBOL 4.5（级别 7，“MF(7)”）完全支持它们（其第一张磁盘的 README.DOC，“Intrinsic Functions”）；Microsoft COBOL 5.0 的帮助默认 `MF "8"`（cobol2.hlp 的主题 MF），列出的正是这 42 个（cobol1.hlp 的主题“Intrinsic Functions”）。
- 级别 7 以下没有函数：`FUNCTION` 是“when using MF(7)”时的新保留字（4.5 的 CBL-CMPT.DOC；`lrares.htm`）。

级别 9 为什么也有这 42 个（它自己的手册没有找到）：

- HP 为 MPE/iX 5.0 重印的 Micro Focus COBOL Language Reference（“Copyright (c) 1978-1994 Micro Focus”，3kranger.com 上的 BB243390047.15064，`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-*.htm`）是级别 10 的书：它列出 MF(10)，即“additional features in Micro Focus COBOL Version 3.2”（第 81 页），有 V3.2 随 MF(10) 加入的 `TYPEDEF`（第 33 页；COBOL 4.0.5 的变更说明），也有 V3.1 加入的 DBCS 和 NCHAR 数据项。
- 它的内部函数正是这 42 个，没有别的（第 47 到 49 页）；一个级别不会有同一产品线中更晚的产品所没有的函数，所以其余 11 个在级别 9 被拒绝。

找到这本书之前的查找记录：[evidence.md](../../evidence/micro-focus.md#mf-functions-level-9)。

其他方言同样只认其手册中的函数（`crates/cobaltite-rules/src/intrinsics.rs` 中的 `functions_of`），按 `syntax` 中的方言名称，对 ISO 还按其版本；别的名称被拒绝：方言有用户函数的（ISO 2002 起、GnuCOBOL），作为用户函数拒绝，否则作为该方言没有的函数拒绝。

COBOL 85 的 1989 年修正（ISO 1989:1985/Amd 1）的 42 个函数，就是 COBOL 2002 最终委员会草案的 76 个（`iso/iso-iec-fcd-1989-2001.pdf` 的 15.6 到 15.81）减去其附录 D 第 77 项列为新增的 34 个；COBOL 85 本身没有函数（FIPS PUB 21-2）。各方言如下：

| 方言 | 函数 | 来源 |
| --- | --- | --- |
| `ISO:1985` | 这 42 个 | 这份修正，语法把它当作 COBOL 85 的一部分：ANSI X3.23a-1989，即 FIPS PUB 21-3（`iso/fips-21-3-ansi-x3.23a-1989.pdf`），2.5 到 2.46 节（表 1，A-30 到 A-32 页），与 2001 年 Final Committee Draft 的 Annex D 给出的 42 个相同；拒绝时指明 FIPS PUB 21-3。测试：`iso_1985_functions_are_the_42_of_x3_23a_1989_sections_2_5_to_2_46_fips_21_3` |
| `ISO:2002` | 76 个：这 42 个和附录 D 第 77 项的 34 个 | 2001 年的最终委员会草案，第 15 章 |
| `ISO:2014` | 87 个：以上加 11 个，其中有 `TRIM` | 2009 年的委员会草案 1.2，第 15 章和附录 D.2 第 4 项（第 855 页）；2010 年最终委员会草案 1.0（SC22 N4561）第 15 章也是这 87 个（15.7 到 15.93），拒绝时指明它。测试：`iso_2014_functions_are_the_87_of_n4561_clause_15` |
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

为找標準仕様編和函数名的查找记录：[evidence.md](../../evidence/README.md#hitachi-functions)。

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

含非 ASCII 字符的货币字符串，例如 `"€" WITH PICTURE SYMBOL "Q"`，对 Micro Focus 按它在源程序编码中的字节编辑，`run`、编译后的程序和 Java 都是如此（HRLHLHPDF205；关于 `JSON GENERATE` 的教程，abk1742952287635）。对这种数据项执行 `JSON GENERATE` 或 `XML GENERATE` 会终止运行，与所有非 ASCII 字符相同（[UXJ025](../../unspecified-behaviour.md#已登记的点)）。对 IBM 则被拒绝。

- **占多个字节的字符**，例如 UTF-8 中的欧元符号：它给数据项的大小加上 "the number of characters"（HRLHLHPDF40G），页面没有说明这是不是字节数。它的值可以用于 `MOVE`、`DISPLAY`、比较和算术运算。凡是需要长度的地方，都在运行之前被拒绝，除非把 [UDT066](../../unspecified-behaviour.md#已登记的点) 设为 `unguaranteed`，即按字节计算：`LENGTH OF`、组中位于其后的数据项、`REDEFINES`、表、文件的记录、其所在组的 `MOVE`。`cobaltite layout` 和图按字节计算，并把该长度标为假定。
- **没有 `PICTURE SYMBOL` 时**，占多个字节的符号被拒绝（[UDT067](../../unspecified-behaviour.md#已登记的点)）；只占一个字节的，例如 windows-1252 中的欧元符号，同时也是图像中的符号。带有这种多字节符号的数据项长度未知，`cobaltite check` 会说明原因。
- 同样被拒绝的：这样的字符串与 `CHARSET"EBCDIC"` 或 `RUNTIME-ENCODING` 一起使用，以及用于 `USAGE NATIONAL` 的数据项。

`NUMVAL-F` 和 `TEST-NUMVAL-F` 实参的符号可以放在哪里，由规则 `run.numval-f-sign` 决定。IBM 为 `"before"`，Micro Focus 为 `"before-and-in-exponent"`：它们的页面只把符号画在数之前（SC27-8713-03 第 609 页；GUID-5166B535 和 GUID-65449310），因此 `1.5-` 和 `12CR` 在那里不是数，`TEST-NUMVAL-F` 给出符号的位置。Micro Focus 的语法图没有绕过指数符号的路径：`1.5E+3` 是数，`1.5E3` 不是，指数前超过 16 位的也不是（[应该修改什么](../../using/strings-functions.md)）。GnuCOBOL 为 `"before-or-after"`，用 cobc 3.2 实测（`PROBE63`，`-std=default`、`ibm` 和 `mf`）：没有指数时，符号可以在数之后，也可以是 `CR` 或 `DB`，与 `NUMVAL` 相同。COBOL 85 标准没有 `NUMVAL-F`；`ISO1985` 与 IBM 一样为 `"before"`。

对 GnuCOBOL，整数指数的乘方保留全部数字，其他的有 96 位，`2 ** 3 ** 2` 为 2 ** 9。对 IBM 则为 8 ** 2，带小数的指数使整个表达式以浮点计算，结果为最接近精确值的数。否则，按 Programming Guide 所述，结果在截去某些位之前保留全部数字。指数中含有除法或 `**` 时，在 IBM 下会被拒绝。如果没有结果，例如 `0 ** 0` 或 `(-3) ** 0.5`，会产生长度溢出错误；没有 `ON SIZE ERROR` 时，按 IBM 的手册所述继续执行，但不输出其消息，与 cobc 3.2 相同。条件中出现这种情况时，对 GnuCOBOL 会使程序终止。如果两者都是字面量，cobc 3.2 将 `3 ** -1` 计算为 9，这一点不予遵循。

移动到数字的编辑型数字，是被编辑之前的那个数。它必须符合其 PICTURE 的格式，否则程序出错终止，而 cobc 3.2 会取其中找到的数字。cobc 3.2 还会丢掉 `DB` 的符号，这一点不予遵循。

对带符号数字使用 `INSPECT` 时只看其数字，符号保持不变。数字只能被其他数字替换。在 `INSPECT` 的短语中，带符号数字对 GnuCOBOL 会被拒绝，因为 GnuCOBOL 按其存储的字节查找。

带字面量的 `STOP` 显示该字面量，并等待标准输入的一行。到达标准输入末尾时，程序立即继续，与 cobc 3.2 相同；当[输入描述](../../using/input/README.md)中没有 `accept = "standard-input"` 时也是如此。

`EXTERNAL` 文件对所有拥有它的程序都是同一个。每个程序设置自己的 `FILE STATUS`，并执行自己的说明性过程。在 cobc 3.2 中，`CANCEL` 会关闭这类文件，`INITIAL` 程序结束时也会；按 IBM 的手册，它只关闭其他文件。IBM 的手册还要求各描述一致，且 `RELATIVE KEY` 为 `EXTERNAL`。cobc 不检查这一点，而采用第一个程序的描述，包括其 `DEPENDING ON` 的数据项，但不包括其 `RELATIVE KEY`；这种情况会被拒绝。如果某程序用 `ADVANCING` 写这样的文件，那么所有程序都按行写。对 IBM，此时没有 `ADVANCING` 的程序不能写该文件，因为不知道会发生什么。

对于索引文件和相对文件，cobc 3.2 的某些行为被视为错误，不予遵循：相对文件的顺序 `DELETE` 或 `REWRITE` 依据 `RELATIVE KEY`，而不是依据读到的记录；`REWRITE` 会生成不存在的相对记录；文件有备用键时，顺序 `REWRITE` 以 22 失败；`GIVING` 将所有记录写到 `ACCESS DYNAMIC` 的相对文件中的同一个编号。也不遵循以下两点：索引文件的顺序 `REWRITE` 可以改变主键（这里 `FILE STATUS` 为 21）；在 `ACCESS DYNAMIC` 的相对文件中，对另一条记录的 `WRITE`、`REWRITE` 和 `DELETE` 会改变 `READ NEXT` 读到的内容。

`READ PREVIOUS` 可用于 GnuCOBOL 的索引文件，适用于每个键以及重复键，在 `START` 之后、在文件两端，以及与 `READ NEXT` 交替使用时，其行为都与 cobc 3.2 相同。对相对文件它会被拒绝，因为 cobc 3.2 在那里会读到错误的记录。Micro Focus 参见 [Micro Focus 的 READ PREVIOUS](execution.md#micro-focus-的-read-previous)。

锁的作用只有另一个打开了同一文件的程序才能看到。`cobaltite run` 不排斥其他程序，也不注意它们的锁：`LOCK MODE`、`SHARING`、`RETRY`、与锁有关的短语以及 `UNLOCK` 对 GnuCOBOL 会被接受，但不起作用。在单个程序内，cobc 3.2 也不显示任何效果。`ALLOWING`、`MASS-UPDATE` 和 `FOR LOCK` 会被拒绝，其他方言的锁也会被拒绝。Micro Focus 见 [Micro Focus 的 LOCK MODE 和 SHARING](execution.md#micro-focus-的-lock-mode-和-sharing)。

`EXCEPTION-STATUS` 和 `EXCEPTION-FILE` 给出最近一次异常，与 cobc 3.2 在不带 `-debug` 时相同。在不知道最近一次异常是哪个的情况下，例如在没有 `ON SIZE ERROR` 而结果被截断之后，或在 `SORT` 之后，查询它会使程序出错终止。`MODULE-DATE`、`MODULE-TIME` 和 `MODULE-FORMATTED-DATE` 为程序启动的时间，与 `WHEN-COMPILED` 相同。以下函数会被拒绝，因为它们依赖于程序以外的东西：`EXCEPTION-STATEMENT` 和 `EXCEPTION-LOCATION` 依赖于 cobc 的选项，`MODULE-PATH` 和 `MODULE-SOURCE` 依赖于计算机，`LOCALE-…` 依赖于其区域设置。

在报表方面两者差别很大。Enterprise COBOL 本身没有报表，只有一个可选的预编译器，而我们手头没有。因此对 IBM，报表按 COBOL 85 的规则处理，页与页之间为换页符。对 GnuCOBOL，打印出的文件与 cobc 3.2 的相同：页以空行结束，在大多数情况下比 `PAGE LIMIT` 所说的少一行，并且只在 `GENERATE` 开始时检查页是否已满。凡 cobc 打印出不合理内容之处，程序都会被拒绝：没有 `PAGE LIMIT` 的报表、带行号的 `NEXT GROUP`、带 `LINE PLUS` 的 `PAGE FOOTING`、在 `NEXT PAGE` 上的 `CONTROL HEADING`、有多行或在 `NEXT PAGE` 上的 `REPORT FOOTING`、用于控制组以外的其他组的 `USE BEFORE REPORTING`、对 `PAGE-COUNTER` 的修改，以及 `PROCEDURE DIVISION` 中带 `SUM` 的数据项。

cobc 3.2 的某些行为被视为错误，不予遵循。它不遵循 `UPON` 和 `RESET`，组中有多个总计时，其他总计会加错。多个控制有标题时，它会重复标题，并且从不打印 `CONTROL HEADING FINAL`。在超出页面的 `NEXT GROUP` 或超出 `PAGE FOOTING` 的 `LINE PLUS` 之后，下一页的行位置不对。它在前面没有 `TERMINATE` 的 `INITIATE` 之后继续执行，在没有 `INITIATE` 的 `GENERATE` 或 `TERMINATE` 之后也继续执行，而这里程序会出错终止。

对于带 `LINAGE` 的文件，两者在不带 `ADVANCING` 的 `WRITE` 的作用上不同。对 IBM，它相当于 `AFTER ADVANCING 1`。在 cobc 3.2 中，每条记录单独成为一行，不含末尾的空格。如果行数无效，对 GnuCOBOL `FILE STATUS` 为 57，对 IBM 程序出错终止。

只有一个数字的 `RECORD CONTAINS` 对 IBM 而言规定了所有记录的长度，即使程序描述的记录更短：其余部分为记录区中原有的内容。对 GnuCOBOL，每条记录保持自己的长度，该数字只是最大长度。如果该数字与记录不一致，对 IBM 程序会被拒绝，对 GnuCOBOL 则以记录的长度为准，与 cobc 3.2 相同。cobc 3.2 在打开以不同长度记录描述的空文件时还会给出 `FILE STATUS` 39；这一点不予遵循。

`READ` 得到一条比记录区短的记录后，对 IBM 而言记录区的其余部分是未定义的；对 GnuCOBOL，记录区的其余部分保持原样（`kept`）。

- IBM 的依据：参见 6.4 版 Language Reference 中的 "READ statement notes" 和 "Processing files with variable-length records or multiple record descriptions"，以及 6.4 版 Programming Guide 中的 "VLR"。顺序文件、相对文件和索引文件都是如此。
- 例外是行顺序文件，其余部分为空格（6.4 版 Programming Guide 中的 "Reading records from line-sequential files"），这里对所有编译器都是如此。
- 没有任何 IBM 手册说明这些字节的内容：从 1983 年的 OS/VS COBOL 到 Enterprise COBOL 6.4，凡提到它们的都称其为未定义。检索记录见 [evidence.md](../../evidence/README.md#ibm-rest-of-area)，错误消息也指明了这次检索。
- 使用这些字节的程序继续拒绝：用户作出这一决定（ANSI X3.23-1985 READ 通用规则 13；ISO/IEC FCD 1989:2001 B.2 第 39 项；CD 2009 A.2 第 42 项）。相关的 14 个 NIST 程序中没有一个让这些字节决定 PASS 或 FAIL；其中 12 个继续被拒绝，RL207A 和 RL209A 按下面的 `MOVE` 规则运行（表格见 [evidence.md](../../evidence/README.md#ibm-rest-of-area)）。

这是规则 `rest-of-area = "undefined"`（`crates/cobaltite-ir/src/undefined.rs` 中有这些规则）：

- 当某条语句在这些字节被赋值之前就使用它们时，解释器、Java 和编译后的程序都以同样的错误终止程序：`MOVE`、`DISPLAY`、比较、计算、下标和引用修饰，以及 `WRITE` 和 `REWRITE` 写出的那部分记录。
- 字符到字符的 `MOVE` 不使用它移动的字节：它把这些字节原样放进每个接收项，未定义的字节在那里仍是未定义的。只有之后使用它们才算错误。
  - 证据：6.4 版 Language Reference 的 "Alignment rules"（第 174 页：从左对齐，右侧截断或用空格填充）、"Elementary moves"（第 403 页）、"JUSTIFIED clause"（第 198 页：从右对齐）和 "Group moves"（第 405 页：组移动按字母数字到字母数字的移动处理，接收项是数值项或编辑项时也一样）。
  - 因此像 NIST IX217A 和 SQ224A 那样把整条记录 `MOVE` 到另一个数据项不算错误；被截断的部分根本不会到达接收项。
  - 把基本项移到数值项或编辑项时要进行转换，这会使用它的全部字节。
  - `WRITE ... FROM`、`REWRITE ... FROM` 和 `INITIALIZE` 也这样移动（6.4 版 Language Reference 的 "FROM phrase"，第 304、432、473 页；"INITIALIZE statement"，第 352 页），Java 也一样：记录先得到标记，再检查写出的部分。
  - `RELEASE ... FROM` 是一个 `MOVE` 加上 `RELEASE`（"RELEASE statement"，第 430 页）。因此记录先得到标记，然后作为整体被使用：较短的 `SORT` 记录只取它自己的字节。`RELEASE` 不改变存储中的其他内容，因此之后标记仍然保留。
  - Java 只在这些语句中这样处理；其他语句的发送项按被使用来检查。
- 标记只在存入值之处、存入值之时去掉。因此 `CANCEL`、`SORT`、`FREE` 这类不向程序存入内容的语句不去掉任何标记，`INITIALIZE` 保留 `FILLER` 和它跳过的数据项的标记，之后使用它们会继续运行并给出警告（[由此改变的结果](../../using/other-results.md#undefined-bytes-after-sort-cancel-initialize-and-other-statements)）。
  - `STRING` 只改变它填入的那部分数据项（"STRING statement"，第 461 页），`INSPECT` 只改变部分字符，`UNSTRING` 改变哪些字符也不被跟踪。因此这些语句使用的一切（包括接收项）都会被检查。
  - 含有这类语句的程序中 `MOVE` 不携带标记：在那里 `MOVE` 未定义的字节就是错误，使用未定义字节仍被拒绝。`JSON` 和 `XML` 语句、报表、屏幕上的 `ACCEPT`、`ACCEPT ... FROM ENVIRONMENT` 以及带参数的节也一样。
  - 标记也不会被带进其他程序使用的存储：`LINKAGE`、`EXTERNAL` 和 `GLOBAL` 数据项。把未定义字节 `MOVE` 到这些数据项就是错误。
  - 能回到调用者的程序（有 `USING`，或能到达 `GOBACK`、`EXIT PROGRAM` 或过程部的末尾）也不携带标记，除非它是运行单元的第一个程序。它自己的 `WORKING-STORAGE` 的内容会保留到下一次调用，带到那里的标记必须跨调用保留；这一点没有实现，因此在那里 `MOVE` 未定义字节就是错误。
    - Java 中运行单元的第一个程序是其类拥有 `main` 的程序，即没有其他程序调用的那个；它不一定是第一个源文件（`ksub.cbl kmain.cbl` 从 `KMAIN` 开始）。被其他程序调用的程序永远不是第一个。
- 已不存在的存储没有标记：被释放的内存、程序返回后的 `LOCAL-STORAGE`、被取消的程序。被调用程序中的 `CANCEL` 不会让调用者记录中的未定义字节变成已定义。
- `CALL` 使用它的参数，传递未定义字节就是错误，在 `CALL` 处报告。
  - 证据：`BY REFERENCE` 时该数据项 "occupies the same storage area as the data item in the called program"，`BY CONTENT` 时被调用程序得到它的值（"CALL statement"，第 320、321 页）。被调用程序不检查其 `LINKAGE` 数据项中的内容，因此无法携带标记。
  - 以 `BY REFERENCE` 传递的参数，其所在记录中参数之后的内容，只有在被调用程序的形式参数更长时才算被使用：两者 "must describe the same number of character positions"（第 320 页）。
    - 如果形式参数包含那里的未定义字节，运行就在 `CALL` 处、进入程序之前停止。以最长的描述为准：重定义该形式参数的记录，以及 `OCCURS DEPENDING ON` 的最多出现次数；`OCCURS UNBOUNDED` 则直到记录末尾。
    - 继续传递的形式参数，在把它传递下去的那个 `CALL` 处检查。
    - 由描述中的 `[[calls]]` 应答 `CALL` 时，记录的其余部分算作被使用，因为不知道它使用其中多少。执行 [MQ](../../execution/communication.md#调用使用的字节) 和 DL/I 时，只要求它们的手册页规定程序填写的字节有值（[只填了一部分的 I/O 区](../../using/input/README.md#只填了一部分的-io-区)）。
    - 不存在的程序什么也不使用：执行 `ON EXCEPTION`，或者因为没有这个程序而结束运行。
    - Java 也只按形式参数所及的范围检查实际参数之后的内容；但如果被调用程序使用的形式参数比实际参数长，尚未支持：写在字面量中时，翻译时拒绝该程序；写在数据项或指针中时，运行在 `CALL` 处停止（[指南](../../using/other-results.md#用-call-传递较短记录的一部分)）。
  - 无论调用什么，`CALL` 还使用 `GLOBAL` 文件的记录，因为被包含的程序把它们当作自己的来用。因此在 `GLOBAL` 记录中有未定义字节时调用，也是错误。
  - 如果运行单元中有程序取得或设置 `LINKAGE` 数据项的地址，同时有 `CALL` 以 `BY REFERENCE` 传递这类记录中的数据项，则在开始前拒绝运行：被调用程序可能保存该地址，并在之后的调用中读取记录，而这无法跟踪。
  - 只跟踪程序自己文件的记录区。包含程序对外层程序的 `GLOBAL` 文件、或对 `EXTERNAL` 文件执行 `READ`，若得到较短的记录，则以“不支持”结束运行；与记录区等长的记录照常读取。
  - `INVOKE` 以及带 `COMMAREA` 的 `EXEC CICS LINK`、`XCTL` 也是调用。`INVOKE` 以 `BY VALUE` 传递参数（p. 363），因此参数被使用，且不遗忘其任何标记；`COMMAREA` 按 `BY REFERENCE` 传递（LINK，CICS TS 5.3 Application Programming Reference 第 391 页），因此它连同所在的整条记录被使用，`LINK` 之后遗忘其标记，并计入上文对保存地址的拒绝。把自己的 `DFHCOMMAREA` 继续传递的程序，使用 `LENGTH` 所指的那么多字节。
  - 其他 `EXEC CICS` 命令、`EXEC DLI` 和 `EXEC SQL` 也会交出数据，因此像参数一样检查它们发送的内容。它们都不预先遗忘标记：CICS、DL/I 或 SQL 放入存储的内容只在放入之处失去标记。
    - `EXEC CICS`：命令之前检查数据项中的每个名称或数值；命令从数据区发送的字节在取用之处检查，恰好是发送的那些：除 `INTO` 外的每个数据区（`WRITEQ TS` 的 `FROM`，“the data to be written to temporary storage”，CICS TS 5.3 Application Programming Reference 第 864 页；还有 `WRITEQ TD`、`START`、`SEND`、`WEB SEND`、`PUT CONTAINER`、`WRITE`、`REWRITE`、`RETURN COMMAREA`、`RIDFLD`、`DOCUMENT` 的数据、`SYMBOLLIST` 和 `VALUE`、`URL`、`HTTPHEADER`）。带 `LENGTH`、`FLENGTH` 或 `FROMLENGTH` 时，发送的字节可以少于数据项，也可以越过它直到记录末尾；下标和引用修改会移动它们。`INTO` 只得到数据那么长的字节，`QIDERR`、`ITEMERR` 或 `NOTFND` 之后什么也得不到；其余部分保留标记。`SET` 和命令设置的 `LENGTH` 所得到的字节失去标记。没有 `cics.mapsets` 时，`SEND MAP FROM` 只发送符号映像中有名字且不是 LOW-VALUES 的字段（dfhp4_sendmap），所以只检查这些字段的字节，不检查 `FILLER`。
    - `EXEC DLI`：命令之前检查每个名称或数值；发送的字节在取用之处恰好检查：`ISRT`、`REPL`、`DLET` 和 `LOAD` 的 I/O 区中的段（没有 `SEGLENGTH` 时可以越过数据项）、`KEYS` 以及 `LOG`、`CHKP`、`SYMCHKP` 的区域。`INTO` 和 `KEYFEEDBACK` 是接收的；`GE` 之后不放入任何内容。
    - `EXEC SQL`，在语句读取之处：输入宿主变量及其指示变量，“to pass data to the database”（Pro*COBOL Programmer's Guide 10.2，2-5），还有 `OPEN` 所打开游标的宿主变量、`PREPARE` 和 `EXECUTE IMMEDIATE` 的文本、`FOR`、`ABSOLUTE`、LOB 缓冲区、描述符和 SQLDA；宿主表按发送的行逐行检查，行数以 `FOR` 为准。`VARCHAR` 输入值只检查其长度覆盖的字符；存放动态语句文本的宿主变量整体检查，`VARCHAR` 也一样。输出宿主变量不检查，什么也没得到的宿主变量（`NULL`、`NOT FOUND`、`COMMIT`）保留标记。
  - 在 `CALL` 处只遗忘其 `BY REFERENCE` 参数的标记：只传递了一部分的记录，其余部分仍是未定义的。`RETURNING` 数据项在得到值时才成为已定义。执行 `ON EXCEPTION` 或 `ON OVERFLOW` 时它 "is not changed"（第 323 页），仍是未定义的。
  - `GLOBAL`、`EXTERNAL` 记录、`GLOBAL` 文件的记录或有语句取了其地址的记录，其标记也保留，尽管其他程序可能改变它：之后使用其中的未定义字节会被拒绝，而不是放过。
  - 含有 `CALL` 的程序仍然不用 `MOVE` 携带标记。
  - 被调用程序放在其参数末尾之后、记录其余部分中的内容仍带有标记：之后使用这些字节会被拒绝。
- Micro Focus 的 `ACCEPT ... FROM ENVIRONMENT` 留下的未定义字节也不被携带：HRLHLHPDF801 只说该数据项未定义，因此 `MOVE` 它就是错误。
- 只检查程序自身位于记录区中的数据项以及 `MOVE` 把这些字节带到的数据项，不检查指向那里的数据项，并且只检查那些按其描述记录可能比记录区短的文件。
- 这些字节本身是空格，也就是程序在未被告知的地方所看到的内容。`READ ... INTO` 对字符和组项只移动读到的记录，因此接收它的数据项的其余部分为空格，就像 `MOVE` 进行填充一样。
- Java 在语句开始时检查语句涉及的位置，因此 `FROM` 或 `BY` 使用这类数据项的 `PERFORM VARYING` 不会被翻译。

按 GnuCOBOL 的规则，控制字符不会写入 `LINE SEQUENTIAL` 文件，此时 `FILE STATUS` 为 71，读取含有控制字符的行得到 09。制表符和其他少数几个字符在读取时不算错误。对 IBM，它们与其他字符一样写入和读取。

`RECORD DELIMITER`、`PADDING CHARACTER` 和 `VALUE OF` 不起作用，因为没有块，也没有磁带；只有 [`VALUE OF FILE-ID`](../../using/file-id.md) 可以决定文件名。对 GnuCOBOL，`RECORD DELIMITER IS LINE-SEQUENTIAL` 会使文件成为 `LINE SEQUENTIAL` 文件。对 Micro Focus 4.0 及以后的版本，`LINE-SEQUENTIAL` 和 `BINARY-SEQUENTIAL` 与文件的种类不同时会被拒绝，因为各页面不一致：[`UFI053`](../../using/record-delimiter.md)。

对于浮动符号的 PICTURE 放不下的过长数字，情况也一样。cobc 3.2 将 -10156.00 移动到 `PIC +(4)9.99` 时得到 `-0156.00`：丢掉的那一位数字仍然终止了零的消除。`cobaltite run` 则得到 ` -156.00`。
