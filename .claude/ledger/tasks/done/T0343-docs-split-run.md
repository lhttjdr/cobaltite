---
id: T0343
title: "Docs phase 2: run tools/docs-split in a quiet window, fix tests, add the table-of-contents test"
owner: docs-writer
priority: high
size: M
estimate_h: 2.0
actual_min: 47
progress: 100
started: 2026-12-24 22:48
finished: 2026-12-24 23:15
state: merged
worktree: ../koopa-rs-t0343-docs-split
branch: t0343-docs-split
depends: [T0127]
claims: [docs/**, README*.md, tests that read docs paths, message strings that cite docs]
commits: [a2b47c659, 2076c731b]
evidence: T0127 Result; tools/docs-split/README.md (6-step procedure, test list)
updated: 2026-12-24 23:48
---

## Brief

Run the split from tools/docs-split/README.md on main when no open branch edits docs (quiet window chosen by the PM), then the listed EC2 tests plus the full workspace test and check; add the T0125 test (every doc in the table of contents, every doc opening with a Related line). Branches opened before the split must run `split.mjs --write` (map.lock.json) before merging.

## Time
- 2026-12-24 22:48 → 22:59 docs-writer (11 min)
- 2026-12-24 23:01 → 23:15 docs-writer (14 min)
- 2026-12-24 23:16 → 23:26 reviewer (10 min)
- 2026-12-24 23:28 → 23:34 docs-writer (6 min)
- 2026-12-24 23:43 → 23:48 docs-writer (6 min)

## Log

- 2026-12-23 pm: created from T0127 step 1.
- 2026-12-24 22:48 docs-writer: started; read brief, T0127 Result, tools/docs-split/README.md; dry run: 8 new broken links to fix.
- 2026-12-24 22:59 docs-writer: fixed before the split: zh/ja evidence.md English anchors (#options-in-the-source, #the-screen-of-micro-focus -> zh/ja slugs); unspecified-behaviour.md example anchor #cics-read-update-twice (none) -> #cics-and-dli-points-no-manual-settles (en/zh/ja).
- 2026-12-24 22:59 docs-writer: map.json: new part dialects/compatibility/screens.md (The screen of MF + GnuCOBOL) because execution.md had grown to 1332 lines; now 1108 (max file 1108).
- 2026-12-24 22:59 docs-writer: split.mjs --write: 83 steps, 460 files written/changed, 109 deleted, 12044 link URLs, 1242 path mentions, 6 code patches; second run 0 changed (idempotent).
- 2026-12-24 22:59 docs-writer: fixed after: unspecified_cics.rs prefix -> docs/evidence/cics-mq.md#cics-; 7 locators the tool sent to an index but whose section is in a part (points of EXEC SQL, T0289 -> evidence/sql.md; IBM MQ structures -> cics-mq.md; storingObjects, Filename -> micro-focus.md; Checked on 2026-12-19 -> compatibility/execution.md; PERFORM-TYPE -> option-effects.md) in toml, Unspecified.java, tests, exempt tsv; 2 COBOL comments rewrapped (toomany.cbl, sqltext-other-set.cbl, no line count change); all 13 pre-existing broken links fixed (zh/ja reference/todo paths, zh/ja cics anchors, reading.rs docs/project.md -> using/gui-features.md, cache.rs docs/rules.md -> execution/semantic-rules.md); split.mjs --check: 0 real (1 false positive: the prefix string in unspecified_cics.rs).
- 2026-12-24 22:59 docs-writer: new test crates/cobaltite-rules/tests/docs_contents.rs (3 tests: contents complete + entries exist + en/zh/ja same; Related line; parts via index); Related line added to docs/{zh,ja}/README.md and to the syntax-diagrams overview (diagrams.rs + 3 generated pages edited by hand to match); logic simulated in Node: 0 problems (60/59/59 docs). .claude/rules/docs.md overview copy path; tools/docs-split/README.md status.
- 2026-12-24 22:59 docs-writer: waiting for box. Nothing committed yet (tests first). Progress 70% by brief steps (split+fixes+TOC test done; EC2 tests, commit left). Remaining ~0.7 h incl. EC2.
- 2026-12-24 23:06 docs-writer: box up; EC2: overview regenerated (WRITE_OVERVIEW 1/1), identical to the hand-edited pages (md5, CR stripped); rules manual_pages 3/3, files 16/16, docs_contents 3/3, unspecified_cics/sql/screens 2/2 each; lint the_docs 8/8; cli json 20/20, input 47/47, lint 11/11. git diff -M: 494 files, 0 CRLF-only. Check + full workspace test running.
- 2026-12-24 23:15 docs-writer: check --workspace --tests 0 warnings; full workspace test --no-fail-fast --locked: 251 binaries, 3217 passed, 0 failed. Committed a2b47c659. EC2 tmp/release removed.
- 2026-12-24 23:26 reviewer: review of a2b47c659: MUST-FIX (small). Content: per-language line sets (links normalised, root READMEs included) lose nothing: only-old lines are path-mention rewrites and promoted headings; no new duplicate lines; heading counts equal en/zh/ja in every file. Independent link+anchor check: 0 broken (main had 14). Code locators with #anchor or slug ids all resolve. no disallowed wording. Must-fix (1): locators sent to an index whose section is in a part: 17 `known:` lines in diagrams/mf/GUID-895E0A58*.ebnf and GUID-EE1CD0E2*.ebnf `compatibility-notes/README.md, CONTROL` -> compatibility-notes/diagrams.md:47; diagrams/ibm/lr114a.ebnf:12-17 `..., IBM` -> diagrams.md; unspecified/sql.toml:8 -> evidence/sql.md:569; cli/src/unit_test.rs:13, rules/tests/mf_directives.rs:349, interp/tests/unspecified_markup.rs:86 -> evidence/micro-focus.md; cli/tests/compile.rs:444 -> using/input/sql.md; rules/tests/cobsql.rs:147 COMP5 -> using/input/procobol-options.md:119. Must-fix (2): README.zh.md:13 and README.ja.md:13 still say the contents are at the end of this document (本文末尾 / この文書の最後); README.zh.md:299 and README.ja.md:299 keep an orphan bullet to the contents under the tests section; en README.md:15 has neither. Doubt: .claude/rules/docs.md:17 still says Pro*COBOL conclusions go to `input.md`.

- 2026-12-24 23:33 docs-writer: review fixes in 2076c731b. (1) Locators fixed as the reviewer listed, plus found by a script that checks every `docs/…/README.md, <section>` locator outside docs against the headings and ids of that README: graph.rs:1743 -> graph-export/units.md; diagrams.rs:172/217/256 -> evidence/micro-focus.md, compatibility-notes/diagrams.md (RM/COBOL, ACUCOBOL-GT); diagrams/README.md:44 `a page` and HRLHLHPDF601IMG/GUID-B01D26E1 `the procedure division` (main had compatibility.md, the periods of the procedure division) -> compatibility-notes/diagrams.md. 16 hits left are checked false positives (slug ids, wrapped labels, table rows). (2) README.zh/ja line 13 point to docs/zh|ja/README.md; stray bullet removed. (3) .claude/rules/docs.md: docs/using/input/ and docs/execution/semantic-rules.md. split.mjs --check: 0 broken (it had flagged unspecified_cics.rs:69 `cics-mq.md#cics-`, an assert prefix; split into path and anchor asserts). Diagram changes are only `known:` reasons, which the overview does not print (no overview text matched), so no regeneration made.
- 2026-12-24 23:34 docs-writer: EC2 tests NOT run: box stopped (status `stopped`, ssh timeout); not allowed to start it. Owed: ec2.sh t0343-docs-split `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test docs_contents --test unspecified_cics` and `COBALTITE_WRITE_OVERVIEW=1 cargo test --locked --no-fail-fast -p cobaltite-parser --test diagrams` (then git status docs for overview changes). Changes are comments, strings and one assert (String split_once), so red is unlikely but unproven.
- 2026-12-24 23:48 docs-writer: EC2 tests of 2076c731b (box started 23:41 by PM): manual_pages 3/3, docs_contents 3/3, unspecified_cics 2/2, diagrams 10/10 with COBALTITE_WRITE_OVERVIEW=1; regenerated overview (3 index pages + 21 dialect pages) identical to the committed ones apart from CRLF, so no overview commit. target/tmp removed. Done: progress 100 (all review must-fix items fixed and tested).
## Result
Commit a2b47c659 (branch t0343-docs-split, from main b71d490f8).
- Split run: 83 steps, 460 files written/changed, 109 deleted; idempotent second run. New part dialects/compatibility/screens.md (max file 1108 lines).
- Fixed: 8 links the split would break, 7 locators misrouted to an index, 13 links already broken on main, 2 COBOL comments (col 72).
- New test crates/cobaltite-rules/tests/docs_contents.rs (contents complete, entries exist, en/zh/ja same, Related line, parts via index). Related lines added to docs/{zh,ja}/README.md and the syntax-diagrams overview (diagrams.rs).
- Tests (EC2): WRITE_OVERVIEW regen identical to committed pages; manual_pages 3/3, files 16/16, docs_contents 3/3, unspecified_cics/sql/screens 2/2 each, lint 8/8, cli json 20/20, input 47/47, lint 11/11; check 0 warnings; full workspace 3217/0 (251 binaries). Golden full not run (no grammar/core change).
- Not tested: split.mjs itself has no automated test (scratch runs only).
- Open: docs/unspecified-behaviour.md stays at the docs root (moving into evidence/ would drop it from manual_pages). T0127 later step: retire docs/todo.md. Branches opened before the split must run split.mjs --write after merging main.
- Review fixes 2076c731b: locators sent to a chapter README now name the part with the section (reviewer list + 7 more found by script); README.zh/ja contents line; rules/docs.md path; unspecified_cics assert split. split.mjs --check 0 broken. EC2: manual_pages 3/3, docs_contents 3/3, unspecified_cics 2/2, diagrams 10/10 (WRITE_OVERVIEW, pages unchanged).

## Notes for others
- 2026-12-24 22:47 pm: dispatched (user approved). Write code first; the box is down and the PM starts it once the tasks wait on tests.
- 2026-12-24 23:00 pm: code ready (uncommitted), waiting for box together with T0383; asking user.
- 2026-12-24 23:16 pm: verified a2b47c659 (trailer, clean, 494 files). Review dispatched.
- 2026-12-24 23:28 pm: review must-fix (locators to chapter READMEs, zh/ja root README contents line) sent back to docs-writer.
- 2026-12-24 23:35 pm: 2076c731b verified (fixes); waits for box (user: restart once T0389/T0390 code is ready).
- 2026-12-24 23:49 pm: 2076c731b verified (review items fixed, EC2 tests green); ready-to-merge, batch 239.
- 2026-12-24 23:49 pm: batch 239 dispatched to merge-tester.
- 2026-12-25 00:07 pm: merged in batch 239 (main 6fed997bb, pushed).
