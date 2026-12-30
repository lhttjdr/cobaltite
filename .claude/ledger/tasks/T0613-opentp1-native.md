---
id: T0613
title: "OpenTP1 in compiled programs"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3
actual_min: 18
progress: 45
state: running
started: 2026-12-31 07:19
updated: 2026-12-31 07:48
worktree: /home/demo/Workspaces/koopa-rs-t0613
branch: t0613
depends: T0589
claims: OpenTP1 runtime (native)
---

## Brief

Piece of the OpenTP1 split: tasks/T0589-opentp1-impl.md (Notes for others, sizes and pages) and tasks/done/T0066-*.md (Result). Builds on T0589 piece 1. Tests name the PCBL pages; docs en/zh/ja (docs/using/input/README.md#opentp1, compatibility row "Hitachi OpenTP1").

## Time
- 2026-12-31 07:19 → 07:25 task-investigator (6 min)
- 2026-12-31 07:26 → 07:27 task-investigator (1 min)
- 2026-12-31 07:27 → 07:32 feasibility-checker (5 min)
- 2026-12-31 07:42 → 07:48 internal-designer (6 min)

## Log

- 2026-12-26 pm: created from T0589's split.
- 2026-12-31 07:24 task-investigator: loop 0 study. Read T0613/T0589/T0066/T0607-T0611/T0614, design/opentp1*.md and cases/opentp1.tsv; probed existing binary on run/compile/Java (run OPEN/CLOSE and described CALL OK; compiled refuses before start exit 3; no description stops at CALL); wrote studies/T0613.md (pages, today, neighbours, affected, assumptions A1-A8, cut S1/S2/S3a/S3b, decisions D1-D5). Size correction: full parity not M/3 h (S1 3 h fits; S1+S2 ~5.5 h; S3 8-12 h more, A6 unproved). Prompt says priority high while file says low; PM to set. progress 30% (study written; waiting gate review).
- 2026-12-31 07:24 task-investigator: gate.py submit T0613 study task-investigator "studies/T0613.md".
- 2026-12-31 07:27 task-investigator: PM decisions applied: D1 S1 only (3 h, M; S2/S3a/S3b later); D2 not-yet features keep whole-description OPENTP1_NOT_YET before start; D3 priority medium; D4 S3 deferred, A6 prototype own task; D5 docs split with T0612. studies/T0613.md updated (cut, Affected, A5/A6, Size, Decisions) and resubmitted at gate.
- 2026-12-31 07:32 feasibility-checker: loop 0, reading only (no build): A1, A2, A7 proved by MQ precedent/Cargo; A3 proved with correction (only opentp1_refused Meta field + VERSION bump; refused_service vacuous under D2; has_sql from Meta.sql); A4 proved by reading (not built), borrow solved by mem::take/clone; A5 proved with D2 predicate notes (whole Mcf, requests=Some([]), dam=[]/tam=[], records in S1); A8 open to pin, mechanism proved, pre-run order [mq]+[opentp1] caveat; A6 deferred. Cut S1 3 h PASS. Wrote selfcheck/T0613-points.md (P1-P13); Checked section added to studies/T0613.md.
- 2026-12-31 07:42 internal-designer: loop 1 design started; read studies/T0613.md, selfcheck/T0613-points.md, code in description/interp/llvm/native, tests, design/opentp1*.md, cases/opentp1.tsv, guide and compatibility docs.
- 2026-12-31 07:48 internal-designer: design S1 written and committed 3e45720f6 on t0613: design/opentp1.md new section "Compiled programs: the single-process base (S1)" (is_single_process predicate, pre-run order with split prepare_mq, CALL hook with shared Arguments, Meta::opentp1_refused + VERSION 56, fail_at default position, opentp1_ends, internal error for Next service variants, tests list); design/opentp1-files.md; cases opentp1.tsv rows OTP-107..125 and compiled column read for S1-covered rows, OTP-001 new text; mf-program-address.tsv PGA-161; docs guide/compat/native en/zh/ja; selfcheck/T0613-matrix.tsv (27 combinations), T0613-design.tsv (proof whole), design-probe.log and design-docs.log (docs tests 5+3+3 passed). gate.py submit T0613 design internal-designer. progress 45% (loop 1 submitted; rows marked compiled read become yes with compiled tests in code loop).

## Result
- Loop 1 design: commit 3e45720f6 on t0613; gate submit 2026-12-31 07:48. Docs tests local: design_cases 5/5, docs_contents 3/3, manual_pages 3/3. Rows OTP-107..125 (free range after OTP-106; no OTP range in row-ids.md).

## Notes for others
