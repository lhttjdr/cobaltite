# プログラムの入力の記述

この文書は英語版 [`docs/input.md`](../input.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `5bec3e5e` です。

`cobaltite run` のためにプログラムの入力（`ACCEPT`、ファイル、パラメーター、日付、存在しないプログラム）を記述するファイルと、`EXEC SQL` の実行方法を説明します：Pro*COBOL の規則、実際の Oracle データベース、PL/SQL インタープリター、OpenESQL、動的 SQL の発見、Micro Focus の指令。

関連：[precompilers](precompilers.md) · [cics](cics.md) · [dli](dli.md) · [communication](communication.md) · [文書の目次](README.md#文書の目次)

`cobaltite run --input case.toml PROG.cbl` は、ファイルが記述する内容でプログラムを実行します。記述するのは、`ACCEPT` が受け取るもの、ファイルの場所、プログラムを呼び出すときの引数、日付と時刻、スイッチの初期状態、そして存在しないプログラムが何をするか、です。

![プログラムが外から得るもの](../input-model.svg)

プログラムが外から使うものには、それぞれ記述のキーが答えます。その一部は、記述によって本物（コンピューターそのもの、ディスク上のファイル、Oracle Database）や Cobaltite の代役（PL/SQL インタプリタ、`cobaltite-mcs` のキュー）に任せることもできます。与えられたソースの中にあるプログラムはそのまま実行されます。

**ファイルが記述していないことは、プログラムがそれを必要とした時点でエラーになります。** 何かを勝手に作り出すことはしません。別の動作をさせたい場合は、以下のようにファイルにそれを書く必要があります。

```toml
format = 1                            # has to be there
name = "a customer with one order"    # for reports; else the path of this file

accept = ["4711", "Y"]                # one for each ACCEPT
now = 2024-12-31T08:30:00+01:00       # stays the same while the program runs
switches = "101"                      # UPSI-0 and UPSI-2 are on
debugging = false                     # no USE FOR DEBUGGING

[files]                               # by the name after ASSIGN, from the folder of this file
CUSTIN = "data/customers.dat"
REPORT = "out/report.txt"

[[parameters]]                        # in the order of PROCEDURE DIVISION USING
name = "LK-REQUEST"
rest = "initialized"
[parameters.values]
LK-FUNCTION = "READ"
"LK-KEY OF LK-CUSTOMER" = 4711
"LK-PRICE(2)" = -12.50

[[calls]]                             # of a program which is not there
program = "GETRATE"
return-code = 0
[calls.sets]
WS-RATE = 1.0825
```

キー `format` は、[規則ファイル](semantic-rules.md)と同じく、形式のバージョンです。知らないキーはすべてエラーになります。プログラムの終了後、ファイルにあったのに使われなかったものを報告します。間違いの可能性があるからです。

| キー | ない場合 | 書けるもの |
| --- | --- | --- |
| `accept` | `ACCEPT` はエラーになります | テキストのリスト、または `"standard-input"`。後者の場合、リテラル付きの `STOP` も標準入力から 1 行を受け取ります |
| `keys` | 画面に対する `ACCEPT` には端末が必要です | テキストのリスト。画面に対する `ACCEPT` ごとに一つです。[後述](#キー)を参照してください |
| `arguments` | コマンド行を使うとエラーになります | テキストのリスト。`ARGUMENT-VALUE`、`ARGUMENT-NUMBER`、`COMMAND-LINE` からの `ACCEPT` 用です |
| `environment` | 環境変数を問い合わせるとエラーになります。ただしプログラム自身が設定した場合を除きます | 各変数のテキストを持つテーブル。存在しない変数には `false` を書きます：`environment = { HOME = "/home/me", DEBUG = false }` |
| `now` | 日付や時刻を問い合わせるとエラーになります | グリニッジとの時差付きの日付と時刻、または `"computer"` |
| `tick` | 時刻は変わりません | プログラムが日付や時刻を問い合わせるたびに経過する秒数。それによって待つプログラムのためのものです。`now` が日付と時刻の場合だけ使えます |
| `switches` | スイッチを調べるとエラーになります。ただしプログラム自身が設定した場合を除きます | `UPSI-0` または `SWITCH-0` から順に、各スイッチの 0 か 1 を並べたテキスト。それより後のスイッチはオフです |
| `debugging` | `USE FOR DEBUGGING` を持つ節が実行されうる時点でエラーになります | `true` または `false`：デバッグが有効かどうか。GnuCOBOL の `COB_SET_DEBUG`、IBM の実行時オプション `DEBUG` に相当します |
| `files` | ここにないファイルを開くとエラーになります | パス |
| `other-files` | | `"environment"`：`files` にないファイルは、記述がない場合と同じ方法で探します |
| `parm` | | ジョブ制御の `PARM` のテキスト。プログラムはその長さを 2 バイトで受け取り、続いてテキストを受け取ります |
| `parameters` | パラメータを使うとエラーになります。`cobaltite sql` では、その内容は分かりません | 後述を参照してください。`parm` とは併用できません |
| `calls` | 存在しないプログラムを呼び出すと、`ON EXCEPTION` があってもエラーになります | 後述を参照してください |
| `communication` | `CD` を持つプログラムには `--mcs` が必要です | 後述を参照してください |
| `sql` | SQL を実行するとエラーになります | 後述を参照してください |
| `other-sql` | `sql` に応答のない SQL はエラーになります | 後述を参照してください |
| `error-maps` | OpenESQL の `ERRORMAP` はエラーになります | エラー マップ。後述の「OpenESQL」を参照してください |
| `bfiles` | Pro\*COBOL の BFILE を開くこと、読むことはエラーになります | BFILE のファイル。後述の「Pro\*COBOL の LOB」を参照してください |
| `not-found` | 100。`--sql oracle` では END_OF_FETCH の値：1403、MODE=ANSI では 100 | 行がない（残っていない）場合の `SQLCODE`。下の Pro\*COBOL のオプションを参照（Pro\*COBOL Programmer's Guide 10.2、14-14） |

プログラムが問い合わせた環境変数が `environment` になければ、実行は止まります。設定されていない変数は `false` と書きます：`environment = { "SEC-ENV" = false }`。メッセージもそう示します。

プログラムが書き出すファイルは実際に書き出されます。`DISPLAY` は、画面を除き、記述によって変わりません。

## ソースのエンコーディング

`--encoding Shift_JIS`（またはプロジェクトの `encoding`、または `COBALTITE_ENCODING`）は、ソースと登録集を読むエンコーディングを指定します。既定は UTF-8 です。

- 知られていないエンコーディングは拒否し、UTF-8 として読むことはありません。`--encoding` は "Unknown encoding"、`COBALTITE_ENCODING` は "Unknown encoding in COBALTITE_ENCODING" で、どちらもファイルを読む前に拒否します（終了コード 2）。
- 言語サーバーでは、どのプロジェクトにも属さないファイルと `cobaltite.toml` のないプロジェクトはそのような `COBALTITE_ENCODING` でファイルを拒否して一度だけ報告し、`cobaltite.toml` のあるプロジェクトは異なるエンコーディングの警告の代わりにそれを報告します（[独自のエンコーディングの登録集](#copybook-encodings)）。
- 英数字リテラルはソースにあるとおりのバイトを持ち、VALUE、MOVE、比較でも同じです。`DISPLAY` とファイルは項目のバイトを変換せずにそのまま出します。
- N リテラル、G リテラル、Micro Focus の `PIC N` はこれによって変わりません。
- Pro*COBOL のホスト変数のテキストは代わりに NLS_LANG の文字セットになります。[Pro*COBOL の SQLCA と回答](#procobol-の-sqlca-と回答)を参照してください。
- Micro Focus の `SOURCE-ENCODING` と `RUNTIME-ENCODING` は [compatibility.md](compatibility.md) を参照してください。

方言 MF、IBM、GC と、Pro\*COBOL がソースを読む場合には、固定形式と可変形式の桁をソースのエンコーディングのバイトで数えます。UTF-8 も同じです。そのため半角カタカナは Shift_JIS では 1 桁、EUC では 2 桁、Shift_JIS の § は 2 桁、UTF-8 の é は 2 桁、あ は 3 桁です（[evidence.md](evidence.md#euc-halfwidth-kana-columns)、[evidence.md](evidence.md#utf8-source-columns)）：

- Micro Focus：FLAGEUC のメッセージ 1092。Shift_JIS の半角カタカナは EUC で 2 バイトに拡張され、ソース コードがずれます（Visual COBOL 8.0、HRCDRHCDIRCH）。可変形式の 1 行は「250 single-byte or 125 double-byte characters」です（HRLHLHINTR01U999）。
- IBM：桁（column）は「a byte position within a print line or within a reference format line」です（Enterprise COBOL 6.4 Language Reference、SC27-8713-03、用語集、809 ページ）。
- GnuCOBOL：cobc 3.2 はバイトで数えます。`-std=default`、`mf`、`ibm`、`cobol85`、`cobol2002`、`cobol2014`、`rm`、`mvs`、`bs2000`、`xopen`、`ibm-strict`、`mf-strict`、`rm-strict` で実測し、可変形式（`-fformat=variable`）でも同じです。
- Pro\*COBOL：バイト。ユーザーが 2026-12-22 に決めました（[COMP5 と FORMAT](#comp5-と-format) を参照）。
- `COPY` の登録集と `EXEC SQL INCLUDE` のメンバーも、プログラムと同じように数えます。可変形式も同じで、1 桁目から 6 桁目と 7 桁目は固定形式と同じく一連番号と標識です。
- UTF-8（2026-12-22 から）：MF、IBM、GC はそのバイトでも数えます。文字数でも Koopa の幅でもありません（[evidence.md](evidence.md#utf8-source-columns)）：
  - Micro Focus は間接的な根拠です（◐）。UTF-8 のソースで固定形式の桁の単位を述べるページはありません。Unicode のソース行の唯一の尺度は、自由形式での「256 bytes of source when represented in UTF8 encoding」です（Visual COBOL 12.0、`qEqyn_rdUHZxTI1S~ofKyA`。3.0 からの `HRLHLHINTR01U008`）。用語集は桁を USAGE DISPLAY の 1 文字を格納する記憶域としています（`UlZubuEfG3a7MzmmzMWEYg`）。
  - IBM：COBOL for Linux on x86 1.2 はロケールのコード ページでコンパイルし、UTF-8 も含みます（SC28-3118-01、201、205 ページ）。桁は「a byte position」です（SC28-3117-01、648 ページ）。Enterprise COBOL for z/OS は EBCDIC のソースしか読みません（SC27-8714-03、353 ページ）。
  - GnuCOBOL：cobc 3.2 は `-std=default`、`mf`、`ibm` で、固定形式でも可変形式でも UTF-8 のバイトで数えます（実測）。
  - Pro\*COBOL は 11.1 から、UTF-8 の ASCII でない文字を引き続きすべて拒否し、そうした行にはそのメッセージだけを出します（テスト `pro_cobol_utf8_non_ascii_still_refused_once`）。
  - テスト：`utf8_columns_count_bytes`、`utf8_characters_across_an_area_are_refused`（apps/cobaltite-cli/tests/input.rs）、`source_columns_count_bytes_of_utf_8`（crates/cobaltite-cobol）、`github_30_full_width_characters`（crates/cobaltite-parser/tests/issues.rs）。
- タブはこのバイトで数えたタブ位置まで進みます。そのためタブの前の 2 バイトの文字は、タブ位置までの桁のうち 2 桁を占めます（[evidence.md](evidence.md#mf-tab-stops-in-bytes)）：
  - Micro Focus、間接的な根拠による（◐）：`SOURCETABSTOP` はタブを「指定された次のタブ位置」まで埋め（HRCDRHCDIRCE）、タブは領域を決める前に展開され（GUID-66D06BD6）、桁はバイトです（HRCDRHCDIRCH）。
  - IBM：タブの読み方を述べるページはありません。プロジェクトのタブ長とタブ位置を IBM の桁、つまりバイトで数えます。
  - GnuCOBOL：cobc 3.2 は `-std=default`、`mf`、`ibm` で、UTF-8 と Shift_JIS のバイトで数えた 8 の倍数でタブを止めます（実測）。
  - テスト：`tab_stops_count_bytes_of_the_encoding`（apps/cobaltite-cli/tests/input.rs）、`tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce`（crates/cobaltite-core）。
- ほかの方言（ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO）は、どのエンコーディングでも Koopa の桁のままです。半角文字は 1 桁、全角文字は 2 桁です。これらの方言のマニュアルにはこの点の記述が見つかりませんでした。
- フォーマッター（`cobaltite format`）も同じ桁で数えます（docs/formatter.md、エンコーディングと幅）。言語サーバーには読み取りの桁は要りません。受け取る位置は行の中の文字で数えます（テスト `definitions_after_euc_half_width_katakana_are_at_the_name`、`definitions_after_utf8_characters_are_at_the_name`、apps/cobaltite-lsp/tests/server.rs）。
- テスト：`fixed_format_columns_count_bytes_of_the_encoding`、`byte_columns_in_copybooks_includes_and_variable_format`、`pro_cobol_columns_of_euc_and_shift_jis`（apps/cobaltite-cli/tests/input.rs）、`source_columns_count_bytes_of_the_encoding`（crates/cobaltite-cobol）、`columns_count_bytes_by_dialect`（crates/cobaltite-grammars）。

固定形式または可変形式の行で、テキストがどの領域にあるか分からないとき、プログラムは実行しません。プログラムを読むだけのコマンドは代わりに警告を出します（[evidence.md](evidence.md#characters-across-the-end-of-an-area)）：

- 空白とタブ以外の文字が領域の終わりをまたぐとき：固定形式では 6、7、72 桁目の後、可変形式では 6、7、250 桁目の後（注記行では 6、7 桁目の後）、TANDEM では 1 桁目の後。固定形式の Pro\*COBOL のブロックの行では、代わりに Pro\*COBOL の規則によります（[ブロック内の領域の境目](#procobol-block-area-ends)）。テスト `characters_across_the_end_of_an_area`、`characters_across_in_copybooks_and_warnings`、`variable_format_ends_at_column_250`。
  - 桁をバイトで数える場合（MF、IBM、GC と Pro\*COBOL）、こうして分かれた文字をコンパイラーがどの領域に入れるかを述べるページは見つかりませんでした。Micro Focus は Object COBOL 4.1 から Visual COBOL 12.0 まで調べましたが、DBCS コードの 2 つの半分を分けないことはプログラマーの責任であること（HRLHLHDBCS01S015、Server Express 4.0 SP2 `lhdbcs01.htm`）と、B 領域がバイトで 72 桁目までであること（COBCH0570、`qfg1742953180060`）しか述べていません。Enterprise COBOL は DBCS の語、リテラル、注記を次の行へ続けられません（SC27-8713-03、12、48、58、117 ページ）。GC については、cobc 3.2 が `-std=default`、`mf`、`ibm` で、6 桁目か 7 桁目の後ではこうした行を拒否し（「invalid indicator」）、72 桁目の後では文字の最初のバイトを残します。それは文字ではなく、リテラルの外では定義されていない語になり、継続するリテラルの中ではそのままコンパイルされます（実測、EUC-JP と Shift_JIS も UTF-8 と同じ）。
  - MF、IBM、GC では、こうして分かれた UTF-8 の文字も拒否します（テスト `utf8_characters_across_an_area_are_refused`）。Micro Focus には分かれた UTF-8 のバイト列についての規則がありません。IBM COBOL for Linux on x86 はマルチバイト文字を含む語とリテラルを次の行へ続けられません（SC28-3117-01、12、48 ページ）。cobc 3.2 は 6 桁目または 7 桁目の後では「invalid indicator」とし、72 桁目（可変形式では 250 桁目）の後ではその文字の先頭のバイトを残し、それはもう文字ではありません（実測）。Cobaltite はそうしたバイトを実行しません。
  - それ以外（ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO）では、こうした文字の桁数は Cobaltite 独自の約束で、全角文字は 2 桁です。これらの方言のマニュアルはそれを示していません。拒否はこの約束に基づくもので、上のページに基づくものではありません。
  - 拒否しないもの：注記行（7 桁目が `*` または `/`）の 72 桁目の終わり（テキストがすべて注記だから）、Micro Focus の 1 桁目が `*` または制御文字の行全体の注記（GUID-66D06BD6）、72 桁目をまたぐ全角空白（U+3000。両側とも空白だから）。ただし、そこでリテラルが開いていないとき、つまりその行が閉じていないリテラルを残さず、継続行でもないときに限ります。リテラルは 72 桁目まで取られるので、リテラルの中でその桁をまたぐ空白は拒否します。デバッグ行（`D`）は WITH DEBUGGING MODE ではプログラムテキストなので検査します。
  - FIXED の EXEC SQL ブロックでは Pro\*COBOL が独自のメッセージでこうした文字を拒否し（[COMP5 と FORMAT](#comp5-と-format)）、そのメッセージだけを出します（テスト `pro_cobol_refuses_a_character_across_an_area_once`）。
- 桁をバイトで数える場合で、72 桁目の終わり（可変形式では 250 桁目、注記行では 7 桁目）より前にバイト数の分からない文字があるとき：そのエンコーディングの文字でないバイトを表す U+FFFD（UTF-8 も同じ）、EUC-JP の JIS X 0212 の文字（3 バイトで、符号化し直せません）、長さの異なるバイト列が表す文字。後ろが空白だけで、何バイトであってもその桁より前で終わるなら受け付けます。テスト `characters_of_unknown_bytes_in_the_areas`、`characters_of_unknown_bytes_in_variable_format`。
- 桁をバイトで数える場合の、UTF-16（`--encoding UTF-16LE`、`UTF-16BE`）の固定形式と可変形式：1 文字が 2 または 4 バイトで、そこでの桁が何かを述べるマニュアルはありません。Micro Focus はこうしたソースを読みますが（`SOURCE-ENCODING"UTF16"`、GUID-8D8BB85B）、そのページは桁について何も述べていません。Unicode のソース行の唯一の尺度は、自由形式での UTF-8 の 256 バイトです（Visual COBOL 12.0、`qEqyn_rdUHZxTI1S~ofKyA`）。自由形式は実行します。テスト `fixed_format_in_utf_16`。

可変形式のプログラムテキストは 250 桁目で終わり、上の桁と同じく数えます。その後のテキストはプログラムテキストではありません（[evidence.md](evidence.md#variable-format-column-250)）：

- GC：無視します。cobc 3.2 と同じです（`-fformat=variable` と `-std=default`、`mf`、`ibm` で実測：248 から 250 桁目の `'B'` は表示され、251 から 253 桁目のものは表示されません）。
- MF：拒否します。Micro Focus は可変形式の 1 行を "250 single-byte or 125 double-byte characters" に制限しますが（HRLHLHINTR01U999、Visual COBOL 12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`）、その後のテキストをコンパイラーがどう扱うかを述べるページは見つかりませんでした。
- IBM：拒否します。IBM には可変形式がありません。拡張ソース形式は B 領域が 252 桁目で終わる別の形式で（COBOL for Linux on x86 1.2、SC28-3117-01、45 ページ、`SRCFORMAT`）、Cobaltite はサポートしません。`PROCESS` 文や `CBL` 文の `SRCFORMAT` は拒否します。cob2 か COBOPT か構成ファイルでしか指定できないためです（SC28-3118-01、284 ページ）。
- その他の方言：その方言のページがこうした行の長さを示さないので拒否します。Pro\*COBOL は代わりに自身のメッセージを出します（IRECLEN、[COMP5 と FORMAT](#comp5-と-format) を参照）。
- 拒否しないもの：250 桁目より後の空白と、注記行（7 桁目が `*` か `/`）。タブは到達する桁で数え、登録集はプログラムと同じです。自由形式にはこうした終わりはありません。
- テスト `variable_format_ends_at_column_250`（apps/cobaltite-cli/tests/input.rs）。

IBM 方言では、マルチバイト文字（ソースの符号化で 2 バイト以上の文字）を含むリテラルは継続できません。そうしたリテラルを続ける継続行は、その文字が改行の前でも後でも拒否します。

- "The following items cannot be continued: ... Alphanumeric literals containing multibyte characters; National literals containing multibyte characters"（COBOL for Linux on x86 1.2、SC28-3117-01、48 ページ）。Enterprise COBOL 6.4 は DBCS 文字について同じことを述べます（SC27-8713-03、58 ページ）。
- 16 進表記のリテラルは継続できます。こうした文字は含みません。
- DBCS リテラル（`G"`）も継続できません（48 ページ）。間の空白行や注記行は終わりとしません（空白行はどこにあってもよい、SC28-3117-01、51 ページ）。
- Micro Focus は混合リテラル（DBCS 文字を含む英数字リテラル）を継続します："A mixed literal cannot be continued across lines. This restriction has been removed"（HRLHLHDBCS01S015）。N リテラルは "can not be split over two lines"（HRLHLHDBCS01S012）、DBCS リテラル（`G"`）は "cannot be continued across lines"（HRLHLHDBCS01S013。Visual COBOL 11.0 までの日本語のページも同じ）なので、その継続は拒否します。
- GC はどれも継続します。cobc 3.2 もそうです（実測、[evidence.md](evidence.md#utf8-source-columns)）。
- テスト `ibm_literals_with_multibyte_characters_are_not_continued`（apps/cobaltite-cli/tests/input.rs）。

エンコーディングの文字でないバイトは、読み込むところではどこでも報告します：ソース、copybook（COPY）、`-INC` や `++INCLUDE` のメンバー、EXEC SQL INCLUDE のメンバー。読み込みでは Koopa と同じくそれらを一つの U+FFFD に置き換えるので、解析と生の構文木は変わりません。

- メッセージは U+FFFD の位置（パーサーの他のメッセージと同じ行と列）で、バイトとエンコーディングを示します：`` BOOK.cpy:1:29: bytes X'8A' are no character of UTF-8, the encoding of the sources (--encoding, or `encoding` of the project) ``。
- 解析と `check` では警告です。実行（`run`、`compile` などすべての実行）では、プログラムテキスト（A 領域と B 領域、リテラル、PICTURE、名前、注記でない copybook のテキスト）にあるバイトはプログラムを拒否させ、何も実行しません。注記行、行内注記（`*>`）、注記項目、一連番号領域や識別領域にあるバイトは実行内容を変えないので、警告のままです。そのテキストは "; in a comment, which does not change what runs" で終わります。古いコードの注記はよく文字化けしています。どの方言でも同じです。
- `--json` では ID `check.encoding.bytes` になり（[json.md](json.md)）、`in` が `comment` か `program` を示します。`analyze` は manifest のユニットの `bad_bytes` に挙げます（[graph-export.md](graph-export.md)）。同じファイルは何回コピーされても一度だけ報告します。
- `cobaltite format` はそのようなファイルを拒否し、最初のバイトとその行を示します。
- 文法ファイル（`.kg`）はソースのエンコーディングにかかわらず UTF-8 です。UTF-8 の文字でないバイトは、ファイルを示すエラーになります。
- 言語サーバーは、開いた文書のテキスト（エディターが自分のエンコーディングでデコードしたもの）を、プロジェクトのエンコーディングで読んだディスク上のファイルと比べ、違うところで警告します（テスト `editor_text_against_the_file_in_the_encoding_of_the_project`、apps/cobaltite-lsp/tests/server.rs）：
  - テキストが同じ場合：ディスク上でそのエンコーディングの文字でないバイトを、その U+FFFD の位置で 16 進で示します；
  - 別のエンコーディング（UTF-8、Shift_JIS、EUC-JP、GBK、Big5、EUC-KR、windows-1252、UTF-16LE）でバイトをデコードするとそのテキストになる場合：エディターはファイルをそのエンコーディングで読み、`check`、`run` とその copybook はプロジェクトのエンコーディングで読みます。警告は最初に違う行に出ます；
  - そのようなバイトで説明できないテキストの U+FFFD。エディターが入れたものや入力されたものです。
- テスト：`crates/cobaltite-parser/tests/bad_bytes.rs`（Shift_JIS を UTF-8 として、EUC-JP を Shift_JIS として読む場合、copybook、-INC、EXEC SQL INCLUDE）、`apps/cobaltite-cli/tests/bad_bytes.rs`（`check --json`、`run --json`、`analyze`）、`shift_jis_stays_shift_jis`（apps/cobaltite-cli/tests/format.rs）。

次のものは、ソースのバイトが分からないので拒否します：

- そのエンコーディングの文字でないバイトを持つリテラル（たとえば `--encoding` なしで Shift_JIS のファイルを UTF-8 として読んだとき）。
- そのエンコーディングで複数のバイト列が表す文字のうち、ソースでのコードが分からないもの（次の段落を参照）。
- Pro\*COBOL の `WHENEVER ... DO CALL` の名前も同じです。CALL のリテラルと同じくソースのバイトで渡します。ｱ は Shift_JIS で X'B1' で、UTF-8 のバイトではありません（テスト `whenever_do_call_in_the_encoding_of_the_source`）。
- Pro\*COBOL の文のテキストも同じですが、データベースがそのバイトをそのまま保存する場合だけです（[データベースと同じ文字セット](#データベースと同じ文字セット)）。

ソースのエンコーディングで複数のコードを持つ文字は、リテラルの中でソースのコードを保ちます。Shift_JIS では ≒ が X'8790'（NEC 13 区）と X'81E0'（JIS X 0208）、纊 が X'ED40'（NEC 選定 IBM 拡張）と X'FA5C'（IBM 拡張）で、デコードするとそれぞれ一つの文字になります。

- Micro Focus では二つのコードは二つの文字です。DBCS 文字はバイトで比較され（HRLHLHDBCS0ZU902、HRLHLHDBCS01S007）、RUNTIME-ENCODING がソースのエンコーディングと同じときリテラルは変換されません（SOURCE-ENCODING GUID-8D8BB85B、RUNTIME-ENCODING GUID-12D27CD2）。したがって X'8790' の `MOVE '≒'` は X'81E0' のリテラルと等しくなりません。
- 読み込み時に、そのような文字のコードを位置ごとに記録します（ソースとすべての copybook）。リテラルは自分のトークンのコードを取り、継続されたリテラル、COPY、COPY REPLACING をまたいでも同じです。一つのリテラルが両方のコードを持つこともできます。
- インタプリタでは、VALUE、88 の値、MOVE、比較、DISPLAY、WRITE FROM、`ALL`、78 定数の英数字リテラルに適用されます。コンパイルしたプログラムと Java も IR から同じバイトを受け取り、同じものを表示し書き出します。EXEC SQL のテキストはまだ対象外です（T0273）。
- `analyze` のグラフは二つのコードを区別します。`Statement` のテキストに、エンコードして得られないコードがあるとき、ソースのとおりのテキストの 16 進を `bytes` に持ちます（[graph-export.md](graph-export.md#二つのコードを持つ文字)）。
- 拒否：ファイルから読んでいないテキスト（言語サーバーがエディターから受け取るテキストなど）。リテラルのノードの中でその文字が複数の場所に異なるコードで現れ、リテラルのものがどれか分からない場合（名前に X'ED40' の 纊、リテラルに X'FA5C' の 纊 を持つ 78 定数など）。そのような文字を含む国別リテラル（`N"…"`）。実行時の値は、どのページも表を示さない変換で決まるからです（HRLHLHCLANU014F003）。
- テスト：`crates/cobaltite-interp/tests/two_code_literals.rs`。コンパイル：`apps/cobaltite-cli/tests/compile/two-codes-mf.cbl`（バイトは `two-codes-mf.bytes`）。Java：`crates/cobaltite-java/tests/two_code_literals.rs`。

<a id="characters-written-as-another"></a>

Cobaltite が文字からソースのエンコーディングのバイトを書くときは、デコードすると同じ文字に戻るコードだけを使います。エンコーダーのコードをデコードすると別の文字になる文字にはコードを与えず拒否し、メッセージではエンコーディング名を与えられたとおりに示します（`sjis` は `sjis` のまま）。

- Shift_JIS と EUC-JP：¥（U+00A5）、‾（U+203E）、−（U+2212）。
- ISO-2022-JP：− と半角カタカナ 63 文字（U+FF61〜U+FF9F）。エンコーダーはこれらを JIS X 0208 の全角カタカナとして書きます（ｱ は ア になり、U+30A2 にデコードされる。12.2.2 "ISO-2022-JP encoder"、index ISO-2022-JP katakana）。

- 記述ファイルのテキスト（CICS の入力、`cics.assign` など）、クラスライブラリが返す名前、そのほか cobaltite-core の `encode_with` がエンコードするすべてに当てはまります。`encoded_length` と `encoder_bytes` もこれらにコードを返しません。
- WHATWG Encoding Standard のエンコーダーは ¥ を X'5C'、‾ を X'7E'、− を －（U+FF0D）のコード X'817C' と X'A1DD' に書きます（12.1.2 "EUC-JP encoder"、12.3.2 "Shift_JIS encoder"、2026-12-21 版）。
- そのデコーダーはこれらのコードを `\`、`~`、－ と読み、CP932 のマッピングも同じです（unicode.org MICSFT/WINDOWS/CP932.TXT、0x5C、0x7E、0x817C）。そのため、バイトは別の文字に戻ってしまいます。
- Java ランタイムも同じく拒否します（`Cobol.bytesIn`、クラスライブラリが返す名前）。そのコードはデコーダーから作られるためです。
- `\`、`~`、－ そのものは従来どおり書きます。ISO-2022-JP では ¥ と ‾ に固有のコード（JIS X 0201 ローマ字）があり、デコードするとそれらに戻ります。Shift_JIS と EUC-JP には半角カタカナがあります（ｱ は X'B1' と X'8EB1'）。
- テスト：`characters_written_as_another_are_not_encoded_whatwg_12_3_2_and_12_2_2`（crates/cobaltite-core）、`cics_texts_with_characters_written_as_another_are_refused_whatwg_12_3_2`（crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs）、Java でのエンコーディング名について `class_names_in_the_encoding_of_the_source_clbase06`（crates/cobaltite-java/tests/names_in_source_encoding.rs）。調査記録：[evidence.md](evidence.md#characters-written-as-another)。

一つのプログラムのソースのエンコーディングが異なるとき、`cobaltite java` はそれを拒否します。すべてのソースのリテラルを一つのエンコーディングで変換するからです。

リテラルが与える名前は、ソースのエンコーディングにおけるそのリテラルの文字であり、ソースに書かれたプログラム名と同じです。`--encoding Shift_JIS` で読んだソースの `ENTRY "日本語"` は入口点 日本語 です。

- 対象は ENTRY（HRLHLHPDF902）、EXTERNAL データ、METHOD-ID（HRLHLHOOXT07）、CLASS-CONTROL のクラスのファイル、クラスの Java 名、EXEC CICS の MAP、MAPNAME が作る名前（HRCDRHCDIR8X）です。
- CALL や CANCEL の national リテラルも、ソースのエンコーディングで渡します。
- 入口点の名前の 127 バイトの上限（HRPGRHPROG03）は、ソースのエンコーディングのバイトで数えます。漢字 60 文字は Shift_JIS では 120 バイト、UTF-8 では 180 バイトです。
- `CHARSET"EBCDIC"` では、名前は EBCDIC リテラルの ASCII 文字で、CALL と同じです（HRCDRHCDIR1T）。ASCII 以外のバイトは拒否します。名前の中でそれがどの文字かを述べたページはありません（HRCDRHCDIR1T と Server Express 2.0 の prnals 8.11 を確認）。
- MAPNAME で拒否するもの：PROGRAM-ID、ENTRY、CALL、CANCEL の、ASCII 以外の文字を含み 8 バイトを超える名前。MAPNAME は「先頭 8 文字」を残しますが、2 バイトの文字を 1 文字と数えるか 2 と数えるかを述べたページはありません（Visual COBOL 11.0 の HRCDRHCDIR8X、Object COBOL 4.1 と Server Express 2.0 から 5.0 の cyadir）。8 バイト以下の名前はどちらでも同じです。
- UTF-8 でないソースの national リテラル（`N"…"`）はその文字です。中間表現への変換が内部エラーで止まることはなくなりました。
- 中間表現への変換時に拒否するもの：エンコーディングの文字でないバイトを含む名前。16 進リテラルで起こりえます。`ENTRY X"81FD": bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`。
- テストファイル `crates/cobaltite-interp/tests/names_in_source_encoding.rs`（Shift_JIS と EUC-JP）。

`cobaltite run` は、プログラムが実行時に与える名前もソースのエンコーディングで読みます。`CALL "日本語"` も、N に 日本語 が入っているときの `CALL N` も、プログラム 日本語 を見つけます。

- 対象は CALL と CANCEL（プログラムまたは入口点）、INVOKE（メソッド）、ASSIGN のファイル名、環境変数の名前と値、"respondsTo"、"implements"、Callback と SortedCollection のメソッドが受け取る名前、ENABLE と DISABLE の KEY です。
- UNIX では、ファイル名はプログラムのバイトのままファイルシステムに渡します。Shift_JIS の `ASSIGN "データ.txt"` は、UTF-8 の名前ではなく、名前が X'8366815B835E2E747874' のファイルを開きます。Windows ではファイルシステムに文字を渡します。バイトの検査は変わらず、エンコーディングの文字でないバイトは拒否します。
- プログラムが環境変数に設定したパス（Micro Focus のファイル名マッピングが読みます。BKFHFHNAMEU002）も同じです。実行環境から来たパスは、名前の残りとバイトとして連結します。
- UNIX では環境変数の名前と値もバイトです。`DISPLAY "dd_日本" UPON ENVIRONMENT-NAME`、ACCEPT FROM ENVIRONMENT、ファイル名マッピングが探す変数（`dd_` と要素、COBDATA、MFEXTMAP、COBDIR）は、プログラムのバイトを使います。COBDATA のフォルダ（HRENRHENVV01）はこのバイトで探し、mfextmap.dat（BKFHFHNAMES016、BKFHFHNAMES017）もこのバイトで読みます。mfextmap.dat の内容もバイトです。Windows では名前は UTF-8 なので、mfextmap.dat も UTF-8 として照合します。
- 区切り文字、`$`、実行時構成の引用符とエスケープ文字（`filename_quote_char`、`filename_escape_char`）、大文字小文字を区別しない英字は、そのエンコーディングの文字の先頭でだけ認識します。Shift_JIS の文字の 2 バイト目（表 の X'5C' や タ の X'5E' など）はどれにもなりません。
- 文が何かをする前に拒否するもの：エンコーディングの文字でないバイトを含む名前。たとえば Shift_JIS の `CALL X"81FD"` は `not supported: the name of the program: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read` となります。メッセージには項目（`the name of the program in N`）や、環境変数とファイルも示します。
- コンパイルしたプログラム（`cobaltite compile`）も同じように読み、同じ名前を同じメッセージで拒否します。ソースのエンコーディングはプログラムに入ります。テストケースは `apps/cobaltite-cli/tests/compile` の `names-shift-jis-mf`（日本語の PROGRAM-ID と ENTRY の、リテラルと項目による CALL と CANCEL、ASSIGN のファイル）と `names-shift-jis-oo-mf`（日本語の METHOD-ID の INVOKE、クラスのファイル）です。
- [通信モジュール](communication.md)の CD の領域にある名前（SYMBOLIC QUEUE、SUB-QUEUE-1 から 3、SOURCE、TERMINAL、DESTINATION）もそのエンコーディングで読みます。これらは 12 文字位置の項目だからです（Server Express 4.0 SP2 の atcomm）。そのエンコーディングの文字でないバイトは、文がメッセージ制御システムに問い合わせる前に拒否します：`not supported: the SYMBOLIC QUEUE of INQ: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`。そこに入れる名前（`--started-by`、`--started-by-terminal`、受け取ったメッセージの名前）はそのエンコーディングで書きます。そのエンコーディングで 12 バイトに収まらない名前や、そのエンコーディングにない文字を含む名前は、切り詰めずに拒否します。コンパイルしたプログラムも同じです（テストケース `mcs-names-shift-jis` と `mcs-names-euc-jp`）。テストファイルは `crates/cobaltite-interp/tests/communication_names_in_source_encoding.rs` です。
- 未対応：`cobaltite java`。
- テストファイル `crates/cobaltite-interp/tests/run_time_names_in_source_encoding.rs`（Shift_JIS と EUC-JP）。

<a id="copybook-encodings"></a>

**独自のエンコーディングを持つ copybook。** `cobaltite.toml` の `encoding` を持つ `[[override]]` は、それが挙げるプログラムだけでなく、copybook とメンバー（COPY、`-INC`、`++INCLUDE`、EXEC SQL INCLUDE）にもそれ自身のパスで適用されます。そのメンバーは自身のエンコーディングで読まれ、桁もそのエンコーディングのバイトで数えます。

- そのパスに合う最後の `[[override]]` が優先されます。どれにも合わないメンバーは、これまでどおりコピーするプログラムのエンコーディングで読みます。
- プログラムと同じエンコーディングを別名で指定したメンバー（`sjis` と `Shift_JIS`）は、独自のエンコーディングを持たないものとします。
- メンバーのエンコーディングの文字でないバイトは上記のとおり報告し、そのエンコーディングを示します。
- 実行時（`run`、`compile`、`java`）、そのメンバーのプログラムテキストに ASCII 以外の文字があればプログラムを拒否します。Cobaltite はそのリテラルをプログラムのエンコーディングに変換することになりますが、そうするコンパイラはありません。Micro Focus は一つのコンパイルのすべてのファイルを一つの `SOURCE-ENCODING` で読み、それを上書きできるのはファイルのバイト順マークだけです（GUID-8D8BB85B、Visual COBOL 11.0）。エンコーディングの異なる copybook に触れたマニュアルはありません。コメントは数えません。解析と `check` は警告します。
- `cobaltite.toml` がないとき、プロジェクトのエンコーディングはプログラムから推測しただけなので、代わりに `COBALTITE_ENCODING` を使います。あるときはそれがファイルに与えるエンコーディングを保ち、異なる `COBALTITE_ENCODING` は標準エラー出力に一度だけ警告します。`--encoding` と `--project` の併用はこれまでどおり拒否します。
- テスト：`copybooks_in_encodings_of_their_own_guid_8d8bb85b`、`names_of_the_same_encoding`、`a_detected_project_gives_no_encoding`（crates/cobaltite-project）、`shift_jis_copybook_under_a_utf8_program_guid_8d8bb85b`、`utf8_copybook_under_a_shift_jis_program_guid_8d8bb85b`、`the_same_encoding_by_another_label`、`cobaltite_encoding_and_the_encoding_of_the_project`（apps/cobaltite-cli/tests/project_encoding.rs）。

<a id="byte-order-mark"></a>

**UTF-8 のバイト順マークはそのファイルを UTF-8 にします。** バイト X'EFBBBF' で始まるプログラム、copybook、メンバーは、プロジェクトのエンコーディング、`--encoding`、`[[override]]` が何であっても UTF-8 で読みます。桁は UTF-8 のバイトで数えます。Micro Focus の `SOURCE-ENCODING` は "can be overridden if the source file includes a Unicode byte order mark (BOM) for UTF-8, UTF-16" です（GUID-8D8BB85B、Visual COBOL 11.0。`eY4vVVGe4sV0CftO_viVtA`、12.0）。

- マーク付きのプログラムファイルは UTF-8 のプログラムです。`check`、`run`、`compile`、`java` はそれを UTF-8 として読み、実行し、リテラルは `SOURCE-ENCODING"UTF8"` と同じく UTF-8 です。
- マークはそのファイル自身にだけ効きます。マークのない copybook はソースのエンコーディングで読みます。
- ファイルとそのプログラムがこのように食い違うとき、そのファイルのプログラムテキストにある ASCII 以外の文字は、`[[override]]` を持つ copybook（上記）と同じく実行時に拒否します。そのようなリテラルが何になるかを述べたマニュアルはありません。マークのないプログラムの下のマーク付き copybook も、マーク付きプログラムファイルの下のマークのない copybook も同様です。コメントは数えません。解析と `check` は警告します。両方にマークを付けるか、どちらにも付けないでください。
- ソースがもともと UTF-8 なら、マークは何も変えません。
- UTF-8 の文字でないバイトは "no character of UTF-8, the encoding of the file by its byte order mark" と報告します。
- `cobaltite format` はそのファイルを UTF-8 で読み書きし、マークを保ちます。
- 言語サーバーはエディターと同じようにファイルを読むので、差異を報告しません。また、`cobaltite.toml` がファイルに与えるエンコーディングと異なる `COBALTITE_ENCODING` を、コマンドラインが標準エラー出力に出すのと同様に、ドキュメントの 1 行目で報告します。マーク付きのファイルでは、メッセージがそれを示します。
- UTF-16 のバイト順マーク（リトルエンディアン X'FFFE'、ビッグエンディアン X'FEFF'）で始まるファイルは、マークを示して拒否します。ただし、もともとその UTF-16 で読む場合（`--encoding` または `encoding`）は、マークをテキストから除きます。Micro Focus はそれを UTF-16 で読みます。別のエンコーディングで読むと、テキストでないバイトをテキストにしてしまいます。
- テスト：`byte_order_mark_makes_a_file_utf8_guid_8d8bb85b`、`byte_order_mark_of_utf16_guid_8d8bb85b`（crates/cobaltite-core）、`copybook_with_a_byte_order_mark_is_utf8_guid_8d8bb85b`、`bad_bytes_of_a_copybook_with_a_byte_order_mark_guid_8d8bb85b`、`program_with_a_byte_order_mark_is_utf8_guid_8d8bb85b`（crates/cobaltite-parser/tests/source_bytes.rs）、`copybook_with_a_byte_order_mark_under_a_shift_jis_program_guid_8d8bb85b`、`program_with_a_byte_order_mark_guid_8d8bb85b`、`byte_order_mark_of_utf16_is_refused_guid_8d8bb85b`（apps/cobaltite-cli/tests/project_encoding.rs）、`a_byte_order_mark_keeps_utf8_under_shift_jis_guid_8d8bb85b`（apps/cobaltite-cli/tests/format.rs）、`byte_order_mark_of_utf8_in_a_shift_jis_project_guid_8d8bb85b`（apps/cobaltite-lsp/tests/server.rs）、`cobaltite_encoding_against_the_project`（apps/cobaltite-lsp/tests/environment.rs）。

## キー

`keys` には、画面に対する各 `ACCEPT` で打ち込まれる内容を書きます。画面は `--dialect MF` に[あり](compatibility.md#micro-focus-の画面)、`--dialect GC` にも[あります](compatibility.md#gnucobol-の画面)：

```toml
keys = ["4711{Tab}Smith{Enter}", "{F3}"]
```

文字はそのまま打ち込まれます。`{{}` は波括弧で、ほかに `{Enter}`、`{Tab}`、`{BackTab}`、`{Left}`、`{Right}`、`{Up}`、`{Down}`、`{Home}`、`{End}`、`{Backspace}`、`{Delete}`、`{Insert}`、`{ClearField}`、`{ClearToEnd}`、`{Undo}`、`{Esc}`、`{PgUp}`、`{PgDn}`、`{F1}` から `{F12}` があります。すべてを打ち込む前に `ACCEPT` が終わった場合や、`ACCEPT` が終わらない場合はエラーになります。

このとき画面は 80 桁 25 行です。画面は各 `ACCEPT` の時点と終了時の状態のまま、テキストとして標準出力に書き出されます。色は含まれません。`keys = []` とすれば、表示するだけのプログラムを実行できます。

## 値

データ項目は COBOL と同じように名前で指定します：`A`、`"A OF B"`、`"A(1, 2)"`。複数の語からなる場合、TOML では引用符が必要です。数値項目には数値を、それ以外には必ずテキストを書きます。テキストには、`MOVE` と同じように後ろに空白が補われます。編集項目には文字がそのまま入ります。

値は収まらなければなりません。文字や桁が失われる場合はエラーになります。`{ hex = "000C" }` はどのデータ項目にもバイトをそのまま与え、その項目の長さとちょうど同じバイト数が必要です。

Micro Focus の `CHARSET"EBCDIC"` では、テキストと数値はすべてのデータと同じく EBCDIC で入ります。ASCII 以外の文字を含むテキストは、実行が始まる前に拒否します（[互換性](compatibility.md)、`CHARSET"EBCDIC"`）。

<a id="texts-of-the-description"></a>
記述の次のテキストは、リテラルと同じく、その文字のソースのエンコーディング（`--encoding`）でのバイトとしてプログラムのデータに入ります。RUNTIME-ENCODING がソースのエンコーディングである間、Micro Focus はリテラルを変換せず（GUID-12D27CD2、SOURCE-ENCODING GUID-8D8BB85B）、プログラムが外から受け取るものもそのエンコーディングです。

- そのため `--encoding Shift_JIS` または `EUC-JP` では、`accept = ['日本語']` は `PIC X(6)` をちょうど満たし、リテラル `"日本語"` と等しくなります。UTF-8 では 9 バイトです。
- これは `ACCEPT` の値（HRLHLHPDF801）、`parm`（長さはこのバイトで数えます。記述を読むときも同じで、漢字 11000 字は UTF-8 では 33000 バイトですが Shift_JIS では入ります）、`parameters` の値、`calls` が設定し返すもの（CALL、HRLHLHPDF902、EXEC CICS の `LINK`）、`environment`（ENVIRONMENT-VALUE、HRLHLHPDF80D）に当てはまります。`cics` のテキストは [cics.md](cics.md#values-and-characters) にあります。
- エンコーディングにコードがない文字（한）や、コードが複数ある文字（∪ は Shift_JIS の X'81BE' と X'879B'）は、プログラムがそれを受け取る前に、その文字を示して拒否します：`not supported: "∪" for the value 1 for ACCEPT has '∪', for which Shift_JIS, the encoding in which the source of the program is read, has no code, or more than one`。`parm` と `parameters` はプログラムの開始前に拒否します。
- `{ hex = "..." }` はそのままです。ASCII はどのソースのエンコーディングでも同じバイトです。
- コンパイルしたプログラムも同じです。Java も `parm` と `parameters` の値では同じです（`CobolSql.textBytes`、同じ拒否と同じメッセージ。[java.md](java.md) を参照）。`accept` と `calls` は拒否します。
- `arguments`（ACCEPT FROM ARGUMENT-VALUE と COMMAND-LINE）も同じく入ります。入れられないものはプログラムの開始前に拒否します。`cobaltite run` 自身のコマンド行の引数は、システムが与えるままです。
- `communication` のメッセージ（`text` と `segments`）も、メッセージ制御システムを作るときに同じく入ります：`日本語ソ表` は Shift_JIS で 10 バイトです。
- `ims` のテキストも同じです：`records` のセグメント（DL/I が入出力領域に渡し、そのキーをプログラムが与えるキーとバイトごとに比べるもの）と `messages` です。長さはこのバイトで数えます：`"表01日本語"` は Shift_JIS では 10 バイト、UTF-8 では 14 バイトのセグメントです。根拠はこれらのテキストと同じく `PIC X` データのエンコーディングについての GUID-12D27CD2 で、入出力領域はそのようなデータです。DL/I そのものについては何も述べておらず、`reference/` に IMS のマニュアルはありません。
- 画面の `ACCEPT` に入力するキー（`keys`、および端末で打ち込むもの）も同じです：`'日本{Enter}'` は `PIC X(4)` を満たします。Left、Right、Backspace、Delete はそのエンコーディングの文字単位で動き、2 バイト目が ASCII のバックスラッシュである Shift_JIS の 表（X'955C'）も同様です。文字の一部は残しません：上書き中の Backspace は上書きされたものをすべて戻し、挿入で末尾から押し出される文字は丸ごと捨てます。記述のキーにそのエンコーディングでコードがない、または複数ある文字があれば、その文字を示して拒否します（`` not supported: "∪" for value 1 of `keys` has '∪', ... ``）。端末で打ち込まれたそのような文字はベルを鳴らし、受け付けません。
- テスト `description_texts_*`（crates/cobaltite-interp/tests/description_texts_in_source_encoding.rs）、コンパイルのケース `description-texts-shift-jis-mf`、`description-parameters-euc-jp-mf`、`description-texts-refused-mf`、`description-arguments-refused-mf`、`description-parm-long-shift-jis-mf`、`description-messages-shift-jis`、`cics-web-texts-shift-jis-mf`（apps/cobaltite-cli/tests/compile）。`ims` と `keys` についてはテスト `ims_texts_*` と `screen_keys_*`（crates/cobaltite-interp/tests/dli_and_screen_texts_in_source_encoding.rs）、`texts_in_the_encoding_of_the_source_guid_12d27cd2`（crates/cobaltite-runtime/src/screen.rs）、コンパイルのケース `dli-texts-shift-jis-mf`、`screens-keys-shift-jis-mf`、`screens-keys-cut-shift-jis-mf`、`screens-keys-refused-mf`。`communication` には `description-messages-refused-shift-jis` もあります。

## パラメータ

各パラメータには、パラメータの名前と、その全体に対する `value` か、その中のデータ項目に対する `values` のどちらかを書きます。後者で全体を覆わない場合は、残りの部分の内容を `rest` で指定します：`"spaces"`、`"low-values"`、数値に 0、それ以外に空白を入れる `"initialized"`、または `"unknown"` です。指定がなければエラーになります。末尾のパラメータは省略でき、その場合プログラムはそれらなしで呼び出されます。ただし `cobaltite sql` は除きます（後述）。

`"unknown"` であるものは、文字として受け渡すことしかできません。その転記先も内容が不明になります。行う内容が不明な部分に左右されない限り、次のものがそうします：

- JUSTIFIED でない文字への文字の MOVE。
- 文字から文字への STRING。転記先のうち何も入れない部分の不明な内容はそのまま残します。`DELIMITED BY` がある場合、区切り文字の位置が分かっていなければなりません。つまり、不明な部分を見ずに見つかること、たとえばそれより前にあることです。
- 文字の UNSTRING。各部分がどこで終わるかも同じく分かっていなければならないので、`DELIMITED BY` があれば区切り文字は不明な部分より前に見つからなければなりません。なければ各部分は受け取り側の項目と同じ長さです。部分は不明な内容を文字の項目に受け渡します。数値の項目に入れるとプログラムは終了します。`DELIMITER IN`、`COUNT IN`、`POINTER`、`TALLYING` は分かっています。
- 文字の INSPECT。BEFORE と AFTER が決める範囲は分かっていなければなりません。TALLYING は、不明な内容が何であっても見つかるものが同じ場合にだけ数えます。不明な文字と比べる必要があってはならないので、その前で止まる `FOR LEADING` や `FOR CHARACTERS` は数えられますが、それを越える `FOR ALL` は数えられません。REPLACING も同じ場合に置き換え、入れたものはその後分かっています。各句が `CHARACTERS` か 1 文字の `ALL` なら、各文字はそれ自体で置き換えられるので、分かっている文字は置き換えられ、不明な文字は不明のままです。CONVERTING も同様です。
- MOVE か STRING の中で、文字の項目 1 つに対する関数 UPPER-CASE、LOWER-CASE、REVERSE、TRIM で、結果に部分参照がないもの。TRIM では、空白でない最初の文字（LEADING）、最後の文字（TRAILING）、またはその両方が分かっていなければなりません。

それ以外の使い方をすると、そのパラメータを名指しするエラーでプログラムが終了します：比較、算術、DISPLAY、日本語文字や数字に対する上記の操作、不明な区切り文字・POINTER・パターン、ほかの関数、実行に含まれないプログラムの呼び出し、ファイルに対する文です。動的 SQL 文のテキストに入れることはでき、その文は一部しか分からないものになります（後述）。コンパイルしたプログラムにはこれはありません。

プログラムが `USING` の後に `COMMAREA` を持つ場合も、同じように記述します。`EXEC CICS` を持つプログラムでは、代わりに `cics.commarea` に書きます。

## CICS

テーブル `cics` には、`EXEC CICS` が与えるもの（ファイル、キュー、端末からの入力など）を書きます。[cics.md](cics.md) を参照してください。

## IMS

テーブル `ims` には、DL/I が `EXEC DLI`、`CALL 'CBLTDLI'`、`CALL 'AIBTDLI'` に与えるものを書きます：PCB、セグメントとレコードを持つデータベース、入力メッセージです。[dli.md](dli.md) を参照してください。PCB はプログラムのパラメータなので、このような記述には `parameters` も `parm` もありません。

## OpenTP1

プログラムが `CALL` で呼び出す日立 OpenTP1 のサービスは、まだ実行しません。今は登録集だけを知っています。実装されるまでは、各呼び出しに、存在しないプログラムの呼び出しと同じように答えられます（[呼び出し](#呼び出し)）。ステータスコードは `sets` に書きます。実装のために、マニュアルの記述を以下にまとめます。探した記録は [evidence.md](evidence.md#hitachi-opentp1) にあります。

マニュアル（日本語、itpfdoc.hitachi.co.jp。ページ ID は HTML ページのファイル名）：

- OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編、3000-3-D55-A0、2024 年 4 月（PCBL….HTM）。
- OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編、3000-3-D70-50、2024 年 4 月（TCPI….HTM）。前者がメッセージの呼び出しの形式をここに委ねています。

呼び出しの形：

- **`CALL` で呼ぶ。**「OpenTP1のライブラリにある関数に対応したCOBOL-UAP作成用プログラムをCALL文で呼び出します」（PCBL0027）。
- **プログラム。**CBLDCADM、CBLDCADT、CBLDCDAM、CBLDCDMB、CBLDCIST、CBLDCJNL、CBLDCJUP、CBLDCLCK、CBLDCLOG、CBLDCMCF、CBLDCPRF、CBLDCRAP、CBLDCRPC、CBLDCRSV、CBLDCRTS、CBLDCTAM、CBLDCTRN、CBLDCUTO（PCBL0032 から PCBL0147）と CBLDCXAT（PCBL0190）。
- **要求コード。**最初のパラメータの最初の項目、`PIC X(8)` が何を求めるかを示します。例えば `'CALL    '` や `'BEGIN   '`（PCBL0114、PCBL0139）。
- **ステータスコード。**次の項目、`PIC X(5)` に 5 けたの数字が返ります：「COBOL言語のステータスコードは5けたの数字列で，USING句で指定する最初の一意名に含まれます」（PCBL0027）。`00000` は成功で、各要求コードの表の最初の行です。例えば「00000 正常に終了しました。」（PCBL0114。ほかに PCBL0139、PCBL0043、PCBL0083）。
- **例外。**CBLDCDAM は要求コードが `'DCDAMSVC'` で、`'READ'` などの機能は 2 番目のパラメータにあります（PCBL0043）。CBLDCDMB は `'DCDAMINT'` で、`'OPEN'` や `'BSEK'` などの機能を同じように渡します（PCBL0049、PCBL0055）。TAM は 4 文字のコードのあとにステータスコードがあります（PCBL0134）。

ステータスコード（ページごとに一覧があります）：

| サービス | コード | ページ |
| --- | --- | --- |
| RPC | 003nn：00301 値の誤り、00302 `OPEN` していない、00307 応答待ち時間の満了、… | PCBL0114、PCBL0124 |
| トランザクション | 009nn | PCBL0139、PCBL0140 |
| 排他制御 | 004nn | PCBL0069 |
| メッセージログ | 019nn | PCBL0073 |
| DAM | 016nn | PCBL0043 |
| TAM | 017nn | PCBL0134 |
| MCF | 71nnn、72nnn | PCBL0083、TCPI0073 |

サービスとプログラム：

- **RPC。**`CBLDCRPC('CALL    ')` はサービスグループ名、サービス名、入力とその長さ、応答の領域とその長さを渡します。データ名 C は形態です：0 同期応答型、2 非同期応答型、1 非応答型、4 連鎖、トランザクションにしないときは 32 を加えます（PCBL0114）。
- **サービスプログラム。**`PROCEDURE DIVISION USING` の 4 項目で入力、その長さ、応答、その長さを受け取り、応答とその長さを設定します。ステータスコードはありません：「ステータスコードはありません。OpenTP1でもステータスコードを参照しません。」（PCBL0030）。
- **サービス名。**「サービス名は，サービスプログラムのプログラムIDに対応させます」、ユーザサービス定義で指定します（PCBL0030、PCBL0011）。したがってソースにあるサービスプログラムは実行でき、記述ではサービス名がどのプログラムかを示す必要があります。
- **メインプログラム。**SUP は `CBLDCRPC('OPEN    ')`、`CBLDCADM('COMPLETE')`、`CBLDCRPC('CLOSE   ')` を呼びます。SPP は `OPEN`、`CBLDCRSV('MAINLOOP')`、`CLOSE` を呼びます。MHP はさらに `CBLDCMCF('OPEN    ')`、`('MAINLOOP')`、`('CLOSE   ')` を呼びます。`EXIT PROGRAM` ではなく `STOP RUN` で終わります（PCBL0029）。
- **サービスプログラムから呼べないもの。**`OPEN`、`COMPLETE`、`MAINLOOP`、`CLOSE`、`CBLDCMCF('RECEIVE ')`（PCBL0030）。
- **メッセージ。**`SEND`、`REPLY`、`SENDRECV`、`SENDSYNC`、`RECVSYNC`、`RESEND` の形式はプロトコル編にあります：「形式については，マニュアル「OpenTP1 プロトコル」の該当するプロトコル編を参照してください」（PCBL0088）。TCP/IP では TCPI0068 から TCPI0086 です。
- **XATMI と TX。**X/Open の COBOL の呼び出し：`TPCALL` などは TPSVCDEF、TPTYPE、TPSTATUS を使い（PCBL0163、PCBL0168）、TX の呼び出しは TX-RETURN-STATUS を使います。その値は TX-OK 0、TX-ROLLBACK -2 などです（PCBL0179）。
- **DML。**MCF は、OpenTP1 独自の句（`FOR … STORAGE`、`JOURNAL`、`PROGRAM`、`COMMAND`、`MAP NAME`、`SYNCHRONOUS MODE` など）を持つ通信節と、`RECEIVE`、`SEND`、`DISABLE`、`COMMIT`、`ROLLBACK [WITH STOPPING]` の文でも使えます。TP1/Server Base だけです（PCBL0149）。これが規格の通信モジュールでないというのは推論です。PCBL0149 は両者を比べていませんが、ANSI X3.23-1985 の CD 記述項（XIV-2 から XIV-4、Communication Description Entry、形式 1 から 3）にはこれらの句がなく、このモジュールには `COMMIT` も `ROLLBACK` もありません。

## 呼び出し

与えられたソースの中にあるプログラムは実行されます。それ以外のプログラムに対する各エントリは、そのプログラムの 1 回の呼び出しに対応し、ファイル中の順に使われます。`repeat = true` の場合は、それ以降のすべての呼び出しに対応します。

`sets` には、呼び出す側のプログラムのデータ項目、またはそれを囲むプログラムの `GLOBAL` なデータ項目を書きます。それらは `BY REFERENCE` で渡すものの中になければなりません。`sets` にないものは値を保ちます。`return-code` は `RETURN-CODE` に入ります。書かれていなければ、`RETURN-CODE` を設定しないプログラムと同じく 0 です。`CALL` がデータ項目付きの `RETURNING` を持つ場合、`returning` にその値を書き、`return-code` は書きません。そのとき `RETURN-CODE` は設定されないからです。`missing = true` の場合、`ON EXCEPTION` の場合と同じく、そのプログラムは呼び出せません。

## メッセージ

[通信モジュール](communication.md)を使うプログラムのために、プログラムの開始前から存在するメッセージを書きます：

```toml
[communication]
configuration = "mcs.toml"            # the queues, terminals and destinations
started-by-queue = ["ORDERS", "EAST"] # only for a CD with INITIAL; or started-by-terminal

[[communication.messages]]
queue = ["ORDERS", "EAST"]            # all names of the queue; or terminal = "T1" for a CD FOR I-O
source = "T1"                         # the terminal which it is from; not known without it
text = "ONE ORDER"
times = 3                             # three of them; one without it

[[communication.messages]]
queue = ["ORDERS", "EAST"]
segments = ["A MESSAGE ", "WITH TWO SEGMENTS"]
ends-group = true
```

メッセージは到着した日付と時刻を持つので、これには `now` が必要です。使用不可のキューに対するメッセージや、使用不可の端末からのメッセージは、プログラムがそれを使用可能にした時点で到着します。プログラムが受信しなかったものは終了後に報告されます。ファイルもキューも持たない宛先に送信したものも同様です。

## SQL

`[database]` がなければデータベースはなく、ここには文が何をするかを知るものもありません。`EXEC SQL` は、その文のテキストに対してファイルに書かれたものを受け取ります。`[database]` があれば、Pro\*COBOL の文は Oracle Database が実行します。[Pro\*COBOL のデータベース](#procobol-のデータベース) を参照してください。記述がなければ、`EXEC SQL` を持つプログラムは実行されません。

```toml
other-sql = { sqlcode = 0, row-count = 1 }   # for INSERT, COMMIT, PREPARE...

[[sql]]
statement = "SELECT TABNAME INTO ... FROM CONFIG WHERE ..."
rows = [["CUST2024"]]

[[sql]]                                      # opens a cursor
statement = "SELECT NAME, CITY FROM CUST2024"
rows = [["SMITH", "BERN"], ["MEIER", { null = true }]]

[[sql]]
statement = "DELETE FROM CUST2024 ..."
sqlcode = -911
sqlstate = "40001"
```

`statement` は、大文字と小文字、空白、行末を区別せずに、語ごとに比較されます。`...` は任意の語を表します。`OPEN C1` や `EXECUTE S1 ...` のようにプログラム中の文そのものでも、それが実行する文（カーソルの問い合わせ、または `PREPARE` や `EXECUTE IMMEDIATE` に与えたテキスト）でもかまいません。各エントリはファイル中の順に 1 回の実行に対応し、`repeat = true` の場合はそれ以降のすべての実行に対応します。

| 文 | 必要なもの |
| --- | --- |
| `SELECT ... INTO`、`VALUES ... INTO`、`SET :A = ...` | 1 行の `rows`、または「見つからない」場合は行なしの `rows` |
| `OPEN` | `rows`。`FETCH` 文が順に 1 行ずつ受け取ります |
| `FETCH`、`CLOSE` | カーソルが開いていれば何も要りません。ただし専用のエントリを持つこともできます |
| `DESCRIBE`、`PREPARE ... INTO` | `columns`。後述を参照してください |
| ホスト変数付きの `CALL` | `sqlcode` と、それが変更するホスト変数を書いた `sets`：`sets = { WS-RATE = 1.08 }` |
| Pro*COBOL の `EXECUTE BEGIN ... END;`（PL/SQL ブロック） | `CALL` と同じ：`statement = "EXECUTE BEGIN ..."`。さらに `opens` で、開くカーソル変数の行を示します。後述を参照 |
| Pro*COBOL の `CALL ... INTO` | `CALL` と同じで、さらに戻り値を 1 行の `rows` で与えます。行なしでもかまいません |
| Pro*COBOL の `RETURNING ... INTO` 付きの `INSERT`、`UPDATE`、`DELETE` | `SELECT ... INTO` と同じ：1 行の `rows`、または「見つからない」場合は行なしの `rows` |
| その他 | `sqlcode`。エントリがなければ `other-sql` の指定に従います |

`rows` がある場合、`sqlcode` を書かなければ 0 です。1 行は各ホスト変数に対する値を持ち、構造の場合はその中の各データ項目に対する値を持ちます。表は各出現に 1 行ずつ受け取ります。`{ null = true }` には標識変数が必要で、ホスト変数は元の値のままです。次のものも書けます：

- `sqlstate`：なければ、0 に対しては `00000`、「見つからない」に対しては `02000` です。それ以外の `SQLCODE` では、これがなく、かついずれかのプログラムが `SQLSTATE` を使う場合はエラーになります。
- `row-count`：`SQLERRD(3)` 用です。`INSERT`、`UPDATE`、`DELETE`、`MERGE` の後について、同じ規則に従います。
- `rowid`：Pro*COBOL で、その文が最後に挿入、更新、選択した行の ROWID です。`CALL "SQLROWIDGET"` がこれを返します（G 10.2, 4-27）。
- `message`：`SQLERRM` 用です。なければ空です。

エントリは、文が使うホスト変数の特定の値に対するものにでき、`OPEN` ではカーソルの問い合わせのホスト変数の値に対するものにもできます。同じテキストを持つほかのエントリは、ほかの値に対するものです：

```toml
[[sql]]
statement = "SELECT NAME INTO ... FROM CUST WHERE ID = :WS-ID"
with = { WS-ID = 5 }                         # a text, a number, true, false or { null = true }
rows = [["SMITH"]]
```

`with` の中の名前は文中と同じように書きます。表の要素は `"NAMES(2)"`、構造の中のものは `"REC.ID"` です。文がそれを使わない場合はエラーになります。

`OPEN ... USING` では、`with` に書く名前はカーソルの問い合わせのホスト変数の名前です。`USING` の表は、その各要素について `NAME(1)` から `NAME(n)` までの値を与えます。`n` は `FOR :n OPEN` の数で、なければ最も小さい表のすべての要素です。答えは `FOR :n` を書いても書かなくてもかまいません。スカラーは要素 1 つの表で、最も小さい表が数を決めます（G 7-10、7-7）。`USING` にスカラーもあれば `NAME(1)` だけが与えられ、`FOR :n` は最も小さい表を超えてはならないので（G 7-12）1 にしかなりません。表のない `FOR :n OPEN` も同じです。`VALUES` に表とスカラーがある INSERT も同じで、Pro*COBOL は表の最初の要素だけについて実行し、警告を出します（G 7-10）。Cobaltite もそうします。

### 複数の行と、次でない行

`PRIOR`、`FIRST`、`LAST`、`CURRENT`、`BEFORE`、`AFTER`、`ABSOLUTE`、`RELATIVE` 付きの `FETCH` には、`SCROLL` 付きのカーソルが必要です。Pro\*COBOL のスクロール可能カーソルは、応答でもデータベースでも OCI に従います（下の「Pro\*COBOL のデータベース」）。それ以外では、両端を越える `FETCH` の後の位置は、Db2 の SQL Reference に従います。SQL Reference は、最後の行の後の `NEXT` と最初の行の前の `PRIOR` について 2 通りのことを述べているので、その違いが問題になる `FETCH` には、その場合専用のエントリが必要です。

| | Db2：`FETCH NEXT ROWSET FROM C FOR :N ROWS INTO ...` | Oracle と HiRDB：表を使う `FETCH C INTO ...` |
| --- | --- | --- |
| 行数 | `FOR` の指定どおり。なければ直前の行セットと同じ数 | 最も短い表の出現数、または `FOR :N FETCH` の指定どおり |
| 残りがそれより少ない場合 | 残りの行を表に入れ、「見つからない」になります | 同じです |
| `SQLERRD(3)` | この `FETCH` の行数 | これまでのカーソルの全行数 |

決めるのは文の形式であり、`--sql` ではありません。行セットにはカーソルに `WITH ROWSET POSITIONING` が必要です。`PRIOR ROWSET` は、その前の行が足りない場合 `SQLCODE` 20237 を返します。

最後の行の後と `FETCH LAST` の後、Db2 は `INSENSITIVE` または `SENSITIVE STATIC` のカーソルが持つ行数を `SQLERRD(1)` と `SQLERRD(2)` で知らせます。ここでその数を設定するのは `SQLERRD(2)` だけです。そのときに `SQLERRD(1)` を参照するプログラムは停止させます。SQL Reference はそこにも行数が入ると述べていますが、ほかの文書は両者で一つのダブルワードだとしているからです。Db2 がそこで行数を知らせるかどうかが明らかでないときに、どちらかを参照する場合も停止させます：

- 最後の行で終わる、それ以外の `FETCH` の後。
- `INSENSITIVE` でも `SENSITIVE STATIC` でもないカーソル。これは Db2 次第です。
- 専用のエントリを持つ `FETCH` の後。

表を使う `SELECT ... INTO` は、行数が出現数より少ない場合、`sqlcode` が必要です。文書がそれを述べていないからです。表を使う `INSERT`、`UPDATE`、`DELETE`、`EXECUTE` は 1 回の実行であり、行数は、最も短い表の出現数、`FOR :N INSERT`、`FOR :N ROWS`（Db2）、`BY :N ROWS`（HiRDB の `EXECUTE`）の指定に従います。`INSERT ... VALUES` では、専用のエントリが `row-count` を持たなければ、その行数が `row-count` になります。`statement` では、文の前の `FOR :N` を省略できます。

### 名前としての Pro*COBOL のキーワード

変数は Pro*COBOL のキーワードのどれかを名前として持てます（G 付録 B、B-1 から B-3。256 語で、10.1、10.2、11.2 で同じ）。そのため拒否しません。

- 付録 B はそのような名前を「プログラム中の変数として使えない」と述べていますが、2-5 は「有効な COBOL 識別子はどれもホスト変数の識別子として使える」と述べています。
- マニュアル自身のプログラムや例がこれらの名前で変数を宣言して SQL の中で使っています：サンプル・プログラム ORACON（10.1、10.2、11.2、26 の第 12 章）の `CONTEXT`（`EXEC SQL CONTEXT ALLOCATE :CONTEXT`）、サンプル・プログラム 10（11-33）の `PRECISION` と `SCALE`、`FILENAME` と `DIRECTORY`（13-6、13-19）、`DATA`（10-15）、`HOUR` と `MINUTE`（4-17）。
- 「データベース・オブジェクト（列など）の名前として使うとエラーになることがあります」（B-1）はデータベースの話で、ここにはデータベースはありません。

すべてのバージョンで同じです（2026-12-18 に確認）：

- この規則は 8.1.5 から 9.2 の Programmer's Guide の付録 C（8.1.5 と 8.1.6 は「should not be used」、9.0 からは「cannot」）と 10.1 から 26 の付録 B にあり、どの一覧にも HOUR、PRECISION、SCALE、CONTEXT があります。
- 8.0.5 から 26 のガイドは例にホスト変数 HOUR、PRECISION、SCALE を持ち、8.1.6 からは `:CONTEXT` もあります。
- 8.0.5 のガイドは Oracle8 の予約語（付録 C）だけを「database objects」について挙げ、Precompilers 1.8 Programmer's Guide（付録 B）は Oracle の予約語（「cannot be redefined」）とキーワード（「can be redefined」）を挙げます。どちらにもこの規則はありません。

プログラムの名前も拒否しません：「Reserved Namespaces」の表 B-1（B-3）は、Oracle のライブラリの名前で始まる（O、S、L、NS など）サブプログラム名を「because of potential name conflicts」として「avoid」するよう求めています。リンク時のことで、具体的な記号は挙げていません。

#### SQL の中の PL/SQL の予約語

SQL の中で Pro\*COBOL が名前として受け付けないのは PL/SQL の予約語です：「generates an error when PL/SQL reserved words are used in SQL statements」。ただし二重引用符で囲めば使えます（SQLCHECK：10.2 の Programmer's Guide 14-28、8.1.5 から 26 で同じ。8.0.5 の 7-35 と Precompilers 1.8 Programmer's Guide 第 6 章では SQLCHECK=SYNTAX か SEMANTICS のとき、既定は SYNTAX）。

- 1.8 と 8.0.5 の SQLCHECK=NONE を `precompiler-options` に書くか、`--precompiler-option` で与えるか、EXEC ORACLE OPTION に書く（そこから有効）と、それらを報告しません。
- 8.1.5 からは SQLCHECK に NONE はなく（10.2 の 14-28）、拒否します。
- プログラムの中の SQLCHECK はプログラムの外のものより高くできません（8.0.5 の 7-35）。

`--sql oracle` のとき厳格モードは同じリリースの PL/SQL の一覧でそれを報告します：

- PL/SQL User's Guide and Reference 2.3（1.8 用）、8.0、8.1.5、8.1.6（8.1.6 と 8.1.7 用）、9.0.1、9.2（9.2 と 10.1 用）の付録 E か F、10.2 の表 D-1。
- PL/SQL Language Reference 11.1 と 11.2 から 26 の表 D-1（85 語で、どれも同じ）。

9.0.1 の一覧は HTML でも PDF でも Wayback Machine の写しでも TYPE の後、"UI" のところで切れています。そこまでは 9.2 の一覧と一語ずつ同じで、9.2 の TYPE より後の 21 語は 8.1.6 と 9.2 の両方の一覧にあるので、9.0 でもそれらを使います。2.3 の一覧は画像です。

報告する場所：

- 報告するのは名前がデータベース・オブジェクトを指す場所だけです：表、そのスキーマと別名、列の別名、DECLARE TABLE と INSERT と SET の一覧の列、式の中の列。
- 予約語である擬似列と引数のない関数、つまり CURRVAL、LEVEL、NEXTVAL、ROWID（表の後のものも）、ROWLABEL、ROWNUM、SYSDATE、UID、USER（Precompilers 1.8 Programmer's Guide の表 3-2 と 3-3）は報告せず、ホスト変数と PL/SQL の中も報告しません。
- 後のリリースのもの、たとえば ORA_ROWSCN や SYSTIMESTAMP は予約語ではなく、列の名前にできます。

#### Pro*COBOL の SQLCHECK

厳格モードはオプションのページのとおりに SQLCHECK に従います。既定の SYNTAX では PL/SQL ブロックを報告し、SEMANTICS（または FULL）ではデータ操作文の名前を DECLARE TABLE と照合します。プログラムの実行は SQLCHECK に左右されません。

- "When SQLCHECK=SYNTAX ... No semantic checking is done. DECLARE TABLE statements are ignored and PL/SQL blocks are not allowed"（Programmer's Guide 19c、14.7.54、GUID-314BF652。10.2、14-28。8.0.5、7-35、NONE も同じ。Precompilers 1.8 Programmer's Guide 第 6 章）。"You must specify SQLCHECK=SEMANTICS when precompiling a program with an embedded PL/SQL block"（6.1.4、GUID-10E4FE55）。CALL はブロックではないので報告しません。
- SEMANTICS では、SELECT、INSERT、UPDATE、DELETE、DECLARE CURSOR の問合せ（14.7.54 が挙げる文）の表は、USERID がなければ DECLARE TABLE が必要です："every table referenced in a data manipulation statement or PL/SQL block must be defined in a DECLARE TABLE statement"（D.3.1.2、GUID-5667B44F）。
- USERID があると Pro*COBOL はほかの表をデータ・ディクショナリから読みますが、厳格モードは読みません。ただし "A DECLARE TABLE definition overrides a data dictionary definition" なので、宣言した表の列は検査します（D.3、GUID-A93A8256）。
- 列がその表の DECLARE TABLE にないと報告します。表名か別名で修飾した列、または文のすべての表が列とともに宣言されているときの修飾なしの列です。
- プログラム中（EXEC ORACLE OPTION）で下げた SQLCHECK は、その位置から有効です。
- テスト `sqlcheck_semantics_of_pro_cobol`。

検査しないものとその理由：

- AT 付きの文。"Pro*COBOL checks only the syntax of remote data manipulation statements" だからです。データベース・リンク（`@`）の表。
- PL/SQL ブロックの中の名前。ブロック自身の名前かもしれません。MERGE とほかの文は 14.7.54 にありません。
- データ・ディクショナリの表、共通表式、導出表、JSON_TABLE と並ぶときの修飾なしの列。厳格モードはその列を知りません。
- SQL Language Reference 19 第 3 章の擬似列と引数のない関数（CURRENT_DATE、SYSTIMESTAMP など）、選択リストの別名。
- 14.7.54 と 6.1.4 は PL/SQL ブロックに USERID も求めますが、D.3.1.2 は接続せずに検査できるとし、"as long as your program does not call any stored procedures or functions from an anonymous PL/SQL block" と書きます。厳格モードはそのような呼出しとブロック自身のサブプログラムを区別できないので、USERID は求めません。

プログラム中の MAXLITERAL は最初の EXEC SQL 文より前で 1 回だけ有効です："Otherwise, Pro*COBOL issues a warning message, ignores the extra or misplaced EXEC ORACLE statement"（14.7.31、GUID-EF5CB1FC）。厳格モードはそのような文を報告します。実行には影響しません。

### Pro*COBOL の EXEC SQL VAR と ARRAYLEN

`EXEC SQL VAR` はホスト変数に Pro*COBOL の外部データ型を指定し（G 4-34 から 4-36、E-66）、送るときと受け取るときの変換を変えます。`PIC N` または `PIC G` のホスト変数には VAR を付けられません。

- `CHARF` は末尾の空白を残し、`VARCHAR2` はそれを取り除き、`STRING` と `CHARZ` は LOW-VALUE で終わり、`RAW` はバイトをそのまま送ります。
- `VARCHAR`、`VARRAW`、`LONG VARCHAR`、`LONG VARRAW` はデータの前に長さフィールドを持ちます（グループの最初の項目がそれを持てます）。
- `DECIMAL` と `DISPLAY` の位取りは値を丸めます。
- ANSI 動的 SQL は `TYPE` と `LENGTH` が未設定のとき VAR の型コードと長さを使います。
- `NUMBER` と `VARNUM` は Oracle の数値の内部形式（指数バイトと最大 20 個の 100 進の桁、G 8.0.5 4-13、10.2 の 4-38 Table 4-13）を持ち、記述の数値をそこに入れます。設定するのは数値のバイトだけで、VARNUM ではその前に長さバイトを置き、残りはそのままです。入力では NUMBER はホスト変数の全バイトを、VARNUM は長さバイトが示す数のバイトを取ります。
- `DATE` は 4-4 の Table 4-3 の 7 バイトを持ち、記述のテキスト `YYYY-MM-DD` または `YYYY-MM-DD HH:MI:SS` をそこに入れ（負の年は紀元前）、入力では `YYYY-MM-DD HH:MI:SS` になります。
- `{ hex = ... }` はそのバイトをどれにもそのまま入れます。
- `ROWID` は記述とホスト変数のバイトをそのままにします：マニュアルはその内容について「何も仮定できない」（10.2、4-7）とし、サイズはシステムによるとしています（8.0.5、4-14）。
- 文字集合間の変換がないため `CONVBUFSZ` は何もしません。

`EXEC SQL ARRAYLEN` はホスト表の長さを保持するホスト変数を指定します（G 6-12、6-13）：文はその数の要素を使い、表が短ければそれより少なく使います。

- `EXECUTE ... USING` のホスト表の一つが `ARRAYLEN ... EXECUTE` を持つとき、そこのホスト変数はすべてそのような表かスカラーでなければならず、そうでなければプログラムはエラーです。Pro*COBOL がプリコンパイル時にエラーにするからです（6-13）。
- PL/SQL ブロック（`EXEC SQL EXECUTE BEGIN ... END; END-EXEC`）の中のホスト表は全体が、または ARRAYLEN が示す数の要素が渡され、ブロックは 1 回実行されます（6-11、6-12）。`with` は要素を `NAMES(1)` のように与えます。
- ブロックやそれが呼ぶプロシージャは、このような表を OUT または IN OUT として返すこともできます。Sample Program 9 がそうです（6-10、6-18 から 6-21）。`sets` はその要素を `"NAMES(2)" = "X"` のように与え、与えない要素は値を保ちます。`sets` は表そのものも、渡した範囲を超える要素も与えられません。

NULL を返す PL/SQL ブロックや `CALL` は、`sets` に `{ null = true }` を書きます。たとえば `sets = { COMM = { null = true } }` です。`[database]` でも同じです。

- 標識変数があれば、ホスト変数はそのままで、標識変数は -1 になります。値を返したときは 0 になります（G 6-2、6-9）。
- 標識変数がなければ ORA-01405、SQLSTATE 22002 で、UNSAFE_NULL には関係しません。このオプションは「has no effect on host variables in an embedded PL/SQL block」だからです（14-30）。そのホスト変数はそのままです。そのときブロックのほかのホスト変数が何を得るかはマニュアルにないので、どれも設定しません。値を与える前にそのどれかを使うと、インタプリタはプログラムを終えます（ほかのホスト変数も返すブロックは、コンパイルしたプログラムでは拒否します）。

Pro*COBOL は `VARCHAR=YES` のときだけ、レベル 49 の二つの項目からなるグループを VARCHAR として扱います。既定の `VARCHAR=NO` では二つのホスト変数のグループです。`PIC N` または `PIC G` の VARCHAR は拒否されます（G 4-21、14-31）。

ホスト変数がグループのとき、その標識変数はグループ（項目より少なくてもよく、前の項目に対応します）か基本項目の標識変数表にできます。ホスト表がグループのときは、一つの基本項目の標識変数表にできます（G 4-20、7-15）。基本項目のホスト表に対する短い基本項目の標識変数表は拒否されます。

`EXPLAIN PLAN`、`AUDIT`、`NOAUDIT`、`ANALYZE`、`COMMENT ON` は解析されます。AUDIT、NOAUDIT、ANALYZE、COMMENT はデータ定義文で、ほかのデータ定義文と同じく前後でトランザクションをコミットします（SQL Language Reference 23、第 10 章）。

`CALL "SQLGLM"` と `CALL "SQLGLS"` はインタープリタとコンパイル済みプログラムの両方にあります：

- `CALL "SQLGLM"` は最後の `message` を持つ回答のメッセージ全文を返します（`SQLERRMC` は先頭 70 バイト、`SQLERRML` はその長さ）。MAX-SIZE で切り詰め、最大 512 バイトで、MSG-TEXT に空白詰めし、長さを MSG-LENGTH に入れます。8.0.5 から 26 の Programmer's Guide は SQLERRMC 以外のメッセージの形式を述べていません。メッセージは記述の `message` です。
- `CALL "SQLGLS"` は最近解析した SQL 文のテキスト（PREPARE の後の準備済みの文、または EXECUTE IMMEDIATE と EXECUTE の動的文）を SQLSTM に空白詰めし、長さを STMLEN（文がないか引数が無効なら 0）、SQL 機能コードを SQLFC（Table 8-8。CONNECT、COMMIT、FETCH、ROLLBACK、RELEASE は 0）に入れます。
  - SQLSTM には Pro\*COBOL がそのテキストに持つバイトが入り、インタープリタ、コンパイル済みプログラム、Java で同じです（T0300）。ソースまたは動的 SQL のホスト変数のバイトで、NLS_LANG の文字セットのもの（12.2, 4-33；GUID-50BE1BB8）を文字の前で切ります。STMLEN はバイト数です。
  - エンコーディングで二つのコードを持つ文字はソースのコードを保ちます（GUID-372A5104）：Shift_JIS の ≒ が X'8790' なら X'8790' のまま返り、JA16SJIS のコード X'81E0' にはなりません。
  - そのバイトが分からないとき（テキスト中に一つの文字の二つのコードがある場合、またはファイルから読んでいないテキスト）は拒否しますが、そのような文字が返すバイト（STMLEN）の中にある場合だけです。その前のバイトは返します。準備済みの文は EXECUTE と OPEN までコードを保ちます。
  - 次も拒否します：記述に NLS_LANG がなく、テキストに ASCII 以外の文字がある場合と、NLS_LANG の文字セットにない文字（NLS_LANG を設定しないときは US7ASCII）。静的なテキストでこれに当たるのは、名前が ASCII でないホスト変数がある場合だけです：名前は Pro\*COBOL が持つテキストにはありますが、データベースへ送るテキストにはありません（T0301）。テスト：`statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22`（Java でも実行）。
  - テスト：`sqlgls_gives_the_codes_of_the_source_8_16`（cobaltite-interp tests/sql/cases.rs、Java でも実行）、tests/compile/sql-oracle-sqlgls-sjis.cbl（cobaltite-cli、コンパイルしても `run` と同じ）。

`CALL "SQLROWIDGET" USING context rowid` は、その実行時コンテキストで最後に挿入、更新、選択された行の ROWID を汎用 ROWID `rowid` に入れます（G 10.2, 4-27）。インタープリタ、コンパイル済みプログラム、Java のいずれでも動きます：

- ROWID はその文の回答の `rowid` から、`[database]` があればデータベースから得ます。Oracle Database Free 23 は `INSERT`、`UPDATE`、`DELETE` の後には（最後の行の）ROWID を返しますが、問い合わせ（`FOR UPDATE` でも）と PL/SQL のブロックの後には返さないので、`[database]` があるときそれらの後の呼び出しは拒否します。テスト：crates/cobaltite-interp/tests/sql/cases.rs の `sqlrowidget_of_pro_cobol`、apps/cobaltite-cli/tests/compile/sql-oracle-rowid、tests/oracle/rowidget。
- 引数は両方とも割り当て済みでなければなりません：コンテキストは `CONTEXT ALLOCATE` で、ROWID は `ALLOCATE` で割り当てます。そうでなければ拒否します。マニュアルは割り当てが必要だと述べますが、そうでない場合どうなるかは述べていません（4-27）。
- 拒否：行が見つからなかった文やエラーで終わった文の後の呼び出し、回答に `rowid` がない文やデータベースが ROWID を返さなかった文の後の呼び出し、そのコンテキストにまだそのような文がないときの呼び出し。マニュアルはこのとき SQLROWIDGET が何を返すかを述べていません。

<a id="sqlrowidget"></a>

`SQLROWIDGET` の既定の実行時コンテキストは null アドレスか `BY VALUE` の 0 で、インタープリタとコンパイル済みプログラムで動きます。Java は拒否します。ガイドは `NULL` を渡し、"If your compiler does not allow using the figurative constant NULL in a CALL statement" のときは `S9(9) COMP VALUE 0` の項目を `BY VALUE` で渡します（G 10.2、4-27、26ai、4.8.1）。

- `CALL "SQLROWIDGET" USING NULL rowid`（ガイドの書き方）：`NULL` を引数として認める方言だけで使えます。GnuCOBOL がそれで、null アドレスを渡します（[compatibility.md](compatibility.md#call-の引数としての-null)）。Micro Focus、IBM、NetCOBOL、日立、RM/COBOL、ISO 1985、cobc の `-std=cobol85` は、それぞれのページを挙げて拒否します。
- `CALL "SQLROWIDGET" USING BY VALUE NULL-CONTEXT BY REFERENCE rowid`（`01 NULL-CONTEXT PIC S9(9) COMP VALUE ZERO`）：`BY VALUE` のあるすべての方言で使えます。`BY VALUE` でほかの値を渡すと拒否します。ガイドはそうして 0 だけを渡しているからです。
- `CALL "SQLROWIDGET" USING OMITTED rowid`：`OMITTED` は `NULL` が表す null アドレスを渡します。"equivalent to passing a null address"（Micro Focus、HRLHLHPDF804）。呼ばれるプログラムではパラメータのアドレスが NULL です（IBM、"Testing for OMITTED arguments"、Enterprise COBOL 6.4 Programming Guide、p. 567。RM/COBOL Language Reference Manual 第 2 版、p. 281。cobc 3.2 で測定）。
- 0 を持つ `SQL-CONTEXT` の項目（`CONTEXT FREE` の後、E-15）を `BY REFERENCE` で渡すと、割り当てられていないコンテキストのままで、既定のコンテキストにはなりません：ルーチンが受け取るのはそのアドレスで、null アドレスではないからです。
- `VALUE` のない `SQL-ROWID` などのハンドルの項目は、ポインタが null で始まるところでは null で始まります。GnuCOBOL がそうで、`VALUE` のない項目に初期値を与えます。T0023 の前はハンドルのこの初期値が拒否され、`SQL-ROWID` のある GnuCOBOL のプログラムはどれも実行できませんでした。
- Java は、コンテキストを `BY VALUE` で渡す呼び出しと、`OMITTED` や `NULL` のある `CALL` の翻訳を拒否します。`CobolSql.sqllib` は引数の渡し方をまだ知らされないからです。
- テスト：crates/cobaltite-interp/tests/sql/cases.rs の `sqlrowidget_in_the_default_context_of_pro_cobol`（GnuCOBOL で `NULL`、IBM と Micro Focus で `OMITTED` と `BY VALUE` の 0）、apps/cobaltite-cli/tests/compile/sql-oracle-rowid-null-gc（GnuCOBOL、`NULL`）と sql-oracle-rowid-default（Micro Focus、`BY VALUE` の 0 と `OMITTED`）、どちらも `.shows` 付き、Oracle Database Free での tests/oracle/rowidget-default（IBM、`BY VALUE` の 0）。

`message` がないとき、「no data found」で終わる文（SQLCODE +1403、MODE=ANSI では +100）は SQLERRMC に `ORA-01403: no data found` を、SQLERRML にその長さを得ます。回答でも `[database]` でも同じです：

- SQLERRMC は「the message text for the error code stored in SQLCODE」を持つからです（Programmer's Guide 12.2、8-9、8-13。8.0.5 と 26 も同じ）。
- テキストは Oracle Database Error Messages 8.0.5（15-111）、11.2（3-39）、12.2（68-47）、21（72-59）のもので、どれも同じです。

`BEGIN` または `DECLARE` で始まる動的 SQL のテキストは PL/SQL ブロックです。`PREPARE` と `EXECUTE ... USING` ではホスト変数はすべて USING に置き、回答は出力のホスト変数を `sets` で返し、名前は USING のホスト変数名かブロックのプレースホルダ名にできます。ブロック内の表はその中の文から見つけます（G 9-22）。

### Pro*COBOL の疑似型

`SQL-CURSOR`、`SQL-CONTEXT`、`SQL-ROWID`、`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB`、`SQL-BFILE` は、PICTURE を持たないホスト変数のための Pro*COBOL の疑似型です（G Table 4-6、4-12、4-25、6-23、12-6、13-5）。プリコンパイラがこれを何に置き換えるかは、ほとんど述べられていません：`SQL-CURSOR` 変数は「Pro*COBOL が生成するコードでは COBOL の集団項目として実装され」（6-22）、その項目は示されていません。ほかのものは、`ALLOCATE` が割り当てるメモリを指すハンドルです（E-7、E-37）。8.0.5 から 26 までの Programmer's Guide、12.1 から 23 までの Release Notes、Precompilers 1.8 Programmer's Guide、Pro*COBOL 1.8 Supplement を調べましたが、これ以上を述べる版はありません。ここではこれらを不透明なハンドルとして扱います。`SQL-CONTEXT` は 4 バイトで、マニュアルの例がサブプログラムに渡し、そこで `SQL-CONTEXT` として宣言し直す `S9(9) COMP` の項目と同じ長さであり（12-5、12-6）、9 桁の符号付き 2 進数として扱います。それ以外は方言のアドレスと同じ長さで、ポインタ項目として扱うので、COBOL の文はそれらで計算せず、入力の記述も値を入れません。

### Pro*COBOL のハンドルと実行時コンテキスト

`ALLOCATE :v` と `FREE :v` は `SQL-CURSOR`、`SQL-ROWID`、`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB`、`SQL-BFILE` のホスト変数を、`CONTEXT ALLOCATE :c` と `CONTEXT FREE :c` は `SQL-CONTEXT` のホスト変数を取ります（E-7、E-14、E-15、E-37、13-6）。それ以外の変数は拒否します。どれもデータベースには問い合わせません。ただしデータベースがあるときは `ALLOCATE` の内部 LOB をデータベース上で空にします（下記）：`ALLOCATE` は 0 でない新しいハンドルを変数に入れ、`FREE` はそれを返します。`CONTEXT FREE` は変数に NULL ポインタ（0）を入れます（E-15）が、`FREE` は入れません。マニュアルがそう述べていないからです。割り当てられていない、またはすでに解放されたハンドルの `FREE` は実行を止めます。マニュアルは割り当て済みでなければならないとしか述べていないからです（E-15、E-37）。ロケータの表の `ALLOCATE` と `FREE` は、`FOR :n` が示す数の要素に、`FOR` がなければすべての要素に働きます（13-6）。

`CONTEXT USE :c` と `CONTEXT USE DEFAULT` は、`WHENEVER` と同じく、ソースでその後にある実行文に効きます（12-6、E-15）。実行時コンテキストはそれぞれ自分の接続を持つので（12-7 の例 1）、ここでもそれぞれが自分の準備された文、開いたカーソル、記述子を持ちます：あるコンテキストで開いたカーソルは、別のコンテキストでは開いていません。割り当てられていないコンテキストの `CONTEXT USE :c` の後の文は実行を止めます（12-6、E-15）。

それ以外の SQL 文にある `SQL-CONTEXT` のホスト変数は拒否します：実行時コンテキストには外部データ型がなく（4-12 の Table 4-6）、マニュアルはそれを `CONTEXT ALLOCATE`、`USE`、`FREE` と `CALL "SQLROWIDGET"` でしか使いません（12-6、4-27、E-14、E-15）。テスト：crates/cobaltite-interp/tests/sql/cases.rs の `handles_of_pro_cobol`。

`ENABLE THREADS` にはプリコンパイラ・オプション THREADS=YES が必要で、ないときは拒否します（E-27）。これはほかのすべての実行文より前に一度だけ実行しなければなりません（12-6、E-27）。二度目、またはほかの文の後のものは実行を止めます。マニュアルがどのエラーかを述べていないからです。THREADS=YES のとき、`ENABLE THREADS`、`CONTEXT ALLOCATE`、`CONTEXT FREE` 以外の実行文は、`DEFAULT` でないコンテキストの `CONTEXT USE` の後になければならず、そうでなければプリコンパイラと同じく拒否します（12-5、14-29）。スレッドそのものはここでは開始しません：開始するのは COBOL で、SQL ではありません。

### Pro*COBOL のカーソル変数

`SQL-CURSOR` のカーソル変数は PL/SQL ブロックが開きます。`OPEN :cv FOR ...` で直接開くことも、ブロックが呼ぶストアド・プロシージャで開くこともあります（6-23、6-24）。ブロックの答えは、問合せの行を `opens` にホスト変数の名前で示します。そのホスト変数は割り当て済みでなければなりません：

```toml
[[sql]]
statement = "EXECUTE BEGIN demo_cur_pkg.open_emp_cur(..."
sqlcode = 0
[sql.opens]
EMP-CURSOR = [["ADAMS"], ["BLAKE"]]
```

開いているものを開くと、PL/SQL の `OPEN ... FOR` と同じく開き直します。`FETCH :cv INTO ...` はカーソルの `FETCH` と同じく次の行を、または表に次の複数の行を取ります：行が足りなければ NOT FOUND で、SQLERRD(3) は取ったすべての行を数えます（6-24、8-6）。`FETCH` そのものの答えが優先されます。ほかの形も記述子もありません（6-24）。`CLOSE :cv` で閉じ（6-25）、`FREE :cv` でも閉じます。割り当てられていない、または開いていないカーソル変数の `FETCH` は実行を止めます。マニュアルはできないとしか述べていないからです（6-25）。`COMMIT` や `ROLLBACK` の後の `FETCH` には答えが必要です。カーソル変数がまだ開いているかは問合せによりますが、Pro*COBOL には問合せが見えないからです。動的 SQL の `USING` にあるカーソル変数は拒否し、動的 SQL のブロックの答えにある `opens` も拒否します：「Cursor variables are not supported in dynamic SQL」（6-27）。

### Pro*COBOL の LOB

`SQL-BLOB`、`SQL-CLOB`、`SQL-NCLOB` のロケータは `ALLOCATE` で空の LOB を得ます（13-5）。`SQL-BFILE` のロケータは、`LOB FILE SET` かほかの文がファイルを与えるまでファイルを持ちません（13-6）。NULL は初期化されていないロケータで、標識変数は要りません（13-8）。

- そのようなホスト変数に LOB を取り出す文は、その答えから値を取ります：CLOB と NCLOB はテキスト、BLOB はテキストか `{ hex = "..." }`、BFILE は `"directory/filename"` で、最初の `/` で分けます。
- 逆に、`VALUES` や `WITH` にあるロケータは、CLOB のテキスト、BLOB のバイトの 16 進（1 バイトにつき大文字 2 桁）、または `directory/filename` をデータベースに渡し、初期化されていなければ NULL を渡します。
- `SQL-ROWID` のホスト変数も、同じように答えが与えたテキストを保持します。
- PL/SQL ブロック（動的 SQL のものも）は、その答えの `sets` でロケータを OUT または IN OUT パラメータとして設定します。マニュアルは、LOB Buffering Subsystem で書かれて FLUSH されていないロケータは IN パラメータにしかできないとしており、ロケータが OUT パラメータになりうることを前提にしています（13-7）。そのようなロケータ、およびバッファリングが有効なロケータへの `SELECT` は実行を止めます。

BFILE のファイルは入力の記述にあり、`LOB FILE SET` や `BFILENAME` が与える `DIRECTORY` の別名と `FILENAME` で探します。大文字と小文字も含めて同じでなければなりません：

```toml
[[bfiles]]
directory = "LOB_DIR"
filename = "image.gif"
content = { hex = "474946383961" }  # またはテキスト
```

LOB の文（13-8 から 13-19、E-42 から E-50）は、データベースに問い合わせずに実行します。量とオフセットは、BLOB と BFILE ではバイト、CLOB と NCLOB では文字で数えます。オフセットは 1 から始まり、既定値も 1 です（13-7、13-8）：

- `READ` はオフセットからバッファに読みます。バッファの長さは `WITH LENGTH`、なければホスト変数の長さ、`VARCHAR` のテキスト部分、または `EXEC SQL VAR` の長さフィールドの後の部分です。文字は UTF-8 で入れ、入るだけ入れます。量が 0 か、バッファより大きいときはポーリングで読みます：`READ` ごとに次の断片を返し、終わりに達した断片は NOT FOUND（1403、または MODE が決める値）を返し、量はその最後の断片の長さです（13-15、13-20）。一度に読むときは、オフセットが終わりより後のときだけ NOT FOUND です。固定長のバッファでは CLOB を空白で埋め、BLOB ではバッファの残りをそのままにします。BFILE はそのロケータで開いてある必要があります（13-16）。
- `WRITE` はバッファをオフセットに、`APPEND` があれば終わりに書きます。そこが終わりより後なら、その前をゼロ・バイトか空白で埋めます。`ONE`（既定）は量だけ書き、バッファにはそれだけなければなりません。`FIRST`、`NEXT`、`LAST` は各断片を前の断片の後に書き、`LAST` は合計を量に入れます。合計が `FIRST` の量より少ないとエラーです（13-17）。オフセットのある `NEXT` と `LAST` は拒否します。マニュアルではそこにオフセットがないからです。
- `COPY` と `LOAD FROM FILE` は、ソースの終わりでエラーなしに止まり、すき間をゼロ・バイトか空白で埋めます（13-10、13-14）。`LOAD` はファイルのバイトを AL16UTF16（ビッグ・エンディアンのバイト対、下記）として変換せずに CLOB か NCLOB に入れ、余った 1 バイトは捨てます。`READ` と同じく、そのロケータで開いた BFILE を必要とします。マニュアルは `LOAD` についてはそう述べていません。
- `ERASE` は終わりまでをゼロ・バイトか空白で上書きし、その数を返します（13-12）。`TRIM` で今の長さより長くするのはエラーです（13-17）。`APPEND` は同じ型の LOB を加えます（13-8）。
- `ASSIGN` は両方のロケータを同じ LOB またはファイルに向けます（13-9）。BFILE が開いているのは、それを開いたロケータに対してだけです（13-14）。
- `CREATE TEMPORARY` は空の一時 LOB を作り、`FREE TEMPORARY` はそれを解放して、ロケータを初期化されていない状態にします（13-10、13-13）。
- `OPEN` は LOB を READ ONLY（既定）か READ WRITE で開き、`CLOSE` は閉じます。内部 LOB では LOB そのもの、BFILE ではロケータについてのことです（13-14）。同時に開けるのは LOB 32 個と BFILE 10 個までで、後者は `SESSION_MAX_OPEN_FILES` の既定値です。`FILE CLOSE ALL` はすべての BFILE を閉じます（13-12）。
- `DESCRIBE` は属性をそれぞれのホスト変数に入れ、SQLERRD(3) がその数を示します（13-18、13-19）。`DIRECTORY` と `FILENAME` は入るように切り詰め、そのとき標識変数は元の長さを得ます。`CHUNKSIZE` は、データベースが決めるので拒否します。
- `ENABLE BUFFERING`、`DISABLE BUFFERING`、`FLUSH BUFFER` は、バッファリングが有効かどうかを記録します。書き込みはすぐに行いますが、LOB Buffering Subsystem と同じく、そのようなロケータでの `ASSIGN`、`READ`、`WRITE` 以外の文、終わりより後への書き込み、`FLUSH` の前の `DISABLE BUFFERING` と `COMMIT` は拒否します（13-7、13-11）。

マニュアルがエラーとし、どのエラーかを述べていないものは、実行を止めます：

- 初期化されていない LOB や BFILE、割り当てられていないロケータ。
- `APPEND`、`ASSIGN`、`COPY` で型が違うこと。
- 内部 LOB だけのところでの BFILE やその逆。
- READ ONLY で開いた LOB や BFILE への書き込み。
- 開いていないものを閉じること。
- LOB が開いているときの `COMMIT`（13-9）。
- 一つの文で異なるデータベースのロケータを混ぜること（13-7）。
- 4 GB を超える量やオフセット（13-7）。

マニュアルが述べていないことも実行を止めます：

- `ALLOCATE` が与えた、どの表にもない空の LOB の変更。
- 行がロックされていない表の LOB の変更（ロックは `FOR UPDATE`、またはそれを返した `RETURNING` のある `INSERT` や `UPDATE` が行います。13-5）。
- `COMMIT`、`ROLLBACK`、データ定義文でトランザクションが終わった後の表の LOB のロケータ（13-3）。
- 開いているものを開くこと。

`ROLLBACK` は開いている LOB を捨てます（13-9）。

### Pro*COBOL の COMMIT

`COMMIT` では `COMMENT 'text'` と `FORCE 'text' [, integer]` は択一で、`RELEASE` は `COMMIT [WORK]` または `COMMENT` の後に書き、`FORCE` の後には書きません（G E-11）：
`COMMIT [WORK] [COMMENT 'text' [RELEASE] | FORCE 'text' [, integer] | RELEASE]`。
`COMMENT` 付きの `COMMIT` は通常の `COMMIT` と同じく現在のトランザクションを終えます。`COMMIT FORCE` は in-doubt トランザクションだけをコミットし、現在のトランザクションには影響しないので、FOR UPDATE のカーソルは閉じません（G 3-17、E-11）。

### DESCRIBE

列の名前とともに埋めるのは、Db2 の `SQLDA` だけです：

```toml
[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"   # or "DESCRIBE S1 ..."
columns = [{ name = "NAME", type = 448, length = 20, ccsid = 37 }, { name = "PRICE", type = 485, length = [7, 2] }]
```

`type` と `length` は `SQLTYPE` と `SQLLEN` で、10 進数では精度と位取りです。問い合わせでない文は `columns = []` です。`columns` を持つエントリは `DESCRIBE` 専用なので、`OPEN` には `rows` を持つ別のエントリが必要です。`SQLN` が列の数より小さい場合、それを知らせるのは `SQLD` だけです。データベースがそうするなら `sqlcode = 236` を加えてください。文字または図形文字の列（`SQLTYPE` 448 から 473）には `ccsid` が必要で、`SQLDATA` の最後の 2 バイトに入ります。`FOR BIT DATA` では 65535 です。ラージオブジェクトは拒否します（エラーにします）。記述子を使う `OPEN`、`FETCH`、`EXECUTE` には、ポインタである `SQLDATA` と `SQLIND` が必要です。8 バイトで `X'0000'` から始まり、5〜6 バイト目にフラグ `X'0001'` を持つ `SQLNAME` はホスト変数配列を表し、7〜8 バイト目がその要素数です。行セットの `FETCH` にはこれが必要で、1 行の `FETCH` は最初の要素に入れ、`EXECUTE ... FOR n ROWS` は各配列から `n` 個を取ります。その最後の `SQLVAR` は行数のためのもので、フラグ `X'0002'` を持ちます。

### Pro*COBOL の記述子

`--precompiler-option DYNAMIC=ANSI`（または `MODE=ANSI`）を指定すると、Pro*COBOL は ANSI 動的 SQL の記述子を自分で保持します（Pro\*COBOL Programmer's Guide 10.2、第 10 章）。このオプションがなければ拒否されます。

- 受け付けるもの：`ALLOCATE`、`DEALLOCATE`、`SET`、`GET DESCRIPTOR`、`DESCRIBE INPUT | OUTPUT ... USING [SQL] DESCRIPTOR`、および `EXECUTE` と `OPEN` の `USING [SQL] DESCRIPTOR`、および `FETCH` の `INTO [SQL] DESCRIPTOR`。
- 拒否するもの：`EXECUTE` と `OPEN` の `INTO DESCRIPTOR`。マニュアルは `RETURNING` のホスト変数がどの記述子に属するかを述べていません。
- 記述子はプログラムの実行中ずっと存在し、`GLOBAL` のものはすべてのファイルから、`LOCAL` のもの（既定）は割り当てたファイルからのみ見えます。

`DESCRIBE OUTPUT` には `columns` を持つ回答が必要で、各列にデータベースが示す内容を書きます：

```toml
[[sql]]
statement = "DESCRIBE OUTPUT S1 ..."
columns = [
  { name = "ENAME", oracle-type = 1, oracle-length = 10, nullable = 1 },
  { name = "EMPNO", oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 0 },
]
```

`oracle-type` はデータベースが返す型コードです：`TYPE_CODE=ORACLE` では Oracle の型、`TYPE_CODE=ANSI` では Table 10-1 の ANSI コードまたは Oracle コードの負の値です。`oracle-length` は `LENGTH` で、NCHAR では文字数、それ以外はバイト数です。ほかは任意です：

- `precision`、`scale`；
- `nullable`（列が NULL を持てるなら 1）；
- `octet-length`、`internal-length`、`character-set`；
- `national-character`（NCHAR または NVARCHAR2 なら 2、文字列の列なら 1、それ以外は 0）。

列には Db2 の `type` と `length` か、これらかのどちらかを書き、両方は書きません。`DESCRIBE INPUT` は `COUNT` とバインド変数の名前（文のテキストに書かれているとおり）を返します。

項目の DATA は、その TYPE により Table 11-2（11-12）のコードのとおりに変換されます：`TYPE_CODE=ORACLE` ではそのコード、`TYPE_CODE=ANSI` では Table 10-1（10-3）のコードまたは Oracle コードの負の値です。値セマンティクスでは、TYPE を DATA より前に設定しなければなりません。`PIC X(n)` のホスト変数では、`EXEC SQL VAR` で与えたのと同じです（4-6 から 4-8）：

- VARCHAR（9）と VARRAW（15）はデータの前に 2 バイトの長さフィールドを持ちます；
- LONG VARCHAR（94）と LONG VARRAW（95）は 4 バイトのものを持ちます；
- RAW（23）と LONG RAW（24）はバイトそのままです；
- NUMBER（2）は Oracle の内部形式のバイトです（4-7）。`EXEC SQL VAR ... IS NUMBER` と同じで、Table 11-2 はこれに `PIC X(n)` を与えています。

VARCHAR2（1）は、どの MODE でも `PIC X(n)` に使えます。Table 11-2 は各コードにどの COBOL のデータ型が対応するか（「PIC X(n) when MODE=ANSI」はそれだけで VARCHAR2 になるもの）を示すもので、設定できるコードを限るものではありません：「you must set the type to be the external type of your host variable」（10-12）。Sample Program 12 は DYNAMIC=ANSI だけで `PIC X(80)` に 1 を設定し（10-22 から 10-25）、Method 4 のサンプルも 1 に変換します（11-16）。8.1.5 から 26 のガイドは同じ表とサンプルを持ち、8.0.5 には ANSI 動的 SQL がありません。

出力の項目は、`FETCH` の前に TYPE と LENGTH だけがあればよく、設定しても `DESCRIBE OUTPUT` から得てもかまいません。DATA がなければ `FETCH` は各値を TYPE と LENGTH に従って項目に保ち、`GET DESCRIPTOR ... DATA` はそれを、ほかのホスト変数と同じように自分のホスト変数にコピーします。`PIC X` には数値が文字になり、入りきらなければ切られて `SQLWARN1` が立ちます。ガイドは出力を「before doing a FETCH」設定し、「After the FETCH of the output descriptor, use GET DESCRIPTOR to access the returned data」と述べ（10-4）、ANSI の値セマンティクスは「makes a copy」、そうしないのは `REF DATA` だけです（10-5）。Sample Program 12 はこうしており（10-24、10-25）、8.1.5 から 26 のどのガイドも同じです。

次のものは、マニュアルが述べていないので拒否されます：

- VARNUM（6）、DATE（12）。その Oracle の内部形式を持つ COBOL のデータ型はありません（Table 4-3、4-4）。また ANSI の型 NUMERIC、SMALLINT、REAL、DOUBLE PRECISION、DATE、CHARACTER VARYING。マニュアルがどの COBOL のデータ型に対応するかを述べていないからです；
- `TYPE_CODE=ANSI` で値のない LENGTH（既定の長さはマニュアルにありません）。VARCHAR2（1）と LONG（8）以外の RETURNED_LENGTH。「固定長文字型では未定義」だからです（10-12、10-19）。`PIC S9(9) COMP` の RETURNED_LENGTH。10-4 は認めず、10-6 の例は使っています；
- 実行時のエラーが何か：割り当て済みの記述子の ALLOCATE、割り当てていない記述子の DEALLOCATE（10-10、10-11）、COUNT より大きい n の SET VALUE n、COUNT がバインド変数の数と違う記述子での OPEN や EXECUTE、バインド変数のある文で USING のない OPEN（10-18）、0 より大きくない項目番号（10-11）。Table 8-4 には「07008 invalid descriptor count」と「07009 invalid descriptor index」がありますが、どの文がそれを返すかはありません。
  - 8.1.5 から 26 までの Programmer's Guide（第 10 章、付録 E、Table 8-4）、Release Notes 12.1 から 23、Getting Started 8.1.6 から 10.2、Pro\*COBOL Supplement、Pro\*C/C++ Programmer's Guide 1.8、SQL Language Reference 19、23、26 を調べました；
- EXECUTE と OPEN の INTO DESCRIPTOR。DML の returning 句のためのものです（10-17、10-18）が、RETURNING のホスト変数がどの記述子に属するかを述べたマニュアルも例もありません（Programmer's Guide 8.0.5 から 26、SQL Language Reference 19、23、26、Pro\*C/C++ Programmer's Guide 19）。

`FETCH ... USING DESCRIPTOR` は `INTO DESCRIPTOR` として扱います：10-7 の例は USING、10-19 の構文は INTO と書いています。

#### Method 4 の SQLDA

Oracle 動的 SQL Method 4 の SQLDA は、プログラム自身が宣言する集団項目で、名前にはコロンも引用符も付けません（Pro\*COBOL Programmer's Guide 10.2、第 11 章）：

- `DESCRIBE [SELECT LIST FOR] statement INTO group` と `DESCRIBE BIND VARIABLES FOR statement INTO group`；
- `OPEN`、`EXECUTE`、`FETCH` の `USING DESCRIPTOR group`。

これらの文がデータを得る方法：

- `DESCRIBE BIND VARIABLES FOR` は準備済み文のテキストからプレースホルダの名前を得るので、回答は要りません。
- `DESCRIBE SELECT LIST FOR` は `DESCRIBE OUTPUT` と同じく `columns` を持つ回答が必要で、SQLDA では `nullable` が必須、NUMBER の列では `precision` と `scale` も必要です。
- `OPEN` と `EXECUTE ... USING DESCRIPTOR` は SQLDA が指すバッファからバインド変数の値を読み、文のテキストにある名前で回答を照合します。
- `FETCH ... USING DESCRIPTOR` は SQLDA の型と長さに従って行をそれらのバッファへ入れます。

外部データ型ごとのバッファ：

- NUMBER (2)、FLOAT (4)、VARNUM (6)、VARCHAR (9)、ROWID (11)、DATE (12)、VARRAW (15)、RAW (23)、LONG RAW (24)、LONG VARCHAR (94)、LONG VARRAW (95) のバッファは、EXEC SQL VAR が与えるのと同じ形式で（11-12 の Table 11-2 はそのために第 4 章を参照しています）、VARCHAR などの長さフィールドはバッファの中にあります。リトルエンディアンの規則ではこの長さフィールドは EXEC SQL VAR と違ってマシンのバイト順です（後述）。そのため、型を変換しない NUMBER の列は Oracle の内部形式で取り出されます（11-14）。
- DECIMAL (7) には変換書式文字列が必要です：SELDFMT または BNDDFMT のアドレスに `PP.+SS` または `PP.-SS` を置き、その長さを SELDFMTL または BNDDFMTL に入れると、精度と位取りが決まります（11-7、11-8）。マニュアルは書式文字列をパック 10 進数だけに使えるとしているので、読むのは DECIMAL のときだけで、負の位取りは拒否されます。
- 拒否するもの：STRING (5) と CHARZ (97) は Table 11-2 が EXEC SQL VAR 専用としているため、UNSIGNED (68) は同表がサポートしないとしているため、DISPLAY (91) は SQLDA に位取りがないため拒否されます。

ここでの Method 4 のその他の扱い：

- SQLDA はフィールドの名前で見つけます（11-4 から 11-10）：SQLDNUM、SQLDFND、および OCCURS の表（SELDVAR または BNDDVAR）で、SELD*/BNDD* の V、FMT、VLN、FMTL、VTYP、I、H-VNAME、H-MAX-VNAMEL、H-CUR-VNAMEL、任意で I-VNAME、I-MAX-VNAMEL、I-CUR-VNAMEL を持ちます。SELDFCLP/BNDDFCLP と SELDFCRCP/BNDDFCRCP（予約、ゼロ、11-10）は見ません。`DESCRIBE statement INTO group` は `DESCRIBE SELECT LIST FOR` と同じです（11-17）。
- `CALL "SQLADR"` は BUFFER のアドレスを ADDRESS に入れ（11-10）、`CALL "SQLPRC"` と `CALL "SQLPR2"` は長さから精度と位取りを取り出し（11-14、11-15）、`CALL "SQLNUL"` はデータ型コードの最上位ビットを消して NULL 状態を返します（11-15）。SQLDA と同じく、インタープリタでもコンパイル済みプログラムでも動きます。
- DESCRIBE BIND VARIABLES FOR は SQLDFND（SQLDNUM より多ければ負、11-5）、プレースホルダの名前とその長さ（標識変数の名前も同様、`:NAME:IND` と書く）を設定し、データ型コードをゼロにします（11-11）。名前が示されない `?` プレースホルダには `?` を入れます。MAX-VNAMEL より長い名前は、そのとき Oracle が何を書くかマニュアルにないため拒否されます（11-9）。RETURNING ... INTO を持つ文は拒否されます：Method 4 は DML RETURNING をサポートしません（11-1）。
- DESCRIBE SELECT LIST FOR は SQLDFND、名前、Table 11-1 の内部データ型コード（列が NULL を許すなら最上位ビットを立てる、11-8、11-15）、SELDVLN を設定します。SELDVLN は `oracle-length`、NUMBER では次の上位バイトが精度、下位バイトが位取りです（11-7、11-14）。負の位取りの書き方はマニュアルにありません。ここでは下位バイトを 2 の補数の符号付きバイトとします。Programmer's Guide 10.1 から 26、Pro*COBOL Supplement 1.8、Pro*C/C++ Programmer's Guide 1.8 にもありません。
- SQLPRC が「特定の SQL データ型」でゼロを返す（11-15）のは、ここでは位取りが -127 の型、つまり 11-15 の Table 11-4 の FLOAT、FLOAT(n)、REAL、DOUBLE PRECISION です。SQLPR2 はそのまま返します。
- FETCH は文字を左詰め、数値を右詰めにし（11-28）、標識変数を NULL なら -1、それ以外は 0、テキストが切り詰められたらその長さにします（11-8）。記述の行の NUMBER は、行が列の位取りを示さないため、記述での書き方のまま文字バッファに入ります：NUMBER(7,2) の列の 482.50 はそこでは 482.5 です。
- SELDI/BNDDI のアドレスの標識変数は 4 バイトのフルワードとして書きます：Figure 11-1（11-4）は PIC S9(4) COMP、11-18 と 11-26 の例は PIC S9(9) COMP と宣言しています。EXECUTE と FETCH の `FOR :n` では、項目 j の次の行の要素は前の要素の SELDVLN(j)/BNDDVLN(j) バイト後（11-29）、その標識変数は前の 4 バイト後で、これもマニュアルにはありません。
- INTEGER (3) のバッファと標識変数は、規則が示すマシンのバイト順（`run.byte-order`）で読み書きします。この規則がないとプログラムは拒否されます。
  - "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA"（10.2、11-3。26、GUID-55C667BD）。Table 11-2（11-12）もそうしたプラットフォームでは INTEGER に COMP5 を挙げています。
  - そのため IBM の規則（ビッグエンディアン）では Figure 11-1 のとおり COMP で動き、Micro Focus の規則（リトルエンディアン）ではバッファは COMP-5 です。そこで 1 を持つ COMP のバッファは 16777216 と読まれ、SQLLIB も同じように読むはずです。
  - 型はバッファの USAGE から取りません。SQLADR はアドレスしか渡さないためです。
  - COMP-5 の SQLDA のフィールドは COMP と同じくバイトに収まる値を何でも持てるため、NULL を許す列に DESCRIBE が SELDVTYP に立てる上位ビット（11-8）も収まります。
  - `crates/cobaltite-interp/tests/sql/cases.rs` の `oracle_method_4_integer_byte_order` で固定しており、Java ランタイムも同じテストを実行します。データベースでは `apps/cobaltite-cli/tests/oracle/method4mf.cbl`（COMP-5 と Micro Focus の規則にした `method4.cbl`）で固定しています。
- そうしたバッファにある VARCHAR (9)、VARRAW (15)、LONG VARCHAR (94)、LONG VARRAW (95) の長さフィールドも、同じくマシンのバイト順で読み書きします。
  - Table 11-2（11-12）の注 2："Include the n-byte length field"。Pro*COBOL はこれを `PIC S9(4) COMP` と宣言します（10.2、4-21）。
  - `COMP-5=yes` ではプリコンパイラが生成する項目は COMP-5 になり、`COMP-5=no` では "precompiled files generally do not run on Intel platforms" です（Getting Started for Windows 10.2、2-2）。したがって SQLLIB は長さフィールドをマシンのバイト順で読みます。
  - そのため Micro Focus の規則では長さフィールドは COMP-5 でなければなりません。`CALL "SQLADR"` のバッファが 2 または 4 バイトの COMP、BINARY、COMP-4 の項目で始まる集団項目なら、値にかかわらずプログラムの実行前に拒否します。バイトを入れ替えて読むと 256 は 1 になり、`COMP-5=no` でどうなるかはマニュアルにありません。
  - ここでは COMP5 オプションを拒否するため（「COMP5 と FORMAT」を参照）`PIC X(n) VARYING` の -LEN は COMP になり、これらの規則では `CALL "SQLADR"` に渡した VARYING 項目も同じく拒否します。
  - EXEC SQL VAR は上位バイトが先のままです。プログラム自身が宣言した長さフィールドを `COMP-5=yes` が変換するかどうか（"potential host variables"）を述べたページはありません。
- FLOAT (4) のバッファはプログラムの COMP-1 または COMP-2 です（Table 11-2、11-12）。IBM の規則では 16 進浮動小数点、Micro Focus の規則では 2 進浮動小数点です（`run.floating-point`）。
  - "set SELDVTYP(J) to 4 and SELDVLN(J) to the length of COMP-1 numbers on your system"（10.2、11-14）。
  - 2026-12-22 より前は、どの規則でも 2 進浮動小数点として読んでいました。
- どちらも `crates/cobaltite-interp/tests/sql/cases.rs` の `oracle_method_4_length_fields` と `oracle_method_4_float` で固定し、Method 4 以外の COMP-1 と COMP-2 のホスト変数は `comp_1_and_comp_2_host_variables` で固定しています。Java ランタイムはこの 3 つを実行し、バイト単位で同じ結果になります。
- 未解決：SQLDA 自体のフィールド（SQLDNUM、SELDV、SELDVLN など）は USAGE どおりに読むため、11-3 の同じ注記がそこにも COMP5 を求めているにもかかわらず、リトルエンディアンの規則でも COMP の SQLDA が動きます。そうしたプラットフォームの実際の SQLLIB はおそらく読み違えますが、その動作を述べたページはなく、ここでは SQLLIB より寛容です。
- プレースホルダの数が SQLDNUM と違うときの OPEN や EXECUTE は、どうなるかマニュアルにないため拒否されます。
- Method 4 のフィールドの短い一覧にあった SELLN、SELTYP、SELPREC、SELSCL、SELNUL、SELNAM は、Programmer's Guide 8.0.5 から 26 のどの Method 4 の SQLDA にもありません。SELTYP、SELPREC、SELLEN、SELNAME は ANSI 動的 SQL の項目で（10-6）、SELSCL と SELNUL はまったく出てきません。

### Pro*COBOL の WHENEVER

`WHENEVER` の範囲は位置で決まります：同じ条件の別の `WHENEVER` に置き換えられるまで、ソースファイルの最後まで、それが書かれたプログラムの後のプログラム単位にある SQL 文にも及びます（G 8-15、E-69）。その動作は文の所に置かれるので、ラベルが指す段落は文のあるプログラムのものです。その名前の段落がそこになければ、未定義です。未定義の名前は、範囲内の文がそれを使うとき、実行の前に拒否されます：`DO PERFORM` は範囲内の各文の後に PERFORM を置き（Pro*COBOL Programmer's Guide 12.2、8-14）、「the usual rules for PERFORMing a paragraph」が適用され（8-15）、プログラム単位にないものを指す動作は「at compile or run time」のエラーです（8-17）。ガイドにも Error Messages にもこれに対するプリコンパイラのメッセージはないので、報告するのはコンパイラです。範囲内に文がなければ PERFORM はなく、何も拒否されません。

`DO PERFORM` や `GOTO` がプログラムにない段落を指すときは、引き続き実行の前に拒否し、メッセージで理由とすべきこと（その節か段落を定義する）を示します。拒否を動作が起きる時点まで遅らせるオプションはありません。そのようなプログラムを受け付けるコンパイラはないからです。

- Pro\*COBOL はそこに普通の PERFORM を生成し、「the usual rules for PERFORMing a paragraph or section」が適用されます（Programmer's Guide 26、GUID-CA276F71；19c 8.3.9.1、8-15）。`GOTO` は「branches to the specified paragraph or section」です（GUID-3BA38460；19c 8.3.8.9、8-14）。
- COBOL コンパイラは宣言されていない手続き名を COBCH0348 として拒否します（Visual COBOL 12.0 Messages、ovb1742952362934；SE 4.0 SP2 emsynt 0348）。重大エラーは「the compiler will not generate code unless corrected」のエラーで（SE 4.0 SP2 emsynt）、指令で重大エラーに上げたものでない限り、CHANGE-MESSAGE でも重大エラーは下げられません（Object COBOL Developer Suite 4.2 と SE 4.0 SP2、cyadir.htm、CHANGE-MESSAGE）。
- テスト用の代替プログラムのために拒否を遅らせる案は検討のうえ却下しました（ユーザー、2026-12-22）：コンパイラが受け付ける動作ではなく、マニュアルの根拠もありません。
- `cobaltite check` は実行の前にこれを報告します：ID `check.names.no-procedure` のエラーで、文は同じ、位置は WHENEVER のラベルです（プログラムに理解できなかったテキストがあるときは、注記つきの警告）。インタプリタ、Java、ネイティブコードはこの拒否を共有します：三つとも使う lowering で出るからです。テスト：`whenever_of_pro_cobol`、`check_a_whenever_of_pro_cobol_without_its_paragraph`。調査記録：[evidence.md](evidence.md#procobol-areas-tabs-host-whenever)。

### Pro*COBOL の表としての副問合せ

INSERT、UPDATE、DELETE の表は副問合せでもよく（G E-23、E-40、E-64）、その行はビューと同じく基表の行です。

SQL Language Reference 23（CREATE VIEW の「Notes on Updatable Views」と DELETE）によれば、問合せが次のものを持つビューの行は、INSTEAD OF トリガーを通してしか変更できず、副問合せにはそのトリガーがありません：

- 集合演算子、DISTINCT、集計関数や分析関数；
- GROUP BY、ORDER BY、CONNECT BY、START WITH 句；
- 列の並びの中の副問合せ。

またこれらの文の副問合せは ORDER BY をまったく持てません（DELETE）。データベースはそのような文を拒否するので、その答えはエラー（負の SQLCODE）でなければならず、ほかの SQLCODE の答えは記述のエラーです。

- HAVING は、その行がグループなので GROUP BY と同じに扱います。
- 集計関数はそのマニュアルの一覧（「Aggregate Functions」）のもので、分析関数は `OVER` で分かります。
- `FROM` の中の問合せも調べます。

結合、ほかの関数（データベースにはユーザーの集計関数があり得ます）、式の行がどうなるかはデータベースによるので、これらは答えが何が起こるかを示します。それはどの表がキー保存か（CREATE VIEW、DELETE の ORA-01752）、どの関数が集計関数か、式を参照する UPDATE が何をするか（マニュアルは「update base table rows」できないとしか言いません）によります。Oracle Database Administrator's Guide 19c の 24.1.5（「DML Statements and Join Views」）は同じ規則を UPDATE では ORA-01779、INSERT では ORA-01776 として述べ、SQL Language Reference 26（「Using Subqueries」）は副問合せが `INSERT`、`UPDATE`、`DELETE` で表の代わりになれると言います。したがって、二つ以上の表の副問合せは拒否せず、その答えかデータベースが決めます。

`FOR UPDATE` 句や `FOR READ ONLY` 句を持つ副問合せ、または MODEL 句や `WITH READ ONLY` のように中に解析されないものがある副問合せは、その行を変更できるかをマニュアルが述べていません。データベースがなければ、その文は実行時に拒否します。

- `FOR UPDATE` について SQL Language Reference 23（SELECT）は「in general not supported on views」で、オプティマイザがビューをマージする場合は成功し得るとしか言いません。
- 決めるのは [`[database]`](#procobol-のデータベース) のデータベースだけで、答えはその代わりになりません。
- Oracle Database Free 23 は、そこでの `FOR UPDATE` と `FOR READ ONLY` に ORA-00907、`WITH READ ONLY` に ORA-42399、MODEL に ORA-01732 を返しました（apps/cobaltite-cli/tests/oracle/subquery.cbl）。

### Pro*COBOL の文と指令がここで行うこと

これらの文と指令は Pro\*COBOL 10.2 Programmer's Guide（「G」）のとおりに実行します。どれも 10.2 と 10.1 の Guide に照らし、それらが詳しいところでは Pro\*COBOL 1.8 Supplement と Precompilers 1.8 Programmer's Guide にも照らしました（2026-12-16）。どれにもテストがあります。

| 文または指令 | ここで行うこと | ページ | テスト |
| --- | --- | --- | --- |
| `EXEC ORACLE OPTION` | プリコンパイラの動きだけを指定するものは無視し、プログラムの動作を変えるものは、どの部にあってもプログラムを拒否します（[オプション](#procobol-のオプション)） | G 14-5〜14-7 | `oracle_options`、`options_of_pro_cobol_in_strict_mode` |
| 1 行に単独で書いた `EXEC ORACLE DEFINE`、`IFDEF`、`IFNDEF`、`ELSE`、`ENDIF` | 指令です。Pro\*COBOL が自分で定義することのある CMS、MVS、UNIX、VMS は、`--define` で定義しない限りプログラムを拒否します。ほかの記号は定義されていないものとし、注記を出します。この 4 つのほかに Pro\*COBOL がどの記号を定義するかはわかりません | G 2-18 | `conditional_precompilation` |
| `PIC X(n) VARYING` | VARCHAR です。動的な文のテキストとしても同じです | | `varying_of_pro_cobol` |
| 標識変数のない NULL | SQLCODE -1405、SQLSTATE 22002 となり、それ以上の行は入れません。SQLERRMC は[オプション](#procobol-のオプション)のとおりです | G 14-30、7-4、7-7、8-9 | `null_without_indicator`、`defaults_of_pro_cobol` |
| `ROLLBACK TO sp`（SAVEPOINT の有無を問わず）、`ROLLBACK FORCE` | どのカーソルも終了しません | G E-56、E-57 | `defaults_of_pro_cobol`、`rollback_force_of_pro_cobol` |
| `COMMIT`、`ROLLBACK` | CLOSE_ON_COMMIT=NO では、FOR UPDATE のカーソルと、ソースのどこかで CURRENT OF に使われるカーソルだけを終了します。YES では WITH HOLD のないすべてのカーソルを終了します。その後のそのカーソルの FETCH には回答が必要です。11.2 以降は、CWH_SQL99=NO でない限り ROLLBACK が WITH HOLD のカーソルも終了します | G 3-11、3-12、5-11、14-11；11.2、What's New xxvii；26、E.14 | `defaults_of_pro_cobol`、`cursors_after_commit`、`cwh_sql99_rollback_closes_held_cursor` |
| ALTER、ANALYZE、AUDIT、COMMENT、CREATE、DROP、GRANT、NOAUDIT、RENAME、REVOKE、TRUNCATE | 失敗したときも含め、COMMIT と同じようにカーソルを終了します。Table 2-1 はデータ定義文の完全な一覧ではなく、ALTER SESSION を区別していません | G 3-11、E-57、Table 2-1、SQL Language Reference 23 第 10 章 | `defaults_of_pro_cobol` |
| 開いているカーソルの `OPEN` | 開き直します。MODE=ANSI では除きます | G 14-22、5-11 | `defaults_of_pro_cobol` |
| 行の終わり | `--sql oracle` では SQLCODE +1403、または END_OF_FETCH のとおり。記述に `not-found` があればそれに従います | G 14-14 | `defaults_of_pro_cobol` |
| `SQLERRD(3)` | SELECT INTO の後は 1 か 0、FETCH の後は累計です | G 8-6 | `defaults_of_pro_cobol` |
| `MINUS`、`START WITH`、`CONNECT BY`、1 つ以上の表の `LOCK TABLE` | 解析して実行します | G E-60、3-17 | `start_with`、`sql_of_oracle`、`oracle_sql_of_pro_cobol` |
| `EXECUTE IMMEDIATE` | テキストは引用符なしでも、コロンのないホスト変数でもかまいません | G E-32、10-17 | `execute_immediate_of_pro_cobol` |
| `WHENEVER ... DO PERFORM`、`DO CALL ... USING`、`STOP`、`NOTFOUND` | Guide のとおりです（[WHENEVER](#procobol-の-whenever)） | G E-68、8-11〜8-13 | `whenever_of_pro_cobol` |
| INSERT、UPDATE、DELETE の `RETURNING ... INTO` | `SELECT ... INTO` と同じように 1 行を返し、行がなければ NOT FOUND です | G 5-7、E-23、E-40、E-64、8-15 | `returning_of_pro_cobol` |
| `FOR :n OPEN` | `USING` の表の要素をいくつ処理するかを指定します（[SQL](#sql)） | G 7-12、E-51、9-21 | `for_of_open`、`open_with_scalars_of_pro_cobol` |
| `CALL ... INTO` | 関数が返す値を標識変数とともに受け取ります | G E-9、6-16 | `call_into_of_pro_cobol` |
| `COMMIT ... COMMENT`、`COMMIT ... FORCE` | COMMENT は `COMMIT` と同じように現在のトランザクションを終了し、FORCE は未確定のトランザクションだけをコミットして現在のものを残します（[COMMIT](#procobol-の-commit)） | G E-11、3-17 | `commit_of_pro_cobol` |
| INSERT、UPDATE、DELETE の表の `PARTITION (p)` | 表のそのパーティションの行を変更します | G E-23、E-40、E-64 | `partition_of_pro_cobol` |
| INSERT、UPDATE、DELETE の表としての副問合せ | ビューと同じようにその基表の行を変更します（[副問合せ](#procobol-の表としての副問合せ)） | G E-23、E-40、E-64 | `subquery_as_the_table` |
| 表やプロシージャの後のデータベースリンク | 名前と区別します（[動的 SQL を見つける](#動的-sql-を見つける)） | | `database_links` |

### 拒否する Pro*COBOL の文

次のものは、マニュアルが何をするかを述べていないので、理由を示して拒否します。「G」は Pro\*COBOL 10.2 Programmer's Guide です。

- 名前を引用符で囲まない `WHENEVER ... DO CALL`。マニュアルは名前が「may have to be in double quotes」（G 8-13）と言うだけで、その例は引用符付きです。8.1.5 から 26 の Programmer's Guide も同じ文と例で（8.0.5 には DO CALL がありません）、11.1 と 26 の日本語版も同じ（「二重引用符で囲むことが必要な場合があります」）です。12.1 から 23 の Release Notes、Getting Started ガイド、Pro\*COBOL 1.8 Supplement には記載がなく、Precompilers 1.8 Programmer's Guide の DO CALL は FORTRAN のものです。2026-12-21 に docs.oracle.com でも調べました：26ai、21c、19c、12c、11.2、9.2 の Pro\*COBOL Programmer's Guide は同じ文です（Error Handling and Diagnostics。26ai の Embedded SQL Statements and Precompiler Directives：「The subprogram to be executed. It may have to be inside quotes」）。21c の Pro\*FORTRAN Supplement には `EXEC SQL WHENEVER <condition> DO CALL <subroutine_name>` があり、名前は FORTRAN の副プログラムです。Pro\*C/C++ には DO CALL がありません。COBOL で引用符のない名前が何かを述べたものはありません。
- `RETURNING ... INTO` のホスト変数の表。マニュアルはその使い方を述べておらず（G 5-7、E-23、E-40、E-64）、8.1.5 から 26 の版（8.0.5 には RETURNING がありません）も、FOR 句とホスト表の章（G 7-12、26 の日本語版も）も、EXECUTE の `INTO DESCRIPTOR` が RETURNING を実装する ANSI 動的 SQL の表（26 の「Using Tables for Bulk Operations」）も同じです。19、23、26 の SQL Language Reference は、複数行では値が「bind arrays」に入るとしか言いません。2026-12-21 に docs.oracle.com でも調べました：26ai の Pro\*COBOL Programmer's Guide は DML Returning Clause（Embedded SQL）で同じ言葉で、Host Tables の章はホスト表を「input variables in the INSERT, UPDATE, and DELETE statements and as output variables in the INTO clause of SELECT and FETCH statements」とだけ挙げ、「in the VALUES, SET, INTO, or WHERE clause」でスカラーと混ぜないと言い、RETURNING には触れません。26ai の Pro\*C/C++ Programmer's Guide は Host Arrays について同じことを言い、DML Returning Clause については「Support for DML statements with a DML returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL」と言います。26ai の SQL Language Reference は INSERT、UPDATE、DELETE についても「in bind arrays」のままです。DML RETURNING の配列インタフェースは OCI のもので（Oracle Call Interface Programmer's Guide、「Array Interface for DML RETURNING Statements in OCI」）、Pro\*COBOL のものではありません。`RETURNING ... INTO` でホスト表をどう使うかを述べたものはありません。
- `q'...'` や `nq'...'`（独自の引用符を持つ Oracle のリテラル）を含む文。`--strict` の有無にかかわらず拒否します。Pro\*COBOL のどのガイドも、プリコンパイラがこれをどう読むかを述べていません。COBOL の字句はこのリテラルをその中の引用符ごとに切るので、その後ろ `END-EXEC` までの内容は当てになりません。PL/SQL には 10.1 からあります（PL/SQL User's Guide and Reference 10.1 の 2-6）。探して見つからなかった範囲：
  - Pro\*COBOL 1.8 と 8.0.5 から 26 までの Programmer's Guide（PDF と HTML、英語と日本語）、その Release Notes と Getting Started。
  - Pro\*C/C++ Programmer's Guide 19。
  - 探した語は `q'[`、`q'{`、`q'(`、`q'<`、`q'!`、`nq'`、"quoting mechanism"、"alternative quoting"。

  見るのは、アポストロフィの文字列の直前の Q か NQ だけです。ほかの方言やほかのプリコンパイラの字句は変わりません（インタプリタのテスト `q_quotes_of_pro_cobol`）。

### Pro*COBOL の REQUEST BEGIN、REQUEST END と BOOLEAN

23.6 の `REQUEST BEGIN` と `REQUEST END` は、`AT` があってもなくても、ほかの文と同じく入力の記述が答えます（26 のガイド 5.10）。`REQUEST END` はコミットされていないトランザクションをロールバックし、`REQUEST BEGIN` は計画メンテナンスの通知を受けたか接続が応答しないとき、接続を新しいものに置き換えます。それが起きたかはデータベースだけが知っています。そのため `REQUEST END` の後は `ROLLBACK` が閉じうるカーソルが、`REQUEST BEGIN` の後はすべてのカーソルが閉じているかもしれず、その `FETCH` には専用の答えが要ります。表の LOB のロケーターも、それを指すとはもう言えません。LOB が開いているときは止まります。`ROLLBACK` はそれを破棄するからです（13-9）。ORACA はそれらのテキストを保存しません。

23 の BOOLEAN 列は、答えでは `true` か `false` と書きます。`PIC 9` は 1 か 0 を、`PIC X` は「a true or false value」を得ます（23 のガイド 5.4。表 4-3 は `PIC 9(1)` と `PIC X(5)` を挙げる）。これは BOOLEAN から CHAR(n) への CAST と同じく、`TRUE` か `FALSE` の後に空白を補ったものです。`PIC X` が短すぎると止まります。そのとき CAST はエラーだからです（SQL Language Reference 23、Boolean Data Type）。`VAR` のほかの外部データ型には拒否します。記述子も同じで、ガイドは C の記述子の BOOLEAN しか述べていません（9.18）。`EXEC SQL VAR ... IS BOOLEAN` のホスト変数は、"TRUE"、"true"、0 以外の整数を TRUE、"FALSE"、"false"、0 を FALSE として渡し、ほかの値では止まります（4.1.2.24）。表 4-2 は BOOLEAN に長さもコードも与えていないので、`BOOLEAN(n)` と方法 4 の BOOLEAN は拒否します。答えの `with` の `true` と `false` は、データベースが受け取るとおりにテキストと照合します。SQL Language Reference 23 の表 2-6 のリテラル（`true`、`yes`、`on`、`1`、`t`、`y` とその反対）を大文字小文字を問わず、そして数値です。

### Pro*COBOL の SQL における SQL99

Pro\*COBOL のあるバージョンの SQL は、同じリリースの SQL Reference の SQL です。SQL Language Reference 11.1 の付録「Oracle and Standard SQL」（表 B-1 から B-6：Core SQL:2003 と SQL/Foundation:2003 のオプション機能）のうち、構文が `SELECT`、`INSERT`、`UPDATE`、`DELETE`、`MERGE` かカーソルの問合せにある 41 の機能を、SQL Reference 8.0 から 26（`reference/oracle`）で調べました。`--strict` と `--sql oracle:V` では、ある形を最初に持つリリースより前の V でその形を報告します。11.1 からは、それが SQL99 で加わったものなら、COMMON_PARSER=YES がないときにも報告します（11.1 のガイドの「SQL99 Syntax Support」、2-8 と 14-13）。SQL99 で加わったものとは、SQL Reference 9.0.1 の表 B-1 か B-2（Core SQL:1999、B-3 から B-7）にあり、SQL Reference 8.0 と 8.1.5 が SQL92 について述べるもの（Entry SQL と、8.1.5 の表 B-1、B-2）になく、関数の呼出しではない独自の構文を持つものです。テストはパーサーの `forms_of_sql99_of_pro_cobol` で、各形のページは `crates/cobaltite-grammars/src/pro_cobol/forms.rs` にあります。

| 機能 | 形 | 最初のリリース | SQL99 で追加 |
| --- | --- | --- | --- |
| E021-09 | `TRIM` | 8.1.5 | いいえ：SQL92 Transitional 7 |
| E071-03、F302 | `EXCEPT`、`INTERSECT ALL`、`MINUS ALL` | 20 | いいえ |
| F051 | `DATE` と `TIMESTAMP` のリテラル、`CURRENT_DATE`、`CURRENT_TIMESTAMP`、`LOCALTIMESTAMP` | 9.0 | はい |
| F052 | 期間のリテラル | 8.1.6 | いいえ：Core SQL:1999 ではない |
| F201 | 組込み型への `CAST`（8.0 はコレクション型へのみ、3-84） | 8.1.5 | はい |
| F221 | `INSERT` と `UPDATE` の値としての `DEFAULT` | 9.0 | はい |
| F261 | 検索 `CASE` 8.1.6、単純 `CASE` 9.0、`NULLIF` と `COALESCE` 9.0 | 8.1.6、9.0 | はい。`NULLIF` と `COALESCE` は関数の呼出しなのでいいえ |
| F312 | `MERGE`。`WHEN MATCHED` と `WHEN NOT MATCHED` の一方だけ、または `DELETE` 付きは 10.1 | 9.0、10.1 | いいえ |
| F411 | `AT TIME ZONE`、`AT LOCAL` | 9.0 | いいえ |
| F421 | `N'text'` | 8.0.5 | いいえ：SQL92 Intermediate 42 |
| F471 | `VALUES` の中のスカラー副問合せ 8.1.7、式として 9.0 | 8.1.7、9.0 | はい |
| F571 | `IS TRUE`、`IS FALSE` | 23 | いいえ |
| S111 | `ONLY` | 9.0 | いいえ |
| S151 | `IS OF` | 9.0 | いいえ |
| S161 | `TREAT` | 9.0 | いいえ |
| T121、T122 | `WITH` | 9.0 | いいえ |
| T431、T432 | `ROLLUP` と `CUBE` 8.1.5、`GROUPING SETS` 9.0 | 8.1.5、9.0 | はい |
| T611 | `OVER` | 8.1.6 | はい |
| T612 | `WITHIN GROUP` 9.0、`WIDTH_BUCKET` 9.0（9.0.1 の表 B-2 の T612.b） | 9.0 | `WITHIN GROUP` ははい。`WIDTH_BUCKET` は関数なのでいいえ |

どのリリースにもないので、すべてのバージョンで報告するもの：E021-06、`SUBSTRING (... FROM ...)`（`SUBSTR` のみ）と E021-11、`POSITION (... IN ...)`（`INSTR` のみ）：11.1 の表 B-2、B-5、9.0.1 から 26 も同じ。E051-08、`FROM` の中と `UPDATE`、`DELETE`、`MERGE` の表の後の、表の別名の前の `AS`（表 B-6 の F312 と F591 の例外でもある）：8.0 から 26 の `table_reference` には `t_alias` の前の `AS` がない。

E121-17、`DECLARE CURSOR` の `WITH HOLD` はプリコンパイラのもので、`FOR` の前にあり、COMMON_PARSER が扱うカーソルの本体ではありません。文と同じく 8.0.5 より前で報告します（「Starting with Pro\*COBOL 8.0」、8.0.5 のガイド 8-5。Precompilers 1.8 には `HOLD` がない。テスト `versions_of_pro_cobol`）。

結合、つまり F041、F401、F402（`USING`）と F403（10.1 のパーティション化された外部結合、結合の中の `PARTITION BY`：その SQL Reference の「What's New」xxxvi ページと 19-4）は SQL99 の結合として報告します（compatibility.md の注 ¹⁵）：10.1 より後の 11.1 より前で、11.1 からは COMMON_PARSER=YES がなければ報告します。

Oracle8 SQL Reference 8.0 がすでに持っているか、独自の構文を持たないので報告しないもの：

- T641、`UPDATE` の `SET (column, ...) = (subquery)`（構文図、4-543）。
- F591、`FROM` の中の副問合せ（4-532）。
- F281、パターンが値である `LIKE` と `ESCAPE`（3-8）。
- T631、要素が一つの `IN` のリスト：`expr_list`（3-91）。
- T441 と T621：`ABS`、`CEIL`、`EXP`、`FLOOR`、`LN`、`MOD`、`POWER`、`SQRT`（3-18 から 3-24）。SQL:2003 の T621 の `WIDTH_BUCKET` は 9.0.1 では T612.b で、上の表にある。
- F831、`ORDER BY` 付きの `FOR UPDATE`：「FOR UPDATE Clause」（4-503）は一緒に「cannot be used with」ものを挙げ、そこに `ORDER BY` はない。記述がないだけなので報告しない。
- F441、F442、F801、式の集合関数、`DISTINCT` 付きと外部参照付きのもの。F481、`IS NULL`（8.1.5 の表 B-1 の SQL92 Intermediate 48）。F561、完全な値式。F555、秒の小数部は 9.0 の日時の型とリテラルにだけあり、F051 と `DECLARE TABLE` で報告する。どれも独自の構文を持たない。
- E021-04 と E021-05、`CHARACTER_LENGTH` と `OCTET_LENGTH`。Oracle では `LENGTH` と `LENGTHB` がそれにあたる（9.0.1 と 11.1 の表 B-2）。関数の呼出しで、利用者の関数であることもある。

### Pro*COBOL における Oracle 独自の SQL

同じ文の中の Oracle 独自の SQL の形も同じように報告します。その形を最初に持つリリースより前で、その SQL Reference の「What's New」（11.2 まで）か「Changes in This Release」（12.1 から）と文の構文図によります（テスト `oracle_sql_of_pro_cobol` と `versions_of_pro_cobol`。ページは `crates/cobaltite-grammars/src/pro_cobol/forms.rs` と `pro_cobol.rs` にあります）。SQL Reference 8.0 から 26（`reference/oracle`）を語ごとに比べました：

| 形 | 最初のリリース |
| --- | --- |
| `SAMPLE` | 8.1.5（`sample_clause`、7-542。8.0 の `SAMPLE` は `ANALYZE` のもの） |
| `ORDER SIBLINGS BY`、`INSERT ALL` と `INSERT FIRST` | 9.0（17-10、16-56） |
| `AS OF SCN`、`AS OF TIMESTAMP` | 9.2（18-4、18-6） |
| `VERSIONS BETWEEN`、`MODEL`、`CONNECT BY NOCYCLE`、`CONNECT_BY_ROOT` | 10.1（19-6、19-10、9-3、4-6） |
| `LOG ERRORS` | 10.2（17-44） |
| `PIVOT`、`UNPIVOT`、`SKIP LOCKED` | 11.1（19-7、19-13） |
| 再帰的な `WITH`：問合せの名前の後の列のリスト | 11.2（19-5） |
| `WITH FUNCTION` と `PROCEDURE`、`LATERAL`、`CROSS APPLY`、`OUTER APPLY`、問合せの中の `OFFSET` と `FETCH FIRST` か `NEXT`、`MATCH_RECOGNIZE`、`IS JSON`、`JSON_TABLE` | 12.1（19-17、19-22、19-32、19-41、19-44、6-21、7-154） |
| `WINDOW` | 20（xxxii ページ） |
| `GRAPH_TABLE`、`FROM` のない `SELECT`、`UPDATE` と `DELETE` の `FROM` か `USING`、`RETURNING` の中の `OLD` と `NEW`、`GROUP BY ALL` | 23 |
| `QUALIFY` | 26 |
| `ORDER BY` の `NULLS FIRST`、`NULLS LAST` | 8.1.6（`order_by_clause`、Oracle8i SQL Reference 8.1.6 の 7-580） |
| `FOR UPDATE` の `WAIT n` | 9.0（`for_update_clause`、Oracle9i SQL Reference 9.0.1 の 17-11） |
| `CREATE MATERIALIZED VIEW` | 8.1.5（`CREATE MATERIALIZED VIEW / SNAPSHOT`、Oracle8i SQL Reference 8.1.5 の 7-300） |
| `GLOBAL TEMPORARY TABLE` とその `ON COMMIT` | 8.1.5（`CREATE TABLE`、Oracle8i SQL Reference 8.1.5 の 7-359） |
| 仮想列 `GENERATED ALWAYS AS (...)` | 11.1（`virtual_column_definition::=`、SQL Language Reference 11.1 の 12-9） |
| `GENERATED ... AS IDENTITY` | 12.1（`identity_clause::=`、SQL Language Reference 12.1 の 12-13） |
| `PARTITION BY HASH`、`PARTITION BY LIST` | 8.1.5（`hash_partitioning::=`、Oracle8i SQL Reference 8.1.5 の 7-365）、9.0（`list_partitioning::=`、Oracle9i SQL Reference 9.0.1 の 14-15） |
| 式の索引（関数索引） | 8.1.5（`CREATE INDEX`、Oracle8i SQL Reference 8.1.5 の 7-273） |
| 条件としての `REGEXP_LIKE` | 10.1（xxxix ページ、6-27） |
| `LISTAGG ... WITHIN GROUP` | 11.2（5-136） |
| `FROM` の中の `CONTAINERS`、条件としての `JSON_EXISTS` と `JSON_TEXTCONTAINS`、独自の句を持つ `JSON_VALUE` と `JSON_QUERY` | 12.1（19-6、19-9、6-24、6-27、7-162、7-147） |
| 分析ビューの `HIERARCHIES`、`LISTAGG` の `ON OVERFLOW`、独自の句を持つ `JSON_ARRAY`、`JSON_ARRAYAGG`、`JSON_OBJECT`、`JSON_OBJECTAGG` | 12.2（19-43、7-191、7-153 から 7-159） |
| `FROM` の中の `SHARDS`、`FROM` の中の `ANALYTIC VIEW`、`OVER (HIERARCHY ...)`、条件としての `JSON_EQUAL` | 18（xxxii ページ、19-47、19-41、19-43、5-4、6-26） |
| 独自の句を持つ `JSON_MERGEPATCH`、`JSON_SERIALIZE`、`JSON_TRANSFORM` | 19（第 7 章 151、165、177 ページ、E96310-34） |
| 独自の句を持つ `JSON_SCALAR` | 20（7-176） |
| 条件としての `TRUE`、`FALSE`、名前、ホスト変数（`BOOLEAN`）、`USING` を持つ `VECTOR_EMBEDDING`、`<->`、`<=>`、`<#>` | 23（ii ページ、第 2 章 34 ページ、第 7 章 490 ページ、第 4 章 2 ページ） |
| ビューの `WITH READ ONLY`、`WITH CHECK OPTION` | 8.0.5（CREATE VIEW、Oracle8 SQL Reference 8.0.5 の 4-364） |
| `DELETE`、`INSERT`、`UPDATE` の副問合せの `WITH READ ONLY`、`WITH CHECK OPTION` | 8.1.5（DELETE、`dml_table_expression_clause::=`、Oracle8i SQL Reference 8.1.5 の 7-438） |
| `CREATE TABLE` の `ORGANIZATION HEAP` と `INDEX` | 8.0.5（CREATE TABLE、Oracle8 SQL Reference 8.0.5 の 4-308） |
| `KEEP`、`NOKEEP`、`SESSION`、`GLOBAL` のいずれかを付けた `CREATE SEQUENCE`、`SHARING`、`SCALE`、`EXTEND`、`NOEXTEND`、`NOSCALE` のいずれか、`SHARD`、`NOSHARD`、`IF NOT EXISTS` のいずれか | 12.1（`create_sequence::=`、SQL Language Reference 12.1 の 15-97）、12.2、18（15-3）、19（3 ページ） |

`ROLLBACK ... FORCE` と `ALTER SESSION SET` は 8.0 より前のものです：Precompilers 1.8 ガイドにあり（付録 F "ROLLBACK (Executable Embedded SQL)"、第 3 章 ALTER SESSION SET）、Oracle8 SQL Reference 8.0.5 にもあります。上のオプションを付けない `CREATE SEQUENCE` も同様です（4-281）。これらと上表の `WITH READ ONLY`、`ORGANIZATION`、`CREATE SEQUENCE` の行はテスト `versions_of_pro_cobol` のものです。

最後の数行はテスト `versions_of_pro_cobol` が確かめます。SQL Language Reference 23ai の構文図の名前に対応する一般的な SQL（`SELECT`、DML、DDL がすべて理解しなければならないもの）は `common_sql_of_oracle_is_understood`（crates/cobaltite-parser/tests/sql_syntax.rs）がテストします。

この表の SQL/JSON 関数には文法の規則があります。その句（それぞれのリリースによる）と、PL/SQL が式の中で禁じるものは [compatibility-notes.md](compatibility-notes.md#the-other-sqljson-functions) にあります。

プリコンパイラの `FETCH`（`FETCH NEXT C`、`FETCH NEXT ROWSET FROM C FOR n ROWS`）は行制限句ではなく、分析ビューの `QUALIFY(...)`（12.2）は 26 の `QUALIFY` ではありません。文法は表の後のフラッシュバック句（`AS OF`、`VERSIONS BETWEEN`）と結合のパーティションを受け付けるので、どちらも別名とはしません。`CONNECT BY` の `PRIOR`、`INSERT ALL` と `GROUP BY ALL` の `ALL`、`UPDATE` と `DELETE` の結合の `FROM` か `USING` は名前ではないので、PL/SQL の予約語として報告しません。

ここで検査しないとしていた残りは、2026-12-19 に各リリースの SQL Reference で判定しました（テスト `oracle_sql_of_pro_cobol`）。

報告するもの（この構文を持つ名前はないため）：

- 独自の句を持つ関数の呼出し：括弧の中で値の直後に来る語、または文字列の直前に来る語。たとえば `JSON_VALUE(D, '$.a' RETURNING NUMBER)`。利用者の関数は `name ( [DISTINCT | ALL] expr, ... )` で、これを持てません（user_defined_function::=、SQL Reference 9.2 の 6-222）。
- 条件としての `REGEXP_LIKE`、`JSON_EXISTS`、`JSON_TEXTCONTAINS`、`JSON_EQUAL` の呼出し。23 より前は利用者の関数は条件になれません："Oracle SQL does not support calling of functions with boolean parameters or returns"（9.2 の 6-222）。
- 単独で条件になる `TRUE`、`FALSE`、名前、ホスト変数。たとえば `WHERE TRUE` や `CASE WHEN :X THEN`。23 より前は値は条件になれません。
- `FROM` の表としての `CONTAINERS(...)` と `SHARDS(...)`、`HIERARCHIES (...)`、`ANALYTIC VIEW (...)`、`OVER (HIERARCHY ...)`。それぞれのリリースより前の表参照とウィンドウにはこの形がありません。

報告しないもの（名前でありうるため。プリコンパイラは受け付け、データベースが判断します）：

- 括弧の中が式だけの呼出し。たとえば `REGEXP_SUBSTR(A, 'x')`、`JSON_VALUE(D, '$.a')`、`VECTOR_DISTANCE(A, B, COSINE)`。利用者の関数も同じ構文で、"anywhere SQL functions can appear"（9.2 の 6-222）。
- `CONNECT_BY_ISCYCLE` と `CONNECT_BY_ISLEAF`（10.1）、値としての `TRUE` と `FALSE`（23）。それより前のリリースの予約語にはどれもないので（9.2 の付録 C、C-1 から C-4）、列や引数のない関数でありえます（Name Precedence、9.2 の 6-224）。
- 23 からは、条件としての任意の関数の呼出し。関数が `BOOLEAN` を返せるためです。

SQL Language Reference 26 の第 7 章で独自の句を持つほかの関数も、同じように報告します。その句とともに初めて SQL Reference に載ったリリースによります（2026-12-19。同じテスト、ページは `forms.rs`）。式だけの呼出しは、上と同じく報告しません。

| 関数または句 | 最初のリリース |
| --- | --- |
| `TRANSLATE ... USING`、`CHR ... USING NCHAR_CS` | 8.0.5（Oracle8 SQL Reference 8.0 の 3-48、3-25） |
| `EXTRACT (datetime)`、たとえば `EXTRACT(YEAR FROM D)`。`KEEP (DENSE_RANK FIRST ...)` | 9.0（6-57。6-59） |
| `XMLAGG`、`XMLCOLATTVAL`、`XMLELEMENT` とその `XMLATTRIBUTES`、`XMLFOREST` | 9.2（6-210 から 6-217） |
| `FIRST_VALUE` と `LAST_VALUE` の括弧の中の `IGNORE NULLS` | 10.1（7-79） |
| `USING` を持つ `PREDICTION`、`PREDICTION_COST`、`PREDICTION_DETAILS`、`PREDICTION_PROBABILITY`、`PREDICTION_SET`、`CLUSTER_ID`、`CLUSTER_PROBABILITY`、`CLUSTER_SET`、`FEATURE_ID`、`FEATURE_SET`、`FEATURE_VALUE`。`XMLPARSE`、`XMLPI`、`XMLQUERY`、`XMLROOT`、`XMLSERIALIZE`、`XMLTABLE` | 10.2（5-29 から 5-126。5-227 から 5-232） |
| `COLLECT ... ORDER BY`、`PREDICTION_BOUNDS`、`XMLCAST`。条件としての `XMLEXISTS` | 11.1（5-49、5-179、5-334。5-344） |
| `RESPECT NULLS`、引数の後または `LAG` と `LEAD` の中の `IGNORE NULLS`。`NTH_VALUE` の `FROM FIRST` または `LAST` | 11.2（5-103、5-124、5-167） |
| `CLUSTER_DETAILS`、`CLUSTER_DISTANCE`、`FEATURE_DETAILS`。`OVER` を持つデータ マイニング関数 | 12.1（7-44、7-48、7-111。p. xxxiii） |
| `DEFAULT ... ON CONVERSION ERROR` と `CAST` の書式。`VALIDATE_CONVERSION`、`APPROX_MEDIAN`、`APPROX_PERCENTILE`（`DETERMINISTIC`）、`FEATURE_COMPARE` | 12.2（p. xxxvi、7-51。7-395、7-30、7-33、7-119） |
| `PARTITION BY` と `ORDER BY` を持つ `APPROX_RANK` | 18（7-40） |
| `FROM_VECTOR`、`VECTOR_SERIALIZE`（`RETURNING`）、`VECTOR_CHUNKS`、`TIME_BUCKET`（`ON OVERFLOW`） | 23（第 7 章の 168、493、477、412 ページ） |
| `PASSING` を持つ `GRAPHQL` | 26（第 7 章の 194 ページ） |

この章のほかの関数は、括弧の中が式か文字列だけです。たとえば `DATEADD (DAY, 1, D)` と `CALENDAR_YEAR (D)`（26）。これらの句の語のうち文法が名前とするもの、つまり `EXTRACT` のフィールド、呼出しの中の `ORDER BY` の後の `ASC` と `DESC`、データ マイニング関数の `INTO` は、PL/SQL の予約語として報告しません。

SQL マクロ（19）は `SQL_MACRO` で宣言します。この句は "can appear in the following SQL statement: CREATE FUNCTION Statement" です（"SQL_MACRO Clause"、PL/SQL Language Reference 19 の第 13 章 154 ページ、E96448-09）。プログラムは `CREATE FUNCTION` を埋め込めるので（"Creating Stored Subprograms"、Programmer's Guide 19 の 6-16。8.0.5 から 26 も同じ）、そこでは次のようにします。

- `SQL_MACRO` は 19 より前に報告します。
- `SQL_MACRO (SCALAR)` と `SQL_MACRO (TABLE)` は、`TYPE =>` の有無にかかわらず 21 より前に報告します（PL/SQL Language Reference 21c の 14-166）。
- マクロの呼出しは報告しません。ほかの関数の呼出しと同じだからです。`FROM` の中で（表マクロ）、または 21 からはほかの関数が書ける所で（スカラー マクロ）。

Pro*COBOL は `CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE] PACKAGE [BODY]` を埋め込みます（Pro\*COBOL Programmer's Guide 23、"Creating Stored Subprograms"、6-16、CALL Example、6-18、SQLWARN5、8-10；PL/SQL Language Reference 23、"CREATE PACKAGE Statement"、15-35 から 15-39、"CREATE PACKAGE BODY Statement"、15-39 から 15-41）。文法はパッケージを PL/SQL の規則で読みます。そのため `:=` は代入でホスト変数ではなく、ホスト変数は PL/SQL のブロックと同じく名前でバインドします。データベースは最後の `END` の後にセミコロンの付いたテキストを受け取ります。ブロックと同じく、文法はそのセミコロンを文の外に残します。テスト：`create_package_and_body_of_pro_cobol`（パーサ）、`create_package_body_of_pro_cobol`（インタプリタと Java）、tests/oracle/packagebody。

次も決定により報告しません：

- 別名か位置による `GROUP BY`（23）。構文（名前か定数）は前のリリースと同じです。23 より前はデータベースが名前を判断し、定数を値とします。23 からは、位置はパラメータ `group_by_position_enabled` が true のときだけ数えられ、デフォルトは false です（SQL Language Reference 23ai の "Changes in This Release" p. ii と、第 19 章 SELECT の "Restrictions on the GROUP BY Clause"）。

### 一つのソースのプログラム

カーソルと準備された文は、同じソースファイル中のすべてのプログラムで使え、カーソルの宣言はその中で 1 回しかできません。3 つのプリコンパイラの文書がいずれもそう述べています。`DECLARE` を持つプログラムとは別のプログラムでの `OPEN` は、問い合わせがホスト変数を持つ場合、拒否します。そこでどのホスト変数を指すのかが述べられていないからです。ただし `OPEN` が `USING` を持つ場合は除きます。そのホスト変数は、Db2 の SQL Reference の `DECLARE CURSOR` と同じく、問い合わせのホスト変数の値を一対一で与えます。エントリでは、ホスト変数は引き続き問い合わせ中の名前で書きます。

### COMMIT の後と SQLCA

`COMMIT` の後の `WITH HOLD` のないカーソル、および `ROLLBACK` の後のすべてのカーソルは、データベースによって閉じられることも閉じられないこともあります。そのため、その時点の `FETCH` には専用のエントリが必要です。同じ理由で、開いているカーソルを開くとエラーになります。

`SQLCA` の登録集は、`--preprocess` で見つからなければならず、組み込みのものには `--sql` が必要です。`--sql hirdb` では、HiRDB のプリプロセッサが追加するので、登録集なしで存在し、すべてのプログラムで同じものです。アドレスが 64 ビットの方言では拒否します。そこでは数値がオペレーティングシステムに依存するからです。

### Pro*COBOL の SQLCA と回答

MODE=ORACLE と ANSI13 では、状態は SQLCA にあり、SQLCA は SQL 文の有効範囲になければなりません（G 2-7、2-20。8.0.5 から 26 までの各版の Programmer's Guide で同じ）。自分の `SQLCODE` だけで SQLCA のないプログラムは拒否されます。別のことをほのめかすのは 8-9 だけ（「if you have explicitly declared SQLCODE and not included SQLCA」）で、それは SQLGLM の話です。

- NESTED=YES（既定）では、`EXEC SQL INCLUDE` による SQLCA、ORACA、SQLDA は GLOBAL なので、自分のものを持たない入れ子のプログラムにもあります（2-17、14-23）。
- プログラムが自分で宣言したものは書かれたとおりで、NESTED=NO ではどれも GLOBAL ではありません。
- `EXEC SQL INCLUDE SQLCA.ANX` は EXTERNAL の SQLCA を与えます（2-20）。この名前のファイルは `SQLCA.cpy` より先に見つかります。

#### ORACA

ORACA=YES では、各文の後に ORACA が埋められます（8-17 から 8-21）。このとき ORACA は文の有効範囲に `EXEC SQL INCLUDE ORACA` によってなければならず（14-24）、なければプログラムは拒否されます。ORACA=YES と NO は下のほかのオプションと同じように指定でき、ソースの `EXEC ORACLE OPTION` にも書けます。その場合はそこからファイルの終わりまで有効です（14-6）。

- ORASTXTF は文のテキストをいつ保存するかを決めます：0 は保存しない、1 は SQLERROR のとき、2 は SQLERROR か SQLWARNING のとき、3 は常に（8-19）。マニュアルに説明のないほかの値ではプログラムは止まります。
- ORASTXTC には `CALL "SQLGLS"` が返すバイトが最大 70 入り、ORASTXTL はテキスト全体のバイト数です（19, 8.4.5.8, 8-22：「At most, the first 70 characters of text are saved」、入る先は Figure 8-3 の PIC X(70)）。
  - したがって、エンコーディングで二つのコードを持つ文字はソースのコードを保ち、テキストは文字の前で切られます。インタープリタ、コンパイル済みプログラム、Java で同じです（T0315）。
  - そのバイトが分からないとき、または NLS_LANG の文字セットにない文字があるときは、SQLGLS のように拒否せず、フィールドが不明になります：文は実行され、それを読むプログラムが止まります。そのような文字が 70 バイトより後にあるときは ORASTXTL だけが不明です。それらを含む ORASTXT と ORACA 全体も不明です（テスト `oraca_groups_with_orastxtc_not_known_8_22`）。Java もそこで止まりますが、グループではなくフィールドの名前を示します（Java は未対応）。
  - テスト：`orastxtc_holds_the_bytes_which_sqlgls_gives_8_22` と `statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22`（cobaltite-interp tests/sql/cases.rs、Java でも実行）、tests/compile/sql-oracle-orastxtc-sjis.cbl（cobaltite-cli、コンパイルしても `run` と同じ）、`oraca_text_not_known_stops_a_compiled_program_8_22`（cobaltite-cli tests/compile.rs：コンパイル済みプログラムはその文で止まります）。
- CONNECT、FETCH、COMMIT、ROLLBACK は Pro\*COBOL が解析するので、テキストは保存されません（8-20）。EXECUTE IMMEDIATE、PREPARE、EXECUTE、OPEN と、そのほか Oracle に送られる文は保存します。方法 2 と 3 のサンプルは、EXECUTE や OPEN が失敗した後に準備した文のテキストを表示します（9-11 から 9-17）。CLOSE、DESCRIBE などについては Oracle が解析するかどうかをマニュアルが述べていないので、その後のテキストのフィールドは不明になります。
- ORASFNMC はソースファイルの名前（フォルダーなし）で最大 70 バイト、ORASFNML は格納したバイト数です（19, 8.4.5.9, 8-23：「At most, the first 70 characters are stored」）。ORASLNR は `EXEC SQL` が始まる行です（マニュアルでは「at (or near)」、8-20）。
  - バイトは名前のソースのエンコーディングでのバイトで、リテラルと同じく、文字の前で切ります。SQLLIB が ORACA を埋めるときに名前を持つのは Pro\*COBOL が生成したプログラムだけなので、NLS_LANG は関係しません。どのバイトかはガイドに書かれていません。インタプリタ、コンパイルしたプログラム、Java は同じです（T0319）。
  - 70 バイトに入る文字がそのエンコーディングにコードを持たないか、複数持つ（≒、Shift_JIS の X'81E0' と X'8790'）場合、両フィールドは不明です。文は実行され、それを読むプログラムは止まります。Java は、UTF-8、Shift_JIS、EUC-JP、ISO-8859-1、US-ASCII 以外のエンコーディングで ASCII 以外の名前を拒否します。
  - テスト：`orasfnmc_holds_the_bytes_of_the_name_of_the_file_8_23`（cobaltite-interp tests/sql/cases.rs、Java でも実行）、`orasfnmc_in_the_encoding_of_the_source_compiled_8_23`（cobaltite-cli tests/compile.rs、Shift_JIS の 顧客更新.cbl、コンパイルしても `run` と同じ）。
- カーソル・キャッシュの統計（ORAHOC、ORAMOC、ORACOC、ORANOR、ORANPR、ORANEX）は SQLLIB がデータベースとしたことの結果で、ここにはデータベースがありません。それを設定する COMMIT や ROLLBACK の後（8-20）、これらは不明になります。
- ORACCHF、ORADBGF、ORAHCHF は SQLLIB に自己検査をさせるだけなので、ここでは何もしません。
- ORACAID と ORACABC はプログラムの値のままです。SQLLIB がいつ設定するかをマニュアルが述べていないためです。

コンパイルしたプログラムではバイトを不明と印せないので、そこでこれらのフィールドを読むプログラムは、そのフィールドが不明になるところで理由を示して止まります。

#### 警告と切り詰めたテキスト

回答は SQLCA の SQLWARN2 から SQLWARN4 のフラグを設定でき（8-8、8-9）、そのとき SQLWARN0 も設定されます：

```toml
[[sql]]
statement = "SELECT AVG(SAL) ..."
rows = [[1500]]
sqlwarn = [2]          # グループ関数が NULL を無視した
```

- SQLWARN1 はテキストが切り詰められたときに設定され、SQLWARN5 から 7 は使われていません。
- `WHENEVER SQLWARNING` は SQLWARN0 のときも、`sqlcode = 0` でも働きます（8-11）。
- ホスト変数より長いテキストは切り詰められ、その長さが標識変数に入ります。`PIC N` と `PIC G` ではどちらも文字数で数えます（4-30）。

#### 数値

- ホスト変数に対して大きすぎる数値は Oracle のエラーで、SQLSTATE 22003、ORA-01438 または ORA-01455 です（4-31、Table 8-4、8-24）。ガイドはどちらかを区別していないので、回答で `sqlcode` と `sqlstate` として与えなければならず、そのような数値のある行は拒否されます。
- `PIC N` が送るのはその文字です。
- 文字のホスト変数（`PIC X`、`VARCHAR`、そして `EXEC SQL VAR` の CHAR、CHARF、LONG、LONG VARCHAR、VARCHAR、VARCHAR2）への数値はその文字になり、左詰めで空白を詰めます。入りきらなければ、ガイドの例のとおり科学表記にします：123456789 を 6 文字に入れると `1.2E08` です（12.2 の 4-8。Precompilers 1.8 のガイドから 26 まで同じ）。
- `COMP`、`COMP-4`、`COMP-5`、`BINARY`、`COMP-3`、`PACKED-DECIMAL` のホスト変数（ガイドはこれらを INTEGER と DECIMAL として宣言します。12.2 の Table 4-6、4-12）より小数の桁が多い数値は、その小数を失います：「digits after the decimal point are truncated」（4-5、4-6）。
- `rows` の数値とデータベースからの数値は、Oracle の NUMBER と同じく 38 桁まで、指数は -130 から 125 まで持てます（SQL Language Reference 23、2-12）。それを超えるものは拒否します。

ガイドが示していないものは拒否します：

- 数値を文字にするとき：-1 と 1 の間の数の小数点の前に 0 があるか、違いが出るときに省く桁を丸めるか切り捨てるか、3 桁の指数、例の形 `d.dEdd` より短いホスト変数、そして終端文字が長さに入るかもしれない CHARZ と STRING。
- 数字の `DISPLAY` 項目の小数の切り捨て。ガイドが示していません。

#### 文字セット

Pro*COBOL はホスト変数のテキストを NLS_LANG の文字セットで受け取り、`PIC N` のテキストは NLS_NCHAR の文字セットで、NLS_NCHAR が設定されていなければ NLS_LANG の文字セットで受け取ります（12.2、4.9.7、4-33 と 4-34）。

- 記述はそれらを `environment` で与えます。たとえば `environment = { NLS_LANG = "JAPANESE_JAPAN.JA16SJIS" }` です。`NLS_LANG = false` は設定されていないことを表し、そのとき値は AMERICAN_AMERICA.US7ASCII です（Database Globalization Support Guide 19 と 23、「Choosing a Locale with the NLS_LANG Environment Variable」）。
- ホスト変数のバイトは、ソースのエンコーディングにかかわらず、その文字セットで読み書きします。ASCII だけのテキストにはどちらも要りません。
- 文字セットは US7ASCII、AL32UTF8、UTF8（U+FFFF を超える文字は拒否）、JA16SJIS、JA16SJISTILDE、JA16EUC、JA16EUCTILDE、そして NLS_NCHAR 用の AL16UTF16 です。各言語の既定の文字セットは使わないので、NLS_LANG には文字セットを書かなければなりません。
- ここでは `PIC N` は UTF-16 を持つので、その文字セットは AL16UTF16 でなければならず、ほかは拒否します。

`PIC N` のホスト変数は NVARCHAR2（各国語文字のテキスト）としてデータベースに送り、データベースがその各国語文字セットに変換します。デフォルトで、受け付ける唯一の値である CHARSET_PICN=NCHAR_CHARSET は、「the PIC N bind or define buffer」をサーバー側の各国語文字セットに従って変換します（Developer's Guide 26、14.8.5、12.2、4.9.6.2、4-34）。

- そのため、その文字はどれもデータベースに届きます。NLS_LANG の文字セットにない文字、たとえば JA16SJIS での é や U+1F600 も届きます。PL/SQL ブロックが返す値もそのまま戻ります。
- PL/SQL インタプリタ（そこではバインド変数は NVARCHAR2 で、`INSERT ... VALUES (:K)` のようなブロック内の SQL でも同じ）、コンパイルしたプログラム、Java（`setNString`）でも同じです。
- COBALTITE_DATABASE_LOG のログは、その値を AL16UTF16 のバイト `["bytes","00E9"]` として、種類 `National` とともに書きます。
- 拒否するもの：PL/SQL ブロックの中の `PIC N` のホスト表。各国語文字のテキストの PL/SQL 表はまだバインドしないためです。記述子の項目の DATA に `PIC N` の項目を使うこと。TYPE が何であっても拒否します。Table 11-2（10.2、11-12）は `PIC N` に Oracle の型を割り当てていないためです。文字の型は `PIC X(n)` のため、NUMBER（2）はそのバイトを持つ `PIC X(n)` のためのものです。
- `PIC N` の項目を受け取るのはバインド変数だけなので、その文字が NLS_LANG の文字セットの文字として使われることはありません。プリコンパイラは、LOB FILE SET の DIRECTORY と FILENAME（13-7、13-15）、SET DESCRIPTOR の CHARACTER_SET_NAME（10-12、10-13）、VAR、したがって VAR ... IS BOOLEAN（4-34）に `PIC N` を使うことを拒否します。
- テスト：`national_texts_are_al16utf16_4_32` と `texts_are_bytes_of_the_connection_guid_372a5104`（sql/database.rs）、`texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104` と `pic_n_is_refused_where_no_bind_takes_it_14_8_5`（cobaltite-interp tests/sql/cases.rs）、Oracle Database Free を使う `pic_n_goes_as_nvarchar2_14_8_5`（sql/oracle.rs、JA16SJIS で接続）、tests/oracle/picn-nvarchar2.cbl（run、コンパイル、データベースと並べた PL/SQL インタプリタ、Java）と tests/oracle-refused/picn-table-block.cbl、picn-descriptor-number.cbl。

データベースが `PIC N` のホスト変数に入れる値も各国語文字セットで来ます。CHARSET_PICN=NCHAR_CHARSET が PIC N のバッファをそれで定義するためです（26、14.8.5、12.2、4-34 の 4.9.6.2）。そのため VARCHAR2 の é や U+1F600 はそのまま来ます。NLS_LANG の文字セットなら別の文字に置き換わります（JA16SJIS は é を `e` に、U+1F600 を X'8148' にします）。

- SELECT INTO と FETCH：`PIC N` に入る列はどれも NVARCHAR2 として定義し、データベースが各国語文字セットに変換します。データベースが文字にする DATE、RAW、BINARY_FLOAT も同じです。カーソルでは、プログラムのどれかの FETCH が `PIC N` に入れる列を OPEN が定義します。
- その NVARCHAR2 の大きさは文字数で、列のバイト数と同じです（Java：テキストのバインドの大きさ）。そのため VARCHAR2(2 CHAR) の é と U+1F600（UTF-16 で 3 コード）は切れません。
- PL/SQL のブロックまたはストアド・プロシージャが開くカーソル変数は「as you would from a static cursor」取り出します（10.2、6-25）。その列はブロックが定義したため、最初の FETCH が行を取り出す前に、`PIC N` に入れる列を定義し直します。開き直すと最初からやり直します。
  - Rust：パッチを当てた `oracle` クレートの `ResultSet::define`（vendor/oracle/README.cobaltite.md）。
  - Java：ドライバは CHAR データをデータベースが変換した Unicode の文字で与え、`getNString` がそれを読みます。ドライバはカーソル変数の列を定義し直しません（「ORA-17028: Cannot do new defines until the current ResultSet is closed」、ojdbc11 23.26.4 で実測）。そこで DATE、BINARY_FLOAT、BINARY_DOUBLE はそのままデータベースに送り返し、データベースが CAST で NVARCHAR2 に変換します。RAW は Java が 16 進数字にします（`CobolDatabase.convertedCell`、[java.md](java.md)、T0344）。
  - COBALTITE_DATABASE_LOG のログは、カーソルとその列のリストを付けて `nationals` と書きます。
- RETURNING ... INTO `PIC N`：NVARCHAR2 のバインド変数。Java は各国語の form of use（`setFormOfUse`）の VARCHAR として登録し、`getNString` で読みます。JDBC ドライバはここで NVARCHAR を拒否するためです（ORA-17068、ojdbc11 23.26.4 で実測）。そのため JA16SJIS のデータベースでも NVARCHAR2 列の é はそのままで、`run` と同じです。
- データベースと並べた PL/SQL インタプリタ、コンパイルしたプログラム、Java（各国語の form of use 付きの `defineColumnType`、`getNString`）で同じです。データベースの文字でないバイトは Oracle の変換どおりに来ます：AL32UTF8 の X'FF' は U+FFFD です（Oracle Database Free 23.26.4 で実測）。COBALTITE_DATABASE_LOG のログは、そのような列があるとき `open` にその列のリストを加え、`returning` のそのような列を `National` と書きます。
- 何も取り出す前に拒否するもの：
  - `PIC N` への LONG、LONG RAW または CLOB。各国語文字として定義されず、NLS_LANG の文字セットで来るためです（TO_NCHAR で各国語文字になります）。Rust と Java で同じメッセージです；
  - 同じカーソルの別の FETCH が `PIC N` に入れる列を `PIC X` に入れる FETCH。OPEN がそれを NLS_LANG のバイトではなく各国語文字で受け取ったためです；
  - 別の FETCH が `PIC N` に入れるカーソルから ANSI 記述子または SQLDA への FETCH。理由は同じです；
  - カーソル変数の後の FETCH で、最初の FETCH が `PIC N` に入れた列を `PIC X` に入れるもの。カーソルと同じです；
  - NLS_LANG の文字セットがデータベースの文字を欠く（Unicode でもデータベースの文字セットでもない）ときに、カーソル変数の後の FETCH で、最初の FETCH が `PIC N` に入れなかった列を `PIC N` に入れるもの。その列は各国語文字として定義されず、NLS_LANG の文字セットで来るためです。
- 来たときに拒否するもの：NLS_LANG の文字セットがデータベースの文字を欠くときに、GET DESCRIPTOR が ANSI 記述子の CHAR データを `PIC N` に入れること。記述子はその TYPE のとおりその文字セットで受け取っており（10.2、10-4）、Oracle がすでにその文字を置き換えています。Java も同じで、ドライバが NLS_LANG の文字セットで与える CHAR データのテキストに印を付けます。
- 該当しないもの：方法 4 は SELDVTYP が示す外部データ型のバイトを SELDV の項目に書きます（11-12、表 11-2）。その表に各国語のコードはないため、そこで `PIC N` のホスト変数として受け取るものはありません。
- テスト：`pic_n_is_fetched_in_the_national_character_set_14_8_5`（sql/oracle.rs、JA16SJIS で接続）、tests/oracle/picn-receive.cbl（SELECT INTO、FETCH、RETURNING。run、コンパイル、データベースと並べた PL/SQL インタプリタ、Java）、tests/oracle-refused/picn-clob.cbl、picn-longraw.cbl、picn-fetch-mixed.cbl、picn-descriptor-mixed.cbl、picn-descriptor-char.cbl、picn-variable.cbl、picn-variable-mixed.cbl、picn-variable-clob.cbl（Java でも）、tests/oracle/picn-curvar.cbl（ブロックとストアド・プロシージャのカーソル変数、2 回の FETCH、開き直し。run、コンパイル、Java）と picn-curvar-date.cbl、picn-curvar-raw.cbl、picn-curvar-bfloat.cbl、picn-curvar-bdouble.cbl（NLS 書式の DATE、16 進数字の RAW、1.5E+000 の BINARY_FLOAT と BINARY_DOUBLE。Java でも同じ）、picn-binary.cbl（カーソルと SELECT INTO の BINARY_FLOAT と BINARY_DOUBLE、NULL）、JA16SJIS のデータベースでの tests/oracle-sjis/picn-8790.cbl（VARCHAR2 の X'8790' を `PIC N` に入れると U+2252。NLS_LANG のバイトでは X'81E0' と区別できません）、picn-variable-8790.cbl（同じことをカーソル変数経由で）と picn-returning.cbl（é を持つ NVARCHAR2 の RETURNING）。run、コンパイル、Java。
- ホスト変数のために切り詰めるテキストはクライアント文字セットの文字の前で切り、標識変数にはその文字セットのバイト数で長さが入ります。実際の Oracle と同じです（tests/oracle/nls.cbl）。
- SQLERRMC にはエラーのメッセージの先頭、SQLERRML にはその長さが入り、どちらもその文字セットのバイトで数え、文字の前で切ります。`CALL "SQLGLM"` の MSG-TEXT と MSG-LENGTH も同じです（19、8.3.4.4、8-11。10.2、8-9、8-10）。ASCII でないメッセージには記述ファイルの NLS_LANG が要ります（テスト `sqlerrmc_and_sqlglm_in_bytes_of_nls_lang`）。
- ほかのプリコンパイラでは、UTF-8 以外のエンコーディングで ASCII でないテキストは拒否します。

Globalization Support Guide は日本語の文字セットの対応表を示しておらず、JA16SJISTILDE と JA16EUCTILDE が JA16SJIS と JA16EUC と異なるのは波ダッシュとチルダの対応だけだと述べるのみです（19 と 23、Table A-4、GUID-9529D1B5）。19 のガイドは Oracle が "does not document individual code page layouts" と述べています（GUID-344E34CA）。そこで Oracle AI Database 26ai Free 23.26.4.0.0 の対応を、すべてのコードと BMP のすべての文字について取得して使います（UTL_I18N で。一部は NLS_LANG を設定した SQL*Plus でも）：

- JA16SJISTILDE は Windows の Shift_JIS で、NEC と IBM の拡張文字、利用者定義文字（X'F040' から X'F9FC'、U+E000 から U+E757）を持ちます。JA16SJIS も同じですが、X'8160' が U+FF5E ではなく U+301C です。
- JA16EUC は JIS X 0208、半角カタカナ、JIS X 0212 を持ち、X'A1C1' は U+301C（JA16EUCTILDE では U+FF5E）、X'A1C2' は U+2016、X'A1DD' は U+2212 で、NEC と IBM の行はありません。
- 文字はそのコードになり、いくつかの文字は Oracle と同じく似た文字のコードになります（U+FF5E と U+301C はどちらも X'8160'、U+2016 は X'8161'、U+00A5 は X'5C'、U+00C0 は X'41'）。それ以外の文字は代替文字 X'8148' または X'A1A9' になります。文字でないバイトは U+FFFD になります。
- 次のものは拒否します：Shift_JIS の X'EAA5' から X'EAFC'（その一部に対して Oracle Free は対応ではない文字を返します）と、Oracle Free がそれらのバイトにする文字（U+00EA など）、そして JA16EUC で 1 つのコードにならないバイトです。後者は測っていません。Oracle は文字セットのコード配置を公開していないためです（GUID-344E34CA）。
- 第 2 バイトのない JA16SJIS の第 1 バイトは、Oracle が変換するとおりに扱います。NLS_LANG が JA16SJIS、データベースが AL32UTF8 のときに OCI 経由で 55 個すべての第 1 バイトについて測ったもので、サーバーが JDBC 向けに UTF-8 へ変換するときも同じです（GUID-B53EF51C）。PL/SQL インタプリタと記述ファイルの応答が受け取るのはこのテキストで、Java が文字として送るのも同じです（`CobolSql.sjisLeadWithoutTrail`、T0337）。Java はほかの文字セットのデータベースでも、Oracle が NULL にする単独のものを拒否します（tests/oracle `sjiscut`）。NLS_LANG と同じ文字セットのデータベースではバイトがそのまま残るため、そこで PL/SQL インタプリタを使うとこのテキストは拒否します（GUID-372A5104）。
  - 後に続けられないバイト（X'00' から X'3F'、X'7F'、X'FD' から X'FF'）の前では、2 バイトで 1 つの U+FFFD になります：X'822041' は U+FFFD A です。
  - テキストの末尾では落とされます：X'4182' は A です。
  - PICX=VARCHAR2 の `PIC X`（と `EXEC SQL VAR` の VARCHAR2、STRING）の末尾の空白の前の第 1 バイトは、空白を取り除くと末尾になるので落とされます。Cobaltite はバイトから空白を取り除いてから文字を読みます。Pro\*COBOL が送る前に空白を取り除くのと同じです（PICX=VARCHAR2、10.2、4-23、14-25）。`PIC X(4)` の X'82A08220' はあ、`PIC X(2)` の X'8220' は単独の X'82' になります（T0342）。
  - 拒否：単独の第 1 バイト（Oracle は NULL にしますが、NLS_LANG の文字セットのデータベースは保持します）と、空白と一緒に読まれる空白の前の第 1 バイトです。PICX=CHARF（既定）の `PIC X` と `EXEC SQL VAR` の CHARF などがそうです。これらは空白を送り（4-23、T0352）、AL32UTF8 のデータベースでは Oracle が第 1 バイトと最初の空白を U+FFFD に変換しますが（tests/oracle `sjiscut`：`PIC X(2)` の X'8220' は X'EFBFBD' として格納）、NLS_LANG の文字セットのデータベースはバイトをそのまま保持し、ここで読む文字ではそれを表せないためです。
  - PL/SQL インタプリタでは、後に続けられないバイトの前の第 1 バイトも拒否します。X'822041' は U+FFFD A で、AL32UTF8 のデータベースでは Oracle が X'EFBFBD41' として格納しますが（tests/oracle `sjiscut`）、NLS_LANG の文字セットのデータベースは X'822041' のまま保持し、文字を持つインタプリタにはそのバイトが分からないためです。テスト：tests/oracle-refused の `sjiscut-fffd-interpreter` と `sjiscut-fffd-block-interpreter`（T0342）。
  - テスト：`a_first_byte_without_its_second_t0335`（sql/nls.rs）、`blanks_go_before_the_characters_are_read_14_25`（インタプリタと Java）、tests/oracle の `sjisend` と `sjispad`（PL/SQL インタプリタでも）、`sjislead`、`sjiscut`（PICX=CHARF では `PIC X(2)` の X'8220' は U+FFFD）（[根拠](evidence.md#ja16sjis-first-byte)）。
- データベースと NLS_LANG がどちらも JA16SJIS のとき、Shift-JIS の表ごとに違うコード（X'8160'、X'815F'、X'817C'、X'8191'、X'8192'、X'81CA'）、利用者定義文字 X'F040' と X'F9FC'、文字でないバイトは、SQL で入れてもホスト変数から入れても、取り出すと `run` とコンパイルしたプログラムでは元のバイトのままで、データベースが保存するとおりです（GUID-372A5104）。Java は問い合わせの CHAR と VARCHAR2 の列からはそれらをそのまま受け取り、サーバーから得ます（UTL_RAW.CAST_TO_RAW、GUID-E837A246、T0337）、SQL 文ではホスト変数のバイトを RAW として UTL_RAW.CAST_TO_VARCHAR2 に入れて送ります（T0350）。RETURNING、ブロック、LONG の列からはまだ文字として受け取り、そこではテキスト末尾の第 1 バイトはまだ見えません。サーバーが JDBC ドライバ向けに UTF-8 へ変換するときに落とすためです（GUID-B53EF51C）。テスト：tests/oracle-sjis の `round-*`、`invalid-*` と `raw-*`、`jdbc_gets_what_the_server_converts_guid_b53ef51c`（[根拠](evidence.md#ja16sjis-round-trip)）。

#### セッションの言語と地域

データベースがあるとき、各セッションは CONNECT の後に記述ファイルの NLS_LANG の言語と地域に、NLS_LANG がなければインスタンスのものになります。Rust でも Java でも同じです。OCI が読むプロセスの環境も、JDBC ドライバが使う JVM のロケールも関係しません。CONNECT の後の一つのブロックでこれらを設定し（`ALTER SESSION SET NLS_LANGUAGE = ... NLS_TERRITORY = ...`）、データベースの文字セットを問い合わせます。

- これらはデータベースのメッセージの言語、曜日と月の名前、日付と数値のデフォルトの書式を決めます（Database Globalization Support Guide 19、「Choosing a Locale with the NLS_LANG Environment Variable」、GUID-86A29834。「Overriding Default Values for NLS_LANGUAGE and NLS_TERRITORY During a Session」、GUID-7ADAF88C）。
- NLS_TERRITORY は NLS_DATE_FORMAT、NLS_NUMERIC_CHARACTERS、NLS_CURRENCY も決めるので、SQL での日付のテキストや、テキストと数値の間の変換は記述ファイルの地域に従います。数値のホスト変数は NUMBER として送るので、地域の影響を受けません。
- 言語がないとき（`_JAPAN.JA16SJIS`）はマニュアルのとおり AMERICAN、文字セットだけのとき（`.JA16SJIS`）は AMERICAN_AMERICA です（Oracle の NLS_LANG FAQ 項目 5。SQL*Plus User's Guide 19、11.2）。
- NLS_LANG が設定されていない（`false`）か、記述ファイルにないとき：インスタンスの値、つまり NLS_INSTANCE_PARAMETERS の NLS_LANGUAGE と NLS_TERRITORY です。クライアントがこれを上書きするのは「the client is OCI-based and the NLS_LANG client setting (environment variable) is defined」のときだけです（Database Reference 19、NLS_LANGUAGE GUID-0DD64F19、NLS_TERRITORY GUID-161ABCAF。「Overriding Language and Territory Specifications」、GUID-1344B558）。JDBC ドライバなら JVM のロケールを使います（Installation Guide 19、GUID-78A71337）。
- 地域がないとき（`JAPANESE.JA16SJIS`、`JAPANESE_.JA16SJIS`）は拒否します。マニュアルは地域が「is derived from the language value」とするだけで、どの地域かを示すマニュアルはありません（[evidence.md](evidence.md#procobolセッションの言語と地域t02492026-12-23)）。
- マニュアルの Table A-1 と A-3 の名前は英字と空白だけです。引用符やピリオドを含む名前は拒否します。
- テスト：`session_language_and_territory_from_nls_lang_guid_86a29834`（crates/cobaltite-description）、および Oracle Database Free での apps/cobaltite-cli/tests/oracle/nlssession.cbl。

#### データベースと同じ文字セット

Cobaltite は、OCI が Pro\*COBOL のためにするのと同じく NLS_LANG の文字セットで Oracle Database に接続し、ホスト変数のバイトをそのまま送り、そのまま受け取ります。その文字セットがデータベースのものと同じとき、Oracle は何も変換しません。バイトをそのまま格納し、データベースにあるバイトをそのまま返します（Database Globalization Support Guide 19、「Should the NLS_LANG Setting Match the Database Character Set?」、GUID-372A5104）。違うときはデータベースが変換します。

- その文字セットで送受信するもの：文のテキスト、CHAR、VARCHAR2、LONG と CLOB のデータの値（バインド変数、PL/SQL 表にバインドするホスト表の要素、行、ブロックと RETURNING が返す値、LOB READ と WRITE の各部分）、DESCRIBE の列名（Method 4 の SQLDA にもこの文字セットで入る、11-9）、エラーのメッセージ（ODPI-C `dpiCommonCreateParams.encoding`、[vendor/oracle/README.cobaltite.md](../../vendor/oracle/README.cobaltite.md)）。NCHAR、NVARCHAR2 と NCLOB のデータ、および NVARCHAR2 として送る `PIC N` のホスト変数（[文字セット](#文字セット)を参照）は UTF-8 のままです。
- 文字から戻すと同じバイトにならないコードも、そのままデータベースに届きます。NEC 13 区の X'8790'（U+2252 で、X'81E0' も同じ文字）、X'ED40'（U+7E8A で、X'FA5C' も同じ）、文字でないバイトです。ホスト変数の値と LOB WRITE の断片は項目のバイトで送ります。LOB WRITE は AMOUNT 文字分のバイトを送ります（10.2、13-17）。テスト：`lob_write_from_a_varchar_in_the_bytes_of_nls_lang_4_33`（cobaltite-interp tests/sql/cases.rs）、`the_bytes_of_the_first_characters_13_17`（sql/nls.rs）、Oracle Database Free で tests/oracle/lobvarchar.cbl（AL32UTF8：VARCHAR の AMOUNT 1 で あ の 3 バイトが入り、LENGTH は 1、DUMP で確認）。
- データベースから返るものもバイトのままです。行と FETCH の CHAR データ、ブロックと RETURNING が返す値、LOB READ の断片、DESCRIBE の列名、SQLERRMC と CALL "SQLGLM" のエラーのメッセージです（12.2、4-33；10.2、8-9）。
  - `PIC X` と VARCHAR のホスト変数、文字の外部データ型は、そのバイトをそのまま受け取ります。文字セットがコードを読むとおりに文字の前で切り、文字の途中では切りません（4-19）。標識変数と SQLERRML はバイトで数えます。バイトをそのまま保つ JA16SJIS のデータベースでは X'8790' は X'8790' で返ります。AL32UTF8 のデータベースは U+2252 を格納しており、X'81E0' で返ります（`texts_go_as_bytes_guid_372a5104`）。
  - 数値、EXEC SQL VAR の NUMBER、VARNUM、DATE は文字を受け取り、厳密に読みます。文字でないバイトや、その文字の唯一のコードでないコードは拒否します。文字が分からないためです。
  - Cobaltite の内部で、バイトを表す文字はもうありません。私用面 15 と 16 の文字は普通の文字で、それを持たない文字セットでは、Oracle の変換どおり置換文字になります（JA16SJIS の X'8148'）。Oracle Database Free 23.26.4 で U+100041、U+F0000、U+1F600、U+0E01 について、UTL_I18N.STRING_TO_RAW と JA16SJIS の接続の両方で実測しました（[証拠](evidence.md#plane16-ja16sjis)）。テスト：`characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104`（sql/oracle.rs）。
  - CHARSET"EBCDIC" では、データベースのテキストが ASCII なら記述ファイルのテキストと同じく EBCDIC に変換し、そうでなければ拒否します。テスト：`texts_of_a_database_with_charset_ebcdic_hrcdrhcdir1t`（given.rs）。
  - PL/SQL 表にバインドしたホスト表で、ブロックが返す要素も、OCI が返すとおりのバイトです（10.2、6-10 から 6-13）。Oracle Database Free でのテスト：tests/oracle/samecharset-table.cbl（AL32UTF8、PICX=VARCHAR2：VARCHAR2 列の X'E38182FF' がそのまま要素に入り、あい として送った要素は送ったとおりに戻ります。`run` とコンパイル後で同じ）。ここで拒否するもの：Java では JDBC ドライバが要素を文字で返すため（`tableTexts`）、データベースの横で PL/SQL インタープリタを使うときは、インタープリタが文字で動くため（tests/oracle-refused/samecharset-table-interpreter.cbl）。
  - テスト：`bytes_as_they_are_guid_372a5104`（sql/nls.rs）、`pic_n_with_the_bytes_of_nls_lang_4_33` と `messages_in_the_bytes_of_nls_lang_8_9`（sql.rs）、`texts_go_as_bytes_guid_372a5104`（sql/oracle.rs）、Oracle Database Free で tests/oracle/nchar-plane16-picx.cbl と nchar-plane16-picn.cbl（NVARCHAR2 の U+100041 は `PIC X` で X'8148'、`PIC N` でその UTF-16）。
- NLS_LANG がないか、サポートしない文字セットのとき、接続は UTF-8 です。CHAR データとエラーのメッセージは文字で返り、ASCII でないものは拒否します。Pro\*COBOL がどのバイトを渡すか分からないためです。Oracle Database Free でのテスト：tests/oracle-refused/nls-not-told-char.cbl（SELECT UNISTR('\3042') INTO `PIC X`）と nls-not-told-message.cbl（SQLERRMC）。
- EXEC SQL VAR ... IS ROWID のホスト変数は ROWID のテキストを持ち、それは ASCII です（SQL Language Reference 23、"ROWID Pseudocolumn"）。ほかのバイトがあれば、そのバイトを示して拒否します。テスト：`var_rowid_of_pro_cobol_is_ascii_4_7`（cobaltite-interp tests/sql/cases.rs）。
- 静的な文のテキストはソースのエンコーディングから変換しません。Pro\*COBOL はソースのバイトを送り、Oracle はそれを NLS_LANG の文字セットのバイトとして受け取ります（Database Globalization Support Guide 19、GUID-50BE1BB8。Pro\*C/C++ は GUID-302CBDBC）。一方 Cobaltite が持つのは文字です。そのため、データベースに送るテキストに ASCII 以外の文字があるときは、NLS_LANG のバイトがソースのバイトと同じ場合だけ実行します（T0301）。
  - 実行するもの：Shift_JIS のソースと JA16SJIS または JA16SJISTILDE、EUC-JP のソースと JA16EUC または JA16EUCTILDE、ASCII だけのテキストはどの文字セットでも。
  - UTF8 または AL32UTF8 では、ソースが何であっても（UTF-8 でも）拒否します。"Pro*COBOL does not support source code written with Unicode"（Programmer's Guide 19、4.9、GUID-E8EED541）。
  - ほかの文字セット（US7ASCII も）では拒否します。そのときバイトがどうなるかを述べたページがないためです（[根拠](evidence.md#procobol-sql-text-not-nls)）。
  - 記述ファイルに NLS_LANG がないときも拒否します。データベースがなくても同じで、文字セットが分からないためです。
  - 調べるのはデータベースに送るテキストです。ホスト変数と INTO を除いた静的なテキスト（CALL も）、OPEN のカーソルの問合せ、PREPARE と EXECUTE IMMEDIATE のリテラル。ホスト変数にある動的 SQL のテキストとホスト変数の値は NLS_LANG の文字セットのバイトで（GUID-50BE1BB8、GUID-1AEFC772）、ソースのエンコーディングを理由には拒否しません。
  - テスト：`static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`（cobaltite-interp tests/sql/cases.rs、Java でも）、Oracle Database Free で tests/oracle-refused/twocodes.cbl（Shift_JIS、AL32UTF8）と sqltext-other-set.cbl（Shift_JIS、JA16EUC）、`run`、コンパイル後、Java で。
- 静的な文のテキストと、OPEN が開くカーソルの問合せは、ソースのエンコーディングで複数のコードを持つ文字について、ソースのコードで送ります（`Sql::codes`）。読み込み時にそのような文字のコードを記録し（T0276）、下位変換で文字セットが与えるものと異なるコードを残します。NEC 13 区の X'8790' は X'8790' のまま、X'81E0' もそのままデータベースに届きます。
  - テスト：`static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-interp tests/sql/cases.rs、Java でも応答で実行）、Oracle Database Free では `static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-cli tests/oracle.rs。INSERT、SELECT、OPEN の問合せがログで X'8790'。データベースで直接実行し、データベースの横のインタプリタでも実行）。
- データベースの文字セットが NLS_LANG のものと同じとき拒否するもの：ソースでのコードがわからない文。ソースのエンコーディングのファイルから読んでいないテキスト（エディタが渡すものなど）と、1 つの文で 1 つの文字が 2 つのコードを持つもの（X'8790' と X'81E0'、X'ED40' と X'FA5C'）です。後者を区別するのはそのようなデータベースだけで、それ以外ではその文字は動的 SQL のテキストと同じく文字として送ります。メッセージはその文字とコードを示します。
  - Pro\*COBOL はテキストをソースのバイトで送り、そのようなデータベースはそれをそのまま保存します。Cobaltite には文字しかありません。Shift_JIS で ≒（U+2252）は JIS X 0208 の X'81E0' か NEC 13 区の X'8790'、纊（U+7E8A）は X'ED40' か X'FA5C' です。
  - データベースの文字セットが NLS_LANG と異なり、NLS_LANG のバイトがソースのバイトと同じとき（Shift_JIS なら JA16SJIS か JA16SJISTILDE、EUC-JP なら JA16EUC か JA16EUCTILDE）は実行します。データベースはどちらのコードも同じ文字に変換するからです。記述ファイルの応答でも実行します。応答は文字に対するものです。NLS_LANG のバイトがソースのバイトと異なるときは、上の規則が先にテキストを拒否します。≒ を含む Shift_JIS のソース、NLS_LANG が AL32UTF8、データベースが JA16SJIS なら拒否します。
  - テスト：`statement_text_with_two_codes_guid_372a5104`（cobaltite-interp tests/sql/cases.rs、Java でも実行）、Oracle Database Free では tests/oracle-refused/twocodes2.cbl（1 つの文に X'8790' と X'81E0'、両側とも AL32UTF8。`run`、コンパイル後、Java）。
- どこで実行しても拒否するもの：静的な文のテキストや OPEN が送る問合せにある、ソースのエンコーディングの文字でないバイト。動的 SQL のテキストと同じです。テスト：`statement_text_with_two_codes_guid_372a5104`。
- データベースがあるとき拒否するもの：NLS_LANG の文字セットでその文字のコードでないソースのコード。Pro\*COBOL はそのバイトをその文字セットとして送ります（`nls::encode_coded`）。静的なテキストでは上の規則が先に拒否します。Shift_JIS のソースで NLS_LANG が AL32UTF8 なら、ASCII 以外の文字があることで拒否します（tests/oracle-refused/twocodes.cbl）。
- ホスト変数にある動的 SQL のテキスト（PREPARE、EXECUTE IMMEDIATE）は、ホスト変数のバイトのままデータベースへ送ります。Cobaltite はそれを文字として読み、文字セットで複数のコードを持つ文字についてはテキストが使っているコードを記録し、そのコードでテキストを送ります。
  - NEC 13 区の X'8790' は X'81E0' ではなく X'8790' のままデータベースに届きます。テストの AL32UTF8 データベースはそれを U+2252 に変換し、取り出すと X'81E0' になります。
  - 静的な文のテキストも、ソースのコードで同じように送ります（上記）。準備した文は、EXECUTE か OPEN が送るまでそのコードを保持します。
  - 拒否：文字セットの文字でないバイト（単独の X'85'）、NLS_LANG の文字セットでその文字のコードでないコード。
  - 1 つのテキストで 1 つの文字が 2 つのコードを持つもの（X'8790' と X'81E0'）は、データベースの文字セットが NLS_LANG と同じときだけ拒否します。そのデータベースは 2 つを区別するからです。それ以外ではデータベースが両方を同じ文字に変換し、記述ファイルの応答も文字に対するものなので、文字を送ります。
  - 記述ファイルの応答は文字に対するものです。PL/SQL インタプリタは文字を受け取ります。そのようなコードを含むテキストは、データベースの文字セットが異なれば実行し、NLS_LANG と同じなら拒否します。そのデータベースはバイトをそのまま保存するためです。
  - Java もコードを保持し（T0271 S4a）、静的・動的とも同じものを拒否しますが、JDBC にはテキストの文字を渡します。データベースが別の文字セットなら各コードをその文字に変換するので、Java は `run` と同じようにテキストを実行します。NLS_LANG と同じ文字セットのデータベースはコードをそのまま保持しますが、JDBC はコードを送らないので、Java はそのようなコードを持つテキストを拒否します（"not supported in Java"）。JDBC ドライバは文のテキストを `java.lang.String` としてしか受け取らず、バイトを保つのはバインド値だけだからです（[根拠](evidence.md#jdbc-bytes)）。
    - テスト：`dynamic_text_with_its_codes_guid_372a5104` と `static_text_with_the_codes_of_the_source_guid_372a5104`（cobaltite-interp tests/sql/cases.rs、Java でも応答で実行）、Oracle Database Free で `dynamic_text_with_other_codes_in_java_guid_372a5104`（cobaltite-cli tests/oracle.rs、AL32UTF8 のデータベース）。
    - JA16SJIS のデータベースで（T0293）：tests/oracle-sjis/static-8790.cbl と dynamic-8790.cbl はインタプリタとコンパイル後で X'8790' を格納し、Java では拒否されます。dynamic-two.cbl（1 つのテキストに X'8790' と X'81E0'）は 3 つすべてで拒否されます。
  - `CALL "SQLGLS"` が返すテキストもこれらのコードを持ちます（T0300、上の SQLLIB ルーチンを参照）。
  - テスト：`statement_texts_with_their_codes_guid_372a5104`（sql/nls.rs。JA16SJIS、JA16EUC とその TILDE の文字セットの全コードも）、`dynamic_text_with_its_codes_guid_372a5104` と `dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104`（cobaltite-interp tests/sql/cases.rs）、Oracle Database Free では `dynamic_text_with_its_codes_guid_372a5104`（cobaltite-cli tests/oracle.rs、データベースで直接実行し、データベースの横のインタプリタでも実行）。
- `PIC N` のホスト変数は代わりに各国語文字を受け取ります（[文字セット](#文字セット)）。拒否するもの：ASCII でないユーザー名とパスワード。
- ODPI-C の文キャッシュは使いません。同じテキストを LOB ロケータありとなしで一度ずつ準備すると、もう一方の文が使われ、サーバーは ORA-03106 を返しました（Oracle Database Free 23.26.4 で実測）。
- PL/SQL インタプリタ（`plsql = "interpreter"`）はバイトでなく文字を扱うので、Cobaltite は以前どおり UTF-8 で接続します。そのうえで、データベースの文字セットが NLS_LANG のものと同じとき、Cobaltite は同じバイトのままにならない値を拒否します。送るときは、文字から戻すと同じバイトにならないもの。受け取るときは、その文字セットで複数のコードが読まれる文字（U+7E8A は X'ED40' と X'FA5C'）と U+FFFD。これはデータベースがホスト変数に入れる値だけが対象で、ORACA のテキストのようなプログラム自身のテキストは対象外です。Oracle Database Free でのテスト：tests/oracle-refused/samecharset-fffd-interpreter.cbl（インタプリタでの AL32UTF8 の U+FFFD）。
- PL/SQL インタプリタは、Oracle と同じようにプログラムのテキストを受け取ります。NLS_LANG の文字セットのバイトとして受け取り、厳密に読みます。そのようなバイトで持つ項目のない文字、つまり文のテキストの文字は、Oracle が変換するとおりにその文字セットに符号化し（`PIC N` の値は NVARCHAR2 で、すべての文字を保ちます）、その文字セットが受け付けないものは拒否します。その文字セットの文字でないバイトは拒否します。AL32UTF8 で自身のバイト（X'EFBFBD'）の U+FFFD は文字なので通ります。
  - JA16SJIS では é は e に、ā は X'8148'（？）になります。Oracle Database Free 23.26.4 の変換と同じです。US7ASCII（`NLS_LANG = false`）では é を拒否します。
  - テスト：`texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104`（cobaltite-interp tests/sql/cases.rs）、`the_interpreter_takes_the_bytes_of_nls_lang_guid_372a5104`（sql/interpreted.rs）。
- データベースのエラーのメッセージは、NLS_LANG の文字セットの文字として末尾の空白を除きます（U+3000 は JA16SJIS の X'8140'。テストは sql/nls.rs の `messages_without_the_white_space_at_their_end`）。
- Java も AL32UTF8 のこのようなデータベースではバイトをそのまま送り、受け取ります（JA16SJIS では不可、後述）。ガイドによれば JDBC ドライバはすべての文字データを UCS2 で扱います（JDBC Developer's Guide 19、4.4.3、GUID-CFA6BCB6）が、実際にはデータベースの文字セットの `oracle.sql.CHAR` のバイトをそのまま送り、`getBytes` で列のバイトを返します（実測、[根拠](evidence.md#jdbc-bytes)）。
  - 送る側（T0292）：ホスト変数のバイトを `run` と同じく送ります。AL32UTF8 の X'E38182FF' のように、その文字セットの文字でないバイトも送ります（T0323、tests/oracle/samecharset-bytes.cbl）。PL/SQL ブロックの中では、変わってしまうものと文字でないものは引き続き拒否します。
  - 受け取る側（T0314）：行と FETCH の CHAR、VARCHAR2、LONG の列、RETURNING の値、ブロックや CALL がバインド変数に返す値を、`run` と同じホスト変数に入れ、同じホスト変数（PIC N、数値）では拒否します。
  - バイトが分からないため引き続き拒否：行の CLOB や LOB READ で読む CLOB と、ブロックが返すホスト表の要素（どちらもドライバは文字で返す）と、文のテキストのコード（上記）。
  - Oracle Database Free でのテスト（`run`、コンパイル、Java）：tests/oracle/samecharset-bytes.cbl（AL32UTF8 で X'E38182FF' を SELECT、FETCH、RETURNING、ブロック、VARCHAR、切り捨てで受け取る）、samecharset-paths.cbl（WHERE CURRENT OF、EXEC SQL VAR の CHARF と STRING、Method 4、文字の CLOB）、samecharset-ansi.cbl（ANSI 記述子）、samecharset-fffd.cbl、samecharset-bytes-picn.cbl（各国語文字セットで `PIC N` へ。X'FF' は Oracle の変換どおり U+FFFD）、tests/oracle-refused/samecharset-number.cbl。samecharset-clob.cbl と samecharset-lobread.cbl（U+FFFD を持つ CLOB）は Java だけが拒否します。
- データベースの文字セットは NLS_DATABASE_PARAMETERS の NLS_CHARACTERSET で、CONNECT のたびに、セッションを設定するブロックの中で問い合わせます。
- テスト：`bytes_as_they_are_guid_372a5104` と `codes_which_do_not_come_back_as_they_are_guid_372a5104`（sql/nls.rs）、`pic_n_with_the_bytes_of_nls_lang_4_33`（sql.rs）、`the_connection_is_in_the_character_set_of_nls_lang_guid_372a5104`（sql/database.rs）、`a_user_name_or_password_which_is_not_ascii_dpi_common_create_params`（sql/oracle.rs）、`oracle_method_4` の JA16SJIS の名前（cobaltite-interp tests/sql/cases.rs）。AL32UTF8 の Oracle Database Free で：`texts_go_as_bytes_guid_372a5104` と `clobs_and_the_statement_cache`（sql/oracle.rs、JA16SJIS で接続するのでデータベースが変換）、tests/oracle/nls.cbl、samecharset-fffd.cbl（両側が AL32UTF8 で、U+FFFD はそのバイトで返る）、lobvarchar.cbl、nchar-plane16-picx.cbl と nchar-plane16-picn.cbl（NVARCHAR2 の U+100041）。
- 何も変換しない JA16SJIS のデータベース（`COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh`）でのテスト：tests/oracle-sjis（tests/oracle_sjis.rs）、インタプリタ、コンパイル後、Java（T0293）。インタプリタとコンパイル後はバイトを保持します。JA16SJIS は X'8790' と X'81E0' を同じ文字と読み、X'ED40' と X'FA5C' も同様です：
  - ホスト変数、ホスト表、RETURNING での戻り、SQL での格納による X'8790'、X'81E0'、X'ED40'、X'FA5C' は、格納しても取り出してもそのバイトのままです。
  - データベースのメッセージ（SQLERRMC、`CALL "SQLGLM"`）と ANSI 記述子の列名は X'8790' をそのまま持ちます。
  - PL/SQL ブロックはホスト変数のバイトを受け取ります。PL/SQL インタプリタでは拒否し、最初に変わるホスト変数を示します。
  - CLOB の列は例外です：データベースが変換するので、X'8790' はインタプリタとコンパイル後で X'81E0' として戻り、Java は取り出しを拒否します（実測。Globalization Support Guide 19「Programming with Unicode」は NCLOB について UCS-2 互換の形で保持すると書いています）。
  - Java はこれらのバイトを保てません：JDBC ドライバは JA16SJIS のデータベースでそれらを変換し、列を UTF-8 で返します（[根拠](evidence.md#jdbc-bytes)）。そのためそこでは Java はテキストを文字として送受信し（orai18n.jar の有無によらず）、`run` と異なる結果になるものを拒否します（T0323）。
    - PL/SQL ブロックや CALL のホスト変数やホスト表の X'8790' と X'ED40'。それぞれ X'81E0' と X'FA5C' として格納されてしまうためです。SQL 文では RAW として UTL_RAW.CAST_TO_VARCHAR2 に入れて送り（2000 バイトまで）、`run` と同じく格納されます（T0350、bind-8790、table-8790）。
    - エラーのメッセージのうち SQLERRMC や MSG-TEXT に入る部分、列名から来る ≒ や 纊 のような二つのコードを持つ文字。
    - ブロックが返すホスト表と CALL のすべてのテキスト、32767 バイトを超える LONG の列、スクロール可能なカーソルの LONG の列や CHAR、VARCHAR2、LONG、NUMBER 以外の型の列と並ぶ LONG の列、そのような列を持つカーソル変数。ドライバは文字としてしか返さず、末尾の第 1 バイトが跡を残さずに失われるためです（GUID-B53EF51C）。RETURNING とブロックがホスト変数に返す値はそのバイトとして受け取り（T0353、returning-4182、block-4182）、ほかの LONG の列とカーソル変数は DBMS_SQL で受け取ります（T0357、longcolumn-4182、curvar-4182、dbms-4182）。
  - Java でも、ホスト変数の X'81E0' と X'FA5C' は `run` と同じく格納します。U+2252 を持つ CLOB や NVARCHAR2 は Oracle の一つのコード X'81E0' で戻り、`run` と同じです（held-8790）。tests/oracle-sjis の各プログラムは Java で `run` と同じ動作をするか拒否されます（`<name>.java.out`）。

### Pro*COBOL のオプション

プログラムの動作を変える Pro*COBOL のオプションは、そのコマンド行と同じ形で指定します：`--precompiler-option MODE=ANSI`（繰り返し可）、または `cobaltite.toml` の `[source]` か `[[override]]` に `precompiler-options = ["MODE=ANSI"]`。どちらも `sql = "oracle"` のときだけです。そこの `pro-cobol = "8.0.5"` も同じで、`--strict` が SQL を検査するバージョンを選びます（`--sql oracle:8.0.5`、[compatibility.md](compatibility.md#プリコンパイラ) を参照）。コマンド行のものはプロジェクトのものの後に来ます。MODE は Table 14-1 のオプションを設定しますが、同じレベルかそれより後のレベルで指定されたものはそちらが優先されます（Pro\*COBOL Programmer's Guide 10.2、14-3）。何も指定しなければ MODE=ORACLE のとおりです。

`cobaltite.toml` でも、コマンド行と同じように `sql` にバージョンを書けます：`sql = "oracle:19"` は `sql = "oracle"` と `pro-cobol = "19"` を合わせたもので、`[source]` でも `[[override]]` でも使えます。

- バージョンは `--sql oracle:V` と同じです。それ以外は、使えるバージョンの一覧とともに拒否します。
- 隣の `pro-cobol` が別のバージョンなら、両者が食い違うので拒否します。
- 記述の `[database]` にある `kind = "oracle:23"` は別物で、サーバーのメジャーバージョンです。CONNECT がそれを検査します（[Pro\*COBOL のデータベース](#procobol-のデータベース) を参照）。

| オプション | 変わること |
|---|---|
| `MODE` | ORACLE、ANSI、ANSI14 または ANSI13（ISO、ISO14、ISO13 も可）。ほかのオプションを設定します（Table 14-1）。ANSI と ANSI14 では、状態変数が `SQLCODE`、`SQLSTATE`、SQLCA のどれになるかは、どれをどこで宣言したかにより Table 8-5（8-28）のとおりです。そこでサポートされない組み合わせは拒否されます。ANSI では、開いているカーソルは再び開かれず（5-11）、標識変数なしでテキストが切り詰められてもエラーになりません（5-5）。 |
| `CLOSE_ON_COMMIT` | YES：COMMIT と ROLLBACK が WITH HOLD のないカーソルをすべて閉じます（5-11、14-11）。 |
| `CWH_SQL99` | 11.2 からです。既定の YES では ROLLBACK が WITH HOLD のカーソルも閉じます。NO では 11.2 より前のすべてのリリースと同じく開いたままです（Programmer's Guide 11.2、What's New xxvii、E-18；26、Table 14-2、E.14）。COMMIT は変わりません。それより前のリリースでは拒否し、「command-line option」であるため（11.2、E-18）`EXEC ORACLE OPTION` でも拒否します。テスト `cwh_sql99_values`、`cwh_sql99_rollback_closes_held_cursor`。 |
| `DECLARE_SECTION` | YES：Declare Section の中の項目だけがホスト変数になります（2-15、14-13）。そのため SQL 文の名前はそれらの中だけで探します：Declare Section の外にある同じ名前の項目は、名前をあいまいにせず、ネストしたプログラムで外側のプログラムの GLOBAL 項目を隠すこともありません（2-17、2-18）。いくつかのホスト変数が持つ名前は拒否されます。Pro\*COBOL も PCB-00224 "Ambiguously referenced variable" で拒否します：`GROUP.ITEM` と修飾する必要があります（4-17、4-18。8.0.5 から 26 までのどのガイドも同じ）。デフォルトの NO では、すべての項目が対象です。 |
| `END_OF_FETCH` | 100 または 1403：行がないときの `SQLCODE`（14-14）。記述の `not-found` が優先されます。 |
| `DYNAMIC`、`TYPE_CODE` | ANSI：ANSI 動的 SQL の記述子のため（10-9）。 |
| `UNSAFE_NULL` | YES：標識変数がないとき、NULL はホスト変数をそのままにし、その内容は以後不明になります（5-4、14-30）。MODE=ORACLE のときだけです。 |
| `VARCHAR` | YES：レベル 49 の 2 項目からなる集団項目は VARCHAR です。既定の NO では 2 つのホスト変数です（4-21、14-31）。 |
| `ASSUME_SQLCODE` | YES：MODE=ANSI または ANSI14 では、`SQLCODE` は Declare Section の外でも状態変数で、宣言が必要です（Table 8-6、8-29）。DECLARE_SECTION=NO とは併用できません（8-28）。 |
| `DBMS` | V7 または V8：標識変数なしでテキストが切り詰められてもエラーになりません（7-4）。標識変数の表がないホスト表は拒否されます。8.0.5 版のガイドがそのとき ORA-01406 で止まると述べているからです（10-6）。 |
| `PICX` | 既定の CHARF は `PIC X` のホスト変数を末尾の空白ごと送り（空白だけのものも同じ）、データベースへはデータ項目と同じ大きさの CHAR として送ります。Oracle は CHAR とは空白を補って比較し、VARCHAR2 とは補わずに比較します（T0352）。ホスト表の要素も同じで、それぞれその大きさの CHAR として送られ、PL/SQL ブロックは CHAR の表として受け取ります（6-11、Table 6-1）。CONNECT のユーザー名とパスワードは末尾の空白なしです。PL/SQL ブロックはスカラーを空白ごと VARCHAR2 として受け取ります（todo.md）。VARCHAR2 は末尾の空白を取り除いて VARCHAR2 として送るので、空白だけのものは空のテキストになり、Oracle は NULL とします。VARCHAR2 では、`EXEC SQL VAR ... IS CHAR` は VARCHAR2（1）になり、末尾の空白を取り除きます。ANSI 動的 SQL での PIC X の型コードは 1 です（4-23、4-37、14-25）。ANSI 記述子の TYPE と SQLDA の BNDDVTYP は、PICX にかかわらずその値の送り方を決めます。VARCHAR2（1）は空白を取り除き、LONG（8）と CHARF（96）は残し、CHARF は CHAR として送られます（10-3、Table 11-2 on 11-12、`descriptor_texts_1_8_96_and_their_blanks_4_23`、tests/oracle `ansicharf`）。Java は CHAR を setFixedCHAR でバインドし、バイトをそのまま送るところ（setCHAR、または JA16SJIS のデータベースでの RAW）では文の中で `CHAR(n BYTE)` にキャストして同じく空白を補って比較させ、そこで CHAR の 2000 バイトを超えるものと、JA16SJIS の第 1 バイトだけで終わるもの（Oracle Free 23.26.4 はそのキャストでそれを捨てます）は拒否します（tests/oracle `samecharset-charf`、tests/oracle-sjis `charf-82a0`、`invalid-82`、`invalid-4182`）。どちらでも、回答は末尾の空白を除いた値で照合されます。 |
| `SELECT_ERROR` | NO：`SELECT ... INTO` が受け取れるより多くの行を見つけてもエラーになりません。ORDER BY があれば先頭の行を取り、なければどの行かは分からないので、回答には実際に得る行を書きます（14-27）。 |
| `COMMON_PARSER` | YES：コロンのないホスト変数は拒否されます（Programmer's Guide 11.2、14-33）。そこにあるほかの制限は、データベースにつながるプリコンパイラのもので、ここにはありません。 |
| `DEFINE` | `EXEC ORACLE IFDEF` の記号（2-18、14-14）で、`--define` と同じです。 |
| `NESTED` | NO：`EXEC SQL INCLUDE` による SQLCA、ORACA、SQLDA は GLOBAL になりません（2-17、14-23）。上を参照。 |
| `ORACA` | YES：ORACA が埋められます（8-17）。上を参照。`EXEC ORACLE OPTION` にも書けます。 |
| `THREADS` | YES：`ENABLE THREADS` を使え、各実行文は実行時コンテキストの `CONTEXT USE` の後になければなりません（12-5、14-29）。MODE のマイクロ・オプションではなく、デフォルトは NO です。 |
| `MEMFORPREFETCH` | `PREFETCH` と同じく結果は変わりません：OPEN が行を先に取り出すためのメモリーで、単一行の FETCH を速くするもので、既定値はありません（Programmer's Guide 12.2、14-35、14-36）。`EXEC ORACLE OPTION` にも書けます。12.1 からのオプションなので、それより前のリリース（`--sql oracle:11.2`）では拒否します。値は 0 から 4294967294 です（12.1 から 26 のオプションの表）。最後のものだけが有効です（26、14.3.1）。 |
| `PREFETCH` | 結果は変わりません：OPEN が行を先に取り出し、サーバーとの往復を減らすだけです（10.2、5-13；26、14.8.50）。`EXEC ORACLE OPTION` にも書けます。8.1.5 から 26 までのどのガイドも、そのために後の行のエラーが OPEN で報告されるとは述べていません。8.1.3 で入ったため（Programmer's Guide 9.2、xli；8.1.5、A-2）、8.0.5 と 1.8 では拒否します。値は 0 から 9999 です（8.1.5、5-20；10.2、5-13）。11.1 以降はスクロール可能カーソルの下の 2 つ目の節が 0 から 65535 とし（11.1、5-16；26、5.6.3）、1 つ目の節の 9999（11.1、5-13；26、5.5.9）と食い違います。オプションのページはどのガイドでも範囲を示さないため、10000 から 65535 は拒否します（テスト `prefetch_ranges_by_release`）。リリースがまだわからない `PREPROCESS(cobsql)` でも、どのリリースも拒否するため拒否します。最後のものだけが有効です（26、14.3.1）。 |
| `FORMAT`、`IRECLEN`、`ORECLEN` | Pro\*COBOL がソースの行を読む方法で、Cobaltite がそれを読む形式と一致しなければなりません。[COMP5 と FORMAT](#comp5-と-format) を参照してください。`EXEC ORACLE OPTION` には書けません。FORMAT=TERMINAL と COMP5 は拒否します。 |

UNSAFE_NULL=NO（デフォルト）のとき、標識変数のない NULL は文を SQLCODE -1405、SQLSTATE 22002 で終わらせます（14-30、7-4、7-7）。そのとき SQLERRMC には、`pro-cobol` のリリースの Oracle Database Error Messages にある ORA-01405 のテキストが入ります：8.0.5 から 19 では `ORA-01405: fetched column value is NULL`（8.0.5、15-112；19、72-58；10.1 から 11.2 のマニュアルにはこの項目がなく、その前後のマニュアルは一致しています）、26 では `ORA-01405: The fetched column returned a NULL value.`（その error help のページ）。1.8、20、21、23 では、SQLERRM を使うプログラムは拒否します：1.8、20、23 のこのマニュアルはここになく、21 のもの（72-59）は 21c の error help のページと食い違うためです。SQLERRD を使うプログラムも拒否します。失敗した文の後の SQLERRD(3) は未定義で、ホスト表についてはマニュアルが NULL の行を数えるかどうかを述べていないためです（8-9）。

リスト、メッセージ、生成されるコード、実行速度だけに関わるオプションは何もしません。第 14 章のほかのオプションは下の表のとおり 1 つずつ決め、拒否にはそれぞれ理由とページを付けます。マニュアルが同時に認めない値の組み合わせも拒否します。

- 8.0.5 から 26 までのガイドのどのオプション表にもない名前は拒否します（26、14.7、Table 14-2）。
- 名前の省略形は、それが表すオプションとして扱います。あいまいな省略形は、表しうる名前を示して拒否します：「You can abbreviate the names of options unless the abbreviation is ambiguous」（26、14.3；10.2、14-3）。
  - コマンド行、構成、`PREPROCESS(cobsql)`、`EXEC ORACLE OPTION` のどこでも同じです。
  - 省略形は 8.0.5 から 26 までのすべてのガイドのオプション名の中で解決するため、古いリリースでだけ一意になる省略形（11.1 より前の PIC は PICX）もあいまいとして拒否します。
  - テスト `option_abbreviations_by_14_3`、`cobsql_prefetch_range_and_abbreviations`、`inline_options_by_table_14_2`。
- YES か NO をとるオプションは、YES として TRUE と 1、NO として FALSE と 0 も受け付けます：「Some options take Boolean values, which you can represent with the strings YES or NO, TRUE or FALSE, or with the integer literals 1 or 0, respectively」（26、14.3；10.2、14-2）。
  - Precompilers 1.8（第 6 章「Precompiler Options」）と 8.0.5 から 26 までのどのガイドもそう書いているため、すべてのリリースで同じです。
  - コマンド行、構成、`PREPROCESS(cobsql)`、`EXEC ORACLE OPTION` のどこでも同じです。メッセージには YES か NO を示します。
  - 対象は `{YES | NO}` のオプションです（Table 14-2）。名前もとる OUTLINE と PLAN_BASELINE、数値のオプションは、与えられた値のままです。テスト `boolean_values_by_14_3`。
- 同じオプションを何度も指定したときは最後のものだけが有効で、その値だけを検査します（26、14.3.1）。PREFETCH と MEMFORPREFETCH も同じです（テスト `prefetch_checked_at_the_last_one_by_14_3_1`）。DEFINE と INCLUDE は例外で、出現ごとに記号またはフォルダーを一つ加えます（[INCLUDE](#procobol-include-option)）。
- `pro-cobol` より後のリリースのオプションは、そのリリースでは拒否します。
- ソースの `EXEC ORACLE OPTION` には、ページに「Cannot be entered inline」とないオプションを、何もしない場合に書けます（26、14.8）。ORACA はその位置で従います。SELECT_ERROR、DEFINE、空でない INCLUDE はそこでは拒否します。インラインのオプションはソースでその後にある文に効くためです（26、14.6；10.2、14-7）。
- メッセージは USERID をパスワードなしで示します。

| オプション | 受け付ける値 | 拒否とその理由 | 26、14.8 |
|---|---|---|---|
| `ERRORS`、`HOLD_CURSOR`、`LTYPE`、`MAXLITERAL`、`MAXOPENCURSORS`、`RELEASE_CURSOR`、`SQLCHECK`、`XREF` | それぞれのページの値：YES か NO、LTYPE は LONG、SHORT、NONE、MAXLITERAL と MAXOPENCURSORS は整数で、範囲はページにないので検査しない、SQLCHECK は SEMANTICS、FULL、SYNTAX、LIMITED で、1.8 と 8.0.5 は NONE も | ほかの値（19c、14.7、テスト `values_of_the_options_which_do_nothing`）。プログラム中で最初の EXEC SQL 文の後、または 2 回目の MAXLITERAL は厳格モードが報告する（[SQLCHECK](#procobol-の-sqlcheck)） | .16、.20、.29、.31、.32、.51、.54、.60 |
| `ASACC`、`LNAME`、`ONAME`、`PAGELEN`、`USERID` | 認められるどの値も | インライン | .1、.27、.36、.41、.58 |
| `LRECLEN` | 132 まで。80 未満は 80 として扱う | 132 超。「an error occurs」のため。インライン | .28 |
| `FIPS`、`LITDELIM` | YES、NO；APOST、QUOTE：フラガーは警告だけ、区切り文字は生成されるコードのもの | | .18、.26 |
| `FILE_ID`、`STMT_CACHE` | 0 から 65535 | 11.1 より前（11.1、14-18、14-34） | .17、.55 |
| `IMPLICIT_SVPT` | YES、NO：バッファー付き挿入にだけ効く | 11.1 より前 | .22 |
| `OUTLINE`、`OUTLNPREFIX` | NO、NONE。ほかの値は SQLCHECK=SEMANTICS か FULL のとき。SQL のファイルを書くだけのため | それがないときのほかの値。Pro\*COBOL がエラーにするため。11.1 より前。インラインでの NO と NONE 以外。インラインの SQLCHECK が効く位置を追わないため | .39、.40 |
| `RUNOUTLINE` | NO | YES。プリコンパイラーがデータベースで CREATE OUTLINE を実行するため | .52 |
| `PLAN_BASELINE`、`PLAN_PREFIX`、`PLAN_FIXED`、`PLAN_ENABLED`、`PLAN_RUN` | どの値も。SQLCHECK=FULL がなければ「are ignored」 | PLAN_BASELINE と SQLCHECK=FULL のある PLAN_RUN=YES。データベースで計画を実行するため。12.1 より前（12.1、14-31）。インラインの PLAN_RUN=YES。インラインの SQLCHECK が効く位置を追わないため | .44 から .48 |
| `AUTO_CONNECT` | NO | YES。最初の文で OPS$ とユーザー名でログオンするため。インライン | .3 |
| `CHARSET_PICX` | DB_CHARSET | NCHAR_CHARSET。各国語文字セットで変換するため。10.2 より前。インライン | .4 |
| `CHARSET_PICN` | NCHAR_CHARSET | DB_CHARSET。データベース文字セットで変換するため。10.2 より前。インライン | .5 |
| `DATE_FORMAT` | LOCAL | ISO、USA、EUR、JIS と書式モデル（Table 14-3）。インライン | .9 |
| `DB2_ARRAY` | NO | YES。DB2 の配列構文のため。11.1 より前 | .10 |
| `HOST` | COBOL | COB74。何が変わるかを述べるページがないため。プラットフォームの値。インライン | .21 |
| `MAX_ROW_INSERT` | 0 | 1 から 1000。バッファー付き挿入で、行のエラーが報告される位置が変わるため。11.1 より前 | .30 |
| `NLS_LOCAL` | NO | YES。SQLLIB が自分で空白を埋め、取り除くため。インライン | .35 |
| `PICN_ENDIAN` | BIG | OS。マシンのバイト順の UCS2 で、ここでは PIC N は AL16UTF16 のため。11.1 より前 | .42 |
| `INAME` | | 常に。ソースは Cobaltite に渡したもの | .23 |
| `INCLUDE` | 任意のフォルダー、出現ごとに一つ、空の値は何も加えない：`EXEC SQL INCLUDE` のフォルダー（[後述](#procobol-include-option)） | 括弧で囲んだリスト（Pro\*C/C++ の書き方）；空でないインライン | .24 |
| `CONFIG` | | 常に。そのファイルは読みません。中のオプションは `precompiler-options` として指定してください | .8 |

テスト：`listing_and_output_options_do_nothing`、`options_which_only_check_or_speed`、`default_values_accepted_others_refused`、`outline_and_plan_options`、`options_by_release`、`unknown_option_reason_names_its_page`（crates/cobaltite-rules/src/oracle.rs）と `inline_options_by_table_14_2`（sql/cases.rs。Java も実行します）。

MODE=ANSI14 では、マニュアルは 3-11 と 3-12 で COMMIT と ROLLBACK がすべてのカーソルを閉じるとし、Table 14-1 では CLOSE_ON_COMMIT を NO としています。そのため、そのようなカーソルは閉じている可能性があり、それに対する FETCH には記述での回答が必要です。

<a id="procobol-include-option"></a>

#### INCLUDE：EXEC SQL INCLUDE のフォルダー

INCLUDE= は `EXEC SQL INCLUDE` がメンバーを探すフォルダーを与えます。カレント フォルダーの後、標準ファイルの前です。`COPY` はそこを探しません。COPY はコンパイラのものだからです（Programmer's Guide 19c、14.7.24、GUID-FEDE115B；2.3.3.2、GUID-29FE45D4；26、14.8.24）。

- 順序：カレント フォルダー（プロジェクトではそのフォルダー、それ以外では Cobaltite を実行しているフォルダー）、INCLUDE= のフォルダーを指定順に、登録集のフォルダー（`-I`、プロジェクトのもの）、最後に内蔵の SQLCA、ORACA、SQLDA。"Pro\*COBOL searches first in the current directory, then in the directory named by path1, then in the directory named by path2, and finally in the directory for standard INCLUDE files"（GUID-FEDE115B）。
- この検索での登録集のフォルダーは Cobaltite の規則で、Pro\*COBOL のものではありません。そのページが挙げるのはカレント ディレクトリ、INCLUDE、標準ファイルだけです。INCLUDE= を受け付ける前から探しており、今も探します（テスト `pro_cobol_include_option_guid_fede115b_29fe45d4`）。
- コマンドライン（`--precompiler-option`）、`cobaltite.toml` とその `[[override]]` の `precompiler-options`、`PREPROCESS(cobsql)` の END-C と ENDP の間で受け付けます。省略形（`INC=`）も同じです。出現ごとにフォルダーを一つ加えます。最後のものだけが有効なほかのオプションとは違います。
- 空の値（`include=`）はフォルダーを加えません。相対フォルダーはカレント フォルダーを基準にします。"the syntax for specifying a directory path is system-specific" だからです（GUID-FEDE115B）。
- 拒否するもの（それぞれ理由付き）：
  - INCLUDE= が複数のレベル（構成とコマンドライン）にあるとき、読み方によって別のファイルが見つかる、またはどれかで見つからないメンバー。読み方は、フォルダーを足す（低いレベルが先）、足す（高いレベルが先）、最も高いレベルのフォルダーで置き換える、の三つです。ガイドが順序を定めるのはコマンドラインのフォルダーだけで、14.3.1 はコマンドラインが構成に優先するとしますが、INCLUDE= が構成に加わるのか置き換えるのかは述べていません。三つとも同じファイルなら受け付けます。
  - `INCLUDE=(path1,path2)`。Pro\*C/C++ のリストです（その Programmer's Guide 9.2、INCLUDE）。Pro\*COBOL は `INCLUDE=path` しか示していません。
  - 空でない `EXEC ORACLE OPTION (INCLUDE=...)`。Table 14-2 はインラインを認め、その後の `EXEC SQL INCLUDE` に効きますが、メンバーはオプションを読む前に取り込まれます。
- レベルについて調べたもの：[evidence.md](evidence.md#procobol-include-levels)。
- テスト：`include_option_guid_fede115b_29fe45d4`（crates/cobaltite-rules/src/oracle.rs）、`pro_cobol_include_option_guid_fede115b_29fe45d4`（apps/cobaltite-cli/tests/input.rs）、`inline_options_by_table_14_2`（sql/cases.rs）。

#### COMP5 と FORMAT

COMP5 はどちらの値でも、コマンドラインやプロジェクトのオプションでも `EXEC ORACLE OPTION` でも拒否します。マニュアルが名指ししない項目の USAGE を変え、NO の効果は書かれていないためです。調査記録は [evidence.md](evidence.md#procobol-comp5-format) にあります。

- 1.8 から 26 までのどの Programmer's Guide も、COMP5 をオプションの表に載せていません。「on byte-swapped platforms the option COMP5 governs the use of certain COMPUTATIONAL items」とだけ述べ、プラットフォームのマニュアルを参照させています（10.2、Table 14-2 の前の注、14-7、および A-2；26、GUID-AFBB4EE2 と GUID-1DC74BAF）。
- これを説明しているのは Windows 版の Getting Started だけで、ファイル `pcbcfg.cfg` の `COMP-5= yes | no`（8.1.6 では `comp5`）としてです（8.1.6 A73024-01、2-3；9.0.1 A90168-01、2-3；9.2 A96113-01、2-3；10.2 A96113-04、2-2；日本語版 E05651-01、`build.htm#sthref64`）。
- YES：「All COMP data items (if they are potential host variables) are converted to COMP-5」とあり、プリコンパイラが生成する項目も COMP-5 になります。これはバイト順序と、その項目に入る値の範囲を変え、REDEFINES、集団項目の転記、ファイルに現れます。どの項目が「potential host variables」なのかを述べるマニュアルはありません。
- NO：「The precompiler ignores COMP-5 host variables」、「Precompiled files generally do not run on Intel platforms」とあります。これでは、そのようなプログラムがどう動くのかがわかりません。
- 26 からは、COMP5 は「is not supported on SPARC Solaris 64 bit Computers」（GUID-AFBB4EE2）、「The COMP5 precompiler option is not available on SPARC Solaris 64 bit computers」（GUID-2A80FF01）です。
- まだテストしていないこと：ここで SQLDA にこのオプションが要るかどうか。SQLDA のフィールドは名前で探し、それぞれの USAGE で読むので、`sqlda5.cob`（COMP-5）と `sqlda.cob`（COMP）は同じ値になるはずですが、これを固定するテストはまだありません。

FORMAT は Pro\*COBOL がソースを読む形式で、Cobaltite がそれを読む形式（`--format` または `[source]` の `format`）と一致しなければなりません。Cobaltite はソースを一度だけ読むためです。Pro\*COBOL が別の形で読む行を含むプログラムは実行しません。

- `run`、`compile`、`java`、`sql`、`ir` はそれを拒否し、そのような最初の行と、ほかに何行あるかを示します。
- `check`、`lint` などのほかのコマンドは何も実行せず、指定された形式でソースを読みます。
- ソースの行と `EXEC SQL INCLUDE` のメンバーの行を検査します。メンバーの中のメンバーも同じです。「each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement」（26、2.3.3、GUID-807D6563；10.2、2-15）であり、FORMAT と IRECLEN はプログラム中で指定できないので、入力全体に効きます。拒否するときはメンバー名と行番号を示します（テスト `pro_cobol_line_rules_in_include_members`）。
- COPY の登録集の行は、メンバーの中でも FORMAT と IRECLEN について検査しません。「Copy statements are not parsed by Pro\*COBOL」（26、2.2.8、GUID-0499C071；10.2、2-10）だからです。Pro\*COBOL がそこから読む必要のあるもの、つまり EXEC SQL のブロックやホスト変数は、代わりに拒否します（下記）。

<a id="procobol-exec-sql-in-copy"></a>

COPY の登録集にある `EXEC SQL`（または ORACLE、TOOLS、IAF）のブロックは拒否します。`EXEC SQL INCLUDE` のメンバーの中の COPY の登録集でも同じです。Pro\*COBOL はそれを読まないので、プリコンパイルも展開もされず、そのまま COBOL コンパイラに渡ってしまいます。`run`、`compile`、`java`、`sql` と `ir` は登録集とブロックが始まる行を示します（テスト `pro_cobol_exec_sql_in_a_copybook_of_copy`）。

- 9.0 から 26：「Copy statements are not parsed by Pro\*COBOL. Therefore, files included with the COPY command should not contain definitions of Host variables or contain embedded SQL statements. Instead, use the INCLUDE precompiler statement」（26、2.2.8、GUID-0499C071；9.0 と 9.2、2-14；10.2 と 11.1、2-10；12.2 から 23、2-11）。
- 8.1.5 と 8.1.6：「Copy statements are not supported by Pro\*COBOL. Instead, use the INCLUDE precompiler statement」（8.1.6、2-14）。
- 8.0.5：「If a file contains embedded SQL, you must INCLUDE it because only INCLUDEd files are precompiled」（8.0.5、INCLUDE Statements、2-12）。
- `EXEC SQL INCLUDE` のメンバーの中の `EXEC SQL` は実行します。EXEC SQL をコメントやリテラルの中にだけ書いた登録集も実行します。`--sql oracle` がなければ何も変わりません。登録集の中でコンパイルされない `$IF` の分岐にあるブロックは拒否しません。コンパイラがそこで捨てるからです。
- Micro Focus の `PREPROCESS(cobsql)` のあるプログラムは Pro\*COBOL のプログラムとして実行します。[COBSQL](compatibility.md#cobsql-of-micro-focus) が挙げる拒否は除きます。
- 記述項が COPY の登録集にあるホスト変数は、SQL 文が使うところで拒否します。同じ文がそこでの「definitions of Host variables」を禁じているからです。標識変数、登録集からの項を含む集団項目、メンバーの中の登録集でも同じで、DECLARE_SECTION=YES でも NO でも変わりません。プリコンパイラはどちらでもその記述項を読まないからです。メッセージは登録集と記述項の行を示します。どの SQL 文も使わない登録集の項目はコンパイラのものです（テスト `pro_cobol_host_variables_in_a_copybook_of_copy`）。
- 同じ理由で、名前が見つかったプログラム（その名前を持つ最も内側のプログラム）の中では、COPY の登録集にある項目は Pro\*COBOL にとってホスト変数名をあいまいにしません。ただし選ばれた記述項は、Pro\*COBOL が生成するコードの中で COBOL コンパイラにとっても一意でなければなりません。生成コードはホスト変数を `CALL "SQLADR" USING item IN group ...` として渡し、解析した集団項目で修飾します（README のバグ 634854、693570、631374。[evidence.md](evidence.md#procobol-areas-tabs-host-whenever)）。コンパイラはほかの記述項にない修飾の組を求めます（Object COBOL 4.1、2.6.5.1；Enterprise Developer 2.1、HRLHLHCLANU045F001）。テスト `host_name_in_source_group_with_copy_twins_passes`、`host_name_level01_with_copy_twins_is_refused`、`host_name_group_outside_declare_section_is_not_a_qualifier`、`pro_cobol_host_variables_in_a_copybook_of_copy`：
  - プログラムか `EXEC SQL INCLUDE` のメンバーにある記述項が一つで、Pro\*COBOL が読む集団項目の下にあり、その名前で COPY のものを含むすべての記述項に対して一意になる（`G-PROG.H` と `G-COPY.H`）：実行します；
  - 登録集に同名の項目がある 01 レベルの項目、Pro\*COBOL に集団項目が見えない項目（登録集にある、または DECLARE_SECTION=YES か MODE=ANSI で宣言節の外にある）、集団項目で一意にならない項目：修飾の規則を示して拒否します；
  - Pro\*COBOL が読む記述項が二つ：あいまい、PCB-00224（Error Messages 9.2、A96525-01、p. 43-9）；
  - 登録集にしかない：上のとおり拒否します。入れ子のプログラムでは、外側のプログラムの GLOBAL 項目はその代わりになりません。DECLARE_SECTION=YES で宣言節に登録集の記述項しかない場合も拒否します。
  - 二つの推論で、どのページにも書かれていません：01 レベルの項目は修飾なしで生成される（例は集団項目しか示していない）、COPY の登録集にある集団項目は修飾の連なりに入らない（GUID-0499C071 から。宣言節の外の集団項目についてはバグ 634854 が同じことを示す）。

| 値 | マニュアル | Cobaltite の扱い |
|---|---|---|
| `ANSI`（既定値） | 1 から 6 桁目は一連番号、7 桁目は標識領域、A 領域は 8 から 11 桁目、B 領域は 12 から 72 桁目（26、Coding Areas、GUID-776F3ADD；10.2、2-8）。8.0.5 には「You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)」ともあります（Programmer's Guide 8.0.5、3-2）。後のガイドは括弧内を削り、73 から 80 桁目には触れません | FIXED 形式だけを受け付けます。FIXED のプログラム本文も 72 桁目で終わります。73 から 80 桁目は 8.0.5 のとおり無視します。後のガイドが触れない点は古いガイドに従うためです。FIXED 形式もこれらの桁を除くため、何も知らせません（そこのテキストを示す lint 規則は todo.md に未着手として載せています）。FORMAT を指定しない場合も同じです（ユーザーが 2026-12-22 に決定）。FREE、VARIABLE、TANDEM 形式で読む行は拒否します。Micro Focus の `$SET SOURCEFORMAT` の後の行も同じです |
| `TERMINAL` | 1.8 と 8.0.5：1 から 6 桁目は「are dropped」（8.0.5 では「are omitted」）、「making column 7 the leftmost column」（Pro\*COBOL Supplement 1.8、A42524-1、第 1 章 Coding Area；Programmer's Guide 8.0.5、3-2）。8.1.5 から 26：「COBOL statements can begin in column 1 (the left-most column), or column 1 can be the indicator area」（8.1.5、2-12；26、GUID-776F3ADD） | 拒否します。リリースによって説明が 2 通りあり、Cobaltite は TERMINAL 形式を読まないためです（[compatibility.md](compatibility.md) を参照） |
| `VARIABLE` | 11.1 から（11.1、14-17；26、GUID-B054DAC4）。「Pro\*Cobol now supports B area length up to 253 when a Pro\*Cobol application is precompiled with the FORMAT=VARIABLE IRECLEN=300 options」（26、5.7 Flexible B Area Length、GUID-B871F7A4；11.1、5-16）。VARIABLE だけのときの行の長さは書かれていないので、行の長さは IRECLEN です | VARIABLE 形式です。形式を指定しない場合はこれにし、ほかの形式で読む行は拒否します。11.1 より前のリリースでは拒否します（`--sql oracle:10.2`）。1 行は IRECLEN 桁、既定値で 80 桁です |

FORMAT がなければ ANSI が適用されます。マニュアルがそれを既定値としているためです（26、GUID-B054DAC4；10.2、14-16）。ユーザーが 2026-12-22 にそう決めました。

<a id="procobol-ireclen"></a>

IRECLEN は入力行の長さで、ガイドの記述どおりに受け付けます。ORECLEN は出力行の長さで、ここではほかに何も変えないので、下の検査にだけ使います。

| | マニュアル | Cobaltite の扱い |
|---|---|---|
| 構文と既定値 | `IRECLEN=integer`、既定値 80、「Specifies the record length of the input file」（8.0.5、7-25；9.2、14-25；10.2、14-19；11.1、14-20；26、14.8.25、GUID-251BA944；Programmer's Guide to the Oracle Precompilers 1.8、A42525-1、第 6 章） | 指定しなければ 80 |
| インライン | 「Cannot be entered inline」（同じページ。ORECLEN は 10.2、14-24 と 26、GUID-0CB1B401） | IRECLEN、ORECLEN、FORMAT は `EXEC ORACLE OPTION` では拒否します |
| 値 | 「The maximum value allowed is system-dependent」：最大値を示すページはありません | 任意の正の整数 |
| ORECLEN との関係 | 「The value you specify for IRECLEN should not exceed the value of ORECLEN」（同じページ）。ORECLEN の既定値は 80（26、GUID-0CB1B401） | IRECLEN が ORECLEN より大きければ拒否します（ユーザーが 2026-12-22 に決定）。FORMAT=VARIABLE の例は ORECLEN なしで IRECLEN=300 を指定しており（26、GUID-B871F7A4）、これと矛盾します。ここでは ORECLEN=300 以上が必要です |

- IRECLEN 桁より後のテキストは拒否します。Pro\*COBOL がそれをどう扱うかを書いたページがないためです。FORMAT=ANSI で既定値 80 なら、行の 73 から 80 桁目は見出し領域で、その後にテキストは置けません。
- タブの後のテキストが何桁目になるかを書いたページはないため、EXEC SQL のブロックの行にタブがあれば拒否します。Micro Focus がそれを空白にした後でも、空白一つだけになった場合も含めて同じです。ブロック内のコメント行の 7 桁目より後のタブは受け付けます。そこのテキストはすべてコメントだからです（[後述](#procobol-block-area-ends)）。
- 桁、IRECLEN、ORECLEN は、ソースを読むエンコーディング（`--encoding`）のバイトで数えます。ユーザーが 2026-12-22 に決めました。根拠は間接的で、入力行についてそう書いたページはありません（[evidence.md](evidence.md#procobol-multibyte-columns)）：
  - バグ 265143 と 606918（8.0.5 と 10.1 の README）は、生成する行をバイトで切ります：「72 *bytes* not columns」；
  - Pro\*C はソースを NLS_LANG の文字セットのバイトとして読みます（COMP_CHARSET、Pro\*C/C++ 9.2）；
  - コーディング領域は「can be overridden by your compiler's rules」（26、GUID-776F3ADD）。
- そのため Shift_JIS や EUC の行は、バイト数が収まれば実行します。テキストはバイトで IRECLEN 桁までです。Cobaltite もこうしたソースをバイトで読むので（[ソースのエンコーディング](#ソースのエンコーディング)）、EUC の半角カタカナは 2 桁になり、ブロック内でその後のテキストが 73 桁目から 80 桁目に移って無視されることがあります。同じ行は Shift_JIS では B 領域に残ります（テスト `pro_cobol_columns_of_euc_and_shift_jis`、[evidence.md](evidence.md#euc-halfwidth-kana-columns)）。
- 72 桁目と 73 桁目にまたがる全角文字や Shift_JIS の § のように、ブロックの行で 6/7、7/8、72/73 桁の境目をまたぐ文字は、Pro\*COBOL がどの領域に入れるかをどのガイドも書いていないので拒否します（拒否しない場合は[コメント行と領域の境目](#procobol-block-area-ends)を参照）。バイト数のわからない文字（文字にならないバイトを表す U+FFFD や、Shift_JIS の U+FFE8 から U+FFEE のようにそのエンコーディングにない文字）は、後のテキストの桁がわからないため、どの行でも拒否します。
- UTF-8 として読むソースは、11.1 からコメントも含めて ASCII だけです：「Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code」（11.1、B28428-03、4-30；26、GUID-E8EED541）。バージョンのない kind もこの規則です。11.1 より前（`oracle:10.2` 以前）では、UTF-8 の行もほかのエンコーディングと同じくバイトで数えます。ただし、データベースに送る SQL 文のテキストに ASCII 以外の文字があり NLS_LANG が UTF8 か AL32UTF8 のときは、これらのリリースでも拒否します。10.2 以前のマニュアルにはこのページがなく、Pro\*COBOL が何を送るか分からないため、Cobaltite は分からないものを拒否します（design.md、[データベースと同じ文字セット](#データベースと同じ文字セット)、テスト `static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`）。Cobaltite も Pro\*COBOL のソースを UTF-8 のバイトで桁を数えて読むので、拒否するのは IRECLEN より後のテキストと、ブロックの領域の終わりをまたぐ文字だけです。
- `format` のないプロジェクトでは、FORMAT=VARIABLE は各ファイル自身の `sql` とオプション（`--precompiler-option` を含む）で形式を決めます。ほかのプリコンパイラや FORMAT=VARIABLE のないオプションでは `[source]` の形式のままです。
- VARIABLE の 253 桁は「with the FORMAT=VARIABLE IRECLEN=300 options」のときだけ成り立ちます。Cobaltite 自身の VARIABLE 形式は 250 桁目までで（[compatibility.md](compatibility.md) を参照）、この限界は Oracle のどのページにも基づきません。IRECLEN がそれより大きいとき、250 桁目より後のテキストはこの限界によって拒否します。
- FORMAT のページは残りをプラットフォームに任せています：「The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler.」
- テスト：`comp5_is_refused`、`format_values`、`ireclen_values`、`input_line_problems_by_format_and_ireclen`、`input_line_problems_by_counting`（crates/cobaltite-rules）、`oracle_options`（crates/cobaltite-interp/tests/sql）、`pro_cobol_format_and_ireclen`、`pro_cobol_line_rules_in_include_members`（apps/cobaltite-cli/tests/input.rs）、`pro_cobol_format_variable`（crates/cobaltite-project）。

<a id="procobol-block-area-ends"></a>

EXEC SQL のブロックで Pro\*COBOL が読む内容を変える領域の境目は、6/7、7/8、72/73 の三つだけです。コメント行は 7 桁目より後を検査せず、SQL のコメントの中で 72/73 をまたぐ文字はそのまま読みます（[evidence.md](evidence.md#procobol-areas-tabs-host-whenever)）。

- **11/12、A 領域の終わり。** 検査しません。EXEC SQL は B 領域「columns 12 through 72」に置きます（26、Coding Areas、GUID-776F3ADD；19c、2.2.4、2-10）が、A 領域についての唯一のメッセージはキーワードの始まる位置だけを扱います：「PCB-00403 EXEC statement cannot begin in Area A」（Error Messages 9.2、A96525-01、p. 43-19；11.2、E17766-03、p. 108-15）。マルチバイト文字が EXEC の E になることはないので、どちらの領域でも同じに読まれます。
- **コメント行。** ブロック内で 7 桁目（バイトで数える）が `*` の行は、領域の境目も 7 桁目より後のタブも検査しません：「COBOL comment lines start with an asterisk (*) in the indicator area」（26、Comments、GUID-EA15DD4C；19c、2.2.6、2-10）。そのテキストはすべてコメントです。7 桁目より前のタブは標識領域を動かすので、従来どおり拒否します。7 桁目が `/` の行は SQL のテキストとして検査します。そのページはアスタリスクしか挙げていないからです。
- **SQL のコメント。** SQL のコメントの中で 72/73 をまたぐ文字は読みます。その行がリテラルの外で `--` か `*>` で始めたコメント、または `/* ... */` の中で、ブロックの前の行で始まったものも含みます。Pro\*COBOL がどのバイトを残してもコメントに意味はないからです（「columns 73 through 80 are ignored」、8.0.5、3-2）。コメントを始めたり終えたりするのは 8 から 72 桁目だけです。リテラルが次の行に続くのは継続行で、その引用符からだけです（26、Continuation Lines、GUID-11119814；19c、2.2.7、2-10）。Cobaltite もそう読みます。END-EXEC の後は COBOL のテキストなので（「END-EXEC.    -- illegal Comment」、GUID-EA15DD4C）、そこではコメントと見なしません。
- **拒否のまま：** どの行でも 6/7 または 7/8 をまたぐ文字。リテラルの中、語の中（`:A--B` のような語の中の `--` はコメントを始めません）、END-EXEC の後で 72/73 をまたぐ文字。
- **COBOL 側。** Pro\*COBOL はコンパイラがソースを読む前にブロックの行をコメントにするので、コンパイラのための桁の検査（[ソースのエンコーディング](#ソースのエンコーディング)）は、固定形式のブロックの行で領域の境目をまたぐ文字を上の規則に任せます。こうした行の規則は一つなので、二つの検査が食い違うことはありません。
- テスト：`pro_cobol_comment_lines_of_a_block_have_no_area_check`、`pro_cobol_multibyte_across_72_in_an_sql_comment_is_read`、`pro_cobol_sql_comments_over_lines_of_a_block`（crates/cobaltite-rules）、`pro_cobol_comment_lines_of_a_block_are_read`（apps/cobaltite-cli/tests/input.rs、`run` を通して）。

### Pro\*COBOL のデータベース

`[database]` は、Pro\*COBOL（`--sql oracle`）の文をどの Oracle Database に渡すか、PL/SQL のブロックを何が実行するかを指定します：

```toml
[database]
kind = "oracle:23"                    # "oracle"、またはサーバーのメジャー・バージョン付き
connect = "//localhost:1521/FREEPDB1" # USING のない CONNECT の接続先
plsql = "database"                    # "database"、"interpreter" または "mock"
```

- `kind` は `"oracle"`、または `"oracle:"` とメジャー・バージョンで、たとえば `"oracle:23"` です。Oracle AI Database 26ai はリリース 23.26 で、メジャー・バージョンは 23 です。
  - バージョンがあれば、`CONNECT` がサーバーのメジャー・バージョンを確かめ、違えば両方のバージョンをメッセージに示して拒否します。
- `connect` があれば、文はデータベースが実行します。
  - プログラムの `CONNECT ... USING` が `connect` より優先します。
  - 旧名 `default` はエラーで、`connect` を使うようメッセージが示します。
- `connect` がなければ、ファイルの答え（`[[sql]]`、`other-sql`）がデータベースの代わりになり、答えのない文は拒否します。
- `plsql` は PL/SQL のブロックを何が実行するかを指定します：
  - `"database"`、`connect` があるときの既定値：データベース。`connect` がなければ拒否します。
  - `"interpreter"`：Cobaltite 自身のインタープリター。[PL/SQL インタープリター](#plsql-インタープリター)を参照。
  - `"mock"`、`connect` がないときの既定値：ファイルの答え。
- `connect` があるとき、ファイルに `[[sql]]` と `other-sql` は書けません。ただし `plsql = "mock"` では書けて、ブロックに答えます。
- `[database.session]` は、データベースがないときのインタープリターに USER、UID、SYS_CONTEXT('USERENV', ...) の値を与えます。`plsql = "interpreter"` が必要で、`connect` と一緒に書くとエラーです。[PL/SQL インタープリター](#plsql-インタープリター)を参照。
- テスト：`a_description_with_a_database`（crates/cobaltite-description）、`a_database_for_pro_cobol`（crates/cobaltite-interp/tests/sql）、Oracle Database Free で実行する `the_version_of_kind_is_that_of_the_server`。

`CONNECT :USR IDENTIFIED BY :PWD [USING :DB]`、または `user/password` を持つ `CONNECT :USR-PWD` は、プログラムが書いたとおりに接続します。データベースは各文のテキストを受け取り、ホスト変数はバインド変数になります。数値項目は `NUMBER`、それ以外はテキストで、標識が負なら NULL です。データベースが返したものは、答えと同じようにホスト変数、SQLCA、`SQLSTATE` に入ります。エラー `ORA-n` は `SQLCODE` `-n` になり、そのメッセージを持ち、`SQLSTATE` は Programmer's Guide の表 8-4 によります。

データベースに送るものは記録できます。環境変数 `COBALTITE_DATABASE_LOG` がファイルを示すと、`run` とコンパイルしたプログラムは呼び出しごとに JSON を 1 行書きます。たとえば `["execute","UPDATE T SET N = :1",[["5","Number"]]]` で、テキスト、各バインド変数の値（NULL は null）、送る型（`Text`（VARCHAR2）、`Number`、`Date`、`Boolean`、`Raw`（RAW。バイトの 16 進文字）、および LOB のロケータでは `Blob`、`Clob`、`Nclob`、`Bfile`）です。JDBC による Java の翻訳は、システム・プロパティ `cobaltite.database.log` で同じ行を書きます（[java.md](java.md#jdbc-によるデータベース)）。

ログにはデータベースが受け取るバイトを書きます。ASCII のテキストは JSON 文字列、それ以外のテキスト（文、値、ホスト表の要素、CLOB の断片）は `["bytes","<hex>"]` で、接続の文字セットである NLS_LANG の文字セット（ないときは UTF-8）でのバイトです。たとえば JA16SJIS の X'8790' は `["bytes","8790"]` です（Pro*COBOL Programmer's Guide 12.2、4-33。Globalization Support Guide 19、GUID-372A5104）。NCLOB のテキストは UTF-8 で送るので JSON 文字列です。`plsql = "interpreter"` のときのログは、UTF-8 で接続するインタプリタの内部接続のものなので、テキストは UTF-8 のバイトです。

- `OPEN` は問合せを実行しますが、行は取り出しません。その後の各 `FETCH` が自分の行を取り出します。そのため、ある行のエラーはその行の `FETCH` で返り、選択リストの `NEXTVAL` は取り出された行についてだけ評価されます。`SQLERRD(3)` はそれまでに取り出した行数です。
- 日付・時刻・間隔・LOB・RAW・BOOLEAN の列は、文字ホスト変数に入るときにデータベースが変換します。Pro\*COBOL が文字ホスト変数に対して行う変換と同じです：
  - `DATE`、`TIMESTAMP`、`TIMESTAMP WITH TIME ZONE`、間隔は、セッションの形式のテキストです：`NLS_DATE_FORMAT`、`NLS_TIMESTAMP_FORMAT`、`NLS_TIMESTAMP_TZ_FORMAT`（Pro\*COBOL Programmer's Guide 10.2 の 4-36「Explicit Control Over DATE String Format」、23 の 4.12）。文字ホスト変数を `DATE` 列に入れるときも、データベースが同じ形式で変換します（10.2、4-36）。
  - `CLOB` と `NCLOB` はそのテキスト全体です（SQL Language Reference 23、Table 2-9）。ほかのテキストと同じくホスト変数に合わせて切られ、標識変数にはその長さが入ります（G 4-19）。5000 文字の CLOB に Oracle Free は 5000 を返しました。
  - `RAW` と `LONG RAW` は 16 進の文字になります。`RAWTOHEX` が返すものと同じです（Pro\*COBOL Programmer's Guide 23、4.13.5）。
  - `BLOB` には文字への変換がなく（Table 2-9）、データベースは ORA-00932 を返します。
  - Oracle 23 の `BOOLEAN` は `PIC 9` には 1 か 0、`PIC X` には `TRUE` か `FALSE` になります（23、5.4）。
  - テスト：apps/cobaltite-cli/tests/oracle/datetime.cbl。
- 各接続はそれぞれのセッションで、トランザクションと NLS の設定を別に持ちます：既定の接続と、各実行時コンテキストでの `AT` の名前ごとの接続です（G 3-3 から 3-6、12-7）。
  - `AT name CONNECT ...`、`CONNECT ... AT name USING ...`、`AT :host` は、その名前の接続に接続し、それを使います（3-3 から 3-5、E-12）。`AT` のホスト変数は名前を与えるもので、バインド変数ではありません。
  - `OPEN`、`FETCH`、`CLOSE` は、そのカーソルの `DECLARE` の接続で実行します（3-5）。
  - `COMMIT`、`ROLLBACK`、`RELEASE` は自分の接続のトランザクションを終えます。`RELEASE` はその接続だけを終えます。
  - ない接続や終わった接続での文は、最初の `CONNECT` の前の文と同じく ORA-01012「not logged on」になります。
  - `CONTEXT USE :c` の後の文はその実行時コンテキストの接続を使い、あるコンテキストのカーソルは別のコンテキストのものではありません（12-7）。
  - テスト：apps/cobaltite-cli/tests/oracle/at.cbl。
- `SCROLL` を宣言したカーソルは OCI のスクロール可能カーソルです（Pro\*COBOL Programmer's Guide 23、5.6.1.3）。
  - `FIRST`、`PRIOR`、`NEXT`、`LAST`、`CURRENT`、`ABSOLUTE n`、`RELATIVE n` 付きの `FETCH` は、カーソルをその行へ移動してその行を取り出します。行番号は 1 から始まり、`CURRENT` は `RELATIVE 0` です（OCI Programmer's Guide 19c の「About Using Scrollable Cursors in OCI」、OCIStmtFetch2）。`BEFORE` と `AFTER` は Db2 のもので、拒否します。
  - 行を取り出さない `FETCH` は NOT FOUND です：+1403、MODE=ANSI、ANSI14、ANSI13 では +100。Oracle Database Free は `ABSOLUTE 0` と `ABSOLUTE -1` にも NOT FOUND を返します。
  - `SQLERRD(3)` は `OPEN` 以来そのカーソルが取り出した最大の行番号です（同じ実行時ライブラリの Pro\*C/C++ Programmer's Guide 19c、8.4.4）。
  - 行を越える `FETCH` の後のカーソルの位置は、応答でもデータベースでも拒否します。どのマニュアルも述べていないからです。ODPI-C を通して Oracle Free は、5 行を越える `NEXT` の後、`CURRENT` に NOT FOUND、`PRIOR` に 4 行目を返しましたが、それは ODPI-C 自身の数え方（`dpiStmt_scroll`）で、Oracle のものではありません。調べたが記述がなかったもの：OCI Programmer's Guide 19c の `OCIStmtFetch2`、Pro\*C/C++ Programmer's Guide 19c の 6.6.1.3、8.4.4、Pro\*COBOL Programmer's Guide 8.1.5 から 26 の 23、5.6.1.3。位置に依存しない `FETCH`（`FIRST`、`LAST`、`ABSOLUTE`）はそのまま行います。
  - テスト：apps/cobaltite-cli/tests/oracle/scroll.cbl と oracle-refused/scroll-beyond.cbl。
- 行を一つも処理しない文：
  - 行を一つも処理しない `UPDATE` と `DELETE` は NOT FOUND です：+1403、MODE=ANSI、ANSI14、ANSI13 では +100（G 8-7、8-15）。静的 SQL でも動的 SQL でも同じです。
  - 行を一つも挿入しない `INSERT` は、MODE=ANSI、ANSI14、ANSI13 では +100（8-7）、MODE=ORACLE では正常終了です。
  - 行を一つも処理しない `MERGE` は正常終了です。マニュアルに `MERGE` はありません。
- `RETURNING` または `RETURN ... INTO` 付きの `INSERT`、`UPDATE`、`DELETE` は、データベースが返す値を `INTO` のホスト変数に入れます。`SELECT ... INTO` が行を受け取るのと同じです（G 5-7、E-24、E-42、E-65）。
  - NULL は標識変数を -1 にします。
  - 行がなければホスト変数はそのままで、`UPDATE` と `DELETE` は NOT FOUND です。
  - 2 行以上は、応答でもデータベースでも拒否します。そのとき表でないホスト変数が何を受け取るかは、サーバーではなく Pro*COBOL の実行時ライブラリ SQLLIB が決めます：サーバーはすべての行を返し、ODPI-C はエラーなしにすべてを受け取ります。調べたが記述がなかったもの：
    - Programmer's Guide 8.1.5 から 26 の「DML Returning Clause」（10.2 の 5-7、23 の 5.3.3）。8.0.5 には RETURNING がありません。
    - 付録 E の DELETE、INSERT、UPDATE（10.2 の E-24、E-42、E-65）。
    - SQL Language Reference 23 の returning_clause。複数行ではバインド配列を使います。
    - 同じ実行時ライブラリの Pro*C/C++ Programmer's Guide：19c（6.4）と 23ai の「The DML Returning Clause」。複数行について述べているのは ANSI 動的 SQL だけです。8.0、8.1.5、9.2、19c の「Host Arrays」。
    - SELECT_ERROR、SQL-02112、ORA-01422（Pro*COBOL と Pro*C の Guide、Error Messages 8.0.5 から 21）：どれも `SELECT ... INTO` だけについてです。
    - Programmer's Guide to the Oracle Precompilers 1.8 と Pro*COBOL Supplement 1.8：RETURNING がありません。
    - OCI Programmer's Guide 9.2 と 19c の「Array Interface for DML RETURNING Statements」：1 行のバッファが複数行を受けると OCI_SUCCESS_WITH_INFO で、DML は完了しています。SQLLIB がそれを伝えるか、ホスト変数にどの行が残るかは、どのページも述べていません。
- `CURRENT OF` はカーソルが最後に取り出した行です（G 4-6、5-12）。
  - `CURRENT OF` が指すカーソルに `FOR UPDATE` がなければ、Pro*COBOL と同じく付け加えます（3-16）。その問合せは各行の ROWID も一緒に返します。
  - `COMMIT` や `ROLLBACK` の後の `FOR UPDATE` カーソルからの `FETCH` は、データベースが返すものです：ORA-01002「fetch out of sequence」（3-16）。
  - 開いていないカーソルや現在の行がないカーソルへの `CURRENT OF` は、SQL-02118「Invalid row for a WHERE CURRENT OF operation」、SQLSTATE 24000 で、行を変更しません。まだ `FETCH` していないか、直前の `FETCH` で行が見つからなかったとき、カーソルに現在の行はありません。マニュアルは「results in an error and processes no rows」とだけ述べています（5-12）。コードは Database Error Messages、SQLSTATE は Table 8-4 によります。
  - 複数の表のカーソル（結合、表の並び、`UNION`）への `CURRENT OF` は、応答でもデータベースでも許されません：「You cannot use the CURRENT OF clause with a cursor declared with a join」（5-12）。テスト：apps/cobaltite-cli/tests/oracle-refused。
- `SELECT ... INTO` は受け取れる数より 1 行多く取り出します。0 行なら「見つからない」、2 行なら `-2112` と `21000`（表 8-4 の SQL-02112）、`SELECT_ERROR=NO` なら最初の行です。
- PL/SQL ブロック（`EXECUTE BEGIN ... END; END-EXEC`）と `CALL` は、ホスト変数に代入した値を返します。ブロックの中では、1 つのホスト変数はどこにあっても 1 つのバインド変数です。`CALL` は SQL の CALL で、そのままデータベースに渡します（G E-9）。そのため存在しない名前は ORA-06576 になります。`INTO` があれば、関数が返す値は問合せの行と同じようにそのホスト変数に入ります。NULL も同じです（6-16）。
- `COMMIT`、`ROLLBACK`、`RELEASE` はトランザクションと接続を終えます。`COMMIT COMMENT 'text'`（`RELEASE` 付きも）、`ROLLBACK TO SAVEPOINT`、そして不確定な分散トランザクションを終えて現在のトランザクションには影響しない `COMMIT` と `ROLLBACK FORCE`（G E-11、E-56）は、そのままデータベースに渡します。SQL Language Reference 23（COMMIT の FORCE Clause）には `FORCE 'text', integer` がありますが、Oracle Database Free 23 はこれに ORA-00922 を返します。方法 1 から 3 の動的 SQL も実行します。`PREPARE` はテキストを保持するだけで、実行時にデータベースが解析します。

- `EXEC SQL VAR` のホスト変数への `FETCH`：得た値は、答えのときと同じく外部データ型を通ります（G 4-34 から 4-38）。カーソルの問合せのホスト変数も同じです。
- 文が送る `VAR` のホスト変数はそのテキストか数値です。
  - `NUMBER` と `VARNUM` は、そのバイトが表す数を送ります（4-7、4-8、4-38 の Table 4-13）。
  - `RAW`、`LONG RAW`、`VARRAW`、`LONG VARRAW` は、そのバイトの 16 進文字を送ります。データベースは RAW が要るところではそれを同じ RAW にし、文字が要るところでは RAW はその同じ文字です（SQL Language Reference 23、「Implicit Data Conversion」）。Oracle Free は `RAW`、`LONG RAW`、`VARCHAR2` の列と、`RAW` の列との `WHERE` でこのとおりになりました。
  - `ROWID` は、文がそこに入れた ROWID のテキストを、埋めた空白なしで送ります。マニュアルはそのバイトについて何も述べず（「you can assume nothing about its contents」、4-7）、データベースは ROWID をテキストで返します（4-14 の Table 4-7、注 6）。Oracle Free は `WHERE ROWID =` でそれを受け付けました。
  - 記述の応答は、`RAW`、`LONG RAW`、`VARRAW`、`LONG VARRAW` をバイトとして比べます。UTF-8 のテキストになるバイトは `with` のそのテキストと一致し、どのバイトも `{ hex = "..." }` と一致します（X'0102ABFF' や、Shift_JIS で読んだソースの 日 のバイト `{ hex = "93FA" }` など）。U+FFFD としては読みません（ほかのバイトも同じになるため）。比べない文はそのまま進みます（varsend.cbl）。`ROWID` はその ASCII のテキストで、ほかのバイトはバイトを示して拒否されます（テスト `raw_bytes_compared_as_bytes_and_rowid_as_ascii_g_4_6`。Java 変換もこれを実行します）。
  - `DATE` はその 7 バイト（4-4）からデータベースの DATE として送ります。`BOOLEAN` は BOOLEAN として送り、"TRUE"、"true" と 0 以外の整数は TRUE、"FALSE"、"false" と 0 は FALSE です（Programmer's Guide 23、4.1.2.24）。PL/SQL ブロックも同じ型で返します。Oracle Free は `INSERT` と `WHERE` でそれらを受け付け、1 を足した DATE と BOOLEAN の `NOT` を返しました。そのあと BOOLEAN の `PIC X(5)` は `FALSE` です。
  - 拒否するもの：PL/SQL ブロックの raw 系（文字が返ってくるため）、そしてブロックの `DATE` か `BOOLEAN` のホスト表（文字の PL/SQL 表にバインドされてしまうため）。
  - テスト：tests/oracle/varsend、varrowid、vardate（PL/SQL のインタプリタでも）。crates/cobaltite-interp/tests/sql/cases.rs の `var_rowid_of_pro_cobol`。
- ホスト表への `FETCH` は、表の要素数か `ARRAYLEN` が示す数の行を得ます。行が少ない最後のバッチは NOT FOUND で終わり、`SQLERRD(3)` はそれまでのすべての行を数えます（G 7-4 から 7-7）。テスト：tests/oracle/fetchvar。
- ホスト表を使う `INSERT`、`UPDATE`、`DELETE`、`MERGE`（動的 SQL の `USING` のホスト表も）は、すべての要素か `FOR :n` が示す要素について 1 回だけ実行します（G 7-9 から 7-12）。
  - `SQLERRD(3)` は全要素で処理した行数の合計です。エラーはその行で止まり、そのとき `SQLERRD(3)` はその前までの行数です（7-6）。2 行目でキーが重複すると、Oracle Free は 1 を返しました。
  - どの要素でも行が見つからない `UPDATE` と `DELETE` は、ホスト表がないときと同じく NOT FOUND です（8-7、8-15）。
  - ホスト表は `CURRENT OF` と一緒には使えません（7-5）。
- ホスト表への `SELECT INTO` は、最も小さい表の要素数だけ行を得ます（7-5、7-7）。
  - 行がなければ、ホスト表がないときと同じく NOT FOUND です。それより多い行は SQL-02112、`SELECT_ERROR=NO` なら先頭の行です（7-5、14-40）。
  - 表の要素数より少ないが 0 でない行は、データベースでは拒否します。そのとき Pro\*COBOL が何を返すかをどのマニュアルも述べていないためです。応答では `sqlcode` が要ります。`FETCH` ならそのとき NOT FOUND です（7-6）。調べたが記述がなかったもの：Pro\*COBOL Programmer's Guide 8.1.5 から 26 の「Selecting into Tables」（10.2、7-5）、Pro\*C/C++ Programmer's Guide 19c の 8.4、OCI Programmer's Guide 19c の `OCIStmtExecute`。
  - SQL-02112 の後の `SQLERRD(3)` は不明です。プログラムがそれを読むと、理由とともに実行が終わります。応答でもデータベースでも同じです。マニュアルはエラーの後は「undefined」とし、例外は「during a table operation」のエラーで、そのときはエラーの行より前に処理した行数です。しかし SQL-02112 がそのようなエラーか、どの行でかは述べていません。調べたもの：Pro\*COBOL Programmer's Guide 8.0.5、10.2、23（7-5 から 7-7、8-9、SELECT_ERROR 14-27）、Programmer's Guide to the Oracle Precompilers 1.8（8 章、9 章）、Error Messages 8.0.5 と 19 の SQL-02112（ORA-02112）。テスト：`more_precompiler_options`。表がないときは、ほかのエラーの後と同じく前の文の値のままです。
- テスト：tests/oracle/tables と oracle-refused/select-fewer。
- PL/SQL ブロックの中のホスト表は、ブロックが呼ぶプロシージャの PL/SQL 表（`INDEX BY BINARY_INTEGER`）に IN、IN OUT、OUT としてバインドされ、ブロックは 1 回実行されます（6-10 から 6-12）。
  - すべての要素、または `ARRAYLEN` が示す数の要素が渡されます（6-12）。
  - ブロックの後、ホスト表は PL/SQL 表にある数の要素を受け取り、その後の要素は値を保ちます。Oracle Free は Sample Program 9（6-18 から 6-21）でそうしました。1 行の最後のバッチは前のバッチの 2 行を残しました。
  - 数値のホスト表は NUMBER の表です。`PIC X` のものは CHARF で、「can only be mapped to PL/SQL tables of type CHAR」、`PICX=VARCHAR2` なら VARCHAR2 です（6-11、Table 6-1）。既定のまま VARCHAR2 の表に渡すと、Oracle Free は ORA-06550 と PLS-00418「array bind type must match PL/SQL table row type」を返します。
  - 動的 SQL は `ARRAYLEN ... EXECUTE` があるときにこのようにバインドします（6-13）。
  - ないときはブロックが「will be executed multiple times」、要素ごとに一回実行されます（6-13）。
    - 実行回数は最も小さい表の要素数、または `ARRAYLEN` の指定する数です。各回はそれぞれの要素を取ります。
    - 各回が返す値はその回の要素に入ります。
    - エラーはその回で止めます。それまでの回の要素は返された値を保ちます。「processing stops at the row that caused the error」（7-6）だからです。Oracle Free は二回目に ORA-00001 を返し、一回目の行は挿入されていました。
    - 表と並ぶスカラーは拒否します。「simple host variables are treated as host tables of dimension one」（7-10）だからです。
    - ほかのブロックと同じく `SQLERRD(3)` は設定しません。
    - テスト：tests/oracle/dynblock（6-13 の例）。
  - テスト：tests/oracle/calldemo（Sample Program 9 の指示どおり `PICX=VARCHAR2`）と calldemo-charf。
- カーソル変数（`SQL-CURSOR`）は、データベースがあるときも応答のときと同じように動きます：PL/SQL ブロックか、それが呼ぶプロシージャが開き、`FETCH` と `CLOSE` が使います（6-23 から 6-25）。
  - ブロックはそれを REF CURSOR としてバインドします。ブロックの後、それはデータベースのカーソルで、`FETCH` のたびにそこから自分の行を取ります。プログラムのカーソルと同じです。
  - `FETCH` は 1 行を、ホスト表には表の要素数だけの行を取ります。最後の行の後は NOT FOUND で、`SQLERRD(3)` はそれまでのすべての行を数えます（6-24、7-6）。`FREE` でも閉じます。
  - 拒否するもの：まだ開いているカーソル変数を渡されたブロック。IN としても渡すことになり、それはまだ実装していないためです。Sample Program 11 のように、先に閉じてください。
  - データベースがないときと同じく拒否するもの：動的 SQL のカーソル変数（6-27）。
  - テスト：tests/oracle/curvar（Sample Program 11 とその `OPEN_CUR`、次にブロックの中の `OPEN :cv FOR`）と oracle-refused/curvar-open。
- ユニバーサル ROWID（`SQL-ROWID`）は、データベースが ROWID として返すテキストです。`SELECT ROWID INTO` と PL/SQL ブロックがそれを設定し、`WHERE ROWID = :rid` がそれを送り返し、データベースが変換します（4-25、4-26）。
  - ヒープ表の物理 ROWID でも、索引構成表の論理 ROWID でも動きます。
  - ほかのテキストと同じく、最大 32767 バイトでバインドします。PL/SQL はそれを `VARCHAR2` として扱います。ROWID は「requires from 18 to 4000 bytes」です（4-14 の Table 4-7、注 6）。32767 バイトを超えるバインドはブロックの SQL では `CLOB` で、Oracle Free 23 は ROWID をそこに入れると ORA-00932 を返します。
  - テスト：tests/oracle/rowid（静的 SQL、ブロック、`USING` に ROWID のある動的 SQL のブロック）。
- ANSI 動的 SQL の記述子と方法 4 の SQLDA は、データベースがあるときも応答のときと同じように動きます。
  - `DESCRIBE INPUT` と `DESCRIBE BIND VARIABLES` は、データベースがないときと同じく文のテキストから名前を取ります。
  - `DESCRIBE OUTPUT` と `DESCRIBE SELECT LIST` は、問合せを実行せずにデータベースに記述させます（OCI の describe only）。
  - `USING DESCRIPTOR` は項目やバッファの値を外部データ型に従って送ります（11-12 の Table 11-2）：NUMBER、INTEGER、FLOAT、VARNUM、DECIMAL、DISPLAY は NUMBER として。文字型と ROWID（11）はテキスト（VARCHAR2）としてで、ROWID のテキストはデータベースが ROWID にします（4-6、4-7、4-25）。DATE（12）は DATE として、7 バイトの値から（4-4 の Table 4-3）。RAW（23）、LONG RAW（24）、VARRAW（15）、LONG VARRAW（95）は RAW として、バイトそのもの（VARRAW と LONG VARRAW は長さフィールドを含む）。ホスト変数はその外部データ型のもので、`EXEC SQL VAR` で与えるか、11-12 の Table 11-2 の COBOL データ型です（PIC X(n)。バイトはその型の形式で、4-4、4-6 から 4-8。ROWID はそのテキスト、4-25、4-26）。`TYPE_CODE=ANSI` のときも、Oracle のコードの負の数がこれらの型を表します（10-3）。
  - `FETCH ... INTO DESCRIPTOR` と `FETCH ... USING DESCRIPTOR` は行を取り、最後の行の後は NOT FOUND です（11-27）。
  - テスト：tests/oracle/ansidyn（Sample Program 12、10-21 から 10-25）、method4（Sample Program 10 に、`INTEGER` のバインドによる `UPDATE` を加えたもの）、descvals（ROWID、DATE、RAW、VARRAW、LONG RAW の値、NULL を含む）。
- 記述子や SQLDA のある `FOR n`、つまり Oracle の一括操作（10-7、「Using Host Tables with Method 4」11-29 から 11-33）は、各項目から 1 行に 1 つずつ n 個の値を取ります：
  - 準備した `INSERT`、`UPDATE`、`DELETE`、`MERGE` の `FOR n EXECUTE` は、n 行のバインドの 1 回の実行です。ホスト表と同じです（7-9 から 7-12）。`SQLERRD(3)` は処理した行数です。
  - `FOR n FETCH ... INTO DESCRIPTOR` と `FOR n FETCH ... USING DESCRIPTOR` は n 行を取り出します。行の足りない最後のバッチは「no data found」で、`SQLERRD(3)` はそこまでの行数です。ホスト表と同じです（7-7、8-6）。
  - 標識変数が -1 なら NULL を送り、取り出した NULL は標識変数を -1 にします。
  - テスト：tests/oracle/ansifor と method4for（プログラム DYN4INS のとおり、11-29 から 11-31）。データベースでも、応答でも、Java でも実行します。
- `DESCRIBE` が列ごとに与えるもの（データベースから）：
  - TYPE：11-11 の Table 11-1 のコード。10.2 から 26 のガイドで同じです：`VARCHAR2` 1、`NUMBER` 2、`DATE` 12、`RAW` 23、`CHAR` 96。
  - LENGTH と OCTET_LENGTH：`VARCHAR2`、`CHAR`、`RAW` はバイト単位の最大長です（11-6、10-12）。`NUMBER` は 22 で、OCI がそれで記述する長さです（OCI Developer's Guide 19c、Table 8-13、`OCI_ATTR_DATA_SIZE`）。`DATE` は 7、「fixed at 7 bytes」です（4-2 の Table 4-1）。
  - `NUMBER` の PRECISION と SCALE はデータベースが与えるとおりです：精度のないものに Oracle Free は 0 と -127 を与えました。`SELDVLN` はそれを下位 2 バイトに持ち（11-7）、INTERNAL_LENGTH はそれと同じ値です（10-13）。
  - NULLABLE と `SELDVTYP` の NULL ビット（11-15）はデータベースのとおりです。NATIONAL_CHARACTER は `VARCHAR2` と `CHAR` が 1、ほかは 0 です（10-13）。
  - ANSI 記述子の `NCHAR` と `NVARCHAR2`：TYPE は 96 と 1、LENGTH は文字数、OCTET_LENGTH と INTERNAL_LENGTH はバイト数、NATIONAL_CHARACTER は 2 です（10-12 の Table 10-4、10-13、Table 10-5）。AL16UTF16 の NCHAR(5) と NVARCHAR2(10) に、Oracle Free は 10 と 20 バイトを返しました。テスト：tests/oracle/ansinat。
  - CHARACTER_SET_NAME は設定しません。どの名前になるかをどのガイドも書いていないためです（10-13）。その GET は拒否します。
- データベースがあるときに拒否するもの（それぞれ調べたページを記します）：
  - `LONG`、`ROWID`、`LONG RAW` の `DESCRIBE`：その長さをどのガイドも書いておらず（10-12、11-6、11-7、4-2 の Table 4-1）、OCI も書いていません（Table 8-13）。
  - `FLOAT`：SQLPRC と SQLPR2 で精度が違います（11-14、Table 11-4）。
  - Method 4 の SQLDA（`DESCRIBE SELECT LIST`）に入る `NCHAR` と `NVARCHAR2`：NCHAR の列は ANSI 動的 SQL の Oracle 拡張で（10.4）、Method 4 についてガイドは `CHAR` の `SELDVLN` がバイト数であることしか述べていません（11-8）。調べたもの：Pro\*COBOL Programmer's Guide 10.2、23、26 の第 11 章。テスト：tests/oracle-refused/describe-nchar-method4。
  - Table 11-1 にない型。`TIMESTAMP`、`CLOB`、`BINARY_FLOAT` など。
  - `TYPE_CODE=ANSI` での `DESCRIBE OUTPUT`：コードは「when ANSI type exists」なら ANSI のものですが（10-9 の Table 10-3）、`NUMBER`、`CHAR`、`DATE` の列がどれになるかをどのガイドも書いていません。調べたもの：Pro\*COBOL Programmer's Guide 10.2 から 26（10-3、10-9、10-12）、Pro\*C/C++ Programmer's Guide 19c（14.2、14.4、14.5.3）。
  - n が 1 より大きい、記述子や SQLDA のある `FOR n OPEN`：問合せの各バインド変数が n 個の値を受け取りますが、問合せがそれをどう使うかをどのガイドも書いていません。`SELECT` では「its meaning is unclear」なので `FOR` は使えず（7-13）、`OPEN` についてガイドはサイズしか書いていません（10-7）。調べたもの：Pro\*COBOL Programmer's Guide 10.2（7-12、7-13、10-7、11-29 から 11-33）。スクロール可能カーソルの `FETCH` の `FOR` も拒否します。
  - 記述子や SQLDA のある PL/SQL ブロック。
  - テスト：tests/oracle-refused/describe-rowid、typecode-ansi、descriptor-for-open。
- コンパイルしたプログラムは、`SET DESCRIPTOR` が与えた項目（`DATA`、`INDICATOR`、`RETURNED_LENGTH`）をそのアドレスで保ち、後の文で使います（10-4、10-5）。テスト：tests/compile/sql-ansi-descriptors-ibm。

まだ対応しておらず、理由とともに拒否するもの：上記以外の文のホスト表、そして `SELECT INTO` や `FETCH` 以外で取得する LOB のロケータ（下記）。

データベースがあるとき、LOB のロケータはデータベースの LOB を指します（G 10.2、13-5〜13-19）。テスト：tests/oracle/lob。データベースと lob.toml の回答の両方で実行します。

- `SELECT INTO` と `FETCH` で取得します。2 行以上なら SQL-02112 で、どのロケータも LOB を得ません（Table 8-4）：ホスト表がなければ単一のロケータに、ロケータのホスト表なら各行の LOB を要素ごとに 1 つずつです（7-5、7-6、13-6。tests/oracle/lobtab）。プログラムの `FETCH` がロケータへ取り込む列は、カーソルを開くときにロケータとして取得します。
- 文が送るロケータのホスト表は、`INSERT` や `UPDATE` のホスト表と同じく要素ごとに 1 つのロケータです（7-10。tests/oracle/lobtab）。その要素は `ALLOCATE :table` が `FOR` の示す数だけ、または全部に与えるハンドルです（13-6）。
- `ALLOCATE` が与える BLOB、CLOB、NCLOB はデータベース上で空で、どの表のものでもありません（13-5）。回答でも同じく空の LOB です。`FREE` はそれを捨てます。
- 文がロケータを送るときは、それが持つデータベースの LOB を送り、LOB がなければそのロケータの型の NULL を送ります（13-5、13-8）。`RETURNING ... INTO` のロケータは、その行の LOB を得ます（5-7、13-5）。
- LOB の文はデータベースで動きます：`DESCRIBE`、`READ`、`WRITE`、`WRITE APPEND`、`TRIM`、`ERASE`、`APPEND`、`COPY`、`ASSIGN`、`OPEN`、`CLOSE`、`CREATE TEMPORARY`、`FREE TEMPORARY`。crate は CLOB の位置を UTF-16 の単位で数えるため、PL/SQL のブロックで DBMS_LOB を通します。`ASSIGN` は PL/SQL の代入で、一時 LOB はコピーされます（13-9）。
- データベースのエラーはそのまま SQLCODE になり、回答のときは拒否します（コードは下記）。
- 理由とともに拒否するもの：
  - PL/SQL ブロックのロケータのホスト表。Pro*COBOL Programmer's Guide 10.2 の Table 6-1（6-11）に LOB の PL/SQL 表がないためです。また、PL/SQL の解釈実行でブロックのバインド変数にロケータを使う場合。その LOB は入力記述かデータベースの Pro\*COBOL ロケータの LOB で、インタープリターが持つ LOB ではないためです（Pro\*COBOL はブロックで SQL-CLOB ロケータをバインドします：Oracle Database Free 23.26.4 で実測すると `DBMS_LOB.SUBSTR(:L, 10, 1)` がそのテキストを読み、SQLCODE は 0。13-5〜13-8）；
  - LOB Buffering Subsystem（`ENABLE BUFFERING`、`DISABLE BUFFERING`、`FLUSH BUFFER`；13-7）。ODPI-C にバッファリングがないためです。
- `FILE SET` は tests/oracle/lobfile でテストします。その BFILE ロケータの DIRECTORY はデータベースのオブジェクトでなく、ファイルも計算機にありません。`FILE SET` と `DESCRIBE` が返すもの、および文が送り、問合せが取得し、`RETURNING ... INTO` が返す BFILE を確かめます。
- `LOAD FROM FILE` と `FILE CLOSE ALL` は tests/oracle/lobload でテストします。BFILE はディレクトリ・オブジェクト `CBL_LOB_DIR` の `image.gif` で、そのディレクトリ・オブジェクトと `HELLO` を持つファイルを `tools/oracle-db.sh` がコンテナに作ります。これを BLOB に、また CLOB にも読み込みます：データベースはファイルのバイトを AL16UTF16 として扱います（下記）。

Oracle Database Free 23 で `oracle` crate（OCI）を通して実測した結果：

- 末尾の後に書くと、CLOB は空白で、BLOB はゼロのバイトで隙間を埋めます。回答と同じです（13-10、13-12）。
- マニュアルがエラーとだけ述べてコードを挙げないもの：長さを超える TRIM は ORA-22926、2 回目の OPEN は ORA-22293、開いていない LOB の CLOSE は ORA-22289、末尾の後の READ は ORA-01403。データベースがあるときはこれが SQLCODE になり、回答のときは拒否します。DBMS_LOB を通すと、オフセット 0 は ORA-21560 です。Cobaltite は回答のときと同じくオフセット 0 を拒否します。テスト：tests/oracle/loberr。toml がないので、データベースがなければ拒否されます。
- `FOR UPDATE` なしの `SELECT` で得たロケータにも書けます：データベースは、マニュアルが必要とする行ロックを求めません（13-5）。回答ではこの書き込みを拒否します。テスト：tests/oracle/loberr。
- 表の CLOB のチャンクサイズは 8060 でした。テスト：tests/oracle/loberr。
- 一時 LOB は `INSERT ... VALUES` にバインドでき、その値が挿入されます。テスト：tests/oracle/loberr。
- `ALLOCATE` が与える空の NCLOB は `CAST(EMPTY_CLOB() AS NCLOB)` です。`TO_NCLOB(EMPTY_CLOB())` は一時 LOB で、`ISTEMPORARY` は一時 LOB として返します。テスト：tests/oracle/lob。
- `LOAD FROM FILE` で CLOB に読み込むとき、データベースはファイルのバイトを AL16UTF16、つまりビッグ・エンディアンのバイト対として扱いました：`AB` は U+4142、`ABCD` は U+4142 U+4344、`HELLO` は U+4845 U+4C4C になり、余った 1 バイトは捨てられました。マニュアルは文字セットの変換をしないと述べています（13-14）。テスト：tests/oracle/lobload。

プログラマーズ・ガイド 12.1（日本語版、`reference/` の HTML）のサンプル・プログラムは、`apps/cobaltite-cli/tests/oracle.rs` のテスト `samples_of_the_guide` が `run` で Oracle Database Free に対して実行します。このテストは `tools/oracle-test.sh` が実行します。テストはガイドからプログラムを取り出し、DEPT 表と EMP 表とその行（「DEPT表およびEMP表のサンプル」）、CALLDEMO.SQL と SAMPLE11.SQL のパッケージも取り出します。各プログラムの前に、これらをユーザー SCOTT にもう一度作ります。サンプルは SCOTT/TIGER でログオンし、このユーザーは `tools/oracle-db.sh` が作ります。そのうえで `<name>.in` を入力し、各プログラムの表示を `tests/oracle-samples/<name>.out` と比べます。ガイドがないときは、理由を表示して何もしません。

- 実行し、ガイドの行に対して Oracle と同じことをするもの：1、2、3、6、7、8、9、10、11、14。サンプル・プログラム 2 は TURNER のところで ORA-01405 で止まります。ガイドでは TURNER の COMM が NULL で、プログラムは標識変数なしにそれをフェッチするためです。
- 拒否するところまで実行するもの：
  - 4 は、イメージを表示するところまで。標識変数がなく、ホスト変数より長い LONG RAW は、ガイドの 4-20 ではエラー、5-5 ではエラーではありません。
  - 12 は、`GET DESCRIPTOR` で PRECISION を取るところで拒否します。どの `SET DESCRIPTOR` もそれを設定していないためです。
- 本文の修正は一つです。ガイドは 1 と 4 の最初の注釈行を、6 桁の一連番号領域なしに組んでいるため、`*` が 1 桁目にあります。テストはほかのサンプルと同じく 7 桁目に置きます。
- 拒否するもの：ORACON と、12 章の ORATHRD2、THREAD-1、THREAD-2。Micro Focus のスレッドの `START` が必要で、それを拒否するためです。使っている実行時コンテキストはできています（ユニット 9。[ハンドルと実行時コンテキスト](#procobol-のハンドルと実行時コンテキスト)）。
- 実行しないもの：サンプル・プログラム 5 は Oracle Forms のユーザー・エグジットです（8.0.5 のガイドの 13-9、8.1.5 の 12-9。それ以降のガイドにサンプル・プログラム 5 はありません）。サンプル・プログラム 13 については、ガイドは "See SAMPLE13.PCO in the demo directory" としか書いておらず（12.2 の 2.4.1.2 "Nested Program Example"、2-20）、本文がありません。

インタプリタとコンパイルしたプログラムには cargo のフィーチャー `oracle` が必要で、実行時には Oracle Instant Client が必要です。`tools/oracle-test.sh` はコンテナで Oracle Database Free を起動し、`apps/cobaltite-cli/tests/oracle` のプログラムをそれで実行します（インタプリタとコンパイル後の両方）。データベースの代わりに各プログラムの答えでも実行し、どれも同じ結果になります。答えのないプログラムはデータベースだけが決めるもので、データベースがなければ拒否します。`COBALTITE_ORACLE_KEEP=1` を設定すると、コンテナは次の実行のために残ります。PL/SQL インタープリターのケースも Oracle で実行します。`tools/oracle-db.sh` だけを実行すると、データベースを起動して残します（コンテナ `cobaltite-oracle`）。ケースを測ったときと同じ Oracle Database Free 23.26.4 を、固定したイメージで使います。マージテストも `tools/oracle-test.sh` を実行します。

JA16SJIS のデータベースは 2 つ目のコンテナで、`tests/oracle_sjis.rs` のためのものです。`COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh` は、そのマシンで最初に実行したときに oracle/docker-images からイメージを作り（30 〜 40 分ほど。gvenzl のイメージは AL32UTF8 だけ）、コンテナ `cobaltite-oracle-ja16sjis` をポート 1522 で残します。接続文字列は `COBALTITE_ORACLE_JA16SJIS` にあります。`COBALTITE_ORACLE_JA16SJIS=start` を設定すると `tools/oracle-test.sh` もこれを起動します。このデータベースがなければ、これらのテストはスキップします。

データベースのテストは 1 つずつではなく同時に実行します。`tests/oracle` の各プログラムは自分の表（`CBL_...`）を作って消し、プログラムを実行するテストは最大 16 スレッドでそれを行い、表を共有するプログラム（`nothing` と `nothing-ansi`）は順に実行します。`with_the_database_and_with_the_answers` と `in_java_with_the_database` は同じプログラムをユーザー COBALTITE で実行し、互いを待ちます：`loop` と `tables` がデータベースのエラーにスキーマ名を出す（`COBALTITE.CBL_EMP_PK`）ため、このユーザーは変えられません。

EC2 ビルド マシンでの実測、2026-12-21：

- 変更前、プログラムを 1 つずつ実行して 330 秒：`in_java_with_the_database` 162 秒、`with_the_database_and_with_the_answers` 131 秒、`refused_with_the_database` 21 秒、`samples_of_the_guide` 9 秒、`host_length_with_the_database` 2.5 秒、`cobaltite-description` のケース 2 秒。
- 変更後、すべて同時に実行：`apps/cobaltite-cli/tests/oracle` 24–30 秒、`cobaltite-description` のケース 1 秒。

### COBOL でよく使うデータベース

プログラムがこのうちどれに接続するかは、方言ではなくプリコンパイラが決めます。[precompilers.md](precompilers.md) を参照してください。

COBOL プログラムがデータに使うもの、アクセス方法、手続き型言語（あれば）：

| データベース | COBOL からのアクセス | 手続き型言語 |
|---|---|---|
| Oracle | Pro\*COBOL（`EXEC SQL`） | PL/SQL |
| Db2 for z/OS と Db2 LUW | COBOL の SQL プリコンパイラー | SQL PL |
| Informix | ESQL/COBOL | SPL |
| PostgreSQL | GnuCOBOL の OCESQL、ODBC または JDBC | PL/pgSQL（ほかの PL/\* も） |
| MySQL、MariaDB | OCESQL、ODBC または JDBC | ストアド プログラム（SQL/PSM 風） |
| SQL Server、Sybase | Micro Focus OpenESQL（ODBC）、T-SQL 方言 | T-SQL |
| SQLite | GnuCOBOL などが SQL インターフェースや拡張で | 独自のものはない |
| IMS | COBOL から DL/I 呼び出し | なし（DL/I で SQL ではない） |
| IDMS | IDMS の COBOL 方言の DML | なし（その DML） |
| CICS 下の VSAM、Micro Focus・ACUCOBOL-GT Vision・RM/COBOL のファイル | ファイル入出力とランタイム呼び出し | なし |
| Fujitsu NetCOBOL、Hitachi COBOL2002 | ODBC または JDBC で上記のデータベースへ、Hitachi は HiRDB も | データベースによる |

Cobaltite の PL/SQL インタープリターが扱うのは Oracle の PL/SQL、つまり Pro\*COBOL のブロックだけです。ほかのデータベースの手続き型言語は実行しません。Db2 SQL PL と Informix・Teradata の SPL はそれぞれの言語、OpenESQL 経由の T-SQL は Micro Focus OpenESQL の SQL（下記「OpenESQL」）、PostgreSQL の PL/pgSQL や MySQL のストアド プログラムは Cobaltite が解釈せず、ISO/IEC 9075-4（SQL/PSM）という標準の手続き型言語もこれらのデータベースのそのままの言語ではありません。

各地の COBOL プログラムを読み、実行し、テストする汎用ツールを作るなら、COBOL プログラムでの使用量に応じた対応の順は次のとおりです：

1. Oracle PL/SQL（Pro\*COBOL）：このリポジトリのインタープリターです。プロシージャー、関数、パッケージ、カーソル、コレクション、ブロック内の静的 SQL を扱います。
2. Db2 SQL PL（Db2 for z/OS と Db2 LUW）：メインフレーム COBOL の最大の SQL データベースです。複合文、例外ハンドラー、カーソル、動的 SQL は PL/SQL に近いですが、意味論・SQLCODE・SQLSTATE は Db2 のものなので、PL/SQL インタープリターの一つのモードではなく独立したインタープリターにします。
3. Micro Focus OpenESQL とそのオプション、および SQL Server が受ける T-SQL：これはプリコンパイラーの SQL と文（下記「OpenESQL」）で、手続き型言語ではありません。T-SQL インタープリターは COBOL が呼ぶストアド プロシージャー（変数、IF と WHILE、TRY/CATCH、関数、一時表）だけを、実測の必要に応じて広げます。
4. Informix SPL（ESQL/COBOL）：Informix のストアド プロシージャーで、古い金融システムに残っています。
5. PostgreSQL の PL/pgSQL、続いて MySQL・MariaDB のストアド プログラム：COBOL では少なく、オープンソースのデータベースへの移行で主に見られます。
6. ISO/IEC 9075-4（SQL/PSM）：これをそのまま実行するデータベースはなく、標準の参照にとどめます。
7. IMS DL/I、IDMS DML、VSAM とベンダーのファイル（Micro Focus、ACUCOBOL-GT Vision、RM/COBOL）：手続き型言語ではありません。汎用ツールに必要なのは呼び出し、DML 方言、ファイルの意味論で、CICS と IMS などの章および入力の説明にあります。

Pro\*COBOL の枠組み（ホスト変数、SQLCA、答え、埋め込み SQL）は共通です。手続き型言語ごとに別の crate とし、それぞれのデータベースのマニュアルとエラーコードに従います。このリポジトリでは Oracle Database Free 23.26.4 で照合し、PostgreSQL と MySQL/MariaDB はオープンソースのデータベースとして実行して照合できます。Db2、SQL Server、Informix、メインフレームのシステムは、それぞれのマニュアル、エラーコード、実際のプログラムのサンプルに従います。

### PL/SQL インタープリター

PL/SQL は Oracle が自らの手続き型 SQL（procedural SQL）に付けた固有名で、一般名ではありません。下記の `plsql = "interpreter"` は Oracle の PL/SQL だけを対象にします。SQL 標準の手続き型言語は SQL/PSM（ISO/IEC 9075-4）で、ほかのデータベースはそれぞれ違う名前を使います：

- PostgreSQL：PL/pgSQL（ほかに PL/Python、PL/Perl、PL/Tcl など、総称 PL/*）；
- SQL Server と Sybase：T-SQL（ストアド プロシージャーは言語の一部）；
- Db2：SQL PL；MySQL と MariaDB：ストアド プログラム（stored programs / stored routines）、SQL/PSM 風；
- Informix：SPL（SQL/PSM も対応）；Teradata：SPL；SAP HANA：SQLScript；Snowflake：Snowflake Scripting；BigQuery：GoogleSQL scripting。

`plsql = "interpreter"` なら、データベースの代わりに Cobaltite 自身のインタープリター（crates/cobaltite-plsql）が PL/SQL のブロックを実行します：

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"
```

- インタープリターを使うのはこのときだけです。`[database]` がないとき、または `plsql` がほかの値のときは、ブロックもほかの文と同じように扱います（`connect` があればデータベース、なければ答え）。
- `connect` があればほかの文はデータベースへ行き、なければファイルの答えが返します。
- インタープリターのバージョンは `kind` によるもので、Pro\*COBOL のリリースにはよりません。19、21、23、26 に対応します。19 と 21 の文面はそれぞれの Error Help のページと Database Error Messages から取り、23 と 26 の文面は Oracle AI Database 26ai Free（23.26.4）で測りました（[evidence.md](evidence.md#plsql-versions)）。`kind` にバージョンがないとき、またはほかのバージョンのときは、対応するバージョンを示して拒否します。19 では、21c で入った `FOR` の拡張イテレーターと限定式の `OTHERS` を拒否します。
- ブロック内の静的 SQL も同じく、データベースか答えに渡します（下記）。
- ストアド プロシージャー、関数、パッケージ（Pro\*COBOL 6-16 の CREATE [OR REPLACE] PROCEDURE、
  FUNCTION、PACKAGE、PACKAGE BODY と DROP）は接続のセッションに保存し、ブロックがそれらを呼び、
  SQL の CALL も実行します。それらの中の SQL 文はブロックと同じように実行し、オーバーロードは
  引数の型で選びます（[evidence.md](evidence.md#plsql-stored)、
  [evidence.md](evidence.md#plsql-overloads)）。NOCOPY、AUTHID、OR REPLACE と EDITIONABLE 以外の
  CREATE の句は拒否します。
- DBMS_LOB はデータベースや回答なしでブロックの内部の LOB を扱います：CLOB、BLOB、NCLOB の変数、一時 LOB（CREATETEMPORARY と FREETEMPORARY）、CLOB や NCLOB へのテキストの代入、OPEN、CLOSE、ISOPEN、GETLENGTH、READ、WRITE、WRITEAPPEND、APPEND、ERASE、TRIM、SUBSTR、INSTR、COPY、COMPARE（[evidence.md](evidence.md#plsql-dbms-lob)）。ブロックのバインド変数が LOB のロケータなら拒否します。その LOB は入力記述かデータベースのものだからです。
- タイムゾーン：TIMESTAMP WITH TIME ZONE と TIMESTAMP WITH LOCAL TIME ZONE の変数とオフセットの付いたリテラル、SESSIONTIMEZONE、DBTIMEZONE、CURRENT_TIMESTAMP、LOCALTIMESTAMP、SYSTIMESTAMP、FROM_TZ、SYS_EXTRACT_UTC、TZ_OFFSET、AT TIME ZONE、AT LOCAL、および TIMEZONE_HOUR、TIMEZONE_MINUTE、TIMEZONE_REGION、TIMEZONE_ABBR の EXTRACT（[evidence.md](evidence.md#plsql-time-zones)）。ブロックのテキストにタイムゾーンの語があるとき、インタプリタはデータベースからセッションとデータベースのタイムゾーンを読みます。データベースがなければどちらも `+00:00` です。オフセットが必要な場所ではタイムゾーンの地域名（Europe/Paris、US/Eastern）を拒否します。データベースのタイムゾーンファイルが必要だからです。
- まだしていないことと、マニュアルが書いていないことは `not supported yet` で拒否し、推測しません（[evidence.md](evidence.md#plsql-number-arithmetic)）。
- エラーのメッセージは `kind` のリリースの文面です。19 と 21 には `Help:` 行がなく、23 と 26 にはあります（[evidence.md](evidence.md#plsql-versions)）。
- テスト：`blocks_of_pl_sql_by_the_interpreter`（crates/cobaltite-interp/tests/sql）、apps/cobaltite-cli/tests/oracle/plsql（答えとインタープリターで、またデータベースで実行）。

ブロック内の静的 SQL（SELECT INTO、WITH 句付きのものも含む。INSERT、UPDATE、DELETE、MERGE、COMMIT、ROLLBACK、SAVEPOINT、LOCK TABLE、SET TRANSACTION）は、`connect` があればデータベースが実行します。なければ入力の記述の答えに渡し、答えのない文は拒否します。

- データベースがあるときは、Oracle と同じくブロックのコンパイル時にデータベースが各文を解析します：列でない PL/SQL の名前はバインド変数になり（LR 23、付録 B）、SQL のコンパイルのエラー（ORA-00904、ORA-00942、ORA-00932 や、構文エラーの ORA-00936、ORA-00907、ORA-00923、ORA-03047、ORA-03049 など）は Oracle の行、列、メッセージで返します。ORA-00979 と ORA-00937 は Oracle と同じく実行時に発生します。どのページにもないその他のコンパイルのエラーは拒否します（[evidence.md](evidence.md#plsql-static-sql)）。
- 答えを使うときは、ブロック内の文の文面（バインド変数はホスト変数の名前で書く）と `with` で答えを探します。問合せは `rows` を受け取り、INSERT、UPDATE、DELETE、MERGE には `row-count` が必要です。RETURNING INTO のある INSERT、UPDATE、DELETE は `rows`（返した値）と `row-count` を受け取ります。エラーは `sqlcode` と `message`（SQLERRM が返す）で書きます。文中の PL/SQL の変数はそのバインド変数で、`with` で名前により照合します（同じ名前の表の列は答えのテキストに書きます）：
  ```toml
  [[sql]]
  statement = "SELECT S INTO :NAME FROM T WHERE K = :N"
  with = { N = 2 }
  rows = [["two"]]
  ```

- `columns` 付きの答え（下記の `DESCRIBE OUTPUT` と同じ）は、データベースがないときの SQL の問合せの列も示します：表（`SELECT * FROM T`）、明示カーソル、カーソル FOR ループの暗黙レコードの `%ROWTYPE` はそこからフィールドを得ます。そのような答えがないと `%ROWTYPE` は理由付きで拒否します。
- SELECT INTO は行がなければ NO_DATA_FOUND を、二行以上なら最初の行をターゲットに入れてから TOO_MANY_ROWS を発生させます。SQL%ROWCOUNT、SQL%FOUND、SQL%NOTFOUND、SQL%ISOPEN は Oracle と同じです。列とターゲットの数が違うときは、ターゲットの後ろのトークン（FROM、WHERE、またはセミコロン）の位置に ORA-00947 か ORA-00913 が出ます。
- WITH 句付きの SELECT INTO は問合せで、WITH 句の中の PL/SQL の変数もほかの場所と同じくバインド変数です。LOCK TABLE と SET TRANSACTION は行を変えません：SQL%ROWCOUNT は 0、SQL%FOUND は FALSE で、答えを使うときも `row-count` は要りません。ブロックのコンパイル時にデータベースがこの二つの文を解析し、SET TRANSACTION がトランザクションの最初の文でなければデータベースは ORA-01453 を返します（[evidence.md](evidence.md#plsql-static-sql)）。
- BULK COLLECT INTO コレクション（LR 23 第 13 章「BULK COLLECT Clause」）：問合せのすべての行が各コレクションの要素を置き換えます（連想配列は持っていた添字を失い、null のネストした表や varray は初期化されます）。行がないときは例外を発生させず、コレクションは空で not found になります。SQL%ROWCOUNT は行数です。列は代入と同じように要素の型に変換されます（数値は VARCHAR2 へ、数のテキストは NUMBER へ）。ホスト表 `:T` を丸ごと使うときも、ほかのコレクションと同じく対象になります。VARCHAR2 で索引付けした連想配列はターゲットの位置に PLS-00657、続けて ORA-03056 と Statement ignored を返します。コレクションでない対象は拒否します（[evidence.md](evidence.md#plsql-static-sql)）。
- INSERT、UPDATE、DELETE の RETURNING ... INTO（LR 23 第 14 章「RETURNING INTO Clause」）：値は代入と同じように変換されて変数、レコード、ホスト変数に入ります。行がないときはターゲットは元の値のままで SQL%ROWCOUNT は 0 です。二行以上は TOO_MANY_ROWS（ORA-01422、「DML Returning: Too many rows」付き）です：最初の行がターゲットに入り、文の変更は失敗した PL/SQL の文と同じく取り消され、SQL%ROWCOUNT は UPDATE と DELETE で 2（三行でも同じ）、MERGE で 0 です（動的 MERGE。RETURNING INTO のある静的 MERGE は拒否します）。データベースは `RETURNING expr INTO :placeholders` を受け取り、値を返します。宣言されていないターゲットはターゲットの位置に PLS-00201、定数は PLS-00403 で、どちらも ORA-03057 が付きます。RETURNING の式よりターゲットが少ないか多いときは、文の後ろのセミコロンの位置に ORA-00947 か ORA-00913 が付き、レコードのフィールド数も同じです。レコードがほかのターゲットと一緒にあると（BULK COLLECT INTO のレコードのコレクションも同じ）、DML 文の位置に PLS-00494、最初のターゲットの位置に ORA-03057 で、値の数より先に調べます。レコードの前に誤ったターゲットがあるとそのエラーだけです。数値、テキスト、日付以外の型のターゲットは拒否します（[evidence.md](evidence.md#plsql-static-sql)）。
- RETURNING ... BULK COLLECT INTO コレクション（LR 23 第 13 章「BULK COLLECT Clause」、第 14 章「RETURNING INTO Clause」）。静的 DML、FORALL、`EXECUTE IMMEDIATE ... RETURNING BULK COLLECT INTO` で使えます。規則：
  - 各コレクションはすべての行の値を要素の型に変換して受け取り、全体が置き換わります。二行以上はエラーではなく、行がないときはコレクションが空で SQL%ROWCOUNT は 0 です。
  - FORALL ではすべての反復の行がまとめて入り、ある反復が失敗してもそれより前の反復の行は入ります。
  - 要素の型：数値、テキスト、DATE、RAW、BOOLEAN。
  - VARRAY の LIMIT より多い行は ORA-22165 です。VARRAY は入る要素を保ち、文（FORALL ではその反復）は取り消され、SQL%ROWCOUNT にはその行も入ります。
  - コンパイル時：スカラーかレコードのターゲットは PLS-00497、VARCHAR2 をキーとする連想配列は PLS-00657、宣言されていないターゲットは PLS-00201、定数は PLS-00308 と PLS-00403 です。静的 DML ではどれにも ORA-03057 が付きます。
  - ターゲットが少なすぎるか多すぎるときは、セミコロンの位置に ORA-00947 か ORA-00913 です。
  - 詳しくは [evidence.md](evidence.md#plsql-static-sql)。
- FORALL（LR 23 第 13 章「FORALL Statement」）：INSERT、UPDATE、DELETE、MERGE が各添字について実行されます。反復変数は DML 文の中でコレクションの添字 `a(i)` としてだけ使え、配列としてバインドされます（ほかの場所ではその位置に PLS-00430、文の位置に PLS-00435。まったくないときは PLS-00435 だけ）。範囲は `low .. high`、コレクションの `INDICES OF` [BETWEEN]、PLS_INTEGER のコレクションの `VALUES OF` です。SQL%ROWCOUNT はすべての反復の行数です。エラーが起きると止まり、それまでの反復の行は残り、後の反復は実行されません。SQL%BULK_ROWCOUNT(i) は最後の FORALL の添字 i の反復の行数です（その範囲外は ORA-06532、FORALL の前は ORA-06531）。
  - `SAVE EXCEPTIONS` は各反復のエラーを保存して続けます。エラーが一つでもあると、反復の後で ORA-24381 "error(s) in array DML" を発生させます。SQL%BULK_EXCEPTIONS.COUNT はその数、SQL%BULK_EXCEPTIONS(i).ERROR_INDEX は 1 から数えた反復の番号（INDICES OF でも同じ）、`.ERROR_CODE` は正の ORA エラーコードです。NULL の添字は ORA-06502、1 から COUNT の外の添字は ORA-06532、FORALL より前はどちらも ORA-06531 です。
  - 下界が上界より大きい範囲は何もしません：SQL%ROWCOUNT、SQL%BULK_ROWCOUNT、SQL%BULK_EXCEPTIONS はそのままです。空のコレクションの `VALUES OF` は反復せず、SQL%ROWCOUNT は 0、SQL%FOUND は FALSE、SQL%BULK_ROWCOUNT と SQL%BULK_EXCEPTIONS は空です。
  - INDICES OF と VALUES OF（LR 23 第 14 章「FORALL Statement」、14-106 と 14-107）：各エラーの後にはキーワード INDICES または VALUES の位置に `PL/SQL: Statement ignored` が付き、DML 文は検査されません。宣言されていない名前はその位置で PLS-00201、コレクションでない変数や VARCHAR2 で索引付けした連想配列はその位置で PLS-00668 です。VALUES OF はどの要素の VARRAY も受けず（その型の VARRAY の位置で PLS-00707）、要素が PLS_INTEGER、BINARY_INTEGER またはその副型でないコレクションも受けません（その型の TABLE の位置で PLS-00667）。
  - コレクションにない要素（キーがない、削除された要素、末尾を超える、VARRAY の添字 0、初期化されていないコレクション）は、コレクションの種類を問わず、その反復の位置で ORA-22160 "element at index [i] does not exist" です：SQL%ROWCOUNT はそれまでの反復の行数です。`VALUES OF` の NULL の値も同じくその反復の位置で ORA-22160 "element at index [null] does not exist" です。`SAVE EXCEPTIONS` はどちらもほかのエラーと同じく保存します。
  - FORALL の中のスカラーまたはレコードへの RETURNING INTO：最初の反復は一行を返せますが、後の反復は返せません。後の反復が行を返すと（最初の反復に行がなくても）TOO_MANY_ROWS で、その変更は取り消され、ターゲットは最初の反復が入れた値のままです。このとき SQL%ROWCOUNT は UPDATE と DELETE で 1、INSERT と MERGE で 0 加わります。SAVE EXCEPTIONS 付きでは、そのような反復はそれぞれコード 1422 で保存されます。
  - FORALL を止めたエラーの後、その反復と後の反復の SQL%BULK_ROWCOUNT は 0 です（[evidence.md](evidence.md#plsql-static-sql)）。
- UPDATE と DELETE の WHERE CURRENT OF（LR 23 第 14 章「UPDATE Statement Extensions」「DELETE Statement Extension」、第 7 章 7-53「SELECT FOR UPDATE and FOR UPDATE Cursors」）：カーソルは FOR UPDATE で宣言した明示カーソルでなければならず、文は最後の FETCH が取った行を変更します。もう一度 FETCH しなくても、COMMIT や ROLLBACK の後でも同じ行です。FETCH の前、または行を取らなかった FETCH の後は ORA-01410、開いていないか閉じたカーソルは ORA-01001 です。FOR UPDATE のないカーソルは PLS-00404、宣言されていないものは PLS-00201、カーソル変数は PLS-00413 で、どれも名前の位置に ORA-03058 と SQL Statement ignored が付きます。データベースがあるときはカーソル問合せが ROWID をもう一列選び、文は `ROWID = :placeholder` になり、答えを使うときはカーソル問合せがその列を返し、UPDATE や DELETE の答えは書かれたとおりの文です。保存サブプログラムも同じ経路です（[evidence.md](evidence.md#plsql-static-sql)）。
- 静的 SQL は DATE、TIMESTAMP、RAW、ROWID、BOOLEAN の変数と列を受け付けます（LR 23 第 4 章）：SELECT INTO、BULK COLLECT、RETURNING INTO はそれらをその型の変数に入れ（DATE と TIMESTAMP はデータベースの既定の書式、RAW は十六進の文字で 2n を超えると ORA-06502 "raw variable length too long"、ROWID はその文字、BOOLEAN）、RAW、DATE、BOOLEAN の変数は SQL の中でその型としてバインドされます。答えを使うときは値のテキストが同じように入り、保存サブプログラムも同じです（[evidence.md](evidence.md#plsql-static-sql)）。
- ブロックのテキストのバインド変数は 8191 文字（32764 バイト）を持ちます：その `LENGTH(:1)` は 8191、SELECT INTO で列や ROWID を書き込み、`WHERE ROWID = :1` は ORA-01410、`WHERE DUMMY = :1` は ORA-01722、空白で 8191 文字にした日付のテキストを DATE 変数に入れるとその日付と等しくなります（[evidence.md](evidence.md#plsql-static-sql)）。
- NCHAR と NVARCHAR2 の変数（国家文字セット AL16UTF16、長さは文字数）と、式の中の SOUNDEX、COMPOSE、DECOMPOSE、NCHR、CAST（SQL Language Reference 23 第 7 章、表 7-1、61 ページ）。CAST は `CAST(expr AS type)` で、PL/SQL では型に長さ、精度、スケールを書けません。受け付ける変換、結果の文字セット、エラーは [evidence.md](evidence.md#plsql-national-functions) にあります。
- NLS_UPPER、NLS_LOWER、NLS_INITCAP、NLSSORT（BINARY と BINARY_CI）、NLS_CHARSET_NAME、NLS_CHARSET_ID、NLS_CHARSET_DECL_LEN、日時と間隔の EXTRACT（SQL Language Reference 23 第 7 章）。Oracle にない NLS_SORT は ORA-06502、NLSSORT の言語のソートは拒否します（[evidence.md](evidence.md#plsql-nls-functions)）。
- 関数の ASCII 以外の文字：UPPER、LOWER、INITCAP は Oracle の大小の表を使います（コードポイントごと、AL32UTF8 と AL16UTF16 別。データベースの文字セットは文字が長くなる変換を行いません）。ASCII はバイト数か UTF-16 単位の数、127 を超える CHR はその数のバイトを AL32UTF8 で並べたもの（文字の途中で終わるときは ORA-29275）、文字の途中で切れる SUBSTRB はそのバイトに空白を入れ（NCHAR や NVARCHAR2 では 2 バイトの単位を丸ごと取り）、NEXT_DAY は曜日を LOWER の大小で読み、ASCII 以外の文字を含む日付の ROUND・TRUNC の書式は ORA-01821 です（[evidence.md](evidence.md#plsql-other-characters)）。
- 静的 SQL は INTERVAL YEAR TO MONTH と DAY TO SECOND、NCHAR と NVARCHAR2、UROWID、CLOB と NCLOB の列と変数、および文の中のレコードのフィールド `r.f` とコレクションの要素 `c(i)` を受け付けます（[evidence.md](evidence.md#plsql-static-sql)、`tests/cases/static_types.toml`）：
  - INTERVAL 列は SELECT INTO、BULK COLLECT、FETCH で INTERVAL 変数、%ROWTYPE フィールド、コレクションの要素に入り、WHERE の INTERVAL 変数はそのテキストとしてバインドされます。INTERVAL 列を VARCHAR2 に入れると既定の書式（`+01-02`、`+03 04:05:06.700000`）になります。%ROWTYPE フィールドは列の精度を持ち、超える値は ORA-01873 です。
  - NCHAR または NVARCHAR2 列の %ROWTYPE フィールドは NCHAR または NVARCHAR2 で、長さは文字数です。これらのフィールドは互いに互換で、CHAR や VARCHAR2 のフィールドとは互換ではありません（PLS-00382）。
  - SELECT INTO のテキスト変数は UROWID、CLOB、NCLOB の列から Oracle と同じく変換して受け取ります（UROWID は rowid の文字、CLOB と NCLOB はテキスト）。UROWID、CLOB、NCLOB の列に短すぎるテキストは詳細のない ORA-06502 で、テキストや ROWID の列とは違います。
  - SQL 文の中のレコード全体や連想配列はその名前の位置に PLS-00382、ブロックのネスト表や varray はその名前の位置に PLS-00642 で、どちらも SQL Statement ignored を付けません。コンパイルは続きます。
- ROWID は独自の型です：ROWID と VARCHAR2 は互いに代入できますが、ROWID と RAW はできません（代入では PLS-00382）。SELECT INTO でレコードや変数に合わない列（ROWID を RAW へ、RAW や NUMBER を ROWID へ、DATE を NUMBER へ）は、その列の位置に ORA-00932 です。DATE の列は TIMESTAMP のフィールドに午前 0 時として入ります（Oracle Free 23.26.4 で実測。[evidence.md](evidence.md#plsql-records)）。
- まだ拒否するもの：数値、テキスト、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN、INTERVAL YEAR TO MONTH、INTERVAL DAY TO SECOND、UROWID、CLOB、NCLOB 以外の型の列や変数、レコードで数値、テキスト、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN、NCHAR、NVARCHAR2、INTERVAL 以外の型の列、数値やテキストを BOOLEAN のフィールドに入れること、BLOB 列（実測：RAW に入れるとバイト、VARCHAR2 に入れるとバイトを文字にしたもの）、UROWID 変数（実測：有効な rowid だけを受け付け、そうでなければ ORA-01410）、ORA-00904・ORA-00932・PLS-00382・PLS-00642 とターゲット数以外のコンパイルのエラー。

カーソルと動的 SQL はインタープリターで扱われます（LR 23 の第 7 章 "PL/SQL Cursors"、第 8 章 "PL/SQL Dynamic SQL"、第 13 章 "BULK COLLECT Clause"、第 14 章の "Explicit Cursor Declaration and Definition"、"OPEN Statement"、"OPEN FOR Statement"、"FETCH Statement"、"CLOSE Statement"、"Named Cursor Attribute"、"EXECUTE IMMEDIATE Statement"、"Cursor FOR LOOP Statement"）：

- 明示カーソル：パラメータと既定値付きの DECLARE、OPEN（位置引数と名前付き引数）、FETCH（`FETCH c BULK COLLECT INTO collections [LIMIT n]` を含む）、CLOSE、`%ISOPEN`、`%FOUND`、`%NOTFOUND`、`%ROWCOUNT`、`FOR r IN c` ループ。`FOR r IN (SELECT ...)` やカーソルに対する FOR ループは暗黙レコードの列を記述します。
- カーソル変数：弱い `REF CURSOR` 型、`SYS_REFCURSOR`、強い `REF CURSOR RETURN rowtype`；静的問合せまたは動的文字列 `[USING ...]` の `OPEN cv FOR`、同じ属性、代入（カーソルは共有されます）、再オープン。強いカーソルでは、静的な `OPEN FOR` 問合せの列数と代入可能性が RETURN レコードのフィールドと一致する必要があり（PLS-00382）、動的な `OPEN FOR` は PLS-00455 です。RETURN 型がレコードでないか宣言されていないときは PLS-00362 か PLS-00201 です。弱いカーソル変数はどのカーソル型にも代入でき、強いカーソルは同じ型にだけ代入できます（代入 PLS-00382、引数 PLS-00306、RETURN で PLS-00382）。カーソル変数の FOR ループは強いカーソルの行型、または明示的な反復型（レコードかスカラー）を使います。型のない弱いカーソル変数は PLS-00859、ループの後もカーソル変数は開いたままで、ROWTYPE_MISMATCH（ORA-06504）は例外ハンドラーで捕捉されません（実測）。
- BULK COLLECT：`FETCH` でコレクションに各列の値を入れ、要素を置き換えます。`LIMIT n` は 0 より大きい数で、不正な LIMIT は PLS-00438、BULK なしは PLS-00439、実行時の 0 や負の数は ORA-06502、NULL の変数は ORA-06500 です。`%ROWCOUNT` は取得した行数、`%FOUND` は LIMIT 行取得で真、カーソルが先に終了したときや LIMIT なしでは偽です。スカラーのターゲットは PLS-00497、VARCHAR2 キーの連想配列は PLS-00657 です。`EXECUTE IMMEDIATE ... BULK COLLECT INTO` も使えます。BULK COLLECT や INTO 付きの静的な `OPEN FOR` 問合せは、Oracle が SQL 構文エラー（ORA-03049）で拒否するため拒否します。
- 動的 SQL：`INTO`、`USING [IN | OUT | IN OUT]`、`RETURNING INTO`、`BULK COLLECT INTO` 付きの `EXECUTE IMMEDIATE`、動的 PL/SQL ブロック、動的文字列の `OPEN cv FOR`。`INTO` のない `SELECT` は実行されません。同じプレースホルダ名は SQL 文では別々のバインド、PL/SQL ブロックでは一つのバインドです。引数の不足・過剰は ORA-01008・ORA-01006、OUT 位置の IN バインドと IN 位置の OUT バインドは ORA-06536・ORA-06537、`INTO` や `OPEN FOR` の文字列で OUT・IN OUT を使うと PLS-00254 です。複数行を返す動的 DML の `RETURNING INTO` は最初の行をターゲットに入れてから TOO_MANY_ROWS を起こし、捕捉したときの SQLERRM は DML Returning のメッセージです。SQL%ROWCOUNT は UPDATE と DELETE で 2、MERGE で 0 です。
- データベースがあるときは、カーソルは `Sql::open`・`fetch`・`close`・`describe`・`execute_returning` を通じてデータベースの実際のカーソルを使います。ないときは入力の記述の答えが問合せの行を返し、動的 SQL は文の文面とプレースホルダで一致します。
- レコードのコレクションへの BULK COLLECT：`SELECT ... BULK COLLECT INTO`、`FETCH ... BULK COLLECT INTO ... [LIMIT n]`、`EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` は各行をコレクションの一つのレコードにし、フィールドは位置の順に対応します。
  - コンパイルのエラー：列がフィールドより少ないか多いと、SELECT は ORA-00913 か ORA-00947、明示カーソルまたは強いカーソル変数の FETCH は PLS-00394。レコードのコレクションがほかのターゲットと一緒にあると、SELECT は PLS-00494、FETCH と EXECUTE IMMEDIATE は PLS-00597。明示カーソルの列の型が合わない FETCH は PLS-00386 です。
  - 実行時のエラー：動的文字列で開いた弱いカーソル変数と EXECUTE IMMEDIATE は、列が少ないと ORA-01007、多いと ORA-00932。varray の上限を超える行は ORA-22165。長すぎる値は ORA-06502「Bulk Bind: Truncated Bind」、精度を超える数は ORA-06502「Bulk bind: Error in define」です。
  - 拒否するもの：レコードまたはコレクションのフィールド、BOOLEAN との間の変換、変換できない値（[evidence.md](evidence.md#plsql-cursors)、`tests/cases/bulk_records.toml`）。
- まだ拒否するもの：USING・BULK COLLECT・INTO 付きの静的な OPEN FOR 問合せ（Oracle の SQL パーサーは ORA-03049 で拒否します）。
- テスト：`crates/cobaltite-plsql/tests/cases/cursors.toml`（Oracle Database Free 23.26.4 と照合）、`cursors_and_dynamic_sql_by_the_interpreter`（crates/cobaltite-interp/tests/sql）。

レコードと %ROWTYPE（LR 23 第 5 章 "Using %ROWTYPE"、第 6 章 "PL/SQL Collections and Records"、第 14 章 "%ROWTYPE Attribute"、"Record Variable Declaration"）：RECORD 型とコレクションは第 6 章のとおりです。表またはビューの `T%ROWTYPE`、明示カーソルの `c%ROWTYPE`、強い REF CURSOR の `v%ROWTYPE` はレコードで、フィールドの名前と型は列（NUMBER、VARCHAR2、CHAR、DATE、TIMESTAMP、RAW、ROWID、BOOLEAN。NCHAR と NVARCHAR2 は長さを文字数で持ち、INTERVAL YEAR TO MONTH と INTERVAL DAY TO SECOND は年または日と小数秒の精度を持ちます）と同じです。弱い REF CURSOR と SYS_REFCURSOR は行型を持ちません（変数の位置に PLS-00320 で、コンパイルを終わらせます）。データベースがないときは `SELECT * FROM T` とカーソルの問合せの列を `columns` 付きの答えから取ります（上記）。なければ %ROWTYPE は理由付きで拒否します。二つの %ROWTYPE レコードとカーソル FOR ループのレコードは、フィールドの種類と順序が同じなら互換で、同じフィールドの種類の RECORD 型とも互換です。二つの TYPE RECORD 型は互換ではありません。SELECT INTO、RETURNING INTO、FETCH INTO、EXECUTE IMMEDIATE INTO は行を位置の順にレコードのフィールドに入れ、代入と同じく変換します：列がフィールドより少ないと ORA-00913（INTO リストの後のトークンの位置）、多いと ORA-00947。レコードがほかのターゲットと一緒にあると、SELECT INTO は PLS-00494 と ORA-03056、FETCH は PLS-00597。明示カーソルまたは強いカーソル変数の列が違うと PLS-00394 です。ない表は表名の位置に PLS-00201 です（[evidence.md](evidence.md#plsql-records)、`tests/cases/rowtype.toml`）。

ブロックの RAW 値（SQL Language Reference 23 の HEXTORAW と RAWTOHEX、PTR 23 の UTL_RAW の章）：

- 式の中の HEXTORAW と RAWTOHEX、UTL_RAW（SYS.UTL_RAW とも）の関数と定数 BIG_ENDIAN、LITTLE_ENDIAN、MACHINE_ENDIAN：ビット、バイト、比較、連結、変換、複製、上書き、範囲の関数、テキスト・BINARY_INTEGER・NUMBER・BINARY_FLOAT・BINARY_DOUBLE との変換、AL32UTF8・UTF8・WE8ISO8859P1・US7ASCII の間の CONVERT。パッケージ内のエラーには Oracle が返す SYS.UTL_RAW の行が付きます（[evidence.md](evidence.md#plsql-utl-raw)）。
- 拒否するもの：UTF-8（CAST_TO_VARCHAR2）や AL16UTF16（CAST_TO_NVARCHAR2）として妥当でないバイト、NaN と無限大、その他の文字セット。
- テスト：crates/cobaltite-plsql/tests/cases/utl_raw.toml（Oracle Database Free 23.26.4 と照合）。

ブロックの BINARY_FLOAT と BINARY_DOUBLE（LR 23 第 3 章、SQL Language Reference 23 第 2 章と第 7 章）：

- 型、SIMPLE_FLOAT と SIMPLE_DOUBLE、リテラル `1.5f` と `2d`、BINARY_FLOAT_NAN や BINARY_DOUBLE_INFINITY などの定数。
- NaN と無限大を含む IEEE の算術と比較、IS [NOT] NAN と IS [NOT] INFINITE。
- NUMBER、PLS_INTEGER、テキストとの Oracle のテキスト形式（`1.5E+000`）での変換、TO_BINARY_FLOAT、TO_BINARY_DOUBLE、NANVL、TO_CHAR、TO_NUMBER、DATE に日数を足すこと。
- 静的 SQL でのこの二つの型の変数と列。
- 拒否するもの：無限大か 1.0E+126 以上の値を NUMBER に入れること（Oracle は `~` と表示される NUMBER にする）、この二つの型のほかの SQL 関数、CAST、その列の BULK COLLECT（[evidence.md](evidence.md#plsql-binary-float)）。
- テスト：crates/cobaltite-plsql/tests/cases/binary_float.toml（Oracle Database Free 23.26.4 と照合）。

セッション関数 USER、UID、SYS_CONTEXT、SYS_GUID（SQL Language Reference 23 第 7 章）は、`connect` があればデータベースから、なければ `[database.session]` から値を取ります：

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"

[database.session]
user = "COBALTITE"        # USER と SYS_CONTEXT('USERENV', 'SESSION_USER')
uid = 136                 # UID と SYS_CONTEXT('USERENV', 'SESSION_USERID')

[database.session.userenv]
CURRENT_SCHEMA = "APP"    # SYS_CONTEXT('USERENV', 'CURRENT_SCHEMA')
PROXY_USER = false        # false は NULL
```

- `user` はテキスト、`uid` は 32 ビットの整数です。`userenv` には、プログラムが問い合わせる USERENV のパラメータごとにテキスト、または NULL を表す `false` を書きます。名前は大文字でも小文字でもよく、一度だけです。
- `userenv` の名前が USERENV のパラメータでない（SQL Language Reference 23、SYS_CONTEXT、Table 18。Oracle Database Free 23.26.4 が受け付けるもの）と、ファイルを読む時点でエラーです：その呼出しは ORA-02003 になるからです。
- ほかの値から導くのは二つだけで、マニュアルが同じだと述べるものです：SESSION_USER は `user`、SESSION_USERID は `uid` の数字です（Table 18 の “the session user (the user who logged on)”、つまり USER と UID が指すユーザー）。`userenv` に書けばそちらが優先します。
- データベースがないとき、理由付きで拒否するもの：SYS_GUID（データベースだけが生成します）、USERENV 以外の名前空間、ファイルにない値。
- `[database.session]` を `connect` と一緒に書くと、ファイルを読む時点でエラーです（そのときはデータベースが答えます）。`plsql = "interpreter"` がない場合も同じです。
- データベースの有無にかかわらずインタープリター自身が行うこと：パラメータでない名前の ORA-02003、長さの変換（ORA-01722 と Oracle の詳細行）、NULL の引数や 1 から 4096 の外の長さで NULL、長さが残すバイト数、コンパイルエラー（PLS-00306、PLS-00221、PLS-00321、PLS-00382）（[evidence.md](evidence.md#plsql-session-functions)）。
- Java のランタイムは同じキーで `[database.session]` を読み、同じものを同じメッセージで拒否します。PL/SQL インタープリターはまだありません（todo.md 項目 39）。
- テスト：crates/cobaltite-plsql/tests/cases/session.toml（Oracle Database Free 23.26.4 と照合。`database = true` のケースはデータベースにつないだインタープリターでも実行）、`session_functions_by_the_interpreter`（crates/cobaltite-interp/tests/sql）、`session_values_of_the_description`（crates/cobaltite-description）、`database_and_its_session_read_the_same_in_rust_and_java`（crates/cobaltite-java/tests/descriptions.rs）。

ブロックに渡すホスト表（Pro\*COBOL Programmer's Guide 10.2、6-10 から 6-13）は `INDEX BY BINARY_INTEGER` の PL/SQL 表です：ホスト表の 1 から n 番目の要素がその PL/SQL 表の 1 から n 番目の要素で、ブロックは実行後の PL/SQL 表と同じ数の要素を返します。

- ブロックは `:T(i)` を要素として読み書きし、ブロック内の SQL 文でも（値として、または `SELECT ... INTO` の対象として）使えます。`:T` だけなら表全体です（Pro\*COBOL はサブプログラムの表にバインドします）。インタープリターはブロックの `:T(i)` を受け付け、文法（SQL.kg：`plsqlHostParameter`、`comparand` と SELECT の INTO の対象）も受け付けます。
- 要素の型はデータベースがバインドするものと同じです（Pro\*COBOL Programmer's Guide 10.2、6-11、Table 6-1）：数値のホスト表は NUMBER、PIC X のホスト表（CHARF）は CHAR(2000)、PICX=VARCHAR2 または EXEC SQL VAR VARCHAR2 は VARCHAR2(8000) です。
  - CHAR の要素は OCI が渡した値の長さ、および同じ表の別の要素からコピーした長さを保ちます。それ以外の値を代入すると 2000 文字に空白で埋めます（実測：長さ 1 の "C" に `LENGTH(:T(3))` は 1、`:T(2) := 'ZZ'` は 2000 文字）。
  - 1 から n の範囲外の要素を読むと NO_DATA_FOUND です。書くと、ブロックがホスト表を返すときに ORA-06513 になり、そのときはどのバインド変数も返しません（実測）。
  - データベースの経路（OCI）では、先頭以外の要素が 2000 文字に埋められ先頭がそうでないとき ORA-01405 にもなります。マニュアルに書かれていない動きで、インタープリターは PL/SQL の意味のままにします（[evidence.md](evidence.md#plsql-host-tables)、todo.md の項目 40 に未決）。
- ブロックの外のホスト表の文（SELECT INTO、FETCH、INSERT、UPDATE、DELETE、MERGE）は前と同じです：`connect` があればデータベース、なければ入力の記述の答えです。`connect` があれば、インタープリターがブロックを、データベースがこれらの文を実行します。
- テスト：`host_tables_in_blocks_by_the_interpreter`（crates/cobaltite-interp/tests/sql）、`host_tables_in_blocks`（crates/cobaltite-parser/tests/plsql.rs、文法）、apps/cobaltite-cli/tests/oracle/hosttab（答え、データベース、データベースとインタープリターで実行）。

インタープリターのケース（Oracle Database も同じものを実行します）は `crates/cobaltite-plsql/tests/cases/*.toml` にあり、二つ目の実装も実行できます。各 `[[case]]` が持つのは：

| キー | 意味 |
|---|---|
| `name`、`manual` | 何を示すか、マニュアルのリリースとページ |
| `block` | ブロックの本文。バインド変数 `:1`、`:2` …… は最初に現れる順 |
| `binds` | バインド変数ごとに一つ、その順：`type = "number"`、`"text"`、`"date"`（`YYYY-MM-DD HH:MI:SS`）、`"boolean"`（`TRUE`、`FALSE`）、`"raw"`（十六進の文字）のいずれか、`value` はテキスト、NULL なら省く |
| `gives` | ブロックの後のバインド変数の値：`{ value = "..." }`、NULL は `{}` |
| `error`、`message` | ORA 番号とメッセージの各行。`...` で終わる行は行頭、最後の行 `...` はその後に任意の行があることを表す |
| `refused` | `not supported yet` メッセージの一部。Oracle Database は実行しない |
| `oracle = false` | マニュアルが決めていて Oracle Database Free 23.26.4 が違う動きをするケース。Oracle Database は実行しない |
| `database = true` | SQL にデータベースが要るケース。インタープリターは Oracle Database と一緒に実行し、ファイル先頭の `setup` と `cleanup` の文がその表を作り、削除する |

### T-SQL インタープリター

調査済みで、今は実装を予定していません。ユーザーが 2026-12-22 に実装を見送り、下の設計は着手するときのために残しています。OpenESQL のプログラムが `CALL` か `EXECSP` で呼ぶ SQL Server のストアド プロシージャのための T-SQL インタープリターです（iaq1742951816041、gmc1742952483983）。PL/SQL インタープリターを手本に、独自の crate に置く想定です。調査、範囲、版、テスト、拒否するものは [evidence.md](evidence.md#tsql) にあります。

- `[database] tsql = "database" | "interpreter" | "mock"`（名前は提案）。Pro\*COBOL の `plsql` と同じです。`"interpreter"` には `kind = "sqlserver:2017"`、`"sqlserver:2019"`、`"sqlserver:2022"`、`"sqlserver:2025"` のどれかが要ります。Microsoft Learn の Transact-SQL リファレンスの版であり、Visual COBOL 12.0 の OpenESQL がテストされた版です（txg1742951277566）。
- インタープリターはプロシージャの本体を実行します。変数、IF と WHILE、RETURN、他のプロシージャの EXECUTE、TRY...CATCH、RAISERROR、THROW、PRINT、その版の組み込み関数です。本体の SQL 文は、一時テーブルも含めて、`connect` があればデータベースに、なければ回答に渡します。自前の SQL エンジンはありません。
- プロシージャがプログラムに返すのは、戻り状態（`:R = CALL`）、出力パラメーター、結果セット（CALL のカーソル、`GET NEXT RESULT SET`）、メッセージです。SQL Server の規則に従います。PRINT は SQLSTATE 01000、重大度 11 以上の RAISERROR は 42000 です（OpenESQL の規則で SQLCODE 1 と -10000、fne1742952527671）。これらの SQLSTATE は 2017 と 2019 の SQL Server Native Client のページによるもので、2022 と 2025 については推論です。
- 最初から拒否するもの：NULL の RETURN（その警告の SQLSTATE を示すページがない）、カーソルの出力パラメーター、カーソルとして呼んだプロシージャの出力ホスト変数、THROW とインタープリター自身が起こすエラーの SQLSTATE、データベースなしでのテキストの比較（バイナリの照合順序を除く）。

### OpenESQL

`sql = "openesql"`（`--sql openesql`）とすると、Micro Focus のプリコンパイラ OpenESQL の文も実行されます。ソースに指令 `SQL` があるときも同じです。その既定が `DBMAN=ODBC` だからです（Visual COBOL 11.0 の HRDBRHSQLO0H）。組み込みの `SQLCA` にはやはり `sql = "openesql"` が要ります。

#### 文の結果を変えるオプション

- `CHECKSINGLETON`、`NOCHECKSINGLETON`、`ANSI92ENTRY`（下記）。
- `CLOSE_ON_COMMIT=NO` と `CLOSE_ON_ROLLBACK=NO` は `COMMIT` と `ROLLBACK` の後もカーソルを開いたままにします（GUID-A6D23CA1、GUID-773F494B）。ただし `ANSI92ENTRY` は `WITH HOLD` でないカーソルを閉じます（HRDBRHSQLO05）。
- 開いているカーソルの `OPEN` は、それを閉じてからもう一度開き、`CHECKDUPCURSOR` があれば記述を見ずに -19516 と `24000` を返します。ただし `ANSI92ENTRY` があるときは、そのとき何が起こるかをページが述べていないため拒否します（HRDBRHSQLO0A）。
- `PIC X` のホスト変数は最初の NUL までが送られ、`ALLOWNULLCHAR` があれば全体が送られます（HRDBRHSQLO04）。
- `CURSORCASE` があればカーソル名は書いたとおりに大文字と小文字を区別し、なければ区別しません（HRDBRHSQLO0F）。
- `BEHAVIOR` は、`SCROLL`、`KEYSET`、`DYNAMIC`、`STATIC`、`FORWARD` のいずれとも宣言していないカーソルがスクロールするかを決めます。既定の `OPTIMIZED` と `MAINFRAME` では `FOR UPDATE` でなければ読み取り専用、`ANSI` では `FOR READ ONLY`（または `DECLARE` の `READ ONLY`）でなければ更新可能です。読み取り専用のカーソルは前にしか進まず、更新可能なものは `KEYSET` か `DYNAMIC` でスクロールします（HRDBRHSQLO08、GUID-F656FCDD、GUID-0B03FC41）。
- `BEHAVIOR` と `TARGETDB` の後では、そのプリミティブ指令 `DEF_CURSOR`、`RO_CURSOR`、`UPD_CURSOR` がこれを変え、事前取り込み、並行性、分離のためのものはここでは何も変えません。それらより前に書いたものは、その後でしか動作しないため拒否します（RHDBRHSQLO09F008）。
- `BEHAVIOR=UNOPTIMIZED` は以前の製品の動作に戻します。読み取り専用と宣言していないカーソルはスクロールと更新ができ、カーソルは `CLOSE_ON_COMMIT` と `CLOSE_ON_ROLLBACK` の値にかかわらず `COMMIT` と `ROLLBACK` の後も開いたままです。これと一緒には次を拒否します。
  - `FOR READ ONLY` のカーソルをスクロールする `FETCH`。スクロールするかをどのページも述べていないため。
  - プリミティブ指令。`BEHAVIOR` の表に `UNOPTIMIZED` の列がないため。
  - トランザクションの終わりにカーソルを閉じる `ANSI92ENTRY`。どちらが優先するかをどのページも述べていないため。
  - `SET SCROLLOPTION`。このときに限り、後で宣言するカーソルがスクロールするかを実行時に決めるため（HRDBRHESQL0Y）。このとき後のカーソルを読み取り専用にする `SET CONCURRENCY READONLY` も同じです（HRDBRHESQL0V）。
  - これらのカーソルがスクロールするのは `SET SCROLLOPTION` の既定 `DYNAMIC` によります。HRDBRHESQL0Y は ODBC ドライバーに `DYNAMIC` がなければ `FORWARD` になるとし、HRDBRHESQL0V はドライバーに `LOCKCC` がなければ同時実行が `READONLY` になるとしています。記述を使うときドライバーはないため、そうしたドライバーを前提とするプログラムはそのとおりには動きません。
  - ページ：HRDBRHSQLO08、GUID-643BE97C と GUID-F83D3B45（Enterprise Developer 2.3）、GUID-A6D23CA1、GUID-773F494B、HRDBRHSQLO05。
- `AUTOCOMMIT`、`TRANSACTION=AUTO`、`ESQLVERSION=2.0` は各文の後でコミットします。`ESQLVERSION=2.0` は `CURSORCASE` も設定します。このコミットで開いているカーソルが閉じるかはどのページも述べていないため、そのカーソルの `FETCH` には `COMMIT` の後と同じく専用の応答が要ります。
  - `SET AUTOCOMMIT OFF` と `ON` はその接続について指令を上書きします。オートコミット モードでは `BEGIN TRANSACTION` がトランザクションを開始し、次の `COMMIT` か `ROLLBACK` で終わります。
  - モードは接続ごとです。`CONNECT` は指令のモードで接続を始め、`SET CONNECTION` と `AT` が接続を選び、`DISCONNECT` と `CONNECT RESET` が接続を終えます。ホスト変数で名前を付けた接続は追跡しないため、ある接続が独自のモードを持った後はホスト変数を使う `CONNECT`、`SET CONNECTION`、`DISCONNECT` を拒否し、ホスト変数で現在の接続を選んだ後は `SET AUTOCOMMIT` と `BEGIN TRANSACTION` を拒否します。
  - `2.0` の後に別の値の `ESQLVERSION` を書くと拒否します。ページは各値が何を設定するかを述べますが、後の値が `AUTOCOMMIT` と `CURSORCASE` を取り消すかは述べていないためです。
  - ほかの文はそれがないときと同じに実行します。
  - ページ：HRDBRHSQLO06、GUID-89019343、HRDBRHSQLO0K。

#### ここでは何も変えないオプション

- `DBMAN=ODBC`、`NOAUTOCOMMIT`、`STMTCACHE`、`PREFETCH`、`CONNECTIONPOOL`、`THREAD`（スレッドは 1 つ）、トレース（`CTRACE`、`HSFTRACE`、`ODBCTRACE`、`TRACELEVEL`）。
- コンパイルのためだけのもの：`CHECK`、`FIPSFLAG`、`DB`、`PASS`、それにプリコンパイラが SQLDA をホスト変数とみなさないようにするだけの `USER-SQLDA`（GUID-80529280）。
- `PICXBINDING`。`PIC X` のホスト変数が送るものの末尾の空白か、空白だけのものに空の文字列を送るかを変えるだけで、答えはこれらを区別しないからです（Oracle がそれを NULL として保存するのはデータベースの動作です）。ただし `ALLOWNULLCHAR` があるときは `PICXBINDING=DEFAULT` だけを受け付けます（GUID-B62C5427）。
- `TARGETDB`。プログラムが得るものについては、OpenESQL 自身が付ける `FOR READ ONLY` を残すか除くかだけです（HRDBRHSQLO12）。ほかのどのオプションを受け付けるかも決めます。`BEHAVIOR` の前には `DB2` か `ORACLE` が要り、`ORACLE` は `UPD_CURSOR=DYNAMIC` と併用できません（下の拒否を参照）。`MSSQLSERVER`、`PGSQL`、`PGSQLAWS` は拒否します。
- ODBC に渡す数値の文字列の小数点である `DECDEL`（答えは数値を値で比べるため。HRDBRHSQLO0I）。
- プリコンパイラが COBES0125 と COBES0112 を報告するかを決めるだけの `ARRAYCHECK` と `NOARRAYCHECK`。表でないホスト変数にインジケーターの表を使うと、プリコンパイラはこれらを誤って出すことがあります（GUID-3970CF2B、GUID-5C18BD3D、HRDBRHSQLE0L）。そのとき集団項目は、BKDBDBEDB2S011 のとおり順にインジケーターを得ます。

#### 拒否するオプション

- `DBMAN=JDBC`。JVM COBOL 用だからです。
- `NIST`。ページが ANSI 92 エントリ レベルの NIST 解釈に従うことしか述べていないからです（HRDBRHSQLO0R。Server Express 4.0 SP2 も同じで、2026-12-17 の検索でも Visual COBOL 2.3 から 5.0 のページにそれ以上の記述はありませんでした）。
- `TARGETDB=MSSQLSERVER`。そのとき既定の `BEHAVIOR=OPTIMIZED` で `AUTOFETCH` が有効になり、そのページは `OPEN` のエラーが次の `FETCH` まで延期されることを、一か所では UNIX だけとし、もう一か所ではそう限っていないからです（HRDBRHSQLO07）。
- 前に `DB2`、`ORACLE` または `MSSQLSERVER` の `TARGETDB` がない `BEHAVIOR`。エラーです（COBES0201、GUID-34A47026）。
- `TARGETDB=ORACLE` と `UPD_CURSOR=DYNAMIC` の組み合わせ（順序は問いません）。エラーです（COBES0208、GUID-BE5DA735）。
- Visual COBOL 12.0 が加えた `TARGETDB=PGSQL` と `TARGETDB=PGSQLAWS`（qqt1742952490982）。ここの規則はそれらのない 11.0 に従うためです。
- `ODBCV3`。SQLCODE と SQLSTATE が変わることがあるとページが述べながらどれが変わるかを述べておらず、OpenESQL 自身は `02000`、`21000`、`24000` を返し、`ANSI92ENTRY` のページでは `ODBCV3` がその `24000` の 1 つを `07005` に変えるからです（HRDBRHSQLO0U、HRDBRHSQLO05）。

ほかのオプションは後述の `ERRORMAP` の後にあります。

#### 回答

その答えは上の表のとおりです。

| 文 | 必要なもの |
| --- | --- |
| `BEGIN TRAN`、`SYNCPOINT`、`RESET CONNECTION`、`BIND CONNECTION`、`SET AUTOCOMMIT`、`SET SCROLLOPTION` とほかの設定 | `sqlcode`、または `other-sql` の値 |
| `SET :H = CURRENT CONNECTION`、`GET HDBC INTO :H`、`CONNECT ... RETURNING :H`、`INTO :H DELETE ... OUTPUT ...` | 1 行の `rows` |
| `:R = CALL P(...)` | `CALL ... INTO` と同じ：1 行の `rows` と、パラメーターの `sets` |
| `EXECSP P :A OUTPUT` | `CALL` と同じ：`sqlcode` と `sets` |
| `CALL`、`EXECSP`、`QUERY ODBC`、`INSERT ... OUTPUT` のカーソルの `OPEN` | `rows`。`statement` にはその文を書きます |
| 表のある `FOR :N CALL P(:A, :B)` | 表のある `INSERT` と同じく答えは 1 つ。`with` が要素（`"A(1)"`）を、`sets` が対象の行の要素を与えます |
| `GET NEXT RESULT SET FOR C` | 要りません。最初より後の結果セットは `OPEN` の答えの `result-sets` に書きます |

```toml
[[sql]]
statement = ":RC = CALL GETDEPT(:EMP IN, :DEPT OUT)"
rows = [[0]]
sets = { DEPT = "SALES" }
```

ストアド プロシージャは複数の結果セットを返せます（GUID-B5756FC8、BKDBDBESQLS017）：

- `rows` が最初のもの、`result-sets = [[["C"]], []]` がその後のもので、それぞれ行のリストです。
- ある結果セットの最後の行の後、`FETCH` は `GET NEXT RESULT SET` が次の結果セットを使えるようにする（0 を返す）まで 100 を返します。次がなければ 100 と `02000` を返します。
- その前の `AT` は拒否します。ページは、それがないときにカーソルのデータベースで実行することしか述べていないからです。

それぞれ `;` を後に付けた複数の問い合わせのカーソルは、問い合わせごとに結果セットを返します（GUID-F76DC9CA）。その `statement` は `"SELECT A FROM T; SELECT B FROM U;"` のように問い合わせ全体の文字列です。その `OPEN` の答えでは、最初の結果セットを `rows` に、ほかを `result-sets` に書きます。

#### 日付と時刻

データベースの日付、時刻、タイムスタンプは、ISO 8601 の形で `{ date = "2026-12-07" }`、`{ time = "13:05:09" }`、`{ timestamp = "2026-12-07 13:05:09.123456" }` と書き、行と `with` で使えます。OpenESQL だけのもので、得られるのは `PIC X` のホスト変数だけです。既定では書いたとおりに得ます（GUID-E8BBD698、GUID-33CA5D04、GUID-E47A78EC、GUID-CEFF4D8D、GUID-B051F24F、GUID-297498B4）：

- `DATE`（`USA` は mm/dd/yyyy、`EUR` は dd.mm.yyyy）と `DATEDELIM` が日付を変えます。
- `TIME`（`ISO` と `EUR` は hh.mm.ss、`USA` は hh:mm AM または PM）と `TIMEDELIM` が時刻を変えます。`TIME=USA` は午前 1 時より前の時刻を拒否します。ページは 00:00 AM を特例としながら、そのような時刻を 12 とするか 00 とするかを述べていないからです。
- `TSTAMPSEP` がタイムスタンプの日付と時刻の間の文字を変えます。`TSTAMPSEP='-'` では yyyy-mm-dd-hh.mm.ss です。小数部の桁数はプラットフォームによるので、セルのとおりにします。

`DETECTDATE`（`CLIENT` または `PICX`）があると、送る `PIC X` のホスト変数にこれらの形の日付、時刻、タイムスタンプがあれば ISO 8601 の形で送り、`with` はその形に対するものです。`TIME=USA` では分を省略でき、AM と PM は大文字でも小文字でもよく、前に空白が要ります（HRDBRHSQLO0J）。

- `DETECTDATE=SQLTYPE` は `SQLTYPE` のホスト変数だけのもので、それらはもうこれに依存しません。
- `DETECTDATE=SERVER` は、どのホスト変数が日付や時刻の列に対応するかをデータベースに尋ねるので拒否します。

#### エラー マップ

`ERRORMAP=NAME` があると、0 以外の SQLCODE か `00000` 以外の SQLSTATE で終わった文は、その SQLCODE、SQLSTATE、メッセージを `error-maps` のエラー マップ `NAME` から得ます。名前は書いたとおりに大文字と小文字を区別します（GUID-E6B632EE、GUID-7736738D）。`WHENEVER` は新しい SQLCODE を見ます。

- レコードは .emap ファイルのもので、それぞれ 1 つの文字列です：SQLCODE、SQLSTATE、メッセージが含むべき部分、新しい SQLCODE、新しい SQLSTATE、そしてあれば新しいメッセージ。
- 0 と `00000` はどの SQLCODE と SQLSTATE にも、空のメッセージ部分はどのメッセージにも当てはまります。含むべき部分は大文字と小文字を区別して探し、一重引用符か二重引用符で囲んだ値はコンマを含むことができ、空白も保ちます。
- 文に当てはまる最初のレコードを使います。新しいメッセージが `~` ならメッセージは空白になり `SQLERRML` は 0、なければ元のメッセージのままです。
- 拒否するもの：含むべき部分としての `~`（ページが `~` をメッセージの変わる先としてしか述べていないので）と `SET ERRORMAP`。

```toml
[error-maps]
PgMap = ["1, 21000, , -811, 21000", "0, 00000, 'duplicate', -803, 22002, Unique constraint violation"]
```

#### ほかのオプション

ほかのオプション（HRDBRHSQLO03）。OpenESQL にないオプションは拒否します。

受け付けるものと、ここでの動作：

- `PICXBINARY` があると、`PIC X` のホスト変数はバイナリ列（`{ hex = "..." }`）のバイトをそのまま、その長さだけ得ます。ない場合（既定）は、そのとき何を得るかをページが述べていないので拒否します。ただし `SQL TYPE IS BINARY(n)` の項目はそれを得ます（GUID-4C913416）。
- `TESTSQLSTATE` があると、`WHENEVER` はその例のとおり SQLSTATE のクラスで判断します：01 は `SQLWARNING`、00、01、02 以外は `SQLERROR` です。そのときエラーの答えには `sqlstate` が要り、`CONTINUE` 以外の `WHENEVER NOT FOUND` は、例にそのコードがないので拒否します（GUID-299C4668）。
- `GEN-HV-FROM-GROUP` があると、`FETCH` か単一行 `SELECT` の `INTO` の後の、集団項目を含む集団項目は、その基本項目を順に並べたものです。ないとき、またほかの場所では、プリコンパイラが COBES0103 を出すので拒否します（GUID-244188B3）。
- `GEN-SQLCA` があると、プログラムは `EXEC SQL INCLUDE SQLCA` が与える SQLCA を、その文を書かずに持ちます（GUID-F3AFCCF2。テスト `gen_sqlca_of_open_esql_guid_f3afccf2`）。
  - レイアウトと値は SQLCA データ構造体のものです（HRDBRHESQL15）。名前は、それを含む集団項目で修飾できます。
  - プログラムが `SQLCA` を自分で宣言しているときは拒否します。定義が複数あるのはエラー COBES0003 で（HRDBRHSQLE01）、ページが同等とする STDSQL(YES) もそれを禁じています（Db2 12 SQL Reference SC27-8859-02、"SQL standard language"）。
  - プログラムが `SQLCODE` か `SQLSTATE` をレベル 01 か 77 で自分で宣言しているときは、これらの名前はプログラム自身の項目を指し、`EXEC SQL` 文ごとにその後で SQLCA の対応するフィールドの値を受け取ります。SQLCA は自分のフィールドを別の名前で持ち、プログラムが宣言していない方を定義します（BKDBDBESQLS015、GUID-F3AFCCF2 "equivalent to STDSQL(YES)"、Db2 12 SQL Reference SC27-8859-02、"SQL standard language"、p. 334-335。テスト `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`、`gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca_guid_f3afccf2`、[証拠](evidence.md#openesql-gen-sqlca)）。
  - その `SQLCODE` が `PIC S9(9)` の `BINARY`、`COMP`、`COMP-4`、`COMP-5` のどれでもないとき、`SQLSTATE` が `PIC X(5)` でないとき、どちらかが `OCCURS` を持つとき、集団項目の中にあるとき、二度宣言されているとき、WORKING-STORAGE SECTION と LOCAL-STORAGE SECTION の外にあるときは拒否します。Micro Focus のページはそのピクチャを述べておらず、これは STDSQL(YES) での Db2 の規則です（Db2 12 Application Programming and SQL Guide SC27-8845-02、p. 323-324。テスト `gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`）。
  - そのときプログラムが SQLCA 自身のフィールドを `SQLCODE OF SQLCA` のように参照すると拒否します。そこでは別の名前（Db2 では SQLCADE）で、どの Micro Focus のページもその名前を述べていません。
  - プログラムがその SQLCA のほかの名前（`SQLERRD`、`SQLWARN0`、`SQLEXT` など）を自分で宣言しているとき、または `EXEC SQL INCLUDE SQLCA` で取り込んでいるときも拒否します。そのとき名前は二度宣言され、どちらを指すかはどのページも述べていません。
  - 入れ子プログラムでは拒否します。OpenESQL は入れ子プログラムをサポートしません（COBES0004）。
  - Java はまだ対応しておらず、そのようなプログラムを拒否します。

次のものはここでは何も変えません：

- 文を SQL Server のストアド プロシージャにする `ACCESS` と `BIND`（GUID-1C2B755B、GUID-ABD2838D）。
- プリコンパイラが認識できない `SELECT` をサーバーに渡す `ALLOWSERVERSELECT`（答えは書いたとおりの文に対するものなので。GUID-800C6712）。
- 既定の `CONCAT=33` と `NOT=172`。
- `DESCRIBEDTCHAR`、`DESCRIBEDTREC`、`DESCRIBEVARCHAR49`、`DESCRIBEVARCHARPICX`（`columns` の `type` は `DESCRIBE` が入れる SQLTYPE そのものなので。GUID-158F8CE2、GUID-D9FDAD96、GUID-AE7E4012、GUID-56744C9F）。
- `ESQLVERSION=1.0`、`3.0`（既定）、`3.1`（`SET CONCURRENCY` と `SET SCROLLOPTION` の既定を変えるのは 2.0 だけで（HRDBRHESQL0V、HRDBRHESQL0Y）、3.1 は詳しいメッセージを出すだけなので。HRDBRHSQLO0K）。`ESQLVERSION=2.0` は上記。
- プリコンパイラが作るコードだけにかかわる `GEN-CC2`、`GEN-CLASS-VAR`、`IGNORE-NESTED`、`JIT`、`PRE`、`OPTPER`（GUID-0891C8D3、GUID-8D21CEC7、HRDBRHSQLO0O、HRDBRHSQLO16、HRDBRHSQLO0X、GUID-5F42D98C）。
- コンパイル時の `CHECK` のための `IGNORESCHEMAERRORS`（GUID-5F8603A6）。
- プログラムが異常終了したときにデータベースを保護する `INIT=PROT`（HRDBRHSQLO0P）。
- SQL Server が結果セットを送る方法と ODBC の配列バインドである `MARS`、`PARAMARRAY`、`RESULTARRAY`（HRDBRHSQLO17、HRDBRHSQLO0V、HRDBRHSQLO10）。
- 既定の `ODBCVER=20`（GUID-0D50DB78）。
- メモリとロックの `OPTIMIZECURSORS=YES`（GUID-9800783A）。
- 指すオプションそのものである `OPTION=`（GUID-B3314EA8）。
- データベースのメッセージ中のホスト変数名である `QUALFIX`（GUID-A06C691A）。
- 文は `RETURN-CODE` を変えないので `SAVE-RETURN-CODE`（GUID-9EF40673）。
- 既定の `TRANSACTION=LOCAL`（GUID-89019343）。
- ODBC のカーソル ライブラリの `USECURLIB`（HRDBRHSQLO15）。
- PostgreSQL と MySQL が位置指定の `UPDATE` と `DELETE` に必要とするものである `WHERECURRENT`（GUID-DC52546D）。

拒否するもの：

- ほかのコードの `CONCAT` と `NOT`（そのとき文字が文の中で何になるかをページが述べておらず、`CONCAT` のページは `|` に 33、つまり `!` を挙げているので。HRDBRHSQLO0C、HRDBRHSQLO0S）。
- SQL-INIT-FLAG の PICTURE も値もどのページも述べていない `GEN-INIT-FLAG`（HRDBRHSQLO0N）。
- 最初に接続する `INIT`（失敗したときにプログラムが何を得るかをページが述べていないので）。
- `DBMAN=JDBC` だけの `JNDI` と `JNDIENC`（GUID-32A34C25）。
- `ODBCV3` と同じく `ODBCVER=30` と `38`。
- Visual COBOL 3.0 より前の動作にする `OPTIMIZECURSORS=NO`。
- ページが名前を挙げるだけの `OPTION=OPTIMIZESPCURSORS`。
- そのとき `RETURN-CODE` が何を得るかをページが述べていない `NOSAVE-RETURN-CODE`。
- 答えにない SQL Server の情報メッセージを書く `SPDISPLAY`（GUID-542FD1FD）。
- 分散トランザクション マネージャーを使う `TRANSACTION=GLOBAL` と `MIXED`（GUID-89019343）。
- Enterprise Server リージョンの XAR の接続である `XAID`（GUID-61CB4D2C）。

#### OpenESQL が Db2 と異なる点

`OPEN` の行は各 `FETCH` 文が得る行です。開いている間の行の変更を見せる `KEYSET` や `DYNAMIC` のカーソルでも同じです。OpenESQL が Db2 と異なる点：

- `WHENEVER SQLWARNING` は SQLCODE +1 のときです。100 以外のほかの正の値はどの条件にも当たりません。
- 答えに複数の行がある `SELECT ... INTO` は最初の行を残し、答えに `sqlcode` がなければ SQLCODE +1、`SQLSTATE` `21000`、`SQLWARN4` を返します。`NOCHECKSINGLETON` では 0 と `00000` です（HRDBRHSQLO0B）。`CHECKSINGLETON`（-811）か `ANSI92ENTRY`（-1）で答えに `sqlcode` がなければ拒否します。そのときホスト変数が何を受け取るかをページが述べていないからです。
- `FETCH` は取得した行の数を `SQLERRD(3)` に入れます。`FOR :N` と表でも同じです。
- 単独で宣言した `MFSQLMESSAGETEXT`（`PIC X(n)`）は、SQLCODE が 0 でないとき答えの `message` 全体を受け取ります。`SQLERRMC` の 70 バイトを超える部分もです。SQLCODE が 0 ならそのままです（BKDBDBESQLS015）。
- `SQLERRD(1)` と `SQLERRD(2)` はサーバーのエラーの番号と重大度です。記述はそれを与えないため、それを見るプログラムは拒否されます。
- `sqlwarn` は Pro*COBOL と同じく `SQLWARN2` から `SQLWARN4` を設定できます。

まだ拒否するものは [compatibility.md](compatibility.md#プリコンパイラ) にあります。

#### ODBC を通したデータベース

OpenESQL はデータベースを固定しません。ネイティブのプログラムは、実行時に ODBC データ ソースが指すデータベースにつながります。そのため Cobaltite がそれを知るには `[database] kind` が要ります。調査は済みました（2026-12-22）が、まだ実装していません。`sql = "openesql"` は今も回答だけで動きます。検索の記録は [evidence.md](evidence.md#openesql-odbc) にあります。

OpenESQL がデータベースを決める方法：

- ネイティブ コードは ODBC を通ります。ネイティブ コードの既定値 `DBMAN=ODBC` は「任意の ODBC ドライバーとデータ プロバイダーを使用します」「1 つ以上の ODBC データソースに接続します」（Visual COBOL 12.0 の ivi1742952477591 と lnp1742952472170、11.0 の GUID-59EAB9A1）。OpenESQL は "supports access to relational databases using ODBC 3.0-compliant drivers" です（txg1742951277566）。
- データベースは `CONNECT` が指すデータ ソースのものです。DSN、ODBC の接続文字列、または何も指さないときは「デフォルトの ODBC データ ソース」です（12.0 の bcj1764777205979、11.0 の HRDBRHESQL07）。
- `INIT` があると、プログラムは開始時に `DB` が指すデータ ソースへ、`PASS` のログイン情報で接続します。
  - Net Express 3.0 の OpenESQL、7.4 Database Connections：「the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option」（dbesql.htm）。
  - `DB` は「The name of the data source to connect to」（Net Express 3.0 から 4.0、Server Express 2.0 から 5.1 の rhsqlo0g）、ODBC ランタイムでは「ODBC DSN」（11.0 の HRDBRHSQLO0G、12.0 の njx1742952484881、12.0 の Linux/UNIX 版のマニュアルでも同じ）です。
  - `INIT` は名前を取りません。値は `INIT`、`INIT=PROT`、`INIT=P` で、「you can use it with the DB and PASS SQL compiler directive options」とあります（12.0 の ibk1742952485065、8.0 の HRDBRHSQLO0P）。
  - `INIT=S` と `INIT=X` は拒否します。ibk1742952485065 の Comments はこの 2 つを挙げますが（「instead of using INIT, INIT=S or INIT=X」）、これは Db2 プリプロセッサーの `INIT` の値です。`INIT[={[PROT|P] | S | X}]` で、`INIT=S` は `INIT` と同じく共有モードで接続し、`INIT=X` は「Generates a CONNECT statement in exclusive mode」（12.0 の pev1742952501134）。
  - OpenESQL の `INIT` の構文には、どのバージョンにもこの 2 つはありません：ibk1742952485065、3.0 から 11.0 の HRDBRHSQLO0P、Server Express 4.0 SP2 の dbesql.htm と 5.1 WP2 の rhsqlo0p の `[NO]INIT`。
  - 概要のページ Database Connections には「INIT - to identify the data source name」「DB - to identify the database」とあります（8.0 と 11.0 の GUID-CFEF4211、12.0 の nbj1742952474252）。そう書くのはこのページだけで、`INIT` には名前を指定できる値がないので、オプション自身のページに従います。
- データベースを選ぶ指令はありません。`TARGETDB` はあるデータベース向けに調整するだけです。「特定のデータ ソースのパフォーマンスを最適化する場合にこの指令を設定します」、既定値は `NOTARGETDB` です（HRDBRHSQLO12。12.0 の qqt1742952490982 は `PGSQL` と `PGSQLAWS` を加えます）。この 2 つは拒否します。ここの規則は 11.0 に従うためです。
- `TARGETDB` が変えるもの：`FOR READ ONLY` を残すのは `DB2` だけです。`AUTOFETCH` は `MSSQLSERVER` でだけ働きます（HRDBRHSQLO07）。`BEHAVIOR` の前には `DB2`、`ORACLE` または `MSSQLSERVER` の `TARGETDB` が要ります（COBES0201、GUID-34A47026）。`UPD_CURSOR=DYNAMIC` は `ORACLE` ではエラーです（COBES0208、GUID-BE5DA735）。どちらのエラーもここでは拒否し、後者は順序を問いません（テスト `behavior_of_open_esql`）。
- Enterprise Developer の `DIALECT`（HCOSS、HCOPG）は Db2 の SQL を T-SQL または PostgreSQL に書き換えます（Enterprise Developer 12.0 の tko1742951800123、ogr1742952786371）。既定値の `DIALECT=NONE` は "Equivalent to not specifying DIALECT" なので受け付けます。`MAINFRAME` と `MIXED` は拒否します。
- `DIALECT` は Enterprise Developer だけのオプションで、Visual COBOL にはありません。
  - Enterprise Developer 12.0 では「SQL Compiler Directive Options - HCOSS」（rtw1742951807493）と「- HCOPG」（aod1742952786018）の下にあり、両製品に共通の一覧（iog1742952486558）にはありません。
  - Visual COBOL 12.0 の目次には、Visual Studio 版にも Linux/UNIX の Eclipse 版にも、`DIALECT` もこの 2 つの一覧もありません。
  - 「Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server. For details, see HCO for SQL Server (HCOSS)」（Enterprise Developer 12.0 の rme1742952214503）。
- 文のプレフィックス（`EXEC SQL [prefix] ...`）は Enterprise Developer の構文です。`[NOPLAN]` は Enterprise Developer が `DIALECT=NONE` で受け付けるとおりに受け付けます。`[MAINFRAME]` と `[NODIALECT]` は、`DIALECT` が `NONE` なので拒否します。
  - プレフィックスは `[NOPLAN]`、`[MAINFRAME]`、`[NODIALECT]` です（omn1742951800388、HCOSS）。HCOPG には `[MAINFRAME]` と `[NODIALECT]` だけです（pul1742952785439）。
  - どちらのページにも「Statement prefixes must be used in conjunction with the DIALECT compiler directive option」とあります。`DIALECT` は Enterprise Developer だけのオプションで（上記）、Visual COBOL には `NOPLAN` も `DIALECT` も載ったページがありません。
  - `NONE` は「Supports only the [NOPLAN] statement prefix」（tko1742951800123）。`NONE` では `[MAINFRAME]` と `[NODIALECT]` は「cause compilation errors」、「However, you can specify the [NOPLAN] prefix on statements of your choice」（yke1742951800539）。この 2 ページは「Equivalent to not specifying DIALECT」である `NONE` そのものについて書いているので、`[NOPLAN]` については依存関係の行より優先します。
  - Cobaltite は Visual COBOL と Enterprise Developer を区別しません。Visual COBOL がプレフィックスをどう扱うかを書いたページはありません。
  - `[NOPLAN]`：「The SQLStatement is not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time」（omn1742951800388）。その Example 1 は `BIND` のバインド スクリプトと `ACCESS` のストアド プロシージャも挙げます。
  - Cobaltite はこれらの出力を作らず、どの文も実行時にデータベースへ渡すので、`[NOPLAN]` の文もほかの文と同じように実行します。これは Cobaltite の決定です：「as dynamic SQL at run time」として扱われる文の結果が、プレフィックスのない同じ文とどう違うかを書いたページはありません。
  - `TARGETDB` が PostgreSQL（`POSTGRESQL`、`PGSQL`、`PGSQLAWS`、qqt1742952490982）のときは `[NOPLAN]` も拒否します。HCOPG の `DIALECT` のページは `NONE` にプレフィックスを挙げず、そのプレフィックスのページにも `[NOPLAN]` がありません（ogr1742952786371、pul1742952785439）。2 つの `DIALECT` のページはここで異なり、`NONE` にどちらが当てはまるかを書いたページはありません。

`kind` が決めるもの（予定）：

| `kind` | データ ソース | 決めるもの |
| --- | --- | --- |
| `"sqlserver"` | Microsoft ODBC Driver for SQL Server | 本物の SQL Server だけです。`CONNECT` の `AS db_name` は接続先のデータベースでもあります（bcj1764777205979） |
| `"sqlserver:V"`、たとえば `"sqlserver:2022"` | 同じ | Cobaltite の T-SQL インタプリタも使えます。そのバージョンの T-SQL リファレンスから作ります |
| `"postgresql"` | psqlODBC | PostgreSQL の `CHAR` は NUL を受け付けないので `ALLOWNULLCHAR` は拒否します（HRDBRHSQLO04）。位置指定の `UPDATE` と `DELETE` には擬似列 `oid` が要ります（GUID-DC52546D） |
| `"mysql"` | MySQL Connector/ODBC | 位置指定の `UPDATE` と `DELETE` には `_rowid` が要ります（GUID-DC52546D） |
| `"db2"` | IBM Db2 ODBC ドライバー | Db2 の SQL |

- OpenESQL は知っている文だけを受け付け、その中の SQL はサーバーのものです。`TARGETDB=DB2` でなければ自分で加えた `FOR READ ONLY` を取り除きます（HRDBRHSQLO12）。認識できない `SELECT` は既定の `NOALLOWSERVERSELECT` ではエラーで、`ALLOWSERVERSELECT` ではそのままサーバーに渡ります（GUID-800C6712）。
  - `NOALLOWSERVERSELECT` では、Cobaltite の文法が知らない `SELECT` は拒否します。OpenESQL がどの `SELECT` を認識するかを挙げるページがないからです。
- ストアド プロシージャはデータベースごとに違います："stored procedure calls are much less portable between data sources than other OpenESQL statements"（yiw1742952217328）。
- `kind` は SQLSTATE と SQLCODE を変えません（下記）。どのドライバーでも OpenESQL の規則です。
- ODBC を通した Oracle は範囲外で、欠けているのではありません。ページはそれを認めていますが、Oracle には Pro\*COBOL（`sql = "oracle"`）があります。

`CONNECT` の書き方（bcj1764777205979、HRDBRHESQL07）：

| 書き方 | ドライバーが受け取るもの |
| --- | --- |
| 1 `CONNECT TO ds [AS name] USER u[.p]` | DSN `ds`、ユーザー `u`、パスワード `p` |
| 2 `CONNECT u IDENTIFIED BY p [AT name] [USING ds]` | 同じ |
| 3 `CONNECT WITH PROMPT` | 拒否 |
| 4 `CONNECT RESET [CURRENT \| DEFAULT \| ALL]` | 切断 |
| 5 `CONNECT DSN conn`、6 `CONNECT USING conn [AS name]` | テキスト `conn` を ODBC の接続文字列として |

- `WITH NO PROMPT` は受け付け、その句のない同じ書き方と同じように接続します。どちらもプロンプトを出しません。これは Cobaltite の決定です：どのバージョンのページにも `WITH NO PROMPT` の説明はなく、`WITH PROMPT` のない書き方がプロンプトを出すかどうかを書いたページもありません。この句は構文図にあるだけです（Server Express 2.0 から 5.1、Visual COBOL と Enterprise Developer 3.0 から 12.0）。
  - プロンプトを出すと書かれているのは `WITH PROMPT` だけです：「To cause the ODBC run-time module to prompt at run-time for entry or confirmation of connection details, use CONNECT WITH PROMPT」（12.0 の bcj1764777205979、Server Express 5.1 WP2 の rhesql07）。
  - わざわざ `NO` と書く構文は、既定が違う可能性を示します。ODBC 自体に、足りない情報があるときだけプロンプトを出すモードがあるからです。句のない書き方がドライバーに何を求めるかを書いた OpenESQL のページはありません。
  - Net Express 3.0 と 3.1 のサンプル connect.app（dbesql.htm）は、「Four tests which perform connects and disconnects using a variety of syntax options」の後の 5 番目のテストでだけダイアログを出します。どのテストがどの構文を使うかは書かれていません。
- 書き方 1、2、6 にも書ける `WITH PROMPT` は、どの書き方でも拒否します。マニュアルはその効果をプラットフォームに委ねています：Windows では ODBC ランタイムのダイアログ、UNIX では Server Express 2.0 から 4.0 が「no effect」とし、Server Express 5.1 と Visual COBOL 12.0 の Linux/UNIX 版のマニュアルは UNIX について何も書きません。Cobaltite はどれか 1 つのプラットフォームの規則を選びません。
  - Windows では ODBC ランタイムがプロンプト、つまりダイアログを出します（上の文）。
  - 「The WITH PROMPT option has no effect in a UNIX environment」（Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 の dbembe.htm）。Server Express 5.1 と Visual COBOL 12.0 の Linux/UNIX 版のマニュアルは同じ構文で、この注記はありません。
  - Oracle OCI では「WITH PROMPT parameter on CONNECT statement (not available on UNIX)」がサポートされないものに入っています（Net Express 5.0、5.0 WS3、5.1 WP1、6.0 と Server Express 2.0、2.0.11 SP1、2.2 SP1、4.0 SP2、5.0、5.1 WP2 の dbesql.htm）。Net Express 4.0 にもこの項目はありますが、「(not available on UNIX)」はありません。
  - 「The CONNECT WITH PROMPT syntax is not supported for applications compiled with SQL(DBMAN=ADO)」（bcj1764777205979）。
- `CONNECT RESET` は、ページが `name` に挙げる `CURRENT`、`DEFAULT`、`ALL` を受け付けます。ページには「指定した接続をリセット (切断) します」とありますが、ほかの名前は拒否します。
- `RETURNING :out` はドライバーが返す接続文字列を受け取ります。
- OS 認証（ユーザーが `/` 1 つでパスワードが空白か省略、またはユーザーがまったくない）は「Oracle、DB2、または SQL Server を使用している場合」にだけ書かれています。`kind = "postgresql"` か `"mysql"` では拒否します。
- このとき `[database]` の `connect` は既定のデータ ソースです。データ ソースのない `CONNECT` と `INIT` に使います。
- データベースがあれば `INIT` を受け付けます。開始時の接続に失敗すると SQLCODE -1、「自動接続エラー」です（hqm1742952528237、HRDBRHESQL17）。そのときの SQLSTATE はどのページにもないため、`INIT` の失敗のあとで SQLSTATE を読むプログラムは拒否します。
- OpenESQL 自身のエラー（12.0 のメッセージの hqm1742952528237）：-19701 と -19702 は存在しない接続、-19703 は接続を確立できなかったこと、-19707 は名前の重複です。

SQLCODE と SQLSTATE はドライバーの診断情報から来ます：

- SQLSTATE はドライバーが返す値です。クラス `01` は警告で SQLCODE は 1、`IM` 以外のほかのクラスはエラーで SQLCODE は -10000 です（12.0 のメッセージの fne1742952527671、11.0 の HRDBRHESQL16、Server Express 5.1 WP2 の rhesql16）。
- SQLCODE のページには「データベース提供の SQLCODE 値」とありますが、ODBC のエラーに対して挙げる値は -10000 と `SQLError` の最初のメッセージだけです（hqm1742952528237。8.0 以降の HRDBRHESQL17）。そのためドライバーのエラーは -10000 です。
- 取得する行がもうないときは 100 と `02000` で、上のクラスの規則の例外です。`FETCH`（HRDBRHESQL0I。12.0 の wyi1742952484157）と `GET NEXT RESULT SET`（GUID-B5756FC8）です。
- `ANSI92ENTRY`、`CHECKDUPCURSOR`、`CHECKSINGLETON` は SQLCODE、SQLSTATE、SQLWARN の設定に「影響することがあります」（hqm1742952528237）。その影響は [文の結果を変えるオプション](#文の結果を変えるオプション) と [OpenESQL が Db2 と異なる点](#openesql-が-db2-と異なる点) のとおりで、そこで拒否するものはデータベースがあっても拒否します。
- メッセージは回答のときと同じく `SQLERRMC`（70 バイト）と `MFSQLMESSAGETEXT` に入ります（BKDBDBESQLS015）。そのあと `ERRORMAP` が適用されます（rzl1742952189757）。
- 拒否するもの：クラス `IM`（どのページもその SQLCODE を挙げていないため）。`SQLERRD(1)` か `SQLERRD(2)`、"SQL server error number" と "SQL server severity"（12.0 の iaf1742952518103、Server Express 5.1 WP2 の rhesql15）を読むプログラム（ODBC の診断情報の何が入るかをどのページも述べていないため）。

ホスト変数：

- 出力は HRDBRHESQL13（12.0 の uie1742952528511）の表のとおり、ODBC の型から COBOL の項目へ：
  - `SQL_CHAR(n)` と `SQL_VARCHAR(n)` は `PIC X(n)`、`SQL_NCHAR(n)` と `SQL_NVARCHAR(n)` は `PIC X(n)` か `PIC N(n)`。
  - `SQL_LONGVARCHAR` は `PIC X(max)` か `SQL TYPE LONG-VARCHAR(max)`、`SQL_NTEXT` は `PIC X(max)` か `PIC N(max)`。
  - `SQL_DECIMAL(p,s)` と `SQL_NUMERIC(p,s)` は `PIC S9(p-s)V9(s) COMP-3`。符号なしパック 10 進は拒否します：「OpenESQL では、符号なしパック 10 進ホスト変数の使用はサポートされません」。
  - `SQL_SMALLINT`、`SQL_BIT`、`SQL_TINYINT` は `PIC S9(4) COMP-5`、`SQL_INTEGER` は `PIC S9(9) COMP-5`、`SQL_BIGINT` は `PIC S9(18) COMP-3`。
  - `SQL_REAL` は `COMP-1`、`SQL_FLOAT` と `SQL_DOUBLE` は `COMP-2`。
  - `SQL_BINARY(n)`、`SQL_VARBINARY(n)`、`SQL_LONGVARBINARY` は `SQL TYPE BINARY(n)`、`VARBINARY(n)`、`LONG-VARBINARY(max)`。
  - `SQL_DATE` と `SQL_TYPE_DATE` は `PIC X(10)` か `SQL TYPE DATE`、yyyy-mm-dd。
  - `SQL_TIME`、`SQL_TYPE_TIME`、`SQL_SS_TIME2` は `PIC X(8)`、`SQL TYPE TIME` か `SQL TYPE TIME-RECORD`、hh:mm:ss。
  - `SQL_TIMESTAMP` と `SQL_TYPE_TIMESTAMP` は `PIC X(29)`、`SQL TYPE TIMESTAMP` か `SQL TYPE TIMESTAMP-RECORD`。
  - `SQL_SS_TIMESTAMPOFFSET` は `PIC X(34)`、オフセット +/-hh:mm 付き。
  - `PIC X` の形には [日付と時刻](#日付と時刻) のオプションが当たります。
- 入力、COBOL の項目から SQL の型へは、"COBOL to SQL Data Type Mapping"（12.0 の djy1742952468182）とそれが挙げる SQL Data Types のページ（vup1742952488715）に従います。

プロシージャを何が実行するか（Pro\*COBOL の `plsql` と同じ）：

- `"database"`：データベースが、`CALL` か `EXECSP` を通して。
- `"interpreter"`：Cobaltite の T-SQL インタプリタ。`"sqlserver:2022"` のようなバージョン付きの kind だけです。
- `"mock"`：ファイルの回答。
- このキーの名前は T-SQL インタプリタと一緒に決めます。

どのデータベースで確かめるか：

- PostgreSQL と psqlODBC、unixODBC：オープンなのでビルド マシンで動かせます。最初です。PostgreSQL と MySQL に要る `WHERECURRENT` は Linux でも成り立ちます。
  - そのページは Visual COBOL 12.0 の Linux/UNIX 版のマニュアルにあり（`visualcoboleclux_ug_120` の hff1742952527287）、プラットフォームの注記はありません。
  - 「本トピックは Windows 環境にのみ該当します」という注記は、Visual COBOL と Enterprise Developer 4.0 の日本語のページ（GUID-DC52546D）では表示されます。5.0 から 11.0 では HTML のコメントの中にあって表示されず、9.0 の日本語のページと 5.0 から 12.0 の英語のページにはありません。新しいマニュアルに従います。
- SQL Server、Microsoft の Linux 用コンテナーとその ODBC ドライバー：T-SQL と SQL Server の規則のため。
- Db2 Community Edition：あとで。
- Java への翻訳は Pro\*COBOL と同じく各データベースの JDBC ドライバーを使い、クロスチェックのテストで Rust 側と同じに保ちます。OpenESQL 自身の JVM の経路 `DBMAN=JDBC` は拒否のままです。

## 動的 SQL を見つける

デスクトップアプリケーションでは、**Data** の下の **Execute to find SQL…** が同じことを行い、図の中に表を示します。こうして見つかった表への線にポインタを置くと、入力、それを見つけた各文のテキスト（不明な部分は `…`）、そしてテキストの既知の部分からのみ見つかったかどうかが表示されます。API では `DataTransfer` の `inputs`、`texts`、`partial` です。コマンド行では、`cobaltite sql --input a.toml --input b.toml PROG.cbl` が記述ごとにプログラムを 1 回ずつ実行し、組み立てられた文とその表を出力します：

```
PROGRAM PROG
  PROG.cbl:21:5: EXECUTE IMMEDIATE :TXT
      DELETE FROM CUST2023
          with a.toml
      DELETE FROM CUST2024
          with b.toml
  PROG.cbl:28:5: PREPARE S1 FROM :TXT
      was not executed
  Tables, as the program itself tells:
      MAIN reads CONFIG
      CLEAR writes SQL which is not known
  Tables, only known from these inputs:
      CLEAR writes CUST2023, with a.toml
      CLEAR writes CUST2024, with b.toml
```

最初の表は常に成り立ちます。最後の表は、これらの入力から導かれるものにすぎません。ほかの入力からはほかの SQL が導かれうるので、わからないものはわからないものとして残ります。プログラムが表示するものは示しません。プログラムが書き出すファイルは実際に書き出され、次の入力のときにも存在します。

記述に何かが欠けていると、プログラムはそこでエラーで終了します。それまでに見つかったものは出力され、終了ステータスは 3 です。多くの場合、これが記述を書く方法になります：エラーが次に必要なものを教えてくれます。`--all` を付けると、すべての SQL 文も、実行された順に、そのホスト変数の値とともに出力されます。

記述にないパラメータは、`cobaltite sql` では、全体に `rest = "unknown"` を指定したかのように存在します。テキストの一部がそのようなバイトから来る動的な文は、分からない部分ごとに `…` を付けて出力され、その表は残りの部分から求められます。たとえば `CLEAR writes CUST2023, from part of the text, with a.toml` です。残りについては何も推測しません：文が何をするかは分からないので、それが SQLCA やホスト変数に入れるものも分からず、WHENEVER のようにそれを使うとプログラムは終了します。そのような文に対するカーソルは開けず、記述することもできません。すべてがそのようなバイトから来る文は、分からない SQL です。

Pro*COBOL の PL/SQL ブロック（`EXEC SQL EXECUTE BEGIN ... END; END-EXEC`）では、`EXECUTE IMMEDIATE` の表も、テキストが次のいずれかであれば、プログラム自体が示す表に含まれます：リテラル；ホスト変数で、`EXEC SQL EXECUTE IMMEDIATE :TXT` と同様に、プログラムが入れ得たテキストを持つもの；またはブロックの変数で、宣言の中か `:=` でリテラルだけを与えられ、ほかの所、たとえば `INTO` の後や引数として現れないもの。ほかのテキスト、たとえば `||` でつないだものは、不明な SQL です。

このようなブロックは構造を解析します（PL/SQL Language Reference 23、第 13 章）。PL/SQL を解析するのはこのためだけです：実行はせず、そのエラーも報告しません。

- 解析するもの：宣言（値を持つ変数と定数、カーソル、プロシージャとファンクション、そしてそのままの TYPE、SUBTYPE、PRAGMA）、文（`:=`、IF、CASE、LOOP、WHILE と FOR、EXIT と CONTINUE、入れ子のブロック、呼出し、OPEN、FETCH と CLOSE、INTO、USING、RETURNING 付きの `EXECUTE IMMEDIATE`、RETURN、RAISE、GOTO、NULL、ラベル、SQL の文）と例外ハンドラ。
- 式は解析しません：分かるのはそのホスト変数、括弧、括弧の中の問合せだけです。

ブロックがホスト変数にすること：

- ブロックが読むだけのホスト変数は、たとえば条件や問合せの WHERE の中のものは、ブロックの後も同じです。
- ブロックが変更し得るもの、たとえば `:=` や `INTO` の対象、引数（プロシージャが変更できる）、USING のバインド、カーソル変数は、プログラムが別のものを入れるまでブロックの後では不明です。ストアド・プロシージャのホスト変数もすべてそうです。

構造が分からないブロックは、以前のとおりに扱います：分かるのは SQL の文とホスト変数で、どのホスト変数も変更され得ます。そのようなブロックとは、条件に CASE 式があるもの、どれにも当たらずそれらの語を含む文があるもの、この一覧になく自身の文を持つ PL/SQL の文があるものです。

Pro*COBOL（`--sql oracle`）では、`SCOTT.EMP@REMOTE.EXAMPLE.COM` のように、後ろの `@` がデータベースリンクを指定する表またはプロシージャは、`SCOTT.EMP through the database link REMOTE.EXAMPLE.COM` と示されます。ほかのデータベースでは `@` は名前の一部です。
Pro*COBOL では、`AT` とデータベースは、答えの対象となる文の前に書きます：`AT REMOTE DELETE FROM T1` には `statement = "AT REMOTE DELETE ..."` が必要です。`DELETE ...` の答えはデフォルトのデータベースのためのものだからです。`AT :DB-NAME` なら `"AT :DB-NAME DELETE ..."` と書き、`with = { DB-NAME = "ORACLE1" }` でデータベースを区別します。カーソルの `OPEN` にはその `DECLARE` の `AT` が、`PREPARE`、`EXECUTE`、`DESCRIBE` にはその文の `DECLARE STATEMENT` の `AT` が付きます。`COMMIT` と `ROLLBACK` が閉じるのは、同じデータベースのカーソルだけです。表は `EMP at the database REMOTE` と表示されます。

Pro*COBOL では、実務にあるようなバッチプログラムで試しました：固定形式で、ORACA と WHENEVER を使い、方法 1、2、3 の文を STRING でオペレーターの入力から組み立てます（テスト `pro_cobol_dynamic_sql_of_a_batch_program`）。Guide にあるこれらの方法のサンプルプログラム（G 9-7 から 9-17）でも試しました。これらには `EXEC ORACLE OPTION (ORACA=YES)` があります。結果は同じで、記述で Oracle のエラーを与えると、テストのプログラムと同じように ORACA のテキスト、ファイル、行を表示します。

## Micro Focus の指令

Micro Focus の IDE のプロジェクトファイル（`.cblproj`、`.mfproj`）は読みません。プロジェクトのプロパティの設定も読みません（そこにある `DIALECT` など）。そのような設定が示すことは、Micro Focus の指令として書きます。指令はそれぞれ `$SET` の後ろに書くテキストで、`cobaltite.toml` かコマンドラインに書きます。方言が `mf` のときだけ使えます。

```toml
[source]
dialect = "mf"
directives = ['DIALECT"OSVS"', 'USE"proj"']
```

```
cobaltite check --dialect MF --directives 'DIALECT"OSVS" USE"proj"' PROG.cbl
```

`DIRECTIVES"file"`、`DIR"file"`、`USE"file"` は、その場所で指令ファイルを読ませます。ファイルはプロジェクトのフォルダ（コマンドラインでは現在のフォルダ）、次に環境変数 `COBDIR` のフォルダで探します。拡張子のない名前は、まず `.dir` を試します。フォルダが分からないとき、たとえば外部からの指令なしに解析をライブラリとして呼ぶときは、これらを拒否します（HRCDRHCDIR74、HRCDRHCDIR2R。cobaltite-rules のテスト `micro_focus_rest_of_the_list`）。

指令は Micro Focus のマニュアル（Visual COBOL 8.0 の GUID-BC811861）の順序で効きます。後ろのものが前のものを上書きします。

1. `cobol.dir`。現在のフォルダ、次に `COBDIR` の下の `etc` で探します。`NOCOBOLDIR` を与えたときは読みません。
2. `$COBDIR/etc/cobopt` の `-C` オプション、次に環境変数 `COBOPT` のもの。マニュアルはこれらを UNIX のみのものとしているので、Cobaltite を動かすマシンにかかわらず、規則の `platform` が `"unix"` のときだけ読みます。`platform` がなければ、どちらかがあるとエラーになります。
3. `cobaltite.toml` の指令とコマンドラインの指令。
4. ソースの中の `$SET`。

**指令ファイルの読み方。** `cobol.dir`、`$COBDIR/etc/cobopt`、`USE` と `DIRECTIVES` のファイルは、ソースのエンコーディング（`--encoding`）で読みます。たとえば Shift_JIS や EUC-JP です。詳細は [evidence.md](evidence.md#mf-directive-files)。

- そのエンコーディングの文字でないバイトはエラーで、メッセージはファイル名を示します。U+FFFD として読むことはしません。
- 単一引用符で囲んだファイル名（`USE'name'` など）は拒否します：調べたページはパラメータを二重引用符かかっこで囲み（HRCDRHCDIR0X）、単一引用符を認めるものはありません。
- ほかの単一引用符で囲んだパラメータ（`OOCTRL'-W'` など）も拒否します。`$SET`、指令ファイル、`cob` の `-C` のテキストの中でも同じです。`-C` のテキスト全体を囲む引用符は受け付けます。`cobopt` や `COBOPT` の `-C name=value` は、`cob` のマップと同じく `name(value)` として読みます（Server Express 4.0 SP2 cycomp の 6.5.1）。詳細：[evidence.md](evidence.md#mf-directive-quotes)。
- 選んだレベルのマニュアルにない `cobol.dir` の指令は、Enterprise Developer 2.1 ～ 2.3（`MF:2.1` ～ `MF:2.3`、レベル 16 ～ 18）と Server Express 4.0 SP2（`MF:SX4.0SP2`）では注意 `PRT002` を出して飛ばします。これらのコンパイラはそれを飛ばしてコンパイルを続けます（HHBUCHCOMP09、cycobc の 10.2.6.2.1）。ほかのレベルでは拒否します。3.0 からはコンパイラがコンパイルを終了します（3.0 ～ 11.0 の HHBUCHCOMP09）。誤った値と、`cobol.dir` が指定するファイルの指令は、すべてのレベルで拒否します。
- テスト：`files_in_the_encoding_of_the_sources`、`names_of_files_in_single_quotes_hrcdrhcdir0x`、`equals_in_options_of_cob_cycomp`、`directives_of_cobol_dir_itself_hhbuchcomp09`（`directives.rs`）、`rejected_directive_of_cobol_dir_hhbuchcomp09` と `parameters_in_apostrophes_hrcdrhcdir0x`（`mf_directives.rs`）、`rejected_directive_of_cobol_dir_hhbuchcomp09`（cobaltite-semantics）、`cobol_dir_by_the_encoding_hhbuchcomp09`（cobaltite-project）。

**`$` の位置。** Micro Focus の `$SET`、`$IF`、`$ELSE`、`$END`、`$DISPLAY` の行は、固定形式と可変形式では `$` を 7 桁目に、自由形式では 1 桁目に置きます。方言 `mf` では、`$` がそれ以外の位置にあるこの種の行は拒否されます。それを含むプログラムは実行されず、解析では警告が出ます。詳細は [evidence.md](evidence.md#mf-dollar-column)。

- 7 桁目：「the $ character must be in column 7」（Visual COBOL 11.0 の HHBUCHCOMP08）、「a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source」（Conditional Compilation、Enterprise Developer 2.1 の HRLHLHCOMP0J、Visual COBOL 11.0 の dWJcfTu5q8~Ds0KaT3rEyw）。可変形式の領域は固定形式と同じです（Visual COBOL 12.0 の OBGYGeKWSP4ZyaeXvNcpBQ）。
- 自由形式では 1 桁目、つまり標識領域で、`$` は「special line (for example, directive, conditional compilation)」を表します（Free Format、Visual COBOL 12.0 の qEqyn_rdUHZxTI1S~ofKyA）。
- 拒否：8 桁目以降の `$`（タブの後も含む。`SOURCETABSTOP"8"` では 9 桁目）、自由形式で字下げした `$`。ソースでもコピーブックでも同じです。このような行をコンパイラがどう扱うかを述べたページはありません。
- 受理：7 桁目の `$` の前、1 から 6 桁目の一連番号。
- GnuCOBOL（`gc`）は cobc 3.2 と同じく（実測）、固定形式と可変形式ではより右の `$` も受け付けます。方言を指定しない場合も同様に読みます。
- 自由形式で字下げした行は指令ではありません。Koopa のテストと同じで、`EXEC SQL` ブロックの中の PL/SQL の `$` 行もそうです。このブロックの外では、どの方言でも拒否され、黙って捨てられることはありません。cobc 3.2 はこれを指令として扱い（実測）、Micro Focus にはそのコンパイラの扱いを述べたページがありません。
- 桁の規則は cobaltite-rules の `cobsql::dollar_column` ひとつだけで、読み取り、構文解析前の `PREPROCESS(cobsql)` の検索、意味解析のすべてがこれを使います。テスト `mf_dollar_column`（cobaltite-parser）。
- 構文解析前の検索は、指令の行をソースのエンコーディング（`--encoding` またはプロジェクトのもの）で読みます。その文字でないバイトと、固定形式の 72 桁目が二つに切る文字は、行と桁を示して拒否され、U+FFFD としては読みません（HHBUCHCOMP08、テスト `cobsql_pre_scan_in_shift_jis_and_euc_jp_hhbuchcomp08`、cobaltite-rules）。
