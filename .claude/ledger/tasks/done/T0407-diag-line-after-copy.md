---
id: T0407
title: "Diagnostic line/column after COPY expansion points at the wrong source line"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 19
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0407-diag-line-after-copy
branch: t0407-diag-line-after-copy
depends: none
started: 2026-12-25 01:43
finished: 2026-12-25 02:02
commits: [3b9568633]
updated: 2026-12-25 02:02
claims: [crates/cobaltite-ir/src/conditions.rs, apps/cobaltite-cli/tests/copy_positions.rs]
---

## Brief

On a real MF 2.3J program (many COPY members, Shift_JIS), the refusal 'a DBCS item may be compared only with another DBCS item, a group, G".."/N".." or SPACE' was reported at line 1663 col 44 of the main source, but that line is 'PERFORM VARYING ... UNTIL IX-U1 > 9' with no DBCS comparison: the position looks like it is counted in the text after COPY expansion (or after REPLACING), not in the file that holds the statement. Goal: every diagnostic (check/run refusals, semantic errors, JSON output) names the file (main or copybook) and the line/column in that file. Find where positions of expanded text are mapped back (preprocessing / source map in cobaltite-cobol / cobaltite-core, and where cobaltite-ir and semantics take positions for messages); write a test program with COPY members (with and without REPLACING, nested, Shift_JIS bytes before the statement) whose DBCS comparison refusal and an ordinary semantic error must point at the copybook file and line; fix the mapping at its source. Check also that the ambiguity/not-a-number messages carry the right place. Tests on EC2 only (ec2.sh t0407-diag-line-after-copy '<cmd>'); box is up now. Related tests only; if preprocessing/core changes, also COBALTITE_GOLDEN=full golden and -p cobaltite-semantics -p cobaltite-interp. Docs if a JSON field or documented behaviour changes (en/zh/ja). Commit green with the trailer; report in the summary format.

## Time
- 2026-12-25 01:43 → 02:02 runtime-engineer (19 min)

## Log

- 2026-12-25 pm: created from a user-shown list of 7 failures of Cobaltite on real MF 2.3J + Pro*COBOL programs (screenshot 01:40); dispatched.
- 2026-12-25 01:43 runtime-engineer: started; reading preprocessing/source map code.
- 2026-12-25 01:53 runtime-engineer: probes on EC2 (scratch programs, not committed): positions in copybooks, REPLACING, nesting, SJIS, EXEC SQL INCLUDE are right; defect found: an error of a relation inside a combined condition (PERFORM VARYING ... UNTIL IX-U1 > 9 / OR N = X) is told at the start of the whole condition (Reader::simple passes the condition node), which matches the user report. Second finding: sticky line endings miscount a CRLF file with a lone LF line (core, Koopa behaviour; noted, not changed). Claims: crates/cobaltite-ir/src/conditions.rs, apps/cobaltite-cli/tests/copy_positions.rs (new). progress 50 (cause found, fix written; test pending).
- 2026-12-25 02:02 runtime-engineer: fix in Reader::simple (error position = subject of the relation, or object of an abbreviated one); new test apps/cobaltite-cli/tests/copy_positions.rs fails without the fix (PV.cpy:2:52 instead of 3:23, MAIN 15:52, 19:15, 22:15) and passes with it; EC2: check --workspace --tests 0 warnings; -p cobaltite-ir -p cobaltite-interp 46 binaries ok, 0 failed; cli copy_positions 2/2, json 20/20. Commit 3b9568633. progress 100.

- 2026-12-25 02:12 reviewer: PASS (3b9568633, read-only). Fix correct: written = relationSubject node or, for abbreviated and EVALUATE-abbreviated objects, the object node; only errors at the whole-condition position move, errors already at a subnode keep theirs; self.node still goes to compared_with_literals, so has_size_error etc. are unchanged; no message text changed. Class/sign/LIKE/condition-name already use their own node in flatten; NOT before the subject -> told at the subject; parentheses -> inner simple() has its own written. Tests: 4 of the 8 positions (PV 3:23, MAIN 16:23, 20:15, 22:27) fail without the fix; --json COPY chain checked; nothing executes. Nits: (1) map_err on `e.position == whole` is indirect; giving the relation node to errors directly would be clearer (equal in effect now). (2) Same class left: EVALUATE WHEN errors at the start of the WHEN object (`selection`), `unsupported(self.node)` at condition start; EVALUATE-abbreviated subject loses its DBCS flag (`subject.map(|s| (s, false))`, pre-existing). (3) `has` in check_errors_name_the_copybook_and_line accepts only `/` separators (fine on EC2 Linux); that test names no page (position pin, no manual rule).

## Result

Commit 3b9568633 (branch t0407-diag-line-after-copy). Cause: `Reader::simple` (crates/cobaltite-ir/src/conditions.rs) gave a comparison the node of the whole condition, so a refused relation on the second line of an UNTIL/IF was told at the condition start (the user case: PERFORM VARYING ... UNTIL IX-U1 > 9 / OR ...). Now the subject of the relation, or the object of an abbreviated one. COPY mapping itself was right in all probes (copybook file and line, REPLACING, nesting, SJIS comments and id area, EXEC SQL INCLUDE, $IF, no final newline, continuation). Test: apps/cobaltite-cli/tests/copy_positions.rs (run, check, --json with COPY chain). Docs: none (no JSON field or documented behaviour changed). Open: sticky line endings miscount mixed CRLF/LF files (Notes for others). Not covered: cobaltite-java has its own error positions (not checked).

## Notes for others
- PM: a CRLF source with one lone-LF line is counted one line short after that line (probe: error told at 13 for a statement at 14). Cause: sticky line endings of LineSplitter (crates/cobaltite-core/src/sources/line_endings.rs, `are_sticky`, Koopa behaviour): after the first CRLF a lone LF is no line ending, so two lines become one token (it may also merge a comment line with the next line; not verified). Not changed here (core, Koopa cross-checks, golden full); suggest a task: what MF/cobc take as a line end, and whether to make LF always end a line.
- 2026-12-25 02:03 pm: verified 3b9568633; review dispatched. Line-ending defect -> T0411.
- 2026-12-25 02:06 pm: review pass; ready-to-merge (batch 243). Nit 2 (EVALUATE WHEN positions, unsupported(self.node), lost DBCS flag of an EVALUATE-abbreviated subject) -> T0410.
- 2026-12-25 03:06 pm: merged in batch 243, main be5c393f4 (3256 passed, golden 3/3, NIST same, oracle 84, mq 21).
