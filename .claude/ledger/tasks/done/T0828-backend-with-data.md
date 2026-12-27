---
id: T0828
title: analyze (indexer), the language server and the desktop application take WITH DATA from the other sources
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.0
actual_min: 33
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0817-check-refusals
branch: t0817-check-refusals
depends: [T0827]
claims: [crates/cobaltite-backend/src/semantics.rs]
commits: [584a6344f, cf6d1123d]
---

## Brief

Report of T0827: crates/cobaltite-backend/src/semantics.rs:28 has no WITH DATA step. See who uses it (language server, desktop), and use what T0827 made for `check`, so that an editor shows the same diagnostics as `check --project`. Tests in the language server. The same holds for `analyze`: data flow of inherited items is missing in the graph of the indexer; the superclass sources must then go into the incremental key.

## Time

- 2026-12-27 13:04 → 13:18 runtime-engineer (14 min)
- 2026-12-27 13:49 → 14:08 runtime-engineer (19 min, on EC2)

## Log

- 2026-12-27 11:57 pm: created from the report of T0827.
- 2026-12-27 13:18 runtime-engineer: code, tests and docs written, nothing compiled; needs EC2. Patch C:/Users/lhttjdr/.cobaltite/patches/T0828.patch on T0827.patch and 91fe02e7a-one-path.patch.
- Decisions: the lookup is in cobaltite-semantics (with_data.rs), which check and the backend share. The data is put in once per parse, not per model; XPath, copies and skipped text use the tree as the file has it. The key of a unit WITH DATA has every source of the project with a class and CLASS-SOURCES=<hash of that set and its settings>: coarse, a change of any class analyses all units WITH DATA again. Graph format 20, as the items of such classes are new.
- Wider than the claim: core (class_headings.rs, trees.rs), semantics, api, project (class_sources.rs, workspace.rs), backend, graph (FORMAT), cli (analyze, index_cache, project, with_data), lsp (projects.rs), gui (project.rs).

- 2026-12-27 14:56 pm: merged with batch 287, main 2e8aa757f.

## Result

Commits 584a6344f (merge of 91fe02e7a) and cf6d1123d.

- Findings of the review: format 20 in graph.rs (a third place too, line 3089); `an_incremental_graph_is_the_full_one_11_3_2_1` compares incremental with full after a change of the class and of its copybook, with an own item named like an inherited one (`~2`).
- Changed after the review: `ClassTrees` compares time and size of what it read, so a class file replaced by an older one is seen without a report of the change (test in backend.rs, `data_of_another_class_hrlhlhooxt02`); no note in the docs is needed. json.md names all causes of `check.objects.inherited-data`.
- Green: workspace check 0 warnings, desktop crate included; core, project, backend, graph, lsp, semantics (44 binaries); cli with_data 11, graph 65, analyze_sources, project, semantics, bad_bytes, line_endings, settings, coverage, check_for, json, unit tests; interp objects; runtime one_path; manual_pages, docs_contents. With the batch: golden full, NIST, full suite. The desktop part is only compiled, no test.
- Measured once, release, --jobs 8, 200 classes of 280 lines (56,000 lines), other work on the box (load 300 to 680, so rough):

| classes WITH DATA | check --project | analyze | memory of analyze |
| --- | --- | --- | --- |
| 0 | 4.9 s | 7.2 s | 0.3 GB |
| 1 | 29.9 s | 33.5 s | 0.8 GB |
| 19 | 39.5 s | 40.6 s | 4.2 GB |
| 199 | 133.2 s | 47.5 s | 4.2 GB |

- Why: the first class WITH DATA parses every source with a class, one after the other, about 25 s here; in analyze each of the 8 workers does so and keeps its own trees; check does all classes WITH DATA on the main thread.

### Review

RETURNED for one confirmed point, test only (reviewer, by reading T0828.patch; nothing compiled or run).

1. Confirmed: `apps/cobaltite-cli/tests/graph.rs` is not in the patch, but `FORMAT` is now 20. Line 105 asserts `manifest["format"]` is 19, and line 1653 (`old_base_format_is_refused`) expects "format 19" in the message: both tests fail. Set them to 20, add 19 to the list of old formats (line 1646) and what format 19 lacked to the comment above (lines 1632-1638).

No other defect found:
- Key: every source which may have a class, and its copybooks, are in `read.files`; the set of these sources and their settings are in `CLASS-SOURCES=`. So a class changed, added (also a second one of the name) or removed gives another key or none. Only units WITH DATA have it.
- Incremental against full: the same path analyses the unit, so they should be equal; no test compares the two outputs.
- Inherited items: file and line of the other class, id under the class which inherits; two of one name get `~k` (`item_ids`). Tested for file, line and id, not for two of one name.
- Units without WITH DATA: `Worker::inherit` returns before it changes anything. Their lines stay; keys and manifest change with the format.
- Format 20: not needed for the keys (they have the hash of the program), but right as a mark that the content changed, as for earlier formats.
- Compiling: no error found by reading; the `Rc` trees stay in their worker, only `Arc<dyn ClassSources>` crosses threads.

Doubts, not blocking:
- The desktop (`set_class_sources` in open, close, refresh) has no test; the language server and the backend have.
- Each worker parses all sources with a class (and those without PROGRAM-ID) once: speed not measured.
- `ClassTrees::is_right_for` goes by file times: in the language server or desktop, a class file replaced by one with an older time is only seen because `refresh` gives new class sources, so only if the change is told.

### Review of class_sources.rs

2026-12-27 cobol-reviewer, cf6d1123d, only class_sources.rs and its test in backend.rs, by reading: **PASS**. Time and size are compared for equality, so an older file, one of another size, one which is gone and one which is new are all seen; the test replaces the class by an older one of the same size, without telling the change. Small gap: the stamps are taken after all was read. A file replaced in place by an older one between its reading and its stamp gets the stamp of the new file, which is before `since`, so what was read of the old one is kept until the next change. Stamps of the job files taken before the reading would close it. Not run: any test.

## Notes for others
- Worth a task (speed): parse only the sources which can have the class. The bytes tell it mostly: a CLASS-ID word and its `IS CLASS "file"` in CLASS-CONTROL; where that is not found in the text, parse as now. Then one or two sources are read instead of all, in check, analyze and the editors.
