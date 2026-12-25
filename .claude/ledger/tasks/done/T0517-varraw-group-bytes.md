---
id: T0517
title: "A VARRAW / LONG VARRAW group (length + data) cannot take bytes"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 6
progress: 100
started: 2026-12-25 15:06
state: merged
finished: 2026-12-25 15:30
updated: 2026-12-25 15:30
commits: [c77f54f64]
worktree: ../koopa-rs-t0516-raw-followups
branch: t0516-raw-followups
depends: T0516 (same branch, after it)
claims: crates/cobaltite-description/src/sql (host value conversion), Java sql runtime
---

## Brief

Valid code refused: a VARRAW or LONG VARRAW group (length item plus data, Pro*COBOL 4.1.2.22) fed bytes fails with 'needs a text' (also with answers). Make the group take bytes: set the length item and the data as the manual says; Rust and Java; varmf.cbl back to a VARRAW group.

Source: tasks/T0501-raw-fetch-into-varraw.md (Result, Open). Done: per the code checklist in the ledger README (tests naming the page at the place, Java same or refused before running, docs en/zh/ja, compatibility table, 0 warnings, committed green).

## Time
- 2026-12-25 15:06 → 2026-12-25 15:12 procobol-engineer (6 min)

## Log

- 2026-12-25 pm: created from T0501 report.
- 2026-12-25 15:21 procobol-engineer: sql.rs set_host Varying + CobolSql.setHost take Value::Bytes for a VAR VARRAW/LONG VARRAW group (length item, data, rest 0 as a PIC X(n) VARRAW), too long refused. Test varraw_groups_get_bytes_table_4_9_4_1_2_22 (interp 1/1, java 1/1, incl. both refusals); varmf.cbl RG/LG groups pass with the database, answers, compiled, Java (Oracle run 2). check 0 warnings. Commit c77f54f64.
- 2026-12-25 15:30 procobol-engineer: done, state review (Result).

## Result

Commit c77f54f64 on t0516-raw-followups.
- Done: a group of EXEC SQL VAR ... IS VARRAW / LONG VARRAW (length item + data, 10.2 4-6, 4-8; 23 4.1.2.22) takes Value::Bytes: data copied, length item set, rest of data 0 as for a PIC X(n) VARRAW (sql.rs set_host Varying; CobolSql.setHost). varmf.cbl back to VARRAW/LONG VARRAW groups (RG, LG) beside the PIC X ones.
- Refusals added: bytes longer than the group data, '"..." is too long for :RG, which has 4 bytes of VARRAW' (and LONG VARRAW): reached by varraw_groups_get_bytes_table_4_9_4_1_2_22 in crates/cobaltite-interp/tests/sql/cases.rs (run and Java, both kinds).
- Tests: interp --test sql 176/176, java --test sql 204/204 (final tree); Oracle varmf with the database, answers, compiled, Java; 0 warnings.
- Docs en/zh/ja: sql.md (Open bullet replaced by the conclusion), java.md, compatibility README.

## Notes for others
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
- 2026-12-25 15:31 pm: commits verified (7fa2ee9e2, c77f54f64, ca533cd96); joint review dispatched. Follow-ups T0525, T0526.
- 2026-12-25 15:37 pm: review PASS (adff60405268b15b1); same branch as T0519, merge with its fixed tip.
- 2026-12-25 15:49 pm: re-review PASS (b3f6593a0); ready-to-merge; batch 263 now.
- 2026-12-25 16:01 pm: merged in batch 263 (main 7810f2180).
