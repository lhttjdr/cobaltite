---
id: T0407
title: "Diagnostic line/column after COPY expansion points at the wrong source line"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0407-diag-line-after-copy
branch: t0407-diag-line-after-copy
depends: none
claims: files found during investigation; none yet (state them in the log before editing)
---

## Brief

On a real MF 2.3J program (many COPY members, Shift_JIS), the refusal 'a DBCS item may be compared only with another DBCS item, a group, G".."/N".." or SPACE' was reported at line 1663 col 44 of the main source, but that line is 'PERFORM VARYING ... UNTIL IX-U1 > 9' with no DBCS comparison: the position looks like it is counted in the text after COPY expansion (or after REPLACING), not in the file that holds the statement. Goal: every diagnostic (check/run refusals, semantic errors, JSON output) names the file (main or copybook) and the line/column in that file. Find where positions of expanded text are mapped back (preprocessing / source map in cobaltite-cobol / cobaltite-core, and where cobaltite-ir and semantics take positions for messages); write a test program with COPY members (with and without REPLACING, nested, Shift_JIS bytes before the statement) whose DBCS comparison refusal and an ordinary semantic error must point at the copybook file and line; fix the mapping at its source. Check also that the ambiguity/not-a-number messages carry the right place. Tests on EC2 only (ec2.sh t0407-diag-line-after-copy '<cmd>'); box is up now. Related tests only; if preprocessing/core changes, also COBALTITE_GOLDEN=full golden and -p cobaltite-semantics -p cobaltite-interp. Docs if a JSON field or documented behaviour changes (en/zh/ja). Commit green with the trailer; report in the summary format.

## Time

## Log

- 2026-12-25 pm: created from a user-shown list of 7 failures of Cobaltite on real MF 2.3J + Pro*COBOL programs (screenshot 01:40); dispatched.

## Result

## Notes for others
