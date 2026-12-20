# AI 開発ループ：サンプル プロジェクトでの演習

[English](../ai-loop.md) · [简体中文](../zh/ai-loop.md) · 日本語

AI が COBOL を開発するとき、`cobaltite` をフィードバックに使う。コードを直してから `check --json` と `lint --json`
で問題を読み、`format` でレイアウトを整え、`run --json` と `test --json` で結果を見て、カバレッジで実行されたものを確かめ、
`analyze` でデータベースのグラフを得る。このページは、架空のプロジェクト Harbor Books でこのループを、AI による 1 回の
変更の流れとして演習した記録である。プロジェクト、生成器、演習スクリプトは
[tools/ai-loop](../../tools/ai-loop/README.md) にあり、下の数値は
[tools/ai-loop/report/report.json](../../tools/ai-loop/report/report.json) のもの（main 1076befb3、デバッグ ビルド）である。

**結論。** ループのどの操作もサンプルで端から端まで動いた。変更のたびに AI は、終了コード、解析できる JSON、ID・位置・
COPY チェーンのそろった診断、COPY チェーンの付いた位置を持つカバレッジ、変わったユニットだけを書く増分の上位レイヤー
（プログラムを変えて 24 中 1 ユニット、copybook を変えて 24 中 7、copybook を壊して 24 中 6）を得る。デバッグ ビルドで
1 フェーズは約 8.6 から 12.4 秒、ほとんどは `check` と `lint`（各約 1.7 から 2.0 秒）にかかる。演習で次の欠陥が見つかった。

