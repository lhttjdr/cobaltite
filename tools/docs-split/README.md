# docs-split

Splits the big docs by heading and moves all docs into chapter folders, in English, Chinese and Japanese alike, and rewrites every link and path that cites them. It is re-runnable: run it on any checkout and it does the whole split or nothing. Step 1 of ledger task T0127. The split was run on 2026-12-24 (T0343, from main b71d490f8).

- `split.mjs`: the tool (Node 18 or later, no packages, no network).
- `map.json`: the plan, which says which file goes where and which heading goes to which part.
- `map.lock.json`: written by the run that does the split. It holds the old-to-new maps, so later runs can rewrite links that still use old paths (for example, from a branch merged after the split).

## Use

```
node tools/docs-split/split.mjs            # dry run: plan, rewrite in memory, check, report
node tools/docs-split/split.mjs --write    # do it
node tools/docs-split/split.mjs --check    # only check links and anchors of the checkout
```

- `--root DIR` works on another checkout; `--report FILE` writes the full report as JSON; `--quiet`.
- Exit status: 0 done, 1 refused (nothing written), 2 the run would break a link that worked before.
- Running it twice is safe. On a split checkout it finds every step done, rewrites only old references (with `map.lock.json`), and changes nothing else.

## Target layout

These are the chapters of `docs/README.md` (T0125), one folder each. The same tree is used under `docs/zh/` and `docs/ja/`.

| Folder | Files |
| --- | --- |
| `start/` | architecture.md, architecture.svg, pipeline.svg |
| `using/` | gui-features.md, formatter.md, lint.md, json.md, `input/` (split) |
| `ai/` | ai-loop.md, ai-loop.svg, corpus.md, `graph-export/` (split) |
| `execution/` | semantic-rules.md, cics.md, cics-tasks.svg, dli.md, communication.md, precompilers.md, precompilers.svg, mfunit.md, coverage.md, performance.md |
| `translation/` | java.md, native.md |
| `dialects/` | dialect-versions.md, dialect-history.md, gnucobol-layout.md, typedef.md, syntax-diagrams.md and `syntax-diagrams/` (generated), `compatibility/` and `compatibility-notes/` (split, with mf-item7.tsv) |
| `evidence/` | evidence.md (split) |
| (stays) | `docs/README.md` (table of contents), the to-do file of that time (deleted in T0578 on 2026-12-25: open work is kept in the work ledger), `docs/unspecified-behaviour.md` and `unspecified-inventory.tsv` (added after the plan; chapter 7 of the contents, and `manual_pages` skips the `evidence/` folder) |

The README translations are moved as well (T0125, Notes). Today `docs/zh/README.md` and `docs/ja/README.md` hold the translated root README with the table of contents at the end. After the split:

- the translations are `README.zh.md` and `README.ja.md`, next to `README.md`;
- `docs/zh/README.md` and `docs/ja/README.md` hold only the table of contents, its heading promoted to the title. `#文档目录` and `#文書の目次` still resolve.

## Splits

Each split document becomes a folder. Its `README.md` (the index) keeps the opening part of the document and every section that no part claims. Where a claimed section stood, a list of links to its part is left in its place.

| Old | Index keeps | Parts (lines in the scratch run, en / zh / ja) |
| --- | --- | --- |
| compatibility.md (5476) | intro, Dialects and versions (all version tables, Pro*COBOL included), Features, Translating to Java, Compiling programs, What it was compared with, Platforms: 887 | sources.md 356 / 208 / 208; execution.md 1108 / 690 / 690; screens.md 232 / 141 / 141 (the screens of Micro Focus and GnuCOBOL, split from execution.md in T0343, which had grown to 1332 lines); national-dbcs.md 609 / 311 / 311; oo-micro-focus.md 1050 / 1048 / 1048; options.md 519 / 510 / 510; option-effects.md 926 / 302 / 315 |
| input.md (2936) | intro, encoding, keys, values, parameters, CICS, IMS, OpenTP1, calls, messages, finding dynamic SQL, MF directives: 543 | sql.md 887; sqlca.md 165; procobol-options.md 196; databases.md 462; interpreters.md 420; openesql.md 295 |
| compatibility-notes.md (1530) | intro, notes 2, 6, 21 to 24: 227 | diagrams.md 669 (MF, IBM, RM, Hitachi, ACU); strict-mode.md 238 (notes 4, 5); procobol.md 423 (notes 17, 18, 19) |
| evidence.md (2901) | intro and records not matched below: 464 | sql.md 471 (Pro*COBOL, OpenESQL, COBSQL, T-SQL); plsql.md 818; cics-mq.md 429 (CICS, IMS, IBM MQ); micro-focus.md 745 |
| graph-export.md (1329) | intro to "Unknown" (the format): 509 | units.md 256; arcadedb.md 220; speed.md 370 (with Tests and What it is built from) |

