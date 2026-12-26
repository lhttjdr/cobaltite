# Graph export: ArcadeDB and the indexing tool

English · [简体中文](../../zh/ai/graph-export/arcadedb.md) · [日本語](../../ja/ai/graph-export/arcadedb.md)

Part of [Graph export: control flow and data flow as JSON lines (format 17)](README.md). Related: [all docs](../../README.md)

## Importing into ArcadeDB

The base layer, into a new database (manual §7.5.3, "Importing via SQL"). `IMPORT DATABASE` reads
`graph.ndjson.gz` directly (the default; `--compress none` gives plain `graph.ndjson`); ArcadeDB
26.12.1 does not read `.zst` (tried). A gzip of several members, as the default writes, reads as
one stream:

```sql
CREATE DATABASE cobol
IMPORT DATABASE file:///path/to/base/graph.ndjson.gz
```

The server has to allow it: ArcadeDB 26.12.1 reads a `file://` URL only when it was started with
`-Darcadedb.server.restoreImportAllowLocalUrls=true` (in `JAVA_OPTS` of the container); without it
`IMPORT DATABASE` answers HTTP 403, `RestoreImportUrlNotAllowedException`. `tools/arcadedb.sh` sets it,
and mounts `COBALTITE_ARCADEDB_IMPORT` (`/tmp/cobaltite-arcadedb` by default) as `/import`. Through the
HTTP API there are two forms:

- `IMPORT DATABASE file:///import/graph.ndjson.gz` on `/api/v1/command/<db>`, into a database which
  `create database <db>` on `/api/v1/server` made, as above;
- `IMPORT DATABASE <db> file:///import/graph.ndjson.gz` on `/api/v1/server`, which makes the database
  itself (HTTP 409 if it is there).

then the unique indexes, from `schema.sql`. An upsert needs a unique index on the property it matches
(manual §14.4, UPDATE, the UPSERT clause; §14.23.18). One block for each type:

```sql
CREATE PROPERTY Paragraph.id IF NOT EXISTS STRING;
CREATE INDEX IF NOT EXISTS ON Paragraph (id) UNIQUE;
CREATE PROPERTY Paragraph.unit IF NOT EXISTS STRING;
CREATE INDEX IF NOT EXISTS ON Paragraph (unit) NOTUNIQUE;
```

An upper layer, as `apply.sql` writes it with `--apply-sql` (without the option a tool applies
`delete.jsonl` then `upsert.jsonl.gz` itself, in one transaction, its lines as they are):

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

Notes on the script:

- ArcadeDB has no UPSERT for edges (manual §14.4). The edges of a unit are created after the unit was
  deleted, so a plain CREATE EDGE is right.
- A changed link was deleted first by its id, so plain CREATE EDGE is right for links too.
- `CREATE EDGE ... IF NOT EXISTS` is not used: it treats two edges of one label between the same
  vertices as one (manual §14.10, CREATE EDGE), and a branch can have two such edges (`true` and
  `false` to one block).

The same in Cypher, for a client that has it:

```cypher
MATCH (n {unit: 'src/payroll.cbl'}) DETACH DELETE n;
MERGE (p:Paragraph {id: 'paragraph:PAYROLL//MAIN'}) SET p.unit = 'src/payroll.cbl', p.name = 'MAIN';
```

Checked:

- the ArcadeDB manual 26.11.1 (the PDF of docs.arcadedb.com, 2026-12-20): §7.5 Neo4j Importer, §14.4
  UPDATE, §14.5 DELETE, §14.10 CREATE EDGE, §14.23.18;
