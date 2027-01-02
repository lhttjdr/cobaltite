# グラフ出力：制御フローとデータフローの JSON lines（形式 30）

`cobaltite analyze` が書く JSON lines です。各プログラムの制御フローとデータフローをグラフ データベース向けに出力します。

関連：[ai-loop](../ai-loop.md) · [json](../../using/json.md) · [performance](../../execution/performance.md) · [文書の目次](../../README.md#文書の目次)

状態：形式 30。古い形式の下層は終了ステータス 3 で拒否するので、`analyze -o` で新しく書くこと。サイズと速度は[圧縮と速度](speed.md#圧縮と速度)を参照。各部分はその出力をテストが固定している（[テスト](speed.md#テスト)を参照）。

`cobaltite analyze` は、プロジェクトの各プログラムについて文単位の制御フローグラフとデータフローを出力し、プログラム同士をつなぐ呼び出し・ファイル・表・CICS データも出力する。出力は型付きの頂点と型付きの辺からなるグラフで、1 行に 1 つの JSON オブジェクトを書く。グラフデータベース向けである。ArcadeDB に合わせて設計しており、下層は ArcadeDB の Neo4j インポーターが読める形式である。

- [コマンド](#コマンド)
- [出力フォルダ](#出力フォルダ)
- [層](#層)
- [行の形式](#行の形式)
- [ID](#id)
- [位置](#位置)
- [頂点](#頂点)
- [辺](#辺)
- [制御フロー](#制御フロー)
- [データフロー](#データフロー)
- [プログラム間](#プログラム間)
- [記憶域規則が分からないとき](#記憶域規則が分からないとき)
- [ほかのクラスのデータ](#ほかのクラスのデータ)
- [不明](#不明)
- [古い版が書いたグラフ](#古い版が書いたグラフ)
- [単位、キー、マニフェスト](units.md#単位キーマニフェスト)
- [上層](units.md#上層)
- [制御レベル](units.md#制御レベル)
- [要約レベル](units.md#要約レベル)
- [1 本のプログラムへのドリルダウン](units.md#1-本のプログラムへのドリルダウン)
- [ArcadeDB への取り込み](arcadedb.md#arcadedb-への取り込み)
- [圧縮と速度](speed.md#圧縮と速度)
- [テスト](speed.md#テスト)
- [既存の解析との関係](speed.md#既存の解析との関係)

## コマンド

```
cobaltite analyze --project <dir> -o <base> [--level full|summary] [--compress gzip|none]
cobaltite analyze --project <dir> --base <base>/manifest.json -o <upper> [--whole-callers] [--apply-sql]
```

- `--project <dir>`：プロジェクトとその設定 `cobaltite.toml`。`export`、`find` と同じく、ソース、方言、形式、エンコーディング、copybook のパス、SQL プリコンパイラ、CICS を含む。省略すると現在のフォルダ。コマンドラインのソースや `--dialect` などのオプションは効果がないので拒否する。`cobaltite.toml` に書く。
- `-o <dir>`：出力フォルダ。存在しないもの、空のもの、`analyze` の以前の出力のいずれかである。以前の出力は書き直す。それ以外のフォルダは拒否する（[出力フォルダ](#出力フォルダ)）。
- `--base <manifest>`：上層、つまりその下層との差分を出力する。この指定がなければ下層、つまりプロジェクト全体を出力する。上層のマニフェストは拒否する。上層のフォルダには下層との差分しかないためである。
- `--whole-callers`：上層で、他のプログラムとの辺が変わったプログラムを単位ごと丸ごと出力する。索引ツールがプログラム単位でしか置き換えられない場合に使う。
- `-j, --jobs <n>`：同時に解析するファイルの数。1 ファイルに 1 スレッド（既定は CPU ごとに 1 つ、最大 12。各スレッドが約 128 MB の構文解析結果を持つので、利用可能なメモリの半分かつ 1.5 GB 以内）。`check` と同じく、数が違っても出力は同じである。
- `--compress gzip|none`：既定は `gzip`：`graph.ndjson.gz` と `upsert.jsonl.gz` が gzip である（8 MB ごとのメンバーをスレッドで圧縮するので、`-j` がいくつでもバイト列は同じ）。ArcadeDB 26.12.1 の `IMPORT DATABASE` は `.gz` を取り込めるが、`.zst` は読めない。`none` は普通の `graph.ndjson` と `upsert.jsonl` を書く。
- `--level full|control|summary`：既定は `full`、グラフ全体。`control` はデータの到達定義（`Definitions` 頂点と `DEFINES_INTO`、`REACHES` の辺）を除いたグラフ全体である（[制御レベル](units.md#制御レベル)）。`summary` はプログラム、ルーチン、copybook、ファイル、ファイル記述、表、列、コンテナ、トランザクション、節、段落、CALL と EXEC CICS の文だけを書き、プログラムと節・段落の間の CONTAINS、COPIES、ファイル記述への DEFINES、ASSIGNED_TO、STARTS、CALLS、RUNS を書く：ほかの文、基本ブロック、データ項目、`Definitions`、DEFINES_INTO、REACHES、USES、PASSES はない（[要約レベル](units.md#要約レベル)）。レベルはマニフェストに記され、下層は同じレベルでしか使えない。
- `--apply-sql`（`--base` とともに）：`delete.jsonl` と `upsert.jsonl` のための ArcadeDB スクリプト `apply.sql` も書く。この指定がなければ書かない。
- `--program <name>`：1 本のプログラムだけの下層を書く。そのソースファイルの単位を `full` レベルで書く（[1 本のプログラムへのドリルダウン](units.md#1-本のプログラムへのドリルダウン)）。
- `--stats`：グラフの行数とバイト数を頂点と辺の型ごとに、大きい順に表示する。
- `--units-plain`：単位のファイルをバイナリの `.cgu.gz` ではなく普通の `.jsonl` で書く（デバッグ用）。

出力を書けたときの終了コードは 0 である。解析できなかったプログラムがあっても同じで、それらは理由とともにマニフェストに載る（[不明](#不明)を参照）。

### 出力フォルダ

`analyze` が削除するのは自分が書いたファイルだけである。何かを変える前にフォルダを調べ、拒否するときは終了コード 3 で終わり、何があるかをメッセージで伝え、すべてのファイルを元のまま残す。強制するオプションはない。

| `-o` の指定 | 結果 |
| --- | --- |
| 存在しない、または空のフォルダ | 書く |
| 以前の出力（下層または上層、完了・未完了を問わない） | `analyze` が書いたファイルを削除し、書き直す |
| 以前の出力で、横に利用者のファイル（`notes.txt` など）があるもの | 利用者のファイルは残る |
| 以前の出力だが、`units/` の中か `analyze` が使う名前（`schema.sql` など）に利用者のファイルがあるもの | 拒否 |
| それ以外のものが入っているフォルダ | 拒否 |
| プロジェクト、下層、作業フォルダ、またはそれらを含むフォルダ | 拒否。リンクや `..` で指定しても同じ |
| プロジェクト内のフォルダ（`out/` など） | ほかのフォルダと同じ。ソースとしては読まない |
| ファイル | 拒否 |

- 書いている間はフォルダに `analyze.unfinished` があり、古い `manifest.json` を最初に削除する。`analyze.unfinished` があるフォルダや `manifest.json` がないフォルダは完全な層ではない。その実行は中断されたか、エラーで終わっている。同じ `-o` でもう一度実行すればよい。その `units/` にはファイルを置かないこと。単位のファイルと同じ名前のもの（`units/src/payroll.cbl.cgu.gz` など）は、その実行が書いたものとみなして削除する。中断されたときに書いていた、または削除していた出力のファイル（`links.jsonl` など）と同じ名前のものも同じである。
- 2 つの実行が同時に同じフォルダへ書こうとすると、後の実行を拒否する。
- 拒否されたフォルダを使うには、自分で空にするか、別のフォルダを指定する：

```
cobaltite analyze --project demo -o out/base
```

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
- 辺の APOC の `id` は短いローカルなキーにすぎない：`e` とファイル内でのその辺の番号（`e1`、`e2`……）で、書く順に数える。こちらの辺 ID はプロパティ `id` にあり、インポーターは辺のプロパティをそのまま保つ。（単位ファイルでは辺 ID の FNV-1a ハッシュを 16 桁の 16 進数で持つ。[単位ファイル](units.md#単位ファイル)を参照。）インポーターのレコード ID（RID）は内部のものなので使わない。
- 値が空のプロパティ（空のリスト、空文字列、false。ただし `found` と `analysed` は false も書く）は書かない。
- プロパティは平らで、文字列・数・真偽値・文字列のリストに限る。APOC のエクスポートには map がないので、位置はいくつかのプロパティに分けて書く（[位置](#位置)）。
- 値が空のプロパティは省く：空のリスト、空文字列、`null`、および `found` と `analysed` 以外の `false`（文が取り込んだのではないテキストの位置には `copy` が付かない）。
- 1 つのファイルでは、すべての頂点がすべての辺より前に来る。APOC のエクスポートと同じである。
- プログラムの頂点と辺はどれもプロパティ `unit`（属する単位）を持つ（[単位](units.md#単位キーマニフェスト)）。プログラム間で共有する頂点（ファイル、表、列、copybook、コンテナ）は `"unit":"shared"` である。

## ID

ID は `<kind>:<name>` と書く。kind によって型の違う ID を分ける。たとえば入れ子のプログラム `program:A/B` と節 `section:A/B` を区別できる。名前は COBOL が比べるとおり大文字で書く。

| kind | 名前 | 例 |
|---|---|---|
| `program` | PROGRAM-ID。入れ子のプログラムは `OUTER/INNER`。クラス、メソッド、重なる名前は[プログラムの名前](#プログラムの名前)を参照 | `program:PAYROLL`、`program:SHOWS/OBJECT/show(V:S9(9):BINARY)` |
| `missing` | `CALL` にある名前のうち、プログラムが見つからず、しかもプロジェクトのあるプログラムの ID が `program:` とこの名前であるもの。そのプログラムは `CALL` では見つからない。`AS` のあるプログラム（`PROGRAM-ID. S2 AS "EXTY".` の後では `CALL "EXTY"` だけが `program:S2` を見つける）、呼び出しプロトタイプ、`PROCEDURE DIVISION` のないプログラムである。`found: false` の `Program` になる。その ID を持つプログラムがなければ、ID は `program:` と名前になる | `missing:S2` |
| `section` | `PROG/SECTION` | `section:PAYROLL/MAIN-SECTION` |
| `paragraph` | `PROG/SECTION/PARA`。どの節にも属さない段落は節名を空にして `PROG//PARA`。同じ節で同じ名前の 2 つ目の段落は `PARA~2` で、同じ名前の 2 つ目の節も同様 | `paragraph:PAYROLL//MAIN` |
| `statement` | `<段落名>#<n>`：段落の n 番目の文（1 から数え、入れ子の文も本文の順に数える） | `statement:PAYROLL//MAIN#3` |
| `block` | `block:` の後に最初の文の ID。文のない段落の入口は `#0` | `block:PAYROLL//MAIN#3` |
| `data` | `PROG/` と修飾名。いちばん外側から `.` でつなぐ。FILLER は `FILLER~n`（その集団の n 番目、1 から） | `data:PAYROLL/EMP-REC.EMP-NAME` |
| `fd` | `PROG/` と SELECT のファイル名 | `fd:PAYROLL/EMP-FILE` |
| `file` | ASSIGN の外部名。定数はプログラムの書いたとおり、語は[プログラム間](#プログラム間)のとおり | `file:EMPFILE` |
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

ID の中のプログラムの名前は、その PROGRAM-ID、CLASS-ID などを大文字にしたもので、前にそれを含むプログラムの名前が付く。そのような名前がないプログラムや同じ名前のプログラムは、次のように名付ける。`run` のカバレッジも同じ名前を使う（[coverage.md](../../execution/coverage.md#ファイル)）。

- クラスのファクトリ、オブジェクト、クラス オブジェクト（Micro Focus の `CLASS-OBJECT`、Object COBOL 4.1 の lrooxt 17.4）は `FACTORY`、`OBJECT`、`CLASS-OBJECT`。`SELF` またはクラスオブジェクトのデータを使うクラスの `PROCEDURE DIVISION` と、`CLASS-OBJECT` 段落がなく `LOCAL-STORAGE SECTION` のあるクラスの `PROCEDURE DIVISION` は、その中の `INITIALIZATION`（`ACCOUNT/CLASS-OBJECT/INITIALIZATION`、Server Express 2.0 の opclap 11.4.2）。Micro Focus のインデクサーは `INDEXER` にパラメーターを付けたもの（下記）。何も名前を与えないプログラムは種類で名付ける（`PROGRAM`、`METHOD`、`PROPERTY`、`ITERATOR`）ので、`/` で終わる ID はない。
- メソッドは名前とシグネチャ：USING のパラメーターと、名前の後の括弧の中のパラメーターの型をそれぞれ `[V:|O:|PARAMS:]<picture>[:<usage>][[n]]`（BY VALUE、BY OUTPUT、PARAMS。AS がなくても同じ。集団項目は `G<バイト数>`、サイズが分からないときは `G?`：[記憶域規則が分からないとき](#記憶域規則が分からないとき)、または見つからない copybook）と書く。例：`show(V:S9(9):BINARY,V:X)`。`COMP`、`COMP-4`、`BINARY` はそこで `BINARY` になり、`COMP-5` は `COMP-5` です。バイト数のあるパラメーターはバイト数を使い方の後ろに持ちます：`show(V:S9(9):BINARY(4))`。RETURNING は含まない。Enterprise COBOL のシグネチャと同じである（6.4 Language Reference、"Method signature" p. 111、"Method overloading" p. 112）。そのため、オーバーロードを追加、削除、移動しても他の ID は変わらない。
  - `AS` のあるパラメーターは、picture の代わりにそこに書かれた型を大文字で持ち、OCCURS の各次元を `[n]` または `[ANY]` と書く：`show(V:STRING,O:BINARY-LONG UNSIGNED,PARAMS:STRING[ANY])`。型は書かれたとおりにする：`AS TYPE X` と `AS X` の ID は違う。`X` だけなら、別の型を表す REPOSITORY のクラス名でもありうるため。`BINARY-LONG` と `BINARY-LONG SIGNED` の ID も違う。
  - 渡し方を書かないとき、括弧の中のパラメーターは BY VALUE。USING のパラメーターは BY REFERENCE（文字は付かない）だが、`EXTENSION` のメソッドでは BY VALUE（Visual COBOL 12.0 の Method Signature）。この既定を変える `METHODDEFAULT"value"` は拒否する。
  - USING の渡し方は次の渡し方まで続く。括弧の中では自分のパラメーターだけに効く：`(REFERENCE A AS STRING B AS STRING)` は `show(STRING,V:STRING)`。同じページはどちらにも読める（[証拠](../../evidence/README.md#micro-focusメソッドの見出しの括弧の中の渡し方)）。ここで決まるのは ID だけ。
  - `FOR` があるときは、インターフェイスを最後に書く：`CHECKALARM(BINARY-LONG) FOR TYPE IALARM1`。インデクサー（`INDEXER(V:BINARY-LONG) FOR TYPE INTERFACE1`）とプロパティも同じ。1 つのクラスが、名前とシグネチャが同じメンバーを 2 つのインターフェイスのために実装できる（Visual COBOL 12.0 の Methods、Indexers、Properties）。
  - Micro Focus のインデクサーと反復子の ID にもパラメーターが入る：`INDEXER(V:BINARY-LONG)`。パラメーターがなければ名前だけになる：`EVENS`。渡し方を書かないパラメーターも BY VALUE とする。どちらも参照パラメーターを持てないため（COBCH1666）。
  - Micro Focus の演算子（`OPERATOR-ID`、HRLHLHPDFX11）は `OPERATOR` に記号とシグネチャを付けたもの：`OPERATOR +(V:TYPE C,V:TYPE C)`。`/` は `%2F` と書く。`IMPLICIT` と `EXPLICIT` は最後に返す型も持つ：`OPERATOR IMPLICIT(V:TYPE C) RETURNING STRING`。2 つの変換が、返す型だけで異なりうるため。テスト：`operators_have_their_symbol_and_signature_in_their_ids_hrlhlhpdfx11`。
  - ジェネリック メソッドの型パラメーター（`USING T`）は ID に入らない。それだけが違う 2 つのメソッドを述べるページがないため。2 つあれば、2 つ目は `~2` になる。
  - テスト：`overloads_have_the_type_after_as_in_both_headers_guid_c37c8ac1`、`using_without_a_phrase_is_by_value_in_an_extension_method_7q_yz3dnyr3rtzvkoxvlja`、`members_for_two_interfaces_have_the_interface_in_their_ids_l_sgazftlui2b4yrxcgbda`、`indexers_and_iterators_have_their_parameters_in_their_ids_hpb6irkjfz4s1uqblygnuq`、`type_parameters_are_not_in_the_id_oyk5_qkmqopv4yhtvyxjdw`。
- リテラルで書いたメソッド名は大文字小文字をそのまま保つ。Enterprise COBOL は「大文字小文字を区別して」処理する（p. 111）。Micro Focus が呼び出すメソッド名を小文字にするのは OOCTRL(+F) のときだけで、Java のためである（HRLHLHOOXT01）。
- 名前の中の `%`、`/`、`~`、`,`、`@` は `%25`、`%2F`、`%7E`、`%2C`、`%40` と書く。そのため `@<unit>` の `@` が名前の一部になることはない：リテラルの `PROGRAM-ID. "P@X.CBL".` は `P%40X.CBL` で、単位 `X.CBL` の `P` ではない。
- 1 つのソース ファイルの中で、同じプログラムの中または最上位で前と同じ名前のプログラムは `NAME~n`（その名前の n 番目、2 から）。これは PROGRAM-ID が同じ最上位のプログラム 2 本か、シグネチャが同じメソッド 2 つ（Enterprise COBOL は受け付けない、p. 112。ジェネリック メソッドは上記）のときだけ起きる。
- 1 つのプロジェクトの 2 つのファイルで PROGRAM-ID が同じ 2 本のプログラムには、次のように `@<unit>` を付ける。

プロジェクトの別々のファイルに同じ id のプログラムが 2 つあるときは、単位（ファイルのパス）で区別する：`program:PAYROLL@src/old/payroll.cbl`。ほかのファイルにないプログラムは id がそのまま。

- 対象：ほかのプログラムの中になく、プロジェクトの別のファイルにも同じ id があるプログラム。そのすべてに `@<unit>` を付け、元の id のまま残るものはない。そのため、どのファイルが先にあったかで id は変わらない。
- 位置：いちばん外側のプログラムの名前の後で、その下のすべての id に付く：`paragraph:PAYROLL@src/old/payroll.cbl//MAIN`、`data:PAYROLL@src/old/payroll.cbl/EMP-REC`、`program:PAYROLL@src/old/payroll.cbl/INNER`、シグネチャ付きのメソッドは `program:SHOWS@src/shows.cbl/OBJECT/show(V:X)`。各頂点の `unit` がそのパスなので、`@` と単位を取り除けば付かない id になる。
- `~n` との関係：1 つのファイルの同名の 2 つのプログラムは `NAME` と `NAME~2`（上記）で、`@<unit>` はほかのファイルがあるときだけ付く。`src/t.cbl` に `T` が 2 つ、`src/t2.cbl` に 1 つあれば、id は `T@src/t.cbl`、`T~2`、`T@src/t2.cbl` になる：`~n` はファイルの中で数え、`@<unit>` はファイルを区別する。
- マニフェストの `programs` はこれらの id で載せる。このようなプログラムの要約には `plain`（`@<unit>` のない id）がある。
- その名前の CALL（同じ名前の入れ子のプログラムがより近くにないとき）と、それを書いた CICS トランザクションは、そのそれぞれにつながり、`ambiguous` を持つ（[プログラム間](#プログラム間)）。その名前のファイルがあれば、Micro Focus の CALL はそのファイルのプログラムだけにつながる。
- 同じ id の 2 つ目のプログラムを加えると、1 つ目の単位が変わる：その id に `@<unit>` が付く（[上層](units.md#上層)）。それを削除すると、残った方は元に戻る。
- このような名前の `analyze --program NAME` はエラーになり、単位を挙げる。`--program NAME@<unit>` で 1 つを選ぶ（[1 本のプログラムへのドリルダウン](units.md#1-本のプログラムへのドリルダウン)）。
- `run --coverage --project <dir>` も同じ id を書く（[coverage.md](../../execution/coverage.md#ファイル)）。

## 位置

ソースから来た頂点は次のプロパティを持つ：

| プロパティ | 意味 |
|---|---|
| `file` | テキストのあるファイル。プロジェクトのルートからの相対パスで、`/` で区切る。copybook の中のテキストならその copybook |
| `line`、`column` | 最初の文字。どちらも 1 から数える。column は物理行での文字の桁（固定形式の 8 桁目は 8）で、バイトではなく文字で数える |
| `end_line`、`end_column` | 最後の文字（含む）。ないときは書かない |
| `copy` | そのテキストを取り込んだ文の連鎖（`COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE`）。いちばん外側が先で、各要素はその文の `file:line:column`。copybook から来たのでないテキストは `[]` |

`check`、`run`、`test` の JSON とカバレッジの出力も同じ書き方を使う。そちらではオブジェクトとして書く（`{"file":..., "line":..., ..., "copy":[{"file":...,"line":...,"column":...}]}`）。プロパティを平らにするのはここだけである。

## 頂点

| 型 | 何か | `id`、`unit`、位置のほかのプロパティ |
|---|---|---|
| `Program` | プログラム（入れ子のものも含む） | `name`、`source`（そのファイル）、`dialect`、`entries`（ENTRY 名）、`using`（仮引数の ID、順に）、`analysed`（解析に失敗したら false）、`cut`（ソースをそのプログラムの終わりまで読めなかった：[不完全な単位](units.md#不完全な単位)）、`storage_unknown`（どのデータ項目にもオフセットと長さがない理由：[記憶域規則が分からないとき](#記憶域規則が分からないとき)）、`hands_on_return_code`（グラフのどの文も読まない RETURN-CODE の値を呼び出し元に渡しうる：[データフロー](#データフロー)）、`refused_options`（そのオプションが拒否された理由：[不明](#不明)） |
| `Section` | 手続き部の節 | `name`、`declarative` |
| `Paragraph` | 段落 | `name` |
| `Statement` | 文 | `verb`（`MOVE`、`EXEC SQL`、`EXEC CICS` など）、`text`（書かれたとおりのソース、200 文字まで、トークンの順に作る：トークンの間に続く空白、改行、注釈は空白 1 つ、間に何もないトークンはつなげたまま（`G-1`、`A-1B (3:2)`）、継続された語やリテラルは 1 つにまとめ、COPY REPLACING や REPLACE の置き換え後のテキストは置き換えた位置に置く（`(TAG)-WEEK` は `PAYROLL-WEEK`））、`ends`（STOP RUN、GOBACK、EXIT PROGRAM のとき `stop-run`、`goback`、`exit-program`）、`mqi`（IBM MQ の CALL：`MQOPEN` など。[IBM MQ](#ibm-mq)）、`sets_return_code`（true。プログラムの RETURN-CODE を設定しうる CALL。[データフロー](#データフロー)）、`bytes`（`text` のある文字のソースでのコードがテキストから分からないとき。[二つのコードを持つ文字](#二つのコードを持つ文字)） |
| `BasicBlock` | 続けて実行される文の並び | `statements`（その文の ID、順に） |
| `DataItem` | データ記述項 | `name`、`level`、`section`（`file`、`working-storage`、`local-storage`、`linkage` など）、`picture`、`usage`（`display`、`binary`、`packed`、`national`、`index-name` など）、`occurs`（最大回数）、`occurs_depending`、`redefines`（ID）、`index_of`（指標名の表の ID）、`offset`、`length`、`offset_varies`、`unbounded`（[データフロー](#データフロー)。記憶域規則が分からないときは三つともない）。特殊レジスタは `name` と `special_register` だけ（[データフロー](#データフロー)） |
| `Definitions` | データ項目の、その読み取りに届く書き込みの集合（[データフロー](#データフロー)） | `item`（データ項目の ID）。位置はない |
| `FileDescription` | プログラムのファイル（SELECT と FD） | `name`、`organization`（ないときは `sequential`）、`access`（ないときは `sequential`）、`assign`（書いたとおり）、`sort` |
| `File` | 外部ファイル。プログラム間で共有 | `name` |
| `Table` | SQL の表またはビュー | `name`、`schema` |
| `Column` | 表の列 | `name` |
| `Copybook` | `COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE` が指す copybook。文が行われたかどうかによらない | `path`（プロジェクトからの相対パス。cobaltite に付属するものは `<builtin>/...`）、`found`、`builtin`。見つからなかったものは大文字の `name` と `library` も持つ。見つからない名前は、どの文が指しても 1 つの頂点 `copybook:?<NAME>` になる。文が行われなかった理由は、マニフェストのその単位の `warnings` にある（[単位](units.md#単位キーマニフェスト)） |
| `Routine` | CALL が指す実行時のルーチン：Micro Focus Unit Testing Framework、DL/I、Pro*COBOL のルーチン、IBM MQ の呼び出し、コンパイラのライブラリのルーチン | `name`、`kind`（`unit-test`、`dli`、`oracle`、`mq`、`mf-library`、`gc-library`、`ibm-library`、`rm-library`、`acu-library`）、`mq` では `page`（IBM MQ リファレンスのページ）、ライブラリでは `page`、`book`、`executed`（`CBL_TOUPPER` のように Cobaltite が実行するものと、一部の機能を実行する `X"AF"` では `true`） |
| `Container` | CICS のコンテナ | `channel`、`name` |
| `Transaction` | CICS のトランザクション | `name` |

### 二つのコードを持つ文字

`Statement` の `text` に、テキストをエンコードして得られるコードとは別のコードをソースで持つ文字があるとき、`bytes` を持つ。ファイルのエンコーディングで書いたテキストを、ソースのコードのまま 16 進（1 バイトに大文字 2 桁）で表したもの。そのような文字がなければ `bytes` はなく、ほかのプログラムの行は以前と同じである。

- Shift_JIS では ≒ が X'8790'（NEC 13 区）と X'81E0'（JIS X 0208）、纊 が X'ED40'（NEC 選定 IBM 拡張）と X'FA5C'（IBM 拡張）で、デコードするとそれぞれ一つの文字になる。Micro Focus では二つのコードは二つの文字である（HRLHLHDBCS0ZU902。[input.md](../../using/input/README.md#ソースのエンコーディング)）。
- エンコードして得られるコードは WHATWG Encoding Standard のもの：≒ は X'81E0'、纊 は X'FA5C'。X'81E0' の `MOVE '≒' TO A` には `bytes` がなく、X'8790' のものには `bytes` `4D4F5645202787902720544F2041` がある。
- `bytes` は `text` と同じ文字（200 文字まで）を表し、間は空白 1 つ（X'20'）。一つのリテラルが両方のコードを持つこともある。copybook から来た文は copybook のコードを持つ。
- そのような文字のコードが分からないときも `bytes` はない：トークンの残りと別のエンコーディングのファイルの文字、読み込みで自分のバイトが見えなかった文字。ID と名前はテキストのまま。
- 単位のキーはそのファイルのバイトのハッシュなので（[単位、キー、マニフェスト](units.md#単位キーマニフェスト)）、コードだけを変えても単位は変わる。変えていない単位のキーと行はそのまま。

### パスワード

`EXEC SQL CONNECT` の `text` では、文法のどの形式でもパスワードを `***` と書き、その文に `bytes` はない。`CONNECT` を中に持つ文（`IF`、`EVALUATE`、インラインの `PERFORM` など）の `text` も同じである。`CONNECT` のうち文法が知らない部分も `***` とする。テスト `passwords_of_connect_are_not_in_the_graph_bcj1764777205979`、`passwords_of_nested_connects_are_not_in_the_graph_bcj1764777205979`。

- パスワードを持つ Oracle のほかの文も `***` とする。`EXECUTE IMMEDIATE`、`PREPARE`、ブロックのリテラルの中の文も同じである。対象は `IDENTIFIED BY`、`ALTER USER` の `REPLACE`、`ADMINISTER KEY MANAGEMENT` とプラガブル・データベースのパスワードとシークレットである。テスト `passwords_of_statements_of_oracle_are_not_in_the_graph`。
- SQL Server と Db2 の文のパスワードも同じである。`CREATE LOGIN`、`SET ENCRYPTION PASSWORD`、`sp_setapprole` などである（[対象](../../using/input/sql.md#文の中のパスワード)）。テスト `passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph`。古い版の Cobaltite が書いた形式 25 のグラフは、これらを含むことがある。プログラムにそのような文がある場合は、`analyze -o` で新しい下層を書き、古いグラフのファイルを削除し、データベースを読み込み直すこと。
- 形式 16 以前のグラフは `CONNECT` のパスワードを、形式 23 以前のグラフはほかの文のパスワードを含むことがある。`analyze -o` で新しい下層を書くこと。古い形式の下層は拒否する。古いグラフのファイルは削除し、データベースは読み込み直すこと。
- 隠すのは `EXEC SQL` のパスワードだけである。プログラムが項目に転記するパスワードは、その `MOVE` の `text` に残る。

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
| `USES` | Statement | DataItem | `access`（`read`、`write`、`update`、`length`、`any`）、`implicit`、`mq_parameters`、`mq_version`（[IBM MQ](#ibm-mq)） | プログラム |
| `DEFINES_INTO` | Statement（書き込み） | Definitions | | プログラム |
| `REACHES` | Definitions | Statement（読み取り） | | プログラム |
| `READS`、`WRITES` | Statement | FileDescription、Table、Column、Container | `host`（ホスト変数の ID）、`into`、`from` | プログラム |
| `ASSIGNED_TO` | FileDescription | File | | プログラム |
| `COPIES` | Program | Copybook | 文ごとに 1 本：`form`（`COPY`、`INCLUDE`、`-INC`、`++INCLUDE`）とその位置（`file`、`line`、`column`、`end_line`、`end_column`。copybook の中なら `copy` も）。文がどのプログラムの中にもなければ `outside: true` を持ち、辺はソースの次のプログラムから、最後のプログラムより後ろなら最後のプログラムから出る | プログラム |
| `CALLS` | Statement | Program、Routine | `static`（呼び先がリテラルなら true）、`via`（`call`、`link`、`xctl`、`start`） | links |
| `PASSES` | DataItem | DataItem | `order`、`passing`（`reference`、`content`、`value`、`commarea`、`returning`）、`statement`（CALL の ID） | links |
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
| `cics:<condition>` | EXEC CICS。HANDLE CONDITION、AID、ABEND のラベルへ |
| `declarative` | 文から、その文のために実行されうる USE 手続きへ |

`FLOWS_TO` の出る辺がないブロックは、実行単位かプログラムを終える。その最後の文は `ends` を持つ。

辺の作り方：

- case は、制御フローの解析が各つながりを作るときに記録したもの（`cobaltite_semantics::flow::Case`）である。エクスポートはテキストから推測しない。
- ブロックが始まるのは、複数の辺が来る文、`next` 以外の辺の行き先、複数の辺が出る文の次、そして各段落である。
- 文のない段落はそれだけでブロック `block:P/S/PARA#0` になり、`statements` は空である。文のない節は `block:P/S/#0`。
- 文のない WHEN は次の WHEN の文を共有する。WHEN ごとに 1 本の辺があり、`when:1` と `when:2` のようになる。末尾の文のない WHEN、文のない WHEN OTHER、WHEN OTHER がない場合は、EVALUATE の後へ進む。
- ある句とその NOT 句（ON SIZE ERROR と NOT ON SIZE ERROR など）を両方持つ文には `next` の辺がない。どちらかが必ず実行される。
- PERFORM：PERFORM から手続きへ入る辺は `perform`。最後の手続き（THRU）の終わりに達する各ブロックから PERFORM の後へ戻る辺は `return`。TIMES、UNTIL、VARYING があるときは判定へ戻り、`loop` で手続きへ再び入り、`loop-exit` で出る。判定が先のときは、PERFORM 自身にも `loop-exit` の辺がある。最後の手続き自体が PERFORM で終わるときは、内側の手続きの終わりのブロックから外側の PERFORM の後へも `return` がある。
  - 実行される手続きの終わりにあるのが、手続きを実行する他の文であっても同じである：SORT と MERGE（INPUT、OUTPUT PROCEDURE）、XML PARSE、WHENEVER ... DO PERFORM のある EXEC SQL、USE 手続きのある入出力文。
  - 内側の範囲から GO TO で外側の範囲の終わりに達すると、どの方言でも外側の戻りと数える。PERFORM-TYPE"MF" では最も内側の範囲だけが戻る（HRCDRHCDIR53）ので、グラフには、実行では通らない `return` と、それを通って読み取りに届く書き込みがありうる。
- ループのあるインライン PERFORM は `loop` で文に入り、`loop-exit` で出る。最後の文は `next` で PERFORM に戻る。
- 手続きの終わりは次の手続きへも進む（`next`）。PERFORM されないときの流れである。
- EXEC SQL は、手続きを実行する（DO PERFORM）ときも WHENEVER の case を保つ。
- EXEC CICS：HANDLE CONDITION、AID、ABEND が有効でありえ、かつそのように失敗しうる各コマンドから、そのラベルへ。case は書かれたとおりの `cics:<条件>`（`cics:NOTFND`。`cics:PF3`。HANDLE ABEND LABEL は `cics:ABEND`）。HANDLE からは出ない（CICS TS 5.3 Application Programming Reference SC34-7402-00、pp. 314 to 320, 418, 424）：
  - 同じ条件の後の HANDLE や IGNORE CONDITION、PUSH HANDLE と POP HANDLE は、制御フローに沿って追う。
  - RESP または NOHANDLE のあるコマンドは、HANDLE CONDITION と AID のどのラベルへも行かない。
  - コマンドがラベルへ行くのは、マニュアルのそのコマンドの節が挙げる条件に限る。名前が挙げられておらず、既定でタスクを終わらせる条件は ERROR のラベルへ行く。マニュアルにないコマンド（INQUIRE FILE など）は、どの条件もありうる。
  - 古い条件のうち、DSIDERR は FILENOTFOUND であり、case も `cics:FILENOTFOUND` になる。INVTSREQ は RETRIEVE の条件である（CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1、pp. 98, 283）。どのコマンドにもない条件は[不明](#不明)を参照。
  - HANDLE AID：RECEIVE と RECEIVE MAP から。
  - HANDLE ABEND：CANCEL のない ABEND と、条件を持つ各コマンドから。LINK が始めるプログラムが異常終了しうるので、RESP があっても同じである。他の文でのプログラム検査もラベルへ行く。その経路には辺がなく、HANDLE ABEND が `unknown: ["abend"]` を持つ。
- XML PARSE はイベントごとに処理手続きを実行する：手続きの終わりは `loop` で XML PARSE へ戻り、`return` でその後へ進む（Enterprise COBOL 6.4 Language Reference SC27-8713-03、pp. 491, 493）。
- `declarative`：OPEN、CLOSE、READ、WRITE、REWRITE、DELETE、START、UNLOCK から、そのプログラムの USE AFTER ERROR の節へ。節が文のいずれかのファイルを指すとき、またはモード（INPUT、OUTPUT、I-O、EXTEND）を指し、プログラムの OPEN がそのモードでいずれかのファイルを開くときに限る。節の終わりは `return` で文の後へ戻る。USE 自体は実行されず（HRLHLHPDFC0C）、FILE STATUS を設定しない。外側のプログラムの宣言部分（GLOBAL）、USE FOR DEBUGGING、USE BEFORE REPORTING にはまだ辺がない。
- SORT（HRLHLHPDFC04）と MERGE（HRLHLHPDFA01）は自分でファイルを開き、読み、書き、閉じ、そこでそのファイルの USE 手続きを実行する。USING のファイルは INPUT、GIVING のファイルは OUTPUT で開く。プログラムの OPEN がどのモードで開くかは関係しない。
  - USING：SORT または MERGE からの `declarative`。出力手続きがあれば、節の終わりから `perform` で出力手続きへ行く。MERGE は出力手続きがレコードを求める間にファイルを読み、その後で閉じる：そのファイルの各 RETURN と出力手続きの終わりからも `declarative` がある。
  - GIVING：入力手続きの終わりからの `declarative`。入力手続きがなければ文から。
  - 節の終わりは `declarative` で節の始めへも行き、USING の節からは GIVING の節へも行く：これらの操作は 2 つ以上失敗しうる。
- `declarative`：OPEN、CLOSE、READ、WRITE、REWRITE、DELETE、START、UNLOCK から、そのプログラムの USE AFTER ERROR の節へ。節が文のいずれかのファイルを指すとき、またはモード（INPUT、OUTPUT、I-O、EXTEND）を指し、プログラムの OPEN がそのモードでいずれかのファイルを開くときに限る。節の終わりは `return` で文の後へ戻る。外側のプログラムの宣言部分（GLOBAL）、USE FOR DEBUGGING、USE BEFORE REPORTING にはまだ辺がない。

## データフロー

- `USES` は各文を、その文が読み書きする各データ項目につなぐ。使用の解析が見つけたもの（`Program::uses`）である：
  - 書かれる項目：MOVE（CORRESPONDING も含め、項目ごとに 1 本）、COMPUTE などの算術文、INITIALIZE（それが指す項目。REPLACING があれば、その中の指定された項類の項目、HRLHLHPDF90B）、READ INTO、RETURN INTO、ACCEPT、STRING と UNSTRING の受け側、SET、CALL と INVOKE の BY REFERENCE の実引数（`update`：呼ばれたプログラムやメソッドが読み書きするかもしれない。ただし IBM MQ の呼び出しがパラメーターの方向を示すときはそれに従う。[IBM MQ](#ibm-mq)）。
  - Micro Focus の `INVOKE A AS C "m"` の A は `update`：メソッドのデータであり、"setValue"（clintr0k）のようにメソッドが読み書きするかもしれない。どのメソッドかは見ない。そこにあるオブジェクト参照は `read`
  - CALL または INVOKE の RETURNING または GIVING の後の項目は `write`。Micro Focus では `update`。呼ばれるプログラムやメソッドの見出しの項目がその記憶域を使い（HRLHLHDPF602）、呼び出し規約 1024 では最初のパラメーターになる（HHMXCHMIXL19）ので、プログラムはそれを読むことも、そのままにすることもできる。RM/COBOL の CALL でも `update`：USING の実引数と同じである（Language Reference 12、283 ページ）。
  - EXEC SQL のホスト変数は、文の中の位置によって `read` か `write` になる。PL/SQL ブロックとストアドプロシージャの CALL では次のとおり。
    - INTO と `:=` の対象、関数の結果、`OUT` のバインドは `write`。USING のバインドは方向を書かなければ `IN` で、`read`。
    - ホスト変数だけの実引数（標識変数も含む）は `update`。方向を知っているのはプロシージャだけだからである。`IN OUT` のバインドとカーソル変数も同じ。
    - 式である実引数（`P(:A + 1)` など）とホスト表の添字は `read`。
    - `EXECUTE ... USING` のホスト変数は、準備したテキストが値を与えうるとき `update`（Pro*COBOL Programmer's Guide 10.2、9-22）：PL/SQL ブロック、CALL、RETURNING、またはファイルの中でリテラルでないテキスト。それ以外は `read` で、Db2 では常に `read`。OpenESQL で値を与えるのは、`OUT`、`OUTPUT`、`INOUT`、`? =` のある呼び出し（Visual COBOL 12.0 の cdz1742952471651）と、ファイルの中でリテラルでないテキストだけです。そのような呼び出しのカーソルの `CLOSE` が `OPEN ... USING` のホスト変数に与える値は示しません。
    - OpenESQL では、CALL のパラメーターは書かれた方向に従い、書かれていなければ入力である。EXECSP のパラメーターは OUT または OUTPUT があるときだけ出力である（Visual COBOL 11.0、HRDBRHESQL04、HRDBRHESQL0F）。
    - どれも前の書き込みを終わらせない。文が失敗することも、代入まで進まないこともある。
  - INDEXED BY の指標名は、それだけで 1 つの `DataItem` になり、`usage: index-name` と `index_of`（その表の ID）を持つ。レコードの一部ではないので（HRLHLHPDF40F）、`level`、`offset`、`length` はない。SET、PERFORM VARYING、添字は、項目と同じように使う。SEARCH はその表の指標を、VARYING が同じ表の指標を指すときはその指標を、`implicit` 付きで読み書きする。SEARCH ALL は前の値を読まない（HRLHLHPDFC01）。SET が各呼び出しの指標に与えた値は次の CALL に引き継がれない。
  - 表を含む集団項目を使う文は、その表の DEPENDING ON の項目を読む（`implicit` 付き）。集団項目の長さがそれで決まるからである（HRLHLHPDF40F）。集団項目が値を受け取り、その項目が中にあるときは読まない。表の要素 1 つだけを使うときも読まない。
  - WRITE FROM と REWRITE FROM は FROM の項目を読み、レコードを書く。
  - READ と RETURN は、記憶域を共有するファイルの 01 レコードをすべて書く（HRLHLHPDFB02）。
  - Micro Focus の FDCLEAR があるとき（DIALECT"ENTCOBOL" も設定する）、WRITE はレコードを読んだ後にファイルの 01 レコードもすべて書くので、それまでに転記した内容は後の読み取りに届かない（HRCDRHCDIR35）。SAME RECORD AREA のファイルは除く。SAME AREA だけのときはページに記述がないので、WRITE は消去するかもしれないだけで、両方の値が後の読み取りに届く。失敗した WRITE の後もプログラムが続くときも同じで、失敗した WRITE はレコード領域を変えない（HRLHLHPDFC0E）。文に INVALID KEY がある、ファイルに FILE STATUS がある、またはエラーの USE 手続きがあるときである。
  - Micro Focus のポインターの参照外し（`P1::X`、`X AT P1`、`DATA AT P1`）のポインターは `read` である。その番地の記憶域に書くときも同じである（la9sNSuv1cVrJ577_SFSKA）。
  - `length`：項目の長さだけを使う。`LENGTH OF X` や `FUNCTION LENGTH(X)` である（HRLHLHPDF70O）。DYNAMIC LENGTH の項目はそこでは `read` になる。`any`：そのアドレスを使う、またはファイルの句がその項目を指すが、文がそれを読むか書くかは分からない。
  - 暗黙の使用（FILE STATUS、SQLCODE と SQLCA、CRT STATUS、ファイルのレコードとキー、画面の項目）は `implicit: true` を持つ。
  - 1 つの文が 1 つの項目を 2 通りに使うときは、それぞれに辺がある：`USES[read]` と `USES[write]`。`MOVE T1(I) TO T1(J)` のように 1 つの名前で表を読み書きする文は、`update` を 1 つ持つ。
  - ある項目を読み書きする文は、その項目と、上にある集団項目（`HAS_PART` を上へたどる）の `USES` の辺で見つかる。集団項目の MOVE や `VALUES (:GRP)` の辺は 1 本で、集団項目そのものにつながる。
- ファイルの句が指す項目は、そのファイルの文の暗黙の使用である。

  | 句 | `read` | `write` |
  | --- | --- | --- |
  | RECORD KEY | KEY のない乱呼び出しの READ（HRLHLHPDFB02）、WRITE（HRLHLHPDFC0E）、REWRITE（HRLHLHPDFB05）、乱呼び出しの DELETE（HRLHLHPDF80B）、KEY のない START（HRLHLHPDFC05） | |
  | ALTERNATE RECORD KEY | WRITE、REWRITE | |
  | RELATIVE KEY | 乱呼び出しの READ、WRITE、REWRITE、DELETE、KEY のない START | 順呼び出しの READ、ACCESS SEQUENTIAL の WRITE |
  | RECORD VARYING DEPENDING ON（HRLHLHPDF40I） | WRITE、REWRITE、RELEASE | READ、RETURN |
  | LINAGE（HRLHLHPDF40E） | WRITE、OPEN OUTPUT | |

  - 乱呼び出しとは、ACCESS RANDOM、または NEXT も PREVIOUS もない ACCESS DYNAMIC である。
  - READ や START に KEY があれば、そこに書かれた項目または分割キーが読まれ、ほかのキーは `any` になる。
  - FIRST または LAST があって KEY のない START（ISO 2002 と GnuCOBOL）はキーを読まない：キーは `any` になる。
  - WRITE FROM と REWRITE FROM は先にレコードを埋めるので、その中のキーに前の書き込みは届かない。
  - ここでの `write` は、文が失敗することがあるので、前の書き込みを終わらせない。
- `READS` と `WRITES` は、レコードを移す文から `FileDescription` へ向かい、`host`、`into`、`from` を持たない。GLOBAL のファイル（HRLHLHPDF40A）は、それを記述するプログラムのものである。
  - `READS`：READ（HRLHLHPDFB02）と RETURN（HRLHLHPDFB04）。
  - `WRITES`：WRITE（HRLHLHPDFC0E）、REWRITE（HRLHLHPDFB05）、DELETE（HRLHLHPDF80B）、RELEASE。
  - SORT（HRLHLHPDFC04）と MERGE：USING のファイルは `READS`、GIVING のファイルは `WRITES`。文自身のファイル（SD）は、USING があれば `WRITES`、GIVING があれば `READS` を得る。
  - GENERATE と TERMINATE：レポートのファイルは `WRITES`。
  - OPEN、CLOSE、START、UNLOCK、INITIATE、DELETE FILE（HRLHLHPDF80C）はレコードを移さず、どちらの辺も持たない。
- 書き込みが読み取りに届くとは、ある項目を書く文が、制御フローのある経路上で、その項目を読む文の前の最後の書き込みでありうることをいう。名前ではなく記憶域で数える：集団項目の書き込みは、その中の項目を読む文に届く。ある項目の書き込みは、それを REDEFINES する項目や重なる項目（66 レベルの RENAMES を含む）を読む文に届く。「ありうる」を表し、少なくとも 1 つの経路で成り立つ。
  - 経路は `FLOWS_TO` のもので、PERFORM、その戻り、宣言部分を含む。
  - PERFORM は各回の後にも働く：変化させる項目に BY の値を加え、WITH TEST AFTER では条件を判定する（HRLHLHPDFB01）。ループの中の書き込みはこの読み取りに届き、ループの前の書き込みは 1 回の後にも残っているときだけ届く。`USES` と `REACHES` ではこれらは PERFORM 文のものである。変化させる項目は読まれ、書かれる。
  - バイトで数える：`T(1)` と `T(2)`、`X(1:4)` と `X(5:4)`、REDEFINES の中で共通のバイトがない 2 つの部分は、互いに届かない。添字や部分参照に変数があれば、どの要素でも、項目のどの部分でもありうる。DEPENDING ON のある表の後のように項目の位置が分からないときは、記憶域を共有するすべての項目を数える。BY REFERENCE で渡すものは、その表のすべての要素として数える。
  - 書き込みは、必ず値を与えるバイトについてだけ前の書き込みを終わらせる：MOVE、INITIALIZE、SET、ON SIZE ERROR のない算術文。集団項目の書き込みは、中の項目が書かれるまでその項目に届き、すべてのバイトが書かれるまで集団項目に届く。添字や部分参照に変数のある書き込みは、何も終わらせない。INITIALIZE は、FILLER、REDEFINES のある項目、指標データ項目、REPLACING があるときは他の項類の項目を変えない（HRLHLHPDF90B）。ポインターについては前の書き込みを終わらせない。PERFORM VARYING は、変化させる項目への書き込みを、最初の判定の前に FROM で、また各回の後に終わらせる。AFTER があれば、各回の後に終わらせるのは毎回変わる項目への書き込みだけである。`EXEC SQL` 文も、暗黙に書く項目（SQLCODE と SQLCA）の前の書き込みを終わらせる。READ INTO と ACCEPT は失敗して項目を変えないことがある。STRING と UNSTRING は全体に届かないことがある。CALL は書かないかもしれない。成功しなかった READ や RETURN の後のレコード領域は不定なので（HRLHLHPDFB02）、その前の内容もありうる出所として残る。
  - PERFORM TIMES の回数は最初の回の前に 1 度だけ読まれる：本体の中でのその項目への書き込みは届かない。
  - どの経路も届かない文（STOP RUN の後にあり、どの PERFORM も名指さない段落など）の書き込みは、実行されうる文に届かない。
- SCREEN SECTION の画面は `DataItem` ではない。画面またはそれを含む集団を名指す文が、その項目を暗黙に使う：
  - DISPLAY は FROM と USING の項目を読む（HRLHLHPDF50C、HRLHLHPDF50W）。
  - ACCEPT は TO と USING の項目に書くが（HRLHLHPDF50T）、変えないこともある。指令 ACCEPTREFRESH があれば、先に USING の項目を読む（HRCDRHCDIR10）。
  - どちらも、LINE や COLUMN などほかの句の項目を読む。
- UPDATE のない画面からの ACCEPT は、その項目に書く。Micro Focus のプログラムでは、`implicit` の付いた `read` もある：何かを入力する前に、欄が項目の内容を表示する（HRLHLHPDF801。既定の設定、Server Express 4.0 SP2 の uiadcf）。UPDATE があれば `update` である。指令 MS があれば、欄は空白で始まるので `read` はない（HRLHLHDMSO01U909）。SECURE や NO-ECHO があるときも、空白だけが表示されるので `read` はない（HRLHLHPDF50Q）。欄を先に表示しない ADISCTRL の設定は読まないので、そのときも `read` がある。
- CRT STATUS の項目は、画面からの ACCEPT が書く（HRLHLHPDF205）。Micro Focus のプログラムでは、画面の ACCEPT、位置、FROM CRT、WITH、MODE IS BLOCK、例外の句のいずれかを持つ ACCEPT、そして CONSOLE IS CRT があるときはほかの形式 1 の ACCEPT である（HRLHLHPDF801）。`F1 AT P1`（P1 はポインター）の AT は位置ではない（la9sNSuv1cVrJ577_SFSKA）。
- 特殊レジスタ RETURN-CODE は、`special_register: true` を持ち位置のない `DataItem` で、いちばん外側のプログラムの `data:PROG/RETURN-CODE` である。そのプログラムか、その中のプログラムがこのレジスタを名指すときだけある。Micro Focus では、名指すプログラムごとに 1 つある。
  - CALL は暗黙にこれを書き、それまでの書き込みを終わらせる。プログラムは、呼び出したプログラムが自分のレジスタに残した値を受け取る（HRLHLHPDF804）。RETURNING か GIVING があるとき、項目がプログラムの返す値である方言（Micro Focus、IBM、ILE、Fujitsu、Hitachi、2002 年以降の規格）では書かない。RM/COBOL では GIVING が実引数を 1 つ増やすだけなので書き（Language Reference 12、pp. 21、283）、規則が `by_value` の giving を参照渡しに設定するときも書く。自分の規則を使う GnuCOBOL、ACUCOBOL-GT、NonStop COBOL、1985 年の規格では書かない。
  - ON EXCEPTION か ON OVERFLOW を持つ CALL と、呼び出すプログラムが分からない CALL の後では、それまでの値も出所になりうる。フィードバックコードに OMITTED を指定した Language Environment のサービス（`CALL "CEEDAYS" USING ... OMITTED`）の後も同じである（Enterprise COBOL 6.4 Programming Guide、p. 790）。
  - IBM のプログラムで EXEC SQL を実行した後の RETURN-CODE は「might not be valid」である（同じ手引き、p. 509）。この文はそれを書き、それまでの値も出所になりえ、`unknown` に `return-code` がある。
  - `CBL_AND` などの Micro Focus の論理ルーチンは値を変えない（HRCLRHCALL0E）。ビット 2 を持つ呼び出し規約も同じである（HHMXCHMIXL19）。
  - 自分の値を持たない GOBACK、EXIT PROGRAM、STOP RUN は、暗黙にこれを読む。STOP RUN は見出しに RETURNING か GIVING があってもこれを読む。項目がプログラムの返す値である方言では、GOBACK と EXIT PROGRAM は読まない。
  - これを設定しうる CALL は、レジスタを名指さないプログラムでも `sets_return_code: true` を持つ。これを持たない CALL はレジスタを変えない。
  - `Program` は、レジスタの値を呼び出し元や実行環境に渡しうるのに、グラフのどの文もそれを読まないとき、`hands_on_return_code: true` を持つ：レジスタを名指さずにそのような CALL か EXEC SQL を持つか、GOBACK、EXIT PROGRAM、STOP RUN なしに終わりに達する場合である。これで、値を設定するプログラムから読むプログラムまで `CALLS` に沿ってたどれる。
  - Micro Focus では、内側のプログラムは自分のレジスタ `data:PROG/INNER/RETURN-CODE` を持つ（HRLHLHCLANU020）。そこに残した値は CALL によって外側のプログラムに届く。
  - クラスのメソッドが 1 つのレジスタを使うかどうかを述べる Micro Focus のページはない。グラフはクラスのレジスタとみなし、メソッドがそれを名指すか、そのような CALL を持つとき、項目は `unknown` に `register` を持つ。
- ほかの特殊レジスタも、プログラムが名指すときは同じ形の `DataItem` になる。文による使用は暗黙である。
  - SORT-RETURN：ファイルの SORT と MERGE が書き、RELEASE と RETURN が読む。IBM の SORT は SORT-CONTROL などのレジスタも読む
  - TALLY は EXAMINE が、XML-CODE とイベントのレジスタは XML PARSE が、JSON-CODE と JSON-STATUS は JSON GENERATE と JSON PARSE が書く
  - LINAGE-COUNTER：LINAGE のあるファイルごとに一つ。OPEN が設定し、WRITE が読んで設定する
  - EIB の項目：EIBRESP、EIBRESP2、EIBFN、EIBRCODE は CICS の各コマンドが、ほかはページがその項目を挙げるコマンドが書く
  - PAGE-COUNTER と LINE-COUNTER：報告書ごとに一つ。INITIATE が設定し、GENERATE と TERMINATE が読んで設定する
  - DEBUG-ITEM のように、何が書くか分からないものは `unknown` に `register` がある。WHEN-COMPILED や CURRENT-DATE などは値で、項目ではない
- CD の項目は、RECEIVE、SEND、ENABLE、DISABLE、PURGE、ACCEPT MESSAGE COUNT が暗黙に読み書きする。FOR INITIAL があると、キューは最初の文の前に値を持つので、`unknown` に `register` がある。
- GENERATE と TERMINATE は、REPORT SECTION の項目を暗黙に読む（HRLHLHRWRI10、HRLHLHRWRI11、HRLHLHRWRI17）：
  - GENERATE：CONTROL の項目、SUM の加数（UPON があればその DETAIL だけ）、各見出し、ページ脚書き、制御脚書き、指定した DETAIL の SOURCE の項目。報告書そのものの GENERATE は DETAIL を出力しない
  - TERMINATE：ページ見出しとすべての脚書きの SOURCE の項目。そこにある制御項目は、最後の GENERATE が保存した値を持つので、もう読まない
  - 合計カウンターは `DataItem` ではないので、その値がどこから来てどこへ行くかは示さない
- 引数を持つ節の PERFORM（Micro Focus）は、実引数を読み、仮引数を書く。節の後で、節の見出しの RETURNING の項目を読む。BY REFERENCE の仮引数に対する実引数は `update` である（GUID-5F718DAC、GUID-7241BE36、GUID-B798A606）。
- Pro\*COBOL（Programmer's Guide 10.2）：
  - 実行される各文は、ソースでその前にある CONTEXT USE のコンテキストを暗黙に読む（12-6）
  - ORACA=YES があると、文は ORACA のフラグを読み、その文について述べる項目を書く（8-17 から 8-21）。このオプションがなければ、ORACA にこれらの使用はない
  - `SET DESCRIPTOR 'd' ... REF DATA = :A` の後、`'d'` を使う EXECUTE、OPEN、FETCH は A を読むか書く（10-6）。REF のない記述子を通る値の流れは示さない
  - SQLDA は DESCRIBE が書き、OPEN、EXECUTE、FETCH が読む。そのアドレスにある項目は分からない
  - INTO の先が LOB のロケーターか SQL-ROWID である SELECT、FETCH、RETURNING は `update` である。ALLOCATE がそこに置いたものを必要とするためである（4-26、5-13、13-5、13-6）。ロケーターを含む集団では、集団が `write`、その中の各ロケーターが暗黙の `update` になる。PL/SQL ブロックの中と、INTO のある GET DESCRIPTOR、EXECUTE、CALL では、ロケーターは `write` である。元の値を使うかどうかを述べたページはない
- Db2 と OpenESQL の SQLDA は、コロンの有無にかかわらず、それを埋めて SQLN を残す DESCRIBE と PREPARE INTO では `update`、OPEN、FETCH、EXECUTE（INTO DESCRIPTOR も含む）では `read` である（Db2 12 for z/OS SQL Reference SC27-8859-02、pp. 1979、1981、1985、2165）。後の三つがそのアドレスで使うものは示さない：`unknown` に `address`。
- OCCURS DEPENDING ON の表を持つ集団項目を使う文は、DEPENDING ON の項目も暗黙に読む。「操作の開始時」の反復回数を使うためである（HRLHLHPDF40F）。表そのものの SEARCH と SORT も同じである。
  - 表の位置の添字 ALL も同じである（`FUNCTION SUM(T(ALL))` など）。その時点で存在する反復を表すためである（HRLHLHPDF791、Enterprise COBOL 6.4 Language Reference SC27-8713-03、p. 503）。Micro Focus の JSON GENERATE と JSON PARSE で最後の添字を省いた表も同じである。
  - レコードの中でその表の後にある項目も、反復回数によって位置が動くなら DEPENDING ON の項目を読む。Micro Focus で ODOSLIDE があるとき（HRLHLHPDF40F）、IBM（SC27-8713-03、p. 206）、Hitachi COBOL2002（3021-3-605-60、p. 496）で、長さだけを使う場合を除くすべての使用が当たる。項目が動くかどうかが Cobaltite の規則にまだない方言（Fujitsu、RM/COBOL、1985 年の規格、`-std` のない GnuCOBOL）も、位置が回数で決まりうるので、この読み取りがある。要素の中に DEPENDING ON の表を持つ表の要素も同じである。
  - **反復回数が変わると項目は別のバイトになり、そのバイトに書いた文から `REACHES` が届く**。別の名前で書いたものも含む。TAIL が T の後にあり、N が T の回数なら、`MOVE "3" TO T(3). MOVE 2 TO N. DISPLAY TAIL.` は最初の MOVE が書いたものを表示する。同じように、表には項目に書いたものが届く。N を書く文から項目への辺はない。N に届く書き込みを見ること。どの実行にも現れない辺がありうる：
    - N の値は追わず、項目がありうる位置だけを見る。
    - N を変える 1 つの文の中では、MOVE、SET、INITIALIZE、算術文の受け取り側と、一度だけ読む送り側についてだけ順序が分かる。CORRESPONDING のときと、ほかの作用対象については分からない。
    - GLOBAL と EXTERNAL の項目では文の順序を見ない。ファイルの中の N の変更は、すべての書き込みと読み取りに対して数える。
    - SYNCHRONIZED の項目、仮定の項目（仮定規則または UDT066、サイズだけではない）、`USAGE BIT` の項目、またはレイアウトが不明なレコードでは、SYNCHRONIZED の項目とそのグループで後に続く項目に最小位置がなく、その後の移動する項目の room は ANYWHERE のままで、表の前の書き込みもその項目に届く。その前の項目とそれを含むグループは計算した最小位置を保ち、グループの room はグループ自身のレイアウトが仮定、ビット、不明のときだけ ANYWHERE になる。仮定、`USAGE BIT`、レイアウト不明の項目の room は ANYWHERE。表の中の項目は最も外側の表の room を取るので、きれいな外側の表の中の `USAGE BIT` の表は外側の表の room になる。REDEFINES は再定義される項目の位置から始まり、長ければ後の項目へ延びるので room は計算する。
    - IF の後やループの中のように経路が合流するところと、1 つのレコードにこのような回数が複数あるとき。
  - その項目が集団の中にあり、集団が値を受け取るだけのときは読まない。集団の最大の長さを使うためである。
  - その項目が集団の外にあるとき、集団の書き込みは最小の反復回数の範囲でだけ前の書き込みを終わらせる。残りの要素は数えられないことがあり、そのときは前の値を保つ。
  - BY REFERENCE で渡す集団では読まない。呼び出されるプログラムが自分の記述を持つためである。
- SET ADDRESS OF（HRLHLHPDFC03）の後、連絡節の項目は、そのアドレスを持つ項目を表す：一方の名前による書き込みは、もう一方の名前による読み取りに、共有するバイトについて届く。
  - アドレスはポインターを通してもたどる：`SET P TO ADDRESS OF X`、`SET ADDRESS OF LK TO P`。ポインターについては文の順序を数えない：ファイルが与えるすべてのアドレスを持つとする。UP BY や DOWN BY の後は、そのレコードの中のどこかである。
  - 一方の名前による書き込みは、もう一方の名前による書き込みを終わらせない。
  - アドレスがわからないとき（呼び出し元や呼ばれるプログラムが設定するポインターなど）、SET 文は `unknown` に `address` を持つ。項目の ADDRESS OF を BY REFERENCE で渡す CALL や INVOKE、それにアドレスを与える EXEC CICS（`ADDRESS CWA(ADDRESS OF LK)`、`GETMAIN SET(ADDRESS OF LK)` など）も同じである。このようなコマンドは、それより前に SET ADDRESS OF が与えたアドレスを終わらせる。ただし条件の後もプログラムが続くとき（RESP、RESP2、NOHANDLE、HANDLE CONDITION、IGNORE CONDITION）は除く。
- プログラムの 1 回の呼び出しが残したものは、次の呼び出しでもそこにある（HRLHLHPDF804）：プログラムが戻るときに残っている書き込みは、プログラムの始めと各 ENTRY 文から先の読み取りに届く。
  - LOCAL-STORAGE は除く。INITIAL のプログラムと、その中に含まれるプログラムも除くが、その EXTERNAL のレコードは残る（HRLHLHPDF409）。
  - SET ADDRESS OF で結び付けた連絡節のレコードは、STICKY-LINKAGE（HRCDRHCDIR6S）があるときだけ、次の呼び出しでも結び付いている：`"1"` では呼び出される入口のパラメータでないレコード、`"2"` ではすべてのレコード。
  - プログラムがパラメータに残したものは、呼び出し元が渡した項目にある：CALL 文がそれを持ち、次の CALL がそれを読む。
  - ソースから再び呼び出されると分かる場合に、これらの辺がある：ENTRY 文、RETURNING、または CICS のもの（DFHEIBLK、DFHCOMMAREA）以外のパラメータがあるか、同じファイルのプログラムが、複数の場所から、ループの中で、または再び呼び出されるプログラムから呼び出す場合である。
  - ソースからそれが分からず、残したものが読み取りに届くはずのときは、`Program` が `unknown` に `next-call` を持つ。
- 直接、または同じファイルの他のプログラムを通して自身を呼び出すプログラムは、すべての呼び出しで 1 つの WORKING-STORAGE を使う：`REACHES` は、これらの CALL をプログラム間の CALL と同じようにたどる。LOCAL-STORAGE（HRLHLHPDF306）または RECURSIVE があるプログラムは、実行中に再び呼び出されることがありうる：それ自身、またはそれが呼ぶ同じファイルのプログラムが、ファイルにないプログラムを呼び出すか INVOKE を持ち、残る項目が書かれも読まれもするとき、`Program` は `unknown` に `next-call` を持つ。LOCAL-STORAGE があるメソッドも同じである（HRLHLHOOXT07）。
- クラス、クラスオブジェクト、オブジェクトのデータ（HRLHLHOOXT04 ～ HRLHLHOOXT06）は、そのメソッドの呼び出しの間で残り、次にどのメソッドが呼び出されるかはソースから分からない：メソッドが戻るときに残したものは、そのクラスのすべてのメソッドの読み取りに届く。
  - INVOKE、`OB::Method()`、`OB::Prop`、`NEW` のとき、およびファイルにないプログラムの CALL のときにあるものも、ほかのメソッドに届く。その後には、ほかのメソッドが書いたものがありうる。
  - 1 つのクラスのオブジェクトは区別しない：あるオブジェクトのデータへの書き込みは、別のオブジェクトのデータの読み取りに届く。
  - クラスの間はたどらない：ほかのクラスのメソッドが使えるレコードは、その `DataItem` の `unknown` に `external` を持つ。継承されるデータ（DATA IS PROTECTED または RESTRICTED、および WITH DATA がもたらすもの：HRLHLHOOXT02）と、PROPERTY、PUBLIC、PROTECTED、INTERNAL のある項目である。
  - そのような項目を、自分の名前でもそれを使うそのクラスのメソッドに参照で渡す INVOKE は、`unknown` に `alias` を持つ。
- 1 つのソースファイルのプログラムの間では、共有する記憶域について `REACHES` が CALL をたどる：GLOBAL の項目（HRLHLHPDF40A）、外部名が同じ EXTERNAL のレコード（HRLHLHPDF409）、これらの句を持つファイルのレコード。
  - CALL の時点にある書き込みは、呼ばれるプログラムの読み取りに届く。戻る時点（GOBACK、EXIT PROGRAM、手続き部の終わり）にある書き込みは、CALL の後の読み取りに届く。ある CALL が残した値は次の CALL のときにもある。ある呼び出し元が書いた値が、別の呼び出し元に戻ることはない。
  - 呼ばれるプログラムで必ず実行される書き込みは、前の書き込みを終わらせる。CALL に ON EXCEPTION や ON OVERFLOW があるとき、またはファイルにないプログラムを呼ぶことがあるときは、前の書き込みも残る。
  - 集合は、読むプログラムの項目のものである。その書き込みは、ファイルのどのプログラムの文でもありうる。
  - 1 つの EXTERNAL レコードの 2 つの記述は、バイトで比べる。
  - ファイルの間はたどらない：EXTERNAL の項目のレコード、または EXTERNAL のファイルのレコードは、その `DataItem` の `unknown` に `external` を持つ。メソッドの中でも同じである。別のファイルのプログラムがそれを読み書きできる。
  - そのような項目を、自分の名前でもそれを使うプログラム（またはそのようなプログラムを呼ぶプログラム）に参照で渡す CALL は、`unknown` に `alias` を持つ：一方の名前による読み書きは、もう一方の名前については示さない。
  - 同じ記憶域を 2 か所で参照渡しする CALL や INVOKE も `alias` を持つ（`USING A A`、`INVOKE A AS C "m" USING A`、集団とその中の項目など、HRLHLHPDF804）：呼ばれるプログラムは、一方のパラメーターで書いたものをもう一方で読むことがある。呼ばれるプログラムが読むだけのときも示す。リテラルから重ならないとわかる部分（`T(1) T(2)`、`A(1:4) A(5:4)`）と IBM MQ の呼び出しは除く。メソッドの後の括弧の中の引数（`OB::M(A A)`）は INVOKE の引数と同じである。
- 形式 12 からは、読み取りに届く書き込みはその集合である `Definitions` 頂点を通る：`書き込み -DEFINES_INTO-> Definitions -REACHES-> 読み取り`。同じ項目を同じ書き込みが届く読み取りはこの頂点を共有するので、グラフは書き込みと読み取りの組ごとの辺の代わりに、各集合を一度だけ持つ。
  - ある書き込みがある項目についてある読み取りに届くのは、`item` がその項目で、その読み取りへ `REACHES` を持つ `Definitions` 頂点へ、その書き込みが `DEFINES_INTO` を持つときであり、そのときに限る。失われるものはない：2 つの辺を結ぶと、形式 11 の `REACHES` の辺が得られ、違うのは後の形式が正した三つ組だけである（どのテストプロジェクト、NIST の NC のプログラム、[圧縮と速度](speed.md#圧縮と速度)の生成プログラムでもテストした）。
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
  - 1 つのファイルの 01 レコードは記憶域を共有する（HRLHLHPDFB02）。SAME RECORD AREA のファイルのレコードも同じである（HRLHLHPDF20A）。それぞれが、その最初のレコードへの辺を持つ。RECORD のない SAME AREA は、Micro Focus と RM/COBOL では同じで、IBM では ORGANIZATION INDEXED または RELATIVE のファイルの間だけ同じである。ほかの方言では辺ができない。
- 66 レベルの項目の ID は、COBOL の修飾と同じくレコード名を含む `data:P/REC.ALIAS` である。プログラムが定義し（DEFINES）、レコードの部分ではない。
- 項目のレコード内の位置。`cobaltite layout` が示すものと同じで、同じ解析から取る：
  - `offset`：属する 01 または 77 レベルの項目の先頭からのバイト数。表の中の項目は最初の出現の位置
  - `length`：1 回の出現のバイト数（何回まで出現しうるかは `occurs`）
  - どちらもポインターを設定の大きさで数える。Micro Focus では `platform = "unix"` または `P64` があれば 8 バイト、`platform = "windows"` または `NOP64` があれば 4 バイト。プラットフォームがなければ大きさはわからず、`unknown` がそれを示す（[設定方法](../../using/directives.md#ポインターと-return-code-の大きさ)）
  - `offset_varies: true`：前にある OCCURS DEPENDING ON で位置が動く（`layout` の `~`）。このとき位置は出現回数が最大のときのもの
  - `assumed: ["layout"]`：仮定にすぎない規則か、複数バイトの文字を含む通貨文字列の長さ（[UDT066](../../unspecified-behaviour.md#登録済みの点)）で決まる（`layout` の `!`）
  - 分からないとき（`layout` の `?`。見つからない copybook を含むレコードなど）は、どちらも書かず、`unknown` に `layout` を入れる（[不明](#不明)）
  - `unbounded: true`：OCCURS UNBOUNDED のため最大の値がない。その表（`occurs_depending` があり、`occurs` はない）、それを含む集団（`length` がない）、その後の項目（`offset` がない）に付く
  - バージョンの記憶域規則が分からないときは、これらをどれも書かず、`unknown` に `storage-rules` を入れる（[記憶域規則が分からないとき](#記憶域規則が分からないとき)）。
  ある項目と、それが REDEFINES する項目の位置は同じである。

## プログラム間

プログラム間の辺は複数のプログラムに依存するので、どちらのプログラムの単位にも入れず、links 単位に入れる。この単位は毎回、各プログラムのインタフェース要約から作り直す（[単位](units.md#単位キーマニフェスト)を参照）。

- **CALL：**
  - `CALLS` は CALL 文から呼ばれるプログラムへ向かう。`static`（字面の呼び先なら true）と `via`（`call`、`link`、`xctl`、`start`）を持つ。
  - `PASSES` は各実引数から、呼ばれるプログラムまたは ENTRY の USING の同じ位置の仮引数へ向かう。`order`（1 から）、`passing`（`reference`、`content`、`value`、`commarea`）、`statement`（CALL の ID）を持つ。
  - CALL の RETURNING または GIVING の後の項目と、呼ばれるプログラムの見出しの対応する項目も `PASSES` でつなぐ。`order` は 0、`passing` は `returning`。何が返るかはソースの方言で決まる。見出しの項目が `returning` かどうかは設定の規則で決まる。Micro Focus のソースに別の方言の規則を代用すると、`result_of_call` は Storage だが `returning` がないので、`PASSES` がなく `parameter` になる（RIF-107）。

    | 方言 | `PASSES` | 見出しにその項目がないとき |
    | --- | --- | --- |
    | Micro Focus | `returning` がある（Micro Focus の規則）とき双方向。別の方言の規則を代用すると `returning` がなく、`PASSES` なしで `parameter`（RIF-107）。2 つは同じ記憶域である（HRLHLHDPF602） | なく、何も示さない：項目はプログラムの RETURN-CODE か、GOBACK GIVING が指すものを受け取る（HRLHLHPDF804） |
    | RM/COBOL | 双方向。実引数が 1 つ増えるだけである（Language Reference 12、283 ページ） | なく、何も示さない：この句は無視される（190 ページ） |
    | IBM、ILE COBOL、富士通、日立、2002 年以降の規格 | プログラムから CALL へだけ。`back: true` を持つ（Enterprise COBOL 6.4 Language Reference SC27-8713-03、323 ページ） | なく、CALL の `unknown` に `parameter` |
    | GnuCOBOL、ACUCOBOL-GT、NonStop COBOL、1985 年の規格 | なく、`parameter` がある：何が返るかを述べる資料がない | 同じ |

    - Micro Focus のソースに別の方言の規則を代用し `syntax = "MF"` のときは `returning` がないので、この辺がなく `parameter` がある。次の場合もこの辺がなく、`parameter` がある：扱いの異なる方言の 2 つのプログラムの間。Micro Focus で呼び出し規約が異なるとき、または規約が 1024 で RETURNING が片方にしかないとき。RETURNING のある ENTRY。
    - 呼ばれるプログラムの作業記憶節かファイル節のレベル 01 か 77 の仮引数は写しである：`PASSES` は実引数からそれへ一方向に伸び、`back` はなく、`parameter` もない。見出しの RETURNING か GIVING の後の項目、またはレベル 01 か 77 でない仮引数がその連絡節のレコードでないとき、`PASSES` がなく CALL の `unknown` に `parameter` がある。
    - 見出しが欠落した COPY 文であるときは `PASSES` がなく、CALL が RETURNING か GIVING の後の項目か項目の実引数を持てば `parameter` がある。どちらもなく、リテラルだけの CALL には何も付かない。
    - GOBACK には見出しの項目の `USES` がなく、辺はその項目から始まる。INVOKE にはこの `PASSES` がまだない。メソッドをその INVOKE とつないでいないため。
  - BY REFERENCE の実引数と COMMAREA は双方向に渡る。返りの辺は `back: true` を持つ。
  - WORKING-STORAGE または FILE SECTION のパラメーターは写しなので（Micro Focus）、BY REFERENCE でも `back: true` の辺はない。
  - 1 つの文が複数の CALLS 辺に、または 1 組の項目が複数の PASSES 辺に現れるとき、ID は角括弧で区別する：`PASSES[<文の ID>#<order>]`。プログラムが自分の仮引数を自分自身に渡すとき、返りの辺は番号の後に `<` を付ける：`PASSES[<文の ID>#<order><]`。
  - 名前がどのプログラムを指すかは、`cobaltite run` と同じく名前の有効範囲で決まる（HRLHLHCLANU008、HRLHLHPDF804。Enterprise COBOL 6.4 Language Reference, pp. 86, 87）：まず呼び出し側に含まれるプログラム、次に内側から外側へ、それを囲む各プログラムに含まれるもの、最後に独立したプログラムと ENTRY 名である。Micro Focus では、ENTRY はその名前のプログラムがないときだけ対象になる。これは `cobaltite run` と同じ扱いで、マニュアルは CALL にどちらの名前も認めるが（HRLHLHPDF804）、順序は述べていない。Micro Focus の `CASE`（HRCDRHCDIR1R）では、独立したプログラムや ENTRY は、大文字と小文字が CALL と同じときだけつなぐ。これは `cobaltite run` と同じ扱いで、id は大文字のままである。引用符のない `PROGRAM-ID` は書いたとおりです（HRCDRHCDIR1R）。`UCA082` のどのレベルも `CALL` を変えません。`UCA082` は、`NOCASE` と `FOLD-CALL-NAME"LOWER"` で `SET ... TO ENTRY` や `ADDRESS OF PROGRAM` の名前に大文字があるときだけのものです。Micro Focus とほかの方言の間では、それぞれの名前が自分のファイルの規則に従う。項目の中の名前も定数と同じく大文字と小文字を数えます：Micro Focus の `CASE` では、同じ大文字と小文字の独立したプログラムか ENTRY だけをつなぎ、一つの項目に `"sub"` と `"SUB"` があればそれぞれにつなぎます。`ambiguous` は一つの書き方が複数のプログラムを見つけるときだけ付きます。囲むプログラムに含まれるものは、COMMON があるか、呼び出し側自身であるときだけ対象になる。Micro Focus では、入れ子のプログラム自身とその中のプログラムがそのプログラムを見つけるのは、それが再帰的なときだけである。GnuCOBOL では常に見つける（cobc 3.2）。Enterprise COBOL は再帰的な入れ子のプログラムを認めない（p. 102）。したがって、別のファイルに入れ子になったプログラムは、それを含むプログラムの外からは呼ばれず、同じ名前の独立したプログラムと並んで `ambiguous` になることもない。CICS の LINK と XCTL は独立したプログラムだけに届く。
  - どの単位にもない呼び先、または呼び出し側がその名前を参照できない呼び先は `found: false` の `Program` になり、CALLS 辺は出さず、その文は `unknown` に `not-found` を持つ。
  - 同じ有効範囲で複数のプログラムがその名前で入れるとき（プロジェクトの複数のファイルにある同じ PROGRAM-ID のプログラム、[プログラムの名前](#プログラムの名前) を参照、複数のプログラムの同じ ENTRY 名、または Micro Focus 以外でのプログラムと ENTRY）は、そのそれぞれへの CALLS 辺に `ambiguous: true` を付け、それぞれの USING への PASSES も書く：実行単位がどれをロードするかはビルドとロードの方法により、ソースからはわからない。Micro Focus では、複数のファイルにある PROGRAM-ID の CALL は、`cobaltite run` と同じく、その名前のファイルにあるプログラムだけへ行く（[プログラムの写し](../../using/program-names.md#a-copy-of-a-program)）。
- **ファイル：**
  - 各 `FileDescription` は外部名で `File` に `ASSIGNED_TO` する。
  - 同じ名前を ASSIGN する 2 つのプログラムは、その `File` 頂点を共有する。
  - 名前は `cobaltite run` がファイルを開くときの名前で、環境による名前のマッピングは含まない。
    - 定数は書いたとおり。Micro Focus は名前の前の PRINTER を無視する。
    - Micro Focus の 1 つの ASSIGN に複数の名前があるときは、最初の名前。
    - 外部名は、語の最後のハイフンより後を大文字にしたもの。EXTERNAL の後の語、Micro Focus で ASSIGN"EXTERNAL" を指定したときのすべての語、IBM の語がそうである。`UT-S-MASTER` は `file:MASTER` になる。
    - Micro Focus で ASSIGN"EXTERNAL" を指定しないとき、SELECT 自身のファイル名は書いたとおり。
    - ASSIGN にしか現れない語は、書かれたとおり：Micro Focus 2.3 Update 1、2.3 Update 2、6.0 と、プロジェクトの `[unspecified]` が `UFI027` を受け入れるほかの版（[execution.md](../../dialects/compatibility/execution.md)）。それ以外では unknown；
  - 名前がデータ項目にあるもの（値が実行時までわからない。GnuCOBOL と、ASSIGN"EXTERNAL" を指定しない Micro Focus は、宣言のない語もデータ項目とする）、名前のない PRINTER、ほかの方言で 1 つの ASSIGN に複数の名前があるものは[不明](#不明)とする。
  - SORT の作業ファイルの SD には、ASSIGNED_TO も `unknown` もない。
- **SQL：**
  - `READS` と `WRITES` は EXEC SQL 文から表へ向かい、文が列を名指すときは列へも向かう。
  - PREPARE や EXECUTE IMMEDIATE のリテラル SQL 文字列は EXEC SQL 文の SQL として読む：その文から表と列へ `READS` と `WRITES` があり、[不明](#不明)にならない。ホスト変数や式のテキストは `sql-dynamic` のままである。
  - 選択リストが `*` のときは、列ではなく表を読むとする。
  - ホスト変数は `host` に並べ、`USES` でもつなぐ（入力は `read`、出力は `write`）。書かれるもの（INTO、VALUES、SET）は `into`、読まれるものは `from` に並べる。
  - 限定のない列は、それを囲む問い合わせまたは文から見えるただ一つの表の列とする。複数の表が見えるときは Column の辺を出さず（文は `unknown` に `sql-name` を持つ）、Table の辺は残る。
  - INSERT の列の並び、および UPDATE と MERGE が設定・挿入する列は、限定がなくても変更される表の列とする。`INSERT INTO T1 (A) SELECT B FROM T2` は `T1.A` を書き、`T2.B` を読む。
  - `INSERT ALL` と `INSERT FIRST` の各 INTO は、その表と並べた列を書く。VALUES と WHEN の名前は問い合わせの列であり、問い合わせの側で読むとする。
  - PL/SQL ブロックのレコードによる `INSERT ... VALUES` と `UPDATE ... SET ROW` は表を書くとし、列は出さない。
  - UPDATE と DELETE の FROM または USING の表は読むとする。`UPDATE E SET A = 1 FROM T1 AS E` のように、変更する表をそこでの別名で指すとき、辺は `E` ではなく表 `T1` のものとする。
  - Db2 の `FINAL TABLE` と `OLD TABLE`（SQL Reference SC27-8859-02、1055 ページ）：その中の文は自分の表に書き、外側の問い合わせはその表と列を読む。
  - 限定名は、いちばん近い問い合わせまたは文が表に付けた名前とする（MERGE の USING も同じ）。FROM、WITH、USING の問い合わせが選択リストで名付ける列に辺はなく、その問い合わせの中の列にはある。`*` を通る列はそこの表の列とする（`SELECT S.A FROM (SELECT * FROM T1) S` の `T1.A` など）。`*` が複数の表にわたるときや UNION の中のときは辺がなく、`sql-name` を持つ。
  - SQL Server の表ヒント（`WITH (NOLOCK)` など）は結果を変えない。
  - 一つの文が読み書きする列（`SET A = A + 1` など）は両方の辺を持つ。
  - 列でない名前に辺はない：
    - Oracle の括弧のない関数（`SYSTIMESTAMP`、`LOCALTIMESTAMP`、`DBTIMEZONE` など）と疑似列（`ORA_ROWSCN` など）、SQL Server の `DATEADD(DAY, 1, D)` などの日付部分。
    - `UID`、CONNECT BY のない問い合わせの `LEVEL`、`ASC`、`DESC`。Oracle の語だが、SQL Server または Db2 では列でありうる：辺はなく、`sql-name` を持つ。
    - 予約語（`NULL` や `DEFAULT` など）と、`XMLELEMENT` の要素名。
    - 読めないテキストの前の語（`TRIM(LEADING '0' FROM A)` の `LEADING`、`INTERVAL 1 DAY` の `INTERVAL` など）と、`CONVERT(DATETIME, A)` の型（Oracle の CONVERT ではそこに型はない）：辺はなく、`sql-name` を持つ。
    - 問い合わせが自分の列に付けた名前（ORDER BY の中と、その問い合わせの外）。
    - PL/SQL ブロックの変数、パラメーター、レコード。条件や SET にある限定のない変数名は列でもありえ、PL/SQL は列を優先する：辺はなく、`sql-name` を持つ。INSERT の VALUES では列ではない。
    - `CURRENT_USER`、`SESSION_USER`、`CURRENT_TIME` など。SQL Server または PostgreSQL では関数だが、Oracle では列でありうる：辺はなく、`sql-name` を持つ。
- **CICS：**
  - COMMAREA 付きの LINK と XCTL は `CALLS`（`via` で区別）で、COMMAREA の項目から呼ばれるプログラムの DFHCOMMAREA への `PASSES` を両方向に持つ（`back: true`）。
  - PUT、DELETE、MOVE の移す先は `Container` への `WRITES`、GET と MOVE の移す元は `READS` である（`channel/name` は字面から）。
  - RETURN TRANSID と START は `Transaction` への `STARTS` である。
  - プロジェクトの `[cics.transactions]` 表がトランザクションのプログラムを書いていれば、`RUNS` でトランザクションをそのプログラムにつなぐ（links 単位。表にあるがどの単位にもないプログラムは `found: false` の `Program`。複数のファイルにある PROGRAM-ID には、そのそれぞれへ `ambiguous: true` の `RUNS`）。

### IBM MQ

MQI の CALL は MQI の呼び出しとして示す：その文は `mqi` を持ち、見つからないプログラムではなく kind が `mq` の `Routine` を `CALLS` する。呼び出しのページがパラメーターを示していれば、各実引数はそのパラメーターの方向どおりに使われる。

- COBOL プログラムは、普通の `CALL 'MQxxx'` と IBM MQ の copybook（CMQV など）で IBM MQ を呼ぶ。プリコンパイラーはない（IBM MQ 9.4 q023750_、q023730_）。呼び出しはリテラルの名前で、またはデータ項目が取りうるただ 1 つの名前で分かる。
- 分かる呼び出しは、IBM MQ 9.4.x のそれ自身のページを読んだ 25 個（「Function calls」q101640_ の子ページ）で、すべて下の表にある。ほかの名前はプログラムの呼び出しである。
- MQCB_FUNCTION（q101730_）は呼び出しではない：「No entry point called MQCB_FUNCTION is provided by the queue manager」。このページは MQCB が指定するコールバックに渡すパラメーターを述べるだけである。`CALL 'MQCB_FUNCTION'` はその名前のプログラムの呼び出しで、プロジェクトになければ `found: false` になる。IBM MQ 9.4 Developing Applications Reference の 622-623 ページで読んだ（[evidence](../../evidence/cics-mq.md#ibm-mq-calls)）。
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
  | MQCTL | 9.4 q101790_ | Hconn、Operation、ControlOpts（input） |
  | MQDISC | 9.4 q101800_ | Hconn（input/output） |
  | MQDLTMH | 9.4 q101810_ | Hconn（input）、Hmsg（input/output）、DltMsgHOpts（input） |
  | MQDLTMP | 9.4 q101820_ | Hconn、Hmsg、DltPropOpts、Name（input） |
  | MQGET | 9.4 q101830_ | Hconn、Hobj（input）、MsgDesc、GetMsgOpts（input/output）、BufferLength（input）、Buffer、DataLength（output） |
  | MQINQ | 9.4 q101840_ | Hconn、Hobj、SelectorCount、Selectors、IntAttrCount（input）、IntAttrs（output）、CharAttrLength（input）、CharAttrs（output） |
  | MQINQMP | 9.4 q101850_ | Hconn、Hmsg（input）、InqPropOpts、Name（input/output）、PropDesc（output）、Type（input/output）、ValueLength（input）、Value、DataLength（output） |
  | MQMHBUF | 9.4 q101860_ | Hconn、Hmsg、MsgHBufOpts、Name（input）、MsgDesc（input/output）、BufferLength（input）、Buffer、DataLength（output） |
  | MQOPEN | 9.4 q101870_ | Hconn（input）、ObjDesc（input/output）、Options（input）、Hobj（output） |
  | MQPUT | 9.4 q101880_ | Hconn、Hobj（input）、MsgDesc、PutMsgOpts（input/output）、BufferLength、Buffer（input） |
  | MQPUT1 | 9.4 q101890_ | Hconn（input）、ObjDesc、MsgDesc、PutMsgOpts（input/output）、BufferLength、Buffer（input） |
  | MQSET | 9.4 q101900_ | Hconn、Hobj、SelectorCount、Selectors、IntAttrCount、IntAttrs、CharAttrLength、CharAttrs（input） |
  | MQSETMP | 9.4 q101910_ | Hconn、Hmsg、SetPropOpts、Name（input）、PropDesc（input/output）、Type、ValueLength、Value（input） |
  | MQSTAT | 9.4 q101920_ | Hconn、Type（input）、Stat（input/output） |
  | MQSUB | 9.4 q101930_ | Hconn（input）、SubDesc、Hobj（input/output）、Hsub（output） |
  | MQSUBRQ | 9.4 q101940_ | Hconn、Hsub、Action（input）、SubRqOpts（input/output） |

- どの呼び出しでも、参照渡しの実引数の `USES` 辺は方向から `access` を持ち（input は `read`、output は `write`、input/output は `update`）、パラメーター名の `mq_parameters` を持つ。`REACHES` もそれに従う：MQOPEN が設定しうるハンドルはそれを読む MQCLOSE に届き、前の呼び出しの CompCode は MQCLOSE に届かない（MQCLOSE は書くだけ）。呼び出しは失敗して出力を元のままにすることがあるので、前の書き込みを終わらせない。
- 実引数がパラメーターより多いか少ないか、OMITTED があれば、文は `unknown: ["mq-arguments"]` を持ち、実引数は `update` のままである。
- キュー名はデータである：オブジェクト記述子（MQOD）として渡す項目がキュー名を持ち、`REACHES` はそれに値を与えた MOVE を示す。ObjDesc として渡す実引数（MQOPEN、MQPUT1）は全体として使い（input/output）、その中で MQOD の 1 つのフィールドに収まる各項目はそのフィールドとして使う：`access` はフィールドの方向から、`mq_parameters` は `ObjDesc.<フィールド>`。
  - フィールドは MQOD バージョン 4 のすべてで、COBOL の宣言（q098100_）が与えるとおり前のフィールドの直後に置く（SYNCHRONIZED がないので埋め草バイトはない）：ObjectName は 12-59 バイト目。
  - ObjectRecPtr 以降のオフセットは POINTER の大きさによる。ページは一つの大きさを示さない（MQOD_CURRENT_LENGTH は「value differs by platform or version」、ポインタは 32 ビットのアプリケーションで 4 バイト、64 ビットで 8 バイト）。コピー集はこれらのフィールドを POINTER と宣言するので、プログラムの POINTER と同じ長さとする：方言 IBM では 4。Micro Focus では P64 または `platform = "unix"` があれば 8、それ以外は 4 で、プラットフォームがないときも 4 とする。MQCHARV（ObjectString、SelectionString、ResObjectString）は POINTER と 16 バイト（q094690_）。
  - 記憶域規則が POINTER の大きさを示さないとき（組み込みの規則はすべて示す。`storage.address` のない自前の規則ファイルだけが当たる）、POINTER を含む集団項目には長さがない。そのときその構造体のフィールドは、POINTER より前のものも含めて区別せず、実引数全体の辺だけがある。POINTER のない構造体（MQDMHO など）は区別する。
  - 記憶域規則が分からないバージョン（MF:VC-3.0 など。[記憶域規則が分からないとき](#記憶域規則が分からないとき)）では、方言の組み込みの規則、つまり 4 バイトの POINTER でフィールドを区別する。項目に `offset` はない。
  - プログラムはポインタのフィールドをバイト列として宣言できる（MQCHARV、q094690_、p. 238：`COPY CMQCHRVV REPLACING POINTER BY ==BINARY PIC S9(9)==`）。最初の POINTER からは、各ポインタ（または MQCHARV 全体）があるはずの位置にちょうど実引数の項目がある間だけフィールドを区別する。バイト列の長さが違うとき（P64 でのこの 4 バイトなど）は、最初のポインタ以降のフィールドを区別しない。
  - 方向は「Field details for MQOD」（q098105_）による：KnownDestCount、UnknownDestCount、InvalidDestCount、ResolvedQName、ResolvedQMgrName、ResObjectString、ResolvedType は output、ほかは input。そのうち 3 つはページが input とも output とも呼ばないので、方向は文面から推定した（pp. 451-452）：SelectionString（「If SelectionString is provided」）、ResObjectString（「will not be returned, but the length will be returned」）、ResolvedType（「the type of the resolved (base) object being opened」）。
  - output の MQCHARV（ResObjectString、MQSTS の ObjectString と SubName）は、呼び出し側が MQCHARV に記したバッファーに文字列を返す（q094690_、p. 240）。メンバーはそれぞれの `access` を持つ：VSPtr、VSOffset、VSBufSize（「must be initialised with the length of the buffer provided」）は `read`、VSLength は `write`、VSCCSID は `update`（呼び出し側の値を読むのか自分の値を返すのかをページは述べない）、MQCHARV 全体は `update`。したがって `MOVE 100 TO MQOD-RESOBJECTSTRING-VSBUFSIZE` は MQOPEN に届く。
  - ObjectName と ObjectQMgrName は MQOPEN で「when ObjectName is the name of a model queue」のとき input/output である。ソースからはそれが分からないので、MQOPEN では `update`、MQPUT1 では `read` とする。
  - `mq_version`：フィールドの表は「The remaining fields are ignored if Version is less than」2（RecsPresent から）、3（AlternateSecurityId から）、4（ObjectString から）と書く。そのようなフィールドの辺は `mq_version`（呼び出しがそれを使う最小の Version）を持つ。バージョン 1 の MQOD は 168 バイト目で終わる。Version フィールドの値はデータでグラフはそれを追わないので、辺は残し、いつ成り立つかを示す。バージョン 1 のフィールドは `mq_version` を持たない。
  - `implicit: true`：CALL が書くのは実引数で、その中の項目ではない。ほかの暗黙の使用と同じである。実引数そのものの辺は暗黙ではない。
  - `REACHES` は呼び出しが読むフィールドに従う：ObjectName への MOVE は ObjectName として MQOPEN に届く。呼び出しの書き込みは実引数全体のものである。
  - 区別しないもの：2 つのフィールドにまたがる項目（すべてのフィールドを含む集団など）。
- 7 つの呼び出しのオプション構造体も、その COBOL の宣言とフィールドの説明（IBM MQ 9.4 Developing Applications Reference）から同じように分ける：

  | パラメータ（呼び出し） | 構造体、ページ | 区別するフィールド | 区別しないものと理由 |
  |---|---|---|---|
  | ControlOpts（MQCTL） | MQCTLO q095800_、pp. 291-294 | StrucId、Version、Options（input） | Reserved（「The value must be zero」）、ConnectionArea（「an input and output field to the callback function」で、MQCTL に対する方向ではない） |
  | DltMsgHOpts（MQDLTMH） | MQDMHO q096320_、pp. 310-312 | StrucId、Version、Options（input） | なし |
  | DltPropOpts（MQDLTMP） | MQDMPO q096430_、pp. 312-315 | StrucId、Version、Options（input） | なし |
  | InqPropOpts（MQINQMP） | MQIMPO q097210_、pp. 367-376 | StrucId、Version、Options、RequestedEncoding、RequestedCCSID（input。後の 2 つは Options の説明の「input value」による、p. 371）、ReturnedEncoding、ReturnedCCSID（output） | Reserved1 以降：COBOL の宣言（p. 368）は Reserved1 に PICTURE がなく、ReturnedName は MQCHARV の 5 つのフィールドのうち 3 つだけで、TypeString（MQCHAR8）を PIC S9(9) BINARY とする |
  | SetPropOpts（MQSETMP） | MQSMPO q100270_、pp. 555-559 | StrucId、Version、Options、ValueEncoding、ValueCCSID（input） | なし |
  | Stat（MQSTAT） | MQSTS q100520_、pp. 562-571 | StrucId、Version（input）、ほか（output）。ObjectString、SubName（MQCHARV）、OpenOptions、SubOptions は `mq_version` 2 | なし |
  | SubRqOpts（MQSUBRQ） | MQSRO q100400_、pp. 559-561 | StrucId、Version、Options（input。Options は「One of the following options must be specified」から推定）、NumPubs（output） | なし |

  - 呼び出しに渡すほかの構造体（MQMD、MQPMO、MQGMO、MQCNO、MQSD、MQBO、MQCBD、MQPD など）は分けない：そのフィールドはこれらの表にない。
- 呼び出しと同じ名前のプロジェクトのプログラムは、ほかのルーチンと同じく `CALLS` の行き先になる。変わるのは `CALLS` だけである：各単位はプロジェクトのほかの部分を見ずに解析するので、文は `mqi` を持ったままで、`USES` と `REACHES` も MQI の方向に従う。

## 記憶域規則が分からないとき

方言のそのバージョンの記憶域規則が分からないとき、グラフはオフセット、長さ、集団項目のサイズを書かず、各プログラムが理由を持つ。`cobaltite layout` と `run` はそのようなバージョンを拒否し、言語サーバーのホバーもそこではオフセットを示さない。

- どのバージョンか：`releases/*.toml` に `checked` がなく、ページを読んでいないもの。たとえば `dialect = "MF:VC-3.0"`。あるバージョンの規則はそのままほかに使えない：Micro Focus の 2.2 Update 1 までは `INTLEVEL"4"` がなければ COMP-X は 8 バイトまで、その後は 16 バイトまで（HRLHLHCLANU943）。`cobaltite.toml` の `rules` か別の方言が記憶域規則を与える（[dialect-versions.md](../../dialects/dialect-versions.md)）。
- `Program`：`storage_unknown`。理由のテキストで、"The storage rules of ... are not known ... known to hold only at MF:VC-2.1, MF:VC-2.2, ..." のようになる。規則が分かるときは書かない。
- `DataItem`：`offset`、`length`、`offset_varies`、`assumed` を持たず、代わりに `unknown: ["storage-rules"]` を持つ。名前、レベル、picture、usage、OCCURS、REDEFINES と辺は残る。
- メソッドの ID：集団項目のパラメーターは `G<バイト数>` ではなく `G?`。MF:VC-3.0 では `show(G?)`、MF:VC-11.0 では `show(G5)`。
- 集団項目のサイズだけが違う多重定義はこのとき同じシグネチャになり、ソースで二つ目のものは `show(G?)~2` になる（[プログラムの名前](#プログラムの名前)）。その ID はメソッドの順序に依存し、一つを動かすと二つが入れ替わる。これらの ID をキーにするインデクサーは、並べ替えの後にそのような ID を同じメソッドとみなさないこと。
- 規則がわかると（`rules` による場合も、使う Cobaltite がその版の規則を知っている場合も。Micro Focus 2.1 から 2.3 Update 2 と 8.0 から 12.0）、`show(G?)` は `show(G5)` になり、そのメソッドの中のすべての ID も変わる。下層の形式が同じなら、`analyze --base` はその単位を `changed` に入れて丸ごと削除する。古い形式の下層は拒否され、グラフ全体を作り直す（[units.md](units.md)）。どちらの場合も古いものはグラフに残らない。グラフの外でこのような ID をキーに保存しているものは、作り直す必要がある。

## ほかのクラスのデータ

[MF] `WITH DATA` で継承または拡張するクラスは、Checker が挿入するとおり、もう一方のクラスの項目も持つ（HRLHLHOOXT02、Server Express 2.0 の "OO Programming with Object COBOL" 11.3.2.1）。もう一方のクラスは、プロジェクトのプログラムから探す（[oo-micro-focus.md](../../dialects/compatibility/oo-micro-focus.md#with-data)）。

- そのような項目はそれぞれ、そのクラスの `DataItem`（`data:SAVINGS/...`）で、`unit` はそのクラスの単位である。`file` と `line` は、もう一方のクラスのソースの位置を示す。メソッドがそれをどう使うかは、ほかの項目と同じ辺で表す。
- データが分からないときは、マニフェストのその単位の `warnings` に、`check --json` と同じ `check.objects.inherited-data` が入る。そのデータの名前には辺がない。

## 不明

解析でわからないことはそうと書き、推測しない。

- 呼び先や対象がわからない頂点は `unknown`（理由のリスト）を持つ。`Statement` のものと、`FileDescription` の `assign` がある：
  - `call-target`：データ項目の CALL、または名前がわからないリテラルの CALL：`c""`、ASCII でない 16 進数字（`X"E2E4C2"`）、CHARSET"EBCDIC" のときの `X"535542"`
  - `assign`：データ項目への ASSIGN、または名前のわからないその他の ASSIGN（`FileDescription`、[プログラム間](#プログラム間)）
  - `sql-dynamic`：PREPARE または EXECUTE IMMEDIATE のテキストがホスト変数または式（リテラル文字列は静的な SQL として解析する）
  - `sql-text`：SQL 文、または PREPARE や EXECUTE IMMEDIATE のリテラル文字列に、文法が読めない部分があり（全体のこともある）、その中の表や列が欠けている可能性がある（残りの部分の辺はある）
  - `sql-name`：列がどの表のものか、またはどの表を変更するかがテキストからわからない（ほかの名前の辺はある）
  - `cics-dynamic`：PROGRAM、CHANNEL、CONTAINER、TRANSID の名前がデータ項目
  - `abend`：HANDLE ABEND LABEL。どの文でのプログラム検査もラベルへ行くが、辺があるのは CICS のコマンドだけ
  - `abend-program`：HANDLE ABEND PROGRAM。どの文でもタスクが異常終了すると、そのプログラムに制御が移る。そこへの辺はない。HANDLE ABEND RESET も、LABEL か PROGRAM のある HANDLE ABEND を通らずにプログラムの始まりからそこへ制御が来うるとき、またはプログラムのどこかに PUSH HANDLE か POP HANDLE があるときに、これを持つ。別のプログラムの HANDLE ABEND PROGRAM が指すプログラムでは、次の異常終了でこのプログラムに再び入り、COMMAREA は出たときのままである（SC34-7401-00、p. 372）
  - `handle-label`：HANDLE が、プログラムにない段落や節を指す（その登録集がないときなど）。そこへの辺はない
  - `handle-condition`：HANDLE または IGNORE CONDITION が、マニュアルのどのコマンドにもない条件を指す。その後の RESP も NOHANDLE もない各コマンドから、そのラベルへの辺がある
  - `option`：Micro Focus の FDCLEAR が拒否された（`"2"`、`"3"`、SELECT 文の間に書いたとき）。WRITE は（`"2"` では OPEN も）レコード領域を消去するかもしれない。両方の値が後の読み取りに届く
  - `pointer`：Micro Focus のポインターの参照外しで、その記憶域が分からない（型のないポインターの `DATA(1:4) AT P1`、外側のプログラムの TYPEDEF など）。ポインターは `read` で、その先への辺はない
  - `alter`：知られていない手続きへの ALTER
  - `file`：入出力文、SORT、MERGE、GENERATE、TERMINATE が、宣言のないファイル、レコード、レポート（その COPY 原文がないときなど）、または複数のファイルが持つレコード名を書いている。その `READS`、`WRITES`、`declarative` の辺と、そのファイルの項目の `USES` は欠ける
  - `use-global`：内側のプログラムの入出力文で、外側のプログラムの USE GLOBAL 手続きが処理しうるもの（HRLHLHPDFC0C）。その手続きへの `declarative` の辺も、それを通る `REACHES` もない
  - `use-reporting`：USE BEFORE REPORTING の手続きを実行する GENERATE または TERMINATE（HRLHLHRWRI11）。その手続きへの辺も、それを通る `REACHES` もない
  - `not-found`：呼ばれるプログラムがプロジェクトにないか、別のプログラムに含まれていてその名前をここから参照できない CALL
  - `form`：文の中でその名前に対して何をするかをまだ誰も決めていない位置、文法が語または数を飛ばしたテキスト、または `WRITE FILE`・`REWRITE FILE` のファイル名からレコードが分からないもの（その方言がこの句を持つ場合。GnuCOBOL もその一つ）。文が決めている使用の `USES` はそのままあり、その名前は `any` である。EXEC SQL、CICS、HTML の中では出さない（それぞれに理由がある）。Hitachi の `INVOKE ... USING A NAMED B` に `form` は付かない。NAMED は項目の名前として扱われ（`check` は定義されていないと知らせる）、B は A と同じ渡し方の、もう一つの実引数として扱われる。
  - `parameter`：定義のない名前、外側のプログラムの項目、または呼ばれるプログラムのレベル 01 か 77 でない項目であるパラメーターに項目を渡す CALL、または RETURNING か GIVING で見出しの項目に対応させる CALL で、それが呼ばれるプログラムの連絡節のレコードでないもの（呼ばれるプログラムの作業記憶節かファイル節の項目、またはレベル 01 か 77 でないもの）。作業記憶節かファイル節のレベル 01 か 77 の仮引数は写しで、一方向の `PASSES` があり、`parameter` はない。RETURNING か GIVING の後の項目かデータ項目の実引数を持ち、呼ばれるプログラムの見出しが欠落した COPY 文である CALL にも付く。RETURNING または GIVING の後の項目が何を受け取るか分からない CALL にも付く（「プログラム間の辺」の `PASSES` を参照）。項目に何をするかは分からず、`PASSES` もない
  - `user-function`：ユーザー関数（Micro Focus の `FUNCTION-ID`）を参照する文。その関数への辺はなく、関数が引数をどう変えるかも示さない
  - `address`：わからないアドレスへの SET ADDRESS OF、項目の ADDRESS OF を BY REFERENCE で渡す CALL か INVOKE、またはそれにアドレスを与える EXEC CICS。その後その名前で読み書きされるのがどの項目かは示さない（[データフロー](#データフロー)）。Pro\*COBOL では、SQLDA を使う文と、REF を使う文や REF を持ちうる記述子の名前が項目にある文も同じである。Db2 と OpenESQL では、SQLDA を使う OPEN、FETCH、EXECUTE である
  - `oraca-text`：ORACA=YES のとき、OPEN、CLOSE、ROLLBACK のように、そのテキストを ORACA が受け取るかどうかをどのページも述べていない文（8-20）
  - `alias`：GLOBAL または EXTERNAL の項目を、自分の名前でもそれを使うプログラムに渡す CALL、または同じ記憶域を 2 か所で渡す CALL か INVOKE。一方の名前で書き、もう一方の名前で読むことがあり、それは `REACHES` にない（[データフロー](#データフロー)）
  - `linkage-memory`（Micro Focus）：文が、プログラムのどの名前も示さないバイトを使うことがある。次のものに付く
    - 連絡節の項目を越えることがある部分参照（`L(1:N)` など）を持つ文
    - 項目の記憶域を渡す文と、その記憶域のほかの項目。前にある項目にも後ろにある項目にも付くが、渡した項目と共通のバイトを持つものには付かない。記憶域を渡すのは、`CALL`、`INVOKE`、節の `PERFORM`、利用者関数の参照渡しの引数、`RETURNING` の後の項目、LINK と XCTL の `COMMAREA`、`INVOKE A AS C` の A、項目の `ADDRESS OF`（比較するだけのアドレスと、`SET ADDRESS OF L TO P`、GETMAIN、FREEMAIN のように項目がアドレスを得るか失う場合を除く）である。付くのは、項目を越えることのあるものがプロジェクトにある場合だけである。それは、上の部分参照、プロジェクトにないプログラム、別のプログラムに含まれていてその `CALL` からは指定できないプログラム、名前の分からないプログラムの `CALL`、`INVOKE`、利用者関数である。どの項目に届くかは示さず、届くことがあるとだけ示す
  - `inherited-data`：WITH DATA のあるクラスで、そのデータがわからない（もう一方のクラスのソースがプロジェクトにないときなど）ため、そのデータにあるかもしれない名前。その文には、この名前の `USES` と `REACHES` がない
  - `member`：`TYPE C::` または `C::`（Micro Focus）の後のクラスのメンバー名で、そのような STATIC の項目、定数、メソッド、プロパティが見つからないもの。別のところにあるクラスの項目かもしれず、その文にはこの名前の `USES` がない
  - `return-code`：実行後の RETURN-CODE の値が分からない文。RETURN-CODE を名指さないプログラムにもある。次のものの CALL と、IBM のプログラムの EXEC SQL である。CALL の相手は、Cobaltite が持たない Micro Focus のライブラリルーチン、SQLLIB の関数（「unpredictable」、Pro*COBOL Programmer's Guide 10.2、A-2）、OpenTP1、DL/I、IBM MQ である。文の前の値も文が与える値も後の読み取りに届く（[データフロー](#データフロー)）
  - `mq-arguments`：実引数がページのパラメーターと合わない IBM MQ の CALL
  - `subscript`：Micro Focus で `NOBOUND` と `NOBOUNDOPT` を指定し、添え字がリテラルでないもの。表の外、つまりレコードの別の項目を指すことがある。このようなレコードの項目の値について、`check` と `lint` は何も示さない。ほかの設定では、添え字はそれぞれの範囲内にあるものとする。別の表の中の表でも同じで、`BOUND` はそこでは表全体だけを見る
  作られるはずだった辺は出力しない。ただし `mq-arguments` と `subscript` は例外で、前者の実引数は普通の CALL BY REFERENCE の `USES`（`update`）と `REACHES` を、後者は添え字のある項目自身の辺を保つ。
- どの単位にもない呼び先のプログラムは `found: false` の `Program` である。ただし実行時のルーチン（`Routine`）は除く。
- 解析に失敗したプログラムは `analysed: false` を持ち、理由はマニフェストに載る。構文解析で得た頂点だけを持ち、`FLOWS_TO`、`USES`、`REACHES` の辺はない。
- 見つからなかった copybook は `found: false` を持つ。理由は、マニフェストのその単位の `warnings` にある（[単位](units.md#単位キーマニフェスト)）。
- 拒否されたオプションのある `Program` には `refused_options` があり、それぞれについての `check` のテキストが入る。グラフには、それらが変えるはずのもの（項目の長さなど）が反映されない。ソースの中で前のプログラムより前に書かれたオプションも含む。
- 内側のプログラムと共有されるかどうか、または何が書くかが分からない特殊レジスタと、CD FOR INITIAL のキューの `DataItem` は、`unknown: ["register"]` を持つ（[データフロー](#データフロー)）。
- レコード内の位置が分からない `DataItem` は `unknown: ["layout"]` を持ち、`offset` と `length` を持たない。
- `STATIC` のある `DataItem`（Micro Focus）は、オブジェクトごと、または呼び出しごとに別のコピーがある場所では `unknown: ["static"]` を持つ：この語で 1 つを共有するかどうかを述べるページはないので（[UDT065](../../unspecified-behaviour.md#登録済みの点)）、次の呼び出しやオブジェクトへの `REACHES` が欠けていることがある。
- レベル 01 または 77 の `DataItem` は、EXTERNAL であるか、EXTERNAL のファイルのレコードであるか、ほかのクラスが使えるクラスやオブジェクトのデータであるとき、`unknown: ["external"]` を持つ：別のソースファイルのプログラムがそれを読み書きでき、`REACHES` にはそれがない（[データフロー](#データフロー)）。
- `Program` は、1 回の呼び出しが残したものが次の呼び出しの読み取りに届くはずで、次の呼び出しがあるかどうかがソースから分からないとき、`unknown: ["next-call"]` を持つ（[データフロー](#データフロー)）。
- プロパティ（PROPERTY-ID）の `Program` は GETTER と SETTER の後の文を持つ：それぞれに入口があり、プロパティにアクセスするたびにそこから実行される。

## 古い版が書いたグラフ

**古い形式の下層は拒否するので、`analyze -o` で新しく書き、取り込み直すこと。** 次の表のものがソースにあれば、同じソースから違うグラフができる（`apps/cobaltite-cli/tests/graph/cases` と `apps/cobaltite-cli/tests/graph_warnings.rs` の事例でテストする）。

### 形式 30：どのプログラムがどの copybook を取り込むか

**グラフには、プログラムの中の `COPY` だけでなく、copybook を取り込むすべての文がある。** `analyze -o` で下層を新しく書くこと。その後の上の層はこれまでどおりに働く。辺はプログラムの単位と一緒に消えるので、`delete.jsonl` は `COPIES` を挙げない。

| ソースにあるもの | 以前のグラフ | 形式 30 のグラフ |
| --- | --- | --- |
| `EXEC SQL INCLUDE`、`-INC`（LIBRARIAN）、`++INCLUDE`（PANVALET）。`SQLCA`、`ORACA`、`SQLDA` も同じ | 何も示さない | `Copybook` の頂点と、`form` のある `COPIES` の辺 |
| プログラムの中の `COPY` | `form` のない `COPIES` | `form` が `COPY` の `COPIES` |
| これらの文が最初のプログラムの前、プログラムの間、最後のプログラムの後ろにある。copybook が見つかるかどうかによらない | 何も示さないか、パーサーが文を入れたプログラムからの辺 | `outside: true` のある `COPIES` |
| copybook が見つからない文が、EXEC SQL や EXEC CICS の中、または `88 X COPY M.` のように理解できないテキストの中にある | マニフェストの警告だけ | `found: false` の `Copybook` への `COPIES` |
| ソースを読めなくなった場所より後ろの文、またはプログラムのないソースの文 | 何も示さない | その単位の [`unplaced_copies`](units.md#辺のない取り込み文) の 1 項目 |
| 別の copybook を取り込む copybook を、プログラムが 2 回取り込む | 1 つの id を持つ 2 本の辺。ArcadeDB の一意索引が拒否する | それぞれの id |
| プログラムの同じ copybook への 2 つ目の文が示されるようになった | id の中は `COPIES` | `COPIES[file:line:column]` |

- `COPY` 文だけが要るときは `form = 'COPY'` の辺を取る。Pro\*COBOL は INCLUDE のテキストを読み、COPY のテキストは読まない（Programmer's Guide 26、2.2.8、GUID-0499C071）。そのためホスト変数は前者では有効で、後者では有効でない。
- `outside: true` の文は、辺の始点のプログラムのテキストではない。どのプログラムにも属さない文の copybook が見つからないと、見出しのない `Program`（名前は `PROGRAM`）ができることがある。ソースに別のプログラムがあれば、それにこの種の辺はない。次のプログラムがその中に入り、id が `program:PROGRAM/PB` になることもある。copybook が見つかれば消える。
- `file`、`line`、`copy` は id からではなくプロパティから読むこと。2 回取り込まれた copybook の中の文のように、同じ copybook への 2 つの文の `file:line:column` が同じときは、それらを取り込んだ文が id の中でその前に付く：`COPIES[src/P.cbl:5:12>copy/NEST.cpy:1:12]`。
- どのプログラムもその copybook を取り込まないと結論する前に、`unplaced_copies` も見ること。辺と合わせると、ソースのこの種の文がすべてそろう。
- LIBRARIAN と PANVALET のレベル 1 はその文を無視する（HRCDRHCDIR8W、HRCDRHCDIR93）ので、グラフにはない。ACUCOBOL-GT の `COPY RESOURCE` と BASIS 文はテキストを取り込まないので、これらもない。
- `expand = false` では copybook を探さないので、どの文も `found: false` になる。レベル 1 が無視する文も同じである。注記項の中の `COPY` は、多くの方言でただのテキストで、辺はない（[どの方言か](../../using/copybooks.md#注記項の中の-copy)）。

### 形式 30：Micro Focus 8.0 から 10.0 の記憶域の規則と `CBL_READ_FILE` のフラグ 128

**同じソースから別の形式 30 のグラフになる変更がもう二つあります。** `analyze -o` で新しい下層を一度書けば、上のコピーブックの辺と合わせてすべてを覆います。変わったメソッドや辺の ID をキーにグラフの外で保存しているものは、作り直してください。

- **`MF:VC-8.0`、`MF:VC-9.0`、`MF:VC-10.0` には記憶域の規則があります**（レベル 22 と 23 も）：各 `DataItem` は `unknown: ["storage-rules"]` ではなく `offset` と `length` を持ち、集団項目のパラメーターを持つメソッドの ID には集団の大きさが入り、`show(G?)` ではなく `show(G5)` になります（[記憶域規則が分からないとき](#記憶域規則が分からないとき)）。
- **リテラル `X"80"` をフラグにした `CALL "CBL_READ_FILE"` には `USES` の辺がありません**：`CALL` からバッファーへも、それを渡し続けるパラメーターへもありません（[バイトストリームファイル](../../using/library-routines.md#バイトストリームファイル)）。ほかのフラグでは、またフラグが項目やレベル 78 の定数にあるときは、辺は残ります。

### 形式 29 以前

`unknown` の `form` の行と答えの変わった行は形式 29 で新しくなった。

形式 29 は `unknown` の語に `form` を加えた。インデクサーは `analyze -o` で下層を新しく書いて読み込み直し、`form` のある文の名前は、何をするか分からないもの（`any`）として扱う。

| ソースにあるもの | 以前のグラフ | 形式 29 のグラフ |
| --- | --- | --- |
| 答えのない名前の位置（`START ... INDICATORS`、INVOKE とスレッドの START の ON EXCEPTION、Hitachi の REPLY A、PIC ... DEPENDING ON と LOCALE SIZE、ACCEPT ... FROM WINDOW、Hitachi の SET FIELD と SET ... WITH、SERVICE RELOAD、DISPLAY MESSAGE BOX、表に USING する SORT、置き換えられていないコピー原文のパラメーターの後ろの名前、ACCEPT の FROM 形式の後の ON EXCEPTION、DISPLAY の CURSOR・PROMPT・BEFORE TIME・TIME-OUT・FIRST FIELD、START の STARTING・ROLLING・TERMINAL）と、文法が飛ばしたテキスト | `any`、または何も示さない | 文の `unknown` に `form`。名前は `any` |
| `ACCEPT A FROM B`（B は項目） | `write` | `read` |
| `DISPLAY A UPON B`（B は項目） | `any` | `read` |
| `ACCEPT ... ON EXCEPTION M` | `read` | `write` |
| `ACCEPT ... CURSOR M` | `read` | `update` |
| `SET N TO LENGTH OF A` | A の `USES` がない | A は `length` |
| `JSON PARSE ... SUPPRESS X` | `write` | X の `USES` なし。グループの書き込みは残り、前の MOVE は後の読み取りに届く |
| `ENTER "f" OF B`、`CALL N "S"`、`ENTRY N "E1"`、`CALL "S" OF B`、`EXHIBIT A UPON B`、`REPLY A UPON B`、`GENERATE N` | `write` または `any` | その名前の `USES` なし |
| DYNAMIC LENGTH の項目に対する `SET LENGTH OF ...` と `SET SIZE OF ... TO` | `read` または `length`、および `write` | `update` |
| `CALL ... BY VALUE LENGTH OF (A)` | `read` | `length` |
| 方言がこの句を持つ場合の `WRITE FILE F FROM A` と `REWRITE FILE F FROM A`（GnuCOBOL もその一つ） | `r:A`、何も示さない | `unknown` に `form`：ファイルのレコードが見つからない。`r:A` |
| `PERFORM Q-S (N + 1)`、および PERFORM と ENTER の実引数 `FUNCTION UPPER-CASE(A)` の A | `any` | `read` |
| `RECEIVE ... BEFORE TIME N`（ACUCOBOL-GT） | `any` | `read` |
| `WAIT ... STATUS N`（ACUCOBOL-GT） | `any` | `write` |

プログラムが返すものについての 3 行、項目の中の名前の行、項目による CALL の行は形式 28、`parameter` の行は形式 27、`CASE` の行は形式 26、ほかの行は形式 25 で新しくなった。

| ソースにあるもの | 以前のグラフ | 形式 28 のグラフ |
| --- | --- | --- |
| 連絡節の項目を越えることがある `L(1:N)`（Micro Focus） | 何も示さない | その文の `unknown` に `linkage-memory` |
| `CALL`、メソッド、参照渡しの節、利用者関数に渡した項目、または `ADDRESS OF` を取った項目の記憶域にほかの項目があり、項目を越えることのあるものがプロジェクトにある場合（Micro Focus） | 何も示さない | その文とほかの項目の `unknown` に `linkage-memory` |
| ユーザー関数、すなわち `FUNCTION-ID` の参照（Micro Focus） | 何も示さない | 文の `unknown` に `user-function`、参照渡しの引数は `update` |
| `INVOKE A AS C "m"`、A はオブジェクト参照でない（Micro Focus） | `read` | `update`。A が引数か RETURNING の項目でもあれば `unknown` に `alias` |
| `CASE` または二つの方言のファイルがあり、`CALL` の名前がプログラムや `ENTRY` と大文字と小文字で違う（Micro Focus） | そこへの `CALLS` と `PASSES` | なし。文に `not-found`。`"sub"` と `"SUB"` では実行時に呼び出す方だけ |
| 見出しの RETURNING か GIVING の後の項目が、呼ばれるプログラムの連絡節のレコードでない | `PASSES` がなく、何も示さない | CALL の `unknown` に `parameter` |
| 扱いの異なる方言の 2 つのプログラムの間の `CALL ... RETURNING` または `GIVING`、および Micro Focus で両側が合わないとき | 項目の `PASSES` がなく、何も示さない | CALL の `unknown` に `parameter`（「プログラム間の辺」を参照） |
| 呼ばれるプログラムのレベル 01 か 77 の項目でないパラメーター、または見出しの RETURNING か GIVING の後のそのような名前 | `PASSES` がなく、何も示さない | CALL の `unknown` に `parameter` |
| `CASE` があり、`CALL` の項目の名前が大文字と小文字で違うか、二つの書き方がある（Micro Focus） | `CALLS` と `PASSES` は、どの書き方でも同じ名前のプログラムに向かう | 項目と同じ大文字と小文字のプログラムに向かい、なければ `not-found`。項目に `"sub"` と `"SUB"` があればそれぞれに向かう |

| ソースにあるもの | 方言 | 以前のグラフ | 形式 28 のグラフ |
| --- | --- | --- | --- |
| 両側に RETURNING か GIVING がある | IBM、Fujitsu、Hitachi；IBM の規則で代用した ISO:2002、ISO:2014、ISO:2023 | 項目の `PASSES` がなく、何も示さない | プログラムから CALL へ |
| 同じ | RM/COBOL | 同じ | 双方向 |
| 同じ | GnuCOBOL、1985 年の規格 | 同じ | `PASSES` がなく、`parameter` |
| 同じ | Micro Focus の規則で代用した ILE COBOL、および ISO:2002、ISO:2014、ISO:2023 | 双方向 | プログラムから CALL へだけ |
| 同じ | Micro Focus の規則で代用した ACUCOBOL-GT、NonStop COBOL | 双方向 | なく、`parameter` |
| CALL に句があり、見出しにない | IBM、Fujitsu、Hitachi、GnuCOBOL、1985 年の規格、Micro Focus の規則で代用した ILE、ACUCOBOL-GT、NonStop COBOL、および IBM の規則で代用した ISO:2002、ISO:2014、ISO:2023 | 項目の `PASSES` がなく、何も示さない | 同じで、`parameter` がある |
| 同じ | Micro Focus、RM/COBOL | 同じ | 同じ |
| RETURNING のある ENTRY を CALL の RETURNING で呼ぶ | Micro Focus | 同じ | 同じで、`parameter` がある |
| 見出しの RETURNING の後に作業記憶節の項目、RETURNING のある CALL | すべての方言 | その項目の `PASSES` がなく、何も示さない | 同じで、`parameter` がある |
| 見出しが欠落した COPY 文で、項目のある CALL | すべての方言 | `PASSES` がなく、何も示さない | 同じで、`parameter` がある |
| `GIVING Q` だけの見出し、`CALL "SUB" USING A` | RM/COBOL、IBM、GnuCOBOL、Fujitsu、Hitachi、1985 年の規格、および IBM の規則で代用した ISO:2002、ISO:2014、ISO:2023 | Q と A の間に `PASSES`；`check`：「SUB uses 4 bytes of Q, but A has only 1 byte」、状態 1 | なく、CAL002、注記、状態 0 |
| `GIVING Q` だけの見出し、`CALL "SUB" GIVING R` または `CALL "SUB"` | 同じ | `check`：「SUB uses its parameter Q, which is not given」、状態 1 | `check` は何も示さず、状態 0。`CALL "SUB" GIVING R` の PASSES は上の行のとおりで、GnuCOBOL と 1985 年の規格には `parameter` がある。`CALL "SUB"` はグラフで何も示さない |
| RETURNING だけの見出しで、作業記憶節の項目が呼び出しを越えて残る | RM/COBOL、IBM、GnuCOBOL、Fujitsu、Hitachi、1985 年の規格、および IBM の規則で代用した ISO:2002、ISO:2014、ISO:2023 | `next-call` | ある呼び出しから次の呼び出しへの辺 |
| GIVING だけの見出しで、同じ | すべての方言 | その辺がある | その辺がある |
| RETURNING、または USING と GIVING のある見出し；GOBACK、EXIT PROGRAM | RM/COBOL、GnuCOBOL、1985 年の規格、および Micro Focus か IBM の規則で代用した同上 | RETURN-CODE を読まない | 読み、その `REACHES` がある |
| RETURNING か GIVING のある見出し；同じ | Micro Focus の規則で代用した ACUCOBOL-GT、NonStop COBOL | 読まない | 読む |
| `GIVING Q` だけの見出し；同じ | IBM、Fujitsu、Hitachi、IBM の規則で代用した ILE と ISO:2002、ISO:2014、ISO:2023 | 読み、その `REACHES` がある | ない |
| `GIVING Q` だけの見出し；同じ | RM/COBOL、GnuCOBOL | 読む | 読む |
| `GIVING Q` だけの見出し；同じ | 1985 年の規格、および Micro Focus の規則で代用した RM/COBOL、GnuCOBOL、ACUCOBOL-GT、NonStop COBOL | 読まない | 読む |
| RETURN-CODE を書かず、CALL がそれを設定しうるプログラムで、GOBACK またはプログラム末で終わる | RETURNING Q の見出しの RM/COBOL、GnuCOBOL、1985 年の規格、および IBM の規則で代用した ACUCOBOL-GT、NonStop COBOL | `hands_on_return_code` が偽 | 真 |
| 同じ | GIVING Q の見出しの IBM、Fujitsu、Hitachi、ISO:2002、ISO:2014、ISO:2023、および IBM の規則で代用した ILE | 真 | 偽 |
| 同じ | GIVING Q の見出しの RM/COBOL、GnuCOBOL、1985 年の規格；GIVING Q の見出しで IBM の規則で代用した ACUCOBOL-GT、NonStop COBOL | 真 | 真 |

NonStop COBOL と 1985 年の規格には GOBACK がない：それらでは GOBACK についての行は EXIT PROGRAM に当てはまる。GnuCOBOL は見出しの RETURNING を取るが GIVING を取らない（cobc 3.2：「syntax error, unexpected GIVING」）：Cobaltite は読むので、GnuCOBOL で GIVING のある見出しの行は、cobc が拒否するソースのものである。

旧いグラフは代用した規則の値を読んでいた。`dialect = "ibm"` と `rules = ["MF"]` では源は Micro Focus（`syntax` を設けなければ規則が構文も与える）。`syntax = "IBM"` と `rules = ["MF"]` では源は IBM で Micro Focus の規則が代用され、旧いグラフは Micro Focus の行を取り、形式 28 のグラフはプログラムから CALL への 1 つの `PASSES`、句のある CALL と句のない見出しで `parameter`、`CALL "SUB" GIVING R` で Q から R、`GIVING Q` だけの CAL002 状態 0、`next-call` なし、GOBACK で RETURN-CODE を読まないことを示す。IBM の規則が ACUCOBOL-GT か NonStop COBOL に代用されると旧いグラフは IBM の行を取り、形式 28 のグラフは `PASSES` なしで `parameter`、CAL002 状態 0、`CALL "SUB" GIVING R` では `check` は何も示さず状態 0、グラフは `parameter` を示し、`next-call` なし、すべての見出しの GOBACK で RETURN-CODE を読む。ISO:2002、ISO:2014、ISO:2023 は IBM の規則で読む（1 つの `PASSES`、CAL002 状態 0、`GIVING Q` だけの GOBACK では読まない、next-call なし）。旧いグラフで `GIVING Q` だけの GOBACK は GnuCOBOL は読み、1985 年の規格は読まなかった。今はどちらも読む。Micro Focus のソースに別の方言の規則を代用し `syntax = "MF"` のときは旧いグラフが規則の行を取り、形式 28 のグラフは Storage だが `returning` がないので、結果の項目は `parameter`、`GIVING Q` だけは CAL002 状態 0、`CALL "SUB" GIVING R` は `parameter` で `check` 状態 0、RETURNING の見出しは next-call なし、`GIVING Q` だけの GOBACK は RETURN-CODE を読まない。

結果を直しただけでは形式の番号は上がらない（[単位](units.md#単位キーマニフェスト)）。そのため、形式 30 のグラフどうしでも、書いた Cobaltite の版によって違うことがある。各単位のキーはその版を含むので、上の層には変わった単位が入る。

| ソースにあるもの | 古い版の Cobaltite | 現在 |
| --- | --- | --- |
| Db2 か OpenESQL の EXEC SQL の SQLDA | `any`、コロンがなければ `USES` なし | DESCRIBE と PREPARE は `update`、OPEN、FETCH、EXECUTE は `read` と `unknown` の `address`。コロンがなくても同じ |
| OpenESQL の `EXECUTE ... USING :A` | `read` | テキストが値を与えうるときは `update`：`OUT`、`OUTPUT`、`INOUT`、`? =` のある呼び出し、またはリテラルでないテキスト（[上文](#データフロー)） |
| INTO の先がロケーターか SQL-ROWID の `SELECT`、`FETCH`、`RETURNING`（Pro\*COBOL） | `write` | `update` |
| UPDATE、SECURE、NO-ECHO のない `ACCEPT X AT 0101` と、画面から項目に入力するほかの ACCEPT（Micro Focus） | `write` | `write` と、`implicit` の付いた `read` とその `REACHES`。前の呼び出しが値を残しうるときは、プログラムに `next-call` |
| `FUNCTION SUM(T(ALL))`（T に DEPENDING ON がある）と、JSON GENERATE と JSON PARSE で最後の添字を省いた T（Micro Focus） | 数を持つ項目の `USES` がない | `implicit` 付きの `read` と、その `REACHES` |
| DEPENDING ON の表の後にある項目（ODOSLIDE のある Micro Focus、IBM、Hitachi COBOL2002、動くかどうかが Cobaltite の規則にまだない Fujitsu、RM/COBOL、1985 年の規格、GnuCOBOL） | 数を持つ項目の `USES` がない | `implicit` 付きの `read` と、その `REACHES` |
| 同じ項目で、書き込みと読み取りの間に回数が変わるとき | 別の名前でそのバイトに書いた文からの `REACHES` がなく、項目への後の書き込みが、別の位置にあった前の書き込みを終わらせた | そのときそのバイトにあるものからの `REACHES` |
| 要素の中にこのような表を持つ表の要素（`C(2 1)` など）と、レコードの別の記述があるとき。回数が変わらない場合も含む | 最大の回数でのバイト：実際の位置にある項目への `REACHES` がなく、その書き込みが、別の位置への前の書き込みを終わらせた | ありうる位置にある各項目への `REACHES`。位置によって前の書き込みを終わらせることはない |
| このような項目が GLOBAL か EXTERNAL で 2 回書かれ、回数がファイルのどこかで変わるか、回数が EXTERNAL のとき | 後の書き込みだけが読み取りに届く | 両方が届く |
| `WITH DEBUGGING MODE` のプログラムで 7 桁目が `D` の[デバッグ行](../../using/other-results.md#デバッグ行)（Hitachi を除く） | 注記：グラフには何もない | ほかの行と同じ。同じ段落でその後にある文の番号 `#n` が大きくなるので、id も変わる |
| CRT STATUS があるときの `ACCEPT F1 AT P1`、P1 はポインター（Micro Focus） | CRT STATUS が書かれる | 書かれない |
| ほかのプログラムの出口プログラムになりうるプログラムの HANDLE ABEND RESET | 何も示さない | `unknown` に `abend-program` |
| `CALL "INN"` で、INN が別のプログラムに含まれ、呼び出し側がその名前を参照できない | 入れ子の INN への `CALLS` と `PASSES`。独立した INN か `ENTRY "INN"` もあれば `ambiguous`。同じ名前のライブラリのルーチンは隠れる | 入れ子のものへは行かない。独立した INN へ、なければ `ENTRY "INN"` を持つプログラムへ、それもなければその名前の `Routine`（`CBL_TOUPPER` など）へ。どれもなければ `unknown` に `not-found` と、`found: false` の `Program` INN |
| INN を含むプログラムの `CALL "INN"` で、独立した INN か `ENTRY "INN"` がほかにある | それぞれへの `CALLS` と `PASSES`、`ambiguous` | 含まれているものだけへ |
| `CALL "INN"` で、独立したプログラム INN と、別のプログラムの `ENTRY "INN"` がある（Micro Focus） | 両方への `CALLS` と `PASSES`、`ambiguous` | プログラム INN だけへ |
| `CALL "OLD"` で、`OLD.cbl` と `NEW.cbl` に `PROGRAM-ID` が OLD のプログラムがある（Micro Focus） | 両方への `CALLS` と `PASSES`、`ambiguous` | `OLD.cbl` のプログラムだけへ |
| `PROGRAM-ID` の定数の末尾に空白があるプログラム（例：`"INN "`）と `CALL "INN"` | `entries` に空白が付き、その CALL にはそのプログラムへの `CALLS` がなく、`not-found` になる | `entries` は `INN` で、実行時に呼び出すとおり `CALLS` がそこへ行く（[内側のプログラムの呼び出し](../../using/contained-calls.md)） |
| `CALL` の項目が `MOVE "B" TO I (4:1)`、つまり一つの位置の部分を受け取る | `CALLS` はプログラム B に向かう | `CALLS` は、その部分が入ったときの名前のプログラム、たとえば SUBA と SUBB に向かう |
| `CALL` の項目が二つの位置の部分を受け取る。または集団の接頭部と接尾部が両方とも変わる（`VALUE SPACES` でも） | `CALLS` は、組み合わせられる名前のすべてのプログラムに向かう | `CALLS` はなく、文の `unknown` に `call-target` がある |
| `CALL` の項目が `VALUE` のある項目を再定義する | その `VALUE` のプログラムへの `CALLS` はない | それにも `CALLS` がある |
| `CALL` が、値を再定義する表にある小文字の名前を使う。`NOCASE`（Micro Focus）、IBM、GnuCOBOL | `unknown` に `not-found` がある | `CALLS` は、どの書き方でもその名前のプログラムに向かう |
| `EXEC SQL INCLUDE`、`-INC`、`++INCLUDE` が取り込んだテキスト | `copy` がないか、前にある同じファイルの `COPY` のものか、外側の文が欠けている | `copy` に、取り込んだ文がすべて入る |
| `CALL` が呼ぶプログラムまたは `ENTRY` の大文字と小文字が違う（Micro Focus）。規則に `platform = "unix"` があり、レベル 16 以降または `MF` だけで、`CASE` も `NOCASE` も書いていない | そこへの `CALLS` と `PASSES` | なし。`not-found` になる。`CASE` が[そこでの既定](../../using/program-names.md#the-default-on-unix)だから |


形式 24 は Oracle の文の中のパスワードを `***` とする（[パスワード](#パスワード)）。ほかに下の 2 つ目の表の違いがある。

| ソースにあるもの | 形式 22 のグラフ | 形式 23 のグラフ |
| --- | --- | --- |
| Pro*COBOL の `EXECUTE ... USING :A` | `read` | `update`。準備したテキストが読むだけなら `read` |
| クラスやオブジェクトのデータ | メソッドの間に `REACHES` がない | `REACHES` がある。ほかのクラスが使えるものは `unknown` に `external` |
| WITH DATA があり、クラス名に数字がある | 受け継いだデータがない、または別のクラスのデータ | 書かれた名前のクラスのデータ。わからないときは `unknown` に `inherited-data` |
| GETTER または SETTER の後の文 | 欠けている | グラフにあり、それぞれに入口がある |
| `SELF::N`（オブジェクトの項目） | `USES` なし | N の `USES` と `REACHES` |
| `T(1)::E(2)`、`SET OB::P TO 5` | T にも E と同じ `USES`、OB は書き込み | E だけ、OB は読み取り |
| JSON_TABLE の、名前に数字がある列 | 別の表の列への `READS` | ない |
| 同じ記憶域を 2 か所で渡すこと（`USING A A` など） | 何も示さない | `unknown` に `alias` |
| メソッドの後の括弧の中の引数、`OB::M(A)` など（Micro Focus） | `read` | `update`。BY VALUE、BY CONTENT、式は除く |
| `C::N`、`N OF C`、`TYPE C::N`：クラス C の中や同じファイルのほかの場所でその `STATIC` の項目を指すもの（Micro Focus） | `USES` なし | N の `USES` と `REACHES`。N が見つからない、非公開である、または C が別のファイルにあるときは `unknown` に `member` |
| `VALUETYPE-ID`（Micro Focus） | `program:PROGRAM` | id にその名前が入る |
| `OPERATOR-ID`（Micro Focus） | その文はクラスのもの | クラスに含まれる独立した `Program` で、自分の文とデータを持つ |
| 項目にアドレスを与える EXEC CICS（`GETMAIN SET(ADDRESS OF LK)` など） | 何も示さない | `unknown` に `address` |
| ラベルのある HANDLE CONDITION、AID、ABEND | ラベルへの辺が HANDLE から出る | HANDLE が有効かもしれない間に、そのように失敗しうる各コマンドから出る。行き先が分からないときは `unknown` に `abend`、`abend-program`、`handle-label`、`handle-condition` |
| 処理手続きのある XML PARSE | 次のイベントのために戻る辺がない | 手続きの終わりから XML PARSE への `loop` と、それを通る `REACHES` がある |
| `P1::X`、`X AT P1`、`DATA AT P1`：ポインターの参照外し（Micro Focus） | ポインターの `read` がない。`MOVE 'X' TO DATA(1:4) AT P1` が P1 を書き込む | ポインターは `read`。その先の記憶域が分からないときは `unknown` に `pointer` |
| FDCLEAR または DIALECT"ENTCOBOL" があるときの WRITE（Micro Focus） | レコードを読むだけ | ファイルの 01 レコードもすべて書く。FDCLEAR が拒否されたときは `unknown` に `option` |
| `check` が拒否するオプション | 何も示さない | `Program` の `refused_options` |
| 最後まで構文解析できないファイル | その位置より前のプログラムだけで、何も示さない | 同じプログラム。マニフェストの単位にエラーと `incomplete`（[不完全な単位](units.md#不完全な単位)）。単独で読めない copybook には、エラーの代わりに情報があり、`incomplete` もある |
| エラーの位置があるプログラム | 完全なものと区別がない | `cut: true` が付き、単位の `cut` にもある。上層は下層の完全なものを残す |
| パーサーが警告するもの（対応していない行など） | `check` だけが示す | 単位の `warnings` にもある |
| Cobaltite にないコンパイラのライブラリのルーチンの `CALL`。`PC_PRINT_FILE` や `X"91"` など | `found: false` の `Program` と、文の `unknown` の `not-found`。番号では何もない | ページを持つ `Routine` と `CALLS` |
| Cobaltite が実行するルーチンの `CALL`。`CBL_TOUPPER` や `X"F4"` など | 上と同じで、`BY REFERENCE` の引数の `USES` はどれも `update` | `executed: true` の `Routine`。`USES` はルーチンのページのとおり `read`、`write`、`update` で、`REACHES` もそれに従う。別のファイルにある同じ名前のプログラムは `USES` では見ない |
| 16 進リテラルの `CALL` | プログラムがない | それが指すプログラムまたはルーチン |
| オブジェクトや呼び出しごとにコピーがある項目の `STATIC`（Micro Focus） | 何も示さない | `unknown` に `static` |
| `SELF` またはクラスオブジェクトのデータを使うクラスの `PROCEDURE DIVISION`、または `CLASS-OBJECT` 段落がなく `LOCAL-STORAGE SECTION` のあるクラスのもの（Micro Focus） | 文はクラス `ACCOUNT` のもの | `ACCOUNT/CLASS-OBJECT/INITIALIZATION` のもので、クラスオブジェクトのデータの `USES` がある |

| ソースにあるもの | 形式 23 のグラフ | 形式 24 のグラフ |
| --- | --- | --- |
| `T(1)` と `T(2)`、項目の一部、REDEFINES と RENAMES。集団項目の後に書く項目。FILLER のある集団項目の INITIALIZE、REPLACING のある INITIALIZE | 共通のバイトがない項目の間にも `REACHES` があり、集団項目の書き込みがその項目にも届く。INITIALIZE の前の書き込みは届かない | バイトによる `REACHES`（[データフロー](#データフロー)）。REPLACING のある INITIALIZE は、設定する項目の `USES` を持つ |
| DEPENDING ON のある表を含む集団項目 | 数を持つ項目の `USES` がない | `implicit` 付きの `read` と、その `REACHES` |
| INDEXED BY の指標名。`SET IX UP BY 1`、`T(IX)`、`PERFORM VARYING IX`、SEARCH など | 何も示さない | `usage: index-name` の `DataItem` と、その `USES` と `REACHES` |
| プログラムの中の RETURN-CODE | 何も示さない | `special_register` を持つ `DataItem`、各 CALL、GOBACK、EXIT PROGRAM、STOP RUN の `USES`、`REACHES`。CALL や EXEC SQL が何を残すか分からないときは `unknown` に `return-code`。CALL の `sets_return_code` と `Program` の `hands_on_return_code` |
| ほかの特殊レジスタ、CD の項目、節の引数、Pro\*COBOL のコンテキストと ORACA | 何も示さない、または `any` | それらの `USES` と `REACHES` |
| GENERATE と TERMINATE | `USES` がない | 報告書の項目の `implicit` 付きの `read` と `REACHES`。USE の手続きを実行するときは `unknown` に `use-reporting` |
| EXEC CICS のオプション。LOAD の ENTRY や WEB READ の VALUELENGTH など | `any` | そのページのとおり `read`、`write`、`update` と、`REACHES` |
| 画面の DISPLAY と ACCEPT | FROM、TO、USING の項目の `USES` がない | `implicit` 付きの `read` と `write`、`REACHES` |
| CRT STATUS があるときの形式 1 の `ACCEPT X`（Micro Focus） | CRT STATUS が書かれる | 書かれない |
| `FUNCTION LENGTH(X)` | X の `read` | `length` |
| 本体で N に書く PERFORM N TIMES | その書き込みから PERFORM への `REACHES` | ない |
| どの経路も届かない段落の中の書き込み | 実行されうる文への `REACHES` | ない |
| 外側に USE GLOBAL の手続きがある、内側のプログラムの入出力文 | 何も示さない | `unknown` に `use-global` |

形式 22 を読むプログラムは、`unknown` の次の値を知らない：文の `abend`、`abend-program`、`handle-condition`、`handle-label`、`inherited-data`、`member`、`option`、`pointer`、`subscript` と、`DataItem` の `static`。見なければ、分からない辺が、ない辺と同じに見える。形式 23 を読むプログラムは、文の `return-code`、`use-global`、`use-reporting`、`oraca-text`、`DataItem` の `register` を知らない。

- [単位、キー、マニフェスト](units.md#単位キーマニフェスト)
- [上層](units.md#上層)
- [制御レベル](units.md#制御レベル)
- [要約レベル](units.md#要約レベル)
- [1 本のプログラムへのドリルダウン](units.md#1-本のプログラムへのドリルダウン)
- [ArcadeDB への取り込み](arcadedb.md#arcadedb-への取り込み)
- [索引ツール：完全な例](arcadedb.md#索引ツール完全な例)
- [圧縮と速度](speed.md#圧縮と速度)
- [テスト](speed.md#テスト)
- [既存の解析との関係](speed.md#既存の解析との関係)
