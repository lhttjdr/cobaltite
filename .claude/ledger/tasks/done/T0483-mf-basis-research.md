---
id: T0483
title: "MF BASIS: research what the manuals define (T0464-a1)"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.5
actual_min: 18
progress: 100
state: merged
started: 2026-12-25 11:51
finished: 2026-12-25 12:09
commits: [372893e47]
updated: 2026-12-25 12:09
worktree: ../koopa-rs-t0483-mf-basis-research
branch: t0483-mf-basis-research
depends: 
claims: docs/evidence, task Result
---

## Brief

Subtask T04830 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time

- 2026-12-25 11:51 → 12:09 manual-researcher (18 min)

## Log

- 2026-12-25 pm: created from the T0464 split.
- 2026-12-25 11:51 manual-researcher: started; read brief and T0464 split a1.
- 2026-12-25 11:55 manual-researcher: local reference read: HRLHLHCOMP0C-0F in ED 2.1 en, ED/VC 2.1-11.0 ja, VC 12.0 en, lrcomp/lhcomp0c of OC 4.1, NE 3.0-5.0, SE 1.0-5.1, MX 2.5/3.0, MPE/iX 5.0; the PREPROCESS(BASIS) rule only in 5.0-12.0 (grep per version). progress 40 (steps: local, messages, web, record, result).
- 2026-12-25 11:58 manual-researcher: fetched COBCH0019/COBCH0537 (12.0 en, 11.0 ja), HRPPRHPREP0F/0L, PREPROCESS page of ED 2.1 to VC 11.0 (no BASIS), Reuze 6.0d pages (same text). progress 60.
- 2026-12-25 12:04 manual-researcher: web: WebSearch x3, Yahoo! JAPAN x2, Bing x3 (none or unrelated), Google/DDG captcha (not passed), Wayback "Temporarily Offline". progress 80.
- 2026-12-25 12:09 manual-researcher: 6 pages saved into reference (README row, SHA256SUMS); search record in docs/evidence/README.md x3; commit 372893e47; Result written. progress 100.

## Result

Conclusion: the manuals define the BASIS mechanism well enough to implement it; six points stay unspecified (refuse them). The text is the same from COBOL 3.2 (HP reprint, MPE/iX 5.0) to VC 12.0; 5.0 on add that PREPROCESS(BASIS) is required. Search record: docs/evidence/README.md, section "Micro Focus: the BASIS mechanism (T0483, 2026-12-25)" (zh, ja too). Commit 372893e47 in t0483-mf-basis-research (docs + reference index only; no tests, the evidence folder is outside cited_pages_are_tested).

Syntax (the specs HRLHLHCOMP01IMG, 03IMG, 12IMG already transcribe it):
- `[seq] BASIS {text-name | external-file-name-literal}`: first line of the edit control file; BASIS anywhere in cols 1-66; optional seq in cols 1-6 followed by a space (HRLHLHCOMP0D; vTyNVv4vLDFqVfCDM8LkGA of 12.0).
- `[seq] DELETE {n | n-m} [, {n | n-m}]...` then COBOL lines: each n exactly 6 digits, comma mandatory, ascending within the statement (HRLHLHCOMP0E; XgQvFVBOD_q4sctJW7NFmA).
- `[seq] INSERT n` then at least one COBOL line; n a positive integer (no 6-digit rule) (HRLHLHCOMP0F; Eyib1hIrzBjB2zK04Q40MQ).
- All three: upper case, whole statement on one line; fixed format only (HRLHLHCOMP0C; VXx5lDb2L5_aJr7hhpO9UQ).

