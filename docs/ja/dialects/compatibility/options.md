# ソース中のオプション

[English](../../../dialects/compatibility/options.md) · [简体中文](../../../zh/dialects/compatibility/options.md) · 日本語

この文書は英語版 [`docs/dialects/compatibility/options.md`](../../../dialects/compatibility/options.md) の翻訳です。正式なのは英語版です。

[バージョンとサポート範囲](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

ソースの中にあるコンパイラのオプションは、それが対象とするプログラムに適用されます。`check`、`layout`、`java` でも同様です：IBM では `CBL` と `PROCESS`、Micro Focus では `$SET`、GnuCOBOL ではこれらと `>>SET` に対して cobc 3.2 が行うことです。これらは `--dialect`、`--rules`、プロジェクトのオプションの後に適用されるので、ソースの指定が優先されます。`CBL` または `PROCESS` のカードは IBM がそれを置く場所でだけ受け付けます："before the IDENTIFICATION DIVISION header of an outermost program"、"before any comment lines or other compiler-directing statements"、カードは続けて（Enterprise COBOL 6.4 Language Reference 第 113 章 PROCESS(CBL) statement、686 ページ）。つまりソースの先頭か `END PROGRAM` の後で、間にあってよいのは空行だけです。それ以外の場所ではこれらの語は名前で、プログラムの `PROCESS SECTION.` がそうです。そのようなカードのない Micro Focus のプログラムでも同じです（テスト `where_cards_are`）。

CICS トランスレータのオプションは [cics.md](../../execution/cics.md#トランスレータ-オプション) にあります：IBM の `CBL XOPTS(...)` と `CBL CICS('...')`、Enterprise Developer の `CICSECM(...)` です。後者はソースの外からだけ受け付けます（HRCDRHCDIR9K）。

- `LINKAGE` と `NOLINKAGE`、`LINKAGE=YES` と `LINKAGE=NO`（HRCORHCPRE04）はそのとおりに実行します。
- `DLI` と `EXECDLI`（GUID-32A6B455）は受け付けます。
- `OPT` と `NOOPT` は効果なしで受け付けます（CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1、1991、15 ページ）。
- `NOLINKAGE` では、パラメータを持つプログラムは CICS が入るときに拒否します。`CALL` は引数をそのまま渡します。プログラムが自分のレコードを通して EIB のどこを読むかは、EIB の中の位置で判定します（CICS TS 5.3 Application Programming Reference SC34-7402-00、38-39 ページ）。
- `NOLENGTH` を実行します：`LENGTH` を省き、データ域を持つコマンドは拒否します（CICS TS 5.3 Application Programming Guide SC34-7401-00、91 ページ；Application Programming Reference SC34-7402-00、10 ページ）。
- `FUNCTION=NOOP` のとき、Enterprise Developer がサポートしないコマンドは何もしません。`FUNCTION=ABEND` のときは `FUNC` で異常終了します（HRCORHCPRE02、HCOMCMDEVES009）。`OPTION` は効果なしで受け付けます（HRCORHCPRE05）：サポートされるコマンドのオプションで対象となるものを挙げたページはありません。Micro Focus では、Enterprise Developer のページにない API リファレンスのオプション（`DEQ` の `UOW`、`BYTEOFFSET`、`EXECUTABLE`、`READNEXT`、`READPREV`、`REWRITE` の `NOSUSPEND`）を拒否します。有効でない（COBEC1210E）のかサポートされない（COBEC1213E）のかを示すページがないためです。
- `SYSEIB`、`EXCI`、`CPSM` は、それぞれのページを挙げて拒否します（`EXCI=YES` は HRCORHCPRE07）。
- テスト：`crates/cobaltite-rules/tests/cics_translator.rs`、`crates/cobaltite-interp/tests/cics_options.rs`、`crates/cobaltite-semantics/tests/calls.rs`。

Micro Focus では、指令はソースの外からも来ます。順序はそのマニュアル（Visual COBOL 8.0 の GUID-BC811861）のとおりです。これらは Micro Focus の方言のときだけで、ほかの方言では拒否されます。プロジェクトでは、現在のフォルダはプロジェクトのフォルダです。形式をどう設定するかは下に述べます。

1. `cobol.dir`（現在のフォルダ、なければ、バージョンにより `COBDIR` の `etc` または `COBDIR` そのものにあるもの。`NOCOBOLDIR` のときは読みません）。
2. 9.0 以降、現在のフォルダとその上のフォルダの `directives.mf`。そのパターンに合うソースのためのものです。
3. UNIX のみ（規則の `platform` による）、`$COBDIR/etc/cobopt` と `COBOPT` の `-C` オプション。`cobol.dir` と次のものの間に効きます。`platform` がなければ、どちらかがあるとエラーになります。
4. `--directives` で与えたもの（例：`--directives "IBMCOMP USE(proj)"`。[シェルごとの引用符](../../using/input/README.md#quotation-marks-on-the-command-line)）または `cobaltite.toml` の `[source]` の `directives`（例：`directives = ["IBMCOMP", 'USE"proj"']`）。
5. `$SET`。

これらのファイルの場所と、拒否するもの（[検索の記録](../../evidence/README.md#mf-cobdir-place)、[設定のしかた](../../using/directives.md#cobol-dir-and-cobopt-by-version)）：

- `cobol.dir` が `COBDIR` そのものにある：3.2（COBOL for UNIX の system-reference-1-39）、Server Express 4.0 SP2 ～ 5.1（cycobc）、2.1 ～ 2.2 Update 1 と 2.3（HHBUCHCOMP09）。その `etc` にある：2.2 Update 2、2.3 Update 1 以降（HHBUCHCOMP09）。
- `cobopt` が `COBDIR` そのものにある：3.2。その `etc` にある：Server Express 4.0 SP2 以降（cycobc 10.2.2.1.1、GUID-BC811861）。
- 場所を述べるページがなければ、どちらにあるファイルも拒否します。バージョンの設定がなければ `COBDIR` そのものにあるものを、2.3 では `etc` の `cobol.dir` を拒否します。2.2 Update 2 と 2.3 Update 1 がそこを探すためです。
- `COBOPT` は、オプションか、オプションのあるファイルのパスです（Server Express 4.0 SP2 の cyaenv と cycobc 10.2.2.1.2）。パスのファイルがなければエラーです。
- `directives.mf`（9.0 の GUID-F4E050FE、10.0 の ocv1760453527613、11.0 の abv1742951388503、12.0 の yqb1776857029111）は `cobol.dir` の後、`cobopt` の前です（9.0 の yrq1743705125260、10.0 の kdj1743377586382、11.0 と 12.0 の iqb1742952353169）。その中、`cobopt`、コマンド行の `NOCOBOLDIR` は `cobol.dir` を外し、最後のものが有効です。
  - フォルダ：現在のフォルダから上へ、`@root` のあるフォルダまで。後者の指令が先です（12.0 の syf1742953090009、9.0 の GUID-10EA0775）。
  - パターン、注記、変数：12.0 の chw1776857187575、10.0 の cdq1761133693009、9.0 の tqm1743705955857。パターンは `.editorconfig` のものです（Visual Studio Code 拡張の GUID-73AE92B6）。指令の後の注記は 10.0 からです。
  - `MFCROW_CONFIG` と使う `directives.CONFIG.mf`：11.0 から（pby1745568686328）。
  - `MFCROW_DISABLE` が `Y`（9.0 の GUID-18794181、12.0 の omy1763463770907）か `true`（yqb1776857029111）なら無効です。
  - ページに述べられていないことは、ソースに効く場合に拒否します（[一覧](../../using/directives.md#directives-mf)）。
- `cobopt` と `COBOPT` の `set NAME=value` は、コンパイラーのために変数を設定します（Server Express 4.0 SP2 の cycobc 10.2.2.1.1 と 10.2.2.1.2、COBOL for UNIX の system-reference-1-39 と system-reference-2-78）。COBCPY、`MFCROW_DISABLE`、`MFCROW_CONFIG` と、`USE`、`DIRECTIVES`、`directives.mf` が使う変数に効きます。`COBDIR` と `COBOPT` では、環境の値と同じでなければ拒否します。
  - 変数は 1 行に 1 つです。`$`、引用符、空白のある値と、行の 2 つ目の変数は、それが読まれるところで拒否します。値への置き換えは、シェルがするとだけ述べられているためです（cycobc の 10.2.2.1.2）。COBCPY では最後の行だけを見て、その前のフォルダーのどれにもコピーブックがないときに拒否します。コピーブックのパスと COBCPY の順序がわからないとき（[sources.md](sources.md#cobcpy-と-copypath)）は、パスにあるコピーブックも拒否します。
  - COBCPY のフォルダーが `--cobcpy` やプロジェクトの `cobcpy` と違うときは、どれが有効かを警告で伝えます。
- テスト（`directives.rs`）：`place_of_cobol_dir_by_version_hhbuchcomp09`、`place_of_cobopt_by_version_guid_bc811861`、`cobopt_names_a_file_cyaenv`、`order_of_directives_mf_yrq1743705125260_kdj1743377586382_iqb1742952353169` とほかの `…_of_directives_mf_…`、`configurations_pby1745568686328`、`configuration_by_cobopt_cycobc_pby1745568686328`、`mfcrow_disable_guid_18794181_omy1763463770907_yqb1776857029111`、`set_lines_of_cobopt_cycobc_system_reference_1_39_system_reference_2_78`、`cobcpy_of_cobopt_instead_of_the_one_given_cycobc_system_reference_1_39`、`copybooks_by_directives_mf_and_cobopt_chw1776857187575_avm1743378378012_1_mtq1742953117195_1_system_reference_1_39`（`copybooks.rs`）、`files_of_directives_by_version_hhbuchcomp09_cycobc` と `directives_mf_of_the_guide_guid_f4e050fe_chw1776857187575_pby1745568686328`（`guide_directives.rs`）。

`COBDIR` に複数のパスがあるとき、そのどれかに、これらのファイルのうち使われることになるものがあれば拒否します（[検索の記録](../../evidence/README.md#mf-cobdir-list)）：

- パスの区切りは `;`（Object COBOL 4.1 の prwrit 1.12）または `:`（Server Express 2.0 の prcall 2.2.1.2）です。空のパスは現在のフォルダです。
- 指令のないファイルは使われません。空のもの、注記だけのもの、`cobextn:` や、ここで読まない変数の `set` だけの `cobopt` です（Server Express 4.0 SP2 の cycobc 10.2.2.1.1）。
- `cobol.dir`：`NOCOBOLDIR` のとき、または現在のフォルダに 1 つあるとき（それが先です。HHBUCHCOMP09）は拒否しません。
- `cobopt`：UNIX でだけ拒否します（GUID-BC811861）。
- `DIRECTIVES` または `USE` のファイル：現在のフォルダにあるとき、または完全なパスで書いたときは拒否しません（HHBUCHCOMP0A、HRCDRHCDIR2R）。
- `cobsql.dir` は、そのページのとおりパスに沿って探します（vpw1742952351254）。
- テスト：`cobdir_with_several_paths_hhbuchcomp09_guid_bc811861_hhbuchcomp0a`（`directives.rs`）、`cobdir_with_several_folders_hhbuchcomp09_guid_bc811861`（`guide_directives.rs`）、`cobsql_dir`（`cobsql.rs`）。

**Micro Focus のソースの形式。** `SOURCEFORMAT` と `DIALECT` は、ソースの外でも `$SET` でも、ソースを読む形式を決めます。

- 順序：まず `--format` または `cobaltite.toml` の `format`、次に上の順序で各指令、最後に `$SET` です。
- `SOURCEFORMAT` はどこでも与えられます（HRCDRHCDIR63）。
- `DIALECT` は ACU、RM、SAA1、SAA2 以外はすべて FIXED にします（HRCDRHCDIR2P。RM は GUID-FFB75D4D。HRCDRHCDIR63 は ENTCOBOL を挙げています）。レベル 11 でそうするのは ANS85、BS2000、BS2000-OFFLOAD、ISO2000 だけです（Server Express 2.2 SP1 の cyadir）。同じ行では `SOURCEFORMAT` と書かれた順に効きます。
- `$SET DIALECT` は COBOL のコードの第 1 行目の前でだけ許され、それより後では、設定を何も変えない場合でも拒否します：
  - そのページには「$SET：初期」とあります（HRCDRHCDIR2P）；
  - 「Initial」は、COBOL のコードの第 1 行目の前の `$SET` 文でのみ使用可能という意味です（Object COBOL 4.1 と Server Express 2.0 の cyadir）。
- コマンドラインでは、`--format` にこれらの指令と違う形式を指定することはできません。
- TERMINAL はここでは読めません。ソースを別の形式で読むのではなく、拒否します（`$SET` でも同じです）。

テスト：`source_format_from_outside_the_source`、`source_formats_which_are_not_read`、`micro_focus_dialects`。

指令ファイルと `cob` のオプション：

- `DIRECTIVES`、`DIR`、`USE` は、それがある所で指令ファイルを読みます：1 行に 1 つ以上の指令を書き、行頭の `&` は注釈です。ファイルは現在のフォルダ、なければ `COBDIR` で探し、名前に拡張子がなければ先に `.dir` を試します（HHBUCHCOMP09、0A）。
- IDE のプロジェクトの `DIALECT` は読みません。
- `cob` のオプションのうち、これらのファイルにある `-C` だけを読み、その文は `$SET` の後と同じです（Visual COBOL 11.0 の HRCDRHCDIR13）：単一引用符、二重引用符、または引用符なしで書けます（Visual COBOL 11.0 の HRCDRHCDIR13、4C、50、BT、8.0 の GUID-5A026D58、Server Express 2.0 の cyadir と prprep）。
- `-CNOMF` のように文と続けた `-C` はどのマニュアルにもなく、読みません。そこにあるほかのオプションが何を設定するかは述べられていません（Visual COBOL と Enterprise Developer 3.0 の BKCYCYAENV、Net Express 3.0 の fhname にもありません）。
- これらのファイルはソースのエンコーディング（`--encoding`、たとえば Shift_JIS や EUC-JP）で読みます。その文字でないバイトはエラーです。単一引用符で囲んだファイル名（`USE'name'`）は拒否します。調べたページは二重引用符かかっこしか認めていないためです（HRCDRHCDIR0X）。単一引用符で囲んだほかのパラメータ（`OOCTRL'-W'` など）も拒否し、`cob` の `-C` のテキストの中でも同じです。`cob` の `-C name=value` は `name(value)` として読みます（cycomp 6.5.1、[evidence.md](../../evidence/micro-focus.md#mf-directive-quotes)）。選んだレベルのマニュアルにない `cobol.dir` の指令は、Enterprise Developer 2.1 ～ 2.3 と Server Express 4.0 SP2 では注意 `PRT002` を出して飛ばします。これらのコンパイラはそれを飛ばしてコンパイルを続けるからです。ほかのレベルでは拒否します（HHBUCHCOMP09、[evidence.md](../../evidence/micro-focus.md#mf-directive-files)）。

Micro Focus の指令の書き方（Visual COBOL 11.0 の HRCDRHCDIR0X と HHBUCHCOMP08）：

- パラメータは引用符か括弧に入れ、どちらも同じです。括弧の中には空白を入れられません。
- 指令名の前に `/` を付けられ（例：`/NOTRUNC`）、ほかの方言ではこれは解されません。
- 固定形式と可変形式では `$SET` の `$` は 7 桁目、自由形式では 1 桁目です（それ以外は拒否。[input.md](../../using/input/README.md#micro-focus-の指令) を参照）。`$SET` の行はピリオドで終われません。
- `CONSTANT name` は括弧に入れた 0 か正の整数、または引用符に入れた文字を取ります。
- `DEFINE name` は括弧に入れた符号付きでもよい整数、`TRUE` か `FALSE`、または引用符に入れた文字を取り（GUID-57C303C9）、その値を `>>DEFINE name AS PARAMETER` に与えます。値は `$SET` からでも、ソースの外の指令からでも来ます。このとき `TRUE` と `FALSE` は `B'1'` と `B'0'` です。
- 名前と値をまとめて括弧に入れた `CONSTANT(name(3))` と `CONSTANT(name "x")` は、外側の括弧がないものと同じです（HRCDRHCDIR24）。`DEFINE` にはこの書き方のページがないので拒否します。名前がないもの、値が括弧にも引用符にも入っていないものも拒否します。
- ページに挙がっていても、ここにそれを行う規則がない値は、理由を付けて拒否します：`SEQUENTIAL"ADVANCING"` と `"ANSI"`（HRCDRHCDIR5X はそのようなファイルの名前しか述べていません）。

Visual COBOL 11.0 で構文図のある 369 の指令（同義語を含めて 376 の名前、430 ページ中 371 ページ、HRCDRHCDIR01）を 1 つずつ、名前、`NO` の形、パラメータの値でここのオプションと照らし合わせました。そのうち 62 は .NET と JVM のコード用（`IL…`、`JVM…`、`JAVA-…`、`DOTNET`、`MANAGED-FNC-PARAM-BY`）で、Cobaltite はそのようなコードを生成しません。ここに規則のない指令は未知の指令として拒否します。

**すべての指令を 1 つずつ実測。** Visual COBOL 11.0 日本語マニュアルにページがある 277 個の指令のうち、185 個は受け付け、34 個は一部を拒否、58 個は全体を拒否します。`NCHAR` と `JAPANESE` を拒否するのはレベル 1 だけで、`DBSPACE"MIXED"` は 2.3 Update 1 から受け付けます。拒否される形式にはすべて理由が付きます。理由なしで拒否されるのは、ページが許さない形式だけです（下記参照）。

テストの方法：

- 各指令を小さなプログラムに対して `cobaltite check --dialect MF --directives "…"` で与え、`$SET` でも与えました。どちらも結果は同じでした。
- テストした形式は、値なしの形式、`NO` 形式、典型的な値 1 つ、およびページのパラメーターに挙げられたすべての値で、合計 800 個です。
- `crates/cobaltite-rules/tests/mf_directives.rs` には指令ごとに 1 行あり、ページ ID、結論、拒否される形式、受け付ける形式を記しています。

全体を拒否（`NO` 形式以外のすべて）：

- 33 個は .NET と JVM のコード用で、Cobaltite はこれを生成しません：`DOTNET`、`ILSTATIC` とほか 31 個の `IL…` 指令。
- ほかの 25 個。理由はこの節または `options.rs` のテストにあります：

| 指令 | ページ | 指令 | ページ |
|---|---|---|---|
| `ACTUAL-PARAMS` | HRCDRHCDIR11 | `IXNUMKEY` | HRCDRHCDIR3X |
| `AMODE` | HRCDRHCDIR9E | `LNKALIGN` | HRCDRHCDIR48 |
| `BS2000` | HRCDRHCDIR1K | `NLS` | HRCDRHCDIR4L |
| `CALL-RECOVERY` | HRCDRHCDIR1M | `ODOOSVS` | HRCDRHCDIR8Z |
| `CMPR2` | HRCDRHCDIR8K | `OLDREADINTO` | HRCDRHCDIR4R |
| `DATA-CONTEXT` | HRCDRHCDIR2D | `PCOMP` | HRCDRHCDIRC1 |
| `DB2` | HRCDRHCDIR7Z | `PROTECT-LINKAGE` | HRCDRHCDIR5A |
| `DG` | HRCDRHCDIR2O | `SIGN-FIXUP` | HRCDRHCDIR98 |
| `FASTCALL` | HRCDRHCDIR30 | `USE` | HRCDRHCDIR74 |
| `FCDREG` | HRCDRHCDIR34 | `WB2` | HRCDRHCDIR79 |
| `INITCALL` | HRCDRHCDIR3Q | `WB3` | HRCDRHCDIR7A |
| `ISO2002` | HRCDRHCDIR3V | `WB` | HRCDRHCDIR78 |
| `IXNLSKEY` | HRCDRHCDIR3W | | |

一部を拒否（一部の値、またはデフォルトでオンの指令の `NO` 形式）：

| 指令 | ページ | 拒否する形式 |
|---|---|---|
| `ALPHASTART` | HRCDRHCDIR15 | 値なしまたは数でないもの。255 を超える数（Cobaltite の制限） |
| `ANS85` | HRCDRHCDIR18 | `NOANS85`、`ANS85"SYNTAX"` |
| `ASSIGN-PRINTER` | HRCDRHCDIR1E | 値なし（[option-effects.md](option-effects.md)） |
| `CALLFH` | HRCDRHCDIR1N | `"ACUFH"`、`"FHREDIR"`、ユーザー独自のハンドラー |
| `CALLSORT` | HRCDRHCDIR1P | 値なし |
| `CHECKDIV` | HRCDRHCDIR1U | `"ILZERO"` |
| `DATACOMPRESS` | HRCDRHCDIR2E | `"1"`、`"3"` |
| `DBCS` | HRCDRHCDIR2I | 値なし |
| `DE-EDIT` | HRCDRHCDIR2K | 値なし、`"1"` と `"2"` 以外の値。`"1"` で内容がすべて数字ではない場合（[option-effects.md](option-effects.md)） |
| `DEFAULTCALLS` | HRCDRHCDIR2M | `"0"` と `"1024"` 以外のすべての数。2.1 より前の `"1024"` |
| `FDCLEAR` | HRCDRHCDIR35 | `"2"`、`"3"` |
| `FILETYPE` | HRCDRHCDIR37 | `"1"`、`"3"` ～ `"6"`、`"8"` ～ `"20"`、`"22"` 以上、2.2 Update 2 より前の `"21"` と、2.2 Update 2 でファイルに `FILE STATUS` があるときの `"21"`（[rm-files.md](../../using/rm-files.md)） |
| `IDXFORMAT` | HRCDRHCDIR3N | 値なし、`"2"`。`"0"`、`"8"`、2.2 Update 2 以降の `"21"` 以外の値は索引ファイルを開くところで拒否（[execution.md](execution.md#micro-focus-のファイル-ハンドラー構成)） |
| `JAPANESE` | HRCDRHCDIR8V | `"1"` |
| `KEYCOMPRESS` | HRCDRHCDIR40 | `"1"`、`"2"`、`"4"` |
| `LINKALIAS` | HRCDRHCDIR0Z | 値なし、`"PARAMDISJOINT"`、`"NONE"` |
| `LITVAL-SIZE` | HRCDRHCDIR47 | `"4"` を超える値。アドレスが 8 バイトのときはどの値も |
| `LOCKTYPE` | HRCDRHCDIR4A | 値なし、`"1"` |
| `NCHAR` | HRCDRHCDIR4J | `"1"` |
| `OOCTRL` | HRCDRHCDIR4U | `-F` |
| `PERFORM-TYPE` | HRCDRHCDIR53 | `"MVS"` |
| `RM` | HRCDRHCDIR5R | `"BEEP"` |
| `SEQUENTIAL` | HRCDRHCDIR5X | `"ANSI"` |
| `SWITCH-TYPE` | HRCDRHCDIR6V | `"3"` |
| `SYMBSTART` | HRCDRHCDIR6W | 値なしまたは数でないもの。255 を超える数（Cobaltite の制限） |
| `SOURCEFORMAT` | HRCDRHCDIR63 | 値なし、`"TERMINAL"` |
| `XOPEN` | HRCDRHCDIR7E | `"1"`（ページにないレベル） |
| ほか 4 個 | | `NO` 形式のみ、次のリストを参照 |

デフォルトでオンの指令の `NO` 形式と値なしの `COMP` は、ページに従って 1 つずつ判定しています：

- 受け付けて実装：
  - `NOALTER`（HRCDRHCDIR16）：`ALTER` を拒否します。ページはプログラムにそれがないとしか書いていないためです。
  - `NOBWZSTAR`（1L）：PICTURE に `*` がある項目の `BLANK WHEN ZERO` はエラー `check.data.bwz-star` で、その句で報告し、データ部のどの節でも同じで、何も実行しません（Server Express 1.0 から 2.2 SP1 の cyadir は "rejected"、Enterprise Developer 2.1 から 11.0 の HRCDRHCDIR1L は「使用できない」）。`BWZSTAR` では、ゼロのとき項目は空白になります。省略値はレベル 12 から `BWZSTAR`（Server Express 4.0 から 5.1 の rhcdir1l、HRCDRHCDIR1L）、レベル 11 までは `NOBWZSTAR`（cyadir）です。Object COBOL 4.1 以前では `BWZSTAR` に `EARLY-RELEASE` が要るので、そこでは拒否されます。
  - `NOIOCONV`（3U）：`READ INTO` と `WRITE FROM` は集団項目として転記します。このページにない `RETURN INTO` は `MOVE` の規則に従います。
  - どちらの形でも、`FD` または `SD` に `RECORD VARYING` があれば、`READ INTO` と `RETURN INTO` は集団項目として転記します（HRLHLHPDFB04、`READ` は X3.23-1985 VII-45）。行順ファイルではこの句に効果がないため（HRLHLHPDF40I）、対象外です。この句がなくレコード記述が一つのとき、`INTO` はレコードの `MOVE` です。`HOSTFD` でも同じです：[ガイド](../../using/read-into.md)を参照。
  - `NOQUAL` と `NOQUALPROC`（5B、5C）：修飾された名前、または修飾された手続き名を拒否します。ページはソースにそれがないとしか書いていないためです。
  - `NOTERMPAGE`（6Y）：報告書の最後のページを埋めません（下の TERMPAGE を参照）。
  - `NOREWRITE-LS`（5Q）：行順ファイルの `OPEN I-O` を拒否します。ページが `$SET` での指定を認めないため、ソースの外からだけ受け付けます。
  - `NOCOBOLDIR`（1Y）：`cobol.dir` を読みません。同じ理由で、ソースの外からだけ受け付けます。
  - `NOCHECKDIV`（1U）、`NOPARAMCOUNTCHECK`（51）、`NOPRESERVECASE`（C9）：下記の「未定義の場合は起きたときに拒否」を参照。
  - `NOKEYCHECK`（3Z）と値なしの `COMP`（1Z）：下記の「実行時の指令、第 2 弾」を参照。
- 受け付けるが効果なし（求める動作がここでの動作と同じため）：
  - `NOCANCELLBR`（1Q）：`COPYLBR` のときだけ効きますが、ここでは `.lbr` ライブラリを読みません。
  - `NODETECT-LOCK`（2N）：ここでは他のプログラムのレコードロックは見えません。
- ソースを読むときにページどおり行うもの：
  - `CONVSPACE`（26）はレベル 9 からあり、そこでの既定です（レベル 8 までは拒否し、ソースはそのままです）。`NODBSPACE` のとき：ソースの 2 バイト空白をそれぞれ 1 バイト空白 2 つにします。リテラルの中でもほかの場所でも同じです。UTF-8 のソースでは、空白の個数が効く場所で拒否します。
    - 2 つにするのは、`NODBSPACE` では 2 バイト空白が「two ASCII space characters (x"2020")」だったからです（2J）。これで行のバイト数と桁は変わりません。
    - UTF-8 では拒否します：U+3000 は UTF-8 で 3 バイトあり、したがって 3 桁で、いくつの 1 バイト空白になるかを述べたページはありません（[evidence.md](../../evidence/README.md#convspace-utf8)）。そのまま残し、個数が効く場所ではプログラムを実行しません：一連番号領域か標識領域の中、リテラルの中、行のほかのテキストの前（プログラムテキストに入り込む 73、74 桁目のテキストも）です。注釈行、`*>` の後のテキスト、識別領域、後ろが空白だけの場合は拒否しません。`NOCONVSPACE` か `DBSPACE` なら常にそのままです。
    - `DBSPACE`（`MF"7"` より上の既定。[レベル 8 と 9 の製品](option-effects.md#製品ごとの-dbspace)）では、ページのとおり何もしません（「only has an effect when the DBSPACE Compiler directive is off」）。
    - `$SET DBSPACE` と `NODBSPACE` はその行から効きます。`DBCS"2"`、`SAA`、値のない `VSC2` と 1 より大きい `VSC2`、`COBOL370`、7 より上の `MF` と、レベル 12 からの `ENTCOBOL`、`OS390`、`MVS` は `DBSPACE` を設定します（2I、2J、76、8L、9D、91、8Y）。ただし、レベル 8 と 9 の製品では `MF` は設定しません。
    - ページはどのバージョンも同じです：Visual COBOL 8.0 と 11.0 の HRCDRHCDIR26、Object COBOL 4.1、Server Express 2.0、4.0 SP2 の cyadir（テスト `double_byte_spaces_of_the_source`）。
  - `NOCONVSPACE`（26）：2 バイト空白はそのままです。
- 拒否（ページにある理由付き）：
  - `NOCANCEL`（CF）：ページは何をするかを述べていますが、Micro Focus の内部使用のために予約され、Micro Focus が提供するソース コードに現れるとも述べています。
  - `NOCSI`、`NOFASTSORT`、`NOFCD3`（2A、32、8P）：COBOL システム用に予約されています。

**報告書の最後のページ（TERMPAGE、HRCDRHCDIR6Y）。** デフォルトの `TERMPAGE` のとおり、`TERMINATE` は最後のページを `PAGE LIMIT` まで空行で埋めるようになりました。

- 以前は最後のページを埋めておらず、デフォルトとしては誤りでした。
- `NOTERMPAGE` では埋めません。
- `crates/cobaltite-interp/tests/reports.rs`（`last_page_of_micro_focus`）で両方をテストしています。

ページが許さない 50 個の形式も理由なしで拒否されますが、これは正しい動作です。例：必要な値のない指令（`ARITHMETIC`、`DIALECT` など）、ページにない値（`MFSYNC"1"`、`FDCLEAR"0"` など）。`ADDRSV`、`ADDSYN`、`MAKESYN`、`OVERRIDE`、`REMOVE` は語がないとコマンドがエラーで終わります。

既定値と理由：

- デフォルトの `CALLFH"EXTFH"` は、値なしの `CALLFH` と同じく受け付けます。
- デフォルトの `NOILSTATIC` と `NODOTNET` は受け付けます。`ILSTATIC` と `DOTNET` は、ほかの `IL…` 指令と同じく .NET と JVM のコード用として拒否します。
- 理由を付けて拒否するもの：`CALLFH` のほかの値、`AMODE"24"`、`"31"`、`"64"`。

**ページによる拒否。** 各ページが許すものは受け付け、拒否の理由にはそのページを記します。

- 受け付けるもの：
  - `INITIAL"1"`（GUID-757FB533）、既定値：`IS INITIAL` のプログラムは入るたびに `DEFAULTBYTE` で埋められ、次に `VALUE` を得ます。ここではそのとおりにしています。`INIT-BY-TYPE` と一緒なら順序によらず拒否します。ページが両者の併用をエラーとしているからです。`INITIAL"2"` は拒否のままです。
  - `SSRANGE"3"`（HRCDRHCDIR6Q）：IBM の `SSRANGE(ZLEN)` と同じく、プログラムの実行時に部分参照の長さが 0 になってもかまいません。長さがリテラルの 0 ならやはりエラーです。Java は IBM のときと同じくそれを実行します。下記の `SSRANGE(ZLEN)` を参照。
  - `SSRANGE"1"`、`"2"`、値のない `SSRANGE`（HRCDRHCDIR6Q）：`"2"` と `"3"` は、連絡節の項目の部分参照が項目の中で終わるかどうかを検査します。`"1"` と既定の `NOSSRANGE` では、引数のレベル 01 の終わりまで届きます。値がなければ 3.0 からは `"2"`、それより前は `"1"` です（[影響を受けるプログラム](../../using/directives.md#ssrange)）。
  - `COMP"DISPLAY"`（HRCDRHCDIR1Z）：`COMP` の項目は `DISPLAY` になります。`COMP"BINARY"` で 2 進の項目に戻ります。
  - `LITVAL-SIZE"1"` から `"4"`（HRCDRHCDIR47）：`SIZE` のない `BY VALUE` の数字リテラルをそのバイト数で渡します。アドレスが 8 バイトのときは拒否します。そのときリテラルは 8 バイトのシステム領域を満たし（HRLHLHPDF804）、どちらが効くかをどちらのページも述べていないからです。
  - レベル 12 以下の `ANALYZE`、`EANIM`、`EDITOR`、`GANIM`、`LOGICOPT`、`RNIM`、`STRUCT`、`XNIM`（Object COBOL 4.1 の cyadir）：`COBOLDIR` と同じくコマンド行と指令ファイルから受け付けます。ツール用で、項目が禁じているのは `$SET` だけだからです。`CICS-CPY`、`CICSOPT`、`CICSOPTIMIZE` は CICS の BLL セルの扱いを変えるので拒否のままです。
- より狭い理由で拒否するもの：
  - `COMP` が 2 進でないときの `COMP (n)` または `COMPUTATIONAL (n)`：`COMP"DISPLAY"`、`COMP"PACKED"`、`COMP"UNPACKED"`、`MS` と一緒にすると実行前に COBCH1804（afs1742953264826、"A non-BINARY usage should not have a length specifier"）で拒否されます。`COMP"BINARY"`、またはそれを設定する方言（`DIALECT"MF"`、`DIALECT"ACU"`）なら許されます。これらの指令は `BINARY (n)` と `COMP-4 (n)` を変えません。
  - `PICTURE` の記号を指す `CURRENCY-SIGN`（HRCDRHCDIR2B）。ページが認めていません：数字、大文字・小文字の `A B C D E G L N P R S V X Z`、`+ - , . * / ; ( ) " =`。`CURRENCY SIGN` 句の規則によります（Visual COBOL 11.0 の UzGKIpm87v9hkZzljl_NVA。方言によってはそこで認められる `C`、`L`、`R` も拒否します）。記号でない小文字（`"97"` から `"122"`）も拒否します。同じページに「小文字の英字は不可」の方言があり、小文字の記号を大文字として扱うためです。128 以上のコードは ANSI コード ページが分からないので拒否します。`"92"`、すなわちバックスラッシュ（Shift-JIS の円記号）は受け付けます。
  - `CURRENCY-SIGN` がないとき、PICTURE の通貨記号は `$` だけで、HRCDRHCDIR2B（Enterprise Developer 2.3）の省略値 `CURRENCY-SIGN"36"` によります。`\` と `¥` はそのとき PICTURE の誤りになります。`CURRENCY-SIGN"92"` では `\` だけです。Shift_JIS のソースでは、円記号と表示されるバイト X'5C' がそれで、編集ではそのバイトが入ります。
  - COBOL コードの最初の行より後の `DBCHECK` と `NODBCHECK`（HRCDRHCDIR2H、「Initial」）。
- ページを記す理由：`BS2000`（Server Express 4.0 SP2 と Net Express 5.0 の lhdsni01 が動作の変わる構文を挙げ、残りは Siemens のマニュアルに譲る）、`SWITCH-TYPE"3"`（6V）、`CHECKDIV"ILZERO"`（Visual COBOL 12.0 の Z6vC1BSsRIsd7rmAXRBZ4A：JVM COBOL だけ）、`DEFAULTBYTE"255"`（2L）、`FDCLEAR"2"` と `"3"`（35）、`NOCANCEL`（CF）、`TRUNCCALLNAME`（99）、`TRUNCCOPY`（9A）、`COPYEXT`（27）の範囲外の値。
- `CHECKDIV"ANSI"` のゼロ除算は起きたときに拒否します：次の段落を参照。
- テスト：options.rs の `micro_focus_directives_of_the_audits_t0204`、mf_directives.rs の各行、`micro_focus_parts_of_length_0_hrcdrhcdir6q`（interp の options.rs）、`literal_value_size_hrcdrhcdir47` と `comp_display_hrcdrhcdir1z`（interp の micro_focus.rs）。調べた記録：[evidence.md](../../evidence/micro-focus.md#mf-directive-audit-2026-12-22)。

**未定義の場合は起きたときに拒否。** 次の指令は受け付けます。ページが未定義とする場合は、指令を最初から拒否するのではなく、プログラムがその場合に達したとき（または実行の開始前）に拒否します。

- `CHECKDIV`、`CHECKDIV"ANSI"`（既定値）、`"ISO2002"`、`NOCHECKDIV`（Visual COBOL 12.0 の Z6vC1BSsRIsd7rmAXRBZ4A、HRCDRHCDIR1U）：
  - `ON SIZE ERROR` のないゼロ除算は「未定義の結果で続行」し、`NOCHECKDIV` では「動作は未定義」です；
  - そのため起きたときに拒否し、それまでの処理はそのまま行います。`run`、コンパイルしたプログラム、Java のどれも同じテキストで拒否します（規則 `run.division-by-zero = "undefined"`、今は `MF-run.toml` の既定値）；
  - `ON SIZE ERROR` のないほかのサイズ エラーは、これまでどおり受け取り側をそのままにします。`ON SIZE ERROR` があれば何も変わりません。指令はそこでは「効果がない」ためです；
  - `CHECKDIV"COBOL370"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"`、`"OSVS"`、`"VSC2"` はエラーで実行を終え、`"ACOS"` は被除数を与えます。これまでと同じです。
- `COMP"PACKED"`（HRCDRHCDIR1Z）：符号付きの `COMP` 項目は符号のニブル付きのパック 10 進数で、`COMP-3` と同じです。`COMP"BINARY"` で 2 進数に戻ります。符号なしの `COMP` 項目と集団の `USAGE COMP` は拒否します。符号なしのパック項目には符号のニブルがなく、`COMP-6` の形になりますが、`COMP` ではこの形にまだ対応していないためです。
- `COMP"UNPACKED"`（Enterprise Developer と Visual COBOL 2.3 Update 2 から）：`COMP` 項目は RM/COBOL 12 の `COMP` のバイトを持ちます。1 バイトに 1 桁（00h から 09h）で、符号付きの項目は桁の後に符号バイトを持ち、負は 0Dh、正は 0Ch です。符号なしの項目は符号バイトを持ちません。
  - 根拠：zms1742952256573 と HRCDRHCDIR1Z（`COMP` のページ）、ldo1742952238637 と BKCGCGRMDF（`DIALECT"RM"` のデータ型）、RM/COBOL User's Guide 12 の付録 C、461-462 ページ（`S9(3)V99` の `-731.24` は `07 03 01 02 04 0D`）。調査の記録は[証拠](../../evidence/micro-focus.md#mf-comp-unpacked-assign-printer)にあります。
  - 09h より大きい数字バイト、または 0Ch と 0Dh 以外の符号バイトを持つそのような項目を読むと、その場所で拒否します（未規定の点 UDI016、どのレベルでも拒否）。`run` もコンパイルしたプログラムも同じテキストです。それより前の部分は実行されます。そのような項目では字類条件 `NUMERIC` は偽です（HRLHLHPDF60H。RM/COBOL 12 Language Reference、219 ページ）。
  - 2.3 Update 2 より前の `COMP` のページにはパラメータがないので、ほかの値と同じくそこでは拒否します。`COMP"BINARY"` で 2 進項目に戻ります。
  - コンソールへの `DISPLAY` は符号なしの項目を表示します。符号付きの項目は、分離した符号の位置を書いたページがないので拒否します（未規定の点 UDT049、どのレベルでも拒否）。画面への `DISPLAY`（`AT`、`UPON CRT`）は、単独でも集団項目の中でも、どちらも拒否します。そこでの基本項目は `USAGE DISPLAY` でなければならないからです（HRLHLHPDF80D）。そのような項目の一部（`U(1:3)`）はどちらでも拒否します。
  - Java は、これらのバイトを検査しないので、それを含むプログラムを翻訳時に拒否します。
- `SYMBSTART"n"`（HRCDRHCDIR6W）：`SYMBOLIC CHARACTERS` の番号を n から数えます。n は「使用する番号」です（Object COBOL 4.1 の cyadir も同じ）。
  - `"0"` は旧製品用：`bee is 67` はページの例のとおり `C`。既定の `"1"` は ANSI 用：`B`。
  - ほかの数も同じように数えます：`"2"` では `bee is 67` は `A` で、n より小さい番号は文字がなく、エラーです。
  - 255 を超える数は拒否します。Cobaltite の制限です。
- `ALPHASTART"n"`（HRCDRHCDIR15）：`ALPHABET` 句の番号を n から数えます。n は「使用する番号」です（Object COBOL 4.1 と Server Express 4.0 SP2 の cyadir も同じ）。
  - 既定の `"1"` は ANSI 用：`ALPHABET A1 IS 66` は `A` を先頭にします。`"0"` ではページの例のとおり `B` です。
  - ほかの数も同じように数えます：`"2"` では 66 は `@` で、n より小さい番号は文字がなく、エラーです。
  - 255 を超える数は拒否します。Cobaltite の制限です。
  - `CLASS` 句の番号は、この指令にかかわらず 1 から数えます。HRLHLHPDF205 が指令と結び付けているのは `ALPHABET` の番号だけです。
  - HRLHLHPDF205 の概要「0 または 1 のどちらで始まるか」は指令のページが挙げる 2 つの値を挙げたもので、ほかの値を拒否してはいません。
  - テスト：`directives_of_older_compilers`（interp micro_focus.rs）、`alphabet_numbers_from_alphastart_hrcdrhcdir15`（Java）、`micro_focus_rest_of_the_list`（options.rs）。
- `NOPARAMCOUNTCHECK`（HRCDRHCDIR51）：プログラムは `USING` のすべてのパラメーターを受け取る必要があります。既定値は `PARAMCOUNTCHECK` で、`NOPARAMCOUNTCHECK` を設定する `DIALECT` はありません（`DIALECT"RM"` は `PARAMCOUNTCHECK` を設定します）。
  - `run` は、引数の少ない `CALL` を起きたときに拒否します。ページはそのとき `PARAMCOUNTCHECK` を求めているためです。
  - `LINKAGE SECTION` のある主プログラムも `PARAMCOUNTCHECK` を必要とします。`run` は、`USING` のパラメーターが記憶域を得られない場合に限り、実行の開始前に拒否します。`COMMAND-LINE-LINKAGE` や記述の `parm` と `parameters` が与えるパラメーター、`USING` のない `LINKAGE SECTION`、実行が EIB と COMMAREA を与える CICS のプログラムはそのまま実行します。
  - Java とコンパイルしたプログラムは引数の数を調べないので、`NOPARAMCOUNTCHECK` でパラメーターのあるプログラムは変換時に拒否します（コンパイルしたプログラムでは CICS のプログラムも）。
- `NOPRESERVECASE`（HRCDRHCDIRC9；ED 2.1 HRLHLHPDFC0G）：`XML GENERATE` が書くデータ名は「COBOL が通常行うように」大文字になります。`NAME OF` が与える名前は書いたとおりです。`$SET` ではどこにでも書けますが、ここではプログラムの間だけです。2.3 まではこれが既定値なので（2.1 ～ 2.3 の HRCDRHCDIRC9。`MF:LEVEL-16`、`MF:LEVEL-17`）、そこでは `PRESERVECASE` を与えない限り `AS` のない `PROPERTY` を拒否します。2.3 Update 1 からは `PRESERVECASE` が既定値です（テスト `preservecase_default_until_2_3_hrcdrhcdirc9`）。
  - これがあると `JSON GENERATE` は拒否します。ページは `XML GENERATE` しか挙げていないためです。
  - これがあると `AS` のない `PROPERTY` は拒否します。ページはそのときプロパティの外部名を大文字にしますが、ここではそうしないためです。`AS` があれば定数が外部名を与えるので（GUID-AD6B1202）、受け付けます。
- `LITVAL-SIZE`（「$SET：任意」、HRCDRHCDIR47）は後の `CALL` に効きます。プログラムの中でも同じで、[どこにでも書けるほかの指令](option-effects.md)と同様です。
- `DBSPACE"MIXED"`（2J）は受け付けます（2.3 Update 1 から）。「Micro Focus の国別項目と DBCS 項目」を参照。`RWHARDPAGE` は受け付けます。「報告書のページと Initial の指令」を参照。`DIRECTIVES-IN-COMMENTS` は受け付けます。「注記行の指令」を参照。`SPZERO`（64）は受け付けます。「SPZERO」を参照。
- テスト：options.rs の `micro_focus_run_time_refusals_t0205` と mf_directives.rs の各行。interp の micro_focus.rs の `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a`、`comp_packed_hrcdrhcdir1z`、`symbolic_characters_from_zero_hrcdrhcdir6w`、`parameter_count_check_hrcdrhcdir51`、`names_upper_case_without_preservecase_hrcdrhcdirc9` と、micro_focus_probes.rs の PROBE14。cobaltite-java の micro_focus.rs の `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a` と `parameter_count_check_off_hrcdrhcdir51`。cobaltite-cli の compile.rs の `parameter_count_check_off_is_not_supported` とプログラム `division-undefined-mf.cbl`。

**実行時の指令、第 2 弾。** 監査で残っていた指令をさらに 4 つ受け付けます。ページが定めていない場合は、プログラムがそこに達したときに拒否します。

- 値なしの `COMP`（HRCDRHCDIR1Z）：2 進の `COMP` 項目のコードは「数値オーバーフローの場合に ANSI 規格ではない方法で動作」し、その方法をページは述べていません。
  - `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE`（`ON SIZE ERROR` の有無を問わない）または `MOVE` が、2 進の項目（`COMP`、`COMP-4`、`BINARY`）に収まらない数を格納するときに拒否します。`ACCEPT`（`FROM DATE` など、環境）と `INITIALIZE ... REPLACING` も同じです。2 進の項目への `UNSTRING` と 1 行の `ACCEPT` は、Micro Focus ではもともと拒否します（項目は「USAGE DISPLAY でなければならない」）。収まる数は指令なしと同じに格納します。
  - 算術以外の格納と `COMP-4`、`BINARY` も対象とする理由、「COMP 項目を COMP-X として扱う」が結果を定めない理由：[evidence.md](../../evidence/README.md)。
  - `COMP"DISPLAY"` か `"PACKED"` と一緒では効きません（「COMP は無効」）。デフォルトは `NOCOMP` で、`$SET` は最初のプログラムの前だけです（「最初の行」）。
  - Java とコンパイルしたプログラムはこれを検査しないので、これを指定したプログラムを拒否します。
- `NOKEYCHECK`（HRCDRHCDIR3Z）：ファイル ハンドラーは `OPEN` で索引ファイルのキーを検査せず、一致しないキーを明示的に参照する入出力だけが 3/9 になります。
  - Micro Focus のプログラムが作成するファイルはキーの記録で始まり、`OPEN` はそのキーを比べます。デフォルトの `KEYCHECK` では、違うキーは 39 です。副キーの順序は問いません。影響を受けるプログラムと、既存のファイルを作り直す方法は、[索引ファイルとそのキー](../../using/indexed-files.md)にあります。
  - `NOKEYCHECK` ではその `OPEN` は 00 で、`READ` か `START` の `KEY` にファイルにないキーを書くと 39 です。Object COBOL 4.1、Net Express 3、Server Express 2.0 では `OPEN` で 39 になります。Net Express 4.0 と 5.0 にはこの指令のページがないので、Net Express 5.1 と同じ扱いです。レコードキーが違う場合は、それを書かずに使う文で拒否します。そのとき何が起こるかをページが述べていないからです。これは[マニュアルが定めていない動作](../../unspecified-behaviour.md)の点 `URR055` で、どのレベルも受け入れません。
  - `NOKEYCHECK` では、プログラムはファイルの副キーの一部だけを書けます（Server Express 4.0 SP2 の mgfile）。ファイルは残りのキーを、順序と一意性とともに保ちます。
  - キーの記録がないファイル（古い版、ほかの方言、ほかのツールが作成したもの）は自分のキーを示しません。見つかるのはレコードと矛盾するキーだけです。たとえば `DUPLICATES` のないキーに同じ値が 2 回あるときです。その場合は 39、`NOKEYCHECK` では拒否（`URR055`）で、`SORT` と `MERGE` の `USING` でも同じです。
  - `run`、コンパイルしたプログラム、Java は同じ動作です。`$SET` はどこでもよく、ここではプログラムの間です。
- `SWITCH-TYPE"2"`（HRCDRHCDIR6V）：ISO 2002 のスイッチで、実行単位のすべてのプログラムが共有します。
  - A が設定したものは A が B を呼び出すと B に見え、B が設定したものは B が戻ると A に見えます。A が終了したときに活動中だったプログラムには A の設定が見えます。
  - 「A が終了してから B が呼び出されると、A で変更された内容は失われます」が、何が残るかをページは述べていません。A の終了後に呼び出されたプログラムが、最後に A が設定したスイッチを読むと、`run` は拒否します。
  - 実行に複数のプログラムがあるとき、Java とコンパイルしたプログラムはこれを指定したスイッチの `SET` を拒否します。`"3"` は拒否のままです。`"2"` を設定する `DIALECT"BS2000-OFFLOAD"` は、ほかの指令のために拒否のままです。
- `STICKY-LINKAGE"2"`（HRCDRHCDIR6S）：呼び出しは連絡節のすべてのレコードのリンクを保ちます。呼び出しが渡さないパラメーターも同じです。ただしプログラムが初期状態（最初の呼び出し、`CANCEL` の後）のときは、リンクはありません。
  - ページの例は「プログラムの終わりまで正常に実行されます」。`run` とコンパイルしたプログラムはそうなります。Java はクラスのフィールドにリンクを保ちます。パラメーターを渡さない呼び出しでテストしています。
  - パラメーターを `BY CONTENT` で渡した呼び出しから保たれたリンクは、その呼び出しのために作ったコピーを指し、呼び出しの後の内容をページは述べていません。`run` はそのリンクを引き継ぐ呼び出しを拒否し、Java とコンパイルしたプログラムは、コピーが届く可能性のあるそのようなプログラムを実行の前に拒否します。
  - `$SET` は最初のプログラムの前だけです（「最初の行」）。
- テスト：
  - options.rs の `micro_focus_run_time_directives_t0216` と mf_directives.rs の各行
  - cobaltite-runtime keyed.rs の `unchecked_keys_hrcdrhcdir3z`
  - interp mf_run_time_directives.rs：`comp_without_value_overflow_hrcdrhcdir1z`、`iso_switches_hrcdrhcdir6v`、`sticky_linkage_2_hrcdrhcdir6s`、`key_check_hrcdrhcdir3z`
  - cobaltite-java micro_focus.rs の `run_time_directives_t0216`
  - cobaltite-cli compile.rs：`comp_and_iso_switches_are_not_supported` と、プログラム `sticky-linkage-2-mf.cbl` と `nokeycheck-mf.cbl`

**報告書のページと Initial の指令。** `RWHARDPAGE` を受け付けます。COBOL のコードの第 1 行目の前でだけ認められる指令は、その後に書くと、設定を何も変えない場合でも拒否します。

- `RWHARDPAGE`（HRCDRHCDIR5T）：ページの最後の行の後、報告書作成機能はページの末尾までの空白行の代わりにフォーム フィードを書きます。そのため次のページは COBOL 85 と同じように続きます。デフォルトは `NORWHARDPAGE` です。
  - いっぱいのページの後も同じです。ページは最初の文に条件を付けていません。
  - デフォルトの `TERMPAGE` は、引き続き最後のページを末尾まで空白行で埋めます（HRCDRHCDIR6Y）。`RWHARDPAGE` のフォーム フィードは次のページに備えて用紙を整えるもので、報告書の最後のページには次のページがありません。最後のページについて述べているのは `TERMPAGE` のページです。
  - `CODE IS` についての説明は当てはまりません。ここでは `CODE` 句を拒否します。
- Initial の指令：ページの指令が `directives/MF.toml` にある Visual COBOL 11.0 のページのうち 135 が「$SET: 最初の行」（125）または「初期」（10）としています。Visual COBOL 11.0 と Enterprise Developer 11.0 の日本語の本でも同じです。どちらも Initial を表し、COBOL のコードの第 1 行目の前の `$SET` でだけ使えるという意味です（HRCDRHCDIR0X、コンパイラ指令の読み方）。
  - 11.0 の本で Initial の語があるページは、Visual COBOL 11.0 の日本語の本で 183（`最初の行` 161、`初期` 21、`INITIAL` 1）、Enterprise Developer 11.0 の日本語の本で 180（158、21、`INITIAL` 1）です。`tools/mf-manuals/set-words.py` は VC-11.0 で 182 個の異なる名前（161/20/1）を返し、Visual COBOL 11.0 の日本語の本で 181、Enterprise Developer 11.0 の日本語の本で 178 です。
  - そのような指令をプログラムの間やプログラムの中に書くと、そのページとページの文言とともに拒否します。デフォルト値、`NO` 形式、ハイフン付きの名前（`$SET TERMPAGE`、`NOALTER`、`NO-SOURCETABSTOP`）も同じです。
  - 「$SET: 任意」の指令はどこでも書けます（`KEYCHECK`、HRCDRHCDIR3Z）。
  - `DBSPACE` と `NODBSPACE` はバージョンによります。ページは 2.1 から 2.3 では「$SET: 任意」、2.3 Update 1 から 4.0 では「初期」、5.0 からは「最初の行」です（各版の HRCDRHCDIR2J）。
    - 古いマニュアルもどこにでも書けるとしています：Object COBOL 4.1（レベル 10）と Server Express 2.2 SP1（レベル 11）の cyadir は「$SET: Any」、Server Express 4.0 SP2（レベル 12）の cyadir は「$SET 任意の行」です。レベル 13 から 15 は 12 と 16 に共通するものとします。
    - `MF:VC-2.1` から `MF:VC-2.3` と 17 以下のレベルでは、プログラムの間でもプログラムの中でも受け付けます。
    - プログラムの中では、その `$SET` 以降のコンパイルで有効になります（Enterprise Developer 2.3 の HHBUCHCOMP08）。後のデータ記述の `VALUE` と後の文は、その設定の DBCS 空白を `SPACE` と埋め字に使います。`$SET` より前のものは前の設定のままです。
      - 外側のプログラムの GLOBAL 項目を入れ子のプログラムで使うと、それを使う文の設定になります。
      - DBCS 項目のレベル 88 は、その記述項と使う文とで DBSPACE が違えば、条件でも `SET ... TO TRUE` でも拒否します。その値の DBCS 空白が記述項のものか文のものかを述べたページはありません。これは点 `UNC019` です（[unspecified-behaviour.md](../../unspecified-behaviour.md)）。`unguaranteed` は文の DBCS 空白を使い、警告を出します。
      - `B` のある `NCHAR` 編集項目は、後の `$SET` の後でも、`NODBSPACE` の文ごとに拒否したままです。
      - テスト：cobaltite-interp の micro_focus_dbcs.rs の `dbspace_later_set_hhbuchcomp08`、`dbspace_later_set_move_to_alphanumeric_hhbuchcomp08`、`dbspace_later_set_convspace_hhbuchcomp08`、`dbspace_later_set_nchar_edited_b_refused_hhbuchcomp08`、`dbspace_later_set_nested_global_hhbuchcomp08`、`dbspace_later_set_level_88_hhbuchcomp08`。コンパイル：`dbspace-later-set-mf.cbl` と `dbspace-later-set-nested-mf.cbl`。
      - Java には DBCS 項目がなく、どの場合も拒否します。
    - `MF:VC-2.3-U1` 以降と、2.3 Update 2 を表す `MF:LEVEL-18` では、COBOL のコードの第 1 行目より後にあれば、ページの文言とともに拒否します。
    - テスト：options.rs の `micro_focus_dbspace_set_anywhere_until_2_3_hrcdrhcdir2j`。
  - `$SET` の `ARITHMETIC` はバージョンによります。ページがそこでの指定を認めない版では、式の計算方法を変える値をどの `$SET` でも拒否します。`--directives` で指定してください。何も変えない値（既定の `"MF"` など）は、警告 `PRT003` を出して受け付けます。

    | バージョン | `$SET` | ページ |
    | --- | --- | --- |
    | Object COBOL 4.1 以前 | 不可 | cyadir、1994 年の System Reference |
    | Server Express 1.0 から 5.1、Net Express 3.0 から 5.1 | 不可 | Server Express の cyadir |
    | レベル 13 | 不可（レベル 12 と 14 と同じ） | ここにはなし |
    | レベル 14、REUZE Developer 6.0d | 不可 | rhcdir1a |
    | レベル 15、Studio Enterprise Edition 6.0 SP1 | 不可 | HRCDRHCDIR1A |
    | 2.1 | Initial | HRCDRHCDIR1A |
    | 2.2、2.2 Update 1、単独のレベル 16 と 17 | 不可 | HRCDRHCDIR1A |
    | 2.2 Update 2 以降 | Initial | HRCDRHCDIR1A |

    テスト：options.rs の `micro_focus_arithmetic_not_in_set_cyadir_hrcdrhcdir1a`、cobaltite-semantics の `arithmetic_in_set_cyadir_hrcdrhcdir1a`。
- テスト：options.rs の `micro_focus_late_initial_directives_t0217` と mf_directives.rs の `RWHARDPAGE` の行、interp reports.rs の `hard_pages_of_micro_focus`。Java での同じページ（cobaltite-java reports.rs の `hard_pages_of_micro_focus_hrcdrhcdir5t`）とコンパイルしたプログラム（`rwhardpage-hardpg1-mf.cbl`、`rwhardpage-hardpg2-mf.cbl`）。
- `DBSPACE"MIXED"`（HRCDRHCDIR2J）は受け付けます（2.3 Update 1 から）。「Micro Focus の国別項目と DBCS 項目」を参照。`DIRECTIVES-IN-COMMENTS` は受け付けます。「注記行の指令」を参照。`SPZERO` は受け付けます。「SPZERO」を参照。

**注記行の指令。** `DIRECTIVES-IN-COMMENTS` を受け付けます。これが有効な間、7 桁目がアスタリスクで、アスタリスクの後の最初の要素が `$SET` の注記行は、その `$SET` として読みます。

- ページの記述："$SET can appear anywhere on a line, provided it is the first thing on the line. However, if this directive is set, the $SET statement is processed even if the line is a comment line (asterisk in column 7)"（Object COBOL 4.1 の cyadir。Visual COBOL 8.0 と 11.0 の HRCDRHCDIR2S、Server Express 4.0 SP2 も同じ内容です）。
- 既定は `NODIRECTIVES-IN-COMMENTS` で、どの `DIALECT` も設定しません。「$SET: 任意」：ソースの外、その行より前の `$SET`（その行より後のものはその行に効きません）、注記行の中の `$SET` のどれからでも有効で、コピーブックでも同じです。
- 受け付けるもの：アスタリスクと `$SET` の間の空白、1 桁目から 6 桁目の一連番号、小文字、後に続く行内注記、固定形式と可変形式。継続される行と継続行の間では、その位置の `$SET` 行と同じです。
- 注記行のままのもの：`*>` や `$SET` の前にほかの文字がある行。`$SET` が行の最初の要素ではなくなるためです。`$IF`、`$DISPLAY` など `$SET` でない指令。
- 有効な間は拒否するもの：ページがほかの注記行を挙げていないためです。7 桁目が `/` の注記行と、自由形式で 1 桁目が `*` または `/` の注記行で、最初の要素が `$SET` のもの。そのような行のあるプログラムは実行せず、解析では警告します。
- テスト：cobaltite-parser の micro_focus.rs と options.rs の `directives_in_comments_hrcdrhcdir2s`、cobaltite-grammars の directives.rs の `set_in_a_comment_line_hrcdrhcdir2s`、mf_directives.rs の該当行。

<a id="level78-prec"></a>
**`LEVEL78-PREC`（chq1747658133654、11.0 と 12.0）。** レベル 78 の `VALUE` の演算子を算術式の順序で計算します。既定の `NOLEVEL78-PREC` は厳密に左から右へ計算します。`run`、コンパイルしたプログラム、Java のどれも両方に対応します。

- 順序（3vJulV6IiNNG6rwOOvyK~w）：`**`、`*` と `/`、`+` と `-`、`B-AND`、`B-XOR`、`B-OR`。同じ順位は左から右へ、括弧の中が先です。数は整数のままなので、`7 / 2 * 2` は 6 です。
- 「$SET: Any」：各レベル 78 は、その前にある `$SET` の行の設定に従います。
- `AND`、`OR`、`EXCLUSIVE OR`、`NOT` が別の演算子と並ぶとき、または `NOT` の作用対象の後に演算子があるとき（`6 AND NOT 3 AND 5`）は、順位を述べたページがないので、定数を使う箇所で拒否します。点 `UDT059` です（[対処](../../using/directives.md#level78-prec-とレベル-78-の演算子)）。
- 11.0 より前の版にはこの指令がないので、どちらの形も拒否します。
- テスト：interp micro_focus.rs の `level_78_*`、cobaltite-java micro_focus.rs の `level_78_in_normal_order_chq1747658133654`、cobaltite-cli compile の `level-78-order-mf.cbl`。

**SPZERO（HRCDRHCDIR64）。** `SPZERO` でコンパイルした文が `USAGE DISPLAY` の数字項目の値を使うとき、`cobaltite run` はその中の空白を数字 0 とします。バイトは空白のままです。マニュアルが述べていない場合は、空白に出会ったときにプログラムを終えます。調査の記録は [evidence.md](../../evidence/micro-focus.md#micro-focusspzerot02272026-12-22) にあります。

- ゼロとするもの：算術の演算対象（Micro Focus COBOL for UNIX のユーザーガイド第 15 章、旧 KB 3871 "calculations"）、`ZERO` との比較を含む数値比較（DG/UX の `changes.html`、KB 3871 "IF statements"）、数字項目または数字編集項目への `MOVE`（KB 3871 "MOVEs"）。
- 数字の間の空白も含めて、空白はそれぞれ 0 です（`"1 2"` は 102）。Visual COBOL 3.0 から 11.0 と Server Express 5.0 のとおりです。Server Express 2.0.11 SP1 から 5.1 はすべて空白の項目についてだけ述べており、新しいページを優先します。
- 変わらないもの：`DISPLAY` と `STRING` は空白を示します（KB 3871）。`ACCEPT` は受け取ったものを格納し、集団項目の `MOVE` はバイトを複写します。
- `COMP-3` などほかの用途は、引き続きエラー 163 で終わります。その結果は「予測できない」からです（ユーザーガイド第 15 章）。
- 空白を含む項目が次のものに出会うと拒否します。述べているページがないためです：数字でない項目への `MOVE`、文字または `ZERO` 以外の表意定数との比較（`IF N = SPACES`）、字類 `NUMERIC`、符号が独立した文字であるときのその位置の空白、`XML GENERATE` と `JSON GENERATE`。
- 文ごと：ページは "$SET: Any" と Phase Both なので、各文はソース上でその前にある `$SET` 行の設定を `NOSPZERO` まで持ちます。その文を実行させた文の設定ではありません。それなしでコンパイルした文は、それありのプログラムから渡されたデータに対しても run.invalid-zoned のままです。このような混在した実行単位について述べるページはなく、Phase と $SET から導いたものです。
- `RM` はこれを設定しません（Server Express 4.0 SP2 の cgrmsc）。すべての `DIALECT` は `NOSPZERO` を設定します（HRCDRHCDIRB0 から BC）。`NORM` は Visual COBOL 11.0 の `NORM` の一覧のとおりこれを保ちます（HRCDRHCDIR5R）。Server Express 4.0 SP2 の cgrmsc は `NOSPZERO` にも戻しますが、違いが出るのは `SPZERO` と `RM` の後だけです。
- Java とコンパイルしたプログラムは `SPZERO` のあるプログラムを拒否します。Micro Focus の JVM COBOL は `SPZERO` と `HOST-NUMMOVE` または `HOST-NUMCOMPARE` の組み合わせを拒否し、ネイティブ COBOL は許します（HRCDRHCDIR64）。`run` はネイティブ COBOL のとおりで、どちらの下でも空白を含む項目の `MOVE` と比較を拒否します。
- テスト：interp の micro_focus.rs の `spzero_*` と `directive_pages`、options.rs の `micro_focus_directive_pages` の SPZERO の部分、cobaltite-java の micro_focus.rs の `spzero_refused_hrcdrhcdir64`、cobaltite-cli の compile.rs の `spzero_is_not_supported`。

**プログラムごとのスイッチ（SWITCH-TYPE、HRCDRHCDIR6V）。** Micro Focus では、デフォルトの SWITCH-TYPE"1" のとおり、各プログラムが自分のスイッチを持ちます：

- 最初に呼ばれたときと `CANCEL` の後、スイッチは実行開始時の状態です。
- 設定したスイッチは次の呼び出しまで保たれ、ほかのプログラムからは見えません。
- `SWITCH-TYPE"2"`（ISO 2002）はスイッチを共有します。上記の「実行時の指令、第 2 弾」を参照。`"3"`（BS2000）は拒否します。
- `run` はこのとおり実行します。`java` と `compile` は実行全体で 1 組のスイッチしか持たないため、プログラムが複数ある実行ではスイッチの `SET` を拒否します。
- ほかの方言は従来どおり実行全体で 1 組です。

## Micro Focus の FLAG と枠のアイコン

厳格モードでは、`FLAG"OSVS"`、`FLAG"DOSVS"` または `FLAG"VSC2"` と `FLAGAS"S"` または `"E"`（`DIALECT"OSVS"`、`"DOSVS"`、`"VSC21"` から `"VSC24"` もこれらを設定します）は、マニュアルがほかの方言のものとして囲む構文を、四つの部すべて、報告書作成機能、組み込み関数、`COPY` と `REPLACE` の `LEADING` と `TRAILING` で報告します。たとえば OS/VS COBOL に対する `EVALUATE` や `CALL` の `BY VALUE` です（HRLHLHNOTN）。省略されたもの（環境部など）も報告します。後から `DIALECT"MF"` または `DIALECT"ANS85"` を指定すると、先の `FLAG` と `FLAGAS` は無効になります。そのページに `NOFLAG` と `NOFLAGAS` があるためです（HRCDRHCDIRB7、HRCDRHCDIRB0）。

- 省略されたものはその前の語（欠けている終止符など）、またはソースの最初の語で報告します。
- 検査するのはコピーブックを展開したソースなので、`COPY` の前で省略された見出しは、コピーブックにもなければ報告されます。コピーブックが見つからない場合だけはわからず、そのときは見つからないコピーブックが報告されます。

`FLAG"ANS85"`、`"COBOL370"`、`"OS390"`、`"ENTCOBOL"`、`"ISO2002"`、`"MF"` と `FLAGAS"S"` または `"E"` は、枠のアイコンによって報告します（HRLHLHNOTN）：

- ANS85 はアイコン `ANS85` のものを持ちます。
- COBOL370 はそれに `VSC2` と `COB370`、OS390 はさらに `OS390`、ENTCOBOL はさらに `ENT` を持ちます。
- ISO2002 は `ANS85` と `ISO2002` を持ちます。
- MF はすべてを持ちます。「自分の COBOL 環境専用に開発する場合はどの機能も使える」（Net Express 4.0 の lrfrnt）からで、枠のものは何も報告しません。
- `FLAG"ANS74"` は枠のものをすべて報告します。枠のないものは 1974 年の規格のものだからです。
- FLAG のページが挙げる `FLAG"BS2000"`、`"MVS"`、`"SAA"`（Visual COBOL 8.0 と 11.0 の HRCDRHCDIR39、両版同じ）は何も報告しません。これらを表す記号がなく、何にフラグを付けるかもマニュアルにないからです。

そのため `UNEQUAL` は MF 以外のすべてで、`CALL` の `BY VALUE` は ANS85 と ISO2002 で、`SET ... TO FALSE` は ANS85、COBOL370、OS390 で報告されます。

文法の各マークには枠のアイコン、またはページ上のアイコンだけの行のアイコンがあります。いくつかはほかの版で見つかりました（インライン `PERFORM` は Object COBOL 4.1 で枠付き、`END-UNSTRING` は HRLHLHPDFC0B の構文図）。4 つのマークにはアイコンがなく、それが付いたものはこれらでは報告しません。データ記述項の `VOLATILE` と `INITIALIZE ONLY`（どの版でも枠がない）、`END-DELETE`（2 つのマーク。規則の 1 つだけにアイコン `ANS85` がある）です。調べたのは Enterprise Developer と Visual COBOL 3.0 から 11.0、Net Express 3.0 から 4.0、Server Express 1.0 から 5.0、Object COBOL 4.1 です。

文法にそれだけの部分がなかった枠にも、今は枠のアイコン付きで自分の部分があります：

- `COPY` でコピーブックやライブラリーを指定する定数（`OSVS`、`VSC2`、`XOPEN`、`MF`）と `SUPPRESS`（`OSVS`、`VSC2`、`MF`）。
- `BLANK WHEN` の `ZEROS` と `ZEROES`（GUID-BAE7479C、HRLHLHPDF404）。
- `DEPENDING` があって下限のない `OCCURS` と、繰り返した `INDEXED BY`。
- `COMP-5` と `COMPUTATIONAL-5`（GUID-2A637728）。
- `GOBACK`（HRLHLHPDF912IMG。14 の版で同じ画像。`GIVING` は `MF` だけ）。
- 手続き部や節の最初の段落より前の文（`ISO2002` も）。
- すべての単位の `ID` 見出し（HRLHLHPDFX01）。
- `ACCEPT ... FROM` と `DISPLAY ... UPON` の後で呼び名の代わりに書いた機能名。これは `SPECIAL-NAMES` が定義しない名前のことで、文法は両方を同じ名前として受け取るので、プログラムのほかの部分から判断します（`OSVS`、`VSC2`、`MF`）。

どれも `OSVS`、`VSC2`、`MF` を持つので、ANS85 と ISO2002 で報告し、最初の段落より前の文は ANS85 だけで報告します。

アイコンに従わない枠、または `FLAG"ANS74"` だけが報告する枠：

- `COMP` と `COMPUTATIONAL` は `COMP-5` と同じ枠にありますが、1974 年と 1985 年の規格にあるので、その枠は誤りとみなしてマークを付けません。
- 手続き部の見出しの `RETURNING` にもマークがありません。その枠（GUID-429DB6B2。それがある 18 の版すべてで同じ画像）のアイコンは `RM`、`ENTCOBOL`、`VSC2`、`OSVS`、`OS390`、`MVS` と読め、凡例のアイコンではないからです。
- 構成節、`SOURCE-COMPUTER`、`OBJECT-COMPUTER` やその記述項の省略は `ANS85` `OSVS` の枠（GUID-D063F048、HRLHLHPDF203IMG、HRLHLHDEBU01IMG）、`IF` の条件の後の `THEN` は `OSVS` `ANS85` の枠（GUID-49AC93D0）です。どの方言にも `ANS85` があるので、これらを報告するのは `FLAG"ANS74"` だけです。
- 手続き名のない、`ALTER` を待つ `GO TO` も同じで、その枠は `ANS85`、`OSVS`、`VSC2`、`COB370`、`ENT` です（HRLHLHPDF913IMG）。1974 年の規格にもこの形はありますが、FLAG は枠に従い、表記ではその規格にないものがすべて枠に入ります。

`reference/micro-focus/boxes/boxes.all.tsv` の 953 行のうち、`marked.tsv` の 586 行がすべての枠で、残りの 367 行は構文でない図 13 枚と、枠のない図 353 枚（354 行）です。すべて確認しました。そこでマークのなかった 48 の枠のうち、上の三つには今はマークがあり、ほかはそれ以前に付いたか、この節でいらないと書いたものです。

宣言部分：

- `DECLARATIVES` の後で節に入っていない文と段落は `ISO2002`、`OSVS`、`VSC2`、`MF` です（HRLHLHPDF601）。そのため ANS85 で、`END DECLARATIVES` の終止符の位置で報告します。
- 見出しのない宣言節は `OSVS` と `VSC2` です（HRLHLHRWRI23）。Micro Focus はどの機能も使えるので受け付け、ANS85 と ISO2002 で `USE` の前の終止符の位置で報告します。

下のプログラムのほかの部分からわかるものも、それぞれの枠のアイコンによってこれらで報告します。すでに報告した構文の中にあるものは繰り返しません。

- 添え字としての算術式（`ISO2002`、`MF`。`ISO2002` だけを持つ `REPOSITORY` 段落がなければ、かっこ付きの名前は表）。
- 指標名の後のデータ名（`MF`）。
- `READ`（`ISO2002`、`MF`）と `START`（`MF`）の分割キー。
- `CALL` の手続きポインター（`MF`、`COB370`）。
- 順ファイルの `NOT INVALID KEY` と `END-WRITE`（`MF`）。
- 行順ファイル（`MF`、`XOPEN`）。
- 相対ファイルと索引ファイルの `RECORDING MODE`（`MF`）。
- 整列ファイルの `EXTERNAL`、`DYNAMIC`、`FILE STATUS`（`MF`）。
- 報告書ファイルの `RECORDING MODE`、`DATA RECORDS`、`LABEL` のデータ名（`OSVS`、`OSVS` と `MF`、`OSVS`）。

ほかの個々の場合：

- データ名の相対添え字は `ANS85`（GUID-651DDF89）で、どれにもあります。
- プログラムやほかの単位の `ID`（`IDENTIFICATION` の代わり）は ANS85 と ISO2002 だけで報告します。その枠には `OSVS`、`VSC2`、`MF` があります（HRLHLHPDZ113IMG、GUID-B2F1DD02、HRLHLHPDFX01）。
- `ACCEPT ... FROM` の後の `COMMAND-LINE`、`ARGUMENT-NUMBER`、`ARGUMENT-VALUE` は OSVS、DOSVS、VSC2 で報告し、アイコンは `MF` と `XOPEN` です。そこの機能名の枠には `OSVS`、`VSC2`、`MF` がありますが、これらの名前は OS/VS COBOL と VS COBOL II の機能名の表になく（HRLHLHPDF205）、それらの規則には `MF` と `XOPEN` があります（HRLHLHPDF801）。
- `DISPLAY ... UPON` の後の `ARGUMENT-NUMBER`、`COMMAND-LINE`、`ENVIRONMENT-NAME`、`ENVIRONMENT-VALUE` も同じで、規則には `MF`、または `MF` と `XOPEN` があります（HRLHLHPDF80D）。
- ファイル記述項の `THREAD-LOCAL` は `MF` です。句のページ（HRLHLHPDF40O）、書き方 3、規則がそうなっているからで、書き方 1 の構文図だけが `ANS85` です（どの版でも同じ画像）。
- Micro Focus は `OSVS`、`DOSVS`、`VSC2` のもとで、枠（レコードキーの後）にない位置の `PASSWORD` も受け付けます。そこでは注記になるからです（HRLHLHPDF209）。

`FLAG"SAA"`、`"MVS"`、`"BS2000"` にはアイコンがなく、`FLAG"XOPEN"` はどのマニュアルにもないので、これらを `FLAGAS"S"` または `"E"` と使うと拒否されます。

## Micro Focus の FLAGSTD、FLAGMIG、FLAGCD

`FLAGSTD` は 1985 年の規格の指定したレベルとオプション モジュールにない構文を、`O` があれば廃止された言語要素も報告します（HRCDRHCDIR3E）。その報告がエラーでない限り何も変えません。`NOFLAGAS` とともにこれを設定する `DIALECT"ANS85"` がそうです。

`FLAGSTD` の後の `DIALECT` は、一覧に `NOFLAGSTD` があればそれを無効にします。

- レベル 12 からは、自分の値を設定する ANS85 と、ACU、RM、SAA1、SAA2 を除くすべての一覧にあります（HRCDRHCDIRB1 から BC、GUID-890698BF。GUID-04C1CFF2、GUID-FFB75D4D）。
- レベル 11 では MF、BS2000、BS2000-OFFLOAD、ISO2000 の一覧にだけあります（Server Express 2.2 SP1 の cyadir）。
- `PROGID-COMMENT`、`COMS85`、語を予約する指令も同じです。`DIALECT` はその版の一覧にある指令だけを変え、ほかはそのまま残します。

`FLAGAS"S"` または `"E"` のとき、プログラムの前の指令をすべて読んだ後で `FLAG` と `FLAGSTD` が両方有効なら拒否します。後の `NOFLAG` や `NOFLAGSTD` で一方を無効にできます。"only one can be used" とあるためです（HRCDRHCDIR3E）。したがって `DIALECT"ANS85" FLAG"ANS85" FLAGAS"S"` には `NOFLAGSTD` が必要です。`FLAGAS"S"` も `"E"` もなければ、両方あっても何も変わりません。

`FLAGAS"S"` または `"E"` と高水準サブセット `FLAGSTD"H"` では、規格そのものから取ったマーク（ANSI X3.23-1985 の各モジュールの要素表と付録 C の廃止要素の一覧）により、次を報告します：

- `R` がなければ報告書作成機能。
- `D1` がなければデバッグ モジュール、`D2` がなければその水準 2 の `USE FOR DEBUGGING ON ALL REFERENCES OF`。
- `S1` がなければセグメント番号、`S2` がなければ `SEGMENT-LIMIT`。
- `O` があれば廃止要素（`AUTHOR` から `SECURITY` までの段落、`MEMORY SIZE`、`RERUN`、`MULTIPLE FILE TAPE`、`LABEL RECORDS`、`VALUE OF`、`DATA RECORDS`、`ALTER`、`ENTER`、手続き名のない `GO TO`、`REVERSED`、定数付きの `STOP`、およびセグメント化モジュールとデバッグ モジュール）。
- 規格にない構文、すなわちマニュアルが ANS85 のアイコンなしで囲む構文（最初の段落より前の文やソース中の二つ目のプログラムなど）。
- Micro Focus はレベル 12 まで通信モジュールを持ちます（[communication.md](../../execution/communication.md) を参照）。`C1` がなければその要素を、`C2` がなければ `ENABLE`、`DISABLE`、`PURGE`、`RECEIVE SEGMENT` などの水準 2 の要素を、`O` があれば `ENABLE` と `DISABLE` の `KEY` 指定を報告します。
- 文法の構文でない廃止要素は報告しません：二重文字の置換、数字項目に対する `ALL` 定数、デバッグ行、`DEBUG-ITEM` です。

中水準サブセット `FLAGSTD"I"` では、必須モジュールの水準 2 の要素も報告します：

- 算術式、条件の間の `AND`、`OR`、`NOT`、符号条件、修飾、部分参照、表意定数と定数の前の `ALL`、レベル 66 と 88 の記述項、`DEPENDING` または `KEY` 付きの `OCCURS`、`ACCEPT FROM`、`COMPUTE`、`CORRESPONDING`、`DISPLAY UPON` と `WITH NO ADVANCING`、`DIVIDE REMAINDER`、`EVALUATE`、`INITIALIZE`、`INSPECT CONVERTING`、`PERFORM VARYING` と `WITH TEST`、`SEARCH`、`TRUE` にする `SET`、`STRING`、`UNSTRING`。
- 入れ子のプログラム、`END PROGRAM`、`COMMON`、`INITIAL`、`EXTERNAL`、`GLOBAL`、一意名による `CALL`、`BY REFERENCE`、`BY CONTENT`、`ON OVERFLOW`、`ON EXCEPTION`、`CANCEL`。
- `OPTIONAL`、`RESERVE`、`PADDING`、`RECORD DELIMITER`、動的呼出し法、副レコードキー、`SAME RECORD AREA`、`LINAGE` と `LINAGE-COUNTER`、範囲付きの `BLOCK` と `RECORD VARYING`、`NO REWIND`、`LOCK`、`REMOVAL` 付きの `CLOSE` と `OPEN`、`OPEN EXTEND`、`READ NEXT`、`READ KEY`、`START`、複数のファイルまたは `EXTEND` に対する `USE`、呼び名または `END-OF-PAGE` 付きの `WRITE`。
- 登録集名または `REPLACING` 付きの `COPY` と `REPLACE`。
- 複数のモジュールに属する要素、たとえば順編成・相対・索引 I-O では水準 2、整列併合では水準 1 の `RECORD VARYING` は、文字列がそのどれも含まないときだけ報告します。文法はファイルの編成を知らないからです。
- 数や意味を制限するだけの水準 1 の規則は報告しません：3 段までの添字、`INSPECT` の各指定の作用対象が一つであること、`ACCEPT` と `DISPLAY` の転記が 1 回であること、`MOVE` の編集解除、入れ子の `REDEFINES`、`IF` 中の無条件文だけ、語の継続です。

最小水準サブセット `FLAGSTD"M"` では、水準 2 の要素のほかに、そのサブセットにないモジュールだけの構文も報告します：

- 相対 I-O と索引 I-O の `ORGANIZATION RELATIVE` と `INDEXED`、`RELATIVE KEY`、`RECORD KEY`、乱呼出し法、`DELETE`、`INVALID KEY`。
- 整列併合の整列併合用ファイル記述項、`SAME SORT AREA`、`SORT`、`MERGE`、`RELEASE`、`RETURN`。
- 原始文操作の `COPY`。

`M`、`I`、`H` のどれか一つに、各オプション モジュールの水準を高々一つと `O` を加えたものでない文字列は拒否されます。

フラグを付けるほかの指令：

- `FLAGMIG` は警告だけを出します（HRCDRHCDIR8Q）。
- `FLAGCD` は `FLAG` の方言と衝突する指令の設定を報告するもので、Object COBOL 4.1 と Server Express 1.0 から 4.0 SP2（レベル 12 まで）の指令の本にはありますが、Reuze 6.0d の本と Enterprise Developer、Visual COBOL 5.0 から 11.0 の目次にはありません。各レベルでどう扱うかは後で述べます。

`COPY` の書き方 2 から 4 は日立と富士通の構文で、Enterprise Developer と Visual COBOL では 5.0 からあります（HRLHLHCOMP02）。どの版でも枠もアイコンもないので、`FLAG` のどの方言も報告しません。3.0 と 4.0、Net Express 3.0 から 4.0、Server Express 2.0 から 4.0、Object COBOL 4.1 には書き方 1 だけがあります。探した記録は [evidence.md](../../evidence/micro-focus.md#mf-copy-formats-icons) にあります。

## Micro Focus の各レベルの指令

Micro Focus のあるレベルにどの指令があるかは、その手引きから取ります。あるレベルには、その製品のどれかにあるものがあるとします。24 より下の `--dialect MF:LEVEL-n` では、`$SET` やソースの外から直接与えた指令がそのレベルの手引きになければ拒否し、理由にその手引きを書きます。すべての手引きにあるわけではない指令は 213 あります（`crates/cobaltite-rules/directives/MF.toml`）。たとえば 6.0（レベル 21）からの `DPC-IN-DATA`、レベル 12 までのどの手引きにもない `INITPTR`、`ACU`、`RTNCODE-TYPE` です。`MF` と `MFLEVEL` は `LANGLEVEL` の旧名で、今も使えます。

`LANGLEVEL`（Visual COBOL 11.0 の HRCDRHCDIR4E）は各レベルの製品を挙げています：

| レベル | 製品 |
| --- | --- |
| 12 | Net Express 4.0 から 5.1 と Server Express 4.0 から 5.1 |
| 13 から 18 | Net Express 5.1 WS2 から Visual COBOL と Enterprise Developer 2.2 Update 2 |
| 19 | その 3.0 と 4.0 |
| 20 | 5.0 |
| 21 | 6.0 と 7.0 |
| 22 | 8.0 と 9.0 |
| 23 | 10.0 |
| 24 | 11.0 |

各レベルの手引き：

- レベル 12 までは Object COBOL 4.1 と Server Express 1.0、2.0、2.2 SP1、4.0 SP2 の指令の手引き（cyadir。各指令の見出しによる 317 の名前）です。
- レベル 16 から 19 には amc.rocketsoftware.co.jp にある指令の一覧（HRCDRHCDIR0W）を使います：16 は Enterprise Developer 2.1 と 2.2、17 は 2.2 Update 1、18 は 2.2 Update 2 と 2.3、19 は Visual COBOL と Enterprise Developer 3.0 と 4.0 のものです。
  - これらの一覧には抜けている指令があります。たとえば 2.2 Update 1 までの IL 指令すべてと、4.0 の `DISPSIGN` です（12.0 の Cumulative Changes の 63 ページは 4.0 の新規とするので、3.0 にはありません）。そのため、指令自身のページ（Visual COBOL 11.0 でのその ID）がこれらの製品のどれかのサイトにあれば、その製品のレベルの指令とします。そのような ID のある 101 の指令をこうして調べました。
  - 変更点の一覧（Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0）が、一覧のある製品より後の製品で新しく加わったとする指令は、その製品から数えます：`NATIONAL`、`COMMAND-LINE-LINKAGE`、`EBC-COL-SEQ` はレベル 18 の 2.3 Update 2 からです（p. 72）。
  - したがって `ILPARAMS` は 16 では拒否し 17 では拒否せず、`EOF-1A` は 17 では拒否し 18 では拒否せず、`DISPSIGN` は 18 では拒否し 19 では拒否しません。レベル 12 までの手引きにある `TRUNCALLNAME` は、2.1 から 2.3 の一覧にはあり、3.0 と 4.0 の一覧にはありません。
- レベル 20 から 24 はそれらの版の Visual COBOL と Enterprise Developer の目次（`mf-toc.html`）、24 ではその指令のページも使います。レベル 24 とレベルなしでは、指令はこれらのページのもので、サポートしないものはページ自身が述べています。
- レベル 13 から 15（Net Express 5.1 WS2 から 6.0 SP1、Visual COBOL R1）の指令の一覧はここにありません：ここにある Net Express 3.0 から 6.0 と Server Express 4.0 から 6.0 の手引きにはなく、あるのはレベル 12 の Server Express 4.0 SP2 だけです（探した記録は [evidence.md](../../evidence/micro-focus.md#mf-directives-13-15)）。そのため、この三つのレベルの指令は両端から推定します：レベル 12 までの手引きとレベル 16 の一覧の両方にある指令はあるものとし、それ以外は拒否し、その理由に推定であることを書きます。
- `DIALECT` などが設定する指令は、その一覧が 11.0 のページのものなので、このようには調べません。

`FLAGCD` は `FLAG` とともに、その方言と矛盾する指令にフラグを付けます。これはそのようなレベル 12 までの指令です：

- Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の指令の手引き（cyadir）にあり、Server Express 4.0 SP2 のもの（Rocket のミラーにある日本語マニュアルの cyadir）にもあります。そこでは効果はありません。ただし `FLAG` とともにこれらのフラグをエラーにする場合、つまり重大度が `S` か `E`、または重大度なしで `FLAGAS"S"` か `"E"` の場合は、ページがどの設定が矛盾するかを挙げていないので拒否します。
- Visual COBOL と Enterprise Developer 5.0 から 11.0 の目次にも、11.0 の指令の 430 ページ（HRCDRHCDIR01）にもないので、レベル 20 以降とレベルなしでは拒否します。
- Enterprise Developer 2.1 と 2.2 の指令の一覧（HRCDRHCDIR0W）にはあり、2.2 Update 1 から 4.0 の一覧にはありません：そのため、レベル 16 と、12 と 16 の両方にあるものがあるとする 13 から 15 では、レベル 12 と同じに扱い、17 から 19 では拒否します。

## Micro Focus のほかの指令

ソースとコピーブックを探す指令、警告だけを出す指令、ここにないプリコンパイラとファイルのための指令（Visual COBOL 11.0 の各ページ）：

- `"MF"`、`"RM"` または `"RM-EXPANDED"` の `COPYSEARCH` は、コピーブックを最初に探すフォルダーを決めます（「コピーブックを探す場所」を参照）。
- `OSEXT` は効果がありません。ソースは名前全体で与えるためです。`SHOWPERFORMOVERLAP` は警告 COBCH1663 と COBCH1664 を出すだけなので、やはり効果がありません。
- `LIBRARIAN` と `PANVALET` はどちらのレベルも受け付けます。`-INC` と `++INCLUDE` は、その位置にファイルを取り込みます。`REPLACING` のない `COPY` と同じです（HRLHLHCOMP0G から 0I、HRCDRHCDIR8W、HRCDRHCDIR93）。
  - レベル `"2"`（既定）でファイルを取り込み、`"1"` ではどんな場合も文を無視してメッセージも出しません。
  - ファイルを取り込めなかったときは、コピーブックのない `COPY` と同じく、`check` と `run` がそのプログラムを拒否します：指令がない（Micro Focus は認識せずエラーにします。HRCDRHCDIR8W、93）、ファイルがない、キーワードが大文字でない、名前がない、自分自身の取り込み、および下の場合です。
  - 名前はキーワードの後の語で、行の残りは注記です。
  - `TRUNCINC` は `++INCLUDE` の名前を切り詰めます。既定は 10 文字で、8 から 255 以外の値は拒否します（HRCDRHCDIRCC）。設定できるのは COBOL コードの最初の行より前だけなので（「$SET: Initial」、Visual COBOL 12.0 の BRiMJM_KwBhc0QKOTiep9A、lEF4ca4sYyeWktZC6C4gow）、それより後の `$SET TRUNCINC` と `NOTRUNCINC` は拒否します。拡張子付きで長い名前は取り込みません。拡張子も切るかをページが述べていないためです。
  - 既定の `INC-FORMAT"PC"` では、名前のピリオドが拡張子を示し、`COPYEXT` は試しません。`INC-FORMAT"MAINFRAME"` ではファイルを取り込みません。superset.subset の名前がどのファイルかをページが述べていないためです（GUID-EDF17D22）。
  - `++INCLUDE` は言語リファレンスのとおり 8 桁目で受け付けます（HRLHLHCOMP0I、Visual COBOL 12.0 の HETE0En8QamYlmViTKEfDA）。`PANVALET` のページは A 領域または B 領域とするため（HRCDRHCDIR93、12.0 の J4cMXaAKOg3eOwXUuYa1dg）、注記行またはプログラムテキストの行頭で、ほかの桁にある `++INCLUDE` は取り込まず、メッセージに両方のページを示します。`PANVALET"1"` では注記行はメッセージを出しません。自由形式はページに記述がないため、どの桁でも拒否します（[evidence.md](../../evidence/micro-focus.md#micro-focus-include-column) を参照）。それ以外の場所では指令ではありません。
  - 既定の `PANVALET-INCLUDES-IN-COMMENTS` では、注記行の 8 桁目からの `++INCLUDE` も処理します（GUID-5E14B067）。
  - `PANVALET` と `LIBRARIAN` をともに指定すると、プログラムはメインフレームと互換性がないという警告を出します（HRCDRHCDIR93）。
- ソースの外からの `PREPROCESS(BASIS)` は BASIS 機構を有効にし、前処理がそれを行います。ファイルは編集制御ファイルで、その `INSERT` と `DELETE` が 1 行目の指す編集元プログラムを編集します（HRLHLHCOMP0C 〜 0F、Visual COBOL 12.0 の VXx5lDb2L5_aJr7hhpO9UQ）。`$SET` では拒否します。BASIS 文は 1 行目でなければならないためです（HRLHLHCOMP0D）。指令がなければ `BASIS`、`INSERT`、`DELETE` は受け付けません。5.0 より前は点 `UDI069` です。規則とほかの点は [input](../../using/input/README.md#the-basis-mechanism) を参照。
- `DB2`（EXEC SQL を DB2 LUW の呼び出しにする）、`PCOMP`（ユーザーのプログラムをプリコンパイラにする）、`XMLGEN`（XML Extensions 用の XML モデルファイル）、`HOSTRW`（ASA 文字付きの報告書作成のファイル）、`EXECSQL-FLAG`（EXEC 文を DB2 のプリプロセッサまたはコプロセッサのとおりに検査する）、`ACUOPT`（ACUCOBOL-GT のコンパイラのオプション）は、その理由で拒否します。既定の `NODB2`、`NOXMLGEN`、`NOHOSTRW`、`NOEXECSQL-FLAG` は受け入れます。

`IGNOREEXEC` があると、手続き部の EXEC 文は注記になります（Visual COBOL 11.0 の GUID-BD48A3B0）。この指令がソースの外から来ても `$SET` から来ても、`NOIGNOREEXEC` までパーサが木から取り除きます。データ部の EXEC 文は残ります。ソース全体に効くほかの指令と同じく、最初のプログラムが始まった後にあれば拒否します。

`SOURCETABSTOP"n"`（HRCDRHCDIRCE）は 1 から 255 で、ソースの外からでも、最初のプログラムより前の `$SET` でも指定でき、各タブを次のタブ位置まで空白で埋めます。タブ位置は 1 桁目から n 桁ごとです。既定はコマンド行の既定の `"8"` です（IDE では `"4"`）。

- これは行を読むときに、指令や領域より前に行い、プロジェクトのタブ長とタブ位置の代わりになります：タブ位置が固定形式と可変形式の領域を決め、リテラル中のタブも空白になります。
- タブ位置は桁と同じく `--encoding` のバイトで数えます。そのためタブの前の 2 バイトの文字は、タブ位置までの桁のうち 2 桁を占めます（[input.md](../../using/input/README.md#ソースのエンコーディング)、[evidence.md](../../evidence/micro-focus.md#mf-tab-stops-in-bytes)）。
  - 根拠は間接的です（◐）：ページにあるのは「指定された次のタブ位置」だけで、タブは領域を決める前に展開され（GUID-66D06BD6）、桁はバイトです（HRCDRHCDIRCH、HRLHLHINTR01U999）。
  - テスト：`tab_stops_count_bytes_of_the_encoding`（apps/cobaltite-cli/tests/input.rs）、`tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce`（crates/cobaltite-core）。
- `ALPHA-LIT-CONT"margin"` が継続するリテラルに足す空白も同じ桁で数えます：行の最後の文字の次の桁から 72 桁目までです。
  - テスト：`literals_continued_after_tabs_hrcdrhcdirce`（crates/cobaltite-interp/tests/micro_focus.rs）、`columns_past_the_end_of_the_line_hrcdrhcdirce`（crates/cobaltite-core）。
- `NO-SOURCETABSTOP` ではタブを埋めません：タブは 1 桁で、リテラルの中では x"09" のままです。これがそのページの説明する用途です。
- `--dialect MF` では、`SOURCETABSTOP` のタブ位置と異なる `--tab-length`（`SOURCETABSTOP"4"` があるときの明示的な 8 も含む）と `--tab-stops` は、効果のないまま無視せず、すべてのコマンドで拒否します。
- プロジェクトと、デスクトップアプリおよび言語サーバーの設定も同じです。構文が Micro Focus のもの（`dialect = "mf"` で、`syntax` や規則が別の構文を指定していない場合）では、`cobaltite.toml` で設定していない `tab-length` は `SOURCETABSTOP` の値（`NO-SOURCETABSTOP` では 1）になるので、桁は読み取りと同じに表示されます。別の値に設定した `tab-length`（override 内も含む）と `tab-stops` は拒否し、設定のタブ幅やタブ位置がそれと異なる場合も拒否します。
- `cobaltite detect` も同じタブ位置で読みます（[dialect-versions.md](../dialect-versions.md#detect-の判定方法)）。IDE だけの既定である 4 桁ごとのタブ位置をあわせて試すことはもうしません。コマンド行のビルドでは得られない読み方で方言が決まらないようにするためです。
- ページの日本語の文は `NO-SOURCETABSTOP` で空白が挿入されるとしていますが、これはその用途に反します。Visual COBOL 8.0 のページも同じで、それより古いマニュアル（Net Express 3.0 から 4.0、Server Express 2.0 と 4.0 SP2、Object COBOL 4.1）にはこの指令がありません。

`ALPHA-LIT-CONT"margin"` が既定で、継続するリテラルは標準のとおり 72 桁目までの空白を含みます。`ALPHA-LIT-CONT"CR"` ではリテラルは行末で終わり、その行に実際にある空白だけを含みます（Visual COBOL 11.0 の GUID-134D0D5E。「富士通などの他のコンパイラのエミュレーション」）。

- どちらも `$SET` のどこにでも書け、ソースの外から来ることもあります。
- 固定形式で継続される行の 72 桁目より後にテキストがあると、`"CR"` では拒否します。そのときリテラルが行末まで続くかどうかをそのページが述べていないためです。Visual COBOL 8.0 と 9.0 の英語のページ、NetCOBOL 12.2 の言語リファレンス（1.5.8）にもそれ以上の記述はありません。

既定の `BINLIT"NUMERIC"` と `BINLIT"BOOLEAN"`（GUID-9B910ADC）は、指令の位置から後の `b""` リテラルを数とするかブール値とするかを決めます。`PICTURE 1` の項目は、その記述から `BOOLEAN` を設定し、`PICTURE` より前の `VALUE` も含みます。数であれば 2 進数としての値になり（`b"101"` は 5）、数字リテラルを書ける場所ならどこでも、64 桁まで使えます。`DISPLAY` や `PIC X` への `MOVE` のように桁数が結果に関わる場所と、それより多い桁は `UDI083` として拒否します（[ガイド](../../using/directives.md#2-進リテラルと-binlit)）。ブール値であればビット項目とともに使え（[注 ²³](README.md)）、英数字項目への `MOVE` もできます。項目が設定した値がソースの次のプログラムでも有効かは述べられていないので、そこではリテラルは再び数です。テスト：`binlit_guid_9b910adc`、`a_number_where_one_is_taken_guid_9b910adc`、`a_number_whose_size_counts_guid_9b910adc`、およびケース MDR-533 から MDR-538。

既定の `CURRENT-DATE"MMDDYY"` と `CURRENT-DATE"DDMMYY"`（HRCDRHCDIR2C）は、指令の位置から後の特殊レジスタ `CURRENT-DATE` の形を `MM/DD/YY` とするか `DD/MM/YY` とするかを決めます。このレジスタは `MOVE` の送り出し側にだけ書けます（HRLHLHCLANU020）。Server Express 2.0 と 2.2 の既定 `"MMDDYYYY"` と `"DDMMYYYY"` はそこと 4.0 から 5.1 で受け付けますが、その `MOVE` は `UDI082` として拒否します（[ガイド](../../using/directives.md#特殊レジスタ-current-date)）。テスト：ケース MDR-549 から MDR-555、`current_date_elsewhere_hrlhlhclanu020`、`current_date_with_long_years_hrcdrhcdir2c`。

`SOURCE-ENCODING`（GUID-8D8BB85B）と `RUNTIME-ENCODING`（GUID-12D27CD2）：ソースはプロジェクトまたは `--encoding` の指定どおりに、UTF-8 のバイト順マークを持つファイルは UTF-8 で読みますが（[input.md](../../using/input/README.md#byte-order-mark)）、英数字データはこれらの指令によるソースのエンコーディングで符号化します：

- 既定は `ANSI`（2.1 ～ 2.3 Update 1、`MF:LEVEL-16`、`MF:LEVEL-17` では `OEM`：それらの版の GUID-8D8BB85B。テスト `source_encoding_default_until_2_3_update_1_guid_8d8bb85b`）、バイト順マークがあれば UTF です（読み込み時に取り除くため、`run` などのコマンドはファイルを見て確かめます。言語サーバは分かりません）。`RUNTIME-ENCODING` があればその値で、どの UTF も UTF-8 になります。
- 両者が同じなら、リテラルのバイトはファイルのバイトそのままです。
- 異なるとき、またはソースのエンコーディングが分からないときは、英数字リテラルの ASCII 以外の文字を拒否します。変換に関わるシステムのコードページ `ANSI` と `OEM` がここでは分からないためです。ASCII はどれでも同じです。
- `SOURCE-ENCODING` は `ANSI`、`OEM`、`UTF8`、`UTF16` を受け付け、`$SET` にあれば拒否します（そのページが認めていないため）。`RUNTIME-ENCODING` は `ANSI`、`OEM`、`UTF8` を受け付け、最初のプログラムより前に書きます。

## Micro Focus の FLAG についての補足

マニュアル本文のアイコン付きの規則も、文法が見える構文を許可するものはマークになりました（`tools/mf-manuals/texticon-candidates.sh` が `reference/micro-focus/boxes/texticons.txt` から選び出し、`tools/mf-manuals/texticon-review.tsv` に判断があります）。何かを許可または禁止し、FLAG の方言のどれかを欠く 439 の文のうち、34 を残しました。ANS85 だけに何かを禁止する文は、それを ANS85、ANS85 が表す VS COBOL II、ANS85 を持つ FLAG のすべての方言の制限にします。そのため MF だけ、またはそれを許可する文の方言だけが持ちます。報告するようになったのは次のものです：

- `THAN` の代わりの `THEN`（`OSVS`、`MF`。`START` では `MF` だけ。HRLHLHPDF60A、HRLHLHPDFC05）。
- `= TO`、`> THAN`、`< THAN`（`OSVS`）。
- `END-IF` や `END-SEARCH` とともに使う `NEXT SENTENCE`（`VSC2`、`MF`。HRLHLHPDF90A、HRLHLHPDFC01）。
- 部分参照した `STRING` の受け取り側項目（`MF`、`OS390`。HRLHLHPDFC07）。
- `CORRESPONDING` での部分参照（ANS85 ではない。HRLHLHPDF60U）。
- 2 つの無条件文の間の `THEN` や `AND`（`OSVS`。HRLHLHCPRO01U）。文法は今これを読み飛ばさずに連結語として受け取ります。
- 同じ並びの中で `STOP RUN` の後にある文（`OSVS`、`VSC2`、`MF`。HRLHLHPDFC06）。
- 書き方 1 の `VALUES`（`OSVS`。HRLHLHPDF40R）。
- ほかの句の後の `REDEFINES`（`MF`）と対象を修飾した `REDEFINES`（`OSVS`。HRLHLHPDF40K）。
- `X` 定数（`VSC2`、`MF`）、`Z` と `H` 定数（`MF`）、連結した定数（`ISO2002`、`MF`、`XOPEN`。HRLHLHCLANU01）。
- 見出し部の段落名とプログラム名の後で省略した終止符と、`I-O-CONTROL` の各句の後の終止符（`OSVS`、`VSC2`。HRLHLHPDFX01、HRLHLHPDF20A）。
- プログラム名としての定数（`OSVS`、`VSC2`、`MF`。HRLHLHPDFX02）。
- `END-OF-PAGE` とともに使う `ADVANCING PAGE`（ANS85 ではない。HRLHLHPDFC0E）。
- 環境部の見出しの省略（`MF`。HRLHLHPDF201）。

ほかの文はマークにしません：

- 文法が見える構文を述べていない（作用対象の項類、節やレベルのような文脈、実行時に行うこと、説明）。
- または数である（添え字、修飾語、`AFTER` 指定、`PICTURE` の文字数）。
- または定数や `PICTURE` 文字列の文字の中のこと（整数の符号、奇数個の 16 進数字、通貨記号）か、リスト指令のこと（終止符のない `SKIP1`。構文解析の前に取り除かれます）。
- または、すでに枠からマークされていたもの（省略した部と見出し、正負条件の `ZEROS`、`CALL` の `GIVING` と `OMITTED`）。

アイコンのとおり、`FLAG"ISO2002"` は `X` 定数を報告します。2002 年の規格にはありますが、それについての唯一の文には `VSC2` と `MF` しかありません。

文法だけでは分からないものは、プログラムのほかの部分から判断します：

- `READ` と `START` の分割キー（`RECORD KEY IS K = A B` の `K`。READ 形式 5、START 形式 2）。
- `CALL` が呼び出すプログラムとしての手続きポインタ（GUID-53ED6D97）。
- 添字の中で指標名の `+` または `-` の後にあるデータ名（レベル 78 の定数は除く。HRLHLHCLANU045F002）。
- `FLAG"VSC2"` と `VSC2"3"` または `"4"`（既定）のとき、相対・索引・行順ではないファイルへの `WRITE` の `NOT INVALID KEY` と `END-WRITE`。これらは形式 3 にしかありません（HRLHLHPDFC33IMG。形式 4 ではすべての方言にあります）。
- 見出しを省略した手続き部（HRLHLHPDF602IMG）は、その前の語で報告します。これはプログラムのほかの部分の後にだけ認め、プログラムの終わりまで続きます。固定形式と可変形式では A 領域の語（段落名、節名または `DECLARATIVES`）から始まる場合だけです。そのため、文だけのもの（登録集原文など）はプログラムにならず、前の部が受け付けられなかったものを手続き部として試すこともありません。
- プログラム名の後の注記項、たとえば `PROGRAM-ID. P. THIS IS A COMMENT.`（HRLHLHPDFX05IMG。指令 `PROGID-COMMENT`、HRCDRHCDIR94）は、その最初の語で報告します。注記項は B 領域で `IS`、`AS` や属性の語ではない語から始まり、自由形式では行末まで、またはほかの段落や部を始める語の前まで（自由形式には A 領域がないため）、それ以外では次の A 領域の語の前まで続きます（Net Express 3.1、lrpdfx）。そのため、その後の A 領域の `REPLACE OFF.` は文のままです。`PROGID-COMMENT` がなければ、そこにある見出しは注記ではありません（[何も実行しないソース](../../using/source-units.md#a-header-behind-the-program-name-or-in-a-comment)）。B 領域にあるときは見出し自体を報告します。「B 領域から始めてもよい」にアイコン `ISO2002` と `MF` が付いているためです（HRLHLHCPRO01U984）。
- 機能名は `C01` から `C12` です（HRLHLHPDF205）。
- 添え字としての算術式（`T(I * 2)` など）は報告されます：これらの `FLAG` では関数を定義できない（`REPOSITORY` 段落、プロトタイプ、定義が報告される）ので、`FUNCTION` なしで名前の後に括弧があるものは表です（HRLHLHCLANU045F004）。
- `NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F` は `ABS` と同じく報告されます：構文図には枠がありませんが、ページの先頭に `ISO2002`、`ENT`、`MF` の記号があります（Visual COBOL と Enterprise Developer 6.0 から 11.0 の GUID-5166B535、BDDC067E、3BEA678D、65449310）。
- レポートのファイル記述の `LABEL` 句のデータ名は、その枠に `OSVS` の記号しかないので、`VSC2` では報告されます（HRLHLHRWRI01IMG、ここにある 18 版すべてで同じ）。

`FLAG"VSC2"` では `VSC2` のレベルが効きます（HRCDRHCDIR76。Object COBOL 4.1 の cyadir）：

- レベル 1 では、条件指定のない文の明示範囲符を報告します。たとえば `ON SIZE ERROR` のない `END-ADD` です。レベル 1 と 2 では `NOT` 付きの条件指定、`CLASS`、`SYMBOLIC CHARACTERS` も、レベル 1 では `EVALUATE` の `ALSO` も報告します。
- `END-IF`、`END-EVALUATE`、`END-PERFORM`、`END-SEARCH` はどのレベルでも使えます：これらの文が持つのは条件式であり（Net Express 3.1 の lrglos）、`AT END` や `ON SIZE ERROR` を例とする条件指定ではありません。また `IF` の構文図では `END-IF` に `VSC2` のアイコンがあります。
- レベル 4 はレベル 3 と同じです：Object COBOL 4.1 と Server Express 1.0 のそのページがそう述べており、予約語表でも両者の語は同じです。英語のページ（Reuze 6.0d と、ウェブで `VSC2` のレベルを検索して見つけた DOS 版 COBOL のヘルプ）もレベルについて同じことを述べています。

- [プログラムの動作を変えるオプション](option-effects.md)
