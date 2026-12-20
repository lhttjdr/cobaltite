# AI 開発ループ：サンプル プロジェクトでの演習

[English](../ai-loop.md) · [简体中文](../zh/ai-loop.md) · 日本語

AI が COBOL を開発するとき、`cobaltite` をフィードバックに使う。コードを直してから `check --json` と `lint --json`
で問題を読み、`format` でレイアウトを整え、`run --json` と `test --json` で結果を見て、カバレッジで実行されたものを確かめ、
`analyze` でデータベースのグラフを得る。このページは、架空のプロジェクト Harbor Books でこのループを、AI による 1 回の
変更の流れとして演習した記録である。プロジェクト、生成器、演習スクリプトは
[tools/ai-loop](../../tools/ai-loop/README.md) にあり、下の数値は
[tools/ai-loop/report/report.json](../../tools/ai-loop/report/report.json) のもの（main 076a6e8ea、デバッグ ビルド）である。

**結論。** ループのどの操作もサンプルで端から端まで動いた。変更のたびに AI は、終了コード、解析できる JSON、ID・位置・
COPY チェーンのそろった診断、COPY チェーンの付いた位置を持つカバレッジ（インタープリター、コンパイルしたプログラム、
JaCoCo による Java と、それを `cobaltite coverage jacoco` で COBOL の行に戻したもの）、変わったユニットだけを書く増分の
上位レイヤー（プログラムを変えて 24 中 1 ユニット、copybook を変えて 7、プログラムの削除と追加でそれぞれ 2）を得る。
コンパイルしたプログラムはインタープリターとまったく同じ数を、決定も含めて数える。グラフの DataItem の `offset` と
`length` は、どのフェーズでもすべての項目で `cobaltite layout` と一致する。Java で動かしたバッチの JaCoCo レポートを
`coverage jacoco` で写したものは、挙げているすべての文・手続き・分岐で `run --coverage` の数と同じである（生成した
プロジェクトで文 267、手続き 10、分岐 54、違いなし）。1 つだけ実行済みの段落が抜け落ちており、これは演習で見つかった
（下の表の最後の行）。デバッグ ビルドで 1 フェーズは 24 から 44 秒（ビルド マシンが他のセッションで忙しかった）、
Java の実行（1 フェーズの 12 から 29 秒）を除けば 11 から 15 秒。演習で次の欠陥が見つかった。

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
| Java の JaCoCo レポートは `Ord002.java` などを挙げ、COBOL のファイルを挙げなかった。JaCoCo はクラスにある SMAP（JSR-45）を読まない | カバレッジ（ea） | main で修正（バッチ 143）：`cobaltite coverage jacoco` が SMAP で JaCoCo の XML レポートを COBOL の行に戻す。JaCoCo 自身のレポートは今も Java のファイルを挙げる |
| Java で、値を設定していない（`VALUE` のない）COMP-3 項目を呼ばれたプログラムが `MOVE` や `COMPUTE` で書くと、テスト ケースが `0x2020202020 is not a packed number` で終わった。インタープリターとコンパイルしたプログラムは実行できた | Java（ea） | main で修正（バッチ 141）。サンプルは今もパック項目に `VALUE 0` を付け、レコードを `INITIALIZE` する（d636f018d） |
| `cobaltite coverage jacoco` が実行済みの段落を落とす。段落の入口のブロックに、その Java コードを持つ位置がない場合（`PERFORM VARYING` で始まる段落では、ループ変数の初期化の位置が文ではなく `VARYING` 句にある） | カバレッジ/Java（52） | 未修正、[todo.md](../todo.md#ai-loop-rehearsal-2026-12-20) に記載：`paragraph:ORD005//CHECK-ONE`（`run --coverage` の数 10）が写したファイルにない。その文はすべてある |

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
   実行したクラスに `java -jar org.jacoco.cli-0.8.16-nodeps.jar report`、続いて
   `cobaltite coverage jacoco <report.xml> <classes> -o <file> --project . <suite> <呼ぶプログラム>` で
   JaCoCo のレポートを COBOL の行に戻す
8. バッチを Java で動かす：テスト スイートでない 21 プログラムを `cobaltite java --project . --classes -o <dir>` で
   翻訳し、プログラムを JaCoCo のエージェント、`[files]` を除いた入力記述（`COBALTITE_INPUT`）、Micro Focus が
   ファイルに読む環境変数 `dd_ORDERIN`・`dd_REPORTOUT` 付きで Java で実行する。次に `org.jacoco.cli report` と
   `cobaltite coverage jacoco <report.xml> <dir> -o <file> --project . <その 21 プログラム>` を行い、写した数を
   同じプログラム、同じ入力の `run --coverage` の数と比べる
9. `cobaltite analyze --project . -o <dir>`、前のフェーズがあれば `analyze --base <前>/manifest.json`
10. `cobaltite layout --dialect MF --format fixed -I copy --preprocess --sql oracle <sources>`（layout は
    `--project` を受け付けない）。グラフの DataItem 頂点の `offset` と `length` を、layout の示すオフセットと長さと
    項目ごとに比べる
11. ArcadeDB：最初のフェーズで `tools/arcadedb.sh`、`IMPORT DATABASE`、`schema.sql`、10 本のクエリ。他のフェーズは
    上位レイヤーの `apply.sql` を実行し、変更を示すクエリ

各ステップで、終了コード、時間、JSON が解析できるか、診断の ID・重大度・位置、すべての位置に `file`、`line`、`column`、
`copy` があるか（グラフは空の `copy` を省く）、copybook の診断の数と COPY チェーンが空でないものの数、カバレッジの数
（`run`、コンパイルしたプログラム、写した Java の実行）、layout で違った項目、グラフの頂点と辺、上位レイヤーが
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

どのフェーズでも layout の検査はすべての項目で一致する：生成したプロジェクトで 448/448、copybook を変えたあと 455、
削除のあと 444、追加のあと 458、copybook を壊したときと直したあとで 452 と 458。copybook を壊すと 30 項目の位置が
分からなくなる：layout は `?` を示し、グラフには `offset` がなく `unknown: ["layout"]` がある。copybook を壊した
フェーズ以外では、Java に翻訳したバッチは `run` と同じ出力（同じハッシュ、204 バイト）を出し、写した数に違いはない。
壊したフェーズでは `java --classes` は `compile` と同じく終了コード 1 で拒否する。

### 時間

EC2 のビルド マシン（c7a.32xlarge）のデバッグ ビルド、単位は秒。コマンドの初回はバイナリをディスクから読む時間も含む。

| ステップ | 時間 |
|---|---|
| `check --json` | 1.65 から 2.23 |
| `lint --json` | 1.71 から 2.24 |
| `format --project . --check` | 0.74 から 0.94 |
| `format --project .`（その場で） | 0.75 から 0.84 |
| `COBALTITE_COVERAGE` 付きの `run --json` | 0.76 から 0.95 |
| `coverage report`、各形式 | 0.006 |
| `test --json`、スイート 1 本 | 0.56 から 0.74 |
| `compile --coverage`（24 プログラムすべて、clang で） | 1.93 から 2.31（拒否するときは 0.77） |
| コンパイルしたプログラム、`COBALTITE_COVERAGE` 付き | 0.008 から 0.009 |
| JaCoCo のエージェント付きの `test --java --json`、スイート 1 本 | 3.68 から 6.22 |
| `org.jacoco.cli report`、スイート 1 本 | 0.81 から 1.12 |
| `coverage jacoco`、スイート 1 本 | 0.65 から 0.84 |
| `java --classes`（バッチの 21 プログラム、javac） | 2.81 から 4.33（copybook を壊すと 0.71） |
| バッチを Java で実行（`COBALTITE_INPUT` 付き） | 0.43 から 0.58 |
| バッチの `org.jacoco.cli report` | 0.41 から 0.49 |
| バッチの `coverage jacoco` | 0.74 から 0.90 |
| `analyze`（全体：24 ユニット、3488 行） | 0.59 から 0.74 |
| `analyze --base`（前のフェーズからの上位レイヤー） | 0.60 から 0.71 |
| `layout`（24 プログラム、448 項目） | 0.53 から 0.58 |
| `IMPORT DATABASE`（基底） | 0.27 |
| `schema.sql`（165 文） | 0.75 |
| 上位レイヤーの `apply.sql` | 0.15 から 2.83 |
| ArcadeDB のクエリ 1 本 | 0.001 から 0.002 |
| 1 フェーズ | 24.4 から 43.8 |
| 7 フェーズ全体 | 245.8 |

この実行ではビルド マシンがほかのセッションで忙しく（負荷 60）、main b1cb59001 での実行より 4 分の 1 ほど長い（その表は
git の履歴にあるその実行のレポートにある）。ArcadeDB の起動は、設定付きのコンテナーがすでに動いていれば 0.06 秒。
`apply.sql` の時間は上位レイヤーの大きさに従う。プログラム 1 件なら 90 文（0.15 秒）、削除なら 458 文（0.84 秒）、
6 から 7 ユニットなら 1666 から 1805 文（1.3 から 2.8 秒）。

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
は 1.9 から 2.3 秒で 24 プログラムを 1 つのプログラムにする。`COBALTITE_INPUT=input/ORD001.toml` と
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
      --sourcefiles . --xml out/TESTMATH.xml
    cobaltite coverage jacoco out/TESTMATH.xml out/TESTMATH-classes -o out/TESTMATH-mapped.json \
      --project . src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl

- 3 スイートは Java でもインタープリターと同じく合格する（テスト ケース 4、3、3）。1 スイート 3.7 から 6.2 秒（javac と、
  テスト ケースごとの JVM）。
- `classdumpdir` は実行したクラスを残す。`test --java` は終わりにコンパイルしたフォルダーを消すが、JaCoCo と
  `coverage jacoco` には同じクラス ファイルが要る。スイートは実行時ライブラリーのクラス名が同じなので、スイートごとに
  レポートを作る。
- JaCoCo 自身のレポートは Java のクラスの行と分岐を数える（`Util001.java` など。たとえば UTIL001 は 18 行中 14 行、
  3 分岐中 2 分岐、ORD007 は 43 行中 42 行）。`test --java` や `java --classes` が各クラスに入れる JSR-45 の SMAP
  （`*S COBOL`、`+ 1 src/common/UTIL001.cbl`）は読まない。
- `cobaltite coverage jacoco` はその XML レポートとフォルダーにあるクラスの SMAP を読み、`run --coverage` と同じ形の
  カバレッジ ファイルを COBOL の ID、位置、ハッシュとともに書く。3 スイートではそれぞれ 3、4、5 プログラム、文 42、39、106
  （実行 30、27、92）、手続き 0、0、1、分岐 12、13、19 で、各 0.65 から 0.84 秒。位置 54、52、126 すべてに `file`、
  `line`、`column`、`copy` がある。数は 1 か 0 だけである（JaCoCo は実行したかどうかを告げ、回数は告げない）。ファイルに
  決定はない。
- バッチを `run` と同じ入力で Java で動かすと、出力（204 バイト、同じハッシュ）もレポート ファイルも同じになる。
  `cobaltite java --project . --classes` は 21 プログラムを 2.8 から 4.3 秒で翻訳し、Java での実行は 0.43 から 0.58 秒、
  `org.jacoco.cli report` は 0.41 から 0.49 秒、`coverage jacoco` は 0.74 から 0.90 秒。写したファイルは 21 プログラム、
  文 267（実行 230）、手続き 10、分岐 54 で、331 の位置すべてに `file`、`line`、`column`、`copy` があり、
  `copy/FOOTER.cpy` の 6 つにチェーンがある。
  - 実行には `[files]` を除いた入力記述が要る（Java のプログラムは `[files]` を拒否する）：SQL の答えは
    `COBALTITE_INPUT` から読み、ファイルは Micro Focus が ASSIGN のあとの名前に読む環境変数 `dd_ORDERIN`、
    `dd_REPORTOUT` で与える。
- 同じプログラム、同じ入力の `run --coverage` と比べる（JaCoCo は有無だけを告げるので、`run` の数は 0 より大きければ 1 として
  比べる）。写したファイルが挙げるものはすべて `run` にあり、数も同じ：文 267/267、手続き 10/10、分岐 54/54、違いなし。
  バッチが動くどのフェーズでも同じ（ORD009 の削除後は文 261）。`run` にあって写したファイルにないもの：
  - 自分の Java コードを持たない文 10（`CONTINUE` 4、`GOBACK` 6）。docs/coverage.md のとおり省かれる。
  - 手続き 1 つ `paragraph:ORD005//CHECK-ONE`（数 10）。上の表の欠陥で、その文は写されているが段落そのものが抜ける。
  - Java コードを持つ分岐 10。すべて実行した `ELSE` のない `IF` の `false` の辺。コードのない辺 10
    （`loop-exit`、`WHEN` など）。docs/coverage.md のとおり省かれる。
  - 写したファイルに決定はない：JaCoCo に C2 も MC/DC もない。
- サンプルのパック項目の `VALUE 0` は、上の表の Java の欠陥のために入れた。バッチ 141 から、その欠陥の再現（`VALUE` の
  ないパック項目を呼ばれたプログラムが設定する）は Java でもインタープリターと同じく合格する。回避策を外したサンプルは
  実行していない。

### グラフと ArcadeDB

生成したプロジェクトの `analyze` はフォーマット 7 で書く。24 のバイナリーのユニット `units/<unit>.cgu.gz` と、3488 行の
`graph.ndjson` である。頂点は Program 24、Routine 1（`routine:MFU_ASSERT_FAIL_Z`、`kind: "unit-test"`）、Copybook 10
（`copy/` の 9 つと `<builtin>/mfunit/mfunit.cpy`、`builtin: true`）、Paragraph 11、Statement 384、BasicBlock 157、
DataItem 448、FileDescription 2、File 2、Table 5、Column 13。辺は CONTAINS 395、COPIES 28、HAS_BLOCK 157、FLOWS_TO 172、
PERFORMS 5、DEFINES 197、HAS_PART 253、REDEFINES 1、OVERLAPS 1、ASSIGNED_TO 2、HAS_RECORD 2、USES 510、REACHES 485、
READS 8、WRITES 10、CALLS 41、PASSES 164 で、合計 2431。位置を持つ頂点はすべて `file`、`line`、`column` を持ち、COPY
文があれば `copy` も持つ（空のリストは省く）。copybook の 208 頂点すべてにチェーンがある。存在しない頂点を指す辺はなく、
頂点は辺より前に来る。

各 DataItem 頂点には `offset`（属する 01 または 77 項目の先頭からのバイト数）と `length`（1 回の出現のバイト数）もある
（フォーマット 7）。演習はすべてのフェーズでこれを `cobaltite layout` と項目ごとに比べる：すべての項目で数が同じ（生成した
プロジェクトで 448/448）。layout が `~` を示す所には `offset_varies`、`!` を示す所には `assumed: ["layout"]` があり、
`?` を示す所にはどちらもない（copybook を壊したとき 30 項目。グラフには `unknown: ["layout"]` がある）。

基底レイヤーは、サーバー エンドポイントで `IMPORT DATABASE orders_drill file:///import/orders_drill.ndjson` により
ArcadeDB 26.12.1 に入る（0.27 秒）。サーバーは `-Darcadedb.server.restoreImportAllowLocalUrls=true` で起動して
いる必要があり、`tools/arcadedb.sh` は今それを設定する。設定なしではサーバーは `file://` URL を拒否する（HTTP 403、
`RestoreImportUrlNotAllowedException`）。設定ありで graph.rs の無視されたテスト 2 本が通る。`schema.sql`（165 文）は
0.75 秒。基底の 10 本のクエリは各 0.001 から 0.002 秒。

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
| change-program | ORD010 | | | 変更したプログラム | 0.61 秒、1 ユニット |
| change-copybook | ORD001、ORD002、ORD003、ORD004、ORD008、ORD011、TESTORD | | | ORDHEAD をコピーする 7 ユニット | 0.63 秒、7 ユニット |
| delete-program | ORD003、TESTORD | | ORD009 | ORD003 と TESTORD の変更 | 0.71 秒、2 ユニット |
| add-program | ORD001 | ORD012 | | ORD001 の変更と新しいプログラム | 0.64 秒、2 ユニット |
| mistake-in-copybook | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | ORDLINE をコピーする 6 ユニット | 0.60 秒、6 ユニット |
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
