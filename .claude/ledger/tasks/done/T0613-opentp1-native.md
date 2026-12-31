---
id: T0613
title: "OpenTP1 in compiled programs"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3
actual_min: 173
progress: 100
state: merged
started: 2026-12-31 07:19
updated: 2026-12-31 18:02
worktree: /home/demo/Workspaces/koopa-rs-t0613
branch: t0613
batch: 306
depends: T0589
claims: OpenTP1 runtime (native)
kind: code
phases: [study, design, code, unit]
---

## Brief

Piece of the OpenTP1 split: tasks/T0589-opentp1-impl.md (Notes for others, sizes and pages) and tasks/done/T0066-*.md (Result). Builds on T0589 piece 1. Tests name the PCBL pages; docs en/zh/ja (docs/using/input/README.md#opentp1, compatibility row "Hitachi OpenTP1").

## Time
- 2026-12-31 07:19 → 07:25 task-investigator (6 min)
- 2026-12-31 07:26 → 07:27 task-investigator (1 min)
- 2026-12-31 07:27 → 07:32 feasibility-checker (5 min)
- 2026-12-31 07:42 → 07:48 internal-designer (6 min)
- 2026-12-31 07:54 → 07:58 internal-designer (4 min)
- 2026-12-31 07:59 → 08:01 internal-designer (2 min)
- 2026-12-31 08:06 → 09:48 runtime-engineer (102 min)
- 2026-12-31 09:53 → 10:40 runtime-engineer (47 min)

## Log

- 2026-12-31 18:02 pushed with delivery 306 (main 73113778d).

- 2026-12-26 pm: created from T0589's split.
- 2026-12-31 07:24 task-investigator: loop 0 study. Read T0613/T0589/T0066/T0607-T0611/T0614, design/opentp1*.md and cases/opentp1.tsv; probed existing binary on run/compile/Java (run OPEN/CLOSE and described CALL OK; compiled refuses before start exit 3; no description stops at CALL); wrote studies/T0613.md (pages, today, neighbours, affected, assumptions A1-A8, cut S1/S2/S3a/S3b, decisions D1-D5). Size correction: full parity not M/3 h (S1 3 h fits; S1+S2 ~5.5 h; S3 8-12 h more, A6 unproved). Prompt says priority high while file says low; PM to set. progress 30% (study written; waiting gate review).
- 2026-12-31 07:24 task-investigator: gate.py submit T0613 study task-investigator "studies/T0613.md".
- 2026-12-31 07:27 task-investigator: PM decisions applied: D1 S1 only (3 h, M; S2/S3a/S3b later); D2 not-yet features keep whole-description OPENTP1_NOT_YET before start; D3 priority medium; D4 S3 deferred, A6 prototype own task; D5 docs split with T0612. studies/T0613.md updated (cut, Affected, A5/A6, Size, Decisions) and resubmitted at gate.
- 2026-12-31 07:32 feasibility-checker: loop 0, reading only (no build): A1, A2, A7 proved by MQ precedent/Cargo; A3 proved with correction (only opentp1_refused Meta field + VERSION bump; refused_service vacuous under D2; has_sql from Meta.sql); A4 proved by reading (not built), borrow solved by mem::take/clone; A5 proved with D2 predicate notes (whole Mcf, requests=Some([]), dam=[]/tam=[], records in S1); A8 open to pin, mechanism proved, pre-run order [mq]+[opentp1] caveat; A6 deferred. Cut S1 3 h PASS. Wrote selfcheck/T0613-points.md (P1-P13); Checked section added to studies/T0613.md.
- 2026-12-31 07:42 internal-designer: loop 1 design started; read studies/T0613.md, selfcheck/T0613-points.md, code in description/interp/llvm/native, tests, design/opentp1*.md, cases/opentp1.tsv, guide and compatibility docs.
- 2026-12-31 07:48 internal-designer: design S1 written and committed 3e45720f6 on t0613: design/opentp1.md new section "Compiled programs: the single-process base (S1)" (is_single_process predicate, pre-run order with split prepare_mq, CALL hook with shared Arguments, Meta::opentp1_refused + VERSION 56, fail_at default position, opentp1_ends, internal error for Next service variants, tests list); design/opentp1-files.md; cases opentp1.tsv rows OTP-107..125 and compiled column read for S1-covered rows, OTP-001 new text; mf-program-address.tsv PGA-161; docs guide/compat/native en/zh/ja; selfcheck/T0613-matrix.tsv (27 combinations), T0613-design.tsv (proof whole), design-probe.log and design-docs.log (docs tests 5+3+3 passed). gate.py submit T0613 design internal-designer. progress 45% (loop 1 submitted; rows marked compiled read become yes with compiled tests in code loop).
- 2026-12-31 07:58 internal-designer: returned at design review (4 findings + minor); fixed on t0613 a5580cb49: prepare_opentp1 guarded by is_single_process (non-S1 dam/tam not read before D2, step 7 wording, OTP-113 missing-file case); program-names en/zh/ja compiled yes for S1 and README en/zh/ja run and compiled (told search includes plain table no); OTP-121 description errors exit 2 (EBCDIC stays OTP-109 exit 3); run_both drops run's assumed-rules line and rows say program's messages; b.end_position pinned; P11 check_meta_version test plan in design tests, OTP-124 stays no-test until code; SET TO ENTRY/ADDRESS OF PROGRAM section; proof updated (whole), matrix regenerated, docs tests 5+3+3 passed. Resubmitted design.
- 2026-12-31 08:01 internal-designer: design returned round 2 (1 point: native.md en/zh/ja still stated unconditional pre-run order); fixed 5b710923c on t0613: S1 runs opentp1 refused and Files::new (no file) and is never refused at D2; non-S1 skips Files::new and gets D2 before texts_in_ebcdic; matrix line 26 and proof claims/cause updated; docs tests 5+3+3 passed; resubmitted at gate (commit 5b710923c; gate text had placeholder).
- 2026-12-31 09:13 runtime-engineer: pool runs on i-07b1: compiled tests green so far: refuses_before (non-S1, EBCDIC, 18 literal CALLs, description errors), call_by_item+without, pre_run_order, matches_run (all procedures + 27 point cases x 3 levels), policy (main/sub project override), xatmi_tx, no_file (MCF layout fixed), natives old_meta_version_is_refused; program_address none-assert fixed, rerun queued.
- 2026-12-31 08:45 runtime-engineer: loop 2 code: is_single_process, EBCDIC const shared, native args.rs/opentp1.rs (call_kind, refused_call, call, prepare hooks, opentp1_ends), fail_at, Meta VERSION 56 + opentp1_refused + check_meta_version test, emit described_args.rs/opentp1.rs, meta.rs, described.rs order, tests in opentp1.rs/xopen/mod.rs/program_address.rs, cases rows flipped, design tests section; first pool compile of test in progress.

- 2026-12-31 09:49 runtime-engineer: code committed f9e9d066a on t0613; tests in pool: targeted compiled tests green (refuses_before, call_by_item, pre_run_order, matches_run 39.6s, policy, xatmi_tx, no_file, native old_meta_version_is_refused, program_address); precheck of f9e9d066a against 3355bb4ed: ok (commit, text, check 56s, clippy 51s, rules 24s, results 274s, tests 320s: opentp1+program_address 141 passed, description 109, interp 2, llvm 2, native 1); logs in selfcheck/T0613-logs (unit.log, precheck.log); proof T0613-code.tsv whole. gate submit next.
- 2026-12-31 10:20 runtime-engineer: code passed (f9e9d066a, 0 returns); reviewer non-blocking notes addressed in 19f557eff on t0613: compiled_ebcdic_file_0_0 now also runs an EBCDIC program with a literal refused CALL (EBCDIC before CBLDCADT), compiled policy test adds UTP024/UTP025 at default and --unspecified measured/unguaranteed, design tests wording, T0613-code.tsv control lines name per-condition tests; both tests green in pool; code-unit.log/code-precheck.log kept distinct, unit loop (unit tests + docs.log + precheck) running on 19f557eff.

- 2026-12-31 10:40 runtime-engineer: unit loop on 19f557eff (base 3355bb4ed) in pool: opentp1 119 + program_address 22 = 141 passed; description 109 + 14 + 0 passed; interp 2; llvm 2; native 1; docs local design_cases 5, docs_contents 3, manual_pages 3; precheck ok (commit 1s, text 8s, check 92s, clippy 53s, rules 23s, results 361s, tests 231s; rules 46 passed). Logs selfcheck/T0613-logs/{unit.log,docs.log,precheck.log}; code-loop logs code-unit.log/code-precheck.log. gate submit unit.

## Result
- Loop 3 unit: commit 19f557eff on t0613 (base f9e9d066a): EBCDIC-before-literals case, UTP024/UTP025 default and --unspecified levels compiled, design wording; precheck of 19f557eff ok, tests 141+109+2+2+1+46+docs all passed; logs selfcheck/T0613-logs/{unit.log,docs.log,precheck.log}.
- Loop 2 code: commit f9e9d066a on t0613. Tests: precheck ok, 141 + 109 + 2 + 2 + 1 passed, 0 failed. Docs: design/opentp1.md, design/cases/opentp1.tsv (OTP-107..125, OTP-001), design/cases/mf-program-address.tsv (PGA-161), guide/compatibility/native en/zh/ja from design commits. Affected: no program that ran before stops or changes; compiled programs with `[opentp1]` now run S1 descriptions as run (docs/using/input/README.md#opentp1 en/zh/ja); non-S1 descriptions still stop before start with the updated whole refusal; compiled programs from Meta 55 stop with the version message and are recompiled (docs/translation/native.md en/zh/ja). Open: OTP-123 internal error arm stays untested (unreachable under D2); Java unchanged (T0612).
- Loop 1 design: commits 3e45720f6, a5580cb49, 5b710923c on t0613; gate submit 2026-12-31 08:01 (2 returns fixed). Docs tests local: design_cases 5/5, docs_contents 3/3, manual_pages 3/3. Rows OTP-107..125 (free range after OTP-106; no OTP range in row-ids.md).

## Notes for others
