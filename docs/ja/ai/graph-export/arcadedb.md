# グラフのエクスポート：ArcadeDB と索引ツール

[English](../../../ai/graph-export/arcadedb.md) · [简体中文](../../../zh/ai/graph-export/arcadedb.md) · 日本語

この文書は英語版 [`docs/ai/graph-export/arcadedb.md`](../../../ai/graph-export/arcadedb.md) の翻訳です。正式なのは英語版です。

[グラフ出力：制御フローとデータフローの JSON lines（形式 18）](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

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

最後の問い合わせはデータフローの 2 ホップをたどる（[データフロー](README.md#データフロー)）：DISPLAY に到達する書き込みは MOVE と CALL で、CALL は `WS-AMOUNT` を参照渡しするので変えるかもしれない。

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