No file is over 1200 lines. The longest are compatibility/execution.md (1108) and oo-micro-focus.md (1050) (T0343 run).

### How headings are claimed

- A claim names an English heading by its text. If the text is not unique, use `Parent > Child`. A claim can also be a pattern: `{"match": regex, "level": n}`.
- A heading belongs to the part that claims it or its nearest claimed ancestor. Otherwise it stays in the index.
- A heading claimed by text is claimed once; two parts claiming it is refused. A pattern takes only headings that no part before it took, so the order of parts in `map.json` matters (evidence: `sql.md` before `micro-focus.md`, so "Micro Focus: COBSQL…" goes to sql.md).
- New sections added by tasks before the split go with their parent, or match the evidence patterns by their prefix. The report lists the level-2 sections left in each index.
- Heading levels are shifted. A part with one claim gets that heading as its title (`#`). A part with several claims gets the title from `map.json` (written in all three languages) and its sections at `##`.
- Each part opens with the language line, the translation notice (zh and ja) and a "Part of [index] / Related: [all docs]" line, as in T0125.
- Evidence parts leave one link per part in the index, not one per record (`"stub": "part"`).

### Chinese and Japanese follow English

- Chinese and Japanese headings are paired with English ones, first by the `<a id>` above them (the same in every language), then in order between paired headings. The Japanese evidence.md has records in another order, so pairing by order alone would be wrong.
- The tool refuses to run if a translation lacks a heading, has an extra one, or the pairs do not nest alike. The message names the heading. So a task that added an English section without its translation stops the split until the translation is added.
- Claims are made in English and carried over through the pairs, so the same sections go to the same parts in all three languages.

## What is rewritten

- **Markdown links**, in every `.md` of the repository (inline, images, reference definitions, `href=`/`src=`). Each link is resolved from where its line was, mapped, and written relative to where the line is now. Pure `#anchor` links in a split document become `part.md#anchor` when the anchor went to another part.
- **Anchors.** Old anchors are mapped to new ones: GitHub slugs, recomputed per new file because numbering of repeated headings restarts, and explicit `<a id>`, which keep their id. An anchor that does not exist in the old document is reported and pointed at the index.
- **Paths in text** (code, comments, strings, TOML, TSV, specs, `.claude/rules`, `.claude/agents`, inline code in docs): `docs/<old>` with or without `../` and `#anchor`.
- **Locators after a path or bare name.** The part is found from `#anchor`, `, some-id`, `, "Heading"`, `("Heading")`, `, Heading`, `, Note N` and `"Heading" in docs/…`, also when the locator goes on in the next comment line.
- **Bare names** of split documents (`evidence.md, mf-dollar-column`). With a locator they become `docs/<part>`. Without one:
  - outside Markdown they become the path of the index;
  - in Markdown they are left as names (mostly link text) and listed in the report.
- **Hints.** In `crates/cobaltite-plsql/`, `evidence.md` and `input.md` without a section mean `evidence/plsql.md` and `input/interpreters.md`.
- **COBOL sources.** A rewritten line may not grow past column 72. The tool uses the shorter folder form (`docs/evidence/`) if that fits; otherwise the line stays as it was and is reported. In the scratch run this left one line: `apps/cobaltite-cli/tests/oracle/toomany.cbl:6`, a bare `input.md`.
- **Line endings and BOMs** are kept per file.
- **Not touched:** `reference/`, `vendor/`, `target/`, `node_modules/`, `.claude/ledger/`, `testdata/koopa/`, `tools/golden-parser/expected/` (byte-exact golden files), and this folder.

### Code that reads docs

These are exact edits. If the code changed so that an edit no longer applies, the tool refuses and writes nothing.

| File | Edit |
| --- | --- |
| `crates/cobaltite-rules/tests/manual_pages.rs` | `citing_docs` walks `docs/` recursively instead of reading three flat folders. It skips the folders `evidence` and `syntax-diagrams` and the files `syntax-diagrams.md` and the to-do file of that time, and adds `README.zh.md`/`README.ja.md` (which used to be scanned as `docs/{zh,ja}/README.md`). The sanity assert names `dialects/compatibility/README.md` and `using/input/README.md` |
| `crates/cobaltite-lint/tests/lint.rs` | the three `lint.md` paths of `the_docs_have_the_rules` |
| `crates/cobaltite-parser/tests/diagrams.rs` | `Lang::file`/`Lang::dir` through the text rule; `Lang::up` one level deeper; the Markdown links inside the overview strings resolved as Markdown from the overview page. The moved pages are rewritten by the same rules, so `syntax_diagram_overview_is_current` checks the two against each other |

