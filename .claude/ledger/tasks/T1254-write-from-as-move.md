---
id: T1254
title: "WRITE, REWRITE and RELEASE FROM go through the functions of a written MOVE (HOST-NUMMOVE, TRUNC"ACU", check_moved, cut_comp_5)"
short: "Micro Focus：WRITE FROM 与普通 MOVE 不一致"
state: running
priority: high
size: S
estimate_h: 5
depends: [T0948]
claims: []
worktree: /home/demo/Workspaces/koopa-rs-t1226-justified
branch: t1226-justified
batch: 304
progress: 60
updated: 2026-12-30 21:21
---

## Brief

Found by reading in T0948; not tried. Same proof as into_moves.rs: FROM against MOVE and WRITE, for each record, sender and directive, in the three ways.

## Log

- 2026-12-30 18:49 task-investigator: study written: studies/T1254.md, points, matrix. FROM leaves out more than the brief says: the table of MOVE (IBM, MF, GC; nothing in check), index, object reference; bits and DBCS literals are refused though valid. New size 5 h in 3 slices. T1226 first (the same line of record_of). Handed in at the gate, 18:52.
- 2026-12-30 19:26 feasibility-checker: Study checked: 17,736 results compiled as run; REWRITE and RELEASE in Java; URR061 with TRUNC"ACU" is one function, cured here. Design: design/files.md, "FROM is the written MOVE of its operand to the record" and "What FROM as a MOVE ... change", move-arithmetic.md, MOVE, step 5; rows 1243 to 1269, 1280 to 1289, 1296. 9d0e0e75b in t1254-from; local-run docs 11 of 11; no program of the new code has run. For the engineer: Second commit: move_one, table, Java, guide page. Third: the mark of the grammar for a literal (golden full). Slice 3 of the study falls out of the first.
- 2026-12-30 20:11 feasibility-checker: design after return 1: Java makes the cut (P25), P26; no kind is refused; a group is not cut (MOVE stopped with 163, FROM would have). New rows 1340 to 1344; WHN rows, WHN-165 and MDN-074 change. studies/T1272.md has the line on move_checked. c747b027d in t1254-from; local-run docs 11 of 11.
- 2026-12-30 21:21 runtime-engineer: PAUSED by the user's wish. Where it stands:
  - T1254 is written, not committed: `git stash` 63f9f14f0449124cdd59a7f7aca761d9ff51fd1c of koopa-rs-t1226-justified; the same as `~/.cobaltite/scratch-moved/T1254/code/all.patch` and in the clone `T1254/t1254-draft`. Check of cobaltite-ir and -java without warnings, docs 11 of 11; cobaltite-cli (from_moves.rs, implicit_moves, file_cases.rs) is NOT checked yet; nothing of it has run.
  - Pool, worktree koopa-rs-t1226-justified at 18a825ebf (clean): unit runs of T1226 and T1230 one after the other by `~/.cobaltite/scratch-moved/T1226/unit/run.sh`, logs `1-short.log` to `6-precheck.log` beside it, each ends with `exit <code>`. Do not change the worktree before 6-precheck.log has its end.
  - Runs 1 and 2 green (FILES-1278 first; all rows of both tasks). Run 3: guide tests green, `every_row_has_its_program` RED: only the order. The table has FILES-1270 to 1332 before FILES-1170, `file_cases.txt` has their programs at its end. Move the programs (mine, 1270 to 1332, and in T1254 1244 to 1344) to the order of the table, correct it before unit is submitted.
  - Next: read these logs, copy them to selfcheck/T1226-logs and T1230-logs, `gate.py submit` unit for both. Then `git stash apply 63f9f14f0`, check cobaltite-cli, commit with `T1254/code/msg`, `gate.py proof T1254 code` (selfcheck/T1254-code.tsv is written), precheck text, submit.
  - Then E3 as a commit of its own: `python3 -I ~/.cobaltite/scratch-moved/T1254/code/e3.py <worktree>` (grammar, FILES-1281, guide), golden full in the pool. The pool commands of T1254 are not in this file yet; Changed-results lines come from that run.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:53 (41 min for all three) task-investigator, study of T1226, T1230 and T1254 together
- 2026-12-30 18:52 → 2026-12-30 19:26 (34 min for all three) feasibility-checker, check of the study and design of T1226, T1254 and T1230 together
- 2026-12-30 19:42 → 2026-12-30 20:11 feasibility-checker, design of T1254 after return 1 and of T1226 after the return of its code, together
- 2026-12-30 20:12 PM: E3 confirmed: a literal after FROM is marked, refused with --strict only.
- 2026-12-30 20:28 → 2026-12-30 21:21 runtime-engineer (53 min, with waiting for local checks and the usage limit; also the words of T1226 and T1230), code of T1254

## Binding for the code (design review, round 2, 2026-12-30: pass)

- **`moves_of_into` calls `sends` before it declares** (java statements.rs, the loop over `moves`): the variable has to be declared before `sends`, as that writes to the receiver, which is the packed number. A row: READ INTO S9(5) COMP-5 of a record X(7) with 1234567, where the record has no field in Java (used by INTO alone), and of a short record.
- `carry` in `write` is no danger: marks go with characters to characters only (`undefined::carries`), never to the packed number.
- FILES-1341 has 14 pictures by 18 senders: the test names each pair, and its values come from the picture and the rule, not from the log of run.
