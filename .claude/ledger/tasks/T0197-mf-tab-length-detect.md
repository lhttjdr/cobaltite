---
id: T0197
title: MF: format detection never picks tab length 4
owner: grammar-engineer
priority: high (downstream production directives, 2026-12-22)
size: S
estimate_h: 0.25
started: 2026-12-22 13:57
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0197-mf-tab-detect
branch: t0197-mf-tab-detect
depends: [T0195]
claims: [detect.rs (~124)]
evidence: tasks/T0195-mf-production-directives-support.md (Result table, candidates)
commits: []
updated: 2026-12-22 13:57
---
## Brief
T0195 candidate D: SOURCETABSTOP default is 8 on the command line (HRCDRHCDIRCE); make sure format detection never picks tab length 4 for MF unless SOURCETABSTOP"4" is given (detect.rs:124). Test citing HRCDRHCDIRCE. Box down: write code/tests/docs (en/zh/ja, compatibility table), do not build or commit; report "ready for EC2" with exact commands.
## Time
- 2026-12-22 13:57 → (open) grammar-engineer
## Log
- 2026-12-22 13:57 grammar-engineer: started; reading detect.rs and T0195 candidate D
## Result
## Notes for others
