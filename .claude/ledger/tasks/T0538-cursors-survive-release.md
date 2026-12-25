---
id: T0538
title: "Pro*COBOL: cursors and prepared statements survive RELEASE and a new CONNECT"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 25
progress: 100
state: review
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0538-cursors-release
branch: t0538-cursors-release
commits: 3ef6549ea
depends: T0522
claims: crates/cobaltite-description/src/sql (session state on RELEASE/CONNECT), Java CobolSql
---

## Brief

From T0522 (tasks/T0522-statements-after-release.md, Open): after COMMIT/ROLLBACK RELEASE and a new CONNECT, cursors opened and statements prepared before the RELEASE are still kept, so with the answers a FETCH or EXECUTE of them still runs (wrong result). The Pro*COBOL guide says RELEASE frees cursors (p. 3-11) and statements must be re-prepared after logging off and reconnecting (p. 9-10). Make RELEASE drop them (per context and AT database), so later use fails as the pages say; where the result code is not given, register a point (ask the PM for a USQ code). Rust and Java equal, cross-check tests at the database and answers paths. Docs en/zh/ja. Start after T0522 is merged.

## Time

- 2026-12-25 17:18 → 17:43 procobol-engineer (25 min)

## Log

- 2026-12-25 pm: created from T0522 report.
- 2026-12-25 17:20 procobol-engineer: cause: Session.open/prepared kept across COMMIT/ROLLBACK ... RELEASE; database path forgot its cursors on disconnect (oracle.rs forget_cursors) but the answers path FETCHed the old OPEN rows and EXECUTE re-sent the old prepared text after CONNECT.
- 2026-12-25 17:25 procobol-engineer: fix: RELEASE marks cursors at its AT database in the runtime context (Open.ended_by = "RELEASE") and records prepared statements there as freed (Session.prepared_at, freed; swapped per context); Executing::not_freed refuses FETCH, CLOSE, EXECUTE, DESCRIBE and OPEN of a prepared cursor after the USQ067 check, before anything is sent, at every level, until OPEN/PREPARE again. No USQ code taken: refused at every level like other unknown-result refusals. Java CobolSql frees/notFreed the same.
- 2026-12-25 17:34 procobol-engineer: EC2: cargo check --workspace --tests 0 warnings; interp --test sql 190/190; java --test sql 219/219; description 55+13 ok; rules manual_pages 3/3; oracle.rs after_release 2/2 (run and JDBC). Commit 3ef6549ea.
- 2026-12-25 17:42 procobol-engineer: tools/oracle-test.sh (task slot): description+oracle 68/68, 13/13; cli oracle 24/24; oracle_sjis 8/8. progress 100 (code, tests, docs, Oracle run done).

## Result

- Done: COMMIT/ROLLBACK ... RELEASE frees the cursors open at its AT database in its runtime context and the statements prepared there (G 3-11, 3-12, 9-10). After CONNECT, FETCH/CLOSE of such a cursor, EXECUTE/DESCRIBE of such a statement and OPEN of a cursor for it are refused before anything is sent, at every level, answers and database alike, Rust and Java; OPEN/PREPARE again runs. Before CONNECT USQ067 still applies.
- Commits: 3ef6549ea (t0538-cursors-release).
- Tests: cases.rs cursors_and_statements_after_release_3_11_9_10 (interp + Java, default/unguaranteed/measured, AT and context scope); oracle.rs cursors_and_statements_after_release_and_connect (run + JDBC).
- Docs: using/input/sql.md table row, compatibility README (en/zh/ja).
- Open: no USQ code: the refusal is at every level (no measured/unguaranteed value). If the PM wants a registered point, it needs a code. Cursor variables need nothing: COMMIT/ROLLBACK already leave them needing an answer, and the database forgets them on disconnect.

## Notes for others
- 2026-12-25 17:17 pm: dispatched, main e14d504f4. Code first.
- 2026-12-25 17:43 pm: 3ef6549ea verified; review dispatched (question for reviewer: plain refusal vs registered point).
