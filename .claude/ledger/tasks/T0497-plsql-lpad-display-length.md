---
id: T0497
title: "PL/SQL interpreter: LPAD/RPAD count characters, SQL LR says n is the display length (CJK)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 70
state: running
worktree: ../koopa-rs-t0497-plsql-lpad
branch: t0497-plsql-lpad
depends: T0455
claims: crates/cobaltite-plsql (LPAD/RPAD), tests, docs interpreters.md en/zh/ja
---

## Brief

From T0455 (tasks/T0455-plsql-char-bytes-charsets.md, Open): LPAD/RPAD count characters, but the SQL Language Reference says n is the display length on the terminal, which differs for CJK characters (also in AL32UTF8). Read the SQL LR pages (LPAD, RPAD; 19c/23ai), measure on Oracle Free (AL32UTF8 and JA16SJIS containers, task slot), then make the interpreter match or refuse; tests naming the page; docs en/zh/ja.

## Time

- 2026-12-25 19:59 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from the T0455 report.
- 2026-12-25 19:59 procobol-engineer: started in worktree koopa-rs-t0497-plsql-lpad at 88b4df16d.
- 2026-12-25 20:10 SQL LR 19c/23ai/26ai ch. 7 LPAD, RPAD: n is the display length on a terminal, which differs from the number of characters in some multibyte sets; no manual (Globalization Guide "Programming with Unicode" too) gives a character's width.
- 2026-12-25 20:12 measured on Oracle Free 23.26.4 (task slot, sqlplus via docker exec), AL32UTF8 and JA16SJIS alike: LPAD('日本',5,'*')='*日本', RPAD('日本',3,'*')='日 ' (cut wide char -> blank, not the pad), LPAD('a',4,'ア')=' アa'; Α, Ж 1 column in AL32UTF8, 2 in JA16SJIS; é, ｱ, U+0301, ①, ─, ¥ 1 in AL32UTF8; 가, Ａ, 😀 2; ASCII incl. CHR(0), CHR(9), CHR(127) 1 in both. So the character count of the interpreter was a wrong result in AL32UTF8 (refused only in other sets before).
- 2026-12-25 20:25 decision: refuse (design.md default; cobaltite-plsql has no T0356 policy plumbing) LPAD/RPAD when a non-ASCII character would be counted (in the text, or in the pad when it is used), in every set, NCHAR/NVARCHAR2 too; ASCII stays counted. functions.rs; cases functions.toml (+6), text.toml case rewritten with a loop instead of RPAD of é, bytes.toml messages; Oracle test `lpad_and_rpad_count_the_display_length_sql_lr_23_ch_7_t0497` (cobaltite-description oracle.rs) pins Oracle's values and the interpreter's refusal in both sets; docs interpreters.md and evidence/plsql.md en/zh/ja.
- 2026-12-25 20:35 EC2: check --workspace --tests 0 warnings; check -p cobaltite-description --features oracle --tests clean; cobaltite-plsql all ok (cases 1024); manual_pages 3/3. Oracle run (oracle-test.sh plsql_cases, JA16SJIS start) started.

## Result

## Notes for others
- 2026-12-25 19:59 pm: dispatched from main 88b4df16d (user 19:55: adjust parallelism to load; EC2 433 GB free, local 3 GB free).
