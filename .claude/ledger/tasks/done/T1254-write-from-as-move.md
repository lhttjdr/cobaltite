---
id: T1254
title: "WRITE, REWRITE and RELEASE FROM go through the functions of a written MOVE (HOST-NUMMOVE, TRUNC"ACU", check_moved, cut_comp_5)"
short: "Micro Focus：WRITE FROM 与普通 MOVE 不一致"
batch: 307
state: merged
priority: high
size: S
estimate_h: 5
sprint: 306
from_sprint: 304
depends: [T0948]
claims: []
worktree: /home/demo/Workspaces/koopa-rs-t1226-justified
branch: t1226-justified
progress: 100
updated: 2026-12-31 21:00
kind: code
phases: [study, design, code, unit]
---

## Brief

Found by reading in T0948; not tried. Same proof as into_moves.rs: FROM against MOVE and WRITE, for each record, sender and directive, in the three ways.

## Log

- 2026-12-31 21:00 pushed with delivery 307 (main 29a360b0dc).

- 2026-12-30 18:49 task-investigator: study written: studies/T1254.md, points, matrix. FROM leaves out more than the brief says: the table of MOVE (IBM, MF, GC; nothing in check), index, object reference; bits and DBCS literals are refused though valid. New size 5 h in 3 slices. T1226 first (the same line of record_of). Handed in at the gate, 18:52.
- 2026-12-30 19:26 feasibility-checker: Study checked: 17,736 results compiled as run; REWRITE and RELEASE in Java; URR061 with TRUNC"ACU" is one function, cured here. Design: design/files.md, "FROM is the written MOVE of its operand to the record" and "What FROM as a MOVE ... change", move-arithmetic.md, MOVE, step 5; rows 1243 to 1269, 1280 to 1289, 1296. 9d0e0e75b in t1254-from; local-run docs 11 of 11; no program of the new code has run. For the engineer: Second commit: move_one, table, Java, guide page. Third: the mark of the grammar for a literal (golden full). Slice 3 of the study falls out of the first.
- 2026-12-30 20:11 feasibility-checker: design after return 1: Java makes the cut (P25), P26; no kind is refused; a group is not cut (MOVE stopped with 163, FROM would have). New rows 1340 to 1344; WHN rows, WHN-165 and MDN-074 change. studies/T1272.md has the line on move_checked. c747b027d in t1254-from; local-run docs 11 of 11.
- 2026-12-30 21:21 runtime-engineer: PAUSED by the user's wish. Where it stands:
  - T1254 is written, not committed: `git stash` 63f9f14f0449124cdd59a7f7aca761d9ff51fd1c of koopa-rs-t1226-justified; the same as `~/.cobaltite/scratch-moved/T1254/code/all.patch` and in the clone `T1254/t1254-draft`. Check of cobaltite-ir and -java without warnings, docs 11 of 11; cobaltite-cli (from_moves.rs, implicit_moves, file_cases.rs) is NOT checked yet; nothing of it has run.
  - Pool, worktree koopa-rs-t1226-justified at 18a825ebf (clean): unit runs of T1226 and T1230 one after the other by `~/.cobaltite/scratch-moved/T1226/unit/run.sh`, logs `1-short.log` to `6-precheck.log` beside it, each ends with `exit <code>`. Do not change the worktree before 6-precheck.log has its end.
  - Runs 1 and 2 green (FILES-1278 first; all rows of both tasks). Run 3: guide tests green, `every_row_has_its_program` RED: only the order. The table has FILES-1270 to 1332 before FILES-1170, `file_cases.txt` has their programs at its end. Move the programs (mine, 1270 to 1332, and in T1254 1244 to 1344) to the order of the table, correct it before unit is submitted.
  - Next: read these logs, copy them to selfcheck/T1226-logs and T1230-logs, `gate.py submit` unit for both. Then `git stash apply 63f9f14f0`, check cobaltite-cli, commit with `T1254/code/msg`, `gate.py proof T1254 code` (selfcheck/T1254-code.tsv is written), precheck text, submit.
  - Then E3 as a commit of its own: `python3 -I ~/.cobaltite/scratch-moved/T1254/code/e3.py <worktree>` (grammar, FILES-1281, guide), golden full in the pool. The pool commands of T1254 are not in this file yet; Changed-results lines come from that run.
