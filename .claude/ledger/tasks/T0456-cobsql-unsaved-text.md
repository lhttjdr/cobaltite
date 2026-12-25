---
id: T0456
title: "COBSQL: LSP/GUI take P(cobsql) from the editor text, not the saved file (test cobsql_of_unsaved_text)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 13
progress: 100
state: running
worktree: ../koopa-rs-t0456-cobsql-unsaved-text
branch: t0456-cobsql-unsaved-text
depends: 
commits: [848465a39]
updated: 2026-12-25 09:51
finished: 2026-12-25 09:51
started: 2026-12-25 09:38
claims:
---

## Brief

From docs/todo.md (item group 5 in tasks/T0451-todo-cleanup.md Result). COBSQL: LSP/GUI take P(cobsql) from the editor text, not the saved file (test cobsql_of_unsaved_text). Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 09:38 → 2026-12-25 09:51 runtime-engineer (13 min)
- 2026-12-25 09:55 → (open) runtime-engineer

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).

- 2026-12-25 09:50 runtime-engineer: code: cobaltite_rules::cobsql::{leading_sets_of_text, of_text_in} (lines encoded lazily into the file's encoding; unencodable char refused only in a line looked at), Project::settings_of_text, with_cobsql reads the BOM as UTF-8 (program_encoding; disk path fixed too), LSP Projects::settings takes document.text. GUI editor is read-only (EditorState.readOnly) and parses the saved file: unchanged. EC2: -p cobaltite-project cobsql 4/4 passed. progress 50 (code + project tests; LSP test, docs left).
- 2026-12-25 09:51 runtime-engineer: tests green (see Result), committed 848465a39, docs en/zh/ja, todo item removed; ec2.md line removed. progress 100 (all brief steps done). state review.

## Result
Commit 848465a39 on t0456-cobsql-unsaved-text.
- Code: cobaltite_rules::cobsql::{leading_sets_of_text, of_text_in} (lines of the editor text encoded lazily into the file's encoding; a character without bytes, e.g. U+FFFD, refused only in a line of directives that is looked at); Project::settings_of_text; with_cobsql uses program_encoding, so a file with the UTF-8 BOM is read in UTF-8 for the pre-scan (disk path fixed too: it decoded UTF-8 bytes in the project encoding); LSP Projects::settings(root, file, text) gives document.text.
- GUI: unchanged on purpose: its editor is read-only (editor.ts EditorState.readOnly) and parse_file reads the saved file, so saved text = shown text.
- Tests (EC2): cobaltite-project 44/44 (new cobsql_of_unsaved_text: added/removed in editor, never saved, db2 conflict, U+FFFD in/after directives in Shift_JIS, column 72/73 with SJIS vs BOM-UTF-8 on disk and in editor); cobaltite-lsp --test server 24/24 (new cobsql_of_unsaved_text); cobaltite-rules --test cobsql 18/18, --test manual_pages 3/3; cobaltite-interp --test cobsql 17/17; cobaltite-cli --test input cobsql 4/4; cobaltite-backend --test project 16/16; cargo check --workspace --tests: 0 warnings.
- Docs: compatibility README en/zh/ja (settings_for sentence, new LSP sub-bullets, test list); todo.md item removed.

## Notes for others
- 2026-12-25 09:38 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 09:52 pm: 848465a39 verified; review dispatched.
- 2026-12-25 09:55 pm: review must-fix (strict encode of non-directive lines refuses valid files) + 2 doubts sent back.
- 2026-12-25 09:55 runtime-engineer: review return (PM): 1 must-fix (strict encode of every looked-at line), doubts: override encodings, U+FEFF text vs disk.
