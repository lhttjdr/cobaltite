---
id: T1168
title: GnuCOBOL: a counter of INSPECT, STRING, UNSTRING which is too small
short: GnuCOBOL：计数器位数不够时的结果
state: blocked
wait_reason: "暂停：先做更急的，按优先级轮到时接着做"
priority: medium
size: S
estimate_h: 4
owner: runtime-engineer
worktree:
branch:
depends: [T1133]
claims: []
progress: 0
batch:
kind: code
phases: [study, design, code, unit]
---

## Brief

Programs stop where cobc goes on. The design is written: ~/.cobaltite/patches/batch297/t1133/design-counters.patch and design-counters-guide.patch (section "A counter which is too small" in design/strings-dialects.md, rows STF-360, NUM-629, STF-400 to 422, probe design/probes/gnucobol-counters, 1784 measured lines). First step: design review.

## Log

## Time

## Result

## Notes for others
- 2026-12-30 04:28 pm: takes over a line of found.md: next | 2026-12-29 | GnuCOBOL, ADD ROUNDED to COMP-3 | cobc 3.2: ADD 1.5 to 2345 ROUNDED gives 2346 for a COMP-3 receiver (9(4) and 9(5)), 2347 for zoned and COMP-5; run gives 2347 for all | measured, batch297/t1133/review-tables.md point 3 | T1133
- 2026-12-30 04:28 pm: takes over a line of found.md: later | 2026-12-29 | GnuCOBOL, ADD of an item with P to COMP-3 | cobc 3.2: an addend `9(3)P COMP-3` adds 1 instead of 10 to a COMP-3 receiver; no row of the tables has it, run not compared | measured, patches/batch297/t1133/gc/ | T1133
- 2026-12-30 04:28 pm: takes over a line of found.md: later | 2026-12-29 | GnuCOBOL, SUBTRACT of a large literal from COMP-3 | cobc 3.2: SUBTRACT 2147483648 from a COMP-3 item gives a wrong number (up to 2147483647 it is right); no row of the tables has it, run not compared | measured, patches/batch297/t1133/gc/ | T1133
- 2026-12-30 04:28 pm: takes over a line of found.md: next | 2026-12-29 | GnuCOBOL, MOVE of COMP-3 without a sign to COMP-3 with one | cobc 3.2 keeps the sign half byte F (X"00012345F" for 12345), run and compiled store C; the value is the same, the bytes and a comparison of the group differ | cobc 3.2, ~/.cobaltite/patches/batch297/t1133/gc | T1133 | 2
- 2026-12-30 04:28 pm: takes over a line of found.md: next | 2026-12-29 | GnuCOBOL, ADD and SUBTRACT of a BINARY-LONG UNSIGNED over 2147483647, no phrase | cobc 3.2 takes it as a negative number: SUBTRACT always, ADD for receivers of fewer than 10 digits (zoned, odd COMP-3, COMP-6); run adds the unsigned value. T1133 follows cobc only for a COMP-3 receiver whose unused half byte is not zero (NUM-642) | cobc 3.2, ~/.cobaltite/patches/batch297/t1133/gc | T1133 | 2
- 2026-12-30 04:28 pm: takes over a line of found.md: next | 2026-12-29 | GnuCOBOL, ADD and SUBTRACT to a COMP-3 receiver with P at the end, half byte zero | cobc 3.2 cuts the amount to the places of the item first: SUBTRACT 1 from 9(4)P with X"02345F" leaves it as it is, run gives X"02344F" | cobc 3.2, ~/.cobaltite/patches/batch297/t1133/gc/gc-p.txt | T1133
- 2026-12-30 04:28 pm: takes over a line of found.md: C | 2026-12-30 | GC, `MOVE N TO N` of an unsigned COMP-3 with X"02345C", also between two items of one description | run gives 02345F, cobc 3.2 keeps 02345C (its -debug stops); Java keeps C, so it differs from run (by reading) | measured | T1133 | 1 | with T1168

## Review of the design, 2026-12-30 08:30 (af7242a2a37f9db9a, RETURN)

Programs: selfcheck/T1168-logs. Points: selfcheck/T1168-points.md. The rule holds (1784 lines, 0 differ).
1. The found lines of COMP-3 arithmetic (ADD 1.5 ROUNDED, SUBTRACT 2147483648) are a task of their own (PM); the page says so.
2. Java, negative POINTER in S99 COMP-3: keep the sign (X"005D"), `countedPacked` for negatives, a row in three ways.
3. STF-419: cobc takes the low 4 bytes as the position; do it or refuse, with a test.
4. UNSTRING with one item as POINTER and TALLYING: cobc 06, run 09; order and a row.
5. DISPLAY of 9P COMP X"7F": cobc 70, run 1270; take it in.
6. Renew on main in a worktree; name NUM-691; write selfcheck T1168-design.tsv; STF-420 do it or give the reason.
