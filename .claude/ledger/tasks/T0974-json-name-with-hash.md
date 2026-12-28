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
progress: 0
batch: 294
---

## Brief

Silent wrong result. For the data name #pid, JSON PARSE fills it from "pid", and JSON/XML GENERATE drop the # (Visual COBOL 11.0 en AseJ0ppO6JrB4gBS5rE5FA, c5hUvFM3~REdTprn24lLIg, Su1UnFQnEH6nn8hS27gU_Q). Expected 1289, status 0, code 0; GENERATE {"msg":{"pid":12}}. We leave the item (JSON-STATUS 3) and write the #. Row NEW-JSON-HASH of ~/.cobaltite/patches/examples/micro-focus.tsv.

## Log

## Time
- 2026-12-29 06:12 → (open) runtime-engineer

## Result

## Notes for others
