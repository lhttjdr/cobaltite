# バージョンの表の注

[English](../../../dialects/compatibility-notes/README.md) · [简体中文](../../../zh/dialects/compatibility-notes/README.md) · 日本語

バージョンの表の個々のセルの理由と出典を、注の番号ごとにまとめています。

関連：[compatibility](../compatibility/README.md) · [evidence](../../evidence/README.md) · [dialect-versions](../dialect-versions.md) · [文書の目次](../../README.md#文書の目次)

[compatibility.md](../compatibility/README.md#方言とバージョン) の表の注の詳細です。注を短くするためにここへ移しました。

<a id="note-2"></a>

## 注 2：Micro Focus のレベルとバージョン

番号は指令 `MFLEVEL`（11.0 からは `LANGLEVEL`）のレベルです：10 は COBOL 3.2、11 は Net Express 3.0、12 は Net Express 4.0 から 5.1 と Server Express 4.0 から 5.1、13 から 18 は Net Express 5.1 WrapPack 2 から Visual COBOL と Enterprise Developer 2.2 Update 2、19 はその 3.0 と 4.0、20 は 5.0、21 は 6.0 と 7.0、22 は 8.0 と 9.0、23 は 10.0、24 は 11.0 です（2.2 Update 2 と 11.0 の HRCDRHCDIR4E）。Server Express 2.0、2.2 SP1 と Net Express 3.1 は、予約語の表の最高のレベルである 11 です。自分の表を持つ製品はそれぞれ一つのバージョン（`MF:NE-4.0`）で、製品のあるレベルはその最新の製品を指します（`MF:LEVEL-12` は `MF:NE-5.1`）。製品のないレベル（`MF:LEVEL-5` など）は最も近い製品の表を使います。すべて [dialect-versions.md](../dialect-versions.md) にあります。12.0 は新しいレベルを加えていません（Cumulative Changes 12.0）。

- [Micro Focus：言語リファレンスと構文図](diagrams.md#micro-focus言語リファレンスと構文図)
- [IBM Enterprise COBOL：言語リファレンスと構文図](diagrams.md#ibm-enterprise-cobol言語リファレンスと構文図)
- [RM/COBOL：言語リファレンスと構文図](diagrams.md#rmcobol言語リファレンスと構文図)
- [Hitachi COBOL2002：拡張仕様編と構文図](diagrams.md#hitachi-cobol2002拡張仕様編と構文図)
- [ACUCOBOL-GT：リファレンスマニュアルと構文図](diagrams.md#acucobol-gtリファレンスマニュアルと構文図)
- [注 4：Micro Focus のレベルごとの厳格モード](strict-mode.md#注-4micro-focus-のレベルごとの厳格モード)
- [注 5：Micro Focus の各バージョンの予約語](strict-mode.md#注-5micro-focus-の各バージョンの予約語)

<a id="note-6"></a>

## 注 6：Micro Focus のレイアウト

`SYNCHRONIZED` と 64 ビットは対応済みです（[レコードレイアウトの詳細](../compatibility/README.md#レコードレイアウトの詳細)の注 ²¹ と ²⁰ を参照）。ポインターの用途の大きさ：

- `THREAD-POINTER` はアドレスと同じ長さで、`P64` では 8 バイトです。スレッドのハンドルを持ち、ライブラリルーチンはハンドルを `cblt-pointer`（`USAGE POINTER`）として受け取り、例ではそのような項目を `CBL_THREAD_IDDATA_GET` の thread-id として `BY VALUE` で渡しています（Server Express 2.2 の mtwrit と mtcblr、Visual COBOL 8.0 の BKMTMTWRITS012 と 014）。
- `FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER`：その大きさを示すマニュアルはなく（2026-12-17 と 2026-12-18 にウェブでも検索。下記）、これらを持つ項目は拒否します（「the length of ... is not known」）。
- 「メインフレームの方言では」の `PROCEDURE-POINTER` の大きさも決めました：COBOL/370 以降の IBM の方言です。COBOL/370 と VS COBOL II の違いは procedure-pointer の既定の長さが 4 バイトでなく 8 バイトであることだけだからです（2.1 から 11.0 の HRLHLHNOTN、Object COBOL 4.1、Net Express 3.0 から 4.0、Server Express 2.0 から 4.0 の lrfrnt）。

テスト：`crates/cobaltite-interp/tests/micro_focus.rs` の `nchar_items` と `crates/cobaltite-rules/src/options.rs` の `micro_focus_dialects`。

方言ごとの `PROCEDURE-POINTER` の大きさ：

- `NOCOBOL370` を設定する `DIALECT"ENTCOBOL"`、`"MVS"`、`"OS390"` は 8.0（レベル 22）から 8 バイト、それより前は 4 バイトです（2.1 から 7.0 の HRLHLHCLANU945 は「COBOL370 指令」とだけ書きます）。
- `"COBOL370"` から `"COBOL372"` は設定する `COBOL370` で 8 バイト。
- `"OSVS"`、`"DOSVS"`、`"VSC21"` から `"VSC24"` は 4 バイトのままです。
- Siemens のメインフレームの `"BS2000"` は未決です。

ただし、それらの `DIALECT` の値は設定する他の指令のために拒否されます。

ページは版をまたいで同じです：

- 記憶域のページ（`HRLHLHCLANU903` から `HRLHLHCLANU950`。POINTER と PROCEDURE-POINTER の 944 と 945 を含む）は 2.1、2.2、2.2 Update 1、2.2 Update 2、2.3 で同じで、`USAGE` と `SYNCHRONIZED` のページ（`HRLHLHPDF40L` から `HRLHLHPDF40Q`）も題名以外は同じです（マークアップと空白を除いて比較、2026-12-18。`reference/micro-focus/enterprise-developer-<v>-ja/`）。
- 12.0 のこれらのページは 11.0 のものと同じです（`HRLHLHCLANU945`：「If a mainframe dialect or P64 directive is specified, then eight bytes of storage are allocated」。USAGE、SYNCHRONIZED、OCCURS、PICTURE、COMP-X と COMP-5、COMP-3、COMP-1 と COMP-2 のページは同じ文章で、POINTER と POINTER-32 はリンクが一つ多いだけ。`reference/micro-focus/visual-cobol-12.0-en/`）。
- 8.0 と 9.0 のこれらのページは 11.0 のものと同じです（日本語、マークアップと空白を除いて比較）。10.0 の英語のページは 12.0 と同じことを述べています。10.0 の日本語のページは 8.0 と 9.0 のファイルそのものです（[表](../dialect-versions.md)）。

2026-12-18 にもこの五つの大きさを調べましたが、見つかりませんでした：

- 同期プリミティブのページ（`BKMTMTSYNCS007` から `S011`）、そのライブラリルーチンのページ（`HRCLRHCALL36`、`38`、`46`、`48`。ハンドルは `USAGE POINTER` で、これらの usage には触れていない）、amc の 5.0、8.0、11.0 の `HHMXCHMIXL16` と GUID-8A3FBCAA（POINTER と PROCEDURE-POINTER の大きさだけを示す）。
- docs.rocketsoftware.com のすべての本で「mutex-pointer」「event-pointer」「semaphore-pointer」「monitor-pointer」「function-pointer」を検索した結果は、言語リファレンス（MOVE の HRLHLHPDFA02、SET の HRLHLHPDFC03。一方が他方の参照する項目を参照するとだけ述べる）、予約語の表、JSON と XML GENERATE、9.0 から 13.0 の Messages Reference Guide で、大きさはありません。
- Wayback Machine の Server Express 2.0 の `mtsync`、`mtcblr`、`mtwrit` と Net Express 3.1 の `mtsync`。
- ウェブ。

◐：レベル 1 から 9 と 13 から 15 には自分の言語リファレンスがないため、言語リファレンスのある最も近い版のレイアウトによります。

- [注 17：Pro\*COBOL で実行するもの](procobol.md#注-17procobol-で実行するもの)
- [注 18：Pro\*COBOL の各バージョンにあるもの](procobol.md#注-18procobol-の各バージョンにあるもの)
- [注 19：OpenESQL](procobol.md#注-19openesql)

<a id="note-21"></a>

## 注 21：Micro Focus の `SYNCHRONIZED`

既定（`NOIBMCOMP`）ではこの句は注記にすぎません（HRLHLHPDF40N）。`IBMCOMP` では `COMP` と `COMP-5` がその大きさに整列されます（HRLHLHCLANU936、938）。

不確かでオフセットなしとなるもの：

- `IBMCOMP` で `SYNC` 付きの `POINTER`、`PROCEDURE-POINTER`、`PROGRAM-POINTER`、`INDEX`、`COMP-1`、`COMP-2`、`OBJECT REFERENCE`（HRLHLHCLANU944、945 は埋め草のバイト数を示しません）。
- `MFSYNC` で `SYNC` 付きの、1、2、4、8 バイト以外の 2 進項目（HRCDRHCDIR83）。

`ACUSYNC` または `DIALECT"ACU"` では、2 進項目はそのバイト数により 2、4、8 の倍数に置かれ、集団項目はその中の最大の境界に置かれて、長さはその倍数になります（GUID-363C40C7、BKRFRFDATAS046）。残りは `UDI081` として拒否します。

テスト：`crates/cobaltite-semantics/tests/model.rs` の `micro_focus_sync_is_documentary_by_default`、`micro_focus_sync_with_ibmcomp`、`micro_focus_mfsync_hrcdrhcdir83`、`micro_focus_acusync_guid_363c40c7`、`micro_focus_acusync_untold_guid_363c40c7_hrcdrhcdir83`、および `crates/cobaltite-interp/tests/micro_focus.rs` の `synchronized_items`。

<a id="note-22"></a>

## 注 22：数字項目への `STRING` と、比較条件のかっこ内のデータ項目（B4）

どちらも既定では拒否のままである。そのようなプログラムをコンパイラがどう扱うかを述べるページはない（メッセージの重大度は指令によって変わる、HRERRHSERR01）。そのため[登録簿](../../unspecified-behaviour.md)の点 `UDT042` と `UDT043` であり、`unguaranteed` で受け付けられる。ISO、IBM、GnuCOBOL は USAGE DISPLAY の数字項目を `STRING` の受け取り側として認め、GnuCOBOL はかっこ内の項目をかっこがないものとして比較する（[証拠](../../evidence/README.md#mf-syntax-rule-violations-t0412)）。

`EVALUATE` のかっこ内の選択主体や選択対象も算術式であり（HRLHLHPDF903、構文規則 6a と一般規則 1c）、同じである：

- MF：そこにある英数字項目は、主体、対象、NOT の後、入れ子、範囲のどこでも `UDT042` である。数字項目はどの点にも当たらない（テスト `alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903`）。
- ISO 1985（6.13.3 規則 6a、VI-85）、ISO 2002（14.10.12 規則 7a）、IBM（EVALUATE、p. 356）：比較条件のページを示して拒否する（テスト `alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85`）。
- GnuCOBOL：cobc 3.2 は -std=default、mf、ibm、cobol85 のいずれでもかっこがないものとして比較し、GC 方言も同じである（同じテスト）。

2026-12-19 に `reference/micro-focus` の 86 フォルダすべてを、英語と日本語で、文言とページ ID の両方で調べ、方言アイコンもすべて見た（alt テキスト、GIF の `dialov.gif`、コメント `<!--DIAL TYPE=OV-->`）。

`STRING` の規則はどの版でも同じで、identifier-3 "must represent an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause"（一意名-3は、基本英数字データ項目とする。編集記号またはJUSTIFIED句を伴っていてはならない）であり、アイコンはない。受け取り側項目にあるアイコンは次だけである：

- `[ANS85]`：部分参照不可。
- `[MF]` または `[MF][OS390]`：部分参照可。
- `[ENT][MF]`：動的長項目（ED と VC 7.0 以降、日本語）。
- `[Rocket][Enterprise COBOL for z/OS]`：3 つが一致すれば NATIONAL または UTF-8（VC 11.0 と 12.0、英語）。

比較条件には "A nonnumeric literal can be enclosed in parentheses"（文字定数はかっこで囲むことができる）しかなく、常に OS/VS COBOL と VS COBOL II の下にあり、`[MF]` の下にはない。かっこ内の一意名は算術式であり、その作用対象は数字でなければならない（HRLHLPDF603）。かっこは添字、関数の引数、部分参照、算術式、条件にしか使えない（HRLHLHCLANU904）。

| フォルダ | `STRING` の規則 | 比較条件 | かっこ内の定数のアイコン |
|---|---|---|---|
| LEVEL II COBOL（1984 年 2 月、1985 年 5 月） | p. 3-97 と 3-113、identifier-7 として | p. 3-37 と 3-39：かっこ内の定数なし | なし |
| OC 4.1、OC 4.1.20 UNIX、OCDS 4.1.40、NX 3.0、3.1、4.0、SX 1.0、2.0、2.0.11 SP1、2.2 SP1、MFE 2.5 SP1 | lrpdfc.htm | lrpdf6.htm | `dialov.gif`（OSVS と VSC2） |
| SX 2.2 ja、SX 4.0 SP1 ja、SX 4.0 SP2（classic） | lrpdfc.htm | lrpdf6.htm | `dialov.gif` |
| MFE 3.0 | lrpdfc.htm、lhpdfc07.htm | lrpdf6.htm、lhpdf60a.htm | `dialov.gif`、`[OSVS][VSC2]` |
| NX 5.0、NX 5.1 WP1、SX 4.0 SP1、SX 4.0 SP2、SX 5.0、SX 5.1 WP2 | lhpdfc07.htm | lhpdf60a.htm | `[OSVS][VSC2]` |
| SX 5.0 ja、SX 5.1 ja | lhpdfc07.htm | lhpdf607.htm | `dialov.gif` |
| NX 5.0 ja | lrpubb.pdf にない（文を含まない巻） | lrpubb.pdf、PDF の 129 ページ | 画像で、テキスト層にない |
| NX 5.0 WS3、SX 5.1 | ここにそのページがない | lhpdf60a.htm | `[OSVS][VSC2]` |
| SX 4.0 | ここにそのページがない | lrpdf6.htm | `dialov.gif` |
| OCDS 4.2、Studio EE 6.0 UNIX | lrpdfc.htm、HRLHLHPDFC07 | ここにそのページがない | |
| ED 2.1 en | HRLHLHPDFC07 | HRLHLHPDF60A | `[OSVS][VSC2]` |
| ED 2.1、2.2、2.2 U1、2.2 U2、2.3 ja | HRLHLHPDFC07 | HRLHLHDPF608（条件式） | `dialov.gif` |
| ED 3.0〜11.0 ja、VC 3.0〜11.0 ja | HRLHLHPDFC07 | HRLHLHPDF60A | `[OSVS][VSC2]` |
| VC 11.0 en、VC 12.0 en | 5Zs5YF7AJpmroA3MZnRVTg、hTLo1dF188xJCHq_aJW34Q | QIxrHjnntjA2fe1C1WBuqw、vhwR3haDc2wyc8Tsy9uNTA | `[OS/VS COBOL][VS COBOL II]` |

55 フォルダには 2 つのページの少なくとも一方がある。残りの 31 フォルダにはどちらもない：言語リファレンスがない（`boxes`、COBOL 4.0.5 DG/UX、`community`、Dialog System、OC 4.1.10 DG/UX、`other-books`、Personal COBOL 1.1、SX 1.1、REUZE 6.0SV、`web`；ED 7.0〜12.0 en と VC 2.0、3.0、5.0〜10.0 en は別の本だけ）、またはその別のページだけがある（COBOL for UNIX HP MPE/iX 5.0、MFE 2.0、NX 5.1 WS1、NX 6.0、REUZE 6.0D、SX 6.0、VC 9.0 en UNIX）。

どちらの書き方を認める指令もない。`DIALECT`、`OSVS`、`VSC2`、`ENTCOBOL`、`COBOL370`、`ANS85`、`MF`、`OS390`、`COMP`、`IBMCOMP` のページ（全フォルダで 137 か所）は、`STRING`、かっこ、比較条件について何も言っていない。`DIALECT"ENTCOBOL"` は `NOOSVS` と `NOVSC2` を設定する（HRCDRHCDIRB5）が、これらの指令は語を予約するだけなので（HRLHLHNOTN）、ここでは何も変えない。JVM COBOL と .NET COBOL の式（GUID-CF8F85BD、VC 3.0〜11.0 ja）は `(expression)` を認めるが、そこでの比較は 2 つの算術式の間であり、作用対象は数字かその演算子を持つ型であり、ネイティブコードではない。

Cobaltite の扱い：数字項目への `STRING` と、比較条件のかっこ内の英数字項目は、下位変換（lowering）の時点で拒否する。指令なし、`OSVS`、`VSC2` のどれでも同じである（`crates/cobaltite-interp/tests/micro_focus.rs` のテスト `string_into_a_number_is_refused` と `alphanumeric_items_in_parentheses_are_refused`）。かっこ内の文字定数は、規則が位置を限っていないので比較の両側で受け付け、語を必要としないので指令なしでも受け付ける（HRLHLHNOTN）。`FLAG` と `FLAGAS"S"` または `"E"` のとき、その枠のアイコンをどちらも持たない `ANS85` と `ISO2002` はこれを報告する。`OSVS`、`VSC2`、`MF` は報告せず、VSC2 の枠をすべて持つ `COBOL370`、`OS390`、`ENTCOBOL` も報告しない（HRLHLHNOTN）。テスト：`crates/cobaltite-parser/tests/dialects.rs` の `literals_in_parentheses_in_relations` と、`crates/cobaltite-interp/tests/micro_focus.rs` の `literals_in_parentheses_are_compared`。`X = ('A' OR 'B')` のようにかっこ内に目的語が 2 つあるものは略記組み合わせ比較条件であり、すべての方言にある。

## 注 23：数字定数の直後に書けないもの

整数または小数の数字定数の直後には、英字、数字、ハイフン、下線、数字が後に続く終止符を書けない。GnuCOBOL のいくつかの場合（後述）を除き、すべての方言で拒否する。したがって `.5E`、`1.5E`、`+1A`、`-1_2`、`1.5-A` は拒否する。以前の構文解析は `VALUE .5E` を定数 `.5` と条件名の字母名 `E`（`VALUE literal [IN] alphabet-name`）として受け付けていた。Fujitsu の浮動小数点数字定数で見つかった（`tests/diagrams/fujitsu/lr12a.ebnf`、p. 12）。

規則：

- 定数は文字列（character-string）であり、文字列は分離符で区切られる。最後の数字の直後の英字、数字、ハイフン、下線はその文字列の続きである。したがって `.5E` は 1 つの文字列であり、`.` は語の文字ではないので、定数でも COBOL 語でもない。
- 終止符は後に空白が続くときだけ分離符なので、`1.5E` の `1` も定数ではない。
- 出典：ISO 1989:1985 4.2.1 Separators と 4.2.2 Character-Strings（p. IV-4）；ISO/IEC 1989:2002 8.3.1 Character-strings（p. 68）と 8.3.2 Separators（p. 83）；Micro Focus の Character-strings（HRLHLHCLANU905）と Separators（HRLHLHCLANU904）；IBM Enterprise COBOL for z/OS 6.4 Language Reference 第 3 章（p. 11）と第 4 章 Separators（p. 49）。

定数の後で引き続き受け付けるもの：空白、文または記述項の終わりの終止符、コンマまたはセミコロン、かっこ、コロン（`(1:2)`）。浮動小数点数字定数（`1.5E+3`、`-.5E-3`；Micro Focus HRLHLHCLANU014F002、Fujitsu p. 12、IBM 第 3 章 p. 45）は指数に数字があれば受け付け、`12E` や `404-NOT-FOUND` のように数字で始まる語は引き続き語である。テスト：`crates/cobaltite-parser/tests/dialects.rs` の `a_numeric_literal_ends_at_a_separator`、方言ごとに確認する。

同じ規則はレベル番号と指数の後にも当てはまり、すべての方言で検査する：

- `05E`、`05-E`、`05_E` は 1 つの文字列なので、レベル番号ではない。文法がレベル番号を定数として書く `01E`、`1E`、`66E`、`78E`、`88E` も同じである。cobc 3.2 はどれも語とみなし、その記述項を報告する（2026-12-23 に実測：`05-E`、`05_E`、`01E`、`1E`、`66E`、`78E`、`88E` は「syntax error, unexpected Identifier」、`05 E`、`66 E`、`78 E`、`88 E` は受け付ける）。
- 指数の直後の終止符と数字は定数の続きである：`1.5E+3.5` は拒否し、cobc 3.2 も同じ（「invalid floating-point literal」）。`1.5E3_X` も拒否する。指数がその後の英字、数字、ハイフン、下線をすでにすべて取っている。
- テスト：同じ `a_numeric_literal_ends_at_a_separator`。

GnuCOBOL には独自の例外がある。1 つ目：小数点のある定数の後では負号と数字が別の定数を始め、どの定数の後でも負号、小数点、数字が別の定数を始める。cobc 3.2（2026-12-23 に実測）：

| テキスト | cobc 3.2 |
| --- | --- |
| `ADD 1.5-2 TO A` | 受け付ける：1.5 と -2 を加え、A は -0.5 |
| `ADD 1.5-.5 TO A`、`ADD 1-.5 TO A` | 受け付ける：A は 1.0 と 0.5 |
| `MOVE 1.5-2 TO A` | 拒否：「unexpected Literal, expecting TO」、2 つの定数 |
| `ADD 1-2 TO A` | 拒否：`1-2` は語 |
| `78 A VALUE 1.5-A.`、`1.5E.`、`-1_2.` | 拒否 |

- したがって `GC` はこれらを受け付け、ほかの方言の厳格モードはこれらを報告する（同じテスト）。
- 最初に測った `78 ... VALUE` は何も示さない：cobc はそこで定数の並びを受け付ける（`78 A VALUE 1 2.`）。

定数の直後の演算子、比較文字、引用符も拒否する。GnuCOBOL 以外のすべての方言でそうする。対象は、数字定数の直後の `+`、`*`、`/`、`**`、`=`、`<`、`>` と開始引用符、および終了引用符の直後の語、数字、演算子、比較文字、開始引用符である。

- どれも分離符ではない。開始引用符の直前は空白または左かっこ、終了引用符の直後は空白、カンマ、セミコロン、終止符、右かっこ、仮原文区切り記号である（Micro Focus 分離符、HRLHLHCLANU904）。
- 算術演算子と比較演算子は前後を空白で区切る（Micro Focus HRLHLPDF603S001 と HRLHLHPDF60A）。
- したがって `1*2`、`1=A`、`1'A'`、`1.5E3*2`、`'AB'TO`、`'A'"B"` はそれぞれ 1 つの文字列であり、定数とその後のものではない（HRLHLHCLANU905、HRLHLHCLANU014F002）。
- ほかのベンダーも同じことを述べている：ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4（p. 2-8、2-9）と Arithmetic Expressions（p. 6-6）、RM/COBOL 12 Language Reference Manual の Separators（p. 6、7）と Arithmetic Operators（p. 205）、NetCOBOL V11.1 Language Reference 1.2.1（p. 2、3）と算術式の規則 4（p. 242）、ILE COBOL Language Reference 7.3 の p. 40 と p. 228、NonStop COBOL Manual 862332-003 の p. 58 と p. 274。
- Hitachi も報告する：COBOL2002 は「COBOL2002 規格（ISO/IEC 1989:2002）の主な機能に対応」している（COBOL2002 言語 拡張仕様編 3021-3-605-60、はじめに）ので、ISO 2002 の 8.3.2 と 8.7 で決まる。より詳しく述べているはずの標準仕様編はオンラインで公開されていない（[証拠](../../evidence/README.md)）。
- cobc 3.2 はすべて受け付ける（下表）ので、`GC` はこれらを受け付け、ほかの方言の厳格モードはこれらを報告する。
- テスト：`crates/cobaltite-parser/tests/dialects.rs` の `an_operator_or_a_quote_is_no_separator`。

終了引用符の直後の文字列は別の定数である。構文解析は `'A'"B"` を、継続された定数の各部分と同じく 1 つの定数としていた。

- 継続された定数の各部分は引き続き 1 つの定数になる：継続行の始めの引用符は読み飛ばすテキストであり、各部分の前にある。
- `MOVE 'A'"B" TO B` はすべての方言で拒否する。cobc 3.2 も拒否する（「unexpected Literal, expecting TO」）。`DISPLAY 'A'"B"` は cobc と同じく `GC` では受け付け、ほかの方言では報告する。
- 終了引用符の後には終了の仮原文区切り記号が来てよい（HRLHLHCLANU904）が、仮原文は定数として構文解析しないので、終了引用符の後の `=` は後に何が来ても拒否する。`REPLACE =='A'== BY =='B'==` はすべての方言で受け付ける。
- 終了引用符の後の演算子は 1 つずつ用例がある：`H'0A'*2`、`H'0A'/2`、`H'0A'**2`、`H'0A'-C`、`IF H'0A'>C`、および接頭辞のある定数 `X'41'TO` と `N'A'TO`。Micro Focus の厳格モードはこれらを報告し、空白があれば受け付ける。
- テスト：`a_closing_quote_ends_at_a_separator`。

直後に数字が続く符号は 2 項演算子ではない：2 項演算子の後には空白があるので `C +2` の `+2` は定数であり、2 つの演算対象は式にならない。

- 出典：Micro Focus Arithmetic Operators（HRLHLPDF603S001）、ISO/IEC 1989:2002 8.7.1（p. 120）、IBM Enterprise COBOL 6.4 Language Reference 第 27 章 Arithmetic operators（p. 267）、ACUCOBOL-GT p. 6-6、RM/COBOL p. 205、NetCOBOL p. 242、ILE COBOL p. 228、NonStop COBOL p. 274。
- cobc 3.2 はどこでも符号と数字を定数と読むので、`GC` は cobc と同じく `COMPUTE A = 1+2`、`1 +2`、`C+2`、`C +2`、`(C)+2`、`C+.5`、`MOVE B(C+1:2) TO B` を拒否する。
- すべての方言は `C + 2`、`C + +2`、`C - -2`、`C * -2` を受け付ける。演算対象の並びでは `+2` は次の演算対象なので、`ADD 1 +2 TO A` は 1 と +2 を加える。
- Hitachi は上と同じく ISO 2002 により報告する。どの方言にもない書き方なので、どの方言の厳格モードも報告する。方言を指定しなければ Koopa と同じく受け付ける（`cobaltite-interp` の `signs_in_lists`）。
- テスト：`a_sign_with_digits_after_it_is_no_operator`。

連結演算子 `&` は前後を空白で区切る。連結式のページ（HRLHLHCLANU014F006）は空白について何も述べていないので、ほかのページで決める。

- Micro Focus：「&」は直前と直後に分離符の空白が必要（MPE/iX 5.0 向けに再版された COBOL for UNIX の Language Reference、1994 年 4 月版、6 ページ）。Separators（HRLHLHCLANU904）では、終了区切り記号の後に来てよいもの、開始区切り記号の前に来てよいものに `&` はない。
- ISO/IEC 1989:2002 8.7.3（p. 120）、NetCOBOL V11.1 Language Reference 1.2.1（p. 3）、RM/COBOL 12：`&` は分離符ではない（p. 6、7）、Concatenation Expressions（p. 27）。
- cobc 3.2 は `'A'&'B'`、`'A' &'B'`、`'A'& 'B'` を受け付けるので、`GC` はこれらを受け付ける。Hitachi は ISO 2002 8.7.3 により報告する。
- テスト：`a_concatenation_operator_has_spaces_around_it`、`MF`、`FUJITSU`、`RM`、`ISO`、`GC`、`HITACHI` について。

DECIMAL-POINT IS COMMA のもとでは、指数の後のカンマと数字は浮動小数点数字定数の続きになる。`1.5E+3` の後の終止符と数字と同じである。

- `1,5E+3,5` はすべての方言で拒否する：cobc 3.2 は無効な浮動小数点数字定数として報告する。
- `1,5E+3.5` は `GC` では受け付ける（cobc 3.2 が受け付ける）。ほかの方言では拒否する：終止符の後に空白がない（HRLHLHCLANU904）。
- テスト：`a_floating_point_literal_with_a_decimal_comma_ends_at_a_separator`、`MF`、`IBM`、`FUJITSU`、`GC` について。

DECIMAL-POINT IS COMMA は各プログラムの数字定数の小数点を決める。構文解析は解析の前に各プログラムのこの句を読む：句があれば `1,5` と `,5` は定数で `1.5` は定数ではなく、句がなければ `1,2` は 2 つの定数である。

- この句は数字定数の中でカンマと終止符の働きを入れ替える：Micro Focus Special-Names 段落（HRLHLHPDF205）、ISO/IEC 1989:2002 12.2.6 一般規則 14（p. 205）、IBM Enterprise COBOL 6.4 Language Reference（p. 131）。
- 定数は小数点で始まってもよい（ISO/IEC 1989:2002 8.3.1.2.2.1 規則 3）。よって句があれば `,5` と `-,5` は定数である。句がないときの `.5` と同じである。
- この句は、そのプログラムが含むプログラムにも適用される（HRLHLHPDF205；ISO/IEC 1989:2002 12.2.3 一般規則 1）。`END PROGRAM` の後の次のプログラムには適用されない。
- 浮動小数点数字定数も同じ小数点を使う：句があれば `1,5E+0`、なければ `1.5E+0`。
- 小数点がカンマの定数の直後のカンマと数字はその定数の続きなので、`1,5,3` は定数ではない（HRLHLHCLANU904/905）。`GC` は受け付ける。cobc 3.2 は 1,5 と ,3 を加える。
- 制限：構文解析が句を知り得ないところでは、以前と同じくどちらの小数点も受け付け、どちらも検査しない。単独で解析する登録集原文（複写するプログラムに句があるかどうか分からない）と、データ部か手続き部の前、または PROGRAM-ID の前に展開していない COPY があるプログラムがこれにあたる：前処理なしの解析、または見つからない登録集原文で、COPY の場所は問わない（構成節、FILE-CONTROL など）。テスト：`the_decimal_point_of_a_copybook_by_itself_is_not_known`、`the_decimal_point_from_a_copybook`。
- 句があるとき `E(1,2)` が 2 つの添字になるのは、既定値 `NODPC-IN-SUBSCRIPT` の Micro Focus（HRCDRHCDIRCG）と、方言を指定しないときだけである。`DPC-IN-SUBSCRIPT` のときとほかの方言では `1,2` は定数 1.2 なので、cobc 3.2 と同じく、プログラムを下げる時に拒否する（`crates/cobaltite-interp/tests/programs.rs` のテスト `a_comma_between_digits_in_subscripts_with_decimal_point_is_comma`）。
- 句がないとき、2 つの数字の間に直接あるカンマは分離符ではない。カンマは後に空白があるときだけ分離符である（HRLHLHCLANU904；ISO/IEC 1989:2002 8.3.2；IBM p. 49）：`ADD 1,2 TO A` と `ADD 1.5,3 TO A` は、厳密モードでもそうでなくても拒否する。`GC` は cobc 3.2 と同じく受け付ける。Micro Focus と方言なしの解析は `E(1,2)` を 2 つの添字とする（HRCDRHCDIRCG がそこでカンマを小数点にするのは句があるときだけ）。
- 変更後の再解析は、トークンの小数点が以前と同じところでだけ保存した結果を使う。よって `END PROGRAM` を動かすと、`1,5` は新しく解析したときと同じに読まれる。
- テスト：`crates/cobaltite-parser/tests/dialects.rs` の `the_decimal_point_is_the_one_of_the_program`、`the_decimal_point_of_a_contained_program`、`the_decimal_point_from_a_copybook`、`the_decimal_point_of_a_copybook_by_itself_is_not_known`、`a_comma_between_digits_is_no_separator`、`a_parse_again_has_the_decimal_point_of_each_program`。

cobc 3.2、2026-12-23 に `-std=default`、`mf`、`ibm`、`cobol85`、`acu` で実測（結果はすべて同じ）：

| テキスト | cobc 3.2 |
| --- | --- |
| `COMPUTE A = 1*2`、`1/2`、`1**2`、`1.5*2`、`1.5E3*2` | 受け付ける |
| `COMPUTE A = 1+C`、`1.5+C` | 受け付ける |
| `IF 1=C`、`1<C`、`1>C`、`1>=C`、`1<=C`、`1<>C`、`1.5=C` | 受け付ける |
| `DISPLAY 1'A'`、`1"A"`、`1.5'A'`、`1.5E3'A'` | 受け付ける |
| `MOVE 'AB'TO B`、`DISPLAY 'A'1`、`DISPLAY 'A'+1`、`IF 'A'=B`、`IF B>'A'AND B<'C'CONTINUE` | 受け付ける |
| `COMPUTE A = H'0A'*2`、`H'0A'/2`、`H'0A'**2`、`H'0A'-C`、`IF H'0A'>C`、`MOVE X'41'TO B`、`DISPLAY N'A'1` | 受け付ける |
| `DISPLAY 'A'"B"` | 受け付ける：`MOVE 'A'"B" TO B` を拒否するので 2 つの定数 |
| `MOVE 'A'&'B' TO B`、`DISPLAY 'A' &'B'`、`DISPLAY 'A'& 'B'` | 受け付ける |
| `COMPUTE A = 1+2`、`1.5+2`、`1 +2`、`C+2`、`C +2`、`(C)+2`、`C+.5`、`C-.5` | 拒否：cobc にとって符号と数字は、前に空白があってもなくても 1 つの定数 |
| `COMPUTE A = 1+ 2`、`C+C`、`C + +2`、`C - -2`；`ADD 1+2 TO A`（3） | 受け付ける |
| `DISPLAY 'A'-'B'`（AB）；`DISPLAY 'A'-1` | 受け付ける；拒否：「only literals with the same category can be concatenated」 |
| `COMPUTE A = 1,5E+3,5`（DECIMAL-POINT IS COMMA） | 拒否：無効な浮動小数点数字定数 |
| `COMPUTE A = 1,5E+3`、`1,5E+3.5`（DECIMAL-POINT IS COMMA） | 受け付ける |
| `ADD 1,2 TO A`、`ADD ,5 TO A`、`ADD 1.5,3 TO A`、DECIMAL-POINT IS COMMA なし | 受け付ける：3.00、5.00、4.50。カンマは分離符 |
| `ADD 1,5E+0 TO A`、DECIMAL-POINT IS COMMA なし | 拒否 |
| `ADD 1,5 TO A`、`ADD ,5`、`ADD -,5`、`ADD +,5`、`ADD 1 ,5`、`ADD 1, 5`、`ADD 1,5E+0`、DECIMAL-POINT IS COMMA あり | 受け付ける：1,50、0,50、-0,50、0,50、1,50、6,00、1,50 |
| `ADD 1,5,3 TO A`、DECIMAL-POINT IS COMMA あり | 受け付ける：1,5 と ,3 を加える（1,80） |
| `ADD 1.5 TO A`、`ADD 1,5.3`、`ADD 1.5E+0`、DECIMAL-POINT IS COMMA あり | 拒否：「unexpected .」 |
| DECIMAL-POINT IS COMMA のあるプログラムが含むプログラムの `ADD 1,5 TO A`；その `END PROGRAM` の後の次のプログラム | 1,50；6.00 |
| `DISPLAY 'A'- 'B'`、`"A"-'B'`、`'A'-X'42'`、`'A'-'B'-'C'`、`'A'-'B'&'C'`、`'A'&'B'-'C'`、`'A'-QUOTE` | 受け付ける：AB、AB、AB、ABC、ABC、ABC、A" |
| `DISPLAY 'A' -'B'`、`'A' - 'B'`、`X'41'-'B'`、`Z'A'-'B'`；`'A'-ZERO`、`'A'-N'B'` | 拒否：構文エラー；「only literals with the same category can be concatenated」 |
| `COMPUTE A = C*2`、`C/2`、`C**2`、`C*C`、`C +C`、`C *C`、`C* 2`、`C+ 2`、`C- 2`、`C -C`、`(C)*2`、`(C)+C` | 受け付ける |
| `DISPLAY 'A'-  'B'`、`'A'- X'42'`、`NC'A'-N'B'`、`'AB'-'C'- 'D'`、`DISPLAY'A'-'B'`、`VALUE'A'-'B'`、`'A'- *> c` と次の行の `'B'`（2026-12-25） | 受け付ける：AB、AB、AB、ABCD、AB、AB、AB |
| `DISPLAY NX'41'-N'B'`、`X'41'- 'B'`；`MOVE ALL'A'-'B' TO B`、`MOVE ALL 'A' & 'B' TO B`（2026-12-25） | 拒否：「unexpected -」；「unexpected &」 |
| `DISPLAY 'A' & ZERO`、`'A'&ZERO`、`'A'-ZEROS`、`'A' & ZEROES`、`ZERO & 'A'`；`'A' & SPACE`、`'A' & QUOTE`、`'A' & HIGH-VALUE`（2026-12-25） | 拒否：「only literals with the same category can be concatenated」；受け付ける |
| `COMPUTE A = C-  C`、`(C- 2) * 3`、`A1- 2`、`MOVE 1 TO E(C- 1)`；`DISPLAY C- 2`（2026-12-25） | 受け付ける；拒否：「unexpected -」 |
| `IF C=5`、`C>4`、`C= 5`、`C<>4`、`C>=5`、`C NOT=4`（2026-12-25） | 受け付ける |
| `MOVE 'Q' TO E(C+1)`、`E(C +1)`、`E(C+C+1)`、E は 1 次元 | 拒否：「'E' requires one subscript」 |
| `MOVE 'Q' TO E(C+ 1)`、`E(C + 1)`、`E(C+C)`；`E2(C+1)`、E2 は 2 次元 | 受け付ける；`E2(C, 1)` |
| `ADD V TO A` の登録集に対する `COPY ... REPLACING V BY 1,5`、`BY 1.5`、`BY ,5`、DECIMAL-POINT IS COMMA あり | 文字列として受け付ける：1,50；`ADD 1.5` が拒否されるので拒否；0,50 |
| 同じく DECIMAL-POINT IS COMMA なし；`ADD 1,5 TO A` に対する `REPLACING 1,5 BY 2,5`、この句なしとあり | 文字列として受け付ける：6.00、1.50、5.00；7.00、2,50 |


COPY 文の定数の小数点は、DECIMAL-POINT IS COMMA があっても終止符である。そのようなプログラムで `COPY ... REPLACING 1.5 BY 2` は受け付け、`1,5` はそこで報告する。

- ISO/IEC 1989:2002 12.2.6 一般規則 14 の注（p. 205）：この句は「is not processed until after the text manipulation stage of the compilation process and therefore does not impact literals specified in compiler directives, COPY statements, or REPLACE statements」。
- Micro Focus：COPY 文を含む翻訳群の翻訳は、論理的には、すべての COPY 文を処理してからその結果の翻訳群を処理することに等しい（HRLHLHCOMP02、一般規則）。
- 文は、後に空白があり、仮原文の中にない終止符か、RM/COBOL の END-COPY（p. 44）で終わる。前処理がその文を解析する場合も、COPY が展開されずパーサーが解析する場合も同じで、プログラムの残りはこれまでどおりこの句に従って読む。
- REPLACE には仮原文の中にしか定数がない（ISO/IEC 1989:2002 7.1.3.1）。標準のコンパイラ指令は数字を終止符で読み（`Directives.kg` の `cdfNumber`）、Micro Focus の `$IF` の数字定数はゼロまたは正の整数である（HRLHLHCOMP0N、構文規則 2）。
- `GC` はそこでどちらの小数点も受け付ける。cobc 3.2 は `COPY ... REPLACING` の定数を文字列として扱うため（上表）。
- テスト：`crates/cobaltite-parser/tests/dialects.rs` の `the_decimal_point_of_copy_and_directives_is_the_period`。

`GC` は、接頭辞のない定数または N の付いた定数の終了引用符の直後にある負号で連結する。cobc 3.2 と同じである。ほかの方言にはない：終了引用符の後の負号は区切り文字ではない（HRLHLHCLANU904；ISO/IEC 1989:2002 8.3.2）。

- したがって `GC` で `DISPLAY 'A'-'B'` は AB、`'A'-'B'-'C'` は ABC を表示し、`DISPLAY 'A'-1` は数字を含む連結式と同じくプログラムの変換時に拒否する。以前の `GC` は 2 つの定数として受け付けていた。
- `'A' -'B'`、`X'41'-'B'`、`Z'A'-'B'` は cobc と同じく拒否する（上表）。
- `'A'- 'B'` も cobc と同じく AB を表示する。終了引用符の直後の負号が浮動定数継続標識になるのは行末にあるときだけである：行はそこで定数の中で「terminates within」し、継続標識の後に行内注記を置いてはならない（ISO/IEC 1989:2002 6.2.4 と 6.1.2.1 の構文規則 2b）。以前は場所にかかわらず負号とその後の空白を継続標識とし、行の残りが失われていた。
- 開始引用符の直前の語（`VALUE'A'-'B'` や `DISPLAY'A'-'B'` の場合）は接頭辞ではなく、`NC` は `N` と同じく各国語の接頭辞である。ほかの接頭辞（`X`、`NX` など）の後の負号は cobc と同じく拒否する。
- `GC` では `ALL` は連結式を取らない：厳格モードは `MOVE ALL'A'-'B' TO B` と `MOVE ALL 'A' & 'B' TO B` を報告する。cobc はこれらを拒否する。
- テスト：`crates/cobaltite-parser/tests/dialects.rs` の `a_minus_sign_after_a_closing_quote_concatenates_for_gnucobol`、`crates/cobaltite-interp/tests/programs.rs` の `a_minus_sign_after_a_closing_quote_concatenates` と `a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation_for_gnucobol`、`crates/cobaltite-java/tests/gnucobol.rs` の `a_minus_sign_after_a_closing_quote`（Java でも同じ結果）；`crates/cobaltite-core/src/sources/separation.rs` の `separation`。

`GC` は連結式の中の ZERO、ZEROS、ZEROES を、cobc 3.2 と同じくプログラムの変換時に拒否する（「only literals with the same category can be concatenated」）。

- したがって `'A' & ZERO`、`'A'-ZERO`、`ZERO & 'A'` は拒否し、SPACE、QUOTE、HIGH-VALUE は cobc と同じく受け付ける（上表）。
- Micro Focus は ZERO をほかのオペランドと同じ字類の 1 文字とする（HRLHLHCLANU014F006）：`DISPLAY ZERO & ZERO` は 00 を表示する。
- テスト：`crates/cobaltite-interp/tests/programs.rs` の `a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation_for_gnucobol`、`crates/cobaltite-java/tests/gnucobol.rs` の `a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation`（Java でも同じ結果。`'A'- 'B'`、`C- 2`、`C=5` を含む）。

2 項算術演算子は、隣が何であっても前後に空白を置く。相対添字の演算子も同じである。厳格モードは `GC` 以外のすべての方言で `C+C`、`C+ 2`、`C +C`、`C*2`、`(C)*2`、`E(C+ 1)` を報告する。

- ISO/IEC 1989:2002 8.7.1（p. 120）：演算子は「shall be preceded by a space and followed by a space except that no space is required between a left parenthesis and a unary operator or between a unary operator and a left parenthesis」；Micro Focus HRLHLPDF603S001；IBM Enterprise COBOL 6.4 Language Reference p. 267、相対添字は p. 74：「The operators + and - must be preceded and followed by a space」；ほかのベンダーのページは上の「符号の直後の数字」の段落を参照。
- cobc 3.2 はすべて受け付ける（上表）ので、`GC` はこれらを受け付ける。
- `C- 2` は cobc の読み方と同じく `C` から 2 を引く式であり、ほかの方言の厳格モードはこれを報告する。語はハイフンで終わらない（ISO/IEC 1989:2002 8.3.1.1）ので、語の末尾で後に空白が続くハイフンは区切り文字である。行末でも同じで、`C-` と次の行の `2` は cobc と同じく引き算である。固定形式でハイフンの後で切れて継続行に続く語（`CONT-` と継続行の `INUED`）は 1 語 `CONT-INUED` のままである：パーサーは継続をまたいで語の部分をハイフンごとつなぐ。以前のパーサーは `C-` を 1 語と読み、それを拒否していた。
- 両側に空白のない `E(C+1)` は `GC` 以外のすべての方言で報告する。
- テスト：`an_arithmetic_operator_has_a_space_before_and_after_it`。

文字で書く関係演算子は前後に空白を置き、厳格モードは `GC` 以外のすべての方言で `C=1`、`C= 1`、`C =1`、`C>=1`、`C NOT=1`、`(C)=1` を報告する。

- ISO/IEC 1989:2002 8.7.5（p. 120）：「A space shall precede and follow each reserved word of the relational operator」。`>`、`<`、`=`、`>=`、`<=` は予約語である（8.3.1.1.3.1）；Micro Focus HRLHLHPDF60A；IBM Enterprise COBOL 6.4 Language Reference p. 273：「Each relational operator must be preceded and followed by a space」。ほかのベンダーでは関係文字は区切り文字ではない（ページは上の「符号の直後の数字」の段落を参照）。
- `1=C` と `'A'=B` は以前から報告していたが、演算子の前が名前か右括弧のときは報告していなかった。
- 直前には左括弧を置いてよい。OS/VS COBOL の `IF A (= 'X' OR > 'Y')`（HRLHLHPDF60Q）のとおりで、区切り文字の後の空白は任意である（ISO/IEC 1989:2002 8.3.2 の規則 9）；テスト `micro_focus_has_these_with_the_words_of_ibm`。
- cobc 3.2 はすべて受け付ける（上表）ので、`GC` はこれらを受け付ける。
- テスト：`a_relational_operator_has_a_space_before_and_after_it`。

`GC` では、名前の直後の符号と数字は定数を始めるので、`E(C+1)` は `C` と `+1` の 2 つの添字を持つ。cobc 3.2 の読み方と同じである。

- 方言が決め、コマンドラインとバックエンドは方言に従って解析する：1 次元の表はそのため拒否し（「E needs 1 subscripts, not 2」）、2 次元の表の `E2(C+1)` は `E2(C, 1)` である。`E(C+ 1)` はそこでは cobc と同じく相対添字である。
- ほかの方言と、方言を指定しない解析では相対添字であり、厳格モードは足りない空白を報告する。
- テスト：`crates/cobaltite-parser/tests/dialects.rs` の `a_sign_with_digits_after_a_name_is_a_subscript_for_gnucobol` と `crates/cobaltite-interp/tests/programs.rs` の `a_sign_with_digits_after_a_name_is_another_subscript_for_gnucobol`。
- Java ではまだ照合していない：Java の照合テストはソースを方言なしで解析する（`crates/cobaltite-java/tests/common/mod.rs`）ので、そこでは `E(C+1)` は `GC` の 2 つの添字ではなく相対添字である。翻訳はインタープリターと同じ変換後のプログラムから始まるので、欠けているのはテストの仕組みだけである。

## 注 24：GOBACK の GIVING と RETURNING の後に書けるもの

マニュアルまたはコンパイラが書けるものを示している方言ではどれも、`GOBACK` の `GIVING` と `RETURNING` はオペランドを 1 つだけ取り、算術式は取らない。厳格モードは `MF`、`GC`、`ACU` では `GOBACK GIVING 1 + 2` を、`RM` と `FUJITSU` では指定そのものを報告する。

| 方言 | 書けるもの | 根拠 |
| --- | --- | --- |
| `MF` | 整数、`ZERO`、一意名、`ADDRESS OF` | GOBACK、HRLHLHPDF908。`H"nn"` は数字定数、HRLHLHCLANU014F002。`ZERO` は数字定数の代わり、HRLHLHCLANU014F004。0 は例にあります、GUID-3F646409 |
| `ACU` | 数字定数またはデータ項目。`RETURNING`、`GIVING` はあってもなくてもよい。`RAISING` はない | ACUCOBOL-GT 8.1.3 Reference Manual、p. 6-229、構文規則 2 |
| `GC` | 任意の字類の定数、表意定数、一意名。`RAISING` | cobc 3.2、2026-12-23 実測 |
| `RM` | 指定はなく、`RAISING` もない | RM/COBOL 12 Language Reference Manual、p. 328 |
| `FUJITSU` | `GOBACK` 文そのものがない | NetCOBOL V11.1 Language Reference（B1WD-3304-05ENZ0）、6.4 |
| `HITACHI` | 不明：手元にあるのは言語マニュアルの拡張仕様編（3021-3-605）だけで、`GOBACK` はない | – |

cobc 3.2 の `GOBACK RETURNING` の扱い（`GIVING` も同じ）：

| オペランド | cobc 3.2 |
| --- | --- |
| `1`、`1.5`、`-1`、`+1`、`"1"`、`X"01"`、`H"07"`、`ZERO`、`A`、`A(1:1)`、`FUNCTION LENGTH(A)`、`LENGTH OF A` | 受け付ける |
| `1 + 2`、`A + 1`、`A * 2`、`-A`、`(1)` | 拒否：「syntax error」 |
| `ADDRESS OF A`、ポインタ | 構文解析は通り、`RETURN-CODE` への `MOVE` として拒否される |
| `GOBACK 1`（キーワードなし） | 拒否。`-std=acu` でも同じ |

方言を指定しないと、構文解析器は Koopa と同じくここで式を受け付け、さらに GnuCOBOL と同じく英数字定数や表意定数（`GOBACK GIVING "foo"`）も受け付けるようになった。Hitachi には印がないので、どの定数も報告しない。NetCOBOL に `GOBACK` がまったくないことはまだ報告しない。テスト：`crates/cobaltite-parser/tests/dialects.rs` の `goback_gives_one_operand`。

`MF` と `GC` では、`EXIT PROGRAM` と `STOP RUN` も `GIVING` と `RETURNING` の後に同じオペランドを取る：

- `MF`：HRLHLHPDF907 と HRLHLHPDFC06。構文図はどのレベルでも `ADDRESS OF` の `OF` に下線を引いている（HRLHLHPDF911IMG、HRLHLHPDFC20IMG）ので、厳格モードは `OF` のない `ADDRESS` を報告する。`STOP RUN` では整数の後に `SIZE` も書ける。
- `GC`：cobc 3.2 は三つの文のどれでも、任意の字類の定数と `ZERO` を受け付け、`SIZE` は受け付けない。
- テスト：同じファイルの `exit_program_gives_one_operand_hrlhlhpdf907` と `stop_run_gives_one_operand_hrlhlhpdfc06`。
