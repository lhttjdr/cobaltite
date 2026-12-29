---
id: T0974
title: Micro Focus JSON and XML: a data name with # is written and read with the #, silently
short: JSON/XML：带 # 的数据名结果错
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0965-t0974
branch: t0965-t0974
depends: []
claims: [crates/cobaltite-runtime (JSON, XML), crates/cobaltite-java]
progress: 100
batch: 294
---

## Brief

Silent wrong result. For the data name #pid, JSON PARSE fills it from "pid", and JSON/XML GENERATE drop the # (Visual COBOL 11.0 en AseJ0ppO6JrB4gBS5rE5FA, c5hUvFM3~REdTprn24lLIg, Su1UnFQnEH6nn8hS27gU_Q). Expected 1289, status 0, code 0; GENERATE {"msg":{"pid":12}}. We leave the item (JSON-STATUS 3) and write the #. Row NEW-JSON-HASH of ~/.cobaltite/patches/examples/micro-focus.tsv.

## Cases
design/cases/json-xml-names.tsv in the worktree, 13 rows (JXN-001 to JXN-013), one test each; three also in compile/markup-names-mf.cbl.

## Log
- 2026-12-29 06:25 The name is made at one place for run, compiled and Java (`element` in crates/cobaltite-ir/src/markup.rs): one # at the start goes for MF, all levels. ##a in XML is refused, pid beside #pid and #xml-a fall under the refusals which are there. Code, tests, guide json-names.md (en, zh, ja), design page written. NOT compiled, not committed: no machine.
- 2026-12-29 09:03 Review 1 done, not compiled: record linked, `##a` marked as our own reading (design, JXN-003, JXN-012). Patch: ~/.cobaltite/patches/batch294/t0974.patch on 6392beb6e; precheck.py text: nothing found. To run: interp markup, java markup, cli compile, rules (design_cases, docs_contents, manual_pages).
- 2026-12-29 10:02 Compiled and tested. Commit a057594a2 in t0965-t0974 on 6392beb6e. golden full, core, parser, semantics, interp, ir, lint, rules; java markup, micro_focus, unspecified; cli compile, lint: pass; precheck of 6413924f5 against 6392beb6e: ok (NIST not run).
- 2026-12-29 12:48 PM: closed, in main with a057594a2.

## Time
- 2026-12-29 06:12 → 06:26 runtime-engineer (with T0927 in between)
- 2026-12-29 09:26 → 2026-12-29 10:02 runtime-engineer (with the other tasks of the tree)

## Result

One `#` at the start of a data name is left out in JSON and XML of Micro Focus. Commit a057594a2, tested.

Affected: Micro Focus programs with such names: GENERATE writes `pid` for `#pid`, PARSE fills it from `pid` and not from `#pid`; `pid` beside `#pid`, and `#xml-a` and `##a` in XML, are refused. docs/using/json-names.md (en, zh, ja) has old, new and the remedy (`NAME`), with a tested example.

## Notes for others
- 2026-12-29 06:47 pm: blocked: written, waits for a machine.

## Review 1

Pass by reading, two small points; text in `tasks/T0965-mf-valid-forms-refused.md`, last review. Affected is missing in the Result.
