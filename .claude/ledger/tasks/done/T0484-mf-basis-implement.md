---
id: T0484
title: "MF BASIS in preprocessing (T0464-a2)"
owner: grammar-engineer
priority: high
size: L
estimate_h: 2.5
actual_min: 52
progress: 100
started: 2026-12-25 12:27
updated: 2026-12-25 13:21
state: merged
worktree: ../koopa-rs-t0484-mf-basis
branch: t0484-mf-basis
depends: T0483, T0480
claims: preprocessing (BASIS), tests, docs
commits: 948d34d19, 58f49c003
---

## Brief

Subtask T04840 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time

- 2026-12-25 12:27 → 13:09 grammar-engineer (42 min)
- 2026-12-25 13:12 → 13:22 grammar-engineer (10 min, review fixes)

## Log

- 2026-12-25 pm: created from the T0464 split.
- 2026-12-25 12:27 grammar-engineer: started; read brief, PM decisions, T0483 Result.
- 2026-12-25 12:35 grammar-engineer: read pages (VXx5lDb2L5_aJr7hhpO9UQ, vTyNVv4/XgQvFV/Eyib1h of 12.0, HRLHLHCOMP0C/0D, HRLHLHCPRO01U979 of ED 2.1, COBCH0019 en/ja) and the pipeline. Level note: T0483/PM say "level 19 = 5.0", but MICRO_FOCUS_PRODUCTS (cobaltite-rules lib.rs) has 3.0/4.0 = 19, 5.0 = 20; the decision's products (2.1-4.0 refused, 5.0 on required) are kept, so the cut is level < 20. Design: line-level edit before the splitter (new parser stage basis.rs), points in USR (source) + UDI061 (level). Size: L, not M; remaining estimate ~4.5 h. progress 10 (steps: design, code, registry, tests, docs, EC2 runs, commit).
- 2026-12-25 12:50 grammar-engineer: code: new stage crates/cobaltite-parser/src/preprocessing/basis.rs (BasisEdit replaces the control file by the edited subject before the splitter; BasisFindings pass-through above the stack carries errors/notices, as StackOfSources pops the exhausted edit source); P(BASIS) accepted from outside (options.rs), refused in $SET and with options; copy_include no longer says "not supported" when the mechanism is on. Points: UDI069 (renamed from UDI061: T0496 registers UDI061-068) and USR003-USR010; Unspecified.java regenerated. Cargo.lock: cobaltite-rules added to cobaltite-parser deps by hand (--locked check passes).
- 2026-12-25 13:01 grammar-engineer: EC2: check --workspace --tests clean; parser basis 12/12, dialects 157/157; rules lib 79/79, unspecified 20/20, manual_pages 3/3; java unspecified 2/2; backend basis 1/1; diagrams 10/10 with COBALTITE_WRITE_OVERVIEW=1, pages unchanged (only LF/CRLF). Golden full, semantics/interp, NIST running. progress 80.
- 2026-12-25 13:07 grammar-engineer: golden full 3/3 (cobol85 510/510, cobol85_pp 459/459, 0 differ), semantics+interp all result lines ok (0 failed), NIST sample 5/5. Committed 948d34d19. EC2 target/tmp and release removed; ec2.md line removed. progress 100.
- 2026-12-25 13:22 grammar-engineer: review fixes 58f49c003. (1) The statement columns 1-6/66/72 now come from the splitter's columns, i.e. bytes of the source where MF counts bytes (Shift_JIS DBCS = 2), with the DBCS start column rule of ProgramArea. There is a unit test and a Shift_JIS parser test (DBCS seq number, ABC in cols 73-75 on BASIS and DELETE lines, DBCS VALUE). (2) Apostrophes: the BASIS pages (2.1 HRLHLHCOMP0D, 12.0 vTyNVv4) say only "enclosed in quotation marks". The manual lists quotation mark and apostrophe as two characters (HRLHLHCLANU002), and nonnumeric literals use "quotation marks or apostrophes" (HRLHLHCLANU014F001). So the pages do not take apostrophes, and the refusal is kept; the message and a test cite both pages. (3) Docs: compatibility-notes/diagrams.md describes the mechanism (en/zh/ja); unspecified-behaviour.md counts 286 (UDI 41, USR 10). EC2: check clean, parser basis 13/13, lib basis 3/3, dialects 157/157, rules manual_pages 3, unspecified 20. Golden is not rerun: only the BASIS statement lines changed, and they are read only with P(BASIS).

## Result

