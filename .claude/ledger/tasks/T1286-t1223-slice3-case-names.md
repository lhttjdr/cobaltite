---
id: T1286
title: T1223 slice 3: CASE-aware program names
short: MF CASE：程序名大小写余下部分
state: ready-to-merge
batch: 309
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1286
branch: t1150-2
parent: T1223
sprint: 306
depends: [T1223]
claims: []
progress: 100
updated: 2027-01-01 01:33
actual_min: 35
commits: [1cafaca6b, b396df470, f9eb9279c, 391cfe293, 1bb6a5627, 5de958b9e]
kind: code
phases: [study, design, code, unit]
---

## Brief

Third slice of T1223 (CASE-aware names): with CASE a program named in another case must be found; on main with CASE an unquoted PROGRAM-ID sub stops UCA082 for CALL "sub" and "SUB" with ON EXCEPTION, CANCEL, SET TO ENTRY, ADDRESS OF PROGRAM (tries in studies/T1150.md Checked R1); design slices for call/on exception/cancel/set/address of; base on the tree after batch 304; rows of design/cases/calls.tsv (use CALLS 1656-1662 of T1223's range).

## Log
- 2026-12-31 13:06 runtime-engineer: started code loop; merged origin/main (118f80ca7, batch 305) into t1286 as 391cfe293, keeping design page and calls rows (resolved CALLS-1333/1334, GRF-111, added 1785-1792); 5%: tree ready
- 2026-12-31 07:18 internal-designer: round 2 return (4 lines) fixed in f9eb9279c: guide file-name wording (SUB exact on UNIX and Windows; CALL "sub" fails both), CALLS-1310 status 3, log lines 333/338 Java condition yes and line 309 measured output, matrix rows 263/265 today calls sub (settles capitals), prototype wording referenced==defined for MF; docs 5/5+3/3+3/3; proof whole; resubmitted
- 2026-12-31 07:12 internal-designer: round 2 done, commit b396df470: 13 points fixed (row ids 1785-1792, PGA-071/076/077/102/107, PHC-091 + post-304 DLI-213, prototype names via ProgramNames::defined, item letters via names-in-items slice, compat README 174, matrix 277 lines with platform/file-fallback/policy/prototype FOLD, proof reader lines, log outputs). docs tests 5/5+3/3+3/3 green; gate proof whole; gate submit design (small:) returns 1.
- 2026-12-31 07:06 internal-designer: design RETURNED round 1 (13 points, gates.tsv); reopened; fixing rows ids 1785-1792, address old-state/condition/NameOfSet levels, DLI/PHC, prototype defined, item letters, matrix gaps, proof, docs list, log evidence
- 2026-12-31 06:34 internal-designer: started; read task, studies/T1150.md Checked R1, T1223 study/points/design page and post-304 branch t1223-files, selfcheck/T1223 matrix/design; no selfcheck/T1286-points.md exists (written from T1223 P1-P5/P14, reported). 10%: evidence and scope read
- 2026-12-31 06:40 internal-designer: 60%: core rule, 5 forms, prototypes, check/lint/graph, Java narrowing, rows and docs list designed; probes today/rule-against-rows/today logs run; matrix 199 lines; T1286-design.tsv and points written.
- 2026-12-31 06:46 internal-designer: 100%: design commit 1cafaca6b on t1286; docs tests local-run.sh docs green (design_cases 5, docs_contents 3, manual_pages 3); gate proof whole; gate submit T1286 design internal-designer (small:), returns 0. Handed to design-reviewer.

- 2026-12-31 13:20 runtime-engineer: BLOCKED design error: row CALLS-1403 and mf-names-of-programs.md:141 expect CALL "SUB" of program sub (B REDEFINES A) beside quoted "SUB" (A and B separate storages) to be refused before the run with UCA067 "as only "SUB" has the name and has two storages". UCA067 (taking.rs, UCA067 what) needs two parameters with the SAME storage; program "SUB" has two separate 01 storages, so with CASE CALL "SUB" finds it and runs, status 0, shown SUB xxxxyyyy (old main row 1403 and case calls-1403 title say the same). Proposed: row 1403 status 0, shown SUB xxxxyyyy, no UCA067, java yes; line 141 drops "and is refused before the run with UCA067" for CALLS-1403. Core code done uncommitted (open_capitals None; prototypes system_name/call_name by ProgramNames::defined/referenced; java letters refused item only LowerCase Entry/Address; UCA082 registry/inventory/Unspecified.java; PGA rows/cases 071,073-077,102,107,110,158,175; CALLS 1412/1413/1432/1640, GRF-117/120, DLI-213 rows; name_letters.rs part); remaining tests/docs not updated. Where it stands: worktree /home/demo/Workspaces/koopa-rs-t1286, branch t1286 at 391cfe293 (merge origin/main), dirty files listed in git status; semantics check green.
- 2026-12-31 13:21 runtime-engineer: PM ruling confirms row CALLS-1403 correction (status 0, SUB xxxxyyyy, no UCA067, java yes; design line 141 drops the clause); resumed code loop from dirty worktree; 35%

- 2026-12-31 13:55 runtime-engineer: 65%: core code (open_capitals None, prototype defined/referenced names, Java refused item condition, UCA082 registry/inventory/Unspecified.java), docs en/zh/ja (guides with examples, json, compatibility, oo-micro-focus, graph-export, evidence), design rows (CALLS-1403 per PM ruling, 1412/1413/1432/1640, GRF-117/120, DLI-213, PGA-071..175), tests updated (name_letters.rs, program_address.rs/cases, call_cases.txt 22, name_letters_cases.txt + 1792, graph_cases, dli-213, policy PRT-052, sql 1358, guide test); docs+rules+cobaltite-cli check green locally; pool test queued (no free place).

- 2026-12-31 14:01 runtime-engineer: pool run on i-0093 failed to send: only 7 GB free (<8 needed; other tasks t-t1253-unit 12G etc.); retried on i-0b8cc9d134862b408 with name_letters, name_letters_cases, call_cases selected (22 rows).

- 2026-12-31 14:16 runtime-engineer: 80%: pool round: name_letters 21/21 green; graph_cases letters/routine, policy PRT-052, dli 211-213, sql whenever_do_call green; fixes applied for name_letters_cases 13 diffs, PGA-076/073/075 source+items, PGA-107 unguaranteed case; guide example selectors; program_address pga_107 format FREE; rerun queued/next.

- 2026-12-31 14:21 runtime-engineer: measured deviations applied: CALLS-1403 Java is `no` (Java refuses the program sub: item after USING beside one with the same storage, HRLHLHPDF602; row java no, case not_yet) and PGA-107 row marks check/graph back to n/a with default case (stopped case cannot have graph yes in data_cases harness); levels guarded in program_address.rs::pga_107_has_the_levels (default/unguaranteed/measured). Pool round: name_letters 21/21, graph letters+routine, policy PRT-052, sql whenever_do_call, java unspecified green; rerun queued on pool.

- 2026-12-31 14:25 runtime-engineer: PM started new c7i machines; final targeted test batch running on i-083659d7d5245499d (name_letters_cases, call_cases selected, program_address_cases+rows, pga_107 levels, guide, source_cases PHC-091, dli rows).

- 2026-12-31 14:43 runtime-engineer: 92%: commit 1bb6a5627 (merge origin/main 391cfe293); targeted tests all green (name_letters 21/21, name_letters_cases 102/102, call_cases selected 22/22, program_address_cases 154/154, rows_and_programs, pga_107 levels, guide 10/10, source_cases PHC-091, dli rows 211-213, sql whenever, java unspecified); docs/rules green locally; proof whole (T1286-code.tsv); precheck running (spot machine lost once at tests after commit/text/check/clippy/rules/results ok).

- 2027-01-01 01:59 runtime-engineer: return 1 answered in 5de958b9e (one commit on batch308, branch t1150-2): CHAIN in the guide tables with an example and test, CALLS-1783 and 1855, list of the statements which find a program by name in design/mf-case-default.md; precheck ok, guide_program_names 12/12, name_letters 22/22
## Time
- 2026-12-31 13:06 → 2026-12-31 13:21 runtime-engineer (15 min)
- 2026-12-31 13:21 → (open) runtime-engineer
- 2026-12-31 06:34 → 2026-12-31 06:46 internal-designer (12 min)
- 2026-12-31 07:06 → 2026-12-31 07:12 internal-designer (6 min)
- 2026-12-31 07:17 → 2026-12-31 07:18 internal-designer (2 min)

## Result
Code loop stopped on a design error (CALLS-1403 / mf-names-of-programs.md line 141, UCA067 on a program whose parameters have separate storages); design loop handed at the gate (round 1 return 0; round 2 submit returns 1).

- Commits 1cafaca6b and b396df470 in t1286: design/mf-names-of-programs.md and design/mf-program-address.md rewritten for CASE name as written; design/cases/calls.tsv rows 1280-1404 corrected and CALLS-1785 to 1792 added (round 2); address PGA-071, 073 to 077, 102, 107, 110, GRF-111, PRT-052, PHC-091 corrected; post-304 rows named in the design page (CALLS-1334, 1412, 1413, 1432, 1640, 1564, DLI-213, GRF-117, 120, PGA-158, 175, item rows).
- Rule: open_capitals returns None for every program; name as written (HRCDRHCDIR1R; user-guide-24; article 480 statement); UCA082 remains only NameOfSet (NOCASE + FOLD-CALL-NAME LOWER + capital in SET/ADDRESS), registry/inventory/Unspecified.java updated; check warning only NameOfSet; Java refuses accepted level only where NameOfSet exists.
- Evidence: selfcheck/T1286-matrix.tsv (277 lines), selfcheck/T1286-design.tsv (proof whole, P1-P8), selfcheck/T1286-logs/today.log and rule-against-rows.log (quoted-name equivalents and new rows 1785-1792 run with main binary; Java on quoted equivalents; compiled read: no native binary on devbox).
- Docs tests: tools/dev/local-run.sh <worktree> docs -> design_cases 5 passed, docs_contents 3 passed, manual_pages 3 passed.
- Open: selfcheck/T1286-points.md was absent; written from T1223-points P1-P5/P14 and brief for gate; PM to confirm. Round 2 fixed the 13 review points: row ids 1785-1792 (1656-1662 belong to post-304 T1223 slice 2), DLI-213/post-304 rows and PHC-091, prototype name ProgramNames::defined, address NameOfSet levels and condition Java, item letters known via names-in-items slice, compatibility README 174, matrix platform/file-fallback/policy/prototype FOLD, proof reader lines, log output. No product code or docs changed in this loop (docs/ list in design page).

## Notes for others
- 2026-12-31 13:25 pm: ruling: confirm the correction — CALLS-1403 (CALL "SUB" with quoted PROGRAM-ID "SUB" having two separate storages) runs status 0, shown SUB xxxxyyyy, no UCA067, java yes; design/mf-names-of-programs.md:141 drops the UCA067 clause for CALLS-1403; CALL "sub" (1404) keeps UCA067. Apply in the code commit and continue.
- 2026-12-31 15:47 pm: blocked: waits for T1223 in main (same places; slice 3 of it).
- 2026-12-31 16:59 pm: T1223 is through all loops; this goes on when it is in main.
- 2027-01-01 01:33 pm: seen, at work (stopped 00:35 to 00:50 by the usage limit).
