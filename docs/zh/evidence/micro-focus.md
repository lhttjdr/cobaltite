# 查找记录：Micro Focus

[English](../../evidence/micro-focus.md) · 简体中文 · [日本語](../../ja/evidence/micro-focus.md)

本文是英文版 [`docs/evidence/micro-focus.md`](../../evidence/micro-focus.md) 的翻译，以英文版为准。

属于 [查找记录](README.md)。相关：[文档目录](../README.md#文档目录)

<a id="mf-pointer-dereferencing"></a>

## Micro Focus：Pointer Dereferencing（10.0）

**2026-12-20 已找到。** docs.rocketsoftware.com 上 Visual COBOL 10.0 的英文 Language Reference（map zDdr5T1zcWtSWe2Dz9ygsA）以新的 ID 收录了这些页面，已保存在 `reference/micro-focus/visual-cobol-10.0-en/`：

- Pointer Dereferencing，la9sNSuv1cVrJ577_SFSKA；
- Pointer Examples，SxqxYvQ3NfNo9YB4zwNvCw；
- USAGE，orn0QZ4XgkL2ETAB_kfGIw，含 `POINTER [TO] typedef-name-1`。

下面按 GUID 的搜索记录保持原样。

该页面 Pointer Dereferencing（Visual COBOL 10.0 的 GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57）及其示例（GUID-306D5973-D080-423C-BF41-DB8904EA732E）当时没有找到（2026-12-17）。docs.rocketsoftware.com 后来加入的 11.0 和 12.0 英文页面有同样的页面：Pointer Dereferencing（WoWFAJ7zUmUivFsBpzWUHQ，6fVuN8Enwj7ZJXsKAYELdw）和 Pointer Examples（TXACSCyXTfcHj4Y~n1B~~A，qqNOPpe~Z704NBM_GMmKGw），于 2026-12-18 读取；10.0 的页面仍然找不到。结论：[compatibility-notes.md](../dialects/compatibility-notes/diagrams.md#micro-focus-diagrams)。

- `reference/micro-focus/` 的 55 个文件夹里都没有，Visual COBOL 和 Enterprise Developer 10.0、11.0 整个日文帮助的目录（`toc.tsv`）里也没有。
- amc 的 VC100、VC110、ED100、ED110 返回 404。
- microfocus.com（www、不带 www 和 origin-www，路径 vc100、vc110、ed100）返回 404 或 444，自动抓取返回 403。
- 10252761.microfocus.com 已无法解析。
- Wayback Machine 对 39 个 URL 都没有存档。
- docs.rocketsoftware.com 在 2026-12-17 没有该页面。
- archive.today 要求验证码，未尝试。

<a id="mf-reserved-words-13-15"></a>

## Micro Focus：级别 13 至 15 的保留字表

找不到 Net Express 6.0 SP1、5.1 WrapPack 5、Studio Enterprise Edition 6.0 或 Visual COBOL R1 的表。结论：[compatibility-notes.md，注 5](../dialects/compatibility-notes/strict-mode.md#note-5)。

2026-12-17 查找过：

- microfocus.com：`documentation/` 下的 `net-express/nx60`、`nx60sp1`、`nx60sp2`、`nx51ws02` 至 `nx51ws06`、`server-express/sx51`、`sx51ws05`、`sx60`、`sx60sp1`、`studio-enterprise-edition/see60`、`visual-cobol/vcr1`、`vcr2`、`reuze/51`、`60`、`60sv` 的 `lhares01.htm` 都返回 404。
- Wayback Machine：`supportline.microfocus.com/documentation/books/` 下的 `nx51ws02` 至 `nx51ws06`、`nx60`、`nx60sp1`、`nx60sp2`、`sx51ws02`、`sx51ws05`、`sx60`、`sx60sp1`、`se60`、`see60`、`studio60`、`vcr1` 至 `vcr3`、`vc20` 至 `vc22`、`ed20`、`ed21`、`mx31` 至 `mx40` 的 `lhares01.htm` 和 `HRLHLHARES01.html` 都没有，其他页面都在的 infocenter `com.microfocus.eclipse.infocenter.studee60ux` 中也没有。
- amc：只有 `ED21`、`ED22`、`ED22U1`、`ED22U2` 和 `ED23`。

2026-12-18 又查了以下各处，都没有找到：

- docs.rocketsoftware.com 上 7.0 至 12.0 共 44 本书的「Resolving conflicts between reserved keywords and data item names」主题，它们给出指南的列表（Visual COBOL 的书）或者没有列表（Enterprise Developer 的书）。
- docs.rocketsoftware.com 没有 7.0 以前的书（其 map 列表），9.0 以后也没有日文的书。
- amc 对 `VC20` 至 `VC23`、`VC22U1`、`VC22U2`、`VCR3`、`VCR4`、`VC2010`、`VC2010R4`、`VC110U1`、`NX60SP1`、`NE60SP1`、`SX60SP1`、`SEE60SP1` 以及 `VC120`、`VC12`、`ED120`、`ED12` 返回 404。
- 在 Wayback Machine 中，microfocus.com/documentation 下的保留字页面只有 Net Express 3.0 和 3.1 以及 Server Express 1.0 和 2.0 的。`supportline.microfocus.com/documentation/books/nx60/` 没有 `lhares01`（其 `lha` 页面只有 `lhacha01`）；`nx60sp1`、`sx60`、`sx60sp1`、`nx51ws05` 和 `sx51ws05` 完全没有 `lh` 页面。
- Studio Enterprise Edition 6.0 SP1 和 SP2 的帮助文件（`SEWin60SP1.chm` 等）在 5 MiB 处被截断，在语言参考之前。
- 6.0 SP1 中 `MF` 指令（其 HRCDRHCDIR4E）的级别只到 12。
- microfocus.com 把文档页面转到 opentext.com。

<a id="mf-reserved-words-server-express"></a>

## Micro Focus：Server Express 4.0 和 5.1 的保留字表

不带服务包的 Server Express 4.0 和 5.1 在这里没有表（2026-12-17）。结论：[compatibility-notes.md，注 5](../dialects/compatibility-notes/strict-mode.md#note-5)。

- Wayback Machine 在 supportline 和 microfocus.com 上都没有 `sx40`、`sx40sp1`、`sx51` 或 `sx51ws02` 的 `lrares.htm` 或 `lhares01.htm`。
- amc 上，`SE40SP0`、`SE40GA`、`SE51WS2`、`SE60`、`SE60SP1`、`NE50`、`NE51`、`NE60`、`NX60`、`SEE60`、`VCR1` 到 `VCR4` 和 `ED20` 下的 `lhares01.htm`，`SE40`、`SE51`、`SE60` 的 `books/` 下的同名文件，以及 `SE60`、`VCR1`、`ED20` 的 `html/` 下的 `HRLHLHARES01.html` 都返回 404。
- 只有 `SE40`（4.0 SP1）、`SE50` 和 `SE51` 有，即注 5 中说的那些表。

<a id="mf-reserved-words-10-11"></a>

## Micro Focus：10.0 和 11.0 当年的英文保留字表

没有找到 10.0 或 11.0 当年的英文表（2026-12-18）。结论：[compatibility-notes.md，注 5](../dialects/compatibility-notes/strict-mode.md#note-5)。

- Wayback Machine 中 microfocus.com 的 `vc100` 没有保留字表的页面，`vc110` 和 `ed110` 什么都没有。
- 10.0 的帮助文件在 5 MiB 处被截断，在语言参考之前。
- docs.rocketsoftware.com 只有空页面，其 API 也没有更早的版本。

<a id="mf-functions-level-9"></a>

## Micro Focus：级别 9 的内部函数

找到 HP 为 MPE/iX 5.0 重印的语言参考之前查过的来源（2026-12-17）。结论：[compatibility.md](../dialects/compatibility/execution.md#执行程序)。

- 这里的手册（Server Express 4.0 SP2、Object COBOL 4.1、DG/UX 版 COBOL 4.0.5 的变更说明，其中 V3.1 和 V3.2 的部分没有提到函数，只指向这两个版本的 Getting Started）。
- amc.rocketsoftware.co.jp 的手册，以及 Wayback Machine 中该网站的全部内容（没有早于 Net Express 4.0 和 Server Express 2.2 的）。
- archive.org，其中“Micro Focus COBOL for DOS, Windows and OS/2”（1993）只能借阅，不提供文本。
- Microsoft COBOL 4.5 和 5.0 的磁盘。
- dos-help.soulsphere.org 上 Microsoft COBOL 5.0 的帮助，它是级别 8。
- bitsavers，没有 Micro Focus 的文件夹。

<a id="mf-functions-13-15"></a>

## Micro Focus：级别 13 到 15 的内部函数

没有找到级别 13 到 15（Net Express 5.1 WrapPack 2 到 6.0 SP1、Visual COBOL R1）的内部函数列表（2026-12-20）。结论：[compatibility.md](../dialects/compatibility/execution.md#执行程序)，这些级别仍按级别 12 和 16 都有的 56 个函数处理。REUZE Developer 6.0d 的语言参考（其语言为级别 14）列出同样的 56 个（`lhpdf795`；[详情](README.md#missing-manuals-browser)）。

找到的内容，在 `reference/micro-focus/studio-enterprise-edition-6.0-sp1-unix/`：

- Studio Enterprise Edition 6.0 SP1 for UNIX 的帮助（`SEUX60SP1.chm`），被 Wayback Machine 截断在 13,365,040 字节中的 5 MiB 处。
- 它的函数表（`HRLHLHPDF795`）、前面的页（`790` 到 `794`）、目录和索引在截断中失去了文本。
- 它有 23 个函数页完整：`HRLHLHPDF701`（ABS）到 `70N`（INTEGER-PART），代码和名称与 Enterprise Developer 2.1 相同。
- 它的目录列出 56 个函数页，`HRLHLHPDF701` 到 `71K`，与 Enterprise Developer 2.1 相同。
- 它的 MF、MFLEVEL 页（`HRCDRHCDIR4E`）只列出级别 1 到 12，默认 `MF"12"`，所以这本书没有说它属于级别 13 及以上。

因此那里没有与这 56 个函数相矛盾的内容，但它不是一个列表。

查过但没有找到：

- Wayback Machine，`supportline.microfocus.com/documentation/books/nx60/`：31 个地址，语言参考只有 `lhpdf790.htm` 和这里已有的页；没有 `lhpdf795.htm`。
- Wayback Machine，`…/books/nx51ws02/`：5 个地址，没有语言参考；`nx60sp1`、`nx51ws05`：没有。
- Wayback Machine，`www.microfocus.com/documentation/net-express/`：5.1 WrapPack 1 之后只有 `nx51ws02`（数据库连接器）、`update14` 和 `update16`（索引页）。
- Wayback Machine，`www.microfocus.com/documentation/visual-cobol/`：`vcob2010`、`vcob2010_r3`、`vcob2010_r4` 是索引页；R2 的页面链接到 supportline 上作为 Eclipse jar 的 Visual COBOL 1.0 帮助，没有被存档。
- Wayback Machine，`documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.`：`visualcobol.vs`（Visual COBOL for Visual Studio 2.2，有 `HRLHLHPDF795`）、`studee60ux`（Studio Enterprise Edition 6.0：函数页只有 `HRLHLHPDF709`，CURRENT-DATE，已在 `studio-enterprise-edition-6.0-unix/` 中；没有函数表）、`vc2010eo.redirect`（指向 Studio Enterprise Edition 6.0 SP2 WS2 的页面）。
- Wayback Machine，`www.microfocus.com/documentation/studio-enterprise-edition/`：6.0 SP1 WS1、SP2 WS1 和 SP2 WrapPack 2 HF11 的 CHM 都在 5 MiB 处截断，丢失了同样的页；6.0 SP2 的在 1 MiB 处截断。
- docs-be.rocketsoftware.com：Micro Focus 的书只从 Net Express 5.1 WrapPack 1 和 Server Express 5.1 WrapPack 2 开始；试过的更晚的 Net Express 和 Visual COBOL R1 的 bundle 返回 404。
- amc.rocketsoftware.co.jp/manuals/：`NE60`、`NE51WP2`、`NE51WS2`、`NX51WS2`、`NX51WS02`、`NX51WS01`、`NE51WS1`、`NE51WS01`、`NX60`、`NX60Y`、`NX60SP1`、`VCR1`、`VC10R1` 返回 404；`NE50`、`NE51` 返回 403。
- archive.org 搜索“Net Express”、“Visual COBOL”、“Server Express”：没有这些版本的手册。
- 这里的 Cumulative Changes from Net Express to Visual COBOL for Visual Studio（10.0）从 Visual COBOL 2.0 开始。
- 搜索引擎（Bing、DuckDuckGo、Brave）搜索 `lhpdf795`：没有结果，或要求验证码。

2026-12-25 再次查找（T0038）。仍然没有级别 13 到 15 的列表，但找到了同一代文档中一张完整的函数表，以及没有新增函数的发行说明：

- Server Express Remote Development Option 的帮助，在 documentation.microfocus.com 的“Micro Focus Developer”下（插件 `GUID-0E0191D8-C39A-44D1-BA4C-D67107BAF784`，Wayback Machine；存于 `reference/micro-focus/server-express-rdo-1.0/`）：它的函数表“Definitions of Functions”（`HRLHLHPDF795`）是完整的，有 56 个函数，名称与 Enterprise Developer 2.1 的表相同。
  - 它的页面没有写版本；Oracle 的 Solaris 11 认证应用列表在 Server Express 5.1 旁边写有“Micro Focus Server Express Remote Development Option 1.0”。
  - 它的 MF、MFLEVEL 页（`HRCDRHCDIR4E`）措辞与 Studio Enterprise Edition 6.0 SP1 相同（级别 1 到 12，默认 `MF"12"`），`GUID-66FC2AD9-984E-43F6-BA62-79B09152AA41` 提到“the Server Enterprise Edition Documentation”：这份帮助属于 Studio Enterprise Edition 6.0 这一代。它的编译器是哪个级别，没有说。
- Studio Enterprise Edition 6.0 for Windows（级别 14），`studee60win`：`HRLHLHPDF70Y`“The MOD Function”，位于“Intrinsic Functions > Definitions of Functions”下，MOD 在 Enterprise Developer 2.1 中也是这个代码（`reference/micro-focus/studio-enterprise-edition-6.0-win/`）。
- 发行说明，都没有提到新的内部函数：
  - Visual COBOL 2010 R4 Update 1 for Visual Studio，含“Features Added in Visual COBOL 2010 R3”“R2”“R1”（`reference/micro-focus/visual-cobol-2010-r4u1-en/`）。
  - Studio Enterprise Edition 6.0 SP2 WrapPack 2 for Windows 的“What's New”（`reference/micro-focus/studio-enterprise-edition-6.0-sp2ws2/`）。
  - Net Express 5.1 WrapPack 2 到 12、Server Express 5.1 WrapPack 2 到 12 及其 Eclipse AddPack 的日文 readme（amc，`support/fixpacks/nx51jwp<n>.htm`、`sx51ws<n>-readme.htm`、`readme-{nx,sx}51ws<n>-eclipse.htm`）：只有缺陷修正（其中有函数相关的：.NET 下的 INTEGER-PART、ABS、INTEGER，函数的部分引用）和 IDE 功能。

因此仍是这 56 个，现在旁边多了一张同一代、正好就是这 56 个的表。

2026-12-25 查过但没有找到列表：

- 搜索引擎，用 Playwright 加缓存的 Chromium 1255 无头运行（共享的 Playwright MCP 浏览器正被另一个会话使用）：Google 返回 429；Bing 要求验证，或给出与查询无关的结果；DuckDuckGo（html、lite 和完整页）要求验证码；Brave 回答“too few matches”；search.yahoo.com 出错或只有广告。Yahoo! JAPAN 有回答，但没有这些级别的列表，查询为：`"Net Express 6.0" "intrinsic functions"`、`"Net Express" 6.0 組込み関数 一覧`、`"Net Express 6.0" 新機能`、`"Net Express 6.0" 内部函数 COBOL`、`Micro Focus "Net Express 6.0" 内置函数 列表`、`"Visual COBOL R3" 新功能`、`"Visual COBOL 2010" 新機能 組み込み関数`、`"lhpdf795"`、`"HRLHLHPDF795"`、`"MFLEVEL" "13" Micro Focus`、`"Studio Enterprise Edition 6.0 SP1" release notes`、`"Net Express 5.1 WrapPack 5" release notes`、`"Server Express Remote Development Option"`。
- amc.rocketsoftware.co.jp：走查了 `support/manuals.asp`，没有 Net Express 5.1 WrapPack 2 到 6.0 或 Visual COBOL R1 的手册。`manuals/NE51/NX51Help.zip` 是 Net Express 5.1 本身（CHM 日期为 2008 年）。`manuals/Eclipse51/` 是 Eclipse AddPack 用户指南，没有语言参考。`support/fixpacks.asp` 及其 `nx`、`sx`、`Visual_COBOL_arc`、`Enterprise_Developer_arc` 页：只有 readme（见上）。
- docs.rocketsoftware.com（现为 Fluid Topics）：map 列表（`/api/khub/maps`，567 个标题）中 Micro Focus 只有 Server Express 5.1 WrapPack 2，以及 Visual COBOL 和 Enterprise Developer 9.0 及以后；旧的 `bundle` 地址回答“not found”。
- Wayback Machine，`documentation.microfocus.com/help/topic/`：`studee60win`（180 个地址，函数页只有 `70Y`）、`studee60win.sp01ws01`、`.sp01ws02`、`studee60ux.sp02ws01`、`servee60ux`、`servee60win`、`studee60test`、`reUZEdev`、`visualcobol.r3eclipsewin`、`visualcobol.r3vc`：没有函数表。Studio Enterprise Edition 6.0 的目录（`help/nav/2`）：只有顶层。
- Wayback Machine，`supportline.microfocus.com/documentation/books/StudioServer60/` 和 `StudioEE/`：Server Enterprise Edition 6.0 SP1（`SEEUX60SP1`、`SEEWin60SP1`）、Studio Enterprise Edition 6.0 SP1 WS1（`SEUX60SP1WS1`、`SEWin60SP1WS1`）和 `RS60SP1` 的 CHM 都在 1 MiB 处截断；`VCEOSP2WS1.chm` 是完整的（527,329 字节），但只有产品信息（483 个 GUID 页、30 个 HR 页，没有语言参考）。
- Wayback Machine，`www.microfocus.com/<locale>/documentation/`（de-de、es-es、fr-fr、it-it、ja-jp 等）：只有索引页，没有 CHM。现在 `www.microfocus.com/documentation/…` 跳到 opentext.com，`documentation.microfocus.com` 跳到登录页。
- archive.org 高级搜索（"micro focus" AND cobol、net express、visual cobol、server express）：Personal COBOL、Object COBOL 的书、NetExpress 5.0 Personal Edition，以及一个无关的 1999 年法国“Net Express”套装；没有这些级别的东西。

<a id="mf-xml-extensions"></a>

## Micro Focus：XML 扩展的副本

没有资料给出 `lixmlall.cpy`、`lixmlrpl.cpy` 和 `lixmldef.cpy` 的文本或 xmlif 的入口点。结论：[compatibility.md](../dialects/compatibility/execution.md#xml-和-json)。

2026-12-17 搜索过：

- 本地手册。
- 网络（"lixmlrpl.cpy" "XML EXPORT FILE" REPLACE CALL；PREXML numeric data trailing spaces）。
- extend ACUCOBOL-GT 9.2.5 的页面 "COPY Files Simplify Coding"（拒绝程序访问）。
- RM/COBOL 的指南。

2026-12-23 再次搜索，仍没有文本：

- 在 `reference/` 中搜索 `lixmlall`、`lixmlrpl`、`lixmldef`、`xmlif` 和 `==XML`：Visual COBOL 11.0（ja）有 49 个页面提到这些副本；只有 GUID-889B3758 给出文本，即 `lixmldef.cpy` 的数据项 `XML-data-group`，没有 `REPLACE`。RM/COBOL 指南 12.20 列出了副本文件（lixmlall、lixmldef、lixmldsp、lixmlrpl），但没有其文本。
- 网络：Bing（"lixmlrpl.cpy" REPLACE；"lixmldef.cpy" XML-data-group）没有找到相关内容；GitHub 代码搜索需要登录；microfocus.com 上 extend 的文档会重定向（301）。

<a id="mf-xml-four-points"></a>

## Micro Focus：XML 的四个未决点

没有资料能解决 Micro Focus 的 `XML PARSE` 和 `XML GENERATE` 的四个未决点（原生代码中 `XMLSS` 的引用；`hex.` 元素中字母的大小写；空元素；接收项不是 national 时的声明，以及以 `xml` 开头的名字）。结论：[compatibility.md](../dialects/compatibility/execution.md#micro-focus-的-xml)。

这四点在网上搜索过（2026-12-17）：

- `Micro Focus XMLPARSE XMLSS native code entity reference "ATTRIBUTE-CHARACTER" OR "CONTENT-CHARACTERS" "&amp;" event` 和 `Visual COBOL XMLSS native "XMLPARSE" "COMPAT" "XMLSS" difference entity reference content characters Micro Focus documentation` 只找到 Micro Focus 的 PL/I 页面、IBM 的页面，以及又一次 GUID-958A71F1：microfocus.com 上 Visual COBOL 6.0 的英文页（这里返回 403）和 amc.rocketsoftware.co.jp 上 Enterprise Developer 5.0 的页面，后者说引用在 `XMLSS` 加托管 COBOL 时与文本合并。搜索的摘要说的是 `XMLSS` 或 JVM，但页面写的是 `XMLSS` 并且 JVM（Visual COBOL 11.0）或托管 COBOL（Enterprise Developer 5.0）。
- `Visual COBOL "XML GENERATE" "hex." element name hexadecimal uppercase lowercase invalid character` 找到 Visual COBOL 5.0 的 HRLHLHPDFC0G 和 IBM 的页面。
- `Micro Focus Visual COBOL "XML GENERATE" empty element spaces "XML-DECLARATION" alphanumeric receiver encoding` 找到 Rocket 社区的一个帖子（`reference/micro-focus/web/rocket-community-407.html`，Micro Focus 的 KB 33370），讲的是值为空格的数据项生成含一个空格的元素，而不是什么都没有的元素；还找到 Visual COBOL 4.0 的“XML considerations”（GUID-FC9A4AF5），讲的是 XML Extensions，不是这一语法。
- `Rocket Software Visual COBOL XML GENERATE element name beginning "xml" underscore prefix community knowledge base` 和 `Micro Focus "XML GENERATE" "WITH ATTRIBUTES" all subordinate items attributes element self-closing "/>" Visual COBOL` 没有找到 Micro Focus 的内容。

2026-12-17 又查了一次，同样没有答案：

- Enterprise Developer 和 Visual COBOL 2.1、2.2、2.2 Update 1、2.2 Update 2 和 2.3 的同样页面（amc.rocketsoftware.co.jp 上的 ED21 到 ED23，`reference/micro-focus` 中也有），文字与 3.0 到 11.0 相同，没有 `GUID-958A71F1` 页面。
- Net Express 5.1 WS1 和 6.0、Server Express 5.1 和 6.0，Wayback Machine 中只有少数页面，没有 `XML GENERATE` 或 `XML PARSE` 的。
- 网上的 `"XML GENERATE" Micro Focus "hex." element output example community` 和 `Micro Focus COBOL "XML PARSE" XMLSS "&amp;" entity reference CONTENT-CHARACTERS native knowledge base` 只找到上述页面、IBM 的页面（APAR PM71757，关于结束标记中的 `hex.`，只涉及 IBM）以及不是 Micro Focus 的指南。
- microfocus.com 上 Enterprise Developer 7.0 的页面拒绝这样的客户端（444）；这里读的是它的日文版。

<a id="mf-copy-formats-icons"></a>

## Micro Focus：COPY 格式 2 至 4 的方言图标

没有找到格式 2 至 4 的 `COPY` 的框或图标。结论：[compatibility.md](../dialects/compatibility/options.md#源程序中的选项)。

除这里的手册以外还查过的（2026-12-17）：

- 网上，检索词 "Micro Focus COPY statement PREFIXING Hitachi format 2 dialect icon" 和 "Micro Focus COBOL COPY DISJOINING JOINING Fujitsu syntax directive"。
- microfocus.com 上找到的页面由脚本填充，下载时什么也不显示。
- Wayback Machine 当时离线。

<a id="mf-directives-13-15"></a>

## Micro Focus：级别 13 至 15 的指令列表

没有找到级别 13 至 15（Net Express 5.1 WS2 至 6.0 SP1、Visual COBOL R1）的指令列表。结论：[compatibility.md](../dialects/compatibility/options.md#源程序中的选项)。

在 Wayback Machine 中（其 CDX，2026-12-17）：

- `sx50` 和 `sx40sp2` 有 `cy…` 页面，但没有 `cyadir.htm`。
- `sx40` 和 `sx60` 只有目录（`cytocc.htm`，以及 `sx40` 的 `cypubb.htm`）。
- `nx31`、`nx40`、`nx51`、`nx60` 和 `sx40sp1` 都没有。
- supportline.microfocus.com 的 `nx50` 和 `sx51` 回答 "Temporarily Offline"。

<a id="mf-oo-invoke-on-exception"></a>

## Micro Focus：INVOKE 的 ON EXCEPTION

查过的 Micro Focus 的全部格式中都没有 `INVOKE` 的 `ON EXCEPTION`。结论：[compatibility.md](../dialects/compatibility/oo-micro-focus.md#micro-focus-的面向对象-cobol)。

- Object COBOL 4.1 和 Net Express 3.x、4.0 的图，以及 Net Express 5.0 的书都得不到。

<a id="mf-oo-private-same-name"></a>

## Micro Focus：与超类的 PRIVATE 方法同名的方法

对于子类的对象，超类中的 `INVOKE SELF` 执行两个方法中的哪一个，没有页面说明（2026-12-27）。结论：[unspecified-behaviour.md](../unspecified-behaviour.md#已登记的点) 的点 UDT058。

- `METHOD-ID`（HRLHLHPDFX06）：`PRIVATE` 方法 "may be invoked only from within the containing class"；没有 `OVERRIDE` 时 "no inherited method may have the same name"。它没有说明 `PRIVATE` 方法是否被继承。
- 托管 COBOL，Visual COBOL 12.0："private methods can be called only from other methods within the same type"（访问修饰符，k9VLM2C8h_uoyUoj037N2Q）；"Methods are virtual by default"、"An abstract method cannot be private" 和 "You can override only virtual methods"（方法，L~sgAzfTLui2B4yRxcgBDA）。两页都没有这种情况。
- 本机 OO COBOL："A subclass always inherits all the methods of its superclass, which it can override"（Server Express 2.0 的 opglos）。那里的私有方法只是一种约定，"only intended for use from inside the object or from its subclasses"（opobmu）；Server Express 4.0 SP2 的 opobmu、opclin、opclap 和 opcclw 都不知道 `METHOD-ID` 的 `PRIVATE` 一词。
- Enterprise Developer 和 Visual COBOL 5.0 至 11.0 的编译消息：关于 `ABSTRACT`、`OVERRIDE`、`REDEFINE` 和继承方法的消息（COBCH0870 至 0872、0952 至 0956、1417 至 1419、1731、1758 至 1760）没有提到 `PRIVATE` 方法与子类中同名的方法。
- 用英文、日文和中文的网络搜索（Bing、Yahoo! JAPAN）只找到消息列表、IBM 的页面和这些手册的副本。DuckDuckGo 和 Google 没有给浏览器返回结果。

<a id="mf-oo-nilobject-storingobjects"></a>

## Micro Focus：NilObject 的 storingObjects

没有页面说明 NilObject（clnill0b）的 `storingObjects` 返回什么（2026-12-17）。结论：[compatibility.md](../dialects/compatibility/oo-micro-focus.md#micro-focus-的面向对象-cobol)。

- Server Express 2.0 有同样的页面。
- 这里其他的书在类页面以外没有提到这个方法。
- 网上检索和 Wayback Machine（2026-12-17）没有找到别的副本。

<a id="mf-oo-filename"></a>

## Micro Focus：其他版本中 Filename 的页面

其他版本的 Filename 页面没有说明更多内容。结论：[compatibility.md](../dialects/compatibility/oo-micro-focus.md#micro-focus-的面向对象-cobol)。

- Server Express 2.0 的页面相同，但没有 `withLengthValue` 和 `withName` 的那两页。
- Server Express 2.2（books/clflnm*）、5.0 和 5.1 的页面在 amc 网站上（www.amc.rocketsoftware.co.jp/manuals/SE22、SE50、SE51），逐字相同。

<a id="mf-oo-dictionary-order"></a>

## Micro Focus：Dictionary 的条目顺序

没有页面说明 Dictionary 的条目顺序。结论：[compatibility.md](../dialects/compatibility/oo-micro-focus.md#micro-focus-的面向对象-cobol)。

为找到顺序或不依赖顺序的用法而查过的：

- Server Express 2.0、4.0 SP2、5.0 和 5.1 中该类的页面（cldict00、cldict03、cldict0c、cldict0e、cldict0k、cldict0m、cldict0n、cldict11、clcoll0i 和 clvalu00 逐字相同）。
- 面向对象编程指南中的 "Collection Frameworks" 和集合教程（opfwcl、opcolu），其中的三账户字典发送 `do`，没有说明顺序。

<a id="mf-ms-web-search"></a>

## Micro Focus：指令 MS

关于没有 `UPDATE` 的数值字段、`FROM` 和 `TO` 同时使用、`BACK` 和 `FORE`，或改变 `COMP-0` 的东西，都没有找到。结论：[compatibility.md](../dialects/compatibility/options.md#源程序中的选项)，指令 `MS`。

2026-12-17 在网上查过：

- `Micro Focus "MS" directive ACCEPT numeric field without UPDATE spaces initial display "Microsoft COBOL"`（Visual COBOL 2.3 至 6.0 的 HRLHLHDMSO01U909、Reuze 6.0 的 lhdmso01、Mainframe Express 2.5 的 atamso，用词都相同）。
- `Micro Focus ACCEPTREFRESH screen section field FROM and TO "USING" ACCEPT directive`（2.3 至 4.0 的 HRCDRHCDIR10 和 Reuze 的 rhcdir10，只有 `USING` 和 `TO`）。
- `COBOL "DISPLAY" "WITH BACK" "FORE" color Microsoft COBOL OR "Micro Focus" screen BACK FORE phrase`（只有 `BACKGROUND-COLOR` 和 `FOREGROUND-COLOR`，属于 Micro Focus、ACUCOBOL-GT 和 isCOBOL）。
- `Micro Focus "COMP-0" "S9(5)" OR "S9(4)" "Microsoft COBOL" USAGE two-byte signed binary MS directive`（3.0 至 9.0 的 HRLHLHDMSO01U906，`S9(4)`）。
- 没有改变什么。

<a id="mf-noans85-iso2002"></a>

## Micro Focus：NOANS85 和 ISO2002 的文件状态

没有页面描述 `NOANS85` 和 `ISO2002` 给出的文件状态。结论：[compatibility.md](../dialects/compatibility/options.md#源程序中的选项)。

2026-12-17 又查了一次，没有更多发现：

- Server Express 4.0 SP2（fhscod、emfsta、fhfsta）、1.0 和 2.0 以及 Object COBOL 4.1 的状态表，其中 ANSI'74 一列在 14 以及从 30 起是空的。
- Net Express 5.0 中关于 VS COBOL II 的一章（lhdvsc01），只列出了代码。
- 网上（microfocus.com、Rocket 社区），检索 `NOANS85` 搭配 "ANSI'74" 和 "file status"，以及 `ISO2002` 搭配 `RETURNING` 和 "file status"。

<a id="mf-refused-directives-web"></a>

## Micro Focus：因书里说得不够而拒绝的指令

2026-12-17 在网上检索了 `COBFSTATCONV`、`HOSTFD`、`INDD`、`OUTDD`、`BS2000`、`SWITCH-TYPE"3"`、`ARITHMETIC"OSVS"`、`PERFORM-TYPE"MVS"`、`RTNCODE-TYPE` 和 `DPC-IN-DATA`。找到的内容和结论：[compatibility.md](../dialects/compatibility/options.md#源程序中的选项)。

查找的地方：

- Rocket 的日文手册，amc.rocketsoftware.co.jp（Visual COBOL 和 Enterprise Developer 11.0，也包括文件处理和消息的书）。
- microfocus.com 上的旧手册（REUZE Developer 6.0d；检索找到的 Visual COBOL 2.3 至 9.0 页面，其服务器拒绝程序；Object COBOL 4.2 和 4.1.30，现在回答 404，Wayback Machine 也没有）。
- Rocket 社区（community.rocketsoftware.com，旧的 Micro Focus 知识库在那里），和 Micro Focus 的社区。

检索的词：

- 每个指令搭配 "Micro Focus" 和 "directive"。
- `hoststat`、`CONVERTSTATUS`、"record area allocated at OPEN"。
- `INDD` 搭配 `ACCEPT`、`SYSIN` 和 "end of file"。
- `SWITCH-TYPE` 搭配 `BS2000`、`TSW` 和 `USW`。
- `ARITHMETIC"OSVS"` 搭配 "intermediate results"。

<a id="mf-old-manuals-download"></a>

## Micro Focus：旧手册下载的结束，及其中的运行时规则

[tools/mf-manuals](../../../tools/mf-manuals/README.md) 的下载已经结束：Wayback Machine 里这些书再没有别的内容。下载来的书对尚不清楚的运行时规则（[semantic-rules.md](../execution/semantic-rules.md#运行时规则)）没有新的说明；只有一个版本的一个数字不同。检查于 2026-12-21。

下载情况，按 `tools/mf-manuals/cdx.txt`（2026-12-15 的 CDX 列表）对 `jobs.sh` 的全部 23 本书，以及按 `list-ed21.tsv` 和 `list-see60ux.tsv` 核对：

- 列出的文件都在 `reference/micro-focus/` 中，只缺 20 个。
- 2026-12-21 按每个快照和前缀重新请求了 22 个。Mainframe Express 3.0 的 `lhdebu01.htm` 和 `lhdebu06.htm`（Debug Module）取到了。其余 20 个存档回答 404，或给出别的页面代替文件：Object COBOL 4.1 的 16 张图（`lrclan06.gif` 至 `lrclan27.gif`、`lrfrnt01.gif`、`lrpdf301.gif` 至 `lrpdf306.gif`），以及 Net Express 5.0、Server Express 4.0 SP2 和 5.0、Mainframe Express 3.0 的 `lhpdf60t.htm`。
- 目录里有、但 `cdx.txt` 没有列出的页面（例如 Server Express 4.0 SP2 的 304 个 `lh` 页面，其英文语言参考改从 amc 的镜像取得），在这些前缀下存档里没有。

检索的书，即 `MF-run.toml` 的头部尚未列出的：Mainframe Express 2.5 SP1 和 3.0，Server Express 2.0.11 SP1 和 4.0，Object COBOL Developer Suite 4.1.40 和 4.2，英文的 Server Express 4.0 SP1，英文的 Enterprise Developer 2.1 的其余部分（头部列出的只到 HRLHLHPDF401），Net Express 5.0 WrapPack 3 和 5.1 WrapPack 1。其中所写：

- 被包含程序中的 `SORT-RETURN`：这个特殊寄存器只写了 S9(4) COMP，放入 16 结束排序（Mainframe Express 3.0 的 `lhclan`、`lhpdfc04`、`lhpdfa01`，其他书相同）；只有 `LINAGE-COUNTER`、`LINE-COUNTER` 和 `PAGE-COUNTER` 写明在有 GLOBAL 子句时是全局名。
- 声明（`USE`）：与以前检索过的书规则相同（Mainframe Express 3.0 的 `lhpdfc0c`，2.5 SP1 的 `lrpdfc`，Enterprise Developer 2.1 的 `HRLHLHPDFC0C`）；没有写已关闭的文件。
- 符号不分离的项目的 `DISPLAY`：同样的格式 1 一般规则 1（"converted to USAGE DISPLAY with separate sign"，Mainframe Express 2.5 SP1 的 `lrpdf8`）；没有显示 `COMP-3`、`SIGN LEADING` 或 `COMP-X` 的例子。
- 浮点：表达式按浮点求值时 "all truncation of intermediate results ceases"，且 "Floating-point results are, by their nature, inexact and may vary across platforms by a small degree"（Mainframe Express 3.0 的 `lhpdf603`，Server Express 2.0.11 SP1 和 Object COBOL Developer Suite 4.1.40 的 `lrpdf6`）；没有精度。
- 除以零："the results of division by zero when no ON SIZE ERROR phrase is specified are unpredictable"，`CHECKDIV` 与以前的书相同（Mainframe Express 3.0 的 `lrpdf6`，Server Express 2.0.11 SP1 和 Object COBOL Developer Suite 4.1.40 的 `cyadir`）。
- 行顺序文件：`REWRITE` 和运行时开关 N、T 与以前相同（Mainframe Express 2.5 SP1 的 `lrpdfb`，Enterprise Developer 2.1 的 `HRLHLHPDFB05`）；RM/COBOL 的页面要求记录长度相同（Mainframe Express 3.0 的 `lhdrmf01`，`HRLHLHDRMF01U921`）。没有写比记录长的行，也没有写前面没有 NUL 的控制字符。
- 递归：仍是两段不一致的文字（Server Express 2.0.11 SP1 的 `lrpdfx`："The RECURSIVE clause is also implied for a program in which the Local-Storage Section is specified"；Object COBOL Developer Suite 4.1.40 的 `lrpdf3`："The COBOL system allows recursion in programs if and only if a Local-Storage Section appears in the program"）。
- 级别 13 至 15 的内部函数：这些书都不属于这些级别；这里的 Net Express 6.0 页面（`lhpdf790`）没有列表（见[上文](#mf-functions-13-15)）。

不同的数字：Server Express 2.0.11 SP1 的 `lrpdf6.htm` 写 `ARITHMETIC"MF"` "evaluates each intermediate result using an internal floating-point register of 38 decimal digits"；这里这句话的其他 24 个副本（Net Express 4.0 至 5.1 WrapPack 1，Server Express 2.2 SP1 至 5.1 WrapPack 2，Mainframe Express 3.0，Enterprise Developer 2.1 的 `HRLHLPDF603S005`，Visual COBOL 11.0 和 12.0）都写 40。

## Micro Focus：Enterprise Developer 2.1 至 2.3 的英文图与托管 COBOL 参考图

2026-12-21 为级别 16 至 18 的严格模式规格所做的检索。

- **2.1 的英文语言参考**（`reference/micro-focus/enterprise-developer-2.1-en`，2013 年存档的 documentation.microfocus.com infocenter）。
  - 本地图像中与 3.0 字节相同的：`HRLHLHCLAN20IMG`、`HRLHLHCLAN24IMG`、`HRLHLHCLAN26IMG`、`HRLHLHPDF308IMG`、`HRLHLHPDF309IMG`、`HRLHLHPDF333IMG`、`HRLHLHPDF509IMG`；与 5.0 字节相同的：`HRLHLHPDF212IMG`、`HRLHLHPDF325IMG`、`HRLHLHPDF421IMG`、`HRLHLHPDFX14IMG`、`HRLHLHPDFX16IMG`、`HRLHLHPDFX17IMG`。
  - 2.1 的 `HRLHLHPDF310IMG` 画的是 `literal-5`，而 2.1 至 2.3 的日文 `lrpdf310` 是 `整数-5`。
  - 其页面引用、但第一次下载时缺少的图，现存于 `reference/micro-focus/enterprise-developer-2.1-en`，取自 Wayback Machine（`http://web.archive.org/web/<ts>id_/http://documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.enterprisedeveloper.eclipsewin/<image>`）：`DELEGATEID2010IMG-low.png`（20130614080535）、`VALUETYPEID2010IMG-low.png`（20130614092427）、`GUID-429DB6B2-…-low.png`（20130614095032）、`GUID-A39F9673-…-low.png`（20130614103640）、`GUID-BAE7479C-…-low.png`（20130614105518），均与 3.0 字节相同；`INTERFACEID2010IMG-low.png`（20130614063048）与 5.0 字节相同。
  - 无存档（CDX 查询，2026-12-21）：`ENUMID2010IMG`（有记录，但存档返回 "not archived"）、`OPERATORIDEXT2010IMG`、GUID-56C6A560、GUID-7E83ECBD、GUID-924AD690、GUID-C49355E8、GUID-CAD90412、GUID-08D4E27F、GUID-451A097C、GUID-BA83AAC3、`HRLHLHPDF323IMG`、`HRLHLHDEBU04IMG`、`HRLHLHOOXT01IMG`、`HRLHLHPDFC49IMG`、`HRLHLHDRMF01IMG`、`02`、`07`、`08`、`HRLHLHPDF605IMG`、`607`、`804`、`805`、`821`、`822`、`922`、`HRLHLHPDFB06IMG`、`B09`、`B10`、`HRLHLHPDFC11IMG`、`C14`、`C48`、`C55`、`ITERATORID2010IMG`。
  - 2026-12-25 重新查找（T0486）。`ENUMID2010IMG-low.png` 现在可以取得（存档 20130614123505），字节与 3.0 相同，所以规格 ENUMID2010IMG 列出 2.1，2.1 至 2.2 Update 1 的日文图 lhpdfx15 不再作为规格。上面列表中 T0103 没有从 amc 上 2.1 站点取得的其余 16 个名称以及 `SOLARHRLHLHPDF810IMG` 仍然没有存档：
    - 每个 URL 的 CDX 和 availability API 都没有结果；
    - 对 `help/topic/` 的前缀和过滤 CDX 查询返回 503（"Temporarily Offline"）；
    - 其他 14 个 infocenter ID（`visualcobol.eclipsewin`、`enterprisedeveloper.visualstudio` 等）也没有 `DELEGATEID2010IMG-low.png` 的存档。
  - amc 上 2.1 的站点（`https://www.amc.rocketsoftware.co.jp/manuals/ED21/html/<picture>`）提供全部 18 个，ED22 和 ED22U1 的字节相同；已保存到 `reference/micro-focus/enterprise-developer-2.1-en`。自 2026-12-25 PM 关于 ED21 的决定（见下）起，它们可作为 2.1 的依据；已在 T0485 中使用：
    - 与 3.0 字节相同：`OPERATORIDEXT2010IMG`（有 B-NOT、B-LEFT、B-RIGHT 和 EXTENSION）、`ITERATORID2010IMG`、GUID-56C6A560、GUID-451A097C、GUID-BA83AAC3、`HRLHLHDEBU04IMG`（没有 cd-name）、`HRLHLHOOXT01IMG`、`HRLHLHDRMF01IMG`、`02`、`08`、`HRLHLHPDF607IMG`、`HRLHLHPDFC48IMG`；GUID-08D4E27F 与 3.0 和 5.0 字节相同；
    - `HRLHLHPDFC49IMG` 是日文 2.2 至 2.2 Update 2 的字节，不是 3.0 的；
    - 没有 3.0 的副本可比：`HRLHLHPDF323IMG`（OCCURS 格式 2，没有 UNBOUNDED，与 lrpdf323 相同）、`HRLHLHPDFC55IMG`（SET ADDRESS OF，OF 没有下划线）、`SOLARHRLHLHPDF810IMG`（CALL，HRLHLHPDF804 引用）。
  - 2.1 站点保留英文版到什么程度：Wayback Machine 存档的 140 张英文 2.1 的图中，ED21 有 139 张字节相同。不同的一张 `INTERFACEID2010IMG`，ED21 上是日文 2.1 至 2.2 Update 2 的旧字节，而存档是 3.0 的字节。没有发现 ED21 用 3.0 的文件替代旧文件的例子；该决定所依据的例子在 ED22U1、ED22U2 和 ED23。PM 于 2026-12-25 接受 ED21 作为 2.1 的依据（T0486）；ED22U1、ED22U2 和 ED23 仍排除在外（T0102）。T0485 据此把 `OPERATORIDEXT2010IMG`、`ITERATORID2010IMG`、GUID-451A097C、GUID-BA83AAC3、`HRLHLHDEBU04IMG`、`HRLHLHOOXT01IMG` 和 `HRLHLHPDFC48IMG` 的规格改为从 2.1 起，并有 `HRLHLHPDFC49IMG@2.1-2.2U2`；语法在所有级别都接受 `OPERATOR-ID` 的 `B-NOT`、`B-LEFT` 和 `B-RIGHT`。
- **8.0 唯一标为缺失的图**（T0485，2026-12-25）：BKCICIADISS053（Adis，在两个键列表中定义键）上的 GUID-1BC55C38。`https://www.amc.rocketsoftware.co.jp/manuals/VC80/Eclipse/GUID-1BC55C38-70C5-4673-A6BA-8496B90FCEF5-low.png` 可以取得，ED80 的字节相同；它是键列表的流程图，不是语法，所以它在 `lists/old.tsv` 中的行改为 `not-syntax`，8.0 不再有缺失的图。已保存到 `reference/micro-focus/visual-cobol-8.0-ja`。
- **2.2 至 2.3 是由 2.1 推断的。** 依据英文页面写上 2.1 的规格同时也写上 2.2 至 2.3（"2.1 有的，2.2 至 2.3 保留"）。这是推断，不是读到的：
  - 没有找到 2.2 至 2.3 的英文页面；
  - 2.2 至 2.3 的日文图落后于英文图（2.2 Update 2 的 `lrpdf603` 仍然没有画 OPTIONAL）。
- **2.1 至 2.3 的日文托管 COBOL 参考**：`https://www.amc.rocketsoftware.co.jp/manuals/{ED21,ED22,ED22U1,ED22U2,ED23}/html/<page>`，存于 `reference/micro-focus/enterprise-developer-{2.1,2.2,2.2-u1,2.2-u2,2.3}-ja/GUID-*`，即 85 个 JVM 族（`flag: none`）的页面，2026-12-22 按图像的 SHA-256 与 Visual COBOL 3.0 的页面（`…/manuals/VC30/Eclipse/<page>`）比较。下面各组按族计数，一个族可以同时在两组里（部分版本字节不同，其他版本没有页面），所以 67 + 17 + 29 大于 85。
  - 67 个族在五个版本的部分或全部中引用与 3.0 字节相同的图；这些规格写上这些版本。
  - 17 个族在 2.1 至 2.2 Update 2 中的图字节不同；2.3 与 3.0 字节相同。UNSTRING（GUID-09861D8F，2.2 Update 1 和 2）和语句列表（GUID-37768407）画的是同样的语法，所以由 3.0 的规格写上这些版本；其余 15 个转写为 `@2.1-2.2U2`（STRING 为 `@2.2U1-2.2U2`）。
  - 这些图缺少、但 Visual COBOL for Visual Studio 10.0 的 Cumulative Changes 标明更早出现的内容，写成 3.0 规格的 `known:` 行：构造函数、委托、迭代器和索引器的方法签名以及 CONSTANT 随 2.2 Update 1 出现（第 79 页）；命名参数随 2.2（第 84 页）；方法的 SYNC 随 2010 R4（第 95 页）。构造函数的访问修饰符和 STATIC 见于 2.1 的其他页面（HRLHLHPDFX06、GUID-AD6B1202）。
  - 六个族（GUID-123C80FB、129A6E5F、7FC564F6、81641E74、C13D0E12、DFCD0020：集合的字面量键、INVALID KEY 和结束标记；没有类型的级别 78 字段）的其他较新语法没有更早的日期：语法为 2.3 之前的版本加上了标记。没有头部的构造函数语句，以及 READ 中字面量键之后的 INVALID KEY 和 END-READ，见于 2.1 的示例（GUID-AD6B1202、GUID-07B98262）。
  - 29 个族在一些 2.x 版本中没有页面，或页面画的是别的图。INSPECT、STRING 和 UNSTRING（2.2 Update 1 之前没有页面）写 `before: accepted`，因为它们是 2.1 语言参考的语句。ASSEMBLY-ATTRIBUTES 依据英文 2.1 的 HRLHLHPDF212 的文字写上 2.1 和 2.2。方法签名（从 2.2 Update 1 起，第 79 页）和 ATTRIBUTE-ID（从 2.3 起，第 71 页）写 `before: flagged`。
  - 2.1 至 2.3 的表达式页面（GUID-CF8F85BD）只画 expression、一元、二元、方法调用和下标表达式、literal 和 identifier；3.0 的 14 种表达式没有画。10 种写 `before: accepted`：对象属性、连接、object-view 和 type of identifier 依据英文 2.1 语言参考（HRLHLHCLANU045F008、014F006、045F010、045F013）；TABLE OF、SIZE OF、INSTANCE OF 和括号依据 2.1 托管页面中的示例；RUN（2.2，第 84 页）和 METHOD（2.1，第 88 页）依据 Cumulative Changes。4 种写 `before: flagged`，因为 2.1 没有页面出现它们：CONTAINS、用方括号的引用修改，以及 NEW 和链式构造函数的属性初始化（PROP）。
- **托管页面不在 Wayback Machine 上**（2026-12-22）。
  - `documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.enterprisedeveloper.eclipsewin/GUID-` 的 CDX（前缀，2012 至 2025 年共 16075 个存档）中没有 JVM 族的 42 个页面或 85 个图像中的任何一个。
  - 按它们的 ID 在整个 `help/topic/` 上过滤的查询返回 503（"Temporarily Offline"）。
  - 因此没有 2.x 的英文图能为它们定日期；能定日期的是日文图和 Cumulative Changes。
- **TRY：CATCH 从哪个级别起可以省略标识符**（2026-12-22）。从级别 16 起；级别 12 至 15 必须写。
  - 级别 12：Net Express 5.0 的 `lhpdfc0h.htm`（`reference/micro-focus/net-express-5.0`，Wayback 20061018190417）对每个 `CATCH` 的 `identifier-1` 有语法规则和一般规则，没有省略它的规则；其图 `lhpdfc0h.gif` 无存档（`2006`、`2007` 返回 404）。Server Express 5.0 和 5.1 的日文 `lrpdfc0h.gif` 画的是 `{ CATCH 一意名-1 無条件文-2 } ...`，与 2.1 至 2.3 的日文图字节相同。
  - 级别 16：英文 2.1 的 `HRLHLHPDFC0H`（Wayback 20130310212748）引用 3.0 的图 `GUID-56C6A560-…-low.png`，并增加一般规则 "If identifier-1 is omitted, it is equivalent to specifying the special register EXCEPTION-OBJECT"；该图无存档（`20130310212748`、`2013`、`2014` 返回 404）。2.1 的托管 COBOL 参考（`GUID-A29D74AC`）把 `CATCH` 和 `FINALLY` 画在方括号里。
  - 级别 12 的测试所依据的 Net Express 5.0 保留字表（`lhares01`）只把 `TRY` 和 `CATCH` 列为字，不画语法，因此与此不矛盾。
  - 级别 13 至 15：未找到页面；沿用级别 12 的规则。
- **2.x 缺少的语言参考图族**（T0102，2026-12-22）。这 55 个图族现在都写上了 2.1、有自己的 2.x 规格，或写了 `before:`。
  - 用 SHA-256 比较 `https://www.amc.rocketsoftware.co.jp/manuals/{ED21,ED22,ED22U1,ED22U2,ED23}/html/<page>` 的图与 VC30 的图；289 个文件存放在 `reference/micro-focus/enterprise-developer-<v>-ja`（`sources.tsv`），另有 ED23 的 RM/COBOL 12 版一章的三个页面（GUID-B364669E、GUID-C343BC7C、GUID-728852C4）。
  - 2.1 至 2.3 的页面引用的 15 个图族的图与 3.0 字节相同（JVM 的 DISPLAY、ACCEPT、EXIT、GOBACK、SORT、MOVE 语句、局部声明、类型说明符、方法名、DECLARE、集合的 CREATE 和 RESET，以及 RM/COBOL 2.0 版一章的 ASSIGN、ORGANIZATION 和 STOP RUN）；BKUIUIWNSYS003F003 的三幅图从 2.2 Update 1 起。
  - 重画且语法不同的，因此写成 `@2.1-…` 规格：类及其头部、JVM 参考的 SET、方法头部（GUID-8A2449BE，2.1 至 2.2 Update 2 以及 2.3）、RM/COBOL 2.0 版一章的 ACCEPT、DISPLAY、符号和 USAGE，以及 HRLHLHPDF60B 和 60C 的比较条件，2.1 至 2.3 用 60D 的图画出它们（lhpdf605.gif、HRLHLHPDF605IMG-low.gif）。
  - 3.0 的副本：2.x 规格提到的 85 张图，从 `https://www.amc.rocketsoftware.co.jp/manuals/ED30/Eclipse/<file>` 下载（2026-12-22），存入 `reference/micro-focus/enterprise-developer-3.0-ja`（`sources.tsv`）；其中 ED23 也有的 83 张与 ED23 的副本字节相同（GUID-8A2449BE 也与 VC30 相同），所以称“与 3.0 字节相同”的规格都有存档的副本为据。ED30 中没有（404）：HRLHLHDRMF04IMG，只属于 RM/COBOL 2.0 版一章的图。
  - 用 2.1 页面的正文核对与 3.0 字节相同的 15 张图：11 张一致；4 张只有一部分只靠图，因为 amc 在 2.x 的包中提供 3.0 的字节：DISPLAY 的 literal 和 WITH NO ADVANCING（GUID-0740A5E1）、EXIT 的 CYCLE（GUID-331BF2A9）、方法的 constraints-paragraph（GUID-2D5E9319）、MOVE 发送的 literal（GUID-CC6330AE）；各规格在 `#` 行中注明。
  - 由《Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0》定年（`reference/micro-focus/visual-cobol-12.0-eclux-en`；PDF 位于 `docs-be.rocketsoftware.com/bundle/visualcobol_rn12_120_pdf/raw/resource/enus/…vvc120.pdf`，`api/…/resource/` 的 URL 返回 JSON 元数据）：U 函数随 2.2 Update 2（第 84 页），XML GENERATE 的 NAME、TYPE、SUPPRESS 随 2.2 Update 2（第 84 页），字段上的 CONSTANT 随 2.2 Update 1（第 88 页），ATTACH 和 DETACH 随 2.2（第 92 页），`$REGION` 以及 DBCS、KANJI、JAPANESE 字类测试随 2.3 Update 1（第 75、76 页），DECLARE 随 2.0（第 101 页）。
  - `JAPANESE` 比这份清单说的更早：NCHAR 一章在 COBOL 3.2（级别 10；HP 为 MPE/iX 5.0 印行的 Additional Topics 的 additional-topics-49.htm，`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0`）、Net Express 5.0（`lhedbc0u.htm`）和英文 2.1（HRLHLHEDBC0U）中就有这个类测试，所以语法从级别 10 起有它；“new and updated”也涵盖它（T0239）。
  - amc 在 2.x 的文件包中提供 3.0 的文件：该版本没有页面引用的图（ED22U1 和 ED22U2 的 GUID-19C46888 与 GUID-BEFE7D3F，ED22U2 中带 EQUAL 和 EQUALS 的 GUID-DAF10DD2，ED23 的 GUID-C858519F），以及 2.x 页面画的是旧图、却以 3.0 名字提供的图。因此只靠 2.1 英文页面引用的文件名来定年的图不采用：`STOP ITERATOR`、`INSPECT` 的书写形式 5、`ITERATOR-ID` 和 `XML PARSE` 按英文 2.1 的正文转写（HRLHLHPDFC06、HRLHLHPDF90C、2.1 至 2.2 Update 1 的日文 HRLHLHPDFX14、HRLHLHPDFC0F）。
  - 在 amc 的 ED21 至 ED23 上读过：HRLHLHDBCS0ZU903（“DBCS and KANJI class tests are not supported”）、HRLHLHPDFC06、HRLHLHPDF809、HRLHLHPDF90C、HRLHLHPDFX14、HRLHLHPDFC0F、HRLHLHPDF60B、60C 和 60D、HRLHLHDRMF01 及 HRLHLHDRMF01U901 至 U935、GUID-09EFFEEC、GUID-4ED9B3DC（语句列表，ED21 至 ED22U2 没有 ATTACH 和 DETACH）、BKUIUIWNSYS003F003。
  - 返回 404：五个版本中的 HRLHLHDRMF01U901、902、905、910、925 至 935；ED23 中的 U906 和 U907；ED21 中的 BKUIUIWNSYS003F003；ED23 之前的 GUID-E7356F19；ED22U2 之前的 GUID-FF194F09；五个版本中的 GUID-9D3EA245（`$REGION`）；五个版本中的图 GUID-501EA7C4、AA225442、AB420206、CEC56D88、30277FCB、E8D2C1D1、63DF25DD 和 5654E958；ED23 之前的 C858519F、4D853FB7、B06EF9E6、EE1CD0E2、120E9C49、1CDEB574 和 279929B9。
  - 2.3 Update 1 中的 `$REGION`（2026-12-25 检索，T0404）：`ED23U1/html/` 中 GUID-9D3EA245 同样返回 404，ED23U1 的 HRLHLHCOMP0J（条件编译）只列出 `$IF`、`$ELSE`、`$END` 和 `$DISPLAY`；最先有 GUID-9D3EA245 的是 ED23U2 和 VC23U2（GUID-C858519F）。12.0 的 Cumulative Changes（第 75 页）把 `$REGION` 记在 2.3 Update 1，它是较晚的手册，以它为准：语法标记为 `MF<VC-2.3-U1`。
  - 12.0 与 10.0 的 Cumulative Changes 没有给出日期的：INSPECT 的 TRAILING、布尔 COMPUTE、STOP ITERATOR、XML PARSE 的各短语、ACCEPT FROM ENVIRONMENT（书写形式 6）、ALLOCATE、FREE、JSON GENERATE，以及 RM/COBOL 一章的 CODE-SET、RECORD DELIMITER 和 CONTROL 子句。
- **amc 上留下的 2.1 到 2.3 英文图片**（T0103，2026-12-22）。ED21 到 ED23 站点在日文页面旁还保留着英文版的图片；其中 63 个已存档（`reference/README.md` 中 T0103 的两行）。
  - 断代规则：该版本有可读页面点名的图片（`reference/micro-focus/enterprise-developer-2.1-en` 的英文 2.1，以及日文站点上留下的英文页面，如 2.2 Update 2 的 GUID-FF194F09）可以为其语法断代。只有某版本站点上有、却没有该版本可读页面点名的图片，不把级别提前：保持较晚的界限（PM 决定，T0103）。
  - 由可读页面断代：`PERFORM` 书写形式 3 的 KEY 和 VALUE（2.2 Update 2 的 GUID-FF194F09 点名 GUID-4FAFD785）；不带 SEPARATE 的 TRAILING（2.3 的 HRLHLHDRMF01U908 点名 GUID-120E9C49）；BINARY(n)、COMP-4(n)、COMP-5(n)（2.3 的 HRLHLHDRMF01U909 点名 GUID-19C46888）；2.1 中的 USAGE BIT（GUID-BA7A2ACD，由英文 2.1 的 HRLHLHPDF40Q 点名）。
  - 英文 2.1 中没有的：>=、<=、EQUALS 和 EXCEEDS 之前的 NOT（HRLHLHPDF605IMG 和运算符表 HRLHLHPDF616IMG 到 623IMG）；`CHAIN` 的 ON EXCEPTION 和 ON OVERFLOW（HRLHLHPDF812IMG）；`INVOKE` 中可省略的 OF 和 IS（HRLHLHPDF922IMG）；DATE-AND-TIME 和 DAY-AND-TIME（HRLHLHPDF802IMG）。
  - 只在站点上（因此不用于提前断代）：GUID-2C833D31 首见于 ED22U1；`READ` 的图片 HRLHLHPDFB06IMG、B09、B10 在 ED22U2 重画；HRLHLHPDFC11IMG、C14、GUID-924AD690、CAD90412、C7FFE7AA、HRLHLHPDF804IMG 到 822IMG 在 ED23 上是 4.0 的字节。
  - 返回 404：GUID-4FAFD785 在 ED21、ED22、ED22U1、ED30；GUID-FF194F09 在 ED21 到 ED22U1；GUID-70A5E06D 在 ED23；HRLHLHPDF810IMG-low.png 在 ED21 到 ED23；GUID-53ED6D97、0A73140E、2A637728 和 5A2A8882（`.png`）在 ED21 到 ED23；GUID-C343BC7C 和 GUID-B06EF9E6 在 ED21 和 ED22U2；HRLHLHDRMF04IMG 在 ED23；ED30/html/*（3.0 在 ED30/Eclipse 下）。
  - Wayback Machine：没有 GUID-70A5E06D（availability API）和 HRLHLHPDF810IMG（CDX 为空）的存档，2026-12-22。
  - NX 到 VC for VS 10.0 的 Cumulative Changes 没有给出以下内容的日期：`PERFORM` 中的 KEY 和 VALUE、DATE-AND-TIME、POSITION、EQUALS、`SET` 中的 ADDRESS OF、行顺序文件的 RECORD DELIMITER。

<a id="mfunit-failed-test-cases"></a>
## Micro Focus：MFUnit 失败的测试用例的报告

**2026-12-22 再次查找，没有结果**（台账 T0027）：`mfurun` 的文本报告和 JUnit 报告如何表示失败的测试用例，以及 `MFU-FAIL-RETURN-CODE` 的值。结论在 [mfunit.md](../execution/mfunit.md#查找过的资料)。

- docs.rocketsoftware.com 对每个页面 URL 都返回同一个查看器外壳。它的搜索（`POST /api/khub/clustered-search`）和主题内容（`GET /api/khub/maps/<map>/topics/<topic>/content`）返回正文。
- “Fail message”：Visual COBOL 和 Enterprise Developer 7.0 至 12.0 英文版和日文版的 “Example - text file results”（GUID-F0EE10E3）。Enterprise Developer 12.0 for Visual Studio 的页面列出四个测试用例，三个通过、一个出错，出错的下面有 `Fail message count : 000000000`；没有失败的。
- “Completed / Failed”：没有 MFUnit 页面，只有 Rocket 其他产品的页面。
- “MFU-FAIL-RETURN-CODE”：7.0 至 12.0 的 “Test Output Examples”（GUID-82AD0B05），使用它但没有给出值。
- “\"Overall Result\" Failed”：又是 GUID-F0EE10E3，以及日文版 Visual COBOL 7.0 至 9.0 和 Enterprise Developer 7.0 至 9.0 for Visual Studio 的 “例 - MFUnit テストの実行”（Jenkins）。该页显示的是 `mfurun` 的控制台而不是报告：`Completed test case : MFUTASCI - Failed`、`Generating junit xml : TEST-MFUTASCI.xml`（夹具和测试用例同名，所以看不出文件按哪个命名）以及带 `Overall Result : Failed` 的汇总。没有下载：它解决不了任何未决点。
- 元数据（`MFU-MD-`）：“Examples of using Metadata”（GUID-15EA3CE8）和 “Using Dynamic Metadata”（GUID-2C988499），日文版已在 `reference/` 中。它们给出字段名和作用，但没有给出 PICTURE，所以 `mfunit.cpy` 仍然无法声明它们。

<a id="euc-halfwidth-kana-columns"></a>

## Micro Focus 与 Pro\*COBOL：列中的 EUC 半角片假名

2026-12-22 查证（账本 T0154）。Micro Focus 按字节计算源代码行的列：其手册说，Shift-JIS 半角片假名在 EUC 中变成两个字节，会使源代码移位，从而无法编译。Pro\*COBOL 方面，Oracle 没有页面给出输入行的单位：在那里按 `--encoding` 的字节计数是用户 2026-12-22 的决定，依据是 T0139 的间接证据（见[上文](sql.md#procobol-multibyte-columns)）。两者都按字节计数时，EUC 半角片假名算两列，两种计数不再把一个字符放进不同的区域。建议：取消 T0123 的拒绝，按字节计数。

- **Micro Focus：页面原文。**
  - FLAGEUC，消息 1092："Source code contains SHIFT-JIS Katakana characters which will not compile on the target machine due to codes expanding to two bytes and moving source code." 消息 1090："Alphanumeric literals contain 8-bit Shift-JIS Hankaku Katakana characters which will expand into 16-bit codes on EUC."（Visual COBOL 8.0 for Eclipse on Windows，`HRCDRHCDIRCH`；Visual COBOL 8.0 与 11.0 日文版同一页面 ID：「これらの文字は、2 バイトに拡張されてソース コードが変更されるため、ターゲット マシン上でコンパイルされません」）。Messages Reference 12.0：COBCH1090、COBCH1091、COBCH1092（`nlk1742953220937`、`rmb1742953221009`、`oan1742953221084`；只有标题）。
  - 可变格式："this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters"（Enterprise Developer 2.1，`HRLHLHINTR01U999`；Visual COBOL 11.0 日文版同一 ID：「1 バイト文字では最長 250 文字まで、2 バイト文字では最長 125 文字まで」；Object COBOL 4.1 `lrintr.htm`；Server Express 5.1 日文版 `lhintr.htm`）。上限是 250 字节。
  - 自由格式：UTF-8 源代码行的最大长度为源代码的 256 字节（Visual COBOL 11.0 日文版，`HRLHLHINTR01U008`）。
  - 术语表：列是 "A character position within a print line"，字符位置是 "the amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY"（Object COBOL 4.1 `lrglos.htm`；Visual COBOL 11.0 日文版 `HRLHLHGLOS01`，列位置与文字位置）。术语表说的是打印行；同一单位也适用于源代码行的列，这是推断。
  - 混合字面量：程序员须保证 DBCS 代码的两个字节不被拆开（Visual COBOL 11.0 日文版 `HRLHLHDBCS01S015`：「プログラマーは DBCS コードの 2 つのバイトが分割されないようにする責任がある」）。
  - EUC 半角片假名是"混合双字节字符"，不能用于 ALPHABET IS（Visual COBOL 11.0 日文版 `HRLHLHEDBC0I`）。
  - Object COBOL 4.1 Programmer's Guide 第 7 章（`prnals.htm`）：工具中的编辑与光标移动 "are by byte and not by character"，编辑器中 "You cannot split DBCS characters across margin boundaries"。
- **Pro\*COBOL。** Bug 1885390（9.2.0 修正），11.1（E05740-04）与 10.1 的日文 README：「SQL文に日本語半角かな文字を使用する場合に、SQLの長さが最大のリテラルより長いと、そのSQL文を保持する充填文字についてPro*COBOLで正しい長さが生成されませんでした」。说的是生成的 FILLER 的长度（以字节计），不是输入列。其余见 [Pro\*COBOL：列中的多字节字符](sql.md#procobol-multibyte-columns)。
- **IBM，仅作背景。** "column: A byte position within a print line or within a reference format line. ... A column holds one single-byte character."（Enterprise COBOL for z/OS 6.4 Language Reference，SC27-8713-03，术语表）。
- **查过但无结果。**
  - Visual COBOL 11.0 日文版（本地，全部页面）：半角カ、EUC、72/73 与バイト、桁、カラム、列。只有上述页面，以及 `$SET` 指令须在第 72 列以内结束（`HRCDRHCDIR0X`），未给单位。
  - Server Express 4.0 SP1 至 5.1、Net Express 5.0 至 5.1、Mainframe Express 3.0（英文，本地）：katakana；只有 Language Reference 的 DBCS 页面（`lhedbc0i`、`lhedbc0u`）和类库方法（asDBKatakana、asSBKatakana）。
  - Server Express 2.2、4.0 SP1、5.0、5.1 与 Net Express 5.0 日文版（本地，从 Shift_JIS 解码）：半角カ与 EUC 只出现在 5.0 与 5.1 的 `lhedbc01.htm`（ALPHABET：EUC 中半角片假名「シフト・コードと組み合わせて2バイトで使用される」，以及 NCHAR 示例）；5.1 的源代码格式页（`lhintr.htm`）用カラム，可变格式上限同上。没有关于 EUC 列的内容。
  - Pro\*COBOL for Windows Getting Started 9.2 与 1.8.77 日文版（J06341-01，https://docs.oracle.com/cd/F25597_01/document/oracle9i/920/windows/J06341-01.pdf，存于 `reference/oracle/t0154/`）：没有列、字节、EUC 或假名的内容。
  - 网络搜索，2026-12-22："Pro*COBOL 半角カナ EUC 72桁 バイト プリコンパイル"、"Micro Focus COBOL EUC 半角カタカナ ソース 桁 ずれ 2バイト 固定形式"、"\"Pro*COBOL\" \"1885390\""：只有 Oracle 指南及富士通、日立、NEC 的手册，与问题无关。
- **保存的页面（不提交）。** `reference/micro-focus/t0154/vc80-en-HRCDRHCDIRCH.html`（https://docs-be.rocketsoftware.com/api/bundle/visualcobol_dg4_80_html/page/HRCDRHCDIRCH.html）、`reference/micro-focus/t0154/msg12-*.json`（https://docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<page>）、`reference/oracle/t0154/J06341-01.pdf`。
- **对 Cobaltite 的意义。**
  - Shift_JIS 或 EUC 源代码（`--encoding`）中，固定格式的区域（7、8 至 11、12 至 72、73 至 80）按该编码的字节计算，Micro Focus 的读取与（按上述决定）Pro\*COBOL 块相同。两种计数不一致时的拒绝可以取消。
  - 测试应写明 `HRCDRHCDIRCH` 与 `HRLHLHINTR01U999`：一行 EUC，其半角片假名把文字推过第 72 字节（作为第 73 至 80 列被忽略）；同一行用 Shift_JIS 时仍在 B 区。
- **其他方言（台账 T0157，2026-12-22）。** Cobaltite 现在对 MF、IBM 和 GC，以及凡是 Pro\*COBOL 读取源程序的地方按字节计数；其他方言保持 Koopa 的列。
  - IBM：上面的术语表在 SC27-8713-03 第 809 页；现把它作为 IBM 方言的规则，不只是背景。
  - GnuCOBOL：cobc 3.2（MSYS2 版），`-std=default`、`mf` 和 `ibm`，固定格式的一行 `MOVE 'ｱｱｱｱｱｱ' TO K` 后接 `DISPLAY 'A' 'B'`，其 `'B'` 在 Shift_JIS 中位于第 68 到 70 列：Shift_JIS 显示 `AB`，同一行用 EUC-JP（每个片假名 X'8EB1'）显示 `A`，即 `'B'` 按字节落入第 73 到 80 列。
  - 富士通 NetCOBOL 12.2 Language Reference（B1WD-3477-04ENZ0）参考格式（1.5）：区域按 “character position” 划分，没有说明源程序行按字节（只对数据而言：“The number of character positions is equal to the number of bytes”，USAGE 子句，5.4.17）。不作为源程序的依据。
  - ACUCOBOL-GT 8.1.3 Reference Manual：标识区为第 73 到 80 列；没有关于多字节字符所占列的说明。
  - 尚未查找：ILE、RM/COBOL、日立 COBOL2002、NonStop、ISO 标准。在找到页面之前保持 Koopa 的列。
  - 测试：`fixed_format_columns_count_bytes_of_the_encoding`、`pro_cobol_columns_of_euc_and_shift_jis`（apps/cobaltite-cli/tests/input.rs），`columns_count_bytes_by_dialect`（crates/cobaltite-grammars）。

<a id="mf-tab-stops-in-bytes"></a>

## Micro Focus：多字节字符后的制表位

研究于 2026-12-22（台账 T0215）。`SOURCETABSTOP` 的制表位按行的列计数，而 Micro Focus 的列是源程序的字节，所以制表符前一个两字节的字符占到制表位为止的两列。没有页面直接就制表符这样说：证据是间接的（◐），与列本身的证据同一等级。IBM 和 GC 也按字节计项目的制表符长度。

- **Micro Focus：页面所说的。**
  - `SOURCETABSTOP`：“Sets the tab stop boundary in effect. When the Tab key is pressed, the cursor advances n spaces to position itself on the next specified tab position”；“Setting NO-SOURCETABSTOP stops spaces being inserted when a tab is encountered”（Visual COBOL 8.0 for Eclipse on Windows，`HRCDRHCDIRCE`，保存在 `reference/micro-focus/t0215/`；8.0 和 11.0 的日文版，同一 ID）。它没有给出制表位的单位。
  - 制表符在划分区域之前展开：Upgrading to Visual COBOL for Visual Studio 10.0 第 15 页（GUID-66D06BD6），IDE 的制表符可能把代码放进第 1 到 7 列。
  - 固定格式和可变格式的列是字节：FLAGEUC 的消息 1092（`HRCDRHCDIRCH`）和 `HRLHLHINTR01U999`（[euc-halfwidth-kana-columns](#euc-halfwidth-kana-columns)）。
  - 所以制表位是行的一列，即一个字节。若改按字符计，制表位就和它们用来划分区域的列不在同一个尺度上。
- **IBM。** 没有页面说明源程序中的制表符如何读：Enterprise COBOL 6.4（SC27-8713-03、SC27-8714-03）和 COBOL for Linux on x86 1.2（SC28-3117-01、SC28-3118-01）只在代码页表中出现“horizontal tabulation”。项目的制表符长度和制表位（Koopa 的）按 IBM 的列计，即“a byte position”（SC27-8713-03，第 809 页）。
- **GnuCOBOL，实测**（cobc 3.2，MSYS2 ucrt64，`-std=default`、`mf` 和 `ibm` 相同）：固定格式的一行，`DISPLAY` 一个字面量、40 个空格、一个制表符和 `"B"`。按字符计，制表符停在 64，`"B"` 会显示；按字节计停在 72，`"B"` 在第 73 到 75 列。

| 字面量 | 编码 | 制表符前的字节 | 制表符前的字符 | cobc 3.2 |
| --- | --- | --- | --- | --- |
| `"あ"` | UTF-8 | 64 | 62 | `"B"` 被忽略 |
| `"ああ"` | Shift_JIS | 65 | 63 | `"B"` 被忽略 |
| `"a"` | ASCII | 62 | 62 | 显示 `aB` |

- **搜索无结果。**
  - 本地 `reference/micro-focus/`，在 Server Express 4.0 SP2、Object COBOL 4.1、Net Express 5.1 WS1 以及英文 Visual COBOL 11.0 和 12.0 中搜索 “tab stop”、“tab position” 和 “tab character”：只有行顺序文件（运行时开关 T，`fhdire.htm`）、编辑器（`utedit.htm`）、把制表符转成空格的 RM/COBOL 迁移说明（`cgrmci.htm`）和 CSQL-I-049（COBSQL 只支持 `SOURCETABSTOP"8"`）。没有关于 DBCS 字符后制表符的内容。
  - 更早的手册没有这个指令（Net Express 3.0 到 4.0、Server Express 2.0 和 4.0 SP2、Object COBOL 4.1）。
- **Cobaltite 的做法。** `tokens::with_tab_stops`（crates/cobaltite-core）按给定的每个字符的列数计制表位；`SourceCharacters`（crates/cobaltite-cobol）给出 `--encoding` 的字节。IBM 和 GC 的制表符来自项目，由 `ProgramArea` 按字节计。测试：`tab_stops_count_bytes_of_the_encoding`（apps/cobaltite-cli/tests/input.rs），`tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce`（crates/cobaltite-core）。

<a id="micro-focus-include-column"></a>

## Micro Focus：++INCLUDE 的列

**2026-12-22 查找。** 语言参考把 `++INCLUDE` 放在第 8 列；指令 `PANVALET` 的页面说在 A 区或 B 区。Cobaltite 采用语句的语法规则即第 8 列，拒绝注释行中或程序文本行首的其他列的 `++INCLUDE`。结论：[compatibility.md](../dialects/compatibility/README.md)，`LIBRARIAN` 和 `PANVALET`。

- 第 8 列，“必须大写”：The ++INCLUDE Statement，Enterprise Developer 2.1（英文）和 Visual COBOL 11.0（日文）的 HRLHLHCOMP0I；Object COBOL 4.1、Net Express 3.0 和 4.0、Mainframe Express 2.5 SP1 的 `lrcomp`。
- A 区或 B 区：PANVALET，Visual COBOL 11.0（日文）的 HRCDRHCDIR93；Object COBOL 4.1 的 `cyadir`。
- 最新的 Visual COBOL 12.0（英文）仍然矛盾：The ++INCLUDE Statement，HETE0En8QamYlmViTKEfDA，“must begin in column 8”；PANVALET，J4cMXaAKOg3eOwXUuYa1dg，“starting in Area A or Area B”。Server Express 4.0 SP2（日文）同样分歧：`classic/lrcomp.htm` 18.4.2 为第 8 列，`cyadir.htm` 的 PANVALET 为 A 区或 B 区。
- `-INC` 在两类页面上一致：第 1 列（E9Gub0QV2IfurLXDqffFSw；LIBRARIAN，aDdDKFRpe93Kz7gBpzY9Rg）。PANVALET-INCLUDES-IN-COMMENTS（V0IyTIgAqQoj6LDYUYb8ZQ）没有说列。
- `reference/micro-focus/` 中任何版本都没有判定哪一方的页面。“Area A or Area B”的说法只出现在 PANVALET 指令页面（Object COBOL 4.1、Server Express 1.0 至 2.2 SP1、Visual COBOL 12.0），从不出现在语言参考中。因此注释行中或程序文本行首的其他列的 `++INCLUDE` 被拒绝，消息列出两个页面 ID。
- `PANVALET"1"` 忽略该语句，“that is, no error message is generated”（J4cMXaAKOg3eOwXUuYa1dg）：注释行中其他列的 `++INCLUDE` 不给消息，因为两种读法的结果都是什么也不做；程序文本中仍被拒绝，因为解析在那里中断。
- 自由格式：两个页面都没有说 `++INCLUDE` 在自由格式中写在哪里（第 8 列和 A 区、B 区都是固定格式的用语），因此自由格式中任何列的 `++INCLUDE` 都被拒绝。
- 查找无结果（2026-12-22）：Enterprise Developer 12.0 的“About Panvalet”“About Librarian”页面（Mainframe Access 的安装，没有列的规则）；Wayback Machine 的 CDX API 和 Visual COBOL 6.0 页面 HRCDRHCDIR93 的快照都返回 503。

**TRUNCINC 只能在第一行之前。** `TRUNCINC` 是“$SET: Initial”，之后的 `$SET` 中的 `TRUNCINC` 和 `NOTRUNCINC` 被 Cobaltite 拒绝。

- Visual COBOL 12.0，TRUNCINC，BRiMJM_KwBhc0QKOTiep9A：“$SET: Initial”，取值 8 到 255，默认 `TRUNCINC"10"`。
- Visual COBOL 12.0，Key to Compiler Directives，lEF4ca4sYyeWktZC6C4gow：“Initial”的意思是“only allowed on a $SET statement before the first line of COBOL code”。
- Visual COBOL 11.0（日文）HRCDRHCDIRCC：“$SET： 最初の行”，即 Initial 的译文。Server Express 4.0 SP2 没有 TRUNCINC（那里由 `TRUNCCOPY` 涵盖 `++INCLUDE` 的名称）。

<a id="micro-focus-command-line-linkage-with-charsetebcdic"></a>

## Micro Focus：CHARSET"EBCDIC" 下的 COMMAND-LINE-LINKAGE

**2026-12-22 检索。** 没有页面说明 `COMMAND-LINE-LINKAGE` 交给主程序的命令行在 `CHARSET"EBCDIC"` 下是否转换为 EBCDIC。Cobaltite 在程序开始前拒绝这种情况，`run` 和编译后的程序相同；没有参数时程序照常运行。结论见 [compatibility.md](../dialects/compatibility/README.md) 的 `CHARSET"EBCDIC"`。

- COMMAND-LINE-LINKAGE，Visual COBOL 11.0（日文）的 GUID-5C6BEF2F：只有参数（长度和文本），没有提到 EBCDIC 或 CHARSET。
- 可调参数 `command_line_linkage`，Visual COBOL 3.0 至 11.0 和 Enterprise Developer 5.0 至 11.0（日文，都在 `reference/micro-focus/`）的 HRRTRHRTCF05：没有提到 EBCDIC。
- CHARSET，Visual COBOL 11.0 的 HRCDRHCDIR1T：只说接收或返回字母数字数据的库例程在 EBCDIC 下不工作，因为这些数据必须是 ASCII；没有提到命令行。
- Server Express 2.0 的 Programmer's Guide to Writing Programs 8.11（`prnals`）：DISPLAY、ACCEPT 和交给系统的名字会转换；没有提到命令行。
- `ACCEPT … FROM COMMAND-LINE` 在 `CHARSET"EBCDIC"` 下同样被拒绝（它是 `ACCEPT` 的扩展，8.11.2 说对 EBCDIC 数据不支持）。

<a id="mf-dollar-column"></a>

## Micro Focus：指令行中 `$` 的列

**2026-12-22 查找（台账 T0182）。** 找到的所有 Micro Focus 页面都把 `$SET`、`$IF`、`$ELSE`、`$END` 和 `$DISPLAY` 的 `$` 放在固定格式（以及可变格式）的第 7 列、自由格式的第 1 列；没有页面说明编译器如何处理其他位置的 `$`。Cobaltite 对 MF 拒绝这样的行；对 GC 则在固定格式和可变格式中与 cobc 3.2 一样读取。自由格式中缩进的行仍不是指令，这与 Koopa 的测试（其自由格式 `Directives.stage` 中的 `-[ $display ...]`）以及 `EXEC SQL` 块中 PL/SQL 的 `$` 行一致；在这类块之外，所有方言都拒绝它。结论见 [input.md](../using/input/README.md#micro-focus-的指令)。

- `$SET`：“the $ character must be in column 7”（HHBUCHCOMP08，日文版 Visual COBOL 8.0、11.0 和 Enterprise Developer 2.3）；固定格式下“place the $SET statement in column 7 on the first line of the program”（COBSQL，Visual COBOL 12.0 的 vpw1742952351254）。
- 条件编译：“a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source”（Enterprise Developer 2.1 的 HRLHLHCOMP0J；Visual COBOL 11.0 的 dWJcfTu5q8~Ds0KaT3rEyw；Visual COBOL 12.0 的 AKAY0qIL~GWOgN13Eu~kiQ；Net Express 5.1 WP1 和 Server Express 5.1 WP2 的 `lhcomp0j`；Net Express 3.0 和 Object COBOL 4.1 的 `lrcomp`，后者只有 IF、ELSE 和 END）。
- 自由格式：第 1 列是指示区，`$` 在那里表示“special line (for example, directive, conditional compilation)”（Free Format，Visual COBOL 12.0 的 qEqyn_rdUHZxTI1S~ofKyA）。缩进的 `$` 不在任何列表中。
- 可变格式：各区与固定格式相同（Visual COBOL 12.0 的 OBGYGeKWSP4ZyaeXvNcpBQ）。
- 未提及：Object COBOL 4.1 的 `cyadir`（`$SET` 中的指令“must not exceed column 72”，对 `$` 只字未提）；SOURCETABSTOP（HRCDRHCDIRCE）只展开制表符，因此默认值 8 时，`$` 之前的制表符使它落在第 9 列。
- GnuCOBOL，cobc 3.2 用 `-std=default` 和 `-std=mf` 实测：`$` 在第 8 列或第 12 列、在制表符之后、在自由格式中缩进的 `$SET`、`$IF`/`$ELSE`/`$END` 和 `$DISPLAY` 都被接受并执行（第 12 列的 `$SET CONSTANT` 使 `$IF ... DEFINED` 成立；`$DISPLAY` 输出了其文本）；同一行其他文本之后的 `$DISPLAY` 报“invalid symbol '$'”。
- 在 `EXEC SQL` 块内，无论用哪个预编译器，缩进的 `$` 行都不拒绝：对 Micro Focus，自由格式中第 1 列不是 `*`、`/`、`D` 或 `$` 的行是“normal source line”（qEqyn_rdUHZxTI1S~ofKyA），因此它是交给 SQL 预处理器的语句文本；cobc 3.2 不编译 `EXEC SQL`（语法错误，实测；它还把其中 PL/SQL 的 `$IF` 报为“invalid IF directive”），因此 GnuCOBOL 的预编译器先处理该块。在这类块之外读入 GC 缩进的指令仍未解决（T0457）。
- 顺带发现：第 1 到 6 列有序号的 `$IF` 没有开启分支，两个分支都被编译；指令前填充到制表位的制表符使行尾又被当作程序正文读取。两者均已修正，测试为 `mf_dollar_column`。

<a id="mf-comp5-value-storage"></a>

## Micro Focus：COMP-5 和 COMP-X 上超出 PICTURE 的 VALUE

**查找于 2026-12-22（台账 T0191、T0192）。** COMP-5 和 COMP-X 上的 VALUE 受存储限制，而不是 PICTURE：`PIC 9(4) COMP-5 VALUE H"8AE9"` 是 35561。COMP、BINARY、COMP-3 和 DISPLAY 保持 PICTURE 的限制。结论：[semantic-rules.md](../execution/semantic-rules.md)（`comp-5 = "wraps"`）。

- `reference/micro-focus/enterprise-developer-2.1-en/` 和 `enterprise-developer-11.0-ja/`：HRLHLHCLANU943（存储限制 COMP-5 和 COMP-X，“not affected by the TRUNC, COMP, and ALIGN Compiler directives”；H 值是按机器字节序排列的数）、HRLHLHCLANU014F002（H"nn" 数值字面量）、HRLHLHPDF40R（VALUE 在“the range of values indicated by the PICTURE clause or the USAGE clause”之内，不得截掉非零数字）。
- `visual-cobol-11.0-en/`：x8Z6XLzodKj7q_Fs5M9XZQ（VALUE 子句，同一规则）。oeQ~lmEDunT01ly3h64sHA（另一方言的格式规则）和 tGuHT1MntqOzDg9S7O22DA（Report Section 的 VALUE）只说“PICTURE clause”；NwOth74Esi1T1AIdlMUCvg 是 ACUCOBOL 的 USAGE 页，不是 MF 原生。
- `visual-cobol-11.0-ja/`：HRCDRHCDIR73（TRUNC 只提到 COMP、BINARY 和 COMP-4）和 HRCDRHCDIR20（COMP-5"2"）。
- COMP-X 上 VALUE 超过 9 的个数的示例：`server-express-4.0-sp2/uiadis.htm`（`pic 9(2) comp-x value 126`）、`uisckb.htm`（`pic 99 comp-x value 255`），`object-cobol-4.1/` 中相同。Visual COBOL 和 Enterprise Developer 的目录中没有这样的示例，任何目录中都没有带 H VALUE 的 COMP-5 示例。
- 编译器消息（`vcedmessages-12.0-en/`、VC 3.0–11.0 ja 的 COBCH*.html、SE 4.0 SP2 的错误页）：没有关于 VALUE 超出 PICTURE 的消息。

<a id="mf-dbcs-strictness"></a>

## Micro Focus DBCS"3"：PIC N 的 VALUE、向字母数字项的 MOVE、比较

**2026-12-22 查找（台账 T0190、T0193）。** 在指令 `DBCS` 下，手册禁止以带引号的字面量作为 DBCS 项的 `VALUE`，也禁止 DBCS 项与字母数字项比较，两者仍然拒绝。对于把 DBCS 项移到更长的字母数字项，各页面互相矛盾；只有 `NODBSPACE` 时 DBCS 空格就是两个单字节空格，这时用 x"20" 填充。结论见 [compatibility.md](../dialects/compatibility/national-dbcs.md#micro-focus-的国家字符和-dbcs-数据项)。

- `VALUE`：“if the category of the item is DBCS the literal in the VALUE clause must be of category DBCS”（VALUE Clause (DBCS)，HRLHLHDBCS0X；Visual COBOL 11.0 英文版 6Tlwicy59myjFRX_0OWDvA；Mainframe Express 3.0 `lhdbcs0x.htm`）。
- 带引号的字面量：“A nonnumeric literal is of category alphanumeric, not DBCS, regardless of whether it includes DBCS characters”（Mixed Literals，HRLHLHDBCS01S015；Visual COBOL 11.0 英文版 FuJ~ooc9Kph9kw~JYp22Bw；Server Express 4.0 SP2 `lhdbcs01.htm`）。
- 带引号的 NCHAR 字面量只在指令 `NCHAR` 下存在（`lhedbc01.htm`，ChaNz~ntN~q7s4oGmJTnsw），而“NCHAR および DBCS は、相互排他的な指令です”（HRCDRHCDIR4J）。
- MOVE (DBCS)，HRLHLHDBCS16（Visual COBOL 11.0 英文版 jSj7xr8gYPnWsUpxtWCAAA，12.0 版 6UlFPq15~cAD0ZgL729Pbw）：数据项“can be mixed freely”，“truncated or padded on the right with DBCS spaces”。
- Mixed Data Items，40QTXoFe5w1Rp8oV1~mJeQ：含 DBCS 字符的字母数字项中“Each space character is represented by the SBCS code for space”。
- 一般 MOVE，coCjRdkXPXzYULBDaoBD8g（Visual COBOL 12.0 的 Dia~MFEhXJ0FD4eLtnMpHQ；Server Express 4.0 SP2 `lhpdfa02.htm`；Object COBOL 4.1 `lrpdfa.htm`）：“If either the sending or receiving item is a DBCS (USAGE DISPLAY-1) item, then both must be DBCS items”。
- DBSPACE，HRCDRHCDIR2J：`NODBSPACE` 时双字节空格是两个 ASCII 空格 x"2020"；`MF"7"` 以上默认 `DBSPACE`。因此前两个页面在 `NODBSPACE` 下一致，在 `DBSPACE` 下不一致。
- 关系条件：“Each operand must be either a group item or of class DBCS”（HRLHLHDBCS0ZU902，BhBiya9FNlxj9YI324stIA）；“Only the figurative constant SPACE(S) can be a DBCS literal”（HRLHLHDBCS01U777）。`DBSPACE"MIXED"` 只涉及与 `SPACE` 的比较。
- 内容相同、未改变的版本：Object COBOL 4.1、Net Express 3.0 至 5.1 WP1、Server Express 1.0 至 5.1 WP2（包括日文版 5.0 和 5.1）、Mainframe Express 2.5 SP1 和 3.0、Enterprise Developer 2.1、日文版 Visual COBOL 3.0 至 11.0、英文版 11.0 和 12.0；Wayback Machine 上的 Net Express 3.1 `atdbcs.htm`（快照 20210622004630）。
- 消息：COBCH0281 “Illegal use of DBCS field” 和 COBCH0215（Visual COBOL 12.0 消息）没有增加规则。
- **未找到：** 半个 DBCS 空格（奇数个字节）用什么填充，因此仍然拒绝；关于这种 MOVE 的知识库文章或论坛帖子（2026-12-22 的网络搜索，amc.rocketsoftware.co.jp、microfocus.com、community）；NCHAR MOVE 的转换表。

<a id="mf-values-of-ssrange-and-comp-6"></a>

## Micro Focus：SSRANGE 的 2 和 3、COMP-6 的 3 从哪个版本起有

`SSRANGE"3"` 由 3.0 引入。没有页面说明 3.0 之前是否有 `SSRANGE"2"`，或 2.2 Update 2 之前是否有 `COMP-6"3"`：它们是点 `UDI073` 和 `UDI074`。

| 手册 | SSRANGE 的值 | COMP-6 的值 |
| --- | --- | --- |
| Server Express 1.0 到 5.1 的 cyadir | 没有列出："The level of SSRANGE support required" | 1、2 |
| Net Express 5.1 WrapPack 1、Server Express 5.1 WrapPack 2 和 REUZE Developer 6.0d 的 rhcdir6q 和 rhcdir21（英文） | 1 | 1、2 |
| 2.1 到 2.3 Update 2 的 HRCDRHCDIR6Q 和 HRCDRHCDIR21（日文） | 1 | 1、2 |
| Enterprise Developer 3.0 和 4.0 的 Eclipse 版和 Visual Studio 2015 版的同名页面 | 1 | 1、2 |
| Visual COBOL 3.0 和 4.0 的同名页面；Enterprise Developer 3.0 和 4.0 的 Visual Studio 2017 版的 HRCDRHCDIR6Q | 1、2、3 | 1、2 |
| 5.0 到 11.0 的同名页面 | 1、2、3 | 1、2、3 |

- 两本 Cumulative Changes（从 Server Express 到 Visual COBOL for Eclipse (UNIX) 12.0，文件第 69 页；从 Net Express 到 Visual COBOL for Visual Studio 10.0，第 58 页）的 "What was new in 3.0" 写道："SSRANGE - this directive now has an additional option (3), which permits zero-length reference modified items at run time when bounds checking." 其中只有 3 是新的，两本书在其他地方都没有提到 SSRANGE。
- 所以只列出 1 并不证明没有 2：Enterprise Developer 3.0 和 4.0 的 Eclipse 版页面比产品本身旧，而产品有 3。
- 从 Enterprise Developer 2.2 Update 2 起，`ACU` 所设内容的列表中有 `COMP-6"3"`（GUID-338E190E），早于 COMP-6 的页面。两本变更手册都没有提到 COMP-6 的值。
- 在网上查过：2.3 Update 2 的 Visual Studio 2012 和 2015 版，以及 2.3 和 2.3 Update 1 的 `html2/`（www.amc.rocketsoftware.co.jp/manuals），都是 1 以及 1、2；2.1 和 2.2 的 `html2/` 返回 404。5.1 的英文页面在 docs-be.rocketsoftware.com（`netexpress_ug_51wrappack1_html`、`serverexpress_dg_51wrappack2_html`）。

<a id="mf-perform-type-section-ends"></a>

## Micro Focus：PERFORM-TYPE 与节的结尾

使用 `PERFORM-TYPE"OSVS"` 及同类取值时，从 Server Express 4.0 SP2 起（包括 Enterprise Developer 2.1 到 4.0），节的结尾和其最后一个段落的结尾是不同处。在此之前的版本中是同一处。使用 `"RM"` 时，所有手册都说是不同处。

| 手册 | 大型机取值下节的结尾 |
| --- | --- |
| Object COBOL 4.1、Object COBOL Developer Suite 4.1.40 和 4.2、Server Express 1.0、2.0、2.0.11 SP1 和 2.2 SP1 的 cyadir；COBOL for UNIX 5.0（HP MPE/iX） | 同一处 |
| Server Express 4.0 的 rhcdir53（英文） | 同一处 |
| Server Express 4.0 SP2、Net Express 5.1 WrapPack 1、Server Express 5.1 WrapPack 2 和 REUZE Developer 6.0d 的 rhcdir53（英文） | 不同处 |
| Server Express Remote Development Option、Visual COBOL 7.0 和 8.0 的 HRCDRHCDIR53（英文） | 不同处 |
| Enterprise Developer 和 Visual COBOL 5.0 到 11.0 的 HRCDRHCDIR53（日文） | 不同处 |
| Enterprise Developer 2.1 到 4.0 和 Visual COBOL 2.3 Update 2 到 4.0 的 HRCDRHCDIR53；Server Express 5.1 的 rhcdir53（日文） | 同一处 |
| Server Express 5.0 的 rhcdir53（日文） | 没有说明：只对 `"RM"` 有这句话。该版本位于 4.0 SP2 和 5.1 之间 |
| Server Express 4.0 SP2、5.0 和 5.1 的 cyadir（日文） | 同一处 |

- 2.1 到 4.0 的判定依据：其日文句子与日文版 Server Express 5.1 逐字相同，而后者的英文原文说是“separate”。之前（4.0 SP2、5.1、Remote Development Option）和之后（7.0、8.0）的英文页面也一致。所以是译文保留了更早版本的句子。
- Server Express 4.0 SP2 到 5.1 的日文 cyadir 重复了更早的手册，与同一产品的联机帮助不一致时不采用。
- 这里没有 Net Express 3.0、3.1 和 4.0 的该指令页面。它们处在 Server Express 2.x 与 4.0 之间，而这些手册都说是同一处，因此按此处理。
- 作为同一处时，两个结尾共用一个桶。在段落的结尾，两者的 `PERFORM` 中最后一个返回，并且两者一起计入两层的深度。
- 没有找到 2.1 到 4.0 的英文页面：
  - docs-be.rocketsoftware.com 有 Server Express 5.1 WrapPack 2、Net Express 5.1 WrapPack 1 以及 7.0 和更高版本；3.0 到 6.0 的 `dg2` 和 `dg4` 返回 404；
  - `reference/` 中 2.1、3.0、5.0 和 6.0 的英文页面不包括该指令的页面；
  - Wayback Machine 的 CDX 查询返回“Temporarily Offline”。

<a id="native-floating-point-default"></a>
## Micro Focus：HOSTARITHMETIC、NATIVE-FLOATING-POINT 及其默认值

**2026-12-22 查找（台账 T0195、T0196）。** 两个指令都被接受：它们的页面要求的都是 `run` 已经做到的。NATIVE-FLOATING-POINT 的默认值是 NONATIVE-FLOATING-POINT；说法不同的 Server Express 日文页面是翻译疏漏。

- HOSTARITHMETIC：Visual COBOL 8.0 和 11.0 的 HRCDRHCDIR8C（日文）与 Server Express 4.0 SP2 的 cyadir（日文）文字相同：默认 NOHOSTARITHMETIC，“$SET: 可能”作用于整个程序，没有 ON SIZE ERROR 时对 DISPLAY、COMP-3、COMP-6 目标截去高位十进制数字，以及排除的四种情况。语言参考说没有 ON SIZE ERROR 时结果未定义（Visual COBOL 11.0 的 yaGIFm~isanvDJYFRzN45g），有它时目标不变（X~izEPBZ_fizqEGvwTzZCw）。
  - 2026-12-22（T0211）起它设定 `run.size-error-decimal`，它排除的情况会结束程序：见[下文](#mf-size-error-without-phrase)。
- NATIVE-FLOATING-POINT 的效果：“NATIVE-FLOATING-POINT を設定すると、MAINFRAME_FLOATING_POINT 環境変数の設定に関係なく、IEEE 形式の浮動小数点データ項目が使用されます”（Enterprise Developer 11.0 的 HCOMCMFLTPS002）；“この環境変数の設定は、NATIVE-FLOATING-POINT 指令によってオーバーライドできます”（HCOMCMFLTPS007）；Server Express 5.1 WrapPack 2 的 chflpt.htm 英文相同。
- 它的默认值有两种说法：
  - NONATIVE-FLOATING-POINT：Visual COBOL 4.0、6.0、8.0、11.0 和 Enterprise Developer 3.0 的 HRCDRHCDIRBD（日文，amc.rocketsoftware.co.jp）；Visual COBOL 8.0 英文（`visualcobol_dg4_80_html`）。
  - NATIVE-FLOATING-POINT：Server Express 4.0 SP2、5.0、5.1 的 cyadir（日文，amc）。
- 起决定作用的第三方：docs-be.rocketsoftware.com 上同一版本的英文原文，Server Express 5.1 WrapPack 2（`serverexpress_dg_51wrappack2_html`）和 Net Express 5.1 WrapPack 1（`netexpress_ug_51wrappack1_html`）的 rhcdirbd.htm，都写 “Default: NONATIVE-FLOATING-POINT”。所以 Server Express 日文页面漏掉了 “NO”；没有找到勘误。用 docs.rocketsoftware.com 的搜索 API（“NATIVE-FLOATING-POINT”）找到，它也列出 Enterprise Developer 和 Visual COBOL 7.0 到 10.0 各包中的该页。
- 未能访问：Wayback Machine（CDX 和 availability API 都是 “Temporarily Offline”）；DuckDuckGo 和 Bing 对脚本没有返回结果。
- 已保存到 `reference/micro-focus/`：`server-express-5.1-wp2/rhcdirbd.htm`、`server-express-5.1-wp2/chflpt.htm`、`net-express-5.1-wp1/rhcdirbd.htm`、`visual-cobol-8.0-en/HRCDRHCDIRBD.html`、`server-express-{5.0,5.1}-ja/cyadir.htm`、`visual-cobol-{4.0,6.0}-ja/HRCDRHCDIRBD.html`、`enterprise-developer-3.0-ja/HRCDRHCDIRBD.html`。

<a id="mf-size-error-without-phrase"></a>
## Micro Focus：没有 ON SIZE ERROR 的长度溢出后存放的值

**2026-12-22 检索（台账 T0209、T0211）。** 除了 HOSTARITHMETIC 的十进制目标、TRUNC 的二进制目标，以及字节以内的 NOTRUNC 二进制项、COMP-X 和 COMP-5，值都是未定义的；其他情况下运行会结束程序（[semantic-rules.md](../execution/semantic-rules.md#micro-focus)）。

- `reference/micro-focus/`：Net Express 3.0、3.1、4.0 和 5.1 WrapPack 1，Mainframe Express 2.5 SP1 和 3.0，Enterprise Developer 2.1（英文）和 3.0 到 11.0（日文），Visual COBOL 8.0 和 11.0（日文）以及 11.0（英文）的语言参考中长度溢出的页面都说 “undefined”（yaGIFm~isanvDJYFRzN45g，HRLHLHPDF60TU902；Net Express 3.0 的 lrpdf6 10.1.5.2.1）。
- 截断表（e_tGrNvvqQi1SuyfwFUsHw，HRLHLHCLANU940）：Net Express 3.0 到 4.0、Mainframe Express 2.5 SP1 和 Enterprise Developer 2.1 到 2.3（日文，HRLHLHCLAN01）对 NOTRUNC 的 “ADD 250” 给出 7；Net Express 5.0 起、Mainframe Express 3.0、Enterprise Developer 2.1（英文）和 3.0 到 11.0（日文）以及 Visual COBOL 11.0 给出 “undefined results”。以后来的手册为准。
- TRUNC：HRCDRHCDIR73 和 Server Express 4.0 SP2 的 cyadir：不带参数的 TRUNC 按十进制截断到图形；TRUNC"ANSI" 下没有 ON SIZE ERROR 的算术语句结果不可预测。
- COMP-X 和 COMP-5：gor1gbCfj_mv7KpGDb7mTQ（HRLHLHCLANU943）：受存储限制，9 的个数只在有 ON SIZE ERROR 或 NOT ON SIZE ERROR 时决定长度溢出。
- HOSTARITHMETIC 在 DISPLAY、COMP-3、COMP-6、浮点、`**`、函数和 31 位之外的情况：除了 HRCDRHCDIR8C 和 Server Express 4.0 SP2 的 cyadir 没有别的。
- **没有找到：** 浮点溢出后的值（各版本的语言参考、Object COBOL 4.1 和 Server Express 2.0 的消息、cyadir）；COMP 指令溢出时做什么，只说了 “defined (but nonstandard)”（Object COBOL 4.1 的 cyadir，Visual COBOL 11.0 的 HRCDRHCDIR1Z）。
- 其他方言：Enterprise COBOL 6.4 语言参考 SIZE ERROR phrases（第 296 页）：“truncation rules apply”；RM/COBOL 12 语言参考第 202 页：“The values of resultant identifiers for which a size error condition exists are undefined”；cobc 3.2 `-std=default` 于 2026-12-22 实测（GC-run.toml）。
- 不需要上网：参考文件夹里已有英文的 Visual COBOL 11.0（docs.rocketsoftware.com 的 map OVpiPhSQG8bK1nXYQiBpzg）。

## Micro Focus NCHAR：MOVE 的单字节到双字节对照表

**2026-12-22 查找（台账 T0207；更早有 T0190）。** 任何版本的手册都没有从字母数字数据项向 NCHAR 数据项 `MOVE` 时所用的“对应的双字节字符”对照表（HRLHLHEDBC0Y）；只给出了空格（HRCDRHCDIR4J）以及编辑和表意常量的值（lhedbc01.htm、HRLHLHEDBC0N）。因此这种 `MOVE` 传送 DBCS 字符和空格，遇到其他单字节字符时使程序停止；`NCHAR"2"` 被接受。


- reference/micro-focus/visual-cobol-11.0-ja HRLHLHEDBC01..11, HRCDRHCDIR4J/2J/4S/8A/8V/2B; visual-cobol-12.0-en NCHAR chapter (toc-*.tsv, Q8RXrxa5yNKHQxz9qmk9Ng, NNUmctJq0hwcAD5_DVBjig, WeaAU78zqJdU3YG9caeVuA); net-express-5.1-wp1 and server-express-5.1-wp2 lhedbc01*.htm, lhedbc0n.htm, lhedbc0y.htm; server-express-5.0-ja lhedbc01.htm; object-cobol-4.1 cyadir.htm, prnals.htm; cobol-4.0.5-dgux changes.html; SE 4.0 SP2 cyswit.htm (Z switch: DBCS space → x"2020" on input only): conversion described, no table.
- net-express-5.0-ja PDFs (lrpubb.pdf etc.): pdftotext gives undecoded UTF-16 text, not searchable; the HTML of SE 5.0 ja has the same chapter.
- Wayback: microfocus.com/documentation/net-express/nx31books/atedbc.htm (capture 2025-09-10, text © 1996) and atexam.htm: same chapter, no table. CDX of amc.rocketsoftware.co.jp/manuals/ at 2026-12-22 14:40: "Internet Archive services are temporarily offline". amc.rocketsoftware.co.jp/manuals/ index: HTTP 403. microfocus.com nx31books pages: 404.
- Rocket white papers: amc.rocketsoftware.co.jp/pdf/products/COBOL/whitepaper/visualcobol/white_paper_059.pdf (MFWP05-2012-00MFC, Unicode) and white_paper_074.pdf (MFWPV3-2402-00MFB, UTF-8 Linux): DBCS space depends on the run-time locale; no table.
- Web searches 2026-12-22 (6): "Micro Focus COBOL NCHAR 1バイト文字 対応する 2バイト文字 変換 半角 全角 MOVE PIC N"; "\"NCHAR\" Micro Focus COBOL \"single-byte characters\" \"converted into the equivalent double-byte characters\" table"; "site:amc.rocketsoftware.co.jp NCHAR 全角 半角 変換 MOVE"; "Micro Focus COBOL 日本語 NCHAR\"2\" NCHAR\"1\" 違い 全角空白 PIC N 転記"; "マイクロフォーカス COBOL 英数字項目 から 日本語項目 転記 …"; "マイクロフォーカス COBOL FAQ 技術情報 PIC N 英数字 MOVE 半角カナ 全角 変換 NCHAR"; "community.rocketsoftware.com NCHAR PIC N MOVE PIC X …": only copies of the same MF pages, Fujitsu/Hitachi/IBM manuals (other vendors, not evidence for MF), opensource COBOL PR (not evidence). No KB article, Qiita or blog gives the MF table.
- Errata found: Shift-JIS "/" for NCHAR-EDITED printed x"851E" in every edition (invalid pair); EUC x"A1BF" corresponds to Shift-JIS x"815E".
- Searched again 2026-12-22 (ledger T0212), before the run-time form of the `MOVE`:
  - The Japanese "classic" books of Server Express 4.0 SP2 on amc.rocketsoftware.co.jp (`SE40SP2/classic/`): `atedbc.htm` (2 バイト文字支援機能の Micro Focus 拡張), `atdbcs.htm`, `atexam.htm` (examples, none with NCHAR), `prnals.htm` (各国語対応, DBCS support), `prcblr.htm` (library routines: CBL_NLS_*, case conversion, no SBCS to DBCS routine). The same chapter in `SE22/books/atedbc.htm` and `SE40/atedbc.htm`; the English `SE40SP2/lhedbc0y.htm`, `SE50/` and `SE51/lhedbc0y.htm` have the text of the local copies. No table.
  - The class library of Server Express 4.0 SP2: "asDoubleByte" of CharacterArray and of DBCSCharacterArray (`clchar1p.htm`, `cldbar3b.htm`), "asSingleByte", "asDBKatakana" (`clchar1s.htm`, `clchar1o.htm`): each page has an empty "Purpose". The 1996 sources of Personal COBOL 1.1 (`reference/micro-focus/personal-cobol-1.1`) have no `dbcsarry.cbl`.
  - Local `reference/micro-focus` (all editions, en and ja): "equivalent double-byte", "double-byte equivalent", "DBCS equivalent", full-width, zenkaku and hankaku: only HRLHLHEDBC0Y, HRLHLHEDBC0V and their older copies; in VC 11.0 ja the pages with 全角 or 半角 (HRCDRHCDIRCH, HRLHLHDBCS0ZU902/903, HRLHLHEDBC0I/0N/0T/0U/0Y) give no table. Object COBOL 4.1 `uiadis.htm`, `uiadcf.htm` (ADIS), `prcblr.htm`: none.
  - amc.rocketsoftware.co.jp/manuals/ roots of Net Express: `NE40`, `NE50`, `NE51` answer 403 (no file name found), `NE30`, `NE31` 404. Wayback CDX: "Temporarily Offline" again. Web search engines did not answer an automated client.
- 2026-12-24 再次查找（台账 T0385），通过索引 `manuals.asp` 查了所有日文版（[amc 上的日文版](#mf-amc-ja-editions)）。仍然没有对照表，`NCHAR"1"` 仍然只有关于 X"2020" 的那一句：
  - Enterprise Developer 2.1、2.2、2.2 Update 1 和 2、2.3、2.3 Update 1、2.3 Update 2 以及 Visual COBOL 2.3 Update 2：HRLHLHEDBC01 一章是一个页面，其中 `MOVE` 一节没有对照表。2.1 到 2.3 的本地副本和 3.0 到 11.0 的本地副本（每版 21 个 HRLHLHEDBC* 页面）只给出表意常量和编辑字符的十六进制值（x"8140"、x"824F"、x"851E"、x"A1A1"、x"A1BF"、x"A3B0"；2.x 还有 x"0000"、x"818D"、x"A1ED"、x"FFFF"）。“対応する2バイト” 出现三次（`MOVE` G1、向 NCHAR-EDITED 的 `MOVE`、`ACCEPT` 4 和 5）；没有 “変換表”“対応表” 或 “変換テーブル”。
  - 3.0 到 11.0 每个 IDE 手册的 HRCDRHCDIR4J、HRLHLHEDBC0Y、HRLHLHEDBC0V 和 HRCDRHCDIR2J（51 个根目录：Eclipse 和各个 Visual Studio 目录，每个 4 页，共 204 页）：同一版本的 Eclipse 页面和 Visual Studio 页面文字相同。版本之间只改了措辞、换行和标题（HRCDRHCDIR4J：3.0 到 4.0、5.0 到 11.0；HRLHLHEDBC0Y：3.0、4.0、5.0、6.0 到 11.0；HRLHLHEDBC0V：3.0 到 4.0、5.0、6.0 到 11.0；HRCDRHCDIR2J：3.0 到 4.0、5.0 到 6.0、7.0 到 11.0）。
  - 日文版 Net Express 5.1 的帮助（`NX51Help.zip`，反编译了 142 个 CHM 文件）、日文版 Server Express 2.0 手册（`manuals/SE/books`）、日文版 Net Express 的 PDF（`NE/books` 的 Additional Topics；`NE40` 的 `bklr`）、Server Express 5.0J 的 PDF：没有对照表，也没有 `NCHAR"1"` 的其他规则。
  - 顺带发现：2.1 到 2.3 Update 2 的日文版 HRLHLHEDBC01 说，没有 `VALUE` 的 NCHAR 数据项初值为半角空格（「字類がNCHARのデータ項目の初期値は半角の空白」）；3.0 起这句话没有了，后来的页面也没有相反的说法。Cobaltite 在所有版本都已如此（测试 `nchar2_initial_value_sbcs_spaces`）。
  - 已保存：`reference/micro-focus/visual-cobol-2.3-ja/` 中的 14 个页面（T0385 的 README 行）。
- Found on the way (for the other NCHAR rules, decided in T0212):
  - Literals: Net Express 5.1 WP1 (`lhedbc01.htm` "NCHAR Literals", "Figurative Constants") makes a quoted literal of DBCS characters only, and ZERO, HIGH-VALUE, LOW-VALUE and QUOTE (with Shift JIS and EUC values; SE 5.0 ja footnotes: SPACE affected by DBSPACE, QUOTE by APOST), NCHAR literals. Visual COBOL 11.0 ja `HRLHLHEDBC01S010` sends the literals of the NCHAR chapter to the DBCS chapter: `HRLHLHDBCS01S015` (a literal with DBCS characters is alphanumeric) and `HRLHLHDBCS01U777` (only SPACE is a DBCS literal). Refused where the two differ, but up to level 18 accepted (below).
    - 2026-12-24 再次查找（T0390）：Enterprise Developer 2.1、2.2、2.2 Update 1、2.2 Update 2、2.3、2.3 Update 1、2.3 Update 2 与 Visual COBOL 2.3 Update 2 的日文版 HRLHLHEDBC01 仍有 “NCHAR 定数”（s012）到 “表意定数の値”（s016）；日文版 ED 与 VC 3.0 已没有。有 “NCHAR Literals” 的英文手册：MF COBOL 3.2 HP MPE/iX 版（additional-topics-46）、Server Express 4.0 SP2 与 Net Express 5.0 的 `lhedbc01.htm`。英文版 ED 2.1 已把 `HRLHLHEDBC01S010` “Literals” 移到 `HRLHLHDBCS01` 之下，没有定义 NCHAR 字面量。结论：到级别 18 为止依照日文明文；从 3.0 起拒绝。
    - 2026-12-25（T0428）：AMC 白皮书《Visual COBOL アプリケーション互換性ガイド》（2025-12，`reference/micro-focus/other-books/t0424/VC_compatibility_nxsx_vc8.0.pdf`）第 6.1 节第 2 项说，“あるバージョンまで”把只含 DBCS 字符的带引号字面量当作 DBCS 字面量是一个缺陷，已在 Visual COBOL 中修正。它是较晚的来源，对带引号字面量起决定作用：到级别 15 是 NCHAR 字面量，从 2.1 起是字母数字的。它没有提到表意常量，表意常量仍按 T0390 的解释。
  - IS JAPANESE: Net Express 5.1 WP1 `lhedbc0u.htm`: "valid single-byte Katakana or double-byte characters, or ... all spaces"; Visual COBOL 11.0 ja `HRLHLHEDBC0U`: double-byte Japanese characters or half-width katakana, no spaces. Which pairs are "valid" is in neither.
  - ACCEPT format 1 (`HRLHLHEDBC0V`): no conversion, and for NCHAR-EDITED no validation or justification; the padding of a shorter line is not told.

<a id="mf-directive-audit-2026-12-22"></a>

## Micro Focus：再次复查指令的拒绝（2026-12-22）

复查 T0198 和 T0199 把 Micro Focus 每个被拒绝的指令与其页面逐一对照；其结论在 T0204 中实现（[compatibility.md](../dialects/compatibility/README.md)，“再次复查的拒绝”）。以下是搜索过的地方及其答案。

- Visual COBOL 12.0 的 CHECKDIV，Z6vC1BSsRIsd7rmAXRBZ4A（docs.rocketsoftware.com，map kqSEc7PNreRDjTSXypD2pg；2026-12-22 获取，现存于 `reference/micro-focus/visual-cobol-12.0-en/`）：使用 CHECKDIV、`"ANSI"` 或 `"ISO2002"` 时除以零“以未定义的结果继续”；使用 NOCHECKDIV 时“行为未定义”；`"ILZERO"` 只用于“编译为 JVM COBOL 代码时”；`$SET: Initial`。
- CURRENCY-SIGN：Visual COBOL 11.0 的 HRCDRHCDIR2B 禁止“有效的 PICTURE 子句符号”，但没有列出；这里采用 CURRENCY SIGN 子句的列表，即 Visual COBOL 11.0（英文）SPECIAL-NAMES 的 UzGKIpm87v9hkZzljl_NVA，其中随方言而定的部分（`C`、`L`、`R`、小写）这里拒绝。
- BS2000：HRCDRHCDIR1K 没有说改变什么；Server Express 4.0 SP2 和 Net Express 5.0 的 lhdsni01（“Siemens BS2000 COBOL Syntax Support”）列出了语法，其余参见 Siemens 的手册。
- DBCHECK：HRCDRHCDIR2H，“$SET: 最初の行”，英文为 “Initial”（Visual COBOL 12.0 的 lEF4ca4sYyeWktZC6C4gow）。
- 搜索而没有结果：
  - 在 `reference/micro-focus` 中除日文以外的所有目录里找 COMP 指令（`"UNPACKED"`、`"PACKED"`）的英文说明：没有（`COMP"UNPACKED"` 的数字和符号字节后来按 RM/COBOL 的页面确定（2.3 Update 2 及以后）：00h 到 09h，符号字节 0Dh 或 0Ch，见[下文](#mf-comp-unpacked-assign-printer)，T0597）；`COMP"PACKED"` 只按日文页面（HRCDRHCDIR1Z：每字节两位数字，有符号时带符号半字节）接受有符号的数据项（无符号数据项没有符号半字节；T0205）；
  - 在 Server Express 4.0 SP2、Net Express 5.0、Enterprise Developer 2.1（英文）和 Visual COBOL 11.0（英文和日文）中找“打印文件”（FDCLEAR"3"）的定义：没有，只有 ADV（HRCDRHCDIR7J）和 FILETYPE（HRCDRHCDIR37）用到这个词；
  - Server Express 4.0 SP2 的 cyadir 中的 SEQUENTIAL"ANSI"：除“符合 ANSI 的记录顺序文件”外没有更多；
  - 地址为 8 字节时 LITVAL-SIZE（HRCDRHCDIR47）和系统区（HRLHLHPDF804）哪个优先：两个页面都没有说，所以此时拒绝 LITVAL-SIZE。

## Micro Focus：不带值的 COMP、NOKEYCHECK、SWITCH-TYPE"2" 和 STICKY-LINKAGE"2"（T0216，2026-12-22）

各页面的回答，以及其余部分在哪里查找过；结论见 [compatibility.md](../dialects/compatibility/README.md) 的“运行时指令，第二批”。

- COMP，Visual COBOL 11.0 的 HRCDRHCDIR1Z（8.0 相同）：不带值时，二进制 COMP 项目的代码“在数值溢出时以非 ANSI 的方式动作”，只应在不会溢出或需要“已定义（但非标准）”的动作时使用。Object COBOL 4.1 的 cyadir 措辞相同（为 T0209 查找过）。两者都没有说明动作本身，因此二进制项目的溢出被拒绝。
- 为什么“把 COMP 项目当作 COMP-X 处理”不能定义这种动作：
  - HRCDRHCDIR1Z 和 Object COBOL 4.1 的 cyadir 说，对“涉及 COMP 数据项目的某些语句”，通过把它们当作 COMP-X 来生成紧凑的代码。两者都没有指出是哪些语句。
  - 一个超出 PICTURE 但没有超出存储的数，COMP-X 会完整保留（HRLHLHCLANU943），ANSI 则会截断。某条语句得到哪一种，没有写明。
  - 两个页面都没有说 COMP-X 处理就是溢出时“已定义（但非标准）”的动作，也没有说超出存储时会怎样。
- 为什么 MOVE 和其他存储也被拒绝，而不只是算术：
  - Object COBOL 4.1 的 prwrit（性能调优指南）说 COMP “不生成检查数值溢出的代码”，并“改变对 USAGE COMP 数据项目的算术的动作”。
  - 指令页面说的是“涉及 COMP 数据项目的语句”，包括 MOVE、ACCEPT 和 INITIALIZE。prwrit 提到的是算术，但没有说其他语句不变。
  - 因此，向二进制项目存入放不下的数时一律拒绝。放得下的数照不带该指令时存储，因为两种读法在这一点上一致。
- 为什么 COMP-4 和 BINARY 也算 COMP 项目：Visual COBOL 11.0 的 HRLHLHPDF40Q（USAGE 子句）说 USAGE IS BINARY 和 USAGE IS COMPUTATIONAL-4 都“与 USAGE IS COMPUTATIONAL 等价”。COMP-5 和 COMP-X 不受 COMP 影响（HRLHLHCLANU943）。
- 由运行时系统而不是程序代码完成的存储保持原样：EXEC SQL 的宿主变量（由 SQL 库转换）和屏幕 ACCEPT。页面说的是编译器生成的代码。
- KEYCHECK：
  - Visual COBOL 11.0 的 HRCDRHCDIR3Z 和 Server Express 4.0 SP2 的 cyadir：带 NOKEYCHECK 时 OPEN 不检查键，指名不匹配的键的输入输出得到 3/9。
  - Server Express 4.0 SP2 的 mgfile：KEYCHECK 关闭时，文件处理程序仍检查程序的键是文件的键的子集，因此程序可以只指名部分备用键。
  - Server Express 4.0 SP2 的 lhpdf209：键必须与创建文件时相同，“在某些环境中可以配置”。
  - 都没有说明不指名键的输入输出对键不匹配的文件做什么，因此拒绝那个 OPEN。
- SWITCH-TYPE：
  - Visual COBOL 11.0 的 HRCDRHCDIR6V：“2”在运行单元内共享开关，但“A 结束后再调用 B，A 所做的更改会丢失”。
  - Visual COBOL 11.0 以及 Enterprise Developer 3.0 至 11.0 的 HRLHLHPDF60J（开关状态条件）：带“2”时，可以在运行单元的任何元素中测试该条件。
  - 两者都没有说明丢失的更改之后剩下什么，因此拒绝读取。
- STICKY-LINKAGE，Visual COBOL 11.0 的 HRCDRHCDIR6S：“2”有完整说明和示例，示例即测试。

<a id="dbspace-mixed"></a>

## Micro Focus：DBSPACE"MIXED"（T0228，2026-12-22）

2026-12-22 调查（台账 T0228）。只有 HRCDRHCDIR2J 定义了 `DBSPACE"MIXED"`：在 IF、EVALUATE 和 PERFORM UNTIL 中，数据项与 SPACE、或长度不同的两个数据项的等于或不等于比较；与 `CHARSET(EBCDIC)` 同用时未定义。Cobaltite 执行这些比较；其他比较在页面规则会改变结果时于运行时拒绝。结论：[compatibility.md](../dialects/compatibility/national-dbcs.md#micro-focus-的国家字符和-dbcs-数据项)。

- HRCDRHCDIR2J（Visual COBOL 11.0 日文）：三条规则（PIC G/N 按每两个字节；字母数字项含两种空格，DBCS 空格不必对齐但须在项内；较长项的其余部分），IF、EVALUATE、PERFORM UNTIL 三种语句，以及 EBCDIC 时未定义。指令整体的说明把 SPACE 定为系统的 DBCS 空格，`MIXED` 作为 `DBSPACE` 的一种形式也是如此。
- HRLHLHDBCS01S008（ED 2.1 英文，ED 10.0 和 11.0 日文）：DBCS 空格取决于 DBCS 和 DBSPACE；没有提到 MIXED。
- DG/UX 的 COBOL 4.0.5 `changes.html`：默认为 NCHAR(2) DBSPACE；没有提到 MIXED。
- `reference/` 中没有其他页面提到 `DBSPACE"MIXED"`；没有页面说明作为依赖设置 DBSPACE 的指令是否保留 MIXED。
- 网络：docs.rocketsoftware.com 的英文页面只由脚本生成（HTML 中没有正文）；microfocus.com 会重定向。没有找到更多内容。

## Micro Focus：RWHARDPAGE 和写在后面的 Initial 指令（T0217，2026-12-22）

`RWHARDPAGE` 在其页面明确之处执行；写在后面的 Initial 指令被拒绝。读过的页面（Visual COBOL 11.0 日文版，amc.rocketsoftware.co.jp）：

- HRCDRHCDIR5T（`RWHARDPAGE`）：「最後の項目がページ上に印刷された後、報告書作成機能制御モジュールに、通常の複数の空白行の代わりにフォーム フィードを実行させます。これにより、用紙の位置が、次のページの印刷に備えて整えられます。」默认 `NORWHARDPAGE`；“$SET: 最初の行”；有关于 `CODE IS` 的说明。第一句没有任何条件，所以满页之后也写换页符；第二句说明目的是下一页。
- HRCDRHCDIR6Y（`TERMPAGE`，默认）：「レポート ファイルの最後のページの残り部分を、1 ページの最大行数に達するまで空白行で埋めます。」两者不冲突：`RWHARDPAGE` 代替的是为下一页准备纸张的空行，`TERMPAGE` 讲的是文件的最后一页，它没有下一页。两者都执行：页与页之间写换页符，最后填空行。（T0217 的第一版拒绝了这两种情况；预审要求重读页面。）
- HRCDRHCDIR0X（コンパイラ指令の読み方）：“最初の行”只允许把指令写在 COBOL 代码第一行之前的 `$SET` 中。
- 写“初期”的 10 个页面：1F 1G 1M 1U 2F 2P 3M 5H 5I 7Z；拒绝信息引用每个页面自己的原话。
- 扫描同一手册 337 个 `HRCDRHCDIR*.html` 页面的 `$SET` 行：125 个写“最初の行”，10 个写“初期”，共 135 个指令名（`directives/MF.toml` 的 `set`）。
- 留下：HRCDRHCDIR2S（`DIRECTIVES-IN-COMMENTS`，改变源程序的读法；已由 T0226 完成，见 [Micro Focus：DIRECTIVES-IN-COMMENTS](#micro-focusdirectives-in-commentst02262026-12-22)）、HRCDRHCDIR64（`SPZERO`：没有列出涉及哪些操作；“$SET: 任意”；已由 T0227 完成，见 [Micro Focus：SPZERO](#mf-spzero)）、HRCDRHCDIR2J（`DBSPACE"MIXED"`：与 `SPACE` 的新比较，`CHARSET(EBCDIC)` 时未定义；已由 T0228 完成，见 [Micro Focus：DBSPACE"MIXED"](#dbspace-mixed)）。

## Micro Focus：DIRECTIVES-IN-COMMENTS（T0226，2026-12-22）

该指令有效时，第 7 列为星号的注释行中作为第一个内容的 `$SET` 会被处理；其他含 `$SET` 的注释行没有页面提到，因此拒绝。上文 T0217 留下的 HRCDRHCDIR2S 一项由此解决。

- Visual COBOL 8.0 和 11.0（日文）HRCDRHCDIR2S：默认 NODIRECTIVES-IN-COMMENTS，阶段为语法检查，“$SET: 任意”；`$SET` 是行中第一个内容时，即使该行是注释行（第 7 列为星号）也会处理。
- Object COBOL 4.1 的 `cyadir`（英文）：同样内容的英文，"processed even if the line is a comment line (asterisk in column 7)"；Server Express 1.0 到 5.1 的 `cyadir` 以及 Object COBOL Developer Suite 4.1.40 和 4.2 都有该页；Server Express 4.0 SP2 的内容相同。
- Visual COBOL 11.0 的 HHBUCHCOMP08：普通 `$SET` 行的 `$` 必须在第 7 列；没有提到注释行。
- Net Express 3.1 和 4.0 的 `dbxdbi`：只有使用该指令时，XDB SQL Option 预处理器才读取注释中的 `$$XDB`；这里不支持 XDB，因此与此无关。
- Visual COBOL 9.0（英文，UNIX）GUID-D6A9BC2F（MFUPP）：该指令可以让 MF 以外的方言看不到 `$SET` 行；没有页面以外的规则。
- 搜索过但没有找到：关于 `/` 注释行、自由格式（第 1 列为 `*` 或 `/` 的注释行）、以及该指令下注释行中的 `$IF`/`$DISPLAY` 的页面。前两者拒绝；后者仍为注释，因为页面只提到 `$SET`。

<a id="mf-spzero"></a>

## Micro Focus：SPZERO（T0227，2026-12-22）

`SPZERO` 使在它之下编译的语句在使用 `USAGE DISPLAY` 数字项的值时（算术、数值比较、MOVE 到数字项）把其中的空格当作零；字节本身仍是空格，所以 `DISPLAY` 和 `STRING` 显示空格。没有手册列出涉及的操作，也没有讲其他用法或同一运行单元中设置不同的程序；关于数字中夹杂的空格，两种措辞不一致（Server Express 2.0.11 到 5.1 只说全是空格；其他版本，包括更新的版本，说任何空格）。检索日期 2026-12-22。

- Visual COBOL 8.0 for Eclipse（Windows）英文版 `HRCDRHCDIR64`（docs-be.rocketsoftware.com，`visualcobol_dg4_80_html`），7.0（`visualcobol_dg2_70_html`）文字相同："Causes space characters in numeric data items of USAGE DISPLAY to be treated as zeros." "SPZERO is deprecated, and provided for backward compatibility only; use SIGN-FIXUP instead." "This directive can adversely affect the performance of generated code." 默认 NOSPZERO，阶段 Both，$SET Any。"With NOSPZERO, space characters in numeric data items give unpredictable results." "For JVM COBOL, SPZERO combined with either HOST-NUMMOVE or HOST-NUMCOMPARE is an invalid combination of directives, and is rejected during compilation. For native COBOL, the combination is permitted." 保存为 `reference/micro-focus/t0227/vc80-en-HRCDRHCDIR64.json`。
- 日文版相同：Visual COBOL 3.0、6.0、10.0、11.0 和 Enterprise Developer 11.0 的 `HRCDRHCDIR64`（amc.rocketsoftware.co.jp，`/manuals/{VC30,VC60,VC100,VC110,ED110}/Eclipse/`）：「USAGE DISPLAY の数値データ項目内にある空白文字をゼロとして扱われるようにします。」；Enterprise Developer 2.2、2.3（`/manuals/{ED22,ED23}/html/`）：「USAGE DISPLAY の数字データ項目の空白文字を 0 として扱う。」
- Server Express 5.0（`sx50/rhcdir64.htm`，Wayback 2006-11-03）、Net Express 5.0 和 5.0 WebSync 3（`nx50/`、`nx50ws03/rhcdir64.htm`，Wayback 2006-10-18、2007-12-02；"deprecated in Net Express 5.0 onwards"）、Reuze Developer 6.0（`reuze/60d/rhcdir64.htm`，"The .NET framework does not support SPZERO or SIGN-FIXUP"）：与上面英文句子相同；阶段 Both，$SET Any。
- Object COBOL 4.1、Object COBOL Developer Suite 4.1.40 和 4.2、Server Express 1.0 和 2.0（`reference/micro-focus/*/cyadir.htm`）：同一句；OC 4.1 和 OCDS 4.2 的阶段为 "Both (16-bit COBOL system) Generate (32-bit COBOL systems)"，SE 1.0 为 "Generate"。OC 4.1 的图例："$SET: Shows whether you can put the directive on a $SET statement in your source program; "Initial" in this entry means it is only allowed on a $SET statement before the first line of COBOL code."
- Server Express 2.0.11 SP1 和 2.2 SP1 英文版（`cyadir.htm`）措辞不同："If a numeric data item of USAGE DISPLAY consists of all space characters, causes the space characters to be treated as zeros." 日文 Server Express 4.0 SP2、5.0、5.1（`cyadir.htm`）是它的译文：「USAGE DISPLAY の数字データ項目がすべて空白文字である場合に、その空白文字が 0 として扱われるようにします。」英文 Server Express 5.0 及以后的手册又回到一般的说法。
- Server Express 4.0 SP2 `cyswit.htm`（运行时开关 F）：无法修改含无效数字数据的代码时可用的指令之一是 SPZERO；Visual COBOL 8.0 和 11.0 `HRRTRHRTSW0E` 相同：「SPZERO - USAGE DISPLAY の数字データ項目内にある空白文字をゼロとして扱われるようにします。この指令は非推奨です (SIGN-FIXUP を推奨)。」
- Micro Focus COBOL for UNIX 用户指南第 15 章，HP MPE/iX 5.0 转印版（`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/user-guide-15.htm`），"Initialization"，对全是空格的 Working-Storage 项做算术："Usage DISPLAY: If run-time checking for compatible data is enabled, a run-time error 163 "Illegal character in numeric field" occurs. The results are unpredictable for code run with run-time checking disabled, unless the SPZERO directive has been used." "Any other usage: Results are unpredictable."
- DG/UX 的 COBOL 4.0.5 和 Object COBOL 4.1.10，`changes.html`：RM 曾经设置 SPZERO，"to allow emulation of RM/COBOL's behavior when comparing uninitialized numeric items with zero. Under RM/COBOL this comparison will be true, but under the Micro Focus COBOL system, with the SPZERO directive not set, this comparison in generated code will be false." SPZERO "would cause numeric items containing alphanumeric values not to have their most significant half-byte validated in comparison operations in generated code"；RM 的这一设置 "has been overridden"。Server Express 4.0 SP2 `cgrmsc.htm`：RM 设置 NOTRUNC、OLDINDEX、NOOPTIONAL-FILE、RETRYLOCK、ALIGN"2" 和 SEQUENTIAL"LINE"（没有 SPZERO）；NORM 复位为 "NOSPZERO, TRUNC"ANSI", …"。
- Rocket 社区 "The content of the field is spaces when using the SPZERO directive"（旧 KB 3871，2013）："The SPZERO directive treats spaces or undefined numeric data items as zeroes, 'internally'. This allows the data item to be used in IF statements, MOVEs and calculations. Perform a literal move to the data item to be able to STRING and DISPLAY the zeroes." 保存为 `reference/micro-focus/t0227/rocket-community-22024-kb3871.html`。
- Visual COBOL 11.0 `GUID-BF6AE898`（NUMPROC）：NUMPROC"ACOS" 加 SPZERO 是严重错误 COBCH1266（这里 NUMPROC 已被拒绝）。取代 SPZERO 的 `HRCDRHCDIR98`（SIGN-FIXUP）只与 HOST-NUMMOVE、HOST-NUMCOMPARE 一起作用于 MOVE 和比较；阶段 Syntax check，$SET 最初の行。
- Visual COBOL 11.0 的方言页（`HRCDRHCDIRB0` 到 `BC`、`GUID-890698BF`）和 Server Express 4.0 SP2 `cyadir.htm`：所有 DIALECT 都设置 NOSPZERO。
- 未找到：本地 `reference/micro-focus` 的其他目录（Personal COBOL 1.1、Level II COBOL、Mainframe Express、Net Express 3.0 到 6.0、Visual COBOL 3.0 到 11.0 的语言参考，其中有 "Incompatible Data" `HRLHLHDPF60RU033` 和 RM 一章 `BKCGCGRMCIS002F*`）；`www.microfocus.com/documentation/{server-express/sx40,sx51,sx51ws02,sx20books,net-express/nx31books,nx40,nx50,nx51ws01}/…`（404）；Wayback CDX 中 `supportline.microfocus.com/documentation/books/*` 的 `cyadir`/`rhcdir64`（只有 `nx50`、`nx50ws03`、`sx50`、`oc41books`、`ocds4140`、`ocds42`、`sx2011sp1`、`sx20books`、`sx22sp1` 的快照；没有 `sx40`、`sx40sp2`、`sx51`、`nx40`）；网络搜索 "Micro Focus SPZERO compiler directive "space characters" numeric USAGE DISPLAY treated as zeros"、"SPZERO deprecated directive site:docs.rocketsoftware.com"、""SPZERO" Micro Focus community spaces numeric field comparison MOVE COMP-3"：没有页面列出涉及的语句，没有说明数字中夹杂的空格或单独符号位置上的空格会怎样，没有提到压缩十进制项，也没有提到同一运行单元中设置不同的程序。

<a id="mf-cobol-32j"></a>

## Micro Focus：Solaris 版 COBOL 3.2 和 3.2J（T0238，2026-12-23）

找到的内容见 [dialect-versions.md](../dialects/dialect-versions.md#cobol-32-and-32j)。这里记录在哪里找过。3.2 的手册是其他厂商印刷的英文版；日文版 3.2J 的东西一样也没找到。

找到：

- typewritten.org，`Manual/Sun/thirdparty/MicroFocus/COBOL_3.2/`：Solaris 2.3 SPARC 版 Micro Focus COBOL V3.2.20 的盘上说明（`main.1`、`changes.1`、`dun.1`、`early.1`、`earlfeat.1`、`file.1`、`osx.1`、`signals.1`）。保存在 `reference/micro-focus/cobol-3.2-sun/`。
- typewritten.org，`Manual/DG/unbundled/DG:UX/MicroFocus_COBOL_3.2.20/`：DG/UX 版的同样说明，加上 Toolbox 的（`tbx_*`）和 `coopanim`。保存在 `reference/micro-focus/cobol-3.2.20-dgux/`。
- 3kranger.com，HP 为 MPE/iX 5.0 的重印本。五本书已整本取到 `reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/`；之前这里只有其中一些页面：
  - Language Reference，`BB243390047.15064`，87 页，Issue 14 April 1994；
  - Language Reference - Additional Topics，`BB243390048.15065`，71 页；
  - User Guide，`BB243390049.15066`，73 页；
  - Getting Started，`BB243390050.15067`，52 页；
  - Compatibility Guide，`BB243390051.15068`，106 页。
  - 附近的编号（`BB243390044` 至 `46`、`52` 至 `54`）返回 404。其中没有 COBOL System Reference。
- Wayback Machine，`www.microfocus.co.jp/broch.txt`（1999-02-21 的快照）：Micro Focus 日本的产品目录索取表。上面列有“Micro Focus COBOL V3.1J for UNIX”、“V3.1J for Windows NT”、“V5.0J for Windows 32bit”等，但没有 3.2J。

搜索无结果：

- 英文和日文的网页搜索："Micro Focus COBOL" "3.2J" Solaris；マイクロフォーカス COBOL 3.2J；"COBOL V3.2J" OR "COBOL 3.2J"；"MF COBOL" 3.2 日本語 Solaris；"Sun日本語COBOL"；Micro Focus "COBOL System Reference" 1993/1994。都没有给出 3.2J 的手册或产品页。找到的有“MF COBOL for AIX V4.1J”（IBM 日本的公告，其页面现在跳转到 IBM 日本首页）和 support.nec-lavie.jp 上的“Micro Focus COBOL V3.1J（Windows 95/NT）”，后者返回 403，Wayback Machine 中也没有。
- `microfocus.co.jp` 到 2003 年的 Wayback CDX：产品页只有 2002 年的（`parev41j.asp`、`parev50j.asp`、`parev61j.asp`、`servex.asp`），手册只有 Net Express 的（`/manuals/NE`、`/manuals/NE40`）。
- `www.microfocus.co.jp/support/manuals.asp`：该域名现已停放。`www.amc.rocketsoftware.co.jp/manuals/` 作为目录列表返回 403。索引已移到 `www.amc.rocketsoftware.co.jp/support/manuals.asp`（2026-12-24 发现）；它列出 Visual COBOL 和 Enterprise Developer 2.1 到 11.0 以及 Net Express 和 Server Express，但没有 3.2J 的任何东西（[amc 上的日文版](#mf-amc-ja-editions)）。
- typewritten.org，`Manual/Sun/`：`thirdparty/MicroFocus/` 下只有 `COBOL_3.2`。DG/UX 的 `MicroFocus_COBOL_3.1.39` 和 `4.0.5` 目录此前已知。
- `reference/micro-focus/object-cobol-4.1/cyadir.htm`：NCHAR 和 JAPANESE，默认 NONCHAR。这是级别 10 最接近的指令参考，但属于国际版产品。

3.2 的手册对版本 `MF:COBOL-3.2` 未定下的地方（T0240，2026-12-23）：

- 附录 D 的第十一栏在 HP 的重印本中没有栏名（`language-reference-81.htm` 至 `-83.htm`）。它唯一的值 `ER` 按图例“MFER Word reserved as part of Early Release syntax”理解。
- `TYPEDEF`（附录 D 中为 `ER`）和 `INVOKED`（`MFER`）按 `changes.1` 的说法处理：在 MF(10) 保留，以及在 MFOO 下保留。发行说明说的是实际发布版本保留的词。
- 文件名映射（`dd_`、`COBDATA`）：`changes.1` 指向没有找到的 COBOL System Reference，重印本的 User Guide（73 页）没有描述。运行时 `MF:COBOL-3.2` 按其级别 10 处理，即 Object COBOL 4.1 的做法。

<a id="mf-directive-files"></a>

## Micro Focus：指令文件（T0247，2026-12-23）

`cobol.dir`、`$COBDIR/etc/cobopt` 以及 `DIRECTIVES` 和 `USE` 指定的文件，按源程序的编码（`--encoding`）读取，例如 Shift_JIS 或 EUC-JP。不属于该编码字符的字节是错误，绝不替换为 U+FFFD。测试：`crates/cobaltite-rules/src/directives.rs` 中的 `files_in_the_encoding_of_the_sources`。

- 手册称这种文件为“标准 ASCII 文本文件”（Server Express 4.0 SP2 日文版 cycobc 10.2.6.2.3），没有提到其他字符集。其中的字面量（`CONSTANT`，GUID-57C303C9）和注释可以含有日文字符，日文系统的编译器按系统的字符集读取它们，与读取源程序相同。
- UTF-8 的字节顺序标记不去掉：没有页面说编译器会去掉它，此时第一个指令无法理解。

单引号中的指令文件名（如 `USE'name'`）被拒绝：查过的页面都没有让指令参数使用单引号，错误信息会列出这些页面。测试：`names_of_files_in_single_quotes_hrcdrhcdir0x`。

- Visual COBOL 11.0 的 HRCDRHCDIR0X：参数用双引号括起，或用括号代替。
- Visual COBOL 8.0 的 HHBUCHCOMP0A 和 Enterprise Developer 2.3 的 HHBUCHCOMP08：双引号或括号；在 UNIX 命令行上还可用 `=`。
- Server Express 4.0 SP2 的 cycomp 和 cycobc：`"parameter"`、`=parameter` 和 `(parameter)`。其中的单引号是 shell 中括住 `-C` 文本和 `COBOPT` 的引号，已由 `options_of_cob` 测试。
- 已查：在所有 `reference/micro-focus/**/*.htm*` 中搜索指令名后跟单引号参数的写法；只匹配到页面中的 JavaScript。
- Object COBOL 4.1、Server Express 2.0 和 2.2 SP1 的 cyadir：“Parameters for directives are shown in quotation marks (" "), although you can use parentheses instead”；在 UNIX 上还可用 `=`。这里没有页面说指令的“quotation marks”可以是单引号。
- 编译器是否把单引号当作其他指令参数的引号（如 `OOCTRL'-W'`），后来已调查（T0254）：没有任何页面这样说，这样的指令被拒绝；见 [Micro Focus：指令参数的引号](#mf-directive-quotes)。

所选级别的编译器拒绝的 `cobol.dir` 指令，在 2.3 Update 1 之前的 Enterprise Developer 2.1 到 2.3（`MF:VC-2.1` 到 `MF:VC-2.3`、`MF:LEVEL-16` 和 `MF:LEVEL-17`）和 Server Express 4.0 SP2 被跳过，并给出提示 `PRT002`；在 2.3 Update 1 和 2（`MF:VC-2.3-U1`、`MF:VC-2.3-U2`、`MF:LEVEL-18`）以及其他所有级别都被拒绝。这里的“拒绝”指该级别的手册中没有的指令。测试：`crates/cobaltite-rules/tests/mf_directives.rs` 和 `crates/cobaltite-semantics/tests/options.rs` 中的 `rejected_directive_of_cobol_dir_hhbuchcomp09`，`directives.rs` 中的 `directives_of_cobol_dir_itself_hhbuchcomp09`。

- Server Express 4.0 SP2（日文版 cycobc 10.2.6.2.1）和 Enterprise Developer 2.1、2.2、2.2 Update 1 和 2 以及 2.3（日文版 HHBUCHCOMP09，在 amc.rocketsoftware.co.jp 的 `/manuals/ED21/html/` 等路径下；2.3 原已在 `reference/` 中，其余于 2026-12-23 下载）：编译器拒绝的 `cobol.dir` 指令被跳过，编译继续；命令行上的指令或命令行指定的指令文件中的指令被拒绝时，编译终止。
- Enterprise Developer 2.3 Update 1（`ED23U1/html/`）和 Visual COBOL 2.3 Update 2（`VC23U2/Eclipse/`）（日文版 HHBUCHCOMP09，2026-12-24 由 T0389 下载到 `reference/micro-focus/visual-cobol-2.3-ja/`）：与 3.0 的文字相同，`cobol.dir` 没有例外。所以这个例外到 2.3 为止；单写 `MF:LEVEL-18` 代表 2.3 Update 2，同样终止编译。
- Visual COBOL 3.0 至 11.0，以及 Enterprise Developer 3.0、4.0、6.0、8.0、10.0 和 11.0（日文版 HHBUCHCOMP09，2026-12-23 从 amc.rocketsoftware.co.jp 下载到 `reference/`）：命令行或指令文件中的指令被编译器拒绝时，编译终止；`cobol.dir` 没有例外。
- 未找到：Net Express 5.1 至 6.0 的该页面（`NX51` 返回 404，这里的 Net Express 5.1 WS1 和 6.0 手册中没有这句话）。这里的 Enterprise Developer 10.0 至 12.0 英文页面只在 COBSQL 中提到被拒绝的指令（CSQL-I-006）。所以 12 级的其他产品（Net Express 4.0 到 5.1、Server Express 4.0 SP1 和 5.0，以及写作 `MF:LEVEL-12` 时）、11 级及以下和 13 到 15 级仍然拒绝。
- 什么算“拒绝”：所选级别的手册中没有的指令（`options.rs` 的 `missing_at_level`：12 级按 cyadir，16 到 18 级按 Enterprise Developer 2.1 到 2.3 的列表 HRCDRHCDIR0W，NATIONAL、COMMANDLINELINKAGE 和 EBCCOLSEQ 按变更列表）。该级别的编译器不认识它，所以拒绝它。
- 仍然拒绝的：编译器接受而 Cobaltite 不执行的指令；错误的值（如 `ALPHASTART"2"`），因为这里对值的检查依据的是较新级别的页面，不是各级别的页面；这里任何列表中都没有的名字，因为这里没有各级别全部指令名的完整列表；`cobol.dir` 所指定文件中的指令，因为页面只说到 `cobol.dir` 本身。
- 位置：`Directives::cobol_dir`（`directives.rs`）标出第一行外部指令中哪些在 `cobol.dir` 本身；`Settings::apply_cobol_dir` 和 `passes_over_rejected_in_cobol_dir`（`options.rs`）跳过它们；语义分析在第一个程序上给出提示 `PRT002`（`lint.portability.cobol-dir-rejected`，[lint.md](../using/lint.md)）。

<a id="mf-directive-quotes"></a>

## Micro Focus：指令参数的引号（T0254、T0255，2026-12-23）

指令的参数用双引号 `"…"` 或括号 `(…)` 括起；用单引号括起（如 `OOCTRL'-W'`）时在任何地方都被拒绝：`$SET`、`cobol.dir`、指令文件以及 `cob` 的 `-C`（`$COBDIR/etc/cobopt`、`COBOPT`）。`=parameter` 的写法只在 `cob` 的选项中接受，`cob` 把它变成括号。APOST 和 QUOTE 不改变这一点。测试：`parameters_in_apostrophes_hrcdrhcdir0x`（`mf_directives.rs`），`equals_in_options_of_cob_cycomp` 和 `names_of_files_in_single_quotes_hrcdrhcdir0x`（`directives.rs`）。

- Visual COBOL 12.0（lEF4ca4sYyeWktZC6C4gow）和 11.0 的 HRCDRHCDIR0X：“Parameters for directives are shown in quotation marks (" "), although you can use parentheses instead unless otherwise stated.” 同样的话也在 Visual COBOL 8.0（日文版）的 HRCDRHCDIR0X、Server Express 4.0 SP2（日文版）以及 Object COBOL 4.1 和 Server Express 1.0 到 2.2 的 cyadir 中。Server Express 的手册还说在 UNIX 上可以用 `=` 代替。
- Visual COBOL 8.0 以及 Enterprise Developer 2.3 和 3.0（日文版）的 HHBUCHCOMP08（`$SET`）：只有 `"parameter"` 或 `(parameter)`；“parameter の前に等号 (=) を付けることはできません”；含空格的参数需要双引号（二重引用符）。
- Server Express 4.0 SP2（日文版）cycomp 的 6.5.1：在 `cob` 的命令行上可写 `"parameter"`、`=parameter` 和 `(parameter)`；`cob` 把 `=` 映射为括号（“cob は等号 … を、かっこを使用する形式 … にマップします”），如 `cob -C assign=external -C flag=ans85 pi.cbl`。在 `$SET` 或指令文件中不能用带 `=` 的写法，只能用双引号或括号。
- Visual COBOL 8.0（日文版）的 BKCYCYCOBCUSCO，即 `cob` 选项的语法：选项的整个参数可以用单引号或双引号括起，命令行、`cobopt` 和 `COBOPT` 同样对待它们。这些是括住 `-C` 文本的引号，由 `options_of_cob`（`directives.rs`）处理。没有页面说 `cob` 是否去掉文本内部的单引号（如 `-C "OOCTRL'-W'"`），所以不以此为依据，这样的指令在这里也被拒绝。
- Enterprise Developer 2.3（日文版）的 HHBUCHCOMP0A：指令文件和 `cobol.dir`（HHBUCHCOMP09）使用指令的语法；没有说到单引号。
- APOST（HRCDRHCDIR19）和 QUOTE 改变的是表意常量 QUOTE 和字面量的界定符，不是指令的语法（HRCDRHCDIR0X）。
- 查过但没有结果：microfocus.com 上的 HRCDRHCDIR0W 和 0X（403）；amc.rocketsoftware.co.jp 的 `VC23` 和 `ED23` 路径（404）；Rocket 社区的帖子 914，其中单引号只括住整个选项，从未写作 `NAME'value'`；网络搜索。

<a id="two-code-characters"></a>

## Micro Focus 和 IBM：名字、REPLACING 和字面量中有两个编码的同一字符（T0281，2026-12-23）

在 Shift_JIS 中有两个编码的字符，如 ≒ 的 X'8790'（NEC 13 区）和 X'81E0'（JIS X 0208），或 纊 的 X'ED40'（NEC 选定 IBM 扩展）和 X'FA5C'（IBM 扩展），算作两个不同的字符。这适用于用户定义字、COPY REPLACING 和 REPLACE 的匹配，以及编译时字母数字和 DBCS 字面量的比较。手册比较的是表示，不是字符。没有页面直接提到这两个编码。国家字面量的结果未知，因为手册没有说用哪张表转换。

- Micro Focus 用户定义字（HRLHLHDBCS01S007，Enterprise Developer 2.1 英文版、Visual COBOL 和 Enterprise Developer 3.0 至 11.0 日文版；Server Express 5.1 WrapPack 2 的 `lhdbcs01`）：“Where a character exists in both the DBCS and SBCS character sets, its DBCS and SBCS representations will not be regarded as equivalent.” 因此字由其表示决定，DBCS 中一个字符有两个编码时也一样。
- Micro Focus REPLACING 和 REPLACE（Enterprise Developer 2.1 的 HRLHLHCOMP02 和 HRLHLHCOMP03）：文本“if, and only if, the ordered sequence of text-words ... is equal, character for character”时匹配。大小写只对 “the COBOL character set” 折叠，不对 DBCS 字母（HRLHLHCOMP02：“each lower-case letter is equivalent to the corresponding upper-case letter as specified for the COBOL character set”）。
- Micro Focus DBCS 和 NCHAR 比较条件（HRLHLHDBCS0ZU902 和 HRLHLHEDBC0T）：“the collating sequence used is based on the numeric values of the bit patterns representing the characters, interpreted as if they were binary numbers”；“No conversion, editing, or de-editing is done”。
- Micro Focus 字母数字比较（HRLHLHPDF60C）：按 “a specified collating sequence of characters”，除非 PROGRAM COLLATING SEQUENCE 指定其他序列，否则为本机序列。
- Micro Focus 国家字面量（HRLHLHCLANU014F003）：运行时的值 “results from converting the compile-time value of the literal to its runtime equivalent”。没有说用哪张表，所以 X'8790' 和 X'81E0' 是否得到相同的 UTF-16 没有说明。SOURCE-ENCODING（GUID-8D8BB85B）和 RUNTIME-ENCODING（GUID-12D27CD2）也没有说。
- IBM Enterprise COBOL 6.4 Language Reference：DBCS 用户定义字 “DBCS-encoded uppercase and lowercase letters are not equivalent”（第 12 页）；“DBCS comparisons ... The comparison is based on the binary collating sequence of the hexadecimal values of the DBCS characters”（第 277 页）；REPLACE “equal, character for character”（第 702 页）。源程序是 EBCDIC，CCSID 见 Programming Guide 6.4 的表 47（CODEPAGE，第 354 页），其中不出现 Shift_JIS 的这种编码对。
- IBM COBOL for Linux on x86 1.2：DBCS 比较按二进制，除非 COLLSEQ(LOCALE)（Language Reference “DBCS comparisons”，第 250 页）；编译时的 locale 决定源程序的代码页，如 IBM-943（Programming Guide 第 10 章，第 199 至 202 页）。COLLSEQ(LOCALE) 时按 locale 的顺序，这里没有页面说明这对编码的顺序。
- GnuCOBOL 3.2（`cobc -std=default`、`mf` 和 `ibm`，2026-12-23 运行；只作为 GnuCOBOL 的证据）：X'8790' 和 X'81E0' 的 `'≒'` 比较不相等；用一个编码写的 REPLACE 和 COPY REPLACING 不匹配另一个编码；只有编码不同的数据名是两个名字。

查过但没有结果：

- `reference/micro-focus/**/*.htm*`（所有版本，日文和英文）中的 外字、機種依存、NEC 選定、IBM 拡張、同一の文字、Windows-31J、MS932、CP932、IBM-943 和 SJIS：只有 USAGE 页面（機種依存性）和把副本保存为 SJIS 的工具（MDCLGEN，GUID-9F3D1A75）。
- Visual COBOL 11.0 的指令 NCHAR（HRCDRHCDIR4J）、JAPANESE（HRCDRHCDIR8V）、DBCS（HRCDRHCDIR2I）和 DBCHECK（HRCDRHCDIR2H）：DBCHECK 检查 DBCS 字面量是否只含有效的 16 位字符；都没有说到两个编码。
- “Shift-JIS 文字エンコード”（GUID-5DA8A03E，在 JVM COBOL 的部署之下；amc.rocketsoftware.co.jp 的 ED110、VC80、VC100 和 VC110 是同一页面；保存在 `reference/micro-focus/t0281/`）：各平台 “may support different Shift-JIS character sets”；没有说相等。它在 microfocus.com 的地址（`10252761.microfocus.com/documentation/cobol/30pu12/`）无法解析。
- “サポートされている国別コード”（HHDATHCONF03，amc.rocketsoftware.co.jp 的 VC110 和 VC30）：运行时 EBCDIC 与 ASCII 转换的 MFCODESET 表，与编译器无关。
- Net Express 5.0 的日文 PDF（`reference/micro-focus/net-express-5.0-ja`）：pdftotext 得不到可读的日文，所以没有搜索。
- Enterprise COBOL 6.1 的日文 Language Reference（SC43-3031-04）：pdftotext 也得不到可读的日文。
- 两次网络搜索（日文和英文），关于 Micro Focus 与 NEC 或 IBM 扩展字符：只有 IBM 关于 IBM-943 和 IBM-932 的页面和关于 Shift_JIS 的一般页面。

<a id="mf-backspace-replace-mode"></a>

## Micro Focus：ACCEPT 字段替换模式下的 Backspace（T0309，2026-12-23）

在 Micro Focus（Adis）中，替换（覆盖）模式下的 Backspace 把光标后退一个字符，并在那里放入从恢复缓冲区弹出的字符：被覆盖的字符回来，最后被覆盖的最先回来。它既不是 `ACCEPT` 开始时字段在该位置的值，也不是提示字符。缓冲区为空，或该字符在字段中无效时，放入空格，数字字段中放入零。这是默认行为；ADISCTRL 设置 "Auto-restore during backspace in replacement editing mode" 的选项 2 改为空格。

- **Backspace Character。** "Moves the cursor to the unprotected character position logically preceding the current one, pushes the character there into the retype buffer and replaces it with one popped from the restore buffer. When in insert mode, removal is achieved by moving the remaining characters in the field along one position and popping a character from the overflow buffer to occupy the gap at the end." 以及 "In either case, if the relevant buffer is empty or the next character is not valid for the field, a space or zero (according to type of field) is used."（Server Express 4.0 SP2，"Configuring Your Keyboard"，Standard Adis Key Functions，`uikeyc.htm`；Visual COBOL 11.0 和 8.0 的日文版 BKCICIADISS043 的 機能 14：文字のバックスペース 相同：「その文字を再入力用のバッファーにプッシュし、復元用のバッファーから取得した文字に置き換えます」。）
- **还有什么会填入恢复缓冲区。** Delete Character "Pushes the character currently under the cursor into the restore buffer"（数字字段除外）；Clear to End of Field 和 Clear Field 压入它们清除的字符；Clear Screen 清空恢复缓冲区和重新输入缓冲区（同一页）。插入把字符挤出末尾时，该字符进入溢出缓冲区（Insert Single Character，同一页）。
- **设置。** "Auto-restore during backspace in replacement editing mode. Specify the action of the Backspace key in free-format fields, when in replacement editing mode"：1 "Auto-restore is enabled. Previously overtyped characters are restored, as characters are deleted. This is the default."；2 "Auto-restore is disabled. Deleted characters are replaced by spaces."（Server Express 4.0 SP2，"Configuring Enhanced ACCEPT and DISPLAY"，`uiadcf.htm`；Object COBOL 4.1 的 `uiadcf.htm` 相同；日文为 Visual COBOL 11.0 和 8.0 的 BKCICIADCFS023 中的 置換編集モードでのバックスペース中の自動復元。）
- **数字。** PIC 9(5) 中为 00000：输入 1、2、4 得到 12400，再按 Backspace 得到 12000（Server Express 4.0 SP2，"Adis"，`uiadis.htm`）。同一页："Data entry of simple numeric and numeric-edited fields with no zero suppression is similar to that for alphanumeric fields"，T0320 据此认为 Backspace 和清除功能在这些字段中与文本中相同。
- **没有说明的。** 只有该设置说明覆盖输入会把旧字符压入恢复缓冲区；缓冲区能容纳多少字符；移到另一个字段时是否清空（只提到 Clear Screen）。Retype Character "Pops a character from the restore buffer"，而 Backspace 压入的是重新输入缓冲区；Visual COBOL 11.0 的措辞相同（復元用のバッファー），因此仍不明确。
- **其他厂商，仅作参考。**
  - RM/COBOL 12 User's Guide，p. 213（字段编辑键）和 p. 382（TERM-INPUT，BACKSPACE）：破坏性退格，描述中不区分替换模式和插入模式；删除光标左边的字符，其余字符左移，在右端放入提示字符（没有 PROMPT 时为空格）。
  - 日立 COBOL2002 使用の手引 手引編（3021-3-602-50），12.2.2 キーの機能，p. 256：BackSpace 「現在カーソルが位置づけられているカラムの入力を取り消し，カーソルが左に 1 カラム移動します」，没有说明该处留下什么；3021-3-602-30 和 -40 的列表相同。
  - GnuCOBOL：在 [tools/screens](../../../tools/screens/README.md) 中用 cobc 3.2 实测，见 [compatibility.md](../dialects/compatibility/screens.md#gnucobol-的屏幕)；这里没有重新实测。
- **搜索无结果。**
  - `reference/micro-focus/**`（所有版本，英文和日文）中搜索 "replacement mode"、"replace mode"、"overtype"、"insert mode"、"auto-restore"、"restore buffer"、"retype buffer"、置換編集、自動復元、復元バッファ、再入力バッファ：只有上述页面；这里的 Visual COBOL 10.0 和 11.0 英文页面不包括 Adis 各书；Net Express 3.0 和 3.1 的 `fhdfed.htm` 以及 Server Express 5.0 的 `rhsqst13.htm`、`rhsqus03.htm` 讲的是编辑器和 SQL 工具。
  - Visual COBOL 11.0 日文版的 BKCICIADCFS023 原本不在 `reference/` 中；从 https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/BKCICIADCFS023.html 获取（200，与 8.0 的副本字节相同）。
  - `reference/` 中的 ACUCOBOL-GT 8.1.3 Reference Manual、九个富士通 PDF 和其他日立 PDF：没有 Backspace。
- **对 Cobaltite 的意义。** T0320 之前，`run` 在 `--dialect MF` 下放回 `ACCEPT` 开始时字段在该位置的字符，在 Delete 或清除之后、在用光标键移到的位置覆盖输入之后以及插入模式下与 Adis 不同。T0320 起它按上文保留恢复缓冲区和溢出缓冲区；页面未说明之处采用的解读和拒绝的情形见 [compatibility.md](../dialects/compatibility/screens.md#micro-focus-的屏幕)。

<a id="acu-window-characters"></a>

## Micro Focus：ACUCOBOL-GT 窗口语法的字符与颜色（T0034，2026-12-23）

ACUCOBOL-GT 的手册说明了 `DISPLAY WINDOW` 的颜色如何作用于窗口中的语句，但没有说明 `BOXED`、`DISPLAY LINE`、`DISPLAY BOX` 和 `SHADOW` 用哪些字符画：这些交给终端和 ACUCOBOL-GT 运行时的设置，而 Micro Focus 没有这些设置。这些字符仍然拒绝（[compatibility.md](../dialects/compatibility/screens.md#micro-focus-的屏幕)）。

- **Micro Focus。** "the line-drawing set of the terminal" 或 "equivalent ASCII characters"（Visual COBOL 11.0 的 BKUIUIWNSYS003F001 到 F003；Server Express 4.0 SP2 的 uiwnsy）。没有说明阴影的样子，也没有说明窗口的颜色对之后语句的作用。
- **字符，ACUCOBOL-GT 8.1.3 Reference Manual。**
  - BOXED："The terminal's line drawing set is used to draw the box. If the terminal does not have a line drawing set, hyphens and vertical bar characters are used."（DISPLAY WINDOW，BOXED Phrase 2，第 6-148 页）。没有提到角。
  - DISPLAY LINE 和 DISPLAY BOX："drawn using the best mode available on the display device"，并使用 "the appropriate intersection character"（General Rules 1 和 2，第 6-155、6-158 页）。
  - ACCEPT FROM SCREEN 把线段作为代码 X"01" 到 X"11" 返回；其技术说明用 INSPECT 把它们转换为 " -|+++++++++|-|- "（第 6-95、6-96 页）。这是给程序的示例，不是运行时画出的字符。
- **字符，ACUCOBOL-GT 8.1.3 Appendices。** DOS_BOX_CHARS 给出 Windows 控制台运行时的 13 种线段，未设置 CODE_SYSTEM 时默认是 196 179 218 191 192 217 193 195 194 180 197 223 220（H-58、H-59）；V23_GRAPHICS_CHARACTERS 是旧 UNIX 运行时的代码（H-184）。没有 UNIX 终端的列表。
- **阴影。** "The way the shadow is displayed is determined by the SHADOW-STYLE setting of the SCREEN option in your runtime configuration file"（SHADOW Phrase，第 6-151 页）。SCREEN 选项在 User's Guide 的 4.4.2 节（Appendices，H-137），而 Wayback Machine 中的 8.1.3 书籍里没有它。W$PALETTE 只说颜色 1、8、9 和 16 "affect the rendering of window shadows"（Appendices，I-336）。
- **颜色。**
  - DISPLAY WINDOW 的 COLOR："These colors are used whenever the window is erased and as default colors for future ACCEPT and DISPLAY statements"；未给出的颜色继承当前窗口的颜色（COLOR Phrase 1 和 2，第 6-148、6-149 页）。
  - HIGH、LOW 和 STANDARD "set the default intensity for any future ACCEPT/DISPLAY statements made to this window"（第 6-149 页）。
  - REVERSED "exchanges the window's foreground and background colors. This will affect every ACCEPT and DISPLAY statement in the new window"（第 6-148 页）。这种语句中给出的颜色或 REVERSE-VIDEO 会怎样，没有说明。
  - 通用屏幕选项的 COLOR Phrase：未给出的颜色取 "the corresponding default for the current subwindow"（规则 3，第 6-26 页）；其表中背景白色为 256（第 6-25 页），而 Micro Focus 的页面为 25（BKUIUIWNSYS003F003，Server Express 4.0 SP2 的 uiwnsy 也是）。
  - WINDOW_INTENSITY 默认为 1，使运行时采用 DISPLAY WINDOW 中 COLOR 的亮度（Appendices，H-198）；Micro Focus 没有这样的设置，其页面说 COLOR 的属性 "actioned"。
- **结论（T0330，2026-12-23）。** 按这些页面执行：窗口的颜色和亮度用于清除窗口，并作为其中语句的默认值，窗口中的窗口继承它们；REVERSED 交换窗口中每条语句的颜色，语句自己给出的也交换（"every ... statement"）。拒绝：带 REVERSED 的窗口中的 REVERSE-VIDEO 和任何亮度，以及 WITH COLOR 中的反显、下划线、闪烁和白色背景（25 或 256）。见 [compatibility.md](../dialects/compatibility/screens.md#micro-focus-的屏幕)。
  - 为什么适用 ACUCOBOL-GT 的规则：Micro Focus 把这一语法称为 ACUCOBOL 的语法（"Your COBOL system provides some support for ACUCOBOL windowing syntax"，Server Express 4.0 SP2 的 uiwnsy；Visual COBOL 11.0 的书 "ACUCOBOL-GT window syntax"，BKUIUIWNSY）。Micro Focus 的页面说法不同时以它为准：WITH COLOR 中的 0 是默认运行时系统属性，即黑底白字（BKUIUIWNSYS003F003；Server Express 4.0 SP2 的 uidatt），而不是当前窗口的颜色（第 6-26 页，规则 3）。
- **搜索但没有结果。**
  - ACUCOBOL-GT 8.1.3 User Interface Programming（Book 2）：只有图形控件（BAR、FRAME、边框样式），没有文本模式窗口的字符。
  - `reference/acucobol/` 中 extend 9.0 到 10.2 的发行说明：BOXED 只涉及输入字段（9.2.3 的 ECN-4274；9.2.1）。
  - Wayback Machine 中 `supportline.microfocus.com/documentation/books/acu/813/` 的列表：PDF 只有 Reference Manual、Appendices 和 User Interface Programming。
- **已下载。** `reference/acucobol/acucobol-gt-8.1.3-appendices.pdf`。

<a id="mf-pic-u"></a>

## Micro Focus：PIC U、UTF-8 数据项和 U 函数（T0346，2026-12-23）

Micro Focus 从 Visual COBOL 和 Enterprise Developer 6.0（级别 `MF"21"`）起在原生 COBOL 中有字类 UTF-8 的 `PIC U` 数据项；作用于英数字 UTF-8 文本的 U 函数更早，从 2.2 Update 2（级别 18）起。所以语法对 `PIC U` 的 `MF>=21` 是对的，而 T0333 的拒绝（“只有 IBM”）对 Micro Focus 6.0 及以后是错的：那里它是一个尚待实现的功能，依据下列页面。COBOL Server 2.3J（级别 18）没有 `PIC U`，但有 U 函数。

- **各版本的起点**（amc 上的日文手册 `VC<v>/Eclipse/`，以及 `reference/micro-focus/visual-cobol-<v>-ja/`）：

| 功能 | 最早版本 | 页面 |
| --- | --- | --- |
| `ULENGTH`、`UPOS`、`USUBSTR`、`USUPPLEMENTARY`、`UVALID`、`UWIDTH`，参数为字母或英数字的 UTF-8 文本 | ED 2.2 Update 2（2.1、2.2、2.2 Update 1：404）；2.3 中有 | GUID-B1074B5A（ULENGTH）及同类页面：“argument-1 must be alphabetic or alphanumeric, and must contain valid UTF-8 encoded characters” |
| `PIC U`、`BYTE-LENGTH`、`U"…"`、`UX"…"`、`GROUP-USAGE UTF-8`、MOVE、比较、VALUE | 6.0（5.0 都没有） | 6.0 的新功能（GUID-60E2DD1E）：“IBM の Enterprise COBOL バージョン 6.3 で導入された PIC U データ型がネイティブ COBOL でサポートされるようになりました” |
| U 函数也接受国家字符（UTF-16）和 UTF-8 参数 | 6.0 | GUID-60E2DD1E；11.0 的 ULENGTH |
| `DYNAMIC LENGTH`（PIC X 或 PIC U）、JVM COBOL 中的 `PIC U` | 7.0 | 7.0 的新功能（GUID-08188A1C）；GUID-281996F7 |
| 指令 `DISPLAY-PICU"ANSI"`/`"UTF8"` | 8.0（6.0 和 7.0 没有该页，也不在指令列表 HRCDRHCDIR0W 中） | 8.0 的新功能（GUID-44E3F22D）；GUID-D7ABC936 |
| 级别 21 = 6.0，22 = 8.0，23 = 10.0 | | 指令 MF，11.0 的 HRCDRHCDIR4E |

- **规则**（未注明时为 11.0；6.0 到 10.0 的同一页面也有这些段落）：
  - 存储：“各文字に必要な記憶域のバイト数は 4 バイトです”，所以 `PIC U(4)` 占 16 字节；未用的字节填 x'20'，截断发生在字符边界（UTF-8 データ，6.0 和 11.0 的 GUID-ED574236）。`PIC U(n)` 的 LENGTH 总是 n，尽管存储是 4*n 字节（LENGTH，HRLHLHPDF70O）。
  - `PIC U BYTE-LENGTH n`：恰好 n 字节，用 UTF-8 空格填充或截断；只能有一个 U；不能和 DYNAMIC LENGTH 一起用；字符数在 [ceil(n/4), n] 之间（PICTURE，HRLHLHPDF40G；GUID-ED574236）。`GROUP-USAGE UTF-8` 组中只能有 BYTE-LENGTH 数据项；该组按其字节长度当作 `PIC U BYTE-LENGTH` 处理（GROUP-USAGE，HRLHLHPDF40V）。
  - USAGE：只能是 UTF-8，省略时隐含；允许的表意常量和其他子句有列表（HRLHLHPDF40G，符号 U）。
  - VALUE：UTF-8 常量、英数字常量（转换为 UTF-8）或表意常量；固定字符长度时字符数、BYTE-LENGTH 时字节数不得超出（VALUE，HRLHLHPDF40R）。
  - 常量 `U"…"`/`U'…'`，可用 `\uhhhh` 和 `\U00hhhhhh` 转义（不含 D800–DFFF），`UX"…"` 检查是否为有效 UTF-8；字类 UTF-8 的常量只用于原生 COBOL（UTF-8 定数，GUID-03D75585）。表意常量：SPACE 为 UX'20'，HIGH-VALUE 为 UX'F48FBFBF'，LOW-VALUE 为 UX'00'（表意定数値，HRLHLHCLANU014F004）。
  - MOVE：非 UTF-8 的发送项先转换为 UTF-8；UTF-8 到 UTF-8 不转换；截断时不拆开字符是“プログラマーの責任”（MOVE，HRLHLHPDFA02）。概述页说 UTF-8 数据项只能移到国家字符或 UTF-8 数据项，只接收字母、英数字、国家字符或 UTF-8（GUID-ED574236）。
  - 比较：另一操作数先转换为 UTF-8，短的用 UTF-8 空格补齐，按字符的十六进制值比较，PROGRAM COLLATING SEQUENCE 不起作用（比較条件，HRLHLHPDF60C）。
  - 接受 UTF-8 的函数：BIT-OF、BYTE-LENGTH、DISPLAY-OF、HEX-OF、LENGTH、LOWER-CASE、NATIONAL-OF（默认 CCSID 1208）、TRIM、UPPER-CASE 和 6 个 U 函数（GUID-ED574236；HRLHLHPDF70E、HRLHLHPDF70S、HRLHLHPDF70Z、HRLHLHPDF71H）。UNSTRING 接受 USAGE UTF-8（HRLHLHPDFC0B）。
  - `DISPLAY-PICU`：`ANSI`（默认）在显示前把 `PIC U` 数据项转换为代码页 1252，`UTF8` 直接显示；UTF-8 代码页或 UNIX 上 UTF-8 的 LANG 应设 `UTF8`；9.0 起加了“Enterprise Server 環境では DISPLAY-PICU"UTF8" を設定しないでください”（8.0 和 9.0 的 GUID-D7ABC936）。
- **不明确之处，留给实现的任务。**
  - 保留字表给 `BYTE-LENGTH` 的级别是 22（8.0），但 6.0 的 PICTURE 页已有 BYTE-LENGTH 短语（[dialect-versions.md](../dialects/dialect-versions.md)）。
  - UNIX 上非 UTF-8 区域设置（如生产环境的 Shift_JIS）下 `DISPLAY-PICU"ANSI"` 显示什么：页面只提到代码页 1252。
  - UTF-8 到英数字的 MOVE，需要把 HRLHLHPDFA02 的 MOVE 表和概述 GUID-ED574236 对照阅读。
- **已下载**到 `reference/micro-focus/t0346/`：6.0 和 11.0 的 UTF-8 データ，8.0 和 9.0 的 DISPLAY-PICU，6.0、7.0、8.0 的新功能，7.0 和 8.0 的指令列表，ED 2.2 Update 2 的 ULENGTH。
- **搜索无结果。**
  - amc 上的 DISPLAY-PICU（GUID-D7ABC936）：`VC60`、`VC70`、`ED60` 和 `VC120` 返回 404；`VC120` 的 UTF-8 データ（GUID-ED574236）404（amc 没有 12.0）。
  - `ED21`、`ED22`、`ED22U1`（`html/`）的 ULENGTH（GUID-B1074B5A）404；Visual COBOL 2.2 Update 2 的新功能（GUID-AD5D0C55）没有提到 U 函数。
  - `reference/` 中 Visual COBOL 3.0 到 5.0 和 Enterprise Developer 2.1 到 5.0 的语言参考没有 PIC U、USAGE UTF-8 或 BYTE-LENGTH。
- **应当固定这些结论的测试**（由实现或拒绝的任务添加）：每个测试写明其页面，至少 HRLHLHPDF40G、GUID-ED574236、GUID-03D75585、HRLHLHPDF40R、HRLHLHPDFA02、HRLHLHPDF60C、HRLHLHPDF40V、HRLHLHPDF70O、GUID-D7ABC936 和 HRCDRHCDIR4E（`MF"21"` 以下拒绝 PIC U，从它起接受）；U 函数从级别 18 起用 GUID-B1074B5A。

<a id="mf-amc-ja-editions"></a>

## Micro Focus：amc 上的日文版、2.3 及其 Update（T0385、T0386、T0389、T0395，2026-12-24 和 25 日）

Visual COBOL 和 Enterprise Developer 各版本的日文 HTML 手册由一个索引列出：`https://www.amc.rocketsoftware.co.jp/support/manuals.asp`。2026-12-24 之前没有任何查找用过它；通过它找到了 `reference/` 中原先没有的 2.3 Update 1 和 2。抓取时的索引保存在 `reference/micro-focus/other-books/t0386/manuals.asp.html`。

- 它链接 Enterprise Developer `ED21` 到 `ED110`（2.1、2.2、2.2 Update 1 和 2、2.3、2.3 Update 1 和 2、3.0 到 11.0），Visual COBOL `VC23U2` 和 `VC30` 到 `VC110`，以及 Net Express 4.0 到 5.1 和 Server Express 2.0 到 5.1 的日文手册。没有 3.2J。
- 同一页面在各版本中 ID 相同：2.3 及其 Update 的页面与 11.0 同名（HRCDRHCDIR2J、HHBUCHCOMP09 等），所以引用某一版本的页面，可以在其他版本中按同名查到。
- 语言参考从 GUID-D84DDFBC（2.3 Update 1 起）或 HRLHLHPREF 开始；编译器指令是目录中的 `HRCDRH…` 页面。

`https://www.amc.rocketsoftware.co.jp/manuals/` 下的目录有三种布局：

| 版本 | 手册的目录 | Visual Studio 手册 |
| --- | --- | --- |
| 2.1、2.2、2.2 Update 1 和 2 | `ED21/html/` 等 | 无 |
| 2.3、2.3 Update 1 | `ED23/html/`、`ED23U1/html/` | `html2/` |
| 2.3 Update 2 | `ED23U2/Eclipse/`、`VC23U2/Eclipse/`（`ED23U2/html/` 返回 404） | `VS2012/`、`VS2013/`、`VS2015/` |
| 3.0 | `ED30/Eclipse/`、`VC30/Eclipse/` | `VS2012/`、`VS2013/`、`VS2015/`、`VS2017/` |
| 4.0 | `…/Eclipse/` | `VS2013/`、`VS2015/`、`VS2017/` |
| 5.0 到 7.0 | `…/Eclipse/` | `VS2017/`、`VS2019/` |
| 8.0 | `…/Eclipse/` | `VS2017/`、`VS2019/`、`VS2022/` |
| 9.0 到 11.0 | `…/Eclipse/` | `VS2022/` |

各版本有什么（T0386，2026-12-24；Enterprise Developer，以及 Visual COBOL 单独成书时的情况）。这些页面现在在 `reference/micro-focus/*-ja/`（T0386 的 README 行）；指令页面的比较见 `tools/mf-manuals/ja-editions-directives.tsv`，规格图片的比较见 `crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv`。

| 版本 | 语言参考页数 | 指令页数 | 与上一版相比改动的指令页（语法 / 仅措辞） |
| --- | --- | --- | --- |
| 2.1 | 418 | 341 | – |
| 2.2 | 418 | 344 | 6 / 8 |
| 2.2 Update 1 | 410 | 344 | 21 / 2 |
| 2.2 Update 2 | 433 | 342 | 39 / 4 |
| 2.3 | 433 | 344 | 33 / 1 |
| 2.3 Update 1 | 456 | 344 | 81 / 250 |
| 2.3 Update 2（ED；VC） | 457；464 | 344；342 | 62 / 42；VC 与 ED 相比：15 页不同 |
| 3.0 | 888 | 343（VC 341） | 25 / 44 |
| 4.0 | 890 | 343（VC 339） | 27 / 4 |
| 5.0 | 908 | 341（VC 337） | 201 / 133 |
| 6.0 | 920 | 341（VC 337） | 55 / 71 |
| 7.0 | 924 | 341（VC 337） | 6 / 6 |
| 8.0 | 936 | 341（VC 337） | 7 / 1 |
| 9.0 | 951 | 341（VC 337） | 7 / 8 |
| 10.0 | 936 | 341（VC 337） | 10 / 8 |
| 11.0 | 936 | 341（VC 337） | 2 / 0 |

- 351 个指令页面中有 346 个在 2.1 到 11.0 之间改动过；大的变化在 2.3 到 2.3 Update 1（重新翻译）、4.0 到 5.0 以及 5.0 到 6.0。这些改动是按哈希和词集找出的；只细读了 2.3 及其 Update 的改动（见下）。
- 未比较：语言参考和指令以外的手册（规格引用的页面除外），以及索引中 Net Express 和 Server Express 的条目（T0385 已为 NCHAR 查过）。

Visual Studio 手册与 Eclipse 手册内容相同，只是面向托管代码；Cobaltite 引用 Eclipse 手册。

- 从 2.3 Update 2 起，它们的目录与 Eclipse 列出相同的页面（2.3 Update 2 多一页）。
- 每版有 4（2.3 `html2/`）到 122（9.0）个页面文字不同，大多是 Eclipse 写 JVMGEN 或 JVM 的地方写成 ILGEN 或 .NET（例如 HRLHLHARES01U005、HRCDRHCDIR0H）。各版本最新 IDE 的这些页面在 `reference/micro-focus/*-<ide>-ja/`。
- 它们的图片与 Eclipse 的字节相同，只有 3.0 的九张和 4.0 的五张例外（`HRLHLHPDF306IMG`、`901`、`902`、`C19`、`C20` 等），这些在同版本的 Eclipse 页面中画的是 `lrpdf…`。
- 未按字节比较：较旧的 Visual Studio 目录（2.3 Update 2 到 4.0 的 VS2012、VS2013、VS2015，5.0 到 8.0 的 VS2017，8.0 的 VS2019）；它们的页面列表与 Eclipse 相同。

Enterprise Developer 和 Visual COBOL 的 3.0 到 5.0 有几张图画法不同，Enterprise Developer 5.0 的 Eclipse 手册还有两处错误（T0393，2026-12-25）。各规格的 `#` 行写明某版本依据哪本手册，`crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv` 中 3.0 到 5.0 的各行都已注明。

- 读过的目录：ED30 和 ED40 的 `tocView.html`，VC30 和 VC40 的 `tocViewVC.html`，ED50 和 VC50 的 `mf-toc.html`（都在 `https://www.amc.rocketsoftware.co.jp/manuals/` 下）。
- ENTRY 格式 1：Visual COBOL 3.0 和 4.0 显示 5.0 的 `HRLHLHPDF901IMG`，带助记名；Enterprise Developer 3.0 和 4.0 画的是 `lrpdf901`，不带助记名。
- READ：`HRLHLHPDFB02` 在 Visual COBOL 中是 READ，在 Enterprise Developer 3.0 到 5.0 中是 RAISE；Enterprise Developer 3.0 和 4.0 在 `HRLHLHPDFB03` 中画 READ（`lrpdfb06` 到 `lrpdfb10`）。Visual COBOL 3.0 和 4.0 也有 `HRLHLHPDFB03`，是含 `lrpdfb06` 到 `lrpdfb10` 的 READ 页。
- Enterprise Developer 5.0（Eclipse）：目录中 READ 一项链接到旧的 RAISE 页面，所以 READ 只在其 Visual Studio 2019 手册中；该目录不提供 `lrpdfb17` 和 `lrpdf915`（404），Visual COBOL 5.0 提供这两张图，字节与 4.0 相同。
- THREAD-LOCAL-STORAGE（`HRLHLHPDF304`）：2.1 到 4.0 显示 `lrpdf325`，字节与 5.0 的 `HRLHLHPDF325IMG` 相同。

2.3、2.3 Update 1 和 2.3 Update 2 的指令页面在少数规则上不同，`MF:VC-2.3`、`MF:VC-2.3-U1` 和 `MF:VC-2.3-U2` 都按各自的页面处理（T0389，2026-12-24）。方法：`ED23/html/`、`ED23U1/html/` 和 `VC23U2/Eclipse/` 中由 HRCDRHCDIR0W 链接的 349 个页面，比较其语法、默认值和 `$SET` 字段；措辞和只涉及 IL 的改动不计。决定规则的页面在 `reference/micro-focus/visual-cobol-2.3-ja/`。

- `DBSPACE"MIXED"` 首见于 2.3 Update 1（`ED23` 与 `ED23U1` 的 HRCDRHCDIR2J）；测试 `micro_focus_dbspace_mixed_from_2_3_update_1_hrcdrhcdir2j`（`options.rs`）和 `dbspace_mixed_from_2_3_update_1_hrcdrhcdir2j`（`micro_focus_dbcs.rs`）。
- `NATIONAL`、`COMMAND-LINE-LINKAGE` 和 `EBC-COL-SEQ` 首见于 2.3 Update 2（`VC23U2` 的 HRCDRHCDIR0W；`ED23` 和 `ED23U1` 中没有）。
- 从 2.3 Update 1 起，`cobol.dir` 中被拒绝的指令会终止编译（HHBUCHCOMP09，[见上](#mf-directive-files)）。
- 两个 Update 都是级别 18（`ED23U1` 和 `VC23U2` 的 HRCDRHCDIR4E）；它们的保留字是 `ED23U1` 和 `VC23U2` 的 HRLHLHARES01U005（同一页面）。
- 其余差异由 T0395 细读（下一段）。

2.3 的指令文字在少数默认值和取值上与 11.0 不同（T0395，2026-12-24 和 25 日）。自 T0399 起 Cobaltite 按产品遵循这些默认值和 ARITHMETIC 的 `$SET`；自 T0400 起后来才有的取值按产品拒绝；自 T0401 起 DIALECT 的设定组按产品区分。各行见 `tools/mf-manuals/ja-23-directive-changes.tsv`（30 行：页面、字段、2.1 到 2.3、2.3 Update 1、2.3 Update 2、之后、Cobaltite 的做法、是否符合 2.3）。

- 默认值，按产品遵循（T0399）：NOPRESERVECASE（2.1 到 2.3 的 HRCDRHCDIRC9，包括 2.1 的英文页面；DIALECT"ENTCOBOL" 时以及 2.3 Update 1 起为 PRESERVECASE）、NOFASTINIT（2.1 到 2.3 Update 2 的 GUID-4ADDAE29；3.0 起为 FASTINIT）、SOURCE-ENCODING"OEM"（2.1 到 2.3 Update 1 的 GUID-8D8BB85B；2.3 Update 2 起为 "ANSI"）。命令行上的 SOURCETABSTOP"8" 和 SIGN"ASCII" 此前已符合。
- ARITHMETIC：2.2 和 2.2 Update 1 为 "$SET: 不可"（HRCDRHCDIR1A），2.1 和 2.2 Update 2 起为 "初期"。2.1 之前一律为 "$SET: No"：1994 年的 System Reference，Object COBOL 4.1、Object COBOL Developer Suite 4.1.40 和 4.2、Server Express 1.0、2.0、2.0.11 SP1 和 2.2 SP1 的 cyadir；4.0 SP2、5.0 和 5.1 的 cyadir 为 "$SET 不可"；REUZE Developer 6.0d（级别 14）的 rhcdir1a 和 Studio Enterprise Edition 6.0 SP1（级别 15）的 HRCDRHCDIR1A 为 "$SET: No"。这里没有级别 13 的页面，按 12 和 14 处理。没有页面说明编译器遇到它时怎么做。按产品遵循。
- 2.3 的页面没有的取值，自 T0400 起按产品拒绝：NO-SOURCETABSTOP（HRCDRHCDIRCE，2.3 Update 1 起）、SIGN 的方言值和模式值（HRCDRHCDIR61，2.3 Update 1 起）、COMP"opt"（HRCDRHCDIR1Z，2.3 Update 2 起）、RECMODE"RMCOBOL"（HRCDRHCDIR5H，2.3 Update 1 起）、CHECKDIV"ACOS" 和 "ISO2002"（HRCDRHCDIR1U，4.0 起）、DIALECT"ACU"（HRCDRHCDIR2P，2.3 Update 1 起）、NOPRINT-EXT（HRCDRHCDIR58，2.3 Update 1 起）。
- INDD（HRCDRHCDIR3O）和 USE（HRCDRHCDIR74）在 2.3 Update 2 增加了写法；Cobaltite 对两者的所有写法都拒绝。
- 自 T0401 起，DIALECT 的设定组（HRCDRHCDIRB0 到 HRCDRHCDIRBC，DOSVS 为 GUID-890698BF）按产品区分。2.1、2.2、2.2 Update 1、2.2 Update 2、2.3、2.3 Update 1、2.3 Update 2、3.0、4.0 以及 5.0 到 10.0 的日文页面的项目列表与 11.0 逐项比较过（`directive-sets/MF.toml` 中的 `[[differs]]`）：
  - 2.1 到 2.3 Update 2：ALIGN 不带 OPT；MF 中没有 FASTINIT；ANS85 和大多数大型机方言中有 COMS85；HOSTNUMMOVE"2" 和 HOSTNUMCOMPARE"2"；RECMODE"COB370" 和 PERFORM-TYPE"COB370"；NOEXTINDEX 和 NOOLDSTRSUB，MF 中还有 NOFLAGCD；ANS85 中没有 TRUNCCALLNAME"8"。
  - 2.1 到 2.2 Update 1 另外：COMP5-BYTE-ORDER"NATIVE"（MF、ENTCOBOL、OS390、BS2000），不带值的 INDD、OUTDD 和 STICKY-LINKAGE，FLAGCD"W"；2.3 Update 1 给 ENTCOBOL 加了 TRUNCCALLNAME"8" 和 HOSTFD，给 DOSVS 加了 HOSTFD。
  - 3.0 和 4.0：ANS85 和大型机方言中仍有 COMS85，还有 HOSTNUMMOVE"2"、NOEXTINDEX；5.0：没有 COMS85；6.0 到 10.0 与 11.0 相同。
  - 页面上的笔误，按相邻版本在同一位置的 NSYMBOL"NATIONAL" 和 COPYLISTCOMMENT"7" 理解：NONSYMBOL"NATIONAL"（2.2 Update 2 和 2.3 的 ENTCOBOL）和 COPYCOMMENT"7"（2.2 Update 2 到 2.3 Update 2 的 VSC23 和 VSC24）；这些方言无论如何都被拒绝。
- COB370 还是 COBOL370（2026-12-25 查找）：2.1 到 2.3 的页面互相矛盾；这些版本 DIALECT 的两个名称都接受，因为它们给出的列表设定 INDD 和 OUTDD，无论用哪个名称都被拒绝，没有程序依赖这个名称。若将来支持这两个指令，这个名称就成为未规定行为登记表中的一个点。
  - 2.1 到 2.3：DIALECT 页面（HRCDRHCDIR2P）只列出 COBOL370，链接到 HRCDRHCDIRB3；该页写 DIALECT"COB370"、"COB371" 和 "COB372"，英文标题为 "COB370, COB371 and COB372 DIALECT settings"。
  - 2.3 Update 1 和 2：DIALECT 页面列出各方言页面的标题 "COB370, COB371, COB372"；HRCDRHCDIRB3 与 2.3 相同。
  - 3.0 到 11.0：HRCDRHCDIRB3 写 DIALECT"COBOL370" 到 "COBOL372"；日文标题仍为 COB370，英文标题为 "COBOL370, COBOL371 and COBOL372 DIALECT settings"（3.0 页面的反馈主题；英文 7.0 到 12.0 的目录）。
  - Server Express 4.0 SP2（cyadir）：DIALECT 列出 COBOL370，没有 COBOL371 或 COBOL372；DIALECT"COBOL370" 的列表中有 PERFORM-TYPE"COB370"，而那里 PERFORM-TYPE 的页面只有 MF、OSVS 和 RM。
  - RECMODE（HRCDRHCDIR5H）：2.1 到 2.3 为 COB370，2.3 Update 1 起为 COBOL370。PERFORM-TYPE（HRCDRHCDIR53）：2.1 到 4.0 为 COB370，5.0 起为 COBOL370 和 OS390。两者都按产品处理（T0401）。
  - 另外查过但没有结果：`reference/micro-focus/enterprise-developer-2.1-en`（没有指令页面）；microfocus.com 上的英文版 Visual COBOL 和 Enterprise Developer 2.3（重定向到 404，此前已记录）；这里的英文 7.0 到 12.0（指令页面中没有 COB370）。
- DOSVS（2026-12-25 获取）：2.1 到 2.3 的 DIALECT 页面链接的 HRCDRHCDIRB4 在 `ED21`、`ED22`、`ED22U1`、`ED22U2` 和 `ED23`（`html/`）中返回 404。GUID-890698BF：`ED21` 和 `ED22` 为 404，`ED22U1`、`ED22U2` 和 `ED23`（`html/`）以及 `ED30`、`ED40`、`ED50`、`ED60`、`ED70`、`ED80`、`ED100` 和 `ED110`（`Eclipse/`）为 200。因此 DIALECT"DOSVS" 在 2.1 和 2.2 中被拒绝。
- 2026-12-24 和 25 日下载（全部 200）：`ED21`、`ED22`、`ED22U1`、`ED22U2` 和 `ED23`（`html/`；2.1 和 2.2 返回英文文字）的 GUID-8D8BB85B；`ED23/html/` 的 45 个 GUID 指令页面；`ED110/Eclipse/` 的 78 个；`ED30`、`ED40` 和 `ED50`（`Eclipse/`）的 GUID-4ADDAE29。README 行和脚本（`reference/micro-focus/other-books/t0395/`）属于 T0395。
- 未查：3.0 到 10.0 中除 FASTINIT 外的 GUID 指令页面；Visual Studio 手册；指令手册以外的页面。
- 2026-12-25 下载（T0399，全部 200）：`ED21`、`ED22`、`ED22U1` 和 `ED22U2`（`html/`；2.1 和 2.2 为英文）的 GUID-4ADDAE29：四者默认值都是 NOFASTINIT。
- 级别 16 之前的 FASTINIT：按 NOFASTINIT 处理。
  - 到级别 12 为止，指令手册（Object COBOL 4.1 以及 Server Express 1.0、2.0、2.2 SP1 和 4.0 SP2 的 `cyadir`）没有 FASTINIT，而 INITIALIZE 不影响基本 FILLER 数据项（Object COBOL 4.1 的语言参考，`lrpdf9.htm`）。
  - 级别 13 到 15：这里没有它们的指令列表，所以与其他指令一样，取级别 12 和 16 都有的；级别 16 为 NOFASTINIT。
  - 不能只靠 grep 判断：这里的一些旧手册是 grep 读不了的 PDF。

DBSPACE 可以出现在哪些 `$SET` 中、CHECKREFMOD 为什么被拒绝，都按各产品的页面（T0398，2026-12-25）。

- DBSPACE：Object COBOL 4.1 和 Server Express 2.2 SP1 的 `cyadir` 为 "$SET: Any"，Server Express 4.0 SP2 的为 "$SET 任意の行"；2.1 到 2.3 的 HRCDRHCDIR2J 为 "$SET: 任意"，2.3 Update 1 起为 "初期"。后面的 `$SET` 对其后编译的内容生效（2.3 的 HHBUCHCOMP08）。自 T0403 起，这对其后的每个数据描述和每个语句生效，所以程序内的 DBSPACE 不再被拒绝。
- CHECKREFMOD：2.3 的 GUID-874F9C72 没有限制，也没有说检查失败时怎样，而同一本手册的 HRCDRHCDIR0D 写的是托管 COBOL；这是 `UDI008` 点，策略的所有级别都拒绝（T0399）。2.3 Update 1 和 2 的 GUID-874F9C72 以及 3.0 到 5.0 的 HRCDRHCDIR0D 为仅托管 COBOL；6.0 到 10.0 的 HRCDRHCDIR0D 和 11.0 的 GUID-874F9C72 为仅 JVM COBOL，11.0 的 HRCDRHCDIR6Q 把它与 SSRANGE"2" 和 "3" 相比。

`DBCS` 的默认值在 2.1 到 4.0、级别 8 至 10、Windows 上的级别 11 以及 UNIX 上从级别 12 起不明确，登记为未定义行为点 `UDI007`（T0389；[unspecified-behaviour.md](../unspecified-behaviour.md)）。

- 2.1 到 4.0 的 HRCDRHCDIR2I（包括 `VC23U2/Eclipse/`）：默认 NODBCS，不分平台。5.0 起：Windows 上 DBCS"3"，UNIX 上 NODBCS。
- HRCDRHCDIR2P 和 HRCDRHCDIRB7：默认方言 DIALECT"MF" 设定 DBCS"3"。
- 2.1 之前，页面（rhcdir2i）写的是各产品平台的默认值。Windows：Net Express 5.1 WrapPack 1（级别 12）和 REUZE Developer 6.0d（级别 14）为 DBCS"3"，所以 `MF:LEVEL-12` 到 `MF:LEVEL-15` 在 Windows 上取 DBCS"3"。UNIX：Server Express 4.0、4.0 SP2、5.0、5.1 和 5.1 WrapPack 2 为 NODBCS。
- 2.1 的日文页面与 UNIX 产品 Server Express 5.1 的页面逐字相同，只丢了默认值后面的“方言”一词。只在 Windows 上运行的 Visual Studio 版 2.3 Update 2、3.0 和 4.0 的页面也写 NODBCS。所以在 Windows 上，2.1 到 4.0 的 NODBCS 很可能是 UNIX 文本的残留，但这些版本没有任何页面写 DBCS"3"。
- 默认值后的 "( Dialect )" 表示该指令由 DIALECT 设置（Server Express 4.0 和 REUZE 6.0d 的 rhcdir0x："Directives that are set by DIALECT are indicated by ( Dialect )"）。它没有说明默认方言是否算作已设置。
- 在这些手册中 MF 的默认值都大于 7，它 "sets DBCS"3" and DBSPACE immediately"（rhcdir4e、HRCDRHCDIR4E）；DBSPACE 的页面把这个默认值计算在内（HRCDRHCDIR2J），DBCS 的页面没有说明。
- Visual COBOL 3.0 和 4.0 的英文页面（`VC30/DevHub/`、`VC40/EclUNIX/`）出现在网络搜索的索引中，但无法阅读：网站转到 404 页面，Wayback Machine 没有存档。
- 查过但没有结果：Wayback Machine 中 2.1 到 4.0 的英文页面（documentation.microfocus.com 的 Enterprise Developer、Visual COBOL 和 Studio Enterprise Edition 6.0 的 infocenter；www.microfocus.com/documentation 的 2.2 到 4.0；索引离线，所以按地址直接查）；docs.rocketsoftware.com 的搜索只给出这些产品 7.0 起的版本；“Upgrading to Visual COBOL” 2.0 和 10.0 以及 Cumulative Changes 10.0 和 12.0 都没有提到这个默认值的改变。Server Express Remote Development Option 的帮助把默认值留空。
- UNIX 上的级别 11 已确定：NODBCS。DBCS 的页面这样给出，默认方言 DIALECT"ANS85" 也是如此；它还有 NOMF，所以默认的 MF"10" 及其 DBCS"3" 不起作用（Server Express 1.0、2.0、2.0.11 SP1 和 2.2 SP1 的 cyadir：DBCS、DIALECT）。
- Windows 上的级别 11 与级别 10 相同："All default directive settings in Net Express are the same as in Object COBOL V3.4, Workbench V3.4, Object COBOL V4.0, Workbench V4.0, and Visual Object COBOL V1.0"，而且 DIALECT 的默认值是 NODIALECT（Net Express 3.0 的 mcdire 6.1 和 6.5，以及 3.1 的 mcdire）。该章没有写出 DBCS 的默认值，也没有找到这两个产品的完整指令列表。
- 级别 9 和 10 没有 DIALECT，而那里 MF 的值大于 7 时立即设置 DBCS"3"，与默认的 NODBCS 矛盾：HP MPE/iX 5.0 翻印的 System Reference Volume 2（B2433-90046，`system-reference-2-34` 和 `-38`）中默认为 MF"9"，Object COBOL 4.1、4.1.40 和 4.2 的 cyadir 以及 3.2 的说明（changes.1）中默认为 MF"10"。两者都写 "Environment: All"，所以 Windows 不例外。级别 8 也以这些页面为依据：MF"8" 大于 7，所以设置 DBCS"3"。
- 级别 7 及以前：按上述页面，MF"7" 设置 DBCS"2"，更低的值不设置 DBCS。所以 DBCS"3" 是错的：在所有平台上，策略的任何级别都拒绝。
- 查过但没有结果：Wayback Machine 中 Net Express 3.0 和 3.1 的指令列表。级别 1 至 10 的产品用于 DOS、Windows 和 OS/2 的帮助文件，在网上只有第三方的副本（discmaster.textfiles.com、dos-help.soulsphere.org），其发布权不明；这个点不以它们为依据。
- 除 DBCS 页面本身外，没有页面支持 NODBCS，所以 `unguaranteed` 取 DBCS"3"，即 DIALECT"MF" 和 MF 的默认值所设置的值。
- 所以没有 DBCS 或 NODBCS 时，使用 DBCS 数据项或文字的程序默认被拒绝（`UDI007`）：`MF:VC-2.1` 到 `MF:VC-4.0`（以及 `MF:LEVEL-16` 到 `MF:LEVEL-19`）和级别 8 至 10 在所有平台上，级别 11 在 Windows 上，从级别 12 起的其他版本在 UNIX 上。`unguaranteed` 取 DBCS"3" 并给出警告。
- 测试：`micro_focus_dbcs_levels`（`options.rs`）、`dbcs_default_of_2_3_hrcdrhcdir2i`（`micro_focus_dbcs.rs`）、该文件中的 `dbcs_default_before_level_12_cyadir_dbcs_dialect_mf_b2433_90046_mcdire`，以及该文件和 cobaltite-java 的 `micro_focus.rs` 中的 `dbcs_default_on_unix_udi007_rhcdir2i_hrcdrhcdir2i_hrcdrhcdirb7`。

## Micro Focus：副本的查找顺序、COBCPY 与 COPYPATH（T0419，2026-12-25）

"コピーブックの検索順序"（HHBUCHCOMP0D）在 2.1 至 11.0 的每个日文版中都有，其顺序在 4.0 改变。按版本遵循（[sources.md](../dialects/compatibility/sources.md#cobcpy-与-copypath)）。

- 4.0 至 11.0：库的文件夹、主源程序的文件夹、项目的副本路径、COBCPY。已取得（200）：`VC40`、`VC50`、`VC60`、`VC70`、`VC80`、`VC90`、`VC100`、`VC110`、`ED40`、`ED50`、`ED60`、`ED70`、`ED80`、`ED90`、`ED100`、`ED110`（`Eclipse/`）。
- 2.1 至 3.0：先查副本路径，再查库、主源程序、COBCPY。已取得（200）：`ED21`、`ED22`、`ED22U1`、`ED22U2`、`ED23`、`ED23U1`（`html/`）；`ED23U2`、`VC23U2`（`Eclipse/` 和 `VS2015/`）；`VC30`、`ED30`（`Eclipse/`）。
- T0417 的 "2.3 的 404" 是路径问题：`ED23/Eclipse/` 和 `ED23U1/Eclipse/` 返回 404，`ED23/html/` 和 `ED23U1/html/` 有该页；`VC23/html/`、`VC23/Eclipse/`、`VC23U2/html/`、`ED23U2/html/` 和 `html2/` 返回 404。
- 2.1 之前：Server Express 4.0 SP2 编译器一章（`cycomp.htm`，日文）的 6.6.1 和 6.6.2：库的文件夹，未指定库时为主源程序的文件夹，然后是 COBCPY；表 6-1 表明库不是 COBCPY 下的子文件夹。那里没有项目的副本路径。
- COBCPY：Server Express 4.0 SP2 的 `cyaenv.htm`：UNIX 上用 `:` 分隔文件夹，空文件夹是当前文件夹。Visual COBOL 11.0 的环境变量一览只列出其名。
- AMC 面向 Server Express 的公开 FAQ SX03005（`reference/micro-focus/other-books/t0424/amc-faq/SX03005.html`，由 T0424 找到）与此一致：副本不在指定的库或默认库中时，COBCPY 追加文件夹；对限定的副本名不起作用；其文件夹按顺序查找，其中的 `.` 是当前文件夹。它没有提到副本路径和 COPYPATH。关于 COPYPATH 的 KB KM000037005 需要登录，没有读到。
- COPYPATH（HRCDRHCDIRCQ，`reference/` 中的所有版本）：2.1 至 2.3 Update 1 说它用于 Visual Studio 中的 .NET，对 UNIX 和 Windows 非托管代码 "無効"；2.3 Update 2 起：用于命令行，有它时不查 COBCPY；分号分隔；"$SET: なし"；参数中不能用环境变量，尽管默认值写作 COPYPATH($COBCPY)。没有任何一页说明 NOCOPYPATH 或空文件夹的作用。
- COPYSEARCH（2.3 和 11.0 的 GUID-FBE3DF53）："MF" 为源程序文件夹和 COBCPY；"RM" 为当前文件夹；"RM-EXPANDED" 同 RM，然后是 COBCPY。
- 查找后没有更多结果：`reference/` 中 Visual COBOL 10.0 至 12.0 的英文页（只有 CP 和 OpenESQL 的页提到 COBCPY）。
- 已保存：取得的全部 28 个版本的 HHBUCHCOMP0D，放在 `reference/micro-focus/` 中各版本的文件夹里（T0419 的 README 行）。

<a id="mf-copy-names-with-folders"></a>

## Micro Focus：COBCPY 与名字中带文件夹的副本

**从 Object COBOL 4.1 起只查名字中的文件夹；在此之前也查 COBCPY。** 结论：[sources.md](../dialects/compatibility/sources.md#cobcpy-与-copypath)。

- 只查该文件夹：
  - Object COBOL 4.1、Server Express 1.0、2.0、2.0.11 SP1、2.2 SP1 和 5.0（英文，Wayback Machine）以及 4.0 SP2 的 `cycomp.htm`："If the Compiler encounters a qualified COPY filename, then it only looks for the file in the directory specified in the COPY filename"；COBCPY 对 "qualified COPY filenames" 无效。
  - Server Express 4.0 SP2 的 `utedit.htm`（Editor）和 FAQ SX03005 与此一致。
  - 2.1 至 11.0 的 HHBUCHCOMP0D，日文。
- 也查 COBCPY：HP MPE/iX 5.0 的 COBOL for UNIX，`system-reference-1-45.htm` 的 "Copy Path-name"，条件是文件不在 "library-name, library-name-literal or a path-name incorporated in the file-name" 中。其表 9-1 没有两者同时出现的例子。
- 与之相反：每个 `cycomp.htm` 的例表（9-1 或 6-1）中有一行，`COPY "dir/f1"` 且 COBCPY 为 `dir1`，列出 `dir1/f1`、`dir1/f1.cbl` 和 `dir1/f1.cpy`。两条规则都得不出这些名字（COBCPY 之下应为 `dir1/dir/f1`），所以相对于同一章的两条规则，视为印刷错误。
- 没有说明：2.1 之前，Cobaltite 的副本路径与 COBCPY 谁先。
- 其他检索没有更多结果：`reference/` 中的 Net Express 3.0 至 5.1 以及 Server Express 4.0 和 4.0 SP1，其中只有 CP 和 SQL 的章节提到 COBCPY；Wayback Machine 中 `sx40`、`sx51` 和 `ocu4120` 的 `cycomp.htm`（404）。

<a id="mf-copy-words-upper-case"></a>

## Micro Focus：COPY 中不带引号的名字的大小写

**设定 NOFOLDCOPYNAME（默认）时，单词转换成大写；字面量按原样使用。** 结论：[sources.md](../dialects/compatibility/sources.md) 的 "FOLD-COPY-NAME"。

- `reference/micro-focus/` 中的 COPY 语句：
  - "always converted to upper case"：HP MPE/iX 5.0 的 COBOL for UNIX、Object COBOL 4.1、Net Express 3.0 至 5.1、Server Express 1.0 至 5.1、Mainframe Express 2.5 和 3.0、Studio Enterprise Edition 6.0、英文版 Enterprise Developer 2.1 和 Visual COBOL 7.0，以及 2.1 至 11.0 的日文版（Enterprise Developer 2.1 至 11.0、Visual COBOL 2.3 Update 2 至 11.0：常に大文字に変換される）。
  - "If NOFOLDCOPYNAME is set, ... converted to upper case"：英文版 Visual COBOL 11.0 和 12.0（`TpnkpPCPA~mDtzhrYBCfDQ`、`EQdIwdp45SJqz9zXHCnhnw`）。
- UNIX 的指南与此一致："text-name is always mapped to upper case"（HP MPE/iX 5.0 的 System Reference 第 1 卷 Operation）；text-name 转换成大写并加上引号，就相当于 external-file-name-literal（Server Express 4.0 SP2 的 `cycomp.htm` 6.6，该处建议使用小写的字面量）。
- FOLD-COPY-NAME 的页面从 Visual COBOL 9.0 起（英文版）说明了不设定时如何（页面见 [README.md](README.md) 中对缺失手册的检索）。到 8.0（hrcdrhcdir3g）为止，只说明该指令转换什么（单词和字面量）。
- 与之相反的只有这两本指南中检索顺序的例子（表 9-1 和 6-1），其中 `COPY f1` 查找 `f1.cbl`。它们用占位符表示文件，没有给出规则。
- 其他检索没有更多结果：用英文、日文和中文在 Bing 和 Yahoo! JAPAN 中查找 FOLDCOPYNAME 与 UNIX 上不带引号的名字（DuckDuckGo 要求验证码）。

<a id="mf-floating-items"></a>

## Micro Focus：算术和比较中的 COMP-1 与 COMP-2（T0413，2026-12-25）

没有任何页面说明 COMP-1 或 COMP-2 项目以哪些位进入 `ARITHMETIC"MF"` 的 40 位寄存器，也没有说明结果如何存回这样的项目。这是登记的点 `UAR001`（[unspecified-behaviour.md](../unspecified-behaviour.md)）：默认拒绝；`unguaranteed` 采用页面给出的寄存器，项目以其精确的二进制值进入，浮点接收项舍入到最近的数。

- **页面所说：**
  - HRLHLPDF603S005（Intermediate Results，ED 2.1；ED 2.3 Update 2 的 HRLHLPDF603 文字相同）：`ARITHMETIC"MF"` 下每个中间结果都在"40 位十进制的内部浮点寄存器"中；"浮点结果本质上不精确，各平台之间可能略有不同"。在 OSVS 和 VSC2 选项的限制中写道：表达式若"含有任何浮点操作数或任何使其以浮点求值的运算"，中间结果的截断全部停止。
  - HRLHLHCLANU941（ED 2.1）：系统具备时，COMP-1 和 COMP-2 是 IEEE 754 的 Single 和 Double Format，精确到 7 位和 16 位十进制数字。
  - HRLHLHPDF60S（ED 2.1）和 HRLHLHDPF60R（ED 2.3 Update 2）：浮点算术运算中 ROUNDED 短语只是说明性的；浮点运算的结果总是舍入。
  - HRCDRHCDIR8R（FP-ROUNDING）：ISO2002 以外的方言下，发送项为浮点时接收项被舍入；默认的 NOFP-ROUNDING 下，没有 ROUNDED 的定点接收项被截断。
  - HRCDRHCDIRBD（NATIVE-FLOATING-POINT）：所有浮点项目都用 IEEE。
  - HRLHLHCLANU038（ED 2.1）：一个或多个参数为 COMP-2 时，函数为 COMP-2。
- **未说明：** 二进制值有多少位进入寄存器（一个 COMP-2 可有数百位小数），以及 COMP-1 何时舍入到单精度。
- **查过但无答案：**
  - ED 2.1（英文）提到浮点的 76 个页面和 ED 2.3 Update 2（日文）的 76 个页面：各语句、内部函数、USAGE、VALUE，以及指令 COMP1、COMP2 和 ILEXPONENTIATION（托管 COBOL）；
  - Net Express 3.0 至 5.1、Mainframe Express 2.5 和 3.0、Server Express 4.0 SP2 的 lrpdf6，文字与 HRLHLPDF603S005 相同；
  - [semantic-rules.md](../execution/semantic-rules.md#micro-focus) 列出的旧手册。
- **`unguaranteed` 的选择：** 40 位寄存器而不是 IEEE 算术，因为这是页面为 `ARITHMETIC"MF"` 写明的寄存器。因此 COMP-2 中的 0.1 乘以 3，18 位显示为 0.299999999999999989，而 IEEE 乘法给出 0.30000000000000004。
- **另一种读法：** 关于浮点操作数的那句话位于 OSVS 和 VSC2 的限制之中，但并没有说只有它们才以浮点求值。单独读，"任何使其以浮点求值的运算"在 `ARITHMETIC"MF"` 下也可能成立，那样就是 IEEE 算术（上例为 0.30000000000000004）。页面两种读法都允许，这也是该点默认拒绝的理由之一。
- **`unguaranteed` 下仍拒绝：** 参数为 COMP-1 或 COMP-2 的函数，它是 COMP-2（HRLHLHCLANU038），寄存器给不出这种格式。
- **测试：** `floating_items_refused_by_default_uar001_hrlhlpdf603s005`、`floating_items_unguaranteed_uar001_hrlhlpdf603s005` 和 `floating_items_unguaranteed_limits_uar001_hrcdrhcdir8r_hrlhlhdpf60r_hrlhlhclanu038_hrcdrhcdir8c`（cobaltite-interp，`tests/micro_focus.rs`）；`run_refuses_floating_items_of_micro_focus_by_default_uar001_hrlhlpdf603s005`（cobaltite-cli，`tests/unspecified.rs`）；`tests/compile/floats-uar001-mf.cbl`（编译后与 run 相同）；`floating_items_unguaranteed_uar001_hrlhlpdf603s005`（cobaltite-java，`tests/micro_focus.rs`）；`nearest_for_micro_focus_hrlhlhdpf60r`（cobaltite-runtime）。

<a id="mf-bwzstar-currency-2026-12-25"></a>

## Micro Focus：NOBWZSTAR 与默认货币符号（2026-12-25）

NOBWZSTAR 拒绝图像中有 `*` 的项的 `BLANK WHEN ZERO`；没有 CURRENCY-SIGN 时货币符号只有 `$`（T0414，来自审查 T0409）。此前 NOBWZSTAR 下该子句被静默忽略，且所有方言都把 `\` 和 `¥` 当作货币符号。

- BWZSTAR 英文："If NOBWZSTAR is specified, a BLANK WHEN ZERO clause associated with a PIC * field is rejected"，阶段为语法检查（Object COBOL 4.1，Server Express 1.0、2.0、2.0.11 SP1 和 2.2 SP1 的 cyadir）。
- BWZSTAR 日文："NOBWZSTARを指定すると、PIC*フィールドに関連するBLANK WHEN ZERO句は使用できない"，默认 BWZSTAR，阶段 構文チェック（Enterprise Developer 2.1 至 11.0，含 2.3 Update 1 和 2，以及 Visual COBOL 2.3 Update 2 至 11.0 的 HRCDRHCDIR1L）。
- Server Express 4.0 SP2、5.0 和 5.1 日文版 cyadir 写作"無効になります"；按英文 "rejected" 理解，因为这个词分不清是错误还是不起作用。
- CURRENCY-SIGN：默认 `CURRENCY-SIGN"36"`（すなわち "$"），$SET 初期（Enterprise Developer 2.1 至 2.3 Update 2 和 Visual COBOL 2.3 Update 2 的 HRCDRHCDIR2B）。
- 其他方言仍取 `$`、`\` 和 `¥`（来自 2026-12-12 对 Fujitsu 和 Hitachi 的支持）：本任务没有查它们的页面。

<a id="mf-browser-search-t0424"></a>

## Micro Focus：用浏览器重新检索（T0424，2026-12-25）

近期"未找到"记录背后的检索，用真实浏览器重做了一遍。找到了四个以前的检索都没有发现的来源：AMC 的公开 FAQ、AMC 的兼容性白皮书、REUZE Developer 6.0d 的指令手册，以及（Pro\*COBOL 方面）一本更早的指南（[sql.md](sql.md#procobol-browser-search-t0424)）。NCHAR 转换表、括号与 `STRING` 的规则仍未找到。两条已有结论可能改变（见下），由 PM 决定。

- **方法**：Playwright 1.66.1，使用缓存的 Chromium 1255，无头模式。46 个查询，英文、日文和中文，带或不带 `site:`（amc.rocketsoftware.co.jp、docs.rocketsoftware.com、community.rocketsoftware.com、docs.oracle.com）。脚本、查询和结果：`reference/micro-focus/other-books/t0424/search/`。
- **搜索引擎**：Google、Brave 和 Mojeek 返回验证码。Bing 返回与查询无关的结果（日本艺人、Reddit）。DuckDuckGo（html 版）和显示 Google 索引的 Yahoo! JAPAN 回答了全部 46 个查询。DuckDuckGo 在第 93 个查询时也出现了验证码。没有尝试任何绕过验证码的办法。

**可能改变：只含 DBCS 字符的带引号字面量。** Cobaltite 依据 2.1 至 2.3 Update 2 日文版 HRLHLHEDBC01（s012，[national-dbcs.md](../dialects/compatibility/national-dbcs.md)），在 18 级及以下把这种字面量当作 `VALUE` 中的 NCHAR 字面量，从 3.0 起拒绝。一份更晚的厂商文档把旧的解释称为 Visual COBOL 已修正的缺陷。

- AMC 白皮书《Visual COBOL アプリケーション互換性ガイド》（2025-12-11 更新），6.1"COBOL コンパイラの改善・改修により顕在化された主な事象"第 2 项："2 バイト文字定数として扱うには「N」または「G」を引用符の前に指定する必要があります。しかし、あるバージョンまではこれらの記号を指定しなくとも引用符に囲まれる文字が全て 2 バイト文字であれば 2 バイト文字定数として扱われてしまう不具合があり、Visual COBOL で修正されました。"
- 其示例：`A-WK PIC X(08)` 时 `IF A-WK = "あいう"` 在 Visual COBOL 中为真（字面量用单字节空格填充），在旧产品中为假（用 DBCS 空格填充）。
- 它没有写出版本，也没有说是否设置了 `NCHAR`。日文安装会在 `cobol.dir` 中设置 `NCHAR"2"`（FAQ CB05002，见下）。
- 若采纳，则从 Visual COBOL（2.1 及以后）起带引号字面量是英数字；HRLHLHDBCS01S015 从 3.0 起也这样说。NCHAR 字面量的解释就只到 15 级（Net Express、Server Express）为止。

**可能改变：16 级以前的 DIALECT 列表。** 16 级以下拒绝 `DIALECT"MF"` 和 `"ANS85"`，理由是不知道有 13 至 15 级的指令手册（T0401；[那些列表的检索](#mf-directives-13-15)）。现在找到了一本。

- Micro Focus REUZE Developer 6.0d（2009），`microfocus.com/documentation/reuze/60d/`，仍可访问：`rhcdir0w.htm` 列出 288 个指令。`rhcdir2p.htm`（DIALECT）给出 ANS85、BS2000、BS2000-OFFLOAD、COBOL370、DOSVS、ENTCOBOL、ISO2002、MF、MVS、OS390、OSVS 和 VSC21 至 VSC24 这些值，列表在 `rhcdirb0.htm` 至 `rhcdirbc.htm`。
- Enterprise Developer 2.1 也有的 12 个列表（`HRCDRHCDIRB0` 至 `BC`，`B4` 除外）词语完全相同。DOSVS（`rhcdirb4.htm`）在 REUZE 中有，2.1 中没有。
- 该手册的级别不明确。其保留字表到 MF14 "Net Express 6.0 and Server Express 6.0"（`lhares01.htm`，已收录）。其 `MF` 页（`rhcdir4e.htm`）只列出 1 至 12 级，默认 `MF"12"`。
- 其 NCHAR 页（`rhcdir4j.htm`）与其他手册一样，只有关于 x"2020" 的那一句。没有 COPYPATH。
- 已保存：`reference/micro-focus/reuze-developer-6.0d/t0424/`。

**COPY 与 COBCPY。** 一条 Server Express FAQ 写明了 COBCPY 的检索顺序。这是给负责检索顺序的 T0419 的备注。

- AMC FAQ SX03005"UNIX マシン上の COPY 句を探索する順序を教えてください"：COBCPY "は、単純な COPY ファイル名が、指定されたライブラリ、またはデフォルトのライブラリで検出されなかった場合、検索対象ディレクトリをコンパイラに追加指定します"；COBCPY "は、修飾された COPY ファイル名を指定した場合は作用しません"。`COBCPY=/usr/group/sharedcopy:.:/usr/mydir/mcpy` 时按此顺序检索各目录，`.` 为当前目录。
- AMC FAQ NX03001 和 NX03003（Net Express）：IDE 和编译器用 COBCPY 查找不在项目中的复制文件。
- Micro Focus KB KM000037005"COPYPATH directive is not detected correctly if multiple paths…"（DuckDuckGo 找到）：portal.microfocus.com 现在跳转到登录页。Wayback 2025-02-10 的副本是脚本页面，渲染后没有正文。
- 顺带发现：REUZE 的 RDFPATH 页（`rhcdir5g.htm`）先在源文件夹（或 RDFPATH）中、再在 COBCPY 中查找存储库文件。

**再次未找到，结论不变。**

- `MOVE` 到 NCHAR 时 SBCS 到 DBCS 的转换表，以及 `NCHAR"1"` 的其他规则（上文"Micro Focus NCHAR：MOVE 的单字节到双字节对照表"一节）：13 个查询（q1）。新来源，均无转换表：
  - AMC FAQ VC02020："Visual COBOL のコンパイラ及びランタイムは様々な場面でマルチバイト文字に対して OS の機能で値チェック・変換を行っています"。
  - AMC FAQ CB05002 和 VC02020：日文安装会向 `$COBDIR/etc/cobol.dir` 写入 `CURRENCY-SIGN"92" NCHAR"2"`。这是安装时写入的值，不是指令的默认值。用该文件编译的程序货币符号是 `\`，而不是 HRCDRHCDIR2B 的 `$`（T0414）。
  - 上述白皮书中关于 NCHAR 与 `INSPECT`、`STRING`，以及 DBSPACE 下 `INITIALIZE` 的条目。
  - 第三方页面（Qiita、intronational.com、canon-its.co.jp、okwave），不算证据。
- 括号中的英数字项，以及 `STRING INTO` 数值项（[README.md](README.md#mf-syntax-rule-violations-t0412)）：10 个查询（q2）。只有已引用的页面（HRLHLHPDFC07、HRERRHSERR1D、SE40 `emsynt.htm`）和其他厂商。白皮书的已修正缺陷列表（6.1）和未定义情形（第 5 章）都不含这两种情况。
- AMC FAQ：全部 190 条按关键词（NCHAR、全角、PIC N、STRING、括弧、タブ、Pro\*COBOL、COBCPY、COPYPATH、DIALECT）读过。只有上面列出的条目相关。已保存：`reference/micro-focus/other-books/t0424/amc-faq/`。
- Studio Enterprise Edition 6.0 SP2 WS2 for Windows 2016 年 web help（`microfocus.com/documentation/studio-enterprise-edition/studioee60sp2ws2/…/HRCDRHCDIRCQ.html`，COPYPATH，DuckDuckGo 找到）：microfocus.com 现在返回 444（opentext.com/404）。Wayback Machine 只有其 `index.html`（2025-09-17）；`toc.html`、`HRCDRHCDIRCQ`、`HRCDRHCDIR0W`、`HRCDRHCDIR4E`、`HRCDRHCDIR2P`、`HRLHLHARES01` 和 `HHBUCHCOMP0D` 两种 URL 编码都返回 404。CDX 返回 503。
- docs.rocketsoftware.com `netexpress_ug_51wrappack1_html`：Net Express 5.1 WP1（12 级），其页面已收录。

## Micro Focus：逐张读 2.3、2.3 Update 1 和 2.3 Update 2 的图（T0433，2026-12-25）

2.3、2.3 Update 1 和 2.3 Update 2 日文语言参考的每张图都与规格对照过，没有家族需要加上这些版本。结论见 [diagrams.md](../dialects/compatibility-notes/diagrams.md#micro-focus-diagrams)。

- 文件夹：`reference/micro-focus/enterprise-developer-2.3-ja`、`enterprise-developer-2.3-u1-ja`、`enterprise-developer-2.3-u2-ja`、`visual-cobol-2.3-u2-ja`，与 `enterprise-developer-3.0-ja` 及更晚的文件夹对照。
- 按字节：文件夹中 `HRLHLH*` 或 `GUID-*` 页面显示的每张图，都与每个规格的图（其名称、`image:` 行和 `#` 行写明的 GIF）比较。ED23U2 和 VC23U2 中的每张语法图，要么与某个列出 2.3U2 的规格字节相同，要么在下面列出。
- 按页面：没有列出 2.3U2 的 100 个家族，其页面在 ED23U2 和 VC23U2 中不存在（65），或显示与 3.0 相同的字节（20），或是托管代码的表达式页面 GUID-CF8F85BD，其七张图与 2.3 相同（17）。2.3U1 和 2.3 也是如此，唯一的其他差异是英文页面 GUID-FF194F09。
- 人工阅读：`atamso01.gif` 到 `atamso12.gif`（HRLHLHDMSO01）、`atadgi01.gif` 到 `atadgi03.gif`（HRLHLHDDGI01）、`lrpdf605.gif` 和 `lrpdf607.gif`（HRLHLHDPF608）、`lrpdf307.gif` 和 `lrpdf308.gif`（2.1 到 2.3U1 的 HRLHLHPDF402）。每张图在所有含它的 2.x 文件夹中字节相同。
- 不是语法：`lrclan02.gif`、`lrclan06.gif`、`lrclan07.gif`、`lrclan10.gif` 到 `lrclan12.gif`（插图；其 11.0 的图在列表中为 `not-syntax`）、`lrpdfc01.gif`（流程图）、`lrfrnt01.gif`（记法页面）、`lhglos01.gif`（勾号）、新功能页面上的一张截图，以及 2.3 文件夹中其他书的 JPEG 和 `HCOMTHESQL*` 图。
- ED23 和 ED23U1 英文页面 GUID-FF194F09 上 4.0 的 `PERFORM` 图：各文件夹的 `sources.tsv` 给出 URL；ED23 只提供 GUID-4FAFD785。

<a id="mf-dialect-before-16"></a>

## Micro Focus：级别 16 之前的 DIALECT"MF" 和 "ANS85"（T0420，2026-12-25）

级别 16 以下，`DIALECT"MF"` 和 `DIALECT"ANS85"` 按各产品联机帮助中的列表处理。这回答了上面 T0424 的“可能变化”一段和[级别 13 到 15 列表的检索](#mf-directives-13-15)。列表：`directive-sets/MF.toml` 中的 `[[list]]`。测试：`micro_focus_dialects_before_16_rhcdirb7_rhcdirb0`（cobaltite-rules）和 `dialect_mf_and_ans85_before_level_16_rhcdirb7_rhcdirb0`（cobaltite-interp）。

| 级别和产品 | 手册 | 方言的效果 |
| --- | --- | --- |
| 13 到 15、单独给出的级别 12、Net Express 5.1 | Server Express 5.1、5.1 WrapPack 2、Net Express 5.1 WrapPack 1、REUZE Developer 6.0d 的 rhcdirb7（MF）和 rhcdirb0（ANS85） | 与 Enterprise Developer 2.1 的列表（HRCDRHCDIRB7、B0）逐字相同 |
| 12：Net Express 4.0 和 5.0，Server Express 4.0 SP1、4.0 SP2 和 5.0 | Server Express 4.0、4.0 SP2、5.0 和 Net Express 5.0 的 rhcdirb7、rhcdirb0 | 相同列表，多 `NOAMODE`，没有 `COMP5-BYTE-ORDER"NATIVE"`（MF）和 `DPC-IN-SUBSCRIPT`（ANS85） |
| 11：Server Express 2.0 和 2.2 | Server Express 2.0 和 2.2 SP1 的 cyadir | MF 不改变任何行为（`NOAPOST` 即列表中也有的 `QUOTE`；`MF"11"` 见下）；ANS85 因 `CURRENT-DATE"MMDDYYYY"` 被拒绝 |
| 11：Net Express 3.0 和 3.1 | 这里没有 | 拒绝 |
| 10 及以下 | Object COBOL 4.1 的 cyadir 没有 `DIALECT` | 拒绝 |

证据：

- 级别 12 的帮助（amc `SE40`、`SE40SP2`、`SE50`、`SE51`）：`rhcdir4e` 列出级别 1 到 12，默认 `MF"12"`；`rhcdir2p` 给出默认 `DIALECT"MF"`。
- Server Express 5.1 带来了 `COMP5-BYTE-ORDER`（`rhcdircd`，默认 `NATIVE`）和 `DPC-IN-SUBSCRIPT`（`rhcdircg`）。它们在 5.1 的列表中，不在 4.0 到 5.0 的列表中。
- 级别 13 到 15 没有自己的手册。级别 12（5.1）、级别 16（2.1）和 REUZE Developer 6.0d（其保留字到 MF14）的列表相同，因此采用它。
- 级别 11 的 cyadir（Server Express 2.0.11 SP1 和 2.2 SP1）：MF 有 66 项，其中有 `MF"11"`、`NOAPOST`、`SEG`、`NOCOMP`、`TERMPAGE`、`NATIVE"ASCII"` 和 `SIGN"ASCII"`；ANS85 有 77 项，其中有 `CURRENT-DATE"MMDDYYYY"` 和 `NODBCSOSSI`。Server Express 2.0 另在两个列表中有 `NOAMODE`，在 ANS85 中有 `NESTCALL`。
- 该列表中的 `MF"11"` 与同一本书的 `MF` 页面矛盾：默认值是 `MF"10"`，`MF"11"` 增加 Early Release 语法的保留字，并且 "It is not possible to set MF"11" unless EARLY-RELEASE has already been set"，而列表并不设定 `EARLY-RELEASE`。没有页面说明编译器遵循哪一个。对这里的程序没有区别：
  - 无论有没有该指令，Cobaltite 都按级别 11 的保留字读取这些产品；
  - `MF"11"` 设定的 `DBCS"3"` 和 `DBSPACE` 也在列表中。
- Server Express 4.0 SP2、5.0 和 5.1 的日文 cyadir 重复了 2.2 SP1 的表。其中 `MF` 的页面止于级别 11，默认 `MF"10"`，与同一产品级别 12 的帮助相矛盾，因此不采用。
- Server Express 5.0 的英文帮助（Wayback 副本）和 Net Express 5.0 WrapPack 3 的 MF 还有 `NOIBMCOMP5`；amc 上 Server Express 5.0 的帮助和 `nx50` 的 Wayback 副本没有。四个页面都写着 "Copyright (C) 2006"，都没有说明是哪次更新加入的。代码按 amc 的帮助和 `nx50` 处理。若有页面给出加入的时间，这一点可能改变。
- 级别 12 页面上的 `PERFORM-TYPE`（`rhcdir53`）和 `RECMODE`（`rhcdir5h`）：
  - `PERFORM-TYPE`：MF、RM、COB370、ENTCOBOL、OSVS 和 VSC2；
  - `RECMODE`：F、V、OSVS、VSC21、VSC22、COB370、ENTCOBOL、MVS、OS390、VSC23 和 VSC24；
  - 到级别 11 为止的 cyadir（Object COBOL 4.1、Server Express 2.0、2.0.11 SP1 和 2.2 SP1）的 RECMODE 页面以 F、V、OSVS 为参数，并在 Comments 中说明了 VSC23："Fixed or variable length depending on the file's record definitions. If all record definitions for the file are the same length, and are fixed length and/or the FD entry has a RECORD CONTAINS x CHARACTERS clause, the file is fixed length record format." `RECMODE"VSC23"` 在那里被接受；
  - 其 PERFORM-TYPE 页面只说明 MF、OSVS 和 RM。Server Express 2.0 和 2.2 SP1 的 DIALECT 表设定 `PERFORM-TYPE"VSC2"` 和 `"COB370"`，但这些手册没有页面说明它们，因此单独给出时被拒绝；
  - 其他取值到级别 11 为止被拒绝（测试 `recmode_cob370_up_to_2_3_hrcdrhcdir5h`、`perform_type_cob370_up_to_4_0_hrcdrhcdir53`）。
- 保存于：`reference/micro-focus/other-books/t0420/`（44 页）。

检索无果（2026-12-25）：

- Wayback，`rhcdirb7.htm`：`sx40sp2`、`nx40`、`sx51` 和 `nx51ws01` 到 `nx51ws04` 为 404。`nx51`、`nx51ws05`、`sx51ws01`、`nx60`、`nx60sp1` 和 `sx60` 出错或超时。CDX 前缀查询回答 "Temporarily Offline"。
- Net Express 3.0 和 3.1 的指令手册，以及级别 1 到 9 的指令手册，这里和上述镜像都没有。
- amc `support/manuals.asp`（2026-12-25 获取）：按标题看，Net Express 3.0 J 的 20 个 PDF（`NE/books/<name>.pdf`）和 4.0 J 的 16 个（`NE40/books/bk??.pdf`）中没有编译器指令手册。猜测的文件名（`NE/books/Compiler_Directives.pdf`、`Compiler_Directives_Reference.pdf`、`Directives.pdf`、`cyadir.pdf`）返回 404。
- T0435 的浏览器检索（[其记录](README.md#browser-search-t0435)：Yahoo! JAPAN，英文、日文和中文，Google 和 DuckDuckGo 被验证码阻挡，Bing 结果无关；Wayback Machine、archive.org、docs.rocketsoftware.com）没有找到级别 2 到 9 的手册，Net Express 3.0 也只找到语言参考和 Additional Topics。因此 Net Express 3.0、3.1 和级别 1 到 9 仍被拒绝。
- 级别 12 到 15 的列表本身是直接在镜像上找到的，没有用浏览器。

## Micro Focus：逐张读 2.1、2.2、2.2 Update 1 和 2.2 Update 2 的图（T0434，2026-12-25）

2.1 至 2.2 Update 2 日文语言参考的每张图都已与规格对照，并向网站查询了不列出 2.1 至 2.3 Update 2 中某版本的每个家族的页面。有三个家族改变，新增一个；结论见 [diagrams.md](../dialects/compatibility-notes/diagrams.md#micro-focus-diagrams)。

- 文件夹：`reference/micro-focus/enterprise-developer-2.1-ja`、`-2.2-ja`、`-2.2-u1-ja`、`-2.2-u2-ja`，与 `enterprise-developer-3.0-ja` 及更新的文件夹对照，使用 T0433 的脚本（按字节、按页面）。
- 按字节：这些文件夹中页面显示的每张图，其字节都属于列出该版本的规格，或者是下面列出的图之一。
- 逐页查询：对每个不列出该版本的家族，查询其页面 `https://www.amc.rocketsoftware.co.jp/manuals/<ED21|ED22|ED22U1|ED22U2|ED23|ED23U1>/html/<page>.html` 和 `<ED23U2|VC23U2|ED30>/Eclipse/`：2.1 至 2.2 Update 2 共 224 页，2.3 至 2.3 Update 2 共 168 页。除 GUID-A20DC585（PERFORM 的 JVM 页面；2.2 至 2.3 Update 2、3.0，以及文件夹中已有该页但缺图的 2.1）、HRLHLHPDF60F（2.1 至 2.3 Update 2）和仅 ED23 中的 GUID-C8E7DF38、GUID-55B785D7（ATTACH、DETACH）外，都返回 404。
- GUID-F6C97724-…-low.png：ED21、ED22、ED22U1、ED22U2、ED23U1、ED23U2/Eclipse、VC23U2/Eclipse 和 ED30/Eclipse 提供的字节与 4.0 相同；ED23 在 `html` 和 `html2` 下返回 404，VC23 在 `html`、`html2` 和 `Eclipse` 下返回 404。
- 补下载的缺失图片：ED21 至 ED22U2 的 `atarmf01.gif` 至 `atarmf08.gif`（HRLHLHDRMF01）和 `HRLHLHDRMF03IMG-low.gif`（HRLHLHDRMF01U906），四者字节相同；ED22U2 英文页面 GUID-FF194F09 的图。文件及其 URL 见 [reference/README.md](../../../reference/README.md) 中 T0434 一行。
- 目视阅读：`HRLHLHPDF603IMG` 和 `HRLHLHPDF625IMG`（HRLHLHDPF602）、`atarmf01.gif` 至 `atarmf08.gif`、`HRLHLHDRMF03IMG`、ED22U2 的 GUID-C3B69CFA 和 GUID-D82F2E72。各规格都有一行 `#` 写明所见。
- 不是语法：`a_left.gif` 和 `a_right.gif`（导航，2.1 和 2.2）、其他书籍页面的图（DB2、OpenESQL Assistant、2.1 新增的功能、SQL 选项），以及 T0433 列出的图。

## Micro Focus：逐张读 Net Express 3.0 J 的图（T0438，2026-12-25）

Net Express 3.0 J《语言参考》正文的每张语法图都已对照 3.0 的规格逐张目视读过：3.0 中的 589 个族里，303 个画的是相同语法，22 个画的是不同语法，264 个没有图。按族列出页码和说明的表是 [mf-ne30-ja-reading.tsv](../../../crates/cobaltite-parser/tests/diagrams/mf-ne30-ja-reading.tsv)；测试 `diagrams_of_micro_focus_levels_11_and_12_by_the_readings` 读取这张表（[级别 11 和 12 的书](../dialects/compatibility-notes/diagrams.md#级别-11-和-12-的书)）。

- 书：`reference/micro-focus/net-express-3.0-ja/Language_Reference.pdf`，678 页；图是上下颠倒存储的位图，大小是 GIF 的 5.549 倍，翻转、缩放后与 3.0 的图叠合或并排比较。
- 不同：多为 `@2.1-2.3` 文件的语法，或规格 `#` 行所指的较早日文图（无 RECURSIVE、无部分字 REPLACING、按 cd-name 限定、较早的 USAGE、REPOSITORY、INITIALIZE、INVOKE 和 SET 图）；每行写明差别。
- 没有图：144 个 GUID 族（JVM、.NET 和后来的功能），以及报表编写器、XML、线程、函数定义、DBCS 等页；书的正文里没有 `FUNCTION-ID`、`XML PARSE` 或 `EXIT FUNCTION`。
- 没有 3.0 族的图：引用修改（p.65）、`USAGE OBJECT REFERENCE`（p.519）、`>>EVALUATE`（p.537）、`>>REPOSITORY UPDATE`（p.539）和 lrpdf607（p.271），HRLHLHPDF607IMG 从 5.0 起才列出它。
- 未逐对比较：附录 A（第 550 到 617 页，通用格式）；看过的行与正文重复。

## Micro Focus：级别 12 之前的 USAGE NATIONAL

子句 `USAGE NATIONAL` 从级别 12 起接受。级别 10 和 11 的书只在函数中提到这种用法：

- Object COBOL 4.1、Net Express 3.0 和 3.1、Server Express 1.0、2.0、2.0.11 SP1 和 2.2 SP1 的 lrpdf7（内部函数）："National functions have an implicit usage of NATIONAL"，`NATIONAL-OF` 返回其参数的 "Usage national representation"。
- 同样这些书的 lrpdf3 和 lrpdf4（数据部）：`USAGE` 子句没有 `NATIONAL`。最早有它的是 Net Express 4.0 的 lrpdf4。

<a id="mf-later-syntax-levels-11-12"></a>

## Micro Focus：级别 11 和 12 上的后来语法

级别 11 和 12 的哪个产品最先有某种形式，由各产品的《语言参考》决定。没有书能确定的，仍然接受。

检索范围：Net Express 3.0、3.1、4.0、5.0、5.1 WrapPack 1 以及 Server Express 2.0、2.0.11 SP1、2.2、4.0 SP1、4.0 SP2、5.0、5.1 WrapPack 2 的《语言参考》的正文和图，英文和日文，以 `reference/micro-focus` 中已有的为限。

| 形式 | 所见 | 结果 |
| --- | --- | --- |
| `VALUE ... FROM` | `VALUE` 的格式 4，lrpdf420，从 Net Express 4.0 起；Server Express 2.2 的 lrpdf4 有格式 1 到 3 | 从级别 12 起 |
| 带 `AS NESTED` 或原型的 `CALL`，以及作为参数的表达式 | lrpdf829，从 Net Express 4.0 起；级别 11 的 lrpdf8 只有格式 1 | 从级别 12 起 |
| `INVOKE` 中的 `OMITTED` 和表达式 | Net Express 4.0 J 的 lrpdf922（第 452 页）和 Server Express 4.0 SP1 的 lhpdf922；Net Express 3.0 J（第 521 页）和 Server Express 2.0.11 SP1 的 lrpdf922 没有 | 从级别 12 起 |
| `INHERITS` 后的多个类 | Net Express 4.0 的 lrpdfx；Net Express 3.0 和 3.1 的 lrpdfx 以及 Server Express 2.2 的 lrooxt01 只有一个类 | 从级别 12 起 |
| 作为下标的算术表达式 | Server Express 4.0 SP1 的 lhclan24；Net Express 3.0、3.1、4.0 和 Server Express 2.2 的 lrclan24 没有 | 从 Server Express 4.0 SP1 起 |
| `XML PARSE` 的 `ENCODING`、`RETURNING NATIONAL`、`VALIDATING` | 图中没有（lhpdfc48，级别 12 所有带 GIF 的书字节相同），级别 12 的正文中也没有（lhpdfc0f）。`RETURNING NATIONAL` 最早见于 Studio Enterprise Edition 6.0（级别 14）的 HRLHLHCLANU020。2.0 的 "Upgrading to Visual COBOL"（第 5 页）把 `ENCODING` 和 `VALIDATING` 列为 `MFLEVEL"16"` 新增的字 | `RETURNING NATIONAL` 从级别 14 起，其余从级别 16 起 |
| 级别 78 中的 `SIZE OF`、数值的 `LENGTH OF`、括号、`EXCLUSIVE OR`、`NOT` | 图中没有（lhpdf310、lhpdf416，从 Server Express 2.2 到 Net Express 5.1 相同），正文中也没有："No parentheses can be used"（Object COBOL 4.1 的 lrpdf4，Net Express 5.0 和 5.1 的 lhpdf40r），2.1 到 4.0 的 HRLHLHPDF40R 同样如此；最早见于 5.0 的 HRLHLHPDF40R 和 GUID-B76959B4 | 从 5.0（级别 20）起 |
| 级别 78 中字母数字字面量的 `LENGTH OF` | "The LENGTH OF special register may be followed by an alphanumeric literal when using the Micro Focus dialect"，以及 "It can also be used to set the value of a level 78 item"：Object COBOL 4.1、Net Express 3.0 到 4.0、Server Express 1.0 到 4.0 的 lrclan，直到 Net Express 6.0 的 lhclan，2.1 到 2.2 Update 2 的 HRLHLHCLANU020 | 每个级别 |

Net Express 3.0 和 3.1、Server Express 2.0 和 2.2 的术语表（lrglos）写道 "A subclass inherits from one or more superclasses"，而这些书中 `CLASS-ID` 的语法在 `INHERITS` 后只有一个类。以语法为准。

此外还在示例和变更列表中查找了级别 78 的后来形式：`reference/micro-focus` 中 2.1 到 4.0 的所有页面（Enterprise Developer 和 Visual COBOL，英文和日文），以及 10.0（自 Net Express 起）和 12.0（自 Server Express 起）的 Cumulative Changes。示例中的值是字面量、`NEXT` 或 `START`，没有一处使用这些形式；变更列表只提到 11.0 的指令 `LEVEL78-PREC`。

未能确定：

- 没有 `PROCESSING PROCEDURE` 的 `XML PARSE`：级别 12 的每张图都要求这个短语，后来的图不要求。正文没有说明缺少它时编译器怎样处理。
- 级别 12 上不带 `AS` 的 `CALL` 中的表达式：格式 1（lhpdf810）没有，格式 2（lhpdf829）有。书中没有说明不带 `AS` 的调用怎样与格式 2 区分。
- Net Express 4.0 J 的图中没有、而同一级别的 Server Express 4.0 SP1 的图中有的形式：`ACCEPT` 和 `DISPLAY` 中不带 `POSITION` 的 `COLUMN`、`WAIT ... RETURNING` 指针、指针运算中的 `SET ADDRESS OF`、行顺序文件的 `RECORD DELIMITER`、`ACCEPT` 中不带字面量的 `PROMPT`、带字面量的 `METHOD-ID ... AS`。Net Express 4.0 的 lrpdf8 正文提到 `POSITION`；其余各项，正文没有说明是否缺少。

<a id="dbspace-level-88"></a>

## Micro Focus：跨越后面的 $SET DBSPACE 的 88 级（T0403，2026-12-25）

没有页面说明 DBCS 数据项的 88 级的值，是按其条目处的 DBSPACE 编译，还是按使用它的语句处的 DBSPACE 编译。这是 `UNC019` 点：默认拒绝；`unguaranteed` 取语句处的 DBCS 空格，并给出警告。

- HHBUCHCOMP08（Enterprise Developer 2.3；Visual COBOL 8.0 和 11.0，文字相同）：第一个以外的 $SET 中的指令，对该 $SET 之后编译的部分有效。没有说明 88 级的值在哪里编译。
- DBSPACE：2.1 到 2.3 的 HRCDRHCDIR2J（“$SET: 任意”）和 Visual COBOL 5.0 的（amc，VC50/VS2019），Object COBOL 4.1、Server Express 2.2 SP1 和 4.0 SP2 的 cyadir（“$SET: Any”）：作为 DBCS 表意常量的 SPACE 在 DBSPACE 下是系统的 DBCS 空格，在 NODBSPACE 下是 x"2020"。没有关于条件名的内容。
- 条件名：Enterprise Developer 2.3 和 11.0 日文版的 HRLHLHPDF60I（条件名条件）按关系条件的规则比较；HRLHLHPDF40R（VALUE 子句，格式 2）使条件名的性质与条件变量相同。都没有说明值在何时编译。
- DBCS：HRLHLHDBCS0X（VALUE (DBCS)，10.0 和 11.0 日文版，2.1 英文版）只规定字面量的类；Visual COBOL 2.3 日文版的 HRLHLHEDBC01 说 NCHAR 的 SPACE 受 DBSPACE 影响。
- 网络：DuckDuckGo 英文（`DBSPACE "level 88" "$SET" Micro Focus`，无结果）和日文（`DBSPACE 条件名 $SET Micro Focus COBOL`）：Server Express 4.0 和 Visual COBOL 5.0 的 HRCDRHCDIR2J，以及一篇 $SET 教程（intronational.com），都没有涉及这种情况。通过 Playwright（无头 Chromium，2026-12-25）在 Bing 上用英文和日文查了 8 次（`DBSPACE "level 88" "$SET" Micro Focus COBOL`、`Micro Focus COBOL DBSPACE condition-name level 88`、`DBSPACE 条件名 $SET Micro Focus COBOL`、`DBSPACE NODBSPACE レベル88 SPACE 2バイト空白` 等）：没有结果，或只有无关结果（Microsoft 账户、关于“Micro”的 Wikipedia、股价、旅游），没有一条与 COBOL 有关，因此没有可打开的。Google：出现验证码，未使用。
- 测试：cobaltite-interp 的 micro_focus_dbcs.rs 中的 `dbspace_later_set_level_88_hhbuchcomp08`。

## Micro Focus：逐张读 Net Express 4.0 J 语言参考的图（T0440，2026-12-25）

Net Express 4.0 J 语言参考正文中的每张语法图都已与 4.0 规格对照：678 个家族中，画法相同的 334 个，不同的 47 个，没有画出的 297 个。各行见 [mf-ne40-ja-reading.tsv](../../../crates/cobaltite-parser/tests/diagrams/mf-ne40-ja-reading.tsv)；由测试 `diagrams_of_micro_focus_levels_11_and_12_by_the_readings` 读取。

- 来源：`reference/micro-focus/net-express-4.0-ja/bklr.pdf`（741 页，2002 年），第 1 至 600 页。附录 A（第 601 至 656 页）重复一般格式；看过的页与正文一致。
- 方法：图是高 1 像素的光栅条。将其合成带状区域后渲染，与各规格并排目视阅读；可提取的文本用于标题和关键字搜索。有些格式是排版文字，看不出下划线。
- 没有的：本书没有报表编写器、调试、分段、DBCS、XML 语法扩展以及各方言（RM/COBOL、Microsoft、Data General、Siemens、ACUCOBOL-GT）的章节，也没有托管（JVM、.NET）语法。INSPECT 没有 TRAILING 格式（只有格式 1 至 4，第 446 页）。附录 A 中报表编写器和调试的格式处只有一个损坏图片的占位符。
- 不同之处，例如：DISPLAY 格式 2 和 3 没有 POSITION；ACCEPT 没有 DATE-AND-TIME、DAY-AND-TIME 和 POSITION；CHAIN 没有 ON EXCEPTION 和 ON OVERFLOW；CALL 和下标不接受算术表达式；SET 指针运算没有 ADDRESS OF；WAIT 只返回到标识符；XML PARSE 没有 ENCODING、RETURNING NATIONAL 和 VALIDATING；OO 章的类定义（17.2，第 566 页）在 CLASS-ID 后没有 AS、FINAL 和 USING。
- 早于规格的：DEFINED 条件、>>IF 指令和 >>EVALUATE TRUE 的画法与规格相同，而规格从 5.0 开始。带值的 >>EVALUATE 也有，形状略有不同。过程指针比较和常量表达式也有，但形式不同。
- 图中的笔误都已记录。拼错的关键字算作相同（ROLLBLACK；WRITE 中把 FROM 写成 FORM）；错误的操作数或选项算作不同（字类条件中 ALPHABETIC-LOWER 出现两次；SEARCH ALL 中把 condition-name-1 写成 condition-1；SET … ENTRY 后把 literal-1 写成 integer-1）。
- 没有家族的格式：DATE-TO-YYYYMMDD、DAY-TO-YYYYDDD 和 YEAR-TO-YYYY（排版文字，第 343 至 372 页）以及 >>REPOSITORY UPDATE（第 588 页）。

## Micro Focus：按字节比较 Server Express 4.0 SP1 的语法图

Server Express 4.0 SP1（级别 12）英文《语言参考》画的是最早规格（2.1 到 4.0）的语法：449 张图中，399 张相同，12 张不同，38 张没有对应规格。各行见 [mf-sx40sp1-reading.tsv](../../../crates/cobaltite-parser/tests/diagrams/mf-sx40sp1-reading.tsv)；由测试 `diagrams_of_micro_focus_levels_11_and_12_by_the_readings` 读取，因为没有规格写入这个版本：规格的版本从 2.1 开始。

- 来源：`reference/micro-focus/server-express-4.0-sp1`（449 个 GIF）和 `server-express-4.0-sp1-ja`（432 个 GIF）。
- 方法：308 张与某个规格所依据的图字节相同，9 张黑色像素相同；其余 94 张有规格的图，以及 308 张中只有英文 2.1 才有的 19 张，都与同一本书的日文图并排目视读过。
- 语法不同：SPECIAL-NAMES 的 `WITH PICTURE SYMBOL`（lhpdf204），2.1 到 3.0 的规格没有；文件描述中的 `THREAD-LOCAL`（lhpdf301）；行顺序文件的 `SHARING` 没有 `READ ONLY`（lhpdf207），但该书正文（lhcpro、lhpdfa07）有；`WHEN SET TO FALSE` 没有 `IS`（lhpdf309）；过程指针的比较（lhpdf607）。
- 只有方框不同：lhpdf903 和 lhpdfb10 在 MF 之外还标 ISO2002。
- 没有 .NET 和 JVM 写法：lhpdf111、114、116、216、413。
- 没有规格：图标、插图、三张较旧的图（lhpdf307、603、916）、两张没有 .NET 和 JVM 写法的语法图（lhpdfx04、x09），以及下面的编译器指令图。

## Micro Focus：按字节比较 Object COBOL 4.1 的语法图

UNIX 版 Object COBOL 4.1（级别 10）的《语言参考》画的是最早规格的语法，或者更少：`reference/` 中的 268 张图里，164 张相同，18 张比规格少，2 张的差别与 Server Express 4.0 SP1 相同，84 张没有对应规格。除了类（这本书也要用专门的指令打开），没有一张图画出语法在级别 10 会标记的写法。各行见 [oc41-picture-reading.tsv](../../../tools/mf-manuals/oc41-picture-reading.tsv)。

- 来源：`reference/micro-focus/object-cobol-4.1`。各章的图大多缺失；语法汇总（lrasyn）重复了这些图，但它自己也缺 92 张，所以这本书只比较了一部分。
- 比规格少：SELECT 和 OPEN 没有共享短语；过程部标题没有 RETURNING；INITIALIZE 没有 FILLER、VALUE 和 DEFAULT；INVOKE 没有 OMITTED 和算术表达式；下标没有算术表达式；REPLACE 没有 LEADING 和 TRAILING；CLASS-ID 没有 AS、FINAL 和 USING；EXTERNAL 没有 AS。
- 只有这里有：标识符可以用 cd-name 限定（lrasynbb）。
- 类：`MF-OO` 指令默认关闭（cyadir），这与语法从级别 11 起接受类一致。
- 编译器指令：`lrcomp` 中没有 `>>IF` 和 `>>EVALUATE`。

<a id="mf-conditional-compilation-before-5"></a>

## Micro Focus：Enterprise Developer 5.0 之前的手册中的 >>IF 和 >>EVALUATE

级别 11 和 12 中较旧的手册写有 `>>IF`、`>>ELSE`、`>>END-IF`、`>>EVALUATE`、`>>WHEN`、`>>END-EVALUATE` 和 `>>REPOSITORY UPDATE`；较新的手册没有，直到 Enterprise Developer 5.0。Cobaltite 遵循这些手册：严格模式在级别 11 和 12 接受这些指令，在低于 20 的其他级别以及 Net Express 5.0 和 Server Express 5.0（`MF:NE-5.0`、`MF:SX-5.0`）报告它们。`MF:NE-5.1` 与 `MF:LEVEL-12` 是同一个版本，虽然其手册没有这些指令，也接受。

- 有：Net Express 3.0、3.1、4.0，Server Express 1.0、2.0、2.0.11 SP1、2.2、2.2 SP1、4.0，日文的 4.0 SP1 和 4.0 SP2，以及 Mainframe Express 2.5 SP1 和 3.0 的 `lrcomp`；英文 Server Express 4.0 SP1 的 lhcomp04、lhcomp09 和 lhcomp0b；Net Express 4.0 J 语言参考第 583 到 588 页。"The IF directive provides for 1 or 2-way conditional compilation"（Net Express 3.0）。
- 没有：Object COBOL 4.1、4.1.20、4.1.40 的 `lrcomp`；`reference/` 中 Server Express 4.0 SP2 的英文页面；Net Express 5.0 和 5.1、Server Express 5.0 和 5.1、REUZE Developer 6.0d；Enterprise Developer 2.1 到 4.0。
- `>>DEFINE`：这些手册都没有。正文只提到 "constants that are equated to a fixed-point numeric literal"（lhcomp06）。
- Cumulative Changes 12.0 第 57 页把条件编译列为 5.0 的新功能。

## Micro Focus：重读没有点的指令拒绝（T0496，2026-12-25）

八个指令中有七个在拒绝所需之处没有说明，成为点 `UDI061` 到 `UDI068`；SYMBSTART 由其自己的页面规定，予以接受。只完整重读了 `reference/` 中的手册；不需要网络检索，因为每个页面都写明了参数，空白就在文字本身。

- PERFORM-TYPE"MVS"（`UDI061`）：Enterprise Developer 2.1 至 11.0 和 Visual COBOL 2.3 Update 2 至 11.0 的 HRCDRHCDIR53、Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir、REUZE Developer 6.0d 的 rhcdir53、Mainframe Express 2.5 SP1 和 3.0 的 lrpdfb：都没有 MVS。`reference/micro-focus` 中所有 `PERFORM-TYPE"MVS"`（27 处）都在 DIALECT"MVS" 所设指令的页面上（HRCDRHCDIRB8、rhcdirb8）。
- 不带数的 DBCS（`UDI062`）：各版本的 HRCDRHCDIR2I、Object COBOL 4.1 和 Server Express 2.2 SP1 的 cyadir：语法有单独的 DBCS，参数 "must be 1, 2 or 3"，没有单独 DBCS 的默认级别。
- OOCTRL(-F) 和 (+G)（`UDI063`、`UDI064`）：Visual COBOL 11.0 的 HRCDRHCDIR4U、Object COBOL 4.1 的 lrooxt、Server Express 2.0 的 cyadir（其余见 [oo-micro-focus.md](../dialects/compatibility/oo-micro-focus.md#ooctrl)）。
- DBSPACE"MIXED" 之后的 DBSPACE（`UDI065`）：11.0 的 HRCDRHCDIR2J 写明 DBSPACE 和 NODBSPACE 是关闭 MIXED 的形式，也列出设置 DBSPACE 的指令，但没有说这样的指令对 MIXED 有何作用。
- PREPROCESS(PREXML) 的选项（`UDI066`）：WARN 和 O(file) 只出现在示例中（BKDIDIXMLEIDBC、BKDIDIXMLES007；Server Express 4.0 SP2 的 dixmle）；BKDIDIXMLOS002、HRLHLHXMLS16、Net Express 5.0 和 Server Express 5.0 的 lhxmls16，以及 Server Express 4.0 SP2 的 dixmls、gsxmlr 和 gsxmlt 给出的 `p(prexml) endp` 都不带选项。
- NUMPROC（`UDI067`）：Enterprise Developer 和 Visual COBOL 5.0 至 11.0 的 GUID-BF6AE898，各版文字相同，Visual COBOL 12.0 的英文页面（99GnnfNtS7J6WGS6sbxJ5w）也相同；3.0 和 4.0 没有 NUMPROC 的页面。都只说对无效数据与 AS/400 和 NEC ACOS "部分兼容"，没有说是哪一部分。
- SIGN-FIXUP（`UDI068`）：各版本的 HRCDRHCDIR98：NUMPROC(NOPFD) 的 "限定的模拟"，"不是完整的模拟"，没有列出模拟了什么。
- SYMBSTART（接受）：各版本的 HRCDRHCDIR6W 和 Object COBOL 4.1 的 cyadir 把参数定义为 "the number to be used"，从它开始数位置；"1" 和 "0" 是建议（ANSI、旧产品），不是唯一的值。
- ALPHASTART（接受，T0507）：措辞相同，"the number to be used"，见于各版本的 HRCDRHCDIR15、Object COBOL 4.1 和 Server Express 4.0 SP2 的 cyadir（日文："何番目からカウントするかを指定します"），以及 HP MPE/iX 5.0 版 COBOL for UNIX 的 system-reference-2-31。
  - HRLHLHPDF205（Enterprise Developer 2.1 英文版、日文页面、HP MPE/iX 5.0 的 language-reference-28）：其指令列表说 ALPHASTART "determines whether valid numeric literals used in the ALPHABET clause can begin with 0 or with 1"，与 SYMBSTART 的概述相同。它举出的是指令页面的两个值，并不拒绝其他值；定义参数的是指令页面。
  - 同一页面："The lowest valid values for numeric literals in the ALPHABET clause are sensitive to the ALPHASTART Compiler directive"；`CLASS` 子句编号的规则（"one (1) through the maximum number of characters"）没有这样的句子，HRCDRHCDIR15 也只说 ALPHABET 子句。所以 `CLASS` 的编号从 1 开始数；T0507 之前 Cobaltite 也按 ALPHASTART 数它们。
- "window1" 的 AUTOCLOSE：Visual COBOL 11.0 的 BKUIUIWNSYS004 说 `EXIT PROGRAM` 结束窗口子系统，下一条窗口语句再次将其初始化，并重新显示背景屏幕及其内容：有说明，所以和以前一样是 Cobaltite 的限制（`UDI060` 已退役）；只改正了拒绝的文字。

<a id="mf-dialect-rm-bs2000"></a>

## Micro Focus：DIALECT"RM" 与 DIALECT"BS2000"（T0592，2026-12-26）

两个方言都有完整的指令列表，其页面也说明了它们改变的大部分行为。BS2000 被其列表中 Cobaltite 拒绝的指令挡住，还取决于与其他方言共用的三项拒绝（`NOANS85`、`ISO2002`、`FLAG"BS2000"` 加 `FLAGAS"S"`），以及 BS2000 的运行时附加组件，而这里没有任何手册描述它。RM 的列表从 2.3 Update 2 起接受，包括 `FILETYPE"21"`；带 `DIALECT"RM"` 的程序不运行，因为该方言在列表之外改变的行为没有全部实现（sjz1742952238557）；使用 `FILETYPE"21"` 时，打开索引文件或使用 `FILE STATUS` 会被拒绝（[RM/COBOL 文件的格式](README.md#rm-cobol-file-formats)）。

- DIALECT"RM" 只存在于 Enterprise Developer 和 Visual COBOL 2.3 Update 1 及以后，之前没有。Server Express 和 Net Express 没有：它们的 DIALECT 列表里没有 RM。
- DIALECT"BS2000" 和 "BS2000-OFFLOAD" 存在于所有有 DIALECT 的产品：从 Server Express 2.0（级别 11）到 Enterprise Developer 和 Visual COBOL 12.0。

### 各方言按版本设置的指令

| 产品与版本 | DIALECT"RM" | DIALECT"BS2000" / "BS2000-OFFLOAD" |
| --- | --- | --- |
| Object COBOL 4.1 及以前（级别 10 及以下） | 没有 DIALECT | 没有 DIALECT |
| Server Express 2.0、2.0.11 SP1、2.2 SP1（级别 11） | 不是可用值（cyadir 列出 ANS85、BS2000、BS2000-OFFLOAD、COBOL370、DOSVS、ISO2000、MF、OSVS、SAA1、SAA2、VSC21-24） | cyadir 中两者共用一栏：`ISO2000`、`CURRENT-DATE"MMDDYYYY"`、`INTLEVEL"4"`、`INFORETURN"U"`、`FLAGCD"w"`；BS2000：`BS2000`、`CHARSET"EBCDIC"`、`SWITCH-TYPE"3"`；OFFLOAD：`BS2000-OFFLOAD`、`CHARSET(ASCII)`、`SWITCH-TYPE"2"` |
| Server Express 4.0 SP2、5.0（日文 cyadir） | 不是可用值 | 与级别 11 同一栏 |
| Server Express 4.0 至 5.1、Net Express 5.1 WP1、REUZE Developer 6.0d（级别 12 至 15） | 不是可用值（REUZE 6.0d 的 rhcdir2p） | rhcdirb1 和 rhcdirb2 |
| Enterprise Developer 2.1 至 2.3（16 至 18） | 不是可用值（HRCDRHCDIR2P 没有 RM） | HRCDRHCDIRB1、B2：11.0 的列表加 `ALIGN"8"`、`COMP5-BYTE-ORDER"NATIVE"`、`NOEXTINDEX`、`FLAGCD"W"`、`INFORETURN"U"`、`INTLEVEL"4"`、`NOOLDSTRSUB`，去掉 `ALIGN"8 OPT"`、`NOFASTINIT`、`FCDCAT`、`INFORETURN"0"`、`RTNCODE-TYPE"COMP5"` |
| ED 和 VC 2.3 Update 1、2.3 Update 2（18） | GUID-FFB75D4D：26 条指令，`ALIGN"4"`，没有 `NOFASTINIT` | 同 2.1 至 2.3 |
| ED 和 VC 3.0 | GUID-FFB75D4D：27 条指令，`ALIGN"4 FIXED"`、`NOFASTINIT` | 11.0 加 `NOEXTINDEX`、`INFORETURN"U"`、`INTLEVEL"4"`、`NOOLDSTRSUB`，去掉 `INFORETURN"0"`、`RTNCODE-TYPE"COMP5"` |
| ED 和 VC 4.0、5.0 | 同 3.0，另有注记“只用于原生 COBOL 程序” | 11.0 加 `NOEXTINDEX`、`INFORETURN"U"`、`NOOLDSTRSUB`，去掉 `INFORETURN"0"` |
| ED 和 VC 6.0 至 11.0 | 同 4.0 | 11.0 的 HRCDRHCDIRB1、B2（ED 另有 `FCDCAT`；Visual COBOL 6.0 的 readme 列有修正 #26440：TRUNC、BS2000-OFFLOAD 和 INFORETURN 指令的条目已更正） |
| ED 12.0（英文） | byc1742952256386：同 11.0 | oby1742953110336、ufl1742953110410：11.0 改用 Rocket 名称（`ARITHMETIC"ROCKET"`、`PERFORM-TYPE"ROCKET"`、`NOLANGLEVEL`、`NOALTCOMMENT`） |

3.0 至 12.0 的 RM 列表：`ALIGN"4 FIXED"`、`ASSIGN-PRINTER""`、`COMP"UNPACKED"`、`COMP1"BINARY"`、`COMP2"DECIMAL"`、`COMP-5"1"`、`COMP-6"3"`、`COPYSEARCH"RM"`、`COPYEXT",cbl,CBL"`、`DEFAULTCALLS"1024"`、`DISPLAY"CRT"`、`NOFASTINIT`、`FILETYPE"21"`、`FILESHARE`、`IBMCOMP`、`IDXFORMAT"21"`、`NOOLDINDEX`、`NOOPTIONAL-FILE`、`PARAMCOUNTCHECK`、`PERFORM-TYPE"RM"`、`RECMODE"RMCOBOL"`、`RETRYLOCK`、`RM"ANSI"`、`SEQUENTIAL"RECORD"`、`SIGN"TRAILING"`、`SIGN"EBCDIC"`、`NOTRUNC`。2.1 至 11.0 的 BS2000 列表已在 `options.rs` 的 `MF_DIALECTS` 和 `DIALECT_DELTAS` 中（T0401）；级别 11 至 15 的列表没有使用，因为那里该方言反正被拒绝。

### DIALECT"RM" 改变什么

GUID-FFB75D4D（12.0 为 byc1742952256386）的注释在列表之外还说了四件事：

- 方言设置的 `RM"ANSI"` 不会像直接指定的 `RM"ANSI"` 那样再设置额外的指令（HRCDRHCDIR5R）。
- 所有文件都是 `LOCK MODE IS AUTOMATIC`。
- “一个内部标志”使 CALL 的 GIVING 或 RETURNING 项可以是任意类型。页面“不使用 DIALECT"RM" 编译 RM/COBOL 程序”（Visual COBOL 4.0 起的 GUID-DE0AF376；12.0 的 sjz1742952238557）把这一点与调用约定 1024 联系起来：“The RM/COBOL feature of any type for RETURNING/GIVING arguments is not supported except when the 1024 call-convention is specified”，`CALL "SYSTEM"` 也只有用它才与 RM 兼容。调用约定的位 10 表示“The first parameter is always the RETURNING item for the CALL”（Visual COBOL 11.0 的 HHMXCHMIXL19，12.0 的 rmz1742952253454）。DIALECT"RM" 设置 `DEFAULTCALLS"1024"`（HRCDRHCDIR2M）。
- “For IBMCOMP, only the subset of flags that cause word-storage mode for binary items in the same manner as RM/COBOL are set.” 这些标志没有列出。sjz1742952238557 说明了单独的 IBMCOMP 有何不同：它“will also cause length specifiers in data description entries to increase to the word size”，“which is different from RM/COBOL behavior”。RM/COBOL User's Guide 12（第 315 页，BINARY-ALLOCATION）给出 RM 的分配方式为“two, four, eight, or sixteen bytes”。不用 DIALECT"RM" 时，“The SYNCHRONIZED clause follows Enterprise Developer specifications instead of RM/COBOL specifications”（sjz）。RM 的规则见 RM/COBOL Language Reference 12 第 139 页：偶数字节边界，隐含一个 FILLER 字节。T0596 已按 RM/COBOL 的存储方式实现（[查找记录](README.md#mf-dialect-rm-storage-t0596)）。

语法章“RM/COBOL Syntax Support”（HRLHLHDRMF01，zwz1742952253654）针对 RM/COBOL 第 12 版，其余交给 RM/COBOL Language Reference Manual。其各页在 DIALECT"RM" 下给出：

- 环境部：`ASSIGN` 中的 INPUT、OUTPUT、INPUT-OUTPUT、PRINT 和 RANDOM 作为注释（U903）；`ORGANIZATION`（U904）；SELECT 中的 `CODE-SET`，须与 FD 的一致（GUID-B364669E）；与 ORGANIZATION 相容时的 `RECORD DELIMITER` LINE-SEQUENTIAL 或 BINARY-SEQUENTIAL（GUID-C343BC7C）；
- 数据部：默认 `NUMERIC SIGN`（U908）；任意层的 `USAGE` 与二进制分配覆盖 `BINARY(n)`，n 为 1 至 16（U909）；带 UPDATE、CONVERT 和 NO CONVERT 的 `CONTROL`（GUID-728852C4）；
- 过程部：不检查下标边界（U913）；索引项 4 字节，`RM` 下为 2 字节（U914）；RM 的 ACCEPT 和 DISPLAY 格式，无 UPON 的 DISPLAY 经 ADIS（U915、U916）；字母数字值移入数值项，右对齐、左补空格（U917）；顺序文件 OPEN 和 CLOSE 的 NO REWIND（U918）；PERFORM-TYPE"RM"（U919）；过程名与数据名相同（U920）；行顺序文件同长度的 REWRITE（U921）；带整数的 `STOP RUN`（U922）；FILETYPE"21" 下的 RM/COBOL 文件状态码（U923，BKCGCGRMSCS003）；记录被锁时除非有适用的声明否则重试（U924，`RM` 下）；常量作为 CALL 参数（U911）。

sjz1742952238557 列出约 45 项需要 DIALECT"RM" 的行为。除上述以外：设备类型 SORT-WORK、CARD-PUNCH、CARD-READER、CASSETTE 和 DISC，以及把 PRINTER1 当作打印机；ASSIGN"EXTERNAL" 下默认 ASSIGN DYNAMIC；键名隐式以文件限定；空组只是警告（COBCH0217、COBCH0256）；前向引用数据名的隐式定义（CRT STATUS、CURSOR、FILE STATUS）；屏幕项中单独的 ERASE；ACCEPT ... ON EXCEPTION 的 CRT STATUS 转换为 RM 值；弹出窗口；ACCEPT 的 UNIT 和 ECHO；调用约定 1024 下过程部首部的非数值 RETURNING；只有在有 USE 过程和文件状态时 OPEN 才设置重试锁。

### DIALECT"BS2000" 改变什么

指令 `BS2000`（HRCDRHCDIR1K，gcq1742953109880）只说它保留 Siemens BS2000 COBOL 的保留字，并“changes the behavior of certain features”。章“Siemens BS2000 COBOL Syntax Support”（HRLHLHDSNI01，hzi1742953078610）列出 DIALECT"BS2000" 或 "BS2000-OFFLOAD" 接受的语法，说其中一部分是标准语法但在该方言下“behaves differently”，并把“a full description”交给 COBOL85 (BS2000) COBOL Compiler Reference Manual。各页（VC 11.0）：

- 概念：注释行可在任何位置（U903）；层号 01 可在 A 区或 B 区（U904）；特殊寄存器（U905）；字面量最长 180 字符（U906）；下标可为算术表达式，索引值可在表外，但须在 -2\*\*31 至 2\*\*31-1 内（U012、U960）；BINARY 按图片检查并截断，COMP 和 COMP-5 不截断，按位数占 2、4 或 8 字节（U910）；
- 标识部与环境部：`ID DIVISION`，段落顺序任意（U915、U916）；对象相关段落，不含 AS、USING、IMPLEMENTS、PROPERTY（U917 至 U921、U925）；SPECIAL-NAMES 的实现者名 COMPILER-INFO、CONSOLE、CPU-TIME、DATE-ISO4、`JV_jobvariable-name`、PRINTER、PRINTER01 至 PRINTER99（作为 PRINTER-1）、PROCESS-INFO、SYSIPT 和 SYSOPT（作为注释）、TERMINAL、TERMINAL-INFO、TSW-0 至 31、USW-0 至 31（U923）；FILE STATUS 的第二个数据名作为注释（U924）；不含 S 的 RECORDING MODE，LABEL RECORDS 的数据名（U927、U928）；
- 数据部：方法中的 WORKING-STORAGE（U929）；`IS DYNAMIC` 作为注释（U930）；OCCURS DEPENDING 省略下限（U931）；外部浮点（U932）；REDEFINES 对象可限定（U933）；组项与索引项上的 SYNC（U934）；COMP-1、COMP-2、COMP-3、OBJECT REFERENCE（U935）；表的 VALUE 格式 4（U936，语法已有）；
- 过程部：COMP-3 上的类别条件（U938）；函数 ADDR、BYTE-LENGTH、DATE-TO-YYYYMMDD、DAY-TO-YYYYDDD、YEAR-TO-YYYY（U939、U940）；带实现者名的 ACCEPT 和 DISPLAY（U941、U946）；CALL USING 除 88 外任意层、BY VALUE、BY CONTENT 字面量（U942）；EXIT [TO TEST OF] PERFORM（U949）；对组项的 INSPECT（U951）；MERGE 和 SORT 的 KEY-YY（U953、U963）；MOVE CORRESPONDING 到多个接收项（U954）；行顺序文件只能 OPEN INPUT 和 OUTPUT（U955）；READ 中文件名后的 NO LOCK，带 AT END 的 READ 视为 READ NEXT（U957）；START ... NO LOCK 作为注释（U965）；行顺序文件不能 REWRITE（U958）；SEARCH ALL 的键可在任一侧（U959）；SET ... TO FALSE、对象引用的 SET（U960）；对表的 SORT，USING 另一个表（U962）；STRING 省略最后的 DELIMITED（U966）；声明中 PERFORM 非声明过程（U967）；WRITE ADVANCING 一字符项作为注释（U969）；COPY SUPPRESS 和嵌套 COPY（U971）。

该章按版本的变化：

- Server Express 4.0 SP1 和 SP2、Net Express 5.0 和 5.1 WP1、Mainframe Express 3.0（`lhdsni01`），以及 Enterprise Developer 2.1 至 3.0：RETURN-CODE 为 `PIC S9(8) COMP-5 SYNC`，特殊寄存器方面别无其他。
- Enterprise Developer 4.0 起（HRLHLHDSNI01U905）：DIALECT"BS2000" 下另有特殊寄存器 BYTE-LENGTH，且 LENGTH OF 计字符数而非字节数。Fujitsu 的 COBOL85 V2.3 手册（1998）中没有 BYTE-LENGTH。
- 3.0 起：增加编译器指示语句一页（U970）。
- 12.0 增加 BASED 子句（fhc1742953080646）：“a simple template to which no storage space is allocated”，只用于连接节的 01 或 77 层，在设置前起始地址为 NULL。
- `JV_jobvariable-name`、TSW-n 和 USW-n“only work if the BS/2000 add-on that provides the necessary run-time support is present”（U923、U941、U946）。DIALECT"BS2000" 设置的 SWITCH-TYPE"3" 就是用于这些开关（HRCDRHCDIR6V）。DIALECT"BS2000-OFFLOAD" 则设置 SWITCH-TYPE"2" 和 CHARSET"ASCII"。

### 目前各自被什么拒绝

以下读自 `options.rs`（`directives/MF.toml` 的 `dialect-rm-came-with-2.3-u1`、`micro_focus_dialects_and_what_keeps_them_refused`、`micro_focus_dialect_rm_by_version`；T0594）。

| 方言 | 被拒原因 | 手册能否解决 |
| --- | --- | --- |
| RM | 2.3 Update 1 之前，以及 Server Express 和 Net Express：`dialect-rm-came-with-2.3-u1`，因为在那里它不是 DIALECT 的值（HRCDRHCDIR2P；GUID-FFB75D4D 随 2.3 Update 1 出现） | 已解决：拒绝依据手册 |
| RM | 该列表从 2.3 Update 2 起接受（包括 `FILETYPE"21"`；2.3 Update 1 中拒绝其列表里的 `COMP"UNPACKED"`），但带该方言的程序在运行前被拒绝：sjz1742952238557 在列表之外列出的约 45 项行为中，IBMCOMP 子集、通过调用约定 1024 的 CALL 标志和各文件的 `LOCK MODE` 已实现，其余没有 | 尚未实现的：sjz1742952238557 的约 45 项行为，例如把由数字组成的字面量与无符号的 `USAGE DISPLAY` 数值项比较、RM 的 ACCEPT 和 DISPLAY 格式以及屏幕语句；二进制大小与 SYNC（sjz，RM/COBOL User's Guide 12 第 315 页，Language Reference 12 第 139 页） |
| RM | `ASSIGN-PRINTER""` | 已确定（T0597）并已实现（T0604），见[下面一节](#mf-comp-unpacked-assign-printer)：语法有 `""`，注释说 `ASSIGN-PRINTER()`“results in the same behavior as” `select filename-1 assign to printer filename-1`，即以内部文件名为输出文件（sej1742953123279）；注释写的是 `()`，语法写的是 `""` |
| RM | `COMP"UNPACKED"` | 已解决（T0597），并从 2.3 Update 2 起实现（T0603）：采用 RM/COBOL 12 的字节，见[下面的章节](#mf-comp-unpacked-assign-printer)；UDI016 现在只针对读取其他数字字节或符号字节 |
| RM | `DEFAULTCALLS"1024"` | 已确定，并从 2.1 起实现（T0595）：位 10 有定义（[检索记录](README.md#micro-focus-call-convention-1024-t0595-2026-12-26)）；页面没有说明的部分是点 UCA018 到 UCA021。其他位被拒绝 |
| RM | `FILETYPE"21"`：打开索引文件，以及对任何组织的文件使用 `FILE STATUS` | 只有索引文件采用 RM 格式：记录顺序、行顺序和相对文件仍采用文件处理器的格式（GUID-8F9ACEE9、GUID-D5474B13），所以打开格式 21 的索引文件被拒绝；使用 `FILETYPE"21"` 时状态是 RM/COBOL 的（BKCGCGRMSCS003、uxs1742952241456），所以不论级别、不论之后给出什么 `IDXFORMAT`，`FILE STATUS` 都被拒绝；RM 的文件格式没有任何 Micro Focus 页面描述（见[格式记录](README.md#rm-cobol-file-formats)） |
| BS2000、BS2000-OFFLOAD | `BS2000`（该章把其余交给 Siemens 手册） | 上述各章页面，加上现已存入 `reference/fujitsu/` 的 COBOL85 V2.3 手册 |
| BS2000、BS2000-OFFLOAD | `NOANS85`（ANS'74 文件状态）、`ISO2002` | 不能：共用的拒绝，见各自的记录 |
| BS2000、BS2000-OFFLOAD | `FLAG"BS2000"` 加 `FLAGAS"S"`（UDI003，BS2000 缺什么） | 也许，凭 COBOL85 V2.3 手册 |
| BS2000 | `SWITCH-TYPE"3"`（需要 BS2000 附加组件） | 不能：该组件没有描述 |

### 已存档

- `reference/micro-focus/enterprise-developer-12.0-en/`：27 页，RM/COBOL 兼容性、方言页面与 BS2000 章。
- `reference/micro-focus/visual-cobol-11.0-ja/`：7 页：HHMXCHMIXL19、GUID-DE0AF376、BKCGCGRMSCS002、BKCGCGRMDF、BKCGCGRMCI 和两页调用约定。
- `reference/micro-focus/visual-cobol-5.0-ja/`、`visual-cobol-8.0-ja/` 和 `visual-cobol-11.0-ja/`：三个版本共有的十个 RM/COBOL 页面（GUID-8F9ACEE9 及其他九个），以及只在 11.0 中的 BKCGCGRMSCS003、GUID-D5474B13、文件转换和数据文件实用程序页面与 REBUILD 页面，见 `sources.tsv`；`reference/rm-cobol/rm-cobol-12.20-users-guide.pdf` 和 `rm-cobol-12.20-codebridge-users-guide.pdf`；`reference/acucobol/acucobol-gt-9.2.5/rm-cobol/`：extend 9.2.5 中关于转换 RM/COBOL 数据文件的页面，见 `sources.tsv`。
- `reference/fujitsu/bs2000-cobol85-v2.3-reference-manual-1998-05.pdf` 和 `bs2000-cobol85-v2.3-user-guide-2014-07.pdf`：HRLHLHDSNI01 所指的手册，来自其所有者。

未找到结果的搜索：见[搜索记录](README.md#mf-dialect-rm-bs2000-t0592)。

<a id="mf-comp-unpacked-assign-printer"></a>

## Micro Focus：COMP"UNPACKED" 的字节与 ASSIGN-PRINTER 的空值（T0597，2026-12-26）

`COMP"UNPACKED"` 存放的就是 RM/COBOL 12 对 COMP 存放的内容：每字节一位数字，取值 00h 到 09h；有符号的数据项在末尾另加一个符号字节，负为 0Dh，正为 0Ch；无符号的数据项没有符号字节。这一结论适用于 Enterprise Developer 和 Visual COBOL 2.3 Update 2 及以后，即 COMP 页面开始有 `UNPACKED` 参数的版本。

- UDI016 背后的冲突：COMP 页面（zms1742952256573）对 `UNPACKED` 用了与 `DISPLAY` 相同的措辞 "specifies display representation of the numeric value"。按字面理解，这意味着显示数字 30h 到 39h。
- 00h 到 09h 是一个推断，它优先于这一宽松的措辞。依据是三处：RM/COBOL 数据类型页面说所有数据类型的行为与 RM/COBOL 相同；HRLHLHDRMF01 指明 RM/COBOL 版本 12；RM/COBOL User's Guide 12 附录 C 给出字节。
- 另有两点支持：COMP 页面接着写 "that is, one decimal digit per byte with a trailing sign byte"，这是 RM 的布局，不是显示格式的布局；Micro Focus 的旧手册把 RM 的 COMP 写成 `01 02 03`。
- 2.3 Update 2 之前没有定论。Enterprise Developer 2.2 到 2.3 Update 1 的 RM/COBOL 数据类型页面只说明这句话由来已久。2.2 的 HRLHLHDRMF01 指的是 RM/COBOL 版本 2.0，其正号为 0Bh；2.3 Update 1 及更早的 COMP 页面没有参数。

- COMP，zms1742952256573（Enterprise Developer 12.0）和 HRCDRHCDIR1Z（日文，带参数的版本为 2.3 Update 2 到 11.0；2.3 Update 1 仍是无参数的 COMP）：`UNPACKED` "specifies display representation of the numeric value, that is, one decimal digit per byte with a trailing sign byte if the data item is signed"；`DISPLAY` 是另一个参数；"DIALECT"RM" sets COMP"UNPACKED" immediately"。
- RM/COBOL Data Types，ldo1742952238637（Enterprise Developer 12.0）和 BKCGCGRMDF（Enterprise Developer 2.2、2.3、2.3 Update 1、3.0；日文 5.0 到 11.0）："When you compile your programs with the DIALECT"RM" Compiler directive, all data types behave in the same way that they do in RM/COBOL. If you do not compile with the DIALECT directive, you can still preserve RM/COBOL behavior for certain data types by using certain other Compiler directives: COMP, COMP1, COMP2, and COMP-6."
- 哪个 RM/COBOL：RM/COBOL Syntax Support，zwz1742952253654（12.0）和 HRLHLHDRMF01（Enterprise Developer 2.3 到 11.0，Visual COBOL 2.3 Update 2 到 11.0）：这些语法 "purely for compatibility with version 12 of RM/COBOL"。
- Compiling RM/COBOL Programs Without DIALECT"RM"，sjz1742952238557（12.0）和 GUID-DE0AF376（日文 8.0、11.0）：RM/COBOL 文件中的数据项不转换时，"directives that define data format may be required, such as COMP"UNPACKED""，可见该指令读取的是 RM/COBOL 的格式。
- RM/COBOL User's Guide 第二版（版本 12）附录 C，第 461、462 页（`reference/rm-cobol/rm-cobol-12-users-guide.pdf`）：COMP 是 "one binary coded decimal digit per byte"（731.24 为 `07 03 01 02 04`）；"The operational sign occupies a separate byte following the least significant digit. A negative sign is represented by the value 0Dh. A positive sign is normally represented by a value of 0Ch." 第 10 章第 318 页：只有配置关键字 COMPUTATIONAL-VERSION=RMCOBOL2 或 RMCOS 才使正号为 0Bh，默认是 RMCOBOL85。没有任何 Micro Focus 指令或页面提到 COMPUTATIONAL-VERSION，所以 `COMP"UNPACKED"` 的正号是 0Ch。
- Micro Focus 的旧手册在数字上一致，描述的是 RM/COBOL 2 的旧符号，针对的是把 COMP 变成 DISPLAY 的旧 RM 指令：
  - COBOL 3.2 的 Compatibility Guide（HP MPE/iX 5.0 重印本，`compatibility-guide-32.htm`，1994）："the RM/COBOL system always sets such bits to the value 0"，`PIC 999 COMP VALUE 123` "is held in three bytes as hexadecimal value 01 02 03"；Micro Focus 以 DISPLAY 存放，即 31 32 33。其 RM 表（`compatibility-guide-102.htm`）："USAGE COMP means unpacked with top nybbles zero"。
  - Server Express 4.0 SP2 的 Converting RM/COBOL Data Types（`cgrmdf.htm`）：1234 的数字为 00 到 04，符号字节正为 0Bh、负为 0Dh，应转换为带后置分离符号的 DISPLAY。这是 RM/COBOL 2 的约定，版本 12 的 RM 手册称之为 RMCOBOL2。以 RM/COBOL 12 为目标的较新页面优先。
- 仍未说明：有符号数据项读到其他符号字节（RMCOBOL2 配置的 RM/COBOL 写出的 0Bh）或大于 09h 的字节时得到什么。这对 Micro Focus 是无效数据，仍作为登记的未定点。

在控制台上 `DISPLAY` 有符号的 `COMP"UNPACKED"` 数据项没有定论，予以拒绝（UDT049，T0603）；`NUMERIC` 已有定论：只有数字为 00h 到 09h、符号字节为 0Ch 或 0Dh 时为真。

- `DISPLAY`，HRLHLHPDF80D，格式 1 的一般规则 1："USAGE other than DISPLAY" 或包含符号的操作数 "are converted to USAGE DISPLAY with separate sign"。没有页面说明该符号在前还是在后，也没有说明正号显示成什么。
- 屏幕上的 `DISPLAY`，同一页面的格式 3："Elementary data items in identifier-1 must be of USAGE DISPLAY"，因此有符号和无符号的数据项在那里都被拒绝。
- RM/COBOL 12 也不能确定它：其 Language Reference 第 301 页传送的是 "the contents of the data item"；第 306 页只对终端上的 `CONVERT` 短语使用 "leading, separate minus sign"。
- `NUMERIC`，HRLHLHPDF60H：内容必须是数字，并带有有效的运算符号。RM/COBOL 12 Language Reference 第 219 页对 `COMPUTATIONAL` 写道："each character position contains an unpacked decimal digit"，"the rightmost character position must contain a valid sign"；负号为十六进制 D，正号为 C、B 或 F，"depending on configured sign representation"。默认是 0Ch（User's Guide 第 318、462 页），所以 0Bh 和 0Fh 不是数字。

带空值的 `ASSIGN-PRINTER` 使没有文件名的 `ASSIGN TO PRINTER` 写入一个文件，其名称就是程序中 SELECT 的文件名。空值在 Object COBOL 4.1、Server Express 1.0 到 5.1、Enterprise Developer 2.1 到 2.3 中写作 `()`，在 Enterprise Developer 2.3 Update 1 到 12.0 和 Visual COBOL 2.3 Update 2 到 12.0（检索到的最早的 Visual COBOL 版本）的语法中写作 `""`，而其说明仍写 `ASSIGN-PRINTER()`。

- ASSIGN-PRINTER，sej1742953123279（12.0）和 HRCDRHCDIR1E（日文，2.1 到 11.0）："ASSIGN-PRINTER() results in the same behavior as including the following COBOL statement: select filename-1 assign to printer filename-1 That is, the filename used in your COBOL program is also used as the filename for your output. If the internal filename is too long for your operating system to handle, it is truncated to the maximum length the operating system allows. By default, the filename does not include an extension, but you can specify an extension by using the PRINT-EXT directive." 该指令 "has no effect if you specify a filename as part of the ASSIGN TO PRINTER clause"；`$SET` 任意位置。
- 各版本的语法图：
  - `-()-`：Object COBOL 4.1、Object COBOL Developer Suite 4.1.40 和 4.2、Server Express 1.0、2.0、2.0.11 SP1、2.2 SP1、4.0 SP2、5.0 和 5.1（日文）的 cyadir；Reuze Developer 6.0d 的 rhcdir1e；Enterprise Developer 2.1、2.2、2.2 Update 1 和 2、2.3 的 HRCDRHCDIR1E。
  - `-""-`：Enterprise Developer 2.3 Update 1 和 2、3.0 到 11.0 以及 Visual COBOL 2.3 Update 2 到 11.0 的 HRCDRHCDIR1E，新增一行 "DIALECT"RM" により ASSIGN-PRINTER"" が設定されます"；12.0 的 sej1742953123279："DIALECT"RM" sets ASSIGN-PRINTER"" immediately"。
- 带文件名时（同样的页面，以及 Object COBOL 4.1 和 Server Express 1.0 到 5.1 的 cyadir）："ASSIGN-PRINTER"filename" causes the output to be directed to the filename specified. The filename can be fully specified, including a path-name, base-name, and extension"；1994 年的 System Reference 和 2.1 到 2.3 还提到设备。
- 一个 ASSIGN 子句中的多个名称："The first assignment takes effect"，"Subsequent assignments within any one ASSIGN clause are documentary only"，见 HRLHLHPDF209 的一般规则（Enterprise Developer 2.1；日文 2.3 到 11.0）、Server Express 4.0 SP2 和 5.1 的 lhpdf209，以及 Object COBOL 4.1 和 Server Express 1.0 到 2.2 SP1 的 lrpdf2。
- PRINT-EXT，HRCDRHCDIR58（Visual COBOL 11.0 日文）：只在不带文件名使用 ASSIGN-PRINTER() 时有效。
- NOASSIGN-PRINTER（默认）：输出送到设备 `LST:`，Object COBOL 4.1 和 Developer Suite 4.2 写 "On DOS, Windows and OS/2"，并加上 "On UNIX it causes the output to be placed in a file called LPT1"；Enterprise Developer 2.3 到 12.0 写 "Windows environments only"。Server Express 1.0 到 5.1 和 Enterprise Developer 2.1、2.2 两句都没有。UNIX 上的默认是当前目录中的文件 `LPT1`，由 `dd_LPT1` 映射：
  - prdevc，Object COBOL 4.1 的 16.2.1，Server Express 2.0 和 4.0 SP2 的 15.2.3：对 `PRINTER` 和 `PRINTER-1`，"if no explicit filename is specified, a filename of LPT1 or LPT2 is assumed"，"mapped to a disk file named LPT1 or LPT2 respectively in the current directory"。
  - Object COBOL 4.1（UNIX）fhname 的 2.3："The ASSIGN TO PRINTER clause does not send output to a printer; it sends it to a file named LPT1"；COBOL 3.2 的说法相同（`cbl_main.html`、1994 年的 System Reference）；`dd_LPT1` 可把它送到别处。
  - Server Express 4.0 SP2 的 cgrmci："By default, this COBOL system writes all output intended for a printer to disk"，由 `dd_LPT1` 映射；Visual COBOL 8.0 和 Enterprise Developer 11.0（日文）的 BKCGCGRMCIS002F004 说法相同。
  - 目标为 UNIX 时，所有版本都这样执行（T0638），没有这种页面的版本（包括 12.0）是推断；Windows 仍被拒绝。
  - `PRINTER-1` 同样是 `LPT2`（T0640）。没有页面说明 ASSIGN-PRINTER（无论带不带名称）是否给它的文件命名，这是点 `UFI023`：见 [README.md](README.md#mf-pipes-t0640)。
- 文件名映射适用于这个名称（T0604，更正 T0597 的记录）：Visual COBOL 8.0 和 Enterprise Developer 11.0（日文）的 BKCGCGRMCIS002F004 说明，这种文件的输出由环境变量 `dd_` 加文件名重定向。COBOL 3.2 的变更说明对任何 `ASSIGN TO PRINTER` 也这样写："You can now map the output from an ASSIGN TO PRINTER by using dd_ filename mapping"。
- `KEYBOARD` 和 `DISPLAY` 指定 "a file of records with line sequential file organization"，只有 "if no explicit filename is specified" 时名称才是 `:CI:` 或 `:CO:`；`DISK` "is purely documentary and has no effect"（prdevc，Object COBOL 4.1 的 16.2.1，Server Express 2.0、2.2、4.0 SP1、4.0 SP2、5.0 和 5.1 的 15.2.3）。后面有名称时，这些词被忽略（Enterprise Developer 2.1 到 11.0 的 HRLHLHPDF209，12.0 的页面，Object COBOL 4.1、Net Express 3.0 到 5.1、Server Express 1.0 到 5.1 的 lrpdf2 或 lhpdf209，以及 1994 年 COBOL for UNIX 的 `language-reference-29.htm`）。同一版本两种页面都有时，是点 `UFI029`：见 [README.md](README.md#mf-assign-console-with-name)。
- 文件的种类：`ASSIGN TO PRINTER`，带名称时也一样，"equivalent to specifying LINE ADVANCING"（prdevc，Object COBOL 4.1 的 16.2.1 和 Server Express 2.0 的 15.2.3），即打印机顺序文件（Visual COBOL 8.0 的 BKFHFHORGSS006 和 HHFLCHFILE0F）。
- 未说明并已登记为点（T0604）：取自 SELECT 的名称的大小写（`UFI016`）；带 `ASSIGN"EXTERNAL"` 时是否只有最后一个连字符之后的部分有效（`UFI017`；HRLHLHPDF209 对子句中的名称有这条规则）；`PRINT-EXT` 含句点、分隔符、冒号或空格或过长时的名称（`UFI018`）。检索记录见 [README.md](README.md#mf-assign-printer-empty-t0604)。

检索记录见 [README.md](README.md#mf-comp-unpacked-assign-printer-t0597)。

<a id="mf-dialect-mf-leaves"></a>

## Micro Focus：DIALECT"MF" 不改动的指令（T0629、T0636，2026-12-26）

`DIALECT"MF"`（11.0 起为 `"ROCKET"`）只设定其列表中的指令（HRCDRHCDIRB7）。以下六条指令先前的设定保持不变：COPYSEARCH、TRUNCINC、INC-FORMAT、PANVALET-INCLUDES-IN-COMMENTS、PREPROCESS 和 MF-OO。没有页面逐字这样说；这是对下列页面的解读，它们彼此一致。

- 列表 HRCDRHCDIRB7 从 2.1 到 12.0（njl1742953110771_1）的任何版本都没有这六条，Server Express 4.0 到 5.1 和 Net Express 5.0 的 rhcdirb7 也没有。列表中有 NOLIBRARIAN、NOPANVALET、NOTRUNCCOPY、NOFOLDCOPYNAME 和 COPYEXT。
- 每个版本的列表都有 NOFLAG、NOFLAGAS 和 NOFLAGSTD，所以先前的 FLAG、FLAGAS 或 FLAGSTD 会被重置。DIALECT"ANS85"（HRCDRHCDIRB0）从 2.1 到 12.0（edh1742953110263）的每个版本都有 NOFLAG、NOFLAGAS 和 `FLAGSTD"H C2 D2 S2 R O"`，到 4.0 为止还有 COMS85。
- 其他方言（HRCDRHCDIRB1 到 BC，DOSVS 为 GUID-890698BF）的每个版本都有 NOFLAGSTD 和 NOPROGID-COMMENT，但 ACU 和 RM 两者都没有。COBOL370 到 372、ENTCOBOL、MVS、OS390、VSC23 和 VSC24 到 4.0 为止有 COMS85；BS2000、ISO2002、OSVS、DOSVS、VSC21 和 VSC22 有 NOCOMS85。
- Visual COBOL 12.0 的所有方言页面（gxw1742952236125、edh1742953110263 到 bnb1742953111142、byc1742952256386）对这些指令的设定与 11.0 相同。它们使用 Rocket 名称；ENTCOBOL（zrt1742953110620）和 OSVS（fkk1742953110986）还多列几条指令，例如 DISPLAY-PICU"ANSI" 和 EXITPROGRAM"ANSI"。
- 级别 12 到 15：REUZE Developer 6.0d 的页面（rhcdirb0 到 bc）对这些指令的设定与 Enterprise Developer 2.1 相同。
- 11 级的列表（Server Express 2.0 和 2.2 SP1 的 cyadir）较短。MF 的列表没有 NOLIBRARIAN、NOPANVALET、NOPROGID-COMMENT、NOENTCOBOL、NOOS390 和 COPYEXT；ANS85 的列表没有 NOENTCOBOL，并以 NOISO2000 代替 NOISO2002。在该级别上这些指令也保持不变。OSVS、DOSVS、VSC21 到 VSC24 和 COBOL370 的列表既没有 FLAGSTD 和 PROGID-COMMENT，也没有 SOURCEFORMAT，并写有 `NOFLAGAS"S"`，按 NO 形式处理。
- HRCDRHCDIR0X：使用 DIALECT 时 "some other directives are set to a value that overrides either the default, or any value to which you have the directives"。
- HRCDRHCDIR2P："the MF dialect sets the directives to their default values" 解释的是列表中的 ALIGN。这句话从 2.3 Update 1 起才有。
- 各指令的页面：

| 指令 | 页面 | 内容 |
| --- | --- | --- |
| COPYSEARCH | GUID-FBE3DF53 | 默认 "MF"；只有 `DIALECT"RM"` 设定它 |
| TRUNCINC | HRCDRHCDIRCC | 默认 "10"；未提 DIALECT |
| INC-FORMAT | GUID-EDF17D22 | 默认 "PC"，9.0 起；未提 DIALECT |
| PANVALET-INCLUDES-IN-COMMENTS | GUID-5E14B067 | 默认开启，7.0 起；未提 DIALECT |
| PREPROCESS | 2.1 到 11.0 的 HRCDRHCDIR56；Server Express 1.0 到 5.1 的 cyadir | 默认 NOPREPROCESS；未提 DIALECT；含它的 `$SET` 只能在源程序第一行 |
| MF-OO | Object COBOL 4.1 和 4.2 的 cyadir | 默认 NOMF-OO；"MF-OO sets MF immediately"；该产品没有 DIALECT，之后的 cyadir 也没有这条指令 |

- 测试：`dialect_mf_leaves_what_its_list_does_not_name_hrcdrhcdirb7`、`dialect_mf_and_ans85_set_their_whole_lists_hrcdrhcdirb7_hrcdrhcdirb0`、`communication_of_micro_focus`、`flags_of_micro_focus_by_the_standard_of_1985`、`copybooks_from_the_current_folder_of_the_compiler`、`micro_focus_library_includes`、`micro_focus_has_these_directives_only_by_a_directive`、`micro_focus_has_the_window_syntax_with_window1`、`micro_focus_versions_of_reserved_words`、`basis_with_another_preprocessor_usr008`。

检索记录见 [README.md](README.md#mf-dialect-mf-leaves-t0629)。

<a id="mf-long-binaries"></a>

## Micro Focus：19 到 38 位的二进制项（T0660，2026-12-26）

COBOL 和 Visual COBOL 2.3 及其更新不需要指令就有最多 38 位的 `COMP`、`COMP-5` 和 `COMP-X`，之后的所有版本也是如此。到 2.2 Update 1 为止需要 `INTLEVEL"4"`。

- HRLHLHCLANU935，2.1 到 11.0 相同（Server Express 4.0 SP2 和 5.1 的 lhclan，Net Express 3.0 和 Server Express 2.0 的 lrclan）：字节存储模式下最多 38 位的字节数；字存储模式下超过 18 位（无符号为 19 位）占 16 字节。
  - 无符号 14 字节的一行印作 “23-33”。因为 29-31 位占 13 字节、34-36 位占 15 字节，这里读作 32-33。
- 2.1 到 3.0 的 HRLHLHCLANU943，以及 Net Express 3.0 到 5.1 和 Server Express 2.0 到 5.1 的 lhclan 和 lrclan：最多 18 位，"either up to eighteen "9"s or up to eight "x"s"；使用 INTLEVEL(4) 时为 38 位，"either thirty-eight "9"s or sixteen "x"s"。从 4.0 起该页面无条件写 38 位。
  - 2.3 Update 1 和 2 没有这一页（amc.rocketsoftware.co.jp 返回 404）；前后的 2.3 和 3.0 的页面内容相同。
  - Object COBOL 4.1（级别 10）的 lrclan 没有这句话。
- HRCDRHCDIR3T（INTLEVEL）：

| 版本 | 内容 |
| --- | --- |
| Server Express 1.0 到 2.2 SP1（cyadir） | 默认 2；可为 4，从 2.0 起也可为 5（由 P64 设定）；"$SET: No" |
| Server Express 4.0 SP2、5.0 和 5.1（cyadir，日文） | 默认 2；可为 4 或 5（由 P64 设定）；不能用于 `$SET`；新语法需要 `INTLEVEL"4"` “以上”；`ARITHMETIC"TRUNC20"` 需要 2，因此不能使用超过 18 位的数据项 |
| 2.1、2.2、2.2 Update 1 | 默认 2；4 支持位数多的数，即超过 PIC 9(18)；5（由 P64 设定）和 6 保留；不能用于 `$SET` |
| 2.2 Update 2、2.3、2.3 Update 1 和 2 | 默认 7；只能设为 7，其他值被忽略 |
| 3.0 及以后 | 不供用户使用；没有列出值 |

- HRLHLHPDF40G：2.1 到 11.0 中 Micro Focus 为 38 位；到 3.0 为止由 INTLEVEL 决定最大位数。
- HRLHLHPDF40Q，`COMP-5` 和 `COMP-X` 的 X(n)：
  - 2.1 到 3.0：1 到 8 字节，相当于 2、4、7、9、12、14、16 和 18 位。这与同一套书中 HRLHLHCLANU943 的 16 个 x 不一致；这里依据写明条件的那一页。
  - 从 4.0 起：1 到 16 字节，却列出 17 个位数，"... 16, 18, 19, 21, 24, 26, 28, 31, 33, 36 or 38"。按 HRLHLHCLANU935，18 和 19 位都占 8 字节，所以 9 字节为 21 位。
- 没有说明、因而拒绝的：`IBMCOMP` 下超过 8 字节的 `SYNCHRONIZED` 的边界（[UDT051](README.md)）。

<a id="mf-bit-items"></a>
## Micro Focus：位数据项及其位置

从级别 14 起的手册有 `USAGE BIT` 和 `GROUP-USAGE BIT`，其中一页说明各个位在哪里。

- 哪些版本：REUZE Developer 6.0d（级别 14）的 `lhpdf40q`、`lhpdf40g` 和 `lhpdf40v`，2.1 至 12.0 的 HRLHLHPDF40Q、HRLHLHPDF40G 和 HRLHLHPDF40V。Server Express 和 Net Express 5.x 的相同页面没有这两个子句。
- 对齐，“Aligning Bit Data Items”（日文版 4.0 至 11.0 的 HHPFCHPERF1K；其他版本的页面提到它，但这里的 2.1 至 3.0 和 REUZE Developer 的副本中没有）：
  - 紧跟在同一层级的位项或位组之后的基本位项或位组，从下一个位开始；
  - 层级 1 和 77 的从字节的第一个位开始；
  - 在需要边界的下一个数据项之前，以及字母数字记录的末尾，有填充位；
  - `SYNCHRONIZED` 不改变任何位项的对齐。
- 表：没有页面说明各次出现从哪里开始，所以这是登记点 [UDT052](../unspecified-behaviour.md#已登记的点)。查找过：
  - HHPFCHPERF1K 及其英文原文，Visual COBOL 9.0 的 hyh1743705792303：在 "of the same level" 的位项或位组之后，"at the next bit position"；没有提到 `OCCURS`。
  - Boolean Data Items (Known Issues)，即 Enterprise Developer 2.1 至 11.0、Visual COBOL 5.0、8.0 和 11.0 的 GUID-653C3E8B，以及 Enterprise Developer 11.0 和 12.0 的 xyt1742952328168：有带下标的布尔项；使用 `ODOSLIDE` 时，变长表之后不能有布尔项（HRCDRHCDIR4N 也这样说）；位组同样最多 64 位；没有说明各次出现从哪里开始。
  - 2.1、11.0 和 12.0 的 HRLHLHPDF402 与 REUZE Developer 6.0d 的 `lhpdf402`：格式中 `OCCURS` 和 `GROUP-USAGE BIT` 都有，但没有关于两者并用的规则。REUZE Developer 6.0d 和 Net Express 6.0 中关于 `OCCURS`、`USAGE` 和 `GROUP-USAGE` 的其他页面（`lhclan`、`lhpdf40q`、`lhpdf40v`、`lhpdf90b`、`lhpdf910`）：没有说明。
  - 用英文、日文和中文检索网络（Bing、Google、DuckDuckGo、Yahoo! JAPAN）：只有上述页面。
  - ISO/IEC 1989（不是 Micro Focus 的依据）：2009 年草案的 8.5.1.5.3 有相同的规则，没有 `OCCURS`；13.18.1 的规则 2 为 "An ALIGNED clause specified for a multiple-occurrence data item applies to each occurrence of that item"。因此没有该子句时，每次出现从下一个位开始，`unguaranteed` 就是这样做的。
- `ALIGNED`：HHPFCHPERF1K 提到该子句（"when an ALIGNED clause is not specified"），但语言参考中没有页面描述它。HRLHLHPDF402 的格式中没有它，保留字表中只有 `ISO2002` 有这个词。在 ISO/IEC 1989（2009 年草案的 13.18.1）中，数据项从 "the first bit of the first available byte" 开始。严格模式对它给出警告。在它可能带来差别的地方，这是登记点 [UDT054](../unspecified-behaviour.md#已登记的点)，其 `unguaranteed` 按 ISO/IEC 1989 的说法处理；第一个数据项带该子句的组也从那里开始，因为两者从同一个位开始（8.5.1.5.3）。
- 它们的行为，“Manipulating Bits”（Visual COBOL 6.0 日文版和 8.0 的 HHPTCHPTIP05；Visual COBOL 11.0 的 uyr1742952957772）以及各语句的页面：
  - 第一位是高位：`B"1000"` 是 "bit 1"，BOOLEAN-OF-INTEGER 的最低位数字也在右边（HRLHLHPDF910）；
  - `MOVE` 从第一位开始存放，"padding on the right with 0's"，HRLHLHPDFA02 对布尔接收项写有 "any necessary alignment and zero filling"；哪些类别可以互相移动也在该页，其中字母数字项含有 `0` 和 `1` 以外的字符是错误；
  - 布尔项只测试 "equal or not equal"，长度为 1 的布尔项本身就是条件；
  - `INITIALIZE` 给出零（HRLHLHPDF90B），`DISPLAY` 转换为 `USAGE DISPLAY`（HRLHLHPDF80D）；
  - 不能有引用修改和 `JUSTIFIED`，也不能与 `CHARSET"EBCDIC"` 一起使用（GUID-653C3E8B）；
  - `b""` 字面量由 `BINLIT"BOOLEAN"` 成为布尔值，`PICTURE 1` 的数据项在“该处”设置它（2.3 至 11.0 的 GUID-9B910ADC）。没有页面说明它在源文件的下一个程序中是否有效。
- 没有说明、作为登记点的：不同长度的比较（[UDT055](../unspecified-behaviour.md#已登记的点)）、位数据项与字母数字组一起使用（[UDT056](../unspecified-behaviour.md#已登记的点)），以及使用 `INIT-BY-TYPE` 时的最初内容（[UDT057](../unspecified-behaviour.md#已登记的点)）。查找过：
  - HRLHLHPDF60A 和 HRLHLHPDF60C（关系条件；较短的操作数用空格延长）、HRLHLHPDFA02（`MOVE`；组不做转换）、HRLHLHPDF40V、HRLHLHPDF40Q、HRLHLHPDF40R、HRLHLHPDF903、HRLHLHPDF60I、GUID-653C3E8B 和 GUID-FC6FFD2F：没有说明这三点。
  - Manipulating Bits：amc.rocketsoftware.co.jp 上 Enterprise Developer 2.1、2.3 Update 1、4.0、6.0 和 11.0 的副本中没有（404）；上述三个版本没有说明这三点。
  - 用英文、日文和中文检索网络（Bing、Google、Yahoo! JAPAN），内容为布尔项的 `MOVE`、不同长度的比较、`GROUP-USAGE BIT` 与组，以及 `INIT-BY-TYPE`：属于 Micro Focus 的只有 Manipulating Bits、`GROUP-USAGE` 和 REUZE Developer 的 `lhclan`。
  - ISO/IEC 1989（不是 Micro Focus 的依据）：2009 年草案的 8.8.4.1.1.7 在较短的布尔操作数右边补零，UDT055 的 `unguaranteed` 就是这样做的。

<a id="mf-without-level"></a>
## Micro Focus：不带级别的 MF、MFLEVEL 和 LANGLEVEL

只有级别 10 和 11 说明了不带级别的形式设置什么。

- 级别 10 和 11："Specifying MF without a parameter sets MF"11" if the EARLY-RELEASE directive has already been set. Otherwise, it sets MF"10""（Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir）。
- 级别 12：Server Express 4.0 至 5.1、Net Express 5.0 和 5.1 以及 REUZE Developer 6.0d 的 `rhcdir4e` 的默认值是 `MF"12"`，没有这句话。Server Express 4.0 SP2、5.0 和 5.1 的日文 cyadir 仍有这句话，默认值为 `MF"10"`：其文本只到级别 11。
- 2.1 至 12.0 的 HRCDRHCDIR4E 在语法中列出这种形式，但没有任何说明。
- 用英文、日文和中文检索网络（Bing、Google、Yahoo! JAPAN；DuckDuckGo 要求验证码）：上述页面、Visual COBOL 2.3 Update 2 的 GUID-D02E196B（解决与保留字的冲突；只提到 `MFLEVEL"nn"`）以及 3kranger.com 上 HP MPE/iX 的 COBOL 手册（没有说明）。因此这是登记点 [UDI070](../unspecified-behaviour.md#已登记的点)。

<a id="mf-level-effects"></a>
## Micro Focus：级别除保留字之外还改变什么

- `DBCS` 和 `DBSPACE`（HRCDRHCDIR4E、2I、2J），以及到 10 为止把数据名截为 30 个字符。级别 10 和 11 的产品的 `MF` 页面没有提到截断（cyadir）。级别 11 的语言参考允许一个词有 31 个字符（Net Express 3.0 和 3.1、Server Express 1.0 至 2.2 SP1 的 lrclan），级别 10 的则是 "not more than 30 characters"（Object COBOL 4.1、4.1.20 for UNIX、Developer Suite 4.1.40 和 4.2 的 lrclan；COBOL for UNIX for HP MPE/iX 的 language-reference-6）。
- `INITIALIZE` 不处理指针和对象引用，"except … when dialect specified is MF15 or ISO2002"（2.1 起的 HRLHLHPDF90B）。`INITPTR` 在 MF15 和 ISO2002 下默认打开，在主机方言下默认关闭（GUID-71314EC2），因此把前一句看作它的默认值，而给出的指令在每个级别都有效。
  - 级别 12 没有这个条件（lhpdf90b）。
  - 级别 14 的手册不一致：REUZE Developer 6.0d 没有这个条件（lhpdf90b），Studio Enterprise Edition 6.0 for UNIX 有（HRLHLHPDF90B）。级别 13 没有手册。因此这是登记点 [UDI071](../unspecified-behaviour.md#已登记的点)。
  - 到级别 11 为止，索引和指针数据项不受影响（lrpdf9）。这些手册中没有页面在 `INITIALIZE` 处提到对象引用：登记点 [UDI072](../unspecified-behaviour.md#已登记的点)。
  - 用英文、日文和中文检索网络（Bing、Google、Yahoo! JAPAN），只找到 Server Express 5.1、Studio Enterprise Edition 6.0 SP2 以及 2.1 及以后的页面，没有级别 11 及以下或级别 13 的页面。
- `MF"3"` "changes behavior of ALPHABETIC test to include lower-case, provided ANS85 is on. MF"n", n>3, includes MF"3""（COBOL for UNIX for HP MPE/iX 的 compatibility-guide-90）。之后的页面说明默认的 `ANS85` 把小写字母看作字母，没有级别条件（Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir、REUZE Developer 6.0d 的 rhcdir18、2.1 至 11.0 的 HRCDRHCDIR18）。以较新的手册为准，所以只有 `--dialect MF:LEVEL-1` 和 `MF:LEVEL-2` 不包括小写字母。

<a id="mf-full-disk"></a>
## Micro Focus：磁盘已满时的文件状态

状态是 9/007：字符 `9` 加二进制数 7。它适用于所有文件组织，`ANS85` 和 `NOANS85` 下都一样。34 不是磁盘已满的状态。

- “So, rather than return a generic file status, this COBOL system returns an extended file status of 9/007 … meaning "disk full"”，以及 “When using ANSI'74 or ANSI'85 file status codes, the run-time system returns extended file status codes if the extended file status code is more specific”。以下手册说法相同：
  - COBOL for UNIX for HP MPE/iX：system-reference-2-62；compatibility-guide-7 写的是 “a hexadecimal value of X3907”，而 IBM/370 为 30。
  - Object COBOL 4.1（fhstat、fhscod）和 4.1.20 for UNIX（fhscod）。
  - Net Express 3.0 和 3.1（fhfsta）、Server Express 1.0 和 2.0（fhfsta、fhscod）以及 4.0 SP2（fhfsta）、REUZE Developer 6.0d（fhfsta）。
  - 日文版 Visual COBOL 2.3 Update 2 到 11.0 和 Enterprise Developer 11.0（BKFHFHFSTAS008），英文版 Visual COBOL 11.0、12.0 和 Enterprise Developer 12.0（hfq1742952287070）。
- 运行时错误是 COBRT007，“Disk space exhausted”（2.3 Update 2 到 11.0 的 HRERRHRERR09，12.0 的 rjv1742951691955）。它可以被捕获，但程序随后必须执行 `STOP RUN`。
- 没有 `FILE STATUS` 数据项时，运行时系统 “displays an error number and aborts the program”（fhfsta、fhstat）。
- 文件组织：这些页面没有点名任何组织。MPE/iX 手册的代码表一章（system-reference-2-63）说，除非另有说明，代码适用于任何组织和存取方式。
- 语句：例子是 `WRITE`。`OPEN`、`CLOSE`、`READ`、`WRITE`、`REWRITE`、`START` 和 `DELETE` 之后都会设置状态项（fhfsta）。没有页面为 `REWRITE` 或 `CLOSE` 时的磁盘已满给出别的状态。
- 34 用于顺序文件写到 “beyond the externally defined boundaries”，24 对相对文件和索引文件含义相同（HRFLRHFSTA01、HRLHLPDF613U906 和 U907）。Object COBOL 4.1（fhscod）把 34 与 RT194 “File size too large” 列在一起。

由 `CONVERTSTATUS` 或 `COBFSTATCONV` 要求的转换（BKFHFHFSTAS007、HRFLRHEXFH0V）：

- Microsoft COBOL V2（`msstat`）：24 和 34，都是 “Disk space full”（HRFLRHFSTA03；Object COBOL 4.1 的 fhscod）。
- RM/COBOL（`rmstat`、`FILETYPE"21"`）：表中没有 9/007 这一行（BKCGCGRMSCS003、fhscod、system-reference-2-63）。
- IBM（`hoststat`）：没有表。compatibility-guide-7 说 IBM/370 为 30，没有说 `hoststat` 给出什么。

不经缓冲的写入决定由哪条语句报告磁盘已满：

- 文件处理程序的 `WRITETHRU=ON`：“Ensure that all modifications are flushed to disk before the completion of each operation that updates the file”；默认值 `OFF`：“Flush modifications later”（Server Express 2.0 的 fhcnfg）。2.3 Update 2 和 11.0 的 HRFLRHEXFH26 以及 12.0 的 yza1742952086742 写的是 “Write out all modifications to disk immediately”。因此为 `ON` 时，失败属于 `WRITE`、`REWRITE` 或 `DELETE` 本身。
- 指令 `WRITETHROUGH`（`WRITETHRU`）：“every write operation goes to the disk file straight away”。它需要 `CALLFH`，默认是 `NOWRITETHROUGH`，在 `SELECT` 前后使用 `$SET` 可以只用于个别文件（2.1 到 11.0 的 HRCDRHCDIR7D，12.0 的 deo1742953124871；Object COBOL 4.2 的 cyadir）。
- 没有页面把文件状态与这两者一起说明。

检索过但没有结果：

- 在 `reference/micro-focus` 的全部 HTML 页面中用英文和日文检索磁盘已满。这里的 COBOL 3.2 和 4.0.5、Personal COBOL 1.1、Net Express 4.0 到 5.1、Server Express 2.2 SP1 和 5.0 到 6.0 的副本中没有页面提到 9/007。PDF 没有检索。
- 用英文和日文检索网络：Google、DuckDuckGo 和 Yahoo! JAPAN 给出上述页面；Bing 有一次要求验证码，另外两次查询给出相同的页面。Micro Focus 支持网站有一篇标题为 “Job is failing with error code: 9/007” 的文章，内容为 “Disk space exhausted”，没有打开。其他网站上说磁盘已满为 34 的页面讲的是 IBM 或一般的 COBOL。

<a id="mf-entcobol-directives"></a>
## Micro Focus：大型机方言中的 COBFSTATCONV、HOSTFD、INDD 和 OUTDD

程序不使用 `COBFSTATCONV`、`HOSTFD` 和 `INDD` 时，这三个指令不改变程序；`OUTDD` 则改变每个普通的 `DISPLAY`。后期版本的 `DIALECT"ENTCOBOL"`、`"VSC23"`、`"VSC24"`、`"COBOL370"` 和 `"OS390"` 会设定全部四个。没有页面说明：`ACCEPT` 在 `INDD` 的文件末尾做什么；使用 `HOSTFD` 时 `OPEN` 之后记录区里是什么；`OUTDD"SYSOUT 121 R"` 的记录在第 120 列之后如何排列。

检索过的地方：

- `reference/micro-focus`：从 Object COBOL 4.1 到 Enterprise Developer 12.0，提到这四个指令的全部页面。`HOST-NUMMOVE` 和 `HOST-NUMCOMPARE` 的值 1 和 2 的作用写在 Object COBOL 4.1 和 Server Express 1.0 至 2.2 SP1 的 cyadir 中。
- community.rocketsoftware.com，用其自带的检索，约 186 个帖子。帖子 4989、10431、20953、20479、11694、3605、35737、4415、11855、15820、5566 和 2958 有一些内容，但没有说明文件末尾、`HOSTFD` 或文件何时关闭。帖子 2958 说明：不带值的 `HOST-NUMCOMPARE` 在 Object COBOL 中是 `"1"`，在 Server Express 中则与 `NOHOST-NUMCOMPARE` 相同，而那里仍然接受 `"1"`；Server Express 的手册没有这样说。这些帖子只引用，不存入仓库。
- 发行说明：COBOL Server 4.0（readkong.com 上的副本；修复 1109745 和 1111421）、Enterprise Developer 7.0 及其相对 Mainframe Express 的累积变更、Enterprise Server 3.0（Wayback Machine）。
- 只在检索结果中看到、没有打开：`OUTDD` 与 `NO ADVANCING`（Net Express 5.1 WrapPack 7）、SYSOUT “without truncation”（Enterprise Developer 4.0，修复 1109429）、`HOSTFD` 不能与 `JVMGEN` 合用（Enterprise Developer 3.0）。
- 用英文和日文检索网络：`OUTDD` 与 SYSOUT、truncated、wrapped、121 R、132 L、`NO ADVANCING`、`EXTEND`、COBRT226；`INDD` 与 `ACCEPT` 和文件末尾；`HOSTFD` 与 114；`COBFSTATCONV` 与 hoststat；`ODOOSVS`；`NOANS85`；`HOST-NUMMOVE"2"`。Bing 用英文、日文和中文都没有给出相关内容。Google 要求验证码，DuckDuckGo 给出人机验证。
- 没有回应：supportline（超时）、microfocus.com 的 PDF（404）、community.microfocus.com（要求登录）、portal.microfocus.com（已关闭），以及 Wayback Machine 上 Enterprise Developer 3.0、4.0 和 COBOL Server 2.3 Update 2 的发行说明（404）。
