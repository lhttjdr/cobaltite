---
id: T0497
title: "PL/SQL interpreter: LPAD/RPAD count characters, SQL LR says n is the display length (CJK)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 41
progress: 100
state: merged
worktree: ../koopa-rs-t0497-plsql-lpad
branch: t0497-plsql-lpad
depends: T0455
commits: [509ca431c]
updated: 2026-12-25 20:28
claims: crates/cobaltite-plsql (LPAD/RPAD), tests, docs interpreters.md en/zh/ja
---

## Brief

From T0455 (tasks/T0455-plsql-char-bytes-charsets.md, Open): LPAD/RPAD count characters, but the SQL Language Reference says n is the display length on the terminal, which differs for CJK characters (also in AL32UTF8). Read the SQL LR pages (LPAD, RPAD; 19c/23ai), measure on Oracle Free (AL32UTF8 and JA16SJIS containers, task slot), then make the interpreter match or refuse; tests naming the page; docs en/zh/ja.

## Time

- 2026-12-25 19:59 → 20:28 procobol-engineer (29 min)
- 2026-12-25 20:28 → 20:40 reviewer (12 min)

## Log

- 2026-12-25 pm: created from the T0455 report.
- 2026-12-25 19:59 procobol-engineer: started in worktree koopa-rs-t0497-plsql-lpad at 88b4df16d.
- 2026-12-25 20:03 SQL LR 19c/23ai/26ai ch. 7 LPAD, RPAD: n is the display length on a terminal, which differs from the number of characters in some multibyte sets; no manual (Globalization Guide "Programming with Unicode" too) gives a character's width.
- 2026-12-25 20:06 measured on Oracle Free 23.26.4 (task slot, sqlplus via docker exec), AL32UTF8 and JA16SJIS alike: LPAD('日本',5,'*')='*日本', RPAD('日本',3,'*')='日 ' (cut wide char -> blank, not the pad), LPAD('a',4,'ア')=' アa'; Α, Ж 1 column in AL32UTF8, 2 in JA16SJIS; é, ｱ, U+0301, ①, ─, ¥ 1 in AL32UTF8; 가, Ａ, 😀 2; ASCII incl. CHR(0), CHR(9), CHR(127) 1 in both. So the character count of the interpreter was a wrong result in AL32UTF8 (refused only in other sets before).
- 2026-12-25 20:12 decision: refuse (design.md default; cobaltite-plsql has no T0356 policy plumbing) LPAD/RPAD when a non-ASCII character would be counted (in the text, or in the pad when it is used), in every set, NCHAR/NVARCHAR2 too; ASCII stays counted. functions.rs; cases functions.toml (+6), text.toml case rewritten with a loop instead of RPAD of é, bytes.toml messages; Oracle test `lpad_and_rpad_count_the_display_length_sql_lr_23_ch_7_t0497` (cobaltite-description oracle.rs) pins Oracle's values and the interpreter's refusal in both sets; docs interpreters.md and evidence/plsql.md en/zh/ja.
- 2026-12-25 20:16 EC2: check --workspace --tests 0 warnings; check -p cobaltite-description --features oracle --tests clean; cobaltite-plsql all ok (cases 1024); manual_pages 3/3. Oracle run (oracle-test.sh plsql_cases, JA16SJIS start) started.
- 2026-12-25 20:26 Oracle (oracle-test.sh plsql_cases, COBALTITE_ORACLE_KEEP=1, JA16SJIS start; without KEEP oracle-db.sh starts a fresh container whose port 1521 is taken: exit 125): cobaltite-description plsql_cases 6/6 ok (cases in AL32UTF8 and JA16SJIS, the new T0497 test, T0455, T0535); cli tests all filtered out. Committed 509ca431c (11 files, git show --stat checked). EC2 target/tmp removed, ec2.md line removed.

- 2026-12-25 20:40 reviewer: PASS for 509ca431c (read-only, nothing run). Refusal in functions.rs `call` LPAD/RPAD reached by functions.toml (5 cases: CJK, cut, used pad, NVARCHAR2, é) and cases-ja16sjis/bytes.toml (2), message checked; only the arguments are evaluated before it; n<1 NULL and n>LONGEST ORA-06502 come first and do not depend on widths; ASCII path unchanged (Oracle-run case CHR(9)/CHR(127)/unused pads); an unused non-ASCII pad is not refused (s.len() >= n); text.toml loop builds the same 16383 é, still ORA-06502 at byte 32768; docs en/zh/ja agree; no other LPAD implementation (Java and the mock only list the name); no non-ASCII LPAD elsewhere in tests. Non-blocking: (1) JA16SJIS now accepts an unused non-ASCII pad (before refused by charset_bound) with no cases-ja16sjis case (same code path as the AL32UTF8 case); (2) the message says "of a text with characters other than ASCII" also when only the pad has them (RPAD('a', 3, 'ア')); (3) CHR(0) is in the evidence table but in no case.

## Result

Commit 509ca431c in t0497-plsql-lpad. LPAD/RPAD of a non-ASCII character which would be counted (text, or pad when used) are refused in every character set incl. NCHAR/NVARCHAR2 (before: counted as characters in AL32UTF8, a wrong result: Oracle gives *日本 for LPAD('日本',5,'*')). Basis: SQL LR 19c/23ai/26ai ch. 7 LPAD, RPAD (display length; no manual gives a character's width). Oracle Free values (AL32UTF8 and JA16SJIS) pinned by lpad_and_rpad_count_the_display_length_sql_lr_23_ch_7_t0497. Tests: cobaltite-plsql all ok (cases 1024), manual_pages 3/3, check --workspace --tests 0 warnings, description --features oracle check clean, Oracle plsql_cases 6/6. Docs: interpreters.md, evidence/plsql.md en/zh/ja. Compatibility table: no row covers LPAD, unchanged. Open (follow-up idea, medium): accept the widths as a `measured` point once cobaltite-plsql takes the T0356 policy (needs a width table per character set measured on Oracle Free).

## Notes for others
- 2026-12-25 19:59 pm: dispatched from main 88b4df16d (user 19:55: adjust parallelism to load; EC2 433 GB free, local 3 GB free).
- 2026-12-25 20:28 pm: 509ca431c verified; review dispatched. Note relayed to T0551/T0558/T0559: oracle-test.sh in the task slot needs COBALTITE_ORACLE_KEEP=1.
- 2026-12-25 20:30 pm: review PASS (adbc666a565e18975); ready-to-merge at 509ca431c. Open items -> T0568.
- 2026-12-25 22:03 pm: merged in batch 271b (main 45294fdc8).
