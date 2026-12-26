# 图导出：ArcadeDB 与索引工具

[English](../../../ai/graph-export/arcadedb.md) · 简体中文 · [日本語](../../../ja/ai/graph-export/arcadedb.md)

本文是英文版 [`docs/ai/graph-export/arcadedb.md`](../../../ai/graph-export/arcadedb.md) 的翻译，以英文版为准。

属于 [图导出：控制流与数据流的 JSON lines（格式 17）](README.md)。相关：[文档目录](../../README.md#文档目录)

## 导入 ArcadeDB

底层导入新数据库（手册 §7.5.3 "Importing via SQL"）。`IMPORT DATABASE` 直接读 `graph.ndjson.gz`（默认；`--compress none` 为纯文本 `graph.ndjson`）；ArcadeDB 26.12.1 不读 `.zst`（试过）。默认写出的多段 gzip 也能作为一个流读取：

```sql
CREATE DATABASE cobol
IMPORT DATABASE file:///path/to/base/graph.ndjson.gz
```

服务器必须允许：ArcadeDB 26.12.1 只有在以 `-Darcadedb.server.restoreImportAllowLocalUrls=true`（容器的 `JAVA_OPTS`）启动时才读
`file://` URL；否则 `IMPORT DATABASE` 返回 HTTP 403，`RestoreImportUrlNotAllowedException`。`tools/arcadedb.sh` 会设置它，并把
`COBALTITE_ARCADEDB_IMPORT`（默认 `/tmp/cobaltite-arcadedb`）挂载为 `/import`。经 HTTP API 有两种写法：

- 在 `/api/v1/command/<db>` 上执行 `IMPORT DATABASE file:///import/graph.ndjson.gz`，导入先由 `/api/v1/server` 的
  `create database <db>` 建好的库，如上；
- 在 `/api/v1/server` 上执行 `IMPORT DATABASE <db> file:///import/graph.ndjson.gz`，由它自己建库（库已存在时返回 HTTP 409）。

然后执行 `schema.sql` 建唯一索引。upsert 要求所匹配的属性上有唯一索引（手册 §14.4 UPDATE 的 UPSERT 子句；§14.23.18）。每个类型一组：

```sql
CREATE PROPERTY Paragraph.id IF NOT EXISTS STRING;
CREATE INDEX IF NOT EXISTS ON Paragraph (id) UNIQUE;
CREATE PROPERTY Paragraph.unit IF NOT EXISTS STRING;
CREATE INDEX IF NOT EXISTS ON Paragraph (unit) NOTUNIQUE;
```

上层，即 `apply.sql` 的写法（用 `--apply-sql`；不加时由工具自己在一个事务里先应用 `delete.jsonl` 再应用 `upsert.jsonl.gz`，逐行照原样）：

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

脚本说明：

- ArcadeDB 的边没有 UPSERT（手册 §14.4）。单元的边是在删除该单元之后才建的，所以用普通的 CREATE EDGE 就对。
- 变了的 link 先按 ID 删除，所以 links 也用普通的 CREATE EDGE。
- 不用 `CREATE EDGE ... IF NOT EXISTS`：它把同样两个顶点之间同一 label 的两条边当成一条（手册 §14.10 CREATE EDGE），而一个分支可能有两条这样的边（`true` 和 `false` 指向同一个块）。

用 Cypher 的客户端可以这样写：

```cypher
MATCH (n {unit: 'src/payroll.cbl'}) DETACH DELETE n;
MERGE (p:Paragraph {id: 'paragraph:PAYROLL//MAIN'}) SET p.unit = 'src/payroll.cbl', p.name = 'MAIN';
```

查过的资料：

- ArcadeDB 手册 26.11.1（docs.arcadedb.com 的 PDF，2026-12-20）：§7.5 Neo4j Importer、§14.4 UPDATE、§14.5 DELETE、§14.10 CREATE EDGE、§14.23.18；
- 容器里的 ArcadeDB 26.12.1，即 `tools/arcadedb.sh` 启动的镜像 `arcadedata/arcadedb:26.12.1@sha256:6d1f66511614d59c8d696963eefb6be176bc65d23986df2c66d99871c02f4892`：`apps/cobaltite-cli/tests/graph.rs` 的 `arcadedb_imports_the_base` 和 `arcadedb_applies_an_upper_layer` 验证（`bash tools/arcadedb-test.sh`）。上面的键顺序和文件名就是这样发现的，以及导入器能读 gzip（默认的 `graph.ndjson.gz`，多段 gzip 也行）但不能读 zstd。第一个测试导入底层、执行 `schema.sql`，检查每种类型的 ID、边按 ID 连到顶点、位置，以及作为列表的 COPY 语句链。第二个测试导入底层、修改/改名/删除文件、用 `--apply-sql` 生成上层、执行其 `apply.sql`（HTTP API 一次一条，测试逐行发送）并查询：删除的单元和 File 已不存在，新的 PASSES 边和改过的语句都在。`schema.sql` 和 `apply.sql` 的 SQL 在 ArcadeDB 中有效；服务器 HTTP API 一次只执行一条语句，控制台的脚本执行器接受 `BEGIN; ... COMMIT;`。

## 索引工具：完整示例

下面是在一个小项目上走完整流程，并在 ArcadeDB 26.12.1（`tools/arcadedb.sh` 的容器）上实际运行的结果：底层、导入、修改、上层、`apply.sql` 和查询。

项目 `demo` 有 `cobaltite.toml`（`format = "free"`，源文件在 `src`）、`src/payroll.cbl`：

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

和 `src/tax.cbl`：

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

写底层：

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

把图导入新数据库，`schema.sql` 逐行执行（ArcadeDB 的 HTTP API 一次只执行一条语句；控制台的脚本执行器接受 `BEGIN; ... COMMIT;`）。`/import` 是挂载到容器里的目录，这里是 `/tmp/cobaltite-arcadedb/demo.ndjson.gz`。

```sh
cp out/base/graph.ndjson.gz /import/demo.ndjson.gz
arcadedb-sql() {   # 数据库, SQL；-u root:cobaltite-test，密码由 tools/arcadedb.sh 设置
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

服务器的回答（关键部分）：

```
{"result":"ok"}
{"user":"root","result":[{"operation":"import database","fromUrl":"file:///import/demo.ndjson.gz","parsedRecords":36,"createdRecords":36,"createdVertices":14,"createdEdges":22,"result":"OK"}],"limit":20000,"returned":1,"truncated":false}
{"user":"root","result":[{"id":"statement:PAYROLL//#2","text":"CALL \"TAX\" USING WS-AMOUNT"}],"limit":20000,"returned":1,"truncated":false}
{"user":"root","result":[{"id":"data:PAYROLL/WS-AMOUNT PASSES data:TAX/L-AMOUNT"},{"id":"data:TAX/L-AMOUNT PASSES data:PAYROLL/WS-AMOUNT"}],"limit":20000,"returned":2,"truncated":false}
{"user":"root","result":[{"id":"statement:PAYROLL//#1"},{"id":"statement:PAYROLL//#2"}],"limit":20000,"returned":2,"truncated":false}
```

最后一个查询走数据流的两跳（[数据流](README.md#数据流)）：到达 DISPLAY 的写是 MOVE 和 CALL，后者按引用传递 `WS-AMOUNT`，可能改变它。

然后 `payroll.cbl` 改了（`MOVE 100` 改成 `MOVE 200`），写上层并应用：

```sh
sed -i 's/MOVE 100 TO/MOVE 200 TO/' demo/src/payroll.cbl
cobaltite analyze --project demo --base out/base/manifest.json -o out/upper --jobs 4 --apply-sql
cat out/upper/changes.json
cat out/upper/delete.jsonl
cat out/upper/apply.sql   # 加了 --apply-sql：给 ArcadeDB 的脚本；这里经 HTTP API 逐条执行
while IFS= read -r line; do
  case "$line" in ""|--*|"BEGIN;"|"COMMIT;") continue;; esac
  arcadedb-sql demo "${line%;}" >/dev/null
done < out/upper/apply.sql
arcadedb-sql demo "SELECT id, text FROM Statement WHERE id = 'statement:PAYROLL//#1'"
```

上层只列出一个变了的单元，也只删除它（连到 `TAX` 的 PASSES 和 CALLS 边随它一起重新写入）：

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

执行 `apply.sql`（34 条语句）后，查询显示新的文本：

```
{"user":"root","result":[{"id":"statement:PAYROLL//#1","text":"MOVE 200 TO WS-AMOUNT"}],"limit":20000,"returned":1,"truncated":false}
```