## Rust tests that read docs paths

Run these on EC2 after the split. They read docs files, or assert strings that the rewrite changes.

| Test | What it reads |
| --- | --- |
| `cargo test -p cobaltite-rules --test manual_pages` | every citing doc (patched walk) |
| `cargo test -p cobaltite-rules --test files example_in_the_documentation` | `include_str!` of `docs/execution/semantic-rules.md` |
| `cargo test -p cobaltite-lint --test lint the_docs_have_the_rules` | `docs/{,zh/,ja/}using/lint.md` |
| `cargo test -p cobaltite-cli --test json ids_in_the_docs` | `docs/{,zh/,ja/}using/json.md` |
| `cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview_is_current` | the generated overview at its new place |
| `cargo test -p cobaltite-rules --test docs_contents` | every doc is in the contents of `docs/{,zh/,ja/}README.md` (a part through its index), every entry exists, the three languages list the same docs, every doc opens with a Related line (T0343) |
| `cargo test -p cobaltite-rules --test unspecified_cics` | the `searched` paths of `unspecified/cics.toml`, now `docs/evidence/cics-mq.md#cics-…` |
| `cargo test -p cobaltite-cli --test input dynamic_sql` | the message `see docs/using/input/README.md.` (also changed in `apps/cobaltite-cli/src/sql.rs`) |

Messages in many crates change together with the tests that assert them, for example the undefined-READ message of `cobaltite-runtime` and its copies in `cobaltite-interp/tests/{gnucobol,options}.rs`, and the `cobaltite-plsql` refusals. The split touches non-doc files in 20 crates and 3 apps, so the split step runs the full workspace test (`--no-fail-fast --locked`) and `cargo check --locked --workspace --tests`. No grammar or core logic changes, so golden full is not needed.

## Doing the split (quiet window after a batch merge)

1. On a fresh branch from main: `node tools/docs-split/split.mjs`. Read the report: what is refused, unclaimed sections, unresolved anchors, `check: … 0 new`.
2. If a translation does not follow its English, fix the translation (or give both the same `<a id>`) and run again.
3. `node tools/docs-split/split.mjs --write`, then run it once more: it must report `0 written or changed`.
4. Commit the moved docs, the rewritten files and `map.lock.json` in one commit. `git diff -M --stat` shows the moves as renames.
5. EC2: the tests above, then the full workspace test.
6. Later steps of T0127: retire the to-do file (deleted in T0578, 2026-12-25; the code patch of `manual_pages.rs` was then taken out of `split.mjs`, so a run leaves that file as it is). Done in T0343: the contents and Related-line test (`cobaltite-rules --test docs_contents`) and the Related line of `syntax-diagrams.md`, written by `diagrams.rs`.

Branches merged after the split: run `node tools/docs-split/split.mjs --write` after the merge. The lock rewrites any old paths and anchors they added. A branch that edited an old document is a modify/delete conflict. The tool refuses while an old file and its new files both exist. Port such edits by hand into the parts.

## Scratch run (2026-12-23, main b8b919888)

- 83 steps (23 moves × 3 languages, 7 assets, 5 splits, 2 README translations).
- 424 files written or changed, 109 deleted.
- 11811 link URLs rewritten (most in the moved syntax-diagram pages) and 713 path mentions.
- 6 code edits.
- Link check: 14 broken before, 14 after, 0 new. The 14 are on main today:
  - `docs/{zh,ja}/compatibility.md`: `../reference/README.md` twice and the link to the to-do file, which should be `../../reference/README.md` and one folder up;
  - `docs/{zh,ja}/communication.md:250`, `precompilers.md:77` and `input.md:253`: English anchors on Chinese and Japanese pages;
  - `apps/cobaltite-cli/src/reading.rs:2` (`docs/project.md`) and `crates/cobaltite-project/src/cache.rs:297` (`docs/rules.md`): files that do not exist.
- Second run: 0 written or changed (idempotent).
- Content check: every non-empty line of the 15 old documents is found in their parts, apart from rewritten links and paths.
- Late references, added after the split and rewritten through the lock: tested.
- A refusal when a translation lacks a new English heading: tested.
