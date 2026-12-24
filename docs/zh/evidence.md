# 查找记录

[English](../evidence.md) · 简体中文 · [日本語](../ja/evidence.md)

在哪里查找过手册和页面，以及每处的结果。

相关：[compatibility](compatibility.md) · [compatibility-notes](compatibility-notes.md) · [todo](../todo.md) · [文档目录](README.md#文档目录)

文档中说某个页面或手册找不到时，这个文件保存查找的记录：查过的文件夹、镜像和 URL，它们的回应，以及查找的时间。结论在 [compatibility.md](compatibility.md) 和 [compatibility-notes.md](compatibility-notes.md) 中；这里的每一节都由它所属的段落链接过来。

<a id="mf-pointer-dereferencing"></a>

## Micro Focus：Pointer Dereferencing（10.0）

**2026-12-20 已找到。** docs.rocketsoftware.com 上 Visual COBOL 10.0 的英文 Language Reference（map zDdr5T1zcWtSWe2Dz9ygsA）以新的 ID 收录了这些页面，已保存在 `reference/micro-focus/visual-cobol-10.0-en/`：

- Pointer Dereferencing，la9sNSuv1cVrJ577_SFSKA；
- Pointer Examples，SxqxYvQ3NfNo9YB4zwNvCw；
- USAGE，orn0QZ4XgkL2ETAB_kfGIw，含 `POINTER [TO] typedef-name-1`。

下面按 GUID 的搜索记录保持原样。

该页面 Pointer Dereferencing（Visual COBOL 10.0 的 GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57）及其示例（GUID-306D5973-D080-423C-BF41-DB8904EA732E）当时没有找到（2026-12-17）。docs.rocketsoftware.com 后来加入的 11.0 和 12.0 英文页面有同样的页面：Pointer Dereferencing（WoWFAJ7zUmUivFsBpzWUHQ，6fVuN8Enwj7ZJXsKAYELdw）和 Pointer Examples（TXACSCyXTfcHj4Y~n1B~~A，qqNOPpe~Z704NBM_GMmKGw），于 2026-12-18 读取；10.0 的页面仍然找不到。结论：[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)。

- `reference/micro-focus/` 的 55 个文件夹里都没有，Visual COBOL 和 Enterprise Developer 10.0、11.0 整个日文帮助的目录（`toc.tsv`）里也没有。
- amc 的 VC100、VC110、ED100、ED110 返回 404。
- microfocus.com（www、不带 www 和 origin-www，路径 vc100、vc110、ed100）返回 404 或 444，自动抓取返回 403。
- 10252761.microfocus.com 已无法解析。
- Wayback Machine 对 39 个 URL 都没有存档。
- docs.rocketsoftware.com 在 2026-12-17 没有该页面。
- archive.today 要求验证码，未尝试。

<a id="mf-reserved-words-13-15"></a>

## Micro Focus：级别 13 至 15 的保留字表

找不到 Net Express 6.0 SP1、5.1 WrapPack 5、Studio Enterprise Edition 6.0 或 Visual COBOL R1 的表。结论：[compatibility-notes.md，注 5](compatibility-notes.md#note-5)。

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

不带服务包的 Server Express 4.0 和 5.1 在这里没有表（2026-12-17）。结论：[compatibility-notes.md，注 5](compatibility-notes.md#note-5)。

- Wayback Machine 在 supportline 和 microfocus.com 上都没有 `sx40`、`sx40sp1`、`sx51` 或 `sx51ws02` 的 `lrares.htm` 或 `lhares01.htm`。
- amc 上，`SE40SP0`、`SE40GA`、`SE51WS2`、`SE60`、`SE60SP1`、`NE50`、`NE51`、`NE60`、`NX60`、`SEE60`、`VCR1` 到 `VCR4` 和 `ED20` 下的 `lhares01.htm`，`SE40`、`SE51`、`SE60` 的 `books/` 下的同名文件，以及 `SE60`、`VCR1`、`ED20` 的 `html/` 下的 `HRLHLHARES01.html` 都返回 404。
- 只有 `SE40`（4.0 SP1）、`SE50` 和 `SE51` 有，即注 5 中说的那些表。

<a id="mf-reserved-words-10-11"></a>

## Micro Focus：10.0 和 11.0 当年的英文保留字表

没有找到 10.0 或 11.0 当年的英文表（2026-12-18）。结论：[compatibility-notes.md，注 5](compatibility-notes.md#note-5)。

- Wayback Machine 中 microfocus.com 的 `vc100` 没有保留字表的页面，`vc110` 和 `ed110` 什么都没有。
- 10.0 的帮助文件在 5 MiB 处被截断，在语言参考之前。
- docs.rocketsoftware.com 只有空页面，其 API 也没有更早的版本。

<a id="mf-functions-level-9"></a>

## Micro Focus：级别 9 的内部函数

找到 HP 为 MPE/iX 5.0 重印的语言参考之前查过的来源（2026-12-17）。结论：[compatibility.md](compatibility.md#执行程序)。

- 这里的手册（Server Express 4.0 SP2、Object COBOL 4.1、DG/UX 版 COBOL 4.0.5 的变更说明，其中 V3.1 和 V3.2 的部分没有提到函数，只指向这两个版本的 Getting Started）。
- amc.rocketsoftware.co.jp 的手册，以及 Wayback Machine 中该网站的全部内容（没有早于 Net Express 4.0 和 Server Express 2.2 的）。
- archive.org，其中“Micro Focus COBOL for DOS, Windows and OS/2”（1993）只能借阅，不提供文本。
- Microsoft COBOL 4.5 和 5.0 的磁盘。
- dos-help.soulsphere.org 上 Microsoft COBOL 5.0 的帮助，它是级别 8。
- bitsavers，没有 Micro Focus 的文件夹。

<a id="mf-functions-13-15"></a>

## Micro Focus：级别 13 到 15 的内部函数

没有找到级别 13 到 15（Net Express 5.1 WrapPack 2 到 6.0 SP1、Visual COBOL R1）的内部函数列表（2026-12-20）。结论：[compatibility.md](compatibility.md#执行程序)，这些级别仍按级别 12 和 16 都有的 56 个函数处理。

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

<a id="hitachi-functions"></a>

## Hitachi：標準仕様編和函数名

没有找到《COBOL2002 言語 標準仕様編》，也没有手册提到列出的以外的函数。结论：[compatibility.md](compatibility.md#执行程序)，`HITACHI` 的函数。

为找標準仕様編查过的地方（2026-12-17）：

- itpfdoc.hitachi.co.jp 上 3021-3-604（版次 -00 到 -70）、3020-3-D44（版次 A0 到 Z0 和 10 到 60）和 4010-1J-804（-10 到 -30）的 PDF，都没有。
- ユーザーズガイド（3020-3-D62）和使用の手引（3000-3-D08、3021-3-602-30 和 -40）中关于函数的页面。
- NDL Search，只有《COBOL2002解説》；CiNii Books，没有。

为找函数名再查过的地方（2026-12-18）：

- 使用の手引 手引編 3021-3-602-50。
- itpfdoc.hitachi.co.jp 上的 HTML 手册，使用の手引 操作編（3021-3-603-40）、操作ガイド（3021-3-601-60）和 Cosminexus連携機能ガイド（3021-3-606-50）的全部页面。
- 3021-3-604（-00 到 -80）和 3020-3-D44 的 HTML 版，都没有。
- 日立关于 ISO 标准的页面（`function_iso.html`），只提到 2014 的 `TRIM`。
- 它们没有提到上面以外的函数。

又查了一次（2026-12-18）：

- 这里的拡張仕様編旧版（3020-3-D45-Q0，对应 01-02 至 03-05，以及 3021-3-605-40 和 -50）和使用の手引 3021-3-602-30 的全部文字：没有别的名称（25.5.5 中的 `NCHARPOS` 是数据项）。

<a id="hitachi-opentp1"></a>

## 日立：OpenTP1 的 CALL 接口

**找到于 2026-12-21。**OpenTP1 Version 7 的 COBOL 参考手册及其 TCP/IP 协议手册描述了每个调用，所需内容没有缺失。结论：[input.md](input.md#opentp1)。

- `reference/hitachi/` 中没有 OpenTP1 手册，只有 COBOL2002 的语言手册和使用指南。
- OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編，3000-3-D55-A0（2024 年 4 月，TP1/Server Base 07-60）：HTML 页面 PCBL0001 至 PCBL0216，位于 <https://itpfdoc.hitachi.co.jp/manuals/3000/30003D55A0/>，同处有 PDF `A03D55A0.PDF`，本地保存为 `reference/hitachi/3000-3-d55-a0.pdf`（SHA-256 89d458db0a52a0ea8df45f7d03876f7cf85890433d18dbd2b3209e0b562c58d5）。
- 同一网站上的旧版：3000-3-D55-90（2023 年 7 月，`30003D5590/A03D5590.PDF`）、3000-3-D55-50（`30003D5550/c3D5550.PDF`），以及 2010 年的英文版 3000-3-D55-30(E)（`30003D5530e/PCBL0001.HTM`）。引用的是最新的日文版。
- COBOL 参考手册把 `CBLDCMCF` 的 `SEND`、`REPLY`、`SENDRECV`、`SENDSYNC`、`RECVSYNC` 和 `RESEND` 的格式指向协议手册（PCBL0088）。找到了：OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編，3000-3-D70-50（2024 年 4 月），HTML TCPI0001 至 TCPI0217，位于 <https://itpfdoc.hitachi.co.jp/manuals/3000/30003D7050/>，PDF `A03D7050.PDF`，本地保存为 `reference/hitachi/3000-3-d70-50.pdf`（SHA-256 e5f56a08144f69a45bd916540ef7e9ebae1494683a53612d17628472c954cbec）。AIX 版是 `30003D7020/c3D7020.PDF`。
- 没有下载的，因为只有使用这些协议的程序才需要：OSI TP 等其他协议的手册，以及含用户服务定义语法的 OpenTP1 システム定義（改由描述指出每个服务的程序）。

<a id="invalid-zoned-search-terms"></a>

## IBM 和 Micro Focus：字符不是数字的数

2026-12-17 在网上查找 IBM 和 Micro Focus 如何处理这类数时用的检索词。找到的内容：[compatibility.md](compatibility.md#字符不是数字的数)。

- "Enterprise COBOL zoned decimal invalid zone ignored arithmetic PACK S0C7 only digit nibble"
- "Micro Focus COBOL NOCHECKNUM invalid numeric data zoned decimal behavior spaces treated as zero"
- "Enterprise COBOL ZONEDATA option zone bits ignored PACK instruction invalid zone migration V4 V5"
- "z/Architecture Principles of Operation PACK zone fields ignored not checked for valid codes"
- "Micro Focus COBOL incompatible data numeric display item non-numeric characters result undefined 163"
- "Visual COBOL CHECKNUM directive invalid numeric data default behavior without CHECKNUM spaces in PIC 9 field"
- "F run-time switch CHECKNUM intermediate code invalid numeric data 163 rocketsoftware"
- "Micro Focus COBOL native code numeric display invalid data zone ignored arithmetic gnt space x"20" treated as zero without SPZERO"
- "Enterprise COBOL zoned decimal X'40' space arithmetic S0C7 or not zone ignored ADD MOVE PIC 9 spaces data exception"

<a id="ibm-rest-of-area"></a>

## IBM：READ 之后记录区的其余部分

`READ` 读到比记录区短的记录后，记录区其余字节的内容，IBM 的手册和支持页面都没有给出。凡提到的都说是未定义（undefined），从 1983 年的 OS/VS COBOL 到 Enterprise COBOL 6.4 都一样，所以 `run.files.rest-of-area = "undefined"` 保持不变。检索于 2026-12-22（T0107）。

决定：使用这些字节的程序继续拒绝。用户在扩大检索和检查下面 14 个 NIST 程序之后，于 2026-12-22 作出这一决定；这些程序中没有一个让这些字节决定 PASS 或 FAIL。

- ANSI X3.23-1985，READ 通用规则 13（p. VII-47）。
- ISO/IEC FCD 1989:2001，B.2 第 39 项（p. 701），以及 ISO/IEC CD 1.2 1989:20xx（2009），A.2 第 42 项（p. 728）：明确未定义。

手册原文（各版 Language Reference 的 READ 中都是同一句）：

| 手册 | 页 | 原文 |
| --- | --- | --- |
| IBM VS COBOL for OS/VS，GC26-3857-3（1983） | p. 148 | "only those data items within the range of the current record are replaced; data items stored beyond that range are undefined" |
| COBOL for VSE/ESA 1.1 Language Reference，SC26-8073-02 | p. 295 | 同上 |
| COBOL for OS/390 & VM 2.2 Language Reference，SC26-9046-04 | p. 344 | 同上 |
| Enterprise COBOL 3.2，SC27-1408-01；3.4，SC27-1408-03；4.1，SC23-8528-00；4.2，SC23-8528-01 | pp. 351、402、415、424 | 同上（"Multiple record processing"） |
| Enterprise COBOL 5.2、6.1、6.2、6.3 | pp. 404、359、379、401 | 同上，另有 "When a shorter record is read, the content of the remaining record area is undefined" |
| Enterprise COBOL 6.4，SC27-8713-03 | p. 426 | 同上，并有最后 10 个字节为 "?" 的例子："The "?" characters are undefined characters in input area" |
| Enterprise COBOL 6.4，SC27-8713-03 | p. 429，"READ statement notes" | "the portion of the record area that is to the right of the last valid character read is undefined"；READ 失败后 "the contents of the associated record area ... are undefined" |
| COBOL/400 V3R0M5 Reference；ILE COBOL 7.3 Language Reference，SC09-2539-09 | pp. 328、384 | 与 OS/VS COBOL 相同 |

说法一致的其他 IBM 资料：

- Enterprise COBOL 6.4 Programming Guide，SC27-8714-03，"VLR"（p. 423）：同一句；在 VLR(STANDARD) 下程序 "can add code to test for FS=04 to avoid accessing undefined data in a record"。
- 同一手册 "Optimizing buffer and device space"（p. 10）：文件不是 EXTERNAL、不在 SAME RECORD AREA 中、也没有用 AWO 编译时，"the data in the record area is not guaranteed to be accessible by the program (storage undefined)"。
- Enterprise COBOL 6.4 Migration Guide，GC27-8715-03，"Variable length records - wrong length READ"（p. 204）：引用 1985 年标准（"the portion of the record area which is to the right of the last valid character read is undefined"），并说 VS COBOL II、COBOL/370 和 COBOL for MVS & VM 实现了这一逻辑（状态 04），装了某些 APAR 修正的除外。
- 技术说明 swg21242182 "ABEND0C4 When MOVING Fixed Area from FD After READ of Variable-Length Record"（Enterprise COBOL 3.4 到 4.2、COBOL for OS/390 & VM、COBOL for VSE/ESA）：公开的只有摘要，其余要 IBM 登录。
- 技术说明 swg21515326 "Excess CPU Usage When Using READ ... INTO on Variable-Block (VB) QSAM Files"：`READ ... INTO` 把读到的记录 "from the file buffer to the work area. Then the remainder of the work area is padded with blanks"。这说的是 INTO 的数据项而不是记录区，与 Cobaltite 的做法一致。
- 唯一的例外是行顺序文件，填空格（Programming Guide 6.4 第 11 章 "Reading records from line-sequential files"；规则中已有）。

检索无结果：

- `reference/ibm`：全部 Language Reference 与 Programming Guide（4.2 到 6.4）、6.4 Migration Guide、COBOL/400 和 ILE COBOL：只有 "undefined"。
- publibfp.dhe.ibm.com：`igy3lr10.pdf`（3.2）、`igy3lr30.pdf`（3.4）、`igy3lr40.pdf`（4.1）、`igylr205.pdf`、`igypg205.pdf`、`igymg202.pdf`（COBOL for OS/390 & VM 2.2），均已取得（HTTP 200）；public.dhe.ibm.com `s390/zos/vse/pdf3/manuals/sc268073.pdf` 和 `sc268072.pdf`（COBOL for VSE/ESA）：只有 "undefined"；各 Programming Guide 对记录区其余部分只字未提。
- bitsavers（mirrorservice.org）`pdf/ibm/370/OS_VS/cobol/`：取得 GC26-3857-3；该目录没有 VS COBOL II 和 COBOL for MVS & VM 的手册。`pdf/ibm/370/DOS_VS/cobol/` 只有 DOS/VS COBOL 的书。
- VS COBOL II Application Programming Language Reference（GC26-4047）和 COBOL for MVS & VM Language Reference（SC26-4769）：IBM 服务器和 bitsavers 上都没有；SC26-4769-04 只有 Scribd 上的上传，程序无法取得。
- IBM Support：APAR PH17873（SAME RECORD AREA 中的变长排序记录错位 4 字节）讲的是缺陷，与记录区其余部分无关。"COBOL for OS/390 & VM documentation library" 页面给出了上面的 PDF 链接。
- Wayback Machine：`web.archive.org/web/2012/http://www-01.ibm.com/support/docview.wss?uid=swg21242182` 和 `www-1` 主机返回 404；`www.ibm.com` 的那个重定向到 IBM 登录页；CDX 检索返回 "Temporarily Offline"。
- 网页检索："VS COBOL II" "Application Programming Language Reference" GC26-4047；"COBOL for MVS & VM" "Language Reference" SC26-4769；IBM Enterprise COBOL READ variable-length record shorter remaining bytes record area technote。

### 扩大检索（T0129）

COBOL 手册之外也没有任何资料规定这些字节。标准把它们列为明确未定义（explicitly undefined），而不是由实现者定义（implementor-defined），所以 IBM 无须写明；QSAM 和 VSAM 只是搬动记录或指向缓冲区中的记录；涉及这些字节的 14 个 CCVS85 程序中，也没有一个让它们决定 PASS 或 FAIL。`run.files.rest-of-area = "undefined"` 保持不变（见上面的决定）。检索于 2026-12-22（T0129），语种为英、日、德、法、中。

标准：

- ANSI X3.23-1985（FIPS PUB 21-2），Sequential I-O，READ，通用规则 13（p. VII-47）："the portion of the record area which is to the right of the last valid character read is undefined"（扫描件识别为 "to be right"）。
- 同一标准 "Undefined Language Element List" 第 (14) 项（p. XVII-97）："The contents of any data items which lie beyond the range of the current data record are undefined at the completion of the execution of the READ statement." 它指向 READ 通用规则 6（p. VII-45：多个记录描述共用一个记录区），而不是规则 13；1985 年的列表中没有一项引用规则 13。1.6 节（p. I-9）：允许出现这种情况的程序 "may nevertheless be a conforming program, although the resultant execution is not defined by Standard COBOL"。
- ISO/IEC FCD 1989:2001，14.10.29 READ 通用规则 13（p. 504），以及 B.2 "Undefined language element list" 第 39 项（p. 701），该项直接引用通用规则 13。不在 B.1（实现者必须写明的 implementor-defined 列表）中。
- ISO/IEC 1989:20xx CD 1.2（2009 年，2014 版的草案），14.9.29 READ 通用规则 13（p. 535），以及 A.2 第 42 项（p. 728），该项直接引用通用规则 13；不在 A.1 中。3.4 节（p. 7）："the resultant execution is not defined by standard COBOL"。
- ISO/IEC 1989:2014 和 2023：这里只有样章（目录），正式文本由 ISO 出售。

CCVS85 本身：按 IBM 规则使用这些字节的 14 个程序中，没有一个让它们决定 PASS 或 FAIL。每一处使用都属于以下之一：信息测试、从不比较的复制、向更短数据项的 MOVE，或测试接受两种状态的 `REWRITE`。2026-12-22 在 `../koopa/testsuite/cobol85` 中检查；数字为 `.CBL` 文件的行号。

| 程序 | 这些字节决定 PASS/FAIL 吗？ | 行 |
| --- | --- | --- |
| SQ107A | 否：信息测试。`IF SQ-VS7-RECNO` 只选择备注 "MAXIMUM RECORD SIZE WRITTEN" 或 "NO DEFINITE CONCLUSION POSSIBLE" | 节 637–703；IF 649、669、691 |
| SQ218A | 否：同样的信息节（`SQ-VS6-RECNO`）。0001 节对短记录只看前 120 个字节（489–496） | 628–694；IF 640、660、682 |
| SQ219A | 否：同上 | 631–697；IF 643、663、685 |
| SQ220A | 否：同上（`SQ-VS7-RECNO`） | 649–715；IF 661、681、703 |
| SQ221A | 否：同上 | 646–712；IF 658、678、700 |
| SQ222A | 否：同上 | 630–696；IF 642、662、684 |
| SQ223A | 否：同上 | 640–706；IF 652、672、694 |
| SQ224A | 否：只是复制。每次 READ 之后，`MOVE SQ-VS7R1-FIRST TO VAR-RECORD-18-2048` 复制全部 2048 个字符。测试只比较 `RECORD-LENGTH` 与计数（490）；副本被 `READ ... INTO`（504）覆盖，从不比较 | 484–493、504 |
| IX105A | 否：信息测试。读到短记录 KEY00010、KEY00100 和 KEY00071 之后，`IF REC-NUMBER-1B/2B/3B` 只设置 COMPUTED-A 和 SHORT-SW，备注为 "INFO ONLY-SEE PROGRAM"；SHORT-SW 只选择文字（579–581、717–721、860–864）。PASS 测试读的是长记录（574、712、802、855） | 536–552、676–692、819–835 |
| RL106A | 否：信息测试。读到短记录 10、5、6 和 2 之后，`IF REC-NUMBER-4B/5B/6B` 只把 COMPUTED-A 设为 "FIXED LENGTH RECORDS"。PASS 测试读的是长记录 7 和 12（755、804） | 570–587、660–691、769–791 |
| IX217A | 否：只是复制。读到短记录 26–50（200 个字符）之后，`MOVE IX-VS1R1-F-G-240 TO FILE-RECORD-INFO (1)` 把第 201–240 字节放进 ALTERNATE-KEY2 和填充项；测试只比较 `XRECORD-NUMBER`（662、672） | 655–675 |
| IX121A | 否：只是写出。五次 READ 240 个字符的记录之后，`REWRITE IX-VS2R1-F-G-280` 写出 280 个字符，其中 241–280 从未赋值。测试在状态 00 或 44 时都通过（743–746），之后也没有程序再读这个文件 | 734–756 |
| RL207A | 否：向更短数据项的 MOVE。记录 1–10 有 120 个字符（RL206A 407–418），`MOVE RL-FD1R1-F-G-140 TO FILE-RECORD-INFO-P1-120 (1)` 只用到这些字符。较长的 MOVE（701、747、793、856、919）读的记录至少一样长；948–1062 不会执行到（947 跳到 CCVS-EXIT）。自 [compatibility.md](compatibility.md) 的 MOVE 规则起可以运行 | 444、521、657 |
| RL209A | 否：向更短数据项的 MOVE。记录 1–250 有 120 个字符；测试比较 `XRECORD-NUMBER`（448）。自 MOVE 规则起可以运行 | 438 |

因此 12 个程序继续被拒绝，RL207A 和 RL209A 可以运行。

SQ224A 为什么用到记录区的其余部分：它用一个最大长度的数据项 `SQ-VS7R1-FIRST PIC X(2048)`（第 74 行）描述记录，读取时把这个数据项整体 MOVE 到工作副本，正好是第 437 行写出的反向操作。`MOVE` 取发送项的全部字符，所以对第一条 18 个字符的记录，它取了 READ 没有给出的 2030 个字节。

信息测试问的是：写短记录时，实现是否写出整个记录区。SQ107A 在其节中明说了这一点（"THIS SECTION CHECKS IF THE ENTIRE RECORD AREA IS WRITTEN ON THE MASS STORAGE DEVICE WHEN A SHORT RECORD IS WRITTEN"）；这些字节存在时，RL106A 打印 "FIXED LENGTH RECORDS"，IX105A 打印 "LONG RECORD CREATED"。两种结果都被接受。

- CCVS85 User Guide 2.0 版（1986，NTIS PB89151310，161 页）：National Technical Reports Library 只给出摘要，没有全文。

COBOL 之下的数据管理（z/OS DFSMS）：

- z/OS 2.1 DFSMS Using Data Sets，SC23-6855-02，第 21 章 "Queued Access Method"（p. 348）："Move Mode. The system moves the record from a system input buffer to your work area"；"Locate Mode. The system does not move the record. Instead, the access method macro places the address of the next input or output buffer in register 1." p. 352："the record address returned from the most recent GET macro remains valid until you issue the next GET"。对短记录之后的字节只字未提。
- z/OS 2.1 DFSMS Macro Instructions for Data Sets，SC23-6852-01，GENCB--RPL，AREA（p. 46）："a work area to and from which VSAM moves a data record"（OPTCD=MVE），或在 OPTCD=LOC 时 "the address of a data record within the I/O buffer"。对工作区其余部分只字未提。
- COBOL 用哪种方式：COBOL for OS/390 & VM 2.2 Programming Guide（SC26-9049-05，p. 12）和 Enterprise COBOL 4.2 Programming Guide（p. 13）："The APPLY-WRITE ONLY clause can cause input files to use a record area rather than process the data in the buffer." 6.4 的指南（p. 10，见上）说法相同，其 SYSADATA 符号记录有 "Locate mode" 标志（Table 139，p. 935）。因此输入文件通常在缓冲区中处理。至于短记录之后的字节就是缓冲区中那里的内容，这是我们从 6.4 指南的 "storage undefined" 推断出来的，没有任何手册这样说，也没有任何文档描述这些字节。
- Enterprise COBOL 6.4 Performance Tuning Guide，SC27-9202-02（"AWO" p. 16；"Using QSAM files" p. 57；"QSAM buffers"）：只讲速度和缓冲区位置。
- Enterprise COBOL 6.4 Programming Guide "File-definition (FD) storage"（p. 592）：每次调用程序时 FD 存储 "is allocated and available in its last-used state"。说的是调用，不是 READ。

Language Environment：

- Enterprise COBOL 6.4 Programming Guide "Location of data areas"（p. 41）：RENT 程序的 FD 记录区分配在哪里由 DATA 选项和 HEAP 运行时选项决定；只涉及位置。
- LE 的 STORAGE 运行时选项（z/OS LE Programming Reference，`ceea500/clstora.htm`，经检索找到；ibm.com/docs 对 curl 返回 403）在分配或释放时设置堆存储。Migration Guide 6.4 说某些情况下（跨块文件）它不能初始化 WORKING-STORAGE。两者都没有涉及 READ。

同一批 IBM 手册的其他语言版本（IBM Docs 6.4，`rlpsreada.html` 和 `rlpsreade.html`，用 WebFetch 读取；PDF `ibm.com/docs/{ja,de,fr,zh}/SS6SG3_6.4.0/pdf/lrmvs.pdf` 返回 403）：

- 日语："短いレコードが読み取られると、残りのレコード域の内容は未定義になります。" 日语 PDF 也一样：Enterprise COBOL 6.1 言語解説書，SC43-3031-04（publibfp `c4330314.pdf`），pp. 450、451、454；Enterprise COBOL 3.1 言語解説書，SC88-9117-00（`c8891170.pdf`），p. 372："この範囲を超えて格納されているデータ項目は定義されていません。"
- 德语："Datenelemente, die außerhalb dieses Bereichs gespeichert sind, sind nicht definiert."；"Das "?" Zeichen sind nicht definierte Zeichen im Eingabebereich."；READ 注意事项："der Teil des Satzbereichs, der sich rechts vom letzten gültigen gelesenen Zeichen befindet, nicht definiert"。
- 法语："la partie de la zone d'enregistrement située à droite du dernier caractère valide lu n'est pas définie."；"Le "?" sont des caractères non définis dans la zone de saisie."
- 中文："读取较短的记录时，未定义其余记录区域的内容。"；"如果读取的当前记录的长度小于 file-name-1的记录描述条目指定的最小大小，那么未定义上次读取的有效字符右边的记录区域部分。"

APAR 和其他 IBM 页面（都是缺陷或其他主题）：

- APAR PI95094（Enterprise COBOL 6.2，2018）："Extraneous garbage characters are seen in the output after a READ INTO of a variable length file"，条件是 INTO 数据项比最大记录长：INTO 填充的编译器缺陷，已修正；与记录区无关。
- APAR PH08300 和 PH19230（6.2、6.3）：SAME RECORD AREA 中的变长排序记录错位 4 字节；PH60896（6.4）：对变长排序文件 RETURN 得到意外字符。都是缺陷。
- APAR PI63286（V5）：越过 PIC X(1) 连接节数据项的引用；与文件无关。
- IBM Ideas COBOLVUE-I-60：V5.1 对长度不符的读取给出状态 04；兼容开关已在 5.1.1 的 2014 年 9 月 PTF 中提供。对内容只字未提。
- COBOL Set for AIX Programming Guide（SC26-8423-03）和日语 COBOL for AIX 3.1 プログラミング・ガイド（SC88-5744-00）：没有相关内容。

论坛，仅作线索：

- IBM-MAIN（listserv.ua.edu）：档案检索需要登录。
- Broadcom 知识文章 53830（Easytrieve，不是 IBM COBOL）：缓冲区不清空，短记录会显示之前记录的字节。属于其他厂商的产品，不是 IBM COBOL 的证据。
- 检索找到的 tek-tips 和 community.ibm.com 帖子：未引用任何 IBM 文档。

网页检索：DFSMS Using Data Sets QSAM GET move mode locate mode "work area" variable-length record；Enterprise COBOL 言語解説書 READ ステートメント 短いレコード 残りのレコード域 未定義；"Mehrere Sätze verarbeiten" OR "Satzbereich" READ Enterprise COBOL "nicht definiert"；ibm.com/docs cobol-zos 6.4 "Multiple record processing" "undefined characters in input area"；IBM-MAIN COBOL READ variable length record short record "record area" garbage locate mode buffer；Language Environment STORAGE heap_alloc_value COBOL FD record area；"COBOL for AIX" OR "COBOL for Linux on x86" Language Reference READ "remaining record area"；"VS COBOL II" "Application Programming Guide" SC26-4045（未找到）；CCVS85 "NO DEFINITE CONCLUSION POSSIBLE" user guide。

已下载到 `reference/ibm/`（待在 README 和 SHA256SUMS 中登记）：`zos-2.1-dfsms-using-data-sets-sc23-6855-02.pdf`（publibfp `dgt3d402.pdf`）、`zos-2.1-dfsms-macro-instructions-for-data-sets-sc23-6852-01.pdf`（publibz `dgt3d501.pdf`）、`enterprise-cobol-6.1-language-reference-ja-sc43-3031-04.pdf`、`enterprise-cobol-3.1-language-reference-ja-sc88-9117-00.pdf`、`enterprise-cobol-6.4-performance-tuning-guide-sc27-9202-02.pdf`（`igy6tg40.pdf`），以及 `support/apar-PI95094.html`、`apar-PH19230.html`、`apar-PH08300.html`、`apar-PH60896.html`。

<a id="mf-xml-extensions"></a>

## Micro Focus：XML 扩展的副本

没有资料给出 `lixmlall.cpy`、`lixmlrpl.cpy` 和 `lixmldef.cpy` 的文本或 xmlif 的入口点。结论：[compatibility.md](compatibility.md#xml-和-json)。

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

没有资料能解决 Micro Focus 的 `XML PARSE` 和 `XML GENERATE` 的四个未决点（原生代码中 `XMLSS` 的引用；`hex.` 元素中字母的大小写；空元素；接收项不是 national 时的声明，以及以 `xml` 开头的名字）。结论：[compatibility.md](compatibility.md#micro-focus-的-xml)。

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

<a id="xml-json-registry"></a>

## XML 和 JSON：登记表中的点

IBM 关于 XML 的页面没有说明在 `DECIMAL-POINT IS COMMA` 时 `XML GENERATE` 写出哪种小数点，所以带小数的数字仍被拒绝（`UXJ010`）。结论：[unspecified-behaviour.md](unspecified-behaviour.md#已登记的点)。

查过的地方（2026-12-24）：

- Enterprise COBOL 6.4 的 Language Reference（`reference/ibm/enterprise-cobol-6.4-language-reference.pdf`）：`XML GENERATE` 及其“Operation of XML GENERATE”（第 479–488 页）没有提到该子句。`JSON GENERATE` 则说小数点“regardless of whether the DECIMAL-POINT IS COMMA clause is specified”都是句点。
- Enterprise COBOL 6.4 的 Programming Guide：第 38 章“Producing XML output”（第 663–676 页）既没有提到该子句，也没有提到小数逗号。

该领域的其他点依据已有的检索记录：[XML 的四个未决点](#mf-xml-four-points)，以及 [compatibility.md](compatibility.md#xml-和-json) 中“XML 和 JSON”“Micro Focus 的 JSON”“Micro Focus 的 XML”各节。

<a id="mf-copy-formats-icons"></a>

## Micro Focus：COPY 格式 2 至 4 的方言图标

没有找到格式 2 至 4 的 `COPY` 的框或图标。结论：[compatibility.md](compatibility.md#源程序中的选项)。

除这里的手册以外还查过的（2026-12-17）：

- 网上，检索词 "Micro Focus COPY statement PREFIXING Hitachi format 2 dialect icon" 和 "Micro Focus COBOL COPY DISJOINING JOINING Fujitsu syntax directive"。
- microfocus.com 上找到的页面由脚本填充，下载时什么也不显示。
- Wayback Machine 当时离线。

<a id="mf-directives-13-15"></a>

## Micro Focus：级别 13 至 15 的指令列表

没有找到级别 13 至 15（Net Express 5.1 WS2 至 6.0 SP1、Visual COBOL R1）的指令列表。结论：[compatibility.md](compatibility.md#源程序中的选项)。

在 Wayback Machine 中（其 CDX，2026-12-17）：

- `sx50` 和 `sx40sp2` 有 `cy…` 页面，但没有 `cyadir.htm`。
- `sx40` 和 `sx60` 只有目录（`cytocc.htm`，以及 `sx40` 的 `cypubb.htm`）。
- `nx31`、`nx40`、`nx51`、`nx60` 和 `sx40sp1` 都没有。
- supportline.microfocus.com 的 `nx50` 和 `sx51` 回答 "Temporarily Offline"。

<a id="mf-oo-invoke-on-exception"></a>

## Micro Focus：INVOKE 的 ON EXCEPTION

查过的 Micro Focus 的全部格式中都没有 `INVOKE` 的 `ON EXCEPTION`。结论：[compatibility.md](compatibility.md#micro-focus-的面向对象-cobol)。

- Object COBOL 4.1 和 Net Express 3.x、4.0 的图，以及 Net Express 5.0 的书都得不到。

<a id="mf-oo-nilobject-storingobjects"></a>

## Micro Focus：NilObject 的 storingObjects

没有页面说明 NilObject（clnill0b）的 `storingObjects` 返回什么（2026-12-17）。结论：[compatibility.md](compatibility.md#micro-focus-的面向对象-cobol)。

- Server Express 2.0 有同样的页面。
- 这里其他的书在类页面以外没有提到这个方法。
- 网上检索和 Wayback Machine（2026-12-17）没有找到别的副本。

<a id="mf-oo-filename"></a>

## Micro Focus：其他版本中 Filename 的页面

其他版本的 Filename 页面没有说明更多内容。结论：[compatibility.md](compatibility.md#micro-focus-的面向对象-cobol)。

- Server Express 2.0 的页面相同，但没有 `withLengthValue` 和 `withName` 的那两页。
- Server Express 2.2（books/clflnm*）、5.0 和 5.1 的页面在 amc 网站上（www.amc.rocketsoftware.co.jp/manuals/SE22、SE50、SE51），逐字相同。

<a id="mf-oo-dictionary-order"></a>

## Micro Focus：Dictionary 的条目顺序

没有页面说明 Dictionary 的条目顺序。结论：[compatibility.md](compatibility.md#micro-focus-的面向对象-cobol)。

为找到顺序或不依赖顺序的用法而查过的：

- Server Express 2.0、4.0 SP2、5.0 和 5.1 中该类的页面（cldict00、cldict03、cldict0c、cldict0e、cldict0k、cldict0m、cldict0n、cldict11、clcoll0i 和 clvalu00 逐字相同）。
- 面向对象编程指南中的 "Collection Frameworks" 和集合教程（opfwcl、opcolu），其中的三账户字典发送 `do`，没有说明顺序。

<a id="mf-ms-web-search"></a>

## Micro Focus：指令 MS

关于没有 `UPDATE` 的数值字段、`FROM` 和 `TO` 同时使用、`BACK` 和 `FORE`，或改变 `COMP-0` 的东西，都没有找到。结论：[compatibility.md](compatibility.md#源程序中的选项)，指令 `MS`。

2026-12-17 在网上查过：

- `Micro Focus "MS" directive ACCEPT numeric field without UPDATE spaces initial display "Microsoft COBOL"`（Visual COBOL 2.3 至 6.0 的 HRLHLHDMSO01U909、Reuze 6.0 的 lhdmso01、Mainframe Express 2.5 的 atamso，用词都相同）。
- `Micro Focus ACCEPTREFRESH screen section field FROM and TO "USING" ACCEPT directive`（2.3 至 4.0 的 HRCDRHCDIR10 和 Reuze 的 rhcdir10，只有 `USING` 和 `TO`）。
- `COBOL "DISPLAY" "WITH BACK" "FORE" color Microsoft COBOL OR "Micro Focus" screen BACK FORE phrase`（只有 `BACKGROUND-COLOR` 和 `FOREGROUND-COLOR`，属于 Micro Focus、ACUCOBOL-GT 和 isCOBOL）。
- `Micro Focus "COMP-0" "S9(5)" OR "S9(4)" "Microsoft COBOL" USAGE two-byte signed binary MS directive`（3.0 至 9.0 的 HRLHLHDMSO01U906，`S9(4)`）。
- 没有改变什么。

<a id="mf-noans85-iso2002"></a>

## Micro Focus：NOANS85 和 ISO2002 的文件状态

没有页面描述 `NOANS85` 和 `ISO2002` 给出的文件状态。结论：[compatibility.md](compatibility.md#源程序中的选项)。

2026-12-17 又查了一次，没有更多发现：

- Server Express 4.0 SP2（fhscod、emfsta、fhfsta）、1.0 和 2.0 以及 Object COBOL 4.1 的状态表，其中 ANSI'74 一列在 14 以及从 30 起是空的。
- Net Express 5.0 中关于 VS COBOL II 的一章（lhdvsc01），只列出了代码。
- 网上（microfocus.com、Rocket 社区），检索 `NOANS85` 搭配 "ANSI'74" 和 "file status"，以及 `ISO2002` 搭配 `RETURNING` 和 "file status"。

<a id="mf-refused-directives-web"></a>

## Micro Focus：因书里说得不够而拒绝的指令

2026-12-17 在网上检索了 `COBFSTATCONV`、`HOSTFD`、`INDD`、`OUTDD`、`BS2000`、`SWITCH-TYPE"3"`、`ARITHMETIC"OSVS"`、`PERFORM-TYPE"MVS"`、`RTNCODE-TYPE` 和 `DPC-IN-DATA`。找到的内容和结论：[compatibility.md](compatibility.md#源程序中的选项)。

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

[tools/mf-manuals](../../tools/mf-manuals/README.md) 的下载已经结束：Wayback Machine 里这些书再没有别的内容。下载来的书对尚不清楚的运行时规则（[semantic-rules.md](semantic-rules.md#运行时规则)）没有新的说明；只有一个版本的一个数字不同。检查于 2026-12-21。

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

<a id="mf-cobsql"></a>

## Micro Focus：COBSQL，由编译器运行的预编译器

手册说明了 `PREPROCESS(cobsql)` 如何与 Pro\*COBOL 配合，只留下少数几点没有说。搜索于 2026-12-21 和 2026-12-22。结论：[compatibility.md](compatibility.md#cobsql-of-micro-focus)。

搜索的地方：

- `reference/micro-focus/`：Visual COBOL 和 Enterprise Developer 的所有版本（3.0 到 12.0，日文和英文）、日文 Enterprise Developer 2.1 到 2.3、Net Express 3.0 到 5.1、Server Express 2.0 到 5.1 和 Object COBOL 4.1 都有 COBSQL 的页面。参考节点的英文页面（PREPROCESS(cobsql)、COBSQL 选项、CSQL 消息）原本就在。
- 整章 COBSQL 合在一页（`BKDBDBCSQL`）的只有日文 Enterprise Developer 2.1 到 2.3。从 3.0 起这一章拆成多页，这些页没有下载过。
- docs-be.rocketsoftware.com 的 bundle `visualcobolvs_ug_120`（Visual COBOL 12.0 for Visual Studio）：2026-12-22 通过 `/api/bundle/<bundle>/page/<page>` 取得该章 13 页，保存在 `reference/micro-focus/visual-cobol-12.0-en/`（`sources.tsv`）。这些页是：COBSQL (Known Issues)、COBSQL、Setting the COBSQL Preprocessor and Compiler Directive Options、Building COBSQL Applications、Troubleshooting、Using the CP Preprocessor、Oracle Considerations、Migration and Development、Oracle 8 and Rocket COBOL、Database Access Preprocessors、Migrating Pro\*COBOL Applications to OpenESQL with ADO.NET，以及 COBSQL 的两页 SQLCA。
- Oracle：Pro\*COBOL Developer's Guide 26ai（G44201-03，附录 F.1.4 "The COBSQL Command"）、Pro\*COBOL Getting Started, Releases 9.2 and 1.8.77 for Windows（A96113-04，2-3 和 2-4）、Programmer's Guide 10.2（3-12）和 26ai（3.5，失败程序的事务会被回滚）。
- 历史：Object COBOL 4.1（1996，`fhorac.htm`，"Interface to Oracle DBMS"）已经提到 COBSQL。Server Express 2.0 的 COBSQLTYPE 有 ORACLE、SYBASE 和 INFORMIX-NEW，Server Express 4.0 SP2 增加了 ORACLE8。
- GnuCOBOL（cobc 3.2，2026-12-22 实测）：`$SET X=1` 和 `$SET CSQLT=ORA NOSEG` 在 `-std=default` 和 `-std=mf` 下都报 "syntax error, unexpected ="，什么都不编译。所以 GnuCOBOL 的 `$SET` 中的 `NAME=value` 也被拒绝。

没有说明的几点：

- `$SET` 中能否写 UNIX 示例里的 `==`（`cob -C "p(cobsql) csqlt==ora …"`）。页面只在 `cob` 命令行中写 `==`。目前拒绝。
- `$SET` 中的 Pro\*COBOL 选项与命令行和 `pcbcfg.cfg` 中的选项的先后：没有页面比较它们。
- COMP 默认转成 COMP-5 是否取决于 Pro\*COBOL 的选项 COMP5。MAKESYN 的页面没有说；KEEPCOMP 的页面提到 `comp5=yes`；CP 的页面说有 `comp5=yes` 时由 MAKESYN 转换 SQLCA。它还取决于 DECLARE_SECTION 和 MODE=ANSI，二者把转换限于 Declare Section（wsr1742952511382）；有 `comp5=yes` 时 BINARY 项也被转换（znh1742952511316）。Oracle 的指南说用 COBSQL 时 MAKESYN“自动提供”（Pro\*COBOL 26ai，F.1），与 MAKESYN 页面（fcx1742952535182）所说的默认既不设 MAKESYN 也不设 NOMAKESYN 不一致。COMP5 由台账 T0069 研究。
- 嵌套程序：Known Issues 页面拒绝它们，但同一版本的 Migration and Development 讲了如何把它们迁移到 Pro\*COBOL 8。
- 没有 CSTOP 时 Micro Focus 运行时在异常结束时做什么：没有说明。Oracle 会回滚失败程序的事务（Pro\*COBOL 26ai，3.5），但 Cobaltite 的每条路径（Rust 的 ODPI-C、Java 的 JDBC、描述）是否这样做还没有测试，所以在测试证明之前计划拒绝 CSTOP。

<a id="plsql-number-arithmetic"></a>
## PL/SQL：NUMBER 的运算和 Oracle Database Free 23.26 的报错

Oracle AI Database 26ai Free（23.26.4）有一些手册没写、或写得不同的行为。解释器以手册为准，手册没写时以实测为准；手册有结论而 Oracle 做得不同的用例标了 `oracle = false`（crates/cobaltite-plsql/tests/cases/number.toml）。

### 每条错误的 `Help:` 行

- 每条错误消息末尾都有一行 `Help: https://docs.oracle.com/error-help/db/ora-NNNNN/`，NNNNN 是消息里第一个 ORA 码。ODPI-C 拿到的消息里有这一行；消息前 70 字节够长时 SQLERRMC 里也有（apps/cobaltite-cli/tests/oracle/plsql.cbl）。
- 查过的：PL/SQL Language Reference 23 第 3 章和第 12 章；Pro*COBOL Programmer's Guide 26（只有指向 docs.oracle.com/en/error-help/db/ 的链接）；Database Reference 26 的 `ERROR_MESSAGE_DETAILS`（该参数加的是出错值的细节，例如 ORA-01722 的 ORA-03302，不是这一行）。没有手册写这一行。
- 在 Free 23.26.4 上 `ALTER SESSION SET ERROR_MESSAGE_DETAILS = OFF` 去不掉这一行（2026-12-19 试过）。
- 解释器在 23 版和 26 版写出这一行；19 版和 21 版没有（[PL/SQL：19、21、23 和 26 版](#plsql-versions)）。RAISE_APPLICATION_ERROR 的错误 -20000 到 -20999 没有这一行（实测）。

### 结果绝对值 ≥ 1.0×10^126

- 手册："If you specify an arithmetic expression whose value has an absolute value greater than or equal to 1.0 x 10^126, then Oracle returns an error"（SQL Language Reference 23，NUMBER Data Type，2-12；SQL Language Reference 26 同；SQL Language Reference 21，NUMBER Data Type）。PL/SQL Language Reference 21、23、26 没有不同的说法：NUMBER Data Types、Arithmetic Operators、PLS_INTEGER and BINARY_INTEGER Data Types 都没提这个范围。
- Free 23.26.4 实测（2026-12-19）：
  - SQL：`SELECT 1e125*1e125 INTO X FROM dual` 报 ORA-01426 numeric overflow。
  - PL/SQL 局部变量不报错：`X := 1e125; Y := 100; X := X*Y;`、`9e125 + 9e125`、`1e125 / 1e-5` 都继续执行，异常处理段不运行。值达到 1e126 以上后，用它做的运算结果不对：`(1e125*10)/1e125` 得 1e126 而不是 10，`1e125*10.001` 得 1e126。
  - 恰好 1e126 可以作为 1e125*10 的结果；字面量 1e126 在编译期报 PLS-00569 numeric overflow or underflow，1e-131 为 0。
- 决定（2026-12-19）：结果绝对值 ≥ 1.0×10^126 报 ORA-01426 numeric overflow，与手册和 SQL 一致；恰好 1e126 允许。这样写的用例标了 `oracle = false`。

### `**` 的溢出和分数指数

- 实测：溢出的 `X ** E`（2**1000、10**127、10**126）、`0**-1`、`(-1)**0.5` 报 ORA-06502 PL/SQL: value or conversion error。`2**-1` 和 `2**2**3` 不能编译（PLS-00103）：指数位置只能是一个 primary。
- 分数指数用 exp 和 ln 算，不保证末位正确舍入：Oracle 的 2**0.5 为 1.41421356237309504880168872420969807855（2 的平方根是 ...7857），4**0.5 为 1.999...99，9**0.5 为 3.000...01。解释器用 220 位十进制数字计算 exp 和 ln，并舍入到 NUMBER（2**0.5 为 ...7857，4**0.5 为 2，9**0.5 为 3，在手册的精度以内）；用例舍入到小数点后 30 位（docs/evidence.md，"PL/SQL：数值和数学函数"）。
- 整数指数用平方乘法，每次乘积舍入到 20 对百进制数字。

### 只有实测依据的规则

- 舍入到 20 对百进制数字（40 位十进制），四舍五入且远离零：1/3、2/3，1 + 5e-39 = 1.000...01，1 + 4.9e-39 = 1；乘积保留前 20 对（123456789012345678901234567890123456789 * 12345）。
- 下溢为 0：1e-130/10 = 0。
- MOD(n, 0) = n；MOD 的符号随 n。
- NUMBER(p,s)：四舍五入远离零，同 SQL Language Reference 23 表 2-2；舍入后 ≥ 10^(p-s) 时报 ORA-06502 number precision too large。
- PLS_INTEGER：+、-、* 在 32 位内，溢出报 ORA-01426；/ 和 ** 结果为 NUMBER；MOD 结果为整数；范围内的整数字面量是 PLS_INTEGER；NUMBER 转 PLS_INTEGER 四舍五入远离零，越界报 ORA-01426；SIMPLE_INTEGER 回绕且非空（PLS-00218，赋 NULL 报 PLS-00382）；NATURAL、POSITIVE、SIGNTYPE 越界报 ORA-06502（LR 23 第 4 章表 4-3）。


<a id="plsql-datetime"></a>

## PL/SQL：Oracle Database Free 23.26 上的日期时间和间隔

解释器以 SQL Language Reference 23（2-18 至 2-23，2-66 至 2-72）为准；PL/SQL 做法不同的地方，以及手册没写的地方，在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-19）。用例在 crates/cobaltite-plsql/tests/cases/datetime.toml。

- **PL/SQL 的间隔字面量比 SQL 少。**
  - DAY TO 只有 DAY TO SECOND；`DAY TO HOUR` 和 `DAY TO MINUTE` 报 PLS-00103，期待 SECOND。
  - DAY TO SECOND 只接受 `D H:M:S[.f]`；`'4 5'` 和 `'5:12:10'` 报 PLS-00166。
  - `HOUR TO MINUTE`、`HOUR TO SECOND`、`MINUTE TO SECOND` 用表 2-15 的每个值都报 PLS-00166，所以解释器拒绝它们。
  - 字面量不带精度：`INTERVAL '123' YEAR(3)` 在括号处报 PLS-00103。各字段最多 9 位数字。
- **字面量。**
  - DATE 不带时间，TIMESTAMP 必须带时间（PLS-00166）。
  - 字段可以是一位或两位数字（`DATE '2024-1-3'`）。
  - PLS-00166 报在 DATE、TIMESTAMP 或 INTERVAL 一词的位置。
- **运算。**
  - DATE 加上的天数舍入到最近的秒，四舍五入远离零。
  - DATE − DATE 是秒数除以 86400，类型为 NUMBER。
  - INTERVAL 前加正负号报 PLS-00306。
  - 运算的 PLS-00306 报在左操作数处，比较的报在运算符处。
- **1582-10-15 以前用儒略历。** SQL Language Reference 23 只说 ANSI 日期字面量“必须用公历”（Date Literals，2-66），以及 Oracle 的儒略日从公元前 4712 年起算（Using Julian Days，2-18）。用 `TO_CHAR(d, 'J')` 实测：
  - 1582-10-04 是儒略日 2299160，1582-10-15 是 2299161，所以 `DATE '1582-10-04' + 1` 是 1582-10-15。
  - 1500-02-29 和 1000-02-29 是有效日期（1582 年以前每四年一闰），1700-02-29 不是。
  - 1582-10-05 至 1582-10-14 不属于任何一种历法，作为 DATE 字面量、TIMESTAMP 字面量或经 `TO_DATE` 都变成 1582-10-15。
  - 加月份会原样保留这些日期，儒略日却是别的日子的：1582-09-10 加 1 个月是 1582-10-10，儒略日 2299166，那是 1582-10-20 的儒略日。解释器内部用天数计数，所以拒绝这种情况。
- **公元前的年份拒绝，因为 Oracle 自身在这些年份上不一致。**
  - `DATE '-0001-01-01' + 365` 是 0001-01-01，但 `DATE '0001-01-01' - 365` 是 -0001-01-02。
  - `DATE '0001-01-01' - 366` 和 `- 731` 得到同一个日期，儒略日都是 1720693。
  - -0001-12-31（儒略日 1721057）到 0001-01-01（1721424）之间，儒略日跳了 367。
  - 公元前年份中，-4-02-29 有效，但 -1-02-29、-5-02-29、-4712-02-29 无效。
  - `DATE '-4712-01-01'` 是儒略日 1；再减一天报 ORA-01841；`DATE '-4713-01-01'` 和 `DATE '0000-01-01'` 报 PLS-00166。
  - 查过、都没有讲到这些的资料（2026-12-19）：
    - SQL Language Reference 12.2、19、21、23、26：Using Julian Days、表 2-4（年份“-4712 to 9999 (excluding year 0)”）、DATE Data Type（“January 1, 4712 BC, to December 31, 9999 AD”）。其中的注只说 Oracle 的儒略日用天文纪年，公元前 4713 年记为 -4712。
    - Globalization Support Guide（reference/oracle/dl-nls：Setting Up 19 和 23、Locale Data 附录）：只讲各种历法系统，默认是公历；没有讲公元前日期和历法切换。
    - 旧版 SQL 参考和外部数据类型手册里的 DATE：7 个字节，依次存世纪、年、月、日、时、分、秒（docs.oracle.com：8.1.7 Concepts “Built-In Datatypes”，11.1 SQL Reference “Datatypes”）。Database Concepts 不在 reference/ 里。
- **还没做，目前拒绝：**
  - DATE 加上带秒小数的间隔。
  - INTERVAL 乘除 NUMBER 后不是整月或整纳秒的结果，因为没有手册写怎样舍入。
- **一个取决于语句顺序的 ORA-06502。** 同一个块里，先执行 `S - INTERVAL '5' DAY = INTERVAL '0 0:0:0' DAY TO SECOND - INTERVAL '0 18:47:50' DAY TO SECOND`，再执行 `Y / 7 = INTERVAL '2' MONTH`（Y 是值为 1-2 的 INTERVAL YEAR TO MONTH），会报 ORA-06502。两句单独执行都得 TRUE，顺序反过来也得 TRUE。没有手册写这种行为；解释器给出 TRUE，用例把两句分开测试。

## PL/SQL：Oracle Database Free 23.26 上的转换与格式模型

解释器遵循 SQL Language Reference 23：Implicit Data Conversion（2-59 至 2-61）、格式模型的 Table 2-16 至 2-18（2-84 至 2-101），以及第 7 章的 TO_CHAR、TO_NUMBER、TO_DATE 和 TO_TIMESTAMP。手册没有写的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20）。用例在 crates/cobaltite-plsql/tests/cases/convert.toml 和 datefmt.toml。

- **会话设置取 Oracle Database Free 新会话的值。**
  - NLS_DATE_FORMAT 为 `DD-MON-RR`，NLS_TIMESTAMP_FORMAT 为 `DD-MON-RR HH.MI.SSXFF AM`。
  - 数字字符为 `.,`，货币符号为 `$`。
  - 语言和日期语言为 AMERICAN，日历为 GREGORIAN。
- **实测与手册不同之处。**
  - 不带格式的 NUMBER 的 TO_CHAR 以定点写出最多 100 个字符，而不是 Table 2-16 中 TM9 的 64 个；超过时写成 100 个字符的科学记数形式。
  - Table 2-17 只显示一个空格，实际结果中格式的每个数字位和符号位各占一个空格。例如 `TO_CHAR(0, '99.99')` 为 `'   .00'`。
- **数字格式。**
  - 带 L 而无 NLS 参数时，结果右对齐到格式长度加 10。
  - 带 NLS 参数时，去掉前导空格。
  - EEEE 宽度固定；指数的第三位占去第一个空格：`TO_CHAR(1E+123, '9.9EEEE')` 为 `' 1.0E+123'`。
  - PR 在负数两侧写 `<` 和 `>`，正数后写一个空格。
- **带格式的 TO_NUMBER** 要求文本与格式完全一致。`' 1234.5'` 和 `'1234.5'` 配 `'9,999.99'` 都是不带细节的 ORA-06502。
- **日期时间格式。**
  - 在 PL/SQL 中，不带位数的 FF 写出 9 位，TIMESTAMP(6) 变量也是如此（其值已舍入到 6 位）。
  - 带 FX 时，RR 恰好取两位数字。
  - 不带 FX 时，TO_DATE 跳过空格，也接受少于元素位数的数字：`'31-JAN-2'` 配 `DD-MON-RR` 为 2002-01-31。
- **隐式转换。**
  - `||` 把 NUMBER 写成文本（`12 || 'a'` 为 `'12a'`）。
  - 与 DATE 比较的文本按 `DD-MON-RR` 读取。
  - `'1,000' + 1` 和 `'1 2' + 1` 是 ORA-06502“character to number conversion error”。
- **拒绝，因为没有手册写 Oracle 的做法：**
  - TO_DATE 中的 YY，以及文本中缺少年或月（两者都取当前日期的值）。
  - AMERICAN 以外的 NLS_DATE_LANGUAGE。
- **数据库路径上的文本绑定变量。** 现在绑定为 VARCHAR2(8191)。
  - 客户端以字符为单位确定 VARCHAR2 绑定的大小，每个字符最多 4 字节，所以大小为 n 的绑定可容纳 4n 字节（实测：大小为 5 的绑定接受 20 个字符，21 个是 ORA-06502）。
  - PL/SQL 把超过 32767 字节的绑定当作 LONG，向其赋 DATE 是 PLS-00382。8191 接受 DATE，8192 不接受。
  - 因此文本绑定可容纳 32764 字节，更长的值是 ORA-06502。解释器相应地绑定为 32764 字节的 VARCHAR2。
- **块给宿主变量的文本比它长时，予以拒绝。**
  - Pro*COBOL Programmer's Guide 写明：截断且不引发异常，指示变量得到原长度（26 的 6.1.3.2 和 6.5.2；8.0.5、10.2、12.2、19 相同）。
  - 这些版本都没有写此时 SQLWARN1 和 SQLSTATE 01004 是否报告截断（对列则会报告；见 26 的 SQLCA 和 SQLSTATE 表）。

## PL/SQL：Oracle Database Free 23.26 上的控制语句

解释器遵循 PL/SQL Language Reference 23 第 5 章，以及第 14 章中 IF、CASE、LOOP、WHILE、FOR、EXIT、CONTINUE 和 GOTO 的语法图，以及第 14 章的迭代器（FOR LOOP Statement Overview、Iterator）。手册没有写的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20）。用例在 crates/cobaltite-plsql/tests/cases/control.toml 和 collections.toml。

- **FOR 的边界。**
  - 只求值一次，按远离零的方向四舍五入：`1.5..3.5` 为 2、3、4。
  - 边界为 NULL 是 ORA-06502，超出 PLS_INTEGER 是 ORA-01426。
  - BOOLEAN 边界是 PLS-00862，报告位置在范围的开头。
- **FOR 的迭代控制（21c）。**
  - 迭代变量的隐式类型按表 14-1：步进控制和单表达式控制是 PLS_INTEGER，VALUES OF 是集合的元素类型，INDICES OF 是它的索引类型，PAIRS OF 是索引类型和元素类型。显式类型转换每个值；超出它的是 ORA-06502（`NUMBER(2)` 遇到 100）。
  - 边界、步长和单表达式都转换为迭代变量的类型：PLS_INTEGER 下 `BY 2.5` 为 3、`BY 0.5` 为 1，`BY 0.4` 为 0，是 ORA-06502；`FOR n NUMBER(5,1) IN 1.0..2.0 BY 0.25` 为 1、1.3、1.6、1.9。步长为 0、小于 0 或 NULL 是 ORA-06502，不是数字的文本是带细节的 ORA-06502。
  - 范围最后一个值之后的值先做范围判断，再转换到该类型：`2147483645..2147483647 BY 2` 正常结束而不报 ORA-01426（步长或边界超出 PLS_INTEGER 时，在控制开始时是 ORA-01426）。
  - 迭代变量默认不可变，除非 MUTABLE，或所有控制都是游标控制：赋值是 PLS-00363。MUTABLE 时，步进控制和 REPEAT 控制的下一个值从改动后的值算起；VALUES OF、INDICES OF 和 PAIRS OF 的值不改变序列。INDICES OF 和 PAIRS OF 的索引迭代变量不能为 MUTABLE：PLS-00861 在 line 0, column 0，PLS-00854 在迭代变量处。
  - 第一个控制的迭代变量是其类型的默认值 NULL：`FOR i IN i + 1..3` 运行时是 ORA-06502。控制之间，迭代变量保留上一个值，包括 WHILE 不为 TRUE 的那个值；不产生任何值的控制使它保持原值。
  - 集合变量每一步都重新读取（手册对集合在循环中修改时会发生什么未作规定）：循环体中在当前键之后添加的元素会被看到，删除的元素被跳过，按集合的键顺序（文本按键的二进制顺序：'C' < 'a' < 'b'）。null 嵌套表和空关联数组不产生值。
  - 同一控制上 WHILE 先于 WHEN 求值；不是 BOOLEAN 的表达式是 PLS-00382。WHEN 在 WHILE 之前是 PLS-00103，位置在 WHILE，带表达式的期望符号列表。
  - 报错：PLS-00855（PAIRS OF 只有一个迭代变量，在控制处）、PLS-00856（不是 PAIRS OF 的控制有两个迭代变量，在控制处）、PLS-00857（单表达式带 REVERSE，在它处）、PLS-00860（表达式不是集合，在 line 0, column 0）、PLS-00862（迭代变量的类型与控制不兼容，在控制处或范围开始处）、PLS-00863（迭代变量必须是数值类型，在它的名字处）、PLS-00364（隐式类型的循环索引变量出现在自己的集合控制表达式里，在使用处）。
- **标签。**
  - END LOOP 或 END CASE 后的标签不必是该语句的标签。
  - 两层嵌套循环有同一标签时，带该标签的 EXIT 或 CONTINUE 作用于内层循环。
  - PLS-00373（标签不属于循环）报告在 EXIT 处，而不是标签处。
  - 后面没有语句的标签是 PLS-00103，带有它自己的期望符号列表。
- **GOTO。**
  - 目标在 IF 或 CASE 分支内是 PLS-00375，此时 "Statement ignored" 报告在开始该分支的 THEN 或 ELSE 处。
  - 循环或块内的标签从外部看不到：PLS-00201。
  - 两个语句共有的标签是 PLS-00371。
- **尚未实现，予以拒绝：** 第 10 单元的游标 FOR 循环，以及迭代器的游标迭代控制（LR 23, ch. 14, cursor_iteration_control）。

## PL/SQL：Oracle Database Free 23.26 上表达式中的 SQL 函数

对 PL/SQL 表达式中可用的字符函数、数值函数、与 NULL 相关的函数和正则表达式函数，解释器按 SQL Language Reference 23 第 7 章实现。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20 和 2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/functions.toml 和 sql_functions_more.toml。

- **结果类型。** CHAR 参数得到 VARCHAR2，与 STANDARD 包的声明一致；但 COALESCE 和 NULLIF 原样返回参数：对 `C CHAR(5) := 'ab'`，`UPPER(C) = 'AB'` 和 `NVL(C, 'x') = 'ab'` 为 FALSE，`COALESCE(C, 'x') = 'ab'` 为 TRUE。
- **位置和长度四舍五入：** `SUBSTR('hello', 1.7, 2.9)` 是 `ell`，`LPAD('ab', 2.9)` 是 ` ab`，`ROUND(2.567, 1.9)` 是 2.57。
- **不需要的参数不做转换：** `NVL(1, 'x')` 和 `COALESCE(1, 'a')` 都是 1。
- **REMAINDER 和 BITAND。** REMAINDER 是 n - m*N，N 是最接近 n/m 的整数，恰好一半时取偶数：`REMAINDER(11, 4)` 是 -1，`REMAINDER(11, 5)` 是 1，`REMAINDER(5.5, 2)` 是 -.5，而 `REMAINDER(5, 2)` 是 1，`REMAINDER(7, 2)` 是 -1，`REMAINDER(-5, 2)` 是 -1。在 PL/SQL 表达式中除数为零是 ORA-06502，不带详细信息（实测 `REMAINDER(11, 0)`），而不是 ORA-01476。BITAND 把参数向零截断，负数按二进制补码：`BITAND(1.9, 2)` 是 0，`BITAND(-1, 5)` 是 5，`BITAND(-1, -5)` 是 -5。
- **ASCIISTR 和 UNISTR。** ASCIISTR 把 ASCII 以外的字符写成反斜杠加四个大写十六进制数字，对应它的 UTF-16 单元（`ASCIISTR('aé日')` 是 `a\00E9\65E5`）；UNISTR 读回它们，`\\` 是一个反斜杠。
- **字节、字符、UTF-16 单元和码点。** 数据库字符集是 AL32UTF8，NCHAR 是 AL16UTF16：`LENGTHB('é日a')` 是 6，LENGTHC、LENGTH2 和 LENGTH4 是 3。SUBSTRB 和 INSTRB 按字节计，SUBSTRC 和 INSTRC 按字符，SUBSTR2 和 INSTR2 按 UTF-16 单元，SUBSTR4 和 INSTR4 按码点；位置和长度与其余函数一样四舍五入（`SUBSTR2('é日a', 2.9, 1.2)` 是 `a`）。
- **REVERSE** 是 SQL 函数，但 Oracle Database Free 23.26.4 的 PL/SQL 编译器不认识它：PL/SQL 表达式中的 `REVERSE('abc')` 在名字处报 PLS-00201 "identifier 'REVERSE' must be declared"。
- **只能用于 SQL 的函数。** "SQL Functions in PL/SQL Expressions" 中列出的 DECODE 和 DUMP 在函数名处报 PLS-00204 "function or pseudo-column 'X' may be used inside a SQL statement only"，语句处报 "Statement ignored"。该列表中的其他函数（BIN_TO_NUM、LNNVL、SYS_CONNECT_BY_PATH、WIDTH_BUCKET、COLLATION、NLS_COLLATION_ID、NLS_COLLATION_NAME）不为 Oracle Database Free 23.26.4 的 PL/SQL 编译器所知：与 REVERSE 一样，都在函数名处报 PLS-00201。
- **正则表达式函数**（SQL Language Reference 23 第 7 章 "Regular Expression Functions"）：REGEXP_LIKE、REGEXP_COUNT、REGEXP_INSTR、REGEXP_SUBSTR 和 REGEXP_REPLACE。
  - REGEXP_LIKE 在 PL/SQL 表达式中是 BOOLEAN；匹配采用最左优先，与 Oracle 一致（`REGEXP_SUBSTR('abc', 'b|bc')` 是 `b`）。接受匹配参数 i、c、n、m 和 x；其他字母或本引擎不接受的模式会被拒绝。
  - 参数为 NULL 时结果为 NULL，但 REGEXP_REPLACE 的 NULL 模式返回源文本，NULL 替换删去匹配。位置或出现次数小于 1 是 ORA-01428 "Argument N is out of range."，在调用的行，带 Help 行；返回选项或子表达式超出范围也一样。
  - `REGEXP_COUNT('banana', 'an')` 是 2；`REGEXP_INSTR('banana', 'an', 1, 2)` 是 4，返回选项为 1 时第一个匹配之后的位置是 4；`REGEXP_SUBSTR('banana', 'an.')` 是 `ana`；`REGEXP_REPLACE('banana', 'a(.)', '<\1>')` 是 `b<n><n>a`，REGEXP_REPLACE 的出现次数 0 替换全部。
- **错误。**
  - 不带详细信息的 ORA-06502：出现次数为 0 的 `INSTR`、`CHR(-1)`、`POWER(0, -1)`。
  - 需要数值的地方给了不是数字的文本：ORA-06502 "character to number conversion error"。
  - 结果超过 32767 字节：ORA-06502 "character string buffer too small"。
  - 参数个数不对或有 BOOLEAN 参数（包括只有一个参数的 `COALESCE`）：在函数名处报 PLS-00306，并报 "Statement ignored"。
- **尚未实现，予以拒绝：** 第 7 章的其他函数（TO_CLOB 等；NLS_UPPER、NLS_LOWER、NLS_INITCAP、NLSSORT、NLS_CHARSET_ 函数、EXTRACT、国家字符类型、SOUNDEX、COMPOSE、DECOMPOSE、NCHR、CAST 和数值数学函数见下面的各节，日期函数另有节）。

<a id="plsql-other-characters"></a>

## PL/SQL：Oracle Database Free 23.26 上函数中 ASCII 以外的字符

解释器按 SQL Language Reference 23 第 7 章实现 UPPER、LOWER、INITCAP、ASCII、CHR、SUBSTRB、NEXT_DAY 以及日期 ROUND 和 TRUNC 的格式。数据库字符集是 AL32UTF8，NCHAR 是 AL16UTF16；手册没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/character_sets.toml；大小写表由 crates/cobaltite-plsql/measure/case_map.sql 和 case_map.js 生成。

- **UPPER、LOWER、INITCAP 的大小写是 Oracle 的，不是 Unicode 或 Rust 的。** 在 PL/SQL 中对 U+0001 到 U+10FFFF 除代理项的每个码点以 VARCHAR2 和 NVARCHAR2 实测（src/case_map.rs）。一个字符变成一个字符，从不变多（`UPPER('ß')` 是 `ß`，`UPPER('ǆ')` 是 `Ǆ`）。表与 Unicode 的简单大小写约有 100 个码点不同：Oracle 把 Unicode 17 的字母如 U+16EA0（到 U+16EB8）和 U+1F80（到 U+1F88）映射为大写，不映射 U+019B、U+023A、U+023E、U+023F、U+0240、U+0250 至 0252、U+025C、U+0261、U+0264 至 0266、U+026A 至 026C、U+0271、U+027D、U+0282、U+0287、U+029D、U+029E。`LOWER('İ')` 是 `i`，`UPPER('ı')` 是 `I`。
- **数据库字符集不做使字符在 AL32UTF8 中变长的大小写转换。** NVARCHAR2 有 1505 个大写映射和 1488 个小写映射；VARCHAR2 相同，只是不含把两字节字符变成三字节的映射（`LOWER('Ⱥ')` 是 `Ⱥ`，NVARCHAR2 得 `ⱥ`；`UPPER('ɐ')` 是 `ɐ`，NVARCHAR2 得 `Ɐ`）。变成更短字符的映射两者都做（`UPPER('ⱥ')` 是 `Ⱥ`）。结果采用与参数相同的字符集。
- **INITCAP 的单词**首字符大写，其余小写；单词是字符集中单词字符的连续段。AL32UTF8 有 234 个范围，AL16UTF16 有 229 个：Unicode 中有大小写的字母和数字，不含 CJK 表意文字（`INITCAP('éCOLE 日本a ǆX')` 是 `École 日本A Ǆx`）。U+0380 至 U+0382 在 NVARCHAR2 中改变大小写，在 VARCHAR2 中不变。
- **ASCII** 对字符给出它在 AL32UTF8 中的字节数，首字节最高（`ASCII('é')` 是 50089，`ASCII('😀')` 是 4036991104）；NVARCHAR2 中给出它的 UTF-16 单元数（`ASCII(N'é')` 是 233，`ASCII(N'😀')` 是 3627933184）。
- **127 以上的 CHR** 是 AL32UTF8 中该数的字节，首字节最高：`CHR(50089)` 是 `é`，`CHR(14844588)` 是 `€`，`CHR(4036991104)` 是 `😀`。数向零截断（`CHR(127.6)` 是 7F）。超过 4294967295 或小于 0 是 ORA-06502；在字符中间结束的字节（`CHR(57986)` 即 C2A9 截为两字节）是 ORA-29275 "partial multibyte character"。不是 UTF-8 字符的字节（`CHR(128)` 是 80，`CHR(49729)` 是 C241）Oracle 原样保留，这里的文本无法保存：拒绝。
- **切到字符中间的 SUBSTRB** 为取到的部分中每个半个字符的字节给出一个空格；当取到的部分从文本开头三个字节内的某个字符开始，空格延伸到该字符末尾，超过长度（`SUBSTRB('é日a', 4, 1)` 是一个空格，`SUBSTRB('日', 2, 1)` 两个，`SUBSTRB('a😀', 3, 1)` 三个，`SUBSTRB('é日a', 1, 3)` 是 `é `）。实测了 1581 个位置和长度，src/functions.rs 的模型全部符合。
- **NCHAR 或 NVARCHAR2 的 SUBSTRB** 按 AL16UTF16 的字节计，取完整的两个字节单元：`SUBSTRB(N'é日a', 2, 3)` 是 `日`，`SUBSTRB(N'é日a', 2, 2)` 是 NULL。实测了 1314 个位置和长度。U+FFFF 以上字符的一半（Oracle 单独保留）被拒绝。
- **NEXT_DAY** 按 LOWER 的大小写读星期：`'frİ'` 是星期五，`'frı'` 是 ORA-01846，虽然 UPPER 把 ı 变成 I；`'FRIé'` 和 `'SUNDAY日'` 可用，前三个字母就够。日期 ROUND 或 TRUNC 的格式中只要有 ASCII 以外的字符就是 ORA-01821 "date format not recognized"，即使它的 UPPER 是 ASCII（`'ıw'`、`'MMé'`）。

<a id="plsql-national-functions"></a>

## PL/SQL：国家字符类型、SOUNDEX、COMPOSE、DECOMPOSE、NCHR 和 CAST（Oracle Database Free 23.26）

对 NCHAR 和 NVARCHAR2，解释器按 PL/SQL Language Reference 23 第 4 章（"PL/SQL Data Types"）；对 SOUNDEX（第 367 页）、COMPOSE（第 89 页）、DECOMPOSE（第 119 页）、NCHR 和 CAST（表 7-1，第 61 页），按 SQL Language Reference 23 第 7 章实现。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/national.toml 和 cast.toml。

- **NCHAR 和 NVARCHAR2。** 国家字符集是 AL16UTF16，每个字符两个字节：NVARCHAR2 `'ééé'` 的 `LENGTHB` 是 6，NCHAR(5) `'ab'` 的 `LENGTHB` 是 10。长度按字符计：NVARCHAR2(5) 接受 `'ééé'`，不接受 `'abcdef'`。NCHAR 用空格补齐（`NCHAR(5) := 'ab'` 有 5 个字符），`NCHAR(3) := ''` 是三个空格。超出长度的值是 ORA-06502 "character string buffer too small"。
- **SOUNDEX**（SQL Language Reference 23 第 7 章 SOUNDEX，第 367 页）取第一个 ASCII 字母的大写形式和至多三位数字：b、f、p、v 为 1；c、g、j、k、q、s、x、z 为 2；d、t 为 3；l 为 4；m、n 为 5；r 为 6。与前一字母数字相同的相邻字母略去；元音、h、w、y 或任何非 ASCII 字母都会重置。数字补零到四个字符：`SOUNDEX('Smith')` 和 `SOUNDEX('Smythe')` 是 S530，`'Ashcraft'` 是 A226，`'Pfister'` 是 P236，`'bib'` 和 `'b b'` 是 B100。没有 ASCII 字母时结果是 NULL（`''`、`'123'`、`'é'`）。NVARCHAR2 得到 NVARCHAR2：`SOUNDEX(NVARCHAR2 'Robert')` 是 R163，`LENGTHB(SOUNDEX(NVARCHAR2 'Robert'))` 是 8。
- **COMPOSE**（第 7 章 COMPOSE，第 89 页）对得到的字符做规范合成，不分解输入，也不重排其组合记号：`'e'` + U+0301 是 U+00E9；`'e'` + U+0301 + U+0323 是 U+00E9 + U+0323；U+212B 保持不变；谚文字母 U+1100 + U+1161 合成为 U+AC00。NVARCHAR2 得到 NVARCHAR2：`LENGTHB(COMPOSE(NVARCHAR2 'abc'))` 是 6。
- **DECOMPOSE**（第 7 章 DECOMPOSE，第 119 页）是 NFD，指定 `'COMPATIBILITY'` 时是 NFKD：`'é'` 是 `'e'` + U+0301，`'Å'` 是 `'A'` + U+030A，`'ﬁ'`（U+FB01）在规范形式下不变，在 COMPATIBILITY 下是 `'fi'`，`'²'` 不变，在 COMPATIBILITY 下是 `'2'`。组合记号按规范类别排序：`DECOMPOSE('é' + U+0323)` 是 `'e'` + U+0323 + U+0301。NVARCHAR2 得到 NVARCHAR2（`LENGTHB(DECOMPOSE(NVARCHAR2 'é'))` 是 4）。形式为 NULL 或未知时是 ORA-06502，不带详细信息。
- **NCHR**（第 7 章 NCHR）把数字向零截断小数后取其低 16 位作为 UTF-16 单元，返回 NVARCHAR2：`NCHR(65)` 是 `'A'`（`LENGTHB` 为 2），`NCHR(26085)` 是 `'日'`，`NCHR(131137)` 是 `'A'`，`NCHR(65.9)` 是 `'A'`。负数是不带详细信息的 ORA-06502，并且 ORA-06512 在语句的那一行之前先给出 "SYS.STANDARD" 第 563 行。
- **CAST**（第 7 章 CAST，表 7-1 "Allowed Conversions for CAST"，第 61 页）。在 PL/SQL 中类型不能带长度、精度或标度：`CAST('1' AS VARCHAR2(10))` 在左括号处是 PLS-00103，Oracle 还会说用 "," 替换了 "(" 以继续。Oracle 不接受的 CAST 在操作数处是 PLS-00382 "expression is of wrong type"，语句处是 "Statement ignored"：同一文本族（VARCHAR2、CHAR、NVARCHAR2、NCHAR）、同一 TIMESTAMP 或区间类型、从数字到 RAW、PLS_INTEGER、从数字到 DATE 或从 DATE 到数字。
  - 数字、文本和 BOOLEAN：`CAST(123 AS VARCHAR2)` 和 `CAST(123 AS CHAR)` 是 `'123'`；`CAST(TRUE AS NUMBER)` 是 1，`CAST(FALSE AS NUMBER)` 是 0；`CAST(TRUE AS VARCHAR2)` 是 `'TRUE'`；`CAST(0 AS BOOLEAN)` 和 `CAST(0.0 AS BOOLEAN)` 是 FALSE，`CAST(2 AS BOOLEAN)` 和 `CAST(-1 AS BOOLEAN)` 是 TRUE。文本去掉首尾空格，不区分大小写地接受 TRUE、YES、ON、T、Y、1 或 FALSE、NO、OFF、F、N、0；其他文本是不带详细信息的 ORA-06502。`CAST(NULL AS BOOLEAN)` 能编译，值为 NULL。
  - 字符：`CAST(123 AS NCHAR)` 和 `CAST(123 AS CHAR)` 使用数据库字符集（`LENGTHB` 为 3），`CAST(123 AS NVARCHAR2)` 使用国家字符集（`LENGTHB` 为 6）；都不补齐。
  - 日期和时间戳：DATE 到 VARCHAR2 按 NLS_DATE_FORMAT（`02-JAN-24`）；`CAST(TIMESTAMP '2024-01-02 03:04:05.6' AS DATE)` 丢弃小数部分；TIMESTAMP 到 VARCHAR2 按 NLS_TIMESTAMP_FORMAT，小数有九位（`02-JAN-24 03.04.05.600000000 AM`）；文本按默认格式读取。DATE 到 DATE 允许；TIMESTAMP 到 TIMESTAMP 是 PLS-00382。
  - 区间和 RAW：文本读作区间（`'2-3'` 为 INTERVAL YEAR TO MONTH，`'1 02:03:04'` 为 INTERVAL DAY TO SECOND）；`CAST('123' AS RAW)` 是 `0123`（LENGTH 4），`CAST('abc' AS RAW)` 是 `0ABC`，不是十六进制的文本是 ORA-06502 "hex to raw conversion error"，RAW 到 VARCHAR2 得到其十六进制字符。

<a id="plsql-nls-functions"></a>

## PL/SQL：Oracle Database Free 23.26 上的 NLS 函数和 EXTRACT

对 NLS_UPPER、NLS_LOWER、NLS_INITCAP、NLSSORT、NLS_CHARSET_NAME、NLS_CHARSET_ID、NLS_CHARSET_DECL_LEN 和 EXTRACT（datetime），解释器按 SQL Language Reference 23 第 7 章实现；NLS 参数按第 3 章。Oracle AI Database 26ai Free 23.26.4 的会话中 NLS_SORT=BINARY、NLS_LANGUAGE=AMERICAN，数据库字符集为 AL32UTF8；页面没有说明的部分在其上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/nls_functions.toml 和 extract.toml。

- **NLS_UPPER、NLS_LOWER、NLS_INITCAP。** 每个字符映射到其简单大小写，一个字符对应一个字符：`NLS_UPPER('aBc é ß 日 ς İ ı µ')` 是 `ABC É ß 日 Σ İ I Μ`（ß 保持 ß），`NLS_LOWER('İ ẞ')` 是 `i ß`；NLS_INITCAP 在任何非字母、非数字的字符之后开始一个词（`NLS_INITCAP('hello-world foo_bar 1st')` 是 `Hello-World Foo_Bar 1st`）。第二个参数的 NLS_SORT 不改变结果，TURKISH 也一样（`NLS_UPPER('i ı I İ', 'NLS_SORT=TURKISH')` 是 `I I I İ`）。数字或 DATE 先转换为文本；第一个参数为 NULL 时得到 NULL，第二个参数为 NULL 时与没有一样。
- **nlsparam。** 写成 `NLS_SORT = sort`，大小写不限，两侧可有空格。sort 是 V$NLS_VALID_VALUES 中不含空格的值，或其后加 `_CI` 或 `_AI`（BINARY_CI、GENERIC_M_CI）。其他文本都是不带详细信息的 ORA-06502：`NLS_SORT=X`、`X_CI`、`BINARY_CI_AI`、`CANADIAN FRENCH`、`NLS_SORT=`、`NLS_LANGUAGE=AMERICAN`，以及单独的 `BINARY_CI`。
- **NLSSORT。** 在 PL/SQL 中其 RAW 以十六进制字符放入文本。BINARY（以及没有 nlsparam 时）是文本的 AL32UTF8 字节加一个零字节：`NLSSORT('abc')` 是 `61626300`，`NLSSORT('é')` 是 `C3A900`。BINARY_CI 先取每个字符的简单小写（`NLSSORT('ABC', 'NLS_SORT=BINARY_CI')` 是 `61626300`，É 是 `C3A900`，ß 仍是 `C39F00`）。NULL 和空文本得到 NULL。BINARY_AI（去掉重音并把 ß 变为 `ss`）和语言排序（`GENERIC_M` 得到 `01EA01EF01F4000002020200020202`）的键没有页面说明，予以拒绝。
- **NLS_CHARSET_NAME 和 NLS_CHARSET_ID。** Oracle Free 23.26.4 的 279 个字符集，id 从 1 到 2002（US7ASCII 1、WE8ISO8859P1 31、WE8MSWIN1252 178、JA16SJIS 832、ZHS16GBK 852、UTF8 871、AL32UTF8 873、AL16UTF16 2000、AL16UTF16LE 2002），对每个 id 用 NLS_CHARSET_NAME 实测。id 按远离零的方向四舍五入（873.4 是 AL32UTF8，873.5 是 NULL），文本会转换；未知 id 得到 NULL。名字大小写不限，但不能带空格（`'utf8'` 是 871，`'AL32UTF8 '` 是 NULL）。
- **NLS_CHARSET_DECL_LEN。** 对 AL16UTF16（2000）是字节数除以二并截断，对其他字符集是字节数；两个数都先截断（`NLS_CHARSET_DECL_LEN(11.9, 2000)` 是 5，`(10, 2000.9)` 是 5）。不是字符集的 id（0、99999、2001.9）或负数是 ORA-01760 "illegal argument for function"，带 "SYS.STANDARD" 第 264 行的 ORA-06512。
- **PL/SQL 不认识的。** NLS_CHARSET_MAX_LEN 与 NLS_COLLATION_ID、NLS_COLLATION_NAME 一样，在 PL/SQL 表达式中于函数名处报 PLS-00201。
- **EXTRACT（datetime）。** DATE 的 YEAR、MONTH、DAY；TIMESTAMP 还有 HOUR、MINUTE、SECOND，SECOND 带小数部分（`6.123456789`）；INTERVAL YEAR TO MONTH 的 YEAR 和 MONTH；INTERVAL DAY TO SECOND 的 DAY、HOUR、MINUTE、SECOND。负间隔的每个字段都是负的（`EXTRACT(HOUR FROM INTERVAL '-4 5:6:7.89' DAY TO SECOND)` 是 -5）。NULL 变量得到 NULL。值没有的字段在字段处报 PLS-00656 "field 'HOUR' not available in input argument"，字面量 NULL 也一样，不带 "Statement ignored"；数字或文本在 EXTRACT 处报 PLS-00306 "wrong number or types of arguments in call to ' SYS$EXTRACT_FROM'"。不带时区的 TIMESTAMP 的 TIMEZONE_HOUR 等时区字段是 PLS-00656；带时区的类型尚未实现。
- **这里没有做的。** USER、UID 和 SYS_CONTEXT 需要数据库的会话；DBTIMEZONE、SESSIONTIMEZONE 和 TZ_OFFSET 需要时区，解释器还没有；DECODE 和 DUMP 只能用于 SQL（PLS-00204）。

<a id="plsql-binary-float"></a>
## PL/SQL：Oracle Database Free 23.26 上的 BINARY_FLOAT 和 BINARY_DOUBLE

解释器遵循 LR 23 第 3 章（“BINARY_FLOAT and BINARY_DOUBLE Data Types”，Table 3-1）、SQL Language Reference 23 第 2 章（“Floating-Point Numbers”“Numeric Precedence”）、第 6 章（浮点条件）和第 7 章（TO_BINARY_FLOAT、TO_BINARY_DOUBLE、NANVL、TO_CHAR）。值是 IEEE 754 单精度和双精度。手册没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）；用例在 crates/cobaltite-plsql/tests/cases/binary_float.toml。

- **文本形式。** 值作为 VARCHAR2（赋值、`||`、不带格式的 TO_CHAR、文本绑定变量）时有 9 位（BINARY_FLOAT）或 17 位（BINARY_DOUBLE）有效数字，去掉末尾的零但小数点后至少留一位，指数是符号加三位数字：`1.5f` 是 `1.5E+000`，`0.1d` 是 `1.0000000000000001E-001`，`0.1f` 是 `1.00000001E-001`，`2d` 是 `2.0E+000`。正负零都是 `0`；NaN 是 `Nan`，无穷是 `Inf` 和 `-Inf`。文本形式比 VARCHAR2 长时是 ORA-06502。
- **字面量和类型。** `1.5f` 和 `2d`（也可写 F 和 D）；超出类型范围或小到只能为零的字面量是 PLS-00569（`1e39f`、`1e-46f`、`1e309d`）。带长度（`BINARY_DOUBLE(10)`）是 PLS-00566。SIMPLE_FLOAT 和 SIMPLE_DOUBLE 是 NOT NULL（没有初值时 PLS-00218）。
- **常量。** Table 3-1 的十二个：`BINARY_FLOAT_MAX_NORMAL` 是 `3.40282347E+038`，`BINARY_FLOAT_MAX_SUBNORMAL` 是 `1.17549421E-038`，`BINARY_DOUBLE_MAX_SUBNORMAL` 是 `2.2250738585072009E-308`，`BINARY_DOUBLE_MIN_SUBNORMAL` 是 `4.9406564584124654E-324`。
- **算术。** IEEE 算术，不报错：`1d/0` 是 `Inf`，`0d/0` 是 `Nan`，`1e308d*10` 是 `Inf`。有一个操作数是 BINARY_DOUBLE 时结果是 BINARY_DOUBLE，否则是 BINARY_FLOAT（`1.5f + 1`），`**` 是 BINARY_DOUBLE。MOD 保留被除数的符号，`MOD(7d, 0)` 是 7。
- **比较。** 按两者中较高的类型：`0.1f = 0.1` 和 `0.1d = 0.1` 为 TRUE，`0.1f = 0.1d` 为 FALSE。NaN 大于任何值并等于自身，-0 等于 0。
- **IS NAN 和 IS INFINITE。** NUMBER 两者都不是（`1 IS NAN` 为 FALSE）。文本先转成 NUMBER（`'NaN' IS NAN` 是 ORA-06502 “character to number conversion error”）。DATE 是 PLS-00306 “wrong number or types of arguments in call to 'IS NAN'”。
- **到 NUMBER 和 PLS_INTEGER。** NUMBER 得到 17 或 9 位数字的十进制（`0.1d` 是 .10000000000000001，`0.1f` 是 .100000001），小于 1.0E-130 为零（`1e-300d`）。PLS_INTEGER 把一半取到偶数（`2.5d` 是 2，`3.5d` 是 4）。舍入前超出 PLS_INTEGER 是 ORA-01426（`2147483647.4d`）。NaN 是 ORA-06502。
- **从 NUMBER 和文本。** 取最近的值，超出范围为无穷，低于范围为零（`BINARY_FLOAT := 1e39` 是 `Inf`，`:= 1e-46` 是 0）。NUMBER 经由 BINARY_DOUBLE 转成 BINARY_FLOAT（`1.0000000596046447753906251` 是 1.0）。文本前后可以有空格，可以是任意大小写的 `NaN`、`INF` 和 `INFINITY`，无穷前可带符号。其他文本是不带细节的 ORA-06502（`'1,5'`、`'  '`）。
- **函数。** TO_BINARY_FLOAT 和 TO_BINARY_DOUBLE 接受数字、文本（带格式时像 TO_NUMBER 那样读）和 BOOLEAN（1 或 0）；DATE 是 PLS-00306。第一个参数是 NaN 时 NANVL 给出第二个参数，类型是两者中较高的（`NANVL(1, NULL)` 是 1，`NANVL(BINARY_FLOAT_NAN, '1')` 是 `1.0E+000`，不是数字的文本是 ORA-06502）。带格式的 TO_CHAR 格式化值的 NUMBER；NaN 和无穷是格式宽度加一个 `#`，TM9 是 64 个。TO_NUMBER 是值的 NUMBER。
- **日期。** DATE 加 BINARY_DOUBLE 加上其天数（`+ 0.1d` 是 02:24:00）。NaN 是 ORA-06502，无穷是 ORA-01841。
- **静态 SQL。** 这两种类型的变量以文本形式放在 TO_BINARY_FLOAT 或 TO_BINARY_DOUBLE 中送给语句，所以在语句中仍是其类型（`bd := 0.1d` 时 `SELECT bd + 1 INTO v FROM DUAL` 是 `1.1000000000000001E+000`）。这两种类型的列以文本形式返回，能精确还原值。NaN 的 SELECT INTO 到 NUMBER 是 ORA-03087 “unable to convert BINARY_FLOAT or BINARY_DOUBLE NaN (Not a Number) value to NUMBER”，无穷是 ORA-01426。DBMS_SQL 把 BINARY_FLOAT 描述为类型 100（4 字节），BINARY_DOUBLE 为 101（8 字节）。
- **拒绝。**
  - 无穷或 1.0E+126 以上的值放入 NUMBER：Oracle 不报错，而是给出显示为 `~` 的 NUMBER（`NUMBER := BINARY_DOUBLE_INFINITY`、`:= 1e300d`、`TO_NUMBER(BINARY_DOUBLE_INFINITY)`）。因此这样的值的带格式 TO_CHAR 也被拒绝，尽管 Oracle 能格式化它（`TO_CHAR(1e300d, '9.9EEEE')`）。
  - 这两种类型的其他 SQL 函数，其结果是该类型（`SQRT(2d)` 是 `1.4142135623730951E+000`，`ROUND(2.5d)` 是 `2.0E+000`）。
  - 到或从这两种类型的 CAST。
  - 带格式的这两种类型的 TO_NUMBER；TO_NUMBER 中的 TME 格式。
  - 其列的 BULK COLLECT，以及 SELECT INTO 以外把文本 `Nan`、`Inf`、`-Inf` 放入 NUMBER，其错误取决于列的类型。
  - 动态 SQL 的 USING 中的这两种类型。

<a id="plsql-math-functions"></a>

## PL/SQL：Oracle Database Free 23.26 上的数值和数学函数

解释器遵循 SQL Language Reference 23 第 7 章 "Single-Row Functions" 的 "Numeric Functions"：ABS、CEIL、FLOOR、MOD、REMAINDER、POWER、ROUND、SIGN、TRUNC、SQRT、EXP、LN、LOG、GREATEST、LEAST、SIN、COS、TAN、ASIN、ACOS、ATAN、ATAN2、SINH、COSH 和 TANH（以及 LR 23 第 2 章 "SQL Functions in PL/SQL Expressions"）。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/arithmetic_functions.toml、functions.toml、number.toml 和 sql_functions_more.toml。

- **精度。** 手册给出多数数值函数 38 位十进制数字，超越函数（COS、COSH、EXP、LN、LOG、SIN、SINH、SQRT、TAN 和 TANH）36 位，ACOS、ASIN、ATAN 和 ATAN2 30 位。Oracle Free 23.26.4 返回 40 位 NUMBER，最后几位是它自己的噪声（实测：`EXP(2)` 以 `...78132` 结尾，而其值为 `...781318`；`SIN(1)` 以 `...9996233` 结尾，而其值为 `...9996226`）；解释器用 220 位十进制数字计算，并向远离零的方向舍入到 NUMBER（`EXP(2)` 为 `...781318`，`SIN(1)` 为 `...9996226`）。这些数字不同的用例舍入到小数点后 30 位，或使用 40 位都一致的值（`SQRT(2)`、`SQRT(3)`、`EXP(1)`、π）。
- **NULL 和转换。** NULL 参数在所有函数中都得到 NULL，GREATEST 和 LEAST 也一样。文本参数转换为 NUMBER（`SQRT('4')` 为 2，`LOG('10', '100')` 为 2）；不是数字的文本在调用所在行报 ORA-06502 "character to number conversion error"；数值函数的 DATE 参数在函数名处报 PLS-00306（`SQRT(DATE '2020-01-01')`），BOOLEAN 也一样。
- **PL/SQL 中的定义域错误。** 在 PL/SQL 表达式中 Oracle 报 ORA-06502，而不是 SQL 的 ORA-01428：负数的 SQRT、0 或负数的 LN、底数为 1、0 或负数或值为 0 或负数的 LOG、0 的负分数次幂和负数的分数次幂的 POWER、除数为 0 的 REMAINDER（不带详细信息），以及 -1 到 1 以外的 ASIN 或 ACOS 和 ATAN2(0, 0)。ASIN、ACOS 和 ATAN2 报 ORA-06502，并带 "SYS.STANDARD" 第 309、303 和 315 行的 ORA-06512；其他函数没有包的行。未捕获时，每个都有调用所在行的 ORA-06512 和 Help 行。
- **POWER 和分数指数的 `**`。** Oracle 用 exp(e * ln(n)) 计算分数指数，不保证舍入到最近位：在 Oracle 中 `POWER(4, 0.5)` 为 1.999...99，`POWER(9, 0.5)` 为 3.000...01，`2**0.5` 以 ...7855 结尾，而 2 的平方根以 ...7857 结尾。解释器用 220 位计算 exp 和 ln 并舍入到 NUMBER（2、3、...7857），在手册的精度以内；用例舍入到小数点后 30 位。`POWER(0, 0.5)` 为 0；`POWER(10, 127)` 和 `POWER(2, 1000)` 在 PL/SQL 中是 ORA-06502（SQL 的 POWER(10,127) 是 ORA-01426）。
- **REMAINDER。** n - m*N，N 是最接近 n/m 的整数，恰好一半时取偶数：实测 `REMAINDER(5, 2)` 为 1，`REMAINDER(7, 2)` 为 -1，`REMAINDER(-5, 2)` 为 -1，`REMAINDER(5, -2)` 为 1。除数为零是 ORA-06502，不带详细信息。
- **溢出，以及 SIN 和 COS 的大参数。** 手册说结果不小于 1.0 x 10^126 是错误（ORA-01426）；Oracle Free 的 PL/SQL 在那种情况下不报错而返回损坏的 NUMBER（实测：`EXP(300)` 和 `TANH(1e100)` 大于 1e125，打印为 `~`），解释器按手册给出 ORA-01426；`EXP(300)` 用例带 `oracle = false`。Oracle 约简 1e20 的角度时位数不够（那里的 SIN(1e20) 是 `-0.6452512852657808442748...`，而真正的是 `-0.6452512852657808442058...`），SIN(1e40) 返回 sin(1)；解释器用 220 位的 π 约简，SIN(1e20) 和 SIN(1e40) 的用例带 `oracle = false`。LN 在接近 1 时也会失去相对精度（实测：那里的 LN(1 - 1e-38) 是 -1.5267...e-38，而应为 -1e-38），其用例也带 `oracle = false`。
- **ROUND、TRUNC 以及已经测过的函数。** 数值的 ROUND 和 TRUNC 按 functions.toml 的用例；日期的 ROUND 和 TRUNC 仍见日期函数一节。GREATEST 和 LEAST 取第一个参数的类型：实测 `LEAST('10', 9)` 按文本是 `'10'`，而 `LEAST(2, '10')` 按数值是 2。

<a id="plsql-date-functions"></a>

## PL/SQL：Oracle Database Free 23.26 上的日期函数

对 ADD_MONTHS、LAST_DAY、MONTHS_BETWEEN、NEXT_DAY 以及 ROUND 和 TRUNC 的日期函数（SQL Language Reference 23 第 7 章和表 7-19 "ROUND and TRUNC Date Functions"），解释器按第 7 章实现。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20 和 2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/date_functions.toml。

- **参数和结果。**
  - 日期参数是 DATE、TIMESTAMP，或按默认格式能读出的文本；数值是 NUMBER 或文本（实测：`ADD_MONTHS(1, 1)`、`ADD_MONTHS(DATE '2020-01-01', DATE '2020-01-01')`、`ADD_MONTHS(DATE '2020-01-01', INTERVAL '1' DAY)`、`LAST_DAY(1)`、`MONTHS_BETWEEN(DATE '2020-01-01', 1)` 和 `NEXT_DAY(1, 'MON')` 在函数名处报 PLS-00306，并报 "Statement ignored"），其余参数不能是 BOOLEAN。给 NEXT_DAY 的星期或 ROUND 的格式传 DATE 能通过编译，在运行时才转换为文本：`NEXT_DAY(DATE '2020-01-01', DATE '2020-01-01')` 是 ORA-01846，`ROUND(date, date)` 是 ORA-01821（与其他格式一起在下面拒绝）。
  - ADD_MONTHS、LAST_DAY、NEXT_DAY 以及 TIMESTAMP 的 ROUND 和 TRUNC 都返回 DATE：秒的小数部分被丢掉（`ADD_MONTHS(TIMESTAMP '2020-01-31 01:02:03.5', 1)` 是 2020-02-29 01:02:03），ROUND 和 TRUNC 也不计它（`ROUND(TIMESTAMP '2020-01-01 11:59:59.6', 'DD')` 是 2020-01-01 00:00:00，格式为 'MI' 时是该分钟）。
  - 参数为 NULL 时结果为 NULL；ROUND 和 TRUNC 的格式为 NULL 或空串时是 ORA-01899（见下）。
- **ADD_MONTHS。** 月数向零截断（1.9 是 1，-1.9 是 -1）。日期是当月最后一天，或目标月没有这一天时，取目标月的最后一天（`ADD_MONTHS(DATE '2020-01-31', 1)` 是 2020-02-29，`ADD_MONTHS(DATE '2020-02-29', 1)` 是 2020-03-31，`ADD_MONTHS(DATE '2020-04-30', -2)` 是 2020-02-29）；其他日期保持日号（`ADD_MONTHS(DATE '2020-02-28', 1)` 是 2020-03-28）。时间保留，`ADD_MONTHS(DATE '1582-10-15', -1)` 是 1582-09-15。
- **LAST_DAY** 返回当月最后一天，时间保留；`LAST_DAY(DATE '1582-10-01')` 是 1582-10-31。
- **MONTHS_BETWEEN。** 两个日期的日号相同，或都是当月最后一天时，返回整月数（`2020-03-15` 和 `2020-01-15` 是 2；`2020-03-31` 和 `2020-02-29` 是 1）；否则为整月数加上按 31 天一个月计算的余下天数，计入时间（`2020-03-15` 和 `2020-02-01` 是 1.4516129032258064516129032258064516129；2020-03-15 12:00:00 和 2020-01-15 是 2）。数字的位数与 Oracle 相同，符号取第一个日期减第二个日期。
- **NEXT_DAY。** 日期之后第一个是指定星期的日子；同一天则是一周之后（2020-01-31 是星期五，用 'fri' 得 2020-02-07）。名字按默认的 NLS_DATE_LANGUAGE AMERICAN；不分大小写，前三个字母足够，后面的不读：'fri'、'Friday '、'FRIDAYX'、'FRIX' 和 'THURSDAYS' 都接受，末尾带空格的 CHAR 值也接受。两个字母或数值是 ORA-01846。时间保留。
- **日期的 ROUND 和 TRUNC。** 格式不分大小写；没有格式时是 DD。格式是 SQL Language Reference 23 表 7-19 中的：CC 和 SCC；SYYYY、YYYY、YEAR、SYEAR、YYY、YY 和 Y；IYYY、IYY、IY 和 I；Q；MONTH、MON、MM 和 RM；WW；IW；W；DDD、DD 和 J；DAY、DY 和 D；HH、HH12 和 HH24；MI。NULL 或 '' 是 ORA-01899（bad precision specifier），格式末尾带空格是 ORA-01898（too many precision specifiers in date format model），例如 CHAR(4) 的 'MM' 带一个空格。其他文本予以拒绝，因为页面没有说明 Oracle 会怎么处理：实测 ' MM' 是 ORA-01899，'XX'（以及以 DATE 作格式）是 ORA-01821，'MMDD' 是 ORA-01898。
  - ROUND 到达一半时向上舍入：DD 是正午，HH 是半小时，MI 是半分钟；MM 是 16 日；Q 是其第二个月的 16 日及其第三个月的第一天起；年是 7 月 1 日；世纪是其第 51 年，世纪从第 1 年起算（2051-01-01 是 2101-01-01，2050-12-31 是 2001-01-01）。
  - 星期在三天半之后向上舍入，计入时间（2021-01-07 12:00:00 对 IW 是 2021-01-11，11:59:59 是 2021-01-04；2021-08-18 12:00:00 对 D 是 2021-08-22）。WW 从 1 月 1 日算起，IW 从星期一起，W 从当月第一天起，DAY、DY 和 D 从星期日起（默认的 NLS_TERRITORY AMERICAN）。TRUNC 到该单位的第一天。
  - 对 IYYY、IYY、IY 和 I，ROUND 从该年的 7 月起取下一年的 ISO 年，否则取日期所在的 ISO 年（`ROUND(DATE '2021-01-01', 'IYYY')` 是 2019-12-30，`ROUND(DATE '2020-12-31', 'IYYY')` 是 2021-01-04，`ROUND(DATE '2027-01-02', 'IYYY')` 是 2025-12-29，`ROUND(DATE '2015-06-30', 'IY')` 是 2014-12-29）。
  - 1583 年以前（儒略历）的日期，以及 9999 年以后或公元 1 年以前的结果予以拒绝：实测 `TRUNC(DATE '0001-01-01', 'IW')` 是 0001-12-27，而 `ADD_MONTHS(DATE '9999-12-01', 1)` 和 `ROUND(DATE '9999-12-31', 'YYYY')` 得到的日期 Oracle 在 TO_CHAR 时才报 ORA-01801，之前不报错。
  - 年被年末截短的周（WW）或月被月末截短的周（W）中的日期作 ROUND 予以拒绝，因为 Oracle Database Free 23.26 每次调用给出的结果不同：实测在同一个块里，`ROUND(DATE '2020-12-31', 'WW')` 一次是 2020-12-30，一次是 2021-01-01，`ROUND(TO_DATE('2021-01-31 23:00:00', 'YYYY-MM-DD HH24:MI:SS'), 'W')` 一次是 2021-01-29，一次是 2021-02-01。TRUNC 和完整周中的 ROUND 每次都相同。

<a id="plsql-subprograms"></a>

## PL/SQL：Oracle Database Free 23.26 上的局部子程序

对块 DECLARE 段中的 PROCEDURE 和 FUNCTION，解释器按 PL/SQL Language Reference 23 第 8 章（Subprograms、Subprogram Declaration、Forward Declaration、Subprogram Parameters、Overloading Subprogram Names、RETURN Statement）实现。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/subprograms.toml。

- **声明段。** 变量、类型、异常和 pragma 等项写在子程序之前；子程序之后再写变量、类型或异常是 PLS-00103，期望的是 "begin function pragma procedure"（实测）。
- **参数。**
  - 作为调用方变量的 IN 参数就是该变量：子程序通过 IN 参数能看到外部变量的改动（`q(y IN NUMBER)` 里的 `v := 5` 使 `y` 为 5）。OUT 和 IN OUT 是副本：IN OUT 参数的改动在返回后才在调用方可见，调用期间不可见；OUT 参数起初是 NULL，可以读。
  - OUT 或 IN OUT 参数的实参必须不是常量的变量：字面量、表达式、常量或 IN 参数在实参处报 PLS-00363，文本与 Oracle 显示的一致（'1'、'+(1, 2)'、'C'、'Y'）。
  - OUT 和 IN OUT 不能有默认值：在参数处报 PLS-00230，不报 Statement ignored。
  - 参数个数或类型不对在调用处报 PLS-00306；同一个参数给了两次（两次按名字，或先按位置再按名字）在调用处报 PLS-00703；命名参数之后的位置参数在实参处报 PLS-00312；不是参数的命名参数报 PLS-00306。把函数当语句调用在调用处报 PLS-00221，把过程当值用在名字处报 PLS-00222。没有参数、或参数都有默认值的函数不用括号就是它的值；有必填参数的函数不用括号是 PLS-00306（实测）。
  - 默认值表达式在调用没有给实参时求值。
- **返回。** 函数里的 `RETURN;` 在 RETURN 处报 PLS-00503，不报 Statement ignored；过程或匿名块里带值的 `RETURN` 在 RETURN 处报 PLS-00372 并报 Statement ignored；匿名块里的 `RETURN;` 结束匿名块（实测）。类型不符的值在值处报 PLS-00382（实测：返回 NUMBER 的函数里 RETURN TRUE）；不能转换的值在 RETURN 行报 ORA-06502 "character to number conversion error"（实测：RETURN 'abc'）。
- **名字与声明。**
  - 前向声明按签名与它的体配对；没有体的前向声明在名字处报 PLS-00328，不报 Statement ignored。同一块里同名第二次声明在第二个声明处报 PLS-00305，并报 "PL/SQL: Item ignored"，给出第一次的行号。
  - 同一声明段中后面声明的子程序对前面的子程序不可见：调用它是 PLS-00313（"'Q' not declared in this scope"）；调用哪里都没有声明的名字是 PLS-00201（"identifier 'Q' must be declared"），匿名块和过程里都一样。
  - END 后的名字必须是子程序的名字：在其处报 PLS-00113（"END identifier 'Q' must match 'P' at line 2, column 13"）。
  - 重载见下下节 "PL/SQL：Oracle Database Free 23.26 上的重载子程序"。
- **错误。**
  - 子程序中无人处理的错误逐层加上每次调用的 ORA-06512 行：抛出处、调用方的调用处，依此类推（实测：第 4、8、11 行）。子程序处理程序里的 `RAISE;` 与块中一样，把它自己的行加在其他行之前。
  - 没有 RETURN 而结束的函数是 ORA-06503 "PL/SQL: function returned without value"，行号先是它最后一条语句的行，再是调用的行（实测）。
- **尚未实现，予以拒绝：** NOCOPY 参数、作为记录或集合一部分的 OUT 或 IN OUT 实参，以及除 IS 或 AS 带体以外的子程序声明形式（DETERMINISTIC、LANGUAGE、EXTERNAL 等）。

<a id="plsql-stored"></a>

## PL/SQL：Oracle Database Free 23.26 上的存储子程序和包

对 Pro*COBOL 嵌入的存储 PROCEDURE、FUNCTION 和 PACKAGE（Pro*COBOL Programmer's Guide 23, 6-16 "Creating Stored Subprograms"），解释器按 PL/SQL Language Reference 23 第 15 章（"CREATE PROCEDURE Statement"、"CREATE FUNCTION Statement"、"CREATE PACKAGE Statement"、"CREATE PACKAGE BODY Statement"）、第 8 章（子程序）和第 7 章（"Static SQL"，其体内的 SQL 语句）实现，把它们保存在创建它们的连接的会话里。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。测试是 crates/cobaltite-plsql 的 tests/sessions.rs 和 Pro*COBOL 程序 apps/cobaltite-cli/tests/oracle/stored.cbl、storedsql.cbl，后者在 Oracle Database 上、用答案时以及旁边带解释器时都运行，结果逐字节相同。

- **保存什么。** `plsql = "interpreter"` 时，无论有没有 connect，CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE] PROCEDURE、FUNCTION、PACKAGE 和 PACKAGE BODY 都交给解释器；DROP PROCEDURE、FUNCTION 和 PACKAGE [BODY] 删除它们；SQL 的 CALL 运行存储过程或函数（CALL ... INTO 的目标得到函数的值）。
- **错误。**
  - 没有 OR REPLACE 创建已存在的名字是 ORA-00955 "name is already used by an existing object"。
  - 删除不存在的对象是 ORA-04043 "Object NAME does not exist."（带句点）。对没有体的包执行 DROP PACKAGE BODY 也一样。
  - CALL 不存在的子程序是 ORA-06576 "not a valid function or procedure name"。
  - 没有说明的 CREATE PACKAGE BODY 予以拒绝：Oracle 编译它时报错（PLS-00304 和 PLS-00201），并留下无效的体。
- **包。**
  - 在说明中声明的变量是会话中的包变量，块用 `package.name` 看到它们，并且它们在各块之间保持值；包体的子程序按名字看到它们，以及包的类型、异常和子程序。
  - CREATE PACKAGE BODY 按说明和体合在一起的声明编译体中的每个子程序；说明中没有体的子程序与前向声明一样报 PLS-00328。
- **SQL 语句。** 存储子程序和包体按块相同的路径运行静态 SQL（SELECT INTO、INSERT、UPDATE、DELETE、MERGE、COMMIT、ROLLBACK、SAVEPOINT）：有连接时由数据库解析和执行，没有时由输入描述的答案执行。CREATE 在其源文本自己的作用域里把每条语句解析一次，每次调用都运行这一解析结果。语句中的 PL/SQL 名字（参数、局部变量、包体的包变量）是它的绑定变量，在答案的 `with` 中也按名字匹配；SELECT INTO 的目标可以是包变量，包成员的 SQL 读写它们。包的类型、异常和变量属于其子程序的作用域，在它们的 PL/SQL、处理程序和 SQL 中都可见。声明或参数中不带长度的 VARCHAR2 或 CHAR 按 32767 字节和 1 处理（实测：DECLARE X VARCHAR2; 和参数 P_NAME IN VARCHAR2 在 Oracle Database Free 23.26.4 上能编译）。
- **尚未实现，予以拒绝：** NOCOPY 参数、AUTHID 和除 OR REPLACE、EDITIONABLE 以外的 CREATE 子句、没有说明的包体、块所在会话以外的模式和类型，以及块的静态 SQL 所拒绝的内容（它接受的类型以外的列和变量，以及 RETURNING INTO 的 BULK COLLECT）。

<a id="plsql-overloads"></a>

## PL/SQL：Oracle Database Free 23.26 上的重载子程序

对块内、包的说明与体中、以及会话的存储子程序中同名的多个 PROCEDURE 和 FUNCTION，解释器按 PL/SQL Language Reference 23 第 8 章（"Overloading Subprogram Names"、"Overload Errors"）、第 9 章（"Static Subprogram References"）和第 15 章（"CREATE PACKAGE Statement"、"CREATE PACKAGE BODY Statement"）实现。页面没有说明的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/overloads.toml，也在 Oracle 上运行；tests/sessions.rs 和 Pro*COBOL 程序 apps/cobaltite-cli/tests/oracle/overload.cbl 检查包和存储的重载，后者在 Oracle Database 上以及旁边带解释器时都运行。

- **什么是重载，什么是重复。**
  - 同名的两个声明在参数个数、类型或模式不同，或一个 FUNCTION 和一个 PROCEDURE 有同一参数列表，或两个 FUNCTION 只在返回类型上不同时，是不同的重载。这些都能编译（实测）。
  - 种类、返回类型、参数类型和模式都相同的两个声明是重复：在第二个处报 PLS-00305 "previous use of 'P' (at line N) conflicts with this use"。在块或包体中随后报 "PL/SQL: Item ignored"；在包的说明中编译结束（"PL/SQL: Compilation unit analysis terminated"，第 0 行第 0 列）。
  - 只在模式（IN、OUT、IN OUT）或只在返回类型上不同的重载能编译，但每次调用都有歧义：PLS-00307（实测了 IN 与 OUT、OUT 与 IN OUT 用变量和字面量，以及返回 NUMBER 和 VARCHAR2 的函数）。
- **调用如何选择。**
  - 语句中只考虑 PROCEDURE，表达式中只考虑 FUNCTION；两者有同一参数列表时，`P(1);` 运行过程，`x := P(1);` 运行函数（实测）。
  - 每个重载必须能按位置或按名字（`name => value`）接受实参，省略的参数有默认值。使用默认值的候选与不使用默认值的候选同样竞争：`P(X NUMBER)` 和 `P(X NUMBER, Y NUMBER := 2)` 都匹配 `P(1)`，是 PLS-00307。
  - 每个实参对每个参数有一个级别：0 同类型，1 同族内转换或子类型，2 其他隐式转换；总和最低的重载胜出，两个总和相同则在调用处报 PLS-00307 "too many declarations of 'P' match this call"，并报 "PL/SQL: Statement ignored"。没有一个重载能接受实参时报 PLS-00306 "wrong number or types of arguments in call to 'P'"。
  - 实测的级别：
    - `NUMBER` 和 `VARCHAR2`：`1` 选 NUMBER，`'a'` 选 VARCHAR2，DATE 选 VARCHAR2，NULL 是 PLS-00307。
    - `PLS_INTEGER`（和 `BINARY_INTEGER`）与 `NUMBER`：`1` 选 PLS_INTEGER，`1.5` 选 NUMBER，`'1'` 选 NUMBER；PLS_INTEGER 与 INTEGER 用 `1` 选 PLS_INTEGER。
    - 对重载而言 `INTEGER` 和 `NUMBER` 是同一类型：`1`、`1.5`、NUMBER 变量和 INTEGER 变量都是 PLS-00307（实测）。
    - `CHAR` 和 `VARCHAR2` 是同一类型：两者重载时 CHAR 或 VARCHAR2 变量、字面量、数值或 NULL 都是 PLS-00307。
    - `DATE` 和 `TIMESTAMP`：DATE 字面量选 DATE，TIMESTAMP 字面量选 TIMESTAMP，文本 `'2020-01-01'` 是 PLS-00307；NUMBER 和 DATE 重载时文本也是 PLS-00307。
    - BOOLEAN 不匹配 NUMBER 和 VARCHAR2：PLS-00306。
  - 命名参数按每个重载的参数名匹配：`P(A NUMBER, B VARCHAR2)` 与 `P(A VARCHAR2, B NUMBER)` 时，`P(A => 1, B => 'x')` 和 `P(B => 'x', A => 1)` 都选第一个；`P(A NUMBER := 1, B NUMBER := 2)` 与 `P(A NUMBER, B VARCHAR2)` 时，`P(A => 1, B => 2)` 选第一个，`P(B => 'x', A => 1)` 选第二个。参数都有默认值的重载使 `P;` 为 PLS-00307，而 `P(2)` 和 `P('b')` 分别选 NUMBER 和 VARCHAR2。
  - 参数模式不参与选择：只在模式上不同的重载每次调用都是 PLS-00307；被选中的重载的 OUT 参数给字面量时，在实参处报 PLS-00363，与单个子程序一样。
- **包。**
  - 说明声明重载，体按签名定义每个重载；说明中的重载没有体时，在说明的声明处报 PLS-00323 "subprogram or cursor 'P' is declared in a package specification and must be defined in the package body"（SQL*Plus 作为警告显示，USER_ERRORS 在说明的名字处；通过 EXECUTE IMMEDIATE 动态 CREATE OR REPLACE PACKAGE BODY 抛出 ORA-24344 "A compilation error occurred while creating an object."）。
  - 只在体中声明的子程序是私有的：体及其子程序可以调用，外部调用在包中的名字处报 PLS-00302 "component 'HIDDEN' must be declared"。
- **会话的存储子程序。** Oracle Database 对一个名字只保留一个独立子程序：换参数列表的第二次 CREATE 用 OR REPLACE 会替换它（USER_OBJECTS 中只有一个对象），没有 OR REPLACE 是 ORA-00955 "name is already used by an existing object"。解释器在会话中保留不同签名的重载（CREATE OR REPLACE 添加新签名的重载，替换同签名的重载）；没有 OR REPLACE 时已存在的名字与 Oracle Database 一样是 ORA-00955。选择规则同上。
- **尚未实现，予以拒绝：** 这里未列出的重载其他部分、NOCOPY、AUTHID、没有说明的包体，以及子程序的其他拒绝项。

## PL/SQL：Oracle Database Free 23.26 上的异常

解释器遵循 PL/SQL Language Reference 23 第 12 章，以及第 14 章的 Exception Declaration、Exception Handler、EXCEPTION_INIT Pragma、RAISE Statement、SQLCODE Function、SQLERRM Function 各页。手册没写的，在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20）。用例在 crates/cobaltite-plsql/tests/cases/exceptions.toml。

- **Oracle 与手册不同之处。** 解释器按手册做，对应用例标 `oracle = false`。
  - 最外层块的声明引发的异常：Example 12-16 写的是不被处理，"ORA-06512: at line 2"；Oracle 却运行了同一块的处理器（就用该示例实测）。嵌套块中的则如手册所写，交给外层块。
  - RAISE_APPLICATION_ERROR 第三个参数为 NULL：手册写除 TRUE 外都替换错误栈；Oracle 保留了错误栈，同 TRUE。
  - EXCEPTION_INIT 用 -1000000：手册只允许大于 -1000000 的码，Oracle 接受了。没有页面说明其效果，解释器拒绝。
- **错误栈。**
  - ORA-06512 的行号是引发异常的语句开始的行：赋值语句第二行出的错，报在赋值语句所在行。
  - 异常经过不处理它的块时只带这一行。
  - `RAISE;` 把自己的行加在前面：`ORA-06512: at line 8`，然后 `at line 5`。
  - 在处理器中引发的异常排在前，被处理的异常连同它的行跟在后。处理器内块中的异常、对正在处理的 ZERO_DIVIDE 执行 `RAISE ZERO_DIVIDE` 都是这样。
  - RAISE_APPLICATION_ERROR 带 TRUE 时保留下面的栈，不带（或 FALSE）时替换。
  - 错误 -20000 到 -20999 没有 `Help:` 行。
- **SQLCODE 和 SQLERRM。**
  - 处理器外是 0 和 `ORA-0000: normal, successful completion`，处理器结束后也是。
  - 取正在运行的最内层处理器的异常；内层块的处理器结束后回到外层的。
  - 没有 EXCEPTION_INIT 的用户定义异常是 1 和 `User-Defined Exception`；未处理时是 ORA-06510。
  - SQLERRM 最多 512 字节，保留错误的细节（`... value or conversion error: number precision too large`）。
  - SQLERRM(n) 接受数字或文本并四舍五入（-1475.7 是 ORA-01476）；SQLERRM(NULL) 是 NULL；-20000 到 -20999 给出 `ORA-n: `。
  - 预定义异常的 SQLERRM(-code) 文本即 Table 12-3 各码，实测所得；DUP_VAL_ON_INDEX、INVALID_NUMBER、TOO_MANY_ROWS 的插入值为空。
- **编译错误及其报告位置。**
  - 处理器外的 `RAISE;` 是 PLS-00367；RAISE 变量是 PLS-00485，RAISE 未声明的名字是 PLS-00201，都在名字处。
  - 处理器中：OTHERS 与其他异常并列是 PLS-00369，OTHERS 不在最后是 PLS-00370，一个异常出现在两个处理器是 PLS-00483，都报在 WHEN 处。未声明的名字是 PLS-00201，报在名字处；变量是 PLS-00485，报在变量声明处。同一处理器中同一异常出现两次不是错误。
  - 这些处理器错误中的第一个，在最外层块中结束编译；在作为语句的块中，是块处的 "Statement ignored"，编译继续。
  - EXCEPTION_INIT：对其后才声明的异常是 PLS-00109，报在名字处；对变量是 PLS-00704，报在变量声明处并结束编译；对 -1403、0 或 100 以外的正数是 PLS-00701，报在异常声明处。
  - 带参数的 SQLCODE、带两个参数或 BOOLEAN 参数的 SQLERRM 是 PLS-00306，报在名字处；`SQLCODE := 1` 是 PLS-00321；异常作为赋值的值是 PLS-00382。
  - 从处理器 GOTO 到本块主体、从主体 GOTO 进处理器是 PLS-00375；从处理器 GOTO 到外层块的标签是允许的（手册如此写）。
- **因 Oracle 的行为没有页面解释而拒绝：**
  - 在处理器内的处理器中引发的异常：Oracle 只给出 ORA-01422，插入值不同，也没有行号。
  - 由 RAISE 引发且未被处理的 DUP_VAL_ON_INDEX、INVALID_NUMBER、TOO_MANY_ROWS：Oracle 给出 `... number of rows (1)`，没有行号。
  - 不是 Oracle 错误的码的 SQLERRM（` 99999: non-ORACLE exception `）、超过 2048 字节的 RAISE_APPLICATION_ERROR 消息、赋值的值以外的表达式中的异常。
- **23 版的文本** 与 26 版相同：26ai 的 Error Help 页面（reference/oracle/database-error-help）列出 26ai、21c 和 19c，没有 23ai 的。

<a id="plsql-versions"></a>

## PL/SQL：19、21、23 和 26 版

解释器用于 Oracle Database 19、21、23 和 26（`kind = "oracle:V"`）。其他版本拒绝：Error Help 页面只有 26ai、21c 和 19c 三个标签，20c 和 19 之前版本的文本未知。19 和 21 的文本没有在 Oracle Database 19 或 21 上实测；它们取自 Error Help 页面的 19c 和 21c 标签（docs.oracle.com/en/error-help/db/<error>/，2026-12-21 获取）以及 Database Error Messages 19 和 21（reference/oracle/database-error-messages-19.pdf 和 database-error-messages-21.pdf）。23 和 26 的文本是 26ai 的文本，在 Oracle AI Database 26ai Free 23.26.4 上实测（见上）。

- **19 和 21 的消息。** 对解释器知道的错误，19c 和 21c 标签的文本彼此相同，与 26ai 不同的是：ORA-00001、ORA-01001、ORA-01006、ORA-01008、ORA-01017、ORA-01410、ORA-01422、ORA-01428、ORA-01722、ORA-01830、ORA-01843、ORA-01898、ORA-04043、ORA-06502、ORA-06503、ORA-06513 和 ORA-06532；由 crates/cobaltite-plsql/src/run.rs 的 `old_messages` 给出。解释器给出的 PL/SQL 编译消息（PLS-n）在 19、21 和 26ai 中相同；PLS-00854 到 PLS-00863 只属于 21c（扩展迭代器）。
- **`Help:` 行** 只属于 23 和 26：Database Error Messages 19 和 21 没有这一行，Error Help 页面的 19c 和 21c 标签也没有。
- **ORA-03056 和 ORA-03057** 在 Database Error Messages 21 中有，在 19 中没有。对 Oracle Database 19，解释器拒绝在 21 和 26 中为这两条错误的编译错误，因为没有页面说明 19 给出什么。
- **21c 有而 19 没有的功能。** FOR 的扩展迭代器随 Oracle Database 21c 出现（PL/SQL Language Reference 21，1.1.1 和 5.2.2）：步长范围（`BY`）、单表达式控制与 `REPEAT`、集合控制（`VALUES OF`、`INDICES OF` 和 `PAIRS OF`）、停止谓词 `WHILE` 和跳过谓词 `WHEN`、`MUTABLE` 和 `IMMUTABLE`、显式迭代变量类型、多个控制，以及游标迭代控制中的游标变量或 `REVERSE`。Oracle Database 19 只有 `FOR index IN [REVERSE] lower_bound .. upper_bound` 和显式游标或查询的游标 FOR 循环，后者不能是游标变量，也没有 `REVERSE`（PL/SQL Language Reference 19，FOR LOOP Statement、Cursor FOR LOOP Statement、Restrictions on Cursor Variables）。限定表达式的 `OTHERS` 选择器随 Oracle Database 21c（21.3 版）出现（PL/SQL Language Reference 21，1.1.2；19，`qualified_expression ::=`）。对 Oracle Database 19，解释器拒绝使用其中任何一项的块：19 的语法错误没有页面记载，也没有实测。
- **保留字** 在 11.2 到 26 中相同，共 85 个（crates/cobaltite-plsql-base/src/reserved.rs；PL/SQL Language Reference 19、21、23 和 26，Table D-1）。
- **未实测。** 这里没有运行 Oracle Database 19 和 21。因此 19 和 21 的文本以及其解析器的 PLS-00103 都是未实测的；被 19 拒绝的块在 Oracle Database 19 中给出什么，没有复现。ORA-06512 中 `SYS.DBMS_OUTPUT` 和 `SYS.DBMS_RANDOM` 的行号是 26ai 的实测值。
- 测试：crates/cobaltite-plsql/tests/versions.rs，以及 `a_description_with_a_database`（crates/cobaltite-description）。

<a id="plsql-static-sql"></a>
## PL/SQL：Oracle Database Free 23.26 上的静态 SQL

解释器依据 PL/SQL Language Reference 23 第 7 章（Description of Static SQL、Implicit Cursors）、第 14 章的 SELECT INTO Statement 和附录 B（PL/SQL Name Resolution）。手册没写的，在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20）。用例在 crates/cobaltite-plsql/tests/cases/sql.toml；解释器把其中的 SQL 交给同一个数据库来跑，每个用例都与 Oracle 一致。

- **名字。** 列遮住同名的变量（`WHERE N = N` 对每行为真）。不是列的变量，包括带块标签的（`B.N`），是绑定变量。
  - 解释器用 DBMS_SQL.PARSE 让数据库解析每条语句；数据库在某个名字处报 ORA-00904 或 ORA-00984（`VALUES (K, T)`）时，把它改为绑定变量。
- **SELECT INTO。**
  - 没有行：ORA-01403，行号是语句开始的行；目标不变，SQL%ROWCOUNT 为 0。
  - 多于一行：未处理时是 `ORA-01422: exact fetch returned more than the requested number of rows (1)`，没有 ORA-06512 行；处理时目标是第一行，SQL%ROWCOUNT 为 1，SQLERRM 的插入为空。
  - 文本放入 NUMBER 而它不是数字，或放入太短的 VARCHAR2，与赋值一样是 ORA-06502；DATE 放入 VARCHAR2 按 NLS_DATE_FORMAT（`31-JAN-24`）。
  - 记录目标（`%ROWTYPE` 或 `TYPE RECORD`）按位置得到各列，像赋值一样转换：NUMBER、VARCHAR2、DATE 字段的记录用其他类型的列做 `SELECT NAME, ID, D INTO R` 时，在语句所在行是 ORA-06502 `character to number conversion error`；DATE 列进入 DATE 字段按 NLS_DATE_FORMAT 读取。
  - 记录的字段数与 SELECT INTO 的列数相同，标量 SELECT INTO 的目标数也与列数相同：列较少是 `PL/SQL: ORA-00913: too many values`，列较多是 `PL/SQL: ORA-00947: not enough values`，位置在 INTO 列表之后的记号（`FROM`），语句开始处带 `PL/SQL: SQL Statement ignored`。记录与任何其他目标一起出现在 SELECT INTO 中，在语句开始处是 PLS-00494，在记录处带 `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause`，并在语句开始处带 SQL Statement ignored（Oracle Free 23.26.4 实测）。
- **SQL%ROWCOUNT、SQL%FOUND、SQL%NOTFOUND、SQL%ISOPEN。**
  - 第一条语句之前：NULL、NULL、NULL、FALSE。
  - INSERT、UPDATE、DELETE 之后：处理的行数；有行时 FOUND 为 TRUE。
  - COMMIT、ROLLBACK、ROLLBACK TO、SAVEPOINT 之后：0，FOUND 为 FALSE。
  - 数据库报错（ORA-00001）之后：0。
- **数据库的错误。** ORA-00001 带有其详情的 ORA-03301 行和语句的 ORA-06512 行；SQLERRM 含这两行，SQLCODE 为 -1，DUP_VAL_ON_INDEX 能处理它。
- **编译错误。**
  - 名字的 ORA-00904：在名字处 `PL/SQL: ORA-00904: "NN": invalid identifier`，然后在语句开始处 `PL/SQL: SQL Statement ignored`；编译继续下一条语句。DBMS_SQL 给出相同的消息和位置。
  - 常量作目标：PLS-00403；未声明的目标：PLS-00201。两者都在目标处带 `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause`，语句被忽略。
  - `SQL%BOGUS`：在属性处 PLS-00207，Statement ignored。
- **WITH、LOCK TABLE 和 SET TRANSACTION**（2026-12-21 实测）。DBMS_SQL.PARSE 接受 `WITH W AS (SELECT N FROM T) SELECT N FROM W`，DESCRIBE_COLUMNS 给出它的列；它也接受 `LOCK TABLE T IN SHARE MODE` 和 `SET TRANSACTION READ ONLY`，没有列。
  - `WITH ... SELECT ... INTO` 得到其行，SQL%ROWCOUNT 为 1；WITH 子句中的 PL/SQL 变量和其他地方一样是绑定变量。
  - LOCK TABLE：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE。
  - SET TRANSACTION：SQL%ROWCOUNT 为 0。正如 LR 23 的 7-51 所说，它必须是事务中的第一条语句：在已开始的事务之后，Oracle 报 ORA-01453 "SET TRANSACTION must be first statement of transaction"。
- **BULK COLLECT INTO**（LR 23 第 13 章 BULK COLLECT Clause，13-26；2026-12-21 实测）。用例在 sql.toml。
  - 所有行都进入集合；SQL%ROWCOUNT 是行数。没有行时不引发异常：集合为空（COUNT 0），SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE，SQL%NOTFOUND 为 TRUE。
  - 整个集合被替换：关联数组原有的元素消失（两行之前有 a(5) 和 a(10)，之后只有 a(1) 和 a(2)）；null 的嵌套表被初始化。
  - 列像赋值一样转换为元素类型：数字进入 VARCHAR2 集合，表示数字的文本进入 NUMBER 集合。
  - 以 VARCHAR2 为索引的关联数组在目标处报 PLS-00657，并在该处带 `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause`，在语句开始处带 `PL/SQL: SQL Statement ignored`。不是集合的目标由解释器拒绝，因为 Oracle 的 PLS-00497 报在别处（标量报在语句开始处，记录报在目标处）。
- **RETURNING INTO**（LR 23 第 14 章 RETURNING INTO Clause，14-157 至 14-160；2026-12-21 实测）。用例在 sql.toml。
  - 带 RETURNING 表达式 INTO 变量的 INSERT、UPDATE 和 DELETE 把该行的值放入变量，SQL%ROWCOUNT 为 1；记录目标得到该行的各字段。
  - 没有行时目标保持原值，SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE。RETURNING 表达式中的 PL/SQL 变量是绑定变量。
  - 多于一行时是 ORA-01422 `exact fetch returned more than the requested number of rows DML Returning: Too many rows`（完整消息，99 个字符），其修改像失败的 PL/SQL 语句一样被撤销，第一行在目标中。在其处理程序中 SQL%ROWCOUNT 对 UPDATE 和 DELETE 为 2（两行和三行都是），对 MERGE 为 0；EXECUTE IMMEDIATE 也一样（2026-12-21 用 Oracle AI Database 26ai Free 23.26.4 在 SQL*Plus 以及 sql.toml 和 cursors.toml 中实测）。带 RETURNING INTO 的静态 MERGE 在 Oracle 23.26.4 中可以执行（实测），但解析器仍拒绝它。
  - 编译时：未声明的目标在目标处报 PLS-00201，常量报 PLS-00403，两者都在目标处带 `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause`，在语句开始处带 `PL/SQL: SQL Statement ignored`；目标数与 RETURNING 表达式数相比过少或过多时，在语句后的分号处报 ORA-00947 或 ORA-00913，并在语句开始处带 SQL Statement ignored；记录的字段数与表达式数不同时也一样。
  - 记录与其他目标一起出现时，在 DML 语句处报 PLS-00494 `coercion into multiple record targets not supported`，在第一个目标处带 `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause`，在 DML 语句处带 SQL Statement ignored（2026-12-21 用 Oracle AI Database 26ai Free 23.26.4 实测）：
    - `INTO r, x`、`INTO x, r`、`INTO r, s`、常量 c 的 `INTO r, c`、未声明 zz 的 `INTO r, zz` 都一样（没有 PLS-00201）；
    - `RETURNING N INTO r, x` 是 PLS-00494，而不是 ORA-00913：记录的检查先于值的个数；
    - 在 FORALL 中位置是 DML 语句的位置，而不是 FORALL 的；
    - `INTO zz, r` 只报 PLS-00201 和 zz 处的 ORA-03057：记录之前有错误的目标时只报该目标的错误；
    - RETURNING BULK COLLECT INTO 中，记录或记录集合与其他目标一起出现时也一样（`INTO r, xs`、`INTO xs, rc`、`INTO rc, rc2`、`INTO rc, zz`）。标量 x 的 `INTO x, rc` 在语句处报 PLS-00497 和 PLS-00494，带一个 ORA-03057，仍被拒绝。
  - 拒绝：数字、文本和日期以外类型的目标（DATE 按 NLS_DATE_FORMAT 以文本返回）。
- **RETURNING BULK COLLECT INTO**（LR 23 第 13 章 BULK COLLECT Clause、FORALL Statement；第 14 章 RETURNING INTO Clause、EXECUTE IMMEDIATE Statement；2026-12-21 在 Oracle Free 23.26.4 上实测）。用例在 sql.toml。
  - 结论：与查询的 BULK COLLECT INTO 相同。每个集合得到所有行的值，按元素类型转换，并整体替换。
  - 行：
    - UPDATE 三行：SQL%ROWCOUNT 为 3，SQL%FOUND 为 TRUE，三个元素按顺序排列。
    - 没有行：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE，SQL%NOTFOUND 为 TRUE，集合为空。
    - 关联数组原有的元素被清除（a(5) 和 a(10) 不再存在）。
    - 数字可放入 VARCHAR2 集合，数字形式的文本可放入 NUMBER 集合。RETURNING 表达式中的 PL/SQL 变量是绑定变量。
    - DATE、RAW 和 BOOLEAN 集合可用。
    - 带 RETURNING 的 INSERT ... SELECT 是 ORA-03049；INSERT ... VALUES 得到一个元素。
  - VARRAY：
    - 行数超过 LIMIT 是 ORA-22165 `given index [n+1] must be in the range of [1] to [n]`。
    - VARRAY 保留能放下的 n 个元素（三行放入 VARRAY(2) 时保留 1 和 2）。
    - 语句被撤销（两行的 DELETE 放入 VARRAY(1) 后两行都还在），而处理程序中的 SQL%ROWCOUNT 仍是语句处理的行数（2）。
    - 对过小的 VARRAY 做 SELECT BULK COLLECT，错误和元素相同，SQL%ROWCOUNT 为 n。
  - FORALL：
    - 所有迭代的行一起放入（两个各删一行的 DELETE：两个元素，SQL%ROWCOUNT 为 2）。
    - 所有迭代都没有行时集合被清空。
    - 某次迭代失败（ORA-12899）时 FORALL 停止，集合得到之前各次迭代的行（SQL%ROWCOUNT 为 1，一个元素）。
    - 某次迭代使 VARRAY 溢出时是 ORA-22165：该次迭代被撤销，之前的保留，SQL%ROWCOUNT 也计入它的行（两个 DELETE 放入 VARRAY(1)：SQL%ROWCOUNT 为 2，一个元素，删除了一行）。
  - EXECUTE IMMEDIATE：
    - `'... RETURNING N INTO :1' RETURNING BULK COLLECT INTO c` 对多行、带 USING 和没有行的情况都可用。
    - 不带 RETURNING、对 DML 字符串做 BULK COLLECT INTO 是 ORA-01008。
  - 静态 DML 的编译错误：
    - 标量目标在语句开始处报 PLS-00497 `cannot mix between single row and multi-row (BULK) in INTO list`。
    - 记录目标在目标处报 PLS-00497。
    - 以 VARCHAR2 为键的关联数组报 PLS-00657。
    - 未声明的目标报 PLS-00201。
    - 常量报 PLS-00308 `this construct is not allowed as the origin of an assignment` 和 PLS-00403。
    - 每一项都在目标处带 `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause`，在语句处带 `PL/SQL: SQL Statement ignored`。
    - 目标过少或过多时，在分号处报 ORA-00947 或 ORA-00913。
  - EXECUTE IMMEDIATE 的编译错误：只在目标处报 PLS-00497 或 PLS-00657。
- **FORALL**（LR 23 第 13 章 FORALL Statement；第 14 章 FORALL Statement，14-105 至 14-107；2026-12-21 实测）。用例在 sql.toml。
  - DML 语句对每个下标执行一次；迭代变量在其中只能作为集合的下标 `a(i)` 使用，它以绑定数组绑定。SQL%ROWCOUNT 是所有迭代的行数。
  - 出错时 FORALL 停止：之前迭代的行保留，之后的迭代不执行，在其处理程序中 SQL%ROWCOUNT 是之前的行数（实测：3 个中的第 2 个重复，行数为 1）。
  - INDICES OF 稀疏关联数组和 VALUES OF PLS_INTEGER 的集合给出它们具有的下标。
  - 迭代变量出现在表达式中时，在它处报 PLS-00430，在 DML 语句处报 PLS-00435；DML 语句中没有以它为下标的集合时只报 PLS-00435。
  - SQL%BULK_ROWCOUNT(i) 是按 FORALL 下标索引的关联数组，值为每次迭代的行数（10 .. 12 得到 10、11、12）；其他 SQL 语句之后仍保留，之后的 FORALL 会替换它，超出范围的下标是 ORA-06532 `subscript outside of limit`，任何 FORALL 之前是 ORA-06531 `Reference to uninitialized collection`（2026-12-21 实测）。
  - 使 FORALL 停止的错误（ORA-00001、ORA-01422、ORA-22165）之后，失败的迭代及其后各迭代的 SQL%BULK_ROWCOUNT 为 0，下标之外是 ORA-06532（2026-12-21 用 Oracle AI Database 26ai Free 23.26.4 实测：三个中第二个重复时为 1、0、0）。
  - **放入标量或记录的 RETURNING INTO**（不带 BULK COLLECT；LR 23 第 13 章 FORALL Statement；第 14 章 RETURNING INTO Clause；手册没有说明；2026-12-21 用 Oracle AI Database 26ai Free 23.26.4 实测）。结论：第一次迭代可以返回一行，之后的迭代不能返回行。
    - 第一次迭代：没有行时目标不变，一行放入目标，两行以上是 TOO_MANY_ROWS，第一行在目标中，SQL%ROWCOUNT 为 2，与单独的语句一样。
    - 之后的迭代返回行时是 TOO_MANY_ROWS，第一次没有行也一样（`nums(9, 1)`，以及第三次的 `(9, 8, 2)`）。其修改被撤销，之前的迭代保留，目标保持第一次迭代给的值。
    - 处理程序中的 SQL%ROWCOUNT：之前的行数，对 UPDATE 和 DELETE 加 1（该迭代有三行时也是），对 INSERT 和 MERGE 加 0。例：每次更新一行的两次 UPDATE 为 2，`nums(9, 1)` 为 1，两次 INSERT 为 1。
    - 之后的迭代没有行时不是错误（`nums(1, 9)`：SQL%ROWCOUNT 为 1，第一次的值）。
    - 带 SAVE EXCEPTIONS 时，每个引发它的迭代以 ERROR_CODE 1422 保存，不计行数，其他迭代继续（`nums(1, 2, 9)`：ORA-24381，SQL%ROWCOUNT 1，下标 2 处一个异常；`nums(9, 1, 2)`：两个，在 2 和 3）。
    - 未处理时：`ORA-01422: exact fetch returned more than the requested number of rows (1)`，没有 ORA-06512 行，与 SELECT INTO 一样。
  - **SAVE EXCEPTIONS 和 SQL%BULK_EXCEPTIONS**（LR 23 第 13 章 FORALL Statement、Handling FORALL Exceptions After FORALL Statement Completes；第 14 章 FORALL Statement，14-105 至 14-107；2026-12-21 实测）。
    - 每次迭代的错误被保存，迭代继续；有错误时在迭代之后引发 ORA-24381 `error(s) in array DML`，SQLCODE 为 -24381，位置在 FORALL 所在行；没有错误时不引发任何异常，SQL%BULK_EXCEPTIONS.COUNT 为 0。用 OCI 实测时，未处理的 ORA-24381 使块结束而不报错（SQL*Plus 显示该错误和失败的迭代）；手册说会引发，所以该用例为 `oracle = false`。
    - SQL%BULK_EXCEPTIONS(i).ERROR_INDEX 是从 1 起数的迭代序号（`t(10, 1, 20, 2)` 的错误是第 2 和第 4 次；INDICES OF 稀疏关联数组的键为 100 到 400 时同样是 2 和 4），`.ERROR_CODE` 是正的 ORA 错误码（重复是 1）。SQL%ROWCOUNT 是成功结束的迭代的行数（4 次中的 2）。
    - 任何 FORALL 之前，SQL%BULK_EXCEPTIONS.COUNT 和 `(i)` 是 ORA-06531；下标为 0 或大于 COUNT 是 ORA-06532；NULL 下标是 ORA-06502 "NULL index table key value"。
  - 下界大于上界的范围（`FORALL i IN 5 .. 1`，或 INDICES OF ... BETWEEN）什么也不做：SQL%ROWCOUNT、SQL%FOUND、SQL%BULK_ROWCOUNT 和 SQL%BULK_EXCEPTIONS 保持原样（实测：之前更新的一行仍在，SQL%BULK_ROWCOUNT(1) 仍是 ORA-06531）。
  - 空集合的 VALUES OF 不执行迭代：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE，SQL%BULK_ROWCOUNT 为空（取下标是 ORA-06532），SQL%BULK_EXCEPTIONS.COUNT 为 0。
  - **FORALL ... INDICES OF 和 VALUES OF**（LR 23 第 14 章 FORALL Statement，14-106 和 14-107；2026-12-21 在 Oracle Free 23.26.4 上实测）。用例在 forall.toml。
    - 编译时，每个错误之后都在关键字 INDICES 或 VALUES 处报 `PL/SQL: Statement ignored`，且不检查 DML 语句（不报 PLS-00435）：未声明的名字在名字处是 PLS-00201；不是集合的变量，以及以 VARCHAR2 为下标类型的关联数组，在名字处是 PLS-00668 `Type of expression should be a collection type`。
    - VALUES OF：任何元素的 VARRAY 在类型的 VARRAY 处是 PLS-00707 `unsupported construct or internal error [2645]`；元素不是 PLS_INTEGER、BINARY_INTEGER 或其子类型（NUMBER、INTEGER、记录）的集合在类型的 TABLE 处是 PLS-00667 `Element type of associative array should be pls_integer or binary_integer`。BINARY_INTEGER、NATURAL、SIMPLE_INTEGER 和 POSITIVE 可以使用。
    - INDICES OF 接受元素为记录的关联数组（DML 语句中可用 `a(i).n`）、稀疏嵌套表和带 BETWEEN 的 VARRAY；VALUES OF 稀疏的 PLS_INTEGER 嵌套表跳过已删除的元素。
    - 集合没有的元素（关联数组没有该键、已删除的元素、超出末尾、VARRAY 的下标 0、未初始化的集合）在它的迭代处是 ORA-22160 `element at index [i] does not exist`：SQL%ROWCOUNT 是之前迭代的行数（1、1、2、0 和 0）。VALUES OF 的 NULL 值在之前迭代之后是 ORA-22160 `element at index [null] does not exist`（SQL%ROWCOUNT 为 1）。带 SAVE EXCEPTIONS 时两者都被保存：ORA-24381，SQL%ROWCOUNT 为 2，ERROR_INDEX 为 2，ERROR_CODE 为 22160。
  - 拒绝：DML 语句中放入标量的 RETURNING INTO（Oracle 报 ORA-01422 DML Returning: Too many rows；RETURNING BULK COLLECT INTO 已实现，见上）。
- **WHERE CURRENT OF**（LR 23 第 14 章 UPDATE Statement Extensions、DELETE Statement Extension；第 7 章 7-53，SELECT FOR UPDATE and FOR UPDATE Cursors；SQL Language Reference 23，SELECT，FOR UPDATE Clause；Oracle Free 23.26.4 实测）。用例在 cursors.toml 和 tests/sessions.rs。
  - UPDATE 和 DELETE 修改声明为 FOR UPDATE 的显式游标上一次 FETCH 取到的行，SQL%ROWCOUNT 为 1。下一次 FETCH 移到下一行；不再 FETCH 时再次修改同一行；COMMIT 或 ROLLBACK 之后仍修改当前行。
  - FETCH 之前，或 FETCH 没有取到行之后，是 ORA-01410 `The ROWID is invalid.`；游标未打开或已关闭是 ORA-01001 `cursor number is invalid or does not exist`，都带语句所在的 ORA-06512 行。
  - 编译时，在游标名字处：没有 FOR UPDATE 的游标是 PLS-00404 `cursor 'C' must be declared with FOR UPDATE to use with CURRENT OF`，未声明的名字是 PLS-00201，游标变量是 PLS-00413 `identifier in CURRENT OF clause is not a cursor name`；同一位置各有 `PL/SQL: ORA-03058: "C": invalid cursor name in WHERE CURRENT OF clause`，然后在语句处 `PL/SQL: SQL Statement ignored`。
  - 有数据库时，游标查询额外选出 ROWID 作为最后一列，FETCH 去掉它，语句为 `ROWID = :placeholder` 并带上该值。用答案时，游标查询给出它的列，其 ROWID 是占位符，UPDATE 或 DELETE 的答案是按原样写的语句（`WHERE CURRENT OF C`）。带这种游标和语句的存储子程序走同一路径（tests/sessions.rs）。
- **静态 SQL 中 8191 个字符的文本绑定变量**（2026-12-21 在 Oracle Free 23.26.4 上实测；客户端把文本绑定为 VARCHAR2(8191)，32764 字节，见上）。用例在 sql.toml。
  - 8191 个字符的 `LENGTH(:1)` 为 8191。
  - `SELECT S INTO :1` 和 `SELECT ROWID INTO :1` 写入这样的变量（它们的 LENGTH 为 3 和 18）。
  - `WHERE ROWID = :1` 是 ORA-01410 `The ROWID is invalid.`；`WHERE DUMMY = :1` 是 ORA-01722 无法把 'X' 转换为数字；以空格补到 8191 个字符的 '01-JAN-24' 赋给 DATE 变量后与 DATE '2024-01-01' 相等。
- **列数与目标数不同的 SELECT INTO**（2026-12-21 实测）：列多于目标时是 ORA-00947 `not enough values`，列少于目标时是 ORA-00913 `too many values`，报在目标之后的记号（FROM、WHERE 或分号）处，在语句开始处带 SQL Statement ignored。
- **DATE、TIMESTAMP、RAW、ROWID 和 BOOLEAN 的列与变量**（LR 23 第 4 章 PL/SQL Data Types；2026-12-21 在 Oracle Free 23.26.4 上实测）。用例在 sql.toml；存储子程序走同一条路径（sessions.rs）。
  - DBMS_SQL.DESCRIBE_COLUMNS 给出 DATE 12、TIMESTAMP 180、RAW 23、ROWID 11、BOOLEAN 252。SELECT INTO 这些类型和 ROWID 的变量可以使用：DATE 为 31-JAN-24，TIMESTAMP 等于其字面量，RAW(3) 保存 A1B2C3（LENGTH 6，即其十六进制字符），ROWID 有 18 个字符，BOOLEAN 为 true。
  - RAW(n) 保存大写的十六进制字符：RAW(3) := 'ABC' 是 0ABC（LENGTH 4）；超过 2n 个字符是 ORA-06502 `raw variable length too long`。RAW 到 VARCHAR2 是它的十六进制文本；ROWID 到 VARCHAR2 是那 18 个字符。
  - UPDATE 的 WHERE 子句中按相应类型绑定的 RAW、DATE 和 BOOLEAN 变量能找到该行。
  - 把 DATE 或 RAW RETURNING 到 DATE 或 RAW 变量时，以文本返回值再转换。
  - 用答案时值以文本给出，并以同样方式放入变量（blocks_of_pl_sql_by_the_interpreter）。
- **SQL 的编译错误**（2026-12-21 在 Oracle Free 23.26.4 上实测）。用例在 sql.toml。Oracle 按错误消息里的位置和文面报告这些错误，而 DBMS_SQL 有些报在别处或另有文面；解释器采用 Oracle 的行、列和消息。
  - ORA-00942：SELECT、INSERT、UPDATE 和 DELETE 都在表名处报 `PL/SQL: ORA-00942: table or view does not exist`。DBMS_SQL 也报在表名处，但写作 `"COBALTITE"."NO_SUCH_T"`。
  - ORA-00932：`expression is of data type X, which is incompatible with expected data type Y`，不带 DBMS_SQL 的括号内表达式。在比较中报在比较处（`=`、`<`、`IN`、`BETWEEN`，`D = N + 1`、`1 = (SELECT D ...)` 和 CASE WHEN 也一样）；在 UPDATE 的 SET 子句中与 DBMS_SQL 一样报在表达式处。
  - ORA-00904、ORA-00984 和 ORA-00918 与 DBMS_SQL 一样报在名字或列处；ORA-22848 报在 BLOB 列处；ORA-00934 报在组函数处；ORA-01790 报在第一查询的列处，ORA-01789 报在 SELECT 处；INSERT 的 ORA-00947 和 ORA-00913 报在 VALUES 或表处（子查询的报在其 SELECT 处）；ORA-00909 报在函数处；ORA-00925 报在表处；ORA-00928 报在实参处；ORA-00911 报在 `#` 处；ORA-02000 和 ORA-00903 报在分号处。
  - 没有 FROM 的 SELECT INTO 的 ORA-00923，目标之后还有记号时报在该记号处（`SELECT N INTO v PLSQL_T` 和 `SELECT N INTO v NOFROM PLSQL_T`）；目标之后没有记号时是名字处的 ORA-00904。
  - ORA-00936 报在缺少表达式的分号或记号处；INTO 之后、FROM 之前，ORA-00936 和 ORA-00907 报在 INTO 处，因为去掉 INTO 的文本让 DBMS_SQL 指向 FROM（`SELECT N, INTO v`、`SELECT COUNT(* INTO v FROM ...`）。
  - ORA-03047 和 ORA-03049 引用到该记号为止按原文书写的语句，第一个词大写；超过时在 `...` 后给最后 30 个字符，且不拆开一个词：`...n into v from PLSQL_T whr `（26 个字符）、`...n into v from PLSQL_T where n `（30 个）、`SELECT 1 from dual whr `（没有 `...`）。
  - GROUP BY 的 ORA-00979 和 ORA-00937 是 Oracle 在执行时用 ORA-06512 引发的，不是 ORA-06550；DBMS_SQL 在解析时拒绝，所以解释器让语句执行，由数据库引发。
  - 拒绝：手册没有说明的其余编译错误；CREATE PACKAGE 中的 ORA-03047 和 ORA-03049，因为它的文本来自不止一个声明，不是该语句的原文。

### 其他类型的静态 SQL

解释器遵循 PL/SQL Language Reference 23 第 7 章 "Description of Static SQL" 和 SQL Language Reference 23 第 2 章 "Data Types"（INTERVAL YEAR TO MONTH Data Type、INTERVAL DAY TO SECOND Data Type、NCHAR Data Type、NVARCHAR2 Data Type、UROWID Data Type）；手册没有说明的，于 2026-12-21 在 Oracle AI Database 26ai Free 23.26.4 上实测。用例在 crates/cobaltite-plsql/tests/cases/static_types.toml，在 Oracle 上和解释器中都跑。

- **DBMS_SQL 的类型码。** INTERVAL YEAR TO MONTH 是 182，INTERVAL DAY TO SECOND 是 183，NCHAR 是 96 且 NATIONAL_CHARACTER 为 2，NVARCHAR2 是 1 且为 2（Pro*COBOL Programmer's Guide 10.2，Table 10-4，10-12），UROWID 是 208，CLOB 和 NCLOB 是 112，BLOB 是 113。DESCRIBE 对 182 给出年的精度，对 183 给出日的精度和秒的小数位；这种列的 %ROWTYPE 字段带有它们（YEAR(3) 接受 123-4，1111-0 是 ORA-01873，与给 INTERVAL YEAR(3) TO MONTH 赋值相同）。
- **INTERVAL。** SELECT INTO、BULK COLLECT、FETCH 和游标 FOR 循环把 INTERVAL 列放入 INTERVAL 变量、%ROWTYPE 字段和集合元素；WHERE 中的 INTERVAL 变量按其文本绑定并找到该行。INTERVAL 列放入 VARCHAR2 时按默认格式转换：`+01-02` 和 `+03 04:05:06.700000`。
- **NCHAR 和 NVARCHAR2。** SELECT INTO NCHAR(5) 和 NVARCHAR2(7) 变量，从 NCHAR(5) `AB` 和 NVARCHAR2(7) `xy簇` 得到 `AB   `（长度 5）和 `xy簇`（长度 3，LENGTHB 为 6）；放入 VARCHAR2(10) 和 CHAR(10) 得到 `AB   `（5）和 `xy簇     `（CHAR 占 10 字节）。国家字符集变量在 WHERE 中找到该行；BULK COLLECT 到 NVARCHAR2 的表可以；NVARCHAR2(2) 放 `xy簇` 是 ORA-06502 "character string buffer too small"。
  - NCHAR 或 NVARCHAR2 列的 %ROWTYPE 字段保持国家字符集种类：带 NVARCHAR2 字段的记录与带 NCHAR 字段的记录兼容，两者都不与带 CHAR 或 VARCHAR2 字段的记录兼容（两个方向都是 PLS-00382，实测 `a := b`，位置在赋值处）。NCHAR(7) 列的字段是 NCHAR(7)（`ab` 补齐后 LENGTHB 为 14）。
- **UROWID**（SQL Language Reference 23 第 2 章 "UROWID Data Type"）。SELECT INTO VARCHAR2(100) 得到 rowid 的 18 个字符，与同一行的 ROWID 相同。放入 VARCHAR2(5)、CHAR(5)、NVARCHAR2(5) 或记录字段时是不带 "character string buffer too small" 的 ORA-06502（ROWID 列放入 VARCHAR2(5) 或过长的文本则带该细节）。UROWID 变量予以拒绝：它只接受合法的 rowid，`u := 'abc'` 是 ORA-01410。
- **LOB。** SELECT INTO VARCHAR2(50) 从 CLOB `clob text` 得到 `clob text`，放入 CHAR(12) 得到 `clob text   `，从 NCLOB `nclob` 放入 NVARCHAR2(50) 得到 `nclob`。放入较短的 VARCHAR2(3)、VARCHAR2(3) 的记录字段或 NVARCHAR2(2) 是不带细节的 ORA-06502。CLOB 放入 RAW 在编译时是 ORA-00932（期望 BINARY）。解释器拒绝 BLOB：Oracle 把 HEXTORAW('0A0B') 放入 RAW(50) 得到 `0A0B`，放入 RAW(1) 是 ORA-06502，放入 VARCHAR2 得到字节对应的字符。
  - 解释器没有列的 LOB 定位符类型（DBMS_LOB 用于块内部的 LOB）：它以这个原因拒绝 BLOB 列。
- **SQL 中的记录和集合**（LR 23 第 7 章 "Description of Static SQL"）。表达式（WHERE，`WHERE N = c(1) AND N = r.N`）中记录变量的字段 `r.f` 和集合变量的元素 `c(i)` 是值；解释器把每个作为其字段或元素类型的绑定变量（以前留给数据库，得到 ORA-00904 `"R"."N": invalid identifier`）。整体记录（`WHERE N = r`）或关联数组（`WHERE N = c`）在其名字处是 PLS-00382 "expression is of wrong type"，不带 `PL/SQL: SQL Statement ignored`；块中的嵌套表或 varray 在其名字处是 PLS-00642 "local collection types not allowed in SQL statements"；编译在之后继续（实测后面还有一个 PL/SQL 错误）。

<a id="plsql-cursors"></a>
## PL/SQL：Oracle Database Free 23.26 上的游标和动态 SQL

解释器遵循 PL/SQL Language Reference 23 的第 7 章（PL/SQL Cursors：显式游标、显式游标属性、带参数的游标、游标变量）、第 8 章（PL/SQL Dynamic SQL、Native Dynamic SQL、EXECUTE IMMEDIATE Statement、Repeated Placeholder Names in Dynamic SQL Statements）、第 13 章（BULK COLLECT Clause）和第 14 章的各页（Explicit Cursor Declaration and Definition、Cursor Variable Declaration、OPEN Statement、OPEN FOR Statement、FETCH Statement、CLOSE Statement、Named Cursor Attribute、Cursor FOR LOOP Statement、EXECUTE IMMEDIATE Statement、RETURNING INTO Clause）。手册没写的部分在 Oracle AI Database 26ai Free 23.26.4 上实测。用例在 crates/cobaltite-plsql/tests/cases/cursors.toml，解释器在数据库上运行它们，每一项都与 Oracle 一致。

- **游标属性。**
  - 打开的游标在第一次 FETCH 前：`%ISOPEN` 为 TRUE，`%FOUND` 和 `%NOTFOUND` 为 NULL，`%ROWCOUNT` 为 0。FETCH 后为 TRUE/FALSE 和已取的行数；失败的 FETCH 后 `%FOUND` 为 FALSE、`%NOTFOUND` 为 TRUE，`%ROWCOUNT` 不变。
  - 未打开的游标：`%ISOPEN` 为 FALSE，`%FOUND`、`%NOTFOUND`、`%ROWCOUNT` 引发 INVALID_CURSOR（ORA-01001）；未打开的 FETCH 和 CLOSE 也一样。
  - 对已打开的游标再 OPEN 是 ORA-06511，并带两行 OPEN 语句的 ORA-06512（实测）。
- **游标变量。** 弱 REF CURSOR 和 SYS_REFCURSOR 用静态查询或动态字符串 `[USING ...]` 打开；OPEN FOR 会重新打开游标变量。`cv2 := cv; OPEN cv; CLOSE cv;` 之后，`cv2%ISOPEN` 为 TRUE，而通过 `cv2` 的 FETCH 引发 ORA-01001（实测）。
- **强 REF CURSOR RETURN。**
  - `TYPE t IS REF CURSOR RETURN r`：`r` 必须是记录类型；其他类型在 REF 处是 PLS-00362 并终止编译，未声明的名字在其处是 PLS-00201 并终止编译（实测）。
  - 静态 `OPEN cv FOR SELECT ...` 检查列数以及每列能否赋给对应字段：在 SELECT 处 PLS-00382，在 OPEN 处带 `PL/SQL: SQL Statement ignored`。NUMBER 和 VARCHAR2 可互相转换，DATE 放入 NUMBER 是 PLS-00382；DATE 放入 DATE 和 VARCHAR2 可以（实测）。强游标的动态 `OPEN cv FOR` 在游标变量处是 PLS-00455，在 OPEN 处带 `PL/SQL: Statement ignored`（实测）。
  - 赋值和参数：弱游标变量（含 SYS_REFCURSOR）与强游标互相兼容；两个强类型只有在是同一个声明的类型时才兼容，即使 RETURN 记录相同（赋值或 RETURN 在值处 PLS-00382，调用中 PLS-00306；实测）。
  - FETCH 到字段数与 RETURN 记录不同的记录是 PLS-00394，在 FETCH 处带 `PL/SQL: SQL Statement ignored`（实测）。
- **FETCH 中的 BULK COLLECT。**
  - `FETCH c BULK COLLECT INTO collections [LIMIT n]` 用各列的值替换每个目标集合；嵌套表、varray 和以 PLS_INTEGER 为键的关联数组可用，也可多个目标。`%ROWCOUNT` 累计已取行数。取满 LIMIT 行时 `%FOUND` 为 TRUE，游标在 LIMIT 前结束或没有 LIMIT 时为 FALSE；`%NOTFOUND` 相反；空取使集合为空、COUNT 为 0，`%ROWCOUNT` 不变（实测）。
  - LIMIT 必须是大于零的数：文本字面量或 NULL 在 FETCH 处是 PLS-00438（`value in LIMIT clause: ' NULL'` 或 `'x' use is invalid`，FETCH 处带 `PL/SQL: SQL Statement ignored`）；没有 BULK 的 LIMIT 在 FETCH 处是 PLS-00439；运行时 0 或负数是 ORA-06502，NULL 变量是 ORA-06500（实测）。
  - 标量目标在目标处单独给出 PLS-00497；以 VARCHAR2 为键的关联数组在目标处单独给出 PLS-00657；查询列数与目标集合数不同的弱游标变量是 ROWTYPE_MISMATCH ORA-06504（实测）。
  - `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` 也可用，SQL%ROWCOUNT 为行数；其中的 LIMIT 是语法错误（PLS-00103）。带 BULK COLLECT 或 INTO 的静态 `OPEN FOR` 查询被 Oracle 的 SQL 解析器拒绝（ORA-03049），解释器拒绝它。
- **游标变量的 FOR 循环。** 对强游标变量的 `FOR r IN cv` 使用其 RETURN 记录类型；对弱游标变量需要显式迭代类型（记录或标量，如 NUMBER），否则在游标变量处 PLS-00859，在 FOR 处带 Statement ignored（实测）。标量迭代取单列查询，记录迭代需要字段数与查询列数相同；不匹配是 ROWTYPE_MISMATCH ORA-06504，Oracle 不让任何异常处理程序捕获它（实测，与 FETCH 不同）。未打开的游标变量是 ORA-01001。循环后游标变量保持打开，`%ROWCOUNT` 为已取行数，最后一次失败 FETCH 后 `%FOUND` 为 FALSE（实测）；显式游标会关闭。
- **编译错误。**
  - 未声明的游标在名字处是 PLS-00201，带 `PL/SQL: SQL Statement ignored`；不是游标的变量是 PLS-00456；没有 FOR 的游标变量 OPEN 和对显式游标的 OPEN FOR 是 PLS-00382；`c%BOGUS` 是 PLS-00208；非游标的 `v%ISOPEN` 是 PLS-00324。
  - 游标参数错误（缺少或多余）在游标名处是 PLS-00306；FETCH 目标与列数不同在语句处是 PLS-00394；游标参数类型带长度在 `(` 处是 PLS-00103（实测）。
  - FETCH 到记录：多个目标中有一个记录时，在记录处是 PLS-00597（`expression 'R' in the INTO list is of wrong type`），语句开始处带 SQL Statement ignored；显式游标或强游标变量的行字段数与记录不同时，在 FETCH 处是 PLS-00394（实测）。
  - 带 INTO 或 OPEN FOR 字符串的 USING 中使用 OUT 或 IN OUT，在模式关键字处是 PLS-00254，并在语句处带 `PL/SQL: Statement ignored`（实测）。
  - 对没有迭代类型的弱游标变量 `FOR r IN cv`，在变量处是 PLS-00859，在 FOR 处带 Statement ignored（实测）。
- **动态 SQL。**
  - 没有 INTO 的 SELECT 不执行：SQL%ROWCOUNT 为 0，SQL%FOUND 为 FALSE（实测）。DML 和 DDL 返回处理的行数；动态 PL/SQL 块把 SQL%ROWCOUNT 设为 1（实测）。
  - 动态 SQL 语句中的重复占位符名是各自独立的位置绑定；动态 PL/SQL 块中的同名是一个绑定变量（LR 23，第 8 章 "Repeated Placeholder Names in Dynamic SQL Statements"；实测）。
  - 缺少绑定是 ORA-01008，多余绑定是 ORA-01006（实测）。
  - 动态块写入的 IN 绑定，或绑定在 RETURNING 位置的 IN 绑定，是 ORA-06536；动态块读取的 OUT 绑定，或绑定在输入位置的 OUT 绑定，是 ORA-06537。Oracle 在动态块运行前检查模式，未执行的分支也一样（实测）。
  - 未捕获的动态 PL/SQL 块错误先有自己的 ORA-06512 行，然后是外层 EXECUTE IMMEDIATE 的行（实测：ORA-01476 有两行）。
- **动态 DML 的 RETURNING INTO。** 返回多行时把第一行赋给目标并引发 TOO_MANY_ROWS；被捕获时 SQLERRM 是 `ORA-01422: exact fetch returned more than the requested number of rows DML Returning: Too many rows`；未捕获时 Oracle 给出 `... rows (1)` 且没有 ORA-06512 行（实测）。没有行时目标不变，SQL%ROWCOUNT 为 0（实测）。
- **带答案的游标 FOR 循环。** 有数据库时隐式记录的列来自 DBMS_SQL 的 describe；只有答案时，列来自带 `columns` 的答案（input.md，"PL/SQL 解释器"），没有这样的答案时循环被拒绝。
- **BULK COLLECT 到记录集合**（LR 23 第 13 章 "BULK COLLECT Clause"；2026-12-21 在 Oracle Free 23.26.4 上实测）。用例在 bulk_records.toml。
  - `SELECT ... BULK COLLECT INTO` 记录集合、`FETCH ... BULK COLLECT INTO ... [LIMIT n]` 和 `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` 把每一行作为集合的一个记录，字段按位置对应，像赋值一样转换；嵌套表、varray 和以 PLS_INTEGER 为键的关联数组的元素被替换，没有行时集合为空（`%ROWCOUNT` 和 `%FOUND` 与标量的 BULK COLLECT 相同）。
  - 记录集合是 SELECT INTO 的记录目标：列少于或多于字段，在 INTO 列表之后的记号处是 ORA-00913 或 ORA-00947；与 SELECT INTO 的其他目标一起是 PLS-00494，并在它处是 ORA-03056；与 FETCH 的其他目标一起，在它处是 PLS-00597，在 FETCH 处是 SQL Statement ignored；与 EXECUTE IMMEDIATE 的其他目标一起是 PLS-00597 和 Statement ignored。显式游标或强游标变量的行字段数与记录不同时，在 FETCH 处是 PLS-00394（实测）。
  - FETCH BULK COLLECT 检查显式游标的列类型与元素或字段：NUMBER、DATE、RAW、ROWID 和 BOOLEAN 之间以及 BOOLEAN 到文本，在第一个目标处是 PLS-00386，在 FETCH 处是 SQL Statement ignored；文本可以放入 NUMBER、DATE、RAW 或 ROWID，在运行时转换；NUMBER、DATE、RAW 和 ROWID 可以放入文本（实测）。
  - 查询的列与目标不同的游标变量：对静态查询打开时，到标量集合是 ROWTYPE_MISMATCH ORA-06504；对字符串打开时，列少是 ORA-01007 `Reference to a variable not in SELECT clause.`，到记录集合列多是不带类型的 ORA-00932；EXECUTE IMMEDIATE ... BULK COLLECT 列少是 ORA-01007，列多是不带类型的 ORA-00932（实测）。其他组合被拒绝。
  - 运行时：行数超过 varray 的上限是 ORA-22165 `given index [N] must be in the range of [1] to [L]`，标量和记录相同；文本或 RAW 过长，或 DATE 放入短的 VARCHAR2，是 ORA-06502 “Bulk Bind: Truncated Bind”；NUMBER 超出元素或字段的精度是 ORA-06502 “Bulk bind: Error in define”（实测）。
  - 拒绝：有不能接受列的字段（记录、集合）的记录集合；与 BOOLEAN 之间转换的列（NUMBER 为 0 时是 FALSE，否则 TRUE；BOOLEAN 在文本中是 1 或 0、TRUE 或 FALSE；文本 true、yes、Y、on 和 1 是 TRUE，其他文本是 ORA-61800；实测），这里不做；以及不能转换的值（Oracle 中是带 ORA-03302 详情的 ORA-01722、ORA-01858、ORA-01465 和 ORA-61800）。
- **仍然拒绝：** 带 USING、BULK COLLECT 或 INTO 的静态 OPEN FOR 查询（Oracle 的 SQL 解析器以 ORA-03049 拒绝）。

<a id="plsql-host-tables"></a>
## PL/SQL：Oracle Database Free 23.26 上块中的宿主表

解释器遵循 Pro\*COBOL Programmer's Guide 10.2 的 "Host Tables and PL/SQL"（6-10 至 6-13）：传给块的宿主表是 `INDEX BY BINARY_INTEGER` 的 PL/SQL 表，宿主表的第 1 到第 n 个元素就是它的第 1 到第 n 个元素，块返回的元素个数与执行后的 PL/SQL 表相同。手册没写的部分在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-21），用动态 SQL Method 2、`ARRAYLEN ... EXECUTE` 和数据库路径的数组绑定（crates/cobaltite-description/src/sql/oracle.rs）；apps/cobaltite-cli/tests/oracle/hosttab 分别用解释器和数据库运行。

- **元素的类型**与绑定的类型相同：数值宿主表为 NUMBER，PIC X（CHARF）宿主表为 CHAR(2000)（Pro\*COBOL Programmer's Guide 10.2，6-11，Table 6-1），PICX=VARCHAR2 为 VARCHAR2(8000)。CHAR 元素保留 OCI 给它的长度（值为 "C" 时 `LENGTH(:1(3))` 为 1），以及从同一表的另一元素复制来的长度；其他赋值把它补空格到 2000 个字符。
- **1 到 n 以外的下标：** 读取为 ORA-01403 no data found，带第 1 行的 ORA-06512；写入为 ORA-06513 "PL/SQL: index for PL/SQL table out-of-range for host language array"，在块结束后引发（块的异常处理段接不住），此时不返回任何绑定变量。
- **块内 SQL 语句**把 `:1(i)` 当值（`SELECT LENGTH(:1(2)) INTO :2 FROM DUAL`），`SELECT 42 INTO :1(1) FROM DUAL` 则把它当目标。
- **OCI 的行为，手册未写：** 第一个元素之后的 CHAR 元素被补到 2000 个字符而第一个没有时，块结束时是 ORA-01405 "The fetched column returned a NULL value"；`SELECT ... INTO` 第一个之后的元素、以及 VARCHAR2 表也如此。解释器在这里保持 PL/SQL 的语义；这一差异列在 todo.md 第 40 项。

## PL/SQL：Oracle Database Free 23.26 上的 DBMS_OUTPUT

解释器遵循 PL/SQL Packages and Types Reference 23（"PTR"）的 DBMS_OUTPUT 一章。该章没写或写法不同的地方，按 Oracle AI Database 26ai Free 23.26.4 的实测（2026-12-20）。用例在 crates/cobaltite-plsql/tests/cases/dbms_output.toml；跨块保持的状态见 tests/sessions.rs。

- **缓冲区属于会话。** `[database] plsql = "interpreter"` 的每个连接各有一个，新连接从新的开始。
  - 新会话中它是禁用的：没有调用 ENABLE 时，先 PUT_LINE 再 GET_LINE 得到状态 1（在未设 SET SERVEROUTPUT 的 SQL*Plus 中实测）。
  - 一个块放入的内容，后面的块可以取到；DISABLE 对后面的块也有效。
- **Oracle 与该章不一致之处。**
  - PUT 和 PUT_LINE 的参数名是 `A` 而不是 `ITEM`：`PUT_LINE(a => 'x')` 可以执行，`PUT_LINE(item => 'x')` 报 PLS-00306。命名参数予以拒绝。
  - "DBMS_OUTPUT Rules and Limits" 说最大缓冲区不限，但 ENABLE(2000000) 的上限是 1000000，与 ENABLE 的 Usage Notes 一致。
- **该章没写的。**
  - ENABLE 对更小的值取 2000，也接受文本（`ENABLE('3000')`）；第二次 ENABLE 保留已有的行。
  - 计入上限的只有文本的字节，不含行尾：ENABLE(2000) 时，2000 次单字符 PUT 或 222 次 9 字符的 PUT_LINE 可以放下。
  - 任何一次 GET_LINE（包括什么也没取到的）之后，下一次 PUT、PUT_LINE 或 NEW_LINE 会丢弃未取的行和 PUT 开始的未完成行。
  - PUT_LINE 放入 NULL 或 '' 得到空行，GET_LINE 返回 NULL 和状态 0。
  - 禁用时 GET_LINE 返回 NULL 和 1。
  - 数值、日期和间隔按各自的默认格式转为文本。
  - GET_LINE 取到 NUMBER 变量时转换该行（`' 12 '` 为 12；'x' 在调用所在行报 ORA-06502）。
- **GET_LINES。** 它的 lines 参数是 DBMS_OUTPUT.CHARARR（TABLE OF VARCHAR2(32767) INDEX BY BINARY_INTEGER）或 SYS.DBMSOUTPUT_LINESARRAY（VARRAY(2147483647) OF VARCHAR2(32767)）。
  - numlines 按远离零的方向四舍五入；0、负数或 NULL 什么也不取。取到的行放在集合的 1 到 m；实际少于要求时在 m+1 处补一个 NULL，数量正好时没有。集合替换原来的内容，numlines 得到 m。
  - 禁用时 m 为 0，集合为空。numlines 为 0 或更小的 GET_LINES 不会让下一次 PUT 丢弃旧行，而 numlines 大于 0 的会。
  - 其他类型的集合在调用处报 PLS-00306，字面量 numlines 在字面量处报 PLS-00363。
- **编译错误**，均在调用处报 "Statement ignored"：
  - 参数个数不对或有 BOOLEAN：在名字处报 PLS-00306。
  - GET_LINE 的 OUT 参数给了字面量：在每个字面量处报 PLS-00363，所有错误之后只报一次 "Statement ignored"。
  - 包中没有的名字：PLS-00302；单独的包名：PLS-00221；把过程当作函数调用：PLS-00222，报最后一段名字。
  - 把变量当作函数调用也是 PLS-00222，因为变量遮蔽了同名函数。
- **包内部引发的错误**，ORA-06512 的 SYS.DBMS_OUTPUT 行在调用行之前：
  - 缓冲区满：ORA-20000 "ORA-20000: ORU-10027: buffer overflow, limit of N bytes"，包行 32 和 145（PUT_LINE 后面再加 167）。
  - 一行超过 32767 字节：ORA-20000 "ORA-20000: ORU-10028: line length overflow, limit of 32767 bytes per line"，行 32 和 139（PUT_LINE 后面再加 167）。
  - GET_LINE 取到太短的变量：ORA-06502 "character string buffer too small"，行 222，带 Help 行。
  - ORA-20000 没有 Help 行。

<a id="plsql-dbms-random"></a>

## PL/SQL：Oracle Database Free 23.26 上的 DBMS_RANDOM

解释器遵循 PTR 23 的 DBMS_RANDOM 一章。该章没写或写法不同的地方，按 Oracle AI Database 26ai Free 23.26.4 的实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/dbms_random.toml。手册固定的是范围和同一粒种子重复同一序列，而不是具体数值；这里的生成器是会话中的 SplitMix64。

- **VALUE** 返回 [0, 1) 中的 NUMBER，可写作 `DBMS_RANDOM.VALUE` 或 `VALUE()`。`VALUE(low, high)` 返回 [low, high) 中的数，low 大于 high 时也一样（交换上下界）；`VALUE(5, 5)` 是 5；数字文本会转换（`VALUE('1', '2')`）；上下界有 NULL 时得到 NULL。**NORMAL** 返回标准正态分布的 NUMBER，**RANDOM** 返回 [-2^31, 2^31) 中的 BINARY_INTEGER。
- **STRING(opt, len)** 返回 len 个字符的字符串，len 按远离零的方向四舍五入；0 或负数得到 NULL，超过 4000 得到 4000 个字符。
  - 选项是不分大小写的 CHAR：u 或 U 为 A-Z（未知选项或 NULL 也默认如此），l 或 L 为 a-z，a 或 A 为 A-Z 和 a-z，x 或 X 为 0-9 和 A-Z，p 或 P 为 32 到 126 的可打印 ASCII。数字按文本处理（1 走默认）。
  - 长度为 NULL 是 SYS.DBMS_RANDOM 第 211 行的 ORA-06502 "PL/SQL: value or conversion error"，后面是调用行和 Help 行；长度文本不是数字是在调用处的 ORA-06502 "character to number conversion error"。
- **SEED** 有两个重载：数字和至多 2000 字节的文本。同一粒种子得到同一序列；`SEED(1.5)` 是 `SEED(2)`（四舍五入）；文本按字符播种。超过 2000 字节的文本是 SYS.DBMS_RANDOM 第 26 行的 ORA-06502 "character string buffer too small"。`INITIALIZE(n)` 播种并与 `SEED(n)` 得到相同序列；`TERMINATE` 之后生成器在下次调用时自行初始化。
- **编译错误**，均在调用处报 "Statement ignored"：参数个数或类型不对在名字处报 PLS-00306（只有一个参数的 VALUE、NORMAL(1)、RANDOM(1)、STRING(TRUE, 2)、SEED(TRUE)、TERMINATE(1)）；`SEED(NULL)` 两个重载都匹配，在名字处报 PLS-00307；把 SEED 当函数调用在名字处报 PLS-00222；DBMS_RANDOM 没有的名字在组件处报 PLS-00302。作为语句调用时，VALUE 报 PLS-00306，NORMAL、RANDOM 和 STRING 以其名字报 PLS-00221。表达式中不加括号时，VALUE、NORMAL 和 RANDOM 是它们的值，STRING 在 STRING 处报 PLS-00306，SEED 在 SEED 处报 PLS-00306。
- **尚未实现，予以拒绝：** 其他包；UTL_RAW 和 DBMS_LOB 见下面两节。

<a id="plsql-utl-raw"></a>

## PL/SQL：Oracle Database Free 23.26 上的 UTL_RAW、HEXTORAW 和 RAWTOHEX

解释器遵循 PTR 23 的 UTL_RAW 一章，以及 SQL Language Reference 23 的 HEXTORAW 和 RAWTOHEX 条目。页面没写或写法不同的地方，按 Oracle AI Database 26ai Free 23.26.4 的实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/utl_raw.toml，Oracle 也运行。RAW 在 `Value::Text` 中是它的大写十六进制字符（静态 SQL 的 `RAW(n)` 变量，至多 32767 字节）。

- **HEXTORAW(c) 和 RAWTOHEX(r)。** 十六进制数字大小写皆可，奇数长度前补 0（`HEXTORAW('ABC')` 是 0ABC）；空文本或 NULL 得到 NULL；数字或日期按默认文本转换；HEXTORAW 的 RAW 实参原样返回；RAWTOHEX 把文本按其十六进制字符处理（`RAWTOHEX('abc')` 是 0ABC）；命名参数是 `c` 和 `r`。非法十六进制在调用处报 ORA-06502 "PL/SQL: value or conversion error: hex to raw conversion error"，没有 SYS.UTL_RAW 行；RAWTOHEX 超过 16383 字节报 ORA-06502 "character string buffer too small"。`LENGTH(HEXTORAW('A1B2'))` 和 LENGTHB 是 4；UTL_RAW.LENGTH 是 2。
- **与文本互转。** CAST_TO_RAW(c) 取文本在数据库字符集中的字节（UTF-8：'é日' 是 C3A9E697A5），数字和日期按其文本，RAW 按其十六进制字符，NULL 或空得到 NULL。CAST_TO_VARCHAR2(r) 解码 UTF-8（C3A9 是 'é'，保留 NUL 字节）；CAST_TO_NVARCHAR2(r) 解码大端 AL16UTF16。不是合法 UTF-8 或 AL16UTF16 的字节被拒绝（Oracle 的 VARCHAR2 保留不是合法 UTF-8 的字节，UTF-8 的文本装不下）。
- **字节函数。** LENGTH、SUBSTR、REVERSE、0 到 12 个 RAW 的 CONCAT、BIT_AND、BIT_OR、BIT_XOR、BIT_COMPLEMENT、COMPARE、COPIES、OVERLAY、TRANSLATE、TRANSLITERATE 和 XRANGE 按该章的页面。
  - SUBSTR：负的 pos 从末尾算，0 当作 1，pos 和 len 四舍五入；pos 越界，或 len 为 0、负数或超过剩余长度，在第 380 行报 VALUE_ERROR。REVERSE 的 NULL 或空在第 307 行。
  - CONCAT 忽略 NULL 和空的项，什么都不剩时得到 NULL，超过 32767 字节是第 216 行的 ORA-06502 "raw variable length too long"。BIT_AND、BIT_OR 和 BIT_XOR 取较长实参的长度并复制其尾部；有一个 NULL 或空实参就得到 NULL。BIT_COMPLEMENT 对每个字节取反。
  - COMPARE 用 pad 的第一个字节（默认 00）填充，返回 0 或第一个不同处从 1 开始的位置；NULL 和空长度为 0。COPIES 把 n 按远离零的方向四舍五入；n 小于 1 或超过 32767 字节在第 290 行，n 超出 32 位是带第 290 行的 ORA-01426。
  - TRANSLATE 按字节在 from_set 中第一次出现的位置映射，对应位置没有 to_set 字节的删除，其余复制；r、from_set 或 to_set 为 NULL 或空在第 258 行。TRANSLITERATE 保持长度，from_set（默认 00 到 FF）中没有对应 to_set 字节的字节替换为 pad 的第一个字节（默认 00），r 为 NULL 或空在第 269 行。
  - OVERLAY 用 pad 的第一个字节（默认 00）把 target 填充到 pos-1 和 pos-1+len，写入 overlay 的前 len 个字节（不够时用该字节填充），pos（默认 1）和 len（默认 overlay 的长度）四舍五入；overlay 为 NULL 或空、target 为 NULL、pos 小于 1、len 小于 0 或结果超过 32767 在第 281 行。XRANGE 给出从 start_byte（默认 00）到 end_byte（默认 FF）的首字节闭区间，从 FF 回绕到 00。
- **二进制转换。** CAST_FROM_BINARY_INTEGER 和 CAST_TO_BINARY_INTEGER：BIG_ENDIAN 是 1，LITTLE_ENDIAN 是 2，MACHINE_ENDIAN 是 3（这里是 little endian）；数字按远离零的方向四舍五入；CAST_TO 接受 1 到 4 个字节（更多在第 406 行）并在高位字节补 0；endianess 不在 1 到 3 是第 416 行和第 406 行；CAST_FROM 的值超出 32 位在调用处是 ORA-01426；数字、RAW 或显式 endianess 为 NULL 得到 NULL。
  - CAST_FROM_NUMBER 使用 NUMBER 的二进制形式（0 是 80，1 是 C102，-1 是 3E6466，123.45 是 C202182E，-123.45 是 3D644E3866）；CAST_TO_NUMBER 遇到不是 NUMBER 的字节在第 388 行。
  - CAST_FROM_BINARY_FLOAT 和 CAST_FROM_BINARY_DOUBLE 是值的 IEEE 位；CAST_TO_BINARY_FLOAT 和 CAST_TO_BINARY_DOUBLE 取前 4 或 8 个字节（更少分别在第 426 和 446 行），给出转成 NUMBER 后 TO_CHAR 给出的十进制（1.5、.100000001、.10000000000000001）；FROM 的 endianess 不在 1 到 3 分别在第 436 和 456 行。从字节得到的 NaN 和无穷被拒绝。
- **CONVERT(r, to_charset, from_charset)。** AL32UTF8 或 UTF8、WE8ISO8859P1 和 US7ASCII：WE8ISO8859P1 中的 E9 在 AL32UTF8 中得到 C3A9，反过来也一样；未知字符集是第 327 行的 ORA-06502；其他字符集被拒绝。
- **编译错误**，都在语句（调用开始）处带 "Statement ignored"：UTL_RAW 没有的名字（CAST_FROM_RAW）在组件处报 PLS-00302；参数个数或族不对在调用处报 PLS-00306，每个错误的定位参数一次，错误的命名参数一次；同一命名参数两次在调用处报 PLS-00703；命名参数之后的位置参数在实参处报 PLS-00312；包作为值报 PLS-00226；包或函数作为语句以最后一个名字报 PLS-00221；RAWTOHEX 的参数是数字、或无实参的 HEXTORAW 报 PLS-00306。
- **拒绝：** 不是 UTF-8 的字节的 CAST_TO_VARCHAR2，奇数或不合法的 AL16UTF16 的 CAST_TO_NVARCHAR2，NaN 或无穷的 BINARY_FLOAT 和 BINARY_DOUBLE 值，以上以外的字符集，以及作为 CAST_FROM_BINARY_FLOAT 和 CAST_FROM_BINARY_DOUBLE 参数的 BINARY_FLOAT 或 BINARY_DOUBLE 值。

<a id="plsql-session-functions"></a>

## PL/SQL：Oracle Database Free 23.26 上的 USER、UID、SYS_CONTEXT 和 SYS_GUID

解释器遵循 SQL Language Reference 23 第 7 章的 USER、UID、SYS_CONTEXT（及其 Table 18 “USERENV Parameters”）和 SYS_GUID 条目。页面没写的地方，按 Oracle AI Database 26ai Free 23.26.4 的实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/session.toml，Oracle 也运行；`database = true` 的用例还让解释器连着数据库运行。

- **值。** 有数据库时解释器向它查询（`SELECT USER FROM DUAL`、`UID`、`RAWTOHEX(SYS_GUID())`、`SYS_CONTEXT(:1, :2)`）。没有时取 `[database.session]`（input.md）。只推出两个值，因为手册说的是同一个用户：SESSION_USER 就是 USER，SESSION_USERID 就是 UID（Table 18 的 “The name of the session user (the user who logged on)” 和 “The identifier of the session user”；USER 和 UID 指的就是会话用户）。其他参数都不推出：CURRENT_USER 和 CURRENT_SCHEMA 在定义者权限的单元中和 ALTER SESSION 之后会变，没有页面说它们等于会话用户。
- **USERENV 的参数。** Table 18 的名字逐一实测：接受 91 个。CURRENT_SQLn 是 CURRENT_SQL1 到 CURRENT_SQL7（0 和 8 是 ORA-02003）。表中的 CONNECTION_CLASS 在 23.26.4 上是 ORA-02003。其他名字都是 ORA-02003 “invalid USERENV attribute”，没有长度时带 `ORA-06512: at "SYS.STANDARD", line 476`，有长度时是 line 544。属性不去空格（`' CURRENT_SCHEMA '` 是 ORA-02003），大小写无关。
- **命名空间。** USERENV 大小写皆可；在数据库中，`' USERENV '` 和没有上下文的命名空间得到 NULL。没有数据库时其他命名空间被拒绝：它们的上下文是在数据库中创建的。
- **长度**（第三个参数，默认 256 字节）：
  - 最先转换：`SYS_CONTEXT(NULL, 'X', 'x')` 和 `SYS_CONTEXT('USERENV', 'NOPE', 'x')` 都是 ORA-01722。
  - ORA-01722 指出一个字符：`'x'` 指 x，`2.6` 指小数点，`'3 '` 指空格；超过 32 位的数指它的第一个字符（`'2147483648'` 指 2，`1e10` 指 1）。前面的空格和符号可以接受（`' 3'`、`'+3'`）。消息是 `ORA-01722: unable to convert string value containing 'c' to a number: `，末尾有一个空格，接着是 `ORA-03302: (ORA-01722 details) invalid string value: t`，然后是 SYS.STANDARD 的 line 544。SQLERRM 只有第一行。
  - NULL 得到 NULL。1 到 4096 保留那么多字节；0、负数和 4097 得到 NULL。手册说范围是 1 到 4000，其他值用默认值；23.26.4 的 PL/SQL 不是这样。
  - 命名空间或属性为 NULL 时得到 NULL，但在长度转换之后。
- **SYS_GUID** 是 16 字节的 RAW：`RAW(16)` 变量的 `LENGTH(v)` 是 32，即其十六进制字符数。放入 VARCHAR2 是 32 个十六进制字符；放入 `RAW(15)` 是 ORA-06502 “raw variable length too long”；放入 NUMBER、DATE 或 CLOB 是 PLS-00382。
- **编译错误**，都在语句处带 “Statement ignored”：
  - 在名字处报 PLS-00306：USER、UID 或 SYS_GUID 带实参；SYS_CONTEXT 带一个或四个实参、带 BOOLEAN、不带括号，或用 `length =>`（只能命名 `namespace =>` 和 `attribute =>`，顺序任意）。
  - 它们作为语句是 PLS-00221；`USER := 'x'` 是 PLS-00321；UID 放入 DATE、SYS_CONTEXT 放入 BOOLEAN 是 PLS-00382。
  - 单独的 SESSION_USER 和 CURRENT_SCHEMA 是 PLS-00201：它们是参数，不是函数。
  - 名为 USER 的局部变量遮蔽该函数。STANDARD.USER 和 SYS.STANDARD.USER 是该函数。
- **运行时：** USER 放入 NUMBER 是 ORA-06502 “character to number conversion error”，放入太短的 VARCHAR2 是 “character string buffer too small”。

<a id="plsql-time-zones"></a>

## PL/SQL：Oracle Database Free 23.26 上的时区

解释器遵循 SQL Language Reference 23（"SQL LR"）：Datetime and Interval Data Types（2-18 至 2-21）、Datetime/Interval Arithmetic（Table 2-5，2-23）、Datetime Expressions（AT TIME ZONE）、TIMESTAMP Literals（2-67）、格式元素 TZH、TZM、TZD、TZR（Table 2-18，2-97 至 2-100）和 EXTRACT（7-220）；第 7 章的 CURRENT_TIMESTAMP、LOCALTIMESTAMP、SYSTIMESTAMP、SESSIONTIMEZONE、DBTIMEZONE、TZ_OFFSET、FROM_TZ 和 SYS_EXTRACT_UTC；以及 PL/SQL Language Reference 23 第 3 章。手册没写的，是在 Oracle AI Database 26ai Free 23.26.4 上实测的（2026-12-21），包括新会话以及 `ALTER SESSION SET TIME_ZONE = '+02:00'` 和 `'-03:30'` 之后。用例在 crates/cobaltite-plsql/tests/cases/timezone.toml（Oracle 也运行）和 crates/cobaltite-plsql/tests/sessions.rs（`+02:00` 和 `-03:30` 的会话）。

- **会话的时区。** 新会话的 SESSIONTIMEZONE 和 DBTIMEZONE 都是 `+00:00`。块的文本含时区字样时，解释器从数据库各读一次；没有数据库时二者都是 `+00:00`。会话设成别的偏移时也会读到。
- **只做偏移；区域名需要数据库的时区文件，解释器没有。**
  - Oracle Database Free 23.26.4 有 `timezlrg_46.dat`（版本 46，`V$TIMEZONE_FILE`）。
  - 实测：`TIMESTAMP '2024-07-10 03:30:00 US/Eastern'` 的 TZH:TZM 为 `-04:00`、TZD 为 `EDT`、TZR 为 `US/EASTERN`，`TZ_OFFSET('US/Eastern')` 在 2026-12-21 是 `-05:00`：区域的偏移取决于那个文件，哪些名字存在也取决于它（`TZ_OFFSET('Foo/Bar')` 是 ORA-01882）。
  - 所以解释器在需要偏移的地方拒绝区域（以字母开头的时区文本）：TIMESTAMP 字面量、转成 TIMESTAMP WITH TIME ZONE 的文本、FROM_TZ、TZ_OFFSET、AT TIME ZONE，以及会话或数据库时区为区域时（SESSIONTIMEZONE 和 DBTIMEZONE 本身仍返回其文本）。拒绝时给出原因。
- **字面量的偏移：** `[+|-]h:m`，时和分各一到两位，从 `-15:59` 到 `+15:00`；其他都是 TIMESTAMP 处的 PLS-00166（`+05`、`05:00`、`+05:60`、`+001:00`、`+16:00`）。不加空格的 `TIMESTAMP '2024-01-01 00:00:00+5:3'` 是 `+05:03`；`-00:00` 是 `+00:00`。
- **文本的偏移**（TZ_OFFSET、FROM_TZ、AT TIME ZONE 对每个文本结果相同）：
  - 接受：前导空格、可有可无的符号、空格、小时、空格、冒号和分钟，时和分的位数不限：`05:00`、` +05:00`、`+ 05:00`、`+05 :00`、`+001:00` 都是偏移，`5:3` 是 `+05:03`，`0:30` 是 `+00:30`，`12:5` 是 `+12:05`，`-0:0` 是 `+00:00`。TZ_OFFSET 写成 `+05:00` 的形式。
  - 错误：小时大于 15 是 ORA-01874（`+16:00`）；分钟大于 59、正的 15 时分钟大于 0、或缺分钟是 ORA-01875（`+15:01`、`15:01`、`+5:`；`-15:59` 可以）；分钟后还有字符是 ORA-01878（`+05:00 `、`+05:00:00`、`+05:30x`）；只有小时没有冒号是 ORA-01861（`5`、`+5`，以及数字：`TZ_OFFSET(1)`、`a AT TIME ZONE 1`）；既不以符号、数字也不以字母开头是 ORA-01882（`*`、`:30`）。
  - 其他形式未实测，拒绝。
- **值与精度。**
  - TIMESTAMP WITH TIME ZONE 保存钟面时间和偏移；TIMESTAMP WITH LOCAL TIME ZONE 保存 UTC 时刻，按会话时区显示；TIMESTAMP 只保存钟面时间。
  - 变量写出其精度的位数（TIMESTAMP(3) WITH TIME ZONE 变量写三位，它 CAST 成 VARCHAR2 也是三位）；表达式写九位（和、函数、AT TIME ZONE、CAST 成日期时间、带或不带时区的字面量）。TO_CHAR 中不带数字的 FF 写九位，不带格式的 TO_CHAR 写该值的位数。值按目标变量的精度舍入。
  - 各种 TIMESTAMP(0) 都不写小数点（`01-JAN-24 12.00.01 AM`、`... AM +03:00`）。
  - TIMESTAMP WITH TIME ZONE 的默认格式是 NLS_TIMESTAMP_TZ_FORMAT `DD-MON-RR HH.MI.SSXFF AM TZR`；TIMESTAMP WITH LOCAL TIME ZONE 和 TIMESTAMP 用 `DD-MON-RR HH.MI.SSXFF AM`，WITH LOCAL TIME ZONE 是会话的钟面时间。
- **转换。**
  - TIMESTAMP WITH TIME ZONE := DATE 或 TIMESTAMP：取钟面时间和会话偏移；:= TIMESTAMP WITH TIME ZONE 保留偏移；:= TIMESTAMP WITH LOCAL TIME ZONE 取会话的钟面时间和偏移。
  - TIMESTAMP := TIMESTAMP WITH TIME ZONE 取其钟面时间；:= TIMESTAMP WITH LOCAL TIME ZONE 取会话的钟面时间。DATE 同样取钟面时间。
  - TIMESTAMP WITH LOCAL TIME ZONE := DATE 或 TIMESTAMP：取会话时区中的时刻；:= TIMESTAMP WITH TIME ZONE 取其偏移的时刻。
  - 文本转成 TIMESTAMP WITH TIME ZONE 按 `DD-MON-RR HH.MI.SSXFF AM TZR` 读，没有时区时取会话的（`-03:30` 的会话中得 `-03:30`）。文本转成 TIMESTAMP WITH LOCAL TIME ZONE 按 TIMESTAMP 的格式、在会话时区中读；带时区是 ORA-01830，CAST 也一样。
- **比较与运算。**
  - DATE、TIMESTAMP、TIMESTAMP WITH TIME ZONE、TIMESTAMP WITH LOCAL TIME ZONE 两两比较都按时刻，DATE 或 TIMESTAMP 按会话时区（`+00:00` 的会话中 `2024-03-10 01:30:00 +05:30` = `TIMESTAMP '2024-03-09 20:00:00'`）。
  - 文本与 TIMESTAMP WITH TIME ZONE 比较时按它的默认格式读（`TIMESTAMP '...' +05:30 = '10-MAR-24 01.30.00.000000 AM +05:30'`）；与 TIMESTAMP WITH LOCAL TIME ZONE 比较时按转成它的方式读（`+02:00` 的会话中，01:30 UTC 的 `l` 与 `'10-MAR-24 03.30.00.000000 AM'` 相等）。
  - TIMESTAMP WITH TIME ZONE 加减区间保留其时区，TIMESTAMP WITH LOCAL TIME ZONE 保留其类型；TIMESTAMP 加天数得钟面日期的 DATE（`2024-03-10 01:30 +05:30` 加 1 是 `11-MAR-24`）。
  - 两个日期时间的差是它们时刻的 INTERVAL DAY TO SECOND（钟面时间相同、`a` 在 `+05:30`、`l` 在 `+00:00` 时，`a - l` 是 `-000000000 05:30:00.000000000`；`-03:30` 的会话中 `l - t` 是 `-000000000 03:30:00.000000000`）。
- **函数。**
  - SESSIONTIMEZONE、DBTIMEZONE、CURRENT_TIMESTAMP、LOCALTIMESTAMP、SYSTIMESTAMP 不带参数，可以带空括号（`SESSIONTIMEZONE()` 和 `DBTIMEZONE()` 能编译）；PL/SQL 中 `CURRENT_TIMESTAMP(3)` 是函数名处的 PLS-00306。CURRENT_TIMESTAMP 是会话时区的 TIMESTAMP WITH TIME ZONE，LOCALTIMESTAMP 是 TIMESTAMP，SYSTIMESTAMP 是数据库时区的 TIMESTAMP WITH TIME ZONE，都是九位。
  - FROM_TZ(timestamp, zone) 给出该偏移的 TIMESTAMP WITH TIME ZONE，钟面时间取自参数（WITH TIME ZONE 用它自己的，WITH LOCAL TIME ZONE 用会话的，文本按 TIMESTAMP 的格式）。
  - SYS_EXTRACT_UTC(datetime) 给出该时刻的 TIMESTAMP（九位）；DATE 或 TIMESTAMP 按会话时区，文本按 WITH TIME ZONE 的默认格式。
  - TZ_OFFSET(zone) 返回偏移文本。
  - TZ_OFFSET、FROM_TZ、SYS_EXTRACT_UTC 的参数为 NULL 时得 NULL，`NULL AT TIME ZONE '+01:00'` 和 AT TIME ZONE NULL 也是 NULL。
  - AT TIME ZONE 给出该时区中同一时刻的 TIMESTAMP WITH TIME ZONE，DATE 或 TIMESTAMP 按会话时区；AT LOCAL 是会话时区。`-03:30` 的会话中：`2024-03-10 01:30:00` 的 `t AT TIME ZONE '+01:00'` 是 `06:00 +01:00`，`a AT TIME ZONE SESSIONTIMEZONE` 是 `-03:30` 的 `a`，`a AT TIME ZONE DBTIMEZONE` 在 `+00:00`。
  - AT TIME ZONE 的编译错误，位于表达式处：数字或 BOOLEAN 的时区是 PLS-00306 "wrong number or types of arguments in call to 'SYS_AT_TIME_ZONE'"，文本是 PLS-00307 "too many declarations of 'SYS_AT_TIME_ZONE' match this call"。
- **EXTRACT。**
  - TIMESTAMP WITH TIME ZONE 的 YEAR 到 SECOND 是 UTC 时刻的字段（`2024-03-01 01:30:00 +05:30` 的月是 2、日是 29、时是 20）；TIMEZONE_HOUR 和 TIMEZONE_MINUTE 是它偏移的两段，都带符号（`-03:30` 为 `-3` 和 `-30`）；TIMEZONE_REGION 和 TIMEZONE_ABBR 是 `UNKNOWN` 和 `UNK`。
  - TIMESTAMP WITH LOCAL TIME ZONE 的字段是会话的钟面时间和偏移（`+02:00` 的会话中，01:30 UTC 的 TIMEZONE_HOUR 为 2、HOUR 为 3）。
  - TIMESTAMP 或 DATE 的 TIMEZONE_* 字段是字段处的 PLS-00656 "field 'TIMEZONE_HOUR' not available in input argument"，LOCALTIMESTAMP 也是。
- **TO_CHAR。**
  - TIMESTAMP WITH TIME ZONE：TZH 写符号和两位小时（`+05`、`-03`、`-00`），TZM 写两位分钟、不带符号，TZR 写偏移 `+05:30`，TZD 什么也不写。
  - TIMESTAMP WITH LOCAL TIME ZONE：TZR 写会话偏移，TZD 什么也不写；TZH 和 TZM 是 ORA-01821。
  - TIMESTAMP：TZR 不论会话时区都写 `+00:00`，TZD 什么也不写；TZH 和 TZM 是 ORA-01821。DATE 的四个都是 ORA-01821。
  - 日期时间格式中的竖线 `|` 什么也不是，TO_CHAR 和 TO_DATE 都一样（`'MI|SS'` 写 `3000`）；其他非字母的 ASCII 字符原样写出。
- **CAST。** DATE、TIMESTAMP、TIMESTAMP WITH TIME ZONE、TIMESTAMP WITH LOCAL TIME ZONE 和文本之间按上面的转换。CAST 到操作数自身的类型（TIMESTAMP WITH TIME ZONE 到 TIMESTAMP WITH TIME ZONE、TIMESTAMP 到 TIMESTAMP）是操作数处的 PLS-00382；CAST 的类型带精度（`TIMESTAMP(3) WITH LOCAL TIME ZONE`）是 PLS-00103。
- **ROUND 和 TRUNC** 对 TIMESTAMP WITH TIME ZONE 或 WITH LOCAL TIME ZONE 返回钟面日期的 DATE（`2024-03-01 01:30 +05:30` 的 TRUNC 是 01-MAR-24，而它的 UTC 时刻在二月）。
- **TIMESTAMP(10) WITH TIME ZONE** 是精度处的 PLS-00260 "Datetime/Interval constraints must be in range (0 .. 9)"。
- **拒绝：** 时区区域名（如上，带原因），以及未实测的偏移文本形式。

<a id="plsql-dbms-lob"></a>

## PL/SQL：Oracle Database Free 23.26 上的 DBMS_LOB

解释器按 PL/SQL Packages and Types Reference 23（"PTR"）的 DBMS_LOB 一章，处理块内部的临时 LOB。该章没写或写法不同的地方，按 Oracle AI Database 26ai Free 23.26.4 的实测（2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/dbms_lob.toml。

- **块中的 LOB。** CLOB、BLOB、NCLOB 或 BFILE 变量是定位符；未初始化时为 NULL。解释器把内部 LOB 的内容直接放在变量里（BLOB 的字节，CLOB 或 NCLOB 的字符），所以它有的 LOB 是块自己创建的。
  - CREATETEMPORARY 在 CLOB、BLOB 或 NCLOB 变量中建立空的临时 LOB，替换变量原来的值（即使原来的 LOB 已打开）。cache 是 BOOLEAN：NULL 是 ORA-06502，无详细信息。dur 是 SESSION（10）或 CALL（12），默认 SESSION；其他值在位置 3 报 ORA-21560，dur 为 NULL 报 ORA-06502。
  - CLOB 或 NCLOB 变量可以把 VARCHAR2 或文本字面量作为临时 LOB 接收（`c := 'abc'`）；BLOB 变量不行（PLS-00382）。
  - 一个 LOB 变量赋给另一个时，复制它的值、类型（CLOB 和 NCLOB 属于同一种字符类型）以及赋值时的打开状态：打开的 `a` 赋值给 `c` 后 `c` 也是打开的；`b := a` 之后再打开 `a` 或写入 `b` 不影响另一个。BFILE 不能赋值。把 LOB 追加到自己会使其值加倍。
  - FREETEMPORARY 释放临时 LOB；变量不是 NULL（IS NULL 为 FALSE），其定位符失效，GETLENGTH 和 ISOPEN 报 ORA-22275，再次 FREETEMPORARY 什么也不做。
  - 过程收到 NULL 定位符时引发 ORA-06502，详细信息是 "invalid LOB locator specified: ORA-22275"；函数收到 NULL 定位符时返回 NULL，但 ISOPEN(NULL) 是同样的 ORA-06502（实测）。块无法创建 BFILE 定位符，BFILE 的函数返回 NULL。
- **子程序。** 长度、偏移和数量对 BLOB 是字节，对 CLOB 和 NCLOB 是字符；偏移从 1 开始；过程的数值参数为 NULL 时报 ORA-06502，无详细信息。
  - GETLENGTH 返回长度（空临时 LOB 为 0）；ISOPEN 返回 1 或 0；OPEN 的模式为 1（LOB_READWRITE）时以读写方式打开，其他整数（0、2、-1）以只读方式打开且不报错；第二次 OPEN 是 ORA-22293，CLOSE 未打开的 LOB 是 ORA-22289（`perform` 后有两个空格，与 Oracle 的文本相同）。向打开的只读 LOB 写入（WRITE、WRITEAPPEND、APPEND、COPY、ERASE、TRIM）是 ORA-24823。
  - READ 从 offset 读取至多 amount 个单位到缓冲区（BLOB 用 RAW，CLOB 或 NCLOB 用 VARCHAR2；RAW 与 VARCHAR2 之间的隐式转换适用，BLOB 读入 VARCHAR2 得到十六进制字符），在 amount 中返回实际读到的数量，到 LOB 末尾为止。offset 超过末尾引发 NO_DATA_FOUND，amount 和缓冲区保持原样（手册说 amount 变为 0）。剩余单位多于缓冲区容量时：amount 在 LOB 范围内是 ORA-06502 "character string buffer too small"，超过 LOB 末尾是位置 2 的 ORA-21560；剩余单位能放入缓冲区时，超过末尾的 amount 也能把它们全部读出而不报错。
  - WRITE 在 offset 写入缓冲区中的 amount 个单位（amount 不能超过缓冲区，即缓冲区的长度），超过当前末尾时用空格（CLOB、NCLOB）或零字节（BLOB）填充空隙并延长 LOB；WRITEAPPEND 在末尾追加 amount 个单位。amount 小于 1、大于 32767 或超过缓冲区时是位置 2 的 ORA-21560；offset 小于 1 是位置 3 的 ORA-21560。
  - APPEND 追加同类型的整个源 LOB（CLOB 与 NCLOB 视为同类）。COPY 从 src_offset 复制 amount 个单位到 dest_offset，到源末尾时停止且不报错（src_offset 超过源末尾时不复制任何内容），填充目的中的空隙，并按复制前的内容复制，所以同一个 LOB 中重叠的范围能正确复制。
  - ERASE 用空格或零字节覆盖从 offset 起的单位，不缩短 LOB；实际擦除的数量通过 amount 返回。offset 超过末尾时什么也不改，amount 保持原样。TRIM 把 LOB 截到 newlen（0 清空；把空 LOB 截到 0 不报错）；newlen 大于当前长度是 ORA-22926，newlen 为负是位置 2 的 ORA-21560。
  - SUBSTR 从 offset 起返回至多 amount（默认 32767）个单位，CLOB 或 NCLOB 返回 VARCHAR2，BLOB 返回 RAW；参数为 NULL、amount 小于 1 或大于 32767、offset 小于 1 或超过末尾时返回 NULL。INSTR 从 offset 起找 pattern 的第 nth 次出现，返回从 1 开始的位置，找不到为 0；参数或 pattern 为 NULL 或空、offset 或 nth 小于 1 时返回 NULL（不采用 SQL INSTR 的负偏移）；offset 超过末尾返回 0。COMPARE 比较 offset_1 和 offset_2 处至多 amount 个单位，相等返回 0，第一个较小或较大返回 -1 或 1（按第一个不同的单位，较短者较小），定位符或数值为 NULL 或无效（amount 小于 1、offset 小于 1）时返回 NULL。
  - 常量与 PTR 23 的 DBMS_LOB Constants 相同：CALL 12、SESSION 10、LOB_READONLY 0、LOB_READWRITE 1、FILE_READONLY 0、LOBMAXSIZE 18446744073709551615。对有多个重载的 LOB 参数传入无类型的 NULL 是 PLS-00307（GETLENGTH(NULL)、OPEN(NULL, 1)）。
  - 参数范围错误是 ORA-21560 "ORA-21560: argument at position N is null, invalid, or out of range"：READ 的 amount 2、offset 3、缓冲区 2；WRITE 的 amount 2、offset 3；WRITEAPPEND 的 amount 2；ERASE 的 amount 2、offset 3；COPY 的 amount 3、dest_offset 4、src_offset 5；TRIM 的 newlen 2；CREATETEMPORARY 的 dur 3。
- **编译错误**，均在调用处报 Statement ignored：参数个数或类型不对在名字处报 PLS-00306（APPEND 和 COPY 混用 BLOB 与 CLOB、对 BFILE 调 CREATETEMPORARY、LOB 参数传数字）；有多个重载时传入无类型的 NULL 在名字处报 PLS-00307；IN OUT 或 OUT 参数传字面量或常量在字面量处报 PLS-00363（WRITE('abc', ...)、TRIM('abc', ...)）；把函数当语句调在名字处报 PLS-00221，把过程当函数调报 PLS-00222；把包当值在名字处报 PLS-00226；不存在的组件处报 PLS-00302。
- **Pro*COBOL 定位符作为绑定变量。** Pro*COBOL 把块的 SQL-CLOB 定位符宿主变量作为绑定变量，DBMS_LOB 读它的 LOB：在 Oracle Database Free 23.26.4 上实测，`DBMS_LOB.SUBSTR(:L, 10, 1)` 读到 LOB 的文本，SQLCODE 0（Pro*COBOL Programmer's Guide 10.2，6-6，13-5 至 13-8）。解释器予以拒绝，因为定位符的 LOB 是输入描述或数据库的 LOB，不是解释器持有的 LOB；消息说明了这一点并给出第 13-5 至 13-8 页。
- **尚未实现，予以拒绝：** BFILE 定位符（BFILENAME、FILEOPEN、FILECLOSE、LOADFROMFILE 等）、SQL 的持久 LOB 定位符，以及 DBMS_LOB 的其他子程序（ISTEMPORARY、CONVERTTOBLOB、LOADCLOBFROMFILE、GETOPTIONS、LOB Buffering Subsystem 等）。

<a id="plsql-records"></a>
## PL/SQL：Oracle Database Free 23.26 上的记录与集合

解释器遵循 PL/SQL Language Reference 23 第 6 章、第 5 章（Using %ROWTYPE），以及第 13、14 章的 Record Variable Declaration、Collection Variable Declaration、Collection Method Invocation、Qualified Expression、%TYPE Attribute、%ROWTYPE Attribute、SELECT INTO Statement、FETCH Statement、RETURNING INTO Clause、BULK COLLECT Clause 各页。页面没有写的，在 Oracle AI Database 26ai Free 23.26.4 上实测（2026-12-20；%ROWTYPE 为 2026-12-21）。用例在 crates/cobaltite-plsql/tests/cases/collections.toml、records.toml 和 rowtype.toml 中，Oracle 的结果与每个用例一致。

- **手册之间不一致时，Oracle 与旧版一致。** LR 23 说 DELETE(m, n) 在 "m 和 n 都存在" 时删除 m 到 n 的元素。PL/SQL User's Guide 10.2（Using Collection Methods）说："If m is larger than n or if m or n is null, DELETE(m,n) does nothing"。Oracle 与 10.2 一致：DELETE(-10, 2) 删除元素 1 和 2，DELETE(2, NULL) 什么也不做。
- **方法对 NULL 和非整数下标的处理。**
  - 下标四舍五入：`a(1.6)` 即 `a(2)`，EXISTS(3.6) 即 EXISTS(4)。
  - EXISTS(NULL) 为 FALSE；PRIOR(NULL) 和 NEXT(NULL) 为 NULL；TRIM(NULL)、EXTEND(NULL)、EXTEND(1, NULL)、DELETE(NULL) 什么也不做。
  - 元素为 NOT NULL 的嵌套表，EXTEND 追加一个 NULL 元素。
  - 以 VARCHAR2 为索引的关联数组，`a('')` 会生成一个键，FIRST 把它返回为 NULL。
  - VARCHAR2 键按字节的二进制顺序排列：`' '`、`'10'`、`'5'`、`'A'`、`'a'`。
- **运行时错误。**
  - ORA-06531：null 的 varray 或嵌套表的元素或方法，包括 LIMIT 和 TRIM(0)；EXISTS 为 FALSE。
  - ORA-06532：下标小于 1 或超过 varray 的上限、构造器的元素多于上限、EXTEND 超过上限、EXTEND(n, 0)。
  - ORA-06533：下标超过元素个数、TRIM 的个数多于现有元素、EXTEND(n, i) 中 i 超过元素个数。
  - ORA-01403：已删除的元素、不存在的键、EXTEND(n, i) 中 i 已删除。
  - ORA-06502：NULL 下标是 "NULL index table key value"，键过长是 "associative array key violates its type constraints"，以 PLS_INTEGER 为索引的数组用文本下标是 "character to number conversion error"，TRIM(-1) 和 EXTEND(-1) 没有详细信息。下标 2147483648 是 ORA-01426。
  - 先求值再求下标：`a(5) := 1 / 0` 是 ORA-01476。
- **嵌套表的相等**：元素能两两配对相等时为 TRUE；个数不同，或任何配对都有不相等的一对时为 FALSE；否则为 NULL（"one-to-one correspondence"，SQL Language Reference 23，Comparison Conditions）。null 的嵌套表与任何嵌套表比较都是 NULL。CHAR 元素按补空格比较。
- **记录。**
  - `x := NULL` 使每个字段为 NULL，NOT NULL 字段也是；关联数组字段变空，嵌套表字段变为 null。
  - 记录的关联数组的新元素，字段取其初始值。
  - 限定表达式的值少于字段时，以及 `r()`，其余字段保持初始值。OTHERS 按每个字段转换：有 NUMBER 字段时 `r(OTHERS => 'x')` 是 ORA-06502。
  - %TYPE 继承类型和 NOT NULL，不继承初始值。
- **%ROWTYPE。** LR 23 第 5 章 "Using %ROWTYPE"；第 6 章 "Declaring Items using the %ROWTYPE Attribute"；第 7 章 "Cursor Variables and %ROWTYPE"；第 14 章 "%ROWTYPE Attribute"、"Record Variable Declaration"。Oracle Free 23.26.4 实测（2026-12-21）。
  - 表或视图的 `T%ROWTYPE`、显式游标的 `c%ROWTYPE` 和游标变量的 `v%ROWTYPE` 是记录，其字段的名字和类型来自 `SELECT * FROM T` 或游标查询的列（包括别名）：NUMBER 及其精度和标度，VARCHAR2 和 CHAR 及其长度，DATE，TIMESTAMP 及其小数秒精度，RAW 及其长度，ROWID 和 BOOLEAN（DBMS_SQL 类型代码 180、23、11 和 252，实测）。未知表在表名处是 PLS-00201，然后在第 0 行第 0 列是 `PL/SQL: Compilation unit analysis terminated`；记录没有的字段在该字段处是 PLS-00302，带 Statement ignored。弱 REF CURSOR 或 SYS_REFCURSOR 没有行类型：`v%ROWTYPE` 在变量处是 PLS-00320，并结束编译。
  - 没有数据库时，`SELECT * FROM T` 和游标查询的列来自输入描述中带 `columns` 的答案（input.md，"PL/SQL 解释器"）；没有这样的答案时 %ROWTYPE 带着原因被拒绝。游标的列在第一个需要它的 %ROWTYPE 处描述。
  - 两个 %ROWTYPE 记录或游标 FOR 循环记录，只要字段的种类和顺序相同就兼容，与名字、长度、NUMBER 精度、CHAR 或 VARCHAR2、所在的表无关；相同字段种类的 RECORD 类型也与 %ROWTYPE 兼容，而两个 TYPE RECORD 类型仍然不兼容（LR 23 第 6 章 "Data Type Compatibility"、"Assigning One Record Variable to Another"）。字段数不同，或 NUMBER 与 VARCHAR2 不同，在值处是 PLS-00382，语句开始处带 Statement ignored。
  - SELECT INTO、RETURNING INTO 和 FETCH INTO 按位置把一行放进记录的字段，转换方式与赋值相同；字段数错误和记录与其他目标一起出现的错误见上面静态 SQL 和游标部分。INSERT ... RETURNING 的 DATE 字段按 NLS_DATE_FORMAT 读回。弱游标变量的 FETCH 到记录而行的列数不同时，在 FETCH 所在行是 ORA-06504。
  - ROWID 是独立的类型（2026-12-21 在 Oracle Free 23.26.4 上实测；用例在 rowtype.toml）：ROWID 和 VARCHAR2 可以互相赋值，作为 %ROWTYPE 记录的字段也一样；ROWID 到 RAW 和 RAW 到 ROWID 是 PLS-00382，带 ROWID 字段的 cursor%ROWTYPE 与带 RAW 字段的记录不兼容。
  - SELECT INTO 不相容类型的列，在 SELECT 列表中该列处是 `PL/SQL: ORA-00932: expression is of data type X, which is incompatible with expected data type Y`，带 SQL Statement ignored：ROWID 列到 RAW 字段（RAW 称为 BINARY），RAW 或 NUMBER 到 ROWID，DATE 或 TIMESTAMP 到 NUMBER、RAW 或 ROWID，BOOLEAN 到 DATE 或 RAW。TIMESTAMP 列可以放入 DATE 字段，DATE 列放入 TIMESTAMP 字段时为当天零点。
- **编译错误及 Oracle 报告的位置。**
  - 在方法名处报 PLS-00306：varray 的 DELETE(n)、关联数组的 EXTEND 和 TRIM、表达式中的过程方法、没有下标的 EXISTS。作为语句时报在语句开头；把函数方法当作语句，在那里报 PLS-00221。EXISTS(TRUE) 在表达式开头报 PLS-00306。
  - varray、关联数组、记录、记录的嵌套表的 `=`，在运算符处报 PLS-00306；记录的 IS NULL 在操作数处报。
  - 在值处报 PLS-00382：其他类型的集合或记录、把 NULL 赋给关联数组或 NOT NULL 的元素或字段、标量与集合或记录之间的赋值、BOOLEAN 下标。
  - 在 NOT NULL 元素的构造器中，在 NULL 处报 PLS-00567；上限为 0 时在 VARRAY 处报 PLS-00537；同名的两个字段，在第一个处报 PLS-00410。这些都结束编译。
  - 未知的字段或方法在其处报 PLS-00302；标量的字段在点后的名字处报 PLS-00487，在 %TYPE 中则报在变量处；类型名的字段是 PLS-00330；没有初始值的 NOT NULL 字段是 PLS-00218；同名的两个类型在第二个处报 PLS-00305。
  - 记录的限定表达式：值过多或名字未知，在类型处报 PLS-00306；命名值之后的位置值在其处报 PLS-00312；同一名字两次在类型处报 PLS-00703。
- **拒绝：**
  - 关联数组的 IS NULL，以及集合与 NULL 的 `=`：LR 23 都禁止（"Collection Comparisons"），而 Oracle 接受（关联数组的 IS NULL 为 FALSE）。
  - 标量集合的 `a(1)(1)`，Oracle 报 PLS-00224。
  - 列为 NUMBER、VARCHAR2、CHAR、DATE、TIMESTAMP、RAW、ROWID 或 BOOLEAN 以外的表的 %ROWTYPE，数字或文本放入 BOOLEAN 字段（Oracle 会转换），以及没有带 `columns` 答案时的 %ROWTYPE。
  - 既不是本块的类型、也不在附录 E（PL/SQL Predefined Data Types）中的类型名，它可能是数据库中的类型；不存在时 Oracle 报 PLS-00201。

<a id="procobol-the-refused-statements-in-the-manuals-on-docsoraclecom"></a>

## Pro*COBOL：docs.oracle.com 上关于拒绝语句的手册

2026-12-21 为 [input.md](input.md#被拒绝的-procobol-语句)中被拒绝的三条语句，以及超过一张表的子查询作为 DML 的表而检查。全部是 Oracle 在 docs.oracle.com 上的官方手册页面，没有使用其他站点。

- **名字不带引号的 `WHENEVER ... DO CALL`。**
  - Pro\*COBOL Programmer's Guide 26ai，Error Handling and Diagnostics，WHENEVER Directive：`EXEC SQL WHENEVER <condition> DO CALL <subprogram_name> [USING <param1> ...] END-EXEC`，“The action subprogram name may have to be in double quotes in the DO CALL clause of the WHENEVER directive”，示例 `WHENEVER SQLERROR DO CALL "SQL-ERROR"`。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/error-handling-and-diagnostics.html
  - Pro\*COBOL Programmer's Guide 26ai，Embedded SQL Statements and Precompiler Directives，WHENEVER 的 `subprogram_name`：“The subprogram to be executed. It may have to be inside quotes”。
  - 21c、19c（E96466-02）、12c（https://docs.oracle.com/database/121/LNPCB/pco08err.htm）、11.2（e10826）、9.2（A97385_01/a96109.pdf）的指南是同一句话。
  - Pro\*FORTRAN Supplement 21c，Error Handling and Diagnostics，WHENEVER：`EXEC SQL WHENEVER <condition> DO CALL <subroutine_name>`，示例 `DO CALL INSERR`；名字是 FORTRAN 的子程序。https://docs.oracle.com/en/database/oracle/oracle-database/21/zzfor/error-handling-and-diagnostics.html
  - Pro\*C/C++ 没有 DO CALL。
  - 没有一处说明 COBOL 中不带引号的名字是什么。
- **`RETURNING ... INTO` 中的宿主表。**
  - Pro\*COBOL Programmer's Guide 26ai，Embedded SQL，DML Returning Clause：`{RETURNING | RETURN} {expr [,expr]} INTO {:hv [[INDICATOR]:iv] [, :hv [[INDICATOR]:iv]]}`；“The returning_clause is not allowed with a subquery. It is only allowed after the VALUES clause.” 没有提到宿主表或几行。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/embedded-SQL.html
  - Pro\*COBOL Programmer's Guide 26ai，Host Tables：“You can use host tables as input variables in the INSERT, UPDATE, and DELETE statements and as output variables in the INTO clause of SELECT and FETCH statements”；“Mixing scalar host variables with host tables in the VALUES, SET, INTO, or WHERE clause is not allowed.” 没有提到 RETURNING。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/host-tables.html
  - Pro\*C/C++ Programmer's Guide 26ai，Host Arrays：关于 INSERT、UPDATE、DELETE 和 SELECT、FETCH INTO 的同一句话，以及关于混用的同一句话；没有提到 RETURNING。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/host-arrays.html
  - Pro\*C/C++ Programmer's Guide 26ai，Embedded SQL，DML Returning Clause：“Oracle Dynamic SQL Method 4 does not support the DML returning clause; but ANSI Dynamic SQL Method 4 does. Support for DML statements with a DML returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL.” https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/embedded-SQL.html
  - SQL Language Reference 26ai，INSERT，returning_clause：“When operating on multiple rows, a DML statement with the returning_clause stores values from expressions, rowids, and REFs involving the affected rows in bind arrays.” https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/INSERT.html（UPDATE 和 DELETE 相同）。
  - Oracle Call Interface Programmer's Guide，Binding and Defining in OCI，“Array Interface for DML RETURNING Statements in OCI”：是 OCI 的接口，不是 Pro\*COBOL 的。
  - 没有一处说明 `RETURNING ... INTO` 中如何使用宿主表。
- **超过一张表的子查询作为 INSERT、UPDATE 和 DELETE 的表。**
  - SQL Language Reference 26ai，Using Subqueries：“You may use subqueries in place of tables in this way as well in INSERT, UPDATE, and DELETE statements.” https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/Using-Subqueries.html
  - SQL Language Reference 26ai，CREATE VIEW，Notes on Updatable Views（key-preserved 表）；DELETE：连接视图的 DELETE 用第一个 key-preserved 表，没有时为 ORA-01752。https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/CREATE-VIEW.html https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/DELETE.html
  - Oracle Database Administrator's Guide 19c，24.1.5 DML Statements and Join Views（24.1.5.1 规则：只能一张基表；UPDATE 规则及 24.1.5.3.1 的 ORA-01779；DELETE 规则；INSERT 规则及 24.1.5.3.3 的 ORA-01776；24.1.5.2 Key-Preserved Tables）。https://docs.oracle.com/en/database/oracle/oracle-database/19/admin/managing-views-sequences-and-synonyms.html
  - 这些规则取决于数据库的键，所以该语句不被拒绝：由它的答案或数据库决定（crates/cobaltite-ir/src/sql.rs 的 not_updatable；tests/oracle/subquery.cbl）。

## Micro Focus：Enterprise Developer 2.1 至 2.3 的英文图与托管 COBOL 参考图

2026-12-21 为级别 16 至 18 的严格模式规格所做的检索（docs/todo.md，"Strict mode"）。

- **2.1 的英文语言参考**（`reference/micro-focus/enterprise-developer-2.1-en`，2013 年存档的 documentation.microfocus.com infocenter）。
  - 本地图像中与 3.0 字节相同的：`HRLHLHCLAN20IMG`、`HRLHLHCLAN24IMG`、`HRLHLHCLAN26IMG`、`HRLHLHPDF308IMG`、`HRLHLHPDF309IMG`、`HRLHLHPDF333IMG`、`HRLHLHPDF509IMG`；与 5.0 字节相同的：`HRLHLHPDF212IMG`、`HRLHLHPDF325IMG`、`HRLHLHPDF421IMG`、`HRLHLHPDFX14IMG`、`HRLHLHPDFX16IMG`、`HRLHLHPDFX17IMG`。
  - 2.1 的 `HRLHLHPDF310IMG` 画的是 `literal-5`，而 2.1 至 2.3 的日文 `lrpdf310` 是 `整数-5`。
  - 其页面引用、但第一次下载时缺少的图，现存于 `reference/micro-focus/enterprise-developer-2.1-en`，取自 Wayback Machine（`http://web.archive.org/web/<ts>id_/http://documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.enterprisedeveloper.eclipsewin/<image>`）：`DELEGATEID2010IMG-low.png`（20130614080535）、`VALUETYPEID2010IMG-low.png`（20130614092427）、`GUID-429DB6B2-…-low.png`（20130614095032）、`GUID-A39F9673-…-low.png`（20130614103640）、`GUID-BAE7479C-…-low.png`（20130614105518），均与 3.0 字节相同；`INTERFACEID2010IMG-low.png`（20130614063048）与 5.0 字节相同。
  - 无存档（CDX 查询，2026-12-21）：`ENUMID2010IMG`（有记录，但存档返回 "not archived"）、`OPERATORIDEXT2010IMG`、GUID-56C6A560、GUID-7E83ECBD、GUID-924AD690、GUID-C49355E8、GUID-CAD90412、GUID-08D4E27F、GUID-451A097C、GUID-BA83AAC3、`HRLHLHPDF323IMG`、`HRLHLHDEBU04IMG`、`HRLHLHOOXT01IMG`、`HRLHLHPDFC49IMG`、`HRLHLHDRMF01IMG`、`02`、`07`、`08`、`HRLHLHPDF605IMG`、`607`、`804`、`805`、`821`、`822`、`922`、`HRLHLHPDFB06IMG`、`B09`、`B10`、`HRLHLHPDFC11IMG`、`C14`、`C48`、`C55`、`ITERATORID2010IMG`。
- **2.2 至 2.3 是由 2.1 推断的。** 依据英文页面写上 2.1 的规格同时也写上 2.2 至 2.3（"2.1 有的，2.2 至 2.3 保留"）。这是推断，不是读到的：
  - 没有找到 2.2 至 2.3 的英文页面；
  - 2.2 至 2.3 的日文图落后于英文图（2.2 Update 2 的 `lrpdf603` 仍然没有画 OPTIONAL）。
- **2.1 至 2.3 的日文托管 COBOL 参考**：`https://www.amc.rocketsoftware.co.jp/manuals/{ED21,ED22,ED22U1,ED22U2,ED23}/html/<page>`，存于 `reference/micro-focus/enterprise-developer-{2.1,2.2,2.2-u1,2.2-u2,2.3}-ja/GUID-*`，即 85 个 JVM 族（`flag: none`）的页面，2026-12-22 按图像的 SHA-256 与 Visual COBOL 3.0 的页面（`…/manuals/VC30/Eclipse/<page>`）比较。下面各组按族计数，一个族可以同时在两组里（部分版本字节不同，其他版本没有页面），所以 67 + 17 + 29 大于 85。
  - 67 个族在五个版本的部分或全部中引用与 3.0 字节相同的图；这些规格写上这些版本。
  - 17 个族在 2.1 至 2.2 Update 2 中的图字节不同；2.3 与 3.0 字节相同。UNSTRING（GUID-09861D8F，2.2 Update 1 和 2）和语句列表（GUID-37768407）画的是同样的语法，所以由 3.0 的规格写上这些版本；其余 15 个转写为 `@2.1-2.2U2`（STRING 为 `@2.2U1-2.2U2`）。
  - 这些图缺少、但 Visual COBOL for Visual Studio 10.0 的 Cumulative Changes 标明更早出现的内容，写成 3.0 规格的 `known:` 行：构造函数、委托、迭代器和索引器的方法签名以及 CONSTANT 随 2.2 Update 1 出现（第 79 页）；命名参数随 2.2（第 84 页）；方法的 SYNC 随 2010 R4（第 95 页）。构造函数的访问修饰符和 STATIC 见于 2.1 的其他页面（HRLHLHPDFX06、GUID-AD6B1202）。
  - 六个族（GUID-123C80FB、129A6E5F、7FC564F6、81641E74、C13D0E12、DFCD0020：集合的字面量键、INVALID KEY 和结束标记；没有头部的构造函数语句；没有类型的级别 78 字段）的其他较新语法没有更早的日期：这些族放在 `PARTIAL_OPEN` 中，直到语法为级别 16 和 17 加上标记。
  - 29 个族在部分版本中没有页面，或页面画的是别的图。INSPECT、STRING 和 UNSTRING（2.2 Update 1 之前没有页面）写 `before: accepted`，因为它们是 2.1 语言参考的语句。ASSEMBLY-ATTRIBUTES 依据英文 2.1 的 HRLHLHPDF212 的文字写上 2.1 和 2.2。方法签名（从 2.2 Update 1 起，第 79 页）和 ATTRIBUTE-ID（从 2.3 起，第 71 页）写 `before: flagged`。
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
  - 12.0 与 10.0 的 Cumulative Changes 没有给出日期的：INSPECT 的 TRAILING、布尔 COMPUTE、STOP ITERATOR、XML PARSE 的各短语、ACCEPT FROM ENVIRONMENT（书写形式 6）、ALLOCATE、FREE、JSON GENERATE，以及 RM/COBOL 一章的 CODE-SET、RECORD DELIMITER 和 CONTROL 子句。
- **amc 上留下的 2.1 到 2.3 英文图片**（T0103，2026-12-22）。ED21 到 ED23 站点在日文页面旁还保留着英文版的图片；其中 63 个已存档（`reference/README.md` 中 T0103 的两行）。
  - 断代规则：该版本有可读页面点名的图片（`reference/micro-focus/enterprise-developer-2.1-en` 的英文 2.1，以及日文站点上留下的英文页面，如 2.2 Update 2 的 GUID-FF194F09）可以为其语法断代。只有某版本站点上有、却没有该版本可读页面点名的图片，不把级别提前：保持较晚的界限（PM 决定，T0103）。
  - 由可读页面断代：`PERFORM` 书写形式 3 的 KEY 和 VALUE（2.2 Update 2 的 GUID-FF194F09 点名 GUID-4FAFD785）；不带 SEPARATE 的 TRAILING（2.3 的 HRLHLHDRMF01U908 点名 GUID-120E9C49）；BINARY(n)、COMP-4(n)、COMP-5(n)（2.3 的 HRLHLHDRMF01U909 点名 GUID-19C46888）；2.1 中的 USAGE BIT（GUID-BA7A2ACD，由英文 2.1 的 HRLHLHPDF40Q 点名）。
  - 英文 2.1 中没有的：>=、<=、EQUALS 和 EXCEEDS 之前的 NOT（HRLHLHPDF605IMG 和运算符表 HRLHLHPDF616IMG 到 623IMG）；`CHAIN` 的 ON EXCEPTION 和 ON OVERFLOW（HRLHLHPDF812IMG）；`INVOKE` 中可省略的 OF 和 IS（HRLHLHPDF922IMG）；DATE-AND-TIME 和 DAY-AND-TIME（HRLHLHPDF802IMG）。
  - 只在站点上（因此不用于提前断代）：GUID-2C833D31 首见于 ED22U1；`READ` 的图片 HRLHLHPDFB06IMG、B09、B10 在 ED22U2 重画；HRLHLHPDFC11IMG、C14、GUID-924AD690、CAD90412、C7FFE7AA、HRLHLHPDF804IMG 到 822IMG 在 ED23 上是 4.0 的字节。
  - 返回 404：GUID-4FAFD785 在 ED21、ED22、ED22U1、ED30；GUID-FF194F09 在 ED21 到 ED22U1；GUID-70A5E06D 在 ED23；HRLHLHPDF810IMG-low.png 在 ED21 到 ED23；GUID-53ED6D97、0A73140E、2A637728 和 5A2A8882（`.png`）在 ED21 到 ED23；GUID-C343BC7C 和 GUID-B06EF9E6 在 ED21 和 ED22U2；HRLHLHDRMF04IMG 在 ED23；ED30/html/*（3.0 在 ED30/Eclipse 下）。
  - Wayback Machine：没有 GUID-70A5E06D（availability API）和 HRLHLHPDF810IMG（CDX 为空）的存档，2026-12-22。
  - NX 到 VC for VS 10.0 的 Cumulative Changes 没有给出以下内容的日期：`PERFORM` 中的 KEY 和 VALUE、DATE-AND-TIME、POSITION、EQUALS、`SET` 中的 ADDRESS OF、行顺序文件的 RECORD DELIMITER。

<a id="cics-five-options-of-enterprise-developer"></a>

## CICS：Enterprise Developer 支持的五个选项

2026-12-21 查找了 CICS 对其他系统的 `SYSID`、带 `RBA` 和 `XRBA` 的 `WRITE`、`READNEXT` 和 `READPREV` 的 `TOKEN`、`SEND MAP` 的 `SET` 以及容器转换的做法。结论见 [cics.md](cics.md#five-options-of-enterprise-developer)。

找到的：

- `reference/micro-focus/other-books/cics-support.tsv` 和页面 `HRRHCAPI*.html` 中 Enterprise Developer 11.0 的标签：只有标签，没有行为。
- `https://publibfp.dhe.ibm.com/epubs/pdf/` 上的 CICS TS 5.3 Application Programming Reference SC34-7402-00（`dfhp4h00.pdf`）、Application Programming Guide SC34-7401-00（`dfhp3h00.pdf`）和 Intercommunication Guide SC34-7415-00（`dfht1h00.pdf`）；还有 5.2 的（`dfhp4g00`、`dfhp3g00`、`dfht1g00`）。没有存入 `reference/`（每个 3.5 到 5.9 MB）。
- 通过网页抓取读到的 CICS TS 6.x 和 5.6 的 READNEXT、WRITE、“CICS-supported conversions”（dfht8kn）和“Latin-1 and Latin-9”（dfht8c0067），以及 5.5 的 FILE attributes（dfha4_attributes）。
- `reference/ibm/` 中已有的 CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1（1991），“Full function BMS”，第 189 页：`SET` 的页面列表，以及数据流格式不保证不变。
- `SYSIDERR` 时 EIBRCODE 的第 1、2 字节：CICS TS 5.3 API 参考 SC34-7402-00，EIB 字段，EIBRCODE 注 1 和图 5（印刷页第 899 页，PDF 第 913 页），2026-12-21 用 `pdftotext -raw` 核对页面文字：X'0C00' 是“name not that of TCTSE”，X'0C04' 是“name not that of remote TCTSE”；EIBFN X'0E'（`LINK`）没有 `SYSIDERR` 一行。
- 对 ESDS 的 `WRITE` 的回退：CICS TS 5.3 Recovery and Restart Guide SC34-7424-00（同一位置的 `dfht2h00.pdf`，2026-12-21 依次尝试 `dfha*`、`dfhe*`、`dfhs1`、`dfht2` 到 `dfht5` 找到），“Transaction backout”，“BDAM files and VSAM ESDS files”（第 18、19 页）：“CICS cannot remove new records added by the unit of work”；全局用户出口 XFCLDEL 可以把记录标为已删除，没有它时“CICS handles the unit of work as backout-failed”；另见“Logical delete not performed”（第 24 页）。描述中两者都没有，所以这时的 `SYNCPOINT ROLLBACK` 仍被拒绝。
- `READNEXT` 和 `READPREV` 的 `TOKEN`（2026-12-22，用 `pdftotext -layout` 取出的 SC34-7402-00 文本）：READNEXT 第 457 页（“CICS supports only one TOKEN in a browse sequence”，“An UNLOCK in a browse invalidates the TOKEN returned by the last request”）和第 462 页（TOKEN、UPDATE：“If you specify UPDATE, you must also specify TOKEN”）；READPREV 第 472 页（它的 TOKEN 文本没有列出 `RESETBR`）；DELETE 第 150 页的 TOKEN（“returned on a previous READ UPDATE or BROWSE for UPDATE request”）和第 151 页的 RESP2 47；UNLOCK 第 721 和 722 页（“It only invalidates the TOKEN value so that it cannot be used to complete an update”；对 READNEXT 或 READPREV UPDATE 的 TOKEN，“the UNLOCK command invalidates the TOKEN value”）。

没有找到的：

- 在 CICS 的页面中，VSAM 怎样计算按输入顺序文件新记录的地址：WRITE 只说由 CICS 计算。Micro Focus 的 File Handler（Server Express 4.0 SP2，amc.rocketsoftware.co.jp 上的 `fhexfh.htm`，“Relative Byte Addressing”）说明了地址放在哪里，没有说明怎么计数。Enterprise Developer 11.0 的页面 EXTENDEDESDS（GUID-1833BA68）、EXTENDEDESDSXRBA（GUID-391E537A）和 SXRBAFORMAT（GUID-6996F4F6）只是打开扩展文件。网页搜索（`Enterprise Server ESDS "relative byte address" Micro Focus file handler record sequential RBA offset`；`z/OS DFSMS Using Data Sets "relative byte address" "control interval" ...`）找到了 File Handler 和 DFSMS 关于控制区间的页面，没有 CICS 的规则。
- BMS 用 `SET` 返回的数据流的字节：5.3 的 API 参考和 Application Programming Guide 都没有，SC33-0512-1 也没有。
- Enterprise Developer 的文件是否是 RLS 方式：READNEXT 和 READPREV 的页面（HRRHCAPIAR02、AR03）只有标签。
- 关于 `READNEXT` 和 `READPREV` 的 `TOKEN`，5.3 的 READNEXT、READPREV、REWRITE、DELETE 和 UNLOCK 页面都没有说明：对文件的 `REWRITE`、`DELETE` 或 `UNLOCK` 是否结束它没有指明的浏览令牌（被拒绝）；令牌失效后给出什么条件（`INVREQ` 47 的文本说的是为更新而读；47 是从 UNLOCK 推断的）；`RESETBR` 是否结束 `READPREV` 的令牌（从“only one active TOKEN at a time for a given REQID”推断）。
- CICS 的转换映像用哪种技术（往返、强制子集……）：dfhp3_dcprep 没有；网页搜索（`CICS "Enabling Unicode data conversion by z/OS" CONVERSION technique search order ...`）只找到 Db2 建议用 `ER`。
- CICS 自己的转换表的字节：“Earlier releases of CICS used a set of tables to carry out conversions, and conversions that use those tables continue to be supported”（Application Programming Guide 5.3，dfhp3_dcprep），但没有找到给出它们的页面。
- `https://www.ibm.com/docs/...` 和 `https://www.ibm.com/docs/en/SSGMCP_5.6.0/pdf/api-reference_pdf.pdf` 对 curl 回答 403；网页抓取能读 HTML 页面。`dfhp4h01.pdf` 回答 404。6.1 的 `dfha4_attributes` 回答 404。

<a id="cics-container-conversion"></a>
## CICS：容器的转换

2026-12-22 查找了 `FROMCODEPAGE` 和 `INTOCODEPAGE` 的代码页、`CONVERTST(NOCONVERT)` 的值，以及 CCSID 1201 和 1202 的字节序（台账 T0061）。结论见 [cics.md](cics.md#conversion-of-containers)。

找到的：

- 代码页的 IANA 名字：CICS TS 5.3 Intercommunication Guide SC34-7415-00（`dfht1h00.pdf`，`reference/ibm/`），第 35 章“CICS-supported conversions”（dfht8kn），表 33 到 69，第 361 到 373 页，用 `pdftotext -raw` 读取。
- 这些名字不区分大小写：IANA 注册表“Character Sets”（`https://www.iana.org/assignments/character-sets/character-sets.xhtml`）：“no distinction is made between use of upper and lower case letters”。
- `NOCONVERT` 在“CVDAs and numeric values”（dfha813）中是 734，已在 `crates/cobaltite-ir/src/cvda.txt` 中。
- 选项和条件：CICS TS 5.3 API 参考 SC34-7402-00，PUT CONTAINER（第 428 到 431 页）和 GET CONTAINER（第 284 到 288 页）。
- “Handling CCSID 1200”：Application Programming Guide 5.3 SC34-7401-00（dfhp3_dcprep，第 296 页）：除非字节顺序标记另有说明，1200 是大端；CICS 自己在 1200、1201 和 1202 之间转换。

没有找到的：

- CCSID 1201 和 1202 是哪种字节序（后来由 T0141 找到，见下）。查找过：上面三本 CICS TS 5.3 手册；z/OS 2.4 XML System Services SA38-0681-40（`reference/ibm/`，只有“UTF-16 (big endian) 1200”）；Enterprise COBOL 6.4 Language Reference（只有 big-endian、little-endian 和 byte order mark 这些词）；CDRA 包的索引 `tabindex.txt`（`reference/ibm-cdra/intro.zip`，只有 1200）。`https://www.ibm.com/docs/api/v1/content/...` 对 curl 返回 403，Wayback Machine 当时离线，`publibfp.dhe.ibm.com/epubs/pdf/` 上的 PDF 名 `cunu100_v2r3` 到 `cunu100_v2r5` 和 `cunu1a00` 到 `cunu1a30`（z/OS Unicode Services）返回 404。

### CCSID 1201 和 1202 的字节序

1201 是 UTF-16 大端，1202 是 UTF-16 小端；1200 也是 UTF-16 大端（2026-12-22 查找，台账 T0141）。IBM 的 CCSID 注册表和 CICS 自己的代码页表都这样写。

找到的：

- CICS TS 5.3 Internet Guide SC34-7416-00（`reference/ibm/cics-ts-5.3-internet-guide-sc34-7416-00.pdf`），附录 A“HTML coded character sets”，表 27，第 396 页：“Unicode UTF-16 big-endian utf-16be 1201”和“Unicode UTF-16 little-endian utf-16le 1202”；“UTF-16 utf-16 1200”。附录说“All of these values are valid for code page conversion options”，适用于 WEB RECEIVE 和 WEB SEND（客户端和服务器）、WEB CONVERSE、DOCUMENT RETRIEVE、WEB READ FORMFIELD 和 WEB STARTBROWSE FORMFIELD。
- CICS TS 5.2 Internet Guide SC34-7281-00（`reference/ibm/cics-ts-5.2-internet-guide-sc34-7281-00.pdf`）和 CICS TS 5.6 的页面“HTML coded character sets”（dfhtldy，`https://www.ibm.com/docs/en/SSGMCP_5.6.0/reference-connectivity/web/dfhtldy.html`，用 web fetch 读取）有相同的行。
- IBM Globalization 的 CCSID 信息文档（CDRA 注册表；Wayback 快照在 `reference/ibm/globalization-ccsid/`）：CCSID 1201（04B1，快照 2014-11-30）“Data is big endian order”，编码方案 7200；CCSID 1202（04B2，快照 2016-06-16）“Data is in little endian order”，编码方案 720B；CCSID 1200（04B0，快照 2016-03-27）“Data is big endian order”，编码方案 7200。
- 编码方案页面（`es.html`，快照 2018-04-05）：7200 是“Unicode, UCS-2, including UTF-16 to allow for support of surrogates, Big Endian order”；720B 相同，但是“Little Endian order”。
- 这两个页面只在私用区上不同：1200 是“PUA of the BMP is IBM default in the last 256 code positions”，1201 是“PUA of the BMP is generic UDCs in all code positions”（同上页面）。推论，IBM 没有明说：1200 和 1201 之间的转换中私用区保持不变，所以字节不变，但只限于没有字节顺序标记的 1200 数据；dfhp3_dcprep（5.3，第 296 页）说“CICS respects the byte order marker for inbound conversions”，所以带 BOM 的 1200 数据不会保持原来的字节。

仍未解决（与字节序无关）：

- 1201 或 1202 数据开头的字节顺序标记，CICS 是遵从还是去掉。dfhp3_dcprep（5.3，第 296 页）只说“CICS respects the byte order marker for inbound conversions”和“All outbound data for CCSID 1200 is UTF16-BE”；没有找到说明 1201 或 1202 数据中 BOM 作用的页面。
- 1200 数据开头的字节顺序标记，CICS 是否传下去（2026-12-22 查找，账本 T0147）。dfhp3_dcprep 说这个标记决定其余部分的字节序，但没有说标记本身是否保留。Cobaltite 拒绝这样的数据，因为其他来源说法不一致：
  - Unicode Standard 15.0，第 3 章，3.10 节（`reference/unicode/unicode-15.0-ch03.pdf`，第 131 页），D98：“In the UTF-16 encoding scheme, an initial byte sequence corresponding to U+FEFF is interpreted as a byte order mark ... The BOM is not considered part of the content of the text.” D96：“In UTF-16BE, an initial byte sequence <FE FF> is interpreted as U+FEFF zero width no-break space.”
  - IBM 的 CCSID 1200 文档给出编码方案 7200，“Big Endian order”，而不是 720F，后者“endianness is determined by byte order mark (BOM)”（`es.html`）。按 Unicode Standard，这样的数据开头的 FE FF 是内容（D96），不是标记。
  - CICS 仍说它对 1200“respects the byte order marker”，而只有 UTF-16 编码方案（D98，方案 720F）才有这个标记。Internet Guide 5.3 表 27 把 1200 叫作 `utf-16`，1201 叫作 `utf-16be`，但没有页面说转换之后写出什么。

查找过但没有新答案的：CICS TS 5.6“Unicode data”（gmgm001，只有 1200、13488 和 17584，没有 BOM 时都是大端）；IBM i 7.4“CCSID values defined on IBM i”（只有 1200 和 13488）；Db2 for LUW 11.5“Supported territory codes and code pages”（读过的部分只有 1200）。为了比较取了 CICS TS 4.x Internet Guide SC34-5445-00（`dfhtl00.pdf`），其中没有 UTF-16 字节序的表。有了这些来源，就不再需要 z/OS Unicode Services User's Guide 和 CDRA SC09-2190。

<a id="procobol-comp5-format"></a>
## Pro*COBOL：选项 COMP5 与 FORMAT

为 [input.md](input.md#comp5-与-format)（台账 T0069）于 2026-12-21 和 2026-12-22 检查。

- **本地手册 `reference/oracle/`，检索 COMP5、COMP-5、FORMAT=、TERMINAL、VARIABLE、pcbcfg。**
  - Programmer's Guide 8.0.5、8.1.5、8.1.6、9.0（A89865-01）、9.2（A96109-01）、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23 和 26（PDF）以及 26 的日文 HTML：COMP5 从未出现在选项表中。各版指南只有关于 byte-swapped 平台的注（10.2 的 14-7）、“Byte-Order of Binary Data”（10.2 的 A-2；26 的 A.1.7，GUID-1DC74BAF）、byte-swapped 平台上 SQLDA 和 INTEGER 缓冲区用 COMP5（10.2 的 11-3 和 Table 11-2；26 的 GUID-BD97527B 和 GUID-55C667BD），以及从 26 起的“not supported on SPARC Solaris 64 bit”（GUID-AFBB4EE2）和“not available on SPARC Solaris 64 bit”（GUID-2A80FF01）。
  - FORMAT：8.0.5 到 10.2 为 `{ANSI | TERMINAL}`；TERMINAL 在 8.0.5 为“columns 1 through 6 are omitted, making column 7 the left-most column”（3-2），从 8.1.5 起为“can begin in column 1 (the left-most column), or column one can be the indicator area”（8.1.5，2-12；9.0、9.2 和 10.2 相同）；从 11.1 起为 `{ANSI | TERMINAL | VARIABLE}`（11.1，14-17；26，GUID-B054DAC4）；从 11.1 起有“Flexible B Area Length”（11.1，5-16；26，GUID-B871F7A4）。
  - Windows 版 Getting Started 8.1.6（A73024-01，2-3）、9.0.1（A90168-01，2-3）、9.2（A96113-01，2-3）、10.1（A96113-03）、10.2（A96113-04，2-2）以及 10.1（B13655-01）和 10.2（E05651-01，`build.htm#sthref64`）的日文版：唯一描述该选项的地方，即 `pcbcfg.cfg` 中的 `COMP-5= yes | no`，以及 YES 和 NO 的作用。8.1.6 还写了 Fujitsu COBOL 的情形（“comp5 must be set to yes”）。
  - Pro\*COBOL Supplement 1.8（A42524-1，第 1 章 Coding Area；第 4 章 SQLDA）：TERMINAL 去掉第 1 到 6 列；byte-swapped 平台上 SQLDA 用 COMP5。Programmer's Guide to the Oracle Precompilers 1.8（A42525-1，第 6 章）：COMP5 用于“on byte-swapped platforms that use MicroFocus COBOL”；`FORMAT={ANSI|TERMINAL}`。
  - 12.1 到 23 的 Release Notes：“Pro*COBOL no longer creates over 72 columns when a variable is modified by varying with comp5=yes (14708769)”（12.2 和 23，已修正的缺陷）。11.1 的 README（日文，E05740-04）中已修正的缺陷：453141，comp5=yes 时 COMP-4 没有改为 COMP-5（可见 COMP-4 也会被转换）；470161，某些平台上生成了 COMP5 而不是 COMP-5；707568，FORMAT=TERMINAL 时从第 1 列开始的行引起预编译错误；804021，format=terminal 时生成的 sql-runtime-vars 放在第 7 列而不是第 0 列。都没有说明哪些项被转换。
  - IRECLEN，2026-12-22：各版本都是 `IRECLEN=integer`，默认 80，“Cannot be entered inline”，“should not exceed the value of ORECLEN”，最大值“system-dependent”：Precompilers 1.8（A42525-1，第 6 章）、8.0.5（7-25）、9.2（14-25）、10.2（14-19）、11.1（14-20）、26（14.8.25，GUID-251BA944）；ORECLEN 默认 80（26，GUID-0CB1B401）。没有哪一页说明第 IRECLEN 列之后的文本会怎样。
- **网络，2026-12-22。**
  - Pro\*COBOL Precompiler for Windows NT and Windows 95/98, Getting Started, 8.1.5（A67993-01）第 2 章，https://docs.oracle.com/cd/A69464_01/nt_815/server.815/a67993/Output/ch2.htm ：Fujitsu 与 Micro Focus 的表相同；8.1.5 的配置文件“has the following option: comp5=yes”。选项本身没有默认值。
  - 检索含 COMP5 的 Linux 与 UNIX 版 Administrator's Reference：没有找到。一条检索结果提到 My Oracle Support note 412258.1：在 Linux x86-64 和 Solaris x86-64 的 10.2.0.1 到 10.2.0.4 上，用 COMP5 预编译会报“PCB-S-0001: CMD-LINE: Option does not exist: comp5”。该 note 需要登录，未读。
  - www.bnl.gov 上 Getting Started 8.0.4（a55974）的镜像重定向到另一主机，未跟随：它不是 Oracle 的网站。
- **FORMAT=ANSI 时的第 73 到 80 列，2026-12-22。** 只有 8.0.5 提到它们：“You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)”（Programmer's Guide 8.0.5，3-2）。8.1.5、9.2、10.2、11.2、12.2、19、23 和 26 的指南只给出 B 区为第 12 到 72 列（10.2，2-8；26，GUID-776F3ADD），对第 73 到 80 列没有说明。Cobaltite 按 8.0.5 忽略这些列，不给出提示。
- **都没有说明的：** 哪些项是“potential host variables”，NO 对 COMP-5 宿主变量做什么，以及第 IRECLEN 列之后的文本会怎样。

<a id="openesql-odbc"></a>

## Micro Focus：通过 ODBC 的 OpenESQL

2026-12-22 为 [通过 ODBC 连接数据库](input.md#通过-odbc-连接数据库) 检索：OpenESQL 怎样找到数据库、CONNECT 的各种形式、驱动错误的 SQLCODE 和 SQLSTATE、宿主变量的绑定。

- **在 `reference/micro-focus/visual-cobol-11.0-ja/` 中找到：** CONNECT（HRDBRHESQL07）、SQL/COBOL データ型マッピング（HRDBRHESQL13）、SQLCA（HRDBRHESQL15）、SQLSTATE 値（HRDBRHESQL16）、SQLCODE 値（HRDBRHESQL17），DB、DBMAN、TARGETDB、ALLOWNULLCHAR、AUTOFETCH（HRDBRHSQLO0G、0H、12、04、07），WHERECURRENT（GUID-DC52546D），DBMAN ユース ケース（GUID-0CF47CF6），COBES0201 和 COBES0208。
- **2026-12-22 下载到 `visual-cobol-11.0-ja/`**，来源 `https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/<page>`：ODBC（GUID-59EAB9A1）、ODBC ドライバーとデータ ソース名（GUID-48A46C68）、ODBC での OpenESQL の使用（GUID-B2350B0D）、OpenESQL 的データベース接続（GUID-CFEF4211）和 JDBC 的（GUID-0FF2CB36），以及数据库文件处理器的两页（GUID-40748F62、GUID-2B444A32），其中的连接字符串是 MFDBFH 用的，不是 `EXEC SQL` 用的。
- **用 `tools/mf-manuals/rocket.js` 从 bundle `visualcobolvs_ug_120` 下载到 `visual-cobol-12.0-en/`：** OpenESQL Preprocessor Options（lnp1742952472170）、DBMAN Use Case Scenarios（hib1742952472498）、Database Connections（nbj1742952474252）、ODBC 子树（ivi1742952477591，含 SQL Error Mapping rzl1742952189757）、COBOL Program Migration Support（xva1742952473999）、Database Management Systems（txg1742951277566），以及日期时间、定长字符串、游标、存储过程、数据类型映射和已知问题的页面。CONNECT（bcj1764777205979）、TARGETDB（qqt1742952490982）和数据类型映射（uie1742952528511）原来就有。
- **从 bundle `vcedmessages_rg_120` 下载到 `vcedmessages-12.0-en/`**，12.0 的 OpenESQL Messages 页（npf1769159809345）指向它：SQLSTATE Values（fne1742952527671）和 SQLCODE Values（hqm1742952528237）。猜测的十个 bundle 名（`visualcobol_msgs_120` 等）都返回 404；它的名字在 npf1769159809345 的链接里。
- **从 `enterprisedevelopereclwin_ug_120` 下载到 `enterprise-developer-12.0-en/`：** HCOSS 的 DIALECT（tko1742951800123）和 HCOPG 的 DIALECT（ogr1742952786371），以及 HCOSS（fic1742951274375）和 HCOPG（yst1742952179873）的子树。
- **驱动错误的 SQLCODE。** SQLSTATE 页面说，除 `01` 和 `IM` 以外的所有类都是 -10000：Server Express 5.1 WP2（rhesql16）、Visual COBOL 11.0（HRDBRHESQL16）和 12.0 的消息手册（fne1742952527671）。SQLCODE 页面从 Visual COBOL 8.0 起写着"database-provided SQLCODE values"（3.0 到 7.0 的 HRDBRHESQL17 列出这些值，但没有这句话），可它对 ODBC 错误给出的唯一值仍是 -10000。没有页面给出类 `IM` 的 SQLCODE，也没有页面说 ODBC 的本机错误进入 SQLCODE。
- **网络**（2026-12-22）：用"-10000"检索消息手册，找到上述 microfocus.com 和 docs.rocketsoftware.com 的页面，以及 Rocket 社区的一个帖子，它不是手册。
- **没有找到：** 选择数据库的指令或选项；没有对话框时 `CONNECT WITH PROMPT` 做什么；ODBC 诊断信息中的什么进入 `SQLERRD(1)` 和 `SQLERRD(2)`（"SQL server error number"、"SQL server severity"：12.0 的 iaf1742952518103，Server Express 5.1 WP2 的 rhesql15）；`INIT` 失败时的 SQLSTATE；`NOALLOWSERVERSELECT` 下 OpenESQL 认识哪些 `SELECT`；Oracle、Db2、SQL Server 以外数据库的操作系统认证。
- **审查时记下的矛盾与缺口（2026-12-22）：** HRDBRHSQLO0G 中 `DB` 是 ODBC DSN，而 GUID-CFEF4211 让 `INIT` 指定数据源、`DB` 指定数据库。11.0 的 `WHERECURRENT` 页面在 HTML 注释中写着"仅 Windows"，页面不显示；12.0 的 hff1742952527287 没有这一说明。"Visual COBOL 没有这个选项"的唯一依据是 Visual COBOL 12.0 的选项列表（iog1742952486558）中没有 `DIALECT`。同日又重新调查了这四点（见下）。

### 重新调查：WITH NO PROMPT、INIT 与 DB、WHERECURRENT、DIALECT、语句前缀

2026-12-22（T0131）调查，应用户要求对不明确之处扩大范围：其他版本、其他语种和网络。

- **`WITH NO PROMPT`：哪里都没有说明；`WITH PROMPT` 因平台而异。**
  - 本地 `reference/micro-focus/`：Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0（`dbembe.htm`）和 5.1 WP2（`rhesql07.htm`），Visual COBOL 和 Enterprise Developer 3.0 至 11.0 的英文和日文（`HRDBRHESQL07`），12.0（`bcj1764777205979`）的 CONNECT 页面。语法里都有 `WITH [NO] PROMPT`，都只说明 `WITH PROMPT`。日文页面翻译的是同一句。
  - Server Express 2.0 至 4.0 的 `dbembe.htm`：“The WITH PROMPT option has no effect in a UNIX environment.” Server Express 5.1 WP2 删去了这条说明。
  - `dbesql.htm` 的 Oracle OCI 下：Net Express 5.0、5.0 WS3、5.1 WP1 和 6.0，Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2（还有日文的 `classic/dbesql.htm`）、5.0 和 5.1 WP2 写着“WITH PROMPT parameter on CONNECT statement (not available on UNIX)”。Net Express 4.0 写的是不带括号的“WITH PROMPT parameter on CONNECT statement”（审查时更正，2026-12-22）；Net Express 3.0 和 3.1 没有这个列表。
  - 本地没有页面含 `NOPROMPT`、`SQL_DRIVER_` 或 `SQLDriverConnect`。
  - docs.rocketsoftware.com 的搜索 API（`https://docs-be.rocketsoftware.com/api/search?q=<words>&page=<n>`，2026-12-22 发现；`/api/bundle` 和 `/api/bundles` 返回 404）：“CONNECT WITH NO PROMPT OpenESQL”、“SQLDriverConnect”、“NOPROMPT ODBC connection OpenESQL”只找到上述 CONNECT 页面和 OpenESQL Assistant 的页面。
  - bundle `netexpress_ug_51wrappack1_html` 没有 `rhesql07.htm`（404）。
  - 网络（英文、日文）：Microsoft 的 SQLDriverConnect 参考、Db2 CLI 和 MariaDB Connector/ODBC 说明的是 ODBC 的 `SQL_DRIVER_NOPROMPT`，不是 OpenESQL。Rocket 社区的一个帖子（2012，“sql error 19703 in connect command ...”）在示例中用了 `CONNECT TO :svr USER :usr-pass WITH NO PROMPT`，但没有解释。microfocus.com 的 `server-express/sx11/books/dbembe.htm` 返回 404；它的 Visual COBOL 4.0 页面重定向到 opentext.com 的 404。
  - Wayback Machine（`archive.org/wayback/available`、CDX）在 2026-12-22 返回“Temporarily Offline”。
  - 审查时（2026-12-22）再次调查不带 `WITH PROMPT` 的形式是否提示，没有找到答案，所以文档把它写成 Cobaltite 的决定：
    - 在 `reference/micro-focus/` 中 grep `NO PROMPT`、`NOPROMPT` 和“prompt(ed) for the connection, login, password or user”：只找到 cbl2xml 的 `-noprompt`（Server Express 4.0 SP2 的 `dixmls.htm`）和 SQL 实用程序的退出确认（Server Express 5.0 的 `rhsqup0h.htm`）。
    - Net Express 3.0 和 3.1 的 `dbesql.htm`，示例 connect.app：“Four tests which perform connects and disconnects using a variety of syntax options are run. The fifth test displays an SQL Data Sources dialog.” 该页没有说每个测试用哪种语法，示例的源代码不在 `reference/` 中。
    - Visual COBOL 11.0 的日文 HRDBRHESQL07 只翻译了关于 `WITH PROMPT` 的那一句，没有更多内容。
    - 搜索 API：“WITH PROMPT CONNECT”只找到 Server Express 5.1 WP2 的 rhesql07 和 Enterprise Developer 10.0 的 CONNECT（cne1764778501751）；“SQL_DRIVER_COMPLETE”、“ODBC driver prompt connection dialog”和“prompt connection details”找到的是 Rocket 其他产品（Vertica、Cypress、SB/XA）的页面。
    - 网络检索 `"WITH NO PROMPT" "EXEC SQL CONNECT" OpenESQL` 找到 Visual COBOL 4.0 以及 Server Express 1.1 和 2.0 的 CONNECT 页面，还有 OpenESQL Assistant 的页面 HCOMDBSASSS022（它根据当前数据源生成“a CONNECT statement”，没有说带哪个子句；`reference/` 中有 Enterprise Developer 2.3 的日文版）。microfocus.com 的 `visual-cobol/vc60/EclWin/HCOMDBSASSS022.html` 返回 301。
- **INIT 与 DB：按选项页面解决。**
  - Net Express 3.0 的 `dbesql.htm`（supportline nx30books 的 Wayback 副本），7.4 Database Connections：“the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option.”
  - `DB` 为“The name of the data source to connect to”：Net Express 3.0、3.1、4.0 和 Server Express 2.0 至 4.0 SP2 的 `dbesql.htm`，Server Express 5.1 WP2 的 `rhsqlo0g.htm`，Enterprise Developer 2.2 和 2.3 日文版的 `HRDBRHSQLO0G`。“An ODBC DSN”：VC 11.0 的 HRDBRHSQLO0G，12.0 的 njx1742952484881。
  - `INIT` 不提供名称：`INIT[={[PROT|P]}]`（12.0 的 ibk1742952485065，8.0 的 HRDBRHSQLO0P）；Db2 预处理器的 `INIT`（pev1742952501134）及其 `DB`（“the name of the database”，vlq1742952498715）是另外的选项。
  - ibk1742952485065（还有 11.0，3.0 至 11.0 的英文和日文 HRDBRHSQLO0P）的 Comments 提到的 `INIT=S` 和 `INIT=X` 是这个 Db2 `INIT` 的值：`INIT[={[PROT|P] | S | X}]`，共享模式和独占模式（11.0 和 12.0 的 pev1742952501134，3.0、10.0 和 11.0 的日文 HRDBRHDB2O10）。OpenESQL 的语法在任何版本中都没有它们：`INIT[={[PROT|P]}]`（ibk1742952485065、HRDBRHSQLO0P），`[NO]INIT`（Server Express 4.0 SP2 的 `dbesql.htm`，5.1 WP2 的 `rhsqlo0p.htm`）。
  - 搜索 API 只在概述页 Database Connections 上找到“INIT - to identify the data source name”：Enterprise Developer 8.0（GUID-CFEF4211）、Visual COBOL 9.0（bxw1743705254836）、Enterprise Developer 10.0（qek1743377705641）和 12.0（nbj1742952474252）。
- **WHERECURRENT 的“仅 Windows”：旧说明，已撤回。**
  - `reference/micro-focus/` 中的 GUID-DC52546D：这条说明在 Visual COBOL 4.0 和 Enterprise Developer 4.0（日文）中显示；在 5.0、6.0、7.0、8.0、10.0 和 11.0 的日文页面中位于 `<!-- -->` 内；9.0 的日文页面和 5.0 至 8.0 的英文页面没有。搜索 API 在 Enterprise Developer 8.0、Visual COBOL 9.0、Enterprise Developer 10.0 和 12.0 中找到它，均无说明。
  - `visualcoboleclux_ug_120` 和 `enterprisedevelopereclux_ug_120`（Linux/UNIX 上 Eclipse 版的 Visual COBOL 和 Enterprise Developer 12.0）的目录有 `WHERECURRENT`（hff1742952527287）。已用 `tools/mf-manuals/rocket.js` 下载到 `reference/micro-focus/visual-cobol-12.0-eclux-en/`，连同该手册的 CONNECT、DB、INIT 和 Database Connections。
  - 为 Linux/UNIX 手册试过的 bundle 名：`visualcoboleclipseunix_ug_{90,100,110,120}`、`visualcobolunix_ug_120`、`enterprisedevelopereclunix_ug_120`、`visualcoboleclipselinux_ug_120`、`enterpriseserverunix_ug_120` 返回 404；`visualcoboleclux_ug_120` 和 `enterprisedevelopereclux_ug_120` 返回 200；搜索 API 还显示了 `visualcoboleclipseux_ug_90`、`_100` 和 `entdeveclipseux_ug_100`。
- **DIALECT：只有 Enterprise Developer 有。**
  - SQL 编译器指令选项的总列表 iog1742952486558 在 Visual COBOL 和 Enterprise Developer 11.0、12.0 中是同一页，两者都没有 `DIALECT`。
  - Enterprise Developer 12.0 把 `DIALECT` 放在“SQL Compiler Directive Options - HCOSS”（rtw1742951807493）和“- HCOPG”（aod1742952786018）下。Visual COBOL 12.0 的 Visual Studio 版（`visualcobolvs_ug_120`）和 Linux/UNIX 的 Eclipse 版（`visualcoboleclux_ug_120`）的目录都没有；Enterprise Developer 12.0 的 Linux/UNIX 手册有 `DIALECT`（tko1742951800123）。
  - rme1742952214503（Enterprise Developer 12.0，Developer: My Application Uses DB2）：“Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server.” 已下载到 `enterprise-developer-12.0-en/`。
  - Enterprise Developer 2.2 Update 1、2.2 Update 2 和 2.3（日文，GUID-CC2FB14F）的默认值是 `DIALECT=MAINFRAME`；12.0 是 `DIALECT=NONE`。
- **语句前缀。**
  - omn1742951800388（HCOSS）：`[NOPLAN]`、`[MAINFRAME]`、`[NODIALECT]`；pul1742952785439（HCOPG）：`[MAINFRAME]`、`[NODIALECT]`。
  - yke1742951800539，Application Progression from DB2 to SQL Server，第 4 阶段，`DIALECT` 为 `NONE`：“Remove all [MAINFRAME] and [NODIALECT] statement prefixes specified for previous stages. These prefixes cause compilation errors when DIALECT is set to NONE. However, you can specify the [NOPLAN] prefix on statements of your choice.”
  - Visual COBOL 没有页面含 `NOPLAN`（本地 grep；搜索 API “NOPLAN statement prefix”只找到 Enterprise Developer 7.0、10.0 和 12.0）。
  - omn1742951800388 和 pul1742952785439 的 Dependencies：“Statement prefixes must be used in conjunction with the DIALECT compiler directive option.” omn1742951800388 关于 `[NOPLAN]`：“not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time”；它的 Example 1 还加上绑定脚本和 `ACCESS` 的存储过程。没有找到页面说这种语句的结果与不带前缀的有何不同（审查时调查，2026-12-22：上述页面、tko1742951800123、yke1742951800539）。
  - HCOPG 的 `DIALECT` 页面没有为 `NONE` 列出前缀（ogr1742952786371），qqt1742952490982 说“When using HCOPG, the TARGETDB directive is mandatory as well as DIALECT=MAINFRAME”；没有页面说 `TARGETDB` 为 PostgreSQL 时 `NONE` 适用两个 `DIALECT` 页面中的哪一个。

<a id="cics-ims-implementations"></a>
## CICS 与 IMS：实现与翻译器选项

**2026-12-22 查过，没有结果**（台账 T0071）。没有找到哪本手册写出 ED 的 EXECDLI 选项、ED 的 DFHEIBLK 布局、BMS 的字符集指令、ED 中与 `SYSEIB` 和 `NOLENGTH` 对应的选项，或 TXSeries 中 EIB 的编码。结论见 [precompilers.md](precompilers.md#子系统由产品决定不由方言决定)。

- Enterprise Developer 11.0 日文版：
  - `CICSECM` 的选项 `EXECDLI` 没有单独的页面；HRCORHCPRE01 只列出了它；
  - 没有页面给出 ED 的 DFHEIBLK 副本的布局；
  - 没有设定字符集的 BMS 指令（HRCORHBMSD01 的列表里没有）；
  - `CICSECM` 中没有与 `SYSEIB` 或 `NOLENGTH` 对应的选项（HRCORHCPRE01 里没有）。
- TXSeries for Multiplatforms 8.2（c_data_cnvrsn）与 10.1（数据转换概要；EBCDIC 与 ASCII 之间的转换）：IBM Docs 只返回目录，没有关于 EIB 编码或字节序的内容。
- 网络搜索：
  - `Enterprise Server MF_CHARSET EBCDIC CICS region CHARSET directive programs must match`：ED 2.3、3.0、7.0 中是同一段文字，没有专门针对 CICS 的内容；
  - `Enterprise Developer CICS EBCDIC program DFHAID BMS mapset compile EBCDIC`：找到 GUID-426871B3 和 IBM 关于 CICS 数据转换的页面，没有 ED 中 DFHAID 的值。
- IBM IMS 手册：`reference/` 中没有。PCB 的字节序依据其 COMP 声明，不另行引用。

<a id="mq-opentp1-implementations"></a>
## IBM MQ 与 OpenTP1：实现与数据

**2026-12-21 与 2026-12-22 查过，没有结果**（台账 T0072）。没有 Micro Focus 的页面说明 COBOL 程序怎样调用 MQ 或给出 MQ 的指令，IBM MQ 关于编码的页面 q091390_ 也没有给出 Linux 和 AIX 上 Micro Focus COBOL 的 MQENC_NATIVE。结论见 [precompilers.md](precompilers.md#子系统由产品决定不由方言决定)。

- 在 `reference/`（所有厂商）中 grep OpenTP1、MQSeries、WebSphere MQ、MQGET、MQCONN，只找到：
  - Server Express 4.0 SP2 的 `thesmc13.htm`（关于 ESMAC 跟踪的说明）；
  - Object COBOL 4.1 的 `prwrit.htm`（“MQSeries Three Tier”的 SERIAL 和 thread_safe）；
  - ED 与 Visual COBOL 日文版的目录（ES MQ 监听器、MQ-IMS 桥）。
- 用 curl 访问 ibm.com/docs：得到“IBM notice: The page you requested cannot be displayed”页面（拦截机器人）。页面改用网页抓取阅读，因此没有保存到 `reference/`。
- microfocus.com/documentation（ED 5.0 中 ES for .NET 的 MQI 页面 GUID-18144D1A-374C-4262-B077-9A03BDEC62D0，以及 ACUCOBOL 的页面）：403。dl.microfocus.com 重定向到 403。ACUCOBOL 的页面从 Wayback Machine 读取（id_，2024）。
- IBM MQ 9.4 的“Preparing COBOL programs in Linux”按主题 URL 只返回目录，因此改用 9.2 的页面 q028500_。
- Linux 和 AIX 上 Micro Focus COBOL 的 MQENC_NATIVE：q091390_ 中没有写。仍未解决。
- CSQUCVX 与 crtmqcvx 是否接受 COBOL：文档只写了 C（来自搜索结果，页面未打开）。
- ISO/IEC 1989:2014 样本：没有关于通信功能的内容（只是样本）。
- 下载：无。`reference/hitachi/3000-3-d55-a0.pdf` 由 T0066 保存，由 T0106 登记。

<a id="nist-suite-and-copybooks-licence"></a>
## 许可：NIST COBOL 85 测试套件与内置副本文件

于 2026-12-22 检索（台账 T0111）。这里记录的是各来源怎么说，不是法律意见。

**NIST COBOL 85 测试套件（CCVS85，`newcob.val`）不是美国政府作品，也没有找到它的许可。** NIST 写明作者是英国 National Computing Centre，程序本身打印“COPY - NOT FOR DISTRIBUTION”，分发它的各方都没有写明条款。因此仓库中不含该套件的任何程序。测试像 GnuCOBOL 和 GCC 那样在测试时从套件读取 `NC215A.CBL` 和 `SQ101M.CBL`（`crates/cobaltite-cobol/tests/golden.rs` 的 `nist_programs_match_java`）；`crates/cobaltite-cobol/tests/licence.rs` 检查测试数据中没有这些程序。

- NIST，“COBOL Test Suites”，`http://www.itl.nist.gov/div897/ctg/cobol_form.htm`（Wayback 存档，1997-06-16 至 2023-05-31）：“The COBOL85 test suite is a product of the National Computing Centre, UK.”页面没有许可，也没有版权声明。1997 年下载前要求填写姓名、电子邮件和单位；1999 至 2023 年直接链接 `newcob.val.Z`（4417 KB，5/27/99）。2026-12-22 该页和 `suites/newcob.val.Z` 都重定向到 `https://www.nist.gov/itl`。
- 17 U.S.C. 101 与 105（law.cornell.edu）：“Copyright protection under this title is not available for any work of the United States Government”。这种作品是“prepared by an officer or employee of the United States Government as part of that person's official duties”。National Computing Centre 两者都不是。
- NIST，“Copyright, Fair Use, and Licensing Statements for SRD, Data, Software, and Technical Series Publications”（2026-11-05 更新）：“The software developed by NIST employees is not subject to copyright protection within the United States”；“Some works published by NIST may have been written by third parties and may be subject to copyright protection.”
- NTIS 记录 PB89151310，“COBOL 85 Compiler Validation System (CCVS 85) User Guide (Version 2.0)”，1986：团体作者为曼彻斯特的 National Computing Centre Ltd. 和 Falls Church 的 Office of Software Development and Information Technology（GSA）。套件本身以磁带 PB89-151260 出售。记录没有条款。
- GnuCOBOL 镜像的套件（`https://gnucobol.sourceforge.io/files/newcob.val.tar.gz`，2016-04-22 的 `newcob.val`，首行“CCVS85 VERSION 4.0 01 OCT 1992”）：
  - 程序的标题行写着“CCVS85 4.2 COPY - NOT FOR DISTRIBUTION”（`CCVS-H-2A` 的三个 FILLER）、“FOR OFFICIAL USE ONLY”和“COPYRIGHT 1985”（有的是“COPYRIGHT 1985,1986”）。`NC215A.CBL`（第 146 至 171 行）和 `SQ101M.CBL`（第 357 至 380 行）有相同的行。
  - 通信和调试模块的程序写着“CCVS74 NCC COPY, NOT FOR DISTRIBUTION.”。
  - 没有一行写出版权持有人，也没有一行给出许可。
- GnuCOBOL 3.2 不附带该套件。`tests/cobol85/README` 和 `Makefile.am` 从 `URL_NEWCOB_Z = https://www.itl.nist.gov/div897/ctg/suites/newcob.val.Z` 或 `URL_NEWCOB_TAR_GZ = https://gnucobol.sourceforge.io/files/newcob.val.tar.gz` 下载。Debian 的源码包 `gnucobol3` 3.2-4（sources.debian.org）的 `tests/cobol85` 中也没有 `newcob.val`。
- GCC 邮件列表：
  - Tim Josling，2003-05-06，gcc 列表：“While they have given permission to use the suite freely, it is not public domain, nor copyright FSF.”Geoff Keating 的回答：“It would depend on the exact license.”
  - James K. Lowden，2025-02-04，gcc-patches，“Re: The COBOL front end, in 8 notes + toplevel patch”：“The code has neither license nor copyright notice.”他还说 CCVS 用户指南印有“Copyright 1993 The National Computing Centre Limited All rights reserved”，并说“CCVS funding came from the US government”。
  - Richard Biener，Simon Sobisch 于 2025-04-07 引用：一个测试框架“plus a contrib/download_cobol_nist script that downloads the NIST file”。即在测试时下载，而不是把副本放进源码树。
- Koopa（`../koopa`，2009 年的 BSD 许可）。`README.md`：“a COBOL85 test suite by the National Computing Centre, UK ... The licensing is unclear, but the code is offered publicly at the above site.”`testsuite/cobol85/README.txt`：“I am unsure of the license, but it seems to be in the public domain.”Cobaltite 的 NIST 测试在测试时从这个文件夹读取套件。
- NIST VPL 1997-10-17 的通知（`vpl/newvplnotice.htm`，Wayback）：“All ITL developed conformance testing material is available without charge. Anyone may freely use this material to conduct their own testing.”这只涉及 ITL 自己开发的材料，不涉及 NIST 称为 NCC 产品的 CCVS85。
- 现在谁持有权利不明。National Computing Centre 的商业部分于 1999 年成为 NCC Group；其余部分进入破产管理，一家新公司改名为 The National Computing Centre Limited（Companies House 04225835）并收购了其资产。没有来源说明 CCVS85 的版权归谁。

没有找到：

- NIST、NTIS、National Computing Centre 或其继承者的许可、授权或公有领域声明。CCVS85 用户指南本身（NTIS PB89151310）在网上找不到，网络检索也一无所获。
- Wayback 上 `cobol_form.htm` 周围的页面（`vpl/intro.htm`、`vpl/language.htm`、`vpl/vplnotic.htm`）没有提到 COBOL 套件的条款。`language.htm` 只说副本“can be downloaded”。

**43 个内置副本文件中，6 个是 Cobaltite 自己的文本，1 个采用 Apache License 2.0，36 个照录厂商印出的声明。这 36 个没有找到许可。** 每个文件的头部写明了来源（`crates/cobaltite-copybooks/builtin`）。

- 自己的文本，依据事实编写。手册给出名称，顺序和值由其他页面推出：
  - `cics/DFHAID.cpy` 与 `cics/DFHBMSCA.cpy`：名称来自 CICS TS，值来自 3270 Data Stream Programmer's Reference。
  - `le/CEEIGZCT.cpy` 与 `le/IGZIGZCT.cpy`：条件标记由 Language Environment Run-Time Messages（SA22-7566）的编号和 Programming Guide（SA22-7561）的格式算出。
  - `mfunit/mfunit.cpy` 与 `mfunit/mfunit_prototypes.cpy`：依据头部所列的 Visual COBOL 11.0 页面编写。
  - 没有发现妨碍以项目许可（BSD-3-Clause）发布这 6 个文件的东西。但它们的名称取自 IBM 的列表（CICS、Language Environment）和 Micro Focus 的页面，只有值和顺序是推出的。因此它们的地位也属于下面照录声明的同一个未决法律问题。
- Apache License 2.0：`mq/CMQV.cpy`，取自 `mq-mqi-nodejs` 的值（`lib/mqidefs_*.js`，“Copyright (c) IBM Corporation 1993,2026”）。
  - 条款已满足：许可副本（`builtin/mq/LICENSE-APACHE`）、版权行，以及说明“Changed: turned into COBOL, and without the constants for PCF”。
  - 该仓库没有 `NOTICE` 文件（GitHub API，2026-12-22），所以第 4(d) 条不适用。
  - 因为这个文件，crate 的 `license` 字段写为 `BSD-3-Clause AND Apache-2.0`（由 `crates/cobaltite-copybooks/tests/licence.rs` 检查）。
- 照录厂商印出的声明（“As in …”、“Written after figure …”）：
  - `oracle/`（5 个）：Pro\*COBOL Developer's Guide 的图 8-2 和 8-3。其前言（Programmer's Guide 23）写道：“Except as expressly permitted in your license agreement or allowed by law, you may not use, copy, reproduce, translate, broadcast, modify, license, transmit, distribute, exhibit, perform, publish, or display any part, in any form, or by any means.”
  - `db2/`（2 个）：Db2 for z/OS SQL Reference 的“The included SQLCA”和“The included SQLDA”。
  - `hirdb/`（5 个）：HiRDB Version 10 UAP Development Guide 的附录 A.2、B.2 和 E.2。
  - `openesql/SQLCA.cpy`：Visual COBOL 11.0 的页面 HRDBRHESQL15。
  - `dialog-character/`（2 个）：Net Express 3.0 Dialog System 手册的 10.1.1.4 节。
  - `dialog/DS-CNTRL.MF`：Micro Focus 自己的 `ds-cntrl.mf`（Dialog System 2）的数据项，取自一名学生贴到 COBOL 新闻组的展开列表（`reference/README.md`，`ds-cntrl-listing.html`）。文件的名称、图样、值和顺序与该列表相同；注释行是 Cobaltite 的。
  - `mq/`（14 个，`CMQV.cpy` 以外）：IBM MQ Application Programming Reference 中 MQDLH、MQGMO、MQMD、MQOD、MQPMO、MQTM 和 MQTMC2 的 COBOL 声明。
  - `xopen/`（6 个）：X/Open XATMI 与 TX 规范的 TPINTRO 和 TXINTRO。
  - 读过条款的手册中，没有一本授予复制或再分发其声明的权利（见下）。程序为互操作必须遵循的记录布局能否受保护，是法律问题；手册没有回答，这次检索也无法回答。

没有找到：

- Oracle、IBM、Hitachi、Micro Focus（Rocket Software）或 The Open Group 对其印出的声明给出的许可或授权。读过的条款：
  - Oracle：Pro\*COBOL Programmer's Guide 23 的前言（上面已引）和 Pro\*COBOL Supplement 1.8（A42524-1）的前言：“provided under a license agreement containing restrictions on use and disclosure and is also protected by copyright law”。
  - IBM：CICS TS 5.3 Application Programming Reference SC34-7402-00 写有“© Copyright IBM Corporation 1989, 2015. US Government Users Restricted Rights - Use, duplication or disclosure restricted by GSA ADP Schedule Contract with IBM Corp.”，没有复制许可。
  - Micro Focus：`reference/micro-focus/net-express-3.0` 中 Net Express 3.0 的页面写着：“Copyright © 1998 Micro Focus Limited. All rights reserved.”
  - 没有读其条款的：HiRDB UAP Development Guide 和 X/Open 规范，两者都不在 `reference/` 中。

<a id="ibm-mq-calls"></a>

## IBM MQ：MQI 调用的页面

图导出识别的 14 个 MQI 调用以及 MQBACK、MQCMIT、MQINQ、MQSET 的参数和 MQOD 的布局，已从 IBM MQ 9.4.x 读到（台账 T0137，2026-12-22）。为 T0114 做的第一次查找只找到 MQCLOSE 和 MQBUFMH。MQCTL、MQDLTMH、MQDLTMP、MQINQMP、MQSETMP、MQSTAT 和 MQSUBRQ 这 7 个调用随后读到（台账 T0149，2026-12-22）。

- **ibm.com/docs，2026-12-22：** 下载页面得到 HTTP 403（"IBM notice" 页面），与 T0072 相同。页面本身当时没有保存到那里。
- **Wayback Machine，2026-12-22：** 它对 `www.ibm.com/docs/en/ibm-mq/9.x` 的索引里，MQI 调用的页面很少。
  - 已读："MQCLOSE - Close object"（9.1，q101740_）和 "MQBUFMH - Convert buffer into message handle"（9.3，q101710_），各有 COBOL 调用形式以及每个参数的类型和方向。按存档返回的原样保存在 `reference/ibm-mq/`（`mq-9.1-q101740_-mqclose.html`、`mq-9.3-q101710_-mqbufmh.html`）。
  - 按所试的主题名在存档里找不到：MQBACK、MQBEGIN、MQCB、MQCMIT、MQCONN、MQCONNX、MQCRTMH、MQCTL、MQDISC、MQDLTMH、MQDLTMP。MQGET、MQINQ、MQOPEN、MQPUT、MQPUT1、MQSET、MQSTAT、MQSUB 和 MQSUBRQ 没有查到。
  - 旧的 Knowledge Center 网址（`support/knowledgecenter/SSFKSJ_9.1.0/com.ibm.mq.ref.dev.doc/`）在存档里有四个页面，都不是调用。
- **调用的名字：** q101740_ 提到 MQOPEN、MQSUB、MQCONN、MQCONNX、MQDISC、MQGET 和 MQCB 调用；q101710_ 提到 MQCRTMH、MQMHBUF 和 MQBEGIN；q097780_（MQMDE，9.3，T0072 时已读）提到 MQPUT、MQPUT1 和 MQGET。
- **用 WebFetch 读 IBM MQ 9.4.x，2026-12-22（台账 T0137）：** 经用户 2026-12-22 批准，通过 WebFetch 读取页面；curl 仍得到 403，Wayback Machine 没有 9.4.x 的副本（其 CDX 对 9.4 回答 "Temporarily Offline"，也没有返回任何调用）。页面 ID 取自 "Function calls"（q101640_）和 "Data types used in the MQI"（q093560_）的子链接。每个页面的摘录（调用、每个参数的类型行、COBOL 声明），而不是页面本身，保存在 `reference/ibm-mq/mq-9.4-<page>-<name>.md`。MQGET 和 MQINQ 的 CALL 语句 WebFetch 只给了概括，但参数的顺序和方向仍有明确说明。
- **各调用的参数，IBM MQ 9.4.x**（各调用页面上的 "Type: ... - input"、"output"、"input/output"；CompCode 和 Reason 总在最后）：

| 调用 | 页面 | 参数顺序及方向 |
| --- | --- | --- |
| MQBACK | q101690_ | Hconn in; CompCode out; Reason out |
| MQBEGIN | q101700_ | Hconn in; BeginOptions (MQBO) in/out; CompCode out; Reason out |
| MQBUFMH | q101710_ | Hconn in; Hmsg in; BufMsgHOpts (MQBMHO) in; MsgDesc (MQMD) in/out; BufferLength in; Buffer in/out; DataLength out; CompCode out; Reason out |
| MQCB | q101720_ | Hconn in; Operation in; CallbackDesc (MQCBD) in; Hobj in; MsgDesc (MQMD) in; GetMsgOpts (MQGMO) in; CompCode out; Reason out |
| MQCLOSE | q101740_ | Hconn in; Hobj in/out; Options in; CompCode out; Reason out |
| MQCMIT | q101750_ | Hconn in; CompCode out; Reason out |
| MQCONN | q101760_ | QMgrName (PIC X(48)) in; Hconn out; CompCode out; Reason out |
| MQCONNX | q101770_ | QMgrName (PIC X(48)) in; ConnectOpts (MQCNO) in/out; Hconn out; CompCode out; Reason out |
| MQCRTMH | q101780_ | Hconn in; CrtMsgHOpts (MQCMHO) in; Hmsg out; CompCode out; Reason out |
| MQCTL | q101790_ | Hconn in; Operation in; ControlOpts (MQCTLO) in; CompCode out; Reason out |
| MQDISC | q101800_ | Hconn in/out; CompCode out; Reason out |
| MQDLTMH | q101810_ | Hconn in; Hmsg in/out; DltMsgHOpts (MQDMHO) in; CompCode out; Reason out |
| MQDLTMP | q101820_ | Hconn in; Hmsg in; DltPropOpts (MQDMPO) in; Name (MQCHARV) in; CompCode out; Reason out |
| MQGET | q101830_ | Hconn in; Hobj in; MsgDesc (MQMD) in/out; GetMsgOpts (MQGMO) in/out; BufferLength in; Buffer out; DataLength out; CompCode out; Reason out |
| MQINQ | q101840_ | Hconn in; Hobj in; SelectorCount in; Selectors in; IntAttrCount in; IntAttrs out; CharAttrLength in; CharAttrs out; CompCode out; Reason out |
| MQINQMP | q101850_ | Hconn in; Hmsg in; InqPropOpts (MQIMPO) in/out; Name (MQCHARV) in/out; PropDesc (MQPD) out; Type in/out; ValueLength in; Value out; DataLength out; CompCode out; Reason out |
| MQMHBUF | q101860_ | Hconn in; Hmsg in; MsgHBufOpts (MQMHBO) in; Name (MQCHARV) in; MsgDesc (MQMD) in/out; BufferLength in; Buffer out; DataLength out; CompCode out; Reason out |
| MQOPEN | q101870_ | Hconn in; ObjDesc (MQOD) in/out; Options in; Hobj out; CompCode out; Reason out |
| MQPUT | q101880_ | Hconn in; Hobj in; MsgDesc (MQMD) in/out; PutMsgOpts (MQPMO) in/out; BufferLength in; Buffer in; CompCode out; Reason out |
| MQPUT1 | q101890_ | Hconn in; ObjDesc (MQOD) in/out; MsgDesc (MQMD) in/out; PutMsgOpts (MQPMO) in/out; BufferLength in; Buffer in; CompCode out; Reason out |
| MQSET | q101900_ | Hconn in; Hobj in; SelectorCount in; Selectors in; IntAttrCount in; IntAttrs in; CharAttrLength in; CharAttrs in; CompCode out; Reason out |
| MQSETMP | q101910_ | Hconn in; Hmsg in; SetPropOpts (MQSMPO) in; Name (MQCHARV) in; PropDesc (MQPD) in/out; Type in; ValueLength in; Value in; CompCode out; Reason out |
| MQSTAT | q101920_ | Hconn in; Type in; Stat (MQSTS) in/out; CompCode out; Reason out |
| MQSUB | q101930_ | Hconn in; SubDesc (MQSD) in/out; Hobj in/out; Hsub out; CompCode out; Reason out |
| MQSUBRQ | q101940_ | Hconn in; Hsub in; Action in; SubRqOpts (MQSRO) in/out; CompCode out; Reason out |

- **MQOD，IBM MQ 9.4.x q098100_（COBOL 声明）和 q098105_（字段详情）：** StrucId PIC X(4)，Version 和 ObjectType PIC S9(9) BINARY，然后是 MQOD-OBJECTNAME PIC X(48)、ObjectQMgrName X(48)、DynamicQName X(48)、AlternateUserId X(12)；其后是 RecsPresent、KnownDestCount、UnknownDestCount、InvalidDestCount、ObjectRecOffset 和 ResponseRecOffset PIC S9(9) BINARY，ObjectRecPtr 和 ResponseRecPtr POINTER，AlternateSecurityId X(40)，ResolvedQName X(48)，ResolvedQMgrName X(48)，三个 MQCHARV 组（ObjectString、SelectionString、ResObjectString）和 ResolvedType PIC S9(9) BINARY。摘录没有给出这些字段属于结构的哪一版。
  - ObjectName："This is the local name of the object as defined on the queue manager identified by ObjectQMgrName"；"an input/output field for the MQOPEN call when ObjectName is the name of a model queue"，"an input-only field in all other cases"；长度为 MQ_Q_NAME_LENGTH。
  - 页面没有给出字节偏移。按声明推算：ObjectName 是第 12-59 字节（偏移 12，长度 48）；第 1 版字段到 168 结束；ObjectRecPtr 之后的偏移取决于 POINTER 的大小。
- **另外 7 个调用，IBM MQ 9.4.x（台账 T0149，2026-12-22）：** 调用页面上的 COBOL 声明。
  - 句柄和计数为 PIC S9(9) BINARY；Hmsg 为 PIC S9(18) BINARY（MQDLTMP、MQINQMP、MQSETMP；MQDLTMH 页面没有声明 HMSG）；Value 为 PIC X(n)。
  - 选项结构用 COPY 引入：CMQCTLOV（MQCTL）、CMQDMHOL（MQDLTMH，是不带初值的 L 文件）、CMQDMPOV、CMQCHRVV（Name）、CMQIMPOV、CMQPDV、CMQSMPOV、CMQSTSV、CMQSROV。
  - MQSUBRQ：Action 唯一有效的值是 MQSR_ACTION_PUBLICATION。MQSTAT：重连类状态只对客户端连接有效。MQSETMP：IBM COBOL for z/OS 不支持 MQTYPE_FLOAT32 和 MQTYPE_FLOAT64。MQCTL：z/OS 上的 CICS 和非线程库不支持 MQOP_START。
- **未读：** MQCB_FUNCTION（q101730_），T0114 不识别它；以及这 7 个调用的选项结构（MQCTLO、MQDMHO、MQDMPO、MQIMPO、MQPD、MQSMPO、MQSRO、MQSTS、MQCHARV；列在 q093560_ 中）。结构 MQMD、MQPMO、MQGMO、MQCNO、MQCSP 和 MQSD 见 [IBM MQ：结构和 Encoding 字段](#ibm-mq-structures)。

<a id="ibm-mq-structures"></a>

## IBM MQ：结构和 Encoding 字段

IBM MQ 9.4.x 页面上 MQMD、MQPMO 和 MQGMO 的 COBOL 布局是完整的；MQCNO 只到第 5 版完整，MQCSP 只到 Reserved2，MQSD 没有可用的 COBOL 声明。MQENC_NATIVE 为 Windows 上的 Micro Focus COBOL 单列一个值 17（二进制整数为 NORMAL，最高有效字节在前），而 Windows 本身是 546（REVERSED）；没有页面给出 Linux 上 Micro Focus COBOL 的值。

- **读取方式（台账 T0149，2026-12-22）：** 用 WebFetch 读 `https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/<page>.html`，页面 ID 取自 "Data types used in the MQI"（q093560_）的子链接；curl 仍得到 403。摘录在 `reference/ibm-mq/mq-9.4-<page>-<name>.md`。
- **偏移是推算的，不是页面写的：** 没有页面给出字节偏移或结构长度。下面的偏移按声明顺序把 COBOL 项的大小相加：X(n) 为 n 字节，S9(9) BINARY 为 4，S9(18) BINARY 为 8，POINTER 为 p（4 或 8）。不加填充字节：声明里没有 SYNCHRONIZED。q023750_ 只要求 "Align your IBM MQ structures on word boundaries before passing them to the MQI calls."
- **初值：** 取自各结构页面的表；"¬" 表示一个空格，"Null string or blanks" 在 C 以外表示空格。后缀为 V 的 COPY 文件带初值，后缀为 L 的不带（q023730_）。MQMD（q097390_）、MQPMO（q098650_）、MQCNO（q095410_）和 MQCSP（q095610_）的页面说 COPY 文件包含当前版本，但 Version 设为第 1 版；MQGMO 和 MQSD 的页面没有这样说。

| 结构 | 页面 | 当前版本 | COPY 文件中的 Version | 各版本新增的字段 | 各版本的结束位置（推算） |
| --- | --- | --- | --- | --- | --- |
| MQMD | q097390_ | 2 | 1 | 1: StrucId～ApplOriginData（24 个字段）; 2: GroupId, MsgSeqNumber, Offset, MsgFlags, OriginalLength | 1: 324; 2: 364 |
| MQPMO | q098650_ | 3 | 1 | 1: StrucId～ResolvedQMgrName; 2: RecsPresent～ResponseRecPtr; 3: OriginalMsgHandle, NewMsgHandle, Action, PubLevel | 1: 128; 2: 144+2p; 3: 168+2p |
| MQGMO | q096710_, q096715_ | 4 | 1 | 1: StrucId～ResolvedQName; 2: MatchOptions, GroupStatus, SegmentStatus, Segmentation, Reserved1; 3: MsgToken, ReturnedLength; 4: Reserved2, MsgHandle | 1: 72; 2: 80; 3: 100; 4: 112 |
| MQCNO | q095410_ | 8 | 1 | 1: StrucId, Version, Options; 2: ClientConnOffset, ClientConnPtr; 3: ConnTag; 4: SSLConfigPtr, SSLConfigOffset; 5: ConnectionId, SecurityParmsOffset, SecurityParmsPtr; 6: Reserved, CCDTUrlLength, CCDTUrlPtr, CCDTUrlOffset; 7: ApplName, Reserved2; 8: BalanceParmsOffset, BalanceParmsPtr | 1: 12; 2: 16+p; 3: 144+p; 4: 148+2p; 5: 176+3p; 6～8：无 |
| MQCSP | q095610_, q095615_ | 3 | 1（q095615_ 写作 3） | 1: StrucId～CSPPasswordLength; 2: Reserved3, InitialKeyPtr, InitialKeyOffset, InitialKeyLength; 3: Reserved4, TokenPtr, TokenOffset, TokenLength | 无；Reserved2 从 24+p 开始 |
| MQSD | q100010_ | 1 | 1 | 只有第 1 版 | 无 |

| MQMD 字段 | PIC | 偏移 | 初值 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQMD_STRUC_ID |
| Version | S9(9) BINARY | 4 | MQMD_VERSION_1 (1) |
| Report | S9(9) BINARY | 8 | MQRO_NONE (0) |
| MsgType | S9(9) BINARY | 12 | MQMT_DATAGRAM (8) |
| Expiry | S9(9) BINARY | 16 | MQEI_UNLIMITED (-1) |
| Feedback | S9(9) BINARY | 20 | MQFB_NONE (0) |
| Encoding | S9(9) BINARY | 24 | MQENC_NATIVE（"Depends on environment"） |
| CodedCharSetId | S9(9) BINARY | 28 | MQCCSI_Q_MGR (0) |
| Format | X(8) | 32 | MQFMT_NONE（空格） |
| Priority | S9(9) BINARY | 40 | MQPRI_PRIORITY_AS_Q_DEF (-1) |
| Persistence | S9(9) BINARY | 44 | MQPER_PERSISTENCE_AS_Q_DEF (2) |
| MsgId | X(24) | 48 | MQMI_NONE（空值） |
| CorrelId | X(24) | 72 | MQCI_NONE（空值） |
| BackoutCount | S9(9) BINARY | 96 | 0 |
| ReplyToQ | X(48) | 100 | 空格 |
| ReplyToQMgr | X(48) | 148 | 空格 |
| UserIdentifier | X(12) | 196 | 空格 |
| AccountingToken | X(32) | 208 | MQACT_NONE（空值） |
| ApplIdentityData | X(32) | 240 | 空格 |
| PutApplType | S9(9) BINARY | 272 | MQAT_NO_CONTEXT (0) |
| PutApplName | X(28) | 276 | 空格 |
| PutDate | X(8) | 304 | 空格 |
| PutTime | X(8) | 312 | 空格 |
| ApplOriginData | X(4) | 320 | 空格 |
| GroupId | X(24) | 324 | MQGI_NONE（空值） |
| MsgSeqNumber | S9(9) BINARY | 348 | 1 |
| Offset | S9(9) BINARY | 352 | 0 |
| MsgFlags | S9(9) BINARY | 356 | MQMF_NONE (0) |
| OriginalLength | S9(9) BINARY | 360 | MQOL_UNDEFINED (-1) |

| MQPMO 字段 | PIC | 偏移 | 初值 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQPMO_STRUC_ID ('PMO¬') |
| Version | S9(9) BINARY | 4 | MQPMO_VERSION_1 (1) |
| Options | S9(9) BINARY | 8 | MQPMO_NONE (0) |
| Timeout | S9(9) BINARY | 12 | -1 |
| Context | S9(9) BINARY | 16 | 0 |
| KnownDestCount | S9(9) BINARY | 20 | 0 |
| UnknownDestCount | S9(9) BINARY | 24 | 0 |
| InvalidDestCount | S9(9) BINARY | 28 | 0 |
| ResolvedQName | X(48) | 32 | 空格 |
| ResolvedQMgrName | X(48) | 80 | 空格 |
| RecsPresent | S9(9) BINARY | 128 | 0 |
| PutMsgRecFields | S9(9) BINARY | 132 | MQPMRF_NONE (0) |
| PutMsgRecOffset | S9(9) BINARY | 136 | 0 |
| ResponseRecOffset | S9(9) BINARY | 140 | 0 |
| PutMsgRecPtr | POINTER | 144 | 空指针 |
| ResponseRecPtr | POINTER | 144+p | 空指针 |
| OriginalMsgHandle | S9(18) BINARY | 144+2p | MQHM_NONE (0) |
| NewMsgHandle | S9(18) BINARY | 152+2p | MQHM_NONE (0) |
| Action | S9(9) BINARY | 160+2p | MQACTP_NEW (0) |
| PubLevel | S9(9) BINARY | 164+2p | 9 |

| MQGMO 字段 | PIC | 偏移 | 初值 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQGMO_STRUC_ID ('GMO¬') |
| Version | S9(9) BINARY | 4 | MQGMO_VERSION_1 (1) |
| Options | S9(9) BINARY | 8 | MQGMO_NO_WAIT (0) |
| WaitInterval | S9(9) BINARY | 12 | 0 |
| Signal1 | S9(9) BINARY; z/OS 上为 POINTER | 16 | 0; z/OS 上为空指针 |
| Signal2 | S9(9) BINARY | 20 | 0 |
| ResolvedQName | X(48) | 24 | 空格 |
| MatchOptions | S9(9) BINARY | 72 | MQMO_MATCH_MSG_ID + MQMO_MATCH_CORREL_ID (3) |
| GroupStatus | X | 76 | MQGS_NOT_IN_GROUP ('¬') |
| SegmentStatus | X | 77 | MQSS_NOT_A_SEGMENT ('¬') |
| Segmentation | X | 78 | MQSEG_INHIBITED ('¬') |
| Reserved1 | X | 79 | '¬' |
| MsgToken | X(16) | 80 | MQMTOK_NONE（空值） |
| ReturnedLength | S9(9) BINARY | 96 | MQRL_UNDEFINED (-1) |
| Reserved2 | S9(9) BINARY | 100 | '¬'（按页面原样） |
| MsgHandle | S9(18) BINARY | 104 | MQHM_NONE (0) |

- **页面上的缺陷和矛盾**（受影响之处不推算布局）：
  - MQCNO q095410_：第 6 到 8 版字段的 COBOL 行（MQCNO-CCDTURLLENGTH 到 MQCNO-BALANCEPARMSPTR）只有名字，没有 PIC。C 和 PL/I 声明给出 MQLONG/fixed bin(31)、pointer、MQBYTE4、MQCHAR28，但顺序是 CCDTUrlLength、CCDTUrlOffset、CCDTUrlPtr，而 COBOL 列的是 CCDTURLLENGTH、CCDTURLPTR、CCDTURLOFFSET。
  - MQCSP q095610_：两个 COBOL 块里都是 "15 MQCSP-RESERVED2         PIC X(4)."，但 C 声明和字段详情 q095615_ 把 Reserved2 写成 MQBYTE8（"A reserved field, required for pointer alignment on IBM i."）。表中 Version 的初值是 MQCSP_VERSION_1；q095615_ 却说 "The initial value of this field is MQCSP_VERSION_3."。表中 Reserved1 的初值是 "Null string or blanks"；q095615_ 却说 "The initial value of this field is all null."
  - MQSD q100010_：COBOL 声明从 "20  MQSD-OBJECTSTRING-VSPTR" 开始（没有 10 级 MQSD，没有 StrucId 到 SubExpiry），以 "20  MQSD-SELECTIONSTRING-SUBLEVEL" 和 "20  MQSD-SELECTIONSTRING-RESOBJSTRING" 结束，二者都是 PIC S9(9) BINARY，而 C 声明 SubLevel 为 MQLONG、ResObjectString 为 MQCHARV。9.3 的页面文字相同。C 的顺序是 StrucId、Version、Options、ObjectName（48）、AlternateUserId（12）、AlternateSecurityId（40）、SubExpiry、ObjectString、SubName、SubUserData（MQCHARV）、SubCorrelId（24）、PubPriority、PubAccountingToken（32）、PubApplIdentityData（32）、SelectionString、SubLevel、ResObjectString。
  - MQGMO q096710_：Reserved2 是 PIC S9(9) BINARY，初值却写作 '¬'。Signal1 在 z/OS 上是 POINTER，所以 z/OS 上其后的偏移取决于 p。
  - MQGMO 的版本：字段详情 q096715_ 说 MatchOptions 到 Reserved1 "ignored if Version is less than MQGMO_VERSION_2"，ReturnedLength 低于 3，Reserved2 和 MsgHandle 低于 4；MsgToken 为 "an MQGMO of version 3 or later must be supplied to the call."
- **Encoding（MQMD q097395_）：** "This specifies the numeric encoding of numeric data in the message"，不是 MQMD 本身的编码。
  - MQENC_NATIVE："The encoding is the default for the programming language and machine on which the application is running." "Applications that put messages usually specify MQENC_NATIVE." "Applications that retrieve messages must compare this field against the value MQENC_NATIVE"。
  - MQPUT 和 MQPUT1 时为输入，MQGET 时为输出，带 MQGMO_CONVERT 的 MQGET 时为输入/输出。q097390_："Data in MQMD must be in the character set and encoding of the local queue manager"。
  - 该字段是 32 位整数，分为子字段：整数位 28-31（MQENC_INTEGER_MASK 15），十进制位 24-27（240），浮点位 20-23（3840），保留位 0-19（q103950_、q091390_）。取值由每类各一个常量相加得到（q103990_）。
  - MQENC_INTEGER_NORMAL（1）："The least significant byte in the number has the highest address of any of the bytes in the number; the most significant byte has the lowest address"。MQENC_INTEGER_REVERSED（2）：同上，"with the bytes arranged in reverse order"（q103960_）。没有提到整数的大小。
  - 十进制 NORMAL 16、REVERSED 32；浮点 IEEE_NORMAL 256、IEEE_REVERSED 512、S390 768、TNS 1024（q091390_）。机器体系结构（q104010_）：IBM i、PowerPC 和 System/390 为 normal，Intel x86 为 reversed。
- **各平台的 MQENC_NATIVE（q091390_，"Table 1. Values of constants by platform"；拆分为各部分按 q103990_）：**

| MQENC_NATIVE，平台名按 q091390_ | 十进制 | 十六进制 | 整数部分 | 十进制部分 | 浮点部分 |
| --- | --- | --- | --- | --- | --- |
| IBM i | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Linux | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| Linux on SPARC | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Linux on x86 | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| AIX and Linux | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Windows | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| Micro Focus COBOL on Windows | 17 | X'00000011' | NORMAL | NORMAL | UNDEFINED |
| z/OS | 785 | X'00000311' | NORMAL | NORMAL | S390 |

- **Micro Focus COBOL 与二进制项：**
  - 17 = MQENC_INTEGER_NORMAL + MQENC_DECIMAL_NORMAL：Windows 上的 Micro Focus COBOL，消息数据中的二进制整数最高有效字节在前，与 Windows 的 546 不同。
  - Linux 没有 Micro Focus 的行。"Preparing COBOL programs in Linux"（q028500_，develop）用 `cob64 -xvP amqsput.cbl -L... -lmqmcb` 编译 Micro Focus，没有字节序选项；IBM COBOL 用 `-q"BINARY(BE)" -q"FLOAT(BE)" -q"UTF16(BE)"`，没有任何解释。Windows 页面（q028680_）用 `cobol amq0put0 LITLINK`，CICS 用 `/LITLINK /NOTRUNC`。
  - 没有页面说明 MQI 期望 COBOL 程序传来的 MQMD、MQPMO、MQGMO 等结构中的二进制字段采用哪种字节序。
- **查过但没有结果：** Linux 或 AIX 上 Micro Focus COBOL 的 MQENC_NATIVE 值（q091390_、q028500_、q023730_、q023750_、q097395_）；关于 COBOL BINARY、COMP-5 或字节序的句子（q023750_、q023730_、q028680_、q028500_）；完整的 MQSD COBOL 声明（9.4.x 和 9.3 的 q100010_）。未读：MQSD（q100015_）和 MQPMO（q098655_）的字段详情。
- **结构中整数字段的字节序（台账 T0150，2026-12-23）：** 没有页面说明 MQI 以什么字节序从 COBOL 程序取这些字段。模式 "ibm-mq" 按程序在该处声明的项读取每个字段（BINARY 高位字节在前，COMP-5 按机器的字节序，依方言的规则），再把各页 C 声明中的本机 MQLONG 交给 C 客户端，因此 MQI 得到的是程序所持有的值。该处没有声明同样大小的二进制项的字段会被拒绝（[communication.md](communication.md#ibm-mq-the-mode-ibm-mq)）。

<a id="ibm-mq-client-ccsid"></a>
## IBM MQ：C 客户端的 CCSID

没有找到说明 C 客户端对 MQCCSI_Q_MGR（0）放入哪个 CCSID 的页面，因此模式 "ibm-mq" 拒绝带这个值的 MQPUT 或 MQPUT1，以及带 MQGMO_CONVERT 的 MQGET（[communication.md](communication.md#ibm-mq-the-mode-ibm-mq)）。

- `reference/ibm-mq`：MQMD 的摘录（q097390_）只给出初始值 MQCCSI_Q_MGR（0）；CodedCharSetId 的字段详情（q097395_）未摘录。
- `https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=variables-mqccsid`，2026-12-23：curl 得到 HTTP 403，www.ibm.com/docs 的所有页面都如此。
- Wayback Machine 对该 URL 的 availability API，2026-12-23：没有快照。

<a id="ibm-mq-mock-pages"></a>
## IBM MQ：模式 "mock" 所依据的页面

IBM MQ 9.4 的三本手册已作为完整 PDF 存入 `reference/ibm-mq`（账本 T0345，2026-12-24）。除"未能确定"所列各点外，它们确定了 mock 需模仿的 12 个调用中队列管理器的行为。

- **读取方式：** `public.dhe.ibm.com/software/integration/wmq/docs/V9.4/PDFs/` 对 curl 返回 HTTP 200 并列出各手册；下载了 `mq94.refdev.pdf`、`mq94.develop.pdf` 和 `mq94.reference.pdf`（Last-Modified 2026-11-11）。`www.ibm.com/docs` 对 curl 仍返回 403；用 WebFetch 读取了主题页（q097395_、q096715_、q098655_、q101830_、q101870_、q101880_、q101890_、q101840_、q101900_、q101740_、q101760_、q101800_、q101750_、q101690_、q101700_、q102970_、q103130_ 至 q103300_、q026790_、q026800_、q026860_、q026865_、q026870_、q103830_），用于找到主题 ID 并核对 PDF 的文字相同。
- **条款：** 手册带有 IBM 的版权声明，未授权再分发正文（只授权示例程序，refdev p. 2158）。与这里所有手册一样，文件不进 Git；仓库只有 README 的行和 SHA256SUMS 的行。
- **主题 ID 与页码，`mq94.refdev.pdf`：** 常量 MQGMO_* p. 65、MQOO_* p. 101、MQPMO_* p. 106、MQCC_* p. 31、MQCO_* p. 50、MQMO_* p. 98、MQRC_* p. 120、MQIA_* p. 68、MQCA_* p. 19；MQGMO（q096710_/q096715_）pp. 320-356；MQMD（q097390_/q097395_）pp. 376-421；MQPMO（q098650_/q098655_）pp. 459-469；MQBACK（q101690_）p. 603；MQBEGIN（q101700_）p. 606；MQCLOSE（q101740_）p. 624；MQCMIT（q101750_）p. 631；MQCONN（q101760_）p. 635；MQDISC（q101800_）p. 658；MQGET（q101830_）p. 666；MQINQ（q101840_）p. 678；MQOPEN（q101870_）p. 704；MQPUT（q101880_）p. 721；MQPUT1（q101890_）p. 734；MQSET（q101900_）p. 744；队列管理器属性（q101960_）p. 768，MaxPriority 和 MaxUncommittedMsgs p. 794-795；队列属性（q102970_）p. 808，CurrentQDepth（q103130_）p. 817，MaxQDepth（q103290_）和 MsgDeliverySequence（q103300_）p. 827；返回码 p. 846；MQI 选项的校验规则（q103830_）pp. 847-849。
- **`mq94.develop.pdf`：** "Committing and backing out units of work"（q026790_）p. 919：在工作单元中取出的消息 "remains on the queue until the program commits"，因此回退后它留在原位置。
- **`mq94.reference.pdf`：** API 原因码从 p. 1135 起；2008（p. 1140）和 2022（p. 1147）说 MQINQ 按空间填入尽可能多的属性；2093-2096（p. 1178）指出各上下文选项所需的打开选项。

**没有任何页面确定的点（2026-12-24 在三本 PDF 和主题页中检索）：**

- 没有进行中的工作单元时的 MQCMIT 或 MQBACK：q101750_ 和 q101690_ 没有说返回什么；原因码 2012（reference p. 1142）也没有说。
- 生成的 MsgId 和 CorrelId 在 "AMQ" 与队列管理器名之后的字节："a product-specific implementation of a unique string"，含 "a value derived from the system clock"（refdev pp. 409-411）。只规定了唯一性。
- 多个错误同时成立时的检查顺序："the particular error reported depends on the implementation"（refdev p. 846）。
- MQBEGIN 取决于环境：MQI 客户端中为 2012，没有外部资源管理器时为 2121（警告）（q101700_，reference p. 1142）。
- 队列管理器从环境取得的上下文字段（UserIdentifier、AccountingToken、PutApplType、PutApplName；refdev pp. 413-419）：页面给出各平台的来源，而不是 mock 能知道的值。

<a id="mfunit-failed-test-cases"></a>
## Micro Focus：MFUnit 失败的测试用例的报告

**2026-12-22 再次查找，没有结果**（台账 T0027）：`mfurun` 的文本报告和 JUnit 报告如何表示失败的测试用例，以及 `MFU-FAIL-RETURN-CODE` 的值。结论在 [mfunit.md](mfunit.md#查找过的资料)。

- docs.rocketsoftware.com 对每个页面 URL 都返回同一个查看器外壳。它的搜索（`POST /api/khub/clustered-search`）和主题内容（`GET /api/khub/maps/<map>/topics/<topic>/content`）返回正文。
- “Fail message”：Visual COBOL 和 Enterprise Developer 7.0 至 12.0 英文版和日文版的 “Example - text file results”（GUID-F0EE10E3）。Enterprise Developer 12.0 for Visual Studio 的页面列出四个测试用例，三个通过、一个出错，出错的下面有 `Fail message count : 000000000`；没有失败的。
- “Completed / Failed”：没有 MFUnit 页面，只有 Rocket 其他产品的页面。
- “MFU-FAIL-RETURN-CODE”：7.0 至 12.0 的 “Test Output Examples”（GUID-82AD0B05），使用它但没有给出值。
- “\"Overall Result\" Failed”：又是 GUID-F0EE10E3，以及日文版 Visual COBOL 7.0 至 9.0 和 Enterprise Developer 7.0 至 9.0 for Visual Studio 的 “例 - MFUnit テストの実行”（Jenkins）。该页显示的是 `mfurun` 的控制台而不是报告：`Completed test case : MFUTASCI - Failed`、`Generating junit xml : TEST-MFUTASCI.xml`（夹具和测试用例同名，所以看不出文件按哪个命名）以及带 `Overall Result : Failed` 的汇总。没有下载：它解决不了任何未决点。
- 元数据（`MFU-MD-`）：“Examples of using Metadata”（GUID-15EA3CE8）和 “Using Dynamic Metadata”（GUID-2C988499），日文版已在 `reference/` 中。它们给出字段名和作用，但没有给出 PICTURE，所以 `mfunit.cpy` 仍然无法声明它们。

<a id="ibm-mq-developers-licence"></a>
## IBM MQ：IBM MQ Advanced for Developers 的许可

2026-12-22 为 [communication.md](communication.md#ibm-mq-against-a-real-queue-manager) 检查（台账 T0116，T0130 扩大检索）：免费的开发者版能否在 EC2 构建机上的容器里运行，用于自动测试？其客户端能否在那里使用？

不明确。计划所用的一切由一份许可 L-HYGL-6STWD6 涵盖，但它是否允许在构建机上做自动测试尚无定论。许可允许多名开发者共用的服务器，用于内部开发和单元测试，IBM 的云策略也列出了 EC2。它禁止再分发、为第三方托管和逆向工程。所固定的 9.4.5.1 不收集使用数据，也不需要许可工具。不明确的是：自动测试是否算“unit testing”；找到的唯一一位 IBM 员工的回答（线索，不是证据）说，超出单元测试的测试流水线应当购买许可。

计划所用之物及其许可：

| 对象 | 版本 | 许可 |
| --- | --- | --- |
| 镜像 `icr.io/ibm-messaging/mq` | 9.4.5.1-r1 | L-HYGL-6STWD6，IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024 |
| C 可再分发客户端 | 9.4.5.1 | L-HYGL-6STWD6（其 `Developer` 一组） |
| 从镜像复制的 `com.ibm.mq.allclient.jar` | 9.4.5.1 | L-HYGL-6STWD6（镜像只带 `Developer` 一组） |
| （不使用）Maven Central 的 `com.ibm.mq.allclient` | 9.4.5.1 | L-ASCR-N5A7RX：IBM MQ 9.4 - 02/2025；用于生产时适用 IPLA，用于评估或测试时适用评估许可 i125-5543-06（90 天）和 IPLA |
| （不使用）C 客户端、allclient | 10.0.1.0 | L-GWLM-M6WVZU（开发者版，10.0）；L-MKDD-7KHY2Q（付费版，10.0） |

### 开发者许可

L-HYGL-6STWD6 允许共用服务器上的内部开发和单元测试；它没有使用数据条款，该条款只在 10.0 的许可里。

- License Information 适用 International License Agreement for Non-Warranted Programs Z125-3301-14（i125-5589-06），通过 `https://www14.software.ibm.com/cgi-bin/weblap/lap.pl?la_formnum=Z125-3301-14&li_formnum=<许可>` 阅读。副本在 `reference/ibm/mq-licences/`。
  - L-HYGL-6STWD6，“IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024 (5724-H72)”，所固定镜像的许可（ibm-messaging/mq-container 的 README，9.4.5 分支）。2026-12-22 取得的页面 SHA-256 为 b6f637a144a75a60bcef38c7bd80bd5f451afcae53cccd1c72395b3768763014。
  - L-GWLM-M6WVZU，“IBM MQ Advanced for Developers (Non-Warranted) 10.0 (5724-H72)”（mq-container 的 README，master 分支；SHA-256 36f1c8a161aad8c231744f41181999eba2e855ee7aec9653ae1210f8144a8a1c）。
- 两者的“Developer Limitation”相同：“Licensee can only use the Program as part of Licensee's internal development and unit testing on a developer machine. A developer machine is a physical or virtual desktop environment, running a primary operating system and the Program, both of which are accessible and used by no more than one specified developer.”
- 两者都追加：“DEVELOPER LIMITATION Notwithstanding any contrary terms in the Agreement, the Program may be installed for use on servers that allow the participation of multiple developers.”L-HYGL-6STWD6 还有：“the Program may be installed on multiple machines to run Native High Availability queue managers as part of Licensee's internal development and unit testing.”
- 两者都把“IBM MQ Client 9.4”（10.0 为“IBM MQ Client 10.0”）列为“Components Not Used for Establishing Required Entitlements”。
- 两者都没有计量单位（没有 PVU、VPC 或 Virtual Server 一节）：不计算任何数量。
- 只有 L-GWLM-M6WVZU（10.0）有“Deployment and Usage Data”：程序可能把指标发送给 IBM，其中包括“cloud provider, location, enterprise IP address”；“The Deployment and Usage Data feature is enabled by default”；关闭方法见 http://ibm.biz/mq-usage-metrics 。L-HYGL-6STWD6 没有这一节（weblap 页面和 9.4.5.1 C 客户端的 `lap/licenses/Developer/LI_en`，`grep -c "Usage Data"` = 0）。T0116 误把该条款写成两者共有。
- L-HYGL-6STWD6 的日文、中文、德文、法文本（9.4.5.1 C 客户端的 `LI_ja`、`LI_zh`、`LI_de`、`LI_fr`）把“unit testing”译为ユニット・テスト、单元测试、Komponententests 和 test d'unité，“servers that allow the participation of multiple developers”也照字面翻译。它们同样没有定义“unit testing”。
- mq-container 的 README 在 9.4.0 和 9.4.1 分支写的是 L-CLXQ-ADXTK3（“IBM MQ Advanced for Developers (Non-Warranted) 9.4”），在 9.4.2 到 9.4.5 分支写的是 L-HYGL-6STWD6（2026-12-22 阅读）。所以 9.4 的镜像并不都适用 L-HYGL-6STWD6：9.4 文档页面提到的 `9.4.0.30-r1` 出自 9.4.0 这条线。
- 多名开发者服务器的条款早于 9.4：L-APIG-BYHCL7（“... 9.2 - 07/2021”）、L-APIG-CAUEQC（“... 9.3”）和 L-CLXQ-ADXTK3 都有“participation of multiple developers”（weblap，2026-12-22）。
- Z125-3301-14 第 1 部分：
  - 1.a：“IBM software policies (such as backup, temporary use and IBM approved cloud environment) available at http://www.ibm.com/softwarepolicies apply to Licensee's use of Programs.”
  - “Licensee may not rent or lease a Program or provide commercial IT, hosting or timesharing services to any third party”；许可以“not reverse assembling, reverse compiling, translating, or reverse engineering the Program”为条件。
- ibm-messaging/mq-container 的 README（master）：“The IBM MQ Advanced for Developers license does not permit further distribution and the terms restrict usage to a developer machine”；Dockerfile 和脚本采用 Apache License 2.0。IBM MQ 9.4.x 的页面“IBM MQ Advanced for Developers container image”（SSFKSJ_9.4.0/container/developers-container-image.html）说法相同，列出 `icr.io/ibm-messaging/mq:9.4.0.30-r1` 和 `9.4.5.1-r1`，并说明该镜像不受支持。
  - “restrict usage to a developer machine”只是概括。License Information 另外允许多名开发者的服务器，而被许可方同意的是 License Information。
- IBM MQ 9.4.x“IBM MQ license information”（SSFKSJ_9.4.0/overview/q126140_.html）：“IBM MQ Advanced for Developers is available as a free download for development purposes”；“Attention: The IBM MQ license defines what is considered as development purposes.”“Support for development, test and staging environments may be obtained through purchasing IBM MQ for Non-Production Environment or IBM MQ Advanced for Non-Production Environment entitlement.”

### 使用数据

所固定的 9.4.5.1 没有 Deployment and Usage Data 收集；它从 IBM MQ 10.0.1 才开始，而且即使在那里，IBM MQ 本身也不发送任何东西。

- IBM MQ 10.0.x“IBM MQ Deployment and Usage Data collection”（ibm.biz/mq-usage-metrics 的目标，SSYHRD_10.0.0/overview/deployment_usage_data.html）：其 Multiplatforms、z/OS 和 Appliance 各页都带“MQ 10.0.1 Oct 2026”标记。
- “Deployment and usage data collection on Multiplatforms”（SSYHRD_10.0.0/overview/DistributedMetrics.html，标记“MQ 10.0.1 Oct 2026”）：
  - “By default, IBM MQ on Multiplatforms collects product deployment and usage data.”
  - “Data is collected by the IBM License Metric Tool (ILMT).”；数据“stored within the IBM MQ data path”，位于 `usage/installations/<installation_name>`；“IBM MQ itself never transmits this data to any remote systems”；没有 ILMT 时这些文件“would not normally leave the local environment”。
  - 用 `setmqinst -u DISABLED -n <installation_name>` 或 `-p <installation_path>` 关闭；`dspmqinst` 显示设置。
- IBM MQ 10.0.x 的 setmqinst（SSYHRD_10.0.0/refadmin/q083570_.html）：“-u DISABLED | ENABLED”，“Enable or disable the collection of usage metrics for this installation.”，标记“MQ 10.0.1 Oct 2026”。
- IBM MQ 9.4.x 的 setmqinst（SSFKSJ_9.4.0/refadmin/q083570_.html）：参数 -d、-i、-x、-n、-p、-l、-e；没有 -u，也没有使用数据。
- IBM MQ 9.4.x 没有相关页面：SSFKSJ_9.4.0/overview/DistributedMetrics.html 返回 404，`ibm-mq/9.4.x?topic=mq-deployment-usage-data-collection` 只给出索引。
- 镜像 9.4.5.1-r1（amd64 清单 sha256:a0f12c395731015e73a773e724001c43e987f07b1b58e20ffccc5be02bdafd52；层 sha256:4aadc448e5ec695e79e89a7ec7df1086b47bb89c56e8ef8c44705df337da3380 只列出文件，未运行）除 `Developer` 一组外不带其他许可。
- mq-container（9.4.5 和 master 分支：README、`docs/usage.md`、`docs/developer-config.md`、直到 10.0.1.0 的 CHANGELOG）没有提到使用数据或 `setmqinst -u`。

### Java 客户端

jar `com.ibm.mq.allclient.jar` 9.4.5.1 及其所需的 jar 就在开发者镜像里，可以在 L-HYGL-6STWD6 下从那里取得；Maven Central 上的副本适用另一许可，不使用。

- 镜像 9.4.5.1-r1（上述层）：`opt/mqm/java/lib/com.ibm.mq.allclient.jar`（8 490 137 字节，2026-05-09），还有 `com.ibm.mq.jakarta.client.jar`；`opt/mqm/lap/licenses/` 只有 `Developer/`（L-HYGL-6STWD6）。mq-container 的 Dockerfile（9.4.5 分支，`Dockerfile-server`）以 `genmqpkg_incjava=1` 和 `genmqpkg_incjre=1` 构建。
- IBM MQ 9.4.x“IBM MQ classes for JMS/Jakarta Messaging relocatable JAR files”（SSFKSJ_9.4.0/develop/q134770_.html）：“Within an enterprise, the following files can be moved to systems that need to run IBM MQ classes for JMS or IBM MQ classes for Jakarta Messaging:”，其中包括 `com.ibm.mq.allclient.jar`。
  - 该页列出 13 个文件。与 allclient jar 一起必需的是：“The Bouncy Castle security provider and CMS support JAR files are required.”（自 9.4.0 起为 `bcpkix-jdk18on.jar`、`bcprov-jdk18on.jar`、`bcutil-jdk18on.jar`）和“The org.json.jar file is required.”（用于 JSON 格式的 CCDT）。`jms.jar`“contains the JMS 1.1 and JMS 2.0 interfaces”；不用 JMS 时是否需要它，该页没有说。`fscontext.jar` 和 `providerutil.jar`“are required if your application performs JNDI lookups using a file system context”，测试不这样做。2026-12-22 通过网页抓取阅读。
  - 它们都在镜像的 `opt/mqm/java/lib/` 中（见上述层的清单），所以 Java 测试一起复制 `com.ibm.mq.allclient.jar`、三个 Bouncy Castle jar、`org.json.jar` 和 `jms.jar`。
  - 它们的许可同样是 L-HYGL-6STWD6。镜像的 `opt/mqm/lap/licenses/Developer/notices`（“NOTICES AND INFORMATION”，“IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024”；文件的 SHA-256 为 ff0b76057cbc6fe08aa10558e07e13c7217d59c5876effa20ead28c50b275e4f）列出 Bouncy Castle（`bcprov-jdk18on`、`bcpkix-jdk18on`、`bcutil-jdk18on`）、`javax.jms-api` 和 `jakarta.jms-api`，并说“the third party code identified below is subject to the terms and conditions of the IBM license agreement for the Program and not the license terms that may be contained in the notices below”。其中没有提到 `org.json`。
  - 镜像的 `opt/mqm/lap/licenses/Developer/non_ibm_license`（SHA-256 862f84946d8fa6f910dc46dc7b6ff5110f1618822f96ef1463d66070ef492794）即不受 IBM 协议约束的“Separately Licensed Code”，只列出 GPL 和 OFL 的部分（crmsh、DRBD、Pacemaker、Semeru Open Edition、IBM Plex 字体，以及容器和 Liberty 的部分），不含上述任何 jar。
- IBM MQ 9.4.x q126140_：客户端组件是“unlimited installs”，“will not be counted against your purchased IBM MQ entitlement”，且“The IBM MQ Clients ... are licensed under the IBM MQ Client license terms in the IBM MQ product license”（另见 .NET 客户端的 SSFKSJ_9.4.0/overview/q133770_.html）。
- Maven Central 上的 `com.ibm.mq.allclient`（“IBM MQ classes for JMS and Java”；10.0.1.0 的 jar，`Implementation-Version: 10.0.1.0 - p1001-L260922`，不含许可文件）。POM 写的是“IBM International Program License Agreement”：9.4.5.1 为 L-ASCR-N5A7RX，10.0.1.0 为 L-MKDD-7KHY2Q（POM 中的 csol/terms URL 是脚本页面，通过 weblap 阅读）。在 L-ASCR-N5A7RX 中，适用哪份协议由用途决定：
  - 开头：“If Licensee is obtaining the Program for purposes of productive use (other than evaluation, testing, trial "try or buy," or demonstration)”时，被许可方接受 IPLA；“If Licensee is obtaining the Program for the purpose of evaluation, testing, trial "try or buy," or demonstration (collectively, an "Evaluation")”时，被许可方同时接受 Evaluation License 和 IPLA。“The Evaluation License will apply during the term of Licensee's Evaluation.”；此后只有签订“a procurement agreement (e.g., the IBM International Passport Advantage ...)”才适用 IPLA。
  - “IBM MQ 9.4 - 02/2025 (Evaluation)”和“IBM MQ for Non-Production Environment 9.4 - 02/2025 (Evaluation)”：“If Client does not have previously agreed to license terms in effect for the Program, the International License Agreement for Evaluation of Programs (i125-5543-06) applies.”这句话只是指定评估程序的基础协议。“The evaluation period begins on the date that Licensee agrees to the terms of this Agreement and ends after 90 days.”；i125-5543-06：“Licensee will destroy the Program and all copies made of it within ten days of the end of the Evaluation Period.”
  - “IBM MQ 9.4 - 02/2025 (5724-H72)”：同一句话指定，没有约定条款时其基础协议为 IPLA（i125-3301-15）。“IBM MQ Client 9.4”属于“Components Not Used for Establishing Required Entitlements”；“Redistributables may be distributed, in object-code form, only as part of Licensee's value-added application that was developed using the Program”。
  - 因此我们的用途，即没有付费授权的测试，属于 Evaluation：来自 Maven 的 jar 将适用 90 天的评估许可。9.4.5.1 C 客户端的 `Production` 一组是同一文本（`lap/licenses/Production/LI_en`）。
  - IBM MQ 9.4.x“Obtaining the IBM MQ classes for JMS ... separately”（SSFKSJ_9.4.0/develop/q128170_.html）：Fix Central 的自解压 jar 显示同样两份协议。“Java application development using a Maven repository”（SSFKSJ_latest/develop/q133650_.html）没有提许可。
- 页面“IBM MQ Redistributable Components”（IBM MQ 10.0.x，通过网页抓取阅读；上级主题为“IBM MQ license information”，q126140_）把“IBM MQ Clients from IBM Fix Central”和“IBM MQ Java Client components from Maven”（com.ibm.mq.allclient）列为可在 IBM MQ、IBM MQ Advanced、Appliance 及 z/OS 各版本下再分发的组件，条件是“The queue manager to which the application connects must be entitled with one of the above Programs”。IBM MQ Advanced for Developers 不在该列表中，所以配合开发者版队列管理器什么都不能再分发。在我们自己的测试中使用客户端不是再分发。
- C 可再分发客户端，https://public.dhe.ibm.com/ibmdl/export/pub/software/websphere/messaging/mqdev/redist/ （2026-12-22 阅读）。每个压缩包都带两组许可：`lap/licenses/Developer/LI_*` 和 `lap/licenses/Production/LI_*`：
  - `9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz`（2026-05-07，SHA-256 d01fa65721639040755ab155291d1f6327bd429e4f503748abe0f3b3a04fa853）：Developer 是 L-HYGL-6STWD6，即镜像的许可；Production 是 L-ASCR-N5A7RX。其 `java/lib` 只有 `com.ibm.mq.tools.ras.jar`，没有 allclient。
  - `10.0.1.0-IBM-MQC-Redist-LinuxX64.tar.gz`（2026-10-13，SHA-256 f8f467d5e42001cc5cbe780b07d971fd2b0850de321753c4814ceced5248915e）：Developer 是 L-GWLM-M6WVZU；Production 是 L-MKDD-7KHY2Q 及 10.0 的其他版本。它还含 copybook `inc/CMQ*`。
- 两篇 IBM Developer 教程只作线索阅读，都没有写许可：developer.ibm.com/tutorials/mq-develop-mq-jms/（2026-09-24）从 Maven Central 取得 `com.ibm.mq.jakarta.client`；developer.ibm.com/tutorials/mq-connect-app-queue-manager-containers/（2026-06-14）以 `LICENSE=accept` 运行镜像。

### EC2 上的许可工具

不需要许可工具（IBM License Metric Tool、IBM License Service）：开发者许可不计算任何数量。

- IBM 软件策略“Eligible Public Cloud BYOSL Policy”（https://www.ibm.com/software/passportadvantage/eligible-public-cloud-byosl-policy ，2026-12-22 阅读，最后的变更记录为 2024 年 3 月）：
  - 它“allows you to deploy and execute on an Eligible Public Cloud (EPC) any IBM software licensed to you directly or through an authorized IBM reseller under IBM license terms, subject to the use authorizations and restrictions stated in the applicable governing license agreements”；其表格在 Amazon 下列出“EC2 Instances & Dedicated Instances (Inc., AWS Outpost instances)”，许可工具为“Traditional Deployments: IBM License Metric Tool”。
  - “The "Required IBM Licensing Tools" are mandatory only when deploying capacity-based products (i.e., those licensed using Processor Value Unit (PVU) or Virtual Processor Core (VPC) metrics).”
  - Note 1：“In all instances: 1 vCPU = 1 Core = 1 VPC = 70 PVUs”。
  - （http://www.ibm.com/softwarepolicies 重定向到 IBM Terms 的脚本页面，curl 读不到。）
- L-HYGL-6STWD6 没有 PVU 或 VPC 计量（见上）。
- IBM MQ 9.4.x“License annotations when building your own IBM MQ container image”（SSFKSJ_9.4.0/container/ctr_license_annot.html）：“IBM MQ Advanced for Developers (Non-Warranted)”的 productID 为“2f886a3eefbe4ccb89b2adb97c78b9cb”，productMetric 为“FREE”。这些注解由 IBM License Service 在“Kubernetes and Red Hat OpenShift Container Platform environments”中读取；计划只用普通 Docker。

### 密码 secret

镜像从文件 `/run/secrets/mqAppPassword` 读取 `app` 的密码（`admin` 的从 `/run/secrets/mqAdminPassword`）。

- mq-container，9.4.5 分支（提交 e5623790f0e6658267ef8a715ad844f35544a4aa），Apache License 2.0：
  - `docs/pluggable-connauth.md`：“`mqAppPassword` and `mqAdminPassword` secrets passed to the container are mounted under /run/secrets directory.”
  - `internal/simpleauth/simpleauth.go` 第 39 行：`const MQ_APP_USER_SECRET_PATH = "/run/secrets/mqAppPassword"`（文件的 SHA-256 为 47dc75af5acba1b5714a04aad48707a2a8ce88d5689c4cb4d7272b0ac8c80dd3）；`authservice/mqsimpleauth/src/simpleauth.h` 第 23 行：`#define MQ_APP_SECRET_FILE_DEFAULT "/run/secrets/mqAppPassword"`。
  - master（10.0.1.0）路径相同，并在该文件存在时记录 `MQ_APP_PASSWORD` 被忽略。
- 所以普通 Docker 不需要 Swarm：把一个文件以只读方式挂到该路径即可（`-v <文件>:/run/secrets/mqAppPassword:ro`）。

### 镜像及其配置

- icr.io，2026-12-22 用匿名令牌读取标签列表：最新的开发者镜像是 `9.4.5.1-r1`，索引摘要 `sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986`。虽然已有 10.0 的客户端（mq-container master 有 10.0.1.0 的变更记录），但还没有 10.0 的镜像。
- 镜像的开发者配置（mq-container，9.4.5 分支，`docs/developer-config.md` 和 `docs/usage.md`）：
  - `LICENSE=accept` 或 `view`；不设置时容器输出用法说明后停止。`MQ_QMGR_NAME` 指定队列管理器名。
  - 端口：1414 为监听器，9443 为 Web 控制台（`MQ_ENABLE_EMBEDDED_WEB_SERVER=false` 关闭它），9157 为 `MQ_ENABLE_METRICS=true` 时的指标。这些是队列管理器的 Prometheus 指标，不是使用数据。
  - 除非 `MQ_DEV=false`，会创建：队列 DEV.QUEUE.1 到 3、DEV.DEAD.LETTER.QUEUE，主题 DEV.BASE.TOPIC，通道 DEV.ADMIN.SVRCONN 和 DEV.APP.SVRCONN。
  - 从 9.4.0 起，`admin` 和 `app` 的密码只能来自 secret `mqAdminPassword` 和 `mqAppPassword`；`MQ_ADMIN_PASSWORD` 和 `MQ_APP_PASSWORD` 已弃用。示例用的是 Podman secret 和 Docker Swarm。
  - `/etc/mqm` 中的 MQSC 文件在创建队列管理器时执行；MQ 命令用 `docker exec` 执行，例如 `dspmq`。

### 不明确的

- 自动测试是否算“unit testing”。许可（五种语言）、IBM MQ license information、README 和文档页面都没有定义这个词。
  - Issue ibm-messaging/mq-container#484（2021-12-02，仍未关闭）正是就 Jenkins 工作机问这个问题。唯一的回答（2022-04-12）来自 IBM 员工 callumpjackson：GitHub 显示他在 mq-container 中没有角色，但他向 ibm-messaging/mq-helm 的提交带有地址 callumj@uk.ibm.com。他说该情形下的“test pipeline”“is not limited to "unit testing", and therefore should be licensed”，并应为 IBM License Service 设置许可注解。提问者随后问“How do you define unit testing?”，没有得到回答。当时开发者许可中已有多名开发者服务器的条款（L-APIG-BYHCL7，07/2021）。它只是线索，不是证据，且指向不利于自动测试的方向。
  - 我们的理解：这些测试在 Cobaltite 开发过程中检查其自身代码，由其开发者在共用的服务器上运行，不用于生产，也不为第三方服务。这属于“internal development”；是否也算“unit testing”只有 IBM 能说。IBM 为“development, test and staging environments”出售“IBM MQ Advanced for Non-Production Environment”。
  - 网络检索：`IBM MQ Advanced for Developers license terms "development" container icr.io/ibm-messaging/mq unit test`；`"MQ Advanced for Developers" license "unit testing" CI pipeline automated test allowed`；`"MQ Advanced for Developers" ライセンス ユニット・テスト 開発者のマシン CI`；`"IBM MQ Advanced for Developers" "unit testing" "multiple developers" servers license clarification shared test server`。找到 issue #484、9.0 到 9.4 的 IBM MQ license information、一个经销商页面、第三方许可博客（不是证据）和传单“WebSphere MQ Advanced for Developers”（public.dhe.ibm.com，MQ_Advanced_Developer_flyer_V3.pdf：“free to download for development & testing purposes on your desktop”；旧资料，且它声明不改变许可）。

### 没有找到的

- 无论请求哪种语言（表单的 `language=`、`lang=`），weblap 都给出英文文本；译文改从 C 客户端取得。
- 通过 `https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=containers-mq-advanced-developers-container-image` 访问容器镜像页面只得到文档索引；带 SSFKSJ_9.4.0 的 URL 得到了该页面。www.ibm.com/docs 的页面对 curl 返回错误页面；它们通过网页抓取阅读。
- IBM Community 的帖子“mq license agreement”（2024-04）讲的是 `mqlicense -accept`，与这些问题无关。
- 镜像的 `notices` 和 `non_ibm_license` 中都没有 `org.json.jar` 的条目（检索了 `org.json`、`json-java`、`JSON in Java`；其中与 JSON 有关的条目属于 RapidJSON 等其他部分）。没有任何文件为它指定单独的许可，所以它作为程序的一部分随 L-HYGL-6STWD6 提供。（2026-12-22；文件取自镜像的层 sha256:4aadc448…，以流式读取，未运行。）
- q134770_ 对 curl 返回 403，Wayback Machine 中也没有；2026-12-22 通过网页抓取阅读。
- `reference/` 原先没有 IBM MQ 的手册或许可；许可文本现在在 `reference/ibm/mq-licences/`（README 和 SHA256SUMS 的登记待做）。

<a id="procobol-multibyte-columns"></a>

## Pro*COBOL：多字节字符与列、IRECLEN 和 ORECLEN

2026-12-22 为 [input.md](input.md#procobol-ireclen) 查证（台账 T0139）。没有任何 Oracle 页面说明 Pro\*COBOL 对输入行的列（12 至 72、73 至 80）和 IRECLEN 按字节还是按字符计数，也没有页面提到制表符。Oracle 凡是为 Pro\*COBOL 的行指明单位的地方，单位都是字节。从 11.1 起指南不支持 Unicode 源代码；对其他多字节字符集它没有说什么，但 README 中修正的 bug 表明 Pro\*COBOL 在这些字符集下使用（基于 shift 的字符集、半角假名）。

- **各页的内容。**
  - 从 11.1 起：“Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code.”（Programmer's Guide 11.1，B28428-03，4-30，“Unicode Support for Pro*COBOL”；11.2 至 23 相同；26，4.10，GUID-E8EED541；日文 26：「Pro*COBOLでは、Unicodeで記述されたソース・コードをサポートしていません」）。8.0.5 至 10.2 没有。
  - Pro\*COBOL 1.7.3/1.6.9 修正的 bug 265143：“Pro*Cobol did string continuation based on columns instead of bytes, which caused problems for COBOL compilers that limit the line length to 72 *bytes* not columns.”（8.0.5 所附 Pro\*COBOL 1.8.27 的 README；10.1 的日文 README，B56292-13，相同）。这说的是生成的行：此后按字节切分。
  - Pro\*COBOL 1.8.27 与 8.0.5 修正的 bug 606918（10.1 的日文 README 中也有）：“In a multi-byte environment, the line break could have occurred between bytes of a multi-byte character, causing compile time errors.” 它让换行不落在一个字符内部，没有给出修正后的单位。
  - Pro\*COBOL 8.0.3 修正的 bug 495491：“Source lines longer than IRECLEN usually resulted in spurious errors.”；8.0.4 修正的 bug 547565：“Pro*COBOL would hang when IRECLEN was exceeded.”（Pro\*COBOL 8.0.5 的 README）。它们没有说修正后更长的行怎样处理。
  - 8.1.6 修正的 bug 706465（10.1 的日文 README）：用选项 EOL_PADDING=FALSE 可接受第 72 列之后的代码，此时 IRECLEN 必须大于这些行的长度。没有给出单位。
  - 11.1 的日文 README（E05740-04，`reference/oracle/pro-cobol-11.1-readme-ja/`）修正的 bug：652497（8.1.5），Pro\*COBOL 对基于 shift 的多字节字符集的应用生成错误代码；616759（8.1.5），名称中使用字母数字以外的多字节字符时产生虚假错误；750712（8.1.5），对含多字节字符的程序生成无效代码；1885390（9.2.0），SQL 中含日文半角假名且比最大字面量长时，Pro\*COBOL 为保存该 SQL 的填充项生成的长度不对。没有一条给出列的单位。
  - IRECLEN 和 ORECLEN：各版都是“Specifies the record length of the input file”/“of the output file”，没有单位（26，GUID-251BA944 与 GUID-0CB1B401；日文「入力ファイルのレコード長を指定します」）。“The IRECLEN and ORECLEN parameters do not have maximum values”（Administrator's Reference for Linux and UNIX 19，第 6 章，“Value of IRECLEN and ORECLEN parameters”）。
  - 编码区“can be overridden by your compiler's rules”，并且“The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler.”（26，GUID-776F3ADD 与 GUID-B054DAC4）。
- **其他产品，Pro\*C/C++ 9.2（A97269）的 COMP_CHARSET：**“It is intended for use by developers working in a multibyte client-side environment (for example, when NLS_LANG is set to a multibyte character set)”；“in the second byte of a double-byte character”的反斜杠会被转义；“The need for this feature is common when developing in a Shift-JIS environment”；“This option has no effect when NLS_LANG is set to a single-byte character set.” 该选项涉及的是生成的 C 代码。Oracle 的预编译器把源代码当作 NLS_LANG 字符集的字节来读，这是由此推断的，不是该页的原话。Pro\*COBOL 没有这样的页面。
- **查过但没有结果。**
  - Programmer's Guide 8.0.5、8.1.5、8.1.6、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26（`reference/oracle/` 中的 PDF），11.1 至 26 的日文 HTML，10.1 与 10.2 的日文 PDF：IRECLEN、ORECLEN、multibyte、multi-byte、NLS、NCHAR、PIC N、DBCS、column、character set、tab。多字节相关的页面讲的是宿主变量（NLS_LOCAL、PIC N 与 PIC G、空格填充），不是行。
  - Pro\*COBOL Supplement 1.8（A42524-1）与 Programmer's Guide to the Oracle Precompilers 1.8（A42525-1）：同上；1.8 指南中 CHAR 和 VARCHAR2 的宽度“in bytes, not characters”，指的是数据库列。
  - Release Notes 12.1 至 23，Getting Started for Windows 8.1.6 至 10.2（含 10.1 日文版）：只有示例批处理文件中的 `ireclen=132`。
  - Globalization Support Guide 19 的“Programming with Unicode”（https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html）与 `reference/oracle/dl-nls/`：没有关于预编译器源代码的内容。
  - 2026-12-22 的英文与日文网页搜索（Pro\*COBOL IRECLEN multibyte；全角 72桁 バイト；IRECLEN 漢字 シフトJIS）：只有上面这些页面，以及其他厂商的编译器手册。
  - Pro\*C/C++ 19 指南 PDF（https://docs.oracle.com/en/database/oracle/oracle-database/19/lnpcc/pro-c-c-programmers-guide.pdf）及其 globalization 页面：空响应与 404。
  - docs.oracle.com 上 10.1、10.2、11.2 的英文 README（`readmes.112/e41331`、`readmes.102/b14227`、`readmes.101/b12813`）：404；Wayback Machine 也没有。
- **页面在哪里。** 1.8.27 与 8.0.5 的 README 读自 Brookhaven 的 Oracle 8.0.5 文档镜像（https://www.sdcc.bnl.gov/phobos/Detectors/Computing/Orant/doc/relnote.805/w27.htm 与 w28.htm）；10.1 的日文 README 读自 https://docs.oracle.com/cd/E16338_01/readmes.112/b56292/procobol101_readme.htm 与 https://docs.oracle.com/cd/F25597_01/document/products/oracle10g/101/generic/B13723-07/ch09.htm；Pro\*C/C++ 9.2 读自 https://docs.oracle.com/cd/B10500_01/appdev.920/a97269/pc_10opt.htm；UNIX 参考读自 https://docs.oracle.com/en/database/oracle/oracle-database/19/unxar/using-oracle-precompilers-and-oracle-call-interface.html。
- **对 Cobaltite 的意义。**
  - 以 UTF-8 读入、含有 ASCII 以外字符的源代码，不论列怎样，都在 11.1 至 26 支持的范围之外。在那里按 UTF-8 字节计数没有任何页面依据。
  - Shift_JIS、EUC 或其他多字节字符集（`--encoding`）的源代码没有任何页面拒绝，README 表明这些字符集在使用中（652497、1885390）。Oracle 为 Pro\*COBOL 的行指明的单位是字节（265143），按推断 Pro\*C 把源代码当作 NLS_LANG 字符集的字节来读，指南把行的格式交给编译器。对输入的列和 IRECLEN 来说，这是间接的：没有页面直接这样说。
  - 制表符：各版都没有页面提到。

<a id="procobol-areas-tabs-host-whenever"></a>

## Pro*COBOL：块中的区边界、制表符、COPY 与宿主变量名、WHENEVER DO PERFORM

2026-12-22 查证（台账 T0189，在 T0194 中实施）。在 EXEC SQL 块中，A 区只关系到 EXEC 关键字从哪里开始（PCB-00403）。注释行和 SQL 注释不受第 7 列之后任何区边界的影响。Pro\*COBOL 不解析 COPY。DO PERFORM 的目标不存在时由 COBOL 编译器报告（COBCH0348）。没有哪一页说明制表符怎样计列。Cobaltite 的做法见 [input.md](input.md#procobol-block-area-ends)。

- **找到的。**
  - Pro\*COBOL 26：GUID-776F3ADD、GUID-EA15DD4C、GUID-11119814、GUID-0499C071、GUID-1F3428EE、GUID-3B5CE55B、GUID-97E271FE、GUID-CA276F71 和 GUID-0B66770E（`reference/oracle/pro-cobol-26-programmers-guide-ja/`）。
  - Pro\*COBOL 19c E96466-02：2-9/2-10、2-12、2-17 至 2-19、4-18、8-14 至 8-17、14-6。
  - Database Error Messages 9.2 A96525-01，pp. 43-9 和 43-19，以及 11.2 E17766-03，p. 108-15：PCB-00223、PCB-00224 和 PCB-00403。8.0.5 和 10.2 也有。
  - Visual COBOL/ED Messages 12.0，COBCH0348（ovb1742952362934，经 docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/ 取得）。
  - SE 4.0 SP2 classic/emsynt.htm 和 utcsin.htm；Object COBOL Developer Suite 4.2 cyadir.htm（CHANGE-MESSAGE）。
  - Visual COBOL 12.0 for VS cpe1742952510998（CP）。
- **查过但无结果。**
  - Programmer's Guide 8.0.5、8.1.5、9.2、10.2、11.1、11.2、12.1、12.2、18、19、21、23、26（`reference/oracle/` 中 PDF 的文本）：tab、tab stop、2.2.4 以外的 area A/B、PCB-；没有关于制表符或区边界上多字节字符的内容。
  - Database Error Messages 12.1、12.2、18、19、21：没有 PCB 一章（PCB-00403 零命中）。
  - docs.oracle.com/en/error-help/db/pcb-00403/、pcb-00224、pcb-00223：404。ora-01403 返回 200，所以只是没有 PCB 代码。
  - Visual COBOL 12.0 for VS 的 COBSQL 页面（`reference/micro-focus/visual-cobol-12.0-en/` 中的 13 页）：没有制表符规则。
  - MF 消息列表：没有 0348 的严重级别。
  - 2026-12-22 的网络搜索："Pro*COBOL precompiler tab character source line column" 只找到 HP/Compaq COBOL 的制表位、Actian Ingres ESQL、Sun f77 的 tab 格式和 MF 的第 73 到 80 列。"Pro*COBOL PCB-S-00224 ambiguously referenced variable COPY copybook" 只找到 IBM 的页面。"Pro*COBOL プリコンパイル タブ 全角 コメント EXEC SQL 桁 エラー" 只找到已有的 Oracle 指南。
- **生成的代码如何指称宿主变量（2026-12-22 补充）。** Pro\*COBOL 以 `CALL "SQLADR" USING <item> IN <group> ...` 传递宿主变量，用它解析到的声明所在的组来限定。
  - Bug 634854（8.0.4/8.0.5 修正；11.1 日文 README，E05740-04，`reference/oracle/pro-cobol-11.1-readme-ja/procobol_readme.htm`；10.1 日文 README，ch09.htm）：MODE=ANSI 且声明节从 `01 EMP-REC-VARS. 10 EMP-REC.` 之下开始时，修正后为 `EMP-NAME-LEN IN EMP-NAME`，不含声明节之外的组。
  - Bug 693570（同上 README）：`01 EMP-REC` 中有 FILLER 组时生成 `TEST-NUMBER IN EMP-NUMBER IN EMP-REC`，导致编译错误。
  - Bug 631374（8.0.5 的 README，`reference/oracle/pro-cobol-1.8-8.0.5-readme/w28.htm`；11.1 日文 README）：`01 EMPNAME. 49 EMPNAME-LEN` 曾生成 `EMPNAME-LEN`，修正为 `EMPNAME-LEN IN EMPNAME`。
  - 编译器一侧："The complete set of qualifiers for a data-name must not be the same as any partial set of qualifiers for another data-name"（Object COBOL 4.1 LR 2.6.5.1，lrclan.htm；Enterprise Developer 2.1，HRLHLHCLANU045F001；Net Express 5.1 WP1 lhclan.htm）。
  - 推断，没有明文：01 级宿主变量生成时不带限定；COPY 副本文件中的组不进入限定链（GUID-0499C071）。
  - 查过但无结果：Programmer's Guide 8.0.5 至 26（生成代码中的 SQLADR、"generated code"、SQ0001、SQLCTX、qualif、IN/OF；只有 26 的 5.8.1.1 中 SQ0001 FILLER 字面量和 WHENEVER STOP 的说明）；Pro\*COBOL Supplement 1.8 ch1.htm（SQL 一侧的 `:GROUP.ITEM` 须完全限定，8.0.5 起删去）；Getting Started for Windows 10.1 和 10.2；Database Error Messages 9.2 和 11.2（PCB-00223/00224 不涉及 COBOL 作用域）；2026-12-22 网络搜索 "CALL "SQLADR" USING" "IN" Pro*COBOL generated code（只有 Oracle 指南 A58232 ch04、A96109 及其镜像）。Oracle support 需要登录，未尝试。

<a id="euc-halfwidth-kana-columns"></a>

## Micro Focus 与 Pro\*COBOL：列中的 EUC 半角片假名

2026-12-22 查证（账本 T0154）。Micro Focus 按字节计算源代码行的列：其手册说，Shift-JIS 半角片假名在 EUC 中变成两个字节，会使源代码移位，从而无法编译。Pro\*COBOL 方面，Oracle 没有页面给出输入行的单位：在那里按 `--encoding` 的字节计数是用户 2026-12-22 的决定，依据是 T0139 的间接证据（见[上文](#procobol-multibyte-columns)）。两者都按字节计数时，EUC 半角片假名算两列，两种计数不再把一个字符放进不同的区域。建议：取消 T0123 的拒绝，按字节计数。

- **Micro Focus：页面原文。**
  - FLAGEUC，消息 1092："Source code contains SHIFT-JIS Katakana characters which will not compile on the target machine due to codes expanding to two bytes and moving source code." 消息 1090："Alphanumeric literals contain 8-bit Shift-JIS Hankaku Katakana characters which will expand into 16-bit codes on EUC."（Visual COBOL 8.0 for Eclipse on Windows，`HRCDRHCDIRCH`；Visual COBOL 8.0 与 11.0 日文版同一页面 ID：「これらの文字は、2 バイトに拡張されてソース コードが変更されるため、ターゲット マシン上でコンパイルされません」）。Messages Reference 12.0：COBCH1090、COBCH1091、COBCH1092（`nlk1742953220937`、`rmb1742953221009`、`oan1742953221084`；只有标题）。
  - 可变格式："this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters"（Enterprise Developer 2.1，`HRLHLHINTR01U999`；Visual COBOL 11.0 日文版同一 ID：「1 バイト文字では最長 250 文字まで、2 バイト文字では最長 125 文字まで」；Object COBOL 4.1 `lrintr.htm`；Server Express 5.1 日文版 `lhintr.htm`）。上限是 250 字节。
  - 自由格式：UTF-8 源代码行的最大长度为源代码的 256 字节（Visual COBOL 11.0 日文版，`HRLHLHINTR01U008`）。
  - 术语表：列是 "A character position within a print line"，字符位置是 "the amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY"（Object COBOL 4.1 `lrglos.htm`；Visual COBOL 11.0 日文版 `HRLHLHGLOS01`，列位置与文字位置）。术语表说的是打印行；同一单位也适用于源代码行的列，这是推断。
  - 混合字面量：程序员须保证 DBCS 代码的两个字节不被拆开（Visual COBOL 11.0 日文版 `HRLHLHDBCS01S015`：「プログラマーは DBCS コードの 2 つのバイトが分割されないようにする責任がある」）。
  - EUC 半角片假名是"混合双字节字符"，不能用于 ALPHABET IS（Visual COBOL 11.0 日文版 `HRLHLHEDBC0I`）。
  - Object COBOL 4.1 Programmer's Guide 第 7 章（`prnals.htm`）：工具中的编辑与光标移动 "are by byte and not by character"，编辑器中 "You cannot split DBCS characters across margin boundaries"。
- **Pro\*COBOL。** Bug 1885390（9.2.0 修正），11.1（E05740-04）与 10.1 的日文 README：「SQL文に日本語半角かな文字を使用する場合に、SQLの長さが最大のリテラルより長いと、そのSQL文を保持する充填文字についてPro*COBOLで正しい長さが生成されませんでした」。说的是生成的 FILLER 的长度（以字节计），不是输入列。其余见 [Pro\*COBOL：列中的多字节字符](#procobol-multibyte-columns)。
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

<a id="characters-across-the-end-of-an-area"></a>

## 列中跨过区末尾的字符、字节数未知的字符和 UTF-16

2026-12-22 查证（工作台账 T0169）。没有手册说明跨过固定格式或可变格式某个区末尾的字符由编译器归入哪个区，也没有手册说明 UTF-16 中的列是什么。所以有这种行的程序不执行（[input.md](input.md#源程序的编码)）。

- **Micro Focus：没有说明** 跨过 6|7、7|8 或 72|73 的字符、那里字节数未知的字符，以及 UTF-16 源程序的列。手册说明的只有：
  - DBCS 字符是两个字节、两个字符位置：“250 single-byte or 125 double-byte characters”（Server Express 4.0 SP2 `lhintr.htm`；Visual COBOL 11.0 Variable Format `ErOIdWdzdhiEX9h8JCbgXw`）；“All Double Byte Character Set (DBCS) symbols are two bytes (two characters) long”（COBCH1008，`kqb1742953214043`）。
  - “It is the programmer's responsibility to ensure that the two halves of a DBCS code do not get separated”，针对数据和字面量（Server Express 4.0 SP2 `lhdbcs01.htm`、`lhedbc01.htm`；Enterprise Developer 2.1 `HRLHLHDBCS01S011`、`HRLHLHDBCS01S015`；Visual COBOL 和 Enterprise Developer 3.0 到 11.0 日文版 `HRLHLHDBCS01S015`）。
  - DBCS 字面量和 N 字面量“cannot be continued across lines”（Enterprise Developer 2.1 `HRLHLHDBCS01S013`、`HRLHLHDBCS01S012`；Server Express 4.0 SP2 `lhdbcs01.htm`）。
  - COBCH0570（`qfg1742953180060`）：“You do not have sufficient space in area B for SO/SI characters to be inserted for the DBCS items”：B 区按字节计到第 72 列；对跨过它的字符没有说明。
  - COBCH1001（`soh1742953213426`）：编译器无法解释的第 7 列字符当作空格。这讲的是整个字符，不是半个，不据此接受跨区的字符。
  - 只涉及编辑器：“You cannot split DBCS characters across margin boundaries”（Object COBOL 4.1 和 Server Express 2.0 `prnals.htm`；Server Express 4.0 SP2 日文版 `classic/prnals.htm`）。
  - `SOURCE-ENCODING` 可取 `UTF16`（`GUID-8D8BB85B`，Visual COBOL 3.0 到 11.0），对列没有说明。对 Unicode 源程序行唯一的度量是自由格式的“256 bytes of source when represented in UTF8 encoding”（Visual COBOL 11.0 和 12.0 Free Format，`XXEVosWDQ2d60fSqs5d3mw`、`qEqyn_rdUHZxTI1S~ofKyA`）。
- **IBM：DBCS 字符串不得延续到下一行**，这包括一行程序文本结束的第 72 列；没有页面说明编译器如何处理在那里被分开的字符（Enterprise COBOL 6.4 Language Reference，SC27-8713-03）：
  - 第 12 页：“Words formed with DBCS characters cannot be continued across lines.”
  - 第 48 页：“The embedding of DBCS characters in a comment line must be done on a line-by-line basis. Words containing those characters cannot be continued to a following line.”
  - 第 58 页：DBCS 用户定义字、DBCS 字面量和含 DBCS 字符的字面量不能续行。
  - 第 117 页：“When a comment-entry that is contained on multiple lines uses DBCS characters, shift-out and shift-in characters must be paired on a line.”
  - Programming Guide 6.4 和 4.2：只讲数据的分割（“Avoid operations that might split a multibyte character”），对源程序的列没有说明。
- **GnuCOBOL 实测**（cobc 3.2，MSYS2 版，`-std=default`、`mf` 和 `ibm`，EUC-JP，テ = X'A5C6'）：
  - `DISPLAY 'C'` 之后 X'A5' 在第 72 列、X'C6' 在第 73 列：“'?' is not defined”，不编译。
  - 同样位置在字面量中、引号在其后：“continuation character expected”。
  - 同样位置在下一行续写的字面量中：编译通过，字面量只保留 X'A5'（输出在 `YZ` 之前为 `a5 59 5a`）；Shift_JIS 中 あ = X'82A0' 在第 72 和 73 列时同样，保留 X'82'（2026-12-22 实测，台账 T0177）。
  - X'A5' 在第 6 列、X'C6' 在第 7 列：“invalid indicator '?' at column 7”。
  - 同一字符在注释行（第 7 列为 `*`）的第 72 和 73 列：编译并执行。
  - 可变格式（`-fformat=variable`）：三个 EUC 半角片假名（六个字节）加 `*` 构成注释行；Shift_JIS 中（三个字节）该行是程序文本。
- **字节数未知。** 从源程序解码出、却无法再得知其字节的字符：表示不是字符的字节的 U+FFFD，EUC-JP 中 JIS X 0212 的字符（三个字节；encoding_rs 能解码，从不编码），或由长度不同的字节序列表示的字符。列按字节计数时，其后文本所在的区就无法得知。
- **查过但没有结果**（2026-12-22；第一轮，以及工作台账 T0169 中更广的一轮）：
  - 本地 `reference/micro-focus/` 全部 43927 个 `.html` 和 9193 个 `.htm` 页面：DBCS、double-byte、multi-byte 或 UTF 靠近 column 72、73、7、8、margin R 或 area B；split、straddle、cross 与 column 或 margin；日文 2 バイト、DBCS、全角、日本語 靠近 72 桁、7 桁目、カラム、列、領域 B。只有上面的编辑器说明和行长度。
  - Server Express 4.0 SP2（`https://www.amc.rocketsoftware.co.jp/manuals/SE40SP2/` 的本地副本）：英文 `lhintr.htm`、`lhdbcs01.htm`、`lhedbc01.htm`、`lhglos01.htm`；日文 `classic/`（895 页，由 CP932 转换）：`atdbcs.htm`、`atedbc.htm`、`prnals.htm`、`emsynt.htm`（消息 0004、0570、0717、0718、1001、1008、1048）、`cyadir.htm`（DBCS、DBCSSOSI、DBCHECK、NCHAR、SOURCEFORMAT）。没有关于被分开的字符的内容。
  - Visual COBOL 10.0 到 12.0 和 Enterprise Developer 12.0 英文版：源程序格式页面（`VRvo1vP6nBgcvQF_SDO65A`、`hDrIghe8eoQbbYdkD352SA`、`Z51KXvriH2AzFlWb1sNDDg`、`D6XoYVyaifhU7kvFj5Ke4Q`、`Ktk3TfS4OK2hff5Kl6M0Iw`、`ErOIdWdzdhiEX9h8JCbgXw`、`XXEVosWDQ2d60fSqs5d3mw`）、续行（`T7mCy8tjreKqZeLecgKgUg`）、术语表、UTF-8 字面量（`embiVkXp2eYHNBn35gOp7w`）。
  - Enterprise Developer 2.1 英文版的 16 个 `HRLHLHDBCS01*` 页面；Visual COBOL 和 Enterprise Developer 3.0 到 11.0 日文版：`HRLHLHDBCS01*`、`GUID-8D8BB85B`、`GUID-12D27CD2`、含 7 桁 或 72 列 的指令页面（`HRCDRHCDIR0X`、`HRCDRHCDIR2S`、`HRCDRHCDIR9J`）、`HRLHLHINTR01U904`；Visual COBOL 11.0 日文版中同时含 DBCS 和 分割 的页面。
  - Visual COBOL 和 Enterprise Developer 12.0 的消息（`https://docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<id>.html`）：全部 1939 个 COBCH 标题和其他标题中的 split、column、half、encoding、UTF；取得了 COBCH0004、0010、0570、0706、0717、0797、1001、1008 和 1048。没有一条讲被列分开的字符。COBCH0570、1001 和 1008 保存在 `reference/micro-focus/t0169/`。
  - Wayback Machine 上的 Net Express 4.0 `atdbcs.htm`（`https://web.archive.org/web/20041119164413id_/http://supportline.microfocus.com:80/documentation/books/nx40/atdbcs.htm`）：与 `lhdbcs01.htm` 相同。microfocus.com 上 Net Express 3.1 的 `atdbcs.htm` 和 `atedbc.htm`：404。
  - Visual COBOL 9.0 “Specifying character encoding”（`GUID-B456C3FA`）：microfocus.com 为 444，Wayback Machine 和 amc 为 404。
  - 网络搜索：“Visual COBOL SOURCE-ENCODING directive UTF16 source fixed format columns”、“Micro Focus COBOL DBCS character column 72 split fixed format source”、“docs.rocketsoftware.com Visual COBOL 12.0 SOURCE-ENCODING UTF16”：只有上面的页面和一个社区帖子。
  - IBM 6.4 Language Reference 中 DBCS 与 column 72、split、across、Area B：只有上面的规则；Programming Guide 6.4 和 4.2。
- **对 Cobaltite 的意义。** `ProgramArea::problems`（crates/cobaltite-cobol）记下这样的行；`run`、`ir`、`compile` 和 `java` 不执行它们，其他命令给出警告。
  - 每个方言的消息只引用该方言的依据：MF 是上面这些页面的沉默（HRLHLHDBCS01S015、`lhdbcs01.htm`、COBCH0570），IBM 是 SC27-8713-03 第 12、48、58 和 117 页，只有 GC 引用 cobc 的实测（GnuCOBOL 只是 GC 的依据）。
  - Cobaltite 按自己的约定计列时（全角字符两列：ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO），上面的页面讲的是 DBCS 代码的字节，并不适用；拒绝依据的是这个约定。MF、IBM 和 GC 也按 UTF-8 的字节计数（[utf8-source-columns](#utf8-source-columns)）。
  - 不拒绝：Micro Focus 第 1 列为 `*` 的整行注释（GUID-66D06BD6）；注释行的第 72 列；跨过第 72 列的 U+3000（两边都是空白），前提是那里没有未结束的字面量（该行没有留下未闭合的字面量，也不是续行）；其后只有空白、且无论有几个字节都在最后一个区结束前结束的字节数未知的字符。
  - 在 FIXED 的 EXEC SQL 块中，只给出 Pro\*COBOL 自己的拒绝消息（oracle.rs）。
  - 测试：`characters_across_the_end_of_an_area`、`characters_across_in_copybooks_and_warnings`、`pro_cobol_refuses_a_character_across_an_area_once`、`characters_of_unknown_bytes_in_the_areas`、`fixed_format_in_utf_16`（apps/cobaltite-cli/tests/input.rs）。

<a id="utf8-source-columns"></a>

## MF、IBM 和 GC 中 UTF-8 源程序的列

2026-12-22 调查（台账 T0172），在 T0175 中实现。源程序为 UTF-8 时，MF、IBM 和 GC 按 UTF-8 的字节计算固定格式和可变格式的列，既不按字符，也不按显示宽度。字节跨过 6|7、7|8 或 72|73 的 UTF-8 字符因此被分开，就像 DBCS 代码可能被分开一样，会被拒绝（[input.md](input.md#源程序的编码)）。

- **Micro Focus：间接**（◐）。没有页面给出 UTF-8 源程序中固定格式列的单位。凡是给出源程序行单位的页面都给的是字节，其中一处明确针对 UTF-8。加上术语表，这与 Shift_JIS 和 EUC 采用字节时的证据等级相同（[euc-halfwidth-kana-columns](#euc-halfwidth-kana-columns)）。
  - 英文 Visual COBOL 11.0（`XXEVosWDQ2d60fSqs5d3mw`）和 12.0（`qEqyn_rdUHZxTI1S~ofKyA`）的 Free Format：“There is no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 256 bytes of source when represented in UTF8 encoding.” 日文的 Visual COBOL 和 Enterprise Developer 3.0 到 11.0 的 `HRLHLHINTR01U008`，本地 18 份副本都相同。
  - Server Express 4.0 SP2（`lhintr.htm`）和 Enterprise Developer 2.1（`HRLHLHINTR01U008`）：“250 single-byte or 125 double-byte characters”，没有关于 UTF-8 的句子。3.0 之前没有记载 UTF-8 源程序（SE 4.0 SP2、SE 5.1、NX 5.1 WS1 中 UTF-8 只出现在 XML 示例和 `lhares01.htm` 中）。
  - Variable Format（Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`，12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`）：“250 single-byte or 125 double-byte characters”。
  - Visual COBOL 12.0 术语表（`UlZubuEfG3a7MzmmzMWEYg`）：“column: A character position within a print line or a screen line”；“character position: The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY”。
  - Fixed Format（`_TBm1Hdg69jDh9cV7lKJOA`）：“up to a maximum of 80 columns”，没有单位。
  - `SOURCE-ENCODING`（Visual COBOL 11.0 日文 `GUID-8D8BB85B`；12.0 英文 `eY4vVVGe4sV0CftO_viVtA`，保存在 `reference/micro-focus/t0172/`）：ANSI、OEM、UTF8、UTF16、UTF16P，字节顺序标记优先；对列没有说明。COBOL for Visual Studio Code（`GUID-07A6E876`，已保存）：“When utf8bom is set, the Compiler will recognise the file encoding as UTF8.”
  - 关于被分开字符最接近的规定是 DBCS 的：程序员要保证 DBCS 代码的两个字节不被分开（`HRLHLHDBCS01S015`）；对被分开的 UTF-8 字节序列没有说明。
- **IBM：对它的 UTF-8 编译器是直接的。**
  - Enterprise COBOL for z/OS 没有 UTF-8 源程序：“ccsid must be an integer that represents a valid CCSID for an EBCDIC code page”（Programming Guide 6.4，SC27-8714-03，CODEPAGE，第 353 页）。
  - COBOL for Linux on x86 1.2 按区域设置的代码页编译：“The code page that is used for compilation is based on the locale setting at compile time”（Programming Guide，SC28-3118-01，第 201 页），表 20 列出代码页 utf-8（第 205 页）。
  - 它的 Language Reference（SC28-3117-01）定义“column: A byte position within a print line or within a reference format line”（术语表，第 648 页），与 Enterprise COBOL 相同（SC27-8713-03，第 809 页）。由多字节字符组成的字不能延续（第 12 页）；含多字节字符的字面量不能延续（第 35 和 48 页）。
  - 仅作背景，是编辑器：IBM LPEX 的 `useSourceColumns` 默认按 Unicode 字符计数，对 DBCS/MBCS 源程序编码按字节计数，“to better emulate the editing of host files”（保存在 `reference/ibm/t0172/`）。
- **GnuCOBOL，实测**（cobc 3.2.0，MSYS2 ucrt64；`-std=default`、`mf` 和 `ibm` 结果相同；除注明外为固定格式；源程序为不带字节顺序标记的 UTF-8）：

| 情况 | 按字符 | 按字节 | cobc 3.2 |
| --- | --- | --- | --- |
| `DISPLAY 'éééééé'`，然后 `'B'` 在第 68 到 70 个字符 | 显示 `B` | `'B'` 在 74 到 76，被忽略 | 只显示 `éééééé` |
| 同上，改为 `'eeeeee'` | 显示 `B` | 显示 `B` | `eeeeeeB` |
| `DISPLAY 'ああ'`，`'B'` 在第 68 到 70 个字符 | 正常 | `'B` 从 72 开始：字面量未闭合 | “continuation character expected” |
| 八个 あ，`'B'` 在第 60 到 62 个字符（Koopa 的第 68 到 70 列，字节 76 到 78） | 显示 `B` | 被忽略 | 不显示 `B` |
| `12345あ`（字节 6 到 8） | 指示符为空格 | 指示符为 X'81' | “invalid indicator at column 7” |
| `12345é`（字节 6 和 7） | 指示符为空格 | 指示符为 X'A9' | “invalid indicator at column 7” |
| `123456é`（字节 7 和 8） | 指示符为 é | 指示符为 X'C3' | “invalid indicator at column 7” |
| 字面量到第 71 列，é 在字节 72 和 73，用 `'YZ'` 延续 | 以 é 结尾 | 以 X'C3' 结尾 | 能编译；输出以 `c3 59 5a` 结尾，单独的首字节 |
| 同上，あ 在字节 72 到 74 | 以 あ 结尾 | 以 X'E3' 结尾 | 能编译；输出以 `e3 59 5a` 结尾 |
| `*` 注释行，é 跨过 72 | 注释 | 注释 | 能编译 |
| `-fformat=variable`，六个 é，`'B'` 在第 246 到 248 个字符 | 显示 `B` | 超过 250，被忽略 | 只显示 `éééééé` |

- **决定**（PM，2026-12-22）：MF、IBM 和 GC 按 UTF-8 的字节计数；在 6|7、7|8 或 72|73 被分开的字符被拒绝，GC 也一样，尽管 cobc 在 72|73 保留单独的字节：Cobaltite 不执行残缺的字节。MF 保持 ◐。Pro\*COBOL 从 11.1 起继续拒绝 UTF-8 中任何非 ASCII 字符。
- **查过但没有结果**（2026-12-22）：
  - 本地 `reference/micro-focus/`：日文 Visual COBOL 11.0 中所有含 UTF-8 和 桁、カラム、列位置、文字位置、72、ソース行 或 ソース プログラム 的页面：只有字面量、指令、SQL、`HRCDRHCDIR0X`（第 72 列的 $SET，没有单位）和 `GUID-03D75585`（UTF-8 字面量）。英文 Visual COBOL 11.0 和 12.0 中的“right margin”、`SOURCE-ENCODING`、“UTF-8 source”：只有上面的页面。Enterprise Developer 2.1 到 3.0、Visual COBOL 2.0、3.0 和 5.0 的本地副本（部分镜像）中没有 `SOURCE-ENCODING`。
  - docs.rocketsoftware.com（地图 `kqSEc7PNreRDjTSXypD2pg`，Windows 上的 Visual COBOL 12.0 for Eclipse）：`SOURCE-ENCODING`、`RUNTIME-ENCODING`（`u0hIaEMU1nBpGX6YmomW3A`）、Unicode Support（`dFfHA2nJK4vtE80sl2838g`）、cobutf8（`zUfW~ByOd16aGFjVldmQPg`）、COBOL and character encoding（`nM6RujG6IaVkbN5jmUBHKA`）、UNIX 和 Windows 的 character encoding（`Dj5kZykmzhZniJbLUh9saQ`、`K0LZTqpwRuHNAfI1Ls6iZw`）：都能找到，都没有说到源程序的列。
  - docs-be.rocketsoftware.com 的 `visualcobol_dg4_80_html` 包：UTF-8 Data（`GUID-ED574236`，只讲数据项）；“Specifying character encoding”（`GUID-B456C3FA`）：在 80、90、100 包和 cabs.microfocus.com 上都是 404。
  - microfocus.com/documentation/visual-cobol/ 的 VC22、VC23、VC24、VC30、VC40 `GUID-8D8BB85B`：重定向到 opentext.com 的 404；Wayback Machine 没有快照。
  - 网页搜索 Visual COBOL 的 UTF-8 源程序、固定格式、第 72 列和字节，日文的 固定形式 72 桁 バイト 全角，含双字节字符的编辑器边界，以及 COBOL for Linux on x86 的 UTF-8 列：没有超出上述页面的内容。
  - IBM Enterprise COBOL 6.4 Programming Guide（本地 PDF）：UTF-8 与 source、column、compile，ASCII 与 source、compile，“source ... EBCDIC”：只有 CODEPAGE，第 353 页。ibm.com/docs 的 `SS7FZ2_1.2.0` PDF：curl 得到 403，通过网页抓取读取并保存在 `reference/ibm/`。
- **测试**：`utf8_columns_count_bytes`、`utf8_characters_across_an_area_are_refused`、`pro_cobol_utf8_non_ascii_still_refused_once`（apps/cobaltite-cli/tests/input.rs），`columns_are_bytes_of_utf8_where_the_dialect_counts_bytes`（apps/cobaltite-cli/tests/format.rs），`definitions_after_utf8_characters_are_at_the_name`（apps/cobaltite-lsp/tests/server.rs），`github_30_full_width_characters`（crates/cobaltite-parser/tests/issues.rs），`source_columns_count_bytes_of_utf_8`（crates/cobaltite-cobol）。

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

<a id="tsql"></a>

## T-SQL：COBOL 通过 OpenESQL 调用的存储过程

2026-12-22 为 [T-SQL 解释器](input.md#t-sql-解释器) 调研（台账 T0068）。尚未实现任何东西。OpenESQL 程序只通过存储过程的 `CALL` 或 `EXECSP` 接触 T-SQL，单独调用或作为游标的查询。返回的是输出参数、返回状态、结果集和消息。解释器将执行这些存储过程的主体，并像 PL/SQL 解释器那样，把其中的 SQL 语句交给数据库或答案。它面向 SQL Server 2017、2019、2022 和 2025：这是 Microsoft Learn 上 Transact-SQL 参考所覆盖的版本，也是 Visual COBOL 12.0 的 OpenESQL 测试过的版本。

- **OpenESQL 调用什么**（Visual COBOL 12.0，`reference/micro-focus/visual-cobol-12.0-en/`）：
  - `CALL` 格式 1：`[FOR :host_integer] [:result_hvar =] CALL stored_procedure_name [(parameter, ...)]`。参数是字面量、DECLARE CURSOR（"only with Oracle 8 or later"）或 `[keyword =] :param_hvar [IN | INPUT | INOUT | OUT | OUTPUT]`，INPUT 为 "(default)"。`result_hvar` 是 "A host variable to receive the procedure or function result"（iaq1742951816041）。
  - `CALL` 格式 2，`CALL function_name (parm_list) INTO :result_hvar`，用于 "A *ProCOBOL database function"（iaq1742951816041），不用于 SQL Server。
  - `EXECSP` "is an alternative to the CALL statement and provides backward compatibility with the Rocket Software Embedded SQL Toolkit for Microsoft SQL Server"。参数是字面量或 `[keyword =] :param_hvar [OUT | OUTPUT]`，`WITH RECOMPILE` "Is ignored and has no effect"（gmc1742952483983）。
  - "If a stored procedure returns one or more result sets, you must first declare it using the DECLARE CURSOR statement"，然后 OPEN 和 FETCH。SQLCODE 100 之后，`GET NEXT RESULT SET` "makes the next result set available"，并且 "If additional result sets are not available, GET NEXT RESULT SET returns an SQLCODE of 100 and sets SQLSTATE to 02000"（qez1742952484255）。还有结果集时给 0，这一点只是隐含的：页面和示例都没有明说（yiw1742952217328、qez1742952484255）。DECLARE CURSOR 接受 "A valid stored procedure call which returns a result set"（vrs1742952484075）。
  - 数组："The stored procedure "sees" one call for each "row" of parameters"（yiw1742952217328）。
  - "stored procedure calls are much less portable between data sources than other OpenESQL statements"（yiw1742952217328）。Net Express 3.0（dbesql.htm，7.12，1998）有同样的列表，含 "Return a result"，以及 "Currently OpenESQL supports only a single result set"。
  - "For this release, OpenESQL was tested with: ... SQL Server 2017, 2019, 2022, and 2025"（txg1742951277566）。
  - 用 COBOL 写的 SQL CLR 存储过程（SPDISPLAY、SQLCLRTRANS 以及 yiw1742952217328 下的其他页面）在 SQL Server 内部的 .NET 中运行。它们不是 T-SQL，不在范围内。
- **SQL Server 返回什么**（Microsoft Learn，2026-12-22 取到 `reference/microsoft/sql-server-tsql/`，见其 `sources.tsv`；页面 ID 是 URL 中的页面名）：
  - "SQL Server stored procedures have four mechanisms used to return data"：每个 SELECT 一个结果集、输出参数、游标输出参数，以及 "an integer return code"。"Output parameters and return codes are the last items returned to the client by SQL Server; they are not returned to the application until SQLMoreResults returns SQL_NO_DATA." "any Transact-SQL stored procedure that contains an output cursor parameter cannot be called by ODBC applications"（processing-stored-procedure-results，SQL Server Native Client，moniker 为 2017 和 2019）。
  - RETURN："Stored procedures can return an integer value to a calling procedure or an application"。"If a procedure tries to return a null value (for example, using RETURN @status when @status is NULL), a warning message is generated and a value of 0 is returned"（return-transact-sql）。没有页面给出这个警告带给 OpenESQL 程序的 SQLSTATE 或 SQLCODE，因此解释器拒绝它（见下面的拒绝项）。
  - 消息："PRINT statements cause the SQL statement execution to return SQL_SUCCESS_WITH_INFO, and a subsequent call to SQLGetDiagRec returns a SQLState of 01000. A RAISERROR with a severity of ten or lower behaves the same as PRINT. A RAISERROR with a severity of 11 or higher causes the execute to return SQL_ERROR, and a subsequent call to SQLGetDiagRec returns SQLState 42000."（processing-statements-that-generate-messages，SQL Server Native Client）。结合 OpenESQL 的 SQLSTATE 页面（fne1742952527671），PRINT 即 SQLCODE 1，严重级别 11 以上的 RAISERROR 即 SQLCODE -10000。
  - THROW："When THROW is used to initiate the exception, the severity is always set to 16"；其编号为 50,000 至 2,147,483,647（throw-transact-sql）。带文本的 RAISERROR 引发错误 50000，且 "Severity levels from 20 through 25 are considered fatal. If a fatal severity level is encountered, the client connection is terminated"（raiserror-transact-sql）。
  - TRY...CATCH "catches all execution errors that have a severity higher than 10 that don't close the database connection"，但不捕获同一层级的编译错误和名称解析错误。"Errors trapped by a CATCH block aren't returned to the calling application." ERROR_NUMBER、ERROR_SEVERITY、ERROR_STATE、ERROR_PROCEDURE、ERROR_LINE 和 ERROR_MESSAGE 给出错误（try-catch-transact-sql）。
  - 对数据库执行的语句的错误，驱动给出编号（SQL_DIAG_NATIVE）以及 SQL_DIAG_SS_SEVERITY、SQL_DIAG_SS_MSGSTATE、SQL_DIAG_SS_PROCNAME 和 SQL_DIAG_SS_LINE（SQL Server Native Client 的 sqlgetdiagfield）：这正是 ERROR_* 返回的内容。
  - 对 2022 和 2025 的推断：上面关于输出参数最后返回、PRINT（01000）、RAISERROR（42000）以及诊断字段的页面都是 SQL Server Native Client 的页面，只有 2017 和 2019 的版本标记。没有找到对 2022 和 2025 说明这些规则的页面，而 OpenESQL 也用这两个版本测试过（txg1742951277566）；它们在那里同样成立，是推断。
  - "A local temporary table created in a stored procedure is dropped automatically when the stored procedure is finished. The table can be referenced by any nested stored procedures executed by the stored procedure that created the table. The table can't be referenced by the process that called the stored procedure that created the table."（create-table-transact-sql）。
  - `SELECT @v = ...`："If the SELECT statement returns more than one value, the variable gets the last value that the query returns. If the SELECT statement returns no rows, the variable keeps its current value."（select-local-variable-transact-sql）。
  - EXECUTE："Exceeding the maximum of 32 nesting levels causes the complete calling chain to fail"；"A parameter isn't part of a transaction"；DEFAULT 给出参数的默认值，没有默认值时出错（execute-transact-sql）。
- **版本。**
  - Learn 上 Transact-SQL 参考的页面带有 moniker sql-server-2017、sql-server-ver15（2019）、sql-server-ver16（2022）和 sql-server-ver17（2025），较新的元素有 "Applies to" 行。
  - "To access the online documentation for SQL Server 2005 - 2014, see SQL Server previous versions documentation"，以及 "SQL Server 2014 (12.x) Transact-SQL content is only available offline"（previous-versions-sql-server）。所读页面都没有 SQL Server 2016 的 moniker。
  - 各版本新增的内容，取自该版本的 "What's new" 页面：

| 版本（`kind`） | Learn moniker | 新增的语言元素（按页面所列） |
| --- | --- | --- |
| 2017（`"sqlserver:2017"`） | sql-server-2017 | CONCAT_WS、TRANSLATE、TRIM、STRING_AGG 的 WITHIN GROUP；图表与 MATCH |
| 2019（`"sqlserver:2019"`） | sql-server-ver15 | APPROX_COUNT_DISTINCT；UTF-8 排序规则；标量 UDF 内联（不改变结果） |
| 2022（`"sqlserver:2022"`） | sql-server-ver16 | WINDOW 子句、IS [NOT] DISTINCT FROM、DATE_BUCKET、GENERATE_SERIES、FIRST_VALUE 和 LAST_VALUE 的 IGNORE/RESPECT NULLS、ISJSON、JSON_PATH_EXISTS、JSON_OBJECT、JSON_ARRAY、APPROX_PERCENTILE_CONT 和 _DISC、GREATEST、LEAST、DATETRUNC、LEFT_SHIFT、RIGHT_SHIFT、BIT_COUNT、GET_BIT、SET_BIT；已有函数的新参数：STRING_SPLIT 的 `enable_ordinal`、LTRIM 和 RTRIM 的 characters、TRIM 的 LEADING、TRAILING 和 BOTH |
| 2025（`"sqlserver:2025"`） | sql-server-ver17 | REGEXP_LIKE、_REPLACE、_SUBSTR、_INSTR、_COUNT、_MATCHES、_SPLIT_TO_TABLE；JSON_OBJECTAGG、JSON_ARRAYAGG、json 类型；无长度的 SUBSTRING；DATEADD 的 bigint；UNISTR、PRODUCT、CURRENT_DATE、EDIT_DISTANCE、EDIT_DISTANCE_SIMILARITY、JARO_WINKLER_DISTANCE 和 _SIMILARITY、BASE64_ENCODE 和 _DECODE、`\|\|`；vector 类型与函数 |

2022 的页面把 STRING_SPLIT、LTRIM、RTRIM 和 TRIM 列为新内容，但这些函数更早就有（TRIM 在 2017 一行）。它们的参考页面只把新参数标为 "SQL Server 2022 (16.x) and later"（string-split-transact-sql、ltrim-transact-sql、rtrim-transact-sql、trim-transact-sql，2026-12-22 获取）。版本限制拒绝的是这些参数，而不是函数本身。

- **怎样符合设计**（提议，见 [input.md](input.md#t-sql-解释器)）：
  - 独立的 crate `crates/cobaltite-tsql`，依据 Transact-SQL 参考和 SQL Server 的错误；不是 `cobaltite-plsql` 的一种模式。它共享嵌入式 SQL 的框架：宿主变量、SQLCA、答案。
  - `[database] tsql = "database" | "interpreter" | "mock"`，与 `plsql` 相同：这正是 [通过 ODBC 连接数据库](input.md#通过-odbc-连接数据库) 留待命名的键。`"interpreter"` 需要 `kind = "sqlserver:V"`，V 为 2017、2019、2022、2025 之一；其他 V 或没有 V 时拒绝，并给出列表。
  - 主体从哪里来：程序以 `EXEC SQL` 执行的 `CREATE PROCEDURE`，与 PL/SQL 一样保存在会话中；以及描述文件中列出的 T-SQL 文件（新键 `[database] procedures`）。两者都没有的存储过程，其 `CALL` 在有 `connect` 时交给数据库，没有时拒绝。
  - 主体中的 SQL 语句（SELECT、INSERT、UPDATE、DELETE、MERGE、CREATE TABLE #t、事务）有 `connect` 时交给数据库，没有时交给答案，局部变量作为参数。没有我们自己的 SQL 引擎。
  - 解释器遵守上述页面的规则：返回状态（RETURN NULL 被拒绝，见下文）、输出参数只在最后一个结果集之后、SELECT 的结果集按顺序、PRINT 和 RAISERROR 作为诊断并带有其 SQLSTATE、TRY...CATCH 按严重级别、`SELECT @v` 保留最后一行、临时表在其存储过程结束时删除、32 层。
  - 它还为索引器提供 COBOL 程序之后存储过程的控制流和数据流（优先级 1），有无数据库都可以。
- **固定各结论的测试**（名称由实现任务决定；每个测试注明其页面）：
  - `:RC = CALL P(:A IN, :B OUT)` 把返回状态放入 RC，把输出放入 B（iaq1742951816041、return-transact-sql）。
  - `EXECSP P :A, :B OUT` 效果相同；`WITH RECOMPILE` 不改变任何东西（gmc1742952483983）。
  - `RETURN` NULL 被拒绝，消息写明 return-transact-sql 以及缺少的 SQLSTATE。
  - 在 `DECLARE C CURSOR FOR CALL P` 下，存储过程中有两个 SELECT：FETCH 到 100，`GET NEXT RESULT SET` 给 0（隐含，见上文），然后是 100 和 `02000`（yiw1742952217328、qez1742952484255）。
  - PRINT 和严重级别 10 的 RAISERROR：SQLSTATE 01000，SQLCODE 1；严重级别 16 的 RAISERROR：42000，SQLCODE -10000，错误 50000（processing-statements-that-generate-messages、fne1742952527671、raiserror-transact-sql）。
  - BEGIN TRY 中的错误转到 CATCH 块，带 ERROR_NUMBER 和 ERROR_MESSAGE；不再次引发错误的 CATCH 给程序 SQLCODE 0（try-catch-transact-sql）。
  - 对多行的 `SELECT @v = col` 保留最后一行，对零行保留旧值（select-local-variable-transact-sql）。
  - 存储过程中建立的 `#t` 在其返回后消失，嵌套的存储过程能看到它（create-table-transact-sql）。
  - 第 33 层嵌套的 EXECUTE 失败（execute-transact-sql）。
  - 在 `"sqlserver:2019"` 下使用 2022 的函数、在 `"sqlserver:2022"` 下使用 2025 的函数，均被拒绝；在 `"sqlserver:2019"` 下使用 STRING_SPLIT 的 `enable_ordinal` 也被拒绝，而不带它的 STRING_SPLIT 照常执行（各 what's new 页面、string-split-transact-sql）。
  - `tsql = "interpreter"` 时，`kind = "sqlserver"` 不带版本或 `"sqlserver:2016"` 被拒绝，并给出版本列表（previous-versions-sql-server、txg1742951277566）。
  - 同样的程序以 `tsql = "database"` 对 SQL Server 运行和用解释器运行，得到相同的 SQLCA、宿主变量和结果集。
- **一开始就拒绝的，以及原因：**
  - RETURN NULL：SQL Server 返回 0 并给出警告（return-transact-sql），但没有页面给出这个警告带给程序的 SQLSTATE 或 SQLCODE，也没有说 OpenESQL 是否报告它。
  - 游标输出参数："cannot be called by ODBC applications"（processing-stored-procedure-results）。
  - 以 `DECLARE CURSOR` 调用的存储过程的输出宿主变量：SQL Server 只在最后一个结果集之后才发送它们，而没有 OpenESQL 页面说明何时把它们放进宿主变量（yiw1742952217328 中的 SQL CLR 说明只针对 SQL CLR）。
  - THROW 之后的 SQLSTATE，以及解释器自己引发的错误（除以零、转换）之后的 SQLSTATE：没有页面给出驱动为它们给出的 SQLSTATE。SQLCODE 是 -10000，因为严重级别大于 10，类别既不是 01 也不是 IM（fne1742952527671）。PRINT 和 RAISERROR 的 SQLSTATE 是已知的（见上）。
  - 没有数据库时，解释器自己引发错误之后的 `SQLERRMC` 和 `MFSQLMESSAGETEXT`：文本以驱动放在前面的内容开头，而这只有示例可见。
  - 严重级别 20 至 25 的 RAISERROR：它会关闭连接。
  - 没有数据库时文本的比较和排序，二进制排序规则除外：结果取决于数据库的排序规则，解释器没有自己的排序规则。
  - 表变量、T-SQL 游标（主体中的 DECLARE CURSOR）、没有数据库时的动态 SQL（EXEC 字符串、sp_executesql），以及 SQL CLR 存储过程：留给以后的单元，在此之前拒绝。
  - CALL 格式 2（`INTO`）：Pro\*COBOL 的函数，不是 SQL Server 的（iaq1742951816041）。
- **检索而无结果的。**
  - Visual COBOL 12.0 关于存储过程、CALL、EXECSP、DECLARE CURSOR、GET NEXT RESULT SET、SQLCA 以及 SQLSTATE 和 SQLCODE 值的页面：没有一页说明游标 CALL 的输出参数何时到达宿主变量，也没有说明 CALL 之后 OpenESQL 在 SQLERRD(3) 中放什么。
  - Microsoft Learn：没有找到从 SQL Server 错误编号到 ODBC Driver 17 或 18 for SQL Server 的 SQLSTATE 的对照表。消息的页面是 SQL Server Native Client 的页面（moniker 只有 2017 和 2019），而 Native Client 从 SQL Server 2022 起被移除（"What's new in SQL Server 2022"，Platform）。没有 ODBC Driver for SQL Server 的页面说它给出不同的 SQLSTATE。
  - SQL Server 2014 及更早版本的归档 T-SQL 参考：只能离线获取（previous-versions-sql-server）。由于 Visual COBOL 12.0 没有对这些版本测试，没有下载。
  - 程序：本仓库的语料中没有带 `EXECSP`、`BEGIN TRY` 或 `RAISERROR` 的 OpenESQL 程序（对 `*.cbl`、`*.cob`、`*.sql` 和 `*.toml` 的 `grep`，2026-12-22）。因此程序实际使用哪些元素没有实测。上述范围依据任务说明和页面。

<a id="micro-focus-include-column"></a>

## Micro Focus：++INCLUDE 的列

**2026-12-22 查找。** 语言参考把 `++INCLUDE` 放在第 8 列；指令 `PANVALET` 的页面说在 A 区或 B 区。Cobaltite 采用语句的语法规则即第 8 列，拒绝注释行中或程序文本行首的其他列的 `++INCLUDE`。结论：[compatibility.md](compatibility.md)，`LIBRARIAN` 和 `PANVALET`。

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

**2026-12-22 检索。** 没有页面说明 `COMMAND-LINE-LINKAGE` 交给主程序的命令行在 `CHARSET"EBCDIC"` 下是否转换为 EBCDIC。Cobaltite 在程序开始前拒绝这种情况，`run` 和编译后的程序相同；没有参数时程序照常运行。结论见 [compatibility.md](compatibility.md) 的 `CHARSET"EBCDIC"`。

- COMMAND-LINE-LINKAGE，Visual COBOL 11.0（日文）的 GUID-5C6BEF2F：只有参数（长度和文本），没有提到 EBCDIC 或 CHARSET。
- 可调参数 `command_line_linkage`，Visual COBOL 3.0 至 11.0 和 Enterprise Developer 5.0 至 11.0（日文，都在 `reference/micro-focus/`）的 HRRTRHRTCF05：没有提到 EBCDIC。
- CHARSET，Visual COBOL 11.0 的 HRCDRHCDIR1T：只说接收或返回字母数字数据的库例程在 EBCDIC 下不工作，因为这些数据必须是 ASCII；没有提到命令行。
- Server Express 2.0 的 Programmer's Guide to Writing Programs 8.11（`prnals`）：DISPLAY、ACCEPT 和交给系统的名字会转换；没有提到命令行。
- `ACCEPT … FROM COMMAND-LINE` 在 `CHARSET"EBCDIC"` 下同样被拒绝（它是 `ACCEPT` 的扩展，8.11.2 说对 EBCDIC 数据不支持）。

<a id="variable-format-column-250"></a>

## 可变格式行的结尾；IBM 含多字节字符的字面量

2026-12-22 调查（台账 T0177）。可变格式的程序文本在第 250 列结束，与其他列一样按字节计数（[utf8-source-columns](#utf8-source-columns)）。GnuCOBOL 忽略其后的文本；Micro Focus 只给出上限，所以其后的文本在该方言中被拒绝；IBM 没有可变格式。另外，IBM 不允许续写含多字节字符的字面量。

- **Micro Focus：只有上限。**
  - "The only difference from fixed format is that the B area has no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters"（Enterprise Developer 2.1，`HRLHLHINTR01U999`；Enterprise Developer 2.1 到 11.0 的日文版相同；Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`，12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`）。
  - 没有找到说明编译器如何处理第 250 列之后文本的页面：截断、报错还是继续读取。
- **IBM：没有可变格式。** 其参考格式为固定格式（B 区到第 72 列）或扩展格式（B 区到第 252 列），由 `SRCFORMAT` 选择（COBOL for Linux on x86 1.2，SC28-3117-01，第 45 页）。Cobaltite 的 VARIABLE 是 Micro Focus 的格式；扩展格式不支持，所以在 IBM 方言中第 250 列之后的文本被拒绝。
- **IBM：续写的字面量。** "The following items cannot be continued: Multibyte user-defined words; DBCS literals; Alphanumeric literals containing multibyte characters; National literals containing multibyte characters"，而十六进制表示的字面量可以续写（SC28-3117-01，第 48 页；国家字面量另见第 35 页）。Enterprise COBOL 6.4 对 DBCS 字符说法相同（SC27-8713-03，第 58 页）。
- **Micro Focus：续写的 DBCS 字面量。** N 字面量 "can not be split over two lines"（`HRLHLHDBCS01S012`），DBCS 字面量 "cannot be continued across lines"（`HRLHLHDBCS01S013`；Enterprise Developer 2.1；Visual COBOL 3.0 到 11.0 的日文页面相同：「N 定数を複数行にわたって続けることはできない」、「複数行にわたって DBCS 定数を記述することはできない」）。混合字面量可以续写："A mixed literal cannot be continued across lines. This restriction has been removed"（`HRLHLHDBCS01S015`）。据此拒绝；中间的空白行不结束字面量（IBM："A blank line can be anywhere in a program"，SC28-3117-01，第 51 页）。
- **GnuCOBOL，实测**（cobc 3.2.0，MSYS2 ucrt64；`-fformat=variable`；除注明外源程序为 UTF-8）：

| 情形 | cobc 3.2 |
| --- | --- |
| `DISPLAY 'A'`，`'B'` 在第 248 到 250 列（250 字节的行） | 显示 `AB` |
| 同上，`'B'` 在第 251 到 253 列 | 显示 `A`：被忽略；`-std=mf` 和 `-std=ibm` 相同 |
| `'B'` 在第 249 到 251 列 | "continuation character expected"：字面量在第 250 列未闭合 |
| 第 250 列的 `X` | "'X' cannot be used here"：第 250 列是程序文本 |
| あ 在第 250 到 252 字节 | 对字节 X'E3' 报 "... is not defined"：第一个字节被保留 |
| 字面量到第 249 列，é 在第 250 和 251 字节，以 `'YZ'` 续写 | 编译通过；输出以 `c3 59 5a` 结尾（`-std=mf`、`ibm` 相同） |
| 同上，Shift_JIS 的 あ（X'82A0'） | 编译通过；输出以 `82 59 5a` 结尾 |
| 注释行（第 7 列为 `*`），第 250 列之后有文本 | 编译通过 |

- **决定**：GC 与 cobc 一样忽略第 250 列之后的文本；MF、IBM 和其他方言拒绝非注释行中该处的非空白文本；跨第 250 列的字符对所有方言都拒绝，GC 也拒绝，因为 cobc 会留下残缺的字节。Pro\*COBOL 保留自己的消息（IRECLEN）。在 IBM 方言中，续写含编码中多字节字符的字面量的续行被拒绝。
- **查找无结果**（2026-12-22）：
  - 本地 `reference/micro-focus/`（Enterprise Developer 2.1 到 12.0，Visual COBOL 2.0 到 12.0，英文和日文）："250 single-byte"、「最長 250」：只有 `HRLHLHINTR01U999` 和 `HRLHLHINTR01U008`；"too long"、"exceed"：只有 COBSQL（CSQL-F-046，命令行）、OpenESQL（COBDB0101、COBDB0119）的消息和一个示例程序，都与源程序行无关。
- **测试**：`variable_format_ends_at_column_250`、`ibm_literals_with_multibyte_characters_are_not_continued`、`characters_of_unknown_bytes_in_variable_format`、`utf8_characters_across_an_area_are_refused`（apps/cobaltite-cli/tests/input.rs）。


<a id="cobsql-comp-items"></a>

## Micro Focus COBSQL：Oracle 下的 COMP、COMP-4 和 BINARY 项

**查找于 2026-12-22（台账 T0185）。** 没有哪个页面把二进制项到 COMP-5 的转换写得足以实现：各页面对转换哪些项、哪些节、由哪个程序转换说法不一。但它们都只涉及 USAGE COMP、COMP-4 和 BINARY，所以对 COBSQL 程序的拒绝可以收窄到含这类项的程序。结论：[compatibility.md](compatibility.md#cobsql-comp-items)。

- **已读，本地 `reference/`**（都已存在，没有下载）：
  - MAKESYN，fcx1742952535182（Enterprise Developer 11.0 和 12.0，英文）以及 HRDBRHCSQL09（Visual COBOL 3.0，英文）：有 MAKESYN 时转换 Declare Section 中的 COMP 和 COMP-4；既无 MAKESYN 也无 NOMAKESYN 时 “all variables in Working-Storage defined as COMP or COMP-4” 变成 COMP-5；“Default: None”。
  - KEEPCOMP，vue1742952535100（Enterprise Developer 11.0）和 GUID-180AA399（Visual COBOL 3.0）：“Maintains all COMP variables as COMP when the Oracle Pro*COBOL COMP5=yes directive is specified”；优先于 MAKESYN。
  - Migration and Development，wsr1742952511382（Visual COBOL 12.0）：DECLARE_SECTION=NO 时 “Oracle converts all COMP, BINARY or COMP-4 data items to COMP-5”；DECLARE_SECTION=YES、MODE=ANSI，或 COMP5=NO 加 MAKESYN，把转换限于 Declare Section；在 x86 上 NOMAKESYN 产生的 COMP 宿主变量 “incompatible with the native byte order expected by Oracle”。
  - Oracle Considerations，znh1742952511316（Visual COBOL 12.0）：BINARY 宿主变量按 COMP 处理，“converted to COMP-5 when the Pro*Cobol comp5=yes option is used”。
  - PREPROCESS(cobsql)，qfm1742952511753（Enterprise Developer 12.0）：只有在 END-C 和 ENDP 之间写 `comp5=yes` 的例子；没有说明 COBSQL 传给 Pro\*COBOL 哪个 COMP5 值。
  - Server Express 4.0 SP2 `dbcsql.htm`（及 `classic/dbcsql.htm`）：MAKESYN “Converts all COMP host variables to COMP-5 host variables. If neither MAKESYN nor NOMAKESYN is set (the default), all variables (not just host variables) defined as COMP or COMP-4 are converted to COMP-5”，同一页面却写 “Default: NOMAKESYN”；sqlca.cob、oraca.cob 和 sqlda.cob 含 COMP 项，comp5=yes 时由 MAKESYN 转换 SQLCA；故障排除条目 “COMP/COMP-5 Conflicts” 只说查看厂商文档。
  - Net Express 3.0 至 5.0、Server Express 2.0 和 5.1 的 `dbcsql.htm`：“if MAKESYN is not set, … all variables (not just host variables) are converted from COMP to COMP-5”，没有指明节。
  - Object COBOL 4.1 `fhorac.htm`（Oracle 7）：“If the original source has host variables defined as COMP, the Pro*Cobol option of comp5=no should be used. If comp5=yes is used when host variables are defined as COMP, COBSQL cannot process the program correctly.” 后来的手册说法相反，以后者为准。
  - Pro\*COBOL Getting Started for Windows 10.2（A96113-04，2-2）：COMP-5=yes 转换 “All COMP data items (if they are potential host variables)”；COMP-5=no “ignores COMP-5 host variables”，且 “Precompiled files generally do not run on Intel platforms”；变通办法 `MAKESYN "COMP-5" = "COMP"`。
  - Pro\*COBOL Developer's Guide 26ai（G44201-03），F.1：用 COBSQL 时 “The MAKEYSYN directive is provided automatically”；F.1.2：“MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)”，因此用 `MAKESYN "COMP-5" = "COMP"`。
- **都没有说的：** 转换是否涉及 Linkage、File、Local-Storage Section 以及 Pro\*COBOL 不打开的副本文件；由 COBSQL 还是 Pro\*COBOL 转换；未给出时 COBSQL 传哪个 COMP5 值；Server Express 4.0 SP2 页面上两个默认值哪个成立。没有页面转换 COMP-5、COMP-X 或其他用法。
- **查找无结果：** 在整个 `reference/micro-focus/`（Enterprise Developer 2.1 至 12.0、Net Express 3.0 至 5.1、Object COBOL 4.1、Server Express 2.0）中查 `comp5=yes`：只有上述页面及其副本。`reference/` 已有 Server Express 4.0 SP2 的页面，所以不需要 amc.rocketsoftware.co.jp 镜像。

<a id="mf-dollar-column"></a>

## Micro Focus：指令行中 `$` 的列

**2026-12-22 查找（台账 T0182）。** 找到的所有 Micro Focus 页面都把 `$SET`、`$IF`、`$ELSE`、`$END` 和 `$DISPLAY` 的 `$` 放在固定格式（以及可变格式）的第 7 列、自由格式的第 1 列；没有页面说明编译器如何处理其他位置的 `$`。Cobaltite 对 MF 拒绝这样的行；对 GC 则在固定格式和可变格式中与 cobc 3.2 一样读取。自由格式中缩进的行仍不是指令，这与 Koopa 的测试（其自由格式 `Directives.stage` 中的 `-[ $display ...]`）以及 `EXEC SQL` 块中 PL/SQL 的 `$` 行一致；在这类块之外，所有方言都拒绝它。结论见 [input.md](input.md#micro-focus-的指令)。

- `$SET`：“the $ character must be in column 7”（HHBUCHCOMP08，日文版 Visual COBOL 8.0、11.0 和 Enterprise Developer 2.3）；固定格式下“place the $SET statement in column 7 on the first line of the program”（COBSQL，Visual COBOL 12.0 的 vpw1742952351254）。
- 条件编译：“a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source”（Enterprise Developer 2.1 的 HRLHLHCOMP0J；Visual COBOL 11.0 的 dWJcfTu5q8~Ds0KaT3rEyw；Visual COBOL 12.0 的 AKAY0qIL~GWOgN13Eu~kiQ；Net Express 5.1 WP1 和 Server Express 5.1 WP2 的 `lhcomp0j`；Net Express 3.0 和 Object COBOL 4.1 的 `lrcomp`，后者只有 IF、ELSE 和 END）。
- 自由格式：第 1 列是指示区，`$` 在那里表示“special line (for example, directive, conditional compilation)”（Free Format，Visual COBOL 12.0 的 qEqyn_rdUHZxTI1S~ofKyA）。缩进的 `$` 不在任何列表中。
- 可变格式：各区与固定格式相同（Visual COBOL 12.0 的 OBGYGeKWSP4ZyaeXvNcpBQ）。
- 未提及：Object COBOL 4.1 的 `cyadir`（`$SET` 中的指令“must not exceed column 72”，对 `$` 只字未提）；SOURCETABSTOP（HRCDRHCDIRCE）只展开制表符，因此默认值 8 时，`$` 之前的制表符使它落在第 9 列。
- GnuCOBOL，cobc 3.2 用 `-std=default` 和 `-std=mf` 实测：`$` 在第 8 列或第 12 列、在制表符之后、在自由格式中缩进的 `$SET`、`$IF`/`$ELSE`/`$END` 和 `$DISPLAY` 都被接受并执行（第 12 列的 `$SET CONSTANT` 使 `$IF ... DEFINED` 成立；`$DISPLAY` 输出了其文本）；同一行其他文本之后的 `$DISPLAY` 报“invalid symbol '$'”。
- 在 `EXEC SQL` 块内，无论用哪个预编译器，缩进的 `$` 行都不拒绝：对 Micro Focus，自由格式中第 1 列不是 `*`、`/`、`D` 或 `$` 的行是“normal source line”（qEqyn_rdUHZxTI1S~ofKyA），因此它是交给 SQL 预处理器的语句文本；cobc 3.2 不编译 `EXEC SQL`（语法错误，实测；它还把其中 PL/SQL 的 `$IF` 报为“invalid IF directive”），因此 GnuCOBOL 的预编译器先处理该块。在这类块之外读入 GC 缩进的指令仍未解决（todo.md）。
- 顺带发现：第 1 到 6 列有序号的 `$IF` 没有开启分支，两个分支都被编译；指令前填充到制表位的制表符使行尾又被当作程序正文读取。两者均已修正，测试为 `mf_dollar_column`。

<a id="mf-comp5-value-storage"></a>

## Micro Focus：COMP-5 和 COMP-X 上超出 PICTURE 的 VALUE

**查找于 2026-12-22（台账 T0191、T0192）。** COMP-5 和 COMP-X 上的 VALUE 受存储限制，而不是 PICTURE：`PIC 9(4) COMP-5 VALUE H"8AE9"` 是 35561。COMP、BINARY、COMP-3 和 DISPLAY 保持 PICTURE 的限制。结论：[semantic-rules.md](semantic-rules.md)（`comp-5 = "wraps"`）。

- `reference/micro-focus/enterprise-developer-2.1-en/` 和 `enterprise-developer-11.0-ja/`：HRLHLHCLANU943（存储限制 COMP-5 和 COMP-X，“not affected by the TRUNC, COMP, and ALIGN Compiler directives”；H 值是按机器字节序排列的数）、HRLHLHCLANU014F002（H"nn" 数值字面量）、HRLHLHPDF40R（VALUE 在“the range of values indicated by the PICTURE clause or the USAGE clause”之内，不得截掉非零数字）。
- `visual-cobol-11.0-en/`：x8Z6XLzodKj7q_Fs5M9XZQ（VALUE 子句，同一规则）。oeQ~lmEDunT01ly3h64sHA（另一方言的格式规则）和 tGuHT1MntqOzDg9S7O22DA（Report Section 的 VALUE）只说“PICTURE clause”；NwOth74Esi1T1AIdlMUCvg 是 ACUCOBOL 的 USAGE 页，不是 MF 原生。
- `visual-cobol-11.0-ja/`：HRCDRHCDIR73（TRUNC 只提到 COMP、BINARY 和 COMP-4）和 HRCDRHCDIR20（COMP-5"2"）。
- COMP-X 上 VALUE 超过 9 的个数的示例：`server-express-4.0-sp2/uiadis.htm`（`pic 9(2) comp-x value 126`）、`uisckb.htm`（`pic 99 comp-x value 255`），`object-cobol-4.1/` 中相同。Visual COBOL 和 Enterprise Developer 的目录中没有这样的示例，任何目录中都没有带 H VALUE 的 COMP-5 示例。
- 编译器消息（`vcedmessages-12.0-en/`、VC 3.0–11.0 ja 的 COBCH*.html、SE 4.0 SP2 的错误页）：没有关于 VALUE 超出 PICTURE 的消息。

<a id="mf-dbcs-strictness"></a>

## Micro Focus DBCS"3"：PIC N 的 VALUE、向字母数字项的 MOVE、比较

**2026-12-22 查找（台账 T0190、T0193）。** 在指令 `DBCS` 下，手册禁止以带引号的字面量作为 DBCS 项的 `VALUE`，也禁止 DBCS 项与字母数字项比较，两者仍然拒绝。对于把 DBCS 项移到更长的字母数字项，各页面互相矛盾；只有 `NODBSPACE` 时 DBCS 空格就是两个单字节空格，这时用 x"20" 填充。结论见 [compatibility.md](compatibility.md#micro-focus-的国家字符和-dbcs-数据项)。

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

**2026-12-22 检索（台账 T0209、T0211）。** 除了 HOSTARITHMETIC 的十进制目标、TRUNC 的二进制目标，以及字节以内的 NOTRUNC 二进制项、COMP-X 和 COMP-5，值都是未定义的；其他情况下运行会结束程序（[semantic-rules.md](semantic-rules.md#micro-focus)）。

- `reference/micro-focus/`：Net Express 3.0、3.1、4.0 和 5.1 WrapPack 1，Mainframe Express 2.5 SP1 和 3.0，Enterprise Developer 2.1（英文）和 3.0 到 11.0（日文），Visual COBOL 8.0 和 11.0（日文）以及 11.0（英文）的语言参考中长度溢出的页面都说 “undefined”（yaGIFm~isanvDJYFRzN45g，HRLHLHPDF60TU902；Net Express 3.0 的 lrpdf6 10.1.5.2.1）。
- 截断表（e_tGrNvvqQi1SuyfwFUsHw，HRLHLHCLANU940）：Net Express 3.0 到 4.0、Mainframe Express 2.5 SP1 和 Enterprise Developer 2.1 到 2.3（日文，HRLHLHCLAN01）对 NOTRUNC 的 “ADD 250” 给出 7；Net Express 5.0 起、Mainframe Express 3.0、Enterprise Developer 2.1（英文）和 3.0 到 11.0（日文）以及 Visual COBOL 11.0 给出 “undefined results”。以后来的手册为准。
- TRUNC：HRCDRHCDIR73 和 Server Express 4.0 SP2 的 cyadir：不带参数的 TRUNC 按十进制截断到图形；TRUNC"ANSI" 下没有 ON SIZE ERROR 的算术语句结果不可预测。
- COMP-X 和 COMP-5：gor1gbCfj_mv7KpGDb7mTQ（HRLHLHCLANU943）：受存储限制，9 的个数只在有 ON SIZE ERROR 或 NOT ON SIZE ERROR 时决定长度溢出。
- HOSTARITHMETIC 在 DISPLAY、COMP-3、COMP-6、浮点、`**`、函数和 31 位之外的情况：除了 HRCDRHCDIR8C 和 Server Express 4.0 SP2 的 cyadir 没有别的。
- **没有找到：** 浮点溢出后的值（各版本的语言参考、Object COBOL 4.1 和 Server Express 2.0 的消息、cyadir）；COMP 指令溢出时做什么，只说了 “defined (but nonstandard)”（Object COBOL 4.1 的 cyadir，Visual COBOL 11.0 的 HRCDRHCDIR1Z）。
- 其他方言：Enterprise COBOL 6.4 语言参考 SIZE ERROR phrases（第 296 页）：“truncation rules apply”；RM/COBOL 12 语言参考第 202 页：“The values of resultant identifiers for which a size error condition exists are undefined”；cobc 3.2 `-std=default` 于 2026-12-22 实测（GC-run.toml）。
- 不需要上网：参考文件夹里已有英文的 Visual COBOL 11.0（docs.rocketsoftware.com 的 map OVpiPhSQG8bK1nXYQiBpzg）。

<a id="not-on-size-error-alone"></a>
## 没有 ON SIZE ERROR 的 NOT ON SIZE ERROR（2026-12-22，T0220）

只有 NOT ON SIZE ERROR 时目标是否保持不变因方言而异：ISO1985、IBM 和 GnuCOBOL 保持不变；Micro Focus（`COMP-5` 和 `COMP-X` 目标除外）和 RM/COBOL 与没有短语相同。规则为 `run.not-on-size-error-alone`。IBM 起初被 T0220 理解为截断，见[下文](#not-on-size-error-alone-ibm)。

- ANSI X3.23-1985（FIPS PUB 21-2）6.4.2，VI-68：“If the ON SIZE ERROR phrase is not specified and a size error condition exists ... the values of the affected resultant identifiers are undefined. ... the NOT ON SIZE ERROR phrase, if specified, is ignored.” VI-67：有 ON SIZE ERROR 时 “the values of the affected resultant identifiers remain unchanged”。IV-37 把 “SIZE ERROR or NOT ON SIZE ERROR phrase” 列为条件短语。
- ISO/IEC FCD 1989:2001（COBOL 2002 草案）附录 D.1 第 17 项，第 824 页：“If a SIZE ERROR phrase is not specified and a NOT SIZE ERROR phrase is specified, checking for the size error condition is done. Justification: In the previous COBOL standard, the rules ... were not clear. ... Most implementors interpreted the rules to have size error checking done when NOT SIZE ERROR was specified and SIZE ERROR was not.” 于是 14.8.4 规则 1-2（第 407 页）保持目标不变；规则 3b 跳过 NOT 短语；FLAG-85 g)（第 52 页）标记这样的语句。
- ISO/IEC 1989:20xx CD 1.2（2009，COBOL 2014 草案）14.7.4，第 430-431 页：只有 “specified” 和 “not specified”（EC-SIZE）；规则 3b 和 FLAG-85 NOT SIZE 已删除。这里的方言不需要它。
- NIST NC170A 的 MPY-TEST-F2-23（ANSI 参照 “V1-67 6.4.2”）：只有 NOT ON SIZE ERROR 的 MULTIPLY 999999 BY 999999 GIVING 两位目标，期望目标为 0（之前的值；截断得 01），且不执行该短语。NC106A、NC171A 至 NC173A、NC175A 至 NC177A、NC202A、NC253A 相同：用 “no-phrase” 时这十个失败。
- Micro Focus Visual COBOL 11.0 语言参考：“ON SIZE ERROR Phrase Not Specified”（yaGIFm~isanvDJYFRzN45g）：未定义，“the NOT ON SIZE phrase, if specified, is ignored”；“ON SIZE ERROR Phrase Specified”（X~izEPBZ_fizqEGvwTzZCw）：“If a size error condition occurs, any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is specified”；V6~82dbDQqwsEQvtWxh6_A 和 KzS1vKYA3GXq1GkgcvzoqQ 没有更多内容。Object COBOL 4.1 lrpdf6.htm 10.1.5.2.1-2（s026、s027）、Net Express 3.0 和 Mainframe Express 3.0 文字相同。
- Micro Focus 的例外，“COMPUTATIONAL-X and COMPUTATIONAL-5 Formats”（gor1gbCfj_mv7KpGDb7mTQ；Server Express 4.0 SP2 lhclan.htm s043）：“When either clause is present, only arithmetic results falling within this range, that is, not causing a size error, are stored.”
- IBM Enterprise COBOL 6.4 语言参考（SC27-8713-03）SIZE ERROR phrases，第 296-297 页：没有 ON SIZE ERROR 时 “truncation rules apply”；没有关于只有 NOT 且发生长度错误的说明。Programming Guide 6.4 第 34 页相同；COBOL for OS/390 & VM 2.2、COBOL/VSE 1.1 和 COBOL for Linux x86 1.2 没有说明。ILE COBOL（IBM i 7.3，SC09-2539-09）第 252 页是 ANSI 的写法。 这句话只适用于没有任何 SIZE ERROR 短语的语句：只有 NOT ON SIZE ERROR 时 IBM 保持目标不变（NISTIR 5510 2.7.1，[下文](#not-on-size-error-alone-ibm)）。
- RM/COBOL 语言参考手册第二版（版本 12）第 202 页：未定义，“the NOT SIZE ERROR phrase, if specified, is ignored”。
- GnuCOBOL 3.2 实测：只有 NOT ON SIZE ERROR 的 MULTIPLY 999999 BY 999999 GIVING T PIC 99 和 ADD 999999 TO U PIC 99 保持 00 并跳过该短语；没有短语时为 01 和 99。`-std=default`、`cobol85`、`cobol2002`、`cobol2014`、`ibm`、`mf` 和 `rm` 都一样。
- **查过但没有更多结果：** Visual COBOL 11.0 的 ADD、COMPUTE、DIVIDE、MULTIPLY、SUBTRACT 页面（只链接到短语页面）；本地的 Visual COBOL 12.0 和 Enterprise Developer 12.0 手册；Server Express 4.0 SP2 的 cyadir（日文）；Enterprise COBOL 6.4 Migration Guide；docs.rocketsoftware.com 的 map kqSEc7PNreRDjTSXypD2pg、nB056o8QN_tlVXpGJ0JQxA 和 zDdr5T1zcWtSWe2Dz9ygsA（404）。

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
- Found on the way (for the other NCHAR rules, decided in T0212):
  - Literals: Net Express 5.1 WP1 (`lhedbc01.htm` "NCHAR Literals", "Figurative Constants") makes a quoted literal of DBCS characters only, and ZERO, HIGH-VALUE, LOW-VALUE and QUOTE (with Shift JIS and EUC values; SE 5.0 ja footnotes: SPACE affected by DBSPACE, QUOTE by APOST), NCHAR literals. Visual COBOL 11.0 ja `HRLHLHEDBC01S010` sends the literals of the NCHAR chapter to the DBCS chapter: `HRLHLHDBCS01S015` (a literal with DBCS characters is alphanumeric) and `HRLHLHDBCS01U777` (only SPACE is a DBCS literal). Refused where the two differ.
  - IS JAPANESE: Net Express 5.1 WP1 `lhedbc0u.htm`: "valid single-byte Katakana or double-byte characters, or ... all spaces"; Visual COBOL 11.0 ja `HRLHLHEDBC0U`: double-byte Japanese characters or half-width katakana, no spaces. Which pairs are "valid" is in neither.
  - ACCEPT format 1 (`HRLHLHEDBC0V`): no conversion, and for NCHAR-EDITED no validation or justification; the padding of a shorter line is not told.

<a id="procobol-cwh-prefetch-cobsql-twice"></a>

## Pro*COBOL：第 14 章的选项、CWH_SQL99、PREFETCH 的范围、同时出现在 PREPROCESS(cobsql) 和别处的选项

于 2026-12-22 为 [input.md](input.md#procobol-的选项) 检索（台账 T0201、T0203、T0202）。所用指南为 `reference/oracle` 中的 Programmer's Guide 8.0.5 到 23 和 Developer's Guide 26（G44201-03），用 pdftotext 阅读。

- **第 14 章的选项。** 各版指南的 Table 14-2 和 26 的 14.8.1 到 14.8.60 各页。表中每个名称都在 `cobaltite_rules::oracle`（`OPTIONS`）中有决定；任何表中都没有别的名称。26 的 14.3（10.2 的 14-3，8.0.5 相同）允许缩写名称，“unless the abbreviation is ambiguous”，并允许取 YES 或 NO 的选项写 TRUE 或 FALSE、1 或 0；所查的每版指南都有这句话（`pdftotext` 8.0.5、8.1.5、8.1.6、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26，以及 Precompilers 1.8 的 `ch06.htm`），没有缺少它的版本（2026-12-22）。每个选项的版本是语法中首次出现它的指南：CHARSET_PICX 和 CHARSET_PICN 为 10.2；DB2_ARRAY、FILE_ID、IMPLICIT_SVPT、MAX_ROW_INSERT、OUTLINE、OUTLNPREFIX、PICN_ENDIAN、RUNOUTLINE、STMT_CACHE 为 11.1；CWH_SQL99 为 11.2；PLAN_ 系列为 12.1。
- **检索无结果。** HOST=COB74 除 “COB74 refers to the 1974 version” 以外改变什么（26，14.8.21；8.0.5 到 26 都没有）。PREFETCH 选项页上的最大值（各版都没有）。DBMS=NATIVE 且 MODE=ORACLE 时宿主表的截断，26 的 7.4.6 以外（没有）。
- **CWH_SQL99。** 只在 11.2 到 26 中：11.2 What's New xxvii（“By default, CWH_SQL99, is set to YES and held cursors are closed after ROLLBACK. Set CWH_SQL99 to NO for backward compatible behavior”）、Table 14-2 和 E-18 DECLARE CURSOR；26 的 Table 14-2 和 E.14。没有哪版指南有该选项的页面；Table 14-2 中没有星号，E-18 称之为 “command-line option”。11.1 及更早没有。
- **PREFETCH。** 8.0.5 中没有；8.1.3 新增（9.2，xli；8.1.5，A-2）。8.1.5 到 10.2 第 5 章有一节，写 0 到 9999（8.1.5，5-20；9.2，5-18；10.2，5-13）。从 11.1 起，在可滚动游标下另有一节写 0 到 65535（11.1，5-16；26，5.6.3），与第一节（11.1，5-13；26，5.5.9）并存；日文 11.1（pco05sql.htm）和 26（LNPCB370、LNPCB378）也是这一对。各版选项页都没有范围（8.1.5，14-36；10.2，14-26；11.1，14-29；26，14.8.50）。Pro\*C/C++ 9.2（pc_10opt.htm）写 0 到 65535，但那是另一个产品。
- **同时出现在 PREPROCESS(cobsql) 和别处的选项。** Enterprise Developer 11.0 的 qfm1742952511753 及其含 “cobsql” 的页面（55 页）；Visual COBOL 12.0 的 vpw1742952351254，只建议放在一处；Server Express 4.0 SP2（日文）、Net Express 5.0 和 Server Express 5.1 的 dbcsql.htm，规定的是 COBSQL 自己的读取顺序；Pro\*COBOL 26 的 14.3.1，规定的是各层次的顺序；一次网络检索（Visual COBOL 4.0 到 7.0 和 Enterprise Developer 4.0 的 BKDBDBCSQLS005，Oracle 9.2 和 10g 的 pco14opt）。都没有说同一选项给出两次时以哪个为准。
<a id="mf-directive-audit-2026-12-22"></a>

## Micro Focus：再次复查指令的拒绝（2026-12-22）

复查 T0198 和 T0199 把 Micro Focus 每个被拒绝的指令与其页面逐一对照；其结论在 T0204 中实现（[compatibility.md](compatibility.md)，“再次复查的拒绝”）。以下是搜索过的地方及其答案。

- Visual COBOL 12.0 的 CHECKDIV，Z6vC1BSsRIsd7rmAXRBZ4A（docs.rocketsoftware.com，map kqSEc7PNreRDjTSXypD2pg；2026-12-22 获取，现存于 `reference/micro-focus/visual-cobol-12.0-en/`）：使用 CHECKDIV、`"ANSI"` 或 `"ISO2002"` 时除以零“以未定义的结果继续”；使用 NOCHECKDIV 时“行为未定义”；`"ILZERO"` 只用于“编译为 JVM COBOL 代码时”；`$SET: Initial`。
- CURRENCY-SIGN：Visual COBOL 11.0 的 HRCDRHCDIR2B 禁止“有效的 PICTURE 子句符号”，但没有列出；这里采用 CURRENCY SIGN 子句的列表，即 Visual COBOL 11.0（英文）SPECIAL-NAMES 的 UzGKIpm87v9hkZzljl_NVA，其中随方言而定的部分（`C`、`L`、`R`、小写）这里拒绝。
- BS2000：HRCDRHCDIR1K 没有说改变什么；Server Express 4.0 SP2 和 Net Express 5.0 的 lhdsni01（“Siemens BS2000 COBOL Syntax Support”）列出了语法，其余参见 Siemens 的手册。
- DBCHECK：HRCDRHCDIR2H，“$SET: 最初の行”，英文为 “Initial”（Visual COBOL 12.0 的 lEF4ca4sYyeWktZC6C4gow）。
- 搜索而没有结果：
  - 在 `reference/micro-focus` 中除日文以外的所有目录里找 COMP 指令（`"UNPACKED"`、`"PACKED"`）的英文说明：没有，所以 `COMP"UNPACKED"` 仍然拒绝（没有说明其数字和符号的字节），`COMP"PACKED"` 只按日文页面（HRCDRHCDIR1Z：每字节两位数字，有符号时带符号半字节）接受有符号的数据项（无符号数据项没有符号半字节；T0205）；
  - 在 Server Express 4.0 SP2、Net Express 5.0、Enterprise Developer 2.1（英文）和 Visual COBOL 11.0（英文和日文）中找“打印文件”（FDCLEAR"3"）的定义：没有，只有 ADV（HRCDRHCDIR7J）和 FILETYPE（HRCDRHCDIR37）用到这个词；
  - Server Express 4.0 SP2 的 cyadir 中的 SEQUENTIAL"ANSI"：除“符合 ANSI 的记录顺序文件”外没有更多；
  - 地址为 8 字节时 LITVAL-SIZE（HRCDRHCDIR47）和系统区（HRLHLHPDF804）哪个优先：两个页面都没有说，所以此时拒绝 LITVAL-SIZE。

## Micro Focus：不带值的 COMP、NOKEYCHECK、SWITCH-TYPE"2" 和 STICKY-LINKAGE"2"（T0216，2026-12-22）

各页面的回答，以及其余部分在哪里查找过；结论见 [compatibility.md](compatibility.md) 的“运行时指令，第二批”。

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

2026-12-22 调查（台账 T0228）。只有 HRCDRHCDIR2J 定义了 `DBSPACE"MIXED"`：在 IF、EVALUATE 和 PERFORM UNTIL 中，数据项与 SPACE、或长度不同的两个数据项的等于或不等于比较；与 `CHARSET(EBCDIC)` 同用时未定义。Cobaltite 执行这些比较；其他比较在页面规则会改变结果时于运行时拒绝。结论：[compatibility.md](compatibility.md#micro-focus-的国家字符和-dbcs-数据项)。

- HRCDRHCDIR2J（Visual COBOL 11.0 日文）：三条规则（PIC G/N 按每两个字节；字母数字项含两种空格，DBCS 空格不必对齐但须在项内；较长项的其余部分），IF、EVALUATE、PERFORM UNTIL 三种语句，以及 EBCDIC 时未定义。指令整体的说明把 SPACE 定为系统的 DBCS 空格，`MIXED` 作为 `DBSPACE` 的一种形式也是如此。
- HRLHLHDBCS01S008（ED 2.1 英文，ED 10.0 和 11.0 日文）：DBCS 空格取决于 DBCS 和 DBSPACE；没有提到 MIXED。
- DG/UX 的 COBOL 4.0.5 `changes.html`：默认为 NCHAR(2) DBSPACE；没有提到 MIXED。
- `reference/` 中没有其他页面提到 `DBSPACE"MIXED"`；没有页面说明作为依赖设置 DBSPACE 的指令是否保留 MIXED。
- 网络：docs.rocketsoftware.com 的英文页面只由脚本生成（HTML 中没有正文）；microfocus.com 会重定向。没有找到更多内容。

<a id="convspace-utf8"></a>

## UTF-8 源程序中 U+3000 的 CONVSPACE 和 NODBSPACE

2026-12-22 调查（台账 T0218）。没有页面说明 UTF-8 源程序中的 U+3000 被 CONVSPACE 变成几个单字节空格；它在 UTF-8 中有三个字节，因此占三列（[utf8-source-columns](#utf8-source-columns)）。在 `NODBSPACE` 和 `CONVSPACE` 会转换它的地方，Cobaltite 保留原样，并在空格个数有影响的地方拒绝（序号区或标志区、字面量中、该行其他文本之前）；DBCS 编码中仍是两个空格。

- CONVSPACE“converts double-byte space characters in COBOL source files to single-byte spaces on input”，并且“only has an effect when the DBSPACE Compiler directive is off”：没有个数，也没有编码。
  - Visual COBOL 8.0 和 11.0（日文，`HRCDRHCDIR26`，本地）；Object COBOL 4.1、Server Express 2.0、4.0 SP2 和 5.1 的 cyadir（本地）；Enterprise Developer 12.0 英文（`flt1742953116941_1`，docs-be.rocketsoftware.com，2026-12-22 获取）：文字相同。
- DBSPACE：`NODBSPACE` 时“the double-byte space character was two ASCII space characters (x"2020")”。这是 DBCS 编码的两个字节对应两个字节；没有讲 UTF-8。
  - Visual COBOL 11.0 日文 `HRCDRHCDIR2J`（本地）；Enterprise Developer 12.0 英文 `scz1742953135728_1`（2026-12-22 获取）。
- `SOURCE-ENCODING`（Visual COBOL 12.0，`eY4vVVGe4sV0CftO_viVtA`，`reference/micro-focus/t0172/`）：只有编码，没有讲双字节空格。
- Enterprise Developer 12.0 的两个页面保存在 `reference/micro-focus/t0218/`。
- 未找到结果：上述页面中的“UTF”（只有 HTML 的字符集，以及 Server Express 4.0 SP2 cyadir 中国家数据的 UTF-16）。
- 未采用：像 x"2020" 那样每个字节一个空格，变成三个。这样列不变，但没有页面这样说；变成两个则行的其余部分相对各区域左移一列。
- 测试：`double_byte_spaces_of_the_source`（crates/cobaltite-interp/tests/micro_focus.rs）。

<a id="not-on-size-error-alone-ibm"></a>

## IBM：发生大小错误时只有 NOT ON SIZE ERROR，第三方资料与勘误（2026-12-22，T0225）

证据支持 IBM Enterprise COBOL 为“保持不变”（keep）：IBM 自己的 COBOL/370 按 CCVS85 4.2 认证且没有不符合项，而该版 NC170A 等十个程序要求目标保持不变。没有 IBM 文字明说这一点；Language Reference 只说“ON SIZE ERROR phrase is not specified”时“truncation”。本节补充 [只有 NOT ON SIZE ERROR](#not-on-size-error-alone)（T0220）的记录。

- **ANSI X3.23b-1993 = ISO 1989:1985/Amd 2:1994**，IBM 声称支持的勘误修正案（FIPS PUB 21-4B，`reference/iso/fips-21-4b-ansi-x3.23b-1993.pdf`）。它对第 VI 部分的修改不涉及 6.4.2（VI-67、VI-68），只增加了 B-28 第 45 项和 B-35 第 8 项“Size error condition without ON SIZE ERROR phrase”：“If a size error condition occurs and an ON SIZE ERROR phrase has not been specified, the program will continue and the value of any affected resultant identifier is undefined.” 理由讲的是控制转移，没有提到 NOT ON SIZE ERROR。所以该修正案没有解决只有 NOT 的情况；FCD 1989:2001 D.1 第 17 项仍称规则“not clear”。
- **NIST Validated Products List 1994 No. 4**（NISTIR 5510，1994 年 10 月）和 **1995 No. 4**（NISTIR 5731），`reference/iso/nistir-*.pdf`：
  - 2.5：当前 COBOL 测试套件为“COBOL 85 (CCVS85) 4.2 PB93-504918”。
  - 2.4：只有在“no new version of the validation system has been officially released during the interim period”时证书才可不重测而延长。
  - 2.7.1“Language processors with certificates – no nonconformities”，两册均在第 2-8 页：“IBM SAA AD/CYCLE COBOL/370 Version 1 Release 1”，High 子集，NIST-94/1081 和 NIST-94/1082（1994），NIST-94/1923（有效期至 1996-06-01）。
  - CCVS85 4.2（“COBOL 85 VERSION 4.2, Apr 1993”）的 NC170A MPY-TEST-F2-23：MULTIPLY 999999 BY 999999 GIVING PIC 99 的目标、只写 NOT ON SIZE ERROR，要求目标仍为 0；截断会得到 01。NC 属于核心模块，每个子集都测试。
  - 因此 Enterprise COBOL 的前身 COBOL/370 保持了目标不变。网上没有找到 VSR（含测试细节），所用套件版本是按日期和 2.4 的规则推断的。
- **NISTIR 5103**（VPL 1993 No. 1）：COBOL/370 V1R1 NIST-93/1021 和 93/1022，High，NONCONFORMITIES 栏没有“Yes”；当时列出的套件为 CCVS85 3.1，因此不能说明只有 NOT 的测试。
- **这里所有版本的 IBM Language Reference 都有同一句**：“If the ON SIZE ERROR phrase is not specified and a size error condition occurs, truncation rules apply and the value of the affected resultant identifier is computed.” COBOL/VSE 1.1（SC26-8073-02）、COBOL for OS/390 & VM 2.2（SC26-9046-04）、Enterprise COBOL 3.2、3.4、4.1、4.2、5.2、6.1、6.2、6.3、6.4（第 296-297 页）、COBOL for Linux x86 1.2，以及在线的 Enterprise COBOL 6.5（`SS6SG3_6.5/lr/ref/rlpdssiz.html`，2026-12-22 获取）。都没有针对“只有 NOT 且发生大小错误”的句子。
- **同书中指向“进行检查”的线索**：命令语句列表只在“Without the ON SIZE ERROR or the NOT ON SIZE ERROR phrase”时把 ADD、COMPUTE、DIVIDE、MULTIPLY、SUBTRACT 算作命令语句（6.4 LR）；表 32 用“a SIZE ERROR clause”；附录 H 声称支持 ISO 1989:1985 及 AMD1、AMD2，“All required modules are supported at the highest level”。
- **IBM i（不是 z/OS）**：COBOL/400 V3R0M5 Reference 第 189 页：没有 ON SIZE ERROR 时“the value of the affected resultant identifier is unpredictable”；ILE COBOL 7.3 第 252 页为 ANSI 的措辞。COBOL/400 V2R2（NIST-92/2071）和 V3R1（NIST-94/2121）也列为 Intermediate、没有不符合项。
- **搜索而没有结果**：
  - 本地 `reference/ibm`：Enterprise COBOL 6.4 Programming Guide（第 34 页“If you do not specify the ON SIZE ERROR phrase, the assignment is carried out with truncation”；“Handling errors in arithmetic operations”只提 ON SIZE ERROR）、6.2 和 4.2 的 Programming Guide、6.4 Migration Guide 和 COBOL for OS/390 & VM 2.2 Migration Guide（只有 DIVIDE 和 MULTIPLY 中间结果的变化）、6.4 Performance Tuning Guide、FLAGSTD 分类（6.4 PG 表 125：没有 NOT SIZE 的分类）、OS/VS COBOL 2.4（没有 NOT 短语）、日文 3.1 和 6.1 LR（pdftotext 丢失日文文字）；
  - COBOL/VSE Migration Guide GC26-8070-00（public.dhe.ibm.com）：只有 DIVIDE 和 MULTIPLY 的中间结果；
  - IBM COBOL for MVS & VM Release 2 的发布公告（public.dhe.ibm.com `cobolwpl.txt`）：“meets the specifications of ... FIPS Publication 21-3”，没有关于 SIZE ERROR 的内容；
  - `reference/ibm/support` 的 APAR 以及网上的 APAR（PH47833、PH48674、PH49828：19 位二进制/压缩十进制结果时 ON SIZE ERROR 未执行；没有关于只有 NOT ON SIZE ERROR 的）；
  - VS COBOL II Language Reference GC26-4047：bitsavers（`pdf/IndexByDate.txt`）没有，网上搜索也没有找到；COBOL/370 Language Reference：没有找到；
  - NISTIR 5693（VPL 1995 No. 3）：nvlpubs 返回 404；VSR NIST-94/1081、1082、1923：没有找到（NTIS、DTIC、网上）；
  - 网上搜索（2026-12-22，7 次）：IBM 文档、IBM-MAIN、ibmmainframes、教程网站（mainframestechhelp、ibmmainframer、datafield.dev、srinimf）：没有一处说明 IBM 在只有 NOT 且发生大小错误时怎么做；
  - ibm.com/docs 的 API（`/docs/api/v1/content/...`）：对 curl 返回 403，改用抓取工具读取该页面。

## Micro Focus：RWHARDPAGE 和写在后面的 Initial 指令（T0217，2026-12-22）

`RWHARDPAGE` 在其页面明确之处执行；写在后面的 Initial 指令被拒绝。读过的页面（Visual COBOL 11.0 日文版，amc.rocketsoftware.co.jp）：

- HRCDRHCDIR5T（`RWHARDPAGE`）：「最後の項目がページ上に印刷された後、報告書作成機能制御モジュールに、通常の複数の空白行の代わりにフォーム フィードを実行させます。これにより、用紙の位置が、次のページの印刷に備えて整えられます。」默认 `NORWHARDPAGE`；“$SET: 最初の行”；有关于 `CODE IS` 的说明。第一句没有任何条件，所以满页之后也写换页符；第二句说明目的是下一页。
- HRCDRHCDIR6Y（`TERMPAGE`，默认）：「レポート ファイルの最後のページの残り部分を、1 ページの最大行数に達するまで空白行で埋めます。」两者不冲突：`RWHARDPAGE` 代替的是为下一页准备纸张的空行，`TERMPAGE` 讲的是文件的最后一页，它没有下一页。两者都执行：页与页之间写换页符，最后填空行。（T0217 的第一版拒绝了这两种情况；预审要求重读页面。）
- HRCDRHCDIR0X（コンパイラ指令の読み方）：“最初の行”只允许把指令写在 COBOL 代码第一行之前的 `$SET` 中。
- 写“初期”的 10 个页面：1F 1G 1M 1U 2F 2P 3M 5H 5I 7Z；拒绝信息引用每个页面自己的原话。
- 扫描同一手册 337 个 `HRCDRHCDIR*.html` 页面的 `$SET` 行：125 个写“最初の行”，10 个写“初期”，共 135 个指令名（options.rs 的 `INITIAL` 表）。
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

## IBM、GnuCOBOL 和 Micro Focus：审查中没有结果的指令（T0200，2026-12-22）

T0200 审查被拒绝的 IBM、GnuCOBOL 和 OpenESQL 指令时，下列各项没有找到页面，仍被拒绝（报错）。

- Micro Focus 的 `CBL` 和 `PROCESS` 语句：在 `reference/micro-focus/**/*.htm*` 中搜索 "CBL 文"、"PROCESS 文"、"CBL/PROCESS" 和 "PROCESS statement"，只找到 Enterprise Developer 5.0 到 11.0 目录（`mf-toc.html`）的条目，都与 Micro Focus 的指令无关。网络搜索只找到 IBM 的 PROCESS (CBL) 页面和 Micro Focus 的 `$SET` 页面（HHBUCHCOMP08）。
- Micro Focus 的 `>>TURN`、`>>PROPAGATE`、`>>CALL-CONVENTION`、`LEAP-SECOND`：在 Visual COBOL 8.0 和 11.0（日文）的页面和 `toc.tsv` 中都没有。
- IBM `SQL('...')` 的 Db2 SQL 处理选项（`APOSTSQL`、`DATE`、`DEC`、`STDSQL`、`CONNECT` 等）：`reference/` 中没有 Db2 for z/OS 手册；那个只读任务没有下载。

## CICS：NOLENGTH，以及 CICSECM 的 FUNCTION 和 OPTION（T0229，2026-12-22）

`NOLENGTH` 和 `CICSECM(FUNCTION=..., OPTION=...)` 的作用见 [cics.md](cics.md#nolength)。以下是查找记录。

- CICS TS 5.3 Application Programming Guide SC34-7401-00：第 89 页（`LENGTH`）、第 91 页（`NOLENGTH`）、关于引用修改的 COBOL 说明（第 38 页）和 C 的说明 "In effect, NOLENGTH is implicit for C programs"（第 48 页）。
- CICS TS 5.3 Application Programming Reference SC34-7402-00 第 10 页 "LENGTH options in CICS commands"：翻译器 "defaults certain lengths"；第 200 页，没有 `LENGTH` 时 `ENQ` 的 `RESOURCE` 是地址。
- 未找到：`NOLENGTH` 是否也使翻译器不生成 `FLENGTH`（在两本书中搜索 "NOLENGTH"、"default length"、"FLENGTH"）。使用 `NOLENGTH` 时，省略 `FLENGTH` 的命令被拒绝（报错）。
- Enterprise Developer 11.0（日文）：HRCORHCPRE02（`FUNCTION`）、HRCORHCPRE05（`OPTION`）、COBEC0016 和 COBEC0017（"an Unsupported Function abend call or a 'no-op' call"）、HCOMCMDEVES009（`FUNCTION=ABEND` 的异常终止码 `FUNC`）。不支持的命令是 `reference/micro-focus/other-books/cics-support.tsv` 中标为 "command not supported" 的命令。
- `CICSECM(OPTION=...)` 涉及哪些选项（T0229 的预审）：HRCORHCPRE05 说的是 "サポートされていないオプション"；消息区分被忽略的选项（COBEC0019I、COBEC1214I："treated as comments"）、不受支持的选项（COBEC0020W、COBEC1213E：注释、异常终止或 no-op，"depending on the options specified by the user"）和无效的选项（COBEC0021E、COBEC1210E：错误）。cics-support.tsv 中受支持命令的选项是 完全サポート、部分的サポート 或 構文チェック；構文許容（620 行）只出现在不支持的命令的选项上。未找到：把受支持命令的某个选项列为不受支持的页面，或说明命令页面上没有的选项是无效还是不受支持的页面。Cobaltite 对 IBM 执行的这类六个选项，对 Micro Focus 被拒绝（报错）。

## OpenESQL：BEHAVIOR=UNOPTIMIZED、AUTOCOMMIT、TRANSACTION=AUTO 和 ESQLVERSION=2.0（T0234，2026-12-23）

这些选项的作用见 [input.md](input.md#openesql)。下面是阅读过的页面和仍然不明的事项。

- Enterprise Developer 11.0（日文）：HRDBRHSQLO08（`BEHAVIOR`：UNOPTIMIZED "未確定カーソルの更新およびスクロールが可能"；其基本指令表只有 OPTIMIZED、MAINFRAME、JCL、ANSI 和 CICS 的列）、GUID-A6D23CA1 和 GUID-773F494B（在 UNOPTIMIZED 下 `CLOSE_ON_COMMIT` 和 `CLOSE_ON_ROLLBACK` 被忽略，游标保持打开）、HRDBRHSQLO05（`ANSI92ENTRY` 在事务结束时关闭非 HOLD 游标）、HRDBRHESQL0Y（`SET SCROLLOPTION` 需要 UNOPTIMIZED；默认 DYNAMIC，`ESQLVERSION=2.0` 时为 KEYSET，驱动程序没有 DYNAMIC 时为 FORWARD）。
- Enterprise Developer 2.3（日文）：GUID-643BE97C（"読み取り専用として明示的に指定されたデータ アクセス以外のすべてに対してスクロール可能かつ更新可能"）和 GUID-F83D3B45（UNOPTIMIZED 用于含 SET CONCURRENCY、SET SCROLLOPTION、SET CURSORTYPE 或 COMMIT 之后的 FETCH 的程序）。
- Enterprise Developer 11.0（日文）：HRDBRHSQLO06（`AUTOCOMMIT`：每条语句都提交；`SET AUTOCOMMIT` 覆盖它；`BEGIN TRANSACTION` 开始一个事务，直到下一个 COMMIT 或 ROLLBACK）、GUID-89019343（`TRANSACTION=AUTO` 相同）、HRDBRHSQLO0K（`ESQLVERSION=2.0` 设置 AUTOCOMMIT 和 CURSORCASE，以及 SET CONCURRENCY=OPTCC、SET SCROLLOPTION=KEYSET）。
- 未找到：在 UNOPTIMIZED 下声明为 `FOR READ ONLY` 的游标能否滚动（滚动它的 `FETCH` 被拒绝）；UNOPTIMIZED 之后的基本指令起什么作用（被拒绝）；ANSI92ENTRY 和 UNOPTIMIZED 谁优先（被拒绝）；自动提交模式的提交是否关闭已打开的游标（那时的 `FETCH` 需要自己的应答）。GEN-SQLCA：见下一节。

<a id="openesql-gen-sqlca"></a>

## OpenESQL：GEN-SQLCA（T0237，T0322，2026-12-23）

程序自己没有 SQLCA、SQLCODE 和 SQLSTATE 时，GEN-SQLCA 给它 `EXEC SQL INCLUDE SQLCA` 的 SQLCA。它做什么见 [input.md](input.md#openesql)。程序自己声明 SQLCODE 或 SQLSTATE 时会发生什么，几本手册合起来已经说清楚（T0322）：生成的 SQLCA 把这两个字段放在程序用不到的名字下，每条 `EXEC SQL` 语句之后把它们的值复制到程序的数据项中。自 T0325 起 Cobaltite 这样执行，PICTURE 采用 Db2 的规则（测试 `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`、`gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`）。

- GUID-F3AFCCF2（Enterprise Developer 7.0 和 8.0 英文版，3.0 至 11.0 日文版；英文同文的还有 9.0 的 tlz1743705309072、10.0 的 rdc1743377755734、11.0 和 12.0 的 yez1742952524397）："Generates an SQLCA equivalent to coding an EXEC SQL INCLUDE SQLCA statement"。其 Comments：程序定义了 SQLCODE（SQLSTATE）时，"the generated copybook defines SQLCODE and ensures that SQLCODE is updated"；没有定义时，"the generated copybook defines them"；"equivalent to STDSQL(YES) on mainframe DB2 z/OS"。
- HRDBRHSQLE01（Enterprise Developer 11.0 日文版）：COBES0003，"More than one definition exists of one or more of the following fields: SQLCA, SQLCODE, or SQLSTATE"；COBES0004，不支持嵌套或多源程序。
- HRDBRHESQL15（Visual COBOL 11.0 日文版）：SQLCA 的布局，136 字节，与 Cobaltite 自带的副本相同。
- BKDBDBESQLS015（Visual COBOL 11.0 日文版）：没有 `INCLUDE SQLCA` 时编译器仍分配一个程序访问不到的 SQLCA，并把其中的 SQLCODE 和 SQLSTATE 复制到程序声明的同名数据项。
- BKDBDBDATAS003 和 BKDBDBDATAS004（SQLCODE 和 SQLSTATE 变量）：除了指向 GEN-SQLCA 的链接外没有更多内容。
- `EXEC SQL INCLUDE SQLCA` 与 GEN-SQLCA 同时使用，以及程序自己声明 SQLCA 的任何其他名字（SQLERRD、SQLWARN0 等）：页面说添加的 SQLCA "equivalent to coding an EXEC SQL INCLUDE SQLCA statement"，所以那时 SQLCA 或该名字被声明了两次（SQLCA 则是 COBES0003），也没有页面说明这些名字指哪一个。被拒绝（测试 `gen_sqlca_of_open_esql_guid_f3afccf2`）。

GEN-SQLCA 与程序自己的 SQLCODE 和 SQLSTATE（T0322）。GUID-F3AFCCF2 说与之等价的 STDSQL(YES) 由 Db2 for z/OS 描述，现已放入 `reference/ibm/`：

- Db2 12 for z/OS SQL Reference，SC27-8859-02（2017），"SQL standard language"（db2z_sqlstandardlanguage），第 334-335 页：
  - "When STDSQL(YES) is specified, the Db2 precompiler or coprocessor automatically generates an SQLCA that includes the variable name SQLCADE instead of SQLCODE and SQLSTAT instead of SQLSTATE."
  - "After each SQL statement executes, Db2 assigns status information to SQLCODE and SQLSTATE"："Db2 assigns the value in SQLCADE to SQLCODE"，"Db2 assigns the value in SQLSTAT to SQLSTATE"；两者都没有声明时，SQLCADE 赋给 SQLCODE。
  - "SQLCODE should be defined as a fullword integer and SQLSTATE should be defined as a 5-byte character string. SQLCODE and SQLSTATE cannot be part of any structure."
  - "An SQLCA must not be defined in your program, either by coding its definition manually or by using the INCLUDE SQLCA statement." INCLUDE SQLCA 被忽略并给出警告；手写的 SQLCA、SQLCADE 或 SQLSTAT 在编译时与生成的冲突。
- Db2 12 for z/OS Application Programming and SQL Guide，SC27-8845-02（2017）：
  - "Defining the SQL communications area, SQLSTATE, and SQLCODE in COBOL"（db2z_definesqlcommunicationcobol），第 323-324 页："For COBOL programs, when you specify STDSQL(YES), you must declare an SQLCODE variable. Db2 declares an SQLCA area for you in the WORKING-STORAGE SECTION." SQLCODE 声明为 "as PIC S9(9) BINARY, PIC S9(9) COMP-4, PIC S9(9) COMP-5, or PICTURE S9(9) COMP"，SQLSTATE 声明为 "as PICTURE X(5)"；"Do not declare an SQLSTATE variable as an element of a structure."
  - 第 195 页："If you specify the STDSQL(YES) precompiler option, these host variables receive the return codes, and you should not include an SQLCA in your program."
  - 表 141（db2z_descriptionprocessingoptions），第 928 页：STDSQL(YES) "indicates that the precompiled SQL statements in the source program conform to certain rules of the SQL standard"；它隐含 NOFOR。
- ibm.com/docs 上的 Db2 13 for z/OS（SSEPEK_13.0.0，同样两个主题），只通过一个做摘要的抓取工具读到：规则相同。无法下载（403）。
- 复制到程序数据项的做法与 OpenESQL 一样久。Net Express 3.0 `dbesql.htm`（OpenESQL）："if you declare either of the data items sqlcode or sqlstate separately, the COBOL Compiler generates code to copy the corresponding fields in the SQLCA to the user-defined fields after each EXEC SQL statement"。Server Express 4.0 SP2 `dbesql.htm` 有同一句，Visual COBOL 11.0 的 BKDBDBESQLS015 有同样的日文。
- Net Express 3.0 `dbedb2.htm`（DB2 ECM）：同样的复制，"provided for ANSI compatibility"。
- Net Express 3.0 `dbesql.htm` 和 BKDBDBESQLS015（注）：SQLCA、SQLCODE 和 SQLSTATE 不必声明为宿主变量。

解读：

- 名字 `SQLCODE`（`SQLSTATE`）指程序自己的数据项。生成的 SQLCA 把它的字段放在别的名字下（Db2 中是 SQLCADE、SQLSTAT），所以没有第二个定义（COBES0003）。
- 每条 `EXEC SQL` 语句之后，该数据项得到 SQLCA 字段的值：GUID-F3AFCCF2 "updated appropriately on every SQL statement"，BKDBDBESQLS015 "各 EXEC SQL 文の実行後"，Db2 "After each SQL statement executes"。
- 两者中程序没有声明的那个由生成的 SQLCA 定义（"If SQLCODE or SQLSTATE is not defined in the application, the generated copybook defines them"）。Db2 那时根本没有 SQLSTATE；对 OpenESQL 以 Micro Focus 的页面为准。
- 其他字段（SQLERRD、SQLWARN0、SQLERRM 等）是 SQLCA 的字段，与 INCLUDE SQLCA 时相同：Db2 只改名 SQLCODE 和 SQLSTATE。
- 图形和用法：没有 Micro Focus 页面说明。"等价"所指的是 Db2 的规则：SQLCODE 为 `PIC S9(9)`，用法 BINARY、COMP、COMP-4 或 COMP-5；SQLSTATE 为 `PIC X(5)`；两者都不在组项内。其他声明仍被拒绝。
- Db2 在 STDSQL(YES) 下要求的 DECLARE SECTION 不需要：Micro Focus 说这些数据项不必是宿主变量。
- 仍被拒绝：引用 SQLCADE 或 SQLSTAT（没有 Micro Focus 页面给出改名后的字段名）；GEN-SQLCA 与 `EXEC SQL INCLUDE SQLCA` 同时使用（Db2 忽略它并警告，但没有 Micro Focus 页面这样说，而 COBES0003 把第二个 SQLCA 定为错误）；程序声明的其他 SQLCA 名字（两本手册都没有提到）。
- 因此实现该复制是有根据的，适用于 01 或 77 层、具有上述 Db2 图形的 SQLCODE 和 SQLSTATE。

搜索无结果（2026-12-23）：

- ibm.com/docs，Db2 13 和 12（`/docs/api/v1/content/SSEPEK_13.0.0/...`、`/docs/en/SSEPEK_13.0.0/pdf/db2z_13_apsgbook.pdf`、`db2z_13_sqlrefbook.pdf`、主题 URL）：对 curl 返回 403，加不加浏览器头都一样。
- web.archive.org（`db2z_sqlstandardlanguage` 的 availability API 和 CDX）："Temporarily Offline"。
- public.dhe.ibm.com `ps/products/db2/info/vr{11,12,13}/pdf/en_US/db2z_<v>_{apsgbook,sqlrefbook}.pdf`：404。
- publib.boulder.ibm.com `epubs/pdf/`：`dsnsqo00`、`dsnapo00`、`dsnsqq00`、`dsnapq00`、`dsnsqp03`、`dsnapp03` 为 404。在那里除保留的两本外还找到：DB2 10（`dsnsqm00`、`dsnapm00`）、DB2 11（`dsnsqn00`、`dsnapn00`）以及 Db2 12 的 -00 和 -01 版；保留的是 Db2 12 的最新版（-02）。
- `reference/micro-focus/` 中所有版本的 Micro Focus 页面里的 `STDSQL`、`SQLCADE` 和 `SQLSTAT`：只有 GUID-F3AFCCF2 及其英文副本；SQLCADE 无处出现。
- BKDBDBDATAS003、BKDBDBDATAS004：没有关于 SQLCODE 或 SQLSTATE 图形的内容。

<a id="mf-cobol-32j"></a>

## Micro Focus：Solaris 版 COBOL 3.2 和 3.2J（T0238，2026-12-23）

找到的内容见 [dialect-versions.md](dialect-versions.md#cobol-32-and-32j)。这里记录在哪里找过。3.2 的手册是其他厂商印刷的英文版；日文版 3.2J 的东西一样也没找到。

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
- `www.microfocus.co.jp/support/manuals.asp`：该域名现已停放。`www.amc.rocketsoftware.co.jp/manuals/` 作为目录列表返回 403。
- typewritten.org，`Manual/Sun/`：`thirdparty/MicroFocus/` 下只有 `COBOL_3.2`。DG/UX 的 `MicroFocus_COBOL_3.1.39` 和 `4.0.5` 目录此前已知。
- `reference/micro-focus/object-cobol-4.1/cyadir.htm`：NCHAR 和 JAPANESE，默认 NONCHAR。这是级别 10 最接近的指令参考，但属于国际版产品。

3.2 的手册对版本 `MF:3.2` 未定下的地方（T0240，2026-12-23）：

- 附录 D 的第十一栏在 HP 的重印本中没有栏名（`language-reference-81.htm` 至 `-83.htm`）。它唯一的值 `ER` 按图例“MFER Word reserved as part of Early Release syntax”理解。
- `TYPEDEF`（附录 D 中为 `ER`）和 `INVOKED`（`MFER`）按 `changes.1` 的说法处理：在 MF(10) 保留，以及在 MFOO 下保留。发行说明说的是实际发布版本保留的词。
- 文件名映射（`dd_`、`COBDATA`）：`changes.1` 指向没有找到的 COBOL System Reference，重印本的 User Guide（73 页）没有描述。运行时 `MF:3.2` 按其级别 10 处理，即 Object COBOL 4.1 的做法。

<a id="procobol-include-levels"></a>

## Pro*COBOL：多个级别的 INCLUDE=

没有页面说明命令行上 INCLUDE= 的文件夹是加到配置文件的文件夹上还是取代它们，也没有说相加时按什么顺序查找（T0248，2026-12-23）。因此只有三种解读都找到同一个文件时才接受成员（[input.md](input.md#procobol-include-option)）。

- Programmer's Guide 19c：14.7.24 INCLUDE（GUID-FEDE115B）和 2.3.3.2 Search Paths（GUID-29FE45D4）只规定了 "on the command line" 的多个 INCLUDE= 的顺序；14.3.1 规定选项值的级别（命令行高于用户和系统配置文件）；14.4.3 Configuration Files（每行 "one option, with its associated value or values"）没有提到 INCLUDE。26 相同（14.8.24）。
- Programmer's Guide 8.0.5 至 26 和 Precompilers 1.8（第 6 章）：INCLUDE 的文字相同；没有关于选项的 "accumulate"、"cumulative" 或 "multiple INCLUDE"。
- Getting Started for Windows 8.1.6、9.0、9.2、10.1、10.2（2-2 或 2-3）：`pcbcfg.cfg` 中有 `include=ORACLE_BASE\ORACLE_HOME\precomp\public`，使所附的 `.cob` 文件 "without an explicit INCLUDE= option at the command line" 即可被包含。两种解读都符合。
- Pro\*C/C++ Programmer's Guide 9.2 的 INCLUDE：另一个预编译器，有 `INCLUDE=(path_1,...)` 和 SYS_INCLUDE；不作为 Pro\*COBOL 的证据。

## Pro\*COBOL：会话的语言和地区（T0249，2026-12-23）

Cobaltite 的做法见 [input.md](input.md#会话的语言和地区)。以下是查阅过的资料和仍未解决的问题。

- Database Globalization Support Guide 19 和 23（`reference/oracle/dl-nls/setting-up-19.html`、`-23.html`）：GUID-86A29834（NLS_LANG 的组成；“If the language is not specified, then the value defaults to AMERICAN”；“If the territory is not specified, then the value is derived from the language value”；没有 `_` 时值“is parsed as a language name”），GUID-1344B558（“If the NLS_LANG parameter is not set, then the server session environment remains initialized with values of NLS_LANGUAGE, NLS_TERRITORY, and other NLS instance parameters”；9.2 和 10.2 相同），GUID-7ADAF88C（ALTER SESSION 覆盖它们），GUID-372A5104（字符集相同时不转换）。
- Database Reference 19 的 NLS_LANGUAGE（GUID-0DD64F19）和 NLS_TERRITORY（GUID-161ABCAF），23 和 26 相同：实例的值“is overridden by a client-side value if the client uses the Oracle JDBC driver or if the client is OCI-based and the NLS_LANG client setting (environment variable) is defined”。
- Database Installation Guide 19，GUID-78A71337：“Oracle JDBC maps the default locale of the Java VM ... to the Oracle Database language and territory settings”；JDBC Developer's Guide 19：NLS_LANG 对 JDBC“has no effect”。
- Oracle 的 NLS_LANG FAQ（oracle.com，faq-nls-lang）：第 5 项，`.WE8MSWIN1252` 得到 AMERICAN_AMERICA；第 4 项，`ITALIAN_.WE8MSWIN1252` 得到 ITALY；第 7 项，没有 NLS_LANG 时取 NLS_INSTANCE_PARAMETERS 的值。SQL*Plus User's Guide 19，11.2（GUID-EABC3386）：默认语言的地区为 AMERICA。
- Oracle8i NLS Guide 8.1.5（1999）：“If territory is not specified, the value defaults to America”；从 9.2 起改为“derived from the language value”，以较新的手册为准。

查找未果：

- 各语言推导出哪个地区：`setting-up-19/23.html`、`loc-appendix-A-locale-data.html`（只有语言和地区的列表，名称只含字母和空格）、Globalization Support Guide 19 的“Customizing Locale Data”（Locale Builder 不给出默认值）、8.1.5 的附录、NLS_LANG FAQ（只有 ITALIAN 到 ITALY）。因此拒绝没有地区的 NLS_LANG。
- Pro\*COBOL Programmer's Guide 19（数据类型和宿主变量）：没有说明未设置 NLS_LANG 的情况。Administrator's Reference 19 for Linux and UNIX：没有 NLS_LANG 的默认值。
- 404：`19/jjdbc/JDBC-and-globalization-support.html`、`19/nlspg/programming-in-multilingual-environment.html`、`19/lnoci/oci-globalization-support.html`、`19/nlspg/database-globalization-support-guide.pdf`、`19/ladbi/setting-language-preferences-for-client-connections.html`。
- 未查：Java locale 到 Oracle 语言和地区的映射（GDK LocaleMapper）；Cobaltite 在 CONNECT 之后自行设置会话，所以不用它。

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

所选级别的编译器拒绝的 `cobol.dir` 指令，在 Enterprise Developer 2.1 到 2.3（16 到 18 级）和 Server Express 4.0 SP2 被跳过，并给出提示 `PRT002`；在其他所有级别都被拒绝。这里的“拒绝”指该级别的手册中没有的指令。测试：`crates/cobaltite-rules/tests/mf_directives.rs` 和 `crates/cobaltite-semantics/tests/options.rs` 中的 `rejected_directive_of_cobol_dir_hhbuchcomp09`，`directives.rs` 中的 `directives_of_cobol_dir_itself_hhbuchcomp09`。

- Server Express 4.0 SP2（日文版 cycobc 10.2.6.2.1）和 Enterprise Developer 2.1、2.2、2.2 Update 1 和 2 以及 2.3（日文版 HHBUCHCOMP09，在 amc.rocketsoftware.co.jp 的 `/manuals/ED21/html/` 等路径下；2.3 原已在 `reference/` 中，其余于 2026-12-23 下载）：编译器拒绝的 `cobol.dir` 指令被跳过，编译继续；命令行上的指令或命令行指定的指令文件中的指令被拒绝时，编译终止。
- Visual COBOL 3.0 至 11.0，以及 Enterprise Developer 3.0、4.0、6.0、8.0、10.0 和 11.0（日文版 HHBUCHCOMP09，2026-12-23 从 amc.rocketsoftware.co.jp 下载到 `reference/`）：命令行或指令文件中的指令被编译器拒绝时，编译终止；`cobol.dir` 没有例外。
- 未找到：Net Express 5.1 至 6.0 的该页面（`NX51` 返回 404，这里的 Net Express 5.1 WS1 和 6.0 手册中没有这句话）。这里的 Enterprise Developer 10.0 至 12.0 英文页面只在 COBSQL 中提到被拒绝的指令（CSQL-I-006）。所以 12 级的其他产品（Net Express 4.0 到 5.1、Server Express 4.0 SP1 和 5.0，以及写作 `MF:12` 时）、11 级及以下和 13 到 15 级仍然拒绝。
- 什么算“拒绝”：所选级别的手册中没有的指令（`options.rs` 的 `missing_at_level`：12 级按 cyadir，16 到 18 级按 Enterprise Developer 2.1 到 2.3 的列表 HRCDRHCDIR0W，NATIONAL、COMMANDLINELINKAGE 和 EBCCOLSEQ 按变更列表）。该级别的编译器不认识它，所以拒绝它。
- 仍然拒绝的：编译器接受而 Cobaltite 不执行的指令；错误的值（如 `ALPHASTART"2"`），因为这里对值的检查依据的是较新级别的页面，不是各级别的页面；这里任何列表中都没有的名字，因为这里没有各级别全部指令名的完整列表；`cobol.dir` 所指定文件中的指令，因为页面只说到 `cobol.dir` 本身。
- 位置：`Directives::cobol_dir`（`directives.rs`）标出第一行外部指令中哪些在 `cobol.dir` 本身；`Settings::apply_cobol_dir` 和 `passes_over_rejected_in_cobol_dir`（`options.rs`）跳过它们；语义分析在第一个程序上给出提示 `PRT002`（`lint.portability.cobol-dir-rejected`，[lint.md](lint.md)）。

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

## Pro\*COBOL：与数据库字符集相同时原样传字节（T0251，2026-12-23）

ODPI-C 可以原样传递宿主变量的字节：连接以 NLS_LANG 的字符集为编码，此后进出的每段文本都是该字符集的字节。JDBC 没有这样的办法，所以 Java 保留 [input.md](input.md#与数据库相同的字符集) 中的拒绝。oracle crate 已有相应的函数（`vendor/oracle/README.cobaltite.md`），Rust 运行时自 T0252 起使用它们。以下是查阅的内容。

- ODPI-C（odpi-c.readthedocs.io，`structs/dpiCommonCreateParams.html`）：`encoding` “Specifies the encoding to use for CHAR data ... Either an IANA or Oracle specific character set name is expected”，`nencoding` 对 NCHAR 同理；默认值为 `dpiContextCreateParams.defaultEncoding`，未设置时为 “UTF-8”（`structs/dpiContextCreateParams.html`）。oracle 0.6.3 crate（`vendor/oracle/src/context.rs`）保留默认值，所以 Cobaltite 目前以 UTF-8 连接。
- ODPI-C 中按该编码处理的文本：`dpiConn_prepareStmt` 的 SQL（“as a byte string in the encoding used for CHAR data”，`functions/dpiConn.html`）、用户名和密码、`dpiQueryInfo.name`（列名）、CHAR 值的 `dpiBytes.ptr`，以及 `dpiErrorInfo.message`，其 `encoding` “For OCI errors ... is the CHAR encoding used when the connection was created”（`structs/dpiErrorInfo.html`）。`dpiVar_setFromBytes` 按给定的字节接收（`functions/dpiVar.html`）。
- oracle 0.6.3 crate 把这些都当作 UTF-8 读取（`src/lib.rs` 和 `src/sql_value.rs` 中的 `String::from_utf8_lossy`，`src/sql_type/lob.rs` 中 CLOB 的 `str::from_utf8`），也没有设置 `encoding` 的方法。传字节需要打补丁：连接器的编码、从字节创建语句、以字节处理 CHAR 值和 CLOB、以字节取得错误消息和列名。
- 数据库的字符集要到 CONNECT 之后才知道（T0249 的会话块），而编码在 ODPI-C 连接时就已确定。因此连接必须始终采用 NLS_LANG 的字符集，与 Pro\*COBOL 的 OCI 相同；数据库字符集不同时由 Oracle 转换，而不是 Cobaltite 的转换表。
- JDBC Developer's Guide 19，4.4.3 “Class oracle.sql.CHAR”（GUID-CFA6BCB6）：“All Oracle JDBC drivers handle all character data in the Java UCS2 character set. Using the oracle.sql.CHAR does not prevent conversions between the database character set and UCS2 character set”；GUID-98B72A83：“oracle.sql.CHAR is not an exact representation of the data in Oracle format. oracle.sql.CHAR is constructed from java.lang.String”。第 19 章 “Globalization Support”：NLS_LANG “has no effect”。因此 JDBC 拿不到 CHAR 数据在数据库中的字节；只有转换为 RAW 的 SQL（UTL_RAW）可以，但那会改变语句。T0292 对数据库字符集的 CHAR 测得不同的结果（[见下](#jdbc-bytes)）。
- 测试用的 JA16SJIS 数据库：gvenzl/oracle-free（`tools/oracle-db.sh` 使用的镜像）的数据库是预先建好的，没有设置字符集的选项（其 README 中没有）。oracle/docker-images 的 `OracleDatabase/SingleInstance/dockerfiles/23.26.0/Containerfile.free` 从 download.oracle.com 的 RPM 构建 Oracle Free，其 `createDB.sh` 在 `oracle-free-26ai configure` 建库之前把 `ORACLE_CHARACTERSET`（默认 AL32UTF8）写入 `oracle-free-26ai.conf` 的 `CHARSET`。因此首次启动该镜像时加 `-e ORACLE_CHARACTERSET=JA16SJIS` 即可得到 JA16SJIS 数据库。2026-12-23（T0253）已试过：`tools/oracle-db.sh` 在 `COBALTITE_ORACLE_CHARSET=JA16SJIS` 时用提交 e8be1c6e0738 和 RPM 23.26.4（`--build-arg INSTALL_FILE_1`）构建镜像，NLS_DATABASE_PARAMETERS 中的 NLS_CHARACTERSET 是 JA16SJIS；tests/oracle-sjis 对它运行。

<a id="jdbc-bytes"></a>

## Java 中的 Pro\*COBOL：经 JDBC 传 CHAR 和 VARCHAR2 的字节（T0292，2026-12-23）

Oracle JDBC 驱动能保留字节，尽管其指南说所有字符数据都经过 UCS2。这只在 AL32UTF8 数据库上成立，在 JA16SJIS 数据库上不成立（T0293，见下）。字符集为数据库字符集的 `oracle.sql.CHAR` 按原样发送其字节，`getBytes` 和 `getCHAR` 给出列的字节。自 T0292 起，Java 运行时以这种方式发送宿主变量的字节，自 T0314 起用 `getBytes` 取得 CHAR 数据的字节；在字符集与 NLS_LANG 相同的数据库上，含这类码位的语句文本仍被拒绝（[input.md](input.md#与数据库相同的字符集)）。

- 阅读：JDBC Developer's Guide 19 和 23（`reference/oracle/jdbc-{19,23}-developers-guide/`），两版文字相同。
  - 4.4.3 “Class oracle.sql.CHAR”（GUID-CFA6BCB6）：所有驱动都以 UCS2 处理字符数据，CHAR “does not prevent conversions”；其唯一用途是 “character data in the form of raw bytes encoded in an Oracle Globalization Support character set”。
  - 第 19 章 “Globalization Support”（GUID-CE02B998）：NLS_LANG 不起作用；其他字符集需要 orai18n.jar。
  - 两处都没有说 CHAR 列的 `getBytes` 给出什么，也没有说 `setCHAR` 是否转换数据库字符集的 CHAR。
- 实测：Oracle Database Free 23.26.4（AL32UTF8 数据库），ojdbc11 23.26.2 和 23.26.4（测试 `jdbc_keeps_the_bytes_of_the_set_of_the_database`，cobaltite-cli tests/oracle.rs）：
  - `setCHAR` 传 `new CHAR(X'8790', AL32UTF8)`（不是 UTF-8 的字节）存为 87,90（DUMP）。`getBytes` 和 `getCHAR().getBytes()` 给出 X'8790'，`getString` 给出 U+FFFD U+FFFD。
  - VARCHAR2 上的 `setBytes` 绑定 RAW，数据库存为十六进制字符 `8790`。
  - 其他字符集的 CHAR 经过 UCS2：`new CHAR(X'8790', JA16SJIS)` 和 X'81E0' 都存为 U+2252（e2,89,92）；X'ED40' 和 X'FA5C' 都存为 U+7E8A；X'85' 被拒绝（ORA-17154）。没有 orai18n.jar 时 JA16SJIS 的 CHAR 被拒绝（ORA-17056）。在客户端，`new CHAR("≒", JA16SJIS)` 是 X'81E0'。
- 在 JA16SJIS 数据库上实测（T0293，`tools/oracle-db.sh` 的 1522 端口，Oracle Database Free 23.26.4，ojdbc11 23.26.4；测试 `jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6`，cobaltite-cli tests/oracle_sjis.rs）：驱动在那里不保留字节。
  - 没有 orai18n.jar 时 JA16SJIS 的 CHAR 被拒绝（ORA-17056），在该字符集的数据库上也是如此。
  - 有 orai18n.jar 时，`setCHAR` 传 JA16SJIS 的 CHAR 会经过字符转换：X'8790' 和 X'81E0' 都存为 81,e0，X'ED40' 存为 fa,5c。
  - `getBytes` 和 `getCHAR().getBytes()` 以 UTF-8 给出列（81,e0 为 X'E28992'，fa,5c 为 X'E7BA8A'），有没有 orai18n.jar 都一样，所以 Java 无法区分列中的 X'8790' 和 X'81E0'。
  - 因此 `setChars`（T0292）和用 `getBytes` 取值（T0314）只在 AL32UTF8 数据库上保留字节。采用（T0323）：Java 只认为驱动在 AL32UTF8 上保留字节（`CobolDatabase.DRIVER_KEEPS`，唯一实测的字符集）；在 JA16SJIS 数据库上按字符发送和取得文本，并拒绝会与 `run` 不同的情况，tests/oracle-sjis 的每个程序在 Java 中与 `run` 相同或被拒绝。
- 已使用（T0292）：在字符集与 NLS_LANG 相同的数据库上，Java 把字节不是 ASCII 的宿主变量文本作为这些字节的 oracle.sql.CHAR 绑定（`CobolDatabase.java` 的 `Bind.sent`、`setChars`）。其日志写出这些字节，语句文本带其码位写出，与 ODPI-C 的日志相同（`dynamic_text_with_other_codes_in_java_guid_372a5104`）。在那里仍拒绝：语句文本中的码位、PL/SQL 块中的宿主变量。
- 已使用（T0314）：CHAR、VARCHAR2 和 LONG 列、RETURNING 的文本（`getReturnResultSet`）以及块和 CALL 的 OUT 绑定变量（`CallableStatement.getBytes`）的 `getBytes`，作为 `Value.chars`；tests/oracle/samecharset-bytes.cbl 在 1521（AL32UTF8）上逐项与 `run` 比较。
- 查找语句文本的字节形式（T0314）：JDBC Developer's Guide 19 和 23（`reference/oracle/jdbc-*`，第 4 章和第 19 章）只有接收 `java.lang.String` 的 `prepareStatement` 和 `prepareCall`，并说所有驱动以 UCS2 处理字符数据（GUID-CFA6BCB6）；没有字节形式的文本，所以在字符集与 NLS_LANG 相同的数据库上，其中的码位仍被拒绝。

<a id="plane16-ja16sjis"></a>

## Pro\*COBOL：JA16SJIS 没有的字符（T0289，2026-12-23）

Oracle 把 JA16SJIS 没有的字符（包括私用平面 15 和 16 的字符）转换为替代字符 X'8148'。Cobaltite 的表也这样做，因此不再为这些平面保留拒绝。

- 先查阅：Database Globalization Support Guide 19 和 23 没有给出 JA16SJIS 的对应表（Table A-4 只列出字符集名），也没有说明补充字符如何转换到它。
- 在 Oracle AI Database 26ai Free 23.26.4（gvenzl/oracle-free:23-slim，AL32UTF8，NCHAR 为 AL16UTF16）上实测，2026-12-23：

| 字符 | `UTL_I18N.STRING_TO_RAW(UNISTR(..), 'JA16SJIS')` | `CONVERT(TO_CHAR(..), 'JA16SJIS', 'AL32UTF8')` |
| --- | --- | --- |
| U+100041（平面 16） | 8148 | 81,48 |
| U+F0000（平面 15） | 8148 | |
| U+1F600（表情符号） | 8148 | |
| U+0E01（泰文，BMP） | 8148 | |
| U+3042（对照） | 82A0 | |
| U+E000（BMP 私用区） | F040 | |

- 平面 16 字符的 `TO_CHAR` 也得到 X'8148'，所以从 AL16UTF16 经数据库字符集的转换结果相同。
- 测试：`characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104`（sql/oracle.rs）通过 JA16SJIS 的连接重复这一测量，并与 Cobaltite 的表比较。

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

## 作为 CALL 实参的 NULL，以及默认上下文中的 SQLROWIDGET（T0023，2026-12-23）

GnuCOBOL 接受 `NULL` 作为 `CALL` 的实参（`-std=cobol85` 和 `xopen` 除外），并为它传递空地址；RM/COBOL 允许它，但没有说明传递什么；Micro Focus、IBM、Fujitsu、Hitachi、ANSI 1985 和 ISO 的手册在 Cobaltite 所支持的格式中都不允许它。Pro\*COBOL 用于 `SQLROWIDGET` 默认上下文的 `NULL` 就是这个空地址，其手册为不接受它的编译器给出了 `BY VALUE` 的 0（[compatibility.md](compatibility.md#作为-call-实参的-null)、[input.md](input.md#sqlrowidget)）。

- Pro\*COBOL Programmer's Guide 10.2，4-26 和 4-27（26ai 的 4.8.1 相同）："To use the default context, pass the figurative constant NULL as the first parameter in the call to SQLROWIDGET"，以及 "If your compiler does not allow using the figurative constant NULL in a CALL statement, you can declare a variable with picture S9(9) COMP VALUE 0 and use that with the BY VALUE clause"：例程得到的是空地址。
- Micro Focus，Visual COBOL 和 Enterprise Developer 4.0 至 11.0 的 HRLHLHPDF804（CALL 语句，日文，`reference/micro-focus/*/HRLHLHPDF804.html`）："literal-3, literal-4 および literal-5 は、表意定数であってはならない"，即语法图（11.0 的 GUID-53ED6D97）中 BY REFERENCE、BY CONTENT 和 BY VALUE 的字面量。Enterprise Developer 2.1 和 Server Express 6.0（英文）："Literal-1, literal-2, and literal-3 cannot be a figurative constant"。同一页：OMITTED "is equivalent to passing a null address"，"identical to BY VALUE 0"。
- Micro Focus，Visual COBOL 11.0 的 HRLHLHCLANU014F004（表意常量）：NULL 和 NULLS 是表意常量，表示不含地址的指针。
- IBM Enterprise COBOL for z/OS 6.4 Language Reference，CALL 语句，318 至 322 页：BY REFERENCE 不接受字面量；BY CONTENT 的 literal-2 为 "A figurative constant (except ALL literal or NULL/NULLS)"；BY VALUE 的 literal-3 为数值字面量、ZERO、一个字符或单字节表意常量（SPACE、QUOTE、HIGH-VALUE、LOW-VALUE）。COBOL for Linux on x86 1.2 Language Reference（SC28-3117-01）相同。
- Fujitsu NetCOBOL 12.2 Language Reference（B1WD-3477-04ENZ0），6.4.6：BY REFERENCE 和 BY VALUE 只接受标识符；BY CONTENT 的 literal-2 "must be a nonnumeric literal, hexadecimal nonnumeric literal, or national nonnumeric literal"。
- ISO/IEC 1989 CD 1.2（2009），8.4.2.10.2：NULL "may be used only as a sending operand in an INITIALIZE or a SET statement; as an argument in a program-prototype format CALL statement, a function-prototype format function activation, or a method invocation; or in a pointer-or-object-reference relation condition"。在那里它 "references a data item of category data-pointer that contains the null address"（8.4.2.10.3）。
- GnuCOBOL 3.2，2026-12-23 用 cobc 实测：`CALL 'CALLEE' USING NULL R`、`BY REFERENCE NULL`、`BY CONTENT NULL` 和 `NULLS`，在 `-std=default`、`mf`、`ibm`、`cobol2014` 和 `rm` 下，被调程序看到其形参的 `ADDRESS OF` 为 NULL。`BY VALUE NULL` 生成带 `*(NULL)` 的 C 代码，gcc 拒绝（"invalid use of void expression"），`-std=rm` 除外。GnuCOBOL 手册中有 `call "CBL_GC_HOSTED" using null "argc"`。
- Hitachi COBOL2002 言語 拡張仕様編，04-70（3021-3-605-60），16.3.2（带 BY VALUE 的 CALL），语法规则 3：`BY VALUE` 的常量是字母数字常量、数值常量或 ZERO，没有 NULL。T0024（2026-12-23）更正：同一本书的 25.4.5 允许 `NULL` 作为 `BY VALUE` 的常量，25.1.4 (e) 也是如此；只有 `BY REFERENCE` 和 `BY CONTENT` 不接受它（[hitachi-call-constants](#hitachi-call-constants)）。
- RM/COBOL Language Reference Manual 第二版（版本 12）：NULL "may only be used in VALUE clauses associated with a pointer data item, in relation conditions involving another pointer item, in the USING phrase of the CALL statement, ..."（p. 26）；不带短语的字面量以 BY CONTENT 传递（p. 282）；CALL 的格式有 BY REFERENCE 和 BY CONTENT，没有 BY VALUE，OMITTED 的操作数 "have a null address"（p. 281）；"A pointer is a 24-byte structure that includes address, offset, and length fields"，取决于实现（p. 145）。以 BY CONTENT 传递的 NULL 在这 24 个字节中是什么没有说明，所以不支持。
- IBM Enterprise COBOL for z/OS 6.4 Programming Guide，"Testing for OMITTED arguments"，p. 567："you can test whether an argument was passed as OMITTED by comparing the address of the corresponding parameter to NULL"；Language Reference 只说 "Indicates that no argument is passed"。
- ANSI X3.23-1985，4.2.2.2.3（IV-10）：表意常量是 ZERO、SPACE、HIGH-VALUE、LOW-VALUE、QUOTE 和 ALL literal（以及符号字符），没有 NULL。
- GnuCOBOL 3.2，2026-12-23 用 cobc 对同一程序的更多实测：`-std=mvs`、`gcos`、`cobol2002`、`bs2000`、`acu`、`realia` 和 `mf-strict`：空地址（`NONE ABCD`；`acu` 和 `realia` 用 `DISPLAY ... UPON SYSOUT`，因为它们的 `DISPLAY` 会打开终端）。`-std=cobol85` 和 `xopen`："'NULL' is not defined, but is a reserved word in another dialect"。`-std=ibm-strict`：`USING NULL R` 传递空地址，`BY CONTENT NULL` 报 "syntax error, unexpected Identifier, expecting CONTENT or REFERENCE or VALUE"，与 IBM 的页面一致；Cobaltite 没有 `ibm-strict` 的规则。
- `compile --dialect gc` 曾拒绝 `01 MY-ROWID SQL-ROWID.`（"not supported: 01 MY-ROWID SQL-ROWID."）：在 GnuCOBOL 中每个没有 VALUE 的数据项都有初始值，而 Pro\*COBOL 的句柄是指针数据项，却被送去用 SPACE 或 ZERO 清空，指针不能接受这些值，而不是像指针那样初始为空。这是 Cobaltite 的缺陷，已在 crates/cobaltite-ir/src/lower.rs 中修复（`is_sql_handle`）；手册没有给这些数据项 VALUE（G 10.2，4-12，E-7）。

<a id="bms-namel-dbcs"></a>
## CICS BMS：含 DBCS 字符的字段的 NAMEL（T0295，2026-12-23）

NAMEL，即输入字段的长度子字段，在这里按字节计数，DBCS 字符的字段也一样。这是从 LENGTH 和 GINIT 推断的：没有页面给出 DBCS 字段中长度子字段的单位（Guide 说 “characters”，但没有区分），而给出字段单位的页面都按字节计数。

- CICS TS 5.3 Application Programming Reference（SC34-7402-00），DFHMDF 的 `LENGTH`：“specifies the length (1-256 bytes) of the field”（第 940 页）；`GINIT`：“the length must be even and is the number of bytes in the string (that is, not the number of DBCS characters)”（第 939 页）；`SOSI`：SO 和 SI “both occupy a single screen position”（第 944 页）。
- CICS TS 5.3 Application Programming Guide（SC34-7401-00），“Formatted screen input”：“The length subfield tells how many characters were sent. A 3270 terminal sends only non-null characters”（第 817 页）。它没有谈到 DBCS 字段；输入子字段是 `LENGTH` 字节的字段。
- Enterprise Developer 11.0（日文），BMS 画面设计器的消息 CASXB0012E：“When PS=8, LENGTH= must be even”（`reference/micro-focus/enterprise-developer-11.0-ja/CASXB0000-CASXB0019-JUMP-OFF.html`）：纯 DBCS 字符的字段，其长度按字节计。

搜索而无结果：

- 在 SC34-7402-00 和 SC34-7401-00 中搜索 DBCS、double-byte、SOSI、PS 和 “length subfield”：没有关于 DBCS 字段中 L 子字段单位的内容。
- CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1，1991）中搜索 DBCS、SOSI 和 “length field”：只有 SOSI 操作数。
- 在 `reference/micro-focus/**` 中搜索含 DBCS、SOSI 或 PS=8 的 DFHMDF 页面（含 DFHMDF 的 31 页）：只有画面设计器的 DBCS 属性页（GUID-74BC8833、GUID-76F77551）、终端类型的 SOSI（HRMTRHCSDS08）和 CASXB 消息。

<a id="procobol-sql-text-not-nls"></a>

## Pro\*COBOL：源代码编码不是 NLS_LANG 字符集时的 SQL 文本（T0301，2026-12-23）

Pro\*COBOL 不会把 SQL 文本从源代码的编码转换过去：Oracle 的页面认为语句使用 NLS_LANG 的客户端字符集，而 Pro\*COBOL 没有任何指定源代码编码的选项。NLS_LANG 为 UTF8 或 AL32UTF8 时，含 ASCII 以外字符的源代码不在 Pro\*COBOL 支持的范围内。其他字符集组合会怎样，没有 Pro\*COBOL 的页面说明。宿主变量按 NLS_LANG 字符集的字节对待，由 Oracle 转换。

- **Pro\*COBOL 与 Unicode。** "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code."（Programmer's Guide 11.1，B28428-03，4-30；11.2 至 23 相同；19，4.9，GUID-E8EED541；26，4.10）。日文 19：「ロケールにUTF8を設定する場合は、ASCIIコードのみを使用してソース・コードを記述する必要があります」。8.0.5 至 10.2 没有。页面说的是 "locale"，不是 NLS_LANG；UTF8 这个名字是 Oracle 的字符集名。
- **语句使用客户端字符集。** "On the client side, the statement is in the client character set, which is determined by the client character set defined in NLS_LANG, or specified in the OCIEnvNlsCreate() call, or predefined as UTF-16 in JDBC. On the server side, the statement is in the database character set."，以及 "When the SQL or PL/SQL statement is transferred from client to the database server, its character set is converted accordingly."（Database Globalization Support Guide 19，E96349-17，"NCHAR String Literal Replacement"，GUID-50BE1BB8；10.2 的 B14225-02 和 23 的页面 G43222-10 相同）。字面量（带不带前缀 N）与语句其余部分是同一字符集。
- **其他产品 Pro\*C/C++。** "Pro*C/C++ does not use the Unicode OCI API for SQL text. As a result, embedded SQL text must be encoded in the character set specified in the NLS_LANG environment variable."（Globalization Support Guide 19，"Pro*C/C++ Programming with Unicode"，GUID-302CBDBC；9.2 的 A96529-01、10.2 的 B14225-02 和 23 的页面有同一句）。9.2、10.2、19、23 的 Globalization Support Guide 都没有提到 COBOL；Pro\*COBOL 的 SQLLIB 也一样，这是推断。
- **NLS_LANG 只是标明，不做转换。** "The character set defined with the NLS_LANG parameter does NOT CHANGE your client's character set. It is used to let Oracle know what character set you are USING on the client side, so Oracle can do the proper conversion."（Oracle，NLS_LANG FAQ）。与数据库字符集相同时 "character set validation or conversion may not be performed. This can lead to corrupt data"（Globalization Support Guide 19，GUID-372A5104）。
- **宿主变量。** 4.9.7 "Working With New Options" 的表中，PIC X 的 "character set of host variables" 是 NLS_LANG；NLS_NCHAR 已设置且 CHARSET_PICX=NCHAR_CHARSET 时为 NLS_NCHAR（Programmer's Guide 19，GUID-1AEFC772）。CHARSET_PICX："the PIC X bind or define buffer is converted according to server-side Database Character Set"（19，14.7.4，GUID-580951D4；CHARSET_PICN 14.7.5，GUID-974C52A4）。没有页面把宿主变量从源代码编码转换；VALUE 字面量就是 COBOL 编译器从源代码字节得到的内容。
- **选项。** 第 14 章的选项（19：ASACC 至 XREF，含 CHARSET_PICX、CHARSET_PICN、NLS_LOCAL、PICX、PICN_ENDIAN）没有指定源代码编码的；NLS_LOCAL 讲的是多字节宿主变量的空格填充（14.7.35）。Pro\*COBOL 没有 NLS_CHAR（那是 Pro\*C 的）。
- **查过但没有结果。**
  - Programmer's Guide 8.0.5、9.2、10.2、11.1、11.2、12.1、12.2、19、26（`reference/oracle/` 中的 PDF）和日文 19 的 HTML，搜 NLS_LANG、Globalization、character set、Unicode、code page、source、convert：只有上述页面。4.8 "Globalization Support"（GUID-77DA3012）说 NLS_LANG 的字符集 "specifies the encoding scheme used for the terminal"；4.9.2（GUID-B1D97B84）只给出 N'...' 的写法。
  - Globalization Support Guide 19 "Supporting Multilingual Databases with Unicode"（https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/supporting-multilingual-databases-with-unicode.html）：没有关于预编译器的内容。
  - OCI Programmer's Guide 19 "OCI Programming Basics" 和 "Statement Functions"（`lnoci/OCI-programming-basics.html`、`lnoci/statement-functions.html`）：OCIStmtPrepare2 只给语句文本和长度，没有字符集。
  - "Programming with Unicode" 的 26 版 URL（`.../26/nlspg/programming-with-unicode.html`）返回与 23 版 URL 相同的字节。
  - 2026-12-23 的网络搜索："Pro*COBOL NLS_LANG source code character set embedded SQL text Shift-JIS" 和「Pro*COBOL ソースコード 文字コード NLS_LANG 埋込みSQL 変換 SJIS UTF8」：只有 Programmer's Guide、Micro Focus 关于 COBLANG 的页面和 NLS_LANG FAQ。My Oracle Support 需要登录，没有尝试。
- **页面位置。** 保存在 `reference/oracle/dl-nls/`：`programming-with-unicode-19.html`、`-23.html`、`-10.2.htm`、`-9.2.htm` 和 `faq-nls-lang.html`（来自 https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html、23 的同一地址、https://docs.oracle.com/cd/B19306_01/server.102/b14225/ch7progrunicode.htm、https://docs.oracle.com/cd/B10501_01/server.920/a96529/ch6.htm 和 https://www.oracle.com/database/technologies/faq-nls-lang.html）。
- **对 Cobaltite 的意义。**
  - 不要把 SQL 文本从源代码编码转换成 NLS_LANG 字符集：没有页面这样做。
  - NLS_LANG 为 UTF8 或 AL32UTF8，而来自另一编码源代码的语句含 ASCII 以外的字符：拒绝，引用 GUID-E8EED541（及 GUID-302CBDBC）。
  - 其他组合（例如 EUC 源代码与 NLS_LANG JA16SJIS）：语句被当作 NLS_LANG 字符集的字节（GUID-50BE1BB8），所以把源代码字节标为该字符集发送是页面所描述的；但在该字符集中无效的文本，哪里都没有描述。两个字符集不同时拒绝非 ASCII 的语句文本，是稳妥的解读。
  - 宿主变量：字节原样传递，标为 NLS_LANG 字符集（GUID-1AEFC772），与 T0251 相同。

<a id="characters-written-as-another"></a>

## 代码解码成另一个字符的字符：¥、‾、− 和 ISO-2022-JP 的半角片假名（T0313，2026-12-23）

编码器给出的代码解码后变成另一个字符的，Cobaltite 不为它写出代码：Shift_JIS 和 EUC-JP 中的 ¥（U+00A5）、‾（U+203E）和 −（U+2212），ISO-2022-JP 中的 − 和半角片假名（[input.md](input.md#characters-written-as-another)）。COBOL 手册都未提及这些字符，编码标准提到了。

- WHATWG Encoding Standard，2026-12-21 版（`reference/whatwg/encoding-standard.html`），12.3.2 "Shift_JIS encoder"："If codePoint is U+00A5 (¥), then return byte 0x5C. If codePoint is U+203E (‾), then return byte 0x7E. … If codePoint is U+2212 (−), then set it to U+FF0D (－)." 12.1.2 "EUC-JP encoder" 有同样的三步。解码器（12.1.1、12.3.1）把 ASCII 字节返回为同值的码点，因此 X'5C' 是 U+005C，X'7E' 是 U+007E；X'817C' 和 X'A1DD' 是 U+FF0D（index jis0208）。
- 同一标准的 12.2.2 "ISO-2022-JP encoder"：¥ 和 ‾ 是 Roman 状态（JIS X 0201）的 X'5C' 和 X'7E'，其解码器读回 ¥ 和 ‾；− 在那里也被换成 U+FF0D，半角片假名（U+FF61 至 U+FF9F）被换成 index ISO-2022-JP katakana 的码点，即 JIS X 0208 的全角片假名（ｱ 换成 ア，U+30A2），因为它没有 JIS X 0201 片假名的状态。
- Microsoft CP932 to Unicode table 2.01，1998-04-15（unicode.org `Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP932.TXT`，`reference/unicode/vendors/CP932.TXT`）：0x5C 是 U+005C，0x7E 是 U+007E，0x817C 是 U+FF0D；U+00A5、U+203E 和 U+2212 不在任何一行。
- Java 运行时原本就只有其解码器的代码（`Cobol.codesOf`，供 `bytesIn` 和类库的名字使用），所以拒绝这三个字符，而 cobaltite-core 的 `encode_with` 写出 X'5C'、X'7E' 和 X'817C'（T0311 发现）。修改的是 core；现在 Rust 和 Java 的字节一致。
- 未采用：unicode.org 已废弃的 JIS X 0208 Shift_JIS 表（`OBSOLETE/EASTASIA/JIS/SHIFTJIS.TXT`），它把 X'5C' 读成 ¥（JIS X 0201 罗马字）。Cobaltite 按 WHATWG 标准（即 CP932 的映射）解码 Shift_JIS，只在它所用的解码器能回到该字符时才写出代码。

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
  - GnuCOBOL：在 [tools/screens](../../tools/screens/README.md) 中用 cobc 3.2 实测，见 [compatibility.md](compatibility.md#gnucobol-的屏幕)；这里没有重新实测。
- **搜索无结果。**
  - `reference/micro-focus/**`（所有版本，英文和日文）中搜索 "replacement mode"、"replace mode"、"overtype"、"insert mode"、"auto-restore"、"restore buffer"、"retype buffer"、置換編集、自動復元、復元バッファ、再入力バッファ：只有上述页面；这里的 Visual COBOL 10.0 和 11.0 英文页面不包括 Adis 各书；Net Express 3.0 和 3.1 的 `fhdfed.htm` 以及 Server Express 5.0 的 `rhsqst13.htm`、`rhsqus03.htm` 讲的是编辑器和 SQL 工具。
  - Visual COBOL 11.0 日文版的 BKCICIADCFS023 原本不在 `reference/` 中；从 https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/BKCICIADCFS023.html 获取（200，与 8.0 的副本字节相同）。
  - `reference/` 中的 ACUCOBOL-GT 8.1.3 Reference Manual、九个富士通 PDF 和其他日立 PDF：没有 Backspace。
- **对 Cobaltite 的意义。** T0320 之前，`run` 在 `--dialect MF` 下放回 `ACCEPT` 开始时字段在该位置的字符，在 Delete 或清除之后、在用光标键移到的位置覆盖输入之后以及插入模式下与 Adis 不同。T0320 起它按上文保留恢复缓冲区和溢出缓冲区；页面未说明之处采用的解读和拒绝的情形见 [compatibility.md](compatibility.md#micro-focus-的屏幕)。

<a id="procobol-orasfnmc-bytes"></a>

## Pro\*COBOL：ORASFNMC 中文件名的字节（T0319，2026-12-23）

没有任何 Pro\*COBOL 页面说明 ORASFNMC 以哪些字节保存文件名。Cobaltite 取文件名在源程序编码中的字节（与字面量相同），在字符之前截断；字符没有码位或有多个码位时，字段标为无法得知（[input.md](input.md#oraca)）。

- **手册的说法。**「This string field holds the filename. At most, the first 70 characters are stored.」，ORASFNML「holds the length of the filename stored in ORASFNMC」（Programmer's Guide 19，E96466-02，8.4.5.9，8-23）；Figure 8-3（8-20）中为 PIC X(70)。日文版 19（F16159-02，`error-handling-and-diagnostics.html`）：「先頭から最長70文字分が保存されます」。
- **为什么不是 NLS_LANG。** 这是预编译的文件的名字，SQLLIB 填写 ORACA 时只有生成的程序含有它；不涉及数据库的数据，也没有页面把程序自己的数据转换为 NLS_LANG。
- **查过但没有结果。** Programmer's Guide 19（英文 PDF 和日文 HTML）：「ORASFNM」「filename」「file name」「INAME」「NLS_LANG」；没有提到保存这个名字的生成代码及其编码。

<a id="acu-window-characters"></a>

## Micro Focus：ACUCOBOL-GT 窗口语法的字符与颜色（T0034，2026-12-23）

ACUCOBOL-GT 的手册说明了 `DISPLAY WINDOW` 的颜色如何作用于窗口中的语句，但没有说明 `BOXED`、`DISPLAY LINE`、`DISPLAY BOX` 和 `SHADOW` 用哪些字符画：这些交给终端和 ACUCOBOL-GT 运行时的设置，而 Micro Focus 没有这些设置。这些字符仍然拒绝（[compatibility.md](compatibility.md#micro-focus-的屏幕)）。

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
- **结论（T0330，2026-12-23）。** 按这些页面执行：窗口的颜色和亮度用于清除窗口，并作为其中语句的默认值，窗口中的窗口继承它们；REVERSED 交换窗口中每条语句的颜色，语句自己给出的也交换（"every ... statement"）。拒绝：带 REVERSED 的窗口中的 REVERSE-VIDEO 和任何亮度，以及 WITH COLOR 中的反显、下划线、闪烁和白色背景（25 或 256）。见 [compatibility.md](compatibility.md#the-screen-of-micro-focus)。
  - 为什么适用 ACUCOBOL-GT 的规则：Micro Focus 把这一语法称为 ACUCOBOL 的语法（"Your COBOL system provides some support for ACUCOBOL windowing syntax"，Server Express 4.0 SP2 的 uiwnsy；Visual COBOL 11.0 的书 "ACUCOBOL-GT window syntax"，BKUIUIWNSY）。Micro Focus 的页面说法不同时以它为准：WITH COLOR 中的 0 是默认运行时系统属性，即黑底白字（BKUIUIWNSYS003F003；Server Express 4.0 SP2 的 uidatt），而不是当前窗口的颜色（第 6-26 页，规则 3）。
- **搜索但没有结果。**
  - ACUCOBOL-GT 8.1.3 User Interface Programming（Book 2）：只有图形控件（BAR、FRAME、边框样式），没有文本模式窗口的字符。
  - `reference/acucobol/` 中 extend 9.0 到 10.2 的发行说明：BOXED 只涉及输入字段（9.2.3 的 ECN-4274；9.2.1）。
  - Wayback Machine 中 `supportline.microfocus.com/documentation/books/acu/813/` 的列表：PDF 只有 Reference Manual、Appendices 和 User Interface Programming。
- **已下载。** `reference/acucobol/acucobol-gt-8.1.3-appendices.pdf`。

<a id="ibm-6-5-manuals"></a>
## IBM Enterprise COBOL 6.5：手册，以及相对 6.4 的变化（T0013，2026-12-23）

Enterprise COBOL for z/OS 6.5（2025）的英文迁移指南（GC27-8715-04，2026 年 5 月 31 日更新版）和日文语言参考（© 1991, 2025）现在都在 `reference/ibm/` 中，均取自 Wayback Machine。英文语言参考（SC27-8713-04）无法用程序取得。保留字与 6.4 相同；上下文相关字增加了三个。

- **文件的来源。** `publibfp.dhe.ibm.com/epubs/pdf/igy6lr50.pdf`、`igy6mg50.pdf` 和 `igy6pg50.pdf` 返回 404（6.4 的文件名是 `igy6lr40` 等）。`www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`、`mg.pdf`、`pgmvs.pdf`、`download/cobolv6r5_en.zip` 和 `Local_build_files/pdfversion.html` 对 curl 返回 “IBM notice” 页面（HTTP 403）。IBM Support 页面 “Enterprise COBOL for z/OS documentation library”（`ibm.com/support/pages/node/611415`）列出了这些地址，并写明语言参考为 SC27-8713-04。
- **Wayback Machine，2026-12-23。** 有 `docs/en/SS6SG3_6.5/pdf/mg.pdf`（2026-06-07）、`pgmvs.pdf`、`msg.pdf` 和 `Ent_COBOL_zos_6_5_LPS.pdf`，以及 `docs/ja/SS6SG3_6.5/pdf/` 下的 `lrmvs.pdf`（2026-06-08）、`mg.pdf`、`pgmvs.pdf`、`cg.pdf`、`perfguide.pdf` 和 `msg.pdf`。没有英文的 `lrmvs.pdf`（`SS6SG3_6.5` 和 `SS6SG3_6.5.0` 下都没有），也没有文档的 zip。6.5 下的日文 `mg.pdf` 是 6.4 的迁移指南（GC27-8715-03，2022），没有保留。编程指南没有下载。
- **变更摘要只写到 6.4。** 6.5 迁移指南的 “Summary of changes”（pp. xvi-xvii）和在线 6.5 语言参考的同名页面（`SS6SG3_6.5/lr/rlsummvs.html`，用 web fetch 读取）只列出 6.4 及其 PTF。6.5 新增的内容在页面 “What's new in Enterprise COBOL for z/OS 6.5 and COBOL 6.5 with PTFs installed”（`SS6SG3_6.5/new/sum.html`，用 web fetch 读取）。

6.5 在语言上新增的内容，页码为日文语言参考（2025）的页码：

- `TYPEDEF` 和 `TYPE` 子句，即用户定义类型（p. 65；`TYPEDEF` p. 242，`TYPE` pp. 243-244）。`TYPEDEF ... STRONG` 和限定类型的指针随 PTF PH73209（2026 年 9 月）加入，只在在线文档中。
- 用 `::` 从最高层向下限定，如 `Move space to A::B::C`（pp. 49-50、69-76），索引名也可以，如 `Set mytab2::idx1 to 7`（p. 79）。
- `PROCEDURE DIVISION USING` 中 `BY REFERENCE` 之后的 `OPTIONAL`（pp. 267、269），以及省略实参条件 `data-name-1 IS [NOT] OMITTED`（p. 291）。
- `JSON GENERATE` 的 `COUNT BYTES identifier-11`（pp. 379、383）。
- `FUNCTION ULENGTH` 的两个可选实参（pp. 669-670）。
- VSAMDB 文件，即 VSAM 中的 JSON 文档（pp. 142-146 以及各文件语句）。
- 只在在线文档中、晚于日文版的 PTF：指令 `PUSH` 和 `POP`（PH73031），UTF-8 与数值项的 `MOVE` 和比较（PH69556）。
- 编译选项，不是语法：`ARCH(15)`，去掉 `ARCH(10)`，默认 `ARCH(11)`；`TUNE` 相同（迁移指南 p. 187）；`SMARTBIN(NAMES|NONAMES)`；`ADATA(EMBEDDED|SEPARATE)`（PH70635）；`TERM(SOURCELINE)`（PH72005）。`cjbuild` 向数据集输出 DLL 时不再加 “LIB” 前缀（迁移指南 p. 189）。

保留字，6.4 与 6.5 的比较：

- **保留字表没有变化。** 6.4 语言参考（SC27-8713-03，Table 83，pp. 761-778）的 61 个潜在保留字和 52 个仅标准保留字，与在线 6.5 页面 “Reserved words”（用 web fetch 读取）相同。日文 6.5 语言参考（pp. 773-787）中能读出的行列相同；有 49 行的单词用了 pdftotext 没有 CMap 就读不出的字体，其数目与日文版缺少的 6.4 单词数相同。
- **`TYPEDEF` 在 6.5 中仍是潜在保留字**，尽管 6.5 已有该子句：日文语言参考 p. 786、在线页面，以及迁移指南，其中 `TYPEDEF` 和 `::` 为 RFD，即 “reserved for future development”（附录 B，pp. 295 和 298）。`TYPE`、`OPTIONAL` 和 `OMITTED` 在 6.4 中已是保留字。`STRONG` 不在表中。
- **上下文相关字。** 6.4（Table 84，p. 779）有 18 个。日文 6.5 版（p. 788）增加了 `IGNORING`（`JSON PARSE`）；在线页面还增加了 `CODEPAGE`（`ENCODING` 短语）和 `STRONG`（`TYPEDEF` 子句）。`CODEPAGE` 和 `IGNORING` 在 6.4 版的语法中已有，只是没有列入表中。

查过但没有结果：在上述地址，以及 Wayback Machine 中 en、de、zh、es、it、ko、pt-br 和 zh-tw 各语言版本下查找英文 6.5 语言参考（fr 时存档服务离线）。

<a id="national-items-of-other-dialects"></a>

## 其他方言：国家字符、DBCS 和 PIC U 数据项（T0042，2026-12-23）

NetCOBOL、COBOL2002、ILE COBOL、ACUCOBOL-GT、RM/COBOL、ISO 草案和 Enterprise COBOL 6.4 的手册回答了国家字符、DBCS 和 `PIC U` 数据项采用哪种编码；结论见 [compatibility.md](compatibility.md#其他方言的国家字符和-dbcs-数据项)。有两点仍不明确。

- **在 `reference/` 中阅读并得到答案的。**
  - NetCOBOL：Language Reference 12.2（B1WD-3477-04ENZ0），1.2.3.4、1.2.4、4.2.3.4、5.4.4、5.4.9 和 6.3.4；User's Guide V13.0 Windows（B1WD-3698-01Z0），6.2.3、6.2.4、6.3、A.3.14、A.3.36、A.3.42 和 M.4.1。
  - COBOL2002：言語 拡張仕様編 04-70（3021-3-605-60），1.2、1.2.1、表 1-1、1.6.4、1.6.5、24.3.5 和 25.5.1；使用の手引 手引編（3021-3-602-50），第 27 章。
  - ILE COBOL Language Reference 7.3（SC09-2539-09），pp. 7–11、34、180、186 和 240。
  - ACUCOBOL-GT 8.1.3 Reference Manual（p. 5-52）和 Appendices（B-10、B-11、H-44、H-107）；extend 9.0 至 10.2 的发行说明（10.1 的 ECN-4363）。
  - RM/COBOL 12 Language Reference（pp. 124、140）和 User's Guide（p. 374）。
  - ISO/IEC FCD 1989:2001 和 2009 年的 CD 1.2，8.1.1。
  - Enterprise COBOL 6.4 Language Reference，pp. 7–8，以及 Programming Guide，CODEPAGE，pp. 353–354；拒绝 `PIC U` 时（T0333）引用 Language Reference 的 p. 176（每字符 4 字节）、p. 195（`DYNAMIC LENGTH`）和 p. 207（`BYTE-LENGTH`）。
  - ANSI X3.23-1985（FIPS PUB 21-2），5.9.4，p. VI-29：数据有五种类别，其中没有国家字符（T0333）。
- **下载的。** NetCOBOL V12.2 User's Guide Linux(64)，J2UL-2305-03Z0，来自 resources.global.fujitsu（200，PDF），用于 Linux 上 `ENCODE` 的默认值；保存为 `reference/fujitsu/j2ul-2305-03z0.pdf`。同一文件在 software.fujitsu.com 和 www.fujitsu.com/jp 返回的是 Vercel 安全检查页面而不是 PDF，Wayback Machine 没有快照（`2024id_`）。
- **查过但没有结果。**
  - ACUCOBOL-GT：在 8.1.3 的 Reference Manual 和 Appendices 中查「national」「PIC N」「DBCS」「double-byte」「UTF-16」：没有国家字符数据项。www.microfocus.com 上 extend-acucobol 9.2.5 的页面（BKRFRFDATAS043、BKUSUSCOMPUS2.2.10）重定向后返回「Access Denied」；网络搜索没有找到 docs.rocketsoftware.com 上关于 ACUCOBOL-GT 国家字符数据项的页面。
  - RM/COBOL 12：在 Language Reference 和 User's Guide 中查「national」「PIC N」「unicode」「UTF-16」：只有 TERM-ATTR 的终端 DBCS。
  - COBOL2002：不指定 `-UniObjGen` 和 `-JPN,V3JPNSpace` 时的国家字符空格只由 24.3.5 的示例给出，而该选项的说明还提到 `-CompatiV3`；1.2.1 和表 1-1 只对 `-UniObjGen` 给出它。AIX 的 EUC 环境下 `PIC N` 的编码没有给出（25.5.1 只列出函数）。标准仕様編不在 `reference/` 中（见上文 [Hitachi：標準仕様編](#hitachi-functions)）。
  - Hitachi 和 Fujitsu：`reference/` 中它们的手册都没有 `PIC U`。

<a id="ja16sjis-round-trip"></a>

## Pro\*COBOL：Shift-JIS 各表不一致的 JA16SJIS 编码，以及不是字符的字节（T0328，2026-12-23）

数据库为 JA16SJIS、NLS_LANG 也为 JA16SJIS 时，Oracle 原样保存每个字节，连不是字符的字节也一样，`run` 和编译后的程序也如此；Java 拿到的是服务器转换成 UTF-8 的结果，所以拒绝无法知道的值，但看不到文本末尾被丢掉的首字节。

- 先查的是 Database Globalization Support Guide 19（E96349-17），已保存到 `reference/oracle/dl-nls/`：
  - 表 A-4 "Recommended ASCII Database Character Sets"（GUID-9529D1B5）：JA16SJIS 是 "Shift-JIS 16-bit Japanese"，MB、ASCII、UDC；JA16SJISTILDE 是 "The same as JA16SJIS except for the way that the wave dash and the tilde are mapped to and from Unicode"。23 版的指南相同。
  - 附录 A 的 "Character Sets"（GUID-344E34CA）："Oracle Database does not document individual code page layouts"，字符集合与码位要看 Oracle Locale Builder。所以 X'815F'、X'817C'、X'8191'、X'8192'、X'81CA' 的映射不在任何指南里，是实测的（`sql/nls.rs`，T0251）。
  - "Character Sets with User-Defined Characters"（GUID-EB114CE0）：Shift-JIS 为用户定义字符保留 1880 个码位，X'F040' 到 X'F9FC'（表 12-1），JA16SJIS 有 1880 个（表 12-2）；"User-Defined Character Cross-References Between Character Sets"（GUID-F40ADCD2）："the Shift-JIS UDC value F040 and the IBM Host UDC value 6941 are mapped to the same Unicode PUA value E000"。
  - "Data Conversion for Thin Drivers" 的表 7-6（Programming with Unicode，GUID-B53EF51C）：数据库字符集不是 US7ASCII、WE8ISO8859P1、WE8DEC、WE8MSWIN1252 时，CHAR 数据 "conversion between the UTF-16 encoding of a Java string and UTF-8 happens in the thin driver. Then, conversion between UTF-8 and the database character set happens in the database server."
- 在 JA16SJIS 的 Oracle AI Database Free 23.26.4（`tools/oracle-db.sh` 的 1522 端口）上实测，每个编码分别用 `UTL_RAW.CAST_TO_VARCHAR2` 和宿主变量写入，再取回（tests/oracle-sjis 的 `round-*`、`invalid-*`）：

| 字节 | 保存 | `run`、编译 | JDBC getString | Java |
| --- | --- | --- | --- | --- |
| 8160 815F 817C 8191 8192 | 相同 | 相同 | U+301C U+FF3C U+FF0D U+FFE0 U+FFE1 | 相同字节 |
| F040 F9FC | 相同 | 相同 | U+E000 U+E757 | 相同字节 |
| 81CA | 81CA | 81CA | U+FFE2 | 拒绝：还有 X'EEF9'、X'FA54' |
| 8540 | 8540 | 8540 | U+FFFD U+0040 | 拒绝 |
| 81AD | 81AD | 81AD | U+FFFD | 拒绝 |
| 8220 | 8220；从宿主变量写入为 82，空格被去掉（PICX=VARCHAR2） | 相同 | U+FFFD | 拒绝 |
| EAA7 | EAA7 | EAA7 | U+4953 | 拒绝 |
| 4182 | 4182 | 4182 | U+0041 | X'4120'：尚未支持 |
| 82 | 82 | 82 | NULL | 尚未支持 |

- JDBC 拿到的字符与 `sql/nls.rs` 用 UTL_I18N 取得的一致：测过的编码中，CP932 与 JA16SJIS 只有 X'8160' 不同。
- 缺陷：服务器转换成 UTF-8 时丢掉文本末尾的 JA16SJIS 首字节，单独一个时给出 NULL，Java 从拿到的值里看不出来；上表的 Java 列是 T0328 时的情况。现在查询从服务器取得所存的字节（T0337），宿主变量的文本作为 `UTL_RAW.CAST_TO_VARCHAR2` 中的 RAW 发送（T0350），所以 `invalid-*` 在 Java 中与 `run` 相同，tests/oracle_sjis.rs 的 `JAVA_NOT_YET` 为空。RETURNING 和块在宿主变量中返回的值也按其字节取得（DUMP、UTL_RAW.CAST_TO_RAW，T0353）；包装够不到的 LONG 列、游标变量的列、块返回的宿主表和带文本的 CALL 被拒绝，因为驱动只按字符给出它们（[java.md](java.md)）。
- 测试：`two_codes_of_one_character_in_ja16sjis` 和 `jdbc_gets_what_the_server_converts_guid_b53ef51c`（apps/cobaltite-cli tests/oracle_sjis.rs）。

<a id="hitachi-call-constants"></a>

## 日立 COBOL2002：作为 CALL 实参的常量（T0024，2026-12-23）

標準仕様編 的 CALL 语句（10.8.4）仍然无法获得，但 拡張仕様編 的 25.4.5 说明了 CALL 接受哪些常量：`BY CONTENT` 和 `BY VALUE` 接受，`BY REFERENCE` 不接受，`NULL` 只用于 `BY VALUE`。以前的理解（常量只在 `BY VALUE` 中、没有 `NULL`，依据 16.3.2）是错的。结论：[compatibility.md](compatibility.md#constants-as-arguments-of-call-in-cobol2002)。

- **找到的。**
  - 04-70 的言語 拡張仕様編（3021-3-605-60），25.4.5「CALL 文の引数指定の拡張」，p. 502：格式中 `定数3` 在 `BY CONTENT` 下，`定数4` 在 `BY VALUE` 下；语法规则 1「定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数 NULL も指定できる」；一般规则 3：`定数3` 以 `[BY REFERENCE]` 接收，「(a) 英数字定数：指定した定数と同じ長さの項目 (b) 数字定数／表意定数 ZERO：4 バイトの 2 進項目 (c) 浮動小数点定数：USAGE COMP-2 の項目」。它引用「標準仕様編 10.8.4 CALL 文」。
  - 3021-3-605-40（p. 426）和 -50（p. 503）的 25.4.5，3020-3-D45-Q0（2017；PDF 和 HTML 页 GD450550，图 ZU352700.GIF）的 26.4.5，3020-3-D45-J0（2013；HTML 页 GD450532，同一个图重新绘制）的 24.4.5，文字相同。
  - 25.1.4 表意定数（POINTER 項目），一般规则 1 (e)：NULL 可以写在「CALL 文，INVOKE 文の BY VALUE に指定する定数」中（04-70 p. 484；-Q0 的 26.1.4，GD450535；-J0 的 24.1.4，GD450517）。
  - 使用の手引 手引編 3021-3-602-50，17.1.3 (2)「CALL 文での定数指定の引数」，pp. 345-346，-30 和 -40 相同：「数字定数，および ZERO は 4 バイトの 2 進形式」「浮動小数点数字定数は，倍精度浮動小数点形式」「AIX(32)，Linux(x86)の場合，NULL はポインタ（4 バイト 2 進形式）」「AIX(64)，Linux(x64)の場合，NULL はポインタ（8 バイト 2 進形式）」；表 17-1 说明每种常量可以对应哪些接收数据项，`NULL` 为索引、地址和指针数据项。该页只讲 `BY VALUE`，也没有给出 Windows 上 `NULL` 的大小。
  - 3020-3-D45-Q0 中引用 10.8.4 的其他页只补充了：USING 中的浮点数据项（6.8.2 (3)）、19 至 38 位的数据项（21.9.5、21.11.2）、动态长度数据项（22.6.2）、OLE 对象（18.4 (2)）、程序名（26.1.6）、`NULL`（26.1.4），以及 `-UscoreStart` 下以下划线开头的常量（26.4.6）。使用の手引 引用 10.8.4 (3) 只是为了 CALL 中的异常。
- **查过但没有结果**（找 10.8.4 本身）：
  - `reference/hitachi/`（七个 COBOL2002 PDF）的全部文字，找「10.8.4」：只有上面的引用。
  - 网络搜索，2026-12-23：「COBOL2002 言語 標準仕様編 CALL文 10.8.4」「site:itpfdoc.hitachi.co.jp COBOL2002 CALL文 BY CONTENT 定数」「"標準仕様編" COBOL2002 日立 CALL文 PDF」「日立 COBOL85 言語 マニュアル CALL文 itpfdoc」「itpfdoc.hitachi.co.jp manuals link cobol_CDRM」：只有 拡張仕様編、使用の手引 和 ユーザーズガイド 的各版本。
  - https://itpfdoc.hitachi.co.jp/manuals/link/cobol_CDRM3203A0/，一张 CD-ROM 的文件：只知道 `WUSERS2/c3D4290.PDF`（使用の手引 手引編 3000-3-D42-90，2011，UNIX；其文字层没有可用的日文）；该文件夹回答 302，转到一个回答 401 的列表。猜测的名字（`WUSERS1`、`WUSERS3`、`WLANG`、`WSTD`、`WEXT`、`WGRAM`、`WREF` 等，配 `c3D40`…`c3D45` + `90`）：404。Wayback CDX 中 `itpfdoc.hitachi.co.jp/manuals/link/`：`cobol_CDRM3203A0` 下只有那个 PDF 和 `WUSERS2.epub`。
  - https://itpfdoc.hitachi.co.jp/manuals/3000/ 下 3000-3-D40、D41、D43 和 D44 的 PDF（版本 10 至 90 和 A0 至 M0）：404。
  - 2026-12-17 和 -18 对 標準仕様編 的搜索（[hitachi-functions](#hitachi-functions)）没有重复。
- **下载的。** `reference/hitachi/3020-3-d45-j0/` 和 `3020-3-d45-q0/`：上面的 HTML 页及其图，以及目录页 GD450001。
- **对 Cobaltite 的意义。** 已在 T0339 中完成：`calls.numeric-literals = "hitachi"` 接受 `BY CONTENT` 的常量，拒绝 `BY REFERENCE` 的常量；`calls.null-arguments = "pointer-by-value"` 只在 `BY VALUE` 中接受 `NULL`，理由引用 25.4.5（[compatibility.md](compatibility.md#constants-as-arguments-of-call-in-cobol2002)）。表 17-1 随后从 3021-3-602-50 渲染后的第 345-346 页读取，因为其文本层没有日文。

<a id="ibm-numcheck-arith-extend-gnucobol-callfh-remove"></a>

## IBM 带 ABD 的 NUMCHECK 与 ARITH(EXTEND) 下的浮点，GnuCOBOL 的 CALLFH 与 REMOVE（T0047，2026-12-23）

带 `ABD` 的 `NUMCHECK` 仍被拒绝，二进制数据项和区位、压缩十进制数据项都是如此；`ARITH(EXTEND)` 下的浮点只在手册使其与 `ARITH(COMPAT)` 相同之处执行。GnuCOBOL 中单独的 `CALLFH` 和 `CALLFH"EXTFH"` 被接受，其他处理程序和 `REMOVE` 仍被拒绝（[compatibility.md](compatibility.md#options-in-the-source)）。

- **NUMCHECK，手册所说。** 6.4 版 Programming Guide（SC27-8714-03）的 "NUMCHECK"，第 388-392 页：检查 "sending data items"，在每条语句使用数据之前；ZON、PAC、BIN（"similar to ON SIZE ERROR" 的代码，不含 COMP-5）、ALPHNUM、LAX、MSG 和 ABD；编译时发现无效的检查给出 "a compile-time error-level message"，且 "the check is removed regardless of whether MSG or ABD is in effect"；"There may be fewer messages at higher OPT levels"（第 389 页）。"Checking for incompatible data"，第 53-54 页：类别测试也按 NUMPROC 检查符号。
- **NUMCHECK，6.4 版 Migration Guide（GC27-8715-03）。** 第 xl 页（6.3 的变更）："invalid data found at compile time will produce a compile-time error message and the check will be removed"；第 172 页相同；第 xli 页的 PH08642（去掉多余检查，部分在编译时进行）、PH11667（TRUNC(BIN) 下的 BIN）。没有给出异常终止的 IGZ 消息。
- **NUMCHECK，没有说明的。** 下标、引用修饰符、DISPLAY 或比较的操作数、OCCURS DEPENDING ON 的对象、PERFORM TIMES 或 VARYING、SET 或 GO TO DEPENDING ON 是否是 "sending data item"；编译器在编译时发现并去掉哪些检查。检索过：6.4 版和 6.2 版 Programming Guide（SC27-8714-01）、6.4 版 Language Reference（没有 NUMCHECK）、6.4 版和 6.5 版 Migration Guide（GC27-8715-04）、6.4 版 Performance Tuning Guide（SC27-9202-02，第 22 页："IS NUMERIC class tests ... whenever a numeric data item is used as a sender"）。
- **ARITH(EXTEND)，手册所说。** 6.4 版 Programming Guide 第 794-800 页的 "Intermediate results and arithmetic precision" 和 "Floating-point data and intermediate results"：扩展模式下，"if all receivers and operands are COMP-1 data items and the expression contains no multiplication or exponentiation operations" 时用单精度，都是 COMP-1 或 COMP-2、至少一个 COMP-2 且没有这些运算时用长精度，"in all other cases, extended precision"；兼容模式下同一条件用单精度，否则用长精度。因此这两种情况在两个选项下计算相同，Cobaltite 执行它们。
- **ARITH(EXTEND)，没有说明的。** 扩展精度的每次运算保留多少位十六进制数字、如何舍入；定点接收项得到多少位数字（"Conversions and precision" 只给出 COMP-1 的 9 位和 COMP-2 的 18 位）；扩展精度下浮点函数的结果。检索范围同上；Principles of Operation（SA22-7832-13）描述指令，不说明编译器使用哪些指令。
- **GnuCOBOL 的 CALLFH，用 cobc 3.2 实测**（Windows MSYS2 版）：对 `$SET CALLFH`、`CALLFH"EXTFH"`、`CALLFH(EXTFH)`、`CALL-FH "EXTFH"` 和 `>>SET CALLFH"EXTFH"`，`cobc -C` 不生成任何 `cob_extfh_*` 调用，与没有时相同，`-fcallfh=EXTFH` 也一样；`CALLFH"MYFH"` 和 `CALLFH"extfh"` 会在每个 OPEN、WRITE、READ 和 CLOSE 时调用该程序（`cob_extfh_open (MYFH, …)`），没有它时链接失败。`NOCALLFH` 不会撤销之前的处理程序。GnuCOBOL 3.2 手册只有 "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module"；测试套件（`run_file.at`）用 `-fcallfh=EXTFH` 编译，"back to our own EXTFH entry point"，也用 C 处理程序 `TSTFH`。
- **GnuCOBOL 的 REMOVE，用 cobc 3.2 实测。** 任何 `$SET REMOVE`（"TITLE"、(TITLE)、非保留字；`-std=default`、`mf`、`ibm`）在 Windows 上使 cobc 以状态 127 结束且没有消息，在 Linux（EC2 版）上给出 "unknown (signal)" 和浮点异常。手册没有描述 REMOVE（只有 `-fno-reserved=word`）；`syn_misc.at` 称该形式有效，但所在测试因其他行而编译失败。

<a id="jdbc-stored-bytes-ja16sjis"></a>

## Java 中的 Pro\*COBOL：在 JA16SJIS 数据库上用 JDBC 取得 CHAR 数据的存储字节（T0334，2026-12-23）

thin 驱动没有任何设置能在 JA16SJIS 数据库上取得 CHAR 数据的存储字节。服务器可以给出：在查询的每个 CHAR、VARCHAR2 列外加 `UTL_RAW.CAST_TO_RAW`，就能得到全部存储字节，包括 X'4182'、X'82' 和 X'8790'。

- 查过 Oracle Database JDBC Developer's Guide 19：
  - 21.2.3 "About Defining Column Types" 的表 21-1（GUID-4E1011BD）：CHAR、VARCHAR2 列只能定义为 CHAR 或 VARCHAR，不能定义为二进制类型。`defineColumnType` 自 12.1 起已废弃。
  - 19 "Globalization Support"（GUID-CE02B998）和 4.4.3 "Class oracle.sql.CHAR"（GUID-CFA6BCB6），已在 `reference/oracle/jdbc-19-developers-guide/`：没有设定客户端字符集的属性。
  - `oracle.jdbc.OracleConnection` 的 Javadoc（19 和 23）：没有文档记载的客户端字符集属性。该类有属性 `JDBCDriverCharSetId`，但 Javadoc 里没有它。
- 查过服务器端：PL/SQL Packages and Types Reference 19 的 UTL_RAW "CAST_TO_RAW Function"（GUID-E837A246）："The data itself is not modified in any way, but its datatype is recast to a RAW datatype"。另有 SQL Language Reference 19：
  - DUMP（GUID-A05793C9）：`start_position` 和 `length` 选取内部表示的字节。
  - SUBSTR（GUID-C8A20B57）：SUBSTRB 按字节计数。
  - SELECT（GUID-CFA006CA）：带列别名列表的 `subquery_factoring_clause`。
- 在 JA16SJIS 的 Oracle AI Database Free 23.26.4（1522 端口）上，用 ojdbc11 23.26.4，不带和带 orai18n.jar 各测一次：

| 方式 | X'4182' | X'82' | X'8790' |
| --- | --- | --- | --- |
| getBytes、getBinaryStream、getAsciiStream | 41 | NULL | E28992（UTF-8） |
| defineColumnType VARBINARY、BINARY、RAW | 41 | NULL | E28992 |
| 属性 `JDBCDriverCharSetId=832` | 没有 orai18n.jar 时 ORA-17056；有时 41 | | |
| `UTL_RAW.CAST_TO_RAW(col)` | 4182 | 82 | 8790 |
| `UTL_I18N.STRING_TO_RAW(col)`、`DUMP(col, 16)` | 4182 | 82 | 8790 |

- 服务器端方式的限制（实测）：
  - SQL 中 RAW 最多 2000 字节：更长的值做 CAST_TO_RAW 得 ORA-06502，对它做 UTL_RAW.SUBSTR 也一样。
  - SUBSTRB 把两端被切开的半个字符变成空格，所以不能用它分段：跨第 2000 字节的 X'8790' 取回时两半都变成 X'20'。
  - `DUMP(col, 16, start, length)` 给出准确的字节。它的文本在 3996 个字符处被静默截断，所以每次最多约 1300 字节。起点超过末尾时为 NULL。
  - CHAR 列带着尾部空格返回，NULL 仍是 NULL，NUMBER 变成它的文本。
- 列未知的查询可以包装成 `WITH W (C1, …, Cn) AS (<query>) SELECT …, UTL_RAW.CAST_TO_RAW(Ci), … FROM W`。列在执行前由 `getMetaData` 得到，运行时对 DATE 和 RAW 已经这样做。实测：
  - 同名的两列、`SELECT *`、查询自带的 WITH、UNION ALL、ORDER BY（行保持顺序）、FETCH FIRST 和绑定变量都可以。
  - FOR UPDATE 放在 WITH 里面得 ORA-00907，放在外层查询之后可以。
- 包装的更多情况，T0337 的探针在两个数据库（端口 1521 和 1522）上实测，2026-12-23：
  - 外层查询之后的 FOR UPDATE OF 表的列得 ORA-00904；OF 其别名（Ci）可以。NOWAIT、SKIP LOCKED，以及 WITH 内的 ORDER BY 加外层的 FOR UPDATE 都可以。
  - LONG 列可以通过 WITH。WITH 中的 CURSOR 表达式得 ORA-22902。
  - NULL 的 DUMP 是文本 `NULL`；字节为小写十六进制，没有前导零（`Typ=1 Len=2: a,41`）。
  - `getPrecision` 对 VARCHAR2(10 BYTE) 和 VARCHAR2(10 CHAR) 都给出 10，所以不能由它得知列的字节数。
  - 由 tests/oracle-sjis 的 `raw-long`、`raw-cursor`、`raw-dynamic` 和 `raw-forupdate` 固定；`raw-forupdate` 从第二个连接用 NOWAIT 检查 `run` 中连接的 FOR UPDATE OF 锁定哪些行，Java 拒绝它。
- 块、RETURNING 和发送（实测）：
  - `RETURNING UTL_RAW.CAST_TO_RAW(col) INTO ?` 能得到字节；块内的 CAST_TO_RAW 也可以。
  - 把 VARCHAR2 的 OUT 绑定注册为 VARBINARY 时按十六进制解读（ORA-06502）。
  - 用 `setBytes` 发给 `UTL_RAW.CAST_TO_VARCHAR2(?)` 的字节原样保存：X'8790'、X'4182' 和 X'82'。
- 测试：`jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246`（apps/cobaltite-cli tests/oracle_sjis.rs，探针 tests/jdbc/SjisRaw.java）。自 T0337 起，Java 运行时对查询的 CHAR 和 VARCHAR2 列采用这一方式（`CobolDatabase.raw`）。

<a id="ja16sjis-first-byte"></a>

## Pro\*COBOL：缺少第二个字节的 JA16SJIS 首字节（T0335，2026-12-23）

对没有第二个字节的 JA16SJIS 首字节，Oracle 对全部 55 个首字节按同一条规则转换：后面跟着不能跟随它的字节时两个字节合成一个 U+FFFD，在文本末尾时被丢弃，单独一个时文本为 NULL。`sql/nls.rs` 照此处理，但拒绝单独的首字节和末尾空格之前的首字节。

- 先查过的：Database Globalization Support Guide 19 没有说明多字节字符集中不是字符的字节，而且 Oracle "does not document individual code page layouts"（GUID-344E34CA）。`sql/nls.rs` 的对应关系是用 UTL_I18N 取得的（T0251），它对末尾的首字节报错，所以原来作为"未知"拒绝。
- T0328 在 JA16SJIS 数据库上实测了服务器为 JDBC thin 驱动转换成 UTF-8 的结果（Table 7-6，GUID-B53EF51C）：X'4182' 为 A，X'82' 为 NULL，X'8220' 为一个 U+FFFD（[上文](#ja16sjis-round-trip)）。
- 这里实测的是 Pro\*COBOL 得到的结果：NLS_LANG 为 JA16SJIS 的 OCI 把宿主变量发给 AL32UTF8 的 Oracle AI Database Free 23.26.4（`tools/oracle-db.sh` 的端口 1521），用 RAWTOHEX 读出保存的字节（tests/oracle 的 `sjisend`、`sjislead`、`sjiscut`）：

| 宿主变量的字节 | 保存的结果 | 范围 |
| --- | --- | --- |
| X'41' 加首字节 | 41 | 全部 55 个首字节 |
| 首字节、X'00' 到 X'3F'、X'7F'、X'FD' 到 X'FF' 中的一个字节，再加 A | EFBFBD41 | 全部 3740 个（55 × 68） |
| 本身不是字符的 X'85'、X'86'、X'EB'、X'EC' 或 X'EF'，这样的字节，再加 A | EFBFBD、该字节（X'FD' 到 X'FF' 为 EFBFBD）、41 | 全部 340 个 |
| `PIC X(1)` 中的 X'82' | NULL | |
| `PIC X(2)` 中的 X'8220' | NULL：先去掉空格（PICX=VARCHAR2，10.2，14-25），再丢弃 X'82' | |
| X'82A082' | E38182 | 从 PL/SQL 块发送时也一样 |

- `sql/nls.rs` 拒绝以下情况，消息中写明这些实测：单独的首字节，NLS_LANG 字符集的数据库会保留它（GUID-372A5104），而它前面没有字符可以说明哪些字节会变；以及末尾空格之前的首字节，因为 Pro\*COBOL 发送前先去掉 `PIC X` 的空格，而 Cobaltite 先读出字符（sql.rs 的 `host_text`），两条规则合起来会在 Oracle 为 NULL 的地方得到 U+FFFD。
- 未实测：JA16EUC，仍然拒绝（GUID-344E34CA）；PL/SQL 解释器拒绝任何含 U+FFFD 的文本（sql/interpreted.rs），所以 `sjislead` 只和数据库一起运行。
- 测试：`a_first_byte_without_its_second_t0335`（sql/nls.rs）；tests/oracle 的 `sjisend`（带 `sjisend.interpreter`）、`sjislead`、`sjiscut`。

## 常量的分隔符：`&` 前后的空格和其他厂商（T0321，2026-12-23）

- **Micro Focus 当前页面。** Concatenation Expressions（HRLHLHCLANU014F006，Enterprise Developer 2.1 到 11.0）没有提到空格。Separators（HRLHLHCLANU904）列出了可以跟在闭定界符之后、位于开定界符之前的分隔符，其中没有 `&`。
- **Micro Focus 旧页面。** 为 MPE/iX 5.0 再版的 COBOL for UNIX Language Reference（`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-6.htm`，1994 年 4 月版）的 "Definition of the Concatenation Operator"：“&”，前后必须紧接分隔符空格。Net Express 3.0 的 `lrclan` 和 Mainframe Express 3.0 的 `lhclan` 与当前页面相同，没有空格的规则。
- **其他厂商。** ISO/IEC FCD 1989:2001 8.7.3（p. 120）；NetCOBOL V11.1 Language Reference 1.2.1（p. 3）；RM/COBOL 12 Language Reference Manual 的 Separators（p. 6、7），`&` 不是分隔符。
- **其他方言的分隔符和运算符。** ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4（p. 2-8、2-9）、p. 6-6；RM/COBOL 12 的 p. 6、7、205；NetCOBOL V11.1 的 p. 2、3、242；ILE COBOL 7.3（SC09-2539-09）的 p. 40、228；NonStop COBOL 862332-003 的 p. 58、274；IBM Enterprise COBOL 6.4 的 p. 50、267。
- **Hitachi。** `reference/hitachi/` 中的 COBOL2002 手册（扩展规格编 3021-3-605、使用手引 3021-3-602、3000-3-D55、3000-3-D70、3020-3-D45）除 VOS3 兼容选项（`-V3RecEased,QuoteCheck`）外没有提到分隔符。扩展规格编把标准语法交给《COBOL2002 言語 標準仕様編》；其相关手册为 3021-3-600 到 3021-3-609（PDF 中取不出书名），600 到 605 中唯一不在网上的 3021-3-604 被认为就是这一卷。itpfdoc.hitachi.co.jp（2026-12-23）上 3021-3-600（`3021360010`）、3021-3-601（`3021360110`）、3021-3-603（`3021360310`）和 3021-3-605（`3021360560`）的 HTML 可以访问，但 NN 为 00 到 99 的 `manuals/3021/30213604NN/INDEX.HTM` 和 NN 为 00 到 60 的 `H03604NN.PDF` 都返回 404；Wayback Machine 的 CDX 没有响应。3021-3-605-60 的前言（はじめに，`GD450002.HTM`）说 COBOL2002“支持 COBOL2002 规格（ISO/IEC 1989:2002）的主要功能”，指定 COBOL85 兼容选项时符合 ISO 85 的高级水准。因此按 PM 的决定（不接受未知的规则），Hitachi 按 ISO 2002 8.3.2 和 8.7 报告。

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
  - 保留字表给 `BYTE-LENGTH` 的级别是 22（8.0），但 6.0 的 PICTURE 页已有 BYTE-LENGTH 短语（[dialect-versions.md](dialect-versions.md)）。
  - UNIX 上非 UTF-8 区域设置（如生产环境的 Shift_JIS）下 `DISPLAY-PICU"ANSI"` 显示什么：页面只提到代码页 1252。
  - UTF-8 到英数字的 MOVE，需要把 HRLHLHPDFA02 的 MOVE 表和概述 GUID-ED574236 对照阅读。
- **已下载**到 `reference/micro-focus/t0346/`：6.0 和 11.0 的 UTF-8 データ，8.0 和 9.0 的 DISPLAY-PICU，6.0、7.0、8.0 的新功能，7.0 和 8.0 的指令列表，ED 2.2 Update 2 的 ULENGTH。
- **搜索无结果。**
  - amc 上的 DISPLAY-PICU（GUID-D7ABC936）：`VC60`、`VC70`、`ED60` 和 `VC120` 返回 404；`VC120` 的 UTF-8 データ（GUID-ED574236）404（amc 没有 12.0）。
  - `ED21`、`ED22`、`ED22U1`（`html/`）的 ULENGTH（GUID-B1074B5A）404；Visual COBOL 2.2 Update 2 的新功能（GUID-AD5D0C55）没有提到 U 函数。
  - `reference/` 中 Visual COBOL 3.0 到 5.0 和 Enterprise Developer 2.1 到 5.0 的语言参考没有 PIC U、USAGE UTF-8 或 BYTE-LENGTH。
- **应当固定这些结论的测试**（由实现或拒绝的任务添加）：每个测试写明其页面，至少 HRLHLHPDF40G、GUID-ED574236、GUID-03D75585、HRLHLHPDF40R、HRLHLHPDFA02、HRLHLHPDF60C、HRLHLHPDF40V、HRLHLHPDF70O、GUID-D7ABC936 和 HRCDRHCDIR4E（`MF"21"` 以下拒绝 PIC U，从它起接受）；U 函数从级别 18 起用 GUID-B1074B5A。

<a id="rm-run-rules"></a>
## RM/COBOL：执行程序的规则（T0040，2026-12-24）

所有程序都需要的 6 条规则已按 RM/COBOL 12 的手册确定；其余 22 条手册未说明，只拒绝依赖它们的部分（[RM-run.toml](../../crates/cobaltite-rules/rules/RM-run.toml)）。

- **已确定**（Language Reference Manual 第二版，“LRM”；User's Guide 第二版，“UG”）：
  - `run.division-by-zero = "undefined"`：除以零“always causes a size error condition”，没有 SIZE ERROR 时目标“are undefined”（LRM p. 202）。
  - `run.invalid-zoned = "error"`，因此 `run.zoned-moves = "by-value"`：“No checking is done ... results are undefined”（LRM p. 203，Incompatible Data）。
  - `run.return-code = "s9(4)-binary"`：RETURN-CODE 是 `PICTURE S9999 COMP-4`（LRM p. 21）；索引数据项存放出现序号，因为 RM/COBOL“treats index data items as if they contained occurrence numbers”（LRM p. 407），占 4 个字节（UG p. 168）。
  - `run.data-without-value = "spaces"`：填充字符（默认为空格）在 WORKING-STORAGE 中没有 VALUE 的数据项里（F 选项，UG p. 205；FILL-CHARACTER，UG p. 367）。EXTERNAL 记录也是这样的数据项，而该规则把它们当作 LOW-VALUES，所以拒绝它们。
  - `run.length-digits = "as-needed"`：LENGTH OF“may be used wherever an integer literal may be used”（LRM p. 17；p. 149）。
- **未说明**，因此在需要处拒绝：
  - `run.arithmetic`：除 COMPUTE 外操作数合成长度最多 30 位（LRM pp. 201, 292），且“The maximum guaranteed precision for mathematical calculations is 36 decimal digits”，乘方为 18 位（UG p. 448）。商保留多少位小数、更长的中间结果如何截断，均未说明。只做加、减、乘且每个结果不超过 30 位的表达式，在该规则的任何取值下都精确计算，因此可以执行；除法、乘方和更长的结果被拒绝。
  - `run.comp-5`：COMP-5 是按机器字节顺序的 BINARY（LRM pp. 143-144），没有合适的取值。`run.program-names`：CALL 找名字“matches”的程序（UG p. 240），大小写是否有区别未说明，而作为单词的程序名其值为大写（LRM p. 21）。`run.accept`、`run.display-numbers`、`run.pointers`、每个文件都依赖的 5 条 `run.files.*` 规则，以及 RM/COBOL 没有对应功能的规则（函数、Debug、Report Writer、表的 SORT）：见 RM-run.toml。
- **关于算术，查找过但没有答案**：`reference/rm-cobol/` 中 7.5、8.0、9 的语言参考手册和 7.5、8.0、9 的用户指南（7.5 和 8.0 的 UG 同样是 36 位；“Arithmetic Statements”没有中间结果的说明），11 和 12.07 至 12.14 的补充文档以及 10.01 的 readme（关于算术只有 Table 20（p. 204）的更正，以及字节少于图片所需的二进制数据项的 SIZE ERROR 修复 1066808）。DIVIDE 处的说明，即商和被除数超过 19 位时“the accuracy of the REMAINDER data item may be greater than that obtainable by the use of a COMPUTE statement”（LRM p. 316；7.5 和 8.0 也有），暗示 COMPUTE 有限制，但没有说明。
- **测试**：`run_rules_from_the_manuals` 和 `run_rules_not_told`（cobaltite-rules，`tests/rm_cobol.rs`）；`programs_run_with_the_rules_of_rm_ug448`、`arithmetic_not_told_lrm_p201`、`incompatible_data_lrm_p203`、`bytes_of_index_data_items_lrm_p145`、`return_code_lrm_p21`、`refused_where_a_rule_is_not_told`、`files_not_told`（cobaltite-interp，`tests/rm_cobol.rs`）。

<a id="cics-and-dli-points-no-manual-settles"></a>
## CICS 与 DL/I：手册未确定的点（T0368，2026-12-24）

[unspecified-inventory.tsv](../unspecified-inventory.tsv) 中 CICS 与 DL/I 的 55 处已对照 CICS/MVS 2.1.2（1991）检查；在 CICS TS 未说明之处它是证据。其中一部分已确定，43 处仍是登记表中的点（[unspecified-behaviour.md](unspecified-behaviour.md)），其余不是点。

- **已确定，现在执行。**
  - OVERFLOW、SIGNAL、SESSBUSY、SYSBUSY 的默认动作是 "ignore the condition"，RTEFAIL、RTESOME 是 "return control to the application program"（CICS TS 5.3 API 参考 SC34-7402-00；CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1 第 218、262 页）。
  - ENDINPT 以 abend AEIH 结束任务，NOTALLOC 以 AEYY（CICS/MVS 2.1.2 Messages and Codes SC33-0514-2 第 232 页）。`reference/` 中 CICS TS 的页面未列出这两个代码。
  - CICS 下 EXEC DLI 的状态之后的 abend 是 DH 加状态码："xx is the HLPI status code"（SC33-0514-2 第 263 页）。拒绝信息现在写出该代码；HANDLE ABEND 接收它尚未实现（[todo.md](../todo.md)）。
- **已调查，未确定**（点保留）：
  - 第二次 READ UPDATE：SC33-0512-1 第 84、99 页规定 READ UPDATE 未完成时为 INVREQ，代码已有（INVREQ 28）；但当时没有 TOKEN，所以 `UCI031`、`UCI034` 保留。
  - 向已有记录的相对记录号 WRITE（`UCI032`）：两份手册的 DUPREC 都只说键（SC34-7402-00 DUPREC 150；SC33-0512-1 第 99 页）。
  - 以其他长度 REWRITE ESDS 记录（`UCI033`）："The length of records in an ESDS or an RRDS can never be altered"（SC33-0512-1 第 81–82 页），没有写条件。
  - EIB 字段（`UCI020`、`UCI021`）：SC33-0512-1 附录 A 描述了它们，但没有说设置它们的命令之外的值。
  - 通道与容器、文档、WEB、SPOOL 和 START CHANNEL（`UCI003` 至 `UCI019`、`UCI022`、`UCI023`、`UCI035` 至 `UCI051`）：CICS/MVS 2.1.2 中没有。
  - 其他没有默认动作或代码的条件（`UCI010`），如 NOSTG、NOJBUFSP、NOSPOOL、ALLOCERR、SPOLBUSY、TEMPLATERR：两份手册都没有。
  - 含多字节字符的 BMS 宏（`UCI001`、`UCI002`）：SC33-0512-1 中没有；Enterprise Developer 的 BMSCH1083W 只说 INITIAL 被截到 LENGTH。
- **不是点**（代码在 `cics.toml`、`dli.toml` 中退役）：
  - Cobaltite 没有空间的存储（`UCI008`、`UCI024` 至 `UCI026`、`UCI028`、`UCI038`）：这是 Cobaltite 的限制；手册给出 NOSTG 和 LENGERR。
  - 描述文件没有给出的内容：远程系统的 START 请求（`UCI011`），START NOCHECK 的本地排队（`UCI012`），数据库根段的顺序（`UDL002`、`UDL003`）。
  - 运行中程序的加载模块的字节（`UCI027`）。
- **测试**：`points_of_cics_and_dli_are_these`、`cics_points_are_refused_at_every_level`（cobaltite-rules，`tests/unspecified_cics.rs`）；`default_actions_of_conditions_sc33_0514_2`、`points_no_manual_settles_dfhp473` 以及用 `point` 固定的拒绝（cobaltite-interp，`tests/cics.rs`）。

## Pro\*COBOL：手册未规定的 EXEC SQL 各点（T0362，2026-12-24）

`crates/cobaltite-rules/unspecified/sql.toml` 中 `USQ001` 到 `USQ047` 的 27 个点，都是 T0362 之前就有的拒绝，各自引用了页码。T0362 把它们移到登记表，并让没有任何位置能到达的 `USQ013` 退役（见 unspecified-behaviour.md）。下面把 T0362 自己核对的内容和沿用而未重新核对的内容分开记录。

- **T0362 阅读核对**的 Pro\*COBOL Programmer's Guide 26（G44201-03）：
  - 13.4.14 OPEN：最多同时打开 32 个 LOB；以 READ WRITE 打开 BFILE、READ ONLY 后写入都是错误；没有说再次 OPEN 已打开的 LOB 或 BFILE 会怎样（`USQ006`、`USQ007`）。
  - 13.4.17 WRITE 和 13.4.19 轮询：轮询以 FIRST 开始，以 NEXT 写后续片段，以 LAST 写最后一片；LOB WRITE NEXT 不需要偏移。没有说轮询写入中执行 ONE 或 FIRST、没有 FIRST 的 NEXT、带偏移的 NEXT 和 LAST 会怎样（`USQ001` 到 `USQ003`）。
  - 5.3.3 DML Returning Clause：只有子句和宿主变量；没有说未返回行时会怎样（`USQ013`）。
- **T0362 按短语检索**了 `reference/oracle/` 中 8.0.5 到 26 的指南文本："already open" 只出现在游标和一个 PL/SQL 示例中；"without flushing" 只出现在缓冲 INSERT（26，7.15）。其他短语（"SQLDNUM"、"RETURNED_LENGTH"、"02112"、"ORA-01405"、"SQLROWIDGET"）只统计了命中数，没有逐条阅读。
- **沿用，T0362 未重新核对**：各拒绝文本在当初写成时引用的页：Pro\*COBOL Programmer's Guide 10.2（13-5、13-11、13-16、8-9、8-20、10-11 到 10-19、11-5 到 11-9、14-30）、23（7-6、8-9）、Programmer's Guide to the Oracle Precompilers 1.8、Error Messages 手册（`USQ017`）、Db2 for z/OS SQL Reference（`USQ029`）、Visual COBOL 11.0 的 OpenESQL 各页（`USQ033`、`USQ044`、`USQ046`、`USQ047`）。
- **未完成**：在其他版本中阅读这些页，以及在 docs.oracle.com 上检索 LOB 各点。
