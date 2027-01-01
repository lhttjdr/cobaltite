# グラフのエクスポート：単位、上層とそのレベル

[English](../../../ai/graph-export/units.md) · [简体中文](../../../zh/ai/graph-export/units.md) · 日本語

この文書は英語版 [`docs/ai/graph-export/units.md`](../../../ai/graph-export/units.md) の翻訳です。正式なのは英語版です。

[グラフ出力：制御フローとデータフローの JSON lines（形式 30）](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

## 単位、キー、マニフェスト

単位は 1 つのソースファイルで、その中のすべてのプログラム（入れ子のものと END PROGRAM の後のものを含む）からなる。単位の ID は、そのファイルのプロジェクトからの相対パスである。links 単位の ID は `links`、共有の頂点は単位 `shared` に入る。

単位のキーは、次のすべての SHA-256 である：

- ソースのバイト列
- そのために読んだ各 copybook のバイト列と、探したが見つからなかった copybook のパス
- copybook を探した各フォルダのファイル一覧。プログラムのファイル（ソースの拡張子で、copybook の拡張子ではないもの）は含めない。ただし、そのフォルダが copybook のパスであるか、指令が COPYEXT を設定していれば含める。そのため、プログラムを追加・削除しても他の単位のキーは変わらない
- そのファイルに適用される設定（`cobaltite.toml` とその overrides：方言、形式、エンコーディング、SQL、CICS、指令）
- `cobaltite.toml` 以外に設定を読むファイルのバイト列と、探したがなかったパス：ルールファイルとその extends するもの、現在のフォルダ・`$COBDIR`・`$COBDIR/etc` の `cobol.dir`、後の 2 つの `cobopt`、COBOPT が指すファイル、プロジェクトのフォルダとその上のフォルダの `directives.mf` と、MFCROW_CONFIG が挙げる `directives.CONFIG.mf`、USE または DIRECTIVES が指す指令ファイル
- 環境変数 COBDIR、COBOPT、MFCROW_DISABLE、MFCROW_CONFIG、および USE、DIRECTIVES、`directives.mf` が使う変数
- [MF] レベル 78 の定数が DATE-COMPILED を使うとき（HRLHLHPDF40R）、その日付：`read.variables` に `SOURCE_DATE_EPOCH`（その値は他の変数と同じく数える）と、解析が使った日付 `DATE-COMPILED=<YYYYMMDD>`（変数ではない）が入る。日付が今日でない単位にはキーがなく、解析し直す
- [MF] クラスに WITH DATA があるとき（HRLHLHOOXT02）、そのクラス（およびそれ自身が WITH DATA でデータを受け取るクラス）を探すために解析したプログラムとその copybook のバイト列、およびプロジェクトのどのプログラムがクラスを持つか、その設定とクラスの名前：`read.variables` に `CLASS-SOURCES=<ハッシュ>`（変数ではない）が入る。そのため、そのクラスを変更したとき、またはクラスを追加・削除・改名したときは、WITH DATA のある単位を解析し直す
- その単位の前処理の問題（あるとき）：`read.variables` に `PREPROCESSING-PROBLEMS=<ハッシュ>`（変数ではない）が入る。そのため問題が変わるとキーも変わる。マニフェストと `export`、`find` の索引は同じハッシュを保つ
- cobaltite のバージョンと実行ファイルのハッシュ
- 形式のバージョン。行に新しい形や新しい値が加わるときに上がり、結果を訂正しただけでは上がらない：そのときは実行ファイルのハッシュがすべてのキーを変える。したがって単位を保存する読み手は `format` ではなく `key` を比べる
- ほかの単位に同じ id のプログラムがあるため id に `@<unit>` が付くプログラムの名前（[プログラムの名前](README.md#プログラムの名前)）。それがない単位のキーは以前と同じ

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
- 入口とその USING と RETURNING
- 発行する CALL とその実引数
- ファイルとその外部名
- 表
- CICS の COMMAREA、コンテナ、トランザクション

要約のハッシュはマニフェストに載る。単位を計算し直しても要約のハッシュが同じなら、ほかの単位の links は変わらない。

`<out>/manifest.json`：

```json
{
  "format": 30,
  "cobaltite": "0.1.0+<hash of the executable>",
  "layer": "base",
  "base": null,
  "units": {
    "src/payroll.cbl": {
      "key": "<sha256>",
      "programs": ["program:PAYROLL"],
      "inputs": [{"path": "src/payroll.cbl", "sha256": "..."}, {"path": "copy/emprec.cpy", "sha256": "..."}],
      "interface": "<sha256>",
      "file": "units/src/payroll.cbl.cgu.gz",
      "errors": [],
      "bad_bytes": [],
      "warnings": [],
      "read": {"folders": ["/project/copy"], "files": ["/project/src/payroll.cbl", "/project/copy/emprec.cpy"], "variables": []},
      "summary": [{"program": "program:PAYROLL", "entries": [{"name": "PAYROLL", "using": [], "cics": false}], "calls": [], "files": [], "tables": [], "containers": [], "transactions": []}],
      "linkage_memory": [],
      "not_found": [],
      "unknown_parameters": []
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

単位の項目では、`read` はキーがソースのほかに依存するもの（読んだフォルダ、ファイル、変数。パスは絶対パス）、`summary` は links を計算するインタフェース要約（そのハッシュが `interface`）、`linkage_memory` は、連絡節の項目を越えることのあるものがプロジェクトにあるために `linkage-memory` が付く頂点のリスト、`unknown_parameters` は、`parameter` を持つ文のリスト、`not_found` は、呼ぶプログラムがプロジェクトにないか、あってもその名前をそこから参照できない文のリストである（[プログラム間](README.md#プログラム間)）。`analyzed` は今回構文解析した単位のリストで、`--base` のときは下層から再利用しなかった単位である。`graph` はグラフのファイル名である。`level` は `full` か `summary`（[要約レベル](#要約レベル)）。`format` がこの cobaltite の形式と違う、または `level` が違う下層のマニフェストは拒否し、`analyze -o` で下層を作り直すよう伝える。

単位の項目の `bad_bytes` は、ソースとそれが取り込むものの中で、エンコーディングの文字でないバイトを挙げる。それぞれ `{"file", "line", "column", "text", "in"}`（`in` は `comment` か `program`）で、位置はその U+FFFD のところである。グラフではそこが U+FFFD になる（[input.md](../../using/input/README.md#ソースのエンコーディング)）。

単位の項目の `warnings` は、読んだものについての警告とエラーのうちグラフに現れないものを、それぞれ `check --json` が出す診断の形（[json.md](../../using/json.md)）で挙げる：`severity`、`kind`、`id`、`text`、`position`。前処理の問題は、`check --json` が省くその文の `line` と `column` を持つ。`analyze` は構文解析した単位の警告を標準エラーにも出す（`--base` では、下層から再利用した単位は manifest に警告を保ち、改めて出さない）。

- 行の終わりについて受け入れた、マニュアルが定めない振る舞いの点 `USR001` または `USR002`：`{"severity": "warning", "kind": "unspecified", "id", "name", "class", "level", "source", "text", "position"}`。
- 行のその後にテキストがある単独の CR：`{"severity": "warning", "kind": "source", "id": "check.source.lone-cr", "text", "position"}`。
- 前処理の問題（見つからない copybook や拒否された copybook など）：`{"severity": "warning", "kind": "preprocessing", "id": "check.preprocessing.problem", "text", "position"}`。`id` は `check --json` が与えるコード、`text` はそのメッセージである。copybook を持ち込まなかった文（`COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE` のうち、copybook が見つからないか拒否されたもので、グラフでは `found: false`）では、`position` の `file`、`line`、`column` はその `COPIES` 辺か [`unplaced_copies`](#辺のない取り込み文) の項目の位置であり、その `copybook:?<NAME>` 頂点の隣にある（[頂点](README.md#頂点)）。前処理なしで読むファイル（`expand = false`）では、COPY、REPLACE、EXEC SQL INCLUDE の文すべてに対してこの警告が 1 つだけあり、最初の文のテキストと `position`、残りの文の数を持つ。REPLACE 以外の文にはそれぞれ自分の `COPIES` 辺がある。
- パーサーのメッセージ（対応していない行など）：`{"severity", "kind": "syntax", "id", "text", "position"}`。`id` は `check.syntax.warning`、ソースを構文解析できなかったときは `severity` が `error` で `id` が `check.syntax.error`。
- `strict` のとき、方言にない語：`{"severity": "error", "kind": "dialect", "id": "check.dialect.strict", "text", "position"}`。プログラムのグラフはそれでも出力する。
- プログラムの解析中に受け入れた、マニュアルが定めない振る舞いのほかの点：`kind` は `unspecified` で、行の終わりのものと同じ形。`file` だけを持つ。
- プログラムのないソース、プログラムの前にあって何もしないテキスト、実行されない単位：`{"severity", "kind": "problem" または "uncertain", "id", "text", "position"}`。ID は `check.program.*`、注記項の後ろのテキストは `check.syntax.text-behind-comment`（[何も実行しないソース](../../using/source-units.md)）。グラフにはすべての単位がそのままある。単位についてのものでは `position` に終わりもある。ソースが一つもないプロジェクトでは、`analyze` は標準エラーに警告するだけである。
- どの分岐が有効かわからない条件：プラットフォームが与えられていないときの、`__unix` または `__windows` のある Micro Focus の `$IF`、`>>IF`、`>>WHEN`、`>>DEFINE` と、Pro\*COBOL が自ら定義するかもしれない記号の `EXEC ORACLE IFDEF`、`IFNDEF`：`{"severity": "warning", "kind": "uncertain", "id": "check.unsupported.feature", "text", "position"}`。`position` に指令の終わりがある。グラフにはすべての分岐の文がある。両方のプラットフォームのテキストを並べると解析できないときは、一方のテキストだけがあり、`text` の終わりにどちらを読んだかを示す（[条件](../../using/directives.md#if-と-if-の条件)）。
- `position` は `{"file", "line", "column", "copy"}` で、ファイルはプロジェクトからの相対パス。語についてのパーサーのメッセージは `end_line` と `end_column` も持ち、`copy` はその語を取り込んだ文（`COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE`）を外側から順に挙げる。ほかのものの `copy` は check と同じく空である。位置は、copybook であってもなくても、読んだファイルの中にあるからである。ファイルだけが分かるときは `line` と `column` を省く（ソース外の指令による問題など。`check --json` は前処理の問題に行情報を与えない）。
- 構文解析できなかったソースは、`errors` に "could not be parsed"、`warnings` にパーサーのエラーとその位置を持つ。その単位は[不完全](#不完全な単位)である。
- 単位である copybook（`cobcpy` のフォルダーにあるソースなど）が単独で読めないときは、エラーはないが、[不完全](#不完全な単位)である。`warnings` に、`severity` が `info` で ID が `check.syntax.copybook-part` の項目が一つあり（[記述項の一部だけの copybook](../../using/source-units.md#a-copybook-which-is-a-part-of-an-entry)）、標準エラーには出ない。読めるがプログラムのない copybook には `check.program.none` がない。
- 文字でないバイトは `bad_bytes` にあり、ここにはない。拒否されたオプションと、定義されていない名前などプログラムについてのほかの指摘もここにはない：`check` を見る。
- 行の終わりのために拒否したファイルには警告がない。その単位は `errors` に拒否を持ち、プログラムを持たない（[input.md](../../using/input/README.md#line-endings)）。
- キーと `read.variables` に `PREPROCESSING-PROBLEMS` がない単位は下層からそのまま再利用され、問題があっても manifest の項目は元の警告を保つ。すべての単位の前処理の警告を得るには `analyze -o` で下層を作り直す。

下層のフォルダの中身：

- `manifest.json`
- `units/<unit>.cgu.gz`（単位ごとに 1 つ。バイナリ。[単位ファイル](#単位ファイル)を参照。`--units-plain` では `.jsonl`）
- `shared.jsonl` と `links.jsonl`
- `graph.ndjson.gz`（`--compress none` では `graph.ndjson`）：以上をまとめた 1 ファイル。インポーターのために頂点を先に置く。`.jsonl` にはしない：ArcadeDB は `.jsonl` で終わるファイルを Neo4j のものではなく自分のエクスポート形式とみなす
- `schema.sql`：型と `id` の一意索引（[取り込み](arcadedb.md#arcadedb-への取り込み)）

### 辺のない取り込み文

**単位の項目の `unplaced_copies` は、copybook を取り込む文（`COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE`）のうち、どのプログラムのものか推測になるため `COPIES` の辺がないものを挙げる。** なければ省く。辺と合わせると、ソースのこの種の文がすべてそろう。どの `--level` でも、また `expand = false` でも同じである。パーサーがどう理解したかによらず、ソースのテキストの中を探すからである。

```json
{"form": "COPY", "book": "copybook:copy/PAR.cpy", "position": {"file": "src/BRK.cbl", "line": 17, "column": 12, "end_line": 17, "end_column": 20, "copy": []}}
```

- `form` は辺のものと同じ。`book` は [`Copybook`](README.md#頂点) の頂点が持つ、または持つはずの id（見つからなかったものは `copybook:?<NAME>`）。`position` は `warnings` のものと同じ形である。
- ソースを読めなくなった場所より後ろの文と、プログラムのないソースやまったく読めないソースのすべての文がある。`errors` が示すように全体を拒否されたソースにはない。何も読んでいないからである。
- `kept` のプログラム（[不完全な単位](#不完全な単位)）のものには `program` がある。そのプログラムの辺は下層を書いたときのテキストのもので、ここにあるのは今のソースの文である。
- ほかに理由が分からない項目では `reason` が `not placed` になる。ソースは最後まで解析できたのに、文がどのプログラムにもない場合で、Cobaltite の誤りである。
- 下層から再利用した単位はその一覧を保つ。

### 不完全な単位

**`"incomplete": true` を持つ単位には、そのファイルのすべてのプログラムがあるわけではない。ソースを最後まで構文解析できなかったか、拒否したためで、理由は `errors` にある。または単独で読めない copybook で、それは `warnings` にある。** 完全な単位の項目には `incomplete` がない。

- 単位は、エラーの位置より前のプログラムを持つ。その位置は `warnings` にある。後のプログラムはない。拒否したソースにはプログラムがない。
- 単位の `cut` は、エラーで途中までになったプログラムを `["program:B"]` のように挙げ、グラフではそれぞれが `cut: true` を持つ。エラーの位置より後の文、呼び出し、データは欠けている。読めた最後のプログラムと、その中の最後のプログラムのうち、END PROGRAM を読めなかったものである。END PROGRAM がなければ完全かどうか分からないので、それも挙げる。途中までのプログラムから、使われていない、呼ばれていないと結論しないこと。
- そこにないプログラムを、削除されたものとみなさないこと。上層では、下層にあって今のソースから得られない、または途中までしか得られないプログラムは、頂点、辺、それへの呼び出しを含めて下層のまま残る。下層でも途中までのプログラムと新しいプログラムは、今のソースのもので、`cut` が付く。単位の `kept` がそれらを `["program:B"]` のように挙げる。その行番号は、下層を書いたときのソースのものである。今のソースがそのプログラムで取り込むものは [`unplaced_copies`](#辺のない取り込み文) にある。今は別の単位にあるプログラムは移されたもので、残さない。
- `changes.json` のその単位にも `"incomplete": true` が付く。
- `analyze` は状態 0 で終わり、エラーを標準エラーに出す。`cobaltite check` が構文解析できるまで、ソースか `cobaltite.toml` の設定を直すと、単位は再び完全になる。

### 単位ファイル

`units/<unit>.cgu.gz` は単位の行をバイナリで持つ。cobaltite 自身のためのもので、`graph.ndjson` と `upsert.jsonl` はこれから作り、上層はこれをコピーする。ほかのツールは `graph.ndjson` か `upsert.jsonl` を読む。`--units-plain` は同じ行を `units/<unit>.jsonl` に書く。

- ファイルは gzip（速いレベル）である。展開すると `CGU1` で始まり、次に行の数と頂点の行の数（頂点の行が先）が来る。数はすべて LEB128 の可変長整数である。
- 行はトークンに分ける：文字列の値、数、またはその間のキーを含むテキスト（`,"line":` など）。各トークンは文字列表の番号で、文字列表はファイルを書きながら作る：0 は新しい文字列（長さとバイト列）を持ち込み、n は n 番目の文字列である。そのため ID、ファイル名、COPY の連鎖、ラベル、キーは 1 つのファイルに 1 回だけ書かれる。
- 辺の行は部品で持つ：ラベル、両端の ID とラベル、ID のラベル部分、ほかのプロパティのトークン。ID と APOC の ID（その FNV-1a ハッシュ）は読むときに作り直す。
- 読むことはファイルの断片をつなぐことで、JSON の行はバイト単位で元に戻り、構文解析は要らない。テストは、バイナリと普通の単位ファイルから作った `graph.ndjson`、および `-j 1`、`4`、`32` の出力全体を比べる。
- 各単位ファイルは、その単位を解析したスレッドが書く。`graph.ndjson` と `upsert.jsonl` は最大 8 スレッドで単位ファイルを読み、単位の順に書く。
- 単位のキーと要約はマニフェストにある：上層は単位ファイルを開かずに、どれを構文解析するか決める。
- 各単位ファイルは、それを書くスレッドまたは読むスレッドが圧縮・展開する。マニフェストはその実行の単位ファイルの書き方を記す：`"unit_files": {"form": "cgu", "compression": "gzip"}`、`--units-plain` では `{"form": "jsonl", "compression": "none"}`。各単位の `file` はその単位自身のファイルを指す。
- 単位ファイルは、解析した後、つなぐ前の単位の行を持つ。CALL するプログラムがどの単位にも見つからない文は、`graph.ndjson` と `upsert.jsonl` を書くときに、マニフェストにあるその単位の `not_found` から `not-found` を持つ。`parameter` も同じく `unknown_parameters` から持つ。そのために単位ファイルを書き直すことはない。
- コード：`apps/cobaltite-cli/src/unit_file.rs`。

## 上層

`analyze --base <base>/manifest.json -o <upper>` は、キーが下層と違う単位（と `not_found` または `unknown_parameters` の文が変わった単位）だけを構文解析し、すべての単位の要約から links を計算して、次を出力する：

- `changes.json`：`{"added":[...], "changed":[...], "removed":[...]}`。下層と比べた単位のリストで、各要素は `{"unit":"src/payroll.cbl","programs":["program:PAYROLL"]}`。
- `delete.jsonl`：削除するもの。1 行に 1 つ：
  - `{"type":"delete","unit":"src/payroll.cbl"}`：その単位のすべての頂点と、それに付く辺。変わった単位と削除された単位ごとに 1 行。
  - `{"type":"delete","id":"<id>","label":"<label>"}`：なくなったか変わった links の辺と links の頂点（`found: false` の `Program`）、どの単位も使わなくなったか変わった共有の頂点。
- `upsert.jsonl.gz`（`--compress none` では `upsert.jsonl`）（[行の形式](README.md#行の形式)による。頂点が先）：
  - 追加された単位と変わった単位の頂点と辺
  - 新しいか変わった共有の頂点と links の頂点
  - 新しい links と変わった links、および変わった単位の頂点に付く links のすべて（その単位の頂点を削除したときに一緒に消えるため）
- `manifest.json`：上層を適用した後の下層のマニフェスト。`"layer": "upper"` とし、`"base"` は下層のマニフェストのハッシュ、`"upsert": {"file": "upsert.jsonl.gz"}`。
- `apply.sql`（`--apply-sql` のときだけ）：この 2 つのファイルを適用する ArcadeDB のスクリプト。1 行に 1 文で、`upsert.jsonl.gz` からスレッドで作り、順に書く。
- `units/<unit>.cgu.gz`（`--units-plain` のときは `.jsonl`）：`upsert.jsonl.gz` で単位ごと書いた単位。下層と同じ形。

キーが下層と同じ単位は構文解析も出力もしない。CALL するプログラムが削除された文は、自分のソースが変わっていなくても `not-found` を持ち、呼び先が追加されればそれを失う。その単位は変わったことになるが、構文解析し直さない。単位ファイルは下層からコピーし、新しい `not_found` と `unknown_parameters` をマニフェストに書く。`manifest.json` の `analyzed` は、この実行で構文解析した単位を挙げる。出力フォルダはプロジェクトの外に置く。中に置くと、キーに含まれるフォルダの一覧（copybook のフォルダとプロジェクトのフォルダ）が変わる。

上層は `delete.jsonl`、次に `upsert.jsonl` の順に適用する。変わった links は同じ ID を保つので、下層のものを置き換える。

`--whole-callers` を付けると、link の変わった単位も丸ごと changed として出力する。これでツールはプログラム単位の置き換えだけで済む。

ほかのファイルを加えたり削除したりすると、単位の id が変わることがある（[プログラムの名前](README.md#プログラムの名前)）。そのような単位は構文解析し直し、編集された単位と同じく `changed` になるので、`changes.json` のリストは正しいままである：

- 2 つ目の `PROGRAM-ID. B` を持つ `src/b2.cbl` を加えると、`src/b2.cbl` は added、`src/b.cbl` は changed になる。その頂点は単位ごと削除され、`program:B@src/b.cbl` として書き直され、`changes.json` のその項目はこれらの id を挙げる。`program:B` への links は削除され、両方への links が `ambiguous` 付きで書かれる
- `src/b2.cbl` をまた削除すると、それは removed、`src/b.cbl` は changed で `program:B` に戻り、キーも以前と同じになる
- `@<unit>` が変わらない単位はほかと同じく再利用する
- 上層のキーとプログラムの id は、同じファイルから新しく書いた下層と同じである

## 制御レベル

`analyze --level control` はデータの到達定義（`Definitions` 頂点と `DEFINES_INTO`、`REACHES` の辺、[データフロー](README.md#データフロー)参照）を除いたグラフ全体を書く：プログラム、節、段落、文、基本ブロック、`FLOWS_TO`、`PERFORMS`、データ項目、`USES`、ファイル、表、列、呼び出し。

- 形式 11 では `REACHES` がグラフ全体のバイト数の 82% を占めた：プログラム 1000 本のリポジトリ（[圧縮と速度](speed.md#圧縮と速度)）で、制御レベルは JSON lines 3,925.2 MB、gzip で 160.1 MB（12,496,267 行）で、`full` は 21,975.8 MB と 684.5 MB である。既定の `-j` の全体の実行は 108.6 s、最大メモリ 1,795 MB、単位ファイルは 224.8 MB（`full` は 413.6 MB）。
- 形式 12 は書き込みの集合をそれぞれ一度だけ書く（[形式 12](speed.md#形式-12到達定義の共有集合)）ので、full レベルのコストは制御レベルより少し多いだけになった：10,000 行のプログラム 8 本で full レベルは 4.1 s、1.83 GB、制御レベルは 3.4 s、1.81 GB。

control と summary のレベルは到達定義を作ってから捨てるのではなく、そもそも計算しない：10,000 行のプログラム 8 本で 7.6 s、4.8 GB が 3.4 s、1.8 GB になり、出力は同じ（[performance.md](../../execution/performance.md#control-と-summary-のレベルの時間2026-12-22)）。

schema には `Definitions`、`DEFINES_INTO`、`REACHES` の型とその索引が残る。辺の ID（プロパティ `id`）は full レベルと同じ。`graph.ndjson` と `upsert.jsonl` では辺の APOC id はファイル内の番号（`e1`、`e2`……）なので、この番号は full レベルと違う。単位ファイルは辺 ID の FNV-1a ハッシュを持ち（[行の形式](README.md#行の形式)）、どちらのレベルでも同じ。マニフェストには `"level": "control"` が入り、別のレベルの下層は拒否される。制御レベルの上層もほかのレベルと同じように使える。

## 要約レベル

`analyze --level summary` は大きなリポジトリの全体を見るために、プロジェクトのインタフェースとプログラムの骨組みを書き、1 文ごとには書かない。プログラム 1000 本のリポジトリ（[圧縮と速度](speed.md#圧縮と速度)）で、JSON lines 118.5 MB、gzip で 6.7 MB である（`full` は 21,975.8 MB と 684.5 MB）。書くもの：

- 頂点：`Program`、`Routine`、`Copybook`、`File`、`FileDescription`、`Table`、`Column`、`Container`、`Transaction`、`Section`、`Paragraph`、および `CALL` と `EXEC CICS` の `Statement`
- 辺：プログラム・節・段落の間の `CONTAINS`（これらの文へも）、`COPIES`、ファイル記述への `DEFINES`、`ASSIGNED_TO`、`STARTS`、`CALLS`、`RUNS`
- ほかの文、`BasicBlock`、`DataItem`、`REACHES`、`USES`、`PERFORMS`、`FLOWS_TO`、`READS`、`WRITES`、`PASSES`、`HAS_PART`、`REDEFINES`、`OVERLAPS`、`HAS_RECORD` はない

単位ファイルは要約の行を持ち、上層の `upsert.jsonl.gz` も同じレベルである。マニフェストには `"level": "summary"` が入り、別のレベルの下層は拒否する。出力はどの `-j` でも同じである。

## 1 本のプログラムへのドリルダウン

`analyze --project <dir> --program <name> -o <dir>` は、`summary` や `control` レベルでリポジトリ全体を見た後に 1 本のプログラムを開くための、そのプログラムの `full` レベルのグラフを書く。`<name>` は PROGRAM-ID で、大文字小文字は問わない。入れ子のプログラムは `OUTER/INNER` か、それ自身の名前で書く。出力は `analyze -o` と同じ下層である。

- `units/` はそのプログラムの単位（ソースファイル）だけを持つ：入れ子のものと後ろのものも含めたすべてのプログラムを `full` レベルで、文、基本ブロック、データ項目、`REACHES` を含む。
- `graph.ndjson.gz`（`--compress none` では `graph.ndjson`）は、その単位の行、それを使う共有の頂点（copybook、ファイル、表、列、コンテナ、トランザクション）、および単位の中でつながる links を持つ：同じ単位のプログラムや実行時の `Routine` への `CALLS`（`Routine` 頂点も含む）、そのデータ項目の間の `PASSES`、`RUNS`。
- ほかの単位のプログラムへの links はない：ほかの単位のプログラムを呼ぶ `CALL` は文としてだけ残り、`CALLS` の辺、`PASSES` の辺、呼び先プログラムの頂点はここにはない（それらは `summary` や `control` のグラフにある）。そのための `found: false` の `Program` は作らず、ここでは文に `not_found` もない。同じ単位のプログラムについては `parameter` がある。
- `manifest.json` はその 1 単位だけの下層のマニフェストで、`"program": "<NAME>"`（大文字の PROGRAM-ID）を持つ。`links.jsonl`、`shared.jsonl`、`schema.sql` は下層と同じで、その単位に対するものである。

`PROGRAM-ID` とその名前を含むファイルだけを解析するので、ドリルダウンは 1 単位だけのグラフを作る。どの単位にもない名前、複数の単位にある名前はエラーであり、`--program` を `--base` や `--level control|summary` と一緒に使うのもエラーである。複数の単位にある名前のエラーは、その単位を挙げる。`--program NAME@<unit>` はその単位のプログラムを選び、id は [プログラムの名前](README.md#プログラムの名前) のとおりである。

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
- [圧縮と速度](speed.md#圧縮と速度) のビルドマシン、`-j 32`、ロードアベレージ 8～20。各項目 `/usr/bin/time` で 1 回（経過時間、最大常駐メモリ）；
- 「ほかのファイルを 1 つ変更」：`PGM0001.pco` の末尾にコメント行を 1 行追加した。

| | `proj100` | 1,000 本 |
|---|---:|---:|
| `analyze -o`（full） | 5.90 s、3,520 MB | |
| `--program PGM0000`、キャッシュなし（すべてのファイルをプログラム名のために解析） | 5.54 s、3,414 MB | 23.70 s、3,790 MB |
| `--program PGM0000`、キャッシュが最新 | 2.31 s、1,436 MB | 3.24 s、1,549 MB |
| `--program PGM0000`、ほかのファイルを 1 つ変更 | 3.28 s、1,528 MB | 4.10 s、1,636 MB |
| 全量実行の後の `--program PGM0000` | 2.33 s、1,436 MB | |
| ドリルダウンの出力、全体 | 0.51 MB | 0.50 MB |

ドリルダウンがほかのファイルのプログラム名を読むようになる前、`proj100` で [圧縮と速度](speed.md#圧縮と速度) の設定のとき：

| | `analyze -o`（full） | `--program PGM0000` |
|---|---:|---:|
| 経過時間（ロードアベレージ） | 14.0 s（7） | 1.9 s（7） |
| 最大メモリ | 1,583 MB | 195 MB |
| `graph.ndjson.gz` | 68.06 MB | 0.67 MB |
| `units/` | 41.30 MB | 0.41 MB |
| `manifest.json` | 2.51 MB | 0.02 MB |
| 出力全体 | 112.3 MB | 1.13 MB |
