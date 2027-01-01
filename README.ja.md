# Cobaltite

[English](README.md) · [简体中文](README.zh.md) · 日本語

この文書は英語版 [`README.md`](README.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `78f4056` です。

COBOL プログラムを読み、分析し、実行し、変換します。コマンドラインとデスクトップアプリケーションで使えます。パーサーは [Koopa](https://sourceforge.net/projects/koopa/) の Rust への移植として始まり、それ以外はその上に作られています。

これは*アイランド*パーサーです。文法が知っているもの（「陸」）を構文解析し、知らないもの（「水」）は読み飛ばします。登録集やコンパイラがなくても単独のソースファイルを読むことができ、埋め込み SQL、CICS、DLI にも対応します。

## 文書

すべての文書は [docs/ja/README.md](docs/ja/README.md) に章ごとに挙げてあります：Cobaltite の使い方、AI エージェントとインデクサ向けの出力、実行、翻訳、方言、根拠。英語版の目次は [docs/README.md](docs/README.md) です。

## 機能

### 構文解析

- 固定形式、自由形式、可変形式、TANDEM（HP NonStop）形式から、構文木、XML、XPath 1.0 の問い合わせを作ります。
- IBM Enterprise COBOL、ILE、Micro Focus（マネージドコードを含む）、GnuCOBOL、ACUCOBOL-GT、RM/COBOL、Fujitsu NetCOBOL、Hitachi COBOL2002、HP NonStop、ISO COBOL に一つの文法で対応します。
- 指定があれば `COPY`（`REPLACING` を含む）、`REPLACE`、`EXEC SQL INCLUDE` を展開し、条件付きコンパイルに従います。
- 文法が知らないために読み飛ばしたテキストを示します。
- 厳格モード：選択した方言にない構文について警告します。[方言](#方言)を参照してください。
- UTF-8、GBK、Shift_JIS その他の文字コードのソースを扱えます。

### 分析

- レコードレイアウト：すべてのデータ項目のオフセットと長さを、IBM Enterprise COBOL（既定）、Micro Focus、Fujitsu NetCOBOL、Hitachi COBOL2002、GnuCOBOL、RM/COBOL のいずれかの記憶域の規則で求めます。
- 名前：データ名、ファイル名、節名、段落名がそれぞれ何を指すか、およびどれが未定義またはあいまいか。
- 制御の流れ：`PERFORM`、`GO TO`、次への落ち込み（fall through）、および決して実行されないコード。
- データの使用：項目が設定される場所と使用される場所、決して使われない値、値を持たないまま使われる項目。
- 型：行われる操作に対して型や長さが誤っている項目と定数を、各コンパイラが受け付けるものに従って示します。
- プログラム間の呼び出し：`CALL` の引数がプログラムの `USING` に合うか、`EXEC CICS LINK` と `XCTL` の `COMMAREA` がその `DFHCOMMAREA` に合うか、およびプログラムがそれらで何をするか。
- プログラムを実行します（`cobaltite run`）。IBM、Micro Focus、Hitachi COBOL2002、GnuCOBOL、または COBOL 85 規格（`--dialect ISO:1985`）の規則と、RM/COBOL（`--dialect RM`）の既知の規則に従い、EBCDIC ではなく ASCII の文字を使います。対象は算術、`STRING`、`UNSTRING`、`INSPECT`、`ACCEPT`、一般的な組込み関数、可変長の表、順ファイル、索引ファイル、相対ファイル、`SORT`、報告書、与えられたソース間の `CALL`、IBM と Micro Focus では COBOL で書かれたクラスとメソッド、そして Micro Focus では[ユーザー関数](docs/ja/using/functions.md)（`FUNCTION-ID`）です。[足りないもの](#開発中)は報告され、その場合は何も実行されません。ただし、足りない[コンパイラのライブラリのルーチン](docs/ja/using/library-routines.md)の `CALL` は警告で知らせ、実行がそこに達したときに終わります。入力は [ファイルで記述](docs/ja/using/input/README.md)できます：`ACCEPT`、ファイル、パラメータ、日付、存在しないプログラムが返すもの、`EXEC SQL` が返すもの。
- COBOL 85 の[通信モジュール](docs/ja/execution/communication.md)を実行します（IBM 以外）：`RECEIVE`、`SEND` とキュー。同時に動くプログラムの間でも使えます（`cobaltite mcs`）。
- そのような入力で[プログラムを実行](docs/ja/using/input/README.md#動的-sql-を見つける)することで動的 SQL を見つけ（`cobaltite sql`）、プログラム自身が示すものと区別します。
- プログラムを、読んで保守することを目的とした Java に変換します（`cobaltite java`）。段落はメソッドに、集団項目はクラスになり、注記は残ります。対象は計算、条件、ループ、段落、ファイル、`SORT`、報告書、`CALL`、`EXEC SQL` で、IBM、Micro Focus、Hitachi COBOL2002、GnuCOBOL、または COBOL 85 規格の規則に従います。[サポート範囲](docs/ja/dialects/compatibility/README.md#java-への変換)を参照してください。プログラムが桁を失いうる箇所は注意書きで示されます。
- LLVM でプログラムをネイティブプログラムにコンパイルします（`cobaltite compile`）。これは `cobaltite run` と同じ動作をします。計算、条件、ループ、段落、`CALL`、ファイル、`SORT`、報告書と、入力の記述を使う `EXEC SQL` と `EXEC CICS` に対応し、サポートしていないものは拒否（エラーに）します。[サポート範囲](docs/ja/dialects/compatibility/README.md#プログラムのコンパイル)と[仕組み](docs/ja/translation/native.md)を参照してください。
- Micro Focus Unit Testing Framework の単体テストをインタープリターで実行します（`cobaltite test`）。入口点としてのテスト ケース、セットアップとティアダウン、アサーション、`mfurun` のテキスト レポートと JUnit レポートです。[機能の説明](docs/ja/execution/mfunit.md)を参照してください。
- プロジェクトの呼び出し、外部プログラム、見つからない登録集、登録集の使用元を CSV に書き出し（`cobaltite export`）、呼び出し元、呼び出し先、二つのプログラムの間の経路、テーブルを使うプログラム、登録集をコピーするプログラムを見つけます（`cobaltite find`）。デスクトップアプリケーションの索引を使います。[列の説明](docs/ja/dialects/compatibility/README.md#プロジェクトの書き出しとその中での検索)を参照してください。
- 正しい COBOL でも疑わしい箇所を報告し（`cobaltite lint`、[規則](docs/ja/using/lint.md)）、内容を変えずにソースの体裁を整えます（`cobaltite format`、[formatter](docs/ja/using/formatter.md)）。
- ツールと AI エージェント向けに、`check`、`lint`、`run`、`test`、`rules` の結果を [JSON](docs/ja/using/json.md) で出し、プロジェクトの制御フローとデータフローをグラフデータベース用の JSON lines に書き出します（`cobaltite analyze`、[形式](docs/ja/ai/graph-export/README.md)）。
- CICS、Db2、Pro\*COBOL、HiRDB、IBM MQ、OpenTP1、Micro Focus の Dialog System、Language Environment の登録集を内蔵しており、ベンダーのものが手元にないときに使えます。プロジェクトの登録集が常に優先されます。SQL プリコンパイラは選択する必要があります：`cobaltite.toml` の `sql`、または `--sql`。

### デスクトップアプリケーション

- フォルダをプロジェクトとして開き、そのための `cobaltite.toml` を提案し、すべてのプログラムの索引を作り、変更があれば作り直します。
- プロジェクトの概要：問題、読み飛ばされたコード、見つからない登録集、XPath による独自の列、CSV への書き出し。
- 登録集のテキストを展開したソース、COBOL の桁と領域、アウトライン、構文木、トークン、文法規則。
- 定義へ移動、参照、プログラムの呼び出し元、登録集の使用元、プロジェクト全体での名前の検索。
- レコードレイアウト、問題、XPath、および制御の流れとデータの流れの図：ファイル、テーブル、CICS リソース、IMS セグメント、プログラム。
- 英語、日本語、中国語に対応し、ライトとダークのテーマがあります。

### エディタで

- 言語サーバー `cobaltite-lsp`：入力中の問題表示、アウトライン、定義へ移動（登録集の中へ、また `CALL` からプログラムへも移動できます）、ホバーでの宣言の表示、名前と予約語の補完。プロジェクトのプログラム間の呼び出しも検査されます。[言語サーバー](#言語サーバー)を参照してください。

### 開発中

完成しておらず、お使いのバージョンにはないかもしれないもの：

- プログラムの実行：`EXEC CICS` と DL/I の一部、Micro Focus と GnuCOBOL 以外の画面、GnuCOBOL の国別項目（national）と Micro Focus の `USAGE NATIONAL` の項目、一部の組込み関数はまだサポートしていません。すべて [compatibility.md](docs/ja/dialects/compatibility/execution.md#プログラムの実行) にあります。
- Java への変換はそれよりも対応範囲が狭く、たとえば `EXEC CICS` には対応していません。

### Java 版との比較

| | Java の Koopa | Cobaltite |
| --- | --- | --- |
| アイランドパーサー、`.kg` ファイルの文法 | あり | あり。変更した文法もコンパイルなしで使える |
| 形式 | 固定、自由、可変 | TANDEM も |
| `COPY`、`REPLACE`、`EXEC SQL INCLUDE` | あり | あり |
| 条件付きコンパイル | なし | あり |
| XML と XPath | あり。XPath は GUI で | あり。コマンドラインでも |
| アウトライン、構文木、一括概要、CSV を持つビューア | あり | あり |
| 方言の区別、厳格モード | なし | あり |
| レコードレイアウト、名前、制御の流れ、データの使用 | なし | あり |
| 内蔵の登録集 | なし | あり |
| 索引、定義、参照を持つプロジェクト | なし | あり |
| デバッグウィンドウ：記録した構文解析とその文法トレースおよびスタック | あり | なし |
| パーサーの部分ごとのログレベル | あり | なし |
| コマンドラインからファイルを指定して GUI を開く | あり、オプション付き | あり。オプションは `cobaltite.toml` に書く |

結果は Java 版の結果と比較しています。[テスト](#テスト)を参照してください。

すべての機能と、それぞれのサポート範囲および対応箇所は [compatibility.md](docs/ja/dialects/compatibility/README.md) に一覧があります。

### 信頼できる範囲

たとえば登録集が見つからないなどの理由で確実にはわからないことは、推測せずに不確かなものとして報告します。レイアウトはコンパイラの文書に従っています。コンパイラと比較したのは GnuCOBOL のものだけです。比較を許可していないベンダーもあります。[どのベンダーか](docs/ja/dialects/compatibility/README.md#比較していないコンパイラ)を参照してください。各方言について何が、どこからわかっているかは[方言](#方言)にあります。デスクトップアプリケーションは Windows 11 でしか動かしたことがありません。

## 方言

選択した方言にかかわらず、すべての方言のソースを構文解析します。選択が意味を持つのは厳格モードとレコードレイアウトです：

| 方言（[バージョン](#バージョン)） | `--dialect` | 厳格モード | 予約語 | レコードレイアウト |
| --- | --- | --- | --- | --- |
| IBM Enterprise COBOL for z/OS | `IBM`（既定） | あり | あり | あり |
| IBM ILE COBOL | `ILE` | あり | あり | なし |
| Micro Focus | `MF` | あり | あり | あり |
| GnuCOBOL | `GC` | あり | あり | あり、64 ビット |
| ACUCOBOL-GT | `ACU` | あり | なし | なし |
| RM/COBOL | `RM` | あり | なし | あり |
| Fujitsu NetCOBOL | `FUJITSU`、`FUJITSU64` | あり | あり | あり、32 ビットと 64 ビット |
| Hitachi COBOL2002 | `HITACHI`、`HITACHI64` | あり | なし | あり、32 ビットと 64 ビット |
| HP NonStop COBOL | `TANDEM` | あり | あり | なし |
| ISO 規格の COBOL | `ISO` | あり | あり、2014 年まで | `ISO:1985`：GnuCOBOL と同じ |

Hitachi COBOL2002 のプログラムは、わかっている規則で実行します。ファイル、`CALL`、除算のあるプログラムは拒否します（[実行できるもの](docs/ja/using/hitachi.md)）。

- **厳格モード**は、方言にないことがわかっている構文だけを指摘します。したがって警告がないことは、プログラムがコンパイルできることの証明にはなりません。RM/COBOL と ACUCOBOL-GT だけが持つもの、あるいは持たないものについてはほとんどわかっていません。
- **予約語**：方言が予約している名前を厳格モードが報告するかどうか。
- **レコードレイアウト**：バージョンがその方言の記憶域の規則を使うのは、記憶域のページを確認したバージョンだけです：`MF:VC-2.1` から `MF:VC-2.3-U2`、`MF:VC-8.0` から `MF:VC-12.0`、`IBM:6.4`、`FUJITSU:10.2`（[dialect-versions.md](docs/ja/dialects/dialect-versions.md)）。したがって `--dialect MF:VC-2.3-U2` に `--rules` は要りません。`cobaltite layout`、`run`、`rules` はそれ以外のバージョンと記憶域の規則を持たない方言（ILE、ACU、TANDEM、1985 より後の ISO）を拒否し、メッセージで規則を与える `--rules` を示します。その場合 `cobaltite check` は最も近い規則を使います：ACUCOBOL-GT と Micro Focus の各レベルには Micro Focus の規則、Fujitsu の各バージョンには Fujitsu の規則、その他には IBM の規則です。バージョンについては、その規則が成り立つとわかっていないことを警告します。
- プロジェクト（`cobaltite.toml`）とデスクトップアプリケーションでは、`dialect` がレコードレイアウトを選び、`syntax` が厳格モードの方言とバージョンを、それが別のものである場合に選びます。バージョンは `dialect` に書くこともできます：`dialect = "MF:VC-2.3-U2"` は `dialect = "mf"` と `syntax = "MF:VC-2.3-U2"` と同じです（`ibm:` と `fujitsu:` も同様）。コマンド行と同じく、記憶域の規則がわからないバージョンは `rules` で規則を与えない限り `run` が拒否します。

### 共通の COBOL を超える構文

それぞれについて文法が知っているものの一部です。他の方言もその一部を持っていることがあります：

| 方言 | 例 |
| --- | --- |
| IBM Enterprise COBOL | `VOLATILE`、`POINTER-31` と `POINTER-32`、UTF-8 の項目（`PIC U`） |
| IBM ILE COBOL | `LIKE`、`INDICATORS`、表示用の `FORMAT` と `STARTING AT LINE`、ヌルマップ、コミットメント制御 |
| Micro Focus | マネージド COBOL：クラス、メソッド、列挙型、`TRY`；`START ... WHILE LIKE` |
| GnuCOBOL | `SWITCH`、`CALL-CONVENTION`、`FLOAT-DECIMAL` と `FLOAT-BINARY` の項目 |
| ACUCOBOL-GT | `DISPLAY MESSAGE BOX`、ハンドル、スレッド、`MASS-UPDATE` |
| Fujitsu NetCOBOL | `BASED-STORAGE` と `CONSTANT SECTION`、`P->X`、`CHARACTER TYPE`、`NC"..."` |
| Hitachi COBOL2002 | `WINDOW` と `SUBSCHEMA SECTION`、CSV ファイルと RDB ファイル、OLE オブジェクト、`ND"..."` |
| HP NonStop | TANDEM 形式、`RECEIVE-CONTROL`、`CHECKPOINT`、`EXTENDED-STORAGE SECTION`、`NATIVE-2`、`-4`、`-8` |

さらに多くの例が `crates/cobaltite-semantics/tests/understood` にあります。

### SQL、CICS その他の製品

| 製品 | わかっているもの | 設定 |
| --- | --- | --- |
| CICS | `EXEC CICS`；EIB のフィールドと `DFHCOMMAREA`；登録集 `DFHAID`、`DFHBMSCA` | 不要 |
| Db2 for z/OS | `EXEC SQL`；`SQL TYPE IS` を持つ項目；登録集 `SQLCA`、`SQLDA` | `sql = "db2"` |
| Oracle Pro\*COBOL | `EXEC SQL`；`VARYING` の文字列；登録集 `SQLCA`、`ORACA` | `sql = "oracle"` |
| Hitachi HiRDB | `EXEC SQL`；そのプリプロセッサが追加する SQLCA；登録集 `SQLDA`、`SQLCSNA` | `sql = "hirdb"` |
| Micro Focus OpenESQL | `EXEC SQL` と OpenESQL の文；登録集 `SQLCA` | `sql = "openesql"` |
| IBM MQ | 登録集 `CMQV`、`CMQMD`、`CMQOD`、`CMQGMO`、`CMQPMO` など；[本物のキュー・マネージャーへの呼び出し](docs/ja/execution/communication.md#ibm-mqモード-ibm-mq) | 登録集には不要。呼び出しには入力の記述の `[mq]` |
| Language Environment、COBOL ランタイム | 登録集 `CEEIGZCT`、`IGZIGZCT` | 不要 |
| OpenTP1 | XATMI と TX の登録集。`TPSTATUS` や `TXINFDEF` など；`cobaltite run` とコンパイルしたプログラムでの [`CALL` インタフェース](docs/ja/using/input/README.md#opentp1) | 登録集には不要。インタフェースには入力の記述の `[opentp1]` |
| Micro Focus Dialog System | 登録集 `DS-CNTRL.MF`、および文字モード用の `DS-CNTRL.ANS`。その画面は実行されません。 | 不要、または `dialog-system` |
| Micro Focus Unit Testing Framework | 登録集 `mfunit.cpy`。`cobaltite test` 用（[mfunit.md](docs/ja/execution/mfunit.md)） | 不要 |

設定は `cobaltite.toml` 用です。コマンドラインでは `--sql` で指定し、登録集は `--preprocess` で使えます。これらはベンダーが公開している文書に基づいて書かれました。グラフィカルな画面用の `DS-CNTRL.MF` は [あるプログラムのリスト](reference/README.md)に基づいています。プロジェクト自身のフォルダにあるものが常に優先されます。

### バージョン

一部の方言では、`--dialect IBM:6.2` のように厳格モードのバージョンを選べます。指定がなければ最新のものになります：

| 方言 | バージョン | 出典 |
| --- | --- | --- |
| ISO | `ISO:1985`、`ISO:2002`、`ISO:2014`、`ISO:2023` | 2014 年の草案；2023 年については新機能の一覧で、何とも比較していない |
| IBM Enterprise COBOL | `IBM:4.2`、`5.1`、`5.2`、`6.1`、`6.2`、`6.3`、`6.4` | 言語解説書と移行ガイド。それぞれ更新（PTF）で追加されたものを含む |
| Micro Focus | 製品：`MF:NE-5.1`（Net Express）、`MF:SX-5.0`（Server Express）、`MF:VC-2.1` から `MF:VC-12.0`（Visual COBOL と Enterprise Developer）など。および指令 `MFLEVEL` のレベル `MF:LEVEL-1` から `MF:LEVEL-24`（[名前](docs/ja/using/versions.md)） | 予約語はそのマニュアルとリリースノートから |
| Fujitsu NetCOBOL | `FUJITSU:10.2`、`10.4`、`11`、`11.1`、`12`、`13` | V10.2 から V12.2 の予約語とリリースノート；V13 で追加されたものは検査していない |

その他の方言は、マニュアルからまとめた一組の構文だけを持ちます。マニュアルがどのバージョンのものか、何をコンパイラと比較したか、各機能について何をサポートしているかは [compatibility.md](docs/ja/dialects/compatibility/README.md) に一覧があります。各バージョンがいつ出たかは [docs/dialects/dialect-history.md](docs/ja/dialects/dialect-history.md) にあります。

GnuCOBOL のレイアウトは、バージョン 3.2 の既定の構成によるものです。`-std=ibm`、`-std=mf` などでは、2 進項目を別の大きさで格納します。

## コマンドライン

ビルドには Rust 1.91.1 以降が必要です。

```
cargo build --release -p cobaltite-cli

cobaltite parse PROG.CBL                       # syntax tree as XML
cobaltite query "//paragraphName" PROG.CBL     # XPath
cobaltite batch -r src/                        # statistics per file
cobaltite layout --preprocess -I copy PROG.CBL # record layouts
cobaltite check --preprocess -I copy PROG.CBL  # wrong names, dead code, unused values
cobaltite check -r src/                        # also calls between these programs
cobaltite flow --preprocess -I copy PROG.CBL   # PERFORM, GO TO, what falls through
cobaltite uses --preprocess -I copy PROG.CBL   # where data items are set and used
cobaltite sql --input in.toml PROG.CBL         # SQL which is put together, by executing it
cobaltite unknown -r src/                      # text the grammar does not know
cobaltite dialects -r src/                     # syntax which not all dialects have
cobaltite detect -r src/                       # for which compiler these were written
cobaltite lint -r src/                         # what is legal but doubtful
cobaltite format PROG.CBL                      # lay out, without changing what it says
cobaltite run --input in.toml PROG.CBL         # execute a program
cobaltite java -o out/ PROG.CBL                # translate to Java
cobaltite compile PROG.CBL -o prog             # native program, with clang
cobaltite analyze --project . -o graph/        # control flow and data flow as JSON lines
cobaltite rules --dialect MF --why run.quote   # where the value of a rule is from
cobaltite check --strict --dialect GC PROG.CBL # also what GnuCOBOL does not have
cobaltite check --strict --dialect ISO:1985 PROG.CBL # ... or the standard of 1985
cobaltite help                                 # all options
```

条件付きコンパイル（`>>IF`、`$IF`）で除外される行は読み飛ばされます。その変数は `-D NAME=VALUE` で定義します。タブ位置は 8 桁ごと、語の長さは最大 63 文字です。`--tab-length` と `--word-length` で変更できます。`--dialect MF` ではタブ位置は `SOURCETABSTOP` で決まり、それと異なる `--tab-length` や `--tab-stops` は拒否されます。マネージド COBOL は行が 72 桁を超えて続くため、通常は `--format VARIABLE` が必要です。

`-I` はコピーブックのフォルダーを加えます。それらより先にどのフォルダーを探すかは方言によります。既定の IBM と GnuCOBOL はプログラムのフォルダーではなくカレント フォルダーを探すので、プログラムのフォルダーから Cobaltite を実行するか、`-I` でそのフォルダーを加えてください。Micro Focus はプログラムのフォルダーを探します。[コピーブックを探す場所](docs/ja/dialects/compatibility/sources.md#コピーブックを探す場所) を参照してください。

## デスクトップアプリケーション

[Tauri 2](https://tauri.app/) で作られており、Node.js 20 以降が必要です。

```
cd apps/cobaltite-gui
npm install
npm run tauri dev      # run it
npm run bundle         # make installers, in target/release/bundle
```

`cobaltite-gui PROG.CBL` はファイルをそのプロジェクトとともに開き、`cobaltite-gui <folder>` はフォルダを開きます。**Run**（F9）は表示中のプログラムを、ウィンドウ内の端末で実行します。これを行うのは `cobaltite` で、インストーラーに同梱されています。アプリケーションの Help ボタンで機能の説明が見られます。Java アプリケーションの機能との比較は [docs/using/gui-features.md](docs/ja/using/gui-features.md) に一覧があります。

## 言語サーバー

```
cargo build --release -p cobaltite-lsp
```

これで `target/release/cobaltite-lsp` が作られます。Language Server Protocol に対応したエディタ用です。エディタがこれを起動し、標準入力と標準出力で通信します。たとえば Neovim 0.11 以降では：

```lua
vim.lsp.config("cobaltite", {
  cmd = { "/path/to/cobaltite-lsp" },
  filetypes = { "cobol" },
  root_markers = { "cobaltite.toml", ".git" },
})
vim.lsp.enable("cobaltite")
```

VS Code 用には、これを起動する拡張機能が [apps/cobaltite-vscode](apps/cobaltite-vscode) にあります。公開はされていないので、そこに書かれている手順でパッケージ化してインストールする必要があります。

- 設定は、ファイルを囲む最も近い `cobaltite.toml` から読まれます。それがない場合は、アプリケーションと同じように、開いているフォルダ内のファイルから推測されます。
- 登録集の中の問題は、`COPY` 文の位置に、登録集へのリンク付きで表示されます。
- 定義へ移動は、データ、ファイル、節、段落に対して使え、`COPY` と `EXEC SQL INCLUDE` からは登録集へ移動します。`CALL` の定数、または `EXEC CICS LINK` と `XCTL` の定数からは、同じプロジェクト内のプログラムへ移動します。
- 名前にポインタを置くと、その宣言が表示されます：それが何か、レベル番号と句（`PICTURE`、`USAGE`、`OCCURS` など）、分かる場合はオフセットと長さ、宣言されているファイルと行（登録集の中も含む）。あいまいな名前ではすべての宣言が、コンパイラ、CICS、HiRDB が用意する名前では分かっていることが表示されます。
- 補完は、カーソルのあるプログラムが宣言する名前（データ、条件名、指標、ファイル、節、段落。登録集の中のものも含む）と、方言の予約語を出します。
  - 予約語は、構文解析器がその方言の予約語表を知っている場合にだけ出します（ISO 2023 にはありません）。Micro Focus ではそのバージョンの表を（`syntax = "MF:VC-11.0"`）、その `MFLEVEL` で使います。ソースの外の指令（`cobol.dir`、`cobaltite.toml` の `directives`）は考慮され、`ADDRSV`、`ADDSYN`、`MAKESYN` で加えた語も出します。`$SET` などソース中の指令は考慮されません。
  - 入れ子のプログラムでは、それを含むプログラムの `GLOBAL` の名前は出しません。
- 呼び出しはアプリケーションと同じように検査されます。プロジェクトのプログラムは、そのどれかが開かれるとバックグラウンドで読み込まれるので、プログラム間の誤りは少し遅れて表示されます。開いているプログラムは、エディタ上の内容で扱われます。
- 登録集への変更は、保存されるとプログラムに反映されます。
- 変更の後は、その変更が影響しうる部分だけが構文解析し直されますが、名前と制御の流れはファイル全体について改めて求められます。15,000 行でおよそ全部で 1 秒です。

## コンパイラの規則

項目が占める記憶域の大きさなど、コンパイラ間で異なる規則の一部もファイルになっています。内蔵されていないコンパイラやオプションには、異なる点を書いた `.toml` ファイルを作り、`--rules <file>` で渡すか `cobaltite.toml` で指定します。コマンド `probe` は、お使いのコンパイラの規則を調べるプログラムを書き出し、それらが表示した結果からそのようなファイルを作ります。コマンド `rules` は方言の規則を一覧にし、それぞれがコンパイラで測定されたものか、マニュアルによるものか、マニュアルが挙げる規格によるものか、仮定にすぎないものか、規格が未規定としているものかを示します。`rules --why <key>` は規則の出どころを示します。自分のファイルの書き方は [rule-files.md](docs/ja/using/rule-files.md)、規則は [semantic-rules.md](docs/ja/execution/semantic-rules.md) を参照してください。

## 文法

文法は Koopa に由来する `.kg` ファイルで、[crates/cobaltite-grammars/kg](crates/cobaltite-grammars/kg) にあります。内蔵の文法は Cobaltite のビルド時に前もって処理されます。自分のファイルは実行時に読み込まれます：変更するには、フォルダをコピーして `--grammars <folder>` で渡すか、アプリケーションで文法フォルダとして設定します。コンパイルは不要です。文を追加したり規則を変えたりするには、内蔵の文法を拡張する小さなファイルで足ります。[docs/execution/semantic-rules.md](docs/ja/execution/semantic-rules.md#文法の一部だけを変える) を参照してください。

2026 年 10 月 31 日時点の Koopa 自身の文法（[4fa7939](https://github.com/krisds/koopa/commit/4fa7939)）に合わせてあり、さらに [issue 8](https://github.com/krisds/koopa/issues/8)（`COPY` 文を含む `PROCEDURE DIVISION USING`）と [issue 15](https://github.com/krisds/koopa/issues/15)（`XML GENERATE` の句、および関数の引数中の添字）の修正、`crates/cobaltite-parser/tests/issues.rs` にある問題の修正が加えてあります。Koopa が水として読み飛ばす構文を多数追加しました。`crates/cobaltite-semantics/tests/understood` にその例があります。方言の構文はそれぞれのマニュアルから取りました。コンパイラが受け付けるものと比較したのは GnuCOBOL だけです。

すべての方言が文法を共有しており、方言にかかわらずすべてが構文解析されます。すべての方言が持つわけではないものには、文法の規則の一部の前に `%only(MF GC)` や `%except(IBM)` という印が付いています。`%except(ISO<2002)` は 2002 年の規格で加わったもの、`%except(ISO>=2002)` はその規格で削除されたものを表します。`--strict` を付けると、選択した方言にない構文が報告され、その方言の予約語である名前も報告されます（予約語は ACUCOBOL-GT、RM/COBOL、Hitachi、2023 年の規格以外についてわかっています）。これは完全ではありません：印のない構文が一部の方言にないこともあります。

方言の名前は `crates/cobaltite-grammars/src/dialects.rs` に、IBM、Micro Focus、Fujitsu、ISO の[バージョン](#バージョン)は `crates/cobaltite-rules/releases` にあります。

## ソースの文字コード

ソースは UTF-8 として読まれます。それ以外の場合は `--encoding`（`GBK`、`Shift_JIS`、`windows-1252` など）を指定するか、アプリケーションの設定で文字コードを選びます。

## アーキテクチャ

![全体アーキテクチャ](docs/start/architecture.svg)

[docs/start/architecture.svg](docs/start/architecture.svg) はシステム全体を 6 層で示します：フロントエンド、解析、分析、実行と翻訳、プログラムが使うサブシステム、そして代役、つまりミドルウェアやデータベースがないときにその代わりをする Cobaltite の部品です。最下部の破線の領域は Cobaltite の外にあるもの、つまりデータベースです。

- インタープリターは `EXEC CICS`、IMS の DL/I、通信モジュール、`EXEC SQL` を本物のミドルウェアなしで実行します。ミドルウェアが返すはずのものは入力の記述から来ます。SQL は Oracle データベースにも、手続き型 SQL（Oracle の PL/SQL、のちに Db2 の SQL PL と T-SQL）は Cobaltite のその言語のインタープリターにも渡せます。これはデータベースのエンジンの代わりをし、本物のデータベースと照合されます。
- 実線の矢印は呼び出し・使用、破線の矢印は外部データベースへの経路を表します。
- 灰色の破線の箱は計画済みでまだ作られていないモジュールです：IDE 向けのデバッガー（DAP）、IMS TM、SQL PL と T-SQL のインタープリター、そして Db2。ODBC は OpenESQL だけのもので、一部が実装済みです。cargo の feature `odbc` が必要です（[実行できるもの](docs/ja/using/input/openesql.md#odbc-を通したデータベース)）。


## クレート

プログラムは [apps](apps) に、それを構成するライブラリは [crates](crates) にあります。

| クレート | 内容 |
| --- | --- |
| `cobaltite-core` | トークン、ソース、木、構文解析の仕組み |
| `cobaltite-kg` | `.kg` の文法を読む |
| `cobaltite-grammars` | 文法 |
| `cobaltite-cobol` | COBOL のソース形式、字句解析、テキストの置換 |
| `cobaltite-copybooks` | CICS、MQ、SQL プリコンパイラなどの登録集 |
| `cobaltite-parser` | 前処理付きの COBOL パーサー：ライブラリとして使うならここから |
| `cobaltite-xpath` | 構文木に対する XPath 1.0 |
| `cobaltite-mcs` | [通信モジュール](docs/ja/execution/communication.md)のメッセージのキュー。単一プロセス内またはサービスとして |
| `cobaltite-rules` | コンパイラごとに異なる動作を[規則ファイル](docs/ja/execution/semantic-rules.md)として |
| `cobaltite-semantics` | データ項目、レコードレイアウト、名前解決 |
| `cobaltite-project` | プロジェクト：`cobaltite.toml` とそのプログラムの索引 |
| `cobaltite-lint` | `cobaltite lint` の規則 |
| `cobaltite-graph` | `cobaltite analyze` が書く制御フローとデータフローのグラフ |
| `cobaltite-description` | プログラムの[入力の記述](docs/ja/using/input/README.md) |
| `cobaltite-plsql`、`cobaltite-plsql-base` | PL/SQL のインタープリターと、それが文法やデータベースと共有するもの |
| `cobaltite-ir`、`cobaltite-interp`、`cobaltite-runtime` | プログラムの実行：中間表現、インタプリタ、算術と `MOVE` |
| `cobaltite-java` | プログラムの Java への変換 |
| `cobaltite-llvm`、`cobaltite-native` | LLVM によるプログラムのコンパイルと、コンパイルされたプログラムのランタイム |
| `cobaltite-console` | `ACCEPT` と `DISPLAY` の画面としての端末。`cobaltite run` とコンパイルされたプログラムのため |
| `cobaltite-stage` | 文法のテスト（`.stage` ファイル）を実行する |
| `cobaltite-api`、`cobaltite-backend` | デスクトップアプリケーションと言語サーバーの通信相手 |
| `cobaltite-cli` | `cobaltite` コマンド |
| `cobaltite-terminal` | デスクトップアプリケーションのために、擬似端末でプログラムを実行する |
| `cobaltite-gui` | デスクトップアプリケーション |
| `cobaltite-lsp` | 言語サーバー |
| `cobaltite-vscode` | VS Code 用の拡張機能（JavaScript） |

## テスト

```
cargo test
COBALTITE_GOLDEN=full cargo test --release     # the whole COBOL 85 test suite
```

そのテストスイートのプログラムも実行され、そのテストの結果が表と比較されます：[nist.rs](apps/cobaltite-cli/tests/nist.rs) と [結果と失敗するテスト](docs/ja/dialects/compatibility/README.md#cobol-85-テストスイート)を参照してください。

テストのプログラムは三つの方法（`run`、`compile`、`java`）でも実行され、見えるものがすべて比較されます：[three_ways.rs](apps/cobaltite-cli/tests/three_ways.rs) とその[設計](design/three-ways.md)（英語）を参照してください。

多くのテストは結果を Java 版と比較するため、そのソースが必要です：このフォルダの隣の `koopa` フォルダ、または `KOOPA_JAVA` が指すフォルダに置いてください。Java の結果が欠陥だった箇所では、期待する結果を修正してあります。Koopa の文法のテストは `testdata/koopa` にあります。

## ライセンス

パーサーの由来である Koopa と同じく BSD です：[LICENSE.md](LICENSE.md) を参照してください。
