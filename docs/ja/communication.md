# メッセージ：通信モジュール

この文書は英語版 [`docs/communication.md`](../communication.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `78f4056` です。

`cobaltite run` が COBOL 85 の通信モジュール（`CD`、`RECEIVE`、`SEND`）をどう実行するかを説明します。

関連：[input](input.md) · [cics](cics.md) · [semantic-rules](semantic-rules.md) · [文書の目次](README.md#文書の目次)

`--dialect GC` または `--dialect ISO:1985` を指定した `cobaltite run` は、COBOL 85 の通信モジュールを実行します：`CD` 記述項、`RECEIVE`、`SEND`、`ENABLE`、`DISABLE`、`PURGE`、`ACCEPT ... MESSAGE COUNT` です。これは規則 `run.communication` です。

- それより後の規格にはありません。
- cobc 3.2 はこれらの文をコンパイルしますが、そこでは何もしないので、その動作には従いません。
- IBM のコンパイラにはなく、`--dialect IBM` では拒否します（エラーにします）。

Hitachi と Fujitsu にも通信モジュールはありません：`--dialect HITACHI`、`HITACHI64`、`FUJITSU`、`FUJITSU64` では `run.communication` が `"none"` なので、`CD` がメッセージ制御システムに渡ることはありません（[HITACHI-run.toml](../../crates/cobaltite-rules/rules/HITACHI-run.toml)、[FUJITSU-run.toml](../../crates/cobaltite-rules/rules/FUJITSU-run.toml)）。

- Hitachi：`CD`、`SEND`、`RECEIVE`、`ENABLE`、`DISABLE` は、`COMMIT`、`ROLLBACK` とともにデータコミュニケーション機能で、その意味は OpenTP1 が定めます。コンパイラは構文解析だけをします（COBOL2002 言語 拡張仕様編 3021-3-605-60、8 章）。OpenTP1 ではこれらは DML で、CODASYL COBOL 1981 に基づき、TP1/Server Base でだけ使えます（OpenTP1 V7 プログラム作成リファレンス COBOL 言語編 3000-3-D55-A0、3 章、p. 419）。DML はまだ実行しません。
- Fujitsu：NetCOBOL の十のモジュールに通信モジュールはありません（NetCOBOL V11.1 Language Reference B1WD-3304-05ENZ0、2 章）。
- これらの方言でプログラムを実行するほかの規則はまだ分からないので、`cobaltite run` はそのプログラムを今も全体として拒否し、足りない規則の名前を挙げます。

Micro Focus はレベル 12 まで（`--dialect MF:12` 以下、または規則の `syntax = "MF:12"`）このモジュールを持ちます：

- 1974 年の規格の通信機能単位はつねにあり、
- 指令 `COMS85` を付けると、1985 年の規格がそれに加えたもの、すなわち『言語リファレンス - 追加トピック』の通信機能単位の章が ANS85 と印したもの（Server Express 4.0 SP2 の atcomm、日本語；cyadir）も使えます：`I-O` の `CD`、`ENABLE` と `DISABLE` の `I-O TERMINAL`、`RECEIVE` の `WITH DATA` と `END-RECEIVE`、`SEND` の `REPLACING LINE`、`PURGE` です。

この章は規格と同じことを述べているので、同じように実行します。

- Object COBOL 4.1 と Net Express 3.0 は通信をサポートすると述べています（lrpdf1）。それ以降のバージョンの序章はこれを省いていますが、レベル 12 の Server Express 4.0 SP2 にはまだこの章と `COMS85` があります。
- 実行時は、標準と同じく、Cobaltite の通信管理システムがその代わりをします。この章は、実行時にモジュールがどう働くかを『COBOL システムリファレンス』に任せていますが、その写しはここにありません。www.amc.rocketsoftware.co.jp の Server Express 4.0 SP2 のマニュアル（`srpubb.htm`、`srindx.htm`、`sxpubb.htm`：実行時の構成）にも、各バージョンのローカルのマニュアル（COMS85、"message control system"、通信管理システム で検索）にも、それ以上はありません。
- レベル 13 からは、コンパイラがこのモジュールをサポートしないので `COMS85` を拒否します（COBCH1895）。Visual COBOL 8.0 にはこの指令がもうありません。`communication = "standard"` を持つ規則ファイルは、これを必要とするほかのプログラムのためのものです。

`CD` を持つプログラムには、メッセージを持つキューを管理するメッセージ制御システム（MCS）が必要です。ここではそれは Cobaltite の一部であり、クレート `cobaltite-mcs` です。

## 存在するもの

どのようなキュー、端末、宛先があるかはファイルで指定します：

```toml
format = 1                    # has to be there
capacity = 100000             # the most messages in each queue; this is what it is without it

[[queues]]
name = ["ORDERS", "EAST"]     # a queue and its sub-queues, at most four names; or one name as a text
key = "SECRET"                # what ENABLE and DISABLE need after KEY

[[queues]]
name = ["ORDERS", "WEST"]

[[terminals]]
name = "T1"
enabled = false               # until a program enables it

[[destinations]]
name = "REPLIES"              # somebody at a terminal takes the messages

[[destinations]]
name = "PRINTER"
file = "printer.txt"          # they are written to a file, from the folder of this one
width = 72                    # the characters of a line; 80 without it

[[destinations]]
name = "FORWARD"
queue = ["ORDERS", "WEST"]    # they arrive in a queue
source = "T1"                 # as if they were from this terminal; without it no source is known
```

名前は最大 12 文字、キーは最大 10 文字です。`key` がなければどのキーも受け付け、`enabled` がなければ使用可能です。知らないキーはエラーになります。キーがメッセージに表示されることはありません。

## プログラムの実行

`cobaltite run --dialect GC --mcs mcs.toml PROG.cbl` は、この実行のためだけのキューを持ちます。キューは開始時に空で、宛先のファイルは最初から書き直されます。

- メッセージが存在するのは、プログラムが `queue` を持つ宛先にそれを送信した場合か、[入力の記述](input.md#メッセージ)がそれを持つ場合です。
- `--started-by ORDERS/EAST` は `INITIAL INPUT` を持つ `CD` のためのもので、プログラムを開始させたメッセージを持つキューの名前です。1 から 4 個の名前で、それぞれ 1 から 12 文字です。名前が項目の 12 バイトに収まるかは、プログラムの開始時にソースのエンコーディングで数えます（[規則](#規則)の「`CD` の領域にある名前」を参照）。漢字 6 文字は UTF-8 では 18 バイトですが、Shift_JIS と EUC-JP では収まります。コンパイルしたプログラムの `COBALTITE_STARTED_BY` も同じです。
- `--started-by-terminal T1` は `INITIAL I-O` に対する同様のものです。

プログラムの終了後、誰も受け取らなかったメッセージを報告します。

`NO DATA` のない `RECEIVE` はメッセージを待ちます。このような実行の場合のように、ほかに誰も送信できない場合、プログラムは代わりにエラーで終了します。

## 複数のプログラムを同時に

`cobaltite mcs --config mcs.toml` は、ほかのプロセスのプログラムのための MCS です。Ctrl+C で停止するまで動き続けます。

```
cobaltite run --dialect GC --mcs 127.0.0.1:7585 PROG.cbl        # any number of them
cobaltite mcs send --queue ORDERS/EAST --source T1 "ONE ORDER"  # somebody at a terminal types a message
cobaltite mcs receive --destination REPLIES --wait              # and another one reads what is sent
```

`--mcs` は、ポート付きのホストか、そうでなければファイルを受け取ります。この場合 `RECEIVE` は、メッセージが来るか、Ctrl+C がプログラムを終了させるまで、実際に待ちます。メッセージはサービスのコンピュータの時刻を持ちます。ポート番号は私たちが選んだものです。

- `mcs send` は 1 件のメッセージを入れ、テキストごとに一つのセグメントを作ります。テキストがなければ、標準入力の各行が 1 件のメッセージです。
- `--ends-group` はグループを終わらせます。
- `--queue` の代わりの `--terminal T1` は、`CD FOR I-O` を持つプログラムのためのものです。
- `mcs receive` は、装置の行と同じように `--width` 文字でメッセージを表示します。`--wait` がなければ、存在するものを表示します。
- アドレスは、`--mcs` が別のものを与えない限り上記のものです。

### メッセージは保持される

サービスは、応答する前に各変更をジャーナルに書き出します。ジャーナルは構成ファイルの隣の `mcs.toml.journal`、または `--journal` が指定するものです。再起動したサービスは、誰も受信していない完全なメッセージをすべて持っています。クラッシュの後でも同じです。何が使用可能かは、再び構成ファイルのとおりになります。宛先のファイルは終わったところから続きます。

- 書き出し中にサービスが停止した場合、最後のエントリは完全ではありません。それは省かれ、そのことが報告されます：誰もそれに対する応答を受け取っていません。
- ジャーナルのほかの部分が壊れている場合や、ジャーナル中にメッセージを持つキューが構成ファイルにもうない場合、サービスは起動しません。
- 一つのジャーナルを使えるのは一度に一つのサービスだけで、そのためにファイル `mcs.toml.journal.lock` があります。
- ジャーナルに書き出せない場合、サービスは終了します。

メッセージは一つのプログラムに、1 回だけ与えられます。そのプログラムが、受け取った瞬間に、または全体を受信する前に終了した場合、そのメッセージは失われます。

### 誰が接続できるか

サービスは 127.0.0.1 で待ち受けるので、同じコンピュータ上のプログラムだけです。`--listen 0.0.0.0:7585` とすると、ネットワーク上のほかのコンピュータが接続できます。

**接続は暗号化されず、誰も身元を証明する必要がありません**：接続できる者は誰でもメッセージを読み、送信でき、ほかの者が送信するキーを見ることができます。全員を信頼できるネットワークでだけ使ってください。

`ENABLE` と `DISABLE` のキーは、規格が求めるとおり、それらが行うことだけを保護します。キーは表示されず、ジャーナルにも入りません。

### プロトコル

TCP 用です。送信するものはすべて、先頭に長さを 4 バイトで持ち（最上位バイトが先）、長さは最大 4 MiB です。両側とも、テキスト `COBALTITE-MCS` と、バージョン（1）を表す 1 バイトで始めます。その後プログラムは要求を送り、応答を受け取り、それを繰り返します。最大 1000 個まで接続できます。接続の終わりは実行単位の終わりです。

数値は 1 バイト、特に断りのない箇所では 4 バイトです。テキストとリストは先頭に長さを持ち、はいといいえは 1 と 0 です。キューは 4 つのテキストです。複数の種類がありうるものは、どれであるかを示す 1 バイトで始まります：

| | |
| --- | --- |
| 要求 | 0 受信：from、セグメントだけか?、最大文字数、待つか? · 1 件数：キュー · 2 送信：to、テキストがあるか?、あればそのテキスト、長すぎたか?、終わり、位置 · 3 消去（purge）：to · 4 使用可能化または使用不可化：使用可能にするか?、対象、キー · 5 端末として入れる：to（"from" として）、送信元、セグメントのリスト、グループを終わらせるか? · 6 端末として取る：from（"to" として）、待つか? |
| From | 0 キュー · 1 端末の名前 |
| To | 0 宛先のリスト · 1 端末の名前 |
| 使用可能にする対象 | 0 キュー · 1 送信元としての端末 · 2 `CD FOR I-O` の端末 · 3 宛先のリスト |
| 終わり | 0 なし · 1 `ESI` · 2 `EMI` · 3 `EGI` |
| 位置 | 前か?、置き換えか?、そして 0 と行数、またはページの場合 1 |
| 応答 | 1、1 バイトの状態、エラーキーのリスト、データ。または 0 とエラーのテキスト（接続を終わらせます） |
| データ | 0 なし · 1 メッセージなし · 2 受信した：キュー、日付、時刻、送信元、テキスト、1 バイトの終了キー · 3 件数 · 4 メッセージ全体：送信元、日付、時刻、位置付きのセグメントのリスト、グループを終わらせるか? · 5 拒否した理由のテキスト |

ジャーナルは、名前を書いた 1 行の後に、メッセージについて同じ形式を持ちます。各エントリは、その長さ、内容の CRC-32、そしてこの 8 バイトの CRC-32 を持ちます。

## 規則

規格のものであり、Micro Focus の *Object COBOL 4.1 Language Reference* の章 "Communication Module" が記述しているとおりです：3 種類の `CD` の領域と、`STATUS KEY`、`ERROR KEY`、`END KEY` の値です。

- COBOL 85 テストスイートのプログラム CM101M から CM105M、CM201M、CM202M で確認しました。比較できるほかの実装はありませんでした。
- [規格のテキスト](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf) では part XIV にこれがあります。これは後になって見つけたもので、ここにあることのすべてをまだそれと比較してはいません。

規格は多くを実装者に任せており、そのマニュアルもすべてを述べてはいません。私たちが選んだのは次のとおりです：

| 何 | ここでは |
| --- | --- |
| キューの名前が複数のキューを表す | 構成ファイル中の順で、メッセージを持つ最初のもの（CM105M がそれを期待しています）。プログラムがそのうちの一つでメッセージの一部を受信済みなら、それが先です |
| `MESSAGE COUNT` | それらすべてのキューにある完全なメッセージと、このプログラムが一部を受信済みのメッセージ |
| 知らないキュー | `STATUS KEY` 20。そのとき `RECEIVE` は待たず、データがあったかのように続行します |
| `NO DATA` 付きでメッセージがない | `STATUS KEY` 00。領域のほかの部分は何も変わりません |
| 終わりまで受信されなかったメッセージの残り | 実行単位が終わると失われます。メッセージは最初の `RECEIVE` でキューを離れるので、誰も二度受け取ることはありません |
| `EMI` や `EGI` なしで送信したもの | ほかの者にとっては存在せず、実行単位が終わるとなくなります |
| 複数の誤りがある | まず 30（宛先の数）、次に 50（長さ）、60（送信するものがない）、その後に初めて知らない宛先。ほかの宛先はメッセージを受け取ります。`ENABLE` と `DISABLE` では、知らない名前が誤ったキーより先で、そのうちの一つにとって誤っているキーはどれも変えません。65 と 70 は 10 と 20 より先で、80 はそれ以外の複数の場合です |
| `STATUS KEY` 15 | すべてがすでに使用可能、またはすでに使用不可だった場合だけ |
| 二度指定された宛先 | メッセージを 1 回受け取ります |
| 終わりだけ（`SEND O WITH EMI`） | 始めたメッセージを終わらせます。`ESI` の後では空のセグメントを加えません。前に何もなければ、空のメッセージです |
| キューまたは端末が使用不可 | それへのメッセージは外で待ち、使用可能になったときに到着します。プログラムが得る時刻はそのときのものです。すでにキューにあるものは引き続き受信できます |
| 宛先が使用不可 | `STATUS KEY` 10。メッセージは使用可能になるまで待ちます |
| 上限 | 1 回の `RECEIVE` または `SEND` で 9999 文字、1 件のメッセージで 1 MiB と 100000 セグメント、そして `capacity`。それを超えると `STATUS KEY` は 65 です |
| `CD` の領域にある名前 | 項目の文字を、`--encoding` が示すソースのエンコーディングで読みます。これらは 12 文字位置の項目です（Server Express 4.0 SP2 の atcomm）。その文字でないバイトはプログラムをエラーで終了させます。そこに入れる名前（`--started-by`、`--started-by-terminal`）がそのエンコーディングで 12 バイトに収まらないときも同じです（[input.md](input.md#ソースのエンコーディング)） |
| `ADVANCING` | 0 から 9999 行。それ以外の数はプログラムをエラーで終了させます |
| `CD` に対する `USE FOR DEBUGGING ON` | その `CD` を使う各文の後に節が実行されます。ただし `NO DATA` で続行する `RECEIVE` の後は除きます。`DEBUG-CONTENTS` は文の後の `CD` の領域です（DB205A がそれを期待しています） |

`CD` の後の最初のレコードは `VALUE` を持てます。`DESTINATION TABLE` を持つ `CD FOR OUTPUT` の記述は 10 文字と宛先ごとに 13 文字を持ち、それ以外の長さのレコードはエラーです。

### 宛先のファイル

行は、`ADVANCING` の指定どおりにテキストの前または後で終わり、指定がなければテキストの前で 1 行分終わります。そのためたいていの場合、最初の行は空です。

- `PAGE` は行末と改ページです。
- 1 行より長いテキストは次の行に続きます。
- すでに何かがある行に書くテキストはその上に重ねて書かれ、空白はそこにあるものを残します。
- `REPLACING LINE` の場合は、先に行をクリアします。

### ないもの

- メッセージが到着したときにプログラムを開始させる MCS。`--started-by` は、プログラムがそのようにして開始されたことを知らせるだけです。
- Java への変換は `CD` を持つプログラムを拒否し、それぞれの `CD` を示します。そのため、その領域にある名前は Java ではどのエンコーディングでも読まれません（atcomm。cobaltite-java の `tests/communication.rs`、Shift_JIS と EUC-JP）。
- 別のプログラムを含むプログラムの `CD` は、その含まれるプログラムでは使えません。

<a id="ibm-mq-against-a-real-queue-manager"></a>
## 実際のキュー・マネージャーによる IBM MQ の検証

Cobaltite 自身の MQI は、書かれた後、実際の IBM MQ キュー・マネージャーで検証します。PL/SQL のインタープリターを Oracle Database Free で検証するのと同じです。モード `"ibm-mq"` は呼び出しをキュー・マネージャーに渡し、テストは同じプログラムを両方で実行して比べます。キュー・マネージャーは、EC2 のビルドマシン上のコンテナで動く IBM MQ Advanced for Developers です。構成は 2026-12-22 から作られ、テストされています（[できているもの](#ibm-mq-what-is-built)）。モード `"ibm-mq"` と Cobaltite 自身の MQI はまだです。

- 現代的なブローカー（RabbitMQ、Kafka、Artemis）は後でトランスポートになることはあっても、MQ の振る舞いの根拠にはなりません。
- 仕様は IBM MQ のマニュアルのままです。キュー・マネージャーとの違いは Cobaltite の欠陥であり、そこから規則を取るのではありません。

### ライセンス

被許諾者であるユーザーは、2026-12-22 に EC2 のビルドマシンでのテストのために L-HYGL-6STWD6 を受け入れました。自動テストが「unit testing」に当たるかは、はっきりしないままです（後述）。構成で使うものはすべて一つのライセンス L-HYGL-6STWD6 で賄えます。検索の記録は [evidence.md](evidence.md#ibm-mq-developers-licence) にあります。

| 対象 | ライセンス |
| --- | --- |
| イメージ `icr.io/ibm-messaging/mq:9.4.5.1-r1` | L-HYGL-6STWD6、IBM MQ Advanced for Developers 9.4 |
| C の再配布可能クライアント 9.4.5.1 | L-HYGL-6STWD6、同じ（その `Developer` の組） |
| イメージからコピーした `com.ibm.mq.allclient.jar` 9.4.5.1 とそれが必要とする jar、Java のテスト用 | L-HYGL-6STWD6、同じ |

- 認められること：「internal development and unit testing」、「servers that allow the participation of multiple developers」へのインストール（L-HYGL-6STWD6）。IBM のソフトウェア・ポリシーが適用され（Z125-3301-14、1.a）、Eligible Public Cloud BYOSL ポリシーは EC2 を挙げています。
- 要らないもの：ライセンス管理ツール。BYOSL ポリシーがそれを求めるのは「only when deploying capacity-based products」（PVU または VPC）のときで、開発者ライセンスは何も数えません。IBM がこれに与えるコンテナの注釈は productMetric「FREE」です。
- 集められないもの：使用状況データ。「Deployment and Usage Data」の条項は 10.0 のライセンス L-GWLM-M6WVZU にだけあり、収集は IBM MQ 10.0.1 から（`setmqinst -u`）です。IBM MQ 9.4.x にはどちらもありません。
- 認められないこと：再配布、「commercial IT, hosting or timesharing services to any third party」、リバースエンジニアリング（Z125-3301-14）。
- 使わないもの：Maven Central の `com.ibm.mq.allclient`。POM は有償エディションのライセンス L-ASCR-N5A7RX を挙げ、そこではどの契約かを目的が決めます：本番の使用には IPLA、「evaluation, testing, trial」には評価ライセンス i125-5543-06 と IPLA。有償の権利なしの我々のテストはテストなので、この jar は 90 日の評価になり（「IBM MQ 9.4 - 02/2025 (Evaluation)」）、その後 10 日以内にすべての複製を破棄します。同じ jar が開発者イメージにあり、L-HYGL-6STWD6 の下にあります。IBM はそれを再配置可能な JAR ファイル（relocatable JAR file）としています。
- はっきりしないこと：自動テストが「unit testing」に当たるか。どの言語のライセンスもこの語を定義していません。我々のテストは Cobaltite の開発の中でその自身のコードを確かめるもので、その開発者が共用のサーバーで動かし、本番にも第三者にも使いません。いずれにせよ「internal development」です。「unit testing」でもあるかは IBM にしか言えません。見つかった唯一の IBM 社員の回答（mq-container の issue #484、2022）は、「not limited to "unit testing"」のテストのパイプラインは「should be licensed」としています。手がかりであって証拠ではなく、不利な方向を指しています。被許諾者であるユーザーは 2026-12-22 にテストを実行すると決めました。

したがって：

- イメージと C クライアントはテストを実行するマシンで取得し、リポジトリ、成果物、他のレジストリには決して保存しません。
- クライアントのものは何もコミットしません。ライブラリー、ヘッダーとコピーブック、jar のどれもです。Cobaltite が書き出す Java にも入れません。
- リスナーは 127.0.0.1 にだけ結び付け、他の誰もキュー・マネージャーに届かないようにします。
- キュー・マネージャーは文書化された MQI を通してだけ、Cobaltite の検証に使います。
- IBM MQ を動かすことは、ベンダーの COBOL コンパイラーを動かすことではありません。そちらは引き続き禁止です。

スクリプト `tools/mq-qm.sh` は二つの場合に起動を拒否します：

- `COBALTITE_MQ_LICENSE=accept` がないとき。「IBM MQ Advanced for Developers 9.4 (image, C client and Java client from the image): licence L-HYGL-6STWD6」と表示して止まります。受け入れるのはテストを実行する人で、ビルドマシンでは被許諾者であるユーザーが一度受け入れます。そのときだけ、スクリプトはコンテナに `LICENSE=accept` を渡します。
- `COBALTITE_MQ_IMAGE` に固定したイメージ（`9.4.5.1-r1` とそのダイジェスト）以外が指定されたとき。ほかのイメージはスクリプトが示すものと違うライセンスの下にあり得ます：9.4.0 と 9.4.1 のイメージは L-CLXQ-ADXTK3、9.4.2 から 9.4.5 だけが L-HYGL-6STWD6 で、10.0.1 からのイメージは `setmqinst -u DISABLED` で止めるまで L-GWLM-M6WVZU の下で使用状況データを集めます。その手順はまだ作っておらず、試してもいません。固定を動かすのはスクリプトの変更で、新しいイメージのライセンスを確かめてから行います。

### 構成

`tools/oracle-db.sh` と `tools/oracle-test.sh` にならいます：

| 項目 | 計画 |
| --- | --- |
| スクリプト | `tools/mq-qm.sh` はキュー・マネージャーを起動して待ち、クライアント・チャネルを通して確かめます。`tools/mq-test.sh` はそれを読み込み（source）、`apps/cobaltite-cli/tests/mq_queue_manager.rs` を `--include-ignored` で実行します（フィーチャー `mq` は Rust のクライアントとともに加わります） |
| イメージ | `icr.io/ibm-messaging/mq:9.4.5.1-r1@sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986`、2026-12-22 時点の最新。`COBALTITE_MQ_IMAGE` はこれを繰り返すことしかできません（上を参照） |
| コンテナ | `cobaltite-mq`。`COBALTITE_MQ_KEEP=1` のときは `cobaltite-oracle` と同じく残ります。それ以外は `cobaltite-mq-$$` で、終了時に削除します |
| キュー・マネージャー | `MQ_QMGR_NAME=COBALTITE`。既定の開発者オブジェクト：DEV.QUEUE.1 から 3、DEV.DEAD.LETTER.QUEUE、チャネル DEV.APP.SVRCONN |
| ユーザー | `app` だけ。パスワードはシークレット `mqAppPassword` から：`/run/secrets/mqAppPassword` に読み取り専用でマウントしたファイルで、イメージはここから読みます（mq-container 9.4.5、`internal/simpleauth/simpleauth.go`）。素の Docker でもそのために Swarm は要りません |
| ポート | `-p 127.0.0.1:${COBALTITE_MQ_PORT:-1414}:1414`。Web コンソールは無効（`MQ_ENABLE_EMBEDDED_WEB_SERVER=false`）、9443 と 9157 は公開しません |
| テスト用のオブジェクト | 起動後に `docker exec -i … runmqsc COBALTITE` で `tools/mq/cobaltite.mqsc` を実行：テストプログラムごとに自分の名前のキュー（`CBL.<program>.*`）を使い、Oracle のテストと同じく同時に実行できるようにします |
| 準備完了 | `STATUS(Running)` になるまで `docker exec … dspmq -m COBALTITE` を繰り返します。最長 `COBALTITE_MQ_WAIT` 分（3）。その後、テスト用のオブジェクトを作り、jar をコピーし、C クライアントのサンプル `amqsputc` と `amqsgetc` で `app` として DEV.APP.SVRCONN を通して `CBL.SETUP.QUEUE` にメッセージを書き、読み戻します |
| テストに渡すもの | `COBALTITE_MQ=127.0.0.1(1414)/DEV.APP.SVRCONN/COBALTITE`、`COBALTITE_MQ_USER=app`、`COBALTITE_MQ_PASSWORD`。`COBALTITE_MQ` がなければテストはスキップします |
| Rust のクライアント | Linux x64 用の IBM MQ C 再配布可能クライアント 9.4.5.1（public.dhe.ibm.com の `9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz`、SHA-256 で確認）。イメージと同じバージョンで、一つのライセンスで両方を賄います。`~/mq/redist` に展開し（Instant Client が `~/oracle` にあるのと同じ）、フィーチャー `mq` で実行時に読み込みます |
| Java のクライアント | 動いているイメージからコピーした `com.ibm.mq.allclient.jar` 9.4.5.1 と、IBM が必須とする jar（`bcprov-jdk18on.jar`、`bcpkix-jdk18on.jar`、`bcutil-jdk18on.jar`、`org.json.jar`）および `jms.jar`（`docker cp …:/opt/mqm/java/lib/…`）。L-HYGL-6STWD6 の下にとどまります。IBM の言う再配置可能な JAR ファイル（SSFKSJ_9.4.0 q134770_）で、純粋な Java です。コミットせず、変換したプログラムと一緒に同梱もしません。L-ASCR-N5A7RX の下にある Maven Central の写しは使いません |
| EC2 | 一台だけの Spot マシン。Oracle と同じく Docker は apt から。ユーザーの承認があるときだけ起動します |

<a id="ibm-mq-what-is-built"></a>
できているもの。`apps/cobaltite-cli/tests/mq_queue_manager.rs` がテストします：

- `tools/mq-qm.sh` の拒否：`COBALTITE_MQ_LICENSE=accept` がないとき、および固定したイメージ以外のとき（ダイジェストのない同じタグも拒否）。これらのテストは bash のある所ならどこでも動き、何も起動しません。
- スクリプトが守ること：固定したダイジェスト、読み取り専用でマウントしたシークレット、127.0.0.1 に結び付けたリスナー、SHA-256 で確かめた C クライアント、Maven Central ではなくイメージから取った jar。
- キュー・マネージャーがあるとき（`COBALTITE_MQ` がなければ無視）：C クライアントは `Version: 9.4.5.1`（`dspmqver`）、jar は `Implementation-Version: 9.4.5.1` を示し、一つのライセンスで両方を賄えます。
- 2026-12-22 に EC2 で測ったこと：固定したイメージをそのダイジェストで取得、ダウンロードを含めて起動から約 76 秒でキュー・マネージャーが稼働、確認用のメッセージを `app` として書いて読み戻せました。

まだできていないもの。この順に作ります：

- Rust のクライアント（フィーチャー `mq`）：C クライアントを通して、ユーザーとパスワード付きの `MQCONNX`、`MQOPEN`、`MQPUT`、`MQGET`、`MQCLOSE`、`MQDISC`。それぞれに IBM MQ 9.4 マニュアルのページ ID を付けます。MQCNO、MQCSP、MQMD、MQPMO、MQGMO のページはまだ読んでいません。
- `cobaltite run` の `CALL 'MQ…'` に対するモード `"ibm-mq"`。バイナリ項目のバイト順と `MQENC_NATIVE` の対応が必要で、まだ決まっていません（[precompilers.md](precompilers.md#subsystems-the-product-decides-not-the-dialect)）。
- ネイティブ・コンパイルで同じことをするか拒否すること。Java への翻訳はまず拒否。
- 記述から応答するモード `"mock"` と、同じプログラムを両方で実行するテスト。