| 内容 | 担当 | 状態 |
|---|---|---|
| copybook 内の lowering エラー（`run.program.not-executable`）の `run --json`、`test --json` に `copy` がなかった | json 出力 | 本ブランチで修正：`cobaltite-ir` が copybook の行から COPY チェーンを付ける（6dd5fcab0） |
| `tools/arcadedb.sh` が ArcadeDB 26.12.1 を `arcadedb.server.restoreImportAllowLocalUrls` なしで起動し、`file://` URL の取り込みが HTTP 403 で失敗した | analyze（8a） | 本ブランチの `tools/arcadedb.sh` で修正（1fa4e5ca1）。`graph.rs` の無視されていた ArcadeDB テスト 2 本が通る |
| 基底レイヤーに `Copybook` 頂点も `COPIES` 辺もない。docs/graph-export.md には両方ある | analyze（8a） | 未修正。[todo.md](../todo.md#ai-loop-rehearsal-2026-12-20) に記載 |
| ファイルと表の辺のラベルが `READs`、`WRITEs` で、文書の `READS`、`WRITES` と違う。MFUnit の組込みルーチン `MFU_ASSERT_FAIL_Z` の呼び出しで `source` のない、`analysed: false` の `Program` ができる | analyze（8a） | 未修正。todo に記載 |
| `format --project .` が拒否される：`--project is only for check, lint, run, ir, sql, java, compile, export, find and analyze` | formatter（8f） | 未修正。todo に記載 |
| バッチ 133 の新しい規則 `lint.sql.unchecked` が SQL プログラムに 7 件の警告を出した | サンプル | 修正：SQL プログラムに `WHENEVER SQLERROR GO TO SQL-ERROR` を追加（be35cece8） |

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
3. `cobaltite format --check <sources>`。変わるファイルがあれば `format`、そのあと再度 `--check`
4. `COBALTITE_COVERAGE=destfile=...,append=false,sessionid=...` を付けた
   `cobaltite run --json --project . --input input/ORD001.toml <sources>`、続いて `cobaltite coverage report` を
   text、LCOV、JaCoCo XML、Cobertura の 4 形式
5. 3 本のテスト スイートそれぞれに `cobaltite test --json --project . -report:noprintfile <suite> <呼ぶプログラム>`
6. `cobaltite analyze --project . -o <dir>`、前のフェーズがあれば `analyze --base <前>/manifest.json`
7. ArcadeDB：最初のフェーズで `tools/arcadedb.sh`、`IMPORT DATABASE`、`schema.sql`、9 本のクエリ。他のフェーズは
   上位レイヤーの `apply.sql` を実行し、変更を示すクエリ

各ステップで、終了コード、時間、JSON が解析できるか、診断の ID・重大度・位置、すべての位置に `file`、`line`、`column`、
`copy` があるか、copybook の診断の数と COPY チェーンが空でないものの数、カバレッジの数、グラフの頂点と辺、上位レイヤーが
書いたユニット、クエリの行を記録する。

### フェーズ

| フェーズ | 変更（AI が書いたとおりに書き、`format` で整える） | check | lint | format | run | test | analyze |
|---|---|---|---|---|---|---|---|
| initial | 生成したまま | 0 | 0 | 24 件が変わる、整える | 0 | 3 スイート合格 | 0 |
| change-program | ORD010：300.00 以上は送料無料 | 0 | 0 | 0 | 0 | 合格 | 0 |
| change-copybook | ORDHEAD：ORD-CLASS のあとに `05 ORD-PRIORITY` | 0 | 0 | 0 | 0 | 合格 | 0 |
| delete-program | ORD009 を削除。ORD003 は呼ばない。TESTORD の期待を 75.00 に | 0 | 0 | 0 | 0 | 合格 | 0 |
| add-program | 新規 ORD012 SURCHARGE（優先 R は 5.00 増）。ORD001 が優先度を読み呼ぶ。注文 2 を優先に（レポートは $71.75 から $76.75 に） | 0 | 0 | 2 件が変わる（ORD001、ORD012）、整える | 0 | 合格 | 0 |
| mistake-in-copybook | ORDLINE：`PIC 9(3` でピリオドなし | 1 | 1 | 0 | 1、`not-run` | TESTMATH、TESTFMT 合格、TESTORD 36 | 0 |
| fixed | ORDLINE を `PIC 9(3).` に戻す | 0 | 0 | 0 | 0 | 合格 | 0 |

`format --check` は AI が整えていないファイルを並べる（最初 24 件、add-program で 2 件）。`format` で書き換えたあとの
`--check` は 0 で、冪等性も示す。

### 時間

EC2 のビルド マシン（c7a.32xlarge）のデバッグ ビルド、単位は秒。コマンドの初回はバイナリをディスクから読む時間も含む。

| ステップ | 時間 |
|---|---|
| `check --json` | 1.68 から 1.95 |
| `lint --json` | 1.67 から 2.03 |
| `format --check` | 0.73 から 0.76 |
| `format`（その場で） | 0.74 から 0.75 |
| `COBALTITE_COVERAGE` 付きの `run --json` | 0.76 から 0.77 |
| `coverage report`、各形式 | 0.006 |
| `test --json`、スイート 1 本 | 0.56 から 0.62 |
| `analyze`（全体：24 ユニット、3428 行） | 0.63 から 0.67 |
| `analyze --base`（前のフェーズからの上位レイヤー） | 0.60 から 0.63 |
| `IMPORT DATABASE`（基底、`schema.sql` 込み） | 0.27 + 0.84 |
| 上位レイヤーの `apply.sql` | 0.15 から 3.03 |
| ArcadeDB のクエリ 1 本 | 0.001 から 0.007 |
| 1 フェーズ | 8.6 から 12.4 |
| 7 フェーズ全体 | 74.4 |

ArcadeDB の起動は、設定付きのコンテナーがすでに動いていれば 0.07 秒、起動し直すなら 4.4 秒。`apply.sql` の時間は上位
レイヤーの大きさに従う。プログラム 1 件なら 90 文（0.15 秒）、削除の 10 ユニットなら 2164 文（3.0 秒）。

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

主プログラムを `COBALTITE_COVERAGE` 付きで `run --json` すると、24 プログラム、382 文、96 分岐、54 決定（C2 の条件と
MC/DC のベクトルを含む）、11 手続きのファイルが書かれる。543 の位置すべてに `file`、`line`、`column`、`copy` があり、
ORD001 が手続き部にコピーした `copy/FOOTER.cpy` の 6 文すべてに COPY チェーンがある。`coverage report` の text、LCOV、
JaCoCo XML、Cobertura は各 6 ミリ秒。copybook の行は copybook として報告され、docs/coverage.md のとおり。

ここでは試していない：`compile --coverage` と Java プログラムのカバレッジ（後者はまだ main にない）。

### グラフと ArcadeDB

生成したプロジェクトの `analyze` は 24 ユニット、3428 行を書く。25 Program（プロジェクトの 24 と、出所のない、
`analysed: false` の mfunit.cpy の組込みルーチン `MFU_ASSERT_FAIL_Z`）、11 Paragraph、382 Statement、157 BasicBlock、
448 DataItem、2 FileDescription、2 File、5 Table、13 Column。辺は CONTAINS 393、HAS_BLOCK 157、FLOWS_TO 172、
PERFORMS 5、DEFINES 197、HAS_PART 253、REDEFINES 1、OVERLAPS 1、ASSIGNED_TO 2、HAS_RECORD 2、USES 508、REACHES 480、
READs 8、WRITEs 10、CALLS 30、PASSES 164 で、合計 2383。位置を持つ頂点はすべて `file`、`line`、`column`、`copy` を
持ち、copybook の 208 頂点すべてに COPY チェーンがある。存在しない頂点を指す辺はなく、頂点は辺より前に来る。

docs/graph-export.md が挙げている `Copybook` 頂点と `COPIES` 辺はない：ORD001 の copybook を問い合わせても空である。
ファイルと表の辺のラベルは小文字の s の `READs`、`WRITEs` で、文書は `READS`、`WRITES` と書いている。

基底レイヤーは、サーバー エンドポイントで `IMPORT DATABASE orders_drill file:///import/orders_drill.ndjson` により
ArcadeDB 26.12.1 に入る（1.1 MB で 0.27 秒）。サーバーは `-Darcadedb.server.restoreImportAllowLocalUrls=true` で起動して
いる必要があり、`tools/arcadedb.sh` は今それを設定する。設定なしではサーバーは `file://` URL を拒否する（HTTP 403、
`RestoreImportUrlNotAllowedException`）。設定ありで graph.rs の無視されたテスト 2 本が通る。`schema.sql`（160 文）は
0.84 秒。基底の 9 本のクエリは各 0.001 から 0.007 秒。

| クエリ | 答え |
|---|---|
| プログラムの数 | 25 |
| ORD001 が呼ぶプログラム | ORD002、ORD003、ORD004、ORD005、ORD006、ORD008、ORD011、SQL001、SQL003、SQL004、SQL005 |
| UTIL002 を呼ぶユニット | `src/batch/ORD008.cbl`、`src/tests/TESTMATH.cbl` |
| CUSTOMER を読む文 | 1 |
| ORD001 の copybook | なし（`COPIES` 辺がない） |
| ORD001 の case が `at-end` のブロック | 1 |
| ORD003 の LINE-AMOUNT を使う文 | `statement:ORD003//#2` |
| 表 | AUDIT_LOG、CUSTOMER、ORDER_HEADER、ORDER_LINE、STOCK |
| 出所のないプログラム | `program:MFU_ASSERT_FAIL_Z` |

### 増分レイヤー：何を計算し直すか

`analyze --base <前のフェーズ>/manifest.json` は前のフェーズからの差分を測る。上位レイヤーはユニットを `changes.json` に
並べ、変わったユニットと追加したユニットだけに `units/<unit>.jsonl` を書く。演習は両者が一致することを確かめた。その
`apply.sql` は前のフェーズの上位レイヤーのあとに同じデータベースへ適用し、クエリが各変更を示した。

| フェーズ | `changed` | `added` | `removed` | 理由 | `analyze --base` |
|---|---|---|---|---|---|
| change-program | ORD010 | | | 変更したプログラム | 0.60 秒、1 ユニット |
| change-copybook | ORD001、ORD002、ORD003、ORD004、ORD008、ORD011、TESTORD | | | ORDHEAD をコピーする 7 ユニット | 0.63 秒、7 ユニット |
| delete-program | ORD001 から ORD008、ORD011、TESTORD | | ORD009 | ORD003 と TESTORD は本当に変わった。他の 8 つは `src/batch` から copybook を探すため、そのフォルダーの一覧が変わった | 0.61 秒、10 ユニット |
| add-program | ORD001 から ORD008、ORD011 | ORD012 | | ORD001 が変わった。他の 8 つは上と同じ | 0.61 秒、10 ユニット |
| mistake-in-copybook | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | ORDLINE をコピーする 6 ユニット | 0.61 秒、6 ユニット |
| fixed | ORD001、ORD002、ORD003、ORD005、ORD008、TESTORD | | | 同じ 6 ユニット | 0.61 秒、6 ユニット |

つまり、プログラムを変えると 24 中 1 ユニット、copybook を変えるとコピーするユニットだけを計算し直す。`src/batch` に
プログラムを追加または削除すると、COPY を持つ同じフォルダーのユニットも計算し直される。ユニットの key は copybook を探す
フォルダーの一覧をハッシュし、その一覧に copybook 以外のファイルも含まれるからである。add-program では変わっていない 8
ユニット（ORD005 など）がこれに当たる。一覧を copybook の拡張子だけにすれば、これらは変わらずに済む。上位レイヤーの
manifest は基底のものを含めプロジェクトの全ユニットを並べ、`units/` には書いたユニットだけが入る。

ArcadeDB の上位レイヤーも同じく動いた。`apply.sql` のあと、ORD010 の IF のテキストは `300.00`、ORD001 には
`data:ORD001/ORD-HEADER.ORD-PRIORITY` があり、ORD009 がないときのプログラム数は 24、追加のあとは `program:ORD012` が
あった。

### テスト ランナーが求めるソース

`cobaltite test` は 1 つ目のソースをテスト スイート、後ろのソースをそれが呼ぶプログラムとする。他のテスト スイートも
渡すと終了コード 42 になる：`not supported: MFUT_MoneyText in TESTFMT, which is not the first program, the test suite; no
page tells whether the runner looks in other programs`。すべてのテストを走らせる AI は、スイートごとに呼ぶプログラムを
渡す。

## 再実行

```sh
python3 tools/ai-loop/gen.py --check
python3 tools/ai-loop/drill.py --binary target/debug/cobaltite --work /tmp/ai-loop-drill --report tools/ai-loop/report
```

演習には Python 3、ArcadeDB には sudo 付きの Docker が要る（`--no-arcadedb` で省ける）。
