# 查找记录

[English](../evidence.md) · 简体中文 · [日本語](../ja/evidence.md)

文档中说某个页面或手册找不到时，这个文件保存查找的记录：查过的文件夹、镜像和 URL，它们的回应，以及查找的时间。结论在 [compatibility.md](compatibility.md) 和 [compatibility-notes.md](compatibility-notes.md) 中；这里的每一节都由它所属的段落链接过来。

<a id="mf-pointer-dereferencing"></a>

## Micro Focus：Pointer Dereferencing（10.0）

该页面 Pointer Dereferencing（Visual COBOL 10.0 的 GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57）及其示例（GUID-306D5973-D080-423C-BF41-DB8904EA732E）哪里都读不到（2026-12-17）。结论：[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)。

- `reference/micro-focus/` 的 55 个文件夹里都没有，Visual COBOL 和 Enterprise Developer 10.0、11.0 整个日文帮助的目录（`toc.tsv`）里也没有。
- amc 的 VC100、VC110、ED100、ED110 返回 404。
- microfocus.com（www、不带 www 和 origin-www，路径 vc100、vc110、ed100）返回 404 或 444，自动抓取返回 403。
- 10252761.microfocus.com 已无法解析。
- Wayback Machine 对 39 个 URL 都没有存档。
- docs.rocketsoftware.com 没有该页面。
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
