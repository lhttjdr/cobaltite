---
id: T0194
title: Pro*COBOL feedback - multibyte/tab refusals only where grounded; COPY items not host candidates
owner: procobol-engineer
priority: high (user feedback 2026-12-22)
size: M
estimate_h: 0.75
actual_min: 0
progress: 5
state: running
worktree: ../koopa-rs-t0194-procobol-feedback
branch: t0194-procobol-feedback
depends: [T0189]
claims: [crates/cobaltite-rules/src/oracle.rs (or wherever oracle.rs:257-346 is), crates/cobaltite-cobol/src/compiler_directives.rs (~603), resolve.rs host_candidates (~925)]
evidence: tasks/T0189-feedback-procobol-mbcs-tab-host-whenever.md (Result, Notes): PCB-00403 (A96525-01 p.43-19; E17766-03 p.108-15), GUID-EA15DD4C, GUID-0499C071
commits: []
updated: 2026-12-22 13:47
---
## Brief
From T0189 Result: (1) multibyte char across an area boundary inside EXEC SQL: refuse only at 6/7, 7/8 and 72/73 inside a literal or word; comment lines in a block and text inside SQL comments are not checked. (2) Tab after col 7 of a comment line accepted; tab in SQL text stays refused. (3) host_candidates: items defined only in COPY members are not host-variable candidates (Pro*COBOL does not parse COPY, GUID-0499C071; consistent with T0178's refusal of host variables declared in COPY), so a name with one source definition plus COPY definitions is not ambiguous. WHENEVER DO PERFORM of a missing section stays refused (no change). Tests name pages; preprocessing change → golden full on EC2 later. Docs en/zh/ja (input.md, compatibility.md, evidence.md from T0189 draft). Box down: write, do not build or commit; report "ready for EC2" with commands.
## Time
- 2026-12-22 13:47 → (open) procobol-engineer
## Log
- 2026-12-22 13:47 procobol-engineer: started; read T0189 Result, worktree on bb3aa4898.
## Result
## Notes for others
