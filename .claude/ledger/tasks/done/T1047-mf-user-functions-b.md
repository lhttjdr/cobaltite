---
id: T1047
title: "Micro Focus user functions part b: recursion (run, compiled), LOCAL-STORAGE, ALTER per activation"
short: "MF 自定义函数：递归（运行+编译）"
state: dropped
priority: high
size: M
estimate_h: 9.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1047
branch: t1047
sprint: 306
depends: [T0966]
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-ir/src/undefined.rs
  - crates/cobaltite-runtime/src/undefined.rs
  - crates/cobaltite-native/src/undefined.rs
  - crates/cobaltite-ir/src/objects.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/reach.rs
  - crates/cobaltite-interp/src/lib.rs
  - crates/cobaltite-llvm/src/emit.rs
  - crates/cobaltite-native/src/programs.rs
  - crates/cobaltite-runtime/src/programs.rs
  - crates/cobaltite-runtime/src/performs.rs
  - crates/cobaltite-rules/unspecified/
  - docs/unspecified-inventory.tsv
  - docs/unspecified-behaviour.md
  - docs/zh/unspecified-behaviour.md
  - docs/ja/unspecified-behaviour.md
  - crates/cobaltite-java/src/Unspecified.java
  - apps/cobaltite-cli/tests/user_function_cases.rs
  - apps/cobaltite-cli/tests/call_cases.txt
  - apps/cobaltite-cli/tests/control_cases.rs
  - apps/cobaltite-cli/tests/control_cases.txt
  - design/mf-user-functions.md
  - design/cases/mf-user-functions.tsv
  - design/control-flow.md
  - design/cases/control-flow.tsv
  - docs/using/functions.md
  - docs/zh/using/functions.md
  - docs/ja/using/functions.md
  - docs/evidence/micro-focus.md
  - docs/evidence/README.md
progress: 20
actual_min: 25
updated: 2026-12-31 21:51
kind: code
phases: [study, design, code, unit]
---

## Brief

Outline in tasks/T0966-*.md and design/mf-user-functions.md (branch t0997-mf-research). Rows, code in run, compiled and Java, graph, guide.