Semantics:
- The file compiled is the edit control file; its line 1 (BASIS) names the subject program. Result = subject lines in order, minus DELETEd lines (single numbers and inclusive ranges); the control lines after a DELETE go "in place of the last statement omitted"; the lines after `INSERT n` go after the subject line numbered n; a block runs to the next INSERT/DELETE (or end of file).
- Subject program: cols 1-6 numeric and ascending when INSERT/DELETE are used (HRLHLHCOMP0C, HRLHLHCPRO01U979).
- Sequence numbers ascending over the whole edit control file; violation = COBCH0019 "BASIS line number sequencing error", example `DELETE 100-60` (puk1742953141611 of 12.0 Messages; HRERRHSERR0Y). Severity not stated.
- DELETE wholly in area B without a valid sequence/range is a COBOL DELETE (an ordinary inserted line), not a BASIS DELETE (HRLHLHCOMP0C).
- text-name: "a unique external file-name", a user-defined word, folded to upper case; literal: an OS file name. No page applies COBCPY, COPYEXT or a search path to it.
- The edited text then goes to the compiler as any source ("the result of this edit to be submitted to your COBOL system"), so COPY, REPLACE and $SET act on it.
- No record but the listing; the code "cannot be animated" (HRLHLHCOMP0C): keeping each line's own file and line for messages is our design, no conflict.
- Preprocessors: with another preprocessor active, BASIS must be handled by a preprocessor (prprep 17.3.3 of OC 4.1; 16.3.3 of SE 4.0 SP2 classic); CP "does not show the effect of BASIS"; a preprocessor that reads another one's output is nested in that one's directives (HRPPRHPREP0F, `P(COBSQL) END-COBSQL P(CP) ... ENDP`).
- COBCH0537 "BASIS mechanism (BASIS, DELETE or INSERT)" is a flagging message without text (ibt1742953177594; HRERRHSERRDO). BASIS and INSERT are reserved only under OSVS, DOSVS, VSC2, COBOL370, MVS, OS390, ENTCOBOL (HRLHLHARES01U005).

Per level:
- 5.0-12.0 (MF levels 19-24): only with PREPROCESS(BASIS) or P(BASIS) (HRLHLHCOMP0C ja 5.0-11.0; VXx5lDb2L5_aJr7hhpO9UQ). The current code already gates on it.
- 2.1-4.0 (including the 2.3 J editions and the downstream COBOL Server 2.3J, level 18), SE, NE, OC 4.1, MPE/iX: same statements, but no page names a directive; OC 4.1 prprep implies the compiler handles BASIS itself when no preprocessor is active. The switch at these levels is unspecified.

What T0484 builds:
1. Under PREPROCESS(BASIS), fixed format: a BASIS module ahead of copy_include (replacing the refusal at copy_include.rs:321): read the edit control file, require BASIS on line 1, open the subject file, apply DELETE/INSERT by cols 1-6, pass the result to normal preprocessing (COPY/REPLACE), each line keeping its own file:line.
2. Errors, each tested at its place, citing the page: COBCH0019 for descending numbers within a DELETE or across the control file (HRERRHSERR0Y); DELETE number not 6 digits, missing comma, INSERT with no following line, BASIS not on line 1, a lower-case statement, free format (HRLHLHCOMP0C/0D/0E/0F).
3. Refuse (unspecified; the message names the search): (a) a text-name or literal whose file does not exist under the exact name (upper-cased text-name; no COBCPY/COPYEXT search); relative literal against the working directory (OS rule), or refuse relative paths: PM choice; (b) INSERT/DELETE of a number no subject line has; (c) subject program not numeric or not ascending in cols 1-6; (d) lines between BASIS and the first INSERT/DELETE; (e) BASIS at levels before 19 (2.1-4.0 and older) without PREPROCESS(BASIS): keep refused, the switch is not documented (PM may decide PREPROCESS(BASIS) at every level, as the later manual wins where the earlier is silent); (f) PREPROCESS(BASIS) together with another preprocessor, unless T0484 applies the nesting rule of HRPPRHPREP0F.
4. Tests name HRLHLHCOMP0C/0D/0E/0F, VXx5lDb2L5_aJr7hhpO9UQ, HRLHLHCPRO01U979, HRERRHSERR0Y; update compatibility README x3 (LIBRARIAN/PANVALET row), move the todo.md BASIS item into the docs, and adjust the `known:` lines of the three specs if behaviour changes.

Unspecified after the search: the file lookup of a text-name beyond the name; missing sequence numbers; an unordered subject program; lines before the first INSERT/DELETE; the switch before 5.0; the severity of COBCH0019.

Files added to reference/ (ignored by git, indexed in README and SHA256SUMS): micro-focus/vcedmessages-12.0-en/{puk1742953141611,ibt1742953177594}.html, micro-focus/visual-cobol-11.0-ja/{HRERRHSERR0Y,HRERRHSERRDO,HRPPRHPREP0F,HRPPRHPREP0L}.html.

## Notes for others
- 2026-12-25 11:51 pm: dispatched (high).
- 2026-12-25 12:09 pm: 372893e47 verified (clean tree); docs/reference only, no review needed beyond merge checks; ready-to-merge.
- 2026-12-25 12:26 pm: merged in batch 256 (main f0f88393e).
