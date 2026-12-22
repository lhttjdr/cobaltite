---
id: T0212
title: MF NCHAR"2" phase 2 - run-time converting MOVE (spaces, DBCS pairs), remaining NCHAR cases
owner: runtime-engineer
priority: high (downstream production)
size: L
estimate_h: 1.5
actual_min: 71
progress: 100
state: merged
worktree: ../koopa-rs-t0212-mf-nchar2-runtime
branch: t0212-mf-nchar2-runtime
depends: [T0210]
claims: [ir move kinds, runtime moves, native, java for NCHAR]
evidence: tasks/T0207-mf-nchar2-research.md; tasks/T0210-mf-nchar2-accept.md (Open list, todo.md entry)
commits: [0ce2d645b]
updated: 2026-12-22
---
## Brief
Replace T0210's compile-time refusal of MOVE alphanumeric/alphabetic/group -> PIC N with the run-time rule (HRLHLHEDBC0Y): x"20" -> DBCS space, DBCS pairs copied, any other SBCS byte refuses at run time (literal: compile time); interp, native, Java alike. Then the remaining cases from T0210 Open: NCHAR with explicit DBCS directive, UTF-8 locale refusal, USAGE NCHAR, NCHAR-EDITED / (refused, Shift-JIS value invalid) and 0, QUOTE under APOST, ACCEPT formats 4/5, IS JAPANESE — each executed per page or refused. Tests per T0207 list; docs en/zh/ja; remove the todo.md entry.
## Time
- 2026-12-22 15:33 → 16:15 runtime-engineer (42 min)
- 2026-12-22 16:22 → 16:27 runtime-engineer (5 min)
- 2026-12-22 16:50 → 17:14 runtime-engineer (24 min)
## Log
- 2026-12-22 15:33 runtime-engineer: started; box down and not approved: code, tests, docs only, uncommitted
- 2026-12-22 15:45 runtime-engineer: table search again: SE 4.0 SP2 ja classic atedbc/atdbcs/atexam/prnals/prcblr, SE22 books/atedbc, SE40 atedbc, class library clchar1p/cldbar3b (asDoubleByte: empty Purpose), PCW 1.1 sources (no dbcsarry.cbl), local reference/micro-focus grep (en/ja): no table. Wayback CDX offline again; DDG/Bing not usable from curl. NE40/50/51 roots 403/404. Record goes to evidence.md
- 2026-12-22 15:55 runtime-engineer: decisions from pages: VC sends NCHAR literals to the DBCS chapter (HRLHLHEDBC01S010 -> S015, U777), so quoted DBCS-only VALUE and ZERO/HIGH/LOW/QUOTE VALUE stay refused (NE 5.1 WP1 differs, said in the message); IS JAPANESE refused (valid pairs not told; NE 5.1 vs VC differ on spaces); ACCEPT format 1 refused (padding not told)
- 2026-12-22 16:06 runtime-engineer: code done: runtime Kind::Dbcs third field Option<NcharCode>, DbcsForm::Edited(Vec<Option<[u8;2]>>), nchar_converted + 2 Faults; ir check_nchar_move/nchar_literal (S1, S2, G1-G5), nchar_kind (USAGE NCHAR, NCHAR-EDITED B/0, / in EUC, SJIS / and NODBSPACE B refused), VALUE message HRLHLHEDBC0P, UTF-8 message (white paper), ACCEPT/IS JAPANESE/screen messages; java refuses USAGE NCHAR items; native via shared runtime (kinds table). Tests written: runtime unit test, 5 new + 4 changed interp tests, java test, compile test nchar2-move-mf (Shift JIS). Size: L, not M; remaining ~1 h (docs) + EC2 round. progress 60 (code+tests of brief items; docs and EC2 run open)
- 2026-12-22 16:15 runtime-engineer: docs done: compatibility.md NCHAR section rewritten (MOVE table G1-G5/S1/S2, what stays refused) en/zh/ja, Java bullet en/zh/ja, evidence.md search record (T0212) en/zh/ja, todo.md NCHAR entry down to INITIALIZE REPLACING NCHAR. Version tables: no NCHAR cell, unchanged. Nothing built or committed (box down). progress 80 (code, tests, docs written; EC2 run, fixes and commit open, ~0.5 h + one EC2 round)
- 2026-12-22 16:22 reviewer: pre-build review, changes requested: PIC NBN0 and N/N without USAGE get Usage::National (semantics build.rs:1483 maps only Category::National to Display1), so the NCHAR branch of national_kind (usage == Display1 && has_n) misses them; nchar2_justified_and_edited_hrlhlhedbc0n fails, E in compile test nchar2-move-mf is not NCHAR-EDITED, Java does not refuse them. SJIS/EUC detection, G1-G5/S1/S2, literal conversion, native via move_to, harness with a fault: OK.
- 2026-12-22 16:27 runtime-engineer: review fixes (uncommitted): 1) semantics build.rs: under NCHAR (n_is_dbcs) Category::NationalEdited without USAGE becomes Display1, so PIC NBN0 / N/N are NCHAR-EDITED; Java is_wide (Display1) refuses them, java test extended with E PIC NBN0. 2) runtime: new faults NcharEucKatakana (8E + A1-DF) and NcharEucThreeBytes (8F + 2), messages give the size; unit test and interp EUC case. 3) MOVE CORRESPONDING goes through move_to -> check_micro_focus_dbcs_move -> check_nchar_move (dbcs_space() of the NCHAR-EDITED sender is Some), so S1 already applies; pinned by new test nchar2_move_corresponding_hrlhlhedbc0y. Docs en/zh/ja: first NCHAR bullet (NCHAR-EDITED without USAGE), EUC sizes and CORR line.
- 2026-12-22 17:10 runtime-engineer: EC2 round 1: cargo check clean (0 warnings); -p cobaltite-semantics -p cobaltite-interp -p cobaltite-runtime -p cobaltite-ir all green except nchar2_move_corresponding (the place of a CORR pair was named after the group: "A is NCHAR-EDITED"). Fixed in ir corresponding(): each pair is named by its own item. Java nchar_in_groups (USAGE NCHAR in groups without the directive) failed against the new is_wide: Java now refuses USAGE NCHAR/JAPANESE only under NCHAR (docs en/zh/ja Java bullet say so). Rerun: interp/ir green, java/rules/cli compile running.
- 2026-12-22 17:14 runtime-engineer: EC2 round 2 green: cargo check --workspace --tests 0 warnings; -p cobaltite-interp -p cobaltite-ir all ok (49 binaries ok after the CORR fix); -p cobaltite-java all ok; rules manual_pages 2/2; cli compile compiled_programs_do_what_run_does 1/1 (no Skipped, nchar2-move-mf included). Round 1 had semantics and runtime green. Committed 0ce2d645b; target/tmp deleted. progress 100
## Result
Committed 0ce2d645b (tested green, see log 17:14). Run-time NCHAR MOVE (HRLHLHEDBC0Y G1-G5, S1, S2) in runtime moves.rs (nchar_converted, faults NcharSingleByte/NcharHalfCharacter), ir statements.rs/national.rs/lower.rs; USAGE NCHAR/JAPANESE and NCHAR-EDITED B, 0, / (EUC) run; refused with pages: quoted DBCS-only and figurative VALUE/MOVE (NE 5.1 WP1 vs VC 11.0 differ), IS JAPANESE, ACCEPT formats 1/4/5, / in Shift JIS, B under NODBSPACE, UTF-8 locale, Java for any NCHAR item. dbcs_given comment cites HRCDRHCDIR4E (only change in options.rs). VALUE message cites HRLHLHEDBC0P.
EC2 tests run (all green): cargo check --locked --workspace --tests; -p cobaltite-semantics (build.rs usage change); -p cobaltite-runtime --lib moves; -p cobaltite-ir --lib; -p cobaltite-interp --test micro_focus_dbcs --test micro_focus; -p cobaltite-java --test micro_focus nchar; -p cobaltite-cli --test compile nchar2 (native, needs clang); -p cobaltite-rules --test manual_pages. Then commit (code+tests+docs in one commit).
## Notes for others

