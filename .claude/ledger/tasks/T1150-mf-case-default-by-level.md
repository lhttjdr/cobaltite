---
id: T1150
title: Micro Focus CASE: the default by level and platform, with the guide
short: MF CASE：按级别与平台的默认值
state: ready-to-merge
batch: 309
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1150
branch: t1150-2
parent: T1223
sprint: 306
depends: [T0997, T1149, T1223]
claims: []
commits: [eded90289, 528331864, af394082b, 140e69e852, 5de958b9e, 40f46550d0]
progress: 100
actual_min: 273
updated: 2027-01-01 01:33
kind: code
phases: [study, design, code, unit]
---

## Brief

Slice 3 of studies/T0997.md: affected programs, tests and guide pages are listed there.

## Log
- 2026-12-31 14:00 runtime-engineer: code loop started; merged origin/main (bed10cfb0, ledger-only over 9b6e60ca7) into t1150; base origin/main bed10cfb0; t1286 code still uncommitted in its worktree, not merged yet; 5%
- 2026-12-31 06:08 task-investigator: loop 0 study written, studies/T1150.md (99 lines): pages by level and platform (16/17 CASE no platform; 18-24 NOCASE Windows / CASE UNIX; 0-12 and 14 NOCASE; 13 and 15 no page), grid of 30 runs + Java + compiled with the main binary (all NOCASE today), places, neighbours (T1149/T1223/T1236 needed; T0771 for no-platform), affected table corrected per PM note, assumptions A1-A9, cut (slice 1 unix 2.5-3 h now; slices 2-3 after T0771), decisions D-A to D-E. Gate submitted for feasibility-checker; waiting for review. Progress 10: study done (step 1 of 10: study, design, code, unit).
- 2026-12-31 06:20 feasibility-checker: study RETURN (gates.tsv); "Checked" added to studies/T1150.md (A1-A7 proved, A8 open, A9 partly; R1-R5). R1: T1223 slice 3 is not designed, not in work, no task (T1223 code is slices 2a/2b); on main with CASE, unquoted `PROGRAM-ID. sub.` stops UCA082 for CALL "sub" and CALL "SUB", so the affected rows and P6/P7 (remedy "same letters in the CALL") are wrong on the tree the cut names. R2: index/find/export and lint SCP003/SCP004 stay any-case after T1149 slices 1-2 and T1236 slice 1 (T1149 slice 4, T1236 slices 2-4, none designed). R3: T1149/T1223/T1236/T1195 not in main; T1195 in batch 304 despite depends T1150. R4: docs/using/directives.md:57, 719 missed (`$SET CASE` inside a program becomes accepted by does_same under the default), input description names affected; evidence silent on levels 13/15. R5: no row-id range in row-ids.md; 2.5-3 h likely 4-5 h beside T0987 (6 h). D-A(a), D-B(a), D-C(a) recommended; D-D wording needs R1/R2; D-E for follow-up slices only. PM to decide T1223 slice 3 or accept UCA082 stops before design.
- 2026-12-31 06:21 task-investigator: round 2 after return (R1-R5, PM decisions): R1 Today p2 and Affected now say on main with CASE unquoted PROGRAM-ID sub stops UCA082 for CALL "sub" and CALL "SUB" ("same letters" no remedy; T1223 slice 3 is a new task first); R2 reader gap named (index/find/export, SCP003/SCP004, language server still any letters; only check, lint's call rules, data flow and graph follow after T1149/T1236); R3 batches 302/304, T1195 order noted, basis after batch 304; R4 directives.md:57,719 ($SET CASE inside becomes accepted), input description names, json.md:330, evidence silent on 13/15; R5 row ranges MDR 629-642, CALLS 1767-1784, GRF 143-146 named; PM D-A(a), D-B(a), D-C(a) (slice 1 4-5 h; T1223 slice 3 ~2 h first; slices 2-3 after T0771), D-D, D-E recorded; assumptions updated from Checked. Gate resubmitted.
- 2026-12-31 06:22 feasibility-checker: study round 2 PASS (gates.tsv); "Second look" in studies/T1150.md: R1-R5 fixed, D-A(a)..D-E recorded, A10 basis after batch 304, row ranges free here (row-ids.md registration is PM's), mf.txt unchanged (only hashes.tsv regenerates). Points P6-P11 updated in selfcheck/T1150-points.md for round 2. Slice 1 sound; design starts once batch 304 and the new T1223 slice 3 task are in the tree and row ids are registered.

- 2026-12-31 14:30 runtime-engineer: core rule in OptionsSettings::new and mf::case_is_default, unit tests files.rs case_by_platform/MDR-641 guard and options.rs case_is_default_on_unix (local rules green); options_dump hashes regenerated (33 rows changed); docs en/zh/ja: program-names new sections, directives, json, input README, copybooks, status, rule-files, semantic-rules, compatibility 173-174, oo-micro-focus, evidence README+micro-focus, inventory URR031, MF-run/MF.toml comments; tests written: directive_cases MDR-629..642, call_cases/name_letters_cases CALLS-1771..1784 and 251/1335/1337/1353/1354 updates, sql WHENEVER platform unix, semantics data flow, name_letters description, guide_program_names default examples+GRF-143/144; docs local-run 5+3+3 green; check compiling on pool i-0093dd7053ef96046; t1286 still uncommitted in its worktree (41 dirty files), not merged yet; progress 60%
- 2026-12-31 21:15 runtime-engineer: rebased on main 526ab1dd0 (delivery 307 with T1223) as branch t1150-2 (4f2751ee39 + CHAIN rows 9fb63c4820; old t1150 kept; next not merged); includes T1286 code 1bb6a5627; CHAIN with CASE now takes the name as written (CALLS-1855 changes); precheck vs main running
- 2026-12-31 22:10 runtime-engineer: joined tree t1150-2 is one commit fd83f2977 on main (branches t1150, t1150-2-steps kept); found by precheck+binaries and fixed: T1286 had dropped "=== " of calls-001; T1223 file-name cases and MDR-491 assumed NOCASE default; CALLS-1564 now calls sub by file name (no UCA082), CHAIN "SUB" ends the run; precheck test step fails on a selection across call_cases tables (tools defect); precheck --no-tests and workspace tests running
- 2027-01-01 00:53 runtime-engineer: workspace run of fd83f2977 (4 red targets: DIALECT programs not behind column 7, guide examples of levels without storage rules, WHENEVER sql test in Java, CALLS-1429 unquoted name) corrected; rebased on batch308 e7adb9f6de as one commit 07dd626e59 (old: t1150-2-before308); precheck against batch308 and the red tests running
- 2027-01-01 01:14 runtime-engineer: on batch308: precheck of 07dd626e5 ok; sql (interp, java), given_away, name_letters, file_names, directive_cases green; corrected $SET column in CALLS-1782 programs, the cobol.dir example (NOCASE without $SET) and the zh/ja program-names fences; amended, precheck and the two targets running
- 2027-01-01 01:42 runtime-engineer: 140e69e852: precheck against e7adb9f6de ok; call_cases 16/16, guide_program_names 11/11 (tests.log); proof whole; code submitted
- 2027-01-01 01:59 runtime-engineer: return 1 answered in 5de958b9e (one commit on batch308, branch t1150-2): CHAIN in the guide tables with an example and test, CALLS-1783 and 1855, list of the statements which find a program by name in design/mf-case-default.md; precheck ok, guide_program_names 12/12, name_letters 22/22
- 2027-01-01 02:35 runtime-engineer: unit review, missing proof of CALLS-1855 compiled: three cases in name_letters_cases.txt, commit 40f46550d0 on 5de958b9e; 3 of 124 cases, table_and_cases 1/1, design_cases 5/5
## Time
- 2026-12-31 14:00 → 2027-01-01 01:42 runtime-engineer (paused several times; about 4 h of work)
- 2026-12-31 13:04 → 13:24 internal-designer (20 min)
- 2026-12-31 13:41 → 13:47 internal-designer (6 min)
- 2026-12-31 13:54 → 13:58 internal-designer (4 min)
- 2026-12-31 06:06 → 06:08 task-investigator (2 min)
- 2026-12-31 06:20 → 06:21 task-investigator (1 min)

## Result
Code (loop 2): branch t1150-2, one commit on batch308 e7adb9f6de (includes the code of T1286, on which this task is built): 140e69e852. Precheck against e7adb9f6de ok (--no-tests; its test step gives one COBALTITE_CASES list to every table of call_cases). Tests: selfcheck/T1150-logs/tests.log. A workspace run of the commit before the corrections (fd83f2977) had 4 red targets, all corrected and run again.
Affected: Micro Focus, platform unix, level 16 or later or MF alone, without CASE, NOCASE or a rule value: program names are case sensitive (a CALL, CANCEL, SET TO ENTRY or ADDRESS OF PROGRAM in other letters finds nothing); $SET NOCASE behind the first statement is refused. With CASE (also written) a name without quotation marks is as written, no UCA082. What to set: NOCASE, or the same letters. docs/using/program-names.md (en, zh, ja), "The default on UNIX", tested by guide_program_names.
Open: find, export, SCP003, SCP004 and the language server search still take names in any letters; Windows and no platform are later slices.

## Notes for others
- For the PM: register the row ranges MDR 629-642, CALLS 1767-1784, GRF 143-146; create the T1223 slice 3 task (~2 h) before slice 1; hold T1195 (depends [T1149,T1150], in batch 304) or order it; land batches 302 and 304 before slice 1 is based; D-D user notice wording.

## Decisions of the PM, 2026-12-30 12:45
D1: levels 16 and 17 with CASE and no platform named: a point of the policy, not a default for Windows (replaces the decision of 12-29). D2: no platform: only after T0771. D3: the user is told of the stops with UCA082 before slice 1 is merged.
- PM 2026-12-30, tell the user before the merge of slice 1: with T1223 slice 3 the UNIX default CASE gives no UCA082 stop any more; `PROGRAM-ID. sub.` with `CALL "SUB"` then finds nothing (ON EXCEPTION, or the run ends). Table of this task to correct. Needs T1223 slice 3, T1236 slice 1.
- 2026-12-31 13:04 internal-designer: design loop started; read study, points, T1286 design; checking base tree.
- 2026-12-31 13:24 internal-designer: design written and committed e9629fba6 on t1150 (base main e4677d6ce, batch 305; 6 files: design/mf-case-default.md new, mf-names-of-programs.md told, cases MDR-629..642, CALLS-1770..1784 (row-ids says 1767-1769 are T1193), GRF-143..146, RAD-073 and existing rows updated). Selfcheck/T1150-matrix.tsv 257 lines; selfcheck/T1150-design.tsv proof whole; logs selfcheck/T1150-logs/{today,rule-against-rows}.log (model rule file and main binary 12-30 12:41; rows needing the CASE names design or batch 305 say why). docs local-run green (design_cases 5, docs_contents 3, manual_pages 3). Gate submitted for design-reviewer; progress 40: study and design done (of 4 loops).

## Design Result (loop 1)
Design committed e9629fba6 on t1150: design/mf-case-default.md (rule in Settings::new over p64_by_platform edges and platform unix, default before all directives with Evidence::Manual file CASE, does_same, FOLD/DIALECT/NOFOLD, readers, options dump, rules --why D-A, levels 13/15 D-B, Windows/no platform slices, guide pages en/zh/ja and evidence, Programs which change and remedies, Known limits); design/cases rows MDR-629 to MDR-642 (row-ids.md has CALLS 1767-1769 T1193, so CALLS 1770-1784 here), CALLS-1770 to 1784, GRF-143 to 146, RAD-073 updated, CALLS-251, 1335, 1337, 1353, 1354 and MDR-095 changed to ok; design/mf-names-of-programs.md line 10/331 told. Base: main e4677d6ce (origin/main 118f80ca7 after batch 305); the design rests on the CASE names design (t1286) and the post-304 slices read from t1223-files/t1195-set, not merged because their joins conflict. Selfcheck/T1150-matrix.tsv and T1150-design.tsv proof whole; logs today.log and rule-against-rows.log. Open: design review.
- 2026-12-31 13:47 internal-designer: design returned (9 groups, gates 13:41), round 2 fixed and committed 528331864 on t1150 (rebased onto origin/main 9b6e60ca7 with eded90289): rhcdir1r of REUZE Developer 6.0d in reference for level 14 and release notes searched for 13/15; CALLS-251 ok, MDR-095 in Cases; CALLS-1780/1784 fixed; Programs which change unquoted sub before/now and remedies; ISO 1985 family guard + value guard (MDR-638, MDR-641); levels 13/14, Windows/no-platform 12..24, forms WHENEVER DO CALL/prototypes/AS/MAPNAME/TRUNC/entryCallback in rows, matrix (352 lines) and guide; CASE names design conflicts named and which side wins; ProgramNames::OuterCase.value() syntax; D-A rule-files.md, P9 guide sentence, URR031 exact text, doc line numbers, set-platform pages, evidence README KB 3791; MF alone on saved level 24 pages. docs local-run 5+3+3 green; proof whole; rule log appended ISO/levels. Resubmitted gate.
- 2026-12-31 13:58 internal-designer: round 3 commit af394082b on t1150: proof family control line corrected (ISO 1985, duplicate removed), told refs updated; MAPNAME Before/Now fixed (both CALLs found before; CALL "SUB-1" SUB01 not found now) + TRUNC row; CALLS-1770 WHENEVER DO CALL interp only (new platform-unix no-$SET CASE case in interp test, compiled/java read); matrix new-form check/lint/graph cells none with reasons, ACU none, level cells MDR-629..635, CALLS-251 only MF alone; URR031 exact text level 16 ED 2.1 no platform / level 18 ED 2.2 U2 / VC 2.3 U2; KB 3791 post date 2013-02-15; proof reader/valid/log entries for new forms and ISO 1985 added; docs 5+3+3 green; proof whole; resubmitted.
- 2026-12-31 15:47 pm: blocked: code paused on purpose: carry-over of 303/304 has the machines first (user). Goes on when delivery 306 is pushed, on main, not on next; the changes so far are in its worktree.
- 2027-01-01 01:33 pm: seen, at work (stopped 00:35 to 00:50 by the usage limit).
