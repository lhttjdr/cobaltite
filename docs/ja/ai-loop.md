# AI 開発ループ：サンプル プロジェクトでの演習

[English](../ai-loop.md) · [简体中文](../zh/ai-loop.md) · 日本語

AI が COBOL を開発するとき、`cobaltite` をフィードバックに使う。コードを直してから `check --json` と `lint --json`
で問題を読み、`format` でレイアウトを整え、`run --json` と `test --json` で結果を見て、カバレッジで実行されたものを確かめ、
`analyze` でデータベースのグラフを得る。このページは、架空のプロジェクト Harbor Books でこのループを、AI による 1 回の
変更の流れとして演習した記録である。プロジェクト、生成器、演習スクリプトは
[tools/ai-loop](../../tools/ai-loop/README.md) にあり、下の数値は
[tools/ai-loop/report/report.json](../../tools/ai-loop/report/report.json) のもの（main b1cb59001、デバッグ ビルド）である。

**結論。** ループのどの操作もサンプルで端から端まで動いた。変更のたびに AI は、終了コード、解析できる JSON、ID・位置・
COPY チェーンのそろった診断、COPY チェーンの付いた位置を持つカバレッジ（インタープリター、コンパイルしたプログラム、
JaCoCo による Java）、変わったユニットだけを書く増分の上位レイヤー（プログラムを変えて 24 中 1 ユニット、copybook を
変えて 7、プログラムの削除と追加でそれぞれ 2）を得る。コンパイルしたプログラムはインタープリターとまったく同じ数を、決定も
含めて数える。デバッグ ビルドで 1 フェーズは 22 から 27 秒、3 スイートの Java と JaCoCo のレポート（11 から 14 秒）を除けば
11 から 13 秒。演習で見つかった欠陥はすべて直り、JaCoCo の制限が 1 つ残る。

| 内容 | 担当 | 状態 |
|---|---|---|
| copybook 内の lowering エラー（`run.program.not-executable`）の `run --json`、`test --json` に `copy` がなかった | json 出力 | 本ブランチで修正：`cobaltite-ir` が copybook の行から COPY チェーンを付ける（6dd5fcab0） |
| `tools/arcadedb.sh` が ArcadeDB 26.12.1 を `arcadedb.server.restoreImportAllowLocalUrls` なしで起動し、`file://` URL の取り込みが HTTP 403 で失敗した | analyze（8a） | 本ブランチの `tools/arcadedb.sh` で修正（1fa4e5ca1）。`graph.rs` の無視されていた ArcadeDB テスト 2 本が通る |
| 基底レイヤーに `Copybook` 頂点も `COPIES` 辺もなかった。docs/graph-export.md には両方ある | analyze（8a） | main で修正（バッチ 140）：`Copybook` 頂点 10、`COPIES` 辺 28 |
| ファイルと表の辺のラベルが `READs`、`WRITEs` で、文書の `READS`、`WRITES` と違った | analyze（8a） | main で修正（バッチ 140） |
| MFUnit のルーチン `MFU_ASSERT_FAIL_Z` の呼び出しで `source` のない、`analysed: false` の `Program` ができた | analyze（8a） | main で修正（バッチ 140）：`Routine` 頂点、`kind: "unit-test"` |
| フォルダーにプログラムを追加または削除すると、`analyze --base` が copybook をコピーするそのフォルダーの全ユニットを計算し直した（変わっていない 8 ユニットが毎回）。key が copybook を探すフォルダーの全ファイルをハッシュしたため | analyze（8a） | main で修正（バッチ 140）：変わったユニットだけ |
| `format --project .` が拒否された：`--project is only for check, lint, run, ir, sql, java, compile, export, find and analyze` | formatter（8f） | main で修正（バッチ 138）。演習は `--project .` で整える |
| バッチ 133 の新しい規則 `lint.sql.unchecked` が SQL プログラムに 7 件の警告を出した | サンプル | 修正：SQL プログラムに `WHENEVER SQLERROR GO TO SQL-ERROR` を追加（be35cece8） |
| Java の JaCoCo レポートは `Ord002.java` などを挙げ、COBOL のファイルを挙げない。JaCoCo はクラスにある SMAP（JSR-45）を読まない | カバレッジ（ea） | JaCoCo の制限。todo に記載：SMAP で JaCoCo のデータを COBOL の行に戻す |
| Java で、値を設定していない（`VALUE` のない）COMP-3 項目を呼ばれたプログラムが `MOVE` や `COMPUTE` で書くと、テスト ケースが `0x2020202020 is not a packed number` で終わった。インタープリターとコンパイルしたプログラムは実行できた | Java（ea） | main で修正（バッチ 141）。サンプルは今もパック項目に `VALUE 0` を付け、レコードを `INITIALIZE` する（d636f018d） |

