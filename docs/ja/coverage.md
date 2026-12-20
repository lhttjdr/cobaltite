# カバレッジ

[English](../coverage.md) · [简体中文](../zh/coverage.md) · 日本語

`cobaltite run --coverage[=<file>]` は、実行でどの文、手続き、分岐が実行されたかを数え、その数をファイル（名前がなければ `cobaltite-coverage.json`）に足し込みます。JaCoCo のエージェントが `append=true` でするのと同じです。今のところインタプリタだけで、文（C0）と分岐（C1）を数えます。条件（C2）、MC/DC、レポート、環境変数、コンパイルしたプログラムと Java はこれからです（[todo.md](../todo.md#coverage-and-debugging)）。

## 数えるもの

- 各文。何も実行しない文（`CONTINUE` など）も、一度も実行されない文（数は 0）も含みます。
- 各節と段落。制御が入るたびに数えます。順に流れ込んでも、`PERFORM` でも `GO TO` でも同じです。
- 各分岐の各辺。ソースにその句がない辺も数えます。`ELSE` のない `IF` の `false` などです。辺の名前は CFG エクスポートの辺と同じです（docs/graph-export.md、「Control flow」）：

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

テスト：crates/cobaltite-interp/tests/coverage.rs の `branches_and_statements` と `branches_of_files`（分岐の種類ごとに小さなプログラムで、あるべき数を固定します）、ファイルについては apps/cobaltite-cli/tests/coverage.rs の `counts_of_runs_are_added`。

## ファイル

JSON で、JSON 出力と CFG/DFD エクスポートが共有する ID と位置の書き方を使います（docs/graph-export.md、「Ids」と「Positions」）：

- `programs`：各プログラムの `id`（`program:SHOP`、`program:OUTER/INNER`）、`file`、`hash`（`COPY` と `REPLACE` の後のテキストの SHA-256）。
- `procedures`：`id`（`section:SHOP/MAIN`、`paragraph:SHOP/MAIN/FIRST-PARA`、どの節にも属さない段落は `paragraph:SHOP//PARA`）、`position`、`count`。
- `statements`：`id`（`statement:SHOP/MAIN/FIRST-PARA#1`、段落ごとに 1 から、入れ子の文はテキストの順）、`kind`、`position`、`count`。
- `branches`：`statement`、`case`、`position`、`count`。

位置は `{file, line, column, copy}` です。ファイルは現在のフォルダからの相対パスで `/` 区切り、行と列は 1 から、`copy` はそのテキストを取り込んだ `COPY` 文で、いちばん外側が先です。copybook の文は copybook をファイルとします。

実行の数は、ファイル中の同じプログラム（同じ id、ファイル、hash）の数に足されます。ソースが変わったプログラムは hash が違うので、古いものと並べて残します。
