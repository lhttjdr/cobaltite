---
id: T0202
title: Pro*COBOL options batch B1 - accept listing/output/check options, default-only values, reasons+pages for every refusal
owner: procobol-engineer
priority: high (audit 2026-12-22)
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0202-procobol-options-b1
branch: t0202-procobol-options-b1
depends: [T0201]
claims: [crates/cobaltite-rules/src/oracle.rs option handling (~470; NOT input_line_check, which T0194 edits uncommitted), build.rs (~1786 EXEC ORACLE OPTION)]
evidence: tasks/T0201-audit-procobol-cobsql-options.md (Result batch B1, rows and pages; 26ai 14.8.x)
commits: []
updated: 2026-12-22 14:16
started: 2026-12-22 14:16
---
## Brief
Implement audit batch B1 (T0201 Result): replace the generic "not supported: the option X=Y" fallback (oracle.rs:470-471) with per-option decisions: accept options that only touch listing/output/precompile-time checks/speed (ASACC, LNAME, LRECLEN, PAGELEN, ONAME, INAME, FIPS, FILE_ID, STMT_CACHE, LITDELIM, USERID, OUTLINE, PLAN_* ...), accept only the default value for AUTO_CONNECT, CHARSET_PICX/PICN, DATE_FORMAT, DB2_ARRAY, MAX_ROW_INSERT, NLS_LOCAL, PICN_ENDIAN, HOST, check release availability per chosen Pro*COBOL version, every remaining refusal names reason and page; fix the EXEC ORACLE OPTION fallback reason (build.rs:1786); fix stale docs/input.md:1279. Tests per option/value naming pages. Docs en/zh/ja, compatibility table, evidence.md (searched-without-result list from T0201). Box down: write only, no build/commit; report "ready for EC2" with commands.
## Time
- 2026-12-22 14:16 → (open) procobol-engineer
## Log
- 2026-12-22 14:16 procobol-engineer: started; read brief and T0201 Result (B1 rows 1-19, 27, 42); worktree on main bcd69d2bc; box down, write only
## Result
## Notes for others
