# メッセージ：通信モジュール

この文書は英語版 [`docs/execution/communication.md`](../../execution/communication.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `78f4056` です。

`cobaltite run` が COBOL 85 の通信モジュール（`CD`、`RECEIVE`、`SEND`）をどう実行するかを説明します。

関連：[input](../using/input/README.md) · [cics](cics.md) · [semantic-rules](semantic-rules.md) · [文書の目次](../README.md#文書の目次)

`--dialect GC` または `--dialect ISO:1985` を指定した `cobaltite run` は、COBOL 85 の通信モジュールを実行します：`CD` 記述項、`RECEIVE`、`SEND`、`ENABLE`、`DISABLE`、`PURGE`、`ACCEPT ... MESSAGE COUNT` です。これは規則 `run.communication` です。

- それより後の規格にはありません。
- cobc 3.2 はこれらの文をコンパイルしますが、そこでは何もしないので、その動作には従いません。
- IBM のコンパイラにはなく、`--dialect IBM` では拒否します（エラーにします）。

Hitachi と Fujitsu にも通信モジュールはありません：`--dialect HITACHI`、`HITACHI64`、`FUJITSU`、`FUJITSU64` では `run.communication` が `"none"` なので、`CD` がメッセージ制御システムに渡ることはありません（[HITACHI-run.toml](../../../crates/cobaltite-rules/rules/HITACHI-run.toml)、[FUJITSU-run.toml](../../../crates/cobaltite-rules/rules/FUJITSU-run.toml)）。

- Hitachi：`CD`、`SEND`、`RECEIVE`、`ENABLE`、`DISABLE` は、`COMMIT`、`ROLLBACK` とともにデータコミュニケーション機能で、その意味は OpenTP1 が定めます。コンパイラは構文解析だけをします（COBOL2002 言語 拡張仕様編 3021-3-605-60、8 章）。OpenTP1 ではこれらは DML で、CODASYL COBOL 1981 に基づき、TP1/Server Base でだけ使えます（OpenTP1 V7 プログラム作成リファレンス COBOL 言語編 3000-3-D55-A0、3 章、p. 419）。DML はまだ実行しません。
- Fujitsu：NetCOBOL の十のモジュールに通信モジュールはありません（NetCOBOL V11.1 Language Reference B1WD-3304-05ENZ0、2 章）。
- Hitachi COBOL2002 のプログラムは `HITACHI-run.toml` の規則で実行するので、`CD` は `this compiler does not have the communication module of COBOL 85, by the rule run.communication` で拒否します。Fujitsu にはプログラムを実行する規則がないので、`cobaltite run` はそのプログラムを今も全体として拒否し、足りない規則の名前を挙げます。

Micro Focus はレベル 12 まで（`--dialect MF:LEVEL-12` 以下、または規則の `syntax = "MF:LEVEL-12"`）このモジュールを持ちます：

- 1974 年の規格の通信機能単位はつねにあり、
- 指令 `COMS85` を付けると、1985 年の規格がそれに加えたもの、すなわち『言語リファレンス - 追加トピック』の通信機能単位の章が ANS85 と印したもの（Server Express 4.0 SP2 の atcomm、日本語；cyadir）も使えます：`I-O` の `CD`、`ENABLE` と `DISABLE` の `I-O TERMINAL`、`RECEIVE` の `WITH DATA` と `END-RECEIVE`、`SEND` の `REPLACING LINE`、`PURGE` です。`DIALECT"ANS85"` も `COMS85` を設定し、`DIALECT"MF"` は `NOCOMS85` を設定します（Server Express 4.0 SP2 の rhcdirb0 と rhcdirb7）。

この章は規格と同じことを述べているので、同じように実行します。

- Object COBOL 4.1 と Net Express 3.0 は通信をサポートすると述べています（lrpdf1）。それ以降のバージョンの序章はこれを省いていますが、レベル 12 の Server Express 4.0 SP2 にはまだこの章と `COMS85` があります。
- 実行時は、標準と同じく、Cobaltite の通信管理システムがその代わりをします。この章は、実行時にモジュールがどう働くかを『COBOL システムリファレンス』に任せていますが、その写しはここにありません。www.amc.rocketsoftware.co.jp の Server Express 4.0 SP2 のマニュアル（`srpubb.htm`、`srindx.htm`、`sxpubb.htm`：実行時の構成）にも、各バージョンのローカルのマニュアル（COMS85、"message control system"、通信管理システム で検索）にも、それ以上はありません。
- レベル 13 からは、コンパイラがこのモジュールをサポートしません（COBCH1895）。`CD` のあるプログラムは拒否します。`COMS85` は 4.0 まではまだ指令で、`DIALECT"ANS85"` とメインフレーム方言がそこで設定します（HRCDRHCDIR22、HRCDRHCDIRB0）。受け付けますが、何も変えません。5.0 からはこの指令がなく、指定すると拒否します。`communication = "standard"` を持つ規則ファイルは、これを必要とするほかのプログラムのためのものです。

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

- メッセージが存在するのは、プログラムが `queue` を持つ宛先にそれを送信した場合か、[入力の記述](../using/input/README.md#メッセージ)がそれを持つ場合です。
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
| `CD` の領域にある名前 | 項目の文字を、`--encoding` が示すソースのエンコーディングで読みます。これらは 12 文字位置の項目です（Server Express 4.0 SP2 の atcomm）。その文字でないバイトはプログラムをエラーで終了させます。そこに入れる名前（`--started-by`、`--started-by-terminal`）がそのエンコーディングで 12 バイトに収まらないときも同じです（[input.md](../using/input/README.md#ソースのエンコーディング)） |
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

モード `"ibm-mq"` は呼び出しを実際の IBM MQ キュー・マネージャーに渡します（[モード](#ibm-mq-the-mode-ibm-mq)）。テストには、ビルドマシン上のコンテナで動く IBM MQ Advanced for Developers を使います（[できているもの](#ibm-mq-what-is-built)）。Cobaltite 自身の MQI はまだなく、作るときはこのキュー・マネージャーで検証します。

- 現代的なブローカー（RabbitMQ、Kafka、Artemis）は後でトランスポートになることはあっても、MQ の振る舞いの根拠にはなりません。
- 仕様は IBM MQ のマニュアルのままです。キュー・マネージャーとの違いは Cobaltite の欠陥であり、そこから規則を取るのではありません。

### ライセンス

被許諾者であるユーザーは、2026-12-22 に EC2 のビルドマシンでのテストのために L-HYGL-6STWD6 を受け入れました。自動テストが「unit testing」に当たるかは、はっきりしないままです（後述）。構成で使うものはすべて一つのライセンス L-HYGL-6STWD6 で賄えます。検索の記録は [evidence.md](../evidence/cics-mq.md#ibm-mq-developers-licence) にあります。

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

- 記述から応答するモード `"mock"` と、同じプログラムを両方で実行するテスト。

<a id="ibm-mq-the-mode-ibm-mq"></a>
## IBM MQ：モード "ibm-mq"

入力の記述に `[mq] mode = "ibm-mq"` があると、`cobaltite run` とネイティブ・コードにコンパイルしたプログラムは `CALL 'MQCONN'` とほかの 11 の MQI 呼び出しを、IBM MQ の C クライアントを通して実際のキュー・マネージャーに渡します。IBM MQ 9.4.x のリファレンスのページが決めていないことはページを示して拒否し、呼び出しはしません。

```toml
format = 1
[mq]
mode = "ibm-mq"
```

- Linux でフィーチャー `mq` 付きでビルドした `cobaltite` と、動的リンカーが見つけられる場所の C クライアント `libmqic_r.so` が必要です（`tools/mq-qm.sh` の再配布可能クライアントなら、`LD_LIBRARY_PATH` をその `lib64` にします）。ないと実行は始まりません。
- クライアントの接続先はクライアント自身の構成（`MQSERVER`、チャネル定義テーブル）で決まり、Cobaltite はそれを読みません。
- チャネルがユーザーとパスワードを求めるときは、`COBALTITE_MQ_USER` と `COBALTITE_MQ_PASSWORD` から取ります（両方か、どちらもなしか）。IBM MQ 9.4 q095610_ の C の宣言どおりのバージョン 1 の MQCSP に入れて MQCONNX に渡します。
- `[mq]` があって `mode` がない記述、ほかのモードやほかのキーのある記述は、読むときに拒否します。
- ネイティブ・コードにコンパイルしたプログラムは、同じ規則で同じ呼び出しをします（`crates/cobaltite-native/src/mq.rs`、インタープリターと同じく `cobaltite_description::mq` を通して）：各整数のバイト順、CCSID と Encoding の確認、構造体のバージョン、実行開始前の拒否。そのランタイムにもフィーチャー `mq` が必要です（`cargo build -p cobaltite-native --features mq`）。ないとプログラムは始まらず、メッセージは `cobaltite run` と同じです。
- Java に翻訳したプログラムは、`[mq]` のある記述を始まる前に拒否します。Java は純粋な Java のままで、IBM MQ のクライアントを持ちません（`crates/cobaltite-java/tests/descriptions.rs`）。

`crates/cobaltite-description/tests/mq.rs`（C クライアントの代わりのクライアントで）と、`apps/cobaltite-cli/tests/mq_mode.rs`（`tools/mq-qm.sh` のキュー・マネージャーに対して）がテストします。`tools/mq-test.sh` は両方をフィーチャー `mq` 付きで実行します。`mq_mode.rs` の各プログラムは `cobaltite run` とコンパイルしたものの両方で実行し、終了状態、出力、メッセージが同じでなければなりません。2026-12-23 に EC2 で C クライアント 9.4.5.1 を使って測ったこと：メッセージを書いて読み戻し、空のキューからは MQRC_NO_MSG_AVAILABLE（2033）。キューの深さが示すとおり、MQPUT1 のメッセージは MQBACK で取り消され、MQCMIT で残る。InhibitPut を MQSET した後は MQRC_PUT_INHIBITED（2051）。

### 呼び出し

| 呼び出し | ページ（IBM MQ 9.4） | モード "ibm-mq" で |
| --- | --- | --- |
| MQCONN | q101760_ | 行う。キュー・マネージャーに対してテスト |
| MQCONNX | q101770_ | バージョン 1 の MQCNO で行う。キュー・マネージャーに対してテスト |
| MQDISC | q101800_ | 行う。キュー・マネージャーに対してテスト |
| MQOPEN | q101870_ | バージョン 1 の MQOD で行う。キュー・マネージャーに対してテスト |
| MQCLOSE | q101740_ | 行う。キュー・マネージャーに対してテスト |
| MQPUT | q101880_ | 行う。キュー・マネージャーに対してテスト |
| MQPUT1 | q101890_ | 行う。キュー・マネージャーに対してテスト |
| MQGET | q101830_ | 行う。キュー・マネージャーに対してテスト |
| MQINQ | q101840_ | 行う。キュー・マネージャーに対してテスト |
| MQSET | q101900_ | 行う。キュー・マネージャーに対してテスト |
| MQCMIT、MQBACK | q101750_、q101690_ | 行う。キュー・マネージャーに対してテスト |
| MQBEGIN | q101700_ | 拒否：まだ作っていない |
| MQBUFMH、MQCRTMH、MQMHBUF、MQDLTMH、MQDLTMP、MQINQMP、MQSETMP | q101710_、q101780_、q101860_、q101810_、q101820_、q101850_、q101910_ | 拒否：メッセージ・ハンドルを作らない |
| MQCB | q101720_ | 拒否：コールバックは C クライアントから実行中のプログラムを呼ぶことになる。MQCB_FUNCTION（q101730_）はそれに渡すパラメーターを述べるだけである |
| MQSUB | q101930_ | 拒否：MQSD の COBOL の宣言（q100010_）が使えない |
| MQCTL、MQSTAT、MQSUBRQ | q101790_、q101920_、q101940_ | 拒否：それぞれのオプション構造を読んでいない |

プログラムがリテラルで指定した呼び出しが拒否されるもの、またはページと違う数の引数を持つものなら、実行は始まる前に終わります。

- 実行のプログラムやエントリーが見つかる名前、または記述の `[[calls]]` にある名前は、そのプログラムまたはその記述された呼び出しで、MQI の呼び出しではありません：実行前の検査もせず、キュー・マネージャーにも渡しません。`[[calls]] program = "MQBEGIN"` と COBOL のプログラム `MQSUB` でテストしています。

### 引数

パラメーターである整数（Hconn、Hobj、Options、BufferLength、CompCode、Reason など）は MQLONG で、ページの COBOL の宣言では `PIC S9(9) BINARY` です。MQI はその 4 バイトを読み書きするので、このモードも同じようにします。

- それらの引数は 4 バイトのバイナリ項目でなければならず、ほかのものは呼び出しの前に拒否します。出力も同じです。
- ハンドルは PICTURE より大きいことがあります：C クライアントは Hconn として `2113929222` を返し、S9(9) には収まりません。MQI が書いたとおりの 4 バイトのまま保ちます。

構造は引数のバイトで、そのページの COBOL の宣言どおりに並びます。すべてのフィールドが文字と整数であるバージョンだけを受け付けます：そこでは C の宣言が同じフィールドを同じオフセットに持ちます（[evidence.md](../evidence/cics-mq.md#ibm-mq-structures)）。

| 構造 | 受け付けるバージョン | 拒否 |
| --- | --- | --- |
| MQMD（q097390_） | 1（324 バイト）と 2（364） | ほかのもの |
| MQOD（q098100_） | 1（168 バイト） | 2 以降：ポインター |
| MQPMO（q098650_） | 1（128 バイト） | 2 以降：ポインターとメッセージ・ハンドル |
| MQGMO（q096710_、q096715_） | 1 から 4（72、80、100、112 バイト） | MQHM_NONE でない MsgHandle |
| MQCNO（q095410_） | 1（StrucId、Version、Options） | 2 から 5：ポインター。SecurityParmsPtr の MQCSP は Reserved2 より後の COBOL の宣言がない（q095610_、q095615_）。6 から 8：ページに PIC がない |

- MQOD と MQPMO のバージョン 1 は最初のポインターより前で終わるので、Micro Focus では `MQOPEN`、`MQPUT`、`MQPUT1` に `platform` は不要です（[ガイド](../using/directives.md#ポインターと-return-code-の大きさ)）。
- `PIC X(n)` のフィールドはそのまま渡します。整数のフィールドは、プログラムがその位置に宣言したバイナリ項目のとおりに読み（BINARY は上位バイトが先、COMP-5 はマシンの順序）、マシンの MQLONG または MQINT64 として C クライアントに渡します。呼び出しの後、同じやり方でプログラムに返します。MQI が COBOL からどのバイト順で受け取るかを述べるページはありません（[evidence.md](../evidence/cics-mq.md#ibm-mq-structures)）。
- その位置に同じ大きさのバイナリ項目が宣言されていない、または順序の違う二つが宣言されているフィールドは拒否します。受け付けるバージョンでない Version も拒否します。
- MQGET は Buffer にメッセージのバイトだけを、最大 BufferLength まで入れます。Buffer の残りはそのままです。BufferLength が Buffer より長ければ拒否します。C クライアントが負の DataLength を返せば、実行はエラーで終わります。
- MQINQ と MQSET は MQLONG の配列（Selectors、IntAttrs）を受け取ります。各要素は構造のフィールドと同じく、その宣言の順序で読み書きします。個数が配列より大きければ拒否します。COMP-5 の配列でキュー・マネージャーに対してテストしています。

### 呼び出しが使うバイト

**呼び出しは、マニュアルのページがプログラムに埋めるよう定めるバイトだけに値を求めます。** そのうちの一つに値がなければ、クライアントを呼ぶ前に `CALL` で実行が止まり、メッセージに引数かそのフィールドの名前が入ります：`BUF is used, but …`、`MsgId of MD is used, but …`。値がないのは、`CBL_ALLOC_MEM` の新しいメモリ、短いレコードの後ろ（IBM と、`HOSTFD` 付きの Micro Focus）、`UNSAFE_NULL=YES` で受け取った NULL、変数がない `ACCEPT ... FROM ENVIRONMENT` のバイトです。

| 呼び出しまたは構造体 | 値が必要なもの |
| --- | --- |
| MQPUT、MQPUT1 | Buffer の BufferLength まで |
| MQGET | Buffer と DataLength は不要。MQGMO_UNLOCK では MQGMO だけ |
| MQINQ | Selectors。IntAttrs と CharAttrs は不要 |
| MQSET | Selectors と、IntAttrs と CharAttrs のうち個数が示す分 |
| MQPUT と MQPUT1 の MQMD | BackoutCount 以外のすべて。MQPMO_NEW_MSG_ID と MQPMO_NEW_CORREL_ID では MsgId と CorrelId は不要。UserIdentifier から ApplIdentityData までは MQPMO_SET_IDENTITY_CONTEXT か MQPMO_SET_ALL_CONTEXT のときだけ、PutApplType から ApplOriginData までは MQPMO_SET_ALL_CONTEXT のときだけ必要。バージョン 2 の GroupId から Offset までは、MQPMO_LOGICAL_ORDER 付きの MQPUT では不要 |
| MQGET の MQMD | StrucId と Version。MsgId などの選択フィールドは、MatchOptions にそのオプションがあるときに必要（バージョン 1 の MQGMO では MsgId と CorrelId）。MQGMO_CONVERT では Encoding と CodedCharSetId |
| MQGMO | StrucId、Version、Options。MQGMO_WAIT か MQGMO_SET_SIGNAL では WaitInterval。MatchOptions とそのバージョンの予約フィールド。MQMO_MATCH_MSG_TOKEN では MsgToken |
| MQPMO | StrucId、Version、Options。MQPMO_PASS_IDENTITY_CONTEXT か MQPMO_PASS_ALL_CONTEXT では Context |
| MQOD | StrucId から ObjectQMgrName まで。MQOPEN では DynamicQName。そのオプションがあれば AlternateUserId |

これらは、IBM MQ 9.4 Developing Applications Reference（339 から 359、391 から 427、444 から 447、464 から 473、667、689、723、745 ページ）が出力や無視とはしていないフィールドです。コピーブック（`CMQMDV`、`CMQPMOV`、`CMQGMOV`、`CMQODV`）の初期値も値です。

**呼び出しの後は、クライアントが書いたものだけに値があります。** 失敗の後は "Other parameters are unchanged"（846 ページ）なので、DataLength と Hobj は前の内容のままです。次のプログラムは 5 バイトのメッセージを 100 バイトのバッファーに受け取ります。`cobaltite run --preprocess --dialect MF --input mq.toml REPLY.cbl` では `HELLO               |` と表示し、最後の `DISPLAY` で `BUF is used, but what is in it is not known` と出して止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 QM PIC X(48) VALUE 'QM1'.
       01 H PIC S9(9) BINARY.
       01 O PIC S9(9) BINARY.
       01 OPTS PIC S9(9) BINARY VALUE 17.
       01 CC PIC S9(9) BINARY.
       01 RC PIC S9(9) BINARY.
       01 L PIC S9(9) BINARY.
       01 D PIC S9(9) BINARY.
       01 W PIC X(100).
       01 P POINTER.
       01 OD.
           COPY CMQODV.
       01 MD.
           COPY CMQMDV.
       01 PMO.
           COPY CMQPMOV.
       01 GMO.
           COPY CMQGMOV.
       LINKAGE SECTION.
       01 BUF PIC X(100).
       PROCEDURE DIVISION.
           CALL 'CBL_ALLOC_MEM' USING P BY VALUE 100 0
           SET ADDRESS OF BUF TO P
           CALL 'MQCONN' USING QM H CC RC
           IF CC = 2 DISPLAY 'NO CONNECTION ' RC STOP RUN END-IF
           MOVE 'CBL.REPLY' TO MQOD-OBJECTNAME
           CALL 'MQOPEN' USING H OD OPTS O CC RC
           MOVE 273 TO MQMD-ENCODING
           MOVE 819 TO MQMD-CODEDCHARSETID
           MOVE 'HELLO' TO BUF(1:5)
           MOVE 5 TO L
           CALL 'MQPUT' USING H O MD PMO L BUF CC RC
           MOVE 100 TO L
           CALL 'MQGET' USING H O MD GMO L BUF D CC RC
           MOVE BUF(1:D) TO W
           DISPLAY W(1:20) '|'
           DISPLAY BUF
           STOP RUN.
```

- **対処方法：** `MOVE BUF(1:D) TO W` のように、届いたものだけを使ってください。または、MQGET の前に `MOVE SPACES TO BUF` と書いてください。最後の `DISPLAY` はメッセージと空白を表示します。
- **MQCONN や MQCONNX が失敗した後の Hconn は未定義です**（638、641、643 ページ）。使うと `H is used, but what is in it is not known, as it comes from CALL 'MQCONN', which failed` と出して実行が止まります。このプログラムのように先に CompCode を調べるか、失敗したところで `MOVE 0 TO H` と書いてください。
- `BY CONTENT` の引数は呼び出しの前に写されます。短いレコードやこのような `ACCEPT` の後では、そのために項目全体に値が必要です。

### Encoding

このモードは MQMD-ENCODING を設定も変換もしません：キュー・マネージャーはプログラムが入れたものを受け取ります。Encoding が種類ごとに一つの定数を足したものでない MQPUT と MQPUT1 は拒否します（q103990_、q091390_）。

- IBM MQ 9.4 q091390_ は、Windows の Micro Focus COBOL の MQENC_NATIVE を 17 とし、Linux や AIX の Micro Focus COBOL には値を示していません。そのため Cobaltite に付属する登録集は MQENC-NATIVE に値を与えません。
- それを MQMD-ENCODING に転記するプログラムは、値のない項目のバイトを入れることになり、それは encoding ではありません：MQCONN と MQOPEN の後で、MQPUT が拒否されます。

このモードは CCSID も選びません：MQMD-CODEDCHARSETID はデータの CCSID でなければなりません。MQCCSI_Q_MGR（0）またはほかの 0 以下の値を持つ MQPUT と MQPUT1 は拒否し、MQGMO_CONVERT とそのような値を持つ MQGET も拒否します（q097390_）。

- MQCCSI_Q_MGR のとき、C クライアントは環境から取った CCSID をメッセージに付けます。その取り方を述べるページは見つかりませんでした（[evidence.md](../evidence/cics-mq.md#ibm-mq-client-ccsid)）。その CCSID はプログラムのエンコードとは限らず、Shift_JIS のプログラムが UTF-8 と付いた Shift_JIS のバイトを入れることがありえます。
