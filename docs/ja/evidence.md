# 探した記録

[English](../evidence.md) · [简体中文](../zh/evidence.md) · 日本語

マニュアルやページをどこで探し、それぞれ何が分かったかの記録です。

関連：[compatibility](compatibility.md) · [compatibility-notes](compatibility-notes.md) · [todo](../todo.md) · [文書の目次](README.md#文書の目次)

文書がページやマニュアルを手に入らないとしているところについて、どこを探したかの記録をこのファイルに残します：試したフォルダー、ミラー、URL、その応答、日付です。結論は [compatibility.md](compatibility.md) と [compatibility-notes.md](compatibility-notes.md) にあり、ここの各節は、それが属する段落からリンクしています。

<a id="mf-pointer-dereferencing"></a>

## Micro Focus：Pointer Dereferencing（10.0）

**2026-12-20 に見つかりました。** docs.rocketsoftware.com の Visual COBOL 10.0 の英語の Language Reference（map zDdr5T1zcWtSWe2Dz9ygsA）が新しい ID でこれらのページを載せています。`reference/micro-focus/visual-cobol-10.0-en/` に保存しました：

- Pointer Dereferencing、la9sNSuv1cVrJ577_SFSKA；
- Pointer Examples、SxqxYvQ3NfNo9YB4zwNvCw；
- USAGE、orn0QZ4XgkL2ETAB_kfGIw（`POINTER [TO] typedef-name-1` あり）。

以下の GUID の ID による検索の記録はそのまま残します。

ページ Pointer Dereferencing（Visual COBOL 10.0 の GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57）とその例（GUID-306D5973-D080-423C-BF41-DB8904EA732E）は見つかりませんでした（2026-12-17）。docs.rocketsoftware.com が後から加えた 11.0 と 12.0 の英語のページには同じページがあります：Pointer Dereferencing（WoWFAJ7zUmUivFsBpzWUHQ、6fVuN8Enwj7ZJXsKAYELdw）と Pointer Examples（TXACSCyXTfcHj4Y~n1B~~A、qqNOPpe~Z704NBM_GMmKGw）。2026-12-18 に読みました。10.0 のページは今も手に入りません。結論：[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)。

- `reference/micro-focus/` の 55 のフォルダーにも、Visual COBOL と Enterprise Developer 10.0、11.0 の日本語ヘルプ全体の目次（`toc.tsv`）にもありません。
- amc の VC100、VC110、ED100、ED110 は 404 です。
- microfocus.com（www、www なし、origin-www、パス vc100、vc110、ed100）は 404 か 444 で、自動取得には 403 です。
- 10252761.microfocus.com はもう名前解決できません。
- Wayback Machine には 39 の URL のどれも保存がありません。
- docs.rocketsoftware.com には 2026-12-17 の時点でページがありませんでした。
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

<a id="mf-functions-level-9"></a>

## Micro Focus：レベル 9 の組み込み関数

HP が MPE/iX 5.0 のために再印刷した言語リファレンスを見つける前に調べたもの（2026-12-17）。結論：[compatibility.md](compatibility.md#プログラムの実行)。

- ここにある本（Server Express 4.0 SP2、Object COBOL 4.1、DG/UX 向け COBOL 4.0.5 の変更記録。その V3.1 と V3.2 の節は関数を挙げず、それらの版の Getting Started の本を参照している）。
- amc.rocketsoftware.co.jp のマニュアルと、Wayback Machine でのそのサイト全体（Net Express 4.0 と Server Express 2.2 より古いものはない）。
- archive.org。"Micro Focus COBOL for DOS, Windows and OS/2"（1993）は借りることしかできず、本文は示されない。
- Microsoft COBOL 4.5 と 5.0 のディスク。
- dos-help.soulsphere.org の Microsoft COBOL 5.0 のヘルプはレベル 8。
- bitsavers に Micro Focus のフォルダーはない。

<a id="mf-functions-13-15"></a>

## Micro Focus：レベル 13 から 15 の組み込み関数

レベル 13 から 15（Net Express 5.1 WrapPack 2 から 6.0 SP1、Visual COBOL R1）の組み込み関数の一覧は見つかりませんでした（2026-12-20）。結論：[compatibility.md](compatibility.md#プログラムの実行)。これらのレベルは、レベル 12 と 16 がともに持つ 56 の関数を持つものとしたままです。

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

<a id="hitachi-functions"></a>

## Hitachi：標準仕様編と関数の名前

「COBOL2002 言語 標準仕様編」は見つからず、挙げられた以外の関数を名前で示すマニュアルもない。結論：[compatibility.md](compatibility.md#プログラムの実行)、`HITACHI` の関数。

標準仕様編を探した（2026-12-17）：

- itpfdoc.hitachi.co.jp の 3021-3-604（-00 から -70）、3020-3-D44（A0 から Z0 と 10 から 60）および 4010-1J-804（-10 から -30）の PDF にはどれもなかった。
- ユーザーズガイド（3020-3-D62）と使用の手引（3000-3-D08、3021-3-602-30 と -40）の関数のページ。
- NDL Search には「COBOL2002解説」だけがあり、CiNii Books には何もない。

関数の名前をもう一度探した（2026-12-18）：

- 使用の手引 手引編 3021-3-602-50。
- itpfdoc.hitachi.co.jp の HTML マニュアル、使用の手引 操作編（3021-3-603-40）、操作ガイド（3021-3-601-60）、Cosminexus連携機能ガイド（3021-3-606-50）の全ページ。
- 3021-3-604（-00 から -80）と 3020-3-D44 の HTML 版、どちらにもない。
- Hitachi の ISO 規格のページ（`function_iso.html`）は 2014 年の `TRIM` だけを挙げる。
- これら以外の関数は挙げられていない。

もう一度探した（2026-12-18）：

- ここにある拡張仕様編の古い版（3020-3-D45-Q0、01-02 から 03-05 向け、および 3021-3-605-40 と -50）と使用の手引 3021-3-602-30 の全文：ほかの名前はない（25.5.5 の `NCHARPOS` はデータ項目）。

<a id="hitachi-opentp1"></a>

## 日立：OpenTP1 の CALL インタフェース

**2026-12-21 に見つかった。**OpenTP1 Version 7 の COBOL 言語編と TCP/IP のプロトコル編に、すべての呼び出しが説明されている。必要なものに欠けはなかった。結論：[input.md](input.md#opentp1)。

- `reference/hitachi/` には OpenTP1 のマニュアルがなく、COBOL2002 の言語と使用の手引だけがあった。
- OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編、3000-3-D55-A0（2024 年 4 月、TP1/Server Base 07-60）：HTML ページ PCBL0001 から PCBL0216 が https://itpfdoc.hitachi.co.jp/manuals/3000/30003D55A0/ にあり、同じ場所の PDF `A03D55A0.PDF` を `reference/hitachi/3000-3-d55-a0.pdf` としてローカルに保存した（SHA-256 89d458db0a52a0ea8df45f7d03876f7cf85890433d18dbd2b3209e0b562c58d5）。
- 同じサイトの古い版：3000-3-D55-90（2023 年 7 月、`30003D5590/A03D5590.PDF`）、3000-3-D55-50（`30003D5550/c3D5550.PDF`）、2010 年の英語版 3000-3-D55-30(E)（`30003D5530e/PCBL0001.HTM`）。引用するのは最新の日本語版。
- COBOL 言語編は `CBLDCMCF` の `SEND`、`REPLY`、`SENDRECV`、`SENDSYNC`、`RECVSYNC`、`RESEND` の形式をプロトコル編に委ねている（PCBL0088）。見つかったもの：OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編、3000-3-D70-50（2024 年 4 月）、HTML TCPI0001 から TCPI0217 が https://itpfdoc.hitachi.co.jp/manuals/3000/30003D7050/ にあり、PDF `A03D7050.PDF` を `reference/hitachi/3000-3-d70-50.pdf` としてローカルに保存した（SHA-256 e5f56a08144f69a45bd916540ef7e9ebae1494683a53612d17628472c954cbec）。AIX 版は `30003D7020/c3D7020.PDF`。
- 取得していないもの（そのプロトコルのプログラムだけが必要とする）：OSI TP などほかのプロトコル編、およびユーザサービス定義の文法がある OpenTP1 システム定義（各サービスのプログラムは記述で示す）。

<a id="invalid-zoned-search-terms"></a>

## IBM と Micro Focus：文字が数字でない数

IBM と Micro Focus がそのような数をどう扱うかを、2026-12-17 にウェブで調べた検索語。見つかったこと：[compatibility.md](compatibility.md#文字が数字でない数)。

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

## IBM：READ の後のレコード領域の残り

`READ` がレコード領域より短いレコードを返した後、領域の残りのバイトに何が入るかは、IBM のマニュアルにもサポートページにも書かれていない。触れているものはすべて未定義（undefined）としており、1983 年の OS/VS COBOL から Enterprise COBOL 6.4 まで変わらない。したがって `run.files.rest-of-area = "undefined"` はそのまま。2026-12-22 に調査（T0107）。

決定：これらのバイトを使うプログラムは引き続き拒否する。範囲を広げた調査と下の 14 本の NIST プログラムの確認の後、2026-12-22 にユーザーがそう決めた。どのプログラムも、これらのバイトで PASS か FAIL を決めてはいない。

- ANSI X3.23-1985、READ の一般規則 13（p. VII-47）。
- ISO/IEC FCD 1989:2001、B.2 の 39（p. 701）と、ISO/IEC CD 1.2 1989:20xx（2009）、A.2 の 42（p. 728）：明示的に未定義。

マニュアルの記述（各版の Language Reference の READ に同じ文がある）：

| マニュアル | ページ | 記述 |
| --- | --- | --- |
| IBM VS COBOL for OS/VS、GC26-3857-3（1983） | p. 148 | "only those data items within the range of the current record are replaced; data items stored beyond that range are undefined" |
| COBOL for VSE/ESA 1.1 Language Reference、SC26-8073-02 | p. 295 | 同上 |
| COBOL for OS/390 & VM 2.2 Language Reference、SC26-9046-04 | p. 344 | 同上 |
| Enterprise COBOL 3.2、SC27-1408-01；3.4、SC27-1408-03；4.1、SC23-8528-00；4.2、SC23-8528-01 | pp. 351、402、415、424 | 同上（"Multiple record processing"） |
| Enterprise COBOL 5.2、6.1、6.2、6.3 | pp. 404、359、379、401 | 同上、さらに "When a shorter record is read, the content of the remaining record area is undefined" |
| Enterprise COBOL 6.4、SC27-8713-03 | p. 426 | 同上、最後の 10 バイトが "?" の例つき："The "?" characters are undefined characters in input area" |
| Enterprise COBOL 6.4、SC27-8713-03 | p. 429、"READ statement notes" | "the portion of the record area that is to the right of the last valid character read is undefined"；READ が失敗した後は "the contents of the associated record area ... are undefined" |
| COBOL/400 V3R0M5 Reference；ILE COBOL 7.3 Language Reference、SC09-2539-09 | pp. 328、384 | OS/VS COBOL と同じ |

同じことを述べている他の IBM 資料：

- Enterprise COBOL 6.4 Programming Guide、SC27-8714-03、"VLR"（p. 423）：同じ文。VLR(STANDARD) ではプログラムは "can add code to test for FS=04 to avoid accessing undefined data in a record"。
- 同じガイドの "Optimizing buffer and device space"（p. 10）：ファイルが EXTERNAL でも SAME RECORD AREA の中でもなく、AWO でコンパイルされていなければ "the data in the record area is not guaranteed to be accessible by the program (storage undefined)"。
- Enterprise COBOL 6.4 Migration Guide、GC27-8715-03、"Variable length records - wrong length READ"（p. 204）：1985 年規格を引用し（"the portion of the record area which is to the right of the last valid character read is undefined"）、VS COBOL II、COBOL/370、COBOL for MVS & VM はこの論理（状態 04）を実装していた（特定の APAR 修正を適用したものを除く）と述べる。
- 技術情報 swg21242182 "ABEND0C4 When MOVING Fixed Area from FD After READ of Variable-Length Record"（Enterprise COBOL 3.4 から 4.2、COBOL for OS/390 & VM、COBOL for VSE/ESA）：公開されているのは要約だけで、残りは IBM のログインが必要。
- 技術情報 swg21515326 "Excess CPU Usage When Using READ ... INTO on Variable-Block (VB) QSAM Files"：`READ ... INTO` は読んだレコードを "from the file buffer to the work area. Then the remainder of the work area is padded with blanks"。これは INTO の項目の話でレコード領域ではなく、Cobaltite の動作と一致する。
- 唯一の例外は行順次ファイルで、空白になる（Programming Guide 6.4 第 11 章 "Reading records from line-sequential files"；規則に反映済み）。

調べたが見つからなかったもの：

- `reference/ibm`：すべての Language Reference と Programming Guide（4.2 から 6.4）、6.4 Migration Guide、COBOL/400、ILE COBOL：どれも "undefined" のみ。
- publibfp.dhe.ibm.com：`igy3lr10.pdf`（3.2）、`igy3lr30.pdf`（3.4）、`igy3lr40.pdf`（4.1）、`igylr205.pdf`、`igypg205.pdf`、`igymg202.pdf`（COBOL for OS/390 & VM 2.2）を取得（HTTP 200）；public.dhe.ibm.com `s390/zos/vse/pdf3/manuals/sc268073.pdf` と `sc268072.pdf`（COBOL for VSE/ESA）："undefined" のみで、ガイドはレコード領域の残りに触れていない。
- bitsavers（mirrorservice.org）`pdf/ibm/370/OS_VS/cobol/`：GC26-3857-3 を取得。このフォルダーに VS COBOL II と COBOL for MVS & VM のマニュアルはない。`pdf/ibm/370/DOS_VS/cobol/` は DOS/VS COBOL の本だけ。
- VS COBOL II Application Programming Language Reference（GC26-4047）と COBOL for MVS & VM Language Reference（SC26-4769）：IBM のサーバーにも bitsavers にもない。SC26-4769-04 は Scribd へのアップロードしかなく、プログラムでは取得できない。
- IBM Support：APAR PH17873（SAME RECORD AREA の中の可変長ソートレコードが 4 バイトずれる）は不具合の話で、領域の残りとは関係ない。"COBOL for OS/390 & VM documentation library" のページから上記の PDF のリンクを得た。
- Wayback Machine：`web.archive.org/web/2012/http://www-01.ibm.com/support/docview.wss?uid=swg21242182` と `www-1` のホストは 404、`www.ibm.com` のものは IBM のログインページへ転送、CDX 検索は "Temporarily Offline"。
- Web 検索："VS COBOL II" "Application Programming Language Reference" GC26-4047；"COBOL for MVS & VM" "Language Reference" SC26-4769；IBM Enterprise COBOL READ variable-length record shorter remaining bytes record area technote。

### 範囲を広げた調査（T0129）

COBOL のマニュアルの外にも、これらのバイトを定める資料はない。規格はこれを明示的に未定義（explicitly undefined）とし、処理系定義（implementor-defined）とはしていないので、IBM が文書化する必要はない。QSAM と VSAM はレコードを移すか、バッファー内のレコードを指すだけである。これらのバイトに触れる 14 本の CCVS85 プログラムも、どれもそれで PASS か FAIL を決めてはいない。`run.files.rest-of-area = "undefined"` はそのまま（上の決定）。2026-12-22 に英語、日本語、ドイツ語、フランス語、中国語で調査（T0129）。

規格：

- ANSI X3.23-1985（FIPS PUB 21-2）、Sequential I-O、READ、一般規則 13（p. VII-47）："the portion of the record area which is to the right of the last valid character read is undefined"（スキャンの読み取りでは "to be right"）。
- 同じ規格の "Undefined Language Element List" の (14)（p. XVII-97）："The contents of any data items which lie beyond the range of the current data record are undefined at the completion of the execution of the READ statement." これが指すのは READ の一般規則 6（p. VII-45：複数のレコード記述が一つの領域を共有する）で、規則 13 ではない。1985 年の一覧に規則 13 を引く項目はない。1.6 節（p. I-9）：そうした状況を許すプログラムも "may nevertheless be a conforming program, although the resultant execution is not defined by Standard COBOL"。
- ISO/IEC FCD 1989:2001、14.10.29 READ の一般規則 13（p. 504）と、B.2 "Undefined language element list" の 39（p. 701）。この項目は一般規則 13 を直接引いている。処理系が文書化すべき B.1（implementor-defined の一覧）にはない。
- ISO/IEC 1989:20xx CD 1.2（2009 年、2014 年版の草案）、14.9.29 READ の一般規則 13（p. 535）と A.2 の 42（p. 728）。この項目は一般規則 13 を直接引いている。A.1 にはない。3.4 節（p. 7）："the resultant execution is not defined by standard COBOL"。
- ISO/IEC 1989:2014 と 2023：ここにあるのは見本（目次）だけで、本文は ISO の販売品。

CCVS85 自身：IBM の規則でこれらのバイトを使う 14 本のプログラムは、どれもそれで PASS か FAIL を決めてはいない。使われるのは、情報テスト、比較されないコピー、より短い項目への MOVE、どちらの状態でも合格とするテストの `REWRITE` のいずれかである。2026-12-22 に `../koopa/testsuite/cobol85` で確認。数字は `.CBL` ファイルの行番号。

| プログラム | これらのバイトが PASS/FAIL を決めるか | 行 |
| --- | --- | --- |
| SQ107A | いいえ：情報テスト。`IF SQ-VS7-RECNO` は注記 "MAXIMUM RECORD SIZE WRITTEN" か "NO DEFINITE CONCLUSION POSSIBLE" を選ぶだけ | 節 637–703；IF 649、669、691 |
| SQ218A | いいえ：同じ情報節（`SQ-VS6-RECNO`）。0001 節は短いレコードの先頭 120 バイトしか見ない（489–496） | 628–694；IF 640、660、682 |
| SQ219A | いいえ：同上 | 631–697；IF 643、663、685 |
| SQ220A | いいえ：同上（`SQ-VS7-RECNO`） | 649–715；IF 661、681、703 |
| SQ221A | いいえ：同上 | 646–712；IF 658、678、700 |
| SQ222A | いいえ：同上 | 630–696；IF 642、662、684 |
| SQ223A | いいえ：同上 | 640–706；IF 652、672、694 |
| SQ224A | いいえ：コピーだけ。READ のたびに `MOVE SQ-VS7R1-FIRST TO VAR-RECORD-18-2048` が 2048 文字すべてを写す。テストが比べるのは `RECORD-LENGTH` と件数だけ（490）。コピーは `READ ... INTO`（504）で上書きされ、比較されない | 484–493、504 |
| IX105A | いいえ：情報テスト。短いレコード KEY00010、KEY00100、KEY00071 の後、`IF REC-NUMBER-1B/2B/3B` は COMPUTED-A と SHORT-SW を設定するだけで、注記は "INFO ONLY-SEE PROGRAM"。SHORT-SW は文言を選ぶだけ（579–581、717–721、860–864）。PASS のテストは長いレコードを読む（574、712、802、855） | 536–552、676–692、819–835 |
| RL106A | いいえ：情報テスト。短いレコード 10、5、6、2 の後、`IF REC-NUMBER-4B/5B/6B` は COMPUTED-A を "FIXED LENGTH RECORDS" にするだけ。PASS のテストは長いレコード 7 と 12 を読む（755、804） | 570–587、660–691、769–791 |
| IX217A | いいえ：コピーだけ。短いレコード 26–50（200 文字）の後の `MOVE IX-VS1R1-F-G-240 TO FILE-RECORD-INFO (1)` で、201–240 バイト目が ALTERNATE-KEY2 と FILLER に入る。テストが比べるのは `XRECORD-NUMBER` だけ（662、672） | 655–675 |
| IX121A | いいえ：書き出すだけ。240 文字のレコードを 5 回 READ した後、`REWRITE IX-VS2R1-F-G-280` が 280 文字を書き、そのうち 241–280 は一度も設定されていない。テストは状態 00 でも 44 でも合格（743–746）で、ファイルはその後読まれない | 734–756 |
| RL207A | いいえ：より短い項目への MOVE。レコード 1–10 は 120 文字（RL206A 407–418）で、`MOVE RL-FD1R1-F-G-140 TO FILE-RECORD-INFO-P1-120 (1)` はその分しか使わない。より長い MOVE（701、747、793、856、919）が読むレコードは少なくとも同じ長さ。948–1062 には到達しない（947 で CCVS-EXIT へ飛ぶ）。[compatibility.md](compatibility.md) の MOVE の規則以降は実行される | 444、521、657 |
| RL209A | いいえ：より短い項目への MOVE。レコード 1–250 は 120 文字。テストは `XRECORD-NUMBER` を比べる（448）。MOVE の規則以降は実行される | 438 |

したがって 12 本は引き続き拒否され、RL207A と RL209A は実行される。

SQ224A がレコード領域の残りを使う理由：レコードを最大の長さの項目一つ `SQ-VS7R1-FIRST PIC X(2048)`（74 行目）で記述し、読むときはその項目全体を作業用のコピーへ MOVE する。437 行目の書き出しの逆である。`MOVE` は送り出し側の全文字を取るので、最初の 18 文字のレコードでは、READ が与えていない 2030 バイトを取る。

情報テストが問うもの：短いレコードを書いたとき、処理系がレコード領域全体を書くかどうか。SQ107A は節の中でそう述べている（"THIS SECTION CHECKS IF THE ENTIRE RECORD AREA IS WRITTEN ON THE MASS STORAGE DEVICE WHEN A SHORT RECORD IS WRITTEN"）。バイトがあれば RL106A は "FIXED LENGTH RECORDS"、IX105A は "LONG RECORD CREATED" を印字する。どちらの結果も受け入れられる。

- CCVS85 User Guide 2.0 版（1986 年、NTIS PB89151310、161 ページ）：National Technical Reports Library には要約しかなく、本文はない。

COBOL の下のデータ管理（z/OS DFSMS）：

- z/OS 2.1 DFSMS Using Data Sets、SC23-6855-02、第 21 章 "Queued Access Method"（p. 348）："Move Mode. The system moves the record from a system input buffer to your work area"；"Locate Mode. The system does not move the record. Instead, the access method macro places the address of the next input or output buffer in register 1." p. 352："the record address returned from the most recent GET macro remains valid until you issue the next GET"。短いレコードの後ろのバイトには触れていない。
- z/OS 2.1 DFSMS Macro Instructions for Data Sets、SC23-6852-01、GENCB--RPL の AREA（p. 46）："a work area to and from which VSAM moves a data record"（OPTCD=MVE）、OPTCD=LOC では "the address of a data record within the I/O buffer"。作業域の残りには触れていない。
- COBOL がどちらを使うか：COBOL for OS/390 & VM 2.2 Programming Guide（SC26-9049-05、p. 12）と Enterprise COBOL 4.2 Programming Guide（p. 13）："The APPLY-WRITE ONLY clause can cause input files to use a record area rather than process the data in the buffer." 6.4 のガイド（p. 10、上述）も同じで、SYSADATA の記号レコードには "Locate mode" フラグがある（Table 139、p. 935）。したがって入力ファイルは通常バッファー内で処理される。短いレコードの後ろのバイトがバッファーのその位置にあるものになるというのは、6.4 のガイドの "storage undefined" からの私たちの推論であり、そう述べたマニュアルはなく、これらのバイトを記述した文書もない。
- Enterprise COBOL 6.4 Performance Tuning Guide、SC27-9202-02（"AWO" p. 16、"Using QSAM files" p. 57、"QSAM buffers"）：速度とバッファーの位置の話だけ。
- Enterprise COBOL 6.4 Programming Guide の "File-definition (FD) storage"（p. 592）：プログラムを呼ぶたびに FD のストレージは "is allocated and available in its last-used state"。呼び出しの話で、READ の話ではない。

Language Environment：

- Enterprise COBOL 6.4 Programming Guide の "Location of data areas"（p. 41）：RENT プログラムの FD レコード領域をどこに割り当てるかは DATA オプションと HEAP 実行時オプションで決まる。位置の話だけ。
- LE の STORAGE 実行時オプション（z/OS LE Programming Reference、`ceea500/clstora.htm`、検索で発見。ibm.com/docs は curl に 403 を返す）は、ヒープの割り当て時や解放時の値を決める。Migration Guide 6.4 は、場合によって（スパンレコードのファイル）WORKING-STORAGE を初期化できないと述べる。どちらも READ には触れていない。

同じ IBM マニュアルの他の言語版（IBM Docs 6.4、`rlpsreada.html` と `rlpsreade.html` を WebFetch で読んだ。PDF の `ibm.com/docs/{ja,de,fr,zh}/SS6SG3_6.4.0/pdf/lrmvs.pdf` は 403）：

- 日本語："短いレコードが読み取られると、残りのレコード域の内容は未定義になります。" 日本語の PDF も同じ：Enterprise COBOL 6.1 言語解説書、SC43-3031-04（publibfp `c4330314.pdf`）、pp. 450、451、454；Enterprise COBOL 3.1 言語解説書、SC88-9117-00（`c8891170.pdf`）、p. 372："この範囲を超えて格納されているデータ項目は定義されていません。"
- ドイツ語："Datenelemente, die außerhalb dieses Bereichs gespeichert sind, sind nicht definiert."；"Das "?" Zeichen sind nicht definierte Zeichen im Eingabebereich."；READ の注意事項："der Teil des Satzbereichs, der sich rechts vom letzten gültigen gelesenen Zeichen befindet, nicht definiert"。
- フランス語："la partie de la zone d'enregistrement située à droite du dernier caractère valide lu n'est pas définie."；"Le "?" sont des caractères non définis dans la zone de saisie."
- 中国語："读取较短的记录时，未定义其余记录区域的内容。"；"如果读取的当前记录的长度小于 file-name-1的记录描述条目指定的最小大小，那么未定义上次读取的有效字符右边的记录区域部分。"

APAR とその他の IBM のページ（どれも不具合か別の話題）：

- APAR PI95094（Enterprise COBOL 6.2、2018 年）："Extraneous garbage characters are seen in the output after a READ INTO of a variable length file"。INTO の項目が最大レコードより長い場合の、INTO の埋め方に関するコンパイラーの不具合で、修正済み。レコード領域の話ではない。
- APAR PH08300 と PH19230（6.2、6.3）：SAME RECORD AREA の中の可変長ソートレコードが 4 バイトずれる。PH60896（6.4）：可変長ソートファイルの RETURN で予期しない文字が出る。いずれも不具合。
- APAR PI63286（V5）：PIC X(1) の連絡節項目を越えた参照。ファイルの話ではない。
- IBM Ideas COBOLVUE-I-60：V5.1 は長さの合わない読み取りに状態 04 を返す。互換スイッチは 5.1.1 の 2014 年 9 月の PTF で提供済み。内容には触れていない。
- COBOL Set for AIX Programming Guide（SC26-8423-03）と日本語の COBOL for AIX 3.1 プログラミング・ガイド（SC88-5744-00）：該当なし。

フォーラム（手がかりとしてのみ）：

- IBM-MAIN（listserv.ua.edu）：アーカイブの検索にはログインが必要。
- Broadcom のナレッジ記事 53830（Easytrieve で、IBM COBOL ではない）：バッファーはクリアされないので、短いレコードでは前のレコードのバイトが見える。他社製品なので IBM COBOL の証拠にはならない。
- 検索で見つかった tek-tips と community.ibm.com のスレッド：IBM の文書は引用されていない。

Web 検索：DFSMS Using Data Sets QSAM GET move mode locate mode "work area" variable-length record；Enterprise COBOL 言語解説書 READ ステートメント 短いレコード 残りのレコード域 未定義；"Mehrere Sätze verarbeiten" OR "Satzbereich" READ Enterprise COBOL "nicht definiert"；ibm.com/docs cobol-zos 6.4 "Multiple record processing" "undefined characters in input area"；IBM-MAIN COBOL READ variable length record short record "record area" garbage locate mode buffer；Language Environment STORAGE heap_alloc_value COBOL FD record area；"COBOL for AIX" OR "COBOL for Linux on x86" Language Reference READ "remaining record area"；"VS COBOL II" "Application Programming Guide" SC26-4045（見つからず）；CCVS85 "NO DEFINITE CONCLUSION POSSIBLE" user guide。

`reference/ibm/` に保存（README と SHA256SUMS への登録は別タスク）：`zos-2.1-dfsms-using-data-sets-sc23-6855-02.pdf`（publibfp `dgt3d402.pdf`）、`zos-2.1-dfsms-macro-instructions-for-data-sets-sc23-6852-01.pdf`（publibz `dgt3d501.pdf`）、`enterprise-cobol-6.1-language-reference-ja-sc43-3031-04.pdf`、`enterprise-cobol-3.1-language-reference-ja-sc88-9117-00.pdf`、`enterprise-cobol-6.4-performance-tuning-guide-sc27-9202-02.pdf`（`igy6tg40.pdf`）、および `support/apar-PI95094.html`、`apar-PH19230.html`、`apar-PH08300.html`、`apar-PH60896.html`。

<a id="mf-xml-extensions"></a>

## Micro Focus：XML 拡張のコピーブック

`lixmlall.cpy`、`lixmlrpl.cpy`、`lixmldef.cpy` の本文も xmlif のエントリ ポイントも何も示されない。結論：[compatibility.md](compatibility.md#xml-と-json)。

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

Micro Focus の `XML PARSE` と `XML GENERATE` の四つの未決点（ネイティブ コードでの `XMLSS` の参照、`hex.` 要素の文字の大文字小文字、空の要素、受取り項目が各国語でないときの宣言と `xml` で始まる名前）を決めるものは何もない。結論：[compatibility.md](compatibility.md#micro-focus-の-xml)。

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

<a id="xml-json-registry"></a>

## XML と JSON：登録簿の点

IBM の XML のページは、`DECIMAL-POINT IS COMMA` のとき `XML GENERATE` がどの小数点を書くかを示していないので、小数のある数値は拒否のままです（`UXJ010`）。結論：[unspecified-behaviour.md](unspecified-behaviour.md#登録済みの点)。

調べたところ（2026-12-24）：

- Enterprise COBOL 6.4 の Language Reference（`reference/ibm/enterprise-cobol-6.4-language-reference.pdf`）：`XML GENERATE` とその「Operation of XML GENERATE」（479–488 ページ）はこの句に触れていません。`JSON GENERATE` は、小数点は「regardless of whether the DECIMAL-POINT IS COMMA clause is specified」ピリオドだとしています。
- Enterprise COBOL 6.4 の Programming Guide：第 38 章「Producing XML output」（663–676 ページ）は、この句にも小数のコンマにも触れていません。

この領域のほかの点は、記録済みの検索によります：[XML の四つの未解決点](#mf-xml-four-points)、および [compatibility.md](compatibility.md#xml-と-json) の「XML と JSON」「Micro Focus の JSON」「Micro Focus の XML」の節。

<a id="mf-copy-formats-icons"></a>

## Micro Focus：COPY の形式 2 から 4 の方言アイコン

形式 2 から 4 の `COPY` の枠もアイコンも見つかりませんでした。結論：[compatibility.md](compatibility.md#ソース中のオプション)。

ここにあるマニュアルのほかに調べたもの（2026-12-17）：

- ウェブで、"Micro Focus COPY statement PREFIXING Hitachi format 2 dialect icon" と "Micro Focus COBOL COPY DISJOINING JOINING Fujitsu syntax directive"。
- 見つけた microfocus.com のページはスクリプトで埋められるもので、ダウンロードしても何も表示しません。
- Wayback Machine はオフラインでした。

<a id="mf-directives-13-15"></a>

## Micro Focus：レベル 13 から 15 の指令の一覧

レベル 13 から 15（Net Express 5.1 WS2 から 6.0 SP1、Visual COBOL R1）の指令の一覧は見つかりませんでした。結論：[compatibility.md](compatibility.md#ソース中のオプション)。

Wayback Machine で（その CDX、2026-12-17）：

- `sx50` と `sx40sp2` には `cy…` ページがありますが、`cyadir.htm` はありません。
- `sx40` と `sx60` は目次のみ（`cytocc.htm`、および `sx40` の `cypubb.htm`）。
- `nx31`、`nx40`、`nx51`、`nx60`、`sx40sp1` には何もありません。
- supportline.microfocus.com の `nx50` と `sx51` は "Temporarily Offline" と回答しました。

<a id="mf-ms-web-search"></a>

## Micro Focus：指令 MS

`UPDATE` のない数値項目、`FROM` と `TO` の併用、`BACK` と `FORE`、あるいは `COMP-0` を変えるものについては何も見つかりませんでした。結論：[compatibility.md](compatibility.md#ソース中のオプション)、指令 `MS`。

2026-12-17 にウェブで調べた：

- `Micro Focus "MS" directive ACCEPT numeric field without UPDATE spaces initial display "Microsoft COBOL"`（Visual COBOL 2.3 から 6.0 の HRLHLHDMSO01U909、Reuze 6.0 の lhdmso01、Mainframe Express 2.5 の atamso、いずれも同じ語）。
- `Micro Focus ACCEPTREFRESH screen section field FROM and TO "USING" ACCEPT directive`（2.3 から 4.0 の HRCDRHCDIR10 と Reuze の rhcdir10、`USING` と `TO` だけ）。
- `COBOL "DISPLAY" "WITH BACK" "FORE" color Microsoft COBOL OR "Micro Focus" screen BACK FORE phrase`（`BACKGROUND-COLOR` と `FOREGROUND-COLOR` だけで、Micro Focus、ACUCOBOL-GT、isCOBOL のもの）。
- `Micro Focus "COMP-0" "S9(5)" OR "S9(4)" "Microsoft COBOL" USAGE two-byte signed binary MS directive`（3.0 から 9.0 の HRLHLHDMSO01U906、`S9(4)`）。
- 変わったものはありません。

<a id="mf-noans85-iso2002"></a>

## Micro Focus：NOANS85 と ISO2002 のファイル状態

`NOANS85` と `ISO2002` が与えるファイル状態を述べるページはありません。結論：[compatibility.md](compatibility.md#ソース中のオプション)。

2026-12-17 にもう一度調べ、これ以上のものは見つかりませんでした：

- Server Express 4.0 SP2（fhscod、emfsta、fhfsta）、1.0 と 2.0、および Object COBOL 4.1 の状態の表。ANSI'74 の列は 14 と 30 以降で空です。
- Net Express 5.0 の VS COBOL II の章（lhdvsc01）。コードを挙げるだけです。
- ウェブ（microfocus.com、Rocket コミュニティ）。`NOANS85` を "ANSI'74" と "file status" とともに、`ISO2002` を `RETURNING` と "file status" とともに検索しました。

<a id="mf-refused-directives-web"></a>

## Micro Focus：本の説明が足りないために拒否する指令

2026-12-17 に、`COBFSTATCONV`、`HOSTFD`、`INDD`、`OUTDD`、`BS2000`、`SWITCH-TYPE"3"`、`ARITHMETIC"OSVS"`、`PERFORM-TYPE"MVS"`、`RTNCODE-TYPE`、`DPC-IN-DATA` をウェブで検索しました。見つかったことと結論：[compatibility.md](compatibility.md#ソース中のオプション)。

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

[tools/mf-manuals](../../tools/mf-manuals/README.md) のダウンロードは終わりました。Wayback Machine にはこれらの本のほかの部分はありません。取ってきた本は、まだわからない実行時の規則（[semantic-rules.md](semantic-rules.md#実行時の規則)）について新しいことを何も書いていません。一つの版で数が一つ違うだけです。2026-12-21 に確かめました。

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

<a id="mf-cobsql"></a>

## Micro Focus：COBSQL、コンパイラが動かすプリコンパイラ

`PREPROCESS(cobsql)` が Pro\*COBOL とどう動くかはマニュアルに書かれており、未記載は数点だけです。2026-12-21 と 2026-12-22 に探しました。結論：[compatibility.md](compatibility.md#cobsql-of-micro-focus)。

探した場所：

- `reference/micro-focus/`：COBSQL のページは Visual COBOL と Enterprise Developer の全バージョン（3.0 から 12.0、日本語と英語）、日本語の Enterprise Developer 2.1 から 2.3、Net Express 3.0 から 5.1、Server Express 2.0 から 5.1、Object COBOL 4.1 にあります。リファレンスのノードの英語ページ（PREPROCESS(cobsql)、COBSQL のオプション、CSQL のメッセージ）はもとからありました。
- COBSQL の章全体が 1 ページ（`BKDBDBCSQL`）にあるのは日本語の Enterprise Developer 2.1 から 2.3 だけです。3.0 からは章が複数のページに分かれており、それらはダウンロードしていませんでした。
- docs-be.rocketsoftware.com の bundle `visualcobolvs_ug_120`（Visual COBOL 12.0 for Visual Studio）：2026-12-22 に `/api/bundle/<bundle>/page/<page>` で章の 13 ページを取得し、`reference/micro-focus/visual-cobol-12.0-en/` に保存しました（`sources.tsv`）。ページは COBSQL (Known Issues)、COBSQL、Setting the COBSQL Preprocessor and Compiler Directive Options、Building COBSQL Applications、Troubleshooting、Using the CP Preprocessor、Oracle Considerations、Migration and Development、Oracle 8 and Rocket COBOL、Database Access Preprocessors、Migrating Pro\*COBOL Applications to OpenESQL with ADO.NET、COBSQL の SQLCA の 2 ページです。
- Oracle：Pro\*COBOL Developer's Guide 26ai（G44201-03、付録 F.1.4 "The COBSQL Command"）、Pro\*COBOL Getting Started, Releases 9.2 and 1.8.77 for Windows（A96113-04、2-3 と 2-4）、Programmer's Guide 10.2（3-12）と 26ai（3.5、失敗したプログラムのトランザクションはロールバックされる）。
- 経緯：Object COBOL 4.1（1996、`fhorac.htm`、"Interface to Oracle DBMS"）がすでに COBSQL を指しています。Server Express 2.0 の COBSQLTYPE は ORACLE、SYBASE、INFORMIX-NEW で、Server Express 4.0 SP2 で ORACLE8 が加わりました。
- GnuCOBOL（cobc 3.2、2026-12-22 に計測）：`$SET X=1` と `$SET CSQLT=ORA NOSEG` は `-std=default` でも `-std=mf` でも "syntax error, unexpected =" となり、何もコンパイルされません。そのため GnuCOBOL でも `$SET` の `NAME=value` は拒否します。

書かれていないこと：

- `$SET` に UNIX の例の `==` を書けるか（`cob -C "p(cobsql) csqlt==ora …"`）。`==` は `cob` のコマンド行にしか出てきません。今は拒否します。
- `$SET` の Pro\*COBOL オプションと、コマンド行や `pcbcfg.cfg` のオプションとの順序：比べているページはありません。
- COMP から COMP-5 への既定の変換が Pro\*COBOL のオプション COMP5 によるか。MAKESYN のページは述べず、KEEPCOMP のページは `comp5=yes` を挙げ、CP のページは `comp5=yes` なら MAKESYN が SQLCA を変換すると述べています。DECLARE_SECTION と MODE=ANSI にもより、これらは変換を Declare Section に限ります（wsr1742952511382）。`comp5=yes` なら BINARY の項目も変換されます（znh1742952511316）。Oracle のガイドは COBSQL では MAKESYN が「自動的に指定される」と述べ（Pro\*COBOL 26ai、F.1）、MAKESYN のページ（fcx1742952535182）の、既定では MAKESYN も NOMAKESYN も指定されないという記述と合いません。COMP5 は台帳 T0069 で調べています。
- 入れ子のプログラム：Known Issues のページは受け付けないとしますが、同じバージョンの Migration and Development は Pro\*COBOL 8 に移す方法を述べています。
- CSTOP がないとき、異常終了で Micro Focus の実行時が何をするか：書かれていません。Oracle は失敗したプログラムのトランザクションをロールバックします（Pro\*COBOL 26ai、3.5）が、Cobaltite の各経路（Rust の ODPI-C、Java の JDBC、記述）がそうするかはテストしていないので、テストで確かめるまで CSTOP は拒否する予定です。

<a id="plsql-number-arithmetic"></a>
## PL/SQL：NUMBER の演算と Oracle Database Free 23.26 のエラー

Oracle AI Database 26ai Free（23.26.4）には、マニュアルに書かれていない、または書かれているのと違う振る舞いがあります。インタープリターはマニュアルに従い、マニュアルが黙っているところでは実測に従います。マニュアルが決めていて Oracle が違う動きをするケースには `oracle = false` を付けています（crates/cobaltite-plsql/tests/cases/number.toml）。

### すべてのエラーにある `Help:` 行

- エラーメッセージの末尾には必ず `Help: https://docs.oracle.com/error-help/db/ora-NNNNN/` の行があり、NNNNN はメッセージの最初の ORA 番号です。ODPI-C が返すメッセージに含まれ、先頭 70 バイトが届くなら SQLERRMC にも入ります（apps/cobaltite-cli/tests/oracle/plsql.cbl）。
- 確認したもの：PL/SQL Language Reference 23 第 3 章と第 12 章、Pro*COBOL Programmer's Guide 26（docs.oracle.com/en/error-help/db/ へのリンクだけ）、Database Reference 26 の `ERROR_MESSAGE_DETAILS`（付け加えるのは値の詳細で、ORA-01722 に対する ORA-03302 のようなもので、この行ではありません）。この行を説明するマニュアルはありません。
- Free 23.26.4 で `ALTER SESSION SET ERROR_MESSAGE_DETAILS = OFF` を試しましたが、この行は消えませんでした（2026-12-19）。
- インタープリターはリリース 23 と 26 でこの行を書きます。19 と 21 にはありません（[PL/SQL：リリース 19、21、23、26](#plsql-versions)）。RAISE_APPLICATION_ERROR のエラー -20000 から -20999 にはこの行がありません（実測）。

### 絶対値 1.0 × 10^126 以上の結果

- マニュアル：「If you specify an arithmetic expression whose value has an absolute value greater than or equal to 1.0 x 10^126, then Oracle returns an error」（SQL Language Reference 23、NUMBER Data Type、2-12。SQL Language Reference 26 も同じ。SQL Language Reference 21、NUMBER Data Type）。PL/SQL Language Reference 21・23・26 は違うことを言っていません：NUMBER Data Types、Arithmetic Operators、PLS_INTEGER and BINARY_INTEGER Data Types のどこにもこの範囲のことはありません。
- Free 23.26.4 での実測（2026-12-19）：
  - SQL：`SELECT 1e125*1e125 INTO X FROM dual` は ORA-01426 numeric overflow になります。
  - PL/SQL のローカル変数ではエラーになりません：`X := 1e125; Y := 100; X := X*Y;`、`9e125 + 9e125`、`1e125 / 1e-5` はそのまま続き、例外ハンドラーも動きません。1e126 以上になった値を演算に使うと結果がおかしくなります：`(1e125*10)/1e125` は 10 ではなく 1e126、`1e125*10.001` は 1e126 です。
  - ちょうど 1e126 は 1e125*10 の結果として得られます。しかしリテラル 1e126 はコンパイル時に PLS-00569 numeric overflow or underflow になり、指数が負の 1e-131 は 0 です。
- 決定（2026-12-19）：絶対値 1.0 × 10^126 以上の結果はマニュアルと SQL に合わせて ORA-01426 numeric overflow とします。ちょうど 1e126 は許します。そう書いたケースは `oracle = false` です。

### `**` のオーバーフローと小数指数

- 実測：オーバーフローする `X ** E`（2**1000、10**127、10**126）、`0**-1`、`(-1)**0.5` は ORA-06502 PL/SQL: value or conversion error です。`2**-1` と `2**2**3` はコンパイルできません（PLS-00103）：指数の位置には primary しか置けません。
- 小数指数は exp と ln で計算され、最下位桁まで正しく丸められません：Oracle では 2**0.5 は 1.41421356237309504880168872420969807855（2 の平方根は ...7857）、4**0.5 は 1.999...99、9**0.5 は 3.000...01 です。インタープリターは 220 桁の 10 進で exp と ln を計算し、NUMBER に丸めます（2**0.5 は ...7857、4**0.5 は 2、9**0.5 は 3。マニュアルの精度の範囲内）。ケースは小数点以下 30 桁に丸めます（docs/evidence.md、"PL/SQL：数値と数学の関数"）。
- 整数指数は二乗法で行い、積のたびに 100 進 20 桁に丸めます。

### 実測だけが根拠の規則

- 100 進 20 桁（10 進 40 桁）に、0 から遠い方へ四捨五入：1/3、2/3、1 + 5e-39 = 1.000...01、1 + 4.9e-39 = 1。積は先頭の 20 桁（100 進）を残します（123456789012345678901234567890123456789 * 12345）。
- アンダーフローは 0：1e-130/10 は 0。
- MOD(n, 0) は n。MOD の符号は n に従います。
- NUMBER(p,s)：SQL Language Reference 23 の表 2-2 のように 0 から遠い方へ四捨五入し、丸めた値が 10^(p-s) 以上なら ORA-06502 number precision too large。
- PLS_INTEGER：+、-、* は 32 ビットで行い、オーバーフローは ORA-01426。/ と ** の結果は NUMBER、MOD の結果は整数。PLS_INTEGER の範囲に収まる整数リテラルは PLS_INTEGER。NUMBER から PLS_INTEGER への変換は 0 から遠い方へ四捨五入し、範囲外は ORA-01426。SIMPLE_INTEGER は巻き戻り、NOT NULL（PLS-00218、NULL の代入は PLS-00382）。NATURAL、POSITIVE、SIGNTYPE は範囲外で ORA-06502（LR 23 第 4 章 表 4-3）。


<a id="plsql-datetime"></a>

## PL/SQL：Oracle Database Free 23.26 での日時と期間

インタープリターは SQL Language Reference 23（2-18 から 2-23、2-66 から 2-72）に従います。PL/SQL が違う動きをするところと、どのページも書いていないところは、Oracle AI Database 26ai Free 23.26.4 で実測しました（2026-12-19）。ケースは crates/cobaltite-plsql/tests/cases/datetime.toml にあります。

- **PL/SQL の期間リテラルは SQL より少ない。**
  - DAY TO は DAY TO SECOND だけです。`DAY TO HOUR` と `DAY TO MINUTE` は PLS-00103 で、SECOND を期待しています。
  - DAY TO SECOND が受け付けるのは `D H:M:S[.f]` だけで、`'4 5'` と `'5:12:10'` は PLS-00166 です。
  - `HOUR TO MINUTE`、`HOUR TO SECOND`、`MINUTE TO SECOND` は表 2-15 のどの値でも PLS-00166 だったので、インタープリターは拒否します。
  - リテラルには精度を付けられません：`INTERVAL '123' YEAR(3)` は括弧のところで PLS-00103 です。各フィールドは 9 桁までです。
- **リテラル。**
  - DATE は時刻を持たず、TIMESTAMP は時刻が必須です（PLS-00166）。
  - フィールドは 1 桁でも 2 桁でも構いません（`DATE '2024-1-3'`）。
  - PLS-00166 は DATE、TIMESTAMP、INTERVAL の語の位置で報告されます。
- **演算。**
  - DATE に足す日数は、最も近い秒へ 0 から遠い方へ丸められます。
  - DATE − DATE は秒数を 86400 で割った NUMBER です。
  - INTERVAL の前の符号は PLS-00306 です。
  - 演算の PLS-00306 は左の被演算子の位置、比較のものは演算子の位置で報告されます。
- **1582-10-15 より前はユリウス暦。** SQL Language Reference 23 が書いているのは、ANSI の日付リテラルは「グレゴリオ暦でなければならない」こと（Date Literals、2-66）と、Oracle のユリウス日は紀元前 4712 年から数えること（Using Julian Days、2-18）だけです。`TO_CHAR(d, 'J')` での実測：
  - 1582-10-04 はユリウス日 2299160、1582-10-15 は 2299161 で、`DATE '1582-10-04' + 1` は 1582-10-15 です。
  - 1500-02-29 と 1000-02-29 は日付です（1582 年より前は 4 年ごとに閏年）。1700-02-29 は日付ではありません。
  - どちらの暦にもない 1582-10-05 から 1582-10-14 は、DATE リテラルでも TIMESTAMP リテラルでも `TO_DATE` でも 1582-10-15 になります。
  - 月を足すとこれらの日付がそのまま残り、ユリウス日は別の日のものになります：1582-09-10 に 1 か月足すと 1582-10-10 で、ユリウス日 2299166 は 1582-10-20 のものです。インタープリターは日数で数えるので、これを拒否します。
- **紀元前の年は拒否します。Oracle 自身がこれらの年について一貫していないためです。**
  - `DATE '-0001-01-01' + 365` は 0001-01-01 ですが、`DATE '0001-01-01' - 365` は -0001-01-02 です。
  - `DATE '0001-01-01' - 366` と `- 731` は同じ日付で、ユリウス日はどちらも 1720693 です。
  - -0001-12-31（ユリウス日 1721057）から 0001-01-01（1721424）の間でユリウス日が 367 跳びます。
  - 紀元前では -4-02-29 は日付ですが、-1-02-29、-5-02-29、-4712-02-29 は日付ではありません。
  - `DATE '-4712-01-01'` はユリウス日 1 で、さらに 1 日引くと ORA-01841、`DATE '-4713-01-01'` と `DATE '0000-01-01'` は PLS-00166 です。
  - 調べたが、これを説明しているものはなかった資料（2026-12-19）：
    - SQL Language Reference 12.2、19、21、23、26：Using Julian Days、表 2-4（年は「-4712 to 9999 (excluding year 0)」）、DATE Data Type（「January 1, 4712 BC, to December 31, 9999 AD」）。その注は、Oracle のユリウス日は天文学的な年の数え方で、紀元前 4713 年を -4712 とする、と言うだけです。
    - Globalization Support Guide（reference/oracle/dl-nls：Setting Up 19 と 23、Locale Data の付録）：暦法の一覧と、既定がグレゴリオ暦であることだけで、紀元前の日付や暦の切り替えについては何もありません。
    - 古い SQL リファレンスと外部データ型の DATE：世紀・年・月・日・時・分・秒の 7 バイト（docs.oracle.com：8.1.7 Concepts「Built-In Datatypes」、11.1 SQL Reference「Datatypes」）。Database Concepts は reference/ にありません。
- **まだしていないので拒否するもの：**
  - 秒の小数を持つ期間を DATE に足すこと。
  - INTERVAL を NUMBER で乗除した結果が月やナノ秒の整数にならないもの。丸め方を書いたページがないためです。
- **文の順序で決まる ORA-06502。** 一つのブロックで `S - INTERVAL '5' DAY = INTERVAL '0 0:0:0' DAY TO SECOND - INTERVAL '0 18:47:50' DAY TO SECOND` の後に `Y / 7 = INTERVAL '2' MONTH`（Y は 1-2 の INTERVAL YEAR TO MONTH）を実行すると ORA-06502 になります。どちらも単独では TRUE で、順序を逆にしても TRUE です。この振る舞いを書いたマニュアルはありません。インタープリターは TRUE を返し、ケースでは二つを分けて確かめています。

## PL/SQL：Oracle Database Free 23.26 での変換と書式モデル

インタープリターは SQL Language Reference 23 の Implicit Data Conversion（2-59 から 2-61）、書式モデルの Table 2-16 から 2-18（2-84 から 2-101）、第 7 章の TO_CHAR、TO_NUMBER、TO_DATE、TO_TIMESTAMP に従います。マニュアルに書かれていないことは Oracle AI Database 26ai Free 23.26.4 で実測しました（2026-12-20）。ケースは crates/cobaltite-plsql/tests/cases/convert.toml と datefmt.toml にあります。

- **セッションの設定は Oracle Database Free の新しいセッションのものです。**
  - NLS_DATE_FORMAT は `DD-MON-RR`、NLS_TIMESTAMP_FORMAT は `DD-MON-RR HH.MI.SSXFF AM` です。
  - 数値文字は `.,`、通貨記号は `$` です。
  - 言語と日付言語は AMERICAN、暦は GREGORIAN です。
- **実測がマニュアルと異なる点。**
  - 書式のない NUMBER の TO_CHAR は、Table 2-16 の TM9 の 64 文字ではなく、最大 100 文字の固定小数点で書きます。それを超えると 100 文字の指数形式になります。
  - Table 2-17 では空白が一つですが、実際の結果では書式の桁位置ごとと符号に一つずつ空白があります。例えば `TO_CHAR(0, '99.99')` は `'   .00'` です。
- **数値書式。**
  - NLS パラメータなしの L では、結果を書式の長さ + 10 に右詰めします。
  - NLS パラメータがあると、先頭の空白を取り除きます。
  - EEEE の幅は固定です。指数の 3 桁目が先頭の空白の位置を使います：`TO_CHAR(1E+123, '9.9EEEE')` は `' 1.0E+123'` です。
  - PR は負の数を `<` と `>` で囲み、正の数の後に空白を一つ書きます。
- **書式つきの TO_NUMBER** は、テキストが書式に正確に従うことを求めます。`' 1234.5'` と `'1234.5'` に `'9,999.99'` は、詳細のない ORA-06502 です。
- **日時書式。**
  - PL/SQL では桁数のない FF は 9 桁を書きます。値が 6 桁に丸められた TIMESTAMP(6) 変数でも同じです。
  - FX があると、RR はちょうど 2 桁を取ります。
  - FX がなければ、TO_DATE は空白を飛ばし、要素より少ない桁数も受け付けます：`'31-JAN-2'` に `DD-MON-RR` は 2002-01-31 です。
- **暗黙の変換。**
  - `||` は NUMBER をテキストとして書きます（`12 || 'a'` は `'12a'`）。
  - DATE と比べるテキストは `DD-MON-RR` で読みます。
  - `'1,000' + 1` と `'1 2' + 1` は ORA-06502「character to number conversion error」です。
- **拒否するもの（Oracle の動作を書いたページがないため）：**
  - TO_DATE の YY、およびテキストに年や月がない場合。どちらも現在の日付の値を取ります。
  - AMERICAN 以外の NLS_DATE_LANGUAGE。
- **データベース経由のテキストのバインド変数。** VARCHAR2(8191) としてバインドするようにしました。
  - クライアントは VARCHAR2 のバインドを最大 4 バイトの文字単位で数えるので、サイズ n のバインドは 4n バイトを受け付けます（実測：サイズ 5 のバインドが 20 文字を受け付け、21 文字は ORA-06502）。
  - PL/SQL は 32767 バイトを超えるバインドを LONG とみなし、そこへの DATE の代入は PLS-00382 です。8191 は DATE を受け付け、8192 は受け付けません。
  - そのためテキストのバインドは 32764 バイトを受け付け、それより長い値は ORA-06502 です。インタープリターもこれに合わせて 32764 バイトの VARCHAR2 としてバインドします。
- **ブロックがホスト変数より長いテキストを返すと拒否します。**
  - Pro*COBOL Programmer's Guide によれば、例外なしで切り詰められ、標識変数には元の長さが入ります（26 の 6.1.3.2 と 6.5.2。8.0.5、10.2、12.2、19 も同じ）。
  - そのとき SQLWARN1 と SQLSTATE 01004 で知らせるかどうかは、どの版にも書かれていません（列については知らせます。26 の SQLCA と SQLSTATE の表）。

## PL/SQL：Oracle Database Free 23.26 での制御文

インタープリターは PL/SQL Language Reference 23 の第 5 章と、第 14 章の IF、CASE、LOOP、WHILE、FOR、EXIT、CONTINUE、GOTO の構文図、および第 14 章のイテレーター（FOR LOOP Statement Overview、Iterator）に従います。マニュアルに書かれていないことは Oracle AI Database 26ai Free 23.26.4 で実測しました（2026-12-20）。ケースは crates/cobaltite-plsql/tests/cases/control.toml と collections.toml にあります。

- **FOR の境界。**
  - 一度だけ評価され、ゼロから遠い方向に四捨五入されます：`1.5..3.5` は 2、3、4 です。
  - NULL の境界は ORA-06502、PLS_INTEGER を超える境界は ORA-01426 です。
  - BOOLEAN の境界は PLS-00862 で、範囲の先頭の位置で報告されます。
- **21c の FOR の反復制御。**
  - 反復変数の暗黙の型は表 14-1 のとおりです：ステップ制御と単一式制御は PLS_INTEGER、VALUES OF はコレクションの要素型、INDICES OF はその索引型、PAIRS OF は索引型と要素型です。明示的な型は各値を変換し、それを超える値は ORA-06502 です（`NUMBER(2)` に 100）。
  - 境界、ステップ、単一式は反復変数の型に変換されます：PLS_INTEGER では `BY 2.5` は 3、`BY 0.5` は 1、`BY 0.4` は 0 で ORA-06502 です。`FOR n NUMBER(5,1) IN 1.0..2.0 BY 0.25` は 1、1.3、1.6、1.9 です。ステップが 0、負、NULL なら ORA-06502、数でないテキストは詳細つきの ORA-06502 です。
  - 範囲の最後の値の次の値は、型に変換する前に範囲で判定されます：`2147483645..2147483647 BY 2` は ORA-01426 を出さずに終わります（ステップや境界が PLS_INTEGER を超えると制御の開始時に ORA-01426）。
  - 反復変数は MUTABLE でない限り、またすべての制御がカーソル制御でない限り不変です：代入は PLS-00363 です。MUTABLE のとき、ステップ制御と REPEAT 制御の次の値は変更後の値から計算されます。VALUES OF、INDICES OF、PAIRS OF の値は列を変えません。INDICES OF と PAIRS OF の索引の反復変数は MUTABLE にできません：PLS-00861 は line 0, column 0、PLS-00854 は反復変数の位置です。
  - 最初の制御の反復変数はその型の既定値 NULL です：`FOR i IN i + 1..3` は実行時に ORA-06502 です。制御の間、反復変数は最後の値（WHILE が TRUE でなかった値も含む）を保ち、値を一つも生まない制御は値を変えません。
  - コレクションの変数は各ステップで読み直されます（マニュアルはループ内でコレクションを変更したときの動作を規定していません）：ループ本体で現在のキーより後のキーに追加した要素は見え、削除した要素は飛ばされます（テキストはキーのバイナリ順：'C' < 'a' < 'b'）。NULL のネスト表と空の連想配列は値を生みません。
  - 同じ制御では WHILE が WHEN より先に評価され、BOOLEAN でない式は PLS-00382 です。WHEN の後の WHILE は WHILE の位置の PLS-00103 で、式の期待される記号の一覧が出ます。
  - エラー：PLS-00855（PAIRS OF の反復変数が一つ、制御の位置）、PLS-00856（PAIRS OF でない制御の反復変数が二つ、制御の位置）、PLS-00857（単一式の REVERSE、その位置）、PLS-00860（式がコレクションでない、line 0, column 0）、PLS-00862（反復変数の型が制御と互換でない、制御または範囲の先頭の位置）、PLS-00863（反復変数は数値型でなければならない、その名前の位置）、PLS-00364（暗黙の型のループ索引変数が自分のコレクション制御の式にある、使用の位置）。
- **ラベル。**
  - END LOOP や END CASE の後のラベルは、その文のラベルでなくてもかまいません。
  - 入れ子の二つのループが同じラベルを持つとき、そのラベルの EXIT や CONTINUE は内側のループに働きます。
  - PLS-00373（ループのものでないラベル）は、ラベルではなく EXIT の位置で報告されます。
  - 後に文のないラベルは PLS-00103 で、独自の期待される記号の一覧が出ます。
- **GOTO。**
  - IF や CASE の分岐の中のラベルへは PLS-00375 です。このとき "Statement ignored" は、その分岐を始める THEN や ELSE の位置で報告されます。
  - ループやブロックの中のラベルは外から見えません：PLS-00201。
  - 二つの文が持つラベルは PLS-00371 です。
- **未実装で拒否するもの：** 第 10 単元のカーソル FOR ループと、イテレーターのカーソル反復制御（LR 23, ch. 14, cursor_iteration_control）。

## PL/SQL：Oracle Database Free 23.26 での式の中の SQL 関数

PL/SQL の式で使える文字関数、数値関数、NULL に関する関数、正規表現関数について、インタープリターは SQL Language Reference 23 の第 7 章に従います。ページが述べていないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-20 と 2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/functions.toml と sql_functions_more.toml にあります。

- **結果の型。** CHAR の引数は、STANDARD パッケージの宣言どおり VARCHAR2 になります。ただし COALESCE と NULLIF は引数をそのまま返します：`C CHAR(5) := 'ab'` に対して `UPPER(C) = 'AB'` と `NVL(C, 'x') = 'ab'` は FALSE、`COALESCE(C, 'x') = 'ab'` は TRUE です。
- **位置と長さは四捨五入されます：** `SUBSTR('hello', 1.7, 2.9)` は `ell`、`LPAD('ab', 2.9)` は ` ab`、`ROUND(2.567, 1.9)` は 2.57 です。
- **使わない引数は変換しません：** `NVL(1, 'x')` と `COALESCE(1, 'a')` は 1 です。
- **REMAINDER と BITAND。** REMAINDER は n - m*N で、N は n/m に最も近い整数（ちょうど半分なら偶数）です：`REMAINDER(11, 4)` は -1、`REMAINDER(11, 5)` は 1、`REMAINDER(5.5, 2)` は -.5、`REMAINDER(5, 2)` は 1、`REMAINDER(7, 2)` は -1、`REMAINDER(-5, 2)` は -1 です。PL/SQL の式で除数が 0 なら ORA-06502 で詳細なし（実測 `REMAINDER(11, 0)`）、ORA-01476 ではありません。BITAND は引数をゼロへ切り捨て、負の数は 2 の補数として扱います：`BITAND(1.9, 2)` は 0、`BITAND(-1, 5)` は 5、`BITAND(-1, -5)` は -5 です。
- **ASCIISTR と UNISTR。** ASCIISTR は ASCII 以外の文字を、その UTF-16 単位の 4 桁の大文字 16 進数と逆斜線で書きます（`ASCIISTR('aé日')` は `a\00E9\65E5`）。UNISTR はそれを読み戻し、`\\` は一つの逆斜線です。
- **バイト、文字、UTF-16 単位、コードポイント。** データベースの文字セットは AL32UTF8、NCHAR は AL16UTF16 です：`LENGTHB('é日a')` は 6、LENGTHC、LENGTH2、LENGTH4 は 3 です。SUBSTRB と INSTRB はバイト、SUBSTRC と INSTRC は文字、SUBSTR2 と INSTR2 は UTF-16 単位、SUBSTR4 と INSTR4 はコードポイントで数えます。位置と長さはほかの関数と同じく四捨五入されます（`SUBSTR2('é日a', 2.9, 1.2)` は `a`）。
- **REVERSE** は SQL の関数ですが、Oracle Database Free 23.26.4 の PL/SQL コンパイラは知りません：PL/SQL の式の `REVERSE('abc')` はその名前の位置で PLS-00201 "identifier 'REVERSE' must be declared" です。
- **SQL 文だけで使う関数。** "SQL Functions in PL/SQL Expressions" に挙げられた DECODE と DUMP は、関数名の位置で PLS-00204 "function or pseudo-column 'X' may be used inside a SQL statement only"、文の位置で "Statement ignored" です。その一覧のほかの関数（BIN_TO_NUM、LNNVL、SYS_CONNECT_BY_PATH、WIDTH_BUCKET、COLLATION、NLS_COLLATION_ID、NLS_COLLATION_NAME）は Oracle Database Free 23.26.4 の PL/SQL コンパイラが知りません。REVERSE と同じく、関数名の位置で PLS-00201 です。
- **正規表現関数**（SQL Language Reference 23 第 7 章 "Regular Expression Functions"）：REGEXP_LIKE、REGEXP_COUNT、REGEXP_INSTR、REGEXP_SUBSTR、REGEXP_REPLACE。
  - REGEXP_LIKE は PL/SQL の式で BOOLEAN です。一致は Oracle と同じく最も左が先です（`REGEXP_SUBSTR('abc', 'b|bc')` は `b`）。一致パラメータ i、c、n、m、x を受け付け、ほかの文字やここでのエンジンが受け付けないパターンは拒否します。
  - 引数が NULL なら結果は NULL ですが、REGEXP_REPLACE の NULL のパターンは元のテキストを返し、NULL の置換は一致を消します。位置または出現回数が 1 未満なら ORA-01428 "Argument N is out of range." で、呼び出しの行と Help の行を伴います。戻りオプションや部分式が範囲外でも同じです。
  - `REGEXP_COUNT('banana', 'an')` は 2、`REGEXP_INSTR('banana', 'an', 1, 2)` は 4、戻りオプション 1 では最初の一致の後の位置が 4、`REGEXP_SUBSTR('banana', 'an.')` は `ana`、`REGEXP_REPLACE('banana', 'a(.)', '<\1>')` は `b<n><n>a` で、REGEXP_REPLACE の出現回数 0 はすべてを置き換えます。
- **エラー。**
  - 詳細のない ORA-06502：出現回数 0 の `INSTR`、`CHR(-1)`、`POWER(0, -1)`。
  - 数値が必要な所の数字でないテキスト：ORA-06502 "character to number conversion error"。
  - 32767 バイトを超える結果：ORA-06502 "character string buffer too small"。
  - 引数の数の誤りや BOOLEAN の引数（引数一つの `COALESCE` を含む）：関数名の位置で PLS-00306 と "Statement ignored"。
- **まだ行わず、拒否するもの：** その他の第 7 章の関数（TO_CLOB など。NLS_UPPER、NLS_LOWER、NLS_INITCAP、NLSSORT、NLS_CHARSET_ の関数、EXTRACT、国家文字型、SOUNDEX、COMPOSE、DECOMPOSE、NCHR、CAST と数値・数学の関数は下の各節に、日付の関数は別の節にあります）。

<a id="plsql-other-characters"></a>

## PL/SQL: Oracle Database Free 23.26 での関数の ASCII 以外の文字

インタープリターは SQL Language Reference 23 の第 7 章に従い、UPPER、LOWER、INITCAP、ASCII、CHR、SUBSTRB、NEXT_DAY と日付の ROUND・TRUNC の書式を実装します。データベースの文字セットは AL32UTF8、NCHAR は AL16UTF16 です。ページが述べていないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/character_sets.toml に、大文字小文字の表は crates/cobaltite-plsql/measure/case_map.sql と case_map.js で作ります。

- **UPPER、LOWER、INITCAP の大文字小文字は Oracle のもので、Unicode や Rust のものではありません。** PL/SQL で U+0001 から U+10FFFF まで代理項を除く全コードポイントを VARCHAR2 と NVARCHAR2 で測りました（src/case_map.rs）。一つの文字は一つの文字になり、増えることはありません（`UPPER('ß')` は `ß`、`UPPER('ǆ')` は `Ǆ`）。表は Unicode の単純な大小変換と約 100 コードポイントで異なります：Oracle は Unicode 17 の文字 U+16EA0（U+16EB8 へ）や U+1F80（U+1F88 へ）を大文字にし、U+019B、U+023A、U+023E、U+023F、U+0240、U+0250〜0252、U+025C、U+0261、U+0264〜0266、U+026A〜026C、U+0271、U+027D、U+0282、U+0287、U+029D、U+029E は変換しません。`LOWER('İ')` は `i`、`UPPER('ı')` は `I` です。
- **データベースの文字セットは AL32UTF8 で文字が長くなる大小変換を行いません。** NVARCHAR2 には大文字への変換が 1505、小文字への変換が 1488 あります。VARCHAR2 は同じですが、2 バイトを 3 バイトにする変換はありません（`LOWER('Ⱥ')` は `Ⱥ`、NVARCHAR2 では `ⱥ`；`UPPER('ɐ')` は `ɐ`、NVARCHAR2 では `Ɐ`）。短くなる変換はどちらも行います（`UPPER('ⱥ')` は `Ⱥ`）。結果は引数と同じ文字セットです。
- **INITCAP の語**は最初の文字を大文字、残りを小文字にします。語はその文字セットの語の文字の連なりです。AL32UTF8 には 234 の範囲、AL16UTF16 には 229 の範囲があります：Unicode の大小のある文字と数字で、CJK の表意文字は含みません（`INITCAP('éCOLE 日本a ǆX')` は `École 日本A Ǆx`）。U+0380〜U+0382 は NVARCHAR2 では大小が変わり、VARCHAR2 では変わりません。
- **ASCII** は文字の AL32UTF8 でのバイト数で、最初のバイトが最上位です（`ASCII('é')` は 50089、`ASCII('😀')` は 4036991104）。NVARCHAR2 では UTF-16 単位の数です（`ASCII(N'é')` は 233、`ASCII(N'😀')` は 3627933184）。
- **127 を超える CHR** は、その数のバイトを最初が最上位として AL32UTF8 で並べたものです：`CHR(50089)` は `é`、`CHR(14844588)` は `€`、`CHR(4036991104)` は `😀`。数はゼロへ切り捨てます（`CHR(127.6)` は 7F）。4294967295 を超えるか 0 未満なら ORA-06502、文字の途中で終わるバイト（`CHR(57986)` は C2A9 の 2 バイト）は ORA-29275 "partial multibyte character" です。UTF-8 の文字でないバイト（`CHR(128)` は 80、`CHR(49729)` は C241）は Oracle がそのまま保ち、ここのテキストには入れられないので拒否します。
- **文字の途中で切れる SUBSTRB** は、取った部分の文字の残りのバイトごとに空白を 1 つ返します。取った部分がテキストの先頭 3 バイト以内の文字から始まる場合は、空白がその文字の終わりまで長さを超えて続きます（`SUBSTRB('é日a', 4, 1)` は空白 1 つ、`SUBSTRB('日', 2, 1)` は 2 つ、`SUBSTRB('a😀', 3, 1)` は 3 つ、`SUBSTRB('é日a', 1, 3)` は `é `）。1581 の位置と長さで測り、src/functions.rs のモデルはすべて一致します。
- **NCHAR や NVARCHAR2 の SUBSTRB** は AL16UTF16 のバイトで数え、2 バイトの単位を丸ごと取ります：`SUBSTRB(N'é日a', 2, 3)` は `日`、`SUBSTRB(N'é日a', 2, 2)` は NULL です。1314 の位置と長さで測りました。U+FFFF を超える文字の半分（Oracle は単独で保つ）は拒否します。
- **NEXT_DAY** は曜日を LOWER の大小で読みます：`'frİ'` は金曜日、`'frı'` は ORA-01846 で、UPPER では ı が I になるのに違います。`'FRIé'` と `'SUNDAY日'` は通り、最初の 3 文字で足ります。日付の ROUND や TRUNC の書式に ASCII 以外の文字が一つでもあれば ORA-01821 "date format not recognized" です（UPPER が ASCII になる `'ıw'` でも、`'MMé'` でも）。

<a id="plsql-national-functions"></a>

## PL/SQL：国家文字型、SOUNDEX、COMPOSE、DECOMPOSE、NCHR、CAST（Oracle Database Free 23.26）

NCHAR と NVARCHAR2 については PL/SQL Language Reference 23 の第 4 章（"PL/SQL Data Types"）、SOUNDEX（367 ページ）、COMPOSE（89 ページ）、DECOMPOSE（119 ページ）、NCHR、CAST（表 7-1、61 ページ）については SQL Language Reference 23 の第 7 章に従います。ページが述べていないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/national.toml と cast.toml にあります。

- **NCHAR と NVARCHAR2。** 国家文字セットは AL16UTF16 で、1 文字に 2 バイトです：NVARCHAR2 の `'ééé'` の `LENGTHB` は 6、NCHAR(5) の `'ab'` の `LENGTHB` は 10 です。長さは文字数です：NVARCHAR2(5) は `'ééé'` を受け付け、`'abcdef'` は受け付けません。NCHAR は空白で埋めます（`NCHAR(5) := 'ab'` は 5 文字）。`NCHAR(3) := ''` は空白 3 つです。長すぎる値は ORA-06502 "character string buffer too small" です。
- **SOUNDEX**（SQL Language Reference 23 第 7 章 SOUNDEX、367 ページ）は、最初の ASCII 文字を大文字にして最大 3 桁の数字を付けます：b、f、p、v は 1、c、g、j、k、q、s、x、z は 2、d、t は 3、l は 4、m、n は 5、r は 6。同じ数字の隣り合う文字は省き、母音、h、w、y、および ASCII でない文字はリセットします。4 文字になるよう 0 で埋めます：`SOUNDEX('Smith')` と `SOUNDEX('Smythe')` は S530、`'Ashcraft'` は A226、`'Pfister'` は P236、`'bib'` と `'b b'` は B100 です。ASCII 文字がなければ NULL です（`''`、`'123'`、`'é'`）。NVARCHAR2 からは NVARCHAR2 を返します：`SOUNDEX(NVARCHAR2 'Robert')` は R163、`LENGTHB(SOUNDEX(NVARCHAR2 'Robert'))` は 8 です。
- **COMPOSE**（第 7 章 COMPOSE、89 ページ）は与えられた文字の正準合成で、入力を分解せず、結合文字も並べ替えません：`'e'` + U+0301 は U+00E9、`'e'` + U+0301 + U+0323 は U+00E9 + U+0323、U+212B はそのまま、ハングルの字母 U+1100 + U+1161 は U+AC00 に合成されます。NVARCHAR2 からは NVARCHAR2 を返します：`LENGTHB(COMPOSE(NVARCHAR2 'abc'))` は 6 です。
- **DECOMPOSE**（第 7 章 DECOMPOSE、119 ページ）は NFD、`'COMPATIBILITY'` のときは NFKD です：`'é'` は `'e'` + U+0301、`'Å'` は `'A'` + U+030A、`'ﬁ'`（U+FB01）は正準形式ではそのまま、COMPATIBILITY では `'fi'`、`'²'` はそのまま、COMPATIBILITY では `'2'` です。結合文字は正準結合クラスで並べ替えます：`DECOMPOSE('é' + U+0323)` は `'e'` + U+0323 + U+0301 です。NVARCHAR2 からは NVARCHAR2 を返します（`LENGTHB(DECOMPOSE(NVARCHAR2 'é'))` は 4）。形式が NULL または未知なら ORA-06502 で詳細なしです。
- **NCHR**（第 7 章 NCHR）は数値をゼロへ切り捨てた小数を除き、その下位 16 ビットを UTF-16 単位として NVARCHAR2 を返します：`NCHR(65)` は `'A'`（`LENGTHB` は 2）、`NCHR(26085)` は `'日'`、`NCHR(131137)` は `'A'`、`NCHR(65.9)` は `'A'` です。負の数は詳細なしの ORA-06502 で、文の行の前に "SYS.STANDARD" の 563 行目の ORA-06512 が出ます。
- **CAST**（第 7 章 CAST、表 7-1 "Allowed Conversions for CAST"、61 ページ）。PL/SQL では型に長さ、精度、スケールを書けません：`CAST('1' AS VARCHAR2(10))` は括弧の位置で PLS-00103 で、Oracle は "(" の代わりに "," を続けて使ったとも述べます。Oracle が受け付けない CAST はオペランドの位置で PLS-00382 "expression is of wrong type"、文の位置で "Statement ignored" になります：同じテキストの系統（VARCHAR2、CHAR、NVARCHAR2、NCHAR）、同じ TIMESTAMP や間隔の型、数から RAW、PLS_INTEGER、数から DATE、DATE から数。
  - 数、テキスト、BOOLEAN：`CAST(123 AS VARCHAR2)` と `CAST(123 AS CHAR)` は `'123'`、`CAST(TRUE AS NUMBER)` は 1、`CAST(FALSE AS NUMBER)` は 0、`CAST(TRUE AS VARCHAR2)` は `'TRUE'`、`CAST(0 AS BOOLEAN)` と `CAST(0.0 AS BOOLEAN)` は FALSE、`CAST(2 AS BOOLEAN)` と `CAST(-1 AS BOOLEAN)` は TRUE です。テキストは前後の空白を除き、大文字小文字を問わず TRUE、YES、ON、T、Y、1 または FALSE、NO、OFF、F、N、0 を受け付け、それ以外は詳細なしの ORA-06502 です。`CAST(NULL AS BOOLEAN)` はコンパイルでき、NULL です。
  - 文字：`CAST(123 AS NCHAR)` と `CAST(123 AS CHAR)` はデータベースの文字セット（`LENGTHB` は 3）、`CAST(123 AS NVARCHAR2)` は国家文字セット（`LENGTHB` は 6）で、どちらも埋めません。
  - 日付とタイムスタンプ：DATE から VARCHAR2 は NLS_DATE_FORMAT（`02-JAN-24`）です。`CAST(TIMESTAMP '2024-01-02 03:04:05.6' AS DATE)` は小数を捨てます。TIMESTAMP から VARCHAR2 は NLS_TIMESTAMP_FORMAT で小数が 9 桁です（`02-JAN-24 03.04.05.600000000 AM`）。テキストは既定の書式で読みます。DATE から DATE は許され、TIMESTAMP から TIMESTAMP は PLS-00382 です。
  - 間隔と RAW：テキストは間隔として読みます（`'2-3'` は INTERVAL YEAR TO MONTH、`'1 02:03:04'` は INTERVAL DAY TO SECOND）。`CAST('123' AS RAW)` は `0123`（LENGTH 4）、`CAST('abc' AS RAW)` は `0ABC`、16 進数でないテキストは ORA-06502 "hex to raw conversion error"、RAW から VARCHAR2 はその 16 進の文字です。

<a id="plsql-nls-functions"></a>

## PL/SQL：Oracle Database Free 23.26 での NLS の関数と EXTRACT

NLS_UPPER、NLS_LOWER、NLS_INITCAP、NLSSORT、NLS_CHARSET_NAME、NLS_CHARSET_ID、NLS_CHARSET_DECL_LEN、EXTRACT（datetime）について、インタープリターは SQL Language Reference 23 の第 7 章に、NLS パラメータについては第 3 章に従います。Oracle AI Database 26ai Free 23.26.4 のセッションは NLS_SORT=BINARY、NLS_LANGUAGE=AMERICAN、データベース文字セットは AL32UTF8 で、ページが述べていないことはそこで測りました（2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/nls_functions.toml と extract.toml にあります。

- **NLS_UPPER、NLS_LOWER、NLS_INITCAP。** 各文字を単純な大文字・小文字に一文字ずつ写します：`NLS_UPPER('aBc é ß 日 ς İ ı µ')` は `ABC É ß 日 Σ İ I Μ`（ß は ß のまま）、`NLS_LOWER('İ ẞ')` は `i ß` です。NLS_INITCAP は文字でも数字でもない文字の後で語を始めます（`NLS_INITCAP('hello-world foo_bar 1st')` は `Hello-World Foo_Bar 1st`）。二つ目の引数の NLS_SORT は結果を変えず、TURKISH も同じです（`NLS_UPPER('i ı I İ', 'NLS_SORT=TURKISH')` は `I I I İ`）。数と DATE はまずテキストに変換します。一つ目の引数が NULL なら NULL、二つ目が NULL ならないのと同じです。
- **nlsparam。** `NLS_SORT = sort` で、大文字小文字を問わず前後に空白を置けます。sort は V$NLS_VALID_VALUES の空白のない値か、その後に `_CI` か `_AI` を付けたものです（BINARY_CI、GENERIC_M_CI）。それ以外のテキストは詳細なしの ORA-06502 です：`NLS_SORT=X`、`X_CI`、`BINARY_CI_AI`、`CANADIAN FRENCH`、`NLS_SORT=`、`NLS_LANGUAGE=AMERICAN`、`BINARY_CI` だけ。
- **NLSSORT。** PL/SQL ではその RAW を 16 進の文字としてテキストに入れます。BINARY（nlsparam がないときも）はテキストの AL32UTF8 のバイトと 0 のバイトです：`NLSSORT('abc')` は `61626300`、`NLSSORT('é')` は `C3A900` です。BINARY_CI は先に各文字の単純な小文字を取ります（`NLSSORT('ABC', 'NLS_SORT=BINARY_CI')` は `61626300`、É は `C3A900`、ß は `C39F00` のまま）。NULL と空のテキストは NULL です。BINARY_AI（アクセントを除き ß を `ss` にする）と言語のソート（`GENERIC_M` は `01EA01EF01F4000002020200020202`）は、そのキーをどのページも述べないので拒否します。
- **NLS_CHARSET_NAME と NLS_CHARSET_ID。** Oracle Free 23.26.4 の 279 の文字セットで、id は 1 から 2002 です（US7ASCII 1、WE8ISO8859P1 31、WE8MSWIN1252 178、JA16SJIS 832、ZHS16GBK 852、UTF8 871、AL32UTF8 873、AL16UTF16 2000、AL16UTF16LE 2002）。各 id の NLS_CHARSET_NAME で測りました。id はゼロから遠い方へ四捨五入し（873.4 は AL32UTF8、873.5 は NULL）、テキストは変換します。知らない id は NULL です。名前は大文字小文字を問わず探しますが、空白は付けられません（`'utf8'` は 871、`'AL32UTF8 '` は NULL）。
- **NLS_CHARSET_DECL_LEN。** AL16UTF16（2000）ではバイト数を 2 で割って切り捨て、ほかの文字セットではバイト数です。どちらの数も先に切り捨てます（`NLS_CHARSET_DECL_LEN(11.9, 2000)` は 5、`(10, 2000.9)` は 5）。文字セットでない id（0、99999、2001.9）や負の数は ORA-01760 "illegal argument for function" で、"SYS.STANDARD" の 264 行の ORA-06512 が付きます。
- **PL/SQL が知らないもの。** NLS_CHARSET_MAX_LEN は NLS_COLLATION_ID、NLS_COLLATION_NAME と同じく、PL/SQL の式では名前の位置で PLS-00201 です。
- **EXTRACT（datetime）。** DATE の YEAR、MONTH、DAY、TIMESTAMP はさらに HOUR、MINUTE、SECOND（SECOND は小数付き、`6.123456789`）、INTERVAL YEAR TO MONTH の YEAR と MONTH、INTERVAL DAY TO SECOND の DAY、HOUR、MINUTE、SECOND です。負の間隔はどのフィールドも負です（`EXTRACT(HOUR FROM INTERVAL '-4 5:6:7.89' DAY TO SECOND)` は -5）。NULL の変数は NULL です。値にないフィールドはフィールドの位置で PLS-00656 "field 'HOUR' not available in input argument"（リテラルの NULL も同じ）で、"Statement ignored" は付きません。数やテキストは EXTRACT の位置で PLS-00306 "wrong number or types of arguments in call to ' SYS$EXTRACT_FROM'" です。時間帯のない TIMESTAMP の TIMEZONE_HOUR などの時間帯のフィールドは PLS-00656 で、時間帯のある型はまだ行いません。
- **ここで行わないもの。** USER、UID、SYS_CONTEXT はデータベースのセッションが要り、DBTIMEZONE、SESSIONTIMEZONE、TZ_OFFSET は時間帯が要りますが、インタープリターはまだ持ちません。DECODE と DUMP は SQL だけのものです（PLS-00204）。

<a id="plsql-binary-float"></a>
## PL/SQL：Oracle Database Free 23.26 の BINARY_FLOAT と BINARY_DOUBLE

インタープリターは LR 23 第 3 章（"BINARY_FLOAT and BINARY_DOUBLE Data Types"、Table 3-1）、SQL Language Reference 23 第 2 章（"Floating-Point Numbers"、"Numeric Precedence"）、第 6 章（浮動小数点の条件）、第 7 章（TO_BINARY_FLOAT、TO_BINARY_DOUBLE、NANVL、TO_CHAR）に従います。値は IEEE 754 の単精度と倍精度です。マニュアルが決めていないことは Oracle AI Database 26ai Free 23.26.4 で実測しました（2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/binary_float.toml にあります。

- **テキスト形式。** VARCHAR2 としての値（代入、`||`、書式なしの TO_CHAR、テキストのバインド変数）は有効数字 9 桁（BINARY_FLOAT）か 17 桁（BINARY_DOUBLE）で、末尾のゼロを除き小数点の後に少なくとも 1 桁を残し、指数は符号と 3 桁です：`1.5f` は `1.5E+000`、`0.1d` は `1.0000000000000001E-001`、`0.1f` は `1.00000001E-001`、`2d` は `2.0E+000`。正負のゼロは `0`、NaN は `Nan`、無限大は `Inf` と `-Inf` です。テキスト形式が VARCHAR2 より長いと ORA-06502 です。
- **リテラルと型。** `1.5f` と `2d`（F と D も）。型の範囲を超えるか、ゼロにしかならないほど小さいリテラルは PLS-00569 です（`1e39f`、`1e-46f`、`1e309d`）。長さ付き（`BINARY_DOUBLE(10)`）は PLS-00566 です。SIMPLE_FLOAT と SIMPLE_DOUBLE は NOT NULL です（初期値がないと PLS-00218）。
- **定数。** Table 3-1 の 12 個：`BINARY_FLOAT_MAX_NORMAL` は `3.40282347E+038`、`BINARY_FLOAT_MAX_SUBNORMAL` は `1.17549421E-038`、`BINARY_DOUBLE_MAX_SUBNORMAL` は `2.2250738585072009E-308`、`BINARY_DOUBLE_MIN_SUBNORMAL` は `4.9406564584124654E-324` です。
- **算術。** エラーのない IEEE の算術です：`1d/0` は `Inf`、`0d/0` は `Nan`、`1e308d*10` は `Inf`。オペランドの一つが BINARY_DOUBLE なら結果は BINARY_DOUBLE、そうでなければ BINARY_FLOAT（`1.5f + 1`）で、`**` は BINARY_DOUBLE です。MOD は被除数の符号を保ち、`MOD(7d, 0)` は 7 です。
- **比較。** 二つのうち上位の型で比べます：`0.1f = 0.1` と `0.1d = 0.1` は TRUE、`0.1f = 0.1d` は FALSE。NaN はどの値よりも大きく、自身と等しく、-0 は 0 と等しいです。
- **IS NAN と IS INFINITE。** NUMBER はどちらでもありません（`1 IS NAN` は FALSE）。テキストは NUMBER に変換します（`'NaN' IS NAN` は ORA-06502 "character to number conversion error"）。DATE は PLS-00306 "wrong number or types of arguments in call to 'IS NAN'" です。
- **NUMBER と PLS_INTEGER へ。** NUMBER は 17 桁か 9 桁の十進数になり（`0.1d` は .10000000000000001、`0.1f` は .100000001）、1.0E-130 未満はゼロです（`1e-300d`）。PLS_INTEGER は半分を偶数に丸めます（`2.5d` は 2、`3.5d` は 4）。丸める前に PLS_INTEGER を超えると ORA-01426 です（`2147483647.4d`）。NaN は ORA-06502 です。
- **NUMBER とテキストから。** 最も近い値で、範囲を超えると無限大、下回るとゼロです（`BINARY_FLOAT := 1e39` は `Inf`、`:= 1e-46` は 0）。NUMBER は BINARY_DOUBLE を経て BINARY_FLOAT になります（`1.0000000596046447753906251` は 1.0）。テキストは前後に空白があってよく、大文字小文字を問わず `NaN`、`INF`、`INFINITY` も読み、無限大の前に符号を付けられます。それ以外のテキストは詳細なしの ORA-06502 です（`'1,5'`、`'  '`）。
- **関数。** TO_BINARY_FLOAT と TO_BINARY_DOUBLE は数値、テキスト（書式付きなら TO_NUMBER と同じく読む）、BOOLEAN（1 か 0）を取り、DATE は PLS-00306 です。NANVL は第 1 引数が NaN なら第 2 引数を、二つのうち上位の型で返します（`NANVL(1, NULL)` は 1、`NANVL(BINARY_FLOAT_NAN, '1')` は `1.0E+000`、数値でないテキストは ORA-06502）。書式付きの TO_CHAR は値の NUMBER を書式化し、NaN と無限大は書式の幅に 1 を足した数の `#`、TM9 では 64 個です。TO_NUMBER は値の NUMBER です。
- **日付。** DATE に BINARY_DOUBLE を足すとその日数を足します（`+ 0.1d` は 02:24:00）。NaN は ORA-06502、無限大は ORA-01841 です。
- **静的 SQL。** この二つの型の変数はテキスト形式を TO_BINARY_FLOAT か TO_BINARY_DOUBLE で囲んで文に渡すので、文の中でもその型です（`bd := 0.1d` のとき `SELECT bd + 1 INTO v FROM DUAL` は `1.1000000000000001E+000`）。この二つの型の列はテキスト形式で返り、値を正確に戻せます。NaN を NUMBER に SELECT INTO すると ORA-03087 "unable to convert BINARY_FLOAT or BINARY_DOUBLE NaN (Not a Number) value to NUMBER"、無限大は ORA-01426 です。DBMS_SQL は BINARY_FLOAT を型 100（4 バイト）、BINARY_DOUBLE を 101（8 バイト）と記述します。
- **拒否するもの。**
  - 無限大か 1.0E+126 以上の値を NUMBER に入れること：Oracle はエラーにせず、`~` と表示される NUMBER にします（`NUMBER := BINARY_DOUBLE_INFINITY`、`:= 1e300d`、`TO_NUMBER(BINARY_DOUBLE_INFINITY)`）。そのためそのような値の書式付き TO_CHAR も、Oracle は書式化しますが（`TO_CHAR(1e300d, '9.9EEEE')`）拒否します。
  - この二つの型のほかの SQL 関数で、結果がその型のもの（`SQRT(2d)` は `1.4142135623730951E+000`、`ROUND(2.5d)` は `2.0E+000`）。
  - この二つの型への、またはこの二つの型からの CAST。
  - この二つの型の書式付き TO_NUMBER、TO_NUMBER の TME 書式。
  - その列の BULK COLLECT、および SELECT INTO 以外でテキスト `Nan`、`Inf`、`-Inf` を NUMBER に入れること（エラーが列の型によるため）。
  - 動的 SQL の USING のこの二つの型。

<a id="plsql-math-functions"></a>

## PL/SQL：Oracle Database Free 23.26 での数値と数学の関数

インタープリターは SQL Language Reference 23 第 7 章 "Single-Row Functions" の "Numeric Functions" に従います：ABS、CEIL、FLOOR、MOD、REMAINDER、POWER、ROUND、SIGN、TRUNC、SQRT、EXP、LN、LOG、GREATEST、LEAST、SIN、COS、TAN、ASIN、ACOS、ATAN、ATAN2、SINH、COSH、TANH（および LR 23 第 2 章 "SQL Functions in PL/SQL Expressions"）。ページが書いていないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/arithmetic_functions.toml、functions.toml、number.toml、sql_functions_more.toml にあります。

- **精度。** マニュアルは、ほとんどの数値関数で 38 桁、超越関数（COS、COSH、EXP、LN、LOG、SIN、SINH、SQRT、TAN、TANH）で 36 桁、ACOS、ASIN、ATAN、ATAN2 で 30 桁を挙げています。Oracle Free 23.26.4 は 40 桁の NUMBER を返し、末尾の数桁は Oracle 自身の雑音です（実測：`EXP(2)` は `...78132` で終わりますが値は `...781318`、`SIN(1)` は `...9996233` で終わりますが値は `...9996226`）。インタープリターは 220 桁の 10 進で計算し、ゼロから遠い方へ丸めて NUMBER にします（`EXP(2)` は `...781318`、`SIN(1)` は `...9996226`）。それらの桁が違うケースは小数点以下 30 桁に丸めるか、40 桁が一致する値（`SQRT(2)`、`SQRT(3)`、`EXP(1)`、π）を使います。
- **NULL と変換。** NULL の引数はどの関数でも NULL になり、GREATEST と LEAST も同じです。テキストの引数は NUMBER に変換されます（`SQRT('4')` は 2、`LOG('10', '100')` は 2）。数でないテキストは呼出しの行で ORA-06502 "character to number conversion error" です。数値関数への DATE の引数は関数名の位置で PLS-00306 です（`SQRT(DATE '2020-01-01')`）。BOOLEAN も同じです。
- **PL/SQL での定義域のエラー。** PL/SQL の式では Oracle は SQL の ORA-01428 ではなく ORA-06502 を返します：負の数の SQRT、0 や負の数の LN、底が 1・0・負の数または値が 0・負の数の LOG、0 の負の小数乗と負の数の小数乗の POWER、除数が 0 の REMAINDER（詳細なし）、-1 から 1 の外の ASIN や ACOS、ATAN2(0, 0) です。ASIN、ACOS、ATAN2 は ORA-06502 に加えて "SYS.STANDARD" の 309、303、315 行の ORA-06512 を持ちます。ほかの関数にはパッケージの行がありません。捕捉されないときは、それぞれ呼出しの行の ORA-06512 と Help の行が付きます。
- **POWER と小数指数の `**`。** Oracle は小数指数を exp(e * ln(n)) で計算し、最寄り桁に丸めません：Oracle では `POWER(4, 0.5)` は 1.999...99、`POWER(9, 0.5)` は 3.000...01、`2**0.5` は ...7855 で終わりますが 2 の平方根は ...7857 で終わります。インタープリターは 220 桁で exp と ln を計算して NUMBER に丸めます（2、3、...7857。マニュアルの精度の範囲内）。ケースは小数点以下 30 桁に丸めます。`POWER(0, 0.5)` は 0、`POWER(10, 127)` と `POWER(2, 1000)` は PL/SQL では ORA-06502 です（SQL の POWER(10,127) は ORA-01426）。
- **REMAINDER。** n - m*N で、N は n/m に最も近い整数（ちょうど半分なら偶数）です：実測 `REMAINDER(5, 2)` は 1、`REMAINDER(7, 2)` は -1、`REMAINDER(-5, 2)` は -1、`REMAINDER(5, -2)` は 1 です。除数が 0 なら詳細なしの ORA-06502 です。
- **オーバーフローと、SIN と COS の大きな引数。** マニュアルは結果が 1.0 x 10^126 以上ならエラー（ORA-01426）としています。Oracle Free の PL/SQL はそのとき壊れた NUMBER を例外なしに返します（実測：`EXP(300)` と `TANH(1e100)` は 1e125 より大きく、`~` と表示されます）。インタープリターはマニュアルに従い ORA-01426 を返し、`EXP(300)` のケースは `oracle = false` です。Oracle は 1e20 の角度を約分するとき桁が足りず（そこでは SIN(1e20) は `-0.6452512852657808442748...`、真の値は `-0.6452512852657808442058...`）、SIN(1e40) は sin(1) を返します。インタープリターは 220 桁の π で約分し、SIN(1e20) と SIN(1e40) のケースは `oracle = false` です。LN も 1 に近いと相対精度を失います（実測：そこでは LN(1 - 1e-38) は -1.5267...e-38、真の値は -1e-38）。そのケースも `oracle = false` です。
- **ROUND、TRUNC と既に測った関数。** 数の ROUND と TRUNC は functions.toml のケースのとおりです。日付の ROUND と TRUNC は日付の関数の節のままです。GREATEST と LEAST は最初の引数の型を取ります：実測 `LEAST('10', 9)` はテキストとして `'10'`、`LEAST(2, '10')` は数として 2 です。

<a id="plsql-date-functions"></a>

## PL/SQL：Oracle Database Free 23.26 での日付の関数

ADD_MONTHS、LAST_DAY、MONTHS_BETWEEN、NEXT_DAY と、ROUND・TRUNC の日付の関数（SQL Language Reference 23 の第 7 章と表 7-19 "ROUND and TRUNC Date Functions"）について、インタープリターは第 7 章に従います。ページが述べていないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-20 と 2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/date_functions.toml にあります。

- **引数と結果。**
  - 日付の引数は DATE、TIMESTAMP、または既定の書式で読めるテキストで、数は NUMBER またはテキストです（実測：`ADD_MONTHS(1, 1)`、`ADD_MONTHS(DATE '2020-01-01', DATE '2020-01-01')`、`ADD_MONTHS(DATE '2020-01-01', INTERVAL '1' DAY)`、`LAST_DAY(1)`、`MONTHS_BETWEEN(DATE '2020-01-01', 1)`、`NEXT_DAY(1, 'MON')` は関数名の位置で PLS-00306 と "Statement ignored"）。ほかの引数は BOOLEAN ではいけません。NEXT_DAY の曜日や ROUND の書式に DATE を渡すとコンパイルは通り、実行する所でテキストに変換されます：`NEXT_DAY(DATE '2020-01-01', DATE '2020-01-01')` は ORA-01846、`ROUND(date, date)` は ORA-01821 です（ほかの書式とともに下で拒否します）。
  - ADD_MONTHS、LAST_DAY、NEXT_DAY と TIMESTAMP の ROUND・TRUNC は DATE を返します：秒の小数は落ち（`ADD_MONTHS(TIMESTAMP '2020-01-31 01:02:03.5', 1)` は 2020-02-29 01:02:03）、ROUND と TRUNC も数えません（`ROUND(TIMESTAMP '2020-01-01 11:59:59.6', 'DD')` は 2020-01-01 00:00:00、'MI' ならその分）。
  - NULL の引数は NULL を返します。ROUND と TRUNC の書式が NULL か空のテキストなら ORA-01899 です（下）。
- **ADD_MONTHS。** 月の数は 0 の方向に切り捨てます（1.9 は 1、-1.9 は -1）。日付がその月の最終日か、行き先の月にその日がないときは、行き先の月の最終日です（`ADD_MONTHS(DATE '2020-01-31', 1)` は 2020-02-29、`ADD_MONTHS(DATE '2020-02-29', 1)` は 2020-03-31、`ADD_MONTHS(DATE '2020-04-30', -2)` は 2020-02-29）。ほかの日は日を保ちます（`ADD_MONTHS(DATE '2020-02-28', 1)` は 2020-03-28）。時刻は保たれ、`ADD_MONTHS(DATE '1582-10-15', -1)` は 1582-09-15 です。
- **LAST_DAY** はその月の最終日を時刻付きで返します。`LAST_DAY(DATE '1582-10-01')` は 1582-10-31 です。
- **MONTHS_BETWEEN。** 二つの日付の日が同じか、どちらもその月の最終日なら、月の数は整数です（`2020-03-15` と `2020-01-15` は 2、`2020-03-31` と `2020-02-29` は 1）。そうでなければ、その整数の月に、31 日を 1 か月として数えた残りの日を時刻とともに加えます（`2020-03-15` と `2020-02-01` は 1.4516129032258064516129032258064516129、2020-03-15 12:00:00 と 2020-01-15 は 2）。数の桁は Oracle と同じで、符号は一つ目の日付から二つ目を引いたものです。
- **NEXT_DAY。** その日付の後で最初にその曜日になる日です。同じ曜日なら一週間後です（2020-01-31 は金曜で、'fri' なら 2020-02-07）。名前は既定の NLS_DATE_LANGUAGE AMERICAN のもので、大文字小文字を問わず最初の 3 文字で足り、後は読みません：'fri'、'Friday '、'FRIDAYX'、'FRIX'、'THURSDAYS' を受け付け、後ろに空白のある CHAR の値も受け付けます。2 文字や数は ORA-01846 です。時刻は保たれます。
- **日付の ROUND と TRUNC。** 書式は大文字小文字を問わず、なければ DD です。書式は SQL Language Reference 23 の表 7-19 のもの：CC と SCC、SYYYY・YYYY・YEAR・SYEAR・YYY・YY・Y、IYYY・IYY・IY・I、Q、MONTH・MON・MM・RM、WW、IW、W、DDD・DD・J、DAY・DY・D、HH・HH12・HH24、MI。NULL か '' は ORA-01899（bad precision specifier）、後ろに空白のある書式は ORA-01898（too many precision specifiers in date format model）で、CHAR(4) の 'MM' は空白を持ちます。ほかのテキストは拒否します。ページが Oracle のすることを述べていないためです：実測で ' MM' は ORA-01899、'XX'（と DATE の書式）は ORA-01821、'MMDD' は ORA-01898 です。
  - ROUND は半分で切り上げます：DD は正午、HH は 30 分、MI は 30 秒、MM は 16 日、Q はその第 2 月の 16 日と第 3 月の初日から、年は 7 月 1 日、世紀は世紀の 51 年目です。世紀は第 1 年から数えます（2051-01-01 は 2101-01-01、2050-12-31 は 2001-01-01）。
  - 週は 3 日半の後に切り上げ、時刻も数えます（2021-01-07 12:00:00 の IW は 2021-01-11、11:59:59 は 2021-01-04、2021-08-18 12:00:00 の D は 2021-08-22）。WW は 1 月 1 日から、IW は月曜から、W は月の初日から、DAY・DY・D は日曜から数えます（既定の NLS_TERRITORY AMERICAN）。TRUNC はその単位の初日です。
  - IYYY・IYY・IY・I の ROUND は、その年の 7 月からは次の年の ISO 年へ、そうでなければ日付の ISO 年へ行きます（`ROUND(DATE '2021-01-01', 'IYYY')` は 2019-12-30、`ROUND(DATE '2020-12-31', 'IYYY')` は 2021-01-04、`ROUND(DATE '2027-01-02', 'IYYY')` は 2025-12-29、`ROUND(DATE '2015-06-30', 'IY')` は 2014-12-29）。
  - 1583 年より前（ユリウス暦）の日付と、9999 年より後や 1 年より前の結果は拒否します：実測で `TRUNC(DATE '0001-01-01', 'IW')` は 0001-12-27、`ADD_MONTHS(DATE '9999-12-01', 1)` と `ROUND(DATE '9999-12-31', 'YYYY')` は Oracle が TO_CHAR で ORA-01801 を示すまでエラーにならない日付を返します。
  - 年の終わり（WW）や月の終わり（W）で短くなった週の中の日付の ROUND は拒否します。Oracle Database Free 23.26 は呼び出しごとに違う結果を返すためです：実測で一つのブロックの中で、`ROUND(DATE '2020-12-31', 'WW')` は 2020-12-30 と 2021-01-01、`ROUND(TO_DATE('2021-01-31 23:00:00', 'YYYY-MM-DD HH24:MI:SS'), 'W')` は 2021-01-29 と 2021-02-01 でした。TRUNC と、完全な週の ROUND は毎回同じです。

<a id="plsql-subprograms"></a>

## PL/SQL：Oracle Database Free 23.26 でのローカル サブプログラム

ブロックの DECLARE 部の PROCEDURE と FUNCTION について、インタープリターは PL/SQL Language Reference 23 の第 8 章（Subprograms、Subprogram Declaration、Forward Declaration、Subprogram Parameters、Overloading Subprogram Names、RETURN Statement）に従います。ページが述べていないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/subprograms.toml にあります。

- **宣言部。** 変数、型、例外、pragma などの項目はサブプログラムの前に置きます。サブプログラムの後に変数、型、例外を置くと PLS-00103 で、期待されるのは "begin function pragma procedure" です（実測）。
- **パラメーター。**
  - 呼び出し側の変数である IN パラメーターはその変数そのものです：サブプログラムは IN パラメーターを通して外側の変数の変化を見ます（`q(y IN NUMBER)` の中の `v := 5` で `y` が 5 になります）。OUT と IN OUT はコピーです：IN OUT パラメーターの変化は呼び出し側から復帰後に見え、呼び出し中には見えません。OUT パラメーターは最初 NULL で、読むこともできます。
  - OUT や IN OUT パラメーターの実引数は定数でない変数でなければなりません：リテラル、式、定数、IN パラメーターは実引数の位置で PLS-00363 で、テキストは Oracle が示すものと同じです（'1'、'+(1, 2)'、'C'、'Y'）。
  - OUT と IN OUT には既定値を持てません：パラメーターの位置で PLS-00230 で、Statement ignored は付きません。
  - 引数の数や型の誤りは呼び出しの位置で PLS-00306、同じパラメーターを二度与えると（名前で二度、または位置と名前で）呼び出しの位置で PLS-00703、名前付き引数の後の位置引数はその引数の位置で PLS-00312、パラメーターでない名前付き引数は PLS-00306 です。関数を文として呼ぶと呼び出しの位置で PLS-00221、プロシージャーを値として使うとその名前の位置で PLS-00222 です。引数のない関数、またはすべての引数に既定値がある関数は、括弧なしでその値です。必須の引数がある関数を括弧なしで呼ぶと PLS-00306 です（実測）。
  - 既定値の式は、呼び出しが引数を与えない所で評価されます。
- **RETURN。** 関数の中の `RETURN;` は RETURN の位置で PLS-00503 で、Statement ignored は付きません。プロシージャーまたは無名ブロックの中で値のある `RETURN` は RETURN の位置で PLS-00372 と Statement ignored です。無名ブロックの中の `RETURN;` は無名ブロックを終わらせます（実測）。型の違う値は値の位置で PLS-00382 です（実測：NUMBER を返す関数の RETURN TRUE）。変換できない値は RETURN の行で ORA-06502 "character to number conversion error" です（実測：RETURN 'abc'）。
- **名前と宣言。**
  - 前方宣言はシグネチャーで本体と組になります。本体のない前方宣言はその名前の位置で PLS-00328 で、Statement ignored は付きません。同じブロックで同じ名前を二度宣言すると二つ目の宣言の位置で PLS-00305 と "PL/SQL: Item ignored" で、一つ目の行番号を示します。
  - 同じ宣言部で後ろに宣言されたサブプログラムは前のサブプログラムからは見えません：その呼び出しは PLS-00313（"'Q' not declared in this scope"）です。どこにも宣言されていない名前の呼び出しは PLS-00201（"identifier 'Q' must be declared"）で、無名ブロックでもプロシージャーでも同じです。
  - END の後の名前はサブプログラムの名前でなければなりません：その位置で PLS-00113（"END identifier 'Q' must match 'P' at line 2, column 13"）です。
  - オーバーロードは次の次の節 "PL/SQL：Oracle Database Free 23.26 でのオーバーロードされたサブプログラム" にあります。
- **エラー。**
  - どのハンドラーも取らないサブプログラムのエラーは、呼び出しごとに ORA-06512 の行を加えます：投げた所、呼び出し側の呼び出し、と続きます（実測：4、8、11 行目）。サブプログラムのハンドラーの中の `RAISE;` は、ブロックの中と同じく自分の行をほかの行の前に置きます。
  - RETURN なしで終わる関数は ORA-06503 "PL/SQL: function returned without value" で、行はまず最後の文の行、次に呼び出しの行です（実測）。
- **未実装で拒否するもの：** NOCOPY パラメーター、レコードやコレクションの一部である OUT・IN OUT の実引数、IS または AS と本体以外のサブプログラム宣言の形（DETERMINISTIC、LANGUAGE、EXTERNAL など）。

<a id="plsql-stored"></a>

## PL/SQL：Oracle Database Free 23.26 でのストアド サブプログラムとパッケージ

Pro*COBOL が埋め込むストアド PROCEDURE、FUNCTION、PACKAGE（Pro*COBOL Programmer's Guide 23, 6-16 "Creating Stored Subprograms"）について、インタープリターは PL/SQL Language Reference 23 の第 15 章（"CREATE PROCEDURE Statement"、"CREATE FUNCTION Statement"、"CREATE PACKAGE Statement"、"CREATE PACKAGE BODY Statement"）、第 8 章（サブプログラム）、第 7 章（"Static SQL"、その本体の SQL 文）に従い、作成した接続のセッションに保存します。ページが述べていないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-21）。テストは crates/cobaltite-plsql の tests/sessions.rs と、Pro*COBOL のプログラム apps/cobaltite-cli/tests/oracle/stored.cbl と storedsql.cbl で、後者は Oracle Database 上でも、答えを使うときにも、そばでインタープリターが動くときにも実行され、バイトまで同じ結果になります。

- **保存するもの。** `plsql = "interpreter"` では、connect の有無にかかわらず、CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE] PROCEDURE、FUNCTION、PACKAGE、PACKAGE BODY がインタープリターに行きます。DROP PROCEDURE、FUNCTION、PACKAGE [BODY] はそれらを削除し、SQL の CALL はストアド プロシージャーまたは関数を実行します（CALL ... INTO の対象は関数の値を受け取ります）。
- **エラー。**
  - OR REPLACE なしで既にある名前を作ると ORA-00955 "name is already used by an existing object" です。
  - ないオブジェクトを削除すると ORA-04043 "Object NAME does not exist."（末尾にピリオド）です。本体のないパッケージへの DROP PACKAGE BODY も同じです。
  - ないサブプログラムの CALL は ORA-06576 "not a valid function or procedure name" です。
  - 仕様のない CREATE PACKAGE BODY は拒否します。Oracle はそれを PLS-00304 と PLS-00201 のエラーでコンパイルし、無効な本体を残します。
- **パッケージ。**
  - 仕様で宣言した変数はセッションのパッケージ変数で、ブロックは `package.name` として見て、ブロックからブロックへ値を保ちます。本体のサブプログラムは名前でそれらを見て、パッケージの型、例外、サブプログラムも見ます。
  - CREATE PACKAGE BODY は、仕様と本体を合わせた宣言に対して本体のすべてのサブプログラムをコンパイルします。本体のない仕様のサブプログラムは前方宣言と同じく PLS-00328 です。
- **SQL 文。** ストアド サブプログラムとパッケージ本体は、ブロックと同じ経路で静的 SQL（SELECT INTO、INSERT、UPDATE、DELETE、MERGE、COMMIT、ROLLBACK、SAVEPOINT）を実行します：接続があればデータベースが解析して実行し、なければ入力の記述の答えが実行します。CREATE は自身のテキストのスコープで各文を一度だけ解決し、呼び出しのたびにその解決結果を実行します。文の中の PL/SQL の名前（パラメーター、ローカル変数、パッケージ本体のパッケージ変数）はそのバインド変数で、答えの `with` でも名前で照合します。SELECT INTO の対象はパッケージ変数でもよく、パッケージ メンバーの SQL はそれを読み書きします。パッケージの型、例外、変数はそのサブプログラムのスコープのもので、PL/SQL、ハンドラー、SQL のいずれでも見えます。長さのない宣言やパラメーターの VARCHAR2 と CHAR は 32767 バイトと 1 として扱います（実測：DECLARE X VARCHAR2; とパラメーター P_NAME IN VARCHAR2 は Oracle Database Free 23.26.4 でコンパイルできる）。
- **未実装で拒否するもの：** NOCOPY パラメーター、AUTHID と OR REPLACE・EDITIONABLE 以外の CREATE の句、仕様のないパッケージ本体、ブロックのセッション以外のスキーマと型、およびブロックが拒否する静的 SQL（ブロックが受け付ける型以外の列や変数、および RETURNING INTO の BULK COLLECT）。

<a id="plsql-overloads"></a>

## PL/SQL：Oracle Database Free 23.26 でのオーバーロードされたサブプログラム

ブロックの中、パッケージの仕様と本体、およびセッションのストアド サブプログラムで、同じ名前の複数の PROCEDURE と FUNCTION について、インタープリターは PL/SQL Language Reference 23 の第 8 章（"Overloading Subprogram Names"、"Overload Errors"）、第 9 章（"Static Subprogram References"）、第 15 章（"CREATE PACKAGE Statement"、"CREATE PACKAGE BODY Statement"）に従います。ページが述べていないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/overloads.toml で、Oracle でも実行します。パッケージとストアドのものは tests/sessions.rs と Pro*COBOL のプログラム apps/cobaltite-cli/tests/oracle/overload.cbl で確かめ、後者は Oracle Database 上でも、そばでインタープリターが動くときにも実行します。

- **何がオーバーロードで、何が重複か。**
  - 同じ名前の二つの宣言は、引数の数またはその型かモードが違うとき、FUNCTION と PROCEDURE が同じ引数リストを持つとき、または二つの FUNCTION が戻り型だけ違うときに、別のオーバーロードです。これらはすべてコンパイルできます（実測）。
  - 種類、戻り型、引数の型とモードがすべて同じ二つの宣言は重複で、二つ目の位置で PLS-00305 "previous use of 'P' (at line N) conflicts with this use" です。ブロックまたはパッケージ本体では続けて "PL/SQL: Item ignored"、パッケージの仕様ではコンパイルが終わります（"PL/SQL: Compilation unit analysis terminated"、0 行 0 列）。
  - モード（IN、OUT、IN OUT）だけ、または戻り型だけが違うオーバーロードはコンパイルできますが、どの呼び出しもあいまいで PLS-00307 です（IN と OUT、OUT と IN OUT を変数とリテラルで、および NUMBER と VARCHAR2 を返す関数で実測）。
- **呼び出しの選び方。**
  - 文では PROCEDURE だけ、式では FUNCTION だけを考えます。両方が同じ引数リストを持つとき、`P(1);` はプロシージャーを、`x := P(1);` は関数を実行します（実測）。
  - 各オーバーロードは、位置または名前（`name => value`）で引数を受け取り、省略した引数には既定値がなければなりません。既定値を使う候補も使わない候補と同じように競います：`P(X NUMBER)` と `P(X NUMBER, Y NUMBER := 2)` はどちらも `P(1)` に合い、PLS-00307 です。
  - 各引数は各パラメーターに対して段階を持ちます：同じ型が 0、同じ族の中の変換またはサブタイプが 1、その他の暗黙変換が 2。合計が最も小さいオーバーロードが選ばれ、同じ合計が二つなら呼び出しの位置で PLS-00307 "too many declarations of 'P' match this call" と "PL/SQL: Statement ignored" です。どのオーバーロードも引数を受け取れないときは PLS-00306 "wrong number or types of arguments in call to 'P'" です。
  - 実測した段階：
    - `NUMBER` と `VARCHAR2`：`1` は NUMBER、`'a'` は VARCHAR2、DATE は VARCHAR2、NULL は PLS-00307。
    - `PLS_INTEGER`（および `BINARY_INTEGER`）と `NUMBER`：`1` は PLS_INTEGER、`1.5` は NUMBER、`'1'` は NUMBER。PLS_INTEGER と INTEGER に `1` は PLS_INTEGER。
    - オーバーロードでは `INTEGER` と `NUMBER` は同じ型です：`1`、`1.5`、NUMBER の変数、INTEGER の変数はすべて PLS-00307（実測）。
    - `CHAR` と `VARCHAR2` は同じ型です：両方のオーバーロードでは CHAR・VARCHAR2 の変数、リテラル、数値、NULL はすべて PLS-00307。
    - `DATE` と `TIMESTAMP`：DATE リテラルは DATE、TIMESTAMP リテラルは TIMESTAMP、テキスト `'2020-01-01'` は PLS-00307。NUMBER と DATE ではテキストは PLS-00307。
    - BOOLEAN は NUMBER にも VARCHAR2 にも合わず PLS-00306。
  - 名前付き引数は各オーバーロードのパラメーター名に従います：`P(A NUMBER, B VARCHAR2)` と `P(A VARCHAR2, B NUMBER)` では `P(A => 1, B => 'x')` も `P(B => 'x', A => 1)` も一つ目。`P(A NUMBER := 1, B NUMBER := 2)` と `P(A NUMBER, B VARCHAR2)` では `P(A => 1, B => 2)` は一つ目、`P(B => 'x', A => 1)` は二つ目です。パラメーターがすべて既定値を持つオーバーロードでは `P;` は PLS-00307 で、`P(2)` と `P('b')` は NUMBER と VARCHAR2 を選びます。
  - パラメーターのモードは選択に加わりません：モードだけが違うオーバーロードはどの呼び出しも PLS-00307 です。選ばれたオーバーロードの OUT パラメーターにリテラルを渡すと、一つのサブプログラムのときと同じく引数の位置で PLS-00363 です。
- **パッケージ。**
  - 仕様がオーバーロードを宣言し、本体がシグネチャーでそれぞれを定義します。仕様のオーバーロードに本体がないときは、仕様の宣言の位置で PLS-00323 "subprogram or cursor 'P' is declared in a package specification and must be defined in the package body" です（SQL*Plus は警告として示し、USER_ERRORS は仕様の名前の位置です。EXECUTE IMMEDIATE による動的な CREATE OR REPLACE PACKAGE BODY は ORA-24344 "A compilation error occurred while creating an object." を投げます）。
  - 本体にだけ宣言されたサブプログラムは非公開で、本体とそのサブプログラムからは呼べますが、外から呼ぶとパッケージのメンバーの名前の位置で PLS-00302 "component 'HIDDEN' must be declared" です。
- **セッションのストアド サブプログラム。** Oracle Database は名前ごとに一つの独立したサブプログラムを持ちます：引数リストの違う二度目の CREATE は OR REPLACE なら置き換え（USER_OBJECTS のオブジェクトは一つ）、OR REPLACE なしなら ORA-00955 "name is already used by an existing object" です。インタープリターはセッションでシグネチャーの違うオーバーロードを保ちます（CREATE OR REPLACE は新しいシグネチャーのオーバーロードを加え、同じシグネチャーのものを置き換えます）。OR REPLACE なしで既にある名前は Oracle Database と同じく ORA-00955 です。選択の規則は上と同じです。
- **未実装で拒否するもの：** ここに挙げていないオーバーロードの他の部分、NOCOPY、AUTHID、仕様のないパッケージ本体、その他のサブプログラムの拒否。

## PL/SQL：Oracle Database Free 23.26 での例外

インタープリターは PL/SQL Language Reference 23 の第 12 章と、第 14 章の Exception Declaration、Exception Handler、EXCEPTION_INIT Pragma、RAISE Statement、SQLCODE Function、SQLERRM Function の各ページに従います。マニュアルに書かれていないことは Oracle AI Database 26ai Free 23.26.4 で実測しました（2026-12-20）。ケースは crates/cobaltite-plsql/tests/cases/exceptions.toml にあります。

- **Oracle がマニュアルと違うところ。** インタープリターはマニュアルに従い、各ケースは `oracle = false` です。
  - 最も外側のブロックの宣言で起きた例外：Example 12-16 は処理されないこと（"ORA-06512: at line 2"）を示しますが、Oracle は同じブロックのハンドラーを実行しました（この例そのもので実測）。入れ子のブロックでは、マニュアルのとおり外側のブロックに渡ります。
  - RAISE_APPLICATION_ERROR の第 3 引数が NULL：マニュアルでは TRUE 以外はエラースタックを置き換えますが、Oracle は TRUE と同じくスタックを残しました。
  - EXCEPTION_INIT の -1000000：マニュアルは -1000000 より大きいコードだけを認めますが、Oracle は受け付けました。どうなるかを書いたページがないので、インタープリターは拒否します。
- **エラースタック。**
  - ORA-06512 の行は、例外を起こした文の始まる行です。代入の 2 行目のエラーは代入の行で報告されます。
  - 処理しないブロックを通る例外は、その 1 行だけを持ちます。
  - `RAISE;` は自分の行を前に加えます：`ORA-06512: at line 8`、次に `at line 5`。
  - ハンドラーの中で起きた例外が先に来て、処理中の例外がその行とともに後に続きます。ハンドラー内のブロックの例外や、処理中の ZERO_DIVIDE に対する `RAISE ZERO_DIVIDE` も同じです。
  - RAISE_APPLICATION_ERROR は TRUE なら下のスタックを残し、なし（または FALSE）なら置き換えます。
  - エラー -20000 から -20999 には `Help:` 行がありません。
- **SQLCODE と SQLERRM。**
  - ハンドラーの外では 0 と `ORA-0000: normal, successful completion` です。ハンドラーが終わった後も同じです。
  - 実行中の最も内側のハンドラーの例外のものです。内側のブロックのハンドラーが終わると外側のものに戻ります。
  - EXCEPTION_INIT のないユーザー定義例外は 1 と `User-Defined Exception` で、処理されなければ ORA-06510 です。
  - SQLERRM は最大 512 バイトで、エラーの詳細（`... value or conversion error: number precision too large`）を含みます。
  - SQLERRM(n) は数値か文字列を受け取り、四捨五入します（-1475.7 は ORA-01476）。SQLERRM(NULL) は NULL、-20000 から -20999 は `ORA-n: ` です。
  - 定義済み例外の SQLERRM(-code) の文面は Table 12-3 の各コードについて実測したものです。DUP_VAL_ON_INDEX、INVALID_NUMBER、TOO_MANY_ROWS の挿入値は空です。
- **コンパイルエラーと報告される位置。**
  - ハンドラーの外の `RAISE;` は PLS-00367 です。変数の RAISE は PLS-00485、宣言されていない名前の RAISE は PLS-00201 で、どちらも名前の位置です。
  - ハンドラーでは、OTHERS と他の例外を並べると PLS-00369、OTHERS が最後でないと PLS-00370、一つの例外が二つのハンドラーにあると PLS-00483 で、いずれも WHEN の位置です。宣言されていない名前は名前の位置で PLS-00201、変数は変数の宣言の位置で PLS-00485 です。一つのハンドラーに同じ例外が二度あってもエラーではありません。
  - これらのハンドラーのエラーの最初のものは、最も外側のブロックではコンパイルを終わらせます。文であるブロックでは、ブロックの位置の "Statement ignored" となり、コンパイルは続きます。
  - EXCEPTION_INIT：後で宣言される例外には名前の位置で PLS-00109、変数には変数の宣言の位置で PLS-00704（コンパイルが終わる）、-1403、0、100 以外の正の数には例外の宣言の位置で PLS-00701 です。
  - 引数付きの SQLCODE と、引数が二つか BOOLEAN の SQLERRM は名前の位置で PLS-00306 です。`SQLCODE := 1` は PLS-00321、代入の値としての例外は PLS-00382 です。
  - ハンドラーから自分のブロックの本体への GOTO、本体からハンドラーへの GOTO は PLS-00375 です。ハンドラーから外側のブロックのラベルへの GOTO は許されます（マニュアルのとおり）。
- **Oracle の動きを説明するページがないため拒否するもの：**
  - ハンドラーの中のハンドラーで起きた例外：Oracle は ORA-01422 だけを、別の挿入値で行番号なしに返しました。
  - RAISE で起こし処理されなかった DUP_VAL_ON_INDEX、INVALID_NUMBER、TOO_MANY_ROWS：Oracle は `... number of rows (1)` を行番号なしに返しました。
  - Oracle のエラーでないコードの SQLERRM（` 99999: non-ORACLE exception `）、2048 バイトを超える RAISE_APPLICATION_ERROR のメッセージ、代入の値以外の式の中の例外。
- **リリース 23 の文面** は 26 と同じです。26ai の Error Help のページ（reference/oracle/database-error-help）には 26ai、21c、19c があり、23ai のものはありません。

<a id="plsql-versions"></a>

## PL/SQL：リリース 19、21、23、26

インタープリターは Oracle Database 19、21、23、26 用です（`kind = "oracle:V"`）。それ以外のリリースは拒否します。Error Help のページには 26ai、21c、19c のタブしかなく、20c と 19 より前のリリースの文面は分からないためです。19 と 21 の文面は Oracle Database 19 や 21 では測っておらず、Error Help のページの 19c と 21c のタブ（docs.oracle.com/en/error-help/db/<error>/、2026-12-21 取得）と Database Error Messages 19・21（reference/oracle/database-error-messages-19.pdf、database-error-messages-21.pdf）から取っています。23 と 26 の文面は 26ai のもので、Oracle AI Database 26ai Free 23.26.4 で測りました（上記）。

- **19 と 21 のメッセージ。** インタープリターが知っているエラーについて、19c と 21c のタブの文面は互いに同じで、26ai と違うのは ORA-00001、ORA-01001、ORA-01006、ORA-01008、ORA-01017、ORA-01410、ORA-01422、ORA-01428、ORA-01722、ORA-01830、ORA-01843、ORA-01898、ORA-04043、ORA-06502、ORA-06503、ORA-06513、ORA-06532 です。crates/cobaltite-plsql/src/run.rs の `old_messages` が返します。インタープリターが出す PL/SQL コンパイラーのメッセージ（PLS-n）は 19、21、26ai で同じです。PLS-00854 から PLS-00863 は 21c だけのものです（拡張イテレーター）。
- **`Help:` 行** は 23 と 26 だけのものです。Database Error Messages 19 と 21 にはこの行がなく、Error Help のページの 19c と 21c のタブにもありません。
- **ORA-03056 と ORA-03057** は Database Error Messages 21 にあり、19 にはありません。Oracle Database 19 では、21 と 26 で ORA-03056 または ORA-03057 となるコンパイルのエラーをインタープリターは拒否します。19 が何を返すかを書いたページがないためです。
- **21c にあって 19 にない機能。** FOR の拡張イテレーターは Oracle Database 21c で入りました（PL/SQL Language Reference 21、1.1.1 と 5.2.2）：ステップ付きの範囲（`BY`）、単一式制御と `REPEAT`、コレクション制御（`VALUES OF`、`INDICES OF`、`PAIRS OF`）、停止述語 `WHILE` とスキップ述語 `WHEN`、`MUTABLE` と `IMMUTABLE`、明示的な反復子の型、複数の制御、カーソル反復制御のカーソル変数と `REVERSE`。Oracle Database 19 には `FOR index IN [REVERSE] lower_bound .. upper_bound` と、明示カーソルまたは問合せのカーソル FOR ループだけがあり、後者はカーソル変数になれず、`REVERSE` もありません（PL/SQL Language Reference 19、FOR LOOP Statement、Cursor FOR LOOP Statement、Restrictions on Cursor Variables）。限定式の `OTHERS` セレクターは Oracle Database 21c の 21.3 で入りました（PL/SQL Language Reference 21、1.1.2；19、`qualified_expression ::=`）。Oracle Database 19 では、これらを使うブロックをインタープリターは拒否します。19 の構文エラーはどのページにもなく、測っていないためです。
- **予約語** は 11.2 から 26 まで同じ 85 語です（crates/cobaltite-plsql-base/src/reserved.rs；PL/SQL Language Reference 19、21、23、26 の Table D-1）。
- **測っていないこと。** Oracle Database 19 と 21 はここでは動かしていません。したがって 19 と 21 の文面、およびそのパーサーの PLS-00103 は測っていません。19 として拒否したブロックが Oracle Database 19 で何を返すかも再現していません。ORA-06512 の `SYS.DBMS_OUTPUT` と `SYS.DBMS_RANDOM` の行番号は 26ai で測ったものです。
- テスト：crates/cobaltite-plsql/tests/versions.rs、および `a_description_with_a_database`（crates/cobaltite-description）。

<a id="plsql-static-sql"></a>
## PL/SQL：Oracle Database Free 23.26 での静的 SQL

インタープリターは PL/SQL Language Reference 23 の第 7 章（Description of Static SQL、Implicit Cursors）、第 14 章の SELECT INTO Statement、付録 B（PL/SQL Name Resolution）に従います。どのページにもないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-20）。ケースは crates/cobaltite-plsql/tests/cases/sql.toml にあり、インタープリターはその SQL を同じデータベースで実行し、どのケースでも Oracle と一致します。

- **名前。** 列は同じ名前の変数を隠します（`WHERE N = N` は各行で真）。列でない変数は、ブロックのラベル付き（`B.N`）も含め、バインド変数です。
  - インタープリターは DBMS_SQL.PARSE でデータベースに各文を解析させ、名前の位置で ORA-00904 か ORA-00984（`VALUES (K, T)`）が出たらその名前をバインド変数にします。
- **SELECT INTO。**
  - 行がない：ORA-01403、行番号は文の始まる行。ターゲットは元のまま、SQL%ROWCOUNT は 0。
  - 二行以上：処理されなければ `ORA-01422: exact fetch returned more than the requested number of rows (1)` で、ORA-06512 行はなし。処理されればターゲットは最初の行、SQL%ROWCOUNT は 1、SQLERRM の挿入は空。
  - 数値でないテキストを NUMBER に、または短すぎる VARCHAR2 に入れると、代入と同じく ORA-06502。DATE を VARCHAR2 に入れると NLS_DATE_FORMAT（`31-JAN-24`）。
  - レコードのターゲット（`%ROWTYPE` または `TYPE RECORD`）は列を位置の順に受け取り、代入と同じく変換します：NUMBER、VARCHAR2、DATE のフィールドを持つレコードに他の型の列で `SELECT NAME, ID, D INTO R` すると、文の行で ORA-06502 `character to number conversion error` になります。DATE の列を DATE のフィールドに入れると NLS_DATE_FORMAT で読みます。
  - レコードのフィールド数は SELECT INTO の列数と同じで、スカラーの SELECT INTO のターゲット数も列数と同じです：列が少ないと `PL/SQL: ORA-00913: too many values`、多いと `PL/SQL: ORA-00947: not enough values`、位置は INTO リストの後のトークン（`FROM`）で、文の始まりに `PL/SQL: SQL Statement ignored` が付きます。レコードが SELECT INTO のほかのターゲットと一緒にあると、文の始まりに PLS-00494、レコードの位置に `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause`、文の始まりに SQL Statement ignored です（Oracle Free 23.26.4 で実測）。
- **SQL%ROWCOUNT、SQL%FOUND、SQL%NOTFOUND、SQL%ISOPEN。**
  - 最初の文の前：NULL、NULL、NULL、FALSE。
  - INSERT、UPDATE、DELETE の後：処理した行数。行があれば FOUND は TRUE。
  - COMMIT、ROLLBACK、ROLLBACK TO、SAVEPOINT の後：0、FOUND は FALSE。
  - データベースのエラー（ORA-00001）の後：0。
- **データベースのエラー。** ORA-00001 には詳細の ORA-03301 行と文の ORA-06512 行が付きます。SQLERRM は二行とも含み、SQLCODE は -1、DUP_VAL_ON_INDEX で処理できます。
- **コンパイルのエラー。**
  - 名前の ORA-00904：名前の位置に `PL/SQL: ORA-00904: "NN": invalid identifier`、文の始まりに `PL/SQL: SQL Statement ignored`。コンパイルは次の文へ続きます。DBMS_SQL も同じメッセージと位置です。
  - 定数のターゲット：PLS-00403、宣言されていないターゲット：PLS-00201。どちらもターゲットの位置に `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause` が付き、文は無視されます。
  - `SQL%BOGUS`：属性の位置に PLS-00207、Statement ignored。
- **WITH、LOCK TABLE、SET TRANSACTION**（2026-12-21 に実測）。DBMS_SQL.PARSE は `WITH W AS (SELECT N FROM T) SELECT N FROM W` を受け付け、DESCRIBE_COLUMNS はその列を返します。`LOCK TABLE T IN SHARE MODE` と `SET TRANSACTION READ ONLY` も列なしで受け付けます。
  - `WITH ... SELECT ... INTO` はその行を得て、SQL%ROWCOUNT は 1 です。WITH 句の中の PL/SQL の変数も、ほかの場所と同じくバインド変数です。
  - LOCK TABLE：SQL%ROWCOUNT は 0、SQL%FOUND は FALSE です。
  - SET TRANSACTION：SQL%ROWCOUNT は 0 です。LR 23 の 7-51 が言うとおり、トランザクションの最初の文でなければなりません：始まったトランザクションの後では Oracle は ORA-01453 "SET TRANSACTION must be first statement of transaction" を返します。
- **BULK COLLECT INTO**（LR 23 第 13 章 BULK COLLECT Clause、13-26。2026-12-21 に実測）。ケースは sql.toml にあります。
  - すべての行がコレクションに入り、SQL%ROWCOUNT はその行数です。行がないときは例外を発生させず、コレクションは空（COUNT 0）、SQL%ROWCOUNT は 0、SQL%FOUND は FALSE、SQL%NOTFOUND は TRUE です。
  - コレクションは丸ごと置き換わります：連想配列が持っていた要素は消え（二行の前に a(5) と a(10) があっても、後は a(1) と a(2) だけ）、null のネストした表は初期化されます。
  - 列は代入と同じように要素の型に変換されます：数値は VARCHAR2 のコレクションへ、数のテキストは NUMBER のコレクションへ。
  - VARCHAR2 で索引付けした連想配列は、ターゲットの位置に PLS-00657、同じ位置に `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause`、文の始まりに `PL/SQL: SQL Statement ignored` を返します。コレクションでないターゲットはインタープリターが拒否します。Oracle の PLS-00497 は別の位置（スカラーのときは文の始まり、レコードのときはターゲット）に出るためです。
- **RETURNING INTO**（LR 23 第 14 章 RETURNING INTO Clause、14-157 から 14-160。2026-12-21 に実測）。ケースは sql.toml にあります。
  - RETURNING 式 INTO 変数の INSERT、UPDATE、DELETE は行の値を変数に入れ、SQL%ROWCOUNT は 1 です。レコードのターゲットは行の各フィールドを受け取ります。
  - 行がないときはターゲットは元の値のままで、SQL%ROWCOUNT は 0、SQL%FOUND は FALSE です。RETURNING の式の中の PL/SQL の変数はバインド変数です。
  - 二行以上は ORA-01422 `exact fetch returned more than the requested number of rows DML Returning: Too many rows`（メッセージ全体で 99 文字）で、その変更は失敗した PL/SQL の文と同じく取り消され、最初の行がターゲットに入ります。そのハンドラーの中では SQL%ROWCOUNT は UPDATE と DELETE で 2（二行でも三行でも）、MERGE で 0 で、EXECUTE IMMEDIATE も同じです（2026-12-21 に Oracle AI Database 26ai Free 23.26.4 で、SQL*Plus と sql.toml、cursors.toml で実測）。RETURNING INTO のある静的 MERGE は Oracle 23.26.4 では動きます（実測）が、パーサーは拒否したままです。
  - コンパイルのとき：宣言されていないターゲットはターゲットの位置に PLS-00201、定数は PLS-00403 で、どちらも同じ位置に `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause`、文の始まりに `PL/SQL: SQL Statement ignored` が付きます。RETURNING の式よりターゲットが少ないか多いときは、文の後ろのセミコロンの位置に ORA-00947 か ORA-00913、文の始まりに SQL Statement ignored が付きます。レコードのフィールド数が式の数と違うときも同じです。
  - レコードがほかのターゲットと一緒にあると、DML 文の位置に PLS-00494 `coercion into multiple record targets not supported`、最初のターゲットの位置に `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause`、DML 文の位置に SQL Statement ignored です（2026-12-21 に Oracle AI Database 26ai Free 23.26.4 で実測）：
    - `INTO r, x`、`INTO x, r`、`INTO r, s`、定数 c の `INTO r, c`、宣言されていない zz の `INTO r, zz` も同じです（PLS-00201 は出ない）；
    - `RETURNING N INTO r, x` は ORA-00913 ではなく PLS-00494 です：レコードを値の数より先に調べます；
    - FORALL の中では位置は FORALL ではなく DML 文のものです；
    - `INTO zz, r` は PLS-00201 と zz の位置の ORA-03057 だけです：レコードの前に誤ったターゲットがあるとそのエラーだけです；
    - RETURNING BULK COLLECT INTO でも、レコードまたはレコードのコレクションがほかのターゲットと一緒にあると同じです（`INTO r, xs`、`INTO xs, rc`、`INTO rc, rc2`、`INTO rc, zz`）。スカラー x の `INTO x, rc` は文の位置に PLS-00497 と PLS-00494、ORA-03057 が一つで、拒否したままです。
  - 拒否するもの：数値、テキスト、日付以外の型のターゲット（DATE は NLS_DATE_FORMAT のテキストで返る）。
- **RETURNING BULK COLLECT INTO**（LR 23 第 13 章 BULK COLLECT Clause、FORALL Statement、第 14 章 RETURNING INTO Clause、EXECUTE IMMEDIATE Statement。2026-12-21 に Oracle Free 23.26.4 で測定）。ケースは sql.toml にあります。
  - 結論：クエリの BULK COLLECT INTO と同じです。各コレクションはすべての行の値を要素の型に変換して受け取り、全体が置き換わります。
  - 行：
    - 三行の UPDATE：SQL%ROWCOUNT は 3、SQL%FOUND は TRUE、三つの要素が順に入ります。
    - 行がないとき：SQL%ROWCOUNT は 0、SQL%FOUND は FALSE、SQL%NOTFOUND は TRUE で、コレクションは空です。
    - 連想配列は元の要素を失います（a(5) と a(10) はなくなります）。
    - 数値は VARCHAR2 のコレクションに、数値のテキストは NUMBER のコレクションに入ります。RETURNING の式の中の PL/SQL 変数はバインド変数です。
    - DATE、RAW、BOOLEAN のコレクションも使えます。
    - RETURNING 付きの INSERT ... SELECT は ORA-03049、INSERT ... VALUES は要素一つです。
  - VARRAY：
    - LIMIT より多い行は ORA-22165 `given index [n+1] must be in the range of [1] to [n]` です。
    - VARRAY は入る n 個の要素を保ちます（三行を VARRAY(2) に入れると 1 と 2）。
    - 文は取り消されます（二行の DELETE を VARRAY(1) に入れると二行とも残ります）が、ハンドラーの中の SQL%ROWCOUNT は文が処理した行数（2）のままです。
    - 小さすぎる VARRAY への SELECT BULK COLLECT も同じエラーと要素で、SQL%ROWCOUNT は n です。
  - FORALL：
    - すべての反復の行がまとめて入ります（一行ずつ削除する二つの DELETE：要素二つ、SQL%ROWCOUNT は 2）。
    - どの反復にも行がないとコレクションは空になります。
    - ある反復が失敗する（ORA-12899）と FORALL は止まり、コレクションにはそれより前の反復の行が入ります（SQL%ROWCOUNT は 1、要素一つ）。
    - ある反復が VARRAY をあふれさせると ORA-22165 で、その反復は取り消され、前の反復は残り、SQL%ROWCOUNT にはその反復の行も入ります（二つの DELETE を VARRAY(1) に：SQL%ROWCOUNT は 2、要素一つ、削除は一行）。
  - EXECUTE IMMEDIATE：
    - `'... RETURNING N INTO :1' RETURNING BULK COLLECT INTO c` は複数行、USING 付き、行なしで使えます。
    - RETURNING なしで DML の文字列に BULK COLLECT INTO を使うと ORA-01008 です。
  - 静的 DML のコンパイルエラー：
    - スカラーのターゲットは文の始まりに PLS-00497 `cannot mix between single row and multi-row (BULK) in INTO list` です。
    - レコードのターゲットはターゲットの位置に PLS-00497 です。
    - VARCHAR2 をキーとする連想配列は PLS-00657 です。
    - 宣言されていないターゲットは PLS-00201 です。
    - 定数は PLS-00308 `this construct is not allowed as the origin of an assignment` と PLS-00403 です。
    - どれもターゲットの位置に `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause`、文の位置に `PL/SQL: SQL Statement ignored` が付きます。
    - ターゲットが少なすぎるか多すぎるときは、セミコロンの位置に ORA-00947 か ORA-00913 です。
  - EXECUTE IMMEDIATE のコンパイルエラー：ターゲットの位置に PLS-00497 か PLS-00657 だけです。
- **FORALL**（LR 23 第 13 章 FORALL Statement、第 14 章 FORALL Statement、14-105 から 14-107。2026-12-21 に実測）。ケースは sql.toml にあります。
  - DML 文は各添字について実行されます。反復変数はその中でコレクションの添字 `a(i)` としてだけ使え、バインド配列としてバインドされます。SQL%ROWCOUNT はすべての反復の行数です。
  - エラーが起きると FORALL は止まります：それまでの反復の行は残り、後の反復は実行されず、そのハンドラーの中では SQL%ROWCOUNT がそれまでの行数です（実測：3 つのうち 2 つ目が重複で、行数は 1）。
  - INDICES OF の疎な連想配列と VALUES OF の PLS_INTEGER のコレクションは、持っている添字を返します。
  - 反復変数を式の中で使うと、その位置に PLS-00430、DML 文の位置に PLS-00435 が出ます。それを添字とするコレクションがない DML 文では PLS-00435 だけです。
  - SQL%BULK_ROWCOUNT(i) は FORALL の添字で索引付けした連想配列で、各反復の行数です（10 .. 12 なら 10、11、12）。ほかの SQL 文の後も残り、後の FORALL が置き換えます。範囲外の添字は ORA-06532 `subscript outside of limit`、FORALL の前は ORA-06531 `Reference to uninitialized collection` です（2026-12-21 に実測）。
  - FORALL を止めたエラー（ORA-00001、ORA-01422、ORA-22165）の後、失敗した反復とその後の反復の SQL%BULK_ROWCOUNT は 0、添字の外は ORA-06532 です（2026-12-21 に Oracle AI Database 26ai Free 23.26.4 で実測：三つのうち二つ目が重複のとき 1、0、0）。
  - **スカラーまたはレコードへの RETURNING INTO**（BULK COLLECT なし。LR 23 第 13 章 FORALL Statement、第 14 章 RETURNING INTO Clause。マニュアルには書かれていない。2026-12-21 に Oracle AI Database 26ai Free 23.26.4 で実測）。結論：最初の反復は一行を返せ、後の反復は返せません。
    - 最初の反復：行がなければターゲットはそのまま、一行ならターゲットに入り、二行以上は TOO_MANY_ROWS で最初の行がターゲットに入り、SQL%ROWCOUNT は 2 です。単独の文と同じです。
    - 後の反復が行を返すと TOO_MANY_ROWS です。最初の反復に行がなくても同じです（`nums(9, 1)`、三つ目の `(9, 8, 2)`）。その変更は取り消され、前の反復は残り、ターゲットは最初の反復が入れた値のままです。
    - ハンドラーの中の SQL%ROWCOUNT：前の行数に、UPDATE と DELETE では 1（その反復が三行でも）、INSERT と MERGE では 0 を加えたもの。例：一行ずつの二つの UPDATE で 2、`nums(9, 1)` で 1、二つの INSERT で 1。
    - 後の反復に行がなければエラーではありません（`nums(1, 9)`：SQL%ROWCOUNT 1、最初の反復の値）。
    - SAVE EXCEPTIONS 付きでは、それを起こした反復はそれぞれ ERROR_CODE 1422 で保存され、行数に数えず、ほかの反復は続きます（`nums(1, 2, 9)`：ORA-24381、SQL%ROWCOUNT 1、添字 2 に一つ。`nums(9, 1, 2)`：2 と 3 に二つ）。
    - 処理されないとき：`ORA-01422: exact fetch returned more than the requested number of rows (1)` で、ORA-06512 の行はありません。SELECT INTO と同じです。
  - **SAVE EXCEPTIONS と SQL%BULK_EXCEPTIONS**（LR 23 第 13 章 FORALL Statement、Handling FORALL Exceptions After FORALL Statement Completes、第 14 章 FORALL Statement、14-105 から 14-107。2026-12-21 に実測）。
    - 各反復のエラーは保存され、反復は続きます。エラーがあれば反復の後で ORA-24381 `error(s) in array DML` を発生させ、SQLCODE は -24381、位置は FORALL の行です。エラーがなければ何も発生せず、SQL%BULK_EXCEPTIONS.COUNT は 0 です。OCI での実測では、処理されない ORA-24381 でブロックはエラーなしに終わります（SQL*Plus はエラーと失敗した反復を表示します）。マニュアルは発生させると述べるので、そのケースは `oracle = false` です。
    - SQL%BULK_EXCEPTIONS(i).ERROR_INDEX は 1 から数えた反復の番号です（`t(10, 1, 20, 2)` のエラーは 2 と 4、疎な連想配列の INDICES OF でキーが 100 から 400 でも 2 と 4）。`.ERROR_CODE` は正の ORA エラーコードです（重複は 1）。SQL%ROWCOUNT は正常に終わった反復の行数です（4 回のうち 2）。
    - FORALL の前は SQL%BULK_EXCEPTIONS.COUNT も `(i)` も ORA-06531、添字 0 や COUNT より大きい添字は ORA-06532、NULL の添字は ORA-06502 "NULL index table key value" です。
  - 下界が上界より大きい範囲（`FORALL i IN 5 .. 1`、または INDICES OF ... BETWEEN）は何もしません：SQL%ROWCOUNT、SQL%FOUND、SQL%BULK_ROWCOUNT、SQL%BULK_EXCEPTIONS はそのままです（実測：前に更新した行は残り、SQL%BULK_ROWCOUNT(1) は ORA-06531 のまま）。
  - 空のコレクションの VALUES OF は反復しません：SQL%ROWCOUNT は 0、SQL%FOUND は FALSE、SQL%BULK_ROWCOUNT は空（添字は ORA-06532）、SQL%BULK_EXCEPTIONS.COUNT は 0 です。
  - **FORALL ... INDICES OF と VALUES OF**（LR 23 第 14 章 FORALL Statement、14-106 と 14-107。2026-12-21 に Oracle Free 23.26.4 で実測）。ケースは forall.toml にあります。
    - コンパイル時、各エラーの後にはキーワード INDICES または VALUES の位置に `PL/SQL: Statement ignored` が付き、DML 文は検査されません（PLS-00435 は出ません）：宣言されていない名前は名前の位置で PLS-00201、コレクションでない変数や VARCHAR2 で索引付けした連想配列は名前の位置で PLS-00668 `Type of expression should be a collection type` です。
    - VALUES OF：どの要素の VARRAY も型の VARRAY の位置で PLS-00707 `unsupported construct or internal error [2645]`、要素が PLS_INTEGER、BINARY_INTEGER またはその副型（NUMBER、INTEGER、レコード）でないコレクションは型の TABLE の位置で PLS-00667 `Element type of associative array should be pls_integer or binary_integer` です。BINARY_INTEGER、NATURAL、SIMPLE_INTEGER、POSITIVE は使えます。
    - INDICES OF はレコードの要素の連想配列（DML 文では `a(i).n` を使えます）、疎なネスト表、BETWEEN 付きの VARRAY を受け付けます。VALUES OF は疎な PLS_INTEGER のネスト表で削除された要素を飛ばします。
    - コレクションにない要素（連想配列にそのキーがない、削除された要素、末尾を超える、VARRAY の添字 0、初期化されていないコレクション）はその反復の位置で ORA-22160 `element at index [i] does not exist` です：SQL%ROWCOUNT はそれまでの反復の行数です（1、1、2、0、0）。VALUES OF の NULL の値はそれまでの反復の後に ORA-22160 `element at index [null] does not exist` です（SQL%ROWCOUNT は 1）。SAVE EXCEPTIONS ではどちらも保存されます：ORA-24381、SQL%ROWCOUNT 2、ERROR_INDEX 2、ERROR_CODE 22160。
  - 拒否するもの：DML 文の中のスカラーへの RETURNING INTO（Oracle は ORA-01422 DML Returning: Too many rows を返す。RETURNING BULK COLLECT INTO は実装済み、上を参照）。
- **WHERE CURRENT OF**（LR 23 第 14 章 UPDATE Statement Extensions、DELETE Statement Extension、第 7 章 7-53、SELECT FOR UPDATE and FOR UPDATE Cursors、SQL Language Reference 23、SELECT、FOR UPDATE Clause。Oracle Free 23.26.4 で実測）。ケースは cursors.toml と tests/sessions.rs にあります。
  - UPDATE と DELETE は、FOR UPDATE で宣言した明示カーソルの最後の FETCH が取った行を変更し、SQL%ROWCOUNT は 1 です。次の FETCH で次の行に移り、再び FETCH しなくても同じ行を変更し、COMMIT や ROLLBACK の後でも現在の行を変更します。
  - FETCH の前、または行を取らなかった FETCH の後は ORA-01410 `The ROWID is invalid.`、開いていないか閉じたカーソルは ORA-01001 `cursor number is invalid or does not exist` で、どちらも文の ORA-06512 の行を伴います。
  - コンパイル時、カーソル名の位置で：FOR UPDATE のないカーソルは PLS-00404 `cursor 'C' must be declared with FOR UPDATE to use with CURRENT OF`、宣言されていない名前は PLS-00201、カーソル変数は PLS-00413 `identifier in CURRENT OF clause is not a cursor name` です。同じ位置に `PL/SQL: ORA-03058: "C": invalid cursor name in WHERE CURRENT OF clause` があり、文の位置に `PL/SQL: SQL Statement ignored` があります。
  - データベースがあるときは、カーソル問合せが最後に ROWID を余分な列として選び、FETCH がそれを取り出し、文はその値を持つ `ROWID = :placeholder` になります。答えを使うときは、カーソル問合せがその列を返し、ROWID はプレースホルダーで、UPDATE や DELETE の答えは書かれたとおりの文（`WHERE CURRENT OF C`）です。このカーソルと文を持つ保存サブプログラムも同じ経路です（tests/sessions.rs）。
- **静的 SQL の 8191 文字のテキストのバインド変数**（2026-12-21 に Oracle Free 23.26.4 で実測。クライアントはテキストを VARCHAR2(8191)、32764 バイトでバインドします。上記参照）。ケースは sql.toml。
  - 8191 文字の `LENGTH(:1)` は 8191 です。
  - `SELECT S INTO :1` と `SELECT ROWID INTO :1` はそのような変数に書き込みます（LENGTH は 3 と 18）。
  - `WHERE ROWID = :1` は ORA-01410 `The ROWID is invalid.`、`WHERE DUMMY = :1` は ORA-01722 で 'X' を数値に変換できないエラーです。'01-JAN-24' を空白で 8191 文字にしたものを DATE 変数に代入すると DATE '2024-01-01' と等しくなります。
- **列とターゲットの数が違う SELECT INTO**（2026-12-21 に実測）：列がターゲットより多いときは ORA-00947 `not enough values`、少ないときは ORA-00913 `too many values` で、ターゲットの後ろのトークン（FROM、WHERE、またはセミコロン）の位置、文の始まりに SQL Statement ignored が付きます。
- **DATE、TIMESTAMP、RAW、ROWID、BOOLEAN の列と変数**（LR 23 第 4 章 PL/SQL Data Types。2026-12-21 に Oracle Free 23.26.4 で実測）。ケースは sql.toml、保存サブプログラムは同じ経路です（sessions.rs）。
  - DBMS_SQL.DESCRIBE_COLUMNS は DATE 12、TIMESTAMP 180、RAW 23、ROWID 11、BOOLEAN 252 を返します。SELECT INTO でこれらの型と ROWID の変数を使えます：DATE は 31-JAN-24、TIMESTAMP はリテラルと等しく、RAW(3) は A1B2C3（LENGTH 6、十六進の文字）、ROWID は 18 文字、BOOLEAN は true です。
  - RAW(n) は大文字の十六進の文字を持ちます：RAW(3) := 'ABC' は 0ABC（LENGTH 4）、2n 文字を超えると ORA-06502 `raw variable length too long` です。RAW から VARCHAR2 へは十六進の文字列、ROWID から VARCHAR2 へは 18 文字です。
  - UPDATE の WHERE 句で、それぞれの型としてバインドした RAW、DATE、BOOLEAN の変数はその行を見つけます。
  - DATE や RAW を RETURNING で DATE や RAW の変数に入れると、テキストとして返してから変換します。
  - 答えを使うときは値がテキストで渡り、同じように変数に入ります（blocks_of_pl_sql_by_the_interpreter）。
- **SQL のコンパイルのエラー**（2026-12-21 に Oracle Free 23.26.4 で実測）。ケースは sql.toml にあります。Oracle はこれらのエラーをエラー・メッセージの位置と文面で報告しますが、DBMS_SQL は一部を別の位置や別の文面で報告します。インタープリターは Oracle の行、列、メッセージを使います。
  - ORA-00942：SELECT、INSERT、UPDATE、DELETE のいずれも表名の位置に `PL/SQL: ORA-00942: table or view does not exist`。DBMS_SQL も表名の位置ですが、`"COBALTITE"."NO_SUCH_T"` と書きます。
  - ORA-00932：`expression is of data type X, which is incompatible with expected data type Y` で、DBMS_SQL のかっこ内の式はありません。比較では比較の位置（`=`、`<`、`IN`、`BETWEEN`、`D = N + 1`、`1 = (SELECT D ...)`、CASE WHEN も同じ）に、UPDATE の SET 句では DBMS_SQL と同じく式の位置に出ます。
  - ORA-00904、ORA-00984、ORA-00918 は DBMS_SQL と同じく名前か列の位置、ORA-22848 は BLOB 列の位置、ORA-00934 はグループ関数の位置、ORA-01790 は最初の問合せの列の位置、ORA-01789 は SELECT の位置、INSERT の ORA-00947 と ORA-00913 は VALUES か表の位置（副問合せはその SELECT の位置）、ORA-00909 は関数の位置、ORA-00925 は表の位置、ORA-00928 は引数の位置、ORA-00911 は `#` の位置、ORA-02000 と ORA-00903 はセミコロンの位置です。
  - FROM のない SELECT INTO の ORA-00923 は、ターゲットの後ろにトークンがあればその位置（`SELECT N INTO v PLSQL_T` と `SELECT N INTO v NOFROM PLSQL_T`）、ターゲットの後にトークンがなければ名前の位置に ORA-00904 です。
  - ORA-00936 は式が欠けているセミコロンかトークンの位置です。INTO の後で FROM の前の ORA-00936 と ORA-00907 は INTO の位置です。INTO を除いた文面では DBMS_SQL が FROM を指すためです（`SELECT N, INTO v`、`SELECT COUNT(* INTO v FROM ...`）。
  - ORA-03047 と ORA-03049 はそのトークンまでの文を書かれたまま引用し、最初の語は大文字です。長いときは `...` の後に最後の 30 文字を、語の途中で切らずに付けます：`...n into v from PLSQL_T whr `（26 文字）、`...n into v from PLSQL_T where n `（30 文字）、`SELECT 1 from dual whr `（`...` なし）。
  - GROUP BY の ORA-00979 と ORA-00937 は Oracle が実行時に ORA-06512 で発生させるもので、ORA-06550 ではありません。DBMS_SQL は解析で拒否するため、インタープリターは文を実行させ、データベースが発生させます。
  - 拒否するもの：どのページにもないその他のコンパイルのエラー。CREATE PACKAGE の ORA-03047 と ORA-03049（その文面は複数の宣言から来ており、文の元のテキストではないため）。

### その他の型の静的 SQL

インタープリターは PL/SQL Language Reference 23 第 7 章 "Description of Static SQL" と SQL Language Reference 23 第 2 章 "Data Types"（INTERVAL YEAR TO MONTH Data Type、INTERVAL DAY TO SECOND Data Type、NCHAR Data Type、NVARCHAR2 Data Type、UROWID Data Type）に従います。どのページにもないものは 2026-12-21 に Oracle AI Database 26ai Free 23.26.4 で実測しました。ケースは crates/cobaltite-plsql/tests/cases/static_types.toml にあり、Oracle でもインタープリターでも実行します。

- **DBMS_SQL の型コード。** INTERVAL YEAR TO MONTH は 182、INTERVAL DAY TO SECOND は 183、NCHAR は 96 で NATIONAL_CHARACTER は 2、NVARCHAR2 は 1 で 2（Pro*COBOL Programmer's Guide 10.2、Table 10-4、10-12）、UROWID は 208、CLOB と NCLOB は 112、BLOB は 113 です。DESCRIBE は 182 に年の精度、183 に日の精度と秒の小数位を返し、そのような列の %ROWTYPE フィールドはそれを持ちます（YEAR(3) は 123-4 を受け付け、1111-0 は ORA-01873 で、INTERVAL YEAR(3) TO MONTH への代入と同じです）。
- **INTERVAL。** SELECT INTO、BULK COLLECT、FETCH、カーソル FOR ループは INTERVAL 列を INTERVAL 変数、%ROWTYPE フィールド、コレクションの要素に入れます。WHERE の INTERVAL 変数はそのテキストとしてバインドされ、その行を見つけます。INTERVAL 列を VARCHAR2 に入れると既定の書式で変換されます：`+01-02` と `+03 04:05:06.700000`。
- **NCHAR と NVARCHAR2。** SELECT INTO で NCHAR(5) と NVARCHAR2(7) の変数に、NCHAR(5) の `AB` と NVARCHAR2(7) の `xy簇` から `AB   `（長さ 5）と `xy簇`（長さ 3、LENGTHB は 6）が入ります。VARCHAR2(10) と CHAR(10) に入れると `AB   `（5）と `xy簇     `（CHAR の 10 バイト）です。国家文字セットの変数は WHERE でその行を見つけ、NVARCHAR2 の表への BULK COLLECT も動きます。`xy簇` に NVARCHAR2(2) は ORA-06502 "character string buffer too small" です。
  - NCHAR または NVARCHAR2 列の %ROWTYPE フィールドは国家文字セットの種類を保ちます：NVARCHAR2 のフィールドを持つレコードと NCHAR のフィールドを持つレコードは互換で、どちらも CHAR や VARCHAR2 のフィールドを持つレコードとは互換ではありません（どちらの向きも PLS-00382、実測は `a := b` で位置は代入）。NCHAR(7) 列のフィールドは NCHAR(7) です（`ab` を埋めた LENGTHB は 14）。
- **UROWID**（SQL Language Reference 23 第 2 章 "UROWID Data Type"）。SELECT INTO で VARCHAR2(100) に入れると rowid の 18 文字で、同じ行の ROWID と等しくなります。VARCHAR2(5)、CHAR(5)、NVARCHAR2(5)、レコードのフィールドに入れると "character string buffer too small" の付かない ORA-06502 です（ROWID 列を VARCHAR2(5) に入れるときや長すぎるテキストにはその詳細が付きます）。UROWID 変数は拒否します：有効な rowid だけを受け付け、`u := 'abc'` は ORA-01410 です。
- **LOB。** SELECT INTO で VARCHAR2(50) に CLOB `clob text` から `clob text`、CHAR(12) に `clob text   `、NCLOB `nclob` から NVARCHAR2(50) に `nclob` が入ります。短い VARCHAR2(3)、VARCHAR2(3) のレコード フィールド、NVARCHAR2(2) に入れると詳細のない ORA-06502 です。CLOB を RAW に入れるとコンパイルで ORA-00932（BINARY を期待）です。インタープリターは BLOB を拒否します：Oracle は HEXTORAW('0A0B') を RAW(50) に入れると `0A0B`、RAW(1) なら ORA-06502、VARCHAR2 に入れるとバイトを文字にしたものになります。
  - インタープリターには列の LOB ロケータ型がありません（DBMS_LOB はブロック内の LOB 用です）。その理由で BLOB 列を拒否します。
- **SQL の中のレコードとコレクション**（LR 23 第 7 章 "Description of Static SQL"）。式（WHERE、`WHERE N = c(1) AND N = r.N`）の中で、レコード変数のフィールド `r.f` とコレクション変数の要素 `c(i)` は値です。インタープリターはそれぞれをフィールドまたは要素の型のバインド変数にします（以前はデータベースに任せて ORA-00904 `"R"."N": invalid identifier` になっていました）。レコード全体（`WHERE N = r`）や連想配列（`WHERE N = c`）はその名前の位置に PLS-00382 "expression is of wrong type" で、`PL/SQL: SQL Statement ignored` を付けません。ブロックのネスト表や varray はその名前の位置に PLS-00642 "local collection types not allowed in SQL statements" で、コンパイルはその後も続きます（実測では後に別の PL/SQL エラーがあります）。

<a id="plsql-cursors"></a>
## PL/SQL：Oracle Database Free 23.26 でのカーソルと動的 SQL

インタープリターは PL/SQL Language Reference 23 の第 7 章（PL/SQL Cursors：明示カーソル、明示カーソルの属性、パラメータ付きカーソル、カーソル変数）、第 8 章（PL/SQL Dynamic SQL、Native Dynamic SQL、EXECUTE IMMEDIATE Statement、Repeated Placeholder Names in Dynamic SQL Statements）、第 13 章（BULK COLLECT Clause）、第 14 章のページ（Explicit Cursor Declaration and Definition、Cursor Variable Declaration、OPEN Statement、OPEN FOR Statement、FETCH Statement、CLOSE Statement、Named Cursor Attribute、Cursor FOR LOOP Statement、EXECUTE IMMEDIATE Statement、RETURNING INTO Clause）に従います。どのページにもないことは Oracle AI Database 26ai Free 23.26.4 で測りました。ケースは crates/cobaltite-plsql/tests/cases/cursors.toml にあり、インタープリターはデータベース上で実行し、すべて Oracle と一致します。

- **カーソルの属性。**
  - 開いたカーソルの最初の FETCH 前：`%ISOPEN` は TRUE、`%FOUND` と `%NOTFOUND` は NULL、`%ROWCOUNT` は 0。FETCH 後は TRUE/FALSE と取得した行数、失敗した FETCH 後は `%FOUND` が FALSE、`%NOTFOUND` が TRUE で `%ROWCOUNT` は変わりません。
  - 開いていないカーソル：`%ISOPEN` は FALSE、`%FOUND`・`%NOTFOUND`・`%ROWCOUNT` は INVALID_CURSOR（ORA-01001）を発生させます。開いていない FETCH と CLOSE も同じです。
  - 開いているカーソルをもう一度 OPEN すると ORA-06511 になり、OPEN 文の ORA-06512 行が二行付きます（実測）。
- **カーソル変数。** 弱い REF CURSOR と SYS_REFCURSOR は静的な問合せまたは動的文字列 `[USING ...]` で開き、OPEN FOR で再度開けます。`cv2 := cv; OPEN cv; CLOSE cv;` の後、`cv2%ISOPEN` は TRUE ですが、`cv2` からの FETCH は ORA-01001 を起こします（実測）。
- **強い REF CURSOR RETURN。**
  - `TYPE t IS REF CURSOR RETURN r`：`r` はレコード型でなければなりません。別の型は REF の位置に PLS-00362 でコンパイルが終了し、宣言されていない名前はその位置に PLS-00201 でコンパイルが終了します（実測）。
  - 静的な `OPEN cv FOR SELECT ...` は列数と各列が対応するフィールドに代入できるかを検査し、不一致は SELECT の位置に PLS-00382、OPEN の位置に `PL/SQL: SQL Statement ignored` です。NUMBER と VARCHAR2 は相互に変換でき、DATE を NUMBER に入れると PLS-00382、DATE を DATE と VARCHAR2 に入れるのは可です（実測）。強いカーソルの動的な `OPEN cv FOR` はカーソル変数の位置に PLS-00455、OPEN の位置に `PL/SQL: Statement ignored` です（実測）。
  - 代入と引数：弱いカーソル変数（SYS_REFCURSOR を含む）と強いカーソルは相互に適合します。二つの強い型は、RETURN レコードが同じでも、同じ宣言の型でなければ適合しません（代入と RETURN は値の位置に PLS-00382、呼び出しは PLS-00306、実測）。
  - RETURN レコードとフィールド数が違うレコードへの FETCH は FETCH の位置に PLS-00394 と `PL/SQL: SQL Statement ignored` です（実測）。
- **FETCH の BULK COLLECT。**
  - `FETCH c BULK COLLECT INTO collections [LIMIT n]` は各列の値でターゲットのコレクションを置き換えます。ネスト表、varray、PLS_INTEGER キーの連想配列が使え、複数のターゲットも可能です。`%ROWCOUNT` は取得した行数の累計です。LIMIT 行ちょうどを取得したとき `%FOUND` は TRUE、LIMIT の前にカーソルが終わったときと LIMIT なしでは FALSE、`%NOTFOUND` はその逆です。空の取得ではコレクションは空で COUNT 0、`%ROWCOUNT` は変わりません（実測）。
  - LIMIT は 0 より大きい数でなければなりません。テキストリテラルや NULL は FETCH の位置に PLS-00438（`value in LIMIT clause: ' NULL'` または `'x' use is invalid`、FETCH の位置に `PL/SQL: SQL Statement ignored`）、BULK のない LIMIT は FETCH の位置に PLS-00439、実行時の 0 や負の数は ORA-06502、NULL の変数は ORA-06500 です（実測）。
  - スカラーのターゲットはターゲットの位置に PLS-00497 だけ、VARCHAR2 キーの連想配列はターゲットの位置に PLS-00657 だけ、問合せの列数がターゲットの数と違う弱いカーソル変数は ROWTYPE_MISMATCH ORA-06504 です（実測）。
  - `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` も使え、SQL%ROWCOUNT は行数です。その中の LIMIT は構文エラー（PLS-00103）です。BULK COLLECT や INTO 付きの静的な `OPEN FOR` 問合せは Oracle の SQL パーサーが ORA-03049 で拒否し、インタープリターも拒否します。
- **カーソル変数の FOR ループ。** 強いカーソル変数の `FOR r IN cv` は RETURN レコード型を使います。弱いカーソル変数には明示的な反復型（レコード、または NUMBER などのスカラー）が必要で、なければカーソル変数の位置に PLS-00859、FOR の位置に Statement ignored です（実測）。スカラーの反復は 1 列の問合せ、レコードの反復は問合せの列数と同じフィールド数を要求します。不一致は ROWTYPE_MISMATCH ORA-06504 で、Oracle はどの例外ハンドラーにも捕捉させません（実測、FETCH とは異なります）。開いていないカーソル変数は ORA-01001 です。ループの後のカーソル変数は開いたままで、`%ROWCOUNT` は取得した行数、最後の失敗した FETCH の後は `%FOUND` が FALSE です（実測）。明示カーソルは閉じます。
- **コンパイルのエラー。**
  - 宣言されていないカーソルは名前の位置に PLS-00201 と `PL/SQL: SQL Statement ignored`、カーソルでない変数は PLS-00456、FOR のないカーソル変数の OPEN と明示カーソルへの OPEN FOR は PLS-00382、`c%BOGUS` は PLS-00208、非カーソルの `v%ISOPEN` は PLS-00324 です。
  - カーソル引数の誤り（不足・過剰）はカーソル名の位置に PLS-00306、FETCH のターゲットと列数の違いは文の位置に PLS-00394、カーソルパラメータの型の長さは `(` の位置に PLS-00103 です（実測）。
  - レコードへの FETCH：複数のターゲットにレコードがあると、レコードの位置で PLS-00597（`expression 'R' in the INTO list is of wrong type`）、文の始まりに SQL Statement ignored。明示カーソルまたは強いカーソル変数の行のフィールド数がレコードと違うと、FETCH の位置で PLS-00394 です（実測）。
  - INTO や OPEN FOR の文字列で USING に OUT または IN OUT を使うと、モードのキーワードの位置に PLS-00254、文の位置に `PL/SQL: Statement ignored` が付きます（実測）。
  - 反復型のない弱いカーソル変数に対する `FOR r IN cv` は変数の位置に PLS-00859、FOR の位置に Statement ignored が付きます（実測）。
- **動的 SQL。**
  - INTO のない SELECT は実行されません：SQL%ROWCOUNT は 0、SQL%FOUND は FALSE（実測）。DML と DDL は処理した行数を返し、動的 PL/SQL ブロックは SQL%ROWCOUNT を 1 にします（実測）。
  - 動的 SQL 文の同じプレースホルダ名は別々の位置バインド、動的 PL/SQL ブロックの同じ名前は一つのバインド変数です（LR 23、第 8 章 "Repeated Placeholder Names in Dynamic SQL Statements"、実測）。
  - バインドの不足は ORA-01008、過剰は ORA-01006 です（実測）。
  - 動的ブロックが書き込む IN バインド、または RETURNING 位置に束縛された IN バインドは ORA-06536、動的ブロックが読み取る OUT バインド、または入力位置に束縛された OUT バインドは ORA-06537 です。Oracle はブロックを実行する前に、実行されない分岐でもモードを検査します（実測）。
  - 捕捉されない動的 PL/SQL ブロックのエラーは、そのブロックの ORA-06512 行と、外側の EXECUTE IMMEDIATE の行を持ちます（実測：ORA-01476 は二行）。
- **動的 DML の RETURNING INTO。** 複数行を返すときは最初の行をターゲットに代入して TOO_MANY_ROWS を起こします。捕捉した SQLERRM は `ORA-01422: exact fetch returned more than the requested number of rows DML Returning: Too many rows`、捕捉されないときは Oracle は `... rows (1)` を ORA-06512 行なしで返します（実測）。行がないときはターゲットは変わらず SQL%ROWCOUNT は 0 です（実測）。
- **答えを使うカーソル FOR ループ。** データベースがあるときは暗黙レコードの列を DBMS_SQL の describe から得ます。答えだけのときは `columns` を持つ答えから得て（input.md、"PL/SQL インタープリター"）、それがなければループは拒否されます。
- **レコードのコレクションへの BULK COLLECT**（LR 23 第 13 章 "BULK COLLECT Clause"。2026-12-21 に Oracle Free 23.26.4 で実測）。ケースは bulk_records.toml にあります。
  - レコードのコレクションへの `SELECT ... BULK COLLECT INTO`、`FETCH ... BULK COLLECT INTO ... [LIMIT n]`、`EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` は各行をコレクションの一つのレコードにし、フィールドは位置の順に、代入と同じく変換されます。ネスト表、varray、PLS_INTEGER キーの連想配列は要素が置き換えられ、行がなければコレクションは空になります（`%ROWCOUNT` と `%FOUND` はスカラーの BULK COLLECT と同じ）。
  - レコードのコレクションは SELECT INTO のレコードのターゲットです：列がフィールドより少ないか多いと、INTO リストの後のトークンの位置に ORA-00913 か ORA-00947。SELECT INTO のほかのターゲットと一緒だと PLS-00494 で、その位置に ORA-03056。FETCH のほかのターゲットと一緒だとその位置に PLS-00597、FETCH の位置に SQL Statement ignored。EXECUTE IMMEDIATE のほかのターゲットと一緒だと PLS-00597 と Statement ignored。明示カーソルまたは強いカーソル変数の行のフィールド数がレコードと違うと、FETCH の位置に PLS-00394 です（実測）。
  - FETCH BULK COLLECT は明示カーソルの列の型を要素またはフィールドと照合します：NUMBER、DATE、RAW、ROWID、BOOLEAN の相互と BOOLEAN からテキストへは、最初のターゲットの位置に PLS-00386、FETCH の位置に SQL Statement ignored。テキストは NUMBER、DATE、RAW、ROWID に入り実行時に変換され、NUMBER、DATE、RAW、ROWID はテキストに入ります（実測）。
  - 問合せの列がターゲットと違うカーソル変数：静的問合せで開いたときは、スカラーのコレクションへは ROWTYPE_MISMATCH ORA-06504。文字列で開いたときは、列が少ないと ORA-01007 `Reference to a variable not in SELECT clause.`、レコードのコレクションへ列が多いと型なしの ORA-00932。EXECUTE IMMEDIATE ... BULK COLLECT は列が少ないと ORA-01007、多いと型なしの ORA-00932 です（実測）。ほかの組合せは拒否します。
  - 実行時：varray の上限を超える行は ORA-22165 `given index [N] must be in the range of [1] to [L]` で、スカラーでもレコードでも同じです。長すぎるテキストや RAW、短い VARCHAR2 への DATE は ORA-06502「Bulk Bind: Truncated Bind」、要素やフィールドの精度を超える NUMBER は ORA-06502「Bulk bind: Error in define」です（実測）。
  - 拒否するもの：列を受け取れないフィールド（レコード、コレクション）を持つレコードのコレクション。BOOLEAN との間で変換される列（NUMBER は 0 で FALSE、それ以外で TRUE、BOOLEAN はテキストで 1 か 0、TRUE か FALSE、テキストの true、yes、Y、on、1 は TRUE、ほかのテキストは ORA-61800。実測）。ここでは行いません。変換できない値（Oracle では ORA-03302 の詳細付きの ORA-01722、ORA-01858、ORA-01465、ORA-61800）。
- **まだ拒否するもの：** USING・BULK COLLECT・INTO 付きの静的な OPEN FOR 問合せ（Oracle の SQL パーサーは ORA-03049 で拒否します）。

<a id="plsql-host-tables"></a>
## PL/SQL：Oracle Database Free 23.26 でのブロック内のホスト表

インタープリターは Pro\*COBOL Programmer's Guide 10.2 の "Host Tables and PL/SQL"（6-10 から 6-13）に従います：ブロックに渡すホスト表は `INDEX BY BINARY_INTEGER` の PL/SQL 表で、ホスト表の 1 から n 番目の要素がその 1 から n 番目の要素になり、ブロックは実行後の PL/SQL 表と同じ数の要素を返します。どのページにもないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-21）。動的 SQL Method 2、`ARRAYLEN ... EXECUTE`、データベースの経路の配列バインド（crates/cobaltite-description/src/sql/oracle.rs）を使っています。apps/cobaltite-cli/tests/oracle/hosttab はインタープリターとデータベースの両方で実行します。

- **要素の型**はバインドの型と同じです：数値のホスト表は NUMBER、PIC X（CHARF）のホスト表は CHAR(2000)（Pro\*COBOL Programmer's Guide 10.2、6-11、Table 6-1）、PICX=VARCHAR2 は VARCHAR2(8000) です。CHAR の要素は OCI が渡した値の長さ（"C" なら `LENGTH(:1(3))` は 1）と、同じ表の別の要素からコピーした長さを保ちます。それ以外の値を代入すると 2000 文字に空白で埋めます。
- **1 から n の範囲外の添字：** 読むと ORA-01403 no data found（1 行目の ORA-06512 付き）、書くと ORA-06513 "PL/SQL: index for PL/SQL table out-of-range for host language array" で、ブロックの終了後に発生します（ブロックの例外ハンドラでは受けられません）。そのときはどのバインド変数も返しません。
- **ブロック内の SQL 文**は `:1(i)` を値として（`SELECT LENGTH(:1(2)) INTO :2 FROM DUAL`）、`SELECT 42 INTO :1(1) FROM DUAL` は対象として使います。
- **OCI の動きで、マニュアルにないもの：** 先頭以外の CHAR 要素が 2000 文字に埋められ先頭がそうでないとき、ブロックの終了時に ORA-01405 "The fetched column returned a NULL value" になります。`SELECT ... INTO` の先頭以外の要素と VARCHAR2 の表でも同じです。インタープリターは PL/SQL の意味のままにします。この違いは todo.md の項目 40 にあります。

## PL/SQL：Oracle Database Free 23.26 での DBMS_OUTPUT

インタプリタは PL/SQL Packages and Types Reference 23（"PTR"）の DBMS_OUTPUT の章に従う。章に記述がないところや章と異なるところは、Oracle AI Database 26ai Free 23.26.4 での実測（2026-12-20）に従う。ケースは crates/cobaltite-plsql/tests/cases/dbms_output.toml、ブロックをまたいで保たれる状態は tests/sessions.rs にある。

- **バッファはセッションのもの。** `[database] plsql = "interpreter"` の接続ごとに一つあり、新しい接続では新しいものから始まる。
  - 新しいセッションでは無効：ENABLE を呼んでいなければ、PUT_LINE の後の GET_LINE は状態 1 を返す（SET SERVEROUTPUT なしの SQL*Plus で実測）。
  - あるブロックが入れたものは後のブロックで取れる。DISABLE は後のブロックにも効く。
- **Oracle が章と異なるところ。**
  - PUT と PUT_LINE のパラメータ名は `ITEM` ではなく `A`：`PUT_LINE(a => 'x')` は実行でき、`PUT_LINE(item => 'x')` は PLS-00306。名前付き引数は拒否する。
  - "DBMS_OUTPUT Rules and Limits" は最大バッファを無制限とするが、ENABLE(2000000) の上限は 1000000 で、ENABLE の Usage Notes のとおり。
- **章に記述がないところ。**
  - ENABLE はより小さい値を 2000 とし、テキストも受け付ける（`ENABLE('3000')`）。二度目の ENABLE は既存の行を残す。
  - 上限に数えるのはテキストのバイトだけで、行末は数えない：ENABLE(2000) で 1 文字の PUT 2000 回、または 9 文字の PUT_LINE 222 回が入る。
  - どの GET_LINE の後でも（何も取れなかったものでも）、次の PUT、PUT_LINE、NEW_LINE は取られていない行と PUT が始めた行を捨てる。
  - NULL や '' の PUT_LINE は空の行になり、GET_LINE は NULL と状態 0 を返す。
  - 無効のとき GET_LINE は NULL と 1 を返す。
  - 数値、日付、間隔はそれぞれのデフォルト書式でテキストになる。
  - NUMBER 変数への GET_LINE は行を変換する（`' 12 '` は 12、'x' は呼出しの行で ORA-06502）。
- **GET_LINES。** lines の引数は DBMS_OUTPUT.CHARARR（TABLE OF VARCHAR2(32767) INDEX BY BINARY_INTEGER）または SYS.DBMSOUTPUT_LINESARRAY（VARRAY(2147483647) OF VARCHAR2(32767)）です。
  - numlines はゼロから遠い方へ四捨五入します。0、負の数、NULL は何も取りません。取った行はコレクションの 1 から m に入り、要求より少なければ m+1 に NULL を一つ足し、ちょうどなら足しません。コレクションは前の内容を置き換え、numlines に m が入ります。
  - 無効なら m は 0 でコレクションは空です。numlines が 0 以下の GET_LINES は、次の PUT に古い行を捨てさせません。0 より大きいものは捨てさせます。
  - 別の型のコレクションは呼出しの位置で PLS-00306、リテラルの numlines はそのリテラルの位置で PLS-00363 です。
- **コンパイル時のエラー**（いずれも呼出しの位置に "Statement ignored"）：
  - 引数の個数が違うか BOOLEAN があると、名前の位置に PLS-00306。
  - GET_LINE の OUT パラメータにリテラルを渡すと、各リテラルの位置に PLS-00363、"Statement ignored" はすべての後に一度だけ。
  - パッケージにない名前は PLS-00302、パッケージ名だけは PLS-00221、プロシージャを関数として呼ぶと最後の名前で PLS-00222。
  - 変数を関数として呼んでも PLS-00222。変数が同名の関数を隠すため。
- **パッケージの中で発生するエラー**（ORA-06512 の SYS.DBMS_OUTPUT の行が呼出しの行の前に来ます）：
  - バッファが一杯：ORA-20000 "ORA-20000: ORU-10027: buffer overflow, limit of N bytes"、パッケージの 32 行と 145 行（PUT_LINE ではその後に 167 行）。
  - 32767 バイトを超える行：ORA-20000 "ORA-20000: ORU-10028: line length overflow, limit of 32767 bytes per line"、32 行と 139 行（PUT_LINE ではその後に 167 行）。
  - GET_LINE が短すぎる変数に入れる場合：ORA-06502 "character string buffer too small"、222 行、Help の行付き。
  - ORA-20000 には Help の行がありません。

<a id="plsql-dbms-random"></a>

## PL/SQL：Oracle Database Free 23.26 での DBMS_RANDOM

インタープリターは PTR 23 の DBMS_RANDOM の章に従います。章に記述がないところや章と異なるところは、Oracle AI Database 26ai Free 23.26.4 での実測（2026-12-21）に従います。ケースは crates/cobaltite-plsql/tests/cases/dbms_random.toml にあります。マニュアルが定めるのは範囲と、同じ種が同じ列を繰り返すことだけで、値ではありません。ここでの生成器はセッションに持つ SplitMix64 です。

- **VALUE** は [0, 1) の NUMBER を返し、`DBMS_RANDOM.VALUE` とも `VALUE()` とも書けます。`VALUE(low, high)` は [low, high) の数を返し、low が high より大きくても同じです（上下を入れ替えます）。`VALUE(5, 5)` は 5、数値のテキストは変換され（`VALUE('1', '2')`）、上下のどちらかが NULL なら NULL です。**NORMAL** は標準正規分布の NUMBER、**RANDOM** は [-2^31, 2^31) の BINARY_INTEGER を返します。
- **STRING(opt, len)** は len 文字の文字列を返します。len はゼロから遠い方へ四捨五入し、0 か負なら NULL、4000 より大きければ 4000 文字です。
  - オプションは大文字小文字を区別しない CHAR です：u と U は A-Z（知らないオプションと NULL もこれが既定）、l と L は a-z、a と A は A-Z と a-z、x と X は 0-9 と A-Z、p と P は 32 から 126 までの印字できる ASCII。数値はテキストとして扱います（1 は既定になります）。
  - 長さが NULL なら SYS.DBMS_RANDOM の 211 行の ORA-06502 "PL/SQL: value or conversion error" で、その後に呼出しの行と Help の行が来ます。長さのテキストが数値でないなら呼出しの位置の ORA-06502 "character to number conversion error" です。
- **SEED** には数値と 2000 バイトまでのテキストの二つの多重定義があります。同じ種は同じ列を返し、`SEED(1.5)` は `SEED(2)`（四捨五入）、テキストはその文字で種を付けます。2000 バイトを超えるテキストは SYS.DBMS_RANDOM の 26 行の ORA-06502 "character string buffer too small" です。`INITIALIZE(n)` は種を付けて `SEED(n)` と同じ列を返し、`TERMINATE` の後は生成器が次の呼出しで自分を初期化します。
- **コンパイル時のエラー**（いずれも呼出しの位置に "Statement ignored"）：引数の個数か型の誤りは名前の位置で PLS-00306（引数一つの VALUE、NORMAL(1)、RANDOM(1)、STRING(TRUE, 2)、SEED(TRUE)、TERMINATE(1)）。`SEED(NULL)` は両方の多重定義に合うので名前の位置で PLS-00307。SEED を関数として呼ぶと名前の位置で PLS-00222。DBMS_RANDOM にない名前はその構成要素の位置で PLS-00302。文として呼ぶと VALUE は PLS-00306、NORMAL、RANDOM、STRING はその名前で PLS-00221 です。式で括弧なしのときは VALUE、NORMAL、RANDOM がその値、STRING は STRING の位置で PLS-00306、SEED は SEED の位置で PLS-00306 です。
- **まだ行わず、拒否するもの：** その他のパッケージ。UTL_RAW と DBMS_LOB は次の二つの節にあります。

<a id="plsql-utl-raw"></a>

## PL/SQL：Oracle Database Free 23.26 での UTL_RAW、HEXTORAW、RAWTOHEX

インタープリターは PTR 23 の UTL_RAW の章と、SQL Language Reference 23 の HEXTORAW と RAWTOHEX の項目に従います。ページが述べていないところや異なるところは Oracle AI Database 26ai Free 23.26.4 で測った結果（2026-12-21）に従います。ケースは crates/cobaltite-plsql/tests/cases/utl_raw.toml にあり、Oracle でも実行します。RAW は `Value::Text` にその大文字の十六進文字として入ります（静的 SQL の `RAW(n)` 変数、最大 32767 バイト）。

- **HEXTORAW(c) と RAWTOHEX(r)。** 十六進の数字は大文字小文字どちらでもよく、奇数長では前に 0 を補います（`HEXTORAW('ABC')` は 0ABC）。空のテキストか NULL は NULL です。数値と日付は既定のテキストになります。HEXTORAW に RAW を渡すとそのまま返ります。RAWTOHEX はテキストをその十六進文字として扱います（`RAWTOHEX('abc')` は 0ABC）。名前付き引数は `c` と `r` です。十六進でないものは呼出しの位置で ORA-06502 "PL/SQL: value or conversion error: hex to raw conversion error" になり、SYS.UTL_RAW の行はありません。16383 バイトを超える RAWTOHEX は ORA-06502 "character string buffer too small" です。`LENGTH(HEXTORAW('A1B2'))` と LENGTHB は 4、UTL_RAW.LENGTH は 2 です。
- **テキストとの変換。** CAST_TO_RAW(c) はテキストのデータベース文字セットでのバイトを取ります（UTF-8 では 'é日' は C3A9E697A5）。数値と日付はそのテキスト、RAW はその十六進文字、NULL か空は NULL です。CAST_TO_VARCHAR2(r) は UTF-8 を復号し（C3A9 は 'é'、NUL バイトは保たれます）、CAST_TO_NVARCHAR2(r) はビッグエンディアンの AL16UTF16 を復号します。UTF-8 や AL16UTF16 として妥当でないバイトは拒否します（Oracle の VARCHAR2 は UTF-8 として妥当でないバイトを保ちますが、UTF-8 のテキストには入りません）。
- **バイトの関数。** LENGTH、SUBSTR、REVERSE、0 から 12 個の RAW の CONCAT、BIT_AND、BIT_OR、BIT_XOR、BIT_COMPLEMENT、COMPARE、COPIES、OVERLAY、TRANSLATE、TRANSLITERATE、XRANGE はこの章のページのとおりです。
  - SUBSTR：負の pos は末尾から数え、0 は 1 と同じで、pos と len は四捨五入します。pos が範囲外か、len が 0・負・残りを超えるときは 380 行の VALUE_ERROR です。REVERSE の NULL か空は 307 行です。
  - CONCAT は NULL と空の項目を無視し、何も残らなければ NULL です。32767 バイトを超えると 216 行の ORA-06502 "raw variable length too long" です。BIT_AND、BIT_OR、BIT_XOR は長い方の実引数の長さを取り、その残りをコピーします。NULL か空の実引数があれば NULL です。BIT_COMPLEMENT は各バイトを反転します。
  - COMPARE は pad の最初のバイト（既定は 00）で埋め、0 か最初の違いの 1 始まりの位置を返します。NULL と空は長さ 0 です。COPIES は n をゼロから遠い方へ四捨五入します。n が 1 未満か 32767 バイトを超えると 290 行、n が 32 ビットを超えると 290 行付きの ORA-01426 です。
  - TRANSLATE は各バイトを from_set での最初の位置で対応付け、対応する to_set のバイトがなければ削除し、それ以外はコピーします。r、from_set、to_set のどれかが NULL か空なら 258 行です。TRANSLITERATE は長さを保ち、from_set（既定は 00 から FF）のうち to_set に対応するバイトがないものを pad の最初のバイト（既定は 00）に置き換えます。r が NULL か空なら 269 行です。
  - OVERLAY は pad の最初のバイト（既定は 00）で target を pos-1 と pos-1+len まで埋め、overlay の先頭 len バイトを書きます（足りなければそのバイトで埋めます）。pos（既定は 1）と len（既定は overlay の長さ）は四捨五入します。overlay が NULL か空、target が NULL、pos が 1 未満、len が負、結果が 32767 を超えるときは 281 行です。XRANGE は start_byte（既定は 00）から end_byte（既定は FF）までの最初のバイトの閉区間を返し、FF から 00 に回り込みます。
- **バイナリの変換。** CAST_FROM_BINARY_INTEGER と CAST_TO_BINARY_INTEGER：BIG_ENDIAN は 1、LITTLE_ENDIAN は 2、MACHINE_ENDIAN は 3（ここではリトルエンディアン）です。数値はゼロから遠い方へ四捨五入します。CAST_TO は 1 から 4 バイトを取り（それより多いと 406 行）、上位のバイトを 0 にします。endianess が 1 から 3 以外なら 416 行と 406 行です。CAST_FROM の値が 32 ビットを超えると呼出しの位置で ORA-01426 です。数値、RAW、明示的な endianess が NULL のときは NULL です。
  - CAST_FROM_NUMBER は NUMBER のバイナリ形式です（0 は 80、1 は C102、-1 は 3E6466、123.45 は C202182E、-123.45 は 3D644E3866）。CAST_TO_NUMBER で NUMBER でないバイトは 388 行です。
  - CAST_FROM_BINARY_FLOAT と CAST_FROM_BINARY_DOUBLE は値の IEEE のビットです。CAST_TO_BINARY_FLOAT と CAST_TO_BINARY_DOUBLE は先頭の 4 か 8 バイトを取り（足りないとそれぞれ 426 行と 446 行）、NUMBER に変換してから TO_CHAR が出す十進数（1.5、.100000001、.10000000000000001）を返します。FROM の endianess が 1 から 3 以外ならそれぞれ 436 行と 456 行です。バイトから得た NaN と無限大は拒否します。
- **CONVERT(r, to_charset, from_charset)。** AL32UTF8 か UTF8、WE8ISO8859P1、US7ASCII：WE8ISO8859P1 の E9 は AL32UTF8 で C3A9 になり、逆も同じです。未知の文字セットは 327 行の ORA-06502 です。その他の文字セットは拒否します。
- **コンパイル時のエラー**（いずれも文（呼出しの始まり）の位置に "Statement ignored"）：UTL_RAW にない名前（CAST_FROM_RAW）は構成要素の位置で PLS-00302。引数の個数か型族の誤りは呼出しの位置で PLS-00306 で、誤った位置引数ごとに一つ、誤った名前付き引数に一つ。同じ名前付き引数を二度は呼出しの位置で PLS-00703。名前付き引数の後の位置引数はその引数の位置で PLS-00312。パッケージを値として使うと PLS-00226。パッケージか関数を文として呼ぶと最後の名前で PLS-00221。RAWTOHEX の引数が数値のとき、または引数なしの HEXTORAW は PLS-00306 です。
- **拒否するもの：** UTF-8 でないバイトの CAST_TO_VARCHAR2、奇数長か不正な AL16UTF16 の CAST_TO_NVARCHAR2、NaN か無限大の BINARY_FLOAT と BINARY_DOUBLE の値、上の四つ以外の文字セット、および CAST_FROM_BINARY_FLOAT と CAST_FROM_BINARY_DOUBLE の引数としての BINARY_FLOAT か BINARY_DOUBLE の値。

<a id="plsql-session-functions"></a>

## PL/SQL：Oracle Database Free 23.26 での USER、UID、SYS_CONTEXT、SYS_GUID

インタープリターは SQL Language Reference 23 第 7 章の USER、UID、SYS_CONTEXT（Table 18 “USERENV Parameters” を含む）、SYS_GUID の項目に従います。ページが述べていないところは Oracle AI Database 26ai Free 23.26.4 で測った結果（2026-12-21）に従います。ケースは crates/cobaltite-plsql/tests/cases/session.toml にあり、Oracle でも実行します。`database = true` のケースはデータベースにつないだインタープリターでも実行します。

- **値。** データベースがあればインタープリターはそれに問い合わせます（`SELECT USER FROM DUAL`、`UID`、`RAWTOHEX(SYS_GUID())`、`SYS_CONTEXT(:1, :2)`）。なければ `[database.session]`（input.md）から取ります。導くのは二つだけで、マニュアルが同じユーザーを指すものです：SESSION_USER は USER、SESSION_USERID は UID です（Table 18 の “The name of the session user (the user who logged on)” と “The identifier of the session user”。USER と UID はセッションユーザーを指します）。ほかのパラメータは導きません：CURRENT_USER と CURRENT_SCHEMA は定義者権限の単位の中や ALTER SESSION の後で変わり、セッションユーザーと同じだと述べるページはありません。
- **USERENV のパラメータ。** Table 18 の名前をそれぞれ測りました：91 個を受け付けます。CURRENT_SQLn は CURRENT_SQL1 から CURRENT_SQL7 です（0 と 8 は ORA-02003）。表にある CONNECTION_CLASS は 23.26.4 では ORA-02003 です。ほかの名前はすべて ORA-02003 “invalid USERENV attribute” で、長さがなければ `ORA-06512: at "SYS.STANDARD", line 476`、あれば line 544 が付きます。属性の空白は取り除きません（`' CURRENT_SCHEMA '` は ORA-02003）。大文字小文字は区別しません。
- **名前空間。** USERENV は大文字小文字を問いません。データベースでは `' USERENV '` とコンテキストのない名前空間は NULL です。データベースがないとき、ほかの名前空間は拒否します：そのコンテキストはデータベースで作られるものです。
- **長さ**（第三引数、既定 256 バイト）：
  - 最初に変換します：`SYS_CONTEXT(NULL, 'X', 'x')` と `SYS_CONTEXT('USERENV', 'NOPE', 'x')` は ORA-01722 です。
  - ORA-01722 は一文字を示します：`'x'` は x、`2.6` は小数点、`'3 '` は空白。32 ビットを超える数はその最初の文字を示します（`'2147483648'` は 2、`1e10` は 1）。前の空白と符号は受け付けます（`' 3'`、`'+3'`）。メッセージは `ORA-01722: unable to convert string value containing 'c' to a number: `（末尾に空白一つ）、次に `ORA-03302: (ORA-01722 details) invalid string value: t`、次に SYS.STANDARD の line 544 です。SQLERRM は最初の行だけです。
  - NULL は NULL です。1 から 4096 はそのバイト数を残します。0、負の数、4097 は NULL です。マニュアルは 1 から 4000 で、ほかの値は既定値と述べますが、23.26.4 の PL/SQL はそうしません。
  - 名前空間か属性が NULL なら NULL ですが、長さの変換の後です。
- **SYS_GUID** は 16 バイトの RAW です：`RAW(16)` 変数の `LENGTH(v)` はその十六進文字の数の 32 です。VARCHAR2 に入れると 32 文字の十六進、`RAW(15)` に入れると ORA-06502 “raw variable length too long”、NUMBER、DATE、CLOB に入れると PLS-00382 です。
- **コンパイルエラー**、いずれも文の位置に “Statement ignored” が付きます：
  - 名前の位置に PLS-00306：USER、UID、SYS_GUID に引数、SYS_CONTEXT の引数が一つか四つ、BOOLEAN、括弧なし、`length =>`（名前で渡せるのは `namespace =>` と `attribute =>` だけで、順序は自由）。
  - いずれも文としては PLS-00221、`USER := 'x'` は PLS-00321、UID を DATE に、SYS_CONTEXT を BOOLEAN に入れると PLS-00382。
  - SESSION_USER と CURRENT_SCHEMA だけでは PLS-00201 です：パラメータであって関数ではありません。
  - USER という名前のローカル変数は関数を隠します。STANDARD.USER と SYS.STANDARD.USER は関数です。
- **実行時：** USER を NUMBER に入れると ORA-06502 “character to number conversion error”、短すぎる VARCHAR2 では “character string buffer too small” です。

<a id="plsql-time-zones"></a>

## PL/SQL：Oracle Database Free 23.26 のタイムゾーン

インタプリタは SQL Language Reference 23（"SQL LR"）に従う：Datetime and Interval Data Types（2-18〜2-21）、Datetime/Interval Arithmetic（Table 2-5、2-23）、Datetime Expressions（AT TIME ZONE）、TIMESTAMP Literals（2-67）、書式要素 TZH、TZM、TZD、TZR（Table 2-18、2-97〜2-100）と EXTRACT（7-220）；第 7 章の CURRENT_TIMESTAMP、LOCALTIMESTAMP、SYSTIMESTAMP、SESSIONTIMEZONE、DBTIMEZONE、TZ_OFFSET、FROM_TZ、SYS_EXTRACT_UTC；PL/SQL Language Reference 23 第 3 章。マニュアルにないことは Oracle AI Database 26ai Free 23.26.4 で実測した（2026-12-21）。新しいセッション、および `ALTER SESSION SET TIME_ZONE = '+02:00'` と `'-03:30'` の後。ケースは crates/cobaltite-plsql/tests/cases/timezone.toml（Oracle でも実行）と crates/cobaltite-plsql/tests/sessions.rs（`+02:00` と `-03:30` のセッション）。

- **セッションのタイムゾーン。** 新しいセッションの SESSIONTIMEZONE と DBTIMEZONE はどちらも `+00:00`。ブロックのテキストにタイムゾーンの語があれば、インタプリタはデータベースから両方を一度読む。データベースがなければどちらも `+00:00`。別のオフセットに設定したセッションも読む。
- **オフセットのみ。リージョン名にはデータベースのタイムゾーン・ファイルが要り、インタプリタはそれを持たない。**
  - Oracle Database Free 23.26.4 には `timezlrg_46.dat`（バージョン 46、`V$TIMEZONE_FILE`）がある。
  - 実測：`TIMESTAMP '2024-07-10 03:30:00 US/Eastern'` の TZH:TZM は `-04:00`、TZD は `EDT`、TZR は `US/EASTERN`、`TZ_OFFSET('US/Eastern')` は 2026-12-21 に `-05:00`。リージョンのオフセットはそのファイル次第で、どの名前があるかも同じ（`TZ_OFFSET('Foo/Bar')` は ORA-01882）。
  - そこでインタプリタは、オフセットが要る所でリージョン（英字で始まるタイムゾーン・テキスト）を拒否する：TIMESTAMP リテラル、TIMESTAMP WITH TIME ZONE に変換するテキスト、FROM_TZ、TZ_OFFSET、AT TIME ZONE、およびセッションまたはデータベースのタイムゾーンがリージョンの場合（SESSIONTIMEZONE と DBTIMEZONE 自体はそのテキストを返す）。拒否には理由を付ける。
- **リテラルのオフセット：** `[+|-]h:m`、時と分はそれぞれ 1〜2 桁、`-15:59` から `+15:00` まで。それ以外は TIMESTAMP の位置の PLS-00166（`+05`、`05:00`、`+05:60`、`+001:00`、`+16:00`）。空白なしの `TIMESTAMP '2024-01-01 00:00:00+5:3'` は `+05:03`、`-00:00` は `+00:00`。
- **テキストのオフセット**（TZ_OFFSET、FROM_TZ、AT TIME ZONE はどのテキストでも同じ結果）：
  - 受け付ける形：先頭の空白、符号（省略可）、空白、時、空白、コロンと分。時と分の桁数は任意：`05:00`、` +05:00`、`+ 05:00`、`+05 :00`、`+001:00` はオフセット、`5:3` は `+05:03`、`0:30` は `+00:30`、`12:5` は `+12:05`、`-0:0` は `+00:00`。TZ_OFFSET は `+05:00` の形で書く。
  - エラー：時が 15 を超えると ORA-01874（`+16:00`）。分が 59 を超える、正の 15 時で分が 0 を超える、分がない場合は ORA-01875（`+15:01`、`15:01`、`+5:`；`-15:59` は可）。分の後に文字があると ORA-01878（`+05:00 `、`+05:00:00`、`+05:30x`）。コロンのない時だけは ORA-01861（`5`、`+5`、および数値：`TZ_OFFSET(1)`、`a AT TIME ZONE 1`）。符号・数字・英字のいずれでも始まらないものは ORA-01882（`*`、`:30`）。
  - それ以外の形は実測しておらず、拒否する。
- **値と精度。**
  - TIMESTAMP WITH TIME ZONE は時計の時刻とオフセットを持つ。TIMESTAMP WITH LOCAL TIME ZONE は UTC の瞬間を持ち、セッションのタイムゾーンで表示される。TIMESTAMP はゾーンなしの時計の時刻を持つ。
  - 変数はその精度の桁数を書く（TIMESTAMP(3) WITH TIME ZONE の変数は 3 桁、その VARCHAR2 への CAST も 3 桁）。式は 9 桁（和、関数、AT TIME ZONE、日時型への CAST、ゾーンの有無を問わずリテラル）。TO_CHAR の数字なし FF は 9 桁、書式なしの TO_CHAR は値の桁数。値は代入先の変数の精度に丸める。
  - どの種類の TIMESTAMP(0) も小数点を書かない（`01-JAN-24 12.00.01 AM`、`... AM +03:00`）。
  - TIMESTAMP WITH TIME ZONE のデフォルト書式は NLS_TIMESTAMP_TZ_FORMAT `DD-MON-RR HH.MI.SSXFF AM TZR`。TIMESTAMP WITH LOCAL TIME ZONE と TIMESTAMP は `DD-MON-RR HH.MI.SSXFF AM`、WITH LOCAL TIME ZONE はセッションの時計の時刻。
- **変換。**
  - TIMESTAMP WITH TIME ZONE := DATE または TIMESTAMP は時計の時刻とセッションのオフセット。:= TIMESTAMP WITH TIME ZONE はオフセットを保つ。:= TIMESTAMP WITH LOCAL TIME ZONE はセッションの時計の時刻とオフセット。
  - TIMESTAMP := TIMESTAMP WITH TIME ZONE はその時計の時刻。:= TIMESTAMP WITH LOCAL TIME ZONE はセッションの時計の時刻。DATE も同じ時計の時刻。
  - TIMESTAMP WITH LOCAL TIME ZONE := DATE または TIMESTAMP はセッションのゾーンでの瞬間。:= TIMESTAMP WITH TIME ZONE はそのオフセットでの瞬間。
  - TIMESTAMP WITH TIME ZONE へのテキストは `DD-MON-RR HH.MI.SSXFF AM TZR` で読み、ゾーンがなければセッションのもの（`-03:30` のセッションでは `-03:30`）。TIMESTAMP WITH LOCAL TIME ZONE へのテキストは TIMESTAMP の書式でセッションのゾーンとして読む。ゾーン付きは ORA-01830、CAST でも同じ。
- **比較と演算。**
  - DATE、TIMESTAMP、TIMESTAMP WITH TIME ZONE、TIMESTAMP WITH LOCAL TIME ZONE のどの 2 つの比較も瞬間による。DATE または TIMESTAMP はセッションのゾーン（`+00:00` のセッションで `2024-03-10 01:30:00 +05:30` = `TIMESTAMP '2024-03-09 20:00:00'`）。
  - TIMESTAMP WITH TIME ZONE と比較するテキストはそのデフォルト書式で読む（`TIMESTAMP '...' +05:30 = '10-MAR-24 01.30.00.000000 AM +05:30'`）。TIMESTAMP WITH LOCAL TIME ZONE とはそれへの変換として読む（`+02:00` のセッションで、01:30 UTC の `l` と `'10-MAR-24 03.30.00.000000 AM'` は等しい）。
  - TIMESTAMP WITH TIME ZONE に区間を加減するとゾーンを保ち、TIMESTAMP WITH LOCAL TIME ZONE はその型を保つ。TIMESTAMP に日数を足すと時計の日付の DATE（`2024-03-10 01:30 +05:30` に 1 は `11-MAR-24`）。
  - 2 つの日時の差は瞬間の INTERVAL DAY TO SECOND（同じ時計の時刻で `a` が `+05:30`、`l` が `+00:00` のとき `a - l` は `-000000000 05:30:00.000000000`。`-03:30` のセッションで `l - t` は `-000000000 03:30:00.000000000`）。
- **関数。**
  - SESSIONTIMEZONE、DBTIMEZONE、CURRENT_TIMESTAMP、LOCALTIMESTAMP、SYSTIMESTAMP は引数を取らず、空の括弧を付けてもよい（`SESSIONTIMEZONE()` と `DBTIMEZONE()` はコンパイルできる）。PL/SQL では `CURRENT_TIMESTAMP(3)` は名前の位置の PLS-00306。CURRENT_TIMESTAMP はセッションのゾーンの TIMESTAMP WITH TIME ZONE、LOCALTIMESTAMP は TIMESTAMP、SYSTIMESTAMP はデータベースのゾーンの TIMESTAMP WITH TIME ZONE で、いずれも 9 桁。
  - FROM_TZ(timestamp, zone) はそのオフセットの TIMESTAMP WITH TIME ZONE で、時計の時刻は引数のもの（WITH TIME ZONE は自身の、WITH LOCAL TIME ZONE はセッションの、テキストは TIMESTAMP の書式で）。
  - SYS_EXTRACT_UTC(datetime) はその瞬間の TIMESTAMP（9 桁）。DATE または TIMESTAMP はセッションのゾーン、テキストは WITH TIME ZONE のデフォルト書式。
  - TZ_OFFSET(zone) はオフセットをテキストで返す。
  - TZ_OFFSET、FROM_TZ、SYS_EXTRACT_UTC は NULL の引数で NULL。`NULL AT TIME ZONE '+01:00'` と AT TIME ZONE NULL も NULL。
  - AT TIME ZONE はそのゾーンでの同じ瞬間の TIMESTAMP WITH TIME ZONE。DATE または TIMESTAMP はセッションのゾーン。AT LOCAL はセッションのゾーン。`-03:30` のセッションで：`2024-03-10 01:30:00` の `t AT TIME ZONE '+01:00'` は `06:00 +01:00`、`a AT TIME ZONE SESSIONTIMEZONE` は `-03:30` の `a`、`a AT TIME ZONE DBTIMEZONE` は `+00:00`。
  - AT TIME ZONE のコンパイル・エラー（式の位置）：数値または BOOLEAN のゾーンは PLS-00306 "wrong number or types of arguments in call to 'SYS_AT_TIME_ZONE'"、テキストは PLS-00307 "too many declarations of 'SYS_AT_TIME_ZONE' match this call"。
- **EXTRACT。**
  - TIMESTAMP WITH TIME ZONE の YEAR から SECOND は UTC の瞬間のフィールド（`2024-03-01 01:30:00 +05:30` は月 2、日 29、時 20）。TIMEZONE_HOUR と TIMEZONE_MINUTE はそのオフセットの 2 つで、どちらも符号付き（`-03:30` は `-3` と `-30`）。TIMEZONE_REGION と TIMEZONE_ABBR は `UNKNOWN` と `UNK`。
  - TIMESTAMP WITH LOCAL TIME ZONE はセッションの時計の時刻とオフセット（`+02:00` のセッションで、01:30 UTC の TIMEZONE_HOUR は 2、HOUR は 3）。
  - TIMESTAMP または DATE の TIMEZONE_* フィールドはフィールドの位置の PLS-00656 "field 'TIMEZONE_HOUR' not available in input argument"、LOCALTIMESTAMP も同じ。
- **TO_CHAR。**
  - TIMESTAMP WITH TIME ZONE：TZH は符号と時 2 桁（`+05`、`-03`、`-00`）、TZM は符号なしの分 2 桁、TZR はオフセット `+05:30`、TZD は何も書かない。
  - TIMESTAMP WITH LOCAL TIME ZONE：TZR はセッションのオフセット、TZD は何も書かない。TZH と TZM は ORA-01821。
  - TIMESTAMP：TZR はセッションのゾーンにかかわらず `+00:00`、TZD は何も書かない。TZH と TZM は ORA-01821。DATE では 4 つとも ORA-01821。
  - 日時書式の縦棒 `|` は何でもない。TO_CHAR でも TO_DATE でも同じ（`'MI|SS'` は `3000`）。英字でないほかの ASCII 文字はそのまま書く。
- **CAST。** DATE、TIMESTAMP、TIMESTAMP WITH TIME ZONE、TIMESTAMP WITH LOCAL TIME ZONE とテキストの間は上の変換による。オペランド自身の型への CAST（TIMESTAMP WITH TIME ZONE から TIMESTAMP WITH TIME ZONE、TIMESTAMP から TIMESTAMP）はオペランドの位置の PLS-00382。CAST の型に精度を付ける（`TIMESTAMP(3) WITH LOCAL TIME ZONE`）と PLS-00103。
- **ROUND と TRUNC** は TIMESTAMP WITH TIME ZONE または WITH LOCAL TIME ZONE に対して時計の日付の DATE を返す（`2024-03-01 01:30 +05:30` の TRUNC は 01-MAR-24、UTC の瞬間は 2 月）。
- **TIMESTAMP(10) WITH TIME ZONE** は精度の位置の PLS-00260 "Datetime/Interval constraints must be in range (0 .. 9)"。
- **拒否：** タイムゾーンのリージョン名（上記、理由付き）、および実測していないオフセット・テキストの形。

<a id="plsql-dbms-lob"></a>

## PL/SQL：Oracle Database Free 23.26 での DBMS_LOB

インタプリタは PL/SQL Packages and Types Reference 23（"PTR"）の DBMS_LOB の章に従い、ブロックの内部の一時 LOB を扱います。章に書かれていないこと、または違うことを述べていることは、Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/dbms_lob.toml にあります。

- **ブロックの LOB。** CLOB、BLOB、NCLOB、BFILE の変数はロケータで、初期化していなければ NULL です。インタプリタは内部 LOB の内容を変数の中に直接持ちます（BLOB はバイト、CLOB と NCLOB は文字）。したがって持てる LOB はブロックが作る LOB だけです。
  - CREATETEMPORARY は CLOB、BLOB、NCLOB の変数に空の一時 LOB を作り、変数にあった値を置き換えます（その LOB が開いていても）。cache は BOOLEAN で、NULL は詳細なしの ORA-06502 です。dur は SESSION（10）か CALL（12）で、既定は SESSION。他の値は位置 3 の ORA-21560、NULL の dur は ORA-06502 です。
  - CLOB や NCLOB の変数は VARCHAR2 やテキスト定数をその文字の一時 LOB として受け取ります（`c := 'abc'`）。BLOB の変数は受け取りません（PLS-00382）。
  - LOB 変数の代入は値、種類（CLOB と NCLOB は同じ文字の種類）、代入時の開閉状態をコピーします：開いた `a` を `c` に代入すると `c` も開き、`b := a` の後に `a` を開いたり `b` に書いたりしても他方には見えません。BFILE は代入できません。LOB を自分自身に APPEND すると値が二倍になります。
  - FREETEMPORARY は一時 LOB を解放します。変数は NULL ではなく（IS NULL は FALSE）、ロケータは無効になり、GETLENGTH と ISOPEN は ORA-22275 を起こし、もう一度 FREETEMPORARY しても何もしません。
  - 手続きに NULL のロケータを渡すと ORA-06502 を起こし、詳細は "invalid LOB locator specified: ORA-22275" です。関数に NULL のロケータを渡すと NULL ですが、ISOPEN(NULL) は同じ ORA-06502 です（実測）。ブロックは BFILE のロケータを作れないので、BFILE の関数は NULL を返します。
- **サブプログラム。** 長さ、オフセット、量は BLOB ではバイト、CLOB と NCLOB では文字です。オフセットは 1 から始まります。手続きの数値引数が NULL のときは詳細なしの ORA-06502 です。
  - GETLENGTH は長さ（空の一時 LOB は 0）、ISOPEN は 1 または 0 を返します。OPEN はモード 1（LOB_READWRITE）で読み書き可能に開き、他の整数（0、2、-1）はエラーなしで読み取り専用に開きます。二度目の OPEN は ORA-22293、開いていない LOB の CLOSE は ORA-22289 です（`perform` の後に空白が二つあり、Oracle の表示どおりです）。読み取り専用で開いた LOB への書き込み（WRITE、WRITEAPPEND、APPEND、COPY、ERASE、TRIM）は ORA-24823 です。
  - READ は offset から最大 amount 単位をバッファ（BLOB は RAW、CLOB と NCLOB は VARCHAR2。RAW と VARCHAR2 の暗黙変換が働き、BLOB を VARCHAR2 に読むと十六進の文字になります）に読み、読んだ数を amount に返し、LOB の末尾で止まります。offset が末尾を越えると NO_DATA_FOUND を起こし、amount とバッファはそのままです（マニュアルは amount が 0 になるとしています）。残りの単位がバッファに収まらないとき、amount が LOB の範囲内なら ORA-06502 "character string buffer too small"、末尾を越えるなら位置 2 の ORA-21560 です。残りがバッファに収まるときは、末尾を越える amount でも全部を読んでエラーになりません。
  - WRITE は offset にバッファの amount 単位を書き（amount はバッファ、つまりバッファの長さを越えられません）、現在の末尾を越えると空白（CLOB、NCLOB）かゼロバイト（BLOB）で間を埋めて LOB を延ばします。WRITEAPPEND は末尾に amount 単位を追加します。amount が 1 未満、32767 を越える、またはバッファを越える場合は位置 2 の ORA-21560、offset が 1 未満なら位置 3 の ORA-21560 です。
  - APPEND は同じ種類（CLOB と NCLOB は同じ）の元の LOB 全体を追加します。COPY は src_offset から dest_offset へ amount 単位をコピーし、元の末尾で止まってエラーになりません（src_offset が末尾を越えると何もコピーしません）。コピー先の間を埋め、コピー前の内容を使ってコピーするので、同じ LOB の重なる範囲も正しくコピーされます。
  - ERASE は offset からの単位を空白かゼロバイトで上書きし、LOB を短くしません。実際に消した数は amount に返ります。offset が末尾を越えると何も変えず、amount もそのままです。TRIM は LOB を newlen に切り詰めます（0 で空にし、空の LOB を 0 にしてもエラーではありません）。newlen が長さより大きいと ORA-22926、負なら位置 2 の ORA-21560 です。
  - SUBSTR は offset から最大 amount（既定 32767）単位を返し、CLOB と NCLOB では VARCHAR2、BLOB では RAW です。引数が NULL、amount が 1 未満か 32767 を越える、offset が 1 未満か末尾を越えるときは NULL です。INSTR は offset から pattern の nth 番目の出現を探し、1 から始まる位置を返し、なければ 0 です。引数や pattern が NULL か空、offset や nth が 1 未満のときは NULL です（SQL の INSTR の負のオフセットは採りません）。offset が末尾を越えると 0 です。COMPARE は offset_1 と offset_2 から最大 amount 単位を比べ、等しければ 0、最初に違う単位で小さいか大きいかに従い -1 か 1（短いほうが小さい）、ロケータか数値が NULL か不正（amount が 1 未満、offset が 1 未満）なら NULL です。
  - 定数は PTR 23 の DBMS_LOB Constants と同じです：CALL 12、SESSION 10、LOB_READONLY 0、LOB_READWRITE 1、FILE_READONLY 0、LOBMAXSIZE 18446744073709551615。複数の多重定義がある LOB 引数に型のない NULL を渡すと PLS-00307 です（GETLENGTH(NULL)、OPEN(NULL, 1)）。
  - 引数の範囲のエラーは ORA-21560 "ORA-21560: argument at position N is null, invalid, or out of range" です：READ の amount 2、offset 3、バッファ 2。WRITE の amount 2、offset 3。WRITEAPPEND の amount 2。ERASE の amount 2、offset 3。COPY の amount 3、dest_offset 4、src_offset 5。TRIM の newlen 2。CREATETEMPORARY の dur 3。
- **コンパイル時のエラー**（いずれも呼出しの位置に Statement ignored）：引数の個数か型の誤りは名前の位置で PLS-00306（APPEND と COPY で BLOB と CLOB を混ぜた、BFILE に CREATETEMPORARY、LOB に数値）。複数の多重定義に型のない NULL は名前の位置で PLS-00307。IN OUT や OUT の引数に定数やリテラルを渡すとその位置で PLS-00363（WRITE('abc', ...)、TRIM('abc', ...)）。関数を文として呼ぶと名前の位置で PLS-00221、手続きを関数として呼ぶと PLS-00222、パッケージを値として使うと名前の位置で PLS-00226、ない構成要素はその位置で PLS-00302 です。
- **Pro*COBOL のロケータのバインド変数。** Pro*COBOL はブロックの SQL-CLOB ロケータのホスト変数をバインド変数として渡し、DBMS_LOB はその LOB を読みます：Oracle Database Free 23.26.4 で測ると、`DBMS_LOB.SUBSTR(:L, 10, 1)` は LOB のテキストを返し、SQLCODE は 0 でした（Pro*COBOL Programmer's Guide 10.2、6-6、13-5 から 13-8）。インタプリタはこれを拒否します。ロケータの LOB は入力記述かデータベースの LOB で、インタプリタが持つ LOB ではないからです。メッセージはそう述べ、13-5 から 13-8 ページを示します。
- **まだ行わず、拒否するもの：** BFILE のロケータ（BFILENAME、FILEOPEN、FILECLOSE、LOADFROMFILE など）、SQL の永続的な LOB ロケータ、DBMS_LOB の他のサブプログラム（ISTEMPORARY、CONVERTTOBLOB、LOADCLOBFROMFILE、GETOPTIONS、LOB Buffering Subsystem など）。

<a id="plsql-records"></a>
## PL/SQL：Oracle Database Free 23.26 でのレコードとコレクション

インタプリタは PL/SQL Language Reference 23 の第 6 章、第 5 章（Using %ROWTYPE）、第 13・14 章の Record Variable Declaration、Collection Variable Declaration、Collection Method Invocation、Qualified Expression、%TYPE Attribute、%ROWTYPE Attribute、SELECT INTO Statement、FETCH Statement、RETURNING INTO Clause、BULK COLLECT Clause の各ページに従います。ページに書かれていないことは Oracle AI Database 26ai Free 23.26.4 で測りました（2026-12-20、%ROWTYPE は 2026-12-21）。ケースは crates/cobaltite-plsql/tests/cases/collections.toml、records.toml、rowtype.toml にあり、Oracle の結果はどのケースとも一致します。

- **マニュアルどうしが違うとき、Oracle は古いほうに従います。** LR 23 は DELETE(m, n) が「m と n が両方存在すれば」m から n までの要素を削除するとしています。PL/SQL User's Guide 10.2（Using Collection Methods）は "If m is larger than n or if m or n is null, DELETE(m,n) does nothing" です。Oracle は 10.2 のとおりで、DELETE(-10, 2) は要素 1 と 2 を削除し、DELETE(2, NULL) は何もしません。
- **NULL と整数でない添字に対するメソッドの動き。**
  - 添字は四捨五入されます：`a(1.6)` は `a(2)`、EXISTS(3.6) は EXISTS(4) です。
  - EXISTS(NULL) は FALSE、PRIOR(NULL) と NEXT(NULL) は NULL です。TRIM(NULL)、EXTEND(NULL)、EXTEND(1, NULL)、DELETE(NULL) は何もしません。
  - 要素が NOT NULL のネストした表の EXTEND は NULL の要素を追加します。
  - VARCHAR2 で索引付けした連想配列の `a('')` はキーを作り、FIRST はそれを NULL として返します。
  - VARCHAR2 のキーはバイトのバイナリ順です：`' '`、`'10'`、`'5'`、`'A'`、`'a'`。
- **実行時のエラー。**
  - ORA-06531：null の varray やネストした表の要素とメソッド（LIMIT と TRIM(0) も）。EXISTS は FALSE です。
  - ORA-06532：1 より小さい添字や varray の上限を超える添字、上限より多い要素のコンストラクタ、上限を超える EXTEND、EXTEND(n, 0)。
  - ORA-06533：要素数を超える添字、ある要素より多い TRIM、要素数を超える i の EXTEND(n, i)。
  - ORA-01403：削除された要素、ないキー、削除された i の EXTEND(n, i)。
  - ORA-06502：NULL の添字は "NULL index table key value"、長すぎるキーは "associative array key violates its type constraints"、PLS_INTEGER で索引付けした配列のテキストの添字は "character to number conversion error"、TRIM(-1) と EXTEND(-1) は詳細なしです。添字 2147483648 は ORA-01426 です。
  - 値が添字より先に評価されます：`a(5) := 1 / 0` は ORA-01476 です。
- **ネストした表の等価** は、要素が等しい組に分けられれば TRUE、要素数が違うか、どう組んでも等しくない組が残れば FALSE、それ以外は NULL です（"one-to-one correspondence"、SQL Language Reference 23、Comparison Conditions）。null のネストした表との比較は NULL です。CHAR の要素は空白を補って比べます。
- **レコード。**
  - `x := NULL` は各フィールドを NULL にします（NOT NULL のフィールドも）。連想配列のフィールドは空に、ネストした表のフィールドは null になります。
  - レコードの連想配列の新しい要素は、フィールドの初期値を持ちます。
  - 値がフィールドより少ない修飾式と `r()` では、残りのフィールドは初期値のままです。OTHERS はフィールドごとに変換されます：NUMBER のフィールドがあれば `r(OTHERS => 'x')` は ORA-06502 です。
  - %TYPE は型と NOT NULL を受け継ぎ、初期値は受け継ぎません。
- **%ROWTYPE。** LR 23 第 5 章 "Using %ROWTYPE"、第 6 章 "Declaring Items using the %ROWTYPE Attribute"、第 7 章 "Cursor Variables and %ROWTYPE"、第 14 章 "%ROWTYPE Attribute"、"Record Variable Declaration"。Oracle Free 23.26.4 で実測（2026-12-21）。
  - 表またはビューの `T%ROWTYPE`、明示カーソルの `c%ROWTYPE`、カーソル変数の `v%ROWTYPE` はレコードで、フィールドの名前と型は `SELECT * FROM T` またはカーソルの問合せの列（別名も含む）と同じです：NUMBER は精度と位取り付き、VARCHAR2 と CHAR は長さ付き、DATE、TIMESTAMP は秒の小数部の精度付き、RAW は長さ付き、ROWID と BOOLEAN も同じです（DBMS_SQL の型コード 180、23、11、252。実測）。ない表は表名の位置に PLS-00201、続いて行 0、列 0 に `PL/SQL: Compilation unit analysis terminated`。レコードにないフィールドはその位置に PLS-00302 で Statement ignored。弱い REF CURSOR と SYS_REFCURSOR は行型を持たず、`v%ROWTYPE` は変数の位置に PLS-00320 で、コンパイルを終わらせます。
  - データベースがないときは、`SELECT * FROM T` とカーソルの問合せの列を、入力の記述の `columns` 付きの答えから取ります（input.md、"PL/SQL インタープリター"）。その答えがなければ %ROWTYPE は理由付きで拒否します。カーソルの列は、それを最初に必要とする %ROWTYPE の位置で記述します。
  - 二つの %ROWTYPE レコード、またはカーソル FOR ループのレコードは、フィールドの種類と順序が同じなら互換です。名前、長さ、NUMBER の精度、CHAR か VARCHAR2 か、どの表かは関係しません。同じフィールドの種類の RECORD 型も %ROWTYPE と互換ですが、二つの TYPE RECORD 型は互換でないままです（LR 23 第 6 章 "Data Type Compatibility"、"Assigning One Record Variable to Another"）。フィールド数が違うか、NUMBER と VARCHAR2 が違うと、値の位置に PLS-00382、文の始まりに Statement ignored です。
  - SELECT INTO、RETURNING INTO、FETCH INTO は行を位置の順にレコードのフィールドへ入れ、代入と同じく変換します。フィールド数と、レコードがほかのターゲットと一緒にあるときのエラーは上の静的 SQL とカーソルにあります。INSERT ... RETURNING の DATE フィールドは NLS_DATE_FORMAT で読みます。弱いカーソル変数の FETCH でレコードと行の列数が違うと、FETCH の行で ORA-06504 です。
  - ROWID は独自の型です（2026-12-21 に Oracle Free 23.26.4 で実測。ケースは rowtype.toml）：ROWID と VARCHAR2 は互いに代入でき、%ROWTYPE のレコードのフィールドとしても同じです。ROWID から RAW と RAW から ROWID は PLS-00382 で、ROWID のフィールドを持つ cursor%ROWTYPE は RAW のフィールドを持つレコードと互換ではありません。
  - 型の合わない列の SELECT INTO は、SELECT リストのその列の位置に `PL/SQL: ORA-00932: expression is of data type X, which is incompatible with expected data type Y`、SQL Statement ignored 付きです：ROWID の列を RAW のフィールドへ（RAW は BINARY と呼ばれます）、RAW や NUMBER を ROWID へ、DATE や TIMESTAMP を NUMBER、RAW、ROWID へ、BOOLEAN を DATE や RAW へ。TIMESTAMP の列は DATE のフィールドに入り、DATE の列は TIMESTAMP のフィールドに午前 0 時として入ります。
- **コンパイルのエラーと、Oracle が報告する位置。**
  - メソッド名の位置で PLS-00306：varray の DELETE(n)、連想配列の EXTEND と TRIM、式の中のプロシージャのメソッド、添字のない EXISTS。文としては文の先頭の位置です。関数のメソッドを文にするとそこで PLS-00221 です。EXISTS(TRUE) は式の先頭で PLS-00306 です。
  - varray、連想配列、レコード、レコードのネストした表の `=` は演算子の位置で PLS-00306、レコードの IS NULL はオペランドの位置です。
  - 値の位置で PLS-00382：別の型のコレクションやレコード、連想配列や NOT NULL の要素・フィールドへの NULL、スカラーとコレクションやレコードの間の代入、BOOLEAN の添字。
  - NOT NULL の要素のコンストラクタの NULL の位置で PLS-00567、上限 0 では VARRAY の位置で PLS-00537、同じ名前の二つのフィールドは一つ目の位置で PLS-00410 です。これらはコンパイルを終わらせます。
  - 知らないフィールドやメソッドはその位置で PLS-00302、スカラーのフィールドはドットの後の名前の位置で PLS-00487（%TYPE では変数の位置）、型名のフィールドは PLS-00330、初期値のない NOT NULL のフィールドは PLS-00218、同じ名前の二つの型は二つ目の位置で PLS-00305 です。
  - レコードの修飾式：値が多すぎるか知らない名前は型の位置で PLS-00306、名前付きの値の後の位置による値はその位置で PLS-00312、同じ名前が二度なら型の位置で PLS-00703 です。
- **拒否するもの：**
  - 連想配列の IS NULL と、コレクションと NULL の `=`：LR 23 はどちらも禁じ（"Collection Comparisons"）、Oracle は受け付けます（連想配列の IS NULL は FALSE）。
  - スカラーのコレクションの `a(1)(1)`。Oracle は PLS-00224 を返します。
  - 列が NUMBER、VARCHAR2、CHAR、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN 以外の表の %ROWTYPE、数値やテキストを BOOLEAN のフィールドに入れること（Oracle は変換します）、`columns` 付きの答えがないときの %ROWTYPE。
  - ブロックの型でも付録 E（PL/SQL Predefined Data Types）の型でもない型名。データベースの型かもしれないためです。ないとき Oracle は PLS-00201 を返します。

<a id="procobol-the-refused-statements-in-the-manuals-on-docsoraclecom"></a>

## Pro*COBOL：docs.oracle.com での拒否する文についてのマニュアル

2026-12-21 に、[input.md](input.md#拒否する-procobol-の文)で拒否する三つの文と、二つ以上の表の副問合せを DML の表にする文のために調べました。すべて Oracle の docs.oracle.com にある公式マニュアルのページで、ほかのサイトは使いませんでした。

- **名前を引用符で囲まない `WHENEVER ... DO CALL`。**
  - Pro\*COBOL Programmer's Guide 26ai、Error Handling and Diagnostics、WHENEVER Directive：`EXEC SQL WHENEVER <condition> DO CALL <subprogram_name> [USING <param1> ...] END-EXEC`、「The action subprogram name may have to be in double quotes in the DO CALL clause of the WHENEVER directive」、例 `WHENEVER SQLERROR DO CALL "SQL-ERROR"`。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/error-handling-and-diagnostics.html
  - Pro\*COBOL Programmer's Guide 26ai、Embedded SQL Statements and Precompiler Directives、WHENEVER の `subprogram_name`：「The subprogram to be executed. It may have to be inside quotes」。
  - 21c、19c（E96466-02）、12c（https://docs.oracle.com/database/121/LNPCB/pco08err.htm）、11.2（e10826）、9.2（A97385_01/a96109.pdf）のガイドも同じ文です。
  - Pro\*FORTRAN Supplement 21c、Error Handling and Diagnostics、WHENEVER：`EXEC SQL WHENEVER <condition> DO CALL <subroutine_name>`、例 `DO CALL INSERR`。名前は FORTRAN の副プログラムです。https://docs.oracle.com/en/database/oracle/oracle-database/21/zzfor/error-handling-and-diagnostics.html
  - Pro\*C/C++ には DO CALL がありません。
  - COBOL で引用符のない名前が何かを述べたものはありません。
- **`RETURNING ... INTO` のホスト表。**
  - Pro\*COBOL Programmer's Guide 26ai、Embedded SQL、DML Returning Clause：`{RETURNING | RETURN} {expr [,expr]} INTO {:hv [[INDICATOR]:iv] [, :hv [[INDICATOR]:iv]]}`、「The returning_clause is not allowed with a subquery. It is only allowed after the VALUES clause.」ホスト表や複数行には触れていません。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/embedded-SQL.html
  - Pro\*COBOL Programmer's Guide 26ai、Host Tables：「You can use host tables as input variables in the INSERT, UPDATE, and DELETE statements and as output variables in the INTO clause of SELECT and FETCH statements」、「Mixing scalar host variables with host tables in the VALUES, SET, INTO, or WHERE clause is not allowed.」RETURNING には触れていません。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/host-tables.html
  - Pro\*C/C++ Programmer's Guide 26ai、Host Arrays：INSERT、UPDATE、DELETE と SELECT、FETCH INTO について同じ文、混用について同じ文で、RETURNING には触れていません。https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/host-arrays.html
  - Pro\*C/C++ Programmer's Guide 26ai、Embedded SQL、DML Returning Clause：「Oracle Dynamic SQL Method 4 does not support the DML returning clause; but ANSI Dynamic SQL Method 4 does. Support for DML statements with a DML returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL.」https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/embedded-SQL.html
  - SQL Language Reference 26ai、INSERT、returning_clause：「When operating on multiple rows, a DML statement with the returning_clause stores values from expressions, rowids, and REFs involving the affected rows in bind arrays.」https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/INSERT.html（UPDATE と DELETE も同じ）。
  - Oracle Call Interface Programmer's Guide、Binding and Defining in OCI、「Array Interface for DML RETURNING Statements in OCI」：OCI のインタフェースで、Pro\*COBOL のものではありません。
  - `RETURNING ... INTO` でホスト表をどう使うかを述べたものはありません。
- **二つ以上の表の副問合せを INSERT、UPDATE、DELETE の表にする文。**
  - SQL Language Reference 26ai、Using Subqueries：「You may use subqueries in place of tables in this way as well in INSERT, UPDATE, and DELETE statements.」https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/Using-Subqueries.html
  - SQL Language Reference 26ai、CREATE VIEW、Notes on Updatable Views（キー保存表）、DELETE：結合ビューの DELETE は最初のキー保存表を使い、なければ ORA-01752。https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/CREATE-VIEW.html https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/DELETE.html
  - Oracle Database Administrator's Guide 19c、24.1.5 DML Statements and Join Views（24.1.5.1 の規則：基表は一つだけ、UPDATE の規則と 24.1.5.3.1 の ORA-01779、DELETE の規則、INSERT の規則と 24.1.5.3.3 の ORA-01776、24.1.5.2 Key-Preserved Tables）。https://docs.oracle.com/en/database/oracle/oracle-database/19/admin/managing-views-sequences-and-synonyms.html
  - これらの規則はデータベースのキーによるので、文は拒否しません：その答えかデータベースが決めます（crates/cobaltite-ir/src/sql.rs の not_updatable、tests/oracle/subquery.cbl）。

## Micro Focus：Enterprise Developer 2.1 から 2.3 の英語の図とマネージ COBOL リファレンスの図

2026-12-21、レベル 16 から 18 の厳格モードの仕様のために調べたもの（docs/todo.md、"Strict mode"）。

- **2.1 の英語の言語リファレンス**（`reference/micro-focus/enterprise-developer-2.1-en`、2013 年に保存された documentation.microfocus.com の infocenter）。
  - ここにある画像で 3.0 とバイトが同じもの：`HRLHLHCLAN20IMG`、`HRLHLHCLAN24IMG`、`HRLHLHCLAN26IMG`、`HRLHLHPDF308IMG`、`HRLHLHPDF309IMG`、`HRLHLHPDF333IMG`、`HRLHLHPDF509IMG`。5.0 とバイトが同じもの：`HRLHLHPDF212IMG`、`HRLHLHPDF325IMG`、`HRLHLHPDF421IMG`、`HRLHLHPDFX14IMG`、`HRLHLHPDFX16IMG`、`HRLHLHPDFX17IMG`。
  - 2.1 の `HRLHLHPDF310IMG` は `literal-5` を描き、2.1 から 2.3 の日本語の `lrpdf310` は `整数-5` を描く。
  - ページが参照するが最初のダウンロードになかった画像は、Wayback Machine から取得し `reference/micro-focus/enterprise-developer-2.1-en` に置いた（`http://web.archive.org/web/<ts>id_/http://documentation.microfocus.com/help/topic/com.microfocus.eclipse.infocenter.enterprisedeveloper.eclipsewin/<image>`）：`DELEGATEID2010IMG-low.png`（20130614080535）、`VALUETYPEID2010IMG-low.png`（20130614092427）、`GUID-429DB6B2-…-low.png`（20130614095032）、`GUID-A39F9673-…-low.png`（20130614103640）、`GUID-BAE7479C-…-low.png`（20130614105518）はいずれも 3.0 とバイトが同じ。`INTERFACEID2010IMG-low.png`（20130614063048）は 5.0 とバイトが同じ。
  - 保存なし（CDX 照会、2026-12-21）：`ENUMID2010IMG`（記録はあるが "not archived" が返る）、`OPERATORIDEXT2010IMG`、GUID-56C6A560、GUID-7E83ECBD、GUID-924AD690、GUID-C49355E8、GUID-CAD90412、GUID-08D4E27F、GUID-451A097C、GUID-BA83AAC3、`HRLHLHPDF323IMG`、`HRLHLHDEBU04IMG`、`HRLHLHOOXT01IMG`、`HRLHLHPDFC49IMG`、`HRLHLHDRMF01IMG`、`02`、`07`、`08`、`HRLHLHPDF605IMG`、`607`、`804`、`805`、`821`、`822`、`922`、`HRLHLHPDFB06IMG`、`B09`、`B10`、`HRLHLHPDFC11IMG`、`C14`、`C48`、`C55`、`ITERATORID2010IMG`。
- **2.2 から 2.3 は 2.1 からの推定。** 英語のページで 2.1 を書く仕様は 2.2 から 2.3 も書く（"2.1 にあるものは 2.2 から 2.3 も持つ"）。これは推定で、読んだものではない：
  - 2.2 から 2.3 の英語のページは見つからない。
  - 2.2 から 2.3 の日本語の図は英語の図より遅れている（2.2 Update 2 の `lrpdf603` はまだ OPTIONAL を描かない）。
- **2.1 から 2.3 の日本語のマネージ COBOL リファレンス**：`https://www.amc.rocketsoftware.co.jp/manuals/{ED21,ED22,ED22U1,ED22U2,ED23}/html/<page>`、保存先は `reference/micro-focus/enterprise-developer-{2.1,2.2,2.2-u1,2.2-u2,2.3}-ja/GUID-*`、85 の JVM ファミリー（`flag: none`）のページ。2026-12-22 に画像の SHA-256 で Visual COBOL 3.0 のページ（`…/manuals/VC30/Eclipse/<page>`）と比べた。以下の組はファミリーを数え、1 つのファミリーが 2 つの組に入ることがある（一部の版でバイトが違い、別の版ではページがない）ため、67 + 17 + 29 は 85 より多い。
  - 67 ファミリーは 5 版の一部またはすべてで 3.0 とバイトが同じ画像を参照する。その仕様はそれらの版を書く。
  - 17 ファミリーは 2.1 から 2.2 Update 2 でバイトの違う画像を持つ。2.3 は 3.0 とバイトが同じ。UNSTRING（GUID-09861D8F、2.2 Update 1 と 2）と文の一覧（GUID-37768407）は同じ構文を描くので、3.0 の仕様がそれらの版を書く。残りの 15 は `@2.1-2.2U2` として書き写す（STRING は `@2.2U1-2.2U2`）。
  - これらの図にないが、Visual COBOL for Visual Studio 10.0 の Cumulative Changes がそれより早い版としているものは、3.0 の仕様の `known:` 行にする：コンストラクター、デリゲート、反復子、インデクサーのメソッド シグネチャと CONSTANT は 2.2 Update 1（p. 79）、名前付きパラメーターは 2.2（p. 84）、メソッドの SYNC は 2010 R4（p. 95）。コンストラクターのアクセス修飾子と STATIC は 2.1 の別のページにある（HRLHLHPDFX06、GUID-AD6B1202）。
  - 6 ファミリー（GUID-123C80FB、129A6E5F、7FC564F6、81641E74、C13D0E12、DFCD0020：コレクションのリテラルのキー、INVALID KEY と終わりの語、見出しのないコンストラクターの文、型のないレベル 78 のフィールド）のそれ以外の新しい構文には、より早い日付がない。文法がレベル 16 と 17 の印を持つまで、これらは `PARTIAL_OPEN` に入れる。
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
  - 12.0 と 10.0 の Cumulative Changes に年代のないもの：INSPECT の TRAILING、ブール型の COMPUTE、STOP ITERATOR、XML PARSE の各句、ACCEPT FROM ENVIRONMENT（書き方 6）、ALLOCATE、FREE、JSON GENERATE、RM/COBOL の章の CODE-SET、RECORD DELIMITER、CONTROL 句。
- **amc に残る 2.1 から 2.3 の英語の図**（T0103、2026-12-22）。ED21 から ED23 のサイトは、日本語のページの横に英語版の図を残しています。そのうち 63 を保存しました（`reference/README.md` の T0103 の 2 行）。
  - 年代の決め方：その版の読めるページが名指す図（`reference/micro-focus/enterprise-developer-2.1-en` の英語 2.1、日本語サイトに残る英語のページ、たとえば 2.2 Update 2 の GUID-FF194F09）は、その構文の年代を決めます。ある版のサイトにだけあり、その版の読めるページが名指さない図では、レベルを早めません。遅いほうの境界のままです（PM の決定、T0103）。
  - 読めるページで年代が決まるもの：`PERFORM` の書き方 3 の KEY と VALUE（2.2 Update 2 の GUID-FF194F09 が GUID-4FAFD785 を名指す）、SEPARATE のない TRAILING（2.3 の HRLHLHDRMF01U908 が GUID-120E9C49 を名指す）、BINARY(n)、COMP-4(n)、COMP-5(n)（2.3 の HRLHLHDRMF01U909 が GUID-19C46888 を名指す）、2.1 の USAGE BIT（英語 2.1 の HRLHLHPDF40Q が名指す GUID-BA7A2ACD）。
  - 英語 2.1 にないもの：>=、<=、EQUALS、EXCEEDS の前の NOT（HRLHLHPDF605IMG と演算子の表 HRLHLHPDF616IMG から 623IMG）、`CHAIN` の ON EXCEPTION と ON OVERFLOW（HRLHLHPDF812IMG）、`INVOKE` で省略できる OF と IS（HRLHLHPDF922IMG）、DATE-AND-TIME と DAY-AND-TIME（HRLHLHPDF802IMG）。
  - サイトにだけあるもの（早める根拠には使わない）：ED22U1 に初めて出る GUID-2C833D31、ED22U2 で描き直された `READ` の図 HRLHLHPDFB06IMG、B09、B10、ED23 で 4.0 のバイトを持つ HRLHLHPDFC11IMG、C14、GUID-924AD690、CAD90412、C7FFE7AA、HRLHLHPDF804IMG から 822IMG。
  - 404 が返ったもの：GUID-4FAFD785 は ED21、ED22、ED22U1、ED30、GUID-FF194F09 は ED21 から ED22U1、GUID-70A5E06D は ED23、HRLHLHPDF810IMG-low.png は ED21 から ED23、GUID-53ED6D97、0A73140E、2A637728、5A2A8882（`.png`）は ED21 から ED23、GUID-C343BC7C と GUID-B06EF9E6 は ED21 と ED22U2、HRLHLHDRMF04IMG は ED23、ED30/html/*（3.0 は ED30/Eclipse の下）。
  - Wayback Machine：GUID-70A5E06D（availability API）と HRLHLHPDF810IMG（CDX が空）の保存はありません（2026-12-22）。
  - NX から VC for VS 10.0 への Cumulative Changes は、`PERFORM` の KEY と VALUE、DATE-AND-TIME、POSITION、EQUALS、`SET` の ADDRESS OF、行順ファイルの RECORD DELIMITER の年代を示していません。

<a id="cics-five-options-of-enterprise-developer"></a>

## CICS：Enterprise Developer がサポートする五つのオプション

2026-12-21 に、ほかのシステムの `SYSID`、`RBA` と `XRBA` 付きの `WRITE`、`READNEXT` と `READPREV` の `TOKEN`、`SEND MAP` の `SET`、コンテナの変換で CICS が何をするかを調べました。結論は [cics.md](cics.md#five-options-of-enterprise-developer) にあります。

見つかったもの：

- `reference/micro-focus/other-books/cics-support.tsv` とページ `HRRHCAPI*.html` の Enterprise Developer 11.0 のラベル：ラベルだけで、動作はありません。
- `https://publibfp.dhe.ibm.com/epubs/pdf/` の CICS TS 5.3 Application Programming Reference SC34-7402-00（`dfhp4h00.pdf`）、Application Programming Guide SC34-7401-00（`dfhp3h00.pdf`）、Intercommunication Guide SC34-7415-00（`dfht1h00.pdf`）。5.2 のもの（`dfhp4g00`、`dfhp3g00`、`dfht1g00`）も。`reference/` には保存していません（それぞれ 3.5 から 5.9 MB）。
- Web 取得で読んだ CICS TS 6.x と 5.6 の READNEXT、WRITE、「CICS-supported conversions」（dfht8kn）、「Latin-1 and Latin-9」（dfht8c0067）、5.5 の FILE attributes（dfha4_attributes）。
- `reference/ibm/` にある CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1（1991）、「Full function BMS」、189 ページ：`SET` のページ一覧と、データストリームの形式が保証されないこと。
- `SYSIDERR` のときの EIBRCODE のバイト 1、2：CICS TS 5.3 API リファレンス SC34-7402-00、EIB フィールド、EIBRCODE の注 1 と図 5（印刷 899 ページ、PDF 913 ページ）。2026-12-21 に `pdftotext -raw` でページの文字を確認：X'0C00' は「name not that of TCTSE」、X'0C04' は「name not that of remote TCTSE」。EIBFN X'0E'（`LINK`）には `SYSIDERR` の行がありません。
- ESDS への `WRITE` のバックアウト：CICS TS 5.3 Recovery and Restart Guide SC34-7424-00（同じ場所の `dfht2h00.pdf`。2026-12-21 に `dfha*`、`dfhe*`、`dfhs1`、`dfht2` から `dfht5` の名前を順に試して発見）、「Transaction backout」、「BDAM files and VSAM ESDS files」（18、19 ページ）：「CICS cannot remove new records added by the unit of work」。グローバルユーザー出口 XFCLDEL がレコードに削除の印を付けることがあり、それがなければ「CICS handles the unit of work as backout-failed」。「Logical delete not performed」（24 ページ）も参照。どちらも記述にはないので、そのときの `SYNCPOINT ROLLBACK` は拒否のままです。
- `READNEXT` と `READPREV` の `TOKEN`（2026-12-22、`pdftotext -layout` で取り出した SC34-7402-00 のテキスト）：READNEXT の 457 ページ（「CICS supports only one TOKEN in a browse sequence」、「An UNLOCK in a browse invalidates the TOKEN returned by the last request」）と 462 ページ（TOKEN、UPDATE：「If you specify UPDATE, you must also specify TOKEN」）、READPREV の 472 ページ（その TOKEN の文には `RESETBR` がありません）、DELETE の 150 ページの TOKEN（「returned on a previous READ UPDATE or BROWSE for UPDATE request」）と 151 ページの RESP2 47、UNLOCK の 721 と 722 ページ（「It only invalidates the TOKEN value so that it cannot be used to complete an update」。READNEXT や READPREV の UPDATE の TOKEN では「the UNLOCK command invalidates the TOKEN value」）。

見つからなかったもの：

- CICS のページで、VSAM が入力順ファイルの新しいレコードのアドレスをどう計算するか：WRITE は CICS が計算するとしか述べていません。Micro Focus の File Handler（Server Express 4.0 SP2、amc.rocketsoftware.co.jp の `fhexfh.htm`、「Relative Byte Addressing」）はアドレスをどこに置くかを述べ、どう数えるかは述べていません。Enterprise Developer 11.0 のページ EXTENDEDESDS（GUID-1833BA68）、EXTENDEDESDSXRBA（GUID-391E537A）、SXRBAFORMAT（GUID-6996F4F6）は拡張ファイルを有効にするだけです。Web 検索（`Enterprise Server ESDS "relative byte address" Micro Focus file handler record sequential RBA offset`、`z/OS DFSMS Using Data Sets "relative byte address" "control interval" ...`）は File Handler と DFSMS の制御インターバルのページを見つけましたが、CICS の規則はありませんでした。
- BMS が `SET` で返すデータストリームのバイト：5.3 の API リファレンスにも Application Programming Guide にも、SC33-0512-1 にもありません。
- Enterprise Developer のファイルが RLS モードかどうか：READNEXT と READPREV のページ（HRRHCAPIAR02、AR03）にはラベルしかありません。
- `READNEXT` と `READPREV` の `TOKEN` について、5.3 の READNEXT、READPREV、REWRITE、DELETE、UNLOCK のページは次のことを述べていません：ファイルへの `REWRITE`、`DELETE`、`UNLOCK` が、それが指定しないブラウズのトークンを終わらせるかどうか（拒否）、有効でなくなったトークンがどの条件になるか（`INVREQ` 47 の文は更新のための読み取りについてのもので、47 は UNLOCK から推論）、`RESETBR` が `READPREV` のトークンを終わらせるかどうか（「only one active TOKEN at a time for a given REQID」から推論）。
- CICS の変換イメージがどの技法（ラウンドトリップ、強制サブセットなど）を使うか：dfhp3_dcprep にはなく、Web 検索（`CICS "Enabling Unicode data conversion by z/OS" CONVERSION technique search order ...`）では `ER` を使うという Db2 の助言しか見つかりませんでした。
- CICS 自身の変換表のバイト：「Earlier releases of CICS used a set of tables to carry out conversions, and conversions that use those tables continue to be supported」（Application Programming Guide 5.3、dfhp3_dcprep）ですが、それを示すページは見つかりませんでした。
- `https://www.ibm.com/docs/...` と `https://www.ibm.com/docs/en/SSGMCP_5.6.0/pdf/api-reference_pdf.pdf` は curl に 403 を返します。Web 取得なら HTML のページを読めます。`dfhp4h01.pdf` は 404、6.1 の `dfha4_attributes` は 404 です。

<a id="cics-container-conversion"></a>
## CICS：コンテナの変換

2026-12-22 に、`FROMCODEPAGE` と `INTOCODEPAGE` のコードページ、`CONVERTST(NOCONVERT)` の値、CCSID 1201 と 1202 のバイト順を調べました（台帳 T0061）。結論は [cics.md](cics.md#conversion-of-containers) にあります。

見つかったもの：

- コードページの IANA の名前：CICS TS 5.3 Intercommunication Guide SC34-7415-00（`dfht1h00.pdf`、`reference/ibm/`）、第 35 章「CICS-supported conversions」（dfht8kn）、表 33 から 69、361 から 373 ページ。`pdftotext -raw` で読みました。
- これらの名前で大文字と小文字は区別されません：IANA のレジストリ「Character Sets」（`https://www.iana.org/assignments/character-sets/character-sets.xhtml`）の「no distinction is made between use of upper and lower case letters」。
- `NOCONVERT` は「CVDAs and numeric values」（dfha813）で 734 で、すでに `crates/cobaltite-ir/src/cvda.txt` にあります。
- オプションと条件：CICS TS 5.3 API リファレンス SC34-7402-00、PUT CONTAINER（428 から 431 ページ）と GET CONTAINER（284 から 288 ページ）。
- 「Handling CCSID 1200」：Application Programming Guide 5.3 SC34-7401-00（dfhp3_dcprep、296 ページ）：バイト順マークが別に示さない限り 1200 はビッグエンディアンで、CICS は 1200、1201、1202 の間を自分で変換します。

見つからなかったもの：

- CCSID 1201 と 1202 のバイト順（後に T0141 で見つかりました。下を参照）。調べたもの：上の CICS TS 5.3 の 3 冊、z/OS 2.4 XML System Services SA38-0681-40（`reference/ibm/`、「UTF-16 (big endian) 1200」だけ）、Enterprise COBOL 6.4 Language Reference（big-endian、little-endian、byte order mark という語だけ）、CDRA パッケージの索引 `tabindex.txt`（`reference/ibm-cdra/intro.zip`、1200 だけ）。`https://www.ibm.com/docs/api/v1/content/...` は curl に 403 を返し、Wayback Machine はそのとき停止中で、`publibfp.dhe.ibm.com/epubs/pdf/` の PDF 名 `cunu100_v2r3` から `cunu100_v2r5` と `cunu1a00` から `cunu1a30`（z/OS Unicode Services）は 404 でした。

### CCSID 1201 と 1202 のバイト順

1201 は UTF-16 ビッグエンディアン、1202 は UTF-16 リトルエンディアンで、1200 も UTF-16 ビッグエンディアンです（2026-12-22 に調査、台帳 T0141）。IBM の CCSID レジストリと CICS 自身のコードページ表の両方がそう書いています。

見つかったもの：

- CICS TS 5.3 Internet Guide SC34-7416-00（`reference/ibm/cics-ts-5.3-internet-guide-sc34-7416-00.pdf`）、付録 A「HTML coded character sets」、表 27、396 ページ：「Unicode UTF-16 big-endian utf-16be 1201」と「Unicode UTF-16 little-endian utf-16le 1202」、「UTF-16 utf-16 1200」。付録は「All of these values are valid for code page conversion options」と書き、WEB RECEIVE と WEB SEND（クライアントとサーバー）、WEB CONVERSE、DOCUMENT RETRIEVE、WEB READ FORMFIELD、WEB STARTBROWSE FORMFIELD が対象です。
- CICS TS 5.2 Internet Guide SC34-7281-00（`reference/ibm/cics-ts-5.2-internet-guide-sc34-7281-00.pdf`）と CICS TS 5.6 のページ「HTML coded character sets」（dfhtldy、`https://www.ibm.com/docs/en/SSGMCP_5.6.0/reference-connectivity/web/dfhtldy.html`、web fetch で読みました）にも同じ行があります。
- IBM Globalization の CCSID 情報文書（CDRA レジストリ、Wayback のキャプチャを `reference/ibm/globalization-ccsid/` に保存）：CCSID 1201（04B1、2014-11-30 のキャプチャ）「Data is big endian order」、エンコード方式 7200。CCSID 1202（04B2、2016-06-16）「Data is in little endian order」、エンコード方式 720B。CCSID 1200（04B0、2016-03-27）「Data is big endian order」、エンコード方式 7200。
- エンコード方式のページ（`es.html`、2018-04-05 のキャプチャ）：7200 は「Unicode, UCS-2, including UTF-16 to allow for support of surrogates, Big Endian order」、720B は同じで「Little Endian order」。
- 2 つのページの違いは私用領域だけです：1200 は「PUA of the BMP is IBM default in the last 256 code positions」、1201 は「PUA of the BMP is generic UDCs in all code positions」（同じページ）。IBM が書いていない推論：1200 と 1201 の間の変換で私用領域は変わらず、バイトもそのままですが、それはバイト順マークのない 1200 のデータだけです。dfhp3_dcprep（5.3、296 ページ）は「CICS respects the byte order marker for inbound conversions」と書いているので、BOM のある 1200 のデータはバイトが保たれません。

未解決のもの（バイト順とは別）：

- 1201 や 1202 のデータの先頭にあるバイト順マークを CICS が尊重するのか取り除くのか。dfhp3_dcprep（5.3、296 ページ）は「CICS respects the byte order marker for inbound conversions」と「All outbound data for CCSID 1200 is UTF16-BE」だけを書き、1201 や 1202 のデータの BOM について書いたページは見つかりませんでした。
- 1200 のデータの先頭のバイト順マークを CICS が引き継ぐかどうか（2026-12-22 調査、台帳 T0147）。dfhp3_dcprep は、マークが残りのバイト順を決めるとは書きますが、マーク自身が残るかどうかは書いていません。ほかの出典が一致しないため、Cobaltite はそのようなデータを拒否します：
  - Unicode Standard 15.0、第 3 章、3.10 節（`reference/unicode/unicode-15.0-ch03.pdf`、131 ページ）、D98：「In the UTF-16 encoding scheme, an initial byte sequence corresponding to U+FEFF is interpreted as a byte order mark ... The BOM is not considered part of the content of the text.」D96：「In UTF-16BE, an initial byte sequence <FE FF> is interpreted as U+FEFF zero width no-break space.」
  - IBM の CCSID 1200 文書はエンコード方式 7200「Big Endian order」を挙げ、「endianness is determined by byte order mark (BOM)」の 720F ではありません（`es.html`）。Unicode Standard によれば、そのようなデータの先頭の FE FF はマークではなく内容です（D96）。
  - それでも CICS は 1200 について「respects the byte order marker」と書いており、マークがあるのは UTF-16 エンコード方式（D98、方式 720F）だけです。Internet Guide 5.3 の表 27 は 1200 を `utf-16`、1201 を `utf-16be` と呼びますが、変換の後に何を書くかを示すページはありません。

調べたが新しい答えがなかったもの：CICS TS 5.6「Unicode data」（gmgm001、1200、13488、17584 だけで、BOM がなければどれもビッグエンディアン）、IBM i 7.4「CCSID values defined on IBM i」（1200 と 13488 だけ）、Db2 for LUW 11.5「Supported territory codes and code pages」（読んだ部分は 1200 だけ）。比較のため CICS TS 4.x Internet Guide SC34-5445-00（`dfhtl00.pdf`）も取りましたが、UTF-16 のバイト順の表はありません。これらの資料で足りたので、z/OS Unicode Services User's Guide と CDRA SC09-2190 は必要ありませんでした。

<a id="procobol-comp5-format"></a>
## Pro*COBOL：オプション COMP5 と FORMAT

[input.md](input.md#comp5-と-format)（台帳 T0069）のために 2026-12-21 と 2026-12-22 に調べました。

- **ローカルのマニュアル `reference/oracle/` で COMP5、COMP-5、FORMAT=、TERMINAL、VARIABLE、pcbcfg を検索。**
  - Programmer's Guide 8.0.5、8.1.5、8.1.6、9.0（A89865-01）、9.2（A96109-01）、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26（PDF）と 26 の日本語 HTML：COMP5 はどのオプションの表にもありません。ガイドにあるのは、byte-swapped プラットフォームについての注（10.2 の 14-7）、「Byte-Order of Binary Data」（10.2 の A-2；26 の A.1.7、GUID-1DC74BAF）、byte-swapped プラットフォームでの SQLDA と INTEGER のバッファーの COMP5（10.2 の 11-3 と Table 11-2；26 の GUID-BD97527B と GUID-55C667BD）、26 からの「not supported on SPARC Solaris 64 bit」（GUID-AFBB4EE2）と「not available on SPARC Solaris 64 bit」（GUID-2A80FF01）だけです。
  - FORMAT：8.0.5 から 10.2 は `{ANSI | TERMINAL}`、TERMINAL は 8.0.5 では「columns 1 through 6 are omitted, making column 7 the left-most column」（3-2）、8.1.5 からは「can begin in column 1 (the left-most column), or column one can be the indicator area」（8.1.5、2-12；9.0、9.2、10.2 も同じ）、11.1 からは `{ANSI | TERMINAL | VARIABLE}`（11.1、14-17；26、GUID-B054DAC4）。「Flexible B Area Length」は 11.1 から（11.1、5-16；26、GUID-B871F7A4）。
  - Windows 版 Getting Started 8.1.6（A73024-01、2-3）、9.0.1（A90168-01、2-3）、9.2（A96113-01、2-3）、10.1（A96113-03）、10.2（A96113-04、2-2）と、10.1（B13655-01）、10.2（E05651-01、`build.htm#sthref64`）の日本語版：このオプションを説明する唯一の場所で、`pcbcfg.cfg` の `COMP-5= yes | no` と YES、NO の働きが書かれています。8.1.6 には Fujitsu COBOL の場合（「comp5 must be set to yes」）もあります。
  - Pro\*COBOL Supplement 1.8（A42524-1、第 1 章 Coding Area；第 4 章 SQLDA）：TERMINAL は 1 から 6 桁目を落とします。byte-swapped プラットフォームでは SQLDA に COMP5 を使います。Programmer's Guide to the Oracle Precompilers 1.8（A42525-1、第 6 章）：COMP5 は「on byte-swapped platforms that use MicroFocus COBOL」のもの、`FORMAT={ANSI|TERMINAL}`。
  - 12.1 から 23 の Release Notes：「Pro*COBOL no longer creates over 72 columns when a variable is modified by varying with comp5=yes (14708769)」（12.2 と 23、修正された不具合）。11.1 の README（日本語、E05740-04）の修正された不具合：453141、comp5=yes でも COMP-4 が COMP-5 に変わらなかった（つまり COMP-4 も変換される）；470161、一部のプラットフォームで COMP-5 のかわりに COMP5 が生成された；707568、FORMAT=TERMINAL で 1 桁目から始まる行がプリコンパイラ・エラーになった；804021、format=terminal で生成される sql-runtime-vars が 0 桁目ではなく 7 桁目に置かれた。どれも、どの項目が変換されるかは述べていません。
  - IRECLEN、2026-12-22：どのリリースも `IRECLEN=integer`、既定値 80、「Cannot be entered inline」、「should not exceed the value of ORECLEN」、最大値は「system-dependent」：Precompilers 1.8（A42525-1、第 6 章）、8.0.5（7-25）、9.2（14-25）、10.2（14-19）、11.1（14-20）、26（14.8.25、GUID-251BA944）。ORECLEN の既定値は 80（26、GUID-0CB1B401）。IRECLEN 桁目より後のテキストがどうなるかを述べるページはありません。
- **Web、2026-12-22。**
  - Pro\*COBOL Precompiler for Windows NT and Windows 95/98, Getting Started, 8.1.5（A67993-01）第 2 章、https://docs.oracle.com/cd/A69464_01/nt_815/server.815/a67993/Output/ch2.htm ：Fujitsu と Micro Focus の表は同じです。8.1.5 の構成ファイルは「has the following option: comp5=yes」。オプション自体の既定値はありません。
  - COMP5 を含む Linux と UNIX 版の Administrator's Reference を検索：見つかりません。ある検索結果が My Oracle Support note 412258.1 を挙げています：Linux x86-64 と Solaris x86-64 の 10.2.0.1 から 10.2.0.4 では、COMP5 でプリコンパイルすると「PCB-S-0001: CMD-LINE: Option does not exist: comp5」になる、とのことです。この note はログインが必要で、読んでいません。
  - www.bnl.gov にある Getting Started 8.0.4（a55974）のミラーは別のホストにリダイレクトされ、たどっていません：Oracle のサイトではありません。
- **FORMAT=ANSI での 73 から 80 桁目、2026-12-22。** 触れているのは 8.0.5 だけです：「You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)」（Programmer's Guide 8.0.5、3-2）。8.1.5、9.2、10.2、11.2、12.2、19、23、26 のガイドは B 領域が 12 から 72 桁目であること（10.2、2-8；26、GUID-776F3ADD）だけを述べ、73 から 80 桁目には触れません。Cobaltite は 8.0.5 に従い、注意を出さずに無視します。
- **どれも述べていないこと：** どの項目が「potential host variables」か、NO が COMP-5 のホスト変数をどうするか、IRECLEN 桁より後のテキストがどうなるか。

<a id="openesql-odbc"></a>

## Micro Focus：ODBC を通した OpenESQL

2026-12-22 に [ODBC を通したデータベース](input.md#odbc-を通したデータベース) のために調べました。OpenESQL がデータベースを決める方法、CONNECT の書き方、ドライバーのエラーの SQLCODE と SQLSTATE、ホスト変数のバインドです。

- **`reference/micro-focus/visual-cobol-11.0-ja/` にあったもの：** CONNECT（HRDBRHESQL07）、SQL/COBOL データ型マッピング（HRDBRHESQL13）、SQLCA（HRDBRHESQL15）、SQLSTATE 値（HRDBRHESQL16）、SQLCODE 値（HRDBRHESQL17）、DB、DBMAN、TARGETDB、ALLOWNULLCHAR、AUTOFETCH（HRDBRHSQLO0G、0H、12、04、07）、WHERECURRENT（GUID-DC52546D）、DBMAN ユース ケース（GUID-0CF47CF6）、COBES0201 と COBES0208。
- **2026-12-22 に `visual-cobol-11.0-ja/` へ取得**（`https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/<page>` から）：ODBC（GUID-59EAB9A1）、ODBC ドライバーとデータ ソース名（GUID-48A46C68）、ODBC での OpenESQL の使用（GUID-B2350B0D）、OpenESQL のデータベース接続（GUID-CFEF4211）と JDBC のもの（GUID-0FF2CB36）、データベース ファイル ハンドラーの 2 ページ（GUID-40748F62、GUID-2B444A32）。後者の接続文字列は MFDBFH のもので、`EXEC SQL` のものではありません。
- **`tools/mf-manuals/rocket.js` でバンドル `visualcobolvs_ug_120` から `visual-cobol-12.0-en/` へ取得：** OpenESQL Preprocessor Options（lnp1742952472170）、DBMAN Use Case Scenarios（hib1742952472498）、Database Connections（nbj1742952474252）、ODBC の下のページ（ivi1742952477591、SQL Error Mapping rzl1742952189757 を含む）、COBOL Program Migration Support（xva1742952473999）、Database Management Systems（txg1742951277566）、および日付時刻、固定長文字列、カーソル、ストアド プロシージャ、データ型マッピング、既知の問題のページ。CONNECT（bcj1764777205979）、TARGETDB（qqt1742952490982）、データ型マッピング（uie1742952528511）はすでにありました。
- **バンドル `vcedmessages_rg_120` から `vcedmessages-12.0-en/` へ取得**（12.0 の OpenESQL Messages のページ npf1769159809345 が指すもの）：SQLSTATE Values（fne1742952527671）と SQLCODE Values（hqm1742952528237）。推測したバンドル名 10 個（`visualcobol_msgs_120` など）は 404 でした。名前は npf1769159809345 のリンクにありました。
- **`enterprisedevelopereclwin_ug_120` から `enterprise-developer-12.0-en/` へ取得：** HCOSS の DIALECT（tko1742951800123）と HCOPG の DIALECT（ogr1742952786371）、HCOSS（fic1742951274375）と HCOPG（yst1742952179873）の下のページ。
- **ドライバーのエラーの SQLCODE。** SQLSTATE のページは、`01` と `IM` 以外のすべてのクラスを -10000 としています。Server Express 5.1 WP2（rhesql16）、Visual COBOL 11.0（HRDBRHESQL16）、12.0 のメッセージ（fne1742952527671）です。SQLCODE のページは Visual COBOL 8.0 から「データベース提供の SQLCODE 値」と書きます（3.0 から 7.0 の HRDBRHESQL17 は値を挙げますがこの文はありません）。それでも ODBC のエラーに挙げる値は -10000 だけです。クラス `IM` の SQLCODE を挙げるページも、ODBC のネイティブ エラーが SQLCODE に入るとするページもありません。
- **Web**（2026-12-22）：「-10000」でメッセージのリファレンスを検索し、上の microfocus.com と docs.rocketsoftware.com のページ、および Rocket コミュニティのスレッドが見つかりました。スレッドはマニュアルではありません。
- **見つからなかったもの：** データベースを選ぶ指令やオプション。ダイアログのないときの `CONNECT WITH PROMPT` の動作。ODBC の診断情報の何が `SQLERRD(1)` と `SQLERRD(2)`（"SQL server error number"、"SQL server severity"：12.0 の iaf1742952518103、Server Express 5.1 WP2 の rhesql15）に入るか。`INIT` の失敗のときの SQLSTATE。`NOALLOWSERVERSELECT` で OpenESQL が認識する `SELECT`。Oracle、Db2、SQL Server 以外のデータベースでの OS 認証。
- **レビューで記した食い違いと欠け（2026-12-22）：** HRDBRHSQLO0G では `DB` が ODBC DSN ですが、GUID-CFEF4211 では `INIT` がデータ ソース名、`DB` がデータベースを指定します。11.0 の `WHERECURRENT` のページは HTML のコメントに「Windows 環境にのみ該当」とあり、表示されません。12.0 の hff1742952527287 にはありません。「Visual COBOL にはこのオプションがない」の根拠は、Visual COBOL 12.0 のオプションの一覧（iog1742952486558）に `DIALECT` がないことだけです。同じ日にこの 4 点を調べ直しました（下記）。

### 調べ直し：WITH NO PROMPT、INIT と DB、WHERECURRENT、DIALECT、文のプレフィックス

2026-12-22（T0131）に、不明な点を範囲を広げて（他のバージョン、他の言語、Web）調べるようにとのユーザーの依頼で調べました。

- **`WITH NO PROMPT`：どこにも説明がありません。`WITH PROMPT` はプラットフォームで違います。**
  - ローカルの `reference/micro-focus/`：Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0（`dbembe.htm`）と 5.1 WP2（`rhesql07.htm`）、Visual COBOL と Enterprise Developer 3.0 から 11.0 の英語と日本語（`HRDBRHESQL07`）、12.0（`bcj1764777205979`）の CONNECT のページ。どれも構文に `WITH [NO] PROMPT` があり、説明は `WITH PROMPT` だけです。日本語のページは同じ文の訳です。
  - Server Express 2.0 から 4.0 の `dbembe.htm`：「The WITH PROMPT option has no effect in a UNIX environment.」Server Express 5.1 WP2 ではこの注記がなくなりました。
  - `dbesql.htm` の Oracle OCI の下：Net Express 5.0、5.0 WS3、5.1 WP1、6.0 と Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2（日本語の `classic/dbesql.htm` も）、5.0、5.1 WP2 に「WITH PROMPT parameter on CONNECT statement (not available on UNIX)」。Net Express 4.0 は括弧のない「WITH PROMPT parameter on CONNECT statement」です（レビューで訂正、2026-12-22）。Net Express 3.0 と 3.1 にはこの一覧がありません。
  - ローカルに `NOPROMPT`、`SQL_DRIVER_`、`SQLDriverConnect` を含むページはありません。
  - docs.rocketsoftware.com の検索 API（`https://docs-be.rocketsoftware.com/api/search?q=<words>&page=<n>`、2026-12-22 に見つけました。`/api/bundle` と `/api/bundles` は 404）：「CONNECT WITH NO PROMPT OpenESQL」「SQLDriverConnect」「NOPROMPT ODBC connection OpenESQL」で見つかったのは上の CONNECT のページと OpenESQL Assistant のページだけです。
  - bundle `netexpress_ug_51wrappack1_html` に `rhesql07.htm` はありません（404）。
  - Web（英語、日本語）：Microsoft の SQLDriverConnect のリファレンス、Db2 CLI、MariaDB Connector/ODBC が説明するのは ODBC の `SQL_DRIVER_NOPROMPT` で、OpenESQL ではありません。Rocket コミュニティのスレッド（2012、「sql error 19703 in connect command ...」）はサンプルで `CONNECT TO :svr USER :usr-pass WITH NO PROMPT` を使いますが、説明はありません。microfocus.com の `server-express/sx11/books/dbembe.htm` は 404、Visual COBOL 4.0 のページは opentext.com の 404 にリダイレクトされます。
  - Wayback Machine（`archive.org/wayback/available`、CDX）は 2026-12-22 に「Temporarily Offline」でした。
  - レビューで（2026-12-22）、`WITH PROMPT` のない書き方がプロンプトを出すかを調べ直しましたが答えはなく、文書では Cobaltite の決定として書きました：
    - `reference/micro-focus/` で `NO PROMPT`、`NOPROMPT`、「prompt(ed) for the connection, login, password or user」を grep：見つかったのは cbl2xml の `-noprompt`（Server Express 4.0 SP2 の `dixmls.htm`）と SQL ユーティリティーの終了確認（Server Express 5.0 の `rhsqup0h.htm`）だけです。
    - Net Express 3.0 と 3.1 の `dbesql.htm`、サンプル connect.app：「Four tests which perform connects and disconnects using a variety of syntax options are run. The fifth test displays an SQL Data Sources dialog.」どのテストがどの構文を使うかは書かれておらず、サンプルのソースは `reference/` にありません。
    - Visual COBOL 11.0 の日本語の HRDBRHESQL07 は `WITH PROMPT` の 1 文を訳しているだけで、それ以上はありません。
    - 検索 API：「WITH PROMPT CONNECT」で見つかったのは Server Express 5.1 WP2 の rhesql07 と Enterprise Developer 10.0 の CONNECT（cne1764778501751）だけ。「SQL_DRIVER_COMPLETE」「ODBC driver prompt connection dialog」「prompt connection details」は Rocket のほかの製品（Vertica、Cypress、SB/XA）のページでした。
    - Web 検索 `"WITH NO PROMPT" "EXEC SQL CONNECT" OpenESQL`：Visual COBOL 4.0 と Server Express 1.1、2.0 の CONNECT のページ、OpenESQL Assistant のページ HCOMDBSASSS022（現在のデータ ソースから「a CONNECT statement」を生成するとあるだけで、どの句かは書かれていません。`reference/` に Enterprise Developer 2.3 の日本語版があります）。microfocus.com の `visual-cobol/vc60/EclWin/HCOMDBSASSS022.html` は 301。
- **INIT と DB：オプションのページで解決。**
  - Net Express 3.0 の `dbesql.htm`（supportline nx30books の Wayback のコピー）、7.4 Database Connections：「the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option.」
  - `DB` が「The name of the data source to connect to」：Net Express 3.0、3.1、4.0 と Server Express 2.0 から 4.0 SP2 の `dbesql.htm`、Server Express 5.1 WP2 の `rhsqlo0g.htm`、Enterprise Developer 2.2 と 2.3 の日本語版の `HRDBRHSQLO0G`。「An ODBC DSN」：VC 11.0 の HRDBRHSQLO0G、12.0 の njx1742952484881。
  - `INIT` は名前を与えません：`INIT[={[PROT|P]}]`（12.0 の ibk1742952485065、8.0 の HRDBRHSQLO0P）。Db2 プリプロセッサーの `INIT`（pev1742952501134）とその `DB`（「the name of the database」、vlq1742952498715）は別のオプションです。
  - ibk1742952485065（11.0 も、3.0 から 11.0 の英語と日本語の HRDBRHSQLO0P も）の Comments が挙げる `INIT=S` と `INIT=X` は、この Db2 の `INIT` の値です：`INIT[={[PROT|P] | S | X}]`、共有モードと排他モード（11.0 と 12.0 の pev1742952501134、3.0、10.0、11.0 の日本語の HRDBRHDB2O10）。OpenESQL の構文にはどのバージョンにもありません：`INIT[={[PROT|P]}]`（ibk1742952485065、HRDBRHSQLO0P）、`[NO]INIT`（Server Express 4.0 SP2 の `dbesql.htm`、5.1 WP2 の `rhsqlo0p.htm`）。
  - 検索 API で「INIT - to identify the data source name」が見つかるのは概要のページ Database Connections だけです：Enterprise Developer 8.0（GUID-CFEF4211）、Visual COBOL 9.0（bxw1743705254836）、Enterprise Developer 10.0（qek1743377705641）と 12.0（nbj1742952474252）。
- **WHERECURRENT の「Windows のみ」：古い注記で、取り下げられています。**
  - `reference/micro-focus/` の GUID-DC52546D：注記は Visual COBOL 4.0 と Enterprise Developer 4.0（日本語）で表示されます。5.0、6.0、7.0、8.0、10.0、11.0 の日本語のページでは `<!-- -->` の中、9.0 の日本語のページと 5.0 から 8.0 の英語のページにはありません。検索 API では Enterprise Developer 8.0、Visual COBOL 9.0、Enterprise Developer 10.0 と 12.0 にあり、どれも注記はありません。
  - `visualcoboleclux_ug_120` と `enterprisedevelopereclux_ug_120`（Linux/UNIX の Eclipse 版 Visual COBOL と Enterprise Developer 12.0）の目次に `WHERECURRENT`（hff1742952527287）があります。`tools/mf-manuals/rocket.js` で `reference/micro-focus/visual-cobol-12.0-eclux-en/` に、そのマニュアルの CONNECT、DB、INIT、Database Connections とともに取得しました。
  - Linux/UNIX 版のマニュアルとして試した bundle 名：`visualcoboleclipseunix_ug_{90,100,110,120}`、`visualcobolunix_ug_120`、`enterprisedevelopereclunix_ug_120`、`visualcoboleclipselinux_ug_120`、`enterpriseserverunix_ug_120` は 404。`visualcoboleclux_ug_120` と `enterprisedevelopereclux_ug_120` は 200。検索 API には `visualcoboleclipseux_ug_90`、`_100`、`entdeveclipseux_ug_100` も出ます。
- **DIALECT：Enterprise Developer だけ。**
  - SQL コンパイラ指令オプションの一覧 iog1742952486558 は Visual COBOL と Enterprise Developer の 11.0、12.0 で同じページで、どちらにも `DIALECT` はありません。
  - Enterprise Developer 12.0 は `DIALECT` を「SQL Compiler Directive Options - HCOSS」（rtw1742951807493）と「- HCOPG」（aod1742952786018）の下に置きます。Visual COBOL 12.0 の Visual Studio 版（`visualcobolvs_ug_120`）と Linux/UNIX の Eclipse 版（`visualcoboleclux_ug_120`）の目次にはどちらもありません。Enterprise Developer 12.0 の Linux/UNIX 版には `DIALECT`（tko1742951800123）があります。
  - rme1742952214503（Enterprise Developer 12.0、Developer: My Application Uses DB2）：「Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server.」`enterprise-developer-12.0-en/` に取得しました。
  - Enterprise Developer 2.2 Update 1、2.2 Update 2、2.3（日本語、GUID-CC2FB14F）の既定値は `DIALECT=MAINFRAME`、12.0 は `DIALECT=NONE` です。
- **文のプレフィックス。**
  - omn1742951800388（HCOSS）：`[NOPLAN]`、`[MAINFRAME]`、`[NODIALECT]`。pul1742952785439（HCOPG）：`[MAINFRAME]`、`[NODIALECT]`。
  - yke1742951800539、Application Progression from DB2 to SQL Server、ステージ 4、`DIALECT` は `NONE`：「Remove all [MAINFRAME] and [NODIALECT] statement prefixes specified for previous stages. These prefixes cause compilation errors when DIALECT is set to NONE. However, you can specify the [NOPLAN] prefix on statements of your choice.」
  - Visual COBOL に `NOPLAN` を含むページはありません（ローカルの grep、検索 API「NOPLAN statement prefix」で見つかるのは Enterprise Developer 7.0、10.0、12.0 だけ）。
  - omn1742951800388 と pul1742952785439 の Dependencies：「Statement prefixes must be used in conjunction with the DIALECT compiler directive option.」omn1742951800388 の `[NOPLAN]`：「not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time」。その Example 1 はバインド スクリプトと `ACCESS` のストアド プロシージャも挙げます。こうした文の結果がプレフィックスのない文とどう違うかを書いたページは見つかりませんでした（レビューで調査、2026-12-22：上のページ、tko1742951800123、yke1742951800539）。
  - HCOPG の `DIALECT` のページは `NONE` にプレフィックスを挙げず（ogr1742952786371）、qqt1742952490982 は「When using HCOPG, the TARGETDB directive is mandatory as well as DIALECT=MAINFRAME」とします。`TARGETDB` が PostgreSQL のときの `NONE` に 2 つの `DIALECT` のページのどちらが当てはまるかを書いたページはありません。

<a id="cics-ims-implementations"></a>
## CICS と IMS：実装とトランスレーターのオプション

**2026-12-22 に調べましたが、見つかりませんでした**（台帳 T0071）。ED の EXECDLI オプション、ED の DFHEIBLK のレイアウト、BMS の文字セット指令、`SYSEIB` と `NOLENGTH` に当たる ED のオプション、TXSeries での EIB のエンコーディングを示すマニュアルはありません。結論は [precompilers.md](precompilers.md#サブシステム方言ではなく製品が決める) にあります。

- Enterprise Developer 11.0 日本語版：
  - `CICSECM` のオプション `EXECDLI` には専用のページがなく、HRCORHCPRE01 に名前があるだけです；
  - ED の DFHEIBLK コピーブックのレイアウトを示すページはありません；
  - 文字セットを決める BMS の指令はありません（HRCORHBMSD01 の一覧にありません）；
  - `SYSEIB` や `NOLENGTH` に当たる `CICSECM` のオプションはありません（HRCORHCPRE01 にありません）。
- TXSeries for Multiplatforms 8.2（c_data_cnvrsn）と 10.1（データ変換の概要；EBCDIC と ASCII の間の変換）：IBM Docs は目次しか返さず、EIB のエンコーディングやバイト順については何もありません。
- Web 検索：
  - `Enterprise Server MF_CHARSET EBCDIC CICS region CHARSET directive programs must match`：ED 2.3、3.0、7.0 に同じ文があるだけで、CICS に特有のことはありません；
  - `Enterprise Developer CICS EBCDIC program DFHAID BMS mapset compile EBCDIC`：GUID-426871B3 と CICS のデータ変換についての IBM のページが見つかりましたが、ED での DFHAID の値はありません。
- IBM IMS のマニュアル：`reference/` にはありません。PCB のバイト順はその COMP の宣言によるもので、別には引用していません。

<a id="mq-opentp1-implementations"></a>
## IBM MQ と OpenTP1：実装とデータ

**2026-12-21 と 2026-12-22 に調べましたが、見つかりませんでした**（台帳 T0072）。COBOL プログラムから MQ を呼ぶ方法や MQ の指令を述べる Micro Focus のページはなく、エンコーディングについての IBM MQ のページ q091390_ にも、Linux と AIX の Micro Focus COBOL の MQENC_NATIVE はありません。結論は [precompilers.md](precompilers.md#サブシステム方言ではなく製品が決める) にあります。

- `reference/`（全ベンダー）を OpenTP1、MQSeries、WebSphere MQ、MQGET、MQCONN で grep。見つかったのは次だけです：
  - Server Express 4.0 SP2 の `thesmc13.htm`（ESMAC のトレースについての注）；
  - Object COBOL 4.1 の `prwrit.htm`（「MQSeries Three Tier」のための SERIAL と thread_safe）；
  - ED と Visual COBOL 日本語版の目次（ES の MQ リスナー、MQ-IMS ブリッジ）。
- curl での ibm.com/docs：「IBM notice: The page you requested cannot be displayed」のページ（ボットの遮断）。ページは Web フェッチで読んだため、`reference/` には保存していません。
- microfocus.com/documentation（ED 5.0 の ES for .NET の MQI ページ GUID-18144D1A-374C-4262-B077-9A03BDEC62D0 と ACUCOBOL のページ）：403。dl.microfocus.com は 403 にリダイレクトされます。ACUCOBOL のページは Wayback Machine（id_、2024）で読みました。
- IBM MQ 9.4 の「Preparing COBOL programs in Linux」はトピックの URL では目次しか返さないため、9.2 のページ q028500_ を使いました。
- Linux と AIX の Micro Focus COBOL の MQENC_NATIVE：q091390_ にはありません。未解決です。
- CSQUCVX と crtmqcvx が COBOL を受け付けるか：文書にあるのは C だけです（検索結果から。ページは開いていません）。
- ISO/IEC 1989:2014 のサンプル：通信機能についての記述はありません（サンプルにすぎません）。
- ダウンロード：なし。`reference/hitachi/3000-3-d55-a0.pdf` は T0066 が保存し、T0106 が登録します。

<a id="nist-suite-and-copybooks-licence"></a>
## ライセンス：NIST COBOL 85 テストスイートと組み込みのコピーブック

2026-12-22 に調べました（台帳 T0111）。資料が何を述べているかの記録であり、法的助言ではありません。

**NIST COBOL 85 テストスイート（CCVS85、`newcob.val`）は米国政府の著作物ではなく、そのライセンスは見つかりませんでした。** NIST は作者を英国の National Computing Centre としており、プログラム自体が「COPY - NOT FOR DISTRIBUTION」と印字し、配布しているどこも条件を示していません。したがってリポジトリにはスイートのプログラムを一つも置きません。テストは GnuCOBOL や GCC と同じく、テスト時にスイートから `NC215A.CBL` と `SQ101M.CBL` を読みます（`crates/cobaltite-cobol/tests/golden.rs` の `nist_programs_match_java`）。`crates/cobaltite-cobol/tests/licence.rs` がテストデータに含まれていないことを確認します。

- NIST、「COBOL Test Suites」、`http://www.itl.nist.gov/div897/ctg/cobol_form.htm`（Wayback の保存、1997-06-16 から 2023-05-31）：「The COBOL85 test suite is a product of the National Computing Centre, UK.」ページにはライセンスも著作権表示もありません。1997 年はダウンロードの前に氏名、電子メールアドレス、所属を求めていました。1999 年から 2023 年までは `newcob.val.Z`（4417 KB、5/27/99）に直接リンクしていました。2026-12-22 にはこのページも `suites/newcob.val.Z` も `https://www.nist.gov/itl` にリダイレクトされます。
- 17 U.S.C. 101 と 105（law.cornell.edu）：「Copyright protection under this title is not available for any work of the United States Government」。その著作物とは「prepared by an officer or employee of the United States Government as part of that person's official duties」のものです。National Computing Centre はそのどちらでもありません。
- NIST、「Copyright, Fair Use, and Licensing Statements for SRD, Data, Software, and Technical Series Publications」（2026-11-05 更新）：「The software developed by NIST employees is not subject to copyright protection within the United States」、「Some works published by NIST may have been written by third parties and may be subject to copyright protection.」
- NTIS の記録 PB89151310、「COBOL 85 Compiler Validation System (CCVS 85) User Guide (Version 2.0)」、1986：団体著者はマンチェスターの National Computing Centre Ltd. と Falls Church の Office of Software Development and Information Technology（GSA）です。スイート自体はテープ PB89-151260 として販売されていました。記録に条件はありません。
- GnuCOBOL がミラーしているスイート（`https://gnucobol.sourceforge.io/files/newcob.val.tar.gz`、2016-04-22 の `newcob.val`、先頭行「CCVS85 VERSION 4.0 01 OCT 1992」）：
  - プログラムの見出し行は「CCVS85 4.2 COPY - NOT FOR DISTRIBUTION」（`CCVS-H-2A` の三つの FILLER）、「FOR OFFICIAL USE ONLY」、「COPYRIGHT 1985」（一部は「COPYRIGHT 1985,1986」）です。`NC215A.CBL`（146 行目から 171 行目）と `SQ101M.CBL`（357 行目から 380 行目）にも同じ行があります。
  - 通信とデバッグのモジュールのプログラムは「CCVS74 NCC COPY, NOT FOR DISTRIBUTION.」と書いています。
  - 著作権者を示す行も、ライセンスを与える行もありません。
- GnuCOBOL 3.2 はスイートを同梱していません。`tests/cobol85/README` と `Makefile.am` は `URL_NEWCOB_Z = https://www.itl.nist.gov/div897/ctg/suites/newcob.val.Z` または `URL_NEWCOB_TAR_GZ = https://gnucobol.sourceforge.io/files/newcob.val.tar.gz` からダウンロードします。Debian のソースパッケージ `gnucobol3` 3.2-4（sources.debian.org）の `tests/cobol85` にも `newcob.val` はありません。
- GCC のメーリングリスト：
  - Tim Josling、2003-05-06、gcc リスト：「While they have given permission to use the suite freely, it is not public domain, nor copyright FSF.」Geoff Keating の返答：「It would depend on the exact license.」
  - James K. Lowden、2025-02-04、gcc-patches、「Re: The COBOL front end, in 8 notes + toplevel patch」：「The code has neither license nor copyright notice.」また CCVS のユーザーガイドには「Copyright 1993 The National Computing Centre Limited All rights reserved」とあり、「CCVS funding came from the US government」とも述べています。
  - Richard Biener（2025-04-07 に Simon Sobisch が引用）：テストハーネス「plus a contrib/download_cobol_nist script that downloads the NIST file」。つまりツリーに写しを置くのではなく、テスト時にダウンロードします。
- Koopa（`../koopa`、2009 年の BSD ライセンス）。`README.md`：「a COBOL85 test suite by the National Computing Centre, UK ... The licensing is unclear, but the code is offered publicly at the above site.」`testsuite/cobol85/README.txt`：「I am unsure of the license, but it seems to be in the public domain.」Cobaltite の NIST テストはテスト時にこのフォルダからスイートを読みます。
- NIST VPL の 1997-10-17 の通知（`vpl/newvplnotice.htm`、Wayback）：「All ITL developed conformance testing material is available without charge. Anyone may freely use this material to conduct their own testing.」これは ITL 自身が開発した資料についてであり、NIST が NCC の製品としている CCVS85 には及びません。
- 現在の権利者は不明です。National Computing Centre の商業部門は 1999 年に NCC Group になりました。残りは管理手続に入り、新しい会社が The National Computing Centre Limited（Companies House 04225835）と改名してその資産を取得しました。CCVS85 の著作権が誰にあるかを述べる資料はありません。

見つからなかったもの：

- NIST、NTIS、National Computing Centre またはその後継者によるライセンス、許諾、パブリックドメインの表明。CCVS85 のユーザーガイド自体（NTIS PB89151310）はオンラインで入手できず、Web 検索でも見つかりませんでした。
- Wayback 上の `cobol_form.htm` の周辺ページ（`vpl/intro.htm`、`vpl/language.htm`、`vpl/vplnotic.htm`）は COBOL スイートの条件に触れていません。`language.htm` は写しが「can be downloaded」と言うだけです。

**組み込みのコピーブック 43 個のうち、6 個は Cobaltite 自身の文章、1 個は Apache License 2.0、36 個はベンダーが印刷した宣言を写したものです。この 36 個のライセンスは見つかりませんでした。** 各ファイルの先頭に出典が書いてあります（`crates/cobaltite-copybooks/builtin`）。

- 事実から書いた自身の文章。マニュアルにあるのは名前で、順序と値は他のページから導きました：
  - `cics/DFHAID.cpy` と `cics/DFHBMSCA.cpy`：名前は CICS TS、値は 3270 Data Stream Programmer's Reference から。
  - `le/CEEIGZCT.cpy` と `le/IGZIGZCT.cpy`：条件トークンを Language Environment Run-Time Messages（SA22-7566）の番号と Programming Guide（SA22-7561）の形式から計算。
  - `mfunit/mfunit.cpy` と `mfunit/mfunit_prototypes.cpy`：先頭に挙げた Visual COBOL 11.0 のページをもとに作成。
  - この 6 個をプロジェクトのライセンス（BSD-3-Clause）で公開する妨げは見つかりませんでした。ただし名前は IBM の一覧（CICS、Language Environment）と Micro Focus のページから取っており、導いたのは値と順序だけです。したがってその位置付けは、下の写した宣言と同じ未解決の法律問題に含まれます。
- Apache License 2.0：`mq/CMQV.cpy`、`mq-mqi-nodejs` の値（`lib/mqidefs_*.js`、「Copyright (c) IBM Corporation 1993,2026」）。
  - 条件は満たしています：ライセンスの写し（`builtin/mq/LICENSE-APACHE`）、著作権行、「Changed: turned into COBOL, and without the constants for PCF」という変更の表示。
  - そのリポジトリに `NOTICE` ファイルはないので（GitHub API、2026-12-22）、第 4(d) 項は当てはまりません。
  - このファイルがあるため、crate の `license` フィールドは `BSD-3-Clause AND Apache-2.0` です（`crates/cobaltite-copybooks/tests/licence.rs` が確認します）。
- ベンダーが印刷した宣言の写し（「As in …」、「Written after figure …」）：
  - `oracle/`（5 個）：Pro\*COBOL Developer's Guide の図 8-2 と 8-3。その前付け（Programmer's Guide 23）：「Except as expressly permitted in your license agreement or allowed by law, you may not use, copy, reproduce, translate, broadcast, modify, license, transmit, distribute, exhibit, perform, publish, or display any part, in any form, or by any means.」
  - `db2/`（2 個）：Db2 for z/OS SQL Reference の「The included SQLCA」と「The included SQLDA」。
  - `hirdb/`（5 個）：HiRDB Version 10 UAP Development Guide の付録 A.2、B.2、E.2。
  - `openesql/SQLCA.cpy`：Visual COBOL 11.0 のページ HRDBRHESQL15。
  - `dialog-character/`（2 個）：Net Express 3.0 の Dialog System マニュアルの 10.1.1.4 節。
  - `dialog/DS-CNTRL.MF`：Micro Focus 自身の `ds-cntrl.mf`（Dialog System 2）のデータ項目。ある学生が COBOL のニュースグループに投稿した展開済みリスト（`reference/README.md`、`ds-cntrl-listing.html`）から取ったものです。名前、PICTURE、値、順序はそのリストと同じで、注記行は Cobaltite のものです。
  - `mq/`（14 個、`CMQV.cpy` 以外）：IBM MQ Application Programming Reference にある MQDLH、MQGMO、MQMD、MQOD、MQPMO、MQTM、MQTMC2 の COBOL 宣言。
  - `xopen/`（6 個）：X/Open XATMI と TX の仕様の TPINTRO と TXINTRO。
  - 条件を読んだマニュアルのどれも、その宣言を複製・再配布する権利を与えていません（下記）。相互運用のためにプログラムが合わせなければならないレコード配置が保護されうるかは法律問題で、マニュアルは答えておらず、この調査でも答えられません。

見つからなかったもの：

- Oracle、IBM、Hitachi、Micro Focus（Rocket Software）、The Open Group が印刷した宣言についてのライセンスや許諾。読んだ条件：
  - Oracle：Pro\*COBOL Programmer's Guide 23 の前付け（上に引用）と Pro\*COBOL Supplement 1.8（A42524-1）の前付け：「provided under a license agreement containing restrictions on use and disclosure and is also protected by copyright law」。
  - IBM：CICS TS 5.3 Application Programming Reference SC34-7402-00 には「© Copyright IBM Corporation 1989, 2015. US Government Users Restricted Rights - Use, duplication or disclosure restricted by GSA ADP Schedule Contract with IBM Corp.」とあり、複製の許諾はありません。
  - Micro Focus：`reference/micro-focus/net-express-3.0` の Net Express 3.0 のページ：「Copyright © 1998 Micro Focus Limited. All rights reserved.」
  - 条件を読んでいないもの：HiRDB UAP Development Guide と X/Open の仕様。どちらも `reference/` にありません。

<a id="ibm-mq-calls"></a>

## IBM MQ：MQI 呼び出しのページ

グラフ出力が認識する 14 の MQI 呼び出しと MQBACK、MQCMIT、MQINQ、MQSET のパラメーター、および MQOD のレイアウトを IBM MQ 9.4.x から読んだ（台帳 T0137、2026-12-22）。T0114 のための最初の調査では MQCLOSE と MQBUFMH しか見つからなかった。MQCTL、MQDLTMH、MQDLTMP、MQINQMP、MQSETMP、MQSTAT、MQSUBRQ の 7 つの呼び出しはその後に読んだ（台帳 T0149、2026-12-22）。

- **ibm.com/docs、2026-12-22：** ページのダウンロードには HTTP 403（"IBM notice" のページ）が返る。T0072 と同じである。そのページ自体はそこに保存していない。
- **Wayback Machine、2026-12-22：** `www.ibm.com/docs/en/ibm-mq/9.x` の索引には MQI 呼び出しのページが少ない。
  - 読んだもの："MQCLOSE - Close object"（9.1、q101740_）と "MQBUFMH - Convert buffer into message handle"（9.3、q101710_）。それぞれ COBOL での呼び出し形式と、各パラメーターの型と方向がある。アーカイブが返したままの形で `reference/ibm-mq/`（`mq-9.1-q101740_-mqclose.html`、`mq-9.3-q101710_-mqbufmh.html`）に保存した。
  - 試したトピック名ではアーカイブにない：MQBACK、MQBEGIN、MQCB、MQCMIT、MQCONN、MQCONNX、MQCRTMH、MQCTL、MQDISC、MQDLTMH、MQDLTMP。MQGET、MQINQ、MQOPEN、MQPUT、MQPUT1、MQSET、MQSTAT、MQSUB、MQSUBRQ は調べられなかった。
  - 旧 Knowledge Center の URL（`support/knowledgecenter/SSFKSJ_9.1.0/com.ibm.mq.ref.dev.doc/`）はアーカイブに 4 ページあるが、どれも呼び出しではない。
- **呼び出しの名前：** q101740_ は MQOPEN、MQSUB、MQCONN、MQCONNX、MQDISC、MQGET、MQCB の呼び出しに触れる。q101710_ は MQCRTMH、MQMHBUF、MQBEGIN に触れる。q097780_（MQMDE、9.3、T0072 で読んだ）は MQPUT、MQPUT1、MQGET に触れる。
- **WebFetch による IBM MQ 9.4.x、2026-12-22（台帳 T0137）：** 2026-12-22 のユーザーの承認により WebFetch でページを読んだ。curl には今も 403 が返り、Wayback Machine には 9.4.x の写しがない（CDX は 9.4 に "Temporarily Offline" と答え、呼び出しのページは 1 つも返さなかった）。ページ ID は "Function calls"（q101640_）と "Data types used in the MQI"（q093560_）の子リンクから取った。各ページの抜粋（呼び出し、各パラメーターの型の行、COBOL 宣言）を、ページそのものではなく、`reference/ibm-mq/mq-9.4-<page>-<name>.md` に置いた。MQGET と MQINQ の CALL 文は WebFetch が要約しか返さなかったが、パラメーターの順序と方向は明記されていた。
- **各呼び出しのパラメーター、IBM MQ 9.4.x**（各呼び出しのページの "Type: ... - input"、"output"、"input/output"。CompCode と Reason は常に最後）：

| 呼び出し | ページ | パラメーターの順序と方向 |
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

- **MQOD、IBM MQ 9.4.x q098100_（COBOL 宣言）と q098105_（フィールドの詳細）：** StrucId PIC X(4)、Version と ObjectType PIC S9(9) BINARY、続いて MQOD-OBJECTNAME PIC X(48)、ObjectQMgrName X(48)、DynamicQName X(48)、AlternateUserId X(12)。その後に RecsPresent、KnownDestCount、UnknownDestCount、InvalidDestCount、ObjectRecOffset、ResponseRecOffset PIC S9(9) BINARY、ObjectRecPtr と ResponseRecPtr POINTER、AlternateSecurityId X(40)、ResolvedQName X(48)、ResolvedQMgrName X(48)、3 つの MQCHARV のグループ（ObjectString、SelectionString、ResObjectString）と ResolvedType PIC S9(9) BINARY が続く。これらのフィールドが構造のどのバージョンのものかは、抜粋には書かれていない。
  - ObjectName："This is the local name of the object as defined on the queue manager identified by ObjectQMgrName"。"an input/output field for the MQOPEN call when ObjectName is the name of a model queue"、"an input-only field in all other cases"。長さは MQ_Q_NAME_LENGTH。
  - ページにはバイトオフセットの記載がない。宣言から求めると、ObjectName は 12-59 バイト目（オフセット 12、長さ 48）、バージョン 1 のフィールドは 168 で終わり、ObjectRecPtr 以降のオフセットは POINTER の大きさによる。
- **残り 7 つの呼び出し、IBM MQ 9.4.x（台帳 T0149、2026-12-22）：** 呼び出しのページにある COBOL 宣言。
  - ハンドルと件数は PIC S9(9) BINARY、Hmsg は PIC S9(18) BINARY（MQDLTMP、MQINQMP、MQSETMP。MQDLTMH のページには HMSG の宣言がない）、Value は PIC X(n)。
  - オプション構造体は COPY で取り込む：CMQCTLOV（MQCTL）、CMQDMHOL（MQDLTMH、初期値のない L ファイル）、CMQDMPOV、CMQCHRVV（Name）、CMQIMPOV、CMQPDV、CMQSMPOV、CMQSTSV、CMQSROV。
  - MQSUBRQ：有効な Action は MQSR_ACTION_PUBLICATION だけ。MQSTAT：再接続の状態タイプはクライアント接続でのみ有効。MQSETMP：IBM COBOL for z/OS では MQTYPE_FLOAT32 と MQTYPE_FLOAT64 をサポートしない。MQCTL：z/OS の CICS と非スレッドのライブラリーでは MQOP_START をサポートしない。
- **読んでいないもの：** MQCB_FUNCTION（q101730_）。T0114 はこれを認識しない。7 つの呼び出しのオプション構造体（MQCTLO、MQDMHO、MQDMPO、MQIMPO、MQPD、MQSMPO、MQSRO、MQSTS、MQCHARV。q093560_ に並ぶ）。構造体 MQMD、MQPMO、MQGMO、MQCNO、MQCSP、MQSD は [IBM MQ：構造体と Encoding フィールド](#ibm-mq-structures) を参照。

<a id="ibm-mq-structures"></a>

## IBM MQ：構造体と Encoding フィールド

IBM MQ 9.4.x のページで MQMD、MQPMO、MQGMO の COBOL レイアウトは完全である。MQCNO はバージョン 5 まで、MQCSP は Reserved2 までしか完全でなく、MQSD には使える COBOL 宣言がない。MQENC_NATIVE は Windows の Micro Focus COBOL に専用の値 17（2 進整数は NORMAL、最上位バイトが先）を持ち、Windows そのものは 546（REVERSED）である。Linux の Micro Focus COBOL の値を示すページはない。

- **読み方（台帳 T0149、2026-12-22）：** `https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/<page>.html` を WebFetch で読んだ。ページ ID は "Data types used in the MQI"（q093560_）の子リンクから。curl は依然 403。抜粋は `reference/ibm-mq/mq-9.4-<page>-<name>.md`。
- **オフセットは導出したもので、記載ではない：** バイトオフセットや構造体の長さを示すページはない。下のオフセットは宣言順に COBOL 項目の大きさを足したもの：X(n) は n バイト、S9(9) BINARY は 4、S9(18) BINARY は 8、POINTER は p（4 または 8）。宣言に SYNCHRONIZED がないので遊びバイトは入れない。q023750_ は "Align your IBM MQ structures on word boundaries before passing them to the MQI calls." と求めるだけである。
- **初期値：** 各構造体ページの表から。"¬" は空白 1 文字、"Null string or blanks" は C 以外では空白。接尾辞 V の COPY ファイルは初期値を持ち、L は持たない（q023730_）。MQMD（q097390_）、MQPMO（q098650_）、MQCNO（q095410_）、MQCSP（q095610_）のページは、COPY ファイルは現行バージョンを含むが Version はバージョン 1 に設定されていると述べる。MQGMO と MQSD のページにはこの記述がない。

| 構造体 | ページ | 現行バージョン | COPY ファイルの Version | 各バージョンで追加されるフィールド | 各バージョンの終わり（導出） |
| --- | --- | --- | --- | --- | --- |
| MQMD | q097390_ | 2 | 1 | 1: StrucId～ApplOriginData（24 フィールド）; 2: GroupId, MsgSeqNumber, Offset, MsgFlags, OriginalLength | 1: 324; 2: 364 |
| MQPMO | q098650_ | 3 | 1 | 1: StrucId～ResolvedQMgrName; 2: RecsPresent～ResponseRecPtr; 3: OriginalMsgHandle, NewMsgHandle, Action, PubLevel | 1: 128; 2: 144+2p; 3: 168+2p |
| MQGMO | q096710_, q096715_ | 4 | 1 | 1: StrucId～ResolvedQName; 2: MatchOptions, GroupStatus, SegmentStatus, Segmentation, Reserved1; 3: MsgToken, ReturnedLength; 4: Reserved2, MsgHandle | 1: 72; 2: 80; 3: 100; 4: 112 |
| MQCNO | q095410_ | 8 | 1 | 1: StrucId, Version, Options; 2: ClientConnOffset, ClientConnPtr; 3: ConnTag; 4: SSLConfigPtr, SSLConfigOffset; 5: ConnectionId, SecurityParmsOffset, SecurityParmsPtr; 6: Reserved, CCDTUrlLength, CCDTUrlPtr, CCDTUrlOffset; 7: ApplName, Reserved2; 8: BalanceParmsOffset, BalanceParmsPtr | 1: 12; 2: 16+p; 3: 144+p; 4: 148+2p; 5: 176+3p; 6～8：なし |
| MQCSP | q095610_, q095615_ | 3 | 1（q095615_ では 3） | 1: StrucId～CSPPasswordLength; 2: Reserved3, InitialKeyPtr, InitialKeyOffset, InitialKeyLength; 3: Reserved4, TokenPtr, TokenOffset, TokenLength | なし。Reserved2 は 24+p から |
| MQSD | q100010_ | 1 | 1 | バージョン 1 のみ | なし |

| MQMD フィールド | PIC | オフセット | 初期値 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQMD_STRUC_ID |
| Version | S9(9) BINARY | 4 | MQMD_VERSION_1 (1) |
| Report | S9(9) BINARY | 8 | MQRO_NONE (0) |
| MsgType | S9(9) BINARY | 12 | MQMT_DATAGRAM (8) |
| Expiry | S9(9) BINARY | 16 | MQEI_UNLIMITED (-1) |
| Feedback | S9(9) BINARY | 20 | MQFB_NONE (0) |
| Encoding | S9(9) BINARY | 24 | MQENC_NATIVE（"Depends on environment"） |
| CodedCharSetId | S9(9) BINARY | 28 | MQCCSI_Q_MGR (0) |
| Format | X(8) | 32 | MQFMT_NONE（空白） |
| Priority | S9(9) BINARY | 40 | MQPRI_PRIORITY_AS_Q_DEF (-1) |
| Persistence | S9(9) BINARY | 44 | MQPER_PERSISTENCE_AS_Q_DEF (2) |
| MsgId | X(24) | 48 | MQMI_NONE（ヌル） |
| CorrelId | X(24) | 72 | MQCI_NONE（ヌル） |
| BackoutCount | S9(9) BINARY | 96 | 0 |
| ReplyToQ | X(48) | 100 | 空白 |
| ReplyToQMgr | X(48) | 148 | 空白 |
| UserIdentifier | X(12) | 196 | 空白 |
| AccountingToken | X(32) | 208 | MQACT_NONE（ヌル） |
| ApplIdentityData | X(32) | 240 | 空白 |
| PutApplType | S9(9) BINARY | 272 | MQAT_NO_CONTEXT (0) |
| PutApplName | X(28) | 276 | 空白 |
| PutDate | X(8) | 304 | 空白 |
| PutTime | X(8) | 312 | 空白 |
| ApplOriginData | X(4) | 320 | 空白 |
| GroupId | X(24) | 324 | MQGI_NONE（ヌル） |
| MsgSeqNumber | S9(9) BINARY | 348 | 1 |
| Offset | S9(9) BINARY | 352 | 0 |
| MsgFlags | S9(9) BINARY | 356 | MQMF_NONE (0) |
| OriginalLength | S9(9) BINARY | 360 | MQOL_UNDEFINED (-1) |

| MQPMO フィールド | PIC | オフセット | 初期値 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQPMO_STRUC_ID ('PMO¬') |
| Version | S9(9) BINARY | 4 | MQPMO_VERSION_1 (1) |
| Options | S9(9) BINARY | 8 | MQPMO_NONE (0) |
| Timeout | S9(9) BINARY | 12 | -1 |
| Context | S9(9) BINARY | 16 | 0 |
| KnownDestCount | S9(9) BINARY | 20 | 0 |
| UnknownDestCount | S9(9) BINARY | 24 | 0 |
| InvalidDestCount | S9(9) BINARY | 28 | 0 |
| ResolvedQName | X(48) | 32 | 空白 |
| ResolvedQMgrName | X(48) | 80 | 空白 |
| RecsPresent | S9(9) BINARY | 128 | 0 |
| PutMsgRecFields | S9(9) BINARY | 132 | MQPMRF_NONE (0) |
| PutMsgRecOffset | S9(9) BINARY | 136 | 0 |
| ResponseRecOffset | S9(9) BINARY | 140 | 0 |
| PutMsgRecPtr | POINTER | 144 | ヌルポインター |
| ResponseRecPtr | POINTER | 144+p | ヌルポインター |
| OriginalMsgHandle | S9(18) BINARY | 144+2p | MQHM_NONE (0) |
| NewMsgHandle | S9(18) BINARY | 152+2p | MQHM_NONE (0) |
| Action | S9(9) BINARY | 160+2p | MQACTP_NEW (0) |
| PubLevel | S9(9) BINARY | 164+2p | 9 |

| MQGMO フィールド | PIC | オフセット | 初期値 |
| --- | --- | --- | --- |
| StrucId | X(4) | 0 | MQGMO_STRUC_ID ('GMO¬') |
| Version | S9(9) BINARY | 4 | MQGMO_VERSION_1 (1) |
| Options | S9(9) BINARY | 8 | MQGMO_NO_WAIT (0) |
| WaitInterval | S9(9) BINARY | 12 | 0 |
| Signal1 | S9(9) BINARY; z/OS では POINTER | 16 | 0; z/OS ではヌルポインター |
| Signal2 | S9(9) BINARY | 20 | 0 |
| ResolvedQName | X(48) | 24 | 空白 |
| MatchOptions | S9(9) BINARY | 72 | MQMO_MATCH_MSG_ID + MQMO_MATCH_CORREL_ID (3) |
| GroupStatus | X | 76 | MQGS_NOT_IN_GROUP ('¬') |
| SegmentStatus | X | 77 | MQSS_NOT_A_SEGMENT ('¬') |
| Segmentation | X | 78 | MQSEG_INHIBITED ('¬') |
| Reserved1 | X | 79 | '¬' |
| MsgToken | X(16) | 80 | MQMTOK_NONE（ヌル） |
| ReturnedLength | S9(9) BINARY | 96 | MQRL_UNDEFINED (-1) |
| Reserved2 | S9(9) BINARY | 100 | '¬'（ページのとおり） |
| MsgHandle | S9(18) BINARY | 104 | MQHM_NONE (0) |

- **ページ上の欠陥と矛盾**（影響する箇所ではレイアウトを導出しない）：
  - MQCNO q095410_：バージョン 6 から 8 のフィールドの COBOL 行（MQCNO-CCDTURLLENGTH から MQCNO-BALANCEPARMSPTR）は名前だけで PIC がない。C と PL/I の宣言は MQLONG/fixed bin(31)、pointer、MQBYTE4、MQCHAR28 を示すが、順序は CCDTUrlLength、CCDTUrlOffset、CCDTUrlPtr で、COBOL は CCDTURLLENGTH、CCDTURLPTR、CCDTURLOFFSET の順に並べる。
  - MQCSP q095610_：2 つの COBOL ブロックとも "15 MQCSP-RESERVED2         PIC X(4)." だが、C 宣言とフィールドの詳細 q095615_ は Reserved2 を MQBYTE8 とする（"A reserved field, required for pointer alignment on IBM i."）。表では Version の初期値は MQCSP_VERSION_1 だが、q095615_ は "The initial value of this field is MQCSP_VERSION_3." と書く。表では Reserved1 の初期値は "Null string or blanks" だが、q095615_ は "The initial value of this field is all null." と書く。
  - MQSD q100010_：COBOL 宣言は "20  MQSD-OBJECTSTRING-VSPTR" から始まり（レベル 10 の MQSD も StrucId から SubExpiry もない）、"20  MQSD-SELECTIONSTRING-SUBLEVEL" と "20  MQSD-SELECTIONSTRING-RESOBJSTRING"（どちらも PIC S9(9) BINARY）で終わる。C は SubLevel を MQLONG、ResObjectString を MQCHARV と宣言する。9.3 のページも同じ文面。C の順序は StrucId、Version、Options、ObjectName（48）、AlternateUserId（12）、AlternateSecurityId（40）、SubExpiry、ObjectString、SubName、SubUserData（MQCHARV）、SubCorrelId（24）、PubPriority、PubAccountingToken（32）、PubApplIdentityData（32）、SelectionString、SubLevel、ResObjectString。
  - MQGMO q096710_：Reserved2 は PIC S9(9) BINARY なのに初期値は '¬' とされる。Signal1 は z/OS では POINTER なので、z/OS ではその後のオフセットが p による。
  - MQGMO のバージョン：フィールドの詳細 q096715_ は、MatchOptions から Reserved1 は "ignored if Version is less than MQGMO_VERSION_2"、ReturnedLength は 3 未満、Reserved2 と MsgHandle は 4 未満で無視されるとし、MsgToken には "an MQGMO of version 3 or later must be supplied to the call." とある。
- **Encoding（MQMD q097395_）：** "This specifies the numeric encoding of numeric data in the message"。MQMD 自体の表現ではない。
  - MQENC_NATIVE："The encoding is the default for the programming language and machine on which the application is running." "Applications that put messages usually specify MQENC_NATIVE." "Applications that retrieve messages must compare this field against the value MQENC_NATIVE"。
  - MQPUT と MQPUT1 では入力、MQGET では出力、MQGMO_CONVERT 付きの MQGET では入出力。q097390_："Data in MQMD must be in the character set and encoding of the local queue manager"。
  - このフィールドは 32 ビット整数で、サブフィールドに分かれる：整数はビット 28-31（MQENC_INTEGER_MASK 15）、10 進は 24-27（240）、浮動小数点は 20-23（3840）、予約は 0-19（q103950_、q091390_）。値は種類ごとに 1 つずつ定数を足して作る（q103990_）。
  - MQENC_INTEGER_NORMAL（1）："The least significant byte in the number has the highest address of any of the bytes in the number; the most significant byte has the lowest address"。MQENC_INTEGER_REVERSED（2）：同じで "with the bytes arranged in reverse order"（q103960_）。整数の大きさには触れていない。
  - 10 進 NORMAL 16、REVERSED 32。浮動小数点 IEEE_NORMAL 256、IEEE_REVERSED 512、S390 768、TNS 1024（q091390_）。マシン・アーキテクチャー（q104010_）：IBM i、PowerPC、System/390 は normal、Intel x86 は reversed。
- **プラットフォームごとの MQENC_NATIVE（q091390_、"Table 1. Values of constants by platform"。各部分への分解は q103990_ による）：**

| MQENC_NATIVE、プラットフォーム名は q091390_ のとおり | 10 進 | 16 進 | 整数部 | 10 進部 | 浮動小数点部 |
| --- | --- | --- | --- | --- | --- |
| IBM i | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Linux | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| Linux on SPARC | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Linux on x86 | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| AIX and Linux | 273 | X'00000111' | NORMAL | NORMAL | IEEE_NORMAL |
| Windows | 546 | X'00000222' | REVERSED | REVERSED | IEEE_REVERSED |
| Micro Focus COBOL on Windows | 17 | X'00000011' | NORMAL | NORMAL | UNDEFINED |
| z/OS | 785 | X'00000311' | NORMAL | NORMAL | S390 |

- **Micro Focus COBOL と 2 進項目：**
  - 17 = MQENC_INTEGER_NORMAL + MQENC_DECIMAL_NORMAL：Windows の Micro Focus COBOL では、メッセージデータ中の 2 進整数は最上位バイトが先で、Windows の 546 とは異なる。
  - Linux には Micro Focus の行がない。"Preparing COBOL programs in Linux"（q028500_、develop）は Micro Focus を `cob64 -xvP amqsput.cbl -L... -lmqmcb` でコンパイルし、バイト順のオプションはない。IBM COBOL は `-q"BINARY(BE)" -q"FLOAT(BE)" -q"UTF16(BE)"` を使うが、説明の文はない。Windows のページ（q028680_）は `cobol amq0put0 LITLINK`、CICS では `/LITLINK /NOTRUNC` を使う。
  - COBOL プログラムから渡す MQMD、MQPMO、MQGMO などの構造体の 2 進フィールドを MQI がどのバイト順で期待するかを述べるページはない。
- **探したが見つからなかったもの：** Linux または AIX の Micro Focus COBOL の MQENC_NATIVE の値（q091390_、q028500_、q023730_、q023750_、q097395_）。COBOL の BINARY、COMP-5、バイト順についての文（q023750_、q023730_、q028680_、q028500_）。完全な MQSD の COBOL 宣言（9.4.x と 9.3 の q100010_）。読んでいないもの：MQSD（q100015_）と MQPMO（q098655_）のフィールドの詳細。
- **構造体の整数フィールドのバイト順（台帳 T0150、2026-12-23）：** MQI が COBOL プログラムからどのバイト順で受け取るかを述べるページはない。モード "ibm-mq" は各フィールドを、プログラムがそこで宣言した項目のとおりに読み（BINARY は上位バイトが先、COMP-5 はマシンの順序、方言の規則による）、各ページの C 宣言にあるマシンの MQLONG として C クライアントに渡す。こうして MQI はプログラムが持つ値を受け取る。そこに同じ大きさの二進項目が宣言されていないフィールドは拒否する（[communication.md](communication.md#ibm-mq-the-mode-ibm-mq)）。

<a id="ibm-mq-client-ccsid"></a>
## IBM MQ：C クライアントの CCSID

C クライアントが MQCCSI_Q_MGR（0）に対してどの CCSID を付けるかを述べるページは見つからなかった。そのためモード "ibm-mq" は、この値の MQPUT と MQPUT1、および MQGMO_CONVERT 付きの MQGET を拒否する（[communication.md](communication.md#ibm-mq-the-mode-ibm-mq)）。

- `reference/ibm-mq`：MQMD の抜粋（q097390_）は初期値 MQCCSI_Q_MGR（0）だけを示す。CodedCharSetId のフィールドの詳細（q097395_）は抜粋していない。
- `https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=variables-mqccsid`、2026-12-23：curl には HTTP 403。www.ibm.com/docs のすべてのページと同じ。
- Wayback Machine の availability API（この URL）、2026-12-23：スナップショットなし。

<a id="ibm-mq-mock-pages"></a>
## IBM MQ: モード "mock" の根拠となるページ

IBM MQ 9.4 の 3 冊のマニュアルを PDF 全体として `reference/ibm-mq` に置いた（台帳 T0345、2026-12-24）。「未確定」に挙げた点を除き、mock がまねるべき 12 の呼び出しでキュー・マネージャーが何をするかは、これで決まる。

- **読み方：** `public.dhe.ibm.com/software/integration/wmq/docs/V9.4/PDFs/` は curl に HTTP 200 を返し、マニュアルの一覧を出す。`mq94.refdev.pdf`、`mq94.develop.pdf`、`mq94.reference.pdf` をダウンロードした（Last-Modified 2026-11-11）。`www.ibm.com/docs` は curl に今も 403 を返す。トピック・ページ（q097395_、q096715_、q098655_、q101830_、q101870_、q101880_、q101890_、q101840_、q101900_、q101740_、q101760_、q101800_、q101750_、q101690_、q101700_、q102970_、q103130_ から q103300_、q026790_、q026800_、q026860_、q026865_、q026870_、q103830_）は WebFetch で読み、トピック ID を調べ、PDF と同じ文であることを確かめた。
- **条件：** マニュアルには IBM の著作権表示があり、本文の再配布は許されていない（許されるのはサンプル・プログラムだけ、refdev p. 2158）。ここの他のマニュアルと同じく、ファイルは Git に入れず、リポジトリには README の行と SHA256SUMS の行だけを置く。
- **トピック ID とページ、`mq94.refdev.pdf`：** 定数 MQGMO_* p. 65、MQOO_* p. 101、MQPMO_* p. 106、MQCC_* p. 31、MQCO_* p. 50、MQMO_* p. 98、MQRC_* p. 120、MQIA_* p. 68、MQCA_* p. 19。MQGMO（q096710_/q096715_）pp. 320-356、MQMD（q097390_/q097395_）pp. 376-421、MQPMO（q098650_/q098655_）pp. 459-469、MQBACK（q101690_）p. 603、MQBEGIN（q101700_）p. 606、MQCLOSE（q101740_）p. 624、MQCMIT（q101750_）p. 631、MQCONN（q101760_）p. 635、MQDISC（q101800_）p. 658、MQGET（q101830_）p. 666、MQINQ（q101840_）p. 678、MQOPEN（q101870_）p. 704、MQPUT（q101880_）p. 721、MQPUT1（q101890_）p. 734、MQSET（q101900_）p. 744。キュー・マネージャーの属性（q101960_）p. 768、MaxPriority と MaxUncommittedMsgs p. 794-795。キューの属性（q102970_）p. 808、CurrentQDepth（q103130_）p. 817、MaxQDepth（q103290_）と MsgDeliverySequence（q103300_）p. 827。戻りコード p. 846、MQI オプションの検査規則（q103830_）pp. 847-849。
- **`mq94.develop.pdf`：** "Committing and backing out units of work"（q026790_）p. 919：作業単位の中で取り出したメッセージは "remains on the queue until the program commits"。したがってバックアウト後も元の位置にある。
- **`mq94.reference.pdf`：** API 理由コードは p. 1135 から。2008（p. 1140）と 2022（p. 1147）は、MQINQ が入るだけの属性を埋めると言う。2093-2096（p. 1178）は、各コンテキスト・オプションに必要なオープン・オプションを示す。

**どのページでも決まらない点（2026-12-24 に 3 冊の PDF とトピック・ページで検索）：**

- 進行中の作業単位がないときの MQCMIT と MQBACK：q101750_ も q101690_ も何を返すかを言わない。理由コード 2012（reference p. 1142）も言わない。
- 生成される MsgId と CorrelId の、"AMQ" とキュー・マネージャー名より後のバイト："a product-specific implementation of a unique string" で "a value derived from the system clock" を含む（refdev pp. 409-411）。決まっているのは一意であることだけ。
- 複数のエラーが同時に当てはまるときの検査の順序："the particular error reported depends on the implementation"（refdev p. 846）。
- MQBEGIN は環境による：MQI クライアントでは 2012、外部リソース・マネージャーがなければ 2121（警告）（q101700_、reference p. 1142）。
- キュー・マネージャーが環境から取るコンテキスト・フィールド（UserIdentifier、AccountingToken、PutApplType、PutApplName、refdev pp. 413-419）：ページはプラットフォームごとの出所を示すが、mock が知りうる値ではない。

<a id="mfunit-failed-test-cases"></a>
## Micro Focus：MFUnit の失敗したテスト ケースのレポート

**2026-12-22 に再び調べ、見つかりませんでした**（台帳 T0027）：`mfurun` のテキスト レポートと JUnit レポートが失敗したテスト ケースをどう示すか、および `MFU-FAIL-RETURN-CODE` の値。結論は [mfunit.md](mfunit.md#調べた資料) にあります。

- docs.rocketsoftware.com はどのページの URL にもビューアーの同じ外枠を返します。検索（`POST /api/khub/clustered-search`）とトピックの内容（`GET /api/khub/maps/<map>/topics/<topic>/content`）は本文を返します。
- 「Fail message」：Visual COBOL と Enterprise Developer 7.0 から 12.0 の英語版と日本語版の「Example - text file results」（GUID-F0EE10E3）。Enterprise Developer 12.0 for Visual Studio のページは四つのテスト ケースを示し、三つが合格、一つがエラーで、エラーのものの下に `Fail message count : 000000000` があります。失敗したものはありません。
- 「Completed / Failed」：MFUnit のページはなく、Rocket のほかの製品のページだけです。
- 「MFU-FAIL-RETURN-CODE」：7.0 から 12.0 の「Test Output Examples」（GUID-82AD0B05）。値を示さずに使っています。
- 「\"Overall Result\" Failed」：再び GUID-F0EE10E3 と、日本語版 Visual COBOL 7.0 から 9.0 および Enterprise Developer 7.0 から 9.0 for Visual Studio の「例 - MFUnit テストの実行」（Jenkins）。このページが示すのは `mfurun` のコンソールで、レポートではありません：`Completed test case : MFUTASCI - Failed`、`Generating junit xml : TEST-MFUTASCI.xml`（フィクスチャとテスト ケースが同じ名前なので、ファイルがどちらの名前によるのかはわかりません）、`Overall Result : Failed` のサマリー。未決の点をどれも決めないので、ダウンロードしていません。
- メタデータ（`MFU-MD-`）：「Examples of using Metadata」（GUID-15EA3CE8）と「Using Dynamic Metadata」（GUID-2C988499）。日本語版はすでに `reference/` にあります。フィールドの名前と働きは示しますが PICTURE は示さないので、`mfunit.cpy` はまだそれらを宣言できません。

<a id="ibm-mq-developers-licence"></a>
## IBM MQ：IBM MQ Advanced for Developers のライセンス

2026-12-22 に [communication.md](communication.md#ibm-mq-against-a-real-queue-manager) のために確認（台帳 T0116、T0130 で検索を拡大）：無償の開発者版を、自動テストのために EC2 のビルドマシン上のコンテナで動かしてよいか。そのクライアントをそこで使ってよいか。

はっきりしません。計画で使うものはすべて一つのライセンス L-HYGL-6STWD6 で賄えますが、それがビルドマシンでの自動テストを認めるかは決まっていません。ライセンスは、複数の開発者が使うサーバーでの社内の開発と単体テストを認めており、IBM のクラウドのポリシーは EC2 を挙げています。再配布、第三者向けのホスティング、リバースエンジニアリングは禁止です。固定した 9.4.5.1 は使用状況データを集めず、ライセンス管理ツールも要りません。はっきりしないのは、自動テストが「unit testing」に当たるかです。見つかった唯一の IBM 社員の回答は、手がかりであって証拠ではありませんが、単体テストを超えるテストのパイプラインにはライセンスが要るとしています。

計画で使うものとそのライセンス：

| 対象 | バージョン | ライセンス |
| --- | --- | --- |
| イメージ `icr.io/ibm-messaging/mq` | 9.4.5.1-r1 | L-HYGL-6STWD6、IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024 |
| C の再配布可能クライアント | 9.4.5.1 | L-HYGL-6STWD6（その `Developer` の組） |
| イメージからコピーした `com.ibm.mq.allclient.jar` | 9.4.5.1 | L-HYGL-6STWD6（イメージには `Developer` の組しかない） |
| （使わない）Maven Central の `com.ibm.mq.allclient` | 9.4.5.1 | L-ASCR-N5A7RX：IBM MQ 9.4 - 02/2025。本番の使用には IPLA、評価やテストには評価ライセンス i125-5543-06（90 日）と IPLA |
| （使わない）C クライアント、allclient | 10.0.1.0 | L-GWLM-M6WVZU（開発者版、10.0）、L-MKDD-7KHY2Q（有償、10.0） |

### 開発者ライセンス

L-HYGL-6STWD6 は共用サーバーでの社内の開発と単体テストを認めます。使用状況データの条項はなく、それは 10.0 のライセンスにだけあります。

- License Information は International License Agreement for Non-Warranted Programs Z125-3301-14（i125-5589-06）の下にあり、`https://www14.software.ibm.com/cgi-bin/weblap/lap.pl?la_formnum=Z125-3301-14&li_formnum=<ライセンス>` で読みました。写しは `reference/ibm/mq-licences/` にあります。
  - L-HYGL-6STWD6、「IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024 (5724-H72)」、固定したイメージのライセンス（ibm-messaging/mq-container の README、ブランチ 9.4.5）。2026-12-22 に取得したページの SHA-256 は b6f637a144a75a60bcef38c7bd80bd5f451afcae53cccd1c72395b3768763014。
  - L-GWLM-M6WVZU、「IBM MQ Advanced for Developers (Non-Warranted) 10.0 (5724-H72)」（mq-container の README、ブランチ master。SHA-256 36f1c8a161aad8c231744f41181999eba2e855ee7aec9653ae1210f8144a8a1c）。
- 両者の「Developer Limitation」は同じです：「Licensee can only use the Program as part of Licensee's internal development and unit testing on a developer machine. A developer machine is a physical or virtual desktop environment, running a primary operating system and the Program, both of which are accessible and used by no more than one specified developer.」
- 両者とも追加します：「DEVELOPER LIMITATION Notwithstanding any contrary terms in the Agreement, the Program may be installed for use on servers that allow the participation of multiple developers.」L-HYGL-6STWD6 にはさらに「the Program may be installed on multiple machines to run Native High Availability queue managers as part of Licensee's internal development and unit testing.」
- 両者とも「IBM MQ Client 9.4」（10.0 では「IBM MQ Client 10.0」）を「Components Not Used for Establishing Required Entitlements」に挙げます。
- どちらにも計量単位（PVU、VPC、Virtual Server の節）がありません。何も数えません。
- 「Deployment and Usage Data」は L-GWLM-M6WVZU（10.0）にだけあります：プログラムは指標を IBM に送ることがあり、その中に「cloud provider, location, enterprise IP address」があります。「The Deployment and Usage Data feature is enabled by default」、止め方は http://ibm.biz/mq-usage-metrics にあります。L-HYGL-6STWD6 にこの節はありません（weblap のページと 9.4.5.1 の C クライアントの `lap/licenses/Developer/LI_en`、`grep -c "Usage Data"` = 0）。T0116 はこの条項を両者にあると誤って書いていました。
- L-HYGL-6STWD6 の日本語、中国語、ドイツ語、フランス語の本文（9.4.5.1 の C クライアントの `LI_ja`、`LI_zh`、`LI_de`、`LI_fr`）は「unit testing」をユニット・テスト、单元测试、Komponententests、test d'unité と訳し、「servers that allow the participation of multiple developers」も字句どおりに訳しています。どれも「unit testing」を定義していません。
- mq-container の README は、ブランチ 9.4.0 と 9.4.1 では L-CLXQ-ADXTK3（「IBM MQ Advanced for Developers (Non-Warranted) 9.4」）、ブランチ 9.4.2 から 9.4.5 では L-HYGL-6STWD6 を挙げています（2026-12-22 に読んだ）。したがって 9.4 のイメージがいつも L-HYGL-6STWD6 の下にあるわけではありません。9.4 のドキュメントのページが挙げる `9.4.0.30-r1` は 9.4.0 の系列です。
- 複数の開発者のサーバーの条項は 9.4 より古くからあります。L-APIG-BYHCL7（「... 9.2 - 07/2021」）、L-APIG-CAUEQC（「... 9.3」）、L-CLXQ-ADXTK3 のどれにも「participation of multiple developers」があります（weblap、2026-12-22）。
- Z125-3301-14 の Part 1：
  - 1.a：「IBM software policies (such as backup, temporary use and IBM approved cloud environment) available at http://www.ibm.com/softwarepolicies apply to Licensee's use of Programs.」
  - 「Licensee may not rent or lease a Program or provide commercial IT, hosting or timesharing services to any third party」。ライセンスは「not reverse assembling, reverse compiling, translating, or reverse engineering the Program」を条件とします。
- ibm-messaging/mq-container の README（master）：「The IBM MQ Advanced for Developers license does not permit further distribution and the terms restrict usage to a developer machine」。Dockerfile とスクリプトは Apache License 2.0 です。IBM MQ 9.4.x のページ「IBM MQ Advanced for Developers container image」（SSFKSJ_9.4.0/container/developers-container-image.html）も同じことを述べ、`icr.io/ibm-messaging/mq:9.4.0.30-r1` と `9.4.5.1-r1` を挙げ、イメージはサポート対象外だとしています。
  - 「restrict usage to a developer machine」は要約です。License Information は複数の開発者のサーバーを加えており、ライセンシーが同意するのは License Information です。
- IBM MQ 9.4.x「IBM MQ license information」（SSFKSJ_9.4.0/overview/q126140_.html）：「IBM MQ Advanced for Developers is available as a free download for development purposes」、「Attention: The IBM MQ license defines what is considered as development purposes.」、「Support for development, test and staging environments may be obtained through purchasing IBM MQ for Non-Production Environment or IBM MQ Advanced for Non-Production Environment entitlement.」

### 使用状況データ

固定した 9.4.5.1 には Deployment and Usage Data の収集がありません。それは IBM MQ 10.0.1 からで、そこでも IBM MQ 自身は何も送りません。

- IBM MQ 10.0.x「IBM MQ Deployment and Usage Data collection」（ibm.biz/mq-usage-metrics の行き先、SSYHRD_10.0.0/overview/deployment_usage_data.html）：Multiplatforms、z/OS、Appliance の各ページに「MQ 10.0.1 Oct 2026」の印があります。
- 「Deployment and usage data collection on Multiplatforms」（SSYHRD_10.0.0/overview/DistributedMetrics.html、印「MQ 10.0.1 Oct 2026」）：
  - 「By default, IBM MQ on Multiplatforms collects product deployment and usage data.」
  - 「Data is collected by the IBM License Metric Tool (ILMT).」。データは「stored within the IBM MQ data path」、場所は `usage/installations/<installation_name>`。「IBM MQ itself never transmits this data to any remote systems」。ILMT がなければファイルは「would not normally leave the local environment」。
  - `setmqinst -u DISABLED -n <installation_name>` または `-p <installation_path>` で止めます。`dspmqinst` が設定を示します。
- IBM MQ 10.0.x の setmqinst（SSYHRD_10.0.0/refadmin/q083570_.html）：「-u DISABLED | ENABLED」、「Enable or disable the collection of usage metrics for this installation.」、印「MQ 10.0.1 Oct 2026」。
- IBM MQ 9.4.x の setmqinst（SSFKSJ_9.4.0/refadmin/q083570_.html）：パラメーターは -d、-i、-x、-n、-p、-l、-e。-u も使用状況データもありません。
- IBM MQ 9.4.x にはこのページがありません：SSFKSJ_9.4.0/overview/DistributedMetrics.html は 404、`ibm-mq/9.4.x?topic=mq-deployment-usage-data-collection` は索引だけを返します。
- イメージ 9.4.5.1-r1（amd64 のマニフェスト sha256:a0f12c395731015e73a773e724001c43e987f07b1b58e20ffccc5be02bdafd52、レイヤー sha256:4aadc448e5ec695e79e89a7ec7df1086b47bb89c56e8ef8c44705df337da3380 はファイル一覧だけで、実行していない）には `Developer` の組以外のライセンスがありません。
- mq-container（ブランチ 9.4.5 と master：README、`docs/usage.md`、`docs/developer-config.md`、10.0.1.0 までの CHANGELOG）は使用状況データにも `setmqinst -u` にも触れていません。

### Java クライアント

jar `com.ibm.mq.allclient.jar` 9.4.5.1 とそれが必要とする jar は開発者イメージ自体に入っているので、L-HYGL-6STWD6 の下でそこから取れます。Maven Central の写しは別のライセンスなので使いません。

- イメージ 9.4.5.1-r1（上のレイヤー）：`opt/mqm/java/lib/com.ibm.mq.allclient.jar`（8 490 137 バイト、2026-05-09）、ほかに `com.ibm.mq.jakarta.client.jar`。`opt/mqm/lap/licenses/` には `Developer/`（L-HYGL-6STWD6）しかありません。mq-container の Dockerfile（ブランチ 9.4.5、`Dockerfile-server`）は `genmqpkg_incjava=1` と `genmqpkg_incjre=1` で作ります。
- IBM MQ 9.4.x「IBM MQ classes for JMS/Jakarta Messaging relocatable JAR files」（SSFKSJ_9.4.0/develop/q134770_.html）：「Within an enterprise, the following files can be moved to systems that need to run IBM MQ classes for JMS or IBM MQ classes for Jakarta Messaging:」、その中に `com.ibm.mq.allclient.jar`。
  - このページは 13 のファイルを挙げます。allclient の jar と一緒に必須なのは「The Bouncy Castle security provider and CMS support JAR files are required.」（9.4.0 からは `bcpkix-jdk18on.jar`、`bcprov-jdk18on.jar`、`bcutil-jdk18on.jar`）と「The org.json.jar file is required.」（JSON 形式の CCDT 用）です。`jms.jar` は「contains the JMS 1.1 and JMS 2.0 interfaces」で、JMS を使わないときに要るかはこのページに書かれていません。`fscontext.jar` と `providerutil.jar` は「are required if your application performs JNDI lookups using a file system context」で、テストはそれをしません。2026-12-22 に Web フェッチで読みました。
  - どれもイメージの `opt/mqm/java/lib/` にあるので（上のレイヤーの一覧）、Java のテストは `com.ibm.mq.allclient.jar`、Bouncy Castle の三つの jar、`org.json.jar`、`jms.jar` を一緒にコピーします。
  - それらのライセンスも L-HYGL-6STWD6 です。イメージの `opt/mqm/lap/licenses/Developer/notices`（「NOTICES AND INFORMATION」、「IBM MQ Advanced for Developers (Non-Warranted) 9.4 - 10/2024」。ファイルの SHA-256 は ff0b76057cbc6fe08aa10558e07e13c7217d59c5876effa20ead28c50b275e4f）は Bouncy Castle（`bcprov-jdk18on`、`bcpkix-jdk18on`、`bcutil-jdk18on`）、`javax.jms-api`、`jakarta.jms-api` を挙げ、「the third party code identified below is subject to the terms and conditions of the IBM license agreement for the Program and not the license terms that may be contained in the notices below」としています。`org.json` はそこに名前がありません。
  - イメージの `opt/mqm/lap/licenses/Developer/non_ibm_license`（SHA-256 862f84946d8fa6f910dc46dc7b6ff5110f1618822f96ef1463d66070ef492794）、つまり IBM の契約の下にない「Separately Licensed Code」は、GPL と OFL の部分（crmsh、DRBD、Pacemaker、Semeru Open Edition、IBM Plex のフォント、コンテナと Liberty の部分）だけを挙げ、上の jar はどれも含みません。
- IBM MQ 9.4.x の q126140_：クライアントのコンポーネントは「unlimited installs」で、「will not be counted against your purchased IBM MQ entitlement」、「The IBM MQ Clients ... are licensed under the IBM MQ Client license terms in the IBM MQ product license」（.NET クライアントの SSFKSJ_9.4.0/overview/q133770_.html も同じ）。
- Maven Central の `com.ibm.mq.allclient`（「IBM MQ classes for JMS and Java」。10.0.1.0 の jar は `Implementation-Version: 10.0.1.0 - p1001-L260922` で、ライセンスファイルを含まない）。POM は「IBM International Program License Agreement」を挙げます：9.4.5.1 は L-ASCR-N5A7RX、10.0.1.0 は L-MKDD-7KHY2Q（POM の csol/terms の URL はスクリプトのページなので weblap で読んだ）。L-ASCR-N5A7RX では、どの契約が適用されるかを目的が決めます：
  - 冒頭：「If Licensee is obtaining the Program for purposes of productive use (other than evaluation, testing, trial "try or buy," or demonstration)」なら被許諾者は IPLA を受け入れ、「If Licensee is obtaining the Program for the purpose of evaluation, testing, trial "try or buy," or demonstration (collectively, an "Evaluation")」なら Evaluation License と IPLA の両方を受け入れます。「The Evaluation License will apply during the term of Licensee's Evaluation.」。その後に IPLA が適用されるのは「a procurement agreement (e.g., the IBM International Passport Advantage ...)」を結んだときだけです。
  - 「IBM MQ 9.4 - 02/2025 (Evaluation)」と「IBM MQ for Non-Production Environment 9.4 - 02/2025 (Evaluation)」：「If Client does not have previously agreed to license terms in effect for the Program, the International License Agreement for Evaluation of Programs (i125-5543-06) applies.」。この文は評価用プログラムの基になる契約を指定するだけです。「The evaluation period begins on the date that Licensee agrees to the terms of this Agreement and ends after 90 days.」、i125-5543-06：「Licensee will destroy the Program and all copies made of it within ten days of the end of the Evaluation Period.」
  - 「IBM MQ 9.4 - 02/2025 (5724-H72)」：同じ文が、合意済みの条件がないときの基になる契約として IPLA（i125-3301-15）を指定します。「IBM MQ Client 9.4」は「Components Not Used for Establishing Required Entitlements」の一つ。「Redistributables may be distributed, in object-code form, only as part of Licensee's value-added application that was developed using the Program」。
  - したがって我々の使い方、つまり有償の権利なしのテストは Evaluation に当たり、Maven の jar には 90 日の評価ライセンスが適用されることになります。9.4.5.1 の C クライアントの `Production` の組も同じ本文です（`lap/licenses/Production/LI_en`）。
  - IBM MQ 9.4.x「Obtaining the IBM MQ classes for JMS ... separately」（SSFKSJ_9.4.0/develop/q128170_.html）：Fix Central の自己解凍 jar も同じ二つの契約を示します。「Java application development using a Maven repository」（SSFKSJ_latest/develop/q133650_.html）はライセンスに触れていません。
- ページ「IBM MQ Redistributable Components」（IBM MQ 10.0.x、Web の取得で読んだ。親トピックは「IBM MQ license information」、q126140_）は「IBM MQ Clients from IBM Fix Central」と「IBM MQ Java Client components from Maven」（com.ibm.mq.allclient）を、IBM MQ、IBM MQ Advanced、Appliance、z/OS の各エディションの下で再配布可能とし、条件を「The queue manager to which the application connects must be entitled with one of the above Programs」としています。IBM MQ Advanced for Developers はこの一覧になく、開発者版のキュー・マネージャーとともには何も再配布できません。自分たちのテストでクライアントを使うことは再配布ではありません。
- C の再配布可能クライアント、https://public.dhe.ibm.com/ibmdl/export/pub/software/websphere/messaging/mqdev/redist/（2026-12-22 に読んだ）。各アーカイブにはライセンスが二組あります：`lap/licenses/Developer/LI_*` と `lap/licenses/Production/LI_*`。
  - `9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz`（2026-05-07、SHA-256 d01fa65721639040755ab155291d1f6327bd429e4f503748abe0f3b3a04fa853）：Developer はイメージと同じ L-HYGL-6STWD6、Production は L-ASCR-N5A7RX。`java/lib` には `com.ibm.mq.tools.ras.jar` しかなく、allclient はありません。
  - `10.0.1.0-IBM-MQC-Redist-LinuxX64.tar.gz`（2026-10-13、SHA-256 f8f467d5e42001cc5cbe780b07d971fd2b0850de321753c4814ceced5248915e）：Developer は L-GWLM-M6WVZU、Production は L-MKDD-7KHY2Q と 10.0 の他のエディション。コピーブック `inc/CMQ*` も含みます。
- IBM Developer のチュートリアル二つは手がかりとして読んだだけで、どちらもライセンスを述べていません：developer.ibm.com/tutorials/mq-develop-mq-jms/（2026-09-24）は Maven Central から `com.ibm.mq.jakarta.client` を取り、developer.ibm.com/tutorials/mq-connect-app-queue-manager-containers/（2026-06-14）は `LICENSE=accept` でイメージを動かします。

### EC2 でのライセンス管理ツール

ライセンス管理ツール（IBM License Metric Tool、IBM License Service）は要りません。開発者ライセンスは何も数えません。

- IBM のソフトウェア・ポリシー「Eligible Public Cloud BYOSL Policy」（https://www.ibm.com/software/passportadvantage/eligible-public-cloud-byosl-policy、2026-12-22 に読んだ。最後の変更履歴は 2024 年 3 月）：
  - 「allows you to deploy and execute on an Eligible Public Cloud (EPC) any IBM software licensed to you directly or through an authorized IBM reseller under IBM license terms, subject to the use authorizations and restrictions stated in the applicable governing license agreements」。表は Amazon の下に「EC2 Instances & Dedicated Instances (Inc., AWS Outpost instances)」を挙げ、ライセンス管理ツールは「Traditional Deployments: IBM License Metric Tool」。
  - 「The "Required IBM Licensing Tools" are mandatory only when deploying capacity-based products (i.e., those licensed using Processor Value Unit (PVU) or Virtual Processor Core (VPC) metrics).」
  - Note 1：「In all instances: 1 vCPU = 1 Core = 1 VPC = 70 PVUs」。
  - （http://www.ibm.com/softwarepolicies は IBM Terms のスクリプトのページに転送され、curl では読めない。）
- L-HYGL-6STWD6 には PVU も VPC の計量もありません（上を参照）。
- IBM MQ 9.4.x「License annotations when building your own IBM MQ container image」（SSFKSJ_9.4.0/container/ctr_license_annot.html）：「IBM MQ Advanced for Developers (Non-Warranted)」の productID は「2f886a3eefbe4ccb89b2adb97c78b9cb」、productMetric は「FREE」。この注釈を読むのは「Kubernetes and Red Hat OpenShift Container Platform environments」の IBM License Service で、計画は素の Docker で動かします。

### パスワードの secret

イメージは `app` のパスワードをファイル `/run/secrets/mqAppPassword` から読みます（`admin` は `/run/secrets/mqAdminPassword`）。

- mq-container、ブランチ 9.4.5（コミット e5623790f0e6658267ef8a715ad844f35544a4aa）、Apache License 2.0：
  - `docs/pluggable-connauth.md`：「`mqAppPassword` and `mqAdminPassword` secrets passed to the container are mounted under /run/secrets directory.」
  - `internal/simpleauth/simpleauth.go` の 39 行目：`const MQ_APP_USER_SECRET_PATH = "/run/secrets/mqAppPassword"`（ファイルの SHA-256 は 47dc75af5acba1b5714a04aad48707a2a8ce88d5689c4cb4d7272b0ac8c80dd3）。`authservice/mqsimpleauth/src/simpleauth.h` の 23 行目：`#define MQ_APP_SECRET_FILE_DEFAULT "/run/secrets/mqAppPassword"`。
  - master（10.0.1.0）も同じパスで、このファイルがあれば `MQ_APP_PASSWORD` は無視されるとログに出します。
- したがって素の Docker でも Swarm は要りません。ファイルをそのパスに読み取り専用でマウントすれば足ります（`-v <ファイル>:/run/secrets/mqAppPassword:ro`）。

### イメージとその設定

- icr.io、2026-12-22 に匿名のトークンでタグの一覧を読んだ：最新の開発者イメージは `9.4.5.1-r1`、インデックスのダイジェストは `sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986`。10.0 のクライアントはある（mq-container の master には 10.0.1.0 の変更履歴がある）のに、10.0 のイメージはまだありません。
- イメージの開発者向け設定（mq-container、ブランチ 9.4.5、`docs/developer-config.md` と `docs/usage.md`）：
  - `LICENSE=accept` または `view`。なければコンテナは使い方を表示して止まります。`MQ_QMGR_NAME` がキュー・マネージャーの名前です。
  - ポート：1414 がリスナー、9443 が Web コンソール（`MQ_ENABLE_EMBEDDED_WEB_SERVER=false` で止まる）、9157 が `MQ_ENABLE_METRICS=true` のときの指標。これはキュー・マネージャーの Prometheus の指標で、使用状況データではありません。
  - `MQ_DEV=false` でなければ次を作ります：キュー DEV.QUEUE.1 から 3、DEV.DEAD.LETTER.QUEUE、トピック DEV.BASE.TOPIC、チャネル DEV.ADMIN.SVRCONN と DEV.APP.SVRCONN。
  - 9.4.0 から、`admin` と `app` のパスワードは secret `mqAdminPassword` と `mqAppPassword` からだけ取ります。`MQ_ADMIN_PASSWORD` と `MQ_APP_PASSWORD` は非推奨です。例は Podman の secret と Docker Swarm を使います。
  - `/etc/mqm` の MQSC ファイルはキュー・マネージャーを作るときに実行されます。MQ のコマンドは `docker exec` で、たとえば `dspmq` を実行します。

### はっきりしないこと

- 自動テストが「unit testing」に当たるか。ライセンス（五つの言語）、IBM MQ license information、README、ドキュメントのページのどれもこの語を定義していません。
  - Issue ibm-messaging/mq-container#484（2021-12-02、未解決）は Jenkins のワーカーについてまさにこれを尋ねています。唯一の回答（2022-04-12）は IBM 社員の callumpjackson によるものです。GitHub では mq-container での役割は表示されませんが、ibm-messaging/mq-helm への彼のコミットはアドレス callumj@uk.ibm.com を持っています。彼は、その場合の「test pipeline」は「is not limited to "unit testing", and therefore should be licensed」とし、IBM License Service のためにライセンスのアノテーションを設定するよう述べました。質問者は続けて「How do you define unit testing?」と尋ねましたが、答えはありません。複数の開発者のサーバーの条項は当時すでに開発者ライセンスにありました（L-APIG-BYHCL7、07/2021）。手がかりであって証拠ではなく、自動テストに不利な方向を指しています。
  - 我々の読み方：テストは Cobaltite の開発の中でその自身のコードを確かめるもので、その開発者が共用のサーバーで動かし、本番にも第三者にも使いません。これは「internal development」です。「unit testing」でもあるかは IBM にしか言えません。IBM は「development, test and staging environments」のために「IBM MQ Advanced for Non-Production Environment」を販売しています。
  - Web 検索：`IBM MQ Advanced for Developers license terms "development" container icr.io/ibm-messaging/mq unit test`、`"MQ Advanced for Developers" license "unit testing" CI pipeline automated test allowed`、`"MQ Advanced for Developers" ライセンス ユニット・テスト 開発者のマシン CI`、`"IBM MQ Advanced for Developers" "unit testing" "multiple developers" servers license clarification shared test server`。見つかったのは issue #484、9.0 から 9.4 の IBM MQ license information、販売店のページ、第三者のライセンスのブログ（証拠ではない）、チラシ「WebSphere MQ Advanced for Developers」（public.dhe.ibm.com、MQ_Advanced_Developer_flyer_V3.pdf：「free to download for development & testing purposes on your desktop」。古く、ライセンスを変えないと自ら述べている）です。

### 見つからなかったこと

- weblap はどの言語を求めても（フォームの `language=`、`lang=`）英語の本文を返します。訳文は C クライアントから取りました。
- `https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=containers-mq-advanced-developers-container-image` ではコンテナ・イメージのページでなくドキュメントの索引が返り、SSFKSJ_9.4.0 の URL でページが得られました。www.ibm.com/docs のページは curl にエラーページを返すので、Web の取得で読みました。
- IBM Community のスレッド「mq license agreement」（2024-04）は `mqlicense -accept` の話で、これらの点には関係しません。
- イメージの `notices` にも `non_ibm_license` にも `org.json.jar` の項目はありません（`org.json`、`json-java`、`JSON in Java` で検索。そこにある JSON の項目は RapidJSON などほかの部分のもの）。別のライセンスを指定するものはないので、プログラムの一部として L-HYGL-6STWD6 の下で提供されています。（2026-12-22。ファイルはイメージのレイヤー sha256:4aadc448… からストリームで取り出し、実行はしていません。）
- q134770_ は curl に 403 を返し、Wayback Machine にもありません。2026-12-22 に Web フェッチで読みました。
- `reference/` には IBM MQ のマニュアルもライセンスもありませんでした。ライセンスの本文は今は `reference/ibm/mq-licences/` にあります（README と SHA256SUMS への登録は未了）。

<a id="procobol-multibyte-columns"></a>

## Pro*COBOL：マルチバイト文字と桁、IRECLEN と ORECLEN

2026-12-22 に [input.md](input.md#procobol-ireclen) のために調べました（台帳 T0139）。Pro\*COBOL が入力行の桁（12 から 72、73 から 80）と IRECLEN をバイトで数えるのか文字で数えるのかを述べた Oracle のページはなく、タブに触れたページもありません。Oracle が Pro\*COBOL の行について単位を示すところでは単位はバイトです。11.1 からガイドは Unicode のソースをサポートしません。ほかのマルチバイト文字セットについては何も書いていませんが、README の修正済みバグは Pro\*COBOL がそれらで使われていることを示しています（シフト・ベースの文字セット、半角かな）。

- **ページの内容。**
  - 11.1 から：「Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code.」（Programmer's Guide 11.1、B28428-03、4-30、「Unicode Support for Pro*COBOL」；11.2 から 23 も同じ；26、4.10、GUID-E8EED541；日本語版 26：「Pro*COBOLでは、Unicodeで記述されたソース・コードをサポートしていません」）。8.0.5 から 10.2 にはありません。
  - Pro\*COBOL 1.7.3/1.6.9 で修正されたバグ 265143：「Pro*Cobol did string continuation based on columns instead of bytes, which caused problems for COBOL compilers that limit the line length to 72 *bytes* not columns.」（8.0.5 に付く Pro\*COBOL 1.8.27 の README；10.1 の日本語 README、B56292-13 も同じ）。生成される行の話で、以後はバイトで区切られます。
  - Pro\*COBOL 1.8.27 と 8.0.5 で修正されたバグ 606918（10.1 の日本語 README にもあります）：「In a multi-byte environment, the line break could have occurred between bytes of a multi-byte character, causing compile time errors.」文字の途中で改行しないようにしたもので、修正後の単位は書かれていません。
  - Pro\*COBOL 8.0.3 で修正されたバグ 495491：「Source lines longer than IRECLEN usually resulted in spurious errors.」、8.0.4 で修正されたバグ 547565：「Pro*COBOL would hang when IRECLEN was exceeded.」（Pro\*COBOL 8.0.5 の README）。修正後に長い行がどうなるかは書かれていません。
  - 8.1.6 で修正されたバグ 706465（10.1 の日本語 README）：オプション EOL_PADDING=FALSE で 72 桁目より後のコードを受け付け、そのとき IRECLEN をその行の長さより大きくする必要があります。単位はありません。
  - 11.1 の日本語 README（E05740-04、`reference/oracle/pro-cobol-11.1-readme-ja/`）の修正済みバグ：652497（8.1.5）、シフト・ベースのマルチバイト・キャラクタ・セットのアプリケーションに対して不正なコードを生成；616759（8.1.5）、識別子に英数字以外のマルチバイト・キャラクタがあると擬似的なエラー；750712（8.1.5）、マルチバイト・キャラクタを含むプログラムに無効なコードを生成；1885390（9.2.0）、日本語半角かな文字を含む SQL が最大のリテラルより長いと、その SQL を保持する充填文字の長さが正しく生成されない。どれも桁の単位は示していません。
  - IRECLEN と ORECLEN：どのリリースも「Specifies the record length of the input file」／「of the output file」で、単位はありません（26、GUID-251BA944 と GUID-0CB1B401；日本語版「入力ファイルのレコード長を指定します」）。「The IRECLEN and ORECLEN parameters do not have maximum values」（Administrator's Reference for Linux and UNIX 19、第 6 章、「Value of IRECLEN and ORECLEN parameters」）。
  - コーディング領域は「can be overridden by your compiler's rules」、また「The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler.」（26、GUID-776F3ADD と GUID-B054DAC4）。
- **他製品、Pro\*C/C++ 9.2（A97269）の COMP_CHARSET：**「It is intended for use by developers working in a multibyte client-side environment (for example, when NLS_LANG is set to a multibyte character set)」；「in the second byte of a double-byte character」の円記号（バックスラッシュ）をエスケープする；「The need for this feature is common when developing in a Shift-JIS environment」；「This option has no effect when NLS_LANG is set to a single-byte character set.」このオプションは生成される C コードについてのものです。Oracle のプリコンパイラがソースを NLS_LANG の文字セットのバイトとして読むというのはここからの推論で、ページの文ではありません。Pro\*COBOL にはこのようなページはありません。
- **調べて見つからなかったもの。**
  - Programmer's Guide 8.0.5、8.1.5、8.1.6、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26（`reference/oracle/` の PDF）、11.1 から 26 の日本語 HTML、10.1 と 10.2 の日本語 PDF：IRECLEN、ORECLEN、multibyte、multi-byte、NLS、NCHAR、PIC N、DBCS、column、character set、tab。マルチバイトのページはホスト変数（NLS_LOCAL、PIC N と PIC G、空白埋め）の話で、行の話ではありません。
  - Pro\*COBOL Supplement 1.8（A42524-1）と Programmer's Guide to the Oracle Precompilers 1.8（A42525-1）：同じ。1.8 のガイドの CHAR と VARCHAR2 の幅「in bytes, not characters」はデータベースの列のことです。
  - Release Notes 12.1 から 23、Getting Started for Windows 8.1.6 から 10.2（10.1 の日本語版を含む）：サンプルのバッチ・ファイルの `ireclen=132` だけ。
  - Globalization Support Guide 19 の「Programming with Unicode」（https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html）と `reference/oracle/dl-nls/`：プリコンパイラのソースについては何もありません。
  - 2026-12-22 の英語と日本語の Web 検索（Pro\*COBOL IRECLEN multibyte；全角 72桁 バイト；IRECLEN 漢字 シフトJIS）：上のページと、他社のコンパイラのマニュアルだけ。
  - Pro\*C/C++ 19 のガイドの PDF（https://docs.oracle.com/en/database/oracle/oracle-database/19/lnpcc/pro-c-c-programmers-guide.pdf）とその globalization のページ：空の応答と 404。
  - docs.oracle.com の 10.1、10.2、11.2 の英語 README（`readmes.112/e41331`、`readmes.102/b14227`、`readmes.101/b12813`）：404。Wayback Machine にもありません。
- **ページの場所。** 1.8.27 と 8.0.5 の README は Brookhaven にある Oracle 8.0.5 ドキュメントのミラー（https://www.sdcc.bnl.gov/phobos/Detectors/Computing/Orant/doc/relnote.805/w27.htm と w28.htm）、10.1 の日本語 README は https://docs.oracle.com/cd/E16338_01/readmes.112/b56292/procobol101_readme.htm と https://docs.oracle.com/cd/F25597_01/document/products/oracle10g/101/generic/B13723-07/ch09.htm、Pro\*C/C++ 9.2 は https://docs.oracle.com/cd/B10500_01/appdev.920/a97269/pc_10opt.htm、UNIX のリファレンスは https://docs.oracle.com/en/database/oracle/oracle-database/19/unxar/using-oracle-precompilers-and-oracle-call-interface.html から読みました。
- **Cobaltite にとっての意味。**
  - UTF-8 として読み、ASCII 以外の文字を含むソースは、桁がどうであれ 11.1 から 26 のサポート外です。そこで UTF-8 のバイトを数えることには、どのページの根拠もありません。
  - Shift_JIS、EUC などのマルチバイト文字セット（`--encoding`）のソースを拒否するページはなく、README はそれらが使われていることを示しています（652497、1885390）。Oracle が Pro\*COBOL の行について示す単位はバイト（265143）で、推論では Pro\*C はソースを NLS_LANG の文字セットのバイトとして読み、ガイドは行の形式をコンパイラに任せています。入力の桁と IRECLEN については間接的で、直接そう書いたページはありません。
  - タブ：どのリリースのページにもありません。

<a id="procobol-areas-tabs-host-whenever"></a>

## Pro*COBOL：ブロック内の領域の境目、タブ、COPY とホスト変数名、WHENEVER DO PERFORM

2026-12-22 に確認（台帳 T0189、T0194 で反映）。EXEC SQL のブロックで A 領域が関係するのは、EXEC キーワードの始まる位置だけです（PCB-00403）。コメント行と SQL のコメントは、7 桁目より後のどの領域の境目にも左右されません。Pro\*COBOL は COPY を解析しません。DO PERFORM の飛び先がなければ COBOL コンパイラが報告します（COBCH0348）。タブを何桁と数えるかを書いたページはありません。Cobaltite の扱いは [input.md](input.md#procobol-block-area-ends) にあります。

- **見つかったもの。**
  - Pro\*COBOL 26：GUID-776F3ADD、GUID-EA15DD4C、GUID-11119814、GUID-0499C071、GUID-1F3428EE、GUID-3B5CE55B、GUID-97E271FE、GUID-CA276F71、GUID-0B66770E（`reference/oracle/pro-cobol-26-programmers-guide-ja/`）。
  - Pro\*COBOL 19c E96466-02：2-9/2-10、2-12、2-17 から 2-19、4-18、8-14 から 8-17、14-6。
  - Database Error Messages 9.2 A96525-01、pp. 43-9 と 43-19、11.2 E17766-03、p. 108-15：PCB-00223、PCB-00224、PCB-00403。8.0.5 と 10.2 にもあります。
  - Visual COBOL/ED Messages 12.0、COBCH0348（ovb1742952362934、docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/ から取得）。
  - SE 4.0 SP2 classic/emsynt.htm と utcsin.htm、Object COBOL Developer Suite 4.2 cyadir.htm（CHANGE-MESSAGE）。
  - Visual COBOL 12.0 for VS cpe1742952510998（CP）。
- **探したが見つからなかったもの。**
  - Programmer's Guide 8.0.5、8.1.5、9.2、10.2、11.1、11.2、12.1、12.2、18、19、21、23、26（`reference/oracle/` の PDF のテキスト）：tab、tab stop、2.2.4 以外の area A/B、PCB-。タブについても、領域の境目のマルチバイト文字についても記述はありません。
  - Database Error Messages 12.1、12.2、18、19、21：PCB の章がありません（PCB-00403 は 0 件）。
  - docs.oracle.com/en/error-help/db/pcb-00403/、pcb-00224、pcb-00223：404。ora-01403 は 200 を返すので、PCB のコードがないだけです。
  - Visual COBOL 12.0 for VS の COBSQL のページ（`reference/micro-focus/visual-cobol-12.0-en/` の 13 ページ）：タブの規則はありません。
  - MF のメッセージ一覧：0348 の重大度はありません。
  - 2026-12-22 の Web 検索："Pro*COBOL precompiler tab character source line column" は HP/Compaq COBOL のタブ位置、Actian Ingres ESQL、Sun f77 のタブ形式、MF の 73 から 80 桁目だけでした。"Pro*COBOL PCB-S-00224 ambiguously referenced variable COPY copybook" は IBM のページだけでした。"Pro*COBOL プリコンパイル タブ 全角 コメント EXEC SQL 桁 エラー" は手元の Oracle のガイドだけでした。
- **生成コードがホスト変数をどう書くか（2026-12-22 追記）。** Pro\*COBOL はホスト変数を `CALL "SQLADR" USING <item> IN <group> ...` として渡し、解析した宣言の集団項目で修飾します。
  - バグ 634854（8.0.4/8.0.5 で修正。11.1 の日本語 README、E05740-04、`reference/oracle/pro-cobol-11.1-readme-ja/procobol_readme.htm`；10.1 の日本語 README、ch09.htm）：MODE=ANSI で宣言節が `01 EMP-REC-VARS. 10 EMP-REC.` の下から始まるとき、修正後は `EMP-NAME-LEN IN EMP-NAME` で、宣言節の外の集団項目は入りません。
  - バグ 693570（同じ README）：`01 EMP-REC` に FILLER の集団項目があると `TEST-NUMBER IN EMP-NUMBER IN EMP-REC` が生成され、コンパイルエラーになりました。
  - バグ 631374（8.0.5 の README、`reference/oracle/pro-cobol-1.8-8.0.5-readme/w28.htm`；11.1 の日本語 README）：`01 EMPNAME. 49 EMPNAME-LEN` が `EMPNAME-LEN` と生成されていたのを `EMPNAME-LEN IN EMPNAME` に修正。
  - コンパイラ側：「The complete set of qualifiers for a data-name must not be the same as any partial set of qualifiers for another data-name」（Object COBOL 4.1 LR 2.6.5.1、lrclan.htm；Enterprise Developer 2.1、HRLHLHCLANU045F001；Net Express 5.1 WP1 lhclan.htm）。
  - 推論で、明記はありません：01 レベルのホスト変数は修飾なしで生成される。COPY の登録集の集団項目は修飾の連なりに入らない（GUID-0499C071）。
  - 探したが見つからなかったもの：Programmer's Guide 8.0.5 から 26（生成コードの SQLADR、"generated code"、SQ0001、SQLCTX、qualif、IN/OF。26 の 5.8.1.1 の SQ0001 FILLER リテラルと WHENEVER STOP の注記だけ）；Pro\*COBOL Supplement 1.8 ch1.htm（SQL 側の `:GROUP.ITEM` は完全修飾、8.0.5 から削除）；Getting Started for Windows 10.1 と 10.2；Database Error Messages 9.2 と 11.2（PCB-00223/00224 は COBOL の有効範囲に触れない）；2026-12-22 の Web 検索 "CALL "SQLADR" USING" "IN" Pro*COBOL generated code（Oracle のガイド A58232 ch04、A96109 とそのミラーだけ）。Oracle support はログインが必要で、試していません。

<a id="euc-halfwidth-kana-columns"></a>

## Micro Focus と Pro\*COBOL：桁の中の EUC 半角カタカナ

2026-12-22 に確認（台帳 T0154）。Micro Focus はソース行の桁をバイトで数えます。マニュアルによると、Shift-JIS の半角カタカナは EUC で 2 バイトになり、ソース コードがずれてコンパイルできなくなります。Pro\*COBOL については入力行の単位を示す Oracle のページがなく、そこで `--encoding` のバイトで数えるのは 2026-12-22 のユーザーの決定で、T0139 の間接的な証拠に基づきます（[上記](#procobol-multibyte-columns)を参照）。どちらもバイトで数えれば EUC の半角カタカナは 2 桁となり、二つの数え方が 1 文字を別々の領域に置くことはなくなります。推奨：T0123 の拒否をやめ、バイトで数える。

- **Micro Focus：ページの記述。**
  - FLAGEUC、メッセージ 1092："Source code contains SHIFT-JIS Katakana characters which will not compile on the target machine due to codes expanding to two bytes and moving source code." メッセージ 1090："Alphanumeric literals contain 8-bit Shift-JIS Hankaku Katakana characters which will expand into 16-bit codes on EUC."（Visual COBOL 8.0 for Eclipse on Windows、`HRCDRHCDIRCH`。Visual COBOL 8.0 と 11.0 の日本語版、同じページ ID：「これらの文字は、2 バイトに拡張されてソース コードが変更されるため、ターゲット マシン上でコンパイルされません」）。Messages Reference 12.0：COBCH1090、COBCH1091、COBCH1092（`nlk1742953220937`、`rmb1742953221009`、`oan1742953221084`、タイトルのみ）。
  - 可変長形式："this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters"（Enterprise Developer 2.1、`HRLHLHINTR01U999`。Visual COBOL 11.0 日本語版、同じ ID：「1 バイト文字では最長 250 文字まで、2 バイト文字では最長 125 文字まで」。Object COBOL 4.1 `lrintr.htm`、Server Express 5.1 日本語版 `lhintr.htm`）。上限は 250 バイトです。
  - 自由形式：UTF-8 のソース行の最大長はソースの 256 バイト（Visual COBOL 11.0 日本語版、`HRLHLHINTR01U008`）。
  - 用語集：列位置は "A character position within a print line"、文字位置は "the amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY"（Object COBOL 4.1 `lrglos.htm`、Visual COBOL 11.0 日本語版 `HRLHLHGLOS01` の列位置と文字位置）。用語集が述べているのは印刷行で、ソース行の桁にも同じ単位が当てはまるというのは推論です。
  - 混合定数：「プログラマーは DBCS コードの 2 つのバイトが分割されないようにする責任がある」（Visual COBOL 11.0 日本語版 `HRLHLHDBCS01S015`）。
  - EUC の半角カタカナは「ハイブリッド 2 バイト文字」で、ALPHABET IS には使えない（Visual COBOL 11.0 日本語版 `HRLHLHEDBC0I`）。
  - Object COBOL 4.1 Programmer's Guide 第 7 章（`prnals.htm`）：ツールでの編集とカーソル移動は "are by byte and not by character"、エディターでは "You cannot split DBCS characters across margin boundaries"。
- **Pro\*COBOL。** Bug 1885390（9.2.0 で修正）、11.1（E05740-04）と 10.1 の日本語 README：「SQL文に日本語半角かな文字を使用する場合に、SQLの長さが最大のリテラルより長いと、そのSQL文を保持する充填文字についてPro*COBOLで正しい長さが生成されませんでした」。生成される FILLER の長さ（バイト単位）の話で、入力の桁の話ではありません。ほかは [Pro\*COBOL：桁の中のマルチバイト文字](#procobol-multibyte-columns)を参照。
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

<a id="characters-across-the-end-of-an-area"></a>

## 桁の中で領域の終わりをまたぐ文字、バイト数の分からない文字、UTF-16

2026-12-22 に確認（作業台帳 T0169）。固定形式や可変形式の領域の終わりをまたぐ文字をコンパイラーがどの領域に入れるかも、UTF-16 での桁が何かも、述べるマニュアルはありません。そのため、こうした行を持つプログラムは実行しません（[input.md](input.md#ソースのエンコーディング)）。

- **Micro Focus：記述なし。** 6|7、7|8、72|73 をまたぐ文字、そこでのバイト数の分からない文字、UTF-16 のソースの桁については何も述べていません。ページが述べているのは次のことだけです：
  - DBCS 文字は 2 バイト、2 文字位置です：「250 single-byte or 125 double-byte characters」（Server Express 4.0 SP2 `lhintr.htm`、Visual COBOL 11.0 Variable Format `ErOIdWdzdhiEX9h8JCbgXw`）、「All Double Byte Character Set (DBCS) symbols are two bytes (two characters) long」（COBCH1008、`kqb1742953214043`）。
  - 「It is the programmer's responsibility to ensure that the two halves of a DBCS code do not get separated」。データとリテラルについてです（Server Express 4.0 SP2 `lhdbcs01.htm`、`lhedbc01.htm`、Enterprise Developer 2.1 `HRLHLHDBCS01S011`、`HRLHLHDBCS01S015`、Visual COBOL と Enterprise Developer 3.0 から 11.0 の日本語版 `HRLHLHDBCS01S015`）。
  - DBCS リテラルと N リテラルは「cannot be continued across lines」（Enterprise Developer 2.1 `HRLHLHDBCS01S013`、`HRLHLHDBCS01S012`、Server Express 4.0 SP2 `lhdbcs01.htm`）。
  - COBCH0570（`qfg1742953180060`）：「You do not have sufficient space in area B for SO/SI characters to be inserted for the DBCS items」。B 領域は 72 桁目までバイトで数えます。それをまたぐ文字については何もありません。
  - COBCH1001（`soh1742953213426`）：コンパイラーが解釈できない 7 桁目の文字は空白とみなします。これは 1 文字全体の話で、半分の文字の話ではないので、またぐ文字を受け付ける根拠にはしません。
  - エディターだけ：「You cannot split DBCS characters across margin boundaries」（Object COBOL 4.1 と Server Express 2.0 `prnals.htm`、Server Express 4.0 SP2 日本語版 `classic/prnals.htm`）。
  - `SOURCE-ENCODING` は `UTF16` を取りますが（`GUID-8D8BB85B`、Visual COBOL 3.0 から 11.0）、桁については何も述べていません。Unicode のソース行の唯一の尺度は自由形式の「256 bytes of source when represented in UTF8 encoding」です（Visual COBOL 11.0 と 12.0 Free Format、`XXEVosWDQ2d60fSqs5d3mw`、`qEqyn_rdUHZxTI1S~ofKyA`）。
- **IBM：DBCS の文字列は次の行へ続けられません。** 行のプログラムテキストが終わる 72 桁目もこれに含まれます。そこで分かれた文字をコンパイラーがどう扱うかを述べるページはありません（Enterprise COBOL 6.4 Language Reference、SC27-8713-03）：
  - 12 ページ：「Words formed with DBCS characters cannot be continued across lines.」
  - 48 ページ：「The embedding of DBCS characters in a comment line must be done on a line-by-line basis. Words containing those characters cannot be continued to a following line.」
  - 58 ページ：DBCS 利用者語、DBCS リテラル、DBCS 文字を含むリテラルは継続できません。
  - 117 ページ：「When a comment-entry that is contained on multiple lines uses DBCS characters, shift-out and shift-in characters must be paired on a line.」
  - Programming Guide 6.4 と 4.2：データの分割だけ（「Avoid operations that might split a multibyte character」）で、ソースの桁については何もありません。
- **GnuCOBOL の実測**（cobc 3.2、MSYS2 版、`-std=default`、`mf`、`ibm`、EUC-JP、テ = X'A5C6'）：
  - `DISPLAY 'C'` の後、X'A5' が 72 桁目、X'C6' が 73 桁目：「'?' is not defined」で、コンパイルしません。
  - 同じ位置でリテラルの中、引用符がその後にあるとき：「continuation character expected」。
  - 同じ位置で、継続行に続くリテラルの中：コンパイルでき、リテラルには X'A5' だけが残ります（`YZ` の前の出力は `a5 59 5a`）。Shift_JIS で あ = X'82A0' が 72 桁目と 73 桁目にあるときも同じで、X'82' が残ります（2026-12-22 に実測、台帳 T0177）。
  - X'A5' が 6 桁目、X'C6' が 7 桁目：「invalid indicator '?' at column 7」。
  - 同じ文字が注記行（7 桁目が `*`）の 72 桁目と 73 桁目にあるとき：コンパイルして実行します。
  - 可変形式（`-fformat=variable`）：EUC の半角カタカナ 3 文字（6 バイト）と `*` は注記行になり、Shift_JIS（3 バイト）ではその行はプログラムテキストです。
- **バイト数が分からないもの。** ソースから復号したが、バイトをもう一度知ることができない文字：文字でなかったバイトを表す U+FFFD、EUC-JP の JIS X 0212 の文字（3 バイト。encoding_rs は復号するが符号化しない）、長さの異なるバイト列が表す文字。桁をバイトで数えるとき、その後のテキストの領域が分かりません。
- **探したが見つからなかったもの**（2026-12-22。最初の調査と、作業台帳 T0169 での広げた調査）：
  - ローカルの `reference/micro-focus/` の全 43927 個の `.html` と 9193 個の `.htm`：DBCS、double-byte、multi-byte、UTF と column 72、73、7、8、margin R、area B の近接、split、straddle、cross と column、margin、日本語の 2 バイト、DBCS、全角、日本語 と 72 桁、7 桁目、カラム、列、領域 B の近接。上のエディターの注意と行の長さだけでした。
  - Server Express 4.0 SP2（`https://www.amc.rocketsoftware.co.jp/manuals/SE40SP2/` のローカルコピー）：英語の `lhintr.htm`、`lhdbcs01.htm`、`lhedbc01.htm`、`lhglos01.htm`、日本語の `classic/`（CP932 から変換した 895 ページ）：`atdbcs.htm`、`atedbc.htm`、`prnals.htm`、`emsynt.htm`（メッセージ 0004、0570、0717、0718、1001、1008、1048）、`cyadir.htm`（DBCS、DBCSSOSI、DBCHECK、NCHAR、SOURCEFORMAT）。分かれた文字についての記述はありません。
  - Visual COBOL 10.0 から 12.0 と Enterprise Developer 12.0 の英語版：ソース形式のページ（`VRvo1vP6nBgcvQF_SDO65A`、`hDrIghe8eoQbbYdkD352SA`、`Z51KXvriH2AzFlWb1sNDDg`、`D6XoYVyaifhU7kvFj5Ke4Q`、`Ktk3TfS4OK2hff5Kl6M0Iw`、`ErOIdWdzdhiEX9h8JCbgXw`、`XXEVosWDQ2d60fSqs5d3mw`）、行の継続（`T7mCy8tjreKqZeLecgKgUg`）、用語集、UTF-8 リテラル（`embiVkXp2eYHNBn35gOp7w`）。
  - Enterprise Developer 2.1 英語版の 16 ページの `HRLHLHDBCS01*`、Visual COBOL と Enterprise Developer 3.0 から 11.0 の日本語版：`HRLHLHDBCS01*`、`GUID-8D8BB85B`、`GUID-12D27CD2`、7 桁 または 72 列 を含む指令のページ（`HRCDRHCDIR0X`、`HRCDRHCDIR2S`、`HRCDRHCDIR9J`）、`HRLHLHINTR01U904`、Visual COBOL 11.0 日本語版で DBCS と 分割 の両方を含むページ。
  - Visual COBOL と Enterprise Developer 12.0 のメッセージ（`https://docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<id>.html`）：全 1939 個の COBCH の題名と、ほかの題名の split、column、half、encoding、UTF。COBCH0004、0010、0570、0706、0717、0797、1001、1008、1048 を取得。桁で分かれた文字についてのものはありません。COBCH0570、1001、1008 は `reference/micro-focus/t0169/` に保存。
  - Wayback Machine の Net Express 4.0 `atdbcs.htm`（`https://web.archive.org/web/20041119164413id_/http://supportline.microfocus.com:80/documentation/books/nx40/atdbcs.htm`）：`lhdbcs01.htm` と同じ文。microfocus.com の Net Express 3.1 の `atdbcs.htm` と `atedbc.htm`：404。
  - Visual COBOL 9.0「Specifying character encoding」（`GUID-B456C3FA`）：microfocus.com で 444、Wayback Machine と amc で 404。
  - Web 検索：「Visual COBOL SOURCE-ENCODING directive UTF16 source fixed format columns」、「Micro Focus COBOL DBCS character column 72 split fixed format source」、「docs.rocketsoftware.com Visual COBOL 12.0 SOURCE-ENCODING UTF16」：上のページとコミュニティのスレッドだけ。
  - IBM 6.4 Language Reference で DBCS と column 72、split、across、Area B：上の規則だけ。Programming Guide 6.4 と 4.2。
- **Cobaltite にとっての意味。** `ProgramArea::problems`（crates/cobaltite-cobol）がこうした行を記録し、`run`、`ir`、`compile`、`java` は実行せず、ほかのコマンドは警告を出します。
  - 各方言のメッセージはその方言の根拠だけを挙げます：MF は上のページが述べていないこと（HRLHLHDBCS01S015、`lhdbcs01.htm`、COBCH0570）、IBM は SC27-8713-03 の 12、48、58、117 ページ、cobc の実測は GC だけです（GnuCOBOL は GC だけの根拠です）。
  - Cobaltite が独自の約束で桁を数える場合（全角文字は 2 桁：ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO）、上のページは DBCS コードのバイトの話なので当てはまりません。拒否はこの約束に基づきます。MF、IBM、GC は UTF-8 のバイトでも数えます（[utf8-source-columns](#utf8-source-columns)）。
  - 拒否しないもの：Micro Focus の 1 桁目が `*` の行全体の注記（GUID-66D06BD6）、注記行の 72 桁目、72 桁目をまたぐ U+3000（両側とも空白。そこでリテラルが開いていない、つまり行が閉じていないリテラルを残さず、継続行でもない場合）、後ろが空白だけで、何バイトであっても最後の領域の終わりより前で終わるバイト数不明の文字。
  - FIXED の EXEC SQL ブロックでは、Pro\*COBOL 自身の拒否（oracle.rs）だけをメッセージとして出します。
  - テスト：`characters_across_the_end_of_an_area`、`characters_across_in_copybooks_and_warnings`、`pro_cobol_refuses_a_character_across_an_area_once`、`characters_of_unknown_bytes_in_the_areas`、`fixed_format_in_utf_16`（apps/cobaltite-cli/tests/input.rs）。

<a id="utf8-source-columns"></a>

## MF、IBM、GC での UTF-8 のソースの桁

2026-12-22 に調査し（台帳 T0172）、T0175 で実装しました。ソースが UTF-8 のとき、MF、IBM、GC は固定形式と可変形式の桁を UTF-8 のバイトで数えます。文字数でも表示幅でもありません。そのためバイトが 6|7、7|8、72|73 をまたぐ UTF-8 の文字は、DBCS コードと同じく分かれることになり、拒否します（[input.md](input.md#ソースのエンコーディング)）。

- **Micro Focus：間接的**（◐）。UTF-8 のソースで固定形式の桁の単位を述べるページはありません。ソース行の単位を述べるページはどれもバイトで、そのうち 1 つは UTF-8 についてはっきりそう述べています。用語集と合わせると、Shift_JIS と EUC でバイトを採ったときと同じ程度の根拠です（[euc-halfwidth-kana-columns](#euc-halfwidth-kana-columns)）。
  - 英語版 Visual COBOL 11.0（`XXEVosWDQ2d60fSqs5d3mw`）と 12.0（`qEqyn_rdUHZxTI1S~ofKyA`）の Free Format：「There is no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 256 bytes of source when represented in UTF8 encoding.」日本語版 Visual COBOL と Enterprise Developer 3.0 から 11.0 の `HRLHLHINTR01U008` も、手元の 18 部すべてで同じです。
  - Server Express 4.0 SP2（`lhintr.htm`）と Enterprise Developer 2.1（`HRLHLHINTR01U008`）：「250 single-byte or 125 double-byte characters」で、UTF-8 の文はありません。3.0 より前は UTF-8 のソースが記載されていません（SE 4.0 SP2、SE 5.1、NX 5.1 WS1 では UTF-8 は XML の例と `lhares01.htm` にしか出てきません）。
  - Variable Format（Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`、12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`）：「250 single-byte or 125 double-byte characters」。
  - Visual COBOL 12.0 の用語集（`UlZubuEfG3a7MzmmzMWEYg`）：「column: A character position within a print line or a screen line」、「character position: The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY」。
  - Fixed Format（`_TBm1Hdg69jDh9cV7lKJOA`）：「up to a maximum of 80 columns」で、単位はありません。
  - `SOURCE-ENCODING`（Visual COBOL 11.0 日本語版 `GUID-8D8BB85B`、12.0 英語版 `eY4vVVGe4sV0CftO_viVtA`。`reference/micro-focus/t0172/` に保存）：ANSI、OEM、UTF8、UTF16、UTF16P で、バイト順マークがあればそちらが優先します。桁については何も述べていません。COBOL for Visual Studio Code（`GUID-07A6E876`、保存済み）：「When utf8bom is set, the Compiler will recognise the file encoding as UTF8.」
  - 分かれた文字に最も近い規則は DBCS のもので、DBCS コードの 2 バイトを分けないのはプログラマーの責任です（`HRLHLHDBCS01S015`）。分かれた UTF-8 のバイト列については何もありません。
- **IBM：UTF-8 のコンパイラーについては直接的です。**
  - Enterprise COBOL for z/OS には UTF-8 のソースがありません：「ccsid must be an integer that represents a valid CCSID for an EBCDIC code page」（Programming Guide 6.4、SC27-8714-03、CODEPAGE、353 ページ）。
  - COBOL for Linux on x86 1.2 はロケールのコード ページでコンパイルします：「The code page that is used for compilation is based on the locale setting at compile time」（Programming Guide、SC28-3118-01、201 ページ）。表 20 にコード ページ utf-8 があります（205 ページ）。
  - その Language Reference（SC28-3117-01）は「column: A byte position within a print line or within a reference format line」と定義します（用語集、648 ページ）。Enterprise COBOL と同じです（SC27-8713-03、809 ページ）。マルチバイト文字でできた語は継続できません（12 ページ）。マルチバイト文字を含むリテラルは継続できません（35、48 ページ）。
  - 参考のみ、エディター：IBM LPEX の `useSourceColumns` は既定で Unicode の文字で数え、DBCS/MBCS のソース エンコーディングではバイトで数えます。「to better emulate the editing of host files」のためです（`reference/ibm/t0172/` に保存）。
- **GnuCOBOL、実測**（cobc 3.2.0、MSYS2 ucrt64。`-std=default`、`mf`、`ibm` で同じ結果。注記がなければ固定形式。ソースはバイト順マークのない UTF-8）：

| ケース | 文字で数えると | バイトで数えると | cobc 3.2 |
| --- | --- | --- | --- |
| `DISPLAY 'éééééé'` の後、`'B'` が 68 から 70 文字目 | `B` を表示 | `'B'` は 74 から 76 で無視 | `éééééé` だけ |
| 同じく `'eeeeee'` | `B` を表示 | `B` を表示 | `eeeeeeB` |
| `DISPLAY 'ああ'` と、68 から 70 文字目の `'B'` | 問題なし | `'B` が 72 から：リテラルが閉じない | 「continuation character expected」 |
| あ 8 つと、60 から 62 文字目の `'B'`（Koopa では 68 から 70 桁、バイトでは 76 から 78） | `B` を表示 | 無視 | `B` は表示されない |
| `12345あ`（6 から 8 バイト目） | 標識は空白 | 標識は X'81' | 「invalid indicator at column 7」 |
| `12345é`（6 と 7 バイト目） | 標識は空白 | 標識は X'A9' | 「invalid indicator at column 7」 |
| `123456é`（7 と 8 バイト目） | 標識は é | 標識は X'C3' | 「invalid indicator at column 7」 |
| 71 桁目までのリテラル、72 と 73 バイト目に é、`'YZ'` で継続 | é で終わる | X'C3' で終わる | コンパイルされ、出力は `c3 59 5a` で終わる（先頭バイトだけ） |
| 同じく あ が 72 から 74 バイト目 | あ で終わる | X'E3' で終わる | コンパイルされ、出力は `e3 59 5a` で終わる |
| `*` の注記行で é が 72 をまたぐ | 注記 | 注記 | コンパイルされる |
| `-fformat=variable`、é 6 つと、246 から 248 文字目の `'B'` | `B` を表示 | 250 を超えて無視 | `éééééé` だけ |

- **決定**（PM、2026-12-22）：MF、IBM、GC は UTF-8 のバイトで数えます。6|7、7|8、72|73 で分かれた文字は拒否します。cobc は 72|73 で残ったバイトをそのまま使いますが、GC でも拒否します。Cobaltite は壊れたバイトを実行しません。MF は ◐ のままです。Pro\*COBOL は 11.1 から、UTF-8 の ASCII でない文字を引き続きすべて拒否します。
- **調べたが見つからなかったもの**（2026-12-22）：
  - 手元の `reference/micro-focus/`：日本語版 Visual COBOL 11.0 で UTF-8 と 桁、カラム、列位置、文字位置、72、ソース行、ソース プログラム を含むすべてのページ：リテラル、指令、SQL、`HRCDRHCDIR0X`（72 桁目の $SET、単位なし）、`GUID-03D75585`（UTF-8 のリテラル）だけでした。英語版 Visual COBOL 11.0 と 12.0 の「right margin」、`SOURCE-ENCODING`、「UTF-8 source」：上のページだけです。Enterprise Developer 2.1 から 3.0、Visual COBOL 2.0、3.0、5.0 の手元の写し（部分的なミラー）には `SOURCE-ENCODING` がありません。
  - docs.rocketsoftware.com（マップ `kqSEc7PNreRDjTSXypD2pg`、Windows 用 Visual COBOL 12.0 for Eclipse）：`SOURCE-ENCODING`、`RUNTIME-ENCODING`（`u0hIaEMU1nBpGX6YmomW3A`）、Unicode Support（`dFfHA2nJK4vtE80sl2838g`）、cobutf8（`zUfW~ByOd16aGFjVldmQPg`）、COBOL and character encoding（`nM6RujG6IaVkbN5jmUBHKA`）、UNIX と Windows の character encoding（`Dj5kZykmzhZniJbLUh9saQ`、`K0LZTqpwRuHNAfI1Ls6iZw`）：どれも見つかりましたが、ソースの桁については何も述べていません。
  - docs-be.rocketsoftware.com のバンドル `visualcobol_dg4_80_html`：UTF-8 Data（`GUID-ED574236`、データ項目だけ）。「Specifying character encoding」（`GUID-B456C3FA`）：バンドル 80、90、100 と cabs.microfocus.com で 404。
  - microfocus.com/documentation/visual-cobol/ の VC22、VC23、VC24、VC30、VC40 の `GUID-8D8BB85B`：opentext.com の 404 にリダイレクトされ、Wayback Machine にスナップショットはありません。
  - Web 検索（Visual COBOL の UTF-8 ソース、固定形式、72 桁目、バイト。日本語で 固定形式 72 桁 バイト 全角。2 バイト文字のあるエディターの余白。COBOL for Linux on x86 の UTF-8 の桁）：上のページ以上のものはありません。
  - IBM Enterprise COBOL 6.4 Programming Guide（手元の PDF）：UTF-8 と source、column、compile、ASCII と source、compile、「source ... EBCDIC」：CODEPAGE の 353 ページだけです。ibm.com/docs の `SS7FZ2_1.2.0` の PDF は curl では 403 で、Web の取得で読み、`reference/ibm/` に保存しました。
- **テスト**：`utf8_columns_count_bytes`、`utf8_characters_across_an_area_are_refused`、`pro_cobol_utf8_non_ascii_still_refused_once`（apps/cobaltite-cli/tests/input.rs）、`columns_are_bytes_of_utf8_where_the_dialect_counts_bytes`（apps/cobaltite-cli/tests/format.rs）、`definitions_after_utf8_characters_are_at_the_name`（apps/cobaltite-lsp/tests/server.rs）、`github_30_full_width_characters`（crates/cobaltite-parser/tests/issues.rs）、`source_columns_count_bytes_of_utf_8`（crates/cobaltite-cobol）。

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

<a id="tsql"></a>

## T-SQL：COBOL が OpenESQL を通して呼ぶストアド プロシージャ

2026-12-22 に [T-SQL インタープリター](input.md#t-sql-インタープリター) のために調べました（台帳 T0068）。まだ何も実装していません。OpenESQL のプログラムが T-SQL に触れるのは、ストアド プロシージャの `CALL` か `EXECSP` だけです。単独で呼ぶか、カーソルの問い合わせとして呼びます。返ってくるのは出力パラメーター、戻り状態、結果セット、メッセージです。インタープリターはそのプロシージャの本体を実行し、PL/SQL インタープリターと同じく、中の SQL 文をデータベースか回答に渡します。対象は SQL Server 2017、2019、2022、2025 です。Microsoft Learn の Transact-SQL リファレンスの版であり、Visual COBOL 12.0 の OpenESQL がテストされた版です。

- **OpenESQL が呼ぶもの**（Visual COBOL 12.0、`reference/micro-focus/visual-cobol-12.0-en/`）：
  - `CALL` 形式 1：`[FOR :host_integer] [:result_hvar =] CALL stored_procedure_name [(parameter, ...)]`。パラメーターはリテラル、DECLARE CURSOR（"only with Oracle 8 or later"）、または `[keyword =] :param_hvar [IN | INPUT | INOUT | OUT | OUTPUT]` で、INPUT が "(default)" です。`result_hvar` は "A host variable to receive the procedure or function result" です（iaq1742951816041）。
  - `CALL` 形式 2、`CALL function_name (parm_list) INTO :result_hvar` は "A *ProCOBOL database function" 用で（iaq1742951816041）、SQL Server 用ではありません。
  - `EXECSP` は "is an alternative to the CALL statement and provides backward compatibility with the Rocket Software Embedded SQL Toolkit for Microsoft SQL Server" です。パラメーターはリテラルか `[keyword =] :param_hvar [OUT | OUTPUT]` で、`WITH RECOMPILE` は "Is ignored and has no effect" です（gmc1742952483983）。
  - "If a stored procedure returns one or more result sets, you must first declare it using the DECLARE CURSOR statement"。その後 OPEN と FETCH をします。SQLCODE 100 の後、`GET NEXT RESULT SET` は "makes the next result set available" で、"If additional result sets are not available, GET NEXT RESULT SET returns an SQLCODE of 100 and sets SQLSTATE to 02000" です（qez1742952484255）。次の結果セットがあるときに 0 を返すことは暗に示されているだけで、ページにも例にも書かれていません（yiw1742952217328、qez1742952484255）。DECLARE CURSOR は "A valid stored procedure call which returns a result set" を取ります（vrs1742952484075）。
  - 配列："The stored procedure "sees" one call for each "row" of parameters"（yiw1742952217328）。
  - "stored procedure calls are much less portable between data sources than other OpenESQL statements"（yiw1742952217328）。Net Express 3.0（dbesql.htm、7.12、1998）にも同じ一覧があり、"Return a result" と "Currently OpenESQL supports only a single result set" があります。
  - "For this release, OpenESQL was tested with: ... SQL Server 2017, 2019, 2022, and 2025"（txg1742951277566）。
  - COBOL で書いた SQL CLR ストアド プロシージャ（SPDISPLAY、SQLCLRTRANS など yiw1742952217328 の下のページ）は SQL Server の中の .NET で動きます。T-SQL ではないので対象外です。
- **SQL Server が返すもの**（Microsoft Learn、2026-12-22 に `reference/microsoft/sql-server-tsql/` に取得、`sources.tsv` を参照。ページ ID は URL の中のページ名）：
  - "SQL Server stored procedures have four mechanisms used to return data"：SELECT ごとの結果セット、出力パラメーター、カーソルの出力パラメーター、"an integer return code" です。"Output parameters and return codes are the last items returned to the client by SQL Server; they are not returned to the application until SQLMoreResults returns SQL_NO_DATA." "any Transact-SQL stored procedure that contains an output cursor parameter cannot be called by ODBC applications"（processing-stored-procedure-results、SQL Server Native Client、moniker は 2017 と 2019）。
  - RETURN："Stored procedures can return an integer value to a calling procedure or an application"。"If a procedure tries to return a null value (for example, using RETURN @status when @status is NULL), a warning message is generated and a value of 0 is returned"（return-transact-sql）。この警告が OpenESQL のプログラムにどの SQLSTATE や SQLCODE をもたらすかを示すページはないため、インタープリターは拒否します（下の拒否するものを参照）。
  - メッセージ："PRINT statements cause the SQL statement execution to return SQL_SUCCESS_WITH_INFO, and a subsequent call to SQLGetDiagRec returns a SQLState of 01000. A RAISERROR with a severity of ten or lower behaves the same as PRINT. A RAISERROR with a severity of 11 or higher causes the execute to return SQL_ERROR, and a subsequent call to SQLGetDiagRec returns SQLState 42000."（processing-statements-that-generate-messages、SQL Server Native Client）。OpenESQL の SQLSTATE のページ（fne1742952527671）と合わせると、PRINT は SQLCODE 1、重大度 11 以上の RAISERROR は SQLCODE -10000 です。
  - THROW："When THROW is used to initiate the exception, the severity is always set to 16"。番号は 50,000 から 2,147,483,647 です（throw-transact-sql）。テキストを渡した RAISERROR はエラー 50000 を起こし、"Severity levels from 20 through 25 are considered fatal. If a fatal severity level is encountered, the client connection is terminated" です（raiserror-transact-sql）。
  - TRY...CATCH は "catches all execution errors that have a severity higher than 10 that don't close the database connection" ですが、同じレベルのコンパイル エラーと名前解決のエラーは捕まえません。"Errors trapped by a CATCH block aren't returned to the calling application." ERROR_NUMBER、ERROR_SEVERITY、ERROR_STATE、ERROR_PROCEDURE、ERROR_LINE、ERROR_MESSAGE がエラーを返します（try-catch-transact-sql）。
  - データベースが実行した文のエラーには、ドライバーが番号（SQL_DIAG_NATIVE）と SQL_DIAG_SS_SEVERITY、SQL_DIAG_SS_MSGSTATE、SQL_DIAG_SS_PROCNAME、SQL_DIAG_SS_LINE を返します（SQL Server Native Client の sqlgetdiagfield）。これが ERROR_* の返すものです。
  - 2022 と 2025 についての推論：出力パラメーターが最後に返ること、PRINT（01000）、RAISERROR（42000）、診断フィールドについての上のページは SQL Server Native Client のページで、版の指定は 2017 と 2019 だけです。OpenESQL は 2022 と 2025 でもテストされていますが（txg1742951277566）、この二つの版についてこれらの規則を述べたページは見つかりませんでした。そこでも成り立つというのは推論です。
  - "A local temporary table created in a stored procedure is dropped automatically when the stored procedure is finished. The table can be referenced by any nested stored procedures executed by the stored procedure that created the table. The table can't be referenced by the process that called the stored procedure that created the table."（create-table-transact-sql）。
  - `SELECT @v = ...`："If the SELECT statement returns more than one value, the variable gets the last value that the query returns. If the SELECT statement returns no rows, the variable keeps its current value."（select-local-variable-transact-sql）。
  - EXECUTE："Exceeding the maximum of 32 nesting levels causes the complete calling chain to fail"。"A parameter isn't part of a transaction"。DEFAULT はパラメーターの既定値を渡し、既定値がなければエラーです（execute-transact-sql）。
- **版。**
  - Learn の Transact-SQL リファレンスのページには moniker sql-server-2017、sql-server-ver15（2019）、sql-server-ver16（2022）、sql-server-ver17（2025）があり、新しい要素には "Applies to" の行があります。
  - "To access the online documentation for SQL Server 2005 - 2014, see SQL Server previous versions documentation"、"SQL Server 2014 (12.x) Transact-SQL content is only available offline"（previous-versions-sql-server）。読んだページには SQL Server 2016 の moniker がありません。
  - 各版で加わったもの。その版の "What's new" のページから：

| 版（`kind`） | Learn moniker | 加わった言語要素（ページの記載どおり） |
| --- | --- | --- |
| 2017（`"sqlserver:2017"`） | sql-server-2017 | CONCAT_WS、TRANSLATE、TRIM、STRING_AGG の WITHIN GROUP。グラフ テーブルと MATCH |
| 2019（`"sqlserver:2019"`） | sql-server-ver15 | APPROX_COUNT_DISTINCT。UTF-8 の照合順序。スカラー UDF のインライン化（結果は変わらない） |
| 2022（`"sqlserver:2022"`） | sql-server-ver16 | WINDOW 句、IS [NOT] DISTINCT FROM、DATE_BUCKET、GENERATE_SERIES、FIRST_VALUE と LAST_VALUE の IGNORE/RESPECT NULLS、ISJSON、JSON_PATH_EXISTS、JSON_OBJECT、JSON_ARRAY、APPROX_PERCENTILE_CONT と _DISC、GREATEST、LEAST、DATETRUNC、LEFT_SHIFT、RIGHT_SHIFT、BIT_COUNT、GET_BIT、SET_BIT。既存の関数の新しい引数：STRING_SPLIT の `enable_ordinal`、LTRIM と RTRIM の characters、TRIM の LEADING、TRAILING、BOTH |
| 2025（`"sqlserver:2025"`） | sql-server-ver17 | REGEXP_LIKE、_REPLACE、_SUBSTR、_INSTR、_COUNT、_MATCHES、_SPLIT_TO_TABLE。JSON_OBJECTAGG、JSON_ARRAYAGG、json 型。長さなしの SUBSTRING。DATEADD の bigint。UNISTR、PRODUCT、CURRENT_DATE、EDIT_DISTANCE、EDIT_DISTANCE_SIMILARITY、JARO_WINKLER_DISTANCE と _SIMILARITY、BASE64_ENCODE と _DECODE、`\|\|`。vector 型と関数 |

2022 のページは STRING_SPLIT、LTRIM、RTRIM、TRIM を新機能に挙げていますが、関数そのものはそれ以前からあります（TRIM は 2017 の行）。それぞれのリファレンスのページが "SQL Server 2022 (16.x) and later" としているのは新しい引数だけです（string-split-transact-sql、ltrim-transact-sql、rtrim-transact-sql、trim-transact-sql、2026-12-22 に取得）。版による制限が拒否するのはこれらの引数で、関数ではありません。

- **設計への収まり方**（提案。[input.md](input.md#t-sql-インタープリター) のとおり）：
  - 独自の crate `crates/cobaltite-tsql` で、Transact-SQL リファレンスと SQL Server のエラーに従います。`cobaltite-plsql` のモードではありません。埋め込み SQL の枠組み（ホスト変数、SQLCA、回答）は共有します。
  - `[database] tsql = "database" | "interpreter" | "mock"`。`plsql` と同じです。[ODBC を通したデータベース](input.md#odbc-を通したデータベース) が名前を後回しにしているキーです。`"interpreter"` には `kind = "sqlserver:V"` が要り、V は 2017、2019、2022、2025 のどれかです。それ以外の V、または V なしは、一覧を添えて拒否します。
  - 本体の出どころ：プログラムが `EXEC SQL` で実行する `CREATE PROCEDURE`（PL/SQL と同じくセッションに保持）と、記述ファイルに挙げた T-SQL のファイル（新しいキー `[database] procedures`）です。どちらにもないプロシージャの `CALL` は、`connect` があればデータベースに渡し、なければ拒否します。
  - 本体の SQL 文（SELECT、INSERT、UPDATE、DELETE、MERGE、CREATE TABLE #t、トランザクション）は、`connect` があればデータベースに、なければ回答に渡し、ローカル変数はパラメーターにします。自前の SQL エンジンはありません。
  - インタープリターは上のページの規則を守ります。戻り状態（NULL の RETURN は拒否、下記）、出力パラメーターは最後の結果セットの後、SELECT の結果セットは順に、PRINT と RAISERROR は SQLSTATE 付きの診断として、TRY...CATCH は重大度で、`SELECT @v` は最後の行を保持、一時テーブルはそのプロシージャの終わりに削除、32 レベルです。
  - インデクサーには、COBOL プログラムの先にあるプロシージャの制御フローとデータ フローも渡せます（優先度 1）。データベースがあってもなくても同じです。
- **各結論を固定するテスト**（名前は実装タスクが決めます。各テストはページを名指しします）：
  - `:RC = CALL P(:A IN, :B OUT)` は戻り状態を RC に、出力を B に入れる（iaq1742951816041、return-transact-sql）。
  - `EXECSP P :A, :B OUT` も同じ。`WITH RECOMPILE` は何も変えない（gmc1742952483983）。
  - NULL の `RETURN` は拒否され、メッセージは return-transact-sql と欠けている SQLSTATE を名指しする。
  - `DECLARE C CURSOR FOR CALL P` で、プロシージャに SELECT が二つ：FETCH が 100 まで、`GET NEXT RESULT SET` が 0（暗示、上記を参照）、その後 100 と `02000`（yiw1742952217328、qez1742952484255）。
  - PRINT と重大度 10 の RAISERROR：SQLSTATE 01000、SQLCODE 1。重大度 16 の RAISERROR：42000、SQLCODE -10000、エラー 50000（processing-statements-that-generate-messages、fne1742952527671、raiserror-transact-sql）。
  - BEGIN TRY の中のエラーは ERROR_NUMBER と ERROR_MESSAGE を持って CATCH ブロックへ行く。エラーを起こし直さない CATCH ならプログラムは SQLCODE 0（try-catch-transact-sql）。
  - 複数行に対する `SELECT @v = col` は最後の値、0 行なら元の値を保つ（select-local-variable-transact-sql）。
  - プロシージャで作った `#t` は戻った後にはなく、入れ子のプロシージャからは見える（create-table-transact-sql）。
  - 33 段目の入れ子の EXECUTE は失敗する（execute-transact-sql）。
  - `"sqlserver:2019"` で 2022 の関数、`"sqlserver:2022"` で 2025 の関数を使うと拒否。`"sqlserver:2019"` での STRING_SPLIT の `enable_ordinal` も拒否し、それなしの STRING_SPLIT は実行する（各 what's new のページ、string-split-transact-sql）。
  - `tsql = "interpreter"` で、版なしの `kind = "sqlserver"` や `"sqlserver:2016"` は版の一覧を添えて拒否（previous-versions-sql-server、txg1742951277566）。
  - 同じプログラムを `tsql = "database"` で SQL Server に対して動かした場合とインタープリターで動かした場合で、SQLCA、ホスト変数、結果セットが同じになる。
- **最初から拒否するものと理由：**
  - NULL の RETURN：SQL Server は警告とともに 0 を返しますが（return-transact-sql）、その警告がプログラムにどの SQLSTATE や SQLCODE をもたらすか、OpenESQL がそもそも報告するかを示すページはありません。
  - カーソルの出力パラメーター："cannot be called by ODBC applications"（processing-stored-procedure-results）。
  - `DECLARE CURSOR` で呼んだプロシージャの出力ホスト変数：SQL Server は最後の結果セットの後にしか送らず、OpenESQL がいつホスト変数に入れるかを書いたページがありません（yiw1742952217328 の SQL CLR の注意は SQL CLR だけのものです）。
  - THROW の後の SQLSTATE と、インタープリター自身が起こすエラー（ゼロ除算、変換）の後の SQLSTATE：ドライバーがそれらに返す SQLSTATE を示すページがありません。SQLCODE は -10000 です。重大度が 10 より大きいので、クラスは 01 でも IM でもないからです（fne1742952527671）。PRINT と RAISERROR の SQLSTATE はわかっています（上）。
  - データベースなしでインタープリターが起こしたエラーの後の `SQLERRMC` と `MFSQLMESSAGETEXT`：テキストはドライバーが前に付けるもので始まり、それは例でしか見えません。
  - 重大度 20 から 25 の RAISERROR：接続を閉じます。
  - データベースなしでのテキストの比較と並べ替え（バイナリの照合順序を除く）：結果はデータベースの照合順序で決まり、インタープリターには自前の照合順序がありません。
  - テーブル変数、T-SQL のカーソル（本体の中の DECLARE CURSOR）、データベースなしの動的 SQL（文字列の EXEC、sp_executesql）、SQL CLR プロシージャ：後のユニットで扱い、それまでは拒否します。
  - CALL 形式 2（`INTO`）：Pro\*COBOL の関数で、SQL Server のものではありません（iaq1742951816041）。
- **探して見つからなかったもの。**
  - Visual COBOL 12.0 のストアド プロシージャ、CALL、EXECSP、DECLARE CURSOR、GET NEXT RESULT SET、SQLCA、SQLSTATE と SQLCODE の値のページ：カーソルの CALL の出力パラメーターがいつホスト変数に届くかも、CALL の後に OpenESQL が SQLERRD(3) に何を入れるかも、どのページにもありません。
  - Microsoft Learn：SQL Server のエラー番号から ODBC Driver 17 または 18 for SQL Server の SQLSTATE への対応表は見つかりませんでした。メッセージのページは SQL Server Native Client のページで（moniker は 2017 と 2019 だけ）、Native Client は SQL Server 2022 から削除されています（"What's new in SQL Server 2022"、Platform）。ODBC Driver for SQL Server が別の SQLSTATE を返すと書いたページもありません。
  - SQL Server 2014 以前のアーカイブされた T-SQL リファレンス：オフラインでのみ入手できます（previous-versions-sql-server）。Visual COBOL 12.0 はそれらの版でテストされていないので、ダウンロードしていません。
  - プログラム：このリポジトリのコーパスには、`EXECSP`、`BEGIN TRY`、`RAISERROR` を含む OpenESQL のプログラムがありません（`*.cbl`、`*.cob`、`*.sql`、`*.toml` の `grep`、2026-12-22）。プログラムが実際に使う要素は測っていません。上の範囲はタスクの説明とページに基づきます。

<a id="micro-focus-include-column"></a>

## Micro Focus：++INCLUDE の桁

**2026-12-22 に調査。** 言語リファレンスは `++INCLUDE` を 8 桁目とし、指令 `PANVALET` のページは A 領域または B 領域とします。Cobaltite は文の構文規則である 8 桁目を採り、注記行またはプログラムテキストの行頭で、ほかの桁にある `++INCLUDE` は拒否します。結論：[compatibility.md](compatibility.md) の `LIBRARIAN` と `PANVALET`。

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

**2026-12-22 に調査。** `COMMAND-LINE-LINKAGE` がメイン プログラムに渡すコマンド ラインを `CHARSET"EBCDIC"` で EBCDIC に変換するかどうかを述べたページはありません。Cobaltite はこの場合をプログラムの開始前に拒否します。`run` でもコンパイルしたプログラムでも同じで、パラメーターがなければプログラムは実行します。結論は [compatibility.md](compatibility.md) の `CHARSET"EBCDIC"` にあります。

- COMMAND-LINE-LINKAGE、Visual COBOL 11.0（日本語）の GUID-5C6BEF2F：パラメーター（長さとテキスト）だけで、EBCDIC や CHARSET には触れていません。
- チューナー `command_line_linkage`、Visual COBOL 3.0 から 11.0 と Enterprise Developer 5.0 から 11.0（日本語、すべて `reference/micro-focus/`）の HRRTRHRTCF05：EBCDIC には触れていません。
- CHARSET、Visual COBOL 11.0 の HRCDRHCDIR1T：英数字のデータを受け取るか返すライブラリ ルーチンは EBCDIC では動作しない（そのデータは ASCII である必要がある）とだけあり、コマンド ラインには触れていません。
- Server Express 2.0 の Programmer's Guide to Writing Programs 8.11（`prnals`）：DISPLAY、ACCEPT、システムに渡す名前を変換するとあり、コマンド ラインは挙げていません。
- `ACCEPT … FROM COMMAND-LINE` も `CHARSET"EBCDIC"` では拒否します（`ACCEPT` の拡張で、8.11.2 は EBCDIC のデータではサポートされないとしています）。

<a id="variable-format-column-250"></a>

## 可変形式の行の終わり、IBM のマルチバイト文字を含むリテラル

2026-12-22 に調査（台帳 T0177）。可変形式のプログラムテキストは 250 桁目で終わり、ほかの桁と同じくバイトで数えます（[utf8-source-columns](#utf8-source-columns)）。GnuCOBOL はその後のテキストを無視します。Micro Focus は上限しか示さないので、その後のテキストは拒否します。IBM には可変形式がありません。別に、IBM はマルチバイト文字を含むリテラルの継続を認めません。

- **Micro Focus：上限だけ。**
  - "The only difference from fixed format is that the B area has no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters"（Enterprise Developer 2.1、`HRLHLHINTR01U999`。Enterprise Developer 2.1 から 11.0 の日本語版も同じ。Visual COBOL 11.0 `ErOIdWdzdhiEX9h8JCbgXw`、12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`）。
  - 250 桁目より後のテキストをコンパイラーがどう扱うか（切る、エラー、読み続ける）を述べるページは見つかりませんでした。
- **IBM：可変形式なし。** 参照形式は固定形式（B 領域は 72 桁目まで）か拡張形式（B 領域は 252 桁目まで）で、`SRCFORMAT` で選びます（COBOL for Linux on x86 1.2、SC28-3117-01、45 ページ）。Cobaltite の VARIABLE は Micro Focus の形式で、拡張形式はサポートしないので、IBM 方言では 250 桁目より後のテキストを拒否します。
- **IBM：継続するリテラル。** "The following items cannot be continued: Multibyte user-defined words; DBCS literals; Alphanumeric literals containing multibyte characters; National literals containing multibyte characters"。16 進表記のリテラルは継続できます（SC28-3117-01、48 ページ。日本語リテラルは 35 ページも）。Enterprise COBOL 6.4 は DBCS 文字について同じことを述べます（SC27-8713-03、58 ページ）。
- **Micro Focus：継続する DBCS リテラル。** N リテラルは "can not be split over two lines"（`HRLHLHDBCS01S012`）、DBCS リテラルは "cannot be continued across lines"（`HRLHLHDBCS01S013`。Enterprise Developer 2.1。Visual COBOL 3.0 から 11.0 の日本語のページも同じ：「N 定数を複数行にわたって続けることはできない」、「複数行にわたって DBCS 定数を記述することはできない」）。混合リテラルは継続できます："A mixed literal cannot be continued across lines. This restriction has been removed"（`HRLHLHDBCS01S015`）。そのとおり拒否します。間の空白行はリテラルを終わらせません（IBM："A blank line can be anywhere in a program"、SC28-3117-01、51 ページ）。
- **GnuCOBOL、実測**（cobc 3.2.0、MSYS2 ucrt64、`-fformat=variable`、注記がなければソースは UTF-8）：

| 場合 | cobc 3.2 |
| --- | --- |
| `DISPLAY 'A'` と 248 から 250 桁目の `'B'`（250 バイトの行） | `AB` を表示 |
| 同じく `'B'` が 251 から 253 桁目 | `A` を表示：無視。`-std=mf`、`-std=ibm` も同じ |
| `'B'` が 249 から 251 桁目 | "continuation character expected"：リテラルが 250 桁目で閉じていない |
| 250 桁目の `X` | "'X' cannot be used here"：250 桁目はプログラムテキスト |
| 250 から 252 バイト目の あ | バイト X'E3' について "... is not defined"：最初のバイトが残る |
| 249 桁目までのリテラル、250 と 251 バイト目の é、`'YZ'` で継続 | コンパイルできる。出力の末尾は `c3 59 5a`（`-std=mf`、`ibm` も同じ） |
| 同じく Shift_JIS の あ（X'82A0'） | コンパイルできる。出力の末尾は `82 59 5a` |
| 250 桁目より後にテキストがある注記行（7 桁目が `*`） | コンパイルできる |

- **決定**：GC は cobc と同じく 250 桁目より後のテキストを無視します。MF、IBM とその他の方言は、注記行以外の行のそこにある空白でないテキストを拒否します。250 桁目をまたぐ文字はすべての方言で拒否し、GC でも cobc が壊れたバイトを残すので拒否します。Pro\*COBOL は自身のメッセージ（IRECLEN）のままです。IBM 方言では、符号化で 2 バイト以上の文字を含むリテラルを継続する継続行を拒否します。
- **探して見つからなかったもの**（2026-12-22）：
  - ローカルの `reference/micro-focus/`（Enterprise Developer 2.1 から 12.0、Visual COBOL 2.0 から 12.0、英語と日本語）："250 single-byte"、「最長 250」：`HRLHLHINTR01U999` と `HRLHLHINTR01U008` だけ。"too long"、"exceed"：COBSQL（CSQL-F-046、コマンド行）と OpenESQL（COBDB0101、COBDB0119）のメッセージ、サンプル プログラムだけで、ソース行のものはありません。
- **テスト**：`variable_format_ends_at_column_250`、`ibm_literals_with_multibyte_characters_are_not_continued`、`characters_of_unknown_bytes_in_variable_format`、`utf8_characters_across_an_area_are_refused`（apps/cobaltite-cli/tests/input.rs）。


<a id="cobsql-comp-items"></a>

## Micro Focus COBSQL：Oracle での COMP、COMP-4、BINARY の項目

**2026-12-22 に調査（台帳 T0185）。** 2 進項目の COMP-5 への変換を実装できるほど正確に書いたページはありません。どの項目、どの節を、どのプログラムが変換するかでページの記述が食い違っています。ただしどれも USAGE COMP、COMP-4、BINARY に限っているので、COBSQL のプログラムの拒否はそうした項目を持つプログラムに狭められます。結論：[compatibility.md](compatibility.md#cobsql-comp-items)。

- **読んだもの、ローカルの `reference/`**（すべて既存、ダウンロードなし）：
  - MAKESYN、fcx1742952535182（Enterprise Developer 11.0 と 12.0、英語）と HRDBRHCSQL09（Visual COBOL 3.0、英語）：MAKESYN では Declare Section の COMP と COMP-4、MAKESYN も NOMAKESYN もないときは「all variables in Working-Storage defined as COMP or COMP-4」が COMP-5 になる。「Default: None」。
  - KEEPCOMP、vue1742952535100（Enterprise Developer 11.0）と GUID-180AA399（Visual COBOL 3.0）：「Maintains all COMP variables as COMP when the Oracle Pro*COBOL COMP5=yes directive is specified」。MAKESYN より優先。
  - Migration and Development、wsr1742952511382（Visual COBOL 12.0）：DECLARE_SECTION=NO では「Oracle converts all COMP, BINARY or COMP-4 data items to COMP-5」。DECLARE_SECTION=YES、MODE=ANSI、または COMP5=NO と MAKESYN で Declare Section に限られる。x86 では NOMAKESYN による COMP のホスト変数は「incompatible with the native byte order expected by Oracle」。
  - Oracle Considerations、znh1742952511316（Visual COBOL 12.0）：BINARY のホスト変数は COMP として扱われ、「converted to COMP-5 when the Pro*Cobol comp5=yes option is used」。
  - PREPROCESS(cobsql)、qfm1742952511753（Enterprise Developer 12.0）：END-C と ENDP の間に `comp5=yes` を書く例だけで、COBSQL が Pro\*COBOL にどの COMP5 の値を渡すかの記述はない。
  - Server Express 4.0 SP2 の `dbcsql.htm`（と `classic/dbcsql.htm`）：MAKESYN は「Converts all COMP host variables to COMP-5 host variables. If neither MAKESYN nor NOMAKESYN is set (the default), all variables (not just host variables) defined as COMP or COMP-4 are converted to COMP-5」だが、同じページに「Default: NOMAKESYN」。sqlca.cob、oraca.cob、sqlda.cob は COMP の項目を持ち、comp5=yes では MAKESYN が SQLCA を変換する。トラブルシューティングの「COMP/COMP-5 Conflicts」はベンダーの文書を見よとだけ言う。
  - Net Express 3.0 から 5.0、Server Express 2.0 と 5.1 の `dbcsql.htm`：「if MAKESYN is not set, … all variables (not just host variables) are converted from COMP to COMP-5」。節の指定はない。
  - Object COBOL 4.1 の `fhorac.htm`（Oracle 7）：「If the original source has host variables defined as COMP, the Pro*Cobol option of comp5=no should be used. If comp5=yes is used when host variables are defined as COMP, COBSQL cannot process the program correctly.」 後のマニュアルは逆のことを言っており、そちらが優先する。
  - Pro\*COBOL Getting Started for Windows 10.2（A96113-04、2-2）：COMP-5=yes は「All COMP data items (if they are potential host variables)」を変換し、COMP-5=no は「ignores COMP-5 host variables」、「Precompiled files generally do not run on Intel platforms」。回避策は `MAKESYN "COMP-5" = "COMP"`。
  - Pro\*COBOL Developer's Guide 26ai（G44201-03）、F.1：COBSQL では「The MAKEYSYN directive is provided automatically」。F.1.2：「MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)」、そのため `MAKESYN "COMP-5" = "COMP"`。
- **どれにも書かれていないこと：** 変換が Linkage、File、Local-Storage Section と Pro\*COBOL が開かないコピーファイルに及ぶか。COBSQL と Pro\*COBOL のどちらが変換するか。指定がないとき COBSQL がどの COMP5 の値を渡すか。Server Express 4.0 SP2 のページの二つの既定値のどちらが正しいか。COMP-5、COMP-X やほかの用途を変換するページはない。
- **探して見つからなかったもの：** `reference/micro-focus/` 全体（Enterprise Developer 2.1 から 12.0、Net Express 3.0 から 5.1、Object COBOL 4.1、Server Express 2.0）で `comp5=yes`：上のページとその写しだけ。`reference/` に Server Express 4.0 SP2 のページがあるので、amc.rocketsoftware.co.jp のミラーは不要だった。

<a id="mf-dollar-column"></a>

## Micro Focus：指令行の `$` の桁

**2026-12-22 に調査（台帳 T0182）。** 見つかった Micro Focus のページはすべて、`$SET`、`$IF`、`$ELSE`、`$END`、`$DISPLAY` の `$` を固定形式（と可変形式）では 7 桁目、自由形式では 1 桁目に置いています。それ以外の位置の `$` をコンパイラがどう扱うかを述べたページはありません。Cobaltite は MF ではこの行を拒否し、GC では固定形式と可変形式で cobc 3.2 と同じく読みます。自由形式で字下げした行は、これまでどおり指令ではありません。Koopa のテスト（自由形式の `Directives.stage` の `-[ $display ...]`）や `EXEC SQL` ブロック内の PL/SQL の `$` 行と同じ扱いで、ブロックの外ではどの方言でも拒否されます。結論は [input.md](input.md#micro-focus-の指令)。

- `$SET`：「the $ character must be in column 7」（HHBUCHCOMP08、日本語版 Visual COBOL 8.0、11.0、Enterprise Developer 2.3）。固定形式では「place the $SET statement in column 7 on the first line of the program」（COBSQL、Visual COBOL 12.0 の vpw1742952351254）。
- 条件付きコンパイル：「a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source」（Enterprise Developer 2.1 の HRLHLHCOMP0J、Visual COBOL 11.0 の dWJcfTu5q8~Ds0KaT3rEyw、Visual COBOL 12.0 の AKAY0qIL~GWOgN13Eu~kiQ、Net Express 5.1 WP1 と Server Express 5.1 WP2 の `lhcomp0j`、Net Express 3.0 と Object COBOL 4.1 の `lrcomp`。後者は IF、ELSE、END のみ）。
- 自由形式：1 桁目が標識領域で、`$` は「special line (for example, directive, conditional compilation)」を表します（Free Format、Visual COBOL 12.0 の qEqyn_rdUHZxTI1S~ofKyA）。字下げした `$` はどの一覧にもありません。
- 可変形式：領域は固定形式と同じです（Visual COBOL 12.0 の OBGYGeKWSP4ZyaeXvNcpBQ）。
- 記述なし：Object COBOL 4.1 の `cyadir`（`$SET` の指令は「must not exceed column 72」とあるだけで `$` には触れない）。SOURCETABSTOP（HRCDRHCDIRCE）はタブを展開するだけなので、既定値 8 では `$` の前のタブで 9 桁目になります。
- GnuCOBOL、cobc 3.2 を `-std=default` と `-std=mf` で実測：`$` が 8 桁目や 12 桁目、タブの後、自由形式で字下げした `$SET`、`$IF`/`$ELSE`/`$END`、`$DISPLAY` はすべて受理され実行されます（12 桁目の `$SET CONSTANT` で `$IF ... DEFINED` が成立し、`$DISPLAY` は文字列を出力）。行の中でほかの文字の後にある `$DISPLAY` は「invalid symbol '$'」です。
- `EXEC SQL` ブロックの中では、プリコンパイラが何であれ、字下げした `$` 行は拒否しません。Micro Focus では、自由形式で 1 桁目が `*`、`/`、`D`、`$` 以外の行は「normal source line」（qEqyn_rdUHZxTI1S~ofKyA）なので、SQL プリプロセッサに渡る文のテキストです。cobc 3.2 は `EXEC SQL` をコンパイルしない（構文エラー、実測。その中の PL/SQL の `$IF` も「invalid IF directive」とする）ので、GnuCOBOL ではプリコンパイラが先にブロックを処理します。このブロックの外で GC の字下げした指令を読むことは未解決です（todo.md）。
- 途中で見つけたもの：1 から 6 桁目に一連番号がある `$IF` が分岐を開かず、両方の分岐がコンパイルされていました。また、指令の前でタブ位置まで埋めたタブにより、行末がもう一度プログラムテキストとして読まれていました。どちらも修正済みで、テストは `mf_dollar_column` です。

<a id="mf-comp5-value-storage"></a>

## Micro Focus：COMP-5 と COMP-X で PICTURE を超える VALUE

**2026-12-22 調査（台帳 T0191、T0192）。** COMP-5 と COMP-X の VALUE は PICTURE ではなく記憶域で制限されます：`PIC 9(4) COMP-5 VALUE H"8AE9"` は 35561 です。COMP、BINARY、COMP-3、DISPLAY は PICTURE の制限のままです。結論：[semantic-rules.md](semantic-rules.md)（`comp-5 = "wraps"`）。

- `reference/micro-focus/enterprise-developer-2.1-en/` と `enterprise-developer-11.0-ja/`：HRLHLHCLANU943（記憶域が COMP-5 と COMP-X を制限し、"not affected by the TRUNC, COMP, and ALIGN Compiler directives"。H の値はマシンのバイト順に並ぶ数）、HRLHLHCLANU014F002（H"nn" 数字定数）、HRLHLHPDF40R（VALUE は "the range of values indicated by the PICTURE clause or the USAGE clause" の中で、ゼロでない桁の切り捨てはしない）。
- `visual-cobol-11.0-en/`：x8Z6XLzodKj7q_Fs5M9XZQ（VALUE 句、同じ規則）。oeQ~lmEDunT01ly3h64sHA（別の方言の書式規則）と tGuHT1MntqOzDg9S7O22DA（Report Section の VALUE）は "PICTURE clause" とだけ言う。NwOth74Esi1T1AIdlMUCvg は ACUCOBOL の USAGE のページで、MF ネイティブではない。
- `visual-cobol-11.0-ja/`：HRCDRHCDIR73（TRUNC が挙げるのは COMP、BINARY、COMP-4 だけ）と HRCDRHCDIR20（COMP-5"2"）。
- COMP-X で 9 の数を超える VALUE の例：`server-express-4.0-sp2/uiadis.htm`（`pic 9(2) comp-x value 126`）、`uisckb.htm`（`pic 99 comp-x value 255`）、`object-cobol-4.1/` にも同じもの。Visual COBOL と Enterprise Developer のフォルダーにはそのような例がなく、H の VALUE を持つ COMP-5 の例はどのフォルダーにもない。
- コンパイラーメッセージ（`vcedmessages-12.0-en/`、VC 3.0–11.0 ja の COBCH*.html、SE 4.0 SP2 のエラーページ）：PICTURE を超える VALUE についてのメッセージはない。

<a id="mf-dbcs-strictness"></a>

## Micro Focus DBCS"3"：PIC N の VALUE、英数字項目への MOVE、比較

**2026-12-22 に調査（台帳 T0190、T0193）。** 指令 `DBCS` のもとでは、DBCS 項目の `VALUE` に引用符で囲んだ定数を書くことも、DBCS 項目を英数字項目と比較することもマニュアルが禁じており、どちらも拒否のままです。DBCS 項目をより長い英数字項目に転記する場合はページ同士が矛盾しますが、`NODBSPACE` では DBCS の空白が 1 バイトの空白 2 個なので、x"20" で埋めます。結論は [compatibility.md](compatibility.md#micro-focus-の国別項目と-dbcs-項目)。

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

**2026-12-22 に調査（台帳 T0209、T0211）。** HOSTARITHMETIC の 10 進ターゲット、TRUNC の 2 進ターゲット、バイトに収まる NOTRUNC の 2 進項目・COMP-X・COMP-5 を除き、値は未定義です。それ以外の場合、実行はプログラムを終えます（[semantic-rules.md](semantic-rules.md#micro-focus)）。

- `reference/micro-focus/`：Net Express 3.0、3.1、4.0、5.1 WrapPack 1、Mainframe Express 2.5 SP1 と 3.0、Enterprise Developer 2.1（英語）と 3.0 から 11.0（日本語）、Visual COBOL 8.0 と 11.0（日本語）と 11.0（英語）の言語リファレンスのサイズエラーのページは、どれも "undefined" です（yaGIFm~isanvDJYFRzN45g、HRLHLHPDF60TU902、Net Express 3.0 の lrpdf6 10.1.5.2.1）。
- 切り捨ての表（e_tGrNvvqQi1SuyfwFUsHw、HRLHLHCLANU940）：Net Express 3.0 から 4.0、Mainframe Express 2.5 SP1、Enterprise Developer 2.1 から 2.3（日本語、HRLHLHCLAN01）は NOTRUNC の "ADD 250" に 7 を示し、Net Express 5.0 以降、Mainframe Express 3.0、Enterprise Developer 2.1（英語）と 3.0 から 11.0（日本語）、Visual COBOL 11.0 は "undefined results" です。新しいマニュアルが優先です。
- TRUNC：HRCDRHCDIR73 と Server Express 4.0 SP2 の cyadir：パラメーターなしの TRUNC は 10 進でピクチャに切り捨て、TRUNC"ANSI" では ON SIZE ERROR のない算術文の結果は予測できません。
- COMP-X と COMP-5：gor1gbCfj_mv7KpGDb7mTQ（HRLHLHCLANU943）：記憶域で制限され、9 の数がサイズエラーを決めるのは ON SIZE ERROR か NOT ON SIZE ERROR があるときだけです。
- DISPLAY、COMP-3、COMP-6、浮動小数点、`**`、関数、31 桁以外での HOSTARITHMETIC：HRCDRHCDIR8C と Server Express 4.0 SP2 の cyadir のほかにはありません。
- **見つからなかったもの：** 浮動小数点のオーバーフロー後の値（全バージョンの言語リファレンス、Object COBOL 4.1 と Server Express 2.0 のメッセージ、cyadir）、COMP 指令がオーバーフローで何をするか（"defined (but nonstandard)" とだけある。Object COBOL 4.1 の cyadir、Visual COBOL 11.0 の HRCDRHCDIR1Z）。
- ほかの方言：Enterprise COBOL 6.4 言語リファレンスの SIZE ERROR phrases（296 ページ）"truncation rules apply"、RM/COBOL 12 言語リファレンス 202 ページ "The values of resultant identifiers for which a size error condition exists are undefined"、cobc 3.2 `-std=default` を 2026-12-22 に実測（GC-run.toml）。
- Web は不要でした：参照フォルダーには英語の Visual COBOL 11.0 がすでにあります（docs.rocketsoftware.com の map OVpiPhSQG8bK1nXYQiBpzg）。

<a id="not-on-size-error-alone"></a>
## ON SIZE ERROR なしの NOT ON SIZE ERROR（2026-12-22、T0220）

NOT ON SIZE ERROR だけのときターゲットを変えないかどうかは方言で異なります：ISO1985、IBM、GnuCOBOL は変えず、Micro Focus（`COMP-5` と `COMP-X` のターゲットを除く）と RM/COBOL は句がないときと同じです。規則は `run.not-on-size-error-alone` です。IBM は T0220 で当初切り捨てと読みましたが、[下記](#not-on-size-error-alone-ibm)を参照。

- ANSI X3.23-1985（FIPS PUB 21-2）6.4.2、VI-68：「If the ON SIZE ERROR phrase is not specified and a size error condition exists ... the values of the affected resultant identifiers are undefined. ... the NOT ON SIZE ERROR phrase, if specified, is ignored.」VI-67：ON SIZE ERROR があれば「the values of the affected resultant identifiers remain unchanged」。IV-37 は「SIZE ERROR or NOT ON SIZE ERROR phrase」を条件句に挙げます。
- ISO/IEC FCD 1989:2001（COBOL 2002 草案）附属書 D.1 第 17 項、824 ページ：「If a SIZE ERROR phrase is not specified and a NOT SIZE ERROR phrase is specified, checking for the size error condition is done. Justification: In the previous COBOL standard, the rules ... were not clear. ... Most implementors interpreted the rules to have size error checking done when NOT SIZE ERROR was specified and SIZE ERROR was not.」そのため 14.8.4 の規則 1-2（407 ページ）でターゲットは変わらず、規則 3b で NOT 句は飛ばされ、FLAG-85 g)（52 ページ）はそのような文を指摘します。
- ISO/IEC 1989:20xx CD 1.2（2009、COBOL 2014 草案）14.7.4、430-431 ページ：「specified」と「not specified」（EC-SIZE）だけで、規則 3b と FLAG-85 NOT SIZE はなくなっています。ここの方言には不要です。
- NIST NC170A の MPY-TEST-F2-23（ANSI 参照「V1-67 6.4.2」）：NOT ON SIZE ERROR だけの MULTIPLY 999999 BY 999999 GIVING で 2 桁のターゲットが 0（前の値。切り捨てなら 01）であること、句が実行されないことを期待します。NC106A、NC171A から NC173A、NC175A から NC177A、NC202A、NC253A も同じで、「no-phrase」ではこの 10 本が失敗します。
- Micro Focus Visual COBOL 11.0 言語リファレンス：「ON SIZE ERROR Phrase Not Specified」（yaGIFm~isanvDJYFRzN45g）は未定義で「the NOT ON SIZE phrase, if specified, is ignored」。「ON SIZE ERROR Phrase Specified」（X~izEPBZ_fizqEGvwTzZCw）は「If a size error condition occurs, any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is specified」。V6~82dbDQqwsEQvtWxh6_A と KzS1vKYA3GXq1GkgcvzoqQ に追加はありません。Object COBOL 4.1 lrpdf6.htm 10.1.5.2.1-2（s026、s027）、Net Express 3.0、Mainframe Express 3.0 も同じ文です。
- Micro Focus の例外、「COMPUTATIONAL-X and COMPUTATIONAL-5 Formats」（gor1gbCfj_mv7KpGDb7mTQ、Server Express 4.0 SP2 の lhclan.htm s043）：「When either clause is present, only arithmetic results falling within this range, that is, not causing a size error, are stored.」
- IBM Enterprise COBOL 6.4 言語リファレンス（SC27-8713-03）SIZE ERROR phrases、296-297 ページ：ON SIZE ERROR がなければ「truncation rules apply」で、NOT だけでサイズエラーのときの記述はありません。Programming Guide 6.4 の 34 ページも同じで、COBOL for OS/390 & VM 2.2、COBOL/VSE 1.1、COBOL for Linux x86 1.2 にも記述がありません。ILE COBOL（IBM i 7.3、SC09-2539-09）252 ページは ANSI と同じ書き方です。 この文は SIZE ERROR 句がまったくない文のためのもので、NOT ON SIZE ERROR だけのとき IBM はターゲットを変えません（NISTIR 5510 2.7.1、[下記](#not-on-size-error-alone-ibm)）。
- RM/COBOL 言語リファレンスマニュアル第 2 版（バージョン 12）202 ページ：未定義で「the NOT SIZE ERROR phrase, if specified, is ignored」。
- GnuCOBOL 3.2 の実測：NOT ON SIZE ERROR だけの MULTIPLY 999999 BY 999999 GIVING T PIC 99 と ADD 999999 TO U PIC 99 は 00 を保ち句を飛ばします。句がなければ 01 と 99 です。`-std=default`、`cobol85`、`cobol2002`、`cobol2014`、`ibm`、`mf`、`rm` とも同じです。
- **調べたが追加なし：** Visual COBOL 11.0 の ADD、COMPUTE、DIVIDE、MULTIPLY、SUBTRACT のページ（句のページへのリンクだけ）、手元の Visual COBOL 12.0 と Enterprise Developer 12.0 のマニュアル、Server Express 4.0 SP2 の cyadir（日本語）、Enterprise COBOL 6.4 Migration Guide、docs.rocketsoftware.com の map kqSEc7PNreRDjTSXypD2pg、nB056o8QN_tlVXpGJ0JQxA、zDdr5T1zcWtSWe2Dz9ygsA（404）。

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
- Found on the way (for the other NCHAR rules, decided in T0212):
  - Literals: Net Express 5.1 WP1 (`lhedbc01.htm` "NCHAR Literals", "Figurative Constants") makes a quoted literal of DBCS characters only, and ZERO, HIGH-VALUE, LOW-VALUE and QUOTE (with Shift JIS and EUC values; SE 5.0 ja footnotes: SPACE affected by DBSPACE, QUOTE by APOST), NCHAR literals. Visual COBOL 11.0 ja `HRLHLHEDBC01S010` sends the literals of the NCHAR chapter to the DBCS chapter: `HRLHLHDBCS01S015` (a literal with DBCS characters is alphanumeric) and `HRLHLHDBCS01U777` (only SPACE is a DBCS literal). Refused where the two differ.
  - IS JAPANESE: Net Express 5.1 WP1 `lhedbc0u.htm`: "valid single-byte Katakana or double-byte characters, or ... all spaces"; Visual COBOL 11.0 ja `HRLHLHEDBC0U`: double-byte Japanese characters or half-width katakana, no spaces. Which pairs are "valid" is in neither.
  - ACCEPT format 1 (`HRLHLHEDBC0V`): no conversion, and for NCHAR-EDITED no validation or justification; the padding of a shorter line is not told.

<a id="procobol-cwh-prefetch-cobsql-twice"></a>

## Pro*COBOL：第 14 章のオプション、CWH_SQL99、PREFETCH の範囲、PREPROCESS(cobsql) とほかの場所の両方にあるオプション

2026-12-22 に [input.md](input.md#procobol-のオプション) のために調べました（台帳 T0201、T0203、T0202）。ガイドは `reference/oracle` の Programmer's Guide 8.0.5 から 23 と Developer's Guide 26（G44201-03）で、pdftotext で読みました。

- **第 14 章のオプション。** 各ガイドの Table 14-2 と、26 の 14.8.1 から 14.8.60 のページ。表にある名前はすべて `cobaltite_rules::oracle`（`OPTIONS`）で決めています。どの表にもほかの名前はありません。26 の 14.3（10.2 の 14-3、8.0.5 も同じ）は「unless the abbreviation is ambiguous」で名前の省略を認め、YES か NO をとるオプションには TRUE か FALSE、1 か 0 も認めます。この文は調べたすべてのガイドにあります（8.0.5、8.1.5、8.1.6、9.0、9.2、10.1、10.2、11.1、11.2、12.1、12.2、18、19、20、21、23、26 の `pdftotext`、Precompilers 1.8 の `ch06.htm`）。欠けているリリースはありません（2026-12-22）。各オプションのリリースは、その構文が最初に載るガイドです。CHARSET_PICX と CHARSET_PICN は 10.2、DB2_ARRAY、FILE_ID、IMPLICIT_SVPT、MAX_ROW_INSERT、OUTLINE、OUTLNPREFIX、PICN_ENDIAN、RUNOUTLINE、STMT_CACHE は 11.1、CWH_SQL99 は 11.2、PLAN_ のオプションは 12.1 です。
- **調べたが見つからなかったもの。** HOST=COB74 が「COB74 refers to the 1974 version」のほかに何を変えるか（26、14.8.21。8.0.5 から 26 のどこにもない）。PREFETCH のオプションのページにある最大値（どのガイドにもない）。DBMS=NATIVE で MODE=ORACLE のときのホスト表の切り捨て、26 の 7.4.6 以外（ない）。
- **CWH_SQL99。** 11.2 から 26 にだけあります。11.2 What's New xxvii（「By default, CWH_SQL99, is set to YES and held cursors are closed after ROLLBACK. Set CWH_SQL99 to NO for backward compatible behavior」）、Table 14-2 と E-18 DECLARE CURSOR、26 の Table 14-2 と E.14 です。オプションのページはどのガイドにもなく、Table 14-2 にアスタリスクはなく、E-18 は「command-line option」と呼びます。11.1 以前にはありません。
- **PREFETCH。** 8.0.5 にはなく、8.1.3 で加わりました（9.2、xli；8.1.5、A-2）。8.1.5 から 10.2 では第 5 章に 0 から 9999 とする節が 1 つです（8.1.5、5-20；9.2、5-18；10.2、5-13）。11.1 以降はスクロール可能カーソルの下に 0 から 65535 とする 2 つ目の節があり（11.1、5-16；26、5.6.3）、1 つ目の節（11.1、5-13；26、5.5.9）と並びます。日本語の 11.1（pco05sql.htm）と 26（LNPCB370、LNPCB378）も同じ組です。オプションのページはどのガイドでも範囲を示しません（8.1.5、14-36；10.2、14-26；11.1、14-29；26、14.8.50）。Pro\*C/C++ 9.2（pc_10opt.htm）は 0 から 65535 としますが、別の製品です。
- **PREPROCESS(cobsql) とほかの場所の両方にあるオプション。** Enterprise Developer 11.0 の qfm1742952511753 と「cobsql」を含むページ（55 ページ）、1 か所に置くよう勧めるだけの Visual COBOL 12.0 の vpw1742952351254、COBSQL 自身の読む順序を定める Server Express 4.0 SP2（日本語）、Net Express 5.0、Server Express 5.1 の dbcsql.htm、レベルの順序を定める Pro\*COBOL 26 の 14.3.1、ウェブ検索 1 回（Visual COBOL 4.0 から 7.0 と Enterprise Developer 4.0 の BKDBDBCSQLS005、Oracle 9.2 と 10g の pco14opt）。同じオプションが 2 回与えられたときにどちらが効くかを述べるものはありません。
<a id="mf-directive-audit-2026-12-22"></a>

## Micro Focus：指令の拒否の再監査（2026-12-22）

監査 T0198 と T0199 は、拒否している Micro Focus の各指令をそのページと照合しました。その結論は T0204 で取り入れました（[compatibility.md](compatibility.md)、「拒否の再監査」）。以下は調べた場所とその答えです。

- Visual COBOL 12.0 の CHECKDIV、Z6vC1BSsRIsd7rmAXRBZ4A（docs.rocketsoftware.com、map kqSEc7PNreRDjTSXypD2pg。2026-12-22 に取得し、`reference/micro-focus/visual-cobol-12.0-en/` にあります）：CHECKDIV、`"ANSI"`、`"ISO2002"` ではゼロによる除算は「未定義の結果で続行」し、NOCHECKDIV では「動作は未定義」です。`"ILZERO"` は「JVM COBOL コードにコンパイルする場合」だけです。`$SET: Initial`。
- CURRENCY-SIGN：Visual COBOL 11.0 の HRCDRHCDIR2B は「有効な PICTURE 句の記号」を禁じますが、列挙していません。ここでは CURRENCY SIGN 句の一覧、すなわち Visual COBOL 11.0（英語）の SPECIAL-NAMES、UzGKIpm87v9hkZzljl_NVA を採り、方言によって変わる部分（`C`、`L`、`R`、小文字）は拒否します。
- BS2000：HRCDRHCDIR1K は何が変わるかを書いていません。Server Express 4.0 SP2 と Net Express 5.0 の lhdsni01（「Siemens BS2000 COBOL Syntax Support」）が構文を挙げ、残りは Siemens のマニュアルに譲っています。
- DBCHECK：HRCDRHCDIR2H、「$SET: 最初の行」、英語では「Initial」（Visual COBOL 12.0 の lEF4ca4sYyeWktZC6C4gow）。
- 探したが見つからなかったもの：
  - `reference/micro-focus` の日本語以外のすべてのフォルダーで COMP 指令（`"UNPACKED"`、`"PACKED"`）の英語の説明：なし。そのため `COMP"UNPACKED"` は拒否のまま（数字と符号のバイトが書かれていない）、`COMP"PACKED"` は日本語のページだけ（HRCDRHCDIR1Z：1 バイトに 2 桁、符号付きなら符号のニブル）に基づき、符号付きの項目に限って受け付ける（符号なしの項目には符号のニブルがない；T0205）；
  - Server Express 4.0 SP2、Net Express 5.0、Enterprise Developer 2.1（英語）、Visual COBOL 11.0（英語と日本語）での「印刷ファイル」（FDCLEAR"3"）の定義：なし。この語を使うのは ADV（HRCDRHCDIR7J）と FILETYPE（HRCDRHCDIR37）だけ；
  - Server Express 4.0 SP2 の cyadir の SEQUENTIAL"ANSI"：「ANSI 準拠のレコード順編成」以上の記述なし；
  - アドレスが 8 バイトのとき LITVAL-SIZE（HRCDRHCDIR47）とシステム領域（HRLHLHPDF804）のどちらが効くか：どちらのページにもないため、そのときは LITVAL-SIZE を拒否します。

## Micro Focus：値なしの COMP、NOKEYCHECK、SWITCH-TYPE"2"、STICKY-LINKAGE"2"（T0216、2026-12-22）

各ページが答えていることと、残りを探した場所です。結論は [compatibility.md](compatibility.md) の「実行時の指令、第 2 弾」にあります。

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

2026-12-22 に調査（台帳 T0228）。`DBSPACE"MIXED"` を定めるのは HRCDRHCDIR2J だけです：IF、EVALUATE、PERFORM UNTIL での、データ項目と SPACE、または長さの違う 2 つのデータ項目の、等しい・等しくないの比較です。`CHARSET(EBCDIC)` とでは不定です。Cobaltite はこれらを実行し、ほかの比較はページの規則で結果が変わるところで実行時に拒否します。結論：[compatibility.md](compatibility.md#micro-focus-の国別項目と-dbcs-項目)。

- HRCDRHCDIR2J（Visual COBOL 11.0 日本語）：3 つの規則（PIC G/N は 2 バイトの組ごと、英数字は両方の空白で 2 バイトの空白は境界に揃わなくてよいが項目内、長い方の残り）、IF、EVALUATE、PERFORM UNTIL の 3 つの文、EBCDIC では不定。指令全体の説明は SPACE をシステムの 2 バイトの空白とし、`DBSPACE` の一形式である `MIXED` もそうです。
- HRLHLHDBCS01S008（ED 2.1 英語、ED 10.0 と 11.0 日本語）：全角の空白は DBCS と DBSPACE で決まります。MIXED はありません。
- DG/UX の COBOL 4.0.5 `changes.html`：既定は NCHAR(2) DBSPACE。MIXED はありません。
- `reference/` のほかのページは `DBSPACE"MIXED"` を挙げていません。依存関係で DBSPACE を設定する指令が MIXED を残すかを示すページもありません。
- Web：docs.rocketsoftware.com の英語ページはスクリプトだけで表示されます（HTML に本文なし）。microfocus.com はリダイレクトします。ほかには見つかりませんでした。

<a id="convspace-utf8"></a>

## UTF-8 のソースの U+3000 と CONVSPACE、NODBSPACE

2026-12-22 に調査しました（台帳 T0218）。UTF-8 のソースの U+3000 を CONVSPACE がいくつの 1 バイト空白にするかを述べたページはありません。UTF-8 では 3 バイトあり、したがって 3 桁です（[utf8-source-columns](#utf8-source-columns)）。`NODBSPACE` と `CONVSPACE` が変換する場合、Cobaltite はそのまま残し、空白の個数が効く場所（一連番号領域か標識領域、リテラルの中、行のほかのテキストの前）で拒否します。DBCS のコードでは空白 2 つのままです。

- CONVSPACE は「converts double-byte space characters in COBOL source files to single-byte spaces on input」で、「only has an effect when the DBSPACE Compiler directive is off」です：個数もエンコーディングもありません。
  - Visual COBOL 8.0 と 11.0（日本語、`HRCDRHCDIR26`、ローカル）、Object COBOL 4.1、Server Express 2.0、4.0 SP2、5.1 の cyadir（ローカル）、Enterprise Developer 12.0 英語（`flt1742953116941_1`、docs-be.rocketsoftware.com、2026-12-22 取得）：同じ文です。
- DBSPACE：`NODBSPACE` では「the double-byte space character was two ASCII space characters (x"2020")」。DBCS のコードの 2 バイトに 2 バイトです。UTF-8 には触れていません。
  - Visual COBOL 11.0 日本語 `HRCDRHCDIR2J`（ローカル）、Enterprise Developer 12.0 英語 `scz1742953135728_1`（2026-12-22 取得）。
- `SOURCE-ENCODING`（Visual COBOL 12.0、`eY4vVVGe4sV0CftO_viVtA`、`reference/micro-focus/t0172/`）：エンコーディングだけで、2 バイト空白には触れていません。
- Enterprise Developer 12.0 の 2 ページは `reference/micro-focus/t0218/` に保存しました。
- 見つからなかったもの：上のページの「UTF」（HTML の文字セットと、Server Express 4.0 SP2 の cyadir の国別データの UTF-16 だけ）。
- 採らなかったもの：x"2020" のように 1 バイトに空白 1 つで 3 つにすること。桁は保たれますが、そう述べたページはありません。2 つでは行の残りが領域に対して 1 桁左にずれます。
- テスト：`double_byte_spaces_of_the_source`（crates/cobaltite-interp/tests/micro_focus.rs）。

<a id="not-on-size-error-alone-ibm"></a>

## IBM：サイズエラー時に NOT ON SIZE ERROR だけの場合、第三者の資料と正誤（2026-12-22、T0225）

証拠は IBM Enterprise COBOL について「変えない」（keep）を支持します：IBM 自身の COBOL/370 は CCVS85 4.2 で不適合なしと認証されており、その NC170A ほか 10 本はターゲットが変わらないことを求めます。IBM の文章がこれを明言する箇所はなく、Language Reference は「the ON SIZE ERROR phrase is not specified」のとき「truncation」と言うだけです。この節は [NOT ON SIZE ERROR だけの場合](#not-on-size-error-alone)（T0220）の記録を補います。

- **ANSI X3.23b-1993 = ISO 1989:1985/Amd 2:1994**、IBM がサポートを表明する訂正追補（FIPS PUB 21-4B、`reference/iso/fips-21-4b-ansi-x3.23b-1993.pdf`）。第 VI 部への変更は 6.4.2（VI-67、VI-68）に触れず、B-28 の項目 45 と B-35 の項目 8「Size error condition without ON SIZE ERROR phrase」を加えるだけです：「If a size error condition occurs and an ON SIZE ERROR phrase has not been specified, the program will continue and the value of any affected resultant identifier is undefined.」理由は制御の移行についてで、NOT ON SIZE ERROR には触れていません。したがって NOT だけの場合はこの追補でも決まらず、FCD 1989:2001 D.1 の項目 17 は規則を「not clear」としています。
- **NIST Validated Products List 1994 No. 4**（NISTIR 5510、1994 年 10 月）と **1995 No. 4**（NISTIR 5731）、`reference/iso/nistir-*.pdf`：
  - 2.5：現行の COBOL テストスイートは「COBOL 85 (CCVS85) 4.2 PB93-504918」。
  - 2.4：証明書を再テストなしで延長できるのは「no new version of the validation system has been officially released during the interim period」の場合だけ。
  - 2.7.1「Language processors with certificates – no nonconformities」、両冊とも 2-8 ページ：「IBM SAA AD/CYCLE COBOL/370 Version 1 Release 1」、High サブセット、NIST-94/1081 と NIST-94/1082（1994）、NIST-94/1923（有効期限 1996-06-01）。
  - CCVS85 4.2（「COBOL 85 VERSION 4.2, Apr 1993」）の NC170A MPY-TEST-F2-23：MULTIPLY 999999 BY 999999 GIVING で PIC 99 のターゲット、NOT ON SIZE ERROR だけのとき、ターゲットは 0 のままでなければなりません。切り捨てなら 01 になります。NC は核モジュールで、どのサブセットでもテストされます。
  - よって Enterprise COBOL の前身 COBOL/370 はターゲットを変えませんでした。VSR（テストの詳細）はネット上に見つからず、使われたスイートの版は日付と 2.4 の規則からの推定です。
- **NISTIR 5103**（VPL 1993 No. 1）：COBOL/370 V1R1 NIST-93/1021 と 93/1022、High、NONCONFORMITIES 欄に「Yes」なし。当時のスイートは CCVS85 3.1 なので、NOT だけのテストについては分かりません。
- **ここにある IBM Language Reference はどの版も同じ文です**：「If the ON SIZE ERROR phrase is not specified and a size error condition occurs, truncation rules apply and the value of the affected resultant identifier is computed.」COBOL/VSE 1.1（SC26-8073-02）、COBOL for OS/390 & VM 2.2（SC26-9046-04）、Enterprise COBOL 3.2、3.4、4.1、4.2、5.2、6.1、6.2、6.3、6.4（296-297 ページ）、COBOL for Linux x86 1.2、オンラインの Enterprise COBOL 6.5（`SS6SG3_6.5/lr/ref/rlpdssiz.html`、2026-12-22 取得）。どれも「NOT だけでサイズエラー」の文はありません。
- **同じ本の中で「検査する」側を示す手がかり**：命令文の一覧は ADD、COMPUTE、DIVIDE、MULTIPLY、SUBTRACT を「Without the ON SIZE ERROR or the NOT ON SIZE ERROR phrase」のときだけ命令文とします（6.4 LR）。表 32 は「a SIZE ERROR clause」と書きます。付録 H は ISO 1989:1985 と AMD1、AMD2 のサポートを表明し、「All required modules are supported at the highest level」とします。
- **IBM i（z/OS ではない）**：COBOL/400 V3R0M5 Reference 189 ページ：ON SIZE ERROR がないとき「the value of the affected resultant identifier is unpredictable」。ILE COBOL 7.3 の 252 ページは ANSI の文言です。COBOL/400 V2R2（NIST-92/2071）と V3R1（NIST-94/2121）も Intermediate、不適合なしで載っています。
- **探したが見つからなかったもの**：
  - ローカルの `reference/ibm`：Enterprise COBOL 6.4 Programming Guide（34 ページ「If you do not specify the ON SIZE ERROR phrase, the assignment is carried out with truncation」、「Handling errors in arithmetic operations」は ON SIZE ERROR だけ）、6.2 と 4.2 の Programming Guide、6.4 Migration Guide と COBOL for OS/390 & VM 2.2 Migration Guide（DIVIDE と MULTIPLY の中間結果の変更だけ）、6.4 Performance Tuning Guide、FLAGSTD の分類（6.4 PG 表 125：NOT SIZE の分類なし）、OS/VS COBOL 2.4（NOT 句なし）、日本語版 3.1 と 6.1 の LR（pdftotext で日本語が失われる）；
  - COBOL/VSE Migration Guide GC26-8070-00（public.dhe.ibm.com）：DIVIDE と MULTIPLY の中間結果だけ；
  - IBM COBOL for MVS & VM Release 2 の発表文（public.dhe.ibm.com `cobolwpl.txt`）：「meets the specifications of ... FIPS Publication 21-3」、SIZE ERROR についてはなし；
  - `reference/ibm/support` の APAR とネット上の APAR（PH47833、PH48674、PH49828：19 桁の 2 進/パック 10 進の結果で ON SIZE ERROR が実行されない；NOT ON SIZE ERROR だけのものはなし）；
  - VS COBOL II Language Reference GC26-4047：bitsavers（`pdf/IndexByDate.txt`）になく、ウェブ検索でも見つからず。COBOL/370 Language Reference：見つからず；
  - NISTIR 5693（VPL 1995 No. 3）：nvlpubs で 404。VSR NIST-94/1081、1082、1923：見つからず（NTIS、DTIC、ウェブ）；
  - ウェブ検索（2026-12-22、7 回）：IBM の文書、IBM-MAIN、ibmmainframes、解説サイト（mainframestechhelp、ibmmainframer、datafield.dev、srinimf）：NOT だけでサイズエラーのとき IBM がどうするかを述べたものはなし；
  - ibm.com/docs の API（`/docs/api/v1/content/...`）：curl には 403、ページは取得ツールで読みました。

## Micro Focus：RWHARDPAGE と後に書いた Initial の指令（T0217、2026-12-22）

`RWHARDPAGE` はページが明確なところで実行し、後に書いた Initial の指令は拒否します。読んだページ（Visual COBOL 11.0 日本語版、amc.rocketsoftware.co.jp）：

- HRCDRHCDIR5T（`RWHARDPAGE`）：「最後の項目がページ上に印刷された後、報告書作成機能制御モジュールに、通常の複数の空白行の代わりにフォーム フィードを実行させます。これにより、用紙の位置が、次のページの印刷に備えて整えられます。」デフォルトは `NORWHARDPAGE`。「$SET: 最初の行」。`CODE IS` についての注記。最初の文には条件がないので、いっぱいのページの後もフォーム フィードを書きます。2 番目の文は目的が次のページであることを述べています。
- HRCDRHCDIR6Y（`TERMPAGE`、デフォルト）：「レポート ファイルの最後のページの残り部分を、1 ページの最大行数に達するまで空白行で埋めます。」両者は矛盾しません。`RWHARDPAGE` が置き換えるのは次のページに備えて用紙を整える空白行で、`TERMPAGE` が述べているのはファイルの最後のページであり、次のページはありません。両方を実行します。ページの間はフォーム フィード、最後は空白行です。（T0217 の最初の版は両方の場合を拒否していましたが、事前レビューでページを読み直すよう求められました。）
- HRCDRHCDIR0X（コンパイラ指令の読み方）：「最初の行」は COBOL のコードの第 1 行目の前の `$SET` でだけ指令を認めます。
- 「初期」の 10 ページ：1F 1G 1M 1U 2F 2P 3M 5H 5I 7Z。拒否のメッセージはそれぞれのページの文言を引用します。
- 同じマニュアルの 337 の `HRCDRHCDIR*.html` ページの `$SET` 行を走査：125 が「最初の行」、10 が「初期」、合計 135 の指令名（options.rs の表 `INITIAL`）。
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

## IBM、GnuCOBOL、Micro Focus：監査で結果のなかった指令（T0200、2026-12-22）

T0200 で拒否している IBM、GnuCOBOL、OpenESQL の指令を監査したとき、次のものはページが見つかりませんでした。引き続き拒否します。

- Micro Focus の `CBL` 文と `PROCESS` 文：`reference/micro-focus/**/*.htm*` を「CBL 文」「PROCESS 文」「CBL/PROCESS」「PROCESS statement」で検索しても、Enterprise Developer 5.0 から 11.0 の目次（`mf-toc.html`）の項目しかなく、どれも Micro Focus の指令についてのものではありません。Web 検索でも IBM の PROCESS (CBL) のページと Micro Focus の `$SET` のページ（HHBUCHCOMP08）しか見つかりませんでした。
- Micro Focus の `>>TURN`、`>>PROPAGATE`、`>>CALL-CONVENTION`、`LEAP-SECOND`：Visual COBOL 8.0 と 11.0（日本語）のページにも `toc.tsv` にもありません。
- IBM の `SQL('...')` の Db2 SQL 処理オプション（`APOSTSQL`、`DATE`、`DEC`、`STDSQL`、`CONNECT` など）：`reference/` に Db2 for z/OS のマニュアルがなく、その読み取り専用のタスクでは取得していません。

## CICS：NOLENGTH と、CICSECM の FUNCTION と OPTION（T0229、2026-12-22）

`NOLENGTH` と `CICSECM(FUNCTION=..., OPTION=...)` の動作は [cics.md](cics.md#nolength) にあります。調べたものは次のとおりです。

- CICS TS 5.3 Application Programming Guide SC34-7401-00：89 ページ（`LENGTH`）、91 ページ（`NOLENGTH`）、参照修飾についての COBOL の注（38 ページ）、C の注「In effect, NOLENGTH is implicit for C programs」（48 ページ）。
- CICS TS 5.3 Application Programming Reference SC34-7402-00、10 ページ「LENGTH options in CICS commands」：トランスレータは「defaults certain lengths」。200 ページ：`LENGTH` のない `ENQ` の `RESOURCE` はアドレスです。
- 見つからなかったもの：`NOLENGTH` のときトランスレータが `FLENGTH` も生成しないかどうか（両方の本を「NOLENGTH」「default length」「FLENGTH」で検索）。`NOLENGTH` のとき、`FLENGTH` を省いたコマンドは拒否します。
- Enterprise Developer 11.0（日本語）：HRCORHCPRE02（`FUNCTION`）、HRCORHCPRE05（`OPTION`）、COBEC0016 と COBEC0017（「an Unsupported Function abend call or a 'no-op' call」）、HCOMCMDEVES009（`FUNCTION=ABEND` の異常終了コード `FUNC`）。サポートされないコマンドは、`reference/micro-focus/other-books/cics-support.tsv` で「command not supported」とされたものです。
- `CICSECM(OPTION=...)` が対象とするオプション（T0229 の事前レビュー）：HRCORHCPRE05 は「サポートされていないオプション」と述べています。メッセージは、無視されるオプション（COBEC0019I、COBEC1214I：「treated as comments」）、サポートされないオプション（COBEC0020W、COBEC1213E：「depending on the options specified by the user」によりコメント、異常終了、no-op）、有効でないオプション（COBEC0021E、COBEC1210E：エラー）を区別しています。cics-support.tsv では、サポートされるコマンドのオプションは 完全サポート、部分的サポート、構文チェック のいずれかで、構文許容（620 行）はサポートされないコマンドのオプションにしかありません。見つからなかったもの：サポートされるコマンドのオプションをサポートされないと示すページ、またはコマンドのページにないオプションが有効でないのかサポートされないのかを示すページ。Cobaltite が IBM で実行するそのような 6 つのオプションは、Micro Focus では拒否します。

## OpenESQL：BEHAVIOR=UNOPTIMIZED、AUTOCOMMIT、TRANSACTION=AUTO、ESQLVERSION=2.0（T0234、2026-12-23）

これらのオプションの動作は [input.md](input.md#openesql) にあります。以下は読んだページと、まだ分からないことです。

- Enterprise Developer 11.0（日本語）：HRDBRHSQLO08（`BEHAVIOR`：UNOPTIMIZED は「未確定カーソルの更新およびスクロールが可能」。プリミティブ指令の表には OPTIMIZED、MAINFRAME、JCL、ANSI、CICS の列しかない）、GUID-A6D23CA1 と GUID-773F494B（UNOPTIMIZED では `CLOSE_ON_COMMIT` と `CLOSE_ON_ROLLBACK` を無視し、カーソルは開いたまま）、HRDBRHSQLO05（`ANSI92ENTRY` はトランザクションの終わりに HOLD でないカーソルを閉じる）、HRDBRHESQL0Y（`SET SCROLLOPTION` には UNOPTIMIZED が必要。既定は DYNAMIC、`ESQLVERSION=2.0` では KEYSET、ドライバーに DYNAMIC がなければ FORWARD）。
- Enterprise Developer 2.3（日本語）：GUID-643BE97C（「読み取り専用として明示的に指定されたデータ アクセス以外のすべてに対してスクロール可能かつ更新可能」）と GUID-F83D3B45（SET CONCURRENCY、SET SCROLLOPTION、SET CURSORTYPE、COMMIT の後の FETCH を含むプログラムに UNOPTIMIZED）。
- Enterprise Developer 11.0（日本語）：HRDBRHSQLO06（`AUTOCOMMIT`：すべての文をコミット。`SET AUTOCOMMIT` が上書き。`BEGIN TRANSACTION` は次の COMMIT か ROLLBACK までのトランザクションを開始）、GUID-89019343（`TRANSACTION=AUTO` も同じ）、HRDBRHSQLO0K（`ESQLVERSION=2.0` は AUTOCOMMIT と CURSORCASE、SET CONCURRENCY=OPTCC、SET SCROLLOPTION=KEYSET を設定）。
- 見つからなかったもの：UNOPTIMIZED で `FOR READ ONLY` と宣言したカーソルがスクロールするか（それをスクロールする `FETCH` は拒否）、UNOPTIMIZED の後のプリミティブ指令が何をするか（拒否）、ANSI92ENTRY と UNOPTIMIZED のどちらが優先するか（拒否）、オートコミット モードのコミットで開いているカーソルが閉じるか（そのときの `FETCH` には専用の応答が要る）。GEN-SQLCA：次の節を参照。

<a id="openesql-gen-sqlca"></a>

## OpenESQL：GEN-SQLCA（T0237、T0322、2026-12-23）

GEN-SQLCA は、SQLCA、SQLCODE、SQLSTATE のどれも自分で持たないプログラムに `EXEC SQL INCLUDE SQLCA` の SQLCA を与えます。何をするかは [input.md](input.md#openesql) にあります。プログラムが SQLCODE か SQLSTATE を自分で宣言したときどうなるかは、複数のマニュアルを合わせると分かります（T0322）。生成される SQLCA はその二つのフィールドをプログラムが使えない名前で持ち、`EXEC SQL` 文ごとにその値をプログラムの項目にコピーします。T0325 から Cobaltite はこのとおりに実行し、ピクチャは Db2 の規則に従います（テスト `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`、`gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`）。

- GUID-F3AFCCF2（Enterprise Developer 7.0 と 8.0 英語版、3.0 から 11.0 日本語版。英語で同じ文は 9.0 の tlz1743705309072、10.0 の rdc1743377755734、11.0 と 12.0 の yez1742952524397）：「アプリケーション プログラムでコーディングする EXEC SQL INCLUDE SQLCA 文と同等の SQLCA を生成します」。説明：SQLCODE（SQLSTATE）がアプリケーションで定義されている場合、「生成されたコピーブックは、SQLCODE を定義し、…SQLCODE が適切に更新されるようにします」、定義されていない場合は「生成されたコピーブックによって定義されます」、「メインフレーム DB2 z/OS 上の STDSQL(YES) と同等です」。
- HRDBRHSQLE01（Enterprise Developer 11.0 日本語版）：COBES0003「プログラムに <トークン> の定義が複数含まれています」（SQLCA、SQLCODE、SQLSTATE）、COBES0004 は入れ子プログラムとマルチソース プログラムを使用できないというもの。
- HRDBRHESQL15（Visual COBOL 11.0 日本語版）：SQLCA のレイアウト。136 バイトで、Cobaltite が持つコピーブックと同じです。
- BKDBDBESQLS015（Visual COBOL 11.0 日本語版）：`INCLUDE SQLCA` がなくてもコンパイラはプログラムからアクセスできない SQLCA を割り当て、プログラムが宣言した同じ名前の項目にその SQLCODE と SQLSTATE をコピーします。
- BKDBDBDATAS003 と BKDBDBDATAS004（SQLCODE 変数と SQLSTATE 変数）：GEN-SQLCA へのリンクのほかには何もありません。
- GEN-SQLCA と `EXEC SQL INCLUDE SQLCA` を一緒に使う場合と、プログラムが SQLCA のほかの名前（SQLERRD、SQLWARN0 など）を自分で宣言する場合：ページは追加される SQLCA を "equivalent to coding an EXEC SQL INCLUDE SQLCA statement" と述べるので、そのとき SQLCA またはその名前は二度宣言され（SQLCA なら COBES0003）、名前がどちらを指すかはどのページも述べていません。拒否します（テスト `gen_sqlca_of_open_esql_guid_f3afccf2`）。

GEN-SQLCA とプログラム自身の SQLCODE、SQLSTATE（T0322）。GUID-F3AFCCF2 が同等とする STDSQL(YES) は Db2 for z/OS に書かれており、`reference/ibm/` に入れました。

- Db2 12 for z/OS SQL Reference、SC27-8859-02（2017）、"SQL standard language"（db2z_sqlstandardlanguage）、334-335 ページ：
  - "When STDSQL(YES) is specified, the Db2 precompiler or coprocessor automatically generates an SQLCA that includes the variable name SQLCADE instead of SQLCODE and SQLSTAT instead of SQLSTATE."
  - "After each SQL statement executes, Db2 assigns status information to SQLCODE and SQLSTATE"："Db2 assigns the value in SQLCADE to SQLCODE"、"Db2 assigns the value in SQLSTAT to SQLSTATE"。どちらも宣言がなければ SQLCADE が SQLCODE に入ります。
  - "SQLCODE should be defined as a fullword integer and SQLSTATE should be defined as a 5-byte character string. SQLCODE and SQLSTATE cannot be part of any structure."
  - "An SQLCA must not be defined in your program, either by coding its definition manually or by using the INCLUDE SQLCA statement." INCLUDE SQLCA は警告付きで無視され、手で書いた SQLCA、SQLCADE、SQLSTAT はコンパイル時に生成されたものと衝突します。
- Db2 12 for z/OS Application Programming and SQL Guide、SC27-8845-02（2017）：
  - "Defining the SQL communications area, SQLSTATE, and SQLCODE in COBOL"（db2z_definesqlcommunicationcobol）、323-324 ページ："For COBOL programs, when you specify STDSQL(YES), you must declare an SQLCODE variable. Db2 declares an SQLCA area for you in the WORKING-STORAGE SECTION." SQLCODE は "as PIC S9(9) BINARY, PIC S9(9) COMP-4, PIC S9(9) COMP-5, or PICTURE S9(9) COMP"、SQLSTATE は "as PICTURE X(5)" で宣言します。"Do not declare an SQLSTATE variable as an element of a structure."
  - 195 ページ："If you specify the STDSQL(YES) precompiler option, these host variables receive the return codes, and you should not include an SQLCA in your program."
  - 表 141（db2z_descriptionprocessingoptions）、928 ページ：STDSQL(YES) は "indicates that the precompiled SQL statements in the source program conform to certain rules of the SQL standard"。NOFOR を含意します。
- ibm.com/docs の Db2 13 for z/OS（SSEPEK_13.0.0、同じ二つのトピック）は、要約する取得ツール経由でしか読めませんでした。規則は同じです。ダウンロードはできません（403）。
- プログラムの項目へのコピーは OpenESQL と同じくらい古いものです。Net Express 3.0 `dbesql.htm`（OpenESQL）："if you declare either of the data items sqlcode or sqlstate separately, the COBOL Compiler generates code to copy the corresponding fields in the SQLCA to the user-defined fields after each EXEC SQL statement"。Server Express 4.0 SP2 `dbesql.htm` に同じ文があり、Visual COBOL 11.0 の BKDBDBESQLS015 は同じことを日本語で述べています。
- Net Express 3.0 `dbedb2.htm`（DB2 ECM）：同じコピーで、"provided for ANSI compatibility"。
- Net Express 3.0 `dbesql.htm` と BKDBDBESQLS015（注）：SQLCA、SQLCODE、SQLSTATE はホスト変数として宣言する必要がありません。

読み方：

- 名前 `SQLCODE`（`SQLSTATE`）はプログラム自身の項目を指します。生成される SQLCA はそのフィールドを別の名前（Db2 では SQLCADE、SQLSTAT）で持つので、二つ目の定義（COBES0003）にはなりません。
- `EXEC SQL` 文ごとに、その後で項目は SQLCA のフィールドの値を受け取ります：GUID-F3AFCCF2 "updated appropriately on every SQL statement"、BKDBDBESQLS015「各 EXEC SQL 文の実行後」、Db2 "After each SQL statement executes"。
- 二つのうちプログラムが宣言しないほうは、生成される SQLCA が定義します（"If SQLCODE or SQLSTATE is not defined in the application, the generated copybook defines them"）。Db2 ではそのとき SQLSTATE そのものがありませんが、OpenESQL については Micro Focus のページが優先します。
- ほかのフィールド（SQLERRD、SQLWARN0、SQLERRM など）は INCLUDE SQLCA のときと同じ SQLCA のフィールドです。Db2 が名前を変えるのは SQLCODE と SQLSTATE だけです。
- PICTURE と用途：Micro Focus のページには書かれていません。「同等」が指すのは Db2 の規則です。SQLCODE は `PIC S9(9)` で BINARY、COMP、COMP-4 か COMP-5、SQLSTATE は `PIC X(5)`、どちらも集団項目の中には置きません。それ以外の宣言は拒否のままです。
- Db2 が STDSQL(YES) で求める DECLARE SECTION は要りません。Micro Focus はこれらの項目がホスト変数である必要はないとしています。
- 拒否のままのもの：SQLCADE か SQLSTAT の参照（名前を変えたフィールドの名前を述べる Micro Focus のページはありません）、GEN-SQLCA と `EXEC SQL INCLUDE SQLCA` の併用（Db2 は警告付きで無視しますが、そう述べる Micro Focus のページはなく、COBES0003 は二つ目の SQLCA をエラーとします）、プログラムが宣言するほかの SQLCA の名前（どちらのマニュアルも触れていません）。
- したがってこのコピーを実装する根拠はあります。対象は、上の Db2 の PICTURE を持つ 01 か 77 レベルの SQLCODE と SQLSTATE です。

見つからなかった検索（2026-12-23）：

- ibm.com/docs、Db2 13 と 12（`/docs/api/v1/content/SSEPEK_13.0.0/...`、`/docs/en/SSEPEK_13.0.0/pdf/db2z_13_apsgbook.pdf`、`db2z_13_sqlrefbook.pdf`、トピックの URL）：curl にはブラウザーのヘッダーの有無にかかわらず 403。
- web.archive.org（`db2z_sqlstandardlanguage` の availability API と CDX）："Temporarily Offline"。
- public.dhe.ibm.com `ps/products/db2/info/vr{11,12,13}/pdf/en_US/db2z_<v>_{apsgbook,sqlrefbook}.pdf`：404。
- publib.boulder.ibm.com `epubs/pdf/`：`dsnsqo00`、`dsnapo00`、`dsnsqq00`、`dsnapq00`、`dsnsqp03`、`dsnapp03` は 404。そこで見つかったのは、保存した二冊のほかに DB2 10（`dsnsqm00`、`dsnapm00`）、DB2 11（`dsnsqn00`、`dsnapn00`）、Db2 12 の -00 版と -01 版です。保存したのは Db2 12 の最新版（-02）です。
- `reference/micro-focus/` の全バージョンの Micro Focus のページでの `STDSQL`、`SQLCADE`、`SQLSTAT`：GUID-F3AFCCF2 とその英語版だけで、SQLCADE はどこにもありません。
- BKDBDBDATAS003、BKDBDBDATAS004：SQLCODE や SQLSTATE の PICTURE については何もありません。

<a id="mf-cobol-32j"></a>

## Micro Focus：Solaris 版 COBOL 3.2 と 3.2J（T0238、2026-12-23）

見つかった内容は [dialect-versions.md](dialect-versions.md#cobol-32-and-32j) にあります。ここにはどこを探したかを記録します。3.2 のマニュアルは他社が印刷した英語版で、日本語版 3.2J のものは何も見つかりませんでした。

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
- `www.microfocus.co.jp/support/manuals.asp`：ドメインは現在パーキングされています。`www.amc.rocketsoftware.co.jp/manuals/` はディレクトリ一覧として 403 を返します。
- typewritten.org、`Manual/Sun/`：`thirdparty/MicroFocus/` の下には `COBOL_3.2` しかありません。DG/UX の `MicroFocus_COBOL_3.1.39` と `4.0.5` は既知でした。
- `reference/micro-focus/object-cobol-4.1/cyadir.htm`：NCHAR と JAPANESE、既定値は NONCHAR。レベル 10 で最も近い指令リファレンスですが、国際版の製品のものです。

3.2 のマニュアルがバージョン `MF:3.2` について決めていないこと（T0240、2026-12-23）：

- 付録 D の 11 番目の欄には HP の再版で見出しがありません（`language-reference-81.htm` から `-83.htm`）。その唯一の値 `ER` は、凡例「MFER Word reserved as part of Early Release syntax」によって読みます。
- `TYPEDEF`（付録 D では `ER`）と `INVOKED`（`MFER`）は `changes.1` のとおりに扱います：MF(10) で予約し、MFOO で予約します。リリースノートは出荷されたリリースが予約する語を述べています。
- ファイル名のマッピング（`dd_`、`COBDATA`）：`changes.1` は見つかっていない COBOL System Reference を参照しており、再版の User Guide（73 ページ）には記述がありません。実行時 `MF:3.2` はそのレベル 10、すなわち Object COBOL 4.1 の手順に従います。

<a id="procobol-include-levels"></a>

## Pro*COBOL：複数のレベルの INCLUDE=

コマンドラインの INCLUDE= のフォルダーが構成ファイルのものに加わるのか置き換えるのか、加わるならどの順に探すのかを述べたページはありません（T0248、2026-12-23）。そのため、三つの読み方がすべて同じファイルを見つける場合だけメンバーを受け付けます（[input.md](input.md#procobol-include-option)）。

- Programmer's Guide 19c：14.7.24 INCLUDE（GUID-FEDE115B）と 2.3.3.2 Search Paths（GUID-29FE45D4）が順序を定めるのは "on the command line" の複数の INCLUDE= だけです。14.3.1 はオプションの値のレベル（コマンドラインがユーザーとシステムの構成ファイルに優先）を定めます。14.4.3 Configuration Files（1 行に "one option, with its associated value or values"）は INCLUDE に触れていません。26 も同じです（14.8.24）。
- Programmer's Guide 8.0.5 から 26 と Precompilers 1.8（第 6 章）：INCLUDE の文章は同じで、オプションについての "accumulate"、"cumulative"、"multiple INCLUDE" はありません。
- Getting Started for Windows 8.1.6、9.0、9.2、10.1、10.2（2-2 または 2-3）：`pcbcfg.cfg` に `include=ORACLE_BASE\ORACLE_HOME\precomp\public` があり、付属の `.cob` ファイルを "without an explicit INCLUDE= option at the command line" で取り込めます。どちらの読み方にも合います。
- Pro\*C/C++ Programmer's Guide 9.2 の INCLUDE：別のプリコンパイラで、`INCLUDE=(path_1,...)` と SYS_INCLUDE があります。Pro\*COBOL の根拠にはしません。

## Pro\*COBOL：セッションの言語と地域（T0249、2026-12-23）

Cobaltite の動作は [input.md](input.md#セッションの言語と地域) にあります。以下は読んだ資料と、まだ残っている点です。

- Database Globalization Support Guide 19 と 23（`reference/oracle/dl-nls/setting-up-19.html`、`-23.html`）：GUID-86A29834（NLS_LANG の構成。「If the language is not specified, then the value defaults to AMERICAN」、「If the territory is not specified, then the value is derived from the language value」、`_` がないとき値は「is parsed as a language name」）、GUID-1344B558（「If the NLS_LANG parameter is not set, then the server session environment remains initialized with values of NLS_LANGUAGE, NLS_TERRITORY, and other NLS instance parameters」。9.2 と 10.2 も同じ）、GUID-7ADAF88C（ALTER SESSION で上書き）、GUID-372A5104（文字セットが同じときは変換しない）。
- Database Reference 19 の NLS_LANGUAGE（GUID-0DD64F19）と NLS_TERRITORY（GUID-161ABCAF）、23 と 26 も同じ：インスタンスの値は「is overridden by a client-side value if the client uses the Oracle JDBC driver or if the client is OCI-based and the NLS_LANG client setting (environment variable) is defined」。
- Database Installation Guide 19、GUID-78A71337：「Oracle JDBC maps the default locale of the Java VM ... to the Oracle Database language and territory settings」。JDBC Developer's Guide 19：NLS_LANG は JDBC には「has no effect」。
- Oracle の NLS_LANG FAQ（oracle.com、faq-nls-lang）：項目 5、`.WE8MSWIN1252` は AMERICAN_AMERICA。項目 4、`ITALIAN_.WE8MSWIN1252` は ITALY。項目 7、NLS_LANG がなければ NLS_INSTANCE_PARAMETERS の値。SQL*Plus User's Guide 19、11.2（GUID-EABC3386）：デフォルトの言語の地域は AMERICA。
- Oracle8i NLS Guide 8.1.5（1999）：「If territory is not specified, the value defaults to America」。9.2 からは「derived from the language value」で、新しいマニュアルを採ります。

見つからなかったもの：

- 各言語からどの地域が導かれるか：`setting-up-19/23.html`、`loc-appendix-A-locale-data.html`（言語と地域の一覧のみで、名前は英字と空白だけ）、Globalization Support Guide 19 の「Customizing Locale Data」（Locale Builder はデフォルトを示さない）、8.1.5 の付録、NLS_LANG FAQ（ITALIAN から ITALY のみ）。そのため地域のない NLS_LANG は拒否します。
- Pro\*COBOL Programmer's Guide 19（データ型とホスト変数）：NLS_LANG が設定されていない場合の記述はありません。Administrator's Reference 19 for Linux and UNIX：NLS_LANG のデフォルトはありません。
- 404：`19/jjdbc/JDBC-and-globalization-support.html`、`19/nlspg/programming-in-multilingual-environment.html`、`19/lnoci/oci-globalization-support.html`、`19/nlspg/database-globalization-support-guide.pdf`、`19/ladbi/setting-language-preferences-for-client-connections.html`。
- 未確認：Java のロケールから Oracle の言語と地域への対応（GDK LocaleMapper）。Cobaltite は CONNECT の後で自分でセッションを設定するので、これは使いません。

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

選んだレベルのコンパイラが拒否する `cobol.dir` の指令は、Enterprise Developer 2.1 ～ 2.3（レベル 16 ～ 18）と Server Express 4.0 SP2 では飛ばし、注意 `PRT002` を出します。ほかのすべてのレベルでは拒否します。ここでの「拒否」は、そのレベルのマニュアルにない指令です。テスト：`crates/cobaltite-rules/tests/mf_directives.rs` と `crates/cobaltite-semantics/tests/options.rs` の `rejected_directive_of_cobol_dir_hhbuchcomp09`、`directives.rs` の `directives_of_cobol_dir_itself_hhbuchcomp09`。

- Server Express 4.0 SP2（日本語版 cycobc 10.2.6.2.1）と Enterprise Developer 2.1、2.2、2.2 Update 1 と 2、2.3（日本語版 HHBUCHCOMP09。amc.rocketsoftware.co.jp の `/manuals/ED21/html/` などの下にあります。2.3 はすでに `reference/` にあり、ほかは 2026-12-23 に取得）：`cobol.dir` の指令がコンパイラに拒否されてもコンパイルは継続します。コマンド行の指令、またはコマンド行で指定した指令ファイルの指令が拒否されると、コンパイルは終了します。
- Visual COBOL 3.0 ～ 11.0、Enterprise Developer 3.0、4.0、6.0、8.0、10.0、11.0（日本語版 HHBUCHCOMP09、2026-12-23 に amc.rocketsoftware.co.jp から `reference/` に取得）：コマンド行や指令ファイルの指令がコンパイラに拒否されると、コンパイルは打ち切られます。`cobol.dir` の例外はありません。
- 見つからなかったもの：Net Express 5.1 ～ 6.0 のこのページ（`NX51` は 404、ここにある Net Express 5.1 WS1 と 6.0 のマニュアルにこの文はありません）。ここにある Enterprise Developer 10.0 ～ 12.0 の英語ページは、拒否された指令に COBSQL（CSQL-I-006）でしか触れていません。そのため、レベル 12 のほかの製品（Net Express 4.0 ～ 5.1、Server Express 4.0 SP1 と 5.0、および `MF:12` と書いた場合）、レベル 11 以下、レベル 13 ～ 15 は拒否のままです。
- 何を「拒否」とするか：選んだレベルのマニュアルにない指令（`options.rs` の `missing_at_level`：レベル 12 は cyadir、16 ～ 18 は Enterprise Developer 2.1 ～ 2.3 の一覧 HRCDRHCDIR0W、NATIONAL、COMMANDLINELINKAGE、EBCCOLSEQ は変更一覧）。そのレベルのコンパイラはそれを知らないので拒否します。
- 拒否のままのもの：コンパイラは受け付けるが Cobaltite が実行しない指令。誤った値（`ALPHASTART"2"` など）：ここでの値の検査は各レベルのページでなく、後のレベルのページによるため。ここのどの一覧にもない名前：各レベルの指令名の完全な一覧がここにないため。`cobol.dir` が指定するファイルの指令：ページは `cobol.dir` そのものについてしか述べていないため。
- 場所：`Directives::cobol_dir`（`directives.rs`）が、最初の外部指令の行のどの指令が `cobol.dir` そのものにあるかを示します。`Settings::apply_cobol_dir` と `passes_over_rejected_in_cobol_dir`（`options.rs`）がそれを飛ばし、意味解析が最初のプログラムに注意 `PRT002`（`lint.portability.cobol-dir-rejected`、[lint.md](lint.md)）を付けます。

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

## Pro\*COBOL：データベースと同じ文字セットでのバイトのそのままの受け渡し（T0251、2026-12-23）

ODPI-C はホスト変数のバイトをそのまま渡せます。接続が NLS_LANG の文字セットをエンコーディングとして持ち、以後の入出力のテキストはすべてその文字セットのバイトになります。JDBC にはその方法がないので、Java は [input.md](input.md#データベースと同じ文字セット) の拒否を続けます。crate oracle にはそのための関数があります（`vendor/oracle/README.cobaltite.md`）。Rust のランタイムは T0252 からそれを使っています。以下は調べた内容です。

- ODPI-C（odpi-c.readthedocs.io、`structs/dpiCommonCreateParams.html`）：`encoding` は「Specifies the encoding to use for CHAR data ... Either an IANA or Oracle specific character set name is expected」、`nencoding` は NCHAR について同じです。既定値は `dpiContextCreateParams.defaultEncoding` で、設定がなければ「UTF-8」です（`structs/dpiContextCreateParams.html`）。crate oracle 0.6.3（`vendor/oracle/src/context.rs`）は既定値のままなので、Cobaltite は現在 UTF-8 で接続しています。
- ODPI-C でそのエンコーディングになるテキスト：`dpiConn_prepareStmt` の SQL（「as a byte string in the encoding used for CHAR data」、`functions/dpiConn.html`）、ユーザー名とパスワード、`dpiQueryInfo.name`（列名）、CHAR の値の `dpiBytes.ptr`、および `dpiErrorInfo.message`。その `encoding` は「For OCI errors ... is the CHAR encoding used when the connection was created」です（`structs/dpiErrorInfo.html`）。`dpiVar_setFromBytes` は与えられたバイトをそのまま受け取ります（`functions/dpiVar.html`）。
- crate oracle 0.6.3 はこれらをすべて UTF-8 として読み（`src/lib.rs` と `src/sql_value.rs` の `String::from_utf8_lossy`、`src/sql_type/lob.rs` の CLOB の `str::from_utf8`）、`encoding` を設定する手段もありません。バイトを渡すにはパッチが必要です：コネクタのエンコーディング、バイトからの文、バイトとしての CHAR の値と CLOB、バイトとしてのエラーメッセージと列名。
- データベースの文字セットは CONNECT の後で初めて分かります（T0249 のセッションブロック）が、エンコーディングは ODPI-C の接続時に決まります。したがって接続は常に NLS_LANG の文字セットを使う必要があり、これは Pro\*COBOL の OCI と同じです。データベースの文字セットが異なれば、Cobaltite の変換表ではなく Oracle が変換します。
- JDBC Developer's Guide 19、4.4.3「Class oracle.sql.CHAR」（GUID-CFA6BCB6）：「All Oracle JDBC drivers handle all character data in the Java UCS2 character set. Using the oracle.sql.CHAR does not prevent conversions between the database character set and UCS2 character set」。GUID-98B72A83：「oracle.sql.CHAR is not an exact representation of the data in Oracle format. oracle.sql.CHAR is constructed from java.lang.String」。第 19 章「Globalization Support」：NLS_LANG は「has no effect」。したがって JDBC では CHAR データのデータベース上のバイトは得られません。RAW にキャストする SQL（UTL_RAW）なら得られますが、文が変わってしまいます。データベースの文字セットの CHAR については T0292 が別の結果を測りました（[下記](#jdbc-bytes)）。
- テスト用の JA16SJIS データベース：gvenzl/oracle-free（`tools/oracle-db.sh` のイメージ）のデータベースは作成済みで、文字セットを設定する手段はありません（README に記載なし）。oracle/docker-images の `OracleDatabase/SingleInstance/dockerfiles/23.26.0/Containerfile.free` は download.oracle.com の RPM から Oracle Free を構築し、その `createDB.sh` は `oracle-free-26ai configure` でデータベースを作る前に `ORACLE_CHARACTERSET`（既定値 AL32UTF8）を `oracle-free-26ai.conf` の `CHARSET` に書き込みます。したがってこのイメージの初回起動で `-e ORACLE_CHARACTERSET=JA16SJIS` を指定すれば JA16SJIS のデータベースが得られます。2026-12-23（T0253）に試しました：`tools/oracle-db.sh` は `COBALTITE_ORACLE_CHARSET=JA16SJIS` のとき、コミット e8be1c6e0738 と RPM 23.26.4（`--build-arg INSTALL_FILE_1`）でイメージを作り、NLS_DATABASE_PARAMETERS の NLS_CHARACTERSET は JA16SJIS になります。tests/oracle-sjis はこれに対して実行します。

<a id="jdbc-bytes"></a>

## Java の Pro\*COBOL：JDBC での CHAR と VARCHAR2 のバイト（T0292、2026-12-23）

Oracle JDBC ドライバは、ガイドがすべての文字データは UCS2 を通ると書いているにもかかわらず、バイトを保持できます。ただしそれは AL32UTF8 のデータベースでのことで、JA16SJIS のデータベースでは保持しません（T0293、下記）。データベースの文字セットの `oracle.sql.CHAR` はそのバイトのまま送られ、`getBytes` と `getCHAR` は列のバイトを返します。T0292 から Java ランタイムはホスト変数のバイトをこの方法で送り、T0314 から CHAR データのバイトを `getBytes` で受け取ります。NLS_LANG と同じ文字セットのデータベースでは、そのようなコードを持つ文のテキストは引き続き拒否します（[input.md](input.md#データベースと同じ文字セット)）。

- 読んだもの：JDBC Developer's Guide 19 と 23（`reference/oracle/jdbc-{19,23}-developers-guide/`）、両版で同じ文です。
  - 4.4.3「Class oracle.sql.CHAR」（GUID-CFA6BCB6）：すべてのドライバは文字データを UCS2 で扱い、CHAR は「does not prevent conversions」。唯一の用途は「character data in the form of raw bytes encoded in an Oracle Globalization Support character set」です。
  - 第 19 章「Globalization Support」（GUID-CE02B998）：NLS_LANG は効果がなく、他の文字セットには orai18n.jar が必要です。
  - CHAR の列の `getBytes` が何を返すか、データベースの文字セットの CHAR を `setCHAR` が変換するかは、どちらにも書かれていません。
- 実測：Oracle Database Free 23.26.4（AL32UTF8 のデータベース）、ojdbc11 23.26.2 と 23.26.4（テスト `jdbc_keeps_the_bytes_of_the_set_of_the_database`、cobaltite-cli tests/oracle.rs）：
  - UTF-8 ではないバイトの `new CHAR(X'8790', AL32UTF8)` を `setCHAR` すると 87,90 が格納されます（DUMP）。`getBytes` と `getCHAR().getBytes()` は X'8790'、`getString` は U+FFFD U+FFFD です。
  - VARCHAR2 への `setBytes` は RAW をバインドし、データベースは 16 進文字 `8790` として格納します。
  - 他の文字セットの CHAR は UCS2 を通ります：`new CHAR(X'8790', JA16SJIS)` も X'81E0' も U+2252（e2,89,92）、X'ED40' と X'FA5C' はどちらも U+7E8A、X'85' は拒否されます（ORA-17154）。orai18n.jar がなければ JA16SJIS の CHAR は拒否されます（ORA-17056）。クライアントでは `new CHAR("≒", JA16SJIS)` は X'81E0' です。
- JA16SJIS のデータベースで実測（T0293、`tools/oracle-db.sh` のポート 1522、Oracle Database Free 23.26.4、ojdbc11 23.26.4。テスト `jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6`、cobaltite-cli tests/oracle_sjis.rs）：そこではドライバはバイトを保持しません。
  - orai18n.jar がなければ JA16SJIS の CHAR は、その文字セットのデータベースでも拒否されます（ORA-17056）。
  - orai18n.jar があると、JA16SJIS の CHAR の `setCHAR` は文字を通して変換します：X'8790' も X'81E0' も 81,e0、X'ED40' は fa,5c として格納されます。
  - `getBytes` と `getCHAR().getBytes()` は orai18n.jar の有無にかかわらず列を UTF-8 で返します（81,e0 は X'E28992'、fa,5c は X'E7BA8A'）。したがって Java は列の X'8790' と X'81E0' を区別できません。
  - つまり `setChars`（T0292）と `getBytes` による取得（T0314）がバイトを保持するのは AL32UTF8 のデータベースだけです。採用（T0323）：Java はドライバがバイトを保つのを AL32UTF8 だけとみなし（`CobolDatabase.DRIVER_KEEPS`、実測した唯一の文字セット）、JA16SJIS のデータベースではテキストを文字として送受信し、`run` と異なる結果になるものを拒否します。tests/oracle-sjis の各プログラムは Java で `run` と同じ動作をするか拒否されます。
- 使用（T0292）：NLS_LANG と同じ文字セットのデータベースでは、Java はバイトが ASCII でないホスト変数のテキストを、そのバイトの oracle.sql.CHAR としてバインドします（`CobolDatabase.java` の `Bind.sent`、`setChars`）。ログはそのバイトと、コード付きの文のテキストを ODPI-C のログと同じく書きます（`dynamic_text_with_other_codes_in_java_guid_372a5104`）。そこで引き続き拒否するもの：文のテキストのコード、PL/SQL ブロックのホスト変数。
- 使用（T0314）：CHAR、VARCHAR2、LONG の列、RETURNING のテキスト（`getReturnResultSet`）、ブロックと CALL の OUT バインド変数（`CallableStatement.getBytes`）の `getBytes` を `Value.chars` として使います。tests/oracle/samecharset-bytes.cbl が 1521（AL32UTF8）でそれぞれを `run` と比べます。
- 文のテキストをバイトで渡す方法を探した（T0314）：JDBC Developer's Guide 19 と 23（`reference/oracle/jdbc-*`、4 章と 19 章）には `java.lang.String` を受け取る `prepareStatement` と `prepareCall` しかなく、すべてのドライバは文字データを UCS2 で扱うとあります（GUID-CFA6BCB6）。バイトのテキストはないので、NLS_LANG と同じ文字セットのデータベースではそのコードは引き続き拒否します。

<a id="plane16-ja16sjis"></a>

## Pro\*COBOL：JA16SJIS にない文字（T0289、2026-12-23）

Oracle は JA16SJIS にない文字を、私用面 15 と 16 の文字も含めて、代替文字 X'8148' に変換します。Cobaltite の表も同じなので、これらの面に対する拒否は残しません。

- 先に調べたもの：Database Globalization Support Guide 19 と 23 には JA16SJIS の対応表がなく（Table A-4 は文字セット名だけ）、補助文字をそれに変換する規則もありません。
- Oracle AI Database 26ai Free 23.26.4（gvenzl/oracle-free:23-slim、AL32UTF8、NCHAR は AL16UTF16）で実測、2026-12-23：

| 文字 | `UTL_I18N.STRING_TO_RAW(UNISTR(..), 'JA16SJIS')` | `CONVERT(TO_CHAR(..), 'JA16SJIS', 'AL32UTF8')` |
| --- | --- | --- |
| U+100041（面 16） | 8148 | 81,48 |
| U+F0000（面 15） | 8148 | |
| U+1F600（絵文字） | 8148 | |
| U+0E01（タイ文字、BMP） | 8148 | |
| U+3042（対照） | 82A0 | |
| U+E000（BMP の私用領域） | F040 | |

- 面 16 の文字の `TO_CHAR` も X'8148' になるので、AL16UTF16 からデータベースの文字セットを経る変換も同じです。
- テスト：`characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104`（sql/oracle.rs）が JA16SJIS の接続で同じ測定を繰り返し、Cobaltite の表と比べます。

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

## CALL の引数としての NULL と、既定のコンテキストでの SQLROWIDGET（T0023、2026-12-23）

`CALL` の引数として `NULL` を受け付けるのは GnuCOBOL（`-std=cobol85` と `xopen` を除く）で、null アドレスを渡します。RM/COBOL は認めていますが、何を渡すかは書いていません。Micro Focus、IBM、Fujitsu、日立、ANSI 1985、ISO のマニュアルは、Cobaltite が扱う形式のどこにもこれを認めていません。Pro\*COBOL が `SQLROWIDGET` の既定のコンテキストに使う `NULL` はこの null アドレスで、ガイドはそれを認めないコンパイラ向けに `BY VALUE` の 0 を示しています（[compatibility.md](compatibility.md#call-の引数としての-null)、[input.md](input.md#sqlrowidget)）。

- Pro\*COBOL Programmer's Guide 10.2、4-26 と 4-27（26ai の 4.8.1 も同じ）："To use the default context, pass the figurative constant NULL as the first parameter in the call to SQLROWIDGET"、そして "If your compiler does not allow using the figurative constant NULL in a CALL statement, you can declare a variable with picture S9(9) COMP VALUE 0 and use that with the BY VALUE clause"：ルーチンが受け取るのは null アドレスです。
- Micro Focus、Visual COBOL と Enterprise Developer 4.0 から 11.0 の HRLHLHPDF804（CALL 文、日本語、`reference/micro-focus/*/HRLHLHPDF804.html`）："literal-3, literal-4 および literal-5 は、表意定数であってはならない"。構文図（11.0 の GUID-53ED6D97）の BY REFERENCE、BY CONTENT、BY VALUE の定数です。Enterprise Developer 2.1 と Server Express 6.0（英語）："Literal-1, literal-2, and literal-3 cannot be a figurative constant"。同じページ：OMITTED は "is equivalent to passing a null address"、"identical to BY VALUE 0"。
- Micro Focus、Visual COBOL 11.0 の HRLHLHCLANU014F004（表意定数）：NULL と NULLS は表意定数で、アドレスを持たないポインタを表します。
- IBM Enterprise COBOL for z/OS 6.4 Language Reference、CALL 文、318 から 322 ページ：BY REFERENCE は定数を取りません。BY CONTENT の literal-2 は "A figurative constant (except ALL literal or NULL/NULLS)"。BY VALUE の literal-3 は数字定数、ZERO、1 文字、または 1 バイトの表意定数（SPACE、QUOTE、HIGH-VALUE、LOW-VALUE）。COBOL for Linux on x86 1.2 Language Reference（SC28-3117-01）も同じです。
- Fujitsu NetCOBOL 12.2 Language Reference（B1WD-3477-04ENZ0）、6.4.6：BY REFERENCE と BY VALUE は一意名だけを取ります。BY CONTENT の literal-2 は "must be a nonnumeric literal, hexadecimal nonnumeric literal, or national nonnumeric literal"。
- ISO/IEC 1989 CD 1.2（2009）、8.4.2.10.2：NULL は "may be used only as a sending operand in an INITIALIZE or a SET statement; as an argument in a program-prototype format CALL statement, a function-prototype format function activation, or a method invocation; or in a pointer-or-object-reference relation condition"。そこでは "references a data item of category data-pointer that contains the null address"（8.4.2.10.3）。
- GnuCOBOL 3.2、2026-12-23 に cobc で測定：`CALL 'CALLEE' USING NULL R`、`BY REFERENCE NULL`、`BY CONTENT NULL`、`NULLS` を `-std=default`、`mf`、`ibm`、`cobol2014`、`rm` で試すと、呼ばれたプログラムはパラメータの `ADDRESS OF` が NULL になります。`BY VALUE NULL` は `*(NULL)` を含む C を生成し、gcc が拒否します（"invalid use of void expression"）。`-std=rm` は例外です。GnuCOBOL のマニュアルには `call "CBL_GC_HOSTED" using null "argc"` があります。
- 日立 COBOL2002 言語 拡張仕様編、04-70（3021-3-605-60）、16.3.2（BY VALUE 指定の CALL 文）、構文規則 3：`BY VALUE` の定数は英数字定数、数字定数、ZERO のいずれかで、NULL はありません。T0024（2026-12-23）による訂正：同じ本の 25.4.5 は `NULL` を `BY VALUE` の定数として認め、25.1.4 (e) も同じです。取らないのは `BY REFERENCE` と `BY CONTENT` だけです（[hitachi-call-constants](#hitachi-call-constants)）。
- RM/COBOL Language Reference Manual 第 2 版（バージョン 12）：NULL は "may only be used in VALUE clauses associated with a pointer data item, in relation conditions involving another pointer item, in the USING phrase of the CALL statement, ..."（p. 26）。指定のない定数は BY CONTENT で渡されます（p. 282）。CALL の形式には BY REFERENCE と BY CONTENT があり、BY VALUE はなく、OMITTED の作用対象は "have a null address"（p. 281）。"A pointer is a 24-byte structure that includes address, offset, and length fields"、実装依存（p. 145）。BY CONTENT で渡す NULL がこの 24 バイトに何を持つかは書かれていないので、未対応です。
- IBM Enterprise COBOL for z/OS 6.4 Programming Guide、"Testing for OMITTED arguments"、p. 567："you can test whether an argument was passed as OMITTED by comparing the address of the corresponding parameter to NULL"。Language Reference は "Indicates that no argument is passed" とだけ書いています。
- ANSI X3.23-1985、4.2.2.2.3（IV-10）：表意定数は ZERO、SPACE、HIGH-VALUE、LOW-VALUE、QUOTE、ALL literal（と記号文字）で、NULL はありません。
- GnuCOBOL 3.2、2026-12-23 に同じプログラムを cobc でさらに測定：`-std=mvs`、`gcos`、`cobol2002`、`bs2000`、`acu`、`realia`、`mf-strict`：null アドレス（`NONE ABCD`。`acu` と `realia` は `DISPLAY` が端末を開くので `DISPLAY ... UPON SYSOUT` で）。`-std=cobol85` と `xopen`："'NULL' is not defined, but is a reserved word in another dialect"。`-std=ibm-strict`：`USING NULL R` は null アドレスを渡し、`BY CONTENT NULL` は "syntax error, unexpected Identifier, expecting CONTENT or REFERENCE or VALUE" で、IBM のページのとおりです。Cobaltite には `ibm-strict` の規則はありません。
- `compile --dialect gc` は `01 MY-ROWID SQL-ROWID.` を拒否していました（"not supported: 01 MY-ROWID SQL-ROWID."）。GnuCOBOL では VALUE のない項目すべてに初期値があり、Pro\*COBOL のハンドルはポインタ項目なのに、ポインタのように null で始まらず、SPACE や ZERO でのクリアに回されていました。ポインタはこれらを受け取れません。Cobaltite の欠陥で、crates/cobaltite-ir/src/lower.rs で直しました（`is_sql_handle`）。ガイドはこれらの項目に VALUE を与えていません（G 10.2、4-12、E-7）。

<a id="bms-namel-dbcs"></a>
## CICS BMS：DBCS 文字のフィールドの NAMEL（T0295、2026-12-23）

入力フィールドの長さサブフィールドである NAMEL は、ここでは DBCS 文字のフィールドでもバイトを数えます。これは LENGTH と GINIT からの推論です：DBCS のフィールドでの長さサブフィールドの単位を述べるページはなく（Guide は区別せず「characters」と言います）、フィールドの単位を述べるページはどれもバイトで数えます。

- CICS TS 5.3 Application Programming Reference（SC34-7402-00）、DFHMDF の `LENGTH`：「specifies the length (1-256 bytes) of the field」（p. 940）。`GINIT`：「the length must be even and is the number of bytes in the string (that is, not the number of DBCS characters)」（p. 939）。`SOSI`：SO と SI は「both occupy a single screen position」（p. 944）。
- CICS TS 5.3 Application Programming Guide（SC34-7401-00）、「Formatted screen input」：「The length subfield tells how many characters were sent. A 3270 terminal sends only non-null characters」（p. 817）。DBCS のフィールドには触れていません。入力サブフィールドは `LENGTH` バイトのフィールドです。
- Enterprise Developer 11.0（日本語）、BMS ペインターのメッセージ CASXB0012E：「When PS=8, LENGTH= must be even」（`reference/micro-focus/enterprise-developer-11.0-ja/CASXB0000-CASXB0019-JUMP-OFF.html`）：純粋な DBCS 文字のフィールドの長さはバイトです。

検索して見つからなかったもの：

- SC34-7402-00 と SC34-7401-00 で DBCS、double-byte、SOSI、PS、「length subfield」：DBCS のフィールドでの L サブフィールドの単位についての記述はない。
- CICS/MVS 2.1.2 Application Programmer's Reference（SC33-0512-1、1991）で DBCS、SOSI、「length field」：SOSI オペランドだけ。
- `reference/micro-focus/**` で DBCS、SOSI、PS=8 を含む DFHMDF のページ（DFHMDF を含む 31 ページ）：ペインターの DBCS プロパティのページ（GUID-74BC8833、GUID-76F77551）、端末タイプの SOSI（HRMTRHCSDS08）、CASXB メッセージだけ。

<a id="procobol-sql-text-not-nls"></a>

## Pro\*COBOL：ソースのエンコードが NLS_LANG の文字セットでないときの SQL テキスト（T0301、2026-12-23）

Pro\*COBOL は SQL テキストをソースのエンコードから変換しません。Oracle のページは文が NLS_LANG のクライアント文字セットにあるとしており、Pro\*COBOL にはソースのエンコードを指定するオプションがありません。NLS_LANG が UTF8 または AL32UTF8 のとき、ASCII を超える文字を含むソースは Pro\*COBOL のサポート範囲外です。そのほかの文字セットの組み合わせでどうなるかを述べる Pro\*COBOL のページはありません。ホスト変数は NLS_LANG の文字セットのバイトとして扱われ、Oracle が変換します。

- **Pro\*COBOL と Unicode。** "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code."（Programmer's Guide 11.1、B28428-03、4-30。11.2 から 23 も同じ。19、4.9、GUID-E8EED541。26、4.10）。日本語 19：「ロケールにUTF8を設定する場合は、ASCIIコードのみを使用してソース・コードを記述する必要があります」。8.0.5 から 10.2 にはありません。ページの言葉は "locale" で、NLS_LANG ではありません。UTF8 という名前は Oracle の文字セット名です。
- **文はクライアント文字セットにある。** "On the client side, the statement is in the client character set, which is determined by the client character set defined in NLS_LANG, or specified in the OCIEnvNlsCreate() call, or predefined as UTF-16 in JDBC. On the server side, the statement is in the database character set."、および "When the SQL or PL/SQL statement is transferred from client to the database server, its character set is converted accordingly."（Database Globalization Support Guide 19、E96349-17、"NCHAR String Literal Replacement"、GUID-50BE1BB8。10.2 の B14225-02 と 23 のページ G43222-10 も同じ）。定数は接頭辞 N の有無にかかわらず文のほかの部分と同じ文字セットです。
- **別製品の Pro\*C/C++。** "Pro*C/C++ does not use the Unicode OCI API for SQL text. As a result, embedded SQL text must be encoded in the character set specified in the NLS_LANG environment variable."（Globalization Support Guide 19、"Pro*C/C++ Programming with Unicode"、GUID-302CBDBC。9.2 の A96529-01、10.2 の B14225-02、23 のページにも同じ文）。9.2、10.2、19、23 の Globalization Support Guide はどこにも COBOL を挙げていません。Pro\*COBOL の SQLLIB も同じだというのは推論です。
- **NLS_LANG はラベルであり、変換しない。** "The character set defined with the NLS_LANG parameter does NOT CHANGE your client's character set. It is used to let Oracle know what character set you are USING on the client side, so Oracle can do the proper conversion."（Oracle、NLS_LANG FAQ）。データベースの文字セットと同じときは "character set validation or conversion may not be performed. This can lead to corrupt data"（Globalization Support Guide 19、GUID-372A5104）。
- **ホスト変数。** 4.9.7 "Working With New Options" の表では、PIC X の "character set of host variables" は NLS_LANG、NLS_NCHAR が設定され CHARSET_PICX=NCHAR_CHARSET のときは NLS_NCHAR です（Programmer's Guide 19、GUID-1AEFC772）。CHARSET_PICX："the PIC X bind or define buffer is converted according to server-side Database Character Set"（19、14.7.4、GUID-580951D4。CHARSET_PICN は 14.7.5、GUID-974C52A4）。ホスト変数をソースのエンコードから変換するページはありません。VALUE の定数は COBOL コンパイラがソースのバイトから作ったものです。
- **オプション。** 第 14 章のオプション（19：ASACC から XREF、CHARSET_PICX、CHARSET_PICN、NLS_LOCAL、PICX、PICN_ENDIAN を含む）にソースのエンコードを指定するものはありません。NLS_LOCAL はマルチバイトのホスト変数の空白埋めの話です（14.7.35）。Pro\*COBOL に NLS_CHAR はありません（Pro\*C のもの）。
- **調べたが見つからなかったもの。**
  - Programmer's Guide 8.0.5、9.2、10.2、11.1、11.2、12.1、12.2、19、26（`reference/oracle/` の PDF）と日本語 19 の HTML で NLS_LANG、Globalization、character set、Unicode、code page、source、convert を検索：上記のページのみ。4.8 "Globalization Support"（GUID-77DA3012）は NLS_LANG の文字セットが "specifies the encoding scheme used for the terminal" とし、4.9.2（GUID-B1D97B84）は N'...' の書き方だけです。
  - Globalization Support Guide 19 "Supporting Multilingual Databases with Unicode"（https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/supporting-multilingual-databases-with-unicode.html）：プリコンパイラについての記述なし。
  - OCI Programmer's Guide 19 "OCI Programming Basics" と "Statement Functions"（`lnoci/OCI-programming-basics.html`、`lnoci/statement-functions.html`）：OCIStmtPrepare2 は文のテキストと長さだけで、文字セットはありません。
  - "Programming with Unicode" の 26 の URL（`.../26/nlspg/programming-with-unicode.html`）は 23 の URL と同じバイトを返します。
  - 2026-12-23 の Web 検索："Pro*COBOL NLS_LANG source code character set embedded SQL text Shift-JIS" と「Pro*COBOL ソースコード 文字コード NLS_LANG 埋込みSQL 変換 SJIS UTF8」：Programmer's Guide、COBLANG についての Micro Focus のページ、NLS_LANG FAQ のみ。My Oracle Support はログインが必要なため試していません。
- **ページの場所。** `reference/oracle/dl-nls/` に保存：`programming-with-unicode-19.html`、`-23.html`、`-10.2.htm`、`-9.2.htm`、`faq-nls-lang.html`（https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html、23 の同じアドレス、https://docs.oracle.com/cd/B19306_01/server.102/b14225/ch7progrunicode.htm、https://docs.oracle.com/cd/B10501_01/server.920/a96529/ch6.htm、https://www.oracle.com/database/technologies/faq-nls-lang.html から）。
- **Cobaltite にとっての意味。**
  - SQL テキストをソースのエンコードから NLS_LANG の文字セットへ変換しない：そうするページはありません。
  - NLS_LANG が UTF8 または AL32UTF8 で、別のエンコードのソースから来た文に ASCII を超える文字がある：GUID-E8EED541（と GUID-302CBDBC）を挙げて拒否。
  - そのほかの組み合わせ（たとえば EUC のソースと NLS_LANG JA16SJIS）：文は NLS_LANG の文字セットのバイトとして扱われる（GUID-50BE1BB8）ので、ソースのバイトをその文字セットとして送るのがページの述べることですが、その文字セットで無効なテキストはどこにも述べられていません。二つの文字セットが違うときに ASCII 以外の文のテキストを拒否するのが安全な読み方です。
  - ホスト変数：バイトをそのまま、NLS_LANG の文字セットとして渡す（GUID-1AEFC772）。T0251 と同じです。

<a id="characters-written-as-another"></a>

## コードが別の文字にデコードされる文字：¥、‾、− と ISO-2022-JP の半角カタカナ（T0313、2026-12-23）

エンコーダーのコードをデコードすると別の文字になる文字には、Cobaltite はコードを書きません。Shift_JIS と EUC-JP の ¥（U+00A5）、‾（U+203E）、−（U+2212）、ISO-2022-JP の − と半角カタカナです（[input.md](input.md#characters-written-as-another)）。COBOL のマニュアルはこれらの文字に触れておらず、エンコーディングの標準が触れています。

- WHATWG Encoding Standard、2026-12-21 版（`reference/whatwg/encoding-standard.html`）、12.3.2 "Shift_JIS encoder"："If codePoint is U+00A5 (¥), then return byte 0x5C. If codePoint is U+203E (‾), then return byte 0x7E. … If codePoint is U+2212 (−), then set it to U+FF0D (－)." 12.1.2 "EUC-JP encoder" にも同じ三つの手順があります。デコーダー（12.1.1、12.3.1）は ASCII のバイトを同じ値のコードポイントとして返すので、X'5C' は U+005C、X'7E' は U+007E、X'817C' と X'A1DD' は U+FF0D です（index jis0208）。
- 同じ標準の 12.2.2 "ISO-2022-JP encoder"：¥ と ‾ は Roman 状態（JIS X 0201）の X'5C' と X'7E' で、デコーダーは ¥ と ‾ に読み戻します。− はそこでも U+FF0D に置き換えられ、半角カタカナ（U+FF61〜U+FF9F）は index ISO-2022-JP katakana のコードポイント、つまり JIS X 0208 の全角カタカナに置き換えられます（ｱ は ア、U+30A2）。JIS X 0201 カタカナの状態がないためです。
- Microsoft CP932 to Unicode table 2.01、1998-04-15（unicode.org `Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP932.TXT`、`reference/unicode/vendors/CP932.TXT`）：0x5C は U+005C、0x7E は U+007E、0x817C は U+FF0D です。U+00A5、U+203E、U+2212 はどの行にもありません。
- Java ランタイムはもともとデコーダーのコードだけを持っており（`Cobol.codesOf`、`bytesIn` とクラスライブラリの名前で使用）、この三文字を拒否していましたが、cobaltite-core の `encode_with` は X'5C'、X'7E'、X'817C' を書いていました（T0311 で発見）。core を修正し、Rust と Java のバイトが一致しました。
- 採らなかったもの：unicode.org の廃止された JIS X 0208 Shift_JIS 表（`OBSOLETE/EASTASIA/JIS/SHIFTJIS.TXT`）は X'5C' を ¥（JIS X 0201 ローマ字）と読みます。Cobaltite は Shift_JIS を WHATWG 標準（CP932 のマッピング）でデコードし、使うデコーダーが同じ文字に戻すときだけコードを書きます。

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
  - GnuCOBOL：[tools/screens](../../tools/screens/README.md) で cobc 3.2 を実測（[compatibility.md](compatibility.md#gnucobol-の画面)）。ここでは測り直していません。
- **検索して見つからなかったもの。**
  - `reference/micro-focus/**`（全版、英語と日本語）で "replacement mode"、"replace mode"、"overtype"、"insert mode"、"auto-restore"、"restore buffer"、"retype buffer"、置換編集、自動復元、復元バッファ、再入力バッファ：上のページだけです。ここにある Visual COBOL 10.0 と 11.0 の英語ページには Adis の本が含まれていません。Net Express 3.0 と 3.1 の `fhdfed.htm`、Server Express 5.0 の `rhsqst13.htm`、`rhsqus03.htm` はエディターと SQL ツールの話です。
  - Visual COBOL 11.0 日本語版の BKCICIADCFS023 は `reference/` になかったので、https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/BKCICIADCFS023.html から取得しました（200、8.0 のコピーとバイト単位で同じ）。
  - `reference/` の ACUCOBOL-GT 8.1.3 Reference Manual、富士通の PDF 9 冊、日立のほかの PDF：Backspace はありません。
- **Cobaltite にとっての意味。** T0320 までは、`run` は `--dialect MF` で `ACCEPT` の開始時にフィールドのその位置にあった文字を戻しており、Delete やクリアの後、カーソルキーで移動した位置で上書きした後、挿入モードで Adis と違っていました。T0320 からは上記のとおり復元バッファーとオーバーフロー バッファーを持ちます。ページが述べていないところの読み方と拒否するものは [compatibility.md](compatibility.md#micro-focus-の画面) にあります。

<a id="procobol-orasfnmc-bytes"></a>

## Pro\*COBOL：ORASFNMC のファイル名のバイト（T0319、2026-12-23）

ORASFNMC がファイル名をどのバイトで持つかを述べる Pro\*COBOL のページはありません。Cobaltite は名前のソースのエンコーディングでのバイト（リテラルと同じ）を取り、文字の前で切ります。コードがない文字や複数ある文字があれば、フィールドを不明とします（[input.md](input.md#oraca)）。

- **ガイドの記述。**「This string field holds the filename. At most, the first 70 characters are stored.」、ORASFNML は「holds the length of the filename stored in ORASFNMC」（Programmer's Guide 19、E96466-02、8.4.5.9、8-23）。Figure 8-3（8-20）では PIC X(70)。日本語版 19（F16159-02、`error-handling-and-diagnostics.html`）：「先頭から最長70文字分が保存されます」。
- **NLS_LANG でない理由。** プリコンパイルしたファイルの名前であり、SQLLIB が ORACA を埋めるときにそれを持つのは生成されたプログラムだけです。データベースのデータは関係せず、プログラム自身のデータを NLS_LANG に変換するページもありません。
- **探したが見つからなかったもの。** Programmer's Guide 19（英語 PDF と日本語 HTML）：「ORASFNM」「filename」「file name」「INAME」「NLS_LANG」。名前を持つ生成コードにも、そのエンコーディングにも触れていません。

<a id="acu-window-characters"></a>

## Micro Focus：ACUCOBOL-GT のウィンドウ構文の文字と色（T0034、2026-12-23）

ACUCOBOL-GT のマニュアルは、`DISPLAY WINDOW` の色がウィンドウの中の文にどう効くかは述べていますが、`BOXED`、`DISPLAY LINE`、`DISPLAY BOX`、`SHADOW` をどの文字で描くかは述べていません：それは端末と ACUCOBOL-GT のランタイムの設定に任されており、Micro Focus にはその設定がありません。文字は引き続き拒否します（[compatibility.md](compatibility.md#micro-focus-の画面)）。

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
- **結論（T0330、2026-12-23）。** これらのページのとおりに実行します：ウィンドウの色と輝度はその消去に使い、その中の文の既定値とし、その中のウィンドウが受け継ぎます。REVERSED はウィンドウの中のすべての文の色を入れ替え、文が指定した色も入れ替えます（"every ... statement"）。拒否するもの：REVERSED のあるウィンドウの中の REVERSE-VIDEO とあらゆる輝度、WITH COLOR の中の反転表示、下線、点滅、白の背景（25 または 256）。[compatibility.md](compatibility.md#the-screen-of-micro-focus) を参照。
  - ACUCOBOL-GT の規則を使う理由：Micro Focus はこの構文を ACUCOBOL の構文と呼んでいます（"Your COBOL system provides some support for ACUCOBOL windowing syntax"、Server Express 4.0 SP2 の uiwnsy；Visual COBOL 11.0 の書籍 "ACUCOBOL-GT window syntax"、BKUIUIWNSY）。Micro Focus のページが異なることを述べているところでは、そちらを優先します：WITH COLOR の 0 は既定のランタイムシステム属性、つまり黒地に白（BKUIUIWNSYS003F003；Server Express 4.0 SP2 の uidatt）で、現行のウィンドウの色（6-26 ページ、規則 3）ではありません。
- **検索したが見つからなかったもの。**
  - ACUCOBOL-GT 8.1.3 User Interface Programming（Book 2）：グラフィカルなコントロール（BAR、FRAME、枠のスタイル）だけで、テキストモードのウィンドウの文字はありません。
  - `reference/acucobol/` の extend 9.0 から 10.2 のリリースノート：BOXED は入力フィールドについてだけです（9.2.3 の ECN-4274、9.2.1）。
  - Wayback Machine の `supportline.microfocus.com/documentation/books/acu/813/` の一覧：PDF は Reference Manual、Appendices、User Interface Programming だけです。
- **ダウンロードしたもの。** `reference/acucobol/acucobol-gt-8.1.3-appendices.pdf`。

<a id="ibm-6-5-manuals"></a>
## IBM Enterprise COBOL 6.5：マニュアルと 6.4 からの変更（T0013、2026-12-23）

Enterprise COBOL for z/OS 6.5（2025）の英語の移行ガイド（GC27-8715-04、2026 年 5 月 31 日更新版）と日本語の言語解説書（© 1991, 2025）が `reference/ibm/` に入りました。どちらも Wayback Machine から取得しました。英語の言語解説書（SC27-8713-04）はプログラムでは取得できませんでした。予約語は 6.4 と同じで、文脈依存語が三つ増えています。

- **ファイルの出所。** `publibfp.dhe.ibm.com/epubs/pdf/igy6lr50.pdf`、`igy6mg50.pdf`、`igy6pg50.pdf` は 404（6.4 のファイル名は `igy6lr40` など）。`www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf`、`mg.pdf`、`pgmvs.pdf`、`download/cobolv6r5_en.zip`、`Local_build_files/pdfversion.html` は curl に「IBM notice」ページ（HTTP 403）を返します。IBM Support のページ「Enterprise COBOL for z/OS documentation library」（`ibm.com/support/pages/node/611415`）がこれらのアドレスを載せ、言語解説書を SC27-8713-04 としています。
- **Wayback Machine、2026-12-23。** `docs/en/SS6SG3_6.5/pdf/mg.pdf`（2026-06-07）、`pgmvs.pdf`、`msg.pdf`、`Ent_COBOL_zos_6_5_LPS.pdf` と、`docs/ja/SS6SG3_6.5/pdf/` の `lrmvs.pdf`（2026-06-08）、`mg.pdf`、`pgmvs.pdf`、`cg.pdf`、`perfguide.pdf`、`msg.pdf` があります。英語の `lrmvs.pdf` は `SS6SG3_6.5` にも `SS6SG3_6.5.0` にもなく、文書一式の zip もありません。6.5 の下の日本語 `mg.pdf` は 6.4 の移行ガイド（GC27-8715-03、2022）なので保存していません。プログラミング・ガイドは取得していません。
- **変更の要約は 6.4 までです。** 6.5 の移行ガイドの「Summary of changes」（pp. xvi-xvii）とオンラインの 6.5 言語解説書の同じページ（`SS6SG3_6.5/lr/rlsummvs.html`、web fetch で読んだもの）は 6.4 とその PTF だけを挙げています。6.5 で加わったものはページ「What's new in Enterprise COBOL for z/OS 6.5 and COBOL 6.5 with PTFs installed」（`SS6SG3_6.5/new/sum.html`、web fetch で読んだもの）にあります。

6.5 で言語に加わったもの。ページは日本語の言語解説書（2025）のものです：

- `TYPEDEF` 句と `TYPE` 句、ユーザー定義型（p. 65、`TYPEDEF` p. 242、`TYPE` pp. 243-244）。`TYPEDEF ... STRONG` と型を限定したポインターは PTF PH73209（2026 年 9 月）で加わり、オンラインにしかありません。
- `::` による最上位からの修飾。例 `Move space to A::B::C`（pp. 49-50、69-76）。指標名にも使え、例 `Set mytab2::idx1 to 7`（p. 79）。
- `PROCEDURE DIVISION USING` の `BY REFERENCE` の後の `OPTIONAL`（pp. 267、269）と、省略引数条件 `data-name-1 IS [NOT] OMITTED`（p. 291）。
- `JSON GENERATE` の `COUNT BYTES identifier-11`（pp. 379、383）。
- `FUNCTION ULENGTH` の二つの省略可能な引数（pp. 669-670）。
- VSAMDB ファイル、VSAM の JSON 文書（pp. 142-146 とファイルの各ステートメント）。
- オンラインだけにある、日本語版より後の PTF：指令 `PUSH` と `POP`（PH73031）、UTF-8 と数字項目の `MOVE` と比較（PH69556）。
- 構文ではなくコンパイラー・オプション：`ARCH(15)`、`ARCH(10)` の廃止、既定は `ARCH(11)`。`TUNE` も同じ（移行ガイド p. 187）。`SMARTBIN(NAMES|NONAMES)`、`ADATA(EMBEDDED|SEPARATE)`（PH70635）、`TERM(SOURCELINE)`（PH72005）。`cjbuild` はデータ・セットに出力する DLL に「LIB」を付けなくなりました（移行ガイド p. 189）。

予約語、6.4 と 6.5 の比較：

- **予約語の表は変わっていません。** 6.4 の言語解説書（SC27-8713-03、Table 83、pp. 761-778）の潜在的予約語 61 語と規格のみの予約語 52 語は、オンラインの 6.5 のページ「Reserved words」（web fetch で読んだもの）と同じです。日本語の 6.5 言語解説書（pp. 773-787）で読めた行は列も同じです。pdftotext が CMap なしでは読めないフォントで印刷された 49 行は、日本語版に欠けている 6.4 の語の数と一致します。
- **`TYPEDEF` は 6.5 でも潜在的予約語のままです**。6.5 にはこの句があるのにです：日本語の言語解説書 p. 786、オンラインのページ、そして移行ガイドでは `TYPEDEF` と `::` が RFD、「reserved for future development」です（付録 B、pp. 295、298）。`TYPE`、`OPTIONAL`、`OMITTED` は 6.4 ですでに予約語です。`STRONG` は表にありません。
- **文脈依存語。** 6.4（Table 84、p. 779）は 18 語。日本語の 6.5 版（p. 788）は `IGNORING`（`JSON PARSE`）を加え、オンラインのページはさらに `CODEPAGE`（`ENCODING` 句）と `STRONG`（`TYPEDEF` 句）を加えています。`CODEPAGE` と `IGNORING` は 6.4 版の構文にすでにあり、表に載っていなかっただけです。

探したが見つからなかったもの：上のアドレス、および Wayback Machine のロケール en、de、zh、es、it、ko、pt-br、zh-tw の下の英語の 6.5 言語解説書（fr はアーカイブがオフラインでした）。

<a id="national-items-of-other-dialects"></a>

## 他の方言：国別項目、DBCS 項目、PIC U 項目（T0042、2026-12-23）

NetCOBOL、COBOL2002、ILE COBOL、ACUCOBOL-GT、RM/COBOL、ISO の草案、Enterprise COBOL 6.4 のマニュアルは、国別項目、DBCS 項目、`PIC U` 項目がどのエンコードをとるかに答えています。結論は [compatibility.md](compatibility.md#他の方言の国別項目と-dbcs-項目) にあります。二点が不明のままです。

- **`reference/` で読み、答えがあったもの。**
  - NetCOBOL：Language Reference 12.2（B1WD-3477-04ENZ0）、1.2.3.4、1.2.4、4.2.3.4、5.4.4、5.4.9、6.3.4；ユーザーズガイド V13.0 Windows（B1WD-3698-01Z0）、6.2.3、6.2.4、6.3、A.3.14、A.3.36、A.3.42、M.4.1。
  - COBOL2002：言語 拡張仕様編 04-70（3021-3-605-60）、1.2、1.2.1、表 1-1、1.6.4、1.6.5、24.3.5、25.5.1；使用の手引 手引編（3021-3-602-50）、27 章。
  - ILE COBOL Language Reference 7.3（SC09-2539-09）、pp. 7–11、34、180、186、240。
  - ACUCOBOL-GT 8.1.3 Reference Manual（p. 5-52）と Appendices（B-10、B-11、H-44、H-107）；extend 9.0 から 10.2 のリリースノート（10.1 の ECN-4363）。
  - RM/COBOL 12 Language Reference（pp. 124、140）と User's Guide（p. 374）。
  - ISO/IEC FCD 1989:2001 と 2009 年の CD 1.2、8.1.1。
  - Enterprise COBOL 6.4 Language Reference、pp. 7–8、Programming Guide、CODEPAGE、pp. 353–354。`PIC U` の拒否（T0333）には Language Reference の p. 176（1 文字 4 バイト）、p. 195（`DYNAMIC LENGTH`）、p. 207（`BYTE-LENGTH`）。
  - ANSI X3.23-1985（FIPS PUB 21-2）、5.9.4、p. VI-29：データの項類は五つで、国別はありません（T0333）。
- **ダウンロードしたもの。** NetCOBOL V12.2 ユーザーズガイド Linux(64)、J2UL-2305-03Z0 を resources.global.fujitsu から（200、PDF）、Linux での `ENCODE` の省略値のために取得し、`reference/fujitsu/j2ul-2305-03z0.pdf` に保存。同じファイルは software.fujitsu.com と www.fujitsu.com/jp では PDF ではなく Vercel のセキュリティチェックのページを返し、Wayback Machine には保存がありませんでした（`2024id_`）。
- **探したが見つからなかったもの。**
  - ACUCOBOL-GT：8.1.3 の Reference Manual と Appendices で「national」「PIC N」「DBCS」「double-byte」「UTF-16」：国別項目はありません。www.microfocus.com の extend-acucobol 9.2.5 のページ（BKRFRFDATAS043、BKUSUSCOMPUS2.2.10）はリダイレクトの後「Access Denied」を返し、Web 検索でも ACUCOBOL-GT の国別項目についての docs.rocketsoftware.com のページは見つかりませんでした。
  - RM/COBOL 12：Language Reference と User's Guide で「national」「PIC N」「unicode」「UTF-16」：TERM-ATTR の端末の DBCS だけです。
  - COBOL2002：`-UniObjGen` も `-JPN,V3JPNSpace` もないときの国別の空白は 24.3.5 の例だけが示し、そのオプションの説明は `-CompatiV3` にも触れています。1.2.1 と表 1-1 は `-UniObjGen` の場合だけを示します。AIX の EUC 環境での `PIC N` のエンコードは示されていません（25.5.1 は関数だけを挙げます）。標準仕様編は `reference/` にありません（上の [Hitachi：標準仕様編](#hitachi-functions) を参照）。
  - Hitachi と Fujitsu：`reference/` のどのマニュアルにも `PIC U` はありません。

<a id="ja16sjis-round-trip"></a>

## Pro\*COBOL：Shift-JIS の表ごとに違う JA16SJIS のコードと、文字でないバイト（T0328、2026-12-23）

データベースが JA16SJIS で NLS_LANG も JA16SJIS のとき、Oracle は文字でないバイトも含めてすべてのバイトをそのまま保存し、`run` とコンパイルしたプログラムも同じです。Java はサーバーが UTF-8 に変換したものを受け取るので、知りえない値は拒否しますが、テキスト末尾で落とされた第 1 バイトは見えません。

- 最初に調べたのは Database Globalization Support Guide 19（E96349-17）で、`reference/oracle/dl-nls/` に保存しました：
  - 表 A-4 "Recommended ASCII Database Character Sets"（GUID-9529D1B5）：JA16SJIS は "Shift-JIS 16-bit Japanese"、MB、ASCII、UDC。JA16SJISTILDE は "The same as JA16SJIS except for the way that the wave dash and the tilde are mapped to and from Unicode"。23 のガイドも同じです。
  - 付録 A の "Character Sets"（GUID-344E34CA）："Oracle Database does not document individual code page layouts"。文字の集合とコードポイントは Oracle Locale Builder で見ることになっています。したがって X'815F'、X'817C'、X'8191'、X'8192'、X'81CA' のマッピングはどのガイドにもなく、実測したものです（`sql/nls.rs`、T0251）。
  - "Character Sets with User-Defined Characters"（GUID-EB114CE0）：Shift-JIS はユーザー定義文字に 1880 のコードポイント X'F040' から X'F9FC' を確保し（表 12-1）、JA16SJIS は 1880（表 12-2）。"User-Defined Character Cross-References Between Character Sets"（GUID-F40ADCD2）："the Shift-JIS UDC value F040 and the IBM Host UDC value 6941 are mapped to the same Unicode PUA value E000"。
  - "Data Conversion for Thin Drivers" の表 7-6（Programming with Unicode、GUID-B53EF51C）：データベースの文字セットが US7ASCII、WE8ISO8859P1、WE8DEC、WE8MSWIN1252 でないとき、CHAR データは "conversion between the UTF-16 encoding of a Java string and UTF-8 happens in the thin driver. Then, conversion between UTF-8 and the database character set happens in the database server."
- JA16SJIS の Oracle AI Database Free 23.26.4（`tools/oracle-db.sh` のポート 1522）で実測。各コードを `UTL_RAW.CAST_TO_VARCHAR2` とホスト変数で入れ、取り出しました（tests/oracle-sjis の `round-*`、`invalid-*`）：

| バイト | 保存 | `run`、コンパイル | JDBC getString | Java |
| --- | --- | --- | --- | --- |
| 8160 815F 817C 8191 8192 | 同じ | 同じ | U+301C U+FF3C U+FF0D U+FFE0 U+FFE1 | 同じバイト |
| F040 F9FC | 同じ | 同じ | U+E000 U+E757 | 同じバイト |
| 81CA | 81CA | 81CA | U+FFE2 | 拒否：X'EEF9'、X'FA54' もある |
| 8540 | 8540 | 8540 | U+FFFD U+0040 | 拒否 |
| 81AD | 81AD | 81AD | U+FFFD | 拒否 |
| 8220 | 8220。ホスト変数からは空白が除かれて 82（PICX=VARCHAR2） | 同じ | U+FFFD | 拒否 |
| EAA7 | EAA7 | EAA7 | U+4953 | 拒否 |
| 4182 | 4182 | 4182 | U+0041 | X'4120'：未対応 |
| 82 | 82 | 82 | NULL | 未対応 |

- JDBC が受け取る文字は、`sql/nls.rs` が UTL_I18N で取ったものと同じです。試したコードのうち CP932 と JA16SJIS が違うのは X'8160' だけです。
- 欠陥：サーバーは UTF-8 に変換するとき、テキスト末尾の JA16SJIS の第 1 バイトを落とし、それだけなら NULL にします。Java は受け取った値からそれが分かりません。上の表の Java の列は T0328 のときのものです。いまは問合せがサーバーから格納されたバイトを受け取り（T0337）、ホスト変数のテキストは `UTL_RAW.CAST_TO_VARCHAR2` の中の RAW として送ります（T0350）。そのため `invalid-*` は Java でも `run` と同じで、tests/oracle_sjis.rs の `JAVA_NOT_YET` は空です。RETURNING とブロックがホスト変数に返す値もそのバイトとして受け取ります（DUMP、UTL_RAW.CAST_TO_RAW、T0353）。包みが届かない LONG の列、カーソル変数の列、ブロックが返すホスト表、テキストを持つ CALL は、ドライバが文字としてしか返さないので拒否します（[java.md](java.md)）。
- テスト：`two_codes_of_one_character_in_ja16sjis` と `jdbc_gets_what_the_server_converts_guid_b53ef51c`（apps/cobaltite-cli tests/oracle_sjis.rs）。

<a id="hitachi-call-constants"></a>

## 日立 COBOL2002：CALL の引数としての定数（T0024、2026-12-23）

標準仕様編の CALL 文（10.8.4）は今も入手できませんが、拡張仕様編の 25.4.5 が CALL の取る定数を示しています：`BY CONTENT` と `BY VALUE` で取り、`BY REFERENCE` では取らず、`NULL` は `BY VALUE` だけです。以前の読み（定数は `BY VALUE` だけで `NULL` はない、16.3.2 による）は誤りでした。結論：[compatibility.md](compatibility.md#constants-as-arguments-of-call-in-cobol2002)。

- **見つかったもの。**
  - 04-70 の言語 拡張仕様編（3021-3-605-60）、25.4.5「CALL 文の引数指定の拡張」、p. 502：形式で `定数3` が `BY CONTENT`、`定数4` が `BY VALUE` の下にあります。構文規則 1「定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数 NULL も指定できる」。一般規則 3：`定数3` は `[BY REFERENCE]` で受け取られ、「(a) 英数字定数：指定した定数と同じ長さの項目 (b) 数字定数／表意定数 ZERO：4 バイトの 2 進項目 (c) 浮動小数点定数：USAGE COMP-2 の項目」。「標準仕様編 10.8.4 CALL 文」を参照しています。
  - 同じ文が 3021-3-605-40（p. 426）と -50（p. 503）の 25.4.5、3020-3-D45-Q0（2017。PDF と HTML ページ GD450550、図 ZU352700.GIF）の 26.4.5、3020-3-D45-J0（2013。HTML ページ GD450532、同じ図の描き直し）の 24.4.5 にあります。
  - 25.1.4 表意定数（POINTER 項目）、一般規則 1 (e)：NULL は「CALL 文，INVOKE 文の BY VALUE に指定する定数」に書けます（04-70 p. 484。-Q0 の 26.1.4、GD450535。-J0 の 24.1.4、GD450517）。
  - 使用の手引 手引編 3021-3-602-50、17.1.3 (2)「CALL 文での定数指定の引数」、pp. 345-346、-30 と -40 も同じ：「数字定数，および ZERO は 4 バイトの 2 進形式」「浮動小数点数字定数は，倍精度浮動小数点形式」「AIX(32)，Linux(x86)の場合，NULL はポインタ（4 バイト 2 進形式）」「AIX(64)，Linux(x64)の場合，NULL はポインタ（8 バイト 2 進形式）」。表 17-1 は定数ごとに受け取れる項目を示し、`NULL` は指標、アドレス、ポインタの項目です。このページは `BY VALUE` だけを扱い、Windows での `NULL` の大きさは書いていません。
  - 3020-3-D45-Q0 で 10.8.4 を挙げるほかのページが加えるのは：USING の浮動小数点項目（6.8.2 (3)）、19〜38 けたの項目（21.9.5、21.11.2）、動的長基本項目（22.6.2）、OLE オブジェクト（18.4 (2)）、プログラム名（26.1.6）、`NULL`（26.1.4）、`-UscoreStart` での下線付き定数（26.4.6）だけです。使用の手引が 10.8.4 (3) を挙げるのは CALL での例外についてだけです。
- **探したが見つからなかったもの**（10.8.4 そのもの）：
  - `reference/hitachi/`（COBOL2002 の PDF 七つ）の全文で「10.8.4」：上の参照だけ。
  - Web 検索、2026-12-23：「COBOL2002 言語 標準仕様編 CALL文 10.8.4」「site:itpfdoc.hitachi.co.jp COBOL2002 CALL文 BY CONTENT 定数」「"標準仕様編" COBOL2002 日立 CALL文 PDF」「日立 COBOL85 言語 マニュアル CALL文 itpfdoc」「itpfdoc.hitachi.co.jp manuals link cobol_CDRM」：拡張仕様編、使用の手引、ユーザーズガイドの各版だけ。
  - https://itpfdoc.hitachi.co.jp/manuals/link/cobol_CDRM3203A0/、CD-ROM のファイル：知られているのは `WUSERS2/c3D4290.PDF`（使用の手引 手引編 3000-3-D42-90、2011、UNIX。テキスト層に使える日本語がない）だけ。フォルダは 302 で一覧に飛び、一覧は 401 を返します。推測した名前（`WUSERS1`、`WUSERS3`、`WLANG`、`WSTD`、`WEXT`、`WGRAM`、`WREF` など、`c3D40`…`c3D45` + `90`）：404。Wayback CDX で `itpfdoc.hitachi.co.jp/manuals/link/`：`cobol_CDRM3203A0` の下はその PDF と `WUSERS2.epub` だけ。
  - https://itpfdoc.hitachi.co.jp/manuals/3000/ の 3000-3-D40、D41、D43、D44 の PDF（版 10〜90 と A0〜M0）：404。
  - 2026-12-17 と -18 の標準仕様編の検索（[hitachi-functions](#hitachi-functions)）は繰り返していません。
- **ダウンロードしたもの。** `reference/hitachi/3020-3-d45-j0/` と `3020-3-d45-q0/`：上の HTML ページとその図、目次ページ GD450001。
- **Cobaltite にとっての意味。** T0339 で対応済み：`calls.numeric-literals = "hitachi"` は `BY CONTENT` の定数を受け付け、`BY REFERENCE` の定数を拒否します。`calls.null-arguments = "pointer-by-value"` は `NULL` を `BY VALUE` でだけ受け付けます。理由には 25.4.5 を挙げます（[compatibility.md](compatibility.md#constants-as-arguments-of-call-in-cobol2002)）。表 17-1 は、テキスト層に日本語がないため、3021-3-602-50 を描画した 345-346 ページから読みました。

<a id="ibm-numcheck-arith-extend-gnucobol-callfh-remove"></a>

## IBM の ABD 付き NUMCHECK と ARITH(EXTEND) の浮動小数点、GnuCOBOL の CALLFH と REMOVE（T0047、2026-12-23）

`ABD` 付きの `NUMCHECK` は、2 進項目でもゾーン 10 進やパック 10 進の項目でも拒否のままです。`ARITH(EXTEND)` の浮動小数点は、マニュアルが `ARITH(COMPAT)` と同じにする場合だけ実行します。GnuCOBOL では単独の `CALLFH` と `CALLFH"EXTFH"` を受け付け、ほかのハンドラーと `REMOVE` は拒否のままです（[compatibility.md](compatibility.md#options-in-the-source)）。

- **NUMCHECK、書かれていること。** 6.4 の Programming Guide（SC27-8714-03）の "NUMCHECK"、388-392 ページ：各文がデータを使う前の "sending data items" の検査；ZON、PAC、BIN（"similar to ON SIZE ERROR" のコード、COMP-5 は除く）、ALPHNUM、LAX、MSG、ABD；コンパイル時に無効とわかる検査は "a compile-time error-level message" になり、"the check is removed regardless of whether MSG or ABD is in effect"；"There may be fewer messages at higher OPT levels"（389 ページ）。"Checking for incompatible data"、53-54 ページ：クラス検査は符号も NUMPROC に照らして調べます。
- **NUMCHECK、6.4 の Migration Guide（GC27-8715-03）。** xl ページ（6.3 の変更）："invalid data found at compile time will produce a compile-time error message and the check will be removed"；172 ページも同じ；xli ページの PH08642（冗長な検査の削除、一部はコンパイル時）、PH11667（TRUNC(BIN) での BIN）。異常終了の IGZ メッセージは示されていません。
- **NUMCHECK、書かれていないこと。** 添字、部分参照の指定、DISPLAY や比較のオペランド、OCCURS DEPENDING ON の目的語、PERFORM TIMES や VARYING、SET、GO TO DEPENDING ON が "sending data item" かどうか；コンパイラーがコンパイル時に見つけて取り除く検査はどれか。調べたもの：6.4 と 6.2 の Programming Guide（SC27-8714-01）、6.4 の Language Reference（NUMCHECK なし）、6.4 と 6.5 の Migration Guide（GC27-8715-04）、6.4 の Performance Tuning Guide（SC27-9202-02、22 ページ："IS NUMERIC class tests ... whenever a numeric data item is used as a sender"）。
- **ARITH(EXTEND)、書かれていること。** 6.4 の Programming Guide、794-800 ページの "Intermediate results and arithmetic precision" と "Floating-point data and intermediate results"：拡張モードでは "if all receivers and operands are COMP-1 data items and the expression contains no multiplication or exponentiation operations" なら単精度、COMP-1 か COMP-2 だけで COMP-2 が少なくとも 1 つありそのような演算がなければ倍精度、"in all other cases, extended precision"；互換モードでは同じ条件で単精度、ほかは倍精度。したがってこの 2 つの場合はどちらのオプションでも同じに計算され、Cobaltite はそれを実行します。
- **ARITH(EXTEND)、書かれていないこと。** 拡張精度の各演算が 16 進数を何桁保ち、どう丸めるか；固定小数点の受け取り側が何桁を受け取るか（"Conversions and precision" には COMP-1 の 9 と COMP-2 の 18 だけ）；拡張精度での浮動小数点の関数の結果。調べたものは上と同じ；Principles of Operation（SA22-7832-13）は命令を説明しますが、コンパイラーがどれを使うかは示しません。
- **GnuCOBOL の CALLFH、cobc 3.2 で実測**（Windows の MSYS2 版）：`$SET CALLFH`、`CALLFH"EXTFH"`、`CALLFH(EXTFH)`、`CALL-FH "EXTFH"`、`>>SET CALLFH"EXTFH"` では `cobc -C` は `cob_extfh_*` の呼び出しを生成せず、ないときと同じです。`-fcallfh=EXTFH` も同じです。`CALLFH"MYFH"` と `CALLFH"extfh"` は OPEN、WRITE、READ、CLOSE のたびにそのプログラムを呼び出し（`cob_extfh_open (MYFH, …)`）、それがないとリンクに失敗します。`NOCALLFH` は前のハンドラーを取り消しません。GnuCOBOL 3.2 のマニュアルにあるのは "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module" だけです；テストスイート（`run_file.at`）は `-fcallfh=EXTFH` で "back to our own EXTFH entry point" とし、C のハンドラー `TSTFH` でもコンパイルします。
- **GnuCOBOL の REMOVE、cobc 3.2 で実測。** どの `$SET REMOVE` でも（"TITLE"、(TITLE)、予約語でない語；`-std=default`、`mf`、`ibm`）、Windows では cobc はメッセージなしに状態 127 で終わり、Linux（EC2 の版）では "unknown (signal)" と浮動小数点例外になります。マニュアルは REMOVE を説明していません（`-fno-reserved=word` だけ）；`syn_misc.at` はこの形式を有効としていますが、そのテストはほかの行のためにコンパイルに失敗します。

<a id="jdbc-stored-bytes-ja16sjis"></a>

## Java の Pro\*COBOL：JA16SJIS のデータベースで CHAR データの格納バイトを JDBC で得る方法（T0334、2026-12-23）

thin ドライバーには、JA16SJIS のデータベースで CHAR データの格納バイトを得る設定がありません。サーバーなら得られます。問合せの CHAR、VARCHAR2 の各列を `UTL_RAW.CAST_TO_RAW` で囲むと、X'4182'、X'82'、X'8790' を含め、格納されたバイトがすべて返ります。

- 調べたもの、Oracle Database JDBC Developer's Guide 19：
  - 21.2.3 "About Defining Column Types" の表 21-1（GUID-4E1011BD）：CHAR、VARCHAR2 の列は CHAR か VARCHAR にしか定義できず、バイナリ型にはできません。`defineColumnType` は 12.1 から非推奨です。
  - 19 "Globalization Support"（GUID-CE02B998）と 4.4.3 "Class oracle.sql.CHAR"（GUID-CFA6BCB6）、`reference/oracle/jdbc-19-developers-guide/` に保存済み：クライアントの文字セットを決めるプロパティはありません。
  - `oracle.jdbc.OracleConnection` の Javadoc（19 と 23）：クライアントの文字セットについて文書化されたプロパティはありません。クラスにはプロパティ `JDBCDriverCharSetId` がありますが、Javadoc にはありません。
- サーバー側で調べたもの：PL/SQL Packages and Types Reference 19、UTL_RAW の "CAST_TO_RAW Function"（GUID-E837A246）："The data itself is not modified in any way, but its datatype is recast to a RAW datatype"。また SQL Language Reference 19：
  - DUMP（GUID-A05793C9）：`start_position` と `length` で内部表現のバイトを選びます。
  - SUBSTR（GUID-C8A20B57）：SUBSTRB はバイトで数えます。
  - SELECT（GUID-CFA006CA）：列別名のリスト付きの `subquery_factoring_clause`。
- JA16SJIS の Oracle AI Database Free 23.26.4（ポート 1522）で、ojdbc11 23.26.4 を使い、orai18n.jar なしとありで測定：

| 方法 | X'4182' | X'82' | X'8790' |
| --- | --- | --- | --- |
| getBytes、getBinaryStream、getAsciiStream | 41 | NULL | E28992（UTF-8） |
| defineColumnType VARBINARY、BINARY、RAW | 41 | NULL | E28992 |
| プロパティ `JDBCDriverCharSetId=832` | orai18n.jar なしで ORA-17056、ありで 41 | | |
| `UTL_RAW.CAST_TO_RAW(col)` | 4182 | 82 | 8790 |
| `UTL_I18N.STRING_TO_RAW(col)`、`DUMP(col, 16)` | 4182 | 82 | 8790 |

- サーバー側の方法の制限（実測）：
  - SQL の RAW は最大 2000 バイトです。それより長い値の CAST_TO_RAW は ORA-06502 になり、それに対する UTL_RAW.SUBSTR も同じです。
  - SUBSTRB は両端で切れた半分の文字を空白にするので、値を分割するのには使えません。第 2000 バイトをまたぐ X'8790' は、両半分とも X'20' になって返ります。
  - `DUMP(col, 16, start, length)` は正確なバイトを返します。その文字列は 3996 文字で黙って切れるので、1 回あたり約 1300 バイトまでです。開始位置が末尾を越えると NULL です。
  - CHAR 列は末尾の空白付きで返り、NULL は NULL のまま、NUMBER はその文字列になります。
- 列が分からない問合せは `WITH W (C1, …, Cn) AS (<query>) SELECT …, UTL_RAW.CAST_TO_RAW(Ci), … FROM W` で包めます。列は実行前に `getMetaData` で得ます。ランタイムは DATE と RAW のためにすでにそうしています。実測：
  - 同じ名前の 2 列、`SELECT *`、問合せ自身の WITH、UNION ALL、ORDER BY（行は順序を保つ）、FETCH FIRST、バインド変数で動きます。
  - WITH の中の FOR UPDATE は ORA-00907 です。外側の問合せの後なら動きます。
- 包み方のその他、T0337 のプローブで両方のデータベース（ポート 1521 と 1522）で実測、2026-12-23：
  - 外側の問合せの後の、表の列の FOR UPDATE OF は ORA-00904 です。別名（Ci）の OF なら動きます。NOWAIT、SKIP LOCKED、WITH の中の ORDER BY と外側の FOR UPDATE も動きます。
  - LONG の列は WITH を通ります。WITH の中の CURSOR 式は ORA-22902 です。
  - NULL の DUMP はテキスト `NULL` です。バイトは小文字の 16 進で、先頭のゼロはありません（`Typ=1 Len=2: a,41`）。
  - `getPrecision` は VARCHAR2(10 BYTE) にも VARCHAR2(10 CHAR) にも 10 を返すので、列のバイト数はそこからはわかりません。
  - tests/oracle-sjis の `raw-long`、`raw-cursor`、`raw-dynamic`、`raw-forupdate` で固定しています。`raw-forupdate` は 2 つ目の接続から NOWAIT で、`run` で結合の FOR UPDATE OF がどの行をロックするかを確かめます。Java はこれを拒否します。
- ブロック、RETURNING、送信（実測）：
  - `RETURNING UTL_RAW.CAST_TO_RAW(col) INTO ?` でバイトが得られます。ブロック内の CAST_TO_RAW でも同じです。
  - VARCHAR2 の OUT バインドを VARBINARY で登録すると、16 進として読まれます（ORA-06502）。
  - `setBytes` で `UTL_RAW.CAST_TO_VARCHAR2(?)` に送ったバイトはそのまま格納されます：X'8790'、X'4182'、X'82'。
- テスト：`jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246`（apps/cobaltite-cli tests/oracle_sjis.rs、プローブ tests/jdbc/SjisRaw.java）。Java ランタイムは T0337 から、問合せの CHAR と VARCHAR2 の列にこの方法を使います（`CobolDatabase.raw`）。

<a id="ja16sjis-first-byte"></a>

## Pro\*COBOL：第 2 バイトのない JA16SJIS の第 1 バイト（T0335、2026-12-23）

第 2 バイトのない JA16SJIS の第 1 バイトを、Oracle は 55 個すべての第 1 バイトについて同じ規則で変換します。後に続けられないバイトの前では 2 バイトで 1 つの U+FFFD、テキストの末尾では落とされ、単独ではテキストが NULL になります。`sql/nls.rs` も同じにしますが、単独の第 1 バイトと末尾の空白の前の第 1 バイトは拒否します。

- 先に調べたもの：Database Globalization Support Guide 19 はマルチバイト文字セットで文字でないバイトについて何も書いておらず、Oracle は "does not document individual code page layouts" としています（GUID-344E34CA）。`sql/nls.rs` の対応は UTL_I18N で取ったもので（T0251）、UTL_I18N は末尾の第 1 バイトをエラーにするため、これまで「不明」として拒否していました。
- T0328 は JA16SJIS のデータベースで、サーバーが JDBC thin ドライバ向けに UTF-8 へ変換した結果を測りました（Table 7-6、GUID-B53EF51C）：X'4182' は A、X'82' は NULL、X'8220' は 1 つの U+FFFD です（[前節](#ja16sjis-round-trip)）。
- ここで測ったのは Pro\*COBOL が得るものです：NLS_LANG が JA16SJIS の OCI がホスト変数を AL32UTF8 の Oracle AI Database Free 23.26.4（`tools/oracle-db.sh` のポート 1521）に送り、保存されたバイトを RAWTOHEX で読みました（tests/oracle の `sjisend`、`sjislead`、`sjiscut`）：

| ホスト変数のバイト | 保存結果 | 対象 |
| --- | --- | --- |
| X'41' と第 1 バイト | 41 | 55 個すべての第 1 バイト |
| 第 1 バイト、X'00' から X'3F'・X'7F'・X'FD' から X'FF' のバイト、A | EFBFBD41 | 3740 個すべて（55 × 68） |
| それ自体が文字でない X'85'・X'86'・X'EB'・X'EC'・X'EF'、そのようなバイト、A | EFBFBD、そのバイト（X'FD' から X'FF' は EFBFBD）、41 | 340 個すべて |
| `PIC X(1)` の X'82' | NULL | |
| `PIC X(2)` の X'8220' | NULL：空白が先に取り除かれ（PICX=VARCHAR2、10.2、14-25）、そのあと X'82' が落とされる | |
| X'82A082' | E38182 | PL/SQL ブロックから送っても同じ |

- `sql/nls.rs` が拒否するもの（メッセージにこれらの測定を書きます）：単独の第 1 バイト。NLS_LANG の文字セットのデータベースはこれを保持し（GUID-372A5104）、前に文字がないため、どのバイトが変わるかを示せません。末尾の空白の前の第 1 バイト。Pro\*COBOL は送る前に `PIC X` の空白を取り除きますが、Cobaltite は先に文字を読むため（sql.rs の `host_text`）、2 つの規則を合わせると Oracle が NULL にするところで U+FFFD になってしまいます。
- 測っていないもの：JA16EUC は拒否のままです（GUID-344E34CA）。PL/SQL インタプリタは U+FFFD を含むテキストをすべて拒否するため（sql/interpreted.rs）、`sjislead` はデータベースとだけ実行します。
- テスト：`a_first_byte_without_its_second_t0335`（sql/nls.rs）、tests/oracle の `sjisend`（`sjisend.interpreter` 付き）、`sjislead`、`sjiscut`。

## 定数の分離符：`&` の前後の空白とほかのベンダー（T0321、2026-12-23）

- **Micro Focus の現在のページ。** Concatenation Expressions（HRLHLHCLANU014F006、Enterprise Developer 2.1 から 11.0）は空白について何も述べていない。Separators（HRLHLHCLANU904）は終了区切り記号の後に来てよいもの、開始区切り記号の前に来てよいものを挙げており、`&` はその中にない。
- **Micro Focus の古いページ。** MPE/iX 5.0 向けに再版された COBOL for UNIX の Language Reference（`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-6.htm`、1994 年 4 月版）の "Definition of the Concatenation Operator"：「&」は直前と直後に分離符の空白が必要。Net Express 3.0 の `lrclan` と Mainframe Express 3.0 の `lhclan` は現在のページと同じで、空白の規則はない。
- **ほかのベンダー。** ISO/IEC FCD 1989:2001 8.7.3（p. 120）、NetCOBOL V11.1 Language Reference 1.2.1（p. 3）、RM/COBOL 12 Language Reference Manual の Separators（p. 6、7）。`&` は分離符ではない。
- **ほかの方言の分離符と演算子。** ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4（p. 2-8、2-9）、p. 6-6、RM/COBOL 12 の p. 6、7、205、NetCOBOL V11.1 の p. 2、3、242、ILE COBOL 7.3（SC09-2539-09）の p. 40、228、NonStop COBOL 862332-003 の p. 58、274、IBM Enterprise COBOL 6.4 の p. 50、267。
- **Hitachi。** `reference/hitachi/` の COBOL2002 マニュアル（拡張仕様編 3021-3-605、使用の手引 3021-3-602、3000-3-D55、3000-3-D70、3020-3-D45）は、VOS3 互換のオプション（`-V3RecEased,QuoteCheck`）を除いて分離符について述べていない。拡張仕様編は標準の文法を「COBOL2002 言語 標準仕様編」に譲る。関連マニュアルは 3021-3-600 から 3021-3-609（PDF から書名は取り出せない）で、600 から 605 のうちオンラインにない唯一の 3021-3-604 をその巻とみなす。itpfdoc.hitachi.co.jp（2026-12-23）では 3021-3-600（`3021360010`）、3021-3-601（`3021360110`）、3021-3-603（`3021360310`）、3021-3-605（`3021360560`）の HTML は応答するが、NN が 00 から 99 の `manuals/3021/30213604NN/INDEX.HTM` と NN が 00 から 60 の `H03604NN.PDF` は 404 であり、Wayback Machine の CDX は応答しなかった。3021-3-605-60 のはじめに（`GD450002.HTM`）は、COBOL2002 が「COBOL2002 規格（ISO/IEC 1989:2002）の主な機能に対応」し、COBOL85 互換のオプションでは ISO 85 の上位水準に準拠すると述べる。したがって PM の決定（未知の規則は受け入れない）どおり、Hitachi は ISO 2002 の 8.3.2 と 8.7 により報告する。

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
  - 予約語表は `BYTE-LENGTH` をレベル 22（8.0）としますが、6.0 の PICTURE ページにはすでに BYTE-LENGTH 指定があります（[dialect-versions.md](dialect-versions.md)）。
  - UNIX で UTF-8 以外のロケール（本番の Shift_JIS など）のとき `DISPLAY-PICU"ANSI"` が何を表示するか：ページはコード ページ 1252 しか挙げません。
  - UTF-8 から英数字への MOVE は、HRLHLHPDFA02 の MOVE 表と概説 GUID-ED574236 を突き合わせて読む必要があります。
- **ダウンロード**（`reference/micro-focus/t0346/`）：6.0 と 11.0 の UTF-8 データ、8.0 と 9.0 の DISPLAY-PICU、6.0、7.0、8.0 の新機能、7.0 と 8.0 の指令一覧、ED 2.2 Update 2 の ULENGTH。
- **探したが見つからなかったもの。**
  - amc の DISPLAY-PICU（GUID-D7ABC936）：`VC60`、`VC70`、`ED60`、`VC120` は 404。`VC120` の UTF-8 データ（GUID-ED574236）も 404（amc に 12.0 はない）。
  - `ED21`、`ED22`、`ED22U1`（`html/`）の ULENGTH（GUID-B1074B5A）は 404。Visual COBOL 2.2 Update 2 の新機能（GUID-AD5D0C55）は U 関数に触れていません。
  - `reference/` の Visual COBOL 3.0 から 5.0、Enterprise Developer 2.1 から 5.0 の言語リファレンスに PIC U、USAGE UTF-8、BYTE-LENGTH はありません。
- **これを固定すべきテスト**（実装または拒否するタスクが追加）：各テストがページを名指しします。少なくとも HRLHLHPDF40G、GUID-ED574236、GUID-03D75585、HRLHLHPDF40R、HRLHLHPDFA02、HRLHLHPDF60C、HRLHLHPDF40V、HRLHLHPDF70O、GUID-D7ABC936、HRCDRHCDIR4E（`MF"21"` 未満では PIC U を拒否し、それ以降は受け付ける）。U 関数はレベル 18 から、GUID-B1074B5A。

<a id="rm-run-rules"></a>
## RM/COBOL：プログラムを実行する規則（T0040、2026-12-24）

すべてのプログラムが必要とする 6 つの規則を RM/COBOL 12 のマニュアルから決めました。残りの 22 はマニュアルになく、それに依存する部分だけを拒否します（[RM-run.toml](../../crates/cobaltite-rules/rules/RM-run.toml)）。

- **決まったもの**（Language Reference Manual 第 2 版「LRM」、User's Guide 第 2 版「UG」）：
  - `run.division-by-zero = "undefined"`：ゼロ除算は「always causes a size error condition」で、SIZE ERROR がなければ受け取り側は「are undefined」です（LRM p. 202）。
  - `run.invalid-zoned = "error"`、したがって `run.zoned-moves = "by-value"`：「No checking is done ... results are undefined」（LRM p. 203、Incompatible Data）。
  - `run.return-code = "s9(4)-binary"`：RETURN-CODE は `PICTURE S9999 COMP-4` です（LRM p. 21）。RM/COBOL は「treats index data items as if they contained occurrence numbers」（LRM p. 407）ので、指標データ項目は出現番号を 4 バイトで持ちます（UG p. 168）。
  - `run.data-without-value = "spaces"`：埋め文字（既定は空白）は WORKING-STORAGE の VALUE のない項目に入ります（F オプション、UG p. 205、FILL-CHARACTER、UG p. 367）。EXTERNAL レコードもそのような項目ですが、規則では LOW-VALUES になるため拒否します。
  - `run.length-digits = "as-needed"`：LENGTH OF は「may be used wherever an integer literal may be used」（LRM p. 17、p. 149）。
- **マニュアルにないもの**（必要なところで拒否）：
  - `run.arithmetic`：COMPUTE 以外では作用対象の合成桁数が最大 30 桁（LRM pp. 201, 292）、「The maximum guaranteed precision for mathematical calculations is 36 decimal digits」で、べき乗は 18 桁です（UG p. 448）。商が小数を何桁持つか、それより長い中間結果をどう切るかは書かれていません。加算、減算、乗算だけで各結果が 30 桁以下の式は規則のどの値でも正確に計算されるため実行し、除算、べき乗、それより長い結果は拒否します。
  - `run.comp-5`：COMP-5 は機械のバイト順の BINARY で（LRM pp. 143-144）、合う値がありません。`run.program-names`：CALL は名前が「matches」するプログラムを探しますが（UG p. 240）、大文字小文字を区別するかは書かれておらず、語であるプログラム名の値は大文字です（LRM p. 21）。`run.accept`、`run.display-numbers`、`run.pointers`、すべてのファイルが依存する 5 つの `run.files.*`、RM/COBOL に該当機能がない規則（関数、Debug、Report Writer、表の SORT）：RM-run.toml を参照。
- **算術について探したが答えがなかったもの**：`reference/rm-cobol/` の 7.5、8.0、9 の言語リファレンスと 7.5、8.0、9 のユーザーズ ガイド（7.5 と 8.0 の UG も 36 桁、「Arithmetic Statements」に中間結果の説明なし）、11 と 12.07 から 12.14 の補足、10.01 の readme（算術については Table 20（p. 204）の訂正と、PICTURE より少ないバイトの 2 進項目の SIZE ERROR の修正 1066808 のみ）。DIVIDE の、商と被除数が 19 桁を超えると「the accuracy of the REMAINDER data item may be greater than that obtainable by the use of a COMPUTE statement」という記述（LRM p. 316、7.5 と 8.0 も同じ）は COMPUTE の制限をうかがわせますが、その内容は書かれていません。
- **テスト**：`run_rules_from_the_manuals` と `run_rules_not_told`（cobaltite-rules、`tests/rm_cobol.rs`）、`programs_run_with_the_rules_of_rm_ug448`、`arithmetic_not_told_lrm_p201`、`incompatible_data_lrm_p203`、`bytes_of_index_data_items_lrm_p145`、`return_code_lrm_p21`、`refused_where_a_rule_is_not_told`、`files_not_told`（cobaltite-interp、`tests/rm_cobol.rs`）。

<a id="cics-and-dli-points-no-manual-settles"></a>
## CICS と DL/I：マニュアルが定めない点（T0368、2026-12-24）

[unspecified-inventory.tsv](../unspecified-inventory.tsv) の CICS と DL/I の 55 か所を CICS/MVS 2.1.2（1991）と照合しました。CICS TS が述べていないところではこれが根拠になります。一部は定まり、43 か所は登録簿の点として残り（[unspecified-behaviour.md](unspecified-behaviour.md)）、残りは点ではありません。

- **定まったもの、現在は実行します。**
  - OVERFLOW、SIGNAL、SESSBUSY、SYSBUSY の既定の動作は "ignore the condition"、RTEFAIL と RTESOME は "return control to the application program" です（CICS TS 5.3 API リファレンス SC34-7402-00、CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1 の 218、262 ページ）。
  - ENDINPT は abend AEIH で、NOTALLOC は AEYY でタスクを終えます（CICS/MVS 2.1.2 Messages and Codes SC33-0514-2 の 232 ページ）。`reference/` の CICS TS のページにはこれらのコードがありません。
  - CICS での EXEC DLI の状態のあとの abend は DH と状態コードです："xx is the HLPI status code"（SC33-0514-2 の 263 ページ）。拒否のメッセージはそのコードを示すようになりました。HANDLE ABEND がそれを受け取ることは未実装です（[todo.md](../todo.md)）。
- **調べたが定まらないもの**（点は残ります）：
  - 二度目の READ UPDATE：SC33-0512-1 の 84、99 ページは READ UPDATE が未完了なら INVREQ とし、コードにはすでにあります（INVREQ 28）。TOKEN はないので `UCI031` と `UCI034` は残ります。
  - レコードのある相対レコード番号への WRITE（`UCI032`）：どちらのマニュアルも DUPREC ではキーのことしか述べません（SC34-7402-00 DUPREC 150、SC33-0512-1 の 99 ページ）。
  - ESDS のレコードを別の長さで REWRITE（`UCI033`）："The length of records in an ESDS or an RRDS can never be altered"（SC33-0512-1 の 81–82 ページ）とあるだけで、条件はありません。
  - EIB のフィールド（`UCI020`、`UCI021`）：SC33-0512-1 の付録 A は説明していますが、それを設定するコマンド以外での値は述べていません。
  - チャネルとコンテナ、ドキュメント、WEB、SPOOL、START CHANNEL（`UCI003` から `UCI019`、`UCI022`、`UCI023`、`UCI035` から `UCI051`）：CICS/MVS 2.1.2 にはありません。
  - 既定の動作もコードもないほかの条件（`UCI010`）、たとえば NOSTG、NOJBUFSP、NOSPOOL、ALLOCERR、SPOLBUSY、TEMPLATERR：どちらのマニュアルにもありません。
  - 複数バイトの文字を含む BMS マクロ（`UCI001`、`UCI002`）：SC33-0512-1 にはなく、Enterprise Developer の BMSCH1083W は INITIAL を LENGTH に切ることしか述べません。
- **点ではないもの**（コードは `cics.toml` と `dli.toml` で退役）：
  - Cobaltite に余地のない記憶域（`UCI008`、`UCI024` から `UCI026`、`UCI028`、`UCI038`）：Cobaltite の制限です。マニュアルは NOSTG と LENGERR を示します。
  - 記述ファイルが示さないこと：リモートシステムの START 要求（`UCI011`）、START NOCHECK のローカルキューイング（`UCI012`）、データベースのルートの順序（`UDL002`、`UDL003`）。
  - 実行中のプログラムのロードモジュールのバイト（`UCI027`）。
- **テスト**：`points_of_cics_and_dli_are_these`、`cics_points_are_refused_at_every_level`（cobaltite-rules、`tests/unspecified_cics.rs`）、`default_actions_of_conditions_sc33_0514_2`、`points_no_manual_settles_dfhp473` と `point` で固定した拒否（cobaltite-interp、`tests/cics.rs`）。

## Pro\*COBOL：マニュアルが決めていない EXEC SQL の点（T0362、2026-12-24）

`crates/cobaltite-rules/unspecified/sql.toml` の `USQ001` から `USQ047` の 27 点は、T0362 より前からページを引いて拒否していたものです。T0362 はそれを登録簿に移し、どの箇所も達しない `USQ013` を廃止しました（unspecified-behaviour.md）。T0362 が自分で確かめたことと、確かめ直さずに引き継いだことを分けて記します。

- **T0362 が読んで確かめた** Pro\*COBOL Programmer's Guide 26（G44201-03）：
  - 13.4.14 OPEN：同時に開ける LOB は 32 まで。BFILE を READ WRITE で開くこと、READ ONLY のあと書くことはエラー。開いている LOB や BFILE をもう一度 OPEN することは書かれていない（`USQ006`、`USQ007`）。
  - 13.4.17 WRITE と 13.4.19 ポーリング：ポーリングは FIRST で始め、NEXT で続きを書き、LAST で最後の部分を書く。LOB WRITE NEXT にオフセットは要らない。ポーリング中の ONE や FIRST、FIRST のない NEXT、オフセット付きの NEXT と LAST は書かれていない（`USQ001` から `USQ003`）。
  - 5.3.3 DML Returning Clause：句とホスト変数だけ。行が返らないときは書かれていない（`USQ013`）。
- **T0362 が語句で検索した** `reference/oracle/` の 8.0.5 から 26 のガイドのテキスト："already open" はカーソルと PL/SQL の例にしか出ない。"without flushing" はバッファー INSERT（26、7.15）にしか出ない。ほかの語句（"SQLDNUM"、"RETURNED_LENGTH"、"02112"、"ORA-01405"、"SQLROWIDGET"）はヒット数を数えただけで、読んではいない。
- **引き継いだもので、T0362 は確かめ直していない**：各拒否のテキストが書かれたときに引いたページ。Pro\*COBOL Programmer's Guide 10.2（13-5、13-11、13-16、8-9、8-20、10-11 から 10-19、11-5 から 11-9、14-30）、23（7-6、8-9）、Programmer's Guide to the Oracle Precompilers 1.8、Error Messages のマニュアル（`USQ017`）、Db2 for z/OS SQL Reference（`USQ029`）、Visual COBOL 11.0 の OpenESQL の各ページ（`USQ033`、`USQ044`、`USQ046`、`USQ047`）。
- **残り**：それらのページをほかのリリースで読むこと、docs.oracle.com で LOB の点を検索すること。
