# グラフ出力：制御フローとデータフローの JSON lines（形式 13）

`cobaltite analyze` が書く JSON lines です。各プログラムの制御フローとデータフローをグラフ データベース向けに出力します。

関連：[ai-loop](ai-loop.md) · [json](json.md) · [performance](performance.md) · [文書の目次](README.md#文書の目次)

状態：形式 13（2026-12-23：形式 12 で、クラスのファクトリ、オブジェクト、`CLASS-OBJECT`、メソッドに固有の ID を付けたもの。[ID](#id) を参照。形式 12 は 2026-12-22：IBM MQ の呼び出しを加えた形式 11 で、`REACHES` を共有の `Definitions` 頂点経由にしたもの。[データフロー](#データフロー)を参照）、2026-12-21 実装（サイズと速度は[圧縮と速度](#圧縮と速度)を参照）。各部分はその出力をテストが固定している（[テスト](#テスト)を参照）。

`cobaltite analyze` は、プロジェクトの各プログラムについて文単位の制御フローグラフとデータフローを出力し、プログラム同士をつなぐ呼び出し・ファイル・表・CICS データも出力する。出力は型付きの頂点と型付きの辺からなるグラフで、1 行に 1 つの JSON オブジェクトを書く。グラフデータベース向けである。ArcadeDB に合わせて設計しており、下層は ArcadeDB の Neo4j インポーターが読める形式である。

- [コマンド](#コマンド)
- [層](#層)
- [行の形式](#行の形式)
- [ID](#id)
- [位置](#位置)
- [頂点](#頂点)
- [辺](#辺)
- [制御フロー](#制御フロー)
- [データフロー](#データフロー)
- [プログラム間](#プログラム間)
- [不明](#不明)
- [単位、キー、マニフェスト](#単位キーマニフェスト)
- [上層](#上層)
- [制御レベル](#制御レベル)
- [要約レベル](#要約レベル)
- [1 本のプログラムへのドリルダウン](#1-本のプログラムへのドリルダウン)
- [ArcadeDB への取り込み](#arcadedb-への取り込み)
- [圧縮と速度](#圧縮と速度)
- [テスト](#テスト)
- [既存の解析との関係](#既存の解析との関係)

## コマンド

```
cobaltite analyze --project <dir> -o <base> [--level full|summary] [--compress gzip|none]
cobaltite analyze --project <dir> --base <base>/manifest.json -o <upper> [--whole-callers] [--apply-sql]
```

- `--project <dir>`：プロジェクトとその設定 `cobaltite.toml`。`export`、`find` と同じく、ソース、方言、形式、エンコーディング、copybook のパス、SQL プリコンパイラ、CICS を含む。
- `-o <dir>`：出力フォルダ。毎回書き直し、元の内容は消える。
- `--base <manifest>`：上層、つまりその下層との差分を出力する。この指定がなければ下層、つまりプロジェクト全体を出力する。
- `--whole-callers`：上層で、他のプログラムとの辺が変わったプログラムを単位ごと丸ごと出力する。索引ツールがプログラム単位でしか置き換えられない場合に使う。
- `-j, --jobs <n>`：同時に解析するファイルの数。1 ファイルに 1 スレッド（既定は CPU ごとに 1 つ、最大 12。各スレッドが約 128 MB の構文解析結果を持つので、利用可能なメモリの半分かつ 1.5 GB 以内）。`check` と同じく、数が違っても出力は同じである。
- `--compress gzip|none`：既定は `gzip`：`graph.ndjson.gz` と `upsert.jsonl.gz` が gzip である（8 MB ごとのメンバーをスレッドで圧縮するので、`-j` がいくつでもバイト列は同じ）。ArcadeDB 26.12.1 の `IMPORT DATABASE` は `.gz` を取り込めるが、`.zst` は読めない。`none` は普通の `graph.ndjson` と `upsert.jsonl` を書く。
- `--level full|control|summary`：既定は `full`、グラフ全体。`control` はデータの到達定義（`Definitions` 頂点と `DEFINES_INTO`、`REACHES` の辺）を除いたグラフ全体である（[制御レベル](#制御レベル)）。`summary` はプログラム、ルーチン、copybook、ファイル、ファイル記述、表、列、コンテナ、トランザクション、節、段落、CALL と EXEC CICS の文だけを書き、プログラムと節・段落の間の CONTAINS、COPIES、ファイル記述への DEFINES、ASSIGNED_TO、STARTS、CALLS、RUNS を書く：ほかの文、基本ブロック、データ項目、`Definitions`、DEFINES_INTO、REACHES、USES、PASSES はない（[要約レベル](#要約レベル)）。レベルはマニフェストに記され、下層は同じレベルでしか使えない。
- `--apply-sql`（`--base` とともに）：`delete.jsonl` と `upsert.jsonl` のための ArcadeDB スクリプト `apply.sql` も書く。この指定がなければ書かない。
- `--program <name>`：1 本のプログラムだけの下層を書く。そのソースファイルの単位を `full` レベルで書く（[1 本のプログラムへのドリルダウン](#1-本のプログラムへのドリルダウン)）。
- `--stats`：グラフの行数とバイト数を頂点と辺の型ごとに、大きい順に表示する。
- `--units-plain`：単位のファイルをバイナリの `.cgu.gz` ではなく普通の `.jsonl` で書く（デバッグ用）。

出力を書けたときの終了コードは 0 である。解析できなかったプログラムがあっても同じで、それらは理由とともにマニフェストに載る（[不明](#不明)を参照）。

## 層

索引ツールはグラフを層で持つ：

- **下層**：プロジェクト全体。`analyze -o <base>` で作り、1 回だけ取り込む。
- **上層**：ある下層との差分だけを持つ。`analyze --base` で作る。前回の実行との差分ではなく、各上層は指定した下層から測る。上層は捨てて、同じ下層から作り直してよい。

ID は両方の層で同じなので、上層は下層の頂点と辺を ID で置き換える。

## 行の形式

各行は 1 つの JSON オブジェクトで、Neo4j の APOC エクスポート（`apoc.export.json.all`）の形式に従う。ArcadeDB の Neo4j インポーターはこの形式を読む（ArcadeDB マニュアル 26.11.1、§7.5 "Neo4j Importer" と §7.5.12 "Importing a Neo4j database"）。

頂点：

```json
{"type":"node","id":"paragraph:PAYROLL//MAIN","labels":["Paragraph"],"properties":{"unit":"src/payroll.cbl","name":"MAIN","file":"src/payroll.cbl","line":12,"column":8,"end_line":20,"end_column":30}}
```

辺：

```json
{"type":"relationship","id":"e0a1b2c3d4e5f6a7","label":"PERFORMS","start":{"id":"statement:PAYROLL//MAIN#3","labels":["Statement"]},"end":{"id":"paragraph:PAYROLL//CALC","labels":["Paragraph"]},"properties":{"id":"statement:PAYROLL//MAIN#3 PERFORMS paragraph:PAYROLL//CALC","unit":"src/payroll.cbl","thru":"paragraph:PAYROLL//CALC-END"}}
```

規則：

- 頂点のラベルは 1 つで、その型を表す。
- キーは APOC の順に書く：まず `type`、次に `id`、そのあと残りのキー。ArcadeDB の `IMPORT DATABASE` は、ファイルに `"type":"node","id":"` という文字列があるときだけ Neo4j のエクスポートとして扱う（ArcadeDB 26.12.1 で試した）。そのため、キーをアルファベット順に並べると取り込めない。
- 頂点の APOC の `id` はこちらの ID である。インポーターはこれで辺を頂点につなぎ、頂点のプロパティ `id` に入れる。そのため頂点の `properties` には `id` を書かない（書くとインポーターが `_id` に名前を変える）。
- 辺の APOC の `id` は短いローカルなキーにすぎない：`e` とファイル内でのその辺の番号（`e1`、`e2`……）で、書く順に数える。こちらの辺 ID はプロパティ `id` にあり、インポーターは辺のプロパティをそのまま保つ。（単位ファイルでは辺 ID の FNV-1a ハッシュを 16 桁の 16 進数で持つ。[単位ファイル](#単位ファイル)を参照。）インポーターのレコード ID（RID）は内部のものなので使わない。
- 値が空のプロパティ（空のリスト、空文字列、false。ただし `found` と `analysed` は false も書く）は書かない。
- プロパティは平らで、文字列・数・真偽値・文字列のリストに限る。APOC のエクスポートには map がないので、位置はいくつかのプロパティに分けて書く（[位置](#位置)）。
- 値が空のプロパティは省く：空のリスト、空文字列、`null`、および `found` と `analysed` 以外の `false`（COPY 文のない位置には `copy` が付かない）。
- 1 つのファイルでは、すべての頂点がすべての辺より前に来る。APOC のエクスポートと同じである。
- プログラムの頂点と辺はどれもプロパティ `unit`（属する単位）を持つ（[単位](#単位キーマニフェスト)）。プログラム間で共有する頂点（ファイル、表、列、copybook、コンテナ）は `"unit":"shared"` である。

## ID

ID は `<kind>:<name>` と書く。kind によって型の違う ID を分ける。たとえば入れ子のプログラム `program:A/B` と節 `section:A/B` を区別できる。名前は COBOL が比べるとおり大文字で書く。

| kind | 名前 | 例 |
|---|---|---|
| `program` | PROGRAM-ID。入れ子のプログラムは `OUTER/INNER`。クラス、メソッド、重なる名前は[プログラムの名前](#プログラムの名前)を参照 | `program:PAYROLL`、`program:SHOWS/OBJECT/show(V:S9(9):BINARY)` |
| `section` | `PROG/SECTION` | `section:PAYROLL/MAIN-SECTION` |
| `paragraph` | `PROG/SECTION/PARA`。どの節にも属さない段落は節名を空にして `PROG//PARA` | `paragraph:PAYROLL//MAIN` |
| `statement` | `<段落名>#<n>`：段落の n 番目の文（1 から数え、入れ子の文も本文の順に数える） | `statement:PAYROLL//MAIN#3` |
| `block` | `block:` の後に最初の文の ID。文のない段落の入口は `#0` | `block:PAYROLL//MAIN#3` |
| `data` | `PROG/` と修飾名。いちばん外側から `.` でつなぐ。FILLER は `FILLER~n`（その集団の n 番目、1 から） | `data:PAYROLL/EMP-REC.EMP-NAME` |
| `fd` | `PROG/` と SELECT のファイル名 | `fd:PAYROLL/EMP-FILE` |
| `file` | ASSIGN の外部名（プログラムの書いたとおり） | `file:EMPFILE` |
| `table` | SQL の書いた表名。スキーマが書いてあれば付ける | `table:HR.EMPLOYEE` |
| `column` | 表と列 | `column:HR.EMPLOYEE.SALARY` |
| `copybook` | copybook のパス。プロジェクトからの相対パス | `copybook:copy/emprec.cpy` |
| `container` | チャネルとコンテナ。CICS のリテラルから取る | `container:PAYCHAN/RATES` |
| `transaction` | CICS のトランザクション ID | `transaction:PAY1` |
| `definitions` | データ項目の `data` ID での名前、`#`、集合の書き込みのハッシュの 16 桁の 16 進数（[データフロー](#データフロー)） | `definitions:PAYROLL/EMP-REC.EMP-NAME#3ea514e648d761b4` |

文の ID：

- 手続き部の最初の段落より前の文は、名前が空の段落に属する：`PROG//#1`。
- 宣言部分（declaratives）の節の文も、ほかの文と同じく段落名にその節を含む。
- ほかの段落が変わっても文の ID は変わらない。段落の中の変更で動くのは、その段落でそれより後の文の ID だけである。

辺の ID は `<from id> <LABEL> <to id>` と書く。同じラベルの辺が 2 本、同じ 2 つの頂点を結ぶときは、ラベルの後に辺の case を付ける：`block:P//A#1 FLOWS_TO[false] block:P//B#1`。

### プログラムの名前

ID の中のプログラムの名前は、その PROGRAM-ID、CLASS-ID などを大文字にしたもので、前にそれを含むプログラムの名前が付く。そのような名前がないプログラムや同じ名前のプログラムは、次のように名付ける。`run` のカバレッジも同じ名前を使う（[coverage.md](coverage.md#ファイル)）。

- クラスのファクトリ、オブジェクト、クラス オブジェクト（Micro Focus の `CLASS-OBJECT`、Object COBOL 4.1 の lrooxt 17.4）は `FACTORY`、`OBJECT`、`CLASS-OBJECT`。Micro Focus のインデクサーは `INDEXER`。何も名前を与えないプログラムは種類で名付ける（`PROGRAM`、`METHOD`、`PROPERTY`、`ITERATOR`）ので、`/` で終わる ID はない。
- メソッドは名前とシグネチャ：USING のパラメーターの型をそれぞれ `[V:|O:]<picture>[:<usage>][[n]]`（BY VALUE、BY OUTPUT。集団項目は `G<バイト数>`）と書く。例：`show(V:S9(9):BINARY,V:X)`。RETURNING は含まない。Enterprise COBOL のシグネチャと同じである（6.4 Language Reference、"Method signature" p. 111、"Method overloading" p. 112）。そのため、オーバーロードを追加、削除、移動しても他の ID は変わらない。
- リテラルで書いたメソッド名は大文字小文字をそのまま保つ。Enterprise COBOL は「大文字小文字を区別して」処理する（p. 111）。Micro Focus が呼び出すメソッド名を小文字にするのは OOCTRL(+F) のときだけで、Java のためである（HRLHLHOOXT01）。
- 名前の中の `%`、`/`、`~`、`,`、`@` は `%25`、`%2F`、`%7E`、`%2C`、`%40` と書く。そのため `@<unit>` の `@` が名前の一部になることはない：リテラルの `PROGRAM-ID. "P@X.CBL".` は `P%40X.CBL` で、単位 `X.CBL` の `P` ではない。
- 1 つのソース ファイルの中で、同じプログラムの中または最上位で前と同じ名前のプログラムは `NAME~n`（その名前の n 番目、2 から）。これは PROGRAM-ID が同じ最上位のプログラム 2 本か、シグネチャが同じメソッド 2 つ（Enterprise COBOL は受け付けない、p. 112）のときだけ起きる。
- 1 つのプロジェクトの 2 つのファイルで PROGRAM-ID が同じ 2 本のプログラムには、次のように `@<unit>` を付ける。

プロジェクトの別々のファイルに同じ id のプログラムが 2 つあるときは、単位（ファイルのパス）で区別する：`program:PAYROLL@src/old/payroll.cbl`。ほかのファイルにないプログラムは id がそのまま。

- 対象：ほかのプログラムの中になく、プロジェクトの別のファイルにも同じ id があるプログラム。そのすべてに `@<unit>` を付け、元の id のまま残るものはない。そのため、どのファイルが先にあったかで id は変わらない。
- 位置：いちばん外側のプログラムの名前の後で、その下のすべての id に付く：`paragraph:PAYROLL@src/old/payroll.cbl//MAIN`、`data:PAYROLL@src/old/payroll.cbl/EMP-REC`、`program:PAYROLL@src/old/payroll.cbl/INNER`、シグネチャ付きのメソッドは `program:SHOWS@src/shows.cbl/OBJECT/show(V:X)`。各頂点の `unit` がそのパスなので、`@` と単位を取り除けば付かない id になる。
- `~n` との関係：1 つのファイルの同名の 2 つのプログラムは `NAME` と `NAME~2`（上記）で、`@<unit>` はほかのファイルがあるときだけ付く。`src/t.cbl` に `T` が 2 つ、`src/t2.cbl` に 1 つあれば、id は `T@src/t.cbl`、`T~2`、`T@src/t2.cbl` になる：`~n` はファイルの中で数え、`@<unit>` はファイルを区別する。
- マニフェストの `programs` はこれらの id で載せる。このようなプログラムの要約には `plain`（`@<unit>` のない id）がある。
- その名前の CALL と、それを書いた CICS トランザクションは、そのそれぞれにつながり、`ambiguous` を持つ（[プログラム間](#プログラム間)）。
- 同じ id の 2 つ目のプログラムを加えると、1 つ目の単位が変わる：その id に `@<unit>` が付く（[上層](#上層)）。それを削除すると、残った方は元に戻る。
- このような名前の `analyze --program NAME` はエラーになり、単位を挙げる。`--program NAME@<unit>` で 1 つを選ぶ（[1 本のプログラムへのドリルダウン](#1-本のプログラムへのドリルダウン)）。
- `run --coverage --project <dir>` も同じ id を書く（[coverage.md](coverage.md#ファイル)）。

## 位置

ソースから来た頂点は次のプロパティを持つ：

| プロパティ | 意味 |
|---|---|
| `file` | テキストのあるファイル。プロジェクトのルートからの相対パスで、`/` で区切る。copybook の中のテキストならその copybook |
| `line`、`column` | 最初の文字。どちらも 1 から数える。column は物理行での文字の桁（固定形式の 8 桁目は 8）で、バイトではなく文字で数える |
| `end_line`、`end_column` | 最後の文字（含む）。ないときは書かない |
| `copy` | そのテキストを持ち込んだ COPY 文の連鎖。いちばん外側が先で、各要素はその COPY 文の `file:line:column`。copybook から来たのでないテキストは `[]` |

`check`、`run`、`test` の JSON とカバレッジの出力も同じ書き方を使う。そちらではオブジェクトとして書く（`{"file":..., "line":..., ..., "copy":[{"file":...,"line":...,"column":...}]}`）。プロパティを平らにするのはここだけである。

## 頂点

| 型 | 何か | `id`、`unit`、位置のほかのプロパティ |
|---|---|---|
| `Program` | プログラム（入れ子のものも含む） | `name`、`source`（そのファイル）、`dialect`、`entries`（ENTRY 名）、`using`（仮引数の ID、順に）、`analysed`（解析に失敗したら false） |
| `Section` | 手続き部の節 | `name`、`declarative` |
| `Paragraph` | 段落 | `name` |
| `Statement` | 文 | `verb`（`MOVE`、`EXEC SQL`、`EXEC CICS` など）、`text`（書かれたとおりのソース、200 文字まで、トークンの順に作る：トークンの間に続く空白、改行、注釈は空白 1 つ、間に何もないトークンはつなげたまま（`G-1`、`A-1B (3:2)`）、継続された語やリテラルは 1 つにまとめ、COPY REPLACING や REPLACE の置き換え後のテキストは置き換えた位置に置く（`(TAG)-WEEK` は `PAYROLL-WEEK`））、`ends`（STOP RUN、GOBACK、EXIT PROGRAM のとき `stop-run`、`goback`、`exit-program`）、`mqi`（IBM MQ の CALL：`MQOPEN` など。[IBM MQ](#ibm-mq)）、`bytes`（`text` のある文字のソースでのコードがテキストから分からないとき。[二つのコードを持つ文字](#二つのコードを持つ文字)） |
| `BasicBlock` | 続けて実行される文の並び | `statements`（その文の ID、順に） |
| `DataItem` | データ記述項 | `name`、`level`、`section`（`file`、`working-storage`、`local-storage`、`linkage` など）、`picture`、`usage`（`display`、`binary`、`packed`、`national` など）、`occurs`（最大回数）、`occurs_depending`、`redefines`（ID）、`offset`、`length`、`offset_varies`（[データフロー](#データフロー)） |
| `Definitions` | データ項目の、その読み取りに届く書き込みの集合（[データフロー](#データフロー)） | `item`（データ項目の ID）。位置はない |
| `FileDescription` | プログラムのファイル（SELECT と FD） | `name`、`organization`（ないときは `sequential`）、`access`（ないときは `sequential`）、`assign`（書いたとおり）、`sort` |
| `File` | 外部ファイル。プログラム間で共有 | `name` |
| `Table` | SQL の表またはビュー | `name`、`schema` |
| `Column` | 表の列 | `name` |
| `Copybook` | COPY 文が指す copybook | `path`（プロジェクトからの相対パス。cobaltite に付属するものは `<builtin>/...`）、`found`、`builtin`。見つからなかったものは書かれたとおりの `name` と `library` も持つ |
| `Routine` | CALL が指す実行時のルーチン：Micro Focus Unit Testing Framework、DL/I、Pro*COBOL のルーチン、IBM MQ の呼び出し | `name`、`kind`（`unit-test`、`dli`、`oracle`、`mq`）、`mq` では `page`（IBM MQ リファレンスのページ） |
| `Container` | CICS のコンテナ | `channel`、`name` |
| `Transaction` | CICS のトランザクション | `name` |

### 二つのコードを持つ文字

`Statement` の `text` に、テキストをエンコードして得られるコードとは別のコードをソースで持つ文字があるとき、`bytes` を持つ。ファイルのエンコーディングで書いたテキストを、ソースのコードのまま 16 進（1 バイトに大文字 2 桁）で表したもの。そのような文字がなければ `bytes` はなく、ほかのプログラムの行は以前と同じである。

- Shift_JIS では ≒ が X'8790'（NEC 13 区）と X'81E0'（JIS X 0208）、纊 が X'ED40'（NEC 選定 IBM 拡張）と X'FA5C'（IBM 拡張）で、デコードするとそれぞれ一つの文字になる。Micro Focus では二つのコードは二つの文字である（HRLHLHDBCS0ZU902。[input.md](input.md#ソースのエンコーディング)）。
- エンコードして得られるコードは WHATWG Encoding Standard のもの：≒ は X'81E0'、纊 は X'FA5C'。X'81E0' の `MOVE '≒' TO A` には `bytes` がなく、X'8790' のものには `bytes` `4D4F5645202787902720544F2041` がある。
- `bytes` は `text` と同じ文字（200 文字まで）を表し、間は空白 1 つ（X'20'）。一つのリテラルが両方のコードを持つこともある。copybook から来た文は copybook のコードを持つ。
- そのような文字のコードが分からないときも `bytes` はない：トークンの残りと別のエンコーディングのファイルの文字、読み込みで自分のバイトが見えなかった文字。ID と名前はテキストのまま。
- 単位のキーはそのファイルのバイトのハッシュなので（[単位、キー、マニフェスト](#単位キーマニフェスト)）、コードだけを変えても単位は変わる。変えていない単位のキーと行はそのまま。

## 辺

| ラベル | 始点 | 終点 | プロパティ | 単位 |
|---|---|---|---|---|
| `CONTAINS` | Program、Section、Paragraph | Section、Paragraph、Statement、入れ子の Program | `order` | プログラム |
| `HAS_BLOCK` | Paragraph。段落にない文は Section か Program | BasicBlock | | プログラム |
| `FLOWS_TO` | BasicBlock | BasicBlock | `case`（[制御フロー](#制御フロー)） | プログラム |
| `PERFORMS` | Statement（PERFORM、SORT、MERGE、XML PARSE、WHENEVER ... DO PERFORM のある EXEC SQL） | Paragraph または Section | `thru`（ID）、`loop`（`once`、`times`、`until`、`varying`）、`test`（`before`、`after`。`once` にはない） | プログラム |
| `DEFINES` | Program | DataItem（01、77、66 レベル）、FileDescription | | プログラム |
| `HAS_RECORD` | FileDescription | DataItem | | プログラム |
| `HAS_PART` | DataItem | DataItem | `order` | プログラム |
| `REDEFINES` | DataItem | DataItem | | プログラム |
| `OVERLAPS` | DataItem | DataItem | | プログラム |
| `USES` | Statement | DataItem | `access`（`read`、`write`、`update`、`length`、`any`）、`implicit`、`mq_parameters`（[IBM MQ](#ibm-mq)） | プログラム |
| `DEFINES_INTO` | Statement（書き込み） | Definitions | | プログラム |
| `REACHES` | Definitions | Statement（読み取り） | | プログラム |
| `READS`、`WRITES` | Statement | FileDescription、Table、Column、Container | `host`（ホスト変数の ID）、`into`、`from` | プログラム |
| `ASSIGNED_TO` | FileDescription | File | | プログラム |
| `COPIES` | Program | Copybook | COPY 文の位置（`file`、`line`、`column`。copybook の中なら `copy` も） | プログラム |
| `CALLS` | Statement | Program、Routine | `static`（呼び先がリテラルなら true）、`via`（`call`、`link`、`xctl`、`start`） | links |
| `PASSES` | DataItem | DataItem | `order`、`passing`（`reference`、`content`、`value`、`commarea`）、`statement`（CALL の ID） | links |
| `STARTS` | Statement | Transaction | | プログラム |
| `RUNS` | Transaction | Program | | links |

## 制御フロー

`FLOWS_TO` の辺はそれぞれ `case` を持つ：

| case | どこで |
|---|---|
| `next` | 本文で次のブロック、または分岐のある文の後のブロック |
| `true`、`false` | IF |
| `when:<n>`、`when:other` | EVALUATE の n 番目の WHEN（1 から）。SEARCH の WHEN |
| `at-end`、`not-at-end` | READ、RETURN、SEARCH |
| `invalid-key`、`not-invalid-key` | READ、WRITE、REWRITE、DELETE、START |
| `size-error`、`not-size-error` | 算術文 |
| `overflow`、`not-overflow` | STRING、UNSTRING、CALL ON OVERFLOW |
| `exception`、`not-exception` | CALL、ACCEPT、DISPLAY、XML、JSON、INVOKE |
| `eop`、`not-eop` | WRITE AT END-OF-PAGE |
| `escape`、`not-escape` | ACCEPT ON ESCAPE |
| `no-data`、`with-data` | RECEIVE |
| `catch`、`finally` | TRY |
| `go-to` | GO TO |
| `go-to:<n>`、`go-to:other` | GO TO DEPENDING ON の n 番目の手続き名（1 から）。値が範囲外なら `other` |
| `altered` | ALTER で変わりうる GO TO。いずれかの ALTER が設定する飛び先ごとに 1 本 |
| `perform` | PERFORM から、実行される手続きの最初のブロックへ |
| `return` | 実行される手続きの最後のブロックから、PERFORM の後のブロックへ |
| `loop`、`loop-exit` | PERFORM TIMES、UNTIL、VARYING の判定。ループへ戻る辺と、ループから出る辺 |
| `sqlerror`、`sqlwarning`、`notfound` | EXEC SQL。そのとき有効な WHENEVER による |
| `cics:<condition>` | EXEC CICS。HANDLE CONDITION または RESP による |
| `declarative` | 文から、その文のために実行されうる USE 手続きへ |

`FLOWS_TO` の出る辺がないブロックは、実行単位かプログラムを終える。その最後の文は `ends` を持つ。

辺の作り方：

- case は、制御フローの解析が各つながりを作るときに記録したもの（`cobaltite_semantics::flow::Case`）である。エクスポートはテキストから推測しない。
- ブロックが始まるのは、複数の辺が来る文、`next` 以外の辺の行き先、複数の辺が出る文の次、そして各段落である。
- 文のない段落はそれだけでブロック `block:P/S/PARA#0` になり、`statements` は空である。文のない節は `block:P/S/#0`。
- 文のない WHEN は次の WHEN の文を共有する。WHEN ごとに 1 本の辺があり、`when:1` と `when:2` のようになる。末尾の文のない WHEN、文のない WHEN OTHER、WHEN OTHER がない場合は、EVALUATE の後へ進む。
- ある句とその NOT 句（ON SIZE ERROR と NOT ON SIZE ERROR など）を両方持つ文には `next` の辺がない。どちらかが必ず実行される。
- PERFORM：PERFORM から手続きへ入る辺は `perform`。最後の手続き（THRU）の終わりに達する各ブロックから PERFORM の後へ戻る辺は `return`。TIMES、UNTIL、VARYING があるときは判定へ戻り、`loop` で手続きへ再び入り、`loop-exit` で出る。判定が先のときは、PERFORM 自身にも `loop-exit` の辺がある。
- ループのあるインライン PERFORM は `loop` で文に入り、`loop-exit` で出る。最後の文は `next` で PERFORM に戻る。
- 手続きの終わりは次の手続きへも進む（`next`）。PERFORM されないときの流れである。
- EXEC SQL は、手続きを実行する（DO PERFORM）ときも WHENEVER の case を保つ。
- EXEC CICS：HANDLE CONDITION、AID、ABEND を設定するコマンドから、そのラベルへ。case は書かれたとおりの `cics:<条件>`（`cics:NOTFND`。HANDLE ABEND LABEL は `cics:ABEND`）。CICS が実際に飛ぶのは後のいずれかのコマンドであり、この辺はそれを表す。
- `declarative`：OPEN、CLOSE、READ、WRITE、REWRITE、DELETE、START、UNLOCK から、そのプログラムの USE AFTER ERROR の節へ。節が文のいずれかのファイルを指すとき、またはモード（INPUT、OUTPUT、I-O、EXTEND）を指し、プログラムの OPEN がそのモードでいずれかのファイルを開くときに限る。節の終わりは `return` で文の後へ戻る。外側のプログラムの宣言部分（GLOBAL）、USE FOR DEBUGGING、USE BEFORE REPORTING にはまだ辺がない。

## データフロー

- `USES` は各文を、その文が読み書きする各データ項目につなぐ。使用の解析が見つけたもの（`Program::uses`）である：
  - 書かれる項目：MOVE（CORRESPONDING も含め、項目ごとに 1 本）、COMPUTE などの算術文、INITIALIZE（それが指す項目）、READ INTO、RETURN INTO、ACCEPT、STRING と UNSTRING の受け側、SET、CALL BY REFERENCE の実引数（`update`：呼ばれたプログラムが読み書きするかもしれない。ただし IBM MQ の呼び出しがパラメーターの方向を示すときはそれに従う。[IBM MQ](#ibm-mq)）。
  - WRITE FROM と REWRITE FROM は FROM の項目を読み、レコードを書く。
  - `length`：項目の長さだけを使う。`any`：そのアドレスを使う、またはファイルのキーである。
  - 暗黙の使用（FILE STATUS、SQLCODE と SQLCA、CRT STATUS、ファイルのキー）は `implicit: true` を持つ。
  - 1 つの文が 1 つの項目を 2 通りに使うときは、それぞれに辺がある：`USES[read]` と `USES[write]`。
- 書き込みが読み取りに届くとは、ある項目を書く文が、制御フローのある経路上で、その項目を読む文の前の最後の書き込みでありうることをいう。名前ではなく記憶域で数える：集団項目の書き込みは、その中の項目を読む文に届く。ある項目の書き込みは、それを REDEFINES する項目や重なる項目（66 レベルの RENAMES を含む）を読む文に届く。「ありうる」を表し、少なくとも 1 つの経路で成り立つ。
  - 経路は `FLOWS_TO` のもので、PERFORM、その戻り、宣言部分を含む。
  - 前の書き込みを終わらせるのは、その記憶域全体に必ず値を与える書き込みだけである：MOVE、INITIALIZE、SET、ON SIZE ERROR のない算術文で、前の項目と同じかそれを含む項目を書き、表の要素でも部分参照の一部でもないもの。`EXEC SQL` 文も、暗黙に書く項目（SQLCODE と SQLCA）の前の書き込みを終わらせる。READ INTO と ACCEPT は失敗して項目を変えないことがある。STRING と UNSTRING は全体に届かないことがある。CALL は書かないかもしれない。
- 形式 12 からは、読み取りに届く書き込みはその集合である `Definitions` 頂点を通る：`書き込み -DEFINES_INTO-> Definitions -REACHES-> 読み取り`。同じ項目を同じ書き込みが届く読み取りはこの頂点を共有するので、グラフは書き込みと読み取りの組ごとの辺の代わりに、各集合を一度だけ持つ。
  - ある書き込みがある項目についてある読み取りに届くのは、`item` がその項目で、その読み取りへ `REACHES` を持つ `Definitions` 頂点へ、その書き込みが `DEFINES_INTO` を持つときであり、そのときに限る。失われるものはない：2 つの辺を結ぶと、形式 11 の `REACHES` の辺が三つ組ごとに得られる（どのテストプロジェクト、NIST の NC のプログラム、[圧縮と速度](#圧縮と速度)の生成プログラムでもテストした）。
  - `item` は頂点にある：読まれる項目である。読み取りは、読む項目のうち書き込みが届くものごとに、その項目の集合から `REACHES` を 1 本持つ。形式 11 は 1 つの書き込みが 1 つの読み取りに複数の項目で届くとき `REACHES[<項目の ID>]` を書いたが、形式 12 では項目ごとに集合がある。
  - ID は `definitions:<項目>#<ハッシュ>`：項目は `data` ID のとおりで、ハッシュは書き込みの ID を並べ替え、それぞれの後に改行を付けたものの 64 ビット FNV-1a を 16 桁の 16 進数にしたもの。同じ項目の同じ書き込みは、どの実行でもどの `-j` でも同じ ID になる（テストあり）。2 つの集合の ID が同じとき（例はない。64 ビット）は、単位のすべてのプログラムにわたって区別する。GLOBAL 項目の集合は、それを読むすべてのプログラムから来るため：プログラムと読み取りの順で後のものが、先にソルトをハッシュする。
  - 上層は変わった単位の頂点を残さない：その単位の頂点をすべて削除し、単位を書き直す（`delete.jsonl`、`apply.sql`）。集合の ID は文の ID に従い、文の ID は段落の中の位置で番号が付く（`<段落>#n`）：
    - 文の位置を変えない編集（リテラルの変更）では、すべての集合の ID が変わらない；
    - 文を 1 つ追加または削除すると、同じ段落のそれより後の文の番号が変わるので、その中に書き込みを持つ集合はすべて新しい ID になる。書き込みがすべてそれより前にある集合は ID が変わらない（どちらもテストあり。`--jobs 1` と `--jobs 4`）。
  - 読み取りに届く書き込みの問い合わせ、Cypher と ArcadeDB の SQL で：

    ```cypher
    MATCH (w:Statement)-[:DEFINES_INTO]->(d:Definitions)-[:REACHES]->(r:Statement {id: 'statement:PAYROLL//MAIN#5'})
    RETURN w.id, d.item
    ```

    ```sql
    SELECT expand(in('REACHES').in('DEFINES_INTO')) FROM Statement WHERE id = 'statement:PAYROLL//MAIN#5'
    ```

    書き込みが届く読み取りは `out('DEFINES_INTO').out('REACHES')`。各集合の `item` は読み取りから `in('REACHES').item`。
- `OVERLAPS` は、記憶域が重なるがどちらも他方を含まない 2 つの項目をつなぐ：ある項目とそれが REDEFINES する項目、66 レベルの項目とそれが RENAMES する一番外側の各項目。それらの部分も重なる。
- 66 レベルの項目の ID は、COBOL の修飾と同じくレコード名を含む `data:P/REC.ALIAS` である。プログラムが定義し（DEFINES）、レコードの部分ではない。
- 項目のレコード内の位置。`cobaltite layout` が示すものと同じで、同じ解析から取る：
  - `offset`：属する 01 または 77 レベルの項目の先頭からのバイト数。表の中の項目は最初の出現の位置
  - `length`：1 回の出現のバイト数（何回まで出現しうるかは `occurs`）
  - `offset_varies: true`：前にある OCCURS DEPENDING ON で位置が動く（`layout` の `~`）。このとき位置は出現回数が最大のときのもの
  - `assumed: ["layout"]`：仮定にすぎない規則で決まる（`layout` の `!`）
  - 分からないとき（`layout` の `?`。見つからない copybook を含むレコードなど）は、どちらも書かず、`unknown` に `layout` を入れる（[不明](#不明)）
  ある項目と、それが REDEFINES する項目の位置は同じである。

## プログラム間

プログラム間の辺は複数のプログラムに依存するので、どちらのプログラムの単位にも入れず、links 単位に入れる。この単位は毎回、各プログラムのインタフェース要約から作り直す（[単位](#単位キーマニフェスト)を参照）。

- **CALL：**
  - `CALLS` は CALL 文から呼ばれるプログラムへ向かう。`static`（字面の呼び先なら true）と `via`（`call`、`link`、`xctl`、`start`）を持つ。
  - `PASSES` は各実引数から、呼ばれるプログラムまたは ENTRY の USING の同じ位置の仮引数へ向かう。`order`（1 から）、`passing`（`reference`、`content`、`value`、`commarea`）、`statement`（CALL の ID）を持つ。
  - BY REFERENCE の実引数と COMMAREA は双方向に渡る。返りの辺は `back: true` を持つ。
  - 1 つの文が複数の CALLS 辺に、または 1 組の項目が複数の PASSES 辺に現れるとき、ID は角括弧で区別する：`PASSES[<文の ID>#<order>]`。
  - どの単位にもない呼び先は `found: false` の `Program` になり、CALLS 辺は出さず、その文は `unknown` に `not-found` を持つ。
  - 複数のプログラムがその名前で入れるとき（プロジェクトの複数のファイルにある同じ PROGRAM-ID のプログラム、[プログラムの名前](#プログラムの名前) を参照、または複数のプログラムの同じ ENTRY 名）は、そのそれぞれへの CALLS 辺に `ambiguous: true` を付け、それぞれの USING への PASSES も書く：実行単位がどれをロードするかはビルドとロードの方法により、ソースからはわからない。
- **ファイル：**
  - 各 `FileDescription` は外部名で `File` に `ASSIGNED_TO` する。
  - 同じ名前を ASSIGN する 2 つのプログラムは、その `File` 頂点を共有する。
  - データ項目への ASSIGN は、値が実行時までわからないので[不明](#不明)とする。
- **SQL：**
  - `READS` と `WRITES` は EXEC SQL 文から表へ向かい、文が列を名指すときは列へも向かう。
  - PREPARE や EXECUTE IMMEDIATE のリテラル SQL 文字列は EXEC SQL 文の SQL として読む：その文から表と列へ `READS` と `WRITES` があり、[不明](#不明)にならない。ホスト変数や式のテキストは `sql-dynamic` のままである。
  - 選択リストが `*` のときは、列ではなく表を読むとする。
  - ホスト変数は `host` に並べ、`USES` でもつなぐ（入力は `read`、出力は `write`）。書かれるもの（INTO、VALUES、SET）は `into`、読まれるものは `from` に並べる。
  - 複数の表がある文の限定のない列には Column の辺を出さない（どの表の列か推測しない）。Table の辺は残る。
- **CICS：**
  - COMMAREA 付きの LINK と XCTL は `CALLS`（`via` で区別）で、COMMAREA の項目から呼ばれるプログラムの DFHCOMMAREA への `PASSES` を両方向に持つ（`back: true`）。
  - PUT、DELETE、MOVE の移す先は `Container` への `WRITES`、GET と MOVE の移す元は `READS` である（`channel/name` は字面から）。
  - RETURN TRANSID と START は `Transaction` への `STARTS` である。
  - プロジェクトの `[cics.transactions]` 表がトランザクションのプログラムを書いていれば、`RUNS` でトランザクションをそのプログラムにつなぐ（links 単位。表にあるがどの単位にもないプログラムは `found: false` の `Program`。複数のファイルにある PROGRAM-ID には、そのそれぞれへ `ambiguous: true` の `RUNS`）。

### IBM MQ

MQI の CALL は MQI の呼び出しとして示す：その文は `mqi` を持ち、見つからないプログラムではなく kind が `mq` の `Routine` を `CALLS` する。呼び出しのページがパラメーターを示していれば、各実引数はそのパラメーターの方向どおりに使われる。

- COBOL プログラムは、普通の `CALL 'MQxxx'` と IBM MQ の copybook（CMQV など）で IBM MQ を呼ぶ。プリコンパイラーはない（IBM MQ 9.4 q023750_、q023730_）。呼び出しはリテラルの名前で、またはデータ項目が取りうるただ 1 つの名前で分かる。
- 分かる呼び出しは、IBM MQ 9.4.x のそれ自身のページを読んだもの（「Function calls」q101640_ の子ページ）：MQBACK、MQBEGIN、MQBUFMH、MQCB、MQCLOSE、MQCMIT、MQCONN、MQCONNX、MQCRTMH、MQDISC、MQGET、MQINQ、MQMHBUF、MQOPEN、MQPUT、MQPUT1、MQSET、MQSUB。ほかの名前はこれまでどおりプログラムの呼び出しであり、MQCTL、MQDLTMH、MQDLTMP、MQINQMP、MQSETMP、MQSTAT、MQSUBRQ も同じ：それらのページは読んである（[evidence.md](evidence.md#ibm-mq-calls)）が、エクスポートはまだ使っていない。
- パラメーター。呼び出しのページの COBOL での呼び出し形式と各パラメーターの `Type: ... - input` の行から。どの呼び出しも CompCode と Reason（output）で終わるので、ここでは省く：

  | 呼び出し | ページ | パラメーター（方向） |
  |---|---|---|
  | MQBACK | 9.4 q101690_ | Hconn（input） |
  | MQBEGIN | 9.4 q101700_ | Hconn（input）、BeginOptions（input/output） |
  | MQBUFMH | 9.4 q101710_ | Hconn、Hmsg、BufMsgHOpts（input）、MsgDesc（input/output）、BufferLength（input）、Buffer（input/output）、DataLength（output） |
  | MQCB | 9.4 q101720_ | Hconn、Operation、CallbackDesc、Hobj、MsgDesc、GetMsgOpts（input） |
  | MQCLOSE | 9.4 q101740_ | Hconn（input）、Hobj（input/output）、Options（input） |
  | MQCMIT | 9.4 q101750_ | Hconn（input） |
  | MQCONN | 9.4 q101760_ | QMgrName（input）、Hconn（output） |
  | MQCONNX | 9.4 q101770_ | QMgrName（input）、ConnectOpts（input/output）、Hconn（output） |
  | MQCRTMH | 9.4 q101780_ | Hconn、CrtMsgHOpts（input）、Hmsg（output） |
  | MQDISC | 9.4 q101800_ | Hconn（input/output） |
  | MQGET | 9.4 q101830_ | Hconn、Hobj（input）、MsgDesc、GetMsgOpts（input/output）、BufferLength（input）、Buffer、DataLength（output） |
  | MQINQ | 9.4 q101840_ | Hconn、Hobj、SelectorCount、Selectors、IntAttrCount（input）、IntAttrs（output）、CharAttrLength（input）、CharAttrs（output） |
  | MQMHBUF | 9.4 q101860_ | Hconn、Hmsg、MsgHBufOpts、Name（input）、MsgDesc（input/output）、BufferLength（input）、Buffer、DataLength（output） |
  | MQOPEN | 9.4 q101870_ | Hconn（input）、ObjDesc（input/output）、Options（input）、Hobj（output） |
  | MQPUT | 9.4 q101880_ | Hconn、Hobj（input）、MsgDesc、PutMsgOpts（input/output）、BufferLength、Buffer（input） |
  | MQPUT1 | 9.4 q101890_ | Hconn（input）、ObjDesc、MsgDesc、PutMsgOpts（input/output）、BufferLength、Buffer（input） |
  | MQSET | 9.4 q101900_ | Hconn、Hobj、SelectorCount、Selectors、IntAttrCount、IntAttrs、CharAttrLength、CharAttrs（input） |
  | MQSUB | 9.4 q101930_ | Hconn（input）、SubDesc、Hobj（input/output）、Hsub（output） |

- どの呼び出しでも、参照渡しの実引数の `USES` 辺は方向から `access` を持ち（input は `read`、output は `write`、input/output は `update`）、パラメーター名の `mq_parameters` を持つ。`REACHES` もそれに従う：MQOPEN が設定しうるハンドルはそれを読む MQCLOSE に届き、前の呼び出しの CompCode は MQCLOSE に届かない（MQCLOSE は書くだけ）。呼び出しは失敗して出力を元のままにすることがあるので、前の書き込みを終わらせない。
- 実引数がパラメーターより多いか少ないか、OMITTED があれば、文は `unknown: ["mq-arguments"]` を持ち、実引数は `update` のままである。
- キュー名はデータである：オブジェクト記述子（MQOD）として渡す項目がキュー名を持ち、`REACHES` はそれに値を与えた MOVE を示す。MQOD のフィールドはまだ区別しない：ObjDesc として渡す実引数は全体として使う（input/output）。COBOL の宣言（q098100_）から ObjectName は 12-59 バイト目の PIC X(48) で、モデルキューの MQOPEN を除き input である（q098105_）。これは呼び出しの表に記録してあるが、まだ使っていない。
- 呼び出しと同じ名前のプロジェクトのプログラムは、ほかのルーチンと同じく `CALLS` の行き先になる。変わるのは `CALLS` だけである：各単位はプロジェクトのほかの部分を見ずに解析するので、文は `mqi` を持ったままで、`USES` と `REACHES` も MQI の方向に従う。

## 不明

解析でわからないことはそうと書き、推測しない。

- 呼び先や対象がわからない頂点は `unknown`（理由のリスト）を持つ。`Statement` のものと、`FileDescription` の `assign` がある：
  - `call-target`：データ項目の CALL
  - `assign`：データ項目への ASSIGN（`FileDescription`）
  - `sql-dynamic`：PREPARE または EXECUTE IMMEDIATE のテキストがホスト変数、式、または理解できないもの（リテラル文字列は静的な SQL として解析する）
  - `cics-dynamic`：PROGRAM、CHANNEL、CONTAINER、TRANSID の名前がデータ項目
  - `alter`：知られていない手続きへの ALTER
  - `not-found`：呼ばれるプログラムがプロジェクトにない CALL
  - `mq-arguments`：実引数がページのパラメーターと合わない IBM MQ の CALL
  作られるはずだった辺は出力しない。ただし `mq-arguments` は例外で、その実引数は普通の CALL BY REFERENCE の `USES`（`update`）と `REACHES` を保つ。
- どの単位にもない呼び先のプログラムは `found: false` の `Program` である。ただし実行時のルーチン（`Routine`）は除く。
- 解析に失敗したプログラムは `analysed: false` を持ち、理由はマニフェストに載る。構文解析で得た頂点だけを持ち、`FLOWS_TO`、`USES`、`REACHES` の辺はない。
- 見つからなかった copybook は `found: false` を持つ。
- レコード内の位置が分からない `DataItem` は `unknown: ["layout"]` を持ち、`offset` と `length` を持たない。

## 単位、キー、マニフェスト

単位は 1 つのソースファイルで、その中のすべてのプログラム（入れ子のものと END PROGRAM の後のものを含む）からなる。単位の ID は、そのファイルのプロジェクトからの相対パスである。links 単位の ID は `links`、共有の頂点は単位 `shared` に入る。

単位のキーは、次のすべての SHA-256 である：

- ソースのバイト列
- そのために読んだ各 copybook のバイト列と、探したが見つからなかった copybook のパス
- copybook を探した各フォルダのファイル一覧。プログラムのファイル（ソースの拡張子で、copybook の拡張子ではないもの）は含めない。ただし、そのフォルダが copybook のパスであるか、指令が COPYEXT を設定していれば含める。そのため、プログラムを追加・削除しても他の単位のキーは変わらない
- そのファイルに適用される設定（`cobaltite.toml` とその overrides：方言、形式、エンコーディング、SQL、CICS、指令）
- `cobaltite.toml` 以外に設定を読むファイルのバイト列と、探したがなかったパス：ルールファイルとその extends するもの、`cobol.dir`、`$COBDIR/etc/cobopt`、USE または DIRECTIVES が指す指令ファイル
- 環境変数 COBDIR と COBOPT、および USE または DIRECTIVES が `$` で指す変数
- cobaltite のバージョンと実行ファイルのハッシュ
- 形式のバージョン
- ほかの単位に同じ id のプログラムがあるため id に `@<unit>` が付くプログラムの名前（[プログラムの名前](#プログラムの名前)）。それがない単位のキーは以前と同じ

これはエクスポートの索引キャッシュ（`apps/cobaltite-cli/src/index_cache.rs`）のキーに形式のバージョンを加えたものである。上層はまず、下層のマニフェストに保存された `read` の入力から各単位のキーを計算する。キーが下層と同じ単位は構文解析も書き出しもせず、links にはその要約を下層のマニフェストから使う。copybook が変われば、それを COPY するすべての単位のキーが変わる。

キーは構文解析の後のファイルから計算するので、単位の構文解析の間にそれらのファイルが変わらなかったときだけ保存する。変わったときは単位にキーがなく、次回また構文解析する：

- ソース、読んだファイルや探したファイル、一覧したフォルダ、文法フォルダの時刻は、すべて構文解析の開始より新しくてはならない；
- 扱っていないこと：ファイルの時刻は時計より遅れる（Linux では最大 1 tick、250 Hz で 4 ms）ので、構文解析の開始直後の数ミリ秒の変更は前の時刻を持ち、見えないことがある；
- これはマニフェストのキー、ドリルダウンのプログラム名キャッシュ（[1 本のプログラムへのドリルダウン](#1-本のプログラムへのドリルダウン)）、エクスポートの索引キャッシュ（`.cobaltite/index.json`）に当てはまる；
- テスト：`index_cache.rs` の `unchanged_since_the_parse` と `analyze.rs` の `a_file_edited_during_the_parse_is_not_kept`。

1 回の実行の中、また言語サーバーとデスクトップアプリでは、ルール、ソース外の指令、それらから決まる構文を、ファイルごとではなく設定の組ごとに 1 回だけ求める。保存した値は、上のファイルと変数が変わっていないときだけ使う：

- 読んだ各ファイルのサイズと時刻（UNIX ではさらに inode とその変更時刻）が同じか、まだ存在しないこと
- 読んだファイルが 2 秒以内に（または求めている間に）書かれていれば、値は保存しない。後の書き込みが同じ時刻を残しうるためで、次の呼び出しで求め直す

そのため `cobol.dir` やルールファイルを編集すると、次に読むファイルから反映される。`crates/cobaltite-project/tests/settings_cache.rs` は Micro Focus のファイル 400 本で、このキャッシュの有無による時間を表示する。

プログラムのインタフェース要約は links が依存するものである：
- 入口とその USING
- 発行する CALL とその実引数
- ファイルとその外部名
- 表
- CICS の COMMAREA、コンテナ、トランザクション

要約のハッシュはマニフェストに載る。単位を計算し直しても要約のハッシュが同じなら、ほかの単位の links は変わらない。

`<out>/manifest.json`：

```json
{
  "format": 9,
  "cobaltite": "0.1.0+<hash of the executable>",
  "layer": "base",
  "base": null,
  "units": {
    "src/payroll.cbl": {
      "key": "<sha256>",
      "programs": ["program:PAYROLL"],
      "inputs": [{"path": "src/payroll.cbl", "sha256": "..."}, {"path": "copy/emprec.cpy", "sha256": "..."}, {"path": "copy/missing.cpy", "sha256": null}],
      "interface": "<sha256>",
      "file": "units/src/payroll.cbl.cgu.gz",
      "errors": [],
      "bad_bytes": [],
      "read": {"folders": ["/project/copy"], "files": ["/project/src/payroll.cbl", "/project/copy/emprec.cpy"], "variables": []},
      "summary": [{"program": "program:PAYROLL", "entries": [{"name": "PAYROLL", "using": [], "cics": false}], "calls": [], "files": [], "tables": [], "containers": [], "transactions": []}],
      "not_found": []
    }
  },
  "links": {"file": "links.jsonl"},
  "shared": {"file": "shared.jsonl"},
  "graph": {"file": "graph.ndjson.gz"},
  "level": "full",
  "unit_files": {"form": "cgu", "compression": "gzip"},
  "analyzed": ["src/payroll.cbl"]
}
```

単位の項目では、`read` はキーがソースのほかに依存するもの（読んだフォルダ、ファイル、変数。パスは絶対パス）、`summary` は links を計算するインタフェース要約（そのハッシュが `interface`）、`not_found` はプロジェクトにないプログラムを呼ぶ文のリストである。`analyzed` は今回構文解析した単位のリストで、`--base` のときは下層から再利用しなかった単位である。`graph` はグラフのファイル名である。`level` は `full` か `summary`（[要約レベル](#要約レベル)）。`format` がこの cobaltite の形式（12）と違う、または `level` が違う下層のマニフェストは拒否し、`analyze -o` で下層を作り直すよう伝える。

単位の項目の `bad_bytes` は、ソースとそれが取り込むものの中で、エンコーディングの文字でないバイトを挙げる。それぞれ `{"file", "line", "column", "text", "in"}`（`in` は `comment` か `program`）で、位置はその U+FFFD のところである。グラフではそこが U+FFFD になる（[input.md](input.md#ソースのエンコーディング)）。

下層のフォルダの中身：

- `manifest.json`
- `units/<unit>.cgu.gz`（単位ごとに 1 つ。バイナリ。[単位ファイル](#単位ファイル)を参照。`--units-plain` では `.jsonl`）
- `shared.jsonl` と `links.jsonl`
- `graph.ndjson.gz`（`--compress none` では `graph.ndjson`）：以上をまとめた 1 ファイル。インポーターのために頂点を先に置く。`.jsonl` にはしない：ArcadeDB は `.jsonl` で終わるファイルを Neo4j のものではなく自分のエクスポート形式とみなす
- `schema.sql`：型と `id` の一意索引（[取り込み](#arcadedb-への取り込み)）

### 単位ファイル

`units/<unit>.cgu.gz` は単位の行をバイナリで持つ。cobaltite 自身のためのもので、`graph.ndjson` と `upsert.jsonl` はこれから作り、上層はこれをコピーする。ほかのツールは `graph.ndjson` か `upsert.jsonl` を読む。`--units-plain` は同じ行を `units/<unit>.jsonl` に書く。

- ファイルは gzip（速いレベル）である。展開すると `CGU1` で始まり、次に行の数と頂点の行の数（頂点の行が先）が来る。数はすべて LEB128 の可変長整数である。
- 行はトークンに分ける：文字列の値、数、またはその間のキーを含むテキスト（`,"line":` など）。各トークンは文字列表の番号で、文字列表はファイルを書きながら作る：0 は新しい文字列（長さとバイト列）を持ち込み、n は n 番目の文字列である。そのため ID、ファイル名、COPY の連鎖、ラベル、キーは 1 つのファイルに 1 回だけ書かれる。
- 辺の行は部品で持つ：ラベル、両端の ID とラベル、ID のラベル部分、ほかのプロパティのトークン。ID と APOC の ID（その FNV-1a ハッシュ）は読むときに作り直す。
- 読むことはファイルの断片をつなぐことで、JSON の行はバイト単位で元に戻り、構文解析は要らない。テストは、バイナリと普通の単位ファイルから作った `graph.ndjson`、および `-j 1`、`4`、`32` の出力全体を比べる。
- 各単位ファイルは、その単位を解析したスレッドが書く。`graph.ndjson` と `upsert.jsonl` は最大 8 スレッドで単位ファイルを読み、単位の順に書く。
- 単位のキーと要約はマニフェストにある：上層は単位ファイルを開かずに、どれを構文解析するか決める。
- 各単位ファイルは、それを書くスレッドまたは読むスレッドが圧縮・展開する。マニフェストはその実行の単位ファイルの書き方を記す：`"unit_files": {"form": "cgu", "compression": "gzip"}`、`--units-plain` では `{"form": "jsonl", "compression": "none"}`。各単位の `file` はその単位自身のファイルを指す。
- 単位ファイルは、解析した後、つなぐ前の単位の行を持つ。CALL するプログラムがどの単位にもない文は、`graph.ndjson` と `upsert.jsonl` を書くときに、マニフェストにあるその単位の `not_found` から `not-found` を持つ。そのために単位ファイルを書き直すことはない。
- コード：`apps/cobaltite-cli/src/unit_file.rs`。

## 上層

`analyze --base <base>/manifest.json -o <upper>` は、キーが下層と違う単位（と `not_found` の文が変わった単位）だけを構文解析し、すべての単位の要約から links を計算して、次を出力する：

- `changes.json`：`{"added":[...], "changed":[...], "removed":[...]}`。下層と比べた単位のリストで、各要素は `{"unit":"src/payroll.cbl","programs":["program:PAYROLL"]}`。
- `delete.jsonl`：削除するもの。1 行に 1 つ：
  - `{"type":"delete","unit":"src/payroll.cbl"}`：その単位のすべての頂点と、それに付く辺。変わった単位と削除された単位ごとに 1 行。
  - `{"type":"delete","id":"<id>","label":"<label>"}`：なくなったか変わった links の辺と links の頂点（`found: false` の `Program`）、どの単位も使わなくなったか変わった共有の頂点。
- `upsert.jsonl.gz`（`--compress none` では `upsert.jsonl`）（[行の形式](#行の形式)による。頂点が先）：
  - 追加された単位と変わった単位の頂点と辺
  - 新しいか変わった共有の頂点と links の頂点
  - 新しい links と変わった links、および変わった単位の頂点に付く links のすべて（その単位の頂点を削除したときに一緒に消えるため）
- `manifest.json`：上層を適用した後の下層のマニフェスト。`"layer": "upper"` とし、`"base"` は下層のマニフェストのハッシュ、`"upsert": {"file": "upsert.jsonl.gz"}`。
- `apply.sql`（`--apply-sql` のときだけ）：この 2 つのファイルを適用する ArcadeDB のスクリプト。1 行に 1 文で、`upsert.jsonl.gz` からスレッドで作り、順に書く。
- `units/<unit>.cgu.gz`（`--units-plain` のときは `.jsonl`）：`upsert.jsonl.gz` で単位ごと書いた単位。下層と同じ形。

キーが下層と同じ単位は構文解析も出力もしない。CALL するプログラムが削除された文は、自分のソースが変わっていなくても `not-found` を持ち、呼び先が追加されればそれを失う。その単位は変わったことになるが、構文解析し直さない。単位ファイルは下層からコピーし、新しい `not_found` をマニフェストに書く。`manifest.json` の `analyzed` は、この実行で構文解析した単位を挙げる。出力フォルダはプロジェクトの外に置く。中に置くと、キーに含まれるフォルダの一覧（copybook のフォルダとプロジェクトのフォルダ）が変わる。

上層は `delete.jsonl`、次に `upsert.jsonl` の順に適用する。変わった links は同じ ID を保つので、下層のものを置き換える。

`--whole-callers` を付けると、link の変わった単位も丸ごと changed として出力する。これでツールはプログラム単位の置き換えだけで済む。

ほかのファイルを加えたり削除したりすると、単位の id が変わることがある（[プログラムの名前](#プログラムの名前)）。そのような単位は構文解析し直し、編集された単位と同じく `changed` になるので、`changes.json` のリストは正しいままである：

- 2 つ目の `PROGRAM-ID. B` を持つ `src/b2.cbl` を加えると、`src/b2.cbl` は added、`src/b.cbl` は changed になる。その頂点は単位ごと削除され、`program:B@src/b.cbl` として書き直され、`changes.json` のその項目はこれらの id を挙げる。`program:B` への links は削除され、両方への links が `ambiguous` 付きで書かれる
- `src/b2.cbl` をまた削除すると、それは removed、`src/b.cbl` は changed で `program:B` に戻り、キーも以前と同じになる
- `@<unit>` が変わらない単位はほかと同じく再利用する
- 上層のキーとプログラムの id は、同じファイルから新しく書いた下層と同じである

## 制御レベル

`analyze --level control` はデータの到達定義（`Definitions` 頂点と `DEFINES_INTO`、`REACHES` の辺、[データフロー](#データフロー)参照）を除いたグラフ全体を書く：プログラム、節、段落、文、基本ブロック、`FLOWS_TO`、`PERFORMS`、データ項目、`USES`、ファイル、表、列、呼び出し。

- 形式 11 では `REACHES` がグラフ全体のバイト数の 82% を占めた：プログラム 1000 本のリポジトリ（[圧縮と速度](#圧縮と速度)）で、制御レベルは JSON lines 3,925.2 MB、gzip で 160.1 MB（12,496,267 行）で、`full` は 21,975.8 MB と 684.5 MB である。既定の `-j` の全体の実行は 108.6 s、最大メモリ 1,795 MB、単位ファイルは 224.8 MB（`full` は 413.6 MB）。
- 形式 12 は書き込みの集合をそれぞれ一度だけ書く（[形式 12](#形式-12到達定義の共有集合)）ので、full レベルのコストは制御レベルより少し多いだけになった：10,000 行のプログラム 8 本で full レベルは 4.1 s、1.83 GB、制御レベルは 3.4 s、1.81 GB。

control と summary のレベルは到達定義を作ってから捨てるのではなく、そもそも計算しない：10,000 行のプログラム 8 本で 7.6 s、4.8 GB が 3.4 s、1.8 GB になり、出力は同じ（[performance.md](performance.md#control-と-summary-のレベルの時間2026-12-22)）。

schema には `Definitions`、`DEFINES_INTO`、`REACHES` の型とその索引が残る。辺の ID（プロパティ `id`）は full レベルと同じ。`graph.ndjson` と `upsert.jsonl` では辺の APOC id はファイル内の番号（`e1`、`e2`……）なので、この番号は full レベルと違う。単位ファイルは辺 ID の FNV-1a ハッシュを持ち（[行の形式](#行の形式)）、どちらのレベルでも同じ。マニフェストには `"level": "control"` が入り、別のレベルの下層は拒否される。制御レベルの上層もほかのレベルと同じように使える。

## 要約レベル

`analyze --level summary` は大きなリポジトリの全体を見るために、プロジェクトのインタフェースとプログラムの骨組みを書き、1 文ごとには書かない。プログラム 1000 本のリポジトリ（[圧縮と速度](#圧縮と速度)）で、JSON lines 118.5 MB、gzip で 6.7 MB である（`full` は 21,975.8 MB と 684.5 MB）。書くもの：

- 頂点：`Program`、`Routine`、`Copybook`、`File`、`FileDescription`、`Table`、`Column`、`Container`、`Transaction`、`Section`、`Paragraph`、および `CALL` と `EXEC CICS` の `Statement`
- 辺：プログラム・節・段落の間の `CONTAINS`（これらの文へも）、`COPIES`、ファイル記述への `DEFINES`、`ASSIGNED_TO`、`STARTS`、`CALLS`、`RUNS`
- ほかの文、`BasicBlock`、`DataItem`、`REACHES`、`USES`、`PERFORMS`、`FLOWS_TO`、`READS`、`WRITES`、`PASSES`、`HAS_PART`、`REDEFINES`、`OVERLAPS`、`HAS_RECORD` はない

単位ファイルは要約の行を持ち、上層の `upsert.jsonl.gz` も同じレベルである。マニフェストには `"level": "summary"` が入り、別のレベルの下層は拒否する。出力はどの `-j` でも同じである。

## 1 本のプログラムへのドリルダウン

`analyze --project <dir> --program <name> -o <dir>` は、`summary` や `control` レベルでリポジトリ全体を見た後に 1 本のプログラムを開くための、そのプログラムの `full` レベルのグラフを書く。`<name>` は PROGRAM-ID で、大文字小文字は問わない。入れ子のプログラムは `OUTER/INNER` か、それ自身の名前で書く。出力は `analyze -o` と同じ下層である。

- `units/` はそのプログラムの単位（ソースファイル）だけを持つ：入れ子のものと後ろのものも含めたすべてのプログラムを `full` レベルで、文、基本ブロック、データ項目、`REACHES` を含む。
- `graph.ndjson.gz`（`--compress none` では `graph.ndjson`）は、その単位の行、それを使う共有の頂点（copybook、ファイル、表、列、コンテナ、トランザクション）、および単位の中でつながる links を持つ：同じ単位のプログラムや実行時の `Routine` への `CALLS`（`Routine` 頂点も含む）、そのデータ項目の間の `PASSES`、`RUNS`。
- ほかの単位のプログラムへの links はない：ほかの単位のプログラムを呼ぶ `CALL` は文としてだけ残り、`CALLS` の辺、`PASSES` の辺、呼び先プログラムの頂点はここにはない（それらは `summary` や `control` のグラフにある）。そのための `found: false` の `Program` は作らず、ここでは文に `not_found` もない。
- `manifest.json` はその 1 単位だけの下層のマニフェストで、`"program": "<NAME>"`（大文字の PROGRAM-ID）を持つ。`links.jsonl`、`shared.jsonl`、`schema.sql` は下層と同じで、その単位に対するものである。

`PROGRAM-ID` とその名前を含むファイルだけを解析するので、ドリルダウンは 1 単位だけのグラフを作る。どの単位にもない名前、複数の単位にある名前はエラーであり、`--program` を `--base` や `--level control|summary` と一緒に使うのもエラーである。複数の単位にある名前のエラーは、その単位を挙げる。`--program NAME@<unit>` はその単位のプログラムを選び、id は [プログラムの名前](#プログラムの名前) のとおりである。

ドリルダウンの id は全量のグラフと同じである。その単位の各プログラムの `@<unit>` を決めるには、ほかのすべてのプログラムファイルのプログラム名が要る。ドリルダウンはそれをキャッシュから取り、変わっていないファイルは構文解析し直さない：

- キャッシュは `<root>/.cobaltite-analyze/names.json`（`<root>` はプロジェクトのフォルダ）で、プログラムファイルごとに、ほかのプログラムに含まれないプログラムの名前、ファイルのキー（[単位、キー、マニフェスト](#単位キーマニフェスト)、共有名を除く）、そのために読んだ入力を持つ；
- キーが変わらないファイルは構文解析しない。変わったファイルや新しいファイルはプログラム名を得るために構文解析する（グラフは作らない）。プロジェクトから消えたファイルはキャッシュから除く；
- すべての単位を解析する基底層の実行（どのレベルの `analyze -o` でも、`--program` なし）はすべての単位のプログラム名を書くので、`summary` や `control` のスキャンの後のドリルダウンはほかのファイルを解析しない。上位層はキャッシュを書かない；
- `run --coverage --project` も同じキャッシュからプログラム名を取る；
- ファイルは何か変わったときだけ、一時ファイルを経て書く。キーはフォルダの一覧から `.cobaltite-analyze` を除くので、キャッシュはどのキーも変えない；
- キーが合うエントリはそのまま使い、名前は確かめない。手で書き換えても正しい JSON のままのエントリは信用される。読めないファイルや形式の違うファイルは作り直す；
- リセットするには `.cobaltite-analyze` フォルダを削除する。次の実行ですべての名前を取り直す；
- マシンに依存する（実行ファイルのハッシュ、カレントフォルダ）ので、`.gitignore` に入れる（`/.cobaltite-analyze/`）；
- 読み取り専用のツリーではキャッシュを書けない。実行のたびに標準エラーに `<path>: <error>; the names of the programs are found again in the next run.` と出し、ほかのすべてのファイルを構文解析する。id は同じである；
- `apps/cobaltite-cli/tests/graph.rs` の `drill_names_from_the_cache`：変わらないプロジェクトでは何も書かず保存した名前を使う。変わったファイルは解析し直す。ほかのファイルの PROGRAM-ID を取ったファイルでは、全量のグラフと同じく両方に `@<unit>` が付く。削除したファイルはキャッシュから消える。

キャッシュがあれば、ドリルダウンはその名前を含むファイルと変わったファイルだけを解析する。キャッシュがないと、1,000 本では 7 倍かかる（23.70 s に対し 3.24 s）。2026-12-23 に測った：

- プロジェクトは `parse_speed write-corpus <dir> 100|1000 3000` で作り、`cobaltite.toml` はない（既定の設定）；
- [圧縮と速度](#圧縮と速度) のビルドマシン、`-j 32`、ロードアベレージ 8～20。各項目 `/usr/bin/time` で 1 回（経過時間、最大常駐メモリ）；
- 「ほかのファイルを 1 つ変更」：`PGM0001.pco` の末尾にコメント行を 1 行追加した。

| | `proj100` | 1,000 本 |
|---|---:|---:|
| `analyze -o`（full） | 5.90 s、3,520 MB | |
| `--program PGM0000`、キャッシュなし（すべてのファイルをプログラム名のために解析） | 5.54 s、3,414 MB | 23.70 s、3,790 MB |
| `--program PGM0000`、キャッシュが最新 | 2.31 s、1,436 MB | 3.24 s、1,549 MB |
| `--program PGM0000`、ほかのファイルを 1 つ変更 | 3.28 s、1,528 MB | 4.10 s、1,636 MB |
| 全量実行の後の `--program PGM0000` | 2.33 s、1,436 MB | |
| ドリルダウンの出力、全体 | 0.51 MB | 0.50 MB |

ドリルダウンがほかのファイルのプログラム名を読むようになる前、`proj100` で [圧縮と速度](#圧縮と速度) の設定のとき：

| | `analyze -o`（full） | `--program PGM0000` |
|---|---:|---:|
| 経過時間（ロードアベレージ） | 14.0 s（7） | 1.9 s（7） |
| 最大メモリ | 1,583 MB | 195 MB |
| `graph.ndjson.gz` | 68.06 MB | 0.67 MB |
| `units/` | 41.30 MB | 0.41 MB |
| `manifest.json` | 2.51 MB | 0.02 MB |
| 出力全体 | 112.3 MB | 1.13 MB |

## ArcadeDB への取り込み

下層は新しいデータベースに取り込む（マニュアル §7.5.3 "Importing via SQL"）。`IMPORT DATABASE` は `graph.ndjson.gz` を直接読む（既定。`--compress none` では普通の `graph.ndjson`）。ArcadeDB 26.12.1 は `.zst` を読まない（試した）。既定で書く複数メンバーの gzip も 1 つのストリームとして読める：

```sql
CREATE DATABASE cobol
IMPORT DATABASE file:///path/to/base/graph.ndjson.gz
```

サーバーが許可している必要がある。ArcadeDB 26.12.1 は `-Darcadedb.server.restoreImportAllowLocalUrls=true`（コンテナの
`JAVA_OPTS`）で起動したときだけ `file://` の URL を読む。ないと `IMPORT DATABASE` は HTTP 403、
`RestoreImportUrlNotAllowedException` を返す。`tools/arcadedb.sh` はこれを設定し、`COBALTITE_ARCADEDB_IMPORT`（既定は
`/tmp/cobaltite-arcadedb`）を `/import` としてマウントする。HTTP API では 2 つの書き方がある。

- `/api/v1/command/<db>` で `IMPORT DATABASE file:///import/graph.ndjson.gz`。上のように `/api/v1/server` の
  `create database <db>` で作ったデータベースに取り込む。
- `/api/v1/server` で `IMPORT DATABASE <db> file:///import/graph.ndjson.gz`。データベースはこれが作る（すでにあれば HTTP 409）。

続けて `schema.sql` で一意索引を作る。upsert は、照合するプロパティに一意索引を必要とする（マニュアル §14.4 UPDATE の UPSERT 句、§14.23.18）。型ごとに 1 組：

```sql
CREATE PROPERTY Paragraph.id IF NOT EXISTS STRING;
CREATE INDEX IF NOT EXISTS ON Paragraph (id) UNIQUE;
CREATE PROPERTY Paragraph.unit IF NOT EXISTS STRING;
CREATE INDEX IF NOT EXISTS ON Paragraph (unit) NOTUNIQUE;
```

上層。`apply.sql` は `--apply-sql` のときに次のように書く（指定がなければツールが自分で 1 つのトランザクションで `delete.jsonl`、次に `upsert.jsonl.gz` をそのままの行で適用する）：

```sql
BEGIN;
-- delete.jsonl: a unit, one DELETE for each vertex type of a program. SQL DELETE deletes a vertex with
-- its edges (manual 26.11.1, 'every path that deletes a vertex with its edges: vertex.delete(), SQL DELETE
-- and DELETE VERTEX'). Shared types (File, Table, Column, Copybook, Container, Transaction) are not
-- deleted by unit.
DELETE FROM Program WHERE unit = 'src/payroll.cbl';
DELETE FROM Statement WHERE unit = 'src/payroll.cbl';
-- ... Section, Paragraph, BasicBlock, DataItem, Definitions, FileDescription
-- delete.jsonl: one edge.
DELETE FROM CALLS WHERE id = 'statement:BILLING//MAIN#4 CALLS program:PAYROLL';
-- upsert.jsonl: a vertex.
UPDATE Paragraph SET id = 'paragraph:PAYROLL//MAIN', unit = 'src/payroll.cbl', name = 'MAIN', file = 'src/payroll.cbl', line = 12, column = 8
  UPSERT WHERE id = 'paragraph:PAYROLL//MAIN';
-- upsert.jsonl: an edge.
CREATE EDGE PERFORMS
  FROM (SELECT FROM Statement WHERE id = 'statement:PAYROLL//MAIN#3')
  TO (SELECT FROM Paragraph WHERE id = 'paragraph:PAYROLL//CALC')
  SET id = 'statement:PAYROLL//MAIN#3 PERFORMS paragraph:PAYROLL//CALC', unit = 'src/payroll.cbl';
COMMIT;
```

スクリプトについて：

- ArcadeDB の辺には UPSERT がない（マニュアル §14.4）。単位の辺はその単位を削除した後に作るので、普通の CREATE EDGE でよい。
- 変わった link は先に ID で削除するので、links も普通の CREATE EDGE でよい。
- `CREATE EDGE ... IF NOT EXISTS` は使わない。同じ 2 つの頂点の間にある同じラベルの辺 2 本を 1 本とみなすからである（マニュアル §14.10 CREATE EDGE）。分岐はそのような辺を 2 本持ちうる（同じブロックへの `true` と `false`）。

Cypher を使うクライアントなら次のとおり：

```cypher
MATCH (n {unit: 'src/payroll.cbl'}) DETACH DELETE n;
MERGE (p:Paragraph {id: 'paragraph:PAYROLL//MAIN'}) SET p.unit = 'src/payroll.cbl', p.name = 'MAIN';
```

調べた資料：

- ArcadeDB マニュアル 26.11.1（docs.arcadedb.com の PDF、2026-12-20）：§7.5 Neo4j Importer、§14.4 UPDATE、§14.5 DELETE、§14.10 CREATE EDGE、§14.23.18。
- コンテナの ArcadeDB 26.12.1、つまり `tools/arcadedb.sh` が起動するイメージ `arcadedata/arcadedb:26.12.1@sha256:6d1f66511614d59c8d696963eefb6be176bc65d23986df2c66d99871c02f4892`：`apps/cobaltite-cli/tests/graph.rs` の `arcadedb_imports_the_base` と `arcadedb_applies_an_upper_layer` で確かめた（`bash tools/arcadedb-test.sh`）。上のキーの順序とファイル名はこれで分かった。またインポーターは gzip（既定の `graph.ndjson.gz`。複数メンバーの gzip も）を読むが zstd は読まないことも分かった。最初のテストは下層を取り込み、`schema.sql` を実行して、各型の ID、ID による辺と頂点の接続、位置、リストとしての COPY 文の連鎖を確かめる。次のテストは下層を取り込み、ファイルを変更・改名・削除して `--apply-sql` で上層を作り、その `apply.sql` を実行して（HTTP API は 1 文ずつなのでテストは 1 行ずつ送る）問い合わせる：削除した単位と File はなくなり、新しい PASSES の辺と変わった文がある。`schema.sql` と `apply.sql` の SQL は ArcadeDB で有効である。サーバの HTTP API は 1 度に 1 文しか実行しない。コンソールのスクリプト実行では `BEGIN; ... COMMIT;` が使える。

## 索引ツール：完全な例

小さなプロジェクトで全体の流れを ArcadeDB 26.12.1（`tools/arcadedb.sh` のコンテナ）で実際に実行した：下層、取り込み、変更、上層、`apply.sql`、問い合わせ。

プロジェクト `demo` には `cobaltite.toml`（`format = "free"`、ソースは `src`）、`src/payroll.cbl`：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. PAYROLL.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 WS-AMOUNT PIC 9(4).
PROCEDURE DIVISION.
    MOVE 100 TO WS-AMOUNT
    CALL "TAX" USING WS-AMOUNT
    DISPLAY WS-AMOUNT
    STOP RUN.
```

および `src/tax.cbl` がある：

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. TAX.
DATA DIVISION.
LINKAGE SECTION.
01 L-AMOUNT PIC 9(4).
PROCEDURE DIVISION USING L-AMOUNT.
    COMPUTE L-AMOUNT = L-AMOUNT * 8 / 10
    GOBACK.
```

下層を書く：

```sh
cobaltite analyze --project demo -o out/base
find out/base -type f | sort
```

```
out/base/graph.ndjson.gz
out/base/links.jsonl
out/base/manifest.json
out/base/schema.sql
out/base/shared.jsonl
out/base/units/src/payroll.cbl.cgu.gz
out/base/units/src/tax.cbl.cgu.gz
```

グラフを新しいデータベースに取り込み、`schema.sql` を 1 行ずつ実行する（ArcadeDB の HTTP API は 1 度に 1 文だけ実行する。コンソールのスクリプト実行では `BEGIN; ... COMMIT;` が使える）。`/import` はコンテナにマウントしたフォルダで、ここでは `/tmp/cobaltite-arcadedb/demo.ndjson.gz`。

```sh
cp out/base/graph.ndjson.gz /import/demo.ndjson.gz
arcadedb-sql() {   # データベース, SQL; -u root:cobaltite-test、パスワードは tools/arcadedb.sh が設定
  curl -s -u root:cobaltite-test -X POST -H 'Content-Type: application/json' \
    --data-binary "$(python3 -c 'import json,sys; print(json.dumps({"language":"sql","command":sys.argv[1]}))' "$2")" \
    "http://localhost:2480/api/v1/command/$1"; echo
}
curl -s -u root:cobaltite-test -X POST -H 'Content-Type: application/json' \
  --data-binary '{"command":"create database demo"}' http://localhost:2480/api/v1/server
arcadedb-sql demo 'IMPORT DATABASE file:///import/demo.ndjson.gz'
while IFS= read -r line; do
  case "$line" in ""|--*|"BEGIN;"|"COMMIT;") continue;; esac
  arcadedb-sql demo "${line%;}" >/dev/null
done < out/base/schema.sql
arcadedb-sql demo "SELECT id, text FROM Statement WHERE id = 'statement:PAYROLL//#2'"
arcadedb-sql demo 'SELECT id FROM PASSES ORDER BY id'
arcadedb-sql demo "SELECT id FROM (SELECT expand(in('REACHES').in('DEFINES_INTO')) FROM Statement WHERE id = 'statement:PAYROLL//#3') ORDER BY id"
```

サーバの応答（要点）：

```
{"result":"ok"}
{"user":"root","result":[{"operation":"import database","fromUrl":"file:///import/demo.ndjson.gz","parsedRecords":36,"createdRecords":36,"createdVertices":14,"createdEdges":22,"result":"OK"}],"limit":20000,"returned":1,"truncated":false}
{"user":"root","result":[{"id":"statement:PAYROLL//#2","text":"CALL \"TAX\" USING WS-AMOUNT"}],"limit":20000,"returned":1,"truncated":false}
{"user":"root","result":[{"id":"data:PAYROLL/WS-AMOUNT PASSES data:TAX/L-AMOUNT"},{"id":"data:TAX/L-AMOUNT PASSES data:PAYROLL/WS-AMOUNT"}],"limit":20000,"returned":2,"truncated":false}
{"user":"root","result":[{"id":"statement:PAYROLL//#1"},{"id":"statement:PAYROLL//#2"}],"limit":20000,"returned":2,"truncated":false}
```

最後の問い合わせはデータフローの 2 ホップをたどる（[データフロー](#データフロー)）：DISPLAY に到達する書き込みは MOVE と CALL で、CALL は `WS-AMOUNT` を参照渡しするので変えるかもしれない。

次に `payroll.cbl` を変え（`MOVE 100` を `MOVE 200` に）、上層を書いて適用する：

```sh
sed -i 's/MOVE 100 TO/MOVE 200 TO/' demo/src/payroll.cbl
cobaltite analyze --project demo --base out/base/manifest.json -o out/upper --jobs 4 --apply-sql
cat out/upper/changes.json
cat out/upper/delete.jsonl
cat out/upper/apply.sql   # --apply-sql で書いた ArcadeDB のスクリプト。ここでは HTTP API で 1 文ずつ
while IFS= read -r line; do
  case "$line" in ""|--*|"BEGIN;"|"COMMIT;") continue;; esac
  arcadedb-sql demo "${line%;}" >/dev/null
done < out/upper/apply.sql
arcadedb-sql demo "SELECT id, text FROM Statement WHERE id = 'statement:PAYROLL//#1'"
```

上層は変更された単位を 1 つだけ挙げ、その単位だけを削除する（`TAX` への PASSES と CALLS の辺も同じ単位で書き直す）：

```json
{
  "added": [],
  "changed": [{"programs": ["program:PAYROLL"], "unit": "src/payroll.cbl"}],
  "removed": []
}
```

```
{"type":"delete","unit":"src/payroll.cbl"}
```

`apply.sql`（34 文）を実行した後、問い合わせは新しいテキストを返す：

```
{"user":"root","result":[{"id":"statement:PAYROLL//#1","text":"MOVE 200 TO WS-AMOUNT"}],"limit":20000,"returned":1,"truncated":false}
```

## 圧縮と速度

2026-12-21 に、形式 2（ae20cda59 の `analyze`）を形式 1（635884b31）と比べて測った。**出力は 55% 小さく、最大メモリは 76% 少ない。増分の実行は 5.6 倍から 29 倍速い**。変わった単位だけを構文解析するためである。全体の実行は既定では 31% 遅い。単位を gzip で圧縮するためで、`--units-plain` なら形式 1 より 16% 速い。

形式 3（711a01ce0）は、単位を gzip の既定のレベルではなく速いレベル（`Compression::fast()`）で書く。同じマシンと同じプロジェクトで、2026-12-21 に各 2 回測った：

- 全体の実行は 20.0 s で、既定のレベルでは 41.9 s（20.05 s と 20.01 s に対して 41.9 s と 40.9 s）
- 最大メモリは変わらない（3,083 MB に対して 3,087 MB）
- `units/` は 169 MB で、既定のレベルでは 118 MB

形式 4 は単位を gzip ではなくバイナリの単位ファイル（[単位ファイル](#単位ファイル)）で書く。同じマシンと同じプロジェクトで、2026-12-21 に、空いたマシン（ロードアベレージ 10 未満）で各 3 回、形式 3 と比べた：

- 全体の実行は 15.6〜16.3 s で、形式 3 は 19.7〜19.9 s（−20%）
- 最大メモリは 3,430〜3,470 MB で、形式 3 は 3,050〜3,120 MB（+12%）。`graph.ndjson` のために単位ファイルを読むスレッドが、それぞれ 1 単位の行を持つため
- `units/` は 215 MB で、gzip の速いレベルでは 169 MB、既定のレベルでは 118 MB。`graph.ndjson` はバイト単位で同じ
- 増分の実行（プログラム 1 本を変更、2 回）はどちらも 2.4 s で、最大メモリは 242 MB に対して 210 MB

形式 5 は各バイナリ単位ファイルを gzip の速いレベルで圧縮する。形式 4 の 215 MB の単位ファイルで、速い圧縮 2 つを 1 スレッドで測った：deflate レベル 1（flate2、既存の依存）は 41.1 MB、圧縮 0.60 s、展開 0.33 s。lz4（lz4_flex クレート）は 59.4 MB、圧縮 0.65 s、展開 0.20 s。gzip を選んだ：小さく、依存を増やさず、一般のツールで読める。同じプロジェクトで、2026-12-21 に、ロードアベレージ 8 未満で各 3 回測った（マシン上のほかの作業で経過時間はぶれるが、CPU 時間はぶれない）：

| | 形式 3（gzip した JSON lines、速いレベル） | 形式 4（`.cgu`） | 形式 5（`.cgu.gz`） |
|---|---:|---:|---:|
| `units/` | 169 MB | 215 MB | 41 MB |
| 出力全体 | 2,434 MB | 2,480 MB | 2,307 MB |
| 全体の実行、3 回で最速 | 20.3 s | 16.0 s | 17.1 s |
| 全体の実行の CPU 時間（user） | 130.0〜130.4 s | 126.9〜129.1 s | 130.4〜131.3 s |
| 最大メモリ | 3,080〜3,099 MB | 3,406〜3,446 MB | 3,456〜3,472 MB |
| 増分の実行（プログラム 1 本） | 2.4 s、208 MB | 2.4 s、241 MB | 2.4 s、243 MB |

`graph.ndjson` は 3 つの形式でバイト単位で同じである。

形式 6 は `not-found` のために単位ファイルを書き直さない。形式 5 は各単位ファイルを書いた後、つなぎが分かってから、not-found の文を持つ単位をすべて 1 スレッドで展開して書き直していた：proj100 の全体の実行（not-found の文 2,512 個）で 9.0 s かかり、解析そのもの（5.7 s）より長かった。つなぎ自体は 0.03 s である。形式 6 は、各スレッドが単位ファイルを読むときに `not-found` を入れる。同じプロジェクトで、2026-12-21 に、ロードアベレージ 8 未満で各 3 回測った：

| | 形式 5 | 形式 6 |
|---|---:|---:|
| 全体の実行 | 16.7〜18.6 s | 7.7〜7.8 s（−55%） |
| 全体の実行の CPU 時間（user） | 129.6〜131.8 s | 121.4〜122.1 s |
| 最大メモリ | 3,448〜3,506 MB | 3,383〜3,513 MB |
| 増分の実行、プログラム 1 本を変更 | 2.47 s | 2.34 s |
| 増分の実行、プログラム 1 本を削除（呼び出し元をつなぎ直す） | 2.52 s、1 単位を構文解析 | 1.08 s、構文解析なし |

`graph.ndjson` と `upsert.jsonl` は 2 つの形式でバイト単位で同じである。

### 1000 本のプログラムのリポジトリ

`parse_speed write-corpus ~/corpus 1000 3000` は Micro Focus 向けの約 3000 行の Pro*COBOL プログラム 1000 本を書く。全部で 3,004,090 行、共有 copybook 104 個：記録の copybook 100 個（そのうち `REC00` は 57 本のプログラムが COPY する）と、すべてのプログラムが COPY するエラー処理の段落 4 個。全体の実行、`-j 32`、上と同じマシンでほかの作業と共有（実行中のロードアベレージは 5〜16）：

| | 全体の実行、`-j 32` |
|---|---:|
| 経過時間 | 52.1 s |
| CPU 時間（user、sys） | 1,213 s、83 s |
| 最大メモリ | 3,972 MB |
| `units/`（1000 ファイル） | 411.6 MB |
| `graph.ndjson`（62,049,275 行） | 22,449.5 MB |
| `manifest.json` | 24.0 MB |
| `links.jsonl` | 29.6 MB |
| `shared.jsonl` | 0.04 MB |

その全体の実行からの増分の実行、`analyze --base base/manifest.json -j 32`、変わったファイルはその場で編集：

| 変更 | 解析した単位 | 経過時間 | 最大メモリ | 出力 |
|---|---:|---:|---:|---:|
| プログラム 1 本（コメント行） | 1 | 7.4 s | 1,657 MB | 65.7 MB |
| copybook `REC00`（57 本のプログラム） | 57 | 53.2 s | 4,558 MB | 2,382 MB |
| copybook `ERR00`（すべてのプログラム）、プログラム 200 本 | 200 | 62.1 s | 3,644 MB | 8,557 MB |

すべてのプログラムが COPY する copybook が変わると、すべての単位が変わり、出力は全体の実行と同じ大きさになる：プログラム 1000 本では `upsert.jsonl` 22.4 GB、`apply.sql` は 200 本の実行（200 本で 3,971 MB）からの割合で約 20 GB になる（1 文 1 行、1 スレッドで書く）。最後の行は先頭の 200 本だけで測った。出力は `upsert.jsonl` 4,504 MB、`apply.sql` 3,971 MB、単位 82.5 MB である。そのときのマシンのロードアベレージは 72〜79 だったので、経過時間には待ちも含まれる。

`-j` がいくつでも出力は同じである：プログラム 1000 本を `--compress gzip` で全体実行すると、`-j 32` と `-j 128` で `graph.ndjson.gz`、`manifest.json`、`links.jsonl`、`shared.jsonl` と 1000 個の単位ファイルそれぞれの SHA-256 が同じになる。プログラム 24 本を普通の出力で `-j 1` と `-j 32` でも同じである。メモリは `-j` とともに増える。各スレッドが自分の単位の構文解析結果を持つためで、`-j 32` で 3,899 MB、`-j 128` で 13,591 MB である。

### テストにある COBOL

インタープリターと Java 実行時のテストのソースには完全なプログラムが 120 本ある（Micro Focus 自由形式 95 本、固定形式 7 本、GnuCOBOL 18 本。ほかは断片を `format!` でつなぐ）。Pro*COBOL for Oracle には `apps/cobaltite-cli/tests/oracle` にサンプルが 35 本ある。合わせて 155 本である。各フォルダの全体の実行と `--base` の実行にクラッシュもエラーもなかった：何も変わっていなければ解析する単位は 0、プログラム 1 本が変わればその単位だけである。不明の理由は文書にあるものだけだった：`not-found` は CALL するプログラムがどの単位にもないか、CALL するデータ項目の値がそのような名前であること、`assign` はデータ項目への ASSIGN、`call-target` は値の分からないデータ項目の CALL、それに見つからなかった copybook（テストが実行時に自分で書くもの）。EXECUTE IMMEDIATE や PREPARE のリテラル SQL 文字列は今は静的な SQL として解析され、その表と列に `READS` と `WRITES` がある。

`format!` で組み立てるプログラムは `tools/analyze-test-sources.sh` が解析する：[テストのプログラム](ai-loop.md#テストのプログラム2026-12-23)を参照。

下の表は形式 2 で測ったものである。

プロジェクト：ビルドマシンの `~/proj100`。約 3000 行のプログラム 100 本（Micro Focus、EXEC SQL を含む Pro*COBOL、共有 copybook 104 個）で、`parse_speed write-corpus` で作った。マシン：128 コア、246 GB。`-j 32`。数値はどれも `/usr/bin/time -v` での 1 回の実行（経過時間、最大常駐メモリ）。サイズは `du -sb` と `stat` による、10^6 バイト単位の値である。

全体の実行、`analyze --project proj100 -o base -j 32`：

| | 形式 1 | 形式 2（既定） | 変化 | 形式 2、`--compress gzip` | 形式 2、`--units-plain` |
|---|---:|---:|---:|---:|---:|
| 経過時間 | 29.2 s | 38.1 s | +31% | 64.9 s | 24.5 s |
| 最大メモリ | 12,571 MB | 3,076 MB | −76% | 3,084 MB | 3,073 MB |
| 出力の合計 | 5,236 MB | 2,383 MB | −55% | 238 MB | 4,527 MB |
| `units/` | 2,617 MB | 118 MB | −95.5% | 118 MB | 2,262 MB |
| `units/`、プログラムごと | 26.2 MB | 1.18 MB | −95.5% | 1.18 MB | 22.6 MB |
| `graph.ndjson` | 2,618 MB | 2,262 MB | −13.6% | 118 MB（`.gz`） | 2,262 MB |
| `manifest.json` | 0.22 MB | 2.36 MB | ×10.8 | 2.36 MB | 2.36 MB |

増分の実行、`analyze --base base/manifest.json -o upper -j 32`。下層は同じ形式の全体の実行：

| 変更 | 構文解析した単位（1 → 2） | 経過時間（1 → 2） | 最大メモリ（1 → 2） | 出力（1 → 2） |
|---|---:|---:|---:|---:|
| プログラム 1 本（注記 1 行） | 100 → 1 | 23.8 s → 2.7 s | 7,357 → 235 MB | 71.2 → 45.3 MB |
| 5 本のプログラムが COPY する copybook 1 つ | 100 → 5 | 26.0 s → 4.7 s | 7,376 → 538 MB | 338.4 → 207.1 MB |
| 変更なし | 100 → 0 | 23.7 s → 0.8 s | 7,184 → 234 MB | 0.22 → 2.36 MB |

差の理由：

- 各単位は解析が終わるとすぐ gzip で自分のファイル（`units/<unit>.jsonl.gz`）に書き、その行は捨てる。`graph.ndjson` と `upsert.jsonl` は単位ファイルからストリームで書く。形式 1 はすべての単位の行を最後までメモリに持ち、各ファイルを 1 つの文字列にして書いていた。
- 辺の APOC の id は短いキーで、空のプロパティは省く（[行の形式](#行の形式)）。`graph.ndjson` は 13.6% 小さい。
- `--base` はマニフェスト（`read`）からキーを計算し、要約（`summary`）を再利用するので、変わっていない単位は構文解析しない。そのためマニフェストは 10.8 倍、100 本で 2.36 MB になる。
- ArcadeDB 26.12.1 の `IMPORT DATABASE` は `graph.ndjson.gz` を直接読む（試した）が、zstd は読まない。そのため圧縮は gzip だけを用意している。

既定の全体の実行で増える時間は、単位を既定のレベルで gzip 圧縮する時間である。`--compress gzip` はグラフについて同じだけ加える。上層の `upsert.jsonl` と `apply.sql` は、索引ツールが行ごとに読むので素のテキストのままである。


### 形式 8：型ごとの大きさ、既定の gzip、要約レベル

`--stats` はグラフの行数とバイト数を頂点と辺の型ごとに表示する。`proj100`（形式 7：6,183,897 行、2,263.4 MB）とプログラム 1000 本（形式 7：62,049,275 行、22,458.4 MB）：

| 型 | 種類 | proj100 行 | proj100 MB | 1000 本 行 | 1000 本 MB |
|---|---|---:|---:|---:|---:|
| `REACHES` | 辺 | 4,941,077 | 1,859.2 | 49,553,008 | 18,447.7 |
| `FLOWS_TO` | 辺 | 287,500 | 99.9 | 2,875,000 | 987.0 |
| `USES` | 辺 | 214,355 | 72.4 | 2,143,843 | 715.3 |
| `CONTAINS` | 辺 | 154,301 | 53.0 | 1,543,000 | 523.4 |
| `Statement` | 頂点 | 136,601 | 40.5 | 1,366,000 | 393.9 |
| `HAS_BLOCK` | 辺 | 119,600 | 39.7 | 1,196,000 | 392.2 |
| `BasicBlock` | 頂点 | 119,600 | 20.9 | 1,196,000 | 204.6 |
| `WRITES` | 辺 | 40,600 | 18.4 | 406,000 | 182.6 |
| `READS` | 辺 | 34,800 | 15.6 | 348,000 | 154.7 |
| `PERFORMS` | 辺 | 40,500 | 14.6 | 405,000 | 144.3 |
| `DataItem` | 頂点 | 37,076 | 12.5 | 372,546 | 122.8 |
| `HAS_PART` | 辺 | 35,573 | 11.6 | 357,558 | 115.0 |
| `Paragraph` | 頂点 | 17,700 | 3.9 | 177,000 | 37.4 |
| `PASSES` | 辺 | 576 | 0.2 | 56,000 | 21.0 |
| `CALLS` | 辺 | 288 | 0.1 | 28,000 | 8.6 |
| `DEFINES`、`COPIES` | 辺 | 2,506 | 0.8 | 24,976 | 7.5 |
| `Program`、`Table`、`Column`、`Copybook` | 頂点 | 1,244 | 0.2 | 1,344 | 0.3 |

**どちらも `REACHES` がバイト数の 82%** である（1 辺 372 バイト、1000 本で 4955 万辺）。`proj100` で出力を小さくするために試したこと（2,263.4 MB の JSON lines、GNU gzip）：

- **辺の APOC id を番号 `e1`、`e2`……にする**（今はこう書く）：gzip -6 124.2 MB → 73.7 MB（−41%）、gzip -1 164.5 MB → 102.8 MB。FNV-1a の 16 桁の 16 進数は 1 辺 8 バイトの雑音で、辺は 590 万あった：gzip が消せない唯一の部分だった。
- **辺の両端の `labels` を書かない**（`"labels":["Statement"]`）：番号 id の上で、gzip -1 102.8 → 98.5 MB、gzip -6 73.7 → 76.2 MB（かえって大きい）。採用しない。
- **`REACHES` の `id` プロパティを書かない**（始点、ラベル、`item`、終点から作り直せる）：ラベルも除くと gzip -6 73.7 → 56.3 MB（さらに 24% 減）。schema、削除、問い合わせがすべての辺を `id` で名指すので、しない。
- **頂点の ID を短いハッシュにする**：さらに減るが、ID（`program:PAYROLL`、`statement:PAYROLL//MAIN#3`……）はエクスポートのインタフェースなので、しない。数はすでに JSON の数であり、位置は辺ではなく頂点に 1 回だけ書き、ほとんどの頂点で `file` は `unit` と同じだが除いていない。

形式 8 は既定で gzip を書く（`graph.ndjson.gz`、`upsert.jsonl.gz`。普通のテキストは `--compress none`）。8 MB ごとのメンバーをスレッドで既定の圧縮レベルで圧縮する：ArcadeDB は読め、どの `-j` でもバイト列は同じ（テストあり）。`--level summary` と `--apply-sql` は上を参照。同じリポジトリを 2026-12-21 に測り直した。マシンはほかの作業と共有（経過時間の横にロードアベレージ）：

| | `proj100` | プログラム 1000 本 |
|---|---:|---:|
| `graph.ndjson.gz` | 68.1 MB（gzip レベル 6 で 124.2 MB、レベル 1 で 164.5 MB） | 684.5 MB（レベル 1 で 1,694 MB） |
| `units/` | 41.3 MB | 413.6 MB |
| `manifest.json` | 2.4 MB | 24.0 MB |
| グラフの JSON lines | 2,209.4 MB | 21,975.8 MB（元は 22,458.4 MB） |
| 全体の実行、既定の `-j`（ここでは 12） | 18.6 s（ロード 362）、1,639 MB、CPU 163 s | 145.1 s（ロード 310）、1,824 MB、CPU 1,391 s |
| 全体の実行、`-j 32` | | 71.5 s（ロード 37）、3,940 MB、CPU 1,382 s |
| `--level summary`：グラフ、単位 | 0.64 MB、0.60 MB | 6.67 MB、6.00 MB（449,332 行、118.5 MB） |
| `--level summary`：実行、既定の `-j` | 13.4 s（ロード 310）、1,257 MB | 105.6 s（ロード 245）、1,698 MB |

これらの実行中は、マシン上のほかの作業でロードアベレージが高かった。CPU 時間はマシンのものである。形式 8 の前は、プログラム 1000 本の全体の実行が `-j 32` で 52.1 s、3,972 MB、普通の `graph.ndjson` が 22,449.5 MB だった。

プログラム 200 本のスライス（1000 本の先頭 200 本、`-j` は既定）で、その全体の実行から増分を測った：

| 変更 | 形式 7 | 形式 8、既定 | 形式 8、`--level summary` |
|---|---:|---:|---:|
| プログラム 1 本（コメント行） | | 2.6 s、315 MB、出力 6.1 MB（`upsert.jsonl.gz` 0.67 MB） | |
| copybook `ERR00`（200 本すべて） | 62.1 s、3,644 MB、出力 8,557 MB（`upsert.jsonl` 4,504 MB、`apply.sql` 3,971 MB、単位 82.5 MB） | 28.3 s、1,721 MB、出力 225.2 MB（`upsert.jsonl.gz` 137.3 MB、単位 82.9 MB） | 20.9 s、1,374 MB、出力 7.5 MB（`upsert.jsonl.gz` 1.28 MB） |
| 同じものを `--apply-sql` で | （いつも書いた） | 31.5 s（ロード 13）、1,945 MB、`apply.sql` 3,973 MB（`upsert.jsonl.gz` の 12,443,795 行と削除文から作った 12,445,198 文） | |

その全体の実行：31.1 s（ロード 245）、1,667 MB、`graph.ndjson.gz` 137.4 MB、単位 82.9 MB。`--level summary` では 20.4 s、1,292 MB、グラフ 1.29 MB、単位 1.20 MB。ほかの作業によるロードは 72〜245 だった。

### 形式 12：到達定義の共有集合

**形式 12 は到達定義を共有の `Definitions` 頂点を通して書き、何も失わない：10,000 行ではグラフの行数が 10 分の 1 になり、`analyze` は 4.1 s、1.8 GB（以前は 10.0 s、5.1 GB）、30,000 行では 14.0 s、1.5 GB（以前は 42.2 s、10.2 GB）になった。** 形式 11 では、何にも置き換えられない書き込みが、その記憶域のすべての読み取りへ辺を持ったので、`REACHES` の辺はプログラムの大きさの 2 乗で増えた：NIST の NC のプログラムで行数の 35%、10,000 行では 93%。

- 情報は同じ：どのコーパスでも、形式 11 の `REACHES` の三つ組（書き込み、読み取り、項目）と、形式 12 で `DEFINES_INTO` と `REACHES` を結んだものは、並べ替えて行ごとに同じだった（列「三つ組」）。
- 2026-12-22 にビルドマシン（c7a.32xlarge）で測定、c36d31aaa（形式 11）と形式 12 の release ビルド、`analyze` は既定の `-j` と gzip、`/usr/bin/time`、1 回の実行（10,000 行は 2 回）。生成プログラムは `parse_speed write-corpus` のもの（[performance.md](performance.md#実際の大きさのプログラムのメモリー2026-12-22)）、NIST NC は COBOL 85 テストスイートの NC* のプログラム 95 本。

| コーパス | グラフの行数 | `graph.ndjson.gz` | 単位ファイル | `analyze` | 三つ組 | 集合、その `REACHES`、`DEFINES_INTO` |
|---|---:|---:|---:|---:|---:|---:|
| NIST NC、95 本 | 648,275 → 493,233 | 8.3 → 6.9 MB | 7.7 → 7.4 MB | 2.25 s、841 MB → 2.08 s、846 MB | 227,651 | 7,968、16,372、48,269 |
| 8 × 3,000 行 | 502,857 → 134,122 | 5.5 → 1.7 MB | 3.3 → 1.9 MB | 1.99 s、896 MB → 1.61 s、698 MB | 402,477 | 764、9,397、23,581 |
| 8 × 10,000 行 | 4,730,874 → 457,207 | 48.8 → 5.4 MB | 22.4 → 6.1 MB | 10.0–10.2 s、5.1–5.2 GB → 4.1–4.2 s、1.8 GB | 4,412,482 | 1,446、31,851、105,518 |
| 2 × 30,000 行 | 9,738,084 → 394,945 | 97.4 → 4.4 MB | 39.2 → 4.5 MB | 42.2 s、10.2 GB → 14.0 s、1.5 GB | 9,502,695 | 844、23,917、134,795 |

- 読み取りが共有する集合は少ない：NIST NC でプログラムあたり 84、3,000 行、10,000 行、30,000 行の生成プログラムで 96、181、422。最悪の場合はなお 2 乗で、どの読み取りにも違う書き込みが届くときである。
- full レベルのコストは制御レベルより少し多いだけになった（[制御レベル](#制御レベル)）。
- 問い合わせのコスト：読み取りに届く書き込みは 2 ホップ先にある（`in('REACHES').in('DEFINES_INTO')`、[データフロー](#データフロー)）。
- 調べて決めたこと（2026-12-22）：ほかに測った符号化は、`id` のない辺の行、読み取りごとの書き込みを別ファイルに置くもの、ブロック間、レコード間、文の組の間の辺。粗いものは 5% 未満しか減らさなかった（2 乗は読み取りごとの書き込みの集合にある）。別ファイルは ArcadeDB が取り込めない。

## テスト

頂点と辺の種類ごと、`case` ごとに小さなプログラムを用意し、その出力をテストで固定する。JSON lines を並べ替え、プログラムの隣のファイルと比べる。対象：

- 制御フロー：
  - IF
  - WHEN OTHER のある EVALUATE
  - PERFORM（THRU のあり・なし、TIMES、UNTIL、VARYING、TEST AFTER）
  - インライン PERFORM
  - GO TO、GO TO DEPENDING ON、ALTER
  - AT END、INVALID KEY、ON SIZE ERROR、ON OVERFLOW、ON EXCEPTION とその NOT 形
  - EXEC SQL WHENEVER（GO TO と DO PERFORM）
  - CICS HANDLE CONDITION
  - STOP RUN、GOBACK、EXIT PROGRAM
  - declaratives
- データフロー：
  - MOVE と MOVE CORRESPONDING
  - INITIALIZE
  - READ INTO、WRITE FROM
  - ACCEPT
  - CALL BY REFERENCE、CONTENT、VALUE
  - REDEFINES、RENAMES、集団項目とその中の項目
  - 位置と長さ：集団項目、COMP、COMP-3、OCCURS とそれを REDEFINES する項目、PIC N、PIC G、OCCURS DEPENDING ON の後の項目、見つからない copybook を含むレコード、仮定にすぎない規則。どれも `cobaltite layout` と同じ
  - 分岐を通る REACHES と PERFORM を通る REACHES
  - 形式 12 の集合：1 つの書き込みが 2 つの読み取りに届く（集合 1 つ）、2 つの書き込みが 1 つの読み取りに届く（書き込み 2 つの集合）、1 つの文が 2 つの項目を書き 1 つの文がそれらを読む、集団項目の書き込みがその 2 つのフィールドに届く（項目ごとに集合、ハッシュは同じ）。ID は別の実行でも、文を動かさない編集の後でも変わらない
  - 情報を失わない：どのテストプロジェクトでも `DEFINES_INTO` と `REACHES` を結ぶと形式 11 の `REACHES` になり、それはプログラムの隣の `reaches.tsv` にある
- プログラム間：
  - 静的 CALL と動的 CALL
  - ENTRY USING
  - 1 つのファイルを使う 2 つのプログラム
  - ホスト変数付きの EXEC SQL SELECT、INSERT、UPDATE、DELETE
  - COMMAREA 付きの CICS LINK
  - IBM MQ：ページの方向どおりの MQOPEN と MQCLOSE、実引数が足りない MQCLOSE、MQI の呼び出しでない名前
  - PUT CONTAINER と GET CONTAINER
  - RETURN TRANSID
- 不明：データ項目の CALL、データ項目への ASSIGN、ホスト変数の EXECUTE IMMEDIATE
- EXECUTE IMMEDIATE と PREPARE のリテラル SQL：静的な文と同じ表と列、ホスト変数は `sql-dynamic` のまま
- `--level control`：到達定義のないグラフ全体、schema にはその型が残り、上層も使える。どのテストプロジェクトでも control レベルの単位ファイルは full レベルのものからそれらの行を除いたもので、`links.jsonl` と `shared.jsonl` は full レベルと同じ、control と summary のレベルのマニフェストは full レベルと `level` だけが違う
- `--program`：単位の行は全量のグラフと同じ（APOC 辺のローカル番号を除く）、使う共有の頂点を含み、ほかの単位への CALLS と PASSES はない。プロジェクトにない名前と別のレベルはエラー
- 位置と ID：
  - copybook から COPY された copybook の中の文
  - 入れ子のプログラム
  - PROGRAM-ID が同じ 2 つのプログラム、1 つのファイルの中（`~n`）と 2 つのファイル（`@<unit>`。入れ子のプログラム、データ、`ambiguous` の CALLS と RUNS、マニフェスト、`--jobs 4`、`--program` のエラーと `NAME@<unit>`、`run --coverage --project` の id）
  - 上層で同じ id の 2 つ目のプログラムを加え、また削除すること（1 つ目の単位が changed になること、そのキー、その links、新しく書いた下層と同じこと）
  - 1 つの段落を変えても、ほかの段落の ID が変わらないこと
  - Shift_JIS の二つのコードを持つ文字（≒ X'8790' と X'81E0'）：エンコードして得られないコードのときだけ `bytes` があること。copybook から来た文と、一つのリテラルに両方のコードがある場合も同じ。コードだけを変えた後の上層
- 上層：
  - ソースの変更
  - copybook の変更（それを COPY するすべての単位が変わり、ほかは変わらない）
  - ファイルの削除
  - 設定の変更
  - 呼ばれるプログラムのインタフェースの変更（呼び出し側の links が変わる。`--whole-callers` では呼び出し側が丸ごと変わる）
  - 変わっていないプロジェクト（リストが空）
- 要約レベル：普通の文、基本ブロック、データ項目はなく、すべての辺がファイル内の頂点につながり、要約レベルの上層ができ、別のレベルの下層は拒否されること；
- `apply.sql`：既定では書かず、どの `-j` でも同じバイト列、gzip と普通の upsert のどちらからも同じ；グラフと upsert の既定の gzip と `--compress none` の同じ行；`--stats`；
- インポーター：サンプルプロジェクトの `graph.ndjson.gz`（複数メンバーの gzip）を ArcadeDB に取り込み、`--apply-sql` で書いた上層の `apply.sql` を実行する。`tools/arcadedb.sh` のコンテナを使う（`bash tools/arcadedb-test.sh`）。COBALTITE_ARCADEDB がなければテストは無視され、その理由が表示される。

## 既存の解析との関係

出力は既存の解析を使い、新しく書き直さない。

- **制御フロー：**
  - `cobaltite-semantics` の flow（`flow.rs`）から取る。PERFORM、GO TO、ALTER、SQL WHENEVER、CICS HANDLE を含む文単位のグラフである。
  - 基本ブロックは、そのステップのうち入口と出口が 1 つずつの連続部分である。
  - 辺の `case` は、出ていく文の指定句から読む。
  - `cobaltite-ir` の IR にも基本ブロックはあるが、丸ごとコンパイルできるプログラムにしか作られないので使わない。
- **使用：** `uses.rs`（`Program::uses`、各要素にステップがある）、その記憶域の重なりの判定（REDEFINES、66 レベル、集団項目）、MOVE CORRESPONDING の組から取る。到達定義（`Definitions`、`DEFINES_INTO`、`REACHES`）はこれらの使用から flow の上で計算する。これが唯一の新しい解析である。
- **プログラム間：**
  - 呼び出しと実引数は `calls.rs` から取る。
  - ファイル、表、コンテナは `dataflow.rs` と `embedded.rs` から取る。
  - 列は SQL の構文解析が出せる場合にそこから取る。
- **位置と COPY の連鎖：**
  - コアの位置と木の `copyStatement` ノードから取る。
  - 連鎖は API の `Expansion` と `CopyEntry` から取る。
- **キー：** エクスポートの索引キャッシュから取る。
