---
id: T0697
title: Rules as data - new names of the Micro Focus versions (step 2)
state: blocked
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 0
progress: 50
depends: [T0689]
updated: 2026-12-26 18:56
---

## Brief

MF:2.3U2 becomes MF:VC-2.3-U2 and so on (section 5): by a script, alone, right after a batch is merged and before new worktrees are made. No aliases. Design: tasks/done/T0688-rules-as-data-design.md.

## Time

## Log

- 2026-12-26 17:27 pm: created from the design; the user agreed to it.
- 2026-12-26 17:53 runtime-engineer: script written: tools/rename-mf-versions.js, in the worktree and patch of T0689 (time counted there). NOT run on the branch. Tried on a copy in the scratchpad: 287 files, 3212 lines, no problem reported, `--check` clean after it. The result was not compiled. Blocked until T0689 is proved and merged.
- 2026-12-26 18:16 runtime-engineer: review points done (time counted under T0689). NOT run on the branch, nothing compiled. On a fresh copy of the worktree with all patches of T0689: 291 files, 3229 lines, ends with 0; a second --write changes nothing and ends with 0; --check ends with 0; with one line made unknown, --write reports the problem, writes nothing and ends with 1.
  - detect.rs: "from LEVEL-13 on", "VC-2.1 to VC-5.0" instead of "MFLEVEL ...". Tests for the text of today, which the script changes with it: versions_are_named in detect.rs, tests/detect.rs of the CLI.
  - Bare names in prose next to `MF:18` (diagrams.md en, zh, ja; project tests.rs; interp micro_focus_dbcs.rs) are changed too.
  - Tokenizer of .kg files (bash_style_tokens, cobaltite-core separation.rs), by reading: `VC-2.3-U2` is NOT one word. It is `VC-`, `2`, `.`, `3`, `-`, `U`, `2`. The rule `word` of the kg grammar joins `VC-2` and stops at the point, so `version` needs the edit of grammar.rs, which the script makes; with it the whole name is read. Test with the real tokenizer: marks_name_a_whole_product (kg tests/smoke.rs), whose names the script changes, so it proves this after the rename.

- 2026-12-26 18:56 runtime-engineer: script committed as 14e0a0f49 in t0689-rules-data (time counted under T0689). Not run on the branch. On a copy of d65caeefe --write and --check end with 0 (292 files, 3231 lines). The renamed code was not compiled.

## Result

How to run it (after the merge of T0689, before new worktrees):
1. `node tools/rename-mf-versions.js` tells what it would do, `--diff` shows each line. It must report no "problem": another task may have changed a line it needs.
2. `node tools/rename-mf-versions.js --write`, once.
3. `node tools/rename-mf-versions.js --check` must end with 0. Read its "look at" lines: only `words =` of MF.toml, the second column of the table in dialects.rs, the book versions of diagrams.rs and "SX5.1" may be there.
4. EC2: `COBALTITE_GOLDEN=full cargo test --locked -p cobaltite-rules --lib options::dump` must pass without writing the hashes, as they do not have the names; then the workspace tests, golden full, and the diagram overview with COBALTITE_WRITE_OVERVIEW=1.
5. Delete the script in the same commit.

It also changes code which knew the form of the names: hyphens in marks of the kg grammar (`MF<VC-2.3-U1`), "level 18" in the text of UDI007, the title of levels without a product, and "Micro Focus level X" to "Micro Focus X" in the refusal of functions (functions.rs), so that text changes.

It leaves alone: reference/, testdata/, vendor/, .claude/; file names of words/mf and `words =`; titles of products and manuals, page IDs; book versions of the diagram specs (`@2.1-2.2U2`, `versions:`); tools/mf-manuals; versions of Oracle, IBM, ISO, Fujitsu; levels in marks (`MF>=19`); prose such as "2.3 Update 2"; names which never were (`MF:2.4`, `MF:25`). `MF:<old>` inside docs/evidence is changed too, as it is our option and no quotation.

## Notes for others

- `syntax` of a rule file is checked by T0689-syntax-check.patch (T0689), so an old name there is an error which lists the valid ones. Merge that before the rename.

## Review

- 2026-12-26 18:20 reviewer: script **PASS** (read and tried on a scratch copy, result not compiled); details in T0689, "## Review". Whether `.kg` marks take the hyphens is shown only by marks_name_a_whole_product after the rename.
