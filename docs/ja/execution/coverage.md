# カバレッジ

[English](../../execution/coverage.md) · [简体中文](../../zh/execution/coverage.md) · 日本語

実行の文、分岐、条件、MC/DC のカバレッジとそのレポートです。

関連：[mfunit](mfunit.md) · [json](../using/json.md) · [ai-loop](../ai/ai-loop.md) · [文書の目次](../README.md#文書の目次)

`cobaltite run --coverage[=<file>]` は、実行でどの文、手続き、分岐が実行されたかを数え、その数をファイル（名前がなければ `cobaltite-coverage.json`）に足し込みます。JaCoCo のエージェントが `append=true` でするのと同じです（`COBALTITE_COVERAGE` でも）。文（C0）、分岐（C1）、条件（C2）、MC/DC をインタプリタとコンパイルしたプログラムで数え、レポート（text、LCOV、JaCoCo XML、Cobertura、HTML）とマージがあります。Java は JaCoCo が数え、`cobaltite coverage jacoco` がそのレポートを COBOL の行に対応づけます。

## 数えるもの

- 各文。何も実行しない文（`CONTINUE` など）も、一度も実行されない文（数は 0）も含みます。
- 各節と段落。制御が入るたびに数えます。順に流れ込んでも、`PERFORM` でも `GO TO` でも同じです。
- 各分岐の各辺。ソースにその句がない辺も数えます。`ELSE` のない `IF` の `false` などです。辺の名前は CFG エクスポートの辺と同じです（docs/ai/graph-export/README.md、「Control flow」）：

| 文 | 辺 |
| --- | --- |
| `IF` | `true`、`false` |
| `EVALUATE` | 各 `WHEN` に `when:<n>`（1 から）。`when:other` は `WHEN OTHER`、それがなければどれにも当たらなかったとき |
| `UNTIL`、`VARYING`（各条件）、`TIMES` のある `PERFORM` | `loop`、`loop-exit` |
| `AT END` のある `READ`、`RETURN` など | `at-end`、`not-at-end` |
| `INVALID KEY` のある `READ`、`WRITE`、`REWRITE`、`DELETE`、`START` | `invalid-key`、`not-invalid-key` |
| `ON SIZE ERROR` | `size-error`、`not-size-error` |
| `STRING` と `UNSTRING` の `ON OVERFLOW` | `overflow`、`not-overflow` |
| `CALL`、`ACCEPT`、`DISPLAY`、`XML`、`JSON` の `ON EXCEPTION` | `exception`、`not-exception` |
| `GO TO ... DEPENDING ON` | `go-to:<n>`（1 から）、`go-to:other` |

このような句を持つ文は、そのどれかが書かれているときだけ分岐を数えます。`AT END` も `NOT AT END` もない `READ` には分岐がありません。

`SEARCH` と `SEARCH ALL` は分岐も条件も数えません。制御がどこへ進んだかは `AT END` と `WHEN` の文が示します。`SEARCH ALL` のあるプログラムは `--coverage` を付けても付けないときと同じように動き、コンパイルしたプログラムも同じです。次の例では `WHEN` の `DISPLAY` の数は 1、`AT END` のものは 0 です：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. cities.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CITIES VALUE "LISBON MADRID ROME   ".
   02 CITY PIC X(7) OCCURS 3 ASCENDING KEY IS CITY INDEXED BY I.
PROCEDURE DIVISION.
    SEARCH ALL CITY
        AT END DISPLAY "not found"
        WHEN CITY(I) = "MADRID" DISPLAY "found"
    END-SEARCH
    STOP RUN.
```

```console
$ cobaltite run --free-format --coverage cities.cbl
found
```

テスト：crates/cobaltite-interp/tests/coverage.rs の `branches_and_statements` と `branches_of_files`（分岐の種類ごとに小さなプログラムで、あるべき数を固定します）、ファイルについては apps/cobaltite-cli/tests/coverage.rs の `counts_of_runs_are_added`、`SEARCH` については同じファイルの `search_all_is_counted` と `the_example_of_search_all_runs`。

## 条件（C2）と MC/DC

各判定（数えられる分岐の条件）は、評価のたびに、その単純条件が返した値のベクトルを記録します。真、偽、または短絡評価で評価されなかったかです。ベクトルから次を求めます：

- C2：各単純条件が真、偽、未評価だった回数。
- MC/DC：その条件だけで結果が変わることを示す 2 つのベクトルがあるか。両方で評価されて値が違い、結果が違い、ほかの各条件は同じか、どちらかで評価されていないことです（短絡を許すユニーク・コーズ）。

単純条件は書かれたとおりです：

- 各関係条件、クラス条件、符号条件、スイッチ条件、各条件名。
- 省略された関係の各目的語：`A = 1 OR 3` は 2 つです。
- 値が複数あるか `THRU` のある条件名の各値。その条件名の下に数えます（`within`）。MC/DC は条件名について求めます。
- `EVALUATE` の各主語と目的語。`ALSO` があっても同じです。

JaCoCo はバイトコードの分岐しか数えないので、C2 と MC/DC はそれより先まで進みます。テスト：apps/cobaltite-cli/tests/coverage.rs の `conditions_and_mcdc` と `evaluate_also`。


## エージェント：COBALTITE_COVERAGE

JaCoCo のエージェントと同じく、環境変数だけでスクリプトの各 `cobaltite run` の計数を有効にし、`--coverage` は要りません。プログラムが起動するプロセスも継承します：

    COBALTITE_COVERAGE=destfile=<file>,append=<true|false>,sessionid=<name>

`destfile` がなければ `cobaltite-coverage.json` です。その中の `%p` はプロセス ID、`%t` はミリ秒の時刻で、プロセスごとに 1 ファイルにするときに使います。`append` は既定で `true`、`false` ならファイルを作り直します。`sessionid` は計数をセッションの下に置きます。セッションごとに分けて保存し、レポートの `--session` で一方だけを表示できます。`=` がなければ、変数の値がそのままファイル名です。

## マージとレポート

- `cobaltite coverage merge -o <out> <files>` はカバレッジのファイルを足し合わせます。同じプログラム（id、ファイル、hash、セッションが同じで、テキストを取り込んだ文も同じもの。[ファイル](#ファイル)を参照）は足し、それ以外はそのまま残します。
- `cobaltite coverage report [--format text|lcov|jacoco|cobertura|html] [-o <path>] [--session <name>] <files>` はレポートを書きます（ファイルがなければ `cobaltite-coverage.json`）：
  - `text`（既定）：各ファイルの行、分岐、関数。
  - `lcov`：`SF`、`FN`/`FNDA`、`BRDA`、`DA`、`LF`/`LH`、`BRF`/`BRH`、`end_of_record`。LCOV を表示する VS Code などのエディタ用です。
  - `jacoco`：JaCoCo の XML（`report.dtd`）。`line nr mi ci mb cb` とカウンタがあります。
  - `cobertura`：Cobertura の XML（`coverage-04.dtd`）。`condition-coverage` があります。
  - `html`：`index.html` とファイルごとのページをディレクトリに書きます。ソースの各行を `hit`、`miss`、`na`（文なし）で示し、行の後ろに分岐を出します。

行に文が 1 つでも実行されていれば、その行はカバーです。文が一度も実行されていない分岐は未実行（LCOV では `-`）です。関数は節と段落です。copybook の行は copybook の下に報告します。テスト：apps/cobaltite-cli/tests/coverage.rs の `agent_sessions_merge_and_reports`。


これらのコマンドも、`run` も、コンパイルしたプログラムも、カバレッジのものでないファイルは上書きしない：[上書きするファイル](../using/written-files.md)。

## コンパイルしたプログラム

`cobaltite compile --coverage` は、gcc の `--coverage` のように、文、手続き、分岐、そして条件（C2）と MC/DC の計数をコンパイルしたプログラムに入れます。プログラムを `COBALTITE_COVERAGE` を設定して実行すると（`destfile`、`append`、`sessionid`、`%p`、`%t` は `run` と同じ）、ランタイムが同じ JSON ファイルを同じ ID、位置、hash で書き、`run --coverage` と同じようにファイルに足し込みます。`cobaltite coverage merge` と `report` は `run` のファイルもコンパイルしたプログラムのファイルも同じに扱います。テスト：apps/cobaltite-cli/tests/coverage.rs の `compiled_program_counts_into_the_same_file`。

## Java

JaCoCo は翻訳した Java を数えます。`cobaltite coverage jacoco` はそのレポートを COBOL に対応づけ、`run --coverage` と同じファイルに書きます。

- `cobaltite java --classes -o <folder>` は翻訳した Java を javac でコンパイルし、各クラスに JSR-45 の SMAP（`SourceDebugExtension`）を付けます。COBOL の各行とそのために書いた Java の行をデバッガのために持ち、ベンダーセクション `cobaltite` には Java の各行の文の位置 `file:line:column` を持ちます。`cobaltite test --java` もテストスイートのクラスに付けます。
- JaCoCo（0.8.16）は SMAP を読みません。レポートは Java のファイルと行を示します。
- `cobaltite coverage jacoco <report.xml> <classes> [--record <file>] [-o <file>] [options] <sources>` は JaCoCo の XML レポート（`java -jar jacococli.jar report <exec> --classfiles <classes> --xml <report.xml>`）とクラスの SMAP を読み、プログラムの手続き、文、分岐をファイル（`-o` がなければ `cobaltite-coverage.json`）に加えます。id、位置、ハッシュは `run` と同じです。ソースとオプションは `cobaltite java` に与えたものです。
- JaCoCo は実行したかどうかを示し、回数は示しません。計数は 1 か 0 です。条件（C2）と MC/DC は JaCoCo のレポートになく、ファイルにも decisions はありません。

### 記録を付けて実行する

**JaCoCo がカバーしていない行も、実行されていることがあります。** `STOP RUN`、呼ばれたプログラムの `GOBACK`、実行時エラーは、例外で翻訳後のプログラムを抜けます。JaCoCo は例外が抜けた行をカバーしたとみなしません。実行がその中で終わった `PERFORM` や `CALL` と、そのすぐ前にあるものです。指定すれば、Java のランタイムがこれらの行を書き出します：

1. 実行に、JaCoCo のエージェントとともにプロパティ `-Dcobaltite.record=<file>` を付けます。JaCoCo が自分のファイルに足すのと同じく、実行ごとにファイルに足します。
2. そのファイルをコマンドに渡します：`coverage jacoco … --record <file>`。
3. `.java` ファイルは、`cobaltite java --classes` が書いたまま、クラスの横に置いておきます。

記録がなければ、カバーされたものだけを示します。**それ以外はすべて不明**で、ファイルに入れません。

影響を受けるのは次のとおりです：

- `--record` なしで `coverage jacoco` を呼ぶスクリプト：ファイルに 0 がなくなります。プロパティとオプションを加えてください。
- そのファイルの割合を読む人：割合は分かっているものについてのものです。`run --coverage` はすべてを正確に数えます。
- プログラムに影響はありません。プロパティがなければ、ランタイムは何もしません。

次のプログラムは 2 つ目の `PERFORM` の中で終わります：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. ends.
PROCEDURE DIVISION.
MAIN.
    PERFORM SAVES.
    PERFORM LEAVES.
    DISPLAY "never".
SAVES.
    DISPLAY "saved".
LEAVES.
    DISPLAY "bye".
    STOP RUN.
UNUSED.
    DISPLAY "unused".
```

```sh
cobaltite java --free-format --classes -o classes ends.cbl
java -Dcobaltite.record=ends.record -javaagent:jacocoagent.jar=destfile=ends.exec -cp classes Ends
java -jar jacococli.jar report ends.exec --classfiles classes --xml ends.xml
cobaltite coverage jacoco ends.xml classes --record ends.record -o ends.json --free-format ends.cbl
```

最後のコマンドは、分からないものを標準エラーに示します：

```text
ENDS: not known: 1 statement. An exception left their paragraph.
```

| | `run --coverage` | `--record` あり | なし |
| --- | --- | --- | --- |
| `PERFORM SAVES` | 1 | 1 | 1 |
| `PERFORM LEAVES` | 1 | 1 | 不明 |
| `DISPLAY "never"` | 0 | 不明 | 不明 |
| `UNUSED` とその `DISPLAY` | 0 | 0 | 不明 |

`--record ends.record` がなければ、メッセージは次のとおりです：

```text
ENDS: not known: 3 statements, 1 section or paragraph. The report does not tell what an exception left. Run it with -Dcobaltite.record=<file> beside the agent of JaCoCo, and give --record <file>.
```

### 何を示すか

| | 1 | 0 |
| --- | --- | --- |
| 文 | その行のどれか、またはその句（`UNTIL`、`VARYING`、`WHEN`、`SORT` のファイル）の行がカバーされているか記録にある。または中の文が実行済み | どれもなく、その段落を例外が抜けていない |
| `IF` と `EVALUATE` の辺 | その先の文が実行済み、またはほかの辺を通ったはずがない | その先の最初の文が未実行、または `IF`、`EVALUATE` が未実行 |
| ほかの文の辺 | その先の文が実行済み。`TEST AFTER` のときは除く | その文が未実行 |
| 段落 | 中の文が実行済み | 最初の文が未実行 |
| 節 | 最初の段落より前の文が実行済み、またはその節の `PERFORM` か `GO TO` が実行済み | 中のどれも未実行 |

それ以外はすべて不明です：

- 例外が抜けた段落のほかの行。上の `DISPLAY "never"` など。
- Java のコードがない文。`CONTINUE` や、プログラムの終わりの `STOP RUN` など。
- `true` も通ったときの、`ELSE` のない `IF` の `false`。`READ` やループの、自分の行がない辺。
- 複数のプログラムが複写する、または一つのプログラムが何度も複写する copybook。行はどの複写かを示しません。
- `ENTRY` 文のある段落と、中の段落だけが実行された節。
- `cobaltite test --java` のスイートでは、カバーされていないものすべて。このコマンドは `.java` ファイルを残さず、エージェントの `classdumpdir` が残すのはクラスだけです。

### 記録が使えないとき

カバーされていないものはすべて不明になります。メッセージは、どの実行かと、どうすればよいかを示します：

| その実行 | どうするか |
| --- | --- |
| 記録がない | プロパティを付けて実行する。古い cobaltite のランタイムはこれを知らないので、プログラムを翻訳し直す。その後 `jacoco.exec` と記録を作り直す |
| 自分の `main` やテストフレームワークから始めた | プログラム自身のクラスで始める |
| プログラムの実行中に外から終わらせた | 自分で終わらせる |
| 1024 段より深い呼び出しの中でエラーになった | `-XX:MaxJavaStackTraceDepth=1000000` |
| Java がトレースを付けないエラーになった | `-XX:-OmitStackTraceInFastThrow`。`-XX:-StackTraceInThrowable` は付けない |
| JVM のスタックかメモリを使い切った | `cobaltite run --coverage` で数える |
| JaCoCo が終わりに一度だけ書いたのではない | `-javaagent` と `output=file` で実行する。`jmx=true` は付けず、前もって計装したクラスも使わない |
| 別の実行と同じ `sessionid` を持つ | それぞれ別のものにするか、付けない |
| クラスを測定しなかった、または別のテキストのクラスを実行した | そのクラスを測定し、翻訳のたびに `jacoco.exec` と記録を作り直す。ほかのクラスは示します |

レポートの `--classfiles` には、`coverage jacoco` に渡すのと同じフォルダを指定してください。別のビルドのクラスでは、JaCoCo はすべてをカバーされていないとし、コマンドはそれに気づけません。

テスト：apps/cobaltite-cli/tests/coverage.rs の `java_classes_carry_the_cobol_lines` と `jacoco_report_maps_to_the_cobol`（同じプログラムをインタプリタと JaCoCo のエージェント付きの Java で動かし、文ごとに比べる）、および `jacoco_report_maps_phrases_to_their_statements` と `jacoco_report_tells_nothing_false_of_loops_in_copybooks`。さらに、この例とすべてのテストのプログラムを含む apps/cobaltite-cli/tests/jacoco.rs のテスト。最初のもの以外には `JACOCO_LIB` か `~/jacoco/lib` に JaCoCo の `jacocoagent.jar` と `jacococli.jar` が必要です。

## 単体テスト

`cobaltite test --coverage[=<file>]` または `COBALTITE_COVERAGE` は、`run --coverage` が実行を数えるのと同じように Micro Focus Unit Testing Framework のテスト ケース（[mfunit.md](mfunit.md)）を数え、テスト ケースごとに別のセッションに入れます。ここでのカバレッジは Cobaltite 独自の機能で、MFUnit のページには書かれていません。

- 各テスト ケースは自分のプロセスにいるかのように実行します（`-process:separate`、`-isolate:true`、GUID-E3D17BF8）。プログラム、セットアップ、テスト ケース、ティアダウン（GUID-E6B7EBE0）をまとめて数え、テスト ケースが終わったときに計数をファイルに足します。失敗やエラーのときも同じです。
- セッション名はテスト ケースの名前（`MFUT_One`）で、`COBALTITE_COVERAGE` に `sessionid` があれば `<sessionid>/<テスト ケース>` です。`cobaltite coverage report --session MFUT_One` で一つのテスト ケースが実行したものを示し、`--session` がなければレポートはすべてを合計します。
- `destfile` と `append` は `run` と同じです。`append=false` のときは、その実行の最初のテスト ケースでファイルを作り直し、残りはそこに足します。`COBALTITE_COVERAGE` はオプションをコンマで区切るので、ファイル名にコンマは使えません。
- `--compiled` のときは、スイートを計数付きでコンパイルし（`compile --coverage` と同じ）、各テスト ケースのランタイムが同じファイルに計数を足します。ID、位置、ハッシュ、セッションはインタープリターと同じです。このとき `%p` は各テスト ケースのプロセス ID です。プロセスがシグナルで終わったテスト ケース（クラッシュや `kill`）は計数を書きません。ランタイムは実行の終わりに、実行時エラーの後も計数を書きますが、シグナルはその前にプロセスを終わらせます。
- 32 で拒否するもの：`--java` と一緒の `--coverage` または `COBALTITE_COVERAGE`（Java では JaCoCo が数えます。[Java](#java) を参照）と、`run` 用の `output=tcpserver`。

テスト：apps/cobaltite-cli/tests/unit_test.rs の `test_cases_count_coverage`。

## 実行中のダンプ

`cobaltite run` では、長時間動くプログラムが、JaCoCo のエージェントの `output=tcpserver` と同じく、実行中に計数を出せます。`COBALTITE_COVERAGE=destfile=...,output=tcpserver[,address=host:port]` とすると待ち受け、アドレスがなければ `127.0.0.1:6300` です。`cobaltite coverage dump [--reset] [--address host:port] [-o <file>]` がそのソケットから計数を取り、`cobaltite-coverage-dump.json` か `-o` のファイルに書きます。`--reset` を付けるとプログラムは 0 から数え直すので、テストの各段を別々に測れます。実行の終わりに書くファイルには、最後に 0 にした後の計数が入ります。そのアドレスで待ち受けられないとき（ほかのプログラムが使っているときなど）は、プログラムが始まる前に 2 で終わり、メッセージにそのアドレスを示します。`coverage dump` が答えを待つのは最大 60 秒です。テスト：apps/cobaltite-cli/tests/coverage.rs の `dump_and_reset_while_running` と `tcpserver_which_cannot_listen`。
## ファイル

JSON で、JSON 出力と CFG/DFD エクスポートが共有する ID と位置の書き方を使います（docs/ai/graph-export/README.md、「Ids」と「Positions」）：

- `programs`：各プログラムの `id`（`program:SHOP`、`program:OUTER/INNER`。名前はグラフと同じ、[プログラムの名前](../ai/graph-export/README.md#プログラムの名前)を参照）、`file`、`hash`（`COPY` と `REPLACE` の後のテキストの SHA-256）。`--project` を付けると、プロジェクトの別のファイルにも同じ id のプログラムがあるプログラムは、グラフと同じく `program:SHOP@src/shop.cbl` になる。そのためにプロジェクトのすべてのプログラムファイルを解析して名前を得る。
- `procedures`：`id`（`section:SHOP/MAIN`、`paragraph:SHOP/MAIN/FIRST-PARA`、どの節にも属さない段落は `paragraph:SHOP//PARA`）、`position`、`count`。
- `statements`：`id`（`statement:SHOP/MAIN/FIRST-PARA#1`、最初の段落より前は `statement:SHOP//#1`、節の最初の段落より前は `statement:SHOP/MAIN/#1`、段落ごとに 1 から、入れ子の文はテキストの順）、`kind`、`position`、`count`。ID はグラフの同じ文の ID なので、両者を ID で結合できます。プログラムが何度も複写する copybook の文は一つだけで、ID は最初の複写のもの、数はすべての複写の合計です。
- `branches`：`statement`、`case`、`position`、`count`。
- `decisions`：`statement`、`position`、`conditions`（それぞれ `position`、`within`、`true`、`false`、`not_evaluated`、`mcdc`）、`vectors`（`values` は `TF-` の形、`outcome`、`count`）。ベクトルごとに足します。

位置は `{file, line, column, copy}` です。ファイルは現在のフォルダからの相対パスで `/` 区切り、行と列は 1 から、`copy` はそのテキストを取り込んだ文（`COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE`）で、いちばん外側が先です。copybook の文は copybook をファイルとします。

実行の数は、ファイル中の同じプログラムの数に足されます。id、ファイル、hash が同じで、テキストを取り込んだ文も同じものです。ソースが変わったプログラムは hash が違うので、古いものと並べて残します。それぞれの数は、ID と位置が同じものに足します。`coverage jacoco` のファイルのように、一方のファイルに一部がないときも同じです。

ファイルは ID と位置の形式を記録しません。別の ID や位置を使う古い版の数は新しいものの横に残るので、新しいファイルから始め、`--coverage` でコンパイルしたプログラムはコンパイルし直してください。古い版でコンパイルしたプログラムはその版の規則で数を足すので、今のファイルでは同じ位置を 2 回書くことがあります。ID が違うのは次のものです：

- メソッド（[プログラムの名前](../ai/graph-export/README.md#プログラムの名前)、形式 19）。
- `AT END` のある `SEARCH` の中とその後の文。古い版では `WHEN` の番号が `AT END` より前でした。
- 句とその `NOT` の句の両方を次の順に書いた文の中とその後の文：
  - `CALL` と `INVOKE`：`ON EXCEPTION` が `NOT ON EXCEPTION` より前。
  - ほかのすべての文：`NOT` の句が前。たとえば `READ` で `NOT AT END` が `AT END` より前、`STRING` で `NOT ON OVERFLOW` が `ON OVERFLOW` より前。
- 宣言部分の節の最初の段落より前の文。今は `USE` が最初の文です。
- 節の最初の段落より前の文。古い版では `statement:SHOP/MAIN#1` で、`#` の前に `/` がありません。
- 一つの段落で同じ copybook を 2 回目に複写した後の文。

`copy` が違うのは、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE`（注記行の `++INCLUDE` も含む）が取り込んだテキストです。古い版は `copy` を示さないか、同じファイルの `COPY` を示しました。

グラフの ID はどちらの版でも同じです。

テスト：apps/cobaltite-cli/tests/coverage.rs の `ids_are_those_of_the_graph`、`counts_are_added_by_their_statements`、`counts_of_an_older_file`、apps/cobaltite-cli/tests/three_ways.rs の `ids_of_coverage_are_those_of_the_graph`（すべてのテストのプログラムを使います）。
