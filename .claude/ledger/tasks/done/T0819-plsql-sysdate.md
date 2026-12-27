---
id: T0819
title: PL/SQL interpreter - SYSDATE gives PLS-00201 (valid code)
state: merged
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.4
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0795]
claims: [PL/SQL functions]
commits: [495eb5a46]
---

## Brief

SYSDATE, SYSTIMESTAMP, CURRENT_DATE, CURRENT_TIMESTAMP, LOCALTIMESTAMP, USER, UID: see which are missing, carry them out by the reference (time zone of database and session) or refuse them with their own message. run and Java.

## Time

- 2026-12-27 11:38 → 12:00, 13:01 → 13:20 procobol-engineer (share of one session with T0783, T0819, T0823, T0824, T0825; between them the usage limit)

- 2026-12-27 13:20 → 14:00 procobol-engineer (share of one session with T0783, T0819, T0823, T0824, T0825)

## Log

- 2026-12-27 10:03 pm: created from the report of T0767/T0795.

- 2026-12-27 13:20 procobol-engineer: `patches/T0819.patch`: code and tests; not compiled or run; the docs are not written yet.

- 2026-12-27 14:00 procobol-engineer: points of the review of 13:23 done, in `patches/T0783-four-2.patch`.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

SYSDATE, CURRENT_DATE and SYSTIMESTAMP are carried out, by the time of the host of the database (measured: SYSTIMESTAMP has the zone of the host, not DBTIMEZONE); without a database the clock of this machine at +00:00. USER and UID were there. Tests: cases/sysdate.toml, sessions.rs. Java: a block of the interpreter is not translated. Not done: SYSDATE.X is PLS-00225 at Oracle, here PLS-00201.

Patches on e5ef8fc37: `patches/T0783-four-2.patch` (T0783, T0823, T0825, T0819 as one commit), then `patches/T0824-2.patch`.

### Review

2026-12-27 13:23 cobaltite-reviewer, patches/T0819.patch on T0825.patch, by reading; nothing compiled or run. **RETURNED**, for one test and the docs; the code is in order by reading.

- **`system_time` of interpreted.rs, the way to a real database, has no test.** sysdate.toml runs without a database or at Oracle itself, sessions.rs with a made-up answer. A program with the interpreter beside Oracle should compare SYSDATE, SYSTIMESTAMP and its offset with the database within some seconds, best with a host zone or session zone other than +00:00.
- Small: when that query gives no text, `zone_text` says "the time zone of the session is no text"; name the time. The refusal "SYSTIMESTAMP of the database as ..., which is no time with an offset" has no test: a second answer in `ClockSql` does it.
- SYSTIMESTAMP changes from DBTIMEZONE to the zone of the host: say it in the docs. Without a database it is the clock of this machine at +00:00; the guide needs that too.
- Each SYSDATE is one query to the database: slow in a loop, not wrong.

### After the review of 13:23

- `the_time_of_the_interpreter_is_that_of_the_database` (description, Oracle, both databases, a session at -03:30) compares SYSDATE, SYSTIMESTAMP and its offset.
- The message names the time asked for; `a_time_of_the_database_without_an_offset_is_refused` reaches the refusal.
- Docs in en, zh, ja: the zone of the host, not DBTIMEZONE; without a database the clock of this machine at +00:00.

- Not done: `SYSDATE.X` is PLS-00225 at Oracle, here PLS-00201.

- 14:34: committed as 495eb5a46 in t0752-java-block-tables; related tests green. The full cli oracle at the final code is due in round 288.

### Review of 495eb5a46 (2026-12-27 14:37): PASS, on condition of round 288

By reading only. The points of 13:23 are closed: the Oracle test runs in a session at -03:30, the message names what was asked, and a time without an offset is refused with a test.

## Notes for others