## サンプル プロジェクト

Harbor Books は Micro Focus の注文バッチである。24 プログラム、9 copybook、行順ファイルの注文 6 件、テスト ケース 10 件の
MFUnit テスト スイート 3 本、SQL の答えを持つ入力記述がある。ベンダーのコードは使っていない。`cobaltite.toml` で方言 MF、
固定書式、Pro*COBOL プリコンパイラ、copybook のフォルダーを設定し、`[lint]` の規則を 2 つ（暗黙のスコープ終わりの
スタイルと、共有パラメーター copybook の未参照項目）を切っている。

| 場所 | 内容 |
|---|---|
| `src/batch/` | ORD001 主プログラム：`data/orders.dat` を読み、検証（ORD002、ORD007）、価格（ORD003、ORD009）、合計（ORD008、ORD010、UTIL002）、割引（ORD004、UTIL001）、在庫（ORD005、SQL002）を行い、Pro*COBOL で顧客、注文ヘッダー、明細、監査を書き（SQL001、SQL003、SQL004、SQL005）、レポートを書く（ORD011、ORD006、UTIL003、UTIL004） |
| `src/common/` | UTIL001 から UTIL005：割引、税、金額テキスト、理由テキスト、チェック ディジット |
| `src/sql/` | SQL001 から SQL005：Pro*COBOL。`EXEC SQL INCLUDE SQLCA` と `WHENEVER SQLERROR GO TO SQL-ERROR` があり、`SELECT INTO`、`UPDATE`、`INSERT`、カーソルの `DECLARE`/`OPEN`/`FETCH`/`CLOSE`、監査の挿入を行う |
| `src/tests/` | TESTMATH（4 ケース）、TESTFMT（3）、TESTORD（3）：バッチ プログラムを呼ぶ MFUnit の入口点 |
| `copy/` | ORDHEAD、ORDLINE、CUSREC、CONST、ERRS、LKAREA（CALL の引数）、MSGFMT と TAXRATE（`COPY REPLACING ==:PFX:==`、`==:P:==` のテンプレート）、FOOTER（ORD001 が手続き部にコピーする段落） |
| `input/ORD001.toml` | 実行のファイルと SQL の答え：`SELECT` ごとに 1 件、`OPEN` ごとに行 |
| `data/orders.dat` | 注文 6 件、各 80 桁。5 件は受け付け、1 件は扱わない州 |

生成したプロジェクトに `cobaltite run --json` を実行すると、`end` は `returned`、終了コード 0、出力は
`ORDERS 006 REJECTED 001` とカーソルの行、位置のない情報が 1 件（`run.rules.assumed`、`run.byte-order`。docs/json.md の
とおり）、SQL の要約は `"sql": {"executed": 51, "codes": [{"sqlcode": 0, "count": 46}, {"sqlcode": 1403, "count": 5}],
"last_error": null}` となる。1403 の 5 件はカーソルの終わりである。

## 演習

`tools/ai-loop/drill.py` はプロジェクトを生成し、7 フェーズを実行する。各フェーズは AI がするように 1 つ変更してから、
次の順に実行する。

1. `cobaltite check --json --project . <sources>`
2. `cobaltite lint --json --project . <sources>`
3. `cobaltite format --project . --check <sources>`。変わるファイルがあれば `format`、そのあと再度 `--check`
4. `COBALTITE_COVERAGE=destfile=...,append=false,sessionid=...` を付けた
   `cobaltite run --json --project . --input input/ORD001.toml <sources>`、続いて `cobaltite coverage report` を
   text、LCOV、JaCoCo XML、Cobertura の 4 形式
5. 3 本のテスト スイートそれぞれに `cobaltite test --json --project . -report:noprintfile <suite> <呼ぶプログラム>`
6. 全プログラムを `cobaltite compile --project . --coverage` し、`COBALTITE_INPUT=input/ORD001.toml` と
   `COBALTITE_COVERAGE` を付けて実行。その数を `run` の数と比べる