- 2026-12-31 00:00 runtime-engineer: applied stash 63f9f14f0 (conflict in file_cases.txt only; wrote it in table order: FILES-1244a to 1344d before FILES-1170; uppercase names in the sources of the T1254 rows as their --- told words; FILES-1262b expects READ with H and Q). Fixed from_moves test expectations (ISO:1985 uncertain words as MOVE, DISPLAY 'done' UPON CONSOLE for RM, BIT pairs skipped for compiled, USAGE POINTER removed as a FROM record since WRITE R is refused by itself). Fixed Java: an index-name moved to a group writes the bytes of its number (data::index_number, places::is_index_name, texts::text_of), and national characters moved to a number are narrowed (texts::numeric). Commit 912bb4904; check cobaltite-cli and cobaltite-java without warnings; from_moves 4/4 (from-moves.log), rows 57, every_row, guide, evaluate_when, directive green (rows.log), docs 11/11, precheck text ok. micro_focus Java test still red by base Cobol.java:307 with javac -Werror; into_moves keeps its 2 base reds (codeMarks, hostfd RETURN-CODE). Code submitted at the gate. E3 next.
- Not run yet: `into_moves` after its base reds; `micro_focus` with the base warning fixed; full precheck (base reds).
- 2026-12-31 00:10 runtime-engineer: E3 commit fe1dcb949 (grammar mark for IBM/ISO before 2002, FILES-1281a to h, guide en/zh/ja). E3 quick: check cobaltite-cli no warnings, FILES-1281 1/1, every_row 1/1, guide 1/1, diagrams 1/1, docs 11/11, precheck text ok (e3-quick.log, e3-docs.log). Golden full release: koopa 1/1, cobol85 510/510, cobol85_pp 459/459, 0 differ, 3 passed (e3-golden.log). Semantics and interp: semantics all ok; interp base reds of 302 (debugging_lines, every_rule_of_micro_focus_is_tested, sql 4 cases) not of E3 (e3-suites.log). NIST full release 5 passed 0 failed, 0 skipped, 25 s (e3-suites.log). Task T1254 now 85 %: code submitted and E3 done; unit loop waits for code review.
- 2026-12-31 13:35 runtime-engineer: resumed after return 01:45. Merged origin/main 36deb7891 (latest main after origin/next d1f24ca23) and rebuilt the branch tree as main + T1254 only (dropped trial work of other tasks from the old branch base); commit bb160e1ea on t1226-justified. Fixes from e572 kept. Pool run 1 launched (check, from_moves, evaluate_when, file_cases rows 1243-1269/1280-1289/1296/1340-1344, three_ways selection).
- 2026-12-31 14:30 runtime-engineer: pool on bb160e1ea/3661c70a5 (base origin/main 36deb7891): check no warnings; from_moves 4/4 (384 s); evaluate_when 14/14 (249 s); three_ways selection 1 passed, 0 failed; results_of_run 1 passed (340 s); precheck 36deb7891: commit/text/check/clippy/rules/results ok, tests running. file_cases targeted selection was refused by the table (rows 1243,1259,1283,1284,1341 live in from_moves/guide), to rerun with the 38 rows present; full file_cases runs in precheck.
- 2026-12-31 14:57 runtime-engineer: where the work is (coordinator's question). Code is on branch t1226-justified, worktree koopa-rs-t1226-justified, tip 3661c70a5 (bb160e1ea + 3661c70a5 on main 36deb7891), clean. koopa-rs-t1254-from (c747b027d) is the design worktree only. e572b054a, 912bb4904, fe1dcb949 are contained in b305-union-old. I moved t1226-justified with `git reset --hard 36deb7891` at 13:30 (reflog) to rebuild the change on main without the trial commits of its old base; my merge commits e700e7d62 and 076f59738 are now in the reflog only (they hold no other work of T1254). The precheck started 14:30 on i-001216566d0cecb48 is still running.
- 2026-12-31 15:17 runtime-engineer: precheck of 3661c70a5 against 36deb7891 ok (2822 s; tests ok, results ok; one look-again note FILES-1243 answered in the proof). Code submitted at the gate. Next: code review (rules-reviewer), then unit.
- 2026-12-31 15:36 runtime-engineer: return 2 (P27 to P30) corrected in 09cf1483e; golden full 510/510 and 459/459, NIST 5/5, semantics+interp 2543/0, parser+grammars 510/0 (logs suites.log); code resubmitted. Open for the unit loop: tests of the whole branch once more are in selfcheck/T1254-logs.
- 2026-12-31 16:41 runtime-engineer: code passed on 09cf1483e (15:37). b36706a38: guide sentence on URR061 with NOIOCONV. Precheck of b36706a38 against 36deb7891 ok (1363 s), URR061 seen. Unit submitted. Two pool runs were lost (session restart; i-055 with 3 GB free).
- 2026-12-31 16:51 runtime-engineer: unit returned to code (tests and rows only). 1a512f7e8: diagonal in all settings, check for each sender of 1252/1265, FILES-1251e, three-way warning test, rows 1261/1287; mdn-074 ok. Code resubmitted. After its pass: unit again (no product code changed since b36706a38).

## Time

- 2026-12-30 18:12 → 2026-12-30 18:53 (41 min for all three) task-investigator, study of T1226, T1230 and T1254 together
- 2026-12-30 18:52 → 2026-12-30 19:26 (34 min for all three) feasibility-checker, check of the study and design of T1226, T1254 and T1230 together
- 2026-12-30 19:42 → 2026-12-30 20:11 feasibility-checker, design of T1254 after return 1 and of T1226 after the return of its code, together
- 2026-12-30 20:12 PM: E3 confirmed: a literal after FROM is marked, refused with --strict only.
- 2026-12-30 20:28 → 2026-12-30 21:21 runtime-engineer (53 min, with waiting for local checks and the usage limit; also the words of T1226 and T1230), code of T1254
- 2026-12-30 23:09 → 2026-12-31 00:00 runtime-engineer (51 min), T1254 code applied, fixed and tested; submitted
- 2026-12-31 00:00 → 2026-12-31 00:10 runtime-engineer (10 min), E3 commit, golden full and NIST
- 2026-12-31 13:03 → 2026-12-31 14:51 runtime-engineer (108 min, with waiting for the pool), return of 01:45, rebuild on main
- 2026-12-31 14:55 → 2026-12-31 15:17 runtime-engineer, precheck and submit
- 2026-12-31 15:17 → 2026-12-31 15:36 runtime-engineer, suites and return 2
- 2026-12-31 15:38 → 2026-12-31 16:41 runtime-engineer, unit loop (mostly waiting for the pool)

## Binding for the code (design review, round 2, 2026-12-30: pass)

- **`moves_of_into` calls `sends` before it declares** (java statements.rs, the loop over `moves`): the variable has to be declared before `sends`, as that writes to the receiver, which is the packed number. A row: READ INTO S9(5) COMP-5 of a record X(7) with 1234567, where the record has no field in Java (used by INTO alone), and of a short record.
- `carry` in `write` is no danger: marks go with characters to characters only (`undefined::carries`), never to the packed number.
- FILES-1341 has 14 pictures by 17 senders: the test names each pair, and its values come from the picture and the rule, not from the log of run.
- 2026-12-31 13:10 runtime-engineer: resumed code loop after return 01:45; e572b054a (partial return fixes) is tip; base origin/next d1f24ca23; finding what remains, then pool tests.

## Result

- Branch t1226-justified, worktree /home/demo/Workspaces/koopa-rs-t1226-justified, tip 1a512f7e8 (bb160e1ea, 3661c70a5, 09cf1483e, b36706a38, 1a512f7e8) on main 36deb7891. It replaces 912bb4904, fe1dcb949 and e572b054a (kept in b305-union-old).
- WRITE, REWRITE and RELEASE FROM go through move_one; Java cuts TRUNC"ACU" itself; index-name to group writes its number's bytes; E3 marks a literal after FROM for IBM and ISO:1985; rows 1243 to 1269, 1280 to 1289, 1296, 1340 to 1344; guide write-from.md en/zh/ja. National to number in Java is that of main.
- Tests: precheck against 36deb7891 ok; cli (evaluate_when, file_cases, from_moves, into_moves) 59/59; ir 24/24; java lib and micro_focus 176/176; semantics lib 46/46. Golden full 3/3 (0 differ), NIST 5/5, semantics and interp 2543/0 on 3661c70a5; parser and grammars 510/0 on 09cf1483e.
- Affected: IBM, ISO:1985, Micro Focus, GnuCOBOL, see docs/using/write-from.md "Who is affected" (en, zh, ja; test from_as_the_guide_tells). No untold result of run.
- 2026-12-31 16:53 pm: unit PASSED (1a512f7e8 on t1226-justified). The delivery runs NIST with run, compiled and Java, three_ways whole, and the java and cli tests listed by the test reviewer (gates.tsv).
