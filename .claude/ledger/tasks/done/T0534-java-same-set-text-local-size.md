---
id: T0534
title: "Java: in the same character set, PL/SQL text locals stay 8191 CHAR while OCI gives 32764 bytes"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 11
progress: 100
started: 2026-12-25 17:55
updated: 2026-12-25 18:51
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0533-bind-sizing
branch: t0533-bind-sizing
depends: T0506
commits: [1ea108ffb]
claims: Java CobolDatabase.java wrapped block sizing
---

## Brief

From T0506 (tasks/T0506-db-path-text-bind-cut.md, Notes for others): When NLS_LANG and the database use the same set, Java's wrapped-block text locals are 8191 CHAR, while the Rust/OCI path gives PL/SQL 32764 bytes, so results differ. Make Java size them as OCI does (cross-check test), or refuse before running. Tests name the page IDs; Java equal or refused before running; docs en/zh/ja. Points: ask the PM for a USQ code. Start after T0506 is merged.

## Time
- 2026-12-25 17:55 → 17:58 procobol-engineer (3 min)
- 2026-12-25 18:43 → 18:51 procobol-engineer (8 min; box round, fix, commit, ledger)

## Log

- 2026-12-25 pm: created from T0506 report.

- 2026-12-25 17:43 procobol-engineer: not started (order T0533, T0535, T0534; box down at 17:41). Plan: Jdbc.textType gives VARCHAR2(clientBind BYTE) also where NLS_LANG is the database set and the set is measured (AL32UTF8 32764, JA16SJIS 16382), as OCI gives PL/SQL; cli oracle cross-check: same set, block :TXT := RPAD(a, 20000) runs in both, 32765 is ORA-06502 in both. state waiting-for-box.

- 2026-12-25 17:58 procobol-engineer: written, UNCOMMITTED, untested (box down): Jdbc.textType gives VARCHAR2(clientBind BYTE) where NLS_LANG is the database set and the database set is measured (AL32UTF8 32764, JA16SJIS 16382; text_bind same-set branch of interpreted.rs), textBind as before in mixed sets, null (8191 CHAR) for unmeasured database sets. Test cli oracle a_text_bind_of_32764_bytes_in_the_same_set_in_java_t0534 (no NLS_LANG, AL32UTF8 db: 20000 chars given in both, 32765 ORA-06502 in both, run and Java output equal). Docs translation/java.md (local types) and compatibility en/zh/ja. Not a point: no USQ code. progress 70. state waiting-for-box.
- 2026-12-25 18:30 first round: 32765 case shows SQLCODE as "000000650K" (expectation fixed; run and Java equal).
- 2026-12-25 18:45 rerun oracle-test.sh t0534 cli 1/1; java sql 218/218; check 0 warnings.
- 2026-12-25 18:50 commit 1ea108ffb; tip tree equals the tested tree.

- 2026-12-25 18:55 reviewer: PASS 1ea108ffb. Jdbc.textType now uses clientBind when sets are equal and textBind otherwise, the same as text_bind in interpreted.rs (same set: at_client); test a_text_bind_of_32764_bytes_in_the_same_set_in_java_t0534 compares run and Java on 20000 (given) and 32765 (ORA-06502), cites GUID-2A4C92CD; docs translation/java.md and the compatibility README updated in en/zh/ja. No refusal or point involved.

## Result

- Commit 1ea108ffb (branch t0533-bind-sizing).
- Java Jdbc.textType: in the same set a text local is VARCHAR2(clientBind BYTE) (32764 AL32UTF8, 16382 JA16SJIS), as PL/SQL has it through OCI (T0455); unmeasured database sets keep VARCHAR2(8191 CHAR).
- Test: cli oracle a_text_bind_of_32764_bytes_in_the_same_set_in_java_t0534 (20000 come back whole, 32765 ORA-06502; run = Java).
- Docs en/zh/ja: translation/java.md, dialects/compatibility/README.md.

## Notes for others
- 2026-12-25 17:17 pm: dispatched (one agent, one branch t0533-bind-sizing, order T0533, T0535, T0534; same files), main e14d504f4. Code first; box round ends 17:47.
- 2026-12-25 17:58 pm: checked: no other branch uses USQ068/069 (T0523/T0524 did not take them). USQ068 stays with T0535. Needs 30-40 min box, commit order T0533 fix, T0535, T0534.
- 2026-12-25 18:51 pm: verified 84a8a706d/71ee1c2a6/1ea108ffb; review sent.
- 2026-12-25 18:54 pm: review PASS; branch waits for T0535 fix (same branch t0533-bind-sizing).
- 2026-12-25 19:17 pm: 5a9b5b842 verified (evidence en/zh/ja + oracle.rs comment record the 10921/NLS_NCHAR measurement), meeting the reviewer condition; ready-to-merge, in batch 269.
- 2026-12-25 19:41 pm: merged in batch 269 (main 88b4df16d).
