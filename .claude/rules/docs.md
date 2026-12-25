# Docs

## Three languages

- English is authoritative; every change goes to `docs/zh` and `docs/ja` in the same commit.
- Chinese and Japanese: a half-width space between CJK text and Latin letters, digits or inline code (`Micro Focus の画面`, `Micro Focus 的屏幕`), none next to full-width punctuation. Readability first. This also applies to replies to the user.
- No line wraps inside CJK paragraphs (GitHub shows the break as a space).

## Structure

- Each paragraph: a conclusion in one or two sentences first; evidence, cases, versions and "searched but not found" as lists; one topic per paragraph.
- No run-on lines packed with page IDs and paths. Long search records (URLs, mirrors, 404s, dates) go to `docs/evidence/README.md`, linked from the note.
- Directive measurements in tables or lists.
- Apply this to paragraphs you add or change. Do not reflow other people's paragraphs in your commit.

## Keeping docs current

- Open work lives only in the ledger (`.claude/ledger/tasks/`), never in a list in the docs. `docs/todo.md` is abolished and being deleted (user 2026-12-25, T0578/T0579): do not add to it, and do not cite it; cite the ledger task id (`T0464`) or the doc that holds the conclusion. An open item you find goes into your report under Open / Notes for others; the PM makes it a task.
- A handled point (done, or researched and decided) moves its conclusion and what was searched into the proper doc (Pro*COBOL in the folder `docs/using/input/`, MF rules in `MF-run.toml` and `docs/execution/semantic-rules.md`, …).
- The version tables of `docs/dialects/compatibility/README.md`, Pro*COBOL rows included, are updated in the same commit as any change of support or any manual added to `reference/`. Each cell needs a source; unsure stays ◐ with a reason, never inflated to ✔.
- A change to a diagram spec or list under `crates/cobaltite-parser/tests/diagrams` regenerates the overview: on EC2 `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`, then copy `docs/{,zh/,ja/}dialects/syntax-diagrams{.md,/}` back. Do this after merging main too. Diffs that are only LF/CRLF are noise: check `git diff --stat`.
