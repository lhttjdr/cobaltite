---
id: T0974
title: Micro Focus JSON and XML: a data name with # is written and read with the #, silently
short: JSON/XML：带 # 的数据名结果错
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0974-json-name-hash
branch: t0974-json-name-hash
depends: []
claims: [crates/cobaltite-runtime (JSON, XML), crates/cobaltite-java]
progress: 75
batch: 294
---

## Brief

Silent wrong result. For the data name #pid, JSON PARSE fills it from "pid", and JSON/XML GENERATE drop the # (Visual COBOL 11.0 en AseJ0ppO6JrB4gBS5rE5FA, c5hUvFM3~REdTprn24lLIg, Su1UnFQnEH6nn8hS27gU_Q). Expected 1289, status 0, code 0; GENERATE {"msg":{"pid":12}}. We leave the item (JSON-STATUS 3) and write the #. Row NEW-JSON-HASH of ~/.cobaltite/patches/examples/micro-focus.tsv.

## Cases
design/cases/json-xml-names.tsv in the worktree, 13 rows (JXN-001 to JXN-013), one test each; three also in compile/markup-names-mf.cbl.

## Log
- 2026-12-29 06:25 The name is made at one place for run, compiled and Java (`element` in crates/cobaltite-ir/src/markup.rs): one # at the start goes for MF, all levels. ##a in XML is refused, pid beside #pid and #xml-a fall under the refusals which are there. Code, tests, guide json-names.md (en, zh, ja), design page written. NOT compiled, not committed: no machine.

## Time
- 2026-12-29 06:12 → 06:26 runtime-engineer (with T0927 in between)

## Result

## Notes for others
- 2026-12-29 06:47 pm: blocked: written, waits for a machine.

## Review 1

Pass by reading, two small points; text in `tasks/T0965-mf-valid-forms-refused.md`, last review. Affected is missing in the Result.