7. 各スイートを JaCoCo のエージェント付きで `cobaltite test --java --json`
   （`JAVA_TOOL_OPTIONS=-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=...,classdumpdir=...`）、
   実行したクラスに `java -jar org.jacoco.cli-0.8.16-nodeps.jar report`
8. `cobaltite analyze --project . -o <dir>`、前のフェーズがあれば `analyze --base <前>/manifest.json`
9. ArcadeDB：最初のフェーズで `tools/arcadedb.sh`、`IMPORT DATABASE`、`schema.sql`、10 本のクエリ。他のフェーズは
   上位レイヤーの `apply.sql` を実行し、変更を示すクエリ

各ステップで、終了コード、時間、JSON が解析できるか、診断の ID・重大度・位置、すべての位置に `file`、`line`、`column`、
`copy` があるか（グラフは空の `copy` を省く）、copybook の診断の数と COPY チェーンが空でないものの数、カバレッジの数、グラフの頂点と辺、上位レイヤーが
書いたユニット、クエリの行を記録する。

### フェーズ

| フェーズ | 変更（AI が書いたとおりに書き、`format` で整える） | check | lint | format | run | test | コンパイル | Java | analyze |
|---|---|---|---|---|---|---|---|---|---|
| initial | 生成したまま | 0 | 0 | 24 件が変わる、整える | 0 | 3 スイート合格 | 0、数が同じ | 3 スイート合格 | 0 |
| change-program | ORD010：300.00 以上は送料無料 | 0 | 0 | 0 | 0 | 合格 | 0、同じ | 合格 | 0 |
| change-copybook | ORDHEAD：ORD-CLASS のあとに `05 ORD-PRIORITY` | 0 | 0 | 0 | 0 | 合格 | 0、同じ | 合格 | 0 |
| delete-program | ORD009 を削除。ORD003 は呼ばない。TESTORD の期待を 75.00 に | 0 | 0 | 0 | 0 | 合格 | 0、同じ | 合格 | 0 |
| add-program | 新規 ORD012 SURCHARGE（優先 R は 5.00 増）。ORD001 が優先度を読み呼ぶ。注文 2 を優先に（レポートは $71.75 から $76.75 に） | 0 | 0 | 2 件が変わる（ORD001、ORD012）、整える | 0 | 合格 | 0、同じ | 合格 | 0 |
| mistake-in-copybook | ORDLINE：`PIC 9(3` でピリオドなし | 1 | 1 | 0 | 1、`not-run` | TESTMATH、TESTFMT 合格、TESTORD 36 | コンパイル 1 | TESTMATH、TESTFMT 合格、TESTORD 36 | 0 |
| fixed | ORDLINE を `PIC 9(3).` に戻す | 0 | 0 | 0 | 0 | 合格 | 0、同じ | 合格 | 0 |

`format --check` は AI が整えていないファイルを並べる（最初 24 件、add-program で 2 件）。`format` で書き換えたあとの
`--check` は 0 で、冪等性も示す。

### 時間

EC2 のビルド マシン（c7a.32xlarge）のデバッグ ビルド、単位は秒。コマンドの初回はバイナリをディスクから読む時間も含む。

| ステップ | 時間 |
|---|---|
| `check --json` | 1.88 から 2.03 |
| `lint --json` | 1.91 から 2.00 |
| `format --project . --check` | 0.74 から 0.75 |
| `format --project .`（その場で） | 0.75 |
| `COBALTITE_COVERAGE` 付きの `run --json` | 0.76 から 0.78 |
| `coverage report`、各形式 | 0.006 |
| `test --json`、スイート 1 本 | 0.57 から 0.62 |
| `compile --coverage`（24 プログラムすべて、clang で） | 1.90 から 2.00（拒否するときは 0.76） |
| コンパイルしたプログラム、`COBALTITE_COVERAGE` 付き | 0.008 から 0.009 |
| JaCoCo のエージェント付きの `test --java --json`、スイート 1 本 | 3.78 から 4.98 |
| `org.jacoco.cli report`、スイート 1 本 | 0.81 から 0.86 |
| `analyze`（全体：24 ユニット、3488 行） | 0.60 から 0.63 |
| `analyze --base`（前のフェーズからの上位レイヤー） | 0.60 から 0.62 |
| `IMPORT DATABASE`（基底） | 0.27 |
| `schema.sql`（165 文） | 0.79 |
| 上位レイヤーの `apply.sql` | 0.14 から 2.34 |
| ArcadeDB のクエリ 1 本 | 0.001 から 0.004 |
| 1 フェーズ | 22.4 から 27.3 |
| 7 フェーズ全体 | 180.8 |

