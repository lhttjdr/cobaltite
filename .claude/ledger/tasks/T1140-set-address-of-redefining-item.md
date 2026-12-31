---
id: T1140
title: SET ADDRESS OF an item of LINKAGE that has REDEFINES (IBM, Micro Focus)
short: SET ADDRESS OF 带 REDEFINES 的项
state: doing
priority: high
size: S
estimate_h: 3.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1140
branch: t1140-2
sprint: 306
depends: [T0886]
claims: []
progress: 60
commits: [705d59dc18, ee09f02f74, 61f52cf94e]
started: 2026-12-31 12:48
actual_min: 174
updated: 2026-12-31 18:38
parent: T0886
kind: code
phases: [study, design, code, unit]
---

## Brief

Valid by Enterprise COBOL 6.4 LR p. 443 (any level 01 or 77 of LINKAGE) and Micro Focus HRLHLHPDFC03 formats 3 and 4, refused in every dialect at crates/cobaltite-ir/src/pointers.rs:193 (row CALLS-1145). Taken out of T0886, whose mapping Based.records it builds on. Rows: B (REDEFINES A) the parameter; A the parameter; both; two redefining parameters; neither; ALLOCATE B; BY REFERENCE ADDRESS OF B; run, compiled, Java, graph; GnuCOBOL measured. With only B set A stays refused for IBM (p. 264). See review 4 in tasks/T0886, point 1. Loops of README, Stages.

## Log
- 2026-12-31 12:48 runtime-engineer: started in koopa-rs-t1140 (origin/main 1b73754d4; origin/main moved later to 118f80ca7, ledger only); read T0886 design/calls.md, pointers.rs, one_storage.rs, lower.rs, java pointers/areas/repeated, graph address.rs.
- 2026-12-31 12:51 runtime-engineer: binary trials in /tmp/t1140 (IBM, MF, GC): all SET/ALLOCATE/BY REFERENCE ADDRESS OF B with REDEFINES refused at pointers.rs:192; both_use_a / two_redef_use_c already give UCA078 + the refusal; GC byref_a_param runs today (A abcd B abcd).
- 2026-12-31 12:55 runtime-engineer: pages read: IBM 6.4 LR pp. 22, 225, 261, 264, 313, 443; MF ED 2.1 HRLHLHPDFC03 formats 3-4, HRLHLHPDF307, HRLHLHPDF40K, HRLHLHDPF602, HRLHLHPDF804, HRCDRHCDIR6S. No page forbids SET ADDRESS OF B.
- 2026-12-31 13:00 runtime-engineer: cobc 3.2 measured: a_param `A 1234 B 1234`, neither `B WXYZ`, neither_use_a `A WXYZ B WXYZ`, ALLOCATE B refused (needs BASED), BASED+REDEFINES refused, BY REFERENCE ADDRESS OF B no effect. Compiled/Java baselines work on devbox (LLVM 23, javac 17, runtime classes from generated sources).
- 2026-12-31 13:04 runtime-engineer: study written (studies/T1140.md, ~110 lines); no product code changed; no claims needed.
- 2026-12-31 13:33 runtime-engineer: study revised after feasibility return (§9): basis at origin/main 36deb7891; A1 dialect-qualified (IBM/MF proved, GC refuted as written, GC sharing rule needed); A5 broadened to any LINKAGE REDEFINES storage whose redefining item gets an address while the root is parameter or used (a_param, one_param_redef, alloc_a_param, neither_use_a, SET B then SET A); A13 WS message; slice 1 (IBM/MF 2 h) + slice 2 (GC 1-1.5 h) same branch; estimate 2 -> 3-3.5 h; D1-D5 recorded as decided; T1135 Java files noted.
- 2026-12-31 13:30 feasibility-checker: RETURN (study §9 Checked). Throwaway at origin/main 118f80ca7 with only pointers.rs:190-193 deleted, built on pool i-0093; trials run/compiled/java + cobc 3.2. A1 proved IBM/MF (run/compiled/Java a_param A 1234 B 1234; b_param B 1234) but refuted as written for GC: GC a_param/one_param_redef/alloc_a_param get the false "has to be a whole record, a BASED one or one of the LINKAGE SECTION" (shared (Some(A),_) before is_addressed; is_moved_with_others false under is_not_looked_at). D1 `neither`-only too narrow: cobc sharing also covers a_param/one_param_redef/alloc_a_param/neither_use_a (cobc measured). WS message, A3/A4/A6/A7/A11/A12 proved; A8/A9/A10 reading; MF Java neither refused pre-existing (lib.rs:626); UCA078 alone in MF still UCA067 at CALL. Worktree t1140 fast-forwarded 1b73754d4 -> 36deb7891 (origin/main, ledger only after 118f80ca7); throwaway removed, pool task cleaned.

