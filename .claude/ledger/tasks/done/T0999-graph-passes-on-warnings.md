---
id: T0999
title: Graph - the warnings which check gives about reading the source are missing in manifest.json
short: 图：清单里缺少读取源码的警告
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0999-graph-warnings
branch: t0999-graph-warnings
depends: [T0996]
claims: [crates/cobaltite-graph/src/lib.rs (Unit, Warning), crates/cobaltite-backend/src/{lib,parser,session}.rs, crates/cobaltite-parser/src/parser.rs (Message), apps/cobaltite-cli/src/{analyze,main}.rs, apps/cobaltite-cli/tests/graph_warnings.rs, docs/ai/graph-export/units.md, docs/ai/graph-export (format 22), apps/cobaltite-cli/tests/graph.rs (format), design/graph-and-dataflow.md, design/cases/graph-and-dataflow.tsv]
progress: 100
batch: 295
---

## Brief

A source with x"00" is warned about by check ("not supported", with its line), and the graph's manifest.json has warnings: [] (T0996). The graph passes on every warning and error which reading, preprocessing and options give; compare the list of check with that of the manifest over tests/compile and testdata in one test. FDCLEAR refused as an option (T0959, point 3) is the same gap on the side of options.

## Cases

Scope since 06:56: reading and preprocessing only (refused options: T0959). All rows: `analyze --project`, manifest.json and standard error against `check --json --project`.

| Id | Situation | Expected |
| --- | --- | --- |
| GRF-056 | A source which cannot be parsed (now: `errors: []`, `warnings: []`, not a word) | `errors` says so, the parser's error (`check.syntax.error`, severity error) with its place in `warnings`, `incomplete: true`, the programs before the place; the run goes on, status 0 |
| GRF-063 | A line which the reader does not support (x"00" in column 8, GUID-4B78F3D5) | `check.syntax.warning` with the text of check, the file only |
| GRF-064 | A message on a token, in a copybook too | the same `position` as check: line, column, end, `copy` with the COPY statement |
| GRF-065 | `strict = true`, a word which the dialect does not have | `check.dialect.strict`, severity error; the graph is there |
| GRF-066 | A point accepted while the source is read or analysed | kind `unspecified` with its code, once, not left for the next file of the thread |
| GRF-067 | `[copybooks] expand = false` | the same messages as check, which reads with the same parser |
| GRF-068 | `--base`, unchanged unit | keeps errors and warnings; not told again |
| GRF-069 | Bytes which are no character | stay in `bad_bytes` only, not twice |
| GRF-071 | `--base`, a source which cannot be parsed any more, or is refused | programs which only the base has stay with their calls, named in `kept`; `changes.json` has `incomplete`, no removal |
| GRF-072 | `--base`, such a program is in another unit now | moved: that of the other unit, not kept |
| GRF-073 | `--base`, the source is corrected | whole again, no `incomplete`, no `kept` |
| GRF-070 | Every program of tests/compile and of testdata, in the dialect of its .args | the list of the manifest equals that of check for reading and preprocessing |

## Log

- 2026-12-29: refused options left to T0959. Found: a source which cannot be parsed is in the manifest without an error (the tree of a part is taken as the whole).

- Written, not built and not tested, uncommitted; copy: /tmp/claude-1000/s/124976812947/scratchpad/t0999/t0999.patch.
- analyze reads with the parser of check, also with expand = false (the plain grammar parser does not have all its messages).
- With a machine: cargo check --tests; -p cobaltite-parser, -p cobaltite-backend, -p cobaltite-graph; CLI graph_warnings, graph, line_endings, bad_bytes, project, json, with_data; -p cobaltite-rules --test manual_pages; design_cases; docs_contents; commit; precheck.

- Decisions of the PM: the programs before the place stay, with `incomplete: true`; FORMAT 22 once for T0879, T0959, T0999. Written (UnitState::keep_from in analyze.rs), not built, not tested; the patch copy is current. Order of the machine: T0976 (3), T0996 (11), T0999 (16). Also run `cargo test -p cobaltite-cli --bin cobaltite analyze`.

- Review 1 answered: `cut: true` on the Program and `cut` in the unit (`cut_programs` in cobaltite-graph, `Source::is_broken`): the last program read and the last one in it, without END PROGRAM. `keep_from` takes out a cut program which the base has whole and keeps that of the base. FORMAT 23. New rows GRF-074 to 078, 4 new tests in graph_warnings.rs (11). Not built, not tested.
- Patch for the join: ~/.cobaltite/patches/batch294/t0999.patch, on koopa-rs-join-graph-294 as it was at 09:10 (6392beb6e with its staged changes); if that tree has moved: `git apply --3way`, then t0999-settle.py beside it; `git apply --check` passes there.
- 2026-12-29 12:48 PM: closed, in main with 205c9d0c9.

## Time

- 2026-12-29 06:56 to 07:07, 11 min; waits for a machine
- 2026-12-29 07:06 to 07:09, decisions of the PM
- 2026-12-29 08:48 to 08:58, review 1

## Result

## Notes for others
- FORMAT is 23 now, with the patch for the join. Before: At the merge with T0879: the section "A graph written by an older version" of docs/ai/graph-export/README.md (en, zh, ja) is at the same place with the same heading, keep the rows of both; the comment and the list of old_base_format_is_refused in tests/graph.rs too. T0959 has 22 without rows in that table.
- T0959 changes crates/cobaltite-graph/src/lib.rs too, at another place (program()).
- 2026-12-29 06:56 pm: refused options are done in T0959 (refused_options of each Program in the manifest, uncommitted). T0999 does the warnings of reading and preprocessing only, and follows that form.

## Decisions (pm, 2026-12-29 07:06)
1. A source that cannot be parsed keeps the programs before the bad place in the graph, with the error and `incomplete: true` at the unit: a reader of the graph sees what is known and that it is not all. 2. FORMAT is 22 once for T0879, T0959 and T0999; the first one merged raises it, the text for 22 names all three.

## Review 1

Return, points 4 and 5 and the notes on format 23 and conflicts: text in `tasks/T0914-call-argument-way-into-sub.md`, last review.