ArcadeDB の起動は、設定付きのコンテナーがすでに動いていれば 0.07 秒。`apply.sql` の時間は上位レイヤーの大きさに従う。
プログラム 1 件なら 90 文（0.14 秒）、削除なら 458 文（0.61 秒）、6 から 7 ユニットなら 1666 から 1805 文（1.8 から 2.3 秒）。
main d21cfeaf8 での以前の実行では、ビルド マシンが他のセッションの測定で忙しく（負荷 18）、取り込みに 3.3 秒、`schema.sql`
に 42.7 秒かかった。単独では 0.27 秒と 0.79 秒である。

### 診断：位置、ID、COPY チェーン

- 誤りを入れたフェーズの `check --json` は診断 15 件、終了コード 1。`check.data.picture` が 6 件、
  `check.layout.length` が 6 件、`check.names.undefined` が 3 件。12 件は `copy/ORDLINE.cpy` にあり、12 件とも `copy`
  がある（コピーする各プログラムの COPY 文、たとえば `ORD001.cbl` の行と桁）。15 件の位置はすべて相対パスと 1 始まりの
  行・桁を持ち、ID はすべて `check.<group>.<name>` の形。
- `lint --json` は同じ 15 件を同じ ID・位置で返す（`check` の誤りは `lint` にも付く）。終了コード 1、`command` は `"lint"`。
- `run --json` は `end: "not-run"`、終了コード 1、`run.program.not-executable` が 61 件。壊れた copybook をコピーする
  各プログラムの lowering エラーである。`cobaltite-ir` の修正前は、`copy/ORDLINE.cpy` にある 12 件に `copy` がなかった。
  今は 12 件ともチェーンがあり、プログラム内の 49 件は `copy: []`。同じ誤りは copybook をコピーするプログラムごとに 1 件ずつ出る。
- TESTORD の `test --json` は終了コード 36 で、診断 36 件の文書、テスト ケースなし。copybook の 6 件にチェーンがある。
  ORDLINE をコピーしない TESTMATH と TESTFMT は合格する。
- 他のフェーズでは `check` も `lint` も診断なし：プロジェクトは清潔。

### カバレッジ

主プログラムを `COBALTITE_COVERAGE` 付きで `run --json` すると、24 プログラム、384 文、96 分岐、54 決定（C2 の条件と
MC/DC のベクトルを含む）、11 手続きのファイルが書かれる。545 の位置すべてに `file`、`line`、`column`、`copy` があり、
ORD001 が手続き部にコピーした `copy/FOOTER.cpy` の 6 文すべてに COPY チェーンがある。`coverage report` の text、LCOV、
JaCoCo XML、Cobertura は各 6 ミリ秒。copybook の行は copybook として報告され、docs/coverage.md のとおり。

#### コンパイルしたプログラム

`cobaltite compile --project . --coverage --clang /usr/bin/clang --native-lib libcobaltite_native.a -o orders <全ソース>`
は 1.9 から 2.0 秒で 24 プログラムを 1 つのプログラムにする。`COBALTITE_INPUT=input/ORD001.toml` と
`COBALTITE_COVERAGE=destfile=...` を付けて実行すると、0.008 秒で `run` と同じレポートと出力を書く。コンパイルできた
フェーズではどれも、カバレッジ ファイルの ID、ハッシュ、文・分岐・手続きの数がインタープリターのものと同じである（演習は
プログラムごとに比べる）。インタープリターの 54 の決定も、その条件と MC/DC のベクトルとともにある。545 の位置すべてに
`file`、`line`、`column`、`copy` があり、`copy/FOOTER.cpy` の 6 つにはチェーンがある。copybook が壊れて
いると `compile` は終了コード 1 で拒否し、文の位置を示し、何も書かない。

#### Java

