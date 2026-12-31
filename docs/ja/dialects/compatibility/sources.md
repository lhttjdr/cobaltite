# ソース形式と埋め込み言語

[English](../../../dialects/compatibility/sources.md) · [简体中文](../../../zh/dialects/compatibility/sources.md) · 日本語

この文書は英語版 [`docs/dialects/compatibility/sources.md`](../../../dialects/compatibility/sources.md) の翻訳です。正式なのは英語版です。

[バージョンとサポート範囲](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

| | 状態 |
| --- | --- |
| 固定、自由、可変、TANDEM 形式 | ✔ |
| 定数の中のタブ | GC ✔ 次のタブ位置までの空白。位置は `--tab-length` または `--tab-stops` で決まり、既定は 8 桁（cobc 3.2、実測）、[影響を受けるプログラム](../../using/other-results.md#gnucobol-の定数の中のタブ)。MF ✔ `SOURCETABSTOP` による（HRCDRHCDIRCE）。NetCOBOL ✔ タブのまま残す（J2UL-2305-03Z0、583 ページ）。RM/COBOL（User's Guide 12、150 ページ）、ACUCOBOL-GT（Reference Manual 8.1.3、2-10、2-11 ページ）、日立（3021-3-602-50、741 ページ）✘ 空白になるはずだがタブのまま残す。まだ対応していない。ほかの方言は ◐ タブのまま残す。[書いてあるページが見つからない](../../../evidence/README.md#tabs-in-a-source)ため。Pro\*COBOL の `EXEC SQL` の定数の中では既定で拒否（`USQ052`） |
| 1 文字が複数バイトのエンコーディングでの固定形式と可変形式の桁 | ◐ MF、IBM、GC、Pro\*COBOL は `--encoding` のバイトで数え、UTF-8 も含みます。登録集も同じです。ほかは Koopa の桁です。UTF-8：IBM ◐。Enterprise COBOL for z/OS は EBCDIC のソースしか読まず（SC27-8714-03、353 ページ）、桁をバイト位置とする直接の根拠（SC28-3117-01、648 ページ）は COBOL for Linux on x86 1.2 のもので、この方言のバージョンではないからです。GC ✔（cobc 3.2、実測）、MF ◐。そのページは自由形式（UTF8 で 256 バイト、`qEqyn_rdUHZxTI1S~ofKyA`）と一般の桁（用語集）についてしか述べていないからです。Pro\*COBOL は 11.1 から ASCII でない UTF-8 を拒否します。タブ位置もこのバイトで数えます（MF ◐：タブについて直接そう述べるページはありません）。実行しないもの：領域の終わりをまたぐ文字、バイト数の分からない文字、桁をバイトで数える場合の UTF-16（[input.md](../../using/input/README.md#ソースのエンコーディング)） |
| 可変形式のプログラムテキストの終わり | ◐ 250 桁目、バイトで数える。GC ✔：その後のテキストは無視（cobc 3.2、実測）。MF ◐：その後のテキストは拒否。ページが上限 "250 single-byte or 125 double-byte characters" しか示さないため（HRLHLHINTR01U999、`OBGYGeKWSP4ZyaeXvNcpBQ`）。IBM：拒否。拡張ソース形式（B 領域は 252 桁目まで、SC28-3117-01、45 ページ）はサポートしないため。`PROCESS` 文や `CBL` 文の `SRCFORMAT` も拒否（SC28-3118-01、284 ページ）。その他の方言は拒否。250 桁目をまたぐ文字は実行しない（[input.md](../../using/input/README.md#ソースのエンコーディング)） |
| マルチバイト文字を含むリテラルの継続 | IBM ✔ 拒否、DBCS リテラルも（SC28-3117-01、48 ページ。DBCS 文字は SC27-8713-03、58 ページ）。MF ✔ 混合リテラルは継続し（HRLHLHDBCS01S015、"This restriction has been removed"）、N リテラルと G リテラルは拒否（HRLHLHDBCS01S012、HRLHLHDBCS01S013）。GC はどれも継続する（[input.md](../../using/input/README.md#ソースのエンコーディング)） |
| リテラルが与える名前（1 文字が複数バイトのエンコーディング） | ◐ `--encoding` におけるリテラルの文字として、プログラム名と同じく変換：ENTRY（HRLHLHPDF902）、EXTERNAL、METHOD-ID（HRLHLHOOXT07）、クラスのファイル、MAP、national リテラルの CALL 名、MAPNAME（HRCDRHCDIR8X。ASCII 以外の文字を含み 8 バイトを超える名前は拒否。文字で数えるかバイトで数えるかを述べたページがないため）。入口点の名前の 127 バイトはそのエンコーディングで数える（HRPGRHPROG03）。文字でないバイトは拒否。`cobaltite run` は実行時の CALL、CANCEL、INVOKE、ASSIGN、環境変数の名前をそのエンコーディングで読み、文字でないバイトを拒否（BKFHFHNAMEU002）。UNIX ではファイル名と環境変数の名前と値をプログラムのバイトのまま、Windows では文字としてシステムに渡す。EXEC CICS のコマンドの名前（`LINK PROGRAM`、`FILE`、`QUEUE`、`MAPSET` など）も同じ（[cics.md](../../execution/cics.md#値と文字)）。CICS がデータに入れるもの（記述の `cics` のテキスト、`ASSIGN PROGRAM`、`RETRIEVE`、EIB が与える名前）も、そのエンコーディングのバイトで、そこにコードが一つだけない文字は拒否される。記述の次のテキストも同じ（[input.md](../../using/input/README.md#texts-of-the-description)）：`ACCEPT` の値（HRLHLHPDF801）、`parm`、`parameters`、`calls` が CALL（HRLHLHPDF902）と `LINK` で設定するもの、`environment`（HRLHLHPDF80D）、`arguments`、`communication` のメッセージ、`WEB EXTRACT` が与える `cics.web` の要求（HRRHCAPISE0I）、`ims` のテキスト（セグメントとメッセージ）、画面の `ACCEPT` に入力する `keys`。Java も `parm` と `parameters` をそのエンコーディングで入れ、同じ文字を同じメッセージで拒否する。DL/I の名前は ASCII のバイトとして比べ、ほかのバイトは何も指さない（[dli.md](../../execution/dli.md#仕組み)）。コンパイルしたプログラムも同じ。どちらも CD の領域の名前を同じく扱い（atcomm）、そのエンコーディングで 12 バイトに収まらない名前は拒否。Java も、クラスライブラリがデータから受け取る名前とプログラムが設定する環境変数を含めて同じだが、UNIX で JVM が別のバイトを渡すことになる、ファイル名のマッピングの後そのままファイルシステムに渡る ASCII を超えるファイル名の部分と、バイトが要るところで複数のコードを持つ文字のある名前は拒否する（[Java への変換](README.md#java-への変換)を参照）。Java は CD を持つプログラムをすべて拒否してその CD を示すので、CD の名前をどのエンコーディングでも読まない（atcomm。cobaltite-java の `tests/communication.rs`）。`--started-by` と `COBALTITE_STARTED_BY` は 12 文字で数え、領域に入れるときにそのエンコーディングのバイトで数える（[communication.md](../../execution/communication.md#プログラムの実行)）。◐ なのは、Java が CD の名前を拒否するだけで実装していないため（[input.md](../../using/input/README.md#ソースのエンコーディング)） |
| リテラル中の、エンコーディングで二つのコードを持つ文字（Shift_JIS の ≒ X'8790'/X'81E0'、纊 X'ED40'/X'FA5C'） | ✔ インタプリタ、コンパイルしたプログラム、Java は英数字リテラル（VALUE、88、MOVE、比較、DISPLAY、WRITE、`ALL`、78 定数）でソースのコードを保ち、継続、COPY、REPLACING をまたいでも同じ。二つのコードは二つの文字（GUID-8D8BB85B、HRLHLHDBCS0ZU902）。`analyze` のグラフではそのような文が `bytes` を持つ（[graph-export.md](../../ai/graph-export/README.md#二つのコードを持つ文字)）。拒否：ファイルから読んでいないテキスト、分からないコード、そのような文字を含む国別リテラル（HRLHLHCLANU014F003）。EXEC SQL のテキストだけは ◐：インタプリタとコンパイル後のプログラムはソースのコードを Oracle へ送りますが、Java は文字を送り（別の文字セットのデータベースもそのコードをこの文字に変換します）、NLS_LANG と同じ文字セットのデータベースではそのような文を拒否します。JA16SJIS のデータベースでは tests/oracle-sjis でテストしています（static-8790、dynamic-8790。[input.md](../../using/input/sqlca.md#データベースと同じ文字セット)）。`CALL "SQLGLS"` はインタプリタ、コンパイルしたプログラム、Java のいずれでもソースのコードを返します（Pro\*COBOL Programmer's Guide 10.2, 8-16）。ORACA の ORASTXTC も同じです（19, 8.4.5.8）。ORASFNMC はファイル名のソースのエンコーディングでのバイトで、名前にそのような文字があれば不明です（19, 8.4.5.9） |
| その他の形式、たとえば GnuCOBOL の COBOLX | ✘ |
| 条件付きコンパイル：`>>IF`、`>>EVALUATE`、`$IF` | ✔ MF：`CONSTANT` とレベル 78 の定数、有効な指令、計算を含む `>>DEFINE`。求められない条件は拒否（[ガイド](../../using/directives.md#if-と-if-の条件)）。11.0 からは単独のブール値に `BINLIT"BOOLEAN"` が必要。プラットフォームが与えられていないとき、`__unix` または `__windows` の条件で結果がプラットフォームによって違うものは拒否する |
| ページが禁じる `COPY` と `REPLACE` の書き方、継続行の A 領域の文字列、自由形式で 256 バイトを超える行 | MF ✔ 拒否。`check` も報告（[ガイド](../../using/replace.md#拒否される書き方)） |
| `$SET`、`$IF`、`$ELSE`、`$END`、`$DISPLAY` の行の `$` | MF ✔ 固定形式と可変形式では 7 桁目、自由形式では 1 桁目。それ以外は拒否（タブの後、コピーブックの中も）（Visual COBOL 11.0 の HHBUCHCOMP08、Enterprise Developer 2.1 の HRLHLHCOMP0J、Visual COBOL 12.0 の qEqyn_rdUHZxTI1S~ofKyA）。GC ◐：固定形式と可変形式ではより右の位置も受理 ✔（cobc 3.2、実測）。自由形式で字下げした行は、`EXEC SQL` ブロックの外では拒否。cobc 3.2 はこれを指令として実行するが、読むにはこれらのブロックを知る指令解析が必要。MF と方言指定なしでもこの行は拒否。[input.md](../../using/input/README.md#micro-focus-の指令) を参照 |
| `PREFIXING`、`SUFFIXING`、`JOINING` 付きの `COPY` | ◐ Micro Focus のマニュアル（Visual COBOL 11.0 の HRLHLHCOMP02）による。コンパイラとは比べていない ²³ |
| Pro\*COBOL の条件付きプリコンパイル：`EXEC ORACLE DEFINE`、`IFDEF`、`IFNDEF`、`ELSE`、`ENDIF` | ◐ それぞれが 1 行に単独で書かれていれば指令として扱います ²⁴ |
| Pro\*COBOL のとき、`EXEC SQL` ... `END-EXEC` の中で 1 桁目が `$` の行（PL/SQL の `$IF` など） | ✔ そのブロックの一部で、Micro Focus の指令ではありません。Pro\*COBOL はコンパイラがプログラムを読む前にブロックを処理するためです（Pro\*COBOL Programmer's Guide 10.2、1-1 ページ）。ブロックの外、および OpenESQL を使うかプリコンパイラを使わないときは、これまでどおり指令です。OpenESQL のページはブロック内について述べていません（テスト `dollar_lines_in_blocks_of_pro_cobol`） |
| `EXEC SQL` | ◐ 一般的な文；それ以外は読み飛ばす ²⁵ |
| `EXEC CICS` | ✔ コマンドとそのオプション；EIB のフィールド |
| `EXEC DLI` | ✔ |
| `CALL 'CBLTDLI'` | ◐ データの流れについては他と同じ呼び出し；`--input` 付きで実行される。[dli.md](../../execution/dli.md) を参照 |
| `EXEC HTML` その他 | ◐ テキストは保持するが、中身は調べない |

²³ `PREFIXING`、`SUFFIXING`、`JOINING` 付きの `COPY`。Visual COBOL 11.0 の HRLHLHCOMP02 による：

- `PREFIXING` と `SUFFIXING` は、その語を次の名前の前と後ろに付ける：レベル番号の直後の名前（`FILLER` を除く）、`REDEFINES` の直後の名前（レベル 01 の記述項を除く）、`RENAMES` の後の名前と修飾子、`OCCURS` の指標名と `KEY IS` の後の名前と修飾子。これらの名前へのその他の参照は変わらない。
- そのページはアドレス名にも触れている（Wayback Machine が 2024-11-11 に保存した Visual COBOL 7.0 の英語のページでは "address name"）。これは Hitachi の `ADDRESSED` 句だけが定義する名前で（COBOL2002 言語 拡張仕様編、3021-3-605-60、15.2.1 と 15.3.1、308-309 ページ）、Micro Focus にはこの句がないので、Micro Focus の登録集にアドレス名はない：`ADDRESS OF` を含む登録集もほかと同じく複写される（テスト `copy_prefixing`）。
- そこでもこれらの形式には方言アイコンがないので、`PREFIXING`、`SUFFIXING`、`JOINING`、`DISJOINING` が予約語である所でだけ受け付ける：表にこれらの語がある製品（3.0 から 11.0、HRLHLHARES01U005）では `MF"13"` から。2.3 以前、`NOMF`、`DIALECT"OSVS"` では受け付けない。それ以外では登録集は省かれ、問題が報告される（`crates/cobaltite-parser/tests/micro_focus.rs` のテスト `copy_prefixing`、`copy_joining_names`、`copy_formats_need_their_words`）。
- `DISJOINING` なしの `JOINING w AS PREFIX` は、レベル番号の直後と `REDEFINES` の直後の名前（レベル 01 の記述項を除く）の前に `w-` を、`AS SUFFIX` は後ろに `-w` を付ける；Fujitsu では `XMDLIB` と `XFDLIB` の記述子だけで、レベル 01 も含む（NetCOBOL V11.1 言語リファレンス）。
- `DISJOINING` 付きでは、ハイフンまでの、またはハイフンからの語の部分を置き換える。
- それ以外では登録集は省かれ、問題が報告される。

²⁴ Pro\*COBOL の条件付きプリコンパイル：

- 指令はそれぞれ 1 行に単独で書きます。複数行にわたるものはプログラムを拒否し、SQL プリコンパイラが Oracle でない（`--sql oracle` でない）場合も拒否します。
- シンボルは `EXEC ORACLE DEFINE` または `-D` で定義され、`-D` はプリコンパイラの `DEFINE=` にあたります。
- Pro\*COBOL はインストール先でいくつかのシンボルを自分で定義し、マニュアルが名前を挙げているのは CMS、MVS、UNIX、VMS です。これらは定義されていなければプログラムを拒否します。
- ほかのシンボルは定義されていないものとし、そう扱ったシンボルを注記で示します（G 2-18）。

²⁵ `EXEC SQL`：

- コメント `/* ... */` は Oracle のヒントも含め、その SQL Language Reference のとおりコメントであり、文のテキストには含めない。`--` から行末までも、ヒント `--+` も含めコメントとする（Pro\*COBOL ガイド 12.2、23 の 2.2.6 "Comments"）。ただし `END-EXEC` の後は COBOL なのでコメントではない。
- 語の直後の `--` もコメントを始める：`:N--(note)` と `COL--note`。コロン付きのホスト変数名の中、`:A--B` では名前の一部である。コロンなしの COBOL の名前でも同じである：`VAR` の項目、記述子、`FETCH` の `INTO`、`WHENEVER` の段落。`SELECT` の `INTO A--B` は、データベースが残りをコメントと見なすので拒否する。テスト `two_hyphens_inside_a_name_without_a_colon_4_34`、`oracle_method_4`、`two_hyphens_after_a_word_start_a_comment_2_2_6` と `two_hyphens_inside_the_name_of_a_host_variable_2_2_6`（run と Java）。
- `DELETE` は表に名前を付けられる（`DELETE FROM T A WHERE A.C = :X`）。同ガイド E.18 "DELETE (Executable Embedded SQL)" の alias である。
- `sql = "oracle"`（`--sql oracle`）では、`SELECT` と `FETCH` の `INTO` にあるコロンのない名前は、データ項目であればホスト変数とする（集団項目で修飾した `GROUP.ITEM` も同じ。ガイド 4.3.2.1 "Group Items as Host Variables"）。Pro\*COBOL がそう扱うためで、Precompilers 1.8 から 26ai までのマニュアルはすべて、FIPS フラガーがこれを Oracle の拡張として挙げている（FIPS オプション）。11.1 以降の統合パーサー（`COMMON_PARSER=YES`）はこれを受け付けず、そのオプション（`--precompiler-option COMMON_PARSER=YES`、input.md を参照）を与えると拒否する。既定値は `NO`。他のプリコンパイラでは扱わない。
- Pro\*COBOL のサンプルにある次の Oracle SQL も理解します：`ROLLBACK [WORK] FORCE 'text'`（ガイド 12.2 の E.52 "ROLLBACK"、E-60 と E-61、3.13、3-19）、セッションのパラメータを指定する `ALTER SESSION SET`（SQL Language Reference 23ai 第 11 章 106 ページ）、日付・タイムスタンプ・間隔のリテラル（第 2 章 66 から 71 ページ）、`TRUE` と `FALSE` およびブール値を単独で条件にする形（第 2 章 34 から 37 ページ）、`MODEL` 句（第 19 章 41、51、52 ページ。セル代入の FOR ループと規則の ORDER BY は含まない）、副問合せの `WITH READ ONLY` と `WITH CHECK OPTION`（第 15 章 205 ページ）、各オプション付きの `CREATE SEQUENCE`（第 15 章 3 ページ）、表の `ORGANIZATION HEAP` または `INDEX`（第 15 章 53 ページ）。テスト `rollback_force_of_pro_cobol`、`alter_session_set_of_oracle`、`datetime_and_boolean_literals_of_oracle`、`sequences_and_organization_of_oracle`、`subquery_restriction_and_model_of_oracle`（crates/cobaltite-parser/tests/issues.rs）。
- `EXEC SQL INCLUDE` の登録集は、Pro\*COBOL のマニュアルの INCLUDE オプションの順に探す：プリコンパイラのカレント フォルダー、INCLUDE= のフォルダーを順に（19c、14.7.24、GUID-FEDE115B；2.3.3.2、GUID-29FE45D4）、登録集のフォルダを順に（Pro\*COBOL ではなく Cobaltite の規則）、最後に標準ファイルのディレクトリに当たる内蔵の登録集。そこではまず `.cob`（ソースファイルの既定の拡張子、"usually COB"、ガイド 12.2 と 23 の 2.3.3.1 "Filename Extensions"）を、次に任意の拡張子を探す。

解析にかかる時間は、テストに使うマシンで `parse_speed time` と `parse_speed time sql` が測ったもので、1 行あたりの µs で示します。1,000 から 30,000 行の架空の COBOL プログラムでは 37 から 44 で、以前と同じです。埋め込み SQL はこれより遅く、サブクエリの入れ子が深いほど遅くなります。`SQL.kg` では括弧の各レベルがそれぞれ自分の `%upto` と `%balancing` を持つためです：

| サブクエリの入れ子 | 1 | 2 | 3 | 4 | 5 | 6 | SQL 2,000 行 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 以前 | 176 | 318 | 481 | 663 | 873 | 1,106 | 581 |
| 現在 | 117 | 197 | 285 | 389 | 514 | 658 | 345 |

遅かった理由：すべてのリミッター（limiter）はトークンごとに試され、すべてのバランサー（balancer）もトークンごとに対の始まりと終わりを探します。その試行が先を読むことで、ほかのものにも試させます。

変えたこと：現在は、試す前に次に来るトークンを位置ごとに一度だけ見て、パーサーがそれで始まりえなければ試しません。これは、試行が読んだトークンをバランサーに知らせない場所でだけ行います：

- バランサー自身の試行の中。
- バランサーのない場所。

それ以外では、バランサーはリミッターの試行中に見つけたものを覚えていて、試さないと木が変わります（`embedded_select_with_a_subquery`）：

- バランサーは対を括弧の直前のトークンに記録し、それを閉じるものを、そのとき有効な制限の下で試します。
- `WHERE X NOT IN ( SELECT Y FROM T2 ) ORDER BY A` では、サブクエリの `%notnested ')'` がその `)` でストリームを止めるので、パーサーが `T2` を読むとき、外側の `WHERE` のバランサーはその `)` が自分の対を閉じることを見つけられません。
- 見つけるのは、`T2` で `WHERE` の `whereBoundary` を試している間（制限が効かないとき）だけで、パーサーがもう一度 `T2` を読むときのためにそれを取っておきます。
- Koopa も同じです：このような一致を取っておくことが、このプログラムに対する Koopa の修正（37fc33c、テストもこれで加わった）ですが、バランサーがなぜ自分でその `)` をもう一度見つけられないのかは、そこには書かれていません。

木は変わっていません：テスト、golden ファイルの全件、および架空の SQL（`parse_speed write-sql`）とテストのプログラムに対する `parse_speed digest` は、以前と同じ結果を出します。

バランサーが聞いている場所でルールの結果を覚えておくこと（バランサーが覚えているもの全部とリミッターの順序で区別し、その後の状態を戻す）は、木は同じでしたが遅くなりました：入れ子 6 レベルで再び使えた一致は 22% だけで、残りはバランサーが覚えているものかリミッターの順序が違っていました（6 レベルで 1 行 939 µs、SQL 2,000 行で 495）。そのため採用していません。

`END-EXEC` のない `EXEC SQL`、`EXEC CICS`、`EXEC DLI` などの `EXEC` 文は、現在は線形時間で解析します。

- 以前：そのような文（固定形式で `END-EXEC` が 72 桁目より後にある場合など）は、そのような文ごとにソースの終わりまで読まれていたため、時間がその数の 2 乗で増えていました：`END-EXEC` のない `UPDATE` を 1 つずつ含む段落 500 個、1,000 個、2,000 個でそれぞれ 10.6 s、35.9 s、138.9 s かかりました（`parse_speed time unterminated`）。
- 現在：`EXEC` 文がまず自分の `END-EXEC`（終わりにどのみち必要なもの）を先読みし、パーサーは、制限なしでバランサーにも尋ねずにキーワードやリテラルを探してソースの終わりまで見つからなかった位置を、それ以降ソースが変更されない限り覚えておきます。現在はそれぞれ 0.21 s、0.45 s、0.88 s です。
- `crates/cobaltite-parser/tests/speed.rs` のテスト `statements_without_end_exec_take_linear_time` はパーサーが読んだ回数を数えるため、マシンの負荷に左右されません。この変更がなければ失敗します（段落 100 個で 4.7 s、400 個で 79.4 s かかっていました）。

木、トークン、メッセージは変わっていません（テスト、golden ファイルの全件、およびそのようなプログラムに対する変更前後の `parse_speed dump`）。例外は 2 つで、どちらも終われない文に SQL のルールを試さなくなったためです：

- プログラムが理解できる場合、最も先まで一致したルール（`final_rule_stack`）は、その文を囲むルールになり、ソースの終わりまで読んでいた最初の `END-EXEC` のない `EXEC` の SQL のルールではなくなります。位置（`final_position`）は、プログラムが一致した最後のトークンになり、それらのルールがその後に読んだもの（最後の行の行末など）ではなくなります。
- そのような文のためにプログラムが理解できない場合、同じ理由で、エラー「Incomplete parse」はその文を囲むルールが取った最後の語（最後の `STOP RUN.` の `RUN` など）にこれらのルールとともに出て、その後のピリオドに SQL のルールとともに出ることはなくなります（テスト `place_of_a_statement_without_end_exec`）。

`check`（および `layout`、`flow`、`uses`）でリポジトリ全体を走査するとき、ファイルは CPU の数だけのスレッドで処理します。`--jobs` があればその数です。表示はスレッドの数によらず同じで、ファイルの順に出ます。

テスト用のマシン（128 CPU）で測りました。使ったのは、Micro Focus 向けの Pro\*COBOL プログラム 1,000 本、各 3,000 行の架空のリポジトリです（`parse_speed write-corpus DIR 1000 3000`）：

- 共有の copybook 104 個（レコード 100 個、段落 4 個）、`REPLACING` でコピー
- 全体で 3,004,090 行、103 MB
- `check --dialect MF --sql oracle --preprocess -I copy`

| | 時間 | CPU | メモリーのピーク |
| --- | --- | --- | --- |
| 以前、1 ファイルずつ | 9 min 21 s | 99% | 225 MB |
| `--jobs 8` | 58 s | 785% | 513 MB |
| `--jobs 32` | 16 s | 2,939% | 1.3 GB |
| `--jobs 128`（そのマシンでの既定） | 7.6 s | 9,475% | 4.1 GB |

同じコーパスで[メモリーの段](../../execution/performance.md#リポジトリ全体のスキャンのメモリー2026-12-21)の後に測り直しました：`--jobs 32` 924 MB、`--jobs 128` 2.9 GB（14.4 s と 8.1 s、マシンではほかのテストが動いていました）；出力は同じです。3,000 行の 1 ファイル：`scan_mem` のピーク 30.4 MB（以前は 39.0 MB）。

- 1 スレッドで 1 ファイルに 0.48 s、1 行あたり約 160 µs かかります。そのうち解析（前処理と COPY を含む）が 0.39 s（ファイルの読み込みは 1 ms 未満）、意味モデルが 0.074 s、検査と呼び出しの単位が 0.0004 s です（100 ファイル、`check --jobs 1`）。解析の 0.39 s のうち、元からトークンを読む部分（前処理、COPY と REPLACING、トークン化）が 0.054 s、文法の照合と木の構築が 0.33 s です。
- Micro Focus では意味モデルは 1 回で 0.074 s です：仮定にすぎない規則や開かれた規則は実行時の動作のもので、分析を変えるものはありません（`run.pointers` は GnuCOBOL の値のときだけ分析に影響します）。それらの規則を除いて同じ分析をもう一度行い、依存する結果に印を付ける 2 回目は、分析を変えうる規則があるとき（COBOL 85 標準が開いたままにしている規則など）だけ行い、さらに 0.074 s かかります。1 回のうち、モデルの構築が 0.020 s、参照の解決が 0.017 s、データ項目の使用が 0.015 s、フローが 0.008 s、型が 0.004 s、その他の各段は 0.003 s 未満です。
- 文法は一度だけ作り、すべてのスレッドで共有します。各解析は、木に写す名前と印に自分の `Rc` を使い、スレッド間で参照カウントを共有しません：そこで `Arc` を使うと、32 スレッドで 16 s ではなく 52 s かかりました。
- 128 スレッドでの CPU 時間は 615 s、32 スレッドでは 460 s です：128 CPU は 64 コアで、各コアが 2 スレッドです。
- 各スレッドは解析中のファイルの木を持ち、3,000 行で約 20 MB（[メモリーの段](../../execution/performance.md#リポジトリ全体のスキャンのメモリー2026-12-21)）なので、メモリーのピークはスレッド数とともに増えます。
- このうち 100 本のプログラム（各 3,000 行）に対する `analyze`（グラフ書き出し、docs/ai/graph-export/README.md）：

  | | 時間 | CPU | メモリーのピーク | 書き出し |
  | --- | --- | --- | --- | --- |
  | 全量、`--jobs 32` | 29 s | 490% | 12.7 GB | 4.9 GB |
  | 全量、`--jobs 128` | 27 s | 1,532% | 16.8 GB | 4.9 GB |
  | `--base`、1 本を変更、`--jobs 32` | 24 s | 577% | 7.3 GB | 68 MB |
  | `--base`、1 本を変更、`--jobs 128` | 24 s | 1,685% | 11.5 GB | 68 MB |

  出力の大半は `graph.ndjson`（2.5 GB）と各ユニット（2.5 GB、1 本あたり 25 MB）です。CPU の使用は少なく、時間の大半はファイルの書き出し（128 スレッドでシステム時間 299 s）とメモリーです。増分の実行も、変更したものだけでなく全ユニットを読み直します。

- テスト `check_of_a_repository_is_the_same_with_any_number_of_threads`（apps/cobaltite-cli/tests/scan.rs）は、そのような小さいリポジトリを 1、4、32 スレッドで検査し、`tests/scan/check.txt` と比べます。

固定形式では、73 桁目から 80 桁目は識別領域で、プログラムテキストではありません。`END-EXEC` が 72 桁目を越えて続くか、すべて 72 桁目より後にあると、その文には終わりがありません。ソースはもっと長い行を読むコンパイラー向けなのかもしれません。注意だけで、ソースは以前と同じように読まれます。

- 注意はソースごとに一度出て、最初のそのような行、その行数、72 桁目より後にテキストがある行の数を示します。
- Cobaltite に伝える方法を挙げます：`--format VARIABLE`、`cobaltite.toml` の `[source]` の `format = "variable"`、または Micro Focus の指令としての `SOURCEFORMAT"VARIABLE"` で、ソースの先頭の `$SET` に書くか、ソースの外（`--directives`、`cobaltite.toml` の `[source]` の `directives`、`cobol.dir`）から与えます。後述の「ソース中のオプション」を参照してください（テスト `remark_on_end_exec_cut_at_column_72` と `end_exec_past_column_72_and_the_format_of_a_project`）。
- ほかの語は見ません。多くのプログラムでは語が 72 桁目で終わり、すぐに一連番号が始まるからです（COBOL 85 テストスイートの CM103M の `TIME-RECEIVEDCM1034.2`）。

## コピーブックを探す場所

名前にフォルダーを含まないコピーブックは、まず 1 つのフォルダーで、次にコピーブックのパス（`-I`、またはプロジェクトの `paths`）で、方言が COBCPY を読む場合はそのフォルダーで（[下記](#cobcpy-と-copypath)）、最後に組み込みのコピーブックの中で探します。最初にどのフォルダーを探すかは方言によります：

| | 最初に探すフォルダー |
| --- | --- |
| IBM（既定） | プログラムのフォルダーではなく、コンパイラのカレント フォルダー：プロジェクト（`cobaltite.toml`）ではプロジェクトのフォルダー（`cobol.dir` と同じ）、それ以外は Cobaltite を実行するフォルダー（Enterprise COBOL 6.1 と 6.2 の "Copy member search order"、rlcdscopc；4.2 の Programming Guide、SC23-8529-01、283、288、364 ページ："1. In the current directory 2. In the paths you specify with the -I cob2 option 3. In the paths you specify in the SYSLIB environment variable"） |
| Micro Focus | メイン ソース プログラムのフォルダー。コピーブックがコピーするコピーブックでも同じです（HHBUCHCOMP0D；Server Express 4.0 SP2 のコンパイラの章の 6.6.1「検索順序」）。プログラムをフォルダーなしで指定したとき（`cobaltite run MAIN.cbl`）、そのフォルダーはカレント フォルダーです。`COPYSEARCH"RM-EXPANDED"` ではカレント フォルダー、次にコピーブックのパス。`COPYSEARCH"RM"`（`DIALECT"RM"` が設定します）ではカレント フォルダーだけを探します。コピーブックのパスにしかないコピーブックは拒否します。`"RM"` がそこを探すかどうかがページに書かれていないためです（GUID-FBE3DF53）。2.1 から 3.0 ではコピーブックのパスがそのフォルダーより先です（[下記](#cobcpy-と-copypath)） |
| GnuCOBOL | コンパイラのカレント フォルダー、次に `-I`。プログラムのフォルダーではありません。cobc 3.2 の実際の動作に従います（下の "GnuCOBOL：最初に探すフォルダー" を参照） |
| その他の方言 | これまでどおりプログラムのフォルダー |
| Pro\*COBOL の `EXEC SQL INCLUDE` | カレント フォルダー：Pro\*COBOL は "searches first in the current directory, then in the directory specified by INCLUDE"（そのガイド 8.0.5 から 26 の INCLUDE オプション）。その後 INCLUDE= のフォルダーを順に、登録集のフォルダーより前に探します（[INCLUDE](../../using/input/procobol-options.md#procobol-include-option)）。`COPY` はコンパイラのものです。OpenESQL の `EXEC SQL INCLUDE` は `COPY` と同じように探します |

**既定の方言 IBM と GnuCOBOL では、プログラムの横にあるコピーブックは、そのフォルダーから Cobaltite を実行するか、そのフォルダーがコピーブックのパスの 1 つである場合にだけ見つかります。**

- コピーブックが見つからないか、同じ名前の組み込みのコピーブックを取ったときに、プログラムの横に同じ名前のファイルがあれば、メッセージは探したフォルダーと、そのファイルを取らなかった理由を示します。
- 取る方法も示します：そのフォルダーから Cobaltite を実行する、そのフォルダーをコピーブックのパスに加える（`-I`）、またはプログラムのフォルダーを探す方言を選ぶ（`--dialect`）。

**GnuCOBOL：最初に探すフォルダー。** Cobaltite は cobc 3.2 の実際の動作に従い、ガイドとは異なります。プログラムの実行と同じく、GnuCOBOL ではこれが基準です。

- cobc 3.2.0、Linux と Windows：`main` の 1 つ上のフォルダーで `cobc -E -I lib main/T.cbl` を実行したところ、`T.cbl` の横のコピーブックは見つからず、カレント フォルダーのものが見つかりました。
- ガイドは "the folder in which the program being compiled resides" としています：OpenCOBOL 1.1 Programmers Guide の 7.1.8、GnuCOBOL Programmer's Guide 3.1 の 10.1.4 "Locating Copybooks"。

### COBCPY と COPYPATH

**Micro Focus と GnuCOBOL は、コピーブックのパスの後に COBCPY のフォルダーを探します。Cobaltite は、与えられた COBCPY（`--cobcpy`、または `cobaltite.toml` の `[copybooks]` の `cobcpy`）だけを使い、自分の環境変数は読みません。** UNIX の Micro Focus では、`cobopt` または `COBOPT` の行 `set COBCPY=…` がこれらより優先し、フォルダーが違うときは警告が出ます（Server Express 4.0 SP2 の cycobc 10.2.2.1.2、[options.md](options.md)）。ほかの方言は探しません。そのコンパイラが COBCPY を読まないためです。

- `--cobcpy <folders>` は COBCPY と同じ形の値を取り、Cobaltite を実行するコンピューターの `PATH` と同じ区切り（UNIX は `:`、Windows は `;`）で分けます。複数回指定でき、フォルダーは順序を保ちます。相対フォルダーと空のフォルダーは、コンパイラのカレント フォルダーからです。
- `[copybooks]` の `cobcpy = ["copy", ""]`：プロジェクトのフォルダーからの相対パスです。`""` はそのフォルダー、つまりそこでのコンパイラのカレント フォルダーです。存在しないフォルダーも、コンパイラと同じように探します。
- COBCPY の空のフォルダーはカレント フォルダーです："COBCPY=/home/group/sharedcopy::mydir/mycpy" は 2 番目にカレント フォルダーを探します（Server Express 4.0 SP2 の cyaenv）。

**Micro Focus：フォルダーの順序はバージョンによります。** 各版の「コピーブックの検索順序」（HHBUCHCOMP0D）がフォルダーを挙げています：

| バージョン | 順序 |
| --- | --- |
| 4.0 から 11.0（と最新の `MF`） | ライブラリまたはメイン ソース プログラムのフォルダー、コピーブックのパス、COBCPY のフォルダー（「指定順」）（Visual COBOL と Enterprise Developer 4.0 から 11.0 の HHBUCHCOMP0D） |
| 2.1 から 3.0 | まずコピーブックのパス、次にライブラリまたはメイン ソース プログラムのフォルダー、次に COBCPY（Enterprise Developer 2.1、2.2、2.2 Update 1 と 2、2.3、2.3 Update 1 と 2、3.0、Visual COBOL 2.3 Update 2 と 3.0 の HHBUCHCOMP0D） |
| 2.1 より前 | ライブラリのフォルダー、またはメイン ソース プログラムのフォルダー、次に COBCPY（Server Express 4.0 SP2 のコンパイラの章の 6.6.1「検索順序」）。コピーブックのパスと COBCPY のどちらが先かを書いたページはありません：2 つの順序で別のファイルになるコピーブックは、両方を示して拒否します |

- コピーブックのパスは `-I` とプロジェクトの `paths` で、IDE のプロジェクトのコピーブック パスに当たります。
- `COPY X OF LIB` のライブラリは COBCPY の各フォルダーの下のフォルダーではありません：COBCPY が `/dir2` のとき、`COPY f1 IN dir1` は `dir1/f1`、次に `/dir2/f1` を探します（同じ章の表 6-1）。
- 後から `DIALECT"MF"` を指定しても `COPYSEARCH` はそのままです。`DIALECT"RM"` が設定したものも同じです。その一覧にこの指令がないためです（HRCDRHCDIRB7、HRCDRHCDIR0X。[根拠](../../evidence/micro-focus.md#mf-dialect-mf-leaves)）。
- `COPYSEARCH"RM"` では COBCPY を探しません：カレント フォルダーだけを探し、`"RM-EXPANDED"` は「RM と同じ」で COBCPY を加えます（GUID-FBE3DF53）。`"RM-EXPANDED"` ではカレント フォルダーが最初です。コピーブックのパスと COBCPY のどちらが先かはそのページに書かれていないため、2 つの順序で別のファイルになるコピーブックは拒否します。
- OpenESQL の `EXEC SQL INCLUDE` は `COPY` と同じように探し、COBCPY も探します（HRDBRHESQL0J）。Pro\*COBOL のものは COBCPY を探しません。

**Micro Focus：名前にフォルダーを含むコピーブック（`COPY "sub/book.cpy"`）は、Object COBOL 4.1 から、そのフォルダーだけを探します。** コピーブックのパスも COBCPY も探しません。それより前（`MF:COBOL-3.2` とレベル 1 から 9）では、そのフォルダーの次にこれらを探します。

- 2.1 から 11.0 と、バージョンなしの `MF`：どの版の「コピーブックの検索順序」（HHBUCHCOMP0D）にもそう書かれています。
- Object COBOL 4.1 と Server Express 1.0 から 5.0：コンパイラは "only looks for the file in the directory specified in the COPY filename" で、COBCPY は無効です（Compiler の章 cycomp の "Search Sequence" と "COBCPY Environment Variable"）。ここにある Net Express のページには書かれていないため、一致している前後の製品に合わせます。
- COBOL for UNIX（HP MPE/iX 5.0）、それより前のバージョン用：ファイルが "a path-name incorporated in the file-name" になければ、COBCPY のフォルダーも探します（system-reference-1-45）。コピーブックのパスは、フォルダーのない名前と同じように有効です。コピーブックのパスと COBCPY に別のファイルがあれば、その `COPY` を拒否します。
- 拡張子があればそのファイルです。なければ `COPYEXT` の拡張子を試します。フォルダーのピリオド（`"../copy/book"`）は拡張子ではありません。
- フォルダーは、コンパイラのカレント フォルダー、またはメイン ソース プログラムのフォルダーからの相対です。後者は、`COPY` にライブラリがないときにライブラリの代わりになります（同じ章の 6.6）。両方に別のファイルがあれば、両方を示してその `COPY` を拒否します。`COPYSEARCH"RM"` と `"RM-EXPANDED"` ではカレント フォルダーだけです。ライブラリがあれば、その下のフォルダーです。
- Object COBOL 4.1 からは、コピーブックのパスか COBCPY にしかなければ使わず、メッセージがそのファイルを示します。
- Windows では `/` と `\` がフォルダーを区切り、UNIX では `/` だけです。
- テスト `micro_focus_copybook_names_with_folders_hhbuchcomp0d` と `micro_focus_names_with_folders_and_cobcpy_hhbuchcomp0d`。[検索の記録](../../evidence/micro-focus.md#mf-copy-names-with-folders)。

**2.3 Update 2 からは、COPYPATH が COBCPY の代わりにフォルダーを挙げます**（各バージョンの HRCDRHCDIRCQ）：「この指令を使用すると、コンパイラは COBCPY 環境変数の検索を行いません」。

- セミコロンは、どのバージョンのどのプラットフォームでもフォルダーを区切ります（HRCDRHCDIRCQ、9.0 の mqm1743705986778_1）。空白を含むフォルダーは引用符で囲みます：`COPYPATH"cpy;'/u/my copy'"`。相対フォルダーはコンパイラのカレント フォルダーからです。
- UNIX（規則の `platform` による）では、10.0 以降とバージョンのないときに、コロンもフォルダーを区切ります（10.0 の avm1743378378012_1、11.0 と 12.0 の mtq1742953117195_1）。
  - それ以外のときと、規則がプラットフォームを示さないときは、リストの中のコロンを拒否します。`;` を書き、名前にコロンのあるフォルダーは引用符で囲んでください。
  - ドライブは分けません。`C:\copy` と `C:/copy` はすべてのプラットフォームで、`C:copy` は Windows でだけそうです。UNIX で `:/` の前が 1 文字のフォルダーなら、`./c:/u` と書いてください。
- ソースの外でだけ指定できます（`--directives`、`[source]` の `directives`、`cobol.dir`、`directives.mf`）：そのページは「$SET: なし」なので、`$SET COPYPATH` は拒否します。
- 2.3 Update 1 までは、そのページによれば Visual Studio の .NET プログラム用で、UNIX と Windows のアンマネージ コードでは「無効」です：そこでは何も変えず、COBCPY が有効です。リストの環境変数も空のフォルダーも拒否しません。
- `COPYPATH($COBCPY)` はどの版も既定値として書いている形で、COBCPY のフォルダーとして扱います（COPYPATH がないのと同じ）。
- 2.3 Update 2 から、そのページを示して拒否するもの：ほかの環境変数を含むフォルダー（「環境変数はこの指令のパラメーターとして指定できません」）、リストの空のフォルダー（ページに説明がありません）、リストのない `COPYPATH`（構文が許しません）。
- NOCOPYPATH：そのときコンパイラが COBCPY をまた探すのか、どのフォルダーも探さないのか、ページに書かれていません。2 つの読み方で別のファイルになるコピーブックは拒否します。

**11.0 から（およびバージョンのない場合）、COPYDIR のフォルダーは COPYPATH のフォルダーより先に探します**（nge1742953117033）。`COPYDIR"folder"` は 1 つにつき 1 つのフォルダーを指定順に一覧へ加え、NOCOPYDIR は一覧を空にします。

- 一覧の後に、COPYPATH のフォルダー、COPYPATH がなければ COBCPY のフォルダーも探します（"in addition to those specified by the COPYPATH directive, with the list of COPYDIR directories being searched first"、mtq1742953117195）。
- `$SET COPYDIR"folder"` はソースのどこにでも書け、その後の `COPY` 文に有効です（"$SET: Any"）。ほかの指令と同じく、ソースの外でも指定できます。
- 相対フォルダーは、COPYPATH と同じくコンパイラのカレント フォルダーからです。空白を含むフォルダーは指令の引用符の中に書きます：`COPYDIR"/u/my copy"`。存在しないフォルダーは飛ばします。
- フォルダーの付いた名前は、ほかの一覧のフォルダーと同じく、ここでは探しません（HHBUCHCOMP0D）。
- OpenESQL の `EXEC SQL INCLUDE` は `COPY` と同じようにここを探します（HRDBRHESQL0J）。Pro\*COBOL のものは探しません。

COPYDIR とほかのフォルダーの順序を書いたページはありません（[調査記録](../../../evidence/micro-focus.md#mf-copydir)）。その答えで結果が変わる `COPY` は拒否し、メッセージが両方のファイルを示します。

| 書かれていないこと | 受け入れる場合 | 拒否する場合 |
| --- | --- | --- |
| 一覧がプログラムのフォルダーとコピーブックのパスより先か、COPYPATH と COBCPY より先なだけか | 片方にしかない、または同じファイルである | 別のファイルがある |
| `COPY X OF LIB` のライブラリが COPYDIR の各フォルダーの下のフォルダーか | COPYDIR のフォルダーに `X` も `LIB/X` もない、またはどちらの場合も同じファイルである | ここにあり、どちらの場合も同じファイルとはならない |
| カレント フォルダーを探す `COPYSEARCH"RM"` がここも探すか | COPYDIR のフォルダーにない、または同じファイルである | ここにあり、カレント フォルダーにはないか別のファイルがある |

指令の位置で拒否するもの：フォルダーの中の `$`（環境変数を書けるかどうかがページに書かれていません）、複数のフォルダー（`COPYDIR"a;b"`。"Specifies a single directory" のため）、フォルダーなし（`COPYDIR""`）、11.0 より前の COPYDIR と NOCOPYDIR（その版にはありません）。

**GnuCOBOL：カレント フォルダー、順に `-I`、次に順に COBCPY。** 1 つのフォルダーですべての拡張子を試してから次へ進みます。ライブラリがあれば、COBCPY の各フォルダーの下のフォルダーでもあります。

- cobc 3.2.0、Windows（COBCPY は `;` 区切り）と Linux（`:` 区切り）：`COBCPY=cpy cobc -E -I inc main/T.cbl` は `cpy/X.cpy` ではなく `inc/X.cpy` を取りました。`COBCPY=cpy2;cpy` は `cpy2/X.cpy`、`COBCPY=cpy` での `COPY X OF L` は `cpy/L/X.cpy` を取りました。

**拡張子。** 拡張子のない名前について、各方言は次の順に試します：

- GnuCOBOL：名前そのもの、次にプロジェクトの `[copybooks] extensions` で設定した拡張子（`-ext` の拡張子）、それから `.CPY`、`.CBL`、`.COB`、`.cpy`、`.cbl`、`.cob`。1 つのフォルダーですべて試してから次のフォルダーに進み、ほかの拡張子は取りません。
- IBM：語では `.cpy`、`.CPY`、`.cbl`、`.CBL`、`.cob`、`.COB`、最後に名前そのもの。1 つのフォルダーですべて試してから次のフォルダーに進み、ほかの拡張子は取りません。リテラルはファイル名そのもので、拡張子は試しません（下の "IBM：コピーブックの名前" を参照）。
- Micro Focus：`COPYEXT` の拡張子（HRCDRHCDIR27）。既定では Windows では `cbl,CPY`、UNIX では `,cbl,cpy`。
- その他の方言：書かれたとおりの名前、次にコピーブックの任意の拡張子。

`extensions` を設定しないプロジェクトでは、コピーブックの拡張子は `cpy` と `copy` ですが、`-ext` にはなりません：GnuCOBOL は `X.copy` を取りません。

GnuCOBOL の順序がガイドと異なる点は、cobc 3.2 の実際の動作に従います：

- cobc 3.2.0、Linux と Windows：`T.cbl` のあるフォルダーで `cobc -E [-ext inc] -I ../lib T.cbl` を実行し、コピーブックはそのフォルダーと `../lib` に置きました。
- ガイドは同じ拡張子を同じ順序で挙げますが、名前そのものを最後に置きます：OpenCOBOL 1.1 Programmers Guide の 7.1.8 "Locating Copybooks at Compilation Time"、GnuCOBOL Programmer's Guide 3.1 の 10.1.4 "Locating Copybooks"。
- `-ext` については "Add default file extension" とだけ書いています（GnuCOBOL 3.2 マニュアルの 2.1.8）。
- Linux でも cobc 3.2.0 はガイドと同じく `.CPY` を `.cpy` より先に試しました。

**名前の大文字と小文字。** GnuCOBOL、Micro Focus と IBM はコピーブックの名前とファイル名を、Cobaltite を実行するコンピューターではなく、規則のプラットフォーム（`platform`、[semantic-rules.md](../../execution/semantic-rules.md) を参照）によって比べます。

- `platform = "unix"`：名前全体を大文字と小文字を区別して比べます。拡張子と `COPY x OF lib` のライブラリ名も同じです。GnuCOBOL では `COPY x` は `X.cpy` を見つけません。Micro Focus では `COPYEXT` に挙げない限り `COPY X` は `X.CPY` を見つけません。
- Micro Focus と IBM は、比べる前に語を大文字に変換します。リテラルは変換しません（下の「FOLD-COPY-NAME」と「IBM」を参照）。
- `platform = "windows"`：大文字と小文字を区別しません。そこのファイル システムと同じで、ライブラリ名も同様です。
- プラットフォームなし：両方の比べ方が同じファイルを見つける必要があり、異なればその `COPY` はエラーで、メッセージは両方を示します。フォルダーが `SUB` なら `COPY x OF "sub"` は Windows でもエラーなので、プラットフォームを設定してください。
- コピーブックの名前の中のフォルダー（`COPY "sub/x"`）と、IBM の環境変数が与えるパスは、ライブラリ名と同じように比べます。
- その他の方言は名前を大文字と小文字を区別せずに比べます。

IBM は z/OS UNIX シェルについて自らこう述べています："Because UNIX is case sensitive, if your file-name is lowercase or mixed case, you must specify it as a literal"（Enterprise COBOL 6.4 Programming Guide の 440 ページ）。

GnuCOBOL の根拠：

- cobc 3.2.0、Linux、`X.cpy`、`y.cpy`、`Z.CPY`、`z.cpy` のあるフォルダーで `cobc -E T.cbl` を実行したところ、`COPY x` と `COPY Y` は見つからず、`COPY z` は `z.cpy` を取りました。

Micro Focus の根拠：

- COPYEXT は、メインフレームから移行したプログラムでは "both upper and lower case extensions" を設定すると述べ、"(UNIX only)" としています（Visual COBOL 11.0 の HRCDRHCDIR27）。UNIX では名前を大文字と小文字を区別して比べます。
- UNIX での既定は `,cbl,cpy` で、小文字の拡張子です（HRCDRHCDIR27；Server Express 4.0 SP2 の cyadir）。
- ライブラリ名：FOLD-COPY-NAME はライブラリ名も変換します（Visual COBOL 11.0 の HRCDRHCDIR3G）。指定しなければ、大文字と小文字を区別するファイル システムでは、リテラルはフォルダー名と一致する必要があります。

**FOLD-COPY-NAME。** Micro Focus では、`FOLD-COPY-NAME"UPPER"` または `"LOWER"` が、コピーブックとそのライブラリの名前を、単語でもリテラルでも、探す前にその大文字と小文字に変換します。既定は `NOFOLD-COPY-NAME` です（Visual COBOL 11.0 の HRCDRHCDIR3G；Server Express 4.0 SP2 の cyadir）。

**`NOFOLD-COPY-NAME` では、引用符のない名前は大文字に変換し、リテラルは書かれたとおりに使います。** そのため UNIX では、`COPY book` は `BOOK` を、`COPY x OF lib` はフォルダー `LIB` の `X` を探します。小文字のファイルには `COPY "book"` と書くか、`FOLDCOPYNAME"LOWER"` を設定してください。コピーブックが見つからないときのメッセージもそう伝えます。

- "If NOFOLDCOPYNAME is set, text-names and unquoted external-file-name-literals are converted to upper case"：Visual COBOL 11.0 と 12.0 の英語版の COPY 文。
- それより前の版（COBOL for UNIX（HP MPE/iX 5.0）から Visual COBOL 7.0）と、2.1 から 11.0 の日本語版では「常に」変換します（HRLHLHCOMP02）。
- Visual COBOL 9.0 からは FOLD-COPY-NAME のページにも書かれています：NOFOLDCOPYNAME では "text-names and unquoted literal copy names are converted to upper case, and quoted literal copy names are left unchanged"（9.0 blf1743706002736、10.0 zbf1743378393214、11.0 と 12.0 kig1742953131879）。
- 引用符で囲んでいないライブラリ名は、どの版でも「常に」大文字に変換します。
- テスト `micro_focus_words_of_copy_in_upper_case_hrlhlhcomp02`；[検索記録](../../evidence/micro-focus.md#mf-copy-words-upper-case)。

- ハイフンなしの `FOLDCOPYNAME` も使えます。
- 値が必要です：`FOLDCOPYNAME` だけ、またはほかの値は拒否します。`FOLDCALLNAME` も同じです（HRCDRHCDIR3G と HRCDRHCDIR3F の構文）。テスト `foldcopyname_from_every_place_hrcdrhcdir3g` と `each_directive_of_the_list`。
- メインフレーム方言の `DIALECT` は `FOLDCOPYNAME"UPPER"` を設定し、`DIALECT"MF"` は `NOFOLDCOPYNAME` を設定します（HRCDRHCDIRB0 以降；HRCDRHCDIRB7）。
- `DIALECT"ACU"`（GUID-04C1CFF2）と `DIALECT"RM"`（GUID-FFB75D4D）の一覧にはどちらもないため、先に設定した `FOLDCOPYNAME` がそのまま残ります。テスト `micro_focus_fold_copy_name`。

**IBM：コピーブックの名前。** IBM は z/OS UNIX シェルと同じくコピーブックを探します：語は大文字に変換し、リテラルは書かれたとおりです。

- "User-defined words are folded to uppercase. Literals are not folded."
- リテラルは "is used directly: as a file-name, a relative path name, or an absolute path name" なので、`COPY "MyInc"` はファイル `MyInc` だけを探します。
- 語に "an environment variable of that name is defined" なら、その値をファイル名とし、拡張子は試しません。ライブラリがあれば両者をつなげて `MYLIB/値` とします。
- それ以外の語は "searched for under the following names, in this order"：`.cpy`、`.CPY`、`.cbl`、`.CBL`、`.cob`、`.COB`、最後に名前そのもの。プロジェクトのコピーブックの拡張子は数えません：`COPY X` は `X.copy` や `X.inc` を取りません。
- 出典：Enterprise COBOL 6.4 Programming Guide の 440 ページ "Compiling in the z/OS UNIX shell" の COPY 文、および 283 ページの "text-name"。その Language Reference の "Copy member search order" は、これらの名前を "a z/OS UNIX directory" で試すので、1 つのフォルダーを終えてから次に進みます。

**ライブラリ。** IBM では、`COPY X OF LIB`（または `IN LIB`）のライブラリは z/OS UNIX シェルと同じくフォルダーを示し、探すのはそのフォルダーだけです。フォルダーを示さなければ、その `COPY` はエラーです。

- 語は環境変数で、変数名は大文字です。その値はライブラリのフォルダーで、複数なら `PATH` と同じように区切ります（`:`、Windows では `;`）。
- リテラル `COPY X OF "lib"` はそのフォルダー自体で、カレント フォルダーからの相対パスです。
- コピーブックのパスは探しません：それは "COPY statements in which you have not coded an explicit library-name" のためのものです。
- 変数が設定されていなければエラーです："If the environment variable is not set, an error occurs"。
- 出典：Enterprise COBOL 6.4 Programming Guide の 440 ページ "Compiling in the z/OS UNIX shell" の COPY 文、および 283 ページの "library-name"。

その他の方言では、ライブラリは探す各フォルダーの下にある同じ名前のフォルダーです。
