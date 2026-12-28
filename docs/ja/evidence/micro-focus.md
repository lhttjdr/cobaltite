# 探した記録：Micro Focus

[English](../../evidence/micro-focus.md) · [简体中文](../../zh/evidence/micro-focus.md) · 日本語

この文書は英語版 [`docs/evidence/micro-focus.md`](../../evidence/micro-focus.md) の翻訳です。正式なのは英語版です。

[探した記録](README.md) の一部です。関連：[文書の目次](../README.md#文書の目次)

<a id="mf-pointer-dereferencing"></a>

## Micro Focus：Pointer Dereferencing（10.0）

**2026-12-20 に見つかりました。** docs.rocketsoftware.com の Visual COBOL 10.0 の英語の Language Reference（map zDdr5T1zcWtSWe2Dz9ygsA）が新しい ID でこれらのページを載せています。`reference/micro-focus/visual-cobol-10.0-en/` に保存しました：

- Pointer Dereferencing、la9sNSuv1cVrJ577_SFSKA；
- Pointer Examples、SxqxYvQ3NfNo9YB4zwNvCw；
- USAGE、orn0QZ4XgkL2ETAB_kfGIw（`POINTER [TO] typedef-name-1` あり）。

以下の GUID の ID による検索の記録はそのまま残します。

ページ Pointer Dereferencing（Visual COBOL 10.0 の GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57）とその例（GUID-306D5973-D080-423C-BF41-DB8904EA732E）は見つかりませんでした（2026-12-17）。docs.rocketsoftware.com が後から加えた 11.0 と 12.0 の英語のページには同じページがあります：Pointer Dereferencing（WoWFAJ7zUmUivFsBpzWUHQ、6fVuN8Enwj7ZJXsKAYELdw）と Pointer Examples（TXACSCyXTfcHj4Y~n1B~~A、qqNOPpe~Z704NBM_GMmKGw）。2026-12-18 に読みました。10.0 のページは今も手に入りません。結論：[compatibility-notes.md](../dialects/compatibility-notes/diagrams.md#micro-focus-diagrams)。

- `reference/micro-focus/` の 55 のフォルダーにも、Visual COBOL と Enterprise Developer 10.0、11.0 の日本語ヘルプ全体の目次（`toc.tsv`）にもありません。
- amc の VC100、VC110、ED100、ED110 は 404 です。
- microfocus.com（www、www なし、origin-www、パス vc100、vc110、ed100）は 404 か 444 で、自動取得には 403 です。
- 10252761.microfocus.com はもう名前解決できません。
- Wayback Machine には 39 の URL のどれも保存がありません。
- docs.rocketsoftware.com には 2026-12-17 の時点でページがありませんでした。
- archive.today はキャプチャを求めるので試していません。

<a id="mf-reserved-words-13-15"></a>

## Micro Focus：レベル 13 から 15 の予約語の表

Net Express 6.0 SP1、5.1 WrapPack 5、Studio Enterprise Edition 6.0、Visual COBOL R1 の表は見つかりませんでした。結論：[compatibility-notes.md、注 5](../dialects/compatibility-notes/strict-mode.md#note-5)。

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

サービスパックなしの Server Express 4.0 と 5.1 にはここでは表がありません（2026-12-17）。結論：[compatibility-notes.md、注 5](../dialects/compatibility-notes/strict-mode.md#note-5)。

- Wayback Machine には supportline にも microfocus.com にも `sx40`、`sx40sp1`、`sx51`、`sx51ws02` の `lrares.htm` や `lhares01.htm` がありません。
- amc では、`SE40SP0`、`SE40GA`、`SE51WS2`、`SE60`、`SE60SP1`、`NE50`、`NE51`、`NE60`、`NX60`、`SEE60`、`VCR1` から `VCR4`、`ED20` の下の `lhares01.htm`、`SE40`、`SE51`、`SE60` の `books/` の下の同じファイル、`SE60`、`VCR1`、`ED20` の `html/` の下の `HRLHLHARES01.html` はいずれも 404 です。
- 応答するのは `SE40`（4.0 SP1）、`SE50`、`SE51` だけで、注 5 に挙げた表です。

<a id="mf-reserved-words-10-11"></a>

## Micro Focus：10.0 と 11.0 のその年の英語の予約語の表

10.0 と 11.0 のその年の英語の表は見つかりませんでした（2026-12-18）。結論：[compatibility-notes.md、注 5](../dialects/compatibility-notes/strict-mode.md#note-5)。

- Wayback Machine では microfocus.com の `vc100` に予約語表のページがなく、`vc110` と `ed110` には何もありません。
- 10.0 のヘルプファイルは 5 MiB で切れていて、言語リファレンスの前で終わっています。
- docs.rocketsoftware.com は中身のないページだけで、その API に以前の版はありません。


<a id="mf-oo-invoke-on-exception"></a>

## Micro Focus：INVOKE の ON EXCEPTION

`INVOKE` の `ON EXCEPTION` は、調べた Micro Focus の形式のどれにもありません。結論：[compatibility.md](../dialects/compatibility/oo-micro-focus.md#micro-focus-のオブジェクト指向-cobol)。

- Object COBOL 4.1 と Net Express 3.x、4.0 の図、Net Express 5.0 のマニュアルは入手できませんでした。

<a id="mf-oo-private-same-name"></a>

## Micro Focus：スーパークラスの PRIVATE メソッドと同じ名前のメソッド

サブクラスのオブジェクトに対して、スーパークラスの中の `INVOKE SELF` がどちらのメソッドを実行するかを述べるページはありません（2026-12-27）。結論：[unspecified-behaviour.md](../unspecified-behaviour.md#登録済みの点) の点 UDT058。

- `METHOD-ID`（HRLHLHPDFX06）：`PRIVATE` メソッドは "may be invoked only from within the containing class"、`OVERRIDE` がなければ "no inherited method may have the same name" です。`PRIVATE` メソッドが継承されるかどうかは述べていません。
- マネージ COBOL、Visual COBOL 12.0："private methods can be called only from other methods within the same type"（アクセス修飾子、k9VLM2C8h_uoyUoj037N2Q）。"Methods are virtual by default"、"An abstract method cannot be private"、"You can override only virtual methods"（メソッド、L~sgAzfTLui2B4yRxcgBDA）。どちらにもこの場合はありません。
- ネイティブの OO COBOL："A subclass always inherits all the methods of its superclass, which it can override"（Server Express 2.0 の opglos）。そこでは私用メソッドは慣習にすぎず、"only intended for use from inside the object or from its subclasses" です（opobmu）。Server Express 4.0 SP2 の opobmu、opclin、opclap、opcclw には `METHOD-ID` の `PRIVATE` という語がありません。
- Enterprise Developer と Visual COBOL 5.0 から 11.0 のコンパイラのメッセージ：`ABSTRACT`、`OVERRIDE`、`REDEFINE`、継承したメソッドについてのもの（COBCH0870 から 0872、0952 から 0956、1417 から 1419、1731、1758 から 1760）は、`PRIVATE` メソッドとサブクラスの同じ名前のメソッドには触れていません。
- 英語、日本語、中国語でのウェブ検索（Bing、Yahoo! JAPAN）で見つかったのは、メッセージの一覧、IBM のページ、これらのマニュアルの写しだけです。DuckDuckGo と Google はブラウザーに結果を返しませんでした。

<a id="mf-oo-nilobject-storingobjects"></a>

## Micro Focus：NilObject の storingObjects

NilObject に対して `storingObjects`（clnill0b）が何を返すかを述べるページはありません（2026-12-17）。結論：[compatibility.md](../dialects/compatibility/oo-micro-focus.md#micro-focus-のオブジェクト指向-cobol)。

- Server Express 2.0 のページも同じです。
- ここにあるほかの本は、クラスのページ以外でこのメソッドに触れていません。
- ウェブ検索と Wayback Machine（2026-12-17）でも、ほかの版は見つかりませんでした。

<a id="mf-oo-filename"></a>

## Micro Focus：ほかの版の Filename のページ

ほかの版の Filename のページも、それ以上を述べていません。結論：[compatibility.md](../dialects/compatibility/oo-micro-focus.md#micro-focus-のオブジェクト指向-cobol)。

- Server Express 2.0 にも `withLengthValue` と `withName` 以外は同じページがあります。
- Server Express 2.2（books/clflnm*）、5.0、5.1 のページは amc のサイトにあり（www.amc.rocketsoftware.co.jp/manuals/SE22、SE50、SE51）、一字一句同じです。

<a id="mf-oo-dictionary-order"></a>

## Micro Focus：Dictionary の項目の順序

Dictionary の項目の順序を述べるページはありません。結論：[compatibility.md](../dialects/compatibility/oo-micro-focus.md#micro-focus-のオブジェクト指向-cobol)。

順序、または順序によらない使い方を探して調べたもの：

- Server Express 2.0、4.0 SP2、5.0、5.1 のこのクラスのページ（cldict00、cldict03、cldict0c、cldict0e、cldict0k、cldict0m、cldict0n、cldict11、clcoll0i、clvalu00 は一字一句同じ）。
- オブジェクト指向プログラミングガイドの "Collection Frameworks" とコレクションのチュートリアル（opfwcl、opcolu）。チュートリアルは三つの口座の辞書に `do` を送りますが、順序は述べていません。

<a id="mf-functions-level-9"></a>

## Micro Focus：レベル 9 の組み込み関数

HP が MPE/iX 5.0 のために再印刷した言語リファレンスを見つける前に調べたもの（2026-12-17）。結論：[compatibility.md](../dialects/compatibility/execution.md#プログラムの実行)。

- ここにある本（Server Express 4.0 SP2、Object COBOL 4.1、DG/UX 向け COBOL 4.0.5 の変更記録。その V3.1 と V3.2 の節は関数を挙げず、それらの版の Getting Started の本を参照している）。
- amc.rocketsoftware.co.jp のマニュアルと、Wayback Machine でのそのサイト全体（Net Express 4.0 と Server Express 2.2 より古いものはない）。
- archive.org。"Micro Focus COBOL for DOS, Windows and OS/2"（1993）は借りることしかできず、本文は示されない。
- Microsoft COBOL 4.5 と 5.0 のディスク。
- dos-help.soulsphere.org の Microsoft COBOL 5.0 のヘルプはレベル 8。
- bitsavers に Micro Focus のフォルダーはない。

<a id="mf-functions-13-15"></a>

## Micro Focus：レベル 13 から 15 の組み込み関数

レベル 13 から 15（Net Express 5.1 WrapPack 2 から 6.0 SP1、Visual COBOL R1）の組み込み関数の一覧は見つかりませんでした（2026-12-20）。結論：[compatibility.md](../dialects/compatibility/execution.md#プログラムの実行)。これらのレベルは、レベル 12 と 16 がともに持つ 56 の関数を持つものとしたままです。レベル 14 の言語を持つ REUZE Developer 6.0d の言語リファレンスには、同じ 56 の関数の一覧があります（`lhpdf795`。[詳細](README.md#missing-manuals-browser)）。

見つかったもの（`reference/micro-focus/studio-enterprise-edition-6.0-sp1-unix/`）：

- Studio Enterprise Edition 6.0 SP1 for UNIX のヘルプ（`SEUX60SP1.chm`）。Wayback Machine で 13,365,040 バイトのうち 5 MiB で切れています。
- 関数の表（`HRLHLHPDF795`）、その前のページ（`790` から `794`）、目次と索引は、切れたために本文を失っています。
- 23 の関数ページは完全です：`HRLHLHPDF701`（ABS）から `70N`（INTEGER-PART）。コードと名前は Enterprise Developer 2.1 と同じです。
- そのディレクトリは 56 の関数ページ、`HRLHLHPDF701` から `71K` を挙げ、Enterprise Developer 2.1 と同じです。
- MF、MFLEVEL のページ（`HRCDRHCDIR4E`）はレベル 1 から 12 だけを挙げ、既定は `MF"12"` です。この本は、自分がレベル 13 以上だとは言っていません。

つまり 56 の関数と矛盾するものはありませんが、一覧ではありません。

調べて見つからなかったもの：

- Wayback Machine、`supportline.microfocus.com/documentation/books/nx60/`：31 のアドレス。言語リファレンスは `lhpdf790.htm` と、ここにすでにあるページだけで、`lhpdf795.htm` はありません。
- Wayback Machine、`…/books/nx51ws02/`：5 のアドレスで、言語リファレンスはありません。`nx60sp1`、`nx51ws05`：なし。
- Wayback Machine、`www.microfocus.com/documentation/net-express/`：5.1 WrapPack 1 の後は `nx51ws02`（データベース コネクター）、`update14` と `update16`（索引のページ）だけ。
- Wayback Machine、`www.microfocus.com/documentation/visual-cobol/`：`vcob2010`、`vcob2010_r3`、`vcob2010_r4` は索引のページです。R2 のページは supportline の Eclipse の jar として Visual COBOL 1.0 のヘルプにリンクしていますが、保存されていません。
- Wayback Machine、`documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.`：`visualcobol.vs`（Visual COBOL for Visual Studio 2.2、`HRLHLHPDF795` あり）、`studee60ux`（Studio Enterprise Edition 6.0：関数のページは `HRLHLHPDF709`、CURRENT-DATE だけで、`studio-enterprise-edition-6.0-unix/` にすでにあります。関数の表はなし）、`vc2010eo.redirect`（Studio Enterprise Edition 6.0 SP2 WS2 を指すページ）。
- Wayback Machine、`www.microfocus.com/documentation/studio-enterprise-edition/`：6.0 SP1 WS1、SP2 WS1、SP2 WrapPack 2 HF11 の CHM も 5 MiB で切れていて、同じページを失っています。6.0 SP2 のものは 1 MiB で切れています。
- docs-be.rocketsoftware.com：Micro Focus の本は Net Express 5.1 WrapPack 1 と Server Express 5.1 WrapPack 2 からだけで、試したそれより後の Net Express と Visual COBOL R1 の bundle は 404 です。
- amc.rocketsoftware.co.jp/manuals/：`NE60`、`NE51WP2`、`NE51WS2`、`NX51WS2`、`NX51WS02`、`NX51WS01`、`NE51WS1`、`NE51WS01`、`NX60`、`NX60Y`、`NX60SP1`、`VCR1`、`VC10R1` は 404、`NE50`、`NE51` は 403。
- archive.org の検索 "Net Express"、"Visual COBOL"、"Server Express"：これらのバージョンのマニュアルはありません。
- ここにある Cumulative Changes from Net Express to Visual COBOL for Visual Studio（10.0）は Visual COBOL 2.0 から始まります。
- 検索エンジン（Bing、DuckDuckGo、Brave）で `lhpdf795`：結果なし、またはキャプチャ。

2026-12-25 に再び調べました（T0038）。レベル 13 から 15 の一覧はやはりありませんが、同じ世代の完全な関数の表と、関数を追加していないリリースノートが見つかりました：

- Server Express Remote Development Option のヘルプ。documentation.microfocus.com の「Micro Focus Developer」の下（プラグイン `GUID-0E0191D8-C39A-44D1-BA4C-D67107BAF784`、Wayback Machine。`reference/micro-focus/server-express-rdo-1.0/`）：関数の表「Definitions of Functions」（`HRLHLHPDF795`）が完全で、56 の関数があり、名前は Enterprise Developer 2.1 の表と同じです。
  - ページにバージョンはありません。Oracle の Solaris 11 認定アプリケーション一覧は、Server Express 5.1 の隣に「Micro Focus Server Express Remote Development Option 1.0」を挙げています。
  - MF、MFLEVEL のページ（`HRCDRHCDIR4E`）は Studio Enterprise Edition 6.0 SP1 と同じ文言（レベル 1 から 12、省略値 `MF"12"`）で、`GUID-66FC2AD9-984E-43F6-BA62-79B09152AA41` は「the Server Enterprise Edition Documentation」に触れています：このヘルプは Studio Enterprise Edition 6.0 の世代のものです。コンパイラがどのレベルかは書かれていません。
- Studio Enterprise Edition 6.0 for Windows（レベル 14）、`studee60win`：`HRLHLHPDF70Y`「The MOD Function」。「Intrinsic Functions > Definitions of Functions」の下にあり、MOD のコードは Enterprise Developer 2.1 でも同じです（`reference/micro-focus/studio-enterprise-edition-6.0-win/`）。
- リリースノート。どれも新しい組み込み関数を挙げていません：
  - Visual COBOL 2010 R4 Update 1 for Visual Studio。「Features Added in Visual COBOL 2010 R3」「R2」「R1」を含みます（`reference/micro-focus/visual-cobol-2010-r4u1-en/`）。
  - Studio Enterprise Edition 6.0 SP2 WrapPack 2 for Windows の「What's New」（`reference/micro-focus/studio-enterprise-edition-6.0-sp2ws2/`）。
  - Net Express 5.1 WrapPack 2 から 12、Server Express 5.1 WrapPack 2 から 12 とその Eclipse AddPack の日本語 Readme（amc、`support/fixpacks/nx51jwp<n>.htm`、`sx51ws<n>-readme.htm`、`readme-{nx,sx}51ws<n>-eclipse.htm`）：障害改修（関数に関するものもあります：.NET での INTEGER-PART、ABS、INTEGER、関数の部分参照）と IDE の機能だけです。

したがって 56 のままで、その隣に同じ世代でちょうどその 56 を持つ表が加わりました。

2026-12-25 に調べて一覧が見つからなかったもの：

- 検索エンジン。Playwright とキャッシュ済みの Chromium 1255 をヘッドレスで使用（共有の Playwright MCP ブラウザは別のセッションが操作していました）：Google は 429、Bing はチャレンジか検索語と無関係な結果、DuckDuckGo（html、lite、通常のページ）はキャプチャ、Brave は「too few matches」、search.yahoo.com はエラーか広告。Yahoo! JAPAN は答えましたが、これらのレベルの一覧はありませんでした。検索語：`"Net Express 6.0" "intrinsic functions"`、`"Net Express" 6.0 組込み関数 一覧`、`"Net Express 6.0" 新機能`、`"Net Express 6.0" 内部函数 COBOL`、`Micro Focus "Net Express 6.0" 内置函数 列表`、`"Visual COBOL R3" 新功能`、`"Visual COBOL 2010" 新機能 組み込み関数`、`"lhpdf795"`、`"HRLHLHPDF795"`、`"MFLEVEL" "13" Micro Focus`、`"Studio Enterprise Edition 6.0 SP1" release notes`、`"Net Express 5.1 WrapPack 5" release notes`、`"Server Express Remote Development Option"`。
- amc.rocketsoftware.co.jp：`support/manuals.asp` をたどりました。Net Express 5.1 WrapPack 2 から 6.0、Visual COBOL R1 のものはありません。`manuals/NE51/NX51Help.zip` は Net Express 5.1 そのもの（CHM の日付は 2008 年）。`manuals/Eclipse51/` は Eclipse AddPack ユーザガイドで、言語リファレンスはありません。`support/fixpacks.asp` とその `nx`、`sx`、`Visual_COBOL_arc`、`Enterprise_Developer_arc` のページ：Readme だけ（上記）。
- docs.rocketsoftware.com（現在は Fluid Topics）：マップの一覧（`/api/khub/maps`、567 タイトル）にある Micro Focus は Server Express 5.1 WrapPack 2 と、Visual COBOL と Enterprise Developer の 9.0 以降だけです。古い `bundle` のアドレスは「not found」。
- Wayback Machine、`documentation.microfocus.com/help/topic/`：`studee60win`（180 のアドレス、関数は `70Y` だけ）、`studee60win.sp01ws01`、`.sp01ws02`、`studee60ux.sp02ws01`、`servee60ux`、`servee60win`、`studee60test`、`reUZEdev`、`visualcobol.r3eclipsewin`、`visualcobol.r3vc`：関数の表はありません。Studio Enterprise Edition 6.0 の目次（`help/nav/2`）：最上位だけ。
- Wayback Machine、`supportline.microfocus.com/documentation/books/StudioServer60/` と `StudioEE/`：Server Enterprise Edition 6.0 SP1（`SEEUX60SP1`、`SEEWin60SP1`）、Studio Enterprise Edition 6.0 SP1 WS1（`SEUX60SP1WS1`、`SEWin60SP1WS1`）、`RS60SP1` の CHM は 1 MiB で切れています。`VCEOSP2WS1.chm` は完全（527,329 バイト）ですが製品情報だけです（GUID のページ 483、HR のページ 30、言語リファレンスなし）。
- Wayback Machine、`www.microfocus.com/<locale>/documentation/`（de-de、es-es、fr-fr、it-it、ja-jp など）：索引のページだけで、CHM はありません。現在 `www.microfocus.com/documentation/…` は opentext.com へ、`documentation.microfocus.com` はログインへ転送されます。
- archive.org の詳細検索（"micro focus" AND cobol、net express、visual cobol、server express）：Personal COBOL、Object COBOL の本、NetExpress 5.0 Personal Edition、無関係な 1999 年のフランスの「Net Express」の箱。これらのレベルのものはありません。

<a id="mf-xml-extensions"></a>

## Micro Focus：XML 拡張のコピーブック

`lixmlall.cpy`、`lixmlrpl.cpy`、`lixmldef.cpy` の本文も xmlif のエントリ ポイントも何も示されない。結論：[compatibility.md](../dialects/compatibility/execution.md#xml-と-json)。

2026-12-17 に調べた：

- 手元のマニュアル。
- ウェブ（"lixmlrpl.cpy" "XML EXPORT FILE" REPLACE CALL; PREXML numeric data trailing spaces）。
- extend ACUCOBOL-GT 9.2.5 のページ "COPY Files Simplify Coding"（プログラムには拒否する）。
- RM/COBOL のガイド。

2026-12-23 に再び調べたが、本文はない：

- `reference/` で `lixmlall`、`lixmlrpl`、`lixmldef`、`xmlif`、`==XML` を検索：Visual COBOL 11.0（ja）の 49 ページがコピーブックの名前を挙げる。本文があるのは GUID-889B3758 だけで、`lixmldef.cpy` の項目 `XML-data-group` であり、`REPLACE` はない。RM/COBOL のガイド 12.20 はコピー ファイル（lixmlall、lixmldef、lixmldsp、lixmlrpl）の名前を挙げるが本文はない。
- ウェブ：Bing（"lixmlrpl.cpy" REPLACE、"lixmldef.cpy" XML-data-group）では関係するものは見つからない。GitHub のコード検索はログインが要る。microfocus.com の extend の文書はリダイレクトされる（301）。

<a id="mf-xml-four-points"></a>

## Micro Focus：XML の四つの未決点

Micro Focus の `XML PARSE` と `XML GENERATE` の四つの未決点（ネイティブ コードでの `XMLSS` の参照、`hex.` 要素の文字の大文字小文字、空の要素、受取り項目が各国語でないときの宣言と `xml` で始まる名前）を決めるものは何もない。結論：[compatibility.md](../dialects/compatibility/execution.md#micro-focus-の-xml)。

四つの点を 2026-12-17 にウェブで調べた：

- `Micro Focus XMLPARSE XMLSS native code entity reference "ATTRIBUTE-CHARACTER" OR "CONTENT-CHARACTERS" "&amp;" event` と `Visual COBOL XMLSS native "XMLPARSE" "COMPAT" "XMLSS" difference entity reference content characters Micro Focus documentation` は Micro Focus の PL/I のページ、IBM のページと GUID-958A71F1 だけを見つけた。英語では microfocus.com の Visual COBOL 6.0（ここでは 403）、amc.rocketsoftware.co.jp の Enterprise Developer 5.0 で、参照は `XMLSS` とマネージ COBOL でつないである。検索の要約は `XMLSS` または JVM と言っていたが、ページは `XMLSS` と JVM（Visual COBOL 11.0）またはマネージ COBOL（Enterprise Developer 5.0）と言っている。
- `Visual COBOL "XML GENERATE" "hex." element name hexadecimal uppercase lowercase invalid character` は Visual COBOL 5.0 の HRLHLHPDFC0G と IBM を見つけた。
- `Micro Focus Visual COBOL "XML GENERATE" empty element spaces "XML-DECLARATION" alphanumeric receiver encoding` は Rocket コミュニティのスレッド（`reference/micro-focus/web/rocket-community-407.html`、Micro Focus の KB 33370）で、空白だけの項目についてのもので、一つの空白を持つ要素を与える。空の要素については述べていない。そして Visual COBOL 4.0 の "XML considerations"（GUID-FC9A4AF5）は XML 拡張についてのもので、この構文ではない。
- `Rocket Software Visual COBOL XML GENERATE element name beginning "xml" underscore prefix community knowledge base` と `Micro Focus "XML GENERATE" "WITH ATTRIBUTES" all subordinate items attributes element self-closing "/>" Visual COBOL` は Micro Focus のものを何も見つけなかった。

2026-12-17 にもう一度、答えなしで調べた：

- Enterprise Developer と Visual COBOL 2.1、2.2、2.2 Update 1、2.2 Update 2、2.3 の同じページ（amc.rocketsoftware.co.jp の ED21 から ED23、`reference/micro-focus` にもある）。3.0 から 11.0 の語はあるが、ページ `GUID-958A71F1` はない。
- Net Express 5.1 WS1 と 6.0、Server Express 5.1 と 6.0。Wayback Machine には少数のページしかなく、`XML GENERATE` と `XML PARSE` のページはない。
- ウェブで `"XML GENERATE" Micro Focus "hex." element output example community` と `Micro Focus COBOL "XML PARSE" XMLSS "&amp;" entity reference CONTENT-CHARACTERS native knowledge base`。上のページ、IBM（終了タグの `hex.` についての APAR PM71757、IBM だけ）、Micro Focus ではないガイドを見つけた。
- microfocus.com の Enterprise Developer 7.0 のページはこのようなクライアントを拒否する（444）。ここではそれを日本語版で読んだ。

<a id="mf-copy-formats-icons"></a>

## Micro Focus：COPY の形式 2 から 4 の方言アイコン

形式 2 から 4 の `COPY` の枠もアイコンも見つかりませんでした。結論：[compatibility.md](../dialects/compatibility/options.md#ソース中のオプション)。

ここにあるマニュアルのほかに調べたもの（2026-12-17）：

- ウェブで、"Micro Focus COPY statement PREFIXING Hitachi format 2 dialect icon" と "Micro Focus COBOL COPY DISJOINING JOINING Fujitsu syntax directive"。
- 見つけた microfocus.com のページはスクリプトで埋められるもので、ダウンロードしても何も表示しません。
- Wayback Machine はオフラインでした。

<a id="mf-directives-13-15"></a>

## Micro Focus：レベル 13 から 15 の指令の一覧

レベル 13 から 15（Net Express 5.1 WS2 から 6.0 SP1、Visual COBOL R1）の指令の一覧は見つかりませんでした。結論：[compatibility.md](../dialects/compatibility/options.md#ソース中のオプション)。

Wayback Machine で（その CDX、2026-12-17）：

- `sx50` と `sx40sp2` には `cy…` ページがありますが、`cyadir.htm` はありません。
- `sx40` と `sx60` は目次のみ（`cytocc.htm`、および `sx40` の `cypubb.htm`）。
- `nx31`、`nx40`、`nx51`、`nx60`、`sx40sp1` には何もありません。
- supportline.microfocus.com の `nx50` と `sx51` は "Temporarily Offline" と回答しました。

<a id="mf-ms-web-search"></a>

## Micro Focus：指令 MS

`UPDATE` のない数値項目、`FROM` と `TO` の併用、`BACK` と `FORE`、あるいは `COMP-0` を変えるものについては何も見つかりませんでした。結論：[compatibility.md](../dialects/compatibility/options.md#ソース中のオプション)、指令 `MS`。

2026-12-17 にウェブで調べた：

- `Micro Focus "MS" directive ACCEPT numeric field without UPDATE spaces initial display "Microsoft COBOL"`（Visual COBOL 2.3 から 6.0 の HRLHLHDMSO01U909、Reuze 6.0 の lhdmso01、Mainframe Express 2.5 の atamso、いずれも同じ語）。
- `Micro Focus ACCEPTREFRESH screen section field FROM and TO "USING" ACCEPT directive`（2.3 から 4.0 の HRCDRHCDIR10 と Reuze の rhcdir10、`USING` と `TO` だけ）。
- `COBOL "DISPLAY" "WITH BACK" "FORE" color Microsoft COBOL OR "Micro Focus" screen BACK FORE phrase`（`BACKGROUND-COLOR` と `FOREGROUND-COLOR` だけで、Micro Focus、ACUCOBOL-GT、isCOBOL のもの）。
- `Micro Focus "COMP-0" "S9(5)" OR "S9(4)" "Microsoft COBOL" USAGE two-byte signed binary MS directive`（3.0 から 9.0 の HRLHLHDMSO01U906、`S9(4)`）。
- 変わったものはありません。

<a id="mf-noans85-iso2002"></a>

## Micro Focus：NOANS85 と ISO2002 のファイル状態

`NOANS85` と `ISO2002` が与えるファイル状態を述べるページはありません。結論：[compatibility.md](../dialects/compatibility/options.md#ソース中のオプション)。

2026-12-17 にもう一度調べ、これ以上のものは見つかりませんでした：

- Server Express 4.0 SP2（fhscod、emfsta、fhfsta）、1.0 と 2.0、および Object COBOL 4.1 の状態の表。ANSI'74 の列は 14 と 30 以降で空です。
- Net Express 5.0 の VS COBOL II の章（lhdvsc01）。コードを挙げるだけです。
- ウェブ（microfocus.com、Rocket コミュニティ）。`NOANS85` を "ANSI'74" と "file status" とともに、`ISO2002` を `RETURNING` と "file status" とともに検索しました。

<a id="mf-refused-directives-web"></a>

## Micro Focus：本の説明が足りないために拒否する指令

2026-12-17 に、`COBFSTATCONV`、`HOSTFD`、`INDD`、`OUTDD`、`BS2000`、`SWITCH-TYPE"3"`、`ARITHMETIC"OSVS"`、`PERFORM-TYPE"MVS"`、`RTNCODE-TYPE`、`DPC-IN-DATA` をウェブで検索しました。見つかったことと結論：[compatibility.md](../dialects/compatibility/options.md#ソース中のオプション)。

探した場所：

- Rocket の日本語マニュアル、amc.rocketsoftware.co.jp（Visual COBOL と Enterprise Developer 11.0、ファイル処理とメッセージの本も）。
- microfocus.com の古いマニュアル（REUZE Developer 6.0d、検索で見つかった Visual COBOL 2.3 から 9.0 のページで、そのサーバはプログラムを拒否する。Object COBOL 4.2 と 4.1.30 は今は 404 を返し、Wayback Machine にもない）。
- Rocket コミュニティ（community.rocketsoftware.com、Micro Focus の古いナレッジ ベースがある）、および Micro Focus のコミュニティ。

検索した語：

- 各指令を "Micro Focus" と "directive" とともに。
- `hoststat`、`CONVERTSTATUS`、"record area allocated at OPEN"。
- `INDD` を `ACCEPT`、`SYSIN`、"end of file" とともに。
- `SWITCH-TYPE` を `BS2000`、`TSW`、`USW` とともに。
- `ARITHMETIC"OSVS"` を "intermediate results" とともに。

<a id="mf-old-manuals-download"></a>

## Micro Focus：古いマニュアルのダウンロードの終わりと、その中の実行時の規則

[tools/mf-manuals](../../../tools/mf-manuals/README.md) のダウンロードは終わりました。Wayback Machine にはこれらの本のほかの部分はありません。取ってきた本は、まだわからない実行時の規則（[semantic-rules.md](../execution/semantic-rules.md#実行時の規則)）について新しいことを何も書いていません。一つの版で数が一つ違うだけです。2026-12-21 に確かめました。

ダウンロードの状態を、`jobs.sh` の 23 冊すべてについて `tools/mf-manuals/cdx.txt`（2026-12-15 の CDX の一覧）と、`list-ed21.tsv` と `list-see60ux.tsv` とで照らし合わせました：

- 一覧にあるファイルは 20 個を除いてすべて `reference/micro-focus/` にあります。
- 2026-12-21 に 22 個を、すべての取得時点と接頭辞でもう一度求めました。Mainframe Express 3.0 の `lhdebu01.htm` と `lhdebu06.htm`（Debug Module）は取れました。残りの 20 個についてアーカイブの答えは 404 か、ファイルの代わりのページでした：Object COBOL 4.1 の図 16 枚（`lrclan06.gif` から `lrclan27.gif`、`lrfrnt01.gif`、`lrpdf301.gif` から `lrpdf306.gif`）と、Net Express 5.0、Server Express 4.0 SP2 と 5.0、Mainframe Express 3.0 の `lhpdf60t.htm`。
- 目次にあって `cdx.txt` にないページ（たとえば Server Express 4.0 SP2 の `lh` ページ 304 個。その英語の言語リファレンスは amc のミラーから取りました）は、これらの接頭辞ではアーカイブにありません。

調べた本、つまり `MF-run.toml` の頭書きにまだない本：Mainframe Express 2.5 SP1 と 3.0、Server Express 2.0.11 SP1 と 4.0、Object COBOL Developer Suite 4.1.40 と 4.2、英語の Server Express 4.0 SP1、英語の Enterprise Developer 2.1 の残り（頭書きにあるのは HRLHLHPDF401 まで）、Net Express 5.0 WrapPack 3 と 5.1 WrapPack 1。書いてあること：

- 内側のプログラムの `SORT-RETURN`：この特殊レジスターは S9(4) COMP で、16 を入れると整列を終えるとだけあります（Mainframe Express 3.0 の `lhclan`、`lhpdfc04`、`lhpdfa01`、ほかの本も同じ）。GLOBAL 句があるとき大域名になると書かれているのは `LINAGE-COUNTER`、`LINE-COUNTER`、`PAGE-COUNTER` だけです。
- 宣言（`USE`）：前に調べた本と同じ規則です（Mainframe Express 3.0 の `lhpdfc0c`、2.5 SP1 の `lrpdfc`、Enterprise Developer 2.1 の `HRLHLHPDFC0C`）。閉じたファイルについては何もありません。
- 符号が分離していない項目の `DISPLAY`：同じ形式 1 の一般規則 1 です（"converted to USAGE DISPLAY with separate sign"、Mainframe Express 2.5 SP1 の `lrpdf8`）。`COMP-3`、`SIGN LEADING`、`COMP-X` を表示する例はありません。
- 浮動小数点：式が浮動小数点で評価されるとき "all truncation of intermediate results ceases"、また "Floating-point results are, by their nature, inexact and may vary across platforms by a small degree" とあります（Mainframe Express 3.0 の `lhpdf603`、Server Express 2.0.11 SP1 と Object COBOL Developer Suite 4.1.40 の `lrpdf6`）。精度はありません。
- ゼロ除算："the results of division by zero when no ON SIZE ERROR phrase is specified are unpredictable" とあります。`CHECKDIV` は前の本と同じです（Mainframe Express 3.0 の `lrpdf6`、Server Express 2.0.11 SP1 と Object COBOL Developer Suite 4.1.40 の `cyadir`）。
- 行順ファイル：`REWRITE` と実行時スイッチ N、T は前と同じです（Mainframe Express 2.5 SP1 の `lrpdfb`、Enterprise Developer 2.1 の `HRLHLHPDFB05`）。RM/COBOL のページは同じ長さのレコードを求めます（Mainframe Express 3.0 の `lhdrmf01`、`HRLHLHDRMF01U921`）。レコードより長い行や、前に NUL のない制御文字については何もありません。
- 再帰：やはり食い違う二つの文があります（Server Express 2.0.11 SP1 の `lrpdfx`："The RECURSIVE clause is also implied for a program in which the Local-Storage Section is specified"、Object COBOL Developer Suite 4.1.40 の `lrpdf3`："The COBOL system allows recursion in programs if and only if a Local-Storage Section appears in the program"）。
- レベル 13 から 15 の組み込み関数：これらの本はどれもそのレベルではありません。ここにある Net Express 6.0 のページ（`lhpdf790`）にも一覧はありません（[上](#mf-functions-13-15)を参照）。

違う数：Server Express 2.0.11 SP1 の `lrpdf6.htm` では `ARITHMETIC"MF"` が "evaluates each intermediate result using an internal floating-point register of 38 decimal digits" とあります。ここにあるこの文のほかの 24 の写し（Net Express 4.0 から 5.1 WrapPack 1、Server Express 2.2 SP1 から 5.1 WrapPack 2、Mainframe Express 3.0、Enterprise Developer 2.1 の `HRLHLPDF603S005`、Visual COBOL 11.0 と 12.0）は 40 です。

## Micro Focus：Enterprise Developer 2.1 から 2.3 の英語の図とマネージ COBOL リファレンスの図

2026-12-21、レベル 16 から 18 の厳格モードの仕様のために調べたもの。

- **2.1 の英語の言語リファレンス**（`reference/micro-focus/enterprise-developer-2.1-en`、2013 年に保存された documentation.microfocus.com の infocenter）。
  - ここにある画像で 3.0 とバイトが同じもの：`HRLHLHCLAN20IMG`、`HRLHLHCLAN24IMG`、`HRLHLHCLAN26IMG`、`HRLHLHPDF308IMG`、`HRLHLHPDF309IMG`、`HRLHLHPDF333IMG`、`HRLHLHPDF509IMG`。5.0 とバイトが同じもの：`HRLHLHPDF212IMG`、`HRLHLHPDF325IMG`、`HRLHLHPDF421IMG`、`HRLHLHPDFX14IMG`、`HRLHLHPDFX16IMG`、`HRLHLHPDFX17IMG`。
  - 2.1 の `HRLHLHPDF310IMG` は `literal-5` を描き、2.1 から 2.3 の日本語の `lrpdf310` は `整数-5` を描く。
  - ページが参照するが最初のダウンロードになかった画像は、Wayback Machine から取得し `reference/micro-focus/enterprise-developer-2.1-en` に置いた（`http://web.archive.org/web/<ts>id_/http://documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.enterprisedeveloper.eclipsewin/<image>`）：`DELEGATEID2010IMG-low.png`（20130614080535）、`VALUETYPEID2010IMG-low.png`（20130614092427）、`GUID-429DB6B2-…-low.png`（20130614095032）、`GUID-A39F9673-…-low.png`（20130614103640）、`GUID-BAE7479C-…-low.png`（20130614105518）はいずれも 3.0 とバイトが同じ。`INTERFACEID2010IMG-low.png`（20130614063048）は 5.0 とバイトが同じ。
  - 保存なし（CDX 照会、2026-12-21）：`ENUMID2010IMG`（記録はあるが "not archived" が返る）、`OPERATORIDEXT2010IMG`、GUID-56C6A560、GUID-7E83ECBD、GUID-924AD690、GUID-C49355E8、GUID-CAD90412、GUID-08D4E27F、GUID-451A097C、GUID-BA83AAC3、`HRLHLHPDF323IMG`、`HRLHLHDEBU04IMG`、`HRLHLHOOXT01IMG`、`HRLHLHPDFC49IMG`、`HRLHLHDRMF01IMG`、`02`、`07`、`08`、`HRLHLHPDF605IMG`、`607`、`804`、`805`、`821`、`822`、`922`、`HRLHLHPDFB06IMG`、`B09`、`B10`、`HRLHLHPDFC11IMG`、`C14`、`C48`、`C55`、`ITERATORID2010IMG`。
  - 2026-12-25 に再調査（T0486）。`ENUMID2010IMG-low.png` は現在取得でき（保存 20130614123505）、3.0 と同じバイトなので、仕様 ENUMID2010IMG は 2.1 を挙げ、2.1 から 2.2 Update 1 の日本語版の図 lhpdfx15 は仕様から外しました。上の一覧のうち T0103 が amc の 2.1 のサイトから取得しなかった残り 16 の名前と `SOLARHRLHLHPDF810IMG` は今も保存がありません：
    - URL ごとの CDX と availability API は何も返しません；
    - `help/topic/` への前方一致とフィルタ付きの CDX 照会は 503（"Temporarily Offline"）を返します；
    - 他の 14 の infocenter ID（`visualcobol.eclipsewin`、`enterprisedeveloper.visualstudio` など）にも `DELEGATEID2010IMG-low.png` の保存はありません。
  - amc の 2.1 のサイト（`https://www.amc.rocketsoftware.co.jp/manuals/ED21/html/<picture>`）は 18 個すべてを提供し、ED22 と ED22U1 も同じバイトです。`reference/micro-focus/enterprise-developer-2.1-en` に保存しました。2026-12-25 の ED21 についての PM の決定（下記）から 2.1 の根拠になり、T0485 で使いました：
    - 3.0 と同じバイト：`OPERATORIDEXT2010IMG`（B-NOT、B-LEFT、B-RIGHT と EXTENSION あり）、`ITERATORID2010IMG`、GUID-56C6A560、GUID-451A097C、GUID-BA83AAC3、`HRLHLHDEBU04IMG`（cd-name なし）、`HRLHLHOOXT01IMG`、`HRLHLHDRMF01IMG`、`02`、`08`、`HRLHLHPDF607IMG`、`HRLHLHPDFC48IMG`；GUID-08D4E27F は 3.0 と 5.0 と同じバイト；
    - `HRLHLHPDFC49IMG` は日本語版 2.2 から 2.2 Update 2 のバイトで、3.0 のものではありません；
    - 比べる 3.0 の写しがないもの：`HRLHLHPDF323IMG`（OCCURS 書き方 2、UNBOUNDED なし、lrpdf323 と同じ）、`HRLHLHPDFC55IMG`（SET ADDRESS OF、OF に下線なし）、`SOLARHRLHLHPDF810IMG`（CALL、HRLHLHPDF804 が参照）。
  - 2.1 のサイトが英語版をどこまで保っているか：Wayback Machine が保存した英語版 2.1 の図 140 個のうち、ED21 は 139 個を同じバイトで提供します。異なる 1 個 `INTERFACEID2010IMG` は、ED21 では日本語版 2.1 から 2.2 Update 2 の古いバイトで、保存のほうが 3.0 のバイトです。ED21 が古いファイルの代わりに 3.0 のファイルを提供する例は見つかりませんでした。決定の根拠の例は ED22U1、ED22U2、ED23 のものです。PM は 2026-12-25 に ED21 を 2.1 の根拠と認めました（T0486）。ED22U1、ED22U2、ED23 は引き続き除きます（T0102）。T0485 はこれにより `OPERATORIDEXT2010IMG`、`ITERATORID2010IMG`、GUID-451A097C、GUID-BA83AAC3、`HRLHLHDEBU04IMG`、`HRLHLHOOXT01IMG`、`HRLHLHPDFC48IMG` の仕様を 2.1 からとし、`HRLHLHPDFC49IMG@2.1-2.2U2` を作りました。文法は `OPERATOR-ID` の `B-NOT`、`B-LEFT`、`B-RIGHT` をすべてのレベルで受け付けます。
- **8.0 で欠けているとしていた唯一の図**（T0485、2026-12-25）：BKCICIADISS053（Adis、両方のキー一覧でのキーの定義）の GUID-1BC55C38。`https://www.amc.rocketsoftware.co.jp/manuals/VC80/Eclipse/GUID-1BC55C38-70C5-4673-A6BA-8496B90FCEF5-low.png` が返し、ED80 も同じバイトです。キー一覧の流れ図で構文ではないので、`lists/old.tsv` の行を `not-syntax` にし、8.0 に欠けている図はなくなりました。`reference/micro-focus/visual-cobol-8.0-ja` に保存しました。
- **2.2 から 2.3 は 2.1 からの推定。** 英語のページで 2.1 を書く仕様は 2.2 から 2.3 も書く（"2.1 にあるものは 2.2 から 2.3 も持つ"）。これは推定で、読んだものではない：
  - 2.2 から 2.3 の英語のページは見つからない。
  - 2.2 から 2.3 の日本語の図は英語の図より遅れている（2.2 Update 2 の `lrpdf603` はまだ OPTIONAL を描かない）。
- **2.1 から 2.3 の日本語のマネージ COBOL リファレンス**：`https://www.amc.rocketsoftware.co.jp/manuals/{ED21,ED22,ED22U1,ED22U2,ED23}/html/<page>`、保存先は `reference/micro-focus/enterprise-developer-{2.1,2.2,2.2-u1,2.2-u2,2.3}-ja/GUID-*`、85 の JVM ファミリー（`flag: none`）のページ。2026-12-22 に画像の SHA-256 で Visual COBOL 3.0 のページ（`…/manuals/VC30/Eclipse/<page>`）と比べた。以下の組はファミリーを数え、1 つのファミリーが 2 つの組に入ることがある（一部の版でバイトが違い、別の版ではページがない）ため、67 + 17 + 29 は 85 より多い。
  - 67 ファミリーは 5 版の一部またはすべてで 3.0 とバイトが同じ画像を参照する。その仕様はそれらの版を書く。
  - 17 ファミリーは 2.1 から 2.2 Update 2 でバイトの違う画像を持つ。2.3 は 3.0 とバイトが同じ。UNSTRING（GUID-09861D8F、2.2 Update 1 と 2）と文の一覧（GUID-37768407）は同じ構文を描くので、3.0 の仕様がそれらの版を書く。残りの 15 は `@2.1-2.2U2` として書き写す（STRING は `@2.2U1-2.2U2`）。
  - これらの図にないが、Visual COBOL for Visual Studio 10.0 の Cumulative Changes がそれより早い版としているものは、3.0 の仕様の `known:` 行にする：コンストラクター、デリゲート、反復子、インデクサーのメソッド シグネチャと CONSTANT は 2.2 Update 1（p. 79）、名前付きパラメーターは 2.2（p. 84）、メソッドの SYNC は 2010 R4（p. 95）。コンストラクターのアクセス修飾子と STATIC は 2.1 の別のページにある（HRLHLHPDFX06、GUID-AD6B1202）。
  - 6 ファミリー（GUID-123C80FB、129A6E5F、7FC564F6、81641E74、C13D0E12、DFCD0020：コレクションのリテラルのキー、INVALID KEY と終わりの語、型のないレベル 78 のフィールド）のそれ以外の新しい構文には、より早い日付がない。文法は 2.3 より前の版に印を付ける。見出しのないコンストラクターの文と、READ で定数のキーの後の INVALID KEY と END-READ は、2.1 の例にある（GUID-AD6B1202、GUID-07B98262）。
  - 29 ファミリーは一部の版でページがないか、ページが別の画像を描く。INSPECT、STRING、UNSTRING（2.2 Update 1 より前はページがない）は 2.1 の言語リファレンスの文なので `before: accepted`。ASSEMBLY-ATTRIBUTES は英語の 2.1 の HRLHLHPDF212 の文で 2.1 と 2.2 を書く。メソッド シグネチャ（2.2 Update 1 から、p. 79）と ATTRIBUTE-ID（2.3 から、p. 71）は `before: flagged`。
  - 2.1 から 2.3 の式のページ（GUID-CF8F85BD）は expression、単項式、二項式、メソッド呼び出し式、添字式、literal、identifier しか描かず、3.0 の 14 の式を描かない。10 は `before: accepted`：オブジェクト プロパティ、連結、object-view、type of identifier は英語の 2.1 の言語リファレンス（HRLHLHCLANU045F008、014F006、045F010、045F013）による。TABLE OF、SIZE OF、INSTANCE OF、括弧は 2.1 のマネージのページの例による。RUN（2.2、p. 84）と METHOD（2.1、p. 88）は Cumulative Changes による。4 は 2.1 のどのページにも出ないので `before: flagged`：CONTAINS、角括弧の部分参照、NEW と連鎖コンストラクターのプロパティ初期化（PROP）。
- **マネージのページは Wayback Machine にない**（2026-12-22）。
  - `documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.enterprisedeveloper.eclipsewin/GUID-` の CDX（前方一致、2012 年から 2025 年の 16075 件）には、JVM ファミリーの 42 ページと 85 画像のどれもない。
  - それらの ID で `help/topic/` 全体を絞り込んだ照会は 503（"Temporarily Offline"）を返した。
  - したがって 2.x の英語の図はそれらの版を決めない。決めるのは日本語の図と Cumulative Changes。
- **TRY：CATCH の一意名を省略できるのはどのレベルからか**（2026-12-22）。レベル 16 から。レベル 12 から 15 では必要。
  - レベル 12：Net Express 5.0 の `lhpdfc0h.htm`（`reference/micro-focus/net-express-5.0`、Wayback 20061018190417）は各 `CATCH` の `identifier-1` について構文規則と一般規則を持ち、省略の規則はない。その画像 `lhpdfc0h.gif` は保存なし（`2006`、`2007` は 404）。Server Express 5.0 と 5.1 の日本語の `lrpdfc0h.gif` は `{ CATCH 一意名-1 無条件文-2 } ...` を描き、2.1 から 2.3 の日本語の図とバイトが同じ。
  - レベル 16：英語の 2.1 の `HRLHLHPDFC0H`（Wayback 20130310212748）は 3.0 の画像 `GUID-56C6A560-…-low.png` を参照し、一般規則 "If identifier-1 is omitted, it is equivalent to specifying the special register EXCEPTION-OBJECT" を加える。画像は保存なし（`20130310212748`、`2013`、`2014` は 404）。2.1 のマネージ COBOL リファレンス（`GUID-A29D74AC`）は `CATCH` と `FINALLY` を角括弧で描く。
  - レベル 12 のテストの根拠である Net Express 5.0 の予約語表（`lhares01`）は `TRY` と `CATCH` を語として挙げるだけで構文を描かないため、これと矛盾しない。
  - レベル 13 から 15：ページは見つからない。レベル 12 の規則のまま。
- **2.x になかった言語リファレンスの図族**（T0102、2026-12-22）。この 55 の図族は、いまどれも 2.1 を名指すか、2.x 用の仕様を持つか、`before:` を持ちます。
  - `https://www.amc.rocketsoftware.co.jp/manuals/{ED21,ED22,ED22U1,ED22U2,ED23}/html/<page>` の図を VC30 の図と SHA-256 で比べました。289 のファイルを `reference/micro-focus/enterprise-developer-<v>-ja`（`sources.tsv`）に置き、ED23 の RM/COBOL バージョン 12 の章の 3 ページ（GUID-B364669E、GUID-C343BC7C、GUID-728852C4）も加えました。
  - 2.1 から 2.3 のページが参照する 15 図族の図は 3.0 と同じバイト列です（JVM の DISPLAY、ACCEPT、EXIT、GOBACK、SORT、MOVE 文、ローカル宣言、型指定子、メソッド名、DECLARE、コレクションの CREATE と RESET、RM/COBOL バージョン 2.0 の章の ASSIGN、ORGANIZATION、STOP RUN）。BKUIUIWNSYS003F003 の 3 つの図は 2.2 Update 1 からです。
  - 違う構文で描き直されたため `@2.1-…` の仕様にしたもの：クラスとその見出し、JVM リファレンスの SET、メソッドの見出し（GUID-8A2449BE、2.1 から 2.2 Update 2 と 2.3）、RM/COBOL バージョン 2.0 の章の ACCEPT、DISPLAY、符号と USAGE、そして 2.1 から 2.3 が 60D の図で描く HRLHLHPDF60B と 60C の比較条件（lhpdf605.gif、HRLHLHPDF605IMG-low.gif）。
  - 3.0 のコピー：2.x の仕様が挙げる 85 枚の図を `https://www.amc.rocketsoftware.co.jp/manuals/ED30/Eclipse/<file>` から取得し（2026-12-22）、`reference/micro-focus/enterprise-developer-3.0-ja` に保存しました（`sources.tsv`）。ED23 にもある 83 枚は ED23 のコピーと同じバイト列です（GUID-8A2449BE は VC30 とも同じ）。そのため「3.0 と同じバイト列」とする仕様は、保存したコピーを根拠にできます。ED30 にないもの（404）：HRLHLHDRMF04IMG。RM/COBOL バージョン 2.0 の章だけの図です。
  - 3.0 と同じバイト列の 15 枚の図を 2.1 のページの本文と照合しました：11 枚は一致します。4 枚は一部が図だけに頼ります。amc は 2.x のバンドルで 3.0 のバイト列を配信するためです：DISPLAY の literal と WITH NO ADVANCING（GUID-0740A5E1）、EXIT の CYCLE（GUID-331BF2A9）、メソッドの constraints-paragraph（GUID-2D5E9319）、MOVE が送る literal（GUID-CC6330AE）。各仕様は `#` 行にそう書いています。
  - 「Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0」（`reference/micro-focus/visual-cobol-12.0-eclux-en`。PDF は `docs-be.rocketsoftware.com/bundle/visualcobol_rn12_120_pdf/raw/resource/enus/…vvc120.pdf` にあり、`api/…/resource/` の URL は JSON のメタデータを返します）による年代：U 関数は 2.2 Update 2（84 ページ）、XML GENERATE の NAME、TYPE、SUPPRESS は 2.2 Update 2（84 ページ）、フィールドの CONSTANT は 2.2 Update 1（88 ページ）、ATTACH と DETACH は 2.2（92 ページ）、`$REGION` と DBCS、KANJI、JAPANESE の字類テストは 2.3 Update 1（75、76 ページ）、DECLARE は 2.0（101 ページ）。
  - `JAPANESE` はこの一覧より古く、NCHAR の章は COBOL 3.2（水準 10。HP が MPE/iX 5.0 向けに印刷した Additional Topics の additional-topics-49.htm、`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0`）、Net Express 5.0（`lhedbc0u.htm`）、英語版 2.1（HRLHLHEDBC0U）でこの字類条件を持っています。そのため文法は水準 10 から持ちます。「new and updated」はこれも含みます（T0239）。
  - amc は 2.x のバンドルで 3.0 のファイルを返します：その版のどのページも名指さない図（ED22U1 と ED22U2 の GUID-19C46888 と GUID-BEFE7D3F、ED22U2 の EQUAL と EQUALS を含む GUID-DAF10DD2、ED23 の GUID-C858519F）や、2.x のページが古い図を描いているのに 3.0 の名前で返る図です。そのため、2.1 の英語ページが参照するファイル名だけで年代を決めた図は使いません：`STOP ITERATOR`、`INSPECT` の書き方 5、`ITERATOR-ID`、`XML PARSE` は英語の 2.1 の本文から書き写しました（HRLHLHPDFC06、HRLHLHPDF90C、2.1 から 2.2 Update 1 の日本語の HRLHLHPDFX14、HRLHLHPDFC0F）。
  - amc の ED21 から ED23 で読んだもの：HRLHLHDBCS0ZU903（「DBCS and KANJI class tests are not supported」）、HRLHLHPDFC06、HRLHLHPDF809、HRLHLHPDF90C、HRLHLHPDFX14、HRLHLHPDFC0F、HRLHLHPDF60B、60C、60D、HRLHLHDRMF01 と HRLHLHDRMF01U901 から U935、GUID-09EFFEEC、GUID-4ED9B3DC（文の一覧。ED21 から ED22U2 に ATTACH と DETACH はない）、BKUIUIWNSYS003F003。
  - 404 だったもの：5 つの版すべての HRLHLHDRMF01U901、902、905、910、925 から 935。ED23 の U906 と U907。ED21 の BKUIUIWNSYS003F003。ED23 より前の GUID-E7356F19。ED22U2 より前の GUID-FF194F09。5 つの版すべての GUID-9D3EA245（`$REGION`）。5 つの版すべての図 GUID-501EA7C4、AA225442、AB420206、CEC56D88、30277FCB、E8D2C1D1、63DF25DD、5654E958。ED23 より前の C858519F、4D853FB7、B06EF9E6、EE1CD0E2、120E9C49、1CDEB574、279929B9。
  - 2.3 Update 1 の `$REGION`（2026-12-25 に検索、T0404）：`ED23U1/html/` でも GUID-9D3EA245 は 404 で、ED23U1 の HRLHLHCOMP0J（条件付き翻訳）は `$IF`、`$ELSE`、`$END`、`$DISPLAY` だけを挙げます。GUID-9D3EA245 が最初にあるのは ED23U2 と VC23U2 です（GUID-C858519F）。12.0 の Cumulative Changes（75 ページ）は `$REGION` を 2.3 Update 1 とし、後のマニュアルとしてこれに従います：文法の印は `MF<VC-2.3-U1` です。
  - 12.0 と 10.0 の Cumulative Changes に年代のないもの：INSPECT の TRAILING、ブール型の COMPUTE、STOP ITERATOR、XML PARSE の各句、ACCEPT FROM ENVIRONMENT（書き方 6）、ALLOCATE、FREE、JSON GENERATE、RM/COBOL の章の CODE-SET、RECORD DELIMITER、CONTROL 句。
- **amc に残る 2.1 から 2.3 の英語の図**（T0103、2026-12-22）。ED21 から ED23 のサイトは、日本語のページの横に英語版の図を残しています。そのうち 63 を保存しました（`reference/README.md` の T0103 の 2 行）。
  - 年代の決め方：その版の読めるページが名指す図（`reference/micro-focus/enterprise-developer-2.1-en` の英語 2.1、日本語サイトに残る英語のページ、たとえば 2.2 Update 2 の GUID-FF194F09）は、その構文の年代を決めます。ある版のサイトにだけあり、その版の読めるページが名指さない図では、レベルを早めません。遅いほうの境界のままです（PM の決定、T0103）。
  - 読めるページで年代が決まるもの：`PERFORM` の書き方 3 の KEY と VALUE（2.2 Update 2 の GUID-FF194F09 が GUID-4FAFD785 を名指す）、SEPARATE のない TRAILING（2.3 の HRLHLHDRMF01U908 が GUID-120E9C49 を名指す）、BINARY(n)、COMP-4(n)、COMP-5(n)（2.3 の HRLHLHDRMF01U909 が GUID-19C46888 を名指す）、2.1 の USAGE BIT（英語 2.1 の HRLHLHPDF40Q が名指す GUID-BA7A2ACD）。
  - 英語 2.1 にないもの：>=、<=、EQUALS、EXCEEDS の前の NOT（HRLHLHPDF605IMG と演算子の表 HRLHLHPDF616IMG から 623IMG）、`CHAIN` の ON EXCEPTION と ON OVERFLOW（HRLHLHPDF812IMG）、`INVOKE` で省略できる OF と IS（HRLHLHPDF922IMG）、DATE-AND-TIME と DAY-AND-TIME（HRLHLHPDF802IMG）。
  - サイトにだけあるもの（早める根拠には使わない）：ED22U1 に初めて出る GUID-2C833D31、ED22U2 で描き直された `READ` の図 HRLHLHPDFB06IMG、B09、B10、ED23 で 4.0 のバイトを持つ HRLHLHPDFC11IMG、C14、GUID-924AD690、CAD90412、C7FFE7AA、HRLHLHPDF804IMG から 822IMG。
  - 404 が返ったもの：GUID-4FAFD785 は ED21、ED22、ED22U1、ED30、GUID-FF194F09 は ED21 から ED22U1、GUID-70A5E06D は ED23、HRLHLHPDF810IMG-low.png は ED21 から ED23、GUID-53ED6D97、0A73140E、2A637728、5A2A8882（`.png`）は ED21 から ED23、GUID-C343BC7C と GUID-B06EF9E6 は ED21 と ED22U2、HRLHLHDRMF04IMG は ED23、ED30/html/*（3.0 は ED30/Eclipse の下）。
  - Wayback Machine：GUID-70A5E06D（availability API）と HRLHLHPDF810IMG（CDX が空）の保存はありません（2026-12-22）。
  - NX から VC for VS 10.0 への Cumulative Changes は、`PERFORM` の KEY と VALUE、DATE-AND-TIME、POSITION、EQUALS、`SET` の ADDRESS OF、行順ファイルの RECORD DELIMITER の年代を示していません。

<a id="mfunit-failed-test-cases"></a>
## Micro Focus：MFUnit の失敗したテスト ケースのレポート

**2026-12-22 に再び調べ、見つかりませんでした**（台帳 T0027）：`mfurun` のテキスト レポートと JUnit レポートが失敗したテスト ケースをどう示すか、および `MFU-FAIL-RETURN-CODE` の値。結論は [mfunit.md](../execution/mfunit.md#調べた資料) にあります。

- docs.rocketsoftware.com はどのページの URL にもビューアーの同じ外枠を返します。検索（`POST /api/khub/clustered-search`）とトピックの内容（`GET /api/khub/maps/<map>/topics/<topic>/content`）は本文を返します。
- 「Fail message」：Visual COBOL と Enterprise Developer 7.0 から 12.0 の英語版と日本語版の「Example - text file results」（GUID-F0EE10E3）。Enterprise Developer 12.0 for Visual Studio のページは四つのテスト ケースを示し、三つが合格、一つがエラーで、エラーのものの下に `Fail message count : 000000000` があります。失敗したものはありません。
- 「Completed / Failed」：MFUnit のページはなく、Rocket のほかの製品のページだけです。
- 「MFU-FAIL-RETURN-CODE」：7.0 から 12.0 の「Test Output Examples」（GUID-82AD0B05）。値を示さずに使っています。
- 「\"Overall Result\" Failed」：再び GUID-F0EE10E3 と、日本語版 Visual COBOL 7.0 から 9.0 および Enterprise Developer 7.0 から 9.0 for Visual Studio の「例 - MFUnit テストの実行」（Jenkins）。このページが示すのは `mfurun` のコンソールで、レポートではありません：`Completed test case : MFUTASCI - Failed`、`Generating junit xml : TEST-MFUTASCI.xml`（フィクスチャとテスト ケースが同じ名前なので、ファイルがどちらの名前によるのかはわかりません）、`Overall Result : Failed` のサマリー。未決の点をどれも決めないので、ダウンロードしていません。
- メタデータ（`MFU-MD-`）：「Examples of using Metadata」（GUID-15EA3CE8）と「Using Dynamic Metadata」（GUID-2C988499）。日本語版はすでに `reference/` にあります。フィールドの名前と働きは示しますが PICTURE は示さないので、`mfunit.cpy` はまだそれらを宣言できません。

<a id="euc-halfwidth-kana-columns"></a>

## Micro Focus と Pro\*COBOL：桁の中の EUC 半角カタカナ

2026-12-22 に確認（台帳 T0154）。Micro Focus はソース行の桁をバイトで数えます。マニュアルによると、Shift-JIS の半角カタカナは EUC で 2 バイトになり、ソース コードがずれてコンパイルできなくなります。Pro\*COBOL については入力行の単位を示す Oracle のページがなく、そこで `--encoding` のバイトで数えるのは 2026-12-22 のユーザーの決定で、T0139 の間接的な証拠に基づきます（[上記](sql.md#procobol-multibyte-columns)を参照）。どちらもバイトで数えれば EUC の半角カタカナは 2 桁となり、二つの数え方が 1 文字を別々の領域に置くことはなくなります。推奨：T0123 の拒否をやめ、バイトで数える。

- **Micro Focus：ページの記述。**
  - FLAGEUC、メッセージ 1092："Source code contains SHIFT-JIS Katakana characters which will not compile on the target machine due to codes expanding to two bytes and moving source code." メッセージ 1090："Alphanumeric literals contain 8-bit Shift-JIS Hankaku Katakana characters which will expand into 16-bit codes on EUC."（Visual COBOL 8.0 for Eclipse on Windows、`HRCDRHCDIRCH`。Visual COBOL 8.0 と 11.0 の日本語版、同じページ ID：「これらの文字は、2 バイトに拡張されてソース コードが変更されるため、ターゲット マシン上でコンパイルされません」）。Messages Reference 12.0：COBCH1090、COBCH1091、COBCH1092（`nlk1742953220937`、`rmb1742953221009`、`oan1742953221084`、タイトルのみ）。
  - 可変長形式："this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters"（Enterprise Developer 2.1、`HRLHLHINTR01U999`。Visual COBOL 11.0 日本語版、同じ ID：「1 バイト文字では最長 250 文字まで、2 バイト文字では最長 125 文字まで」。Object COBOL 4.1 `lrintr.htm`、Server Express 5.1 日本語版 `lhintr.htm`）。上限は 250 バイトです。
  - 自由形式：UTF-8 のソース行の最大長はソースの 256 バイト（Visual COBOL 11.0 日本語版、`HRLHLHINTR01U008`）。
  - 用語集：列位置は "A character position within a print line"、文字位置は "the amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY"（Object COBOL 4.1 `lrglos.htm`、Visual COBOL 11.0 日本語版 `HRLHLHGLOS01` の列位置と文字位置）。用語集が述べているのは印刷行で、ソース行の桁にも同じ単位が当てはまるというのは推論です。
  - 混合定数：「プログラマーは DBCS コードの 2 つのバイトが分割されないようにする責任がある」（Visual COBOL 11.0 日本語版 `HRLHLHDBCS01S015`）。
  - EUC の半角カタカナは「ハイブリッド 2 バイト文字」で、ALPHABET IS には使えない（Visual COBOL 11.0 日本語版 `HRLHLHEDBC0I`）。
  - Object COBOL 4.1 Programmer's Guide 第 7 章（`prnals.htm`）：ツールでの編集とカーソル移動は "are by byte and not by character"、エディターでは "You cannot split DBCS characters across margin boundaries"。
- **Pro\*COBOL。** Bug 1885390（9.2.0 で修正）、11.1（E05740-04）と 10.1 の日本語 README：「SQL文に日本語半角かな文字を使用する場合に、SQLの長さが最大のリテラルより長いと、そのSQL文を保持する充填文字についてPro*COBOLで正しい長さが生成されませんでした」。生成される FILLER の長さ（バイト単位）の話で、入力の桁の話ではありません。ほかは [Pro\*COBOL：桁の中のマルチバイト文字](sql.md#procobol-multibyte-columns)を参照。
- **IBM、背景としてのみ。** "column: A byte position within a print line or within a reference format line. ... A column holds one single-byte character."（Enterprise COBOL for z/OS 6.4 Language Reference、SC27-8713-03、用語集）。
- **調べたが結果なし。**
  - Visual COBOL 11.0 日本語版（ローカル、全ページ）：半角カ、EUC、72/73 とバイト、桁、カラム、列。上記のページと、`$SET` の指令は 72 列以内という規則（`HRCDRHCDIR0X`、単位なし）のみ。
  - Server Express 4.0 SP1 から 5.1、Net Express 5.0 から 5.1、Mainframe Express 3.0（英語、ローカル）：katakana。Language Reference の DBCS のページ（`lhedbc0i`、`lhedbc0u`）とクラス ライブラリのメソッド（asDBKatakana、asSBKatakana）のみ。
  - Server Express 2.2、4.0 SP1、5.0、5.1 と Net Express 5.0 の日本語版（ローカル、Shift_JIS から変換）：半角カと EUC は 5.0 と 5.1 の `lhedbc01.htm` のみ（ALPHABET：EUC の半角カタカナは「シフト・コードと組み合わせて2バイトで使用される」、および NCHAR の例）。5.1 のソース形式のページ（`lhintr.htm`）はカラムと書き、可変長形式の上限は上記のとおり。EUC の桁についての記述はなし。
  - Pro\*COBOL for Windows スタート・ガイド 9.2 および 1.8.77 日本語版（J06341-01、https://docs.oracle.com/cd/F25597_01/document/oracle9i/920/windows/J06341-01.pdf、`reference/oracle/t0154/` に保存）：桁、バイト、EUC、カナの記述なし。
  - Web 検索、2026-12-22："Pro*COBOL 半角カナ EUC 72桁 バイト プリコンパイル"、"Micro Focus COBOL EUC 半角カタカナ ソース 桁 ずれ 2バイト 固定形式"、"\"Pro*COBOL\" \"1885390\""：Oracle のガイドと富士通、日立、NEC のマニュアルのみで、問いに答えるものはなし。
- **保存したページ（コミットしない）。** `reference/micro-focus/t0154/vc80-en-HRCDRHCDIRCH.html`（https://docs-be.rocketsoftware.com/api/bundle/visualcobol_dg4_80_html/page/HRCDRHCDIRCH.html）、`reference/micro-focus/t0154/msg12-*.json`（https://docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<page>）、`reference/oracle/t0154/J06341-01.pdf`。
- **Cobaltite にとっての意味。**
  - Shift_JIS または EUC のソース（`--encoding`）では、固定形式の領域（7、8 から 11、12 から 72、73 から 80）をそのエンコーディングのバイトで数えます。Micro Focus の読み取りも、上記の決定により Pro\*COBOL のブロックも同じです。二つの数え方が食い違うときの拒否はやめられます。
  - テストは `HRCDRHCDIRCH` と `HRLHLHINTR01U999` を名指しする：半角カタカナのために文字が 72 バイト目を越える EUC の行（73 から 80 桁として無視）と、同じ行を Shift_JIS にした場合（B 領域にとどまる）。
- **ほかの方言（台帳 T0157、2026-12-22）。** Cobaltite は MF、IBM、GC と、Pro\*COBOL がソースを読む場合にバイトで数えるようになりました。ほかの方言は Koopa の桁のままです。
  - IBM：上の用語集は SC27-8713-03 の 809 ページです。背景としてだけでなく、方言 IBM の規則として扱います。
  - GnuCOBOL：cobc 3.2（MSYS2 版）、`-std=default`、`mf`、`ibm`。固定形式の 1 行 `MOVE 'ｱｱｱｱｱｱ' TO K` に続けて `DISPLAY 'A' 'B'` を置き、`'B'` は Shift_JIS で 68 桁目から 70 桁目：Shift_JIS では `AB`、同じ行を EUC-JP（カタカナは各 X'8EB1'）にすると `A` を表示し、`'B'` がバイトで 73 桁目から 80 桁目に入りました。
  - 富士通 NetCOBOL 12.2 Language Reference（B1WD-3477-04ENZ0）の正書法（1.5）：領域は「character position」で決まり、ソース行をバイトで数えるとは書いていません（データについてだけ：「The number of character positions is equal to the number of bytes」、USAGE 句、5.4.17）。ソースの根拠にはしません。
  - ACUCOBOL-GT 8.1.3 Reference Manual：見出し領域は 73 桁目から 80 桁目。多バイト文字の桁についての記述はありません。
  - まだ調べていないもの：ILE、RM/COBOL、日立 COBOL2002、NonStop、ISO 規格。ページが見つかるまで Koopa の桁のままです。
  - テスト：`fixed_format_columns_count_bytes_of_the_encoding`、`pro_cobol_columns_of_euc_and_shift_jis`（apps/cobaltite-cli/tests/input.rs）、`columns_count_bytes_by_dialect`（crates/cobaltite-grammars）。

<a id="mf-tab-stops-in-bytes"></a>

## Micro Focus：マルチバイト文字の後のタブ位置

2026-12-22 に調査（台帳 T0215）。`SOURCETABSTOP` のタブ位置は行の桁で数え、Micro Focus の桁はソースのバイトです。そのためタブの前の 2 バイトの文字は、タブ位置までの桁のうち 2 桁を占めます。タブについて直接そう述べるページはなく、根拠は間接的（◐）で、桁そのものの根拠と同じ程度です。IBM と GC もプロジェクトのタブ長をバイトで数えます。

- **Micro Focus：ページの記述。**
  - `SOURCETABSTOP`：「Sets the tab stop boundary in effect. When the Tab key is pressed, the cursor advances n spaces to position itself on the next specified tab position」、「Setting NO-SOURCETABSTOP stops spaces being inserted when a tab is encountered」（Visual COBOL 8.0 for Eclipse on Windows、`HRCDRHCDIRCE`、`reference/micro-focus/t0215/` に保存。8.0 と 11.0 の日本語版も同じ ID）。タブ位置の単位は書かれていません。
  - タブは領域を決める前に展開されます：Upgrading to Visual COBOL for Visual Studio 10.0 の 15 ページ（GUID-66D06BD6）。IDE のタブでコードが 1 桁目から 7 桁目に入ることがあると書かれています。
  - 固定形式と可変形式の桁はバイトです：FLAGEUC のメッセージ 1092（`HRCDRHCDIRCH`）と `HRLHLHINTR01U999`（[euc-halfwidth-kana-columns](#euc-halfwidth-kana-columns)）。
  - したがってタブ位置は行の 1 桁、つまり 1 バイトです。文字で数えると、タブ位置が、それで領域に分ける桁とは別の尺度になってしまいます。
- **IBM。** ソースのタブをどう読むかを述べるページはありません。Enterprise COBOL 6.4（SC27-8713-03、SC27-8714-03）と COBOL for Linux on x86 1.2（SC28-3117-01、SC28-3118-01）では「horizontal tabulation」はコードページの表にしか出てきません。プロジェクトのタブ長とタブ位置（Koopa のもの）は IBM の桁、「a byte position」（SC27-8713-03、809 ページ）で数えます。
- **GnuCOBOL、実測**（cobc 3.2、MSYS2 ucrt64、`-std=default`、`mf`、`ibm` で同じ）：固定形式の 1 行で、リテラルの `DISPLAY`、空白 40 個、タブ、`"B"`。文字で数えるとタブは 64 で止まり `"B"` が表示されるはずで、バイトで数えると 72 で止まり `"B"` は 73 桁目から 75 桁目になります。

| リテラル | エンコーディング | タブの前のバイト | タブの前の文字 | cobc 3.2 |
| --- | --- | --- | --- | --- |
| `"あ"` | UTF-8 | 64 | 62 | `"B"` は無視 |
| `"ああ"` | Shift_JIS | 65 | 63 | `"B"` は無視 |
| `"a"` | ASCII | 62 | 62 | `aB` を表示 |

- **探したが見つからなかったもの。**
  - 手元の `reference/micro-focus/` で、Server Express 4.0 SP2、Object COBOL 4.1、Net Express 5.1 WS1、英語の Visual COBOL 11.0 と 12.0 から「tab stop」「tab position」「tab character」を検索：行順ファイル（実行時スイッチ T、`fhdire.htm`）、エディター（`utedit.htm`）、タブを空白に変換するよう求める RM/COBOL の移行の注意（`cgrmci.htm`）、CSQL-I-049（COBSQL は `SOURCETABSTOP"8"` だけをサポート）だけです。DBCS 文字の後のタブについては何もありません。
  - それより古いマニュアルにはこの指令がありません（Net Express 3.0 から 4.0、Server Express 2.0 と 4.0 SP2、Object COBOL 4.1）。
- **Cobaltite の処理。** `tokens::with_tab_stops`（crates/cobaltite-core）は、与えられた各文字の桁数でタブ位置を数えます。`SourceCharacters`（crates/cobaltite-cobol）は `--encoding` のバイト数を与えます。IBM と GC のタブはプロジェクトのもので、`ProgramArea` がバイトで数えます。テスト：`tab_stops_count_bytes_of_the_encoding`（apps/cobaltite-cli/tests/input.rs）、`tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce`（crates/cobaltite-core）。

<a id="micro-focus-include-column"></a>

## Micro Focus：++INCLUDE の桁

**2026-12-22 に調査。** 言語リファレンスは `++INCLUDE` を 8 桁目とし、指令 `PANVALET` のページは A 領域または B 領域とします。Cobaltite は文の構文規則である 8 桁目を採り、注記行またはプログラムテキストの行頭で、ほかの桁にある `++INCLUDE` は拒否します。結論：[compatibility.md](../dialects/compatibility/README.md) の `LIBRARIAN` と `PANVALET`。

- 8 桁目、「大文字でなければならない」：The ++INCLUDE Statement、Enterprise Developer 2.1（英語）と Visual COBOL 11.0（日本語）の HRLHLHCOMP0I。Object COBOL 4.1、Net Express 3.0 と 4.0、Mainframe Express 2.5 SP1 の `lrcomp`。
- A 領域または B 領域：PANVALET、Visual COBOL 11.0（日本語）の HRCDRHCDIR93。Object COBOL 4.1 の `cyadir`。
- 最新の Visual COBOL 12.0（英語）でも食い違いは残ります：The ++INCLUDE Statement、HETE0En8QamYlmViTKEfDA は「must begin in column 8」、PANVALET、J4cMXaAKOg3eOwXUuYa1dg は「starting in Area A or Area B」。Server Express 4.0 SP2（日本語）も同じく分かれます：`classic/lrcomp.htm` 18.4.2 は 8 桁目、`cyadir.htm` の PANVALET は A 領域または B 領域。
- `-INC` は両方のページで一致します：1 桁目（E9Gub0QV2IfurLXDqffFSw、LIBRARIAN の aDdDKFRpe93Kz7gBpzY9Rg）。PANVALET-INCLUDES-IN-COMMENTS（V0IyTIgAqQoj6LDYUYb8ZQ）は桁を述べていません。
- `reference/micro-focus/` のどの版にも、どちらかに決めるページはありません。「Area A or Area B」の記述は PANVALET 指令のページ（Object COBOL 4.1、Server Express 1.0 から 2.2 SP1、Visual COBOL 12.0）だけにあり、言語リファレンスにはありません。そのため注記行またはプログラムテキストの行頭で、ほかの桁にある `++INCLUDE` は拒否し、メッセージに両方のページ ID を示します。
- `PANVALET"1"` は文を無視し、「that is, no error message is generated」とします（J4cMXaAKOg3eOwXUuYa1dg）。注記行のほかの桁の `++INCLUDE` はどちらに読んでも何も起きないため、メッセージを出しません。プログラムテキストでは構文解析がそこで止まるため、拒否します。
- 自由形式：自由形式で `++INCLUDE` をどこに書くかはどちらのページにもありません（8 桁目も A 領域・B 領域も固定形式の用語）。そのため自由形式ではどの桁でも拒否します。
- 調べたが見つからなかったもの（2026-12-22）：Enterprise Developer 12.0 の「About Panvalet」「About Librarian」のページ（Mainframe Access のインストールで、桁の規則はない）。Wayback Machine は CDX API も Visual COBOL 6.0 のページ HRCDRHCDIR93 のキャプチャも 503 を返しました。

**TRUNCINC は最初の行より前だけ。** `TRUNCINC` は「$SET: Initial」で、それより後の `$SET` の `TRUNCINC` と `NOTRUNCINC` は Cobaltite が拒否します。

- Visual COBOL 12.0、TRUNCINC、BRiMJM_KwBhc0QKOTiep9A：「$SET: Initial」、値は 8 から 255、既定は `TRUNCINC"10"`。
- Visual COBOL 12.0、Key to Compiler Directives、lEF4ca4sYyeWktZC6C4gow：「Initial」は「only allowed on a $SET statement before the first line of COBOL code」の意味。
- Visual COBOL 11.0（日本語）HRCDRHCDIRCC：「$SET： 最初の行」が Initial の訳。Server Express 4.0 SP2 には TRUNCINC がありません（そこでは `TRUNCCOPY` が `++INCLUDE` の名前も扱いました）。

<a id="micro-focus-command-line-linkage-with-charsetebcdic"></a>

## Micro Focus：CHARSET"EBCDIC" での COMMAND-LINE-LINKAGE

**2026-12-22 に調査。** `COMMAND-LINE-LINKAGE` がメイン プログラムに渡すコマンド ラインを `CHARSET"EBCDIC"` で EBCDIC に変換するかどうかを述べたページはありません。Cobaltite はこの場合をプログラムの開始前に拒否します。`run` でもコンパイルしたプログラムでも同じで、パラメーターがなければプログラムは実行します。結論は [compatibility.md](../dialects/compatibility/README.md) の `CHARSET"EBCDIC"` にあります。

- COMMAND-LINE-LINKAGE、Visual COBOL 11.0（日本語）の GUID-5C6BEF2F：パラメーター（長さとテキスト）だけで、EBCDIC や CHARSET には触れていません。
- チューナー `command_line_linkage`、Visual COBOL 3.0 から 11.0 と Enterprise Developer 5.0 から 11.0（日本語、すべて `reference/micro-focus/`）の HRRTRHRTCF05：EBCDIC には触れていません。
- CHARSET、Visual COBOL 11.0 の HRCDRHCDIR1T：英数字のデータを受け取るか返すライブラリ ルーチンは EBCDIC では動作しない（そのデータは ASCII である必要がある）とだけあり、コマンド ラインには触れていません。
- Server Express 2.0 の Programmer's Guide to Writing Programs 8.11（`prnals`）：DISPLAY、ACCEPT、システムに渡す名前を変換するとあり、コマンド ラインは挙げていません。
- `ACCEPT … FROM COMMAND-LINE` も `CHARSET"EBCDIC"` では拒否します（`ACCEPT` の拡張で、8.11.2 は EBCDIC のデータではサポートされないとしています）。

<a id="mf-dollar-column"></a>

## Micro Focus：指令行の `$` の桁

**2026-12-22 に調査（台帳 T0182）。** 見つかった Micro Focus のページはすべて、`$SET`、`$IF`、`$ELSE`、`$END`、`$DISPLAY` の `$` を固定形式（と可変形式）では 7 桁目、自由形式では 1 桁目に置いています。それ以外の位置の `$` をコンパイラがどう扱うかを述べたページはありません。Cobaltite は MF ではこの行を拒否し、GC では固定形式と可変形式で cobc 3.2 と同じく読みます。自由形式で字下げした行は、これまでどおり指令ではありません。Koopa のテスト（自由形式の `Directives.stage` の `-[ $display ...]`）や `EXEC SQL` ブロック内の PL/SQL の `$` 行と同じ扱いで、ブロックの外ではどの方言でも拒否されます。結論は [input.md](../using/input/README.md#micro-focus-の指令)。

- `$SET`：「the $ character must be in column 7」（HHBUCHCOMP08、日本語版 Visual COBOL 8.0、11.0、Enterprise Developer 2.3）。固定形式では「place the $SET statement in column 7 on the first line of the program」（COBSQL、Visual COBOL 12.0 の vpw1742952351254）。
- 条件付きコンパイル：「a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source」（Enterprise Developer 2.1 の HRLHLHCOMP0J、Visual COBOL 11.0 の dWJcfTu5q8~Ds0KaT3rEyw、Visual COBOL 12.0 の AKAY0qIL~GWOgN13Eu~kiQ、Net Express 5.1 WP1 と Server Express 5.1 WP2 の `lhcomp0j`、Net Express 3.0 と Object COBOL 4.1 の `lrcomp`。後者は IF、ELSE、END のみ）。
- 自由形式：1 桁目が標識領域で、`$` は「special line (for example, directive, conditional compilation)」を表します（Free Format、Visual COBOL 12.0 の qEqyn_rdUHZxTI1S~ofKyA）。字下げした `$` はどの一覧にもありません。
- 可変形式：領域は固定形式と同じです（Visual COBOL 12.0 の OBGYGeKWSP4ZyaeXvNcpBQ）。
- 記述なし：Object COBOL 4.1 の `cyadir`（`$SET` の指令は「must not exceed column 72」とあるだけで `$` には触れない）。SOURCETABSTOP（HRCDRHCDIRCE）はタブを展開するだけなので、既定値 8 では `$` の前のタブで 9 桁目になります。
- GnuCOBOL、cobc 3.2 を `-std=default` と `-std=mf` で実測：`$` が 8 桁目や 12 桁目、タブの後、自由形式で字下げした `$SET`、`$IF`/`$ELSE`/`$END`、`$DISPLAY` はすべて受理され実行されます（12 桁目の `$SET CONSTANT` で `$IF ... DEFINED` が成立し、`$DISPLAY` は文字列を出力）。行の中でほかの文字の後にある `$DISPLAY` は「invalid symbol '$'」です。
- `EXEC SQL` ブロックの中では、プリコンパイラが何であれ、字下げした `$` 行は拒否しません。Micro Focus では、自由形式で 1 桁目が `*`、`/`、`D`、`$` 以外の行は「normal source line」（qEqyn_rdUHZxTI1S~ofKyA）なので、SQL プリプロセッサに渡る文のテキストです。cobc 3.2 は `EXEC SQL` をコンパイルしない（構文エラー、実測。その中の PL/SQL の `$IF` も「invalid IF directive」とする）ので、GnuCOBOL ではプリコンパイラが先にブロックを処理します。このブロックの外で GC の字下げした指令を読むことは未解決です（T0457）。
- 途中で見つけたもの：1 から 6 桁目に一連番号がある `$IF` が分岐を開かず、両方の分岐がコンパイルされていました。また、指令の前でタブ位置まで埋めたタブにより、行末がもう一度プログラムテキストとして読まれていました。どちらも修正済みで、テストは `mf_dollar_column` です。

<a id="mf-comp5-value-storage"></a>

## Micro Focus：COMP-5 と COMP-X で PICTURE を超える VALUE

**2026-12-22 調査（台帳 T0191、T0192）。** COMP-5 と COMP-X の VALUE は PICTURE ではなく記憶域で制限されます：`PIC 9(4) COMP-5 VALUE H"8AE9"` は 35561 です。COMP、BINARY、COMP-3、DISPLAY は PICTURE の制限のままです。結論：[semantic-rules.md](../execution/semantic-rules.md)（`comp-5 = "wraps"`）。

- `reference/micro-focus/enterprise-developer-2.1-en/` と `enterprise-developer-11.0-ja/`：HRLHLHCLANU943（記憶域が COMP-5 と COMP-X を制限し、"not affected by the TRUNC, COMP, and ALIGN Compiler directives"。H の値はマシンのバイト順に並ぶ数）、HRLHLHCLANU014F002（H"nn" 数字定数）、HRLHLHPDF40R（VALUE は "the range of values indicated by the PICTURE clause or the USAGE clause" の中で、ゼロでない桁の切り捨てはしない）。
- `visual-cobol-11.0-en/`：x8Z6XLzodKj7q_Fs5M9XZQ（VALUE 句、同じ規則）。oeQ~lmEDunT01ly3h64sHA（別の方言の書式規則）と tGuHT1MntqOzDg9S7O22DA（Report Section の VALUE）は "PICTURE clause" とだけ言う。NwOth74Esi1T1AIdlMUCvg は ACUCOBOL の USAGE のページで、MF ネイティブではない。
- `visual-cobol-11.0-ja/`：HRCDRHCDIR73（TRUNC が挙げるのは COMP、BINARY、COMP-4 だけ）と HRCDRHCDIR20（COMP-5"2"）。
- COMP-X で 9 の数を超える VALUE の例：`server-express-4.0-sp2/uiadis.htm`（`pic 9(2) comp-x value 126`）、`uisckb.htm`（`pic 99 comp-x value 255`）、`object-cobol-4.1/` にも同じもの。Visual COBOL と Enterprise Developer のフォルダーにはそのような例がなく、H の VALUE を持つ COMP-5 の例はどのフォルダーにもない。
- コンパイラーメッセージ（`vcedmessages-12.0-en/`、VC 3.0–11.0 ja の COBCH*.html、SE 4.0 SP2 のエラーページ）：PICTURE を超える VALUE についてのメッセージはない。

<a id="mf-dbcs-strictness"></a>

## Micro Focus DBCS"3"：PIC N の VALUE、英数字項目への MOVE、比較

**2026-12-22 に調査（台帳 T0190、T0193）。** 指令 `DBCS` のもとでは、DBCS 項目の `VALUE` に引用符で囲んだ定数を書くことも、DBCS 項目を英数字項目と比較することもマニュアルが禁じており、どちらも拒否のままです。DBCS 項目をより長い英数字項目に転記する場合はページ同士が矛盾しますが、`NODBSPACE` では DBCS の空白が 1 バイトの空白 2 個なので、x"20" で埋めます。結論は [compatibility.md](../dialects/compatibility/national-dbcs.md#micro-focus-の国別項目と-dbcs-項目)。

- `VALUE`：「if the category of the item is DBCS the literal in the VALUE clause must be of category DBCS」（VALUE Clause (DBCS)、HRLHLHDBCS0X、Visual COBOL 11.0 英語版 6Tlwicy59myjFRX_0OWDvA、Mainframe Express 3.0 `lhdbcs0x.htm`）。
- 引用符の定数：「A nonnumeric literal is of category alphanumeric, not DBCS, regardless of whether it includes DBCS characters」（Mixed Literals、HRLHLHDBCS01S015、日本語版「文字定数の項類は英数字であり、DBCS 文字の有無にかかわらず DBCS ではない。」、Visual COBOL 11.0 英語版 FuJ~ooc9Kph9kw~JYp22Bw、Server Express 4.0 SP2 `lhdbcs01.htm`）。
- 引用符の NCHAR 定数は指令 `NCHAR` のときだけです（`lhedbc01.htm`、ChaNz~ntN~q7s4oGmJTnsw）。「NCHAR および DBCS は、相互排他的な指令です。」（HRCDRHCDIR4J）
- MOVE (DBCS)、HRLHLHDBCS16（Visual COBOL 11.0 英語版 jSj7xr8gYPnWsUpxtWCAAA、12.0 6UlFPq15~cAD0ZgL729Pbw）：「can be mixed freely」、日本語版「受信項目の右側に全角の空白が埋め込まれる」。
- Mixed Data Items、40QTXoFe5w1Rp8oV1~mJeQ：DBCS 文字を含む英数字項目では「Each space character is represented by the SBCS code for space」。
- 一般の MOVE、coCjRdkXPXzYULBDaoBD8g（Visual COBOL 12.0 の Dia~MFEhXJ0FD4eLtnMpHQ、Server Express 4.0 SP2 `lhpdfa02.htm`、Object COBOL 4.1 `lrpdfa.htm`）：「If either the sending or receiving item is a DBCS (USAGE DISPLAY-1) item, then both must be DBCS items」。
- DBSPACE、HRCDRHCDIR2J：`NODBSPACE` では「2 バイトの空白文字は、2 字の ASCII の空白文字 (x"2020") になります」。`MF"7"` より上では `DBSPACE` が既定です。したがって最初の 2 ページは `NODBSPACE` では一致し、`DBSPACE` では一致しません。
- 比較条件：「Each operand must be either a group item or of class DBCS」（HRLHLHDBCS0ZU902、BhBiya9FNlxj9YI324stIA）、「Only the figurative constant SPACE(S) can be a DBCS literal」（HRLHLHDBCS01U777）。`DBSPACE"MIXED"` が関わるのは `SPACE` との比較だけです。
- 同じ文で変わらない版：Object COBOL 4.1、Net Express 3.0 から 5.1 WP1、Server Express 1.0 から 5.1 WP2（日本語版 5.0、5.1 も）、Mainframe Express 2.5 SP1 と 3.0、Enterprise Developer 2.1、日本語版 Visual COBOL 3.0 から 11.0、英語版 11.0 と 12.0。Wayback Machine の Net Express 3.1 `atdbcs.htm`（キャプチャ 20210622004630）。
- メッセージ：COBCH0281「Illegal use of DBCS field」と COBCH0215（Visual COBOL 12.0 のメッセージ）は規則を加えません。
- **見つからなかったもの：** DBCS の空白の半分（奇数バイト）を何で埋めるか（そのため拒否のまま）、この MOVE についてのナレッジベース記事やフォーラムのスレッド（2026-12-22 の Web 検索、amc.rocketsoftware.co.jp、microfocus.com、community）、NCHAR の MOVE の変換表。

<a id="mf-values-of-ssrange-and-comp-6"></a>

## Micro Focus：SSRANGE の 2 と 3、COMP-6 の 3 はどのバージョンからあるか

`SSRANGE"3"` は 3.0 で加わりました。3.0 より前に `SSRANGE"2"` があるかどうか、2.2 Update 2 より前に `COMP-6"3"` があるかどうかを述べるページはありません。これらは点 `UDI073` と `UDI074` です。

| 本 | SSRANGE の値 | COMP-6 の値 |
| --- | --- | --- |
| Server Express 1.0 から 5.1 の cyadir | 一覧なし："The level of SSRANGE support required" | 1、2 |
| Net Express 5.1 WrapPack 1、Server Express 5.1 WrapPack 2、REUZE Developer 6.0d の rhcdir6q と rhcdir21（英語） | 1 | 1、2 |
| 2.1 から 2.3 Update 2 の HRCDRHCDIR6Q と HRCDRHCDIR21（日本語） | 1 | 1、2 |
| Enterprise Developer 3.0 と 4.0 の Eclipse 版と Visual Studio 2015 版の同じページ | 1 | 1、2 |
| Visual COBOL 3.0 と 4.0 の同じページ。Enterprise Developer 3.0 と 4.0 の Visual Studio 2017 版の HRCDRHCDIR6Q | 1、2、3 | 1、2 |
| 5.0 から 11.0 の同じページ | 1、2、3 | 1、2、3 |

- 2 冊の Cumulative Changes（Server Express から Visual COBOL for Eclipse (UNIX) 12.0 へ、ファイルの 69 ページ。Net Express から Visual COBOL for Visual Studio 10.0 へ、58 ページ）の "What was new in 3.0"："SSRANGE - this directive now has an additional option (3), which permits zero-length reference modified items at run time when bounds checking." 新しいのは 3 だけで、どちらの本もほかの箇所で SSRANGE に触れていません。
- したがって、一覧に 1 しかないことは 2 がないことの証明になりません。Enterprise Developer 3.0 と 4.0 の Eclipse 版のページは、3 を持つ製品より古い内容です。
- `COMP-6"3"` は、Enterprise Developer 2.2 Update 2 から `ACU` が設定するものの一覧にあり（GUID-338E190E）、COMP-6 のページより先です。どちらの変更の本も COMP-6 の値に触れていません。
- ウェブで調べたもの：2.3 Update 2 の Visual Studio 2012 版と 2015 版、2.3 と 2.3 Update 1 の `html2/`（www.amc.rocketsoftware.co.jp/manuals）は、どれも 1 と、1、2 です。2.1 と 2.2 の `html2/` は 404 を返します。5.1 の英語のページは docs-be.rocketsoftware.com にあります（`netexpress_ug_51wrappack1_html`、`serverexpress_dg_51wrappack2_html`）。

<a id="mf-perform-type-section-ends"></a>

## Micro Focus：PERFORM-TYPE と節の終わり

`PERFORM-TYPE"OSVS"` と同類の値では、Server Express 4.0 SP2 から（Enterprise Developer 2.1 から 4.0 を含む）、節の終わりとその最後の段落の終わりは別の場所です。それより前のリリースでは同じ場所です。`"RM"` ではどの本でも別の場所です。

| 本 | メインフレームの値での節の終わり |
| --- | --- |
| Object COBOL 4.1、Object COBOL Developer Suite 4.1.40 と 4.2、Server Express 1.0、2.0、2.0.11 SP1、2.2 SP1 の cyadir。COBOL for UNIX 5.0（HP MPE/iX） | 同じ場所 |
| Server Express 4.0 の rhcdir53（英語） | 同じ場所 |
| Server Express 4.0 SP2、Net Express 5.1 WrapPack 1、Server Express 5.1 WrapPack 2、REUZE Developer 6.0d の rhcdir53（英語） | 別の場所 |
| Server Express Remote Development Option、Visual COBOL 7.0 と 8.0 の HRCDRHCDIR53（英語） | 別の場所 |
| Enterprise Developer と Visual COBOL の 5.0 から 11.0 の HRCDRHCDIR53（日本語） | 別の場所 |
| Enterprise Developer 2.1 から 4.0 と Visual COBOL 2.3 Update 2 から 4.0 の HRCDRHCDIR53。Server Express 5.1 の rhcdir53（日本語） | 同じ場所 |
| Server Express 5.0 の rhcdir53（日本語） | 記述なし：この文があるのは `"RM"` だけです。このリリースは 4.0 SP2 と 5.1 の間にあります |
| Server Express 4.0 SP2、5.0、5.1 の cyadir（日本語） | 同じ場所 |

- 2.1 から 4.0 についての決め手：その日本語の文は日本語版 Server Express 5.1 と一字一句同じで、その英語の原文は「separate」としています。前（4.0 SP2、5.1、Remote Development Option）と後（7.0、8.0）の英語のページも一致します。つまり訳文に古いリリースの文が残っています。
- Server Express 4.0 SP2 から 5.1 の日本語の cyadir は古い本の繰り返しで、同じ製品のオンラインヘルプと違うところでは従いません。
- Net Express 3.0、3.1、4.0 のこの指令のページはここにありません。Server Express 2.x と 4.0 の間にあり、それらの本はどれも同じ場所としているので、同じに扱います。
- 同じ場所のときは、二つの終わりに一つのバケットがあります。段落の終わりで両方の `PERFORM` のうち最後のものが戻り、深さ二つには両方を合わせて数えます。
- 2.1 から 4.0 の英語のページは見つかりません：
  - docs-be.rocketsoftware.com にあるのは Server Express 5.1 WrapPack 2、Net Express 5.1 WrapPack 1 と 7.0 以降です。3.0 から 6.0 の `dg2` と `dg4` は 404 を返します。
  - `reference/` にある 2.1、3.0、5.0、6.0 の英語のページに、この指令のページはありません。
  - Wayback Machine の CDX 検索は「Temporarily Offline」を返しました。

<a id="native-floating-point-default"></a>
## Micro Focus：HOSTARITHMETIC、NATIVE-FLOATING-POINT とそのデフォルト

**2026-12-22 に調査（台帳 T0195、T0196）。** どちらの指令も受け付けます。ページが求めることはすべて `run` がすでにしているためです。NATIVE-FLOATING-POINT のデフォルトは NONATIVE-FLOATING-POINT です。違うことを書いている Server Express の日本語ページは翻訳の誤りです。

- HOSTARITHMETIC：Visual COBOL 8.0 と 11.0 の HRCDRHCDIR8C（日本語）と Server Express 4.0 SP2 の cyadir（日本語）は同じ文です。デフォルトは NOHOSTARITHMETIC、「$SET: 可能」でプログラム全体に効き、ON SIZE ERROR がないとき DISPLAY、COMP-3、COMP-6 のターゲットで上位の 10 進桁を切り捨て、除かれる場合が 4 つあります。言語リファレンスは、ON SIZE ERROR がないときの結果を未定義とし（Visual COBOL 11.0 の yaGIFm~isanvDJYFRzN45g）、あるときはターゲットを変えません（X~izEPBZ_fizqEGvwTzZCw）。
  - 2026-12-22（T0211）から `run.size-error-decimal` を設定し、除かれる場合はプログラムを終えます：[下記](#mf-size-error-without-phrase)を参照。
- NATIVE-FLOATING-POINT の効果：「NATIVE-FLOATING-POINT を設定すると、MAINFRAME_FLOATING_POINT 環境変数の設定に関係なく、IEEE 形式の浮動小数点データ項目が使用されます」（Enterprise Developer 11.0 の HCOMCMFLTPS002）、「この環境変数の設定は、NATIVE-FLOATING-POINT 指令によってオーバーライドできます」（HCOMCMFLTPS007）。Server Express 5.1 WrapPack 2 の chflpt.htm の英語も同じです。
- デフォルトについての 2 つの答え：
  - NONATIVE-FLOATING-POINT：Visual COBOL 4.0、6.0、8.0、11.0 と Enterprise Developer 3.0 の HRCDRHCDIRBD（日本語、amc.rocketsoftware.co.jp）、Visual COBOL 8.0 の英語（`visualcobol_dg4_80_html`）。
  - NATIVE-FLOATING-POINT：Server Express 4.0 SP2、5.0、5.1 の cyadir（日本語、amc）。
- 決め手となる第三の資料：docs-be.rocketsoftware.com にある同じリリースの英語の原文、Server Express 5.1 WrapPack 2（`serverexpress_dg_51wrappack2_html`）と Net Express 5.1 WrapPack 1（`netexpress_ug_51wrappack1_html`）の rhcdirbd.htm は、どちらも「Default: NONATIVE-FLOATING-POINT」です。したがって Server Express の日本語ページは「NO」が抜けています。正誤表は見つかりませんでした。docs.rocketsoftware.com の検索 API（「NATIVE-FLOATING-POINT」）で見つけました。Enterprise Developer と Visual COBOL 7.0 から 10.0 のバンドルにもこのページがあります。
- 届かなかったもの：Wayback Machine（CDX と availability API がどちらも「Temporarily Offline」）。DuckDuckGo と Bing はスクリプトに結果を返しませんでした。
- `reference/micro-focus/` に保存：`server-express-5.1-wp2/rhcdirbd.htm`、`server-express-5.1-wp2/chflpt.htm`、`net-express-5.1-wp1/rhcdirbd.htm`、`visual-cobol-8.0-en/HRCDRHCDIRBD.html`、`server-express-{5.0,5.1}-ja/cyadir.htm`、`visual-cobol-{4.0,6.0}-ja/HRCDRHCDIRBD.html`、`enterprise-developer-3.0-ja/HRCDRHCDIRBD.html`。

<a id="mf-size-error-without-phrase"></a>
## Micro Focus：ON SIZE ERROR なしのサイズエラーの後に格納される値

**2026-12-22 に調査（台帳 T0209、T0211）。** HOSTARITHMETIC の 10 進ターゲット、TRUNC の 2 進ターゲット、バイトに収まる NOTRUNC の 2 進項目・COMP-X・COMP-5 を除き、値は未定義です。それ以外の場合、実行はプログラムを終えます（[semantic-rules.md](../execution/semantic-rules.md#micro-focus)）。

- `reference/micro-focus/`：Net Express 3.0、3.1、4.0、5.1 WrapPack 1、Mainframe Express 2.5 SP1 と 3.0、Enterprise Developer 2.1（英語）と 3.0 から 11.0（日本語）、Visual COBOL 8.0 と 11.0（日本語）と 11.0（英語）の言語リファレンスのサイズエラーのページは、どれも "undefined" です（yaGIFm~isanvDJYFRzN45g、HRLHLHPDF60TU902、Net Express 3.0 の lrpdf6 10.1.5.2.1）。
- 切り捨ての表（e_tGrNvvqQi1SuyfwFUsHw、HRLHLHCLANU940）：Net Express 3.0 から 4.0、Mainframe Express 2.5 SP1、Enterprise Developer 2.1 から 2.3（日本語、HRLHLHCLAN01）は NOTRUNC の "ADD 250" に 7 を示し、Net Express 5.0 以降、Mainframe Express 3.0、Enterprise Developer 2.1（英語）と 3.0 から 11.0（日本語）、Visual COBOL 11.0 は "undefined results" です。新しいマニュアルが優先です。
- TRUNC：HRCDRHCDIR73 と Server Express 4.0 SP2 の cyadir：パラメーターなしの TRUNC は 10 進でピクチャに切り捨て、TRUNC"ANSI" では ON SIZE ERROR のない算術文の結果は予測できません。
- COMP-X と COMP-5：gor1gbCfj_mv7KpGDb7mTQ（HRLHLHCLANU943）：記憶域で制限され、9 の数がサイズエラーを決めるのは ON SIZE ERROR か NOT ON SIZE ERROR があるときだけです。
- DISPLAY、COMP-3、COMP-6、浮動小数点、`**`、関数、31 桁以外での HOSTARITHMETIC：HRCDRHCDIR8C と Server Express 4.0 SP2 の cyadir のほかにはありません。
- **見つからなかったもの：** 浮動小数点のオーバーフロー後の値（全バージョンの言語リファレンス、Object COBOL 4.1 と Server Express 2.0 のメッセージ、cyadir）、COMP 指令がオーバーフローで何をするか（"defined (but nonstandard)" とだけある。Object COBOL 4.1 の cyadir、Visual COBOL 11.0 の HRCDRHCDIR1Z）。
- ほかの方言：Enterprise COBOL 6.4 言語リファレンスの SIZE ERROR phrases（296 ページ）"truncation rules apply"、RM/COBOL 12 言語リファレンス 202 ページ "The values of resultant identifiers for which a size error condition exists are undefined"、cobc 3.2 `-std=default` を 2026-12-22 に実測（GC-run.toml）。
- Web は不要でした：参照フォルダーには英語の Visual COBOL 11.0 がすでにあります（docs.rocketsoftware.com の map OVpiPhSQG8bK1nXYQiBpzg）。

## Micro Focus NCHAR：MOVE の 1 バイトから 2 バイトへの表

**2026-12-22 に調査（台帳 T0207。以前に T0190）。** 英数字項目から NCHAR 項目への `MOVE` が使う「対応する 2 バイト文字」の表は、どの版のマニュアルにもありません（HRLHLHEDBC0Y）。示されているのは空白（HRCDRHCDIR4J）と、編集と表意定数の値（lhedbc01.htm、HRLHLHEDBC0N）だけです。そのためこの `MOVE` は DBCS 文字と空白を転記し、ほかの 1 バイト文字ではプログラムを止めます。`NCHAR"2"` は受け付けます。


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
- 2026-12-24 に再調査（台帳 T0385）。索引 `manuals.asp` からすべての日本語版を調べました（[amc の日本語版](#mf-amc-ja-editions)）。表はやはりなく、`NCHAR"1"` も X"2020" についての一文しかありません：
  - Enterprise Developer 2.1、2.2、2.2 Update 1 と 2、2.3、2.3 Update 1、2.3 Update 2、Visual COBOL 2.3 Update 2：HRLHLHEDBC01 の章は 1 ページで、その `MOVE` の節に表はありません。2.1 ～ 2.3 のローカルコピーと 3.0 ～ 11.0 のローカルコピー（各版 21 ページの HRLHLHEDBC*）が 16 進値を示すのは表意定数と編集文字だけです（x"8140"、x"824F"、x"851E"、x"A1A1"、x"A1BF"、x"A3B0"、2.x ではさらに x"0000"、x"818D"、x"A1ED"、x"FFFF"）。「対応する2バイト」は 3 回出てきます（`MOVE` G1、NCHAR-EDITED への `MOVE`、`ACCEPT` 4 と 5）。「変換表」「対応表」「変換テーブル」はありません。
  - 3.0 ～ 11.0 の各 IDE 版の HRCDRHCDIR4J、HRLHLHEDBC0Y、HRLHLHEDBC0V、HRCDRHCDIR2J（51 のルート：Eclipse とすべての Visual Studio フォルダー、各 4 ページ、計 204 ページ）：同じ版の Eclipse と Visual Studio のページは同じ文です。版の間で変わるのは言い回し、改行、見出しだけです（HRCDRHCDIR4J：3.0 ～ 4.0、5.0 ～ 11.0。HRLHLHEDBC0Y：3.0、4.0、5.0、6.0 ～ 11.0。HRLHLHEDBC0V：3.0 ～ 4.0、5.0、6.0 ～ 11.0。HRCDRHCDIR2J：3.0 ～ 4.0、5.0 ～ 6.0、7.0 ～ 11.0）。
  - 日本語版 Net Express 5.1 のヘルプ（`NX51Help.zip`、CHM 142 ファイルを逆コンパイル）、日本語版 Server Express 2.0 のマニュアル（`manuals/SE/books`）、日本語版 Net Express の PDF（`NE/books` の Additional Topics、`NE40` の `bklr`）、Server Express 5.0J の PDF：表も、`NCHAR"1"` のほかの規則もありません。
  - 途中で見つけたもの：2.1 ～ 2.3 Update 2 の日本語版 HRLHLHEDBC01 は、`VALUE` のない NCHAR 項目の初期値を半角の空白としています（「字類がNCHARのデータ項目の初期値は半角の空白」）。3.0 からこの文はなくなり、それと違うことを言うページもありません。Cobaltite はすでにすべての版でそうしています（テスト `nchar2_initial_value_sbcs_spaces`）。
  - 保存したもの：`reference/micro-focus/visual-cobol-2.3-ja/` の 14 ページ（T0385 の README 行）。
- Found on the way (for the other NCHAR rules, decided in T0212):
  - Literals: Net Express 5.1 WP1 (`lhedbc01.htm` "NCHAR Literals", "Figurative Constants") makes a quoted literal of DBCS characters only, and ZERO, HIGH-VALUE, LOW-VALUE and QUOTE (with Shift JIS and EUC values; SE 5.0 ja footnotes: SPACE affected by DBSPACE, QUOTE by APOST), NCHAR literals. Visual COBOL 11.0 ja `HRLHLHEDBC01S010` sends the literals of the NCHAR chapter to the DBCS chapter: `HRLHLHDBCS01S015` (a literal with DBCS characters is alphanumeric) and `HRLHLHDBCS01U777` (only SPACE is a DBCS literal). Refused where the two differ, but up to level 18 accepted (below).
    - 2026-12-24 に再調査（T0390）：Enterprise Developer 2.1、2.2、2.2 Update 1、2.2 Update 2、2.3、2.3 Update 1、2.3 Update 2 と Visual COBOL 2.3 Update 2 の日本語版 HRLHLHEDBC01 には「NCHAR 定数」（s012）から「表意定数の値」（s016）までがまだあります。日本語版 ED と VC 3.0 にはありません。「NCHAR Literals」のある英語版マニュアル：MF COBOL 3.2 の HP MPE/iX 版（additional-topics-46）、Server Express 4.0 SP2 と Net Express 5.0 の `lhedbc01.htm`。英語版 ED 2.1 は `HRLHLHEDBC01S010`「Literals」をすでに `HRLHLHDBCS01` の下に移しており、NCHAR 定数を定義していません。結論：レベル 18 までは日本語版の明文に従い、3.0 からは拒否します。
    - 2026-12-25（T0428）：AMC ホワイトペーパー「Visual COBOL アプリケーション互換性ガイド」（2025-12、`reference/micro-focus/other-books/t0424/VC_compatibility_nxsx_vc8.0.pdf`）の 6.1 の No. 2 は、DBCS 文字だけの引用符付き定数を「あるバージョンまで」DBCS 定数として扱っていたのを、Visual COBOL で修正された不具合としています。後の資料として引用符付き定数についてはこれに従います：レベル 15 までは NCHAR 定数、2.1 からは英数字です。表意定数には触れていないので、表意定数は T0390 の解釈のままです。
  - IS JAPANESE: Net Express 5.1 WP1 `lhedbc0u.htm`: "valid single-byte Katakana or double-byte characters, or ... all spaces"; Visual COBOL 11.0 ja `HRLHLHEDBC0U`: double-byte Japanese characters or half-width katakana, no spaces. Which pairs are "valid" is in neither.
  - ACCEPT format 1 (`HRLHLHEDBC0V`): no conversion, and for NCHAR-EDITED no validation or justification; the padding of a shorter line is not told.

<a id="mf-directive-audit-2026-12-22"></a>

## Micro Focus：指令の拒否の再監査（2026-12-22）

監査 T0198 と T0199 は、拒否している Micro Focus の各指令をそのページと照合しました。その結論は T0204 で取り入れました（[compatibility.md](../dialects/compatibility/README.md)、「拒否の再監査」）。以下は調べた場所とその答えです。

- Visual COBOL 12.0 の CHECKDIV、Z6vC1BSsRIsd7rmAXRBZ4A（docs.rocketsoftware.com、map kqSEc7PNreRDjTSXypD2pg。2026-12-22 に取得し、`reference/micro-focus/visual-cobol-12.0-en/` にあります）：CHECKDIV、`"ANSI"`、`"ISO2002"` ではゼロによる除算は「未定義の結果で続行」し、NOCHECKDIV では「動作は未定義」です。`"ILZERO"` は「JVM COBOL コードにコンパイルする場合」だけです。`$SET: Initial`。
- CURRENCY-SIGN：Visual COBOL 11.0 の HRCDRHCDIR2B は「有効な PICTURE 句の記号」を禁じますが、列挙していません。ここでは CURRENCY SIGN 句の一覧、すなわち Visual COBOL 11.0（英語）の SPECIAL-NAMES、UzGKIpm87v9hkZzljl_NVA を採り、方言によって変わる部分（`C`、`L`、`R`、小文字）は拒否します。
- BS2000：HRCDRHCDIR1K は何が変わるかを書いていません。Server Express 4.0 SP2 と Net Express 5.0 の lhdsni01（「Siemens BS2000 COBOL Syntax Support」）が構文を挙げ、残りは Siemens のマニュアルに譲っています。
- DBCHECK：HRCDRHCDIR2H、「$SET: 最初の行」、英語では「Initial」（Visual COBOL 12.0 の lEF4ca4sYyeWktZC6C4gow）。
- 探したが見つからなかったもの：
  - `reference/micro-focus` の日本語以外のすべてのフォルダーで COMP 指令（`"UNPACKED"`、`"PACKED"`）の英語の説明：なし（`COMP"UNPACKED"` の数字と符号のバイトは後に RM/COBOL のページから決まった（2.3 Update 2 以降）：00h から 09h、符号バイト 0Dh または 0Ch、[後述](#mf-comp-unpacked-assign-printer)、T0597）。`COMP"PACKED"` は日本語のページだけ（HRCDRHCDIR1Z：1 バイトに 2 桁、符号付きなら符号のニブル）に基づき、符号付きの項目に限って受け付ける（符号なしの項目には符号のニブルがない；T0205）；
  - Server Express 4.0 SP2、Net Express 5.0、Enterprise Developer 2.1（英語）、Visual COBOL 11.0（英語と日本語）での「印刷ファイル」（FDCLEAR"3"）の定義：なし。この語を使うのは ADV（HRCDRHCDIR7J）と FILETYPE（HRCDRHCDIR37）だけ；
  - Server Express 4.0 SP2 の cyadir の SEQUENTIAL"ANSI"：「ANSI 準拠のレコード順編成」以上の記述なし；
  - アドレスが 8 バイトのとき LITVAL-SIZE（HRCDRHCDIR47）とシステム領域（HRLHLHPDF804）のどちらが効くか：どちらのページにもないため、そのときは LITVAL-SIZE を拒否します。

## Micro Focus：値なしの COMP、NOKEYCHECK、SWITCH-TYPE"2"、STICKY-LINKAGE"2"（T0216、2026-12-22）

各ページが答えていることと、残りを探した場所です。結論は [compatibility.md](../dialects/compatibility/README.md) の「実行時の指令、第 2 弾」にあります。

- COMP、Visual COBOL 11.0 の HRCDRHCDIR1Z（8.0 も同じ）：値なしでは、2 進の COMP 項目のコードは「数値オーバーフローの場合に ANSI 規格ではない方法で動作」し、オーバーフローが起こらないか、「(非標準であるが) 定義された動作」を使う場合にだけ設定します。Object COBOL 4.1 の cyadir も同じ言葉です（T0209 で探しました）。どちらも動作そのものを述べていないので、2 進の項目のオーバーフローは拒否します。
- 「COMP 項目を COMP-X として扱う」がその動作を定めない理由：
  - HRCDRHCDIR1Z と Object COBOL 4.1 の cyadir は、「COMP データ項目を含む文」の一部について、COMP-X として扱うことで簡潔なコードを生成すると述べています。どの文かはどちらにも書かれていません。
  - PICTURE を超えても記憶域に収まる数は、COMP-X なら全部残り（HRLHLHCLANU943）、ANSI なら切り捨てられます。ある文がどちらになるかは書かれていません。
  - どちらのページも、COMP-X としての扱いがオーバーフロー時の「(非標準であるが) 定義された動作」だとは述べておらず、記憶域を超えたときのことも述べていません。
- 算術だけでなく MOVE などの格納も拒否する理由：
  - Object COBOL 4.1 の prwrit（性能チューニングの手引き）は、COMP が「数値オーバーフローを検査するコードを生成しない」こと、「USAGE COMP のデータ項目の算術の動作を変える」ことを述べています。
  - 指令のページは「COMP データ項目を含む文」と述べており、MOVE、ACCEPT、INITIALIZE も含まれます。prwrit が挙げるのは算術ですが、ほかの文が変わらないとは述べていません。
  - そのため、2 進の項目に収まらない数を格納すると、どの文でも拒否します。収まる数は指令がないときと同じに格納します。どちらの読み方でもそこは一致するからです。
- COMP-4 と BINARY も COMP 項目とする理由：Visual COBOL 11.0 の HRLHLHPDF40Q（USAGE 句）は、USAGE IS BINARY も USAGE IS COMPUTATIONAL-4 も「USAGE IS COMPUTATIONAL と同等」としています。COMP-5 と COMP-X は COMP の影響を受けません（HRLHLHCLANU943）。
- プログラムのコードではなくランタイム システムが行う格納はそのままです：EXEC SQL のホスト変数（SQL ライブラリが変換）と画面の ACCEPT。ページが述べているのはコンパイラが生成するコードです。
- KEYCHECK：
  - Visual COBOL 11.0 の HRCDRHCDIR3Z と Server Express 4.0 SP2 の cyadir：NOKEYCHECK では OPEN でキーを検査せず、一致しないキーを参照する入出力が 3/9 になります。
  - Server Express 4.0 SP2 の mgfile：KEYCHECK がオフでも、ファイル ハンドラーはプログラムのキーがファイルのキーの部分集合であることを検査するので、プログラムは代替キーの一部だけを指定できます。
  - Server Express 4.0 SP2 の lhpdf209：キーはファイルを作成したときと同じでなければならず、「環境によっては構成可能」です。
  - キーを参照しない入出力がキーの一致しないファイルに何をするかは、どれも述べていないので、その OPEN は拒否します。
- SWITCH-TYPE：
  - Visual COBOL 11.0 の HRCDRHCDIR6V：「2」は実行単位でスイッチを共有しますが、「A が終了してから B が呼び出されると、A で変更された内容は失われます」。
  - Visual COBOL 11.0 と Enterprise Developer 3.0 から 11.0 の HRLHLHPDF60J（スイッチ状態条件）：「2」では実行単位の任意の実行時要素でこの条件を検査できます。
  - 失われた変更の後に何が残るかはどちらも述べていないので、読み取りを拒否します。
- STICKY-LINKAGE、Visual COBOL 11.0 の HRCDRHCDIR6S：「2」は例とともに完全に述べられており、その例がテストです。

<a id="dbspace-mixed"></a>

## Micro Focus：DBSPACE"MIXED"（T0228、2026-12-22）

2026-12-22 に調査（台帳 T0228）。`DBSPACE"MIXED"` を定めるのは HRCDRHCDIR2J だけです：IF、EVALUATE、PERFORM UNTIL での、データ項目と SPACE、または長さの違う 2 つのデータ項目の、等しい・等しくないの比較です。`CHARSET(EBCDIC)` とでは不定です。Cobaltite はこれらを実行し、ほかの比較はページの規則で結果が変わるところで実行時に拒否します。結論：[compatibility.md](../dialects/compatibility/national-dbcs.md#micro-focus-の国別項目と-dbcs-項目)。

- HRCDRHCDIR2J（Visual COBOL 11.0 日本語）：3 つの規則（PIC G/N は 2 バイトの組ごと、英数字は両方の空白で 2 バイトの空白は境界に揃わなくてよいが項目内、長い方の残り）、IF、EVALUATE、PERFORM UNTIL の 3 つの文、EBCDIC では不定。指令全体の説明は SPACE をシステムの 2 バイトの空白とし、`DBSPACE` の一形式である `MIXED` もそうです。
- HRLHLHDBCS01S008（ED 2.1 英語、ED 10.0 と 11.0 日本語）：全角の空白は DBCS と DBSPACE で決まります。MIXED はありません。
- DG/UX の COBOL 4.0.5 `changes.html`：既定は NCHAR(2) DBSPACE。MIXED はありません。
- `reference/` のほかのページは `DBSPACE"MIXED"` を挙げていません。依存関係で DBSPACE を設定する指令が MIXED を残すかを示すページもありません。
- Web：docs.rocketsoftware.com の英語ページはスクリプトだけで表示されます（HTML に本文なし）。microfocus.com はリダイレクトします。ほかには見つかりませんでした。

## Micro Focus：RWHARDPAGE と後に書いた Initial の指令（T0217、2026-12-22）

`RWHARDPAGE` はページが明確なところで実行し、後に書いた Initial の指令は拒否します。読んだページ（Visual COBOL 11.0 日本語版、amc.rocketsoftware.co.jp）：

- HRCDRHCDIR5T（`RWHARDPAGE`）：「最後の項目がページ上に印刷された後、報告書作成機能制御モジュールに、通常の複数の空白行の代わりにフォーム フィードを実行させます。これにより、用紙の位置が、次のページの印刷に備えて整えられます。」デフォルトは `NORWHARDPAGE`。「$SET: 最初の行」。`CODE IS` についての注記。最初の文には条件がないので、いっぱいのページの後もフォーム フィードを書きます。2 番目の文は目的が次のページであることを述べています。
- HRCDRHCDIR6Y（`TERMPAGE`、デフォルト）：「レポート ファイルの最後のページの残り部分を、1 ページの最大行数に達するまで空白行で埋めます。」両者は矛盾しません。`RWHARDPAGE` が置き換えるのは次のページに備えて用紙を整える空白行で、`TERMPAGE` が述べているのはファイルの最後のページであり、次のページはありません。両方を実行します。ページの間はフォーム フィード、最後は空白行です。（T0217 の最初の版は両方の場合を拒否していましたが、事前レビューでページを読み直すよう求められました。）
- HRCDRHCDIR0X（コンパイラ指令の読み方）：「最初の行」は COBOL のコードの第 1 行目の前の `$SET` でだけ指令を認めます。
- 「初期」の 10 ページ：1F 1G 1M 1U 2F 2P 3M 5H 5I 7Z。拒否のメッセージはそれぞれのページの文言を引用します。
- 同じマニュアルの 337 の `HRCDRHCDIR*.html` ページの `$SET` 行を走査：125 が「最初の行」、10 が「初期」、合計 135 の指令名（`directives/MF.toml` の `set`）。
- 残したもの：HRCDRHCDIR2S（`DIRECTIVES-IN-COMMENTS`、ソースの読み方の変更。T0226 で対応済み。[Micro Focus：DIRECTIVES-IN-COMMENTS](#micro-focusdirectives-in-commentst02262026-12-22) を参照）、HRCDRHCDIR64（`SPZERO`：対象の操作の一覧なし。「$SET: 任意」。T0227 で対応済み。[Micro Focus：SPZERO](#mf-spzero) を参照）、HRCDRHCDIR2J（`DBSPACE"MIXED"`：`SPACE` との新しい比較、`CHARSET(EBCDIC)` では未定義。T0228 で対応済み。[Micro Focus：DBSPACE"MIXED"](#dbspace-mixed) を参照）。

## Micro Focus：DIRECTIVES-IN-COMMENTS（T0226、2026-12-22）

この指令が有効な間、7 桁目がアスタリスクの注記行で最初の要素である `$SET` を処理します。`$SET` のあるほかの注記行はどのページも挙げていないため拒否します。上記の T0217 が残した HRCDRHCDIR2S の項目はこれで片付きます。

- Visual COBOL 8.0 と 11.0（日本語）HRCDRHCDIR2S：既定は NODIRECTIVES-IN-COMMENTS、段階は構文チェック、「$SET: 任意」。`$SET` が行の最初の要素なら、注記行（7 桁目がアスタリスク）でも処理されます。
- Object COBOL 4.1 の `cyadir`（英語）：同じ内容の英文 "processed even if the line is a comment line (asterisk in column 7)"。Server Express 1.0 から 5.1 の `cyadir` と Object COBOL Developer Suite 4.1.40、4.2 にもこのページがあり、Server Express 4.0 SP2 の内容は同じです。
- Visual COBOL 11.0 の HHBUCHCOMP08：通常の `$SET` 行の `$` は 7 桁目に必要です。注記行には触れていません。
- Net Express 3.1 と 4.0 の `dbxdbi`：注記の中の `$$XDB` は、この指令があるときだけ XDB SQL Option プリプロセッサーが読みます。ここでは XDB をサポートしないため、関係しません。
- Visual COBOL 9.0（英語、UNIX）GUID-D6A9BC2F（MFUPP）：この指令で MF 以外の方言から `$SET` 行を隠せます。ページ以上の規則はありません。
- 探したが見つからなかったもの：`/` の注記行、自由形式（1 桁目が `*` または `/` の注記行）、この指令のもとでの注記行の `$IF`/`$DISPLAY` についてのページ。前の 2 つは拒否し、最後のものは注記のままです。ページが `$SET` だけを挙げているためです。

<a id="mf-spzero"></a>

## Micro Focus：SPZERO（T0227、2026-12-22）

`SPZERO` のもとでコンパイルされた文は、`USAGE DISPLAY` の数字項目の値を使うとき（算術、数値の比較、数字項目への MOVE）、その中の空白文字をゼロとして扱います。バイトは空白のままなので、`DISPLAY` と `STRING` は空白を示します。対象の操作を挙げるマニュアルはなく、他の用途や、1 つの実行単位で設定の異なるプログラムについて述べるものもありません。数字の間の空白については 2 つの書き方が異なります（Server Express 2.0.11 から 5.1 はすべて空白の場合のみ、それ以外は後の版も含めてどの空白も）。検索日 2026-12-22。

- Visual COBOL 8.0 for Eclipse（Windows）英語版 `HRCDRHCDIR64`（docs-be.rocketsoftware.com、`visualcobol_dg4_80_html`）、7.0（`visualcobol_dg2_70_html`）も同じ文："Causes space characters in numeric data items of USAGE DISPLAY to be treated as zeros." "SPZERO is deprecated, and provided for backward compatibility only; use SIGN-FIXUP instead." "This directive can adversely affect the performance of generated code." デフォルト NOSPZERO、段階 Both、$SET Any。"With NOSPZERO, space characters in numeric data items give unpredictable results." "For JVM COBOL, SPZERO combined with either HOST-NUMMOVE or HOST-NUMCOMPARE is an invalid combination of directives, and is rejected during compilation. For native COBOL, the combination is permitted." `reference/micro-focus/t0227/vc80-en-HRCDRHCDIR64.json` に保存。
- 日本語版も同じ：Visual COBOL 3.0、6.0、10.0、11.0 と Enterprise Developer 11.0 の `HRCDRHCDIR64`（amc.rocketsoftware.co.jp、`/manuals/{VC30,VC60,VC100,VC110,ED110}/Eclipse/`）：「USAGE DISPLAY の数値データ項目内にある空白文字をゼロとして扱われるようにします。」、Enterprise Developer 2.2、2.3（`/manuals/{ED22,ED23}/html/`）：「USAGE DISPLAY の数字データ項目の空白文字を 0 として扱う。」
- Server Express 5.0（`sx50/rhcdir64.htm`、Wayback 2006-11-03）、Net Express 5.0 と 5.0 WebSync 3（`nx50/`、`nx50ws03/rhcdir64.htm`、Wayback 2006-10-18、2007-12-02。"deprecated in Net Express 5.0 onwards"）、Reuze Developer 6.0（`reuze/60d/rhcdir64.htm`、"The .NET framework does not support SPZERO or SIGN-FIXUP"）：上の英文と同じ。段階 Both、$SET Any。
- Object COBOL 4.1、Object COBOL Developer Suite 4.1.40 と 4.2、Server Express 1.0 と 2.0（`reference/micro-focus/*/cyadir.htm`）：同じ文。段階は OC 4.1 と OCDS 4.2 で "Both (16-bit COBOL system) Generate (32-bit COBOL systems)"、SE 1.0 で "Generate"。OC 4.1 の凡例："$SET: Shows whether you can put the directive on a $SET statement in your source program; "Initial" in this entry means it is only allowed on a $SET statement before the first line of COBOL code."
- Server Express 2.0.11 SP1 と 2.2 SP1 英語版（`cyadir.htm`）は別の書き方："If a numeric data item of USAGE DISPLAY consists of all space characters, causes the space characters to be treated as zeros." 日本語版 Server Express 4.0 SP2、5.0、5.1（`cyadir.htm`）はその訳：「USAGE DISPLAY の数字データ項目がすべて空白文字である場合に、その空白文字が 0 として扱われるようにします。」英語版 Server Express 5.0 とそれ以降のマニュアルは一般的な文に戻っています。
- Server Express 4.0 SP2 `cyswit.htm`（ランタイム スイッチ F）：無効な数字データを含むコードを修正できないときに使う指令の 1 つが SPZERO。Visual COBOL 8.0 と 11.0 の `HRRTRHRTSW0E` も同じ：「SPZERO - USAGE DISPLAY の数字データ項目内にある空白文字をゼロとして扱われるようにします。この指令は非推奨です (SIGN-FIXUP を推奨)。」
- Micro Focus COBOL for UNIX ユーザーガイド第 15 章、HP MPE/iX 5.0 の再版（`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/user-guide-15.htm`）、"Initialization"、空白の作業場所項目に対する算術："Usage DISPLAY: If run-time checking for compatible data is enabled, a run-time error 163 "Illegal character in numeric field" occurs. The results are unpredictable for code run with run-time checking disabled, unless the SPZERO directive has been used." "Any other usage: Results are unpredictable."
- DG/UX の COBOL 4.0.5 と Object COBOL 4.1.10、`changes.html`：RM はかつて SPZERO を設定していました。"to allow emulation of RM/COBOL's behavior when comparing uninitialized numeric items with zero. Under RM/COBOL this comparison will be true, but under the Micro Focus COBOL system, with the SPZERO directive not set, this comparison in generated code will be false." SPZERO は "would cause numeric items containing alphanumeric values not to have their most significant half-byte validated in comparison operations in generated code"。RM によるこの設定は "has been overridden"。Server Express 4.0 SP2 `cgrmsc.htm`：RM は NOTRUNC、OLDINDEX、NOOPTIONAL-FILE、RETRYLOCK、ALIGN"2"、SEQUENTIAL"LINE" を設定（SPZERO はなし）。NORM は "NOSPZERO, TRUNC"ANSI", …" に戻します。
- Rocket コミュニティ "The content of the field is spaces when using the SPZERO directive"（旧 KB 3871、2013）："The SPZERO directive treats spaces or undefined numeric data items as zeroes, 'internally'. This allows the data item to be used in IF statements, MOVEs and calculations. Perform a literal move to the data item to be able to STRING and DISPLAY the zeroes." `reference/micro-focus/t0227/rocket-community-22024-kb3871.html` に保存。
- Visual COBOL 11.0 `GUID-BF6AE898`（NUMPROC）：NUMPROC"ACOS" と SPZERO の組み合わせは重大エラー COBCH1266（NUMPROC はここでは既に拒否）。SPZERO に代わる `HRCDRHCDIR98`（SIGN-FIXUP）は HOST-NUMMOVE、HOST-NUMCOMPARE とともに MOVE と比較にだけ働きます。段階 構文チェック、$SET 最初の行。
- Visual COBOL 11.0 の方言のページ（`HRCDRHCDIRB0` から `BC`、`GUID-890698BF`）と Server Express 4.0 SP2 `cyadir.htm`：どの DIALECT も NOSPZERO。
- 見つからなかったもの：ローカルの `reference/micro-focus` の他のフォルダー（Personal COBOL 1.1、Level II COBOL、Mainframe Express、Net Express 3.0 から 6.0、Visual COBOL 3.0 から 11.0 の言語リファレンス。その中に "Incompatible Data" `HRLHLHDPF60RU033` と RM の章 `BKCGCGRMCIS002F*`）、`www.microfocus.com/documentation/{server-express/sx40,sx51,sx51ws02,sx20books,net-express/nx31books,nx40,nx50,nx51ws01}/…`（404）、Wayback CDX の `supportline.microfocus.com/documentation/books/*` の `cyadir`/`rhcdir64`（キャプチャーは `nx50`、`nx50ws03`、`sx50`、`oc41books`、`ocds4140`、`ocds42`、`sx2011sp1`、`sx20books`、`sx22sp1` のみ。`sx40`、`sx40sp2`、`sx51`、`nx40` はなし）、Web 検索 "Micro Focus SPZERO compiler directive "space characters" numeric USAGE DISPLAY treated as zeros"、"SPZERO deprecated directive site:docs.rocketsoftware.com"、""SPZERO" Micro Focus community spaces numeric field comparison MOVE COMP-3"：対象の文を挙げるページ、数字の間の空白や独立した符号の位置の空白がどうなるか、パック 10 進項目、1 つの実行単位で設定の異なるプログラムについて述べるページはありません。

<a id="mf-cobol-32j"></a>

## Micro Focus：Solaris 版 COBOL 3.2 と 3.2J（T0238、2026-12-23）

見つかった内容は [dialect-versions.md](../dialects/dialect-versions.md#cobol-32-and-32j) にあります。ここにはどこを探したかを記録します。3.2 のマニュアルは他社が印刷した英語版で、日本語版 3.2J のものは何も見つかりませんでした。

見つかったもの：

- typewritten.org、`Manual/Sun/thirdparty/MicroFocus/COBOL_3.2/`：Solaris 2.3 SPARC 版 Micro Focus COBOL V3.2.20 のオンディスクノート（`main.1`、`changes.1`、`dun.1`、`early.1`、`earlfeat.1`、`file.1`、`osx.1`、`signals.1`）。`reference/micro-focus/cobol-3.2-sun/` に保存。
- typewritten.org、`Manual/DG/unbundled/DG:UX/MicroFocus_COBOL_3.2.20/`：DG/UX 版の同じノートと、Toolbox のもの（`tbx_*`）と `coopanim`。`reference/micro-focus/cobol-3.2.20-dgux/` に保存。
- 3kranger.com、HP による MPE/iX 5.0 用の再版。5 冊を丸ごと `reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/` に取得しました。以前はその一部のページだけでした：
  - Language Reference、`BB243390047.15064`、87 ページ、Issue 14 April 1994；
  - Language Reference - Additional Topics、`BB243390048.15065`、71 ページ；
  - User Guide、`BB243390049.15066`、73 ページ；
  - Getting Started、`BB243390050.15067`、52 ページ；
  - Compatibility Guide、`BB243390051.15068`、106 ページ。
  - 前後の番号（`BB243390044` から `46`、`52` から `54`）は 404 を返します。この中に COBOL System Reference はありません。
- Wayback Machine、`www.microfocus.co.jp/broch.txt`（1999-02-21 のキャプチャ）：マイクロフォーカス日本のカタログ請求票。「Micro Focus COBOL V3.1J for UNIX」、「V3.1J for Windows NT」、「V5.0J for Windows 32bit」などがありますが、3.2J はありません。

探して見つからなかったもの：

- 英語と日本語の Web 検索："Micro Focus COBOL" "3.2J" Solaris、マイクロフォーカス COBOL 3.2J、"COBOL V3.2J" OR "COBOL 3.2J"、"MF COBOL" 3.2 日本語 Solaris、"Sun日本語COBOL"、Micro Focus "COBOL System Reference" 1993/1994。どれも 3.2J のマニュアルや製品ページは出しませんでした。見つかったのは「MF COBOL for AIX V4.1J」（IBM 日本の発表で、そのページは今は IBM 日本のトップページに転送されます）と、support.nec-lavie.jp の「Micro Focus COBOL V3.1J（Windows 95/NT 版）」です。後者は 403 を返し、Wayback Machine にもありません。
- `microfocus.co.jp` の 2003 年までの Wayback CDX：製品ページは 2002 年のものだけ（`parev41j.asp`、`parev50j.asp`、`parev61j.asp`、`servex.asp`）、マニュアルは Net Express のものだけ（`/manuals/NE`、`/manuals/NE40`）。
- `www.microfocus.co.jp/support/manuals.asp`：ドメインは現在パーキングされています。`www.amc.rocketsoftware.co.jp/manuals/` はディレクトリ一覧として 403 を返します。索引は `www.amc.rocketsoftware.co.jp/support/manuals.asp` に移っています（2026-12-24 に発見）。Visual COBOL と Enterprise Developer 2.1 ～ 11.0、Net Express と Server Express を載せていますが、3.2J のものはありません（[amc の日本語版](#mf-amc-ja-editions)）。
- typewritten.org、`Manual/Sun/`：`thirdparty/MicroFocus/` の下には `COBOL_3.2` しかありません。DG/UX の `MicroFocus_COBOL_3.1.39` と `4.0.5` は既知でした。
- `reference/micro-focus/object-cobol-4.1/cyadir.htm`：NCHAR と JAPANESE、既定値は NONCHAR。レベル 10 で最も近い指令リファレンスですが、国際版の製品のものです。

3.2 のマニュアルがバージョン `MF:COBOL-3.2` について決めていないこと（T0240、2026-12-23）：

- 付録 D の 11 番目の欄には HP の再版で見出しがありません（`language-reference-81.htm` から `-83.htm`）。その唯一の値 `ER` は、凡例「MFER Word reserved as part of Early Release syntax」によって読みます。
- `TYPEDEF`（付録 D では `ER`）と `INVOKED`（`MFER`）は `changes.1` のとおりに扱います：MF(10) で予約し、MFOO で予約します。リリースノートは出荷されたリリースが予約する語を述べています。
- ファイル名のマッピング（`dd_`、`COBDATA`）：`changes.1` は見つかっていない COBOL System Reference を参照しており、再版の User Guide（73 ページ）には記述がありません。実行時 `MF:COBOL-3.2` はそのレベル 10、すなわち Object COBOL 4.1 の手順に従います。

<a id="mf-directive-files"></a>

## Micro Focus：指令ファイル（T0247、2026-12-23）

`cobol.dir`、`$COBDIR/etc/cobopt`、および `DIRECTIVES` と `USE` が指定するファイルは、ソースのエンコーディング（`--encoding`）で読みます。たとえば Shift_JIS や EUC-JP です。そのエンコーディングの文字でないバイトはエラーで、U+FFFD にはしません。テスト：`crates/cobaltite-rules/src/directives.rs` の `files_in_the_encoding_of_the_sources`。

- マニュアルはこのファイルを「標準の ASCII のテキストファイル」と呼び（Server Express 4.0 SP2 日本語版 cycobc 10.2.6.2.3）、ほかの文字コードには触れていません。リテラル（`CONSTANT`、GUID-57C303C9）や注記行には日本語の文字が入りえて、日本語システムのコンパイラはソースと同じくシステムの文字コードで読みます。
- UTF-8 のバイト順マークは取り除きません：コンパイラが取り除くと書いたページがなく、その場合は最初の指令が理解されません。

単一引用符で囲んだ指令ファイル名（`USE'name'` など）は拒否します：調べたページはどれも指令のパラメータに単一引用符を認めておらず、メッセージはそのページを挙げます。テスト：`names_of_files_in_single_quotes_hrcdrhcdir0x`。

- Visual COBOL 11.0 の HRCDRHCDIR0X：パラメータは二重引用符で囲み、代わりにかっこも使えます。
- Visual COBOL 8.0 の HHBUCHCOMP0A と Enterprise Developer 2.3 の HHBUCHCOMP08：二重引用符またはかっこ。UNIX のコマンド行ではさらに `=`。
- Server Express 4.0 SP2 の cycomp と cycobc：`"parameter"`、`=parameter`、`(parameter)`。そこの単一引用符は、`-C` のテキストや `COBOPT` を囲むシェルの引用符で、`options_of_cob` がすでにテストしています。
- 調べたもの：すべての `reference/micro-focus/**/*.htm*` で、指令名の後に単一引用符のパラメータが続く書き方を検索しました。一致したのはページの JavaScript だけです。
- Object COBOL 4.1、Server Express 2.0、2.2 SP1 の cyadir：「Parameters for directives are shown in quotation marks (" "), although you can use parentheses instead」。UNIX ではさらに `=`。指令の「quotation marks」が単一引用符でもよいと書いたページはここにありません。
- ほかの指令のパラメータ（`OOCTRL'-W'` など）で、コンパイラが単一引用符を引用符として扱うかは、その後に調べました（T0254）：そう書いたページはなく、そのような指令は拒否します。[Micro Focus：指令のパラメータの引用符](#mf-directive-quotes) を参照。

選んだレベルのコンパイラが拒否する `cobol.dir` の指令は、2.3 Update 1 より前の Enterprise Developer 2.1 ～ 2.3（`MF:VC-2.1` ～ `MF:VC-2.3`、`MF:LEVEL-16`、`MF:LEVEL-17`）と Server Express 4.0 SP2 では飛ばし、注意 `PRT002` を出します。2.3 Update 1 と 2（`MF:VC-2.3-U1`、`MF:VC-2.3-U2`、`MF:LEVEL-18`）とほかのすべてのレベルでは拒否します。ここでの「拒否」は、そのレベルのマニュアルにない指令です。テスト：`crates/cobaltite-rules/tests/mf_directives.rs` と `crates/cobaltite-semantics/tests/options.rs` の `rejected_directive_of_cobol_dir_hhbuchcomp09`、`directives.rs` の `directives_of_cobol_dir_itself_hhbuchcomp09`。

- Server Express 4.0 SP2（日本語版 cycobc 10.2.6.2.1）と Enterprise Developer 2.1、2.2、2.2 Update 1 と 2、2.3（日本語版 HHBUCHCOMP09。amc.rocketsoftware.co.jp の `/manuals/ED21/html/` などの下にあります。2.3 はすでに `reference/` にあり、ほかは 2026-12-23 に取得）：`cobol.dir` の指令がコンパイラに拒否されてもコンパイルは継続します。コマンド行の指令、またはコマンド行で指定した指令ファイルの指令が拒否されると、コンパイルは終了します。
- Enterprise Developer 2.3 Update 1（`ED23U1/html/`）と Visual COBOL 2.3 Update 2（`VC23U2/Eclipse/`）（日本語版 HHBUCHCOMP09、2026-12-24 に T0389 が `reference/micro-focus/visual-cobol-2.3-ja/` に取得）：3.0 と同じ文で、`cobol.dir` の例外はありません。したがって例外は 2.3 までです。`MF:LEVEL-18` だけの指定は 2.3 Update 2 を表し、やはりコンパイルを打ち切ります。
- Visual COBOL 3.0 ～ 11.0、Enterprise Developer 3.0、4.0、6.0、8.0、10.0、11.0（日本語版 HHBUCHCOMP09、2026-12-23 に amc.rocketsoftware.co.jp から `reference/` に取得）：コマンド行や指令ファイルの指令がコンパイラに拒否されると、コンパイルは打ち切られます。`cobol.dir` の例外はありません。
- 見つからなかったもの：Net Express 5.1 ～ 6.0 のこのページ（`NX51` は 404、ここにある Net Express 5.1 WS1 と 6.0 のマニュアルにこの文はありません）。ここにある Enterprise Developer 10.0 ～ 12.0 の英語ページは、拒否された指令に COBSQL（CSQL-I-006）でしか触れていません。そのため、レベル 12 のほかの製品（Net Express 4.0 ～ 5.1、Server Express 4.0 SP1 と 5.0、および `MF:LEVEL-12` と書いた場合）、レベル 11 以下、レベル 13 ～ 15 は拒否のままです。
- 何を「拒否」とするか：選んだレベルのマニュアルにない指令（`options.rs` の `missing_at_level`：レベル 12 は cyadir、16 ～ 18 は Enterprise Developer 2.1 ～ 2.3 の一覧 HRCDRHCDIR0W、NATIONAL、COMMANDLINELINKAGE、EBCCOLSEQ は変更一覧）。そのレベルのコンパイラはそれを知らないので拒否します。
- 拒否のままのもの：コンパイラは受け付けるが Cobaltite が実行しない指令。誤った値（`ALPHASTART"2"` など）：ここでの値の検査は各レベルのページでなく、後のレベルのページによるため。ここのどの一覧にもない名前：各レベルの指令名の完全な一覧がここにないため。`cobol.dir` が指定するファイルの指令：ページは `cobol.dir` そのものについてしか述べていないため。
- 場所：`Directives::cobol_dir`（`directives.rs`）が、最初の外部指令の行のどの指令が `cobol.dir` そのものにあるかを示します。`Settings::apply_cobol_dir` と `passes_over_rejected_in_cobol_dir`（`options.rs`）がそれを飛ばし、意味解析が最初のプログラムに注意 `PRT002`（`lint.portability.cobol-dir-rejected`、[lint.md](../using/lint.md)）を付けます。

<a id="mf-directive-quotes"></a>

## Micro Focus：指令のパラメータの引用符（T0254、T0255、2026-12-23）

指令のパラメータは二重引用符 `"…"` かかっこ `(…)` で囲みます。単一引用符で囲んだもの（`OOCTRL'-W'` など）は、`$SET`、`cobol.dir`、指令ファイル、`cob` の `-C`（`$COBDIR/etc/cobopt`、`COBOPT`）のどこでも拒否します。`=parameter` の形は `cob` のオプションでだけ受け付け、`cob` がかっこに変えます。APOST と QUOTE はこれを変えません。テスト：`parameters_in_apostrophes_hrcdrhcdir0x`（`mf_directives.rs`）、`equals_in_options_of_cob_cycomp` と `names_of_files_in_single_quotes_hrcdrhcdir0x`（`directives.rs`）。

- Visual COBOL 12.0（lEF4ca4sYyeWktZC6C4gow）と 11.0 の HRCDRHCDIR0X：「Parameters for directives are shown in quotation marks (" "), although you can use parentheses instead unless otherwise stated.」同じ文が Visual COBOL 8.0（日本語版）の HRCDRHCDIR0X、Server Express 4.0 SP2（日本語版）と Object COBOL 4.1、Server Express 1.0 ～ 2.2 の cyadir にあります。Server Express のマニュアルは、UNIX では代わりに `=` も使えると加えています。
- Visual COBOL 8.0、Enterprise Developer 2.3 と 3.0（日本語版）の HHBUCHCOMP08（`$SET`）：`"parameter"` か `(parameter)` だけ。「parameter の前に等号 (=) を付けることはできません」。空白を含むパラメータには二重引用符が必要です。
- Server Express 4.0 SP2（日本語版）cycomp の 6.5.1：`cob` のコマンド行では `"parameter"`、`=parameter`、`(parameter)` の形が使えます。`cob` は `=` をかっこにマップします（「cob は等号 … を、かっこを使用する形式 … にマップします」）。例は `cob -C assign=external -C flag=ans85 pi.cbl` です。`$SET` や指令ファイルでは `=` の形は使えず、二重引用符かかっこだけです。
- Visual COBOL 8.0（日本語版）の BKCYCYCOBCUSCO、`cob` のオプションの構文：オプションのパラメータ全体を単一引用符か二重引用符で囲めて、コマンド行、`cobopt`、`COBOPT` はそれを同じように扱います。これは `-C` のテキストを囲む引用符で、`options_of_cob`（`directives.rs`）が扱います。`-C "OOCTRL'-W'"` のようにテキストの中の単一引用符を `cob` が取り除くかは、どのページにもないので、それには頼らず、そのような指令はここでも拒否します。
- Enterprise Developer 2.3（日本語版）の HHBUCHCOMP0A：指令ファイルと `cobol.dir`（HHBUCHCOMP09）は指令の構文を使います。単一引用符には触れていません。
- APOST（HRCDRHCDIR19）と QUOTE が変えるのは表意定数 QUOTE とリテラルの区切り文字で、指令の構文ではありません（HRCDRHCDIR0X）。
- 調べたが見つからなかったもの：microfocus.com の HRCDRHCDIR0W と 0X（403）、amc.rocketsoftware.co.jp の `VC23` と `ED23` のパス（404）、Rocket コミュニティの投稿 914（単一引用符はオプション全体を囲むだけで、`NAME'value'` の形はありません）、Web 検索。

<a id="two-code-characters"></a>

## Micro Focus と IBM：名前、REPLACING、定数で 2 つのコードを持つ同じ文字（T0281、2026-12-23）

Shift_JIS で 2 つのコードを持つ文字、たとえば ≒ の X'8790'（NEC 13 区）と X'81E0'（JIS X 0208）、纊 の X'ED40'（NEC 選定 IBM 拡張）と X'FA5C'（IBM 拡張）は、異なる 2 つの文字として扱う。利用者語、COPY REPLACING と REPLACE の照合、翻訳時の英数字定数と DBCS 定数の比較のいずれにも当てはまる。マニュアルが比べるのは表現であり、文字ではない。この 2 つのコードそのものを挙げるページはない。各国文字定数は結果がわからない。どの表で変換するかをマニュアルが述べていないためである。

- Micro Focus の利用者語（HRLHLHDBCS01S007、Enterprise Developer 2.1 英語版、Visual COBOL と Enterprise Developer 3.0 から 11.0 の日本語版；Server Express 5.1 WrapPack 2 の `lhdbcs01`）：「ある文字が DBCS および SBCS の両方に含まれている場合、その DBCS および SBCS の表現は等しいとは見なされない。」語はその表現で決まり、DBCS の中で 1 文字が 2 つのコードを持つ場合も同じである。
- Micro Focus の REPLACING と REPLACE（Enterprise Developer 2.1 の HRLHLHCOMP02 と HRLHLHCOMP03）：原文は “if, and only if, the ordered sequence of text-words ... is equal, character for character” のときに一致する（日本語版では「一字一句同じである場合のみ」）。大文字と小文字を同じとみなすのは「COBOL 文字集合」だけで、DBCS の英字は含まない（HRLHLHCOMP02）。
- Micro Focus の DBCS と NCHAR の比較条件（HRLHLHDBCS0ZU902 と HRLHLHEDBC0T）：「DBCS 文字を 2 進数として解釈し、その文字を表すビット パターンの数値に基づいて、文字の照合順序を決定する」；「データの変換、編集、または逆編集は行われない」。
- Micro Focus の英数字比較（HRLHLHPDF60C）：「指定された文字照合順序に基づいて行われる」。PROGRAM COLLATING SEQUENCE で別の順序を指定しない限り、固有の順序である。
- Micro Focus の各国文字定数（HRLHLHCLANU014F003）：「実行時の定数の値は、その定数の翻訳時の値を実行時の値に変換した結果の各国語文字列となる」。表を挙げていないので、X'8790' と X'81E0' が同じ UTF-16 になるかは書かれていない。SOURCE-ENCODING（GUID-8D8BB85B）と RUNTIME-ENCODING（GUID-12D27CD2）にもない。
- IBM Enterprise COBOL 6.4 Language Reference：DBCS の利用者語では “DBCS-encoded uppercase and lowercase letters are not equivalent”（12 ページ）；“DBCS comparisons ... The comparison is based on the binary collating sequence of the hexadecimal values of the DBCS characters”（277 ページ）；REPLACE は “equal, character for character”（702 ページ）。ソースは EBCDIC で、CCSID は Programming Guide 6.4 の表 47（CODEPAGE、354 ページ）にあり、Shift_JIS のこの組は現れない。
- IBM COBOL for Linux on x86 1.2：DBCS の比較は COLLSEQ(LOCALE) でない限り 2 進（Language Reference “DBCS comparisons”、250 ページ）；翻訳時のロケールがソースのコード ページ（IBM-943 など）を決める（Programming Guide 第 10 章、199 から 202 ページ）。COLLSEQ(LOCALE) ではロケールの順序になり、この組の順序を説明するページはここにない。
- GnuCOBOL 3.2（`cobc -std=default`、`mf`、`ibm`、2026-12-23 に実行；GnuCOBOL だけの根拠）：X'8790' と X'81E0' の `'≒'` は等しくない；一方のコードで書いた REPLACE と COPY REPLACING は他方に一致しない；コードだけが違うデータ名は別の 2 つの名前である。

探したが見つからなかったもの：

- `reference/micro-focus/**/*.htm*`（全バージョン、日本語と英語）の 外字、機種依存、NEC 選定、IBM 拡張、同一の文字、Windows-31J、MS932、CP932、IBM-943、SJIS：USAGE のページ（機種依存性）と、コピーブックを SJIS で保存するツール（MDCLGEN、GUID-9F3D1A75）だけ。
- Visual COBOL 11.0 の指令 NCHAR（HRCDRHCDIR4J）、JAPANESE（HRCDRHCDIR8V）、DBCS（HRCDRHCDIR2I）、DBCHECK（HRCDRHCDIR2H）：DBCHECK は DBCS 定数が有効な 16 ビット文字だけかを調べる；2 つのコードに触れるものはない。
- 「Shift-JIS 文字エンコード」（GUID-5DA8A03E、JVM COBOL の配布の下；amc.rocketsoftware.co.jp の ED110、VC80、VC100、VC110 は同じページ；`reference/micro-focus/t0281/` に保存）：プラットフォームによって「異なる Shift-JIS 文字セットがサポートされている可能性があります」；等しいかどうかはない。microfocus.com のアドレス（`10252761.microfocus.com/documentation/cobol/30pu12/`）は名前解決できない。
- 「サポートされている国別コード」（HHDATHCONF03、amc.rocketsoftware.co.jp の VC110 と VC30）：実行時の EBCDIC と ASCII の変換の MFCODESET 表で、コンパイラではない。
- Net Express 5.0 の日本語 PDF（`reference/micro-focus/net-express-5.0-ja`）：pdftotext で読める日本語が得られず、検索していない。
- Enterprise COBOL 6.1 の日本語版 Language Reference（SC43-3031-04）：pdftotext で読める日本語が得られない。
- Micro Focus と NEC・IBM 拡張文字についての Web 検索 2 回（日本語と英語）：IBM-943 と IBM-932 についての IBM のページと、Shift_JIS 一般のページだけ。

<a id="mf-backspace-replace-mode"></a>

## Micro Focus：ACCEPT のフィールドの置換モードでの Backspace（T0309、2026-12-23）

Micro Focus（Adis）では、置換（上書き）モードの Backspace はカーソルを 1 文字戻し、そこに復元バッファーから取り出した文字を置きます。上書きされた文字が、最後に上書きされたものから順に戻ります。`ACCEPT` の開始時にフィールドのその位置にあった値でも、プロンプト文字でもありません。バッファーが空のとき、またはその文字がフィールドで有効でないときはスペース、数字フィールドではゼロです。これがデフォルトで、ADISCTRL の設定 "Auto-restore during backspace in replacement editing mode" のオプション 2 ではスペースになります。

- **Backspace Character。** "Moves the cursor to the unprotected character position logically preceding the current one, pushes the character there into the retype buffer and replaces it with one popped from the restore buffer. When in insert mode, removal is achieved by moving the remaining characters in the field along one position and popping a character from the overflow buffer to occupy the gap at the end." と "In either case, if the relevant buffer is empty or the next character is not valid for the field, a space or zero (according to type of field) is used."（Server Express 4.0 SP2、"Configuring Your Keyboard"、Standard Adis Key Functions、`uikeyc.htm`。Visual COBOL 11.0 と 8.0 の日本語版 BKCICIADISS043 の 機能 14：文字のバックスペース も同じ：「その文字を再入力用のバッファーにプッシュし、復元用のバッファーから取得した文字に置き換えます」。）
- **ほかに復元バッファーに入れるもの。** Delete Character は "Pushes the character currently under the cursor into the restore buffer"（数字フィールドを除く）。Clear to End of Field と Clear Field は消去した文字を入れます。Clear Screen は復元バッファーと再入力バッファーを空にします（同じページ）。挿入で末尾から押し出された文字はオーバーフロー バッファーに入ります（Insert Single Character、同じページ）。
- **設定。** "Auto-restore during backspace in replacement editing mode. Specify the action of the Backspace key in free-format fields, when in replacement editing mode"：1 "Auto-restore is enabled. Previously overtyped characters are restored, as characters are deleted. This is the default."、2 "Auto-restore is disabled. Deleted characters are replaced by spaces."（Server Express 4.0 SP2、"Configuring Enhanced ACCEPT and DISPLAY"、`uiadcf.htm`。Object COBOL 4.1 の `uiadcf.htm` も同じ。日本語では Visual COBOL 11.0 と 8.0 の BKCICIADCFS023 の 置換編集モードでのバックスペース中の自動復元。）
- **数値。** 00000 の PIC 9(5) で 1、2、4 と入力すると 12400、Backspace で 12000（Server Express 4.0 SP2、"Adis"、`uiadis.htm`）。同じページ："Data entry of simple numeric and numeric-edited fields with no zero suppression is similar to that for alphanumeric fields"。T0320 はこれを、これらのフィールドでは Backspace とクリアが文字のときと同じに働くと読みます。
- **書かれていないこと。** 上書き入力が古い文字を復元バッファーに入れることは設定の説明にしかありません。バッファーに入る文字数、別のフィールドに移ると空になるか（挙げられているのは Clear Screen だけ）も書かれていません。Retype Character は "Pops a character from the restore buffer" ですが、Backspace が入れるのは再入力バッファーです。Visual COBOL 11.0 も同じ書き方（復元用のバッファー）なので、不明のままです。
- **ほかのベンダー（参考のみ）。**
  - RM/COBOL 12 User's Guide、p. 213（フィールド編集キー）と p. 382（TERM-INPUT、BACKSPACE）：破壊的なバックスペースで、置換モードと挿入モードを区別せずに説明されています。カーソルの左の文字を削除し、残りを左に詰め、右端にプロンプト文字（PROMPT がなければスペース）を置きます。
  - 日立 COBOL2002 使用の手引 手引編（3021-3-602-50）、12.2.2 キーの機能、p. 256：BackSpace は「現在カーソルが位置づけられているカラムの入力を取り消し，カーソルが左に 1 カラム移動します」で、そこに何が残るかは書かれていません。3021-3-602-30 と -40 も同じ一覧です。
  - GnuCOBOL：[tools/screens](../../../tools/screens/README.md) で cobc 3.2 を実測（[compatibility.md](../dialects/compatibility/screens.md#gnucobol-の画面)）。ここでは測り直していません。
- **検索して見つからなかったもの。**
  - `reference/micro-focus/**`（全版、英語と日本語）で "replacement mode"、"replace mode"、"overtype"、"insert mode"、"auto-restore"、"restore buffer"、"retype buffer"、置換編集、自動復元、復元バッファ、再入力バッファ：上のページだけです。ここにある Visual COBOL 10.0 と 11.0 の英語ページには Adis の本が含まれていません。Net Express 3.0 と 3.1 の `fhdfed.htm`、Server Express 5.0 の `rhsqst13.htm`、`rhsqus03.htm` はエディターと SQL ツールの話です。
  - Visual COBOL 11.0 日本語版の BKCICIADCFS023 は `reference/` になかったので、https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/BKCICIADCFS023.html から取得しました（200、8.0 のコピーとバイト単位で同じ）。
  - `reference/` の ACUCOBOL-GT 8.1.3 Reference Manual、富士通の PDF 9 冊、日立のほかの PDF：Backspace はありません。
- **Cobaltite にとっての意味。** T0320 までは、`run` は `--dialect MF` で `ACCEPT` の開始時にフィールドのその位置にあった文字を戻しており、Delete やクリアの後、カーソルキーで移動した位置で上書きした後、挿入モードで Adis と違っていました。T0320 からは上記のとおり復元バッファーとオーバーフロー バッファーを持ちます。ページが述べていないところの読み方と拒否するものは [compatibility.md](../dialects/compatibility/screens.md#micro-focus-の画面) にあります。

<a id="acu-window-characters"></a>

## Micro Focus：ACUCOBOL-GT のウィンドウ構文の文字と色（T0034、2026-12-23）

ACUCOBOL-GT のマニュアルは、`DISPLAY WINDOW` の色がウィンドウの中の文にどう効くかは述べていますが、`BOXED`、`DISPLAY LINE`、`DISPLAY BOX`、`SHADOW` をどの文字で描くかは述べていません：それは端末と ACUCOBOL-GT のランタイムの設定に任されており、Micro Focus にはその設定がありません。文字は引き続き拒否します（[compatibility.md](../dialects/compatibility/screens.md#micro-focus-の画面)）。

- **Micro Focus。** "the line-drawing set of the terminal" または "equivalent ASCII characters"（Visual COBOL 11.0 の BKUIUIWNSYS003F001 から F003、Server Express 4.0 SP2 の uiwnsy）。影の見た目も、ウィンドウの色が後の文にどう効くかも書かれていません。
- **文字、ACUCOBOL-GT 8.1.3 Reference Manual。**
  - BOXED："The terminal's line drawing set is used to draw the box. If the terminal does not have a line drawing set, hyphens and vertical bar characters are used."（DISPLAY WINDOW、BOXED Phrase 2、6-148 ページ）。角には触れていません。
  - DISPLAY LINE と DISPLAY BOX："drawn using the best mode available on the display device"、"the appropriate intersection character" を使う（General Rules 1 と 2、6-155、6-158 ページ）。
  - ACCEPT FROM SCREEN は線分をコード X"01" から X"11" として返し、その技術的な注は INSPECT でそれを " -|+++++++++|-|- " に変換しています（6-95、6-96 ページ）。これはプログラム向けの例で、ランタイムが描く文字ではありません。
- **文字、ACUCOBOL-GT 8.1.3 Appendices。** DOS_BOX_CHARS は Windows コンソールのランタイムの 13 の線分を与え、CODE_SYSTEM が設定されていなければ既定値は 196 179 218 191 192 217 193 195 194 180 197 223 220 です（H-58、H-59）。V23_GRAPHICS_CHARACTERS は古い UNIX のランタイムのコードです（H-184）。UNIX の端末の一覧はありません。
- **影。** "The way the shadow is displayed is determined by the SHADOW-STYLE setting of the SCREEN option in your runtime configuration file"（SHADOW Phrase、6-151 ページ）。SCREEN オプションは User's Guide の 4.4.2 節にあり（Appendices、H-137）、Wayback Machine にある 8.1.3 の書籍には含まれていません。W$PALETTE は色 1、8、9、16 が "affect the rendering of window shadows" と述べるだけです（Appendices、I-336）。
- **色。**
  - DISPLAY WINDOW の COLOR："These colors are used whenever the window is erased and as default colors for future ACCEPT and DISPLAY statements"。指定のない色は現在のウィンドウから受け継ぎます（COLOR Phrase 1 と 2、6-148、6-149 ページ）。
  - HIGH、LOW、STANDARD は "set the default intensity for any future ACCEPT/DISPLAY statements made to this window"（6-149 ページ）。
  - REVERSED は "exchanges the window's foreground and background colors. This will affect every ACCEPT and DISPLAY statement in the new window"（6-148 ページ）。そうした文で指定した色や REVERSE-VIDEO がどうなるかは書かれていません。
  - 共通の画面オプションの COLOR Phrase：指定のない色は "the corresponding default for the current subwindow" です（規則 3、6-26 ページ）。その表では背景の白は 256 です（6-25 ページ）が、Micro Focus のページでは 25 です（BKUIUIWNSYS003F003、Server Express 4.0 SP2 の uiwnsy も同じ）。
  - WINDOW_INTENSITY は既定で 1 で、ランタイムは DISPLAY WINDOW の COLOR の輝度を使います（Appendices、H-198）。Micro Focus にはこの設定がなく、そのページは COLOR の属性を "actioned" としています。
- **結論（T0330、2026-12-23）。** これらのページのとおりに実行します：ウィンドウの色と輝度はその消去に使い、その中の文の既定値とし、その中のウィンドウが受け継ぎます。REVERSED はウィンドウの中のすべての文の色を入れ替え、文が指定した色も入れ替えます（"every ... statement"）。拒否するもの：REVERSED のあるウィンドウの中の REVERSE-VIDEO とあらゆる輝度、WITH COLOR の中の反転表示、下線、点滅、白の背景（25 または 256）。[compatibility.md](../dialects/compatibility/screens.md#micro-focus-の画面) を参照。
  - ACUCOBOL-GT の規則を使う理由：Micro Focus はこの構文を ACUCOBOL の構文と呼んでいます（"Your COBOL system provides some support for ACUCOBOL windowing syntax"、Server Express 4.0 SP2 の uiwnsy；Visual COBOL 11.0 の書籍 "ACUCOBOL-GT window syntax"、BKUIUIWNSY）。Micro Focus のページが異なることを述べているところでは、そちらを優先します：WITH COLOR の 0 は既定のランタイムシステム属性、つまり黒地に白（BKUIUIWNSYS003F003；Server Express 4.0 SP2 の uidatt）で、現行のウィンドウの色（6-26 ページ、規則 3）ではありません。
- **検索したが見つからなかったもの。**
  - ACUCOBOL-GT 8.1.3 User Interface Programming（Book 2）：グラフィカルなコントロール（BAR、FRAME、枠のスタイル）だけで、テキストモードのウィンドウの文字はありません。
  - `reference/acucobol/` の extend 9.0 から 10.2 のリリースノート：BOXED は入力フィールドについてだけです（9.2.3 の ECN-4274、9.2.1）。
  - Wayback Machine の `supportline.microfocus.com/documentation/books/acu/813/` の一覧：PDF は Reference Manual、Appendices、User Interface Programming だけです。
- **ダウンロードしたもの。** `reference/acucobol/acucobol-gt-8.1.3-appendices.pdf`。

<a id="mf-pic-u"></a>

## Micro Focus：PIC U、UTF-8 項目、U 関数（T0346、2026-12-23）

Micro Focus はネイティブ COBOL で、Visual COBOL と Enterprise Developer 6.0（レベル `MF"21"`）から字類 UTF-8 の `PIC U` 項目を持ちます。英数字の UTF-8 テキストに対する U 関数はそれより古く、2.2 Update 2（レベル 18）からです。したがって文法の `PIC U` に対する `MF>=21` は正しく、T0333 の拒否（「IBM のみ」）は Micro Focus 6.0 以降については誤りです。そこでは以下のページに基づいて実装すべき機能です。COBOL Server 2.3J（レベル 18）には `PIC U` はありませんが、U 関数はあります。

- **バージョンごとの開始**（amc の日本語マニュアル `VC<v>/Eclipse/` と `reference/micro-focus/visual-cobol-<v>-ja/`）：

| 機能 | 最初のバージョン | ページ |
| --- | --- | --- |
| `ULENGTH`、`UPOS`、`USUBSTR`、`USUPPLEMENTARY`、`UVALID`、`UWIDTH`（英字または英数字の UTF-8 テキストの引数） | ED 2.2 Update 2（2.1、2.2、2.2 Update 1 は 404）、2.3 にもあり | GUID-B1074B5A（ULENGTH）とその兄弟ページ：「argument-1 must be alphabetic or alphanumeric, and must contain valid UTF-8 encoded characters」 |
| `PIC U`、`BYTE-LENGTH`、`U"…"`、`UX"…"`、`GROUP-USAGE UTF-8`、MOVE、比較、VALUE | 6.0（5.0 にはどれもない） | 6.0 の新機能（GUID-60E2DD1E）：「IBM の Enterprise COBOL バージョン 6.3 で導入された PIC U データ型がネイティブ COBOL でサポートされるようになりました」 |
| 各国文字（UTF-16）と UTF-8 の引数に対する U 関数 | 6.0 | GUID-60E2DD1E、11.0 の ULENGTH |
| `DYNAMIC LENGTH`（PIC X または PIC U）、JVM COBOL の `PIC U` | 7.0 | 7.0 の新機能（GUID-08188A1C）、GUID-281996F7 |
| 指令 `DISPLAY-PICU"ANSI"`/`"UTF8"` | 8.0（6.0 と 7.0 にはページがなく、指令一覧 HRCDRHCDIR0W にもない） | 8.0 の新機能（GUID-44E3F22D）、GUID-D7ABC936 |
| レベル 21 = 6.0、22 = 8.0、23 = 10.0 | | 指令 MF、11.0 の HRCDRHCDIR4E |

- **規則**（記載がなければ 11.0。6.0 から 10.0 の同じページにも同じ節があります）：
  - 記憶域：「各文字に必要な記憶域のバイト数は 4 バイトです」。したがって `PIC U(4)` は 16 バイトです。使われないバイトは x'20' で埋められ、切り捨ては文字境界で行われます（UTF-8 データ、6.0 と 11.0 の GUID-ED574236）。`PIC U(n)` の LENGTH は記憶域が 4*n バイトでも常に n です（LENGTH、HRLHLHPDF70O）。
  - `PIC U BYTE-LENGTH n`：ちょうど n バイトで、UTF-8 の空白で埋めるか切り捨てます。U は 1 つだけ、DYNAMIC LENGTH とは併用不可、文字数は [ceil(n/4), n] の範囲です（PICTURE、HRLHLHPDF40G、GUID-ED574236）。`GROUP-USAGE UTF-8` の集団には BYTE-LENGTH の項目だけを置け、集団はそのバイト長の `PIC U BYTE-LENGTH` として扱われます（GROUP-USAGE、HRLHLHPDF40V）。
  - USAGE：UTF-8 のみで、省略すると暗黙に指定されます。使える表意定数とほかの句は一覧があります（HRLHLHPDF40G、記号 U）。
  - VALUE：UTF-8 定数、英数字定数（UTF-8 に変換）、または表意定数。固定文字長なら文字数が、BYTE-LENGTH ならバイト数が収まる必要があります（VALUE、HRLHLHPDF40R）。
  - 定数 `U"…"`/`U'…'` は `\uhhhh` と `\U00hhhhhh` のエスケープを持ち（D800–DFFF は不可）、`UX"…"` は有効な UTF-8 か検査されます。字類 UTF-8 の定数はネイティブ COBOL のみです（UTF-8 定数、GUID-03D75585）。表意定数：SPACE は UX'20'、HIGH-VALUE は UX'F48FBFBF'、LOW-VALUE は UX'00'（表意定数値、HRLHLHCLANU014F004）。
  - MOVE：UTF-8 以外の送り出し側はまず UTF-8 に変換され、UTF-8 から UTF-8 へは変換されません。切り捨てで文字を分けないことは「プログラマーの責任」です（MOVE、HRLHLHPDFA02）。概説ページは、UTF-8 項目は各国文字か UTF-8 の項目にだけ移せ、英字、英数字、各国文字、UTF-8 だけを受け取ると言います（GUID-ED574236）。
  - 比較：もう一方の作用対象は UTF-8 に変換され、短い方は UTF-8 の空白で埋められ、文字は 16 進値で比較され、PROGRAM COLLATING SEQUENCE は影響しません（比較条件、HRLHLHPDF60C）。
  - UTF-8 を受ける関数：BIT-OF、BYTE-LENGTH、DISPLAY-OF、HEX-OF、LENGTH、LOWER-CASE、NATIONAL-OF（デフォルト CCSID 1208）、TRIM、UPPER-CASE と 6 つの U 関数（GUID-ED574236、HRLHLHPDF70E、HRLHLHPDF70S、HRLHLHPDF70Z、HRLHLHPDF71H）。UNSTRING は USAGE UTF-8 を受けます（HRLHLHPDFC0B）。
  - `DISPLAY-PICU`：`ANSI`（デフォルト）は `PIC U` 項目を表示前にコード ページ 1252 に変換し、`UTF8` はそのまま表示します。UTF-8 のコード ページや UNIX の UTF-8 の LANG では `UTF8` にします。9.0 からは「Enterprise Server 環境では DISPLAY-PICU"UTF8" を設定しないでください」が加わります（8.0 と 9.0 の GUID-D7ABC936）。
- **不明な点（実装するタスク向け）。**
  - 予約語表は `BYTE-LENGTH` をレベル 22（8.0）としますが、6.0 の PICTURE ページにはすでに BYTE-LENGTH 指定があります（[dialect-versions.md](../dialects/dialect-versions.md)）。
  - UNIX で UTF-8 以外のロケール（本番の Shift_JIS など）のとき `DISPLAY-PICU"ANSI"` が何を表示するか：ページはコード ページ 1252 しか挙げません。
  - UTF-8 から英数字への MOVE は、HRLHLHPDFA02 の MOVE 表と概説 GUID-ED574236 を突き合わせて読む必要があります。
- **ダウンロード**（`reference/micro-focus/t0346/`）：6.0 と 11.0 の UTF-8 データ、8.0 と 9.0 の DISPLAY-PICU、6.0、7.0、8.0 の新機能、7.0 と 8.0 の指令一覧、ED 2.2 Update 2 の ULENGTH。
- **探したが見つからなかったもの。**
  - amc の DISPLAY-PICU（GUID-D7ABC936）：`VC60`、`VC70`、`ED60`、`VC120` は 404。`VC120` の UTF-8 データ（GUID-ED574236）も 404（amc に 12.0 はない）。
  - `ED21`、`ED22`、`ED22U1`（`html/`）の ULENGTH（GUID-B1074B5A）は 404。Visual COBOL 2.2 Update 2 の新機能（GUID-AD5D0C55）は U 関数に触れていません。
  - `reference/` の Visual COBOL 3.0 から 5.0、Enterprise Developer 2.1 から 5.0 の言語リファレンスに PIC U、USAGE UTF-8、BYTE-LENGTH はありません。
- **これを固定すべきテスト**（実装または拒否するタスクが追加）：各テストがページを名指しします。少なくとも HRLHLHPDF40G、GUID-ED574236、GUID-03D75585、HRLHLHPDF40R、HRLHLHPDFA02、HRLHLHPDF60C、HRLHLHPDF40V、HRLHLHPDF70O、GUID-D7ABC936、HRCDRHCDIR4E（`MF"21"` 未満では PIC U を拒否し、それ以降は受け付ける）。U 関数はレベル 18 から、GUID-B1074B5A。

<a id="mf-amc-ja-editions"></a>

## Micro Focus：amc の日本語版、2.3 とその Update（T0385、T0386、T0389、T0395、2026-12-24 と 25 日）

Visual COBOL と Enterprise Developer の全版の日本語 HTML マニュアルは、一つの索引に載っています：`https://www.amc.rocketsoftware.co.jp/support/manuals.asp`。2026-12-24 まではどの調査も使っていませんでした。これで、`reference/` になかった 2.3 Update 1 と 2 が見つかりました。取得した索引は `reference/micro-focus/other-books/t0386/manuals.asp.html` です。

- リンク先は Enterprise Developer の `ED21` ～ `ED110`（2.1、2.2、2.2 Update 1 と 2、2.3、2.3 Update 1 と 2、3.0 ～ 11.0）、Visual COBOL の `VC23U2` と `VC30` ～ `VC110`、Net Express 4.0 ～ 5.1 と Server Express 2.0 ～ 5.1 の日本語マニュアルです。3.2J はありません。
- ページ ID はどの版でも同じです。2.3 とその Update のページは 11.0 と同じ名前なので（HRCDRHCDIR2J、HHBUCHCOMP09 など）、ある版で引用したページをほかの版でも同じ名前で引けます。
- 言語リファレンスの起点は GUID-D84DDFBC（2.3 Update 1 以降）または HRLHLHPREF、コンパイラ指令は目次の `HRCDRH…` のページです。

`https://www.amc.rocketsoftware.co.jp/manuals/` の下のフォルダーには三つの形があります：

| 版 | マニュアルのフォルダー | Visual Studio 版 |
| --- | --- | --- |
| 2.1、2.2、2.2 Update 1 と 2 | `ED21/html/` など | なし |
| 2.3、2.3 Update 1 | `ED23/html/`、`ED23U1/html/` | `html2/` |
| 2.3 Update 2 | `ED23U2/Eclipse/`、`VC23U2/Eclipse/`（`ED23U2/html/` は 404） | `VS2012/`、`VS2013/`、`VS2015/` |
| 3.0 | `ED30/Eclipse/`、`VC30/Eclipse/` | `VS2012/`、`VS2013/`、`VS2015/`、`VS2017/` |
| 4.0 | `…/Eclipse/` | `VS2013/`、`VS2015/`、`VS2017/` |
| 5.0 ～ 7.0 | `…/Eclipse/` | `VS2017/`、`VS2019/` |
| 8.0 | `…/Eclipse/` | `VS2017/`、`VS2019/`、`VS2022/` |
| 9.0 ～ 11.0 | `…/Eclipse/` | `VS2022/` |

各版にあるもの（T0386、2026-12-24。Enterprise Developer と、別冊の場合は Visual COBOL）。これらのページは今は `reference/micro-focus/*-ja/` にあります（T0386 の README 行）。指令ページの比較は `tools/mf-manuals/ja-editions-directives.tsv`、仕様の図の比較は `crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv` です。

| 版 | 言語リファレンスのページ数 | 指令のページ数 | 前の版から変わった指令ページ（構文 / 言い回しのみ） |
| --- | --- | --- | --- |
| 2.1 | 418 | 341 | – |
| 2.2 | 418 | 344 | 6 / 8 |
| 2.2 Update 1 | 410 | 344 | 21 / 2 |
| 2.2 Update 2 | 433 | 342 | 39 / 4 |
| 2.3 | 433 | 344 | 33 / 1 |
| 2.3 Update 1 | 456 | 344 | 81 / 250 |
| 2.3 Update 2（ED、VC） | 457、464 | 344、342 | 62 / 42。VC と ED の比較：15 ページ違う |
| 3.0 | 888 | 343（VC 341） | 25 / 44 |
| 4.0 | 890 | 343（VC 339） | 27 / 4 |
| 5.0 | 908 | 341（VC 337） | 201 / 133 |
| 6.0 | 920 | 341（VC 337） | 55 / 71 |
| 7.0 | 924 | 341（VC 337） | 6 / 6 |
| 8.0 | 936 | 341（VC 337） | 7 / 1 |
| 9.0 | 951 | 341（VC 337） | 7 / 8 |
| 10.0 | 936 | 341（VC 337） | 10 / 8 |
| 11.0 | 936 | 341（VC 337） | 2 / 0 |

- 351 の指令ページのうち 346 が 2.1 ～ 11.0 のどこかで変わっています。大きな変化は 2.3 から 2.3 Update 1（訳し直し）、4.0 から 5.0、5.0 から 6.0 です。変化はハッシュと語の集合で見つけたもので、読んだのは 2.3 とその Update の分だけです（下記）。
- 比較していないもの：言語リファレンスと指令以外のマニュアル（仕様が引くページを除く）、索引の Net Express と Server Express の項目（NCHAR については T0385 が調べました）。

Visual Studio 版の内容は Eclipse 版と同じで、マネージコード向けの部分だけが違います。Cobaltite は Eclipse 版を引用します。

- 2.3 Update 2 以降、目次のページは Eclipse と同じです（2.3 Update 2 は 1 ページ多い）。
- 各版 4（2.3 の `html2/`）～ 122（9.0）ページの文が違い、多くは Eclipse が JVMGEN や JVM と書くところを ILGEN や .NET としています（例：HRLHLHARES01U005、HRCDRHCDIR0H）。各版の最新 IDE のこれらのページは `reference/micro-focus/*-<ide>-ja/` にあります。
- 図は Eclipse と同じバイト列です。例外は 3.0 の 9 枚と 4.0 の 5 枚（`HRLHLHPDF306IMG`、`901`、`902`、`C19`、`C20` など）で、同じ版の Eclipse のページは `lrpdf…` を表示します。
- バイト比較していないもの：古い Visual Studio フォルダー（2.3 Update 2 ～ 4.0 の VS2012、VS2013、VS2015、5.0 ～ 8.0 の VS2017、8.0 の VS2019）。ページの一覧は Eclipse と同じです。

Enterprise Developer と Visual COBOL の 3.0 ～ 5.0 は一部の図の描き方が異なり、Enterprise Developer 5.0 の Eclipse 版マニュアルには誤りが 2 つあります（T0393、2026-12-25）。各仕様の `#` 行に、その版がどちらのマニュアルに基づくかを書きました。`crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv` の 3.0 ～ 5.0 の行はすべて注記済みです。

- 読んだ目次：ED30 と ED40 の `tocView.html`、VC30 と VC40 の `tocViewVC.html`、ED50 と VC50 の `mf-toc.html`（いずれも `https://www.amc.rocketsoftware.co.jp/manuals/` 以下）。
- ENTRY 書き方 1：Visual COBOL 3.0 と 4.0 は 5.0 の `HRLHLHPDF901IMG` を表示し、呼び名があります。Enterprise Developer 3.0 と 4.0 は呼び名のない `lrpdf901` を描きます。
- READ：`HRLHLHPDFB02` は Visual COBOL では READ、Enterprise Developer 3.0 ～ 5.0 では RAISE です。Enterprise Developer 3.0 と 4.0 は READ を `HRLHLHPDFB03` に描きます（`lrpdfb06` ～ `lrpdfb10`）。Visual COBOL 3.0 と 4.0 にも `HRLHLHPDFB03` があり、`lrpdfb06` ～ `lrpdfb10` を載せた READ のページです。
- Enterprise Developer 5.0（Eclipse）：目次の READ の項目が古い RAISE のページにリンクしているため、READ は Visual Studio 2019 版にしかありません。このフォルダーは `lrpdfb17` と `lrpdf915` を提供しません（404）。Visual COBOL 5.0 は 4.0 と同じバイト列で提供します。
- THREAD-LOCAL-STORAGE（`HRLHLHPDF304`）：2.1 ～ 4.0 は `lrpdf325` を表示し、5.0 の `HRLHLHPDF325IMG` と同じバイト列です。

2.3、2.3 Update 1、2.3 Update 2 の指令ページはいくつかの規則で違い、`MF:VC-2.3`、`MF:VC-2.3-U1`、`MF:VC-2.3-U2` はそれぞれのページに従います（T0389、2026-12-24）。方法：`ED23/html/`、`ED23U1/html/`、`VC23U2/Eclipse/` の HRCDRHCDIR0W からリンクされた 349 ページを、構文、既定値、`$SET` の欄で比べました。言い回しと IL だけの変更は除いています。規則を決めるページは `reference/micro-focus/visual-cobol-2.3-ja/` にあります。

- `DBSPACE"MIXED"` は 2.3 Update 1 から（`ED23` と `ED23U1` の HRCDRHCDIR2J）。テスト `micro_focus_dbspace_mixed_from_2_3_update_1_hrcdrhcdir2j`（`options.rs`）と `dbspace_mixed_from_2_3_update_1_hrcdrhcdir2j`（`micro_focus_dbcs.rs`）。
- `NATIONAL`、`COMMAND-LINE-LINKAGE`、`EBC-COL-SEQ` は 2.3 Update 2 から（`VC23U2` の HRCDRHCDIR0W。`ED23` と `ED23U1` にはない）。
- 2.3 Update 1 から、`cobol.dir` の拒否された指令はコンパイルを打ち切ります（HHBUCHCOMP09、[上記](#mf-directive-files)）。
- どちらの Update もレベル 18 です（`ED23U1` と `VC23U2` の HRCDRHCDIR4E）。予約語は `ED23U1` と `VC23U2` の HRLHLHARES01U005（同じページ）です。
- ほかの違いは T0395 が読みました（次の段落）。

2.3 の指令の文は、いくつかの既定値と値で 11.0 と違います（T0395、2026-12-24 と 25 日）。T0399 から Cobaltite は既定値と ARITHMETIC の `$SET` に製品ごとに従います。後から加わった値は T0400 から製品ごとに拒否します。DIALECT の設定は T0401 から製品ごとに従います。行は `tools/mf-manuals/ja-23-directive-changes.tsv` にあります（30 行：ページ、欄、2.1 ～ 2.3、2.3 Update 1、2.3 Update 2、それ以降、Cobaltite の動作、2.3 に従っているか）。

- 既定値、製品ごとに従うもの（T0399）：NOPRESERVECASE（2.1 ～ 2.3 の HRCDRHCDIRC9、2.1 の英語のページを含む。DIALECT"ENTCOBOL" のときと 2.3 Update 1 からは PRESERVECASE）、NOFASTINIT（2.1 ～ 2.3 Update 2 の GUID-4ADDAE29。3.0 から FASTINIT）、SOURCE-ENCODING"OEM"（2.1 ～ 2.3 Update 1 の GUID-8D8BB85B。2.3 Update 2 から "ANSI"）。コマンド行の SOURCETABSTOP"8" と SIGN"ASCII" には以前から従っています。
- ARITHMETIC：2.2 と 2.2 Update 1 は "$SET: 不可"（HRCDRHCDIR1A）、2.1 と 2.2 Update 2 からは "初期"。2.1 より前はすべて "$SET: No" です。1994 年の System Reference と、Object COBOL 4.1、Object COBOL Developer Suite 4.1.40 と 4.2、Server Express 1.0、2.0、2.0.11 SP1、2.2 SP1 の cyadir がそうで、4.0 SP2、5.0、5.1 の cyadir は "$SET 不可" です。REUZE Developer 6.0d（レベル 14）の rhcdir1a と Studio Enterprise Edition 6.0 SP1（レベル 15）の HRCDRHCDIR1A も "$SET: No" です。レベル 13 のページはここになく、12 と 14 と同じに扱います。指定されたときコンパイラがどうするかを書いたページはありません。製品ごとに従います。
- 2.3 のページにない値。T0400 から製品ごとに拒否します：NO-SOURCETABSTOP（HRCDRHCDIRCE、2.3 Update 1 から）、SIGN の方言とモードの値（HRCDRHCDIR61、2.3 Update 1 から）、COMP"opt"（HRCDRHCDIR1Z、2.3 Update 2 から）、RECMODE"RMCOBOL"（HRCDRHCDIR5H、2.3 Update 1 から）、CHECKDIV"ACOS" と "ISO2002"（HRCDRHCDIR1U、4.0 から）、DIALECT"ACU"（HRCDRHCDIR2P、2.3 Update 1 から）、NOPRINT-EXT（HRCDRHCDIR58、2.3 Update 1 から）。
- INDD（HRCDRHCDIR3O）と USE（HRCDRHCDIR74）は 2.3 Update 2 で書き方が増えます。Cobaltite はどちらもすべての書き方で拒否します。
- DIALECT の設定（HRCDRHCDIRB0 ～ HRCDRHCDIRBC、DOSVS は GUID-890698BF）は T0401 から製品ごとに従います。2.1、2.2、2.2 Update 1、2.2 Update 2、2.3、2.3 Update 1、2.3 Update 2、3.0、4.0、5.0 ～ 10.0 の日本語ページの項目一覧を 11.0 と項目ごとに比べました（`directive-sets/MF.toml` の `[[differs]]`）。
  - 2.1 ～ 2.3 Update 2：OPT のない ALIGN、MF に FASTINIT がない、ANS85 とほとんどのメインフレーム方言に COMS85、HOSTNUMMOVE"2" と HOSTNUMCOMPARE"2"、RECMODE"COB370" と PERFORM-TYPE"COB370"、NOEXTINDEX と NOOLDSTRSUB、MF には NOFLAGCD、ANS85 に TRUNCCALLNAME"8" がない。
  - 2.1 ～ 2.2 Update 1 ではさらに：COMP5-BYTE-ORDER"NATIVE"（MF、ENTCOBOL、OS390、BS2000）、値のない INDD・OUTDD・STICKY-LINKAGE、FLAGCD"W"。2.3 Update 1 は ENTCOBOL に TRUNCCALLNAME"8" と HOSTFD を、DOSVS に HOSTFD を加えます。
  - 3.0 と 4.0：ANS85 とメインフレーム方言にまだ COMS85、HOSTNUMMOVE"2"、NOEXTINDEX。5.0：COMS85 なし。6.0 ～ 10.0 は 11.0 と同じ。
  - ページの誤記。隣の版で同じ位置にある NSYMBOL"NATIONAL" と COPYLISTCOMMENT"7" と読みます：NONSYMBOL"NATIONAL"（2.2 Update 2 と 2.3 の ENTCOBOL）と COPYCOMMENT"7"（2.2 Update 2 ～ 2.3 Update 2 の VSC23 と VSC24）。これらの方言はいずれにしても拒否されます。
- COB370 か COBOL370 か（2026-12-25 調査）：2.1 ～ 2.3 のページは食い違っています。そこでは DIALECT の名前を両方とも受け付けます。どちらの名前でも、一覧が INDD と OUTDD を設定して拒否されるので、名前に依存するプログラムはありません。この二つを将来サポートするなら、この名前は未規定動作の登録簿の項目になります。
  - 2.1 ～ 2.3：DIALECT のページ（HRCDRHCDIR2P）は COBOL370 だけを挙げ、HRCDRHCDIRB3 にリンクしています。そのページは DIALECT"COB370"、"COB371"、"COB372" と書き、英語のタイトルは "COB370, COB371 and COB372 DIALECT settings" です。
  - 2.3 Update 1 と 2：DIALECT のページは方言のページのタイトル "COB370, COB371, COB372" を挙げます。HRCDRHCDIRB3 は 2.3 と同じです。
  - 3.0 ～ 11.0：HRCDRHCDIRB3 は DIALECT"COBOL370" ～ "COBOL372" と書きます。日本語のタイトルは COB370 のままで、英語のタイトルは "COBOL370, COBOL371 and COBOL372 DIALECT settings" です（3.0 のページのフィードバックの件名、英語版 7.0 ～ 12.0 の目次）。
  - Server Express 4.0 SP2（cyadir）：DIALECT は COBOL370 を挙げ、COBOL371 と COBOL372 はありません。DIALECT"COBOL370" の一覧には PERFORM-TYPE"COB370" がありますが、そこの PERFORM-TYPE のページには MF、OSVS、RM しかありません。
  - RECMODE（HRCDRHCDIR5H）：2.1 ～ 2.3 は COB370、2.3 Update 1 から COBOL370。PERFORM-TYPE（HRCDRHCDIR53）：2.1 ～ 4.0 は COB370、5.0 から COBOL370 と OS390。どちらも製品ごとに従います（T0401）。
  - ほかに調べて見つからなかったもの：`reference/micro-focus/enterprise-developer-2.1-en`（指令のページがない）、microfocus.com の英語版 Visual COBOL と Enterprise Developer 2.3（404 へリダイレクト、既出の記録どおり）、ここにある英語版 7.0 ～ 12.0（指令のページに COB370 はない）。
- DOSVS（2026-12-25 取得）：2.1 ～ 2.3 の DIALECT のページがリンクする HRCDRHCDIRB4 は、`ED21`、`ED22`、`ED22U1`、`ED22U2`、`ED23`（`html/`）で 404 です。GUID-890698BF は `ED21` と `ED22` で 404、`ED22U1`、`ED22U2`、`ED23`（`html/`）と `ED30`、`ED40`、`ED50`、`ED60`、`ED70`、`ED80`、`ED100`、`ED110`（`Eclipse/`）で 200 です。そのため DIALECT"DOSVS" は 2.1 と 2.2 で拒否します。
- 2026-12-24 と 25 日に取得（すべて 200）：`ED21`、`ED22`、`ED22U1`、`ED22U2`、`ED23`（`html/`。2.1 と 2.2 は英語の文を返す）の GUID-8D8BB85B、`ED23/html/` の GUID 指令ページ 45、`ED110/Eclipse/` の 78、`ED30`、`ED40`、`ED50`（`Eclipse/`）の GUID-4ADDAE29。README 行とスクリプト（`reference/micro-focus/other-books/t0395/`）は T0395 のものです。
- 調べていないもの：3.0 ～ 10.0 の GUID 指令ページ（FASTINIT を除く）、Visual Studio 版、指令のマニュアル以外のページ。
- 2026-12-25 に取得（T0399、すべて 200）：`ED21`、`ED22`、`ED22U1`、`ED22U2`（`html/`。2.1 と 2.2 は英語）の GUID-4ADDAE29。4 つとも既定値は NOFASTINIT です。
- レベル 16 より前の FASTINIT：NOFASTINIT として扱います。
  - レベル 12 までは指令のマニュアル（Object COBOL 4.1 と Server Express 1.0、2.0、2.2 SP1、4.0 SP2 の `cyadir`）に FASTINIT がなく、INITIALIZE は基本 FILLER 項目に影響しません（Object COBOL 4.1 の言語リファレンス、`lrpdf9.htm`）。
  - レベル 13 ～ 15：その指令一覧はここにないので、ほかの指令と同じく、レベル 12 と 16 の両方にあるものを採ります。レベル 16 は NOFASTINIT です。
  - grep だけでは決められません：ここにある古いマニュアルの一部は grep で読めない PDF です。

DBSPACE をどの `$SET` に書けるか、CHECKREFMOD をなぜ拒否するかは、製品ごとのページに従います（T0398、2026-12-25）。

- DBSPACE：Object COBOL 4.1 と Server Express 2.2 SP1 の `cyadir` は "$SET: Any"、Server Express 4.0 SP2 のものは "$SET 任意の行"。2.1 ～ 2.3 の HRCDRHCDIR2J は "$SET: 任意"、2.3 Update 1 からは "初期"。後の `$SET` はその後にコンパイルされるものに効きます（2.3 の HHBUCHCOMP08）。T0403 から、その後の各データ記述と各文にこれを適用するので、プログラム内の DBSPACE はもう拒否しません。
- CHECKREFMOD：2.3 の GUID-874F9C72 には制約がなく、チェックに失敗したときどうなるかも書かれていません。同じマニュアルの HRCDRHCDIR0D はマネージ COBOL と書いています。これは `UDI008` の点で、ポリシーのどのレベルでも拒否します（T0399）。2.3 Update 1 と 2 の GUID-874F9C72 と 3.0 ～ 5.0 の HRCDRHCDIR0D ではマネージ COBOL のみ、6.0 ～ 10.0 の HRCDRHCDIR0D と 11.0 の GUID-874F9C72 では JVM COBOL のみで、11.0 の HRCDRHCDIR6Q は SSRANGE"2" と "3" と比べています。

`DBCS` の既定値は、2.1 ～ 4.0、レベル 8 ～ 10、Windows のレベル 11、12 以降の UNIX でははっきりせず、未定義動作点 `UDI007` として登録しています（T0389、[unspecified-behaviour.md](../unspecified-behaviour.md)）。

- 2.1 ～ 4.0 の HRCDRHCDIR2I（`VC23U2/Eclipse/` を含む）：既定値は NODBCS で、プラットフォームの区別はありません。5.0 から：Windows では DBCS"3"、UNIX では NODBCS。
- HRCDRHCDIR2P と HRCDRHCDIRB7：既定の方言 DIALECT"MF" は DBCS"3" を設定します。
- 2.1 より前のページ（rhcdir2i）は、その製品のプラットフォームの既定値を書いています。Windows：Net Express 5.1 WrapPack 1（レベル 12）と REUZE Developer 6.0d（レベル 14）は DBCS"3" なので、`MF:LEVEL-12` ～ `MF:LEVEL-15` は Windows で DBCS"3" を採ります。UNIX：Server Express 4.0、4.0 SP2、5.0、5.1、5.1 WrapPack 2 は NODBCS です。
- 2.1 の日本語のページは、UNIX の製品である Server Express 5.1 のページと一字一句同じで、既定値の後の「方言」だけが抜けています。Windows だけで動く Visual Studio 用の 2.3 Update 2、3.0、4.0 のページも NODBCS です。したがって Windows での 2.1 ～ 4.0 の NODBCS は UNIX の文の名残と思われますが、これらの版に DBCS"3" と書いたページはありません。
- 既定値の後の "( Dialect )" は、DIALECT が設定する指令の印です（Server Express 4.0 と REUZE 6.0d の rhcdir0x："Directives that are set by DIALECT are indicated by ( Dialect )"）。既定の方言が設定に数えられるかどうかは述べていません。
- これらの本では MF の既定値はどれも 7 より大きく、MF は "sets DBCS"3" and DBSPACE immediately" です（rhcdir4e、HRCDRHCDIR4E）。DBSPACE のページはこの既定値を数えますが（HRCDRHCDIR2J）、DBCS のページは述べていません。
- Visual COBOL 3.0 と 4.0 の英語のページ（`VC30/DevHub/`、`VC40/EclUNIX/`）は Web 検索の索引にありますが、読めませんでした。サイトは 404 のページへ転送し、Wayback Machine に保存はありません。
- 探して見つからなかったもの：Wayback Machine にある 2.1 ～ 4.0 の英語のページ（documentation.microfocus.com の Enterprise Developer、Visual COBOL、Studio Enterprise Edition 6.0 の infocenter、www.microfocus.com/documentation の 2.2 ～ 4.0。索引が停止していたので、アドレスを直接調べました）。docs.rocketsoftware.com の検索で出るのは、これらの製品の 7.0 以降です。"Upgrading to Visual COBOL" の 2.0 と 10.0、Cumulative Changes の 10.0 と 12.0 は、この既定値の変更に触れていません。Server Express Remote Development Option のヘルプでは既定値が空です。
- UNIX のレベル 11 は NODBCS に定まっています。DBCS のページがそう定め、既定の方言 DIALECT"ANS85" も同じです。ANS85 には NOMF もあるので、既定の MF"10" とその DBCS"3" は効きません（Server Express 1.0、2.0、2.0.11 SP1、2.2 SP1 の cyadir の DBCS と DIALECT）。
- Windows のレベル 11 はレベル 10 と同じです。"All default directive settings in Net Express are the same as in Object COBOL V3.4, Workbench V3.4, Object COBOL V4.0, Workbench V4.0, and Visual Object COBOL V1.0" とあり、DIALECT の既定は NODIALECT です（Net Express 3.0 の mcdire の 6.1 と 6.5、および 3.1 の mcdire）。この章は DBCS の既定値を挙げておらず、この 2 製品の指令の完全な一覧は見つかりませんでした。
- レベル 9 と 10 に DIALECT はなく、そこでは 7 より大きい MF がただちに DBCS"3" を設定し、既定値 NODBCS と食い違います。既定値は、HP MPE/iX 5.0 の再版の System Reference Volume 2（B2433-90046、`system-reference-2-34` と `-38`）では MF"9"、Object COBOL 4.1、4.1.40、4.2 の cyadir と 3.2 の注意書き（changes.1）では MF"10" です。どちらも "Environment: All" なので、Windows も例外ではありません。レベル 8 もこれらのページを根拠とします。MF"8" は 7 より大きいので DBCS"3" を設定します。
- レベル 7 まで：上のページでは MF"7" は DBCS"2" を設定し、それより小さい値は DBCS を設定しません。したがって DBCS"3" は誤りになり、すべてのプラットフォームで、方針のどのレベルでも拒否します。
- 探して見つからなかったもの：Wayback Machine にある Net Express 3.0 と 3.1 の指令の一覧。レベル 1 ～ 10 の製品の DOS、Windows、OS/2 用のヘルプは、Web には第三者による複製（discmaster.textfiles.com、dos-help.soulsphere.org）しかなく、公開する権利があるかどうかは分かりません。この点はそれらを根拠にしていません。
- DBCS のページ自身のほかに NODBCS を支持するページはないので、`unguaranteed` は DIALECT"MF" と MF の既定値が設定する DBCS"3" を採ります。
- したがって DBCS も NODBCS もなく DBCS の項目や定数を使うプログラムは、既定では拒否します（`UDI007`）。`MF:VC-2.1` ～ `MF:VC-4.0`（と `MF:LEVEL-16` ～ `MF:LEVEL-19`）とレベル 8 ～ 10 ではすべてのプラットフォームで、レベル 11 では Windows で、12 以降のほかのバージョンでは UNIX でです。`unguaranteed` では警告付きで DBCS"3" を採ります。
- テスト：`micro_focus_dbcs_levels`（`options.rs`）、`dbcs_default_of_2_3_hrcdrhcdir2i`（`micro_focus_dbcs.rs`）、同じファイルの `dbcs_default_before_level_12_cyadir_dbcs_dialect_mf_b2433_90046_mcdire`、およびそのファイルと cobaltite-java の `micro_focus.rs` の `dbcs_default_on_unix_udi007_rhcdir2i_hrcdrhcdir2i_hrcdrhcdirb7`。

## Micro Focus：コピーブックの検索順序、COBCPY と COPYPATH（T0419、2026-12-25）

「コピーブックの検索順序」（HHBUCHCOMP0D）は 2.1 から 11.0 のすべての日本語版にあり、その順序は 4.0 で変わりました。バージョンごとに従います（[sources.md](../dialects/compatibility/sources.md#cobcpy-と-copypath)）。

- 4.0 から 11.0：ライブラリのフォルダー、メイン ソース プログラムのフォルダー、プロジェクトのコピーブック パス、COBCPY。取得（200）：`VC40`、`VC50`、`VC60`、`VC70`、`VC80`、`VC90`、`VC100`、`VC110`、`ED40`、`ED50`、`ED60`、`ED70`、`ED80`、`ED90`、`ED100`、`ED110`（`Eclipse/`）。
- 2.1 から 3.0：まずコピーブック パス、次にライブラリ、メイン ソース プログラム、COBCPY。取得（200）：`ED21`、`ED22`、`ED22U1`、`ED22U2`、`ED23`、`ED23U1`（`html/`）、`ED23U2`、`VC23U2`（`Eclipse/` と `VS2015/`）、`VC30`、`ED30`（`Eclipse/`）。
- T0417 の「2.3 の 404」はパスの問題でした：`ED23/Eclipse/` と `ED23U1/Eclipse/` は 404、`ED23/html/` と `ED23U1/html/` にはページがあります。`VC23/html/`、`VC23/Eclipse/`、`VC23U2/html/`、`ED23U2/html/` と `html2/` は 404。
- 2.1 より前：Server Express 4.0 SP2 のコンパイラの章（`cycomp.htm`、日本語）の 6.6.1 と 6.6.2：ライブラリのフォルダー、ライブラリがなければメイン ソース プログラムのフォルダー、次に COBCPY。表 6-1 から、ライブラリは COBCPY の下のフォルダーではありません。プロジェクトのコピーブック パスはそこにありません。
- COBCPY：Server Express 4.0 SP2 の `cyaenv.htm`：UNIX では `:` 区切り、空のフォルダーはカレント フォルダー。Visual COBOL 11.0 の環境変数の一覧は名前を挙げるだけです。
- AMC の Server Express 向け公開 FAQ SX03005（`reference/micro-focus/other-books/t0424/amc-faq/SX03005.html`、T0424 が見つけたもの）も同じです：コピーブックが指定のライブラリにもデフォルトのライブラリにもないとき、COBCPY がフォルダーを加えます。修飾されたコピーファイル名には作用しません。フォルダーは順に探し、その中の `.` はカレント フォルダーです。コピーブック パスと COPYPATH には触れていません。COPYPATH についての KB KM000037005 はログインが必要で、読めていません。
- COPYPATH（HRCDRHCDIRCQ、`reference/` のすべての版）：2.1 から 2.3 Update 1 は Visual Studio の .NET 用で、UNIX と Windows のアンマネージ コードでは「無効」。2.3 Update 2 から：コマンド ライン用で、指定すると COBCPY を検索しません。セミコロン区切り、「$SET: なし」、パラメーターに環境変数は不可（ただし既定値は COPYPATH($COBCPY) と書かれています）。NOCOPYPATH と空のフォルダーが何をするかを書いたページはありません。
- COPYSEARCH（2.3 と 11.0 の GUID-FBE3DF53）："MF" はソースのフォルダーと COBCPY、"RM" はカレント フォルダー、"RM-EXPANDED" は RM と同じで、次に COBCPY。
- 探したが、それ以上はなし：`reference/` の Visual COBOL 10.0 から 12.0 の英語のページ（COBCPY に触れるのは CP と OpenESQL のページだけ）。
- 保存：取得した 28 版すべての HHBUCHCOMP0D を、`reference/micro-focus/` の各版のフォルダーに（T0419 の README の行）。

<a id="mf-copy-names-with-folders"></a>

## Micro Focus：COBCPY と、名前にフォルダーを含むコピーブック

**Object COBOL 4.1 からは名前の中のフォルダーだけを探し、それより前は COBCPY も探します。** 結論：[sources.md](../dialects/compatibility/sources.md#cobcpy-と-copypath)。

- そのフォルダーだけ：
  - Object COBOL 4.1、Server Express 1.0、2.0、2.0.11 SP1、2.2 SP1、5.0（英語、Wayback Machine）と 4.0 SP2 の `cycomp.htm`："If the Compiler encounters a qualified COPY filename, then it only looks for the file in the directory specified in the COPY filename"。COBCPY は "qualified COPY filenames" には無効です。
  - Server Express 4.0 SP2 の `utedit.htm`（Editor）と FAQ SX03005 も同じです。
  - 2.1 から 11.0 の HHBUCHCOMP0D（日本語）。
- COBCPY も：HP MPE/iX 5.0 の COBOL for UNIX、`system-reference-1-45.htm` の "Copy Path-name"。ファイルが "library-name, library-name-literal or a path-name incorporated in the file-name" にない場合です。その表 9-1 に両方を含む例はありません。
- 反するもの：各 `cycomp.htm` の例の表（9-1 または 6-1）の 1 行。COBCPY が `dir1` の `COPY "dir/f1"` に、`dir1/f1`、`dir1/f1.cbl`、`dir1/f1.cpy` を挙げています。どちらの規則からもこの名前にはならない（COBCPY の下なら `dir1/dir/f1`）ため、同じ章の 2 つの規則に対する誤植とみなします。
- 書かれていないこと：2.1 より前で、Cobaltite のコピーブックのパスと COBCPY のどちらが先か。
- ほかの検索では何も見つかりませんでした：`reference/` の Net Express 3.0 から 5.1、Server Express 4.0 と 4.0 SP1（COBCPY が出てくるのは CP と SQL の章だけ）、Wayback Machine の `sx40`、`sx51`、`ocu4120` の `cycomp.htm`（404）。

<a id="mf-copy-words-upper-case"></a>

## Micro Focus：引用符のない COPY の名前の大文字と小文字

**NOFOLDCOPYNAME（既定）では、語は大文字に変換し、リテラルは書かれたとおりに使います。** 結論：[sources.md](../dialects/compatibility/sources.md) の「FOLD-COPY-NAME」。

- `reference/micro-focus/` の COPY 文：
  - "always converted to upper case"：HP MPE/iX 5.0 の COBOL for UNIX、Object COBOL 4.1、Net Express 3.0 から 5.1、Server Express 1.0 から 5.1、Mainframe Express 2.5 と 3.0、Studio Enterprise Edition 6.0、英語版の Enterprise Developer 2.1 と Visual COBOL 7.0、日本語版の 2.1 から 11.0（Enterprise Developer 2.1 から 11.0、Visual COBOL 2.3 Update 2 から 11.0：「常に大文字に変換される」）。
  - "If NOFOLDCOPYNAME is set, ... converted to upper case"：英語版の Visual COBOL 11.0 と 12.0（`TpnkpPCPA~mDtzhrYBCfDQ`、`EQdIwdp45SJqz9zXHCnhnw`）。
- UNIX のガイドも一致します："text-name is always mapped to upper case"（HP MPE/iX 5.0 の System Reference 第 1 巻の Operation）。原文名を大文字に変換して引用符で囲むと外部ファイル名定数に相当します（Server Express 4.0 SP2 の `cycomp.htm` の 6.6。小文字のリテラルを勧めています）。
- FOLD-COPY-NAME のページは、Visual COBOL 9.0 から（英語版）、指令がない場合も書いています（ページは [README.md](README.md) の、足りないマニュアルの検索を参照）。8.0（hrcdrhcdir3g）までは、指令が何を変換するか（語とリテラル）だけです。
- 反するのは、同じ 2 つのガイドの検索順序の例（表 9-1 と 6-1）だけです。そこでは `COPY f1` が `f1.cbl` を探します。ファイルを仮の名前で示した例で、規則は述べていません。
- ほかの検索では何も見つかりませんでした：Bing と Yahoo! JAPAN で、英語、日本語、中国語で FOLDCOPYNAME と UNIX の引用符のない名前を検索（DuckDuckGo は CAPTCHA を求めました）。

<a id="mf-floating-items"></a>

## Micro Focus：算術と比較での COMP-1 と COMP-2（T0413、2026-12-25）

COMP-1 や COMP-2 の項目がどの桁で `ARITHMETIC"MF"` の 40 桁のレジスタに入るのか、結果がどのように項目へ格納し直されるのかを書いたページはない。これは登録済みの点 `UAR001`（[unspecified-behaviour.md](../unspecified-behaviour.md)）であり、既定では拒否する。`unguaranteed` ではページが示すレジスタを使い、項目は正確な 2 進の値で入り、浮動小数点の受取り側は最も近い数に丸める。

- **ページに書かれていること：**
  - HRLHLPDF603S005（Intermediate Results、ED 2.1。ED 2.3 Update 2 の HRLHLPDF603 も同じ文）：`ARITHMETIC"MF"` では各中間結果を「十進 40 桁の浮動小数点レジスタ」に評価する。「浮動小数点の結果は、その性質上不定であり、プラットフォームにより多少異なる」。OSVS と VSC2 の制限の中で、式が「浮動小数点の作用対象、または浮動小数点で評価させる演算を含む」場合は中間結果の切り捨てがすべて止まる、と書いている。
  - HRLHLHCLANU941（ED 2.1）：システムにあれば、COMP-1 と COMP-2 は IEEE 754 の Single と Double Format で、精度は十進 7 桁と 16 桁。
  - HRLHLHPDF60S（ED 2.1）と HRLHLHDPF60R（ED 2.3 Update 2）：浮動小数点の算術演算では ROUNDED 指定は注記にすぎず、浮動小数点数の演算結果はつねに四捨五入される。
  - HRCDRHCDIR8R（FP-ROUNDING）：ISO2002 以外の方言では、送出し側項目が浮動小数点数なら受取り側が四捨五入される。既定の NOFP-ROUNDING では、ROUNDED のない固定小数点の受取り側は切り捨てられる。
  - HRCDRHCDIRBD（NATIVE-FLOATING-POINT）：すべての浮動小数点データ項目で IEEE。
  - HRLHLHCLANU038（ED 2.1）：引数の一つ以上が COMP-2 なら関数は COMP-2。
- **書かれていないこと：** 2 進の値の何桁がレジスタに入るのか（COMP-2 は数百桁の小数を持ちうる）、COMP-1 がいつ単精度に丸められるのか。
- **探したが答えがなかったもの：**
  - 浮動小数点に触れる ED 2.1（英語）の 76 ページと ED 2.3 Update 2（日本語）の 76 ページ：各文、組み込み関数、USAGE、VALUE、指令 COMP1、COMP2、ILEXPONENTIATION（マネージ COBOL）；
  - Net Express 3.0 から 5.1、Mainframe Express 2.5 と 3.0、Server Express 4.0 SP2 の lrpdf6。HRLHLPDF603S005 と同じ文である；
  - [semantic-rules.md](../execution/semantic-rules.md#micro-focus) に挙げた古いマニュアル。
- **`unguaranteed` の選択：** IEEE の算術ではなく 40 桁のレジスタ。ページが `ARITHMETIC"MF"` について述べるレジスタであるため。したがって COMP-2 の 0.1 に 3 を掛けると 18 桁で 0.299999999999999989 になり、IEEE の乗算なら 0.30000000000000004 になる。
- **別の読み方：** 浮動小数点の作用対象についての文は OSVS と VSC2 の制限の中にあるが、浮動小数点での評価がそれらの場合だけだとは書いていない。単独で読めば、「浮動小数点で評価させる演算」は `ARITHMETIC"MF"` でも成り立ちうる。そうなら IEEE の算術になる（上の例では 0.30000000000000004）。ページがどちらの読み方も許すことも、この点が既定で拒否される理由の一つである。
- **`unguaranteed` でも拒否するもの：** COMP-1 や COMP-2 を引数に持つ関数。これは COMP-2 であり（HRLHLHCLANU038）、レジスタはその形式を与えない。
- **テスト：** `floating_items_refused_by_default_uar001_hrlhlpdf603s005`、`floating_items_unguaranteed_uar001_hrlhlpdf603s005`、`floating_items_unguaranteed_limits_uar001_hrcdrhcdir8r_hrlhlhdpf60r_hrlhlhclanu038_hrcdrhcdir8c`（cobaltite-interp、`tests/micro_focus.rs`）、`run_refuses_floating_items_of_micro_focus_by_default_uar001_hrlhlpdf603s005`（cobaltite-cli、`tests/unspecified.rs`）、`tests/compile/floats-uar001-mf.cbl`（コンパイルしても run と同じ）、`floating_items_unguaranteed_uar001_hrlhlpdf603s005`（cobaltite-java、`tests/micro_focus.rs`）、`nearest_for_micro_focus_hrlhlhdpf60r`（cobaltite-runtime）。

<a id="mf-bwzstar-currency-2026-12-25"></a>

## Micro Focus：NOBWZSTAR と省略時の通貨記号（2026-12-25）

NOBWZSTAR は PICTURE に `*` がある項目の `BLANK WHEN ZERO` を拒否し、CURRENCY-SIGN がないときの通貨記号は `$` だけです（T0414、監査 T0409 から）。以前は NOBWZSTAR でこの句を黙って無視し、すべての方言で `\` と `¥` も通貨記号としていました。

- BWZSTAR 英語版："If NOBWZSTAR is specified, a BLANK WHEN ZERO clause associated with a PIC * field is rejected"、段階は構文チェック（Object COBOL 4.1、Server Express 1.0、2.0、2.0.11 SP1、2.2 SP1 の cyadir）。
- BWZSTAR 日本語版：「NOBWZSTARを指定すると、PIC*フィールドに関連するBLANK WHEN ZERO句は使用できない」、省略値 BWZSTAR、段階 構文チェック（Enterprise Developer 2.1 から 11.0、2.3 Update 1 と 2 を含む、Visual COBOL 2.3 Update 2 から 11.0 の HRCDRHCDIR1L）。
- Server Express 4.0 SP2、5.0、5.1 の日本語版 cyadir は「無効になります」。エラーか効果なしかを区別しない語なので、英語版の "rejected" と読みます。
- CURRENCY-SIGN：省略値 `CURRENCY-SIGN"36"`（すなわち "$"）、$SET 初期（Enterprise Developer 2.1 から 2.3 Update 2、Visual COBOL 2.3 Update 2 の HRCDRHCDIR2B）。
- ほかの方言は従来どおり `$`、`\`、`¥` を取ります（2026-12-12 の Fujitsu と Hitachi のサポートから）。このタスクではそれらのページを確認していません。

<a id="mf-browser-search-t0424"></a>

## Micro Focus：ブラウザによる再検索（T0424、2026-12-25）

最近の「見つからなかった」という記録のもとになった検索を、実際のブラウザでやり直しました。これまでの検索では見つからなかった資料が 4 つ見つかりました。AMC の公開 FAQ、AMC の互換性ホワイトペーパー、REUZE Developer 6.0d の指令の本、それに（Pro\*COBOL について）古いガイドです（[sql.md](sql.md#procobol-browser-search-t0424)）。NCHAR の変換表と、括弧と `STRING` の規則は今回も見つかりません。これまでの結論のうち 2 つが変わる可能性があり（下記）、PM が決めます。

- **方法**：Playwright 1.66.1、キャッシュ済みの Chromium 1255、ヘッドレス。英語、日本語、中国語で 46 の検索語、`site:`（amc.rocketsoftware.co.jp、docs.rocketsoftware.com、community.rocketsoftware.com、docs.oracle.com）の有無も変えています。スクリプト、検索語、結果：`reference/micro-focus/other-books/t0424/search/`。
- **検索エンジン**：Google、Brave、Mojeek は CAPTCHA を返しました。Bing は検索語と関係のない結果（日本の芸能人、Reddit）を返しました。DuckDuckGo（html 版）と、Google の索引を表示する Yahoo! JAPAN は 46 の検索語すべてに答えました。DuckDuckGo もその後、93 件目の検索で CAPTCHA を返しました。CAPTCHA を回避する手段は試していません。

**変わる可能性：2 バイト文字だけの引用符付き定数。** Cobaltite は 2.1 から 2.3 Update 2 の日本語版 HRLHLHEDBC01（s012、[national-dbcs.md](../dialects/compatibility/national-dbcs.md)）に従い、レベル 18 まではこの定数を `VALUE` の NCHAR 定数とし、3.0 からは拒否しています。より新しいベンダー文書は、古い扱いを Visual COBOL で修正された不具合としています。

- AMC ホワイトペーパー「Visual COBOL アプリケーション互換性ガイド」（2025-12-11 更新）、6.1「COBOL コンパイラの改善・改修により顕在化された主な事象」の 2：「2 バイト文字定数として扱うには「N」または「G」を引用符の前に指定する必要があります。しかし、あるバージョンまではこれらの記号を指定しなくとも引用符に囲まれる文字が全て 2 バイト文字であれば 2 バイト文字定数として扱われてしまう不具合があり、Visual COBOL で修正されました。」
- その例：`A-WK PIC X(08)` で `IF A-WK = "あいう"` は、Visual COBOL では真（定数を半角空白で埋める）、旧製品では偽（全角空白で埋める）。
- バージョン名も、`NCHAR` が指定されていたかも書かれていません。日本語のインストールは `cobol.dir` に `NCHAR"2"` を書きます（FAQ CB05002、下記）。
- これに従うなら、Visual COBOL（2.1 以降）からは引用符付き定数は英数字です。HRLHLHDBCS01S015 も 3.0 から同じことを述べています。NCHAR 定数としての扱いはレベル 15（Net Express、Server Express）までになります。

**変わる可能性：レベル 16 より前の DIALECT の一覧。** レベル 16 未満では `DIALECT"MF"` と `"ANS85"` を拒否しています。レベル 13 から 15 の指令の本が知られていなかったためです（T0401。[それらの一覧の検索](#mf-directives-13-15)）。その本が 1 つ見つかりました。

- Micro Focus REUZE Developer 6.0d（2009）、`microfocus.com/documentation/reuze/60d/`、今も公開されています。`rhcdir0w.htm` に 288 の指令があります。`rhcdir2p.htm`（DIALECT）の値は ANS85、BS2000、BS2000-OFFLOAD、COBOL370、DOSVS、ENTCOBOL、ISO2002、MF、MVS、OS390、OSVS、VSC21 から VSC24 で、一覧は `rhcdirb0.htm` から `rhcdirbc.htm` です。
- Enterprise Developer 2.1 にもある 12 の一覧（`HRCDRHCDIRB0` から `BC`、`B4` を除く）は、語がまったく同じです。DOSVS（`rhcdirb4.htm`）は REUZE にはあり、2.1 にはありません。
- この本のレベルははっきりしません。予約語の表は MF14 "Net Express 6.0 and Server Express 6.0" まで（`lhares01.htm`、収録済み）。`MF` のページ（`rhcdir4e.htm`）はレベル 1 から 12 だけを挙げ、省略値は `MF"12"` です。
- NCHAR のページ（`rhcdir4j.htm`）には、ほかの本と同じく x"2020" についての文しかありません。COPYPATH はありません。
- 保存先：`reference/micro-focus/reuze-developer-6.0d/t0424/`。

**COPY と COBCPY。** Server Express の FAQ に COBCPY の検索順序が書かれています。検索順序を担当する T0419 への連絡事項です。

- AMC FAQ SX03005「UNIX マシン上の COPY 句を探索する順序を教えてください」：COBCPY「は、単純な COPY ファイル名が、指定されたライブラリ、またはデフォルトのライブラリで検出されなかった場合、検索対象ディレクトリをコンパイラに追加指定します」。COBCPY「は、修飾された COPY ファイル名を指定した場合は作用しません」。`COBCPY=/usr/group/sharedcopy:.:/usr/mydir/mcpy` ならこの順に検索し、`.` はカレントディレクトリです。
- AMC FAQ NX03001 と NX03003（Net Express）：IDE とコンパイラは、プロジェクトにないコピーファイルを COBCPY で探します。
- Micro Focus KB KM000037005「COPYPATH directive is not detected correctly if multiple paths…」（DuckDuckGo で発見）：portal.microfocus.com は今はログインページに送ります。Wayback の 2025-02-10 の写しはスクリプトのページで、描画しても本文が出ません。
- ついでに見つけたもの：REUZE の RDFPATH のページ（`rhcdir5g.htm`）は、リポジトリファイルをソースのフォルダー（または RDFPATH）、次に COBCPY の順で探します。

**今回も見つからず、結論は変わらないもの。**

- NCHAR への `MOVE` の 1 バイトから 2 バイトへの表と、`NCHAR"1"` のそれ以外の規則（上の「Micro Focus NCHAR：MOVE の 1 バイトから 2 バイトへの表」）：13 の検索語（q1）。新しい資料はどれも表を持ちません。
  - AMC FAQ VC02020：「Visual COBOL のコンパイラ及びランタイムは様々な場面でマルチバイト文字に対して OS の機能で値チェック・変換を行っています」。
  - AMC FAQ CB05002 と VC02020：日本語のインストールは `$COBDIR/etc/cobol.dir` に `CURRENCY-SIGN"92" NCHAR"2"` を書きます。インストールが書く値で、指令の省略値ではありません。このファイルでコンパイルしたプログラムの通貨記号は HRCDRHCDIR2B の `$` ではなく `\` です（T0414）。
  - 上記ホワイトペーパーの、NCHAR と `INSPECT`、`STRING`、DBSPACE での `INITIALIZE` についての項目。
  - 第三者のページ（Qiita、intronational.com、canon-its.co.jp、okwave）は証拠になりません。
- 括弧で囲んだ英数字項目と、数字項目への `STRING INTO`（[README.md](README.md#mf-syntax-rule-violations-t0412)）：10 の検索語（q2）。引用済みのページ（HRLHLHPDFC07、HRERRHSERR1D、SE40 `emsynt.htm`）とほかのベンダーだけでした。ホワイトペーパーの修正済み不具合の一覧（6.1）と動作不定のケース（5 章）にも、どちらもありません。
- AMC FAQ：190 件すべてをキーワード（NCHAR、全角、PIC N、STRING、括弧、タブ、Pro\*COBOL、COBCPY、COPYPATH、DIALECT）で読みました。関係するのは上に挙げたものだけです。保存先：`reference/micro-focus/other-books/t0424/amc-faq/`。
- Studio Enterprise Edition 6.0 SP2 WS2 for Windows の 2016 年の Web ヘルプ（`microfocus.com/documentation/studio-enterprise-edition/studioee60sp2ws2/…/HRCDRHCDIRCQ.html`、COPYPATH、DuckDuckGo で発見）：microfocus.com は今は 444（opentext.com/404）を返します。Wayback Machine にあるのは `index.html`（2025-09-17）だけで、`toc.html`、`HRCDRHCDIRCQ`、`HRCDRHCDIR0W`、`HRCDRHCDIR4E`、`HRCDRHCDIR2P`、`HRLHLHARES01`、`HHBUCHCOMP0D` はどちらの URL エンコードでも 404 です。CDX は 503 でした。
- docs.rocketsoftware.com の `netexpress_ug_51wrappack1_html`：Net Express 5.1 WP1（レベル 12）で、そのページは収録済みです。

## Micro Focus：2.3、2.3 Update 1、2.3 Update 2 の図を一枚ずつ読む（T0433、2026-12-25）

2.3、2.3 Update 1、2.3 Update 2 の日本語の言語リファレンスの図をすべて仕様と照合し、これらの版を加えるべきファミリーはありませんでした。結論は [diagrams.md](../dialects/compatibility-notes/diagrams.md#micro-focus-diagrams) にあります。

- フォルダー：`reference/micro-focus/enterprise-developer-2.3-ja`、`enterprise-developer-2.3-u1-ja`、`enterprise-developer-2.3-u2-ja`、`visual-cobol-2.3-u2-ja` を、`enterprise-developer-3.0-ja` とそれ以降のフォルダーと照合。
- バイト列で：フォルダーの `HRLHLH*` と `GUID-*` のページが示す図を、すべての仕様の図（名前、`image:` 行、`#` 行が挙げる GIF）と比べました。ED23U2 と VC23U2 の構文図はすべて、2.3U2 を挙げる仕様とバイト列が同じか、下に挙げたものです。
- ページで：2.3U2 を挙げない 100 のファミリーのページは、ED23U2 と VC23U2 にないか（65）、3.0 と同じバイト列を示すか（20）、マネージドの式のページ GUID-CF8F85BD で、その七枚の図は 2.3 と同じです（17）。2.3U1 と 2.3 も同じで、ほかの違いは英語のページ GUID-FF194F09 だけです。
- 目で読んだもの：`atamso01.gif` から `atamso12.gif`（HRLHLHDMSO01）、`atadgi01.gif` から `atadgi03.gif`（HRLHLHDDGI01）、`lrpdf605.gif` と `lrpdf607.gif`（HRLHLHDPF608）、`lrpdf307.gif` と `lrpdf308.gif`（2.1 から 2.3U1 の HRLHLHPDF402）。どれも、それを持つ 2.x のフォルダーすべてで同じバイト列です。
- 構文でないもの：`lrclan02.gif`、`lrclan06.gif`、`lrclan07.gif`、`lrclan10.gif` から `lrclan12.gif`（挿絵。11.0 の画像は一覧で `not-syntax`）、`lrpdfc01.gif`（流れ図）、`lrfrnt01.gif`（表記法のページ）、`lhglos01.gif`（チェック マーク）、新機能のページの画面写真、2.3 のフォルダーにあるほかの本の JPEG と `HCOMTHESQL*` の図。
- ED23 と ED23U1 の英語のページ GUID-FF194F09 にある 4.0 の `PERFORM` の図：各フォルダーの `sources.tsv` に URL があります。ED23 は GUID-4FAFD785 だけを提供します。

<a id="mf-dialect-before-16"></a>

## Micro Focus：レベル 16 より前の DIALECT"MF" と "ANS85"（T0420、2026-12-25）

レベル 16 より下では、`DIALECT"MF"` と `DIALECT"ANS85"` は各製品のオンラインヘルプの一覧に従います。上の T0424 の「変わりうる点」の段落と[レベル 13 ～ 15 の一覧の検索](#mf-directives-13-15)への答えです。一覧：`directive-sets/MF.toml` の `[[list]]`。テスト：`micro_focus_dialects_before_16_rhcdirb7_rhcdirb0`（cobaltite-rules）と `dialect_mf_and_ans85_before_level_16_rhcdirb7_rhcdirb0`（cobaltite-interp）。

| レベルと製品 | 本 | 方言の働き |
| --- | --- | --- |
| 13 ～ 15、レベル 12 だけの指定、Net Express 5.1 | Server Express 5.1、5.1 WrapPack 2、Net Express 5.1 WrapPack 1、REUZE Developer 6.0d の rhcdirb7（MF）と rhcdirb0（ANS85） | Enterprise Developer 2.1 の一覧（HRCDRHCDIRB7、B0）と一字一句同じ |
| 12：Net Express 4.0、5.0、Server Express 4.0 SP1、4.0 SP2、5.0 | Server Express 4.0、4.0 SP2、5.0 と Net Express 5.0 の rhcdirb7、rhcdirb0 | 同じ一覧に `NOAMODE` があり、`COMP5-BYTE-ORDER"NATIVE"`（MF）と `DPC-IN-SUBSCRIPT`（ANS85）がない |
| 11：Server Express 2.0、2.2 | Server Express 2.0 と 2.2 SP1 の cyadir | MF は何も変えない（`NOAPOST` は一覧にもある `QUOTE` のこと。`MF"11"` は下記）、ANS85 は `CURRENT-DATE"MMDDYYYY"` のために拒否 |
| 11：Net Express 3.0、3.1 | ここにない | 拒否 |
| 10 以下 | Object COBOL 4.1 の cyadir に `DIALECT` がない | 拒否 |

根拠：

- レベル 12 のヘルプ（amc `SE40`、`SE40SP2`、`SE50`、`SE51`）：`rhcdir4e` はレベル 1 ～ 12 を挙げ、既定値は `MF"12"` です。`rhcdir2p` の既定値は `DIALECT"MF"` です。
- Server Express 5.1 で `COMP5-BYTE-ORDER`（`rhcdircd`、既定値 `NATIVE`）と `DPC-IN-SUBSCRIPT`（`rhcdircg`）が加わりました。5.1 の一覧にはあり、4.0 ～ 5.0 の一覧にはありません。
- レベル 13 ～ 15 には自分の本がありません。レベル 12（5.1）、レベル 16（2.1）、REUZE Developer 6.0d（予約語は MF14 まで）の一覧が同じなので、それを採ります。
- レベル 11 の cyadir（Server Express 2.0.11 SP1 と 2.2 SP1）：MF は 66 項目で、`MF"11"`、`NOAPOST`、`SEG`、`NOCOMP`、`TERMPAGE`、`NATIVE"ASCII"`、`SIGN"ASCII"` を含みます。ANS85 は 77 項目で、`CURRENT-DATE"MMDDYYYY"` と `NODBCSOSSI` を含みます。Server Express 2.0 は両方の一覧に `NOAMODE` が、ANS85 に `NESTCALL` があります。
- この一覧の `MF"11"` は、同じ本の `MF` のページと矛盾します。既定値は `MF"10"` で、`MF"11"` は Early Release の構文の予約語を加え、"It is not possible to set MF"11" unless EARLY-RELEASE has already been set" とありますが、一覧は `EARLY-RELEASE` を設定しません。コンパイラがどちらに従うかを述べたページはありません。ここではプログラムに違いは出ません：
  - 指令があってもなくても、Cobaltite はこれらの製品をレベル 11 の予約語で読みます。
  - `MF"11"` が設定する `DBCS"3"` と `DBSPACE` も一覧にあります。
- Server Express 4.0 SP2、5.0、5.1 の日本語の cyadir は 2.2 SP1 の表を繰り返しています。その `MF` のページはレベル 11 で終わり既定値は `MF"10"` で、同じ製品のレベル 12 のヘルプと矛盾するので従いません。
- Server Express 5.0 の英語のヘルプ（Wayback のコピー）と Net Express 5.0 WrapPack 3 の MF には `NOIBMCOMP5` もあります。amc の Server Express 5.0 のヘルプと `nx50` の Wayback のコピーにはありません。四つのページはどれも "Copyright (C) 2006" で、どの更新で加わったかは書かれていません。コードは amc のヘルプと `nx50` に従います。加わった時期を示すページがあれば変わりえます。
- レベル 12 のページの `PERFORM-TYPE`（`rhcdir53`）と `RECMODE`（`rhcdir5h`）：
  - `PERFORM-TYPE`：MF、RM、COB370、ENTCOBOL、OSVS、VSC2。
  - `RECMODE`：F、V、OSVS、VSC21、VSC22、COB370、ENTCOBOL、MVS、OS390、VSC23、VSC24。
  - レベル 11 までの cyadir（Object COBOL 4.1、Server Express 2.0、2.0.11 SP1、2.2 SP1）の RECMODE のページは、パラメータに F、V、OSVS を挙げ、Comments で VSC23 も説明しています。"Fixed or variable length depending on the file's record definitions. If all record definitions for the file are the same length, and are fixed length and/or the FD entry has a RECORD CONTAINS x CHARACTERS clause, the file is fixed length record format." `RECMODE"VSC23"` はそこで受け付けます。
  - その PERFORM-TYPE のページが説明するのは MF、OSVS、RM だけです。Server Express 2.0 と 2.2 SP1 の DIALECT の表は `PERFORM-TYPE"VSC2"` と `"COB370"` を設定しますが、それを説明するページはないので、単独で指定すると拒否します。
  - ほかの値はレベル 11 までは拒否します（テスト `recmode_cob370_up_to_2_3_hrcdrhcdir5h`、`perform_type_cob370_up_to_4_0_hrcdrhcdir53`）。
- 保存先：`reference/micro-focus/other-books/t0420/`（44 ページ）。

見つからなかった検索（2026-12-25）：

- Wayback の `rhcdirb7.htm`：`sx40sp2`、`nx40`、`sx51`、`nx51ws01` ～ `nx51ws04` は 404。`nx51`、`nx51ws05`、`sx51ws01`、`nx60`、`nx60sp1`、`sx60` はエラーかタイムアウト。CDX の前方一致検索は "Temporarily Offline" でした。
- Net Express 3.0、3.1 の指令の本、レベル 1 ～ 9 の指令の本は、ここにも上のミラーにもありません。
- amc の `support/manuals.asp`（2026-12-25 取得）：題名を見る限り、Net Express 3.0 J の 20 の PDF（`NE/books/<name>.pdf`）と 4.0 J の 16 の PDF（`NE40/books/bk??.pdf`）にコンパイラ指令の本はありません。推測した名前（`NE/books/Compiler_Directives.pdf`、`Compiler_Directives_Reference.pdf`、`Directives.pdf`、`cyadir.pdf`）は 404 でした。
- T0435 のブラウザ検索（[その記録](README.md#browser-search-t0435)：Yahoo! JAPAN で英語、日本語、中国語。Google と DuckDuckGo はキャプチャで止まり、Bing は無関係な結果。Wayback Machine、archive.org、docs.rocketsoftware.com）でも、レベル 2 ～ 9 の本は見つからず、Net Express 3.0 は言語リファレンスと Additional Topics だけでした。そのため Net Express 3.0、3.1 とレベル 1 ～ 9 は拒否のままです。
- レベル 12 ～ 15 の一覧そのものは、ブラウザを使わずミラーで直接見つかりました。

## Micro Focus：2.1、2.2、2.2 Update 1、2.2 Update 2 の図を一枚ずつ読む（T0434、2026-12-25）

2.1 から 2.2 Update 2 の日本語の言語リファレンスの図をすべて仕様と照合し、2.1 から 2.3 Update 2 のある版を挙げないファミリーのページをすべてサイトに問い合わせました。三つのファミリーが変わり、一つ増えました。結論は [diagrams.md](../dialects/compatibility-notes/diagrams.md#micro-focus-diagrams) にあります。

- フォルダー：`reference/micro-focus/enterprise-developer-2.1-ja`、`-2.2-ja`、`-2.2-u1-ja`、`-2.2-u2-ja` を `enterprise-developer-3.0-ja` 以降のフォルダーと、T0433 のスクリプト（バイト列ごと、ページごと）で照合。
- バイト列：これらのフォルダーのページが示す図は、すべてその版を挙げる仕様のバイト列を持つか、下に挙げるものです。
- ページごとの問い合わせ：その版を挙げないファミリーごとに、そのページを `https://www.amc.rocketsoftware.co.jp/manuals/<ED21|ED22|ED22U1|ED22U2|ED23|ED23U1>/html/<page>.html` と `<ED23U2|VC23U2|ED30>/Eclipse/` に問い合わせました。2.1 から 2.2 Update 2 は 224 ページ、2.3 から 2.3 Update 2 は 168 ページ。GUID-A20DC585（PERFORM の JVM のページ。2.2 から 2.3 Update 2、3.0、およびフォルダーにページはあったが図がなかった 2.1）、HRLHLHPDF60F（2.1 から 2.3 Update 2）、ED23 だけの GUID-C8E7DF38 と GUID-55B785D7（ATTACH、DETACH）を除き、すべて 404 でした。
- GUID-F6C97724-…-low.png：ED21、ED22、ED22U1、ED22U2、ED23U1、ED23U2/Eclipse、VC23U2/Eclipse、ED30/Eclipse は 4.0 と同じバイト列を返します。ED23 は `html` と `html2` で、VC23 は `html`、`html2`、`Eclipse` で 404 です。
- 足りなかった図の取得：ED21 から ED22U2 の `atarmf01.gif` から `atarmf08.gif`（HRLHLHDRMF01）と `HRLHLHDRMF03IMG-low.gif`（HRLHLHDRMF01U906）。四つとも同じバイト列です。ED22U2 の英語のページ GUID-FF194F09 の図。ファイルと URL は [reference/README.md](../../../reference/README.md) の T0434 の行にあります。
- 目で読んだもの：`HRLHLHPDF603IMG` と `HRLHLHPDF625IMG`（HRLHLHDPF602）、`atarmf01.gif` から `atarmf08.gif`、`HRLHLHDRMF03IMG`、ED22U2 の GUID-C3B69CFA と GUID-D82F2E72。各仕様の `#` 行に見たことを記しました。
- 構文でないもの：`a_left.gif` と `a_right.gif`（ナビゲーション、2.1 と 2.2）、ほかの本のページの図（DB2、OpenESQL Assistant、2.1 で追加された機能、SQL のオプション）、T0433 が挙げたもの。

## Micro Focus：Net Express 3.0 J の図を一枚ずつ読む（T0438、2026-12-25）

Net Express 3.0 J の言語リファレンス本文の構文図をすべて、3.0 の仕様と目で照合した。3.0 に名のある 589 ファミリのうち、303 は同じ構文、22 は別の構文を描き、264 は図がない。ファミリごとのページと注記の表は [mf-ne30-ja-reading.tsv](../../../crates/cobaltite-parser/tests/diagrams/mf-ne30-ja-reading.tsv)。テスト `diagrams_of_micro_focus_levels_11_and_12_by_the_readings` がこの表を読む（[レベル 11 と 12 の本](../dialects/compatibility-notes/diagrams.md#レベル-11-と-12-の本)）。

- 本：`reference/micro-focus/net-express-3.0-ja/Language_Reference.pdf`、678 ページ。図は上下逆に格納されたラスタで GIF の 5.549 倍の大きさ。反転・縮小して 3.0 の図に重ねるか、横に並べて比べた。
- 別の構文：多くは `@2.1-2.3` ファイルの構文、または仕様の `#` 行が挙げる古い日本語版の図（RECURSIVE なし、部分語の REPLACING なし、cd-name による修飾、古い USAGE、REPOSITORY、INITIALIZE、INVOKE、SET の図）。各行に違いを書いた。
- 図なし：GUID ファミリ 144（JVM、.NET、後の機能）と、報告書作成機能、XML、スレッド、関数定義、DBCS などのページ。本文に `FUNCTION-ID`、`XML PARSE`、`EXIT FUNCTION` はない。
- 3.0 のファミリがない図：部分参照（p.65）、`USAGE OBJECT REFERENCE`（p.519）、`>>EVALUATE`（p.537）、`>>REPOSITORY UPDATE`（p.539）、lrpdf607（p.271、HRLHLHPDF607IMG は 5.0 からしか挙げない）。
- 一対ずつは比べていない：付録 A（550 から 617 ページ、一般形式）。見た行は本文の繰り返し。

## Micro Focus：レベル 12 より前の USAGE NATIONAL

句 `USAGE NATIONAL` はレベル 12 から受け付ける。レベル 10 と 11 の本がこの用途を挙げるのは関数についてだけである。

- Object COBOL 4.1、Net Express 3.0 と 3.1、Server Express 1.0、2.0、2.0.11 SP1、2.2 SP1 の lrpdf7（組込み関数）："National functions have an implicit usage of NATIONAL"。`NATIONAL-OF` は引数の "Usage national representation" を返す。
- 同じ本の lrpdf3 と lrpdf4（データ部）：`USAGE` 句に `NATIONAL` はない。最初にあるのは Net Express 4.0 の lrpdf4 である。

<a id="mf-later-syntax-levels-11-12"></a>

## Micro Focus：レベル 11 と 12 での後の構文

レベル 11 と 12 のどの製品が最初にその形を持つかは、各製品の言語リファレンスで決める。どの本でも決まらないものは受け付けたままにする。

調べた範囲：Net Express 3.0、3.1、4.0、5.0、5.1 WrapPack 1 と Server Express 2.0、2.0.11 SP1、2.2、4.0 SP1、4.0 SP2、5.0、5.1 WrapPack 2 の言語リファレンスの本文と図。英語版と日本語版のうち `reference/micro-focus` にあるもの。

| 形 | 見つかったもの | 結果 |
| --- | --- | --- |
| `VALUE ... FROM` | `VALUE` の形式 4、lrpdf420、Net Express 4.0 から。Server Express 2.2 の lrpdf4 は形式 1 から 3 | レベル 12 から |
| `AS NESTED` またはプロトタイプを伴う `CALL` と、引数としての式 | lrpdf829、Net Express 4.0 から。レベル 11 の lrpdf8 は形式 1 だけ | レベル 12 から |
| `INVOKE` の `OMITTED` と式 | Net Express 4.0 J の lrpdf922（452 ページ）と Server Express 4.0 SP1 の lhpdf922。Net Express 3.0 J（521 ページ）と Server Express 2.0.11 SP1 の lrpdf922 にはない | レベル 12 から |
| `INHERITS` の後の複数のクラス | Net Express 4.0 の lrpdfx。Net Express 3.0 と 3.1 の lrpdfx と Server Express 2.2 の lrooxt01 はクラス一つ | レベル 12 から |
| 添字としての算術式 | Server Express 4.0 SP1 の lhclan24。Net Express 3.0、3.1、4.0 と Server Express 2.2 の lrclan24 にはない | Server Express 4.0 SP1 から |
| `XML PARSE` の `ENCODING`、`RETURNING NATIONAL`、`VALIDATING` | 図になく（lhpdfc48、GIF のあるレベル 12 の本ですべて同じバイト）、レベル 12 の本文にもない（lhpdfc0f）。`RETURNING NATIONAL` は Studio Enterprise Edition 6.0（レベル 14）の HRLHLHCLANU020 が最初。`ENCODING` と `VALIDATING` は、2.0 の "Upgrading to Visual COBOL"（5 ページ）が `MFLEVEL"16"` で加わった語に挙げる | `RETURNING NATIONAL` はレベル 14 から、ほかはレベル 16 から |
| レベル 78 の `SIZE OF`、数字の `LENGTH OF`、括弧、`EXCLUSIVE OR`、`NOT` | 図になく（lhpdf310、lhpdf416、Server Express 2.2 から Net Express 5.1 まで同じ）、本文にもない。"No parentheses can be used"（Object COBOL 4.1 の lrpdf4、Net Express 5.0 と 5.1 の lhpdf40r）とあり、2.1 から 4.0 の HRLHLHPDF40R も同じ。最初は 5.0 の HRLHLHPDF40R と GUID-B76959B4 | 5.0（レベル 20）から |
| レベル 78 での英数字定数の `LENGTH OF` | "The LENGTH OF special register may be followed by an alphanumeric literal when using the Micro Focus dialect" と "It can also be used to set the value of a level 78 item"。Object COBOL 4.1、Net Express 3.0 から 4.0、Server Express 1.0 から 4.0 の lrclan、Net Express 6.0 までの lhclan、2.1 から 2.2 Update 2 の HRLHLHCLANU020 | すべてのレベル |

Net Express 3.0 と 3.1、Server Express 2.0 と 2.2 の用語集（lrglos）には "A subclass inherits from one or more superclasses" とあるが、同じ本の `CLASS-ID` の構文では `INHERITS` の後のクラスは一つである。構文に従う。

レベル 78 の後の形は、例と変更の一覧でも探した。`reference/micro-focus` にある 2.1 から 4.0 の全ページ（Enterprise Developer と Visual COBOL、英語版と日本語版）と、10.0（Net Express から）と 12.0（Server Express から）の Cumulative Changes である。例の値は定数、`NEXT`、`START` のどれかで、これらの形を使うものはなく、一覧にあるのは 11.0 の指令 `LEVEL78-PREC` だけである。

決まらないもの：

- `PROCESSING PROCEDURE` のない `XML PARSE`：レベル 12 の図はどれもこの句を必須とし、後の図はそうでない。句がないときコンパイラがどうするかを書いた本文はない。
- レベル 12 で `AS` のない `CALL` の式：形式 1（lhpdf810）にはなく、形式 2（lhpdf829）にはある。`AS` のない呼出しを形式 2 とどう区別するかは本に書かれていない。
- Net Express 4.0 J の図になく、同じレベルの Server Express 4.0 SP1 の図にある形：`ACCEPT` と `DISPLAY` の `POSITION` のない `COLUMN`、`WAIT ... RETURNING` のポインタ、ポインタ演算の `SET ADDRESS OF`、行順ファイルの `RECORD DELIMITER`、`ACCEPT` の定数のない `PROMPT`、定数を伴う `METHOD-ID ... AS`。`POSITION` は Net Express 4.0 の lrpdf8 の本文にある。ほかのものについて、ないかどうかを本文は書いていない。

<a id="dbspace-level-88"></a>

## Micro Focus：後の $SET DBSPACE をまたぐレベル 88（T0403、2026-12-25）

DBCS 項目のレベル 88 の値が、その記述項の DBSPACE でコンパイルされるのか、それを使う文の DBSPACE でコンパイルされるのかを述べたページはありません。これは点 `UNC019` です：既定では拒否し、`unguaranteed` は文の DBCS 空白を使い、警告を出します。

- HHBUCHCOMP08（Enterprise Developer 2.3、Visual COBOL 8.0 と 11.0、同じ文）：最初以外の $SET の指令は、その $SET 以降のコンパイルで有効になります。レベル 88 の値がどこでコンパイルされるかは述べていません。
- DBSPACE：2.1 から 2.3 の HRCDRHCDIR2J（「$SET: 任意」）と Visual COBOL 5.0 のもの（amc、VC50/VS2019）、Object COBOL 4.1、Server Express 2.2 SP1 と 4.0 SP2 の cyadir（「$SET: Any」）：DBCS 表意定数としての SPACE は、DBSPACE ではシステムの DBCS 空白、NODBSPACE では x"2020" です。条件名については何もありません。
- 条件名：Enterprise Developer 2.3 と 11.0 日本語版の HRLHLHPDF60I（条件名条件）は比較条件の規則で比較します。HRLHLHPDF40R（VALUE 句、書き方 2）は条件名の性質を条件変数のものとします。どちらも値がいつコンパイルされるかは述べていません。
- DBCS：HRLHLHDBCS0X（VALUE 句 (DBCS)、10.0 と 11.0 の日本語版、2.1 の英語版）は定数の項類だけを定めます。Visual COBOL 2.3 日本語版の HRLHLHEDBC01 は、NCHAR の SPACE が DBSPACE の影響を受けるとしています。
- Web：DuckDuckGo の英語（`DBSPACE "level 88" "$SET" Micro Focus`、結果なし）と日本語（`DBSPACE 条件名 $SET Micro Focus COBOL`）：Server Express 4.0 と Visual COBOL 5.0 の HRCDRHCDIR2J、$SET の解説（intronational.com）で、この場合に触れたものはありません。Playwright（ヘッドレス Chromium、2026-12-25）で Bing を英語と日本語で 8 回検索しました（`DBSPACE "level 88" "$SET" Micro Focus COBOL`、`Micro Focus COBOL DBSPACE condition-name level 88`、`DBSPACE 条件名 $SET Micro Focus COBOL`、`DBSPACE NODBSPACE レベル88 SPACE 2バイト空白` など）：結果なし、または無関係な結果（Microsoft アカウント、「Micro」の Wikipedia、株価、旅行）だけで、COBOL に関するものはなく、開くものはありませんでした。Google：キャプチャが出たので使っていません。
- テスト：cobaltite-interp の micro_focus_dbcs.rs の `dbspace_later_set_level_88_hhbuchcomp08`。

## Micro Focus：Net Express 4.0 J 言語リファレンスの図を一枚ずつ読む（T0440、2026-12-25）

Net Express 4.0 J 言語リファレンスの本文の構文図をすべて 4.0 の仕様と照合しました。678 のファミリーのうち、同じに描かれたものが 334、違うものが 47、描かれていないものが 297 です。各行は [mf-ne40-ja-reading.tsv](../../../crates/cobaltite-parser/tests/diagrams/mf-ne40-ja-reading.tsv) にあります。テスト `diagrams_of_micro_focus_levels_11_and_12_by_the_readings` が読みます。

- 出典：`reference/micro-focus/net-express-4.0-ja/bklr.pdf`（741 ページ、2002 年）の 1 から 600 ページ。付録 A（601 から 656 ページ）は一般形式の繰り返しで、見たページは本文と一致します。
- 方法：図は高さ 1 ピクセルのラスターの帯です。帯をまとめて描画し、仕様と並べて目で読みました。抽出できるテキストは見出しとキーワード検索に使いました。いくつかの形式は組版された文字で、下線が見えません。
- ないもの：報告書作成機能、デバッグ、区分化、DBCS、XML 構文拡張、各方言（RM/COBOL、Microsoft、Data General、Siemens、ACUCOBOL-GT）の章がなく、マネージ（JVM、.NET）の構文もありません。INSPECT に TRAILING の形式はありません（形式 1 から 4 だけ、446 ページ）。付録 A の報告書作成機能とデバッグの形式には、図の代わりに壊れた画像のプレースホルダーがあります。
- 違い、たとえば：DISPLAY の形式 2 と 3 に POSITION がない。ACCEPT に DATE-AND-TIME、DAY-AND-TIME、POSITION がない。CHAIN に ON EXCEPTION と ON OVERFLOW がない。CALL と添字に算術式を書けない。SET のポインタ演算に ADDRESS OF がない。WAIT は一意名にだけ返す。XML PARSE に ENCODING、RETURNING NATIONAL、VALIDATING がない。OO の章のクラス定義（17.2、566 ページ）では CLASS-ID の後に AS、FINAL、USING がない。
- 仕様より早いもの：定義済み条件、>>IF 指令、>>EVALUATE TRUE は仕様どおりに描かれていますが、仕様は 5.0 からです。値をとる >>EVALUATE もあり、形が少し違います。手続きポインタの比較と定数式もありますが、形が違います。
- 図の誤記はすべて記録しました。綴りを誤ったキーワードは同じとします（ROLLBLACK。WRITE で FROM が FORM）。誤った作用対象や選択肢は違いとします（字類条件で ALPHABETIC-LOWER が二回。SEARCH ALL で condition-name-1 が condition-1。SET … ENTRY の後の literal-1 が integer-1）。
- ファミリーのない形式：DATE-TO-YYYYMMDD、DAY-TO-YYYYDDD、YEAR-TO-YYYY（組版された文字、343 から 372 ページ）と >>REPOSITORY UPDATE（588 ページ）。

## Micro Focus：Server Express 4.0 SP1 の構文図をバイトで比べる

Server Express 4.0 SP1（レベル 12）の英語の言語リファレンスは、最も古い仕様（2.1 ～ 4.0）の構文を描いています。449 枚の図のうち、399 枚が同じ、12 枚が違い、38 枚には仕様がありません。各行は [mf-sx40sp1-reading.tsv](../../../crates/cobaltite-parser/tests/diagrams/mf-sx40sp1-reading.tsv) にあります。この版を名指す仕様はないので（仕様の版は 2.1 から始まります）、テスト `diagrams_of_micro_focus_levels_11_and_12_by_the_readings` が読みます。

- 出典：`reference/micro-focus/server-express-4.0-sp1`（GIF 449 個）と `server-express-4.0-sp1-ja`（GIF 432 個）。
- 方法：308 枚は仕様のもとになった図とバイトが同じで、9 枚は黒い画素が同じです。仕様のある残りの 94 枚と、308 枚のうち英語の 2.1 だけにある 19 枚は、同じ本の日本語の図と並べて目で読みました。
- 構文の違い：SPECIAL-NAMES の `WITH PICTURE SYMBOL`（lhpdf204）。2.1 ～ 3.0 の仕様にはありません。ファイル記述の `THREAD-LOCAL`（lhpdf301）。行順ファイルの `SHARING` に `READ ONLY` がないこと（lhpdf207）。ただし本文（lhcpro、lhpdfa07）にはあります。`IS` のない `WHEN SET TO FALSE`（lhpdf309）。手続きポインターの比較（lhpdf607）。
- 枠だけの違い：lhpdf903 と lhpdfb10 は MF のほかに ISO2002 を付けています。
- .NET と JVM の書き方がないもの：lhpdf111、114、116、216、413。
- 仕様のないもの：アイコン、図、古い図 3 枚（lhpdf307、603、916）、.NET と JVM の書き方がない構文図 2 枚（lhpdfx04、x09）、そして次に述べるコンパイラ指令の図。

## Micro Focus：Object COBOL 4.1 の構文図をバイトで比べる

UNIX 版 Object COBOL 4.1（レベル 10）の言語リファレンスは、最も古い仕様の構文か、それより少ない構文を描いています。`reference/` にある 268 枚のうち、164 枚が同じ、18 枚が仕様より少なく、2 枚の違いは Server Express 4.0 SP1 と同じで、84 枚には仕様がありません。文法がレベル 10 で指摘する構文を描いた図は、クラスのほかにはありません。クラスはこの本でも専用の指令で有効にします。各行は [oc41-picture-reading.tsv](../../../tools/mf-manuals/oc41-picture-reading.tsv) にあります。

- 出典：`reference/micro-focus/object-cobol-4.1`。各章の図の多くは欠けています。構文の一覧（lrasyn）が同じ図を繰り返しますが、そこでも 92 枚が欠けているため、比べたのは本の一部です。
- 仕様より少ないもの：共有の句のない SELECT と OPEN。RETURNING のない手続き部の見出し。FILLER、VALUE、DEFAULT のない INITIALIZE。OMITTED と算術式のない INVOKE。算術式のない添え字。LEADING と TRAILING のない REPLACE。AS、FINAL、USING のない CLASS-ID。AS のない EXTERNAL。
- ここだけにあるもの：一意名を cd-name で修飾できます（lrasynbb）。
- クラス：`MF-OO` 指令は省略時にはオフです（cyadir）。文法がレベル 11 からクラスを受け付けることと合っています。
- コンパイラ指令：`lrcomp` に `>>IF` と `>>EVALUATE` はありません。

<a id="mf-conditional-compilation-before-5"></a>

## Micro Focus：Enterprise Developer 5.0 より前の本にある >>IF と >>EVALUATE

レベル 11 と 12 の古い本には `>>IF`、`>>ELSE`、`>>END-IF`、`>>EVALUATE`、`>>WHEN`、`>>END-EVALUATE`、`>>REPOSITORY UPDATE` があります。新しい本にはなく、Enterprise Developer 5.0 で再び現れます。Cobaltite はこれらの本に従います。厳格モードはレベル 11 と 12 でこれらの指令を受け付け、20 より低いほかのレベルと、Net Express 5.0、Server Express 5.0（`MF:NE-5.0`、`MF:SX-5.0`）では指摘します。`MF:NE-5.1` は `MF:LEVEL-12` と同じ版なので、その本にはありませんが受け付けます。

- あるもの：Net Express 3.0、3.1、4.0、Server Express 1.0、2.0、2.0.11 SP1、2.2、2.2 SP1、4.0、日本語の 4.0 SP1 と 4.0 SP2、Mainframe Express 2.5 SP1 と 3.0 の `lrcomp`。英語の Server Express 4.0 SP1 の lhcomp04、lhcomp09、lhcomp0b。Net Express 4.0 J 言語リファレンスの 583 ～ 588 ページ。"The IF directive provides for 1 or 2-way conditional compilation"（Net Express 3.0）。
- ないもの：Object COBOL 4.1、4.1.20、4.1.40 の `lrcomp`。`reference/` にある Server Express 4.0 SP2 の英語のページ。Net Express 5.0 と 5.1、Server Express 5.0 と 5.1、REUZE Developer 6.0d。Enterprise Developer 2.1 ～ 4.0。
- `>>DEFINE`：これらのどの本にもありません。本文にあるのは "constants that are equated to a fixed-point numeric literal" だけです（lhcomp06）。
- Cumulative Changes 12.0 の 57 ページは、条件付き翻訳を 5.0 の新機能として挙げています。

## Micro Focus：点のない指令の拒否を読み直す（T0496、2026-12-25）

8 つの指令のうち 7 つは拒否に要るところをページが述べておらず、点 `UDI061` ～ `UDI068` になりました。SYMBSTART は自身のページが定めているので受け付けます。読み直したのは `reference/` のマニュアルだけで、すべて通読しました。各ページがパラメーターを明記しており、空白は本文そのものにあるので、Web 検索は要りませんでした。

- PERFORM-TYPE"MVS"（`UDI061`）：Enterprise Developer 2.1 ～ 11.0 と Visual COBOL 2.3 Update 2 ～ 11.0 の HRCDRHCDIR53、Object COBOL 4.1 と Server Express 1.0 ～ 2.2 SP1 の cyadir、REUZE Developer 6.0d の rhcdir53、Mainframe Express 2.5 SP1 と 3.0 の lrpdfb：MVS はありません。`reference/micro-focus` の `PERFORM-TYPE"MVS"`（27 か所）はすべて DIALECT"MVS" が設定する指令のページ（HRCDRHCDIRB8、rhcdirb8）にあります。
- 数のない DBCS（`UDI062`）：各版の HRCDRHCDIR2I、Object COBOL 4.1 と Server Express 2.2 SP1 の cyadir：構文には DBCS 単独があり、パラメーターは "must be 1, 2 or 3" で、DBCS 単独の既定のレベルはありません。
- OOCTRL(-F) と (+G)（`UDI063`、`UDI064`）：Visual COBOL 11.0 の HRCDRHCDIR4U、Object COBOL 4.1 の lrooxt、Server Express 2.0 の cyadir（残りは [oo-micro-focus.md](../dialects/compatibility/oo-micro-focus.md#ooctrl) 参照）。
- DBSPACE"MIXED" の後の DBSPACE（`UDI065`）：11.0 の HRCDRHCDIR2J は MIXED をオフにする形として DBSPACE と NODBSPACE を挙げ、DBSPACE を設定する指令も挙げますが、そうした指令が MIXED をどうするかは述べていません。
- PREPROCESS(PREXML) のオプション（`UDI066`）：WARN と O(file) は例にあるだけです（BKDIDIXMLEIDBC、BKDIDIXMLES007、Server Express 4.0 SP2 の dixmle）。BKDIDIXMLOS002、HRLHLHXMLS16、Net Express 5.0 と Server Express 5.0 の lhxmls16、Server Express 4.0 SP2 の dixmls、gsxmlr、gsxmlt の `p(prexml) endp` はオプションなしです。
- NUMPROC（`UDI067`）：Enterprise Developer と Visual COBOL 5.0 ～ 11.0 の GUID-BF6AE898 はどの版も同じ文で、Visual COBOL 12.0 の英語のページ（99GnnfNtS7J6WGS6sbxJ5w）も同じです。3.0 と 4.0 には NUMPROC のページがありません。どれも無効なデータについて AS/400 と NEC ACOS との「部分的な互換性」とし、どの部分かは述べていません。
- SIGN-FIXUP（`UDI068`）：各版の HRCDRHCDIR98：NUMPROC(NOPFD) の「限定的なエミュレーション」で、「完全なエミュレーションは提供されません」とし、何をエミュレートするかの一覧はありません。
- SYMBSTART（受け付け）：各版の HRCDRHCDIR6W と Object COBOL 4.1 の cyadir はパラメーターを「使用する番号」とし、そこから位置を数えます。"1" と "0" は推奨（ANSI、旧製品）で、唯一の値ではありません。
- ALPHASTART（受け付け、T0507）：同じ書き方「使用する番号」が、各版の HRCDRHCDIR15、Object COBOL 4.1 と Server Express 4.0 SP2 の cyadir（日本語では「何番目からカウントするかを指定します」）、HP MPE/iX 5.0 版 COBOL for UNIX の system-reference-2-31 にあります。
  - HRLHLHPDF205（Enterprise Developer 2.1 の英語版、日本語のページ、HP MPE/iX 5.0 の language-reference-28）：指令の一覧は ALPHASTART を「ALPHABET 句で使用する有効な数値定数が 0 または 1 のどちらで始まるかを指定する」とし、SYMBSTART と同じ概要です。指令のページの 2 つの値を挙げたもので、ほかの値を拒否してはいません。パラメーターを定めるのは指令のページです。
  - 同じページ：「ALPHABET 句の数値定数の有効な最小値は、ALPHASTART コンパイラ指令の影響を受ける」。`CLASS` 句の番号の規則（「1 以上で、固有文字集合の最大文字数以下」）にはこの文がなく、HRCDRHCDIR15 も ALPHABET 句だけを述べています。したがって `CLASS` の番号は 1 から数えます。T0507 より前の Cobaltite はこれも ALPHASTART から数えていました。
- "window1" の AUTOCLOSE：Visual COBOL 11.0 の BKUIUIWNSYS004 によれば、`EXIT PROGRAM` がウィンドウ サブシステムを終え、次のウィンドウの文がそれを再び初期化して背景画面と内容を再表示します。書かれているので、これまでどおり Cobaltite の制限です（`UDI060` は廃止）。拒否の文だけを直しました。

<a id="mf-dialect-rm-bs2000"></a>

## Micro Focus：DIALECT"RM" と DIALECT"BS2000"（T0592、2026-12-26）

どちらの方言も指令の一覧として完全に定義され、そのページは変わる動作の大部分を説明しています。BS2000 は、その一覧に Cobaltite が拒否する指令があるために拒否し、さらに他の方言と共通の三つの拒否（`NOANS85`、`ISO2002`、`FLAG"BS2000"` と `FLAGAS"S"`）と、ここにあるどのマニュアルも説明しない BS2000 の実行時アドオンに依存します。RM の一覧は 2.3 Update 2 以降、`FILETYPE"21"` を含めて受け付けます。`DIALECT"RM"` のあるプログラムは実行しません。この方言が一覧のほかに変える動作をここで全部は実装していないためです（sjz1742952238557）。`FILETYPE"21"` では、索引ファイルを開くことと `FILE STATUS` を使うことを拒否します（[RM/COBOL ファイルの形式](README.md#rm-cobol-file-formats)）。

- DIALECT"RM" は Enterprise Developer と Visual COBOL の 2.3 Update 1 以降にだけあり、それより前にはありません。Server Express と Net Express にもありません。それらの DIALECT の一覧に RM はありません。
- DIALECT"BS2000" と "BS2000-OFFLOAD" は DIALECT のあるすべての製品にあります。Server Express 2.0（レベル 11）から Enterprise Developer と Visual COBOL 12.0 までです。

### 各方言が設定する指令（版ごと）

| 製品と版 | DIALECT"RM" | DIALECT"BS2000" / "BS2000-OFFLOAD" |
| --- | --- | --- |
| Object COBOL 4.1 以前（レベル 10 以下） | DIALECT なし | DIALECT なし |
| Server Express 2.0、2.0.11 SP1、2.2 SP1（レベル 11） | 値にない（cyadir の一覧は ANS85、BS2000、BS2000-OFFLOAD、COBOL370、DOSVS、ISO2000、MF、OSVS、SAA1、SAA2、VSC21-24） | cyadir では両者で一列：`ISO2000`、`CURRENT-DATE"MMDDYYYY"`、`INTLEVEL"4"`、`INFORETURN"U"`、`FLAGCD"w"`。BS2000 は `BS2000`、`CHARSET"EBCDIC"`、`SWITCH-TYPE"3"`、OFFLOAD は `BS2000-OFFLOAD`、`CHARSET(ASCII)`、`SWITCH-TYPE"2"` |
| Server Express 4.0 SP2、5.0（日本語の cyadir） | 値にない | レベル 11 と同じ列 |
| Server Express 4.0 から 5.1、Net Express 5.1 WP1、REUZE Developer 6.0d（レベル 12 から 15） | 値にない（REUZE 6.0d の rhcdir2p） | rhcdirb1 と rhcdirb2 |
| Enterprise Developer 2.1 から 2.3（16 から 18） | 値にない（HRCDRHCDIR2P に RM なし） | HRCDRHCDIRB1、B2：11.0 の一覧に `ALIGN"8"`、`COMP5-BYTE-ORDER"NATIVE"`、`NOEXTINDEX`、`FLAGCD"W"`、`INFORETURN"U"`、`INTLEVEL"4"`、`NOOLDSTRSUB` を加え、`ALIGN"8 OPT"`、`NOFASTINIT`、`FCDCAT`、`INFORETURN"0"`、`RTNCODE-TYPE"COMP5"` を除いたもの |
| ED と VC 2.3 Update 1、2.3 Update 2（18） | GUID-FFB75D4D：26 指令、`ALIGN"4"`、`NOFASTINIT` なし | 2.1 から 2.3 と同じ |
| ED と VC 3.0 | GUID-FFB75D4D：27 指令、`ALIGN"4 FIXED"`、`NOFASTINIT` | 11.0 に `NOEXTINDEX`、`INFORETURN"U"`、`INTLEVEL"4"`、`NOOLDSTRSUB` を加え、`INFORETURN"0"`、`RTNCODE-TYPE"COMP5"` を除いたもの |
| ED と VC 4.0、5.0 | 3.0 と同じ、加えて注記「ネイティブ COBOL プログラムだけに使用」 | 11.0 に `NOEXTINDEX`、`INFORETURN"U"`、`NOOLDSTRSUB` を加え、`INFORETURN"0"` を除いたもの |
| ED と VC 6.0 から 11.0 | 4.0 と同じ | 11.0 の HRCDRHCDIRB1、B2（ED には `FCDCAT` もある。Visual COBOL 6.0 の Readme に修正 #26440「TRUNC、BS2000-OFFLOAD および INFORETURN 指令の誤った記載」の訂正） |
| ED 12.0（英語） | byc1742952256386：11.0 と同じ | oby1742953110336、ufl1742953110410：11.0 を Rocket の名前にしたもの（`ARITHMETIC"ROCKET"`、`PERFORM-TYPE"ROCKET"`、`NOLANGLEVEL`、`NOALTCOMMENT`） |

3.0 から 12.0 の RM の一覧：`ALIGN"4 FIXED"`、`ASSIGN-PRINTER""`、`COMP"UNPACKED"`、`COMP1"BINARY"`、`COMP2"DECIMAL"`、`COMP-5"1"`、`COMP-6"3"`、`COPYSEARCH"RM"`、`COPYEXT",cbl,CBL"`、`DEFAULTCALLS"1024"`、`DISPLAY"CRT"`、`NOFASTINIT`、`FILETYPE"21"`、`FILESHARE`、`IBMCOMP`、`IDXFORMAT"21"`、`NOOLDINDEX`、`NOOPTIONAL-FILE`、`PARAMCOUNTCHECK`、`PERFORM-TYPE"RM"`、`RECMODE"RMCOBOL"`、`RETRYLOCK`、`RM"ANSI"`、`SEQUENTIAL"RECORD"`、`SIGN"TRAILING"`、`SIGN"EBCDIC"`、`NOTRUNC`。2.1 から 11.0 の BS2000 の一覧はすでに `options.rs` の `MF_DIALECTS` と `DIALECT_DELTAS` にあります（T0401）。レベル 11 から 15 の一覧は使っていません。そこではこの方言はいずれにせよ拒否されるためです。

### DIALECT"RM" が変えるもの

GUID-FFB75D4D（12.0 では byc1742952256386）の説明は、一覧のほかに四つのことを述べています。

- 方言が設定する `RM"ANSI"` は、直接指定した `RM"ANSI"` が設定する追加の指令を設定しません（HRCDRHCDIR5R）。
- すべてのファイルで `LOCK MODE IS AUTOMATIC`。
- 「内部フラグ」により、CALL の GIVING または RETURNING の項目を任意の型にできます。ページ「DIALECT"RM" を使用しない RM/COBOL プログラムのコンパイル」（Visual COBOL 4.0 以降の GUID-DE0AF376、12.0 の sjz1742952238557）はこれを呼び出し規則 1024 に結び付けています：「The RM/COBOL feature of any type for RETURNING/GIVING arguments is not supported except when the 1024 call-convention is specified」。`CALL "SYSTEM"` もそれがあるときだけ RM 互換です。呼び出し規則のビット 10 は「The first parameter is always the RETURNING item for the CALL」です（Visual COBOL 11.0 の HHMXCHMIXL19、12.0 の rmz1742952253454）。DIALECT"RM" は `DEFAULTCALLS"1024"` を設定します（HRCDRHCDIR2M）。
- 「IBMCOMP の場合、RM/COBOL と同じ方法でバイナリ項目について語記憶モードにするフラグのサブセットのみが設定されます。」そのフラグは挙げられていません。sjz1742952238557 は単独の IBMCOMP の違いを述べています：「will also cause length specifiers in data description entries to increase to the word size」、「which is different from RM/COBOL behavior」。RM/COBOL User's Guide 12（315 ページ、BINARY-ALLOCATION）は RM の割り当てを「two, four, eight, or sixteen bytes」としています。DIALECT"RM" がないと「The SYNCHRONIZED clause follows Enterprise Developer specifications instead of RM/COBOL specifications」（sjz）。RM の規則は RM/COBOL Language Reference 12 の 139 ページにあります。偶数バイト境界で、暗黙の FILLER が 1 バイト入ります。T0596 で RM/COBOL の記憶形式として実装しました（[調査記録](README.md#mf-dialect-rm-storage-t0596)）。

構文の章「RM/COBOL 構文サポート」（HRLHLHDRMF01、zwz1742952253654）は RM/COBOL バージョン 12 を対象とし、残りは RM/COBOL Language Reference Manual に任せています。各ページが DIALECT"RM" で示すもの：

- 環境部：`ASSIGN` の INPUT、OUTPUT、INPUT-OUTPUT、PRINT、RANDOM は注記（U903）。`ORGANIZATION`（U904）。SELECT の `CODE-SET`、FD のものと一致が必要（GUID-B364669E）。ORGANIZATION と両立するときの `RECORD DELIMITER` LINE-SEQUENTIAL または BINARY-SEQUENTIAL（GUID-C343BC7C）。
- データ部：`NUMERIC SIGN` を想定（U908）。任意のレベルの `USAGE` とバイナリ割り当てオーバーライド `BINARY(n)`、n は 1 から 16（U909）。UPDATE、CONVERT、NO CONVERT のある `CONTROL`（GUID-728852C4）。
- 手続き部：添字の境界を検査しない（U913）。指標データ項目は 4 バイト、`RM` では 2 バイト（U914）。RM の ACCEPT と DISPLAY の書き方、UPON のない DISPLAY は ADIS で処理（U915、U916）。数字項目への英数字の値の転記、右詰めで左に空白（U917）。順編成ファイルの OPEN と CLOSE の NO REWIND（U918）。PERFORM-TYPE"RM"（U919）。データ名と同じ手続き名（U920）。行順編成ファイルの同じ長さでの REWRITE（U921）。整数付きの `STOP RUN`（U922）。FILETYPE"21" での RM/COBOL ファイル状態コード（U923、BKCGCGRMSCS003）。ロックされたレコードは、該当する宣言節がなければ読み直し（U924、`RM` で）。CALL のパラメーターとしての定数（U911）。

sjz1742952238557 は DIALECT"RM" が必要な動作を約 45 項目挙げています。上記のほかに：装置型 SORT-WORK、CARD-PUNCH、CARD-READER、CASSETTE、DISC、および PRINTER1 をプリンターとして扱うこと。ASSIGN"EXTERNAL" での ASSIGN DYNAMIC の想定。キー名をファイル名で暗黙に修飾。空の集団は警告だけ（COBCH0217、COBCH0256）。前方参照されるデータ名の暗黙の定義（CRT STATUS、CURSOR、FILE STATUS）。画面記述項での単独の ERASE。ACCEPT ... ON EXCEPTION の CRT STATUS を RM の値に変換。ポップアップ ウィンドウ。ACCEPT の UNIT と ECHO。呼び出し規則 1024 での手続き部見出しの数字でない RETURNING。USE 手続きとファイル状態があるときだけ OPEN が再試行ロックを設定すること。

### DIALECT"BS2000" が変えるもの

指令 `BS2000`（HRCDRHCDIR1K、gcq1742953109880）は、Siemens BS2000 COBOL の予約語を予約し「特定の機能の動作を変更」するとしか述べていません。章「Siemens BS2000 COBOL 構文のサポート」（HRLHLHDSNI01、hzi1742953078610）は、DIALECT"BS2000" または "BS2000-OFFLOAD" で使える構文を挙げています。その一部は標準と同じ構文ですが、この方言では「動作が異なる」と述べ、詳細は COBOL85 (BS2000) COBOL Compiler Reference Manual に任せています。各ページ（VC 11.0）：

- 概念：注記行はどこにでも書ける（U903）。レベル 01 は A 領域でも B 領域でもよい（U904）。特殊レジスタ（U905）。文字定数は 180 文字まで（U906）。添え字は算術式でよく、指標の値は表の外でも -2\*\*31 から 2\*\*31-1 の範囲ならよい（U012、U960）。BINARY は PICTURE で検査して切り捨て、COMP と COMP-5 はしない。桁数により 2、4、8 バイト（U910）。
- 見出し部と環境部：`ID DIVISION`、段落は任意の順序（U915、U916）。オブジェクト関係の段落、AS、USING、IMPLEMENTS、PROPERTY は不可（U917 から U921、U925）。特殊名段落の作成者語 COMPILER-INFO、CONSOLE、CPU-TIME、DATE-ISO4、`JV_jobvariable-name`、PRINTER、PRINTER01 から PRINTER99（PRINTER-1 として）、PROCESS-INFO、SYSIPT と SYSOPT（注記として）、TERMINAL、TERMINAL-INFO、TSW-0 から 31、USW-0 から 31（U923）。FILE STATUS の 2 番目のデータ名は注記（U924）。S のない RECORDING MODE、LABEL RECORDS のデータ名（U927、U928）。
- データ部：メソッド内の作業場所節（U929）。`IS DYNAMIC` は注記（U930）。OCCURS DEPENDING の下限の省略（U931）。外部浮動小数点（U932）。REDEFINES の修飾（U933）。集団項目と指標項目の SYNC（U934）。COMP-1、COMP-2、COMP-3、OBJECT REFERENCE（U935）。表の VALUE 書き方 4（U936、文法にはすでにある）。
- 手続き部：COMP-3 の字類条件（U938）。関数 ADDR、BYTE-LENGTH、DATE-TO-YYYYMMDD、DAY-TO-YYYYDDD、YEAR-TO-YYYY（U939、U940）。作成者語を使う ACCEPT と DISPLAY（U941、U946）。CALL USING の 88 以外の任意のレベル、BY VALUE、BY CONTENT の定数（U942）。EXIT [TO TEST OF] PERFORM（U949）。集団項目への INSPECT（U951）。MERGE と SORT の KEY-YY（U953、U963）。複数の受け取り側への MOVE CORRESPONDING（U954）。行順編成ファイルの OPEN は INPUT と OUTPUT だけ（U955）。READ でファイル名直後の NO LOCK、AT END のある READ は READ NEXT として扱う（U957）。START ... NO LOCK は注記（U965）。行順編成ファイルへの REWRITE は不可（U958）。SEARCH ALL のキーは左右どちらでもよい（U959）。SET ... TO FALSE、オブジェクト参照の SET（U960）。表の SORT、USING で別の表（U962）。最後の DELIMITED を省略した STRING（U966）。宣言手続きから非宣言手続きへの PERFORM（U967）。1 文字の項目を指定した WRITE ADVANCING は注記（U969）。COPY SUPPRESS と入れ子の COPY（U971）。

この章の版による違い：

- Server Express 4.0 SP1 と SP2、Net Express 5.0 と 5.1 WP1、Mainframe Express 3.0（`lhdsni01`）、Enterprise Developer 2.1 から 3.0：RETURN-CODE は `PIC S9(8) COMP-5 SYNC`。特殊レジスタについてはそれだけです。
- Enterprise Developer 4.0 から（HRLHLHDSNI01U905）：DIALECT"BS2000" では特殊レジスタ BYTE-LENGTH もあり、LENGTH OF はバイト数ではなく文字数を返します。Fujitsu の COBOL85 V2.3 のマニュアル（1998）に BYTE-LENGTH はありません。
- 3.0 から：翻訳指示文のページ（U970）。
- 12.0 で BASED 句が加わりました（fhc1742953080646）：「a simple template to which no storage space is allocated」。連絡節のレベル 01 または 77 だけに指定でき、設定するまで開始アドレスは NULL です。
- `JV_jobvariable-name`、TSW-n、USW-n は「必要な実行時サポートを提供する BS/2000 アドオンが存在する場合にのみ機能する」（U923、U941、U946）。DIALECT"BS2000" が設定する SWITCH-TYPE"3" はこれらのスイッチのためのものです（HRCDRHCDIR6V）。DIALECT"BS2000-OFFLOAD" は代わりに SWITCH-TYPE"2" と CHARSET"ASCII" を設定します。

### 現在それぞれを拒否させているもの

以下は `options.rs`（`directives/MF.toml` の `dialect-rm-came-with-2.3-u1`、`micro_focus_dialects_and_what_keeps_them_refused`、`micro_focus_dialect_rm_by_version`。T0594）から読んだものです。

| 方言 | 拒否の理由 | マニュアルで解決できるか |
| --- | --- | --- |
| RM | 2.3 Update 1 より前、および Server Express と Net Express：`dialect-rm-came-with-2.3-u1`。そこでは DIALECT の値ではないため（HRCDRHCDIR2P。GUID-FFB75D4D は 2.3 Update 1 で現れた） | 解決済み：拒否はマニュアルに従う |
| RM | 一覧は 2.3 Update 2 以降に受け付けます（`FILETYPE"21"` を含む。2.3 Update 1 ではその一覧の `COMP"UNPACKED"` を拒否）。ただし、この方言のあるプログラムは実行の前に拒否します：sjz1742952238557 が一覧のほかに挙げる約 45 の動作のうち、IBMCOMP のサブセット、呼び出し規則 1024 による CALL のフラグ、各ファイルの `LOCK MODE` は実装済みで、残りは未実装です | 未実装のもの：sjz1742952238557 の約 45 の動作、たとえば数字だけの定数と符号なしの `USAGE DISPLAY` 数値項目の比較、RM の ACCEPT と DISPLAY の形式、画面文。バイナリの大きさと SYNC（sjz、RM/COBOL User's Guide 12 の 315 ページ、Language Reference 12 の 139 ページ） |
| RM | `ASSIGN-PRINTER""` | 決着済み（T0597）、実装済み（T0604）。[下の節](#mf-comp-unpacked-assign-printer)を参照：構文に `""` があり、説明は `ASSIGN-PRINTER()` が `select filename-1 assign to printer filename-1` と「同じ動作になる」、つまり内部ファイル名を出力ファイルとすると述べている（sej1742953123279）。説明は構文の `""` を `()` と書いている |
| RM | `COMP"UNPACKED"` | 解決済み（T0597）で、2.3 Update 2 以降で実装済み（T0603）：RM/COBOL 12 のバイトを使う。[下の節](#mf-comp-unpacked-assign-printer) を参照。UDI016 は、ほかの数字バイトや符号バイトを読む場合だけになった |
| RM | `DEFAULTCALLS"1024"` | 決着し、2.1 から実装済み（T0595）：ビット 10 が定義されている（[検索の記録](README.md#micro-focus-call-convention-1024-t0595-2026-12-26)）。ページが述べていない部分は UCA018 から UCA021 の点。ほかのビットは拒否 |
| RM | `FILETYPE"21"`：索引ファイルを開くこと、およびどの編成のファイルでも `FILE STATUS` を使うこと | 索引ファイルだけが RM の形式です：記録順ファイル、行順ファイル、相対ファイルはファイル ハンドラーの形式のままです（GUID-8F9ACEE9、GUID-D5474B13）。そのため形式 21 の索引ファイルの OPEN を拒否します。`FILETYPE"21"` では状態が RM/COBOL のものになるので（BKCGCGRMSCS003、uxs1742952241456）、レベルにかかわらず、また後にどの `IDXFORMAT` を指定しても、`FILE STATUS` を拒否します。RM のファイル形式を述べた Micro Focus のページはありません（[形式の記録](README.md#rm-cobol-file-formats)） |
| BS2000、BS2000-OFFLOAD | `BS2000`（章が残りを Siemens のマニュアルに任せている） | 上記の章のページと、`reference/fujitsu/` に入れた COBOL85 V2.3 のマニュアル |
| BS2000、BS2000-OFFLOAD | `NOANS85`（ANS'74 のファイル状態）、`ISO2002` | 不可：共通の拒否。それぞれの記録を参照 |
| BS2000、BS2000-OFFLOAD | `FLAG"BS2000"` と `FLAGAS"S"`（UDI003、BS2000 に欠けているもの） | COBOL85 V2.3 のマニュアルで可能かもしれない |
| BS2000 | `SWITCH-TYPE"3"`（BS2000 アドオンが必要） | 不可：アドオンは説明されていない |

### 保存したもの

- `reference/micro-focus/enterprise-developer-12.0-en/`：RM/COBOL 互換性、方言のページ、BS2000 の章の 27 ページ。
- `reference/micro-focus/visual-cobol-11.0-ja/`：7 ページ。HHMXCHMIXL19、GUID-DE0AF376、BKCGCGRMSCS002、BKCGCGRMDF、BKCGCGRMCI と呼び出し規則の 2 ページ。
- `reference/micro-focus/visual-cobol-5.0-ja/`、`visual-cobol-8.0-ja/`、`visual-cobol-11.0-ja/`：三つに共通する十の RM/COBOL ページ（GUID-8F9ACEE9 ほか九つ）と、11.0 にだけある BKCGCGRMSCS003、GUID-D5474B13、ファイル変換とデータ ファイル ユーティリティのページ、REBUILD ページ。`sources.tsv` にある；`reference/rm-cobol/rm-cobol-12.20-users-guide.pdf` と `rm-cobol-12.20-codebridge-users-guide.pdf`；`reference/acucobol/acucobol-gt-9.2.5/rm-cobol/`：extend 9.2.5 の RM/COBOL データ ファイルの変換に関するページ、`sources.tsv` にある。
- `reference/fujitsu/bs2000-cobol85-v2.3-reference-manual-1998-05.pdf` と `bs2000-cobol85-v2.3-user-guide-2014-07.pdf`：HRLHLHDSNI01 が名指すマニュアル。所有者から取得。

結果のなかった検索：[検索記録](README.md#mf-dialect-rm-bs2000-t0592)を参照。

<a id="mf-comp-unpacked-assign-printer"></a>

## Micro Focus：COMP"UNPACKED" のバイトと ASSIGN-PRINTER の空の値（T0597、2026-12-26）

`COMP"UNPACKED"` は RM/COBOL 12 が COMP に格納するものを格納します。1 バイトに 1 桁で値は 00h から 09h、符号付きの項目には末尾に符号バイトが付き、負は 0Dh、正は 0Ch です。符号なしの項目には符号バイトがありません。これは Enterprise Developer と Visual COBOL 2.3 Update 2 以降、つまり COMP のページにパラメーター `UNPACKED` が現れる版について言えることです。

- UDI016 の元になった矛盾：COMP のページ（zms1742952256573）は `UNPACKED` に `DISPLAY` と同じ言葉 "specifies display representation of the numeric value" を使っています。文字どおりに読めば表示用の数字、30h から 39h です。
- 00h から 09h は推論で、この緩い言い回しより優先します。根拠は 3 つのページです。RM/COBOL データ型のページはすべてのデータ型が RM/COBOL と同じように動作するとし、HRLHLHDRMF01 は RM/COBOL のバージョン 12 を挙げ、RM/COBOL User's Guide 12 の付録 C がバイトを示します。
- さらに 2 つの事実が裏付けます。COMP のページは "that is, one decimal digit per byte with a trailing sign byte" と続け、これは表示形式ではなく RM のレイアウトです。また Micro Focus の古い本は RM の COMP を `01 02 03` と示しています。
- 2.3 Update 2 より前は決まりません。Enterprise Developer 2.2 から 2.3 Update 1 の RM/COBOL データ型のページは、その文が古くからあることを示すだけです。2.2 の HRLHLHDRMF01 は RM/COBOL バージョン 2.0（正の符号は 0Bh）を挙げ、2.3 Update 1 以前の COMP のページにはパラメーターがありません。

- COMP、zms1742952256573（Enterprise Developer 12.0）と HRCDRHCDIR1Z（日本語、パラメーター付きは 2.3 Update 2 から 11.0。2.3 Update 1 はまだパラメーターのない COMP）：`UNPACKED` は "specifies display representation of the numeric value, that is, one decimal digit per byte with a trailing sign byte if the data item is signed"。`DISPLAY` は別のパラメーター。"DIALECT"RM" sets COMP"UNPACKED" immediately"。
- RM/COBOL Data Types、ldo1742952238637（Enterprise Developer 12.0）と BKCGCGRMDF（Enterprise Developer 2.2、2.3、2.3 Update 1、3.0。日本語 5.0 から 11.0）："When you compile your programs with the DIALECT"RM" Compiler directive, all data types behave in the same way that they do in RM/COBOL. If you do not compile with the DIALECT directive, you can still preserve RM/COBOL behavior for certain data types by using certain other Compiler directives: COMP, COMP1, COMP2, and COMP-6."
- どの RM/COBOL か：RM/COBOL Syntax Support、zwz1742952253654（12.0）と HRLHLHDRMF01（Enterprise Developer 2.3 から 11.0、Visual COBOL 2.3 Update 2 から 11.0）：構文は "purely for compatibility with version 12 of RM/COBOL"。
- Compiling RM/COBOL Programs Without DIALECT"RM"、sjz1742952238557（12.0）と GUID-DE0AF376（日本語 8.0、11.0）：RM/COBOL のファイルのデータ項目を変換しない場合 "directives that define data format may be required, such as COMP"UNPACKED""。つまりこの指令は RM/COBOL の形式を読みます。
- RM/COBOL User's Guide 第 2 版（バージョン 12）付録 C、461 ページと 462 ページ（`reference/rm-cobol/rm-cobol-12-users-guide.pdf`）：COMP は "one binary coded decimal digit per byte"（731.24 は `07 03 01 02 04`）。"The operational sign occupies a separate byte following the least significant digit. A negative sign is represented by the value 0Dh. A positive sign is normally represented by a value of 0Ch." 第 10 章 318 ページ：正の符号を 0Bh にするのは構成キーワード COMPUTATIONAL-VERSION=RMCOBOL2 または RMCOS だけで、既定は RMCOBOL85。COMPUTATIONAL-VERSION を挙げる Micro Focus の指令やページはないので、`COMP"UNPACKED"` の正の符号は 0Ch。
- Micro Focus の古い本は数字では一致し、COMP を DISPLAY にした旧 RM 指令向けに RM/COBOL 2 の古い符号を記述しています：
  - COBOL 3.2 の Compatibility Guide（HP MPE/iX 5.0 の再版、`compatibility-guide-32.htm`、1994）："the RM/COBOL system always sets such bits to the value 0"、`PIC 999 COMP VALUE 123` は "is held in three bytes as hexadecimal value 01 02 03"。Micro Focus は DISPLAY として 31 32 33 で保持。RM の表（`compatibility-guide-102.htm`）："USAGE COMP means unpacked with top nybbles zero"。
  - Server Express 4.0 SP2 の Converting RM/COBOL Data Types（`cgrmdf.htm`）：1234 の数字は 00 から 04、符号バイトは正が 0Bh、負が 0Dh で、後置分離符号付きの DISPLAY に変換するとする。これは RM/COBOL 2 の規約で、バージョン 12 の RM の手引きが RMCOBOL2 と呼ぶもの。RM/COBOL 12 を対象とする後のページが優先します。
- まだ書かれていないこと：符号付きの項目が別の符号バイト（RMCOBOL2 構成の RM/COBOL が書く 0Bh）や 09h を超えるバイトを読んだときの結果。Micro Focus にとっては無効なデータで、登録された未規定の点のままです。

符号付きの `COMP"UNPACKED"` 項目のコンソールへの `DISPLAY` は決まっておらず、拒否します（UDT049、T0603）。`NUMERIC` は決まっています。数字が 00h から 09h、符号バイトが 0Ch か 0Dh のときだけ真です。

- `DISPLAY`、HRLHLHPDF80D、形式 1 の一般規則 1："USAGE other than DISPLAY" の作用対象や符号を含む作用対象は "are converted to USAGE DISPLAY with separate sign"。その符号が前か後か、正の符号に何を表示するかを書いたページはありません。
- 画面への `DISPLAY`、同じページの形式 3："Elementary data items in identifier-1 must be of USAGE DISPLAY"。したがって符号付きも符号なしもそこでは拒否します。
- RM/COBOL 12 でも決まりません。Language Reference の 301 ページは "the contents of the data item" を送るとし、306 ページの "leading, separate minus sign" は端末での `CONVERT` 句だけのものです。
- `NUMERIC`、HRLHLHPDF60H：内容が数字で、有効な演算符号を持つこと。RM/COBOL 12 Language Reference の 219 ページは `COMPUTATIONAL` について "each character position contains an unpacked decimal digit"、"the rightmost character position must contain a valid sign" とし、負は 16 進の D、正は "depending on configured sign representation" で C、B、F のいずれかです。既定は 0Ch（User's Guide、318 ページと 462 ページ）なので、0Bh と 0Fh は数字ではありません。

空の値の `ASSIGN-PRINTER` は、ファイル名のない `ASSIGN TO PRINTER` の出力を、プログラムの SELECT のファイル名を名前とするファイルに書かせます。空の値は Object COBOL 4.1、Server Express 1.0 から 5.1、Enterprise Developer 2.1 から 2.3 では `()`、Enterprise Developer 2.3 Update 1 から 12.0 と Visual COBOL 2.3 Update 2 から 12.0（検索した最も古い Visual COBOL の版）の構文では `""` と書かれ、その説明はまだ `ASSIGN-PRINTER()` と書いています。

- ASSIGN-PRINTER、sej1742953123279（12.0）と HRCDRHCDIR1E（日本語、2.1 から 11.0）："ASSIGN-PRINTER() results in the same behavior as including the following COBOL statement: select filename-1 assign to printer filename-1 That is, the filename used in your COBOL program is also used as the filename for your output. If the internal filename is too long for your operating system to handle, it is truncated to the maximum length the operating system allows. By default, the filename does not include an extension, but you can specify an extension by using the PRINT-EXT directive." 指令は "has no effect if you specify a filename as part of the ASSIGN TO PRINTER clause"。`$SET` はどこでも可。
- 版ごとの構文図：
  - `-()-`：Object COBOL 4.1、Object COBOL Developer Suite 4.1.40 と 4.2、Server Express 1.0、2.0、2.0.11 SP1、2.2 SP1、4.0 SP2、5.0 と 5.1（日本語）の cyadir。Reuze Developer 6.0d の rhcdir1e。Enterprise Developer 2.1、2.2、2.2 Update 1 と 2、2.3 の HRCDRHCDIR1E。
  - `-""-`：Enterprise Developer 2.3 Update 1 と 2、3.0 から 11.0、Visual COBOL 2.3 Update 2 から 11.0 の HRCDRHCDIR1E。新しい行「DIALECT"RM" により ASSIGN-PRINTER"" が設定されます」がある。12.0 の sej1742953123279："DIALECT"RM" sets ASSIGN-PRINTER"" immediately"。
- ファイル名があるとき（同じページと、Object COBOL 4.1、Server Express 1.0 から 5.1 の cyadir）："ASSIGN-PRINTER"filename" causes the output to be directed to the filename specified. The filename can be fully specified, including a path-name, base-name, and extension"。1994 年の System Reference と 2.1 から 2.3 は装置も挙げています。
- 1 つの ASSIGN 句の複数の名前："The first assignment takes effect"、"Subsequent assignments within any one ASSIGN clause are documentary only"。HRLHLHPDF209 の一般規則（Enterprise Developer 2.1、日本語の 2.3 から 11.0）、Server Express 4.0 SP2 と 5.1 の lhpdf209、Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の lrpdf2 にあります。
- PRINT-EXT、HRCDRHCDIR58（Visual COBOL 11.0 日本語）：「ファイル名を指定せずに ASSIGN-PRINTER() を使用する場合のみ有効」。
- NOASSIGN-PRINTER（既定）：出力は装置 `LST:` に送られる。Object COBOL 4.1 と Developer Suite 4.2 は "On DOS, Windows and OS/2" とし、"On UNIX it causes the output to be placed in a file called LPT1" を加える。Enterprise Developer 2.3 から 12.0 は "Windows environments only"。Server Express 1.0 から 5.1 と Enterprise Developer 2.1、2.2 にはどちらの文もありません。UNIX での既定は現在のディレクトリのファイル `LPT1` で、`dd_LPT1` でマップされます：
  - prdevc、Object COBOL 4.1 の 16.2.1、Server Express 2.0 と 4.0 SP2 の 15.2.3：`PRINTER` と `PRINTER-1` について "if no explicit filename is specified, a filename of LPT1 or LPT2 is assumed"、"mapped to a disk file named LPT1 or LPT2 respectively in the current directory"。
  - Object COBOL 4.1（UNIX）の fhname の 2.3："The ASSIGN TO PRINTER clause does not send output to a printer; it sends it to a file named LPT1"。COBOL 3.2 も同じです（`cbl_main.html`、1994 年の System Reference）。`dd_LPT1` で別の場所に送れます。
  - Server Express 4.0 SP2 の cgrmci："By default, this COBOL system writes all output intended for a printer to disk"。`dd_LPT1` でマップされます。Visual COBOL 8.0 と Enterprise Developer 11.0（日本語）の BKCGCGRMCIS002F004 も同じです。
  - UNIX を対象とするときは、どの版でもこのとおりに実行します（T0638）。このようなページのない版（12.0 を含む）については推定です。Windows は拒否のままです。
  - `PRINTER-1` も同じように `LPT2` です（T0640）。ASSIGN-PRINTER が、名前があってもなくても、そのファイルに名前を与えるかはどのページにも書かれておらず、点 `UFI023` です。[README.md](README.md#mf-pipes-t0640) を参照。
- ファイル名マッピングはこの名前にも適用されます（T0604。T0597 の記述を訂正）。Visual COBOL 8.0 と Enterprise Developer 11.0（日本語）の BKCGCGRMCIS002F004 は、このようなファイルの出力を環境変数 `dd_` とファイル名で切り替えるとしています。COBOL 3.2 の変更点も、すべての `ASSIGN TO PRINTER` について同じことを述べています："You can now map the output from an ASSIGN TO PRINTER by using dd_ filename mapping"。
- `KEYBOARD` と `DISPLAY` は "a file of records with line sequential file organization" を指定し、名前が `:CI:` か `:CO:` になるのは "if no explicit filename is specified" のときだけです。`DISK` は "is purely documentary and has no effect" です（prdevc。Object COBOL 4.1 の 16.2.1、Server Express 2.0、2.2、4.0 SP1、4.0 SP2、5.0、5.1 の 15.2.3）。後ろに名前があれば、これらの語は無視されます（Enterprise Developer 2.1 から 11.0 の HRLHLHPDF209、12.0 のページ、Object COBOL 4.1、Net Express 3.0 から 5.1、Server Express 1.0 から 5.1 の lrpdf2 か lhpdf209、1994 年の COBOL for UNIX の `language-reference-29.htm`）。1 つの版に両方のページがあるときは点 `UFI029` です。[README.md](README.md#mf-assign-console-with-name) を参照。
- ファイルの種類：`ASSIGN TO PRINTER` は、名前があるときも "equivalent to specifying LINE ADVANCING" で（prdevc、Object COBOL 4.1 の 16.2.1 と Server Express 2.0 の 15.2.3）、プリンター順ファイルです（Visual COBOL 8.0 の BKFHFHORGSS006 と HHFLCHFILE0F）。
- 書かれておらず、点として登録したもの（T0604）：SELECT から取った名前の大文字小文字（`UFI016`）。`ASSIGN"EXTERNAL"` のとき最後のハイフンの後だけが使われるか（`UFI017`。HRLHLHPDF209 は句の中の名前についてこの規則を持つ）。`PRINT-EXT` にピリオド、区切り、コロン、空白があるとき、または長すぎるときの名前（`UFI018`）。検索の記録は [README.md](README.md#mf-assign-printer-empty-t0604) にあります。

検索の記録は [README.md](README.md#mf-comp-unpacked-assign-printer-t0597) にあります。

<a id="mf-dialect-mf-leaves"></a>

## Micro Focus：DIALECT"MF" が変えない指令（T0629、T0636、2026-12-26）

`DIALECT"MF"`（11.0 からは `"ROCKET"`）が設定するのは、その一覧にある指令だけです（HRCDRHCDIRB7）。次の 6 つは先の設定がそのまま残ります：COPYSEARCH、TRUNCINC、INC-FORMAT、PANVALET-INCLUDES-IN-COMMENTS、PREPROCESS、MF-OO。この言葉どおりに書いたページはありません。互いに一致する下記のページから読み取ったものです。

- 一覧の HRCDRHCDIRB7 には、2.1 から 12.0（njl1742953110771_1）のどの版にもこの 6 つがありません。Server Express 4.0 から 5.1 と Net Express 5.0 の rhcdirb7 にもありません。NOLIBRARIAN、NOPANVALET、NOTRUNCCOPY、NOFOLDCOPYNAME、COPYEXT はあります。
- どの版の一覧にも NOFLAG、NOFLAGAS、NOFLAGSTD があるので、先の FLAG、FLAGAS、FLAGSTD は元に戻ります。DIALECT"ANS85"（HRCDRHCDIRB0）には、2.1 から 12.0（edh1742953110263）のどの版にも NOFLAG、NOFLAGAS、`FLAGSTD"H C2 D2 S2 R O"` があり、4.0 までは COMS85 もあります。
- ほかの方言（HRCDRHCDIRB1 から BC、DOSVS は GUID-890698BF）には、どの版にも NOFLAGSTD と NOPROGID-COMMENT があります。ACU と RM にはどちらもありません。COMS85 は、COBOL370 から 372、ENTCOBOL、MVS、OS390、VSC23、VSC24 に 4.0 まであります。BS2000、ISO2002、OSVS、DOSVS、VSC21、VSC22 には NOCOMS85 があります。
- Visual COBOL 12.0 のすべての方言のページ（gxw1742952236125、edh1742953110263 から bnb1742953111142、byc1742952256386）は、これらの指令を 11.0 と同じに設定します。名前は Rocket のものです。ENTCOBOL（zrt1742953110620）と OSVS（fkk1742953110986）には、DISPLAY-PICU"ANSI" や EXITPROGRAM"ANSI" など、いくつかの指令が加わっています。
- レベル 12 から 15：REUZE Developer 6.0d のページ（rhcdirb0 から bc）は、これらの指令を Enterprise Developer 2.1 と同じに設定します。
- レベル 11 の一覧（Server Express 2.0 と 2.2 SP1 の cyadir）はもっと短く、MF の一覧には NOLIBRARIAN、NOPANVALET、NOPROGID-COMMENT、NOENTCOBOL、NOOS390、COPYEXT がありません。ANS85 の一覧には NOENTCOBOL がなく、NOISO2002 の代わりに NOISO2000 があります。このレベルではこれらもそのまま残ります。OSVS、DOSVS、VSC21 から VSC24、COBOL370 の一覧には FLAGSTD、PROGID-COMMENT、SOURCEFORMAT がなく、`NOFLAGAS"S"` があります。これは NO の形として扱います。
- HRCDRHCDIR0X：DIALECT を指定すると "some other directives are set to a value that overrides either the default, or any value to which you have the directives"。
- HRCDRHCDIR2P："the MF dialect sets the directives to their default values" は、一覧にある ALIGN の説明です。この文は 2.3 Update 1 からあります。
- 各指令のページ：

| 指令 | ページ | 内容 |
| --- | --- | --- |
| COPYSEARCH | GUID-FBE3DF53 | 既定は "MF"。設定するのは `DIALECT"RM"` だけ |
| TRUNCINC | HRCDRHCDIRCC | 既定は "10"。DIALECT の記述なし |
| INC-FORMAT | GUID-EDF17D22 | 既定は "PC"、9.0 から。DIALECT の記述なし |
| PANVALET-INCLUDES-IN-COMMENTS | GUID-5E14B067 | 既定で有効、7.0 から。DIALECT の記述なし |
| PREPROCESS | 2.1 から 11.0 の HRCDRHCDIR56、Server Express 1.0 から 5.1 の cyadir | 既定は NOPREPROCESS。DIALECT の記述なし。これを含む `$SET` はソースの最初の行だけ |
| MF-OO | Object COBOL 4.1 と 4.2 の cyadir | 既定は NOMF-OO。"MF-OO sets MF immediately"。この製品に DIALECT はなく、以後の cyadir にこの指令はない |

- テスト：`dialect_mf_leaves_what_its_list_does_not_name_hrcdrhcdirb7`、`dialect_mf_and_ans85_set_their_whole_lists_hrcdrhcdirb7_hrcdrhcdirb0`、`communication_of_micro_focus`、`flags_of_micro_focus_by_the_standard_of_1985`、`copybooks_from_the_current_folder_of_the_compiler`、`micro_focus_library_includes`、`micro_focus_has_these_directives_only_by_a_directive`、`micro_focus_has_the_window_syntax_with_window1`、`micro_focus_versions_of_reserved_words`、`basis_with_another_preprocessor_usr008`。

検索の記録は [README.md](README.md#mf-dialect-mf-leaves-t0629) にあります。

<a id="mf-long-binaries"></a>

## Micro Focus：19 から 38 桁の 2 進項目（T0660、2026-12-26）

COBOL と Visual COBOL の 2.3 とその更新は、指令なしで 38 桁までの `COMP`、`COMP-5`、`COMP-X` を持ち、以後のすべてのバージョンも同じです。2.2 Update 1 までは `INTLEVEL"4"` が必要です。

- HRLHLHCLANU935 は 2.1 から 11.0 で同じです（Server Express 4.0 SP2 と 5.1 の lhclan、Net Express 3.0 と Server Express 2.0 の lrclan も）。バイト記憶モードでの 38 桁までのバイト数と、語記憶モードでは 18 桁（符号なしは 19 桁）を超えると 16 バイトであることを示します。
  - 符号なしの 14 バイトの行は「23-33」と印刷されています。29-31 桁が 13 バイト、34-36 桁が 15 バイトなので、32-33 と読みます。
- 2.1 から 3.0 の HRLHLHCLANU943 と、Net Express 3.0 から 5.1、Server Express 2.0 から 5.1 の lhclan と lrclan：18 桁まで、"either up to eighteen "9"s or up to eight "x"s"。INTLEVEL(4) では 38 桁、"either thirty-eight "9"s or sixteen "x"s"。4.0 からは条件なしで 38 桁です。
  - 2.3 Update 1 と 2 にはこのページがありません（amc.rocketsoftware.co.jp は 404）。前後の 2.3 と 3.0 のページは同じ内容です。
  - Object COBOL 4.1（レベル 10）の lrclan にこの文はありません。
- HRCDRHCDIR3T（INTLEVEL）：

| バージョン | 内容 |
| --- | --- |
| Server Express 1.0 から 2.2 SP1（cyadir） | 既定は 2。4 も可、2.0 からは 5（P64 が設定）も可。"$SET: No" |
| Server Express 4.0 SP2、5.0、5.1（cyadir、日本語） | 既定は 2。4 か 5（P64 が設定）も可。`$SET` は不可。新しい構文には `INTLEVEL"4"`「以上」が必要。`ARITHMETIC"TRUNC20"` は 2 を必要とし、18 桁を超える項目は使えない |
| 2.1、2.2、2.2 Update 1 | 既定は 2。4 は PIC 9(18) を超える桁数の大きい数値のサポート。5（P64 が設定）と 6 は予約済み。`$SET` は不可 |
| 2.2 Update 2、2.3、2.3 Update 1 と 2 | 既定は 7。設定できるのは 7 だけで、ほかの値は無視 |
| 3.0 以降 | 利用者向けではなく、値の記述なし |

- HRLHLHPDF40G：2.1 から 11.0 で Micro Focus は 38 桁。3.0 までは INTLEVEL が最大桁数を決めます。
- HRLHLHPDF40Q、`COMP-5` と `COMP-X` の X(n)：
  - 2.1 から 3.0：1 から 8 バイトで、2、4、7、9、12、14、16、18 桁と同じ。同じ版の HRLHLHCLANU943 の 16 個の x とは合いません。条件を書いているほうのページに従います。
  - 4.0 から：1 から 16 バイトですが、桁数は "... 16, 18, 19, 21, 24, 26, 28, 31, 33, 36 or 38" と 17 個あります。HRLHLHCLANU935 では 18 桁も 19 桁も 8 バイトなので、9 バイトは 21 桁です。
- 記述がなく拒否するもの：`IBMCOMP` で 8 バイトを超える `SYNCHRONIZED` の境界（[UDT051](README.md)）。

<a id="mf-bit-items"></a>
## Micro Focus：ビット項目とその位置

`USAGE BIT` と `GROUP-USAGE BIT` はレベル 14 からのマニュアルにあり、ビットの位置は 1 つのページが説明しています。

- どの版か：REUZE Developer 6.0d（レベル 14）の `lhpdf40q`、`lhpdf40g`、`lhpdf40v`、2.1 から 12.0 の HRLHLHPDF40Q、HRLHLHPDF40G、HRLHLHPDF40V。Server Express と Net Express 5.x の同じページにはどちらの句もありません。
- 整列、「ビット データ項目の整列」（日本語版 4.0 から 11.0 の HHPFCHPERF1K。ほかの版のページもこれを挙げますが、ここにある 2.1 から 3.0 と REUZE Developer の写しにはありません）：
  - 同じレベルのビット項目またはビット グループの直後の基本ビット項目またはビット グループは、次のビットから始まります。
  - レベル 1 と 77 のものは、バイトの最初のビットから始まります。
  - 境界が必要な次の項目の前と、英数字レコードの終わりには、埋め草のビットが入ります。
  - `SYNCHRONIZED` は、どのビット項目の整列も変えません。
- 表：各出現がどこから始まるかを述べたページはないので、登録項目 [UDT052](../unspecified-behaviour.md#登録済みの点) です。調べた箇所：
  - HHPFCHPERF1K と、その英語の原文である Visual COBOL 9.0 の hyh1743705792303："of the same level" のビット項目またはビット グループの後は "at the next bit position"。`OCCURS` には触れていません。
  - Boolean Data Items (Known Issues)、すなわち Enterprise Developer 2.1 から 11.0、Visual COBOL 5.0、8.0、11.0 の GUID-653C3E8B と、Enterprise Developer 11.0 と 12.0 の xyt1742952328168：添字付きのブール項目があること、`ODOSLIDE` では可変長の表の後にブール項目を置けないこと（HRCDRHCDIR4N も同じ）、ビット グループも最大 64 桁であることを述べますが、各出現の開始位置は述べていません。
  - 2.1、11.0、12.0 の HRLHLHPDF402 と REUZE Developer 6.0d の `lhpdf402`：形式には `OCCURS` と `GROUP-USAGE BIT` の両方がありますが、併用の規則はありません。REUZE Developer 6.0d と Net Express 6.0 の `OCCURS`、`USAGE`、`GROUP-USAGE` のほかのページ（`lhclan`、`lhpdf40q`、`lhpdf40v`、`lhpdf90b`、`lhpdf910`）：記述なし。
  - 英語、日本語、中国語でのウェブ検索（Bing、Google、DuckDuckGo、Yahoo! JAPAN）：上のページだけです。
  - ISO/IEC 1989（Micro Focus の根拠にはなりません）：2009 年の草案の 8.5.1.5.3 は同じ規則で、`OCCURS` はありません。13.18.1 の規則 2 は "An ALIGNED clause specified for a multiple-occurrence data item applies to each occurrence of that item" です。したがって句がなければ各出現は次のビットから始まり、`unguaranteed` はそのようにします。
- `ALIGNED`：HHPFCHPERF1K はこの句を挙げます（"when an ALIGNED clause is not specified"）が、言語リファレンスにこれを説明するページはありません。HRLHLHPDF402 の形式にはなく、予約語の一覧でこの語があるのは `ISO2002` だけです。ISO/IEC 1989（2009 年の草案の 13.18.1）では、項目は "the first bit of the first available byte" から始まります。厳密モードは警告します。違いが出うる箇所は登録項目 [UDT054](../unspecified-behaviour.md#登録済みの点) で、その `unguaranteed` は ISO/IEC 1989 のとおりにします。最初の項目にこの句がある集団も、両者が同じビットから始まる（8.5.1.5.3）ので、そこから始まります。
- 動作、「Manipulating Bits」（Visual COBOL 6.0 日本語版と 8.0 の HHPTCHPTIP05、Visual COBOL 11.0 の uyr1742952957772）と各文のページ：
  - 最初の桁は上位ビットです。`B"1000"` は "bit 1" で、BOOLEAN-OF-INTEGER でも最下位の数字は右にあります（HRLHLHPDF910）。
  - `MOVE` は最初の桁から格納し、"padding on the right with 0's" です。HRLHLHPDFA02 も、ブールの受け取り側について "any necessary alignment and zero filling" と述べます。どの項類の間で転記できるかも同じページにあり、`0` と `1` 以外の文字を持つ英数字項目はエラーです。
  - ブール項目の検査は "equal or not equal" だけで、長さ 1 のものはそれ自体が条件になります。
  - `INITIALIZE` は 0 を入れ（HRLHLHPDF90B）、`DISPLAY` は `USAGE DISPLAY` に変換します（HRLHLHPDF80D）。
  - 部分参照と `JUSTIFIED` はできず、`CHARSET"EBCDIC"` とは併用できません（GUID-653C3E8B）。
  - `b""` リテラルは `BINLIT"BOOLEAN"` でブール値になり、`PICTURE 1` の項目が「その時点で」それを設定します（2.3 から 11.0 の GUID-9B910ADC）。ソースの次のプログラムでも有効かを述べたページはありません。
- 述べたページがなく、登録項目としたもの：長さの異なる比較（[UDT055](../unspecified-behaviour.md#登録済みの点)）、ビット項目と英数字の集団との組み合わせ（[UDT056](../unspecified-behaviour.md#登録済みの点)）、`INIT-BY-TYPE` のもとでの最初の内容（[UDT057](../unspecified-behaviour.md#登録済みの点)）。調べた箇所：
  - HRLHLHPDF60A と HRLHLHPDF60C（比較条件。短い作用対象は空白で延ばす）、HRLHLHPDFA02（`MOVE`。集団は変換しない）、HRLHLHPDF40V、HRLHLHPDF40Q、HRLHLHPDF40R、HRLHLHPDF903、HRLHLHPDF60I、GUID-653C3E8B、GUID-FC6FFD2F：この 3 点の記述なし。
  - Manipulating Bits：amc.rocketsoftware.co.jp にある Enterprise Developer 2.1、2.3 Update 1、4.0、6.0、11.0 の写しにはありません（404）。上の 3 つの版に、この 3 点の記述はありません。
  - 英語、日本語、中国語でのウェブ検索（Bing、Google、Yahoo! JAPAN）。ブール項目の `MOVE`、長さの異なる比較、`GROUP-USAGE BIT` と集団、`INIT-BY-TYPE` について：Micro Focus のものは、Manipulating Bits、`GROUP-USAGE`、REUZE Developer の `lhclan` だけです。
  - ISO/IEC 1989（Micro Focus の根拠にはなりません）：2009 年の草案の 8.8.4.1.1.7 は、短いブール作用対象の右に 0 を補います。UDT055 の `unguaranteed` はそのようにします。

<a id="mf-without-level"></a>
## Micro Focus：レベルのない MF、MFLEVEL、LANGLEVEL

レベルのない形が何を設定するかは、レベル 10 と 11 についてだけ述べられています。

- レベル 10 と 11："Specifying MF without a parameter sets MF"11" if the EARLY-RELEASE directive has already been set. Otherwise, it sets MF"10""（Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の cyadir）。
- レベル 12：Server Express 4.0 から 5.1、Net Express 5.0 と 5.1、REUZE Developer 6.0d の `rhcdir4e` の既定は `MF"12"` で、この文はありません。Server Express 4.0 SP2、5.0、5.1 の日本語の cyadir にはまだあり、既定は `MF"10"` です。本文はレベル 11 までです。
- 2.1 から 12.0 の HRCDRHCDIR4E は構文にこの形を示しますが、何も述べていません。
- 英語、日本語、中国語でのウェブ検索（Bing、Google、Yahoo! JAPAN。DuckDuckGo は captcha を求めました）：上のページ、Visual COBOL 2.3 Update 2 の GUID-D02E196B（予約語との競合の解決。`MFLEVEL"nn"` だけを挙げます）、3kranger.com にある HP MPE/iX の COBOL の手引き（記述なし）。したがって登録項目 [UDI070](../unspecified-behaviour.md#登録済みの点) です。

<a id="mf-level-effects"></a>
## Micro Focus：レベルが予約語のほかに変えるもの

- `DBCS` と `DBSPACE`（HRCDRHCDIR4E、2I、2J）、および 10 までのデータ名の 30 文字への切り詰め。レベル 10 と 11 の製品の `MF` のページに切り詰めの記述はありません（cyadir）。レベル 11 の言語リファレンスは語に 31 文字を許し（Net Express 3.0 と 3.1、Server Express 1.0 から 2.2 SP1 の lrclan）、レベル 10 のものは "not more than 30 characters" です（Object COBOL 4.1、4.1.20 for UNIX、Developer Suite 4.1.40 と 4.2 の lrclan、COBOL for UNIX for HP MPE/iX の language-reference-6）。
- `INITIALIZE` はポインタとオブジェクト参照を対象外とします。"except … when dialect specified is MF15 or ISO2002"（2.1 以降の HRLHLHPDF90B）。`INITPTR` は MF15 と ISO2002 では既定でオン、メインフレーム方言では既定でオフです（GUID-71314EC2）。そこで前の文をその既定と解し、指定された指令はどのレベルでも有効とします。
  - レベル 12 にこの条件はありません（lhpdf90b）。
  - レベル 14 の手引きは一致しません。REUZE Developer 6.0d にこの条件はなく（lhpdf90b）、Studio Enterprise Edition 6.0 for UNIX にはあります（HRLHLHPDF90B）。レベル 13 の手引きはありません。したがって登録項目 [UDI071](../unspecified-behaviour.md#登録済みの点) です。
  - レベル 11 までは、指標とポインタの項目は影響を受けません（lrpdf9）。これらの手引きに、`INITIALIZE` についてオブジェクト参照を挙げるページはありません。登録項目 [UDI072](../unspecified-behaviour.md#登録済みの点) です。
  - 英語、日本語、中国語でのウェブ検索（Bing、Google、Yahoo! JAPAN）で見つかったのは、Server Express 5.1、Studio Enterprise Edition 6.0 SP2、2.1 以降のページで、レベル 11 までとレベル 13 のページはありません。
- `MF"3"` "changes behavior of ALPHABETIC test to include lower-case, provided ANS85 is on. MF"n", n>3, includes MF"3""（COBOL for UNIX for HP MPE/iX の compatibility-guide-90）。後のページは、既定の `ANS85` が小文字を英字とみなすとし、レベルの条件を付けていません（Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の cyadir、REUZE Developer 6.0d の rhcdir18、2.1 から 11.0 の HRCDRHCDIR18）。新しい手引きに従うので、小文字を除くのは `--dialect MF:LEVEL-1` と `MF:LEVEL-2` だけです。

<a id="mf-full-disk"></a>
## Micro Focus：ディスクがいっぱいのときのファイル状態

状態は 9/007、つまり文字 `9` と 2 進数の 7 です。すべての編成に当てはまり、`ANS85` でも `NOANS85` でも同じです。34 はディスクがいっぱいのときの状態ではありません。

- 「So, rather than return a generic file status, this COBOL system returns an extended file status of 9/007 … meaning "disk full"」、および「When using ANSI'74 or ANSI'85 file status codes, the run-time system returns extended file status codes if the extended file status code is more specific」。次の手引きで同じです。
  - COBOL for UNIX for HP MPE/iX：system-reference-2-62。compatibility-guide-7 では「a hexadecimal value of X3907」で、IBM/370 は 30 です。
  - Object COBOL 4.1（fhstat、fhscod）と 4.1.20 for UNIX（fhscod）。
  - Net Express 3.0 と 3.1（fhfsta）、Server Express 1.0 と 2.0（fhfsta、fhscod）、4.0 SP2（fhfsta）、REUZE Developer 6.0d（fhfsta）。
  - 日本語の Visual COBOL 2.3 Update 2 から 11.0 と Enterprise Developer 11.0（BKFHFHFSTAS008）、英語の Visual COBOL 11.0、12.0 と Enterprise Developer 12.0（hfq1742952287070）。
- 実行時エラーは COBRT007「Disk space exhausted」です（2.3 Update 2 から 11.0 の HRERRHRERR09、12.0 の rjv1742951691955）。トラップできますが、その後プログラムは `STOP RUN` を実行しなければなりません。
- `FILE STATUS` の項目がなければ、ランタイム システムは「displays an error number and aborts the program」とあります（fhfsta、fhstat）。
- 編成：これらのページは編成を挙げていません。MPE/iX の手引きのコード表の章（system-reference-2-63）によれば、特に断りがなければ、コードはどの編成と呼出し法にも当てはまります。
- 文：例は `WRITE` です。状態の項目は `OPEN`、`CLOSE`、`READ`、`WRITE`、`REWRITE`、`START`、`DELETE` の後に設定されます（fhfsta）。`REWRITE` や `CLOSE` でディスクがいっぱいのときに別の状態を挙げるページはありません。
- 34 は、順ファイルに「beyond the externally defined boundaries」で書いたときのもので、24 は相対ファイルと索引ファイルで同じ意味です（HRFLRHFSTA01、HRLHLPDF613U906 と U907）。Object COBOL 4.1（fhscod）は 34 を RT194「File size too large」と並べています。

`CONVERTSTATUS` または `COBFSTATCONV` で求める変換（BKFHFHFSTAS007、HRFLRHEXFH0V）：

- Microsoft COBOL V2（`msstat`）：24 と 34 で、どちらも「Disk space full」です（HRFLRHFSTA03、Object COBOL 4.1 の fhscod）。
- RM/COBOL（`rmstat`、`FILETYPE"21"`）：表に 9/007 の行はありません（BKCGCGRMSCS003、fhscod、system-reference-2-63）。
- IBM（`hoststat`）：表はありません。compatibility-guide-7 は IBM/370 の 30 を挙げますが、`hoststat` が返す値は述べていません。

バッファーを使わない書き込み。どの文がディスクの不足を知らせるかを決めます。

- ファイル ハンドラーの `WRITETHRU=ON`：「Ensure that all modifications are flushed to disk before the completion of each operation that updates the file」。既定の `OFF`：「Flush modifications later」（Server Express 2.0 の fhcnfg）。2.3 Update 2 と 11.0 の HRFLRHEXFH26、12.0 の yza1742952086742 では「Write out all modifications to disk immediately」です。したがって `ON` のとき、失敗は `WRITE`、`REWRITE`、`DELETE` そのものに属します。
- 指令 `WRITETHROUGH`（`WRITETHRU`）：「every write operation goes to the disk file straight away」。`CALLFH` が必要で、既定は `NOWRITETHROUGH` です。`SELECT` の前後の `$SET` で個々のファイルに指定できます（2.1 から 11.0 の HRCDRHCDIR7D、12.0 の deo1742953124871、Object COBOL 4.2 の cyadir）。
- どちらについても、ファイル状態を合わせて述べるページはありません。

検索して結果がなかったもの：

- `reference/micro-focus` のすべての HTML ページを、ディスクの不足について英語と日本語で検索しました。ここにある COBOL 3.2 と 4.0.5、Personal COBOL 1.1、Net Express 4.0 から 5.1、Server Express 2.2 SP1 と 5.0 から 6.0 の写しに、9/007 を挙げるページはありません。PDF は検索していません。
- 英語と日本語でのウェブ検索：Google、DuckDuckGo、Yahoo! JAPAN は上のページを示しました。Bing は一度 captcha を求め、別の 2 回の検索では同じページを示しました。Micro Focus のサポート サイトに「Job is failing with error code: 9/007」という題名の記事があり、「Disk space exhausted」とありますが、開いていません。ディスクの不足を 34 とする他のサイトのページは、IBM または COBOL 一般についてのものです。

<a id="mf-entcobol-directives"></a>
## Micro Focus：メインフレーム方言の COBFSTATCONV、HOSTFD、INDD、OUTDD

`COBFSTATCONV`、`HOSTFD`、`INDD` は、それを使わないプログラムを変えません。`OUTDD` は、通常の `DISPLAY` をすべて変えます。新しい版の `DIALECT"ENTCOBOL"`、`"VSC23"`、`"VSC24"`、`"COBOL370"`、`"OS390"` は四つとも設定します。`INDD` のファイルの終わりで `ACCEPT` が何をするか、`HOSTFD` で `OPEN` の後のレコード領域に何があるか、`OUTDD"SYSOUT 121 R"` のレコードが 120 桁より後でどう並ぶかを述べるページはありません。

検索した場所：

- `reference/micro-focus`：Object COBOL 4.1 から Enterprise Developer 12.0 までの、この四つを挙げるすべてのページ。`HOST-NUMMOVE` と `HOST-NUMCOMPARE` の値 1 と 2 の働きは、Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の cyadir にあります。
- community.rocketsoftware.com の検索機能で約 186 件のスレッド。4989、10431、20953、20479、11694、3605、35737、4415、11855、15820、5566、2958 のスレッドに関係する記述がありますが、ファイルの終わり、`HOSTFD`、ファイルを閉じる時期についてはありません。スレッド 2958 によると、値のない `HOST-NUMCOMPARE` は Object COBOL では `"1"` で、Server Express では `NOHOST-NUMCOMPARE` と同じ動作をし、そこでも `"1"` は受け付けられます。Server Express のマニュアルにはその記述がありません。スレッドは引用だけとし、リポジトリには入れません。
- リリース ノート：COBOL Server 4.0（readkong.com の写し、修正 1109745 と 1111421）、Enterprise Developer 7.0 とその Mainframe Express からの累積の変更、Enterprise Server 3.0（Wayback Machine）。
- 検索結果で見ただけで開いていないもの：`OUTDD` と `NO ADVANCING`（Net Express 5.1 WrapPack 7）、SYSOUT「without truncation」（Enterprise Developer 4.0、修正 1109429）、`HOSTFD` は `JVMGEN` と併用不可（Enterprise Developer 3.0）。
- 英語と日本語でのウェブ検索：`OUTDD` と SYSOUT、truncated、wrapped、121 R、132 L、`NO ADVANCING`、`EXTEND`、COBRT226。`INDD` と `ACCEPT` とファイルの終わり。`HOSTFD` と 114。`COBFSTATCONV` と hoststat。`ODOOSVS`、`NOANS85`、`HOST-NUMMOVE"2"`。Bing は英語、日本語、中国語のどれでも関係するものを示しませんでした。Google は captcha を求め、DuckDuckGo は確認の画面を出しました。
- 応答なし：supportline（タイムアウト）、microfocus.com の PDF（404）、community.microfocus.com（サインインが必要）、portal.microfocus.com（閉鎖）、Wayback Machine の Enterprise Developer 3.0 と 4.0、COBOL Server 2.3 Update 2 のリリース ノート（404）。
