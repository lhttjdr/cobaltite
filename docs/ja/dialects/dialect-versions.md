# 方言のバージョン：その仕組みと出所

この文書は英語版 [`docs/dialects/dialect-versions.md`](../../dialects/dialect-versions.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `78f4056` です。

方言のバージョンがコードでどう扱われ、その規則がどこから来るかを説明します。

関連：[compatibility](compatibility/README.md) · [dialect-history](dialect-history.md) · [syntax-diagrams](syntax-diagrams.md) · [文書の目次](../README.md#文書の目次)

これに取り組む人のための文書です。何を選べるかは [README](../../../README.ja.md#バージョン) に、何がサポートされているかは [compatibility.md](compatibility/README.md) にあります。各バージョンがいつ出たかは [dialect-history.md](dialect-history.md) にあります。

## コードの中で

- `crates/cobaltite-rules/releases/*.toml`：各方言のバージョン。古いものが先です。それぞれの一つ前のバージョンと、Micro Focus ではレベル、予約語の表、製品名もあります（[semantic-rules](../execution/semantic-rules.md#コンパイラのリリース) を参照）。バージョンなしの名前は最新のものを意味します。
- `crates/cobaltite-grammars/src/dialects.rs`：方言。
- `crates/cobaltite-grammars/kg/Cobol.kg`：規則の一部の前に付ける印。たとえば `%only(MF GC)`、`%except(ISO<2002)`、`%only(IBM>=6.1)`。比較の後のバージョンは、これらのファイルにあるもの、または Micro Focus のレベルでなければなりません。
  - `OSVS`、`DOSVS`、`VSC2<3` は、その指令を伴う Micro Focus で、この指令は IBM の古いコンパイラの語を予約します。そのような構文はその指令があるときだけ存在し、`%except(MF OSVS)` の中でも同様です。
  - 指令は語を予約するだけなので（HRLHLHNOTN）、マニュアルで `OSVS` と印の付いた構文のうち、これらの語をどれも必要としないものは `%only(MF)` です。たとえば `= TO`、`> THAN`、`A (= B OR > C)`、ピリオドのない節と段落の見出しです。
  - 括弧は引用符の代わりになるので、`$SET` は `VSC2(2)` を `VSC2"2"` として読みます（HRCDRHCDIR0X）。
- `crates/cobaltite-grammars/words/MF-OSVS.txt`、`MF-DOSVS.txt`、`MF-VSC2.txt`、`MF-COBOL370.txt`、`MF-ENTCOBOL.txt`、`MF-MVS.txt`、`MF-OS390.txt`、`MF-SAA.txt`、`MF-ISO2002.txt`、`MF-BS2000.txt`、`MF-XOPEN.txt`、`MF-MS.txt`：これらの指令が予約するもの。Visual COBOL 8.0 の表によります（VSC2、COBOL370、SAA、MS のレベルについては `WORD 1 2`。`RETURNING` の `C370,(2)` はすべてのバージョンで `C370(2)` として読みます）。その表の `DG` 列は使いません。`DG` は語を予約しないためです（compatibility.md を参照）。
  - `MF-ANS85.txt` と `MF-ANS74.txt` は、その表の列 `85`（指令 ANS85）と `74`（指令なし）です。これらはどのレベルでも数えます。レベル（`MF"n"`）は Micro Focus 自身の語しか変えず（HRCDRHCDIR4E）、ANS85 はデフォルトで有効だからです（HRCDRHCDIR18）：そのため、`words/mf` ではレベル 7 からある `BINARY` は、レベル 1 から予約されます。レベル 22 では `words/mf` がそれらをすべて持ちます。
  - `DIALECT"OSVS"`、`"DOSVS"`、`"VSC21"` から `"VSC24"`、`"ANS85"` が設定する `NOMF` があると、それらだけが数えられます。
  - `NOMF` または `NOANS85` があると、厳格モードは、もう予約されていないキーワードを報告します。語を必要とする構文は、その語が予約されているところにしか存在しないからです。`EXEC ... END-EXEC` の中は報告しません。そのテキストは `END-EXEC` までなら何でもよく、プリプロセッサやほかのコンポーネントに渡るからです（HRLHLHPDF905）。
  - これらの指令は `$SET` と `DIALECT` が設定し、その語を必要とする構文もそれに従います（`crates/cobaltite-grammars/src/dialects.rs` の `WordDirectives`。テストは `crates/cobaltite-parser/tests/dialects.rs` の `micro_focus_has_these_with_the_words_of_ibm`、`micro_focus_without_its_own_words`、`notes_of_os_vs_cobol`）。
  - これらのファイルはどれも、SQL の型の名前である `CHAR-VARYING` を除いています。`words/mf` はほかの SQL の型名と一緒に、5.0 までだけそれを持ちます（下記）。
  - 作り直すには、`HRLHLHARES01U005.html` の最初の表の行を取ります：最初のセルが語で（`[EVALUATE]` の `[ ]` と `1. SELF` の番号は除きます）、続いて列 MF、74、85、I2、XO、SAA、OS、DVS、VS、C370、MVS、RM、MS、DG、BS、OS390、ENT、MGD、ACU が来ます。`...` は空のセルです。
  - `FILE-LIMIT`、`TRACK-AREA`、`TRACK-LIMIT`、`ACTUAL KEY`、`TOTALING` は `OSVS` が予約しますが、Micro Focus のどのマニュアルにもそれらを使う構文がないので、文法は Micro Focus にはそれらを与えません：
    - Object COBOL 4.1 から Visual COBOL と Enterprise Developer 11.0 まで、これらの語は予約語の表（lrares、HRLHLHARES01U005）にしかなく、`ACTUAL` は `ACTUAL-PARAMS` にしかありません。
    - Object COBOL 4.1 の prlimi は `NOMINAL KEY` はサポートされないとしています。
- `crates/cobaltite-grammars/words/MF-WINDOW1.txt`：`PREPROCESS"window1"` が ACUCOBOL-GT のウィンドウ構文のために予約する語（Visual COBOL 11.0 の BKUIUIWNSYS004）。`ENDP` の前に COLOR をそのプリプロセッサに渡すと、COLOR も予約されます。この構文には `WINDOW1` の印が付き、Micro Focus ではこの指令があるときだけ存在します。
- `PREXML`：Micro Focus の XML 構文（`ORGANIZATION IS XML`、`XD`、`COUNT IN`、`NAMESPACE`、`PROCESSING-INSTRUCTION`、`IS ATTRIBUTE`、`DOCUMENT-TYPE`、`CHECK VALIDITY`、`ASSIGN` のストリーム）の印です。Micro Focus では `PREPROCESS(PREXML)` があるときだけこの構文があります（BKDIDIXMLOS002、HRLHLHXMLS16）。この指令がないと、厳密モードはこの構文を報告します。
  - `DELETE`、`REWRITE`、`START`、`WRITE` の `KEY` 指定には印を付けていません。JVM COBOL の辞書にも `KEY` があるためです。
  - このプリプロセッサが予約する語を挙げたページはありません。
- OS/VS COBOL の NOTE（HRLHLHPDFA05、Object COBOL 4.1 の lrpdfa）。`OSVS`、`DOSVS`、`VSC2` 1 または 2 がそれを予約する場合と、Fujitsu：ピリオドまでの文は注記で、固定形式ではそれが始める段落も注記です。
  - その文の中の引用符は定数を始めません。`COPY` と `REPLACE` にとっても同じです：`NOTE DON'T. COPY A.` は `A` を複写します。
  - 自由形式では A 領域がないので、段落の最初の文であってもピリオドまでしか注記になりません：自由形式の NOTE を述べたマニュアルはありません（Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 の lrintr の「Free Format」は、A 領域と B 領域を区別しないとしか述べていません）。
  - その文はまず字句に分けられるので、そのためにはソースの方言を指定する必要があります。
  - これは手続き部の中、またはどの部よりも前（登録集原文の中など）に限ります：それ以外では NOTE は名前で、`CLASS NOTE IS 'A'` のように、NOTE が予約されているときは厳格モードが報告します。
- `crates/cobaltite-grammars/words/*.txt`：予約語。`WORD 6.1` はそのバージョンから予約され、`WORD 12 21` は 12 から 21 の前まで、`WORD` はすべてで予約されます。ISO は規格ごとにファイルを持ちます。
- `crates/cobaltite-parser/tests/dialects.rs`：テスト。たとえば `versions_of_compilers`。
- プロジェクト：`dialect` はレコードの配置を選び、`syntax` は、それが別の方言である場合に厳格モードの方言を選びます。
- バージョンの記憶域の規則：バージョンがその方言の組み込みの記憶域の規則を使うのは、その規則がそのバージョンで成り立つとわかっている場合だけです（`releases/*.toml` の `checked`）。それ以外のバージョンは、コマンド行でもプロジェクト（`dialect` と `syntax`）でも `layout`、`run`、`rules` が拒否し、メッセージは `--rules` または `rules` を示します。`check` は方言の規則で続けます。
  - わかっているもの：MF.toml と IBM.toml が引くマニュアルの版である `MF:VC-11.0` と `IBM:6.4`、記憶域のページが 11.0 と同じ `MF:VC-12.0`（[注 6](compatibility-notes/README.md#note-6)）、FUJITSU.toml の元である V10.2 の COBOL文法書（B1WD-1361-03Z0：1.3.5、5.4.12、5.4.15。BINARY は 2、4、8 バイト、INDEX と POINTER は 4 バイト、SYNCHRONIZED は 2 と 4 バイト境界）による `FUJITSU:10.2`、記憶域のページが MF.toml と同じことを述べている `MF:VC-2.1`、`MF:VC-2.2`、`MF:VC-2.2-U1`、`MF:VC-2.2-U2`、`MF:VC-2.3`、`MF:VC-2.3-U1`、`MF:VC-2.3-U2`（とそれらを表すレベル 16 から 18。下の一つ目の表）、記憶域のページが同じことを述べている `MF:VC-8.0`、`MF:VC-9.0`、`MF:VC-10.0`（9.0 と 10.0 を表すレベル 22 と 23 も。下の二つ目の表）。
  - わからないもの：Micro Focus のほかのレベル（2.1 より前、3.0 から 7.0）、6.4 より前の IBM、V10.2 より後の Fujitsu。4.0 からは USAGE BINARY にバイト数を書けます（HRLHLHPDF40Q）。方言のレイアウトはバージョンで変わりうるということです。
  - `cobaltite.toml` の `dialect = "MF:VC-2.3-U2"` は `dialect = "mf"` と `syntax = "MF:VC-2.3-U2"` と同じです。`ibm:` と `fujitsu:` も同様です。
  - わかっているバージョンでの違いは `rules/MF.toml` と `rules/MF-run.toml` の `since` にあります（Net Express の切り捨ての表や、2.2 Update 1 までは `INTLEVEL"4"` がなければ 2 進項目が 18 桁までであることなど。[根拠](../evidence/micro-focus.md#mf-long-binaries)）。
  - そのようなバージョンでは `check` がファイルごとに一度警告し（`check.dialect.storage-unchecked`、種類 `uncertain`）、方言の規則で続けます。`layout` は `--project` を受け付けません。
  - そのようなバージョンでは、言語サーバーとデスクトップアプリケーションはオフセットと長さを表示しません。名前、句、レコードの行は残り、ファイルに一つの警告が理由を示します。
    - データ項目のホバーは "Offset and length not shown" と理由を表示します。
    - デスクトップアプリケーションのインスペクターとレイアウトの表は、バイトの代わりに理由を表示します。
    - テスト：`storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q`（backend）、`hover_withholds_layouts_where_the_storage_rules_are_not_known_hrlhlhpdf40q`（言語サーバー）、それぞれ規則がわからない `MF:VC-3.0` と、規則がわかる `MF:VC-8.0` から `MF:VC-11.0` で。
  - インデクサーが読む `analyze` のグラフ出力も、そのようなバージョンではオフセット、長さ、集団項目のサイズを書きません。各 `Program` は理由を `storage_unknown` として持ち、各 `DataItem` は `unknown: ["storage-rules"]` を持ちます（[グラフ出力](../ai/graph-export/README.md#記憶域規則が分からないとき)）。テスト：`apps/cobaltite-cli/tests/graph.rs` の `storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q`、規則がわからない `MF:VC-3.0` と、規則がわかる `MF:VC-8.0` から `MF:VC-11.0` で。

Micro Focus 2.1 から 2.3 Update 2 の記憶域のページ（各版の日本語の Enterprise Developer のマニュアルと Visual COBOL 2.3 Update 2）。どのページも 7 つの版で同じことを述べ、MF.toml とも一致します：

| ページ | 内容 | 規則 |
| --- | --- | --- |
| HRCDRHCDIR61 | 省略値 SIGN"ASCII"。2.3 Update 1 からは省略値に SIGN"TRAILING" も入る | `storage.embedded-sign`、`storage.default-sign` |
| HRLHLHCLANU933 | SIGN 句のない符号付き項目は末尾の桁に符号を持つ | `storage.default-sign` |
| HRCDRHCDIR1T | 省略値 CHARSET"ASCII" | `storage.charset` |
| HRCDRHCDIR83 | 省略値 NOMFSYNC | `storage.sync` |
| HRLHLHPDF40N | IBMCOMP なしでは SYNCHRONIZED は説明のためだけ | `storage.sync` |
| HRLHLHCLANU935 | COMP のバイト記憶モードの大きさ：38 桁まで 1 から 16 バイト、表はすべて同じ | `storage.binary`、`storage.comp-5` |
| HRLHLHPDF40Q | オブジェクト参照は 4 バイト。COMP-X は 1 から 8 バイトで 2、4、7、9、12、14、16、18 桁。バイト数を書く USAGE BINARY はない | `storage.usage.OBJECT-REFERENCE`、`storage.comp-x` |
| HRLHLHCLANU943、HRCDRHCDIR3T | COMP-5 と COMP-X は 38 桁または X(16) まで。2.2 Update 1 までは `INTLEVEL"4"` が必要で、なければ 18 桁または X(8) まで。2.2 Update 2 からは `INTLEVEL` は常に 7 | `storage.binary`、`storage.comp-5`、`storage.comp-x` |
| HRCDRHCDIR4N | 省略値 NOODOSLIDE | `storage.after-variable-table`。5.0 からはブール項目についての注があります。[効果](compatibility/option-effects.md)を参照 |
| HRLHLHEDBC0O | NCHAR の PICTURE は N、B、/、0 だけ。SYNCHRONIZED は無視される | `storage.usage.NCHAR` |

`storage.binary.given-bytes` はバイト数を書く USAGE BINARY についての規則で、2.x にはその書き方がありません。

Micro Focus 8.0、9.0、10.0 の記憶域のページ：

| リリース | 読んだページ | わかること |
| --- | --- | --- |
| 8.0、9.0 | HRCDRHCDIR61、HRCDRHCDIR1T、HRCDRHCDIR83、HRCDRHCDIR3T、HRLHLHPDF40N、HRLHLHPDF40Q、HRLHLHCLANU935、HRLHLHCLANU943、HRLHLHEDBC0O（日本語） | 11.0 と同じ文章 |
| 10.0 | 英語、docs.rocketsoftware.com：SIGN `1U3j1G6nhak1523L~VSFDw`、CHARSET `8EGNbV3pZV81aLSsNi05VQ`、MFSYNC `_KVHXWchv22AT6vWyjAYeA`、SYNCHRONIZED `LB42amr2UjmCPsqZYCDhDw`、USAGE `orn0QZ4XgkL2ETAB_kfGIw`、Computer Memory Natural Boundaries `Db5HBKCaSkXQZ2eBDb04gA` | 12.0 と同じ内容 |

10.0 の日本語のページは 8.0 と 9.0 のファイルそのものなので、10.0 の根拠にはしません。

バージョンにかかわらず、すべてを構文解析します。バージョンが意味を持つのは厳格モードだけです。警告がバージョンを挙げるのは、その方言のバージョン間で違いがある場合だけです。

文法はすべての方言の構文を持つので、ある語がある方言ではキーワードで、別の方言では名前であることがあります：たとえば IBM の `COLOR` です。語は次の場合に名前とみなされます：

- ソースがそれを、レベル番号、`FD`、`SD`、`SELECT`、`INDEXED BY` の後で宣言しており、かつ
- その方言がそれを予約しないことが分かっている。

その場合、ほかの方言のものとして印を付けた構文は、そのような語で始まることができません。そのため `WAIT` は、その名前のデータ項目を持たないソースでは引き続き文であり、厳格モードはそれについて警告します。登録集は、展開された場合だけ数えます。

## detect の判定方法

`cobaltite detect`（`crates/cobaltite-parser/src/detect.rs`）は、重み付けなしで 3 種類の証拠を持ちます：

1. 方言やバージョンを除外するもの：文法の印による、それらが持たない構文と、それらが予約する名前。
2. 一つだけが持つもの：そのような構文、いくつかの指令、そして Visual COBOL のプロジェクトファイル（`.cblproj`、`.cobolProj`、`.project`）。後者はソースが何でコンパイルされるかを示します。
3. ヒント。あるコンパイラで一般的だが、ほかのコンパイラでもありうるもの：注記、ライブラリルーチン、コンピュータの名前、またはメイクファイル、スクリプト、JCL の中のコンパイラのコマンド。

プロジェクトファイルとスクリプトは、フォルダを与えた場合だけ数えます。`cobc --list-system` により GnuCOBOL も持つルーチンは両方に対するヒントで、残りの `CBL_` は Micro Focus に対するヒントです。

ソースは一つのタブ長で読み、4 桁ごとのタブ位置は指定したときだけ使います：それは Micro Focus の IDE の既定で、ビルドが使うコマンド行の既定は 8 です（HRCDRHCDIRCE）。

- `--dialect MF` がないとき：`--tab-length` の値（既定は 8）と `--tab-stops`。`--dialect GC` では、タブは[タブ位置までの空白](../using/other-results.md#gnucobol-の定数の中のタブ)になります。
- `--dialect MF` のとき：ソースの外の指令の `SOURCETABSTOP` の値。出所は `cobol.dir`、`directives.mf`（9.0 以降）、`$COBDIR/etc/cobopt` と `COBOPT`（UNIX のみ）、`--directives` で、最後のものが有効です。ないときは `"8"`、`NO-SOURCETABSTOP` ではタブは 1 桁です。
- `--dialect MF` のとき、`SOURCETABSTOP` と異なる `--tab-length`（`SOURCETABSTOP"4"` があるときの明示的な 8 も含む）と `--tab-stops` は拒否され、終了コードは 2 です：Micro Focus にはプロジェクトのタブ長がなく、`SOURCETABSTOP` だけがあります。`check`、`run` ほかすべてのコマンドも、MF のソースを同じタブ位置で読むので、同じように拒否します。

| 答え | どんなときか |
| --- | --- |
| その方言 | ソース中の何かがその方言だけのものである |
| おそらく | ほかが除外されている、またはヒントがそれを示す |
| 明らかでない | 複数が残っており、それらを一覧表示する |
| 共通の COBOL | どのコンパイラも区別するものがない |

フォルダには一つの答えが出るので、一つのプロジェクトを与えてください。複数のコンパイラ向けのソースの集まりには正しい答えがありません。

判定は印と同じ程度にしか正しくありません：文法が誤って一つの方言に限定しているものは、誤った方言へと導きます。そのため、見つかったものを、それぞれ最初の場所とともに一覧表示します。

## 出所

これらについて持っているものは [compatibility.md](compatibility/README.md#方言とバージョン) の表にあります。


| 方言 | 出所 | 分からないこと |
| --- | --- | --- |
| ISO | 1985 年：その組み込み関数モジュール ANSI X3.23a-1989 を収めた FIPS PUB 21-3（42 関数、2.5 から 2.46 節）。2014 年：草案 CD 1.2（2009）とその変更一覧、および FCD 1.0（2010、SC22 N4561）。FCD 1.0 の予約語（8.9）と 87 関数（15 章、15.7 から 15.93）は CD 1.2 と同じです。`-std=cobol85`、`2002`、`2014` を指定した GnuCOBOL 3.2 | 2014 年の出版された規格：公開されている最新の本文は FCD 1.0 です。2023：公開された新機能の一覧（COBOL コンソーシアム、2024）だけで、予約語、関数、指令はありません（[証拠](../evidence/README.md#versions-and-iso-t0015)） |
| IBM | Enterprise COBOL の言語リファレンス 4.2、5.2、6.1 から 6.4、および 6.4 の移行ガイド | 5.1 は変更一覧だけによります。PTF が追加したものは、そのバージョンの最初からあるものとして数えます |
| Micro Focus | Object COBOL 4.1、Net Express 3.0、3.1、4.0、5.0、5.1 WrapPack 1、Server Express 2.0、4.0 SP2、Enterprise Developer 2.1 から 2.3、Enterprise Developer 2.3 Update 1、Visual COBOL と Enterprise Developer 2.3 Update 2 と 3.0 から 11.0（日本語版は索引 `manuals.asp` から。[下記](#japanese-manuals-of-micro-focus)）の予約語と文脈依存語の表。それぞれ `MFLEVEL` のレベル付き。リリースノート | レベル 1 から 9（HP MPE/iX 5.0 の COBOL 3.2 の表を除く）と 13 から 15（追加された語を除く）の製品の表 |
| ACUCOBOL-GT | Reference Manual 8.1.3 | 別の本にある関数。予約語は付録 B（8.1.3、9.2.5、10.0、10.0.1、10.2）にありますが、文法はまだそれに従っていません。`-std=acu` を指定した GnuCOBOL 3.2 はいくつかの語を知っていますが、それは証拠になりません |
| RM/COBOL | Language Reference Manual 12 とその補遺 12.14 | なし。バージョン 2.0 用のオプションだけが名前にする語も予約されています |
| Fujitsu | NetCOBOL V10.2 と V10.5 の COBOL文法書（B1WD-1361-03Z0、-06Z0）、V11.0 から V12.2 の Language Reference（B1WD-3304-01ENZ0 から -05ENZ0、B1WD-3477-01ENZ0 から -04ENZ0）、V12.2 の COBOL文法書（B1WD-3442-06Z0、2020）、Linux 用 V12 と Windows 用 V13 のリリースノート、Linux 用 V13 のソフトウェア説明書（J2UL-S566-01Z0） | 一覧としての V10.4 の予約語と、V13 が追加したもの（あれば）。V13 の COBOL文法書は製品の CD-ROM にしかありません（J2UL-S566-01Z0、3.1。[証拠](../evidence/README.md#netcobol-acu-hitachi-t0009)） |

#### 版のない方言

版のない方言と、`reference/` にあるその資料（2026-12）：

- ILE COBOL：IBM i 7.3 と V6R1（SC09-2539-06、2008）の Language Reference です。COBOL/400 V3R0M5 は ILE より前のコンパイラです。ここでは ILE COBOL はまだ一つの版です：V6R1 はまだ版の印に使っていません。
  - V6R1 の付録 E（637 ページ）は `COMP-5` と `COMPUTATIONAL-5` をサポートされないものとし、7.3 は IBM 拡張としています。
  - 7.3 の「What's New」（5-7 ページ）は 7.1、7.2、7.3 で加わったものを挙げています。
  - V5R3 と V5R4 は同じ IBM のサーバーにあり、V7R1 はありません（[証拠](../evidence/README.md#versions-and-iso-t0015)）。
- ACUCOBOL-GT：8.1.3 の Reference Manual と、extend 9.0、9.1、9.2（9.2.1 から 9.2.5 を含む）、10.0（10.0.1 を含む）、10.1（10.1.1 を含む）、10.2（10.2.1 を含む）のリリースノートです（`reference/acucobol/`）。リリースノートによる、各版が言語に加えたもの（ECN 番号つき）：
  - 9.0：`DISPLAY ... UPON ENVIRONMENT-VALUE`（ECN-3984。8.1.3 には `DISPLAY` の形式 17 の `UPON ENVIRONMENT-NAME` しかない）、`>>IMP MARGIN-R IS AFTER END OF RECORD` とオプション `-Sl`（ECN-3892）、`$XFD` の継続行と `WHEN` の複雑な条件（ECN-3953、ECN-3973）、.NET コンポーネントのインライン `DISPLAY`（ECN-3983）と .NET オブジェクト（ECN-4031）。
  - 9.1：プログラムの終わりに `EXIT PROGRAM` があるものとみなす（ECN-4042）、グリッドのプロパティの `INQUIRE`（ECN-4059）。
  - 9.2：プロパティ `FOREGROUND-RGB`、`BACKGROUND-RGB`、`ITEM-COLOR`、`SELECTION-COLOR`、`TRANSPARENT-COLOR`、`SORT-TYPES`（ECN-4218）、`LOCK MODE AUTOMATIC WITH LOCK ON RECORD WITH ROLLBACK` の解析（修正、ECN-4181）、RM/COBOL だけにあった数字でない項目の `CALL ... RETURNING` を受け付けなくなった（ECN-4204）。9.2.1 から 9.2.5 は修正だけです。
  - 10.0：照合順序を指定した表の `SORT`（ECN-4279）、プロパティ `AUTOFILL-*`（ECN-4341）、オプション `-Wu`（ECN-4348）。10.0.1 は修正だけです。
  - 10.1：Unicode のランタイム（ECN-4363）。構文の変更はありません。
  - 10.1.1：ECN-4483（OEM データ、`TRANSLATE-TO-ANSI` の復活）だけで、ほかは修正です。構文の変更はありません。
  - 10.2：`FUNCTION` の代わりの `$`（ECN-4489）、関数 `INTERVAL-TIMER`、`COUNT-LEADING`、`COUNT-TRAILING`、文字を指定する `TRIM`（ECN-4487、ECN-4490）、プロパティ `ATW-CSS-CLASS` と `ATW-CSS-ID`（ECN-4484）。
  - 10.2.1：ECN-4540（`RETURN-CODE` と `RETURN-UNSIGNED` をスレッドごとに保持）、ECN-4552、ECN-4560、ECN-4577、ECN-SQL160、ECN-SQL161。構文の変更はありません。

  どれも 8.1.3 のマニュアルの形式を変えないので、その構文図（`crates/cobaltite-parser/tests/diagrams/acucobol/`）はどれもすべての版のもので、`versions: 8.1.3-10.2` です。テスト：`acucobol_10_1_1_and_10_2_1_add_no_syntax_ecn_4483_4540`。

  ここでは ACUCOBOL-GT は一つの版です。9.0 から 10.2 で加わったもののうち Cobaltite にあるのは文字を指定する `TRIM` だけで、extend 11.0 のとおりに実行するので、版で区別するものがありません。

  10.1.1 と 10.2.1 のリリースノートは Wayback Machine の写しです。docs.rocketsoftware.com の 10.5.1 と 11.0 のドキュメントの付録 C にも同じ変更が載っています（[証拠](../evidence/README.md#versions-and-iso-t0015)）。
- RM/COBOL：12 の Language Reference と 12.14 の補足です。補足にある 12.01 から 12.14 のコンパイラの項目は修正で、構文を変えないので、ここでは 12 を一つの版とします。
  - それより前の版のマニュアルも `reference/` にあります：7.5 と 8.0 の Language Reference、Syntax Summary、User's Guide、9 の第 1 版、10 の 10.01 の readme、11 の Supplement A、12 の User's Guide と 12.07 から 12.13 の補足です。
  - 構文図はまだ版ごとに印を付けていません。
- Hitachi COBOL2002 はここでは一つの版 04-70 で、それ以前の各版で追加されたものを持ちます。変更履歴は各変更をバージョンだけでなくプラットフォームにも結びつけているので、版ごとのバージョンは設けていません。下に挙げる関数と形式が 04-70 にあることはテストで固定しています（形式のない 04-70 の `STRING` の規則は除く）：`hitachi_functions_by_edition_gd450576_gd450588` と `hitachi_syntax_by_edition_gd450576_gd450588`。
  - 出典：言語 拡張仕様編 3021-3-605-40、-50、-60（04-00 から 04-70）と 3020-3-D45-Q0（01-00 から 03-05）、および itpfdoc.hitachi.co.jp の HTML 版にある日本語の変更履歴：各版の「変更内容」、-60 の付録D（3021-3-605 から -50）、D45-Q0 の付録C（A0 から P0）。PDF から日本語を取り出すには poppler-data が要りますが、HTML なら要りません（[証拠](../evidence/README.md#versions-and-iso-t0015)）。
  - 関数：03-05 で `COUNT-CHAR`、`DISPLAY-OF`、`LENGTH-OF-SUBSTRING`、`NATIONAL-OF`、`SUBSTRING` がサロゲートと IVS に、AIX と Linux では UCS-4 にも対応。Windows の履歴はこれらの関数を「追加した」とし、AIX と Linux の履歴は「対応した」としています。04-00 で `COUNT-CHAR`、`LENGTH-OF-SUBSTRING`、`SUBSTRING` が日本語 EUC に対応。04-60 で Linux x64 に `CONVERT-CODE`。
  - 構文：コマンド行のアクセスの `SPECIAL-NAMES` の形式（03-00）、`FILE-CONTROL` の `ALTERNATE RECORD KEY` と `I-O-CONTROL` の `APPLY FILE-SHARE`（03-01）、動的長基本項目と日本語集団項目（Windows と Linux の 03-01、AIX の 03-02 の履歴）、数字項目のけた拡張に伴う `STRING` の構文規則（04-70）。ただし `STRING` の形式は標準仕様編にあるので、ここにはありません。
  - 残りはプラットフォーム、オプション、実行時の動作です。たとえばオプション `-FunctionECSup,CodeConvErr` は、`CONVERT-CODE`、`DISPLAY-OF`、`NATIONAL-OF` が文字コード変換エラーで `EC-ARGUMENT-FUNCTION` を起こさないようにします（04-70）。
- NonStop COBOL：マニュアルは一つ（862332-003、2018）で、HP や HPE 自身が出したほかのリリースは見つからなかったので、二つの版の予約語は比べられません（[証拠](../evidence/README.md#versions-and-iso-t0015)）。
  - 520347-006（2010）は第三者のサイトの写ししかなく、使いません。
  - HP 自身の 520347-003 と -004（Wayback Machine、2008）は途中で切れていて開けません。
  - HPE の c02126620 は 862332-001（2016）で、手元のマニュアルの初版です。
- GnuCOBOL：cobc 3.2 そのもの、3.2-dev のマニュアル、3.2 のソースの `NEWS`（`reference/` にはありません）です。`NEWS` は OpenCOBOL 1.0 以降の各リリースの新しい構文を挙げています。3.2 より前のリリースの予約語はありません。

#### 規格についての厳密モードの検査

規格については、文法では判断できないことも厳密モードで検査します（2026-12）：

- 01 レベルと 77 レベルの `OCCURS` はどの版でも認められません：ANSI X3.23-1985（FIPS 21-2）の 5.8.3 規則 (1)a、2001 年の FCD の 13.16.36.2 規則 1a、2009 年の CD 1.2 の 13.18.37.2 規則 1a で、01、66、77、88 レベルが対象です。ほかの方言ではこの検査をしません。
- デバッグ行：1985 では `>>D` を、2014 と 2023 では両方を報告します。
  - 1985 年の規格には標識領域の `D` があります（7.3）。
  - 2002 年の規格には浮動の `>>D` もあって、どちらも廃要素とされています（FCD の 6.2.7）。
  - 2014 年の規格は `WITH DEBUGGING MODE` とともにこれらを削除しました（2009 年の CD 1.2 の附属書 D.2）。

2023 年の規格は見本のページしかないので、2014 年に削除されたものを戻していないとみなします。

#### NetCOBOL

NetCOBOL について分かっていること：

- `LOCAL-STORAGE` と `RECURSIVE` は、リリースノートによれば V10.4 で入りました（ほかのシステム向けの V10.5 はどちらも持っていません：その語は V10.2 のものです）。
  - V11.0 はさらに 5 つの語を持ち、UTF-32 と文字の変換に関わるものなので、そのバージョンのものとみなしています。
  - V10.4 自体の一覧は見つかりませんでした。
- `COMP-6` は V11.1 では .NET 用だけで、V12.0 でほかのものにも入りました。語の一覧は V11.1 からそれと `COL` を持っています。V12.0 と V12.2 の一覧は同じです。
- V11.0、V11.1、V12.2 の言語解説書の構文図を節ごとに比べると：
  - V11.1 で入ったのは `ALPHABET` の `ASCII`、`COLUMN` の代わりの `COL`、`ON ESCAPE` と `NOT ON ESCAPE`、第 10 章の `ACCEPT` と `DISPLAY` の `AUTO-SKIP`、`BEEP`、`LENGTH-CHECK`、`EMPTY-CHECK`、`NO-ECHO`、`FOREGROUND-COLOUR`、`BACKGROUND-COLOUR`、ほかに `COMPUTE` の `EQUAL` と `EQUALS`、`CLOSE` の `REEL` と `UNIT` の後の `LOCK` です。
  - V12 で入ったのは `IS <>` と、`->` の前の添字付きポインタを囲む括弧で、V11.0 と V11.1 は括弧なしで描いています（1.4.4）。
  - テストは `crates/cobaltite-parser/tests/diagrams/fujitsu` の富士通の構文図の変種 `@11.0` と `@11.0-11.1` です。
- V10.2 と V10.5 の COBOL文法書を V11.0 の言語解説書と節ごとに比べると、V11.0 で入ったもの以外は同じです。V11.0 で入ったのは次のものです：
  - `ALPHABET` の `FOR ALPHANUMERIC`、`FOR NATIONAL`、複数の符号系名、`SJIS`、`UTF8` と UTF の名前（両方とも 89 ページ）
  - `ENCODING` 句
  - `INITIALIZE` の `WITH FILLER`
  - 6.4.34 の `READ` の書き方 4（V10.2 は Micro Focus の機能の 10.5.1.1 に持っています。474 ページ）
  - `MOVE CONVERSION`
  - `COPY` の `ENCODING`
  - 第 10 章の `ACCEPT` と `DISPLAY` の `CONTROL` 指定
  - 第 10 章の `CONTROL` 句（V10.2 の画面データ記述項には名前がありますが、それを描く節はありません）
  - `FETCH` の `FIRST` と `LAST`（V10.5 では .NET だけ。埋込み SQL の文法には版の印がないので報告しません）

  `RECURSIVE` と `LOCAL-STORAGE` は V10.4 で入りました。第 12 章（.NET）はどちらにもありません。V10.5 と V10.2 の違いはこの `FETCH` だけです。テストは変種 `@10.2-10.5`、`@10.2-11.0`、`@10.2-11.1` と、`ENCODING` の仕様の `before: flagged` です。
- V13.0 は次のものを追加しました：
  - `COPY` と `REPLACE` での語の一部
  - `ADD` と `SUBTRACT CORRESPONDING` での数字でないデータ項目を持つ集団項目
  - `INSPECT` の `TRAILING` 指定
  - `MOVE` の送り出し側としての整数関数と数値関数
  - 整数が書けるところならどこでも `LENGTH`
  - `ACCEPT` と `DISPLAY` の `COMMAND-LINE`
  - そしてほかのコンパイラと同じような利用者語とゾーン 10 進数

  リリースノートは予約語について何も述べておらず、オプション `RSV` は V12 にも V13 にもセットを挙げていませんが、それは何の証明にもなりません：V11.1 の語についてもセットを持っていないからです。

#### Micro Focus のレベル

`MFLEVEL` のレベルは、次のものによります：

- その指令についてのページ（11.0 からは `LANGLEVEL` と呼ばれます。Visual COBOL 11.0 の HRCDRHCDIR4E）
- 1 から 9 は予約語の表の凡例（Server Express 4.0 SP2、Net Express 5.0、REUZE Developer 6.0d の `lhares01.htm`）
- 11 と 12 は Net Express 5.0、5.1 と Server Express 4.0 SP2 の予約語の表（`lhares01.htm`）にもよります：

| レベル | 製品 | レベル | 製品 |
| --- | --- | --- | --- |
| 1 | LEVEL II COBOL、LEVEL II COBOL/ET、Professional COBOL | 6 | COBOL/2 V2.4、COBOL/2 Workbench V2.4 |
| 2 | VS COBOL Workbench V1.2 | 7 | COBOL/2 V2.5、COBOL/2 Workbench V2.5 |
| 3 | VS COBOL Workbench V1.3 と V2.0、Professional COBOL V2.0、Micro Focus V1.5 | 8 | COBOL V3.0、COBOL Workbench V3.0 |
| 4 | COBOL/2 V1.1、Microsoft COBOL V3.0、IBM COBOL V2 | 9 | COBOL V3.1、COBOL Workbench V3.1 |
| 5 | COBOL/2 V1.2、COBOL/2 Workbench V2.3 | | |
| 10 | COBOL 3.2 | 18 | Visual COBOL と Enterprise Developer 2.2 Update 2 |
| 11 | Net Express 3.0、Visual Object COBOL 1.0 | 19 | 3.0、4.0 |
| 12 | Net Express 4.0 から 5.1、Server Express 4.0 から 5.1、Mainframe Express 3.0 と 3.1 | 20 | 5.0 |
| 13 | Net Express 5.1 with WrapPack 2 | 21 | 6.0、7.0 |
| 14 | Net Express 6.0 | 22 | 8.0、9.0 |
| 15 | 6.0 with service pack 1、5.1 with WrapPack 5、Visual COBOL R1 | 23 | 10.0 |
| 16 | Visual COBOL R3、Enterprise Developer 2.0 | 24 | 11.0 |
| 17 | Visual COBOL と Enterprise Developer 2.2 Update 1 | | |

レベル 23 と 24 は 10.0 と 11.0 で、バージョンのない `MF` は既定のレベル `LANGLEVEL"24"` の 12.0 です：

- 12.0 の `LANGLEVEL` のページ（`~E4ZeWhLTSvyOkPcN7EanA`）は 23 を 10.0、24 を 11.0 以降とし、既定を `LANGLEVEL"24"` としています。11.0 のページ（HRCDRHCDIR4E）も同じです。
- これらのレベルの予約語は 10.0 から 12.0 の英語の Reserved Words Table（docs.rocketsoftware.com）のものです：10.0 は 16 と 21 から 23 に語を加え、11.0 は 24 に `CONDITION-VALUE` と `IGNORING` を加えます（下記）。
- amc にある 10.0 と 11.0 の日本語の表は 8.0 のファイルそのもので、23 や 24 の語がないので使いません（[compatibility-notes.md の注 5](compatibility-notes/strict-mode.md#note-5)）。
- 規則も `MF` だけを最後のレベルとします（`Rules::level_of_micro_focus` は none）。そのためパーサー、言語サーバー、規則は一致します。
- ソースまたは外部の `MFLEVEL"n"`（`LANGLEVEL`）は、そのバージョンの表から n までの語を選びます。バージョンがなければ 12.0 の表で、レベル n の製品の表ではありません：`MF"10"` は `FORMAT` を予約しませんが、Object COBOL 4.1 は予約します。
- テスト：`crates/cobaltite-grammars/src/dialects.rs` の `micro_focus_without_a_version_e4zewhltsvyokpcn7eana`。

Visual COBOL 12.0（2026 年 10 月）には独自のレベルがありません：

- その "Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0"（docs-be.rocketsoftware.com、`visualcobol_rn12_120_pdf`）は、マニュアルと同じく `LANGLEVEL"23"` を 10.0 に、`"24"` を 11.0 に置いています。
- `MFLEVEL` から `LANGLEVEL` への改名と、`ARITHMETIC`、`COPYSEARCH`、`DIALECT`、`FLAG`、`FP-ROUNDING`、`PERFORM-TYPE`、`SIGN` の値 `"MF"` から `"ROCKET"` への改名も、12.0 ではなく 11.0 のものとしています。
- 12.0 の予約語は挙げられていません。

"What's New in Visual COBOL 12.0"（22、23、25 ページ）と "Significant Changes in Release 12.0"（105 ページ）によれば、12.0 がプログラムについて変えたのは次のとおりです：

- 制御リテラル（control literals）：エスケープされた文字で改行やタブなどの制御文字を表す新しい種類のリテラル。構文が書かれていないので、サポートしません。
- `CHECKDIV"ILZERO"`：`ON SIZE ERROR` がないときのゼロ除算の結果は 0。`TRUNC"ACU"`：`MOVE` の受け取り側が `COMP-5` 項目のとき 10 進で切り捨てる。前者はここでは拒否され、後者は open の規則として受け付けます（[互換性](compatibility/options.md#ソース中のオプション)を参照）。
- 新しい指令 `JVMGENERICREFERENCE` は JVM COBOL 専用です。
- 実行時システムはファイルをロックするとき、同じファイルへのハードリンクを同じファイルとみなし、開いている間に置き換えられたファイルを新しいファイルとみなすようになりました。

したがって 12.0 はここでは一つのバージョンで、レベルは 11.0 と同じ 24、予約語の表も 11.0 のものです。両者の英語の表が同じだからです。

#### Micro Focus の各バージョンの予約語

Micro Focus の各バージョンは自分の製品の予約語の表を使い（`words/mf`）、ソースの `MF"n"` はその表のそのレベルまでの語を選びます（HRCDRHCDIR4E：レベルはそのレベルの「予約語を有効にする」）。表は次のとおりです：

- COBOL 3.2（レベル 10、`MF:COBOL-3.2`）の言語リファレンスの付録 D（HP による MPE/iX 5.0 向けの再版）を `changes.1` で訂正したもの
- Object COBOL 4.1（レベル 10）、Net Express 3.0、3.1、Server Express 2.0、2.2 SP1（11）、Net Express 4.0（12）の `lrares`
- Net Express 5.0、5.1 WrapPack 1、Server Express 4.0 SP1、SP2、5.0（12）の `lhares01`
- Enterprise Developer 2.1、Visual COBOL と Enterprise Developer 2.2、2.2 Update 1、Update 2、2.3、そして 3.0 から 9.0 の HRLHLHARES01U005 と HRLHLHARES04
- さらに 10.0 から 12.0 の Reserved Words Table（docs.rocketsoftware.com）

レベルとバージョン：

- 各製品のレベルはその表の最高のレベルで、2.1 から 2.3 は、レベル 13 から 18 を初めて挙げた 2.2 Update 2 の `MFLEVEL` のページによります：16 は "Visual COBOL R3 or later; Enterprise Developer 2.0"、17 は 2.2 Update 1、18 は 2.2 Update 2（既定 `MF"18"`）なので、2.1 と 2.2 は 16 です。それより前の 2.1、2.2、2.2 Update 1 のページは 1 から 12 だけを挙げています。
- 同じレベルで表が異なる製品は別のバージョンです（`MF:NE-3.0`、`MF:NE-3.1`）。
- 製品のあるレベルはその最新の製品を指します：`MF:LEVEL-10` は `MF:OC-4.1`、`MF:LEVEL-11` は `MF:SX-2.2`、`MF:LEVEL-12` は `MF:NE-5.1`、`MF:LEVEL-16` は `MF:VC-2.2`、`MF:LEVEL-17` は `MF:VC-2.2-U1`、`MF:LEVEL-18` は `MF:VC-2.3-U2`、`MF:LEVEL-19` は `MF:VC-4.0`、`MF:LEVEL-20` は `MF:VC-5.0`、`MF:LEVEL-21` は `MF:VC-7.0`、`MF:LEVEL-22` は `MF:VC-9.0`、`MF:LEVEL-23` は `MF:VC-10.0`、`MF:LEVEL-24` は既定の `MF:VC-12.0` です（12.0 は新しいレベルを加えません。11.0 は `MF:VC-11.0`）。
- レベル 1 から 9 は HP MPE/iX 5.0 版 COBOL for UNIX の言語リファレンスの付録 D の表を、13 から 15 は Net Express 5.0 の表に 14 と 15 で追加された語を加えたもの（下記）を使います。それらの製品の表が見つからないためです。
- バージョンのレベルより上のレベルは、そこでの働きを述べたマニュアルがないので拒否します。

表の違い：

- レベル 11：Net Express 3.0 は `FORMAT`（MF7）を予約し、ほかは同じ表を持つ 3.1 と Server Express 2.0、2.2 SP1 は予約しません。
- レベル 12：
  - Net Express 4.0 はオブジェクト指向の語を `MF-OO` のときだけ予約し（下記）、SQL の型名、`END-XML`、`EXTERNAL-FORM`、`FUNCTION-POINTER`、`GET`、`IMPLEMENTS`、`NESTED`、`SIGNED`、画面の語（`AUTO`、`BELL` など）を予約せず、`FORMAT` を予約します。
  - Server Express 4.0 SP1 は Net Express 4.0 に `NESTED` を加えたもので、オブジェクト指向の語はレベル 11 です。
  - Server Express 4.0 SP2 と Net Express 5.0 は `FORMAT` 以外のこれらをすべて予約し、`INTRINSIC` で異なります。これを予約するのは Net Express 5.0 と 5.1 WrapPack 1 だけです。
  - Server Express 5.0 の表は Net Express 5.0 の表です（Wayback Machine の supportline の `sx50` の `lhares01.htm`）。amc のミラーの `SE50` と `SE51` の日本語の `lhares01.htm`（"V1.3.12 060827"）は Net Express 4.0 の表で、4.0 SP1 の `NESTED` がないため、更新されていないものとみなします。
  - サービスパックなしの Server Express 4.0 と 5.1 にはここでは表がありません：Wayback Machine には `sx40`、`sx40sp1`、`sx51`、`sx51ws02` の表がありません。
- レベル 16 から 18：2.1、2.2、2.2 Update 1 の表は同じです。2.2 Update 2 と 2.3 は主な表が同じで、その文脈依存語の表は `ATTRIBUTE` の代わりに `ELEMENT`、`NAME`、`NONNUMERIC` を持つので、`NAME` はもう予約されません。これらのレベルは `MF15` までで、`MF15` が `OBJECT-REFERENCE` を加えます。
- 2.3 Update 1 と 2：主な表（`ED23U1` と `VC23U2` の HRLHLHARES01U005、両者は同じ）は 3.0 の表から 3.0 がレベル 19 で予約する `ALLOCATE`、`FREE`、`JSON`、`END-JSON` を除いたもので、文脈依存語の表は 2.3 と同じです。そのため 18 までは 3.0 の表を使います。2.3 と違い、13 で `JOINING`、14 で `BIT`、`BOOLEAN`、`GROUP-USAGE`、17 で `DATE-AND-TIME`、18 で `ATTRIBUTE` を予約し、`TRANSACTION` は予約しません。
- 2.3 Update 1 と 2 は指令も 2.3 と違います（amc の `ED23`、`ED23U1`、`VC23U2` のページ。`ED23U2/html/` は 404 で、この版は IDE ごとのフォルダーです）：
  - `DBSPACE"MIXED"` は 2.3 Update 1 からです（HRCDRHCDIR2J）。`MF:VC-2.3` 以前では拒否します。
  - `$SET DBSPACE` と `NODBSPACE` は 2.3 まではどこにでも書けます（「$SET: 任意」）。2.3 Update 1 からは Initial です（「初期」、HRCDRHCDIR2J）。compatibility/options.md の「レポートのページと Initial の指令」を参照。
  - `CHECKREFMOD` は 2.3 では制約がなく、2.3 Update 1 から 5.0 まではマネージ COBOL 専用、6.0 からは JVM COBOL 専用です（GUID-874F9C72、HRCDRHCDIR0D）。どのレベルでも拒否し、理由はその製品のページによります。2.3 までは、チェックに失敗したときどうなるかをページが書いておらず、unspecified-behaviour.md の `UDI008` の点です。
  - `NATIONAL`、`COMMAND-LINE-LINKAGE`、`EBC-COL-SEQ` は 2.3 Update 2 からです（その指令一覧 HRCDRHCDIR0W）。
  - 2.3 Update 1 以降、`cobol.dir` の指令をコンパイラが拒否するとコンパイルが止まります。3.0 以降と同じです（HHBUCHCOMP09）。2.3 以前はそれを除いて続けます。
  - `DBCS` のページは Net Express 5.1 と REUZE Developer 6.0d（Windows）で `DBCS"3"`、Server Express（UNIX）で `NODBCS` です（rhcdir2i）。2.1 から 4.0 のページはすべてのプラットフォームで `NODBCS` とし、5.0 からは Windows で `DBCS"3"`、UNIX で `NODBCS` です（HRCDRHCDIR2I）。UNIX と、2.1 から 4.0 のすべてのプラットフォームで、これは `DIALECT"MF"` と食い違います。unspecified-behaviour.md の点 `UDI007` です。
  - レベル 12 より前：UNIX のレベル 11 では、既定の `DIALECT"ANS85"` にもあるので `NODBCS` です。Windows のレベル 11 と、すべてのプラットフォームのレベル 8 から 10 では、`MF` の既定値が `DBCS"3"` を設定するので `UDI007` です（cyadir、System Reference Volume 2、B2433-90046、Net Express 3.0 と 3.1 の mcdire）。レベル 7 までは拒否します。
- 2.1 から 2.3 Update 2 の既定値は、それぞれのページに従います（テストは `options.rs` と cobaltite-interp の `micro_focus_defaults.rs`）：
  - 2.3 までは `NOPRESERVECASE`、2.3 Update 1 からは `PRESERVECASE`（HRCDRHCDIRC9）。`DIALECT"ENTCOBOL"` ではどのバージョンでも `PRESERVECASE` です。`NOPRESERVECASE` を与えれば別です。
  - 2.3 Update 2 までは `NOFASTINIT`、3.0 からは `FASTINIT`（GUID-4ADDAE29）。レベル 16 より前は `NOFASTINIT` として扱います（レベル 12 までは cyadir に `FASTINIT` がなく、レベル 13 ～ 15 は 12 と 16 の両方にあるもの。evidence/micro-focus.md を参照）。
  - 2.3 Update 1 までは `SOURCE-ENCODING"OEM"`、2.3 Update 2 からは `"ANSI"`（GUID-8D8BB85B）。
  - 2.2 と 2.2 Update 1 では `ARITHMETIC` をどの `$SET` にも書けません（「$SET: 不可」、HRCDRHCDIR1A）。
- `DIALECT` が設定する内容は、2.1 から 5.0 まで各製品のページに従います。6.0 から 10.0 のページは 11.0 と同じです（HRCDRHCDIRB0 ～ HRCDRHCDIRBC、DOSVS は GUID-890698BF、テストは `options.rs` の `micro_focus_dialect_sets_by_product_hrcdrhcdirb0_bc` と cobaltite-interp の `micro_focus_dialects.rs`）：
  - `DIALECT"MF"` が `FASTINIT` を設定するのは 3.0 からです（HRCDRHCDIRB7）。そのため 2.1 ～ 2.3 Update 2 では、その前の `FASTINIT` や `NOFASTINIT` がそのまま残ります。2.1 ～ 2.2 Update 1 では既定値の `COMP5-BYTE-ORDER"NATIVE"` も設定しますが、何も変わりません（HRCDRHCDIRCD）。
  - `DIALECT"ANS85"` は 4.0 まで `COMS85` を設定します（HRCDRHCDIRB0）。どのバージョンでも受け付けます。レベル 13 からは、通信モジュールのあるプログラムを、これがあってもなくても拒否します（COBCH1895）。
  - `DIALECT"DOSVS"` は 2.1 と 2.2 では拒否します。DIALECT のページのリンク先 HRCDRHCDIRB4 がなく、GUID-890698BF もありません。
  - メインフレームの方言はさらに多くの項目で違います（`HOSTNUMMOVE"2"`、`COMS85`、`RECMODE"COB370"` など）。このうち VS COBOL II リリース 3 以降の方言（`MVS` を除く）は、各バージョンの一覧で実行できます（[動作](compatibility/option-effects.md#実行できるメインフレームの方言)）。`DISPLAY` が符号をどう表示するかを決める `DISPSIGN` は 4.0 からあり、`VSC23`、`VSC24`、`COBOL370` ～ `COBOL372` の一覧の `STICKY-LINKAGE` には 2.2 Update 1 まで値がありません。`BS2000` は、あわせて設定する指令 `BS2000` のために拒否されます（HRCDRHCDIR1K）。
  - COBOL/370 の方言は、2.1 ～ 2.3 の DIALECT のページの一覧では `COBOL370`（HRCDRHCDIR2P）、2.1 ～ 2.3 Update 2 の専用ページでは `COB370`、`COB371`、`COB372` です（HRCDRHCDIRB3）。そこではどちらの名前も受け付けます。ほかのレベルでは `COB370` を名前のために拒否します。
  - `RECMODE"COB370"` は 2.1 ～ 2.3、`COBOL370` は 2.3 Update 1 から受け付けます（HRCDRHCDIR5H）。`PERFORM-TYPE"COB370"` は 2.1 ～ 4.0、`COBOL370` は 3.0 から（HRCDRHCDIR53、3.0 の英語版）、`OS390` はレベル 12 から受け付けます。これらのリリースの `DIALECT"OS390"` がこの値を設定するためです（REUZE Developer 6.0d の rhcdirb9、HRCDRHCDIRB9。[根拠](../../evidence/micro-focus.md#mf-perform-type-section-ends)）。それ以外のレベルではそれぞれ拒否します。
  - `FP-ROUNDING"COB370"` はレベル 11（Server Express 2.0 の cyadir にある方言 `COBOL370` の一覧）から 4.0 まで、`COBOL370` は 5.0 から、`ISO2002` は 2.2 Update 2 から受け付けます（HRCDRHCDIR8R。`options.rs` のテスト `fp_rounding_by_release_hrcdrhcdir8r`）。`ENTCOBOL`、`MVS`、`OS390` は、下の `RECMODE` と `PERFORM-TYPE` と同じく、レベル 12 で加わりました。
  - `SSRANGE"3"` は、それが加わった 3.0 から受け付けます（12.0 の Cumulative Changes）。3.0 より前に `SSRANGE"2"` があるかどうかは点 `UDI073` です。2.3 Update 2 までのページには `"1"` しかありませんが（HRCDRHCDIR6Q）、3.0 の変更の一覧が新しいとしているのは `"3"` だけです。
  - `COMP-6"3"` は 2.2 Update 2 から受け付けます。その `ACU` の一覧が最初に挙げています（GUID-338E190E）。COMP-6 のページにあるのは 5.0 からです（HRCDRHCDIR21）。それより前にあるかどうかは点 `UDI074` です。どちらの点も既定では拒否し、`unguaranteed` は警告付きで値を受け付けます（[根拠](../evidence/micro-focus.md#mf-values-of-ssrange-and-comp-6)）。
  - `DEFAULTBYTE"255"` はすべてのレベルで拒否します。5.0 以降のページは 255 を使えないとし、それより前のページは範囲を示していません（HRCDRHCDIR2L）。
  - `PROTECT-LINKAGE` はすべてのレベルで拒否します。5.0 からの UNIX での理由は、そこではサポートされないことです（HRCDRHCDIR5A）。
  - `IDXFORMAT"16"` は 6.0 から注記の扱いで、そのときのファイルの形式をページは述べていません（HRCDRHCDIR3N）。これで索引ファイルを開くことはすべてのレベルで拒否します。
  - テスト：`options.rs` の `values_by_product_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hrcdrhcdir2l_hrcdrhcdir5a`、`mf_run_time_directives.rs` の `index_format_hrcdrhcdir3n`。
- レベル 16 より前では、`DIALECT"MF"` と `DIALECT"ANS85"` は各製品の本の一覧を設定します（`options.rs` のテスト `micro_focus_dialects_before_16_rhcdirb7_rhcdirb0` と cobaltite-interp の `micro_focus_dialects.rs` の `dialect_mf_and_ans85_before_level_16_rhcdirb7_rhcdirb0`。[根拠](../evidence/micro-focus.md#mf-dialect-before-16)）。メインフレームの方言はそこでは拒否されます。
  - レベル 13 ～ 15、レベル 12 だけの指定、Net Express 5.1：Server Express 5.1、5.1 WrapPack 2、Net Express 5.1 WrapPack 1、REUZE Developer 6.0d のオンラインヘルプで、2.1 の一覧（HRCDRHCDIRB7、B0）と一字一句同じです。`DIALECT"MF"` は既定値を設定し直し、`FASTINIT` は設定しません。`DIALECT"ANS85"` はこれらのどのレベルでも受け付けます。
  - Server Express 4.0、4.0 SP1、4.0 SP2、5.0、Net Express 4.0、5.0：Server Express 4.0、4.0 SP2、5.0 と Net Express 5.0 のオンラインヘルプで、同じ一覧に `NOAMODE` があり、`COMP5-BYTE-ORDER"NATIVE"` と `DPC-IN-SUBSCRIPT` がありません。どちらの方言も受け付けます。
  - レベル 11（Server Express 2.0、2.2）：cyadir の表です。`DIALECT"MF"` があってもなくても、プログラムの動作は同じです。表の `NOAPOST` は、同じ表にある `QUOTE` のことです。単独の `NOAPOST` は、`APOST` のページに `NO` の形がないため拒否します（テスト `quote_with_dialect_mf_of_level_11_cyadir`）。表の `MF"11"` は既定値（`MF"10"`）ではありませんが、何も変えません。これらの製品は、それがあってもなくてもレベル 11 の予約語で読むからです（[根拠](../evidence/micro-focus.md#mf-dialect-before-16)）。`DIALECT"ANS85"` は `CURRENT-DATE"MMDDYYYY"` を設定するため拒否します。指令の本がここにない Net Express 3.0 と 3.1 は拒否します。
  - レベル 10 までは `DIALECT` がありません（Object COBOL 4.1 の cyadir）。どの `DIALECT` も拒否します。
  - Server Express 4.0 SP2、5.0、5.1 の cyadir は 2.2 SP1 の表（`MF"11"` と `SEG` を含む）を繰り返していますが、そこの `MF` のページはまだレベル 11 で終わっており、同じ製品のオンラインヘルプはレベル 12 です。これには従いません。
- `RECMODE"COB370"` と `PERFORM-TYPE"COB370"`、およびメインフレームの方言のほかの値（`ENTCOBOL`、`VSC2`。`MVS`、`OS390`、`VSC21`、`VSC22`、`VSC24`）はレベル 12 で加わりました（Server Express 4.0 ～ 5.1 と REUZE Developer 6.0d の rhcdir5h、rhcdir53）。レベル 12 ～ 15 では受け付け、レベル 11 までは拒否します（`micro_focus_dialects.rs` のテスト `recmode_cob370_up_to_2_3_hrcdrhcdir5h` と `perform_type_cob370_up_to_4_0_hrcdrhcdir53`）。
  - レベル 11 までの cyadir（Object COBOL 4.1、Server Express 2.0、2.0.11 SP1、2.2 SP1）の RECMODE のページは、パラメータに `F`、`V`、`OSVS` を挙げ、Comments で `VSC23` を rhcdir5h と同じ規則で説明しています。`RECMODE"VSC23"` はそこで受け付けます。
  - その PERFORM-TYPE のページが説明するのは `MF`、`OSVS`、`RM` だけです。同じ本の DIALECT の表は `PERFORM-TYPE"VSC2"` と `"COB370"` を設定しますが、それを説明するページはないので、単独で指定すると拒否します。
  - `OSVS` での節の終わりは、レベル 11 までと Net Express 4.0、Server Express 4.0 SP1 ではその最後の段落の終わりと同じ場所で、Server Express 4.0 SP2 からは別の場所です（[根拠](../evidence/micro-focus.md#mf-perform-type-section-ends)。テスト `perform_type_ends_of_sections_hrcdrhcdir53`）。
- `COMP5-BYTE-ORDER` は 2.1 ～ 2.2 Update 2 だけの指令です（HRCDRHCDIRCD。`micro_focus_dialects.rs` のテスト `comp5_byte_order_of_2_1_to_2_2_update_2_hrcdrhcdircd`）。
  - 既定値の `NATIVE` は受け付け、何も変えません。
  - `PORTABLE`（マシンにかかわらず COMP-5 をビッグエンディアンにする）は拒否します。ここでは COMP-5 項目をマシンのバイト順で持つためです。
  - 2.3 から、およびレベル 18 単独（2.3 Update 2 を表す）では、この指令を拒否します。そのページがなくなっているためです（`tools/mf-manuals/ja-editions-directives.tsv`）。ほかのレベルにもありません。
- 2.3 より後に加わった値と書き方は、それより前の製品と低いレベルでは拒否します。ソースの外から与えたときも同じです（テストは `options.rs` と cobaltite-interp の `micro_focus_values.rs`）：
  - 2.3 Update 1 から：`NO-SOURCETABSTOP`（HRCDRHCDIRCE）、`SIGN` の方言とモードの値（HRCDRHCDIR61。2.3 には `ASCII` と `EBCDIC` だけ）、`RECMODE"RMCOBOL"`（HRCDRHCDIR5H）、`DIALECT"ACU"`（HRCDRHCDIR2P）、`NOPRINT-EXT`（HRCDRHCDIR58）。
  - 2.3 Update 2 から：`COMP"opt"`（HRCDRHCDIR1Z）。
  - 4.0 から：`CHECKDIV"ACOS"` と `"ISO2002"`（HRCDRHCDIR1U）。
  - 11.0 から：`SIGN`、`DIALECT`、`ARITHMETIC`、`PERFORM-TYPE`、`FLAG` のパラメータ `ROCKET`（`MF` の新しい名前。「What was new in 11.0」、12.0 の Cumulative Changes の 28 ページ）。
- レベル 19 から 22：
  - 3.0、4.0、5.0 の表は同じですが、Enterprise Developer 3.0 の表には `JSON`、`END-JSON`、`ALLOCATE`、`FREE` がありません。そのページにはこれらの文（`JSON GENERATE`、`ALLOCATE`）があるので、不完全とみなします。
  - 6.0 と 7.0 の表は同じで、8.0 は `POINTER-32` を加えます。
  - 9.0 は `FIXED` を文脈依存語の中にだけ持ちます。8.0 はそれをレベル 3 から予約し、10.0 から 12.0 も文脈依存語としてだけ持ちます。
- レベル 23 と 24：10.0 と 11.0 は英語の表（docs.rocketsoftware.com）を使います。amc の日本語の表は 8.0 のファイルだからです（compatibility-notes.md の注 5）。
  - 10.0 は `VALIDATING`（16）、`CONSTANT`、`LOC`、`UTF-8`（21）、`BOOL`、`BYTE-LENGTH`（22）、`CODEPAGE`（23）を加えます。
  - 11.0 は `CONDITION-VALUE` と `IGNORING`（24）を加えます。
  - 12.0 の表は 11.0 と同じです。
- 3.0 からの表は、その製品が予約していなかったレベルに語をさかのぼらせています：3.0 は `JOINING`、`DISJOINING`、`PREFIXING`、`SUFFIXING` にレベル 13、`BIT`、`BOOLEAN`、`GROUP-USAGE` に 14、XML の語に 16、`DATE-AND-TIME` と `DAY-AND-TIME` に 17、`ATTRIBUTE` に 18 を与えています。そのため 11.0 では `MF"13"` が `JOINING` を予約し、`MF:VC-2.3` は決して予約しません。

<a id="japanese-manuals-of-micro-focus"></a>

#### Micro Focus の日本語マニュアル

Visual COBOL と Enterprise Developer 2.1 から 11.0 の日本語マニュアルは、一つの索引から取っています：`https://www.amc.rocketsoftware.co.jp/support/manuals.asp`。2.3 Update 1 と 2 があるのはここだけです。探した記録と各版の範囲は [evidence](../evidence/micro-focus.md#mf-amc-ja-editions) にあります。

- ページ ID はどの版でも同じなので、11.0 のページを 2.3 やその Update でも同じ名前で引けます。
- 形は三つです。2.1 から 2.3 Update 1 はマニュアルごとに `html/` フォルダー一つ（2.3 と 2.3 Update 1 には Visual Studio 版の `html2/` もある）、2.3 Update 2 からは IDE ごとのフォルダー（`Eclipse/`、`VS2012/` …、`VS2022/`）です。
- Cobaltite は Eclipse 版を引用します。Visual Studio 版も同じページを載せ、文が違うところは多くが Eclipse の JVM を .NET（ILGEN）とする部分です。これらのページは 1 ページずつは読んでいません。
- 2.1 から 11.0 の間に 351 の指令ページのうち 346 が変わり、多くは 2.3 Update 1（訳し直し）、5.0、6.0 です。読んだのは 2.3 とその Update のページだけで、その規則は上記のとおりです。
- NCHAR 項目への `MOVE` が使う 2 バイト文字の表も、X"2020" の展開以外の `NCHAR"1"` の規則も、どの版にもありません（[national-dbcs.md](compatibility/national-dbcs.md)）。

#### 文脈依存語

表が文脈依存とする語はほかの場所では名前なので、2.1 から 5.0 の表が予約語の中にも挙げていても、ファイルには入れていません。

- 6.0 からは二つの表がいくつかの語で異なる意味で重なっており（`BINARY`、`NO-ECHO`）、最初の表だけを数えます。
- 6.0 は `PARSE`、`ENCODING` などと、Server Express 4.0 SP2、Net Express 5.0、5.1、2.1 から 5.0 がすべての方言にレベル 1 から予約していた SQL の型名（`BLOB`、`CHAR`、`SQL` など）を文脈依存語に移しました。
- その表はまだ `CHAR-VARYING` を、それを予約しない 1974 年と 1985 年の規格も含むすべての方言に与えていますが、これはほかと同じく SQL の型であり（11.0 の GUID-4F4D6B22：`SQL [TYPE] [IS] CHAR-VARYING(n)`、OpenESQL のみ）、6.0 から 11.0 の文脈依存語の表が漏らしている唯一のものです。そのため誤りとみなし、6.0 からは `CHAR-VARYING` は名前です。
- 2.1 の表は `NCHAR` を "N CHAR" と書いており、`NCHAR` の位置に並んでいます。

#### オブジェクト指向

Net Express 4.0 までは、オブジェクト指向の語は指令 `MF-OO`（`MFOO`。"MF-OO sets MF immediately"、既定は NOMF-OO、Object COBOL 4.1 の cyadir）のときだけ予約され、ファイルでは `OO` と印を付けています：

- Object COBOL 4.1 の表に 16
- Net Express 3.0、3.1、Server Express 2.0、2.2 SP1 の表に 17
- 4.0 の表に 14

Server Express 4.0 SP1 からはレベルを持ちます：11 で、4.0 SP2 からは `OOSTACKPTR`、`SELF`、`SELFCLASS`、`SUPER` が 10 です。

<a id="cobol-32-and-32j"></a>

#### COBOL 3.2 と 3.2J

Micro Focus COBOL 3.2 は 1994 年の UNIX 用コンパイラで、レベル 10 です。「3.2J」は、「V3.1J for UNIX」のように、マイクロフォーカス日本が日本語版に付けた名前の付け方に従っています。日本語版のマニュアルは見つかりませんでした。Cobaltite ではバージョン `MF:COBOL-3.2` です（[後述](#mf-3-2-version)）。`MF:LEVEL-10` はそのレベルで最新の製品である Object COBOL 4.1（`MF:OC-4.1`）のままです。

- Solaris 2.3（SunOS 5.3）SPARC 版 Micro Focus COBOL V3.2.20 のリリースノート（`main.1`、typewritten.org）は 3.2 の印刷マニュアルを挙げています。その中に Language Reference（Issue 14、1994 年 4 月）、Language Reference - Additional Topics（Issue 2、1994 年 4 月）、COBOL System Reference（Issue 2、1994 年 4 月）があります。
- HP が MPE/iX 5.0 用に再版した言語リファレンスには「Issue 14 April 1994」とあります（`language-reference-2.htm`）。したがってこれは 3.2 の言語リファレンスであり、その付録 D は 3.2 の予約語表（`MPE5.0`）です。
- レベル 10 までで、`MPE5.0` と Object COBOL 4.1 の表には違いがあります。Object COBOL 4.1 には `MODIFIED`（7）と、`COMP-6`、`COMPUTATIONAL-6`、`TYPEDEF`（10）があります。`MPE5.0` は `INVOKED` を早期リリース（early release）の語としています。3.2 のノート（`changes.1`、「Compatibility issues in release V3.2」）は、新しい既定値 `MF(10)` で `TYPEDEF`、`REPEATED`、`OMITTED` を加えています。オブジェクト指向の語は `MFOO` のときだけ予約されます。
- 3.2 で変わったその他の既定値（`changes.1`）：実行時チューナブル `lock_mode` が 0 から 2 になり、`COBNOFED` はサポートされなくなりました。
- 日本語拡張は Additional Topics の第 6 章「Micro Focus Extensions for Double-Byte Character Support」です（`additional-topics-38.htm` から `-49.htm`）。指令 NCHAR または JAPANESE で有効になります。これは「incorporates every implementation of Japanese language support from earlier Micro Focus products」とされています。その規則は、Cobaltite が `NCHAR"2"` 用に実装している後の版のページ（HRLHLHEDBC01 とそれに続くページ）と一致しますが、例外が二つあります：
  - クラス条件 `JAPANESE`（「true if all characters ... are valid single-byte Katakana or double-byte characters, or if the data item contains all spaces」、`additional-topics-49.htm`、Net Express 5.0 の `lhedbc0u.htm`）。文法はこれをレベル 19 からしか受け付けません。
  - `INITIALIZE ... REPLACING NCHAR` または `JAPANESE`（`additional-topics-49.htm`、HRLHLHEDBC0W）。文法にありません。
- コードセットはプラットフォームではなくインストールで決まります。`$COBDIR/cobver` の製品タイプ識別子は「Kanji-EUC」か「Kanji-SHIFTJIS」です（`main.1`、「Configuration」）。EUC では DBCS 空白は X"A1A1"、Shift JIS では X"8140" です（`additional-topics-46.htm`）。実行時はそれに合わせて `--encoding EUC-JP` か `Shift_JIS` を指定します。
- バイト順：COMP-X は「with the most significant byte first」で格納され、COMP-5 と POINTER は「in native byte format」です（User Guide、「Interfacing - The Environment」、`user-guide-23.htm`）。SPARC は最上位バイトを先に格納します。したがって Solaris のプログラムにはルールファイルで `byte-order = "big-endian"` と `platform = "unix"` が必要です。`MF-run.toml` は Intel 上の Windows を前提にしています。
- `NCHAR"1"`、すなわち「compatibility with previous versions of Nihongo Micro Focus products」（Object COBOL 4.1 の `cyadir`、HRCDRHCDIR4J）は引き続き拒否されます。文書にある唯一の違いは、X"2020" が DBCS 空白一つに展開されることです。3.1 のノートには「For compatibility with previous products use NCHAR(1) NODBSPACE」とあります（`changes.1`）。
- 見つからなかったもの：3.2 の COBOL System Reference（指令とその既定値を含む）と、3.2J のマニュアル全般。Compatibility Guide の指令表は、言語レベル 1.3 から 1.5 の `DBCS` を「Feature absent; no directive」としつつ「Y for the Japanese market」（指令なしで有効）とし、2.0 からは既定でオフの指令としています（`compatibility-guide-90.htm`、`-91.htm`）。そのため日本語版は既定値が異なっていた可能性があります。プログラムをコンパイルしたときの指令は、その `cobol.dir` と `$SET` 行から取る必要があります。検索の記録は [evidence.md](../evidence/micro-focus.md#mf-cobol-32j) にあります。

<a id="mf-3-2-version"></a>

`MF:COBOL-3.2` はレベル 10 で、付録 D の表を 3.2 のリリースノートで訂正したものを使います（`words/mf/3.2.txt`）。そのため `TYPEDEF` は予約しますが、`MF:OC-4.1` が予約する `MODIFIED` と `COMP-6` は予約しません。

- レベル 10：MF(10) は「9 plus additional features in Micro Focus COBOL Version 3.2」です（付録 D、`language-reference-81.htm`）。また「The default setting of the MF directive is now MF(10)」とあります（`changes.1`、「Compatibility issues in release V3.2」）。
- 付録 D には、HP の再版では見出しのない 11 番目の欄があり、アーリーリリース（early release）の語に `ER` を付けています：`AS`、`COMP-6`、`COMPUTATIONAL-6`、`TYPEDEF` とオブジェクト指向の語です。MF の欄では `INVOKED` が `MFER`、`SELFCLASS` が `MFOO` です（`language-reference-81.htm` から `-83.htm`）。
- `TYPEDEF` はレベル 10 から予約されます：`changes.1` はこれを `REPEATED`、`OMITTED` とともに MF(10) の新しい語に挙げています。`REPEATED` は付録 D でも MF10 で、`OMITTED` はもともと 1974 年と 1985 年の規格の語です。
- `MFOO` では、`changes.1` が挙げる 14 語を予約します：`SELF`、`SELFCLASS`、`OOSTACKPTR`、`SUPER`、`FACTORY`、`METHOD`、`OBJECT`、`INHERITING`、`OBJECT-STORAGE`、`PRIVATE`、`PUBLIC`、`INVOKE`、`END-INVOKE`、`INVOKED`。Object COBOL 4.1 が MF-OO で予約する `AS` と `CLASS-OBJECT` はこれに含まれません。
- 予約しないもの：`MODIFIED`（付録 D になく、Object COBOL 4.1 では MF7）、`COMP-6` と `COMPUTATIONAL-6`（`ER`）。`changes.1` の 3.0 のノートによると、COMP-6 には指令 `COMP-6` と `ADDRSV(COMP-6)` が必要です。ここでも `ADDRSV"COMP-6"` で予約されます。それがないと、`MF:COBOL-3.2` では厳密モードが `USAGE COMP-6` を報告します。その構文は語が予約されているときだけあるからです。`words/mf/3.2.txt` で `ER` の付いた語はすべて同じです。
- 実行時チューナ `lock_mode` の新しい既定値 2 は、ここでは何も変えません：Cobaltite はどの `lock_mode` も受け付け、それは他のプロセスのためにファイルにどうロックを置くかだけを決めます（HRRTRHRTCF0C）。
- テスト：`crates/cobaltite-parser/tests/dialects.rs` の `micro_focus_3_2_changes_1_and_mpe_appendix_d`。

#### レベル 1 から 9 と 13 から 15

レベル 1 から 9：HP が MPE/iX 5.0 用に再版した Micro Focus COBOL for UNIX の言語リファレンスの付録 D（81 から 83 ページ）は、各語の MF(1) から MF(10)（COBOL 3.2）のレベルを示します。ファイルでは `MPE5.0` です。これらのレベルでは Object COBOL 4.1 の表と同じですが、

- `MODIFIED` がなく、
- `RIGHT-JUSTIFY` は数字なしの `MF`（ここでは `LEFT-JUSTIFY` と同じく 3）、
- MFOO では `SELFCLASS` だけです。

レベル 13 から 15：2.0 と 10.0 のガイド「Upgrading to Visual COBOL」（5、6 ページ）は、次のレベルで追加された語を挙げています：

- 14（Net Express と Server Express 6.0：`BIT`、`BOOLEAN`、`GROUP-USAGE`）
- 15（6.0 WrapPack 2 と 5.1 WrapPack 5：`DATA-POINTER`、`OBJECT-REFERENCE`）
- 16（Visual COBOL R4：`ATTRIBUTES`、`ENCODING`、`NAMESPACE`、`NAMESPACE-PREFIX`、`VALIDATING`、`XML-DECLARATION`、`XML-SCHEMA`）

13 から 15 は Net Express 5.0 の表に最初の五つを加えたもの（ファイルでは `NX6.0WP2`）を使います。2.1 から 2.3 の表には MF15 より上の欄がなく、後の七つのうち五つを印なしで載せているので、ここではこの七つを 16 とします。

REUZE Developer 6.0d の表（microfocus.com の `lhares01.htm`）はレベルが 14「Net Express 6.0 and Server Express 6.0」までで、`BINARY` の 2 行目を除いて Net Express 5.0 の表と同じであり、13 や 14 の語はありません。3.0 からの表はガイドと同じく `BIT`、`BOOLEAN`、`GROUP-USAGE` を 14 としています。

ほかに Net Express 5.1 WrapPack 2 から 6.0 SP1、Server Express 5.1 の WrapPack と 6.0、Studio Enterprise Edition 6.0、Visual COBOL R1 から R4、Enterprise Developer 2.0 の表は見つかりませんでした：

- Wayback Machine：`supportline.microfocus.com/documentation/books/` の `nx51ws02` から `nx51ws06`、`nx60`、`nx60sp1`、`nx60sp2`、`sx51ws02`、`sx51ws05`、`sx60`、`sx60sp1`、`se60`、`see60`、`studio60`、`vcr1` から `vcr3`、`vc20` から `vc22`、`ed20`、`ed21`、`mx31` から `mx40` の `lhares01.htm` と `HRLHLHARES01.html`
- Studio Enterprise Edition 6.0 のほかのページがある infocenter `com.microfocus.eclipse.infocenter.studee60ux`
- amc：`ED21`、`ED22`、`ED22U1`、`ED22U2`、`ED23` だけで、`ED24`、`VC20` から `VC22`、`VCR3`、`NX60`、`SX60` はありません。索引 `manuals.asp` で増えるのは 2.3 の Update（`ED23U1`、`ED23U2`、`VC23U2`）だけで、どれもレベル 18 です。

テスト：`crates/cobaltite-parser/tests/dialects.rs` の `micro_focus_versions_of_reserved_words`、`micro_focus_levels_within_a_version`、`micro_focus_object_orientation_directive`、`micro_focus_3_2_changes_1_and_mpe_appendix_d`、`levels_of_micro_focus`。

#### 方言が予約しない語

方言が予約しないものの、ほかの方言がある構文の始まりとする語は、ソースがそれを名前として定義している場合には名前であり、その構文は探しません：

- データ、ファイル、指標の名前
- および 2026-12 からは手続き部の段落とセクションの名前、つまり二つの終止符の間か `SECTION` の前の語

Micro Focus ではそれは `ERASE`、`EXAMINE`、`NOTE`、`SERVICE`、`TRANSFORM`、`INITIALISE` です（どれも `words/mf` になく、`EXAMINE`、`NOTE`、`SERVICE`、`TRANSFORM` は `OSVS`、`DOSVS`、`VSC2` のときだけ予約語）。

`DEFAULT` はレベル 11 から予約語で、`INITIALIZE ... TO DEFAULT` はレベル 12 からです：Net Express 4.0 の `INITIALIZE` にはこの指定があり、Net Express 3.0 と 3.1（レベル 11）、Object COBOL 4.1、Server Express 2.0 のものにはありません（`lrpdf9.htm`）。したがってレベル 11 より前では、`INITIALIZE DEFAULT OF G` は項目 `DEFAULT` のことです。

Pro\*COBOL はここで語を加えません。そのためそのキーワードを拒否しません：

- その Programmer's Guide（10.1 から 26。8.1.5 から 9.2 では付録 C）の付録 B はキーワードを挙げ、その中に `DEFAULT` と `ERASE` があり、変数にはできないと述べていますが、
- 同じガイドはその一覧の `HOUR` と `MINUTE` をホスト変数として使っており（第 4 章のホスト構造体）、
- Precompilers のガイド 1.8（付録 B）は Oracle のキーワードを再定義できる語としています。

#### 予約語がわからない方言の INITIALIZE

ここで予約語がわからない方言（ACUCOBOL-GT、Hitachi）にはこのような名前がありません。そのため代わりにそれらの `INITIALIZE` を調べました（2026-12）：

- ACUCOBOL-GT 8.1.3（Reference Manual、INITIALIZE Statement、6-232）には `WITH FILLER` と `REPLACING` がありますが、`ALL TO VALUE` も `TO DEFAULT` もありません。extend 9.0 から 10.2 のリリースノートはこれに何も加えていません。したがって両方の指定は `ACU` にとって他方言の構文であり、厳密モードではそこでの `INITIALIZE DEFAULT OF G` に警告が出ます。それでも指定として読みます：文法はまだ ACUCOBOL-GT の予約語（付録 B。`reference/` に 8.1.3、9.2.5、10.0、10.0.1、10.2 のものがあります）に従っていないので、`DEFAULT` は名前になれません。
- NonStop COBOL（TNS/E と TNS/X のマニュアル 862332-003、2018、INITIALIZE）には `REPLACING` しかないので、`WITH FILLER`、`ALL TO VALUE`、`TO DEFAULT` は `TANDEM` にとって他方言の構文です。`DEFAULT` は `TANDEM.txt` になく、ソースが名前として定義している場合には名前です。
- Hitachi については COBOL2002 の言語 拡張仕様編（3021-3-605-40/50/60 と 3020-3-D45-Q0）しかなく、`INITIALIZE` の構文は手元にない標準仕様編にあります。COBOL2002 はここで ISO 2002 に従っており、ISO 2002 には三つの指定がすべてあるので、残します。

#### 呼び名

予約語は呼び名になりません。装置名の後でも同じで、たとえば `SYSOUT IS PRINTER` の `PRINTER` は報告されます。

- 呼び名は利用者定義語であり（Visual COBOL と Enterprise Developer 3.0 から 11.0 の HRLHLHPDF205、Server Express 5.0 の lhpdf205、Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 の lrpdf2）、予約語は利用者定義語、システム名、関数名のいずれとも重なりません（HRLHLHCLANU005、lrclan）。
- 呼び名を使える場所に機能名を使えるからといって、それで呼び名を定義できるわけではありません。
- `PRINTER`、`CONSOLE`、`SYSOUT` は Object COBOL 4.1 以降の予約語表にあり（lrares。HRLHLHARES01U005 ではそれぞれ MF3、MF1、`OSVS`）、予約語である場合は呼び名になりません。`CONSOLE IS CRT` は独立した句です。
- その語が予約語でないとき（`MF"2"` の `PRINTER` など）は、そこでは名前であり、予約語でなくなったキーワードとしては報告しません。

ほかの方言も同じ規則で、同じく報告します：

- Enterprise COBOL 6.4 と ILE COBOL 7.3（「COBOL words」、`SPECIAL-NAMES`）、NetCOBOL 11.1（1.2.2.3）、ACUCOBOL-GT 8.1.3、RM/COBOL 12、HPE COBOL for NonStop、1985 年の規格がどちらも述べています。
- cobc 3.2 は `SYSOUT IS COMMAND-LINE` を、`-std=mf` か `realia` の予約語では `SYSOUT IS PRINTER` も拒否し、予約語でない語は受け付けます。

そのため ILE COBOL の `CONSOLE` は報告します。IBM、Fujitsu、HP NonStop COBOL はこれらの名前を予約語にしていません。

#### さらに作業する前に

マニュアルのある場所（2026-12）：

- Micro Focus：`https://www.amc.rocketsoftware.co.jp/manuals/<product>/Eclipse/`。`HRLHLHARES01U005.html`（予約語）、`HRLHLHARES04.html`（文脈依存語）、`HRCDRHCDIR4E.html`（レベル）があります。製品は `VC40`、`VC60`、`VC80`、`VC100`、`VC110`、`ED30` などです。すべてのバージョンの変更は docs-be.rocketsoftware.com の "Cumulative Changes from Server Express to Visual COBOL" にあります。これらはプログラムで読めます。
- Fujitsu：`https://resources.global.fujitsu/software/manual/<number>/<edition>/`。たとえば `b1wd-3477/04enz000/b1wd-3477-04enz0.pdf`。これらもプログラムで読めます。

さらに作業する前に知っておくとよいこと：

- IBM の PDF の語の表は、`pdftotext -table` で抽出しないと列が崩れます。
- Micro Focus の表は、SQL の型の名前（`CHAR`、`BLOB`、...）をすべての方言に与えています。それらは NIST のプログラムで名前として使われているので、除きました。
- Visual COBOL 8.0 の表では：
  - `XML` はどちらの規格の語でもないのに、74、OS、DVS も含めてすべての列を持っています。`MF-ANS74.txt` と `MF-ANS85.txt` からは除いています。そうしないと、`words/mf` では 12 から持つのに、すべてのレベルで予約されてしまうからです。
  - DVS は、74 が持つ `OUTPUT`、`LENGTH`、`TABLE`、`LINAGE-COUNTER` と通信の語を持ちません。74 は指令を必要としない（表には "none" とあります）ので、これらは `DOSVS` でも予約されたままです。
  - `EVALUATE` は `[EVALUATE]` と書かれており、そのために一度 `MF-VSC2.txt` から抜け落ちたことがあります。
- microfocus.com と docs.rocketsoftware.com（Visual COBOL のマニュアル）はプログラムに読まれることを望まず、software.fujitsu.com はロボットを検査します。いずれもブラウザなら読めます。
- Fujitsu の語の一覧のシステムの列は、`pdftotext -table` でないと正しい位置に来ません。CODASYL と ANSI の列の印は NetCOBOL の語ではありません。
- GnuCOBOL の NEWS は 3.2 で予約語が変わったと述べていますが、一つも挙げていません。gnucobol.sourceforge.io/guides に 2.2 の Programmer's Guide があり、その一覧と比較できるでしょう。
- GnuCOBOL は GPL の下にあります：そこからは事実を取り、テキストやコードは取らないでください。

## 比較したもの

ほかの方言のバージョンを追加する前に、GnuCOBOL 3.2 のテストスイートのプログラムで比較しました。数はプログラムの数です。

| 規格 | 両方が受け付ける | 両方が拒否する | Cobaltite だけが受け付ける | GnuCOBOL だけが受け付ける |
| --- | --- | --- | --- | --- |
| 1985 | 364 | 1004 | 191 | 30 |
| 2002 | 811 | 485 | 243 | 48 |
| 2014 | 862 | 476 | 195 | 54 |

厳格モードでの COBOL 85 用 NIST スイートの 510 ファイル：`ISO:1985` ではプレースホルダ（`XXXXX`）だけが報告され、`IBM:4.2` では通信機能も報告され、`FUJITSU:10.2` と `MF:LEVEL-12` では何も報告されません。

510 ファイルのうち 18 は完全には構文解析されませんが、構文が足りないためのものはありません：

- 459 のプログラムのうち 5 つ（`IX302M`、`RL302M`、`SQ302M`、`NC174A`、`NC254A`）は、句やリテラルの代わりに `XXXXX053` のようなプレースホルダを持ち、コンパイラごとに埋める必要があります。
- 51 の登録集のうち 13 は、それ単独では COBOL ではありません：データ記述、ファイル記述、`IF` の途中で始まるか終わるもの（`K101A`、`K1FDA`、`K1P01`、`K1PRC`、`K1W01`、`K1W02`、`K1W03`、`K3SML`、`K5SDA`、`K5SDB`、`KP009`）、または `REPLACING` が取り除く無意味なものを持つもの（`KP004`、`KP010`）です。それらをコピーするプログラムの中では（`--preprocess -I`）、そのテキストはすべて構文解析されます。

IBM、Micro Focus、Fujitsu のどのバージョンも、そのコンパイラ自体とは比較していません。これは [行いません](compatibility/README.md#比較していないコンパイラ)。ベンダーがそれを許可していないからです。