各スイートの `cobaltite test --java` を JaCoCo 0.8.16 のエージェント付きで実行した。JaCoCo は Maven Central から取り、
リポジトリーの SHA-1 を確かめた（エージェント `4325ec32eef129534b61041814d25ec88e3023ce`、コマンド ライン
`00718402b9bf534b3c8dceb66408b3c568907e64`）。ライセンスは Eclipse Public License 2.0。

    JAVA_TOOL_OPTIONS="-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=out/TESTMATH.exec,append=true,classdumpdir=out/TESTMATH-classes" \
      cobaltite test --java --json --project . -report:noprintfile src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl
    java -jar org.jacoco.cli-0.8.16-nodeps.jar report out/TESTMATH.exec --classfiles out/TESTMATH-classes \
      --sourcefiles . --xml out/TESTMATH.xml --csv out/TESTMATH.csv

- 3 スイートは Java でもインタープリターと同じく合格する（テスト ケース 4、3、3）。1 スイート 3.8 から 5.0 秒（javac と、
  テスト ケースごとの JVM）。
- `classdumpdir` は実行したクラスを残す。`test --java` は終わりにコンパイルしたフォルダーを消すが、JaCoCo のレポートには
  同じクラス ファイルが要る。スイートは実行時ライブラリーのクラス名が同じなので、スイートごとにレポートを作る。