- 948d34d19 on t0484-mf-basis: the BASIS mechanism (Visual COBOL 12.0 VXx5lDb2L5_aJr7hhpO9UQ; ED 2.1 HRLHLHCOMP0C/0D/0E/0F). With PREPROCESS(BASIS)/P(BASIS) from outside the source and preprocessing on, the new stage crates/cobaltite-parser/src/preprocessing/basis.rs reads the edit control file, reads the subject file named by BASIS, and applies INSERT/DELETE before the line splitter. A BasisFindings stage sits above the stack, and its errors fail the parse, so nothing runs after a refusal. P(BASIS) in a $SET, or with options, is refused (options.rs). Without the directive, BASIS/INSERT/DELETE still get the "needs PREPROCESS(BASIS)" message (copy_include.rs).
- Points (default refuse; tests at the default and at a non-default level, in crates/cobaltite-parser/tests/basis.rs, plus a ParserSettings test in crates/cobaltite-backend/tests/backend.rs):
  - UDI069: BASIS below 5.0 (MFLEVEL < 20); unguaranteed runs it as from 5.0 on.
  - USR003: relative file-name literal; resolved against the working folder.
  - USR004: text-name file.
  - USR005: number missing from the subject.
  - USR006: subject out of order; always refused.
  - USR007: lines before the first edit.
  - USR008: another preprocessor too.
  - USR009: sequence error after COBCH0019; always refused.
  - USR010: no BASIS statement on line 1; left unedited.
- Docs en/zh/ja:
  - using/input/README.md: new section "The BASIS mechanism of Micro Focus".
  - unspecified-behaviour.md: the registry rows.
  - dialects/compatibility/options.md and README.md.
  - evidence/README.md: points to the new section.
  - The todo item is removed.
- Diagram specs HRLHLHCOMP01/03/12IMG: the reasons are updated. The overview was regenerated and did not change.
- Tests: check 0 warnings; parser basis 12/12, dialects 157/157; rules lib 79, unspecified 20, manual_pages 3; java unspecified 2; backend basis 1; diagrams 10; golden full 3/3 (510+459, 0 differ); semantics+interp green; NIST sample 5/5. Not run: the full workspace suite and full NIST (batch).
- Review fixes in 58f49c003: statement columns are now counted in bytes of the source (there is a Shift_JIS test). The apostrophe refusal is kept, citing HRLHLHCLANU002 and HRLHLHCLANU014F001. The stale lines in diagrams.md and in the count of unspecified-behaviour.md are fixed.

## Notes for others
- 2026-12-25 12:09 pm: T0483 done (372893e47, Result has the build plan). PM decisions by the UB policy (2026-12-24), no user question needed: (1) BASIS below level 19 (2.1-4.0, no page names it there) = registered unspecified point, default refuse, unguaranteed = run as at 19+; PREPROCESS(BASIS) required from 5.0 as the pages say. (2) relative file-name literal resolution = registered point, default refuse, unguaranteed = working directory. Other unspecified items in T0483 Result likewise points. Depends on T0480 (claims crates/cobaltite-parser); dispatch after T0480 merges.
- 2026-12-25 12:27 pm: dispatched (deps merged in batch 256, main f0f88393e).
- 2026-12-25 13:09 grammar-engineer: for the merger:
  - Codes: UDI069 and USR003-USR010. T0496 registers UDI061-068 in crates/cobaltite-rules/unspecified/directives.toml, so a textual conflict there (and in docs/*unspecified-behaviour.md and Unspecified.java) is expected. Keep both sides and regenerate Unspecified.java with COBALTITE_WRITE_UNSPECIFIED=1.
  - Cargo.lock: the cobaltite-rules dependency of cobaltite-parser was added by hand; `--locked` passes.
  - Level: the PM note says "level 19 = 5.0", but MICRO_FOCUS_PRODUCTS gives 5.0 = 20. The products of the decision (2.1-4.0 point, 5.0 on required) are implemented, so the cut is MFLEVEL < 20.
- 2026-12-25 13:08 pm: 948d34d19 verified; review dispatched.
- 2026-12-25 13:14 pm: review: code passes; 2 stale doc lines + byte columns for Shift_JIS (basis.rs:224/229) + apostrophe check. Sent back.
- 2026-12-25 13:23 pm: fixes verified 58f49c003, clean tree; re-review sent to a533635a0bc87d860.
- 2026-12-25 13:24 pm: re-review PASS (a533635a0bc87d860) on 58f49c003; golden rerun not needed (basis.rs only, P(BASIS) external). Non-blocking: Shift_JIS test subtracts usize (72 - SEQ.len() - statement.len()), panics on long temp paths (Windows); blank line after BASIS refused as USR007; CFG/DFD/formatter/LSP with subject-file tokens unchecked. ready-to-merge, batch 259.
- 2026-12-25 13:43 merge agent: merged in batch 259 (58f49c003), full-merge4 green (259 binaries 3492/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 98, mq 21); conflicts with T0496 resolved, registry 300 (UDI 49, USR 10); main cd52e41c3 pushed.
- 2026-12-25 13:44 pm: merged in batch 259 (main cd52e41c3), closed.
