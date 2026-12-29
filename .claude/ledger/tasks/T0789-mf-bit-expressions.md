---
id: T0789
title: Micro Focus - USAGE BIT at level 14, part 3: boolean expressions, COMPUTE, EVALUATE, INSPECT, functions
short: USAGE BIT 其余部分
state: review
priority: high
owner: java-engineer
size: M
estimate_h: 2.0
progress: 85
depends: [T0788]
claims: []
commits: []
---

## Brief

Part 3 of the split in the Result of T0774.

Worktree /home/demo/Workspaces/koopa-rs-t0789-mf-bit-expressions, branch t0789-mf-bit-expressions on 569d9b11d. First, as a commit of its own: the two boolean functions from level 14 (STF-370 to 376 of 65213ccc4).

## Cases

- `design/cases/mf-boolean-items.tsv`: STF-370 to 376, 379, 382, 386; BIT-001 to BIT-016.
- `design/cases/strings-functions.tsv` with `apps/cobaltite-cli/tests/strings_cases.txt` (three ways): STF-377, 378, 380, 381, 383, 384, 385, 387 to 396. STF-377 and 383 have a bit item: compiled and Java refuse.

## Time

- 2026-12-29 11:41 → 12:09 java-engineer (11:43 to 11:46 for T0994)

## Log

- 2026-12-27 03:11 pm: created from the report of T0781 and T0774.
- 2026-12-29 12:09 java-engineer: code, tests, docs written; not compiled (no machine today). Blocked on a pool machine.

## Result

Nothing compiled, nothing committed. Worktree uncommitted on 569d9b11d; the same tree as two patches in /home/demo/.cobaltite/patches/batch294/:
1. t0789-1-function-levels-on-569d9b11d.patch: the first commit (levels of the two boolean functions).
2. t0789-2-boolean-expressions-on-1.patch: expressions, COMPUTE, conditions, EVALUATE, both functions, points UDT070 and UDT071, docs.

Run: `bash /home/demo/.cobaltite/scratch-moved/t0789.sh <machine>`. Its second step writes crates/cobaltite-java/src/Unspecified.java and the diagram overview: copy them back before the rest. Patch 1 is to be compiled and tested alone too (`-p cobaltite-interp --test programs --test micro_focus_dbcs`, `-p cobaltite-rules --test design_cases`) before it is committed. Then precheck.sh on the committed branch.

INSPECT of a bit item is refused with its page (needs USAGE DISPLAY, HRLHLHPDF90C). Bit items in Java are T0790, compiled T0804.

## Notes for others
- 2026-12-27 pm: add the test missing from T0788: BINLIT"BOOLEAN" inside a program without PICTURE 1 (literal before it a number, after it boolean).
- 2026-12-29 java-engineer: the BINLIT test is written (BIT-016). STF-370 to 387 also stand in design/cases/rules-to-code.tsv of 65213ccc4: drop them there at the merge. The web search for UDT070 and UDT071 is not complete: Bing without a browser gave nothing, DuckDuckGo a captcha, Google and Yahoo! JAPAN not asked.
