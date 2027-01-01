---
id: T1152
title: Micro Focus: EXEC of a text-name (STR-197, 198)
short: MF：EXEC 文本名
state: blocked
wait_reason: "暂停：先做更急的，按优先级轮到时接着做"
priority: medium
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1152
branch: t1152
sprint: 306
depends: []
claims: []
progress: 25
actual_min: 21
started: 2026-12-31 12:52
updated: 2026-12-31 20:01
kind: code
phases: [study, design, code, unit]
---

## Brief

Cause C of studies/T1108.md, section Checked: the full search comes first (spaces in literals, end and length of the buffer, comments, case). Java refuses a receiver longer than the text.

## Log

- 2026-12-31 20:01 pm: study passed (slices 1 and 2 together, 3 h, on a tree with 307). No example of the form was found anywhere, so it goes behind the other tasks: medium.
- 2026-12-31 12:52 task-investigator: started loop 0 study; read T1108 Checked cause C, HRLHLHPDF905/906IMG in ED 2.1, 7.0, 11.0 ja, VC 12.0, NE 3.1, OB 4.1, NE 5.0, SE 4.0; tried p1..p8 with target/debug/cobaltite 12-30 12:41 (run, java, compile, check, parse, analyze); mapped places in grammar, preprocessing, semantics, ir, java, lint, graph, formatter. Found the full search (spaces in literals, buffer end/length, comments, case) absent from reference and no browser (Playwright MCP failed); curl engines nothing. Wrote studies/T1152.md (77 lines): pages and gaps, Today with file:line, neighbours (T1162, T1150/T1223, no task for format-1 fallback), affected, assumptions A1-A8, 2 slices 3 h, decisions D1-D6. Gate submitted for study review; origin/main moved to b5e9126f3 (batch 305) while working. Progress 10.
- 2026-12-31 13:00 task-investigator: row-ids.md has no T1152 range (next free STR 289); PM to register. Study written to studies/T1152.md and task file.
- 2026-12-31 13:15 evidence-search: full search done. All 137 dirs of reference/micro-focus (HTML/HTM/TXT, 76 COBOL samples, 50 PDFs via pdftotext) searched for `space compressed`, `text-data-buffer`, `space compression`, Japanese 空白は圧縮/空白圧縮, `EXEC(UTE)`/`END-EXEC` (3514 pages, almost all SQL/CICS/DLI/HTML/errors), non-SQL `EXEC <word>`; `space compressed` only in the EXEC(UTE) language-reference page (HRLHLHPDF905; ED 2.1/7.0/11.0 ja/VC 12.0 yaj1742953052595+LFFtkrwV9gXxE1aWBaA70w; lrpdf9/lhpdf905/language-reference-54; 日本語 空白は圧縮される); older manuals 3.2/4.0.5/Level II/Personal 1.1/RDO 1.0 have no Format 2 page; no example in guides/samples. Supporting rules recorded with pages: separators HRLHLHCLANU904/vtv1742953018188, nonnumeric literal HRLHLHCLANU014F001/9eJP57rIgxR2Uz62rlNXLA, character set HRLHLHCLANU002/bfCEIbMeBlRdn~cHqYEaoQ, COBOL words HRLHLHCLANU005/axk1742953018357, CASE psk1742953135620/HRCDRHCDIR0W, PRESERVECASE wto1742952208487, comment lines HRLHLHCPRO01U989/myr1742953033678, inline comment HRLHLHCPRO01U990/rsq1742953033743, continuation HRLHLHCPRO01U070/kdj1742953017787, reference format HRLHLHCPRO01U066/deEjnllqSlkLhyqbDEEtGg, CALL literal HRLHLHPDF804/klp1765795382041, COBES0101/COBDB0101/COBEC0015 hints. Web (WebSearch en/ja/zh; Playwright headless Chromium installed in scratch; Google bot check, DDG challenge, Bing none, Yahoo JP unrelated; curl engines) only vendor docs, no example/forum/run. Record appended: docs/evidence/README.md#mf-exec-text-name (commit b5d504c4e on main). Conclusion: no page defines space compression, buffer end/length, comments/continuations in buffer, or case of text-data; four points stay open for a policy/design decision. Progress 25 (study 10 + full search and record; design not started).
- 2026-12-31 19:57 feasibility-checker: study PASS (studies/T1152.md section 9, points selfcheck/T1152-points.md): trial build right in run, compiled and Java; five binding conditions; Java's length check left to T1295.

## Time
- 2026-12-31 12:52 → 13:00 task-investigator (8 min)
- 2026-12-31 13:02 → 13:15 evidence-search (13 min)

## Result
Loop 0 study submitted (studies/T1152.md): HRLHLHPDF905 format 2 (CALL "text-name" USING text-data-buffer, whole EXEC..END-EXEC text, space compressed); four points no page tells and the full search missing (manual-researcher requested); today refused in run/java/compiled; p2/p3/p8: Java refuses a longer receiver at translation, run/compiled only when the callee reads beyond the text; places with file:line in grammar, semantics, ir, java, lint, graph, formatter; slice 1 (lowering + three ways + STR-197/198) 2 h, slice 2 (semantics calls, readers, docs) 1 h; format-1 fallback to a new task; decisions 1-6. No product code, no commits. Basis 1b73754d4; origin/main b5e9126f3 (batch 305) moved during study.

Evidence search (2026-12-31): record in docs/evidence/README.md#mf-exec-text-name (commit b5d504c4e on main). The manuals add no rule for the four open points; related rules (separators, nonnumeric literal value, comment lines, inline comment = single space, continuation, reference format, CASE/PRESERVECASE, CALL literal size/copy, compressed SQL/CICS messages) are listed with page IDs in the record. Nothing settled; no product code.

## Notes for others
- For the PM: send manual-researcher first (browser, en/ja/zh) for spaces in literals, buffer end/length, comments/continuations, case; register row ids (STR 289+); create a task for the format-1 fallback (EXEC SQL/CICS/DLI without directive); decide D1-D6.
- 2026-12-31 13:00 pm: study PM decisions: full search (manual-researcher) first; space-collapse candidate pending search; buffer = compressed text, fix Java constant-shorter argument; MF only; format-1 fallback a later task; rows STR 289-330 registered; estimate 3 h (+1-2 if a registered point is needed).
- 2026-12-31 15:18 pm: decision on the 4 points no page settles (searched, docs/evidence b5d504c4e): the policy of the project, refused by default as registered unspecified points, with what was looked up in the message. Next: design, after the carry-over of 303/304.
