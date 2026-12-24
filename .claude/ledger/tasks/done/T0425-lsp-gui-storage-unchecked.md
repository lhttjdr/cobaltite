---
id: T0425
title: "LSP hover and GUI inspector show layouts at versions whose storage rules are unchecked"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 16
progress: 100
state: merged
worktree: ../koopa-rs-t0425-lsp-gui-storage-unchecked
branch: t0425-lsp-gui-storage-unchecked
depends: T0415
claims: apps/cobaltite-lsp/src/analysis.rs, apps/cobaltite-gui/src/inspector.ts, apps/cobaltite-gui/src/fileview.ts, apps/cobaltite-gui/src/api.ts, crates/cobaltite-api/src/types.rs (Semantics), crates/cobaltite-backend/src/lib.rs, crates/cobaltite-backend/src/semantics.rs, crates/cobaltite-backend/tests/backend.rs, apps/cobaltite-lsp/tests/server.rs, docs/todo.md, docs/{,zh/,ja/}dialects/dialect-versions.md
updated: 2026-12-25 06:27
commits: [c61865725]
---

## Brief

After T0415, the CLI refuses layouts at versions not in cobaltite_rules::STORAGE_CHECKED and `check` warns (check.dialect.storage-unchecked). The LSP hover (apps/cobaltite-lsp/src/analysis.rs:338) and the GUI inspector (apps/cobaltite-gui/src/inspector.ts:217) still show layouts from the dialect's rules there. Mark or withhold them the same way, with tests; remove the todo.md item T0415 added.

## Time

- 2026-12-25 05:05 → 05:13 runtime-engineer (8 min)
- 2026-12-25 06:19 → 06:27 runtime-engineer (8 min)

## Log

- 2026-12-25 pm: created from T0415 re-review must-fix 3.
- 2026-12-25 05:06 runtime-engineer: start. Layouts reach the LSP via CobaltiteBackend::names (DefinitionInfo.layout) and the GUI via Backend::semantics_with (layouts rows, inspector bytes() and the fileview layout table). Fixed at the source: claims widened to the backend, api Semantics, GUI api/fileview, the two test files, docs (no other running task claims them).
- 2026-12-25 05:11 code done, uncommitted (rule: commit only green). backend lib.rs withhold_storage(): where cobaltite_project::storage_unknown(settings) is Some, names() and semantics_with() clear DefinitionInfo.layout and LayoutRow offset/size/moves/assumed (names, clauses, rows stay) and add one warning without place ("<why> Offsets and lengths of data items are not shown."); new Semantics.storage_unknown (serde default). LSP: Analysis.storage, hover on item kinds says "Offset and length not shown: <why>"; the warning becomes a file diagnostic. GUI: inspector bytes() and fileview layout table show the reason. Tests: backend storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q, lsp hover_withholds_layouts_where_the_storage_rules_are_not_known_hrlhlhpdf40q (MF:3.0 vs MF:11.0). Docs: todo.md item removed; dialect-versions en/zh/ja. Progress 70% (code+docs done; build, tests, tsc, check, commit left).
- 2026-12-25 05:13 waiting for box. To run: ec2.sh t0425-lsp-gui-storage-unchecked "cargo check --locked --workspace --tests; cargo test --locked --no-fail-fast -p cobaltite-backend --test backend storage_rules semantics_of; cargo test --locked --no-fail-fast -p cobaltite-lsp --test server hover; cd apps/cobaltite-gui && . ~/standard-85/w/gui/env.sh && npm ci && ./node_modules/.bin/tsc --noEmit". Remaining about 0.3 h.
- 2026-12-25 06:26 EC2: cargo check --workspace --tests 0 warnings/errors; cobaltite-backend + cobaltite-api all binaries green (11 result lines, 55 tests); lsp --test server 23/23 incl. the new hover test; tsc --noEmit ok. Commit c61865725. target/tmp removed. State review.

- 2026-12-25 06:40 reviewer: PASS for c61865725 (git diff origin/main...c61865725, 13 files). Checked: names() and semantics_with() clear DefinitionInfo.layout and LayoutRow offset/size/moves/assumed; no other LSP/GUI consumer of offsets (FileIndex has no sizes; dataview/flowview none); LSP hover kinds in HAS_STORAGE match describe(); one warning per file via names().messages; MF:11.0 path untouched (storage_unknown None, tests pin offset 3 length 2 and no warning); TS storage_unknown?: string|null matches Option<String> (serde default, no skip); fileview hint not duplicated (replaceChildren then prepend). Tests name HRLHLHPDF40Q at MF:3.0 and MF:11.0; dialect-versions en/zh/ja consistent, CJK spacing ok; todo item removed; no compatibility-table change needed (display only). Doubts, not blocking: GUI changes have no automated test (no GUI test harness; the backend field is tested); graph export is T0436.

## Result

c61865725 on t0425-lsp-gui-storage-unchecked. Where cobaltite_project::storage_unknown gives a reason, the backend (names, semantics_with) withholds offsets and lengths and warns once; Semantics.storage_unknown carries the reason; LSP hover, GUI inspector and layout table say why. Tests: backend storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q, lsp hover_withholds_layouts_where_the_storage_rules_are_not_known_hrlhlhpdf40q (MF:3.0 vs MF:11.0). Docs: todo item removed, dialect-versions en/zh/ja. Open: graph export still writes offsets at such versions (Notes for others).

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
- 2026-12-25 05:13 runtime-engineer: open gap outside this task: the graph export (CobaltiteBackend::graph, cobaltite_graph data.rs "offset") still writes offsets at versions whose storage rules are not known; the indexer (priority 1) reads them. Suggest a task.
- 2026-12-25 05:13 pm: waiting for box (code done, uncommitted; EC2 command in the 05:13 line). Graph export gap -> T0436 (high, indexer).
- 2026-12-25 06:28 pm: c61865725 checked; review dispatched. Graph export gap is T0436.
- 2026-12-25 06:30 pm: review passed; ready-to-merge.
- 2026-12-25 06:43 pm: merged in batch 248 (main f863807b4), moved to done.
