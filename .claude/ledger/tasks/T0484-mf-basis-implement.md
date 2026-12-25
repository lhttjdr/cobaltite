---
id: T0484
title: "MF BASIS in preprocessing (T0464-a2)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
started: 2026-12-25 12:27
updated: 2026-12-25 12:27
state: running
worktree: ../koopa-rs-t0484-mf-basis
branch: t0484-mf-basis
depends: T0483, T0480
claims: preprocessing (BASIS), tests, docs
---

## Brief

Subtask T04840 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time

- 2026-12-25 12:27 → (open) grammar-engineer

## Log

- 2026-12-25 pm: created from the T0464 split.
- 2026-12-25 12:27 grammar-engineer: started; read brief, PM decisions, T0483 Result.
- 2026-12-25 12:35 grammar-engineer: read pages (VXx5lDb2L5_aJr7hhpO9UQ, vTyNVv4/XgQvFV/Eyib1h of 12.0, HRLHLHCOMP0C/0D, HRLHLHCPRO01U979 of ED 2.1, COBCH0019 en/ja) and the pipeline. Level note: T0483/PM say "level 19 = 5.0", but MICRO_FOCUS_PRODUCTS (cobaltite-rules lib.rs) has 3.0/4.0 = 19, 5.0 = 20; the decision's products (2.1-4.0 refused, 5.0 on required) are kept, so the cut is level < 20. Design: line-level edit before the splitter (new parser stage basis.rs), points in USR (source) + UDI061 (level). Size: L, not M; remaining estimate ~4.5 h. progress 10 (steps: design, code, registry, tests, docs, EC2 runs, commit).

## Result

## Notes for others
- 2026-12-25 12:09 pm: T0483 done (372893e47, Result has the build plan). PM decisions by the UB policy (2026-12-24), no user question needed: (1) BASIS below level 19 (2.1-4.0, no page names it there) = registered unspecified point, default refuse, unguaranteed = run as at 19+; PREPROCESS(BASIS) required from 5.0 as the pages say. (2) relative file-name literal resolution = registered point, default refuse, unguaranteed = working directory. Other unspecified items in T0483 Result likewise points. Depends on T0480 (claims crates/cobaltite-parser); dispatch after T0480 merges.
- 2026-12-25 12:27 pm: dispatched (deps merged in batch 256, main f0f88393e).
