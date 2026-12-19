# 探した記録

[English](../evidence.md) · [简体中文](../zh/evidence.md) · 日本語

文書がページやマニュアルを手に入らないとしているところについて、どこを探したかの記録をこのファイルに残します：試したフォルダー、ミラー、URL、その応答、日付です。結論は [compatibility.md](compatibility.md) と [compatibility-notes.md](compatibility-notes.md) にあり、ここの各節は、それが属する段落からリンクしています。

<a id="mf-pointer-dereferencing"></a>

## Micro Focus：Pointer Dereferencing（10.0）

ページ Pointer Dereferencing（Visual COBOL 10.0 の GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57）とその例（GUID-306D5973-D080-423C-BF41-DB8904EA732E）はどこでも読めません（2026-12-17）。結論：[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)。

- `reference/micro-focus/` の 55 のフォルダーにも、Visual COBOL と Enterprise Developer 10.0、11.0 の日本語ヘルプ全体の目次（`toc.tsv`）にもありません。
- amc の VC100、VC110、ED100、ED110 は 404 です。
- microfocus.com（www、www なし、origin-www、パス vc100、vc110、ed100）は 404 か 444 で、自動取得には 403 です。
- 10252761.microfocus.com はもう名前解決できません。
- Wayback Machine には 39 の URL のどれも保存がありません。
- docs.rocketsoftware.com にもページはありません。
- archive.today はキャプチャを求めるので試していません。

<a id="mf-reserved-words-13-15"></a>

## Micro Focus：レベル 13 から 15 の予約語の表

