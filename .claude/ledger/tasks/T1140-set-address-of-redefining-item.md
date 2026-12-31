---
id: T1140
title: SET ADDRESS OF an item of LINKAGE that has REDEFINES (IBM, Micro Focus)
short: SET ADDRESS OF 带 REDEFINES 的项
state: doing
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1140
branch: t1140
depends: [T0886]
claims: []
progress: 20
started: 2026-12-31 12:48
actual_min: 41
updated: 2026-12-31 13:30
---

## Brief

Valid by Enterprise COBOL 6.4 LR p. 443 (any level 01 or 77 of LINKAGE) and Micro Focus HRLHLHPDFC03 formats 3 and 4, refused in every dialect at crates/cobaltite-ir/src/pointers.rs:193 (row CALLS-1145). Taken out of T0886, whose mapping Based.records it builds on. Rows: B (REDEFINES A) the parameter; A the parameter; both; two redefining parameters; neither; ALLOCATE B; BY REFERENCE ADDRESS OF B; run, compiled, Java, graph; GnuCOBOL measured. With only B set A stays refused for IBM (p. 264). See review 4 in tasks/T0886, point 1. Loops of README, Stages.

## Log
- 2026-12-31 12:48 runtime-engineer: started in koopa-rs-t1140 (origin/main 1b73754d4; origin/main moved later to 118f80ca7, ledger only); read T0886 design/calls.md, pointers.rs, one_storage.rs, lower.rs, java pointers/areas/repeated, graph address.rs.
- 2026-12-31 12:51 runtime-engineer: binary trials in /tmp/t1140 (IBM, MF, GC): all SET/ALLOCATE/BY REFERENCE ADDRESS OF B with REDEFINES refused at pointers.rs:192; both_use_a / two_redef_use_c already give UCA078 + the refusal; GC byref_a_param runs today (A abcd B abcd).
- 2026-12-31 12:55 runtime-engineer: pages read: IBM 6.4 LR pp. 22, 225, 261, 264, 313, 443; MF ED 2.1 HRLHLHPDFC03 formats 3-4, HRLHLHPDF307, HRLHLHPDF40K, HRLHLHDPF602, HRLHLHPDF804, HRCDRHCDIR6S. No page forbids SET ADDRESS OF B.
- 2026-12-31 13:00 runtime-engineer: cobc 3.2 measured: a_param `A 1234 B 1234`, neither `B WXYZ`, neither_use_a `A WXYZ B WXYZ`, ALLOCATE B refused (needs BASED), BASED+REDEFINES refused, BY REFERENCE ADDRESS OF B no effect. Compiled/Java baselines work on devbox (LLVM 23, javac 17, runtime classes from generated sources).
- 2026-12-31 13:04 runtime-engineer: study written (studies/T1140.md, ~110 lines); no product code changed; no claims needed.
- 2026-12-31 13:30 feasibility-checker: RETURN (study §9 Checked). Throwaway at origin/main 118f80ca7 with only pointers.rs:190-193 deleted, built on pool i-0093; trials run/compiled/java + cobc 3.2. A1 proved IBM/MF (run/compiled/Java a_param A 1234 B 1234; b_param B 1234) but refuted as written for GC: GC a_param/one_param_redef/alloc_a_param get the false "has to be a whole record, a BASED one or one of the LINKAGE SECTION" (shared (Some(A),_) before is_addressed; is_moved_with_others false under is_not_looked_at). D1 `neither`-only too narrow: cobc sharing also covers a_param/one_param_redef/alloc_a_param/neither_use_a (cobc measured). WS message, A3/A4/A6/A7/A11/A12 proved; A8/A9/A10 reading; MF Java neither refused pre-existing (lib.rs:626); UCA078 alone in MF still UCA067 at CALL. Worktree t1140 fast-forwarded 1b73754d4 -> 36deb7891 (origin/main, ledger only after 118f80ca7); throwaway removed, pool task cleaned.

## Time
- 2026-12-31 12:48 → 13:05 task-investigator (17 min)
- 2026-12-31 13:06 → 13:30 feasibility-checker (24 min; loop 0 study returned)

## Result

Loop 0 study submitted: studies/T1140.md.
- Question: lift the refusal at pointers.rs:191-193 for an item with REDEFINES; which records move for each parameter layout (B param, A param, both, two redefining, neither) and for ALLOCATE B, BY REFERENCE ADDRESS OF B, CICS, MF RETURNING; what stays refused (A with only B set: IBM p. 264, HRLHLHPDF307); graph; GnuCOBOL measured.
- Today: all forms refused before run/compiled/Java in every dialect (same text); GC BY REFERENCE ADDRESS OF B already runs and matches cobc; graph analyze accepts the program (storage_root maps B to A); WS/LS item with REDEFINES refused.
- Assumptions A1-A12 in the study for feasibility-checker; A1-A4 and A9-A11 are the ones the slice rests on.
- Size: one slice for IBM/MF, 2 h, 14 behaviours, 3 dialects + Java + graph. GC `neither` with A used is decision D1 (+1 h if matched to cobc).
- Note: origin/main moved during the session (1b73754d4 -> 118f80ca7, ledger commit only); worktree stays at 1b73754d4.

Feasibility (loop 0) RETURNED: study §9 Checked. Slice 1 IBM/MF works as written (2 h plausible); GC slice must be corrected before design: removing only the refusal leaves GC `a_param`/`one_param_redef`/`alloc_a_param` with a false "has to be a whole record, a BASED one or one of the LINKAGE SECTION" message, and D1 (`neither` only) must become sharing for any LINKAGE REDEFINES storage whose redefining item gets an address while the root is a parameter or used (cobc measured; +1-1.5 h). Slice 1 and GC must ship together or GC must keep a true refusal. MF Java `neither` stays refused (lib.rs:626, pre-existing); MF `UCA078` alone still refused at CALL by UCA067; Java RETURNING/CICS rows need their expected refusal. Worktree t1140 fast-forwarded to origin/main 36deb7891 (ledger only after 118f80ca7); trials on 118f80ca7; throwaway worktree removed and pool task cleaned. T1135 doing touches java pointers.rs/areas.rs; read its design before code.

## Notes for others
- 2026-12-30 04:28 pm: takes over a line of found.md: B | 2026-12-29 | IBM and MF, `LENGTH OF ADDRESS OF x` | refused for any item ("not supported: ADDRESS OF A"); whether a page allows it is not looked at | page to be found | T0886 | 1 | page first; with T1140
- 2026-12-31 13:12 pm: study PM decisions: D1 GC `neither` A-sharing matched to cobc (cobc is the GC oracle: A and B share when A is used; measure and pin); D2 reuse UCA078 unchanged; D3 graph row: custom test in the task rows (no new DFL id); D4 rows for MF RETURNING/CICS/WS-refusal included; D5 LENGTH OF ADDRESS OF separate later task after evidence-search; size 2 h + 1 h GC.
- 2026-12-31 13:36 pm: D1 broadened after feasibility return: GC shares A/B for any LINKAGE REDEFINES storage whose redefining item gets an address while the root is parameter or used (a_param, one_param_redef, alloc_a_param, neither_use_a); slice 1 + GC ship together; estimate 2 -> 3-3.5 h; study revised by investigator and re-checked.