- 2026-12-31 13:55 internal-designer: design written on branch t1140 based on origin/main 013ca5a52 (fast-forward from 36deb7891): design/calls.md "Setting the address of the item which redefines another" (IBM/MF lift of pointers.rs redefines guard; GC sets/shares_given_address_gc rule; refusals/orders), design/cases/calls.tsv CALLS-1145 and 1180-1199, 1870-1899 (50 rows), guide docs/using/calls.md en/zh/ja (message row, new subsection with tested example, Java paragraph), compatibility checked (no row mentions REDEFINES limitation). Matrix selfcheck/T1140-matrix.tsv 270 combinations; logs today.log, cobc.log (cobc 3.2), rule-against-rows.log (72 subcases 0 mismatches), remedies.log; proof T1140-design.tsv (gate.py proof whole). Committed 489ad5028, return 1 fixed 6135d1e7c, return 2 fixed f172d5f76; docs tests pass; resubmitted to gate.

- 2026-12-31 14:17 internal-designer: design return 1 fixed in 6135d1e7c (t1140): (1) GC b_param_use_a shares A as both_use_a (row 1884/design table/matrix/model: only TAKE); (2) row 1897 byref_plain_d measured cobc 3.2 A abcd D 1234, source/log fixed, matrix cell added; (3) rule model rewritten (rule-model.py copied to logs; structural facts only, storage/place/byte simulation, no expected stored): 75 subcases, 0 disagreements against TSV 52 rows; (4) design/guide sentence qualified: A,B,D share Based only when A has a place; A skipped/not in records when only B has one; (5) matrix 285 cells add 1871/1887/1888/1896/1897/1900, GC byref today runs not old refusal, 1193 Java not supported yet, CICS per-dialect today, ways aligned (rows compiled/java yes only study-verified 1145/1181/1183/1186); (6) CALLS-1194 names ADRE added to both cics-call-address fixtures and .shows line E ne; (7) T1135 join stated in design and rows 1184/1898, guide MF clause removed; (8) guide remedy for subordinate is SET ADDRESS OF whole record; row 1887 USING A C; five paths; 1881 typo; 1196/1896 sources/status fixed; (9) rows 1189/1196 ok/refused with test function call_cases, How::sets wording fixed, proof line numbers updated. Docs tests design_cases 5, docs_contents 3, manual_pages 3 pass; proof whole.