- ArcadeDB 26.12.1 in a container, the image
  `arcadedata/arcadedb:26.12.1@sha256:6d1f66511614d59c8d696963eefb6be176bc65d23986df2c66d99871c02f4892`
  that `tools/arcadedb.sh` starts: `arcadedb_imports_the_base` and `arcadedb_applies_an_upper_layer`
  of `apps/cobaltite-cli/tests/graph.rs` (`bash tools/arcadedb-test.sh`). They found the key order
  and the file name above, and that the importer reads gzip (`graph.ndjson.gz`, the default, a gzip
  of several members included) but not zstd. The first imports the base, runs `schema.sql` and
  checks the ids of every type, edges between the vertices of their ids, positions, and the chain
  of COPY statements as a list. The second imports the base, changes, renames and removes files,
  writes an upper layer with `--apply-sql`, runs its `apply.sql` (a statement at a time, as the
  HTTP API does) and queries the database: the
  removed unit and File are gone, the new PASSES edge and the changed statement are there. The SQL
  of `schema.sql` and `apply.sql` is valid in ArcadeDB; the HTTP API of the server runs one
  statement at a time, so the test sends each line; the script runner of the console takes
  `BEGIN; ... COMMIT;`.

## For the indexing tool: a complete example

This is the whole round trip on a small project, run against ArcadeDB 26.12.1 (the container of
`tools/arcadedb.sh`): the base layer, its import, an edit, the upper layer, `apply.sql` and a query.

The project `demo` has `cobaltite.toml` (`format = "free"`, sources in `src`), `src/payroll.cbl`:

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

and `src/tax.cbl`:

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

The base layer:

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

The graph is imported into a new database, and `schema.sql` runs a statement a line (the HTTP API of
ArcadeDB runs one statement at a time; the console script runner takes `BEGIN; ... COMMIT;`).
`/import` is the folder mounted into the container; here `/tmp/cobaltite-arcadedb/demo.ndjson.gz`.

```sh
cp out/base/graph.ndjson.gz /import/demo.ndjson.gz
arcadedb-sql() {   # database, SQL; -u root:cobaltite-test, as tools/arcadedb.sh sets the password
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

What the server answers (the parts that matter):

```
{"result":"ok"}
{"user":"root","result":[{"operation":"import database","fromUrl":"file:///import/demo.ndjson.gz","parsedRecords":36,"createdRecords":36,"createdVertices":14,"createdEdges":22,"result":"OK"}],"limit":20000,"returned":1,"truncated":false}
{"user":"root","result":[{"id":"statement:PAYROLL//#2","text":"CALL \"TAX\" USING WS-AMOUNT"}],"limit":20000,"returned":1,"truncated":false}
{"user":"root","result":[{"id":"data:PAYROLL/WS-AMOUNT PASSES data:TAX/L-AMOUNT"},{"id":"data:TAX/L-AMOUNT PASSES data:PAYROLL/WS-AMOUNT"}],"limit":20000,"returned":2,"truncated":false}
{"user":"root","result":[{"id":"statement:PAYROLL//#1"},{"id":"statement:PAYROLL//#2"}],"limit":20000,"returned":2,"truncated":false}
```

The last query takes the two hops of the data flow ([Data flow](README.md#data-flow)): the writes that reach
the DISPLAY are the MOVE and the CALL, which may change `WS-AMOUNT` as it passes it by reference.

Then `payroll.cbl` changes (`MOVE 100` to `MOVE 200`) and the upper layer is written and applied:

```sh
sed -i 's/MOVE 100 TO/MOVE 200 TO/' demo/src/payroll.cbl
cobaltite analyze --project demo --base out/base/manifest.json -o out/upper --jobs 4 --apply-sql
cat out/upper/changes.json
cat out/upper/delete.jsonl
cat out/upper/apply.sql   # with --apply-sql: the script for ArcadeDB; a statement a line through the HTTP API
while IFS= read -r line; do
  case "$line" in ""|--*|"BEGIN;"|"COMMIT;") continue;; esac
  arcadedb-sql demo "${line%;}" >/dev/null
done < out/upper/apply.sql
arcadedb-sql demo "SELECT id, text FROM Statement WHERE id = 'statement:PAYROLL//#1'"
```

The upper layer names one changed unit and deletes only it (the PASSES and CALLS links to `TAX` are
written again with it):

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

After `apply.sql` (34 statements), the query shows the new text:

```
{"user":"root","result":[{"id":"statement:PAYROLL//#1","text":"MOVE 200 TO WS-AMOUNT"}],"limit":20000,"returned":1,"truncated":false}
```