## Notes for others (pm 15:16)
- From T0210 delta review: cite HRCDRHCDIR4E (LANGLEVEL default 24 sets DBCS"3") in the dbcs_given comment (options.rs:68) and the compatibility line, as the reason dialect-implied DBCS does not conflict with NCHAR. Remaining open items: tasks/T0210-mf-nchar2-accept.md Result + docs/todo.md.
- From batch 199 merge (merge-tester 15:27): under NCHAR"2" a quoted VALUE on an NCHAR item now gets the T0193 message saying NCHAR literals need the NCHAR directive, wrong when NCHAR is set. Needs its own message citing HRLHLHEDBC0P.

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).

- 2026-12-22 16:16 pm: written; pre-build review dispatched. blocked: EC2.

- 2026-12-22 16:22 pm: pre-review changes requested (NCHAR-EDITED without USAGE not NCHAR; EUC message size; MOVE CORR S1). Sent back; build.rs claim added.

- 2026-12-22 16:38 pm: pre-review fixes done (NCHAR-EDITED, EUC sizes, MOVE CORR test). blocked: EC2.

- 2026-12-22 16:50 pm: box up (approved); EC2 tests + commit, target 17:40.

- 2026-12-22 17:13 pm: 0ce2d645b verified, tests green. Post-review changes small (MOVE CORR pair names; Java refusal only under NCHAR, same as run) -> ready-to-merge.

- 2026-12-22 17:50 pm: merged in batch 200 (main 6b0d4db83, pushed).
