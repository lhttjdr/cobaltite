---
id: T1396
title: "Speed of compiled programs with memory that has no value yet: 14.5 % slower since T1125 (delivery 308)"
short: "编译后的程序：内存没赋过值时慢 14.5%，要降下来"
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: koopa-rs-b308-speed
branch: b308-speed-compiled
depends: [T1125]
claims: [crates/cobaltite-llvm/, crates/cobaltite-native/]
---

## Brief

- Loop on new memory, compiled: 307 3.148 s, 308 3.606 s (+14.5 %, bound 5 %). Script: it/logs/B308-it/time/time308.py.
- Cause: T1125 emits an "is it there" look (cbl_ask, cbl_asked) at 3 places of the loop, and inside it the subscripts are computed by calls of the runtime, not in line.
- Way: leave out the pair and keep in-line subscripts where finding the place cannot fail but through the "absent" branch (literal or binary subscripts); the null pointer of a LINKAGE table checked for itself. No behaviour changes.
- Done: at most 5 % over 307, better 2 %, both loops; object tests, checks tables, three_ways; review.

## Log

- 2027-01-01 04:01 pm: 9ccbcf715c reviewed, PASS; in batch308

- 2027-01-01 03:40 pm: the user: "修好": delivery 308 is pushed only with this

- 2027-01-01 04:05 9ccbcf715c (passed review). Freed i-0f5d20661764f06d5: my own timing run there overlapped the merger's measurement (it308/time308.py, started 19:01:19 UTC) until 19:04:25 UTC, one single-threaded process beside it; repeat check / PLAIN run rows if they are near the bound.
- 2027-01-01 04:19 Release builds of 526ab1dd0a and 9ccbcf715c and time308.py (all rows, nine rounds) starting on i-0ea782059215011b4.
- 2027-01-01 04:23 Release builds done (19:22:58 UTC); time308.py is running.
- 2027-01-01 04:36 Release (time308.py, i-0ea782059215011b4, load about 1): check +0.4, PLAIN run -1.7, compiled +1.5, java +0.3, NEWMEM run -16.9, java -0.2 %; NEWMEM compiled 307 2.984 s, 9ccbcf715c 3.219 s, +7.9 %. Bisecting that row in release builds.
- 2027-01-01 04:37 Layout test starting (perf not usable: perf_event_paranoid 4, not changed; instead callgrind instruction / cache / branch simulation): release builds of 526ab1dd0a, 21d2e76bf8, 9ccbcf715c, plain and with aligned functions and blocks, on i-0ea782059215011b4 (AMD c6a) and i-0c81166a6abbf27f3 (Intel c7i).
- 2027-01-01 04:40 RED on 9ccbcf715c (in batch308): file_cases::rows_of_checks_have_their_programs fails, row CHK-169 says java read/ok where the check wants java yes and state defect. My fault: file_cases not rerun after the last edit of that row. The fix is one row of design/cases/checks-of-operations.tsv; committing it now.
- 2027-01-01 04:42 Fixed: a9e026383f on b308-speed-compiled (one row; rows_of_checks_have_their_programs and design_cases green). The merger has to take it. All other suites of that run were green (compile 23, llvm lib, call 16, ... ; file_cases itself 41 of 42 with only that row check red; the three test binaries behind were still running).
- 2027-01-01 04:51 First pair, AMD EPYC 7R13 (i-0ea782059215011b4), release, all built from worktrees with paths of one length, NEWMEM compiled, nine rounds. Plain builds: 307 3.139 s, 21d2e76bf8 3.158 s (+0.6 %), 9ccbcf715c 3.228 s (+2.8 %). Aligned builds: 3.110, 3.139 (+0.9 %), 3.124 s (+0.4 %). Instructions (callgrind, 100,000 rounds): 1,761.2M, 1,765.3M (+0.23 %), 1,765.3M (+0.23 %). So the program does no more work: the +7.9 % of the run before was how the binaries came out (307 and the new one were built at different paths then), not the code.
- 2027-01-01 04:56 CONCLUSION. The +7.9 % of the first release measurement is code layout, not work. (1) Instructions, the same on Intel 8488C and AMD 7R13: 307 1,761.2M, 21d2e76bf8 and 9ccbcf715c 1,765.3M (+0.23 %). (2) Aligned builds on AMD: +0.4 %. (3) Why plain AMD now says +2.8 %: same machine, same program, same commits, other builds. 9ccbcf715c gave 3.219 then and 3.228 now; 307 gave 2.984 then and 3.139 now, 5 % apart for one commit. Then 307 was built in t/w307 and the other in src, now all from paths of one length (that the path is what moved it is my inference; that two builds of 307 differ by 5 % is measured). The contrary would be: instructions more than 2 % apart (they are not), or a gap of 5 % or more which stays in aligned or repeated like builds (not seen). The Intel times prove nothing (shared machine). Plain like builds: +2.8 %, within the bound of 5 %, over the aim of 2 %. No further commit.

## Time

## Result

## Notes for others