- レポートはプログラムのクラスの行と分岐を数える。たとえば UTIL001 は 18 行中 14 行、3 分岐中 2 分岐、ORD007 は 43 行中 42 行。
- レポートは `Util001.java` などを挙げ、COBOL のファイルは挙げない。JaCoCo は `test --java` が各クラスに入れる JSR-45 の
  SMAP（`*S COBOL`、`+ 1 src/common/UTIL001.cbl`）を読まない。JaCoCo のデータから COBOL の行を報告することは未着手で、
  [todo.md](../todo.md#ai-loop-rehearsal-2026-12-20) にある。
- サンプルのパック項目の `VALUE 0` は、上の表の Java の欠陥のために入れた。バッチ 141 から、その欠陥の再現（`VALUE` の
  ないパック項目を呼ばれたプログラムが設定する）は Java でもインタープリターと同じく合格する。回避策を外したサンプルは
  実行していない。

### グラフと ArcadeDB

生成したプロジェクトの `analyze` はフォーマット 5 で書く。24 のバイナリーのユニット `units/<unit>.cgu.gz` と、3488 行の
`graph.ndjson` である。頂点は Program 24、Routine 1（`routine:MFU_ASSERT_FAIL_Z`、`kind: "unit-test"`）、Copybook 10
（`copy/` の 9 つと `<builtin>/mfunit/mfunit.cpy`、`builtin: true`）、Paragraph 11、Statement 384、BasicBlock 157、
DataItem 448、FileDescription 2、File 2、Table 5、Column 13。辺は CONTAINS 395、COPIES 28、HAS_BLOCK 157、FLOWS_TO 172、
PERFORMS 5、DEFINES 197、HAS_PART 253、REDEFINES 1、OVERLAPS 1、ASSIGNED_TO 2、HAS_RECORD 2、USES 510、REACHES 485、
READS 8、WRITES 10、CALLS 41、PASSES 164 で、合計 2431。位置を持つ頂点はすべて `file`、`line`、`column` を持ち、COPY
文があれば `copy` も持つ（空のリストは省く）。copybook の 208 頂点すべてにチェーンがある。存在しない頂点を指す辺はなく、
頂点は辺より前に来る。

基底レイヤーは、サーバー エンドポイントで `IMPORT DATABASE orders_drill file:///import/orders_drill.ndjson` により
ArcadeDB 26.12.1 に入る（0.27 秒）。サーバーは `-Darcadedb.server.restoreImportAllowLocalUrls=true` で起動して
いる必要があり、`tools/arcadedb.sh` は今それを設定する。設定なしではサーバーは `file://` URL を拒否する（HTTP 403、
`RestoreImportUrlNotAllowedException`）。設定ありで graph.rs の無視されたテスト 2 本が通る。`schema.sql`（165 文）は
0.79 秒。基底の 10 本のクエリは各 0.001 から 0.004 秒。

| クエリ | 答え |
|---|---|
| プログラムの数 | 24 |
| ORD001 が呼ぶプログラム | ORD002、ORD003、ORD004、ORD005、ORD006、ORD008、ORD011、SQL001、SQL003、SQL004、SQL005 |
| UTIL002 を呼ぶユニット | `src/batch/ORD008.cbl`、`src/tests/TESTMATH.cbl` |
| CUSTOMER を読む文 | 1 |
| ORD001 の copybook | `copy/CONST.cpy`、`ERRS.cpy`、`FOOTER.cpy`、`LKAREA.cpy`、`ORDHEAD.cpy`、`ORDLINE.cpy` |
| ORD001 の case が `at-end` のブロック | 1 |
| ORD003 の LINE-AMOUNT を使う文 | `statement:ORD003//#2` |
| 表 | AUDIT_LOG、CUSTOMER、ORDER_HEADER、ORDER_LINE、STOCK |
| 出所のないプログラム | なし |
| 実行時システムのルーチン | `routine:MFU_ASSERT_FAIL_Z`、`unit-test` |

### 増分レイヤー：何を計算し直すか

`analyze --base <前のフェーズ>/manifest.json` は前のフェーズからの差分を測る。上位レイヤーはユニットを `changes.json` に
並べ、変わったユニットと追加したユニットだけに `units/<unit>.cgu.gz` を書く。演習は両者が一致することを確かめた。その
`apply.sql` は前のフェーズの上位レイヤーのあとに同じデータベースへ適用し、クエリが各変更を示した。

| フェーズ | `changed` | `added` | `removed` | 理由 | `analyze --base` |
|---|---|---|---|---|---|
| change-program | ORD010 | | | 変更したプログラム | 0.60 秒、1 ユニット |
| change-copybook | ORD001、ORD002、ORD003、ORD004、ORD008、ORD011、TESTORD | | | ORDHEAD をコピーする 7 ユニット | 0.62 秒、7 ユニット |
| delete-program | ORD003、TESTORD | | ORD009 | ORD003 と TESTORD の変更 | 0.60 秒、2 ユニット |
| add-program | ORD001 | ORD012 | | ORD001 の変更と新しいプログラム | 0.62 秒、2 ユニット |
| mistake-in-copybook | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | ORDLINE をコピーする 6 ユニット | 0.62 秒、6 ユニット |
| fixed | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | 同じ 6 ユニット | 0.60 秒、6 ユニット |

つまり、プログラムを変えるとそれだけ、copybook を変えるとコピーするユニットだけ、プログラムを追加または削除すると一緒に
変わったユニットだけを計算し直す。以前の演習でフォルダーの一覧が変わったために計算し直された `src/batch` の他の 8 ユニットは、
今は変わらない。上位レイヤーの manifest は基底のものを含めプロジェクトの全ユニットを並べ、`units/` には書いたユニットだけが入る。

ArcadeDB の上位レイヤーも同じく動いた。`apply.sql` のあと、ORD010 の IF のテキストは `300.00`、ORD001 には
`data:ORD001/ORD-HEADER.ORD-PRIORITY` があり、ORD009 がないときのプログラム数は 23、追加のあとは `program:ORD012` が
あり、プログラム数は 24 に戻った。

### テスト ランナーが求めるソース

`cobaltite test` は 1 つ目のソースをテスト スイート、後ろのソースをそれが呼ぶプログラムとする。他のテスト スイートも
渡すと終了コード 42 になる：`not supported: MFUT_MoneyText in TESTFMT, which is not the first program, the test suite; no
page tells whether the runner looks in other programs`。すべてのテストを走らせる AI は、スイートごとに呼ぶプログラムを
渡す。

## 再実行

```sh
python3 tools/ai-loop/gen.py --check
cargo build --locked -p cobaltite-cli -p cobaltite-native
python3 tools/ai-loop/drill.py --binary target/debug/cobaltite --jacoco <JaCoCo の jar のフォルダー> \
  --work /tmp/ai-loop-drill --report tools/ai-loop/report
```

演習には Python 3、ArcadeDB には sudo 付きの Docker（`--no-arcadedb` で省ける）、`compile --coverage` には clang と
バイナリーの横の `libcobaltite_native.a`（`--clang`、`--native-lib`）、Java のカバレッジには javac、java と、
`org.jacoco.agent-<v>-runtime.jar` と `org.jacoco.cli-<v>-nodeps.jar` のある `--jacoco` のフォルダーが要る。
ツールのないステップは省いたと記録する。
