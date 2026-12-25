---
id: T0516
title: "RETURNING a RAW column into a VARRAW host variable arrives as hex text"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 20
progress: 100
started: 2026-12-25 14:46
state: merged
finished: 2026-12-25 15:30
updated: 2026-12-25 15:30
commits: [7fa2ee9e2]
worktree: ../koopa-rs-t0516-raw-followups
branch: t0516-raw-followups
depends: T0501
claims: crates/cobaltite-description/src/sql (returning path), Java sql runtime
---

## Brief

Wrong data: after T0501, SELECT/FETCH of RAW into VAR ... IS RAW/VARRAW give bytes, but RETURNING ... INTO still gives hex characters. Same basis as T0501 (Pro*COBOL 10.2 Table 4-9 note 3, 4.1.2.15, 4.1.2.22). Make RETURNING follow the T0501 design (Cursor::raws / Value::Bytes); Rust and Java.

Source: tasks/T0501-raw-fetch-into-varraw.md (Result, Open). Done: per the code checklist in the ledger README (tests naming the page at the place, Java same or refused before running, docs en/zh/ja, compatibility table, 0 warnings, committed green).

## Time
- 2026-12-25 14:46 → 2026-12-25 15:06 procobol-engineer (20 min)

## Log

- 2026-12-25 pm: created from T0501 report.
- 2026-12-25 14:59 procobol-engineer: code done: Returning::Raw (database.rs, oracle.rs bind RAW 32767 + bytes, to_database.rs Value::Bytes, interpreted.rs rows_out passes raw), Java Returning "Raw" (VARBINARY + getBytes); stale cell() comment fixed; block VAR RAW is refused (to_database.rs 274, CobolSql 6841) and was untested -> new tests/oracle-refused/raw-block (run, compiled, Java); varmf RETURNING case; docs en/zh/ja. Oracle run 1 started.
- 2026-12-25 15:12 procobol-engineer: Oracle run 1 (full): description lib 66/66, oracle_sjis 8/8; oracle 16/19 -> raw-block used X"0200" (IBM big-endian, fixed) and the T0519 probe ansiraw (not T0516). Run 2 (with_the_database filter): raw-block refused in run/compiled/Java, varmf with RETURNING passes with the database, answers, compiled and Java. check --workspace --tests and -p cli/description --features oracle --tests: 0 warnings. java --test sql returning 2/2 on the T0516 tree. Commit 7fa2ee9e2.
- 2026-12-25 15:30 procobol-engineer: done, state review (Result).

## Result

Commit 7fa2ee9e2 on t0516-raw-followups.
- Done: RETURNING ... INTO a VAR RAW/VARRAW/LONG RAW/LONG VARRAW host variable is bound as a RAW and gets bytes (Returning::Raw: database.rs, oracle.rs bind Raw(32767) + Vec<u8>, interpreted.rs rows_out passes raw, to_database.rs Value::Bytes; Java Returning "Raw", VARBINARY + getBytes). Stale cell() comment fixed. Basis: Pro*COBOL 10.2 Table 4-9 on 4-31; 23, 4.1.2.15, 4.1.2.22.
- PM note 'VAR RAW IN OUT in a PL/SQL block': not bound as RAW; a VAR RAW host variable in any block is refused (to_database.rs ~277, CobolSql ~6841) and that refusal had no test. Now tested at its place: tests/oracle-refused/raw-block (run, compiled, Java). Supporting it would need a RAW IN OUT bind with a size and given_back as bytes: a follow-up if wanted.
- Refusals added: none new; existing block refusal now reached by raw-block.
- Tests: Oracle full run 1 description lib 66/66, oracle_sjis 8/8, oracle (varmf RETURNING in run/compiled/answers/Java); raw-block in run 2; check --workspace --tests and -p cli/description --features oracle --tests 0 warnings; java --test sql returning 2/2 on the T0516 tree; final full Oracle run (all three commits) 66/66, 13/13, oracle 19/19, oracle_sjis 8/8.
- Docs en/zh/ja: using/input/sql.md, translation/java.md, dialects/compatibility/README.md (Pro*COBOL bullet).

## Notes for others

- 2026-12-25 pm note (from T0501 review, tasks/T0501-raw-fetch-into-varraw.md): also fix the stale comment in oracle.rs cell() ~510 ("RAW ... defined as texts"), and add a test of a VAR RAW host variable IN OUT in a PL/SQL block (now bound as RAW, type 23).
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
- 2026-12-25 15:31 pm: commits verified (7fa2ee9e2, c77f54f64, ca533cd96); joint review dispatched. Follow-ups T0525, T0526.
- 2026-12-25 15:37 pm: review PASS (adff60405268b15b1); same branch as T0519, merge with its fixed tip.
- 2026-12-25 15:49 pm: re-review PASS (b3f6593a0); ready-to-merge; batch 263 now.
- 2026-12-25 16:01 pm: merged in batch 263 (main 7810f2180).
