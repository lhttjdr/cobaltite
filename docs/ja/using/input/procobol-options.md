# Pro*COBOL のオプション

[English](../../../using/input/procobol-options.md) · [简体中文](../../../zh/using/input/procobol-options.md) · 日本語

この文書は英語版 [`docs/using/input/procobol-options.md`](../../../using/input/procobol-options.md) の翻訳です。正式なのは英語版です。

[プログラムの入力の記述](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

プログラムの動作を変える Pro*COBOL のオプションは、そのコマンド行と同じ形で指定します：`--precompiler-option MODE=ANSI`（繰り返し可）、または `cobaltite.toml` の `[source]` か `[[override]]` に `precompiler-options = ["MODE=ANSI"]`。どちらも `sql = "oracle"` のときだけです。そこの `pro-cobol = "8.0.5"` も同じで、`--strict` が SQL を検査するバージョンを選びます（`--sql oracle:8.0.5`、[compatibility.md](../../dialects/compatibility/README.md#プリコンパイラ) を参照）。コマンド行のものはプロジェクトのものの後に来ます。Pro\*COBOL の構成ファイルのオプションは、そのどちらよりも下のレベルです（[構成ファイル](#procobol-configuration-files)）。MODE は Table 14-1 のオプションを設定しますが、同じレベルかそれより後のレベルで指定されたものはそちらが優先されます（Pro\*COBOL Programmer's Guide 10.2、14-3）。何も指定しなければ MODE=ORACLE のとおりです。

`cobaltite.toml` でも、コマンド行と同じように `sql` にバージョンを書けます：`sql = "oracle:19"` は `sql = "oracle"` と `pro-cobol = "19"` を合わせたもので、`[source]` でも `[[override]]` でも使えます。

- バージョンは `--sql oracle:V` と同じです。それ以外は、使えるバージョンの一覧とともに拒否します。
- 隣の `pro-cobol` が別のバージョンなら、両者が食い違うので拒否します。
- 記述の `[database]` にある `kind = "oracle:23"` は別物で、サーバーのメジャーバージョンです。CONNECT がそれを検査します（[Pro\*COBOL のデータベース](databases.md#procobol-のデータベース) を参照）。

| オプション | 変わること |
|---|---|
| `MODE` | ORACLE、ANSI、ANSI14 または ANSI13（ISO、ISO14、ISO13 も可）。ほかのオプションを設定します（Table 14-1）。ANSI と ANSI14 では、状態変数が `SQLCODE`、`SQLSTATE`、SQLCA のどれになるかは、どれをどこで宣言したかにより Table 8-5（8-28）のとおりです。そこでサポートされない組み合わせは拒否されます。ANSI では、開いているカーソルは再び開かれず（5-11）、標識変数なしでテキストが切り詰められてもエラーになりません（5-5）。ANSI と ISO では、問合せでない準備済みの文を COMMIT や ROLLBACK のたびに準備し直す必要があり、そうしないとその EXECUTE でプログラムが止まります（[PREPARE](databases.md#prepare)、`USQ127`）。 |
| `CLOSE_ON_COMMIT` | YES：COMMIT と ROLLBACK が WITH HOLD のないカーソルをすべて閉じます（5-11、14-11）。 |
| `CWH_SQL99` | 11.2 からです。既定の YES では ROLLBACK が WITH HOLD のカーソルも閉じます。NO では 11.2 より前のすべてのリリースと同じく開いたままです（Programmer's Guide 11.2、What's New xxvii、E-18；26、Table 14-2、E.14）。COMMIT は変わりません。それより前のリリースでは拒否し、「command-line option」であるため（11.2、E-18）`EXEC ORACLE OPTION` でも拒否します。テスト `cwh_sql99_values`、`cwh_sql99_rollback_closes_held_cursor`。 |
| `DECLARE_SECTION` | YES：Declare Section の中の項目だけがホスト変数になります（2-15、14-13）。そのため SQL 文の名前はそれらの中だけで探します：Declare Section の外にある同じ名前の項目は、名前をあいまいにせず、ネストしたプログラムで外側のプログラムの GLOBAL 項目を隠すこともありません（2-17、2-18）。いくつかのホスト変数が持つ名前は拒否されます。Pro\*COBOL も PCB-00224 "Ambiguously referenced variable" で拒否します：`GROUP.ITEM` と修飾する必要があります（4-17、4-18。8.0.5 から 26 までのどのガイドも同じ）。デフォルトの NO では、すべての項目が対象です。`WHENEVER ... DO CALL` のパラメーターはホスト変数ではないので、YES でも COBOL と同じように探します。 |
| `END_OF_FETCH` | 100 または 1403：行がないときの `SQLCODE`（14-14）。記述の `not-found` が優先されます。 |
| `DYNAMIC`、`TYPE_CODE` | ANSI：ANSI 動的 SQL の記述子のため（10-9）。 |
| `UNSAFE_NULL` | YES：標識変数がないとき、NULL はホスト変数をそのままにし、その内容は以後不明になります（5-4、14-30）。プログラムは続行し、それを見るところで止まります。PICX=VARCHAR2 でも同じです。問い合わせで列に `NVL` を使うか、標識変数を付けてください。MODE=ORACLE のときだけです。 |
| `VARCHAR` | YES：レベル 49 の 2 項目からなる集団項目は VARCHAR です。既定の NO では 2 つのホスト変数です（4-21、14-31）。 |
| `ASSUME_SQLCODE` | YES：MODE=ANSI または ANSI14 では、`SQLCODE` は Declare Section の外でも状態変数で、宣言が必要です（Table 8-6、8-29）。DECLARE_SECTION=NO とは併用できません（8-28）。 |
| `DBMS` | V7 または V8：標識変数なしでテキストが切り詰められてもエラーになりません（7-4）。標識変数の表がないホスト表でも同じで、各行が切り詰められ、SQLWARN1 が設定されます。リリース 8.0 では ORA-01406 で止まりますが（8.0.5、10-6）、未対応なので拒否します。 |
| `PICX` | 既定の CHARF は `PIC X` のホスト変数を末尾の空白ごと送り（空白だけのものも同じ）、データベースへはデータ項目と同じ大きさの CHAR として送ります。Oracle は CHAR とは空白を補って比較し、VARCHAR2 とは補わずに比較します。ホスト表の要素も同じで、それぞれその大きさの CHAR として送られ、PL/SQL ブロックは要素がそのバイト数の CHAR の表として受け取ります（6-11、Table 6-1、19c、6.6 GUID-F737A34F）。CONNECT のユーザー名とパスワードは末尾の空白なしです。PL/SQL ブロックはスカラーもデータ項目のバイト数の CHAR として受け取り（19c、4.1.2.2 GUID-C6E97CC3）、ブロックがそれより長い値を与えるときは `USQ051` です（[マニュアルが定めていない動作](../../unspecified-behaviour.md#exec-sql-の点)）。Java もブロックの中の CHAR に入れますが、CALL が値を与えうるスカラーは拒否します（まだ）。VARCHAR2 は末尾の空白を取り除いて VARCHAR2 として送るので、空白だけのものは空のテキストになり、Oracle は NULL とします。VARCHAR2 では、`EXEC SQL VAR ... IS CHAR` は VARCHAR2（1）になり、末尾の空白を取り除きます。ANSI 動的 SQL での PIC X の型コードは 1 です（4-23、4-37、14-25）。ANSI 記述子の TYPE と SQLDA の BNDDVTYP は、PICX にかかわらずその値の送り方を決めます。VARCHAR2（1）は空白を取り除き、LONG（8）と CHARF（96）は残し、CHARF は CHAR として送られます（10-3、Table 11-2 on 11-12、`descriptor_texts_1_8_96_and_their_blanks_4_23`、tests/oracle `ansicharf`）。Java は CHAR を setFixedCHAR でバインドし、バイトをそのまま送るところ（AL32UTF8 のデータベースで正しい UTF-8 でないバイトに使う setCHAR、または JA16SJIS のデータベースでの RAW）では文の中で `CHAR(n BYTE)` にキャストして同じく空白を補って比較させ、そこで CHAR の 2000 バイトを超えるものと、JA16SJIS の第 1 バイトだけで終わるもの（Oracle Free 23.26.4 はそのキャストでそれを捨てます）は拒否します（tests/oracle `samecharset-charf`、tests/oracle-sjis `charf-82a0`、`invalid-82`、`invalid-4182`）。どちらでも、回答は末尾の空白を除いた値で照合されます。 |
| `SELECT_ERROR` | NO：`SELECT ... INTO` が受け取れるより多くの行を見つけてもエラーになりません。ORDER BY があれば先頭の行を取り、なければどの行かは分からないので、回答には実際に得る行を書きます（14-27）。 |
| `COMMON_PARSER` | YES：コロンのないホスト変数は拒否されます（Programmer's Guide 11.2、14-33）。そこにあるほかの制限は、データベースにつながるプリコンパイラのもので、ここにはありません。 |
| `DEFINE` | `EXEC ORACLE IFDEF` の記号（2-18、14-14）で、`--define` と同じです。 |
| `NESTED` | NO：`EXEC SQL INCLUDE` による SQLCA、ORACA、SQLDA は GLOBAL になりません（2-17、14-23）。上を参照。 |
| `ORACA` | YES：ORACA が埋められます（8-17）。上を参照。`EXEC ORACLE OPTION` にも書けます。 |
| `THREADS` | YES：`ENABLE THREADS` を使え、各実行文は実行時コンテキストの `CONTEXT USE` の後になければなりません（12-5、14-29）。MODE のマイクロ・オプションではなく、デフォルトは NO です。 |
| `MEMFORPREFETCH` | OPEN が行を先に取り出すためのメモリーで、単一行の FETCH を速くするものです。既定値はありません（Programmer's Guide 12.2、14-35、14-36）。どの文が行のエラーを受けるかが変わり、0 以外の値ではそれが点 `USQ121` です（[先読みする行](databases.md#先読みする行)）。`EXEC ORACLE OPTION` にも書けます。12.1 からのオプションなので、それより前のリリース（`--sql oracle:11.2`）では拒否します。値は 0 から 4294967294 です（12.1 から 26 のオプションの表）。最後のものだけが有効です（26、14.3.1）。 |
| `PREFETCH` | 単一行の FETCH のために OPEN が先に取り出す行の数で、サーバーとの往復を減らします。既定値は 1 です（10.2、5-13、14-26；26、14.8.50）。得られる行は同じですが、行のエラーはその行を含むまとまりを取り出す文で出ます。`FOR UPDATE` カーソルでは先読みしません（[先読みする行](databases.md#先読みする行)）。`EXEC ORACLE OPTION` にも書け、そこから先で有効です。8.1.3 で入ったため（Programmer's Guide 9.2、xli；8.1.5、A-2）、8.0.5 と 1.8 では拒否します。値は 0 から 9999 です（8.1.5、5-20；10.2、5-13）。11.1 以降はスクロール可能カーソルの下の 2 つ目の節が 0 から 65535 とし（11.1、5-16；26、5.6.3）、1 つ目の節の 9999（11.1、5-13；26、5.5.9）と食い違います。オプションのページはどのガイドでも範囲を示さないため、10000 から 65535 は拒否します（テスト `prefetch_ranges_by_release`）。リリースがまだわからない `PREPROCESS(cobsql)` でも、どのリリースも拒否するため拒否します。最後のものだけが有効です（26、14.3.1）。 |
| `FORMAT`、`IRECLEN`、`ORECLEN` | Pro\*COBOL がソースの行を読む方法で、Cobaltite がそれを読む形式と一致しなければなりません。[COMP5 と FORMAT](#comp5-と-format) を参照してください。`EXEC ORACLE OPTION` には書けません。FORMAT=TERMINAL は拒否します。 |
| `COMP5` | YES は、ホスト変数になりうる COMP、COMP-4、BINARY の項目を COMP-5 にします。NO は拒否します。[COMP5](#procobol-comp5) を参照してください。`EXEC ORACLE OPTION` には書けません。 |

UNSAFE_NULL=NO（デフォルト）のとき、標識変数のない NULL は文を SQLCODE -1405、SQLSTATE 22002 で終わらせます（14-30、7-4、7-7）。そのとき SQLERRMC には、`pro-cobol` のリリースの Oracle Database Error Messages にある ORA-01405 のテキストが入ります：8.0.5 から 19 では `ORA-01405: fetched column value is NULL`（8.0.5、15-112；19、72-58；10.1 から 11.2 のマニュアルにはこの項目がなく、その前後のマニュアルは一致しています）、26 では `ORA-01405: The fetched column returned a NULL value.`（その error help のページ）。1.8、20、21、23 では、このテキストは不明で、プログラムは SQLERRM を参照するところで終わります：1.8、20、23 のこのマニュアルはここになく、21 のもの（72-59）は 21c の error help のページと食い違うためです。SQLERRD(3) も不明です。失敗した文の後では未定義で、ホスト表についてはマニュアルが NULL の行を数えるかどうかを述べていないためです（8-9）。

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
- ソースの `EXEC ORACLE OPTION` には、ページに「Cannot be entered inline」とないオプションを、何もしない場合に書けます（26、14.8）。ORACA と SELECT_ERROR はその位置で従います。ソースでその後にある文に、後のプログラムも含めて、次の指定まで効きます（26、14.6；10.2、14-6、14-7、14-27。テスト `select_error_inline_14_27`、`PST046`）。DEFINE と空でない INCLUDE はそこでは拒否します。
- メッセージは USERID をパスワードなしで示します。

| オプション | 受け付ける値 | 拒否とその理由 | 26、14.8 |
|---|---|---|---|
| `ERRORS`、`HOLD_CURSOR`、`LTYPE`、`MAXLITERAL`、`MAXOPENCURSORS`、`SQLCHECK`、`XREF` | それぞれのページの値：YES か NO、LTYPE は LONG、SHORT、NONE、MAXLITERAL と MAXOPENCURSORS は整数で、範囲はページにないので検査しない、SQLCHECK は SEMANTICS、FULL、SYNTAX、LIMITED で、1.8 と 8.0.5 は NONE も | ほかの値（19c、14.7、テスト `values_of_the_options_which_do_nothing`）。プログラム中で最初の EXEC SQL 文の後、または 2 回目の MAXLITERAL は厳格モードが報告する（[SQLCHECK](sql.md#procobol-の-sqlcheck)） | .16、.20、.29、.31、.32、.54、.60 |
| `RELEASE_CURSOR` | YES か NO。インラインでも指定できる。YES では、準備済みの文は実行のたびに `PREPARE` し直す必要がある。し直さずにもう一度実行すると `USQ129` で、既定では拒否する（[PREPARE](databases.md#prepare)）。ほかの動作は変わらない | ほかの値 | .51 |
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
| `CONFIG` | ファイル名。中のオプションを読みます（[後述](#procobol-configuration-files)）。最後のものが有効 | インラインと構成ファイルの中："Can be entered only on the command line"、"You cannot nest configuration files"；読めないファイル | .8 |

テスト：`listing_and_output_options_do_nothing`、`options_which_only_check_or_speed`、`default_values_accepted_others_refused`、`outline_and_plan_options`、`options_by_release`、`unknown_option_reason_names_its_page`（crates/cobaltite-rules/src/oracle.rs）と `inline_options_by_table_14_2`（sql/cases.rs。Java も実行します）。

<a id="procobol-mode-ansi14"></a>

CLOSE_ON_COMMIT を指定しない MODE=ANSI14 または ISO14 では、COMMIT と ROLLBACK がすべてのカーソルを閉じるのか（26 の 3.6 と 3.7、10.2 の 3-11 と 3-12）、FOR UPDATE と CURRENT OF のカーソルだけを閉じるのか（Table 14-1）、ページどうしが食い違います。そのようなカーソルの次の OPEN、FETCH または CLOSE は `USQ080` で、既定では拒否します（[マニュアルが定めていない動作](../../unspecified-behaviour.md#exec-sql-の点)）。CLOSE_ON_COMMIT=YES か NO を指定するか、閉じたものとして扱う `USQ080=unguaranteed` を受け入れてください。テスト：`cursor_after_commit_with_mode_ansi14_usq080`（sql/cases.rs と oracle.rs）。

<a id="procobol-configuration-files"></a>

## 構成ファイル

Pro\*COBOL のシステム構成ファイルと、CONFIG= が指すファイルのオプションを読みます。Pro\*COBOL のオプションを取るすべてのコマンドとプロジェクトで有効で、`run` でも Java でも同じです。

オプションはレベルの順に効きます。低いものから順に次のとおりです（Programmer's Guide 26、14.3.1；10.2、14-3）。

1. Pro\*COBOL の既定値
2. システム構成ファイル
3. CONFIG= のファイル
4. `PREPROCESS(cobsql)` の END-C と ENDP の間のオプション、次に `precompiler-options`、次に `--precompiler-option`
5. `EXEC ORACLE OPTION`

高いレベルの MODE は、MODE が設定するオプションの低いレベルでの指定に優先します。ファイルに END_OF_FETCH=1403、コマンド行に MODE=ANSI があれば 100 です（26、14.3.2）。

| リリース | ORACLE_HOME の下のシステム構成ファイル | ページ |
|---|---|---|
| 8.0 以降 | `precomp/admin/pcbcfg.cfg` | 26、14.4.3；Getting Started for Windows 10.2、2-2 |
| 1.8 | `procob/pcccob.cfg`、Windows では `precomp\admin\pcccob.cfg` | Precompilers 1.8、Table 6-2；Getting Started for Windows 10.2、2-2 |

- ORACLE_HOME は環境変数の値です。これがないとき、またはファイルがないときは、何も加えず、何も報告しません。システム構成ファイルを使わないときは、ORACLE_HOME を未設定にしてください。
- CONFIG= の相対ファイル名はカレント フォルダーを、プロジェクトではそのフォルダーを基準にします。CONFIG= が複数あれば最後のものが有効で、コマンド行のものはプロジェクトのものに優先します。
- ファイルはソースのエンコーディングで読みます。中の FORMAT=VARIABLE、DEFINE=、INCLUDE= はコマンド行と同じように効きます。
- 1 行に 1 つのオプションを `NAME=VALUE` の形で書きます。等号の前後に空白があってもかまいません。空行は読み飛ばします。
- 編集したファイルは次のコマンドから効きます。`export`、`find`、`analyze` の索引は作り直します。言語サーバーとデスクトップ アプリケーションは、プロジェクトの中の `.cfg` ファイルが変わったときに作り直します。別の場所にあるファイルや拡張子の違うファイルは、プロジェクトで次に何かが変わったときです。
- 次のものは拒否し、ファイルを示します。原因が行にあれば行番号も示します。
  - 読めない CONFIG= のファイルと、そのエンコーディングの文字でないバイト
  - 構成ファイルの中の CONFIG（26、14.4.3）
  - `NAME=VALUE` でない行。そこにコメントを書けるとするガイドはないため、コメントも同じです
  - 1 行の 2 つ目のオプション。"Each record (line) in the file contains one option" とあるためです（26、14.4.3）
  - コマンド行で拒否するオプション。`COMP-5= no` など（[COMP5](#procobol-comp5)）。対処は[こちら](#procobol-oracle-home)
- 調べたもの：[evidence.md](../../evidence/sql.md#procobol-configuration-files)。
- テスト：`levels_by_14_3_1_and_14_3_2`、`system_file_by_release`、`lines_of_a_file`、`refused_option_of_one_of_two_files_14_3_1`（crates/cobaltite-rules/src/oracle_config.rs）、`pro_cobol_configuration_file_14_8_8`、`an_edited_configuration_file_starts_the_index_again_14_8_8`、`system_configuration_file_of_pro_cobol_14_4_3`（crates/cobaltite-project）、`pro_cobol_configuration_files_14_3_1_14_4_3_14_8_8`（apps/cobaltite-cli/tests/input.rs）、`index_key_has_the_configuration_file_of_pro_cobol_14_8_8`（apps/cobaltite-cli/tests/project.rs）。

<a id="procobol-oracle-home"></a>

### ORACLE_HOME が設定されている場合

Cobaltite を実行する環境に ORACLE_HOME が設定され、そこにシステム構成ファイルがあれば、そのオプションは Pro\*COBOL を使うすべてのプログラムに効きます。`--sql oracle` の場合、プロジェクトに `sql = "oracle"` がある場合、`PREPROCESS(cobsql)` の場合です。たとえば、そこに MODE=ANSI があると、行がないときの SQLCODE は 1403 ではなく 100 になります。言語サーバーとデスクトップ アプリケーションでも同じで、起動したときの ORACLE_HOME を使います。`java` と `compile` は、変換するときにオプションを取り込みます。

- **読まれるファイル：** 上の表のファイルが、あれば読まれます。`ls "$ORACLE_HOME/precomp/admin/pcbcfg.cfg"`、PowerShell では `dir "$env:ORACLE_HOME\precomp\admin\pcbcfg.cfg"` で確かめられます。そこから取ったオプションとその行番号は `cobaltite rules` で表示できます：[有効なオプション](#procobol-in-force)。
- **オプションを上書きするには：** `precompiler-options` に書くか、`--precompiler-option MODE=ORACLE` のように `--precompiler-option` で指定します。DEFINE= と INCLUDE= は上書きではなく、ファイルのものに加わります（[2 つのレベルの INCLUDE](#procobol-include-option)）。ファイルに `COMP-5= no` があっても、上のレベルで指定した COMP5=YES が有効です。
- **ファイルを使わないには：** ORACLE_HOME を未設定にします。Oracle のクライアントが ORACLE_HOME を必要とする場合は、このファイルのないクライアントを設定します。空の ORACLE_HOME は未設定とみなします。

例：Windows の Oracle の `pcbcfg.cfg` にはオプション `COMP-5= yes | no` があります（Getting Started for Windows 10.2、A96113-04、2-2）。ここでは `yes` です。

```text
include=C:\oracle\dbhome\precomp\public
COMP-5= yes
```

この例のように `yes` なら、Pro\*COBOL を使うすべてのプログラムの COMP、COMP-4、BINARY の項目は COMP-5 になり、そのバイトはマシンの順に並びます。これは REDEFINES、集団項目の転記、ファイルのレコードに現れるので、Micro Focus の規則では、このファイルのないマシンとは違うバイトになります（[対象の項目と例](#procobol-comp5)）。このとき、SQLCA を別のプログラムに渡すプログラムや、そのバイトを別の形で使うプログラムは拒否します（[設定](#procobol-comp5-sqlca)）。ORACLE_HOME のないマシンで同じ結果を得るには、オプションを自分で指定します。

```powershell
cobaltite run --sql oracle --preprocess --precompiler-option COMP5=YES PROG.cbl
```

`no` なら、どのコマンドも、Pro\*COBOL を使うプログラムを次のメッセージで拒否します。`--project` では、その前にプログラムの名前が付きます。

```text
C:\oracle\dbhome\precomp\admin\pcbcfg.cfg:2: not supported: COMP5=NO of Pro*COBOL (COMP-5=no in pcbcfg.cfg), with which "The precompiler ignores COMP-5 host variables" and "Precompiled files generally do not run on Intel platforms" (Getting Started for Windows 10.2, A96113-04, 2-2), and no manual tells what becomes of such a variable: take the option out, or give COMP5=YES above it, which makes the COMP items COMP-5; without the option, the directive MAKESYN "COMP-5" = "COMP" of the compiler, the workaround of that page, does it too
```

このとき上のように COMP5=YES を指定すると、その行の代わりに有効になります。COMP の項目をソースの宣言のままにするには、その行を除きます。Oracle のプリコンパイラーも同じファイルを読むので、両方を使う場合は元のファイルを変更しないでください。その行を除いたコピー（ここでは `cobaltite.cfg`）を作り、それを指定します。

```text
include=C:\oracle\dbhome\precomp\public
```

```powershell
$env:ORACLE_HOME = ""
cobaltite run --sql oracle --preprocess --precompiler-option CONFIG=cobaltite.cfg PROG.cbl
```

UNIX の場合：

```sh
env -u ORACLE_HOME cobaltite run --sql oracle --preprocess --precompiler-option CONFIG=cobaltite.cfg PROG.cbl
```

`COMP-5= no` について、このページは回避策として Micro Focus の指令 `MAKESYN "COMP-5" = "COMP"` を挙げています。これは「directs the compiler to treat COMP items as if they are COMP-5 items」というものです。COMP5=YES の代わりになるので、上のようにその行を除き、指令をプログラムの前に書いてください。COPY の登録集の項目も含め、すべての COMP の項目に効きます。

```cobol
      $SET MAKESYN "COMP-5" = "COMP"
       IDENTIFICATION DIVISION.
```

プロジェクトでは、このコマンド行オプションの代わりに `[source]` に `precompiler-options = ["CONFIG=cobaltite.cfg"]` と書きます。COMP5=YES も同じリストに `precompiler-options = ["COMP5=YES"]` と書きます。

<a id="procobol-in-force"></a>

### 有効なオプション

`cobaltite rules` に `--sql oracle` を付けると、[方言の規則](../../execution/semantic-rules.md)の後に、Pro\*COBOL のすべてのオプションを、有効な値とその出どころとともに一覧します。`run` のオプションのうち、`--dialect`、`--format`、`--sql`、`--precompiler-option` など、ソースの読み方を指定するものを使えます。`--unspecified` は拒否します。プリコンパイラは `procob ?` で値を表示しますが、出どころは表示しません（Programmer's Guide 26、14.3.3；10.2、14-4）。

```powershell
cobaltite rules --sql oracle --precompiler-option NESTED=NO PROG.cbl
```

```text
Options of Pro*COBOL 26:
ASACC            NO             default
...
COMP5            YES            C:\oracle\dbhome\precomp\admin\pcbcfg.cfg:2
...
END_OF_FETCH     100            MODE=ANSI, C:\oracle\dbhome\precomp\admin\pcbcfg.cfg:3
...
NESTED           NO             --precompiler-option

EXEC ORACLE OPTION in PROG.cbl, from its line on:
MAXOPENCURSORS  20  PROG.cbl:14
```

- **最後の列：** `default`、構成ファイルとその行番号、`cobaltite.toml`、`--precompiler-option`、`PREPROCESS(cobsql)` のいずれかです。その前に `MODE=ANSI, …` があれば、値は MODE によるもので（26、Table 14-1）、後ろは MODE の出どころです。
- **`EXEC ORACLE OPTION`：** 指定したソースにあるものは、ソースの中のその位置から効くため、別に一覧します（26、14.6）。どれを拒否するかは `cobaltite check` が示します。
- **プロジェクトの場合：** `cobaltite rules --project <フォルダー> <ソース>...` は、ソースごとにオプションを一覧します。規則は表示しません。
- CLOSE_ON_COMMIT の値が `USQ080` のとき：MODE=ANSI14 または ISO14 だけを指定した場合、COMMIT がすべてのカーソルを閉じるかどうかについてページどうしが食い違い、`run` はそのようなカーソルの次の文を拒否します（[MODE=ANSI14](#procobol-mode-ansi14)）。CLOSE_ON_COMMIT=YES か NO を指定してください。
- `-` は、値の指定も既定値もないオプションです。USERID の値は `...` と表示します。COMP5 は、既定値を述べたマニュアルがないため、指定したときだけ一覧します。
- 拒否するオプションがあると、コマンドはそのメッセージを出して止まります。
- **JSON：** `--json`（[rules の文書](../json.md#rules-の文書)）。
- テスト：`options_of_pro_cobol_in_force_with_their_sources_14_3_3`（apps/cobaltite-cli/tests/input.rs）、`options_in_force_are_those_taken_14_3_3` と `defaults_by_14_8_and_version`（crates/cobaltite-rules/src/oracle.rs）。

<a id="procobol-include-option"></a>

## INCLUDE：EXEC SQL INCLUDE のフォルダー

INCLUDE= は `EXEC SQL INCLUDE` がメンバーを探すフォルダーを与えます。カレント フォルダーの後、標準ファイルの前です。`COPY` はそこを探しません。COPY はコンパイラのものだからです（Programmer's Guide 19c、14.7.24、GUID-FEDE115B；2.3.3.2、GUID-29FE45D4；26、14.8.24）。

- 順序：カレント フォルダー（プロジェクトではそのフォルダー、それ以外では Cobaltite を実行しているフォルダー）、INCLUDE= のフォルダーを指定順に、登録集のフォルダー（`-I`、プロジェクトのもの）、最後に内蔵の SQLCA、ORACA、SQLDA。"Pro\*COBOL searches first in the current directory, then in the directory named by path1, then in the directory named by path2, and finally in the directory for standard INCLUDE files"（GUID-FEDE115B）。
- この検索での登録集のフォルダーは Cobaltite の規則で、Pro\*COBOL のものではありません。そのページが挙げるのはカレント ディレクトリ、INCLUDE、標準ファイルだけです。INCLUDE= を受け付ける前から探しており、今も探します（テスト `pro_cobol_include_option_guid_fede115b_29fe45d4`）。
- コマンドライン（`--precompiler-option`）、`cobaltite.toml` とその `[[override]]` の `precompiler-options`、`PREPROCESS(cobsql)` の END-C と ENDP の間で受け付けます。省略形（`INC=`）も同じです。出現ごとにフォルダーを一つ加えます。最後のものだけが有効なほかのオプションとは違います。
- 空の値（`include=`）はフォルダーを加えません。相対フォルダーはカレント フォルダーを基準にします。"the syntax for specifying a directory path is system-specific" だからです（GUID-FEDE115B）。
- INCLUDE= が複数のレベルにあるとき、読み方によって見つかるファイルが違っても、バイトが同じなら受け付けます。Oracle の `pcbcfg.cfg` が指す `precomp/public` のファイルと、その代わりになる内蔵のファイルの場合も同じです。二つの `precomp/public` フォルダーにある内容の違うファイルは拒否し、両方のファイルを示します（テスト `pro_cobol_standard_files_of_the_system_configuration_guid_29fe45d4`）。
- 拒否するもの（それぞれ理由付き）：
  - INCLUDE= が複数のレベル（構成とコマンドライン）にあるとき、読み方によって別のファイルが見つかる、またはどれかで見つからないメンバー。読み方は、フォルダーを足す（低いレベルが先）、足す（高いレベルが先）、最も高いレベルのフォルダーで置き換える、の三つです。ガイドが順序を定めるのはコマンドラインのフォルダーだけで、14.3.1 はコマンドラインが構成に優先するとしますが、INCLUDE= が構成に加わるのか置き換えるのかは述べていません。三つとも同じファイルなら受け付けます。
  - `INCLUDE=(path1,path2)`。Pro\*C/C++ のリストです（その Programmer's Guide 9.2、INCLUDE）。Pro\*COBOL は `INCLUDE=path` しか示していません。
  - 空でない `EXEC ORACLE OPTION (INCLUDE=...)`。Table 14-2 はインラインを認め、その後の `EXEC SQL INCLUDE` に効きますが、メンバーはオプションを読む前に取り込まれます。
- レベルについて調べたもの：[evidence.md](../../evidence/sql.md#procobol-include-levels)。
- テスト：`include_option_guid_fede115b_29fe45d4`（crates/cobaltite-rules/src/oracle.rs）、`pro_cobol_include_option_guid_fede115b_29fe45d4`（apps/cobaltite-cli/tests/input.rs）、`inline_options_by_table_14_2`（sql/cases.rs）。

## COMP5 と FORMAT

<a id="procobol-comp5"></a>

### COMP5：マシンのバイト順の COMP の項目

COMP5=YES は、ホスト変数になりうる COMP、COMP-4、BINARY の項目を COMP-5 にします。コマンドライン、プロジェクト、構成ファイル（`COMP-5= yes`）、END-C と ENDP の間で受け付けます。COMP5=NO は拒否します。オプションを指定しないと、項目は宣言のままです。調査記録は [evidence.md](../../evidence/sql.md#procobol-comp5-format) にあります。

例（COMP がビッグエンディアンの Micro Focus の規則）：

```cobol
01 A PIC S9(4) COMP.
01 AX REDEFINES A PIC X(2).
...
MOVE 1 TO A.
```

AX は、オプションを指定しないと `X'0001'`、Intel で COMP5=YES を指定すると `X'0100'` です。このとき A には、4 桁までではなく、2 バイトに入る範囲の値がすべて入ります。

- **対象の項目：** DECLARE_SECTION=NO（MODE=ORACLE での既定値）なら、すべての節の項目。DECLARE_SECTION=YES（MODE=ANSI での既定値）なら、Declare Section の中の項目です（26、14.8.12；10.2、2-14；Visual COBOL 12.0、wsr1742952511382）。ただし、変更する記述項の全体をプリコンパイラが読めるもの、つまりプログラムか `EXEC SQL INCLUDE` のメンバーにあるものに限ります。登録集にある集団項目の下でも同じです。プログラムの `01 G COMP.` の下にあり、全体が登録集にある項目は、集団項目とともに COMP-5 になります。
- **`PIC X(n) VARYING` の -LEN** は、DECLARE_SECTION=YES でも、すべての節で COMP-5 になります。「All data items generated by the precompiler will be declared as COMP-5」とあるためです（10.2、A96113-04、2-2）。
- **Oracle が書き込む項目**、つまり SQLCA、ORACA、SQLDA、SQLCODE については、マニュアルからは決まりません。その COMP の項目のバイトを使うプログラムは拒否します（[影響を受けるプログラムと設定](#procobol-comp5-sqlca)）。
- **対象でない項目：** USAGE が COPY の登録集に書かれている項目。Pro\*COBOL は登録集を読まないためです（26、2.2.8、GUID-0499C071）。`COPY` の `REPLACING` に書かれた `USAGE COMP` も同じです。`EXEC SQL INCLUDE` のメンバーの項目は変換します。オプションによって変わると困る項目は、ソースで COMP-5 と宣言するか、COPY の登録集に置いてください。
- **YES のとき拒否するもの：** `PIC S9(3)V99 COMP` のような小数桁を持つバイナリ項目。ページによって述べることが違うためです（10.2、4-13；wsr1742952511382）。また、指令（`COMP"DISPLAY"` など）やバイト数（`COMP-4 (2)` など）によって別の USAGE になる項目。COMP-5 と宣言してください。
- **決まっておらず、受け入れない限り拒否するもの**（[`USQ141`](../../unspecified-behaviour.md)）：`COMP`、`COMP-4`、`BINARY`、`VARYING` の項目で、プリコンパイラがすべては読まないもの。SQL 文が使わない場合も含みます。`01 N COMP COPY P9.` や `01 N PIC S9(4) COMP COPY VAL.` のように記述項の中に `COPY` があるもの（`01 G COMP.` の下の `05 N COPY P9.` のように、`COMP` が集団項目にある場合も）と、`PIC S9(ML) COMP` のように `PICTURE` が登録集のレベル 78 を必要とするものです。Oracle が変換するのは「All COMP data items (if they are potential host variables)」（A96113-04、2-2）ですが、Micro Focus は「all COMP, BINARY or COMP-4 data items」（wsr1742952511382）と書いており、すべては読まない記述項をプリコンパイラが変更するかどうかを述べたページはありません。レベル 78 も含めて記述項の全体を書くか、項目を COMP-5 と宣言してください。`--unspecified USQ141=unguaranteed` では、以前の Cobaltite と同じく COMP-5 になります。
- **`REPLACE` でも同じです**（[`USR013`](../../unspecified-behaviour.md)）：`USAGE` のある記述項、その項目の記述項、または `PICTURE` にあるレベル 78 の記述項を `REPLACE` が変える場合、たとえば `REPLACE ==UU== BY ==COMP==.` と `01 N PIC S9(4) UU.` では、プリコンパイラが読むのが変える前か後かを述べたページはありません。`==COMP== BY ==COMP-3==` のように `USAGE` や項目の全体を取り除く場合も同じです。`VALUE` だけの変更と `==COMP== BY ==COMP-5==` は数えません。最終的な内容で記述項を書くか、項目を COMP-5 と宣言してください。`--unspecified USR013=unguaranteed` では COMP-5 のままです（[ガイド](../replace.md#exec-sql-の中の-replace)）。
- **NO は拒否します：** 「The precompiler ignores COMP-5 host variables」と「Precompiled files generally do not run on Intel platforms」からは、そのようなプログラムがどう動くのかがわかりません。このページが挙げる回避策は `MAKESYN "COMP-5" = "COMP"` です（[設定のしかた](#procobol-oracle-home)）。
- **空の値**はエラーで、ファイルと行番号が付きます：`COMP5= is neither YES nor NO`。
- **`EXEC ORACLE OPTION (COMP5=...)` は拒否します：** このオプションの説明は `pcbcfg.cfg` についてだけです。
- 1.8 から 26 までのどの Programmer's Guide も、COMP5 をオプションの表に載せていません。「on byte-swapped platforms the option COMP5 governs the use of certain COMPUTATIONAL items」とだけ述べ、プラットフォームのマニュアルを参照させています（10.2、Table 14-2 の前の注、14-7、および A-2；26、GUID-AFBB4EE2 と GUID-1DC74BAF）。
- これを説明しているのは Windows 版の Getting Started で、ファイル `pcbcfg.cfg` の `COMP-5= yes | no`（8.1.6 では `comp5`）としてです（8.1.6 A73024-01、2-3；9.0.1 A90168-01、2-3；9.2 A96113-01、2-3；10.2 A96113-04、2-2；日本語版 E05651-01、`build.htm#sthref64`）。YES では「All COMP data items (if they are potential host variables) are converted to COMP-5」とあります。
- テスト：`comp5_of_pcbcfg_a96113_04_2_2`（crates/cobaltite-rules/src/oracle.rs）、`comp5_converts_comp_items_a96113_04_2_2`、`comp5_outside_the_declare_section_guid_5ebbe48c`、`comp5_areas_of_sqllib_udt053_cpe1742952510998`、`comp5_refused_items_wsr1742952511382`（sql/cases.rs）、`pro_cobol_configuration_file_of_windows_a96113_04_2_2`、`pro_cobol_comp5_and_the_sqlca_cpe1742952510998`（apps/cobaltite-cli/tests/input.rs）、`cobsql_comp5_leaves_the_sqlca_cpe1742952510998`（crates/cobaltite-interp/tests/cobsql.rs）。
- 26 からは、COMP5 は「is not supported on SPARC Solaris 64 bit Computers」（GUID-AFBB4EE2）、「The COMP5 precompiler option is not available on SPARC Solaris 64 bit computers」（GUID-2A80FF01）です。
- このオプションがなくても、Cobaltite は SQLDA を読めます。フィールドは名前で探し、それぞれの USAGE で読むので、`sqlda5.cob`（COMP-5）と `sqlda.cob`（COMP）は同じ値になります（テスト `oracle_method_4_length_fields`、sql/cases.rs）。SQLLIB は COMP の SQLDA を読み違えるかもしれないので（[sql.md](sql.md)）、Oracle でも使うプログラムでは COMP-5 と宣言してください。

<a id="procobol-comp5-sqlca"></a>

#### COMP5=YES と SQLCA、ORACA、SQLDA、SQLCODE

COMP5=YES のとき、Oracle が書き込む COMP の項目のバイトを使うプログラムは、実行の前に拒否します。これらの項目が COMP-5 になるかどうかを決めるページがないためです。`IF SQLCODE = 1403` や `MOVE SQLERRD(3) TO N` のように値だけを使うプログラムは、警告なしで動きます。

対象の項目は、SQLCA と ORACA の項目、および Declare Section の外にある、動的 SQL の Method 4 の記述子（SELDSC や BNDDSC のように SQLDNUM と SQLDFND を持つ集団項目）の項目と、状態変数である SQLCODE です（10.2、Table 8-5、8-28）。DECLARE_SECTION の値にはよりません。

次の使い方を拒否します。

- 領域の全体、またはその中の COMP の項目を持つ集団項目の全体を使うもの：`MOVE SQLCA TO SAVED`、`DISPLAY SQLERRM`、`CALL "ERR" USING SQLCA`。
- その COMP の項目を `CALL ... USING SQLCODE` で渡すもの、部分参照するもの、集団項目との間で転記または比較するもの。
- その REDEFINES を手続き部で使うもの、EXTERNAL の領域、ファイルのレコードや `PROCEDURE DIVISION USING` にある領域。

INITIALIZE、MOVE CORRESPONDING、LENGTH OF、`MOVE LOW-VALUES TO SQLCA`、EXEC SQL 文、`CALL "SQLADR"` のような Oracle のルーチンは、これに当たりません。`WHENEVER ... DO CALL "ERR" USING SQLCA` は、`CALL` と同じくこの使い方に当たります。

例：ERR は Linkage Section に COMP の SQLCA を持ちます。P の SQLCA が COMP-5 なら、SQLCODE が 1403 のとき、ERR が読む値は 2063925248 です。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. P.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
PROCEDURE DIVISION.
    MOVE 1403 TO SQLCODE.
    CALL "ERR" USING SQLCA.
    STOP RUN.
```

メッセージは次のとおりで、そのあとに点 `UDT053` の説明が続きます。

```
not supported: the bytes of SQLCA, as no page settles whether COMP5=YES of Pro*COBOL makes the COMP items which SQLLIB writes (SQLCA, ORACA, SQLDA, SQLCODE) COMP-5, in another order of the bytes (Visual COBOL 12.0, wsr1742952511382 and cpe1742952510998); their values can be used; include sqlca5.cob, oraca5.cob or sqlda5.cob, whose items are COMP-5, declare the items COMP-5, or set the directive MAKESYN "COMP-5" = "COMP"
```

対処は次のどれかです。

- **ソースで COMP-5 の項目を使う：** SQLCA の代わりに `EXEC SQL INCLUDE SQLCA5 END-EXEC` を、呼ばれるプログラムでは `COPY SQLCA5` を使います。自分で宣言した SQLCODE や記述子は COMP-5 と宣言します。
- **指令 MAKESYN** を、このバイトを受け取るすべてのプログラムに指定します。COPY の登録集のものも含めて、すべての COMP の項目が COMP-5 になります。

  ```cobol
        $SET MAKESYN "COMP-5" = "COMP"
  ```

- **保証なしで COMP-5 を受け入れる。** 警告が出ます。COMP の写しを持つ、呼ばれるプログラムは、このとき別の値を読みます。

  ```toml
  [unspecified]
  rules = { UDT053 = "unguaranteed" }
  ```

  コマンドラインでは `--unspecified UDT053=unguaranteed` です。

ページの記述：

- 「All COMP data items (if they are potential host variables) are converted to COMP-5」（Getting Started for Windows 10.2、A96113-04、2-2）。DECLARE_SECTION=NO では「all COMP, BINARY or COMP-4 data items」（Visual COBOL 12.0、wsr1742952511382）。
- これに反するもの：「If you are using the comp5=yes Oracle directive, you must set the COBSQL directive MAKESYN to convert the COMP items in the SQLCA to COMP-5」（Visual COBOL 12.0、cpe1742952510998）。
- `PREPROCESS(cobsql)` のときは、このページで決まります。COMP5=YES はこれらの項目を変えず、COMP のままです。COBSQL 自体が拒否するものは [COBSQL](../../dialects/compatibility/README.md#cobsql-of-micro-focus) にあります。

### FORMAT と IRECLEN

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
- Micro Focus の `PREPROCESS(cobsql)` のあるプログラムは Pro\*COBOL のプログラムとして実行します。[COBSQL](../../dialects/compatibility/README.md#cobsql-of-micro-focus) が挙げる拒否は除きます。
- 記述項が COPY の登録集にあるホスト変数は、SQL 文が使うところで拒否します。同じ文がそこでの「definitions of Host variables」を禁じているからです。標識変数、登録集からの項を含む集団項目、メンバーの中の登録集でも同じで、DECLARE_SECTION=YES でも NO でも変わりません。プリコンパイラはどちらでもその記述項を読まないからです。メッセージは登録集と記述項の行を示します。どの SQL 文も使わない登録集の項目はコンパイラのものです（テスト `pro_cobol_host_variables_in_a_copybook_of_copy`）。Micro Focus の `OLDCOPY` では `01 P COPY ELEM.` の項目も、記述が登録集にあるので同じです。`:P` は `not supported: the host variable P, whose entry is partly in the COPY at PROG.cbl: line 7 (ELEM.cpy: line 1), which Pro*COBOL does not read` で拒否します。記述項の[一部だけが登録集にある](#procobol-host-partly-in-copy)ホスト変数はすべて同じです。
- 同じ理由で、名前が見つかったプログラム（その名前を持つ最も内側のプログラム）の中では、COPY の登録集にある項目は Pro\*COBOL にとってホスト変数名をあいまいにしません。ただし選ばれた記述項は、Pro\*COBOL が生成するコードの中で COBOL コンパイラにとっても一意でなければなりません。生成コードはホスト変数を `CALL "SQLADR" USING item IN group ...` として渡し、解析した集団項目で修飾します（README のバグ 634854、693570、631374。[evidence.md](../../evidence/sql.md#procobol-areas-tabs-host-whenever)）。コンパイラはほかの記述項にない修飾の組を求めます（Object COBOL 4.1、2.6.5.1；Enterprise Developer 2.1、HRLHLHCLANU045F001）。テスト `host_name_in_source_group_with_copy_twins_passes`、`host_name_level01_with_copy_twins_is_refused`、`host_name_group_outside_declare_section_is_not_a_qualifier`、`pro_cobol_host_variables_in_a_copybook_of_copy`：
  - プログラムか `EXEC SQL INCLUDE` のメンバーにある記述項が一つで、Pro\*COBOL が読む集団項目の下にあり、その名前で COPY のものを含むすべての記述項に対して一意になる（`G-PROG.H` と `G-COPY.H`）：実行します；
  - 登録集に同名の項目がある 01 レベルの項目、Pro\*COBOL に集団項目が見えない項目（登録集にある、または DECLARE_SECTION=YES か MODE=ANSI で宣言節の外にある）、集団項目で一意にならない項目：修飾の規則を示して拒否します；
  - Pro\*COBOL が読む記述項が二つ：あいまい、PCB-00224（Error Messages 9.2、A96525-01、p. 43-9）；
  - 登録集にしかない：上のとおり拒否します。入れ子のプログラムでは、外側のプログラムの GLOBAL 項目はその代わりになりません。DECLARE_SECTION=YES で宣言節に登録集の記述項しかない場合も拒否します。
  - 二つの推論で、どのページにも書かれていません：01 レベルの項目は修飾なしで生成される（例は集団項目しか示していない）、COPY の登録集にある集団項目は修飾の連なりに入らない（GUID-0499C071 から。宣言節の外の集団項目についてはバグ 634854 が同じことを示す）。

<a id="procobol-exec-sql-in-replacing"></a>

**一部だけが `COPY` のものであるブロックも拒否します。文字列が `REPLACING` にある場合も同じです。** Pro\*COBOL は登録集も `REPLACING` も読みません。以前の Cobaltite は、このようなブロックのあるプログラムを実行していました。`TOTAL.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTAL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 AMOUNT PIC X(5).
       PROCEDURE DIVISION.
           COPY STEP REPLACING ==ACTION== BY
           ==EXEC SQL SELECT A INTO :AMOUNT FROM ORDERS END-EXEC==.
           DISPLAY AMOUNT.
           GOBACK.
```

`STEP.cpy`：

```cobol
           ACTION.
```

`run`、`compile`、`java` は何かを実行したり書き出したりする前に拒否し、`check` と `lint` も次の文言で示します（ファイル名にはフォルダーが付きます）：

```text
not supported: EXEC SQL written by the COPY at TOTAL.cbl: line 8, which Pro*COBOL does not read
```

`COPY` の代わりにブロックの全体をプログラムに書くか、メンバー（ここでは `GETSUM.cpy`）に書いてください：

```cobol
           EXEC SQL SELECT A INTO :AMOUNT FROM ORDERS END-EXEC.
```

そして `COPY` のあった場所にメンバーの名前を書きます：

```cobol
           EXEC SQL INCLUDE GETSUM.cpy END-EXEC.
```

| プログラムでの書き方 | メッセージ |
| --- | --- |
| `REPLACING` がブロックの全体、または先頭の `EXEC` か `EXEC SQL` を書く | `EXEC SQL written by the COPY at …` |
| `COPY` が `EXEC` と `END-EXEC` の間にあるか、その文字列に `END-EXEC` がある。PL/SQL ブロックの中でも同じ | `EXEC SQL at …, which is partly in the COPY at …` |
| `REPLACE` が登録集の語からブロックを作る | `EXEC SQL in the text of a copybook of COPY (its text is replaced by REPLACE at …)` |

- どの種類のブロックでも同じです。`EXEC SQL INCLUDE`、`WHENEVER`、`DECLARE CURSOR`、`BEGIN DECLARE SECTION`、`EXEC ORACLE OPTION` も含みます。
- `EXEC SQL INCLUDE` に `REPLACING` はありません。ブロックの変形ごとにメンバーを一つ書いてください。
- 影響を受けないもの：`EXEC SQL` がリテラル、注記、または何にも一致しない句の中にだけある `REPLACING` と、プログラムのブロックの前や後に COBOL を書く `REPLACING`。
- **SQL の語としての `COPY` は `COPY` 文ではありません**：`EXEC SQL LOB COPY :AMT FROM :A TO :B END-EXEC`（26、13.4.4；10.2、13-9）や、`COPY` という名前の表や列です。ブロックの中の `COPY` 文は、`END-EXEC` の前で終止符と空白で終わるものです。終止符のない `COPY TAB` はブロックの文字列で、メッセージ `COPY TAB before END-EXEC has no period` がそれを示します。`EXEC CICS` と `EXEC DLI` でも同じです。ブロックの中の `COPY` 文を実行する OpenESQL でも同じです。
- **Db2 では、ブロックの中の `COPY` 文を拒否します**。`EXEC SQL` と `END-EXEC` の間では「COBOL statements, such as COPY or REPLACE, are not allowed」です（SC27-8845-02、p. 289）。登録集の文字列をブロックに直接書いてください。`COPY` という名前の表や列は、このような文ではありません。
- **登録集のない `COPY` 文がブロックの中にある場合**は、どのプリコンパイラでも実行しません。`--preprocess` がなければ、ブロックの中のどの `COPY` 文でも同じです。Pro\*COBOL のブロックの中の `-INC` と `++INCLUDE` も同じです。OpenESQL では `--preprocess` を付けて `-I` でフォルダーを指定してください。Pro\*COBOL は `COPY` を読まないので、オプションでは解決しません。ブロックに文字列を直接書くか、ブロックの全体を `EXEC SQL INCLUDE` のメンバーに書いてください。
- プログラム自身の文字列に対する `REPLACE` は別の問題で、点 `USR013` です：[EXEC SQL の中の REPLACE](../replace.md#exec-sql-の中の-replace)。

<a id="procobol-host-partly-in-copy"></a>

**記述項の一部だけが登録集にあるホスト変数も拒否します**。Pro\*COBOL は登録集も `COPY` 文も読まないからです。このような記述項のあるプログラムは、以前の Cobaltite では動きました。`CUST.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 CUST-NAME COPY NAMEPIC.
       PROCEDURE DIVISION.
           EXEC SQL SELECT NAME INTO :CUST-NAME FROM CUSTOMER
           END-EXEC.
           DISPLAY CUST-NAME.
           GOBACK.
```

`NAMEPIC.cpy`：

```cobol
           PIC X(20).
```

`run`、`compile`、`java` は、何かを実行したり書いたりする前にこれを拒否し、`check` と `lint` も知らせます。メッセージは次のとおりです（ファイルにはフォルダーが付きます）：

```text
not supported: the host variable CUST-NAME, whose entry is partly in the COPY at CUST.cbl: line 6 (NAMEPIC.cpy: line 1), which Pro*COBOL does not read
```

記述項の全体をプログラムに書くか、メンバーに書いてください。ここでは `CUSTNAME.cpy` です：

```cobol
       01 CUST-NAME PIC X(20).
```

そして `COPY` のあった場所で、記述項の代わりにこのメンバーを指定します。拡張子も書いてください。書かないと、Pro\*COBOL はソース ファイルの拡張子、通常は `COB` を仮定します（10.2、2-15）：

```cobol
           EXEC SQL INCLUDE CUSTNAME.cpy END-EXEC.
```

| プログラムの記述 | Pro\*COBOL が読まない部分 |
| --- | --- |
| `01 P COPY M.`、`01 P PIC COPY M.`、および `OCCURS` など記述の語が登録集にある `01 P PIC X(5) COPY M.` | 登録集にあるもの |
| `COPY M REPLACING ==01 OLD== BY ==01 P==.` | すべて。`REPLACING` の語は `COPY` 文の一部 |
| `REPLACING` が登録集のすべての語を置き換える `01 P COPY M REPLACING …` | `REPLACING` の語。メッセージは `COPY` の行を示す |
| `REPLACE` が `01 P` の語に書き換えた登録集の記述項 | 登録集にある場合と同じく、すべて |
| `78 MAX-LEN` が登録集にある `01 P PIC X(MAX-LEN)` や `OCCURS MAX-LEN`、値が登録集の定数や項目の長さを必要とするレベル 78 を使うもの、登録集の項目や型を指す `SAME AS`、`TYPE`、`USAGE`、登録集の項目のレベル 66 | `P` の大きさ。`VALUE` だけで使うレベル 78 は関係ない |
| 集団項目 `P` の中の `05 F COPY M.`、または `05 P` の上の `01 G COPY M.` | `F` の記述項、または `G` の記述項。後者は多くの場合、終止符だけがそこにある（`USQ140`、下記） |

- `EXEC SQL INCLUDE` に `REPLACING` はありません。`COPY M REPLACING ==01 OLD== BY ==01 P==.` の場合は、`01 P` そのものを書いたメンバーを作ってください。
- `EXEC SQL INCLUDE` のメンバーにこのような記述項があるときも同じく拒否します。メンバーの中の `COPY` も読まれないからです。
- ほかのプログラムがその登録集を必要とする場合は、項目をそのまま残し、プログラムに別のホスト変数を宣言して、`MOVE` で受け渡してください。どの SQL 文も使わない項目はコンパイラのものです。
- 二つの記述項の間の `COPY` は、その前後のホスト変数に影響しません。登録集にレベル 66 か 88 しかない場合や、記述項がない場合も同じです。
- **登録集に `VALUE`、終止符、注記しかない場合**、たとえば `01 P PIC X(5) COPY VAL.` では、Pro\*COBOL が `:P` を受け付けるかどうかを述べたページがありません。これは [`USQ140`](../../unspecified-behaviour.md) の点で、受け入れない限り拒否します。プログラムを現在このようにプリコンパイルしているなら、`--unspecified USQ140=unguaranteed` を指定するか、`cobaltite.toml` に次のように書いてください。

  ```toml
  [unspecified]
  rules = { USQ140 = "unguaranteed" }
  ```

  このとき `:P` は記述項全体が表す項目で、警告が出ます。
- `WHENEVER ... DO CALL "SUB" USING P` のパラメーターはホスト変数ではありません。Pro\*COBOL が COBOL の `CALL` に書き込むからです。登録集にあっても、宣言節の外にあってもかまいません。同じ理由で、登録集にある同じ名前の項目も数えます。その場合 `USING P` はあいまいなので拒否します。以前の Cobaltite はプログラムにあるほうを使いました。項目にほかにない名前を付けるか、専用の項目に移してその名前を書いてください。
- 同じ名前の記述項の全体がプログラムにもう一つある場合、`:P` はあいまいなので拒否します。Pro\*COBOL は `01 P COPY M.` をエラーにせず（11.1 の README、バグ 616243）、それによって `P` を知るかどうかを述べたページがないからです。もう一方を `:G.P` のように修飾してください。そちらもプログラムに全体が書かれていなければ、全体を書き、ほかの定義にない名前の集団項目に入れてください。`REPLACING` の語で始まる記述項は Pro\*COBOL が読むものではなく、数えません。

| 値 | マニュアル | Cobaltite の扱い |
|---|---|---|
| `ANSI`（既定値） | 1 から 6 桁目は一連番号、7 桁目は標識領域、A 領域は 8 から 11 桁目、B 領域は 12 から 72 桁目（26、Coding Areas、GUID-776F3ADD；10.2、2-8）。8.0.5 には「You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)」ともあります（Programmer's Guide 8.0.5、3-2）。後のガイドは括弧内を削り、73 から 80 桁目には触れません | FIXED 形式だけを受け付けます。FIXED のプログラム本文も 72 桁目で終わります。73 から 80 桁目は 8.0.5 のとおり無視します。後のガイドが触れない点は古いガイドに従うためです。FIXED 形式もこれらの桁を除くため、`run` はそれを知らせません。ただし END-EXEC そのものが 72 桁目を越えて文に終わりがなくなるときは、構文解析が警告します。EXEC SQL または EXEC ORACLE のブロックの行でそこにあるテキストは lint 規則 `SQL008`（`lint.sql.identification-area`、info、[lint.md](../lint.md#lint-sql-identification-area)）が示します。FORMAT を指定しない場合も同じです（ユーザーの決定）。FREE、VARIABLE、TANDEM 形式で読む行は拒否します。Micro Focus の `$SET SOURCEFORMAT` の後の行も同じです |
| `TERMINAL` | 1.8 と 8.0.5：1 から 6 桁目は「are dropped」（8.0.5 では「are omitted」）、「making column 7 the leftmost column」（Pro\*COBOL Supplement 1.8、A42524-1、第 1 章 Coding Area；Programmer's Guide 8.0.5、3-2）。8.1.5 から 26：「COBOL statements can begin in column 1 (the left-most column), or column 1 can be the indicator area」（8.1.5、2-12；26、GUID-776F3ADD） | 拒否します。リリースによって説明が 2 通りあり、Cobaltite は TERMINAL 形式を読まないためです（[compatibility.md](../../dialects/compatibility/README.md) を参照） |
| `VARIABLE` | 11.1 から（11.1、14-17；26、GUID-B054DAC4）。「Pro\*Cobol now supports B area length up to 253 when a Pro\*Cobol application is precompiled with the FORMAT=VARIABLE IRECLEN=300 options」（26、5.7 Flexible B Area Length、GUID-B871F7A4；11.1、5-16）。VARIABLE だけのときの行の長さは書かれていないので、行の長さは IRECLEN です | VARIABLE 形式です。形式を指定しない場合はこれにし、ほかの形式で読む行は拒否します。11.1 より前のリリースでは拒否します（`--sql oracle:10.2`）。1 行は IRECLEN 桁、既定値で 80 桁です |

FORMAT がなければ ANSI が適用されます。マニュアルがそれを既定値としているためです（26、GUID-B054DAC4；10.2、14-16）。ユーザーがそう決めました。

<a id="procobol-ireclen"></a>

IRECLEN は入力行の長さで、ガイドの記述どおりに受け付けます。ORECLEN は出力行の長さで、ここではほかに何も変えないので、下の検査にだけ使います。

| | マニュアル | Cobaltite の扱い |
|---|---|---|
| 構文と既定値 | `IRECLEN=integer`、既定値 80、「Specifies the record length of the input file」（8.0.5、7-25；9.2、14-25；10.2、14-19；11.1、14-20；26、14.8.25、GUID-251BA944；Programmer's Guide to the Oracle Precompilers 1.8、A42525-1、第 6 章） | 指定しなければ 80 |
| インライン | 「Cannot be entered inline」（同じページ。ORECLEN は 10.2、14-24 と 26、GUID-0CB1B401） | IRECLEN、ORECLEN、FORMAT は `EXEC ORACLE OPTION` では拒否します |
| 値 | 「The maximum value allowed is system-dependent」：最大値を示すページはありません | 任意の正の整数 |
| ORECLEN との関係 | 「The value you specify for IRECLEN should not exceed the value of ORECLEN」（同じページ）。ORECLEN の既定値は 80（26、GUID-0CB1B401） | IRECLEN が ORECLEN より大きければ拒否します（ユーザーの決定）。FORMAT=VARIABLE の例は ORECLEN なしで IRECLEN=300 を指定しており（26、GUID-B871F7A4）、これと矛盾します。ここでは ORECLEN=300 以上が必要です |

- IRECLEN 桁より後のテキストは拒否します。Pro\*COBOL がそれをどう扱うかを書いたページがないためです。FORMAT=ANSI で既定値 80 なら、行の 73 から 80 桁目は見出し領域で、その後にテキストは置けません。
- タブはどの方言でも次の 8 桁ごとの位置まで進みます。Oracle のサンプル LOBDEMO1.PCO と同じです（GUID-F7E1C804）。IRECLEN では 1 バイトと数えます。方言 MF では二つの場合を拒否します（[後述](#procobol-tab)）。
- 桁、IRECLEN、ORECLEN は、ソースを読むエンコーディング（`--encoding`）のバイトで数えます。ユーザーが決めました。根拠は間接的で、入力行についてそう書いたページはありません（[evidence.md](../../evidence/sql.md#procobol-multibyte-columns)）：
  - バグ 265143 と 606918（8.0.5 と 10.1 の README）は、生成する行をバイトで切ります：「72 *bytes* not columns」；
  - Pro\*C はソースを NLS_LANG の文字セットのバイトとして読みます（COMP_CHARSET、Pro\*C/C++ 9.2）；
  - コーディング領域は「can be overridden by your compiler's rules」（26、GUID-776F3ADD）。
- そのため Shift_JIS や EUC の行は、バイト数が収まれば実行します。テキストはバイトで IRECLEN 桁までです。Cobaltite もこうしたソースをバイトで読むので（[ソースのエンコーディング](README.md#ソースのエンコーディング)）、EUC の半角カタカナは 2 桁になり、ブロック内でその後のテキストが 73 桁目から 80 桁目に移って無視されることがあります。同じ行は Shift_JIS では B 領域に残ります（テスト `pro_cobol_columns_of_euc_and_shift_jis`、[evidence.md](../../evidence/micro-focus.md#euc-halfwidth-kana-columns)）。
- 72 桁目と 73 桁目にまたがる全角文字や Shift_JIS の § のように、ブロックの行で 6/7、7/8、72/73 桁の境目をまたぐ文字は、Pro\*COBOL がどの領域に入れるかをどのガイドも書いていないので拒否します（拒否しない場合は[コメント行と領域の境目](#procobol-block-area-ends)を参照）。バイト数のわからない文字（文字にならないバイトを表す U+FFFD や、Shift_JIS の U+FFE8 から U+FFEE のようにそのエンコーディングにない文字）は、後のテキストの桁がわからないため、どの行でも拒否します。
- UTF-8 として読むソースは、11.1 からコメントも含めて ASCII だけです：「Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code」（11.1、B28428-03、4-30；26、GUID-E8EED541）。バージョンのない kind もこの規則です。11.1 より前（`oracle:10.2` 以前）では、UTF-8 の行もほかのエンコーディングと同じくバイトで数えます。ただし、データベースに送る SQL 文のテキストに ASCII 以外の文字があり NLS_LANG が UTF8 か AL32UTF8 のときは、これらのリリースでも拒否します。10.2 以前のマニュアルにはこのページがなく、Pro\*COBOL が何を送るか分からないため、Cobaltite は分からないものを拒否します（design.md、[データベースと同じ文字セット](sqlca.md#データベースと同じ文字セット)、テスト `static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`）。Cobaltite も Pro\*COBOL のソースを UTF-8 のバイトで桁を数えて読むので、拒否するのは IRECLEN より後のテキストと、ブロックの領域の終わりをまたぐ文字だけです。
- `format` のないプロジェクトでは、FORMAT=VARIABLE は各ファイル自身の `sql` とオプション（`--precompiler-option` を含む）で形式を決めます。ほかのプリコンパイラや FORMAT=VARIABLE のないオプションでは `[source]` の形式のままです。
- VARIABLE の 253 桁は「with the FORMAT=VARIABLE IRECLEN=300 options」のときだけ成り立ちます。Cobaltite 自身の VARIABLE 形式は 250 桁目までで（[compatibility.md](../../dialects/compatibility/README.md) を参照）、この限界は Oracle のどのページにも基づきません。IRECLEN がそれより大きいとき、250 桁目より後のテキストはこの限界によって拒否します。
- FORMAT のページは残りをプラットフォームに任せています：「The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler.」
- テスト：`comp5_is_refused`、`format_values`、`ireclen_values`、`input_line_problems_by_format_and_ireclen`、`input_line_problems_by_counting`（crates/cobaltite-rules）、`oracle_options`（crates/cobaltite-interp/tests/sql）、`pro_cobol_format_and_ireclen`、`pro_cobol_line_rules_in_include_members`（apps/cobaltite-cli/tests/input.rs）、`pro_cobol_format_variable`（crates/cobaltite-project）。

<a id="procobol-tab"></a>

**EXEC SQL の行のタブ。** 次の 8 桁ごとの位置まで進むので、タブの後のブロックは空白の後のブロックと同じに読みます。`--tab-length` で別の位置を指定できます。ただし方言 MF では SOURCETABSTOP で指定します。

次の二つの場合に、何も実行する前に止まります。Micro Focus（HRCDRHCDIRCE）と `cobc` 3.2（実測）はタブを空白で埋めますが、Pro\*COBOL も同じことをするかどうかを書いたガイドがないためです：

- どの方言でも、ブロックの定数の中のタブ。データベースに届くのがタブか空白か分かりません。
- 方言 MF で、SOURCETABSTOP または NOSOURCETABSTOP によって、8 桁ごとの位置と違う位置に進むタブ。

```
line 7: not supported: a tab in a line of EXEC SQL of Pro*COBOL, in a literal or where SOURCETABSTOP gives another stop than that of 8 columns: … (USQ052 …)
```

- 定数の場合の対処：空白かその文字か、意図したものを書きます。例：`WHERE N = 'A' || CHR(9) || 'B'`。
- 別の位置の場合の対処：ブロックの行に空白を書きます。
- 両方をコンパイラの読み方で受け付けるには、`--unspecified USQ052=unguaranteed` を指定します。プログラムは警告付きで動きます。このとき MF と GnuCOBOL では定数の中が空白になり、IBM と既定の方言ではタブのまま残ります。
- COPY のコピーブックの中のブロックは、タブの後にあっても、コピーブックの中のブロックとして拒否します（[前述](#procobol-exec-sql-in-copy)）。既定の方言、IBM、GnuCOBOL では、Cobaltite の古い版はそこでタブの後のブロックを見つけられず、プログラムを実行していました。そのメンバーは `EXEC SQL INCLUDE` で取り込んでください。
- FIXED 形式では、タブによって 72 桁目より後に出たテキストは読みません。空白の後のテキストと同じです。

<a id="procobol-block-area-ends"></a>

EXEC SQL のブロックで Pro\*COBOL が読む内容を変える領域の境目は、6/7、7/8、72/73 の三つだけです。コメント行は 7 桁目より後を検査せず、SQL のコメントの中で 72/73 をまたぐ文字はそのまま読みます（[evidence.md](../../evidence/sql.md#procobol-areas-tabs-host-whenever)）。

- **11/12、A 領域の終わり。** 検査しません。EXEC SQL は B 領域「columns 12 through 72」に置きます（26、Coding Areas、GUID-776F3ADD；19c、2.2.4、2-10）が、A 領域についての唯一のメッセージはキーワードの始まる位置だけを扱います：「PCB-00403 EXEC statement cannot begin in Area A」（Error Messages 9.2、A96525-01、p. 43-19；11.2、E17766-03、p. 108-15）。マルチバイト文字が EXEC の E になることはないので、どちらの領域でも同じに読まれます。
- **コメント行。** ブロック内で 7 桁目（バイトで数える）が `*` の行は、領域の境目も 7 桁目より後のタブも検査しません：「COBOL comment lines start with an asterisk (*) in the indicator area」（26、Comments、GUID-EA15DD4C；19c、2.2.6、2-10）。そのテキストはすべてコメントです。7 桁目より前のタブは、標識領域をタブの位置まで動かします。7 桁目が `/` の行は SQL のテキストとして検査します。そのページはアスタリスクしか挙げていないからです。
- **SQL のコメント。** SQL のコメントの中で 72/73 をまたぐ文字は読みます。その行がリテラルの外で `--` か `*>` で始めたコメント、または `/* ... */` の中で、ブロックの前の行で始まったものも含みます。Pro\*COBOL がどのバイトを残してもコメントに意味はないからです（「columns 73 through 80 are ignored」、8.0.5、3-2）。コメントを始めたり終えたりするのは 8 から 72 桁目だけです。リテラルが次の行に続くのは継続行で、その引用符からだけです（26、Continuation Lines、GUID-11119814；19c、2.2.7、2-10）。Cobaltite もそう読みます。END-EXEC の後は COBOL のテキストなので（「END-EXEC.    -- illegal Comment」、GUID-EA15DD4C）、そこではコメントと見なしません。
- **拒否のまま：** どの行でも 6/7 または 7/8 をまたぐ文字。リテラルの中、語の中（`:A--B` のように `--` の後も続く語を含みます）、END-EXEC の後で 72/73 をまたぐ文字。
- **COBOL 側。** Pro\*COBOL はコンパイラがソースを読む前にブロックの行をコメントにするので、コンパイラのための桁の検査（[ソースのエンコーディング](README.md#ソースのエンコーディング)）は、固定形式のブロックの行で領域の境目をまたぐ文字を上の規則に任せます。こうした行の規則は一つなので、二つの検査が食い違うことはありません。
- テスト：`pro_cobol_comment_lines_of_a_block_have_no_area_check`、`pro_cobol_multibyte_across_72_in_an_sql_comment_is_read`、`pro_cobol_sql_comments_over_lines_of_a_block`（crates/cobaltite-rules）、`pro_cobol_comment_lines_of_a_block_are_read`（apps/cobaltite-cli/tests/input.rs、`run` を通して）。