- 2026-12-31 14:30 internal-designer: design return 2 fixed in f172d5f76: (1) design/calls.md qualifies one Based at A (one parameter / A addressed / GC rule), separate UCA078-accepted own Based per parameter and both_b_only A in Area::Parameter; (2) row 1900 situation DISPLAY A B matches model; (3) guide en/zh/ja scopes A refusal to IBM/MF, states GC shares when A is parameter or used, qualifies moving together (one parameter / UCA078 accepted / no place); (4) row 1896 ways read and matrix read. Model 75/0, matrix 285, docs tests pass, proof whole (with cause line).
- 2026-12-31 18:13 runtime-engineer: work moved to main: t1140-2 = 705d59dc18 (one commit on c377f0b92c, built with merge-tree; old branch t1140 kept) + ee09f02f74; `git diff --stat main t1140-2` had only the 17 files of the task.
- 2026-12-31 18:20 runtime-engineer: precheck.sh main on ee09f02f74 ok (278 s; run results 0 changed of 54627; address_beside_parameters+compile+graph_cases 144, micro_focus 245, ir lib 25, rules 46); whole call_cases 13/13; logs selfcheck/T1140-logs/{precheck,unit}.log (code-*.log are the runs before the corrections, red ones included); proof T1140-code.tsv whole.
- 2026-12-31 18:23 design-reviewer: RETURN of the rows changed after the pass (only these read). The expectations of CALLS-1186 to 1189 and 1896 are right: `A is used` is confirmed by cobc 3.2 (`-std=ibm -debug`: "LINKAGE item 'a' (accessed by 'b') not passed by caller"; default and mf end by a signal at the same DISPLAY); 1186-1188 agree with entries.rs:36-60, docs/using/calls.md:529 and CALLS-1158/1159; 1189 with p. 264 and the refusal of CALLS-1184. To correct: (1) control/valid, missed before: GC, USING C1, `SET Q TO ADDRESS OF B`, `IF Q NOT = NULL DISPLAY A`: cobc 3.2 (default, ibm, mf, -debug) shows `Q null`, status 0; Cobaltite (main binary of 12-30; rule on t1140-2 by reading) refuses "A, as it does not have storage of its own"; with ADDRESS OF A it runs. So `sets` in `shares_given_address_gc` is narrower than the measurement: try `addressed` there, or keep the refusal as a `defect` row with its reason; either way a row (guarded, and DISPLAY A unguarded: cobc ends there) and the control. (2) told: design/calls.md:226 names only CALLS-1184 and 1898 for the join with T1135; CALLS-1189 (case calls-1189-mf) has the same Java refusal now. (3) claim: source of CALLS-1896 is an IBM page for a GC row, and its case said "measured" with no log: cite the cobc run, add it to cobc.log; matrix lines 284-286 still say `B is used`.
- 2026-12-31 18:39 runtime-engineer: design redone after the code return (P15 to P17): rule per storage in design/calls.md, rows CALLS-1910 to 1923, guide en/zh/ja, matrix +1242 cells (84 GnuCOBOL cells against cobc, 0 mismatches: selfcheck/T1140-logs/storage-model.log), raw cobc runs in cobc.log; docs tests pass; commit 61f52cf94e, no code changed.
- 2026-12-31 18:42 design-reviewer: RETURN of 61f52cf94e. The rule (one address for a storage) is right and answers P15, P16, P17; p. 264 "if and only if" does refuse D when only B is set. To correct (programs: ~/.cobaltite/scratch-moved/T1140-rev2; run with main's binary of 12-30 12:41, whose UCA078 rule is that of ee09f02f74 by diff): (1) claim/when: the note "SET ADDRESS OF A, then ADDRESS OF B asks no point" is untrue: openA*.cbl (IBM, MF) is refused with UCA078, accepted it shows one address. `Addresses::used` has the operand of ADDRESS OF too, so B counts. design/calls.md "Several parameters": drop the added case (b) and "A itself set ... is as before"; CALLS-1917 is no `defect` by that rule; add a row for the A form. (2) claim/valid: IBM "keeps its address" at a second CALL (design, guide en zh ja, CALLS-1921) is wrong for RECURSIVE, INITIAL, THREAD and methods: LR 6.4 p. 18, PG 6.4 p. 16; p. 18 is also the page for the plain program, not p. 443. (3) claim: "GnuCOBOL has no such program" for G REDEFINES B (CALLS-1915, matrix, storage-model.py) holds for -std=default and cobol2014 only: -std=ibm and mf compile chain.cbl and show B WXYZ A WXYZ. (4) claim: matrix "GC: RETURNING not implemented" is false for a FUNCTION-ID: func.cbl shows "in WXYZ WXYZ"; name what we do there. (5) completeness: CALLS-1920 and 1921 say "not looked at"; no row may. (6) claim: the table "Which items can be used" and the guide leave out EXEC CICS SET(ADDRESS OF) and Micro Focus RETURNING/GIVING ADDRESS OF, which `given` counts. (7) told: GC, address of B only asked, DISPLAY B: main ends with "B is used, but it has no address", the rule makes it "A is used": no row, not in the guide. (8) minor: CALLS-1912, third program (only SET Q TO ADDRESS OF B, DISPLAY A) is refused on main already, not "the code shows A"; CALLS-1900 says "unchanged" though a message goes.

## Time
- 2026-12-31 12:48 → 13:05 task-investigator (17 min)
- 2026-12-31 13:06 → 13:30 feasibility-checker (24 min; loop 0 study returned)
- 2026-12-31 13:31 → 13:34 task-investigator (3 min, study revised after feasibility return)
- 2026-12-31 13:43 → 2026-12-31 13:58 internal-designer (15 min)
- 2026-12-31 14:07 → 2026-12-31 14:21 internal-designer (14 min; design return 1 fixed)
- 2026-12-31 14:24 → 2026-12-31 14:30 internal-designer (6 min; design return 2 fixed)
- 2026-12-31 14:32 → 15:47 runtime-engineer (about 70 min; code, paused by the PM)
- 2026-12-31 17:58 → 18:24 runtime-engineer (about 25 min; move to main, tests)

## Result

Where it stands (2026-12-31 18:39): design 61f52cf94e on t1140-2, submitted for design review; the code (ee09f02f74) does not follow it yet and is not to be merged.
- Affected: none which ran before stops or changes (run results 0 changed). Already refused programs get another message (item with REDEFINES outside LINKAGE); docs/using/calls.md (en, zh, ja), tested.
- For design-reviewer, rows changed after the design pass: CALLS-1896 (`A is used`, not `B is used`: the parameter is named, as CALLS-1133 and 1152); CALLS-1186 to 1188 (compiled refuses the MF CALL with UCA067 accepted, as on main); CALLS-1189 (MF Java unlink refusal for the programs without a parameter A).
- Open: GnuCOBOL, A no parameter but used, B only read (`SET Q TO ADDRESS OF B`, `DISPLAY A`): refused as before; no row, cobc not measured, so the condition `sets` (not `addressed`) has no control test.

Loop 0 study submitted: studies/T1140.md.
- Question: lift the refusal at pointers.rs:191-193 for an item with REDEFINES; which records move for each parameter layout (B param, A param, both, two redefining, neither) and for ALLOCATE B, BY REFERENCE ADDRESS OF B, CICS, MF RETURNING; what stays refused (A with only B set: IBM p. 264, HRLHLHPDF307); graph; GnuCOBOL measured.
- Today: all forms refused before run/compiled/Java in every dialect (same text); GC BY REFERENCE ADDRESS OF B already runs and matches cobc; graph analyze accepts the program (storage_root maps B to A); WS/LS item with REDEFINES refused.
- Assumptions A1-A12 in the study for feasibility-checker; A1-A4 and A9-A11 are the ones the slice rests on.
- Size: one slice for IBM/MF, 2 h, 14 behaviours, 3 dialects + Java + graph. GC `neither` with A used is decision D1 (+1 h if matched to cobc).
- Note: origin/main moved during the session (1b73754d4 -> 118f80ca7, ledger commit only); worktree stays at 1b73754d4.

Feasibility (loop 0) RETURNED: study §9 Checked. Slice 1 IBM/MF works as written (2 h plausible); GC slice must be corrected before design: removing only the refusal leaves GC `a_param`/`one_param_redef`/`alloc_a_param` with a false "has to be a whole record, a BASED one or one of the LINKAGE SECTION" message, and D1 (`neither` only) must become sharing for any LINKAGE REDEFINES storage whose redefining item gets an address while the root is a parameter or used (cobc measured; +1-1.5 h). Slice 1 and GC must ship together or GC must keep a true refusal. MF Java `neither` stays refused (lib.rs:626, pre-existing); MF `UCA078` alone still refused at CALL by UCA067; Java RETURNING/CICS rows need their expected refusal. Worktree t1140 fast-forwarded to origin/main 36deb7891 (ledger only after 118f80ca7); trials on 118f80ca7; throwaway worktree removed and pool task cleaned. T1135 doing touches java pointers.rs/areas.rs; read its design before code.

Study revised after the feasibility return (13:33) and resubmitted:
- A1 dialect-qualified: proved IBM/MF (run/compiled/Java `a_param` `A 1234 B 1234`); refuted as written for GC (B takes A's `Area::Parameter(0)` at `lower.rs:1798`; `is_moved_with_others` false under `is_not_looked_at`), so GC `a_param`/`one_param_redef`/`alloc_a_param` give a false message until GC sharing.
- A5 and D1 broadened (PM): GC shares A/B for any LINKAGE REDEFINES storage whose redefining item gets an address while the root is a parameter or used (`a_param`, `one_param_redef`, `alloc_a_param`, `neither_use_a`, SET B then SET A); cobc measured; slice 1 and GC ship together in one branch.
- A2-A4, A6-A13 updated with the proved results (§9): `b_param`, `both`, two redefining, ALLOCATE, BY REFERENCE, WS message, A12; A8/A9/A10 reading only; MF Java `neither` refused pre-existing (`java/src/lib.rs:626`, T1135); MF UCA078 alone still UCA067 at CALL; Java RETURNING/CICS refusals expected in rows; T1135 design to be read before code.
- Size: slice 1 IBM/MF 2 h + slice 2 GC 1-1.5 h = 3-3.5 h (estimate_h 3.5); worktree at origin/main 36deb7891.

Feasibility (loop 0, second pass) PASS: revised study answers every return point; POINTS P1-P14 in selfcheck/T1140-points.md.

Loop 1 design (internal-designer):
- Base: origin/main 013ca5a52 (branch t1140 fast-forwarded from 36deb7891).
- Design: design/calls.md new subsection "Setting the address of the item which redefines another" (IBM/MF `register_for` lift; GnuCOBOL `Addresses.sets` + `shares_given_address_gc` in one_storage.rs and one condition in lower.rs::storage; refusals that stay; table of GC measured cases; Not yet now only LENGTH OF ADDRESS OF). Guide: docs/using/calls.md, docs/zh/using/calls.md, docs/ja/using/calls.md (message-table row, anchor setting-the-address-of-a-redefining-item with example and output A 1234 B 1234, what stays refused, Java paragraph, changed-message paragraph). Compatibility README en/zh/ja searched: no row states the REDEFINES limitation (unchanged).
- Rows: CALLS-1145 revised; CALLS-1180-1199 and CALLS-1870-1899 (50 rows). CALLS-1194/1195 expect new CICS/MF RETURNING fixture programs; CALLS-1199 graph custom test in graph_cases.rs; CALLS-1198/1889/1890 check --for rows. Tests to be added in code loop: call_cases.txt cases for rows, address_beside_parameters.rs guide test `the_guide_on_setting_the_address_of_a_redefining_item_p443`, graph_cases.rs custom test, CICS fixture extension.
- Matrix: selfcheck/T1140-matrix.tsv (270 combinations). Logs: selfcheck/T1140-logs/today.log (run all dialects + java/compile refusals), cobc.log (cobc 3.2 outputs/refusals), rule-against-rows.log (72 subcases, 0 mismatches), remedies.log. Proof: selfcheck/T1140-design.tsv, gate.py proof T1140 design = whole.

## Notes for others
- runtime-engineer: PM to register ids CALLS-1910 to 1929 for T1140 in row-ids.md (the task's two ranges were full; 1910 to 1923 used).
- runtime-engineer: gate.py lets no designer submit code; I wrote this design, so another engineer submits the code.
- runtime-engineer: on main, unchanged by T1140: USING B C, B and C redefine A, SET ADDRESS OF A, then SET Q TO ADDRESS OF B: no point is asked, and Q is the argument's address, not that of the storage.
- 2026-12-30 04:28 pm: takes over a line of found.md: B | 2026-12-29 | IBM and MF, `LENGTH OF ADDRESS OF x` | refused for any item ("not supported: ADDRESS OF A"); whether a page allows it is not looked at | page to be found | T0886 | 1 | page first; with T1140
- 2026-12-31 13:12 pm: study PM decisions: D1 GC `neither` A-sharing matched to cobc (cobc is the GC oracle: A and B share when A is used; measure and pin); D2 reuse UCA078 unchanged; D3 graph row: custom test in the task rows (no new DFL id); D4 rows for MF RETURNING/CICS/WS-refusal included; D5 LENGTH OF ADDRESS OF separate later task after evidence-search; size 2 h + 1 h GC.
- 2026-12-31 13:36 pm: D1 broadened after feasibility return: GC shares A/B for any LINKAGE REDEFINES storage whose redefining item gets an address while the root is parameter or used (a_param, one_param_redef, alloc_a_param, neither_use_a); slice 1 + GC ship together; estimate 2 -> 3-3.5 h; study revised by investigator and re-checked.
- 2026-12-31 13:33 pm: study revised per PM D1 (broadened GC sharing) and D2-D5: studies/T1140.md §3, §5, §6 (A1-A13, A13 new), §7 (two slices, 3-3.5 h), §8 (decisions recorded); task estimate_h 3.5; resubmitted at the gate for re-check; worktree at origin/main 36deb7891.
- 2026-12-31 15:47 pm: blocked: code paused on purpose: carry-over of 303/304 has the machines first (user). Goes on when delivery 306 is pushed, on main, not on next; the changes so far are in its worktree.
