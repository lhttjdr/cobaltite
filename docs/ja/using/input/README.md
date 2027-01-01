# プログラムの入力の記述

この文書は英語版 [`docs/using/input/README.md`](../../../using/input/README.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `5bec3e5e` です。

`cobaltite run` のためにプログラムの入力（`ACCEPT`、ファイル、パラメーター、日付、存在しないプログラム）を記述するファイルと、`EXEC SQL` の実行方法を説明します：Pro*COBOL の規則、実際の Oracle データベース、PL/SQL インタープリター、OpenESQL、動的 SQL の発見、Micro Focus の指令。

関連：[precompilers](../../execution/precompilers.md) · [cics](../../execution/cics.md) · [dli](../../execution/dli.md) · [communication](../../execution/communication.md) · [文書の目次](../../README.md#文書の目次)

`cobaltite run --input case.toml PROG.cbl` は、ファイルが記述する内容でプログラムを実行します。記述するのは、`ACCEPT` が受け取るもの、ファイルの場所、プログラムを呼び出すときの引数、日付と時刻、スイッチの初期状態、そして存在しないプログラムが何をするか、です。

![プログラムが外から得るもの](../../../using/input/input-model.svg)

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

キー `format` は、[規則ファイル](../../execution/semantic-rules.md)と同じく、形式のバージョンです。知らないキーはすべてエラーになります。プログラムの終了後、ファイルにあったのに使われなかったものを報告します。間違いの可能性があるからです。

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

Cobaltite 自身の環境にある ORACLE_HOME は Pro\*COBOL に影響します。その Oracle の `pcbcfg.cfg` のオプションが効くため、同じプログラムでも、これが設定されたマシンでは結果が変わったり、拒否されたりすることがあります。ファイルの確かめ方、上書きのしかた、使わない方法は [ORACLE_HOME が設定されている場合](procobol-options.md#procobol-oracle-home) を参照してください。

プログラムが書き出すファイルは実際に書き出されます。`DISPLAY` は、画面を除き、記述によって変わりません。

## ソースのエンコーディング

`--encoding Shift_JIS`（またはプロジェクトの `encoding`、または `COBALTITE_ENCODING`）は、ソースと登録集を読むエンコーディングを指定します。既定は UTF-8 です。

- 知られていないエンコーディングは拒否し、UTF-8 として読むことはありません。`--encoding` は "Unknown encoding"、`COBALTITE_ENCODING` は "Unknown encoding in COBALTITE_ENCODING" で、どちらもファイルを読む前に拒否します（終了コード 2）。
- 言語サーバーでは、どのプロジェクトにも属さないファイルと `cobaltite.toml` のないプロジェクトはそのような `COBALTITE_ENCODING` でファイルを拒否して一度だけ報告し、`cobaltite.toml` のあるプロジェクトは異なるエンコーディングの警告の代わりにそれを報告します（[独自のエンコーディングの登録集](#copybook-encodings)）。
- 英数字リテラルはソースにあるとおりのバイトを持ち、VALUE、MOVE、比較でも同じです。`DISPLAY` とファイルは項目のバイトを変換せずにそのまま出します。
- N リテラル、G リテラル、Micro Focus の `PIC N` はこれによって変わりません。
- Pro*COBOL のホスト変数のテキストは代わりに NLS_LANG の文字セットになります。[Pro*COBOL の SQLCA と回答](sqlca.md#procobol-の-sqlca-と回答)を参照してください。
- Micro Focus の `SOURCE-ENCODING` と `RUNTIME-ENCODING` は [compatibility.md](../../dialects/compatibility/README.md) を参照してください。

方言 MF、IBM、GC と、Pro\*COBOL がソースを読む場合には、固定形式と可変形式の桁をソースのエンコーディングのバイトで数えます。UTF-8 も同じです。そのため半角カタカナは Shift_JIS では 1 桁、EUC では 2 桁、Shift_JIS の § は 2 桁、UTF-8 の é は 2 桁、あ は 3 桁です（[evidence.md](../../evidence/micro-focus.md#euc-halfwidth-kana-columns)、[evidence.md](../../evidence/README.md#utf8-source-columns)）：

- Micro Focus：FLAGEUC のメッセージ 1092。Shift_JIS の半角カタカナは EUC で 2 バイトに拡張され、ソース コードがずれます（Visual COBOL 8.0、HRCDRHCDIRCH）。可変形式の 1 行は「250 single-byte or 125 double-byte characters」です（HRLHLHINTR01U999）。
- IBM：桁（column）は「a byte position within a print line or within a reference format line」です（Enterprise COBOL 6.4 Language Reference、SC27-8713-03、用語集、809 ページ）。
- GnuCOBOL：cobc 3.2 はバイトで数えます。`-std=default`、`mf`、`ibm`、`cobol85`、`cobol2002`、`cobol2014`、`rm`、`mvs`、`bs2000`、`xopen`、`ibm-strict`、`mf-strict`、`rm-strict` で実測し、可変形式（`-fformat=variable`）でも同じです。
- Pro\*COBOL：バイト。ユーザーが決めました（[COMP5 と FORMAT](procobol-options.md#comp5-と-format) を参照）。
- `COPY` の登録集と `EXEC SQL INCLUDE` のメンバーも、プログラムと同じように数えます。可変形式も同じで、1 桁目から 6 桁目と 7 桁目は固定形式と同じく一連番号と標識です。
- UTF-8：MF、IBM、GC はそのバイトでも数えます。文字数でも Koopa の幅でもありません（[evidence.md](../../evidence/README.md#utf8-source-columns)）：
  - Micro Focus は間接的な根拠です（◐）。UTF-8 のソースで固定形式の桁の単位を述べるページはありません。Unicode のソース行の唯一の尺度は、自由形式での「256 bytes of source when represented in UTF8 encoding」です（Visual COBOL 12.0、`qEqyn_rdUHZxTI1S~ofKyA`。3.0 からの `HRLHLHINTR01U008`）。用語集は桁を USAGE DISPLAY の 1 文字を格納する記憶域としています（`UlZubuEfG3a7MzmmzMWEYg`）。
  - IBM：COBOL for Linux on x86 1.2 はロケールのコード ページでコンパイルし、UTF-8 も含みます（SC28-3118-01、201、205 ページ）。桁は「a byte position」です（SC28-3117-01、648 ページ）。Enterprise COBOL for z/OS は EBCDIC のソースしか読みません（SC27-8714-03、353 ページ）。
  - GnuCOBOL：cobc 3.2 は `-std=default`、`mf`、`ibm` で、固定形式でも可変形式でも UTF-8 のバイトで数えます（実測）。
  - Pro\*COBOL は 11.1 から、UTF-8 の ASCII でない文字を引き続きすべて拒否し、そうした行にはそのメッセージだけを出します（テスト `pro_cobol_utf8_non_ascii_still_refused_once`）。
  - テスト：`utf8_columns_count_bytes`、`utf8_characters_across_an_area_are_refused`（apps/cobaltite-cli/tests/input.rs）、`source_columns_count_bytes_of_utf_8`（crates/cobaltite-cobol）、`github_30_full_width_characters`（crates/cobaltite-parser/tests/issues.rs）。
- タブはこのバイトで数えたタブ位置まで進みます。そのためタブの前の 2 バイトの文字は、タブ位置までの桁のうち 2 桁を占めます（[evidence.md](../../evidence/micro-focus.md#mf-tab-stops-in-bytes)）：
  - Micro Focus、間接的な根拠による（◐）：`SOURCETABSTOP` はタブを「指定された次のタブ位置」まで埋め（HRCDRHCDIRCE）、タブは領域を決める前に展開され（GUID-66D06BD6）、桁はバイトです（HRCDRHCDIRCH）。
  - IBM：タブの読み方を述べるページはありません。プロジェクトのタブ長とタブ位置を IBM の桁、つまりバイトで数えます。
  - GnuCOBOL：cobc 3.2 は `-std=default`、`mf`、`ibm` で、UTF-8 と Shift_JIS のバイトで数えた 8 の倍数でタブを止め（実測）、そこまでを空白にします。[定数の中でも同じ](../other-results.md#gnucobol-の定数の中のタブ)です。
  - テスト：`tab_stops_count_bytes_of_the_encoding`（apps/cobaltite-cli/tests/input.rs）、`tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce`（crates/cobaltite-core）。
- ほかの方言（ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO）は、どのエンコーディングでも Koopa の桁のままです。半角文字は 1 桁、全角文字は 2 桁です。これらの方言のマニュアルにはこの点の記述が見つかりませんでした。
- フォーマッター（`cobaltite format`）も同じ桁で数えます（docs/using/formatter.md、エンコーディングと幅）。言語サーバーには読み取りの桁は要りません。受け取る位置は行の中の文字で数えます（テスト `definitions_after_euc_half_width_katakana_are_at_the_name`、`definitions_after_utf8_characters_are_at_the_name`、apps/cobaltite-lsp/tests/server.rs）。
- テスト：`fixed_format_columns_count_bytes_of_the_encoding`、`byte_columns_in_copybooks_includes_and_variable_format`、`pro_cobol_columns_of_euc_and_shift_jis`（apps/cobaltite-cli/tests/input.rs）、`source_columns_count_bytes_of_the_encoding`（crates/cobaltite-cobol）、`columns_count_bytes_by_dialect`（crates/cobaltite-grammars）。

固定形式または可変形式の行で、テキストがどの領域にあるか分からないとき、プログラムは実行しません。プログラムを読むだけのコマンドは代わりに警告を出します（[evidence.md](../../evidence/README.md#characters-across-the-end-of-an-area)）：

- 空白とタブ以外の文字が領域の終わりをまたぐとき：固定形式では 6、7、72 桁目の後、可変形式では 6、7、250 桁目の後（注記行では 6、7 桁目の後）、TANDEM では 1 桁目の後。固定形式の Pro\*COBOL のブロックの行では、代わりに Pro\*COBOL の規則によります（[ブロック内の領域の境目](procobol-options.md#procobol-block-area-ends)）。テスト `characters_across_the_end_of_an_area`、`characters_across_in_copybooks_and_warnings`、`variable_format_ends_at_column_250`。
  - 桁をバイトで数える場合（MF、IBM、GC と Pro\*COBOL）、こうして分かれた文字をコンパイラーがどの領域に入れるかを述べるページは見つかりませんでした。Micro Focus は Object COBOL 4.1 から Visual COBOL 12.0 まで調べましたが、DBCS コードの 2 つの半分を分けないことはプログラマーの責任であること（HRLHLHDBCS01S015、Server Express 4.0 SP2 `lhdbcs01.htm`）と、B 領域がバイトで 72 桁目までであること（COBCH0570、`qfg1742953180060`）しか述べていません。Enterprise COBOL は DBCS の語、リテラル、注記を次の行へ続けられません（SC27-8713-03、12、48、58、117 ページ）。GC については、cobc 3.2 が `-std=default`、`mf`、`ibm` で、6 桁目か 7 桁目の後ではこうした行を拒否し（「invalid indicator」）、72 桁目の後では文字の最初のバイトを残します。それは文字ではなく、リテラルの外では定義されていない語になり、継続するリテラルの中ではそのままコンパイルされます（実測、EUC-JP と Shift_JIS も UTF-8 と同じ）。
  - MF、IBM、GC では、こうして分かれた UTF-8 の文字も拒否します（テスト `utf8_characters_across_an_area_are_refused`）。Micro Focus には分かれた UTF-8 のバイト列についての規則がありません。IBM COBOL for Linux on x86 はマルチバイト文字を含む語とリテラルを次の行へ続けられません（SC28-3117-01、12、48 ページ）。cobc 3.2 は 6 桁目または 7 桁目の後では「invalid indicator」とし、72 桁目（可変形式では 250 桁目）の後ではその文字の先頭のバイトを残し、それはもう文字ではありません（実測）。Cobaltite はそうしたバイトを実行しません。
  - それ以外（ILE、ACU、RM、FUJITSU、HITACHI、TANDEM、ISO）では、こうした文字の桁数は Cobaltite 独自の約束で、全角文字は 2 桁です。これらの方言のマニュアルはそれを示していません。拒否はこの約束に基づくもので、上のページに基づくものではありません。
  - 拒否しないもの：注記行（7 桁目が `*` または `/`）の 72 桁目の終わり（テキストがすべて注記だから）、Micro Focus の 1 桁目が `*` または制御文字の行全体の注記（GUID-66D06BD6）、72 桁目をまたぐ全角空白（U+3000。両側とも空白だから）。ただし、そこでリテラルが開いていないとき、つまりその行が閉じていないリテラルを残さず、継続行でもないときに限ります。リテラルは 72 桁目まで取られるので、リテラルの中でその桁をまたぐ空白は拒否します。デバッグ行（`D`）は WITH DEBUGGING MODE ではプログラムテキストなので検査します。
  - FIXED の EXEC SQL ブロックでは Pro\*COBOL が独自のメッセージでこうした文字を拒否し（[COMP5 と FORMAT](procobol-options.md#comp5-と-format)）、そのメッセージだけを出します（テスト `pro_cobol_refuses_a_character_across_an_area_once`）。
- 桁をバイトで数える場合で、72 桁目の終わり（可変形式では 250 桁目、注記行では 7 桁目）より前にバイト数の分からない文字があるとき：そのエンコーディングの文字でないバイトを表す U+FFFD（UTF-8 も同じ）、EUC-JP の JIS X 0212 の文字（3 バイトで、符号化し直せません）、長さの異なるバイト列が表す文字。後ろが空白だけで、何バイトであってもその桁より前で終わるなら受け付けます。テスト `characters_of_unknown_bytes_in_the_areas`、`characters_of_unknown_bytes_in_variable_format`。
- 桁をバイトで数える場合の、UTF-16（`--encoding UTF-16LE`、`UTF-16BE`）の固定形式と可変形式：1 文字が 2 または 4 バイトで、そこでの桁が何かを述べるマニュアルはありません。Micro Focus はこうしたソースを読みますが（`SOURCE-ENCODING"UTF16"`、GUID-8D8BB85B）、そのページは桁について何も述べていません。Unicode のソース行の唯一の尺度は、自由形式での UTF-8 の 256 バイトです（Visual COBOL 12.0、`qEqyn_rdUHZxTI1S~ofKyA`）。自由形式は実行します。テスト `fixed_format_in_utf_16`。

可変形式のプログラムテキストは 250 桁目で終わり、上の桁と同じく数えます。その後のテキストはプログラムテキストではありません（[evidence.md](../../evidence/README.md#variable-format-column-250)）：

- GC：無視します。cobc 3.2 と同じです（`-fformat=variable` と `-std=default`、`mf`、`ibm` で実測：248 から 250 桁目の `'B'` は表示され、251 から 253 桁目のものは表示されません）。
- MF：拒否します。Micro Focus は可変形式の 1 行を "250 single-byte or 125 double-byte characters" に制限しますが（HRLHLHINTR01U999、Visual COBOL 12.0 `OBGYGeKWSP4ZyaeXvNcpBQ`）、その後のテキストをコンパイラーがどう扱うかを述べるページは見つかりませんでした。
- IBM：拒否します。IBM には可変形式がありません。拡張ソース形式は B 領域が 252 桁目で終わる別の形式で（COBOL for Linux on x86 1.2、SC28-3117-01、45 ページ、`SRCFORMAT`）、Cobaltite はサポートしません。`PROCESS` 文や `CBL` 文の `SRCFORMAT` は拒否します。cob2 か COBOPT か構成ファイルでしか指定できないためです（SC28-3118-01、284 ページ）。
- その他の方言：その方言のページがこうした行の長さを示さないので拒否します。Pro\*COBOL は代わりに自身のメッセージを出します（IRECLEN、[COMP5 と FORMAT](procobol-options.md#comp5-と-format) を参照）。
- 拒否しないもの：250 桁目より後の空白と、注記行（7 桁目が `*` か `/`）。タブは到達する桁で数え、登録集はプログラムと同じです。自由形式にはこうした終わりはありません。
- テスト `variable_format_ends_at_column_250`（apps/cobaltite-cli/tests/input.rs）。

IBM 方言では、マルチバイト文字（ソースの符号化で 2 バイト以上の文字）を含むリテラルは継続できません。そうしたリテラルを続ける継続行は、その文字が改行の前でも後でも拒否します。

- "The following items cannot be continued: ... Alphanumeric literals containing multibyte characters; National literals containing multibyte characters"（COBOL for Linux on x86 1.2、SC28-3117-01、48 ページ）。Enterprise COBOL 6.4 は DBCS 文字について同じことを述べます（SC27-8713-03、58 ページ）。
- 16 進表記のリテラルは継続できます。こうした文字は含みません。
- DBCS リテラル（`G"`）も継続できません（48 ページ）。間の空白行や注記行は終わりとしません（空白行はどこにあってもよい、SC28-3117-01、51 ページ）。
- Micro Focus は混合リテラル（DBCS 文字を含む英数字リテラル）を継続します："A mixed literal cannot be continued across lines. This restriction has been removed"（HRLHLHDBCS01S015）。N リテラルは "can not be split over two lines"（HRLHLHDBCS01S012）、DBCS リテラル（`G"`）は "cannot be continued across lines"（HRLHLHDBCS01S013。Visual COBOL 11.0 までの日本語のページも同じ）なので、その継続は拒否します。
- GC はどれも継続します。cobc 3.2 もそうです（実測、[evidence.md](../../evidence/README.md#utf8-source-columns)）。
- テスト `ibm_literals_with_multibyte_characters_are_not_continued`（apps/cobaltite-cli/tests/input.rs）。

エンコーディングの文字でないバイトは、読み込むところではどこでも報告します：ソース、copybook（COPY）、`-INC` や `++INCLUDE` のメンバー、EXEC SQL INCLUDE のメンバー。読み込みでは Koopa と同じくそれらを一つの U+FFFD に置き換えるので、解析と生の構文木は変わりません。

- メッセージは U+FFFD の位置（パーサーの他のメッセージと同じ行と列）で、バイトとエンコーディングを示します：`` BOOK.cpy:1:29: bytes X'8A' are no character of UTF-8, the encoding of the sources (--encoding, or `encoding` of the project) ``。
- 解析と `check` では警告です。実行（`run`、`compile` などすべての実行）では、プログラムテキスト（A 領域と B 領域、リテラル、PICTURE、名前、注記でない copybook のテキスト）にあるバイトはプログラムを拒否させ、何も実行しません。注記行、行内注記（`*>`）、注記項目、一連番号領域や識別領域にあるバイトは実行内容を変えないので、警告のままです。そのテキストは "; in a comment, which does not change what runs" で終わります。古いコードの注記はよく文字化けしています。どの方言でも同じです。
- `--json` では ID `check.encoding.bytes` になり（[json.md](../json.md)）、`in` が `comment` か `program` を示します。`analyze` は manifest のユニットの `bad_bytes` に挙げます（[graph-export.md](../../ai/graph-export/README.md)）。同じファイルは何回コピーされても一度だけ報告します。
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
- Pro\*COBOL の文のテキストも同じですが、データベースがそのバイトをそのまま保存する場合だけです（[データベースと同じ文字セット](sqlca.md#データベースと同じ文字セット)）。

ソースのエンコーディングで複数のコードを持つ文字は、リテラルの中でソースのコードを保ちます。Shift_JIS では ≒ が X'8790'（NEC 13 区）と X'81E0'（JIS X 0208）、纊 が X'ED40'（NEC 選定 IBM 拡張）と X'FA5C'（IBM 拡張）で、デコードするとそれぞれ一つの文字になります。

- Micro Focus では二つのコードは二つの文字です。DBCS 文字はバイトで比較され（HRLHLHDBCS0ZU902、HRLHLHDBCS01S007）、RUNTIME-ENCODING がソースのエンコーディングと同じときリテラルは変換されません（SOURCE-ENCODING GUID-8D8BB85B、RUNTIME-ENCODING GUID-12D27CD2）。したがって X'8790' の `MOVE '≒'` は X'81E0' のリテラルと等しくなりません。
- 読み込み時に、そのような文字のコードを位置ごとに記録します（ソースとすべての copybook）。リテラルは自分のトークンのコードを取り、継続されたリテラル、COPY、COPY REPLACING をまたいでも同じです。一つのリテラルが両方のコードを持つこともできます。
- インタプリタでは、VALUE、88 の値、MOVE、比較、DISPLAY、WRITE FROM、`ALL`、78 定数の英数字リテラルに適用されます。コンパイルしたプログラムと Java も IR から同じバイトを受け取り、同じものを表示し書き出します。EXEC SQL のテキストはまだ対象外です。
- `analyze` のグラフは二つのコードを区別します。`Statement` のテキストに、エンコードして得られないコードがあるとき、ソースのとおりのテキストの 16 進を `bytes` に持ちます（[graph-export.md](../../ai/graph-export/README.md#二つのコードを持つ文字)）。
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
- テスト：`characters_written_as_another_are_not_encoded_whatwg_12_3_2_and_12_2_2`（crates/cobaltite-core）、`cics_texts_with_characters_written_as_another_are_refused_whatwg_12_3_2`（crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs）、Java でのエンコーディング名について `class_names_in_the_encoding_of_the_source_clbase06`（crates/cobaltite-java/tests/names_in_source_encoding.rs）。調査記録：[evidence.md](../../evidence/README.md#characters-written-as-another)。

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
- ISO-2022-JP では漢字のバイトは ESC $ B の後の ASCII のバイトなので（WHATWG Encoding Standard 12.2.1）、これも区切り文字、引用符、`$` になりません：日（ESC $ B F| ESC ( B）を囲む `filename_quote_char` `|` はそれを引用します。バイト X'2F' を持つ漢字が残る名前は、UNIX では OPEN が対応付けるときに、何も開く前に拒否されます。UNIX はそのバイトをフォルダーの区切りとするので、渥.dat（ESC $ B 0/ ESC ( B .dat）は別のファイルになるからです（`not supported: the file 渥.dat, a character of whose name has the byte X'2F' among its bytes, which UNIX takes as the separator of folders (UFI015 ...`）。そのような名前を UNIX にどう渡すかを示すページがないので、どのレベルでも拒否されます（点 `UFI015`。調査の記録は [evidence](../../evidence/README.md#iso-2022-jp-outside-cobsql-t0567)）。Windows ではファイルシステムは文字の UTF-8 を受け取るので、この規則は当てはまりません。`dd_渥` が対応付ける要素は問題になりません。テスト `mapping_in_bytes_of_the_system_iso_2022_jp_whatwg_12_2_1`（crates/cobaltite-runtime/src/files.rs）と `run_time_names_assign_kanji_with_separator_byte_refused_bkfhfhnameu002`。
- 文が何かをする前に拒否するもの：エンコーディングの文字でないバイトを含む名前。たとえば Shift_JIS の `CALL X"81FD"` は `not supported: the name of the program: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read` となります。メッセージには項目（`the name of the program in N`）や、環境変数とファイルも示します。
- コンパイルしたプログラム（`cobaltite compile`）も同じように読み、同じ名前を同じメッセージで拒否します。ソースのエンコーディングはプログラムに入ります。テストケースは `apps/cobaltite-cli/tests/compile` の `names-shift-jis-mf`（日本語の PROGRAM-ID と ENTRY の、リテラルと項目による CALL と CANCEL、ASSIGN のファイル）と `names-shift-jis-oo-mf`（日本語の METHOD-ID の INVOKE、クラスのファイル）です。
- [通信モジュール](../../execution/communication.md)の CD の領域にある名前（SYMBOLIC QUEUE、SUB-QUEUE-1 から 3、SOURCE、TERMINAL、DESTINATION）もそのエンコーディングで読みます。これらは 12 文字位置の項目だからです（Server Express 4.0 SP2 の atcomm）。そのエンコーディングの文字でないバイトは、文がメッセージ制御システムに問い合わせる前に拒否します：`not supported: the SYMBOLIC QUEUE of INQ: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`。そこに入れる名前（`--started-by`、`--started-by-terminal`、受け取ったメッセージの名前）はそのエンコーディングで書きます。そのエンコーディングで 12 バイトに収まらない名前や、そのエンコーディングにない文字を含む名前は、切り詰めずに拒否します。コンパイルしたプログラムも同じです（テストケース `mcs-names-shift-jis` と `mcs-names-euc-jp`）。テストファイルは `crates/cobaltite-interp/tests/communication_names_in_source_encoding.rs` です。
- 未対応：`cobaltite java`。
- テストファイル `crates/cobaltite-interp/tests/run_time_names_in_source_encoding.rs`（Shift_JIS と EUC-JP）。

<a id="placeholders"></a>

**置き換えられなかったプレースホルダー。** プログラムの中の `WS-(TAG)-X` は、`COPY REPLACING` か `REPLACE` が `(TAG)` を置き換えなければエラーです。そのままでは 3 つの名前の引き算と読まれるからです。対象になるのは、このような名前を持ち、ほかのプログラムが複写するソースを、単独でプログラムとして検査する場合です。

- メッセージは `(TAG) looks like a placeholder which COPY REPLACING or REPLACE fills in, and nothing filled it in: check a source which others copy through a program which copies it` で終わります。
- それを複写するプログラムを `--preprocess` で検査するか、ソースに登録集の拡張子（`.cpy`）を付けてください。単独の登録集はプレースホルダーを持てます。
- `REC.cpy` に `01 WS-(TAG)-X PIC X.` があるとき、次の文で `WS-A-X` になります：

  ```cobol
  COPY REC REPLACING ==(TAG)== BY ==A==.
  ```
- テスト：`a_placeholder_which_nothing_filled_in_hrlhlhcomp02`（crates/cobaltite-interp）、`the_placeholder_of_the_user_guide_hrlhlhcomp02`（crates/cobaltite-parser）。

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

<a id="line-endings"></a>

**すべての行が CR LF で終わる、またはすべて LF で終わるソースはそのまま読みます。両方が混ざる、または行を終えない CR を含むソースは[マニュアルが定めない動作](../../unspecified-behaviour.md#登録済みの点)の点で、既定では拒否します。Micro Focus の方言では `USR001`、GC 以外のほかの方言では `USR002` です。** GC では下の GnuCOBOL の読み方が規則です。

- GnuCOBOL の読み方：各 LF は前に CR があってもなくても行を終え、単独の CR は行を終えません。GnuCOBOL 3.2 はこう読みます（実測：どちらの種類のファイルでも LF と CR LF が行を終える。注釈行の中の単独の CR はその行の残りも注釈にする。CR だけのファイルは 1 行になる）。
- Micro Focus は 1 つの形式について定めています。`SOURCEFORMAT"TERMINAL"` では "the line ends when a carriage-return or new-line is found"（GUID-69AC447D）です。そのためそのようなソースは点ではありません。この形式自体は、ここでは読まないため拒否します（HRCDRHCDIR63）。
- 形式 FIXED、VARIABLE、FREE については Micro Focus のページはありません：`USR001`。`--unspecified USR001=unguaranteed`（または `cobaltite.toml` の `[unspecified]`）はそのページと同じく、CR、LF、CR LF のそれぞれが行を終えるものとして読みます。警告はそのページを示します。このとき CR だけのファイルはすべての行が同じように終わりますが、ポリシーが選んだ読み方なので、やはり警告が出ます（既定では最初の CR で拒否します）。
- ほかの方言：ISO は行の意味を処理系に任せ（ISO/IEC FCD 1989:2001、6 Reference format、規則 1c）、それらのコンパイラのページもありません：`USR002`。`--unspecified USR002=unguaranteed` は GnuCOBOL と同じく読み、保証されないという警告を出します。
- Micro Focus のファイル ハンドラのページは行順ファイルについてのもので、ソースについてではありません。検索の記録は[証拠](../../evidence/README.md#ソースの改行t04112026-12-25)にあります。
- 拒否すると、`run`、`compile`、`java`、`test` はそのファイルを何も実行も翻訳もしません。`check`、`lint`、`flow`、`uses`、`layout` は拒否をそのファイルのエラーとして報告し、ほかには何も報告しません。拒否した読み方の診断は出しません。位置は最初の異なる改行または単独の CR の位置です。
- 読み方は、符号化と同じく各ファイルの方言に従います。`[[override]]` で一部のファイルに別の方言を与えたプロジェクトでは、各ファイルをそれぞれの方言で読み、判定します（`Dialect::cr_ends_lines`、そのファイルの構文解析に設定）。
- `COBALTITE_LINE_ENDINGS` は改行そのものを与えます。それで読み、点は問いません。そのため使わない読み方について GUID-69AC447D を示す警告は出ません。
- `analyze`、`export`、`find` はバックエンドを通して読み、バックエンドはコマンドラインと同じく判定します。拒否したファイルはグラフも索引も作らず、その位置で拒否をファイルのエラーとして示すだけです。受け入れると `run` と同じく読みます。
- 受け入れた点の警告は、グラフではなく `analyze` の manifest にあります。ユニットの `warnings` に `check --json` の診断と同じ形で（`id` は `USR001`、`kind` は `unspecified`、それに `name`、`class`、`level`、`source`、`position`）挙げ、標準エラーにも出します。警告 `check.source.lone-cr` もそこにあります（[units.md](../../ai/graph-export/units.md)）。`export` と `find` は文書を出さないので、警告を標準エラーに出します。
- `parse`、`query`、`batch`、`unknown`、`dialects` は `check` と同じく判定します。拒否すると、そのファイルについては拒否だけを示し（木もヒットも行もありません）、実行は失敗します（終了コード 1。`batch --expected` も同じ）。これらは `--unspecified` を受け付けないので、ここでそのようなファイルを読むのは GC だけです。デスクトップアプリケーションの構文解析とバッチも判定します。拒否すると拒否だけを示し、受け入れると警告がメッセージにあります。エディタのテキストは、それ自身の設定による単独の CR の読み方で読みます。
- 単独の CR を行の終わりとしない読み方（GC、または `USR002` を受け入れたとき）では、同じ行のその後に文字がある単独の CR に警告 `check.source.lone-cr` が出ます。その文字はその行の一部なので、注釈の標識の後では注釈になりますが、エディタでは別の行に表示されることがあります。
- 以前はファイルで最初に現れた改行だけが改行だったため、CR LF のファイルに単独の LF があると、その後の行番号が 1 つ少なく報告されました。
- 符号化の文字でないバイトの位置も同じ数え方で行を数え、`COBALTITE_LINE_ENDINGS` が設定されていればその改行を使います。
- 言語サーバーは構文解析器の位置を構文解析器の行で対応付けます。その行はファイルの方言のとおりに読みます。GnuCOBOL と同じく読むか、`USR001` を受け入れたときは単独の CR でも行を終えます。エディタは単独の CR でも行を終えるため（言語サーバーのプロトコルも同じ）、単独の CR が行を終えないところでは、その後の位置はエディタではより後の行に表示されます。言語サーバーは `USR001` も `USR002` も報告しません。
- `cobaltite.toml` の `[parser]` の `line-endings` は既定で `"13-10,10"` で、これは上の読み方です（`USR001` を受け入れたときは単独の CR も含む）。`sticky-line-endings` は既定で false です。文法ファイルのトークンは Koopa の改行（CR LF、CR、LF、sticky）のままです。
- テスト：
  - apps/cobaltite-cli/tests/line_endings.rs：`mixed_endings_are_refused_by_default_usr001_usr002`、`mixed_endings_unguaranteed_usr002`、`micro_focus_unguaranteed_ends_lines_at_a_cr_usr001_guid_69ac447d`、`every_command_decides_the_line_endings_usr001_usr002`、`the_refusal_comes_before_the_parse_usr001_usr002`、`a_project_decides_each_file_with_its_dialect_usr001_usr002`、`cobaltite_line_endings_asks_no_point`、`terminal_format_ends_lines_at_a_cr_guid_69ac447d`、`terminal_format_from_outside_guid_69ac447d`、`gnucobol_reads_mixed_endings_as_measured`、`a_copybook_with_mixed_endings_usr002`、`analyze_decides_the_line_endings_usr001`、`export_decides_the_line_endings_usr001`、`parse_and_query_decide_the_line_endings_usr001_usr002`、`bad_bytes_follow_cobaltite_line_endings`。
  - crates/cobaltite-core：`cobol_source_ends_lines_at_lf_and_cr_lf_usr002`、`mixed_endings_and_lone_cr_are_found_usr001`、`micro_focus_ends_lines_at_a_lone_cr_guid_69ac447d`、`reading_checked`、Koopa の golden（tests/golden.rs）。
  - そのほか：`indexes_follow_the_lines_of_the_reader`（crates/cobaltite-parser）、`mixed_line_endings_usr002`（crates/cobaltite-backend/tests/backend.rs、`[parser]` の既定値）、`the_parse_of_a_file_decides_the_line_endings_usr001_usr002`（デスクトップアプリケーションの構文解析とバッチ）、`the_text_of_an_editor_is_read_as_its_settings_say_usr001_guid_69ac447d`、`places_of_the_parser_after_a_lone_cr_and_mixed_endings` と `places_of_the_parser_where_a_cr_ends_a_line_usr001_guid_69ac447d`（apps/cobaltite-lsp）。

## Micro Focus の BASIS 機構

<a id="the-basis-mechanism"></a>

**Micro Focus：ソースの外から `PREPROCESS(BASIS)` を与えると、解析するファイルは編集制御ファイルになり、コンパイルされるのは 1 行目が指す編集元プログラムをそれが編集した結果です。** その `INSERT` 文と `DELETE` 文は、第 1 〜 6 桁の一連番号でそのプログラムを編集します。結果はどのソースとも同じく `COPY`、`REPLACE`、指令を通り、各行はメッセージのために自分のファイルと行を保ちます。

- 根拠のページ：The BASIS Mechanism、The BASIS Statement、The DELETE Statement、The INSERT Statement（Enterprise Developer 2.1 〜 11.0 の HRLHLHCOMP0C 〜 0F、Visual COBOL 12.0 の VXx5lDb2L5_aJr7hhpO9UQ、vTyNVv4vLDFqVfCDM8LkGA、XgQvFVBOD_q4sctJW7NFmA、Eyib1hIrzBjB2zK04Q40MQ）、Sequence Numbers（HRLHLHCPRO01U979）。
- `BASIS` は 1 行目です。各文は第 1 〜 66 桁から始まり、前に第 1 〜 6 桁の一連番号と空白を置けます。見出し領域は読みません。
- 桁はソースのバイトで数えます。ほかの固定形式と同じく、Shift_JIS の 2 バイト文字は 2 桁を占めます。
- 原文名は大文字にします。定数は二重引用符で囲み、フォルダ付きのものはそのまま読みます。単一引用符で囲んだ定数はエラーです。マニュアルは二重引用符と単一引用符を別の文字としており（HRLHLHCLANU002）、英数字定数を「二重引用符または単一引用符」で区切るとしているので（HRLHLHCLANU014F001）、「二重引用符で囲む」は単一引用符も受け付けるとは言っていません。
- `DELETE` は 6 桁の番号と範囲 `n-m` をコンマで区切って取り、後の行は最後に省いた行の位置に入ります。B 領域だけにあり、有効な番号が続かない `DELETE` は COBOL の `DELETE` です。
- `INSERT n` は後の行を番号 `n` の行の後に入れます。少なくとも 1 行が続く必要があります。
- これらの文は大文字で、各 1 行に収め、固定形式でだけ使います。この規則に反する文はその行でエラーになり、何もコンパイルしません。
- `INSERT` と `DELETE` の番号が昇順でないと COBCH0019 "BASIS line number sequencing error"（puk1742953141611、HRERRHSERR0Y）になり、何もコンパイルしません。
- 編集後のプログラムの `COPY` は、コンパイルするファイルである編集制御ファイルと同じように複写原文を探します。
- `$SET` の `PREPROCESS(BASIS)` は拒否します。BASIS 文は 1 行目でなければならないためです。指令がなければ `BASIS`、`INSERT`、`DELETE` は受け付けません。ページが 5.0 以降それを求めるためです。

**ページが定めないところは[マニュアルが定めない動作](../../unspecified-behaviour.md)の点で、既定では拒否します。** 拒否すると両方のファイルとも何もコンパイルせず、エラーは点とその調査を示します。

| コード | 内容 | `unguaranteed` のとき |
| --- | --- | --- |
| `UDI069` | 5.0 より前（`MFLEVEL` 20 未満）の機構。そのページはこれを有効にする指令を示さない | 5.0 以降と同じ：ソースの外からの `PREPROCESS(BASIS)` |
| `USR003` | フォルダがない、または相対フォルダの定数 | 作業フォルダで探す |
| `USR004` | 原文名が指すファイル | 大文字の名前を拡張子を付けずに作業フォルダで探す |
| `USR005` | 編集元プログラムのどの行にもない `INSERT` または `DELETE` の番号 | それより小さい番号の最後の行の後に入れる |
| `USR006` | `INSERT` または `DELETE` で編集するのに、第 1 〜 6 桁が昇順の 6 桁の番号でない編集元プログラム | なし：どのレベルでも拒否 |
| `USR007` | `BASIS` と最初の `INSERT` または `DELETE` の間の行 | 編集元プログラムの 1 行目の前に入れる |
| `USR008` | `PREPROCESS(BASIS)` と別のプリプロセッサの併用 | 先に編集し、その結果を別のプリプロセッサが読む |
| `USR009` | COBCH0019 の後にコンパイラがファイルをどう扱うか（ページは重大度を示さない） | なし：どのレベルでも拒否 |
| `USR010` | `PREPROCESS(BASIS)` でコンパイルし、1 行目が BASIS 文でないソース | そのままコンパイル |

- 調査：[evidence](../../../evidence/README.md#micro-focus-the-basis-mechanism-t0483-2026-12-25)。
- 5.0 より前のレベル：3.0 と 4.0 は `MFLEVEL` 19、5.0 は 20（crates/cobaltite-rules の `releases/MF.toml`）。
- テスト：crates/cobaltite-parser/tests/basis.rs（各文と各点を、既定のレベルと別のレベルで）、`micro_focus_basis_and_insert_in_fixed_format_hrlhlhcomp0d` と `micro_focus_library_includes`（crates/cobaltite-parser/tests/dialects.rs）、crates/cobaltite-rules/src/options.rs の `PREPROCESS(BASIS)` の例、`basis_points_follow_the_policy_of_the_settings_usr007`（crates/cobaltite-backend/tests/backend.rs）。

## キー

`keys` には、画面に対する各 `ACCEPT` で打ち込まれる内容を書きます。画面は `--dialect MF` に[あり](../../dialects/compatibility/screens.md#micro-focus-の画面)、`--dialect GC` にも[あります](../../dialects/compatibility/screens.md#gnucobol-の画面)：

```toml
keys = ["4711{Tab}Smith{Enter}", "{F3}"]
```

文字はそのまま打ち込まれます。`{{}` は波括弧で、ほかに `{Enter}`、`{Tab}`、`{BackTab}`、`{Left}`、`{Right}`、`{Up}`、`{Down}`、`{Home}`、`{End}`、`{Backspace}`、`{Delete}`、`{Insert}`、`{ClearField}`、`{ClearToEnd}`、`{Undo}`、`{Esc}`、`{PgUp}`、`{PgDn}`、`{F1}` から `{F12}` があります。すべてを打ち込む前に `ACCEPT` が終わった場合や、`ACCEPT` が終わらない場合はエラーになります。

このとき画面は 80 桁 25 行です。画面は各 `ACCEPT` の時点と終了時の状態のまま、テキストとして標準出力に書き出されます。色は含まれません。`keys = []` とすれば、表示するだけのプログラムを実行できます。

## 値

データ項目は COBOL と同じように名前で指定します：`A`、`"A OF B"`、`"A(1, 2)"`。複数の語からなる場合、TOML では引用符が必要です。数値項目には数値を、それ以外には必ずテキストを書きます。テキストには、`MOVE` と同じように後ろに空白が補われます。編集項目には文字がそのまま入ります。

値は収まらなければなりません。文字や桁が失われる場合はエラーになります。`{ hex = "000C" }` はどのデータ項目にもバイトをそのまま与え、その項目の長さとちょうど同じバイト数が必要です。

<a id="digits-of-numbers"></a>
数値は書かれた桁を 38 桁まですべて保ち、それを超えると拒否します。

- 小数点または指数のある数：`9223372036854775808.0`、`123456789.123456789`、`1.25e1`。末尾のゼロは意味を持たず、`12.50` は 12.5 です。
- 小数点のない整数は TOML の 64 ビット整数です。それより大きい整数は行番号を示して拒否します。末尾に `.0` を付けて書いてください。
- 小数点以下を含めて 38 桁を超える桁が必要な数は、行番号を示して拒否します。Pro*COBOL への回答の `rows` と `sets` では、40 桁までの [Oracle のどの NUMBER](sqlca.md#数値) でも書けます。
- Java も同じです。テスト：`numbers_keep_their_digits_t0653`、`numbers_of_answers_keep_their_digits_t0653_4_5_4_31`、`numbers_with_too_many_digits_t0653`。

Micro Focus の `CHARSET"EBCDIC"` では、テキストと数値はすべてのデータと同じく EBCDIC で入ります。ASCII 以外の文字を含むテキストは、実行が始まる前に拒否します（[互換性](../../dialects/compatibility/README.md)、`CHARSET"EBCDIC"`）。

<a id="texts-of-the-description"></a>
記述の次のテキストは、リテラルと同じく、その文字のソースのエンコーディング（`--encoding`）でのバイトとしてプログラムのデータに入ります。RUNTIME-ENCODING がソースのエンコーディングである間、Micro Focus はリテラルを変換せず（GUID-12D27CD2、SOURCE-ENCODING GUID-8D8BB85B）、プログラムが外から受け取るものもそのエンコーディングです。

- そのため `--encoding Shift_JIS` または `EUC-JP` では、`accept = ['日本語']` は `PIC X(6)` をちょうど満たし、リテラル `"日本語"` と等しくなります。UTF-8 では 9 バイトです。
- これは `ACCEPT` の値（HRLHLHPDF801）、`parm`（長さはこのバイトで数えます。記述を読むときも同じで、漢字 11000 字は UTF-8 では 33000 バイトですが Shift_JIS では入ります）、`parameters` の値、`calls` が設定し返すもの（CALL、HRLHLHPDF902、EXEC CICS の `LINK`）、`environment`（ENVIRONMENT-VALUE、HRLHLHPDF80D）に当てはまります。`cics` のテキストは [cics.md](../../execution/cics.md#値と文字) にあります。
- エンコーディングにコードがない文字（한）や、コードが複数ある文字（∪ は Shift_JIS の X'81BE' と X'879B'）は、プログラムがそれを受け取る前に、その文字を示して拒否します：`not supported: "∪" for the value 1 for ACCEPT has '∪', for which Shift_JIS, the encoding in which the source of the program is read, has no code, or more than one`。`parm` と `parameters` はプログラムの開始前に拒否します。
- `{ hex = "..." }` はそのままです。ASCII はどのソースのエンコーディングでも同じバイトです。
- コンパイルしたプログラムも同じです。Java も `parm` と `parameters` の値では同じです（`CobolSql.textBytes`、同じ拒否と同じメッセージ。[java.md](../../translation/java.md) を参照）。`accept` と `calls` は拒否します。
- `arguments`（ACCEPT FROM ARGUMENT-VALUE と COMMAND-LINE）も同じく入ります。入れられないものはプログラムの開始前に拒否します。`cobaltite run` 自身のコマンド行の引数は、システムが与えるままです。
- `communication` のメッセージ（`text` と `segments`）も、メッセージ制御システムを作るときに同じく入ります：`日本語ソ表` は Shift_JIS で 10 バイトです。
- `ims` のテキストも同じです：`records` のセグメント（DL/I が入出力領域に渡し、そのキーをプログラムが与えるキーとバイトごとに比べるもの）と `messages` です。長さはこのバイトで数えます：`"表01日本語"` は Shift_JIS では 10 バイト、UTF-8 では 14 バイトのセグメントです。根拠はこれらのテキストと同じく `PIC X` データのエンコーディングについての GUID-12D27CD2 で、入出力領域はそのようなデータです。DL/I そのものについては何も述べておらず、`reference/` に IMS のマニュアルはありません。
- 画面の `ACCEPT` に入力するキー（`keys`、および端末で打ち込むもの）も同じです：`'日本{Enter}'` は `PIC X(4)` を満たします。Left、Right、Backspace、Delete はそのエンコーディングの文字単位で動き、2 バイト目が ASCII のバックスラッシュである Shift_JIS の 表（X'955C'）も同様です。文字の一部は残しません：上書き中の Backspace は上書きされたものをすべて戻し、挿入で末尾から押し出される文字は丸ごと捨てます。記述のキーにそのエンコーディングでコードがない、または複数ある文字があれば、その文字を示して拒否します（`` not supported: "∪" for value 1 of `keys` has '∪', ... ``）。端末で打ち込まれたそのような文字はベルを鳴らし、受け付けません。
- ソースを ISO-2022-JP で読むプログラムでは、画面のフィールドの ACCEPT は何も入力される前に、どのレベルでも拒否されます。そこの漢字は ESC $ B の後の ASCII のバイトなので（WHATWG Encoding Standard 12.2.1）、エスケープシーケンスはデータ項目のバイトです。カーソルがその上をどう動くか、その上に入力すると何が起きるかを示すページはありません（BKCICIADISS008 は、データ項目はバイト数と同じ数の場所を占め、EUC などのエンコーディングは例外だと述べるだけです。GUID-12D27CD2）。点 `USC047` です（`not supported: ACCEPT of fields on the screen, as the source of the program is read in ISO-2022-JP, whose escape sequences are bytes of the items: ...`）。調査の記録は [evidence](../../evidence/README.md#iso-2022-jp-outside-cobsql-t0567) にあります。テスト `screen_keys_in_iso_2022_jp_refused_bkciciadiss008_guid_12d27cd2`。
- テスト `description_texts_*`（crates/cobaltite-interp/tests/description_texts_in_source_encoding.rs）、コンパイルのケース `description-texts-shift-jis-mf`、`description-parameters-euc-jp-mf`、`description-texts-refused-mf`、`description-arguments-refused-mf`、`description-parm-long-shift-jis-mf`、`description-messages-shift-jis`、`cics-web-texts-shift-jis-mf`（apps/cobaltite-cli/tests/compile）。`ims` と `keys` についてはテスト `ims_texts_*` と `screen_keys_*`（crates/cobaltite-interp/tests/dli_and_screen_texts_in_source_encoding.rs）、`texts_in_the_encoding_of_the_source_guid_12d27cd2`（crates/cobaltite-runtime/src/screen.rs）、コンパイルのケース `dli-texts-shift-jis-mf`、`screens-keys-shift-jis-mf`、`screens-keys-cut-shift-jis-mf`、`screens-keys-refused-mf`。`communication` には `description-messages-refused-shift-jis` もあります。

## パラメータ

各パラメータには、パラメータの名前と、その全体に対する `value` か、その中のデータ項目に対する `values` のどちらかを書きます。後者で全体を覆わない場合は、残りの部分の内容を `rest` で指定します：`"spaces"`、`"low-values"`、数値に 0、それ以外に空白を入れる `"initialized"`、または `"unknown"` です。指定がなければエラーになります。`"spaces"` と `"initialized"` では、ポインタとオブジェクト参照は NULL になります。末尾のパラメータは省略でき、その場合プログラムはそれらなしで呼び出されます。ただし `cobaltite sql` は除きます（後述）。

`"unknown"` であるものは、文字として受け渡すことしかできません。その転記先も内容が不明になります。行う内容が不明な部分に左右されない限り、次のものがそうします：

- JUSTIFIED でない文字への文字の MOVE。
- 文字から文字への STRING。転記先のうち何も入れない部分の不明な内容はそのまま残します。`DELIMITED BY` がある場合、区切り文字の位置が分かっていなければなりません。つまり、不明な部分を見ずに見つかること、たとえばそれより前にあることです。
- 文字の UNSTRING。各部分がどこで終わるかも同じく分かっていなければならないので、`DELIMITED BY` があれば区切り文字は不明な部分より前に見つからなければなりません。なければ各部分は受け取り側の項目と同じ長さです。部分は不明な内容を文字の項目に受け渡します。数値の項目に入れるとプログラムは終了します。`DELIMITER IN`、`COUNT IN`、`POINTER`、`TALLYING` は分かっています。
- 文字の INSPECT。BEFORE と AFTER が決める範囲は分かっていなければなりません。TALLYING は、不明な内容が何であっても見つかるものが同じ場合にだけ数えます。不明な文字と比べる必要があってはならないので、その前で止まる `FOR LEADING` や `FOR CHARACTERS` は数えられますが、それを越える `FOR ALL` は数えられません。REPLACING も同じ場合に置き換え、入れたものはその後分かっています。各句が `CHARACTERS` か 1 文字の `ALL` なら、各文字はそれ自体で置き換えられるので、分かっている文字は置き換えられ、不明な文字は不明のままです。CONVERTING も同様です。
- MOVE か STRING の中で、文字の項目 1 つに対する関数 UPPER-CASE、LOWER-CASE、REVERSE、TRIM で、結果に部分参照がないもの。TRIM では、空白でない最初の文字（LEADING）、最後の文字（TRAILING）、またはその両方が分かっていなければなりません。

それ以外の使い方をすると、そのパラメータを名指しするエラーでプログラムが終了します：比較、算術、DISPLAY、日本語文字や数字に対する上記の操作、不明な区切り文字・POINTER・パターン、ほかの関数、実行に含まれないプログラムの呼び出し、ファイルに対する文です。動的 SQL 文のテキストに入れることはでき、その文は一部しか分からないものになります（後述）。コンパイルしたプログラムにはこれはありません。

プログラムの外に対する文は、読む項目に不明な部分があるときだけプログラムを終わらせます。画面の DISPLAY と ACCEPT、EXEC CICS、EXEC DLI、INVOKE、JSON、XML、メッセージの文です。文が項目に入れる内容は分かっています。Java も INVOKE、JSON、XML では同じです。それ以外の文は翻訳しません。INVOKE と、CICS のタスクが次のタスクに残すものについては、[SQLCA 全体](sql.md#sqlca-全体)を見てください。

プログラムが `USING` の後に `COMMAREA` を持つ場合も、同じように記述します。`EXEC CICS` を持つプログラムでは、代わりに `cics.commarea` に書きます。

## CICS

テーブル `cics` には、`EXEC CICS` が与えるもの（ファイル、キュー、端末からの入力など）を書きます。[cics.md](../../execution/cics.md) を参照してください。

自分のアベンド出口を取り消したあとで `HANDLE ABEND RESET` を実行するプログラムでは、次のアベンドはその出口に行き、タスクはそのアベンドで終了しません。`RESET` は、`HANDLE ABEND CANCEL` で取り消された出口、またはアベンドがそこに行ったため CICS が無効にした出口を、再び有効にします（SC34-7402-00 の 315 ページ）。出口を無効のままにするには `RESET` を書きません。次のプログラムは `exit after LATE` を表示し、`RESET` がなければ `the task ends with the abend LATE` で終了します。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. RESETS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF-ABEND PIC X(4).
PROCEDURE DIVISION.
    EXEC CICS HANDLE ABEND LABEL(ABEND-EXIT) END-EXEC
    EXEC CICS HANDLE ABEND CANCEL END-EXEC
    EXEC CICS HANDLE ABEND RESET END-EXEC
    EXEC CICS ABEND ABCODE('LATE') END-EXEC
    GOBACK.
ABEND-EXIT.
    EXEC CICS ASSIGN ABCODE(CODE-OF-ABEND) END-EXEC
    DISPLAY 'exit after ' CODE-OF-ABEND
    GOBACK.
```

`HANDLE ABEND PROGRAM` で指定したプログラムでも同じです。そのプログラムが `RESET` を実行すると、次のアベンドで、新しい WORKING-STORAGE で再び開始されます（SC34-7401-00 の 372 ページ）。そのため `RESET` は、次の例のアベンドコードのように、条件を付けて実行してください。そうしないと終わりなく実行されます。次のプログラムは `cleanup after ORD1` と `cleanup after CLN1` を表示し、`RESET` がなければ `the task ends with the abend CLN1` で終了します。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. ORDERS.
PROCEDURE DIVISION.
    EXEC CICS HANDLE ABEND PROGRAM('CLEANUP') END-EXEC
    EXEC CICS ABEND ABCODE('ORD1') END-EXEC
    GOBACK.
END PROGRAM ORDERS.
IDENTIFICATION DIVISION.
PROGRAM-ID. CLEANUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF-ABEND PIC X(4).
PROCEDURE DIVISION.
    EXEC CICS ASSIGN ABCODE(CODE-OF-ABEND) END-EXEC
    DISPLAY 'cleanup after ' CODE-OF-ABEND
    IF CODE-OF-ABEND = 'ORD1'
        EXEC CICS HANDLE ABEND RESET END-EXEC
        EXEC CICS ABEND ABCODE('CLN1') END-EXEC
    END-IF
    EXEC CICS RETURN END-EXEC.
END PROGRAM CLEANUP.
```

## IMS

テーブル `ims` には、DL/I が `EXEC DLI`、`CALL 'CBLTDLI'`、`CALL 'AIBTDLI'` に与えるものを書きます：PCB、セグメントとレコードを持つデータベース、入力メッセージです。[dli.md](../../execution/dli.md) を参照してください。PCB はプログラムのパラメータなので、このような記述には `parameters` も `parm` もありません。

### 一部だけ値を入れた I/O 域

**DL/I の `CALL` は、使うバイトだけに値を求め、DL/I が書いたバイトだけが値を持つようになります。** メッセージ・セグメントは長さ LL まで、データベースのセグメントは DBD のバイト数だけ、セグメント検索引数はその空白か `)` まで値が必要です。受け取るだけの I/O 域には値は要りません。すべて、呼び出しが何かをする前に調べます。値のないバイトとは、短い `READ` の後のレコードの残りと、Micro Focus では `CBL_ALLOC_MEM` の新しいメモリです。

次のプログラムは、40 バイトのレコードから 5 文字を送ります。`READ` が埋めたのはそのうち 9 バイトです。`YES` を表示し、続いてメッセージの行 `DL/I message to PRINTER1: 'HELLO'` を出します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLIES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TEXTS ASSIGN TO TEXTS.
       DATA DIVISION.
       FILE SECTION.
       FD TEXTS RECORDING MODE V
           RECORD VARYING FROM 5 TO 40 DEPENDING ON REC-LEN.
       01 OUT-SEG.
          05 OUT-LL PIC S9(4) COMP.
          05 OUT-ZZ PIC XX.
          05 OUT-TEXT PIC X(36).
       WORKING-STORAGE SECTION.
       01 REC-LEN PIC 9(4) COMP.
       01 GET-UNIQUE PIC X(4) VALUE 'GU'.
       01 INSERT-SEG PIC X(4) VALUE 'ISRT'.
       LINKAGE SECTION.
       01 IO-PCB PIC X(64).
       01 PRINTER-PCB PIC X(12).
       PROCEDURE DIVISION USING IO-PCB PRINTER-PCB.
           OPEN OUTPUT TEXTS
           MOVE 9 TO REC-LEN OUT-LL
           MOVE LOW-VALUES TO OUT-ZZ
           MOVE 'HELLO' TO OUT-TEXT
           WRITE OUT-SEG
           CLOSE TEXTS
           OPEN INPUT TEXTS
           READ TEXTS
           CALL 'CBLTDLI' USING INSERT-SEG PRINTER-PCB OUT-SEG
           CALL 'CBLTDLI' USING GET-UNIQUE IO-PCB OUT-SEG
           DISPLAY OUT-TEXT(1:3)
           GOBACK.
```

```toml
format = 1
now = 2024-12-31T08:30:05.25+01:00
files = { TEXTS = "texts.dat" }

[ims]
[[ims.pcbs]]
type = "io"
[[ims.pcbs]]
type = "alternate"
name = "PRINTER"
destination = "PRINTER1"
[[ims.messages]]
terminal = "LTERM1"
text = "YES"
```

次のプログラムは、以前のバージョンと結果が異なります：

| プログラム | 以前のバージョン | 現在 |
| --- | --- | --- |
| 上の例 | `ISRT` で終了：`OUT-SEG is used, but READ left it undefined` | `YES`、`DL/I message to PRINTER1: 'HELLO'` |
| 例の `GOBACK` の前に `DISPLAY OUT-TEXT` を加えたもの | `ISRT` で終了 | `YES` を表示し、そこで実行が終了：メッセージは 3 文字で、`OUT-TEXT` の最後の 31 文字には値がない。`GU` の前の `MOVE SPACES TO OUT-SEG` で値が入る |
| LL が誤っている I/O 域での `PURG` と、express の PCB | 完成したメッセージが出てから、実行が終了 | 実行が終了し、何も出ない |
| I/O 域のない `DLET`；`OMITTED` を書いた `DLET` | プログラムが異常終了；セグメントが削除される | 実行が終了：`DLET needs an I/O area`。Get Hold の域を書く |
| メッセージがあるときの、I/O 域のない I/O PCB の `GU`。`mode = "single"` | 応答が出てから、実行が終了 | 実行が終了し、何も出ない |
| DL/I が設定しない PCB のフィールドにプログラムが値のないバイトを転記し、`EXEC DLI` の後で見る | `x"00"` と表示 | 見たところで実行が終了 |

Micro Focus：**引数はそのレコードの終わりまで続く**ので、呼び出しは短い項目の後ろのバイトを読むことがあります。それが `CBL_ALLOC_MEM` の新しいメモリなら、以前は動いたプログラムが `CALL` で終了します（[UCA072](../../unspecified-behaviour.md#登録済みの点)）。`A(1:n)` は、この n バイトだけに値を入れたメモリの一部です：

| プログラム | 以前のバージョン | 現在 | 対処 |
| --- | --- | --- | --- |
| LL が 9 の `A(1:4)` の `ISRT`、`PURG` | 後ろの 5 バイトは `x"00"` で送られる | 実行が終了 | メモリを埋める：空白 5 つが送られる |
| LL が 9 で、コードまでの `A(1:5)` の `LOG` | 後ろの 4 バイトは `x"00"` で書かれる | 実行が終了 | メモリを埋める：空白 4 つが書かれる |
| `A(1:4)` から 6 バイトのセグメントの `ISRT`、`REPL` | `x"00"` がデータベースに入る | 実行が終了 | メモリを埋める：空白がデータベースに入る |
| 8 バイト未満の `CHKP` の ID、`CHNG` の宛先、MODNAME | 名前の終わりに `x"00"` が付く | 実行が終了 | メモリを埋める |
| 2 バイトの `CHKP`、`XRST` の域の長さ | 見ない | 実行が終了：マニュアルでは 4 バイト | 4 バイトの項目 `PIC S9(9) COMP` にする |
| `A(1:2)` の機能コード `GU` | `AD` | 実行が終了 | メモリを埋める |
| 4 または 8 バイトのセグメント検索引数 `CUST` | `AC`、`AJ` | 実行が終了 | メモリを埋める |
| `)` のないセグメント検索引数 | `AJ` | 実行が終了 | `)` を書く。メモリを埋めるだけでは再び `AJ` |
| `*Q` で終わるセグメント検索引数 | `GL` | 実行が終了 | クラスとその後ろの空白を `*QA ` のように書く。メモリを埋めるだけでは再び `GL` |

「メモリを埋める」とは、プログラムが値を入れる前に、レコード全体に `MOVE SPACES TO` を行うことです。機能コード、セグメント、フィールド、演算子のわかっているバイトがどの名前にも合わなければ、以前と同じくその状況コードで終わり、短い域の `DLET` も以前と同じく削除します。

## OpenTP1

記述に `[opentp1]` があると、`cobaltite run` は日立 OpenTP1 の `CALL` インタフェースの一部を実行します。記述が答えるか、実行中のサービスプログラムが処理するサービスへの RPC、SPP のメインループ、トランザクション、排他制御、メッセージログ、ユーザジャーナル、DAM ファイル、TAM テーブル、MHP のサービスグループでの TP1/NET/TCP/IP 上の `CBLDCMCF` のメッセージ呼び出し（[MCF](#opentp1-mcf)）、[XATMI と TX](#opentp1-xatmi) の呼び出しです。それ以外のプログラムと要求コードは、ページを示して拒否します。`[opentp1]` がなければ、今までどおり各呼び出しに、存在しないプログラムの呼び出しと同じように答えられます（[呼び出し](#呼び出し)）。ステータスコードは `sets` に書きます。探した記録は [evidence.md](../../evidence/README.md#hitachi-opentp1) にあります。

```toml
[opentp1]
atomic-update = true        # UAP がトランザクション属性（atomic_update）を持つ。CBLDCTRN に必要
jnl-max-datasize = 32000    # システムジャーナルサービスの jnl_max_datasize。指定がなければ 32000

[[opentp1.services]]        # プログラムが CBLDCRPC('CALL    ') で呼ぶサービス
group = "SVGRP"             # データ名 F、サービスグループ名
name = "GREET"              # データ名 E、サービス名
answer = "HELLO"            # その応答。データ名 J に入れ、長さを I に入れる。または answer-hex = "C1C2"

[[opentp1.services]]
group = "SVGRP"
name = "SLOW"
status = "00307"            # または、代わりに OpenTP1 が返す PCBL0114 のステータスコード
atomic-update = false       # サービスグループの atomic_update。グループのどのサービスも示さなければ true（DEFI0133）

[[opentp1.services]]
group = "SVGRP"
name = "ORDER"
program = "ORDERPGM"        # 実行中のサービスプログラムの PROGRAM-ID。それを実行する（PCBL0030）

[[opentp1.requests]]        # CBLDCRSV('MAINLOOP') がこの順に受け取る要求。なければ [opentp1] に requests = []
group = "SPPGRP"            # 実行自身のサービスグループ。そのサービスには program が必要
name = "ADDUP"              # サービス名
input = "00120034"          # データ名 A への入力。または input-hex
answer-length = 32          # クライアントの応答の領域の長さ、データ名 D。または no-answer = true
in-transaction = true       # クライアントがトランザクション中に要求する。[opentp1] の atomic-update が必要
ends = "commit"             # クライアントがその後どう終わらせるか。または "rollback"。dam か tam があれば必要

[[opentp1.dam]]             # DAM ファイル、CBLDCDAM の論理ファイル。なければ [opentp1] に dam = []
name = "ACCOUNT"            # データ名 C、論理ファイル名
file = "account.dam"        # ブロックを持つホストのファイル
block-length = 504          # 512 の n 倍から 8 を引いた値、504 から 32760
recoverable = true          # damfile -n なら false。そのとき cacheless = true（-f）も。または deferred = true（-d）
physical-name = "/dam/acct" # STAT が返す物理ファイル。STAT にだけ必要

[[opentp1.tam]]             # CBLDCTAM の TAM テーブル。なければ [opentp1] に tam = []
name = "RATES"
file = "rates.tam"          # レコードを持つホストのファイル
record-length = 40          # tamcre の -r。キーを含むファイルのレコード長
key-length = 4              # -l
key-offset = 0              # -k。キーの前のバイト数
records = 1000              # -m。テーブルの最大レコード数
index = "hash"              # または "tree"、-t
access = "write"            # tamtable の -a。"read"（既定）、"rewrite"、"write"、"reclck"
key-in-data = true          # -s なら false。プログラムのレコードはキーを含まない
```

一回の実行は、SUP や RPC のクライアントのような OpenTP1 の一つのプロセスです。ステータスコードはページのとおりです。

- **CBLDCRPC**（'OPEN    '、'CLOSE   '、'CALL    '。PCBL0124、PCBL0115、PCBL0114）。OPEN をもう一度呼ぶと、失敗した OPEN の後でも 00302。そのときも CLOSE は呼び出し、00000 になります。一度も OPEN を呼んでいない CALL は 00302、データ名 C か要求コードが正しくなければ 00301。C は 0（同期応答型）、1（非応答型。I と J は設定しない）、4（連鎖）で、どれも 32 を加えられます。I より長い応答は 00309、トランザクションの一部なら 00326。1 バイトもない応答と 1 MB を超える応答は 00319。非応答型では I を無視します。0 でも 1 MB を超えても同じです（PCBL0114、(1)）。連鎖 RPC（C = 4）がトランザクションの一部として続いているサービスグループへの、32 を加えた CALL は 00367。トランザクションの終わり、またはそのグループへの同期応答型の CALL（オペランド `rpc_extend_function` がない場合）で連鎖は終わります。
- **失敗した OPEN は呼び出したものと数えます**。どのプログラムにもこの一つの読み方を使います。OPEN をもう一度呼ぶと 00302、CLOSE は 00000。TXOPEN 以外のほかのプログラムは拒否します（`UTP001`）。CALL の 00302、CBLDCLOG の 01901、CBLDCJNL の 01105 は、OPEN を呼び出していないときのコードだからです。
- **CALL がトランザクションの一部になる**のは、トランザクション中に、32 を加えずに、トランザクション属性のあるグループを呼んだときです（PCBL0114、3000-3-D51-A0 の PROG0061）。その CALL が 00311、00317、00319、00323 から 00326 のどれかを返すと、トランザクションはロールバックしかできません。C-COMMIT と U-COMMIT は 00902（PCBL0140、PCBL0144）、C-ROLL と U-ROLL は 00000 です。
- **CBLDCADM('COMPLETE')**（PCBL0034）：00000。Z が 0 でなければ 01831、開始の完了を報告した後なら 01833。
- **CBLDCTRN**（'BEGIN   '、'C-COMMIT'、'C-ROLL  '、'U-COMMIT'、'U-ROLL  '、'INFO    '。PCBL0139 から PCBL0145）。トランザクション中の BEGIN と、トランザクション外のコミットやロールバックは 00905。C-COMMIT と C-ROLL は次のトランザクションを開始し、U-COMMIT と U-ROLL は開始しません。INFO はトランザクション中なら 00001、外なら 00000。正しくない要求コードは 00908。
- **CBLDCLCK**（'GET     '、'RELALL  '、'RELNAME '。PCBL0069 から PCBL0071）。競合するのはトランザクション外のサービスプログラムだけなので（後述）、それ以外では GET は必ず排他を確保します。'TEST  ' なら何も確保しません。トランザクション外は 00455、値の誤りは 00401、解除する排他がなければ 00456。トランザクションが終わると、その排他は解除されます。
- **CBLDCLOG('PRINT   ')**（PCBL0073）：メッセージ ID、要求元プログラム ID、文字列（長さか NUL まで）を一行として実行のメッセージに出します。メッセージログファイルの行ヘッダ、日時、ノードは付けません。一度も OPEN を呼んでいなければ 01901、メッセージ ID、プログラム ID、Z、H の誤りと 1 未満の長さは 01900。
- **CBLDCJNL('UJPUT   ')**（PCBL0063）：UJ レコードは、呼び出しの時点で一行として実行のメッセージに出します：`OpenTP1: user journal, UJ code 1, 5 bytes: HELLO`。印字できる ASCII でないバイトは `X"00FF"` とします。
  - システムジャーナルファイルに出力される内容を、実行はここに出します。データ名 Z（0 か 1）はそのファイルにいつ出力するかだけを示し、ロールバックでも無効にならないので、どちらも行を変えません。
  - それ以外の Z、0 から 255 でない UJ コード、正しくない要求コードは 01101。長さ 0 は 01102。`jnl-max-datasize` - 8 を超える長さは 01103 で、指定がなければ 31992 が上限です（システム定義 3000-3-D52-E0、システムジャーナルサービス定義）。一度も OPEN を呼んでいなければ 01105。

ユーザファイル、つまり DAM ファイルと TAM テーブル（3000-3-D55-A0 と手引 3000-3-D51-A0）：

- **実体。**DAM ファイルはブロックが、TAM テーブルはレコードが順に並んだホストのファイルで、間には何もありません。表 `[[opentp1.dam]]` と `[[opentp1.tam]]` は、`damfile` と `tamtable`（DEFI0107、DEFI0109）、コマンド `damload` と `tamcre`（3000-3-D53-C0 の OPER0423、OPER0586）のオペランドを持ちます。ファイルは実行の前に必要です。長さとキーはそのときに調べ、誤りがあれば何も実行しません。これらのないシステムでは `[opentp1]` に `dam = []`、`tam = []` と書きます。
- **書き込む時点。**トランザクションの変更は、コミットのときにファイルに書きます。ロールバックや失敗した実行では元のままです。実行が正常に終わるときにまだ終わっていないトランザクションは、OpenTP1 と同じくコミットします（PROG0060）。`recoverable = false` の DAM ファイルのブロックはすぐに書きます。
  - コミットはトランザクションのすべてのファイルを書くか、一つも書かないかです。最初のファイルを変更する前にすべてを書き込み用に開き、あとのファイルが失敗すると変更したものを元に戻し、そのあと実行が失敗します。
  - OpenTP1 が回復に使うジャーナルは、実行にはありません。コミットの途中で強制終了すると、新しいブロックやレコードと古いものが混ざることがあり、TAM テーブルの横にファイルが残ることもあります。`<名前>.<プロセス番号>.old` はコミット前のテーブルのコピーで、`<名前>.<プロセス番号>.new` は途中までのことがあります。どちらもあとの実行の妨げにはなりません。レコードを削除したテーブルは全体を置き換えるので、古いテーブルか新しいテーブルのどちらかです。
  - コミットが失敗し、置き換えたテーブルを元に戻せないときは、元のテーブルが横の `<名前>.<プロセス番号>.old` に残り、メッセージがそのファイルを示します。その場で変更したブロックとレコードにはこのようなコピーがなく、メッセージがそのことを示します。
- **別々に起動した二つの実行**が同じ DAM ファイルや TAM テーブルを同時に使えるのは、どちらも読むだけの間に限ります。
  - 一方の実行がファイルを更新するか、更新のためにロックすると、他方の実行によるそのデータの使用はすべて呼び出しの時点で拒否され、メッセージに `which another run has: separate runs can have it together only as long as all of them read it` と出ます。他方が読んでいるファイルの更新も同じです。その呼び出しは何も行いません。拒否された実行は失敗します。コミットしていない内容はファイルに入らず、`recoverable = false` の DAM ファイルに書いたブロックは残ります。
  - 実行は、最初に使ったときから終わるまでファイルを占有します。コミットやロールバックのあとも同じです。二つのシステムが一つのファイルを使う場合を述べたページはないので、ステータスコードはなく、実行は待ちもしません。順番に実行するか、それぞれにファイルのコピーを与えてください。
  - ロックはデータの隣の `<名前>.cobaltite-lock` に掛けます。Micro Focus のプログラムのファイルを実行の間で分けるロックと同じもので、別の実行での両立しない OPEN の状態は 9/065 です（HRLHLHPDFA07）。実行がどのように終わっても、システムが解放します。ロックは名前によるので、一つのファイルの二つのハードリンクは同じファイルとは見なしません。
  - GnuCOBOL、IBM、ISO 1985 のプログラムが、別の実行でそのファイルを相対ファイルか索引ファイルとして使うときも、このロックに従います（[61、93、または実行が止まる](../other-results.md#別の実行が開いている相対ファイルと索引ファイル)）。順ファイルとして使うプログラムはこのロックを調べません。同時に実行しないでください。
  - 終了させられた実行が `<name>.cobaltite-records` に残した、Micro Focus の相対ファイルや索引ファイルの変更は、データファイルにはありません。そのような DAM ファイルや TAM テーブルを使う最初の呼び出しは拒否され、メッセージに `has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them` があります。先に Micro Focus のプログラムでそのファイルを `I-O` で開いて閉じてください。変更がデータファイルに入ります。新しい版の `<name>.cobaltite-records` と、読めないものは、`OPEN` のときと同じように拒否されます。
  - データの隣にファイルを作れないときは、ロックなしで続行し、更新のときに警告を出します。
- **CBLDCDAM**（PCBL0039 から PCBL0048）：OPEN、CLOS、READ、REWT、WRIT、STAT と、回復対象外のファイルのための STRT と END。
  - 回復対象のファイルを変更できるのはトランザクションの中だけです。外でできるのは排他なしの参照目的の READ だけで、ほかは 01600 です（PROG0143）。
  - 呼び出しの順序は表 4-1 と 4-3（PROG0143、PROG0147）のとおりで、そのブロックへの前回の呼び出しで決まります。前回が更新目的の READ でなければ REWT は 01605、更新目的の READ であれば回復対象のブロックの WRIT は 01605 です。更新目的、次に参照目的で READ したあとは、REWT が 01605 になり、WRIT はできます。
  - STAT の前には H、I、J、K を空白にします。2 回目の STAT の前も同じです。空白でなければ 01612 です（PCBL0046）。
  - トランザクションの中で開いた記述子は、その終わりとともに無効になります（以後 01603）。
- **CBLDCTAM**（PCBL0133、PCBL0134、PCBL0137）：レコードの読み込み、更新、追加、削除。トランザクションの中だけです（外では 01721）。ツリー形式にはキーの大小による検索、ハッシュ形式には先頭と次のレコードの検索があり、逆の指定は 01729 です。要求コード V、W、Y、Z は 32767 バイトを超えるレコード用です。
- **排他**は、クライアントとそのサービスの間で競合します。DAM のブロックやファイルはトランザクションのブランチのもの（PROG0146）、TAM のレコードやテーブルはトランザクション全体のもの（PROG0155）、回復対象外の DAM ファイルはプロセスのもの（PROG0147）です。待たない呼び出しは 01602 か 01736 になります。待つ呼び出しは、CBLDCLCK と同じく拒否します。
- **プロセス。**ブランチがこれらのファイルを使ったサービスは、トランザクションが終わるまでプロセスを占有します（PROG0062）。クライアントも同じ種類のファイルを使ったか、すべてのプログラムがリソースマネジャとリンクしていることを `all-linked = true` が示すときは別です（PROG0063）。
- **MAINLOOP。**`dam` か `tam` があると、`in-transaction` の要求には `ends` が必要です。その後のファイルの内容を決めるのはクライアントだからです。
- **SELECT。**このファイルを COBOL のファイルとして OPEN すると拒否します。使えるのは OpenTP1 の呼び出しだけです。

これらのための `[opentp1]` のキー。どれも省略できます。`tam_tbl_lock_mode` は、プログラムから見えないのでキーがありません。`dam_ex_refer_read` にもなく、ここでは `none` です。

| キー | システム定義のオペランド | 値（先頭が既定） | 用途 |
| --- | --- | --- | --- |
| `dam-update-block` | `dam_update_block` (DEFI0104) | 8, 1..32768 | 一つのトランザクション（回復対象外のファイルではプロセス）が更新目的で入力し、出力できるブロックの数。超えると 01613 か 01648 |
| `dam-update-block-over` | `dam_update_block_over` (DEFI0104) | `"error"`, `"flush"` | `"flush"`：更新目的で入力し、まだ書き換えていないブロックだけを数える |
| `dam-transaction-access` | `dam_transaction_access` (DEFI0104) | `"branch"`, `"global"` | `"global"`：トランザクションのブランチが DAM の排他を共有する。ファイル全体の排他は 01600 |
| `tam-cbl-level` | `tam_cbl_level` (DEFI0108) | 0, 1, 2 | 0：排他されたレコードを待つ。1：01736。2：呼び出しのデータ名 I が決める |
| `all-linked` | (PROG0063) | `false`, `true` | すべてのプログラムが DAM と TAM のリソースマネジャとリンクしている |

サービスプログラム（`program` のあるサービスのプログラム）：

- **受け取るものと返すもの**（PCBL0030、PCBL0114）。入力、その長さ、応答の領域、クライアントが示した応答の長さを渡して呼び出します。後の二つに設定した内容がデータ名 J と I に戻ります。I より長ければ 00309（トランザクションの一部なら 00326）、1 未満か 1 MB を超えれば 00319 で、J と I は元の値のままです。RETURN-CODE は見ません。
- **非応答型 RPC**（C = 1）でも、CALL の時点で実行します。そのため、表示する内容は常に同じ位置に出ます。応答の領域と長さはありません。
- **サービスグループは独立したプロセス**です（PCBL0114、(9)）。そのプログラムは自分の記憶域、EXTERNAL レコード、ファイルを持ちます。記憶域は次のサービスまで残りますが、INITIAL プログラムでは残りません（PCBL0030）。ファイルは実行の終わりに閉じます。
- **そのメインプログラムは実行しません**。ソースになくてもかまいません。PCBL0029 では、メインプログラムが CBLDCRSV('MAINLOOP') の前にプロセスを初期化できますが、それは起こりません。プロセスの開始時に、実行のメッセージがそれを示します：`OpenTP1: the process of the service group SVGRP starts without its main program: …`
- **一つのプロセスが開いているファイル**を別のプロセスも開くとき（SORT の USING と GIVING も含みます）：どちらも読むだけなら共有します。そうでなければ、Net Express 3.0 と Server Express 1.0 以降の Micro Focus では、一つの実行単位の中と同じく、二つめの OPEN の状態が 9/065 になります（[execution.md](../../dialects/compatibility/execution.md) を参照）。ほかの版と方言では、そこで実行を拒否します。閉じたファイルはどのプロセスからも使えます。
  - `AUTOLOCK`、`FILESHARE`、`MS`、`LOCK MODE`、`SHARING` では、一つの実行単位の中で同時に開ける場合に、プロセスの間でも同時に開け、互いにレコードをロックします。あるプロセスがロックしたレコードに対して、別のプロセスは 9/068 になります（[execution.md](../../dialects/compatibility/execution.md) を参照）。
  - ロックは、サービスプログラムが戻ったあとも残ります。そのプロセス自身によるそのファイルの次の入出力（`START` を除く）で解放されます。一度に複数のレコードをロックするファイル（`LOCK ON MULTIPLE RECORDS`）では、そのプロセス自身の `UNLOCK`、`COMMIT`、`ROLLBACK`、`CLOSE` でだけ解放されます（HRLHLHPDF209）。別のプロセスの操作では何も解放されません。
  - 別のプロセスがロックしたレコードに対する `READ WITH WAIT` と、`RETRYLOCK` での `READ` は拒否します。そのプロセスはこのプロセスが制御を返すまで先に進まないので、永久に待つことになるためです。これらを使わなければ、状態は 9/068 です。
  - これらの設定では、別のプロセスが書き込み用に開いているファイルに対する `USING` のある `SORT` を拒否します。
- **失敗したサービスプログラム**は、その位置を示して実行を終わらせます。OpenTP1 ならそのプロセスを終わらせて続けます。クライアントは 00307、`watch_time` が無限なら 00314、オペランド `rpc_extend_function` を指定していれば 00378 を受け取り（PCBL0114、(3) と (7)）、C = 1 では何も受け取りません。記述のサービスに `status` を書けば、クライアントにそのようなコードを返せます。
- **トランザクション。**クライアントのトランザクションの一部として呼ばれると、そのブランチになります。INFO は 00001、BEGIN とほかの終了の要求は 00905、U-ROLL は 00000 で、その後トランザクションはロールバックしかできません（PCBL0139 から PCBL0145）。それ以外ではトランザクションの外にあり、自分のトランザクションを持てます。
- **すでにロールバックしかできないトランザクション中の CALL** も、ほかと同じようにサービスを実行し 00000 になります。これは私たちの読み方です。PCBL0114 はこの場合の別のコードを示していません。
- **排他**はトランザクション全体のものです（PCBL0069）。その外のサービスは、それを呼び出したクライアントと競合します。NOWAIT の GET は 00450（どちらも参照だけなら確保）。待つ GET は拒否します。実行はサービスが終わってからクライアントを続け、排他サービスの時間もないためです。
- **グループのプロセスは一つ**で、指定がないときの `parallel_count` = 1 です（DEFI0133）。二つめが必要な CALL は拒否します。待っているサービスをそのグループが実行しているとき（PROG0044）、連鎖 RPC が占有しているとき（PROG0043）、非応答型の呼び出しの後や複数のブランチ（一つの連鎖 RPC のすべての CALL のブランチを合わせて数える）でトランザクションの一部になっているとき（PROG0062、PROG0063）です。非応答型 RPC はプロセスを待つこともできますが、実行は CALL の時点でしか実行しないので、そのときは拒否します。

CBLDCRSV('MAINLOOP')（PCBL0129）。実行自身が SPP のとき（PCBL0029）：

- `[[opentp1.requests]]` のサービスプログラムを、メインプログラムのプロセスで順に実行し、SPP の終了が要求されたものとして 00000 になります。要求はすべて一つのグループのものです。
- 各要求がクライアントに返すものは実行のメッセージに出します：`OpenTP1: the service ADDUP of the group SPPGRP gives its client 00000, 5 bytes: HELLO`。印字できる ASCII でないバイトは `X"00FF"` のように書きます。
- 前に OPEN がないか、すでに呼び出していれば 00302。データ名 C が 0 でないか、要求コードが正しくなければ 00301。

<a id="opentp1-mcf"></a>TP1/NET/TCP/IP 上の MCF、`CBLDCMCF` のメッセージ呼び出しです（PCBL0074 から PCBL0105。メッセージ呼び出しの形式は TP1/NET/TCP/IP の TCPI0068 から TCPI0086）。MHP のサービスグループとして実行するプロセスでは、メインプログラムが `CBLDCRPC('OPEN    ')`、`CBLDCMCF('OPEN    ')`、`CBLDCMCF('MAINLOOP')`、`CBLDCMCF('CLOSE   ')`、`CBLDCRPC('CLOSE   ')` を呼びます（PCBL0029）。`CBLDCMCF('MAINLOOP')` は `[[opentp1.mcf-messages]]` のメッセージを順に受け取り、それぞれについて、そのアプリケーション（`[[opentp1.mcf-applications]]`）の MHP のサービスプログラムを、パラメタなしで、`[opentp1]` のトランザクション属性（`atomic-update`。PROG0112 of 3000-3-D51-A0）で、実行自身のプロセスの中で実行します。

- **実行する呼び出し。**`OPEN`、`CLOSE`、`MAINLOOP`、`RECEIVE`、`SEND`、`REPLY`、`COMMIT`、`'RTN '` の `ROLLBACK`、`CONTEND`、`TEMPGET`、`TEMPPUT`（PCBL0077、PCBL0078、PCBL0079、PCBL0081、PCBL0082、PCBL0083、PCBL0085、PCBL0087、PCBL0088、PCBL0096、PCBL0097。TCPI0068、TCPI0069、TCPI0071、TCPI0073）。ほかの要求コードはすべてページを示して拒否し、TCP/IP 以外のプロトコルは記述を読むときに拒否します。
- **記述。**`[[opentp1.mcf-applications]]` は `name`（1 から 8 文字の ASCII の英数字、アプリケーション名。PROG0106）、`program`（MHP のサービスプログラムの PROGRAM-ID。PCBL0031）、`type`（`"noans"`、`"ans"`、`"cont"` のアプリケーション型。PROG0104）、`"cont"` では `tempsize`（一時記憶のバイト数、1 から 32000。記述が示さなければ 4096。PCBL0096）を持ちます。`[[opentp1.mcf-terminals]]` は `name`（1 から 8 文字の ASCII、論理端末。TCPI0069）、`protocol`（実行するのは `"tcp/ip"` だけで、これが既定。TCPI0068 から TCPI0086）、`reply`（`replymsg` のある接続では `true`。REPLY に必要。既定は `false`。TCPI0071）を持ちます。`[[opentp1.mcf-messages]]` は `application`、`terminal`（入力の論理端末、データ名 P）、`data` か `data-hex`（一つのセグメント、最大 1 MB。TCPI0069）、任意で `date`（YYYYMMDD）と `time`（HHMMSS00）を持ちます。省略すると RECEIVE のデータ名 E と F は記述の `now` になります。`mcf-messages = []` はメッセージなしです。これらの表があるとき、`[opentp1]` に `atomic-update` が必要です。
- **MCF イベントの MHP は実行しません。**MCF が自分で起動するもので、受け取る内容にはコネクション名、サービスグループ、トランザクションブランチ ID など、記述にない値があります（3000-3-D70-60 の 5.2.4、表 5-4 と表 5-5）。
  - **イベントが起こるとき。**`"ans"` か `"cont"` の MHP が REPLY せずに終わるか、どの型でも（`"noans"` も）MHP のトランザクションがその終了時にロールバックすると、`ERREVT3` が起こります。RECEIVE で先頭セグメントを受け取る前なら `ERREVT2` です（3000-3-D51-A0 の 3.7.1 (3) と 3.10）。そのイベントの MHP はメッセージを送信でき、継続問い合わせ応答を続行することもできます（3000-3-D70-60 の 2.3.5 (6)(a)）。
  - **どのイベントの MHP もないシステム：**`[opentp1]` に `mcf-events = []` を書いてください。実行は次のメッセージに進み、継続問い合わせ応答はそこで終了します（2.3.5 (6)(b)）。MHP を再スケジュールせず（`reschedulecnt` が既定の 0。3000-3-D52-E0）、`"ans"` の MHP が REPLY したかを検査する（`mcfaalcap` の `replychk=yes`、既定。3000-3-D70-60）システムであることも表します。
  - **その MHP があるか、分からないとき：**`mcf-events` を書かないでください。実行はそのような終了のところで止まり（`… ended without REPLY, which gives the MCF event ERREVT3 …`）、そのあとに起こることは実行しません。
  - **イベントの名前を持つアプリケーション**には、`mcfaalcap` の `kind` と同じ `kind` が必要です（3000-3-D52-E0）。`kind = "user"` は利用者のアプリケーションで、ほかと同じように実行します。`kind = "mcf"` はイベントの MHP で、何も実行する前に拒否します。ほかのアプリケーションを実行するには取り除いてください。名前は `ERREVT1` から `ERREVT4`、`ERREVTA`、`SERREVT`、`SCMPEVT`、`CERREVT`、`VERREVT`、`COPNEVT`、`VOPNEVT`、`CCLSEVT`、`VCLSEVT`（3000-3-D51-A0 の 3.10）と、`RHLDEVT`、`MDELEVT`（3000-3-D70-60 の 5.2.1）です。
  - **`SCMPEVT` を求める SEND**（メッセージの送信完了のイベント）は、メッセージを出す前に実行を止めます。`mcf-events = []` があれば止まらず、そのビットは無効です。データ名 V は 1 バイトの `X"10"` のビットで求めます（3000-3-D70-60 の 238 と 239 ページ）。AIX と HP-UX では形式 1 の 8 バイト目と形式 2 の 2 バイト目、Linux と Windows では 5 バイト目と 1 バイト目です。記述はプラットフォームを示さないので、どちらのバイトも対象です。LOW-VALUE と空白は求めません。
  - **ほかのイベント**、たとえばコネクションの確立の `COPNEVT` では、実行は止まりません。その MHP がすることは示されません。
- **RECEIVE**（TCPI0069）：`'FRST'` はセグメントを W に、長さを U に（形式 2 は長さ + 4）、端末を P に、日付と時刻を E と F に返します。データ名 G はセグメントを受ける領域の長さです：形式 1 のデータは G-8 バイト（W は U と V のあとの 12 バイト目から）で、三つ目のパラメタは 4+G バイトを要します。形式 2 のデータは G-4 バイト（最大 32763）で、三つ目のパラメタは G バイトを要します。長いセグメントは切り詰められて 72013、G が 9（形式 1）か 5（形式 2）未満なら 72036、C が別の値なら 72025、D、N、T、M7 が違えば 72016、O が違えば 72024 です。2 回目の `'FRST'` は 71000、単一セグメントのあとの `'SEG '` は 71001、そのあとのすべての呼び出しは 72000 で、`'FRST'` の前も 72000 です。ページが空白か 0 を求めるデータ名 H から M3、R、および M4 から M6 がそうでなければ、UTP031 として拒否します。
- **SEND**（TCPI0073）と **REPLY**（TCPI0071）：形式 1 は U が 9(9) COMP、V が X(8)、W が 12 バイト目から。形式 2（`M7 = '2'`）は U が 9(4) COMP、V が X(2)、W が 4 バイト目からで、U は長さ + 4 です。セグメントはコミット時または MHP がロールバックせずに終わるときに実行のメッセージに出ます：`OpenTP1: MCF SEND to TERM1, 5 bytes: HELLO` または `OpenTP1: MCF REPLY to TERM1, 5 bytes: HELLO`。印字可能な ASCII でないバイトは `X"00FF"` と書きます。SEND は `mcf-terminals` の端末と、その前の RECEIVE が必要です。REPLY は `reply = true` の端末と、`"noans"` でないアプリケーションと、その前の RECEIVE が必要です（72000、72001）。M4 = 16 は上限を 1048576 バイトに上げます（形式 2 では 72016、上限を超えると 71002）。U が 0 以下（形式 2 は 0 から 4）なら 72041、H は 72026、I は 72020、SEND の J、M1、M4、M7、N、T は 72016、K は 72017、M6 は 72019、SEND の O は 72024 です。ページが空白か 0 を求めるデータ名 C、D、G、L、M2、M3、M5（および REPLY の J、M1、O、P、Q と SEND の Q、R）がそうでなければ、UTP031 として拒否します。REPLY のデータ名 R は次に起動するアプリケーションで、`"cont"` 型でないアプリケーションが設定すれば 72011、それで指定したアプリケーションが別の型なら 72045、最初の名前と違う名前は 72046、`mcf-applications` にない名前は 72047、CONTEND のあとは 72044 です。
- **COMMIT**（PCBL0078）は `atomic-update = true` の `"noans"` のアプリケーションで、RECEIVE のあとにだけ使えます。コミットして次のトランザクションを始め、00000 を返します。トランザクションがロールバックしかできないときは 70906 で、そのとき SEND と REPLY が出したセグメントは出しません（PROG0107）。ほかの呼び出しは 72000 です。**ROLLBACK**（PCBL0087）は `'RTN '` でロールバックし、新しいトランザクションで 00000 を返します。`'RTRY'` と `'NRTN'` は、MHP のプロセスが終わるか再スケジュールされるので、実行しないものとして拒否します。C が違えば 72027、D が違えば 72016、RECEIVE の前かトランザクション属性がなければ 72000 です。
- **CONTEND、TEMPGET、TEMPPUT**（PCBL0079、PCBL0096、PCBL0097。TCPI0068）は `"cont"` のアプリケーション用です。一時記憶は最初は `tempsize` バイトの 0 で、論理端末ごとに継続問い合わせ応答の終了まで保たれます。終了するのは CONTEND を呼び出したとき、MHP が REPLY せずに終わったとき、または MHP のトランザクションがその終了時にロールバックしたときです（3000-3-D51-A0 の 3.6.6 (3) と (4)）。`'RTN '` の ROLLBACK はその MHP の TEMPPUT と CONTEND を取り消し、応答は元のデータで続きます（PCBL0087、3000-3-D70-60 の 2.3.5 (4)(d)）。別の型のアプリケーションは 72101、RECEIVE の前は 72106、RECEIVE の前の CONTEND は 72000、CONTEND の 2 回目と CONTEND のあとのこれらの呼び出しは 72107、REPLY で次に起動するアプリケーションを設定したあとの CONTEND は 72111、TEMPGET の前の TEMPPUT は 72105、TEMPPUT の長さが 1 未満（形式 2 は 6 を超えない）か `tempsize` を超えるときは 72035、TEMPGET が切り詰めるときは 72013、G が 9（形式 1）か 7（形式 2）未満は 72036、N か S が違えば 72016 です。ページが空白か 0 を求めるデータ名 C、D、H から M6、O から R、TEMPGET と TEMPPUT の `'1'` でも `'2'` でもない M7、TEMPPUT の 0 でない G がそうでなければ、UTP031 として拒否します。
- **トランザクション。**`atomic-update = true` では、MHP のサービスプログラムはそれぞれ独自のトランザクションです。`"ans"` か `"cont"` のサービスが REPLY せずに終わるとロールバックし（PROG0104）、そうでなければトランザクションがロールバックしかできない場合を除きコミットします。トランザクション属性がないとき、COMMIT と ROLLBACK は 72000 です。
- **SPP のサービスプログラムでは**、RECEIVE、REPLY、COMMIT、ROLLBACK、CONTEND、TEMPGET、TEMPPUT は 72000 です（そこでは CBLDCMCF RECEIVE を呼べません）。SEND はトランザクションの外で 72000、中では実行しないものとして拒否します。MHP のサービス関数での CBLDCTRN は UTP007 として拒否します（PROG0112 of 3000-3-D51-A0）。メインプログラムで、MHP のサービス関数の外から行うメッセージ呼び出しは 72000 を返します。MHP でない UAP についてのページのステータスです（PCBL0078、PCBL0087。TCPI0068、TCPI0071、TCPI0073）。

例、`mhp.toml`：

```toml
format = 1
[opentp1]
atomic-update = true

[[opentp1.mcf-terminals]]
name = "TERM1"
reply = true

[[opentp1.mcf-applications]]
name = "GREET"
program = "GREETPGM"
type = "ans"

[[opentp1.mcf-messages]]
application = "GREET"
terminal = "TERM1"
data = "WORLD"
date = "20261228"
time = "12345600"
```

メインのプログラム `MHP.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MHPMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RPC-AREA.
          02 RPC-CODE PIC X(8).
          02 RPC-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 RPC-C PIC S9(9) COMP VALUE 0.
       01 MCF-OPEN-CLOSE.
          02 OC-CODE PIC X(8).
          02 OC-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 OC-C PIC S9(9) COMP VALUE 0.
          02 OC-D PIC X(12) VALUE LOW-VALUE.
       01 MCF-MAIN.
          02 MM-CODE PIC X(8) VALUE 'MAINLOOP'.
          02 MM-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 MM-C PIC X(16) VALUE LOW-VALUE.
       PROCEDURE DIVISION.
           MOVE 'OPEN    ' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           MOVE 'OPEN    ' TO OC-CODE
           CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
           CALL 'CBLDCMCF' USING MCF-MAIN
           DISPLAY 'MCF ' MM-STATUS
           MOVE 'CLOSE   ' TO OC-CODE
           CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
           MOVE 'CLOSE   ' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           STOP RUN.
```

サービスのプログラム `GREETPGM.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GREETPGM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 MCF-RECV.
          02 MF-CODE PIC X(8).
          02 MF-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 MF-C PIC X(4) VALUE 'FRST'.
          02 FILLER PIC X(4).
          02 FILLER PIC X(8).
          02 FILLER PIC X(8).
          02 MF-G PIC S9(9) COMP VALUE 1024.
          02 MF-H PIC X(4) VALUE SPACES.
          02 FILLER PIC X(4).
          02 FILLER PIC X(4).
          02 FILLER PIC X(4).
          02 FILLER PIC X(8).
          02 FILLER PIC X(4).
          02 FILLER PIC X(8).
          02 FILLER PIC X(4).
          02 MF-M4 PIC S9(9) COMP VALUE 0.
          02 MF-M5 PIC S9(9) COMP VALUE 0.
          02 FILLER PIC X(1).
          02 MF-M7 PIC X(1) VALUE '1'.
          02 FILLER PIC X(14) VALUE LOW-VALUE.
       01 MCF-ID2.
          02 FILLER PIC X(4) VALUE SPACES.
          02 MF-TERM PIC X(8) VALUE SPACES.
          02 FILLER PIC X(8) VALUE SPACES.
          02 FILLER PIC X(8) VALUE SPACES.
          02 FILLER PIC X(28) VALUE LOW-VALUE.
       01 MCF-SEG.
          02 MF-U PIC S9(9) COMP VALUE 0.
          02 FILLER PIC X(8) VALUE LOW-VALUE.
          02 MF-DATA PIC X(1024) VALUE SPACES.
       PROCEDURE DIVISION.
           MOVE 'RECEIVE ' TO MF-CODE
           CALL 'CBLDCMCF' USING MCF-RECV MCF-ID2 MCF-SEG
           IF MF-STATUS = '00000'
               MOVE 'REPLY   ' TO MF-CODE
               MOVE SPACES TO MF-C MF-TERM
               MOVE 0 TO MF-G
               MOVE 'EMI ' TO MF-H
               MOVE 5 TO MF-U
               MOVE 'HELLO' TO MF-DATA
               CALL 'CBLDCMCF' USING MCF-RECV MCF-ID2 MCF-SEG
           END-IF
           EXIT PROGRAM.
```

コマンドと表示される内容：

```
cobaltite run --preprocess --dialect MF --input mhp.toml MHP.cbl GREETPGM.cbl
```

`MCF 00000` を表示し、メッセージに `OpenTP1: MCF REPLY to TERM1, 5 bytes: HELLO` を出します。

<a id="opentp1-xatmi"></a>XATMI と TX、X/Open の呼び出し（PCBL0163 から PCBL0188）：TPCALL、TPSVCSTART、TPRETURN と TX のすべての呼び出しを実行します。領域の登録集は内蔵していて、サービスプログラムを終える TPRETURN もあります。これらを使うプログラムでは、記述に次のものが必要です：

- **TPCALL には**、各サービスを `[[opentp1.xatmi-services]]` に、X_COMMON の各レコードの長さを `[[opentp1.records]]` に書きます。どちらもプログラムからはわかりません。
- **TX には**、`atomic-update` を書きます。プログラムが TXOPEN を呼ぶときは不要です。
- **`xatmi-services` があって TXINFORM を呼ぶときは**、`trn-expiration-time` を書きます。OpenTP1 は XATMI に 0 以外の値を求めています（PROG0190）。`xatmi-services` がないときは、指定がなければ 0 です。

例、`orders.toml`：

```toml
format = 1

[opentp1]
atomic-update = true           # UAP にトランザクション属性があり、TXOPEN を呼ばなくてよい
trn-expiration-time = 180      # trn_expiration_time：TXSETTIMEOUT までの TXINFORM の値。XATMI では 0 以外

[[opentp1.records]]            # X_COMMON のレコード
subtype = "order"              # その SUB-TYPE
length = 14                    # そのバイト数

[[opentp1.xatmi-services]]
name = "STOCK"                 # SERVICE-NAME、1 から 15 文字。一つのサービスだけが使う
group = "STOCKGRP"             # サービスグループ。CBLDCRPC のサービスは入れない
accepts = ["X_COMMON order"]   # service 句の型。ALL は ["ALL"]、void は []
program = "STOCKPGM"           # 実行中のサービスプログラムの PROGRAM-ID
atomic-update = true           # サービスグループのもの。CBLDCRPC と同じで、指定がなければ true

[[opentp1.xatmi-services]]
name = "PRICE"
group = "PRICEGRP"
accepts = ["X_OCTET"]
answer = "000980"              # プログラムなしでサービスが返すもの。または answer-hex
type = "X_OCTET"               # その型。指定がなければ X_OCTET。または "X_COMMON order"
appl-code = 0                  # APPL-RETURN-CODE。指定がなければ 0
fail = false                   # true：TPESVCFAIL

[[opentp1.xatmi-services]]
name = "CLOSED"
group = "CLOSEDGRP"
accepts = ["ALL"]
status = "TPESYSTEM"           # または TPENOENT、TPEOS、TPEPROTO、TPESVCERR、TPETIME
rollback-only = true           # TPESYSTEM だけに使い、そこでは必須：トランザクションがロールバックしかできなくなるか
```

クライアント、`CLIENT.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLIENT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RPC-AREA.
          02 RPC-CODE PIC X(8).
          02 RPC-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 RPC-FLAGS PIC S9(9) COMP VALUE 0.
       01 TX-RETURN-STATUS.
          COPY TXSTATUS.
       01 TPSVCDEF-REC.
          COPY TPSVCDEF.
       01 ORDER-TYPE.
          COPY TPTYPE.
       01 ORDER-REC.
          02 ORDER-ITEM PIC X(10) VALUE 'APPLES'.
          02 ORDER-COUNT PIC 9(4) VALUE 12.
       01 REPLY-TYPE.
          COPY TPTYPE.
       01 REPLY-REC.
          02 REPLY-ITEM PIC X(10).
          02 REPLY-COUNT PIC 9(4).
       01 TPSTATUS-REC.
          COPY TPSTATUS.
       PROCEDURE DIVISION.
           MOVE 'OPEN' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           CALL 'TXBEGIN' USING TX-RETURN-STATUS
           INITIALIZE TPSVCDEF-REC ORDER-TYPE REPLY-TYPE TPSTATUS-REC
           MOVE 'STOCK' TO SERVICE-NAME
           MOVE 'X_COMMON' TO REC-TYPE OF ORDER-TYPE
           MOVE 'order' TO SUB-TYPE OF ORDER-TYPE
           MOVE 14 TO LEN OF ORDER-TYPE LEN OF REPLY-TYPE
           CALL 'TPCALL' USING TPSVCDEF-REC ORDER-TYPE ORDER-REC
               REPLY-TYPE REPLY-REC TPSTATUS-REC
           IF TPOK
               CALL 'TXCOMMIT' USING TX-RETURN-STATUS
               DISPLAY 'LEFT ' REPLY-COUNT
           ELSE
               CALL 'TXROLLBACK' USING TX-RETURN-STATUS
               DISPLAY 'NO STOCK'
           END-IF
           MOVE 'CLOSE' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           STOP RUN.
```

サービスプログラム、`STOCKPGM.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCKPGM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 STOCK-LEFT PIC 9(4) VALUE 100.
       01 TPSVCDEF-REC.
          COPY TPSVCDEF.
       01 TPTYPE-REC.
          COPY TPTYPE.
       01 DATA-REC.
          02 ORDER-ITEM PIC X(10).
          02 ORDER-COUNT PIC 9(4).
       01 TPSTATUS-REC.
          COPY TPSTATUS.
       01 TPSVCRET-REC.
          COPY TPSVCRET.
       PROCEDURE DIVISION.
           MOVE 14 TO LEN
           CALL 'TPSVCSTART' USING TPSVCDEF-REC TPTYPE-REC DATA-REC
               TPSTATUS-REC
           MOVE 0 TO APPL-CODE
           IF ORDER-COUNT > STOCK-LEFT
               SET TPFAIL TO TRUE
           ELSE
               SUBTRACT ORDER-COUNT FROM STOCK-LEFT
               MOVE STOCK-LEFT TO ORDER-COUNT
               SET TPSUCCESS TO TRUE
           END-IF
           COPY TPRETURN.
```

コマンド：

```
cobaltite run --preprocess --dialect MF --input orders.toml CLIENT.cbl STOCKPGM.cbl
```

表示：

```
LEFT 0088
```

呼び出しの動作：

- **TPCALL**（PCBL0168）は TP-STATUS を返します。TPOK と TPESVCFAIL では、応答とその型と LEN、APPL-RETURN-CODE も返します。OTPTYPE-REC の LEN より長い応答は切り捨て、TPTRUNCATE になります。ほかのステータスでは TP-STATUS だけが変わります。
  - 0 でも 1 でもないフラグ、SERVICE-NAME なし、OTPTYPE-REC の 1 未満の LEN、入力の負の LEN は TPEINVAL です。
  - サービスが受け取らない型は TPESYSTEM です。トランザクション中なら、TPNOTRAN でも、ロールバックしかできなくなります。型なしでデータを送らないのは REC-TYPE が SPACES のときだけで、LOW-VALUES や前に空白のある名前は誤った型です。
  - TPNOCHANGE で応答が別の型なら TPEOTYPE、`atomic-update = false` のグループをトランザクション中に TPTRAN で呼ぶと TPETRAN です。
- **サービスプログラム**（PCBL0176、PCBL0174）にパラメタはありません。最初に TPSVCSTART を呼んで入力を受け取り、TPRETURN で終わります。そのあとに置けるのは EXIT PROGRAM か GOBACK だけです。TPRETURN なしで終わると、クライアントは TPESVCERR になります。プロセスは[上の](#opentp1) CBLDCRPC と同じで、独自の記憶域とファイルを持ち、グループに一つで、メインプログラムは実行しません。
- **トランザクション。**TPTRAN では、サービスはクライアントのトランザクションのブランチです。その TPESVCFAIL、TPESVCERR、TPEOTYPE のあとはロールバックしかできず、TXCOMMIT は TX-ROLLBACK になります。TPNOTRAN のときとトランザクションの外では、サービスは自分のトランザクションを持てます。
- **TX**（PCBL0180 から PCBL0188）。トランザクションは CBLDCTRN のものと同じなので、CBLDCRPC、CBLDCLCK、CBLDCDAM、CBLDCTAM も加わります。
  - CBLDCRPC('OPEN    ') の前の TXOPEN は TX-ERROR です（PROG0197）。TXOPEN を呼ぶ UAP にトランザクション属性は要りません（PROG0196）。どちらもないときと TXCLOSE のあとは、ほかの呼び出しは TX-PROTOCOL-ERROR です。
  - トランザクション中の TXBEGIN と TXCLOSE、外での TXCOMMIT と TXROLLBACK、ブランチでの TXCOMMIT は TX-PROTOCOL-ERROR です。ブランチでの TXROLLBACK のあとは、トランザクションはロールバックしかできません。
  - MHP の中、つまりそのサービスプログラムと、CBLDCMCF('MAINLOOP') を呼ぶメインプログラムでは、TX でトランザクションを制御できず、TPCALL も呼び出せません（表 4-2、PCBL0163）。そこでは TXCLOSE、TXCOMMIT、TXROLLBACK、TXINFORM、TXSETCOMMITRET、TXSETTIMEOUT、TXSETTRANCTL は TX-PROTOCOL-ERROR で、メッセージのトランザクション中の TXBEGIN も同じです。TPCALL は TPEPROTO です。何も変わらず、メッセージのトランザクションは続きます。終えるには CBLDCMCF('COMMIT  ') か CBLDCMCF('ROLLBACK') を使います。
  - TXSETTRANCTL で TX-CHAINED にすると、TXCOMMIT と TXROLLBACK は次のトランザクションを始めます。TXSETCOMMITRET が受け付けるのは TX-COMMIT-COMPLETED だけで、もう一つの値は TX-NOT-SUPPORTED です。
  - TXINFORM はトランザクション中なら 1、外なら 0 です。XID-DATA は実行の中でのトランザクションとブランチの番号で、OpenTP1 の識別子ではありません。
  - TRANSACTION-STATE は、TXROLLBACK を呼んだブランチでは TX-ROLLBACK-ONLY です。連鎖型 RPC の次の CALL でも、トランザクションを始めたクライアントでも同じです。ほかのブランチのためにロールバックしかできなくなったときの、このブランチでの値を示すページはなく、TXINFORM で実行が止まります（`UTP033`）。
- **時間は監視しません**：TRANSACTION-TIMEOUT もブロッキングタイムアウトも、何も終わらせません。`status = "TPETIME"` を書くと、クライアントはブロッキングタイムアウトになります。

実行を止めるもの：

- **開始前**：実行するプログラムの中にないか、実行が始まるプログラムである `program`。`[mq]` と、実行自身のものでないグループの `program` の組み合わせ。そのような `program` があり、実行のどれかのプログラムに `EXEC SQL`、`EXEC CICS`、`EXEC DLI`、通信機能があるもの（そのプロセスに独自のものが必要なため）。`EXEC SQL` のある実行での `in-transaction` の要求。`mcf-applications` のサービスプログラムで実行するプログラムの中にないか、実行が始まるプログラム。パラメタのある MHP のサービスプログラム（`UTP008`）。`EXEC SQL` のある実行でのトランザクション属性のある MHP。実行しない（CBLDCADT、CBLDCDMB、CBLDCIST、CBLDCJUP、CBLDCPRF、CBLDCRAP、CBLDCRTS、CBLDCUTO、CBLDCXAT、TPACALL、TPGETRPLY、TPCANCEL、TPADVERTISE、TPUNADVERTISE、TPCONNECT、TPDISCON、TPSEND、TPRECV）プログラムの、定数による `CALL`。データが EBCDIC の実行単位も同じです。コードを ASCII として読むためです。実行のどれかのプログラムに `CHAIN` があるときも、そこに到達しなくても拒否します：`not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process`。`[opentp1]` がなければ実行します（[CHAIN](../calls.md#chain-文)）。
- **呼び出しの時点**（要求コードはそのときにわかるため）：拒否する要求コード（CBLDCRPC の POLLANYR、DISCARDF、DISCARDS、GETERDES、CLTSEND、GETCLADR、GETGWADR、GETSVPRI、SETSVPRI、GETWATCH、SETWATCH、SVRETRY、CBLDCADM の COMMAND、STATUS、CBLDCTRN の RMSELECT、CBLDCDAM の HOLD、RLES、CBLDCTAM の GST、INFO、CBLDCMCF の ADLTAP、APINFO、EXECAP、RECVSYNC、RESEND、SENDRECV、SENDSYNC、TACTCN、TACTLE、TDCTCN、TDCTLE、TDLQLE、TIMERCAN、TIMERSET、TLSCN、TLSCOM、TLSLE、TLSLN、TOFLN、TONLN）、非同期応答型 RPC（C = 2）、ドメイン修飾したサービスグループ（256 を加算）、1 MB を超える入力や応答、`services` が答えないサービス、非応答型の CALL が返すことのない `status`（PCBL0114、(9)）、上のプログラムの一意名による呼び出し。
- **呼び出しの時点**、プログラムがページの規則に反し、ページがそのステータスコードを示していないとき。これらは[マニュアルで定まらない点](../../unspecified-behaviour.md#登録済みの点)で、どのレベルでも拒否します：成功した CBLDCRPC('OPEN    ') が前にない呼び出し（`UTP001`、PCBL0124）、CBLDCRPC('CLOSE   ') の後の、要求コードを問わない呼び出し（`UTP002`、PCBL0115）、`atomic-update = false` での CBLDCTRN（`UTP003`、PCBL0139）、パラメタの数の違い（`UTP004`）、ページのデータ名より短いパラメタ（`UTP005`、PCBL0027）。
- **TP1/NET/TCP/IP の CBLDCMCF の呼び出しの時点**、ページがプログラムに定め、破ったときのステータスコードを示さないこと。これもどのレベルでも拒否します：`OPEN`、`MAINLOOP`、`CLOSE` の呼び出し順（`UTP030`、PCBL0077、PCBL0081、PCBL0082）、`CLOSE` と `COMMIT` のデータ名 C、`TEMPGET` と `TEMPPUT` のデータ名 M7（`UTP031`、PCBL0077、PCBL0078、PCBL0096、PCBL0097）、MHP のサービスプログラムでの `UTP006`、`UTP007`、`UTP008`（PCBL0031）。
- **XATMI と TX の呼び出しの時点**、ページが禁じているか、ページで定まらないもの。`UTP032` と `UTP034` のほかは、どのレベルでも拒否します：
  - `UTP024`：一つのプロセスでの CBLDCTRN と TX。併用できません（PROG0197）。TXCLOSE と TXINFORM を含む、TX の九つの呼び出しすべてです。
  - `UTP025`：トランザクション中か MHP の中での TXOPEN（PCBL0163）。以前のビルドは、MHP の中のトランザクションの外（メインプログラムで CBLDCRPC('OPEN    ') のあとなど）では `TX-OK` を返しました。MHP から TXOPEN を除いてください。そのトランザクションは CBLDCMCF で終えます。
  - `UTP026`：LEN が 0 の X_OCTET のレコード。`accepts = []` のサービスへのものを除きます（PCBL0168、PCBL0174）。
  - `UTP027`：CBLDCRPC が呼んだサービスプログラムでの TPSVCSTART と TPRETURN（PCBL0215）。
  - `UTP028`：サービスプログラムが呼んだプログラムでの TPRETURN と、TPRETURN のあとの、サービスプログラムの終わり以外のすべての処理。REWRITE や DISPLAY など（PCBL0174、PROG0192）。
  - `UTP029`：TPNOCHANGE で、応答が別の型で、データがないか TPFAIL のとき（PCBL0168）。
  - `UTP032`：MHP の中の、トランザクションの外での TXBEGIN。メインプログラムか、トランザクション属性のないときです。表 4-2 は許し（PCBL0163）、そのページと手引は禁じています（PCBL0180、PROG0195）。`--unspecified UTP032=unguaranteed` で、これとそのトランザクションの中の TX の呼び出しを、SPP と同じように警告付きで実行します。以前のビルドは何も示さずに実行しました。MHP では、TX のほかの呼び出しは `TX-PROTOCOL-ERROR`（-5）、TPCALL は TPEPROTO になりました。TXINFORM は以前 0 か 1 でした。
  - `UTP033`：ほかのブランチかクライアントのためにロールバックしかできなくなったトランザクションの、ブランチでの TXINFORM（PCBL0183、PCBL0185）。以前のビルドは 1 を返し、TRANSACTION-STATE は TX-ACTIVE（0）、ロールバックしたブランチを自分で呼んだブランチでは TX-ROLLBACK-ONLY（2）でした。代わりに、トランザクションを始めたクライアントで TXINFORM を呼んでください。そこでは TX-ROLLBACK-ONLY です。
  - `UTP034`：MHP のサービスプログラムが呼んだ SPP、またはその SPP が呼んだ SPP のサービスプログラムでの、CBLDCTRN の `BEGIN` か `U-ROLL`、TXBEGIN、TXROLLBACK。手引は MHP が呼ぶ SPP での使用を禁じ（PROG0059、PROG0112）、各呼び出しのページはどの SPP でも許しています（PCBL0139、PCBL0145、PCBL0180、PCBL0185）。その SPP がさらに呼ぶ SPP でも禁じられているかは、どのページにもありません。MHP のメインプログラムが CBLDCMCF('MAINLOOP') の前か後に呼ぶ SPP では、これらの呼び出しを実行します（PROG0112）。MHP が呼ぶサービスからこれらの呼び出しを除いてください。エラーは応答で返し、MHP で CBLDCMCF('ROLLBACK') を呼びます。プログラムを変えないなら、`--unspecified UTP034=unguaranteed` で、どの SPP とも同じように警告付きで実行します。以前のビルドは何も示さずに実行しました。
- **XATMI と TX の呼び出しの時点**、記述にないか、実行ができないもの：`xatmi-services` にないサービス。`records` にない X_COMMON のレコード（`["ALL"]` のサービスへのものと TPRETURN のもの）。500000 バイトを超えるレコード（PROG0190）。トランザクション中か TPNOTIME での `status = "TPETIME"`（PCBL0168）。`atomic-update` がないときと、`atomic-update = false` のグループのサービスプログラムでの、TXOPEN なしの TX（PROG0196）。`xatmi-services` があって `trn-expiration-time` がないときの TXINFORM（PROG0190）。`requests` にある XATMI のサービスは、まだないものとして、記述を読むときに拒否します。
- **サービスプログラムの中、またはサービスプログラムについて**、PCBL0030（SPP）か PCBL0031（MHP）が禁じているか述べていないもの。これもどのレベルでも拒否します：
  - `UTP006`：STOP RUN のような、実行単位を終わらせる文。
  - `UTP007`：CBLDCRPC の OPEN と CLOSE、CBLDCADM の COMPLETE、CBLDCRSV の MAINLOOP。
  - `UTP008`（実行の開始前）：ページの四つと異なるパラメタ。XATMI のサービスプログラムでは、あらゆるパラメタ（PCBL0176）。
  - `UTP009`：長さを超えた入力の使用、クライアントの長さを超えた応答の領域の使用、非応答型 RPC での応答やその長さの使用。
  - `UTP010`：設定する前の応答の領域の使用。応答の一部になる場合も含みます。
  - `UTP011`：開始したまま終わらせないトランザクション、またはトランザクション中の CBLDCRSV('MAINLOOP')（PCBL0129）。
- **CBLDCDAM と CBLDCTAM の呼び出しの時点**、そのページで定まらないもの、`UTP012` から `UTP023` の点。`UTP015` は一つの読み方でだけ `dam_update_block` に数えるブロックで、どの読み方でも超えないほど `dam-update-block` が大きければ生じません。受け入れられるのはハッシュ形式の順序 `UTP018` だけで、`--unspecified UTP018=unguaranteed` がキーの順序を使います。
- **CBLDCDAM と CBLDCTAM の呼び出しの時点**、記述が示していないもの：`dam`、`tam`、`atomic-update`、STAT のための `physical-name`。TAM テーブルの名前での DAM の呼び出し（PROG0158）も拒否します。
- **呼び出しの時点**、記述が `atomic-update` を示していないときの CBLDCTRN（PCBL0139）。
- **呼び出しの時点**、実行が正確にはできないもの：`EXEC SQL` のある実行での、CBLDCTRN か TX によるトランザクションの終了（そのデータベースはトランザクションのリソースマネジャになるため）。記述に `requests` がないときの CBLDCRSV('MAINLOOP')。222 バイトを超えるメッセージログの文字列（OpenTP1 は Linux で 444 バイト、それ以外の OS で 222 バイトまで、PCBL0073）。MCF では、トランザクション中の `CBLDCMCF('MAINLOOP')`、`'RTRY'` か `'NRTN'` の `ROLLBACK`、SPP のサービスプログラムのトランザクションでの `SEND` も拒否します。MHP のサービス関数での CBLDCTRN は拒否します（`UTP007`、PROG0112 of 3000-3-D51-A0）。
- **最初の変更の時点**：`EXEC SQL` のある実行での、回復対象の DAM ファイル（'U' の REWT、WRIT）または TAM テーブル（MFY、MFYS、STR、ERS、ERSR と、長いレコード用の形）の変更。そのトランザクションをどう終わらせることもできないためです。呼び出しが何かを変更するかどうかは、実行の前ではなく、そのときにわかります。それまでに実行がしたことは残ります：`EXEC SQL` がコミットした行、出力、ファイル、`recoverable = false` の DAM ファイルのブロック。このような実行でも、読み込み、取り消し、回復対象外の DAM ファイルは使えます。

コンパイルしたプログラムは `[opentp1]` の単一プロセス部分を実行します：記述に `requests`、RPC か XATMI のサービスプログラム、MCF、または `[[opentp1.dam]]`/`[[opentp1.tam]]` ファイルがないとき（CBLDCRPC の OPEN、CLOSE と記述が答えるサービスへの CALL、CBLDCADM の COMPLETE、CBLDCTRN、CBLDCLCK、CBLDCLOG の PRINT、CBLDCJNL の UJPUT、ホストのファイルも MCF のテーブルも要しない CBLDCDAM、CBLDCTAM、CBLDCMCF の呼び出し、記述が答える TPCALL、TX のすべての呼び出し）、出力、メッセージ、位置、終了状態は `cobaltite run` と同じです。この範囲外の記述はコンパイルしたプログラムの開始前に全体として拒否され、メッセージは `not supported: [opentp1] in the description of a compiled program: it has requests, a service program of RPC or XATMI, MCF, or DAM/TAM files, which compiled programs do not execute yet; nothing was executed` です。Java に翻訳したプログラムは、まだないものとして、開始前に `[opentp1]` を拒否します。方言 HITACHI のプログラムは `HITACHI-run.toml` の規則で実行しますが、`run.program-names` と `run.by-value` にまだ値がないため、これらの呼び出しは `--dialect MF` のような他の方言の規則で実行します。

インタフェース全体についてマニュアルの記述を、残りの実装のために以下にまとめます。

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
| ユーザジャーナル | 011nn | PCBL0063 |
| DAM | 016nn | PCBL0043 |
| TAM | 017nn | PCBL0134 |
| MCF | 71nnn、72nnn | PCBL0083、TCPI0073 |

サービスとプログラム：

- **RPC。**`CBLDCRPC('CALL    ')` はサービスグループ名、サービス名、入力とその長さ、応答の領域とその長さを渡します。データ名 C は形態です：0 同期応答型、2 非同期応答型、1 非応答型、4 連鎖、トランザクションにしないときは 32 を加えます（PCBL0114）。
- **サービスプログラム。**`PROCEDURE DIVISION USING` の 4 項目で入力、その長さ、応答、その長さを受け取り、応答とその長さを設定します。ステータスコードはありません：「ステータスコードはありません。OpenTP1でもステータスコードを参照しません。」（PCBL0030）。
- **サービス名。**「サービス名は，サービスプログラムのプログラムIDに対応させます」、ユーザサービス定義で指定します（PCBL0030、PCBL0011）。記述ではサービスの `program` で示します。
- **メインプログラム。**SUP は `CBLDCRPC('OPEN    ')`、`CBLDCADM('COMPLETE')`、`CBLDCRPC('CLOSE   ')` を呼びます。SPP は `OPEN`、`CBLDCRSV('MAINLOOP')`、`CLOSE` を呼びます。MHP はさらに `CBLDCMCF('OPEN    ')`、`('MAINLOOP')`、`('CLOSE   ')` を呼びます。`EXIT PROGRAM` ではなく `STOP RUN` で終わります（PCBL0029）。
- **サービスプログラムから呼べないもの。**`OPEN`、`COMPLETE`、`MAINLOOP`、`CLOSE`、`CBLDCMCF('RECEIVE ')`（PCBL0030）。
- **メッセージ。**`SEND`、`REPLY`、`SENDRECV`、`SENDSYNC`、`RECVSYNC`、`RESEND` の形式はプロトコル編にあります：「形式については，マニュアル「OpenTP1 プロトコル」の該当するプロトコル編を参照してください」（PCBL0088）。TCP/IP では TCPI0068 から TCPI0086 です。
- **XATMI と TX。**X/Open の COBOL の呼び出し：`TPCALL` などは TPSVCDEF、TPTYPE、TPSTATUS を使い（PCBL0163、PCBL0168）、TX の呼び出しは TX-RETURN-STATUS を使います。その値は TX-OK 0、TX-ROLLBACK -2 などです（PCBL0179）。
- **DML。**MCF は、OpenTP1 独自の句（`FOR … STORAGE`、`JOURNAL`、`PROGRAM`、`COMMAND`、`MAP NAME`、`SYNCHRONOUS MODE` など）を持つ通信節と、`RECEIVE`、`SEND`、`DISABLE`、`COMMIT`、`ROLLBACK [WITH STOPPING]` の文でも使えます。TP1/Server Base だけです（PCBL0149）。これが規格の通信モジュールでないというのは推論です。PCBL0149 は両者を比べていませんが、ANSI X3.23-1985 の CD 記述項（XIV-2 から XIV-4、Communication Description Entry、形式 1 から 3）にはこれらの句がなく、このモジュールには `COMMIT` も `ROLLBACK` もありません。

## 別の実行が開いているファイル（Micro Focus）

GnuCOBOL、IBM、ISO 1985 の相対ファイルと索引ファイルは、[別の実行が開いている相対ファイルと索引ファイル](../other-results.md#別の実行が開いている相対ファイルと索引ファイル)を参照してください。

Micro Focus のプログラムが、別の実行が開いているファイルを開くと、`OPEN` のファイル状態が 9/065 になるか、実行がそこで終わります。規則は [1 つの Micro Focus 相対ファイルまたは索引ファイルを使う 2 つの実行](../../dialects/compatibility/execution.md#1-つの-micro-focus-相対ファイルまたは索引ファイルを使う-2-つの実行)にあります。状態 9/065 は、文字 `9` と値 65 のバイトで、`X"3941"` です。

順ファイルで影響を受けるプログラムは次のとおりです。「共有」は、`LOCK MODE IS MANUAL` か `AUTOMATIC` のあるファイル、または句がなく、プログラムに `AUTOLOCK`、`FILESHARE`、`RM"ANSI"` のどれかがあるファイルです。`SELECT` または `OPEN` の `SHARING WITH ALL OTHER` もレコード順ファイルを共有しますが、書き込むには、ファイルに上の 2 つの `LOCK MODE` 句のどちらかも必要です。`SHARING WITH READ ONLY` では、読むだけの実行しか同時に開けません。**2 つの実行が 1 つの順ファイルを共有せずに開き、どちらかが書く場合、同時には実行できません**。何も設定していないプログラムも同じです。

| この実行 | 別の実行 | 結果 |
| --- | --- | --- |
| 共有の `EXTEND`（共通のログなど） | 共有の `EXTEND` か `INPUT` | どちらも 00 |
| 共有の `I-O`（`LINE SEQUENTIAL` 以外） | 共有の、`OUTPUT` 以外のすべてのモード | どちらも 00 で、レコードをロックする。もう一方の実行がロックしたレコードの `READ`、`REWRITE`、`DELETE` は 9/068 |
| 共有の `I-O` の相対ファイルまたは索引ファイル | 共有の `I-O` または `INPUT` | どちらも 00 で、レコードをロックする。順ファイルと同じく 9/068 |
| 共有しない `I-O`、`EXTEND`、`OUTPUT` | すべて | 後から開いたほうが 9/065 |
| 共有しない `INPUT` | `INPUT` | どちらも 00 |
| 共有しない `INPUT` | `I-O`、`EXTEND`、`OUTPUT` | 後から開いたほうが 9/065 |
| `LOCK MODE IS EXCLUSIVE`、`OPEN ... WITH LOCK`、または `MS` での `LOCKING IS EXCLUSIVE` か `NO LOCKING` | すべて | 後から開いたほうが 9/065 |

`LINE SEQUENTIAL` のファイルでは `LOCK MODE` も `RM` も何もしません。`AUTOLOCK` と `FILESHARE` だけがファイルを共有にします。レコードがロックされることはないので、`I-O` も共有できます。`"ANSI"` のない指令 `RM` は、`ORGANIZATION SEQUENTIAL` と書いたものも含め、すべての順ファイルを行順にします。`OPEN ... WITH LOCK` はこれらのファイルでも有効です。

9/068（`X"3944"`）のときは何も書かれず、次の `READ` は同じレコードを読みます。何がレコードをロックし、何が解除するかは、[1 つの実行が 2 度開くファイル](#1-つの実行が-2-度開くファイルmicro-focus)と同じです。ただし、ここでは `READ` が待つことができます。`WITH WAIT`、または `RETRYLOCK`（`RM` もこれを設定します）があると、もう一方の実行がレコードを放すまで待ってから続けます。**互いに待つ 2 つの実行は終わりません**。すべてのプログラムで同じ順にレコードを読むか、待つ設定を外して 9/068 を調べてください。これは `LOCK MODE IS MANUAL` または `AUTOMATIC`（`AUTOLOCK`、`FILESHARE`、`MS`、`RM` を含む）で共有した `I-O` のレコード順ファイル、相対ファイル、索引ファイルに当てはまります。

このようなファイルの `READ` や `REWRITE` の途中で実行が止められると（Ctrl+Z やデバッガーなど）、そのファイルを開いているほかの実行は期限なしで待ちます。止まった実行を続けるか終わらせると、ほかの実行も続きます。

レコードのロックは、データの横のファイル `<name>.cobaltite-records` にあります。相対ファイルと索引ファイルでは、`I-O` でそのファイルを開いた各実行の変更も保持します。ファイルヘッダと、`WRITE`、`REWRITE`、`DELETE` ごとに 1 つの項目からなり、読み手は各変更をまとめて見、複数の実行が同時に開いていても変更は失われません。変更があるときのヘッダは `cobrec2` で始まります。どの実行が開いている間もデータファイルには触れません。最後に書ける実行が `CLOSE` で変更をデータファイルに書き込み、この横のファイルを削除します。終了させられた実行は変更をそこに残します。末尾の途中までの項目は切り取られ、次の実行が読み込みます。別の方言のプログラムや、その変更を適用できないプログラムは `OPEN` で拒否され、メッセージに `has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them` があります。データファイルの長さとチェックサムが変更を書いたときと違う場合は、`OPEN` は拒否され、メッセージに `does not have the length and checksum` があります。ディスクがいっぱいで `CLOSE` がデータファイルに書けないときは、変更は横のファイルに残り、次の実行が書き込みます。読むだけの実行はデータファイルに書きません。その実行が最後にファイルを閉じると、変更は横のファイルに残り、次に `I-O` でファイルを開いた実行が閉じるまで、データファイルは元のままです。ディスクがいっぱいのときや、その名前を別のものが使っているときなど、これを使えない場合は次のようになります。

- `I-O` では、その実行だけがファイルを使い、警告します：`warning: no other run can have the file F (data) open until it is closed: no locks for records can be had at ...`。別の実行がファイルを開いていると、`OPEN` は拒否され、メッセージに `and no locks for records can be had at` があります。
- `INPUT` と `EXTEND`、および `LINE SEQUENTIAL` ファイルの `I-O` では、ほかの実行と一緒に続け、警告します：`warning: the file F (data) is open without the locks between runs`。このとき `READ` は、別の実行が書いている途中のレコードの一部や、古いレコードを渡すことがあります。
- メッセージに `is of a later version of Cobaltite and can have changes which are not in the file yet` がある場合（どのファイルでも、どの方言でも起こりえます）は、その版でファイルを開いてください。`<name>.cobaltite-records` を削除しないでください。中の変更が失われます。
- メッセージに `cannot be read, and it can have changes which are not in the file yet` がある場合（どのファイルでも、どの方言でも起こりえます）は、プログラムを実行するユーザーに `<name>.cobaltite-records` を読む権限がありません。これがないとプログラムは古いレコードを読むことになるため、どの `OPEN` もファイルを開きません。そのユーザーに読み書きの権限を与えるか、それを作ったユーザーでプログラムを実行してください。削除しないでください。
- 実行が単独で使う相対ファイルと索引ファイルにはレコードのロックが要らないので、その名前を別のものが使っていても、いつもどおり開きます。そのファイルは変更も削除もされません。Micro Focus のプログラムは警告を出します：`warning: ...data.cobaltite-records, beside the file F (data), ` と `is not a file of changes of Cobaltite, and stays as it is`。別の名前にすると警告は出なくなります。

別の実行が `LOCK MODE IS MANUAL` または `AUTOMATIC`（`AUTOLOCK`、`FILESHARE`、`MS`、`RM` を含む）で `I-O` として開いている相対ファイルまたは索引ファイルは、一緒に開けて、レコードがロックされます。2 つの実行がレコードを別の形で記述しているときは、後から開いた実行が終了コード 3 で終わり、メッセージは `not supported: OPEN I-O of the file F (data), which another run has open, and the two do not describe its records in the same way, in the keys, in the record length, or in whether it is relative or indexed` で始まります。[キーの記録がある](../indexed-files.md)索引ファイルでは、キーの違うほうが 39 になります。`I-O` で開いたファイルが別の実行のそばで `LOCK MODE` 句なしに `SHARING` だけを持つときは、点 `UFI033` です。既定では拒否され、`unguaranteed` ではレコードを何もロックしません。実行が残した横のファイルがレコードを別の形で記述していたときは拒否され、メッセージに `describes the records in another way, and the two do not describe its records in the same way, in the keys, in the record length, or in whether it is relative or indexed` があります。別の実行が `I-O` で開いている順ファイルを `SORT` が `USING` で読むときは、今も終了コード 3 で終わり、メッセージは `not supported: OPEN I-O of the file F (data), which another run has open: with AUTOLOCK, FILESHARE, MS, RM, LOCK MODE or SHARING both may have it open` です。

設定のしかた：

- **複数の実行がレコードを追加する共通のログ**。ファイルを共有し、`EXTEND` で開きます。最初の例のように `SELECT` に `LOCK MODE IS AUTOMATIC` を書くか、`LINE SEQUENTIAL` のファイルではプログラムを `AUTOLOCK` でコンパイルします。そのファイルを開くすべてのプログラムで、同じようにしてください。各レコードは途切れずに書かれます。複数の実行のレコードは混ざり、順序は決まっていません。
- **書いている間、実行が独占する必要のあるファイル**。それぞれの実行で `WITH LOCK` を付けて開き、2 つ目の例のように、状態が 9/065 の間はやり直します。レコード順でも行順でも、`RM` でも `RM"ANSI"` でも、どちらもない場合でも安全です。ただし `SHARING` 句は `WITH LOCK` より優先するので、書かないでください。100 回のやり直しはすぐに終わります。別の実行がファイルをもっと長く使う場合は、回数ではなく時間でループを終えてください。
- **別の実行がレコードを追加している間に読むプログラム**。共通のログと同じように両方のプログラムでファイルを共有し、`INPUT` と `EXTEND` で開きます。ファイルの終わりに達した後、新しいレコードを読むには、閉じてからもう一度開きます。
- **書く側の終わりを待てる、読むプログラム**。`WITH LOCK` を付けて開き、同じ方法でやり直します。
- **複数の実行が `REWRITE` で変更するレコード順ファイル、相対ファイル、索引ファイル**。すべてのプログラムで `SELECT` に `LOCK MODE IS AUTOMATIC` を書き、`I-O` で開き、3 つ目の例のように、`REWRITE` の前に各レコードを `WITH WAIT` で読みます。`READ` がレコードをロックし、`REWRITE` が解除します。`LOCK MODE IS MANUAL` では、`WITH LOCK` も `WITH WAIT` もない `READ` は何もロックしません。そのため `REWRITE` の前に別の実行がレコードを変更でき、その変更は失われます。複数の実行が `I-O` で開いている相対ファイルと索引ファイルは、最後の実行が `CLOSE` で書き込みます。

`OPTIONAL` があると、最初の実行がファイルを作ります（状態 05）。`RM` や `RM"ANSI"` では、これがないと `OPEN EXTEND` は拒否されます。レベル 19（`MF:LEVEL-19`）より前では、`RM` か `RM"ANSI"` と `FILE STATUS` があるプログラムは、実行の前に拒否されます。

```cobol
       SELECT OPTIONAL LOG-FILE ASSIGN TO "app.log"
           ORGANIZATION SEQUENTIAL
           LOCK MODE IS AUTOMATIC
           FILE STATUS IS LOG-STATUS.
      *> ...
       01 LOG-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           OPEN EXTEND LOG-FILE
           WRITE LOG-RECORD
           IF LOG-STATUS NOT = "00"
               DISPLAY "app.log was not written"
           END-IF
```

```cobol
       SELECT OPTIONAL LOG-FILE ASSIGN TO "app.log"
           ORGANIZATION SEQUENTIAL
           FILE STATUS IS LOG-STATUS.
      *> ...
       01 LOG-STATUS PIC X(2).
       01 TRIES PIC 9(3).
      *> PROCEDURE DIVISION では：
           PERFORM WITH TEST AFTER VARYING TRIES FROM 1 BY 1
               UNTIL LOG-STATUS NOT = X"3941" OR TRIES = 100
               OPEN EXTEND LOG-FILE WITH LOCK
           END-PERFORM
           IF LOG-STATUS = X"3941"
               DISPLAY "app.log is in use"
```

```cobol
       SELECT COUNTER-FILE ASSIGN TO "counter.dat"
           ORGANIZATION SEQUENTIAL
           LOCK MODE IS AUTOMATIC
           FILE STATUS IS COUNTER-STATUS.
      *> ...
       01 COUNTER-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           OPEN I-O COUNTER-FILE
           READ COUNTER-FILE WITH WAIT
           IF COUNTER-STATUS = "00"
               ADD 1 TO COUNTER
               REWRITE COUNTER-RECORD
           END-IF
           CLOSE COUNTER-FILE
```

## 1 つの実行が 2 度開くファイル（Micro Focus）

1 つの実行は、1 つのファイルを 2 つの `SELECT` で開けます。1 つのプログラムの中でも、2 つのプログラムでもかまいません。2 つ目の `OPEN` が成功するかどうかは、ロックの句と指令で決まります。成功した場合、一方がロックしたレコードに対して、もう一方のファイル状態は 9/068 になります。文字 `9` と値 68 のバイトで、`X"3944"` です。規則は [Micro Focus のレコードのロック](../../dialects/compatibility/execution.md#micro-focus-のレコードのロック)にあります。

プログラムの動きは、そのファイルに何を設定したかで決まります。どちらのファイルも相手を許す必要があるので、両方に設定してください。`OUTPUT` と、相対ファイルまたは索引ファイルの `EXTEND` は常にファイルを独占します。`EXTEND` で開いた順ファイルは何もロックしません。`LINE SEQUENTIAL` のファイルも同じで、これには `AUTOLOCK` と `FILESHARE` だけが有効です：

| 設定 | 2 つ目の `OPEN` | ロックされるレコード |
| --- | --- | --- |
| 何もなし | 9/065。両方が `INPUT` の場合を除く | なし |
| `LOCK MODE IS EXCLUSIVE`、または `MS` での [`LOCKING IS EXCLUSIVE` か `NO LOCKING`](../directive-results.md#ms-での-locking-is-exclusive) | 9/065。`INPUT` でも同じ | なし |
| `AUTOLOCK` または `FILESHARE` | 00 | `I-O` で開いたファイルが最後に読んだもの。そのファイルに対する次の文まで |
| `LOCK MODE IS AUTOMATIC` | 00 | 同じ。`LOCK ON MULTIPLE RECORDS` があれば読んだものすべて。`UNLOCK`、`COMMIT`、`ROLLBACK`、`CLOSE` まで |
| `LOCK MODE IS MANUAL` | 00 | `WITH LOCK` か `WITH KEPT LOCK` で読んだものだけ |
| `WRITELOCK`（`FILESHARE` も設定する） | ない場合と同じ | 書いたものも。ただし `LOCK ON MULTIPLE RECORDS` がある場合だけ |
| `RETRYLOCK`（`RM` も設定する） | ない場合と同じ | 同じ。それより後ろの `READ` はロックされたレコードを待ち、そこで実行が終わる（下を参照） |

ロックされたレコードに対して、もう一方のファイルの `READ`、`REWRITE`、`DELETE` は 9/068 になり、何も書きません。`FILE STATUS` のないプログラムは `failed with the status 9/068` で終わります。**`AT END` だけを調べる `READ NEXT` のループは終わりません**。9/068 はファイルの終わりではなく、次の `READ NEXT` はまた同じレコードに来るからです。

設定のしかた：

- **読むだけのファイル**。`INPUT` で開き、`WITH IGNORE LOCK` で読みます。ロックされたレコードも読めます。索引ファイルと、順に読む相対ファイルで使えます。文を変えたくない場合は、プログラムを `NODETECTLOCK` でコンパイルします。何もロックしない `READ` は、ロックされたレコードも読むようになります。
- **レコードを変更するファイル**。`LOCK MODE IS MANUAL` を設定し、`WITH LOCK` で読み、下の例のように `X"3944"` を調べます。1 つの実行の中でやり直しても効果はありません。ロックは、もう一方のファイルが次の文を実行するまで残るからです。`REWRITE` はレコードのロックを解除します。
- **ファイルを独占する**。`LOCK MODE IS EXCLUSIVE` を設定するか、句と指令を外します（`NOAUTOLOCK`、`NOFILESHARE`）。2 つ目の `OPEN` は 9/065 になり、`READ` が 9/068 になることはありません。
- **`RETRYLOCK` か `RM` を使う場合**。その後に `NORETRYLOCK` を付けます。`FILE STATUS` と、そのファイルを指定した `USE` があるプログラムでは、次の 2 つの場合は `READ` が待たないので不要です。3.0（レベル 19）以降の `RM` と、2.3 までの `RETRYLOCK` です。レベル 18 までは `RM` での `FILE STATUS` を拒否します。どの `READ` も、その前にある最後の指令に従います：[一部の `READ` だけの `RETRYLOCK`](../directives.md#プログラムの途中の指令)。

```cobol
       SELECT CUSTOMERS ASSIGN TO "customers.dat"
           ORGANIZATION INDEXED ACCESS DYNAMIC
           RECORD KEY CUSTOMER-ID
           LOCK MODE IS MANUAL
           FILE STATUS IS CUSTOMER-STATUS.
      *> ...
       01 CUSTOMER-STATUS PIC X(2).
      *> PROCEDURE DIVISION では：
           READ CUSTOMERS WITH LOCK
           EVALUATE CUSTOMER-STATUS
               WHEN "00"
                   MOVE "paid" TO CUSTOMER-STATE
                   REWRITE CUSTOMER-RECORD
               WHEN X"3944"
                   DISPLAY "the customer is in use"
           END-EVALUATE
```

実行が終了コード 3 と次のどれかのメッセージで終わったとき：

| メッセージ | すること |
| --- | --- |
| `so it would wait for ever` | `READ` に `WITH WAIT` があります。外して 9/068 を調べてください |
| `with NORETRYLOCK its status is 9/068` | `NORETRYLOCK` を設定してください |
| `as it is not known whether another file of the run unit still has it locked` | もう一方のファイルの `UNLOCK` の後、失敗した文の後、`LOCK MODE IS AUTOMATIC` のファイルでの `WITH IGNORE LOCK` の後に、ロックが残っているかを述べたマニュアルはありません。`COMMIT` か `CLOSE` でロックを解除してください。または `--unspecified UFI036=unguaranteed` のように、メッセージにあるコードを付けます。その場合、レコードはロックされていないものとします |
| `as it is not known whether another run still has it locked` | 2 つの実行の間の同じ場合です。相手の実行で、同じパスの別のファイルの `UNLOCK` の後や、失敗した文の後に、ロックが残っているかを述べたマニュアルはありません。相手の実行で `COMMIT` か `CLOSE` によりロックを解除してください。または、拒否された実行に、メッセージにあるコードを `--unspecified UFI035=unguaranteed` のように付けます。その場合、レコードはロックされていないものとします |
| `UFI033` | ファイルに `SHARING` があり、`LOCK MODE` がありません。`LOCK MODE IS MANUAL` か `AUTOMATIC` を加えてください |
| `no page tells whether its RELATIVE KEY has the number of that record` | `READ NEXT` が 9/068 になった後、相対ファイルの `RELATIVE KEY` がロックされたレコードの番号になるかを述べたマニュアルはなく、その文がこの項目を使っています。`READ` からこの文の前までの文は、書き込みも含めて実行済みです。先に番号を入れるか、ロックが外れるまで読んでください。または `--unspecified UFI037=unguaranteed` を付けてください。項目は元のままです |
| `as its RELATIVE KEY has another number` | 同じことを `READ` で拒否したものです。この項目の後の使用を追跡できず、ほかのプログラム、ポインタ、画面の文が使う可能性があります。その後でプログラムがこの項目を使わないなら、`--unspecified UFI037=unguaranteed` を付けてください。項目は元のままです。または、順に読むだけのファイルから `RELATIVE KEY` を外してください |
| `with locks for each record, which are not done here` | この場合のレコードのロックはありません。編成の違う 2 つのファイル、Server Express 5.0 かレベル 13 より前の版、`USING` のある `SORT`、1 つのファイルの 2 つのハード リンク、最初のファイルが開いている間に別のプログラムが変更した索引ファイルです。2 つ目の `OPEN` の前に最初のファイルを閉じてください |
| `the two do not describe its records in the same way` | 2 つの順ファイルです。`ORGANIZATION`、`RECORDING MODE`、レコードの長さを同じにしてください |
| `they are gone, as something else removed the file` | プログラムが相対ファイルまたは索引ファイルを開いている間に `<name>.cobaltite-records` が削除されました。データファイルにまだ入っていない変更はその中にあります。プログラムの実行中は `<name>.cobaltite-…` のファイルを削除も移動もしないでください。変更が足りない場合はデータファイルを復元します |
| `which had them, and the file was opened or changed without them since` | `CLOSE` 時の警告で、状態は 30 です。このプログラムとほかのプログラムが相対ファイルまたは索引ファイルを開いている間に `<name>.cobaltite-records` が削除され、これらのプログラムの変更はその中にありました。その後、別のプログラムがそれらの変更なしでデータファイルを使いました。変更はデータファイルに入っていません。プログラムをもう一度実行してください。プログラムの実行中は `<name>.cobaltite-…` のファイルを削除も移動もしないでください |
| `the system does not tell whether these are two names, hard links, of one file` | Windows で、一部のネットワーク ドライブのようにファイルのインデックスがないドライブの場合です。2 つのファイルが同時に開いていて、一方を変更できます。一方のファイルをローカル ドライブにコピーし、そのコピーでプログラムを実行してください |

**`READ NEXT` の後で `RELATIVE KEY` を使うループ**は、ロックされたレコードに来ると止まります。それまでの書き込みは済んでいます。2 番目の注文がロックされている場合、次のループは 1 番目と 2 番目の注文の行を報告書に書き、`0001` を表示しています。そして 2 回目の `DISPLAY ORDER-NUMBER` で、終了コード 3 で止まります：

```cobol
       SELECT ORDERS ASSIGN TO "orders.dat"
           ORGANIZATION RELATIVE ACCESS DYNAMIC
           RELATIVE KEY ORDER-NUMBER
           LOCK MODE IS MANUAL
           FILE STATUS IS ORDER-STATUS.
      *> ...
       01 ORDER-NUMBER PIC 9(4).
       01 ORDER-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           PERFORM UNTIL ORDER-STATUS = "10"
               READ ORDERS NEXT WITH LOCK
               IF ORDER-STATUS NOT = "10"
                   WRITE REPORT-LINE FROM ORDER-RECORD
                   DISPLAY ORDER-NUMBER
               END-IF
           END-PERFORM
```

番号を使う前に状態を調べてください。次のループは 1 番目の注文を書き、`0001` と `the order is in use` を表示して、正常に終了します：

```cobol
           PERFORM UNTIL ORDER-STATUS = "10"
               READ ORDERS NEXT WITH LOCK
               EVALUATE ORDER-STATUS
                   WHEN "00"
                       WRITE REPORT-LINE FROM ORDER-RECORD
                       DISPLAY ORDER-NUMBER
                   WHEN X"3944"
                       DISPLAY "the order is in use"
                       MOVE "10" TO ORDER-STATUS
               END-EVALUATE
           END-PERFORM
```

## ディスクがいっぱいのとき（Micro Focus）

ディスクがいっぱいのとき、Micro Focus のプログラムはファイル状態 9/007 を受け取ります。文字 `9` と値 7 の 1 バイト、つまり `X"3907"` です。34 ではないので、`"34"` を調べるプログラムでは見つかりません。`AT END` と `INVALID KEY` もこれを受け取りません。`FILE STATUS` のないプログラムは[終了コード 255](../status.md#a-run-time-error-ends-with-255)（Windows では 32）で終わり、`failed with the status 9/007` と表示されます。規則は[ディスクがいっぱいのときの状態](../../dialects/compatibility/execution.md#the-status-of-a-full-disk)にあります。

ファイルは後でディスクに書かれるため、`WRITE` の状態が 00 で、`CLOSE` で初めて 9/007 になることがあります。プログラムが書くどのファイルについても、`CLOSE` の後にも状態を確認してください。

文そのものが状態を受け取るようにするには：

- **1 つのファイルについて。** 下の例のように、その `SELECT` の前に `$SET WRITETHROUGH`、後に `$SET NOWRITETHROUGH` を書きます。
- **プログラムのすべてのファイルについて。** 指令 `WRITETHROUGH` を付けてコンパイルします。
- **実行のすべてのファイルについて。** `extfh.cfg` の `[XFH-DEFAULT]` の下に `WRITETHRU=ON` を設定します。`ON` と `OFF` は大文字で書いてください。`on` を含むほかの値では、実行は始まる前に終了コード 3 で止まり、`not supported: the line "WRITETHRU=on" of the file handler configuration file extfh.cfg, as WRITETHRU is ON or OFF (HRFLRHEXFH26)` と表示されます。これは `SEARCHONCREATE` と同じく Cobaltite の規則です。マニュアルはこの 2 つの値だけを示し、ほかの値の働きを述べていません。

**`extfh.cfg` の置き場所。** 環境変数 `EXTFH` で指定するか、カレント フォルダーか `COBDIR` の下の `etc` に置きます。`COBDIR` に複数のフォルダーがあり、そのどれかに `etc/extfh.cfg` があるときは、`EXTFH` でファイルを指定してください。指定がなければ、実行は始まる前に終了コード 3 で止まり、たとえば `not supported: COBDIR has several paths, /opt/cobol:/opt/app, and there is /opt/app/etc/extfh.cfg, but no page tells whether the file handler configuration file is looked for in each of them` と表示されます。どのフォルダーにもこのファイルがない `COBDIR` では、何も止まりません。`etc/cobconfig`（Windows では `cobopt.cfg`）も同じで、`COBCONFIG` で指定します。Java のプログラムはこのファイルを読みません。

そうすると、各 `WRITE`、`REWRITE`、`DELETE` はディスクを待ちます。相対ファイルと索引ファイルでは、そのたびにファイル全体を書きます。大きなファイルをレコードごとに作るプログラムでは使わず、`CLOSE` の後に状態を確認してください。

```cobol
      $SET WRITETHROUGH
           SELECT INVOICES ASSIGN TO "invoices.dat"
               FILE STATUS IS INVOICE-STATUS.
      $SET NOWRITETHROUGH
      *> ...
       01 INVOICE-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           WRITE INVOICE
           IF INVOICE-STATUS = X"3907"
               DISPLAY "no room for the invoice"
           END-IF
```

<a id="a-pipe-left-open-whose-command-fails"></a>
## 開いたままでコマンドが失敗したパイプ（Micro Focus）

名前がコマンドを起動するファイル（`">cat >report.txt; exit 3"` など）は、プログラムの終了や `CANCEL` のときにまだ開いていることがあります。実行の終わりと `CANCEL` はそれを `CLOSE` と同じように閉じ、コマンドの終了コードを確認します。

影響を受けるのは、このようなファイルを `CLOSE` せずに終了するか `CANCEL` され、コマンドが 0 以外の終了コードで終わる Micro Focus のプログラムです。実行はプログラムの終了コードではなく終了コード 3 で終わり、メッセージは `not supported: closing the file REPORT-FILE, whose command cat >report.txt; exit 3, which has done its work and does it again when the program is run again, ended with the exit code 3` です。コマンドはすでにすべてのレコードを受け取っています。次の例はこのように終わります：

```cobol
           OPEN OUTPUT REPORT-FILE
           WRITE REPORT-LINE FROM 'TOTAL'
           STOP RUN.
```

対処：

- コマンドが失敗すべきでないなら、コマンドを直してください。
- 終了コードが問題にならないなら、`--unspecified UFI020=unguaranteed` を付けてください。実行の終了コードはプログラムのものになり、コマンドについての警告が出ます。

[Micro Focus のパイプ](../../dialects/compatibility/execution.md#micro-focus-のパイプ) を参照。

<a id="converted-file-statuses"></a>
## ファイル状態の変換（Micro Focus）

Micro Focus では、`hoststat` などのモジュールにファイル状態を渡し、メインフレームの状態に変えることができます。Cobaltite はそのようなモジュールを呼び出しません。モジュールを指定した実行は終了コード 3 で止まります。実行を始めるときに指定されていれば、最初の文の前に止まります。プログラム自身が変数を設定するときは、その文で止まります。別に変換した Java のプログラムでは、それが呼び出されたときに実行が止まります。規則は[指令 COBFSTATCONV](../../dialects/compatibility/option-effects.md#cobfstatconv)にあります。

**`extfh.cfg` の行。** このファイルを読むすべての実行が止まります。Java に変換したプログラムも、指令のないプログラムも同じです：

```ini
[XFH-DEFAULT]
CONVERTSTATUS=hoststat
```

メッセージは `not supported: the line "CONVERTSTATUS=hoststat" of the file handler configuration file extfh.cfg, as what CONVERTSTATUS does is not done here (HRFLRHEXFH0V)` です。この行を削除するか、`EXTFH` で別のファイルを指定してください。

**環境変数 `COBFSTATCONV`。** 指令 `COBFSTATCONV` を付けてコンパイルしたプログラムを含む実行が止まります。メッセージはたとえば `not supported: the environment variable COBFSTATCONV is hoststat, and PAYROLL was compiled with the directive COBFSTATCONV: the module which the variable names converts the file statuses (HRCDRHCDIR1W, BKFHFHFSTAS007), and it is not called here; unset the variable, or compile with NOCOBFSTATCONV` です。続けるには 2 つの方法があります：

- 変数の設定をやめるか、空にします。
- 指令なしでプログラムをコンパイルします。指令が `cobol.dir` などソースの外から来るときは、ソースの最初の行に次のように書きます：

```cobol
      $SET NOCOBFSTATCONV
```

入力の記述の `environment` にこの変数があるときも同じです。次のように `false` と書けば、記述はモジュールを指定しません。ただし、コンピューターの変数は取り消されません。その変数に内容がある間は実行がやはり止まるので、そちらの設定もやめてください。

```toml
format = 1
other-files = "environment"
environment = { COBFSTATCONV = false }
```

その後、プログラムは Micro Focus の状態を受け取ります。たとえば使用中のファイルでは 9/065 です。メインフレームの状態を調べているプログラムでは、その箇所を変えてください。

## ファイルを逆に読む（Micro Focus）

`READ ... PREVIOUS` は相対ファイルと索引ファイルを末尾から先頭の方向へ読みます。ファイルの先頭では `AT END` を実行します。その後に `READ NEXT` で先頭から末尾の方向へ読むプログラムは、終了コード 3 と `not supported: READ NEXT of the file CUSTOMERS after READ PREVIOUS found no record before the first one` で終わります。どのレコードを読むかを述べたマニュアルがないためです。続けるには 2 つの方法があります：

- プログラムを変える：次のように、`READ NEXT` の前に `START` でファイルの位置を決めます。
- プログラムを変えない：`--unspecified UFI038=unguaranteed` を付けます。`READ NEXT` は最初のレコードを読みます。

```cobol
           READ CUSTOMERS PREVIOUS
               AT END
                   MOVE LOW-VALUES TO CUSTOMER-ID
                   START CUSTOMERS KEY >= CUSTOMER-ID
           END-READ
           READ CUSTOMERS NEXT
```

`READ NEXT` がファイルの終わりに達した後、`READ PREVIOUS` の状態は 46 です。先に `KEY <=` の `START` を使ってください。[Micro Focus の READ PREVIOUS](../../dialects/compatibility/execution.md#micro-focus-の-read-previous) を参照。

<a id="record-areas-of-files-while-open-micro-focus"></a>
## ファイルを開いている間のレコード領域（Micro Focus）

`HOSTFD` では、ファイルのレコード領域はファイルを開いている間だけ存在します（HRCDRHCDIR8S）。EXTERNAL ファイル、SORT ファイル、`SAME RECORD AREA` のファイルには影響しません。`OPEN` の前または `CLOSE` の後にレコード領域を使うと終了コード 3 で実行を終え、メッセージは `not supported: FR is used, but the file F is not open (HOSTFD, HRCDRHCDIR8S)` です。`OPEN` 以来何も書き込んでいないバイトを使うと `not supported: FB is used, but nothing has filled it since the file F was opened (HOSTFD, HRCDRHCDIR8S)` で終わります。COBRT203 や COBRT114 が必ず起きることを述べたページはなく、`OPEN` の後に領域に何があるかも述べられていません。`READ` が読んだレコードが領域より短いとき、その後ろを使うと `not supported: FB is used, but READ left it undefined, as the record of F was shorter (HOSTFD, HRLHLHPDFB02)` で終わります。`READ` の説明が未定義としているためです。`READ INTO` は読んだレコードだけを移します。続ける方法は 2 つあります。

- 指令を付けずにコンパイルする：ソースの最初の行に `$SET NOHOSTFD` を書きます。
- プログラムを変えない：`--unspecified UFI039=unguaranteed --unspecified UFI040=unguaranteed --unspecified UFI041=unguaranteed` を付けます。これらの点は警告付きで受け入れられ、レコード領域は `HOSTFD` がないときと同じように使われます。

```cobol
           MOVE 'XYZ' TO FR
           OPEN OUTPUT F
           DISPLAY '[' FB ']'
           CLOSE F
```

既定では `HOSTFD` はなく、`READ` が読んだレコードが領域より短いとき、その後ろは空白になり、メッセージも出ません。`READ` の説明はこの場合もこれらのバイトを未定義としているので（Enterprise Developer 2.1 の HRLHLHPDFB02）、プログラムはこの空白に頼らないでください。

規則は [HOSTFD 指令](../../dialects/compatibility/option-effects.md#hostfd) にあります。

## 同じ実行の別のファイルが削除したレコード

これはすべての方言の相対ファイルと、Micro Focus、IBM、ISO 1985 の索引ファイルに当てはまります。1 つの実行のそのような 2 つのファイルが同じパスを `I-O` で開いている場合、`READ` の後にもう一方のファイルが削除したレコードに対する順アクセスの `REWRITE` または `DELETE` は、終了コード 3 で実行を終わらせます。メッセージは `not supported: REWRITE of the record of the file F which was read last, as another file deleted it meanwhile` です。この場合の状態を述べたマニュアルはありません。続けるには `--unspecified UFI028=unguaranteed`（23、変更なし）を、GnuCOBOL では `--unspecified UFI030=measured`（00、変更なし）を付けます。

<a id="a-point-accepted-for-some-files-only"></a>
## 一部のファイルだけで受け入れる点

`[[override]]` は、自分のファイルにある文についてだけ点を受け入れます。`batch/` のプログラムが `lib/` のプログラムを呼び出すとき、`lib/` の文が出会う点には `lib/` のレベルが必要です。どのプログラムが実行を始めたか、ファイルを開いたかは関係ありません。

対象は、`cobaltite.toml` でソースファイルごとにレベルが違う、複数のプログラムの実行です。

- 最初のプログラムのファイルだけで点を受け入れる場合：もう一方のファイルの文で、終了コード 3 で実行が止まります。
- その文のファイルだけで点を受け入れる場合：警告を出して実行を続けます。
- 対象の点は、呼び出しの点（`UCA001`、`UCA002`、`UCA018`、`UCA040`）、2 進項目の PICTURE を超える桁を文字へ `MOVE` するか文字と比較する点（`UAR013`）、OpenTP1 の `CBLDCTAM` の `CALL` でのハッシュ形式のテーブルの順序（`UTP018`）、複数のプログラムが `EXTERNAL` ファイルを共用するときのファイルの点です。`[unspecified]` や `--unspecified` のレベルはすべてのファイルに効くので、変更は要りません。

この例では、`batch/MAIN.cbl` が `EXTERNAL` ファイル `CUSTOMERS` を開き、次の文を持つ `lib/EDGES.cbl` を呼び出します。

```cobol
           READ CUSTOMERS PREVIOUS
               AT END
                   DISPLAY 'NONE BEFORE'
           END-READ
           READ CUSTOMERS NEXT
```

`batch/` のレベルだけでは実行が止まり、メッセージは `lib/EDGES.cbl:18:12: not supported: READ NEXT of the file CUSTOMERS after READ PREVIOUS found no record before the first one` で、その後の括弧に点 `UFI038` があります。

```toml
[[override]]
files = "batch/**"
unspecified = { rules = { UFI038 = "unguaranteed" } }
```

続けるには、メッセージが示すファイルのレベルを加えます。

```toml
[[override]]
files = "lib/**"
unspecified = { rules = { UFI038 = "unguaranteed" } }
```

このとき `READ NEXT` は最初のレコードを読み、警告を出します。すべてのファイルに対しては `--unspecified UFI038=unguaranteed` を使います。規則は[設定](../../unspecified-behaviour.md#設定)にあります。

## 呼び出し

与えられたソースの中にあるプログラムは実行されます。それ以外のプログラムに対する各エントリは、そのプログラムの 1 回の呼び出しに対応し、ファイル中の順に使われます。`repeat = true` の場合は、それ以降のすべての呼び出しに対応します。

`sets` には、呼び出す側のプログラムのデータ項目、またはそれを囲むプログラムの `GLOBAL` なデータ項目を書きます。それらは `BY REFERENCE` で渡すものの中になければなりません。`sets` にないものは値を保ちます。`return-code` は `RETURN-CODE` に入ります。書かれていなければ、`RETURN-CODE` を設定しないプログラムと同じく 0 です。`CALL` がデータ項目付きの `RETURNING` を持つ場合、`returning` にその値を書き、`return-code` は書きません。そのとき `RETURN-CODE` は設定されないからです。`missing = true` の場合、`ON EXCEPTION` の場合と同じく、そのプログラムは呼び出せません。

`[[calls]]` の名前は、プログラムの規則の大文字と小文字の区別に従います（[CALL がどのプログラムを見つけるか](../program-names.md)）：UNIX でレベル 16 以降と `MF` だけのときは `CASE` が既定なので、大文字と小文字の違う名前にはもう応答しません。`NOCASE` か同じ大文字と小文字で書くと回復します。

番号で呼ぶコンパイラのライブラリのルーチンには、ソースと同じ形で番号を書きます。数字は大文字です：`program = 'X"91"'`。答えが必要な場合は[コンパイラのライブラリのルーチン](../library-routines.md)にあります。

## メッセージ

[通信モジュール](../../execution/communication.md)を使うプログラムのために、プログラムの開始前から存在するメッセージを書きます：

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

- [SQL](sql.md)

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

## ASSIGN

Micro Focus の `ASSIGN` 句には、1 つのファイル名のほかにも書けるものがあります。

### 複数の名前

名前が複数あるときは、最初の名前だけが有効です（HRLHLHPDF209）。ほかの名前のファイルは開かれず、作られもしません。宣言も不要です。設定は要りません。別の名前を使わせたいときは、それを最初に書きます。

```cobol
           SELECT CUST ASSIGN TO "cust.dat" "backup.dat".
```

ファイルは `cust.dat` です。

### 修飾された名前と ASSIGN"EXTERNAL"

`FNAME OF PATHS` のような名前は、ファイル名の入ったデータ項目です。指令 `ASSIGN"EXTERNAL"` があると、句の中の名前はオペレーティングシステムに渡す名前になります。そこで修飾語が何をするかは、どのマニュアルにもありません。

- 影響を受けるプログラム：`ASSIGN"EXTERNAL"`（`$SET`、`cobaltite.toml`、`cobol.dir` のどれか）を使い、`ASSIGN` の名前に `OF` か `IN` が付いているもの。
- 何も実行しないうちに出るメッセージ：

  ```
  not supported: a file assigned to FNAME OF PATHS with ASSIGN"EXTERNAL", which makes the name one for the operating system … (UFI026 unspecified.files.assign-qualified-external, unknown: … no level accepts it)
  ```

- 対処：受け入れる設定はないので、どちらの意味かをプログラムに書きます。
- 名前がデータ項目の場合：プログラムの前に `ASSIGN"DYNAMIC"`（既定値）を書くか、`ASSIGN TO DYNAMIC FNAME OF PATHS` のように句に `DYNAMIC` を書きます。どちらも `cobaltite.toml` と `cobol.dir` の指令より優先されます。ファイルは項目の値の名前になり、ここでは `list.prt` です。

  ```cobol
        $SET ASSIGN"DYNAMIC"
         IDENTIFICATION DIVISION.
        * …
             SELECT LISTING ASSIGN TO PRINTER FNAME OF PATHS.
        * …
         WORKING-STORAGE SECTION.
         01  PATHS.
             05  FNAME           PIC X(20) VALUE "list.prt".
  ```

- 名前がオペレーティングシステムに渡すものの場合：修飾語のない 1 語を書きます。`ASSIGN"EXTERNAL"` があれば、ファイルは `PRTLIST` です。

  ```cobol
             SELECT LISTING ASSIGN TO PRINTER PRTLIST.
  ```

- 実行方法は次のとおりです。`MF:SX-4.0-SP2` のように記憶域の規則が分かっていない版では、`run` に `--rules MF` も要ります。`cobaltite.toml` なら `[source]` の下に `rules = ["MF"]` と書きます。

  ```
  cobaltite run --dialect MF PROG.cbl
  ```

<a id="a-device-before-the-name"></a>
### 名前の前の装置

名前の前の `DISK`、`DISK FILE`、`KEYBOARD`、`DISPLAY` は無視します（HRLHLHPDF209）。ファイルはその名前のファイルで、キーボードや画面ではありません。編成はほかの句で決まります。設定は要りません。

```cobol
           SELECT CUST ASSIGN TO DISK "cust.dat".
```

古い版では、`KEYBOARD` と `DISPLAY` についてマニュアルが食い違っています。一方ではファイルが行順になり、他方では語を無視します。

- 影響を受けるプログラム：Object COBOL 4.1 か Server Express 2.0 から 5.1（`MF:OC-4.1`、`MF:SX-2.0` から `MF:SX-5.0`、`MF:LEVEL-10`、`MF:LEVEL-11`）用で、名前の付いた `KEYBOARD` か `DISPLAY` を使うもの。Visual COBOL と Enterprise Developer は影響を受けません。
- 何も実行しないうちに出るメッセージ：

  ```
  not supported: ASSIGN TO KEYBOARD or DISPLAY with the name of a file for CUST, which the language reference of this version ignores … and its chapter on devices makes line sequential … (UFI029 unspecified.files.assign-console-with-name, unknown: …)
  ```

- `run` には規則ファイルも要ります。ここでは `unix.toml` です。これらの版の記憶域の規則は分かっていないので、方言の規則を使います。プラットフォームも書きます。プログラムが書く行は、UNIX では x"0A"、Windows では x"0D0A" で終わるためです（BKFHFHORGSS005）。Windows では `platform = "windows"` と書きます。プラットフォームはまた、レベル 16 以降と `MF` だけのときにプログラム名の既定を `CASE` にします（[プログラム名](../program-names.md#the-default-on-unix)）。

  ```toml
  format = 1
  name = "unix"
  extends = ["MF"]
  platform = "unix"
  ```

- ファイルが改行で終わる行からなる場合の書き方：

  ```cobol
             SELECT CUST ASSIGN TO KEYBOARD "cust.dat"
                 ORGANIZATION LINE SEQUENTIAL.
  ```

  実行します。

  ```
  cobaltite run --dialect MF:SX-4.0-SP2 --rules unix.toml PROG.cbl
  ```

- ファイルが改行のない固定長レコードからなる場合：`ASSIGN TO "cust.dat"` のように、語を書かないでおきます。
- ソースを変えたくなく、ファイルが行からなる場合の設定。どのマニュアルも保証しないので、警告が出ます。`cobaltite.toml` では：

  ```toml
  [source]
  dialect = "MF:SX-4.0-SP2"
  rules = ["unix.toml"]

  [unspecified]
  rules = { UFI029 = "unguaranteed" }
  ```

  プロジェクトを実行します。

  ```
  cobaltite run --project . PROG.cbl
  ```

  コマンドラインでは：

  ```
  cobaltite run --dialect MF:SX-4.0-SP2 --rules unix.toml --unspecified UFI029=unguaranteed PROG.cbl
  ```

### プログラムが宣言していない語

`SELECT CUST ASSIGN TO OUT-FILE` の語 `OUT-FILE` は、ファイルの名前ではありません。宣言していなくてもデータ項目で、プログラムが `OPEN` の前にファイルの名前を転記します（HRLHLHPDF209、BKFHFHNAMES005）。転記しないプログラムではファイルの名前が決まらず、そのときの動作は版によってマニュアルの記述が食い違います。

- 影響を受けるプログラム：`ASSIGN TO` の後に引用符のない語があり、その語を宣言せず、ほかのどこにも書いていないもの。`ASSIGN"EXTERNAL"` を使うプログラムと、語の前に `EXTERNAL` があるプログラムは影響を受けません。語がその `SELECT` 自身の名前である場合も同じで、`SELECT CUST ASSIGN TO CUST` は `CUST` を開きます（HRCDRHCDIR1E）。
- 2.3 Update 1、2.3 Update 2、6.0 は、語の名前のファイルを開きます。プログラムがこのどれか用なら、版を指定するだけで、プログラムの変更は要りません。このとき `check` と `lint` は、ほかの版では動作が違うため、警告 `PRT004` を出します。

  ```
  cobaltite run --dialect MF:VC-2.3-U2 PROG.cbl
  ```

  または `cobaltite.toml` で：

  ```toml
  [source]
  dialect = "MF:VC-2.3-U2"
  ```

  ```
  cobaltite run --project . PROG.cbl
  ```

  6.0 では記憶域規則がわかっていないため、`run` はその指定も求めます。方言の規則を使うには `--rules MF`、または `[source]` の下に `rules = ["MF"]` と書きます。

  ```
  cobaltite run --dialect MF:VC-6.0 --rules MF PROG.cbl
  ```

- ほかのすべての版と、`MF` だけを指定したときに、何も実行しないうちに出るメッセージ：

  ```
  not supported: a file assigned to OUT-FILE, which the program neither declares nor has anywhere else, so that it never gets the name of a file: if OUT-FILE is the name, write the literal "OUT-FILE" in place of the word, else declare OUT-FILE and move the name to it before OPEN … (UFI027 unspecified.files.assigned-word-only, unknown: …)
  ```

- Micro Focus 9.0（`--dialect MF:VC-9.0`）では、メッセージは別のものです。コンパイラはその語のために `PIC X(255)` の項目を作り、プログラムが `OPEN` の前に値を入れる必要があります。メッセージはリテラル、宣言した項目、`EXTERNAL` の三つの方法を示します。以下の方法は 9.0 でもほかの版と同じです。

  ```
  cobaltite run --dialect MF:VC-9.0 PROG.cbl
  ```

  ```
  not supported: a file assigned to OUT-FILE, which the program neither declares nor has anywhere else: at 9.0 the compiler makes an item of PIC X(255) for it, and the program must set it before OPEN (eci1743705375553, HRLHLHPDF209). Write the literal "OUT-FILE" in place of the word, declare OUT-FILE and move the name to it before OPEN, or write EXTERNAL before OUT-FILE (HRLHLHPDF209) … (UFI027 unspecified.files.assigned-word-only, unknown: …)
  ```

- 語がファイルの名前である場合の書き方：同じ名前をリテラルで書きます。どの版でも有効で、ファイルも同じです。ここでは `OUT-FILE` です。置き換えるのは語だけです。前に `PRINTER` があれば、`ASSIGN TO PRINTER "OUT-FILE"` のように残します。なくすとファイルのバイトが変わります。

  ```cobol
             SELECT CUST ASSIGN TO "OUT-FILE".
  ```

- プログラムがファイルを選ぶ場合の書き方：項目を宣言し、`OPEN` の前に名前を転記します。

  ```cobol
             SELECT CUST ASSIGN TO OUT-FILE.
        * …
         WORKING-STORAGE SECTION.
         01  OUT-FILE            PIC X(255).
        * …
             MOVE "OUT-FILE" TO OUT-FILE
             OPEN OUTPUT CUST
  ```

- ソースを変えたくない場合の設定。語の名前のファイルを開きます。どのマニュアルも保証しないので、警告が出ます。`cobaltite.toml` では：

  ```toml
  [source]
  dialect = "mf"

  [unspecified]
  rules = { UFI027 = "unguaranteed" }
  ```

  プロジェクトとして実行します。

  ```
  cobaltite run --project . PROG.cbl
  ```

  コマンドラインでは：

  ```
  cobaltite run --dialect MF --unspecified UFI027=unguaranteed PROG.cbl
  ```

- 語の前の `EXTERNAL` も受け付けますが、別のファイルを開くことがあります。名前は大文字になり、Net Express 3.0 と Server Express 1.0 からは最後のハイフンの後だけが有効になるためです（HRLHLHPDF209）。COBOL 3.2、Object COBOL 4.1、レベル 10 では、どのファイルになるかをマニュアルが述べていないため、ハイフンのある語は、環境変数がファイルを与えないかぎり `OPEN` で拒否します。`ASSIGN"EXTERNAL"`（HRCDRHCDIR1D）は、その後のすべての `SELECT` を同じように扱います。宣言した項目を使う `SELECT` も含まれ、項目の値は使われなくなります。

  | 句（Net Express 3.0 と Server Express 1.0 から） | ファイル |
  | --- | --- |
  | `ASSIGN TO "OUT-FILE"` | `OUT-FILE` |
  | `ASSIGN TO EXTERNAL OUT-FILE` | `FILE` |
  | `ASSIGN TO "listing"` | `listing` |
  | `ASSIGN TO EXTERNAL listing` | `LISTING` |

### レベル 10 より前の、宣言していない項目の大きさ

宣言していない語のためにコンパイラが作る項目は `PIC X(255)` で、COBOL 3.2 と Object COBOL 4.1 では `PIC X(65)` です。長い名前は切られます。レベル 1 から 9 については、大きさを述べたマニュアルがありません。

- 影響を受けるプログラム：`--dialect MF:LEVEL-1` から `MF:LEVEL-9` を使い、`ASSIGN` に宣言していない語があるもの（`DYNAMIC` の後の語も含む）。
- 何も実行しないうちに出るメッセージ：

  ```
  not supported: a file assigned to OUT-FILE, which the program does not declare, in a level before 10, as no page tells the size of the item which the compiler then makes, to which a longer name is cut: declare OUT-FILE … (UFI032 unspecified.files.assigned-item-size, unknown: …)
  ```

- 書き方：上の例のように、必要な大きさで項目を宣言します。
- ソースを変えたくない場合の設定。`PIC X(65)` とし、警告を出します。これらのレベルの記憶域規則はわかっていないため、`run` にはその指定も必要です。ここでは方言の規則 `MF` を使います。`cobaltite.toml` では：

  ```toml
  [source]
  dialect = "MF:LEVEL-9"
  rules = ["MF"]

  [unspecified]
  rules = { UFI032 = "unguaranteed" }
  ```

  ```
  cobaltite run --project . PROG.cbl
  ```

  コマンドラインでは：

  ```
  cobaltite run --dialect MF:LEVEL-9 --rules MF --unspecified UFI032=unguaranteed PROG.cbl
  ```

### まだ名前の入っていない項目

プログラムは `OPEN` の前に、`ASSIGN` の項目へファイルの名前を入れる必要があります（BKFHFHNAMES005）。入れないと名前は空白だけになり、そのとき `OPEN` がどうなるかを述べたマニュアルはありません。

- 影響を受けるプログラム：`ASSIGN` の項目に一度も値を入れていない、または空白だけのままファイルを開くもの。環境変数 `COBDATA` を設定していてもいなくても同じです。`FILE STATUS` があっても変わりません。37 のような状態は返らず、プログラムは先へ進めません。
- `OPEN` で出て、実行を終わらせるメッセージ：

  ```
  not supported: opening CUST, as its name is only spaces, and it is not known what the compiler does then
  ```

- 書き方：最初に実行される可能性のある `OPEN` のそれぞれの前で、項目に名前を転記します。名前のないファイルを受け入れる設定はありません。

  ```cobol
             SELECT CUST ASSIGN TO CUST-NAME
                 FILE STATUS IS CUST-STATUS.
        * …
         WORKING-STORAGE SECTION.
         01  CUST-NAME           PIC X(40).
         01  CUST-STATUS         PIC XX.
        * …
             MOVE "cust.dat" TO CUST-NAME
             OPEN OUTPUT CUST
  ```

- 実行の仕方。`COBDATA` を設定しているとき、`run` にはプラットフォームの指定が必要です。その中のフォルダーの区切り方がプラットフォームで決まるためです（HRENRHENVV01）。ここでは[名前の前の装置](#a-device-before-the-name)の規則ファイル `unix.toml` を使います。

  ```
  cobaltite run --dialect MF --rules unix.toml PROG.cbl
  ```

## Micro Focus の指令

Micro Focus の IDE のプロジェクトファイル（`.cblproj`、`.mfproj`）は読みません。プロジェクトのプロパティの設定も読みません（そこにある `DIALECT` など）。そのような設定が示すことは、Micro Focus の指令として書きます。指令はそれぞれ `$SET` の後ろに書くテキストで、`cobaltite.toml` かコマンドラインに書きます。方言が `mf` のときだけ使えます。

```toml
[source]
dialect = "mf"
directives = ['DIALECT"OSVS"', 'USE"proj"']
```

```
cobaltite check --dialect MF --directives "DIALECT(OSVS) USE(proj)" PROG.cbl
```

値に空白があるときの引用符の書き方は、シェルによって違います。[コマンドラインの引用符](#quotation-marks-on-the-command-line)を参照してください。

コピーブックが見つからないときの対処と、`FOLDCOPYNAME` と `COPYEXT` を書く場所は、[copybooks](../copybooks.md) を参照してください。

`DIRECTIVES"file"`、`DIR"file"`、`USE"file"` は、その場所で指令ファイルを読ませます。ファイルはプロジェクトのフォルダ（コマンドラインでは現在のフォルダ）、次に環境変数 `COBDIR` のフォルダで探します。拡張子のない名前は、まず `.dir` を試します。フォルダが分からないとき、たとえば外部からの指令なしに解析をライブラリとして呼ぶときは、これらを拒否します（HRCDRHCDIR74、HRCDRHCDIR2R。cobaltite-rules のテスト `micro_focus_rest_of_the_list`）。

指令は Micro Focus のマニュアル（Visual COBOL 8.0 の GUID-BC811861）の順序で効きます。後ろのものが前のものを上書きします。

1. `cobol.dir`。現在のフォルダ、次に `COBDIR` の下の `etc`、または[バージョンによっては](../directives.md#cobol-dir-and-cobopt-by-version) `COBDIR` そのもので探します。`NOCOBOLDIR` を与えたときは読みません。
2. 9.0 以降、現在のフォルダとその上のフォルダの `directives.mf`。ソースの名前によります（[directives.mf](../directives.md#directives-mf)）。
3. `$COBDIR/etc/cobopt` の `-C` オプション、次に環境変数 `COBOPT` のもの、またはそれが指すファイルのもの。マニュアルはこれらを UNIX のみのものとしているので、Cobaltite を動かすマシンにかかわらず、規則の `platform` が `"unix"` のときだけ読みます。`platform` がなければ、どちらかがあるとエラーになります。
4. `cobaltite.toml` の指令とコマンドラインの指令。
5. ソースの中の `$SET`。

**`COBDIR` に複数のフォルダがあるとき**（区切りは `:` または `;`）：そのどれかに、使われることになる `cobol.dir`、`cobopt` または `USE` のファイルがあれば、コマンドはそのファイルを示すメッセージで拒否されます。それぞれのフォルダで探すかどうかを述べるページがないためです。対処：[複数のフォルダがある COBDIR](../directives.md#複数のフォルダがある-cobdir)。

**指令ファイルの読み方。** `cobol.dir`、`$COBDIR/etc/cobopt`、`USE` と `DIRECTIVES` のファイルは、ソースのエンコーディング（`--encoding`）で読みます。たとえば Shift_JIS や EUC-JP です。詳細は [evidence.md](../../evidence/micro-focus.md#mf-directive-files)。

- そのエンコーディングの文字でないバイトはエラーで、メッセージはファイル名を示します。U+FFFD として読むことはしません。
- 単一引用符で囲んだファイル名（`USE'name'` など）は拒否します：調べたページはパラメータを二重引用符かかっこで囲み（HRCDRHCDIR0X）、単一引用符を認めるものはありません。
- ほかの単一引用符で囲んだパラメータ（`OOCTRL'-W'` など）も拒否します。`$SET`、指令ファイル、`cob` の `-C` のテキストの中でも同じです。`-C` のテキスト全体を囲む引用符は受け付けます。`cobopt` や `COBOPT` の `-C name=value` は、`cob` のマップと同じく `name(value)` として読みます（Server Express 4.0 SP2 cycomp の 6.5.1）。詳細：[evidence.md](../../evidence/micro-focus.md#mf-directive-quotes)。
- 選んだレベルのマニュアルにない `cobol.dir` の指令は、2.3 Update 1 より前の Enterprise Developer 2.1 ～ 2.3（`MF:VC-2.1`、`MF:VC-2.2`、`MF:VC-2.2-U1`、`MF:VC-2.2-U2`、`MF:VC-2.3`、およびレベル 16 と 17）と Server Express 4.0 SP2（`MF:SX-4.0-SP2`）では注意 `PRT002` を出して飛ばします。これらのコンパイラはそれを飛ばしてコンパイルを続けます（HHBUCHCOMP09、cycobc の 10.2.6.2.1）。ほかのレベルでは拒否します。2.3 Update 1（`MF:VC-2.3-U1`、`MF:VC-2.3-U2`、`MF:LEVEL-18`）と 3.0 からはコンパイラがコンパイルを終了します（3.0 ～ 11.0 の HHBUCHCOMP09）。誤った値と、`cobol.dir` が指定するファイルの指令は、すべてのレベルで拒否します。
- テスト：`files_in_the_encoding_of_the_sources`、`names_of_files_in_single_quotes_hrcdrhcdir0x`、`equals_in_options_of_cob_cycomp`、`directives_of_cobol_dir_itself_hhbuchcomp09`（`directives.rs`）、`rejected_directive_of_cobol_dir_hhbuchcomp09` と `parameters_in_apostrophes_hrcdrhcdir0x`（`mf_directives.rs`）、`rejected_directive_of_cobol_dir_hhbuchcomp09`（cobaltite-semantics）、`cobol_dir_by_the_encoding_hhbuchcomp09`（cobaltite-project）。

**`$` の位置。** Micro Focus の `$SET`、`$IF`、`$ELSE`、`$END`、`$DISPLAY` の行は、固定形式と可変形式では `$` を 7 桁目に、自由形式では 1 桁目に置きます。方言 `mf` では、`$` がそれ以外の位置にあるこの種の行は拒否されます。それを含むプログラムは実行されず、解析では警告が出ます。詳細は [evidence.md](../../evidence/micro-focus.md#mf-dollar-column)。

- 7 桁目：「the $ character must be in column 7」（Visual COBOL 11.0 の HHBUCHCOMP08）、「a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source」（Conditional Compilation、Enterprise Developer 2.1 の HRLHLHCOMP0J、Visual COBOL 11.0 の dWJcfTu5q8~Ds0KaT3rEyw）。可変形式の領域は固定形式と同じです（Visual COBOL 12.0 の OBGYGeKWSP4ZyaeXvNcpBQ）。
- 自由形式では 1 桁目、つまり標識領域で、`$` は「special line (for example, directive, conditional compilation)」を表します（Free Format、Visual COBOL 12.0 の qEqyn_rdUHZxTI1S~ofKyA）。
- 拒否：8 桁目以降の `$`（タブの後も含む。`SOURCETABSTOP"8"` では 9 桁目）、自由形式で字下げした `$`。ソースでもコピーブックでも同じです。このような行をコンパイラがどう扱うかを述べたページはありません。
- 受理：7 桁目の `$` の前、1 から 6 桁目の一連番号。
- GnuCOBOL（`gc`）は cobc 3.2 と同じく（実測）、固定形式と可変形式ではより右の `$` も受け付けます。方言を指定しない場合も同様に読みます。
- 自由形式で字下げした行は指令ではありません。Koopa のテストと同じで、`EXEC SQL` ブロックの中の PL/SQL の `$` 行もそうです。このブロックの外では、どの方言でも拒否され、黙って捨てられることはありません。cobc 3.2 はこれを指令として扱い（実測）、Micro Focus にはそのコンパイラの扱いを述べたページがありません。
- 桁の規則は cobaltite-rules の `cobsql::dollar_column` ひとつだけで、読み取り、構文解析前の `PREPROCESS(cobsql)` の検索、意味解析のすべてがこれを使います。テスト `mf_dollar_column`（cobaltite-parser）。
- 構文解析前の検索は、指令の行をソースのエンコーディング（`--encoding` またはプロジェクトのもの）で読みます。その文字でないバイトと、固定形式の 72 桁目が二つに切る文字は、行と桁を示して拒否され、U+FFFD としては読みません（HHBUCHCOMP08、テスト `cobsql_pre_scan_in_shift_jis_and_euc_jp_hhbuchcomp08`、cobaltite-rules）。

<a id="quotation-marks-on-the-command-line"></a>
### コマンドラインの引用符

**値に空白のない指令は、括弧で書きます。この書き方はどのシェルでも同じです。** 括弧は引用符と同じ意味ですが（HRCDRHCDIR0X）、括弧の中の値に空白は使えません（HHBUCHCOMP08）。

```
cobaltite check --dialect MF --directives "FOLDCOPYNAME(LOWER)" PROG.cbl
```

値に空白があるときは引用符が必要で、その渡し方はシェルごとに違います。

bash、sh と、PowerShell 7.3 以降：

```
cobaltite check --dialect MF --directives 'PROTOTYPE"REQUIRED WARNING"' PROG.cbl
```

`cmd.exe` とバッチファイル：

```
cobaltite check --dialect MF --directives "PROTOTYPE\"REQUIRED WARNING\"" PROG.cbl
```

Windows PowerShell 5.1：`cobaltite` のすぐ後ろに `--%` を書きます。行の残りはそのまま渡され、`$dir` のような変数も値に置き換わりません。

```
cobaltite --% check --dialect MF --directives "PROTOTYPE\"REQUIRED WARNING\"" PROG.cbl
```

- `cmd.exe` と Windows PowerShell 5.1 で bash の書き方をすると、引用符が失われます。メッセージに `PROTOTYPEREQUIRED` と出たら、これが原因です。
- `cobaltite.toml` の `directives`、`cobol.dir`、`$SET` はシェルを通りません。使うシェルが人によって違うときは、このどれかに書いてください。
- sh、bash、`cmd.exe`、Windows PowerShell 5.1、PowerShell 7.6 で試しました。zsh と、PowerShell 7.0 から 7.2 は試していません。

### レベル：LANGLEVEL、MFLEVEL、MF

`LANGLEVEL"n"` は、`MFLEVEL"n"` や `MF"n"` とも書き、Micro Focus COBOL をレベル `n` と互換にします（HRCDRHCDIR4E）。古い製品のプログラムが、後から予約された語をデータ名に使っているときに設定します。2.1 より前では、指令の名前は `MFLEVEL` か `MF` だけです。

- `n` は 1 からそのリリースのレベルまでの数です。`MF` では 24、`MF:VC-2.3` では 18 です。それ以外は拒否します。
- そのレベルまでの予約語を選びます。`"7"` は `DBCS"2"` を、それより上のレベルは `DBCS"3"` と `DBSPACE` を設定します。`"7"` までは `NODBSPACE` が既定です。
- リリースのレベルが 10 と 11 のとき（`MF:OC-4.1`、`MF:SX-2.2`）、`"11"` は拒否します。`EARLY-RELEASE` が必要ですが（cyadir）、これはサポートしていません。指令の手引きが見つからなかった `MF:NE-3.0` と `MF:NE-3.1` でも拒否します。
- 最初のコード行より前に書く必要があります。それより後の `$SET` にあるものは拒否します。レベルのない `$SET MF`、`$SET NOMF`、`$SET NOMFLEVEL`、`$SET NOLANGLEVEL` も同じです。
- `"15"` より下と、`NOMF`（`DIALECT"ENTCOBOL"` などのメインフレーム方言が設定します）では、`INITIALIZE` はポインタとオブジェクト参照をそのまま残します。`NULL` にする必要があれば、`MF:VC-2.1` 以降では `INITPTR` を加えます（GUID-71314EC2）。それより前の製品にこの指令はありません。
- 数を書いてください。レベルのない `MF` は、別のレベル、`DBCS`、`DBSPACE` の後では拒否します。何を設定するかを述べたページがないからです。`MF:OC-4.1`、`MF:SX-2.0`、`MF:SX-2.2` だけが、`MF"10"` として受け付けます（cyadir）。
- `"10"` までは、データ名が 30 文字に切り詰められます。ただし `MF:SX-2.2` など、レベル 11 の製品は除きます。Cobaltite は切り詰めないので、それより長い名前のあるプログラムを拒否し、何も実行しません：

```cobol
      $SET LANGLEVEL"10"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER-NAME-FOR-THE-INVOICE-2 PIC X(5) VALUE "SMITH".
       PROCEDURE DIVISION.
           DISPLAY CUSTOMER-NAME-FOR-THE-INVOICE-2
           STOP RUN.
```

```
cobaltite run --dialect MF PROG.cbl
```

```
not supported: the name CUSTOMER-NAME-FOR-THE-INVOICE-2, which has more than 30 characters, of which only so many count with MF, MFLEVEL or LANGLEVEL "10" and below (HRCDRHCDIR4E)
```

名前をすべての箇所で短くしてください。レベル 10 の語が必要でなければ、代わりに `LANGLEVEL"11"` 以上を設定できます。プロジェクトの設定を上書きする `$SET` の行を削除し、`cobaltite.toml` に次のように書きます：

```toml
[source]
dialect = "mf"
directives = ['LANGLEVEL"11"']
```

レベル 10 までの製品（`MF:OC-4.1` や `MF:COBOL-3.2` など）では、レベルの指定があってもなくても、30 文字を超える名前を拒否します。そこでは語は 30 文字までだからです。上のプログラムから `$SET` の行を除くと、次のようになります（`--rules MF` は記憶域の規則を与えます。これらの製品の規則は分かっていません）：

```
cobaltite run --dialect MF:OC-4.1 --rules MF PROG.cbl
```

```
not supported: the name CUSTOMER-NAME-FOR-THE-INVOICE-2, which has more than 30 characters, the most a word has in the books of the products up to level 10 (lrclan of Object COBOL 4.1)
```

名前を短くするか、現在そのプログラムをコンパイルしている製品を選んでください。`MF:SX-2.2` は 31 文字を受け付けます。

`INITIALIZE` がポインタやオブジェクト参照を `NULL` にするかどうかを手引きが述べていない場合は拒否します。手引きが一致しない `MF:LEVEL-13` と `MF:LEVEL-14` の場合と、レベル 11 までの製品でのオブジェクト参照の場合（`UDI072`、手引きに記述がありません）です：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P USAGE POINTER.
       01 A PIC X.
       PROCEDURE DIVISION.
           SET P TO ADDRESS OF A
           INITIALIZE P
           STOP RUN.
```

```
cobaltite run --dialect MF:LEVEL-14 --rules MF PROG.cbl
```

```
not supported: INITIALIZE of P, which is or has a pointer or an object reference, as the books of level 14 do not agree on whether it sets it (lhpdf90b, HRLHLHPDF90B) (UDI071 unspecified.directives.initialize-pointers-level-14, unknown: …)
```

プログラムに必要なのが `NULL` なら、`SET P TO NULL` と書いてください。または、警告付きでこの項目を受け入れます。`UDI071` では `NULL` にし、`UDI072` ではオブジェクト参照をそのまま残します（[マニュアルが定めていない動作](../../unspecified-behaviour.md#登録済みの点)）：

```
cobaltite run --dialect MF:LEVEL-14 --rules MF --unspecified UDI071=unguaranteed PROG.cbl
```
