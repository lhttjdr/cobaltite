# AI 開発ループ：サンプル プロジェクトでの演習

[English](../../ai/ai-loop.md) · [简体中文](../../zh/ai/ai-loop.md) · 日本語

AI が COBOL を変更するときに `cobaltite` をフィードバックとしてどう使うかを、サンプル プロジェクトで演習します。

関連：[json](../using/json.md) · [graph-export](graph-export/README.md) · [lint](../using/lint.md) · [formatter](../using/formatter.md) · [coverage](../execution/coverage.md) · [文書の目次](../README.md#文書の目次)

AI が COBOL を開発するとき、`cobaltite` をフィードバックに使う。コードを直してから `check --json` と `lint --json`
で問題を読み、`format` でレイアウトを整え、`run --json` と `test --json` で結果を見て、カバレッジで実行されたものを確かめ、
`analyze` でデータベースのグラフを得る。このページは、架空のプロジェクト Harbor Books でこのループを、AI による 1 回の
変更の流れとして演習した記録である。プロジェクト、生成器、演習スクリプトは
[tools/ai-loop](../../../tools/ai-loop/README.md) にあり、下の数値は
[tools/ai-loop/report/report.json](../../../tools/ai-loop/report/report.json) のもの（main b98159257、デバッグ ビルド）である。

実行の前に `check --json --for run,compile,java` を使うと、この 3 つのコマンドが拒否するものがすべて、コードと位置とともに、何も実行せずにわかる。エージェントは、実行のたびに 1 つずつではなく、まとめて直せる。オブジェクト `for` は、コマンドごとに一覧が完全かどうかを示す。`--for` がなければ `check` は解析だけをし、実行できないものがあっても終了コードは変わらない。[run、compile、java が拒否するもの](../using/json.md#runcompilejava-が拒否するもの) を参照。

![AI 開発ループと増分インデックス](../../ai/ai-loop.svg)

ループ：エージェントはプロジェクトを変更し、各コマンドの終了コードと JSON を読み、グラフを問い合わせる。`analyze --base` はベースとキーが異なる単位だけを書き出し、`changes.json` に列挙する。キーの中身は[単位、キー、マニフェスト](graph-export/units.md#単位キーマニフェスト)を参照。

**結論。** ループのどの操作もサンプルで端から端まで動いた。変更のたびに AI は、終了コード、解析できる JSON、ID・位置・
COPY チェーンのそろった診断、COPY チェーンの付いた位置を持つカバレッジ（インタープリター、コンパイルしたプログラム、
JaCoCo による Java と、それを `cobaltite coverage jacoco` で COBOL の行に戻したもの）、変わったユニットだけを書く増分の
上位レイヤー（プログラムを変えて 24 中 1 ユニット、copybook を変えて 7、プログラムの削除と追加でそれぞれ 2）を得る。
コンパイルしたプログラムはインタープリターとまったく同じ数を、決定も含めて数える。グラフの DataItem の `offset` と
`length` は、どのフェーズでもすべての項目で `cobaltite layout` と一致する。Java で動かしたバッチの JaCoCo レポートを
`coverage jacoco` で写したものは、挙げているすべての文・手続き・分岐で `run --coverage` の数と同じである（生成した
プロジェクトで文 242、手続き 11、分岐 56、違いなし）。グラフはフォーマット 9 で数えた：どのフェーズでも
`analyze --level control` は全グラフから REACHES 辺を除いたもの（3499 行から 3013 行、REACHES 486 本）、
`--level summary` は全グラフをインターフェースと骨組みに絞ったもの（234 行）で、SQL005 のリテラルの
`EXECUTE IMMEDIATE` は `table:AUDIT_LOG` への WRITES 辺と `column:AUDIT_LOG.SEQ_NO` への READS 辺を持つ。どのフェーズでも `analyze --program <名前>` は 1 プログラムのユニットの完全なグラフ——ユニットの行、
その辺が使う共有の頂点、ユニット内で作られるリンク——を書き、全グラフのその部分と一致して他のユニットのものを含まない。
`check`、`lint`、`run`、`test` の JSON ドキュメントはどのフェーズでも解析でき、docs/using/json.md のすべての項目を持つ（ID、
重大度、種類、テキスト、位置と COPY チェーン、`run` の終了状態、終了コード、失敗情報と SQL の要約、テスト ケースとその
要約）。ファイルの大きさも記録した：`check --json` が 670 バイト、`lint --json` が 669、`run --json` が 1327、生成した
プロジェクトの `test --json` の 3 スイートが 1002、888、910、copybook を壊したときが 4630、4629、15521、8867。デバッグビルドで 1 フェーズは 15.1 から 16.9 秒（copybook を壊したときは 8.6 秒）、Java の実行（1 フェーズの 10.5 から 12.2 秒）を除けば 4 から 5 秒。演習で次の欠陥が見つかった（すべて修正済み）。

| 内容 | 担当 | 状態 |
|---|---|---|
| copybook 内の lowering エラー（`run.program.not-executable`）の `run --json`、`test --json` に `copy` がなかった | json 出力 | 本ブランチで修正：`cobaltite-ir` が copybook の行から COPY チェーンを付ける（6dd5fcab0） |
| `tools/arcadedb.sh` が ArcadeDB 26.12.1 を `arcadedb.server.restoreImportAllowLocalUrls` なしで起動し、`file://` URL の取り込みが HTTP 403 で失敗した | analyze（8a） | 本ブランチの `tools/arcadedb.sh` で修正（1fa4e5ca1）。`graph.rs` の無視されていた ArcadeDB テスト 2 本が通る |
| 基底レイヤーに `Copybook` 頂点も `COPIES` 辺もなかった。docs/ai/graph-export/README.md には両方ある | analyze（8a） | main で修正（バッチ 140）：`Copybook` 頂点 10、`COPIES` 辺 28 |
| ファイルと表の辺のラベルが `READs`、`WRITEs` で、文書の `READS`、`WRITES` と違った | analyze（8a） | main で修正（バッチ 140） |
| MFUnit のルーチン `MFU_ASSERT_FAIL_Z` の呼び出しで `source` のない、`analysed: false` の `Program` ができた | analyze（8a） | main で修正（バッチ 140）：`Routine` 頂点、`kind: "unit-test"` |
| フォルダーにプログラムを追加または削除すると、`analyze --base` が copybook をコピーするそのフォルダーの全ユニットを計算し直した（変わっていない 8 ユニットが毎回）。key が copybook を探すフォルダーの全ファイルをハッシュしたため | analyze（8a） | main で修正（バッチ 140）：変わったユニットだけ |
| `format --project .` が拒否された：`--project is only for check, lint, run, ir, sql, java, compile, export, find and analyze` | formatter（8f） | main で修正（バッチ 138）。演習は `--project .` で整える |
| バッチ 133 の新しい規則 `lint.sql.unchecked` が SQL プログラムに 7 件の警告を出した | サンプル | 修正：SQL プログラムに `WHENEVER SQLERROR GO TO SQL-ERROR` を追加（be35cece8） |
| Java の JaCoCo レポートは `Ord002.java` などを挙げ、COBOL のファイルを挙げなかった。JaCoCo はクラスにある SMAP（JSR-45）を読まない | カバレッジ（ea） | main で修正（バッチ 143）：`cobaltite coverage jacoco` が SMAP で JaCoCo の XML レポートを COBOL の行に戻す。JaCoCo 自身のレポートは今も Java のファイルを挙げる |
| Java で、値を設定していない（`VALUE` のない）COMP-3 項目を呼ばれたプログラムが `MOVE` や `COMPUTE` で書くと、テスト ケースが `0x2020202020 is not a packed number` で終わった。インタープリターとコンパイルしたプログラムは実行できた | Java（ea） | main で修正（バッチ 141）。サンプルは今もパック項目に `VALUE 0` を付け、レコードを `INITIALIZE` する（d636f018d） |
| `cobaltite coverage jacoco` が実行済みの段落を落としていた。段落の入口のブロックに、その Java コードを持つ位置がない場合（`PERFORM VARYING` で始まる段落では、ループ変数の初期化の位置が文ではなく `VARYING` 句にあった） | カバレッジ/Java（52） | main で修正（バッチ 151）：そのような段落は自分の文の位置を使う。`paragraph:ORD005//CHECK-ONE` は写したファイルにあり、手続き 11/11 |

## サンプル プロジェクト

Harbor Books は Micro Focus の注文バッチである。24 プログラム、9 copybook、行順ファイルの注文 6 件、テスト ケース 10 件の
MFUnit テスト スイート 3 本、SQL の答えを持つ入力記述がある。ベンダーのコードは使っていない。`cobaltite.toml` で方言 MF、
固定書式、Pro*COBOL プリコンパイラ、copybook のフォルダーを設定し、`[lint]` の規則を 2 つ（暗黙のスコープ終わりの
スタイルと、共有パラメーター copybook の未参照項目）を切っている。

| 場所 | 内容 |
|---|---|
| `src/batch/` | ORD001 主プログラム：`data/orders.dat` を読み、検証（ORD002、ORD007）、価格（ORD003、ORD009）、合計（ORD008、ORD010、UTIL002）、割引（ORD004、UTIL001）、在庫（ORD005、SQL002）を行い、Pro*COBOL で顧客、注文ヘッダー、明細、監査を書き（SQL001、SQL003、SQL004、SQL005）、レポートを書く（ORD011、ORD006、UTIL003、UTIL004） |
| `src/common/` | UTIL001 から UTIL005：割引、税、金額テキスト、理由テキスト、チェック ディジット |
| `src/sql/` | SQL001 から SQL005：Pro*COBOL。`EXEC SQL INCLUDE SQLCA` と `WHENEVER SQLERROR GO TO SQL-ERROR` があり、`SELECT INTO`、`UPDATE`、`INSERT`、カーソルの `DECLARE`/`OPEN`/`FETCH`/`CLOSE`、監査の挿入、リテラル `EXECUTE IMMEDIATE` による掃除を行う |
| `src/tests/` | TESTMATH（4 ケース）、TESTFMT（3）、TESTORD（3）：バッチ プログラムを呼ぶ MFUnit の入口点 |
| `copy/` | ORDHEAD、ORDLINE、CUSREC、CONST、ERRS、LKAREA（CALL の引数）、MSGFMT と TAXRATE（`COPY REPLACING ==:PFX:==`、`==:P:==` のテンプレート）、FOOTER（ORD001 が手続き部にコピーする段落） |
| `input/ORD001.toml` | 実行のファイルと SQL の答え：`SELECT` ごとに 1 件、`OPEN` ごとに行 |
| `data/orders.dat` | 注文 6 件、各 80 桁。5 件は受け付け、1 件は扱わない州 |

生成したプロジェクトに `cobaltite run --json` を実行すると、`end` は `returned`、終了コード 0、出力は
`ORDERS 006 REJECTED 001` とカーソルの行、位置のない情報が 1 件（`run.rules.assumed`、`run.byte-order`。docs/using/json.md の
とおり）、SQL の要約は `"sql": {"executed": 57, "codes": [{"sqlcode": 0, "count": 52}, {"sqlcode": 1403, "count": 5}],
"last_error": null}` となる。1403 の 5 件はカーソルの終わりで、SQL005 のリテラル `EXECUTE IMMEDIATE` は注文 1 件ごとに 1 回
実行される。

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
   （`JAVA_TOOL_OPTIONS=-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=...,classdumpdir=... -Dcobaltite.record=...`）、
   実行したクラスに `java -jar org.jacoco.cli-0.8.16-nodeps.jar report`、続いて
   `cobaltite coverage jacoco <report.xml> <classes> --record <file> -o <file> --project . <suite> <呼ぶプログラム>` で
   JaCoCo のレポートを COBOL の行に戻す
8. バッチを Java で動かす：テスト スイートでない 21 プログラムを `cobaltite java --project . --classes -o <dir>` で
   翻訳し、プログラムを JaCoCo のエージェント、`[files]` を除き `other-files = "environment"` を付けた入力記述（`COBALTITE_INPUT`）、Micro Focus がファイルに読む環境変数 `dd_ORDERIN`・`dd_REPORTOUT` 付きで Java で実行する。次に `org.jacoco.cli report` と
   `cobaltite coverage jacoco <report.xml> <dir> --record <file> -o <file> --project . <その 21 プログラム>` を行い、写した数を
   同じプログラム、同じ入力の `run --coverage` の数と比べる
9. `cobaltite analyze --project . -o <dir>`（`graph.ndjson.gz`、ユニット ファイル
   `units/<unit>.cgu.gz`）、前のフェーズがあれば `analyze --base <前>/manifest.json --apply-sql`（`upsert.jsonl.gz`、
   `delete.jsonl`、`apply.sql` を書く）
10. `cobaltite analyze --project . --level control` と `--level summary` を全グラフと 1 行ずつ比べる：control は全グラフ
    から到達定義（REACHES。形式 12 からは Definitions 頂点と DEFINES_INTO も）を除いたもの、summary は全グラフをプログラム、ルーチン、copybook、ファイル、ファイル記述、表、列、
    セクション、段落、CALL と EXEC CICS の文に絞り、CONTAINS、COPIES、ファイル記述への DEFINES、ASSIGNED_TO、STARTS、
    CALLS、RUNS を付けたもの（辺の APOC id `e1` はレベルで違うので、辺の `id` プロパティで比べる）。全グラフから SQL005 の
    リテラル `EXECUTE IMMEDIATE` を探し、`sql-dynamic` がなく、表への WRITES 辺と列への READS 辺があることを確かめる
11. `cobaltite analyze --project . --program ORD001` と `--program TESTMATH`（docs/ai/graph-export/README.md の Drill down to one program）。
    それぞれ全グラフと比べる：ユニットの行は全グラフ自身のものと同じ、共有の頂点はその辺が使うもの、リンクはユニット内で
    作られるもの（`TESTMATH` の `routine:MFU_ASSERT_FAIL_Z` への `CALLS` 4 本、`ORD001` にはなく、その呼び出しは
    他のユニットへ行く）、他のユニットの頂点も辺もなく、`found: false` も `not_found` もない。manifest はプログラムと
    その 1 ユニットを名指しする
12. `cobaltite layout --dialect MF --format fixed -I copy --preprocess --sql oracle <sources>`（layout は
    `--project` を受け付けない）。グラフの DataItem 頂点の `offset` と `length` を、layout の示すオフセットと長さと
    項目ごとに比べる
13. ArcadeDB：最初のフェーズで `tools/arcadedb.sh`、gzip の `graph.ndjson.gz` を `IMPORT DATABASE`、`schema.sql`、
    10 本のクエリ。他のフェーズは上位レイヤーの `apply.sql` を実行し、変更を示すクエリ

各ステップで、終了コード、時間、JSON が解析できるか、診断の ID・重大度・位置、すべての位置に `file`、`line`、`column`、
`copy` があるか（グラフは空の `copy` を省く）、copybook の診断の数と COPY チェーンが空でないものの数、カバレッジの数
（`run`、コンパイルしたプログラム、写した Java の実行）、layout で違った項目、グラフの頂点と辺、control と summary の
レベルが全グラフをそう絞ったものか、リテラル動的 SQL の辺、`--program` のグラフと全グラフの比較、各 JSON ドキュメントのバイト数と項目、上位レイヤーが書いた
ユニット、クエリの行を記録する。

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

どのフェーズでも 2 つのレベルは全グラフから期待どおりに作られる：control は全グラフから REACHES 辺を除いたもの（生成した
プロジェクトで 3499 行から 3013 行、REACHES 486 本。削除後は 3434 から 2957）、summary は 234 行に絞ったもの（生成した
プロジェクトで Program 24、Routine 1、Copybook 10、FileDescription 2、File 2、Table 5、Column 13、Paragraph 11、CALL の
文 41、辺は CONTAINS 52、COPIES 28、ASSIGNED_TO 2、DEFINES 2、CALLS 41）。形式 30 では 240 行で、Copybook は `<builtin>/oracle/SQLCA.cpy` を加えて 11、COPIES は 33、そのうち 5 は `EXEC SQL INCLUDE SQLCA` のもの。SQL005 のリテラル `EXECUTE IMMEDIATE`
（`statement:SQL005//#6`）はどのフェーズでも `WRITES table:AUDIT_LOG` と `READS column:AUDIT_LOG.SEQ_NO` を持ち、
`sql-dynamic` はない。

どのフェーズでも `analyze --program` は全グラフのそのプログラムのユニットの部分だけを、他のユニットのものを含まずに出す：
`--program ORD001` は 662 行（`src/batch/ORD001.cbl` の 654 行と、その COPY と ASSIGN 辺が使う共有の頂点 8 つ。ORD012 を
追加したあとは 699 行と 707 行）、`--program TESTMATH` は 168 行（ユニットの 162 行、その copybook、
`routine:MFU_ASSERT_FAIL_Z` とそれへの `CALLS` 4 本）。`--program NOSUCH` は終了コード 3
（`program Some("NOSUCH") is not in the project`）、`--program ORD001 --level summary` は終了コード 2
（`analyze --program writes the full graph`）で終わる。

JSON ドキュメントはどのフェーズでも解析でき、項目がすべてある：生成したプロジェクトで `check --json` と `lint --json` は
670、669 バイト（copybook を壊したとき 4630、4629。診断 15 件の ID、重大度、種類、テキスト、位置、COPY チェーンがすべて
ある）、`run --json` は 1327（壊したフェーズで 15521：`end` は `not-run`、診断 61 件）、`test --json` は TESTMATH、
TESTFMT、TESTORD で 1002、888、910（TESTORD の診断 36 件のとき 8867。ORD009 の削除後 887）で、各ドキュメントの summary は
診断と結果の数に等しい。確かめた項目は docs/using/json.md のものである：診断の `severity`、`kind`、`id`、`text` と、
`file`、`copy`（位置があれば `line`、`column` も）を持つ `position`。`lint` の指摘はルールのコードと `name`、
`group`、`source`。`run` は `end`、`return_code`、`failure`、`sql`（`executed`、その合計が `executed` になる
`codes`、位置付きの `last_error`）。`test` は各ケースの `name`、`outcome`、`return_code`、`messages`、`error`、
`millis`、`output`、`errors` と `summary`。

### 時間

EC2 のビルド マシン（c7a.32xlarge）のデバッグ ビルド、単位は秒。コマンドの初回はバイナリをディスクから読む時間も含む。

| ステップ | 時間 |
|---|---|
| `check --json` | 1.54 から 1.91 |
| `lint --json` | 1.57 から 1.89 |
| `format --project . --check` | 0.65 から 0.66 |
| `format --project .`（その場で） | 0.65 から 0.66 |
| `COBALTITE_COVERAGE` 付きの `run --json` | 0.68 から 0.70 |
| `coverage report`、各形式 | 0.006 |
| `test --json`、スイート 1 本 | 0.50 から 0.55 |
| `compile --coverage`（24 プログラムすべて、clang で） | 1.83 から 1.92（拒否するときは 0.68） |
| コンパイルしたプログラム、`COBALTITE_COVERAGE` 付き | 0.008 から 0.009 |
| JaCoCo のエージェント付きの `test --java --json`、スイート 1 本 | 2.0 から 3.7 |
| `org.jacoco.cli report`、スイート 1 本 | 0.20 から 0.42 |
| `coverage jacoco`、スイート 1 本 | 0.17 から 0.27 |
| `java --classes`（バッチの 21 プログラム、javac） | 0.93 から 1.38（copybook を壊すと 0.28） |
| バッチを Java で実行（`COBALTITE_INPUT` 付き） | 0.58 から 0.60 |
| バッチの `org.jacoco.cli report` | 0.49 から 0.54 |
| バッチの `coverage jacoco` | 0.40 から 0.41 |
| `analyze`（全体：24 ユニット、3499 行） | 0.54 から 0.56 |
| `analyze --base`（前のフェーズの完全な解析を基準に測定） | 0.54 から 0.55 |
| `analyze --level control` | 0.55 |
| `analyze --level summary` | 0.53 から 0.55 |
| `analyze --program`（1 プログラム） | 0.52 から 0.56 |
| `layout`（24 プログラム、448 項目） | 0.46 から 0.47 |
| `IMPORT DATABASE`（基底、`graph.ndjson.gz`） | 0.25 |
| `schema.sql`（165 文） | 0.71 |
| 上位レイヤーの `apply.sql` | 0.15 から 2.33 |
| ArcadeDB のクエリ 1 本 | 0.001 から 0.002 |
| 1 フェーズ | 15.1 から 16.9（copybook を壊すと 8.6） |
| 7 フェーズ全体 | 103 |

ArcadeDB の起動は、設定付きのコンテナーがすでに動いていれば 0.08 秒。`apply.sql` の時間は上位レイヤーの大きさに従う。
プログラム 1 件なら 90 文（0.15 秒）、削除なら 458 文（0.61 秒）、6 から 7 ユニットなら 1666 から 1805 文（1.1 から 2.3 秒）。

### 診断：位置、ID、COPY チェーン

- 誤りを入れたフェーズの `check --json` は診断 15 件、終了コード 1。`check.data.picture` が 6 件、
  `check.layout.length` が 6 件、`check.names.undefined` が 3 件。12 件は `copy/ORDLINE.cpy` にあり、12 件とも `copy`
  がある（コピーする各プログラムの COPY 文、たとえば `ORD001.cbl` の行と桁）。15 件の位置はすべて相対パスと 1 始まりの
  行・桁を持ち、ID はすべて `check.<group>.<name>` の形。
- 同じフェーズの `check --json --for run` はエラーを 7 件返す：4 本で `LINE-PRICE` が未定義、残りの 3 本では理解できないデータ記述項を 1 件ずつ。それらの結果にすぎない 61 件の拒否は `withheld` に数える。
- `lint --json` は同じ 15 件を同じ ID・位置で返す（`check` の誤りは `lint` にも付く）。終了コード 1、`command` は `"lint"`。
- `run --json` は `end: "not-run"`、終了コード 1、`run.program.not-executable` が 61 件。壊れた copybook をコピーする
  各プログラムの lowering エラーである。`cobaltite-ir` の修正前は、`copy/ORDLINE.cpy` にある 12 件に `copy` がなかった。
  今は 12 件ともチェーンがあり、プログラム内の 49 件は `copy: []`。同じ誤りは copybook をコピーするプログラムごとに 1 件ずつ出る。
- TESTORD の `test --json` は終了コード 36 で、診断 36 件の文書、テスト ケースなし。copybook の 6 件にチェーンがある。
  ORDLINE をコピーしない TESTMATH と TESTFMT は合格する。
- 他のフェーズでは `check` も `lint` も診断なし：プロジェクトは清潔。

### カバレッジ

主プログラムを `COBALTITE_COVERAGE` 付きで `run --json` すると、24 プログラム、385 文、96 分岐、54 決定（C2 の条件と
MC/DC のベクトルを含む）、11 手続きのファイルが書かれる。546 の位置すべてに `file`、`line`、`column`、`copy` があり、
ORD001 が手続き部にコピーした `copy/FOOTER.cpy` の 6 文すべてに COPY チェーンがある。`coverage report` の text、LCOV、
JaCoCo XML、Cobertura は各 6 ミリ秒。copybook の行は copybook として報告され、docs/execution/coverage.md のとおり。

#### コンパイルしたプログラム

`cobaltite compile --project . --coverage --clang /usr/bin/clang --native-lib libcobaltite_native.a -o orders <全ソース>`
は 1.8 から 1.9 秒で 24 プログラムを 1 つのプログラムにする。`COBALTITE_INPUT=input/ORD001.toml` と
`COBALTITE_COVERAGE=destfile=...` を付けて実行すると、0.008 秒で `run` と同じレポートと出力を書く。コンパイルできた
フェーズではどれも、カバレッジ ファイルの ID、ハッシュ、文・分岐・手続きの数がインタープリターのものと同じである（演習は
プログラムごとに比べる）。インタープリターの 54 の決定も、その条件と MC/DC のベクトルとともにある。546 の位置すべてに
`file`、`line`、`column`、`copy` があり、`copy/FOOTER.cpy` の 6 つにはチェーンがある。copybook が壊れて
いると `compile` は終了コード 1 で拒否し、文の位置を示し、何も書かない。

#### Java

各スイートの `cobaltite test --java` を JaCoCo 0.8.16 のエージェント付きで実行した。JaCoCo は Maven Central から取り、
リポジトリーの SHA-1 を確かめた（エージェント `4325ec32eef129534b61041814d25ec88e3023ce`、コマンド ライン
`00718402b9bf534b3c8dceb66408b3c568907e64`）。ライセンスは Eclipse Public License 2.0。

    JAVA_TOOL_OPTIONS="-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=out/TESTMATH.exec,append=true,classdumpdir=out/TESTMATH-classes -Dcobaltite.record=out/TESTMATH.record" \
      cobaltite test --java --json --project . -report:noprintfile src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl
    java -jar org.jacoco.cli-0.8.16-nodeps.jar report out/TESTMATH.exec --classfiles out/TESTMATH-classes \
      --sourcefiles . --xml out/TESTMATH.xml
    cobaltite coverage jacoco out/TESTMATH.xml out/TESTMATH-classes --record out/TESTMATH.record -o out/TESTMATH-mapped.json \
      --project . src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl

- 3 スイートは Java でもインタープリターと同じく合格する（テスト ケース 4、3、3）。1 スイート 2.0 から 3.7 秒（javac と、テスト ケースごとの JVM）。
- `classdumpdir` は実行したクラスを残す。`test --java` は終わりにコンパイルしたフォルダーを消すが、JaCoCo と
  `coverage jacoco` には同じクラス ファイルが要る。スイートは実行時ライブラリーのクラス名が同じなので、スイートごとに
  レポートを作る。
- JaCoCo 自身のレポートは Java のクラスの行と分岐を数える（`Util001.java` など。たとえば UTIL001 は 18 行中 14 行、
  3 分岐中 2 分岐、ORD007 は 43 行中 42 行）。`test --java` や `java --classes` が各クラスに入れる JSR-45 の SMAP
  （`*S COBOL`、`+ 1 src/common/UTIL001.cbl`）は読まない。
- `cobaltite coverage jacoco` はその XML レポートとフォルダーにあるクラスの SMAP を読み、`run --coverage` と同じ形のカバレッジ ファイルを COBOL の ID、位置、ハッシュとともに書く。3 スイートではそれぞれ 3、4、5 プログラム、文 28、26、92（すべて実行：28、26、92）、手続き 0、0、1、分岐 4、3、8 で、各 0.17 から 0.27 秒。位置 32、29、101 すべてに `file`、`line`、`column`、`copy` がある。スイートで覆われていないものは未知である（クラスは `.java` のテキストを残さない。docs/execution/coverage.md）。したがってファイルは実行したものだけを挙げる。数は 1 か 0 だけである（JaCoCo は実行したかどうかを告げ、回数は告げない）。ファイルに決定はない。
- バッチを `run` と同じ入力で Java で動かすと、出力（204 バイト、同じハッシュ）もレポート ファイルも同じになる。`cobaltite java --project . --classes` は 21 プログラムを 0.93 から 1.38 秒で翻訳し、Java での実行は 0.58 から 0.60 秒、`org.jacoco.cli report` は 0.49 から 0.54 秒、`coverage jacoco` は 0.40 から 0.41 秒。写したファイルは 21 プログラム、文 242（実行 213）、手続き 11、分岐 56（SQL005 のリテラル `EXECUTE IMMEDIATE` もその 1 文）で、309 の位置すべてに `file`、`line`、`column`、`copy` があり、`copy/FOOTER.cpy` の 5 つにチェーンがある。
  - 実行には `[files]` を除き `other-files = "environment"` を付けた入力記述を使う：SQL の答えは `COBALTITE_INPUT` から読み、ファイルは Micro Focus が ASSIGN のあとの名前に読む環境変数 `dd_ORDERIN`、`dd_REPORTOUT` で与える。
- 同じプログラム、同じ入力の `run --coverage` と比べる（JaCoCo は有無だけを告げるので、`run` の数は 0 より大きければ 1 として比べる）。写したファイルが挙げるものはすべて `run` にあり、数も同じ：文 242/242、手続き 11/11、分岐 56/56、違いなし。バッチが動くどのフェーズでも同じ（ORD009 の削除後は文 236）。`run` にあって写したファイルにないものは未知である：
  - 自分の Java コードを持たない文 34（`CONTINUE`、`GOBACK` など）。docs/execution/coverage.md のとおり省かれる。
  - 自分の Java コードを持たない辺 3 と、持つ辺 14（`loop-exit`、`WHEN`、実行した `ELSE` のない `IF` の `false` の辺）。Java の行がどちらを通ったかを告げない。
  - 例外が抜けた段落の文 2 と辺 1。
  - 写したファイルに決定はない：JaCoCo に C2 も MC/DC もない。
- サンプルのパック項目の `VALUE 0` は、上の表の Java の欠陥のために入れた。バッチ 141 から、その欠陥の再現（`VALUE` の
  ないパック項目を呼ばれたプログラムが設定する）は Java でもインタープリターと同じく合格する。回避策を外したサンプルは
  実行していない。

### グラフと ArcadeDB

生成したプロジェクトの `analyze` が書くもの（フォーマット 9 で数えた）：24 のバイナリーのユニット `units/<unit>.cgu.gz` と、3499 行の
gzip の `graph.ndjson.gz`（manifest が名指しする）である。頂点は Program 24、Routine 1（`routine:MFU_ASSERT_FAIL_Z`、
`kind: "unit-test"`）、Copybook 10（`copy/` の 9 つと `<builtin>/mfunit/mfunit.cpy`、`builtin: true`）、Paragraph 11、
Statement 385、BasicBlock 158、DataItem 448、FileDescription 2、File 2、Table 5、Column 13。辺は CONTAINS 396、COPIES 28、
HAS_BLOCK 158、FLOWS_TO 174、PERFORMS 5、DEFINES 197、HAS_PART 253、REDEFINES 1、OVERLAPS 1、ASSIGNED_TO 2、
HAS_RECORD 2、USES 512、REACHES 486、READS 9、WRITES 11、CALLS 41、PASSES 164 で、合計 2440。位置を持つ頂点はすべて `file`、`line`、`column` を持ち、COPY
文があれば `copy` も持つ（空のリストは省く）。copybook の 208 頂点すべてにチェーンがある。存在しない頂点を指す辺はなく、
頂点は辺より前に来る。

各 DataItem 頂点には `offset`（属する 01 または 77 項目の先頭からのバイト数）と `length`（1 回の出現のバイト数）もある
（フォーマット 7 から）。演習はすべてのフェーズでこれを `cobaltite layout` と項目ごとに比べる：すべての項目で数が同じ（生成した
プロジェクトで 448/448）。layout が `~` を示す所には `offset_varies`、`!` を示す所には `assumed: ["layout"]` があり、
`?` を示す所にはどちらもない（copybook を壊したとき 30 項目。グラフには `unknown: ["layout"]` がある）。

基底レイヤーは、サーバー エンドポイントで `IMPORT DATABASE orders_drill file:///import/orders_drill.ndjson.gz` により
ArcadeDB 26.12.1 に入る（0.25 秒）。サーバーは `-Darcadedb.server.restoreImportAllowLocalUrls=true` で起動して
いる必要があり、`tools/arcadedb.sh` は今それを設定する。設定なしではサーバーは `file://` URL を拒否する（HTTP 403、
`RestoreImportUrlNotAllowedException`）。設定ありで graph.rs の無視されたテスト 2 本が通る。`schema.sql`（165 文）は
0.71 秒。基底の 10 本のクエリは各 0.001 から 0.002 秒。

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

`analyze --base <前のフェーズ>/manifest.json --apply-sql` は前のフェーズからの差分を測る。上位レイヤーはユニットを
`changes.json` に並べ、変わったユニットと追加したユニットだけに `units/<unit>.cgu.gz` を書く。演習は両者が一致することを
確かめた。`upsert.jsonl.gz` と `delete.jsonl` から `--apply-sql` が作る `apply.sql` は前のフェーズの上位レイヤーのあとに
同じデータベースへ適用し、クエリが各変更を示した。

| フェーズ | `changed` | `added` | `removed` | 理由 | `analyze --base` |
|---|---|---|---|---|---|
| change-program | ORD010 | | | 変更したプログラム | 0.54 秒、1 ユニット |
| change-copybook | ORD001、ORD002、ORD003、ORD004、ORD008、ORD011、TESTORD | | | ORDHEAD をコピーする 7 ユニット | 0.55 秒、7 ユニット |
| delete-program | ORD003、TESTORD | | ORD009 | ORD003 と TESTORD の変更 | 0.54 秒、2 ユニット |
| add-program | ORD001 | ORD012 | | ORD001 の変更と新しいプログラム | 0.54 秒、2 ユニット |
| mistake-in-copybook | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | ORDLINE をコピーする 6 ユニット | 0.54 秒、6 ユニット |
| fixed | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | 同じ 6 ユニット | 0.55 秒、6 ユニット |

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

## 再解析はボトルネックか（2026-12-22）

**いいえ。実際の大きさのプログラムでは、編集後の解析はすでに増分で、1 サイクルの小さな部分にすぎません。ボトルネックは CFG/DFD のグラフで、次が意味モデル、コマンドごとに 1 プロセスのループでは起動です。** レッド・グリーン木は今は作る価値がありません。ユーザーは 2026-12-22 に当面は作らないと決めました。`check` と `lint` が `--project` のとき各プロセスで文法を 2 回作っていた問題は直りました（2026-12-22、下の 2）。プログラムよりはるかに速く増えるグラフの REACHES は、測定した時点では最初に直すべきものでしたが、直りました（2026-12-22、下の 1）。

測り方：

- ビルドマシン（c7a.32xlarge、128 CPU）で `tools/ai-loop/measure.py` を実行。main 32e6d1643 にこのツールを加えた release ビルド。数値は [tools/ai-loop/report/measure.md](../../../tools/ai-loop/report/measure.md)。
- プログラム：`parse_speed write-corpus` が書く架空の Micro Focus 向け Pro\*COBOL リポジトリ（どのプログラムにも `EXEC SQL`、カーソル、CALL、`REPLACING` で複写する共有のコピーブック）。3,000 行のプログラム 64 本、10,000 行 8 本、30,000 行 2 本。それに Harbor Books のサンプル（24 本、平均 30 行）。
- 常駐するプロセスの中で（言語サーバーと同じく）、cobaltite-backend の例 `loop_phases` を使う。各ファイルを開き、編集の種類ごとに 5 回ずつ変える（文を 1 つ追加、段落を丸ごと置換、データ項目を追加）。最後に、多くのファイルが複写するデータのコピーブックで、最初のレベル 05 の項目の後に項目を 1 つ加える（サンプルでは ORDHEAD、リポジトリでは REC00 か REC03。2026-12-22 に測り直し、ほかの編集は 1 回ずつ、グラフなし）。変更のたびに各段階を計り、表は中央値。30,000 行のプログラムは 2 回ずつで、グラフは開いたときだけ。編集したプログラムはすべて正しいまま。
- エージェントが実行するコマンドを、それぞれ 1 プロセスで。3 回のうち最短、ピーク RSS は `/usr/bin/time`。

常駐プロセスでの編集後の 1 サイクル（ms、中央値。30,000 行のプログラムは 2 サンプル、そのコールドの解析とグラフは 1 回の実行）：

| プログラム | 字句 + COPY | 保持したものでの解析 | コールドの解析 | 再利用した単位 | 意味モデル | グラフの単位（CFG/DFD） |
|---|---|---|---|---|---|---|
| サンプル、30 行 | 1.5 | 2.3 | 3.4 | 85–100% | 0.8 | 0.6 |
| 3,000 行 | 39 | 98 | 305 | 97–98% | 83 | 323 |
| 10,000 行 | 89 | 239 | 960 | 99.0–99.4% | 367 | 8,812 |
| 30,000 行 | 238 | 731 | 2,930 | 99.7–99.8% | 1,857 | 509,149（開いたとき） |

- `cobaltite_core::kept` が保持したものでの解析は、どの大きさでもコールドの解析の 4 分の 1。トークンの流れを読み直す分を含み、それが 3 分の 1 から 40%（字句の列）。残りは編集が及ぶ部分の解析と木の作り直し。文、段落、データ項目のどの編集でも同じで、共有のコピーブックへの項目の追加も同じ（86、259、822 ms、単位の 99.7–100% を再利用）。サンプルでは段落の編集が変えるのは段落が 2 つ以上あるプログラムだけ。
- レッド・グリーン木が縮められるのはこの残りだけ：3,000 行で 1 サイクル（解析、モデル、グラフ）500 ms のうち 59 ms、10,000 行で 9.4 s のうち 150 ms。グラフを除いても、モデル（83、367、1,857 ms）はどの大きさでもこの残り（59、150、490 ms）より長い。
- グラフの単位はプログラムの大きさの 2 乗より速く増える：0.32 s、8.8 s、8.5 分（1 回の実行）。指数は 3,000 行から 10,000 行で約 2.8、10,000 行から 30,000 行で約 3.7。10,000 行では 564,000 行になり、実行中の CPU サンプル（perf、レポートにある）の 57% が `cobaltite_graph::data::reaches`、つまり REACHES の辺のもとになる到達定義にある。どのノードにもすべての定義を覆う密なビット集合があり、ワークリストに順序がなく、kill 集合は定義の組をすべて比べて作る。
- モデルもプログラムより速く増え（83、367、1,857 ms）、変更のたびに全体を作り直す。
- 16 スレッドがそれぞれ自分のファイルを変える（16 のエージェントのように）と、1 サイクルの時間は 1 スレッドと同じ（3,000 行：90 ms 対 98 ms）。

コマンド、それぞれ 1 プロセス（秒、ピーク RSS）：

| コマンド | サンプル | 3,000 行 | 10,000 行 | 30,000 行 |
|---|---|---|---|---|
| 1 本の `check --json --project .` | 0.71 | 1.08、92 MB | 2.07、100 MB | 5.55、206 MB |
| 同じく `--project` なし（オプション） | | 0.74、79 MB | 1.74、85 MB | 5.22、191 MB |
| 1 本の `lint --json --project .` | | 1.13 | 2.21 | 6.00 |
| 全プログラムの `check --json --project .` | 1.77、1.6 GB | 4.09、4.5 GB（64 本） | 2.49、685 MB（8） | 5.72、444 MB（2） |
| 1 本の `check --json --for run` | 0.55（1.0 倍） | 2.95（2.0） | 4.39（1.9） | 12.7（2.1） |
| 1 本の `check --json --for run,compile,java` | 0.60（1.1） | 2.39（1.7） | 5.88（2.6） | 20.2（3.3） |
| 全プログラムの `check --json --for run` | 0.57（1.0） | 7.52（2.5）（64 本） | 5.58（2.1）（8） | 14.4（2.3）（2） |
| 全プログラムの `check --json --for run,compile,java` | 0.65（1.2） | 9.64（3.2）（64 本） | 8.09（3.1）（8） | 20.9（3.3）（2） |
| プロジェクトの `analyze` | | 8.2、1.5 GB | 16.9、5.3 GB | 533、12.3 GB |
| 1 本を変えた後の `analyze --base` | | 1.76、238 MB | 12.8、738 MB | 529、5.1 GB |
| バッチの `run --json` | 0.53 | | | |
| 1 スイートの `test --json` | 0.39 | | | |
| 32 のエージェントが同時に 1 本ずつ `check`（最も遅いもの） | | 1.36 | 2.29 | 5.75 |

- 各プロセスは内蔵の文法をリンクする。文法のテキストは Cobaltite のビルド時に解析される（[performance.md](../execution/performance.md)）。上の時間は、各プロセスがテキストを解析していたビルドのもので、その費用は 0.31 s と 68 MB、`check` と `lint` は `--project` のとき 2 回：これが最初の 2 行の差 0.34 s で、3,000 行のプログラムのチェックの 3 分の 1、そして 64 スレッドで 64 本をチェックしたときの 4.5 GB。
- `--for` の 4 行の括弧内は、同じファイルの普通の `check --json --project .` の何倍かかるかを示す。両者は交互に測り、その間マシンではほかのビルドとテストも動いていたので、秒数より倍率のほうが意味がある。
- 1 本でもプロジェクト全体でも、`--for run` は普通の check の最大約 2.5 倍、3 つのコマンド全部で最大約 3.3 倍の時間がかかる。ファイルは普通の check と同じく複数のスレッドで、全コマンドのために 1 回だけ読む。解析と lowering も同じスレッドで、`run` と `compile` のために 1 回、`java` のために 1 回行う。編集のたびにプロジェクト全体をこの方法で検査できる。
- `analyze --base` はすでに変わった単位だけを計算し直す。その費用はその単位のグラフ。
- このマシンでは、並行するエージェントは互いを遅くしない。
- 実際の大きさの解析のメモリーは足りる：[performance.md](../execution/performance.md#実際の大きさのプログラムのメモリー2026-12-22) を参照。

すべきこと、この順で：

1. 済み（2026-12-22）：グラフの REACHES。その計算はもうプログラムの大きさの 3 乗では増えず、形式 12 は到達する書き込みの集合をそれぞれ一度だけ書き、書き込みと読み取りの組ごとの辺は書かない：10,000 行のプログラム 8 本の `analyze` は 4.1 s、1.8 GB（以前は 10.0 s、5.1 GB）、30,000 行のプログラム 2 本では 14.0 s、1.5 GB（以前は 42.2 s、10.2 GB）（[performance.md](../execution/performance.md#形式-12-の大きさと時間2026-12-22)）。
2. 済み（2026-12-22）：`check` と `lint` が `--project` のとき、全スレッドで 1 回だけ作った文法を共有する。3,000 行のプログラム 1 本のチェックは 1.09 s と 92 MB から 0.74 s と 80 MB に、64 本を 64 スレッドでは 4.5 GB から 1.3 GB に（[performance.md](../execution/performance.md#check-と-lint-は文法を-1-回だけ作る2026-12-22)）。
3. 1 の後も意味モデルが解析より遅ければ、変わった部分だけを作り直す。
4. レッド・グリーン木は今は作らない：縮められる解析の部分は 3,000 行で 1 サイクルの 12%、10,000 行で 2% 未満で、どの大きさでもモデルより小さい。1 と 3 の後に `measure.py` で測り直す。

## テストのプログラム（2026-12-23）

インタープリターと Java 実行時のテストが断片から `format!` で組み立てるプログラムに `analyze` を実行したところ、クラッシュもエラーも標準エラーへの出力もなかった。クラスの中の複数のプログラムが 1 つの id になることが分かり、修正した。

- 実行したもの：`cobaltite-interp` と `cobaltite-java` の 44 のテスト プログラムにある異なるプログラム 8,920 本を、テスト、形式、方言（パーサーが使った方言、なければ `mf`、`gc`、`ibm` のそれぞれ）ごとに 170 のプロジェクトにまとめ、オーバーフローを検査するデバッグ ビルドで 26,424 単位を解析した。
- 修正：クラスのファクトリ、オブジェクト、`CLASS-OBJECT` は名前が空で、リテラルで名付けたメソッド（`METHOD-ID. "started".`）も同じだったため、文やデータごと `program:ACCOUNT/` か `program:ACCOUNT//` になっていた。オーバーロードしたメソッドも 1 つの頂点だった。今は `ACCOUNT/CLASS-OBJECT/started()` と `SHOWS/OBJECT/show(V:S9(9):BINARY)` で、メソッドの名前にはシグネチャが入る（[プログラムの名前](graph-export/README.md#プログラムの名前)、形式 13）。`run` のカバレッジ ファイルも今は同じ ID を使う。`apps/cobaltite-cli/tests/analyze_sources.rs` で固定している。
- その後修正：プロジェクトの 2 つのファイルにある PROGRAM-ID が同じ 2 本のプログラムは同じ id だった。今は名前の後に単位が付く（`T@src/t.cbl`、[プログラムの名前](graph-export/README.md#プログラムの名前)）。
- `CLASS-OBJECT` を持つ Micro Focus のクラスは、`gc` と `ibm` のプロジェクトではプログラムがない。その構文にないためで、方言によるものであり欠陥ではない。

リポジトリのルートから繰り返すには：

```sh
tools/analyze-test-sources.sh [<folder>]
```

- 両 crate のテストを `COBALTITE_DUMP_SOURCES=<folder>/dump` で実行する。この変数があると、パーサーはファイルから来ないテキストをすべて `<test>/<format>[-<dialect>]/<hash>.cbl` に書く。
- 次にフォルダーごと、方言ごとにプロジェクトを作って `analyze` を実行する。失敗した実行はプログラムごとにやり直す。
- `<folder>/report.txt` には、失敗または panic した実行（プロジェクトが失敗したときは、各プログラムが単独では通っても載せる）、manifest のエラー、標準エラーへのあらゆる出力、1 つの単位に 2 回ある頂点 id、名前が空のプログラム id が並ぶ。1 つでもあればスクリプトは 1 で終わる。
- `<folder>` の既定は `$CARGO_TARGET_DIR/test-sources`。プログラムはコミットしない。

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