Net Express 6.0 SP1、5.1 WrapPack 5、Studio Enterprise Edition 6.0、Visual COBOL R1 の表は見つかりませんでした。結論：[compatibility-notes.md、注 5](compatibility-notes.md#note-5)。

2026-12-17 に探した場所：

- microfocus.com：`documentation/` の `net-express/nx60`、`nx60sp1`、`nx60sp2`、`nx51ws02` から `nx51ws06`、`server-express/sx51`、`sx51ws05`、`sx60`、`sx60sp1`、`studio-enterprise-edition/see60`、`visual-cobol/vcr1`、`vcr2`、`reuze/51`、`60`、`60sv` の `lhares01.htm` は 404。
- Wayback Machine：`supportline.microfocus.com/documentation/books/` の `nx51ws02` から `nx51ws06`、`nx60`、`nx60sp1`、`nx60sp2`、`sx51ws02`、`sx51ws05`、`sx60`、`sx60sp1`、`se60`、`see60`、`studio60`、`vcr1` から `vcr3`、`vc20` から `vc22`、`ed20`、`ed21`、`mx31` から `mx40` の `lhares01.htm` と `HRLHLHARES01.html` はなく、ほかのページはある infocenter `com.microfocus.eclipse.infocenter.studee60ux` にもありません。
- amc：`ED21`、`ED22`、`ED22U1`、`ED22U2`、`ED23` のみ。

2026-12-18 に次も調べましたが、何も見つかりませんでした：

- docs.rocketsoftware.com にある 7.0 から 12.0 の 44 冊の「Resolving conflicts between reserved keywords and data item names」のトピック。これらはガイドの一覧を載せる（Visual COBOL の本）か、一覧がない（Enterprise Developer の本）かです。
- docs.rocketsoftware.com には 7.0 より前の本がなく（map の一覧）、9.0 より後の日本語の本もありません。
- amc は `VC20` から `VC23`、`VC22U1`、`VC22U2`、`VCR3`、`VCR4`、`VC2010`、`VC2010R4`、`VC110U1`、`NX60SP1`、`NE60SP1`、`SX60SP1`、`SEE60SP1`、および `VC120`、`VC12`、`ED120`、`ED12` に 404 を返します。
- Wayback Machine では、microfocus.com/documentation の下の予約語のページは Net Express 3.0 と 3.1、Server Express 1.0 と 2.0 のものだけです。`supportline.microfocus.com/documentation/books/nx60/` には `lhares01` がなく（`lha` のページは `lhacha01` だけ）、`nx60sp1`、`sx60`、`sx60sp1`、`nx51ws05`、`sx51ws05` には `lh` のページがまったくありません。
- Studio Enterprise Edition 6.0 SP1 と SP2 のヘルプファイル（`SEWin60SP1.chm` など）は 5 MiB で切れていて、言語リファレンスの前で終わっています。
- 6.0 SP1 の `MF` 指令（その HRCDRHCDIR4E）のレベルは 12 までです。
- microfocus.com はドキュメントのページを opentext.com に転送します。

<a id="mf-reserved-words-server-express"></a>

## Micro Focus：Server Express 4.0 と 5.1 の予約語の表

サービスパックなしの Server Express 4.0 と 5.1 にはここでは表がありません（2026-12-17）。結論：[compatibility-notes.md、注 5](compatibility-notes.md#note-5)。

- Wayback Machine には supportline にも microfocus.com にも `sx40`、`sx40sp1`、`sx51`、`sx51ws02` の `lrares.htm` や `lhares01.htm` がありません。
- amc では、`SE40SP0`、`SE40GA`、`SE51WS2`、`SE60`、`SE60SP1`、`NE50`、`NE51`、`NE60`、`NX60`、`SEE60`、`VCR1` から `VCR4`、`ED20` の下の `lhares01.htm`、`SE40`、`SE51`、`SE60` の `books/` の下の同じファイル、`SE60`、`VCR1`、`ED20` の `html/` の下の `HRLHLHARES01.html` はいずれも 404 です。
- 応答するのは `SE40`（4.0 SP1）、`SE50`、`SE51` だけで、注 5 に挙げた表です。

<a id="mf-reserved-words-10-11"></a>

## Micro Focus：10.0 と 11.0 のその年の英語の予約語の表

10.0 と 11.0 のその年の英語の表は見つかりませんでした（2026-12-18）。結論：[compatibility-notes.md、注 5](compatibility-notes.md#note-5)。

- Wayback Machine では microfocus.com の `vc100` に予約語表のページがなく、`vc110` と `ed110` には何もありません。
- 10.0 のヘルプファイルは 5 MiB で切れていて、言語リファレンスの前で終わっています。
- docs.rocketsoftware.com は中身のないページだけで、その API に以前の版はありません。


<a id="mf-oo-invoke-on-exception"></a>

## Micro Focus：INVOKE の ON EXCEPTION

`INVOKE` の `ON EXCEPTION` は、調べた Micro Focus の形式のどれにもありません。結論：[compatibility.md](compatibility.md#micro-focus-のオブジェクト指向-cobol)。

- Object COBOL 4.1 と Net Express 3.x、4.0 の図、Net Express 5.0 のマニュアルは入手できませんでした。

<a id="mf-oo-nilobject-storingobjects"></a>

## Micro Focus：NilObject の storingObjects

NilObject に対して `storingObjects`（clnill0b）が何を返すかを述べるページはありません（2026-12-17）。結論：[compatibility.md](compatibility.md#micro-focus-のオブジェクト指向-cobol)。

- Server Express 2.0 のページも同じです。
- ここにあるほかの本は、クラスのページ以外でこのメソッドに触れていません。
- ウェブ検索と Wayback Machine（2026-12-17）でも、ほかの版は見つかりませんでした。

<a id="mf-oo-filename"></a>

## Micro Focus：ほかの版の Filename のページ

ほかの版の Filename のページも、それ以上を述べていません。結論：[compatibility.md](compatibility.md#micro-focus-のオブジェクト指向-cobol)。

- Server Express 2.0 にも `withLengthValue` と `withName` 以外は同じページがあります。
- Server Express 2.2（books/clflnm*）、5.0、5.1 のページは amc のサイトにあり（www.amc.rocketsoftware.co.jp/manuals/SE22、SE50、SE51）、一字一句同じです。

<a id="mf-oo-dictionary-order"></a>

## Micro Focus：Dictionary の項目の順序

Dictionary の項目の順序を述べるページはありません。結論：[compatibility.md](compatibility.md#micro-focus-のオブジェクト指向-cobol)。

順序、または順序によらない使い方を探して調べたもの：

- Server Express 2.0、4.0 SP2、5.0、5.1 のこのクラスのページ（cldict00、cldict03、cldict0c、cldict0e、cldict0k、cldict0m、cldict0n、cldict11、clcoll0i、clvalu00 は一字一句同じ）。
- オブジェクト指向プログラミングガイドの "Collection Frameworks" とコレクションのチュートリアル（opfwcl、opcolu）。チュートリアルは三つの口座の辞書に `do` を送りますが、順序は述べていません。
