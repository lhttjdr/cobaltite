---
id: T0568
title: "PL/SQL LPAD/RPAD follow-ups: message when only the pad is non-ASCII; JA16SJIS unused non-ASCII pad case; CHR(0) case"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 0.75
actual_min: 19
progress: 100
state: merged
worktree: ../koopa-rs-t0568-pad-messages
branch: t0568-pad-messages
commits: 860a3a75e
depends: T0497
claims: crates/cobaltite-plsql/src/functions.rs (LPAD/RPAD refusal text), crates/cobaltite-plsql/tests/cases*/, crates/cobaltite-description/src/sql/oracle.rs (LPAD/RPAD message match)
---

## Brief

From the T0497 review (tasks/T0497-plsql-lpad-display-length.md, reviewer line): (1) for RPAD('a', 3, 'ア') the refusal says "of a text with characters other than ASCII" although only the pad is non-ASCII: name the pad in the message; (2) add a cases-ja16sjis case for an unused non-ASCII pad such as LPAD('abc', 2, 'ア'), now accepted (was refused by charset_bound); (3) add a case for CHR(0), which the evidence table in docs/evidence/plsql.md lists. Run the Oracle plsql_cases with COBALTITE_ORACLE_KEEP=1 in the task slot. Docs en/zh/ja if the message text is quoted there.

## Time

- 2026-12-25 22:07 → 22:26 procobol-engineer (19 min)

## Log

- 2026-12-25 pm: created from the T0497 review.
- 2026-12-25 22:15 procobol-engineer: functions.rs LPAD/RPAD refusal says "with a pad with characters other than ASCII" when only a used pad has them, "of a text" otherwise; cases: functions.toml RPAD pad message, new LPAD used-pad case, new CHR(0) case (LPAD/RPAD/LENGTH); cases-ja16sjis/bytes.toml RPAD message, new unused-pad case (LPAD abc 2 ア = ab, RPAD abc 3 日 = abc); oracle.rs lpad_and_rpad matcher widened to " with characters other than ASCII: n is"; docs/using/input/interpreters.md en/zh/ja one clause. EC2: plsql --test cases 1/1, description cases_in_ja16sjis 1/1, check workspace --tests 0 warnings. Oracle run started (task slot, KEEP=1, JA16SJIS=start). progress 70 (code+cases+docs done; Oracle run and commit left).
- 2026-12-25 22:26 procobol-engineer: Oracle run (tools/oracle-test.sh, task slot, KEEP=1, JA16SJIS=start): description 74/74 (cases_of_plsql_by_oracle with the CHR(0) case, cases_of_plsql_in_ja16sjis_by_oracle with the unused-pad case, lpad_and_rpad cross-check with the widened matcher), mq 13/13, cli oracle 35/35, oracle_sjis 8/8, no Skipped. Commit 860a3a75e. progress 100.
- 2026-12-25 22:34 reviewer: PASS for 860a3a75e (read-only, nothing run). Pad refusal in functions.rs reached by functions.toml (LPAD and RPAD used-pad cases) and cases-ja16sjis/bytes.toml (RPAD), message checked; text branch keeps "of a text" (3 existing cases); unused pad (s.len() >= n) accepted (LPAD abc 2 ア = ab, RPAD abc 3 日 = abc), Oracle-run in JA16SJIS; CHR(0) case agrees with the evidence/plsql.md row and the Oracle run; oracle.rs matcher covers both texts; docs en/zh/ja agree, CJK spacing right; trailer right; no stray change. Non-blocking: CHR(0) as a pad is pinned by the Oracle-run case but not in the evidence table; the en line in interpreters.md is not rewrapped.

## Result

Done (860a3a75e): functions.rs LPAD/RPAD refusal says "{f} with a pad with characters other than ASCII" when only a used pad has them ("of a text" otherwise), reached by functions.toml (RPAD and new LPAD used-pad cases) and cases-ja16sjis/bytes.toml (RPAD); new cases: CHR(0) as text and pad (functions.toml, Oracle-checked), unused non-ASCII pad in JA16SJIS (bytes.toml, Oracle-checked); oracle.rs cross-check matcher widened; docs/using/input/interpreters.md en/zh/ja one clause. No support change, so no compatibility table change. Tests: plsql cases, description cases_in_ja16sjis, check 0 warnings, oracle-test.sh all green.

## Notes for others
- 2026-12-25 22:07 pm: dispatched, worktree ../koopa-rs-t0568-pad-messages from origin/main.
- 2026-12-25 22:26 pm: 860a3a75e verified (clean); review dispatched.
- 2026-12-25 22:27 pm: review PASS (a377410ef1978d198); ready-to-merge at 860a3a75e (batch 273). Minor, not blocking: CHR(0) as pad not in the evidence table.
- 2026-12-25 23:45 pm: merged in batch 273 (main 91307ac59).
