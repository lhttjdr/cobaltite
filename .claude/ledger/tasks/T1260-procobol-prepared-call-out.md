---
id: T1260
title: "Pro*COBOL: a prepared CALL P(:A) with OUT gives nothing back, SQLCODE 0"
short: "Pro*COBOL：预编译的 CALL 取不回 OUT 参数"
state: running
priority: high
size: M
estimate_h: 4
depends: []
claims: []
branch: t1194-sql
batch: 304
progress: 25
updated: 2026-12-30 19:16
---

## Brief

Found by the study of T1194: tried with the interpreter; database and Java by reading. EXECUTE USING, OPEN USING, DESCRIBE BIND, methods 2 to 4.

## Time

- 2026-12-30 18:32 → 2026-12-30 18:50 feasibility-checker (check and design; T1260, T1194 and T1250 in this time)
- 2026-12-30 18:56 → 2026-12-30 19:08 feasibility-checker (designs after the return; all three in this time)
- 2026-12-30 19:12 → 2026-12-30 19:14 feasibility-checker (second return; T1260 and T1250 in this time)
- 2026-12-30 19:16 → (open) procobol-engineer (code; T1194 and T1260 in this time)

## Log
- 2026-12-30 18:50 feasibility-checker: Study written and handed to its check (studies/T1260.md): without connect the CALL is not executed at all. Design PCN-001 to 026 is written (9c0e8bb87), but gate.py takes it only after another agent passes the study. Est. 3 h. Code before T1194, same functions.
- 2026-12-30 19:08 feasibility-checker: Design again after the return (d8a1c1d5a), points P13 to P17: Java asks the mode of a parameter before a CALL; CHARF for OUT in Java is not yet. Est. 4 h, Java included.
- 2026-12-30 19:14 feasibility-checker: Design after the second return, 24a158179: a failed question is told apart from a failed CALL (user without DBMS_SQL): PCN-060 to 065.
- 2026-12-30 19:20 review, binding for the code: ask the probe `BEGIN NULL; END;` once for each connection, not for each bind. PCN-060 to 064 need a user without EXECUTE on DBMS_SQL; without one in the pool a stand-in `Database` which gives ORA-06550 to every question, and the rows say so.
- 2026-12-30 19:16 procobol-engineer: code started, both tasks in one go, worktree koopa-rs-t1194-sql at 24a158179.
- 2026-12-30 19:19 procobol-engineer: DESIGN POINT, not decided by me: PCN-012 expects USQ125 for 'CALL P_N(:A,:B)' USING :N, :N with A IN and B OUT. PST-271 (ok, Oracle), one_value (to_database.rs:2040) and "Only read" of the same page give the value of B: a place-holder which is only read gives none. USQ125 is right only for two which are written (PST-272). The row stays open without a test; the code follows PST-271, as is_taken is not changed.