## Log
- 2026-12-31 21:51 wbs-planner: closed as cut, not given up: LOCAL-STORAGE without VALUE: T1340, index of each activation: T1350, ALTER of each activation: T1351, LOCAL-STORAGE in a function: T1344, recursion: T1352. The study (passed) and selfcheck/T1047-points.md stay valid for them; no code was written, branch t1047 has no commit of its own.
- 2026-12-31 12:49 task-investigator: started study (loop 0).
- 2026-12-31 12:55 task-investigator: trials /tmp/t1047 with main binary (12-30 12:41): self-naming function refused "refers to itself"; function with LOCAL-STORAGE refused; plain function runs 00042 in run, Java refuses "user function MYADD in Java"; recursive program with LOCAL-STORAGE runs the same in run and Java; ALTER is not reset per activation in recursive programs (run and Java); LOCAL-STORAGE without VALUE prints blanks (run and Java).
- 2026-12-31 12:58 task-investigator: slices 2 and 3 are NOT built (T1142/T1143 built 1b/1c/1d only): rows 151, 152, 159, 164, 173, 176, 179, 180 need T1200/T1201/T1144; rows 220-222 are prototypes (T1048); recursion bullets and rows 150-180/220-222 exist only in b0567461e on t0997-mf-research.
- 2026-12-31 13:00 task-investigator: studies/T1047.md written (81 lines, 8 sections); estimate 5 h too low, revised 13-16 h in three slices S1-S3 plus roots; origin/main moved to 7422a14af (batch 305) while worktree stays 1b73754d4.
- 2026-12-31 13:05 feasibility-checker: re-cut worktree t1047 1b73754d4 -> origin/main 118f80ca7 (fast-forward, 0 commits ahead; batch 305 and two ledger commits; brief's 7422a14af is an ancestor). Read code on 118f80ca7 and checked pages in reference/ (laz1742952179288, lyz1742953030681, HRLHLHPDF40F, HRCDRHCDIR9I).
- 2026-12-31 13:08 feasibility-checker: RETURN study. Proved A1, A2, A5 (with A3 fix), A6 (T1120 merged, call_cases lines 11893-11945; compiled/Java function depth unrun), A8 (data_of EXTERNAL/GLOBAL, calls.rs:556 USING LS, linkage_item RETURNING). Refuted: A3 (activations.rs:92 argument copy and :102 result temp never call for_the_call; recursion via expression arg F(N-1) and returning item after self-reference are wrong with shared hidden storage); A7 5-6 h for Java (End::Activate has no Java codegen; sharing graph only End::Call; model/lowered order mismatch through lowered_order vs lib.rs:366,380/nest.rs:166; has_program_object/starts/nesting filter assume Program; hidden temps and altered fields not in Java frame). A4 extends to LLVM/native (@alt globals emit.rs:2456,3506, reset at 4391 before every call, never restored; ~2-3 h). Missing: MUF-167 index locality (lower.rs:1999 never adds index counter to local; Java fields not per-call); S1 run-only breaks user_function_cases differs (run and compiled share one expectation; 084/085/103/104 compiled change with semantics/IR); stale 12-30 binary trial "has CALL" (CALL in function built by T1142 slice 1b on main; code TAKEN_IN_FUNCTION includes callStatement); evidence/rows only in b0567461e. Open: MUF-170 no browser/Playwright/WebSearch here; claims not paths. Estimate 15 h -> 20-27 h; recommend S1+S2 one slice, S3 own task, MUF-170 deferred, claims fixed.

- 2026-12-31 13:12 task-investigator: feasibility return read (A3 activations.rs:92,102 without for_the_call; A4 ALTER also in LLVM @alt globals; A7 Java cost; MUF-167 index locality lower.rs:1999; S1+S2 one slice; stale 12-30 binary for 1b-1d; claims paths). studies/T1047.md revised (110 lines): T1047=S1+S2 9.5 h, T1294 Java, MUF-170 deferred, graph 173 deferred, rows MUF-150-180 and 220-222 and recursion evidence copied from b0567461e into §2, assumptions A1-A10 with fixes, claims path list, base 118f80ca7.
- 2026-12-31 13:14 feasibility-checker: re-checked revised study; all return points addressed (A3 fix at activations.rs:92,102; A4 interp+LLVM @alt; A7=T1294; A10 MUF-167; S1+S2 one slice; MUF-170/173 deferred; claims path list). Study PASSED; points written selfcheck/T1047-points.md (P1..P13). Two claims path items for PM before design: guide paths are docs/zh/using/functions.md and docs/ja/using/functions.md (listed docs/using/zh|ja/... do not exist); claims omit crates/cobaltite-ir/src/undefined.rs (and possibly runtime/native undefined.rs) needed by MUF-157 marks. Task title/Brief still mention Java and graph (now T1294/deferred).

## Time
- 2026-12-31 12:49 → 13:01 task-investigator (12 min)
- 2026-12-31 13:09 → 13:12 task-investigator (3 min)
- 2026-12-31 13:01 → 13:09 feasibility-checker (8 min)
- 2026-12-31 13:12 → 13:14 feasibility-checker (2 min)

## Result

Loop 0 study revised and resubmitted: studies/T1047.md (110 lines), after the feasibility return.
- Question: recursion and per-activation state of MF user functions (LOCAL-STORAGE, parameters, result, PERFORM/ALTER) in run, compiled and Java; not prototypes/other sources (T1048), conditions/receivers (T1144), slice 2/3 forms (T1200/T1201).
- Pages: 12.0 laz1742952179288 "always recursive", lyz1742953030681, vuj1742953030512, wcf1742953030910, oph1742953037165; ED 7.0 HRLHLHPDF306, HRLHLHPDF907, HRLHLHPDF40F, HRLHLHCPRO01U955, HRLHLHCPRO01U052; VC 11.0 ja HRLHLHPDFC06; VC 2.3 U2 ja HRLHLHCLANU045F004, HRCDRHCDIR9I. Contradiction with older lrpdfx/lrpdf3 (programs). No page: depth (MUF-169), RECURSECHECK with functions (MUF-170, browser search still due).
- Today: binary trials in /tmp/t1047; code places in grammar, semantics, ir, interp, runtime, llvm/native, java, lint, graph, check with file:line; ALTER not reset per activation (run+Java measured) and LOCAL-STORAGE without VALUE blank (run+Java measured).
- Affected: refused-today run; MUF-157 and ALTER fixes change programs that run today; check --for java changes.
- Assumptions A1-A9 for feasibility-checker; size 13-16 h (estimate 5 h too low); cut S1 run ~3 h, S2 compiled ~2 h, S3 Java ~5-6 h, roots ALTER ~1.5 h, marks ~1.5 h, graph ~2 h, MUF-170 ~1 h; deferred rows listed.
- Decisions D1-D8: scope on slice-1 base; order with T1144 (T1144 first recommended); MUF-157 root; ALTER root; MUF-170 browser search; depth policy; MUF-173 graph; row split + worktree re-cut to origin/main 7422a14af.
- After feasibility return (13:12): T1047 = S1+S2 (run+compiled together, 9.5 h, size M); T1294 = Java (depends T1047); MUF-170 deferred until browser search; MUF-173 graph deferred; claims are a path list; rows/evidence from b0567461e copied into the study §2; assumptions updated (A3 fix: for_the_call in activations.rs:92,102; A4 ALTER missing in interp/LLVM/native; A10 MUF-167 index locality); base 118f80ca7; design starts after T1144 merges into next; T1203 claims ir/calls.rs.

## Feasibility check (loop 0) — RETURN

Worktree re-cut: t1047 fast-forwarded 1b73754d4 -> origin/main 118f80ca7 (0 commits ahead; includes batch 305). Read on 118f80ca7; pages checked in `reference/`.

- **Proved.** A1: `laz1742952179288` "always recursive", `lyz1742953030681`; code: `lower.rs:623-625` `is_recursive` and `objects.rs:427-444` must stop refusing MF functions. A2: program recursion machinery exists in interp (`is_called_again` lib.rs:965-1000, `activation` 990-1006, `enter_program_at` 1429), native (`cbl_activation`/`cbl_local`/`cbl_enter` programs.rs:530-570), Java (`saveFrame`/`restoreFrame`, `startLocalStorage`, `Cobol.nesting` 512 MB stack); `cbl_activates` (programs.rs:487-493) must take `cbl_called_again` checks for functions. A5: `place_returning` / `parameters[last] = result` (lib.rs:1399,1318-1321) works directly and via CALL when caller is active once; needs A3 fix for returning item used after self-reference (MUF-160). A6: T1120 merged; interp/native limits name the unit (`call_cases.txt` 11893-11945 for programs); 10000 fits (`size_of::<Frame>()` few hundred bytes vs `MOST_FOR_CALLS` 1 GiB); compiled and Java function depth not run (open until pool). A8: MUF-171 refusals exist: EXTERNAL/GLOBAL `user_functions.rs:811,813` (covers LS once LS allowed); LS in USING `ir/calls.rs:556` via `copied_parameter`; RETURNING LS via `linkage_item` calls.rs:579-583. A9 MUF-157: marks (`cobaltite-runtime/src/undefined.rs`, `native cbl_no_value`, Java `undefined.rs`) exist; next UCA code is UCA083 (UCA082 is letters CASE).
- **Refuted.** A3: `activations.rs:92` (argument by content copy) and `:102` (result temp) use `temporary()` without `for_the_call`; with shared hidden storage recursion through an expression argument (`F(N-1)`, MUF-150/163) and returning item after self-reference (MUF-160) collide across activations; fix: call `for_the_call` on both (works once `is_recursive` is true). A4: missing in LLVM/native too (`@alt{program}.{paragraph}` globals emit.rs:2456,3506; `activate` resets them at 4391-4393 before every call, never restores; interp `Loaded.altered` 445,1322; Java altered fields not in `saveFrame`). A7 cost: Java S3 is not 5-6 h: `End::Activate` has no codegen (only successors calls.rs:3652, executed.rs:195, nest.rs:359); sharing graph only `End::Call` (sharing.rs:243,481,557,568,691); `behind_programs` order vs model order in lib.rs:366,380, nest.rs:166, lib.rs:456-463; `has_program_object`/`starts`/`nesting` list assume Program (calls.rs:631,328-337, procedures.rs:1362); hidden temps and altered fields not in Java frames (recursion.rs). S1 run-only cut: `user_function_cases.rs::differs` checks run and compiled against one result; S1 changes compiled outcomes of 084/085/103/104 without S2; S1+S2 must be one slice or harness gains per-way expectations.
- **Missing.** MUF-167 index locality is not implemented: `lower.rs:1999` never puts index counters in `local`; Java index fields live in `data.rs:920-940` not per call; also affects recursive programs with an LS index. Study trials with the 12-30 12:41 binary are stale for slice 1b-1d: CALL in a function now works (`TAKEN_IN_FUNCTION` has `callStatement`; MUF-078/103/104 tests on main), so rows 153-155 are not blocked. Recursion evidence/rows only in b0567461e, not main. `claims` is not a path list and omits semantics/ir/native/runtime/tests/design/docs.
- **Open.** MUF-170: no browser/Playwright/WebSearch here, so the browser evidence-search cannot run and the point cannot be registered; defer the row out of T1047. Compiled/Java function depth >=10000 and Java message name unrun.
- **Cut / size.** Total 20-27 h, not 15: S1+S2 (run+compiled) ~8-11 h, S3 Java ~8-12 h (own task or re-estimated), MUF-157 marks ~2-3 h, ALTER root ~2-3 h. T1144 first stands; design edits the same design/docs files, base it on T1144's state; T1203 (review) claims `ir/calls.rs`.

## Notes for others

### Cases ready (manual-researcher, 2026-12-29)

Rows, design and evidence are in commit b0567461e of branch t0997-mf-research (not pushed): `design/cases/mf-user-functions.tsv`, `design/mf-user-functions.md`, `docs/evidence/micro-focus.md#mf-user-functions`. No code; `design_cases` of cobaltite-rules has not run (needs the pool).

- New rows: MUF-150 to 173 (recursion), 174 to 180 (Java), 220 to 222 (Java and graph). "Known limits" of the design page lists the old rows which change with this part: MUF-084, 085, 089, 091, 103, 104, 147, 148.
- Settled: a function is always recursive, with or without LOCAL-STORAGE (lyz1742953030681, laz1742952179288 of Visual COBOL 12.0). LOCAL-STORAGE is needed only for a program called while it is active. No page found gives a depth of recursion.
- To register as points: MUF-157 (LOCAL-STORAGE item without VALUE: "undefined"), MUF-170 (RECURSECHECK with a function without LOCAL-STORAGE).
- Defects of programs, seen with a built binary of another worktree (koopa-rs-t0870-audit-hostvars), not of main:
  - a program with LOCAL-STORAGE which calls itself without end takes all storage and is aborted ("memory allocation of 1879048192 bytes failed", core dump) instead of ending with a message;
  - a LOCAL-STORAGE item without VALUE (PIC X and PIC 9) shows blanks without a word. It is the same point as MUF-157.
- 2026-12-31 13:00 pm: study PM decisions: S1-S3 (run, compiled, Java) on the slice-1 base, rows needing unbuilt slices deferred; T1144 first then T1047; MUF-157 LOCAL-STORAGE marks fixed at source; ALTER per activation fixed inside T1047; MUF-170 browser search first; depth reuses T1120 (>=10000); MUF-173 graph deferred; rows 150-180 here, 181-222 T1048; worktree re-cut to 7422a14af; estimate 5 -> 15 h.
- 2026-12-31 13:15 pm: feasibility returned study (A3 temporaries collide on recursion; A7 Java cost much larger; A4 ALTER in LLVM/native too; MUF-167 index locality; S1/S2 one slice). PM decision: T1047 = S1+S2 (run+compiled, 2 slices together) estimate 9.5 h; T1294 = S3 Java (depends T1047); MUF-170 deferred until a browser search exists; claims must be a file-path list; rows/evidence from t0997-mf-research b0567461e to be brought in; design after T1144 merges into next.
- 2026-12-31 13:20 pm: study PM decisions on §8: MUF-157 fixed at source here; ALTER per activation here; MUF-167 index locality here; depth reuses T1120 (>=10000); rows 150-180 here, 174-180 Java cells in T1294, 181-222 T1048; MUF-170 deferred (no browser); design waits T1144 merged into next.
- 2026-12-31 13:18 pm: study PASSED feasibility; claims fixed (docs/zh|ja paths, undefined.rs files added); title/short for S1+S2; Java is T1294; graph deferred; design starts after T1144 merges into next, base from next.
- 2026-12-31 15:18 pm: blocked: the design waits for T1144 in next (same places of the code); study passed.
